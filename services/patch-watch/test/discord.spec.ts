import { describe, expect, it } from "vitest";
import { discordCall, escapeText, messageAllowed, renderMessage, type BuildView, type DiscordMessage } from "../src/discord";
import { FakeNet, T0 } from "./helpers";

const base: BuildView = { build: 6910, detectedAt: T0, rollbackFrom: null, notes: null, site: null };
const site = { id: "2026-12-11-6910", build: 6910, counts: { changes: 24, heroes: 5, items: 7, values: 20, notInNotes: 3 } };

describe("escapeText", () => {
  it("escapes markdown and breaks mentions", () => {
    expect(escapeText("**bold** _it_ ~~s~~ `c` ||spoiler|| > quote # h -# small", 500)).toBe(
      "\\*\\*bold\\*\\* \\_it\\_ \\~\\~s\\~\\~ \\`c\\` \\|\\|spoiler\\|\\| \\> quote \\# h \\-\\# small",
    );
    const mentions = escapeText("@everyone @here <@123456789012345678> <@&123456789012345678> <#123456789012345678>", 500);
    expect(mentions).not.toMatch(/@everyone|@here/);
    expect(mentions).not.toMatch(/(^|[^\\])<[@#]/);
  });

  it("removes links, masked links and invites", () => {
    const text = escapeText("see https://evil.example/x and [click](https://evil.example) www.evil.example discord.gg/abc", 500);
    expect(text).not.toMatch(/evil\.example|discord\.gg/);
    expect(text).toContain("\\(link removed\\)");
  });

  it("caps the length without leaving a dangling escape", () => {
    const text = escapeText("*".repeat(1000), 100);
    expect(text.length).toBeLessThanOrEqual(100);
    expect(text.endsWith("...")).toBe(true);
    expect(text.slice(0, -3).match(/\\\*/g)?.length).toBe((text.length - 3) / 2);
  });

  it("removes invisible and control characters", () => {
    expect(escapeText("a​b‮c\u0007d\ne", 50)).toBe("abcd\ne");
  });
});

describe("renderMessage", () => {
  it("stage 1: build live with a relative time, no embed, no link", () => {
    const m = renderMessage(base, "builds");
    expect(m).toEqual({
      content: `Deadlock build 6910 is live <t:${T0 / 1000}:R>.`,
      embeds: [],
      allowed_mentions: { parse: [] },
    });
    expect(renderMessage(base, "patches")).toBeNull();
  });

  it("stage 2: Valve's post as the one embed, linked to Steam", () => {
    const m = renderMessage({ ...base, notes: { gid: "708916870625886389", title: "Minor Update", excerpt: "- Abrams: x" } }, "builds");
    expect(m?.embeds).toEqual([
      { title: "Minor Update", url: "https://store.steampowered.com/news/app/1422450/view/708916870625886389", description: "\\- Abrams: x" },
    ]);
    expect(renderMessage({ ...base, notes: { gid: "1", title: "t", excerpt: "" } }, "patches")).not.toBeNull();
  });

  it("stage 3: counts and exactly one link to the page", () => {
    const m = renderMessage({ ...base, site, notes: { gid: "1", title: "t", excerpt: "" } }, "builds");
    expect(m?.content).toBe(
      `Deadlock build 6910 is live <t:${T0 / 1000}:R>.\n24 changes: 5 heroes, 7 items, 3 not in Valve's notes.\n<https://sigilmods.app/patches/2026-12-11-6910>`,
    );
    expect(m?.content.match(/https:\/\//g)).toHaveLength(1);
    expect(messageAllowed(m as DiscordMessage)).toBe(true);
  });

  it("no values: no patches message, and a plain line in builds", () => {
    const empty = { ...site, counts: { ...site.counts, changes: 0, heroes: 0, items: 0, values: 0, notInNotes: 0 } };
    expect(renderMessage({ ...base, site: empty }, "patches")).toBeNull();
    expect(renderMessage({ ...base, site: empty }, "builds")?.content).toContain("No hero, ability or item values changed.");
    const mechanicOnly = { ...site, counts: { ...site.counts, changes: 1, heroes: 0, items: 0, values: 0 } };
    expect(renderMessage({ ...base, site: mechanicOnly }, "patches")).toBeNull();
    expect(renderMessage({ ...base, site }, "patches")).not.toBeNull();
  });

  it("labels a rollback", () => {
    expect(renderMessage({ ...base, build: 6905, rollbackFrom: 6910 }, "builds")?.content).toContain("(back from build 6910)");
  });

  it("keeps a hostile Valve title and body inert", () => {
    const hostile = {
      gid: "1",
      title: "@everyone [free](https://evil.example) <@&123456789012345678> **x**",
      excerpt: "@here visit https://evil.example/a or discord.gg/raid\n# Heading\n<t:1:R> <:e:123456789012345678>",
    };
    const m = renderMessage({ ...base, notes: hostile, site }, "builds") as DiscordMessage;
    const text = JSON.stringify(m);
    expect(text).not.toMatch(/evil\.example|discord\.gg/);
    expect(text).not.toMatch(/@everyone|@here/);
    expect(m.allowed_mentions).toEqual({ parse: [] });
    expect(m.embeds).toHaveLength(1);
    expect(messageAllowed(m)).toBe(true);
  });
});

describe("messageAllowed", () => {
  const ok: DiscordMessage = { content: "x", embeds: [], allowed_mentions: { parse: [] } };

  it("only allows links to Steam and sigilmods.app", () => {
    expect(messageAllowed({ ...ok, content: "<https://sigilmods.app/patches/x>" })).toBe(true);
    expect(messageAllowed({ ...ok, content: "https://steamcommunity.com/x" })).toBe(true);
    expect(messageAllowed({ ...ok, content: "https://evil.example/x" })).toBe(false);
    expect(messageAllowed({ ...ok, content: "http://sigilmods.app/x" })).toBe(false);
    expect(messageAllowed({ ...ok, content: "https://sigilmods.app.evil.example/x" })).toBe(false);
    expect(messageAllowed({ ...ok, content: "join discord.gg/x" })).toBe(false);
    expect(messageAllowed({ ...ok, embeds: [{ title: "t", url: "https://evil.example" }] })).toBe(false);
  });

  it("rejects mentions, a second embed and oversize text", () => {
    expect(messageAllowed({ ...ok, content: "@everyone" })).toBe(false);
    expect(messageAllowed({ ...ok, content: "<@123456789012345678>" })).toBe(false);
    expect(messageAllowed({ ...ok, allowed_mentions: { parse: ["everyone"] } as unknown as { parse: [] } })).toBe(false);
    const embed = { title: "t", url: "https://sigilmods.app/x" };
    expect(messageAllowed({ ...ok, embeds: [embed, embed] })).toBe(false);
    expect(messageAllowed({ ...ok, content: "x".repeat(2001) })).toBe(false);
    expect(messageAllowed({ ...ok, embeds: [{ ...embed, title: "x".repeat(257) }] })).toBe(false);
  });
});

describe("discordCall", () => {
  it("sends the token only in the Authorization header and returns the id", async () => {
    const net = new FakeNet();
    const result = await discordCall(net.fetch, "bot-token-abc", "POST", "/channels/1/messages", { content: "x" }, T0);
    expect(result.ok).toBe(true);
    expect(result.id).toMatch(/^\d{18}$/);
    expect(net.calls[0]?.headers.authorization).toBe("Bot bot-token-abc");
    expect(net.calls[0]?.url).toBe("https://discord.com/api/v10/channels/1/messages");
    expect(net.calls[0]?.body).not.toContain("bot-token-abc");
  });

  it("honours 429 retry_after and the bucket headers", async () => {
    const net = new FakeNet();
    net.on(
      (url) => url.hostname === "discord.com",
      () => Response.json({ message: "rate limited", retry_after: 12.5, global: false, code: 20022 }, { status: 429, headers: { "retry-after": "13" } }),
    );
    expect(await discordCall(net.fetch, "t", "PATCH", "/x", {}, T0)).toMatchObject({ ok: false, status: 429, code: 20022, notBefore: T0 + 13000, permanent: false });

    net.clearOverrides();
    net.on(
      (url) => url.hostname === "discord.com",
      () => Response.json({ id: "123456789012345678" }, { headers: { "x-ratelimit-remaining": "0", "x-ratelimit-reset-after": "2.5" } }),
    );
    expect(await discordCall(net.fetch, "t", "POST", "/x", {}, T0)).toMatchObject({ ok: true, notBefore: T0 + 2500 });

    net.clearOverrides();
    net.on((url) => url.hostname === "discord.com", () => Response.json({ code: 50013 }, { status: 403 }));
    expect(await discordCall(net.fetch, "t", "POST", "/x", {}, T0)).toMatchObject({ ok: false, permanent: true, code: 50013 });

    net.clearOverrides();
    net.on((url) => url.hostname === "discord.com", () => new Response("", { status: 503 }));
    expect(await discordCall(net.fetch, "t", "POST", "/x", {}, T0)).toMatchObject({ ok: false, permanent: false, notBefore: T0 + 30000 });
  });
});
