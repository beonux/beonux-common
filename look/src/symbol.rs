// SPDX-License-Identifier: MIT OR Apache-2.0
//! Symbols that other desktops know too.
//!
//! The icons of Beonux hold some that those of GNOME do not. There GTK shows a broken picture in
//! their place. So each of them has a second name that the icons of GNOME hold, with nearly the
//! same meaning.

/// Names that only some desktops know, and the one that stands in for each.
const SECOND: [(&str, &str); 10] = [
    ("audio-equalizer-symbolic", "multimedia-volume-control-symbolic"),
    ("emblem-music-symbolic", "audio-x-generic-symbolic"),
    ("emblem-ok-symbolic", "object-select-symbolic"),
    ("emblem-synchronizing-symbolic", "view-refresh-symbolic"),
    ("emblem-web-symbolic", "mark-location-symbolic"),
    ("gnome-break-timer-symbolic", "preferences-system-time-symbolic"),
    ("pip-in-symbolic", "window-restore-symbolic"),
    ("pip-out-symbolic", "window-maximize-symbolic"),
    ("screenruler-symbolic", "applications-engineering-symbolic"),
    ("search-symbolic", "system-search-symbolic"),
];

/// This name, or its second one on a desktop whose icons lack the first.
///
/// The buttons and the menu of this crate ask for it themselves. Use it where your app makes a
/// `gtk::Image`.
#[must_use]
pub fn known(name: &str) -> &str {
    let second = SECOND.iter().find(|(first, _)| *first == name);
    second
        .filter(|(first, _)| !has(first))
        .map_or(name, |(_, second)| second)
}

fn has(name: &str) -> bool {
    gtk::gdk::Display::default().is_some_and(|display| gtk::IconTheme::for_display(&display).has_icon(name))
}
