/**
 * The patch watcher's logic, one `tick` per Durable Object alarm. It is independent of the
 * Durable Object class so the tests can drive it with a fake network and a fake clock.
 *
 * Per tick:
 * 1. poll each signal that is due (live build number, mirror head, Valve's events, and the
 *    site's patch index while a build waits for its page);
 * 2. start `patch-diffs.yml` once per new mirror head (only with GITHUB_DISPATCH_TOKEN);
 * 3. move each open build along: pair Valve's post, keep the Discord messages in step (only with
 *    the Discord secrets; otherwise log what would be posted), close it after two hours;
 * 4. return the time of the next alarm.
 *
 * Every step is idempotent: a build row and a mirror head row are each inserted once, and state
 * is saved at the end of every tick, so a failed or repeated tick resumes where it stopped.
 */

import {
  BUILD_OPEN,
  BURST_LENGTH,
  DISCORD_EDIT_GAP,
  DISCORD_MAX_EDITS,
  DISCORD_MAX_FAILURES,
  DISCORD_MAX_PUBLISHES_PER_HOUR,
  DISPATCH_GAP,
  DISPATCH_MAX_ATTEMPTS,
  HOUR,
  MAX_BODY,
  MINUTE,
  NOTE_EVENT_TYPES,
  NOTES_AFTER,
  NOTES_BEFORE,
  NOTES_COUNT,
  SECOND,
  SIGNALS,
  SITE_DELAY,
  URLS,
  notesUrl,
  type Signal,
} from "./config";
import {
  discordCall,
  isSnowflake,
  messageAllowed,
  renderMessage,
  type BuildView,
  type Channel,
  type DiscordMessage,
  type DiscordResult,
} from "./discord";
import { dispatchPatchDiffs } from "./github";
import { request, retryAfterMs, type FetchFn, type Got } from "./net";
import { findSiteEntries, parseAtomCommit, parseMirrorHead, parseNotes, parseVersion, type Note, type SiteEntry } from "./parse";
import { baseInterval, burstNext, freshSignal, nextPoll, type SignalState } from "./schedule";
import {
  getBuild,
  getMessage,
  insertBuild,
  insertHead,
  insertMessage,
  latestMessage,
  logEvent,
  messagesSince,
  migrate,
  noteTaken,
  openBuilds,
  pendingHeads,
  readState,
  recentBuilds,
  recentEvents,
  updateBuild,
  updateHead,
  updateMessage,
  writeState,
  type BuildRow,
} from "./store";

export type Secrets = {
  readonly githubToken?: string | undefined;
  readonly discordToken?: string | undefined;
  readonly channelBuilds?: string | undefined;
  readonly channelPatches?: string | undefined;
};

export type Deps = {
  readonly sql: SqlStorage;
  readonly fetch: FetchFn;
  readonly secrets: Secrets;
  readonly log?: (line: Record<string, unknown>) => void;
};

type SeenNote = { u: number; f: number };

export type State = {
  signals: Record<Signal, SignalState>;
  version: { current: number | null; candidate: number | null; candidateAt: number | null };
  mirror: { sha: string | null };
  notes: { baseline: boolean; seen: Record<string, SeenNote>; items: Note[] };
  site: { etag: string | null };
  burstUntil: number;
  discordNotBefore: number;
  githubNotBefore: number;
  lastDispatchAt: number;
};

const STATE_KEY = "poll";
/** The alarm never sleeps longer than this, so open builds and Discord retries keep moving. */
const MAX_SLEEP = 10 * MINUTE;
/** The last allowed edit waits for the page, or for this long after detection. */
const FINAL_AFTER = 90 * MINUTE;
/** A mirror head waits at most this long for its dispatch. */
const HEAD_EXPIRY = HOUR;

function freshState(now: number): State {
  const signals = {} as Record<Signal, SignalState>;
  for (const signal of SIGNALS) signals[signal] = freshSignal(now);
  return {
    signals,
    version: { current: null, candidate: null, candidateAt: null },
    mirror: { sha: null },
    notes: { baseline: false, seen: {}, items: [] },
    site: { etag: null },
    burstUntil: 0,
    discordNotBefore: 0,
    githubNotBefore: 0,
    lastDispatchAt: 0,
  };
}

