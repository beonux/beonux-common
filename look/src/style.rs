// SPDX-License-Identifier: MIT OR Apache-2.0
//! Colours, sizes and type for every window with the class `beonux`.

use gtk::prelude::*;
use gtk::{gdk, gio};

use crate::colours::{DUSK, PORCELAIN};

/// The rules that all apps share.
const SHARED: &str = include_str!("style.css");

/// The whole style sheet of an app, with its own rules at the end.
#[must_use]
pub fn sheet(dark: bool, own: &str) -> String {
    let colours = if dark { DUSK } else { PORCELAIN };
    let all = [&colours.sheet(), SHARED, own].concat();
    // On a Mac a point has another size, and no setting for it.
    #[cfg(not(target_os = "macos"))]
    let all = growing(&all);
    all
}

/// The same with the sizes of letters in points. GTK lets those follow the text size that a person
/// has chosen for the desktop, and never one in pixels. At the usual size both are the same.
/// What is 29 or more, where Beonux Display begins, is large enough for everybody and would only
/// burst a page.
#[cfg(not(target_os = "macos"))]
fn growing(sheet: &str) -> String {
    const SIZE: &str = "font-size: ";
    let mut parts = sheet.split(SIZE);
    let mut all = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let size = part
            .split_once("px")
            .and_then(|(size, rest)| Some((size.parse::<f64>().ok()?, rest)));
        let size = size.filter(|(size, _)| *size < 29.0);
        all += SIZE;
        match size {
            // 96 pixels and 72 points are an inch.
            Some((size, rest)) => all += &format!("{}pt{rest}", size * 72.0 / 96.0),
            None => all += part,
        }
    }
    all
}

/// The setting that says whether the desktop is dark, if this desktop has it.
fn scheme() -> Option<gio::Settings> {
    const ID: &str = "org.gnome.desktop.interface";
    let schema = gio::SettingsSchemaSource::default().and_then(|source| source.lookup(ID, true))?;
    schema.has_key("color-scheme").then(|| gio::Settings::new(ID))
}

/// The desktop writes "default" for light, and some programs write "prefer-light".
fn is_dark(settings: &gio::Settings) -> bool {
    settings.string("color-scheme") == "prefer-dark"
}

/// Use our style and the app's own rules for every window, and follow the desktop between
/// dark and light. Call it once, when the app has started. A desktop that does not say
/// what it wants gets the dark theme.
///
/// # Panics
///
/// When GTK has not started.
pub fn install(own: &'static str) {
    let provider = gtk::CssProvider::new();
    let display = gdk::Display::default().expect("GTK has started, so it has a screen");
    let level = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
    gtk::style_context_add_provider_for_display(&display, &provider, level);
    let settings = scheme();
    let load = move |dark: bool| provider.load_from_string(&sheet(dark, own));
    load(settings.as_ref().is_none_or(is_dark));
    if let Some(settings) = settings {
        settings.connect_changed(Some("color-scheme"), move |settings, _| load(is_dark(settings)));
        // The signal lasts as long as the object, so keep it for the whole run.
        std::mem::forget(settings);
    }
}

/// The room that a width has for the letters that a person has chosen. With letters half as large
/// again a window of 600 has the room of one of 400. Compare this, and not the width itself, with
/// the width at which your window puts its parts below each other.
#[must_use]
pub fn room(width: i32) -> i32 {
    width * USUAL / inch()
}

/// So many points to an inch have the usual letters.
const USUAL: i32 = 96;

/// So many have the letters that a person has chosen. Smaller ones need the usual room.
#[cfg(not(target_os = "macos"))]
fn inch() -> i32 {
    // The setting counts in parts of 1024.
    gtk::Settings::default().map_or(USUAL, |settings| (settings.gtk_xft_dpi() / 1024).max(USUAL))
}

/// A Mac has the setting too, and there it says nothing about our letters.
#[cfg(target_os = "macos")]
fn inch() -> i32 {
    USUAL
}

/// The sizes in a style sheet that are no golden step. An app tests its own rules with it.
#[must_use]
pub fn uneven(sheet: &str) -> Vec<&str> {
    const GOLDEN: [&str; 13] = ["1", "2", "3", "5", "8", "11", "13", "18", "21", "29", "34", "55", "89"];
    let mut parts: Vec<&str> = sheet.split("px").collect();
    parts.pop();
    let sizes = parts.into_iter().map(|part| {
        let start = part.trim_end_matches(|sign: char| sign.is_ascii_digit() || sign == '.');
        &part[start.len()..]
    });
    sizes.filter(|size| !GOLDEN.contains(size)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colours::tests::{contrast, parts};

    #[test]
    fn every_size_is_a_golden_step() {
        assert!(SHARED.matches("px").count() > 10, "the sheet is read");
        assert_eq!(uneven(SHARED), [""; 0]);
        assert_eq!(uneven("margin: 5px 7px 1.5px;"), ["7", "1.5"]);
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn letters_are_in_points_and_rooms_in_pixels() {
        let rule = "a { font-size: 13px; margin: 5px; } b { font-size: 1.5em; margin: 8px; } i { font-size: 29px; }";
        assert_eq!(
            growing(rule),
            "a { font-size: 9.75pt; margin: 5px; } b { font-size: 1.5em; margin: 8px; } i { font-size: 29px; }"
        );
        assert!(!sheet(true, rule).contains("font-size: 13px"));
    }

    #[test]
    fn the_display_font_is_never_small() {
        let is_large = |rule: &str| ["29px", "34px", "55px", "89px"].iter().any(|size| rule.contains(size));
        let small = |sheet: &str| {
            sheet
                .split('}')
                .any(|rule| rule.contains("Beonux Display") && !is_large(rule))
        };
        assert!(!small(SHARED), "in small words the arms of its x fall apart");
        assert!(small(".part { font-family: \"Beonux Display\"; font-size: 18px; }"));
    }

    #[test]
    fn a_class_can_choose_its_font_and_has_only_ours() {
        assert!(!SHARED.contains(".beonux *"), "it would outrank a class");
        for line in SHARED.lines().filter(|line| line.contains("font-family")) {
            assert!(line.contains("Beonux Sans"), "{line}");
        }
    }

    #[test]
    fn a_button_over_any_picture_reaches_aaa() {
        let rule = SHARED
            .lines()
            .find(|line| line.starts_with("button.round.over {"))
            .unwrap();
        assert!(rule.contains("rgba(13,13,24,.8); color: #FFFFFF"), "{rule}");
        assert!(SHARED.contains("button.round.over:disabled { color: #9A9AB0; }"));
        let (plate, white) = (parts("#0D0D18"), parts("#FFFFFF"));
        for picture in ["#FFFFFF", "#000000", "#FFFF00", "#00FF00"] {
            let picture = parts(picture);
            let seen = [0, 1, 2].map(|at| plate[at] * 0.8 + picture[at] * 0.2);
            assert!(contrast(white, seen) >= 7.0, "{picture:?}");
            assert!(
                contrast(parts("#9A9AB0"), seen) >= 3.0,
                "one that waits, on {picture:?}"
            );
        }
    }

    #[test]
    fn the_rules_of_the_app_come_last() {
        for (dark, page) in [(true, "#0D0D18"), (false, "#F2ECE3")] {
            let sheet = sheet(dark, ".sheet { padding: 5px; }");
            assert!(sheet.contains(&format!("--bx-page: {page};")));
            assert!(sheet.ends_with(".sheet { padding: 5px; }"));
        }
    }
}
