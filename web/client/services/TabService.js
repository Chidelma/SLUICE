import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { TabUtils } from '/shared/utils/TabUtils.js'

@Service
export default class TabService {
  static _FIRST_ID = 1
  static _CURRENT_TAB = '.finder-tab-open[aria-selected="true"]'
  static _START = { drive: '', driveName: 'New tab', path: '' }

  applicationEventPublisher
  /** @type {TabRow[]} */
  rows = []
  showBar = false
  /** @type {FolderTab[]} */
  _tabs = [TabUtils.created(TabService._FIRST_ID, TabService._START)]
  _currentId = TabService._FIRST_ID
  _nextId = TabService._FIRST_ID + 1

  /** @param {PlaceShown} shown */
  @OnEvent
  placeShown(shown) {
    this._tabs = TabUtils.updated(this._tabs, this._currentId, shown)
    this._refresh()
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} driveName
   * @param {string} path
   */
  openFolder(event, drive, driveName, path) {
    const tab = TabUtils.created(this._nextId, { drive, driveName, path })
    this._nextId += 1
    this._tabs = [...this._tabs, tab]
    this._open(tab)
  }

  /**
   * @param {Event | null} event
   * @param {number} id
   */
  choose(event, id) {
    this._open(TabUtils.find(this._tabs, id))
  }

  /**
   * @param {Event | null} event
   * @param {number} id
   */
  close(event, id) {
    const next = TabUtils.neighbor(this._tabs, id)
    const wasCurrent = id === this._currentId
    this._tabs = TabUtils.without(this._tabs, id)
    this._refresh()
    this._openWhen(wasCurrent, next)
  }

  /** @param {KeyboardEvent} event */
  next(event) {
    this._step(event, 1)
  }

  /** @param {KeyboardEvent} event */
  previous(event) {
    this._step(event, -1)
  }

  /**
   * @param {KeyboardEvent} event
   * @param {number} step
   */
  _step(event, step) {
    this._open(TabUtils.stepped(this._tabs, this._currentId, step))
    FocusUtils.soon(/** @type {Window} */ (event.view), TabService._CURRENT_TAB)
  }

  /**
   * @param {boolean} wanted
   * @param {FolderTab} tab
   */
  _openWhen(wanted, tab) {
    if (wanted) this._open(tab)
  }

  /** @param {FolderTab} tab */
  _open(tab) {
    this._currentId = tab.id
    this._refresh()
    /** @type {TabOpened} */
    const opened = { place: tab.place, back: [...tab.back], forward: [...tab.forward] }
    this.applicationEventPublisher.publishEvent(opened, false)
  }

  _refresh() {
    this.rows = TabUtils.rowsOf(this._tabs, this._currentId)
    this.showBar = this._tabs.length > 1
  }
}
