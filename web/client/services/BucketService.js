import { FocusUtils } from '/shared/utils/FocusUtils.js'
import { PlaceUtils } from '/shared/utils/PlaceUtils.js'
import { ReplyUtils } from '/shared/utils/ReplyUtils.js'

@Service
export default class BucketService {
  static _CHECKING = 'Checking the bucket. This can take a few seconds.'
  static _ADD_BUTTON = '.finder-add[aria-label="Connect a bucket"]'

  /** @type {ServerClient} */
  @Needs
  serverClient
  /** @type {BucketRow[]} */
  rows = []
  local = false
  adding = false
  busy = false
  notice = ''
  /** @type {BucketForm} */
  form = BucketService._emptyForm()
  removingId = ''
  removingName = ''

  @OnStart
  async load() {
    const [buckets, settings] = await Promise.all([this.serverClient.getBuckets(), this.serverClient.getBucketSettings()])
    this.rows = this._rowsOf(buckets)
    this.local = this._localOf(settings)
  }

  /** @param {Event | null} event */
  startAdd(event) {
    this._resetForm()
    this.adding = true
    FocusUtils.intoDialog(event)
  }

  /** @param {Event | null} event */
  closeAdd(event) {
    this._resetForm()
    this.adding = false
    FocusUtils.into(event, BucketService._ADD_BUTTON)
  }

  /**
   * @param {Event} event
   * @param {keyof BucketForm} field
   */
  typeField(event, field) {
    const input = /** @type {HTMLInputElement} */ (event.target)
    this.form = { ...this.form, [field]: input.value }
  }

  /** @param {Event | null} event */
  async add(event) {
    this.busy = true
    this.notice = BucketService._CHECKING
    const reply = await ReplyUtils.of(() => this.serverClient.addBucket(this.form))
    this.busy = false
    await this._afterAdd(reply, event)
  }

  /**
   * @param {Event | null} event
   * @param {string} id
   * @param {string} name
   */
  askRemove(event, id, name) {
    this.removingId = id
    this.removingName = name
    FocusUtils.intoDialog(event)
  }

  /** @param {Event | null} event */
  cancelRemove(event) {
    this.removingId = ''
    this.removingName = ''
    FocusUtils.into(event, BucketService._ADD_BUTTON)
  }

  /** @param {Event | null} event */
  async remove(event) {
    const id = this.removingId
    this.cancelRemove(event)
    await ReplyUtils.of(() => this.serverClient.removeBucket(id))
    await this.load()
  }

  /**
   * @param {ServerReply} reply
   * @param {Event | null} event
   */
  async _afterAdd(reply, event) {
    if (!reply.ok) {
      this.notice = reply.message
      return
    }
    this.closeAdd(event)
    await this.load()
  }

  _resetForm() {
    this.form = BucketService._emptyForm()
    this.notice = ''
  }

  /** @returns {BucketForm} */
  static _emptyForm() {
    return { name: '', endpoint: '', region: '', bucket: '', access_key_id: '', secret_key: '' }
  }

  /**
   * @param {BucketView[] | void} buckets
   * @returns {BucketRow[]}
   */
  _rowsOf(buckets) {
    return (buckets || []).map((bucket) => this._rowOf(bucket))
  }

  /**
   * @param {BucketView} bucket
   * @returns {BucketRow}
   */
  _rowOf(bucket) {
    return { id: bucket.id, name: bucket.name, detailText: `${bucket.bucket} · ${PlaceUtils.hostOf(bucket.endpoint)}` }
  }

  /**
   * @param {BucketSettings | void} settings
   * @returns {boolean}
   */
  _localOf(settings) {
    return settings?.local === true
  }
}
