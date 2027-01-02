// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the user manual of an app: the part of Markdown that our manuals use. It knows no window.

/// One piece of a manual. Its words are marked for Pango, and everything else in them is plain text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// The name of a part. The title of the whole manual has the level 1.
    Title(usize, String),
    /// A paragraph.
    Words(String),
    /// A point of a list.
    Point(String),
    /// Lines to type or to copy, as they stand.
    Code(String),
    /// A table. The first row has the names of the columns.
    Table(Vec<Vec<String>>),
}

/// The pieces of a manual, in their order. Whatever the text is, each word of it comes back in one of them, except
/// for remarks in `<!-- -->`.
#[must_use]
pub fn read(text: &str) -> Vec<Block> {
    let mut all = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim_end();
        if line.starts_with("```") {
            let inner: Vec<&str> = lines.by_ref().take_while(|line| !line.starts_with("```")).collect();
            all.push(Block::Code(inner.join("\n")));
        } else if line.starts_with('|') {
            row(&mut all, line);
        } else if !is_remark(line) {
            one(&mut all, line);
        }
        // An empty line ends what came before, and so a paragraph is never joined with the next one.
        if lines.peek().is_some_and(|next| next.trim().is_empty()) {
            all.push(Block::Words(String::new()));
        }
    }
    all.retain(|block| *block != Block::Words(String::new()));
    all
}

fn is_remark(line: &str) -> bool {
    line.starts_with("<!--") && line.ends_with("-->")
}

/// A title, a point, or a line of a paragraph.
fn one(all: &mut Vec<Block>, line: &str) {
    let level = line.bytes().take_while(|sign| *sign == b'#').count();
    if let Some(name) = line[level..].strip_prefix(' ').filter(|_| level > 0) {
        all.push(Block::Title(level, marked(name.trim())));
    } else if let Some(point) = line.strip_prefix("- ") {
        all.push(Block::Point(marked(point)));
    } else {
        go_on(all, line);
    }
}

/// A line that goes on with what stands above it, or begins a paragraph.
fn go_on(all: &mut Vec<Block>, line: &str) {
    match all.last_mut() {
        Some(Block::Words(words) | Block::Point(words)) if !words.is_empty() && !line.is_empty() => {
            words.push(' ');
            words.push_str(&marked(line.trim_start()));
        }
        _ => all.push(Block::Words(marked(line))),
    }
}

/// A row of a table. The line of dashes below the names says only how the columns stand.
fn row(all: &mut Vec<Block>, line: &str) {
    let inner = line.trim_matches('|');
    if inner.chars().all(|sign| matches!(sign, '|' | '-' | ':' | ' ')) {
        return;
    }
    let cells = inner.split('|').map(|cell| marked(cell.trim())).collect();
    match all.last_mut() {
        Some(Block::Table(rows)) => rows.push(cells),
        _ => all.push(Block::Table(vec![cells])),
    }
}

/// Words with `code`, **strong** words and links, marked for Pango. A link that leads to another file of the
/// repository is only its words, as nobody has that file here.
fn marked(words: &str) -> String {
    let mut out = String::new();
    let mut rest = words;
    while let Some(at) = rest.find(['`', '*', '[']) {
        let (before, from) = rest.split_at(at);
        plain(&mut out, before);
        rest = piece(&mut out, from).unwrap_or_else(|| {
            let (sign, after) = from.split_at(1);
            out.push_str(sign);
            after
        });
    }
    plain(&mut out, rest);
    out
}

/// What begins here, if it has its end. Gives back what follows.
fn piece<'a>(out: &mut String, from: &'a str) -> Option<&'a str> {
    if let Some(code) = from.strip_prefix('`') {
        let (code, after) = code.split_once('`')?;
        wrapped(out, "<tt>", code, "</tt>");
        return Some(after);
    }
    if let Some(strong) = from.strip_prefix("**") {
        let (strong, after) = strong.split_once("**")?;
        wrapped(out, "<b>", strong, "</b>");
        return Some(after);
    }
    let (words, after) = from.strip_prefix('[')?.split_once("](")?;
    let (address, after) = after.split_once(')')?;
    if address.starts_with("https://") {
        let mut open = String::from("<a href=\"");
        plain(&mut open, address);
        open.push_str("\">");
        wrapped(out, &open, words, "</a>");
    } else {
        plain(out, words);
    }
    Some(after)
}

fn wrapped(out: &mut String, open: &str, words: &str, close: &str) {
    out.push_str(open);
    plain(out, words);
    out.push_str(close);
}

fn plain(out: &mut String, words: &str) {
    for sign in words.chars() {
        match sign {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
}
