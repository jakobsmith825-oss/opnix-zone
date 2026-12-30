//! Where scripts are written: colors, what fits while typing, what a word means when one points
//! at it, and what is wrong before it runs.

use super::{Desk, Space, help, theme};
use bevy_egui::egui::{self, Align2, Color32, Key as K, Modifiers as M, RichText, Stroke, TextBuffer, text::{CCursor, CCursorRange, LayoutJob, TextFormat}, vec2};
use oz_lathe::{
    book::{self, What},
    doc::Shelf,
    edit::Edit,
    script::{Said, check, facts},
};
use theme::{BAD, DIM, GO, HOT, INK};

/// The editor's state.
#[derive(Default)]
pub struct Code {
    /// The script that was last checked, and what is wrong with it.
    checked: Option<(String, Option<Said>)>,
    /// A line to go to.
    line: Option<usize>,
    /// What fits, and which is lit.
    offers: Vec<Offer>,
    at: usize,
    /// It was sent away until something else is typed.
    away: bool,
    find: String,
}

impl Code {
    /// Shows a line, counted from 1.
    pub fn go(&mut self, line: usize) {
        self.line = Some(line);
    }
}

#[derive(Clone, PartialEq)]
struct Offer {
    word: String,
    line: String,
    about: String,
}

const KEYWORDS: &[&str] = &["and", "break", "continue", "do", "else", "elseif", "end", "for", "function", "if", "in", "local", "not", "or", "repeat", "return", "then", "until", "while"];
const SIZE: f32 = 14.0;

/// The pieces of a line of Luau, each with its color.
fn pieces(text: &str) -> Vec<(std::ops::Range<usize>, Color32)> {
    let (word, note, string, number, own) = (Color32::from_rgb(255, 122, 140), Color32::from_rgb(118, 134, 120), Color32::from_rgb(170, 220, 120), Color32::from_rgb(255, 200, 110), Color32::from_rgb(110, 196, 255));
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let from = i;
        let c = b[i];
        let color = if text[i..].starts_with("--") {
            let doc = text[i..].starts_with("---");
            if text[i..].starts_with("--[[") {
                i = text[i..].find("]]").map_or(b.len(), |e| i + e + 2);
            } else {
                i = text[i..].find('\n').map_or(b.len(), |e| i + e);
            }
            if doc { Color32::from_rgb(140, 190, 150) } else { note }
        } else if c == b'"' || c == b'\'' || c == b'`' {
            i += 1;
            while i < b.len() && b[i] != c && b[i] != b'\n' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            while !text.is_char_boundary(i) {
                i += 1;
            }
            string
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.') {
                i += 1;
            }
            number
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let w = &text[from..i];
            if KEYWORDS.contains(&w) {
                word
            } else if matches!(w, "true" | "false" | "nil") {
                number
            } else if w == "self" {
                HOT
            } else if b.get(i) == Some(&b'(') {
                own
            } else {
                INK
            }
        } else {
            i += text[i..].chars().next().map_or(1, char::len_utf8);
            Color32::from_rgb(168, 178, 196)
        };
        out.push((from..i, color));
    }
    out
}

fn colored(text: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (r, c) in pieces(text) {
        job.append(&text[r], 0.0, TextFormat { font_id: theme::code(SIZE), color: c, line_height: Some(19.0), ..Default::default() });
    }
    if text.is_empty() {
        job.append("", 0.0, TextFormat { font_id: theme::code(SIZE), ..Default::default() });
    }
    job.wrap.max_width = f32::INFINITY;
    job
}

/// Whether what follows this line stands further in.
fn opens(line: &str) -> bool {
    let end = line.trim();
    end.ends_with("then") || end.ends_with(" do") || end == "do" || end.ends_with("else") || end.ends_with('{') || end.starts_with("function ") && !end.ends_with(" end") || end.contains("function(") && end.ends_with(')') || end.starts_with("local function")
}

/// Whether this line closes what stands above it.
fn closes(line: &str) -> bool {
    let line = line.trim_start();
    let word = line.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
    matches!(word, "end" | "else" | "elseif" | "until") || line.starts_with('}')
}

