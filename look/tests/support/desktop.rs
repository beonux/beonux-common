// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a desktop decides: how large letters are, and which symbols there are.

use beonux_look::{button, style, symbol};
use gtk::prelude::*;

use crate::{least, window};

/// A drawing for a symbol.
const TICK: &str = "<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'><path d='M3 8l3 3 7-7'/></svg>";

/// Letters as large as a person has chosen.
pub fn grows() {
    style::install(".note { font-size: 21px; }");
    let text = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let notes = ["", "note"].map(|class| gtk::Label::builder().label("Letters").css_classes([class]).build());
    notes.iter().for_each(|note| text.append(note));
    let window = window(&text);
    let wide = || [0, 1].map(|note: usize| least(&notes[note])[0]);
    let before = wide();
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 2);
    let after = wide();
    settings.set_gtk_xft_dpi(usual);
    for note in [0, 1] {
        assert!((after[note] - 2 * before[note]).abs() <= 2, "{before:?} {after:?}");
    }
    assert_eq!(wide(), before);
    window.destroy();
}

/// First without the symbol, then with a folder that holds it.
pub fn symbols() {
    let theme = gtk::IconTheme::for_display(&gtk::gdk::Display::default().unwrap());
    let tick = || button::round("emblem-ok-symbolic", "Done").icon_name().unwrap();
    gtk::Settings::default()
        .unwrap()
        .set_gtk_icon_theme_name(Some("hicolor"));
    assert_eq!(tick(), "object-select-symbolic");
    assert_eq!(symbol::known("list-add-symbolic"), "list-add-symbolic");
    let folder = std::env::temp_dir().join(format!("beonux-symbols-{}", std::process::id()));
    let place = folder.join("hicolor/scalable/actions");
    std::fs::create_dir_all(&place).unwrap();
    std::fs::write(place.join("emblem-ok-symbolic.svg"), TICK).unwrap();
    theme.add_search_path(&folder);
    assert_eq!(tick(), "emblem-ok-symbolic");
    std::fs::remove_dir_all(&folder).unwrap();
}
