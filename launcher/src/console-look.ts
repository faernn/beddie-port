// Beddie's fourth look: close to the PS5 Pro's picture, for cards with room.
//
// The values are the community preset @h4nkick published for VODKA 0.7.6 and
// Tequila 0.3.0-pre on RTX cards, which shares most of its lines with the
// "PS5 Pro" preset of larp-more-better. Left out: the three settings nothing in
// the game was found to read (texture_quality, desired_fps and
// graphics_quality_preset). Changed: 2x frame generation and a cap under it, as
// in every look of Beddie's.

/** Quality settings the engine lists as untested. Only this look sets them. */
export const consoleSettings: Readonly<Record<string, string>> = {
  bvh_quality: 'ultra', rt_directional_shadows: 'low', rt_lod_light_shadows: 'on', rt_dynamic_shadows: 'on',
  global_illumination_quality: 'high', reflection_quality: 'high', mirror_quality: 'high',
  directional_shadow_quality: 'medium', local_shadow_quality: 'low', shadow_soft_shadows: 'low',
  directional_screen_space_shadow_quality: '0', lighting_quality: 'high', particle_quality: 'high',
  subsurface_scatter_quality: 'high', tessellation: 'high', volumetrics_quality: 'medium', water_quality: 'high',
  async_compute_enabled: 'on', damage_models_enabled: 'on', decal_quality: 'high', decoration_resolution_shift: '0',
  deepsurface_quality: 'high', fur_display_quality: 'high', hair_gpu_memory_budget: 'high',
  hair_simulation_quality: 'high', texture_streaming_quality: 'medium', ped_max_texture_quality: 'high',
  ped_prop_max_texture_quality: 'high', pom_quality: 'high', shadow_alpha_shadow_quality: 'high',
  shadow_alpha_tinted_shadows: 'on', shadow_grass_shadows: 'high', shadow_long_shadows: 'on',
  shadow_particle_shadows: 'on', tree_tessellation_enabled: 'off', vehicle_max_texture_quality: 'ultra',
  vehicle_hd_count: '2', volumetrics_lighting_quality: 'medium', volumetrics_raymarch_resolution_unclamped: 'off',
  water_lighting_quality: 'high', water_simulation_quality: 'high', water_surface_wave_sim_quality: 'high',
  weapon_max_texture_quality: 'medium', map_msaa: 'on', vrs_enabled: 'off', timecycle_quality: 'medium',
}

/**
 * What the look sets otherwise in the mode for large cards, after the PS5 Pro
 * preset of Tequila 1.1.0: whole shadow maps, for the rays of this look leave
 * the sun and the lamps to them, and people, clothes and weapons as sharp as
 * on the console.
 */
const proSettings: Readonly<Record<string, string>> = {
  directional_shadow_quality: 'high', local_shadow_quality: 'high', shadow_soft_shadows: 'high',
  ped_max_texture_quality: 'ultra', ped_prop_max_texture_quality: 'ultra', weapon_max_texture_quality: 'high',
}

// Until 2.4.1 the look also set these. They broke the picture: cut shadows,
// coarse blocks, flickering trees, and fog that does not fit DLSS.
const formerSettings: Readonly<Record<string, string>> = {
  directional_screen_space_shadow_quality: '2', tree_tessellation_enabled: 'on',
  volumetrics_raymarch_resolution_unclamped: 'on', vrs_enabled: 'on',
}

type Values = Record<string, string>

/** Values of the look beyond those above, by how much memory the card has. */
const byCard = { texture_streaming_quality: 'high', raw_reflections: 'on' }

/**
 * The settings of the look on a PC. `large`: the mode for large cards is on.
 * `rays`: DLSS with Ray Reconstruction draws the reflections.
 */
export function consoleSettingsFor(large: boolean, vramGb: number | null, rays: boolean): Values {
  const vram = vramGb ?? 0
  return {
    ...consoleSettings, ...(large ? proSettings : {}),
    // The larger pool of textures begins at 14 GB.
    ...(large && vram >= 14 ? { texture_streaming_quality: byCard.texture_streaming_quality } : {}),
    ...(large && rays && vram >= 11 ? { raw_reflections: byCard.raw_reflections } : {}),
  }
}

const sets: Readonly<Values>[] = [consoleSettings, proSettings, formerSettings, byCard]
const keys = [...new Set(sets.flatMap(Object.keys))]
const ours = (key: string, value: string): boolean => sets.some(set => set[key] === value)

/** What the settings above were before the look came on, to put back after it. */
export function valuesBefore(current: (key: string) => string): Values {
  return Object.fromEntries(keys.map(key => [key, current(key)]))
}

/** The ones to put back: a value the player has changed since is theirs. */
export function valuesAfter(before: Values, current: (key: string) => string): Values {
  return Object.fromEntries(Object.entries(before)
    .filter(([key, value]) => ours(key, current(key)) && value !== current(key)))
}
