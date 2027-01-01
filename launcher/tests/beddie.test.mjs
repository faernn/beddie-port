import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import { launcherScript } from './launcher-source.mjs'
import { BRAND } from '../src/brand.ts'
import { adviseAfterPlay, ENOUGH, goesInByItself, measuredVram, newPlaySession, readPlayLine } from '../src/play-advice.ts'
import { consoleSettings, consoleSettingsFor, valuesAfter, valuesBefore } from '../src/console-look.ts'
import { consoleTooHeavy, gpuTier, outputFor, planConsole, planLooks, recommendedLook } from '../src/pc-looks.ts'

const read = file => readFileSync(new URL(file, import.meta.url), 'utf8')

test("the updater asks for Beddie's own releases and never for VODKA's", () => {
  assert.equal(BRAND.updates, true)
  const updater = read('../src-tauri/src/updater.rs') + read('../src-tauri/src/updater/history.rs')
  // The tests' own bad addresses are left out; Windows checks out with CRLF.
  const code = updater.split(/#\[cfg\(test\)\]\r?\nmod tests/).map((part, i) => i ? '' : part).join('')
  assert.match(code, /pub const REPO: &str = "faernn\/beddie-port"/)
  assert.match(code, /api\.github\.com\/repos\/faernn\/beddie-port\/releases/)
  assert.doesNotMatch(code, /skuza-oss|gtahub/)
  // The release workflow refuses a tag the launcher would not report.
  const version = read('../src-tauri/beddie-version').trim()
  assert.match(version, /^\d+\.\d+\.\d+$/)
  assert.match(read('../../.github/workflows/release.yml'), /version="v\$\(cat launcher\/src-tauri\/beddie-version\)"/)
  assert.match(read('../../.github/workflows/release.yml'), /Beddie-win64\.zip SHA256SUMS\.txt/)
})

test('release notes are shown without their Markdown', () => {
  const source = read('../src/updates.ts')
  const s = {}
  runInNewContext(launcherScript(source.slice(source.indexOf('function plainNotes'), source.indexOf('function releaseSummary'))), s)
  assert.equal(s.plainNotes('## Yeni\n\n\n- **Hazırla** [burada](https://x.y) `a`\n<!-- gizli -->\n  * iki'), 'Yeni\n\n• Hazırla burada a\n\n  • iki')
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

test('every look shows two frames for each real one, and small cards give up detail for it', () => {
  for (const gpu of ['NVIDIA GeForce RTX 2060', 'NVIDIA GeForce RTX 4060', 'NVIDIA GeForce RTX 5090', 'AMD Radeon RX 7600', 'Unknown'])
    for (const gb of [4, 6, 8, 10, 12, 24, null]) for (const look of planLooks(pc(gpu, gb))) {
      assert.equal(look.frameGeneration, '2x')
      if (gb !== null && gb >= 9) continue
      assert.deepEqual([look.rayReconstruction, look.console], ['off', 'series-s'], gpu)
      assert.ok(['30', '40'].includes(look.fps), gpu)
      assert.equal(look.texture, 'full')
    }
  const six = looks('NVIDIA GeForce RTX 2060', 6)
  const eight = looks('NVIDIA GeForce RTX 4060', 8)
  assert.deepEqual([six.smooth, six.balanced, six.sharp].map(look => look.population), ['40%', '50%', '50%'])
  assert.equal(looks('NVIDIA GeForce RTX 4070', 12).balanced.texture, 'full')
  assert.deepEqual([eight.smooth, eight.balanced, eight.sharp].map(look => look.mode), ['performance', 'balanced', 'quality'])
})

test('the recommendation agrees with the PC check, and both leave textures whole', () => {
  const check = read('../src-tauri/src/pcsetup.rs')
  assert.match(check, /vram_gb < 11\.0 \{\s*Some\(\("series-s", "default"\)\)/)
  const card = pc('NVIDIA GeForce RTX 2060', 6)
  assert.equal(recommendedLook(card), 'smooth')
  assert.equal(planLooks(card).find(look => look.id === 'smooth').texture, 'full')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4060', 8)), 'balanced')
  assert.equal(recommendedLook(pc('NVIDIA GeForce GTX 1080 Ti', 11)), 'smooth')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 3060', 12)), 'balanced')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4070', 12)), 'sharp')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4060 Ti', 16)), 'sharp')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4090', 24)), 'console')
  assert.equal(recommendedLook(pc('NVIDIA GeForce RTX 4050 Laptop GPU', 6)), 'smooth')
})

