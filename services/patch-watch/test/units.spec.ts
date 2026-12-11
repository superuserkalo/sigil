import { describe, expect, it } from "vitest";
import { BURST_INTERVAL, IDLE, MAX_BACKOFF, MINUTE, SECOND } from "../src/config";
import { dispatchPatchDiffs } from "../src/github";
import { request, retryAfterMs } from "../src/net";
import { backoffInterval, burstNext, freshSignal, nextPoll } from "../src/schedule";
import { FakeNet, T0 } from "./helpers";

describe("schedule", () => {
  it("uses the idle intervals and 5 s in burst for the public signals only", () => {
    expect(nextPoll("version", 0, T0, false, null)).toBe(T0 + 10 * SECOND);
    expect(nextPoll("mirror", 0, T0, false, null)).toBe(T0 + 60 * SECOND);
    expect(nextPoll("notes", 0, T0, false, null)).toBe(T0 + 60 * SECOND);
    for (const signal of ["version", "mirror", "notes"] as const) {
      expect(nextPoll(signal, 0, T0, true, null)).toBe(T0 + BURST_INTERVAL);
    }
    expect(nextPoll("site", 0, T0, true, null)).toBe(T0 + IDLE.site);
  });

  it("doubles the interval per failure and caps it at 10 minutes", () => {
    expect(backoffInterval(10 * SECOND, 1)).toBe(20 * SECOND);
    expect(backoffInterval(10 * SECOND, 3)).toBe(80 * SECOND);
    expect(backoffInterval(10 * SECOND, 10)).toBe(MAX_BACKOFF);
    expect(backoffInterval(60 * SECOND, 100)).toBe(MAX_BACKOFF);
  });

  it("honours Retry-After but never polls sooner than the interval", () => {
    expect(nextPoll("version", 1, T0, false, 5 * MINUTE)).toBe(T0 + 5 * MINUTE);
    expect(nextPoll("version", 1, T0, false, 1000)).toBe(T0 + 20 * SECOND);
    expect(nextPoll("version", 1, T0, false, 10 * 60 * MINUTE)).toBe(T0 + 60 * MINUTE);
  });

  it("pulls polls forward on burst, except while backing off", () => {
    const idle = { ...freshSignal(T0), last: T0, next: T0 + 60 * SECOND };
    expect(burstNext("mirror", idle, T0 + 2 * SECOND)).toBe(T0 + 5 * SECOND);
    expect(burstNext("mirror", { ...idle, fails: 2 }, T0 + 2 * SECOND)).toBe(T0 + 60 * SECOND);
    expect(burstNext("site", idle, T0 + 2 * SECOND)).toBe(T0 + 60 * SECOND);
  });
});

describe("net", () => {
  it("refuses hosts outside the list and non-HTTPS", async () => {
    const net = new FakeNet();
    expect(await request(net.fetch, "https://evil.example/x")).toMatchObject({ ok: false, error: "host not allowed" });
    expect(await request(net.fetch, "http://api.steampowered.com/x")).toMatchObject({ ok: false, error: "host not allowed" });
    expect(await request(net.fetch, "https://api.steampowered.com:8443/x")).toMatchObject({ ok: false });
    expect(net.calls).toHaveLength(0);
  });

  it("never follows a redirect", async () => {
    const net = new FakeNet();
    net.on(() => true, () => new Response(null, { status: 302, headers: { location: "https://evil.example/" } }));
    const got = await request(net.fetch, "https://api.steampowered.com/x");
    expect(got).toMatchObject({ ok: false, status: 302, error: "redirect not followed" });
    expect(net.calls).toHaveLength(1);
    expect(net.calls[0]?.headers["user-agent"]).toBe("patch-watch");
  });

  it("stops reading at the cap, by header and by stream", async () => {
    const net = new FakeNet();
    net.on(
      (url) => url.pathname === "/declared",
      () => new Response("x".repeat(10), { headers: { "content-length": String(300 * 1024) } }),
    );
    net.on(
      (url) => url.pathname === "/streamed",
      () =>
        new Response(
          new ReadableStream({
            pull(controller) {
              controller.enqueue(new Uint8Array(64 * 1024).fill(120));
            },
          }),
        ),
    );
    expect(await request(net.fetch, "https://api.steampowered.com/declared")).toMatchObject({ ok: false, error: "body over cap" });
    expect(await request(net.fetch, "https://api.steampowered.com/streamed")).toMatchObject({ ok: false, error: "body over cap" });
    const cut = await request(net.fetch, "https://api.steampowered.com/streamed", { allowTruncated: true });
    expect(cut.ok && cut.truncated && cut.text.length === 256 * 1024).toBe(true);
  });

  it("times out", async () => {
    const hang = (req: Request) =>
      new Promise<Response>((_resolve, reject) => req.signal.addEventListener("abort", () => reject(new DOMException("aborted", "AbortError"))));
    expect(await request(hang, "https://api.steampowered.com/x", { timeoutMs: 20 })).toMatchObject({ ok: false, error: "timeout" });
  });

  it("reads Retry-After in seconds or as a date", () => {
    expect(retryAfterMs(new Headers({ "retry-after": "30" }), T0)).toBe(30000);
    expect(retryAfterMs(new Headers({ "retry-after": new Date(T0 + 90000).toUTCString() }), T0)).toBe(90000);
    expect(retryAfterMs(new Headers({ "retry-after": "soon" }), T0)).toBeNull();
    expect(retryAfterMs(new Headers(), T0)).toBeNull();
  });
});

