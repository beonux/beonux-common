// SPDX-License-Identifier: MIT OR Apache-2.0
//! Draws each control in light and dark into a folder, for `docs/CONTROLS.md` and the website:
//! `GSK_RENDERER=cairo cargo run -p beonux-look --example pictures -- FOLDER`. Only that renderer
//! draws letters twice as large without a fault. `ICONS` names the theme of the symbols.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use beonux_look::button::{self, Weight};
use beonux_look::choice::Choice;
use beonux_look::colours::{DUSK, PORCELAIN};
use beonux_look::{about, field, guide, row, style, way};
use gtk::prelude::*;
use gtk::{Orientation, glib};

/// The name of a picture and what draws its control.
type Control = (&'static str, fn() -> gtk::Widget);

/// Room around the controls, and the width of a card and of a list.
const OWN: &str = "
.stage { padding: 34px; background: var(--bx-page); }
.wide { min-width: 377px; }
.digits { font-family: 'Beonux Display', 'Beonux Sans'; font-size: 47px; font-weight: 300; }
";

fn beside(space: i32, parts: &[gtk::Widget]) -> gtk::Widget {
    let all = gtk::Box::new(Orientation::Horizontal, space);
    parts.iter().for_each(|part| all.append(part));
    all.upcast()
}

fn words() -> gtk::Widget {
    let make = |text, weight| button::words(text, weight).upcast();
    let off = button::words("Not now", Weight::Plain);
    off.set_sensitive(false);
    let all = [
        make("Remove", Weight::Danger),
        off.upcast(),
        make("Cancel", Weight::Plain),
        make("Save", Weight::Main),
    ];
    beside(21, &all)
}

fn round(symbol: &str, name: &str, ground: Option<bool>) -> gtk::Button {
    let round = button::round(symbol, name);
    ground.iter().for_each(|is_main| button::ground(&round, *is_main));
    round
}

fn symbols() -> gtk::Widget {
    let off = round("media-playback-start-symbolic", "Play", Some(false));
    off.set_sensitive(false);
    let all = [
        round("list-add-symbolic", "Add", None).upcast(),
        round("media-playback-pause-symbolic", "Pause", Some(false)).upcast(),
        off.upcast(),
        round("media-playback-start-symbolic", "Play", Some(true)).upcast(),
    ];
    beside(21, &all)
}

fn large() -> gtk::Widget {
    let both = [
        ("window-close-symbolic", "Cancel", false),
        ("emblem-ok-symbolic", "Done", true),
    ];
    let both = both.map(|(symbol, name, is_main)| {
        let large = round(symbol, name, Some(is_main));
        button::enlarge(&large);
        large.upcast()
    });
    beside(89, &both)
}

fn fields() -> gtk::Widget {
    let time = field::field("7:30", "Time");
    time.set_text("soon");
    field::refuse(&time);
    beside(
        21,
        &[
            field::search("Find a city").upcast(),
            field::field("Name", "Name").upcast(),
            time.upcast(),
        ],
    )
}

fn names() -> [String; 4] {
    ["Bell", "Chimes", "Wood", "Pulse"].map(str::to_owned)
}

fn sheet() -> gtk::Widget {
    let sheet = row::sheet();
    sheet.add_css_class("wide");
    let name = field::field("None", "Name");
    name.set_text("Get up");
    sheet.append(&row::line("Name", &name));
    sheet.append(&row::line("Sound", &Choice::new("Sound", &names(), 1, drop).button));
    sheet.append(&row::line(
        "Ring while the screen is off",
        &gtk::Switch::builder().active(true).build(),
    ));
    sheet.append(&row::line("Louder each time", &gtk::Switch::new()));
    sheet.append(&row::line("This alarm", &button::words("Remove", Weight::Danger)));
    sheet.upcast()
}

fn list() -> gtk::Widget {
    let all = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .css_classes(["wide"])
        .build();
    all.append(&row::part("Recent"));
    for (time, name) in [("05:00", "Tea, 5 min"), ("15:00", "Bread, 15 min")] {
        let words = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .hexpand(true)
            .build();
        words.append(
            &gtk::Label::builder()
                .label(time)
                .xalign(0.0)
                .css_classes(["digits"])
                .build(),
        );
        words.append(
            &gtk::Label::builder()
                .label(name)
                .xalign(0.0)
                .css_classes(["quiet"])
                .build(),
        );
        let start = round("media-playback-start-symbolic", name, Some(false));
        let row = beside(13, &[words.upcast(), start.upcast()]);
        row.add_css_class("row");
        all.append(&row);
    }
    all.upcast()
}

const WAYS: [(&str, &str); 3] = [
    ("alarm-clock-symbolic", "Alarms"),
    ("gnome-break-timer-symbolic", "Timers"),
    ("emblem-web-symbolic", "World"),
];

fn ways(is_tab: bool) -> gtk::Widget {
    let side = if is_tab {
        Orientation::Horizontal
    } else {
        Orientation::Vertical
    };
    let class = if is_tab { "tabs" } else { "side" };
    let all = gtk::Box::builder()
        .orientation(side)
        .homogeneous(is_tab)
        .css_classes([class])
        .build();
    all.set_size_request(if is_tab { 377 } else { 182 }, -1);
    for (at, (symbol, name)) in WAYS.into_iter().enumerate() {
        let make = if is_tab { way::tab } else { way::side };
        let way = make(&gtk::Image::from_icon_name(symbol), name);
        way.button.set_active(at == 0);
        all.append(&way.button);
    }
    all.upcast()
}

fn wait(least: Duration, is_done: impl Fn() -> bool) {
    let (start, work) = (Instant::now(), glib::MainContext::default());
    while start.elapsed() < least || !is_done() {
        assert!(start.elapsed() < Duration::from_secs(10), "it never comes");
        while work.pending() {
            work.iteration(false);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn draw(widget: &impl IsA<gtk::Widget>, native: &impl IsA<gtk::Native>, file: &Path) {
    let picture = gtk::WidgetPaintable::new(Some(widget));
    let sheet = gtk::Snapshot::new();
    sheet.scale(2.0, 2.0);
    picture.snapshot(&sheet, widget.width().into(), widget.height().into());
    let node = sheet.to_node().expect("something is drawn");
    let renderer = native.renderer().expect("it is on the screen");
    renderer
        .render_texture(node, None)
        .save_to_png(file)
        .expect("the folder is there");
}

fn window_on_the_app(file: &Path) {
    let words = about::About {
        title: "About Calendar",
        name: "Calendar",
        version: "Version 0.0.1",
        sentence: "See your days and write down what is on them",
        licence: "© 2026 Sebastien Rousseau and Beonux contributors\nFree software, GPL-3.0-or-later",
        page: ("Website", "https://beonux.com"),
        close: "Close",
    };
    shown(&about::open(&gtk::Window::new(), &words), file);
}

/// The manual that the variable GUIDE names, or the one of this repository.
fn guide_of_an_app(file: &Path) {
    let manual = std::env::var_os("GUIDE").unwrap_or_else(|| "docs/USER-MANUAL.md".into());
    let text = std::fs::read_to_string(manual).expect("a manual");
    shown(&guide::open(&gtk::Window::new(), "Clock User Guide", &text), file);
}

fn shown(window: &gtk::Window, file: &Path) {
    let page = window.child().expect("it has a page");
    wait(Duration::from_millis(300), || page.width() > 0);
    draw(window, window, file);
    window.destroy();
}

fn main() {
    let folder = PathBuf::from(std::env::args().nth(1).expect("a folder"));
    gtk::init().expect("a screen");
    let settings = gtk::Settings::default().expect("a screen");
    settings.set_gtk_icon_theme_name(std::env::var("ICONS").ok().as_deref());
    let controls: [Control; 8] = [
        ("buttons", words),
        ("round-buttons", symbols),
        ("large-buttons", large),
        ("fields", fields),
        ("settings", sheet),
        ("list", list),
        ("sidebar", || ways(false)),
        ("tabs", || ways(true)),
    ];
    for (end, colours, is_dark) in [("light", PORCELAIN, false), ("dark", DUSK, true)] {
        let provider = gtk::CssProvider::new();
        provider.load_from_string(&style::sheet(is_dark, OWN));
        let display = gtk::gdk::Display::default().expect("a screen");
        gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        for (name, control) in controls {
            let stage = gtk::Box::builder().css_classes(["stage"]).build();
            stage.append(&control());
            // Its own size leaves the padding of the stage out, and the size of this box does not.
            let all = gtk::Box::new(Orientation::Vertical, 0);
            all.append(&stage);
            let window = gtk::Window::builder()
                .css_classes(["beonux"])
                .decorated(false)
                .child(&all)
                .resizable(false)
                .build();
            window.present();
            gtk::prelude::GtkWindowExt::set_focus(&window, None::<&gtk::Widget>);
            wait(Duration::from_millis(300), || stage.width() > 0);
            draw(&all, &window, &folder.join(format!("{name}-{end}.png")));
            window.destroy();
        }
        window_on_the_app(&folder.join(format!("about-{end}.png")));
        guide_of_an_app(&folder.join(format!("guide-{end}.png")));
        println!("{end}: {}", colours.page);
        gtk::style_context_remove_provider_for_display(&display, &provider);
    }
}