export type Features = { dispatch: boolean; discord: boolean; discord_patches: boolean };

export class Watcher {
  private readonly sql: SqlStorage;

  constructor(private readonly deps: Deps) {
    this.sql = deps.sql;
    migrate(this.sql);
  }

  features(): Features {
    const { githubToken, discordToken, channelBuilds, channelPatches } = this.deps.secrets;
    const discord = Boolean(discordToken) && isSnowflake(channelBuilds);
    return { dispatch: Boolean(githubToken), discord, discord_patches: discord && isSnowflake(channelPatches) };
  }

  loadState(now: number): State {
    const raw = readState(this.sql, STATE_KEY);
    const state = freshState(now);
    if (raw === null) return state;
    try {
      const saved = JSON.parse(raw) as Partial<State>;
      return {
        ...state,
        ...saved,
        signals: { ...state.signals, ...(saved.signals ?? {}) },
        notes: { ...state.notes, ...(saved.notes ?? {}) },
      };
    } catch {
      return state;
    }
  }

  private saveState(state: State): void {
    writeState(this.sql, STATE_KEY, JSON.stringify(state));
  }

  private event(now: number, signal: string, old: string | number | null, value: string | number | null): void {
    logEvent(this.sql, now, signal, old, value);
    this.deps.log?.({ signal, old, new: value });
  }

  /** One alarm. Returns the epoch ms of the next one. */
  async tick(now: number): Promise<number> {
    const state = this.loadState(now);
    try {
      for (const signal of ["version", "mirror", "notes"] as const) {
        if (state.signals[signal].next <= now) await this.poll(signal, state, now);
      }
      if (this.siteWanted(now).size > 0 && state.signals.site.next <= now) await this.poll("site", state, now);
      await this.processHeads(state, now);
      await this.processBuilds(state, now);
    } finally {
      this.saveState(state);
    }
    return this.nextAlarm(state, now);
  }

  nextAlarm(state: State, now: number): number {
    let next = now + MAX_SLEEP;
    for (const signal of ["version", "mirror", "notes"] as const) next = Math.min(next, state.signals[signal].next);
    if (this.siteWanted(now).size > 0) next = Math.min(next, state.signals.site.next);
    return Math.max(next, now + SECOND);
  }

  private inBurst(state: State, now: number): boolean {
    return now < state.burstUntil;
  }

  private enterBurst(state: State, now: number, why: string): void {
    const already = this.inBurst(state, now);
    state.burstUntil = now + BURST_LENGTH;
    for (const signal of ["version", "mirror", "notes"] as const) {
      state.signals[signal].next = burstNext(signal, state.signals[signal], now);
    }
    if (!already) this.event(now, "mode", "idle", `burst (${why})`);
  }

  private settle(signal: Signal, state: State, now: number, got: Got | null, error: string | null): void {
    const s = state.signals[signal];
    s.last = now;
    s.status = got?.status ?? null;
    if (error === null) {
      if (s.fails > 0) this.event(now, signal, s.error, "recovered");
      s.fails = 0;
      s.error = null;
      s.lastOk = now;
      s.next = nextPoll(signal, 0, now, this.inBurst(state, now), null);
      return;
    }
    if (s.fails === 0) this.event(now, signal, null, `error: ${error}`);
    s.fails += 1;
    s.error = error;
    const retryAfter = retryAfterMs(got?.headers ?? null, now);
    s.next = nextPoll(signal, s.fails, now, this.inBurst(state, now), retryAfter);
  }

  private failure(got: Got, okStatuses: readonly number[]): string | null {
    if (!got.ok) return got.error;
    if (!okStatuses.includes(got.status)) return `HTTP ${got.status}`;
    return null;
  }

  private async poll(signal: Signal, state: State, now: number): Promise<void> {
    switch (signal) {
      case "version":
        return this.pollVersion(state, now);
      case "mirror":
        return this.pollMirror(state, now);
      case "notes":
        return this.pollNotes(state, now);
      case "site":
        return this.pollSite(state, now);
    }
  }

