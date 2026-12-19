import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class DriveService {
  static _KIND_NAMES = { internal: 'Internal', external: 'External', network: 'Network' }
  static _UNKNOWN_SPACE = 'Space unknown'
  static _NOT_SHARED = ' · Not shared'
  static _SHORTEST_BUCKET = 3

  /** @type {ServerClient} */
  @Needs
  serverClient
  applicationEventPublisher
  /** @type {DriveRow[]} */
  rows = []
  showHelp = false
  helpName = ''
  snippet = ''

  @OnStart
  async load() {
    const drives = await this.serverClient.getDrives()
    this.rows = this.#rowsOf(drives)
  }

  /**
   * @param {Event | null} event
   * @param {string} name
   * @param {string} path
   */
  explain(event, name, path) {
    /** @type {ShareHelp} */
    const help = { name, path }
    this.helpName = name
    this.snippet = DriveService._snippetOf(name, path)
    this.showHelp = true
    this.applicationEventPublisher.publishEvent(help, false)
  }

  /** @param {Event | null} event */
  closeHelp(event) {
    this.showHelp = false
  }

  /** @param {PlaceShown} shown */
  @OnEvent
  placeShown(shown) {
    this.showHelp = false
  }

  /**
   * @param {DriveView[] | void} drives
   * @returns {DriveRow[]}
   */
  #rowsOf(drives) {
    return drives ? drives.map((drive) => this.#rowOf(drive)) : []
  }

  /**
   * @param {DriveView} drive
   * @returns {DriveRow}
   */
  #rowOf(drive) {
    const total = this.#bytesOf(drive.total_bytes)
    return {
      id: drive.id,
      name: drive.name,
      path: drive.path,
      shared: drive.shared,
      writable: drive.writable,
      detailText: DriveService._KIND_NAMES[drive.kind] + this.#noteOf(drive.shared),
      spaceText: this.#spaceText(drive),
      usedBytes: total - this.#bytesOf(drive.free_bytes),
      totalBytes: total,
    }
  }

  /**
   * @param {number | null} bytes
   * @returns {number}
   */
  #bytesOf(bytes) {
    return bytes ?? 0
  }

  /**
   * @param {boolean} shared
   * @returns {string}
   */
  #noteOf(shared) {
    return shared ? '' : DriveService._NOT_SHARED
  }

  /**
   * @param {DriveView} drive
   * @returns {string}
   */
  #spaceText(drive) {
    return drive.total_bytes === null ? DriveService._UNKNOWN_SPACE : this.#freeText(drive)
  }

  /**
   * @param {DriveView} drive
   * @returns {string}
   */
  #freeText(drive) {
    const free = SizeUtils.of(this.#bytesOf(drive.free_bytes))
    return `${free} free of ${SizeUtils.of(this.#bytesOf(drive.total_bytes))}`
  }

  /**
   * @param {string} name
   * @param {string} path
   * @returns {string}
   */
  static _snippetOf(name, path) {
    const bucket = DriveService._wordsOf(name).padEnd(DriveService._SHORTEST_BUCKET, '0')
    return JSON.stringify({ path, bucket, access: 'read-only' }, null, 2)
  }

  /**
   * @param {string} name
   * @returns {string}
   */
  static _wordsOf(name) {
    return name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '')
  }
}
