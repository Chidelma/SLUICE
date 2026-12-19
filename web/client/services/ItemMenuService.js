@Service
export default class ItemMenuService {
  static _CLOSED = ''
  static _ITEM = 'item'
  static _FOLDER = 'folder'
  static _MENU_WIDTH = 240
  static _MENU_HEIGHT = 320
  static _EDGE = 8
  static _MENU = '.finder-context'
  static _ITEMS = '.finder-context-item'
  static _CHOSEN = '.finder-browser [aria-selected="true"]'

  applicationEventPublisher
  kind = ''
  place = ''
  /** @type {ItemRow | null} */
  row = null
  /** @type {Window | null} */
  _page = null

  /**
   * @param {MouseEvent} event
   * @param {ItemRow} row
   */
  openOnItem(event, row) {
    this.row = row
    this._open(event, ItemMenuService._ITEM)
    /** @type {MenuTarget} */
    const target = { name: row.name }
    this.applicationEventPublisher.publishEvent(target, false)
  }

  /** @param {MouseEvent} event */
  openOnFolder(event) {
    this.row = null
    this._open(event, ItemMenuService._FOLDER)
  }

  /** @param {Event | null} event */
  close(event) {
    this.kind = ItemMenuService._CLOSED
  }

  /** @param {KeyboardEvent} event */
  dismiss(event) {
    this.close(event)
    ItemMenuService._focusChosen(/** @type {Window} */ (this._page))
  }

  /** @param {KeyboardEvent} event */
  next(event) {
    ItemMenuService._move(event, 1)
  }

  /** @param {KeyboardEvent} event */
  previous(event) {
    ItemMenuService._move(event, -1)
  }

  /**
   * @param {MouseEvent} event
   * @param {string} kind
   */
  _open(event, kind) {
    this.kind = kind
    this._page = /** @type {Window} */ (event.view)
    this.place = ItemMenuService._placeOf(ItemMenuService._pointOf(event))
    ItemMenuService._focusSoon(this._page)
  }

  /**
   * @param {MouseEvent} event
   * @returns {MenuPoint}
   */
  static _pointOf(event) {
    const view = /** @type {Window} */ (event.view)
    const size = { width: view.innerWidth, height: view.innerHeight }
    if (event.clientX + event.clientY > 0) return { x: event.clientX, y: event.clientY, ...size }
    const box = /** @type {Element} */ (event.target).getBoundingClientRect()
    return { x: box.left, y: box.bottom, ...size }
  }

  /**
   * @param {MenuPoint} point
   * @returns {string}
   */
  static _placeOf(point) {
    const left = ItemMenuService._inside(point.x, point.width - ItemMenuService._MENU_WIDTH)
    const top = ItemMenuService._inside(point.y, point.height - ItemMenuService._MENU_HEIGHT)
    return `left: ${left}px; top: ${top}px`
  }

  /**
   * @param {number} value
   * @param {number} room
   * @returns {number}
   */
  static _inside(value, room) {
    return Math.max(ItemMenuService._EDGE, Math.min(value, room - ItemMenuService._EDGE))
  }

  /** @param {Window} page */
  static _focusSoon(page) {
    page.setTimeout(() => ItemMenuService._focusFirst(page), 0)
  }

  /** @param {Window} page */
  static _focusFirst(page) {
    const first = /** @type {HTMLElement | null} */ (page.document.querySelector(ItemMenuService._ITEMS))
    first?.focus()
  }

  /** @param {Window} page */
  static _focusChosen(page) {
    const chosen = /** @type {HTMLElement | null} */ (page.document.querySelector(ItemMenuService._CHOSEN))
    chosen?.focus()
  }

  /**
   * @param {KeyboardEvent} event
   * @param {number} step
   */
  static _move(event, step) {
    const item = /** @type {HTMLElement} */ (event.target)
    const menu = /** @type {Element} */ (item.closest(ItemMenuService._MENU))
    const items = /** @type {HTMLElement[]} */ (Array.from(menu.querySelectorAll(ItemMenuService._ITEMS)))
    const index = items.indexOf(item)
    items[(index + step + items.length) % items.length].focus()
  }
}
