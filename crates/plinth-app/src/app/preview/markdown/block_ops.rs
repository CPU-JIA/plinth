//! 实时 Markdown 左侧块级手柄、块级选区、原子拖拽重排与边缘框选交互。

use std::ops::Range;

use plinth_core::Selection;
use plinth_editor::DocumentId;
use plinth_preview::markdown::blocks::{self, BlockUnit, BlockUnitKind, DropTarget};
use plinth_render::Rect;
use plinth_richtext::EditPlan;

use crate::app::{App, Drag, Focus};

const DRAG_THRESHOLD: f32 = 4.0;

/// 当前帧排版出来的单个可操作块或列表项命中框与手柄位置。
#[derive(Clone, Debug)]
pub(crate) struct BlockHit {
    pub(crate) unit: BlockUnit,
    pub(crate) rect: Rect,
    pub(crate) handle: Rect,
}

/// 临时块级选区（点击/Shift-点击手柄或边缘框选产生；输入或点正文即消散）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BlockSelection {
    pub(crate) doc: DocumentId,
    pub(crate) revision: u64,
    pub(crate) anchor: Range<usize>,
    pub(crate) ranges: Vec<Range<usize>>,
}

impl BlockSelection {
    pub(crate) fn matches(&self, doc: DocumentId, revision: u64) -> bool {
        self.doc == doc && self.revision == revision && !self.ranges.is_empty()
    }

    pub(crate) fn contains(&self, range: &Range<usize>) -> bool {
        self.ranges.iter().any(|r| r == range)
    }
}

/// 块拖拽期间计算出的实时插入线位置与结构上下文。
#[derive(Clone, Debug)]
pub(crate) struct DropSlot {
    pub(crate) target: DropTarget,
    pub(crate) line_y: f32,
    pub(crate) indent_depth: usize,
}

/// 正在拖动左侧块级手柄的状态。
#[derive(Clone, Debug)]
pub(crate) struct BlockDrag {
    pub(crate) doc: DocumentId,
    pub(crate) revision: u64,
    pub(crate) ranges: Vec<Range<usize>>,
    pub(crate) start: (f32, f32),
    pub(crate) current: (f32, f32),
    pub(crate) dragging: bool,
    pub(crate) drop: Option<DropSlot>,
    pub(crate) clicked_unit: BlockUnit,
}

/// 在正文左右空白边缘拖拽框选多块时的状态。
#[derive(Clone, Debug)]
pub(crate) struct MarginMarquee {
    pub(crate) doc: DocumentId,
    pub(crate) revision: u64,
    pub(crate) start: (f32, f32),
    pub(crate) current: (f32, f32),
    pub(crate) active: bool,
}

impl MarginMarquee {
    pub(crate) fn rect(&self) -> Rect {
        let x0 = self.start.0.min(self.current.0);
        let y0 = self.start.1.min(self.current.1);
        let x1 = self.start.0.max(self.current.0);
        let y1 = self.start.1.max(self.current.1);
        Rect::new(x0, y0, (x1 - x0).max(1.0), (y1 - y0).max(1.0))
    }
}

/// 挂载在 [`super::MarkdownPreview`] 上的块交互状态。
#[derive(Default)]
pub(crate) struct BlockUiState {
    pub(crate) hits: Vec<BlockHit>,
    pub(crate) body_x: Option<(f32, f32)>,
    pub(crate) hover_unit: Option<Range<usize>>,
    pub(crate) hover_on_handle: bool,
    pub(crate) selection: Option<BlockSelection>,
    pub(crate) drag: Option<BlockDrag>,
    pub(crate) marquee: Option<MarginMarquee>,
}

impl BlockUiState {
    pub(crate) fn clear(&mut self) {
        self.hits.clear();
        self.body_x = None;
        self.hover_unit = None;
        self.hover_on_handle = false;
        self.selection = None;
        self.drag = None;
        self.marquee = None;
    }

    pub(crate) fn clear_selection(&mut self) {
        self.selection = None;
    }
}

impl App {
    /// 当前与活动文档及版本号匹配的临时块选区。
    pub(crate) fn active_block_selection(&self) -> Option<BlockSelection> {
        let doc = self.editor.active()?;
        let sel = self.preview.markdown.blocks.selection.as_ref()?;
        sel.matches(doc.id, doc.revision).then(|| sel.clone())
    }

