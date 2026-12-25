import { state } from './state'

// The backend validates folders, but does not inspect a cache at startup.
// Only a completed, non-legacy run for these inputs can establish readiness.
function preparationPaths(): string {
  const { gameDir, larpExe, dataDir, cacheDir, shaderReplace } = state.config.paths
  return JSON.stringify([gameDir, larpExe, dataDir, cacheDir, shaderReplace])
}

function preparationInputs(): string {
  const effects = ['depth_of_field', 'vignette', 'aim_vignette', 'dark_edges', 'heat_haze']
  return JSON.stringify([preparationPaths(), state.config.launch.prepareMode,
    ...effects.map(key => state.values[key])])
}

let activeInputs: { paths: string; settings: string } | undefined
let preparedInputs: string | undefined
// Beddie: kept across starts, or the launcher would ask for it every time.
// Another build may need another run, so the engine exe's SHA-256 is part of
// it (Bogdy's engineprep); the launcher version stands in where the exe
// cannot be read.
function stamp(): string {
  return state.boot?.engineSha256 || state.boot?.appVersion || ''
}

const preparedKey = 'beddie.prepared'

function remembered(): string | undefined {
  try { return localStorage.getItem(preparedKey) ?? undefined } catch { return undefined }
}

function remember(inputs: string | undefined): void {
  preparedInputs = inputs
  try {
    if (inputs) localStorage.setItem(preparedKey, stamp() + inputs)
    else localStorage.removeItem(preparedKey)
  } catch { /* session only */ }
}

let launchAfter = false

function shadersReady(): boolean {
  const inputs = preparationInputs()
  return preparedInputs ? preparedInputs === inputs : remembered() === stamp() + inputs
}

function playWhenDone(): boolean {
  return launchAfter
}

function setPlayWhenDone(value: boolean): void {
  launchAfter = value
}

function beginPreparation(): void {
  activeInputs = { paths: preparationPaths(), settings: preparationInputs() }
  remember(undefined)
}

// Consume the one-shot request even on cancellation, failure or a path change.
function finishPreparation(): boolean {
  const inputs = activeInputs
  activeInputs = undefined
  const requested = launchAfter
  launchAfter = false
  const status = state.process
  if (!inputs || !status || status.active || status.kind !== 'shaders' || status.cancelled ||
      status.failed || state.stopping || state.shaderStats.compatibility ||
      status.message === 'Shader translation finished in compatibility mode') return false
  const { done, total } = state.shaderStats
  if (total != null && (!total || done == null || done < total)) return false
  if (inputs.paths !== preparationPaths()) return false
  if (state.shaderStats.newlyTranslated != null) remember(inputs.settings)
  return requested && state.ready && !state.cacheWrite && (!state.cacheEdit || state.cacheEdit.value === state.config.paths.cacheDir)
}

export { beginPreparation, finishPreparation, playWhenDone, setPlayWhenDone, shadersReady }
