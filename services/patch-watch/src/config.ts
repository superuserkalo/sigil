/**
 * Fixed endpoints, intervals and caps. Everything the watcher fetches is public and anonymous;
 * the request arithmetic behind these numbers is in docs/runbooks/patch-watch.md.
 */

export const USER_AGENT = "patch-watch";

export const SECOND = 1000;
export const MINUTE = 60 * SECOND;
export const HOUR = 60 * MINUTE;

export const URLS = {
  /** Live build number (`active_version`). Uncached, about 100 bytes. */
  version: "https://api.steampowered.com/IGCVersion_1422450/GetClientVersion/v1/",
  /** Game file mirror head over the git smart HTTP protocol. Uncached, about 450 bytes. */
  mirror: "https://github.com/SteamTracking/GameTracking-Deadlock.git/info/refs?service=git-upload-pack",
  /** Read once per new mirror head, for the commit subject (it starts with the build number). */
  mirrorAtom: "https://github.com/SteamTracking/GameTracking-Deadlock/commits/master.atom",
  /** The site's own patch index, read with If-None-Match while a build waits for its page. */
  siteIndex: "https://sigilmods.app/data/patches/index.json",
} as const;

/** Valve's Steam events for Deadlock (patch notes are event types 12 and 13). */
export function notesUrl(count: number): string {
  return (
    "https://store.steampowered.com/events/ajaxgetpartnereventspageable/" +
    `?clan_accountid=0&appid=1422450&offset=0&count=${count}&l=english`
  );
}

export const NOTES_COUNT = 5;
export const NOTE_EVENT_TYPES = new Set([12, 13]);

export const DISPATCH = {
  url: "https://api.github.com/repos/superuserkalo/sigil/actions/workflows/patch-diffs.yml/dispatches",
  ref: "main",
} as const;

export const DISCORD_API = "https://discord.com/api/v10";

/** The only hosts the watcher ever sends a request to. Redirects are never followed. */
export const FETCH_HOSTS: ReadonlySet<string> = new Set([
  "api.steampowered.com",
  "store.steampowered.com",
  "github.com",
  "api.github.com",
  "sigilmods.app",
  "discord.com",
]);

/** The only hosts a Discord message may link to. */
export const LINK_HOSTS: ReadonlySet<string> = new Set([
  "store.steampowered.com",
  "steamcommunity.com",
  "sigilmods.app",
]);

/** Every response body is read with this cap. */
export const MAX_BODY = 256 * 1024;
export const FETCH_TIMEOUT = 8 * SECOND;

export type Signal = "version" | "mirror" | "notes" | "site";
export const SIGNALS: readonly Signal[] = ["version", "mirror", "notes", "site"];

/** Idle intervals. The site index is our own and is only read while a build waits for its page. */
export const IDLE: Readonly<Record<Signal, number>> = {
  version: 10 * SECOND,
  mirror: 60 * SECOND,
  notes: 60 * SECOND,
  site: 20 * SECOND,
};
/** Burst: the three public signals every 5 s for 15 minutes after any of them changes. */
export const BURST_INTERVAL = 5 * SECOND;
export const BURST_LENGTH = 15 * MINUTE;
/** Back-off after a 429, a 5xx or a network error: the interval doubles up to this cap. */
export const MAX_BACKOFF = 10 * MINUTE;
/** A Retry-After longer than this is treated as this. */
export const MAX_RETRY_AFTER = HOUR;

/** A build stays open (notes re-read, Discord kept in step) for two hours after detection. */
export const BUILD_OPEN = 2 * HOUR;
/** The page is looked for from one minute after detection. */
export const SITE_DELAY = MINUTE;
/** A post pairs with a build when posted 2 minutes before to 10 minutes after detection. */
export const NOTES_BEFORE = 2 * MINUTE;
export const NOTES_AFTER = 10 * MINUTE;

export const EVENTS_CAP = 2000;

/** Discord rules (docs/runbooks/patch-watch.md). */
export const DISCORD_MAX_EDITS = 2;
export const DISCORD_EDIT_GAP = 60 * SECOND;
export const DISCORD_MAX_PUBLISHES_PER_HOUR = 8;
export const DISCORD_MAX_FAILURES = 3;

/** GitHub: at most one dispatch every 2 minutes and 5 attempts per mirror head. */
export const DISPATCH_GAP = 2 * MINUTE;
export const DISPATCH_MAX_ATTEMPTS = 5;
