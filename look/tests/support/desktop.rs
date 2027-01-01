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
    assert_eq!(style::room(600), 300);
    settings.set_gtk_xft_dpi(usual);
    for note in [0, 1] {
        assert!((after[note] - 2 * before[note]).abs() <= 2, "{before:?} {after:?}");
    }
    assert_eq!(wide(), before);
    assert_eq!(style::room(600), 600, "the usual letters need the usual room");
    window.destroy();
}

/// The words of a button take more lines when one has no room, and a symbol stays as it is.
pub fn folds() {
    let long = button::words("Supprimer seulement celui-ci", button::Weight::Danger);
    let round = button::round("list-add-symbolic", "Add");
    button::wrap(&round);
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.append(&long);
    page.append(&round);
    let window = window(&page);
    let size = |side, room| long.measure(side, room);
    let (least, whole, ..) = size(gtk::Orientation::Horizontal, -1);
    assert!(least * 3 / 2 < whole, "{least} {whole}");
    let high = |room| size(gtk::Orientation::Vertical, room).0;
    assert!(high(least) > high(whole) + 10, "{} {}", high(least), high(whole));
    assert_eq!(round.icon_name().unwrap(), "list-add-symbolic");
    // One word without an end, as German has them.
    let word = button::words("Geschwindigkeitsbegrenzung", button::Weight::Plain);
    let (least, whole, ..) = word.measure(gtk::Orientation::Horizontal, -1);
    assert!(least * 2 < whole && least > 44, "{least} {whole}");
    let word = button::words("Save", button::Weight::Plain);
    let (least, whole, ..) = word.measure(gtk::Orientation::Horizontal, -1);
    assert_eq!(least, whole, "a short word stays whole");
    window.destroy();
}

/// Small letters leave room for two lines in the height of a button. Words that have room for one line still keep it.
pub fn stays_in_a_line() {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    let mut folded = Vec::new();
    for dpi in [64, 72, 80, 88, 92, 96, 115, 144] {
        settings.set_gtk_xft_dpi(dpi * 1024);
        let foot = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let names = [
            "Fermer",
            "Pas maintenant",
            "Ouvrir les réglages",
            "Paramètres supplémentaires",
        ];
        let buttons = names.map(|name| button::words(name, button::Weight::Plain));
        buttons.iter().for_each(|button| foot.append(button));
        let window = window(&foot);
        for button in &buttons {
            let label = button.child().and_downcast::<gtk::Label>().unwrap();
            if label.layout().line_count() != 1 {
                folded.push(format!("{} at {dpi}", label.label()));
            }
        }
        window.destroy();
    }
    settings.set_gtk_xft_dpi(usual);
    assert!(folded.is_empty(), "in two lines: {folded:?}");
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
