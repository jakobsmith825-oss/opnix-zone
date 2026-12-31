//! What can be done with the words of a script, without a screen: reading its pieces, moving and
//! turning lines, what belongs together, what is not known, and where a stop goes when lines move.
//!
//! Places are counted in bytes. A pair of places is what is marked: where that began, and where the
//! cursor is.

use gos_core::debug::Stop;
use std::{collections::BTreeSet, ops::Range};

/// Where marking began, and where the cursor is.
pub type Mark = (usize, usize);

/// So many letters further in is one block deeper.
pub const STEP: usize = 4;

/// The words Luau keeps for itself.
pub const KEYWORDS: &[&str] = &["and", "break", "continue", "do", "else", "elseif", "end", "for", "function", "if", "in", "local", "not", "or", "repeat", "return", "then", "until", "while"];

/// What a piece of a script is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// A remark.
    Note,
    /// One that explains what comes after it: `---`.
    About,
    /// Words in quotes.
    Text,
    /// A number, or `true`, `false`, `nil`.
    Number,
    /// One of [`KEYWORDS`].
    Word,
    /// `self`.
    Own,
    /// A name that is called.
    Call,
    /// Any other name.
    Name,
    /// Everything else, letter by letter.
    Sign,
}

/// A piece of a script.
pub type Piece = (Range<usize>, Sort);

/// The pieces of a script; together they are all of it.
pub fn pieces(text: &str) -> Vec<Piece> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let from = i;
        let c = b[i];
        let sort = if text[i..].starts_with("--") {
            let doc = text[i..].starts_with("---");
            if text[i..].starts_with("--[[") {
                i = text[i..].find("]]").map_or(b.len(), |e| i + e + 2);
            } else {
                i = text[i..].find('\n').map_or(b.len(), |e| i + e);
            }
            if doc { Sort::About } else { Sort::Note }
        } else if text[i..].starts_with("[[") {
            i = text[i..].find("]]").map_or(b.len(), |e| i + e + 2);
            Sort::Text
        } else if c == b'"' || c == b'\'' || c == b'`' {
            i += 1;
            while i < b.len() && b[i] != c && b[i] != b'\n' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = if i < b.len() && b[i] == b'\n' { i } else { (i + 1).min(b.len()) };
            while !text.is_char_boundary(i) {
                i += 1;
            }
            Sort::Text
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.' && b.get(i + 1) != Some(&b'.')) {
                i += 1;
            }
            i = i.max(from + 1);
            Sort::Number
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            match &text[from..i] {
                w if KEYWORDS.contains(&w) => Sort::Word,
                "true" | "false" | "nil" => Sort::Number,
                "self" => Sort::Own,
                _ if b.get(i) == Some(&b'(') => Sort::Call,
                _ => Sort::Name,
            }
        } else {
            i += text[i..].chars().next().map_or(1, char::len_utf8);
            Sort::Sign
        };
        out.push((from..i, sort));
    }
    out
}

// ---- Places ---------------------------------------------------------------------------------------

/// Where the letter with this number begins.
pub fn byte(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |c| c.0)
}
/// The number of the letter that begins there.
pub fn letter(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].chars().count()
}
/// The line a place is on, counted from 1.
pub fn line_of(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].matches('\n').count() + 1
}
/// Where a line begins, counted from 1.
pub fn start_of(text: &str, line: usize) -> usize {
    if line <= 1 { 0 } else { text.match_indices('\n').nth(line - 2).map_or(text.len(), |i| i.0 + 1) }
}
/// All of the lines something marked touches, without the end of the last.
fn lines(text: &str, mark: Mark) -> Range<usize> {
    let (a, b) = (mark.0.min(mark.1), mark.0.max(mark.1));
    let from = text[..a].rfind('\n').map_or(0, |i| i + 1);
    // (A line that is only marked up to its beginning is not meant.)
    let b = if b > a && text[..b].ends_with('\n') { b - 1 } else { b };
    from..text[b..].find('\n').map_or(text.len(), |i| b + i)
}
fn pad(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ' || *c == '\t').count()
}
/// The word up to a place, with what stands before its dot.
pub fn word_before(text: &str) -> &str {
    let from = text.char_indices().rev().find(|(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':'))).map_or(0, |(i, c)| i + c.len_utf8());
    &text[from..]
}
/// The whole word around a place, with its home.
pub fn word_at(text: &str, at: usize) -> &str {
    let to = text[at..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(text.len(), |e| at + e);
    word_before(&text[..to])
}
/// Whether a place lies in words or in a remark.
pub fn quiet(before: &str) -> bool {
    pieces(before).last().is_some_and(|(r, s)| match s {
        Sort::Note | Sort::About => !before[r.clone()].ends_with("]]"),
        Sort::Text => {
            let t = &before[r.clone()];
            let open = t.starts_with("[[") && !t.ends_with("]]");
            open || !t.starts_with("[[") && (t.len() < 2 || !t.ends_with(t.chars().next().unwrap_or('"')))
        }
        _ => false,
    })
}

// ---- Lines ----------------------------------------------------------------------------------------

/// Changes each line that is marked and keeps the same marked.
fn each(text: &mut String, mark: Mark, mut f: impl FnMut(&str) -> (usize, isize, String)) -> Mark {
    let range = lines(text, mark);
    let (mut a, mut b) = mark;
    let mut out = String::new();
    let mut at = range.start;
    for (i, line) in text[range.clone()].split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        // What the line is now, and where in it how much came in or went.
        let (place, more, new) = f(line);
        for (p, was) in [(&mut a, mark.0), (&mut b, mark.1)] {
            if was > at + place || was == at + place && more > 0 && mark.0 == mark.1 {
                *p = p.saturating_add_signed(more.max(-((was - at - place) as isize)));
            }
        }
        at += line.len() + 1;
        out.push_str(&new);
    }
    text.replace_range(range, &out);
    (a.min(text.len()), b.min(text.len()))
}

