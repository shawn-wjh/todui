//! User configuration: which visual style, and where to read theme colors from.
//!
//! Lives at `~/.config/todui/config.toml` (override with `$TODUI_CONFIG`). The
//! format is intentionally tiny — just `key = "value"` lines — so it needs no
//! TOML dependency.

use std::path::{Path, PathBuf};

use crate::theme::{self, Palette, Skin, Style};

pub struct Config {
    pub style_name: Option<String>,
    pub colors_path: Option<PathBuf>,
}

impl Config {
    pub fn load() -> Config {
        let path = config_file();
        if !path.exists() {
            write_default(&path);
        }
        let mut cfg = Config {
            style_name: None,
            colors_path: None,
        };
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    let key = k.trim();
                    let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    match key {
                        "style" => cfg.style_name = Some(val),
                        "colors" if !val.is_empty() => {
                            cfg.colors_path = Some(expand_tilde(&val))
                        }
                        _ => {}
                    }
                }
            }
        }
        cfg
    }

    /// Resolve the final skin, with an optional CLI style override.
    pub fn into_skin(self, style_override: Option<&str>) -> Skin {
        let style: &'static Style = style_override
            .or(self.style_name.as_deref())
            .and_then(theme::style_by_name)
            .unwrap_or_else(theme::default_style);

        let palette = self
            .colors_path
            .as_deref()
            .filter(|p| p.exists())
            .and_then(Palette::from_file)
            .unwrap_or_else(Palette::ansi);

        Skin { palette, style }
    }
}

pub fn config_file() -> PathBuf {
    if let Ok(p) = std::env::var("TODUI_CONFIG") {
        return PathBuf::from(p);
    }
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("todui").join("config.toml")
}

fn expand_tilde(s: &str) -> PathBuf {
    if let Some(rest) = s.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(s)
}

fn write_default(path: &Path) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let styles: Vec<&str> = theme::STYLES.iter().map(|s| s.name).collect();
    let default = format!(
        "# todui configuration\n\
         #\n\
         # Visual style. Run `todui --styles` to see them all.\n\
         # Options: {}\n\
         style = \"{}\"\n\
         \n\
         # Follow an external color theme. Point this at any file made of\n\
         # `key = \"#rrggbb\"` lines (foreground, background, accent, dim,\n\
         # urgent, surface, color0..color15, ...). Leave blank to use the\n\
         # terminal's own colors.\n\
         # Example (i3 theme):\n\
         # colors = \"~/.config/i3/themes/current/theme/colors.toml\"\n\
         colors = \"\"\n",
        styles.join(", "),
        theme::default_style().name,
    );
    let _ = std::fs::write(path, default);
}
