//! Perks: the one currency everything that makes a delver stronger is paid in. A skill, a
//! trait on a sword, a charm and a people are all just lists of `(Perk, amount)`.

use serde::{Deserialize, Serialize};

macro_rules! perks {
    ($($name:ident $text:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Perk { $($name),* }
        impl Perk {
            pub const ALL: &'static [Perk] = &[$(Perk::$name),*];
            fn template(self) -> &'static str { match self { $(Perk::$name => $text),* } }
        }
    };
}

// `{}` is the amount, `{+}` the amount with its sign. No number: it is had or not had.
perks! {
    Life "{+} LIFE",
    Spirit "{+} SPIRIT",
    Breath "{+} BREATH",
    Lungs "BREATH RETURNS {}% FASTER",
    Might "{+}% HARM",
    Shake "BREAKS STANCES {}% SOONER",
    Haste "BLOWS COME {}% FASTER",
    Ease "BLOWS COST {}% LESS BREATH",
    Guard "THE SHIELD STOPS {}% MORE",
    Armour "{}% LESS HARM TAKEN",
    Nimble "DODGES COST {}% LESS BREATH",
    Clean "CLEAN DODGES ARE {}% EASIER",
    Parry "PERFECT BLOCKS ARE {}% EASIER",
    Riposte "RIPOSTES HIT {}% HARDER",
    Backstab "BLOWS FROM BEHIND HIT {}% HARDER",
    Execute "{}% MORE HARM TO THE REELING",
    Heavy "HEAVY BLOWS HIT {}% HARDER",
    Leech "A HIT GIVES {} LIFE",
    Feast "A KILL GIVES {} LIFE",
    Sip "A KILL GIVES {} SPIRIT",
    Coda "THE LAST BLOW OF A STRING GIVES {} SPIRIT",
    Lore "SPELLS HIT {}% HARDER",
    Thrift "SPELLS COST {}% LESS",
    Quicktongue "SPELLS ARE SAID {}% FASTER",
    Burn "HITS SET FIRE ({})",
    Chill "HITS CHILL ({})",
    Bleed "HITS OPEN WOUNDS ({})",
    Toll "HITS TOLL ({})",
    Thorns "A PERFECT BLOCK DEALS {}% OF THE BLOW BACK",
    Mending "{} LIFE EVERY TEN SECONDS",
    Tonic "TONICS HEAL {}% MORE",
    Stride "WALKS {}% FASTER",
    Gold "{}% MORE GOLD",
    Lesson "LEARNS {}% FASTER",
    Oil "THE LAMP LASTS {}% LONGER",
    Find "FINDS BETTER THINGS ({})",
    // Rules of their own.
    Echo "THE LAST BLOW OF A STRING LANDS TWICE",
    NightEye "SEES IN THE DARK WITHOUT OIL",
    SecondWind "ONCE EACH SLEEP, A DEADLY BLOW LEAVES 1 LIFE",
    Unheld "ONE SWING BREAKS ANY GRAB",
    CleanAir "BAD AIR DOES NOTHING",
    Burst "A CLEAN DODGE LEAVES A BURST OF COLD LIGHT",
    Longshadow "TIME CRAWLS LONGER AFTER A CLEAN DODGE",
    Wrath "THE LESS LIFE, THE MORE HARM (UP TO 40%)",
    Glass "TWICE THE HARM, GIVEN AND TAKEN, AND A THIRD LESS LIFE",
    Softfoot "FOES NOTICE LATE",
    Mirror "A PERFECT BLOCK SENDS SHOTS BACK",
    Halo "THE LAMP BURNS WHAT STANDS CLOSE",
    Twin "SPELLS THAT FLY FLY IN PAIRS",
    Bloodink "WITH NO SPIRIT LEFT, SPELLS ARE PAID IN LIFE",
    Rhythm "EACH HIT WITHOUT BEING HURT: 3% MORE HARM, UP TO 30%",
    Stillness "STANDING STILL A MOMENT: THE NEXT BLOW HITS 60% HARDER",
    Reaper "KILLING THE REELING GIVES ALL BREATH BACK",
    Quake "HEAVY BLOWS SHAKE EVERYTHING NEAR",
    Magnet "GOLD COMES TO YOU",
    Lastlight "THE LAMP NEVER GOES OUT IN A GUARDIAN'S HALL",
    Knellborn "TOLLED FOES RING ONE ANOTHER",
    Undertow "A DODGE DRAGS THE CHILLED ALONG",
    Wildfire "FIRE JUMPS FROM THE DEAD TO THE LIVING",
    Secrets "HIDDEN WALLS SHOW A CRACK OF LIGHT",
    Ninth "EVERY NINTH HIT TOLLS FOR THREE TIMES THE HARM",
    Marrow "A KILL PUTS UP A WARD AGAINST {} HARM",
    Kin "WITH A FRIEND NEAR: {}% MORE HARM",
    Shoulder "GETS A FALLEN FRIEND UP TWICE AS FAST",
    Blaze "THE FULLER THE LAMP, THE MORE HARM (UP TO 25%)",
    Grudge "WHAT HURT YOU LAST TAKES {}% MORE",
    Switch "SWITCH BLOWS HIT {}% HARDER",
    Flow "A CLEAN DODGE OR A PERFECT BLOCK READIES A SWITCH BLOW",
    Offhand "THE OTHER HAND HITS {}% HARDER",
    Grip "{}% MORE HARM WITH BOTH HANDS ON ONE WEAPON",
    Bulwark "BLOCKING COSTS {}% LESS BREATH",
    Bash "A PERFECT BLOCK THROWS THEM BACK",
    // Only on things that are got one way.
    Thunder "EVERY FIFTH HIT CALLS LIGHT DOWN ON EVERYTHING NEAR",
    Blackheart "WITH NO LAMP LIT: 35% MORE HARM",
    Encore "KILLING THE REELING GIVES BACK A SIXTH OF ALL LIFE",
    Carrion "EACH FOE FELLED ON A FLOOR: 2% MORE HARM THERE, UP TO 40%",
    Ghostblow "HEAVY BLOWS GO ON WITHOUT YOU, THROUGH EVERYTHING",
    Debt "GOLD STOPS BLADES: UP TO 25% LESS HARM TAKEN, BY THE THOUSAND",
    Carried "FALLING COSTS NO GOLD",
    // What is worth nothing alone.
    Vigil "WITH A FRIEND NEAR: {}% LESS HARM TAKEN",
    Shelter "FRIENDS NEAR YOU TAKE {}% LESS HARM",
    Flank "{}% MORE HARM TO WHAT IS AFTER A FRIEND",
    Sharecup "WHEN YOU DRINK A TONIC, FRIENDS NEAR GET {}% OF IT",
    Rally "A KILL GIVES EVERY FRIEND NEAR {} LIFE",
    Warmhand "THOSE YOU GET UP HAVE {}% MORE OF THEIR LIFE BACK",
    Anger "WHILE A FRIEND IS DOWN: {}% MORE HARM",
    Campfire "FRIENDS NEAR YOU MEND {} LIFE EVERY TEN SECONDS",
    Unbroken "ONCE ON EACH FLOOR, YOU GET UP BY YOURSELF",
    // Of the arts.
    Ready "THE ART FILLS {}% FASTER",
    Craft "THE ART HITS {}% HARDER",
    Leftover "THE ART LEAVES {}% OF ITSELF BEHIND",
    // Of what is left when there is not much.
    Thirst "BLEEDING FOES GIVE {} LIFE A HIT",
    Spite "BEING HURT: {}% MORE HARM FOR FOUR SECONDS",
    Lastblood "UNDER A THIRD OF LIFE: BLOWS COME A FIFTH FASTER AND LEECH 2 LIFE",
    Pyre "WHAT DIES BURNING GOES UP, AND TAKES THE REST WITH IT",
    Beacon "WITH THE LAMP LIT: {}% LESS HARM TAKEN",
    Chorus "FOR EACH FRIEND NEAR: 10% MORE HARM, FOR YOU AND FOR THEM",
}

const OPPOSITES: [(&str, &str); 7] = [
    ("FASTER", "SLOWER"), ("LESS", "MORE"), ("MORE", "LESS"), ("EASIER", "HARDER"), ("HARDER", "SOFTER"), ("SOONER", "LATER"), ("LONGER", "SHORTER"),
];

impl Perk {
    pub fn text(self, amount: i32) -> String {
        let template = self.template();
        // Less than nothing of a thing is said as so much of the opposite.
        if amount < 0 && let Some((word, opposite)) = OPPOSITES.iter().find(|(word, _)| template.contains("{}%") && template.contains(word)) {
            return template.replace("{}", &(-amount).to_string()).replacen(word, opposite, 1);
        }
        template.replace("{+}", &format!("{amount:+}")).replace("{}", &amount.to_string())
    }

    /// Had or not had, rather than counted.
    pub fn is_rule(self) -> bool {
        !self.template().contains('{')
    }
}

/// Lists of perks, as the tables write them.
pub type Perks = &'static [(Perk, i32)];

/// All of a delver's perks added up.
#[derive(Clone, Debug, PartialEq)]
pub struct Sum(Vec<i32>);

impl Default for Sum {
    fn default() -> Self {
        Self(vec![0; Perk::ALL.len()])
    }
}

impl Sum {
    pub fn add(&mut self, perks: &[(Perk, i32)]) {
        for (perk, amount) in perks {
            self.0[*perk as usize] += amount;
        }
    }

    pub fn get(&self, perk: Perk) -> i32 {
        self.0[perk as usize]
    }

    pub fn has(&self, perk: Perk) -> bool {
        self.get(perk) > 0
    }

    /// 1.0 plus the amount as a percentage.
    pub fn more(&self, perk: Perk) -> f32 {
        1.0 + self.get(perk) as f32 / 100.0
    }

    /// 1.0 less the amount as a percentage, never under a quarter.
    pub fn less(&self, perk: Perk) -> f32 {
        (1.0 - self.get(perk) as f32 / 100.0).clamp(0.25, 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_taken_away_is_said_plainly() {
        assert_eq!(Perk::Stride.text(-6), "WALKS 6% SLOWER");
        assert_eq!(Perk::Armour.text(-10), "10% MORE HARM TAKEN");
        assert_eq!(Perk::Tonic.text(-40), "TONICS HEAL 40% LESS");
        assert_eq!(Perk::Parry.text(-30), "PERFECT BLOCKS ARE 30% HARDER");
        assert_eq!(Perk::Life.text(-12), "-12 LIFE");
        assert_eq!(Perk::Stride.text(6), "WALKS 6% FASTER");
    }
}
