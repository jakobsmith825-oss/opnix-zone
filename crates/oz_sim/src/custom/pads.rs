//! The objects of a forged map that do something: pads that throw, lift, speed up and move
//! people about, pads that give things, and fields that kill.
//!
//! Moving is worked out by whichever machine moves the player (as all movement is), from the
//! same list everywhere; giving and killing belong to the authority.

use crate::{
    loot::{LootSpot, Offer, Tier},
    player::{Health, Mover, Player},
    session::{MatchEntity, Statics},
    state::{FxEvent, MatchState, Phase, Rules},
};
use bevy::prelude::*;
use oz_core::{
    forge::{ForgeMap, ForgeObject, Role, TIMERS},
    synth::Sfx,
    worldgen::Ladder,
};
use std::sync::Arc;

/// How far from its middle a round pad works.
const PAD_RADIUS: f32 = 0.95;
/// A lift carries this far up at normal strength, this fast.
const LIFT_HEIGHT: f32 = 6.0;
const LIFT_SPEED: f32 = 6.5;
/// Heights a jump pad and a cannon throw to at normal strength, in metres.
const JUMP_HEIGHT: f32 = 4.5;
const CANNON_HEIGHT: f32 = 3.5;
/// How fast a cannon and a booster send you along, in metres a second.
const CANNON_SPEED: f32 = 15.0;
const BOOST_SPEED: f32 = 13.0;
/// What pulls at normal gravity (as in `player`).
const PULL: f32 = 15.0;
/// A teleporter leaves you alone this long after bringing you.
const TELEPORT_REST: f32 = 1.4;
/// Kill fields reach this high above their plate.
const KILL_HEIGHT: f32 = 2.2;

/// Something on the map that acts on whoever is there.
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub role: Role,
    pub at: Vec3,
    pub forward: Vec3,
    pub power: f32,
    pub channel: u8,
    /// Half its footprint, square to the world.
    pub half: Vec2,
}

/// Every pad on the map, and (while building) its ladders, which the world does not know of.
#[derive(Resource, Clone, Debug, Default)]
pub struct Pads {
    pub list: Vec<Pad>,
    pub ladders: Vec<Ladder>,
    /// The map this was read from, to notice another one.
    source: usize,
}

impl Pads {
    pub fn read(map: &ForgeMap, building: bool) -> Self {
        let acts = |role| matches!(role, Role::JumpPad | Role::Cannon | Role::Lift | Role::Booster | Role::Teleporter | Role::Kill);
        let pad = |o: &ForgeObject| {
            let role = o.prop().map(|p| p.role).filter(|r| acts(*r))?;
            let (_, half) = o.bounds();
            Some(Pad { role, at: o.position(), forward: o.forward(), power: o.power(), channel: o.channel, half: Vec2::new(half.x, half.z) })
        };
        Self {
            list: map.objects.iter().filter_map(pad).collect(),
            ladders: if building { map.objects.iter().flat_map(ForgeObject::ladders).collect() } else { Vec::new() },
            source: 0,
        }
    }

    /// Is someone at `feet` in a kill field?
    pub fn kills(&self, feet: Vec3) -> bool {
        self.list.iter().filter(|p| p.role == Role::Kill).any(|p| {
            let o = feet - p.at;
            o.x.abs() < p.half.x && o.z.abs() < p.half.y && (-0.6..KILL_HEIGHT).contains(&o.y)
        })
    }

    /// The teleporter one on `pad`'s channel leads to: the next in the list, round again.
    fn exit(&self, index: usize) -> Option<&Pad> {
        let here = &self.list[index];
        let same = |p: &&Pad| p.role == Role::Teleporter && p.channel == here.channel;
        self.list[index + 1..].iter().find(same).or_else(|| self.list[..index].iter().find(same))
    }

    /// The pad someone at `feet` is standing on (or, for a lift, in).
    fn under(&self, feet: Vec3) -> Option<(usize, &Pad)> {
        self.list.iter().enumerate().filter(|(_, p)| p.role != Role::Kill).find(|(_, p)| {
            let o = feet - p.at;
            match p.role {
                Role::Lift => o.xz().length() < PAD_RADIUS && (-0.3..LIFT_HEIGHT * p.power).contains(&o.y),
                Role::Booster => o.x.abs() < p.half.x && o.z.abs() < p.half.y && (-0.3..0.6).contains(&o.y),
                _ => o.xz().length() < PAD_RADIUS && (-0.3..0.7).contains(&o.y),
            }
        })
    }

