export class FocusUtils {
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

  /** @param {HTMLElement | null} element */
  static _focus(element) {
    element?.focus()
  }
}
