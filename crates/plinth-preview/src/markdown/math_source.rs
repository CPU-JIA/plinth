//! Keep Markdown block and table syntax from splitting recognized mathematics.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag};

const PUNCTUATION: [u8; 4] = *b"|=-+";

pub(super) struct Protected {
    pub(super) text: String,
    markers: [u8; 4],
}

impl Protected {
    /// Restore byte-for-byte source content after the parser used the protected text.
    pub(super) fn restore(&self, event: Event<'_>) -> Event<'static> {
        let restored = |value: pulldown_cmark::CowStr<'_>| {
            if !value.bytes().any(|byte| self.markers.contains(&byte)) {
                return value.into_static();
            }
            let mut value = value.into_string();
            for (marker, punctuation) in self.markers.into_iter().zip(PUNCTUATION) {
                if value.contains(char::from(marker)) {
                    value = value.replace(char::from(marker), &char::from(punctuation).to_string());
                }
            }
            value.into()
        };
        match event {
            Event::InlineMath(value) => Event::InlineMath(restored(value)),
            Event::DisplayMath(value) => Event::DisplayMath(restored(value)),
            Event::Text(value) => Event::Text(restored(value)),
            other => other.into_static(),
        }
    }
}

fn inline_formulas(source: &str, options: Options) -> impl Iterator<Item = Range<usize>> + '_ {
    Parser::new_ext(source, options - Options::ENABLE_TABLES)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            let event = super::filter_dollar_digit(event, &range, source);
            matches!(event, Event::InlineMath(_)).then_some(range)
        })
}

pub(super) fn table_formulas(line: &str) -> Vec<Range<usize>> {
    if !line.contains('$') || !line.contains('|') {
        return Vec::new();
    }
    inline_formulas(line, super::options()).collect()
}

pub(super) fn protect(source: &str, options: Options) -> Option<Protected> {
    let tables =
        options.contains(Options::ENABLE_TABLES) && source.contains('$') && source.contains('|');
    let display = source.contains("$$");
    if !options.contains(Options::ENABLE_MATH) || (!tables && !display) {
        return None;
    }

    // A marker occupies the same byte as its source punctuation, preserving selection offsets.
    let mut unused = (1..=8).filter(|marker| !source.as_bytes().contains(marker));
    let markers = [
        unused.next()?,
        unused.next()?,
        unused.next()?,
        unused.next()?,
    ];
    let mut masked = None;
    if display {
        let skip: Vec<_> = Parser::new_ext(source, options - Options::ENABLE_MATH)
            .into_offset_iter()
            .filter_map(|(event, range)| match event {
                Event::Start(Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::MetadataBlock(_))
                | Event::Code(_) => Some(range),
                _ => None,
            })
            .collect();
        let mut skip = skip.iter().peekable();
        let mut offset = 0;
        let mut opener = None;
        for line in source.split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            let leading = line.bytes().take_while(|byte| *byte == b' ').count();
            if leading > 3 || line.trim() != "$$" {
                continue;
            }
            while skip.next_if(|range| range.end <= start).is_some() {}
            if skip
                .peek()
                .is_some_and(|range| range.contains(&(start + leading)))
            {
                continue;
            }
            let Some(body) = opener.take() else {
                opener = Some(offset);
                continue;
            };
            let mut at = body;
            for body_line in source[body..start].split_inclusive('\n') {
                let stripped = body_line.trim_start_matches([' ', '\t']);
                if let Some(leading) = stripped.bytes().next()
                    && let Some(marker) = PUNCTUATION.iter().position(|byte| *byte == leading)
                    && marker != 0
                {
                    let bytes = masked.get_or_insert_with(|| source.as_bytes().to_vec());
                    bytes[at + body_line.len() - stripped.len()] = markers[marker];
                }
                at += body_line.len();
            }
        }
    }

    if tables {
        let protected = masked
            .as_deref()
            .and_then(|bytes| std::str::from_utf8(bytes).ok());
        let pipes: Vec<_> = inline_formulas(protected.unwrap_or(source), options)
            .filter(|range| !source[range.clone()].contains(['\r', '\n']))
            .flat_map(|range| {
                let mut escaped = false;
                source[range.clone()]
                    .bytes()
                    .enumerate()
                    .filter_map(move |(offset, byte)| {
                        let pipe = byte == b'|' && !escaped;
                        escaped = byte == b'\\' && !escaped;
                        pipe.then_some(range.start + offset)
                    })
            })
            .collect();
        if !pipes.is_empty() {
            let bytes = masked.get_or_insert_with(|| source.as_bytes().to_vec());
            for pipe in pipes {
                bytes[pipe] = markers[0];
            }
        }
    }

    Some(Protected {
        text: String::from_utf8(masked?).ok()?,
        markers,
    })
}
