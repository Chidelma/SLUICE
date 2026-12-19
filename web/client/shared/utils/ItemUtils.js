import { SizeUtils } from '/shared/utils/SizeUtils.js'

export class ItemUtils {
  /**
   * @param {ItemView[]} items
   * @returns {ItemRow[]}
   */
  static visibleRows(items) {
    return items.filter(ItemUtils._shown).map(ItemUtils._rowOf)
  }

  /**
   * @param {string} path
   * @returns {Crumb[]}
   */
  static crumbsOf(path) {
    const parts = path.split(ItemUtils._separator()).filter(Boolean)
    return parts.map((name, index) => ItemUtils._crumb(parts, name, index))
  }

  /**
   * @param {ItemRow[]} rows
   * @param {string} name
   * @returns {ItemRow | null}
   */
  static find(rows, name) {
    return ItemUtils._orNull(rows.find((row) => row.name === name))
  }

  /**
   * @param {Place | null} place
   * @param {string} name
   * @param {boolean} folder
   * @returns {Place | null}
   */
  static folderTarget(place, name, folder) {
    return ItemUtils._insideWhen(ItemUtils._opens(place, folder), place, name)
  }

  /**
   * @param {string} key
   * @param {Place | null} place
   * @param {string} name
   * @param {boolean} folder
   * @returns {Place | null}
   */
  static enterTarget(key, place, name, folder) {
    return ItemUtils._insideWhen(ItemUtils._opens(place, ItemUtils._enterOnFolder(key, folder)), place, name)
  }

  /**
   * @param {Place | null} place
   * @param {string} path
   * @returns {Place | null}
   */
  static at(place, path) {
    return ItemUtils._withPath(place, path)
  }

  /**
   * @param {Place[]} stack
   * @param {Place | null | undefined} place
   * @returns {Place[]}
   */
  static pushed(stack, place) {
    return stack.concat(ItemUtils._listOf(place))
  }

  /**
   * @param {Place | null} place
   * @param {string} path
   * @returns {boolean}
   */
  static isShowing(place, path) {
    return place?.path === path
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static countText(count) {
    return ItemUtils._countWords(count)
  }

  /** @returns {string} */
  static _separator() {
    return '/'
  }

  /**
   * @param {ItemView} item
   * @returns {ItemRow}
   */
  static _rowOf(item) {
    const folder = item.kind === 'folder'
    return {
      name: item.name,
      folder,
      kindText: ItemUtils._kindText(folder),
      sizeText: ItemUtils._sizeText(item, folder),
      modifiedText: ItemUtils._dateText(item.modified_seconds),
    }
  }

  /**
   * @param {ItemView} item
   * @returns {boolean}
   */
  static _shown(item) {
    return !item.hidden
  }

  /**
   * @param {string[]} parts
   * @param {string} name
   * @param {number} index
   * @returns {Crumb}
   */
  static _crumb(parts, name, index) {
    return { name, path: parts.slice(0, index + 1).join(ItemUtils._separator()) }
  }

  /**
   * @param {ItemRow | undefined} row
   * @returns {ItemRow | null}
   */
  static _orNull(row) {
    return row ?? null
  }

  /**
   * @param {Place | null} place
   * @param {boolean} folder
   * @returns {boolean}
   */
  static _opens(place, folder) {
    return folder && place !== null
  }

  /**
   * @param {string} key
   * @param {boolean} folder
   * @returns {boolean}
   */
  static _enterOnFolder(key, folder) {
    return folder && key === 'Enter'
  }

  /**
   * @param {boolean} opens
   * @param {Place | null} place
   * @param {string} name
   * @returns {Place | null}
   */
  static _insideWhen(opens, place, name) {
    return opens ? ItemUtils._inside(/** @type {Place} */ (place), name) : null
  }

  /**
   * @param {Place} place
   * @param {string} name
   * @returns {Place}
   */
  static _inside(place, name) {
    const parts = [place.path, name].filter(Boolean)
    return { ...place, path: parts.join(ItemUtils._separator()) }
  }

  /**
   * @param {Place | null} place
   * @param {string} path
   * @returns {Place | null}
   */
  static _withPath(place, path) {
    return place ? { ...place, path } : null
  }

  /**
   * @param {Place | null | undefined} place
   * @returns {Place[]}
   */
  static _listOf(place) {
    return place ? [place] : []
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static _countWords(count) {
    return count === 1 ? '1 item' : `${count} items`
  }

  /**
   * @param {boolean} folder
   * @returns {string}
   */
  static _kindText(folder) {
    return folder ? 'Folder' : 'File'
  }

  /**
   * @param {ItemView} item
   * @param {boolean} folder
   * @returns {string}
   */
  static _sizeText(item, folder) {
    return folder ? '' : SizeUtils.of(item.size_bytes)
  }

  /**
   * @param {number | null} seconds
   * @returns {string}
   */
  static _dateText(seconds) {
    return seconds === null ? '' : new Date(seconds * 1000).toLocaleString()
  }
}
