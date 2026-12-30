// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person types into. It says with an example what belongs there.

use gtk::accessible::Property;
use gtk::prelude::*;

/// A field. `hint` is an example or what belongs there, and `name` is what a screen reader says.
#[must_use]
pub fn field(hint: &str, name: &str) -> gtk::Entry {
    let field = gtk::Entry::builder()
        .placeholder_text(hint)
        .valign(gtk::Align::Center)
        .css_classes(["field"])
        .build();
    field.update_property(&[Property::Label(name)]);
    field.connect_changed(|field| field.remove_css_class("wrong"));
    field
}

/// A field that finds something, with the symbol that everybody knows.
#[must_use]
pub fn search(hint: &str) -> gtk::Entry {
    let search = field(hint, hint);
    search.set_primary_icon_name(Some("system-search-symbolic"));
    search.set_primary_icon_activatable(false);
    search
}

/// Show that nobody understood what was typed. The next letter takes the mark away.
pub fn refuse(field: &gtk::Entry) {
    field.add_css_class("wrong");
    field.error_bell();
}
