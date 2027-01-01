import assert from 'node:assert/strict'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { advancedEngineFields, graphicsTabFields, hdrSliderFields, postfxFields, upscalingTabFields, worldFields } from '../src/controls.ts'
import { consoleSettings, consoleSettingsFor, valuesAfter, valuesBefore } from '../src/console-look.ts'
import { planEngine } from '../src/pc-engine.ts'
import { consoleTooHeavy, outputFor, planConsole, planLooks, recommendedLook } from '../src/pc-looks.ts'
import { ShaderStats } from '../src/shaderStats.ts'
import { launcherScript, statements } from './launcher-source.mjs'

// Exercise the actual page logic, mocking only the host, storage and queues.
const names = ['getFieldDimState', 'runAction', 'applyGraphicsPreset', 'applyPreset', 'presetOverrides', 'graphicsPresets', 'thisPc', 'chooseFirstLook', 'tunings', 'tuningCard', 'saveTuning', 'tuningSettings', 'applyTuning', 'undoTuning',
  'showFirstRun', 'requiredSetupFailure', 'firstRunReady', 'firstRunPlayHint', 'firstRunSubtitle',
  'matchesPreset', 'graphicsSnapshot', 'settingValue', 'formatChoiceLabel', 'beginPreparation', 'finishPreparation',
  'setPlayWhenDone', 'playWhenDone', 'preparationInputs', 'preparationPaths', 'shadersReady', 'remember', 'remembered', 'isPlaying', 'isPreparing',
  'playHeading', 'statusText', 'updateTopbarLiveChip', 'updateActionbar', 'updateShaderDrawer', 'runtimeNote', 'dlssFgStackState',
  'requestPlayAfterFocus', 'renderFactsBarInner', 'keptBefore', 'enterConsole', 'leaveConsole']
const variables = ['TITLE_CASE', 'lookLabels', 'tuningKey', 'snapshotKey', 'snapshot', 'activeInputs', 'preparedInputs', 'launchAfter', 'focusAfterStart', 'beforeConsoleKey', 'beforeConsole']
const parts = statements.filter(node =>
  (ts.isFunctionDeclaration(node) && names.includes(node.name?.text)) ||
  (ts.isVariableStatement(node) && variables.includes(node.declarationList.declarations[0].name.getText())))
assert.equal(parts.length, names.length + variables.length)
const script = launcherScript(parts.map(node => node.getText().replace(/^export /, '')).join('\n'))

const outputs = ['1280x720', '1920x1080', '2560x1440', '3840x2160', '2560x1080', '3440x1440', '1920x1200']

function fixture(nvidia = true) {
  const elements = {}
  const writes = []
  const state = {
    advancedEngineFields, graphicsTabFields, hdrSliderFields, postfxFields, upscalingTabFields, worldFields, elements, writes,
    ready: true, hardwarePending: false, values: {}, pendingSettingWrites: {},
    config: { launch: { console: 'series-s', resolution: '1920x1080' }, paths: { cacheDir: 'cache' } },
    shaderStats: new ShaderStats(), telemetry: { startedAt: 1000 }, Date: { now: () => 11000 },
    setupChecks: [], selectedRuntimes: () => ({ pending: [], recommended: [] }),
    planEngine, consoleTooHeavy, outputFor, planConsole, planLooks, recommendedLook, consoleSettings, consoleSettingsFor, valuesAfter, valuesBefore, definitions: new Map([['resolution', { choices: outputs }]]),
    hardware: { gpu: nvidia ? 'NVIDIA GeForce RTX 4060' : 'AMD Radeon RX 7600', vramBytes: 8 * 2 ** 30, logicalCores: 12 },
    localStorage: { getItem: () => null, setItem() {} }, screenSize: () => ({ width: 1920, height: 1080 }), refreshSettings: async () => true,
    isNvidiaGpu: () => nvidia, compactGpuName: () => 'GPU', refreshSettingsViewPreservingFocus() {},
    el: id => elements[id], icons: { play: 'play', stop: 'stop' }, esc: String, tx: String,
    t: (key, ...values) => key.replace(/\{(\d+)\}/g, (_, index) => values[index]),
    pathsReady: () => true, getLanguage: () => 'en', formatDuration: ms => String(ms),
    saveConfig: async () => { writes.push('config') },
    flushSettingWrites() { writes.push({ ...state.pendingSettingWrites }); state.pendingSettingWrites = {} },
  }
  runInNewContext(script, state)
  return state
}

