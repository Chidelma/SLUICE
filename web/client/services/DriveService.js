import { SizeUtils } from '/shared/utils/SizeUtils.js'

@Service
export default class DriveService {
  static _KINDS = ['internal', 'external', 'network']
  static _KIND_NAMES = { internal: 'Internal', external: 'External', network: 'Network' }
  static _UNKNOWN_SPACE = 'Space unknown'
  static _NOT_SHARED = 'Not shared'
  static _SHARED = ''
  static _NO_MIRROR = /** @type {MirrorRow} */ ({ id: '', title: '', driveId: '', driveName: '', bucketId: '', bucketName: '', stateText: '', detailText: '', tone: '', paused: false, canApprove: false, canConfirm: false, canRestore: false })
  static _SHORTEST_BUCKET = 3

  /** @type {ServerClient} */
  @Needs
  serverClient
  applicationEventPublisher
  /** @type {DriveRow[]} */
  rows = []
  /** @type {DriveGroup[]} */
  groups = []
  /** @type {DriveView[]} */
  _drives = []
  /** @type {MirrorRow[]} */
  _mirrors = []
  showHelp = false
  helpName = ''
  snippet = ''

  @OnStart
  async load() {
    this._drives = this.#listOf(await this.serverClient.getDrives())
    this.#build()
  }

  /** @param {MirrorMarks} marks */
  @OnEvent
  mirrorMarks(marks) {
    this._mirrors = marks.rows
    this.#build()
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

  #build() {
    this.rows = this._drives.map((drive) => this.#rowOf(drive))
    this.groups = DriveService._KINDS.map((kind) => this.#groupOf(kind)).filter(DriveService._filled)
  }

  /**
   * @param {DriveView[] | void} drives
   * @returns {DriveView[]}
   */
  #listOf(drives) {
    return drives || []
  }

  /**
   * @param {string} kind
   * @returns {DriveGroup}
   */
  #groupOf(kind) {
    return { title: DriveService._KIND_NAMES[kind], rows: this.rows.filter((row) => row.kind === kind) }
  }

  /**
   * @param {DriveGroup} group
   * @returns {boolean}
   */
  static _filled(group) {
    return group.rows.length > 0
  }

  /**
   * @param {string} driveId
   * @returns {MirrorRow}
   */
  #mirrorOf(driveId) {
    return this._mirrors.find((mirror) => mirror.driveId === driveId) ?? DriveService._NO_MIRROR
  }

  /**
   * @param {DriveView} drive
   * @param {MirrorRow} mirror
   * @returns {boolean}
   */
  static _canMirror(drive, mirror) {
    return drive.shared && mirror.id === ''
  }

  /**
   * @param {string} name
   * @param {MirrorRow} mirror
   * @returns {string}
   */
  #labelOf(name, mirror) {
    return mirror.id === '' ? name : `${name} (Mirrored - ${mirror.bucketName})`
  }

  /**
   * @param {DriveView} drive
   * @returns {DriveRow}
   */
  #rowOf(drive) {
    const total = this.#bytesOf(drive.total_bytes)
    const mirror = this.#mirrorOf(drive.id)
    return {
      id: drive.id,
      name: drive.name,
      label: this.#labelOf(drive.name, mirror),
      kind: drive.kind,
      path: drive.path,
      shared: drive.shared,
      writable: drive.writable,
      detailText: this.#noteOf(drive.shared),
      spaceText: this.#spaceText(drive),
      usedBytes: total - this.#bytesOf(drive.free_bytes),
      totalBytes: total,
      mirrored: mirror.id !== '',
      canMirror: DriveService._canMirror(drive, mirror),
      mirror,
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
    return shared ? DriveService._SHARED : DriveService._NOT_SHARED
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
