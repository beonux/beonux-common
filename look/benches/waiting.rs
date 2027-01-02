// SPDX-License-Identifier: MIT OR Apache-2.0
//! How long a person waits for a page full of controls. It needs a screen, such as that of xvfb-run.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use beonux_look::button::{self, Weight};
use beonux_look::choice::Choice;
use beonux_look::{field, guide, row, style};
use gtk::prelude::*;

/// More lines than any page of our apps has.
const LINES: usize = 50;
/// As many names as the longest list in System Settings, the time zones.
const NAMES: usize = 600;
/// The manual of this repository, which is about as long as those of our apps.
const MANUAL: &str = include_str!("../../docs/USER-MANUAL.md");

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    tell("write the style sheet of both themes", 1, 50, || {
        let start = Instant::now();
        black_box((style::sheet(true, ""), style::sheet(false, "")));
        start.elapsed()
    });
    tell("install the style sheet", 250, 1, || {
        let start = Instant::now();
        style::install("");
        start.elapsed()
    });
    tell("open a page with 50 lines of controls", 200, 9, || {
        let (window, took) = opened(&page());
        window.close();
        took
    });
    let over = gtk::Window::new();
    tell("open the guide of an app", 200, 9, || {
        let start = Instant::now();
        let window = guide::open(&over, "Guide", MANUAL);
        let page = window.child().expect("it has a page");
        while page.height() == 0 {
            gtk::glib::MainContext::default().iteration(true);
        }
        let took = start.elapsed();
        window.close();
        took
    });
    let names: Vec<String> = (0..NAMES).map(|at| format!("Name {at}")).collect();
    tell("make a choice out of 600 names", 100, 9, || {
        let start = Instant::now();
        black_box(Choice::new("Zone", &names, NAMES - 1, |_| ()));
        start.elapsed()
    });
}

/// A page with one line for each kind of control, again and again.
fn page() -> gtk::Box {
    let sheet = row::sheet();
    let few: Vec<String> = ["One", "Two", "Three"].map(str::to_owned).into();
    for at in 0..LINES {
        let name = format!("Line {at}");
        let control: gtk::Widget = match at % 4 {
            0 => button::words("Change", Weight::Plain).upcast(),
            1 => field::field("Words", &name).upcast(),
            2 => gtk::Switch::new().upcast(),
            _ => Choice::new(&name, &few, 0, |_| ()).button.upcast(),
        };
        sheet.append(&row::line(&name, &control));
    }
    sheet
}

/// The window, and how long it took until its page had a place.
fn opened(page: &gtk::Box) -> (gtk::Window, Duration) {
    let window = gtk::Window::builder().child(page).build();
    let start = Instant::now();
    window.present();
    while page.height() == 0 {
        gtk::glib::MainContext::default().iteration(true);
    }
    (window, start.elapsed())
}

/// Do it again and again, and say how long the middle one took. The limits, in
/// milliseconds, leave room for the slow and shared computers of the CI.
fn tell(name: &str, limit: u64, again: usize, mut attempt: impl FnMut() -> Duration) {
    let mut times: Vec<Duration> = (0..again).map(|_| attempt()).collect();
    times.sort_unstable();
    let (middle, limit) = (times[again / 2], Duration::from_millis(limit));
    println!("{name:<44} {middle:>10.1?}   limit {limit:?}");
    assert!(middle < limit, "{name} is too slow");
}
