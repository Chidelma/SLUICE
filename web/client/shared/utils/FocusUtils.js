export class FocusUtils {
  /** @param {Event | null} event */
  static intoDialog(event) {
    FocusUtils.into(event, '.finder-dialog input, .finder-dialog select, .finder-dialog button')
  }

  /**
   * @param {Event | null} event
   * @param {string} place
   */
  static into(event, place) {
    FocusUtils._later(FocusUtils._pageOf(event), place, FocusUtils._focus)
  }

  /**
   * @param {Event | null} event
   * @param {string} place
   */
  static selectInto(event, place) {
    FocusUtils._later(FocusUtils._pageOf(event), place, FocusUtils._select)
  }

  /**
   * @param {Window} page
   * @param {string} place
   */
  static soon(page, place) {
    page.setTimeout(() => FocusUtils.now(page, place), 0)
  }

  /**
   * @param {Window} page
   * @param {string} place
   */
  static now(page, place) {
    FocusUtils._focus(/** @type {HTMLElement | null} */ (page.document.querySelector(place)))
  }

  /**
   * @param {Event | null} event
   * @returns {Window | null | undefined}
   */
  static _pageOf(event) {
    return /** @type {UIEvent | null} */ (event)?.view
  }

  /**
   * @param {Window | null | undefined} page
   * @param {string} place
   * @param {(element: HTMLElement | null) => void} take
   */
  static _later(page, place, take) {
    page?.setTimeout(() => take(/** @type {HTMLElement | null} */ (page.document.querySelector(place))), 0)
  }

  /** @param {HTMLElement | null} element */
  static _focus(element) {
    element?.focus()
  }

  /** @param {HTMLElement | null} element */
  static _select(element) {
    /** @type {HTMLInputElement | null} */ (element)?.select()
  }
}
