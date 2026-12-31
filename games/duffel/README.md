# DUFFEL

A shooter seen from above, in a city that is made anew for every trip. Go in, search shops and alleys
for stash bags, and leave through a sewer with what you have, or go on to the next district for more.
What you bring home, you open at home. **The goal: district 5, where the kingpin is.**

    cargo run --release -p duffel

## A trip

- **Search** safes, shelves, crates and dumpsters: hold `E` (pad: south).
- **Gangs** hold the streets and look for whoever makes noise. **Rival looters** want the same bags;
  what they carry falls when they do. Passers-by only want to get away.
- **The job:** each district has one: take out a gang boss, switch off three radios, or carry a case
  to a dead drop. It pays every player a rare bag or better, and a van key.
- **Sewers** (green) take you home with all you have, in six seconds.
- **Vans** (blue) need a van key: from the job, or from somewhere you search. They go to the next
  district, where gangs are tougher and loot is better. The van breaks down before it gets there: the
  road in is held by the gang that has the city, and you fight your way through three barricades.
  (Everyone for themselves: no road, all begin at different edges.) Friends go together.
- **The vault** (gold on the map) is walled in and full of guards. Behind its steel door are three
  strongboxes that always hold a rare bag or better. Hold `E` for eight seconds, or use explosives.
- **Swap bags:** with no room left, hold `E` at a bag to swap it for the marked one, your poorest.
- After 15 minutes a district is closed.
- You earn XP for staying alive, for searching and for winning fights, and more if you get out. Each
  level is a stash bag and a skill point.
- If you die you keep the XP. Bags you carried are lost, and so are guns and parts that came out of a
  bag and were with you. Plain guns are always there again.

## Hideout

- **Stash bags** can only be opened here. They hold guns and parts (sight, grip, magazine, muzzle).
- **Rarity:** common (grey), uncommon (green), rare (blue), legendary (purple), gold exotic (gold).
  The rarer, the stronger, and the sooner it wears out: 60, 40, 25, 15 and 8 minutes in the city.
- **Skills:** nine, with five ranks each. ENCUMBRANCE is more bags, a sidearm, and at the top a second
  primary. There are not enough points for all; RESPEC gives them back.
  The game asks before it spends any.
- **Reset character** starts over at level 1, without stash, skills or records. It asks first.

## Buttons

| | Mouse and keyboard | Pad |
| --- | --- | --- |
| Walk, aim | WASD, mouse | left stick, right stick |
| Fire, aim steadily | left, right button | RT, LT |
| Search, take, help up | E (hold) | south |
| Run | Shift | press left stick |
| Reload, medkit | R, Q | west, east |
| Next gun, or one of them | F, 1 2 3 | north |
| Drop the marked bag, mark another | G, X | d-pad left, right |
| Map | M | d-pad down |

All of them can be changed under SETTINGS.

## Together

PLAY WITH FRIENDS: up to four in one city, as friends or everyone for themselves (the host chooses).
One machine keeps the city; the others learn its seed and build the same.

## For whoever works on it

Raise `BUILD` in `lib.rs` for every build that is given to players: the main menu shows it.

`cargo test -p duffel` lets a bot make whole trips, and has a host and a guest share one city over a
real socket. `TUNE=1` prints how the trips went. Script words for `OZ_SCRIPT`: `bot`, `seed n`,
`arm gun rarity`, `call kind x y`, `quiet`, `shop n`, `exit n`, `bags ..`, `hurt n`, `level n`,
`vankey`, `site`, `vault`, `lies rarity`, `iron`. `job.rs` has the jobs, `ride.rs` the cutscene.
