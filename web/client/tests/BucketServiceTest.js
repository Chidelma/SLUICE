@Test(BucketTestSetup, {"partition":"tests"})
export default class BucketServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {string[]} */
  calls = []

  static BACKUP = { id: 'bucket-x1', name: 'Backup', bucket: 'my-files', endpoint: 'https://s3.example.com' }
  static REFUSED = { status: 502, body: { message: 'the bucket did not answer: access denied' } }

  /** @param {boolean} local */
  async loaded(local) {
    this.calls = []
    this.serverClient = {
      getBuckets: async () => [BucketServiceTest.BACKUP],
      getBucketSettings: async () => ({ local }),
      addBucket: async (form) => { this.calls.push(`add ${JSON.stringify(form)}`) },
      removeBucket: async (id) => { this.calls.push(`remove ${id}`) },
    }
    const buckets = this.construct(BucketService)
    await buckets.load()
    return buckets
  }

  async testListsConnectedBuckets() {
    Assert.equals('Backup', (await this.loaded(true)).rows[0].name)
  }

  async testShowsTheBucketAndHost() {
    Assert.equals('my-files · s3.example.com', (await this.loaded(true)).rows[0].detailText)
  }

  async testKnowsWhenTheBrowserIsOnTheServer() {
    Assert.equals(true, (await this.loaded(true)).local)
  }

  async testKnowsWhenTheBrowserIsElsewhere() {
    Assert.equals(false, (await this.loaded(false)).local)
  }

  async testNoAnswerMeansNoBuckets() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals(0, buckets.rows.length)
  }

  async testNoAnswerMeansNotLocal() {
    this.serverClient = { getBuckets: async () => undefined, getBucketSettings: async () => undefined }
    const buckets = this.construct(BucketService)
    await buckets.load()
    Assert.equals(false, buckets.local)
  }

  /** @param {string[]} focused */
  clickIn(focused) {
    const element = (place) => ({ focus: () => focused.push(place), select: () => focused.push(`select ${place}`) })
    return { view: { setTimeout: (work) => work(), document: { querySelector: element } } }
  }

  async testStartAddFocusesTheForm() {
    const focused = []
    const buckets = await this.loaded(true)
    buckets.startAdd(this.clickIn(focused))
    Assert.equals(true, focused[0].startsWith('.finder-dialog input'))
  }

  async testClosingTheFormGivesFocusBack() {
    const focused = []
    const buckets = await this.loaded(true)
    buckets.closeAdd(this.clickIn(focused))
    Assert.equals('.finder-add[aria-label="Connect a bucket"]', focused[0])
  }

  async testStartAddOpensTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    Assert.equals(true, buckets.adding)
  }

  async testTypingFillsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'https://s3.example.com' } }, 'endpoint')
    Assert.equals('https://s3.example.com', buckets.form.endpoint)
  }

  async testAddSendsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'Backup' } }, 'name')
    await buckets.add(null)
    Assert.equals(true, this.calls[0].startsWith('add {"name":"Backup"'))
  }

  async testAddClosesTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals(false, buckets.adding)
  }

  async testAddForgetsTheSecret() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'hidden' } }, 'secret_key')
    await buckets.add(null)
    Assert.equals('', buckets.form.secret_key)
  }

  async testRefusedAddShowsTheReason() {
    const buckets = await this.loaded(true)
    buckets.serverClient.addBucket = async () => { throw BucketServiceTest.REFUSED }
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals('The bucket did not answer: access denied.', buckets.notice)
  }

  async testRefusedAddKeepsTheForm() {
    const buckets = await this.loaded(true)
    buckets.serverClient.addBucket = async () => { throw BucketServiceTest.REFUSED }
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals(true, buckets.adding)
  }

  async testAddIsNotBusyAfterwards() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    await buckets.add(null)
    Assert.equals(false, buckets.busy)
  }

  async testCloseClearsTheForm() {
    const buckets = await this.loaded(true)
    buckets.startAdd(null)
    buckets.typeField({ target: { value: 'hidden' } }, 'secret_key')
    buckets.closeAdd(null)
    Assert.equals('', buckets.form.secret_key)
  }

  async testAskRemoveNamesTheBucket() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    Assert.equals('Backup', buckets.removingName)
  }

  async testRemoveSendsTheId() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    await buckets.remove(null)
    Assert.equals('remove bucket-x1', this.calls[0])
  }

  async testRemoveClosesTheQuestion() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    await buckets.remove(null)
    Assert.equals('', buckets.removingId)
  }

  async testCancelRemoveSendsNothing() {
    const buckets = await this.loaded(true)
    buckets.askRemove(null, 'bucket-x1', 'Backup')
    buckets.cancelRemove(null)
    Assert.equals(0, this.calls.length)
  }
}