test('looks use one batch, keep a chosen resolution, and describe what they write', () => {
  for (const nvidia of [true, false]) {
    const s = fixture(nvidia)
    for (const id of ['smooth', 'balanced', 'sharp']) {
      s.applyGraphicsPreset(id)
      const [config, batch] = s.writes.splice(0)
      assert.equal(config, 'config')
      assert.equal(s.writes.length, 0)
      assert.equal(batch.frame_generation, '2x')
      assert.equal(batch.frame_rate, '30')
      assert.equal(batch.upscaler, nvidia ? 'dlss' : 'fsr')
      assert.equal(batch.frame_generator, batch.upscaler)
      assert.equal(batch.traffic_density, batch.crowd_density)
      assert.equal(batch.reflex, nvidia ? 'on' : undefined)
      assert.equal(s.config.launch.useMfgUnlocker, nvidia ? true : undefined)
      assert.equal(s.config.launch.resolution, '1920x1080')
      const selected = s.graphicsPresets().find(s.matchesPreset)
      assert.equal(selected.id, id)
      assert.ok(selected.description.includes(batch.draw_scale) && selected.description.includes(batch.crowd_density))
      assert.doesNotMatch(selected.description, /Gi?B/)
      if (!nvidia) assert.doesNotMatch(selected.description, /Reflex|DLAA|DLSS/)
    }
  }
})

test('the cards name the settings, not the frame rate, and only a small card is warned off the console look', () => {
  const s = fixture()
  const looks = s.graphicsPresets()
  assert.deepEqual([...looks.map(look => look.tooHeavy)], [false, false, false, true])
  for (const look of looks) {
    assert.doesNotMatch(look.tags.join(' '), /FPS|→/)
    assert.match(look.tags.join(' '), /^DLSS .*Textures .*Crowds and traffic \d+%.*Draw distance \d+%$/)
  }
  s.hardware.vramBytes = 16 * 2 ** 30
  assert.ok(s.graphicsPresets().every(look => !look.tooHeavy))
})

test('the console look stays selected and hands its settings back', () => {
  const s = fixture()
  s.hardware = { gpu: 'NVIDIA GeForce RTX 4080', vramBytes: 16 * 2 ** 30, logicalCores: 16 }
  s.values.water_quality = 'low'
  s.applyGraphicsPreset('sharp')
  s.applyGraphicsPreset('console')
  const selected = () => s.graphicsPresets().filter(s.matchesPreset).map(look => look.id)
  assert.deepEqual([...selected()], ['console'])
  assert.deepEqual([s.values.water_quality, s.values.ray_reconstruction, s.values.frame_generation], ['high', 'on', '2x'])
  // Picked twice: the first values are still the ones to go back to.
  s.applyGraphicsPreset('console')
  s.applyGraphicsPreset('balanced')
  assert.deepEqual([...selected()], ['balanced'])
  assert.equal(s.values.water_quality, 'low')
  assert.equal(s.values.bvh_quality, undefined)
})

test('a look sets the output of the screen only where none was chosen, and stays selected', () => {
  const s = fixture()
  s.config.launch.resolution = 'default'
  s.applyGraphicsPreset('balanced')
  assert.equal(s.config.launch.resolution, '1920x1080')
  assert.equal(s.graphicsPresets().find(s.matchesPreset).id, 'balanced')
  s.config.launch.resolution = '1280x720'
  s.applyGraphicsPreset('sharp')
  assert.equal(s.config.launch.resolution, '1280x720')
})

test('individual changes clear the look', () => {
  const s = fixture()
  s.hardwarePending = true
  s.applyGraphicsPreset('sharp')
  assert.deepEqual(s.writes, [])
  s.hardwarePending = false
  s.applyGraphicsPreset('balanced')
  for (const [target, key, value] of [[s.config.launch, 'resolution', 'default'], [s.config.launch, 'console', 'series-x'],
    [s.values, 'frame_rate', '60'], [s.values, 'upscaler', 'fsr'], [s.values, 'motion_blur', 'off'], [s.values, 'taa', '0']]) {
    const previous = target[key]
    target[key] = value
    assert.equal(s.graphicsPresets().find(s.matchesPreset), undefined, key)
    if (previous == null) delete target[key]
    else target[key] = previous
    assert.equal(s.graphicsPresets().find(s.matchesPreset).id, 'balanced')
  }
})

