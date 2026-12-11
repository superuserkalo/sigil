import { describe, expect, it } from "vitest";
import { findSiteEntries, notesExcerpt, parseAtomCommit, parseMirrorHead, parseNotes, parseVersion } from "../src/parse";
import { advertisement, pkt, SHA_A, SHA_B, steamEvent, T0 } from "./helpers";

describe("parseVersion", () => {
  it("reads active_version", () => {
    expect(parseVersion('{"result":{"success":true,"min_allowed_version":6909,"active_version":6909}}')).toBe(6909);
  });

  it("rejects wrong types and failures", () => {
    expect(parseVersion('{"result":{"success":true,"active_version":"6909"}}')).toBeNull();
    expect(parseVersion('{"result":{"success":false,"active_version":6909}}')).toBeNull();
    expect(parseVersion('{"result":{"success":true,"active_version":69.5}}')).toBeNull();
    expect(parseVersion('{"result":{"success":true,"active_version":-1}}')).toBeNull();
    expect(parseVersion('{"result":{"success":true,"active_version":1e12}}')).toBeNull();
    expect(parseVersion('{"result":[6909]}')).toBeNull();
    expect(parseVersion("<html>busy</html>")).toBeNull();
    expect(parseVersion("")).toBeNull();
  });
});

describe("parseMirrorHead (pkt-line)", () => {
  it("finds refs/heads/master in a real-shaped advertisement", () => {
    expect(parseMirrorHead(advertisement(SHA_A))).toBe(SHA_A);
  });

  it("reads the GitHub answer captured on 2026-12-11", () => {
    const sha = "ddfb25af194da8cad0328db996d842e45e3d9688";
    const text =
      "001e# service=git-upload-pack\n0000" +
      pkt(`${sha} HEAD\0multi_ack thin-pack side-band side-band-64k ofs-delta shallow symref=HEAD:refs/heads/master filter object-format=sha1 agent=git/github\n`) +
      `003f${sha} refs/heads/master\n0000`;
    expect(parseMirrorHead(text)).toBe(sha);
  });

  it("ignores other refs and takes master", () => {
    const text = pkt(`${SHA_B} refs/heads/other\n`) + pkt(`${SHA_A} refs/heads/master\n`) + "0000";
    expect(parseMirrorHead(text)).toBe(SHA_A);
  });

  it("returns null for broken framing", () => {
    expect(parseMirrorHead("")).toBeNull();
    expect(parseMirrorHead("zzzz")).toBeNull();
    expect(parseMirrorHead("0003")).toBeNull(); // length below 4
    expect(parseMirrorHead("ffff" + `${SHA_A} refs/heads/master\n`)).toBeNull(); // length past the end
    expect(parseMirrorHead(pkt(`${SHA_A} HEAD\n`) + "0000")).toBeNull(); // no master
    expect(parseMirrorHead(pkt(`${"g".repeat(40)} refs/heads/master\n`))).toBeNull(); // not hex
    expect(parseMirrorHead(pkt(`${SHA_A.toUpperCase()} refs/heads/master\n`))).toBeNull();
  });

  it("stops on a hostile body made of flushes", () => {
    expect(parseMirrorHead("0000".repeat(60000))).toBeNull();
  });
});

describe("parseAtomCommit", () => {
  const feed = `<feed><entry>
    <id>tag:github.com,2008:Grit::Commit/${SHA_A}</id>
    <title>
        6910 | 3 files | M&#9;game/citadel/x &amp; y
    </title></entry><entry>
    <id>tag:github.com,2008:Grit::Commit/${SHA_B}</id>
    <title>Update protobufs</title></entry></feed>`;

  it("reads the subject and the build number", () => {
    expect(parseAtomCommit(feed, SHA_A)).toEqual({ subject: "6910 | 3 files | M\tgame/citadel/x & y", build: 6910 });
  });

  it("gives no build for a subject without a number", () => {
    expect(parseAtomCommit(feed, SHA_B)).toEqual({ subject: "Update protobufs", build: null });
  });

  it("returns null for an unknown or malformed sha", () => {
    expect(parseAtomCommit(feed, "c".repeat(40))).toBeNull();
    expect(parseAtomCommit(feed, "not-a-sha")).toBeNull();
  });
});

