import { backendText } from '../backend-text'
import { icons, segmentedTitleControls } from '../controls'
import { updateFrameMetrics } from '../frameMetrics'
import { graphicsPresets, matchesPreset, presetOverrides } from '../graphics-presets'
import { getLanguage, t } from '../i18n'
import { beginPlaySession, readPlaySession, updatePlayAdvice } from '../play-coach'
import { renderPcPlan } from '../pc-plan'
import { playtimeText } from '../playtime'
import { renderPortwatchBox } from '../portwatch-invite'
import {
  compactGpuName,
  displayChoice,
  el,
  formatBytes,
  formatDuration,
  frameGenerationOptions,
  getFieldDimState,
  isNvidiaGpu,
  renderResolutionSelectHtml,
  renderSegmentedHtml,
  renderUpscalerModeSelectHtml,
  replaceContent,
  runtimeNote,
  selectedRuntimes,
  settingValue,
  tx,
} from '../render'
import { playWhenDone, shadersReady } from '../preparation'
import { ShaderStats } from '../shaderStats'
import { state } from '../state'
import { type LogLine, type ProcessKind } from '../types'
import { esc } from '../ui'
import { type Page, views } from '../views'
import { renderFitHint } from '../vram-fit'
import { renderMeasuredVram } from '../vram-measured'
import { firstRunSubtitle, renderFirstRunSetup, showFirstRun, updateFirstRunActions } from './first-run'

function resetLiveMetrics(kind: ProcessKind): void {
  state.telemetry = { startedAt: Date.now(), fps: null, frameMs: null }
  if (kind === 'play') {
    state.shaderResult = undefined
    beginPlaySession()
  }
  if (kind === 'shaders') {
    state.shaderStats = new ShaderStats()
    state.shaderResult = undefined
  }
}

function ingestLogMetrics(line: LogLine): void {
  const text = line.text
  if (state.process?.active && state.process.kind === 'play') {
    updateFrameMetrics(state.telemetry, text)
    readPlaySession(text)
  }
  if (state.process?.active && state.process.kind === 'shaders' && state.shaderStats.ingest(text)) updateShaderDrawer()
}

function updateShaderDrawer(): void {
  const result = el('shader-result')
  const summary = el('shader-result-text')
  if (result && summary) {
    result.hidden = !state.shaderResult || !!state.process?.active || (state.firstRunPending && state.shaderResult.interrupted)
    if (state.shaderResult) {
      const { done, total } = state.shaderStats
      const whole = !state.shaderResult.interrupted && (total == null || (done ?? 0) >= total)
      summary.textContent = whole ? t('The game is ready to play.') : t('Preparation stopped early. It picks up where it left off next time.')
      // The counts, for a bug report.
      summary.title = state.shaderStats.summary(state.shaderResult.interrupted, t, getLanguage())
    }
  }
  // A short memory, which comes and goes, is in the minutes left: a line of its
  // own moved the whole page each time.
  if (!isPreparing() || !state.process) return

  const msgEl = el('shader-msg')
  const pctEl = el('shader-pct')
  const eta = el('shader-eta')
  const track = el('shader-track')
  const fill = el('shader-fill')

  const done = state.process.done ?? state.shaderStats.done
  const total = state.process.total ?? state.shaderStats.total
  const hasDeterminate = done != null && total != null && total > 0
  const pct = hasDeterminate ? Math.min(100, Math.round((Math.min(done, total) / total) * 100)) : null
  const finishing = hasDeterminate && done >= total

  const step = finishing ? t('Almost ready') : hasDeterminate ? t('Getting the game ready') : t("Reading the game's files")
  if (msgEl) msgEl.textContent = step
  if (pctEl) {
    pctEl.textContent = pct == null ? '' : (pct / 100).toLocaleString(getLanguage(), { style: 'percent' })
  }
  const elapsed = state.telemetry.startedAt ? Date.now() - state.telemetry.startedAt : 0
  const minutes = hasDeterminate && done > 0 && elapsed > 0 ? Math.ceil(elapsed * (total - done) / done / 60_000) : null
  if (eta) {
    const left = finishing || !hasDeterminate ? '' : minutes == null ? t('Estimating…')
      : minutes <= 1 ? t('About a minute left') : t('About {0} minutes left', minutes.toLocaleString(getLanguage()))
    eta.textContent = [left, t('only needed once')].filter(Boolean).join(' · ')
  }
  const stage = state.tab === 'Play' ? el('prepare-about') : null
  if (stage) {
    const locale = getLanguage()
    stage.textContent = `${step}. ${t('Fewer stutters once this is done.')}`
    el('prepare-left')!.textContent = finishing || !hasDeterminate ? '—' : minutes == null ? t('Estimating…')
      : '~' + Math.max(1, minutes).toLocaleString(locale, { style: 'unit', unit: 'minute', unitDisplay: 'long' })
    el('prepare-elapsed')!.textContent = formatDuration(elapsed)
    el('prepare-count')!.textContent = hasDeterminate ? `${Math.min(done, total).toLocaleString(locale)} / ${total.toLocaleString(locale)}` : '—'
  }
  if (track && fill) {
    if (pct == null) track.removeAttribute('aria-valuenow')
    else track.setAttribute('aria-valuenow', String(pct))
    track.classList.toggle('indeterminate', !hasDeterminate)
    fill.style.width = pct != null ? `${pct}%` : '34%'
  }
}

