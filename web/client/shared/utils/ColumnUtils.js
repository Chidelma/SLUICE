import { ItemUtils } from '/shared/utils/ItemUtils.js'
import { RowUtils } from '/shared/utils/RowUtils.js'

export class ColumnUtils {
  /**
   * @param {string} path
   * @returns {string[]}
   */
  static ancestorsOf(path) {
    const parts = ColumnUtils._partsOf(path)
    return parts.map((part, index) => parts.slice(0, index).join(ColumnUtils._separator()))
  }

  /**
   * @param {(FolderView | void)[]} folders
   * @param {string} path
   * @param {ViewChoice} choice
   * @param {string} driveName
   * @returns {FolderColumn[]}
   */
  static columnsOf(folders, path, choice, driveName) {
    const parts = ColumnUtils._partsOf(path)
    const titles = [driveName, ...parts]
    return folders.map((folder, index) => ({
      path: parts.slice(0, index).join(ColumnUtils._separator()),
      title: titles[index],
      rows: ItemUtils.marked(RowUtils.arranged(ColumnUtils._itemsOf(folder), parts.slice(0, index).join(ColumnUtils._separator()), choice), [parts[index]]),
    }))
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