test('a new installation starts on the recommended look and never overrides a choice', async () => {
  const start = async change => {
    const s = fixture()
    s.boot = { defaultLaunch: { console: 'series-s' } }
    change?.(s)
    await s.chooseFirstLook()
    return s
  }
  const s = await start()
  assert.equal(s.graphicsPresets().find(s.matchesPreset).id, 'balanced')
  assert.equal((await start(s => { s.hardware.vramBytes = 6 * 2 ** 30 })).values.texture_detail, 'full')
  for (const [gb, on] of [[6, true], [8, true], [12, undefined]]) {
    assert.equal((await start(s => { s.hardware.vramBytes = gb * 2 ** 30 })).config.launch.smallCard, on)
  }
  for (const change of [
    s => { s.values.texture_detail = '1 level down' }, s => { s.config.launch.console = 'series-x' }, s => { s.firstRunPending = true },
    s => { s.ready = false }, s => { s.hardwarePending = true }, s => { s.hardware = undefined }, s => { s.config.linux = { pins: {} } },
    s => { s.process = { active: true } }, s => { s.refreshSettings = async () => false },
    s => { s.localStorage = { getItem: () => 'chosen before' } }, s => { s.localStorage = { getItem() { throw new Error('blocked') } } },
  ]) assert.deepEqual((await start(change)).writes, [], String(change))
})

test('Play when done is consumed once and only a successful current run establishes readiness', () => {
  const s = fixture()
  assert.equal(s.shadersReady(), false)
  assert.equal(s.playHeading()[0], 'Choose your look')
  assert.match(s.renderFactsBarInner(), /data-process="shaders"[^]*Get the game ready/)
  s.beginPreparation()
  s.setPlayWhenDone(true)
  s.process = { kind: 'shaders', active: false }
  s.shaderStats.ingest('prepared 5/5 shaders (3 cached, 2 newly translated, 3 pipelines, 0 skipped)')
  assert.equal(s.finishPreparation(), true)
  assert.equal(s.shadersReady(), true)
  assert.equal(s.playHeading()[0], 'Choose your look')
  assert.equal(s.renderFactsBarInner(), '')
  assert.equal(s.playWhenDone(), false)
  assert.equal(s.finishPreparation(), false)
  s.values.depth_of_field = 'off'
  assert.equal(s.shadersReady(), false)
})

test('cancelling, failure, compatibility, incomplete output and changed paths never auto-launch', () => {
  for (const change of [
    s => { s.process.cancelled = true }, s => { s.process.failed = true }, s => { s.stopping = true },
    s => { s.shaderStats.compatibility = true }, s => { s.shaderStats.ingest('PROGRESS 3/10') },
    s => { s.config.paths.cacheDir = 'changed' }, s => { s.config.paths.gameDir = 'changed' },
  ]) {
    const s = fixture()
    s.beginPreparation()
    s.setPlayWhenDone(true)
    s.process = { kind: 'shaders', active: false }
    change(s)
    assert.equal(s.finishPreparation(), false)
    assert.equal(s.playWhenDone(), false)
    assert.equal(s.shadersReady(), false)
  }
})

test('footer has no idle status, can cancel with missing data, and estimates remaining time off Play', () => {
  const s = fixture()
  assert.equal(s.statusText(), '')
  assert.equal(s.playHeading()[0], 'Choose your look')
  s.firstRunPending = true
  assert.deepEqual([...s.playHeading()], ['Set up Beddie', 'Beddie finds most things on its own.'])
  assert.equal(s.statusText(), '')
  s.firstRunPending = false
  s.ready = false
  assert.equal(s.statusText(), 'Finish setup to play')
  s.process = { kind: 'shaders', active: true }
  for (const id of ['topbar-launch', 'launch-more', 'prepare-play', 'shader-progress', 'play-after-label', 'play-after', 'shader-pct', 'shader-eta']) {
    s.elements[id] = { classList: { toggle() {} } }
  }
  s.updateActionbar()
  assert.match(s.elements['topbar-launch'].innerHTML, /Cancel/)
  assert.equal(s.elements['topbar-launch'].disabled, false)
  assert.equal(s.elements['play-after'].disabled, true)
  assert.equal(s.elements['shader-eta'].textContent, 'only needed once')
  s.shaderStats.ingest('PROGRESS 2/5')
  s.updateActionbar()
  assert.equal(s.elements['shader-pct'].textContent, '40%')
  assert.equal(s.elements['shader-eta'].textContent, 'About a minute left · only needed once')
  s.ready = true
  s.process = { kind: 'play', active: true }
  assert.equal(s.playHeading()[1], 'Changes here apply the next time you start the game. Press F10 in game to change settings now.')
  assert.equal(s.statusText(), 'Running · 10000')
  s.process = { kind: 'play', active: false, failed: true, crash: {} }
  assert.deepEqual([...s.playHeading()], ['The game closed unexpectedly', ''])
  s.process.crash = null
  assert.equal(s.playHeading()[0], 'Choose your look')
})