/// Moves what is marked further in, or out.
pub fn indent(text: &mut String, mark: Mark, out: bool) -> Mark {
    if !out && mark.0 == mark.1 {
        // One place: up to the next step from here.
        let from = text[..mark.1].rfind('\n').map_or(0, |i| i + 1);
        let many = STEP - text[from..mark.1].chars().count() % STEP;
        text.insert_str(mark.1, &" ".repeat(many));
        return (mark.1 + many, mark.1 + many);
    }
    each(text, mark, |l| {
        if out {
            let many = if l.starts_with('\t') { 1 } else { pad(l).min(STEP) };
            (0, -(many as isize), l[many..].to_string())
        } else if l.is_empty() {
            (0, 0, String::new())
        } else {
            (0, STEP as isize, " ".repeat(STEP) + l)
        }
    })
}

/// Makes remarks of the lines that are marked, or lines again if all of them are.
pub fn comment(text: &mut String, mark: Mark) -> Mark {
    let all: Vec<&str> = text[lines(text, mark)].split('\n').filter(|l| !l.trim().is_empty()).collect();
    let off = !all.is_empty() && all.iter().all(|l| l.trim_start().starts_with("--"));
    let least = all.iter().map(|l| pad(l)).min().unwrap_or(0);
    each(text, mark, |l| {
        if l.trim().is_empty() {
            return (0, 0, l.to_string());
        }
        if off {
            let p = pad(l);
            let many = if l[p..].starts_with("-- ") { 3 } else { 2 };
            (p, -(many as isize), format!("{}{}", &l[..p], &l[p + many..]))
        } else {
            (least, 3, format!("{}-- {}", &l[..least], &l[least..]))
        }
    })
}

/// Lets the marked lines change places with the one above or below.
pub fn shift(text: &mut String, mark: Mark, up: bool) -> Mark {
    let range = lines(text, mark);
    let own = text[range.clone()].to_string();
    if up {
        if range.start == 0 {
            return mark;
        }
        let from = text[..range.start - 1].rfind('\n').map_or(0, |i| i + 1);
        let other = text[from..range.start - 1].to_string();
        text.replace_range(from..range.end, &format!("{own}\n{other}"));
        let by = other.len() + 1;
        (mark.0 - by, mark.1 - by)
    } else {
        if range.end == text.len() {
            return mark;
        }
        let to = text[range.end + 1..].find('\n').map_or(text.len(), |i| range.end + 1 + i);
        let other = text[range.end + 1..to].to_string();
        text.replace_range(range.start..to, &format!("{other}\n{own}"));
        let by = other.len() + 1;
        (mark.0 + by, mark.1 + by)
    }
}

/// The marked lines once more, below.
pub fn double(text: &mut String, mark: Mark) -> Mark {
    let range = lines(text, mark);
    let own = text[range.clone()].to_string();
    text.insert_str(range.end, &format!("\n{own}"));
    let by = own.len() + 1;
    (mark.0 + by, mark.1 + by)
}

