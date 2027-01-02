# DUFFEL

A shooter seen from above, in a city that is made anew for every trip. Go in, search shops and alleys
for stash bags, and leave through a sewer with what you have, or go on to the next district for more.
What you bring home, you open at home. **The goal: district 5, where the kingpin is.**

    cargo run --release -p duffel

## A trip

- **Search** safes, shelves, crates and dumpsters: hold `E` (pad: south).
- **Gangs** hold the streets and look for whoever makes noise. **Rival looters** want the same bags;
  what they carry falls when they do. About half of them mean no harm: they put their hands up and call DON'T SHOOT!
  The others, and any of those you shoot at, call GIVE ME YOUR BAGS! and mean it. Passers-by only want to get away.
- **Locked:** gun cases, safes and cash machines open only for who learnt LOCKPICKING, SAFECRACKING or
  HACKING. They hold more than what stands open. Rival looters leave them alone.
- **The job:** each district has one: take out a gang boss, switch off three radios, carry a case
  to a dead drop, or save a hostage. It pays every player a rare bag or better, and a van key.
- **Save the hostage:** go to the marked door and hold `E` (pad: south). Inside you look out of your own eyes,
  in a house that is different every time. Kick its doors in with `E`, clear every room (the corner says
  how many are left), then press `E` at the hostage. You are asked first, because freeing them takes you back to the street
  where you went in: search the rooms before you say yes. The key and a bag for each lie there. Friends in
  the house are asked as well, and may stay until they leave by the front door. Many lamps in there hardly
  work: the flashlight on your gun is `V` (pad: RB).
  A hit in the head counts nearly double. You may leave by the front door and come back. In an outbreak
  the dead have at least one of the rooms, never the hostage's; they bite there as anywhere, and they count too.
- **No two districts in a row are alike:** DOWNTOWN is towers and offices, THE OLD TOWN narrow blocks of brick and stone, THE DOCKS
  a maze of containers in the fog, THE GARDENS houses between woods and parks, THE MARKET stalls everywhere. Each has its own
  shops, colors, lamps and evening sky.
- **Sewers** (green) take you home with all you have, in six seconds.
- **Vans** (blue) need a van key: from the job, or from somewhere you search. You can carry three. At a van you choose:
  `E` to the next district, where gangs are tougher and loot is better, or `H` home (pad: south,
  press the right stick). Either way all stash bags you carry go to the hideout: nothing takes
  them from you after that, and you have room for more. Driving on uses up the key; going home, by van or by sewer, brings it home with you. The van breaks down before it gets there: the
  road in is held by the gang that has the city, and you fight your way through three barricades.
  Who goes home by van or sewer sees the way there, and the **hideout** with the bags on its shelf; `E` skips it.
  (Everyone for themselves: no road, all begin at different edges.) Friends go
  on together, but a van home takes only who chose it.
- **Outbreak:** about one district in three belongs to the dead, and to the gangs that fight them for
  it. They crawl out of **nests** inside random houses (three in the first district, up to five further
  in; `N` on the map, red light at the door), and do not stop until you go in and shoot, burn or blow up
  the nest. Each leaves ammunition, a medkit and cures; the **last one** leaves three legendary stash bags (one more
  for each friend), and much XP for everybody. Noise draws them.
- **Infection:** each bite fills the **infection bar**. It pops up at the bottom after a bite or a cure, and stays from
  80% on. Medkits and time do nothing for it: only a cure does, a big one for all of it, a small one for 35%.
- **Cures and medkits** come small and big. Press `Q` (pad: east) for what fits best (a cure, if you are infected and
  not hurt), or **hold `Q` for the wheel** with all four: point with the mouse or the stick, or turn the mouse wheel, and let go. Right click (pad: d-pad left) drops the one you point at, for a friend.
- **Cure a friend:** hold `E` beside anyone who is infected to give them one of yours. At 100%, while a friend still stands, you turn: your body hunts the others with all they carry still on it. Knock it down
  and hold `E` with a **cure** of either kind (search for them, pharmacies are best), and they are back with
  everything. With nobody else there, a cure you carry saves you once.
- **The vault** (gold on the map) is walled in and full of guards. Behind its steel door are three
  strongboxes that always hold a legendary or an exotic bag. Hold `E` for eight seconds, or use explosives.
