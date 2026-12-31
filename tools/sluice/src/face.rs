//! Sluice's lettering and its small pictures, drawn as strokes in code: round ends, small
//! letters as well as capitals, and the accents of most of Europe. Anything else (other
//! scripts, emoji) comes from the fonts of the system.

use bevy::{prelude::*, text::GenericFontFamily};
use oz_core::{letters::{ACCENTS, LETTERS, Path, mark, outline, read}, ttf::{self, Glyph}};

/// The small pictures, as characters of their own.
pub mod icon {
    pub const DOWN: char = '\u{E000}';
    pub const UP: char = '\u{E001}';
    pub const COPY: char = '\u{E002}';
    pub const LOCK: char = '\u{E003}';
    pub const UNLOCK: char = '\u{E004}';
    pub const FOLDER: char = '\u{E005}';
    pub const FILE: char = '\u{E006}';
    pub const PICTURE: char = '\u{E007}';
    pub const MUSIC: char = '\u{E008}';
    pub const FILM: char = '\u{E009}';
    pub const BOX: char = '\u{E00A}';
    pub const CODE: char = '\u{E00B}';
    pub const APP: char = '\u{E00C}';
    pub const PLAY: char = '\u{E00D}';
    pub const PAUSE: char = '\u{E00E}';
    pub const CLOSE: char = '\u{E00F}';
    pub const CHECK: char = '\u{E010}';
    pub const HEART: char = '\u{E011}';
    pub const LOVED: char = '\u{E012}';
    pub const SEARCH: char = '\u{E013}';
    pub const TUNE: char = '\u{E014}';
    pub const PERSON: char = '\u{E015}';
    pub const CHAT: char = '\u{E016}';
    pub const SEND: char = '\u{E017}';
    pub const PLUS: char = '\u{E018}';
    pub const BACK: char = '\u{E019}';
    pub const BELL: char = '\u{E01A}';
    pub const LINK: char = '\u{E01B}';
    pub const AGAIN: char = '\u{E01C}';
    pub const SORT: char = '\u{E01D}';
    pub const NEAR: char = '\u{E01E}';
    pub const CLOCK: char = '\u{E01F}';
    pub const MORE: char = '\u{E020}';
    pub const TRASH: char = '\u{E021}';
    pub const PEN: char = '\u{E022}';
    pub const NEXT: char = '\u{E023}';
    pub const OPEN: char = '\u{E024}';
    pub const TEXT: char = '\u{E025}';
    pub const LESS: char = '\u{E026}';
    pub const ERASE: char = '\u{E027}';
}