    /// 命中当前可见块手柄时返回 `blocks.hits` 下标。
    pub(crate) fn block_handle_at(&self, x: f32, y: f32) -> Option<usize> {
        if !self.markdown_live() || !self.preview.markdown.area.contains(x, y) {
            return None;
        }
        let state = &self.preview.markdown.blocks;
        let sel = self.active_block_selection();
        let hovered = state.hover_unit.as_ref();
        // 从窄/深层项向顶层匹配，便于精准命中嵌套列表子项手柄。
        state
            .hits
            .iter()
            .enumerate()
            .rev()
            .find(|(_, hit)| {
                let visible = hovered == Some(&hit.unit.range)
                    || sel.as_ref().is_some_and(|s| s.contains(&hit.unit.range));
                visible && hit.handle.inset(-2.0, -2.0).contains(x, y)
            })
            .map(|(i, _)| i)
    }

    /// 鼠标在实时预览内移动时更新左侧块手柄悬停状态。
    pub(crate) fn update_block_hover(&mut self, x: f32, y: f32) {
        if !self.markdown_live()
            || !self.preview.markdown.area.contains(x, y)
            || self.overlays.context_menu.is_some()
            || self.overlays.picker.open
            || self.hits.suggest_card.is_some_and(|c| c.contains(x, y))
        {
            let changed = self.preview.markdown.blocks.hover_unit.take().is_some()
                || self.preview.markdown.blocks.hover_on_handle;
            self.preview.markdown.blocks.hover_on_handle = false;
            if changed {
                self.request_redraw();
            }
            return;
        }
        let next_handle = self.block_handle_at(x, y);
        let next_unit = if let Some(idx) = next_handle {
            self.preview
                .markdown
                .blocks
                .hits
                .get(idx)
                .map(|h| h.unit.range.clone())
        } else {
            self.preview
                .markdown
                .blocks
                .hits
                .iter()
                .filter(|h| y >= h.rect.y - 2.0 && y <= h.rect.bottom() + 2.0)
                .min_by(|a, b| a.rect.h.total_cmp(&b.rect.h))
                .map(|h| h.unit.range.clone())
        };
        let on_handle = next_handle.is_some();
        let state = &mut self.preview.markdown.blocks;
        if state.hover_unit != next_unit || state.hover_on_handle != on_handle {
            state.hover_unit = next_unit;
            state.hover_on_handle = on_handle;
            self.request_redraw();
        }
    }

    /// 左键按下块手柄：进入 `Drag::BlockHandle` 准备状态（短按选中，拖过 4px 重排）。
    pub(in crate::app) fn start_block_handle_press(
        &mut self,
        hit_idx: usize,
        start: (f32, f32),
    ) -> bool {
        if !self.markdown_live() {
            return false;
        }
        let Some(hit) = self.preview.markdown.blocks.hits.get(hit_idx).cloned() else {
            return false;
        };
        let Some(doc) = self.editor.active() else {
            return false;
        };
        let (doc_id, rev) = (doc.id, doc.revision);
        let ranges = if let Some(sel) = self.active_block_selection()
            && sel.contains(&hit.unit.range)
        {
            sel.ranges
        } else {
            vec![hit.unit.range.clone()]
        };
        self.focus = Focus::Editor;
        self.preview.markdown.table_selection = None;
        self.preview.markdown.selection = None;
        self.preview.markdown.blocks.drag = Some(BlockDrag {
            doc: doc_id,
            revision: rev,
            ranges,
            start,
            current: start,
            dragging: false,
            drop: None,
            clicked_unit: hit.unit,
        });
        self.pointer.drag = Drag::BlockHandle;
        self.request_redraw();
        true
    }

    /// 拖动块手柄过程：超过 `4px` 后追踪最近的插入线槽位。
    pub(in crate::app) fn drag_block_handle(&mut self, x: f32, y: f32) {
        let Some(mut drag) = self.preview.markdown.blocks.drag.take() else {
            return;
        };
        drag.current = (x, y);
        if !drag.dragging && (x - drag.start.0).hypot(y - drag.start.1) > DRAG_THRESHOLD {
            drag.dragging = true;
        }
        if drag.dragging {
            drag.drop = self.compute_drop_slot(&drag, y);
        }
        self.preview.markdown.blocks.drag = Some(drag);
        self.request_redraw();
    }

