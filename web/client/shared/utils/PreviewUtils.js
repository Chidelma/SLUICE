import { KindUtils } from '/shared/utils/KindUtils.js'

export class PreviewUtils {
  /**
   * @param {string} name
   * @param {boolean} folder
   * @returns {ItemRow['preview']}
   */
  static kindOf(name, folder) {
    const extensions = [KindUtils.extensionOf(name), PreviewUtils._folderExtension()]
    return PreviewUtils._kindOfExtension(extensions[Number(folder)])
  }

  /**
   * @param {string} preview
   * @param {number} sizeBytes
   * @returns {boolean}
   */
  static hasThumbnail(preview, sizeBytes) {
    return PreviewUtils._smallImage(preview, sizeBytes)
  }

  /**
   * @param {string} preview
   * @param {number} sizeBytes
   * @returns {boolean}
   */
  static _smallImage(preview, sizeBytes) {
    return preview === 'image' && sizeBytes <= PreviewUtils._thumbnailLimit()
  }

  /**
   * @param {string} extension
   * @returns {ItemRow['preview']}
   */
  static _kindOfExtension(extension) {
    return PreviewUtils._kinds()[extension] ?? 'none'
  }

  /** @returns {string} */
  static _folderExtension() {
    return '/'
  }

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {string}
   */
  static fileUrl(drive, path) {
    return `/api/drives/${encodeURIComponent(drive)}/file?path=${encodeURIComponent(path)}`
  }

  /**
   * @param {string} drive
   * @param {string} path
   * @param {boolean} folder
   * @returns {string}
   */
  static downloadUrl(drive, path, folder) {
    const addresses = [`${PreviewUtils.fileUrl(drive, path)}&download=true`, PreviewUtils.zipUrl(drive, path)]
    return addresses[Number(folder)]
  }

  /**
   * @param {string} drive
   * @param {string} path
   * @returns {string}
   */
  static zipUrl(drive, path) {
    return `/api/drives/${encodeURIComponent(drive)}/zip?path=${encodeURIComponent(path)}`
  }

  /** @returns {number} */
  static _thumbnailLimit() {
    const megabyte = 1048576
    return 25 * megabyte
  }

  /** @returns {Record<string, ItemRow['preview']>} */
  static _kinds() {
    const groups = {
      image: 'jpg jpeg png gif webp svg bmp avif ico',
      video: 'mp4 m4v mov webm',
      audio: 'mp3 m4a wav flac aac ogg oga opus',
      pdf: 'pdf',
      text: 'txt md log csv tsv json html htm css js mjs ts rs py sh zsh toml yaml yml xml ini conf cfg env',
    }
    return Object.fromEntries(Object.entries(groups).flatMap(([kind, extensions]) => extensions.split(' ').map((extension) => [extension, kind])))
  }
}
