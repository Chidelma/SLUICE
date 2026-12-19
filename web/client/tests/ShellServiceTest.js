@Test(ShellTestSetup, {"partition":"tests"})
export default class ShellServiceTest {
  /** @type {DocumentTitle} */
  @Fake
  documentTitle

  async testInitializeNamesTheDocument() {
    let title = ''
    this.documentTitle = { set: (value) => { title = value } }
    this.construct(ShellService).initialize()
    Assert.equals("Sluice", title)
  }
}