    fn compute_drop_slot(&self, drag: &BlockDrag, y: f32) -> Option<DropSlot> {
        let doc = self.editor.active()?;
        if doc.id != drag.doc || doc.revision != drag.revision {
            return None;
        }
        let rope = doc.text().rope()?;
        let source = rope.to_string();
        let hits = &self.preview.markdown.blocks.hits;
        if hits.is_empty() {
            return None;
        }

        let norm = blocks::normalize_ranges(&drag.ranges);
        let single_src_kind = if norm.len() == 1 {
            Some(drag.clicked_unit.kind)
        } else {
            None
        };

        let mut best: Option<(f32, DropSlot)> = None;
        let mut consider = |dist: f32, target: DropTarget, line_y: f32, indent_depth: usize| {
            let ins = target.insert_at;
            if norm.iter().any(|r| ins > r.start && ins < r.end) {
                return;
            }
            if norm.len() == 1 {
                let r = &norm[0];
                let between = if ins <= r.start {
                    source.get(ins..r.start)
                } else {
                    source.get(r.end..ins)
                };
                let same_kind = match (single_src_kind, target.list_context) {
                    (Some(BlockUnitKind::ListItem { indent, .. }), Some((di, _))) => indent == di,
                    (Some(BlockUnitKind::TopBlock), None) => true,
                    _ => false,
                };
                if same_kind && between.is_some_and(|s| s.trim().is_empty()) {
                    return;
                }
            }
            if best.as_ref().is_none_or(|(d, _)| dist < *d) {
                best = Some((
                    dist,
                    DropSlot {
                        target,
                        line_y,
                        indent_depth,
                    },
                ));
            }
        };

        for hit in hits {
            let (list_ctx, depth) = match hit.unit.kind {
                BlockUnitKind::ListItem { indent, marker } => {
                    (Some((indent, marker)), hit.unit.list_depth)
                }
                BlockUnitKind::TopBlock => (None, 0),
            };
            consider(
                (y - hit.rect.y).abs(),
                DropTarget {
                    insert_at: hit.unit.range.start,
                    list_context: list_ctx,
                },
                hit.rect.y - 1.5,
                depth,
            );
            consider(
                (y - hit.rect.bottom()).abs(),
                DropTarget {
                    insert_at: hit.unit.range.end,
                    list_context: list_ctx,
                },
                hit.rect.bottom() + 1.5,
                depth,
            );
        }
        best.map(|(_, slot)| slot)
    }

    /// 松开鼠标完成块手柄操作：短按选中（含 Shift 范围扩展），拖动则提交原子重排。
    pub(in crate::app) fn finish_block_handle_drag(&mut self) {
        let Some(drag) = self.preview.markdown.blocks.drag.take() else {
            return;
        };
        if drag.dragging {
            if let Some(slot) = drag.drop {
                let _ = self.apply_block_move(&drag.ranges, &slot.target);
            }
            self.request_redraw();
            return;
        }

        // 短按（未超出拖拽阈值）：切换或 Shift 扩展临时块选区。
        let shift = self.pointer.modifiers.shift_key();
        let clicked = drag.clicked_unit.range;
        let next = if shift
            && let Some(prev) = self.active_block_selection()
            && prev.doc == drag.doc
            && prev.revision == drag.revision
        {
            let lo = prev.anchor.start.min(clicked.start);
            let hi = prev.anchor.end.max(clicked.end);
            let ranges = self
                .preview
                .markdown
                .blocks
                .hits
                .iter()
                .filter(|h| h.unit.range.start >= lo && h.unit.range.end <= hi)
                .map(|h| h.unit.range.clone())
                .collect::<Vec<_>>();
            let ranges = blocks::normalize_ranges(&ranges);
            BlockSelection {
                doc: drag.doc,
                revision: drag.revision,
                anchor: prev.anchor,
                ranges: if ranges.is_empty() {
                    vec![clicked]
                } else {
                    ranges
                },
            }
        } else {
            BlockSelection {
                doc: drag.doc,
                revision: drag.revision,
                anchor: clicked.clone(),
                ranges: vec![clicked],
            }
        };
        if let Some(caret) = next.ranges.first().map(|r| r.start)
            && let Some(doc) = self.editor.active_mut()
            && let Some(rope) = doc.text().rope()
        {
            let pos = rope.byte_to_char(caret.min(rope.len_bytes()));
            doc.collapse_selections();
            doc.selection = Selection::point(pos);
        }
        self.preview.markdown.blocks.selection = Some(next);
        self.request_redraw();
    }