  private async pollVersion(state: State, now: number): Promise<void> {
    const got = await request(this.deps.fetch, URLS.version);
    const error = this.failure(got, [200]);
    const version = error === null && got.ok ? parseVersion(got.text) : null;
    if (version === null) {
      this.settle("version", state, now, got, error ?? "unreadable answer");
      return;
    }
    const v = state.version;
    if (v.current === version) {
      v.candidate = null;
      v.candidateAt = null;
    } else if (v.candidate === version) {
      // Two consecutive reads agree: the change counts.
      const previous = v.current;
      v.current = version;
      const firstRead = v.candidateAt ?? now;
      v.candidate = null;
      v.candidateAt = null;
      if (previous === null) {
        this.event(now, "version", null, `${version} (baseline)`);
      } else {
        this.event(now, "version", previous, version);
        this.newBuild(version, "version", firstRead, now, previous);
      }
    } else {
      v.candidate = version;
      v.candidateAt = now;
      if (v.current !== null) this.enterBurst(state, now, `version ${version} read once`);
    }
    this.settle("version", state, now, got, null);
  }

  private async pollMirror(state: State, now: number): Promise<void> {
    const got = await request(this.deps.fetch, URLS.mirror, { maxBytes: 64 * 1024 });
    const error = this.failure(got, [200]);
    const sha = error === null && got.ok ? parseMirrorHead(got.text) : null;
    if (sha === null) {
      this.settle("mirror", state, now, got, error ?? "no master ref");
      return;
    }
    const previous = state.mirror.sha;
    state.mirror.sha = sha;
    this.settle("mirror", state, now, got, null);
    if (previous === sha) return;
    if (previous === null) {
      this.event(now, "mirror", null, `${sha.slice(0, 12)} (baseline)`);
      return;
    }
    this.event(now, "mirror", previous.slice(0, 12), sha.slice(0, 12));
    this.enterBurst(state, now, "mirror head moved");

    // The commit subject starts with the build number; read it once from the Atom feed.
    const atom = await request(this.deps.fetch, URLS.mirrorAtom, { allowTruncated: true });
    const commit = atom.ok && atom.status === 200 ? parseAtomCommit(atom.text, sha) : null;
    const build = commit?.build ?? null;
    const dispatch = commit !== null && build === null ? "not-build" : "pending";
    if (insertHead(this.sql, { sha, build, subject: commit?.subject ?? null, seen_at: now, dispatch })) {
      this.event(now, "mirror-commit", sha.slice(0, 12), commit === null ? "subject unknown" : commit.subject.slice(0, 120));
    }
    if (build !== null) {
      this.newBuild(build, "mirror", now, now, null);
      const row = getBuild(this.sql, build);
      if (row !== null && row.mirror_sha === null) updateBuild(this.sql, build, { mirror_sha: sha });
    }
  }

  private async pollNotes(state: State, now: number): Promise<void> {
    let got = await request(this.deps.fetch, notesUrl(NOTES_COUNT));
    if (!got.ok && got.error === "body over cap") {
      // A very long post: ask for the newest one only.
      got = await request(this.deps.fetch, notesUrl(1));
    }
    const error = this.failure(got, [200]);
    const notes = error === null && got.ok ? parseNotes(got.text) : null;
    if (notes === null) {
      this.settle("notes", state, now, got, error ?? "unreadable answer");
      return;
    }
    const n = state.notes;
    let changed = false;
    for (const note of notes) {
      const seen = n.seen[note.gid];
      if (seen === undefined) {
        n.seen[note.gid] = { u: note.updatetime, f: now };
        if (n.baseline) {
          changed = true;
          this.event(now, "notes", null, `${note.gid} type ${note.eventType}: ${note.title}`);
        }
      } else if (seen.u !== note.updatetime) {
        seen.u = note.updatetime;
        changed = true;
        this.event(now, "notes", "edited", `${note.gid}: ${note.title}`);
      }
    }
    // Keep the newest 30 seen posts.
    const keep = Object.entries(n.seen).sort((a, b) => b[1].f - a[1].f).slice(0, 30);
    n.seen = Object.fromEntries(keep);
    n.items = notes.slice(0, NOTES_COUNT);
    if (!n.baseline) {
      n.baseline = true;
      this.event(now, "notes", null, `${notes.length} posts (baseline)`);
    }
    this.settle("notes", state, now, got, null);
    if (changed) this.enterBurst(state, now, "Valve post new or edited");
  }

