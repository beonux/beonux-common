// SPDX-License-Identifier: MIT OR Apache-2.0
//! Round buttons with one symbol, 44 by 44, as a finger needs them.
//!
//! A person who sees only the symbol reads the name when the pointer rests on it, and a
//! screen reader says it. Nothing else depends on the pointer.

use gtk::accessible::Property;
use gtk::prelude::*;

/// The Beonux symbol, in the colour of the text beside it.
const LOGO: &str = "start-here-symbolic";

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

/// The Beonux symbol at the top left of a window, which opens the menu of the app. So does F10.
///
/// It is bare: no tile and no ground. Where it lies on a picture, darken the picture behind it and
/// add the class `over`, which makes it white.
#[must_use]
pub fn menu(name: &str, popover: &impl IsA<gtk::Popover>) -> gtk::MenuButton {
    let button = gtk::MenuButton::builder()
        .icon_name(LOGO)
        .tooltip_text(name)
        .popover(popover)
        .primary(true)
        .css_classes(["bee"])
        .valign(gtk::Align::Center)
        .halign(gtk::Align::Center)
        .build();
    button.update_property(&[Property::Label(name)]);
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
