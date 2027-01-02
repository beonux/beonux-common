// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the windows of the Beonux apps share, for GTK 4.16 or later.
//!
//! [`style::install`] gives every window with the class `beonux` our colours and type, and
//! follows the desktop between light and dark. The other modules make the controls, each one
//! in one way for all apps: [`button`], [`field`], [`choice`], [`row`], [`way`] and [`menu`].
//! [`about`] and [`guide`] are the windows behind two of its last lines, and [`manual`] reads the text of a guide.
//! [`symbol`] finds a symbol that the desktop has.
//! `docs/CONTROLS.md` says which one is for what.
//!
//! ```rust,no_run
//! use beonux_look::{button, menu, portal, style};
//! use gtk::prelude::*;
//!
//! let make = || {
//!     let app = gtk::Application::new(Some("org.example.Notes"), Default::default());
//!     app.connect_startup(|_| style::install("")); // here goes the style sheet of your app
//!     app.connect_activate(|app| {
//!         let lines = [menu::Line { symbol: "document-open-symbolic", name: "Open", keys: "Ctrl O", action: "win.open" }];
//!         let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
//!         bar.append(&menu::of("Menu", &lines));
//!         bar.append(&button::round("list-add-symbolic", "New note"));
//!         let window = gtk::ApplicationWindow::builder().application(app).title("Notes").child(&bar).build();
//!         window.add_css_class("beonux");
//!         window.present();
//!     });
//!     app
//! };
//! portal::run(make); // as app.run(), and a portal that does not answer keeps no window back
//! ```
//!
//! The licence of this crate does not cover the Beonux symbol, the "b" that [`button::logo`] draws
//! from `src/logo.path`. It is a mark: copyright Sebastien Rousseau, all rights reserved. An app
//! that is not a part of Beonux shows a symbol of its own on its menu button.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod about;
pub mod button;
pub mod choice;
pub mod colours;
pub mod field;
pub mod guide;
pub mod manual;
pub mod menu;
pub mod portal;
pub mod row;
pub mod style;
pub mod symbol;
pub mod way;
