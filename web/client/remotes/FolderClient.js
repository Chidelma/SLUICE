@HTTPClient
export default class FolderClient {
  /** @param {FolderChange} change */
  @StreamRequest({"path":"/api/drives/{drive}/watch","query":"FolderWatch","event":"changed"})
  changed(change) {}
}
