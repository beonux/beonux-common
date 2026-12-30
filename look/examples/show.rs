// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shows the shared controls, to look at them: `cargo run -p beonux-look --example show`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_look::{button, menu, style};
use gtk::prelude::*;
use gtk::{Orientation, glib};

/// Pictures below the buttons with a plate: white, black and a bright one.
const OWN: &str = "
.sample { padding: 21px; background: var(--bx-card); }
.white { background: #FFFFFF; } .black { background: #000000; } .bright { background: linear-gradient(90deg, #FFFF00, #FF3300, #0066FF); }
";

fn main() -> glib::ExitCode {
    let app = gtk::Application::new(Some("org.beonux.Look"), gtk::gio::ApplicationFlags::NON_UNIQUE);
    app.connect_startup(|_| style::install(OWN));
    app.connect_activate(show);
    app.run()
}

fn show(app: &gtk::Application) {
    let all = gtk::Box::new(Orientation::Vertical, 0);
    all.append(&words());
    all.append(&buttons("page", false));
    for picture in ["white", "black", "bright"] {
        all.append(&buttons(picture, true));
    }
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Shared controls")
        .child(&all)
        .build();
    window.add_css_class("beonux");
    window.present();
}

fn words() -> gtk::Box {
    let row = gtk::Box::builder().spacing(13).css_classes(["sample"]).build();
    let line = |symbol, name, keys, action| menu::Line {
        symbol,
        name,
        keys,
        action,
    };
    row.append(&menu::of(
        "Menu",
        &[
            line("document-open-symbolic", "Open…", "Ctrl O", "window.close"),
            line("printer-symbolic", "Print…", "Ctrl P", "win.nothing"),
        ],
    ));
    for (text, class) in [
        ("Title", "title"),
        ("Heading", "heading"),
        ("Name", "name"),
        ("A quiet line", "quiet"),
    ] {
        row.append(&gtk::Label::builder().label(text).css_classes([class]).build());
    }
    for (text, class) in [("Cancel", "plain"), ("Open", "main")] {
        row.append(&gtk::Button::builder().label(text).css_classes([class]).build());
    }
    row
}

fn buttons(picture: &str, over: bool) -> gtk::Box {
    let row = gtk::Box::builder().spacing(8).css_classes(["sample", picture]).build();
    let off = button::round("go-next-symbolic", "Next page");
    off.set_sensitive(false);
    let on = button::toggle("media-view-subtitles-symbolic", "Subtitles");
    on.set_active(true);
    let all: [gtk::Button; 5] = [
        button::round("media-playback-start-symbolic", "Play"),
        button::round("zoom-in-symbolic", "Larger"),
        button::toggle("audio-volume-muted-symbolic", "Sound off").upcast(),
        on.upcast(),
        off,
    ];
    let popover = gtk::Popover::builder().child(&gtk::Label::new(Some("About"))).build();
    let bee = button::menu("Menu", &popover);
    if over {
        bee.add_css_class("over");
    }
    row.append(&bee);
    for button in &all {
        if over {
            button::lay_over(button);
        }
        row.append(button);
    }
    row
}