    /// 在内容区外侧空白边距单击或按下时清理旧选区，并尝试启动多块框选。
    pub(in crate::app) fn click_live_margin(&mut self, x: f32, y: f32) {
        let cleared = self.preview.markdown.table_selection.take().is_some()
            || self.preview.markdown.blocks.selection.take().is_some();
        if !self.try_start_margin_marquee(x, y) && cleared {
            self.request_redraw();
        }
    }

    /// 在左右空白边距按下时尝试开启多块框选（真正拖动 >4px 才激活框选，短按回退为正文落光标）。
    pub(in crate::app) fn try_start_margin_marquee(&mut self, x: f32, y: f32) -> bool {
        if !self.markdown_live() || !self.pointer.modifiers.is_empty() {
            return false;
        }
        let Some((body_left, body_right)) = self.preview.markdown.blocks.body_x else {
            return false;
        };
        let area = self.preview.markdown.area;
        if !area.contains(x, y) || (x >= body_left - 2.0 && x <= body_right + 2.0) {
            return false;
        }
        if let Some(first) = self.preview.markdown.blocks.hits.first()
            && y < first.rect.y - 4.0
        {
            return false;
        }
        let Some(doc) = self.editor.active() else {
            return false;
        };
        self.focus = Focus::Editor;
        self.preview.markdown.table_selection = None;
        self.preview.markdown.selection = None;
        self.preview.markdown.blocks.clear_selection();
        self.preview.markdown.blocks.marquee = Some(MarginMarquee {
            doc: doc.id,
            revision: doc.revision,
            start: (x, y),
            current: (x, y),
            active: false,
        });
        self.pointer.drag = Drag::MarginMarquee;
        self.request_redraw();
        true
    }

    /// 更新边缘框选矩形，并实时选中相交的所有顶层块单元。
    pub(in crate::app) fn drag_margin_marquee(&mut self, x: f32, y: f32) {
        let Some(mut marquee) = self.preview.markdown.blocks.marquee.take() else {
            return;
        };
        marquee.current = (x, y);
        if !marquee.active && (x - marquee.start.0).hypot(y - marquee.start.1) > DRAG_THRESHOLD {
            marquee.active = true;
        }
        if marquee.active {
            let rect = marquee.rect();
            let selected: Vec<Range<usize>> = self
                .preview
                .markdown
                .blocks
                .hits
                .iter()
                .filter(|h| {
                    h.unit.list_depth == 0 && h.rect.bottom() >= rect.y && h.rect.y <= rect.bottom()
                })
                .map(|h| h.unit.range.clone())
                .collect();
            let norm = blocks::normalize_ranges(&selected);
            if norm.is_empty() {
                self.preview.markdown.blocks.selection = None;
            } else if let Some(anchor) = norm.first().cloned() {
                self.preview.markdown.blocks.selection = Some(BlockSelection {
                    doc: marquee.doc,
                    revision: marquee.revision,
                    anchor,
                    ranges: norm,
                });
            }
        }
        self.preview.markdown.blocks.marquee = Some(marquee);
        self.request_redraw();
    }

    /// 结束边缘框选：未产生拖动则视为普通单击，转交实时正文点击定位光标。
    pub(in crate::app) fn finish_margin_marquee(&mut self) {
        let Some(marquee) = self.preview.markdown.blocks.marquee.take() else {
            return;
        };
        if !marquee.active {
            if self.preview.markdown.in_content(marquee.start.0) {
                self.click_live_inner(marquee.start.0, marquee.start.1, Some(1), false);
            }
        } else if let Some(caret) = self
            .active_block_selection()
            .and_then(|s| s.ranges.first().map(|r| r.start))
            && let Some(doc) = self.editor.active_mut()
            && let Some(rope) = doc.text().rope()
        {
            let pos = rope.byte_to_char(caret.min(rope.len_bytes()));
            doc.collapse_selections();
            doc.selection = Selection::point(pos);
        }
        self.request_redraw();
    }

