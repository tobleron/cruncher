// One poll for one job (recurring `00002` / `00006`, from task `00245`).
//
// Two components started a background run and each wrote its own loop: an `setInterval` on a fixed
// beat, a status check to decide when to stop, and its own teardown. The shapes differed only in what
// they did with each answer, and the *stopping* rule — a job is `running` or it is not — was written
// out twice, which is how one of them forgets it. `lib/` is the documented home for this
// (`Agents.md` → *Functional JavaScript*: new logic goes into a `lib/` module, not a component).
//
// The job board (`components/JobsPanel.svelte`) is **not** a caller: it polls the *list* of jobs on an
// adaptive cadence and owns the whole board, which is a different loop with a different subject.

import { readJob } from './relay.js'

/** The beat both callers used, and the one this module keeps. */
export const POLL_INTERVAL_MS = 1500

/**
 * Poll one job until it leaves `running`, then stop.
 *
 * `onTick(job)` runs on every answer — a caller that merges the answer into its own state uses it.
 * `onSettled(job)` runs once, after the stop. A failed request keeps polling: the backend being
 * briefly unreachable is not the end of the run, and the caller's own error path is for the start.
 *
 * Returns `{ stop }`, so a component can drop the loop when it goes away — no poll outlives the
 * component that started it.
 */
export function watchJob(id, { interval = POLL_INTERVAL_MS, onTick, onSettled } = {}) {
  let timer = null
  const stop = () => {
    if (timer !== null) {
      clearInterval(timer)
      timer = null
    }
  }
  const tick = async () => {
    try {
      const job = await readJob(id)
      onTick?.(job)
      if (job.status !== 'running') {
        stop()
        onSettled?.(job)
      }
    } catch {
      /* the backend is unreachable — retry on the next beat */
    }
  }
  timer = setInterval(tick, interval)
  return { stop }
}