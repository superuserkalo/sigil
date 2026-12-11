/**
 * Parsers for everything fetched. Every input is untrusted: types and sizes are checked, nothing
 * is evaluated, and anything unexpected gives `null` (or is skipped) instead of a throw.
 */

const SHA = /^[0-9a-f]{40}$/;
const MAX_BUILD = 10_000_000;

export function isBuild(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value > 0 && value < MAX_BUILD;
}

function parseJson(text: string): unknown {
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return undefined;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** `GetClientVersion`: `{"result": {"success": true, "active_version": 6909}}`. */
export function parseVersion(text: string): number | null {
  const data = parseJson(text);
  if (!isRecord(data) || !isRecord(data.result)) return null;
  const { success, active_version: version } = data.result;
  if (success !== true || !isBuild(version)) return null;
  return version;
}

/**
 * The `refs/heads/master` SHA from a git smart HTTP ref advertisement (pkt-line framing: four
 * hex digits give the length of each line including themselves, `0000` is a flush).
 */
export function parseMirrorHead(text: string): string | null {
  let at = 0;
  let lines = 0;
  while (at + 4 <= text.length && lines < 10_000) {
    lines += 1;
    const head = text.slice(at, at + 4);
    if (!/^[0-9a-f]{4}$/.test(head)) return null;
    const length = Number.parseInt(head, 16);
    if (length === 0) {
      at += 4;
      continue;
    }
    if (length < 4 || at + length > text.length) return null;
    const payload = text.slice(at + 4, at + length).replace(/\n$/, "");
    at += length;
    const line = payload.split("\0", 1)[0] ?? "";
    const [sha, ref] = line.split(" ");
    if (ref === "refs/heads/master" && sha !== undefined && SHA.test(sha)) return sha;
  }
  return null;
}

const XML_ENTITIES: Readonly<Record<string, string>> = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" };

function decodeXml(text: string): string {
  return text.replace(/&(#\d{1,7}|#x[0-9a-f]{1,6}|[a-z]{2,5});/gi, (whole, name: string) => {
    if (name.startsWith("#x") || name.startsWith("#X")) return safeCodePoint(Number.parseInt(name.slice(2), 16), whole);
    if (name.startsWith("#")) return safeCodePoint(Number.parseInt(name.slice(1), 10), whole);
    return XML_ENTITIES[name.toLowerCase()] ?? whole;
  });
}

function safeCodePoint(code: number, fallback: string): string {
  return Number.isInteger(code) && code > 0 && code <= 0x10ffff ? String.fromCodePoint(code) : fallback;
}

/** The commit subject of `sha` in the mirror's Atom feed, and the build number it starts with. */
export function parseAtomCommit(text: string, sha: string): { subject: string; build: number | null } | null {
  if (!SHA.test(sha)) return null;
  const entries = text.split("<entry>").slice(1, 101);
  for (const entry of entries) {
    const id = /<id>tag:github\.com,2008:Grit::Commit\/([0-9a-f]{40})<\/id>/.exec(entry);
    if (id?.[1] !== sha) continue;
    const title = /<title>([\s\S]{0,2000}?)<\/title>/.exec(entry);
    const subject = decodeXml(title?.[1] ?? "").trim().slice(0, 300);
    const number = /^(\d{3,7})(?!\d)/.exec(subject);
    const build = number?.[1] !== undefined ? Number(number[1]) : null;
    return { subject, build: isBuild(build) ? build : null };
  }
  return null;
}

export type Note = {
  readonly gid: string;
  readonly title: string;
  readonly eventType: number;
  /** Milliseconds since the epoch. */
  readonly posttime: number;
  readonly updatetime: number;
  readonly excerpt: string;
};

function epochSeconds(value: unknown): number | null {
  const n = typeof value === "string" && /^\d{1,12}$/.test(value) ? Number(value) : value;
  if (typeof n !== "number" || !Number.isInteger(n) || n <= 0 || n > 10_000_000_000) return null;
  return n * 1000;
}

/** Valve's events: the newest few, each with its title, type, times and a short plain excerpt. */
export function parseNotes(text: string): Note[] | null {
  const data = parseJson(text);
  if (!isRecord(data) || !Array.isArray(data.events)) return null;
  const notes: Note[] = [];
  for (const event of data.events.slice(0, 20)) {
    if (!isRecord(event)) continue;
    const { gid, event_name: name, event_type: type, announcement_body: body } = event;
    if (typeof gid !== "string" || !/^\d{1,20}$/.test(gid)) continue;
    if (typeof name !== "string" || !Number.isInteger(type) || !isRecord(body)) continue;
    const posttime = epochSeconds(body.posttime);
    const updatetime = epochSeconds(body.updatetime) ?? posttime;
    if (posttime === null || updatetime === null) continue;
    const raw = typeof body.body === "string" ? body.body.slice(0, 64 * 1024) : "";
    notes.push({
      gid,
      title: plain(name).slice(0, 200),
      eventType: type as number,
      posttime,
      updatetime,
      excerpt: notesExcerpt(raw),
    });
  }
  return notes;
}

/** Control characters out, whitespace runs to one space. */
function plain(text: string): string {
  // eslint-disable-next-line no-control-regex
  return text.replace(/[\u0000-\u001f\u007f-\u009f​-‏‪-‮⁦-⁩]/g, " ").replace(/\s+/g, " ").trim();
}

/** The first lines of a Steam BBCode post as plain text (no markup, no images). */
export function notesExcerpt(body: string, maxLines = 6, maxChars = 700): string {
  const text = body
    .replace(/\[img\][\s\S]*?\[\/img\]/gi, "")
    .replace(/\[(previewyoutube|video)[^\]]*\][\s\S]*?\[\/\1\]/gi, "")
    .replace(/\[\*\]/g, "\n- ")
    .replace(/\[\/?[a-z0-9]{1,20}(=[^\]]{0,500})?\]/gi, "")
    .replace(/\{STEAM_CLAN[A-Z_]*\}\S*/g, "");
  const lines: string[] = [];
  let length = 0;
  for (const rawLine of text.split(/\r?\n/)) {
    const line = plain(rawLine);
    if (line === "" || line === "-") continue;
    if (length + line.length > maxChars) {
      if (lines.length === 0) lines.push(`${line.slice(0, maxChars - 3)}...`);
      break;
    }
    lines.push(line);
    length += line.length + 1;
    if (lines.length >= maxLines) break;
  }
  return lines.join("\n");
}

