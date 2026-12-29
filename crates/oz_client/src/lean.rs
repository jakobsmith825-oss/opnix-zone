//! The light on everything, for as little as it can be had.
//!
//! Bevy's own shader can do glass, clear coats and brushed metal, and asks every pixel about all
//! of them. Nothing here is made of those, and on a small graphics card the light is most of a
//! frame. So `lean.wgsl` works out what is left, the same to look at, and takes the place of
//! Bevy's under every `StandardMaterial` ([`LeanPlugin`]) and under [`crate::surfaces`].
//! A material of one's own imports `oz_client::lean::painted` for its light.
//!
//! A lamp's `radius` is how soft its middle is: nothing nearer than that gets much brighter.
//!
//! What it leaves out: normal, roughness, glow and occlusion pictures on a `StandardMaterial`,
//! transmission, clear coat, anisotropy, light maps and environment maps. Irradiance volumes it has.

use bevy::{asset::{load_internal_asset, weak_handle}, pbr::{PBR_SHADER_HANDLE, ShadowFilteringMethod}, prelude::*};

const LEAN: Handle<Shader> = weak_handle!("5e2f0c1b-7a94-4c3d-8f16-2b9a60d47e31");

pub struct LeanPlugin;

impl Plugin for LeanPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, LEAN, "lean.wgsl", Shader::from_wgsl);
        load_internal_asset!(app, PBR_SHADER_HANDLE, "standard.wgsl", Shader::from_wgsl);
        app.add_systems(PostUpdate, soften);
    }
}

/// The edges of shadows: softened by many looks where there is time for it, by one where not.
fn soften(mut commands: Commands, worth: Option<Res<crate::pace::Worth>>, cameras: Query<(Entity, Option<&ShadowFilteringMethod>), With<Camera3d>>) {
    let want = if worth.is_some_and(|w| w.level < 2) { ShadowFilteringMethod::Hardware2x2 } else { ShadowFilteringMethod::Gaussian };
    for (e, now) in &cameras {
        if now != Some(&want) {
            commands.entity(e).insert(want);
        }
    }
}
