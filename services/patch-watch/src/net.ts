/**
 * The one way the watcher talks to the network: fixed hosts, HTTPS only, no redirects followed,
 * a timeout, and a byte cap on every body. Nothing fetched is ever evaluated.
 */

import { FETCH_HOSTS, FETCH_TIMEOUT, MAX_BODY, USER_AGENT } from "./config";

export type FetchFn = (request: Request) => Promise<Response>;

export type Got =
  | { readonly ok: true; readonly status: number; readonly headers: Headers; readonly text: string; readonly truncated: boolean }
  | { readonly ok: false; readonly status: number; readonly headers: Headers | null; readonly error: string };

export type GetOptions = {
  readonly method?: "GET" | "POST" | "PATCH";
  readonly headers?: Readonly<Record<string, string>>;
  readonly json?: unknown;
  readonly maxBytes?: number;
  /** Return the first `maxBytes` instead of failing when the body is longer. */
  readonly allowTruncated?: boolean;
  readonly timeoutMs?: number;
};

export function hostAllowed(url: string): boolean {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return false;
  }
  return parsed.protocol === "https:" && parsed.port === "" && FETCH_HOSTS.has(parsed.hostname);
}

export async function request(fetchFn: FetchFn, url: string, options: GetOptions = {}): Promise<Got> {
  if (!hostAllowed(url)) return { ok: false, status: 0, headers: null, error: "host not allowed" };
  const maxBytes = options.maxBytes ?? MAX_BODY;
  const headers = new Headers({ "user-agent": USER_AGENT });
  for (const [name, value] of Object.entries(options.headers ?? {})) headers.set(name, value);
  const init: RequestInit = { method: options.method ?? "GET", headers, redirect: "manual" };
  if (options.json !== undefined) {
    headers.set("content-type", "application/json");
    init.body = JSON.stringify(options.json);
  }

  // A plain timer that is cleared at the end, so nothing stays pending after the call and the
  // object can hibernate between alarms.
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), options.timeoutMs ?? FETCH_TIMEOUT);
  init.signal = controller.signal;
  try {
    const response = await fetchFn(new Request(url, init));
    if (response.status >= 300 && response.status < 400) {
      await response.body?.cancel();
      return { ok: false, status: response.status, headers: response.headers, error: "redirect not followed" };
    }
    const body = await readCapped(response, maxBytes, options.allowTruncated ?? false);
    if (body === null) {
      return { ok: false, status: response.status, headers: response.headers, error: "body over cap" };
    }
    return { ok: true, status: response.status, headers: response.headers, text: body.text, truncated: body.truncated };
  } catch (error) {
    const name = error instanceof Error ? error.name : "Error";
    return { ok: false, status: 0, headers: null, error: name === "AbortError" ? "timeout" : `network ${name}` };
  } finally {
    clearTimeout(timer);
  }
}

async function readCapped(
  response: Response,
  maxBytes: number,
  allowTruncated: boolean,
): Promise<{ text: string; truncated: boolean } | null> {
  const declared = Number(response.headers.get("content-length") ?? "");
  if (Number.isFinite(declared) && declared > maxBytes && !allowTruncated) {
    await response.body?.cancel();
    return null;
  }
  if (response.body === null) return { text: "", truncated: false };
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  let truncated = false;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (total + value.byteLength > maxBytes) {
      await reader.cancel();
      if (!allowTruncated) return null;
      chunks.push(value.subarray(0, maxBytes - total));
      total = maxBytes;
      truncated = true;
      break;
    }
    chunks.push(value);
    total += value.byteLength;
  }
  const bytes = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return { text: new TextDecoder().decode(bytes), truncated };
}

/** Seconds from `Retry-After` (seconds or an HTTP date), as milliseconds; null when absent. */
export function retryAfterMs(headers: Headers | null, now: number): number | null {
  const raw = headers?.get("retry-after")?.trim();
  if (!raw) return null;
  if (/^\d+(\.\d+)?$/.test(raw)) return Math.round(Number(raw) * 1000);
  const date = Date.parse(raw);
  if (Number.isNaN(date)) return null;
  return Math.max(0, date - now);
}
