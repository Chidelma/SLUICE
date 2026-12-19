import { ItemUtils } from '/shared/utils/ItemUtils.js'
import { RowUtils } from '/shared/utils/RowUtils.js'

export class ColumnUtils {
  /**
   * @param {string} path
   * @returns {string[]}
   */
  static ancestorsOf(path) {
    const parts = ColumnUtils._partsOf(path)
    return parts.map((part, index) => ColumnUtils._joined(parts, index))
  }

  /**
   * @param {(FolderView | void)[]} folders
   * @param {Place} place
   * @param {ViewChoice} choice
   * @returns {FolderColumn[]}
   */
  static columnsOf(folders, place, choice) {
    const parts = ColumnUtils._partsOf(place.path)
    const titles = [place.driveName, ...parts]
    return folders.map((folder, index) => ({
      path: ColumnUtils._joined(parts, index),
      title: titles[index],
      rows: ItemUtils.marked(RowUtils.arranged(ColumnUtils._itemsOf(folder), ColumnUtils._joined(parts, index), choice, place.drive), [parts[index]]),
    }))
  }

  /**
   * @param {string[]} parts
   * @param {number} count
   * @returns {string}
   */
  static _joined(parts, count) {
    return parts.slice(0, count).join(ColumnUtils._separator())
  }

  /**
   * @param {FolderColumn[]} ancestors
   * @param {string} path
   * @param {string} title
   * @param {ItemRow[]} rows
   * @returns {FolderColumn[]}
   */
  static withCurrent(ancestors, path, title, rows) {
    return [...ancestors, { path, title, rows }]
  }

  /**
   * @param {string} columnPath
   * @param {string} name
   * @param {boolean} folder
   * @returns {string}
   */
  static targetOf(columnPath, name, folder) {
    return ColumnUtils._targetWhen(folder, columnPath, name)
  }

  /**
   * @param {string} name
   * @param {boolean} folder
   * @returns {string[]}
   */
  static filesOf(name, folder) {
    return ColumnUtils._filesWhen(folder, name)
  }

  /**
   * @param {boolean} folder
   * @param {string} columnPath
   * @param {string} name
   * @returns {string}
   */
  static _targetWhen(folder, columnPath, name) {
    return folder ? [columnPath, name].filter(Boolean).join(ColumnUtils._separator()) : columnPath
  }

  /**
   * @param {boolean} folder
   * @param {string} name
   * @returns {string[]}
   */
  static _filesWhen(folder, name) {
    return folder ? [] : [name]
  }

  /**
   * @param {string} path
   * @returns {string[]}
   */
  static _partsOf(path) {
    return path.split(ColumnUtils._separator()).filter(Boolean)
  }

  /**
   * @param {FolderView | void} folder
   * @returns {ItemView[]}
   */
  static _itemsOf(folder) {
    return (folder ?? { items: [] }).items
  }

  /** @returns {string} */
  static _separator() {
    return '/'
  }
}
