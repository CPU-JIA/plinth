//! Layout for the front matter panel in the writing view.

use super::*;
use plinth_preview::markdown::properties::path::PathStep;
use plinth_preview::markdown::properties::{
    ADD, CANCEL, COLLAPSE, FIELDS, KIND_MAP, KIND_SEQ, Kind, PROPERTY, RAW, SOURCE, YAML_NODE,
    YamlNode,
};

mod tree;

#[derive(Clone, Copy)]
pub(super) enum NodeIcon {
    Text,
    Number,
    Checkbox,
    Date,
    Url,
    List,
    Select,
    Map,
}

impl From<Kind> for NodeIcon {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Text => Self::Text,
            Kind::Number => Self::Number,
            Kind::Checkbox => Self::Checkbox,
            Kind::Date => Self::Date,
            Kind::Url | Kind::Link => Self::Url,
            Kind::List | Kind::MultiSelect => Self::List,
            Kind::Select => Self::Select,
        }
    }
}

pub(super) struct PropertyStrings<'a> {
    pub(super) empty: &'a str,
    pub(super) add_prop: &'a str,
    pub(super) add_item: &'a str,
}

impl Cx<'_, '_> {
    pub(super) fn property_panel(
        &mut self,
        open: bool,
        summary: &Inline,
        blocks: &[Block],
        area: Rect,
        env: Env,
        out: &mut Out,
    ) -> Flow {
        let size = self.base * 0.84;
        let header = Rect::new(area.x, area.y + 4.0, area.w, (size * 2.05).max(26.0));
        let title_w = (self.frame.measure(FontKind::Ui, size, &summary.text) + 28.0).min(header.w);
        let toggle = Rect {
            w: title_w,
            ..header
        };
        link(if open { toggle } else { header }, COLLAPSE, &mut out.items);
        let title = Rect {
            x: toggle.x + 15.0,
            w: (toggle.w - 15.0).max(0.0),
            ..toggle
        };
        self.property_text(
            &summary.text,
            title,
            size,
            self.colors.muted,
            &mut out.items,
        );
        let disclosure = Rect {
            w: 18.0_f32.min(toggle.w),
            ..toggle
        };
        control_icon(
            disclosure,
            if open {
                Control::Collapse
            } else {
                Control::Expand
            },
            self.colors.muted,
            &mut out.items,
        );

        let source = matches!(blocks.first(), Some(Block::Code { .. }));
        let (toggle_text, cancel_text, strings) = if source {
            match blocks.last() {
                Some(Block::Paragraph(p)) => (
                    p.text.as_str(),
                    p.links.get(1).map(String::as_str).unwrap_or(""),
                    PropertyStrings {
                        empty: p.links.get(2).map(String::as_str).unwrap_or("—"),
                        add_prop: "",
                        add_item: "",
                    },
                ),
                _ => (
                    "",
                    "",
                    PropertyStrings {
                        empty: "—",
                        add_prop: "",
                        add_item: "",
                    },
                ),
            }
        } else {
            match blocks.last() {
                Some(Block::Paragraph(p)) => (
                    p.text.as_str(),
                    "",
                    PropertyStrings {
                        empty: p.links.get(1).map(String::as_str).unwrap_or("—"),
                        add_prop: p.links.get(2).map(String::as_str).unwrap_or("+"),
                        add_item: p.links.get(3).map(String::as_str).unwrap_or("+"),
                    },
                ),
                _ => (
                    "",
                    "",
                    PropertyStrings {
                        empty: "—",
                        add_prop: "+",
                        add_item: "+",
                    },
                ),
            }
        };

        if open {
            if source {
                let mut right = header.right();
                let done_w = (self.frame.measure(FontKind::Ui, size * 0.94, toggle_text) + 14.0)
                    .min((header.w - title_w - 8.0).max(0.0));
                if done_w >= 20.0 {
                    let done_btn =
                        Rect::new(right - done_w, header.y + 2.0, done_w, header.h - 4.0);
                    link(done_btn, FIELDS, &mut out.items);
                    self.property_text_inset(
                        toggle_text,
                        done_btn,
                        7.0,
                        size * 0.94,
                        self.colors.muted.alpha(0.88),
                        &mut out.items,
                    );
                    right = done_btn.x - 4.0;
                }
                if !cancel_text.is_empty() {
                    let cancel_w =
                        self.frame.measure(FontKind::Ui, size * 0.94, cancel_text) + 14.0;
                    if right - toggle.right() - 4.0 >= cancel_w {
                        let cancel_btn =
                            Rect::new(right - cancel_w, header.y + 2.0, cancel_w, header.h - 4.0);
                        link(cancel_btn, CANCEL, &mut out.items);
                        self.property_text_inset(
                            cancel_text,
                            cancel_btn,
                            7.0,
                            size * 0.94,
                            self.colors.muted.alpha(0.75),
                            &mut out.items,
                        );
                    }
                }
            } else {
                let room = (header.w - title_w - 8.0).max(0.0);
                if room >= 18.0 {
                    let text_w = if toggle_text.is_empty() {
                        0.0
                    } else {
                        self.frame.measure(FontKind::Ui, size * 0.94, toggle_text) + 10.0
                    };
                    let icon_w = 18.0;
                    let show_text = !toggle_text.is_empty() && room >= icon_w + text_w;
                    let btn_w = if show_text {
                        icon_w + text_w
                    } else {
                        room.min(icon_w + 4.0)
                    };
                    let btn = Rect::new(
                        header.right() - btn_w,
                        header.y + 2.0,
                        btn_w,
                        header.h - 4.0,
                    );
                    link(btn, SOURCE, &mut out.items);
                    let mode_color = self.colors.muted.alpha(0.82);
                    control_icon(
                        Rect {
                            w: btn.w.min(icon_w),
                            ..btn
                        },
                        Control::Source,
                        mode_color,
                        &mut out.items,
                    );
                    if show_text {
                        self.property_text_inset(
                            toggle_text,
                            Rect {
                                x: btn.x + icon_w - 2.0,
                                w: (btn.w - icon_w + 2.0).max(0.0),
                                ..btn
                            },
                            2.0,
                            size * 0.94,
                            mode_color,
                            &mut out.items,
                        );
                    }
                }
            }
        } else if summary.links.len() > 1 {
            let names = summary.links[1..].join(" · ");
            let rect = Rect {
                x: toggle.right() + 4.0,
                w: (header.w - title_w - 4.0).max(0.0),
                ..header
            };
            self.property_text(
                &names,
                rect,
                size,
                self.colors.muted.alpha(0.75),
                &mut out.items,
            );
        }

        let top = header.bottom() + 4.0;
        let inside = Rect::new(header.x, top, header.w, 0.0);
        let height = if open {
            let mut body_height = match blocks.first() {
                Some(Block::Table(_, rows, _)) => {
                    self.property_rows(rows, inside, env, &strings, out)
                }
                Some(Block::Code { text, .. }) => self.property_source(text, inside, out),
                _ => 0.0,
            };
            if let Some(Block::Paragraph(add)) = blocks
                .get(1)
                .filter(|_| matches!(blocks.first(), Some(Block::Table(..))))
            {
                let footer_h = (size * 1.9).round().max(24.0);
                let gap = if body_height > 0.0 { 4.0 } else { 0.0 };
                let footer = Rect::new(header.x, top + body_height + gap, header.w, footer_h);
                self.draw_footer_add_button(&add.text, ADD, footer, size * 0.95, &mut out.items);
                body_height += gap + footer_h;
            }
            top - area.y + body_height + 10.0
        } else {
            header.bottom() - area.y + 6.0
        };

        out.items.push(Item::Fill {
            rect: Rect::new(area.x, area.y + height - 1.0, area.w, 1.0),
            color: self
                .colors
                .border
                .alpha(if self.dark { 0.36 } else { 0.42 }),
            radius: 0.0,
        });
        Flow {
            height: height + 4.0,
            first_baseline: None,
        }
    }