test('a large memory does not make a modest card strong, and GTX cards get FSR', () => {
  const modest = looks('NVIDIA GeForce RTX 3060', 12)
  assert.deepEqual([modest.balanced.console, modest.balanced.fps, modest.balanced.mode], ['series-s', '30', 'quality'])
  assert.equal(modest.sharp.console, 'series-s')
  const strong = looks('NVIDIA GeForce RTX 4080', 16, { lines: 1440 })
  assert.deepEqual([strong.balanced.console, strong.balanced.fps, strong.balanced.mode], ['series-x', '60', 'quality'])
  assert.deepEqual([strong.sharp.mode, strong.sharp.fps], ['native', '40'])
  // Series X is tried from 12 GB on a strong card, in Sharp only; it is held lower than the rest.
  const twelve = looks('NVIDIA GeForce RTX 4070', 12, { lines: 1440 })
  assert.deepEqual([twelve.balanced.console, twelve.sharp.console, twelve.sharp.fps], ['series-s', 'series-x', '30'])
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

test('every PC has the console look, with a warning under 16 GB, of values the engine accepts', () => {
  for (const [gpu, gb, heavy] of [['NVIDIA GeForce RTX 4050 Laptop GPU', 6, true], ['NVIDIA GeForce RTX 4070', 11.99, true],
    ['NVIDIA GeForce RTX 4080', 15.99, false], ['AMD Radeon RX 7900 XT', 20, false], ['', null, false]]) {
    assert.equal(consoleTooHeavy(pc(gpu, gb)), heavy, gpu)
    assert.equal(planConsole(pc(gpu, gb)).id, 'console')
  }
  const amd = planConsole(pc('AMD Radeon RX 7900 XT', 20))
  assert.deepEqual([amd.provider, amd.rayReconstruction], ['fsr', 'default'])
  const look = planConsole(pc('NVIDIA GeForce RTX 4070', 11.99))
  assert.deepEqual([look.console, look.fps, look.frameGeneration, look.rayReconstruction], ['series-s', '30', '2x', 'on'])
  const strong = planConsole(pc('NVIDIA GeForce RTX 4090', 24))
  assert.deepEqual([strong.console, strong.fps], ['series-x', '40'])
  assert.deepEqual([4, 8, 16].map(cores => planConsole(pc('NVIDIA GeForce RTX 4090', 24, { cores })).population), ['50%', '75%', '100%'])
  const engine = read('../../crates/larp-game/src/settings.rs')
  const levels = { QUALITY: ['low', 'medium', 'high', 'ultra'], SWITCH: ['off', 'on'] }
  for (const [key, value] of [...Object.entries(consoleSettings), ...Object.entries(consoleSettingsFor(true, 24, true)).filter(([key]) => key !== 'raw_reflections')]) {
    const [, about, kind] = engine.match(new RegExp(`untested\\("${key}", "[^"]*", "([^"]*)", 0x\\w+, Kind::\\w+, (.*?), When::`)) ?? []
    assert.ok(kind, key)
    assert.doesNotMatch(about, /no reader of it was found/, key)
    assert.ok(levels[kind]?.includes(value) || kind.includes(`c("${value}"`), key)
  }
})

test('in the mode for large cards the console look is the PS5 Pro one, from 12 GB on', () => {
  const large = (gpu, gb) => planConsole(pc(gpu, gb, { largeCard: true }))
  const twelve = large('NVIDIA GeForce RTX 4070', 11.99)
  assert.deepEqual([twelve.console, twelve.fps, twelve.rayReconstruction], ['series-x', '30', 'on'])
  assert.equal(large('NVIDIA GeForce RTX 3060', 12).console, 'series-s', 'a card of a lower tier keeps Series S')
  assert.deepEqual([11.99, 10.9].map(gb => consoleTooHeavy(pc('NVIDIA GeForce RTX 4070', gb, { largeCard: true }))), [false, true])
  const of = (...args) => { const s = consoleSettingsFor(...args); return [s.local_shadow_quality, s.ped_max_texture_quality, s.texture_streaming_quality, s.raw_reflections] }
  assert.deepEqual(consoleSettingsFor(false, 24, true), consoleSettings)
  assert.deepEqual(of(true, 11.99, true), ['high', 'ultra', 'medium', 'on'])
  assert.deepEqual(of(true, 15.9, false), ['high', 'ultra', 'high', undefined])
  assert.equal(of(true, 10.9, true)[3], undefined)
  // What holds the engine back in both modes: these break the picture.
  for (const key of ['vrs_enabled', 'tree_tessellation_enabled', 'volumetrics_raymarch_resolution_unclamped']) assert.equal(consoleSettingsFor(true, 24, true)[key], 'off')
})

test('leaving the console look puts back what the mode and earlier versions set too', () => {
  const values = {}
  const before = valuesBefore(key => values[key] ?? 'default')
  Object.assign(values, consoleSettingsFor(true, 24, true), { vrs_enabled: 'on', directional_screen_space_shadow_quality: '2' })
  const after = valuesAfter(before, key => values[key] ?? 'default')
  for (const key of ['raw_reflections', 'vrs_enabled', 'directional_screen_space_shadow_quality', 'texture_streaming_quality', 'ped_max_texture_quality']) assert.equal(after[key], 'default', key)
})

test('leaving the console look puts back what it replaced, and nothing the player changed since', () => {
  const values = { bvh_quality: 'low' }
  const current = key => values[key] ?? 'default'
  const before = valuesBefore(current)
  Object.assign(values, consoleSettings, { mirror_quality: 'low' })
  const after = valuesAfter(before, current)
  assert.equal(after.bvh_quality, 'low')
  assert.equal(after.water_quality, 'default')
  assert.ok(!('mirror_quality' in after))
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

// Lines as the engine writes them (host.rs `Meter::frame`, cardmem.rs `summary`).
const frames = (fps, { draws = 6000, card = 0.9, making = 0 } = {}) => [
  `INFO larp_gpu::host: times between presents over ${Math.round(fps * 5)} frames: shortest 20.1 ms, median 33.3, 95th percentile 40.0, 99th 50.0, longest 61.0; change from one to the next: median 1.0 ms, 95th percentile 5.0, largest 20.0; total interval 5000000 us`,
  `INFO larp_gpu::host: 99.0 fps, ${(1000 / fps).toFixed(1)} ms/frame (3.9 ms preparing: copies 1.0 ms 2.0 MB; ${(card * 1000 / fps).toFixed(1)} ms on the GPU; 0.1 ms copying back 0.2 MB), ${draws} draws/frame; dropped per frame: 0 without a host pipeline (${making} being made), 12 indirect executions`,
]
const memory = (over, room = 900) => `INFO larp_gpu::cardmem: card memory summary pools=a 1 b 2 ram_mb=9000 card_mb=4900 budget_mb=5226 target_mb=5066 budget_samples=900 over_target_samples=${over} at_budget_samples=0 min_headroom_mb=${room} level=0`
const play = (rates, options, lines = [memory(0)]) => {
  const session = newPlaySession()
  for (const fps of rates) for (const line of frames(fps, options)) readPlayLine(session, line)
  for (const line of lines) readPlayLine(session, line)
  return session
}
const many = (fps, n = 30) => Array(n).fill(fps)
const now = { mode: 'balanced', fps: 30, shown: 2, texture: '1 level down', draw: 80, population: 50, rays: 'light', lines: 1080 }

test('the session counts real frames of the open world and the engine still writes those lines', () => {
  const host = read('../../crates/larp-gpu/src/host.rs')
  for (const part of ['times between presents over {} frames', 'total interval {} us', '{fps:.1} fps, {ms:.1} ms/frame (', 'on the GPU;', 'draws/frame;', '({making} being made)'])
    assert.ok(host.includes(part), part)
  const card = read('../../crates/larp-gpu/src/cardmem.rs')
  for (const field of ['budget_samples =', 'over_target_samples =', 'min_headroom_mb =', '"card memory summary"']) assert.ok(card.includes(field), field)
  const session = play([24, 24])
  assert.equal(session.seconds.length, 2)
  assert.equal(session.seconds[0].fps, 24)
  assert.deepEqual([session.looks, session.overTarget, session.leastRoomMb], [900, 0, 900])
  assert.equal(play(many(60), { draws: 300 }).seconds.length, 0, 'menus')
  assert.equal(play(many(10), { making: 400 }).seconds.length, 0, 'compiling')
  readPlayLine(session, 'INFO larp_gpu::cardmem: card memory summary budget_samples=900 over_target_samples=9 min_headroom_mb=Some(-40)')
  assert.equal(session.leastRoomMb, -40)
  assert.deepEqual(measuredVram(session), { peakMb: 5266, budgetMb: 5226, over: 9 / 1800 })
  assert.equal(measuredVram(newPlaySession()), null)
  assert.equal(measuredVram(play(many(60), { draws: 300 })), null, 'the menu says nothing')
  assert.ok(card.includes('budget_mb ='))
})

test('the settings page shows measured memory, never the estimate', () => {
  const page = read('../src/pages/settings.ts')
  assert.ok(page.includes('renderMeasuredVram()') && !page.includes('renderFitBar'))
})

test('lighter settings go in by themselves, a lower cap or a heavier look is asked', () => {
  for (const [kind, alone] of [['memory', true], ['card', true], ['processor', true], ['cap', false], ['up', false]])
    assert.equal(goesInByItself({ kind }), alone, kind)
})

test('small cards get the lighter rays in the smooth look alone', () => {
  const rays = (...args) => planLooks(pc(...args)).map(look => look.rays)
  assert.deepEqual(rays('NVIDIA GeForce RTX 4050 Laptop GPU', 6), ['light', 'default', 'default'])
  assert.deepEqual(rays('NVIDIA GeForce RTX 4060', 8), ['light', 'default', 'default'])
  assert.deepEqual(rays('NVIDIA GeForce RTX 4080', 16), ['default', 'default', 'default'])
  const engine = read('../../crates/larp-game/src/settings.rs')
  assert.match(engine, /key: "ray_detail"[\s\S]{0,400}c\("light", 0\.0\), c\("full", 1\.0\)/)
})

test('one session leads to one suggestion that fits what held the game back', () => {
  const advise = (session, change) => adviseAfterPlay(session, { ...now, ...change })
  assert.equal(advise(play(many(15, ENOUGH - 1))), null)
  assert.deepEqual(advise(play(many(24))), { kind: 'cap', fps: 24, cap: 20, shown: 40, change: { fps: '20' } })
  assert.deepEqual(advise(play(many(24)), { shown: 1 }).change, { fps: '20', frameGeneration: '2x' })
  assert.deepEqual(advise(play(many(50)), { fps: 0 }).change, { fps: '40' })
  // Below 20, or just short of the cap: go lighter where it counts.
  assert.deepEqual(advise(play(many(15))), { kind: 'card', fps: 15, change: { mode: 'performance' } })
  assert.deepEqual(advise(play(many(15)), { mode: 'performance' }).change, { draw: '60%' })
  assert.deepEqual(advise(play(many(15)), { mode: 'performance', lines: 2160 }).change, { mode: 'ultra performance' })
  assert.deepEqual(advise(play(many(15), { card: 0.4 })), { kind: 'processor', fps: 15, change: { population: '25%', draw: '60%' } })
  assert.equal(advise(play(many(27.5))).kind, 'card')
  assert.equal(advise(play(many(15)), { mode: 'performance', draw: 60 }), null)
  // The rays go first, even far from the cap: nobody asked for a lower one yet.
  for (const fps of [15, 24, 27.5]) assert.deepEqual(advise(play(many(fps)), { rays: 'full' }).change, { rays: 'light' })
  assert.notDeepEqual(advise(play(many(24), { card: 0.4 }), { rays: 'full' }).change, { rays: 'light' }, 'the processor holds it back')
  assert.equal(advise(play(many(30)), { rays: 'full' }), null)
  // Video memory comes first: it is what makes textures late.
  const full = [memory(500, 20)]
  assert.deepEqual(advise(play(many(30), {}, full)), { kind: 'memory', fps: 30, change: { population: '25%' } })
  assert.deepEqual(advise(play(many(30), {}, full), { shown: 4 }).change, { frameGeneration: '2x' })
  assert.deepEqual(advise(play(many(30), {}, full), { population: 25 }).change, { mode: 'performance' })
  assert.deepEqual(advise(play(many(30), {}, full), { population: 25, mode: 'performance' }).change, { texture: '2 levels down' })
  // Steady: more only with the card and its memory clearly free.
  assert.equal(advise(play(many(30))), null)
  assert.equal(advise(play(many(30), { card: 0.5 })).kind, 'up')
  assert.equal(advise(play(many(30), { card: 0.5 }, [memory(0, 200)])), null)
  assert.equal(advise(play(many(30), { card: 0.5 }, [])), null)
})

test('no suggestion takes frame generation below 2x, and taking them all ends', () => {
  for (const fps of [8, 15, 19, 24, 29]) for (const card of [0.3, 0.95]) for (const over of [0, 900]) {
    let settings = { ...now, mode: 'quality', texture: 'full', draw: 125, population: 100 }
    let i = 0
    for (; i < 20; i++) {
      const found = adviseAfterPlay(play(many(fps), { card }, [memory(over)]), settings)
      if (!found?.change) break
      const { change } = found
      assert.ok(!change.frameGeneration || change.frameGeneration === '2x')
      settings = { ...settings, ...change, fps: Number(change.fps ?? settings.fps), draw: parseInt(change.draw ?? settings.draw), population: parseInt(change.population ?? settings.population) }
    }
    assert.ok(i < 20, `${fps} ${card} ${over}`)
  }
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

test('Play fetches missing components first and stops only without D3D12', async () => {
  const source = read('../src/shell.ts')
  const body = source.slice(source.indexOf('async function fetchMissingComponents'), source.indexOf('async function launchProcess')).replace(': Promise<boolean>', '')
  const run = async (packages, works) => {
    const asked = []
    const state = { runtimesChecked: true }
    const fetchMissing = new Function('state', 'selectedRuntimes', 'installRuntimeIds', body + 'return fetchMissingComponents')(
      state, () => ({ pending: packages.filter(pkg => pkg.status !== 'Verified') }),
      async ids => { asked.push(ids); if (works) for (const pkg of packages) pkg.status = 'Verified' })
    return [await fetchMissing(), asked]
  }
  const missing = (...ids) => ids.map(id => ({ id, status: 'Missing' }))
  assert.deepEqual(await run(missing('agility', 'dlss'), true), [true, [['agility', 'dlss']]])
  assert.deepEqual(await run(missing('agility', 'dlss'), false), [false, [['agility', 'dlss']]])
  assert.deepEqual(await run(missing('dlss'), false), [true, [['dlss']]], 'offline without DLSS still plays')
  assert.deepEqual(await run([{ id: 'dlss', status: 'Installed' }], true), [true, []], "a file of the player's own stays")
  assert.match(source, /kind === 'play' && pathsReady\(kind, state\.pathStates\) && !await fetchMissingComponents\(\)/)
})

test('Logs has no page: old links land on Play and the folder stays one click away', () => {
  const shell = read('../src/shell.ts')
  assert.doesNotMatch(shell, /page: logsPage|data-tab="Logs"/)
  assert.match(shell, /id="more-menu"[^]*data-action="open-logs"/)
})
