import { ItemUtils } from '/shared/utils/ItemUtils.js'

@Service
export default class BrowseService {
  static _CANNOT_OPEN = 'This folder cannot be opened. It may have been moved or deleted.'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {FolderClient} */
  @Needs
  folderClient
  applicationEventPublisher
  /** @type {Place | null} */
  _place = null
  driveId = ''
  driveName = ''
  /** @type {ItemRow[]} */
  rows = []
  /** @type {Crumb[]} */
  crumbs = []
  /** @type {ItemRow | null} */
  selected = null
  _selectedName = ''
  /** @type {string[]} */
  selectedPaths = []
  hasSelection = false
  writable = false
  path = ''
  /** @type {string[]} */
  _selectedNames = []
  message = ''
  countText = ''
  listView = true
  iconView = false
  canGoBack = false
  canGoForward = false
  /** @type {Place[]} */
  _backStack = []
  /** @type {Place[]} */
  _forwardStack = []

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} driveName
   * @param {boolean} writable
   */
  async openDrive(event, drive, driveName, writable) {
    this.writable = writable
    await this._go({ drive, driveName, path: '' })
  }

  /**
   * @param {Event | null} event
   * @param {string} path
   */
  async openPath(event, path) {
    await this._goWhenAny(ItemUtils.at(this._place, path))
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   * @param {boolean} folder
   */
  async openItem(event, name, folder) {
    this._choose([name])
    await this._goWhenAny(ItemUtils.folderTarget(this._place, name, folder))
  }

  /**
   * @param {KeyboardEvent} event
   * @param {string} name
   * @param {boolean} folder
   */
  async keyOn(event, name, folder) {
    await this._goWhenAny(ItemUtils.enterTarget(event.key, this._place, name, folder))
  }

  async back() {
    const target = this._backStack.pop()
    this._forwardStack = ItemUtils.pushed(this._forwardStack, this._placeWhen(target))
    await this._showWhenAny(target)
  }

  async forward() {
    const target = this._forwardStack.pop()
    this._backStack = ItemUtils.pushed(this._backStack, this._placeWhen(target))
    await this._showWhenAny(target)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  select(event, name) {
    this._choose(ItemUtils.chosenNames(this._selectedNames, name, event))
  }

  /** @param {string[]} names */
  _choose(names) {
    this._selectedNames = names
    this._selectedName = names.at(-1) ?? ''
    this.selected = ItemUtils.find(this.rows, this._selectedName)
    this.selectedPaths = ItemUtils.pathsOf(this.path, names)
    this.hasSelection = names.length > 0
    this.rows = ItemUtils.marked(this.rows, names)
  }

  showList() {
    this.listView = true
    this.iconView = false
  }

  showIcons() {
    this.listView = false
    this.iconView = true
  }

  /** @param {FolderChange} change */
  @OnEvent
  async changed(change) {
    await this._reloadWhen(ItemUtils.isShowing(this._place, change.path))
  }

  /**
   * @param {Place | undefined} target
   * @returns {Place | null}
   */
  _placeWhen(target) {
    return target ? this._place : null
  }

  /** @param {Place | null} target */
  async _goWhenAny(target) {
    if (target) await this._go(target)
  }

  /** @param {Place | undefined} target */
  async _showWhenAny(target) {
    if (target) await this._show(target)
  }

  /** @param {boolean} showing */
  async _reloadWhen(showing) {
    if (showing) await this._load()
  }

  /** @param {Place} target */
  async _go(target) {
    this._backStack = ItemUtils.pushed(this._backStack, this._place)
    this._forwardStack = []
    await this._show(target)
  }

  /** @param {Place} target */
  async _show(target) {
    this._place = target
    this.driveId = target.drive
    this.driveName = target.driveName
    this.crumbs = ItemUtils.crumbsOf(target.path)
    this.canGoBack = this._backStack.length > 0
    this.canGoForward = this._forwardStack.length > 0
    this.path = target.path
    this._choose([])
    await this._load()
    /** @type {FolderWatch} */
    const watch = { drive: target.drive, path: target.path }
    this.applicationEventPublisher.publishEvent(watch, true)
  }

  async _load() {
    const place = /** @type {Place} */ (this._place)
    const folder = await this.serverClient.getItems(place.drive, place.path)
    this.rows = ItemUtils.marked(this._rowsOf(folder), this._selectedNames)
    this.message = this._messageOf(folder)
    this.countText = ItemUtils.countText(this.rows.length)
    this._choose(ItemUtils.present(this._selectedNames, this.rows))
  }

  /**
   * @param {FolderView | void} folder
   * @returns {ItemRow[]}
   */
  _rowsOf(folder) {
    return folder ? ItemUtils.visibleRows(folder.items, folder.path) : []
  }

  /**
   * @param {FolderView | void} folder
   * @returns {string}
   */
  _messageOf(folder) {
    return folder ? '' : BrowseService._CANNOT_OPEN
  }
}
