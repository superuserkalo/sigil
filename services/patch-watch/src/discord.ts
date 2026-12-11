/**
 * Discord messages: fixed templates, plain text and at most one embed, no mentions ever, links
 * only to Steam and sigilmods.app, every piece of text from Steam escaped and capped. No text is
 * written by a model.
 */

import { DISCORD_API, HOUR, LINK_HOSTS, SECOND } from "./config";
import { request, retryAfterMs, type FetchFn } from "./net";
import type { SiteEntry } from "./parse";

export type Channel = "builds" | "patches";

export type BuildView = {
  readonly build: number;
  /** Epoch ms of first detection. */
  readonly detectedAt: number;
  readonly rollbackFrom: number | null;
  readonly notes: { readonly gid: string; readonly title: string; readonly excerpt: string } | null;
  readonly site: SiteEntry | null;
};

export type Embed = { readonly title: string; readonly url: string; readonly description?: string };

export type DiscordMessage = {
  readonly content: string;
  readonly embeds: readonly Embed[];
  readonly allowed_mentions: { readonly parse: readonly [] };
};

export const LIMITS = { content: 2000, title: 256, description: 4096, total: 6000 } as const;
const EXCERPT_CAP = 900;
const TITLE_CAP = 200;

export function steamPostUrl(gid: string): string {
  return `https://store.steampowered.com/news/app/1422450/view/${gid}`;
}

export function patchPageUrl(id: string): string {
  return `https://sigilmods.app/patches/${id}`;
}

const URLISH = /(?:\b[a-z][a-z0-9+.-]{1,20}:\/\/|\bwww\.)[^\s<>]*/gi;
const INVITE = /\b(?:discord(?:app)?\.(?:gg|com|io|me|li)|dsc\.gg)\/[^\s<>]*/gi;
const INVITE_ANY = new RegExp(INVITE.source, "i");
const MARKDOWN = /[\\*_~`|>#\-[\]()<]/;

/**
 * Untrusted text (from Steam) made inert for a Discord message: control and invisible characters
 * removed, every link and invite removed, every markdown character escaped, `@` broken with a
 * zero-width space, and the result capped at `cap` characters.
 */
export function escapeText(raw: string, cap: number): string {
  const cleaned = raw
    // eslint-disable-next-line no-control-regex
    .replace(/[\u0000-\u0009\u000b-\u001f\u007f-\u009f​-‏‪-‮⁠-⁩﻿]/g, "")
    .replace(URLISH, "(link removed)")
    .replace(INVITE, "(link removed)");
  let out = "";
  for (const ch of cleaned) {
    const piece = MARKDOWN.test(ch) ? `\\${ch}` : ch === "@" ? "@​" : ch;
    if (out.length + piece.length > cap - 3) {
      out += "...";
      break;
    }
    out += piece;
  }
  return out;
}

function plural(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** The message for one build in one channel, or null when that channel gets none (yet). */
export function renderMessage(view: BuildView, channel: Channel): DiscordMessage | null {
  const { site, notes } = view;
  if (channel === "patches" && notes === null && (site === null || site.counts.values === 0)) return null;

  const when = Math.floor(view.detectedAt / 1000);
  const lines = [
    view.rollbackFrom !== null && view.rollbackFrom > view.build
      ? `Deadlock build ${view.build} is live <t:${when}:R> (back from build ${view.rollbackFrom}).`
      : `Deadlock build ${view.build} is live <t:${when}:R>.`,
  ];
  if (site !== null) {
    const c = site.counts;
    if (c.changes === 0) {
      lines.push("No hero, ability or item values changed.");
    } else {
      const notInNotes = notes !== null ? `, ${c.notInNotes} not in Valve's notes` : "";
      lines.push(
        `${plural(c.changes, "change", "changes")}: ${plural(c.heroes, "hero", "heroes")}, ` +
          `${plural(c.items, "item", "items")}${notInNotes}.`,
      );
    }
    // Angle brackets keep Discord from adding a preview, so the message has one embed at most.
    lines.push(`<${patchPageUrl(site.id)}>`);
  }

  const embeds: Embed[] = [];
  if (notes !== null) {
    const embed: Embed = {
      title: escapeText(notes.title || "Valve's post on Steam", TITLE_CAP),
      url: steamPostUrl(notes.gid),
      ...(notes.excerpt ? { description: escapeText(notes.excerpt, EXCERPT_CAP) } : {}),
    };
    embeds.push(embed);
  }
  return { content: lines.join("\n"), embeds, allowed_mentions: { parse: [] } };
}

