import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import test from 'node:test'
import { advancedEngineFields, graphicsTabFields, launchFields, postfxFields, upscalingTabFields, worldFields } from '../src/controls.ts'

const read = path => readFileSync(new URL(path, import.meta.url), 'utf8')

test('the 6/8 GB mode has a row, and no look sets it or is undone by it', () => {
  assert.equal(launchFields.find(f => f.key === 'smallCard')?.control, 'toggle')
  assert.ok(![...worldFields, ...graphicsTabFields, ...advancedEngineFields, ...postfxFields, ...upscalingTabFields].includes('smallCard'))
  assert.match(read('../src/pages/settings/sections.ts'), /quality: \[\.\.\.worldFields, 'smallCard', 'largeCard', 'cleanPicture', 'fastCpu'\]/)
})

test('large cards are not offered the 6/8 GB mode, but can always switch it off', () => {
  const body = /if \(key === 'smallCard'\) \{([\s\S]*?)\n  \}/.exec(read('../src/render.ts'))[1]
  const dim = (gb, on) => new Function('state', 't', body)(
    { hardware: gb && { vramBytes: gb * 2 ** 30 }, config: { launch: { smallCard: on } } }, text => text).disabled
  assert.deepEqual([dim(6, false), dim(8, false), dim(null, false), dim(12, false), dim(12, true)], [false, false, false, true, false])
})

test('every language has the words of the 6/8 GB mode', () => {
  const { label, description } = launchFields.find(f => f.key === 'smallCard')
  for (const file of readdirSync(new URL('../src/locales/', import.meta.url)).filter(name => name.endsWith('.ts'))) {
    const text = read(`../src/locales/${file}`)
    for (const words of [label, description, 'Only for graphics cards with less than 10 GB.']) assert.equal(text.split(`${JSON.stringify(words)}:`).length, 2, file)
  }
})

test('the mode for large cards has a row, is only for them, and can always be switched off', () => {
  const field = launchFields.find(f => f.key === 'largeCard')
  assert.equal(field?.control, 'toggle')
  const body = /if \(key === 'largeCard'\) \{([\s\S]*?)\n  \}/.exec(read('../src/render.ts'))[1]
  const dim = (gb, on) => new Function('state', 't', body)(
    { hardware: gb && { vramBytes: gb * 2 ** 30 }, config: { launch: { largeCard: on } } }, text => text).disabled
  assert.deepEqual([dim(6, false), dim(8, false), dim(8, true), dim(null, false), dim(12, false), dim(24, true)], [true, true, false, false, false, false])
  for (const file of readdirSync(new URL('../src/locales/', import.meta.url)).filter(name => name.endsWith('.ts'))) {
    const text = read(`../src/locales/${file}`)
    for (const words of [field.label, field.description, 'Only for graphics cards with 10 GB or more.']) assert.equal(text.split(`${JSON.stringify(words)}:`).length, 2, file)
  }
})

for (const key of ['cleanPicture', 'fastCpu']) test(`${key} has a row and its words in every language`, () => {
  const field = launchFields.find(f => f.key === key)
  assert.equal(field?.control, 'toggle')
  for (const file of readdirSync(new URL('../src/locales/', import.meta.url)).filter(name => name.endsWith('.ts'))) {
    const text = read(`../src/locales/${file}`)
    for (const words of [field.label, field.description]) assert.equal(text.split(`${JSON.stringify(words)}:`).length, 2, file)
  }
})
