// SPDX-License-Identifier: MIT OR Apache-2.0
//! The controls in a real GTK, on a screen that may be a virtual one.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

use beonux_look::button::Weight;
use beonux_look::choice::Choice;
use beonux_look::colours::{DUSK, PORCELAIN};
use beonux_look::{button, field, menu, row, style, symbol, way};
use gtk::prelude::*;

/// The text of the dark theme.
const LIGHT_INK: &str = "rgb(241,240,248)";
/// A drawing for a symbol.
const TICK: &str = "<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'><path d='M3 8l3 3 7-7'/></svg>";
/// The word that makes this program try a desktop without settings.
const BARE: &str = "bare";

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    if std::env::args().any(|word| word == BARE) {
        style::install("");
        assert_eq!(ink(), LIGHT_INK);
        return;
    }
    let tries: [(&str, fn()); 16] = [
        ("GTK understands every rule in both themes", every_rule),
        ("each round button has room for a finger", room_for_a_finger),
        ("a button has its name and a new one after a change", names),
        ("a symbol that a desktop lacks has a second one", symbols),
        ("every control has room for a finger, on and off", every_control),
        ("a choice shows what a person chose and tells it once", chooses),
        ("a wide choice has its name left and its arrow right", fills),
        ("a long list scrolls to the chosen one", scrolls),
        (
            "a field that nobody understood is marked until the next letter",
            refuses,
        ),
        ("a line has its name left and its control right", one_line),
        ("a way at the side and one below say the same", ways),
        ("the Beonux symbol opens the menu and stays bare", bee),
        ("a line of the menu does its work and closes the menu", lines),
        ("marked text is read on the accent", marks),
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

/// First without the symbol, then with a folder that holds it.
fn symbols() {
    let theme = gtk::IconTheme::for_display(&gtk::gdk::Display::default().unwrap());
    let tick = || button::round("emblem-ok-symbolic", "Done").icon_name().unwrap();
    gtk::Settings::default()
        .unwrap()
        .set_gtk_icon_theme_name(Some("hicolor"));
    assert_eq!(tick(), "object-select-symbolic");
    assert_eq!(symbol::known("list-add-symbolic"), "list-add-symbolic");
    let folder = std::env::temp_dir().join(format!("beonux-symbols-{}", std::process::id()));
    let place = folder.join("hicolor/scalable/actions");
    std::fs::create_dir_all(&place).unwrap();
    std::fs::write(place.join("emblem-ok-symbolic.svg"), TICK).unwrap();
    theme.add_search_path(&folder);
    assert_eq!(tick(), "emblem-ok-symbolic");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A window of ours that is on the screen.
fn window(child: &impl IsA<gtk::Widget>) -> gtk::Window {
    let window = gtk::Window::builder().css_classes(["beonux"]).child(child).build();
    window.present();
    let work = gtk::glib::MainContext::default();
    while child.width() == 0 {
        work.iteration(false);
    }
    window
}

fn of_words(weight: Weight) -> gtk::Button {
    button::words("Ok", weight)
}

fn every_control() {
    style::install("");
    let [bare, solid, large] = ["list-add-symbolic"; 3].map(|symbol| button::round(symbol, "Add"));
    button::ground(&solid, false);
    button::ground(&large, true);
    button::enlarge(&large);
    let symbol = || gtk::Image::from_icon_name("alarm-symbolic");
    let names = ["Bell".to_owned(), "Wood".to_owned()];
    let all: [gtk::Widget; 12] = [
        of_words(Weight::Plain).upcast(),
        of_words(Weight::Main).upcast(),
        of_words(Weight::Danger).upcast(),
        bare.upcast(),
        solid.upcast(),
        large.upcast(),
        field::field("Get up", "Name").upcast(),
        field::search("A city").upcast(),
        Choice::new("Sound", &names, 0, drop).button.upcast(),
        gtk::Switch::builder().valign(gtk::Align::Center).build().upcast(),
        way::side(&symbol(), "Alarms").button.upcast(),
        way::tab(&symbol(), "Alarms").button.upcast(),
    ];
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 13);
    all.iter().for_each(|control| row.append(control));
    let window = window(&row);
    for (at, control) in all.iter().enumerate() {
        // The part of it that takes a press, with its margins, which reach over its neighbours.
        let size = |control: &gtk::Widget| {
            let bounds = control.compute_bounds(control).unwrap();
            [bounds.width(), bounds.height()].map(|side| side.round() as i32)
        };
        let usual = size(
            &control
                .first_child()
                .filter(|_| control.is::<gtk::MenuButton>())
                .unwrap_or(control.clone()),
        );
        assert!(usual.iter().all(|side| *side >= 44), "{at}: {usual:?}");
        let least = least(control);
        control.set_sensitive(false);
        assert_eq!(self::least(control), least, "{at}: nothing moves when it is off");
        control.set_sensitive(true);
    }
    assert_eq!(least(&all[5]), [89, 89]);
    window.destroy();
}

/// A line of the list of a choice, which is inside a part that scrolls.
fn line_of(choice: &Choice, at: usize) -> gtk::ToggleButton {
    let scrolls = choice
        .button
        .popover()
        .unwrap()
        .child()
        .and_downcast::<gtk::ScrolledWindow>();
    let list = scrolls.unwrap().child().unwrap().first_child().unwrap();
    let mut lines = std::iter::successors(list.first_child(), WidgetExt::next_sibling);
    lines.nth(at).and_downcast().unwrap()
}

fn fills() {
    let names = [1, 2, 3].map(|size| "A name that is long ".repeat(size));
    let choice = Choice::new("Kind", &names, 2, drop);
    let before = least(&choice.button)[0];
    choice.widen();
    let place = gtk::Box::builder().width_request(233).build();
    place.append(&choice.button);
    let window = window(&place);
    assert!(least(&choice.button)[0] < 144 && before > 233, "it can be small");
    let bounds = |part: &gtk::Widget| part.compute_bounds(&choice.button).unwrap();
    let parts = choice.button.child().unwrap();
    let [word, arrow] = [parts.first_child(), parts.last_child()].map(|part| bounds(&part.unwrap()));
    assert!(word.x() < 34.0, "the name is at the left: {word:?}");
    let room = choice.button.width() as f32 - arrow.x();
    assert!(room < 34.0, "the arrow is at the right: {arrow:?}, {room}");
    window.destroy();
}

fn scrolls() {
    let names: Vec<_> = (1..=21).map(|number| format!("Number {number}")).collect();
    let choice = Choice::new("Kind", &names, 18, drop);
    let window = window(&choice.button);
    choice.button.popup();
    let popover = choice.button.popover().unwrap();
    let list = popover.child().and_downcast::<gtk::ScrolledWindow>().unwrap();
    let work = gtk::glib::MainContext::default();
    let end = Instant::now() + Duration::from_secs(8);
    while list.vadjustment().value() < 34.0 * 11.0 {
        assert!(Instant::now() < end, "the list does not go to the chosen line");
        work.iteration(false);
    }
    assert!(list.height() <= 34 * 11, "{} is too high", list.height());
    assert!(line_of(&choice, 18).is_focus(), "the keyboard begins there");
    window.destroy();
}

fn chooses() {
    let told = Rc::new(RefCell::new(Vec::new()));
    let hears = Rc::clone(&told);
    let names = ["Bell", "Chimes", "Wood"].map(str::to_owned);
    let choice = Choice::new("Sound", &names, 1, move |at| hears.borrow_mut().push(at));
    let window = window(&choice.button);
    let shown = || {
        let word = choice
            .button
            .child()
            .unwrap()
            .first_child()
            .and_downcast::<gtk::Label>();
        word.unwrap().label().to_string()
    };
    assert_eq!((choice.chosen(), shown()), (1, "Chimes".into()));
    choice.choose(0);
    assert_eq!((choice.chosen(), shown()), (0, "Bell".into()));
    assert!(told.borrow().is_empty(), "the app itself hears nothing");
    choice.button.popup();
    let last = line_of(&choice, 2);
    assert_eq!(least(&last)[1], 44, "a finger hits each line");
    for _ in 0..2 {
        last.emit_clicked();
        assert_eq!((choice.chosen(), shown()), (2, "Wood".into()), "one is always chosen");
        assert!(!choice.button.is_active(), "the list closes");
    }
    assert_eq!(told.take(), [2, 2]);
    window.destroy();
}

fn refuses() {
    let time = field::field("7:30", "Time");
    let window = window(&time);
    time.set_text("soon");
    field::refuse(&time);
    assert!(time.has_css_class("wrong"));
    time.set_text("8");
    assert!(!time.has_css_class("wrong"));
    window.destroy();
}

fn one_line() {
    let sheet = row::sheet();
    sheet.append(&row::line("Name", &field::field("None", "Name")));
    sheet.append(&row::line("Sound", &of_words(Weight::Plain)));
    let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
    all.append(&row::part("Alarm"));
    all.append(&sheet);
    let window = window(&all);
    let part = all.first_child().unwrap();
    assert_eq!(part.accessible_role(), gtk::AccessibleRole::Heading);
    for line in [sheet.first_child().unwrap(), sheet.last_child().unwrap()] {
        let (word, control) = (line.first_child().unwrap(), line.last_child().unwrap());
        let place = |part: &gtk::Widget| part.compute_bounds(&line).unwrap();
        assert!(place(&word).x() < 1.0);
        // The ground ends at the edge of the line, and the room for the finger goes beyond it.
        let end = place(&control).x() + place(&control).width();
        assert!(
            (end - line.width() as f32 - 5.0).abs() < 1.0,
            "{end} of {}",
            line.width()
        );
        assert!(line.height() >= 44);
    }
    window.destroy();
}

fn ways() {
    let symbol = || gtk::Image::from_icon_name("alarm-symbolic");
    let both = [way::side(&symbol(), "Alarms"), way::tab(&symbol(), "Alarms")];
    for way in both {
        let word = way.parts.last_child().and_downcast::<gtk::Label>().unwrap();
        assert_eq!(word.label(), "Alarms");
        assert!(way.parts.first_child().unwrap().is::<gtk::Image>());
        let window = window(&way.button);
        let usual = least(&way.button);
        way.button.set_active(true);
        assert_eq!(least(&way.button), usual, "nothing moves");
        window.destroy();
    }
}

/// The first drawing in a part of the window.
fn drawing(part: &gtk::Widget) -> Option<gtk::DrawingArea> {
    let mut parts = std::iter::successors(part.first_child(), WidgetExt::next_sibling);
    part.clone()
        .downcast()
        .ok()
        .or_else(|| parts.find_map(|part| drawing(&part)))
}

/// What a part of the window looks like: blue, green, red and how dense, for each point.
fn seen(part: &impl IsA<gtk::Widget>) -> (gtk::gdk::Texture, Vec<u8>) {
    let work = gtk::glib::MainContext::default();
    let end = Instant::now() + Duration::from_secs(5);
    let node = loop {
        work.iteration(false);
        let sheet = gtk::Snapshot::new();
        gtk::WidgetPaintable::new(Some(part)).snapshot(&sheet, part.width().into(), part.height().into());
        if let Some(node) = sheet.to_node().filter(|_| !work.pending()) {
            break node;
        }
        assert!(Instant::now() < end, "something is drawn");
    };
    let sheet = part.native().unwrap().renderer().unwrap().render_texture(node, None);
    let row = sheet.width() as usize * 4;
    let mut signs = vec![0; row * sheet.height() as usize];
    sheet.download(&mut signs, row);
    (sheet, signs)
}

/// How much of a picture has exactly this colour.
fn share(signs: &[u8], colour: &str) -> f64 {
    let wanted = [5, 3, 1].map(|at| u8::from_str_radix(&colour[at..at + 2], 16).unwrap());
    let (points, _) = signs.as_chunks::<4>();
    points.iter().filter(|point| point[..3] == wanted).count() as f64 / points.len() as f64
}

/// Text that a person marked to copy it has the colours of the theme, and not GTK's grey.
fn marks() {
    let settings = gtk::gio::Settings::new("org.gnome.desktop.interface");
    for (scheme, theme) in [("prefer-light", PORCELAIN), ("prefer-dark", DUSK)] {
        settings.set_string("color-scheme", scheme).unwrap();
        let label = gtk::Label::builder().label("Beonux").selectable(true).build();
        label.add_css_class("title");
        let window = window(&label);
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            label.select_region(0, -1);
            let (_, signs) = seen(&label);
            let shares = [theme.accent, theme.ink].map(|colour| share(&signs, colour));
            if shares[0] > 0.5 && shares[1] > 0.05 {
                break;
            }
            assert!(Instant::now() < end, "{scheme}: {shares:?}");
        }
        window.destroy();
    }
}

/// The b itself is on the screen, whatever icons the desktop has: its stem and its bowl, and nothing inside.
fn drawn(button: &gtk::Widget) {
    let logo = drawing(button).expect("a drawing, not an icon");
    let (sheet, signs) = seen(&logo);
    assert_eq!((sheet.width(), sheet.height()), (21, 21));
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
