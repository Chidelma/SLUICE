import { SearchUtils } from '/shared/utils/SearchUtils.js'

@Service
export default class SearchService {
  static _SECOND_MS = 1000

  /** @type {SearchClient} */
  @Needs
  searchClient
  /** @type {ApplicationEventPublisher} */
  @Needs
  applicationEventPublisher
  text = ''
  active = false
  searching = false
  scope = 'folder'
  kind = 'any'
  date = 'any'
  size = 'any'
  summary = ''
  folderText = ''
  /** @type {SearchRow[]} */
  results = []
  /** @type {FolderWatch | null} */
  _place = null
  _query = ''
  _showHidden = false

  /** @param {Event} event */
  typed(event) {
    this.text = /** @type {HTMLInputElement} */ (event.target).value
    this._start()
  }

  /** @param {Event | null} event */
  clear(event) {
    this.text = ''
    this._start()
  }

  /**
   * @param {Event | null} event
   * @param {string} scope
   */
  chooseScope(event, scope) {
    this.scope = scope
    this._start()
  }

  /** @param {Event} event */
  chooseKind(event) {
    this.kind = SearchService._choiceOf(event)
    this._start()
  }

  /** @param {Event} event */
  chooseDate(event) {
    this.date = SearchService._choiceOf(event)
    this._start()
  }

  /** @param {Event} event */
  chooseSize(event) {
    this.size = SearchService._choiceOf(event)
    this._start()
  }

  /** @param {FolderWatch} watch */
  @OnEvent
  folderWatched(watch) {
    this._place = watch
    this.folderText = SearchUtils.scopeText(watch.path.split('/').at(-1))
    this._stopWhenActive()
  }

  /** @param {ViewChoice} choice */
  @OnEvent
  viewChosen(choice) {
    this._showHidden = choice.showHidden
  }

  /** @param {SearchHit} hit */
  @OnEvent
  found(hit) {
    this._takeWhenCurrent(hit)
  }

  _start() {
    const filters = SearchUtils.filtersOf(this.kind, this.date, this.size, Math.floor(Date.now() / SearchService._SECOND_MS))
    /** @type {SearchRequest} */
    const request = SearchUtils.requestOf(this._place, this.scope, this.text, filters)
    this._query = request.query
    this.active = request.query !== ''
    this.searching = this.active
    this.results = []
    this.summary = ''
    this.applicationEventPublisher.publishEvent(request, false)
  }

  _stopWhenActive() {
    if (this.active) {
      this.clear(null)
    }
  }

  /** @param {SearchHit} hit */
  _takeWhenCurrent(hit) {
    if (hit.query === this._query) {
      this._take(hit)
    }
  }

  /** @param {SearchHit} hit */
  _take(hit) {
    const drive = SearchUtils.driveOf(this._place)
    this.results = [...this.results, ...SearchUtils.rowsOf(hit, drive, this._showHidden)]
    this.searching = !hit.done
    this.summary = SearchUtils.summaryOf(this.results.length, hit)
  }

  /**
   * @param {Event} event
   * @returns {string}
   */
  static _choiceOf(event) {
    return /** @type {HTMLSelectElement} */ (event.target).value
  }
}