- **Drop things:** turn the mouse wheel (or press `X`) to choose a stash bag or the van key; `G` drops it. Medkits and cures are dropped from the `Q` wheel.
- **Swap bags:** with no room left, hold `E` at a bag to swap it for the marked one, your poorest.
- After 15 minutes a district is closed. The time left is on the map (`M`) and in the pause menu; three minutes and one
  minute before the end you are told.
- You earn XP only for what you do: winning fights, searching, opening locks, finding bags, jobs, nests, the vault, and
  helping friends; and a share on top if you get out. Each
  level is a stash bag and a skill point.
- **Shooting the harmless costs XP:** 100 for a pedestrian, 150 for a looter who wanted no trouble (more further in, as
  for everything else). Each counts once. It is shown in red, and never costs you a level.
- If you die you keep the XP. Bags you carried are lost, and so are guns and parts that came out of a
  bag and were with you. Plain guns are always there again.
- **Finding the way:** arrows at the rim of the screen point to the ways out and to friends. The job
  (orange) is written out only while the map is open. The small map in the corner shows what is near: `!` the job,
  `N` nests, `S` sewers, `V` vans, plain gold the vault. Job and nests stay at its rim when far away. On the
  large one a cursor tells what each thing is, and
  puts down a waypoint: always on the screen, in your own color, and friends see it too. Choose it again
  to take it away.
- **Holster** all guns to run a fifth faster, and nearly twice as long. Fire or aim to draw.

- **The camera** looks at the city at an angle, and moves back while you aim. Buildings that stand between it and you
  fade, but what is in them you see only through doors and windows, from where you stand.
- **The light:** it has just rained. At QUALITY HIGH and above wet roads mirror what stands on them, light bounces from
  sunlit walls, things touch the ground with a soft shadow, and street lamps glow in the damp air
  (`crates/oz_arcade/src/cinema.rs`). On a weak graphics card, MEDIUM leaves all four out. `OZ_CINEMA=0` does so too, to compare.

## Hideout

It stands behind all pages about it, with your stash bags on its shelf, just as you see it when you come home.

- **The stash** is a field of pictures, kind by kind: assault rifles, SMGs, shotguns and so on (`Q` and `E`, on a pad
  the bumpers). `F` searches by name, kind or rarity, `R` sorts. The chosen thing is shown large, with its numbers;
  below stands what you wear, slot by slot, and a click there takes it off. The number on each picture is how many
  extracts it lasts. SCRAP looks the same, and shows what each thing brings.
- **Stash bags** can only be opened here. They hold guns and parts (sight, grip, magazine, muzzle).
  The rarer the best thing in it, the longer the fanfare and the fountain of light.
- **Rarity:** common (grey), uncommon (green), rare (blue), legendary (purple), exotic (gold).
  The rarer, the stronger, and the sooner it wears out: after 6, 5, 4, 3 and 2 times getting out with
  it. Going on to the next district does not count. About one bag in twenty of those lying around is
  rare or better, more in safes and further in; the vault and the job always pay at least rare.
- **Current loadout** shows pictures of what you own, and only that, with a tab for each slot: primary,
  second primary and sidearm. Press something to put it into that slot, again to take it off.
- **Shop:** cash is found where you search, most of it in registers, safes and cash machines, and more
  further in. You keep it only if you get out. Five guns are for sale, others after each trip, and they
  are dear: most guns are meant to come out of bags.
- **Scrap** what you do not need: mark as many things as you like, then scrap them together for a little cash and one to three magazines. Up to three magazines go
  along on each trip, one after the other into every gun you carry.
- **Van keys** wait here too. Take up to three along, and any van is yours from the start. Each drive to the
  next district uses one; die, and all you had with you are gone.
- **Take last loadout** puts on again what you had on the last trip. What is gone is replaced by what
  comes closest, or by a plain gun.
- **Skills:** twelve, with five ranks each. ENCUMBRANCE is more bags, a sidearm, and at the top a second
  primary. There are not enough points for all; RESPEC gives them back.
  The game asks before it spends any.
- **Upgrades:** six things to build in the hideout, three levels each, paid with cash. Each level does something for
  you, and you see it standing there.
- **Challenges:** 36 of them, and each one pays when it is done. The page shows how far you are.
- **Special guns** have powers no other gun has. Each is the prize of one challenge, is never found, and never wears out.
- **Modify weapons:** every rarity of sight, grip, magazine and muzzle is a make of its own, and is seen on the gun
  wherever the gun is seen.
- **Reset character** starts over at level 1, without stash, skills or records. It asks first.

## Buttons

