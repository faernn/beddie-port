import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { planEngine } from '../src/pc-engine.ts'
import { recommendedLook } from '../src/pc-looks.ts'

const engine = (...args) => Object.values(planEngine(...args))

test('the engine part follows the memory of the card and of the PC', () => {
  assert.deepEqual(engine(5.78, 15.7), [true, 2600, 192, 1024])
  assert.deepEqual(engine(7.8, 31.7), [true, null, 256, 1024])
  assert.deepEqual(engine(12, 15.7), [false, null, 192, 0])
  assert.deepEqual(engine(15.6, 31.7), [false, 8192, 256, 0])
  assert.deepEqual(engine(24, 63.7), [false, 12288, 768, 0])
  assert.deepEqual(engine(null, null), [false, null, 0, 0])
  // With the mode for large cards, which changes nothing on a small one.
  assert.deepEqual(engine(5.78, 15.7, true), engine(5.78, 15.7))
  assert.deepEqual(engine(12, 15.7, true), [false, null, 192, 1024])
  assert.deepEqual(engine(15.67, 31.7, true), [false, 9216, 256, 2048])
  assert.deepEqual(engine(24, 63.7, true), [false, 14336, 768, 2048])
})

test('the numbers shown are those of the native engine', () => {
  const read = file => readFileSync(new URL('../../native/crates/tequila-pc/src/' + file, import.meta.url), 'utf8')
  assert.match(read('render/small_card.rs'), /Some\(Class::Six\) && given >= 4608 \* MIB\)\.then_some\(2600 \* MIB\)/)
  assert.match(read('system/warm.rs'), /48\.\.\) => 768,\s+Some\(24\.\.\) => 256,\s+Some\(15\.\.\) => 192/)
  assert.match(read('system/warm.rs'), /const MORE: u64 = 1 << 30;/)
  assert.match(read('system/pool_size.rs'), /LEAST_CARD: u64 = 14 \* GIB;[\s\S]*LARGE_CARD: u64 = 19_968 << 20;\s+const USUAL: u64 = 12 \* GIB;\s+const USUAL_MIDDLE: u64 = 8 \* GIB;/)
  assert.match(read('system/pool_size.rs'), /LARGE_MODE: \[u64; 2\] = \[14 \* GIB, 9 \* GIB\];/)
  assert.match(read('system/warm.rs'), /MORE_BESIDE_A_LARGE_CARD: u64 = 2 << 30;[\s\S]*const MUCH: u64 = 28;/)
})

test('the console look is not advised to a PC with 16 GB of memory', () => {
  const pc = ramGb => ({ gpu: 'NVIDIA GeForce RTX 5080', nvidia: true, vramGb: 15.9, ramGb, cores: 16, lines: 1440 })
  assert.deepEqual([15.7, 31.7, null].map(gb => recommendedLook(pc(gb))), ['balanced', 'console', 'console'])
})
