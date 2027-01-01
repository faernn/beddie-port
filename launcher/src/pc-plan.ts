// The box on Play with what Beddie chose for this PC, next to what is set now.
// It changes nothing until its button is pressed.
import { applyGraphicsPreset, graphicsPresets } from './graphics-presets'
import { getLanguage, t } from './i18n'
import { planEngine } from './pc-engine'
import { compactGpuName, el, formatChoiceLabel, settingValue, tx } from './render'
import { state } from './state'
import { esc } from './ui'
import './pc-plan.css'

const FIRST = ['upscaler', 'upscaler_mode', 'frame_rate', 'frame_generation', 'texture_detail', 'draw_scale', 'crowd_density', 'traffic_density']

type Row = { label: string; value: string; yours?: string }

const gigabytes = (bytes: number | null | undefined): number | null => bytes ? bytes / 2 ** 30 : null
const enginePlan = () => planEngine(gigabytes(state.hardware?.vramBytes), gigabytes(state.hardware?.ramBytes), state.config.launch.largeCard)

function planRows(): Row[] {
  const look = graphicsPresets().find(item => item.recommended)
  if (!look) return []
  const engine = enginePlan()
  const { launch } = state.config
  const consoles = (value: string): string => value === 'series-x' ? 'Series X' : 'Series S'
  const row = (label: string, wanted: string, now: string, show: (value: string) => string): Row =>
    ({ label, value: show(wanted), ...(wanted === now ? {} : { yours: show(now) }) })
  const choice = (value: string): string => value === 'default' ? t('Auto') : formatChoiceLabel(value)
  const number = (value: number): string => value.toLocaleString(getLanguage())
  const megabytes = (value: number | null): string => value === null ? t('Default') : `${number(value)} MB`
  const switched = (value: string): string => t(value === 'on' ? 'On' : 'Off')
  const label = (key: string): string => t(state.definitions.get(key)?.label ?? key)
  const rows = [row(t('Console Profile'), look.launch.console!, launch.console, consoles)]
  const output = look.launch.resolution ?? launch.resolution
  if (output !== 'default') rows.push(row(label('resolution'), output, launch.resolution, choice))
  // All the look sets, so that "in use" means the whole of it: what players know best first.
  const keys = [...new Set([...FIRST, ...Object.keys(look.settings)])].filter(key => look.settings[key])
  rows.push(...keys.map(key => row(label(key), look.settings[key], settingValue(key), choice)))
  if (look.launch.useMfgUnlocker) rows.push(row(t('Frame generation unlocker'), 'on', launch.useMfgUnlocker ? 'on' : 'off', switched))
  if (engine.smallCard) rows.push(row(t('6/8 GB mode'), 'on', launch.smallCard ? 'on' : 'off', switched))
  const asked = launch.streamBudget
  // (Under Wine the engine goes by other numbers.)
  if (!state.config.linux) rows.push({ label: t('Texture memory (Native)'), value: megabytes(engine.textureMb),
    ...(asked && asked !== engine.textureMb ? { yours: megabytes(asked) } : {}) })
  if (engine.cacheMb) {
    rows.push({ label: t('PC memory for textures (Native)'),
      value: engine.moreCacheMb ? t('{0} MB, up to {1} MB more while free', number(engine.cacheMb), number(engine.moreCacheMb)) : megabytes(engine.cacheMb) })
  }
  return rows
}

export function renderPcPlan(): string {
  const { hardware } = state
  if (!hardware?.vramBytes || !state.settingsLoaded || state.hardwarePending) return ''
  const rows = planRows()
  if (!rows.length) return ''
  const pc = [
    compactGpuName(hardware.gpu), `${Math.round(hardware.vramBytes / 2 ** 30)} GB VRAM`,
    ...(hardware.ramBytes ? [`${Math.round(hardware.ramBytes / 2 ** 30)} GB RAM`] : []),
    ...(hardware.logicalCores ? [t('{0} threads', hardware.logicalCores)] : []),
  ].join(' · ')
  const differs = rows.some(row => row.yours !== undefined)
  const title = tx('Settings chosen for your PC')
  return `<button type="button" class="pc-plan-box" popovertarget="pc-plan" aria-haspopup="dialog">
      <strong>${title}</strong><span>${differs ? tx('See what fits it') : tx('All in use')}</span>
    </button>
    <section class="pc-plan" id="pc-plan" popover role="dialog" aria-label="${title}">
      <header><strong>${title}</strong><span>${esc(pc)}</span></header>
      <dl>${rows.map(({ label, value, yours }) => `<div><dt>${esc(label)}</dt>
        <dd>${esc(value)}${yours === undefined ? '' : `<small>${tx('Yours: {0}', yours)}</small>`}</dd></div>`).join('')}</dl>
      <footer>${differs ? `<button type="button" class="btn sm primary" data-action="apply-pc-plan"${state.process?.active ? ' disabled' : ''}>${tx('Apply recommended')}</button>` : `<span>${tx('All in use')}</span>`}
        <button type="button" class="btn sm" popovertarget="pc-plan" popovertargetaction="hide">${tx('Close')}</button></footer>
    </section>`
}

/** The recommended look together with what belongs to the engine. */
export function applyPcPlan(): void {
  const look = graphicsPresets().find(item => item.recommended)
  if (!look || !state.hardware?.vramBytes || state.hardwarePending || state.process?.active) return
  const engine = enginePlan()
  const { launch } = state.config
  if (engine.smallCard) launch.smallCard = true
  // Empty, each engine takes its own: the native one the amount shown.
  if (!state.config.linux && launch.streamBudget !== engine.textureMb) launch.streamBudget = null
  el('pc-plan')?.hidePopover()
  applyGraphicsPreset(look.id) // saves the launch options too
}
