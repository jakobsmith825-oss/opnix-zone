// `StandardMaterial`, under the light of `lean.wgsl`: a colour, a picture for it if it has one,
// how rough and how metallic, and what it gives off. Put in the place of Bevy's own.

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_bindings::mesh,
    mesh_view_bindings::view,
    pbr_bindings,
    pbr_functions::{alpha_discard, prepare_world_normal},
    pbr_types,
}
#import oz_client::lean::{Skin, Seen, painted}

#ifdef BINDLESS
#import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d}
#endif

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
#ifdef BINDLESS
    let slot = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    let it = &pbr_bindings::material_array[pbr_bindings::material_indices[slot].material];
#else
    let it = &pbr_bindings::material;
#endif
    let flags = (*it).flags;
    var color = (*it).base_color;
#ifdef VERTEX_COLORS
    color *= in.color;
#endif
#ifdef VERTEX_UVS_A
    if ((flags & pbr_types::STANDARD_MATERIAL_FLAGS_BASE_COLOR_TEXTURE_BIT) != 0u) {
        let uv = ((*it).uv_transform * vec3<f32>(in.uv, 1.0)).xy;
#ifdef BINDLESS
        color *= textureSampleBias(bindless_textures_2d[pbr_bindings::material_indices[slot].base_color_texture], bindless_samplers_filtering[pbr_bindings::material_indices[slot].base_color_sampler], uv, view.mip_bias);
#else
        color *= textureSampleBias(pbr_bindings::base_color_texture, pbr_bindings::base_color_sampler, uv, view.mip_bias);
#endif
    }
#endif
    var cut = pbr_types::standard_material_new();
    cut.flags = flags;
    cut.alpha_cutoff = (*it).alpha_cutoff;
    color = alpha_discard(cut, color);

    let n = prepare_world_normal(in.world_normal, (flags & pbr_types::STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u, is_front);
    let skin = Skin(color, (*it).emissive, (*it).reflectance, (*it).metallic, (*it).perceptual_roughness, flags);
    var out: FragmentOutput;
    out.color = painted(skin, Seen(in.position, in.world_position, n, normalize(n), in.instance_index));
    return out;
}
