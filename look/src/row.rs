// SPDX-License-Identifier: MIT OR Apache-2.0
//! Settings that belong together: a card with one line for each, the name at its left and the
//! control that changes it at its right.

use gtk::Orientation;
use gtk::prelude::*;

/// A card for lines.
#[must_use]
pub fn sheet() -> gtk::Box {
    gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .css_classes(["sheet"])
        .build()
}

/// A line of a card. The control goes to the right edge.
#[must_use]
pub fn line(name: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let line = gtk::Box::builder().spacing(13).css_classes(["line"]).build();
    let word = gtk::Label::builder().label(name).xalign(0.0).hexpand(true).build();
    control.set_valign(gtk::Align::Center);
    line.append(&word);
    line.append(control);
    line
}

/// The name of a part of a page, above its list. It takes more lines where one has no room.
#[must_use]
pub fn part(name: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(name)
        .xalign(0.0)
        .wrap(true)
        .accessible_role(gtk::AccessibleRole::Heading)
        .css_classes(["part"])
        .build()
}