function isPlaying(): boolean {
  return !!state.process?.active && state.process.kind === 'play'
}

function isPreparing(): boolean {
  return !!state.process?.active && state.process.kind === 'shaders'
}

/** Which face Play wears: the first run and a crash need room for their own text. */
export function playMode(): 'look' | 'playing' | 'preparing' | 'other' {
  if (isPlaying()) return 'playing'
  if (isPreparing()) return 'preparing'
  return showFirstRun() || state.process?.crash ? 'other' : 'look'
}

function playHeading(): [string, string] {
  if (isPlaying()) {
    const total = playtimeText()
    const subtitle = t('Changes here apply the next time you start the game. Press F10 in game to change settings now.')
    return [t('Playing'), total ? `${subtitle} · ${t('In the game so far: {0}', total)}` : subtitle]
  }
  if (isPreparing()) return [t('Getting the game ready'), '']
  if (showFirstRun()) return [t('Set up Beddie'), firstRunSubtitle()]
  if (state.process?.crash) {
    return [t('The game closed unexpectedly'), '']
  }
  const gpu = compactGpuName(state.hardware?.gpu)
  const vram = state.hardware?.vramBytes
  return [t('Choose your look'), vram ? t('Looks set up for your PC: {0}, {1} GB', gpu, Math.round(vram / 2 ** 30)) : gpu]
}

// Only what needs attention, each with a way to fix it.
function renderFactsBarInner(): string {
  const fact = (id: string, dot: string, label: string, action: string): string => `
    <button type="button" class="fact-item clickable" id="fact-${id}" ${action}>
      <span class="dot ${dot}"></span><span>${esc(label)}</span>
    </button>`
  const { pending } = selectedRuntimes()
  const problems = state.setupChecks.filter(check => check.status === 'bad' || check.status === 'warn').length
  const gameProblem = state.setupChecks.some(check => check.id === 'gamefiles' && check.status === 'bad')
  const facts: string[] = []
  if (state.process?.crash && !state.config.launch.safeStart) {
    facts.push(fact('safe', 'warn', t('The game crashed. Play the next start safe'), 'data-action="safe-start"'))
  } else if (state.config.launch.safeStart) {
    facts.push(fact('safe', 'ok', t('Playing safe: frame generation and ray tracing are off — Undo'), 'data-action="safe-start"'))
  }
  if (gameProblem) facts.push(fact('game', 'warn', t('Game folder'), `data-jump-settings="game" data-focus-path="gameDir" title="${esc(state.config.paths.gameDir)}"`))
  if (state.saveOffer) facts.push(fact('saves', 'ok', t('Saves found: {0}. Bring them over', t(state.saveOffer.label)), 'data-tab="Saves"'))
  if (state.runtimesChecked && pending.length) facts.push(fact('runtimes', 'warn', t('Runtimes · {0} pending', pending.length), 'data-tab="Runtimes"'))
  if (problems) facts.push(fact('pc', 'warn', t('PC recommendations · {0}', problems), 'data-tab="Setup"'))
  if (graphicsPresets().find(matchesPreset)?.tuned) facts.push(fact('tuned', 'ok', t("Undo Beddie's change"), 'data-action="advice-undo"'))
  if (!state.process?.active && !shadersReady()) facts.push(fact('shaders', 'hollow', t('Get the game ready for fewer stutters'), 'data-process="shaders"'))
  return facts.join('')
}

const lastFacts = new WeakMap<HTMLElement, string>()