    /// 以单步原子事务将选定块移动到目标槽位 `target`。
    pub(crate) fn apply_block_move(
        &mut self,
        ranges: &[Range<usize>],
        target: &DropTarget,
    ) -> bool {
        self.parse_markdown_inline();
        let Some(doc) = self.editor.active() else {
            return false;
        };
        let Some(rope) = doc.text().rope() else {
            return false;
        };
        let Some(parsed) = self
            .preview
            .markdown
            .parsed
            .as_ref()
            .filter(|_| self.preview.markdown.doc == Some(doc.id))
            .cloned()
        else {
            return false;
        };
        let crlf = doc.line_ending == plinth_core::LineEnding::CrLf;
        let source = rope.to_string();
        let Some((diff_bytes, replacement, caret_abs)) =
            blocks::plan_move_units(&source, &parsed, ranges, target, crlf)
        else {
            return false;
        };
        let plan = build_byte_diff_plan(rope, &diff_bytes, &replacement, caret_abs, true);
        self.preview.markdown.blocks.clear();
        self.focus = Focus::Editor;
        let applied = self.apply_edit_plan(plan, false);
        if applied {
            self.finish_live_edit();
            self.reset_blink();
        }
        applied
    }

    /// 原子删除当前临时块选区中的所有块。
    pub(crate) fn delete_block_selection(&mut self) -> bool {
        let Some(sel) = self.active_block_selection() else {
            return false;
        };
        self.parse_markdown_inline();
        let Some(doc) = self.editor.active() else {
            return false;
        };
        let Some(rope) = doc.text().rope() else {
            return false;
        };
        let Some(parsed) = self
            .preview
            .markdown
            .parsed
            .as_ref()
            .filter(|_| self.preview.markdown.doc == Some(doc.id))
            .cloned()
        else {
            return false;
        };
        let crlf = doc.line_ending == plinth_core::LineEnding::CrLf;
        let source = rope.to_string();
        let Some((diff_bytes, replacement, caret_abs)) =
            blocks::plan_delete_units(&source, &parsed, &sel.ranges, crlf)
        else {
            return false;
        };
        let plan = build_byte_diff_plan(rope, &diff_bytes, &replacement, caret_abs, false);
        self.preview.markdown.blocks.clear();
        self.focus = Focus::Editor;
        let applied = self.apply_edit_plan(plan, false);
        if applied {
            self.finish_live_edit();
            self.reset_blink();
        }
        applied
    }

    /// 复制或剪切当前块级选区的原始 Markdown。
    pub(in crate::app) fn copy_block_selection(&mut self, cut: bool) -> bool {
        let Some(sel) = self.active_block_selection() else {
            return false;
        };
        let Some(rope) = self.editor.active().and_then(|d| d.text().rope()) else {
            return false;
        };
        let source = rope.to_string();
        let md = blocks::extract_units_markdown(&source, &sel.ranges);
        if md.is_empty() {
            return false;
        }
        self.set_clipboard(md, false);
        self.flash(plinth_i18n::t!("editor-selection-copied"));
        if cut {
            return self.delete_block_selection();
        }
        true
    }
}

fn build_byte_diff_plan(
    rope: &ropey::Rope,
    diff_bytes: &Range<usize>,
    replacement_native: &str,
    caret_abs_in_rebuilt: usize,
    slide: bool,
) -> EditPlan {
    let char_start = rope.byte_to_char(diff_bytes.start.min(rope.len_bytes()));
    let char_end = rope.byte_to_char(diff_bytes.end.min(rope.len_bytes()));
    let mid_end = diff_bytes.start + replacement_native.len();
    let caret_char = if caret_abs_in_rebuilt <= diff_bytes.start {
        rope.byte_to_char(caret_abs_in_rebuilt.min(rope.len_bytes()))
    } else if caret_abs_in_rebuilt <= mid_end {
        let mut d = caret_abs_in_rebuilt - diff_bytes.start;
        while d > 0 && !replacement_native.is_char_boundary(d) {
            d -= 1;
        }
        char_start + replacement_native[..d].chars().count()
    } else {
        let tail_delta = caret_abs_in_rebuilt - mid_end;
        let orig_tail = (diff_bytes.end + tail_delta).min(rope.len_bytes());
        char_start
            + replacement_native.chars().count()
            + rope.byte_to_char(orig_tail).saturating_sub(char_end)
    };
    EditPlan {
        replace: char_start..char_end,
        insert: replacement_native.replace("\r\n", "\n"),
        selection: Selection::point(caret_char),
        paste: true,
        slide,
    }
}