/// Changes the marked words, or the one at the cursor.
pub fn recase(text: &mut String, mark: Mark, how: impl Fn(&str) -> String) -> Mark {
    let (mut from, mut to) = (mark.0.min(mark.1), mark.0.max(mark.1));
    if from == to {
        let inner = |c: char| c.is_alphanumeric() || c == '_';
        from -= text[..from].chars().rev().take_while(|c| inner(*c)).map(char::len_utf8).sum::<usize>();
        to += text[to..].chars().take_while(|c| inner(*c)).map(char::len_utf8).sum::<usize>();
    }
    let new = how(&text[from..to]);
    text.replace_range(from..to, &new);
    (from, from + new.len())
}
/// Every word begins with a large letter.
pub fn titled(words: &str) -> String {
    let mut start = true;
    words.chars().flat_map(|c| {
        let first = std::mem::replace(&mut start, !c.is_alphanumeric());
        if first { c.to_uppercase().collect::<Vec<_>>() } else { c.to_lowercase().collect() }
    }).collect()
}
/// No line ends with spaces any more.
pub fn trim(text: &mut String, mark: Mark) -> Mark {
    let new = text.split('\n').map(str::trim_end).collect::<Vec<_>>().join("\n");
    // (The cursor stays in its line, as far along as that goes now.)
    let at = |i: usize| {
        let line = text[..i].matches('\n').count();
        let start: usize = new.split('\n').take(line).map(|l| l.len() + 1).sum();
        let along = i - text[..i].rfind('\n').map_or(0, |n| n + 1);
        start + along.min(new[start..].find('\n').unwrap_or(new.len() - start))
    };
    let mark = (at(mark.0), at(mark.1));
    *text = new;
    mark
}
/// Takes the marked lines away.
pub fn strike(text: &mut String, mark: Mark) -> Mark {
    let mut range = lines(text, mark);
    if range.end < text.len() {
        range.end += 1;
    } else if range.start > 0 {
        range.start -= 1;
    }
    text.replace_range(range.clone(), "");
    let at = if range.start == text.len() { text.rfind('\n').map_or(0, |i| i + 1) } else { range.start };
    (at, at)
}

// ---- While typing ---------------------------------------------------------------------------------

/// Whether what follows this line stands further in.
pub fn opens(line: &str) -> bool {
    let end = line.trim();
    if end.starts_with("--") {
        return false;
    }
    end.ends_with("then") || end.ends_with(" do") || end == "do" || end == "repeat" || end.ends_with("else") || end.ends_with('{') || end.ends_with('(') || end.starts_with("function ") && !end.ends_with(" end") || end.contains("function(") && end.ends_with(')') && !end.ends_with(" end)") || end.starts_with("local function") && !end.ends_with(" end")
}

/// Whether this line closes what stands above it.
fn closes(line: &str) -> bool {
    let line = line.trim_start();
    let word = line.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
    matches!(word, "end" | "else" | "elseif" | "until") || line.starts_with(['}', ')'])
}

/// Enter was pressed after this text: how many letters its last line has to go back, when it
/// closes a block, and what the new line begins with.
fn lead(before: &str) -> (usize, String) {
    let mut lines = before.rsplit('\n');
    let last = lines.next().unwrap_or("");
    let above = lines.find(|l| !l.trim().is_empty());
    let mut gone = 0;
    if closes(last) && let Some(above) = above {
        let want = if opens(above) { pad(above) } else { pad(above).saturating_sub(STEP) };
        gone = pad(last).saturating_sub(want);
    }
    let stays: String = last.chars().take(pad(last)).skip(gone).collect();
    (gone, if opens(last) { stays + &" ".repeat(STEP) } else { stays })
}

/// How many more blocks begin with a word than there are `end`s.
fn missing(text: &str) -> isize {
    pieces(text).iter().filter(|p| p.1 == Sort::Word).map(|(r, _)| match &text[r.clone()] {
        // (`while` and `for` have a `do` of their own, and so has each `if` its `then`.)
        "function" | "if" | "do" => 1,
        "end" => -1,
        _ => 0,
    }).sum()
}

/// Puts the line before `at` and the new one that begins there in their places, and closes a block
/// that has just been opened. Returns where the cursor is now.
pub fn enter(text: &mut String, at: usize) -> usize {
    let line = text[..at - 1].rsplit('\n').next().unwrap_or("").to_string();
    let (gone, deeper) = lead(&text[..at - 1]);
    let start = text[..at - 1].rfind('\n').map_or(0, |i| i + 1);
    let rest = text[at..].split('\n').next().unwrap_or("").to_string();
    text.insert_str(at, &deeper);
    let mut tail = at + deeper.len();
    let own = " ".repeat(pad(&line));
    if opens(&line) {
        let word = line.trim();
        let bracket = word.ends_with(['{', '(']);
        if bracket && rest.trim_start().starts_with(['}', ')']) {
            // Between two brackets: the second goes below.
            text.insert_str(tail, &format!("\n{own}"));
        } else if !bracket && rest.trim().is_empty() && !word.ends_with("else") && !word.starts_with("elseif") && word != "repeat" && missing(text) > 0 {
            let close = if word.matches('(').count() > word.matches(')').count() { "end)" } else { "end" };
            text.insert_str(tail, &format!("\n{own}{close}"));
        }
    }
    text.replace_range(start..start + gone, "");
    tail -= gone;
    tail
}

