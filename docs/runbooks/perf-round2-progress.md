# Performance and size pass (round 2, branch `neon/perf2`)

Status: complete (all 5 milestones committed, tested, and recorded in `docs/runbooks/performance.md`).
Started: 2026-12-17, from commit `d396911` (end of round 1).
Measurement host: macOS 26.0 (Apple silicon, `aarch64-apple-darwin`, Rust 1.99.1).
Ship targets: Windows x64 (`x86_64-pc-windows-msvc`, `+crt-static`) and Linux x64 AppImage.

Every result below is tagged with its portability:
- **platform independent**: algorithmic, memory, decode, allocation, or binary size win that carries across Windows, Linux and macOS.
- **measured on macOS**: runtime latency/RSS/footprint measured via headless macOS runs (`scripts/perf/ab.py`).
- **needs a Windows/Linux check**: behavior or GPU/OS interaction that must be confirmed on a real Windows (D3D12/DirectWrite) or Linux (Vulkan) machine.

## Baseline (`d396911`, `--release`, fat LTO, `codegen-units = 1`)

### Binary sizes (exact bytes on disk)

| Target | Total size | Code (`.text` / `__text`) | RO data (`.rdata` / `__const`) | Other notable sections | Tag |
| --- | ---: | ---: | ---: | --- | --- |
| Windows `Sigil.exe` (`x86_64-pc-windows-msvc`) | 89,957,376 B (85.79 MiB) | 65,680,918 B (62.64 MiB) | 21,293,700 B (20.31 MiB) | `.pdata` 1.94 MiB, `.data` 0.59 MiB, `.rsrc` 0.19 MiB | platform independent (exact Windows cross-build) |
| macOS `dah-desktop` (`aarch64-apple-darwin`) | 75,806,272 B (72.29 MiB) | 45,487,408 B (43.38 MiB) | 13,491,568 B (12.87 MiB) | `__LINKEDIT` 8.88 MiB, `__eh_frame` 2.82 MiB, `__gcc_except_tab` 1.82 MiB | measured on macOS |

Top `__text` owners on macOS (`nm -S` on `r2-base-release`, 45.21 MiB accounted):
- `dah_desktop`: 13.03 MiB (28.8%)
- `rune`: 5.95 MiB (13.2%) including `rune::el::handlers` 1.56 MiB
- `core`: 5.71 MiB (12.6%) including `core::ptr::drop_glue` 2.49 MiB, `slice::sort` 1.5+ MiB
- `std`: 3.03 MiB (6.7%)
- `deadlock_core`: 2.57 MiB (5.7%)
- `C/other` (UnRAR, zstd, ISPC `intel_tex_2`, ring): 2.50 MiB (5.5%)
- `serde_json` 1.12 MiB, `alloc` 1.07 MiB, `image` 0.82 MiB, `dah_rs` 0.71 MiB, `naga` 0.70 MiB, `sigil_viewer` 0.68 MiB, `wgpu_core` 0.58 MiB.

### Headless runtime baseline (`d396911`, `--release`, measured on macOS)

From paired A/B against `origin/main` in `docs/runbooks/performance.md`:
- Headless startup (`--frames 1`, n=30): wall 53.63 ms, first frame 7.55 ms, peak RSS 39.02 MB, footprint 148.34 MB, instructions 213.47M.
- Live startup (`RUNE_READY_DIR`, n=10): `ready_ms` 192.0 ms, RSS 114.1 MB (single `footprint -p` sample at 1.5s idle: 75 MB dirty: 36 MB IOSurface, 13 MB MALLOC_SMALL, 8.2 MB CG image, 4.8 MB IOAccelerator; 17.3 MB total malloc including one 4096 KB allocation from `GlyphAtlas.data`).
- Key scenes under `wheel.json` (240 frames, 60 fps, 2x scale, 1360x860, n=5):
  - `browse-dashboard`: first 8.02 ms, mean 5.89 ms, p95 13.81 ms, max 19.76 ms, RSS 173.47 MB, foot 481.30 MB, inst 3413.2M.
  - `locker`: first 5.00 ms, mean 6.55 ms, p50 8.08 ms, p95 12.28 ms, max 16.13 ms, RSS 92.25 MB, foot 335.20 MB, inst 1259.2M.
  - `installed-stress`: first 4.06 ms, mean 4.77 ms, p95 8.17 ms, RSS 111.41 MB, foot 359.52 MB, inst 2760.1M.
  - `installed-list-stress`: first 3.18 ms, mean 3.60 ms, p95 5.53 ms, RSS 103.17 MB, foot 344.05 MB, inst 2832.8M.
  - `stats-profile`: first 1.75 ms, mean 5.11 ms, p95 12.40 ms, RSS 77.92 MB, foot 318.45 MB, inst 976.0M.
  - `crosshair`: first 3.36 ms, mean 5.26 ms, p95 8.01 ms, RSS 116.95 MB, foot 356.59 MB, inst 1570.2M.

