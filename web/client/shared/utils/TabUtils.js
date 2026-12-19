export class TabUtils {
  /**
   * @param {FolderTab[]} tabs
   * @param {number} id
   * @param {PlaceShown} shown
   * @returns {FolderTab[]}
   */
  static updated(tabs, id, shown) {
    return tabs.map((tab) => TabUtils._updatedWhen(tab, id, shown))
  }

  /**
   * @param {number} id
   * @param {Place} place
   * @returns {FolderTab}
   */
  static created(id, place) {
    return { id, place, back: [], forward: [] }
  }

  /**
   * @param {FolderTab[]} tabs
   * @param {number} id
   * @returns {FolderTab}
   */
  static find(tabs, id) {
    return /** @type {FolderTab} */ (tabs.find((tab) => tab.id === id))
  }

  /**
   * @param {FolderTab[]} tabs
   * @param {number} id
   * @param {number} step
   * @returns {FolderTab}
   */
  static stepped(tabs, id, step) {
    const index = tabs.findIndex((tab) => tab.id === id)
    return tabs[(index + step + tabs.length) % tabs.length]
  }

  /**
   * @param {FolderTab[]} tabs
   * @param {number} id
   * @returns {FolderTab}
   */
  static neighbor(tabs, id) {
    const index = tabs.findIndex((tab) => tab.id === id)
    const left = TabUtils.without(tabs, id)
    return left[Math.min(index, left.length - 1)]
  }

  /**
   * @param {FolderTab[]} tabs
   * @param {number} id
   * @returns {FolderTab[]}
   */
  static without(tabs, id) {
    return tabs.filter((tab) => tab.id !== id)
  }

  /**
   * @param {FolderTab[]} tabs
   * @param {number} current
   * @returns {TabRow[]}
   */
  static rowsOf(tabs, current) {
    return tabs.map((tab) => TabUtils._rowOf(tab, current))
  }

  /**
   * @param {FolderTab} tab
   * @param {number} current
   * @returns {TabRow}
   */
  static _rowOf(tab, current) {
    const title = TabUtils._titleOf(tab.place)
    return { id: tab.id, title, closeLabel: `Close ${title}`, current: tab.id === current }
  }

  /**
   * @param {FolderTab} tab
   * @param {number} id
   * @param {PlaceShown} shown
   * @returns {FolderTab}
   */
  static _updatedWhen(tab, id, shown) {
    return tab.id === id ? { id, ...shown } : tab
  }

  /**
   * @param {Place} place
   * @returns {string}
   */
  static _titleOf(place) {
    return place.path.split('/').at(-1) || place.driveName
  }
}
