import { advancedEngineFields, graphicsTabFields, postfxFields, upscalingTabFields, worldFields } from './controls'
import { t } from './i18n'
import { flushSettingWrites, refreshSettings, saveConfig } from './persistence'
import { type LookId, outputFor, type Pc, planLooks, recommendedLook } from './pc-looks'
import { formatChoiceLabel, isNvidiaGpu, settingValue } from './render'
import { state } from './state'
import { type LaunchOptions, type Values } from './types'
import { views } from './views'

type GraphicsPreset = {
  launch: Partial<LaunchOptions>
  settings: Values
}

function presetOverrides(): [string, string][] {
  const pins = state.config.linux?.pins
  if (!pins) return []
  return (['upscaler', 'upscaler_mode', 'frame_generation'] as const)
    .flatMap(key => pins[key] ? [[key, pins[key]]] : [])
}

/** Size of the screen the launcher is on, in real pixels. */
function screenSize(): { width: number; height: number } {
  const ratio = window.devicePixelRatio || 1
  return { width: Math.round(window.screen.width * ratio), height: Math.round(window.screen.height * ratio) }
}

/** What the launcher knows about this PC, and the output to set when the player has not chosen one. */
function thisPc(): { pc: Pc; output: string } {
  const gpu = state.hardware?.gpu ?? ''
  const vramGb = state.hardware?.vramBytes ? state.hardware.vramBytes / 2 ** 30 : null
  const chosen = state.config.launch.resolution
  // Linux profiles inherit the size from their runner unless it is set here.
  const output = chosen !== 'default' || state.config.linux ? ''
    : outputFor(screenSize(), vramGb, gpu, state.definitions.get('resolution')?.choices ?? [])
  const lines = Number((output || chosen).split('x')[1]) || 1080
  return { pc: { gpu, nvidia: isNvidiaGpu(), vramGb, cores: state.hardware?.logicalCores ?? 0, lines }, output }
}

const lookLabels: Record<LookId, string> = { smooth: 'Smooth', balanced: 'Balanced', sharp: 'Sharp' }

function graphicsPresets() {
  const { pc, output } = thisPc()
  const recommended = recommendedLook(pc)
  return planLooks(pc).map(look => {
    const settings: Values = {
      upscaler: look.provider, upscaler_mode: look.mode, frame_generator: look.provider, frame_generation: look.frameGeneration,
      frame_rate: look.fps, ray_reconstruction: look.rayReconstruction,
      texture_detail: look.texture, draw_scale: look.draw, crowd_density: look.population, traffic_density: look.population,
      motion_blur: look.blur, depth_of_field: look.blur,
    }
    if (pc.nvidia) settings.reflex = 'on'
    const overrides = presetOverrides()
    const excluded = overrides.map(([key, value]) =>
      t('{0}: {1}', t(state.definitions.get(key)?.label ?? key), formatChoiceLabel(value)))
    for (const [key] of overrides) delete settings[key]
    const launch: Partial<LaunchOptions> = { console: look.console }
    if (look.provider === 'dlss') launch.useMfgUnlocker = true
    if (output) launch.resolution = output
    const upscaler = `${look.provider.toUpperCase()} ${look.mode === 'native' && look.provider === 'fsr' ? t('Native') : formatChoiceLabel(look.mode)}`
    const fg = look.frameGeneration === 'off' ? '' : 'FG 2×'
    const description = [
      ...(output ? [formatChoiceLabel(output)] : []),
      look.console === 'series-s' ? 'Series S' : 'Series X',
      ...('upscaler' in settings && 'upscaler_mode' in settings ? [upscaler] : []),
      ...('frame_rate' in settings ? [`${t('FPS cap')} ${look.fps}`] : []),
      ...('frame_generation' in settings ? [`${t('Frame generation')}: ${fg ? '2×' : t('Off')}`] : []),
      t('Textures {0}', formatChoiceLabel(look.texture)),
      t('Draw distance {0}', look.draw), t('Crowds and traffic {0}', look.population),
      t('Motion blur and depth of field {0}', formatChoiceLabel(look.blur)),
      ...(excluded.length ? [t('Unchanged by preset · {0}', excluded.join(', '))] : []),
    ].join(' · ')
    const tags = [
      ...('frame_rate' in settings ? [look.fps + ' FPS'] : []),
      ...('frame_generation' in settings && fg ? [fg] : []),
      ...('upscaler' in settings && 'upscaler_mode' in settings ? [upscaler] : []),
    ]
    return { id: look.id, label: lookLabels[look.id], recommended: look.id === recommended, description, tags, launch, settings }
  })
}

// Keep the choices a look does not make alongside it, so changing any graphics row also clears it.
function graphicsSnapshot(): string {
  return JSON.stringify([...graphicsTabFields, ...postfxFields, ...upscalingTabFields, ...worldFields, ...advancedEngineFields]
    .map(key => key in state.config.launch ? state.config.launch[key as keyof LaunchOptions] : settingValue(key)))
}

const snapshotKey = 'vodka.graphicsPreset'
let snapshot: string | null = null
function matchesPreset({ launch, settings }: GraphicsPreset): boolean {
  if (state.hardwarePending) return false
  if (!snapshot) {
    try { snapshot = localStorage.getItem(snapshotKey) } catch { /* session only */ }
  }
  return (!snapshot || snapshot === graphicsSnapshot()) &&
    Object.entries(launch).every(([key, value]) => state.config.launch[key as keyof LaunchOptions] === value) &&
    Object.entries(settings).every(([key, value]) => settingValue(key) === value)
}

function applyPreset({ launch, settings }: GraphicsPreset, label: string): void {
  if (Object.keys(launch).length) {
    Object.assign(state.config.launch, launch)
    void saveConfig().catch(() => undefined) // saveConfig reports the error.
  }
  for (const [key, value] of Object.entries(settings)) {
    state.pendingSettingWrites[key] = value
    if (value === 'default') delete state.values[key]
    else state.values[key] = value
  }
  void flushSettingWrites(label)
}

function applyGraphicsPreset(id: string): void {
  const preset = graphicsPresets().find(item => item.id === id)
  if (!preset || state.hardwarePending) return
  applyPreset(preset, preset.label)
  snapshot = graphicsSnapshot()
  try { localStorage.setItem(snapshotKey, snapshot) } catch { /* session only */ }
  views.refreshSettingsViewPreservingFocus()
}

// A new installation starts on the look worked out for its PC. Anything the
// player has already chosen, here or in settings.ini, is left alone.
async function chooseFirstLook(): Promise<void> {
  const waiting = (): boolean => state.hardwarePending || !state.hardware?.vramBytes || !state.ready ||
    state.firstRunPending || !!state.process?.active || !!state.config.linux
  try { if (localStorage.getItem(snapshotKey)) return } catch { return }
  // Judge by what is on disk, never by an empty list that failed to load.
  if (waiting() || !await refreshSettings() || waiting()) return
  const look = graphicsPresets().find(item => item.recommended)
  if (!look || state.config.launch.console !== state.boot.defaultLaunch.console ||
      Object.keys(look.settings).some(key => settingValue(key) !== 'default')) return
  applyGraphicsPreset(look.id)
}

export { applyGraphicsPreset, chooseFirstLook, graphicsPresets, matchesPreset, presetOverrides }
