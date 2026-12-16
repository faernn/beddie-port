import { currentSaves, noSavesReason } from '../../api/saves'
import { icons } from '../../controls'
import { t } from '../../i18n'
import { tx } from '../../render'
import { state } from '../../state'
import type { SaveSource } from '../../types'
import { esc } from '../../ui'
import { views } from '../../views'

// Beddie: bringing saves over from another port, step by step.

const usualPlaces = [
  ['VODKA', '%APPDATA%\\app.skuza.vodka'],
  ['Tequila', '%APPDATA%\\app.tequila.launcher'],
  ['LarpCity', '%LOCALAPPDATA%\\larp'],
]

/** What to do next when a chosen folder or file had no saves in it. */
export async function whyNothing(dataDir: string, extra: string): Promise<string> {
  const reason = await noSavesReason(dataDir, extra).catch(() => 'none')
  return reason === 'own' ? t('These are the saves Beddie already uses.')
    : reason === 'archive' ? t('Only ZIP files open here. Extract this file first, then pick its folder.')
    : t('No saves found in there. Look for a folder named 7952987A, or folders that start with SARC.')
}

/** The Play page offers them once, as long as nothing was saved here. */
export async function offerSaves(dataDir: string, found: SaveSource[]): Promise<void> {
  const none = found.length > 0 && await currentSaves(dataDir).then(value => !value.slots, () => false)
  if (dataDir !== state.config.paths.dataDir) return
  state.saveOffer = none ? found[0] : undefined
  views.updateFactsBar()
}

/** Opens by itself only when the search found nothing to bring. */
export function renderSaveGuide(opened: boolean, disabled: string): string {
  const step = (number: number, title: string, body: string): string => `
    <li><span class="step-num" aria-hidden="true">${number}</span><div><strong>${title}</strong>${body}</div></li>`
  return `<details class="card save-guide"${opened ? ' open' : ''}>
    <summary class="card-head"><span class="card-title">${tx("Can't see your saves?")}</span></summary>
    <ol>
      ${step(1, tx('Close the game and the other launcher.'), `<p>${tx('Both must be closed so that the newest save is on disk.')}</p>`)}
      ${step(2, tx('Show Beddie where they are'), `<p>${tx('Any folder above your saves works. Beddie looks inside it. A ZIP file works too.')}</p>
        <div class="save-pick">
          <button type="button" class="btn sm primary" id="saves-browse" data-action="saves-browse"${disabled}>${icons.folder}<span>${tx('Pick folder')}</span></button>
          <button type="button" class="btn sm" id="saves-browse-zip" data-action="saves-browse-zip"${disabled}>${icons.mods}<span>${tx('Pick ZIP file')}</span></button>
        </div>
        <p>${tx('Usual places:')}</p>
        <dl>${usualPlaces.map(([name, path]) => `<dt>${name}</dt><dd><bdi dir="ltr" class="save-path">${esc(path)}</bdi></dd>`).join('')}</dl>`)}
      ${step(3, tx('Press Bring to Beddie'), `<p>${tx('Nothing is deleted. The other launcher keeps its saves and yours are backed up first.')}</p>`)}
    </ol>
  </details>`
}
