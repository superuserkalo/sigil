//! Where Sigil's memory goes, for Settings > About: the Rust heap (counted by
//! `procwatch::alloc::Counting`, the global allocator), the decoded images the app holds, and
//! the whole process as the OS counts it (Task Manager's "Memory", Activity Monitor's).
//! The difference between the process and the heap is the graphics driver, the window's
//! buffers and system libraries.

use crate::app::State;

/// GPU texture bytes for thumbnail-sized pictures (Rune's atlas shelf pages, images up to 1024
/// pixels a side, every window together): Browse cards at 2x are about 0.25 MB each on the GPU,
/// so 32 MB holds several screens of them. Pages not drawn in the last few frames are freed,
/// least recently drawn first, while over it.
pub const THUMB_BUDGET: u64 = 32 << 20;
/// GPU texture bytes for all pictures: the thumbnails plus large ones (the billboard, a
/// gallery or lightbox picture, the Crosshair backdrop, Locker renders).
pub const IMAGE_BUDGET: u64 = 64 << 20;
/// The largest picture decoded at all, in pixels (4096 by 4096, 64 MB of RGBA while it is
/// scaled): GameBanana originals reach 7960 by 4412. A larger one shows its placeholder.
pub const MAX_DECODE_PIXELS: u64 = 4096 * 4096;

/// Sets Rune's image budgets and decode limit (`app::setup`).
pub fn configure_images() {
    rune::set_image_budget(THUMB_BUDGET, IMAGE_BUDGET);
    rune::set_max_decode_pixels(MAX_DECODE_PIXELS);
}

pub struct Reading {
    /// The process's private memory (Windows commit, macOS physical footprint): what it owes
    /// in RAM and pagefile, the number to compare.
    pub process: Option<u64>,
    /// Windows: the private working set, the number Task Manager's Memory column shows. It
    /// drops when Windows trims the process; commit doesn't.
    pub task_manager: Option<u64>,
    /// Live bytes the Rust allocator handed out.
    pub heap: Option<u64>,
    /// Windows: GPU memory this process uses, dedicated (on the card) and shared (system RAM
    /// the GPU maps), from DXGI. Not part of commit.
    pub gpu: Option<(u64, u64)>,
    /// Rune's pictures: decoded pixels on the CPU and atlas textures on the GPU.
    pub images: rune::ImageMemory,
    /// Pictures the app holds a handle on.
    pub handles: usize,
}

pub fn read(st: &State) -> Reading {
    let heap = procwatch::alloc::heap().map(|h| h.live.max(0) as u64);
    let (process, task_manager) = process_bytes();
    Reading { process, task_manager, heap, gpu: gpu_bytes(), images: rune::image_memory(), handles: st.thumbnails.len() }
}

/// GPU memory in use by this process on every adapter: (dedicated, shared), as Task Manager's
/// GPU columns count it (`IDXGIAdapter3::QueryVideoMemoryInfo`).
#[cfg(windows)]
fn gpu_bytes() -> Option<(u64, u64)> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL,
        DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter3, IDXGIFactory1,
    };
    use windows::core::Interface;
    // SAFETY: plain DXGI queries; every out pointer is a local of the right type.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let (mut local, mut shared) = (0u64, 0u64);
        let mut index = 0;
        while let Ok(adapter) = factory.EnumAdapters1(index) {
            index += 1;
            let Ok(adapter) = adapter.cast::<IDXGIAdapter3>() else { continue };
            let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            if adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info).is_ok() {
                local += info.CurrentUsage;
            }
            let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            if adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut info).is_ok() {
                shared += info.CurrentUsage;
            }
        }
        Some((local, shared))
    }
}

#[cfg(not(windows))]
fn gpu_bytes() -> Option<(u64, u64)> {
    None
}

/// Rune's image figures on one line.
pub fn images_line(m: &rune::ImageMemory) -> String {
    format!(
        "decoded {} in {}; GPU atlas {} of {} ({} thumbnails of {}, {} large), {} pages; {} decodes, {} again after eviction",
        mb(m.decoded_bytes),
        m.decoded_images,
        mb(m.shelf_bytes + m.large_bytes),
        mb(m.total_budget),
        mb(m.shelf_bytes),
        mb(m.shelf_budget),
        mb(m.large_bytes),
        m.pages,
        m.decodes,
        m.reloads,
    )
}

/// The reserved size that makes a new GPU allocator report worth a log line.
const GPU_LOG_STEP: u64 = 16 << 20;
/// A changed report with no such step is logged at most this often.
const GPU_LOG_EVERY: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// What `log_gpu_allocator` last wrote: the report (as a hash), its reserved bytes and when.
#[derive(Debug, Default, Clone, Copy)]
pub struct GpuLogGate {
    hash: u64,
    reserved: Option<u64>,
    at: Option<std::time::Instant>,
}

