//! What is said before a descent, and the page after it.

use crate::{delve::End, round::Round};
use oz_arcade::prelude::*;

pub const RESULT: u8 = 0;

fn clock(seconds: f32) -> String {
    format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60)
}

fn best(world: &World) -> String {
    let profile = world.resource::<Profile>();
    if profile.has("best") { clock(profile.get("best") as f32 / 100.0) } else { "-".into() }
}

pub fn brief(world: &World) -> Vec<Line> {
    vec![
        big("THE UNDERCROFT", 24.0, crate::GAME.accent),
        line("FOUR BRAZIERS ARE COLD. LIGHT THEM ALL AND THE GATE OPENS."),
        gap(),
        line("YOUR LANTERN BURNS DOWN. A BRAZIER THAT BURNS FILLS IT AGAIN, AND SO DOES A FLASK OF OIL."),
        gap(),
        line("WITHOUT A LIGHT YOU DO NOT LAST LONG."),
        gap(),
        pair("QUICKEST WAY OUT", best(world)),
    ]
}

pub fn page(world: &World, _: u8) -> View<Act> {
    let round = world.resource::<Round>();
    let mut v = View::new("", crate::GAME.accent);
    v.items = vec![Item::new("AGAIN", Act::Begin), Item::new("BACK", Act::Back)];
    let Some(last) = round.last else { return v };
    let free = last.end == End::Free;
    v.title = if free { "OUT" } else { "THE DARK HAS YOU" }.into();
    v.sub = if last.best { "YOUR QUICKEST SO FAR" } else if free { "THE AIR SMELLS OF RAIN" } else { "IT WAS NOT FAR TO THE NEXT FLAME" }.into();
    v.side = vec![
        big("THIS TIME", 22.0, crate::GAME.accent),
        pair("BRAZIERS LIT", format!("{} OF {}", last.lit, round.place.braziers.len())),
        pair("TIME", clock(last.seconds)),
        pair("QUICKEST WAY OUT", best(world)),
    ];
    v
}