  /** Open builds that may have a page by now and do not have one yet. */
  private siteWanted(now: number): Set<number> {
    const wanted = new Set<number>();
    for (const row of openBuilds(this.sql)) {
      if (row.site_id === null && now >= row.created_at + SITE_DELAY) wanted.add(row.build);
    }
    return wanted;
  }

  private async pollSite(state: State, now: number): Promise<void> {
    const wanted = this.siteWanted(now);
    const headers: Record<string, string> = {};
    if (state.site.etag !== null) headers["if-none-match"] = state.site.etag;
    const got = await request(this.deps.fetch, URLS.siteIndex, { headers, allowTruncated: true, maxBytes: MAX_BODY });
    const error = this.failure(got, [200, 304]);
    if (error !== null || !got.ok) {
      this.settle("site", state, now, got, error ?? "unreadable answer");
      return;
    }
    this.settle("site", state, now, got, null);
    if (got.status === 304) return;
    const etag = got.headers.get("etag");
    state.site.etag = etag !== null && etag.length <= 200 ? etag : null;
    for (const [build, entry] of findSiteEntries(got.text, wanted)) {
      updateBuild(this.sql, build, { site_id: entry.id, site_counts: JSON.stringify(entry.counts), site_seen_at: now });
      this.restage(build);
      this.event(now, "site", null, `${build}: ${entry.id}, ${entry.counts.changes} changes`);
    }
  }

  /**
   * Records a build. The row insert is the lock: a second detection (from the other signal or a
   * repeated tick) only fills in that signal's first-seen time.
   */
  private newBuild(build: number, source: "version" | "mirror", firstSeen: number, now: number, previous: number | null): void {
    const rollback = previous !== null && previous > build ? previous : null;
    const created = insertBuild(this.sql, build, source, now, rollback);
    const row = getBuild(this.sql, build);
    if (row === null) return;
    const column = source === "version" ? "version_seen_at" : "mirror_seen_at";
    if (row[column] === null) updateBuild(this.sql, build, { [column]: firstSeen });
    if (created) this.event(now, "build", previous, `${build} detected by ${source}${rollback !== null ? " (rollback)" : ""}`);
    else if (row.closed_at !== null) this.event(now, "build", null, `${build} seen again by ${source}, already recorded`);
  }

  private restage(build: number): void {
    const row = getBuild(this.sql, build);
    if (row === null) return;
    const stage = row.closed_at !== null ? "closed" : row.site_id !== null ? "data" : row.notes_gid !== null ? "notes" : "detected";
    if (stage !== row.stage) updateBuild(this.sql, build, { stage });
  }

  private async processHeads(state: State, now: number): Promise<void> {
    const token = this.deps.secrets.githubToken;
    for (const head of pendingHeads(this.sql)) {
      const short = head.sha.slice(0, 12);
      if (!token) {
        updateHead(this.sql, head.sha, { dispatch: "skipped" });
        this.event(now, "dispatch", short, "dispatch skipped, no token");
        continue;
      }
      if (now - head.seen_at > HEAD_EXPIRY) {
        updateHead(this.sql, head.sha, { dispatch: "expired" });
        this.event(now, "dispatch", short, "gave up after an hour");
        continue;
      }
      if (now < state.githubNotBefore || now - state.lastDispatchAt < DISPATCH_GAP) return;
      state.lastDispatchAt = now;
      const result = await dispatchPatchDiffs(this.deps.fetch, token, head.build, now);
      const attempts = head.attempts + 1;
      if (result.notBefore !== null) state.githubNotBefore = result.notBefore;
      if (result.ok) {
        updateHead(this.sql, head.sha, { dispatch: "done", attempts, dispatched_at: now });
        if (head.build !== null) updateBuild(this.sql, head.build, { dispatched_at: now });
        this.event(now, "dispatch", short, `patch-diffs.yml started${head.build !== null ? ` for build ${head.build}` : ""}`);
      } else if (result.permanent || attempts >= DISPATCH_MAX_ATTEMPTS) {
        updateHead(this.sql, head.sha, { dispatch: "failed", attempts });
        this.event(now, "dispatch", short, `failed: HTTP ${result.status}`);
      } else {
        updateHead(this.sql, head.sha, { attempts });
        this.event(now, "dispatch", short, `retry later: HTTP ${result.status}`);
      }
      return; // at most one dispatch call per tick
    }
  }

