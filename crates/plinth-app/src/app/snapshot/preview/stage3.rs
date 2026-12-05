//! Stage 3 高频组件交互端到端快照测试：
//! 1. `[[WikiLink]]` 即时检索补全；
//! 2. Callout `[!` 补全、点击图标切换、转普通引用及标题 Backspace 退回；
//! 3. 表格手柄拖拽重排、剪切行/列、多格 TSV 粘贴与末行全空 Enter 退表；
//! 4. 块级 `$$` 与行内 `$...$` 实时同步公式预览。

use winit::keyboard::{Key, NamedKey};

use super::*;

#[test]
fn wikilink_autocomplete_searches_workspace_notes_and_closes_brackets() {
    let dir = sample_folder("stage3-wikilink");
    std::fs::write(dir.join("note.md"), "").unwrap();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("sub/architecture.md"), "# 架构\n").unwrap();
    std::fs::write(dir.join("sub/guide.md"), "# 指南\n").unwrap();

    let mut app = app_with(&dir.join("note.md"), false);
    paint(&mut app);
    app.set_preview_mode(PreviewMode::Preview);
    app.start_live_editing();
    app.overlays.picker.stale = true;
    app.track_suggest();
    settle(&mut app);

    app.run(plinth_editor::Command::Insert("参考 [[arch".into()));
    app.track_suggest();
    assert!(!app.preview.markdown.suggest.hits.is_empty());
    paint(&mut app);
    assert!(app.hits.suggest_card.is_some());
    assert!(app.suggest_key(&Key::Named(NamedKey::Enter)));
    settle(&mut app);
    assert_eq!(doc_text(&app), "参考 [[architecture]]");

    // 已经存在闭合 `]]` 时只填入中间部分并把光标移至 `]]` 之后。
    app.run(plinth_editor::Command::Insert("\n详见 [[gui]]".into()));
    let end = doc_text(&app).len();
    let doc = app.editor.active_mut().unwrap();
    let caret = doc.text().rope().unwrap().byte_to_char(end - 2);
    doc.selection = plinth_core::Selection::point(caret);
    app.track_suggest();
    app.run(plinth_editor::Command::Insert("d".into()));
    app.track_suggest();
    paint(&mut app);
    assert!(app.suggest_key(&Key::Named(NamedKey::Enter)));
    settle(&mut app);
    assert!(doc_text(&app).contains("详见 [[guide]]"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn callout_autocomplete_header_switcher_and_backspace_revert() {
    let (mut app, dir) = live_doc("stage3-callout", "> [!");
    app.start_live_editing();
    app.track_suggest();
    let end = app
        .editor
        .active()
        .unwrap()
        .text()
        .rope()
        .unwrap()
        .len_chars();
    app.editor.active_mut().unwrap().selection = plinth_core::Selection::point(end);
    app.run(plinth_editor::Command::Insert("ti".into()));
    app.track_suggest();
    paint(&mut app);
    assert!(app.hits.suggest_card.is_some());
    assert!(app.suggest_key(&Key::Named(NamedKey::Enter)));
    settle(&mut app);
    assert_eq!(doc_text(&app), "> [!TIP]\n> ");

    // 点击 Callout 头部链接打开切换菜单并切到 Warning。
    let (rect, link_idx) = app
        .hits
        .markdown_links
        .iter()
        .enumerate()
        .find(|(_, (_, url))| url.starts_with(plinth_richtext::CALLOUT))
        .map(|(i, (r, _))| (*r, i))
        .unwrap();
    let _ = rect;
    app.open_markdown_link(link_idx);
    paint(&mut app);
    assert!(app.hits.suggest_card.is_some());
    // Warning 是第 4 项（下标 3）。
    app.accept_suggest(3);
    settle(&mut app);
    assert_eq!(doc_text(&app), "> [!WARNING]\n> ");

    // 点击 Callout 头部并选择「转为普通引用」（最后一项）。
    let link_idx = app
        .hits
        .markdown_links
        .iter()
        .position(|(_, url)| url.starts_with(plinth_richtext::CALLOUT))
        .unwrap();
    app.open_markdown_link(link_idx);
    paint(&mut app);
    let last = app.preview.markdown.suggest.hits.len() - 1;
    app.accept_suggest(last);
    settle(&mut app);
    assert_eq!(doc_text(&app), "> ");

    // Undo 后恢复 `[!WARNING]`，再在正文行首 `> ` 后按 Backspace 退回普通引用。
    app.run(plinth_editor::Command::Undo);
    settle(&mut app);
    assert_eq!(doc_text(&app), "> [!WARNING]\n> ");
    let end = app
        .editor
        .active()
        .unwrap()
        .text()
        .rope()
        .unwrap()
        .len_chars();
    app.editor.active_mut().unwrap().selection = plinth_core::Selection::point(end);
    let bs = Key::Named(NamedKey::Backspace);
    assert!(app.markdown_key(&bs, false));
    settle(&mut app);
    assert_eq!(doc_text(&app), "> ");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn table_handle_drag_cut_tsv_paste_and_empty_last_row_exit() {
    let table = "| A | B |\n|---|---|\n| r1 | 1 |\n| r2 | 2 |\n|   |   |\n";
    let (mut app, dir) = live_doc("stage3-table", table);
    settle(&mut app);

    // 1. 末行全空按 Enter：删去空尾行并退出表格。
    let last_cell = doc_text(&app).rfind("|   |").unwrap() + 2;
    let pos = app
        .editor
        .active()
        .unwrap()
        .text()
        .rope()
        .unwrap()
        .byte_to_char(last_cell);
    app.editor.active_mut().unwrap().selection = plinth_core::Selection::point(pos);
    let enter = Key::Named(NamedKey::Enter);
    assert!(app.markdown_key(&enter, false));
    settle(&mut app);
    assert_eq!(
        doc_text(&app),
        "| A | B |\n|---|---|\n| r1 | 1 |\n| r2 | 2 |\n\n\n"
    );

    // 2. 拖拽行手柄（第 1 行拖到第 2 行下方）。
    let hit = app.hits.markdown_tables[0].clone();
    let pill_y = hit.rect.y + hit.rows[0] + hit.rows[1] * 0.5;
    let pill_x = hit.visible.x;
    app.on_mouse_move(pill_x + 2.0, pill_y);
    paint(&mut app);
    let row_pill = app
        .hits
        .markdown_links
        .iter()
        .find(|(_, u)| u.ends_with("menu-row:0:1"))
        .unwrap()
        .0;
    let sx = row_pill.x + row_pill.w * 0.5;
    let sy = row_pill.y + row_pill.h * 0.5;
    let drop_y = hit.rect.y + hit.rows.iter().sum::<f32>();
    app.on_mouse_move(sx, sy);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_move(sx, sy + 10.0);
    app.on_mouse_move(sx, drop_y);
    paint(&mut app);
    app.on_mouse_up(MouseButton::Left);
    settle(&mut app);
    assert!(
        doc_text(&app).contains("| r2 | 2 |\n| r1 | 1 |"),
        "{}",
        doc_text(&app)
    );

    // 3. 剪切列并验证内容被删除且剪贴板拿到列数据。
    let range = app.hits.markdown_tables[0].range.clone();
    assert!(app.run_table_handle_op(range, 0, 1, "cut-column"));
    settle(&mut app);
    assert!(!doc_text(&app).contains("| B |"));
    assert_eq!(app.clipboard_text().as_deref(), Some("B\n2\n1"));

    // 4. 在表选区直接粘贴 TSV。
    let hit = app.hits.markdown_tables[0].clone();
    app.preview.markdown.table_selection = Some(crate::app::preview::markdown::TableSelection {
        doc: app.editor.active().unwrap().id,
        revision: app.editor.active().unwrap().revision,
        block: hit.block,
        range: hit.range,
        anchor: (1, 0),
        focus: (1, 0),
    });
    app.set_clipboard("X\tY".into(), false);
    app.paste();
    settle(&mut app);
    assert!(doc_text(&app).contains("| X | Y |"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn math_blocks_and_inline_math_preview_update_synchronously() {
    let (mut app, dir) = live_doc("stage3-math", "$$\nx^2\n$$\n\n行内 $E=mc^2$ 测试\n");
    settle(&mut app);

    // 块级公式：编辑 `raw.block` 后不等待后台重解析，直接排版出更新后的公式项。
    let at_x2 = doc_text(&app).find("x^2").unwrap();
    let pos = app
        .editor
        .active()
        .unwrap()
        .text()
        .rope()
        .unwrap()
        .byte_to_char(at_x2 + 3);
    app.editor.active_mut().unwrap().selection = plinth_core::Selection::point(pos);
    app.run(plinth_editor::Command::Insert(" + y^2".into()));
    paint(&mut app);
    let block_text = app
        .preview
        .markdown
        .layout
        .as_ref()
        .unwrap()
        .block_at(0)
        .unwrap()
        .text()
        .to_owned();
    assert!(block_text.contains("x^2 + y^2"), "{block_text}");

    // 行内 `$E=mc^2$`：光标落在公式内部，绘制实时气泡不崩溃且源码保持完整。
    let at_inline = doc_text(&app).find("E=mc^2").unwrap() + 1;
    let pos = app
        .editor
        .active()
        .unwrap()
        .text()
        .rope()
        .unwrap()
        .byte_to_char(at_inline);
    app.editor.active_mut().unwrap().selection = plinth_core::Selection::point(pos);
    settle(&mut app);
    assert!(doc_text(&app).contains("$E=mc^2$"));

    let _ = std::fs::remove_dir_all(&dir);
}
