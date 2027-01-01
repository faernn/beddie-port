import {
  advancedEngineFields, advancedOverrideFields, dualsenseFields, gameTabLaunchFields,
  gameTabPathKeys, graphicsTabFields, keybindGroups, postfxFields, settingsTabs, upscalingTabFields, worldFields,
} from '../../controls'
import type { Definition, SettingsTab } from '../../types'
import { bindingDefaults } from './bindings'

export type Section = { id: SettingsTab; label: string; keys: string[] }

export function settingsSections(definitions: Iterable<Definition>, overrides: readonly string[] = []): Section[] {
  const sections: Record<SettingsTab, string[]> = {
    graphics: graphicsTabFields,
    upscaling: upscalingTabFields,
    // (Not one of worldFields: a look neither sets it nor is undone by it.)
    quality: [...worldFields, 'smallCard', 'largeCard', 'cleanPicture', 'fastCpu'],
    effects: postfxFields,
    keybinds: [...Object.keys(bindingDefaults), ...keybindGroups.flatMap(group => group.actions.map(action => action.key))],
    controller: dualsenseFields,
    game: ['language', 'uiScale', 'theme', 'palette', 'version', 'rememberWindowState', 'desktopShortcut', ...overrides.map(id => 'runner-' + id), ...gameTabLaunchFields],
    folders: [...gameTabPathKeys, 'importSaves', 'driverProfile'],
    advanced: [...advancedEngineFields, ...advancedOverrideFields, 'shaderReplace'],
    experimental: [...definitions].filter(def => def.advanced).map(def => def.key),
  }
  return settingsTabs.map(tab => ({ ...tab, keys: sections[tab.id] }))
}

// Only When::Start settings must wait for another launch. When::Reset
// settings can also take effect when the game recreates its renderer.
export const startOnly = new Set([
  'resolution', 'hdr', 'depth_of_field', 'vignette', 'aim_vignette', 'dark_edges',
  'heat_haze', 'ray_detail', 'match_refresh', 'block_overlays', 'reflection_quality', 'prompts',
])

// What an everyday player changes. Everything else waits behind "Advanced settings" and still turns up in search.
export const everydayTabs: ReadonlySet<SettingsTab> = new Set(['graphics', 'upscaling', 'quality', 'keybinds', 'controller', 'game'])
const everydayKeys = new Set([
  'resolution', 'display_mode', 'hdr', 'vsync', 'match_refresh', 'block_overlays', 'frame_rate', 'frame_pacing', 'perfOverlay',
  'upscaler', 'upscaler_mode', 'upscaler_sharpening', 'frame_generation',
  'texture_detail', 'draw_scale', 'crowd_density', 'traffic_density', 'smallCard', 'largeCard', 'cleanPicture', 'fastCpu',
  'language', 'uiScale', 'desktopShortcut', 'gameLanguage', 'skipIntro', 'rainFix',
])

export function isAdvancedKey(section: SettingsTab, key: string): boolean {
  return section !== 'keybinds' && section !== 'controller' && !key.startsWith('runner-') && !everydayKeys.has(key)
}
