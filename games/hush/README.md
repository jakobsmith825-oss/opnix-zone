# HUSH

The bells of Lowmarch have stopped. Something under the church keeps the hours now, and
people go down to ask it why. A first-person roguelike RPG for one to four players.

```bash
cargo run --release -p hush
```

* **Fights are about timing.** Blocks, clean dodges, broken guards, and changing between two
  sets of weapons. What you hold in each hand decides how you fight.
* **A story that is kept.** The host's save drives it; friends bring their own delver, and
  what they find is theirs.
* **Dungeons under a town**, each region with its own creatures, lord, secrets and songs.
* **Friends** opens a door with a code. No server, no account: see the main README.

Every key and button can be changed under **Options**, and **Help** explains what things do.
Settings and saves live in the user's config folder under `opnix-zone/hush`, or in `HUSH_HOME`.

## Where things are

| Folder | What is in it |
|--------|---------------|
| `src/data` | Everything the game knows: weapons, creatures, gear, spells, quests, regions, words. |
| `src/sim` | The rules. No Bevy, no pictures: a `Game` that is stepped, saved and sent. |
| `src/sound` | Which sound goes with what, and the songs. |
| `src/client` | Pictures, hands and pages. It asks the rules and never decides. |
| `src/net.rs` | Friends: a lobby with a code, and what is said through it. |
| `guide` | The guide book, laid out from the game's own tables. Its README says how to print it. |

For whoever works on it: `HUSH_SHOW=<scene> OPNIX_SHOT=<file.png>` plays a scene, takes its
picture and closes (`src/client/dev.rs` lists the scenes); `OPNIX_BENCH=60` times it instead.
