@HTTPClient
export default class ServerClient {
  /** @returns {Promise<HealthReport | void>} */
  @GetRequest("/api/health")
  async getHealth() {}

  /** @returns {Promise<DriveView[] | void>} */
  @GetRequest("/api/drives")
  async getDrives() {}

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {Promise<FolderView | void>}
   */
  @GetRequest("/api/drives/{drive}/items")
  async getItems(@PathVariable("drive") drive, @RequestParam("path") path) {}
}
