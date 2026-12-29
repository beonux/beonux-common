// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

const FRENCH: &str = "\
# A comment = is no text
Sound = Son
Quiet = Calme
Ready = Prête
Used first. = Par défaut.
Nothing was changed. = Rien n’a été changé.
Page {} of {} = Page {} sur {}
{} updates are ready. = {} mises à jour sont prêtes.
Join “{}” = Rejoindre «\u{a0}{}\u{a0}»
Go to {} = Aller à {*}
";

fn french() -> Language {
    Language::new("fr_FR.UTF-8", FRENCH)
}

#[test]
fn a_text_is_found_whole_with_a_gap_or_in_sentences() {
    for (english, said) in [
        ("Sound", "Son"),
        ("Page 3 of 12", "Page 3 sur 12"),
        ("4.5 updates are ready.", "4,5 mises à jour sont prêtes."),
        ("Join “Sound”", "Rejoindre «\u{a0}Sound\u{a0}»"),
        ("Go to Sound", "Aller à Son"),
        ("Used first. Ready", "Par défaut. Prête"),
        (
            "Nothing was changed. Used first. Quiet",
            "Rien n’a été changé. Par défaut. Calme",
        ),
        ("Quiet. Sound", "Calme. Son"),
        ("HP LaserJet", "HP LaserJet"),
        (" updates are ready.", " updates are ready."),
        ("A comment", "A comment"),
    ] {
        assert_eq!(french().say(english), said);
    }
}

#[test]
fn a_person_with_another_language_reads_english() {
    for (locale, other) in [
        ("fr", true),
        ("fr_CA.UTF-8", true),
        ("fr@euro", true),
        ("en_GB.UTF-8", false),
        ("fry_NL", false),
        ("C", false),
        ("", false),
    ] {
        let language = Language::new(locale, FRENCH);
        assert_eq!(language.is_other(), other, "{locale}");
        assert_eq!(language.say("Sound"), if other { "Son" } else { "Sound" });
    }
}

#[test]
fn the_first_name_that_is_set_decides() {
    let all = [("LC_ALL", ""), ("LC_MESSAGES", "fr_FR.UTF-8"), ("LANG", "C")];
    let of = |name: &str| all.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).to_owned());
    assert_eq!(chosen(of), "fr_FR.UTF-8");
    assert_eq!(chosen(|_| None), "");
    let person = chosen(|name| std::env::var(name).ok());
    assert_eq!(
        Language::chosen(FRENCH).is_other(),
        Language::new(&person, FRENCH).is_other()
    );
}

#[test]
fn more_parts_than_gaps_are_left_out() {
    assert_eq!(french().fill("{}", &["a", "b"]), "a");
    assert_eq!(parts("{} free of {}", "2 GB of 9 GB"), None);
}
