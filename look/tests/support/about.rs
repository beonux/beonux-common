// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window behind the last line of the menu.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_look::about;
use gtk::prelude::*;

/// Every widget below this one that is a `T`.
fn all<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Vec<T> {
    let mut found: Vec<T> = widget.clone().downcast().into_iter().collect();
    let mut next = widget.first_child();
    while let Some(child) = next {
        found.extend(all::<T>(&child));
        next = child.next_sibling();
    }
    found
}

/// What the window shows, and that its main button closes it.
pub fn tells() {
    let over = gtk::Window::new();
    let words = about::About {
        title: "About Notes",
        name: "Notes",
        version: "Version 0.0.1",
        sentence: "Short texts, kept on this computer.",
        licence: "© 2027 Somebody. Free software, GPL-3.0-or-later.",
        page: ("Website", "https://example.org"),
        close: "Close",
    };
    let window = about::open(&over, &words);
    assert!(window.is_modal() && window.transient_for().as_ref() == Some(&over));
    assert_eq!(window.title().as_deref(), Some(words.title));
    let texts: Vec<String> = all::<gtk::Label>(window.upcast_ref())
        .iter()
        .map(|label| label.text().into())
        .collect();
    for part in [
        words.name,
        words.version,
        words.sentence,
        words.licence,
        words.page.0,
        words.close,
    ] {
        assert!(texts.iter().any(|text| text == part), "{part}");
    }
    let buttons: Vec<gtk::Button> = all(window.upcast_ref());
    assert!(
        buttons
            .iter()
            .all(|button| button.measure(gtk::Orientation::Vertical, -1).0 >= 44),
        "a finger hits each button"
    );
    let focus = gtk::prelude::GtkWindowExt::focus(&window);
    assert_eq!(
        focus.as_ref(),
        buttons.last().map(|button| button.upcast_ref()),
        "Enter closes it"
    );
    let labels: Vec<gtk::Label> = all(window.upcast_ref());
    assert!(
        labels.iter().all(|label| label.selection_bounds().is_none()),
        "nothing is marked"
    );
    let gone = Rc::new(RefCell::new(false));
    let seen = Rc::clone(&gone);
    window.connect_close_request(move |_| {
        *seen.borrow_mut() = true;
        gtk::glib::Propagation::Proceed
    });
    buttons.last().unwrap().emit_clicked();
    assert!(*gone.borrow());
    over.destroy();
}
