/**
 * The Durable Object's SQLite tables. Nothing here identifies a person, a Discord server or a
 * Discord user: builds, mirror heads, our own message ids, an event log and the poll state.
 */

import { EVENTS_CAP } from "./config";

const SCHEMA = [
  `CREATE TABLE IF NOT EXISTS state (key TEXT PRIMARY KEY, value TEXT NOT NULL)`,
  // One row per build. The primary key is the lock against handling a build twice.
  `CREATE TABLE IF NOT EXISTS builds (
    build INTEGER PRIMARY KEY,
    created_at INTEGER NOT NULL,
    source TEXT NOT NULL,
    stage TEXT NOT NULL,
    rollback_from INTEGER,
    version_seen_at INTEGER,
    mirror_seen_at INTEGER,
    notes_seen_at INTEGER,
    site_seen_at INTEGER,
    mirror_sha TEXT,
    notes_gid TEXT,
    notes_title TEXT,
    notes_excerpt TEXT,
    notes_posttime INTEGER,
    notes_updatetime INTEGER,
    site_id TEXT,
    site_counts TEXT,
    dispatched_at INTEGER,
    builds_msg TEXT,
    patches_msg TEXT,
    dry_builds TEXT,
    dry_patches TEXT,
    discord_fails INTEGER NOT NULL DEFAULT 0,
    closed_at INTEGER
  )`,
  // One row per mirror head. The primary key is the lock against dispatching a head twice.
  `CREATE TABLE IF NOT EXISTS heads (
    sha TEXT PRIMARY KEY,
    build INTEGER,
    subject TEXT,
    seen_at INTEGER NOT NULL,
    dispatch TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    dispatched_at INTEGER
  )`,
  // Our own Discord messages: id, which of our two channels, publish and edit bookkeeping.
  `CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    channel TEXT NOT NULL,
    build INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    publish TEXT NOT NULL,
    published_at INTEGER,
    edits INTEGER NOT NULL DEFAULT 0,
    changed_at INTEGER NOT NULL,
    rendered TEXT NOT NULL,
    capped INTEGER NOT NULL DEFAULT 0
  )`,
  `CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    t INTEGER NOT NULL,
    signal TEXT NOT NULL,
    old TEXT,
    new TEXT
  )`,
];

export function migrate(sql: SqlStorage): void {
  for (const statement of SCHEMA) sql.exec(statement);
}

export type BuildRow = {
  build: number;
  created_at: number;
  source: string;
  stage: string;
  rollback_from: number | null;
  version_seen_at: number | null;
  mirror_seen_at: number | null;
  notes_seen_at: number | null;
  site_seen_at: number | null;
  mirror_sha: string | null;
  notes_gid: string | null;
  notes_title: string | null;
  notes_excerpt: string | null;
  notes_posttime: number | null;
  notes_updatetime: number | null;
  site_id: string | null;
  site_counts: string | null;
  dispatched_at: number | null;
  builds_msg: string | null;
  patches_msg: string | null;
  dry_builds: string | null;
  dry_patches: string | null;
  discord_fails: number;
  closed_at: number | null;
};

export type HeadRow = {
  sha: string;
  build: number | null;
  subject: string | null;
  seen_at: number;
  dispatch: string;
  attempts: number;
  dispatched_at: number | null;
};

export type MessageRow = {
  id: string;
  channel: string;
  build: number;
  created_at: number;
  publish: string;
  published_at: number | null;
  edits: number;
  changed_at: number;
  rendered: string;
  capped: number;
};

export type EventRow = { t: number; signal: string; old: string | null; new: string | null };

type Value = string | number | null;

const BUILD_COLUMNS = new Set<string>([
  "stage", "rollback_from", "version_seen_at", "mirror_seen_at", "notes_seen_at", "site_seen_at", "mirror_sha",
  "notes_gid", "notes_title", "notes_excerpt", "notes_posttime", "notes_updatetime", "site_id", "site_counts",
  "dispatched_at", "builds_msg", "patches_msg", "dry_builds", "dry_patches", "discord_fails", "closed_at",
]);
const HEAD_COLUMNS = new Set<string>(["build", "subject", "dispatch", "attempts", "dispatched_at"]);
const MESSAGE_COLUMNS = new Set<string>(["publish", "published_at", "edits", "changed_at", "rendered", "capped"]);

function update(sql: SqlStorage, table: string, columns: ReadonlySet<string>, key: string, id: Value, patch: Record<string, Value>): void {
  const names = Object.keys(patch);
  if (names.length === 0) return;
  for (const name of names) if (!columns.has(name)) throw new Error(`unknown column ${name}`);
  const assignments = names.map((name) => `${name} = ?`).join(", ");
  sql.exec(`UPDATE ${table} SET ${assignments} WHERE ${key} = ?`, ...names.map((name) => patch[name] ?? null), id);
}

export function readState(sql: SqlStorage, key: string): string | null {
  const rows = sql.exec<{ value: string }>("SELECT value FROM state WHERE key = ?", key).toArray();
  return rows[0]?.value ?? null;
}

export function writeState(sql: SqlStorage, key: string, value: string): void {
  sql.exec("INSERT INTO state (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value", key, value);
}

