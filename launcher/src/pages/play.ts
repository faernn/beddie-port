import { backendText } from '../backend-text'
import { icons, segmentedTitleControls } from '../controls'
import { updateFrameMetrics } from '../frameMetrics'
import { graphicsPresets, matchesPreset, presetOverrides } from '../graphics-presets'
import { getLanguage, t } from '../i18n'
import { beginPlaySession, readPlaySession, updatePlayAdvice } from '../play-coach'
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
    if (state.shaderResult) summary.textContent = state.shaderStats.summary(state.shaderResult.interrupted, t, getLanguage())
  }
  const drawer = el('shader-drawer')
  const show = !!state.process?.active && state.process.kind === 'shaders'
  if (drawer) drawer.hidden = !show
  const limitEl = el('shader-compile-limit')
  if (limitEl) {
    const limit = show ? state.shaderStats.compileLimit : null
    const notice = !limit ? '' : limit.reason === 'commit'
      ? state.boot?.platform?.requiredChecks.includes('setup')
        ? t('Memory is low. Worker limit reduced to {0}.', limit.workers)
        : t('Windows is near its commit limit. Worker limit reduced to {0}.', limit.workers)
      : t('Available RAM is low. Worker limit reduced to {0}.', limit.workers)
    limitEl.hidden = !notice
    if (limitEl.textContent !== notice) limitEl.textContent = notice
  }
  if (!show || !state.process) return

  const msgEl = el('shader-msg')
  const pctEl = el('shader-pct')
  const track = el('shader-track')
  const fill = el('shader-fill')
  const cTrans = el('shader-c-translated')
  const cCached = el('shader-c-cached')
  const cPipes = el('shader-c-pipelines')
  const cElapsed = el('shader-c-elapsed')

  const label = el('shader-counter-label')
  if (label) label.textContent = t(state.shaderStats.label)
  const done = state.process.done ?? state.shaderStats.done
  const total = state.process.total ?? state.shaderStats.total
  const hasDeterminate = done != null && total != null && total > 0
  const pct = hasDeterminate ? Math.min(100, Math.round((Math.min(done, total) / total) * 100)) : null

  if (msgEl) {
    if (hasDeterminate) {
      msgEl.textContent = state.shaderStats.compatibility ? t('Translating shaders in compatibility mode')
        : done >= total ? t('Finishing…') : t('Translating shaders')
    } else if (!state.process.message || /^preparing shaders$/i.test(state.process.message.trim()) || /^starting/i.test(state.process.message.trim())) {
      msgEl.textContent = state.firstRunPending ? t('Scanning game shader archives…') : t('Scanning game shader archives (~1–2 min on first pass)…')
    } else {
      msgEl.textContent = backendText(state.process.message)
    }
  }

  if (pctEl) pctEl.textContent = pct != null ? `${pct}%` : '…'
  const eta = el('shader-eta')
  if (eta) {
    const elapsed = state.telemetry.startedAt ? Date.now() - state.telemetry.startedAt : 0
    eta.textContent = hasDeterminate && done > 0 && done < total && elapsed > 0
      ? t('About {0} left', formatDuration(Math.ceil(elapsed * (total - done) / done / 1000) * 1000))
      : hasDeterminate && done >= total ? t('Finishing…') : t('Estimating…')
  }
  if (track && fill) {
    if (pct == null) track.removeAttribute('aria-valuenow')
    else track.setAttribute('aria-valuenow', String(pct))
    track.classList.toggle('indeterminate', !hasDeterminate)
    fill.style.width = pct != null ? `${pct}%` : '34%'
  }

  if (cTrans) {
    cTrans.textContent =
      done != null && total != null ? t('{0} / {1}', done.toLocaleString(getLanguage()), total.toLocaleString(getLanguage())) : done != null ? done.toLocaleString(getLanguage()) : '—'
  }
  if (cCached) cCached.textContent = state.shaderStats.cached != null ? state.shaderStats.cached.toLocaleString(getLanguage()) : '—'
  if (cPipes) cPipes.textContent = state.shaderStats.pipelines != null ? state.shaderStats.pipelines.toLocaleString(getLanguage()) : '—'
  if (cElapsed) {
    cElapsed.textContent = state.telemetry.startedAt ? formatDuration(Date.now() - state.telemetry.startedAt) : '00:00'
  }
}

function isPlaying(): boolean {
  return !!state.process?.active && state.process.kind === 'play'
}

