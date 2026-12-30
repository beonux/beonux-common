// SPDX-License-Identifier: MIT OR Apache-2.0
//! The controls in a real GTK, on a screen that may be a virtual one.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use beonux_look::{button, menu, style};
use gtk::prelude::*;

/// The text of the dark theme.
const LIGHT_INK: &str = "rgb(241,240,248)";
/// The word that makes this program try a desktop without settings.
const BARE: &str = "bare";

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    if std::env::args().any(|word| word == BARE) {
        style::install("");
        assert_eq!(ink(), LIGHT_INK);
        return;
    }
    let tries: [(&str, fn()); 7] = [
        ("GTK understands every rule in both themes", every_rule),
        ("each round button has room for a finger", room_for_a_finger),
        ("a button has its name and a new one after a change", names),
        ("the Beonux symbol opens the menu and stays bare", bee),
        ("a line of the menu does its work and closes the menu", lines),
        ("a second window follows the desktop", follows),
        ("a desktop without the setting gets the dark theme", bare),
    ];
    for (name, attempt) in tries {
        attempt();
        println!("ok    {name}");
    }
}

fn faults(sheet: &str) -> Vec<String> {
    let provider = gtk::CssProvider::new();
    let found = Rc::new(RefCell::new(Vec::new()));
    let faults = Rc::clone(&found);
    provider.connect_parsing_error(move |_, section, error| {
        faults.borrow_mut().push(format!("{}: {error}", section.to_str()));
    });
    provider.load_from_string(sheet);
    found.take()
}

fn every_rule() {
    for dark in [true, false] {
        assert_eq!(faults(&style::sheet(dark, "")), [""; 0]);
    }
    assert_eq!(faults("button { colour: red; }").len(), 1, "a fault is found");
}

/// The least width and height of a widget.
fn least(widget: &impl IsA<gtk::Widget>) -> [i32; 2] {
    [gtk::Orientation::Horizontal, gtk::Orientation::Vertical].map(|side| widget.as_ref().measure(side, -1).0)
}

fn room_for_a_finger() {
    style::install("");
    let play = button::round("media-playback-start-symbolic", "Play");
    let words = button::toggle("media-view-subtitles-symbolic", "Subtitles");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    row.append(&play);
    row.append(&words);
    let window = gtk::Window::builder().css_classes(["beonux"]).child(&row).build();
    window.present();
    assert_eq!([least(&play), least(&words)], [[44, 44]; 2]);
    button::lay_over(&play);
    words.set_active(true);
    assert_eq!([least(&play), least(&words)], [[44, 44]; 2], "nothing moves");
    window.destroy();
}

fn names() {
    let play = button::round("media-playback-start-symbolic", "Play");
    let seen = |button: &gtk::Button| (button.icon_name(), button.tooltip_text());
    let as_text = |symbol: &str, name: &str| (Some(symbol.into()), Some(name.into()));
    assert_eq!(seen(&play), as_text("media-playback-start-symbolic", "Play"));
    button::change(&play, "media-playback-pause-symbolic", "Pause");
    assert_eq!(seen(&play), as_text("media-playback-pause-symbolic", "Pause"));
}

/// The first drawing in a part of the window.
fn drawing(part: &gtk::Widget) -> Option<gtk::DrawingArea> {
    let mut parts = std::iter::successors(part.first_child(), WidgetExt::next_sibling);
    part.clone()
        .downcast()
        .ok()
        .or_else(|| parts.find_map(|part| drawing(&part)))
}

/// The b itself is on the screen, whatever icons the desktop has: its stem and its bowl, and nothing inside.
fn drawn(button: &gtk::Widget) {
    let logo = drawing(button).expect("a drawing, not an icon");
    let work = gtk::glib::MainContext::default();
    while logo.width() == 0 || work.pending() {
        work.iteration(false);
    }
    let picture = gtk::gdk::prelude::PaintableExt::current_image(&gtk::WidgetPaintable::new(Some(&logo)));
    let sheet = gtk::Snapshot::new();
    picture.snapshot(&sheet, 21.0, 21.0);
    let node = sheet.to_node().expect("something is drawn");
    let sheet = button.native().unwrap().renderer().unwrap().render_texture(node, None);
    assert_eq!((sheet.width(), sheet.height()), (21, 21));
    let mut signs = vec![0; 21 * 21 * 4];
    sheet.download(&mut signs, 21 * 4);
    let ink = |x: usize, y: usize| signs[(y * 21 + x) * 4 + 3];
    assert_eq!(
        [ink(4, 5), ink(4, 13), ink(16, 13), ink(10, 19)],
        [255; 4],
        "stem and bowl"
    );
    assert_eq!(
        [ink(10, 13), ink(16, 3), ink(0, 0)],
        [0; 3],
        "nothing inside or beside it"
    );
}

