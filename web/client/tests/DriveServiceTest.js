@Test(DriveTestSetup, {"partition":"tests"})
export default class DriveServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient

  static PHOTOS = { id: 'a1', name: 'Photos', kind: 'external', total_bytes: 2000000000000, free_bytes: 500000000000, shared: true }
  static HAVEN = { id: 'b2', name: 'HAVEN', kind: 'network', total_bytes: null, free_bytes: null, shared: false }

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

  async testMarksDrivesThatAreNotShared() {
    Assert.equals('Network · Not shared', (await this.rows())[1].detailText)
  }

  async testNoAnswerMeansNoDrives() {
    this.serverClient = { getDrives: async () => undefined }
    const drives = this.construct(DriveService)
    await drives.load()
    Assert.equals(0, drives.rows.length)
  }
}
