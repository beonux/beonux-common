// SPDX-License-Identifier: MIT OR Apache-2.0
//! An app on a desktop whose portal takes every question and answers none.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cell::Cell;
use std::env;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gio, glib};

const APP: &str = "org.beonux.Look";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const SETTINGS: &str = "<node><interface name='org.freedesktop.portal.Settings'>\
    <method name='ReadAll'><arg type='as' direction='in'/><arg type='a{sa{sv}}' direction='out'/></method>\
    <property name='version' type='u' access='read'/></interface></node>";
type Try = fn(&Desk);
/// With this name in its environment this program is the app: it ends after so many windows.
const WINDOWS: &str = "LOOK_WINDOWS";
const SAYS: &str = "the portal of the desktop does not answer";

fn main() -> glib::ExitCode {
    if let Ok(windows) = env::var(WINDOWS) {
        return app(windows.parse().unwrap());
    }
    let desk = Desk::new();
    let tries: [(&str, Try); 7] = [
        ("a desktop without a bus gets its window", without_a_bus),
        ("a portal that cannot start is no silence", without_a_portal),
        ("a silent portal is passed by with the same words", passes_by),
        ("a second start goes to the app that runs", goes_to_the_first),
        ("a start while the first one ends is not lost", comes_after_the_first),
        ("a wrong option is told once", tells_once),
        ("a start that fails is told", tells),
    ];
    for (name, attempt) in tries {
        attempt(&desk);
        println!("ok    {name}");
    }
    glib::ExitCode::SUCCESS
}

/// Open a window for each start, say so, and end after so many.
fn app(windows: u32) -> glib::ExitCode {
    beonux_look::portal::run(|| made(windows))
}

fn made(windows: u32) -> gtk::Application {
    let app = gtk::Application::new(Some(APP), gio::ApplicationFlags::HANDLES_OPEN);
    let left = Cell::new(windows);
    app.connect_open(move |app, files, _| {
        gtk::ApplicationWindow::new(app).present();
        let names: Vec<_> = files.iter().filter_map(gio::prelude::FileExt::basename).collect();
        let given = ["GDK_DEBUG", "BEONUX_GDK_DEBUG"].map(|name| env::var(name).ok());
        println!("{names:?} {:?} {:?} {}", given[0], given[1], seen_by_a_child());
        left.set(left.get() - 1);
        if left.get() == 0 {
            app.quit();
        }
    });
    app
}