/// Enter was pressed after this text: how many letters its last line has to go back, when it
/// closes a block, and what the new line begins with.
fn lead(before: &str) -> (usize, String) {
    const STEP: usize = 4;
    let pad = |l: &str| l.chars().take_while(|c| *c == ' ' || *c == '\t').count();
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

/// Puts the line before `at` and the new one that begins there in their places. Returns where the
/// new line stops now, and how many letters the cursor moves.
fn enter(text: &mut String, at: usize) -> (usize, isize) {
    let (gone, deeper) = lead(&text[..at - 1]);
    let start = text[..at - 1].rfind('\n').map_or(0, |i| i + 1);
    text.insert_str(at, &deeper);
    text.replace_range(start..start + gone, "");
    (at - gone + deeper.len(), deeper.len() as isize - gone as isize)
}

fn byte(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |c| c.0)
}
/// The word up to a place, with what stands before its dot.
fn word_before(text: &str) -> &str {
    let from = text.char_indices().rev().find(|(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':'))).map_or(0, |(i, c)| i + c.len_utf8());
    &text[from..]
}
/// The whole word around a place, with its home.
fn word_at(text: &str, at: usize) -> &str {
    let to = text[at..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(text.len(), |e| at + e);
    word_before(&text[..to])
}
/// Whether a place lies in words or in a remark.
fn quiet(before: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or("");
    line.contains("--") || line.matches('"').count() % 2 == 1
}

impl Desk {
    /// Everything that could stand here.
    fn offers(&self, text: &str, word: &str) -> Vec<Offer> {
        let mut out: Vec<Offer> = Vec::new();
        let mut put = |word: &str, line: &str, about: &str| {
            if !out.iter().any(|o| o.word == word) {
                out.push(Offer { word: word.into(), line: line.into(), about: about.into() });
            }
        };
        let (home, start) = match word.rfind(['.', ':']) { Some(i) => (Some(&word[..i]), &word[i + 1..]), None => (None, word) };
        let low = start.to_lowercase();
        let fits = |n: &str| n.to_lowercase().starts_with(&low) && n != start;
        let all = book::entries();
        match home {
            Some(h) if book::libraries().contains(&h) => {
                for e in all.iter().filter(|e| e.home == h && matches!(e.what, What::Function | What::Luau) && fits(&e.name)) {
                    put(&e.name, &e.line, &e.about);
                }
            }
            Some(h) => {
                let method = word.contains(':');
                // Whose are we asking? `self` is known, `player` says it, the rest may be any node.
                let last = h.rsplit(['.', ':']).next().unwrap_or(h);
                let kinds: Vec<&str> = if last == "self" { self.runners(self.opened(Shelf::Scripts).as_deref().unwrap_or("")) } else { Vec::new() };
                let player = last.to_lowercase().contains("player") || last == "p";
                let mine = |home: &str| if player { home == "Player" } else { home == "Node" || home == "vector" || if kinds.is_empty() { home != "Player" } else { kinds.contains(&home) } };
                // (What is its own comes before what everybody has.)
                let mut found: Vec<_> = all.iter().filter(|e| fits(&e.name) && mine(&e.home) && if method { e.what == What::Function && e.line.contains(':') && !book::libraries().contains(&e.home.as_str()) } else { matches!(e.what, What::Property | What::Field) }).collect();
                found.sort_by_key(|e| (!kinds.contains(&e.home.as_str()), e.home == "vector"));
                if !method && !player {
                    for f in self.project.scripts.values().flat_map(|s| facts(s).exports).filter(|f| fits(&f.name)) {
                        put(&f.name, &format!("{}: {}", f.name, f.sort.word()), &f.about);
                    }
                }
                for e in found {
                    put(&e.name, &e.line, &e.about);
                }
                if method {
                    for f in self.project.scripts.values().flat_map(|s| facts(s).functions).filter(|f| fits(&f.0)) {
                        put(&f.0, &format!("{}:{}({})", last, f.0, f.1), &f.2);
                    }
                }
            }
            None if !start.is_empty() => {
                for w in KEYWORDS.iter().filter(|w| fits(w)) {
                    put(w, w, "");
                }
                for l in book::libraries().into_iter().filter(|l| fits(l)) {
                    put(l, &format!("{l}."), "");
                }
                for e in all.iter().filter(|e| e.home.is_empty() && matches!(e.what, What::Function | What::Luau) && fits(&e.name)) {
                    put(&e.name, &e.line, &e.about);
                }
                // Words of this script.
                let mut words: Vec<&str> = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| w.len() > 2 && fits(w) && !w.starts_with(|c: char| c.is_ascii_digit())).collect();
                words.sort();
                words.dedup();
                for w in words {
                    put(w, w, "");
                }
            }
            None => {}
        }
        out.truncate(60);
        out
    }
    /// The hooks and signals a script could have a function for.
    fn hooks(&self, script: &str, start: &str) -> Vec<Offer> {
        let kinds = self.runners(script);
        book::entries().iter().filter(|e| e.what == What::Hook || e.what == What::Signal && kinds.contains(&e.home.as_str())).filter(|e| e.name.starts_with(start) && e.name != start).map(|e| Offer { word: e.line.trim_start_matches("function ").to_string(), line: e.line.clone(), about: e.about.clone() }).collect()
    }
    /// The kinds of node that run this script.
    fn runners(&self, script: &str) -> Vec<&'static str> {
        let mut out: Vec<&str> = self.project.scenes.values().flat_map(|s| &s.nodes).filter(|n| n.script == script).map(|n| n.kind.facts().name).collect();
        out.sort();
        out.dedup();
        out
    }

    pub(super) fn code_space(&mut self, ui: &mut egui::Ui) {
        let Some(name) = self.opened(Shelf::Scripts) else {
            egui::CentralPanel::default().show(ui, |ui| super::empty(ui, "NO SCRIPT IS OPEN. + NEW MAKES ONE."));
            return;
        };
        let was = self.project.scripts.get(&name).cloned().unwrap_or_default();
        let mut text = was.clone();
        if self.code.checked.as_ref().is_none_or(|c| c.0 != text) {
            self.code.checked = Some((text.clone(), check(&name, &text)));
        }
        let wrong = self.code.checked.as_ref().and_then(|c| c.1.clone());
        let facts = facts(&text);
        // Its functions, to jump to; and what was found wrong.
        egui::Panel::top("codebar").frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(6, 3))).show(ui, |ui| {
            ui.horizontal(|ui| {
                theme::head(ui, &format!("{name}.luau"));
                let users = self.runners(&name);
                ui.label(theme::dim(if users.is_empty() { "NO NODE RUNS IT YET".into() } else { format!("RUNS ON: {}", users.join(", ")) }));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let find = ui.add(egui::TextEdit::singleline(&mut self.code.find).hint_text("FIND").desired_width(110.0));
                    if find.lost_focus() && ui.input(|i| i.key_pressed(K::Enter)) && !self.code.find.is_empty() {
                        self.code.line = text.lines().position(|l| l.to_lowercase().contains(&self.code.find.to_lowercase())).map(|l| l + 1);
                    }
                    ui.menu_button("FUNCTIONS", |ui| {
                        for (f, args, about, line) in &facts.functions {
                            if ui.button(format!("{f}({args})")).on_hover_text(about).clicked() {
                                self.code.line = Some(*line);
                            }
                        }
                    });
                });
            });
        });
        egui::Panel::bottom("meaning").resizable(false).exact_size(74.0).frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(8, 5))).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if let Some(w) = &wrong {
                    let at = w.place.as_ref().map_or(String::new(), |p| format!("LINE {}: ", p.1));
                    if ui.link(RichText::new(format!("{at}{}", w.text)).color(BAD).font(theme::code(12.0))).clicked() {
                        self.code.line = w.place.as_ref().map(|p| p.1 as usize);
                    }
                }
                let word: Option<String> = ui.data(|d| d.get_temp("word".into()));
                if let Some(e) = word.as_deref().and_then(|w| book::find(w).into_iter().next()) {
                    help::entry(ui, e);
                } else if wrong.is_none() {
                    ui.label(theme::dim("Put the cursor on a word to see what it does. F1 opens its page."));
                }
            });
        });
        let id = egui::Id::new(("code", &name));
        // What is offered takes these keys before the text sees them.
        let mut take = None;
        if !self.code.offers.is_empty() && ui.ctx().memory(|m| m.has_focus(id)) {
            let hit = |k| ui.input_mut(|i| i.consume_key(M::NONE, k));
            let many = self.code.offers.len();
            if hit(K::ArrowDown) {
                self.code.at = (self.code.at + 1) % many;
            }
            if hit(K::ArrowUp) {
                self.code.at = (self.code.at + many - 1) % many;
            }
            if hit(K::Tab) || hit(K::Enter) {
                take = self.code.offers.get(self.code.at).cloned();
            }
            if hit(K::Escape) {
                self.code.offers.clear();
                self.code.away = true;
            }
        }
        if ui.input_mut(|i| i.consume_key(M::COMMAND, K::Space)) {
            self.code.away = false;
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::WELL)).show(ui, |ui| {
            let go = self.code.line.take();
            let mut area = egui::ScrollArea::both().auto_shrink(false).id_salt(&name);
            if let Some(l) = go {
                area = area.vertical_scroll_offset((l as f32 * 19.0 - 160.0).max(0.0));
            }
            let clip = ui.available_rect_before_wrap();
            area.show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    const GUTTER: f32 = 46.0;
                    let (gutter, _) = ui.allocate_exact_size(vec2(GUTTER, 19.0), egui::Sense::hover());
                    let mut layout = |ui: &egui::Ui, t: &dyn TextBuffer, _: f32| ui.fonts_mut(|f| f.layout_job(colored(t.as_str())));
                    let out = egui::TextEdit::multiline(&mut text).id(id).code_editor().frame(egui::Frame::NONE).margin(egui::Margin::symmetric(4, 6)).desired_width(f32::INFINITY).desired_rows(((clip.height() - 20.0) / 19.0) as usize).layouter(&mut layout).show(ui);
                    let r = &out.response.response;
                    if let Some(l) = go {
                        let at: usize = text.lines().take(l.saturating_sub(1)).map(|l| l.chars().count() + 1).sum();
                        let mut s = out.state.clone();
                        s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                        s.store(ui.ctx(), id);
                        r.request_focus();
                    }
                    // Numbers, and the line that is wrong.
                    let top = out.galley_pos.y;
                    let bad = wrong.as_ref().and_then(|w| w.place.as_ref()).map(|p| p.1 as usize);
                    let failed: Vec<usize> = self.log.iter().filter(|l| l.wrong).filter_map(|l| l.place.as_ref()).filter(|p| p.0 == name).map(|p| p.1 as usize).collect();
                    let cursor = out.cursor_range.map(|c| c.primary.index);
                    let now = cursor.map(|c| text.chars().take(c.into()).filter(|c| *c == '\n').count() + 1);
                    let painter = ui.painter();
                    for l in 1..=text.lines().count().max(1) + text.ends_with('\n') as usize {
                        let y = top + (l as f32 - 0.5) * 19.0;
                        if y < clip.top() - 20.0 || y > clip.bottom() + 20.0 {
                            continue;
                        }
                        let wrong = bad == Some(l) || failed.contains(&l);
                        if wrong {
                            painter.rect_filled(egui::Rect::from_min_size(egui::pos2(clip.left(), y - 9.5), vec2(clip.width(), 19.0)), 0.0, BAD.gamma_multiply(0.14));
                        }
                        painter.text(egui::pos2(gutter.right() - 10.0, y), Align2::RIGHT_CENTER, l, theme::code(11.5), if wrong { BAD } else if now == Some(l) { HOT } else { Color32::from_rgb(78, 86, 102) });
                    }
                    let Some(c) = cursor else { return };
                    let mut at = byte(&text, c.into());
                    ui.data_mut(|d| d.insert_temp("word".into(), word_at(&text, at).to_string()));
                    if ui.input_mut(|i| i.consume_key(M::NONE, K::F1)) {
                        self.help.open(word_at(&text, at));
                        self.space = Space::Help;
                    }
                    // A new line begins where the last one did, and further in after what opens a block.
                    if text != was && text.len() == was.len() + 1 && text[..at].ends_with('\n') && take.is_none() {
                        let step;
                        (at, step) = enter(&mut text, at);
                        let mut s = out.state.clone();
                        s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(usize::from(c).saturating_add_signed(step)))));
                        s.store(ui.ctx(), id);
                    }
                    if text != was {
                        self.code.away = false;
                    }
                    let before = text[..at].to_string();
                    let word = word_before(&before);
                    if let Some(o) = take {
                        let start = word.rfind(['.', ':']).map_or(word, |i| &word[i + 1..]);
                        let hook = o.line.starts_with("function ");
                        let (mut put, mut back) = (o.word.clone(), 0);
                        if hook {
                            put.push_str("\n    \nend");
                            back = 4;
                        } else if o.line.contains('(') {
                            put.push_str("()");
                            back = usize::from(!o.line.contains("()"));
                        }
                        text.replace_range(at - start.len()..at, &put);
                        let mut s = out.state.clone();
                        s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(usize::from(c) - start.chars().count() + put.chars().count() - back))));
                        s.store(ui.ctx(), id);
                        self.code.offers.clear();
                        self.code.away = true;
                        return;
                    }
                    let in_line = before.rsplit('\n').next().unwrap_or("");
                    let offers = if self.code.away || !r.has_focus() || quiet(&before) || out.cursor_range.is_some_and(|c| !c.is_empty()) {
                        Vec::new()
                    } else if let Some(start) = in_line.strip_prefix("function ") {
                        self.hooks(&name, start)
                    } else {
                        self.offers(&text, word)
                    };
                    if offers != self.code.offers {
                        self.code.at = 0;
                        self.code.offers = offers;
                    }
                    if self.code.offers.is_empty() {
                        return;
                    }
                    let spot = out.galley.pos_from_cursor(CCursor::new(c)).translate(out.galley_pos.to_vec2());
                    self.offered(ui.ctx(), spot, clip);
                });
            });
        });
        if text != was {
            self.edit(vec![Edit::Thing { shelf: Shelf::Scripts, name, text: Some(text) }]);
        }
    }

    /// The list of what fits, and what the lit one does.
    fn offered(&self, ctx: &egui::Context, spot: egui::Rect, clip: egui::Rect) {
        const SEEN: usize = 9;
        let up = spot.bottom() + 230.0 > clip.bottom();
        let (pivot, at) = if up { (Align2::LEFT_BOTTOM, spot.left_top()) } else { (Align2::LEFT_TOP, spot.left_bottom() + vec2(0.0, 2.0)) };
        egui::Area::new("offers".into()).order(egui::Order::Foreground).pivot(pivot).fixed_pos(at).interactable(false).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(4).show(ui, |ui| {
                ui.set_width(430.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                let from = self.code.at.saturating_sub(SEEN - 1);
                for (i, o) in self.code.offers.iter().enumerate().skip(from).take(SEEN) {
                    let on = i == self.code.at;
                    let (rect, _) = ui.allocate_exact_size(vec2(430.0, 18.0), egui::Sense::hover());
                    if on {
                        ui.painter().rect_filled(rect, 3.0, ui.visuals().selection.bg_fill);
                    }
                    let name = o.word.split('(').next().unwrap_or("");
                    let end = ui.painter().text(rect.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, name, theme::code(12.5), if on { HOT } else { INK }).right();
                    let brief = o.about.lines().next().unwrap_or("");
                    ui.painter().with_clip_rect(rect).text(egui::pos2(end.max(rect.left() + 120.0) + 10.0, rect.center().y), Align2::LEFT_CENTER, brief, egui::FontId::proportional(11.0), DIM);
                }
                if let Some(o) = self.code.offers.get(self.code.at) {
                    ui.add_space(3.0);
                    ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, theme::PLATE));
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(&o.line).font(theme::code(12.0)).color(GO)).wrap());
                    if !o.about.is_empty() {
                        ui.add(egui::Label::new(RichText::new(&o.about).size(12.0)).wrap());
                    }
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What stands there when somebody types this, line for line.
    fn typed(lines: &[&str]) -> String {
        let mut text = String::new();
        for l in lines {
            text.push_str(l);
            text.push('\n');
            let at = text.len();
            let (now, step) = enter(&mut text, at);
            assert_eq!((now, at.saturating_add_signed(step)), (text.len(), text.len()), "the cursor is at the end again");
        }
        text
    }

    #[test]
    fn lines_find_their_own_place() {
        let t = typed(&["function start()", "for i = 1, 3 do", "if i > 2 then", "hop()", "else", "ending = 1", "end", "end", "local t = {", "a = 1", "}", "end"]);
        assert_eq!(t, "function start()\n    for i = 1, 3 do\n        if i > 2 then\n            hop()\n        else\n            ending = 1\n        end\n    end\n    local t = {\n        a = 1\n    }\nend\n");
        assert_eq!(typed(&["while true do", "end"]), "while true do\nend\n");
    }

    #[test]
    fn colors_lose_no_letter() {
        for t in ["local x = \"ö…\" -- ü\nif a then b() end", "\"open", "--[[ a\nb ]] x", "'\\", "x = `a{b}`"] {
            let all: String = pieces(t).into_iter().map(|(r, _)| &t[r]).collect();
            assert_eq!(all, t);
        }
    }

    #[test]
    fn the_word_is_found_with_its_home() {
        assert_eq!(word_before("local a = world.sp"), "world.sp");
        assert_eq!(word_at("self:push(1)", 7), "self:push");
        assert!(quiet("x = \"ab") && !quiet("x = \"ab\" + "));
    }
}
