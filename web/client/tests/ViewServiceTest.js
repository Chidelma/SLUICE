@Test(ViewTestSetup, {"partition":"tests"})
export default class ViewServiceTest {
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {ViewChoice[]} */
  choices = []

  view() {
    this.choices = []
    this.applicationEventPublisher = { publishEvent: (name, choice) => this.choices.push(choice) }
    return this.construct(ViewService)
  }

  async testStartsInDetails() {
    Assert.equals('details', this.view().mode)
  }

  async testModeIsSent() {
    const view = this.view()
    view.showMode(null, 'tiles')
    Assert.equals('tiles', this.choices[0].mode)
  }

  async testTilesUseTheGrid() {
    const view = this.view()
    view.showMode(null, 'tiles')
    Assert.equals(true, view.isGrid)
  }

  async testColumnsDoNotUseTheGrid() {
    const view = this.view()
    view.showMode(null, 'columns')
    Assert.equals(false, view.isGrid)
  }

  async testIconSizeSetsIcons() {
    const view = this.view()
    view.showIcons(null, 'huge')
    Assert.equals('icons huge', `${view.mode} ${view.iconSize}`)
  }

  async testSameSortKeyFlipsDirection() {
    const view = this.view()
    view.sortBy(null, 'name')
    Assert.equals(false, view.sortUp)
  }

  async testNewSortKeyStartsUp() {
    const view = this.view()
    view.sortBy(null, 'name')
    view.sortBy(null, 'size')
    Assert.equals(true, view.sortUp)
  }

  async testSortStateMarksTheKey() {
    const view = this.view()
    view.sortBy(null, 'size')
    Assert.equals('ascending none', `${view.sortState.size} ${view.sortState.name}`)
  }

  async testMenuSortKeepsDirection() {
    const view = this.view()
    view.sortDirection(null, false)
    view.chooseSort(null, 'kind')
    Assert.equals('kind false', `${this.choices[1].sortKey} ${this.choices[1].sortUp}`)
  }

  async testGroupIsSent() {
    const view = this.view()
    view.groupBy(null, 'kind')
    Assert.equals('kind', this.choices[0].groupKey)
  }

  async testHiddenItemsToggle() {
    const view = this.view()
    view.toggleHidden(null)
    Assert.equals(true, this.choices[0].showHidden)
  }

  async testPaneToggles() {
    const view = this.view()
    view.togglePane(null)
    Assert.equals(false, view.showPane)
  }

  async testMenuOpens() {
    const view = this.view()
    view.toggleMenu(null, 'sort')
    Assert.equals('sort', view.menu)
  }

  async testMenuClosesOnSecondClick() {
    const view = this.view()
    view.toggleMenu(null, 'sort')
    view.toggleMenu(null, 'sort')
    Assert.equals('', view.menu)
  }

  async testClosingAnotherMenuKeepsThisOne() {
    const view = this.view()
    view.toggleMenu(null, 'sort')
    view.closeMenu(null, 'view')
    Assert.equals('sort', view.menu)
  }

  async testChoosingClosesTheMenu() {
    const view = this.view()
    view.toggleMenu(null, 'view')
    view.showMode(null, 'list')
    Assert.equals('', view.menu)
  }
}
