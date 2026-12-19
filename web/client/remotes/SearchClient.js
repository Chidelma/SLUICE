@HTTPClient
export default class SearchClient {
  /** @param {SearchHit} hit */
  @StreamRequest({"path":"/api/drives/{drive}/search","query":"SearchRequest","event":"found"})
  found(hit) {}
}
