//! 设置项枚举、控件类型、预设选项表与显示标签格式化函数。

use std::collections::HashMap;
use std::sync::LazyLock;

use super::*;
use plinth_i18n::t;

pub(crate) fn language_label(choice: plinth_i18n::LocaleChoice) -> &'static str {
    use plinth_i18n::{Locale, LocaleChoice};
    match choice {
        LocaleChoice::Auto => t!("settings-language-auto"),
        LocaleChoice::Fixed(Locale::ZhCn) => "简体中文",
        LocaleChoice::Fixed(Locale::EnUs) => "English",
    }
}

pub(crate) const OPEN_FOLDER_OPTIONS: [Option<bool>; 3] = [None, Some(false), Some(true)];

pub(crate) fn open_folder_label(choice: Option<bool>) -> &'static str {
    match choice {
        None => t!("settings-open-folder-ask"),
        Some(false) => t!("settings-open-folder-current"),
        Some(true) => t!("settings-open-folder-new"),
    }
}

/// 外观页「行高」的可选预设值（倍数）。
pub const LINE_HEIGHT_OPTIONS: [f32; 6] = [1.4, 1.5, 1.6, 1.7, 1.8, 2.0];
/// Markdown 正文的附加字间距（em）。
pub const LETTER_SPACING_OPTIONS: [f32; 8] = [-0.05, -0.02, 0.0, 0.02, 0.04, 0.08, 0.12, 0.2];

/// 格式化字间距选项的显示文本。
pub fn letter_spacing_label(value: Option<f32>) -> String {
    match value {
        None => t!("settings-follow-theme").to_owned(),
        Some(value) if value.abs() < 0.0005 => "0 em".to_owned(),
        Some(value) => {
            let sign = if value > 0.0 { "+" } else { "" };
            format!("{sign}{} em", format_number(value))
        }
    }
}

/// 外观页「内容宽度」的可选预设值（逻辑像素）。
pub const CONTENT_WIDTH_OPTIONS: [u16; 6] = [640, 720, 800, 900, 1000, 1200];
/// 外观页「段落间距」的可选预设值（em）。
pub const PARAGRAPH_SPACING_OPTIONS: [f32; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];

/// 格式化行高选项的显示文本。
pub fn line_height_label(value: Option<f32>) -> String {
    match value {
        None => t!("settings-follow-theme").to_owned(),
        Some(v) => format_number(v),
    }
}

/// 格式化内容宽度选项的显示文本。
pub fn content_width_label(value: Option<u16>) -> String {
    match value {
        None => t!("settings-follow-theme").to_owned(),
        Some(px) => format!("{px} px"),
    }
}

/// 格式化段落间距选项的显示文本。
pub fn paragraph_spacing_label(value: Option<f32>) -> String {
    match value {
        None => t!("settings-follow-theme").to_owned(),
        Some(em) => format!("{} em", format_number(em)),
    }
}

