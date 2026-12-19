import { ItemUtils } from '/shared/utils/ItemUtils.js'

export class RowUtils {
  /**
   * @param {ItemView[]} items
   * @param {string} folder
   * @param {ViewChoice} choice
   * @param {string} drive
   * @returns {ItemRow[]}
   */
  static arranged(items, folder, choice, drive) {
    const shown = RowUtils._shownItems(items, choice.showHidden)
    const rows = shown.map((item) => ItemUtils.rowOf(item, folder, drive))
    return RowUtils._sorted(rows, choice.sortKey, RowUtils._directionOf(choice.sortUp))
  }

  /**
   * @param {ItemView[]} items
   * @param {boolean} showHidden
   * @returns {ItemView[]}
   */
  static _shownItems(items, showHidden) {
    return items.filter(RowUtils._keepTest(showHidden))
  }

  /**
   * @param {boolean} showHidden
   * @returns {(item: ItemView) => boolean}
   */
  static _keepTest(showHidden) {
    const tests = [(item) => !item.hidden, () => true]
    return tests[Number(showHidden)]
  }

  /**
   * @param {boolean} up
   * @returns {number}
   */
  static _directionOf(up) {
    return [-1, 1][Number(up)]
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string} key
   * @param {number} direction
   * @returns {ItemRow[]}
   */
  static _sorted(rows, key, direction) {
    return RowUtils._foldersFirst(RowUtils._byField(RowUtils._byName(rows), RowUtils._fieldOf(key), direction))
  }

  /**
   * @param {ItemRow[]} rows
   * @returns {ItemRow[]}
   */
  static _byName(rows) {
    const collator = RowUtils._collator()
    return [...rows].sort((first, second) => collator.compare(first.name, second.name))
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string} field
   * @param {number} direction
   * @returns {ItemRow[]}
   */
  static _byField(rows, field, direction) {
    const collator = RowUtils._collator()
    return [...rows].sort((first, second) => direction * collator.compare(String(first[field]), String(second[field])))
  }

  /**
   * @param {ItemRow[]} rows
   * @returns {ItemRow[]}
   */
  static _foldersFirst(rows) {
    return [...rows].sort((first, second) => Number(second.folder) - Number(first.folder))
  }

  /**
   * @param {string} key
   * @returns {string}
   */
  static _fieldOf(key) {
    return { name: 'name', modified: 'modifiedSeconds', kind: 'kindText', size: 'sizeBytes' }[key]
  }

  /** @returns {Intl.Collator} */
  static _collator() {
    return new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
  }
}
