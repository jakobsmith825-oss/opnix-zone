//! What is said before a night, and the page after it.

use crate::{
    house::End,
    place::LEVELS,
    round::{Round, best_key},
    walker::Fall,
};
use oz_arcade::prelude::*;

pub const RESULT: u8 = 0;

fn clock(seconds: f32) -> String {
    format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60)
}

fn best(world: &World, players: usize) -> String {
    let key = best_key(players);
    let profile = world.resource::<Profile>();
    if profile.has(key) { clock(profile.get(key) as f32 / 100.0) } else { "-".into() }
}

pub fn brief(world: &World) -> Vec<Line> {
    vec![
        big("THE HOUSE", 24.0, crate::GAME.accent),
        line("CHILDREN SIT IN CAGES. LISTEN FOR THEIR CRYING. YOU HAVE THE KEY: HOLD TOUCH AT THE LOCK. WHEN ALL ARE FREE A DOOR OPENS, DEEPER INTO THE HOUSE. THERE ARE FOUR PARTS, EACH WORSE THAN THE ONE BEFORE."),
        gap(),
        line("YOU ARE NOT ALONE. THE SMALL ONES SEE YOUR FLASHLIGHT FROM FAR AWAY. SWITCH IT OFF, AND LISTEN: WHILE ONE SNORES IT HAS NOT SEEN YOU, AND THE LOUDER, THE CLOSER."),
        gap(),
        line("WHEN ITS HEAD SHAKES IT HAS SEEN YOU. RUN, SHUT A DOOR BEHIND YOU, OR STRIKE. YOU CAN CARRY THREE WEAPONS. EACH IS GOOD FOR ONE TIME."),
        gap(),
        line("SOMETIMES SHE COMES, TALLER THAN ANY DOOR. SHE ONLY WALKS, BUT SHE DOES NOT STOP. WAIT IN THE DARK UNTIL SHE IS GONE."),
        gap(),
        line("WHERE A CHILD WAS FREED A LAMP BURNS. THEY DO NOT GO NEAR IT, AND YOU CAN CHARGE THE FLASHLIGHT THERE."),
        gap(),
        line("WITH FRIENDS: WHO IS CAUGHT LIES IN THE DARK UNTIL ANOTHER GETS THEM UP. IN EVERY PART THERE IS ONE MORE CAGE, AND IT IS THE LAST TO OPEN."),
        gap(),
        pair("QUICKEST WAY OUT ALONE", best(world, 1)),
        pair("TOGETHER", best(world, 2)),
    ]
}

pub fn page(world: &World, _: u8) -> View<Act> {
    let round = world.resource::<Round>();
    let mut v = View::new("", crate::GAME.accent);
    v.items = vec![Item::new("AGAIN", Act::Begin), Item::new("BACK", Act::Back)];
    let Some(last) = &round.last else { return v };
    v.title = match (last.end, last.fall) {
        (End::Free, None) => "OUT",
        (End::Free, _) => "LEFT BEHIND",
        (_, Some(Fall::Dark)) => "THE DARK HAS YOU",
        _ => "THEY HAVE YOU",
    }
    .into();
    v.sub = if last.best {
        "YOUR QUICKEST SO FAR"
    } else {
        match (last.end, last.fall) {
            (End::Free, None) => "NEVER WERE YOU SO GLAD OF RAIN",
            (End::Free, _) => "THEY GOT OUT WITHOUT YOU",
            (_, Some(Fall::Dark)) => "IT WAS NOT FAR TO THE NEXT LAMP",
            _ => "THEY SAW THE LIGHT",
        }
    }
    .into();
    v.side = vec![
        big("THIS TIME", 22.0, crate::GAME.accent),
        pair("CHILDREN FREED", last.lit.to_string()),
        pair("GOT AS FAR AS", LEVELS[last.level.min(LEVELS.len() - 1)].name),
        pair("TIME", clock(last.seconds)),
        pair(if last.rows.len() > 1 { "QUICKEST TOGETHER" } else { "QUICKEST WAY OUT" }, best(world, last.rows.len())),
    ];
    if last.rows.len() > 1 {
        v.side.push(gap());
        v.side.extend(last.rows.iter().map(|(name, color, out)| pair(name.clone(), if *out { "OUT" } else { "STILL IN THERE" }).color(*color)));
    }
    v
}
