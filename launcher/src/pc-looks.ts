// Works out three looks for one PC. Pure: everything it knows comes in through `Pc`.
// Beddie 2.0 plans them after VODKA players' reports (`PLAN`).
//
// The card tiers and the upscaler steps by tier and output are adapted from
// `gpu_tier` and `recommendation` of ka1qux/clancy-larp 1.9.2 (GPL-3.0).

/** `console` is planned apart (`console-look.ts`): every PC has it, few are advised to use it. */
export type LookId = 'smooth' | 'balanced' | 'sharp' | 'console'
export const lookIds: readonly LookId[] = ['smooth', 'balanced', 'sharp']

export type Pc = {
  gpu: string
  nvidia: boolean
  /** Null while unknown: the 8 GB plan is the safe guess. */
  vramGb: number | null
  /** Logical processors, 0 while unknown. */
  cores: number
  /** Installed memory in GB, null while unknown. */
  ramGb?: number | null
  /** Lines of the picture the game puts out. */
  lines: number
  /** The mode for cards of 10 GB and more is on, and this is one. */
  largeCard?: boolean
}

export type LookPlan = {
  id: LookId
  console: 'series-s' | 'series-x'
  provider: 'dlss' | 'fsr'
  mode: string
  /** Cap on the game's own frames. */
  fps: '20' | '30' | '40' | '60'
  frameGeneration: '2x'
  texture: 'full' | '1 level down' | '2 levels down'
  draw: string
  population: string
  /** Shorter rays and fewer rough reflections: a lighter card gets them in the smooth look. */
  rays: 'light' | 'default'
  blur: 'off' | 'default'
  rayReconstruction: 'off' | 'default' | 'on'
}

/** 0: built-in graphics, GTX, RX 6400/6500. 1: RTX 2060/3050/3060/4060 class. 2: RTX 3070/4060 Ti class. 3: RTX 3080/4070 and up. */
export function gpuTier(gpu: string): 0 | 1 | 2 | 3 {
  const name = gpu.toUpperCase()
  const number = (after: string): number => Number(new RegExp(after + '\\s*(\\d+)').exec(name)?.[1] ?? NaN)
  const ti = /[ -]?TI\b/.test(name)
  const rtx = number('RTX')
  const rx = number('RX')
  let tier = 2
  if (rtx >= 2000 && rtx < 10000) {
    const series = Math.floor(rtx / 1000)
    const model = rtx % 1000
    if (series === 2) tier = model < 70 ? 1 : 2
    else if (series === 3) tier = model <= 50 || (model === 60 && !ti) ? 1 : model < 80 ? 2 : 3
    else tier = model <= 50 || (series === 4 && model === 60 && !ti) ? 1 : model < 70 ? 2 : 3
  } else if (name.includes('GTX')) tier = 0
  else if (rx) {
    if (rx < 6600) tier = 0
    else if (rx < 6700 || (rx >= 7600 && rx < 7700)) tier = 1
    else if (rx < 6800 || (rx === 6800 && !/ XTX?\b/.test(name)) || (rx >= 7700 && rx < 7800) || (rx >= 9060 && rx < 9070)) tier = 2
    else tier = 3
  } else if (/\bARC\b/.test(name)) tier = 1
  else if (name.includes('INTEL') || (name.includes('RADEON') && /GRAPHICS|\b\d{3}M\b/.test(name))) tier = 0
  // A laptop card shares its name with a desktop one but not its power limit.
  if (/LAPTOP|MOBILE|MAX-Q/.test(name)) tier = Math.max(0, tier - 1)
  return tier as 0 | 1 | 2 | 3
}

const modes = ['ultra performance', 'performance', 'balanced', 'quality', 'native']

/**
 * The card's memory in the four groups players compare (6, 8, 12 and 16 GB
 * and up). Unknown memory is planned as 8 GB, the safe guess.
 */
type Size = 'six' | 'eight' | 'twelve' | 'sixteen'
function sizeOf(vramGb: number | null): Size {
  const vram = vramGb ?? 8
  return vram < 7 ? 'six' : vram < 11 ? 'eight' : vram < 15 ? 'twelve' : 'sixteen'
}