const ICONS: &[(char, &str)] = &[
    (icon::DOWN, "320,640 320,190 / 130,370 320,180 510,370 / 50,0 590,0"),
    (icon::UP, "320,190 320,640 / 130,450 320,640 510,450 / 50,0 590,0"),
    (icon::COPY, "&190,-10,610,440,70 / 90,200 @90,270,70,70,270,180 20,570 @90,570,70,70,180,90 370,640 @370,570,70,70,90,0 440,560"),
    (icon::LOCK, "&70,-10,570,370,70 / 165,370 165,480 @320,480,155,155,180,0 475,370 / !320,180,45"),
    (icon::UNLOCK, "&70,-10,570,370,70 / 165,370 165,480 @320,480,155,155,180,25 / !320,180,45"),
    (icon::FOLDER, "20,520 20,90 @90,90,70,70,180,270 550,20 @550,90,70,70,270,360 620,410 @550,410,70,70,0,90 330,480 250,590 90,590 @90,520,70,70,90,180 20,400"),
    (icon::FILE, "370,640 170,640 @170,570,70,70,90,180 100,60 @170,60,70,70,180,270 470,-10 @470,60,70,70,270,360 540,470 370,640 370,470 540,470"),
    (icon::PICTURE, "&20,50,620,590,80 / 40,150 210,330 330,210 430,310 600,150 / !440,450,52"),
    (icon::MUSIC, "220,100 220,590 560,640 560,150 / !135,95,85 / !475,145,85"),
    (icon::FILM, "&20,50,620,590,80 / #250,190 250,450 460,320"),
    (icon::BOX, "60,430 60,60 @120,60,60,60,180,270 520,0 @520,60,60,60,270,360 580,430 / 10,440 630,440 630,610 10,610 10,440 / 250,270 390,270"),
    (icon::CODE, "190,520 10,320 190,120 / 450,520 630,320 450,120 / 380,600 260,40"),
    (icon::APP, "&20,50,620,590,80 / 150,430 260,320 150,210 / 330,200 480,200"),
    (icon::PLAY, "#150,60 150,580 570,320"),
    (icon::PAUSE, "200,90 200,550 / 440,90 440,550"),
    (icon::CLOSE, "110,110 530,530 / 110,530 530,110"),
    (icon::CHECK, "50,310 240,110 590,530"),
    (icon::HEART, "320,30 62,318 @176,432,161,161,225,32 320,518 @464,432,161,161,148,-45 320,30"),
    (icon::LOVED, "#320,30 62,318 @176,432,161,161,225,32 320,518 @464,432,161,161,148,-45 320,30"),
    (icon::SEARCH, "@265,375,225,225,0,360 / 430,210 610,30"),
    (icon::TUNE, "40,530 600,530 / 40,320 600,320 / 40,110 600,110 / !210,530,85 / !440,320,85 / !250,110,85"),
    (icon::PERSON, "@320,470,155,155,0,360 / 50,-10 @320,-10,270,250,180,0"),
    (icon::CHAT, "&20,150,620,620,110 / #150,170 150,0 330,170"),
    (icon::SEND, "20,340 620,610 390,10 290,270 20,340 / 290,270 610,600"),
    (icon::PLUS, "320,70 320,570 / 70,320 570,320"),
    (icon::BACK, "610,320 40,320 / 270,550 40,320 270,90"),
    (icon::BELL, "50,130 590,130 / 90,130 140,240 140,390 @320,390,180,210,180,0 500,240 550,130 / 250,0 390,0"),
    (icon::LINK, "260,450 160,450 @160,320,130,130,90,270 260,190 / 380,450 480,450 @480,320,130,130,90,-90 380,190 / 220,320 420,320"),
    (icon::AGAIN, "@320,310,260,260,45,345 / 505,640 505,490 350,490"),
    (icon::SORT, "170,610 170,40 / 30,180 170,40 310,180 / 400,560 630,560 / 400,330 560,330 / 400,100 490,100"),
    (icon::NEAR, "!320,70,60 / @320,70,230,230,38,142 / @320,70,430,430,42,138"),
    (icon::CLOCK, "@320,320,300,300,0,360 / 320,490 320,320 430,250"),
    (icon::MORE, "!110,320,62 / !320,320,62 / !530,320,62"),
    (icon::TRASH, "50,520 590,520 / 230,520 230,640 410,640 410,520 / 120,520 160,0 480,0 520,520"),
    (icon::PEN, "50,20 90,190 480,580 600,460 210,70 50,20"),
    (icon::NEXT, "220,560 460,320 220,80"),
    (icon::OPEN, "280,570 60,570 60,10 610,10 610,230 / 380,630 620,630 620,390 / 610,620 300,310"),
    (icon::TEXT, "60,560 580,560 / 60,390 580,390 / 60,220 580,220 / 60,50 370,50"),
    (icon::LESS, "70,320 570,320"),
    (icon::ERASE, "200,560 610,560 610,80 200,80 10,320 200,560 / 290,410 450,240 / 450,410 290,240"),
];

/// How wide a text is, for its size, near enough to cut it to fit. (What is not ours is taken to
/// be as wide as it is high.)
pub fn width(text: &str, size: f32, bold: bool) -> f32 {
    static WIDE: std::sync::OnceLock<std::collections::HashMap<char, f32>> = std::sync::OnceLock::new();
    let wide = WIDE.get_or_init(|| {
        let plain = LETTERS.iter().map(|(c, text)| {
            let (low, high) = read(text).iter().flat_map(|p| p.points.iter()).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
            (*c, if c.is_ascii_digit() { 430.0 } else { high - low })
        });
        let plain: std::collections::HashMap<char, f32> = plain.collect();
        let marked: Vec<(char, f32)> = ACCENTS.iter().flat_map(|(all, on, _)| all.chars().zip(on.chars())).filter_map(|(c, base)| Some((c, *plain.get(&base)?))).collect();
        plain.into_iter().chain(marked).collect()
    });
    let extra = if bold { 104.0 } else { 77.0 } + 84.0;
    text.chars().map(|c| if c == ' ' { 270.0 } else { wide.get(&c).map_or(1_000.0, |w| w + extra) }).sum::<f32>() * size / 1000.0
}

/// The text, or its beginning and end with dots between, so that it fits. Endings stay: they say
/// what a file is.
pub fn fit(text: &str, size: f32, bold: bool, most: f32) -> String {
    if width(text, size, bold) <= most {
        return text.into();
    }
    let all: Vec<char> = text.chars().collect();
    let tail = 9.min(all.len() / 3);
    let end: String = all[all.len() - tail..].iter().collect();
    let room = most - width(&end, size, bold) - width("…", size, bold);
    let mut used = 0.0;
    let start: String = all[..all.len() - tail].iter().take_while(|c| {
        used += width(c.encode_utf8(&mut [0; 4]), size, bold);
        used <= room
    }).collect();
    format!("{}…{end}", start.trim_end())
}

