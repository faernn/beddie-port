// Beddie's fourth look: close to the PS5 Pro's picture, for cards with room.
//
// The values are the community preset @h4nkick published for VODKA 0.7.6 and
// Tequila 0.3.0-pre on RTX cards, which shares most of its lines with the
// "PS5 Pro" preset of larp-more-better. Left out: the three settings nothing in
// the game was found to read (texture_quality, desired_fps and
// graphics_quality_preset). Changed: 2x frame generation and a cap under it, as
// in every look of Beddie's, and tessellated trees off, as larp-more-better 0.6.1 has
// them in its own PS5 Pro preset.

/** Quality settings the engine lists as untested. Only this look sets them. */
export const consoleSettings: Readonly<Record<string, string>> = {
  bvh_quality: 'ultra', rt_directional_shadows: 'low', rt_lod_light_shadows: 'on', rt_dynamic_shadows: 'on',
  global_illumination_quality: 'high', reflection_quality: 'high', mirror_quality: 'high',
  directional_shadow_quality: 'medium', local_shadow_quality: 'low', shadow_soft_shadows: 'low',
  directional_screen_space_shadow_quality: '2', lighting_quality: 'high', particle_quality: 'high',
  subsurface_scatter_quality: 'high', tessellation: 'high', volumetrics_quality: 'medium', water_quality: 'high',
  async_compute_enabled: 'on', damage_models_enabled: 'on', decal_quality: 'high', decoration_resolution_shift: '0',
  deepsurface_quality: 'high', fur_display_quality: 'high', hair_gpu_memory_budget: 'high',
  hair_simulation_quality: 'high', texture_streaming_quality: 'medium', ped_max_texture_quality: 'high',
  ped_prop_max_texture_quality: 'high', pom_quality: 'high', shadow_alpha_shadow_quality: 'high',
  shadow_alpha_tinted_shadows: 'on', shadow_grass_shadows: 'high', shadow_long_shadows: 'on',
  shadow_particle_shadows: 'on', tree_tessellation_enabled: 'off', vehicle_max_texture_quality: 'ultra',
  vehicle_hd_count: '2', volumetrics_lighting_quality: 'medium', volumetrics_raymarch_resolution_unclamped: 'on',
  water_lighting_quality: 'high', water_simulation_quality: 'high', water_surface_wave_sim_quality: 'high',
  weapon_max_texture_quality: 'medium', map_msaa: 'on', vrs_enabled: 'on', timecycle_quality: 'medium',
}

type Values = Record<string, string>

/** What the settings above were before the look came on, to put back after it. */
export function valuesBefore(current: (key: string) => string): Values {
  return Object.fromEntries(Object.keys(consoleSettings).map(key => [key, current(key)]))
}

/** The ones to put back: a value the player has changed since is theirs. */
export function valuesAfter(before: Values, current: (key: string) => string): Values {
  return Object.fromEntries(Object.entries(before)
    .filter(([key, value]) => current(key) === consoleSettings[key] && value !== consoleSettings[key]))
}
