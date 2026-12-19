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

  shell() {
    this.documentTitle = { set: () => true }
    return this.construct(ShellService)
  }

  async testPlacesShowFirst() {
    Assert.equals(true, this.shell().showPlaces)
  }

  async testShowingAFolderHidesThePlaces() {
    const shell = this.shell()
    shell.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    Assert.equals(false, shell.showPlaces)
  }

  async testPlacesButtonBringsThePlacesBack() {
    const shell = this.shell()
    shell.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    shell.openPlaces(null)
    Assert.equals(true, shell.showPlaces)
  }
}
