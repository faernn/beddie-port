// What the engine does by itself on a PC like this one, for the Play page. Pure.
// The numbers are the native engine's own, from its `system/pool_size.rs`,
// `system/warm.rs` (`mib`) and `render/small_card.rs` (`target_of`).

export type EnginePlan = {
  /** The 6/8 GB mode: cards with less than 10 GB. */
  smallCard: boolean
  /** What the engine aims to have of textures on the card, in MB. Null: what the game has by itself. */
  textureMb: number | null
  /** PC memory kept for unpacked textures, and how much more while that is free. */
  cacheMb: number
  moreCacheMb: number
}

/** `large`: the mode for cards of 10 GB and more is switched on. */
export function planEngine(vramGb: number | null, ramGb: number | null, large = false): EnginePlan {
  const smallCard = vramGb !== null && vramGb < 10
  // Windows reports a little less than what is installed. Whole GB, as the engine counts.
  const ram = Math.floor(ramGb ?? 0)
  const cacheMb = ram >= 48 ? 768 : ram >= 24 ? 256 : ram >= 15 ? 192 : 0
  const vram = vramGb ?? 0
  const textureMb = vram >= 19.5 ? (large ? Math.min(14336, Math.floor(vram * 1024 * 0.6)) : 12288) : vram >= 14 ? (large ? Math.min(9216, Math.floor(vram * 1024 * 0.6)) : 8192) : vram >= 5.5 && vram < 7 ? 2600 : null
  const moreCacheMb = !cacheMb ? 0 : smallCard ? 1024 : large && vram >= 10 ? (ram >= 28 ? 2048 : 1024) : 0
  return { smallCard, textureMb, cacheMb, moreCacheMb }
}