/**
 * Beddie 2.0: the looks after what VODKA players reported on X in December
 * 2026 (H4NK, Goosly, MatrixPov and others, gathered by the user; not measured
 * by Beddie). In short: Series S on 6 and 8 GB, Series X tried from 12 GB on a
 * strong card and used from 16 GB; DLSS Performance on 6 GB, Balanced or
 * Quality on 8 GB, Quality from 12 GB; crowds and traffic 40-50% on 6 GB,
 * 50-70% on 8 GB, 70-100% on 12 GB, 100% from 16 GB; 2x frame generation everywhere.
 * Textures are whole in every look, by the author's wish: how much of them lies
 * on the card is up to the engine's target for streaming. Players lowered them by
 * two levels on 6 GB and one on 8 GB, which the texture setting still offers.
 * Each row is [smooth, balanced, sharp].
 */
const PLAN: Record<Size, {
  mode: [number, number, number]
  population: [number, number, number]
  draw: [number, number, number]
}> = {
  six: { mode: [1, 2, 2], population: [40, 50, 50], draw: [70, 80, 100] },
  // Most 8 GB players call Balanced the steadiest; Sharp on 8 GB is where
  // "it stutters after 30 minutes" is heard.
  eight: { mode: [1, 2, 3], population: [50, 65, 65], draw: [80, 80, 100] },
  twelve: { mode: [2, 3, 3], population: [65, 75, 100], draw: [80, 100, 100] },
  sixteen: { mode: [2, 3, 3], population: [75, 100, 100], draw: [100, 100, 125] },
}

/**
 * The look advised for this PC: Smooth on 6 GB, Balanced on 8 GB, Sharp from
 * 12 GB on a card strong enough, the console look from 16 GB on the strongest.
 * A weak card stays on Smooth whatever its memory. With less than 24 GB in the
 * PC the console look, which keeps the most in memory, is not the one advised, nor Sharp, which looks
 * further still.
 * (A guess: no PC like that was measured.)
 */
export function recommendedLook(pc: Pc): LookId {
  const tier = gpuTier(pc.gpu)
  if (tier === 0) return 'smooth'
  switch (sizeOf(pc.vramGb)) {
    case 'six': return 'smooth'
    case 'eight': return 'balanced'
    case 'twelve': return tier >= 2 ? 'sharp' : 'balanced'
    case 'sixteen': return tier === 3 ? pc.ramGb && pc.ramGb < 23 ? 'balanced' : 'console' : tier === 2 ? 'sharp' : 'balanced'
  }
}

const providerFor = (pc: Pc): 'dlss' | 'fsr' => pc.nvidia && !/GTX/i.test(pc.gpu) ? 'dlss' : 'fsr'

