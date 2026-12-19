@Service
export default class ViewService {
  static _CLOSED = ''
  static _ICONS = 'icons'
  static _GRID_MODES = ['icons', 'list', 'tiles', 'content']
  static _SORT_KEYS = ['name', 'modified', 'kind', 'size']

  applicationEventPublisher
  /** @type {ViewChoice['mode']} */
  mode = 'details'
  iconSize = 'medium'
  /** @type {ViewChoice['sortKey']} */
  sortKey = 'name'
  sortUp = true
  /** @type {ViewChoice['groupKey']} */
  groupKey = 'none'
  showHidden = false
  showPane = true
  isGrid = false
  menu = ''
  /** @type {Record<string, string>} */
  sortState = ViewService._statesOf('name', true)

  /**
   * @param {Event | null} event
   * @param {ViewChoice['mode']} mode
   */
  showMode(event, mode) {
    this.mode = mode
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {string} size
   */
  showIcons(event, size) {
    this.iconSize = size
    this.mode = ViewService._ICONS
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['sortKey']} key
   */
  sortBy(event, key) {
    this.sortUp = this._upAfter(key)
    this.sortKey = key
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['sortKey']} key
   */
  chooseSort(event, key) {
    this.sortKey = key
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {boolean} up
   */
  sortDirection(event, up) {
    this.sortUp = up
    this._changed()
  }

  /**
   * @param {Event | null} event
   * @param {ViewChoice['groupKey']} key
   */
  groupBy(event, key) {
    this.groupKey = key
    this._changed()
  }

  /** @param {Event | null} event */
  toggleHidden(event) {
    this.showHidden = !this.showHidden
    this._changed()
  }

  /** @param {Event | null} event */
  togglePane(event) {
    this.showPane = !this.showPane
    this.menu = ViewService._CLOSED
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  toggleMenu(event, name) {
    this.menu = this._menuAfterToggle(name)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   */
  closeMenu(event, name) {
    this.menu = this._menuAfterClose(name)
  }

  _changed() {
    this.menu = ViewService._CLOSED
    this.isGrid = ViewService._GRID_MODES.includes(this.mode)
    this.sortState = ViewService._statesOf(this.sortKey, this.sortUp)
    /** @type {ViewChoice} */
    const choice = { mode: this.mode, sortKey: this.sortKey, sortUp: this.sortUp, groupKey: this.groupKey, showHidden: this.showHidden }
    this.applicationEventPublisher.publishEvent(choice, true)
  }

  /**
   * @param {string} key
   * @returns {boolean}
   */
  _upAfter(key) {
    return key === this.sortKey ? !this.sortUp : true
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  _menuAfterToggle(name) {
    return name === this.menu ? ViewService._CLOSED : name
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  _menuAfterClose(name) {
    return name === this.menu ? ViewService._CLOSED : this.menu
  }

  /**
   * @param {string} key
   * @param {boolean} up
   * @returns {Record<string, string>}
   */
  static _statesOf(key, up) {
    const direction = ['descending', 'ascending'][Number(up)]
    const unsorted = Object.fromEntries(ViewService._SORT_KEYS.map((name) => [name, 'none']))
    return { ...unsorted, [key]: direction }
  }
}
