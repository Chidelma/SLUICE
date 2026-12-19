@HTTPClient
export default class ServerClient {
  /** @returns {Promise<HealthReport | void>} */
  @GetRequest("/api/health")
  async getHealth() {}

  /** @returns {Promise<DriveView[] | void>} */
  @GetRequest("/api/drives")
  async getDrives() {}
}
