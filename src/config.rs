use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use windows_reactor::{SystemBackdrop, WindowTheme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReductMask {
    pub working_set: bool,
    pub system_file_cache: bool,
    pub standby_priority0_list: bool,
    pub standby_list: bool,
    pub modified_list: bool,
    pub combine_memory_lists: bool,
    pub registry_cache: bool,
    pub modified_file_cache: bool,
}

impl Default for ReductMask {
    fn default() -> Self {
        Self {
            working_set: true,
            system_file_cache: true,
            standby_priority0_list: true,
            standby_list: false,
            modified_list: false,
            combine_memory_lists: true,
            registry_cache: true,
            modified_file_cache: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppTheme {
    System,
    Light,
    Dark,
}

impl AppTheme {
    pub const ALL: [AppTheme; 3] = [AppTheme::System, AppTheme::Light, AppTheme::Dark];

    pub fn label(self) -> &'static str {
        match self {
            AppTheme::System => "System default",
            AppTheme::Light => "Light",
            AppTheme::Dark => "Dark",
        }
    }

    pub fn to_window_theme(self) -> WindowTheme {
        match self {
            AppTheme::System => WindowTheme::System,
            AppTheme::Light => WindowTheme::Light,
            AppTheme::Dark => WindowTheme::Dark,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(AppTheme::System)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppBackdrop {
    Mica,
    MicaAlt,
    Acrylic,
    None,
}

impl AppBackdrop {
    pub const ALL: [AppBackdrop; 4] = [
        AppBackdrop::Mica,
        AppBackdrop::MicaAlt,
        AppBackdrop::Acrylic,
        AppBackdrop::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppBackdrop::Mica => "Mica",
            AppBackdrop::MicaAlt => "Mica Alt",
            AppBackdrop::Acrylic => "Acrylic",
            AppBackdrop::None => "Solid (None)",
        }
    }

    pub fn to_system_backdrop(self) -> SystemBackdrop {
        match self {
            AppBackdrop::Mica => SystemBackdrop::Mica,
            AppBackdrop::MicaAlt => SystemBackdrop::MicaAlt,
            AppBackdrop::Acrylic => SystemBackdrop::Acrylic,
            AppBackdrop::None => SystemBackdrop::None,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(AppBackdrop::Mica)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrayClickAction {
    ShowWindow,
    CleanMemory,
}

impl TrayClickAction {
    pub const ALL: [TrayClickAction; 2] = [
        TrayClickAction::ShowWindow,
        TrayClickAction::CleanMemory,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TrayClickAction::ShowWindow => "Open / Focus Window",
            TrayClickAction::CleanMemory => "Clean Memory Immediately",
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL
            .get(idx)
            .copied()
            .unwrap_or(TrayClickAction::ShowWindow)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrayIconStyle {
    FluentRounded,
    Pill,
    Circle,
    ClassicSquare,
}

impl TrayIconStyle {
    pub const ALL: [TrayIconStyle; 4] = [
        TrayIconStyle::FluentRounded,
        TrayIconStyle::Pill,
        TrayIconStyle::Circle,
        TrayIconStyle::ClassicSquare,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TrayIconStyle::FluentRounded => "Fluent Rounded",
            TrayIconStyle::Pill => "Soft Pill",
            TrayIconStyle::Circle => "Circle",
            TrayIconStyle::ClassicSquare => "Classic Square",
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL
            .get(idx)
            .copied()
            .unwrap_or(TrayIconStyle::FluentRounded)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrayTextSize {
    Compact,
    Medium,
    Large,
}

impl TrayTextSize {
    pub const ALL: [TrayTextSize; 3] = [
        TrayTextSize::Compact,
        TrayTextSize::Medium,
        TrayTextSize::Large,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TrayTextSize::Compact => "Compact",
            TrayTextSize::Medium => "Medium",
            TrayTextSize::Large => "Large",
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(TrayTextSize::Large)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorPreset {
    White,
    Black,
    Cyan,
    Green,
    Amber,
    Orange,
    Red,
    AccentBlue,
    DarkSlate,
}

impl ColorPreset {
    pub const ALL: [ColorPreset; 9] = [
        ColorPreset::White,
        ColorPreset::Black,
        ColorPreset::Cyan,
        ColorPreset::Green,
        ColorPreset::Amber,
        ColorPreset::Orange,
        ColorPreset::Red,
        ColorPreset::AccentBlue,
        ColorPreset::DarkSlate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ColorPreset::White => "White",
            ColorPreset::Black => "Black",
            ColorPreset::Cyan => "Cyan",
            ColorPreset::Green => "Green",
            ColorPreset::Amber => "Amber",
            ColorPreset::Orange => "Orange",
            ColorPreset::Red => "Red",
            ColorPreset::AccentBlue => "Accent Blue",
            ColorPreset::DarkSlate => "Dark Slate",
        }
    }

    pub fn to_rgba(self) -> RgbaColor {
        match self {
            ColorPreset::White => RgbaColor::rgb(255, 255, 255),
            ColorPreset::Black => RgbaColor::rgb(18, 18, 18),
            ColorPreset::Cyan => RgbaColor::rgb(0, 212, 255),
            ColorPreset::Green => RgbaColor::rgb(46, 204, 113),
            ColorPreset::Amber => RgbaColor::rgb(241, 196, 15),
            ColorPreset::Orange => RgbaColor::rgb(243, 156, 18),
            ColorPreset::Red => RgbaColor::rgb(231, 76, 60),
            ColorPreset::AccentBlue => RgbaColor::rgb(0, 120, 212),
            ColorPreset::DarkSlate => RgbaColor::rgb(32, 36, 44),
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(ColorPreset::White)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrayConfig {
    pub enabled: bool,
    pub show_percentage_text: bool,
    pub transparent_bg: bool,
    pub draw_border: bool,
    pub round_corners: bool,
    pub icon_style: TrayIconStyle,
    pub text_size: TrayTextSize,
    pub bold_text: bool,
    pub text_color: ColorPreset,
    pub bg_color: ColorPreset,
    pub warning_level: u8,
    pub warning_color: ColorPreset,
    pub danger_level: u8,
    pub danger_color: ColorPreset,
    pub click_action: TrayClickAction,
}

impl Default for TrayConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_percentage_text: true,
            transparent_bg: false,
            draw_border: true,
            round_corners: true,
            icon_style: TrayIconStyle::FluentRounded,
            text_size: TrayTextSize::Large,
            bold_text: true,
            text_color: ColorPreset::White,
            bg_color: ColorPreset::AccentBlue,
            warning_level: 65,
            warning_color: ColorPreset::Orange,
            danger_level: 85,
            danger_color: ColorPreset::Red,
            click_action: TrayClickAction::ShowWindow,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: AppTheme,
    pub backdrop: AppBackdrop,
    pub always_on_top: bool,
    pub start_minimized: bool,
    pub confirm_before_clean: bool,
    pub autoreduct_enable: bool,
    pub autoreduct_percent: u8,
    pub autoreduct_interval_enable: bool,
    pub autoreduct_interval_mins: u16,
    pub reduct_mask: ReductMask,
    pub tray: TrayConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: AppTheme::System,
            backdrop: AppBackdrop::Mica,
            always_on_top: false,
            start_minimized: false,
            confirm_before_clean: false,
            autoreduct_enable: false,
            autoreduct_percent: 85,
            autoreduct_interval_enable: false,
            autoreduct_interval_mins: 30,
            reduct_mask: ReductMask::default(),
            tray: TrayConfig::default(),
        }
    }
}

impl AppConfig {
    pub fn portable_path() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .map(|p| p.with_file_name("memreduct.json"))
    }

    pub fn appdata_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("MemReduct").join("memreduct.json")
    }

    pub fn is_portable_active() -> bool {
        Self::portable_path().is_some_and(|p| p.exists())
    }

    pub fn active_config_path() -> PathBuf {
        if let Some(portable) = Self::portable_path() {
            if portable.exists() {
                return portable;
            }
        }
        Self::appdata_path()
    }

    pub fn load() -> Self {
        let path = Self::active_config_path();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::active_config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, json);
        }
    }

    pub fn set_portable_mode(&self, enable: bool) {
        if let Some(portable) = Self::portable_path() {
            if enable {
                if let Ok(json) = serde_json::to_string_pretty(self) {
                    let _ = std::fs::write(&portable, json);
                }
            } else if portable.exists() {
                let _ = std::fs::remove_file(&portable);
                self.save();
            }
        }
    }
}