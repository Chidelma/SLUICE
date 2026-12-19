export class PlaceUtils {
  /**
   * @param {string} place
   * @returns {boolean}
   */
  static isBucket(place) {
    return place.startsWith('bucket-')
  }

  /**
   * @param {string} from
   * @param {string} to
   * @returns {boolean}
   */
  static crosses(from, to) {
    return PlaceUtils.isBucket(from) !== PlaceUtils.isBucket(to)
  }

  /**
   * @param {string} endpoint
   * @returns {string}
   */
  static hostOf(endpoint) {
    return endpoint.replace(/^https?:\/\//, '')
  }
}
