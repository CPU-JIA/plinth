//! Recursive interactive tree & concentric monochrome capsule layout for YAML front matter.

use super::{
    Control, NodeIcon, PropertyStrings, control_icon, link, node_icon_stroke,
    property_switch_circle,
};
use crate::{Cx, FontKind, Item, Out, Rect, rounded_frame};
use plinth_preview::markdown::properties::path::{PathStep, encode_path};
use plinth_preview::markdown::properties::{
    NESTED_ADD_ITEM, NESTED_ADD_KEY, NESTED_BOOL, NESTED_DEL, NESTED_KEY, NESTED_TYPE, NESTED_VAL,
    PROPERTY, YamlNode,
};

/// Vertical indent per nesting level (logical pixels).
pub(super) const TREE_INDENT: f32 = 20.0;

/// Draw a depth-stepped monochrome capsule matching the container depth tonal ramp.
pub(super) fn draw_capsule_fill(
    cx: &Cx<'_, '_>,
    rect: Rect,
    depth: usize,
    radius: f32,
    items: &mut Vec<Item>,
) {
    let tint = if cx.dark {
        match depth {
            0 | 1 => 0.068,
            2 => 0.040,
            3 => 0.020,
            _ => 0.0,
        }
    } else {
        match depth {
            0 | 1 => 0.054,
            2 => 0.030,
            3 => 0.012,
            _ => 0.0,
        }
    };
    if tint > 0.0 {
        items.push(Item::Fill {
            rect,
            color: cx.colors.text.alpha(tint),
            radius,
        });
    }
    let border_alpha = if cx.dark { 0.16 } else { 0.11 };
    items.push(Item::path(
        rounded_frame(rect, radius),
        1.0,
        cx.colors.text.alpha(border_alpha),
    ));
}

fn flow_value_height(node: &YamlNode, size: f32) -> f32 {
    let leaf_h = (size + 8.5).round().max(22.0);
    match node {
        YamlNode::Seq {
            items, flow: true, ..
        } if items.iter().any(|c| !c.is_scalar()) => leaf_h + 6.0,
        YamlNode::Map {
            entries,
            flow: true,
        } if entries.iter().any(|(_, v)| v.is_flow()) => leaf_h + 12.0,
        YamlNode::Map { flow: true, .. } => leaf_h + 6.0,
        _ => leaf_h,
    }
}

fn push_step(path: &[PathStep], step: PathStep) -> Vec<PathStep> {
    let mut next = path.to_vec();
    next.push(step);
    next
}

impl Cx<'_, '_> {
    fn measure_scalar_value(&mut self, node: &YamlNode, empty_label: &str, size: f32) -> f32 {
        let s = size * 0.94;
        match node {
            YamlNode::Null => self.frame.measure(FontKind::Ui, s, empty_label),
            YamlNode::Bool(_) => 18.0,
            YamlNode::Number(n) => self.frame.measure(FontKind::Mono, s * 0.94, n),
            YamlNode::Text(t) => {
                if t.is_empty() {
                    self.frame.measure(FontKind::Ui, s, empty_label)
                } else {
                    self.frame.measure(FontKind::Ui, s, t)
                }
            }
            YamlNode::Seq { .. } | YamlNode::Map { .. } => 24.0,
        }
    }

