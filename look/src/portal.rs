// SPDX-License-Identifier: MIT OR Apache-2.0
//! A desktop whose portal does not answer.
//!
//! GTK asks the portal for the settings of the desktop before it opens a window, and waits for the
//! answer without an end. If the portal stands still, no window comes and nobody says why. So
//! [`run`] asks it first, for one second at most. If it is silent, the program starts itself once
//! more without portals, and GTK reads the same settings from the desktop directly.
//!
//! Programs that your app starts would go without portals too. [`give_back`] and [`context`] let them
//! have them.

use std::cell::Cell;
use std::env;
use std::ffi::OsString;
use std::ops::ControlFlow;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gio, glib};

/// As long as this the portal may take.
const PATIENCE: Duration = Duration::from_secs(1);
/// So long a new app waits for the end of an old one.
const LAST: Duration = Duration::from_secs(5);
/// The time between two tries.
const PAUSE: Duration = Duration::from_millis(50);
/// Where GTK looks for what it should leave out.
const GDK: &str = "GDK_DEBUG";
/// The word there for the portals.
const OFF: &str = "no-portals";
/// What stood there before. It also says that this program has started itself.
const BEFORE: &str = "BEONUX_GDK_DEBUG";

/// Run the app that `make` gives, with the words of the command line. Its window comes on a desktop
/// with a silent portal too, and where the same app is just ending.
///
/// The one that ends still has the name of the app and answers nobody. So the call of the new one is
/// lost, and GTK ends with a failure. Then `make` is asked for another one. A wrong option is told once.
pub fn run(make: impl Fn() -> gtk::Application) -> glib::ExitCode {
    let app = make();
    let name = app.application_id().unwrap_or_default();
    // macOS has no portal.
    #[cfg(not(target_os = "macos"))]
    pass_by(&name, env::args_os().skip(1).collect());
    #[cfg(target_os = "macos")]
    let _ = name;
    let (begun, mut next) = (Instant::now(), Some(app));
    loop {
        let app = next.take().unwrap_or_else(&make);
        let is_ours = Rc::new(Cell::new(false));
        let own = Rc::clone(&is_ours);
        app.connect_startup(move |_| own.set(true));
        // GTK asks this only where it knows all words of the command line.
        let is_understood = Rc::new(Cell::new(false));
        let own = Rc::clone(&is_understood);
        app.connect_handle_local_options(move |_, _| {
            own.set(true);
            ControlFlow::Continue(())
        });
        let end = app.run();
        let may_be_lost = is_understood.get() && !is_ours.get();
        if !may_be_lost || end == glib::ExitCode::SUCCESS || begun.elapsed() > LAST {
            return end;
        }
        std::thread::sleep(PAUSE);
    }
}

/// Let a program that your app starts use the portals as it would without us.
pub fn give_back(command: &mut Command) {
    let Some(before) = env::var_os(BEFORE) else { return };
    command.env_remove(BEFORE).env_remove(GDK);
    if !before.is_empty() {
        command.env(GDK, before);
    }
}

/// The same for an app that the desktop chooses, such as the browser for an address.
#[must_use]
pub fn context() -> gio::AppLaunchContext {
    let context = gio::AppLaunchContext::new();
    if let Some(before) = env::var_os(BEFORE) {
        context.unsetenv(BEFORE);
        context.unsetenv(GDK);
        if !before.is_empty() {
            context.setenv(GDK, before);
        }
    }
    context
}

/// If the portal is silent, this process becomes the same program without portals.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn pass_by(app: &str, words: Vec<OsString>) {
    if let Some(mut again) = without_portals(app, words) {
        eprintln!("{app}: the portal of the desktop does not answer, going on without it");
        // It only comes back when that did not work. Then GTK waits, as it always did.
        let error = again.exec();
        eprintln!("{app}: {error}");
    }
}

/// The same program without portals, if it needs to be started.
fn without_portals(app: &str, words: Vec<OsString>) -> Option<Command> {
    let before = env::var(GDK).unwrap_or_default();
    if env::var_os(BEFORE).is_some() || before.contains(OFF) {
        return None;
    }
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    if is_open(&bus, app) || !is_silent(&bus) {
        return None;
    }
    env::current_exe().ok().map(|program| {
        let mut again = Command::new(program);
        again.args(words).env(BEFORE, &before);
        again.env(GDK, format!("{before} {OFF}").trim_start());
        again
    })
}

/// Whether this app runs already. It opens the window then, and needs no portal for it.
fn is_open(bus: &gio::DBusConnection, app: &str) -> bool {
    let bus_itself = ("org.freedesktop.DBus", "/org/freedesktop/DBus");
    let answer = ask(
        bus,
        bus_itself,
        ("org.freedesktop.DBus", "NameHasOwner"),
        &(app,).to_variant(),
    );
    answer.is_ok_and(|answer| answer.get() == Some((true,)))
}

/// Whether a question for the settings waits longer than our patience. No portal at all is no
/// silence: the bus says so at once.
fn is_silent(bus: &gio::DBusConnection) -> bool {
    let portal = ("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop");
    let wanted = (["org.gnome.desktop.interface"].as_slice(),).to_variant();
    let answer = ask(bus, portal, ("org.freedesktop.portal.Settings", "ReadAll"), &wanted);
    answer.is_err_and(|error| error.matches(gio::IOErrorEnum::TimedOut))
}

/// Ask a service of the desktop.
fn ask(
    bus: &gio::DBusConnection,
    (name, path): (&str, &str),
    (interface, method): (&str, &str),
    words: &glib::Variant,
) -> Result<glib::Variant, glib::Error> {
    let (flags, patience) = (gio::DBusCallFlags::NONE, PATIENCE.as_millis() as i32);
    bus.call_sync(
        Some(name),
        path,
        interface,
        method,
        Some(words),
        None,
        flags,
        patience,
        gio::Cancellable::NONE,
    )
}