## Exploration findings

1. **Image sharpness bugs (platform independent, affects Windows 100/125/150/200%, Linux, macOS)**:
   - `vendor/rune/crates/rune/src/image.rs::decode_fitted` resizes with `image::imageops::FilterType::Triangle` (soft 1-lobe bilinear tent) in sRGB space instead of linear-light Lanczos3/CatmullRom.
   - `rust/crates/desktop/src/data.rs::card_thumb_px` and `billboard_px` round UP to multiples of 64 px, AND `Fit::target` keeps images up to 1.15x larger, causing double bilinear downsampling (Triangle in CPU decode, then 2x2 bilinear in `shader.wgsl`, which must not be modified without regenerating `uber.*.dxbc` on Windows). Also `Fit::Cover(width, 0)` ignores the 16:9 card height so ultra-wide thumbnails decode too short and get upscaled vertically.
   - `data.rs::card_copy` for Locker hero cards uses `CARD_ART_W = 360` (only 180 px wide at 1x, 360 px at 2x) with `img.thumbnail_exact` (Triangle), while 3:4 portrait cards crop landscape 1100x802..1082 renders via `SurfaceFit::Fill` (`card_h = card_w * 4/3`), upscaling hero renders up to 1.83x on every DPI!
   - `screens/browse/details/media.rs`: Details carousel box reaches 1100-1600 device px on 1440p/4K/Retina displays, yet stops at `_sFile800` (800 px) and never upgrades to `image.full_url` fitted to the box.
2. **Image load latency and decode overhead (platform independent)**:
   - Double round-trip on every fetched/cached picture: `drain_thumbnails` registers files in `ImageCache` with `decode_when_drawn(true)`, which queues a `probe` job (reads 256 KB from disk for header only), wakes the UI, triggers a full `view()` rebuild commit, and only THEN `image_fill` calls `pixels.prefetch()`, which queues a second job that reads the entire file from disk again.
   - `fetch_thumb_file` opens every cached thumbnail with `File::options().write(true).open(&cached)` to update `mtime` on EVERY cache hit (on Windows NTFS + Defender this triggers extra write/AV overhead).
   - Cold downloads write bytes to disk then discard the RAM buffer so Rune reads the file back from disk twice.
   - `decode_rgba` decodes JPEGs to RGB8, converts full-size RGB8 -> RGBA8 (33 MB for 4K), resizes with slow generic `image::imageops::resize`, then `mip_chain` clones the buffer (`bytes.to_vec()`) and builds all mip levels down to 1x1 in scalar float even for opaque JPEGs.
   - `vendor/rune/crates/rune/src/image/decoders.rs` caps decoder threads at 3 even on 8-16 core CPUs.
3. **Memory footprint (platform independent)**:
   - `vendor/rune/crates/rune/src/text/atlas.rs::Atlas::alloc` and `AtlasPage::new` eagerly allocate a full 2048x2048 (4 MiB) CPU `Vec<u8>` on the very first glyph, even though the GPU texture (`render/upload.rs`) already starts small and grows by power-of-two rows! Most screens use <256 rows (<512 KiB), wasting 3.5+ MiB of committed RAM and cold page faults per window.
