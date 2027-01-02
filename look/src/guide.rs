// SPDX-License-Identifier: MIT OR Apache-2.0
//! The user guide of an app, in a window of its own. An app takes its manual along, with
//! `include_str!("USER-MANUAL.md")`, so the guide needs no network, no file and no other program.

use gtk::gdk::Key;
use gtk::prelude::*;
use gtk::{Orientation, glib};

use crate::about::leaves_on_escape;
use crate::manual::{Block, read};
use crate::row::part;

/// The size of the window, in a golden step of 466 to 754, and how wide a line of text gets at most.
const WIDTH: i32 = 610;
const HEIGHT: i32 = 754;
/// How far an arrow key goes.
const STEP: f64 = 55.0;
/// By this name a window that is open is found again.
const NAME: &str = "beonux-guide";

/// Open the guide beside the window of the app, or show the one that is open already. Escape closes it. The title
/// is such as "Calendar User Guide", and takes the place of the one in the text.
pub fn open(over: &impl IsA<gtk::Window>, title: &str, text: &str) -> gtk::Window {
    let over = over.upcast_ref::<gtk::Window>();
    let all = gtk::Window::list_toplevels().into_iter();
    let mut windows = all.filter_map(|one| one.downcast::<gtk::Window>().ok());
    let window = windows
        .find(|one| one.widget_name() == NAME && one.transient_for().as_ref() == Some(over))
        .unwrap_or_else(|| build(over, title, text));
    window.present();
    window
}

fn build(over: &gtk::Window, title: &str, text: &str) -> gtk::Window {
    let scrolls = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .focusable(true)
        .child(&page(title, text))
        .build();
    scrolls.update_property(&[gtk::accessible::Property::Label(title)]);
    let window = gtk::Window::builder()
        .name(NAME)
        .title(title)
        .transient_for(over)
        .default_width(WIDTH)
        .default_height(HEIGHT)
        .css_classes(["beonux"])
        .child(&scrolls)
        .build();
    leaves_on_escape(&window);
    window.add_controller(arrows(&scrolls));
    gtk::prelude::GtkWindowExt::set_focus(&window, Some(&scrolls));
    window
}

/// The arrows go through the text, as nothing else in the window wants them. Page up and down are GTK's own.
fn arrows(scrolls: &gtk::ScrolledWindow) -> gtk::EventControllerKey {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let place = scrolls.vadjustment();
    keys.connect_key_pressed(move |_, key, _, _| {
        let to = match key {
            Key::Up => place.value() - STEP,
            Key::Down => place.value() + STEP,
            Key::Home => place.lower(),
            Key::End => place.upper(),
            _ => return glib::Propagation::Proceed,
        };
        place.set_value(to);
        glib::Propagation::Stop
    });
    keys
}

fn page(title: &str, text: &str) -> gtk::Box {
    let page = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(13)
        .css_classes(["guide"])
        .build();
    let name = words(&glib::markup_escape_text(title));
    name.add_css_class("title");
    name.set_accessible_role(gtk::AccessibleRole::Heading);
    page.append(&name);
    for block in read(text) {
        // The name of the window stands above already.
        if !matches!(block, Block::Title(1, _)) {
            page.append(&piece(&block));
        }
    }
    page
}

fn piece(block: &Block) -> gtk::Widget {
    match block {
        Block::Title(_, name) => {
            let name = part(name);
            name.set_use_markup(true);
            name.upcast()
        }
        Block::Words(text) => words(text).upcast(),
        Block::Point(text) => {
            let point = gtk::Box::new(Orientation::Horizontal, 8);
            let dot = gtk::Label::builder().label("•").valign(gtk::Align::Start).build();
            point.append(&dot);
            point.append(&words(text));
            point.upcast()
        }
        Block::Code(text) => {
            let code = gtk::Label::builder().label(text).selectable(true).build();
            code.add_css_class("code");
            left(&code);
            code.upcast()
        }
        Block::Table(rows) => table(rows).upcast(),
    }
}

/// A table. Each column takes the same share of what is left, so the lines stand below each other.
fn table(rows: &[Vec<String>]) -> gtk::Grid {
    let table = gtk::Grid::builder().column_spacing(21).row_spacing(8).build();
    let columns = rows.iter().map(Vec::len).max().unwrap_or(1) as i32;
    for (at, row) in (0..).zip(rows) {
        for (column, cell) in (0..).zip(row) {
            let cell = words(cell);
            cell.set_valign(gtk::Align::Start);
            if at == 0 {
                cell.add_css_class("heading");
            }
            table.attach(&cell, column, 2 * at, 1, 1);
        }
        table.attach(&gtk::Separator::new(Orientation::Horizontal), 0, 2 * at + 1, columns, 1);
    }
    table
}

fn words(marked: &str) -> gtk::Label {
    let label = gtk::Label::builder().label(marked).use_markup(true).build();
    left(&label);
    label
}

fn left(label: &gtk::Label) {
    label.set_xalign(0.0);
    label.set_hexpand(true);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
}
