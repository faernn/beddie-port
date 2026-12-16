// Works out three looks for one PC. Pure: everything it knows comes in through `Pc`.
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
  /** Lines of the picture the game puts out. */
  lines: number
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

/**
 * What a card keeps up, one step finer than `gpuTier`. Measured frames are the game's own, never generated ones:
 * - entry: no DLSS, or 4 GB.
 * - six: RTX with 6 GB. On an RTX 4050 laptop (i5-13420H, 1080p) a picture at Balanced with textures one level down ran at 19 FPS,
 *   where the half size one with textures two levels down ran at 17, on another route, in the same video memory. The
 *   frame waited for the processor, so the soft picture bought nothing.
 * - mid: RTX 3060 and 4060 class.
 * - good: RTX 3060 Ti class. It held 28-29 from 1280x720 at 1080p, in 5.9-6.1 GB (@bondy_inx, VODKA 0.7.5). An RTX 3070
 *   had 24-25 at 1440p, so 8 GB cards get half of it there. An RTX 5060 Ti with 16 GB had 30 at Ultra Quality (@ebersente).
 * - strong: an RTX 4070 at 1440p and DLSS Quality had 42-52 in traffic and 40 in the heaviest fights as a Series S, and
 *   39-49 and 30 as a Series X (@h4nkick, VODKA 0.7.5). So Series S for 40, Series X for 30.
 * - top: 16 GB and more. An RTX 4080 had 30 at 1440p native as a Series X.
 */
type Class = 'entry' | 'six' | 'mid' | 'good' | 'strong' | 'top'

function classOf(pc: Pc): Class {
  const tier = gpuTier(pc.gpu)
  const vram = pc.vramGb ?? 8
  if (vram < 7) return vram >= 5 && providerFor(pc) === 'dlss' ? 'six' : 'entry'
  if (tier === 0) return 'entry'
  if (tier === 1) return 'mid'
  if (tier === 2 || vram < 9) return 'good'
  return vram >= consoleGb ? 'top' : 'strong'
}

const third = 'ultra performance', half = 'performance', middle = 'balanced', twoThirds = 'quality', most = 'ultra quality', whole = 'native'
type Steps = readonly [smooth: string, balanced: string, sharp: string]

/** The upscaler's step by card, at 1080, 1440 and 2160 lines of output. A third of the size only pays at 4K. */
const steps: Readonly<Record<Class, readonly [Steps, Steps, Steps]>> = {
  entry: [[half, half, middle], [half, half, middle], [third, third, half]],
  six: [[middle, twoThirds, twoThirds], [half, half, middle], [third, third, half]],
  mid: [[half, middle, twoThirds], [half, half, middle], [third, third, half]],
  good: [[middle, twoThirds, twoThirds], [half, half, middle], [third, half, half]],
  strong: [[twoThirds, most, whole], [middle, twoThirds, twoThirds], [half, half, middle]],
  top: [[twoThirds, most, whole], [middle, twoThirds, most], [half, middle, twoThirds]],
}

export function recommendedLook(pc: Pc): LookId {
  return (pc.vramGb !== null && pc.vramGb < 7) || gpuTier(pc.gpu) === 0 ? 'smooth' : 'balanced'
}

const providerFor = (pc: Pc): 'dlss' | 'fsr' => pc.nvidia && !/GTX/i.test(pc.gpu) ? 'dlss' : 'fsr'

/** People and cars cost processor time. A Ryzen 5 5600 (12 threads) was 80-90 % busy in crowded places. */
const crowdFor = (cores: number): number => !cores || cores > 12 ? 100 : cores > 8 ? 75 : 50

export function planLooks(pc: Pc): LookPlan[] {
  const card = classOf(pc)
  const vram = pc.vramGb ?? 8
  const six = vram < 7
  const eight = !six && vram < 9
  // Every look shows a generated frame for each real one. Those keep textures
  // of their own in video memory, so smaller cards give up detail for them.
  const roomy = vram >= 9
  const large = vram >= 11
  const fast = card === 'strong' || card === 'top'
  const output = pc.lines <= 1200 ? 0 : pc.lines <= 1600 ? 1 : 2
  // The memory of a larger card carries a step more at 1440p.
  const picture: Steps = card === 'good' && large && output === 1 ? [half, middle, twoThirds] : steps[card][output]
  // Native is made for the Series X picture.
  const sharpest = picture[2] === whole && !large ? most : picture[2]
  const population = (top: number): string => Math.min(crowdFor(pc.cores), top) + '%'
  const shared = { provider: providerFor(pc), rayReconstruction: roomy ? 'default' : 'off', frameGeneration: '2x' } as const
  return [
    {
      ...shared, id: 'smooth', console: 'series-s', mode: picture[0], fps: fast ? '40' : '30',
      texture: six ? '2 levels down' : large ? 'full' : '1 level down',
      draw: six ? '70%' : '80%', population: population(50), rays: six || card === 'entry' || card === 'mid' ? 'light' : 'default', blur: 'off',
    },
    {
      // 40 is 80 on the screen. A cap above what is held is uneven.
      ...shared, id: 'balanced', console: card === 'top' ? 'series-x' : 'series-s', mode: picture[1], fps: fast && output < 2 ? '40' : '30',
      texture: card === 'entry' && six ? '2 levels down' : large ? 'full' : '1 level down',
      draw: six || card === 'entry' || card === 'mid' ? '80%' : eight ? '90%' : '100%', population: population(six || eight ? 75 : 100),
      rays: six ? 'light' : 'default', blur: 'default',
    },
    {
      // The clearest picture: nothing smears it.
      ...shared, id: 'sharp', console: large && (fast || card === 'good') ? 'series-x' : 'series-s', mode: sharpest, fps: '30',
      texture: roomy ? 'full' : '1 level down',
      draw: card === 'top' ? '125%' : '100%', population: population(six ? 75 : 100), rays: 'default', blur: 'off',
    },
  ]
}

/** A 16 GB card reports a little less than 16. */
const consoleGb = 15

/** True where the card is known to have less memory than the console look is made for. */
export const consoleTooHeavy = (pc: Pc): boolean => pc.vramGb !== null && pc.vramGb < consoleGb

/** The fourth look (`console-look.ts` has its settings). Shown on every PC, with a warning where `consoleTooHeavy`. */
export function planConsole(pc: Pc): LookPlan {
  // The preset's own advice: Series S up to 12 GB.
  const roomy = (pc.vramGb ?? 0) >= consoleGb
  // Under 9 GB whole textures and Ray Reconstruction do not fit beside the rest: they load late and the game crawls.
  const small = (pc.vramGb ?? 8) < 9
  const fast = classOf(pc) === 'top'
  const provider = providerFor(pc)
  const mode = fast && pc.lines <= 1200 ? most : fast && pc.lines > 1600 ? middle : twoThirds
  return {
    id: 'console', console: roomy ? 'series-x' : 'series-s', provider, mode,
    fps: fast && pc.lines <= 1600 ? '40' : '30', frameGeneration: '2x',
    texture: small ? '1 level down' : 'full', draw: '100%', population: crowdFor(pc.cores) + '%',
    rays: 'default', blur: 'off', rayReconstruction: provider !== 'dlss' ? 'default' : small ? 'off' : 'on',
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
