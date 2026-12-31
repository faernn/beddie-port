// Beddie: after a longer game that ended well, a line on the Play page that asks
// for a PortWatch test. It opens the Portwatch window and sends nothing. "Not
// now" keeps it quiet for a week, and who has recorded a test with this version
// is not asked again before the next one.
import { el, replaceContent, tx } from './render'
import { state } from './state'

const KEY = 'beddie.portwatchInvite'
/** Shorter games are often only a look at the settings. */
export const LONG_ENOUGH = 10 * 60_000
const WEEK = 7 * 24 * 60 * 60_000

interface Kept { never?: boolean; until?: number; tested?: string }

let shown = false

function load(): Kept {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    return saved && typeof saved === 'object' ? saved : {}
  } catch { return {} }
}

function keep(more: Kept): void {
  try { localStorage.setItem(KEY, JSON.stringify({ ...load(), ...more })) } catch { /* session only */ }
}

export function invites(kept: Kept, played: number, now: number, version: string): boolean {
  // A clock that was set back must not keep it quiet for years.
  const quiet = !!kept.until && now < kept.until && kept.until - now <= WEEK
  return played >= LONG_ENOUGH && !kept.never && !quiet && kept.tested !== version
}

/** A game that ended without an error, after so many milliseconds. */
export function inviteAfterPlay(played: number): void {
  if (!state.boot?.platform?.actions.includes('benchmark')) return
  shown = invites(load(), played, Date.now(), state.boot.appVersion)
  updatePortwatchInvite()
}

/** The player has a recording made with this version. */
export function testedHere(): void {
  shown = false
  keep({ tested: state.boot?.appVersion })
  updatePortwatchInvite()
}

/** One thing at a time: what Beddie says about the last game goes first. */
export function updatePortwatchInvite(): void {
  const host = el('portwatch-invite')
  if (!host) return
  const advice = el('play-advice')
  host.hidden = !shown || !!state.process?.active || !!state.process?.crash || (!!advice && !advice.hidden)
  replaceContent(host, host.hidden ? '' : `
    <div class="callout-body"><p class="callout-text" role="status"><strong>${tx("Got 5 minutes? Add your card's result to PortWatch.")}</strong><span>${tx('It shows how the game runs on cards like yours. Nothing is sent by itself.')}</span></p></div>
    <div class="callout-actions">
      <button type="button" class="btn sm ghost" data-action="portwatch-invite-never">${tx("Don't show again")}</button>
      <button type="button" class="btn sm" data-action="portwatch-invite-later">${tx('Not now')}</button>
      <button type="button" class="btn sm primary" data-action="portwatch-invite-open">${tx('Record a test')}</button>
    </div>`)
}

/** (Whoever calls opens the window for `open`.) */
export function answerPortwatchInvite(answer: 'never' | 'later' | 'open'): void {
  shown = false
  keep(answer === 'never' ? { never: true } : { until: Date.now() + WEEK })
  updatePortwatchInvite()
  if (answer !== 'open') el('topbar-launch')?.focus()
}