4. **Binary size (platform independent, huge win on Windows `Sigil.exe` 85.79 MiB)**:
   - Windows `Sigil.exe` has 62.64 MiB of `.text` and 20.31 MiB of `.rdata`.
   - `dah-desktop` is compiled at `opt-level = 3` ONLY because Rune's generic `Runtime<S>` monomorphizes in `dah-desktop`. Audit shows 17,882 lines of Rune's hottest runtime passes (`build.rs`, `apply.rs`, `content.rs`, `keep.rs`, `hover.rs`, `cache_layer.rs`, `memo_reuse.rs`, `scroll/`, `hit.rs`, etc.) never touch `S` at all! Moving them to a non-generic `RuntimeCore` inside crate `rune` (kept at `opt-level = 3`) lets `dah-desktop` compile at `opt-level = "s"` (or `"z"`), cutting ~12-25+ MiB off Windows `Sigil.exe` and macOS with zero frame-time regression.
   - `rune::el::handlers` accounts for 1.56 MiB of `__text` due to generic inlined builder wrappers; non-generic erased setters shrink this.
   - `zip` uses feature `deflate` instead of `deflate-flate2`, needlessly pulling `zopfli`.
5. **Startup and page load stalls (platform independent + Windows/Linux check)**:
   - Locker visits trigger multiple full UI commits as art decodes land.
   - Startup runs synchronous disk/game discovery work in `init_state` and spawns several background scans before the first frame.

## Changes kept

- **Milestone 0 (`353195c`)**: Added reusable headless benchmark and binary size scripts (`scripts/perf/ab.py`, `scripts/perf/size_breakdown.py`) and recorded baseline numbers.
- **Milestone 1 (Image sharpness, decode speed, and instant loading; platform independent)**:
  - Rune patch `scripts/patches/rune/0028-sharp-fast-image-decode.patch` (reproduced cleanly via `scripts/vendor-rune.sh`):
    - Added `image/resize.rs`: streaming L1/L2-cache-friendly linear-light Catmull-Rom (bicubic B=0, C=0.5, radius 2) separable resizer with 2x2 linear-light pre-halving for >=3x downscales, direct RGB8->RGBA8 output (skips 33 MB RGBA8 temporary on 4K JPEGs), linear-premultiplied RGBA path, and ~150 KiB sliding ring buffer (replacing 22 MiB full-frame intermediate).
    - `image/mips.rs`: zero-copy `mip_chain_premul(w, h, top: Vec<u8>, opaque: bool)` + `downsample_rows_opaque` + `Srgb::encode_opaque` (avoids full-image clone and alpha work on opaque images).
    - `image.rs`: switched `decode`/`decode_fitted`/`decode_blurred` to `decode_dynamic` + linear-light Catmull-Rom + owned mip chain; added `ImageCache::file_fit_now`, `file_fit_from_bytes`, `load_fit_now` (skips the 256 KB header-probe round-trip and extra UI commit; decodes fresh downloads directly from RAM); exported `rune::image::resize_rgba_sharp`.
    - `image/decoders.rs`: raised decode thread cap from 3 to 6 (clamped by available cores).
    - `image/animated.rs`: fast WebP `VP8X` animation bit check (`bytes[20] & 0x02`) skips constructing `WebPDecoder` on still WebPs.
  - Desktop (`rust/crates/desktop/src/data.rs`, `screens/browse/details/media.rs`, `screens/browse/detail_state.rs`):
    - Tightened `card_thumb_px` and `billboard_px` quantisation from 64 px to 16 px; passed full 16:9 `Fit::Cover(w, h)` for cards so ultra-wide thumbs are never vertically upscaled.
    - Updated `fetch_thumb_file` to skip write-open `set_modified` when cache mtime is <12 h old (eliminates write-open syscalls and Windows Defender AV scans on cache hits) and pass fresh download bytes directly to Rune via `file_fit_from_bytes`.
    - Fixed Locker `card_copy` upscaling and blur: changed `CARD_ART_W = 360` (180x158 at 1x, upscaled 1.83x into 3:4 portrait cards) to `CardBound::MinHeight(art_dim(540))` (270 px tall at 1x, 540 px at 2x, scaling cleanly to 3x), raised `NAME_ART_W` to 420 at 2x, switched from `img.thumbnail_exact` (Triangle) to `rune::image::resize_rgba_sharp` (linear-light Catmull-Rom), bumped cache salt (`v2-sharp`), raised worker cap from 3 to 4.
    - Added progressive high-DPI Details carousel upgrade (`CAROUSEL_MARK`, `on_layout_tx` `live_only`) from 530 px -> 800 px -> fitted `full_url` when carousel box exceeds 860 device px.
  - Measured results (`bench_image_pipeline`, `--profile fastrel`, platform independent):
    - `16-card-batch` (disk cache -> decoded): `72.54 ms` (lazy probe + decode) -> `13.60 ms` (`file_fit_now`), **5.3x faster** (under one 60 Hz frame).
    - `4k-jpg -> 1280x720`: `175.37 ms` -> `163.94 ms` (**-11.4 ms**, faster while upgrading from sRGB Triangle to linear-light Catmull-Rom).
    - `2k-webp -> 1280x720`: `88.38 ms` -> `91.25 ms` (+2.9 ms, 120x smaller scratch buffer, linear-light Catmull-Rom).
    - `530-jpg -> 320x180`: `4.24 ms` -> `4.21 ms`.
    - Hero resize sharpness (`1100x967 -> 615x540`, Laplacian RMS): Triangle `17.94` (8.52 ms) -> Linear Catmull-Rom `25.09` (11.42 ms), **+39.9% sharper**.
  - Verification: `dah-desktop` 596/596 unit tests pass; `cargo xwin check --release --target x86_64-pc-windows-msvc -p dah-desktop` passes; `scripts/vendor-rune.sh` cleanly applies 0001..0028.
