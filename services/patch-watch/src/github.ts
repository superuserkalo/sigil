/**
 * Starts `patch-diffs.yml` on `main` of the public Sigil repository. Needs a fine-grained token
 * limited to that repository with Actions: write; the token is only put in the Authorization
 * header and never logged.
 */

import { DISPATCH, HOUR, SECOND } from "./config";
import { request, retryAfterMs, type FetchFn } from "./net";

export type DispatchResult = {
  readonly ok: boolean;
  readonly status: number;
  readonly notBefore: number | null;
  readonly permanent: boolean;
};

export async function dispatchPatchDiffs(
  fetchFn: FetchFn,
  token: string,
  build: number | null,
  now: number,
): Promise<DispatchResult> {
  const inputs = build === null ? {} : { wait_for_build: String(build) };
  const got = await request(fetchFn, DISPATCH.url, {
    method: "POST",
    headers: {
      authorization: `Bearer ${token}`,
      accept: "application/vnd.github+json",
      "x-github-api-version": "2022-11-28",
    },
    json: { ref: DISPATCH.ref, inputs },
    maxBytes: 64 * 1024,
  });
  const status = got.status;
  if (got.ok && (status === 200 || status === 204)) return { ok: true, status, notBefore: null, permanent: false };

  const headers = got.headers;
  const retryAfter = retryAfterMs(headers, now);
  const remaining = headers?.get("x-ratelimit-remaining");
  const reset = Number(headers?.get("x-ratelimit-reset") ?? "");
  const rateLimited = status === 429 || ((status === 403 || status === 429) && (remaining === "0" || retryAfter !== null));
  if (rateLimited) {
    let wait = retryAfter ?? 60 * SECOND;
    if (remaining === "0" && Number.isFinite(reset) && reset > 0) wait = Math.max(wait, reset * 1000 - now);
    return { ok: false, status, notBefore: now + Math.min(Math.max(wait, SECOND), HOUR), permanent: false };
  }
  if (status === 0 || status >= 500 || !got.ok) {
    return { ok: false, status, notBefore: now + 60 * SECOND, permanent: false };
  }
  // 401, 403, 404, 422: the token or the workflow is wrong; retrying will not help.
  return { ok: false, status, notBefore: null, permanent: true };
}
