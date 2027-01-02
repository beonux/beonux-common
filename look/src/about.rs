// SPDX-License-Identifier: MIT OR Apache-2.0
//! The window behind "About", the last line in the menu of every app.

use gtk::prelude::*;

use crate::button::{self, Weight};

/// The width and the height of the Beonux symbol in it.
const LOGO: i32 = 55;
/// The width of the window. A long text goes on in the next line.
const WIDTH: i32 = 377;

/// What the window says, each text in the language of the person.
#[derive(Clone, Copy, Debug)]
pub struct About<'a> {
    /// The title of the window, such as "About Calendar".
    pub title: &'a str,
    /// The name of the app.
    pub name: &'a str,
    /// The version with its word, such as "Version 0.0.1". A person can mark and copy it.
    pub version: &'a str,
    /// One sentence on what the app is for.
    pub sentence: &'a str,
    /// Who made it and under which licence, best in two lines.
    pub licence: &'a str,
    /// The words on the button that opens the page of the app, and its address.
    pub page: (&'a str, &'a str),
    /// The word on the button that closes the window.
    pub close: &'a str,
}

/// Open the window over that of the app. Escape closes it too. It asks nobody anything: the page of the app opens
/// only after a press, in the browser.
pub fn open(over: &impl IsA<gtk::Window>, about: &About<'_>) -> gtk::Window {
    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(13)
        .margin_top(34)
        .margin_bottom(21)
        .margin_start(21)
        .margin_end(21)
        .build();
    page.append(&button::logo(LOGO));
    page.append(&text(about.name, "title"));
    let version = text(about.version, "quiet");
    version.set_selectable(true);
    page.append(&version);
    page.append(&text(about.sentence, "name"));
    page.append(&text(about.licence, "quiet"));
    let window = gtk::Window::builder()
        .title(about.title)
        .transient_for(over)
        .modal(true)
        .resizable(false)
        .default_width(WIDTH)
        .css_classes(["beonux"])
        .child(&page)
        .build();
    let close = buttons(&page, about, &window);
    leaves_on_escape(&window);
    // The version can be marked. It would take the keys first, and then it opens marked.
    gtk::prelude::GtkWindowExt::set_focus(&window, Some(&close));
    window.present();
    window
}

fn text(words: &str, class: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(words)
        .wrap(true)
        .justify(gtk::Justification::Center)
        .max_width_chars(34)
        .css_classes([class])
        .build()
}

fn buttons(page: &gtk::Box, about: &About<'_>, window: &gtk::Window) -> gtk::Button {
    let row = gtk::Box::builder().spacing(8).homogeneous(true).margin_top(8).build();
    let (words, address) = about.page;
    let more = button::words(words, Weight::Plain);
    let launcher = gtk::UriLauncher::new(address);
    let over = window.downgrade();
    more.connect_clicked(move |_| {
        // Without a browser the desktop says so itself.
        launcher.launch(over.upgrade().as_ref(), gtk::gio::Cancellable::NONE, |_| ());
    });
    let close = button::words(about.close, Weight::Main);
    let over = window.downgrade();
    close.connect_clicked(move |_| over.upgrade().iter().for_each(gtk::Window::close));
    row.append(&more);
    row.append(&close);
    page.append(&row);
    close
}

/// Escape closes the window.
pub(crate) fn leaves_on_escape(window: &gtk::Window) {
    let keys = gtk::ShortcutController::new();
    let escape = gtk::KeyvalTrigger::new(gtk::gdk::Key::Escape, gtk::gdk::ModifierType::empty());
    let leave = gtk::NamedAction::new("window.close");
    keys.add_shortcut(gtk::Shortcut::new(Some(escape), Some(leave)));
    window.add_controller(keys);
}
