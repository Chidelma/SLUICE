@Service
export default class ShellService {
  /** @type {DocumentTitle} */
  @Needs
  documentTitle
  showPlaces = true

  @OnStart
  initialize() {
    this.documentTitle.set("Sluice")
  }

  /** @param {PlaceShown} shown */
  @OnEvent
  placeShown(shown) {
    this.showPlaces = false
  }

  /** @param {Event | null} event */
  openPlaces(event) {
    this.showPlaces = true
  }
}
