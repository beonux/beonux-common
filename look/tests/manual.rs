// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of a manual, without a window.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_look::manual::{Block, read};

fn words(text: &str) -> Block {
    Block::Words(text.to_owned())
}

#[test]
fn lines_of_a_paragraph_belong_together_and_an_empty_one_parts_them() {
    assert_eq!(read(""), []);
    assert_eq!(read("One\ntwo.\n\nThree.\n"), [words("One two."), words("Three.")]);
    let points = ["a b", "c"].map(|point| Block::Point(point.to_owned()));
    assert_eq!(read("- a\n  b\n- c"), points);
    assert_eq!(read("- a\n\nb")[1], words("b"));
}

#[test]
fn titles_have_a_level_and_remarks_are_left_out() {
    let all = read("<!-- licence -->\n# A\n### B & C\n#no\n#");
    let title = |level, name: &str| Block::Title(level, name.to_owned());
    assert_eq!(all, [title(1, "A"), title(3, "B &amp; C"), words("#no #")]);
}

#[test]
fn a_table_has_its_rows_without_the_line_of_dashes() {
    let all = read("| A | B |\n| :--- | ---: |\n| `x` | |\n\n| C |\n");
    let row = |cells: &[&str]| cells.iter().map(|cell| (*cell).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        all,
        [
            Block::Table(vec![row(&["A", "B"]), row(&["<tt>x</tt>", ""])]),
            Block::Table(vec![row(&["C"])]),
        ]
    );
}

#[test]
fn what_stands_between_the_marks_of_code_stays_as_it_is() {
    assert_eq!(
        read("```sh\na < b\n\n# c\n```\nd"),
        [Block::Code("a < b\n\n# c".to_owned()), words("d")]
    );
    assert_eq!(read("```\nno end"), [Block::Code("no end".to_owned())]);
}

#[test]
fn only_a_whole_mark_is_one_and_only_the_web_is_a_link() {
    for (text, marked) in [
        ("**a** `b<` c", "<b>a</b> <tt>b&lt;</tt> c"),
        ("2 * 3 ` [x] **", "2 * 3 ` [x] **"),
        (
            "[a](https://b.c/?d&\"e)!",
            "<a href=\"https://b.c/?d&amp;&quot;e\">a</a>!",
        ),
        ("[a](B.md) [b](http://c) [d](e", "a b [d](e"),
        ("<b>é</b>", "&lt;b&gt;é&lt;/b&gt;"),
    ] {
        assert_eq!(read(text), [words(marked)], "{text}");
    }
}
