// SPDX-License-Identifier: MIT OR Apache-2.0
//! Round buttons with one symbol, 44 by 44, as a finger needs them.
//!
//! A person who sees only the symbol reads the name when the pointer rests on it, and a
//! screen reader says it. Nothing else depends on the pointer.

use gtk::accessible::Property;
use gtk::prelude::*;

/// A button that does something. `symbol` is the name of an icon.
#[must_use]
pub fn round(symbol: &str, name: &str) -> gtk::Button {
    let button = gtk::Button::new();
    dress(&button, symbol, name);
    button
}

/// A button that is on or off, such as for the words under a film.
#[must_use]
pub fn toggle(symbol: &str, name: &str) -> gtk::ToggleButton {
    let button = gtk::ToggleButton::new();
    dress(&button, symbol, name);
    button
}

fn dress(button: &impl IsA<gtk::Button>, symbol: &str, name: &str) {
    let button = button.as_ref();
    button.add_css_class("round");
    button.set_valign(gtk::Align::Center);
    button.set_halign(gtk::Align::Center);
    change(button, symbol, name);
}

/// Give a button another symbol and name, such as Pause in the place of Play.
pub fn change(button: &impl IsA<gtk::Button>, symbol: &str, name: &str) {
    let button = button.as_ref();
    button.set_icon_name(symbol);
    button.set_tooltip_text(Some(name));
    button.update_property(&[Property::Label(name)]);
}

/// Put a button on a dark plate of its own, for a place over a film or a photo.
pub fn lay_over(button: &impl IsA<gtk::Button>) {
    button.as_ref().add_css_class("over");
}
