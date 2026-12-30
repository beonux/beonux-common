// SPDX-License-Identifier: MIT OR Apache-2.0
//! The ways through an app. A wide window has them at its side, and a narrow one at its lower
//! edge, near the thumb. Both show the same symbols and the same names.

use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

/// One way.
#[derive(Clone, Debug)]
pub struct Way {
    /// The button. Give it the action that opens the page, and GTK marks the open one.
    pub button: gtk::ToggleButton,
    /// Its symbol and its name. A way at the side has room for a number after them.
    pub parts: gtk::Box,
}

/// A way at the side.
#[must_use]
pub fn side(symbol: &impl IsA<gtk::Widget>, name: &str) -> Way {
    let word = gtk::Label::builder().label(name).xalign(0.0).hexpand(true).build();
    make(symbol, &word, Orientation::Horizontal, "way")
}

/// A way at the lower edge.
#[must_use]
pub fn tab(symbol: &impl IsA<gtk::Widget>, name: &str) -> Way {
    let word = gtk::Label::new(Some(name));
    symbol.set_halign(Align::Center);
    make(symbol, &word, Orientation::Vertical, "tab")
}

fn make(symbol: &impl IsA<gtk::Widget>, word: &gtk::Label, side: Orientation, class: &str) -> Way {
    let is_tab = side == Orientation::Vertical;
    let parts = gtk::Box::builder()
        .orientation(side)
        .spacing(if is_tab { 3 } else { 13 })
        .valign(Align::Center)
        .build();
    parts.append(symbol);
    parts.append(word);
    let button = gtk::ToggleButton::builder()
        .child(&parts)
        .focus_on_click(false)
        .css_classes([class])
        .build();
    button.update_property(&[Property::Label(&word.label())]);
    Way { button, parts }
}
