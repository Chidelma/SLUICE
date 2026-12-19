@Test(PreviewTestSetup, {"partition":"tests"})
export default class PreviewServiceTest {
  /** @type {ServerClient} */
  @Fake
  serverClient
  /** @type {string[]} */
  reads = []

  static NOTES = { name: 'notes.txt', path: 'Docs/notes.txt', preview: 'text' }
  static PHOTO = { name: 'beach.jpg', path: 'beach.jpg', preview: 'image' }

  /** @param {TextView | void} answer */
  preview(answer) {
    this.reads = []
    this.serverClient = {
      getText: async (drive, path) => {
        this.reads.push(`${drive} ${path}`)
        return answer
      },
    }
    return this.construct(PreviewService)
  }

  async testShowOpensTheWindow() {
    const preview = this.preview(undefined)
    await preview.show(null, 'a1', PreviewServiceTest.PHOTO)
    Assert.equals(true, preview.open)
  }

  async testImageNeedsNoText() {
    const preview = this.preview(undefined)
    await preview.show(null, 'a1', PreviewServiceTest.PHOTO)
    Assert.equals(0, this.reads.length)
  }

  async testTextIsRead() {
    const preview = this.preview({ text: 'hello', truncated: false, size_bytes: 5 })
    await preview.show(null, 'a1', PreviewServiceTest.NOTES)
    Assert.equals('hello', preview.text)
  }

  async testTextComesFromTheDrive() {
    const preview = this.preview({ text: 'hello', truncated: false, size_bytes: 5 })
    await preview.show(null, 'a1', PreviewServiceTest.NOTES)
    Assert.equals('a1 Docs/notes.txt', this.reads[0])
  }

  async testCutTextSaysSo() {
    const preview = this.preview({ text: 'hello', truncated: true, size_bytes: 900000 })
    await preview.show(null, 'a1', PreviewServiceTest.NOTES)
    Assert.equals('Only the first 256 KB is shown.', preview.textNote)
  }

  async testUnreadableTextSaysSo() {
    const preview = this.preview(undefined)
    await preview.show(null, 'a1', PreviewServiceTest.NOTES)
    Assert.equals('This file could not be read.', preview.text)
  }

  async testCloseHidesTheWindow() {
    const preview = this.preview(undefined)
    await preview.show(null, 'a1', PreviewServiceTest.PHOTO)
    preview.close(null)
    Assert.equals(false, preview.open)
  }

  async testRequestShowsTheRow() {
    const preview = this.preview(undefined)
    await preview.previewWanted({ drive: 'a1', row: PreviewServiceTest.PHOTO, toggle: false })
    Assert.equals('beach.jpg', preview.row.name)
  }

  async testRequestWithoutRowDoesNothing() {
    const preview = this.preview(undefined)
    await preview.previewWanted({ drive: 'a1', row: null, toggle: true })
    Assert.equals(false, preview.open)
  }

  async testToggleClosesAnOpenWindow() {
    const preview = this.preview(undefined)
    await preview.show(null, 'a1', PreviewServiceTest.PHOTO)
    await preview.previewWanted({ drive: 'a1', row: PreviewServiceTest.PHOTO, toggle: true })
    Assert.equals(false, preview.open)
  }

  async testToggleOpensAClosedWindow() {
    const preview = this.preview(undefined)
    await preview.previewWanted({ drive: 'a1', row: PreviewServiceTest.PHOTO, toggle: true })
    Assert.equals(true, preview.open)
  }
}
