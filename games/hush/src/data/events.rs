//! Who and what waits at the ends of the halls: odd people, dark little stories, what can
//! be done about them and what it costs. Costs and gifts are always told beforehand.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cost {
    Nothing,
    /// For each floor down.
    Gold(u32),
    /// Percent of all life or spirit there can be.
    Life(u32),
    Spirit(u32),
    Oil(u32),
    Tonic,
    /// All life there can ever be, less this much, for good.
    Forever(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gift {
    Nothing,
    Gold(u32),
    Gear,
    Named,
    Charm,
    Book,
    Lesson(u32),
    Point,
    Heal,
    Spirit,
    Oil,
    Tonics(u8),
    Map,
    Fight,
}

pub struct Pick {
    pub name: &'static str,
    pub cost: Cost,
    pub gift: Gift,
    pub said: &'static str,
    /// Heads or tails: the other end it can have.
    pub other: Option<(Gift, &'static str)>,
}

pub struct Event {
    pub name: &'static str,
    pub scene: &'static str,
    pub picks: &'static [Pick],
}

const fn p(name: &'static str, cost: Cost, gift: Gift, said: &'static str) -> Pick {
    Pick { name, cost, gift, said, other: None }
}
const fn q(name: &'static str, cost: Cost, gift: Gift, said: &'static str, other: Gift, or: &'static str) -> Pick {
    Pick { name, cost, gift, said, other: Some((other, or)) }
}
const LEAVE: Pick = p("WALK ON", Cost::Nothing, Gift::Nothing, "YOU WALK ON.");

use Cost as C;
use Gift as G;

pub static EVENTS: [Event; 20] = [
    Event { name: "A MAN COUNTING", scene: "HE SITS IN THE CORNER COUNTING HIS FINGERS. HE KEEPS GETTING ELEVEN. HE LOOKS VERY FRIGHTENED OF THE ELEVENTH.", picks: &[p("COUNT THEM FOR HIM", C::Nothing, G::Lesson(40), "TEN. HE WEEPS. HE SAYS NOBODY HAS TOUCHED HIS HANDS IN SO LONG."), p("TAKE THE ELEVENTH", C::Life(20), G::Charm, "IT COMES AWAY EASILY. IT WAS NEVER HIS."), LEAVE] },
    Event { name: "THE WAITING ROOM", scene: "SIX CHAIRS. FIVE PEOPLE. NONE OF THEM ARE BREATHING. THE EMPTY ONE HAS YOUR NAME ON A CARD.", picks: &[p("SIT DOWN", C::Life(25), G::Point, "YOU SIT. SOMEONE CALLS A NUMBER. IT IS NOT YOURS. IT WAS CLOSE."), q("SWAP THE CARD", C::Nothing, G::Gold(30), "THE ONE BESIDE YOU GETS UP AND LEAVES. THEY LEFT THEIR PURSE.", G::Fight, "THE ONE BESIDE YOU GETS UP. SO DO THE REST."), LEAVE] },
    Event { name: "A HAND IN THE WALL", scene: "A HAND COMES OUT OF THE STONE, PALM UP. IT IS CLEAN. IT IS PATIENT.", picks: &[p("GIVE IT A COIN", C::Gold(12), G::Gear, "IT CLOSES. IT GOES IN. IT COMES BACK WITH SOMETHING ELSE."), p("HOLD IT", C::Nothing, G::Heal, "IT HOLDS BACK. NEITHER OF YOU SAYS ANYTHING FOR A WHILE."), q("PULL", C::Life(10), G::Named, "THERE IS MORE ARM. THERE IS SO MUCH ARM. AT THE END OF IT IS THIS.", G::Fight, "IT PULLS TOO.")] },
    Event { name: "THE GOOD DOG", scene: "A DOG, ASLEEP BY A MAN WHO HAS BEEN DEAD FOR YEARS. ITS TAIL MOVES WHEN YOU COME IN.", picks: &[p("STAY WITH IT A WHILE", C::Oil(30), G::Spirit, "IT SNORES. THE LAMP BURNS DOWN. IT IS THE BEST HOUR YOU HAVE HAD."), p("GIVE IT A TONIC", C::Tonic, G::Map, "IT GETS UP. IT SHOWS YOU EVERY ROOM ON THIS FLOOR. THEN IT GOES BACK TO HIM."), LEAVE] },
    Event { name: "A DOOR WITH NO WALL", scene: "A FRONT DOOR, STANDING BY ITSELF. THERE IS A LIGHT UNDER IT AND SOMEONE IS COOKING.", picks: &[p("KNOCK", C::Nothing, G::Tonics(2), "THE LIGHT GOES OUT. TWO BOTTLES ARE PUSHED UNDER THE DOOR."), q("GO IN", C::Spirit(50), G::Named, "IT IS YOUR HOUSE. IT WAS ALWAYS YOUR HOUSE. YOU TAKE WHAT IS ON THE TABLE AND LEAVE BEFORE THEY TURN ROUND.", G::Fight, "THEY TURN ROUND."), LEAVE] },
    Event { name: "THE BARBER", scene: "HE SWEEPS UP HAIR THAT IS ALL ONE COLOUR. HE SAYS: JUST A LITTLE OFF THE TOP? THE CHAIR HAS STRAPS.", picks: &[p("JUST A LITTLE", C::Forever(6), G::Point, "HE TAKES A LITTLE. NOT HAIR. YOU FEEL LIGHTER. YOU ARE."), p("TIP HIM AND GO", C::Gold(6), G::Lesson(30), "HE TELLS YOU SOMETHING ABOUT KNIVES. IT IS ALL TRUE."), LEAVE] },
    Event { name: "LOST PROPERTY", scene: "SHELVES AND SHELVES OF ONE SHOE. A CLERK WITH NO FACE SLIDES A FORM ACROSS THE DESK. REASON FOR LOSS?", picks: &[p("WRITE: I FORGOT", C::Nothing, G::Gear, "THE CLERK NODS. EVERYBODY WRITES THAT."), p("WRITE A NAME", C::Spirit(40), G::Charm, "THE CLERK GOES AWAY FOR A LONG TIME. THEY COME BACK HOLDING IT IN BOTH HANDS."), LEAVE] },
    Event { name: "THE CHILDREN'S GAME", scene: "CHALK SQUARES ON THE FLOOR. ONE TO NINE. BEYOND NINE THE CHALK KEEPS GOING INTO THE DARK. A SMALL VOICE SAYS: YOUR TURN.", picks: &[p("HOP TO NINE", C::Nothing, G::Lesson(50), "SOMEONE CLAPS. THEN SOMEONE, FURTHER OFF, CLAPS."), q("KEEP GOING", C::Life(20), G::Point, "TEN. ELEVEN. IT GETS SO QUIET. TWELVE. WELL PLAYED.", G::Fight, "THIRTEEN IS TAKEN."), LEAVE] },
    Event { name: "A LETTER", scene: "NAILED TO A POST. IT BEGINS: DEAR WHOEVER COMES AFTER ME. THE REST IS DAMP. SOMETHING HEAVY IS TAPED TO THE BACK.", picks: &[p("TAKE WHAT IS TAPED", C::Nothing, G::Gold(20), "SMALL COINS. SOMEONE SAVED THESE."), p("WRITE BACK", C::Spirit(30), G::Lesson(60), "YOU WRITE FOR A WHILE. YOU ARE SURPRISED HOW MUCH THERE IS."), p("LEAVE YOUR OWN COINS", C::Gold(15), G::Charm, "IN THE MORNING THERE WILL BE NOTHING HERE. YOU ARE GIVEN SOMETHING FOR IT NOW.")] },
    Event { name: "THE TOOTH MERCHANT", scene: "HIS COAT OPENS. TEETH, IN ROWS, BY SIZE. ALL OF THEM CHATTER WHEN YOU COME CLOSE. HE WANTS TO SELL YOU ONE THAT IS ALREADY YOURS.", picks: &[p("BUY IT BACK", C::Gold(18), G::Named, "IT FITS. YOU HAD NOT NOTICED THE GAP."), p("SELL ANOTHER", C::Life(15), G::Gold(35), "IT DOES NOT HURT. THAT IS THE WORST OF IT."), LEAVE] },
    Event { name: "SOMEONE ASLEEP", scene: "THE FIRST PERSON YOU HAVE SEEN ASLEEP IN A YEAR. THEIR EYES ARE MOVING. THEY ARE SMILING.", picks: &[p("WATCH OVER THEM", C::Oil(40), G::Point, "NOTHING COMES. THEY NEVER KNOW. YOU WALK ON A LITTLE TALLER."), q("LISTEN AT THEIR EAR", C::Nothing, G::Spirit, "THE SEA. SOMEONE CALLING THEM IN FOR SUPPER.", G::Fight, "SOMETHING IN THERE IS LISTENING BACK."), LEAVE] },
    Event { name: "THE WELL IN THE WELL", scene: "A WELL, DOWN HERE. YOU LEAN OVER. A FACE LEANS OVER, BELOW, LOOKING DOWN AT YOU.", picks: &[p("DROP A COIN", C::Gold(8), G::Map, "IT LANDS AT YOUR FEET, FROM ABOVE. NOW YOU KNOW WHERE EVERYTHING IS."), p("DROP THE LAMP OIL", C::Oil(60), G::Gear, "A SPLASH. A PAUSE. SOMETHING IS THROWN BACK UP."), LEAVE] },
    Event { name: "THREE CUPS", scene: "A WOMAN WITH VERY LONG SLEEVES. THREE CUPS. SHE SHOWS YOU WHAT IS UNDER EACH ONE FIRST: NOTHING, NOTHING, AND YOU.", picks: &[q("PICK ONE", C::Gold(10), G::Gold(40), "GOLD. SHE SEEMS MORE SURPRISED THAN YOU ARE.", G::Nothing, "NOTHING. SHE WAS HONEST ABOUT IT."), p("LIFT HER SLEEVE", C::Life(20), G::Charm, "THERE IS NO ARM. THERE IS A STRING. THERE IS THIS ON THE STRING."), LEAVE] },
    Event { name: "A BED", scene: "MADE UP FRESH. A LAMP ON. A GLASS OF WATER. A NOTE: FOR WHOEVER NEEDS IT. LOVE, M.", picks: &[p("LIE DOWN", C::Nothing, G::Heal, "YOU DO NOT DREAM. SOMEBODY PULLS THE BLANKET UP."), p("DRINK THE WATER", C::Nothing, G::Spirit, "IT IS COLD AND IT IS JUST WATER. YOU COULD CRY."), p("TAKE THE LAMP OIL", C::Nothing, G::Oil, "THE ROOM IS DARK NOW. IT IS A LITTLE LESS KIND.")] },
    Event { name: "THE UNDERSTUDY", scene: "IT HAS YOUR COAT. IT HAS YOUR LAMP. IT HAS PRACTISED YOUR WALK. IT SAYS: I ONLY NEED TO KNOW THE LAST BIT. WHAT ARE YOU AFRAID OF?", picks: &[p("TELL IT", C::Spirit(60), G::Point, "IT NODS SLOWLY. IT TAKES OFF THE COAT. IT DOES NOT WANT THE PART."), p("LIE", C::Nothing, G::Fight, "IT CAN TELL. IT PRACTISED THAT TOO."), LEAVE] },
    Event { name: "THE LIBRARIAN", scene: "SHE PUTS A FINGER TO WHERE HER LIPS WERE. THERE IS ONE BOOK ON THE SHELF. IT IS OVERDUE.", picks: &[p("PAY THE FINE", C::Gold(20), G::Book, "SHE STAMPS IT. SHE STAMPS YOUR HAND TOO. IT DOES NOT WASH OFF."), p("READ IT HERE", C::Life(20), G::Book, "IT READS BACK."), LEAVE] },
    Event { name: "A CANDLE FOR EACH", scene: "HUNDREDS OF CANDLES, ONE FOR EVERY DOOR IN LOWMARCH. ONE OF THEM IS VERY LOW. YOU KNOW WHOSE IT IS WITHOUT BEING TOLD.", picks: &[p("GIVE IT YOUR OIL", C::Oil(50), G::Lesson(80), "THE FLAME STANDS UP. SOMEWHERE ABOVE, SOMEONE TURNS OVER IN BED."), p("WARM YOUR HANDS", C::Nothing, G::Heal, "ALL OF THEM LEAN TOWARD YOU."), LEAVE] },
    Event { name: "THE HANGED MAN'S QUESTION", scene: "UPSIDE DOWN, QUITE COMFORTABLE. HE ASKS: IF YOU COULD WAKE ONE PERSON AND THEY WOULD HATE YOU FOR IT, WOULD YOU?", picks: &[p("YES", C::Life(15), G::Charm, "GOOD, HE SAYS. SHE'LL NEED SOMEONE WHO WOULD."), p("NO", C::Spirit(30), G::Charm, "GOOD, HE SAYS. SHE'LL NEED SOMEONE WHO WOULDN'T."), p("CUT HIM DOWN", C::Nothing, G::Fight, "OH NO, HE SAYS. OH, NOW IT CAN GET OUT.")] },
    Event { name: "A SMALL TABLE", scene: "SET FOR TEA. TINY CUPS. FOUR DOLLS AND AN EMPTY PLACE. SOMETHING UNDER THE CLOTH IS TRYING NOT TO GIGGLE.", picks: &[p("SIT AND POUR", C::Nothing, G::Tonics(1), "MORE TEA, YOU SAY, TO NOBODY. YES PLEASE, SAYS NOBODY."), p("LOOK UNDER THE CLOTH", C::Spirit(40), G::Named, "NOBODY IS THERE. IT IS STILL WARM. SHE LEFT YOU THIS."), LEAVE] },
    Event { name: "THE LAST TRAIN", scene: "RAILS, WHERE THERE CANNOT BE RAILS. A SIGN: NEXT SERVICE, NINE MINUTES AGO. SOMEBODY'S LUGGAGE IS STILL ON THE PLATFORM.", picks: &[p("OPEN THE LUGGAGE", C::Nothing, G::Gear, "FOLDED VERY NEATLY. THEY THOUGHT THEY WERE COMING BACK."), p("WAIT", C::Oil(50), G::Point, "IT COMES. EVERYONE YOU EVER MISSED IS IN THE WINDOWS. IT DOES NOT STOP. BUT THEY SAW YOU."), LEAVE] },
];