- **Milestone 2 (Memory footprint diet; platform independent)**:
  - Rune patch `scripts/patches/rune/0029-lazy-glyph-atlas-rows.patch` (reproduced cleanly via `scripts/vendor-rune.sh`):
    - `text/atlas.rs`: `Atlas.data` and `AtlasPage.data` start at `ATLAS_CPU_START_ROWS = 128` rows (256 KiB) instead of eagerly allocating a full 2048x2048 (4 MiB) CPU buffer on the first glyph, growing by power-of-two rows on demand up to 2048. Also fixed `Shelf::alloc` so failed allocations do not advance `self.y`, and clamped `resend_rows` to allocated row capacity.
    - `render/upload.rs`, `render/cpu_boot/raster.rs`, `render/cpu_boot/record.rs`, `render/cpu_boot/fill.rs`: bounds-safe row indexing for shorter CPU glyph pages (keeping CPU-boot rasterization and `RCB1` recording 100% compatible on Windows CPU-first boot and headless runs).
  - Desktop (`rust/crates/desktop/src/main.rs`, `screens/browse/audio.rs`, `memory.rs`):
    - Wired Rune's `App::on_rest` hook (`window/rest.rs`, triggered after 10 s idle, 1 s on Windows low-memory notification, or immediately when minimized/covered) to release up to 32 MiB of idle in-memory sound preview cache (`Command::TrimCache`, disk cache remains intact) and shrink empty `pending_thumbs`.
    - Audited Windows `window/cpu_frame.rs`: verified the monitor-sized CPU-boot DIB is already freed asynchronously (`free_later(dib)`) right after D3D12 handover; left intact.
  - Measured results (platform independent):
    - Browse dashboard 2x `GlyphAtlas.data`: `4,194,304 B` (4.00 MiB) -> `262,144 B` (0.25 MiB), **-3,932,160 B (-3.75 MiB, -93.75%)** committed CPU RAM saved on every launch across Windows, Linux, and macOS (covered by regression test `memory::gpu_log_tests::glyph_atlas_cpu_buffer_grows_lazily_on_browse_dashboard`).
    - Idle audio RAM cache after browsing sound mods and resting: up to **-32 MiB** released back to the OS on `on_rest`.
  - Verification: `dah-desktop` unit tests + `browse_card_stress` pass; `cargo xwin check --release --target x86_64-pc-windows-msvc -p dah-desktop` passes; `scripts/vendor-rune.sh` cleanly applies 0001..0029.
