@Service
export default class StatusService {
  static _OFFLINE_TEXT = 'Server not reachable'

  /** @type {ServerClient} */
  @Needs
  serverClient
  serverText = ''

  @OnStart
  async initialize() {
    const report = await this.serverClient.getHealth()
    this.serverText = this.#textOf(report)
  }

  /**
   * @param {HealthReport | void} report
   * @returns {string}
   */
  #textOf(report) {
    return report ? `Server ${report.version}` : StatusService._OFFLINE_TEXT
  }
}