export function planLooks(pc: Pc): LookPlan[] {
  const tier = gpuTier(pc.gpu)
  const size = sizeOf(pc.vramGb)
  const row = PLAN[size]
  const provider = providerFor(pc)
  // Every look shows a generated frame for each real one. Those keep textures
  // of their own in video memory, so the cards under 9 GB keep ray
  // reconstruction off.
  const roomy = (pc.vramGb ?? 8) >= 9
  const rayReconstruction = roomy ? 'default' : 'off'
  // A larger picture costs a step of the upscaler: one at 4K, and one at
  // 1440p on a card of the lowest two tiers. A weak card gives up one more
  // but in Sharp, which stays the step above.
  const shift = (i: number): number => (pc.lines > 1600 ? 1 : pc.lines > 1200 && tier <= 1 ? 1 : 0) + (tier === 0 && i < 2 ? 1 : 0)
  const floor = pc.lines > 1600 ? 0 : 1
  // People and cars cost processor time, and their models video memory.
  const crowd = !pc.cores || pc.cores > 8 ? 100 : pc.cores > 4 ? 75 : 50
  const listed = [40, 50, 65, 75, 85, 100]
  const population = (want: number): string => Math.max(...listed.filter(n => n <= Math.min(want, crowd))) + '%'
  // Series X from 12 GB on a strong card, Series S everywhere else.
  const seriesX = (i: number): boolean => i > 0 && tier >= 2 && (size === 'sixteen' || (size === 'twelve' && i === 2))
  // The cap the game's own frames are held to, under what a card of its kind
  // was seen to keep in traffic (an RTX 4070 kept 42-52 on Series S and 39-49
  // on Series X at 1440p, VODKA 0.7.5, @h4nkick): reports of 60 on 8 and 12 GB
  // were taken as the frame rate shown with frame generation.
  // Sharp is held one step lower than the other two.
  const fps = (i: number): LookPlan['fps'] => {
    if (size === 'six' || tier <= 1) return '30'
    if (size === 'sixteen' && tier === 3) return i < 2 ? '60' : '40'
    return i < 2 ? '40' : '30'
  }
  // A card of the lowest two tiers keeps the shorter draw distance but in Sharp.
  const draw = (i: number): string => (tier <= 1 && i < 2 ? Math.min(row.draw[i], 80) : tier < 3 ? Math.min(row.draw[i], 100) : row.draw[i]) + '%'
  return (['smooth', 'balanced', 'sharp'] as const).map((id, i) => {
    const console = seriesX(i) ? 'series-x' : 'series-s'
    // DLAA (native) only on Series X with the strongest cards from 16 GB.
    const most = console === 'series-x' && size === 'sixteen' && tier === 3 && pc.lines <= 1440 ? 4 : 3
    const step = Math.max(floor, Math.min(row.mode[i] - shift(i) + (i === 2 && most === 4 ? 1 : 0), most))
    return {
      id, console, provider, mode: modes[step], fps: fps(i), frameGeneration: '2x' as const,
      texture: 'full' as const, draw: draw(i), population: population(row.population[i]),
      rays: i === 0 && (size === 'six' || tier <= 1) ? 'light' as const : 'default' as const,
      blur: i === 0 ? 'off' as const : 'default' as const, rayReconstruction,
    }
  })
}

/** A 16 GB card reports a little less than 16. In the mode for large cards the look is made for 12 GB too. */
const consoleGb = (pc: Pc): number => pc.largeCard ? 11 : 15

/** True where the card is known to have less memory than the console look is made for. */
export const consoleTooHeavy = (pc: Pc): boolean => pc.vramGb !== null && pc.vramGb < consoleGb(pc)

/** The fourth look (`console-look.ts` has its settings). Shown on every PC, with a warning where `consoleTooHeavy`. */
export function planConsole(pc: Pc): LookPlan {
  // The preset's own advice: Series S up to 12 GB. Tequila has Series X from 12 GB on, for
  // the console's pool of textures: so has the mode for large cards, on a card strong enough.
  const roomy = (pc.vramGb ?? 0) >= 15 || (!!pc.largeCard && gpuTier(pc.gpu) >= 2 && (pc.vramGb ?? 0) >= 11)
  const provider = providerFor(pc)
  return {
    id: 'console', console: roomy ? 'series-x' : 'series-s', provider, mode: 'quality',
    fps: (pc.vramGb ?? 0) >= 15 && gpuTier(pc.gpu) === 3 ? '40' : '30', frameGeneration: '2x',
    texture: 'full', draw: '100%', population: !pc.cores || pc.cores > 8 ? '100%' : pc.cores > 4 ? '75%' : '50%',
    rays: 'default', blur: 'off', rayReconstruction: provider === 'dlss' ? 'on' : 'default',
  }
}

/** The largest listed output that fits the screen and that the card has memory for; '' when none does. */
export function outputFor(screen: { width: number; height: number }, vramGb: number | null, gpu: string, choices: readonly string[]): string {
  const vram = vramGb ?? 8
  const most = vram < 7 ? 1200 : vram < 11 || gpuTier(gpu) < 3 ? 1600 : 2160
  const aspect = screen.width / screen.height
  // Windows scaling rounds the size a web page is told.
  const fits = choices.flatMap(choice => {
    const [width, height] = choice.split('x').map(Number)
    return width <= screen.width + 3 && height <= Math.min(most, screen.height + 3) ? [{ choice, width, height }] : []
  })
  const largest = (ratio: number): string | undefined => fits
    .filter(size => Math.abs(size.width / size.height - ratio) < 0.05)
    .sort((a, b) => b.width * b.height - a.width * a.height)[0]?.choice
  return largest(aspect) ?? largest(16 / 9) ?? ''
}