- **Milestone 3 (Binary size leap via `RuntimeCore`, handler de-monomorphization, `opt-level = "s"`, `strip = "symbols"`, and dropping `zopfli`; platform independent)**:
  - Rune patch `scripts/patches/rune/0030-runtime-core-and-handlers.patch` (reproduced cleanly via `scripts/vendor-rune.sh`, replacing `wip-runtime-core.diff`):
    - Split `Runtime<S>` into 9 `S`-dependent fields plus `pub(crate) core: RuntimeCore` with `Deref<Target = RuntimeCore>` and `DerefMut` (preserving all external `pub` APIs unchanged).
    - Moved all hot per-frame and per-commit non-`S` passes (`commit/apply.rs`, `paint/build.rs::build_with`, `paint/content.rs`, `paint/keep.rs`, `paint/cache_layer.rs`, `paint/tracks.rs`, `paint/grid.rs`, `paint/exit_mask.rs`, `paint/text_flights.rs`, `commit/memo_reuse.rs`, `commit/prune.rs`, `motion/*`, `scroll/*`, `input/hit.rs`, `input/hover.rs`, `input/help.rs`, `virtual/*`, `anchor.rs`, `key_index.rs`, `frame.rs::update_layer_paint_order`, etc.) onto `impl RuntimeCore` so they compile once inside crate `rune` at `opt-level = 3`.
    - Factored non-generic `#[inline(never)]` erased handler setters in `el/handlers.rs`, `el/layout_watch.rs`, and `el/layout.rs`, eliminating per-closure monomorphized `El` builder code across thousands of UI call sites.
  - `rust/Cargo.toml`: switched `[profile.release]` to `opt-level = "s"` and `strip = "symbols"` while keeping hot `rune`, layout, text, image, and GPU crates at `opt-level = 3`.
  - `rust/crates/desktop/Cargo.toml`, `rust/crates/deadlock-core/Cargo.toml`, `rust/crates/dah-rs/Cargo.toml`: switched `zip` from `deflate` to `deflate-flate2` + `flate2`, dropping `zopfli v0.8.4` completely.
  - Measured binary size (`scripts/perf/size_breakdown.py`, macOS `--release`):
    - Total: `75,806,272 B (72.29 MiB)` -> **`58,990,896 B (56.26 MiB)` = `-16,815,376 B (-16.04 MiB, -22.18%)`** (platform independent code reduction + symbol strip on Linux/macOS).
    - Pure `__text` machine code: `45,487,408 B (43.38 MiB)` -> **`37,486,188 B (35.75 MiB)` = `-8,001,220 B (-7.63 MiB, -17.6%)`** (platform independent; carries straight to Windows `Sigil.exe` `.text` and Linux).
    - `__LINKEDIT`: `9,306,112 B (8.88 MiB)` -> `622,592 B (0.59 MiB)` (`-8.28 MiB`, carries to Linux AppImage & macOS).
    - Exact Windows `Sigil.exe` `--release` measurement scheduled right after Milestone 4 so the full Windows LTO release build runs once on the final code.
  - Measured runtime (`scripts/perf/ab.py .scratch/perf/r2-base-release rust/target/release/dah-desktop all --startup-n 15 --scene-n 3`, measured on macOS):
    - `startup`: wall `53.59 -> 53.21 ms` (-0.7%), first `7.52 -> 7.43 ms` (-1.2%), RSS `39.05 -> 38.61 MB` (-1.1%).
    - `browse-fixture`: mean `3.94 -> 3.93 ms` (-0.3%), p95 `7.98 -> 7.78 ms` (-2.5%), RSS `-0.6%`.
    - `installed`: mean `1.87 -> 1.86 ms` (-0.3%), max `5.21 -> 3.11 ms` (-40.3%), RSS `-1.0%`.
    - `installed-stress`: mean `4.74 -> 4.72 ms` (-0.4%), p50 `-1.7%`, p95 `7.94 -> 7.96 ms` (+0.2%).
    - `installed-list-stress`: mean `3.62 -> 3.62 ms` (+0.2%), p50 `-2.2%`, RSS `103.28 -> 98.98 MB` (-4.2%).
    - `performance`: first `-9.6%`, mean `-0.7%`, p95 `-1.6%`, RSS `-0.9%`, foot `-2.00 MB`.
    - `servers`: mean `-2.7%`, p50 `-4.6%`, p95 `-0.2%`, RSS `-0.8%`.
    - `autoexec`: first `-2.5%`, mean `-0.4%`, max `-31.8%`, RSS `-0.9%`.
    - `stats-profile`: mean `+0.6%`, max `-7.2%`, RSS `-1.4%`.
    - `crosshair`: mean `+0.8%`, RSS `-0.6%`.
    - Regression caught by A/B and queued for Milestone 4A: Milestone 1 caused `browse-dashboard` RSS `+18.2 MB` (eager `file_fit_now` decoded hidden billboard slides 1..4 and off-screen shelves queued with `urgent = false`) and `locker` RSS `+24.6 MB` / foot `+41.6 MB` (`CARD_ART_H = 540` -> `615x540` was 1.38x taller than actual 390 px Locker cards at 2x).
  - Verification: `dah-desktop` 594/594 unit tests + `toggle_contract` + `browse_card_stress` + `toggle_press` pass; `deadlock-core` tests pass; `cargo xwin check --release --target x86_64-pc-windows-msvc -p dah-desktop` passes; `scripts/vendor-rune.sh` cleanly applies 0001..0030.
