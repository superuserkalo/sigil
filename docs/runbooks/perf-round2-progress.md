# Performance and size pass (round 2, branch `neon/perf2`)

Status: in progress.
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

## Tried and dropped

- **Full-frame Lanczos3 intermediate buffer (`h * dst_w * 16` B = 22 MiB on 4K)**: regressed `2k-webp -> 1280x720` by +19.6 ms (88.4 -> 108.0 ms) due to 22 MiB RAM bandwidth and 12x repeated sRGB LUT lookups. Replaced with streaming ring-buffer linear-light Catmull-Rom (~150 KiB in L2 cache, zero ringing halos, faster than Triangle on 4K JPEG).

## Doing right now

Milestone 3: Dramatic binary size leap (platform independent, targeting -15 to -30 MiB on Windows `Sigil.exe`):
- **In-progress `RuntimeCore` extraction saved at `scripts/patches/rune/wip-runtime-core.diff`** (75 files under `vendor/rune/crates/rune/src/`, snapshot base in `.scratch/perf/rune-orig-0030/`):
  - Split `Runtime<S>` into 9 `S`-dependent fields + `pub(crate) core: RuntimeCore` with `Deref<Target = RuntimeCore>` and `DerefMut` (preserving all external `pub` field and method APIs unchanged).
  - Moved the hot per-frame and per-commit non-`S` passes onto `impl RuntimeCore` so they compile once inside crate `rune` at `opt-level = 3`: `commit/apply.rs` (141 KiB), `paint/build.rs` (`build_with`, 131 KiB), `paint/content.rs` (67 KiB), `paint/keep.rs`, `paint/cache_layer.rs`, `paint/tracks.rs`, `paint/grid.rs`, `paint/exit_mask.rs`, `paint/text_flights.rs`, `commit/memo_reuse.rs`, `commit/prune.rs`, `motion/tracks.rs` (`step_growth`/`step_scroll`), `motion/live_latch.rs` (`latch_live`), `motion/flights.rs`, `motion/unseen_presence.rs`, `motion/loop_clock.rs`, `motion/props.rs`, `motion/growth_*`, `motion/fold_hold.rs`, `motion/content_slide.rs`, `motion/landing_hold.rs`, `scroll/bottom.rs` (read/slack helpers), `scroll/sticky.rs` (layout helpers), `scroll/x.rs` (`step_scroll_x`), `scroll/touch.rs` (`step_touch_scroll`), `scroll/watch.rs`, `scroll/edge.rs`, `scroll/anchor.rs`, `anchor.rs`, `key_index.rs`, `input/hit.rs`, `input/hover.rs`, `input/help.rs`, `virtual/window.rs`, `virtual/row_reorder.rs`, `selection/links.rs` (read/paint helpers), `input/focus.rs` (read helpers), and `frame.rs` (`update_layer_paint_order`, clocks/wakes).
  - **Exact compile state**: 0 missing-method (`E0599`) or type errors; only **5 borrow-split errors across 3 lines** remain before `rune` compiles cleanly:
    1. `runtime/input/focus.rs:275` (`for n in &mut self.nodes` -> `&mut self.core.nodes`)
    2. `runtime/input/focus.rs:280` (`for (p, input) in &mut self.virtual_inputs` -> `&mut self.core.virtual_inputs`)
    3. `runtime/scroll/sticky.rs:617` (`for r in self.requests.reveals()` -> borrow `self.core.requests.reveals()` / `self.core.*` cleanly so `self.core.scrolls.get_mut` does not conflict)
  - **Immediate next steps to finish Milestone 3**:
    1. Fix those 3 lines so `rune` and `dah-desktop` compile cleanly; run `dah-desktop` tests and Windows `cargo xwin check --release`.
    2. Factor non-generic erased setters in `vendor/rune/crates/rune/src/el/handlers.rs` (1.56 MiB of monomorphized `__text` on macOS) + `layout_watch.rs` / `layout.rs` / `focus.rs` / `text.rs`.
    3. Convert `wip-runtime-core.diff` (plus `el/handlers` de-monomorphization) into numbered patch `scripts/patches/rune/0030-runtime-core-and-handlers.patch` (deleting `wip-runtime-core.diff`) and verify clean reproduction via `bash scripts/vendor-rune.sh`.
    4. Replace `zip` feature `deflate` with `deflate-flate2` across `desktop`, `deadlock-core`, and `dah-rs` (dropping `zopfli`).
    5. Switch `[profile.release]` in `rust/Cargo.toml` to `opt-level = "s"` (keeping hot `rune`, layout, text, image, GPU crates at `opt-level = 3`) + test `strip = "symbols"`, build BOTH macOS `--release` and Windows `--release` (`cargo xwin build --release`), and run full paired headless A/B (`scripts/perf/ab.py .scratch/perf/r2-base-release rust/target/release/dah-desktop all`) to prove big binary reduction with zero frame-time regression.

## Next priorities (in order)

1. **Finish Milestone 3 (Binary size leap)**: Fix the 3 borrow lines, de-monomorphize `el/handlers.rs`, drop `zopfli`, switch `dah-desktop` to `opt-level = "s"` + `strip = "symbols"`, verify tests + Windows check + full release A/B + Windows `.exe` size.
2. **Startup & page load efficiency (Milestone 4)**: Move synchronous game discovery / cached patches off critical `init_state` startup path (huge real Windows startup win where Registry + drive scans + VDF + `gameinfo.gi` currently block window creation), batch Locker art commits, audit Windows DirectWrite/Win32 and Linux code paths.
3. **Final verification (Milestone 5)**: Full `--release` paired A/B on macOS, full Windows `--release` exe size & check, full `cargo test -p deadlock-core -p dah-desktop`, and final update to `docs/runbooks/performance.md`.

## Windows / Linux checks needed

- Confirm Windows `Sigil.exe` launch `ready_ms`, private working set, commit size, and dedicated GPU memory on a Windows 10/11 PC with D3D12 (100%, 125%, 150%, 200% DPI scaling).
- Visually confirm image sharpness on Browse cards, Billboard, Details gallery, and Locker hero cards at 100%, 125%, 150%, and 200% Windows scaling (both GPU D3D12 and CPU-only mode).
- Confirm precompiled DXBC shaders remain valid (never modify `shader.wgsl`).
