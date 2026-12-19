@HTTPClient
export default class ServerClient {
  /** @returns {Promise<HealthReport | void>} */
  @GetRequest("/api/health")
  async getHealth() {}
}
