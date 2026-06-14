//! Colors (palette) and visual styles (skins).
//!
//! Colors can be pulled from any file of `key = "#rrggbb"` lines — this is what
//! lets todui follow an external desktop theme (e.g. an i3/sway color theme).
//! When no such file is configured or found, it falls back to the terminal's
//! own 16-color ANSI palette, so it still looks at home anywhere.

use std::path::Path;

use ratatui::style::Color;

/// Resolved, ready-to-use colors.
#[derive(Clone)]
pub struct Palette {
    pub fg: Color,
    pub bg: Option<Color>,
    pub accent: Color,
    pub dim: Color,
    pub urgent: Color,
    pub warn: Color,
    pub success: Color,
    pub surface: Color,
    pub highlight: Color,
    pub sel_fg: Color,
    pub sel_bg: Color,
}

impl Palette {
    /// The terminal-palette fallback (works with any theme the terminal uses).
    pub fn ansi() -> Self {
        Palette {
            fg: Color::Reset,
            bg: None,
            accent: Color::Cyan,
            dim: Color::DarkGray,
            urgent: Color::Red,
            warn: Color::Yellow,
            success: Color::Green,
            surface: Color::Indexed(236),
            highlight: Color::White,
            sel_fg: Color::Black,
            sel_bg: Color::Cyan,
        }
    }

    /// Load a palette from a `key = "#hex"` file (e.g. a desktop theme).
    pub fn from_file(path: &Path) -> Option<Palette> {
        let text = std::fs::read_to_string(path).ok()?;
        let mut map = std::collections::HashMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().trim_matches('"').trim_matches('\'');
                if let Some(c) = parse_hex(v) {
                    map.insert(k.trim().to_string(), c);
                }
            }
        }
        if map.is_empty() {
            return None;
        }
        let base = Palette::ansi();
        let get = |keys: &[&str], default: Color| {
            keys.iter().find_map(|k| map.get(*k).copied()).unwrap_or(default)
        };
        Some(Palette {
            fg: get(&["foreground", "fg"], base.fg),
            bg: map.get("background").copied().or(map.get("bg").copied()),
            accent: get(&["accent", "color4", "highlight"], base.accent),
            dim: get(&["dim", "muted", "color8"], base.dim),
            urgent: get(&["urgent", "color1", "color9"], base.urgent),
            warn: get(&["color2", "color3", "accent"], base.warn),
            success: get(&["success", "color2", "accent"], base.success),
            surface: get(&["surface", "color0", "selection_background"], base.surface),
            highlight: get(&["highlight", "color15", "foreground"], base.highlight),
            sel_fg: get(&["selection_foreground", "foreground"], base.fg),
            sel_bg: get(&["selection_background", "surface", "color0"], base.surface),
        })
    }
}

fn parse_hex(s: &str) -> Option<Color> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(Color::Rgb(r, g, b))
}

// ---- visual styles --------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Border {
    None,
    Rounded,
    Thick,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Selection {
    /// Reverse the whole selected row.
    Reverse,
    /// Accent bar in the left gutter.
    Bar,
    /// Filled background block on the selected row.
    Block,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Header {
    /// Plain tabs.
    Plain,
    /// Active tab gets an accent underline/bar.
    Accent,
    /// Active tab drawn as a filled accent pill.
    Pill,
}

/// A named visual style.
#[derive(Clone, Copy)]
pub struct Style {
    pub name: &'static str,
    pub blurb: &'static str,
    pub border: Border,
    pub fill: bool,
    pub selection: Selection,
    pub header: Header,
    pub pad: bool,
}

pub const STYLES: &[Style] = &[
    Style {
        name: "minimal",
        blurb: "flat, borderless, reverse-highlight — clean and quiet",
        border: Border::None,
        fill: false,
        selection: Selection::Reverse,
        header: Header::Plain,
        pad: false,
    },
    Style {
        name: "rounded",
        blurb: "rounded border panel with an accent selection bar",
        border: Border::Rounded,
        fill: false,
        selection: Selection::Bar,
        header: Header::Accent,
        pad: true,
    },
    Style {
        name: "panel",
        blurb: "thick bordered panel, filled surface, accent pill tabs",
        border: Border::Thick,
        fill: true,
        selection: Selection::Block,
        header: Header::Pill,
        pad: true,
    },
    Style {
        name: "compact",
        blurb: "dense, borderless, accent bar — fits the most on screen",
        border: Border::None,
        fill: false,
        selection: Selection::Bar,
        header: Header::Accent,
        pad: false,
    },
];

pub fn style_by_name(name: &str) -> Option<&'static Style> {
    STYLES.iter().find(|s| s.name.eq_ignore_ascii_case(name))
}

pub fn default_style() -> &'static Style {
    &STYLES[0]
}

/// The fully-resolved look: palette + style.
pub struct Skin {
    pub palette: Palette,
    pub style: &'static Style,
}
