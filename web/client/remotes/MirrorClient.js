@HTTPClient
export default class MirrorClient {
  /** @param {MirrorList} list */
  @StreamRequest({"path":"/api/mirrors/watch","event":"mirrors"})
  changed(list) {}
}
