/**
 * When each signal is polled next. Pure functions, so the rules are tested directly:
 *
 * - idle intervals from `config.IDLE`, 5 s for the public signals while in burst mode;
 * - after a failure the interval doubles per consecutive failure, capped at 10 minutes;
 * - a `Retry-After` is honoured (capped at one hour);
 * - nothing is ever polled faster than its own interval.
 */

import { BURST_INTERVAL, IDLE, MAX_BACKOFF, MAX_RETRY_AFTER, type Signal } from "./config";

export type SignalState = {
  /** Epoch ms of the next poll. */
  next: number;
  last: number | null;
  lastOk: number | null;
  status: number | null;
  error: string | null;
  /** Consecutive failures (429, 5xx, network, unreadable body). */
  fails: number;
};

export function freshSignal(now: number): SignalState {
  return { next: now, last: null, lastOk: null, status: null, error: null, fails: 0 };
}

export function baseInterval(signal: Signal, burst: boolean): number {
  return burst && signal !== "site" ? BURST_INTERVAL : IDLE[signal];
}

export function backoffInterval(base: number, fails: number): number {
  if (fails <= 0) return base;
  return Math.max(base, Math.min(base * 2 ** Math.min(fails, 30), MAX_BACKOFF));
}

export function nextPoll(signal: Signal, fails: number, now: number, burst: boolean, retryAfter: number | null): number {
  let next = now + backoffInterval(baseInterval(signal, burst), fails);
  if (retryAfter !== null && retryAfter > 0) next = Math.max(next, now + Math.min(retryAfter, MAX_RETRY_AFTER));
  return next;
}

/**
 * On entering burst mode, pull a signal's next poll forward to the burst interval after its last
 * poll, unless it is backing off.
 */
export function burstNext(signal: Signal, state: SignalState, now: number): number {
  if (signal === "site" || state.fails > 0) return state.next;
  const earliest = state.last === null ? now : state.last + BURST_INTERVAL;
  return Math.min(state.next, Math.max(now, earliest));
}
