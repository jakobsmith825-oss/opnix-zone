//! What can happen on the way from one place to another. A happening is a setting, what is said, and
//! one of several turns it can take: nobody can tell from outside which. Settings times turns times
//! what is at stake makes some hundreds of them.

use super::{foes::Kind, stuff::{Heap, Stuff::*, heap}};
use serde::{Deserialize, Serialize};

/// What stands there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Prop {
    /// Somebody, standing.
    Stranger,
    /// Somebody under something heavy.
    Pinned,
    /// Somebody by a fire.
    Camper,
    /// A child's size.
    Small,
    /// Lying down, and not getting up.
    Body,
    Phone, Crate, Parachute, Gramophone, Vending, Grave, Piano, Cage, Television, Suitcase, Pram, Well, Statue, Carousel,
}

/// What it comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[rustfmt::skip]
pub enum Turn {
    /// It is what it looks like, and it pays.
    Honest,
    /// People were waiting behind it.
    Ambush,
    /// It was never a person.
    Mimic,
    /// It knows where something is.
    Tip,
    /// It has something to say about before.
    Memory,
    /// It goes off.
    Bang,
    /// It makes a noise, and does not stop.
    Alarm,
    /// Hold out until it is done.
    Siege,
    /// It wants to see how good you are.
    Duel,
    /// Something good, for whoever is there in time.
    Race,
    /// It comes along.
    Follows,
    /// Toss a coin.
    Gamble,
    /// Nobody is there any more, but their things are.
    Empty,
}

/// One setting.
pub struct Happening {
    pub name: &'static str,
    pub prop: Prop,
    /// Heard from a distance, before anything can be seen. One of them.
    pub calls: &'static [&'static str],
    /// What the button does.
    pub verb: &'static str,
    /// What it asks for first.
    pub asks: Option<Heap>,
    pub turns: &'static [Turn],
    pub weight: f32,
    /// Only on a road.
    pub road: bool,
}

use Turn::*;

