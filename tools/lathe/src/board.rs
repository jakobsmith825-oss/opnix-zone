//! What lies flat over the picture: labels, bars, plates, pictures and things to choose from.

use oz_arcade::{hud::At, prelude::*};
use oz_lathe::{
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
fn share(at: At) -> Vec2 {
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

/// Whether the node is hidden, itself or with something it stands in; or is another player's.
fn shown(stage: &Stage, l: &Live, me: u8) -> bool {
    if l.owner.is_some_and(|o| o != me) {
        return false;
    }
    let mut at = Some(l);
    while let Some(l) = at {
        if l.node.hidden {
            return false;
        }
        at = stage.lives.get(&l.node.parent);
    }
    true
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
pub fn show(stage: &Stage, me: u8, hud: &mut Hud, keys: Keys) {
    // (Plates first: what is asked for later lies on top.)
    let asked = open(stage, me).is_some();
    for pass in 0..2 {
        // (Something to choose from hangs low mostly: words that hang there too wait for it.)
        for l in stage.lives.values().filter(|l| !(asked && hangs(&l.node) == At::Bottom) && l.node.kind.flat() && (l.node.kind == Kind::Panel) == (pass == 0)) {
            if shown(stage, l, me) {
                node(stage, l, hud, keys);
            }
        }
    }
}

fn node(stage: &Stage, l: &Live, hud: &mut Hud, keys: Keys) {
    let n = &l.node;
    let at = hangs(n);
    let off = n.vec("offset").truncate();
    // What has a size hangs by the same corner of itself.
    let corner = |size: Vec2| off - size * share(at);
    match n.kind {
        Kind::Label => {
            // Before the first step nobody has said yet what stands for its variables.
            if l.shown.is_none() && n.word("text").contains('{') {
                return;
            }
            let text = keyed(l.shown.as_deref().unwrap_or_else(|| n.word("text")), keys);
            let tall = n.number("tall");
            for (i, line) in text.lines().enumerate() {
                hud.write(at, off + Vec2::Y * (i as f32 * tall * 1.25), tall, light(n.vec("color")), n.number("cover"), line, n.on("loud"));
            }
        }
        Kind::Bar => {
            let full = l.shown.as_ref().and_then(|s| s.parse().ok()).unwrap_or_else(|| n.number("full"));
            let size = n.vec("measure").truncate();
            hud.bar(at, corner(size), size, full / n.number("most").max(1e-6), light(n.vec("color")));
        }
        Kind::Panel => {
            let size = n.vec("measure").truncate();
            hud.plate(at, corner(size), size, light(n.vec("color")), n.number("cover"), n.number("round"));
        }
        Kind::Picture => {
            let Some(s) = stage.project.sprites.get(&n.text("sprite")) else { return };
            let (w, h) = s.size();
            let k = n.number("scale");
            let times = l.shown.as_ref().and_then(|s| s.parse::<f32>().ok()).unwrap_or_else(|| n.text("times").parse().unwrap_or(1.0)).clamp(0.0, 40.0) as usize;
            let frame = s.frame(&n.text("clip"), l.clock);
            let each = (w as f32 + 1.0) * k;
            let from = corner(Vec2::new(each * times as f32, h as f32 * k));
            for t in 0..times {
                for y in 0..h {
                    let mut x = 0;
                    while x < w {
                        let ink = s.ink(frame, x, y);
                        let long = (x..w).take_while(|x| s.ink(frame, *x, y) == ink).count();
                        if let Some(c) = ink.and_then(|i| s.inks.get(i)) {
                            // (A hair larger, or the background shows between the rows.)
                            hud.plate(at, from + Vec2::new(t as f32 * each + x as f32 * k, y as f32 * k), Vec2::new(long as f32 * k, k) + 0.4, light(*c), 1.0, 0.0);
                        }
                        x += long;
                    }
                }
            }
        }
        _ => {}
    }
}

/// A list to choose from that is open for this player: its node and what there is.
pub fn open(stage: &Stage, me: u8) -> Option<(Id, Vec<String>)> {
    let (id, l) = stage.lives.iter().find(|(_, l)| l.node.kind == Kind::Choices && l.node.on("open") && shown(stage, l, me))?;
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