function updateFactsBar(): void {
  const bar = el('play-facts')
  if (!bar) return
  bar.hidden = state.tab !== 'Play' || showFirstRun() || isPlaying() || isPreparing()
  if (bar.hidden) return
  const html = renderFactsBarInner()
  if (lastFacts.get(bar) !== html) {
    replaceContent(bar, html)
    lastFacts.set(bar, html)
  }
}

const presetNotes: Record<string, string> = {
  smooth: 'Lightest on your card. Pick this if the game stutters.',
  balanced: 'A good mix of speed and picture.',
  sharp: 'Clearest picture. Asks the most of your card.',
  console: 'Close to a PS5 Pro. Made for cards with 16 GB of VRAM.',
}
// With the mode for large cards it is made for these too.
const largeCardNote = 'Close to a PS5 Pro. Made for cards with 12 GB of VRAM.'

// How the looks stand to each other, out of 5. No frame rate: that is the PC's to say.
const presetLevels: Record<string, { speed: number; picture: number }> = {
  smooth: { speed: 5, picture: 2 },
  balanced: { speed: 4, picture: 3 },
  sharp: { speed: 3, picture: 4 },
  console: { speed: 1, picture: 5 },
}

/** The look in use, or nothing when the player's own settings match none of them. */
export function currentLook() {
  return state.settingsLoaded ? graphicsPresets().find(matchesPreset) : undefined
}

function renderLevel(label: string, level: number): string {
  return `<div class="look-meter" role="img" aria-label="${tx(label)} ${level}/5">
    <strong>${tx(label)}</strong><span class="look-level" style="--level:${level * 20}%"></span>
  </div>`
}

function renderPresetCards(): string {
  const presets = graphicsPresets()
  const current = presets.find(matchesPreset)
  const entry = current ?? presets.find(item => item.recommended)
  const known = !!state.hardware?.vramBytes
  const at = presets.findIndex(item => item === current)
  const name = current ? t(current.label) : t('Your own settings')
  const level = current && presetLevels[current.id]
  const locked = state.hardwarePending ? ' disabled' : ''
  const step = (id: string, label: string, by: number): string => {
    // With no look chosen, both arrows go to the one that suits this PC.
    const to = at < 0 ? entry ?? presets[0] : presets[(at + by + presets.length) % presets.length]
    return `<button type="button" class="look-step" id="look-${id}" data-action="graphics-preset" data-profile="${to.id}"
      title="${tx(label)}" aria-label="${tx(label)}"${locked}>${icons.chevron}</button>`
  }
  const badge = !known ? '' : current?.recommended ? `<span class="look-badge">${tx('Best for this PC')}</span>`
    : current?.tooHeavy ? `<span class="look-badge too-heavy">${tx('Not recommended for this PC')}</span>` : ''
  return `<div class="look-stage">
    <div class="look-top">${badge}</div>
    <div class="look-title">
      ${step('prev', 'Previous look', -1)}
      <strong class="look-name" style="--letters:${Math.max(4, [...name].length)}">${esc(name)}</strong>
      ${step('next', 'Next look', 1)}
    </div>
    <div class="look-cards" role="radiogroup" aria-label="${tx('Preset')}">${presets.map(item => `
      <button type="button" class="look-card" role="radio" id="graphics-${item.id}" data-action="graphics-preset"
        data-profile="${item.id}" title="${esc(item.description)}" aria-checked="${item === current}"
        tabindex="${item === entry ? 0 : -1}"${locked}>${tx(item.label)}</button>`).join('')}</div>
    <p class="look-about">${!current ? '' : tx(current.id === 'console' && state.config.launch.largeCard ? largeCardNote : presetNotes[current.id])}</p>
    <div class="look-meters">
      ${level ? `<div class="look-levels">${renderLevel('Speed', level.speed)}${renderLevel('Picture', level.picture)}</div>` : ''}
      ${renderPcPlan()}
      ${renderMeasuredVram(true)}
      ${renderPortwatchBox()}
    </div>
  </div>`
}

function renderQuickGraphicsInner(): string {
  const overrides = presetOverrides().length
    ? `<button type="button" class="link-btn" data-jump-settings="game" data-show-overrides>${tx('Launch overrides')}</button>` : ''
  const fg = settingValue('frame_generation')
  const wantsXess = settingValue('frame_generator') === 'xess'
  return renderPresetCards() + overrides + (fg === 'default' || fg === 'off' ? '' : runtimeNote(wantsXess ? 'xess' : 'dlss'))
}