/// `end` has just been written at this place. If another one waited below for that, and is now one
/// too many, it goes.
pub fn settle_end(text: &mut String, at: usize) {
    let line = text[..at].rsplit('\n').next().unwrap_or("");
    if line.trim() != "end" || missing(text) >= 0 || !text[at..].starts_with('\n') {
        return;
    }
    let mut to = at;
    for l in text[at + 1..].split('\n') {
        to += l.len() + 1;
        match l.trim() {
            "" => {}
            "end" => {
                text.replace_range(at..to, "");
                return;
            }
            _ => return,
        }
    }
}

/// What stands on the other side of a bracket or a quote.
fn partner(c: char) -> Option<char> {
    Some(match c { '(' => ')', '[' => ']', '{' => '}', '"' => '"', '\'' => '\'', _ => return None })
}

/// Puts something in place of what is marked, and the cursor behind it.
pub fn put(text: &mut String, mark: &mut Mark, what: &str) {
    let from = mark.0.min(mark.1);
    text.replace_range(from..mark.0.max(mark.1), what);
    *mark = (from + what.len(), from + what.len());
}

/// A letter is typed. If that means more than one letter, it is done and true is given.
pub fn typed(text: &mut String, mark: &mut Mark, c: char) -> bool {
    let (a, b) = (mark.0.min(mark.1), mark.0.max(mark.1));
    if a != b {
        // Around what is marked.
        let Some(p) = partner(c) else { return false };
        text.insert(b, p);
        text.insert(a, c);
        *mark = (a + 1, b + 1);
        return true;
    }
    let next = text[b..].chars().next();
    if next == Some(c) && matches!(c, ')' | ']' | '}' | '"' | '\'') && (!matches!(c, '"' | '\'') || quiet(&text[..b])) {
        // It is there already.
        *mark = (b + 1, b + 1);
        return true;
    }
    let Some(p) = partner(c) else { return false };
    let free = next.is_none_or(|n| n.is_whitespace() || matches!(n, ')' | ']' | '}' | ','));
    let quote = c == p;
    let before = text[..b].chars().next_back();
    if !free || quiet(&text[..b]) || quote && before.is_some_and(|b| b.is_alphanumeric() || b == c) {
        return false;
    }
    text.insert(b, p);
    text.insert(b, c);
    *mark = (b + 1, b + 1);
    true
}

/// Backspace: between two brackets both go, and in what a line begins with a whole step.
pub fn erase(text: &mut String, mark: &mut Mark) -> bool {
    let at = mark.1;
    if mark.0 != at || at == 0 {
        return false;
    }
    let before = text[..at].chars().next_back();
    if before.and_then(partner).is_some_and(|p| text[at..].starts_with(p)) {
        text.replace_range(at - 1..at + 1, "");
        *mark = (at - 1, at - 1);
        return true;
    }
    let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let lead = &text[from..at];
    if lead.len() > 1 && lead.chars().all(|c| c == ' ') {
        let many = (lead.len() - 1) % STEP + 1;
        text.replace_range(at - many..at, "");
        *mark = (at - many, at - many);
        return true;
    }
    false
}

// ---- What belongs together ------------------------------------------------------------------------

/// The brackets, or the words of a block, that belong to the one at a place. Itself is among them.
pub fn partners(text: &str, all: &[Piece], at: usize) -> Vec<Range<usize>> {
    let near = |r: &Range<usize>| r.start <= at && at <= r.end;
    let mut open: Vec<(bool, Vec<Range<usize>>)> = Vec::new();
    for (r, sort) in all {
        let w = &text[r.clone()];
        let done = match (sort, w) {
            (Sort::Sign, "(" | "[" | "{") => {
                open.push((true, vec![r.clone()]));
                None
            }
            (Sort::Sign, ")" | "]" | "}") => {
                // (Something open in between is a mistake; it does not count.)
                while open.last().is_some_and(|o| !o.0) {
                    open.pop();
                }
                open.pop().map(|mut o| {
                    o.1.push(r.clone());
                    o.1
                })
            }
            (Sort::Word, "function" | "if" | "for" | "while" | "repeat") => {
                open.push((false, vec![r.clone()]));
                None
            }
            (Sort::Word, "do") => {
                match open.last_mut().filter(|o| !o.0 && o.1.len() == 1 && matches!(&text[o.1[0].clone()], "for" | "while")) {
                    Some(o) => o.1.push(r.clone()),
                    None => open.push((false, vec![r.clone()])),
                }
                None
            }
            (Sort::Word, "then" | "else" | "elseif") => {
                if let Some(o) = open.last_mut().filter(|o| !o.0) {
                    o.1.push(r.clone());
                }
                None
            }
            (Sort::Word, "end" | "until") => open.pop_if(|o| !o.0).map(|mut o| {
                o.1.push(r.clone());
                o.1
            }),
            _ => None,
        };
        if let Some(d) = done && d.iter().any(near) {
            return d;
        }
    }
    Vec::new()
}

