import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { launcherScript } from './launcher-source.mjs'
import { BRAND } from '../src/brand.ts'

const read = file => readFileSync(new URL(file, import.meta.url), 'utf8')

test('the updater inherited from VODKA stays unreachable until Beddie has its own feed', () => {
  assert.equal(BRAND.updates, false)
  const source = read('../src/updates.ts')
  const menu = source.slice(source.indexOf('function updateMenu()'), source.indexOf('function drawUpdateUi()'))
  const s = { BRAND, boot: { appVersion: '1', platform: { updateMode: 'automatic' } }, tx: String, icons: {} }
  runInNewContext(launcherScript(menu), s)
  assert.doesNotMatch(s.updateMenu(), /check-update|previous-versions|data-link/)
  assert.match(read('../src/main.ts'), /if \(!BRAND\.updates && state\.boot\.platform\) state\.boot\.platform\.updateMode = 'manual'/)
})

test('the 6 GB preset caps frames, turns frame generation off and uses only values the engine accepts', () => {
  const source = read('../src/graphics-presets.ts')
  const code = source.slice(source.indexOf('type Profile'), source.indexOf('// Preserve the player'))
  for (const nvidia of [true, false]) {
    const s = {
      config: {}, definitions: new Map(), isNvidiaGpu: () => nvidia, formatChoiceLabel: String,
      t: (text, ...args) => text.replace(/\{(\d)\}/g, (_, i) => args[i]),
    }
    runInNewContext(launcherScript(code), s)
    const [preset, ...others] = s.graphicsPresets()
    assert.equal(preset.id, 'vram-6gb')
    assert.equal(preset.launch.console, 'series-s')
    assert.equal(preset.settings.frame_generation, 'off')
    assert.equal(preset.settings.frame_rate, '30')
    assert.equal(preset.settings.upscaler, nvidia ? 'dlss' : 'fsr')
    assert.doesNotMatch(preset.description, /FG 2×/)
    for (const other of others) assert.equal(other.settings.frame_generation, '2x')
    const engine = read('../../crates/larp-game/src/settings.rs')
    for (const [key, value] of Object.entries(preset.settings)) {
      assert.ok(engine.includes(`key: "${key}"`), key)
      assert.ok(engine.includes(`c("${value}"`), key + ' ' + value)
    }
  }
})