fn format_number(value: f32) -> String {
    let text = format!("{value:.2}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_owned()
}

/// 一个设置项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Setting {
    #[default]
    Language,
    RestoreWindow,
    RemoteImages,
    UiZoom,
    StatusBar,
    /// 非 macOS 桌面端在顶栏左上角显示主菜单按钮（`ui.menuButton`）。
    AppMenuButton,
    SelectionToolbar,
    MarkdownShortcuts,
    OpenFolder,
    WorkspaceImageFolder,
    ImageFolder,
    ImageName,
    /// 一键创建或打开 iCloud 云盘中的 Plinth 常用目录。
    #[cfg(not(target_arch = "wasm32"))]
    SyncAddICloudFolder,
    /// 通过系统面板将本机或云盘文件夹加入常用列表。
    #[cfg(not(target_arch = "wasm32"))]
    SyncAddFolder,
    /// 立即同步当前工作区（执行 Git 提交/推送或 E2EE 对象存储同步）。
    #[cfg(not(target_arch = "wasm32"))]
    SyncNow,
    /// 打开用于配置 Git/S3/WebDAV/GitHub E2EE 同步通道的配置文件。
    #[cfg(not(target_arch = "wasm32"))]
    SyncProfilesFile,
    /// 磁盘与云端产生差异时的默认冲突处理策略。
    SyncConflictPolicy,
    WorkspaceConfig,
    /// 导入时自动将外链图片本地化。
    ImportLocalizeImages,
    /// 导入完成后自动打开目标目录。
    ImportOpenAfter,
    /// 当前启用的导出预设方案。
    ExportPreset,
    /// 打开或编辑导出预设配置文件（`export-presets.json`）。
    #[cfg(not(target_arch = "wasm32"))]
    ExportPresetsFile,
    /// 默认导出 PDF 纸张尺寸。
    ExportPdfPageSize,
    /// 导出 HTML 时内联样式与图片。
    ExportHtmlInlineAssets,
    /// 导出标准 Markdown 时对 YAML Front Matter 的处理。
    ExportMarkdownFrontMatter,
    /// 外部 Pandoc 可执行文件路径。
    #[cfg(not(target_arch = "wasm32"))]
    ExportPandocPath,
    /// 外观（自动、浅色、深色）。
    Theme,
    /// 浅色外观使用的主题。
    LightTheme,
    /// 深色外观使用的主题。
    DarkTheme,
    /// 打开用户主题目录。
    #[cfg(not(target_arch = "wasm32"))]
    ThemesDirectory,
    /// 从本机安装主题包。
    #[cfg(not(target_arch = "wasm32"))]
    InstallTheme,
    /// 正文字体（Markdown 正文）。
    BodyFont,
    /// 代码字体（Markdown 代码块、行内代码与源码）。
    CodeFont,
    /// 是否使用自定义字体大小。
    CustomFontSize,
    /// 编辑器字体大小（仅在开启自定义字体大小时显示）。
    MarkdownFontSize,
    /// 正文行高。
    LineHeight,
    /// Markdown 正文的附加字间距。
    LetterSpacing,
    /// 编辑窗口内容宽度。
    ContentWidth,
    /// 段落间距。
    ParagraphSpacing,
    /// 编辑区字体。
    EditorFont,
    /// 编辑区字号。
    EditorSize,
    /// Tab 宽度。
    TabWidth,
    /// 自动保存。
    AutoSave,
    /// 热退出：退出时不逐个询问是否保存，下次打开时恢复未保存的修改。
    HotExit,
    /// 多标签页：默认开启，打开多个文档时保留已有标签页并显示标签栏；关闭后改为覆盖当前文档。
    PersistentTabs,
    /// 关闭窗口或退出前先确认。
    ConfirmClose,
    /// 启动时打开上次退出时打开的目录和标签。
    RestoreFolder,
    /// 粘滞滚动：滚动时在编辑区顶部钉住当前所在的函数、类和标题。
    StickyScroll,
    /// 自动换行。
    WordWrap,
    /// 超长行显示全部内容（`wholeLines`）。
    WholeLines,
    /// 编辑区右侧的缩略图。
    Minimap,
    /// 文件视图底部的大纲。
    Outline,
    /// 显示行号。
    LineNumbers,
    /// 差异单栏显示。
    DiffInline,
    /// 何时显示空格和制表符。
    RenderWhitespace,
    /// 文件树把连续的单子目录合并显示为一行。
    CompactFolders,
    /// 预览标签：在文件树中单击文件时在预览标签中打开。
    PreviewOnClick,
    /// macOS 上将 Plinth 设为 `.md` / `.markdown` 的系统默认打开方式。
    DefaultMarkdownApp,
    /// Markdown 预览显示行号（`markdown.lineNumbers`）。
    MarkdownLineNumbers,
    /// Render ordinary single newlines as visible breaks in Markdown (`markdown.preserveLineBreaks`).
    MarkdownPreserveLineBreaks,
    /// 编辑 Markdown 时淡化光标所在段落以外的文字（`markdown.focusMode`）。
    MarkdownFocus,
    /// 编辑 Markdown 时光标所在的行停在中间（`markdown.typewriterMode`）。
    MarkdownTypewriter,
    /// 定时检查更新。
    CheckUpdates,
    /// 联网的命令跟随系统的代理设置（`network.systemProxy`）。
    SystemProxy,
    /// 「通用」页的版本号，只读。
    Version,
    /// 「通用」页的更新状态和「检查更新」按钮。
    Updates,
    /// 「通用」页的「更新日志」：在阅读标签中打开，列出各版的更改。
    ReleaseNotes,
    /// 「通用」页的官网链接。
    Website,
    /// 「通用」页的源代码仓库（GitHub）链接。
    Repository,
    /// 「通用」页的开源许可：许可证名称，链接到许可证全文。
    License,
    /// 新建终端时运行的 shell（`terminal.shell`）。
    TerminalShell,
    /// 终端面板的位置：编辑区下方或右侧。
    TerminalPosition,
    /// 终端标签的位置：顶部或右侧。
    TerminalTabPosition,
    /// 终端字体。
    TerminalFont,
    /// 终端字号。
    TerminalSize,
    /// 终端中选中文字时自动复制。
    TerminalCopyOnSelect,
    /// 关闭仍有程序运行的终端标签前确认。
    TerminalConfirmClose,
    /// 用户未设置提示符时使用 plinth 的提示符。
    TerminalPrompt,
    /// 注入 shell 集成，按命令分块。
    TerminalShellIntegration,
    /// 暂停内容增强的快捷键，保留终端管理和复制、粘贴。
    TerminalApplicationPriority,
    /// 终端中用作 Meta 键的 ⌥（只在 macOS 上列出）。
    TerminalOptionAsMeta,
    /// 把目录拖进已打开目录的窗口时怎样处理（`dropFolder`）。
    DropFolder,
    /// 终端模块的开关。
    TerminalModule,
    /// 实验性功能开关：连接 Agent 与 AI 内容归属（`experimental.agent`）。
    ExperimentalAgent,
    /// 实验性功能开关：扩展与插件体系 Beta（`experimental.extensions`）。
    ExperimentalExtensions,
    /// 「扩展」页：打开本地扩展目录。
    ExtensionsDirectory,
    /// 「扩展」页：重新扫描扩展目录并刷新能力。
    ExtensionsReload,
    /// AI 内容归属与侧车记录的开关（`attribution.enabled`）。
    AttributionEnabled,
    /// 在编辑器和预览中展示 AI 归属视觉标记（`attribution.showHighlights`）。
    AttributionShowHighlights,
    /// 「连接 Agent」页：复制 `npx skills add` 安装命令。
    AgentInstallSkill,
    /// 「连接 Agent」页：复制完整的 Agent 安装提示词。
    AgentSetupPrompt,
    /// 「连接 Agent」页：打开 `docs/AGENT_INSTALL.md` 说明链接。
    AgentInstallGuide,
    /// 「连接 Agent」页：一键安装 `plinth-cli` 到 `~/.local/bin`。
    AgentInstallCli,
    /// 「连接 Agent」页：复制常用 `plinth-cli` 示例命令。
    AgentCliExamples,
    /// 「连接 Agent」页：复制 Agent Hook 接入命令。
    AgentHookCommand,
    /// 「快捷键」页顶部的搜索框。
    ///
    /// 该页没有设置项，选中这一项即表示停留在该页。
    KeySearch,
}

