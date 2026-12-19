@Service
export default class PreviewService {
  static _NO_ROW = null
  /** @type {TextView} */
  static _UNREADABLE = { text: 'This file could not be read.', truncated: false, size_bytes: 0 }

  /** @type {ServerClient} */
  @Needs
  serverClient
  open = false
  loading = false
  /** @type {ItemRow | null} */
  row = PreviewService._NO_ROW
  text = ''
  textNote = ''

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {ItemRow} row
   */
  async show(event, drive, row) {
    this.row = row
    this.open = true
    this.text = ''
    this.textNote = ''
    await this._loadTextWhen(row.preview === 'text', drive, row.path)
  }

  /** @param {Event | null} event */
  close(event) {
    this.open = false
    this.row = PreviewService._NO_ROW
  }

  /** @param {PreviewRequest} request */
  @OnEvent
  async previewWanted(request) {
    const skip = this._skip(request)
    this.close(null)
    await this._showUnless(skip, request)
  }

  /**
   * @param {PreviewRequest} request
   * @returns {boolean}
   */
  _skip(request) {
    return [request.row === null, request.toggle && this.open].some(Boolean)
  }

  /**
   * @param {boolean} skip
   * @param {PreviewRequest} request
   */
  async _showUnless(skip, request) {
    if (!skip) await this.show(null, request.drive, /** @type {ItemRow} */ (request.row))
  }

  /**
   * @param {boolean} wanted
   * @param {string} drive
   * @param {string} path
   */
  async _loadTextWhen(wanted, drive, path) {
    if (wanted) await this._loadText(drive, path)
  }

  /**
   * @param {string} drive
   * @param {string} path
   */
  async _loadText(drive, path) {
    this.loading = true
    const view = this._readable(await this.serverClient.getText(drive, path))
    this.text = view.text
    this.textNote = this._noteOf(view)
    this.loading = false
  }

  /**
   * @param {TextView | void} view
   * @returns {TextView}
   */
  _readable(view) {
    return view ?? PreviewService._UNREADABLE
  }

  /**
   * @param {TextView} view
   * @returns {string}
   */
  _noteOf(view) {
    return view.truncated ? 'Only the first 256 KB is shown.' : ''
  }
}