    /// Lets the pad under a player act on them. Returns where a teleporter took them, with
    /// the way they come out facing.
    pub fn act(&self, feet: Vec3, mover: &mut Mover, dt: f32) -> Option<(Vec3, f32)> {
        mover.pad_rest = (mover.pad_rest - dt).max(0.0);
        let (index, pad) = self.under(feet)?;
        let throw = |height: f32| (2.0 * PULL * height * pad.power).sqrt();
        match pad.role {
            Role::JumpPad if mover.vertical <= 1.0 => {
                mover.vertical = throw(JUMP_HEIGHT);
                mover.grounded = false;
            }
            Role::Cannon if mover.vertical <= 1.0 => {
                mover.vertical = throw(CANNON_HEIGHT);
                mover.push = pad.forward.with_y(0.0) * CANNON_SPEED * pad.power.sqrt();
                mover.grounded = false;
            }
            Role::Lift => {
                mover.vertical = mover.vertical.max((mover.vertical + 40.0 * dt).min(LIFT_SPEED));
                mover.grounded = false;
            }
            Role::Booster => mover.push = pad.forward.with_y(0.0) * BOOST_SPEED * pad.power,
            // Standing on the one you came out of does nothing until you step off it.
            Role::Teleporter if mover.pad_rest > 0.0 => mover.pad_rest = mover.pad_rest.max(0.3),
            Role::Teleporter => {
                let out = self.exit(index)?;
                mover.pad_rest = TELEPORT_REST;
                return Some((out.at + Vec3::Y * 0.12, f32::atan2(-out.forward.x, -out.forward.z)));
            }
            _ => {}
        }
        None
    }
}

/// Every machine: reads the pads whenever a match on another forged map starts. (While
/// building, `forge` keeps them up to date instead.)
pub fn read_pads(mut commands: Commands, rules: Res<Rules>, pads: Option<Res<Pads>>) {
    if rules.forging {
        return;
    }
    let source = rules.forge.as_ref().map_or(0, |f| Arc::as_ptr(f) as usize);
    match (&rules.forge, pads) {
        (Some(_), Some(pads)) if pads.source == source => {}
        (Some(map), _) => commands.insert_resource(Pads { source, ..Pads::read(map, false) }),
        (None, Some(_)) => commands.remove_resource::<Pads>(),
        (None, None) => {}
    }
}

/// Do these rules have pads that give things?
pub fn gives(rules: &Rules) -> bool {
    !rules.forging
        && rules.custom.as_ref().is_none_or(|v| v.is_on(super::Opt::MapGuns))
        && rules.forge.as_ref().is_some_and(|map| map.objects.iter().any(|o| o.prop().is_some_and(|p| p.role.has_timer())))
}

/// Authority: puts a stock on every pad that gives something, once a match.
pub fn place_offers(mut commands: Commands, rules: Res<Rules>, statics: Res<Statics>, state: Res<MatchState>, spots: Query<(), With<LootSpot>>) {
    if state.phase == Phase::Lobby || !spots.is_empty() || !gives(&rules) {
        return;
    }
    let Some(map) = &rules.forge else { return };
    for object in &map.objects {
        let Some(role) = object.prop().map(|p| p.role).filter(|r| r.has_timer()) else { continue };
        let at = object.position();
        let at = at.with_y(statics.support(at.x, at.z, at.y + 0.3).max(at.y));
        let every = TIMERS.get(object.timer as usize).copied().unwrap_or(30.0);
        commands.spawn((MatchEntity, LootSpot { at, tier: Tier::Uncommon, wait: 0.0, stocked: None, offer: Some(Offer { role, value: object.value, every }) }));
    }
}

/// Authority: everyone hears a pad go off, and it counts as noise nobody has to have made.
pub fn hear_pads(time: Res<Time>, pads: Option<Res<Pads>>, players: Query<(&Player, &Transform, &Health)>, mut fx: MessageWriter<FxEvent>, mut heard: Local<Vec<(u8, f32)>>) {
    let Some(pads) = pads else { return };
    let now = time.elapsed_secs();
    heard.retain(|(_, until)| *until > now);
    for (player, transform, health) in &players {
        if !health.alive() || player.form != 0 || heard.iter().any(|(id, _)| *id == player.id) {
            continue;
        }
        if let Some((_, pad)) = pads.under(transform.translation) {
            let sfx = match pad.role {
                Role::Teleporter => Sfx::Radar,
                Role::Lift | Role::Booster => Sfx::Throw,
                _ => Sfx::Jump,
            };
            heard.push((player.id, now + if pad.role == Role::Lift { 1.5 } else { 0.7 }));
            fx.write(FxEvent::Sound { sfx, at: Some(pad.at) });
        }
    }
}
