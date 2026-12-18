use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Refusal;

// An overlay drawn over text must stay a tint, or it hides what it covers.
const THICKEST_OVERLAY: u8 = 0x40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Token {
    Bg,
    Panel,
    Rail,
    Desk,
    Sheet,
    Ink,
    Soft,
    Faint,
    Accent,
    Line,
    Hair,
    Hover,
    Active,
    AccentSoft,
}

impl Token {
    pub const ALL: [Self; 14] = [
        Self::Bg,
        Self::Panel,
        Self::Rail,
        Self::Desk,
        Self::Sheet,
        Self::Ink,
        Self::Soft,
        Self::Faint,
        Self::Accent,
        Self::Line,
        Self::Hair,
        Self::Hover,
        Self::Active,
        Self::AccentSoft,
    ];
    const SURFACES: [Self; 5] = [Self::Bg, Self::Panel, Self::Rail, Self::Desk, Self::Sheet];
    // Their contrast is checked against each other, so they come all together or not at all.
    const PALETTE: [Self; 9] = [
        Self::Bg,
        Self::Panel,
        Self::Rail,
        Self::Desk,
        Self::Sheet,
        Self::Ink,
        Self::Soft,
        Self::Faint,
        Self::Accent,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bg => "bg",
            Self::Panel => "panel",
            Self::Rail => "rail",
            Self::Desk => "desk",
            Self::Sheet => "sheet",
            Self::Ink => "ink",
            Self::Soft => "soft",
            Self::Faint => "faint",
            Self::Accent => "accent",
            Self::Line => "line",
            Self::Hair => "hair",
            Self::Hover => "hover",
            Self::Active => "active",
            Self::AccentSoft => "accent-soft",
        }
    }

    pub fn named(said: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.name() == said)
    }

    pub fn css_variable(self) -> String {
        format!("--tisty-{}", self.name())
    }

    fn is_overlay(self) -> bool {
        matches!(
            self,
            Self::Line | Self::Hair | Self::Hover | Self::Active | Self::AccentSoft
        )
    }

    fn least_contrast(self) -> f64 {
        match self {
            Self::Ink | Self::Soft => 4.5,
            _ => 3.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}

impl Color {
    pub fn read(said: &str) -> Option<Self> {
        let hex = said.strip_prefix('#')?;
        if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
        Some(Self {
            red: byte(0)?,
            green: byte(2)?,
            blue: byte(4)?,
            alpha: if hex.len() == 8 { byte(6)? } else { u8::MAX },
        })
    }

    pub fn css(self) -> String {
        if self.alpha == u8::MAX {
            format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                self.red, self.green, self.blue, self.alpha
            )
        }
    }

    fn luminance(self) -> f64 {
        let linear = |channel: u8| {
            let c = f64::from(channel) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.red) + 0.7152 * linear(self.green) + 0.0722 * linear(self.blue)
    }

    pub fn contrast(self, other: Self) -> f64 {
        let (one, two) = (self.luminance(), other.luminance());
        (one.max(two) + 0.05) / (one.min(two) + 0.05)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    light: BTreeMap<Token, Color>,
    dark: BTreeMap<Token, Color>,
}

impl Theme {
    pub fn tokens(&self, mode: Mode) -> &BTreeMap<Token, Color> {
        match mode {
            Mode::Light => &self.light,
            Mode::Dark => &self.dark,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidTheme {
    #[serde(default)]
    light: BTreeMap<String, String>,
    #[serde(default)]
    dark: BTreeMap<String, String>,
}

pub(crate) fn read(said: SaidTheme) -> Result<Theme, Refusal> {
    if said.light.is_empty() && said.dark.is_empty() {
        return Err(Refusal::EmptyTheme);
    }
    Ok(Theme {
        light: mode(Mode::Light, &said.light)?,
        dark: mode(Mode::Dark, &said.dark)?,
    })
}

fn mode(mode: Mode, said: &BTreeMap<String, String>) -> Result<BTreeMap<Token, Color>, Refusal> {
    let mut tokens = BTreeMap::new();
    for (name, value) in said {
        let token = Token::named(name).ok_or_else(|| Refusal::UnknownToken(name.clone()))?;
        let color = Color::read(value)
            .filter(|color| {
                if token.is_overlay() {
                    color.alpha <= THICKEST_OVERLAY
                } else {
                    color.alpha == u8::MAX
                }
            })
            .ok_or(Refusal::BadColor {
                mode: mode.name(),
                token: token.name(),
            })?;
        tokens.insert(token, color);
    }
    let given = Token::PALETTE
        .iter()
        .filter(|one| tokens.contains_key(one))
        .count();
    if given != 0 && given != Token::PALETTE.len() {
        return Err(Refusal::PartPalette(mode.name()));
    }
    readable(mode, &tokens)?;
    Ok(tokens)
}

// The theme also colours what the person approves, so every text must stay legible on every surface.
fn readable(mode: Mode, tokens: &BTreeMap<Token, Color>) -> Result<(), Refusal> {
    for text in [Token::Ink, Token::Soft, Token::Faint, Token::Accent] {
        for surface in Token::SURFACES {
            let (Some(&ink), Some(&ground)) = (tokens.get(&text), tokens.get(&surface)) else {
                continue;
            };
            if ink.contrast(ground) < text.least_contrast() {
                return Err(Refusal::LowContrast {
                    mode: mode.name(),
                    text: text.name(),
                    surface: surface.name(),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "theme_test.rs"]
mod tests;