function linkHostAllowed(url: string): boolean {
  try {
    const parsed = new URL(url);
    return parsed.protocol === "https:" && parsed.port === "" && LINK_HOSTS.has(parsed.hostname);
  } catch {
    return false;
  }
}

/**
 * The last check before anything is sent: lengths within Discord's limits, at most one embed,
 * mentions off, and every link (in text or as the embed URL) on the allowlist.
 */
export function messageAllowed(message: DiscordMessage): boolean {
  if (message.allowed_mentions.parse.length !== 0) return false;
  if (message.content.length > LIMITS.content || message.embeds.length > 1) return false;
  let total = 0;
  const texts = [message.content];
  for (const embed of message.embeds) {
    if (embed.title.length > LIMITS.title || (embed.description?.length ?? 0) > LIMITS.description) return false;
    if (!linkHostAllowed(embed.url)) return false;
    total += embed.title.length + (embed.description?.length ?? 0);
    texts.push(embed.title, embed.description ?? "");
  }
  if (total > LIMITS.total) return false;
  for (const text of texts) {
    for (const match of text.matchAll(URLISH)) {
      if (!linkHostAllowed(match[0].replace(/[>).,]+$/, ""))) return false;
    }
    if (INVITE_ANY.test(text)) return false;
    if (/(^|[^\\])<@|@everyone|@here/.test(text)) return false;
  }
  return true;
}

export type DiscordResult = {
  readonly ok: boolean;
  readonly status: number;
  /** The new message id after a create. */
  readonly id: string | null;
  /** Discord error code from the body, when there is one. */
  readonly code: number | null;
  /** Do not call Discord again before this time (rate limit or outage). */
  readonly notBefore: number | null;
  /** A 4xx that a retry will not fix. */
  readonly permanent: boolean;
};

const SNOWFLAKE = /^\d{17,20}$/;

export function isSnowflake(value: string | undefined): value is string {
  return value !== undefined && SNOWFLAKE.test(value);
}

/** One Discord REST call. The token is only ever put in the Authorization header. */
export async function discordCall(
  fetchFn: FetchFn,
  token: string,
  method: "POST" | "PATCH",
  path: string,
  body: unknown,
  now: number,
): Promise<DiscordResult> {
  const got = await request(fetchFn, `${DISCORD_API}${path}`, {
    method,
    headers: { authorization: `Bot ${token}` },
    ...(body === undefined ? {} : { json: body }),
    maxBytes: 64 * 1024,
  });
  const headers = got.headers;
  let notBefore: number | null = null;
  if (headers?.get("x-ratelimit-remaining") === "0") {
    const reset = Number(headers.get("x-ratelimit-reset-after"));
    if (Number.isFinite(reset) && reset > 0) notBefore = now + Math.min(reset * 1000, HOUR);
  }
  let parsed: Record<string, unknown> = {};
  if (got.ok) {
    try {
      const value = JSON.parse(got.text) as unknown;
      if (typeof value === "object" && value !== null && !Array.isArray(value)) parsed = value as Record<string, unknown>;
    } catch {
      parsed = {};
    }
  }
  const code = typeof parsed.code === "number" ? parsed.code : null;

  if (got.ok && got.status >= 200 && got.status < 300) {
    const id = typeof parsed.id === "string" && SNOWFLAKE.test(parsed.id) ? parsed.id : null;
    return { ok: true, status: got.status, id, code, notBefore, permanent: false };
  }
  if (got.status === 429) {
    const fromBody = typeof parsed.retry_after === "number" ? parsed.retry_after * 1000 : 0;
    const wait = Math.max(fromBody, retryAfterMs(headers, now) ?? 0, SECOND);
    return { ok: false, status: 429, id: null, code, notBefore: now + Math.min(wait, HOUR), permanent: false };
  }
  if (got.status === 0 || got.status >= 500 || !got.ok) {
    const permanent = got.status >= 400 && got.status < 500;
    return { ok: false, status: got.status, id: null, code, notBefore: permanent ? notBefore : now + 30 * SECOND, permanent };
  }
  return { ok: false, status: got.status, id: null, code, notBefore, permanent: true };
}