describe("parseNotes", () => {
  it("reads events and skips wrong types", () => {
    const text = JSON.stringify({
      success: 1,
      events: [
        steamEvent({ gid: "100", title: "Minor Update", post: T0, update: T0 + 60000 }),
        { gid: 100, event_name: "number gid", event_type: 12, announcement_body: { posttime: "1" } },
        { gid: "101", event_name: ["array"], event_type: 12, announcement_body: {} },
        { gid: "102", event_name: "no body", event_type: 12 },
        { gid: "103", event_name: "bad time", event_type: 12, announcement_body: { posttime: "soon" } },
        "string event",
        null,
      ],
    });
    const notes = parseNotes(text);
    expect(notes).toHaveLength(1);
    expect(notes?.[0]).toMatchObject({ gid: "100", title: "Minor Update", eventType: 12, posttime: T0, updatetime: T0 + 60000 });
    expect(notes?.[0]?.excerpt).toBe("- Abrams: Siphon Life damage reduced from 40 to 35");
  });

  it("returns null when the shape is wrong", () => {
    expect(parseNotes('{"events":{}}')).toBeNull();
    expect(parseNotes("[]")).toBeNull();
    expect(parseNotes("not json")).toBeNull();
  });

  it("caps titles and strips control characters", () => {
    const notes = parseNotes(JSON.stringify({ events: [steamEvent({ gid: "1", title: `A\u0000B‮C${"x".repeat(500)}`, post: T0 })] }));
    expect(notes?.[0]?.title.length).toBeLessThanOrEqual(200);
    expect(notes?.[0]?.title.startsWith("A B C")).toBe(true);
  });
});

describe("notesExcerpt", () => {
  it("turns BBCode into a few plain lines", () => {
    const body =
      "[img]{STEAM_CLAN_LOC_IMAGE}/1/a.png[/img]\n[h2]General[/h2]\n[list][*]Rejuvenator respawn reduced\n[*][url=https://x.example]Link text[/url] here[/list]\n[previewyoutube=abc;full][/previewyoutube]";
    expect(notesExcerpt(body)).toBe("General\n- Rejuvenator respawn reduced\n- Link text here");
  });

  it("stops at the line and character caps", () => {
    const body = Array.from({ length: 20 }, (_, i) => `line ${i}`).join("\n");
    expect(notesExcerpt(body).split("\n")).toHaveLength(6);
    expect(notesExcerpt("y".repeat(5000)).length).toBeLessThanOrEqual(700);
  });
});

describe("findSiteEntries", () => {
  const entry = (id: string, build: number, changes = 3) =>
    JSON.stringify({ id, build, title: "{not a brace}", counts: { changes, heroes: 1, items: 2, values: 3, not_in_notes: 1 } });

  it("finds the newest entry for each wanted build", () => {
    const text = `{"schema":2,"about":"x","patches":[${entry("2026-12-11-6910", 6910)},${entry("2026-12-10-6909", 6909)}]}`;
    const found = findSiteEntries(text, new Set([6910]));
    expect(found.get(6910)).toEqual({ id: "2026-12-11-6910", build: 6910, counts: { changes: 3, heroes: 1, items: 2, values: 3, notInNotes: 1 } });
    expect(found.has(6909)).toBe(false);
  });

  it("still reads the newest entries from a body cut at the cap", () => {
    const full = `{"patches":[${entry("2026-12-11-6910", 6910)},${entry("2026-12-10-6909", 6909)}]}`;
    const cut = full.slice(0, full.indexOf("6909") + 10);
    expect(findSiteEntries(cut, new Set([6910, 6909])).has(6910)).toBe(true);
    expect(findSiteEntries(cut, new Set([6909])).size).toBe(0);
  });

  it("rejects entries with a bad id or wrong count types", () => {
    const bad = [
      JSON.stringify({ id: "../../evil", build: 6910, counts: { changes: 1, heroes: 0, items: 0 } }),
      JSON.stringify({ id: "2026-12-11-6910", build: "6910", counts: { changes: 1, heroes: 0, items: 0 } }),
      JSON.stringify({ id: "2026-12-11-6910", build: 6910, counts: { changes: -1, heroes: 0, items: 0 } }),
      JSON.stringify({ id: "2026-12-11-6910", build: 6910, counts: "lots" }),
    ];
    expect(findSiteEntries(`{"patches":[${bad.join(",")}]}`, new Set([6910])).size).toBe(0);
  });

  it("returns nothing for a body without patches", () => {
    expect(findSiteEntries("<html></html>", new Set([1])).size).toBe(0);
  });
});
