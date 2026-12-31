// Beddie: after a longer game that ended well, a line on the Play page that asks
// for a PortWatch test. It opens the Portwatch window and sends nothing. "Not
// now" keeps it quiet for a week, and who has recorded a test with this version
// is not asked again before the next one. The box beside the looks' meters stays.
import { icons } from './controls'
import { getLanguage, t } from './i18n'
import { el, replaceContent, tx } from './render'
import { state } from './state'
import { esc } from './ui'

const KEY = 'beddie.portwatchInvite'
/** Shorter games are often only a look at the settings. */
export const LONG_ENOUGH = 10 * 60_000
const WEEK = 7 * 24 * 60 * 60_000

interface Result { average: number; low: number }
interface Kept { never?: boolean; until?: number; tested?: string; result?: Result }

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
export function testedHere(result: Result): void {
  shown = false
  keep({ tested: state.boot?.appVersion, result: { average: result.average, low: result.low } })
  updatePortwatchInvite()
  const box = el('portwatch-box')
  if (box) box.outerHTML = renderPortwatchBox()
}

/** The box on the Play page: what the last test came to, or a wish for one. */
export function renderPortwatchBox(): string {
  if (!state.boot?.platform?.actions.includes('benchmark')) return ''
  const { tested, result } = load()
  const known = !!tested && !!result && Number.isFinite(result.average) && Number.isFinite(result.low)
  const number = (value: number): string => value.toLocaleString(getLanguage(), { minimumFractionDigits: 1, maximumFractionDigits: 1 })
  const says = !known ? t('Support Beddie: share your result')
    : tested === state.boot.appVersion ? t('Your test: {0} FPS, 1% low {1}', number(result.average), number(result.low))
      : t('{0} FPS with {1}. Test the new version too', number(result.average), tested)
  return `<button type="button" class="portwatch-box" id="portwatch-box" data-action="open-portwatch">
    <strong>${icons.portwatch}<span>Beddie Portwatch</span></strong><span>${esc(says)}</span>
  </button>`
}

/** One thing at a time: what Beddie says about the last game goes first. */
export function updatePortwatchInvite(): void {
  const host = el('portwatch-invite')
  if (!host) return
  const advice = el('play-advice')
  host.hidden = !shown || !!state.process?.active || !!state.process?.crash || (!!advice && !advice.hidden)
  replaceContent(host, host.hidden ? '' : `
    <div class="callout-body"><p class="callout-text" role="status"><strong>${tx("Support Beddie: share your card's result on PortWatch.")}</strong><span>${tx('The test takes about 5 minutes. Nothing is sent by itself.')}</span></p></div>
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