  private async processBuilds(state: State, now: number): Promise<void> {
    for (const opened of openBuilds(this.sql)) {
      this.pairNotes(opened, state, now);
      for (const channel of ["builds", "patches"] as const) {
        const row = getBuild(this.sql, opened.build);
        if (row !== null) await this.syncDiscord(row, channel, state, now);
      }
      if (now >= opened.created_at + BUILD_OPEN) {
        updateBuild(this.sql, opened.build, { closed_at: now });
        this.restage(opened.build);
        this.event(now, "build", null, `${opened.build} closed`);
      }
    }
  }

  /** Pairs a Valve post with the build, and applies Valve's later edits to it. */
  private pairNotes(row: BuildRow, state: State, now: number): void {
    const items = state.notes.items;
    if (row.notes_gid === null) {
      const candidates = items
        .filter((note) => NOTE_EVENT_TYPES.has(note.eventType))
        .filter((note) => note.posttime >= row.created_at - NOTES_BEFORE && note.posttime <= row.created_at + NOTES_AFTER)
        .filter((note) => !noteTaken(this.sql, note.gid))
        .sort((a, b) => a.posttime - b.posttime);
      const note = candidates[0];
      if (note === undefined) return;
      updateBuild(this.sql, row.build, {
        notes_gid: note.gid,
        notes_title: note.title,
        notes_excerpt: note.excerpt,
        notes_posttime: note.posttime,
        notes_updatetime: note.updatetime,
        notes_seen_at: state.notes.seen[note.gid]?.f ?? now,
      });
      this.restage(row.build);
      this.event(now, "pair", row.build, `${note.gid}: ${note.title}`);
      return;
    }
    const note = items.find((item) => item.gid === row.notes_gid);
    if (note !== undefined && note.updatetime !== row.notes_updatetime) {
      updateBuild(this.sql, row.build, { notes_title: note.title, notes_excerpt: note.excerpt, notes_updatetime: note.updatetime });
      this.event(now, "pair", row.build, `Valve edited ${note.gid}`);
    }
  }

  private view(row: BuildRow): BuildView {
    let site: SiteEntry | null = null;
    if (row.site_id !== null && row.site_counts !== null) {
      try {
        site = { id: row.site_id, build: row.build, counts: JSON.parse(row.site_counts) as SiteEntry["counts"] };
      } catch {
        site = null;
      }
    }
    return {
      build: row.build,
      detectedAt: Math.min(row.version_seen_at ?? row.created_at, row.mirror_seen_at ?? row.created_at, row.created_at),
      rollbackFrom: row.rollback_from,
      notes: row.notes_gid !== null ? { gid: row.notes_gid, title: row.notes_title ?? "", excerpt: row.notes_excerpt ?? "" } : null,
      site,
    };
  }

  private channelId(channel: Channel): string | undefined {
    return channel === "builds" ? this.deps.secrets.channelBuilds : this.deps.secrets.channelPatches;
  }

