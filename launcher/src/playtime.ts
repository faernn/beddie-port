import { formatDuration } from './render'
import { state } from './state'

// Beddie: total time in the game, kept across starts (Bogdy's PlayTime). A
// minute is banked while the game runs, so a crash costs at most the last
// minute; a gap longer than two minutes (sleep) counts two minutes.
const KEY = 'beddie.playtime'
const BANK_MS = 60_000
const MAX_GAP_MS = 120_000

let banked = 0
let last = 0

function load(): number {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '') as { total?: unknown }
    if (typeof saved?.total === 'number' && Number.isFinite(saved.total) && saved.total >= 0) {
      return saved.total
    }
  } catch { /* start at zero */ }
  return 0
}

function flush(now: number): void {
  const total = load() + banked
  banked = 0
  try { localStorage.setItem(KEY, JSON.stringify({ total })) } catch { /* session only */ }
  last = now
}

function playing(): boolean {
  return !!state.process?.active && state.process.kind === 'play'
}

/** One tick of the game's second counter. A crash costs at most the last
 * minute; sleep (a two-minute gap) counts two minutes. */
export function playtimeTick(): void {
  if (!playing()) return
  const now = Date.now()
  if (!last) last = now
  banked += Math.min(Math.max(now - last, 0), MAX_GAP_MS)
  last = now
  if (banked >= BANK_MS) flush(now)
}

/** The game closed (or the launcher is closing): bank what is left. */
export function playtimeFlush(): void {
  if (banked > 0) flush(Date.now())
}

/** The total so far, as the status chip spells a duration, or '' under a minute. */
export function playtimeText(): string {
  const total = load() + banked
  return total >= 60_000 ? formatDuration(total) : ''
}
