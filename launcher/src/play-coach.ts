import { defaultUpscalerMode } from './controls'
import { applyGraphicsPreset, applyTuning, graphicsPresets, graphicsSnapshot, matchesPreset, thisPc, tuningSettings, undoTuning, usesLook } from './graphics-presets'
import { t } from './i18n'
import { lookIds } from './pc-looks'
import { refreshSettings } from './persistence'
import { type Advice, adviseAfterPlay, goesInByItself, measuredVram, newPlaySession, type PlaySettings, readPlayLine } from './play-advice'
import { el, formatChoiceLabel, replaceContent, settingValue, tx } from './render'
import { state } from './state'
import type { DiagnosticStatus } from './api/diagnostics'
import { esc } from './ui'
import { views } from './views'
import { updatePortwatchInvite } from './portwatch-invite'
import { keepVram } from './vram-measured'

// Measures while the game runs and, once it closes, changes at most one thing.
// With one of Beddie's looks in use, a lighter setting goes in by itself and can
// be taken back with one click. Anything else, and any change to settings the
// player chose, is only offered. The measurements stay on this PC.

let session = newPlaySession()
let startedWith = ''
let advice: { text: string; detail: string; apply: () => unknown; key: string; undo?: () => void } | undefined

// What the player turned down or took back is not brought up again.
const dismissedKey = 'beddie.dismissedAdvice'
function dismissed(): string[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(dismissedKey) ?? '[]')
    return Array.isArray(saved) ? saved.map(String) : []
  } catch { return [] }
}

function dismiss(key: string): void {
  try { localStorage.setItem(dismissedKey, JSON.stringify([...dismissed().filter(old => old !== key), key].slice(-20))) } catch { /* session only */ }
}

function beginPlaySession(): void {
  session = newPlaySession()
  startedWith = graphicsSnapshot()
  advice = undefined
}

function readPlaySession(text: string): void {
  readPlayLine(session, text)
}

function currentSettings(): PlaySettings {
  const percent = (key: string): number => parseInt(settingValue(key)) || 100
  const texture = settingValue('texture_detail')
  // Auto is a mode of its own since VODKA 0.7.6: Quality on Series S.
  const asked = settingValue('upscaler_mode')
  const mode = (asked === 'default' || asked === 'auto') && settingValue('upscaler') !== 'off'
    ? defaultUpscalerMode(state.config.launch.console) : asked
  return {
    mode, fps: Number(settingValue('frame_rate')) || 0,
    shown: parseInt(settingValue('frame_generation')) || 1, texture: texture === 'default' ? 'full' : texture,
    draw: percent('draw_scale'), population: percent('crowd_density'),
    rays: settingValue('ray_detail') === 'light' ? 'light' : 'full', lines: thisPc().pc.lines,
  }
}

function describe(found: Advice): typeof advice {
  if (!found.change) {
    // One look further, unless play has already shown it to be too much.
    const looks = graphicsPresets()
    const current = looks.find(matchesPreset)
    // The console look is the player's own choice, never a suggestion.
    const next = current?.id === 'console' ? undefined
      : looks.find(look => look.id === lookIds[lookIds.indexOf(current?.id ?? 'sharp') + 1])
    if (!current || current.tuned || !next || next.tuned) return undefined
    return {
      text: t('Last time the game held {0} FPS with room to spare. You can try the {1} look.', found.fps, t(next.label)),
      detail: next.tags.join(' · '), apply: () => applyGraphicsPreset(next.id), key: 'up ' + next.id,
    }
  }
  const { change } = found
  const settings = tuningSettings(change)
  if (!Object.keys(settings).length) return undefined
  const text = {
    memory: () => t('Last time your video memory was almost full. Lighter settings help distant textures load on time.'),
    card: () => t('Last time your graphics card kept the game near {0} FPS. A lighter picture would speed it up.', found.fps),
    processor: () => t('Last time your processor kept the game near {0} FPS. Fewer people and shorter views would speed it up.', found.fps),
    cap: () => found.kind === 'cap' ? t('Last time the game ran near {0} FPS, unevenly. A steady {1}, shown as {2}, would feel smoother.', found.fps, found.cap, found.shown) : '',
  }[found.kind]()
  const value = (text: string): string => text === 'default' ? t('Auto') : formatChoiceLabel(text)
  const detail = Object.entries(settings)
    .map(([key, next]) => `${t(state.definitions.get(key)?.label ?? key)}: ${value(settingValue(key))} → ${value(next)}`).join(' · ')
  return { text, detail, apply: () => applyTuning(change), key: JSON.stringify(settings) }
}

async function finishPlaySession(status: DiagnosticStatus): Promise<void> {
  const played = session
  keepVram(measuredVram(played), startedWith)
  if (status.failed || status.crash || !startedWith) { await refreshSettings(); return }
  // F10 writes settings.ini during play. Other refreshes may overtake this one.
  let loaded = false
  for (let i = 0; i < 4 && !loaded; i++) loaded = await refreshSettings()
  // A session played with two sets of settings describes neither.
  if (!loaded || played !== session || state.process?.active || startedWith !== graphicsSnapshot()) return
  const found = adviseAfterPlay(played, currentSettings())
  const next = found && describe(found)
  if (!next || dismissed().includes(next.key)) return
  advice = next
  if (found.change && goesInByItself(found) && usesLook()) {
    advice.undo = applyTuning(found.change)
    views.updateQuickGraphics()
  }
  updatePlayAdvice()
}

function updatePlayAdvice(): void {
  const host = el('play-advice')
  if (!host) return
  host.hidden = !advice || !!state.process?.active
  replaceContent(host, host.hidden || !advice ? '' : `
    <div class="callout-body"><p class="callout-text" role="status">${advice.undo
      ? `<strong>${tx('Beddie tuned the game for your PC.')}</strong><span>${esc(advice.text)}</span>` : `<strong>${esc(advice.text)}</strong>`}<span>${esc(advice.detail)}</span></p></div>
    <div class="callout-actions">
      <button type="button" class="btn sm" data-action="advice-dismiss">${tx(advice.undo ? 'Undo' : 'Not now')}</button>
      <button type="button" class="btn sm primary" data-action="advice-apply">${tx(advice.undo ? 'OK' : 'Apply')}</button>
    </div>`)
  updatePortwatchInvite()
}

function answerPlayAdvice(apply: boolean): void {
  const given = advice
  advice = undefined
  if (!given) return
  if (!apply) {
    dismiss(given.key)
    given.undo?.()
  } else if (!given.undo) given.apply()
  updatePlayAdvice()
  views.updateQuickGraphics()
  el('topbar-launch')?.focus()
}

function undoPlayTuning(): void {
  undoTuning()
  views.updateQuickGraphics()
}

export { answerPlayAdvice, beginPlaySession, finishPlaySession, readPlaySession, undoPlayTuning, updatePlayAdvice }
