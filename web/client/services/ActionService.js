import { JobUtils } from '/shared/utils/JobUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'
import { TrashUtils } from '/shared/utils/TrashUtils.js'

@Service
export default class ActionService {
  static _NEW_FOLDER_NAME = 'untitled folder'
  static _CLOSED = ''
  static _FOLDER_DIALOG = 'folder'
  static _COPY = 'copy'
  static _MOVE = 'move'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {JobClient} */
  @Needs
  jobClient
  dialog = ''
  nameText = ''
  notice = ''
  /** @type {string[]} */
  clashNames = []
  canPaste = false
  /** @type {JobRow[]} */
  jobRows = []
  runningCount = 0
  showJobs = false
  dragging = false
  showTrash = false
  /** @type {TrashRow[]} */
  trashRows = []
  _drive = ''
  _folder = ''
  _renaming = ''
  /** @type {HeldItems | null} */
  _held = null
  /** @type {HeldItems | null} */
  _dragged = null
  /** @type {TransferRequest | null} */
  _waiting = null

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} folder
   */
  startNewFolder(event, drive, folder) {
    this._aim(drive, folder)
    this._openDialog(ActionService._FOLDER_DIALOG, ActionService._NEW_FOLDER_NAME)
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  startRename(event, drive, paths) {
    this._aim(drive, '')
    this._renaming = this._firstOf(paths)
    this._openDialog(this._renameDialog(), this._lastPart(this._renaming))
  }

  /** @param {Event} event */
  typeName(event) {
    this.nameText = /** @type {HTMLInputElement} */ (event.target).value
  }

  /** @param {Event | null} event */
  async confirmName(event) {
    const reply = await ReplyUtils.of(() => this._sendName())
    this._closeWhen(reply)
  }

  /** @param {Event | null} event */
  closeDialog(event) {
    this.dialog = ActionService._CLOSED
    this._waiting = null
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  async trash(event, drive, paths) {
    const reply = await ReplyUtils.of(() => this.serverClient.trash(drive, { paths }))
    this._report(reply)
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  copy(event, drive, paths) {
    this._hold({ drive, paths, action: ActionService._COPY })
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string[]} paths
   */
  cut(event, drive, paths) {
    this._hold({ drive, paths, action: ActionService._MOVE })
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   * @param {string} folder
   */
  async paste(event, drive, folder) {
    await this._transferWhen(this._held, drive, folder)
  }

  /**
   * @param {DragEvent} event
   * @param {string} drive
   * @param {string[]} selected
   * @param {string} path
   */
  dragStart(event, drive, selected, path) {
    this._dragged = { drive, paths: this._dragPaths(selected, path), action: ActionService._MOVE }
    event.dataTransfer?.setData('text/plain', path)
  }

  /**
   * @param {DragEvent} event
   * @param {string} drive
   * @param {string} folder
   */
  async drop(event, drive, folder) {
    const dragged = this._asAction(this._dragged, this._actionFor(event.altKey))
    this._dragged = null
    this.dragging = false
    await this._transferWhen(dragged, drive, folder)
  }

  /**
   * @param {Event | null} event
   * @param {'replace' | 'keep_both' | 'skip'} rule
   */
  async chooseClash(event, rule) {
    const waiting = /** @type {TransferRequest} */ (this._waiting)
    this.dialog = ActionService._CLOSED
    await this._transfer(this._drive, { ...waiting, clash: rule })
  }

  /**
   * @param {KeyboardEvent} event
   * @param {string} drive
   * @param {string} folder
   * @param {string[]} paths
   */
  async keyOn(event, drive, folder, paths) {
    const command = this._commandOf(event)
    await this._runCommand(command, drive, folder, paths)
  }

  /** @param {Event | null} event */
  allowDrop(event) {
    this.dragging = this._dragged !== null
  }

  /** @param {Event | null} event */
  toggleJobs(event) {
    this.showJobs = !this.showJobs
  }

  /**
   * @param {Event | null} event
   * @param {number} id
   */
  async cancelJob(event, id) {
    this._report(await ReplyUtils.of(() => this.serverClient.cancelJob(id)))
  }

  /** @param {Event | null} event */
  async clearJobs(event) {
    this._report(await ReplyUtils.of(() => this.serverClient.clearJobs()))
  }

  /**
   * @param {Event | null} event
   * @param {string} drive
   */
  async openTrash(event, drive) {
    this._aim(drive, '')
    this.showTrash = true
    await this._loadTrash()
  }

  /** @param {Event | null} event */
  closeTrash(event) {
    this.showTrash = false
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   */
  async restore(event, id) {
    const reply = await ReplyUtils.of(() => this.serverClient.restore(this._drive, { ids: [id] }))
    this._report(reply)
    await this._loadTrash()
  }

  /** @param {Event | null} event */
  dismissNotice(event) {
    this.notice = ''
  }

  /** @param {JobList} list */
  @OnEvent
  listed(list) {
    this.jobRows = JobUtils.rowsOf(list.jobs)
    this.runningCount = JobUtils.runningCount(this.jobRows)
  }

  /**
   * @param {string} drive
   * @param {string} folder
   */
  _aim(drive, folder) {
    this._drive = drive
    this._folder = folder
  }

  /**
   * @param {string} dialog
   * @param {string} name
   */
  _openDialog(dialog, name) {
    this.dialog = dialog
    this.nameText = name
    this.notice = ''
  }

  /** @returns {string} */
  _renameDialog() {
    return this._renaming === '' ? ActionService._CLOSED : 'rename'
  }

  /** @returns {Promise<unknown>} */
  _sendName() {
    return this.dialog === ActionService._FOLDER_DIALOG ? this._sendFolder() : this._sendRename()
  }

  /** @returns {Promise<unknown>} */
  _sendFolder() {
    return this.serverClient.newFolder(this._drive, { path: this._folder, name: this.nameText.trim() })
  }

  /** @returns {Promise<unknown>} */
  _sendRename() {
    return this.serverClient.rename(this._drive, { path: this._renaming, name: this.nameText.trim() })
  }

  /** @param {ServerReply} reply */
  _closeWhen(reply) {
    this.notice = reply.message
    if (reply.ok) this.dialog = ActionService._CLOSED
  }

  /** @param {ServerReply} reply */
  _report(reply) {
    this.notice = reply.message
  }

  /** @param {HeldItems} held */
  _hold(held) {
    this._held = held
    this.canPaste = held.paths.length > 0
  }

  /**
   * @param {string[]} selected
   * @param {string} path
   * @returns {string[]}
   */
  _dragPaths(selected, path) {
    return selected.includes(path) ? selected : [path]
  }

  /**
   * @param {boolean} copying
   * @returns {'move' | 'copy'}
   */
  _actionFor(copying) {
    return [ActionService._MOVE, ActionService._COPY][Number(copying)]
  }

  /**
   * @param {HeldItems | null} held
   * @param {'move' | 'copy'} action
   * @returns {HeldItems | null}
   */
  _asAction(held, action) {
    return held && { ...held, action }
  }

  /**
   * @param {string[]} paths
   * @returns {string}
   */
  _firstOf(paths) {
    return paths[0] ?? ''
  }

  /**
   * @param {string} path
   * @returns {string}
   */
  _lastPart(path) {
    return path.split('/').pop() ?? ''
  }

  /**
   * @param {HeldItems | null} held
   * @param {string} drive
   * @param {string} folder
   */
  async _transferWhen(held, drive, folder) {
    if (held?.drive === drive) await this._transfer(drive, this._requestOf(held, folder))
  }

  /**
   * @param {HeldItems} held
   * @param {string} folder
   * @returns {TransferRequest}
   */
  _requestOf(held, folder) {
    return { action: held.action, paths: held.paths, to: folder, clash: 'ask' }
  }

  /**
   * @param {string} drive
   * @param {TransferRequest} request
   */
  async _transfer(drive, request) {
    this._aim(drive, request.to)
    const reply = await ReplyUtils.of(() => this.serverClient.transfer(drive, request))
    this._afterTransfer(reply, request)
  }

  /**
   * @param {ServerReply} reply
   * @param {TransferRequest} request
   */
  _afterTransfer(reply, request) {
    if (reply.clashes.length > 0) return this._askClash(reply.clashes, request)
    this._report(reply)
    this.showJobs = reply.ok
  }

  /**
   * @param {string[]} names
   * @param {TransferRequest} request
   */
  _askClash(names, request) {
    this.clashNames = names
    this._waiting = request
    this.dialog = 'clash'
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {string}
   */
  _commandOf(event) {
    return [event.key, `held-${event.key.toLowerCase()}`][Number(this._isHeld(event))]
  }

  /**
   * @param {KeyboardEvent} event
   * @returns {boolean}
   */
  _isHeld(event) {
    return event.metaKey || event.ctrlKey
  }

  /**
   * @param {string} command
   * @param {string} drive
   * @param {string} folder
   * @param {string[]} paths
   */
  async _runCommand(command, drive, folder, paths) {
    const commands = {
      F2: () => this.startRename(null, drive, paths),
      Delete: () => this.trash(null, drive, paths),
      'held-backspace': () => this.trash(null, drive, paths),
      'held-c': () => this.copy(null, drive, paths),
      'held-x': () => this.cut(null, drive, paths),
      'held-v': () => this.paste(null, drive, folder),
    }
    await commands[command]?.()
  }

  async _loadTrash() {
    const records = await this.serverClient.getTrash(this._drive)
    this.trashRows = TrashUtils.rowsOf(records ?? [])
  }
}
