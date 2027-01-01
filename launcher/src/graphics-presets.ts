import { consoleSettingsFor, valuesAfter, valuesBefore } from './console-look'
import { advancedEngineFields, graphicsTabFields, postfxFields, upscalingTabFields, worldFields } from './controls'
import { t } from './i18n'
import { flushSettingWrites, refreshSettings, saveConfig } from './persistence'
import { consoleTooHeavy, type LookId, outputFor, type Pc, planConsole, planLooks, recommendedLook } from './pc-looks'
import { planEngine } from './pc-engine'
import type { Tuning } from './play-advice'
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
  const ramGb = state.hardware?.ramBytes ? state.hardware.ramBytes / 2 ** 30 : null
  const chosen = state.config.launch.resolution
  // Linux profiles inherit the size from their runner unless it is set here.
  const output = chosen !== 'default' || state.config.linux ? ''
    : outputFor(screenSize(), vramGb, gpu, state.definitions.get('resolution')?.choices ?? [])
  const lines = Number((output || chosen).split('x')[1]) || 1080
  return { pc: { gpu, nvidia: isNvidiaGpu(), vramGb, ramGb, cores: state.hardware?.logicalCores ?? 0, lines, largeCard: !!state.config.launch.largeCard && vramGb !== null && vramGb >= 10 }, output }
}

// What play on this PC has taught Beddie, look by look. Another card starts afresh.
const tuningKey = 'beddie.tuning'
function tunings(): Partial<Record<LookId, Tuning>> {
  try {
    const saved = JSON.parse(localStorage.getItem(tuningKey) ?? 'null')
    const looks: Partial<Record<LookId, Tuning>> = saved?.card === tuningCard() && saved.looks ? saved.looks : {}
    // Until 2.4.1 textures were the first thing taken away. They are the last now,
    // so what was learned then about them alone is not kept.
    if (!saved?.texturesLast) for (const look of Object.values(looks)) delete look?.texture
    return Object.fromEntries(Object.entries(looks).filter(([, look]) => look && Object.keys(look).length))
  } catch { return {} }
}

function tuningCard(): string {
  return `${state.hardware?.gpu} ${state.hardware?.vramBytes}`
}

function saveTuning(id: LookId, tuning: Tuning | undefined): void {
  const looks = { ...tunings(), [id]: tuning }
  try { localStorage.setItem(tuningKey, JSON.stringify({ card: tuningCard(), looks, texturesLast: true })) } catch { /* the settings still apply */ }
}

const lookLabels: Record<LookId, string> = { smooth: 'Smooth', balanced: 'Balanced', sharp: 'Sharp', console: 'Console' }

