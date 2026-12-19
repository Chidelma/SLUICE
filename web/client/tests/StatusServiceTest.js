@Test(StatusTestSetup, {"partition":"tests"})
export default class StatusServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient

  async testShowsTheServerVersion() {
    this.serverClient = { getHealth: async () => ({ status: 'ok', version: '0.1.0' }) }
    const status = this.construct(StatusService)
    await status.initialize()
    Assert.equals('Server 0.1.0', status.serverText)
  }

  async testSaysWhenTheServerIsNotReachable() {
    this.serverClient = { getHealth: async () => undefined }
    const status = this.construct(StatusService)
    await status.initialize()
    Assert.equals('Server not reachable', status.serverText)
  }
}
