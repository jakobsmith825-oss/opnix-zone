//! Validates and applies [`PlayerCommand`]s. Whatever a player asks for
//! passes through here on the authority, so single-player and online play
//! share one code path and clients can never grant themselves anything.

use crate::{
    player::{Arsenal, Player},
    session::Content,
    state::{CommandEvent, FxEvent, MatchState, PlayerCommand, Rules},
};
use bevy::prelude::*;
use oz_core::{
    arsenal::resolve,
    synth::Sfx,
};

pub fn process_commands(
    mut events: MessageReader<CommandEvent>,
    content: Res<Content>,
    rules: Res<Rules>,
    state: Res<MatchState>,
    mut players: Query<(&mut Player, &mut Arsenal)>,
    mut fx: MessageWriter<FxEvent>,
) {
    for event in events.read() {
        let id = event.player;
        let deny = |fx: &mut MessageWriter<FxEvent>, why: &str| {
            fx.write(FxEvent::tell(id, why));
            fx.write(FxEvent::Cue { to: id, sfx: Sfx::UiDeny });
        };
        // A new name: cleaned up, and told apart from everyone else's.
        if let PlayerCommand::Rename(wanted) = &event.command {
            let wanted = crate::versus::clean_name(wanted);
            let others: Vec<String> = players.iter().filter(|(p, ..)| p.id != id).map(|(p, ..)| p.name.clone()).collect();
            let name = crate::versus::unique_name(&wanted, &others.iter().map(String::as_str).collect::<Vec<_>>());
            if let Some((mut player, ..)) = players.iter_mut().find(|(player, ..)| player.id == id)
                && !name.is_empty()
                && player.name != name
            {
                fx.write(FxEvent::notice(format!("{} IS NOW {name}", player.name)));
                player.name = name;
            }
            continue;
        }
        let Some((mut player, mut arsenal)) = players.iter_mut().find(|(player, ..)| player.id == id) else { continue };

        let done: Option<String> = match event.command.clone() {
            PlayerCommand::EquipPart { weapon, slot, variant } => {
                let (w, s, v) = (weapon as usize, slot as usize, variant as usize);
                let name = oz_core::arsenal::options(&content.weapons.get(w).cloned().unwrap_or_else(oz_core::kit::blank_weapon), &content.attachments, s)
                    .into_iter()
                    .find(|(i, ..)| *i == v)
                    .map_or("PART", |(_, name, ..)| name);
                // Classes take any weapon; elsewhere only what they have.
                if w >= arsenal.weapons.len() || (!arsenal.owns(w) && !rules.pvp()) {
                    deny(&mut fx, "WEAPON NOT OWNED");
                    continue;
                }
                if !oz_core::arsenal::part_fits(&content.weapons[w], &content.attachments, s, v) {
                    deny(&mut fx, "THAT PART DOES NOT FIT");
                    continue;
                }
                arsenal.weapons[w].equipped[s] = variant;
                // A smaller magazine returns the excess rounds to the reserve.
                let mag = resolve(&content.weapons[w], &arsenal.weapons[w], &content.attachments).mag;
                let state = &mut arsenal.weapons[w];
                if state.ammo > mag {
                    state.reserve += state.ammo - mag;
                    state.ammo = mag;
                }
                Some(format!("{name} EQUIPPED"))
            }
            PlayerCommand::Loadout(loadout) => {
                // Co-op modes have no classes: a class sent from the lobby as the match switched
                // over (online, the guest can still be a step behind) is simply not needed.
                if !rules.pvp() {
                    continue;
                }
                let valid = |index: u8| (index as usize) < content.weapons.len();
                if !valid(loadout.primary) || !valid(loadout.secondary) || loadout.primary == loadout.secondary {
                    deny(&mut fx, "INVALID LOADOUT");
                    continue;
                }
                // In the lobby and on fresh spawns the class swaps at once; otherwise it applies on the next life.
                if player.life < 10.0 || state.phase == crate::state::Phase::Lobby {
                    crate::player::apply_loadout(&content, &mut player, &mut arsenal, loadout);
                    None
                } else {
                    player.loadout = Some(loadout);
                    Some("LOADOUT APPLIES ON YOUR NEXT SPAWN".to_string())
                }
            }
            PlayerCommand::Lobby(_) => continue,
            PlayerCommand::Chat(text) => {
                let text: String = text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(80).collect::<String>().trim().to_uppercase();
                if !text.is_empty() {
                    fx.write(FxEvent::Chat { name: player.name.clone(), text });
                }
                continue;
            }
            // Mode actions belong to the mode's director, which reads the same events.
            PlayerCommand::Mode(_) => continue,
            // Handled by `killstreak::use_streaks`.
            PlayerCommand::UseStreak | PlayerCommand::TargetStreak { .. } | PlayerCommand::TargetAirstrike { .. } | PlayerCommand::EnhanceWeapon { .. } | PlayerCommand::FitMod { .. } => continue,
            // Handled by `breakables::work_doors`.
            PlayerCommand::Door(_) | PlayerCommand::Pickup | PlayerCommand::Rename(_) | PlayerCommand::Arrived(_) | PlayerCommand::Signal(_) | PlayerCommand::GiveUp | PlayerCommand::SelfDestruct | PlayerCommand::Resupply(_) => continue,
        };
        fx.write(FxEvent::Cue { to: id, sfx: Sfx::Buy });
        if let Some(text) = done {
            fx.write(FxEvent::tell(id, text));
        }
    }
}