describe("GitHub dispatch", () => {
  it("posts ref main and the build, with the token only in the Authorization header", async () => {
    const net = new FakeNet();
    const result = await dispatchPatchDiffs(net.fetch, "secret-token-xyz", 6910, T0);
    expect(result).toMatchObject({ ok: true, status: 204 });
    const call = net.calls[0];
    expect(call?.method).toBe("POST");
    expect(call?.url).toBe("https://api.github.com/repos/superuserkalo/sigil/actions/workflows/patch-diffs.yml/dispatches");
    expect(JSON.parse(call?.body ?? "")).toEqual({ ref: "main", inputs: { wait_for_build: "6910" } });
    expect(call?.headers.authorization).toBe("Bearer secret-token-xyz");
    expect(call?.body.includes("secret-token-xyz")).toBe(false);
  });

  it("accepts 200 with run details and sends no input for an unknown build", async () => {
    const net = new FakeNet();
    net.on((url) => url.hostname === "api.github.com", () => Response.json({ workflow_run_id: 1 }, { status: 200 }));
    expect(await dispatchPatchDiffs(net.fetch, "t", null, T0)).toMatchObject({ ok: true });
    expect(JSON.parse(net.calls[0]?.body ?? "")).toEqual({ ref: "main", inputs: {} });
  });

  it("waits on rate limits and gives up on a bad token", async () => {
    const net = new FakeNet();
    net.on((url) => url.hostname === "api.github.com", () => new Response("", { status: 429, headers: { "retry-after": "120" } }));
    expect(await dispatchPatchDiffs(net.fetch, "t", 1, T0)).toEqual({ ok: false, status: 429, notBefore: T0 + 120000, permanent: false });

    net.clearOverrides();
    const reset = Math.floor((T0 + 600000) / 1000);
    net.on(
      (url) => url.hostname === "api.github.com",
      () => new Response("", { status: 403, headers: { "x-ratelimit-remaining": "0", "x-ratelimit-reset": String(reset) } }),
    );
    expect(await dispatchPatchDiffs(net.fetch, "t", 1, T0)).toMatchObject({ ok: false, notBefore: reset * 1000, permanent: false });

    net.clearOverrides();
    net.on((url) => url.hostname === "api.github.com", () => new Response("", { status: 401 }));
    expect(await dispatchPatchDiffs(net.fetch, "t", 1, T0)).toMatchObject({ ok: false, permanent: true });

    net.clearOverrides();
    net.on((url) => url.hostname === "api.github.com", () => new Response("", { status: 502 }));
    expect(await dispatchPatchDiffs(net.fetch, "t", 1, T0)).toMatchObject({ ok: false, permanent: false, notBefore: T0 + 60000 });
  });
});
