use ratatui::style::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Motu,
    Dracula,
    Nord,
    Gruvbox,
    TokyoNight,
}

pub const THEMES: [Theme; 5] = [
    Theme::Motu,
    Theme::Dracula,
    Theme::Nord,
    Theme::Gruvbox,
    Theme::TokyoNight,
];

impl Theme {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Motu => "motu-midnight",
            Self::Dracula => "dracula",
            Self::Nord => "nord",
            Self::Gruvbox => "gruvbox-dark",
            Self::TokyoNight => "tokyo-night",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Motu => "MOTU Midnight",
            Self::Dracula => "Dracula",
            Self::Nord => "Nord",
            Self::Gruvbox => "Gruvbox Dark",
            Self::TokyoNight => "Tokyo Night",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        THEMES.into_iter().find(|theme| theme.id() == id.trim())
    }

    pub fn next(self, forward: bool) -> Self {
        let index = THEMES.iter().position(|theme| *theme == self).unwrap_or(0);
        let next = if forward {
            (index + 1) % THEMES.len()
        } else {
            (index + THEMES.len() - 1) % THEMES.len()
        };
        THEMES[next]
    }

    pub const fn palette(self) -> Palette {
        match self {
            Self::Motu => Palette {
                background: rgb(12, 17, 26),
                panel: rgb(20, 28, 40),
                border: rgb(58, 76, 94),
                accent: rgb(73, 220, 228),
                green: rgb(105, 235, 170),
                amber: rgb(255, 190, 80),
                red: rgb(255, 105, 115),
                text: rgb(225, 235, 245),
                muted_text: rgb(137, 155, 175),
                display_background: rgb(5, 8, 11),
                display_border: rgb(103, 108, 116),
                selected_tab: rgb(58, 65, 73),
            },
            Self::Dracula => Palette {
                background: rgb(40, 42, 54),
                panel: rgb(52, 55, 70),
                border: rgb(98, 114, 164),
                accent: rgb(189, 147, 249),
                green: rgb(80, 250, 123),
                amber: rgb(241, 250, 140),
                red: rgb(255, 85, 85),
                text: rgb(248, 248, 242),
                muted_text: rgb(139, 150, 190),
                display_background: rgb(33, 34, 44),
                display_border: rgb(98, 114, 164),
                selected_tab: rgb(68, 71, 90),
            },
            Self::Nord => Palette {
                background: rgb(46, 52, 64),
                panel: rgb(59, 66, 82),
                border: rgb(76, 86, 106),
                accent: rgb(136, 192, 208),
                green: rgb(163, 190, 140),
                amber: rgb(235, 203, 139),
                red: rgb(191, 97, 106),
                text: rgb(236, 239, 244),
                muted_text: rgb(180, 190, 204),
                display_background: rgb(36, 41, 51),
                display_border: rgb(97, 110, 136),
                selected_tab: rgb(67, 76, 94),
            },
            Self::Gruvbox => Palette {
                background: rgb(40, 40, 40),
                panel: rgb(50, 48, 47),
                border: rgb(102, 92, 84),
                accent: rgb(131, 165, 152),
                green: rgb(184, 187, 38),
                amber: rgb(250, 189, 47),
                red: rgb(251, 73, 52),
                text: rgb(235, 219, 178),
                muted_text: rgb(168, 153, 132),
                display_background: rgb(29, 32, 33),
                display_border: rgb(102, 92, 84),
                selected_tab: rgb(60, 56, 54),
            },
            Self::TokyoNight => Palette {
                background: rgb(26, 27, 38),
                panel: rgb(36, 40, 59),
                border: rgb(65, 72, 104),
                accent: rgb(122, 162, 247),
                green: rgb(158, 206, 106),
                amber: rgb(224, 175, 104),
                red: rgb(247, 118, 142),
                text: rgb(192, 202, 245),
                muted_text: rgb(125, 137, 190),
                display_background: rgb(22, 22, 30),
                display_border: rgb(86, 95, 137),
                selected_tab: rgb(42, 46, 66),
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color,
    pub panel: Color,
    pub border: Color,
    pub accent: Color,
    pub green: Color,
    pub amber: Color,
    pub red: Color,
    pub text: Color,
    pub muted_text: Color,
    pub display_background: Color,
    pub display_border: Color,
    pub selected_tab: Color,
}

const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::Rgb(red, green, blue)
}

#[cfg(test)]
mod tests {
    use super::{THEMES, Theme};

    #[test]
    fn themes_cycle_and_round_trip_identifiers() {
        for (index, theme) in THEMES.into_iter().enumerate() {
            assert_eq!(Theme::from_id(theme.id()), Some(theme));
            assert!(!theme.name().is_empty());
            assert_eq!(theme.next(true), THEMES[(index + 1) % THEMES.len()]);
            assert_eq!(
                theme.next(false),
                THEMES[(index + THEMES.len() - 1) % THEMES.len()]
            );
        }
        assert_eq!(Theme::from_id("unknown"), None);
    }
}
