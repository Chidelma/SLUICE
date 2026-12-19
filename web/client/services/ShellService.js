@Service
export default class ShellService {
  /** @type {DocumentTitle} */
  @Needs
  documentTitle

  @OnStart
  initialize() {
    this.documentTitle.set("Sluice")
  }
}
