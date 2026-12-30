import { graphicsSnapshot } from './graphics-presets'
import { getLanguage } from './i18n'
import type { MeasuredVram } from './play-advice'
import { tx } from './render'
import './vram-fit.css'

// Beddie: what the card's memory really came to in the last game, in place of
// VODKA's estimate. That one adds fixed figures for the console profile and frame
// generation, knows nothing of texture detail or the crowds, and so calls every
// 6 GB card too small whatever the player chooses.

type Kept = MeasuredVram & { settings: string }
const key = 'beddie.vram'

export function keepVram(measured: MeasuredVram | null, settings: string): void {
  if (!measured) return
  try { localStorage.setItem(key, JSON.stringify({ ...measured, settings })) } catch { /* not shown then */ }
}

export function lastVram(): Kept | null {
  try {
    const kept = JSON.parse(localStorage.getItem(key) ?? 'null') as Kept | null
    return kept && [kept.peakMb, kept.budgetMb, kept.over].every(Number.isFinite) && kept.budgetMb > 0 ? kept : null
  } catch { return null }
}

export const vramVerdict = ({ peakMb, budgetMb, over }: MeasuredVram): 'fits' | 'tight' | 'over' =>
  peakMb > budgetMb ? 'over' : over >= 0.3 ? 'tight' : 'fits'

/** `brief` leaves the advice out, for the narrow box on Play. */
export function renderMeasuredVram(brief = false): string {
  const last = lastVram()
  if (!last) {
    return `<div class="fit-meter"><div class="fit-summary"><strong>${tx('VRAM in your last game')}</strong></div>
      <div>${tx('Play once and the real use shows here.')}</div></div>`
  }
  const verdict = vramVerdict(last)
  const gb = (mb: number) => (mb / 1024).toLocaleString(getLanguage(), { minimumFractionDigits: 1, maximumFractionDigits: 1 })
  const scale = Math.max(last.peakMb, last.budgetMb)
  const says = {
    fits: () => tx('It fits. The graphics card had room.'),
    tight: () => tx('It was nearly full for much of the time. Lower Texture detail if distant textures load late.'),
    over: () => tx('It went over the limit for a moment at least. Lower Texture detail if the game stutters.'),
  }[verdict]()
  return `<div class="fit-meter ${verdict}">
    <div class="fit-summary"><strong>${tx('VRAM in your last game')}</strong>
      <span>${tx('At most {0} of {1} GB', gb(last.peakMb), gb(last.budgetMb))}</span>
    </div>
    <div class="fit-track" aria-hidden="true" style="--limit:${100 * last.budgetMb / scale}%"><i style="width:${100 * last.peakMb / scale}%;--shade:78%"></i></div>
    ${brief ? '' : `<div class="fit-reason">${says}</div>`}
    ${brief || last.settings === graphicsSnapshot() ? '' : `<div>${tx('You changed settings since. The next game measures again.')}</div>`}
  </div>`
}