test('first run keeps a secondary menu and keyboard preparation focuses the checkbox only once', () => {
  for (const moved of [false, true]) {
    const s = fixture()
    const doc = s.document = { body: {} }
    for (const id of ['topbar-launch', 'launch-more', 'prepare-play', 'shader-progress', 'play-after-label', 'play-after']) {
      s.elements[id] = { classList: { toggle(key, on) { this[key] = on } }, focus() { doc.activeElement = this } }
    }
    s.ready = false
    s.updateActionbar()
    assert.equal(s.elements['topbar-launch'].disabled, true)
    assert.equal(s.elements['launch-more'].disabled, false)
    assert.equal(s.elements['launch-more'].classList.primary, false)
    s.ready = true
    s.requestPlayAfterFocus()
    s.starting = true
    s.updateActionbar()
    s.setPlayWhenDone(true)
    s.starting = false
    s.updateActionbar()
    const before = doc.activeElement = moved ? {} : doc.body
    s.process = { active: true, kind: 'shaders' }
    s.updateActionbar()
    assert.equal(doc.activeElement, moved ? before : s.elements['play-after'])
    doc.activeElement = doc.body
    s.updateActionbar()
    assert.equal(doc.activeElement, doc.body)
  }
})

test('busy footer identifies the package and percentage regardless of prior failures', () => {
  const s = fixture()
  s.process = { active: false, failed: true }
  s.runtimeBusy = true
  s.packages = [{ id: 'fsr', title: 'AMD FidelityFX FSR' }]
  s.runtimeProgress = { id: 'fsr', message: 'Downloading', bytes: 6, total: 10 }
  assert.equal(s.statusText(), 'Installing · AMD FidelityFX FSR · 60%')
})

test('inline downloads require a known missing runtime and never offer DLSS on another GPU', () => {
  const s = fixture()
  assert.equal(s.runtimeNote('dlss'), '')
  s.runtimesChecked = true
  s.packages = [{ id: 'xess', status: 'Missing' }]
  s.values.frame_generator = 'dlss'
  assert.equal(s.runtimeNote('dlss'), '')
  s.values.frame_generation = '3x'
  assert.match(s.runtimeNote('dlss'), /data-action="install-dlss-fg"/)
  assert.match(s.runtimeNote('xess'), /data-runtime="xess"/)
  s.packages = ['streamline', 'mfg', 'dlss', 'xess'].map(id => ({ id, status: 'Verified' }))
  assert.equal(s.runtimeNote('dlss'), '')
  assert.equal(s.runtimeNote('xess'), '')
  s.isNvidiaGpu = () => false
  s.packages = [{ id: 'mfg', status: 'Missing' }]
  assert.equal(s.runtimeNote('dlss'), '')
})

