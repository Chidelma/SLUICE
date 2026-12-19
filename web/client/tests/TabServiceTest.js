@Test(TabTestSetup, {"partition":"tests"})
export default class TabServiceTest {
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {TabOpened[]} */
  opened = []
  focused = ''

  static PHOTOS = { drive: 'd1', driveName: 'Backup', path: 'Photos' }
  static TOP = { drive: 'd1', driveName: 'Backup', path: '' }
  static MUSIC = { drive: 'd2', driveName: 'Media', path: 'Music/Live' }

  tabs() {
    this.opened = []
    this.applicationEventPublisher = { publishEvent: (name, opened) => this.opened.push(opened) }
    return this.construct(TabService)
  }

  shownIn(tabs, place, back) {
    tabs.placeShown({ place, back, forward: [] })
    return tabs
  }

  twoTabs() {
    const tabs = this.shownIn(this.tabs(), TabServiceTest.TOP, [])
    tabs.openFolder(null, 'd2', 'Media', 'Music/Live')
    return tabs
  }

  arrow() {
    const page = { setTimeout: (work) => work(), document: { querySelector: (place) => ({ focus: () => (this.focused = place) }) } }
    return { view: page }
  }

  async testOneTabHidesTheBar() {
    Assert.equals(false, this.shownIn(this.tabs(), TabServiceTest.PHOTOS, []).showBar)
  }

  async testTheTabIsNamedAfterItsFolder() {
    Assert.equals('Photos', this.shownIn(this.tabs(), TabServiceTest.PHOTOS, []).rows[0].title)
  }

  async testATabAtTheTopIsNamedAfterTheDrive() {
    Assert.equals('Backup', this.shownIn(this.tabs(), TabServiceTest.TOP, []).rows[0].title)
  }

  async testANewTabShowsTheBar() {
    Assert.equals(true, this.twoTabs().showBar)
  }

  async testANewTabOpensItsFolder() {
    this.twoTabs()
    Assert.equals('Music/Live', this.opened[0].place.path)
  }

  async testTheNewTabIsCurrent() {
    const rows = this.twoTabs().rows
    Assert.equals('false true', rows.map((row) => row.current).join(' '))
  }

  async testCloseButtonsNameTheirTab() {
    Assert.equals('Close Live', this.twoTabs().rows[1].closeLabel)
  }

  async testChoosingATabBringsBackItsHistory() {
    const tabs = this.shownIn(this.tabs(), TabServiceTest.PHOTOS, [TabServiceTest.TOP])
    tabs.openFolder(null, 'd2', 'Media', 'Music/Live')
    tabs.choose(null, 1)
    Assert.equals('Photos ', `${this.opened[1].place.path} ${this.opened[1].back[0].path}`)
  }

  async testClosingTheCurrentTabOpensItsNeighbor() {
    const tabs = this.twoTabs()
    tabs.close(null, 2)
    Assert.equals('1 ', `${tabs.rows.length} ${this.opened[1].place.path}`)
  }

  async testClosingAnotherTabKeepsTheCurrentOne() {
    const tabs = this.twoTabs()
    tabs.close(null, 1)
    Assert.equals('1 1', `${tabs.rows.length} ${this.opened.length}`)
  }

  async testRightArrowGoesToTheNextTabAndWraps() {
    const tabs = this.twoTabs()
    tabs.next(this.arrow())
    Assert.equals(true, tabs.rows[0].current)
  }

  async testLeftArrowGoesToThePreviousTab() {
    const tabs = this.twoTabs()
    tabs.previous(this.arrow())
    Assert.equals(true, tabs.rows[0].current)
  }

  async testArrowsMoveTheFocusToTheTab() {
    this.twoTabs().next(this.arrow())
    Assert.equals('.finder-tab-open[aria-selected="true"]', this.focused)
  }
}
