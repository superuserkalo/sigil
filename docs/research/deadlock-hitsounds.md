# Deadlock hit sounds and the compiled sound file

Status: active. Paths and events read from the game files on 2026-12-15; the file layout checked
against Sigil's Rust readers and three community sound mods. Not yet heard in a real game.
Updated: 2026-12-15

This is the ground truth for the hitsound builder on the site (`site/hitsound-core.js`,
`/deadlock-hitsound`). When it disagrees with a real Deadlock file, the file wins; update both.

## Which files play

The hit sounds are sound events in `soundevents/damage.vsndevts` (decompiled in
SteamTracking/GameTracking-Deadlock, `game/citadel/pak01_dir/soundevents/damage.vsndevts`, last
changed in commit `58b3529c`, 2026-09-29). Each event names a set of clips and the game picks one
at random, so a mod replaces every clip of a set.

| Event | Clips (`sounds/hit_indicators/...vsnd_c`) | Also used by |
| --- | --- | --- |
| `Damage.Send` (a hit you land) | `damage_send_default_01` to `_06` | `Damage.Send.DOT` (damage over time, pitch 1.25) |
| `Damage.Send.Crit` (headshot) | `damage_send_crit_01` to `_06` | `Damage.Receive.Crit` (you take a headshot), `Damage.Receive.Melee.T1`, `Damage.Receive.Patron` |
| `Damage.Send.Lethal` (the hit that kills) | `damage_send_lethal_01` to `_06` | `LastHit.Default` and `LastHit.HighFrequency` in `gameplay.vsndevts` (trooper last hits) |
| `Damage.Send.Invulnerable` (a hit that does no damage) | `shield/default` | none |

All four inherit `Base.Damage.Send` (`soundevents/base/citadel_base_events.vsndevts`):
`type = "citadel_default_3d"`, mix group `Dmg-Send`, `limiter_max = 1` with
`limiter_stop_oldest`, so a new hit cuts the previous one off. Each event also states a
`vsnd_duration` (0.18 s for a hit, 0.44 s for a crit, 1.55 s for a kill). Whether the engine uses
that number for anything when a replacement clip is longer is not known.

Other hit files exist (`damage_receive_*`, `melee_impact_*`, `damage_send_shield_default_*`, used
by `Damage.Receive.Shield`). The builder leaves them alone.

The file list comes from `game/citadel/pak01_dir.txt` in the same repository (159,099 entries on
2026-12-12, commit `f01138fa`). The stock hit clips are small (8,984 to 9,400 bytes for a 0.18 s
hit), which fits MP3 better than PCM.

## The compiled sound (`.vsnd_c`)

A Source 2 resource (layout in `morphic::resource`, from ValveResourceFormat):

```text
u32 file size     end of the last block; the audio starts here
u16 12            header version
u16 5             resource version (every sample)
u32 8, u32 3      block table offset and count
RED2              edit info, binary KV3 (what it was compiled from); 16 byte aligned
DATA              empty
CTRL              binary KV3, format "generic" (7412167c-06e9-4698-aff2-e63eb59037e7)
<audio>           m_nStreamingSize bytes, to the end of the file
```

`CTRL` is a `CVoiceContainerDefault`:

```text
_class = "CVoiceContainerDefault"
m_vSound = { m_Sentences = [], m_nRate = 44100, m_nFormat = "MP3" | "PCM16", m_nChannels,
             m_nLoopStart = -1, m_nSampleCount, m_flDuration, m_nStreamingSize, m_nLoopEnd = 0 }
m_pEnvelopeAnalyzer = null
```

Newer compiles add `m_nSeekTable = []` and `m_encodedHeader` (an empty binary blob) inside
`m_vSound`. For `PCM16` the audio is little-endian 16-bit samples, channels interleaved, and
`m_nStreamingSize = m_nSampleCount * m_nChannels * 2`; that is what
`morphic::extract_vsnd_audio` (the app's sound preview) checks before it plays one.

Samples studied, from public GameBanana mods (downloaded to `.scratch/hitsound/`, not committed),
read with `rust/crates/deadlock-core/examples/vsnd_probe.rs`:

- "Dink Headshot Hitsound / Hitmark" (mod 736537): `sounds/custom_hitsound/hit.vsnd_c`, compiled
  by Valve's resourcecompiler from a WAV with MP3 encoding: RED2 797 bytes, CTRL 435 (KV3 v5,
  LZ4), stereo 44.1 kHz MP3, with `m_nSeekTable` and `m_encodedHeader`. The mod points the events
  at its own clip by shipping edited `damage.vsndevts_c` and `player.vsndevts_c`.
- "Improved Hitmarker (with sounds!)" (mod 728587): the same shape, plus a dozen edited
  soundevents files.
- "Kill Sound Enhancer" (mod 730048): clips made by patching the stock
  `sounds/ui/ui_player_death_opponent.vsnd_c`: the older CTRL shape above (no seek table, no
  encoded header), stereo MP3.

No sample used PCM16. Sigil's sound swap (`game_assets.rs`, `mint_wav`) and morphic's
`encode_vsnd_pcm16_c` exist for stock clips stored as PCM16, which is the evidence that the engine
plays that format; which stock clips those are was not checked here.

## What the site writes

`site/hitsound-core.js` writes, with its own code:

- the same resource shape: RED2 (one input dependency, the "Sound Compiler Version"
  special dependency), an empty DATA, CTRL in the older shape with `m_nFormat = "PCM16"`, 44.1 kHz,
  mono by default, stereo when asked; resource version 5; the file size field at the end of CTRL;
- KV3 as binary version 4 without compression (the encoding `morphic::kv3::encode` writes for
  Sigil's and vpkmerge's sound swaps), not Valve's v5 with LZ4;
- a single-file VPK v2 (every entry in the directory file, archive index `0x7fff`, MD5 sections
  empty, as `deadlock_core::vpk_write` packs), with the clip at every path of each chosen set;
  the paths of one set share a single copy of the bytes (same offset and length in the tree);
  no soundevents file, so the events and their volumes stay Valve's.

`node site/test/hitsound.test.mjs` builds a mod with that code and reads it back with
`dah vpk inspect --verify` and the probe: every CRC matches, every clip decodes as PCM16 through
`extract_vsnd_audio`, and the decoded samples are byte for byte the ones the page wrote.

## Not verified

The game has not loaded one of these files yet (no Windows game install here). The open questions,
in the order they would break it: does the engine play a PCM16 clip at a path whose stock clip is
MP3; does it read a KV3 v4 CTRL block in a sound (Sigil's sound swaps depend on the same answer);
does a clip longer than the event's `vsnd_duration` play to its end. The check is listed in
`docs/runbooks/windows.md`.

A community readme (Kill Sound Enhancer) says the game plays the hit sound under the headshot
sound on a headshot. Not checked.
