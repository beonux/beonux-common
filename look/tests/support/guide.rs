// SPDX-License-Identifier: MIT OR Apache-2.0
//! The last lines of the menu, and the user guide.

use std::time::{Duration, Instant};

use beonux_look::{guide, menu, style};
use gtk::gdk::Key;
use gtk::glib;
use gtk::prelude::*;

use super::about::all;

const TITLE: &str = "Notes User Guide";
const TEXT: &str = "<!-- SPDX -->\n\n# notes: user manual\n\nPress **Save**, or `Ctrl`\nand S.\n\n- One & all\n- [Web](https://beonux.com)\n\n## Keys\n\n| Key | What |\n| :--- | :--- |\n| F1 | This guide |\n\n```sh\nnotes < a\n```\n";

/// The guide, the window on the app and the way out come last, and work.
pub fn ends() {
    let end = menu::End {
        guide: "Notes User Guide",
        about: "About Notes",
        quit: "Quit Notes",
    };
    let line = menu::Line {
        symbol: "document-open-symbolic",
        name: "Open",
        keys: "Ctrl O",
        action: "win.open",
    };
    for (lines, separators) in [(&[line][..], 2), (&[], 1)] {
        let bee = menu::whole("Menu", lines, &end);
        let list = bee.popover().unwrap().child().unwrap();
        let names: Vec<String> = all::<gtk::Label>(&list)
            .iter()
            .map(|name| name.label().into())
            .filter(|name: &String| !name.is_empty())
            .collect();
        assert!(names.ends_with(&["Notes User Guide", "F1", "About Notes", "Quit Notes", "Ctrl Q"].map(str::to_owned)));
        assert_eq!(all::<gtk::Separator>(&list).len(), separators);
        let actions: Vec<_> = all::<gtk::Button>(&list)
            .iter()
            .map(|line| line.action_name())
            .collect();
        let last = ["win.guide", "win.about", "app.quit"].map(|name| Some(name.into()));
        assert!(actions.ends_with(&last));
    }
}

/// What a person reads, and that a second order shows the same window.
pub fn opens() {
    style::install("");
    let over = gtk::Window::new();
    let window = guide::open(&over, TITLE, TEXT);
    assert_eq!(guide::open(&over, TITLE, TEXT), window, "there is one guide");
    let texts: Vec<String> = all::<gtk::Label>(window.upcast_ref())
        .iter()
        .map(|label| label.text().into())
        .collect();
    let wanted = [
        TITLE,
        "Press Save, or Ctrl and S.",
        "•",
        "One & all",
        "•",
        "Web",
        "Keys",
        "Key",
        "What",
        "F1",
        "This guide",
        "notes < a",
    ];
    assert_eq!(texts, wanted);
    window.close();
    assert_ne!(guide::open(&over, TITLE, "No title"), window, "a closed one is gone");
    over.destroy();
}

/// The arrows and the keys Home and End go through a long one. Every other key goes on to GTK.
pub fn scrolls() {
    let over = gtk::Window::new();
    let window = guide::open(&over, TITLE, &"A line.\n\n".repeat(99));
    let place = window
        .child()
        .and_downcast::<gtk::ScrolledWindow>()
        .unwrap()
        .vadjustment();
    let end = Instant::now() + Duration::from_secs(8);
    while place.page_size() == 0.0 || place.upper() < 2.0 * place.page_size() {
        assert!(Instant::now() < end, "it is never laid out");
        glib::MainContext::default().iteration(false);
    }
    let all = window.observe_controllers();
    let mut keys = (0..all.n_items()).filter_map(|at| all.item(at).and_downcast::<gtk::EventControllerKey>());
    let keys = keys.next().unwrap();
    for (key, is_taken, to) in [
        (Key::Down, true, 55.0),
        (Key::Down, true, 110.0),
        (Key::Up, true, 55.0),
        (Key::End, true, place.upper() - place.page_size()),
        (Key::Home, true, 0.0),
        (Key::a, false, 0.0),
    ] {
        let code: u32 = glib::translate::IntoGlib::into_glib(key);
        let none = gtk::gdk::ModifierType::empty();
        let taken = keys.emit_by_name::<bool>("key-pressed", &[&code, &0_u32, &none]);
        assert_eq!((taken, place.value()), (is_taken, to), "{key:?}");
    }
    over.destroy();
}