    fn property_source(&mut self, text: &str, area: Rect, out: &mut Out) -> f32 {
        let size = self.base * 0.83;
        let line = 20.0;
        let metrics = self.frame.metrics(FontKind::Mono, size);
        let row = Row {
            room: (area.w - 20.0).max(size),
            size,
            line_h: line,
            ascent: metrics.ascent,
            descent: metrics.descent,
        };
        let max_height = line * 14.0;
        let first = out.items.len();
        let mut top = 8.0;
        let mut state = plinth_syntax::LineState::default();
        for line in text.split('\n') {
            let piece = self.code_piece(line, 0, "", None, &mut state, row);
            for item in &piece.items {
                if let Item::Text { baseline, .. } = item
                    && top + baseline < max_height + 8.0
                {
                    let mut item = item.moved(area.x + 10.0, area.y + top, 0);
                    if let Item::Text { span, .. } = &mut item {
                        *span = None;
                    }
                    out.items.push(item);
                }
            }
            top += piece.height;
            if top >= max_height + 8.0 {
                break;
            }
        }
        let height = top.clamp(row.line_h * 3.0, max_height + 8.0) + 6.0;
        let box_rect = Rect::new(area.x, area.y + 2.0, area.w, height);
        out.items.insert(
            first,
            Item::Fill {
                rect: box_rect,
                color: self
                    .colors
                    .text
                    .alpha(if self.dark { 0.035 } else { 0.020 }),
                radius: 8.0,
            },
        );
        out.items.insert(
            first + 1,
            Item::path(
                rounded_frame(box_rect, 8.0),
                1.0,
                self.colors
                    .border
                    .alpha(if self.dark { 0.30 } else { 0.36 }),
            ),
        );
        link(box_rect, RAW, &mut out.items);
        height + 4.0
    }

