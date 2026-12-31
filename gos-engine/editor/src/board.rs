//! What lies flat over the picture: where things hang, names of keys in words, and lists to
//! choose from. The rest is in [`crate::widgets`].

use crate::widgets::{self, Eyes, Hand};
use oz_arcade::{hud::At, prelude::*};
use gos_core::{
    kinds::Kind,
    scene::{Id, Node},
    stage::{Live, Stage},
    value::light,
};

/// How tall a line of choices is, and the box around them, in the units of the screen.
const ROW: f32 = 40.0;
const EDGE: f32 = 26.0;
/// How tall a line of words above them is, and how many letters it may have.
const LINE: f32 = 28.0;
const MOST_LETTERS: usize = 62;

/// Where a node hangs, by the name of its anchor.
pub fn hangs(n: &Node) -> At {
    match n.text("anchor").as_str() {
        "top" => At::Top,
        "top right" => At::TopRight,
        "left" => At::Left,
        "middle" => At::Middle,
        "right" => At::Right,
        "bottom left" => At::BottomLeft,
        "bottom" => At::Bottom,
        "bottom right" => At::BottomRight,
        _ => At::TopLeft,
    }
}
/// Where a part of the screen is on it, 0 to 1 each way.
pub fn share(at: At) -> Vec2 {
    let (x, y) = match at {
        At::TopLeft => (0.0, 0.0),
        At::Top => (0.5, 0.0),
        At::TopRight => (1.0, 0.0),
        At::Left => (0.0, 0.5),
        At::Middle => (0.5, 0.5),
        At::Right => (1.0, 0.5),
        At::BottomLeft => (0.0, 1.0),
        At::Bottom => (0.5, 1.0),
        At::BottomRight => (1.0, 1.0),
        At::Share(v) => return v,
    };
    Vec2::new(x, y)
}

/// Whether it is there for this player: not hidden, itself or with something it stands in, and
/// not another player's.
fn shown(stage: &Stage, id: Id, l: &Live, me: u8) -> bool {
    l.owner.is_none_or(|o| o == me) && stage.seen(id)
}

/// The name of a key or a button, by the action it is for.
pub type Keys<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Words with `[jump]` in them become words with the name of the key.
pub fn keyed(text: &str, keys: Keys) -> String {
    let mut out = String::new();
    let mut left = text;
    while let Some(i) = left.find('[') {
        let Some(end) = left[i..].find(']') else { break };
        out.push_str(&left[..i]);
        let word = &left[i + 1..i + end];
        out.push_str(&keys(word).unwrap_or_else(|| format!("[{word}]")));
        left = &left[i + end + 1..];
    }
    out + left
}

/// Words in lines of at most so many letters.
fn folded(text: &str, most: usize) -> Vec<String> {
    let mut out = Vec::new();
    for part in text.lines() {
        let mut line = String::new();
        for w in part.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > most {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
        out.push(line);
    }
    out
}

/// Everything flat, for this player.
pub fn show(stage: &Stage, me: u8, hand: &Hand, hud: &mut Hud, keys: Keys) {
    // (Something to choose from hangs low mostly: words that hang there too wait for it.)
    let asked = open(stage, me).is_some();
    widgets::show(stage, Eyes::Player(me), Some(hand), hud, keys, |p| asked && p.at == At::Bottom);
}

/// A list to choose from that is open for this player: its node and what there is.
pub fn open(stage: &Stage, me: u8) -> Option<(Id, Vec<String>)> {
    let (id, l) = stage.lives.iter().find(|(id, l)| l.node.kind == Kind::Choices && l.node.on("open") && shown(stage, **id, l, me))?;
    Some((*id, l.node.text("items").split('|').map(|s| s.trim().to_string()).collect()))
}

/// Draws the list, and says over which entry the mouse is. `mouse` counts in the screen's units.
pub fn choices(stage: &Stage, id: Id, items: &[String], cursor: usize, mouse: Option<Vec2>, hud: &mut Hud) -> Option<usize> {
    let n = &stage.lives.get(&id)?.node;
    let title = n.text("title");
    let accent = light(n.vec("color"));
    let words = folded(n.word("words"), MOST_LETTERS);
    let long = items.iter().map(String::len).max().unwrap_or(4).max(title.len() * 5 / 4).max(words.iter().map(String::len).max().unwrap_or(0)) as f32;
    let above = if title.is_empty() { 0.0 } else { ROW * 1.3 };
    let head = above + if n.word("words").is_empty() { 0.0 } else { words.len() as f32 * LINE + EDGE * 0.6 };
    let size = Vec2::new(long * 13.0 + EDGE * 4.0, items.len() as f32 * ROW + EDGE * 2.0 + head);
    let at = hangs(n);
    let corner = n.vec("offset").truncate() - size * share(at);
    hud.plate(at, corner, size, Vec3::new(0.012, 0.016, 0.03), 0.88, 14.0);
    if !title.is_empty() {
        hud.write(At::Share(share(at)), pin(hud, corner + Vec2::new(size.x * 0.5, EDGE + ROW * 0.4)), 26.0, accent, 1.0, title, true);
    }
    if !n.word("words").is_empty() {
        for (i, line) in words.iter().enumerate() {
            hud.write(At::Share(share(at)), pin(hud, corner + Vec2::new(size.x * 0.5, EDGE + above + (i as f32 + 0.3) * LINE)), 20.0, Vec3::new(0.78, 0.82, 0.9), 1.0, line.as_str(), false);
        }
    }
    let mut over = None;
    for (i, item) in items.iter().enumerate() {
        let from = corner + Vec2::new(EDGE, EDGE + head + i as f32 * ROW);
        let row = Vec2::new(size.x - EDGE * 2.0, ROW - 5.0);
        if mouse.is_some_and(|m| hud.over(at, from, row, m)) {
            over = Some(i);
        }
        let on = i == cursor;
        if on {
            hud.plate(at, from, row, accent, 0.95, 7.0);
        }
        hud.write(At::Share(share(at)), pin(hud, from + row * 0.5), 20.0, if on { Vec3::splat(0.01) } else { Vec3::ONE }, 1.0, item.as_str(), false);
    }
    over
}

/// Words in the middle of something: hung from a share of the screen they lean both ways, but do
/// not grow by themselves.
fn pin(hud: &Hud, off: Vec2) -> Vec2 {
    off * hud.grow()
}