/// `weight` is the width of the strokes, in thousandths of the size of the text.
fn build(family: &str, weight: f32) -> Vec<u8> {
    const SIDE: f32 = 42.0;
    let half = weight * 0.5;
    let mut glyphs = vec![Glyph { advance: 500, contours: outline(&read("&60,0,440,640,60"), 24.0, Vec2::Y * 24.0) }, Glyph { advance: 270, contours: vec![] }];
    let mut map = vec![(b' ' as u16, 1), (0xA0, 1), (0x202F, 1)];
    let mut add = |ch: char, paths: &[Path], digit: bool| {
        let all = || paths.iter().flat_map(|p| p.points.iter());
        let (low, high) = all().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
        if low > high {
            return;
        }
        // (Digits are all as wide as each other, so running numbers stand still.)
        let (shift, wide) = if digit { ((430.0 - high - low) * 0.5, 430.0) } else { (-low, high - low) };
        let id = glyphs.len() as u16;
        glyphs.push(Glyph { advance: (wide + weight + SIDE * 2.0) as u16, contours: outline(paths, half, Vec2::new(shift + half + SIDE, half)) });
        map.push((ch as u16, id));
    };
    for (ch, text) in LETTERS {
        add(*ch, &read(text), ch.is_ascii_digit());
    }
    for (all, on, kind) in ACCENTS {
        for (ch, base) in all.chars().zip(on.chars()) {
            let Some((_, text)) = LETTERS.iter().find(|(c, _)| *c == base) else { continue };
            let mut paths = read(text);
            let middle = paths.iter().flat_map(|p| p.points.iter()).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
            let top = if matches!(kind, ',' | ';') { 0.0 } else if base.is_uppercase() || base == 'd' || base == 't' { 640.0 } else { 460.0 };
            // (Capitals already reach the top of the line: their marks sit closer.)
            let by = Vec2::new((middle.0 + middle.1) * 0.5, if top > 600.0 { top - 5.0 } else { top + 5.0 });
            paths.extend(read(mark(*kind)).into_iter().map(|p| Path { points: p.points.iter().map(|q| *q + by).collect(), ..p }));
            add(ch, &paths, false);
        }
    }
    for (ch, text) in ICONS {
        let id = glyphs.len() as u16;
        // (All in the same square, so they line up.)
        glyphs.push(Glyph { advance: 760, contours: outline(&read(text), half * 0.94, Vec2::new(60.0, half)) });
        map.push((*ch as u16, id));
    }
    map.push((crate::plain::CARET as u16, glyphs.len() as u16));
    glyphs.push(Glyph { advance: 0, contours: outline(&read("0,-130 0,700"), 34.0, Vec2::Y * half) });
    ttf::build(family, &glyphs, map)
}

#[derive(Resource, Clone)]
pub struct Faces {
    pub text: FontSource,
    pub bold: FontSource,
}

pub fn install(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |family: &str, weight: f32| {
        let own = fonts.add(Font::from_bytes(build(family, weight)));
        FontSource::List(vec![own.into(), FontSource::Generic(GenericFontFamily::SansSerif), FontSource::Generic(GenericFontFamily::Emoji)])
    };
    let faces = Faces { text: add("Sluice", 77.0), bold: add("Sluice Bold", 104.0) };
    app.insert_resource(faces);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_are_cut_in_the_middle() {
        assert_eq!(fit("a.txt", 16.0, false, 200.0), "a.txt");
        let cut = fit("the very long name of a holiday film from last summer.mkv", 16.0, false, 200.0);
        assert!(cut.starts_with("the very") && cut.ends_with(".mkv") && cut.contains('…') && width(&cut, 16.0, false) <= 200.0, "{cut}");
        assert!(fit("ありがとうございます.txt", 16.0, true, 90.0).ends_with("txt"));
        assert_eq!(fit("", 16.0, false, 0.0), "");
    }

    #[test]
    fn both_faces_are_valid_and_complete() {
        for (family, weight) in [("Sluice", 70.0), ("Sluice Bold", 104.0)] {
            let bytes = build(family, weight);
            if let Some(dir) = std::env::var_os("SLUICE_SHOTS") {
                std::fs::write(std::path::Path::new(&dir).join(format!("{family}.ttf")), &bytes).unwrap();
            }
            let mut fonts = bevy::text::FontCx::default();
            let families = fonts.collection.register_fonts(bytes.into(), None);
            assert!(families.len() == 1 && !families[0].1.is_empty());
        }
        for ch in (33u8..127).map(char::from) {
            assert!(LETTERS.iter().any(|(c, _)| *c == ch), "{ch} is missing");
        }
        for (all, on, kind) in ACCENTS {
            assert_eq!(all.chars().count(), on.chars().count(), "{all}");
            assert!(!mark(*kind).is_empty());
        }
        for (ch, text) in LETTERS.iter().chain(ICONS) {
            assert!(read(text).iter().all(|p| p.points.len() > 1 || p.points.len() == 1 && !p.filled), "{ch}: {text}");
        }
    }
}