    fn property_rows(
        &mut self,
        rows: &[Vec<Inline>],
        area: Rect,
        env: Env,
        strings: &PropertyStrings<'_>,
        out: &mut Out,
    ) -> f32 {
        let size = self.base * 0.83;
        let height = (size * 2.04).round().max(26.0);
        let label_width = (area.w * 0.25).clamp(108.0, size * 11.5);
        let mut y = area.y;
        for row in rows {
            let [label, value] = row.as_slice() else {
                continue;
            };
            let kind_token = label.links.first().map(String::as_str).unwrap_or("text");
            if let Some(encoded) = value.links.first().and_then(|u| u.strip_prefix(YAML_NODE))
                && let Some(node) = YamlNode::decode(encoded)
            {
                let top_index = value
                    .links
                    .get(1)
                    .and_then(|u| u.strip_prefix(PROPERTY))
                    .and_then(|s| s.strip_prefix("complex:"))
                    .and_then(|s| s.parse::<usize>().ok());
                let path = [PathStep::Key(label.text.clone())];
                let consumed = self.draw_yaml_node_row(
                    &label.text,
                    &node,
                    &path,
                    top_index,
                    0,
                    area,
                    y,
                    height,
                    label_width,
                    size,
                    strings,
                    out,
                );
                y += consumed + 2.0;
                continue;
            }

            let kind = Kind::from_id(kind_token).unwrap_or(Kind::Text);
            let node_icon = match kind_token {
                KIND_MAP => NodeIcon::Map,
                KIND_SEQ => NodeIcon::List,
                _ => NodeIcon::from(kind),
            };
            let (x, width) = (area.x, area.w);
            let icon = Rect::new(x, y, (size * 1.9).min(label_width), height);
            let name = Rect::new(icon.right(), y, (label_width - icon.w).max(0.0), height);
            let delete = Rect::new(area.right() - height, y, height, height);
            let cell = Rect::new(name.right(), y, (delete.x - name.right()).max(0.0), height);
            let start = out.items.len();
            let mut row_height = height;
            let index = value
                .links
                .first()
                .and_then(|target| target.strip_prefix(PROPERTY));
            if let Some(index) = index {
                link(name, format!("{PROPERTY}name:{index}"), &mut out.items);
                link(icon, format!("{PROPERTY}type:{index}"), &mut out.items);
            }
            node_icon_stroke(
                node_icon,
                (x + icon.w * 0.45, y + height * 0.5),
                size * 0.84,
                self.colors.muted.alpha(0.75),
                &mut out.items,
            );
            self.property_text(&label.text, name, size, self.colors.muted, &mut out.items);
            if let Some(index) = index {
                if matches!(kind, Kind::List | Kind::MultiSelect) {
                    row_height =
                        self.property_list(&value.links[1..], index, cell, size, &mut out.items);
                } else if kind == Kind::Checkbox {
                    property_switch_circle(
                        self.accent,
                        self.colors.border,
                        self.dark,
                        (cell.x + 11.0, cell.y + cell.h * 0.5),
                        value.text == "☑",
                        size,
                        &mut out.items,
                    );
                } else if kind == Kind::Select
                    && let Some(label) = value.links.get(1)
                {
                    let chip_h = (size + 8.5).round().max(22.0);
                    let w = (self.frame.measure(FontKind::Ui, size, label) + 18.0)
                        .min((cell.w - 8.0).max(0.0));
                    let chip = Rect::new(cell.x + 4.0, cell.y + (cell.h - chip_h) * 0.5, w, chip_h);
                    tree::draw_capsule_fill(self, chip, 1, chip_h * 0.5, &mut out.items);
                    self.property_text_inset(
                        label,
                        chip,
                        9.0,
                        size,
                        self.colors.text,
                        &mut out.items,
                    );
                } else if kind == Kind::Number {
                    let text = value.text.replace(['\r', '\n'], " ");
                    let (text, color) = if text.is_empty() {
                        (strings.empty, self.colors.muted.alpha(0.45))
                    } else {
                        (text.as_str(), env.color)
                    };
                    if text == strings.empty {
                        self.property_text(text, cell, size, color, &mut out.items);
                    } else {
                        self.property_mono_inset(
                            text,
                            cell,
                            4.0,
                            size * 0.94,
                            color,
                            &mut out.items,
                        );
                    }
                } else {
                    let text = value.text.replace(['\r', '\n'], " ");
                    let (text, color) = if text.is_empty() {
                        (strings.empty, self.colors.muted.alpha(0.45))
                    } else if kind == Kind::Link {
                        (text.as_str(), self.accent)
                    } else {
                        (text.as_str(), env.color)
                    };
                    self.property_text(text, cell, size, color, &mut out.items);
                }
                link(
                    Rect {
                        h: row_height,
                        ..cell
                    },
                    value.links[0].as_str(),
                    &mut out.items,
                );
                link(delete, format!("{PROPERTY}delete:{index}"), &mut out.items);
                out.items.insert(
                    start,
                    Item::Link {
                        rect: Rect::new(x, y, width, row_height),
                        url: format!("{PROPERTY}row:{index}").into(),
                        underline: None,
                    },
                );
            } else {
                self.property_text(&value.text, cell, size, self.colors.muted, &mut out.items);
            }
            y += row_height + 2.0;
        }
        (y - area.y - 2.0).max(0.0)
    }