/// The two words as a program sees them that the app starts.
fn seen_by_a_child() -> String {
    let mut child = Command::new("sh");
    child.args(["-c", r#"printf '%s/%s' "${GDK_DEBUG-none}" "${BEONUX_GDK_DEBUG-none}""#]);
    beonux_look::portal::give_back(&mut child);
    let seen = String::from_utf8(child.output().unwrap().stdout).unwrap();
    // An app that the desktop chooses sees the same.
    let all = beonux_look::portal::context().environment();
    let value = |name: &str| {
        let mut all = all.iter().filter_map(|one| one.to_str()?.strip_prefix(name));
        all.next_back().unwrap_or("none").to_owned()
    };
    assert_eq!(seen, format!("{}/{}", value("GDK_DEBUG="), value("BEONUX_GDK_DEBUG=")));
    seen
}

const NOWHERE: (&str, &str) = ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nowhere");

/// A bus of its own, where nobody else has the name of the portal.
struct Desk {
    /// A window that stays: a virtual screen starts anew when its last one closes, and forgets who comes then.
    window: Option<Child>,
    screen: Vec<(&'static str, std::ffi::OsString)>,
    folder: PathBuf,
    bus: gio::DBusConnection,
}

impl Desk {
    fn new() -> Self {
        // The bus hides the screen from this process.
        let screen = ["DISPLAY", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR"];
        let screen = screen
            .into_iter()
            .filter_map(|name| Some((name, env::var_os(name)?)))
            .collect();
        let folder = env::temp_dir().join(format!("beonux-portal-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        // GTK asks a portal only if the bus could start one.
        let service = format!("[D-BUS Service]\nName={PORTAL}\nExec=/bin/false\n");
        std::fs::write(folder.join("portal.service"), service).unwrap();
        let own = gio::TestDBus::new(gio::TestDBusFlags::NONE);
        own.add_service_dir(folder.to_str().unwrap());
        own.up();
        // It ends with this process.
        std::mem::forget(own);
        let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).unwrap();
        let window = None;
        let mut desk = Self {
            window,
            screen,
            folder,
            bus,
        };
        let mut window = desk.start(u32::MAX, &["stays"], &[NOWHERE]);
        let mut line = String::new();
        let words = window.stdout.as_mut().unwrap();
        BufReader::new(words).read_line(&mut line).unwrap();
        desk.window = Some(window);
        desk
    }

    /// Take the name of the portal. Nothing here ever looks at the questions, so they wait.
    fn stand_still(&self) {
        let node = gio::DBusNodeInfo::for_xml(SETTINGS).unwrap();
        let settings = node.lookup_interface("org.freedesktop.portal.Settings").unwrap();
        let object = self.bus.register_object("/org/freedesktop/portal/desktop", &settings);
        let object = object.method_call(|_, _, _, _, _, _, _| ());
        // GTK takes a portal without a version for none.
        object.property(|_, _, _, _, _| 2.to_variant()).build().unwrap();
        gio::bus_own_name_on_connection(&self.bus, PORTAL, gio::BusNameOwnerFlags::REPLACE, |_, _| (), |_, _| ());
    }

    fn start(&self, windows: u32, words: &[&str], more: &[(&str, &str)]) -> Child {
        let mut app = Command::new(env::current_exe().unwrap());
        // The screen that nobody sees may have switched the portals off already.
        app.env_remove("GDK_DEBUG")
            .args(words)
            .env(WINDOWS, windows.to_string())
            .envs(self.screen.clone())
            .envs(more.iter().copied());
        app.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        if let Some(mut window) = self.window.take() {
            let _ = window.kill();
            let _ = window.wait();
        }
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// What the app said when it ended, or that it had to be stopped.
fn end_of(mut app: Child) -> (bool, String, String) {
    let begun = Instant::now();
    let mut is_done = false;
    while !is_done && begun.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(20));
        is_done = app.try_wait().unwrap().is_some_and(|end| end.success());
    }
    let _ = app.kill();
    let (mut said, mut faults) = (String::new(), String::new());
    app.stdout.take().unwrap().read_to_string(&mut said).unwrap();
    app.stderr.take().unwrap().read_to_string(&mut faults).unwrap();
    let _ = app.wait();
    (is_done, said, faults)
}

fn without_a_bus(desk: &Desk) {
    let (is_done, said, faults) = end_of(desk.start(1, &["a"], &[NOWHERE]));
    assert!(
        is_done && said == "[\"a\"] None None none/none\n" && !faults.contains(SAYS),
        "{said}{faults}"
    );
}

fn without_a_portal(desk: &Desk) {
    let (is_done, said, faults) = end_of(desk.start(1, &["a"], &[]));
    assert!(
        is_done && said == "[\"a\"] None None none/none\n" && !faults.contains(SAYS),
        "{said}{faults}"
    );
}

fn passes_by(desk: &Desk) {
    desk.stand_still();
    let (is_done, said, faults) = end_of(desk.start(1, &["a b", "c"], &[]));
    assert!(is_done && faults.contains(SAYS), "{said}{faults}");
    assert_eq!(said, "[\"a b\", \"c\"] Some(\"no-portals\") Some(\"\") none/none\n");
    let (is_done, said, faults) = end_of(desk.start(1, &["a"], &[("GDK_DEBUG", "no-portals")]));
    assert!(
        is_done && said == "[\"a\"] Some(\"no-portals\") None no-portals/none\n" && !faults.contains(SAYS),
        "{said}{faults}"
    );
    let (is_done, said, faults) = end_of(desk.start(1, &["a"], &[("GDK_DEBUG", "no-vsync")]));
    assert!(is_done, "{said}{faults}");
    assert_eq!(
        said,
        "[\"a\"] Some(\"no-vsync no-portals\") Some(\"no-vsync\") no-vsync/none\n"
    );
}

fn goes_to_the_first(desk: &Desk) {
    let mut first = desk.start(2, &["a"], &[]);
    let mut words = BufReader::new(first.stdout.take().unwrap());
    let mut line = String::new();
    words.read_line(&mut line).unwrap();
    let (is_done, said, faults) = end_of(desk.start(1, &["b"], &[]));
    assert!(is_done && said.is_empty() && !faults.contains(SAYS), "{said}{faults}");
    words.read_line(&mut line).unwrap();
    assert!(line.starts_with("[\"a\"]") && line.contains("\n[\"b\"]"), "{line}");
    assert!(first.wait().unwrap().success());
}

/// The first one has the name of the app, stands still and then is gone.
fn comes_after_the_first(desk: &Desk) {
    let mut first = desk.start(2, &["a"], &[]);
    let mut line = String::new();
    let words = first.stdout.as_mut().unwrap();
    BufReader::new(words).read_line(&mut line).unwrap();
    let number = first.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-STOP", &number])
            .status()
            .unwrap()
            .success()
    );
    // The portal is silent too, and the second one learns that only when the first one is gone.
    let second = desk.start(1, &["b"], &[]);
    std::thread::sleep(Duration::from_millis(500));
    first.kill().unwrap();
    first.wait().unwrap();
    let (is_done, said, faults) = end_of(second);
    assert!(
        is_done && said.starts_with("[\"b\"]") && faults.contains(SAYS),
        "{said}{faults}"
    );
}

fn tells_once(desk: &Desk) {
    let begun = Instant::now();
    let mut app = desk.start(1, &["--nonsense"], &[("GDK_DEBUG", "no-portals")]);
    let mut faults = String::new();
    app.stderr.take().unwrap().read_to_string(&mut faults).unwrap();
    assert!(!app.wait().unwrap().success());
    assert_eq!(faults.matches("--nonsense").count(), 1, "{faults}");
    assert!(begun.elapsed() < Duration::from_secs(4));
}

fn tells(desk: &Desk) {
    // Linux takes no longer word than this, and one of ours comes to it.
    let long = "x".repeat(131_072 - "GDK_DEBUG=".len() - 1);
    let mut app = desk.start(1, &["a"], &[("GDK_DEBUG", &long)]);
    let faults = BufReader::new(app.stderr.take().unwrap()).lines();
    let told: Vec<_> = faults
        .map_while(Result::ok)
        .filter(|line| line.starts_with(APP))
        .take(2)
        .collect();
    let _ = app.kill();
    let _ = app.wait();
    assert!(told[0].contains(SAYS) && told[1].contains("too long"), "{told:?}");
}