/** Inserts a build row; false when the build is already recorded (the duplicate lock). */
export function insertBuild(sql: SqlStorage, build: number, source: string, now: number, rollbackFrom: number | null): boolean {
  const cursor = sql.exec(
    "INSERT OR IGNORE INTO builds (build, created_at, source, stage, rollback_from) VALUES (?, ?, ?, 'detected', ?)",
    build,
    now,
    source,
    rollbackFrom,
  );
  return cursor.rowsWritten > 0;
}

export function getBuild(sql: SqlStorage, build: number): BuildRow | null {
  return sql.exec<BuildRow>("SELECT * FROM builds WHERE build = ?", build).toArray()[0] ?? null;
}

export function openBuilds(sql: SqlStorage): BuildRow[] {
  return sql.exec<BuildRow>("SELECT * FROM builds WHERE closed_at IS NULL ORDER BY created_at, build").toArray();
}

export function recentBuilds(sql: SqlStorage, limit: number): BuildRow[] {
  return sql.exec<BuildRow>("SELECT * FROM builds ORDER BY created_at DESC, build DESC LIMIT ?", limit).toArray();
}

export function updateBuild(sql: SqlStorage, build: number, patch: Partial<Record<keyof BuildRow, Value>>): void {
  update(sql, "builds", BUILD_COLUMNS, "build", build, patch as Record<string, Value>);
}

export function noteTaken(sql: SqlStorage, gid: string): boolean {
  return sql.exec("SELECT 1 FROM builds WHERE notes_gid = ? LIMIT 1", gid).toArray().length > 0;
}

export function insertHead(sql: SqlStorage, head: Omit<HeadRow, "attempts" | "dispatched_at">): boolean {
  const cursor = sql.exec(
    "INSERT OR IGNORE INTO heads (sha, build, subject, seen_at, dispatch) VALUES (?, ?, ?, ?, ?)",
    head.sha,
    head.build,
    head.subject,
    head.seen_at,
    head.dispatch,
  );
  return cursor.rowsWritten > 0;
}

export function pendingHeads(sql: SqlStorage): HeadRow[] {
  return sql.exec<HeadRow>("SELECT * FROM heads WHERE dispatch = 'pending' ORDER BY seen_at").toArray();
}

export function getHead(sql: SqlStorage, sha: string): HeadRow | null {
  return sql.exec<HeadRow>("SELECT * FROM heads WHERE sha = ?", sha).toArray()[0] ?? null;
}

export function updateHead(sql: SqlStorage, sha: string, patch: Partial<Record<keyof HeadRow, Value>>): void {
  update(sql, "heads", HEAD_COLUMNS, "sha", sha, patch as Record<string, Value>);
}

export function insertMessage(sql: SqlStorage, row: Omit<MessageRow, "edits" | "capped" | "published_at">): void {
  sql.exec(
    "INSERT OR IGNORE INTO messages (id, channel, build, created_at, publish, changed_at, rendered) VALUES (?, ?, ?, ?, ?, ?, ?)",
    row.id,
    row.channel,
    row.build,
    row.created_at,
    row.publish,
    row.changed_at,
    row.rendered,
  );
}

export function getMessage(sql: SqlStorage, id: string): MessageRow | null {
  return sql.exec<MessageRow>("SELECT * FROM messages WHERE id = ?", id).toArray()[0] ?? null;
}

export function updateMessage(sql: SqlStorage, id: string, patch: Partial<Record<keyof MessageRow, Value>>): void {
  update(sql, "messages", MESSAGE_COLUMNS, "id", id, patch as Record<string, Value>);
}

/** Messages in a channel created (and so published or due to be) since `since`. */
export function messagesSince(sql: SqlStorage, channel: string, since: number): number {
  const row = sql
    .exec<{ n: number }>("SELECT COUNT(*) AS n FROM messages WHERE channel = ? AND created_at >= ? AND publish != 'skipped'", channel, since)
    .one();
  return row.n;
}

export function latestMessage(sql: SqlStorage, channel: string): MessageRow | null {
  return sql.exec<MessageRow>("SELECT * FROM messages WHERE channel = ? ORDER BY created_at DESC LIMIT 1", channel).toArray()[0] ?? null;
}

function clip(value: string | number | null): string | null {
  if (value === null) return null;
  return String(value).slice(0, 200);
}

export function logEvent(sql: SqlStorage, t: number, signal: string, old: string | number | null, value: string | number | null): void {
  sql.exec("INSERT INTO events (t, signal, old, new) VALUES (?, ?, ?, ?)", t, signal, clip(old), clip(value));
  const last = sql.exec<{ id: number }>("SELECT last_insert_rowid() AS id").one().id;
  if (last > EVENTS_CAP) sql.exec("DELETE FROM events WHERE id <= ?", last - EVENTS_CAP);
}

export function recentEvents(sql: SqlStorage, limit: number): EventRow[] {
  return sql.exec<EventRow>("SELECT t, signal, old, new FROM events ORDER BY id DESC LIMIT ?", limit).toArray();
}

export function eventCount(sql: SqlStorage): number {
  return sql.exec<{ n: number }>("SELECT COUNT(*) AS n FROM events").one().n;
}