    fn property_list(
        &mut self,
        labels: &[String],
        index: &str,
        cell: Rect,
        size: f32,
        items: &mut Vec<Item>,
    ) -> f32 {
        let gap = 5.0;
        let chip_h = (size + 8.5).round().max(22.0);
        let inset = 4.0;
        let glyph_w = 13.0;
        let close = (size + 2.0).max(15.0);
        let mut x = cell.x + inset;
        let mut y = cell.y + (cell.h - chip_h) * 0.5;
        let right = cell.right() - inset;
        let icon_color = self.colors.muted.alpha(0.58);
        for (i, label) in labels.iter().enumerate() {
            let w = (self.frame.measure(FontKind::Ui, size, label)
                + glyph_w
                + inset * 2.0
                + close
                + 2.0)
                .min((right - cell.x - inset).max(0.0));
            if x > cell.x + inset && x + w > right {
                x = cell.x + inset;
                y += cell.h;
            }
            let chip = Rect::new(x, y, w, chip_h);
            tree::draw_capsule_fill(self, chip, 1, chip_h * 0.5, items);
            let cy = chip.y + chip.h * 0.5;
            if w > glyph_w + close {
                node_icon_stroke(
                    NodeIcon::Text,
                    (chip.x + 11.0, cy),
                    size * 0.70,
                    icon_color,
                    items,
                );
            }
            let text_x = if w > glyph_w + close {
                chip.x + 17.0
            } else {
                chip.x + 4.0
            };
            let text_w = (chip.right() - text_x - close + 2.0).max(0.0);
            self.property_text_inset(
                label,
                Rect::new(text_x, chip.y, text_w, chip.h),
                3.0,
                size,
                self.colors.text,
                items,
            );
            // Keep trailing delete hit target; view draws the subtle `×` on hover only.
            let remove_w = (close + 2.0).min(w);
            let remove = Rect::new(chip.right() - remove_w, y, remove_w, chip_h);
            link(remove, format!("{PROPERTY}item:{index}:{i}"), items);
            x += w + gap;
        }
        // Keep space to enter an item even after a long chip at the edge of the column.
        let input_width = (cell.w * 0.42).min(size * 8.0);
        if x > cell.x + inset && x + input_width > right {
            x = cell.x + inset;
            y += cell.h;
        }
        let add = Rect::new(x, y, (right - x).clamp(0.0, chip_h), chip_h);
        let hit = Rect::new(add.x, add.y - (cell.h - chip_h) * 0.5, add.w, cell.h);
        link(hit, format!("{PROPERTY}list:{index}"), items);
        control_icon(add, Control::Add, self.colors.muted.alpha(0.72), items);
        y - cell.y + chip_h + (cell.h - chip_h) * 0.5
    }