impl Setting {
    /// 名称或说明中是否含有 `query`；`query` 须已去掉首尾空白并转为小写，比较时不区分大小写。
    pub fn matches(self, query: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(query);
        has(self.label()) || self.description().is_some_and(has)
    }

    /// 返回搜索 `query` 时列出的设置项，顺序与搜索结果中从上到下的顺序相同（见
    /// [`search_sections`]）；键盘上下移动按此顺序进行。
    pub fn found(query: &str, custom_font_size: bool, modules: Modules) -> Vec<Setting> {
        (search_sections(query, custom_font_size, modules).into_iter())
            .flat_map(|(_, section)| section.items)
            .collect()
    }

    /// 返回列出的各页（见 [`SettingsPage::listed`]）的全部设置项，顺序为从第一页到最后一页、
    /// 每页从上到下。
    ///
    /// 键盘上下移动按此顺序进行，越过一页的首尾时切换到相邻页。
    pub fn all(custom_font_size: bool, modules: Modules) -> Vec<Setting> {
        SettingsPage::listed(modules)
            .flat_map(|page| match page {
                // 「快捷键」页没有设置项，移动到该页即选中该页的搜索框。
                SettingsPage::Keys => vec![Setting::KeySearch],
                page => page
                    .sections(custom_font_size)
                    .into_iter()
                    .flat_map(|section| section.items)
                    .collect(),
            })
            .collect()
    }

    /// 返回设置项所在的页。
    pub fn page(self) -> Option<SettingsPage> {
        static PAGES: LazyLock<HashMap<Setting, SettingsPage>> = LazyLock::new(|| {
            let mut pages = HashMap::from([(Setting::KeySearch, SettingsPage::Keys)]);
            for macos in [true, false] {
                let mut seen = std::collections::HashSet::from([Setting::KeySearch]);
                for page in SettingsPage::ALL {
                    // 收录平台专属项和条件项的固定归属，显示时再按当前配置过滤。
                    for section in page.sections_for_platform(true, macos) {
                        for setting in section.items {
                            debug_assert!(seen.insert(setting), "设置项被重复分组：{setting:?}");
                            if let Some(previous) = pages.insert(setting, page) {
                                debug_assert_eq!(previous, page, "设置项跨页重复：{setting:?}");
                            }
                        }
                    }
                }
            }
            pages
        });
        PAGES.get(&self).copied()
    }
}

/// 设置项右边的控件种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingControl {
    /// 字体名输入框。
    Font,
    /// 紧凑数字输入框（「编辑器字体大小」）。
    Number,
    /// 普通文本输入框。
    Text,
    /// 加减数值。
    Stepper,
    /// 外观（自动、浅色、深色）分段控件。
    Themes,
    /// 开关。
    Switch,
    /// 默认 shell、Git 程序：点击后弹出菜单或直接输入的值。
    Command,
    /// 组下方的文字按钮。
    Action,
    /// 点击后弹出菜单的值，显示当前选择。
    Choice,
    /// 「快捷键」页的搜索框；不按设置行排列，整页单独布局（[`KeysLayout`]）。
    Search,
    /// Clicking the displayed value copies it to the clipboard.
    CopyValue,
    /// 右侧一段链接文字，后跟外链箭头；点击后在浏览器中打开。
    Link,
    /// 右侧的按钮（「检查更新」）。
    Button,
}

/// 返回一段界面文字的函数；文字随当前界面语言变化，常量表中以此代替字符串。
pub type Label = fn() -> &'static str;

/// 主题缩略图及返回其名称的函数，顺序为从左到右。
pub const THEME_CHOICES: [(ThemeChoice, Label); 3] = [
    (ThemeChoice::Auto, || t!("settings-theme-auto")),
    (ThemeChoice::Light, || t!("settings-theme-light")),
    (ThemeChoice::Dark, || t!("settings-theme-dark")),
];
