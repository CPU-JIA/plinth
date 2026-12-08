//! 设置卡片的几何：分类、各项设置的行和控件、快捷键一页。

use super::*;

mod about;
pub(crate) mod agent;
mod catalog;
mod controls;
pub(crate) mod extensions;
mod geometry;
mod keys;
mod meta;
mod pages;
pub(crate) mod sync;
pub(crate) mod themes;

pub use about::*;
#[allow(unused_imports)]
pub use catalog::{
    CONTENT_WIDTH_OPTIONS, LETTER_SPACING_OPTIONS, LINE_HEIGHT_OPTIONS, Label,
    PARAGRAPH_SPACING_OPTIONS, Setting, SettingControl, THEME_CHOICES, content_width_label,
    letter_spacing_label, line_height_label, paragraph_spacing_label,
};
pub(crate) use catalog::{OPEN_FOLDER_OPTIONS, language_label, open_folder_label};
pub use controls::*;
pub(crate) use geometry::SettingsMeasure;
pub use geometry::{
    SettingRow, SettingsLayout, SettingsPart, SettingsView, description_lines, description_room,
    settings_thumb, settings_track,
};
pub use keys::*;
pub use meta::*;
#[allow(unused_imports)]
pub use pages::{Modules, Section, SettingsPage, search_sections};
pub use sync::{SyncFolderItem, SyncFoldersLayout};
