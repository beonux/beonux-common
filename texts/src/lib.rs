// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person reads, in the language they chose.
//!
//! An app is written in English. A table of the app gives the same text in French, and a
//! text that is not in it stays English. The table is read once and never changes: whole
//! texts are found by name, and the few with a gap, such as "Page {} of {}", are tried one
//! after another. `{*}` in the French text is a gap whose content is looked up as well.
//!
//! ```rust
//! use beonux_texts::Language;
//!
//! const FRENCH: &str = "Open = Ouvrir\nPage {} of {} = Page {} sur {}";
//!
//! let language = Language::new("fr_FR.UTF-8", FRENCH);
//! assert_eq!(language.say("Open"), "Ouvrir");
//! assert_eq!(language.say("Page 2 of 9"), "Page 2 sur 9");
//! assert_eq!(language.say("Close"), "Close"); // not in the table
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashMap;

/// What the computer puts in stays as it is.
const GAP: &str = "{}";
/// The same, but looked up in the table first.
const KNOWN: &str = "{*}";

/// A table of texts.
#[derive(Debug, Default)]
pub struct Language {
    whole: HashMap<&'static str, &'static str>,
    gaps: Vec<(&'static str, &'static str)>,
}

impl Language {
    /// The language of a locale such as `fr_FR.UTF-8`, with the French table of the app.
    ///
    /// The table has one text in each line, `English = French`. A line with `#` is a
    /// comment. English needs no table, and any other language is shown in English.
    #[must_use]
    pub fn new(locale: &str, french: &'static str) -> Self {
        match locale.split(['_', '.', '@']).next() {
            Some("fr") => Self::read(french),
            _ => Self::default(),
        }
    }

    /// The language of the person who is signed in, with the French table of the app.
    #[must_use]
    pub fn chosen(french: &'static str) -> Self {
        Self::new(&chosen(|name| std::env::var(name).ok()), french)
    }

    fn read(text: &'static str) -> Self {
        let lines = text.lines().filter(|line| !line.starts_with('#'));
        let pairs = lines.filter_map(|line| line.split_once(" = "));
        let (gaps, whole): (Vec<_>, Vec<_>) = pairs.partition(|(english, _)| english.contains(GAP));
        Self {
            whole: whole.into_iter().collect(),
            gaps,
        }
    }

    /// Whether this is another language than the one the program is written in.
    #[must_use]
    pub fn is_other(&self) -> bool {
        !self.whole.is_empty()
    }

    /// A text of the program in this language.
    #[must_use]
    pub fn say(&self, text: &str) -> String {
        if let Some(said) = self.whole.get(text) {
            return (*said).to_owned();
        }
        let mut gaps = self.gaps.iter();
        let found = gaps.find_map(|(english, said)| Some((parts(english, text)?, said)));
        match found {
            Some((parts, said)) => self.fill(said, &parts),
            None => self.sentences(text),
        }
    }

    /// Put the parts into the gaps, in the same order.
    fn fill(&self, said: &str, parts: &[&str]) -> String {
        let mut out = said.to_owned();
        for part in parts {
            let known = out.find(KNOWN).unwrap_or(usize::MAX);
            let gap = out.find(GAP).unwrap_or(usize::MAX);
            if known < gap {
                out.replace_range(known..known + KNOWN.len(), &self.say(part));
            } else if gap < usize::MAX {
                // The only other language writes 4,8 where English writes 4.8.
                let number = part.parse::<f64>().is_ok();
                let part = if number {
                    part.replace('.', ",")
                } else {
                    (*part).to_owned()
                };
                out.replace_range(gap..gap + GAP.len(), &part);
            }
        }
        out
    }

    /// A text that was put together from several is looked up in pieces.
    fn sentences(&self, text: &str) -> String {
        let Some((first, rest)) = text.split_once(". ") else {
            return text.to_owned();
        };
        let ended = format!("{first}.");
        let first = match self.whole.get(ended.as_str()) {
            Some(said) => (*said).to_owned(),
            None => format!("{}.", self.say(first)),
        };
        format!("{first} {}", self.say(rest))
    }
}

/// What stands in the gaps of `english` when `text` was made from it.
fn parts<'a>(english: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut fixed = english.split(GAP);
    let mut rest = text.strip_prefix(fixed.next().unwrap_or_default())?;
    let mut fixed = fixed.peekable();
    let mut out = Vec::new();
    while let Some(next) = fixed.next() {
        let end = if fixed.peek().is_none() {
            rest.strip_suffix(next)?.len()
        } else {
            rest.find(next)?
        };
        if end == 0 {
            return None;
        }
        out.push(&rest[..end]);
        rest = &rest[end + next.len()..];
    }
    Some(out)
}

/// The language of the person who is signed in: what they chose in the settings
/// is in the first of these that is set.
fn chosen(of: impl Fn(&str) -> Option<String>) -> String {
    let names = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let mut set = names.iter().filter_map(|name| of(name));
    set.find(|value| !value.is_empty()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
