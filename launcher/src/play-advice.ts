import type { LookPlan } from './pc-looks'

// Reads what the engine reports while the game runs, and turns one session
// into at most one suggestion. Pure: nothing is stored, sent or changed here.

export type Tuning = Partial<Pick<LookPlan, 'mode' | 'fps' | 'frameGeneration' | 'texture' | 'draw' | 'population' | 'rays'>>

/** `busy` is the card's share of the time, null in the lines of an engine that does not say. */
type Second = { fps: number; busy: number | null }

/** One session of play. The engine's lines come about every five seconds and count the game's own frames, never generated ones. */
export type PlaySession = {
  seconds: Second[]
  windowFps: number | null
  looks: number
  overTarget: number
  leastRoomMb: number | null
  budgetMb: number | null
}

export const newPlaySession = (): PlaySession =>
  ({ seconds: [], windowFps: null, looks: 0, overTarget: 0, leastRoomMb: null, budgetMb: null })

// Menus, loading and black screens draw little. The open world draws 4,000 to 9,000 a frame.
const WORLD_DRAWS = 2000
// A first visit compiles pipelines, which says nothing about the settings.
const BUSY_COMPILING = 50

export function readPlayLine(session: PlaySession, text: string): void {
  const frames = /\btimes between presents over (\d+) frames:.*\btotal interval (\d+) us\b/.exec(text)
  if (frames) {
    const us = Number(frames[2])
    session.windowFps = us > 0 ? Number(frames[1]) * 1e6 / us : null
    return
  }
  const line = /\b([\d.]+) fps, ([\d.]+) ms\/frame \(.*?; [\d.]+ ms on the GPU;.*?\), (\d+) draws\/frame;.*?\((\d+) being made\)(?:.*; the card (\d+)% busy)?/.exec(text)
  if (line) {
    const [second, ms, draws, making] = line.slice(1, 5).map(Number)
    // "ms on the GPU" is the time the processor stood waiting for the card: 0 on a busy card as on a free one.
    const busy = line[5] === undefined ? null : Number(line[5]) / 100
    // The window covers all five seconds, the line only the last one.
    const fps = session.windowFps ?? second
    session.windowFps = null
    if (draws >= WORLD_DRAWS && making <= BUSY_COMPILING && fps > 0 && ms > 0) session.seconds.push({ fps, busy })
    return
  }
  if (!text.includes('card memory summary') || !session.seconds.length) return
  const field = (name: string): number => Number(new RegExp(`\\b${name}=(?:Some\\()?(-?\\d+)`).exec(text)?.[1] ?? NaN)
  const looks = field('budget_samples')
  const over = field('over_target_samples')
  if (!(looks > 0) || !(over >= 0)) return
  session.looks += looks
  session.overTarget += over
  const room = field('min_headroom_mb')
  if (Number.isFinite(room)) session.leastRoomMb = Math.min(session.leastRoomMb ?? room, room)
  const budget = field('budget_mb')
  if (budget > 0) session.budgetMb = budget
}

/** What the card's memory came to in the open world: the most at once, what Windows gives the game, and the share of the time above what the engine aims for. */
export type MeasuredVram = { peakMb: number; budgetMb: number; over: number }

export function measuredVram({ looks, overTarget, leastRoomMb, budgetMb }: PlaySession): MeasuredVram | null {
  if (!looks || budgetMb == null || leastRoomMb == null) return null
  return { peakMb: budgetMb - leastRoomMb, budgetMb, over: overTarget / looks }
}

export type PlaySettings = {
  mode: string
  /** The cap on the game's own frames, 0 for none. */
  fps: number
  /** Pictures shown for each of the game's frames. */
  shown: number
  texture: string
  draw: number
  population: number
  rays: 'light' | 'full'
  /** Lines of the output. */
  lines: number
}

export type Advice =
  | { kind: 'memory' | 'card' | 'processor'; fps: number; change: Tuning }
  | { kind: 'cap'; fps: number; cap: number; shown: number; change: Tuning }
  | { kind: 'up'; fps: number; change: null }

