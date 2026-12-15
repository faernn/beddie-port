import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { launcherScript } from './launcher-source.mjs'
import { BRAND } from '../src/brand.ts'
import { gpuTier, outputFor, planLooks, recommendedLook } from '../src/pc-looks.ts'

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

const pc = (gpu, vramGb, more = {}) => ({ gpu, vramGb, nvidia: /NVIDIA/.test(gpu), cores: 12, lines: 1080, ...more })
const looks = (...args) => Object.fromEntries(planLooks(pc(...args)).map(look => [look.id, look]))

test('cards are graded by name, laptops one step lower', () => {
  for (const [names, tier] of [
    [['NVIDIA GeForce GTX 1660', 'AMD Radeon RX 580', 'AMD Radeon RX 6500 XT', 'Intel(R) UHD Graphics 770', 'AMD Radeon(TM) Graphics', 'AMD Radeon 780M Graphics'], 0],
    [['NVIDIA GeForce RTX 2060', 'NVIDIA GeForce RTX 3060', 'NVIDIA GeForce RTX 4060', 'NVIDIA GeForce RTX 3070 Laptop GPU', 'AMD Radeon RX 6600 XT', 'AMD Radeon RX 7600', 'Intel(R) Arc(TM) B580 Graphics'], 1],
    [['NVIDIA GeForce RTX 2070', 'NVIDIA GeForce RTX 3060 Ti', 'NVIDIA GeForce RTX 4060 Ti', 'NVIDIA GeForce RTX 5060', 'AMD Radeon RX 6700 XT', 'AMD Radeon RX 6800', 'Some Card', ''], 2],
    [['NVIDIA GeForce RTX 3080', 'NVIDIA GeForce RTX 4070 SUPER', 'NVIDIA GeForce RTX 5090', 'AMD Radeon RX 6800 XT', 'AMD Radeon RX 7800 XT', 'AMD Radeon RX 9070 XT'], 3],
  ]) for (const name of names) assert.equal(gpuTier(name), tier, name)
})

test('cards under 9 GB spare video memory in every look: no generated frames, no ray reconstruction, Series S, 30 FPS', () => {
  for (const [gpu, gb] of [['NVIDIA GeForce RTX 2060', 6], ['NVIDIA GeForce RTX 4060', 8], ['NVIDIA GeForce RTX 3070', 8], ['AMD Radeon RX 7600', 8], ['Unknown', null]]) {
    for (const look of planLooks(pc(gpu, gb))) {
      assert.deepEqual([look.frameGeneration, look.rayReconstruction, look.console, look.fps], ['off', 'off', 'series-s', '30'], gpu)
    }
  }
  const six = looks('NVIDIA GeForce RTX 2060', 6)
  const eight = looks('NVIDIA GeForce RTX 4060', 8)
  assert.deepEqual([six.smooth, six.balanced, six.sharp].map(look => look.texture), ['2 levels down', '1 level down', '1 level down'])
  assert.deepEqual([eight.smooth, eight.balanced, eight.sharp].map(look => look.texture), ['1 level down', '1 level down', 'full'])
  assert.deepEqual([eight.smooth, eight.balanced, eight.sharp].map(look => look.mode), ['performance', 'balanced', 'quality'])
})

