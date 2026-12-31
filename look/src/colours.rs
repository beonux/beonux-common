// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two themes. Every pair that is used for text reaches 7 to 1 (WCAG AAA).

/// The colours of one theme, as CSS writes them.
#[derive(Clone, Copy, Debug)]
pub struct Colours {
    /// Behind everything.
    pub page: &'static str,
    /// A bar, a side or a group on the page.
    pub card: &'static str,
    /// What lies above a card: a button or a menu.
    pub raised: &'static str,
    /// Text on any of these three.
    pub text: &'static str,
    /// Less important text on any of these three.
    pub quiet: &'static str,
    /// What is chosen or on.
    pub accent: &'static str,
    /// Text on the accent.
    pub ink: &'static str,
    /// The words of a button that takes something away.
    pub danger: &'static str,
    /// The edge of what can be pressed: 3 to 1 on all three.
    pub edge: &'static str,
    /// A line that only divides.
    pub rim: &'static str,
    /// Our symbol. The brand kit allows this black and this white only.
    pub symbol: &'static str,
}

/// The dark theme.
pub const DUSK: Colours = Colours {
    page: "#0D0D18",
    card: "#16172A",
    raised: "#1D1E33",
    text: "#F1F0F8",
    quiet: "#B6B6CF",
    accent: "#ACB2FF",
    ink: "#0D0D18",
    danger: "#FFA9A3",
    edge: "#7E80A8",
    rim: "rgba(168,172,230,.18)",
    symbol: "#FFFFFF",
};

/// The light theme.
pub const PORCELAIN: Colours = Colours {
    page: "#F2ECE3",
    card: "#FBF8F3",
    raised: "#FFFFFF",
    text: "#2A2320",
    quiet: "#4A403A",
    accent: "#393D8F",
    ink: "#FFFFFF",
    danger: "#8C1D18",
    edge: "#85776B",
    rim: "rgba(74,58,46,.18)",
    symbol: "#14131A",
};

impl Colours {
    /// The names that a style sheet uses, such as `var(--bx-text)`.
    #[must_use]
    pub fn sheet(&self) -> String {
        let names = [
            ("page", self.page),
            ("card", self.card),
            ("raised", self.raised),
            ("text", self.text),
            ("quiet", self.quiet),
            ("accent", self.accent),
            ("ink", self.ink),
            ("danger", self.danger),
            ("edge", self.edge),
            ("rim", self.rim),
            ("symbol", self.symbol),
        ];
        let lines = names.map(|(name, value)| format!("  --bx-{name}: {value};\n"));
        format!("window.beonux {{\n{}}}\n", lines.concat())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Red, green and blue of a colour such as `#0D0D18`.
    pub fn parts(colour: &str) -> [f64; 3] {
        [1, 3, 5].map(|at| u8::from_str_radix(&colour[at..at + 2], 16).unwrap().into())
    }

    /// The relative luminance of WCAG 2.
    fn luminance(colour: [f64; 3]) -> f64 {
        let [red, green, blue] = colour.map(|part| {
            let part = part / 255.0;
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    pub fn contrast(one: [f64; 3], other: [f64; 3]) -> f64 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn text_reaches_aaa_and_edges_can_be_seen() {
        for theme in [DUSK, PORCELAIN] {
            let holds = |one: &str, other: &str, least: f64| {
                let found = contrast(parts(one), parts(other));
                assert!(found >= least, "{one} on {other}: {found}");
            };
            for ground in [theme.page, theme.card, theme.raised] {
                holds(theme.text, ground, 7.0);
                holds(theme.quiet, ground, 7.0);
                holds(theme.danger, ground, 7.0);
                holds(theme.edge, ground, 3.0);
            }
            holds(theme.ink, theme.accent, 7.0);
        }
    }

    /// A row under the pointer takes 8 % of the accent, and its words stay as easy to read.
    #[test]
    fn text_reaches_aaa_under_the_pointer() {
        for theme in [DUSK, PORCELAIN] {
            for ground in [theme.page, theme.card, theme.raised] {
                let (over, under) = (parts(theme.accent), parts(ground));
                let tinted = std::array::from_fn(|i| over[i] * 0.08 + under[i] * 0.92);
                for words in [theme.text, theme.quiet, theme.accent] {
                    let found = contrast(parts(words), tinted);
                    assert!(found >= 7.0, "{words} on {ground}: {found}");
                }
            }
        }
    }

    #[test]
    fn black_and_white_are_as_far_apart_as_wcag_says() {
        let found = contrast(parts("#000000"), parts("#FFFFFF"));
        assert!((found - 21.0).abs() < 1e-9, "{found}");
    }

    #[test]
    fn a_sheet_names_every_colour() {
        let sheet = DUSK.sheet();
        assert!(sheet.starts_with("window.beonux {\n  --bx-page: #0D0D18;\n"));
        assert_eq!(sheet.matches("--bx-").count(), 11);
    }
}