fn bee() {
    let popover = gtk::Popover::builder().child(&gtk::Label::new(Some("About"))).build();
    let bee = button::menu("Menu", &popover);
    let window = gtk::Window::builder().css_classes(["beonux"]).child(&bee).build();
    window.present();
    let inner = bee.first_child().unwrap();
    assert_eq!([least(&bee), least(&inner)], [[44, 44]; 2]);
    assert_eq!(bee.tooltip_text().as_deref(), Some("Menu"));
    assert!(bee.is_primary(), "F10 opens it");
    let page = inner.color();
    bee.popup();
    assert!(bee.is_active() && popover.is_visible());
    assert_eq!(
        (inner.color(), least(&bee)),
        (page, [44, 44]),
        "it looks the same while the menu is open"
    );
    bee.popdown();
    drawn(&inner);
    bee.add_css_class("over");
    assert_eq!(inner.color().to_string(), "rgb(255,255,255)");
    window.destroy();
}

fn lines() {
    let done = Rc::new(RefCell::new(0));
    let open = gtk::gio::SimpleAction::new("open", None);
    let seen = Rc::clone(&done);
    open.connect_activate(move |_, _| *seen.borrow_mut() += 1);
    let actions = gtk::gio::SimpleActionGroup::new();
    actions.add_action(&open);
    let line = |name, keys, action| menu::Line {
        symbol: "document-open-symbolic",
        name,
        keys,
        action,
    };
    let bee = menu::of(
        "Menu",
        &[line("Open…", "Ctrl O", "win.open"), line("Print…", "", "win.print")],
    );
    let window = gtk::Window::builder().css_classes(["beonux"]).child(&bee).build();
    window.insert_action_group("win", Some(&actions));
    window.present();
    bee.popup();
    let list = bee.popover().unwrap().child().unwrap();
    let rows = [list.first_child(), list.last_child()].map(|row| row.and_downcast::<gtk::Button>().unwrap());
    let sizes = rows.clone().map(|row| least(&row)[1]);
    assert_eq!(sizes, [44, 44], "a finger hits each line");
    assert_eq!(
        rows.clone().map(|row| row.is_sensitive()),
        [true, false],
        "a line without its action is off"
    );
    rows[0].emit_clicked();
    assert_eq!((*done.borrow(), bee.is_active()), (1, false));
    window.destroy();
}

/// The colour of the text in a window of ours.
fn ink() -> String {
    let label = gtk::Label::new(Some("Text"));
    let window = gtk::Window::builder().css_classes(["beonux"]).child(&label).build();
    window.present();
    let colour = label.color().to_string();
    window.destroy();
    colour
}

fn follows() {
    let settings = gtk::gio::Settings::new("org.gnome.desktop.interface");
    for (scheme, colour) in [
        ("prefer-dark", LIGHT_INK),
        ("default", "rgb(42,35,32)"),
        ("prefer-dark", LIGHT_INK),
        ("prefer-light", "rgb(42,35,32)"),
    ] {
        settings.set_string("color-scheme", scheme).unwrap();
        while gtk::glib::MainContext::default().iteration(false) {}
        assert_eq!(ink(), colour, "{scheme}");
    }
}

fn bare() {
    let program = std::env::current_exe().unwrap();
    let ended = Command::new(program)
        .arg(BARE)
        .env("XDG_DATA_DIRS", "/nowhere")
        .env_remove("GSETTINGS_SCHEMA_DIR")
        .status();
    assert!(ended.unwrap().success());
}
