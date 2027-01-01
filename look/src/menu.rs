// SPDX-License-Identifier: MIT OR Apache-2.0
//! The menu behind the Beonux symbol: a few lines, each at least 44 high.

use gtk::accessible::Property;
use gtk::prelude::*;

use crate::button;
use crate::symbol::known;

/// The least width, so that a menu with short names is still easy to hit.
const WIDTH: i32 = 233;

/// One line of the menu. The symbol helps to find it again, and the keys teach the shorter way.
#[derive(Clone, Copy, Debug)]
pub struct Line<'a> {
    /// The name of an icon.
    pub symbol: &'a str,
    /// What it does, in the language of the person.
    pub name: &'a str,
    /// The keys that do the same, such as `Ctrl O`. Empty if there are none.
    pub keys: &'a str,
    /// The action of the window or of the app, such as `win.open`, or `win.page::sound` with a word for it. While it is disabled, so is the line.
    pub action: &'a str,
}

/// The Beonux symbol with these lines behind it. A line closes the menu, then does its work.
#[must_use]
pub fn of(name: &str, lines: &[Line<'_>]) -> gtk::MenuButton {
    let list = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .width_request(WIDTH)
        .build();
    let popover = gtk::Popover::builder()
        .child(&list)
        .has_arrow(false)
        .halign(gtk::Align::Start)
        .css_classes(["lines"])
        .build();
    for line in lines {
        list.append(&row(line, &popover));
    }
    button::menu(name, &popover)
}

fn row(line: &Line<'_>, popover: &gtk::Popover) -> gtk::Button {
    let parts = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    parts.append(&gtk::Image::from_icon_name(known(line.symbol)));
    let name = gtk::Label::builder().label(line.name).xalign(0.0).hexpand(true).build();
    let keys = gtk::Label::builder().label(line.keys).css_classes(["quiet"]).build();
    parts.append(&name);
    parts.append(&keys);
    let row = gtk::Button::builder().child(&parts).build();
    row.set_detailed_action_name(line.action);
    row.update_property(&[Property::Label(line.name), Property::KeyShortcuts(line.keys)]);
    let menu = popover.downgrade();
    row.connect_clicked(move |_| {
        menu.upgrade().inspect(gtk::Popover::popdown);
    });
    row
}