const fn h(name: &'static str, prop: Prop, verb: &'static str, asks: Option<Heap>, weight: f32, road: bool, turns: &'static [Turn], calls: &'static [&'static str]) -> Happening {
    Happening { name, prop, calls, verb, asks, turns, weight, road }
}

/// All of them.
pub static HAPPENINGS: [Happening; 44] = [
    h("SOMEBODY IS SCREAMING", Prop::Pinned, "LIFT IT OFF", None, 3.0, false, &[Honest, Ambush, Mimic, Tip, Follows, Bang], &["HELP! PLEASE! I CAN'T FEEL MY LEGS!", "IS SOMEBODY THERE? I CAN HEAR YOU! PLEASE!", "OVER HERE! IT'S COMING BACK! HURRY!", "DON'T GO! DON'T GO! DON'T GO!"]),
    h("A HAND FROM THE RUBBLE", Prop::Pinned, "PULL", None, 1.5, false, &[Honest, Memory, Mimic, Empty, Tip], &["...KNOCK. KNOCK. KNOCK...", "I'VE BEEN COUNTING. ELEVEN YEARS. IS THAT RIGHT?", "TAKE MY HAND. JUST TAKE MY HAND."]),
    h("STRANGER AT A FIRE", Prop::Camper, "SIT DOWN", None, 2.5, false, &[Honest, Memory, Ambush, Tip, Gamble, Follows], &["ROOM FOR ONE MORE. MIND THE POT.", "YOU LOOK COLD. EVERYBODY LOOKS COLD.", "EVENING. IS IT EVENING?"]),
    h("BROKEN DOWN", Prop::Stranger, "GIVE THEM PARTS", Some(heap(Parts, 1)), 2.0, true, &[Honest, Ambush, Tip, Follows, Honest], &["HEY! HEY, STOP! DO YOU HAVE A BELT? A HOSE? ANYTHING?", "IT WAS RUNNING A MINUTE AGO. IT WAS SINGING."]),
    h("OUT OF FUEL", Prop::Stranger, "GIVE A LITRE", Some(heap(Fuel, 1)), 1.5, true, &[Honest, Ambush, Tip, Race], &["ONE LITRE! I'M ONE LITRE FROM HOME!", "YOU WOULDN'T LEAVE A BUS DRIVER, WOULD YOU?"]),
    h("ONE HUNGRY TRAVELLER", Prop::Stranger, "SHARE A TIN", Some(heap(Tin, 1)), 2.0, false, &[Honest, Memory, Tip, Follows, Mimic], &["I DON'T NEED TO EAT. I JUST MISS IT.", "DO YOU SMELL SOUP? TELL ME YOU SMELL SOUP."]),
    h("TOLL", Prop::Stranger, "PAY", Some(heap(Token, 25)), 1.6, true, &[Ambush, Honest, Duel, Ambush], &["ROAD'S PRIVATE. ALWAYS WAS.", "TWENTY-FIVE, OR WE TALK ABOUT IT."]),
    h("A PHONE IS RINGING", Prop::Phone, "ANSWER IT", None, 2.4, false, &[Tip, Memory, Alarm, Honest, Siege, Mimic], &["RRRING. RRRING.", "RRRING. IT HAS BEEN DISCONNECTED FOR YEARS. RRRING."]),
    h("A CALL FOR YOU", Prop::Phone, "ANSWER IT", None, 0.8, false, &[Memory, Mimic, Race], &["RRRING. THE SCREEN SAYS IT IS YOU CALLING."]),
    h("SUPPLY DROP", Prop::Parachute, "CUT IT OPEN", None, 2.0, false, &[Siege, Honest, Race, Ambush, Alarm], &["AN ENGINE GOES OVER. SOMETHING OPENS UP THERE, AND COMES DOWN SLOWLY.", "A RED LIGHT, FALLING."]),
    h("LOCKED CRATE", Prop::Crate, "FORCE IT", None, 1.6, false, &[Honest, Alarm, Bang, Siege, Empty], &["SOMETHING IN THERE TICKS.", "PROPERTY OF THE CURFEW OFFICE. DO NOT. DO NOT."]),
    h("MUSIC IN THE FOG", Prop::Gramophone, "LIFT THE NEEDLE", None, 1.8, false, &[Memory, Siege, Mimic, Honest], &["A WALTZ. SOMEBODY KEEPS WINDING IT UP.", "OUR SONG. IS IT OUR SONG?"]),
    h("THE LAST DANCE", Prop::Gramophone, "ASK FOR A DANCE", None, 0.7, false, &[Honest, Duel, Memory, Follows], &["TAKE YOUR PARTNERS, PLEASE."]),
    h("TALKING MACHINE", Prop::Vending, "PUT IN TOKENS", Some(heap(Token, 15)), 2.0, false, &[Gamble, Honest, Gamble, Memory, Bang], &["ICE COLD! ICE COLD! ICE COLD! IT IS ALL ICE COLD!", "PSST. YES, YOU. BEST PRICES IN THE DARK."]),
    h("FRESH GRAVE", Prop::Grave, "DIG", None, 1.5, false, &[Empty, Mimic, Memory, Honest, Alarm], &["THE EARTH IS STILL SOFT.", "SOMEBODY LEFT A LAMP HERE, AND IT IS LIT."]),
    h("A PIANO IN THE ROAD", Prop::Piano, "PLAY SOMETHING", None, 1.2, true, &[Memory, Alarm, Honest, Follows, Siege], &["ONE KEY, AGAIN AND AGAIN. IT IS THE WIND. IT MUST BE."]),
    h("SOMETHING IN A CAGE", Prop::Cage, "OPEN IT", None, 1.4, false, &[Follows, Follows, Ambush, Duel, Honest], &["WHIMPERING. IT WAGS ITS WHOLE SELF WHEN IT SEES YOU.", "PLEASE DON'T READ THE SIGN."]),
    h("A TELEVISION IS ON", Prop::Television, "WATCH", None, 1.3, false, &[Memory, Mimic, Tip, Alarm], &["AND NOW THE WEATHER. IT WILL BE DARK. IT WILL BE DARK. IT WILL BE", "THE STUDIO AUDIENCE LAUGHS."]),
    h("SOMEBODY'S SUITCASE", Prop::Suitcase, "OPEN IT", None, 1.8, true, &[Honest, Bang, Memory, Empty, Alarm], &["PACKED FOR TWO WEEKS BY THE SEA."]),
    h("A PRAM, ROLLING", Prop::Pram, "LOOK INSIDE", None, 0.9, true, &[Mimic, Bang, Memory, Honest], &["SQUEAK. SQUEAK. SQUEAK. IT IS COMING UPHILL."]),
    h("A VOICE IN THE WELL", Prop::Well, "LET DOWN A WIRE", Some(heap(Wire, 1)), 1.2, false, &[Honest, Mimic, Tip, Memory, Follows], &["HELLO UP THERE! WHAT DAY IS IT?", "IT IS NICE DOWN HERE. YOU SHOULD COME DOWN HERE."]),
    h("LOST CHILD", Prop::Small, "TAKE THEIR HAND", None, 1.6, false, &[Honest, Ambush, Mimic, Memory, Follows], &["HAVE YOU SEEN MY MUM? SHE HAS A RED COAT.", "I'M NOT SUPPOSED TO TALK TO STRANGERS. ARE YOU A STRANGER?"]),
    h("SHE IS SELLING MATCHES", Prop::Small, "BUY SOME", Some(heap(Token, 10)), 1.0, false, &[Honest, Memory, Bang, Tip], &["MATCHES? THEY'RE VERY BRIGHT. THEY'RE THE BRIGHTEST THING LEFT."]),
    h("CHALLENGER", Prop::Stranger, "ACCEPT", None, 1.4, false, &[Duel, Duel, Duel, Ambush], &["THEY SAY YOU'RE GOOD. I SAY SHOW ME.", "I WAS A FENCING INSTRUCTOR. WELL. SOMEBODY WAS."]),
    h("COURIER", Prop::Stranger, "TAKE THE PARCEL", None, 1.8, true, &[Race, Race, Tip, Bang], &["YOU HAVE LEGS! GOOD ONES! LISTEN, I'M LATE, I'M SO LATE", "TWO MINUTES. IF IT'S NOT THERE IN TWO MINUTES THEY WON'T PAY."]),
    h("A MAN WITH A MAP", Prop::Stranger, "BUY IT", Some(heap(Token, 20)), 1.6, false, &[Tip, Tip, Ambush, Gamble], &["GENUINE MAP! ONLY SLIGHTLY EATEN!"]),
    h("DEAD COURIER", Prop::Body, "GO THROUGH THE BAG", None, 1.8, true, &[Empty, Tip, Ambush, Memory, Alarm], &["A WHEEL, STILL TURNING."]),
    h("A SOLDIER, SITTING", Prop::Body, "TAKE THE TAGS", None, 1.5, false, &[Empty, Mimic, Memory, Bang], &["ITS EYES ARE ON. THEN THEY ARE NOT."]),
    h("CURFEW CHECK", Prop::Stranger, "SHOW PAPERS", None, 1.2, true, &[Duel, Honest, Alarm, Memory], &["HALT. PAPERS. IT IS PAST THE HOUR.", "CITIZEN. CITIZEN. CITIZEN."]),
    h("PILGRIMS", Prop::Stranger, "WALK WITH THEM", None, 1.2, true, &[Memory, Tip, Siege, Follows], &["WE'RE GOING TO WHERE IT WENT DOWN. IT HAS TO BE SOMEWHERE.", "BLESS THE EMBER. BLESS WHAT IS LEFT."]),
    h("A STATUE NOBODY PUT UP", Prop::Statue, "TOUCH IT", None, 1.2, false, &[Mimic, Honest, Siege, Memory], &["IT WAS FACING THE OTHER WAY."]),
    h("THE FAIR IS OPEN", Prop::Carousel, "TAKE A TURN", Some(heap(Token, 5)), 0.9, false, &[Honest, Memory, Mimic, Gamble, Siege], &["ROLL UP! ROLL UP! THE LIGHTS COME ON ONE BY ONE."]),
    h("DOCTOR ON THE ROAD", Prop::Stranger, "GIVE THEM CLOTH", Some(heap(Cloth, 2)), 1.4, true, &[Honest, Honest, Ambush, Tip], &["BANDAGES! I NEED BANDAGES! IT IS NOT FOR ME!"]),
    h("A RADIO, STILL ON", Prop::Suitcase, "ANSWER", None, 1.4, false, &[Tip, Siege, Memory, Race], &["ANYBODY ON THIS CHANNEL? ANYBODY? WE'RE ON THE ROOF. THEY'RE ON THE STAIRS."]),
    h("CHOIR PRACTICE", Prop::Statue, "SING ALONG", None, 0.7, false, &[Alarm, Memory, Mimic, Honest], &["THEY HOLD ONE NOTE. THEY ARE ALL LOOKING UP."]),
    h("THE LAST ICE CREAM", Prop::Vending, "ONE, PLEASE", Some(heap(Token, 5)), 1.0, true, &[Honest, Memory, Alarm, Gamble], &["A CHIME, FAR OFF, COMING NEARER. THE SAME EIGHT NOTES."]),
    h("A DOOR, STANDING", Prop::Statue, "KNOCK", None, 0.6, false, &[Mimic, Honest, Memory, Siege], &["NO HOUSE. ONLY THE DOOR. THERE IS LIGHT UNDER IT."]),
    h("BETTING ON HOUNDS", Prop::Stranger, "PLACE A BET", Some(heap(Token, 20)), 1.0, false, &[Gamble, Gamble, Gamble, Ambush], &["BLUE COLLAR OR RED COLLAR? COME ON, THEY WON'T RUN FOR EVER."]),
    h("BURNING CRATE", Prop::Crate, "KICK IT OPEN", None, 1.2, false, &[Race, Honest, Bang, Ambush], &["SOMEBODY SET FIRE TO THAT, AND RAN."]),
    h("NEST OF ONE", Prop::Cage, "CUT THE LOCK", None, 1.0, false, &[Follows, Honest, Ambush, Memory], &["LET ME OUT AND I'LL TELL YOU WHAT THEY'RE BUILDING."]),
    h("STAR GAZER", Prop::Camper, "LOOK UP", None, 1.2, false, &[Memory, Honest, Tip, Follows], &["THAT ONE. THERE. IT MOVED. I'VE WATCHED IT FOR A YEAR."]),
    h("THE SAME MAN", Prop::Stranger, "SAY HELLO", None, 0.9, true, &[Memory, Tip, Duel, Mimic, Honest], &["WE'VE MET. NO? THEN WE'RE ABOUT TO HAVE.", "YOU AGAIN. FIRST TIME FOR YOU, IS IT?"]),
    h("A TOY SOLDIER", Prop::Small, "WIND IT UP", None, 1.0, false, &[Follows, Alarm, Honest, Bang], &["TIN DRUM. LEFT, LEFT, LEFT."]),
    h("NIGHT FISHING", Prop::Camper, "ASK IF THEY BITE", None, 1.0, false, &[Honest, Memory, Tip, Gamble], &["SHH. YOU'LL WAKE THE ICE."]),
];

/// What is said when it turns out that way: one of them.
pub fn turned(turn: Turn) -> &'static [&'static str] {
    match turn {
        Honest => &["BLESS YOU. HERE. NO, TAKE IT.", "I HAD GIVEN UP ON PEOPLE. HERE.", "FAIR IS FAIR. THIS IS YOURS.", "YOU STOPPED. NOBODY STOPS."],
        Ambush => &["SORRY. REALLY. IT'S NOTHING PERSONAL.", "NOW!", "TOLD YOU SOMEBODY WOULD STOP.", "HANDS WHERE THE LIGHT IS."],
        Mimic => &["HELP ME HELP ME HELP ME HELP ME HE", "THANK YOU. THANK YOU. HOLD STILL.", "ITS MOUTH DOES NOT MOVE.", "IT HAS YOUR VOICE NOW."],
        Tip => &["LISTEN. THERE IS A PLACE. LET ME MARK IT.", "YOU DID NOT HEAR THIS FROM ME.", "I CAN'T GET IN THERE. MAYBE YOU CAN."],
        Memory => &["LET ME TELL YOU SOMETHING BEFORE I LOSE IT.", "DO YOU REMEMBER THIS TOO?", "THIS ONE ISN'T MINE. I THINK IT'S YOURS."],
        Bang => &["TICK.", "OH NO.", "HA HA HA HA HA"],
        Alarm => &["IT WILL NOT STOP. EVERYTHING HEARD THAT.", "ATTENTION. ATTENTION. ATTENTION."],
        Siege => &["THEY ARE COMING. HOLD ON TO IT!", "NOT YET! IT NEEDS A MINUTE!"],
        Duel => &["ON THREE. ONE.", "SHOW ME, THEN.", "NO GUNS? HA. SUIT YOURSELF."],
        Race => &["THERE, WHERE THE LIGHT IS. GO! GO!", "THE CLOCK IS RUNNING!"],
        Follows => &["CAN I WALK WITH YOU A WHILE?", "IT SEEMS YOU HAVE A FRIEND.", "I'LL WATCH YOUR BACK. YOU WATCH MINE."],
        Gamble => &["ROUND AND ROUND IT GOES.", "LET US SEE. LET US SEE."],
        Empty => &["NOBODY. NOT FOR A LONG TIME.", "THEY WON'T BE NEEDING IT."],
    }
}