impl GpuLogGate {
    /// True when a report with this hash and reserved size should be logged now: the first
    /// one, one whose reserved memory moved by `GPU_LOG_STEP` or more, or a changed one when
    /// the last line is `GPU_LOG_EVERY` old. Records the line when it says yes.
    fn admit(&mut self, hash: u64, reserved: Option<u64>, now: std::time::Instant) -> bool {
        if hash == self.hash && self.at.is_some() {
            return false;
        }
        let first = self.at.is_none();
        let stepped = match (self.reserved, reserved) {
            (Some(was), Some(now)) => was.abs_diff(now) >= GPU_LOG_STEP,
            (None, Some(_)) => true,
            _ => false,
        };
        let stale = self.at.is_some_and(|at| now.saturating_duration_since(at) >= GPU_LOG_EVERY);
        if !(first || stepped || stale) {
            return false;
        }
        *self = GpuLogGate { hash, reserved, at: Some(now) };
        true
    }
}

/// The reserved bytes in a report's first line (`... reserved 52.0 MB, used ...`).
fn reserved_bytes(report: &str) -> Option<u64> {
    let rest = report.lines().next()?.split("reserved ").nth(1)?;
    let mb: f64 = rest.split(" MB").next()?.trim().parse().ok()?;
    Some((mb * 1_048_576.0) as u64)
}

/// Logs Rune's GPU allocator report (debug level) when a window took a new one: Rune takes one
/// at its first picture upload, whenever it goes idle after drawing and when it goes out of
/// sight, which is many times a minute while scrolling. Only the first, a step of 16 MB in
/// reserved memory, or a change after 10 minutes reaches the log, so the lines a player sends
/// keep room for everything else; the newest report always sits in Settings' memory report
/// (`report`). D3D12 and Vulkan only; Metal has none.
pub fn log_gpu_allocator(gate: &mut GpuLogGate) {
    let Some(report) = rune::gpu_allocator_report() else { return };
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    report.hash(&mut hasher);
    if gate.admit(hasher.finish(), reserved_bytes(&report), std::time::Instant::now()) {
        crate::screens::settings::log::debug(report);
    }
}

/// Committed private memory and the private working set.
#[cfg(windows)]
fn process_bytes() -> (Option<u64>, Option<u64>) {
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut counters: PROCESS_MEMORY_COUNTERS_EX2 = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
    counters.cb = size;
    // SAFETY: the pseudo handle needs no closing; `counters` is `size` bytes.
    let ok = unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(),
            size,
        )
    };
    if ok == 0 {
        return (None, None);
    }
    (Some(counters.PrivateUsage as u64), Some(counters.PrivateWorkingSetSize as u64))
}