/** The three settings beside the Play button. Launcher writes load at startup; only the in-game F10 menu applies them live. */
function renderFootQuick(): string {
  const pins = state.config.linux?.pins
  const box = (label: string, control: string): string => `<label class="foot-box"><span class="foot-in"><span>${esc(label)}</span>${control}</span></label>`
  const select = (key: string, options: readonly { value: string; label: string }[], disabled: boolean): string => {
    const current = settingValue(key)
    return `<span class="select-wrap"><select id="quick-${key}" class="select-native" data-setting="${key}"${disabled ? ' disabled' : ''}>
      ${options.map(option => `<option value="${esc(option.value)}"${current === option.value ? ' selected' : ''}>${tx(option.label)}</option>`).join('')}
    </select><span class="select-chevron">${icons.chevron}</span></span>`
  }
  return box(t('Resolution'), renderResolutionSelectHtml('quick-resolution')) +
    box(t('FPS cap'), select('frame_rate', segmentedTitleControls.frame_rate, !!pins?.frame_rate)) +
    box(t('Frame generation'), select('frame_generation', frameGenerationOptions(), !!pins?.frame_generation))
}

let lastFoot = ''

function updateFootQuick(): void {
  const host = el('foot-quick')
  if (!host) return
  host.hidden = showFirstRun()
  const html = host.hidden ? '' : renderFootQuick()
  // Leave an open list alone while nothing changed.
  if (html === lastFoot && host.childElementCount === (html ? 3 : 0)) return
  lastFoot = html
  replaceContent(host, html)
}

function updateQuickGraphics(): void {
  const host = el('quick-graphics-body')
  if (host) {
    // Settings still being saved draw the page anew: what the player opened stays open.
    const open = !!host.querySelector('#pc-plan:popover-open')
    replaceContent(host, renderQuickGraphicsInner())
    if (open) el('pc-plan')?.showPopover()
  }
  views.updateChrome()
}

/** The page while the game is made ready. The bar itself is the foot's, on every page. */
function renderPrepareStage(): string {
  const name = t('Getting ready')
  const once = t('only needed once')
  const fact = (id: string, label: string): string => `<div><span>${tx(label)}</span><strong id="prepare-${id}">—</strong></div>`
  return `<section class="look-stage prepare-stage" aria-label="${tx('Getting the game ready')}">
    <div class="look-top"><span class="look-badge">${esc(once.charAt(0).toLocaleUpperCase(getLanguage()) + once.slice(1))}</span></div>
    <div class="look-title"><strong class="look-name" style="--letters:${Math.max(4, [...name].length)}">${esc(name)}</strong></div>
    <p class="look-about" id="prepare-about"></p>
    <div class="look-meters">${fact('left', 'Time left')}${fact('elapsed', 'Elapsed')}${fact('count', 'Shaders done')}</div>
  </section>`
}

function renderPlay(): string {
  const setup = showFirstRun()
  // Prepare can run before the data folder is ready for Play.
  return `
    <div class="play-stack">
      <section id="crash-card" tabindex="-1" aria-labelledby="crash-title" hidden></section>
      ${renderPrepareStage()}
      ${setup ? renderFirstRunSetup() : ''}
      <div class="update-banner" id="update-banner" role="region" aria-label="${tx('Beddie update')}" hidden></div>
      <div class="callout" id="shader-result" hidden>
        <p class="callout-text" id="shader-result-text" role="status"></p>
        <button type="button" class="btn sm ghost" data-action="dismiss-shader-result">${tx('Dismiss')}</button>
      </div>

      <div class="callout play-advice" id="play-advice" hidden></div>
      <div class="callout play-advice" id="portwatch-invite" hidden></div>
      ${!setup ? `<section class="quick-card" aria-label="${tx('Quick graphics settings')}">
        <span id="settings-sync-pill" class="sync-pill" role="status" hidden></span>
        <div id="quick-graphics-body">${renderQuickGraphicsInner()}</div>
      </section>` : ''}
    </div>`
}

const playPage: Page = {
  render: renderPlay, restoreFocus: true,
  update() {
    if (showFirstRun()) updateFirstRunActions()
    updateFactsBar()
    updateFootQuick()
    updatePlayAdvice()
    const quick = el('quick-graphics-body')
    if (quick) quick.classList.toggle('playing', isPlaying())
    updateShaderDrawer()
  },
}

export {
  ingestLogMetrics,
  playPage,
  resetLiveMetrics,
  updateFactsBar,
  playHeading,
  updateQuickGraphics,
  updateShaderDrawer,
}
