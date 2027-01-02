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
    grouped(name, &[lines])
}

/// The same with a hairline between the groups. A group without a line leaves none.
fn grouped(name: &str, groups: &[&[Line<'_>]]) -> gtk::MenuButton {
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
    for group in groups.iter().filter(|group| !group.is_empty()) {
        if list.first_child().is_some() {
            list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        }
        group.iter().for_each(|line| list.append(&row(line, &popover)));
    }
    button::menu(name, &popover)
}

/// The names of the last lines, in the language of the person. They are the same in every Beonux app.
#[derive(Clone, Copy, Debug)]
pub struct End<'a> {
    /// The guide, such as "Calendar User Guide". F1 opens it too, with the action `win.guide`.
    pub guide: &'a str,
    /// The window on the app, such as "About Calendar", with the action `win.about`.
    pub about: &'a str,
    /// The way out, such as "Quit Calendar", with the action `app.quit`.
    pub quit: &'a str,
}

/// The whole menu of an app: these lines, then the guide and the window on the app, then the way out. The actions
/// and their keys are the app's own.
#[must_use]
pub fn whole(name: &str, lines: &[Line<'_>], end: &End<'_>) -> gtk::MenuButton {
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    let helps = [
        line("help-browser-symbolic", end.guide, "F1", "win.guide"),
        line("help-about-symbolic", end.about, "", "win.about"),
    ];
    let quit = [line("application-exit-symbolic", end.quit, "Ctrl Q", "app.quit")];
    grouped(name, &[lines, &helps, &quit])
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