const at = (sorted: number[], share: number): number => sorted[Math.round((sorted.length - 1) * share)]
const below = <T extends number>(steps: readonly T[], value: number): T | undefined => steps.find(step => step < value)
const modes = ['ultra performance', 'performance', 'balanced', 'quality', 'ultra quality', 'native']
const textures = ['full', '1 level down', '2 levels down'] as const

function smallerPicture(now: PlaySettings): Tuning | null {
  const step = modes.indexOf(now.mode)
  // A third of the size is too soft below 4K.
  if (step > (now.lines > 1600 ? 0 : 1)) return { mode: modes[step - 1] }
  return null
}

/** The least visible of the steps that help the card. */
const lighterRays = (now: PlaySettings): Tuning | null => now.rays === 'full' ? { rays: 'light' } : null

function shorterView(now: PlaySettings): Tuning | null {
  const draw = below([125, 100, 80, 60], now.draw)
  return draw ? { draw: draw + '%' } : null
}

function fewerPeople(now: PlaySettings): Tuning | null {
  const population = below([100, 75, 50, 25], now.population)
  return population ? { population: population + '%' } : null
}

/** As the engine's own adviser has it (`GPU_BOUND_BUSY`). */
const CARD_BOUND = 0.85

function busyAt(session: PlaySession, share: number): number | null {
  const known = session.seconds.flatMap(({ busy }) => busy === null ? [] : [busy]).sort((a, b) => a - b)
  return known.length >= session.seconds.length / 2 ? at(known, share) : null
}

/** Lighter settings go in by themselves. What also takes away frames, or asks more of the PC, is the player's call. */
export const goesInByItself = (advice: Advice): boolean => advice.kind !== 'cap' && advice.kind !== 'up'

/** Two minutes of the open world at the least. */
export const ENOUGH = 24

export function adviseAfterPlay(session: PlaySession, now: PlaySettings): Advice | null {
  if (session.seconds.length < ENOUGH) return null
  const rates = session.seconds.map(second => second.fps).sort((a, b) => a - b)
  const usual = at(rates, 0.5)
  // What the game keeps up four fifths of the time.
  const held = at(rates, 0.2)
  const fps = Math.round(usual)

  if (session.looks && session.overTarget / session.looks >= 0.3) {
    const texture = textures[textures.indexOf(now.texture as typeof textures[number]) + 1]
    const change: Tuning | null = now.shown > 2 ? { frameGeneration: '2x' }
      : texture ? { texture } : smallerPicture(now) ?? fewerPeople(now)
    if (change) return { kind: 'memory', fps, change }
  }

  if (now.fps && held >= now.fps * 0.95) {
    const busy = busyAt(session, 0.8)
    const room = session.looks > 0 && session.overTarget === 0 && (session.leastRoomMb ?? 0) >= 600
    return busy !== null && busy <= 0.7 && room ? { kind: 'up', fps, change: null } : null
  }

  const busy = busyAt(session, 0.5)
  const cardBound = busy !== null && busy >= CARD_BOUND
  const lighten = (): Advice | null => {
    // Without the card's share nobody can tell which of the two to spare.
    if (busy === null) return null
    if (cardBound) {
      const change: Tuning | null = lighterRays(now) ?? smallerPicture(now) ?? shorterView(now)
      return change && { kind: 'card', fps, change }
    }
    const change = { ...fewerPeople(now), ...shorterView(now) }
    return Object.keys(change).length ? { kind: 'processor', fps, change } : null
  }
  // Close to the cap, or with the rays still whole, one step lighter is worth
  // more than a lower cap.
  if (now.fps && (held >= now.fps * 0.88 || (cardBound && lighterRays(now)))) {
    const advice = lighten()
    if (advice) return advice
  }
  const cap = ([60, 40, 30, 20] as const).find(step => step <= held * 1.02 && (!now.fps || step < now.fps))
  if (!cap) return lighten()
  const shown = Math.max(2, now.shown)
  return { kind: 'cap', fps, cap, shown: cap * shown, change: {
    fps: `${cap}`, ...(now.shown < 2 ? { frameGeneration: '2x' as const } : {}),
  } }
}