    fn measure_scalar_pill(&mut self, node: &YamlNode, empty_label: &str, size: f32) -> f32 {
        let text_w = self.measure_scalar_value(node, empty_label, size);
        match node {
            YamlNode::Bool(_) => 26.0,
            YamlNode::Number(_) | YamlNode::Text(_) => (18.0 + text_w + 6.0 + 12.0).max(36.0),
            YamlNode::Null => (6.0 + text_w + 6.0 + 12.0).max(36.0),
            YamlNode::Seq { .. } | YamlNode::Map { .. } => 28.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_scalar_pill(
        &mut self,
        node: &YamlNode,
        path: &[PathStep],
        rect: Rect,
        depth: usize,
        size: f32,
        empty_label: &str,
        items: &mut Vec<Item>,
    ) {
        draw_capsule_fill(self, rect, depth, rect.h * 0.5, items);
        let enc = encode_path(path);
        let s = size * 0.94;
        let cy = rect.y + rect.h * 0.5;
        let muted = self.colors.muted.alpha(0.75);

        let remove_w = if rect.w >= 34.0 { 12.0 } else { 0.0 };
        let body_rect = Rect {
            w: (rect.w - remove_w).max(0.0),
            ..rect
        };

        match node {
            YamlNode::Bool(b) => {
                link(rect, format!("{NESTED_BOOL}{enc}"), items);
                property_switch_circle(
                    self.accent,
                    self.colors.border,
                    self.dark,
                    (rect.x + rect.w * 0.5, cy),
                    *b,
                    s,
                    items,
                );
                return;
            }
            YamlNode::Null => {
                self.property_text_inset(
                    empty_label,
                    body_rect,
                    4.0,
                    s,
                    self.colors.muted.alpha(0.45),
                    items,
                );
                link(body_rect, format!("{NESTED_VAL}{enc}"), items);
            }
            YamlNode::Number(n) => {
                let icon_rect = Rect::new(rect.x + 2.0, rect.y, 16.0, rect.h);
                node_icon_stroke(
                    NodeIcon::Number,
                    (rect.x + 11.0, cy),
                    s * 0.70,
                    muted,
                    items,
                );
                link(icon_rect, format!("{NESTED_TYPE}{enc}"), items);
                let val_rect = Rect::new(
                    rect.x + 18.0,
                    rect.y,
                    (rect.w - 18.0 - remove_w).max(0.0),
                    rect.h,
                );
                self.property_mono_inset(n, val_rect, 2.0, s * 0.94, self.colors.text, items);
                link(val_rect, format!("{NESTED_VAL}{enc}"), items);
            }
            YamlNode::Text(t) => {
                let icon_rect = Rect::new(rect.x + 2.0, rect.y, 16.0, rect.h);
                node_icon_stroke(NodeIcon::Text, (rect.x + 11.0, cy), s * 0.70, muted, items);
                link(icon_rect, format!("{NESTED_TYPE}{enc}"), items);
                let (txt, color) = if t.is_empty() {
                    (empty_label, self.colors.muted.alpha(0.45))
                } else {
                    (t.as_str(), self.colors.text)
                };
                let val_rect = Rect::new(
                    rect.x + 18.0,
                    rect.y,
                    (rect.w - 18.0 - remove_w).max(0.0),
                    rect.h,
                );
                self.property_text_inset(txt, val_rect, 2.0, s, color, items);
                link(val_rect, format!("{NESTED_VAL}{enc}"), items);
            }
            YamlNode::Seq { .. } => {
                node_icon_stroke(NodeIcon::List, (rect.x + 11.0, cy), s * 0.70, muted, items);
                link(rect, format!("{NESTED_TYPE}{enc}"), items);
            }
            YamlNode::Map { .. } => {
                node_icon_stroke(NodeIcon::Map, (rect.x + 11.0, cy), s * 0.70, muted, items);
                link(rect, format!("{NESTED_TYPE}{enc}"), items);
            }
        }
        if remove_w > 0.0 {
            let del = Rect::new(rect.right() - remove_w, rect.y, remove_w, rect.h);
            link(del, format!("{NESTED_DEL}{enc}"), items);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_flow_seq(
        &mut self,
        items_list: &[YamlNode],
        seq_path: &[PathStep],
        cell: Rect,
        row_h: f32,
        depth: usize,
        size: f32,
        strings: &PropertyStrings<'_>,
        items: &mut Vec<Item>,
    ) -> f32 {
        let gap = 4.0;
        let chip_h = (size + 8.5).round().max(22.0);
        let inset = 2.0;
        let max_w = (cell.w - inset * 2.0).max(24.0);
        let mut x = cell.x + inset;
        let mut y = cell.y + (row_h - chip_h) * 0.5;
        let right = cell.right() - inset;

        for (i, node) in items_list.iter().enumerate() {
            let child_path = push_step(seq_path, PathStep::Index(i));
            let w = self
                .measure_scalar_pill(node, strings.empty, size)
                .min(max_w);
            if x > cell.x + inset && x + w > right {
                x = cell.x + inset;
                y += row_h;
            }
            let chip = Rect::new(x, y, w, chip_h);
            self.draw_scalar_pill(node, &child_path, chip, depth, size, strings.empty, items);
            x += w + gap;
        }

        if x > cell.x + inset && x + chip_h > right {
            x = cell.x + inset;
            y += row_h;
        }
        let add = Rect::new(x, y, chip_h.min((right - x).max(18.0)), chip_h);
        link(
            add,
            format!("{NESTED_ADD_ITEM}{}", encode_path(seq_path)),
            items,
        );
        control_icon(add, Control::Add, self.colors.muted.alpha(0.68), items);
        y - cell.y + chip_h + (row_h - chip_h) * 0.5
    }

    fn measure_flow_kv_width(
        &mut self,
        key: &str,
        val: &YamlNode,
        empty_label: &str,
        size: f32,
    ) -> f32 {
        let s = size * 0.92;
        let key_w = self.frame.measure(FontKind::Ui, s, key);
        let icon_and_pad = 30.0;
        let divider_gap = 10.0;
        match val {
            YamlNode::Bool(_) => 18.0 + key_w + divider_gap + 22.0,
            YamlNode::Null | YamlNode::Number(_) | YamlNode::Text(_) => {
                icon_and_pad
                    + key_w
                    + divider_gap
                    + self.measure_scalar_value(val, empty_label, size)
                    + 8.0
            }
            YamlNode::Seq {
                items, flow: true, ..
            } => {
                let inner: f32 = items
                    .iter()
                    .map(|n| self.measure_scalar_pill(n, empty_label, size * 0.90))
                    .sum::<f32>()
                    + 4.0 * items.len().saturating_sub(1) as f32
                    + 22.0;
                icon_and_pad + key_w + divider_gap + inner + 8.0
            }
            YamlNode::Map {
                entries,
                flow: true,
            } => {
                let inner: f32 = entries
                    .iter()
                    .map(|(ek, ev)| self.measure_flow_kv_width(ek, ev, empty_label, size * 0.92))
                    .sum::<f32>()
                    + 4.0 * entries.len().saturating_sub(1) as f32
                    + 22.0;
                icon_and_pad + key_w + divider_gap + inner + 8.0
            }
            _ => 48.0 + key_w,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_flow_map(
        &mut self,
        entries: &[(String, YamlNode)],
        map_path: &[PathStep],
        cell: Rect,
        row_h: f32,
        depth: usize,
        size: f32,
        strings: &PropertyStrings<'_>,
        items: &mut Vec<Item>,
    ) -> f32 {
        let gap = 4.0;
        let inset = 2.0;
        let max_w = (cell.w - inset * 2.0).max(32.0);
        let mut x = cell.x + inset;
        let mut y = cell.y;
        let right = cell.right() - inset;
        let s = size * 0.92;
        let icon_c = self.colors.muted.alpha(0.75);
        let divider_c = self.colors.text.alpha(if self.dark { 0.16 } else { 0.13 });
        let line_h = row_h.max(26.0);
        let mut cur_line_h = (size + 8.5).round().max(22.0);

        for (k, v) in entries {
            let entry_path = push_step(map_path, PathStep::Key(k.clone()));
            let enc = encode_path(&entry_path);
            let w = self
                .measure_flow_kv_width(k, v, strings.empty, size)
                .min(max_w);
            let pill_h = flow_value_height(v, size);
            if x > cell.x + inset && x + w > right {
                x = cell.x + inset;
                y += cur_line_h.max(line_h) + 2.0;
                cur_line_h = pill_h;
            } else {
                cur_line_h = cur_line_h.max(pill_h);
            }
            let radius = if v.is_flow() {
                (pill_h * 0.5).min(14.0)
            } else {
                pill_h * 0.5
            };
            let pill = Rect::new(x, y + (line_h - pill_h).max(0.0) * 0.5, w, pill_h);
            draw_capsule_fill(self, pill, depth, radius, items);

            let cy = pill.y + pill.h * 0.5;
            let mut cur_x = pill.x + 4.0;
            if let Some(icon) = node_icon_for(v) {
                let icon_r = Rect::new(cur_x, pill.y, 16.0, pill.h);
                node_icon_stroke(icon, (cur_x + 8.0, cy), s * 0.70, icon_c, items);
                link(icon_r, format!("{NESTED_TYPE}{enc}"), items);
                cur_x += 16.0;
            } else {
                let icon_r = Rect::new(cur_x, pill.y, 14.0, pill.h);
                node_icon_stroke(
                    NodeIcon::Checkbox,
                    (cur_x + 7.0, cy),
                    s * 0.68,
                    icon_c,
                    items,
                );
                link(icon_r, format!("{NESTED_TYPE}{enc}"), items);
                cur_x += 14.0;
            }

            let kw = self
                .frame
                .measure(FontKind::Ui, s, k)
                .min((pill.right() - cur_x - 24.0).max(0.0));
            let k_rect = Rect::new(cur_x, pill.y, kw + 6.0, pill.h);
            self.property_text_inset(k, k_rect, 2.0, s, self.colors.muted, items);
            link(k_rect, format!("{NESTED_KEY}{enc}"), items);
            cur_x += kw + 6.0;

            items.push(Item::Fill {
                rect: Rect::new(cur_x, cy - 5.5, 1.0, 11.0),
                color: divider_c,
                radius: 0.0,
            });
            cur_x += 5.0;

            let val_avail = (pill.right() - cur_x - 3.0).max(0.0);
            match v {
                YamlNode::Bool(b) => {
                    let b_rect = Rect::new(cur_x, pill.y, val_avail.max(18.0), pill.h);
                    property_switch_circle(
                        self.accent,
                        self.colors.border,
                        self.dark,
                        (cur_x + 8.0, cy),
                        *b,
                        s,
                        items,
                    );
                    link(b_rect, format!("{NESTED_BOOL}{enc}"), items);
                }
                YamlNode::Null => {
                    let vr = Rect::new(cur_x, pill.y, val_avail, pill.h);
                    self.property_text_inset(
                        strings.empty,
                        vr,
                        2.0,
                        s,
                        self.colors.muted.alpha(0.45),
                        items,
                    );
                    link(vr, format!("{NESTED_VAL}{enc}"), items);
                }
                YamlNode::Number(n) => {
                    let vr = Rect::new(cur_x, pill.y, val_avail, pill.h);
                    self.property_mono_inset(n, vr, 2.0, s * 0.94, self.colors.text, items);
                    link(vr, format!("{NESTED_VAL}{enc}"), items);
                }
                YamlNode::Text(t) => {
                    let vr = Rect::new(cur_x, pill.y, val_avail, pill.h);
                    let (txt, color) = if t.is_empty() {
                        (strings.empty, self.colors.muted.alpha(0.45))
                    } else {
                        (t.as_str(), self.colors.text)
                    };
                    self.property_text_inset(txt, vr, 2.0, s, color, items);
                    link(vr, format!("{NESTED_VAL}{enc}"), items);
                }
                YamlNode::Seq {
                    items: seq,
                    flow: true,
                } => {
                    let inner_h = (size * 0.90 + 7.5).round().max(19.0);
                    for (si, sub) in seq.iter().enumerate() {
                        let sub_path = push_step(&entry_path, PathStep::Index(si));
                        let avail = (pill.right() - cur_x - 22.0).max(0.0);
                        if avail < 16.0 {
                            break;
                        }
                        let sw = self
                            .measure_scalar_pill(sub, strings.empty, size * 0.90)
                            .min(avail);
                        let sub_rect =
                            Rect::new(cur_x, pill.y + (pill.h - inner_h) * 0.5, sw, inner_h);
                        self.draw_scalar_pill(
                            sub,
                            &sub_path,
                            sub_rect,
                            depth + 1,
                            size * 0.90,
                            strings.empty,
                            items,
                        );
                        cur_x += sw + 3.0;
                    }
                    let add_r = Rect::new(
                        cur_x,
                        pill.y + (pill.h - inner_h) * 0.5,
                        (pill.right() - cur_x - 2.0).clamp(14.0, 18.0),
                        inner_h,
                    );
                    link(add_r, format!("{NESTED_ADD_ITEM}{enc}"), items);
                    control_icon(add_r, Control::Add, self.colors.muted.alpha(0.68), items);
                }
                _ => {}
            }
            x += w + gap;
        }

        let btn_h = (size + 8.5).round().max(22.0);
        if x > cell.x + inset && x + btn_h > right {
            x = cell.x + inset;
            y += cur_line_h.max(line_h) + 2.0;
            cur_line_h = btn_h;
        }
        let add = Rect::new(x, y + (line_h - btn_h).max(0.0) * 0.5, 18.0, btn_h);
        link(
            add,
            format!("{NESTED_ADD_KEY}{}", encode_path(map_path)),
            items,
        );
        control_icon(add, Control::Add, self.colors.muted.alpha(0.68), items);
        (y - cell.y + cur_line_h.max(line_h)).max(row_h)
    }

    /// Render a non-editable or structured [`YamlNode`] property row starting at `(area.x, y)`,
    /// returning its consumed total vertical height (including nested children and footers).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_yaml_node_row(
        &mut self,
        key: &str,
        node: &YamlNode,
        path: &[PathStep],
        top_index: Option<usize>,
        depth: usize,
        area: Rect,
        y: f32,
        row_h: f32,
        label_w: f32,
        size: f32,
        strings: &PropertyStrings<'_>,
        out: &mut Out,
    ) -> f32 {
        let indent = depth as f32 * TREE_INDENT;
        let x = area.x + indent;
        let val_x = (area.x + label_w).max(x + 90.0);
        let icon_w = (size * 1.9).min((val_x - x).max(0.0));
        let name_w = (val_x - x - icon_w).max(0.0);
        let delete_w = row_h;
        let cell_w = (area.right() - delete_w - val_x).max(0.0);

        let icon_rect = Rect::new(x, y, icon_w, row_h);
        let name_rect = Rect::new(icon_rect.right(), y, name_w, row_h);
        let cell_rect = Rect::new(val_x, y, cell_w, row_h);

        let enc = encode_path(path);
        let start = out.items.len();
        if let Some(i) = top_index {
            link(name_rect, format!("{PROPERTY}name:{i}"), &mut out.items);
            link(icon_rect, format!("{PROPERTY}type:{i}"), &mut out.items);
        } else {
            if matches!(path.last(), Some(PathStep::Key(_))) {
                link(name_rect, format!("{NESTED_KEY}{enc}"), &mut out.items);
            }
            link(icon_rect, format!("{NESTED_TYPE}{enc}"), &mut out.items);
        }

        let icon = match node {
            YamlNode::Map { .. } => NodeIcon::Map,
            YamlNode::Seq { .. } => NodeIcon::List,
            YamlNode::Bool(_) => NodeIcon::Checkbox,
            YamlNode::Number(_) => NodeIcon::Number,
            YamlNode::Null | YamlNode::Text(_) => NodeIcon::Text,
        };
        node_icon_stroke(
            icon,
            (x + icon_rect.w * 0.45, y + row_h * 0.5),
            size * 0.84,
            self.colors.muted.alpha(0.75),
            &mut out.items,
        );
        self.property_text(key, name_rect, size, self.colors.muted, &mut out.items);

        let mut consumed = row_h;
        let mut children_h = 0.0;
        let rule_color = self
            .colors
            .border
            .alpha(if self.dark { 0.42 } else { 0.50 });

        match node {
            YamlNode::Map {
                entries,
                flow: true,
            } => {
                consumed = self.draw_flow_map(
                    entries,
                    path,
                    cell_rect,
                    row_h,
                    depth + 1,
                    size,
                    strings,
                    &mut out.items,
                );
            }
            YamlNode::Map {
                entries,
                flow: false,
            } => {
                let mut child_y = y + row_h + 2.0;
                for (ck, cv) in entries {
                    let child_path = push_step(path, PathStep::Key(ck.clone()));
                    let h = self.draw_yaml_node_row(
                        ck,
                        cv,
                        &child_path,
                        None,
                        depth + 1,
                        area,
                        child_y,
                        row_h,
                        label_w,
                        size,
                        strings,
                        out,
                    );
                    child_y += h + 2.0;
                }
                let footer_h = (size * 1.85).round().max(24.0);
                let footer = Rect::new(
                    area.x + indent + TREE_INDENT,
                    child_y,
                    area.w - indent - TREE_INDENT,
                    footer_h,
                );
                self.draw_footer_add_button(
                    strings.add_prop,
                    &format!("{NESTED_ADD_KEY}{enc}"),
                    footer,
                    size * 0.94,
                    &mut out.items,
                );
                child_y += footer_h + 2.0;
                children_h = (child_y - (y + row_h) - 2.0).max(0.0);
                out.items.push(Item::Fill {
                    rect: Rect::new(
                        area.x + indent + 9.0,
                        y + row_h + 1.0,
                        1.5,
                        (children_h - 4.0).max(0.0),
                    ),
                    color: rule_color,
                    radius: 0.75,
                });
            }
            YamlNode::Seq {
                items: seq,
                flow: true,
            } if seq.iter().all(YamlNode::is_scalar) => {
                consumed = self.draw_flow_seq(
                    seq,
                    path,
                    cell_rect,
                    row_h,
                    depth + 1,
                    size,
                    strings,
                    &mut out.items,
                );
            }
            YamlNode::Seq { items: seq, .. } => {
                let mut child_y = y + row_h + 2.0;
                for (idx, item) in seq.iter().enumerate() {
                    let child_path = push_step(path, PathStep::Index(idx));
                    let label = format!("[{}]", idx + 1);
                    let h = self.draw_yaml_node_row(
                        &label,
                        item,
                        &child_path,
                        None,
                        depth + 1,
                        area,
                        child_y,
                        row_h,
                        label_w,
                        size,
                        strings,
                        out,
                    );
                    child_y += h + 2.0;
                }
                let footer_h = (size * 1.85).round().max(24.0);
                let footer = Rect::new(
                    area.x + indent + TREE_INDENT,
                    child_y,
                    area.w - indent - TREE_INDENT,
                    footer_h,
                );
                self.draw_footer_add_button(
                    strings.add_item,
                    &format!("{NESTED_ADD_ITEM}{enc}"),
                    footer,
                    size * 0.94,
                    &mut out.items,
                );
                child_y += footer_h + 2.0;
                children_h = (child_y - (y + row_h) - 2.0).max(0.0);
                out.items.push(Item::Fill {
                    rect: Rect::new(
                        area.x + indent + 9.0,
                        y + row_h + 1.0,
                        1.5,
                        (children_h - 4.0).max(0.0),
                    ),
                    color: rule_color,
                    radius: 0.75,
                });
            }
            YamlNode::Null => {
                self.property_text(
                    strings.empty,
                    cell_rect,
                    size,
                    self.colors.muted.alpha(0.45),
                    &mut out.items,
                );
                link(cell_rect, format!("{NESTED_VAL}{enc}"), &mut out.items);
            }
            YamlNode::Bool(b) => {
                property_switch_circle(
                    self.accent,
                    self.colors.border,
                    self.dark,
                    (cell_rect.x + 11.0, cell_rect.y + row_h * 0.5),
                    *b,
                    size,
                    &mut out.items,
                );
                link(cell_rect, format!("{NESTED_BOOL}{enc}"), &mut out.items);
            }
            YamlNode::Number(v) => {
                let single = v.replace(['\r', '\n'], " ");
                self.property_mono_inset(
                    &single,
                    cell_rect,
                    4.0,
                    size * 0.94,
                    self.colors.text,
                    &mut out.items,
                );
                link(cell_rect, format!("{NESTED_VAL}{enc}"), &mut out.items);
            }
            YamlNode::Text(v) => {
                let single = v.replace(['\r', '\n'], " ");
                let (txt, color) = if single.is_empty() {
                    (strings.empty, self.colors.muted.alpha(0.45))
                } else {
                    (single.as_str(), self.colors.text)
                };
                self.property_text(txt, cell_rect, size, color, &mut out.items);
                link(cell_rect, format!("{NESTED_VAL}{enc}"), &mut out.items);
            }
        }

        if let Some(i) = top_index {
            let delete = Rect::new(area.right() - row_h, y, row_h, row_h);
            link(delete, format!("{PROPERTY}delete:{i}"), &mut out.items);
            out.items.insert(
                start,
                Item::Link {
                    rect: Rect::new(x, y, area.w - indent, consumed),
                    url: format!("{PROPERTY}row:{i}").into(),
                    underline: None,
                },
            );
        }

        if children_h > 0.0 {
            consumed + 2.0 + children_h
        } else {
            consumed
        }
    }

    pub(super) fn draw_footer_add_button(
        &mut self,
        label: &str,
        url: &str,
        rect: Rect,
        size: f32,
        items: &mut Vec<Item>,
    ) {
        let icon_w = 18.0;
        let text_w = self.frame.measure(FontKind::Ui, size, label) + 12.0;
        let btn_w = (icon_w + text_w).min(rect.w);
        let btn = Rect::new(rect.x, rect.y, btn_w, rect.h);
        link(btn, url, items);
        control_icon(
            Rect {
                w: btn.w.min(icon_w),
                ..btn
            },
            Control::Add,
            self.colors.muted.alpha(0.75),
            items,
        );
        if btn.w > icon_w {
            self.property_text_inset(
                label,
                Rect {
                    x: btn.x + icon_w - 2.0,
                    w: (btn.w - icon_w + 2.0).max(0.0),
                    ..btn
                },
                2.0,
                size,
                self.colors.muted.alpha(0.82),
                items,
            );
        }
    }
}

fn node_icon_for(node: &YamlNode) -> Option<NodeIcon> {
    match node {
        YamlNode::Null | YamlNode::Bool(_) => None,
        YamlNode::Number(_) => Some(NodeIcon::Number),
        YamlNode::Text(_) => Some(NodeIcon::Text),
        YamlNode::Seq { .. } => Some(NodeIcon::List),
        YamlNode::Map { .. } => Some(NodeIcon::Map),
    }
}