#[cfg(target_os = "macos")]
fn process_bytes() -> (Option<u64>, Option<u64>) {
    (procwatch::usage().footprint, None)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn process_bytes() -> (Option<u64>, Option<u64>) {
    (None, None)
}

/// A plain-text report for a bug report: the reading, and on Windows where the committed memory
/// sits (private allocations by size, mapped sections, and each DLL's writable pages), from a walk
/// of the address space with `VirtualQuery`. No paths beyond DLL names.
pub fn report(st: &State) -> String {
    let m = read(st);
    let opt = |b: Option<u64>| b.map_or_else(|| "-".to_string(), mb);
    let mut out = format!(
        "Sigil {} memory on {}\nCommitted private: {}\nGPU (dedicated, shared): {}\nTask Manager (private working set): {}\nApp heap: {}\nImages: {}; {} handles\n",
        crate::updater::VERSION,
        std::env::consts::OS,
        opt(m.process),
        m.gpu.map_or_else(|| "-".to_string(), |(local, shared)| format!("{}, {}", mb(local), mb(shared))),
        opt(m.task_manager),
        opt(m.heap),
        images_line(&m.images),
        m.handles,
    );
    out.push_str(&regions());
    if let Some(gpu) = rune::gpu_allocator_report() {
        out.push_str(&gpu);
        out.push('\n');
    }
    out
}

#[cfg(windows)]
fn regions() -> String {
    use std::collections::HashMap;
    use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_IMAGE, MEM_MAPPED, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery,
    };
    let mut private: HashMap<usize, u64> = HashMap::new();
    let mut mapped = 0u64;
    let mut image: HashMap<usize, u64> = HashMap::new();
    let mut at = 0usize;
    loop {
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `info` is a MEMORY_BASIC_INFORMATION; any address is valid to query.
        let n = unsafe {
            VirtualQuery(at as *const _, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>())
        };
        if n == 0 || info.RegionSize == 0 {
            break;
        }
        if info.State == MEM_COMMIT {
            let size = info.RegionSize as u64;
            let writable = matches!(
                info.Protect & 0xff,
                PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
            );
            match info.Type {
                MEM_PRIVATE => *private.entry(info.AllocationBase as usize).or_default() += size,
                MEM_MAPPED => mapped += size,
                MEM_IMAGE if writable => *image.entry(info.AllocationBase as usize).or_default() += size,
                _ => {}
            }
        }
        let Some(next) = (info.BaseAddress as usize).checked_add(info.RegionSize) else { break };
        at = next;
    }
    let total_private: u64 = private.values().sum();
    let mut big: Vec<u64> = private.values().copied().filter(|&b| b >= 1 << 20).collect();
    big.sort_unstable_by(|a, b| b.cmp(a));
    let mut out = format!(
        "Private commit: {} in {} allocations; mapped: {}\nLargest private allocations: {}\n",
        mb(total_private),
        private.len(),
        mb(mapped),
        big.iter().take(16).map(|&b| mb(b)).collect::<Vec<_>>().join(", "),
    );
    let mut dlls: Vec<(String, u64)> = image
        .into_iter()
        .map(|(base, bytes)| {
            let mut name = [0u16; 260];
            // SAFETY: `base` is a loaded module's base address; `name` holds 260 wide chars.
            let len = unsafe { GetModuleFileNameW(base as _, name.as_mut_ptr(), name.len() as u32) };
            let path = String::from_utf16_lossy(&name[..len as usize]);
            let file = path.rsplit(['\\', '/']).next().unwrap_or("?").to_string();
            (file, bytes)
        })
        .collect();
    dlls.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    out.push_str("Writable DLL pages: ");
    out.push_str(
        &dlls.iter().take(10).map(|(n, b)| format!("{n} {}", mb(*b))).collect::<Vec<_>>().join(", "),
    );
    out.push('\n');
    out
}

#[cfg(not(windows))]
fn regions() -> String {
    String::new()
}

/// "12.3 MB".
pub fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

#[cfg(test)]
mod gpu_log_tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn the_gpu_report_is_logged_once_then_on_a_step_or_every_ten_minutes() {
        let mut gate = GpuLogGate::default();
        let t0 = Instant::now();
        let mb = |n: u64| Some(n << 20);
        assert!(gate.admit(1, mb(40), t0), "the first report is logged");
        assert!(!gate.admit(1, mb(40), t0 + Duration::from_secs(3600)), "the same report never again");
        // Idle, out of sight, idle again: small moves stay out of the log.
        for (i, reserved) in [44, 38, 50, 41].into_iter().enumerate() {
            assert!(!gate.admit(2 + i as u64, mb(reserved), t0 + Duration::from_secs(10 * i as u64 + 1)));
        }
        assert!(gate.admit(9, mb(56), t0 + Duration::from_secs(60)), "a 16 MB step is logged");
        assert!(!gate.admit(10, mb(60), t0 + Duration::from_secs(120)));
        assert!(gate.admit(11, mb(60), t0 + Duration::from_secs(60 + 600)), "a change after ten minutes");
    }

    #[test]
    fn the_reserved_size_is_read_from_the_first_line() {
        let report = "gpu allocator at idle: reserved 52.5 MB, used 30.0 MB, 4 blocks, 9 allocations\nblocks: [16.0 MB with 3.0 MB in 2]";
        assert_eq!(reserved_bytes(report), Some((52.5 * 1_048_576.0) as u64));
        assert_eq!(reserved_bytes("nothing"), None);
    }

    #[test]
    fn glyph_atlas_cpu_buffer_grows_lazily_on_browse_dashboard() {
        let mut st = State::default();
        crate::screens::browse::scene_dashboard(&mut st);
        let env = rune::Env { scale: 2.0, ..rune::Env::default() };
        let mut rt = rune::Runtime::new(st, crate::app::view, (1360.0, 860.0), env);
        rt.frame(0.0);
        let bytes = rt.text.atlas.data.len();
        eprintln!("browse-dashboard 2x glyph atlas CPU bytes: {bytes} (was 4194304)");
        assert!(bytes > 0, "first frame must rasterize glyphs");
        assert!(
            bytes <= 1024 * 1024,
            "expected lazy glyph atlas <= 1 MiB on Browse, got {bytes} B"
        );
    }
}
