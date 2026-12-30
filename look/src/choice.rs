// SPDX-License-Identifier: MIT OR Apache-2.0
//! One of a few. The button shows the chosen one, and a press on it opens the list.

use std::rc::Rc;

use gtk::accessible::{Property, State};
use gtk::glib;
use gtk::prelude::*;

/// A longer list scrolls: nine lines, and half of the next one shows that there is more.
const HIGHEST: i32 = 34 * 11;

/// What hears that a person chose another one.
type Heard = Rc<dyn Fn(usize)>;

/// The button with its list.
#[derive(Clone, Debug)]
pub struct Choice {
    /// Opens the list.
    pub button: gtk::MenuButton,
    word: gtk::Label,
    lines: Rc<[gtk::ToggleButton]>,
}

impl Choice {
    /// `name` is what a screen reader says before the chosen one. `heard` gets the place of what a
    /// person chose, and nothing when the app chooses.
    ///
    /// # Panics
    ///
    /// When `names` has nothing at the place `chosen`.
    #[must_use]
    pub fn new(name: &str, names: &[String], chosen: usize, heard: impl Fn(usize) + 'static) -> Self {
        let word = gtk::Label::new(None);
        let parts = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        parts.append(&word);
        parts.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
        let list = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let window = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(HIGHEST)
            .build();
        let popover = gtk::Popover::builder()
            .child(&window)
            .has_arrow(false)
            .css_classes(["lines"])
            .build();
        let button = gtk::MenuButton::builder()
            .child(&parts)
            .popover(&popover)
            .valign(gtk::Align::Center)
            .css_classes(["choice"])
            .build();
        button.update_property(&[Property::Label(name)]);
        let lines: Rc<[_]> = names.iter().map(|name| line(name)).collect();
        for line in lines.iter() {
            list.append(line);
        }
        let choice = Self { button, word, lines };
        choice.choose(chosen);
        // The keyboard begins at the chosen one, and a long list scrolls to it. The lines get their
        // places after the list has come, and nothing can scroll to a line without a place.
        let lines = Rc::downgrade(&choice.lines);
        popover.connect_map(move |popover| {
            let lines = lines.clone();
            popover.add_tick_callback(move |_, _| {
                let lines = lines.upgrade();
                let mut all = lines.iter().flat_map(|lines| lines.iter());
                let line = all.find(|line| line.is_active());
                let placed = line.filter(|line| line.height() > 0);
                glib::ControlFlow::from(placed.map(gtk::ToggleButton::grab_focus).is_none())
            });
        });
        choice.listen(Rc::new(heard));
        choice
    }

    fn listen(&self, heard: Heard) {
        for (at, line) in self.lines.iter().enumerate() {
            let (heard, lines) = (Rc::clone(&heard), Rc::downgrade(&self.lines));
            let (button, word) = (self.button.downgrade(), self.word.clone());
            line.connect_clicked(move |_| {
                lines.upgrade().iter().for_each(|lines| mark(lines, &word, at));
                button.upgrade().iter().for_each(gtk::MenuButton::popdown);
                heard(at);
            });
        }
    }

    /// Take all the room there is: the name of the chosen one is at the left and ends with three
    /// points when it does not fit, and the arrow is at the right edge.
    pub fn widen(&self) {
        self.word.set_hexpand(true);
        self.word.set_xalign(0.0);
        self.word.set_ellipsize(gtk::pango::EllipsizeMode::End);
        self.button.set_hexpand(true);
    }

    /// Show this one as chosen, without telling anybody.
    ///
    /// # Panics
    ///
    /// When there is nothing at this place.
    pub fn choose(&self, at: usize) {
        mark(&self.lines, &self.word, at);
    }

    /// The place of the chosen one.
    #[must_use]
    pub fn chosen(&self) -> usize {
        self.lines
            .iter()
            .position(gtk::ToggleButton::is_active)
            .unwrap_or_default()
    }
}

fn line(name: &str) -> gtk::ToggleButton {
    let word = gtk::Label::builder().label(name).xalign(0.0).build();
    let line = gtk::ToggleButton::builder()
        .child(&word)
        .accessible_role(gtk::AccessibleRole::Radio)
        .build();
    line.update_property(&[Property::Label(name)]);
    line
}

fn mark(lines: &[gtk::ToggleButton], word: &gtk::Label, chosen: usize) {
    for (at, line) in lines.iter().enumerate() {
        let is_chosen = at == chosen;
        line.set_active(is_chosen);
        line.update_state(&[State::Checked(if is_chosen {
            gtk::AccessibleTristate::True
        } else {
            gtk::AccessibleTristate::False
        })]);
    }
    let name = lines[chosen].child().and_downcast::<gtk::Label>();
    word.set_label(&name.map(|name| name.label()).unwrap_or_default());
}