- **Milestone 4 (Off-screen image RAM fix + cross-platform / Windows startup optimization; platform independent + Windows check)**:
  - **Milestone 4A (Image RAM & sharpness calibration; platform independent)**:
    - `rust/crates/desktop/src/data.rs` (`ThumbCrew`, `thumb_image`, `drain_thumbnails_when`) and `screens/installed.rs`: tracked `urgent` per URL in `ThumbCrew`. Visible images (`urgent = true`: active billboard slide, visible Browse cards, active Details gallery) still use immediate `file_fit_now` / `file_fit_from_bytes` (preserving 5.3x faster load), while off-screen prefetches (`urgent = false`: hidden billboard slides 1..4, off-screen shelves, background lists) stay lazy (`file_fit`, header-probed only, 0 decoded RGBA bytes until drawn).
    - Right-sized Locker `CARD_ART_H` from `540` to `432` (216 px at 1x, 270 px at 1.25x, 324 px at 1.5x, 432 px at 2x vs ~390 px actual drawn 3:4 card height at 2x: near-1:1 1.10x sharpness with zero upscaling and less shader downscale blur, cutting Locker pixel RAM and decode work by 36% vs 540) and `NAME_ART_W` from `420` to `280` (vs ~204 px drawn width at 2x).
  - **Milestone 4B (Cross-platform & Windows startup efficiency; platform independent + needs a Windows check)**:
    - `rust/crates/deadlock-core/src/discovery.rs`: eliminated all 4 per-call `Regex::new(...)` compilations (`parse_library_folders`, `game_info_status_of`, `read_addons_status`), removed an unnecessary `text.to_string()` clone in `game_info_status_of`, and collapsed two per-file `stat` calls (`is_file()` + `metadata()`) into one `entry.metadata()` in `read_addons_status`.
    - `rust/crates/desktop/src/data.rs`, `banner.rs`, `app.rs`, `main.rs`:
      - Reused `GameStatus.gameinfo` from startup `discovery::read_game_status(None)` directly via `banner::apply_status`, eliminating 2 redundant `gameinfo.gi` reads at launch (`banner::check_now` and startup `banner::recheck`).
      - Spawned `data::prefetch_game_status()` on a background thread in `main.rs` right after `Prefs::load()` + `apply_game_dir(&prefs)` (skipped when headless) so Windows Registry, fixed-drive, VDF, `gameinfo.gi`, and `addons/` reads run in parallel with `hardware::begin`, `glass::launch`, `App::new`, tray, and single-instance setup while still completing before frame 1 (zero 48 pt banner layout shift).
      - Deferred `load_cached_patches` and `read_watch_state()` out of `init_state` unless opening directly on `Updates` or `Patches`, loading them lazily on first navigation (`ensure_patches_loaded`).
  - Verification: `dah-desktop` unit tests (including `toast_tests`, `single_instance`, `updater`) pass; `deadlock-core` `discovery` tests pass; `cargo xwin check --release --target x86_64-pc-windows-msvc -p dah-desktop` passes cleanly.
