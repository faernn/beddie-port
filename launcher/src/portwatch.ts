// Beddie: the Portwatch button. PortWatch takes a VIrage recording, which the
// launcher makes here. Its page takes no file from outside, so the player
// chooses the ZIP there.
import { invoke } from '@tauri-apps/api/core'
import { backendText } from './backend-text'
import { t } from './i18n'
import { testedHere } from './portwatch-invite'
import { tx } from './render'
import { state } from './state'
import { esc } from './ui'

interface Status { active: boolean; stage: '' | 'download' | 'start' | 'pass1' | 'pass2'; last: boolean }
interface Recording { average: number; low: number }

const STAGES: Record<Status['stage'], string> = {
  '': 'Starting the game…',
  download: 'Downloading VIrage…',
  start: 'Starting the game…',
  pass1: 'Recording: part 1 of 2',
  pass2: 'Recording: part 2 of 2',
}

let open: HTMLDialogElement | undefined
let recording = false
let stopping = false
/** The player is asked which engine the test is of. */
let choosing = false
/** What the last recording came to, until the next one. */
let outcome: { text: string; error?: boolean } | undefined

const button = (action: string, label: string, primary = false): string =>
  `<button type="button" class="btn sm${primary ? ' primary' : ''}" data-portwatch="${action}"><span>${tx(label)}</span></button>`

export function portwatchBody(status: Status, running: boolean, ending: boolean, result?: { text: string; error?: boolean }, choice = false): string {
  if (running) {
    return `<p role="status">${tx(ending ? 'Stopping…' : STAGES[status.stage])}</p>
      <p>${tx("The first start can take longer while shaders are made. Don't use the PC during the recording. The game closes by itself.")}</p>
      <div class="version-actions">${button('close', 'Close')}${button('stop', 'Stop recording')}</div>`
  }
  if (choice) {
    return `<p><strong>${tx('Which engine should the test run on?')}</strong></p>
      <p>${tx('Native makes its files first if you have never started it. That can take long.')}</p>
      <div class="version-actions">${button('back', 'Back')}${button('native', 'Native (experimental)')}${button('classic', 'Classic')}</div>`
  }
  // An older ZIP is not offered under a recording that failed.
  const ready = status.last && !result?.error
  const said = result ? `<p role="${result.error ? 'alert' : 'status'}"><strong>${esc(result.text)}</strong></p>` : ''
  return `${said}
    <p>${tx('Beddie records about 5 minutes with the PortWatch settings: Series S at 1080p, ray tracing on, frame generation off. Your own settings, saves and mods are not touched.')}</p>
    <p>${tx('Nothing is sent by Beddie: you choose the ZIP on the page yourself. Files sent there are public.')}</p>
    <div class="version-actions">
      ${button('close', 'Close')}
      ${ready ? '' : button('page', 'Open PortWatch')}
      ${button('record', 'Record a test', !ready)}
      ${result?.error ? button('folder', 'Open the folder') : ''}
      ${ready ? button('send', 'Open the page and the ZIP', true) : ''}
    </div>
    <p class="muted">Powered by VIrage 1.1.1 · GPL-3.0-or-later</p>`
}

async function draw(): Promise<void> {
  const dialog = open
  if (!dialog) return
  const status = await invoke<Status>('portwatch_status')
  if (open !== dialog) return
  const html = portwatchBody(status, recording || status.active, stopping, outcome, choosing)
  const body = dialog.querySelector<HTMLElement>('#portwatch-body')
  // The same text again would take the focus off a button.
  if (body && dialog.dataset.drawn !== html) {
    body.innerHTML = html
    dialog.dataset.drawn = html
  }
}

async function record(native: boolean): Promise<void> {
  if (recording) return
  choosing = false
  recording = true
  stopping = false
  outcome = undefined
  const timer = window.setInterval(() => void draw().catch(() => undefined), 1500)
  void draw().catch(() => undefined)
  try {
    const made = await invoke<Recording | null>('portwatch_record', { config: state.config, native })
    if (made) testedHere(made)
    outcome = made
      ? { text: t('The recording is ready: {0} FPS on average, 1% low {1}.', made.average.toFixed(1), made.low.toFixed(1)) }
      : { text: t('Recording stopped.') }
  } catch (error) {
    outcome = { text: backendText(String(error)), error: true }
  } finally {
    window.clearInterval(timer)
    recording = false
    stopping = false
  }
  await openPortwatch()
}

async function act(name: string): Promise<void> {
  switch (name) {
    case 'close': open?.close(); break
    case 'page': await invoke('open_link', { name: 'portwatch' }); break
    case 'folder': await invoke('portwatch_open', { finished: false }); break
    case 'send':
      await invoke('portwatch_open', { finished: true })
      await invoke('open_link', { name: 'portwatch-series-s' })
      break
    case 'stop':
      stopping = true
      await invoke('portwatch_stop')
      await draw()
      break
    case 'record':
    case 'back':
      choosing = name === 'record'
      await draw()
      break
    case 'classic':
    case 'native': await record(name === 'native'); break
  }
}

export async function openPortwatch(): Promise<void> {
  // Only Windows can record: the page alone elsewhere.
  if (!state.boot.platform.actions.includes('benchmark')) {
    await invoke('open_link', { name: 'portwatch' })
    return
  }
  // A closed one hears of it a moment later: the result needs a new one.
  if (!open?.open) {
    const dialog = document.createElement('dialog')
    dialog.className = 'save-confirm'
    dialog.setAttribute('aria-labelledby', 'portwatch-heading')
    dialog.innerHTML = '<h2 id="portwatch-heading">Beddie Portwatch</h2><div id="portwatch-body"></div>'
    dialog.addEventListener('click', event => {
      const name = (event.target as HTMLElement).closest<HTMLElement>('[data-portwatch]')?.dataset.portwatch
      if (name) act(name).catch(error => {
        outcome = { text: backendText(String(error)), error: true }
        void draw()
      })
    })
    dialog.addEventListener('close', () => {
      dialog.remove()
      if (open === dialog) {
        open = undefined
        choosing = false
      }
    }, { once: true })
    open = dialog
    document.body.append(dialog)
    dialog.showModal()
  }
  await draw()
}
