use std::{collections::HashMap, path::PathBuf};

use crate::ColorPalette;
use iced::Font;

#[cfg(target_os = "windows")]
const DEFAULT_SHELL: &str = "wsl.exe";

#[cfg(not(target_os = "windows"))]
const DEFAULT_SHELL: &str = "/bin/bash";

#[derive(Default, Clone)]
pub struct Settings {
    pub font: FontSettings,
    pub theme: ThemeSettings,
    pub backend: BackendSettings,
}

#[derive(Debug, Clone)]
pub struct BackendSettings {
    pub program: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub working_directory: Option<PathBuf>,
    /// Lines kept above the screen (alacritty's `scrolling_history`).
    pub scrollback: usize,
    /// Output shown before the program starts (bytes as a program would write them, escape sequences included),
    /// e.g. the text of a previous session. Never sent to the program.
    pub preamble: Vec<u8>,
    /// Turns a path written in the terminal into an existing file or folder (IDE TEA RFC 0025). Without it, paths
    /// are not links.
    pub resolve_path: Option<crate::links::PathResolver>,
    /// Use this already running terminal instead of opening a PTY (IDE TEA RFC 0024, M3). `program`, `args`, `env`
    /// and `working_directory` are then ignored: whoever started it used them.
    #[cfg(unix)]
    pub remote: Option<crate::remote::RemoteSlot>,
}

impl Default for BackendSettings {
    fn default() -> Self {
        Self {
            program: DEFAULT_SHELL.to_string(),
            args: vec![],
            env: HashMap::new(),
            working_directory: None,
            scrollback: 10_000,
            preamble: Vec::new(),
            resolve_path: None,
            #[cfg(unix)]
            remote: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FontSettings {
    pub size: f32,
    pub scale_factor: f32,
    pub font_type: Font,
}

impl Default for FontSettings {
    fn default() -> Self {
        Self {
            size: 14.0,
            scale_factor: 1.3,
            font_type: Font::MONOSPACE,
        }
    }
}

#[derive(Default, Debug, Clone)]
pub struct ThemeSettings {
    pub color_pallete: Box<ColorPalette>,
}

impl ThemeSettings {
    pub fn new(color_pallete: Box<ColorPalette>) -> Self {
        Self { color_pallete }
    }
}