test('the recommendation agrees with the PC check, which asks 6 GB cards for textures two levels down', () => {
  const check = read('../src-tauri/src/pcsetup.rs')
  assert.match(check, /vram_gb < 7\.0 \{\s*Some\(\("series-s", "2 levels down"\)\)/)
  const card = pc('NVIDIA GeForce RTX 2060', 6)
  assert.equal(recommendedLook(card), 'smooth')
  assert.equal(planLooks(card).find(look => look.id === 'smooth').texture, '2 levels down')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4060', 8)), 'balanced')
  assert.equal(recommendedLook(pc('NVIDIA GeForce GTX 1080 Ti', 11)), 'smooth')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4090', 24)), 'balanced')
})

test('a large memory does not make a modest card strong, and GTX cards get FSR', () => {
  const modest = looks('NVIDIA GeForce RTX 3060', 12)
  assert.deepEqual([modest.balanced.console, modest.balanced.fps, modest.balanced.mode], ['series-s', '30', 'balanced'])
  const strong = looks('NVIDIA GeForce RTX 4080', 16, { lines: 1440 })
  assert.deepEqual([strong.balanced.console, strong.balanced.fps, strong.balanced.mode], ['series-x', '60', 'quality'])
  assert.equal(looks('NVIDIA GeForce GTX 1660', 6).smooth.provider, 'fsr')
})

test('every combination gives three different looks of values the engine accepts, each step no lighter than the last', () => {
  const engine = read('../../crates/larp-game/src/settings.rs')
  const order = ['ultra performance', 'performance', 'balanced', 'quality', 'native']
  for (const gpu of ['NVIDIA GeForce GTX 1660', 'NVIDIA GeForce RTX 3060', 'NVIDIA GeForce RTX 3070', 'AMD Radeon RX 7900 XT'])
    for (const gb of [4, 6, 8, 10, 12, 24]) for (const lines of [720, 1080, 1440, 2160]) for (const cores of [0, 4, 8, 16]) {
      const plans = planLooks(pc(gpu, gb, { lines, cores }))
      assert.deepEqual(plans.map(look => look.id), ['smooth', 'balanced', 'sharp'])
      assert.equal(new Set(plans.map(({ id, ...look }) => JSON.stringify(look))).size, 3)
      plans.forEach((look, i) => {
        for (const value of [look.mode, look.texture, look.draw, look.population]) assert.ok(engine.includes(`c("${value}"`), value)
        assert.ok(look.mode !== 'native' || look.console === 'series-x')
        if (!i) return
        assert.ok(order.indexOf(look.mode) >= order.indexOf(plans[i - 1].mode))
        assert.ok(parseInt(look.draw) >= parseInt(plans[i - 1].draw) && parseInt(look.population) >= parseInt(plans[i - 1].population))
      })
    }
})

test('the output fits the screen and the memory of the card', () => {
  const sizes = ['1280x720', '1920x1080', '1920x1200', '2560x1080', '2560x1440', '3440x1440', '3840x2160']
  const at = (width, height, gb, gpu = 'NVIDIA GeForce RTX 4080') => outputFor({ width, height }, gb, gpu, sizes)
  assert.equal(at(1920, 1080, 6), '1920x1080')
  assert.equal(at(1919, 1079, 6), '1920x1080')
  assert.equal(at(2560, 1440, 6), '1920x1080')
  assert.equal(at(2560, 1440, 8), '2560x1440')
  assert.equal(at(3840, 2160, 8), '2560x1440')
  assert.equal(at(3840, 2160, 16), '3840x2160')
  assert.equal(at(3840, 2160, 12, 'NVIDIA GeForce RTX 3060'), '2560x1440')
  assert.equal(at(3440, 1440, 6), '2560x1080')
  assert.equal(at(1366, 768, 6), '1280x720')
  assert.equal(at(800, 600, 6), '')
})

test('the everyday view hides expert settings but every setting keeps a home', async () => {
  const { registerHooks } = await import('node:module')
  registerHooks({ resolve: (specifier, context, next) =>
    next(/^\.\.?\//.test(specifier) && !/\.\w+$/.test(specifier) ? specifier + '.ts' : specifier, context) })
  const { everydayTabs, isAdvancedKey, settingsSections } = await import('../src/pages/settings/sections.ts')
  const sections = settingsSections([{ key: 'bvh_quality', advanced: true }])
  for (const id of ['advanced', 'experimental', 'folders']) assert.ok(!everydayTabs.has(id), id)
  const everyday = sections.filter(section => everydayTabs.has(section.id))
  const shown = Object.fromEntries(everyday.map(({ id, keys }) => [id, keys.filter(key => !isAdvancedKey(id, key))]))
  for (const [id, keys] of Object.entries(shown)) assert.ok(keys.length, id + ' would be an empty tab')
  assert.ok(shown.graphics.includes('resolution') && shown.quality.includes('texture_detail'))
  assert.ok(isAdvancedKey('graphics', 'allowTearing') && isAdvancedKey('upscaling', 'neural_rendering'))
  assert.ok(sections.some(section => section.keys.includes('bvh_quality')))
})

test('Logs has no page: old links land on Play and the folder stays one click away', () => {
  const shell = read('../src/shell.ts')
  assert.doesNotMatch(shell, /page: logsPage|data-tab="Logs"/)
  assert.match(shell, /id="more-menu"[^]*data-action="open-logs"/)
})