export type SiteEntry = {
  readonly id: string;
  readonly build: number;
  readonly counts: {
    readonly changes: number;
    readonly heroes: number;
    readonly items: number;
    readonly values: number;
    readonly notInNotes: number;
  };
};

const PATCH_ID = /^\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?$/;

function count(value: unknown): number | null {
  return typeof value === "number" && Number.isInteger(value) && value >= 0 && value < 1_000_000 ? value : null;
}

function siteEntry(value: unknown): SiteEntry | null {
  if (!isRecord(value) || typeof value.id !== "string" || !PATCH_ID.test(value.id) || !isBuild(value.build)) return null;
  if (!isRecord(value.counts)) return null;
  const c = value.counts;
  const changes = count(c.changes);
  const heroes = count(c.heroes);
  const items = count(c.items);
  const values = count(c.values) ?? 0;
  const notInNotes = count(c.not_in_notes) ?? 0;
  if (changes === null || heroes === null || items === null) return null;
  return { id: value.id, build: value.build, counts: { changes, heroes, items, values, notInNotes } };
}

/**
 * Entries of the site's `index.json` (newest first) for the given builds. Reads the `patches`
 * array object by object, so a body cut at the byte cap still yields the newest entries.
 */
export function findSiteEntries(text: string, builds: ReadonlySet<number>): Map<number, SiteEntry> {
  const found = new Map<number, SiteEntry>();
  const key = text.indexOf('"patches"');
  if (key < 0) return found;
  let at = text.indexOf("[", key);
  if (at < 0) return found;
  at += 1;
  let objects = 0;
  while (at < text.length && objects < 5000 && found.size < builds.size) {
    const start = text.indexOf("{", at);
    if (start < 0) break;
    const end = objectEnd(text, start);
    if (end < 0) break;
    objects += 1;
    const entry = siteEntry(parseJson(text.slice(start, end + 1)));
    if (entry !== null && builds.has(entry.build) && !found.has(entry.build)) found.set(entry.build, entry);
    at = end + 1;
  }
  return found;
}

/** Index of the brace that closes the object starting at `start`, or -1 if the text ends first. */
function objectEnd(text: string, start: number): number {
  let depth = 0;
  let inString = false;
  for (let i = start; i < text.length; i += 1) {
    const ch = text[i];
    if (inString) {
      if (ch === "\\") i += 1;
      else if (ch === '"') inString = false;
      continue;
    }
    if (ch === '"') inString = true;
    else if (ch === "{") depth += 1;
    else if (ch === "}") {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}