  private async syncDiscord(row: BuildRow, channel: Channel, state: State, now: number): Promise<void> {
    const message = renderMessage(this.view(row), channel);
    if (message === null) return;
    const json = JSON.stringify(message);
    const dryColumn = channel === "builds" ? "dry_builds" : "dry_patches";
    const msgColumn = channel === "builds" ? "builds_msg" : "patches_msg";

    if (!messageAllowed(message)) {
      if (row[dryColumn] !== `blocked:${json}`) {
        updateBuild(this.sql, row.build, { [dryColumn]: `blocked:${json}` });
        this.event(now, "discord", row.build, `${channel} message blocked by the content check`);
      }
      return;
    }

    const token = this.deps.secrets.discordToken;
    const channelId = this.channelId(channel);
    if (!token || !isSnowflake(channelId) || !isSnowflake(this.deps.secrets.channelBuilds)) {
      if (row[dryColumn] !== json) {
        const verb = row[dryColumn] === null ? "post" : "edit";
        updateBuild(this.sql, row.build, { [dryColumn]: json });
        this.event(now, "discord", row.build, `would ${verb} ${channel}: ${summary(message)}`);
      }
      return;
    }

    if (row.discord_fails >= DISCORD_MAX_FAILURES || now < state.discordNotBefore) return;
    let messageId = row[msgColumn];
    if (messageId === "-") return; // handed to a later build's message
    if (messageId === null) {
      if (messagesSince(this.sql, channel, now - HOUR) >= DISCORD_MAX_PUBLISHES_PER_HOUR) {
        const previous = latestMessage(this.sql, channel);
        if (previous !== null && previous.build !== row.build && previous.edits < DISCORD_MAX_EDITS) {
          // Over the publish budget: this build takes over the previous message instead.
          const owner = getBuild(this.sql, previous.build);
          if (owner !== null && owner[msgColumn] === previous.id) updateBuild(this.sql, previous.build, { [msgColumn]: "-" });
          updateBuild(this.sql, row.build, { [msgColumn]: previous.id });
          this.event(now, "discord", row.build, `${channel}: over 8 publishes an hour, editing build ${previous.build}'s message`);
          messageId = previous.id;
        }
      }
    }
    if (messageId === null) {
      await this.createMessage(row, channel, channelId, token, message, json, state, now);
      return;
    }
    await this.editMessage(row, channel, channelId, token, messageId, message, json, state, now);
  }

  private applyDiscord(result: DiscordResult, row: BuildRow, state: State, now: number, what: string): boolean {
    if (result.notBefore !== null) state.discordNotBefore = Math.max(state.discordNotBefore, result.notBefore);
    if (result.ok) return true;
    if (result.permanent) updateBuild(this.sql, row.build, { discord_fails: row.discord_fails + 1 });
    this.event(now, "discord", row.build, `${what} failed: HTTP ${result.status}${result.code !== null ? ` code ${result.code}` : ""}`);
    return false;
  }

  private async createMessage(
    row: BuildRow,
    channel: Channel,
    channelId: string,
    token: string,
    message: DiscordMessage,
    json: string,
    state: State,
    now: number,
  ): Promise<void> {
    const overBudget = messagesSince(this.sql, channel, now - HOUR) >= DISCORD_MAX_PUBLISHES_PER_HOUR;
    const result = await discordCall(this.deps.fetch, token, "POST", `/channels/${channelId}/messages`, message, now);
    if (!this.applyDiscord(result, row, state, now, `${channel} post`)) return;
    if (result.id === null) {
      this.event(now, "discord", row.build, `${channel} post answered without a message id`);
      updateBuild(this.sql, row.build, { discord_fails: row.discord_fails + 1 });
      return;
    }
    insertMessage(this.sql, {
      id: result.id,
      channel,
      build: row.build,
      created_at: now,
      publish: overBudget ? "skipped" : "pending",
      changed_at: now,
      rendered: json,
    });
    updateBuild(this.sql, row.build, { [channel === "builds" ? "builds_msg" : "patches_msg"]: result.id });
    this.event(now, "discord", row.build, `posted ${channel}: ${summary(message)}`);
    if (!overBudget) await this.publish(row, channelId, token, result.id, state, now);
  }