/// Who comes when it is not people.
pub fn not_people(level: u8, chance: f32) -> Kind {
    const WHO: [Kind; 6] = [Kind::Husk, Kind::Mannequin, Kind::Usher, Kind::Hound, Kind::Lineman, Kind::Collector];
    let can: Vec<Kind> = WHO.into_iter().filter(|k| k.facts().from_level <= level).collect();
    can[((chance.clamp(0.0, 0.999)) * can.len() as f32) as usize]
}

/// Picks one for a chance from 0 to 1.
pub fn pick(road: bool, chance: f32) -> usize {
    let all: f32 = HAPPENINGS.iter().filter(|h| road || !h.road).map(|h| h.weight).sum();
    let mut left = chance.clamp(0.0, 0.9999) * all;
    for (i, h) in HAPPENINGS.iter().enumerate() {
        if road || !h.road {
            left -= h.weight;
            if left < 0.0 {
                return i;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_hundreds() {
        let many: usize = HAPPENINGS.iter().map(|h| h.calls.len() * { let mut t = h.turns.to_vec(); t.sort_by_key(|t| *t as u8); t.dedup(); t.len() }).sum();
        assert!(many > 250, "{many}");
        assert!(HAPPENINGS.iter().all(|h| !h.calls.is_empty() && h.turns.len() >= 3));
        assert!((0..100).all(|i| !HAPPENINGS[pick(false, i as f32 / 100.0)].road));
    }
}