/// The call a place is in: what is called, and which of its arguments that is, counted from 0.
pub fn call_at(text: &str, at: usize) -> Option<(String, usize)> {
    /// So far back one looks for where it begins, in bytes.
    const BACK: usize = 1200;
    let mut from = at.saturating_sub(BACK);
    while !text.is_char_boundary(from) {
        from += 1;
    }
    let before = &text[from..at];
    let (mut deep, mut which) = (0, 0);
    for (r, sort) in pieces(before).iter().rev() {
        match (sort, &before[r.clone()]) {
            (Sort::Sign, ")" | "]" | "}") => deep += 1,
            (Sort::Sign, "[" | "{") if deep == 0 => return None,
            (Sort::Sign, "[" | "{") => deep -= 1,
            (Sort::Sign, "(") if deep > 0 => deep -= 1,
            (Sort::Sign, "(") => {
                let word = word_before(&before[..r.start]);
                return (!word.is_empty() && !KEYWORDS.contains(&word)).then(|| (word.to_string(), which));
            }
            (Sort::Sign, ",") if deep == 0 => which += 1,
            // It ended before here.
            (Sort::Word, w) if deep == 0 && !matches!(w, "and" | "or" | "not") => return None,
            _ => {}
        }
    }
    None
}

/// Every place where some words stand, large or small letters alike unless `exact`.
pub fn finds(text: &str, what: &str, exact: bool) -> Vec<Range<usize>> {
    if what.is_empty() {
        return Vec::new();
    }
    if exact {
        return text.match_indices(what).map(|(i, w)| i..i + w.len()).collect();
    }
    // (Only letters with one large form change; so places stay what they are.)
    let low = |t: &str| t.to_ascii_lowercase();
    low(text).match_indices(&low(what)).map(|(i, w)| i..i + w.len()).collect()
}

/// Where a name is made in a script: a function, something local, an export, or the first time it
/// is given a value. The line, counted from 1.
pub fn made_at(text: &str, name: &str) -> Option<usize> {
    let after = |line: &str, start: &str| line.trim_start().strip_prefix(start).is_some_and(|r| {
        let r = r.trim_start();
        r.starts_with(name) && !r[name.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
    });
    let line = |f: &dyn Fn(&str) -> bool| text.lines().position(f).map(|l| l + 1);
    line(&|l| after(l, "function ") || after(l, "local function "))
        .or_else(|| line(&|l| l.contains(&format!("export(\"{name}\""))))
        .or_else(|| line(&|l| after(l, "local ")))
        .or_else(|| line(&|l| after(l, "") && l.trim_start()[name.len()..].trim_start().starts_with('=')))
        .or_else(|| {
            // Among several, or what a function or a loop is given.
            let all = pieces(text);
            all.iter().find(|(r, s)| *s == Sort::Name && text[r.clone()] == *name).map(|(r, _)| line_of(text, r.start))
        })
}

// ---- What is not known ----------------------------------------------------------------------------

/// A name nobody has made, and the one that was probably meant.
#[derive(Clone, Debug, PartialEq)]
pub struct Unknown {
    /// Where it stands.
    pub at: Range<usize>,
    /// It.
    pub name: String,
    /// What it looks like.
    pub like: Option<String>,
}

/// Names a script uses that are made nowhere in it. `known` are those everybody has.
pub fn unknown(text: &str, all: &[Piece], known: &BTreeSet<String>) -> Vec<Unknown> {
    // Only what counts: no remarks and no blanks.
    let all: Vec<&Piece> = all.iter().filter(|(r, s)| !matches!(s, Sort::Note | Sort::About) && !text[r.clone()].trim().is_empty()).collect();
    let w = |i: usize| all.get(i).map_or("", |p| &text[p.0.clone()]);
    let name = |i: usize| all.get(i).is_some_and(|p| matches!(p.1, Sort::Name | Sort::Call));
    let part = |i: usize| i > 0 && matches!(w(i - 1), "." | ":") && !(i > 1 && w(i - 2) == ".");
    let mut own: BTreeSet<&str> = BTreeSet::new();
    let mut i = 0;
    while i < all.len() {
        match w(i) {
            "local" | "for" => {
                let mut k = i + 1 + usize::from(w(i + 1) == "function");
                while name(k) {
                    own.insert(w(k));
                    k += 1;
                    // (`local a: number, b`)
                    if w(k) == ":" {
                        k += 2;
                    }
                    if w(k) != "," {
                        break;
                    }
                    k += 1;
                }
            }
            "function" => {
                let mut k = i + 1;
                if name(k) {
                    own.insert(w(k));
                    k += 1;
                }
                if w(k) == "(" {
                    while k < all.len() && w(k) != ")" {
                        if name(k) && !part(k) {
                            own.insert(w(k));
                        }
                        k += 1;
                    }
                }
            }
            // `a, b = 1, 2`, and fields in a table.
            "=" if w(i + 1) != "=" && !(i > 0 && matches!(w(i - 1), "=" | "~" | "<" | ">")) => {
                let mut k = i;
                while k > 0 && name(k - 1) {
                    own.insert(w(k - 1));
                    if k < 2 || w(k - 2) != "," {
                        break;
                    }
                    k -= 2;
                }
            }
            "export" => {
                own.insert(w(i + 2).trim_matches(['"', '\'']));
            }
            "type" if name(i + 1) => {
                own.insert(w(i + 1));
            }
            _ => {}
        }
        i += 1;
    }
    let mut out = Vec::new();
    for i in (0..all.len()).filter(|i| name(*i) && !part(*i)) {
        let n = w(i);
        if own.contains(n) || known.contains(n) || n == "_" {
            continue;
        }
        let like = own.iter().copied().chain(known.iter().map(|k| k.as_str())).map(|k| (apart(n, k), k)).filter(|(d, _)| *d <= 1 + n.len() / 5).min().map(|k| k.1.to_string());
        out.push(Unknown { at: all[i].0.clone(), name: n.to_string(), like });
    }
    out
}

/// How many letters have to change to make one word of another.
fn apart(a: &str, b: &str) -> usize {
    if a.len().abs_diff(b.len()) > 3 {
        return usize::MAX;
    }
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.to_lowercase().chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let new = (last + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            last = std::mem::replace(&mut row[j + 1], new);
        }
    }
    row[b.len()]
}

