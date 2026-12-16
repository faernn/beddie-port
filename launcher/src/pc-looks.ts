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

const modes = ['ultra performance', 'performance', 'balanced', 'quality', 'native']

/** The middle look's upscaler step. A third of the size only pays at 4K. */
function middleStep(tier: number, lines: number): number {
  if (lines <= 1200) return [1, 2, 3, 3][tier]
  if (lines <= 1600) return [1, 1, 2, 3][tier]
  return [0, 0, 1, 2][tier]
}

export function recommendedLook(pc: Pc): LookId {
  return (pc.vramGb !== null && pc.vramGb < 7) || gpuTier(pc.gpu) === 0 ? 'smooth' : 'balanced'
}

const providerFor = (pc: Pc): 'dlss' | 'fsr' => pc.nvidia && !/GTX/i.test(pc.gpu) ? 'dlss' : 'fsr'

export function planLooks(pc: Pc): LookPlan[] {
  const tier = gpuTier(pc.gpu)
  const vram = pc.vramGb ?? 8
  const six = vram < 7
  const eight = !six && vram < 9
  // Every look shows a generated frame for each real one. Those keep textures
  // of their own in video memory, so smaller cards give up detail for them.
  const roomy = vram >= 9
  const large = vram >= 11
  const provider = providerFor(pc)
  const floor = pc.lines > 1600 ? 0 : 1
  const middle = Math.min(middleStep(tier, pc.lines), large ? 3 : 2)
  const step = (n: number): string => modes[Math.max(floor, Math.min(n, large && tier === 3 && pc.lines <= 1200 ? 4 : 3))]
  // People and cars cost processor time, and their models video memory.
  const crowd = !pc.cores || pc.cores > 8 ? 100 : pc.cores > 4 ? 75 : 50
  const population = (most: number): string => Math.min(crowd, most) + '%'
  const rayReconstruction = roomy ? 'default' : 'off'
  // An RTX 4070 with a fast processor holds 42-52 (Series S) or 39-49 (Series X)
  // in traffic at 1440p and DLSS Quality, and 30-40 in the heaviest fights
  // (VODKA 0.7.5, measured by @h4nkick). A cap above what is held is uneven.
  const fast = roomy && tier === 3
  const shared = { provider, rayReconstruction, frameGeneration: '2x' } as const
  return [
    {
      ...shared, id: 'smooth', console: 'series-s', mode: step(middle - 1), fps: fast ? '40' : '30',
      texture: six ? '2 levels down' : large ? 'full' : '1 level down',
      draw: six ? '70%' : '80%', population: population(50), rays: six || tier <= 1 ? 'light' : 'default', blur: 'off',
    },
    {
      ...shared, id: 'balanced', console: large && tier >= 2 ? 'series-x' : 'series-s', mode: step(middle), fps: fast && vram >= 15 ? '40' : '30',
      texture: six ? '2 levels down' : eight ? '1 level down' : 'full',
      draw: six || tier <= 1 ? '80%' : '100%', population: population(six ? 65 : eight ? 75 : 100), rays: 'default', blur: 'default',
    },
    {
      ...shared, id: 'sharp', console: large ? 'series-x' : 'series-s', mode: step(middle + 1), fps: '30',
      texture: six || eight ? '1 level down' : 'full',
      draw: large && tier >= 2 ? '125%' : '100%', population: population(six ? 75 : 100), rays: 'default', blur: 'default',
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
  const provider = providerFor(pc)
  return {
    id: 'console', console: roomy ? 'series-x' : 'series-s', provider, mode: 'quality',
    fps: roomy && gpuTier(pc.gpu) === 3 ? '40' : '30', frameGeneration: '2x',
    texture: 'full', draw: '100%', population: !pc.cores || pc.cores > 8 ? '100%' : '75%',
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
