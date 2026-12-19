import { SizeUtils } from '/shared/utils/SizeUtils.js'

export class JobUtils {
  /**
   * @param {JobView[]} jobs
   * @returns {JobRow[]}
   */
  static rowsOf(jobs) {
    return jobs.map(JobUtils._rowOf).reverse()
  }

  /**
   * @param {JobRow[]} rows
   * @returns {number}
   */
  static runningCount(rows) {
    return rows.filter((row) => row.running).length
  }

  /**
   * @param {JobView} job
   * @returns {JobRow}
   */
  static _rowOf(job) {
    return {
      id: job.id,
      title: job.title,
      doneBytes: job.done_bytes,
      totalBytes: Math.max(job.total_bytes, 1),
      stateText: JobUtils._stateText(job),
      running: job.state === 'running',
    }
  }

  /**
   * @param {JobView} job
   * @returns {string}
   */
  static _stateText(job) {
    return {
      running: `${SizeUtils.of(job.done_bytes)} of ${SizeUtils.of(job.total_bytes)}`,
      done: 'Done',
      cancelled: 'Cancelled',
      failed: `Failed: ${job.message}`,
    }[job.state]
  }
}