function playHeading(): [string, string] {
  if (isPlaying()) return [t('Playing'), t('Changes here apply the next time you start the game. Press F10 in game to change settings now.')]
  if (showFirstRun()) return [t('Set up Beddie'), firstRunSubtitle()]
  if (state.process?.active && state.process.kind === 'shaders') {
    return [t('Preparing shaders'), playWhenDone()
      ? t('The game starts when preparation finishes.')
      : t('You can change settings while shaders are prepared.')]
  }
  if (state.process?.crash) {
    return [t('The game closed unexpectedly'), '']
  }
  const gpu = compactGpuName(state.hardware?.gpu)
  const vram = state.hardware?.vramBytes
  return [t('Choose your look'), vram ? t('Three looks set up for your PC: {0}, {1} GB', gpu, Math.round(vram / 2 ** 30)) : gpu]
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
  if (gameProblem) facts.push(fact('game', 'warn', t('Game folder'), `data-jump-settings="game" data-focus-path="gameDir" title="${esc(state.config.paths.gameDir)}"`))
  if (state.saveOffer) facts.push(fact('saves', 'ok', t('Saves found: {0}. Bring them over', t(state.saveOffer.label)), 'data-tab="Saves"'))
  if (state.runtimesChecked && pending.length) facts.push(fact('runtimes', 'warn', t('Runtimes · {0} pending', pending.length), 'data-tab="Runtimes"'))
  if (problems) facts.push(fact('pc', 'warn', t('PC recommendations · {0}', problems), 'data-tab="Setup"'))
  if (graphicsPresets().find(matchesPreset)?.tuned) facts.push(fact('tuned', 'ok', t("Undo Beddie's change"), 'data-action="advice-undo"'))
  if (!state.process?.active && !shadersReady()) facts.push(fact('shaders', 'hollow', t('Prepare shaders'), 'data-process="shaders"'))
  return facts.join('')
}

const lastFacts = new WeakMap<HTMLElement, string>()

function updateFactsBar(): void {
  const bar = el('play-facts')
  if (!bar) return
  bar.hidden = state.tab !== 'Play' || showFirstRun() || isPlaying()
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
}

function renderPresetCards(): string {
  const presets = graphicsPresets()
  const current = presets.find(matchesPreset)
  const entry = current ?? presets.find(item => item.recommended)
  const known = !!state.hardware?.vramBytes
  return `<div class="look-cards" role="radiogroup" aria-label="${tx('Preset')}">${presets.map(item => `
    <button type="button" class="look-card" role="radio" id="graphics-${item.id}" data-action="graphics-preset"
      data-profile="${item.id}" title="${esc(item.description)}" aria-checked="${item === current}"
      tabindex="${item === entry ? 0 : -1}"${state.hardwarePending ? ' disabled' : ''}>
      <span class="look-in"><span class="look-art"></span><span class="look-text">
        ${item.recommended && known ? `<span class="look-badge">${tx('Best for this PC')}</span>` : ''}
        <strong>${tx(item.label)}</strong><small>${tx(presetNotes[item.id])}</small>
        <span class="look-tags">${item.tags.map(tag => `<span>${esc(tag)}</span>`).join('')}</span>
      </span></span>
    </button>`).join('')}</div>`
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
  if (host) replaceContent(host, renderQuickGraphicsInner())
  views.updateChrome()
}

function renderPlay(): string {
  const setup = showFirstRun()
  // Prepare can run before the data folder is ready for Play.
  return `
    <div class="play-stack">
      <section id="crash-card" tabindex="-1" aria-labelledby="crash-title" hidden></section>
      ${setup ? renderFirstRunSetup() : ''}
      <div class="update-banner" id="update-banner" role="region" aria-label="${tx('Beddie update')}" hidden></div>
      <div class="callout" id="shader-result" hidden>
        <p class="callout-text" id="shader-result-text" role="status"></p>
        <button type="button" class="btn sm ghost" data-action="dismiss-shader-result">${tx('Dismiss')}</button>
      </div>
      <div class="shader-drawer" id="shader-drawer" aria-label="${tx('Shader preparation')}" hidden>
        <div class="shader-drawer-top">
          <div class="shader-drawer-title">
            <span class="shader-drawer-msg" id="shader-msg">${tx('Starting…')}</span>
          </div>
        </div>
        <p class="callout-text" id="shader-compile-limit" role="status" hidden></p>
        <dl class="shader-counters">
          <div class="shader-counter"><dt id="shader-counter-label">${tx('Processed')}</dt><dd id="shader-c-translated">—</dd></div>
          <div class="shader-counter"><dt>${tx('Cached')}</dt><dd id="shader-c-cached">—</dd></div>
          <div class="shader-counter"><dt>${tx('Pipelines')}</dt><dd id="shader-c-pipelines">—</dd></div>
          <div class="shader-counter"><dt>${tx('Elapsed')}</dt><dd id="shader-c-elapsed">00:00</dd></div>
        </dl>
      </div>

      <div class="callout play-advice" id="play-advice" hidden></div>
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
    if (!state.process?.active || state.process.kind !== 'shaders') updateShaderDrawer()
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
