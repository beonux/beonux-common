// SPDX-License-Identifier: MIT OR Apache-2.0
//! Round buttons with one symbol and buttons with words, 44 high, as a finger needs them.
//!
//! A person who sees only the symbol reads the name when the pointer rests on it, and a
//! screen reader says it. Nothing else depends on the pointer.

use gtk::accessible::Property;
use gtk::prelude::*;

use crate::symbol::known;

/// The Beonux symbol on a ground of 16 by 16. It is drawn here and not taken from the icons of the desktop, where the
/// same name gives the mark of whoever made them.
const LOGO: &str = include_str!("logo.path");
/// The width and the height at which it is drawn in the menu button.
const LOGO_SIZE: i32 = 21;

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

/// How much a button matters on its page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// One of several things to do.
    Plain,
    /// What most people do next. Each page has one of these at the most.
    Main,
    /// It takes something away, so it is never the main one.
    Danger,
}

/// A button with words. The keys still belong to the page after a click. Where a long text
/// has no room in one line, it takes more, and is never cut.
#[must_use]
pub fn words(text: &str, weight: Weight) -> gtk::Button {
    let class = match weight {
        Weight::Plain => "plain",
        Weight::Main => "main",
        Weight::Danger => "danger",
    };
    let button = gtk::Button::builder()
        .label(text)
        .focus_on_click(false)
        .valign(gtk::Align::Center)
        .css_classes([class])
        .build();
    wrap(&button);
    button
}

/// Let the words of a button take more lines where one has no room, such as with large letters
/// in a narrow window. A word of more than twelve letters may go on in the next line, and a shorter
/// one stays whole. A button from `words` can do it already.
pub fn wrap(button: &impl IsA<gtk::Button>) {
    let label = button.as_ref().child().and_downcast::<gtk::Label>();
    label.into_iter().for_each(|label| {
        label.set_wrap(true);
        // Two lines of small letters fit into the height of a button, and GTK would take them at once.
        label.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
        let text = label.text();
        if text.split_whitespace().any(|word| word.chars().count() > 12) {
            label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            // Beside another text that has no room either, it would shrink to one letter a line.
            label.set_width_chars(8);
        }
        label.set_justify(gtk::Justification::Center);
    });
}

/// Give a round button a ground, for a place where it stands alone on a page. The main one
/// has the accent.
pub fn ground(button: &impl IsA<gtk::Button>, is_main: bool) {
    let button = button.as_ref();
    button.add_css_class("solid");
    if is_main {
        button.add_css_class("accent");
    }
}

/// Make a round button 89 wide and high: for the one or two deeds that a page is there for.
pub fn enlarge(button: &impl IsA<gtk::Button>) {
    button.as_ref().add_css_class("large");
}

/// The Beonux symbol at the top left of a window, which opens the menu of the app. So does F10.
///
/// It is bare: no tile and no ground. Where it lies on a picture, darken the picture behind it and
/// add the class `over`, which makes it white.
#[must_use]
pub fn menu(name: &str, popover: &impl IsA<gtk::Popover>) -> gtk::MenuButton {
    let button = gtk::MenuButton::builder()
        .child(&logo(LOGO_SIZE))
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

/// The Beonux symbol alone, `size` wide and high, in the colour of the text around it.
///
/// The licence of this crate does not cover the symbol. It is a mark, for apps of Beonux only.
#[must_use]
pub fn logo(size: i32) -> gtk::DrawingArea {
    let logo = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .valign(gtk::Align::Center)
        .halign(gtk::Align::Center)
        .build();
    let path = gtk::gsk::Path::parse(LOGO.trim()).expect("the drawing is a path, as a test shows");
    logo.set_draw_func(move |logo, pen, width, height| {
        let colour = logo.color();
        let [red, green, blue, alpha] = [colour.red(), colour.green(), colour.blue(), colour.alpha()].map(f64::from);
        pen.scale(f64::from(width) / 16.0, f64::from(height) / 16.0);
        pen.set_source_rgba(red, green, blue, alpha);
        path.to_cairo(pen);
        // A pen that failed has nothing to draw on, and GTK says so itself.
        let _ = pen.fill();
    });
    logo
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
    button.set_icon_name(known(symbol));
    button.set_tooltip_text(Some(name));
    button.update_property(&[Property::Label(name)]);
}

/// Put a button on a dark plate of its own, for a place over a film or a photo.
pub fn lay_over(button: &impl IsA<gtk::Button>) {
    button.as_ref().add_css_class("over");
}
