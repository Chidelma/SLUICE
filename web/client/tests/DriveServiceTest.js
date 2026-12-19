@Test(DriveTestSetup, {"partition":"tests"})
export default class DriveServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {ApplicationEventPublisher} */
  @Fake
  applicationEventPublisher
  /** @type {ShareHelp[]} */
  published = []

  static PHOTOS = { id: 'a1', name: 'Photos', kind: 'external', total_bytes: 2000000000000, free_bytes: 500000000000, shared: true }
  static HAVEN = { id: 'b2', name: 'HAVEN', kind: 'network', total_bytes: null, free_bytes: null, shared: false, path: '/Volumes/HAVEN' }

  async rows() {
    this.serverClient = { getDrives: async () => [DriveServiceTest.PHOTOS, DriveServiceTest.HAVEN] }
    const drives = this.construct(DriveService)
    await drives.load()
    return drives.rows
  }

  async testListsEveryDrive() {
    Assert.equals(2, (await this.rows()).length)
  }

  async testShowsFreeSpace() {
    Assert.equals('500 GB free of 2.0 TB', (await this.rows())[0].spaceText)
  }

  async testShowsUsedBytes() {
    Assert.equals(1500000000000, (await this.rows())[0].usedBytes)
  }

  async testNamesTheKindOfASharedDrive() {
    Assert.equals('External', (await this.rows())[0].detailText)
  }

  async testSaysWhenSpaceIsUnknown() {
    Assert.equals('Space unknown', (await this.rows())[1].spaceText)
  }

  async testKeepsTheMountPath() {
    Assert.equals('/Volumes/HAVEN', (await this.rows())[1].path)
  }

  async testMarksDrivesThatAreNotShared() {
    Assert.equals('Network · Not shared', (await this.rows())[1].detailText)
  }

  async testNoAnswerMeansNoDrives() {
    this.serverClient = { getDrives: async () => undefined }
    const drives = this.construct(DriveService)
    await drives.load()
    Assert.equals(0, drives.rows.length)
  }

  explained(name, path) {
    this.published = []
    this.serverClient = { getDrives: async () => [] }
    this.applicationEventPublisher = { publishEvent: (type, help) => this.published.push(help) }
    const drives = this.construct(DriveService)
    drives.explain(null, name, path)
    return drives
  }

  async testHelpIsHiddenFirst() {
    this.serverClient = { getDrives: async () => [] }
    Assert.equals(false, this.construct(DriveService).showHelp)
  }

  async testExplainingShowsTheHelp() {
    Assert.equals(true, this.explained('HAVEN', '/Volumes/HAVEN').showHelp)
  }

  async testHelpNamesTheDrive() {
    Assert.equals('HAVEN', this.explained('HAVEN', '/Volumes/HAVEN').helpName)
  }

  async testSnippetSharesTheDriveReadOnly() {
    const expected = '{\n  "path": "/Volumes/HAVEN",\n  "bucket": "haven",\n  "access": "read-only"\n}'
    Assert.equals(expected, this.explained('HAVEN', '/Volumes/HAVEN').snippet)
  }

  async testBucketNameUsesOnlyAllowedLetters() {
    const drives = this.explained('My Photos (2)', '/Volumes/My Photos (2)')
    Assert.equals(true, drives.snippet.includes('"bucket": "my-photos-2"'))
  }

  async testShortBucketNameIsFilled() {
    Assert.equals(true, this.explained('D', '/mnt/d').snippet.includes('"bucket": "d00"'))
  }

  async testExplainingTellsTheOtherParts() {
    this.explained('HAVEN', '/Volumes/HAVEN')
    Assert.equals('/Volumes/HAVEN', this.published[0].path)
  }

  async testCloseHidesTheHelp() {
    const drives = this.explained('HAVEN', '/Volumes/HAVEN')
    drives.closeHelp(null)
    Assert.equals(false, drives.showHelp)
  }

  async testOpeningAPlaceHidesTheHelp() {
    const drives = this.explained('HAVEN', '/Volumes/HAVEN')
    drives.placeShown({ place: { drive: 'd1', driveName: 'Backup', path: '' }, back: [], forward: [] })
    Assert.equals(false, drives.showHelp)
  }
}
