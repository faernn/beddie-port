import assert from 'node:assert/strict'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launcherScript, statements } from './launcher-source.mjs'

const names = ['invites', 'load', 'keep', 'inviteAfterPlay', 'testedHere', 'updatePortwatchInvite', 'answerPortwatchInvite']
const parts = statements.filter(node => /portwatch-invite\.ts$/.test(node.getSourceFile().fileName) &&
  ((ts.isFunctionDeclaration(node) && names.includes(node.name?.text)) || ts.isVariableStatement(node)))
const script = launcherScript(parts.map(node => node.getText().replace(/^export /, '')).join('\n'))
const MINUTE = 60_000

function fixture(actions = ['benchmark']) {
  const kept = {}
  const clock = { now: 1e12 }
  const elements = { 'portwatch-invite': { hidden: true, html: '' }, 'play-advice': { hidden: true } }
  const s = {
    kept, clock, elements, JSON, Date: { now: () => clock.now }, tx: String,
    boot: { appVersion: '2.4.2', platform: { actions } }, process: null,
    localStorage: { getItem: key => kept[key] ?? null, setItem: (key, value) => { kept[key] = value } },
    el: id => elements[id], replaceContent: (host, html) => { host.html = html },
  }
  runInNewContext(script, s)
  s.seen = () => !elements['portwatch-invite'].hidden
  return s
}

test('a longer game that ended well asks for a test, a short one does not', () => {
  const s = fixture()
  s.inviteAfterPlay(3 * MINUTE)
  assert.ok(!s.seen())
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(s.seen())
  assert.match(s.elements['portwatch-invite'].html, /Record a test/)
  const other = fixture([])
  other.inviteAfterPlay(60 * MINUTE)
  assert.ok(!other.seen())
})

test('it waits behind advice, a crash and a running game', () => {
  const s = fixture()
  s.elements['play-advice'].hidden = false
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(!s.seen())
  s.elements['play-advice'].hidden = true
  for (const process of [{ active: true }, { active: false, crash: {} }]) {
    s.process = process
    s.updatePortwatchInvite()
    assert.ok(!s.seen())
  }
  s.process = { active: false, crash: null }
  s.updatePortwatchInvite()
  assert.ok(s.seen())
})

test('each answer keeps it quiet for as long as it says', () => {
  const s = fixture()
  s.inviteAfterPlay(12 * MINUTE)
  s.answerPortwatchInvite('later')
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(!s.seen())
  s.clock.now += 8 * 24 * 60 * MINUTE
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(s.seen())
  s.answerPortwatchInvite('open')
  assert.ok(!s.seen())
  s.clock.now += 8 * 24 * 60 * MINUTE
  s.testedHere()
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(!s.seen())
  s.boot.appVersion = '2.4.3'
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(s.seen())
  s.answerPortwatchInvite('never')
  s.clock.now += 400 * 24 * 60 * MINUTE
  s.inviteAfterPlay(12 * MINUTE)
  assert.ok(!s.seen())
})