/// Names that are given to nodes from outside anywhere in a script: `door.locked = true`. Inside of
/// the node's own script they are names like any other.
pub fn given(text: &str) -> Vec<String> {
    let all: Vec<Piece> = pieces(text).into_iter().filter(|p| !text[p.0.clone()].trim().is_empty()).collect();
    let w = |i: usize| all.get(i).map_or("", |p| &text[p.0.clone()]);
    (1..all.len()).filter(|i| w(i - 1) == "." && all[*i].1 == Sort::Name && (w(i + 1) == "=" && w(i + 2) != "=" || matches!(w(i + 1), "+" | "-" | "*" | "/") && w(i + 2) == "=")).map(|i| w(i).to_string()).collect()
}

// ---- Stops ----------------------------------------------------------------------------------------

/// Lines came in or went: stops stay with the line they were put on, and go when it does.
pub fn follow(was: &str, now: &str, stops: &mut Vec<Stop>) {
    let (a, b): (Vec<&str>, Vec<&str>) = (was.split('\n').collect(), now.split('\n').collect());
    if a.len() == b.len() {
        return;
    }
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let left = a.len().min(b.len()) - same;
    let after = a.iter().rev().zip(b.iter().rev()).take(left).take_while(|(x, y)| x == y).count();
    let by = b.len() as i64 - a.len() as i64;
    let (first, last) = (same + 1, a.len() - after);
    stops.retain_mut(|s| {
        let l = s.line as usize;
        if l > last {
            s.line = (s.line as i64 + by).max(1) as u32;
        } else if l > first && l > b.len() - after {
            // It was among those that went.
            return false;
        } else if l == first && by > 0 && a.get(l - 1).is_some_and(|line| b.get((l as i64 - 1 + by) as usize) == Some(line)) {
            // New ones came right before it.
            s.line = (s.line as i64 + by) as u32;
        }
        true
    });
    stops.sort_by_key(|s| s.line);
    stops.dedup_by_key(|s| s.line);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_line_ends_are_changed() {
        let mut t = "local max_life = 3  \n  x = 1   \nend".to_string();
        assert_eq!(recase(&mut t, (8, 8), str::to_uppercase), (6, 14));
        assert!(t.starts_with("local MAX_LIFE = 3"));
        let end = t.len();
        assert_eq!(trim(&mut t, (20, end)), (18, 30));
        assert_eq!(t, "local MAX_LIFE = 3\n  x = 1\nend");
        assert_eq!(titled("one TWO_three"), "One Two_Three");
    }

    /// `|` is the cursor, and `^` where marking began if that is elsewhere.
    fn read(t: &str) -> (String, Mark) {
        let c = t.find('|').expect("a cursor");
        let m = t.find('^');
        let cursor = c - usize::from(m.is_some_and(|m| m < c));
        let from = m.map_or(cursor, |m| m - usize::from(c < m));
        (t.replace(['|', '^'], ""), (from, cursor))
    }
    fn show(text: &str, mark: Mark) -> String {
        let mut t = text.to_string();
        let (a, b) = mark;
        if a == b {
            t.insert(b, '|');
        } else if a < b {
            t.insert(b, '|');
            t.insert(a, '^');
        } else {
            t.insert(a, '^');
            t.insert(b, '|');
        }
        t
    }
    fn done(t: &str, f: impl Fn(&mut String, Mark) -> Mark) -> String {
        let (mut text, mark) = read(t);
        let mark = f(&mut text, mark);
        show(&text, mark)
    }
    /// What stands there when somebody types this, line for line.
    fn written(lines: &[&str]) -> String {
        let mut text = String::new();
        let mut at = 0;
        for l in lines {
            text.insert_str(at, l);
            at += l.len();
            settle_end(&mut text, at);
            text.insert(at, '\n');
            at = enter(&mut text, at + 1);
        }
        text
    }

    #[test]
    fn lines_find_their_own_place() {
        let t = written(&["function start()", "for i = 1, 3 do", "if i > 2 then", "hop()", "else", "ending = 1", "end", "end", "local t = {", "a = 1", "}", "end"]);
        assert_eq!(t, "function start()\n    for i = 1, 3 do\n        if i > 2 then\n            hop()\n        else\n            ending = 1\n        end\n    end\n    local t = {\n        a = 1\n    }\nend\n");
        assert_eq!(written(&["while true do"]), "while true do\n    \nend");
        assert_eq!(written(&["after(1, function()"]), "after(1, function()\n    \nend)");
        assert_eq!(written(&["function a() end"]), "function a() end\n");
        assert_eq!(done("local t = {\n|}", |t, m| { let a = enter(t, m.1); (a, a) }), "local t = {\n    |\n}");
        // One that is closed already is left alone.
        assert_eq!(done("if a then\n|\nend", |t, m| { let a = enter(t, m.1); (a, a) }), "if a then\n    |\nend");
    }

    #[test]
    fn pieces_lose_no_letter() {
        for t in ["local x = \"ö…\" -- ü\nif a then b() end", "\"open", "--[[ a\nb ]] x", "'\\", "x = `a{b}`", "[[a\nb]]..1..2", "1..x", "0xff 1_000 1e5"] {
            let all: String = pieces(t).into_iter().map(|(r, _)| &t[r]).collect();
            assert_eq!(all, t);
        }
        assert_eq!(pieces("a..1").iter().filter(|p| p.1 == Sort::Number).count(), 1);
    }

    #[test]
    fn lines_are_moved_and_turned() {
        assert_eq!(done("a\n^b\nc|\nd", |t, m| indent(t, m, false)), "a\n    ^b\n    c|\nd".replace("    ^b", "^    b"));
        assert_eq!(done("  |x", |t, m| indent(t, m, false)), "    |x");
        assert_eq!(done("a\n      b|", |t, m| indent(t, m, true)), "a\n  b|");
        assert_eq!(done("|b", |t, m| indent(t, m, true)), "|b");
        assert_eq!(done("    a|\n", comment), "    -- a|\n");
        assert_eq!(done("^    a\n\n      b|", comment), "^    -- a\n\n    --   b|");
        assert_eq!(done("^    -- a\n    --b|", comment), "^    a\n    b|");
        assert_eq!(done("a\nb|b\nc", |t, m| shift(t, m, true)), "b|b\na\nc");
        assert_eq!(done("a\nb|b\nc", |t, m| shift(t, m, false)), "a\nc\nb|b");
        assert_eq!(done("a|", |t, m| shift(t, m, false)), "a|");
        assert_eq!(done("a|b\nc", double), "ab\na|b\nc");
        assert_eq!(done("a\nb|b\nc", strike), "a\n|c");
        assert_eq!(done("a\nb|", strike), "|a");
        assert_eq!(done("^a\n|b", strike), "|b", "a line that is only marked up to its beginning stays");
    }

    #[test]
    fn brackets_come_in_pairs() {
        let write = |t: &str, c: char| {
            let (mut text, mut mark) = read(t);
            if !typed(&mut text, &mut mark, c) {
                text.insert(mark.1, c);
                mark = (mark.1 + c.len_utf8(), mark.1 + c.len_utf8());
            }
            show(&text, mark)
        };
        assert_eq!(write("hop|", '('), "hop(|)");
        assert_eq!(write("hop(|)", ')'), "hop()|");
        assert_eq!(write("hop(|)", '"'), "hop(\"|\")");
        assert_eq!(write("\"a|\"", '"'), "\"a\"|");
        assert_eq!(write("|hop", '('), "(|hop");
        assert_eq!(write("^hop|", '('), "(^hop|)");
        assert_eq!(write("-- it|", '('), "-- it(|");
        assert_eq!(write("it|", '\''), "it'|");
        let erased = |t: &str| {
            let (mut text, mut mark) = read(t);
            erase(&mut text, &mut mark).then(|| show(&text, mark))
        };
        assert_eq!(erased("a(|)").as_deref(), Some("a|"));
        assert_eq!(erased("x\n      |a").as_deref(), Some("x\n    |a"));
        assert_eq!(erased("ab|"), None);
    }

    #[test]
    fn what_belongs_together_is_found() {
        let t = "for i = 1, 3 do if a then b(c[1]) else d() end end";
        let words = |at: usize| partners(t, &pieces(t), at).into_iter().map(|r| &t[r]).collect::<Vec<_>>();
        assert_eq!(words(1), ["for", "do", "end"]);
        assert_eq!(words(t.find("else").unwrap()), ["if", "then", "else", "end"]);
        assert_eq!(words(t.find("(c").unwrap()), ["(", ")"]);
        assert_eq!(words(5), Vec::<&str>::new());
        assert_eq!(call_at("a = world.spawn(\"x\", vec(1, 2), ", 32), Some(("world.spawn".into(), 2)));
        assert_eq!(call_at("a = vec(1, 2)", 11), Some(("vec".into(), 1)));
        assert_eq!(call_at("if (a) then x", 12), None);
        assert_eq!(finds("Hop hop", "hop", false).len(), 2);
        assert_eq!(finds("Hop hop", "hop", true), vec![4..7]);
        let t = "local speed = export(\"speed\", 3)\nfunction hop(high)\n    local at = 1\nend\nhp = 3\n";
        assert_eq!([made_at(t, "hop"), made_at(t, "speed"), made_at(t, "at"), made_at(t, "hp"), made_at(t, "high"), made_at(t, "no")], [Some(2), Some(1), Some(3), Some(5), Some(2), None]);
    }

    #[test]
    fn the_word_is_found_with_its_home() {
        assert_eq!(word_before("local a = world.sp"), "world.sp");
        assert_eq!(word_at("self:push(1)", 7), "self:push");
        assert!(quiet("x = \"ab") && !quiet("x = \"ab\" + ") && quiet("-- a") && !quiet("--[[ a ]]"));
    }

    #[test]
    fn names_nobody_made_are_noticed() {
        let known: BTreeSet<String> = ["print", "vec", "export"].map(String::from).into();
        let find = |t: &str| unknown(t, &pieces(t), &known).into_iter().map(|u| (u.name, u.like.unwrap_or_default())).collect::<Vec<_>>();
        let good = "local a: number, b = 1, 2\nfunction hop(x, y: number) z = x + y return a.b.c end\nfor i, v in t do print(i, v, z) end\nlocal t = { key = 1, a }\nlocal f = function(q) return q end\nc, d = 1, 2 print(c == d, hop, b, f)\nlocal s = export(\"size\", 1) print(size, s)";
        assert_eq!(find(good), []);
        assert_eq!(find("local player = 1\nprint(playr, player.x, qqqqqq)"), [("playr".into(), "player".into()), ("qqqqqq".into(), String::new())]);
        assert_eq!(given("door.locked = true a.b == 3 a.hp -= 1 x = a.c"), ["locked", "hp"]);
    }

    #[test]
    fn stops_stay_with_their_lines() {
        let at = |was: &str, now: &str, lines: &[u32]| {
            let mut s: Vec<Stop> = lines.iter().map(|l| Stop::at(*l)).collect();
            follow(was, now, &mut s);
            s.into_iter().map(|s| s.line).collect::<Vec<_>>()
        };
        assert_eq!(at("a\nb\nc", "a\nx\nb\nc", &[1, 2, 3]), [1, 3, 4]);
        assert_eq!(at("a\nb\nc\nd", "a\nd", &[1, 2, 3, 4]), [1, 2]);
        assert_eq!(at("a\nb\nc", "a\nbx\nc", &[2]), [2]);
        assert_eq!(at("a\nb", "a\nb\n", &[1, 2]), [1, 2]);
        assert_eq!(at("a", "x\na", &[1]), [2]);
    }
}