test('Play and Settings install only missing components and preserve a custom graphics mix', async () => {
  for (const tab of ['Play', 'Settings']) {
    const s = fixture()
    s.tab = tab
    s.runtimesChecked = true
    s.packages = [{ id: 'dlss', status: 'Verified' }, { id: 'mfg', status: 'Installed' }, { id: 'streamline', status: 'Missing' }]
    s.config.launch.useMfgUnlocker = false
    Object.assign(s.values, {
      frame_generation: '3x', frame_generator: 'dlss', upscaler: 'fsr', upscaler_mode: 'performance', reflex: 'off',
    })
    const before = structuredClone([s.config, s.values])
    const installs = []
    s.installRuntimeIds = async ids => {
      installs.push(...ids)
      for (const pkg of s.packages) if (ids.includes(pkg.id)) pkg.status = 'Verified'
    }
    const note = s.runtimeNote('dlss')
    assert.match(note, /Until they're installed, the game uses FSR/)
    assert.equal(note.match(/data-action="install-dlss-fg"/g)?.length, 1)
    await s.runAction('install-dlss-fg', { dataset: {} })
    assert.deepEqual(installs, ['streamline', 'mfg'])
    assert.deepEqual([s.config, s.values], before)
    assert.deepEqual(s.writes, [])
    assert.equal(s.runtimeNote('dlss'), '')
  }
})

test('N05 looks describe, write and match the effective values with pinned settings', () => {
  for (const nvidia of [true, false]) {
    const s = fixture(nvidia)
    s.hardware = { gpu: nvidia ? 'NVIDIA GeForce RTX 3060' : 'AMD Radeon RX 6700 XT', vramBytes: 12 * 2 ** 30, logicalCores: 12 }
    s.definitions.set('frame_generation', { label: 'Frame generation' })
    s.applyGraphicsPreset('balanced')
    assert.equal(s.writes.at(-1).frame_generation, '2x')
    s.values = {}
    s.config.linux = { pins: { frame_generation: 'off' } }
    s.applyGraphicsPreset('balanced')
    const selected = s.graphicsPresets().find(s.matchesPreset)
    assert.equal(selected.id, 'balanced')
    assert.doesNotMatch(selected.description + selected.tags, /2[×x]/)
    assert.match(selected.description, /Unchanged by preset · Frame generation: Off/)
    assert.equal('frame_generation' in s.writes.at(-1), false)
    assert.equal(s.settingValue('frame_generation'), 'off')
  }
})

test('a suggestion stays with its look, can be undone, and never follows to another card', () => {
  const s = fixture()
  const saved = new Map()
  s.localStorage = { getItem: key => saved.get(key) ?? null, setItem: (key, value) => saved.set(key, value) }
  const selected = () => s.graphicsPresets().find(s.matchesPreset)
  s.applyGraphicsPreset('balanced')
  s.applyTuning({ fps: '20', population: '50%' })
  assert.deepEqual([s.values.frame_rate, s.values.crowd_density, s.values.traffic_density], ['20', '50%', '50%'])
  assert.deepEqual([selected().id, selected().tuned, selected().tags[2]], ['balanced', true, 'Crowds and traffic 50%'])
  s.applyTuning({ texture: '2 levels down' })
  assert.deepEqual([s.values.frame_rate, s.values.texture_detail], ['20', '2 levels down'])
  s.applyGraphicsPreset('smooth')
  assert.deepEqual([s.values.frame_rate, selected().tuned], ['30', false])
  s.applyGraphicsPreset('balanced')
  assert.equal(s.values.frame_rate, '20')
  s.undoTuning()
  assert.deepEqual([s.values.frame_rate, s.values.texture_detail, selected().tuned], ['30', 'full', false])
  s.applyTuning({ fps: '20' })
  s.hardware = { ...s.hardware, gpu: 'NVIDIA GeForce RTX 5060' }
  assert.ok(s.graphicsPresets().every(look => !look.tuned && look.settings.frame_rate !== '20'))
  // What 2.4.1 and older learned about textures is forgotten, the rest stays.
  saved.set('beddie.tuning', JSON.stringify({ card: `${s.hardware.gpu} ${s.hardware.vramBytes}`,
    looks: { smooth: { texture: '2 levels down' }, balanced: { texture: '1 level down', fps: '20' } } }))
  const [smooth, balanced] = s.graphicsPresets()
  assert.deepEqual([smooth.tuned, smooth.settings.texture_detail, balanced.tuned, balanced.settings.texture_detail, balanced.settings.frame_rate],
    [false, 'full', true, 'full', '20'])
  saved.clear()
  // A player's own mix gets only the suggested settings.
  s.values = { upscaler_mode: 'quality', frame_rate: '60' }
  s.applyTuning({ fps: '30' })
  assert.deepEqual({ ...s.values }, { upscaler_mode: 'quality', frame_rate: '30' })
})

test('Play names the card the looks were made for', () => {
  const s = fixture()
  assert.equal(s.playHeading()[1], 'Looks set up for your PC: GPU, 8 GB')
  s.hardware.vramBytes = 6143 * 2 ** 20
  assert.equal(s.playHeading()[1], 'Looks set up for your PC: GPU, 6 GB')
  s.hardware = undefined
  assert.equal(s.playHeading()[1], 'GPU')
})
