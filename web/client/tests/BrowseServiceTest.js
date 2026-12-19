@Test(BrowseTestSetup, {"partition":"tests"})
export default class BrowseServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {FolderClient} */
  @Fake
  folderClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {string[]} */
  watches = []

  static TOP = {
    path: '',
    truncated: false,
    items: [
      { name: 'Photos', kind: 'folder', size_bytes: 0, modified_seconds: 0, hidden: false },
      { name: '.cache', kind: 'folder', size_bytes: 0, modified_seconds: 0, hidden: true },
      { name: 'notes.txt', kind: 'file', size_bytes: 1500, modified_seconds: null, hidden: false },
    ],
  }
  static PHOTOS = {
    path: 'Photos',
    truncated: false,
    items: [{ name: 'beach.jpg', kind: 'file', size_bytes: 2000000, modified_seconds: 0, hidden: false }],
  }

  async opened() {
    this.serverClient = { getItems: async (drive, path) => (path === 'Photos' ? BrowseServiceTest.PHOTOS : BrowseServiceTest.TOP) }
    this.folderClient = {}
    this.watches = []
    this.applicationEventPublisher = { publishEvent: (name, watch) => this.watches.push(`${name} ${watch.path}`) }
    const browse = this.construct(BrowseService)
    await browse.openDrive(null, 'a1', 'Photos drive')
    return browse
  }

  async inPhotos() {
    const browse = await this.opened()
    await browse.openItem(null, 'Photos', true)
    return browse
  }

  async testListsVisibleItems() {
    Assert.equals(2, (await this.opened()).rows.length)
  }

  async testHidesDotFiles() {
    Assert.equals('notes.txt', (await this.opened()).rows[1].name)
  }

  async testShowsFileSize() {
    Assert.equals('1.5 KB', (await this.opened()).rows[1].sizeText)
  }

  async testCountsItems() {
    Assert.equals('2 items', (await this.opened()).countText)
  }

  async testOpensFolder() {
    Assert.equals('beach.jpg', (await this.inPhotos()).rows[0].name)
  }

  async testShowsPathParts() {
    Assert.equals('Photos', (await this.inPhotos()).crumbs[0].path)
  }

  async testWatchesOpenFolder() {
    await this.inPhotos()
    Assert.equals('FolderWatch Photos', this.watches[1])
  }

  async testCountsOneItem() {
    Assert.equals('1 item', (await this.inPhotos()).countText)
  }

  async testFileDoesNotOpen() {
    const browse = await this.opened()
    await browse.openItem(null, 'notes.txt', false)
    Assert.equals(0, browse.crumbs.length)
  }

  async testOpenSelectsItem() {
    const browse = await this.opened()
    await browse.openItem(null, 'notes.txt', false)
    Assert.equals('File', browse.selected.kindText)
  }

  async testSelectShowsDetails() {
    const browse = await this.opened()
    browse.select(null, 'notes.txt')
    Assert.equals('1.5 KB', browse.selected.sizeText)
  }

  async testEnterOpensFolder() {
    const browse = await this.opened()
    await browse.keyOn({ key: 'Enter' }, 'Photos', true)
    Assert.equals('Photos', browse.crumbs[0].path)
  }

  async testOtherKeyDoesNothing() {
    const browse = await this.opened()
    await browse.keyOn({ key: 'a' }, 'Photos', true)
    Assert.equals(0, browse.crumbs.length)
  }

  async testBackReturns() {
    const browse = await this.inPhotos()
    await browse.back()
    Assert.equals(0, browse.crumbs.length)
  }

  async testForwardAfterBack() {
    const browse = await this.inPhotos()
    await browse.back()
    await browse.forward()
    Assert.equals('Photos', browse.crumbs[0].path)
  }

  async testBackAllowedAfterOpen() {
    Assert.equals(true, (await this.inPhotos()).canGoBack)
  }

  async testNoForwardAtStart() {
    Assert.equals(false, (await this.opened()).canGoForward)
  }

  async testPathPartOpens() {
    const browse = await this.inPhotos()
    await browse.openPath(null, '')
    Assert.equals(2, browse.rows.length)
  }

  async testIconView() {
    const browse = await this.opened()
    browse.showIcons()
    Assert.equals(false, browse.listView)
  }

  async testListViewAgain() {
    const browse = await this.opened()
    browse.showIcons()
    browse.showList()
    Assert.equals(true, browse.listView)
  }

  async testChangeReloads() {
    const browse = await this.opened()
    this.serverClient.getItems = async () => BrowseServiceTest.PHOTOS
    await browse.changed({ path: '' })
    Assert.equals(1, browse.rows.length)
  }

  async testChangeElsewhereIsIgnored() {
    const browse = await this.opened()
    this.serverClient.getItems = async () => BrowseServiceTest.PHOTOS
    await browse.changed({ path: 'Other' })
    Assert.equals(2, browse.rows.length)
  }

  async testMissingFolderShowsMessage() {
    const browse = await this.opened()
    this.serverClient.getItems = async () => undefined
    await browse.openItem(null, 'Photos', true)
    Assert.equals(true, browse.message.startsWith('This folder cannot be opened'))
  }
}
