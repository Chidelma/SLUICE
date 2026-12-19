import { ItemUtils } from '/shared/utils/ItemUtils.js'
import { KindUtils } from '/shared/utils/KindUtils.js'

export class SearchUtils {
  /**
   * @param {string} kind
   * @param {string} date
   * @param {string} size
   * @param {number} nowSeconds
   * @returns {SearchFilters}
   */
  static filtersOf(kind, date, size, nowSeconds) {
    const sizes = SearchUtils._sizes()[size]
    return {
      kind: SearchUtils._kindParts()[kind].kind,
      extensions: KindUtils.extensionsOf(SearchUtils._kindParts()[kind].icons),
      after: SearchUtils._afterOf(SearchUtils._days()[date], nowSeconds),
      min_bytes: sizes[0],
      max_bytes: sizes[1],
    }
  }

  /**
   * @param {FolderWatch | null} place
   * @param {string} scope
   * @param {string} query
   * @param {SearchFilters} filters
   * @returns {SearchRequest}
   */
  static requestOf(place, scope, query, filters) {
    const known = SearchUtils._knownPlace(place)
    const paths = [known.path, '']
    return { drive: known.drive, path: paths[Number(scope === 'drive')], query: query.trim(), ...filters }
  }

  /**
   * @param {FolderWatch | null} place
   * @returns {string}
   */
  static driveOf(place) {
    return SearchUtils._knownPlace(place).drive
  }

  /**
   * @param {SearchHit} hit
   * @param {string} drive
   * @param {boolean} showHidden
   * @returns {SearchRow[]}
   */
  static rowsOf(hit, drive, showHidden) {
    const items = [hit.item].filter(Boolean)
    const shown = items.filter((item) => SearchUtils._visible(/** @type {ItemView} */ (item), showHidden))
    return shown.map((item) => SearchUtils._rowOf(/** @type {ItemView} */ (item), hit.folder, drive))
  }

  /**
   * @param {number} count
   * @param {SearchHit} hit
   * @returns {string}
   */
  static summaryOf(count, hit) {
    const states = [SearchUtils._searchingText(count, hit.scanned), SearchUtils._foundText(count, hit.truncated)]
    return states[Number(hit.done)]
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  static scopeText(name) {
    return [`"${name}"`, 'this drive'][Number(name === '')]
  }

  /** @returns {Record<string, { kind: string, icons: string[] }>} */
  static _kindParts() {
    const file = 'file'
    return {
      any: { kind: '', icons: [] },
      folder: { kind: 'folder', icons: [] },
      image: { kind: file, icons: ['image'] },
      video: { kind: file, icons: ['video'] },
      audio: { kind: file, icons: ['audio'] },
      document: { kind: file, icons: ['pdf', 'text'] },
      code: { kind: file, icons: ['code'] },
      archive: { kind: file, icons: ['archive'] },
    }
  }

  /** @returns {Record<string, number>} */
  static _days() {
    return { any: 0, today: 1, week: 7, month: 30, year: 365 }
  }

  /** @returns {Record<string, number[]>} */
  static _sizes() {
    const megabyte = 1048576
    const bigLine = 100 * megabyte
    return { any: [0, 0], small: [0, megabyte], medium: [megabyte, bigLine], large: [bigLine, 0] }
  }

  /**
   * @param {number} days
   * @param {number} nowSeconds
   * @returns {number}
   */
  static _afterOf(days, nowSeconds) {
    const secondsPerDay = 86400
    return [0, nowSeconds - days * secondsPerDay][Number(days > 0)]
  }

  /**
   * @param {FolderWatch | null} place
   * @returns {FolderWatch}
   */
  static _knownPlace(place) {
    return place ?? { drive: '', path: '' }
  }

  /**
   * @param {ItemView} item
   * @param {boolean} showHidden
   * @returns {boolean}
   */
  static _visible(item, showHidden) {
    return showHidden || !item.hidden
  }

  /**
   * @param {ItemView} item
   * @param {string} folder
   * @param {string} drive
   * @returns {SearchRow}
   */
  static _rowOf(item, folder, drive) {
    const places = [folder, 'Top of the drive']
    return { row: ItemUtils.rowOf(item, folder, drive), parent: folder, where: places[Number(folder === '')] }
  }

  /**
   * @param {number} count
   * @param {number} scanned
   * @returns {string}
   */
  static _searchingText(count, scanned) {
    return `Searching... ${SearchUtils._countOf(count)} found in ${scanned.toLocaleString()} items`
  }

  /**
   * @param {number} count
   * @param {boolean} truncated
   * @returns {string}
   */
  static _foundText(count, truncated) {
    const endings = ['', '. The search stopped early: add words or filters to find more.']
    return `${SearchUtils._countOf(count)} found${endings[Number(truncated)]}`
  }

  /**
   * @param {number} count
   * @returns {string}
   */
  static _countOf(count) {
    return [`${count.toLocaleString()} items`, '1 item'][Number(count === 1)]
  }
}