    pub(super) fn property_text(
        &mut self,
        text: &str,
        rect: Rect,
        size: f32,
        color: Color,
        items: &mut Vec<Item>,
    ) {
        self.property_text_inset(text, rect, 4.0, size, color, items);
    }

    pub(super) fn property_mono_inset(
        &mut self,
        text: &str,
        rect: Rect,
        pad_x: f32,
        size: f32,
        color: Color,
        items: &mut Vec<Item>,
    ) {
        self.property_text_font_inset(FontKind::Mono, text, rect, pad_x, size, color, items);
    }

    pub(super) fn property_text_inset(
        &mut self,
        text: &str,
        rect: Rect,
        pad_x: f32,
        size: f32,
        color: Color,
        items: &mut Vec<Item>,
    ) {
        self.property_text_font_inset(FontKind::Ui, text, rect, pad_x, size, color, items);
    }

    #[allow(clippy::too_many_arguments)]
    fn property_text_font_inset(
        &mut self,
        font: FontKind,
        text: &str,
        rect: Rect,
        pad_x: f32,
        size: f32,
        color: Color,
        items: &mut Vec<Item>,
    ) {
        let room = rect.w - pad_x * 2.0;
        if room <= 0.0 {
            return;
        }
        let text: Arc<str> = if self.frame.measure(font, size, text) <= room {
            text.into()
        } else {
            let mut used = self.frame.measure(font, size, "…");
            let mut end = 0;
            for (i, ch) in text.char_indices() {
                used += self.frame.measure(font, size, ch.encode_utf8(&mut [0; 4]));
                if used > room {
                    break;
                }
                end = i + ch.len_utf8();
            }
            format!("{}…", &text[..end]).into()
        };
        let metrics = self.frame.metrics(font, size);
        items.push(Item::Text {
            x: rect.x + pad_x,
            baseline: rect.y + (rect.h + metrics.ascent - metrics.descent) * 0.5,
            text,
            font,
            faux: Faux::default(),
            size,
            color,
            span: None,
        });
    }
}

pub(super) fn property_switch_circle(
    accent: Color,
    border: Color,
    dark: bool,
    (cx, cy): (f32, f32),
    checked: bool,
    size: f32,
    items: &mut Vec<Item>,
) {
    let r = (size * 0.54).clamp(6.0, 8.0);
    if checked {
        let rect = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
        items.push(Item::Fill {
            rect,
            color: accent,
            radius: r,
        });
        let w = r * 0.85;
        items.push(Item::path(
            vec![
                Stroke::Line(cx - w * 0.55, cy + w * 0.05, cx - w * 0.12, cy + w * 0.48),
                Stroke::Line(cx - w * 0.12, cy + w * 0.48, cx + w * 0.62, cy - w * 0.42),
            ],
            1.4,
            Color::hex(0xffffff),
        ));
    } else {
        items.push(Item::path(
            vec![Stroke::Circle(cx, cy, r)],
            1.2,
            border.alpha(if dark { 0.72 } else { 0.84 }),
        ));
    }
}