| | Mouse and keyboard | Pad |
| --- | --- | --- |
| Walk, aim | WASD, mouse | left stick, right stick |
| Fire, aim steadily | left, right button | RT, LT |
| Search, take, help up | E (hold) | south |
| Run | Shift | press left stick |
| Reload, medkit | R, Q | west, east |
| Wheel of medkits and cures | hold Q, mouse | hold east, stick |
| Whole screen | F11, or Alt + Enter | SETTINGS |
| Drop from the wheel | right click | d-pad left |
| Take a cure yourself | the wheel, or Q while not hurt | the wheel, or east while not hurt |
| Next gun, or one of them | F, 1 2 3 | north |
| Choose a bag or the van key | mouse wheel (or X) | d-pad right |
| Drop what is chosen | G | d-pad left |
| At a van: go on, go home | E, H | south, press right stick |
| Holster all guns, draw again | Z | LB |
| Flashlight, in the house with the hostage | V | RB |
| Map | M | d-pad down |
| On the map: cursor, waypoint | mouse, left button | right stick, south |

All of them can be changed under SETTINGS.

## Together

PLAY WITH FRIENDS: up to four in one city, as friends or everyone for themselves (the host chooses).
One machine keeps the city; the others learn its seed and build the same.
Everybody needs the same build: with another one the room says so. Whoever closes the game or loses the line for good
leaves their stash bags, keys and medicine where they stood, and does not have them any more when they come back.

If the game stops by itself, the main menu offers **COPY CRASH REPORT** at the next start: paste it to whoever works on it.
The whole of it is `crash.txt` beside the save.

## For whoever works on it

- **Behind the menus** (`show.rs`) a looter with a plain gun holds a crossing against the infected and a gang, with the same
  rules as in a raid. Every 50 seconds it is another crossing and another gun. It is silent: there the music plays.
- **The music** plays in the menus and the hideout, and in a raid from the moment one has got out. In the city a fight alone has music, of its own: seven songs for the
  streets, two more for districts of the dead, one for bosses, and never the same twice in a row (`heard.rs`).
  The song of the menus is a recording, `music/measured_ostinato.ogg` ("Measured Ostinato", made by this fork's owner with Suno).
  It is the only sound in DUFFEL that is not made by code. `Speaker::learn_record` puts a recording in the place of a song.

Raise `BUILD` in `lib.rs` for every build that is given to players: the main menu and the pause menu show it.

`cargo test -p duffel` lets a bot make whole trips, and has a host and a guest share one city over a
real socket. `TUNE=1` prints how the trips went. Script words for `OZ_SCRIPT`: `bot`, `seed n`,
`arm gun rarity`, `call kind x y`, `quiet`, `shop n`, `exit n`, `bags ..`, `hurt n`, `level n`,
`vankey n`, `homekeys n`, `cures n`, `doses n`, `looter 0|1 x y` (1: peaceful), `infect 0..1`, `loot n`, `den page`, `skill n rank`, `locked find`, `turns`, `mate`, `nest metres dying`, `cash n`, `worn gun rarity left`, `site`, `vault`, `lies rarity`, `iron`,
`behind 0|1 n` (right behind a house or a tower), `awning n` (under that of a shop), `onward` (to the next district at once), `gohome 0|1 seconds` (the way home by sewer or van, so far along), `rescue 0..4` (street door, hall, hostage, `3 n` room n, a shut door; seeds 1, 5 and 15 have a hostage, 6 and 12
with the dead in the house), `cast row metres turned` (people side by side right before the camera: 0 all kinds, 1 what they do, 2 the dead, 3 how they go, 4 how they fall), `pace` (milliseconds a frame since it was last asked, in the log).
`guns.rs` has all guns and what is put on them, cut from outlines; `PICTURES=dir cargo test -p duffel --lib everything_has_a_picture` writes their pictures.
`insides.rs` has what one sees of rooms from outside, `goals.rs` the upgrades and challenges.
`looks.rs` has what people are made of: clothes that are one skin over bones, heads, hair, hats and hands. `people.rs` moves them: each `Stance` is a `Posture`, and steps follow from how
far somebody really went, so nothing of it is sent over the net. `job.rs` has the jobs, `quarter.rs` what each kind of district is made of (add one to `ALL` and give it all its values), `wheel.rs` the wheel, `ride.rs` the cutscene between districts, `home.rs` the two ways home, `hideout.rs` the hideout (all its
furniture is the list `FURNISHED`), `house.rs` the house: it stands on
the same grid beside the city, so that guards, shots and friends work in it as they do outside.