function graphicsPresets() {
  const { pc, output } = thisPc()
  const recommended = recommendedLook(pc)
  const learned = tunings()
  return [...planLooks(pc), planConsole(pc)].map(plan => {
    const look = { ...plan, ...learned[plan.id] }
    const settings: Values = {
      upscaler: look.provider, upscaler_mode: look.mode, frame_generator: look.provider, frame_generation: look.frameGeneration,
      frame_rate: look.fps, ray_reconstruction: look.rayReconstruction,
      texture_detail: look.texture, draw_scale: look.draw, crowd_density: look.population, traffic_density: look.population, ray_detail: look.rays,
      motion_blur: look.blur, depth_of_field: look.blur,
    }
    if (pc.nvidia) settings.reflex = look.id === 'console' ? 'boost' : 'on'
    if (look.id === 'console') Object.assign(settings, consoleSettingsFor(!!pc.largeCard, pc.vramGb, look.rayReconstruction === 'on'))
    const overrides = presetOverrides()
    const excluded = overrides.map(([key, value]) =>
      t('{0}: {1}', t(state.definitions.get(key)?.label ?? key), formatChoiceLabel(value)))
    for (const [key] of overrides) delete settings[key]
    const launch: Partial<LaunchOptions> = { console: look.console }
    if (look.provider === 'dlss') launch.useMfgUnlocker = true
    if (output) launch.resolution = output
    const upscaler = `${look.provider.toUpperCase()} ${look.mode === 'native' && look.provider === 'fsr' ? t('Native') : formatChoiceLabel(look.mode)}`
    const description = [
      ...(output ? [formatChoiceLabel(output)] : []),
      look.console === 'series-s' ? 'Series S' : 'Series X',
      ...('upscaler' in settings && 'upscaler_mode' in settings ? [upscaler] : []),
      ...('frame_rate' in settings ? [`${t('FPS cap')} ${look.fps}`] : []),
      ...('frame_generation' in settings ? [`${t('Frame generation')}: 2×`] : []),
      t('Textures {0}', formatChoiceLabel(look.texture)),
      t('Draw distance {0}', look.draw), t('Crowds and traffic {0}', look.population),
      t('Motion blur and depth of field {0}', formatChoiceLabel(look.blur)),
      ...(look.id === 'console' ? [t('Community settings by {0}', '@h4nkick')] : []),
      ...(excluded.length ? [t('Unchanged by preset · {0}', excluded.join(', '))] : []),
    ].join(' · ')
    const tags = [
      ...('upscaler' in settings && 'upscaler_mode' in settings ? [upscaler] : []),
      t('Textures {0}', formatChoiceLabel(look.texture)),
      t('Crowds and traffic {0}', look.population), t('Draw distance {0}', look.draw),
    ]
    return { id: look.id, label: lookLabels[look.id], recommended: look.id === recommended, tooHeavy: look.id === 'console' && consoleTooHeavy(pc), tuned: !!learned[look.id], description, tags, launch, settings }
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

function applyPreset({ launch, settings }: GraphicsPreset, label?: string): void {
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

// The console look alone changes the engine's untested settings. The values it
// replaces are kept, and go back when another look is picked.
const beforeConsoleKey = 'beddie.beforeConsole'
let beforeConsole: Values | undefined

function keptBefore(): Values | undefined {
  if (beforeConsole) return beforeConsole
  try { return JSON.parse(localStorage.getItem(beforeConsoleKey) ?? 'null') ?? undefined } catch { return undefined }
}

function enterConsole(preset: GraphicsPreset): GraphicsPreset {
  // (What an earlier version kept lacks the settings the look has gained since.)
  const all = { ...valuesBefore(settingValue), ...keptBefore() }
  if (Object.keys(all).length !== Object.keys(keptBefore() ?? {}).length) {
    beforeConsole = all
    try { localStorage.setItem(beforeConsoleKey, JSON.stringify(all)) } catch { /* session only */ }
  }
  return preset
}

function leaveConsole(preset: GraphicsPreset): GraphicsPreset {
  const before = keptBefore()
  if (!before) return preset
  beforeConsole = undefined
  try { localStorage.removeItem(beforeConsoleKey) } catch { /* session only */ }
  return { ...preset, settings: { ...valuesAfter(before, settingValue), ...preset.settings } }
}

function applyGraphicsPreset(id: string): void {
  const preset = graphicsPresets().find(item => item.id === id)
  if (!preset || state.hardwarePending) return
  applyPreset(id === 'console' ? enterConsole(preset) : leaveConsole(preset), preset.label)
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
  // A new installation on a small card starts with the mode made for it.
  if (planEngine(thisPc().pc.vramGb, null).smallCard) state.config.launch.smallCard = true
  applyGraphicsPreset(look.id)
}

/** The settings of one suggestion, by their names in settings.ini. */
function tuningSettings(change: Tuning): Values {
  const names = { mode: ['upscaler_mode'], fps: ['frame_rate'], frameGeneration: ['frame_generation'], texture: ['texture_detail'],
    draw: ['draw_scale'], population: ['crowd_density', 'traffic_density'],
    rays: ['ray_detail'] } as const
  const pins = presetOverrides().map(([key]) => key)
  return Object.fromEntries((Object.keys(change) as (keyof Tuning)[])
    .flatMap(key => names[key].map(name => [name, change[key]!] as const))
    .filter(([name]) => !pins.includes(name as typeof pins[number])))
}

/** Whether one of Beddie's looks is in use, rather than settings of the player's own. */
const usesLook = (): boolean => graphicsPresets().some(matchesPreset)

/** Applies a suggestion to the look in use, which keeps it, or else to the player's own settings. Returns what takes it back. */
function applyTuning(change: Tuning): () => void {
  const current = graphicsPresets().find(matchesPreset)
  if (!current) {
    const settings = tuningSettings(change)
    const before = Object.fromEntries(Object.keys(settings).map(key => [key, settingValue(key)]))
    const apply = (settings: Values): void => {
      applyPreset({ launch: {}, settings }, 'Settings')
      views.refreshSettingsViewPreservingFocus()
    }
    apply(settings)
    return () => apply(before)
  }
  const before = tunings()[current.id]
  saveTuning(current.id, { ...before, ...change })
  applyGraphicsPreset(current.id)
  return () => {
    saveTuning(current.id, before)
    applyGraphicsPreset(current.id)
  }
}

function undoTuning(): void {
  const current = graphicsPresets().find(matchesPreset)
  if (!current?.tuned) return
  saveTuning(current.id, undefined)
  applyGraphicsPreset(current.id)
}

export { applyTuning, graphicsSnapshot, thisPc, tuningSettings, undoTuning, usesLook }
export { applyGraphicsPreset, applyPreset, chooseFirstLook, graphicsPresets, matchesPreset, presetOverrides }
