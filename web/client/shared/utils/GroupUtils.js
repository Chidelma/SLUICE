export class GroupUtils {
  /**
   * @param {ItemRow[]} rows
   * @param {string} key
   * @param {number} nowSeconds
   * @returns {ItemGroup[]}
   */
  static groupsOf(rows, key, nowSeconds) {
    const titled = rows.map((row) => ({ ...GroupUtils._titleOf(row, key, nowSeconds), row }))
    const groups = [...Map.groupBy(titled, (entry) => entry.title).values()]
    return GroupUtils._ordered(groups).map((entries) => GroupUtils._groupOf(entries))
  }

  /**
   * @param {ItemRow} row
   * @param {string} key
   * @param {number} nowSeconds
   * @returns {GroupTitle}
   */
  static _titleOf(row, key, nowSeconds) {
    const titlers = {
      none: () => ({ title: '', order: '' }),
      kind: () => ({ title: row.kindText, order: row.kindText }),
      modified: () => GroupUtils._dateTitle(row, nowSeconds),
      size: () => GroupUtils._sizeTitle(row),
    }
    return titlers[key]()
  }

  /**
   * @param {ItemRow} row
   * @param {number} nowSeconds
   * @returns {GroupTitle}
   */
  static _dateTitle(row, nowSeconds) {
    return GroupUtils._stepTitle(GroupUtils._dateSteps(), GroupUtils._daysAgo(row.modifiedSeconds, nowSeconds))
  }

  /**
   * @param {ItemRow} row
   * @returns {GroupTitle}
   */
  static _sizeTitle(row) {
    const titles = [GroupUtils._stepTitle(GroupUtils._sizeSteps(), row.sizeBytes), GroupUtils._folderTitle()]
    return titles[Number(row.folder)]
  }

  /** @returns {GroupTitle} */
  static _folderTitle() {
    return { title: 'Folders', order: '-1' }
  }

  /**
   * @param {number} seconds
   * @param {number} nowSeconds
   * @returns {number}
   */
  static _daysAgo(seconds, nowSeconds) {
    const millisecondsPerSecond = 1000
    const today = new Date(nowSeconds * millisecondsPerSecond)
    today.setHours(0, 0, 0, 0)
    return Math.ceil((today.getTime() / millisecondsPerSecond - seconds) / GroupUtils._secondsPerDay())
  }

  /**
   * @param {{ title: string, limit: number }[]} steps
   * @param {number} value
   * @returns {GroupTitle}
   */
  static _stepTitle(steps, value) {
    const order = steps.findIndex((step) => value <= step.limit)
    return { title: steps[order].title, order: String(order) }
  }

  /** @returns {{ title: string, limit: number }[]} */
  static _dateSteps() {
    return [
      { title: 'Today', limit: 0 },
      { title: 'Yesterday', limit: 1 },
      { title: 'Previous 7 days', limit: 7 },
      { title: 'Previous 30 days', limit: 30 },
      { title: 'Previous 12 months', limit: 365 },
      { title: 'Older', limit: Infinity },
    ]
  }

  /** @returns {{ title: string, limit: number }[]} */
  static _sizeSteps() {
    const kilobyte = 1024
    const megabyte = kilobyte * kilobyte
    return [
      { title: 'Empty', limit: 0 },
      { title: 'Tiny (under 16 KB)', limit: 16 * kilobyte },
      { title: 'Small (under 1 MB)', limit: megabyte },
      { title: 'Medium (under 128 MB)', limit: 128 * megabyte },
      { title: 'Large (under 1 GB)', limit: kilobyte * megabyte },
      { title: 'Huge (under 4 GB)', limit: 4 * kilobyte * megabyte },
      { title: 'Gigantic (4 GB or more)', limit: Infinity },
    ]
  }

  /** @returns {number} */
  static _secondsPerDay() {
    return 86400
  }

  /**
   * @param {{ title: string, order: string, row: ItemRow }[][]} groups
   * @returns {{ title: string, order: string, row: ItemRow }[][]}
   */
  static _ordered(groups) {
    const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })
    return [...groups].sort((first, second) => collator.compare(first[0].order, second[0].order))
  }

  /**
   * @param {{ title: string, order: string, row: ItemRow }[]} entries
   * @returns {ItemGroup}
   */
  static _groupOf(entries) {
    return { title: entries[0].title, rows: entries.map((entry) => entry.row) }
  }
}
