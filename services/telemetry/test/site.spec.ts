import { env } from "cloudflare:workers";
import { describe, expect, it } from "vitest";
import { parseClick } from "../src/site";
import { call } from "./helpers";

const ORIGIN = "https://sigilmods.app";
const click = { os: "windows", position: "hero", page: "/" };

/** A browser's request: an Origin, a text/plain body, and none of the app's headers. */
function post(body: unknown, origin: string | null = ORIGIN): Promise<Response> {
  return call("/v1/site/download", {
    rawBody: JSON.stringify(body),
    headers: { origin, "content-type": "text/plain", "x-sigil-client": null, "x-sigil-version": null },
  });
}

async function rows(): Promise<Array<Record<string, unknown>>> {
  const result = await env.DB.prepare("SELECT * FROM site_downloads ORDER BY os, position, page").all();
  return result.results as Array<Record<string, unknown>>;
}

describe("site download counter", () => {
  it("counts a click per day, system, position and page, and stores nothing else", async () => {
    await env.DB.exec("DELETE FROM site_downloads");
    expect((await post(click)).status).toBe(204);
    expect((await post(click)).status).toBe(204);
    expect((await post({ os: "linux", position: "nav", page: "/faq" })).status).toBe(204);

    const stored = await rows();
    expect(stored).toHaveLength(2);
    expect(stored[1]).toMatchObject({ os: "windows", position: "hero", page: "/", count: 2 });
    expect(stored[0]).toMatchObject({ os: "linux", position: "nav", page: "/faq", count: 1 });
    expect(Object.keys(stored[0] ?? {}).sort()).toEqual(["count", "country", "day", "os", "page", "position"]);
    expect(String(stored[0]?.day)).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  });

  it("answers the site's origin and no other", async () => {
    const ok = await post(click);
    expect(ok.headers.get("access-control-allow-origin")).toBe(ORIGIN);
    await env.DB.exec("DELETE FROM site_downloads");
    expect((await post(click, "https://evil.example")).status).toBe(403);
    expect((await post(click, null)).status).toBe(403);
    expect(await rows()).toHaveLength(0);
  });

  it("refuses anything the site does not send", async () => {
    await env.DB.exec("DELETE FROM site_downloads");
    for (const bad of [
      { ...click, os: "macos" },
      { ...click, position: "Hero!" },
      { ...click, position: "made-up" },
      { ...click, page: "/made-up" },
      { ...click, page: "https://evil.example/" },
      { ...click, page: "/a/b" },
      { os: "windows" },
      "windows",
    ]) {
      expect((await post(bad)).status).toBe(400);
    }
    expect((await post({ ...click, position: "x".repeat(400) })).status).toBe(400);
    expect(await rows()).toHaveLength(0);
    expect(parseClick(click)).toEqual(click);
    expect(parseClick({ os: "windows", position: "config-handoff", page: "/deadlock-config" })).toEqual({
      os: "windows",
      position: "config-handoff",
      page: "/deadlock-config",
    });
    expect(parseClick({ os: "linux", position: "config-pack", page: "/deadlock-config" })?.position).toBe("config-pack");
  });

  it("only takes a POST", async () => {
    const response = await call("/v1/site/download", { method: "GET", headers: { origin: ORIGIN } });
    expect(response.status).toBe(405);
  });
});