- **Milestone 5 (Final release builds, full paired A/B, exact Windows `Sigil.exe` size, & final docs)**:
  - Final Windows `--release` `Sigil.exe` (`x86_64-pc-windows-msvc`, `+crt-static`, fat LTO, exact cross-build):
    - Total: `89,957,376 B (85.79 MiB)` -> **`80,470,528 B (76.74 MiB)` = `-9,486,848 B (-9.05 MiB, -10.55%)`** (platform independent).
    - `.text`: `65,680,918 B (62.64 MiB)` -> **`56,166,598 B (53.56 MiB)` = `-9,514,320 B (-9.07 MiB, -14.49%)`** (platform independent).
  - Final macOS `--release` `dah-desktop` (`aarch64-apple-darwin`, fat LTO):
    - Total: `75,806,272 B (72.29 MiB)` -> **`58,990,912 B (56.26 MiB)` = `-16,815,360 B (-16.04 MiB, -22.18%)`** (`__text` `-7.63 MiB / -17.58%`, `__LINKEDIT` `-8.28 MiB` from `strip = "symbols"`, which also shrinks Linux AppImage).
  - Final paired headless A/B (`scripts/perf/ab.py`, `startup-n=20`, `scene-n=5`, measured on macOS):
    - `browse-dashboard`: RSS `173.50 -> 167.52 MB` (**-5.80 MB, -3.4%**; a 24.0 MB swing from Milestone 4A's lazy off-screen fix), foot `-4.28 MB`, p95 `13.88 -> 13.46 ms` (**-3.0%**), inst `-1.3%`.
    - `locker`: p95 `11.91 -> 10.62 ms` (**-10.8%**), max `14.88 -> 13.50 ms` (**-9.3%**), mean `-1.5%`, RSS `+10.27 MB` (from preloading all 37 hero cards at crisp 432 px height vs blurry 316 px; in live usage cards decode lazily on demand).
    - All other 10 workloads (`startup`, `browse-fixture`, `stats-profile`, `installed`, `installed-stress`, `installed-list-stress`, `performance`, `servers`, `autoexec`, `crosshair`) have lower peak RSS (`-0.46 MB` to `-5.80 MB`) and hold or beat baseline frame times (`browse-fixture` first `-5.5%`, `crosshair` p95 `-5.7%`, `installed-stress` p95 `-2.6%`, `autoexec` max `-20.9%`).
  - `scripts/vendor-rune.sh`: verified all 23 Rune patches (`0001..0012`, `0020..0030`) apply cleanly from the pinned revision.
  - Recorded complete Round 2 results in `docs/runbooks/performance.md`.

## Tried and dropped

- **Full-frame Lanczos3 intermediate buffer (`h * dst_w * 16` B = 22 MiB on 4K)**: regressed `2k-webp -> 1280x720` by +19.6 ms (88.4 -> 108.0 ms) due to 22 MiB RAM bandwidth and 12x repeated sRGB LUT lookups. Replaced with streaming ring-buffer linear-light Catmull-Rom (~150 KiB in L2 cache, zero ringing halos, faster than Triangle on 4K JPEG).
- **Eager `file_fit_now` for all thumbnails + `CARD_ART_H = 540`**: initial Milestone 1 build regressed `browse-dashboard` RSS by +18.2 MB and `locker` footprint by +41.6 MB. Replaced in Milestone 4A with urgency-aware decoding (`urgent = true` eager, `urgent = false` lazy) and `CARD_ART_H = 432` / `NAME_ART_W = 280`.

## Doing right now

Complete. All milestones committed and verified.

## Next priorities (future rounds, owner decisions)

1. **Windows & Linux real-hardware verification**: measure Windows `ready_ms`, commit, VRAM, and visual sharpness at 100/125/150/200% DPI (GPU D3D12 and CPU-only) plus Linux AppImage size.
2. **Feature-gating Rune's `tooling` (~3.4 MiB) in shipped releases**: disabling `--snap`/`--tree`/`--script` only in packaging builds (keeping it on in dev/bench builds) is a product call.
3. **JPEG DCT-domain scaling (e.g., `libjpeg-turbo` / `zune-jpeg` IDCT 1/2, 1/4, 1/8)**: would further cut 4K billboard decode from ~164 ms to ~30-50 ms.
4. **D3D12 device release while minimized**: clear `IDCompositionVisual::SetContent(None)` before dropping surface on Windows (needs real Windows testing).
5. **PGO (Profile-Guided Optimization)** on Windows release builds.

## Windows / Linux checks needed

- Confirm Windows `Sigil.exe` launch `ready_ms`, private working set, commit size, and dedicated GPU memory on a Windows 10/11 PC with D3D12 (100%, 125%, 150%, 200% DPI scaling).
- Visually confirm image sharpness on Browse cards, Billboard, Details gallery, and Locker hero cards at 100%, 125%, 150%, and 200% Windows scaling (both GPU D3D12 and CPU-only mode).
- Confirm precompiled DXBC shaders remain valid (never modify `shader.wgsl`).