pub(super) fn node_icon_stroke(
    kind: NodeIcon,
    (x, y): (f32, f32),
    size: f32,
    color: Color,
    items: &mut Vec<Item>,
) {
    let s = size / 2.0;
    let line = |ax: f32, ay: f32, bx: f32, by: f32| {
        Stroke::Line(x + ax * s, y + ay * s, x + bx * s, y + by * s)
    };
    let square = |top| {
        vec![
            line(-0.82, top, 0.82, top),
            line(0.82, top, 0.82, 0.80),
            line(0.82, 0.80, -0.82, 0.80),
            line(-0.82, 0.80, -0.82, top),
        ]
    };
    let strokes = match kind {
        NodeIcon::Date => [
            square(-0.62),
            vec![
                line(-0.82, -0.16, 0.82, -0.16),
                line(-0.42, -0.88, -0.42, -0.42),
                line(0.42, -0.88, 0.42, -0.42),
            ],
        ]
        .concat(),
        NodeIcon::Select => vec![
            Stroke::Circle(x, y, s * 0.84),
            line(-0.34, -0.10, 0.0, 0.26),
            line(0.0, 0.26, 0.34, -0.10),
        ],
        NodeIcon::Checkbox => vec![
            Stroke::Circle(x, y, s * 0.84),
            line(-0.36, 0.02, -0.08, 0.32),
            line(-0.08, 0.32, 0.40, -0.28),
        ],
        NodeIcon::List => vec![
            line(-0.32, -0.76, -0.72, -0.76),
            line(-0.72, -0.76, -0.72, 0.76),
            line(-0.72, 0.76, -0.32, 0.76),
            line(0.32, -0.76, 0.72, -0.76),
            line(0.72, -0.76, 0.72, 0.76),
            line(0.72, 0.76, 0.32, 0.76),
        ],
        NodeIcon::Map => vec![
            line(-0.26, -0.78, -0.58, -0.78),
            line(-0.58, -0.78, -0.58, -0.18),
            line(-0.58, -0.18, -0.84, 0.0),
            line(-0.84, 0.0, -0.58, 0.18),
            line(-0.58, 0.18, -0.58, 0.78),
            line(-0.58, 0.78, -0.26, 0.78),
            line(0.26, -0.78, 0.58, -0.78),
            line(0.58, -0.78, 0.58, -0.18),
            line(0.58, -0.18, 0.84, 0.0),
            line(0.84, 0.0, 0.58, 0.18),
            line(0.58, 0.18, 0.58, 0.78),
            line(0.58, 0.78, 0.26, 0.78),
        ],
        NodeIcon::Url => vec![
            line(-0.70, 0.70, 0.64, -0.64),
            line(-0.14, -0.64, 0.64, -0.64),
            line(0.64, -0.64, 0.64, 0.14),
        ],
        NodeIcon::Text => vec![line(-0.76, -0.58, 0.76, -0.58), line(0.0, -0.58, 0.0, 0.76)],
        NodeIcon::Number => vec![
            line(-0.24, -0.78, -0.48, 0.78),
            line(0.48, -0.78, 0.24, 0.78),
            line(-0.74, -0.24, 0.80, -0.24),
            line(-0.80, 0.24, 0.74, 0.24),
        ],
    };
    items.push(Item::path(strokes, 1.15, color));
}

#[derive(Clone, Copy)]
pub(super) enum Control {
    Collapse,
    Expand,
    Source,
    Add,
}

pub(super) fn control_icon(rect: Rect, icon: Control, color: Color, items: &mut Vec<Item>) {
    if rect.w < 10.0 || rect.h < 10.0 {
        return;
    }
    let x = (rect.x + rect.w * 0.5).round();
    let y = (rect.y + rect.h * 0.5).round();
    let line = |a, b, c, d| Stroke::Line(x + a, y + b, x + c, y + d);
    let strokes = match icon {
        Control::Collapse => vec![line(-3.5, -1.5, 0.0, 2.0), line(0.0, 2.0, 3.5, -1.5)],
        Control::Expand => vec![line(-1.5, -3.5, 2.0, 0.0), line(2.0, 0.0, -1.5, 3.5)],
        Control::Add => vec![line(-3.5, 0.0, 3.5, 0.0), line(0.0, -3.5, 0.0, 3.5)],
        Control::Source => vec![
            line(-2.2, -3.2, -5.0, 0.0),
            line(-5.0, 0.0, -2.2, 3.2),
            line(-0.8, 3.8, 0.8, -3.8),
            line(2.2, -3.2, 5.0, 0.0),
            line(5.0, 0.0, 2.2, 3.2),
        ],
    };
    items.push(Item::path(strokes, 1.2, color));
}

pub(super) fn link(rect: Rect, url: impl Into<Arc<str>>, items: &mut Vec<Item>) {
    if rect.w > 0.0 && rect.h > 0.0 {
        items.push(Item::Link {
            rect,
            url: url.into(),
            underline: None,
        });
    }
}
