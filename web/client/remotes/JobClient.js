@HTTPClient
export default class JobClient {
  /** @param {JobList} list */
  @StreamRequest({"path":"/api/jobs/watch","event":"jobs"})
  listed(list) {}
}