  /** Crosspost once, so channels that follow ours get the message. */
  private async publish(row: BuildRow, channelId: string, token: string, id: string, state: State, now: number): Promise<void> {
    if (now < state.discordNotBefore) return;
    const result = await discordCall(this.deps.fetch, token, "POST", `/channels/${channelId}/messages/${id}/crosspost`, undefined, now);
    if (result.notBefore !== null) state.discordNotBefore = Math.max(state.discordNotBefore, result.notBefore);
    if (result.ok) {
      updateMessage(this.sql, id, { publish: "done", published_at: now });
    } else if (result.permanent) {
      updateMessage(this.sql, id, { publish: "failed" });
      this.event(now, "discord", row.build, `publish failed: HTTP ${result.status} (is it an announcement channel?)`);
    }
  }

  private async editMessage(
    row: BuildRow,
    channel: Channel,
    channelId: string,
    token: string,
    id: string,
    message: DiscordMessage,
    json: string,
    state: State,
    now: number,
  ): Promise<void> {
    const stored = getMessage(this.sql, id);
    if (stored === null) return;
    if (stored.publish === "pending") await this.publish(row, channelId, token, id, state, now);
    if (stored.rendered === json) return;
    if (stored.edits >= DISCORD_MAX_EDITS) {
      if (stored.capped === 0) {
        updateMessage(this.sql, id, { capped: 1 });
        this.event(now, "discord", row.build, `${channel}: edit cap reached, later changes not sent`);
      }
      return;
    }
    if (now - stored.changed_at < DISCORD_EDIT_GAP) return;
    // Keep the last edit for the final state: the page is out, or it is too late to expect one.
    const final = row.site_id !== null || now >= row.created_at + FINAL_AFTER;
    if (stored.edits === DISCORD_MAX_EDITS - 1 && !final) return;
    if (now < state.discordNotBefore) return;
    const result = await discordCall(this.deps.fetch, token, "PATCH", `/channels/${channelId}/messages/${id}`, message, now);
    if (!this.applyDiscord(result, row, state, now, `${channel} edit`)) return;
    updateMessage(this.sql, id, { edits: stored.edits + 1, changed_at: now, rendered: json });
    this.event(now, "discord", row.build, `edited ${channel} (${stored.edits + 1} of ${DISCORD_MAX_EDITS}): ${summary(message)}`);
  }

  status(now: number): Record<string, unknown> {
    const state = this.loadState(now);
    const iso = (t: number | null): string | null => (t === null || t <= 0 ? null : new Date(t).toISOString());
    const polls: Record<string, unknown> = {};
    for (const signal of SIGNALS) {
      const s = state.signals[signal];
      polls[signal] = {
        last: iso(s.last),
        last_ok: iso(s.lastOk),
        next: iso(s.next),
        status: s.status,
        error: s.error,
        failures: s.fails,
        interval_s: baseInterval(signal, this.inBurst(state, now)) / 1000,
      };
    }
    return {
      service: "sigil-patch-watch",
      now: iso(now),
      build: state.version.current,
      mirror_head: state.mirror.sha,
      mode: this.inBurst(state, now) ? "burst" : "idle",
      burst_until: this.inBurst(state, now) ? iso(state.burstUntil) : null,
      features: this.features(),
      polls,
      builds: recentBuilds(this.sql, 5).map((row) => ({
        build: row.build,
        stage: row.stage,
        source: row.source,
        detected: iso(row.created_at),
        first_seen: {
          version: iso(row.version_seen_at),
          mirror: iso(row.mirror_seen_at),
          notes: iso(row.notes_seen_at),
          site: iso(row.site_seen_at),
        },
        notes_posted: iso(row.notes_posttime),
        page: row.site_id,
        dispatched: iso(row.dispatched_at),
      })),
      events: recentEvents(this.sql, 20).map((e) => ({ t: iso(e.t), signal: e.signal, old: e.old, new: e.new })),
    };
  }
}

function summary(message: DiscordMessage): string {
  const first = message.content.split("\n")[0] ?? "";
  const embed = message.embeds[0];
  return embed !== undefined ? `${first} [embed: ${embed.title.slice(0, 60)}]` : first;
}
