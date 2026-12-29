//! Storylines and errands: who asks, step by step what for, and what it is worth.

use super::{charms, foes::Kind, gear, story::Who};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Quest {
    Stair,
    Four,
    Bells,
    Locket,
    Ledger,
    Seed,
    Baby,
    OtherVale,
    Bounties,
    Rope,
    Boots,
    Straw,
    ColdRoom,
    Line,
    Overdue,
    Ticket,
    TenthGrave,
    OtherList,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Speak with someone in the town.
    Talk(Who),
    /// Speak with someone who waits on a floor.
    Meet(Who, u16),
    /// Find the thing that lies on a floor.
    Find(u16),
    Fell(Kind),
    /// So many of a kind.
    Hunt(Kind, u16),
    /// Ring this many of the nine silent bells.
    Ring(u16),
    /// Reach a floor.
    Reach(u16),
}

pub struct Step {
    pub goal: Goal,
    pub ask: &'static str,
    /// What is found is called this, and this is said over it.
    pub thing: &'static str,
    pub said: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pay {
    Nothing,
    Gold(u32),
    Named(u8),
    Charm(u8),
    Point,
    Bread(u8),
}

pub struct Facts {
    pub name: &'static str,
    pub giver: Who,
    pub ask: &'static str,
    /// A main storyline rather than an errand.
    pub main: bool,
    /// Offered once this floor has been reached.
    pub from: u16,
    pub steps: &'static [Step],
    pub pay: &'static [Pay],
    pub thanks: &'static str,
}

const fn s(goal: Goal, ask: &'static str) -> Step {
    Step { goal, ask, thing: "", said: "" }
}
const fn f(floor: u16, ask: &'static str, thing: &'static str, said: &'static str) -> Step {
    Step { goal: Goal::Find(floor), ask, thing, said }
}

use Goal::*;

static FACTS: [Facts; 18] = [
    Facts { name: "THE SILENT STAIR", giver: Who::Hesk, main: true, from: 0, ask: "GO DOWN. FIND OUT WHY NOBODY DREAMS.",
        steps: &[
            s(Fell(Kind::Choirless), "GO DOWN THE WELL. SOMETHING IN THE CRYPT STILL KEEPS THE HOURS."),
            s(Fell(Kind::Ferrywife), "CROSS THE DROWNED HALLS. SHE WILL NOT WANT YOU TO."),
            s(Fell(Kind::Hourwarden), "THE HEART-BELL HANGS IN THE VAULT OF CLOCKS. RING IT."),
            s(Talk(Who::Hesk), "THE HEART-BELL HAS RUNG. GO HOME AND HEAR WHAT THEY DREAMED."),
            s(Fell(Kind::LanternStag), "HALF THE TOWN WILL NOT WAKE. THE STAIR GOES ON DOWN. FOLLOW IT INTO THE WOOD."),
            s(Fell(Kind::Bellfounder), "FIND WHERE THE BELLS WERE MADE, AND WHAT OF."),
            s(Fell(Kind::OtherHesk), "THERE IS A TOWN DOWN THERE. SOMEONE IS WARDEN OF IT."),
            s(Talk(Who::Hesk), "ASK HESK WHO LIVED IN THE SMALL ROOM."),
            s(Fell(Kind::Choirmother), "THEY SANG SO THAT NO ONE WOULD HEAR. GO AND HEAR."),
            s(Fell(Kind::Mae), "MAE IS IN THE TOWER. SHE HAS BEEN THERE THE WHOLE TIME."),
            s(Fell(Kind::FirstSleeper), "GO DOWN TO WHERE THE LAMP IS LEFT ON."),
        ], pay: &[], thanks: "" },
    Facts { name: "FOUR WENT DOWN", giver: Who::Merrin, main: true, from: 1, ask: "ROOK. VEX. ORIN. MAE. I TIED THE ROPE MYSELF. FIND THEM.",
        steps: &[
            s(Meet(Who::Rook, 5), "ROOK WENT INTO THE WATER. LOOK ON THE SECOND FLOOR OF THE HALLS."),
            s(Meet(Who::Vex, 11), "VEX NEVER COULD LEAVE A GAME. LOOK IN THE MOTHWOOD."),
            s(Meet(Who::Orin, 17), "ORIN WAS WRITING IT ALL DOWN. LOOK IN THE TOWN BELOW."),
            s(Fell(Kind::Mae), "ONE LEFT."),
        ], pay: &[Pay::Point], thanks: "FOUR WENT DOWN. YOU ARE THE ONLY ONE WHO EVER WENT TO ASK HOW THEY WERE." },
    Facts { name: "NINE SILENT BELLS", giver: Who::Tavi, main: true, from: 1, ask: "THERE'S A LITTLE BELL HIDDEN IN EVERY PART OF THE STAIR. MAE TOLD ME. SHE SAID DON'T RING THEM. SHE SAID IT TWICE.",
        steps: &[s(Ring(3), "RING THREE OF THE HIDDEN CHAPEL BELLS."), s(Ring(6), "RING SIX. THEY LIE BEHIND WALLS THAT ARE NOT WALLS."), s(Ring(9), "RING ALL NINE.")],
        pay: &[Pay::Point, Pay::Gold(600)], thanks: "IT'S A SONG. IF YOU RING THEM ALL IT'S A SONG. MISTER HESK HUMS IT WHEN HE THINKS NOBODY IS THERE." },
    Facts { name: "THE LOST LOCKET", giver: Who::Tavi, main: false, from: 1, ask: "THE WIDOW BY THE BRIDGE BURIED HER LOCKET WITH HER HUSBAND. NOW SHE CAN'T REMEMBER HIS FACE. NONE OF US CAN REMEMBER FACES.",
        steps: &[f(2, "FIND THE LOCKET ON THE SECOND FLOOR OF THE CRYPT.", "A SILVER LOCKET", "TWO FACES. ONE OF THEM IS VERY YOUNG."), s(Talk(Who::Widow), "BRING THE LOCKET TO THE WIDOW BY THE BRIDGE.")],
        pay: &[Pay::Gold(120), Pay::Charm(charms::given::LOCKET)], thanks: "OH. OH, THERE HE IS. ...NO. YOU KEEP IT. I'VE GOT HIM NOW. I'VE GOT HIM." },
    Facts { name: "THE DROWNED LEDGER", giver: Who::Bram, main: false, from: 4, ask: "MY FATHER'S LEDGER WENT DOWN WITH THE CART. EVERYONE IN THIS TOWN OWES ME MONEY AND I CAN'T PROVE A PENNY OF IT.",
        steps: &[f(4, "FIND THE LEDGER IN THE DROWNED HALLS.", "A SWOLLEN LEDGER", "IT ISN'T DEBTS. IT IS PAYMENTS. EVERY HOUSE IN TOWN, EVERY YEAR, FOR 'THE UPKEEP OF THE CHILD'."), s(Talk(Who::Bram), "BRING BRAM THE LEDGER.")],
        pay: &[Pay::Named(gear::given::DROWNED_STAFF)], thanks: "...PUT IT ON THE COUNTER. NO. PUT IT IN THE STOVE. HERE. TAKE THIS AND DON'T TELL ME WHAT YOU READ." },
    Facts { name: "SEED FOR A DEAD FIELD", giver: Who::Ness, main: false, from: 10, ask: "NOTHING'S COME UP SINCE THE DREAMS STOPPED. MY GRAN SAID THERE'S A WOOD DOWN THERE. WOODS HAVE SEED.",
        steps: &[f(10, "FIND LIVING SEED IN THE MOTHWOOD.", "A HANDFUL OF WARM SEED", "THEY ARE BREATHING, VERY SLOWLY, ALL TOGETHER."), s(Talk(Who::Ness), "TAKE THE SEED TO NESS.")],
        pay: &[Pay::Point, Pay::Bread(6)], thanks: "THEY CAME UP OVERNIGHT. THEY'RE ALL THE SAME HEIGHT. ABOUT SO HIGH. ABOUT AS HIGH AS A SIX YEAR OLD." },
    Facts { name: "A BELL FOR A BABY", giver: Who::Olla, main: false, from: 13, ask: "MY SISTER'S GIRL IS DUE. YOU HANG A BELL OVER THE COT. THAT'S HOW IT'S DONE. THERE ISN'T ONE LEFT IN TOWN THAT RINGS.",
        steps: &[f(14, "FIND CLEAN BELL-METAL IN THE KILNS.", "A THIMBLE OF BELL-METAL", "NOTHING HAS BEEN PUT IN IT. IT IS THE ONLY CLEAN METAL DOWN HERE."), s(Talk(Who::Olla), "BRING OLLA THE BELL-METAL.")],
        pay: &[Pay::Charm(charms::given::BABYS_BELL)], thanks: "SHE LAUGHED AT IT. WHEN DID YOU LAST HEAR A BABY LAUGH? HERE, THERE WAS ENOUGH FOR TWO." },
    Facts { name: "THE OTHER VALE", giver: Who::Vale, main: false, from: 16, ask: "I ORDERED TWO SWORDS. I DON'T KNOW WHY. I DON'T HAVE A SISTER. THERE ARE TWO HOOKS BY MY DOOR.",
        steps: &[f(17, "FIND THE OTHER SWORD IN LOWMARCH BELOW.", "A SECOND SWORD", "SCRATCHED BY THE HILT: FOR IVA, SO SHE STOPS TAKING MINE."), s(Talk(Who::Vale), "TELL VALE HER SISTER'S NAME.")],
        pay: &[Pay::Named(gear::given::VALES_BLADE)], thanks: "IVA. ...IVA. SAY IT AGAIN. ...SHE WAS LEFT-HANDED. YOU TAKE IT. I'LL KEEP THE NAME." },
    Facts { name: "BOUNTIES", giver: Who::Vale, main: false, from: 1, ask: "I PAY FOR HEADS. DON'T BRING THE HEADS.",
        steps: &[s(Hunt(Kind::Ghoul, 6), "FELL 6 GHOULS."), s(Hunt(Kind::Shellguard, 6), "FELL 6 SHELLGUARDS."), s(Hunt(Kind::BrassSentry, 6), "FELL 6 BRASS SENTRIES."), s(Hunt(Kind::OwlKnight, 6), "FELL 6 OWL KNIGHTS."), s(Hunt(Kind::SlagHulk, 5), "FELL 5 SLAG HULKS."), s(Hunt(Kind::Taxman, 5), "FELL 5 TAXMEN. NO REASON."), s(Hunt(Kind::PillarSaint, 5), "FELL 5 PILLAR SAINTS.")],
        pay: &[Pay::Point, Pay::Gold(1500)], thanks: "THAT'S THE LIST. THAT'S THE WHOLE LIST. WHAT DO WE DO NOW?" },
    Facts { name: "THE ROPE", giver: Who::Merrin, main: false, from: 4, ask: "THE DEEPER THE KNOT, THE BETTER THE ROPE. SHOW ME DEEP.",
        steps: &[s(Reach(6), "REACH THE SIXTH FLOOR."), s(Reach(12), "REACH THE TWELFTH."), s(Reach(18), "REACH THE EIGHTEENTH."), s(Reach(24), "REACH THE TWENTY-FOURTH.")],
        pay: &[Pay::Point], thanks: "THAT'S ALL THE ROPE THERE IS IN LOWMARCH. AND IT ISN'T THE BOTTOM." },
    Facts { name: "SMALL BOOTS", giver: Who::Hesk, main: false, from: 10, ask: "THERE'S A PAIR OF BOOTS BY MY DOOR. SMALL ONES. I CLEAN THEM EVERY SUNDAY. TAVI SAYS THEY AREN'T HIS. WOULD YOU... WHOEVER THEY BELONG TO, WOULD YOU ASK?",
        steps: &[f(16, "SOMEWHERE IN LOWMARCH BELOW IS THE WARDEN'S HOUSE AS SHE REMEMBERS IT.", "A BLUE RIBBON", "IT WAS ON THE SMALL BED. THE BED WAS WARM."), s(Talk(Who::Hesk), "BRING HESK THE RIBBON.")],
        pay: &[Pay::Charm(charms::given::RIBBON)], thanks: "I KNOW THIS. I TIED THIS. I'VE TIED THIS EVERY MORNING FOR... WHY CAN'T I SEE WHOSE HAIR IT'S IN?" },
    Facts { name: "WHAT THE STRAW IS FOR", giver: Who::Odd, main: false, from: 7, ask: "WARDEN'S BEEN STUFFING THAT DUMMY FORTY YEARS. WHERE D'YOU THINK THE OLD STRAW GOES? THERE'S A HATCH. BEHIND THE BARN. ONLY OPENS IF YOU'VE HIT THE THING A HUNDRED TIMES.",
        steps: &[s(Fell(Kind::StrawKing), "HIT THE STRAW WARDEN A HUNDRED TIMES. THEN LOOK BEHIND THE BARN.")],
        pay: &[Pay::Named(gear::given::STRAW_CROWN)], thanks: "HA! LONG LIVE YOU, THEN." },
    Facts { name: "THE COLD ROOM", giver: Who::Olla, main: false, from: 4, ask: "OUR MAM SAT UP NIGHTS WITH A SICK CHILD, THE WINTER BEFORE I WAS BORN. SHE NEVER CAME OFF SHIFT. THERE'S A STAIR ON THE FOURTH FLOOR THAT GOES OFF TO THE SIDE. THERE'S SNOW ON IT.",
        steps: &[s(Fell(Kind::NightNurse), "TAKE THE SIDE STAIR ON THE FOURTH FLOOR. FIND WHO IS STILL ON DUTY."), s(Talk(Who::Olla), "TELL OLLA THE SHIFT IS OVER.")],
        pay: &[Pay::Named(gear::given::NIGHT_LOG), Pay::Gold(200)], thanks: "DID SHE SIT DOWN? AT THE END? ...GOOD. SHE'D HAVE BEEN ON HER FEET THE WHOLE TIME. THIS IS HER BOOK. SHE WROTE DOWN EVERY HOUR THE CHILD SLEPT. IT ISN'T ANY CHILD I EVER HEARD OF." },
    Facts { name: "SOMETHING TOOK THE LINE", giver: Who::Fisher, main: false, from: 10, ask: "I LET A HOOK DOWN THE WELL ONCE. FORTY FATHOMS. SOMETHING TOOK IT, VERY GENTLY, AND THEN IT SAID MY NAME. I'D LIKE THE HOOK BACK.",
        steps: &[f(612, "THE SIDE STAIR ON THE TENTH FLOOR GOES DOWN A THROAT. FIND JOSS'S HOOK.", "A FISH-HOOK AS LONG AS A HAND", "IT HAS NOT BEEN SWALLOWED. IT HAS BEEN KEPT. SOMEONE HAS TIED A SMALL BOW ON IT."), s(Talk(Who::Fisher), "TAKE JOSS THE HOOK.")],
        pay: &[Pay::Named(gear::given::JOSS_HOOK)], thanks: "A BOW. ...I HAD A NIECE, I THINK. OR SOMEBODY HAD. SHE TIED BOWS ON EVERYTHING. TAKE IT. I DON'T WANT TO CATCH ANYTHING ELSE." },
    Facts { name: "OVERDUE", giver: Who::Sister, main: false, from: 16, ask: "I KEPT THE CHAPEL'S BOOKS. ONE WAS LENT AND NEVER CAME BACK, AND I CANNOT SEE WHO TO. THE LINE IN THE LEDGER IS WET. IT HAS BEEN WET FOR FORTY YEARS.",
        steps: &[f(622, "THE SIDE STAIR ON THE SIXTEENTH FLOOR GOES TO THE STACKS. FIND THE BOOK.", "THE RABBIT WHO STAYED UP ALL NIGHT", "THE CARD IN THE BACK: LENT TO W., AGE SIX. DUE BACK SUNDAY."), s(Talk(Who::Sister), "TAKE SISTER PELL HER BOOK.")],
        pay: &[Pay::Named(gear::given::RABBIT_BOOK)], thanks: "SUNDAY. IT WAS THAT SUNDAY. ...I SIGNED IT, YOU KNOW. WE ALL SIGNED IT. PLEASE TAKE THIS AWAY. READ IT TO SOMEBODY. IT SHOULD BE READ TO SOMEBODY." },
    Facts { name: "ADMIT ONE", giver: Who::Tavi, main: false, from: 22, ask: "I CAN HEAR A FAIR. AT NIGHT. UNDER THE FLOOR. THERE HASN'T BEEN A FAIR SINCE BEFORE I WAS BORN. IF THERE'S PRIZES, WILL YOU WIN ME ONE?",
        steps: &[s(Fell(Kind::Ringmaster), "THE SIDE STAIR ON THE TWENTY-SECOND FLOOR GOES TO THE FAIR. CLOSE IT."), s(Talk(Who::Tavi), "BRING TAVI A PRIZE.")],
        pay: &[Pay::Named(gear::given::PRIZE), Pay::Point], thanks: "A RABBIT! ...IT'S GOT A NAME SEWN IN IT. IT'S NOT MINE. YOU'D BETTER HAVE THE CROWN, AND I'LL KEEP THE RABBIT UNTIL SHE COMES FOR IT." },
    Facts { name: "THE TENTH GRAVE", giver: Who::Gravekeeper, main: false, from: 5, ask: "NINE BELLS WERE SPOILED, THEY SAID, AND I DUG NINE HOLES. THEN SOMEBODY CAME IN THE NIGHT AND ASKED ME FOR ONE MORE. A LONG ONE. I NEVER SAW WHAT WENT IN. IT'S EMPTY NOW.",
        steps: &[s(Fell(Kind::TenthBell), "A BELL IS WALKING THE STAIR. WHEN IT COMES FOR YOU, PUT IT BACK IN THE GROUND."), s(Talk(Who::Gravekeeper), "TELL OLD TAM HE CAN FILL IT IN.")],
        pay: &[Pay::Named(gear::given::TAMS_SPADE), Pay::Gold(400)], thanks: "THEN THAT'S DONE. HERE. TAKE THE SPADE. FORTY YEARS I'VE BEEN ONE BEHIND, AND I'LL NOT DIG ANOTHER." },
    Facts { name: "THE OTHER LIST", giver: Who::Vale, main: false, from: 5, ask: "THERE'S A SECOND LIST. IT ISN'T IN MY WRITING. IT PAYS BETTER.",
        steps: &[s(Hunt(Kind::RimeWalker, 5), "FELL 5 RIME WALKERS, IN THE SNOW."), s(Hunt(Kind::Molar, 5), "FELL 5 MOLARS, IN THE THROAT."), s(Hunt(Kind::Reader, 5), "FELL 5 READERS, IN THE STACKS."), s(Hunt(Kind::Tumbler, 5), "FELL 5 TUMBLERS, AT THE FAIR.")],
        pay: &[Pay::Point, Pay::Gold(2500)], thanks: "PAID. I ASKED WHO WROTE IT. THE PAPER SAYS: SO THAT SHE CAN GO OUTSIDE." },
];

impl Quest {
    pub const ALL: [Quest; 18] = [
        Quest::Stair, Quest::Four, Quest::Bells, Quest::Locket, Quest::Ledger, Quest::Seed,
        Quest::Baby, Quest::OtherVale, Quest::Bounties, Quest::Rope, Quest::Boots, Quest::Straw,
        Quest::ColdRoom, Quest::Line, Quest::Overdue, Quest::Ticket, Quest::TenthGrave, Quest::OtherList,
    ];

    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }
}
