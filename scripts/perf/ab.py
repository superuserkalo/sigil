#!/usr/bin/env python3
"""Paired alternated headless A/B benchmark between two Sigil dah-desktop binaries.

Always runs headless (--tree /dev/null) so it never pops GUI windows on screen.
Use --live only when explicitly measuring live window ready_ms.
"""
import argparse
import json
import os
import re
import shutil
import statistics as st
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PERF_DIR = ROOT / ".scratch/perf"
WHEEL_SCRIPT = PERF_DIR / "wheel.json"
BENCH_DATA = PERF_DIR / "bench-data"

ALL_SCENES = [
    "browse-fixture",
    "browse-dashboard",
    "stats-profile",
    "locker",
    "installed",
    "installed-stress",
    "installed-list-stress",
    "performance",
    "servers",
    "autoexec",
    "crosshair",
]

FRAME_RE = re.compile(
    r"gpu init ([\d.]+) ms, first frame ([\d.]+) ms, frame cpu mean ([\d.]+) ms p50 ([\d.]+) p95 ([\d.]+) max ([\d.]+)"
)
RSS_RE = re.compile(r"(\d+)\s+maximum resident set size")
FOOT_RE = re.compile(r"(\d+)\s+peak memory footprint")
INST_RE = re.compile(r"(\d+)\s+instructions retired")


def make_env():
    BENCH_DATA.mkdir(parents=True, exist_ok=True)
    settings = BENCH_DATA / "settings.json"
    if not settings.exists():
        settings.write_text(json.dumps({"offline": True, "check_updates": False}))
    env = os.environ.copy()
    env["SIGIL_DATA_DIR"] = str(BENCH_DATA)
    return env


def ensure_wheel_script():
    if WHEEL_SCRIPT.exists():
        return WHEEL_SCRIPT
    PERF_DIR.mkdir(parents=True, exist_ok=True)
    events = [{"at_ms": i * 50, "wheel": [0.0, -120.0]} for i in range(60)]
    WHEEL_SCRIPT.write_text(json.dumps({"duration_ms": 4000, "events": events}))
    return WHEEL_SCRIPT


def run_startup(binp, env):
    t0 = time.perf_counter()
    p = subprocess.run(
        ["/usr/bin/time", "-l", binp, "--tree", "/dev/null", "--frames", "1"],
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    wall = (time.perf_counter() - t0) * 1000.0
    out = p.stdout + "\n" + p.stderr
    m = re.search(r"gpu init ([\d.]+) ms, first frame ([\d.]+) ms", out)
    r = RSS_RE.search(out)
    f = FOOT_RE.search(out)
    ins = INST_RE.search(out)
    return {
        "wall": wall,
        "gpu": float(m[1]) if m else 0.0,
        "first": float(m[2]) if m else 0.0,
        "rss": int(r[1]) / 1048576.0 if r else 0.0,
        "foot": int(f[1]) / 1048576.0 if f else 0.0,
        "inst": int(ins[1]) / 1e6 if ins else 0.0,
    }


def run_scene(binp, env, scene, script_path):
    p = subprocess.run(
        [
            "/usr/bin/time", "-l", binp,
            "--scene", scene, "--script", str(script_path),
            "--fps", "60", "--scale", "2", "--size", "1360x860", "--tree", "/dev/null",
        ],
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    out = p.stdout + "\n" + p.stderr
    m = FRAME_RE.search(out)
    r = RSS_RE.search(out)
    f = FOOT_RE.search(out)
    ins = INST_RE.search(out)
    fp = re.search(r"rune-frame-profile (\{.*\})", out)
    fp_data = json.loads(fp[1]) if fp else {}
    return {
        "first": float(m[2]),
        "mean": float(m[3]),
        "p50": float(m[4]),
        "p95": float(m[5]),
        "max": float(m[6]),
        "rss": int(r[1]) / 1048576.0,
        "foot": int(f[1]) / 1048576.0 if f else 0.0,
        "inst": int(ins[1]) / 1e6 if ins else 0.0,
        "upd": fp_data.get("update_ms", 0.0),
        "pnt": fp_data.get("paint_ms", 0.0),
        "cpu": fp_data.get("thread_cpu_ms", 0.0),
        "alloc": fp_data.get("allocations", 0.0),
    }


def fmt_pair(label, a_vals, b_vals, unit="", fmt=".2f"):
    am, bm = st.median(a_vals), st.median(b_vals)
    diffs = [b - a for a, b in zip(a_vals, b_vals)]
    dm = st.median(diffs)
    pct = (bm - am) * 100.0 / am if am else 0.0
    print(f"  {label:16s}: A={am:{fmt}}{unit}  B={bm:{fmt}}{unit}  delta={dm:+{fmt}}{unit} ({pct:+5.1f}%)")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("bin_a")
    ap.add_argument("bin_b")
    ap.add_argument("targets", nargs="*")
    ap.add_argument("--startup-n", type=int, default=int(os.environ.get("AB_STARTUP_N", "15")))
    ap.add_argument("--scene-n", type=int, default=int(os.environ.get("AB_SCENE_N", "5")))
    args = ap.parse_args()

    targets = args.targets or ["startup", "browse-dashboard", "locker", "stats-profile", "installed-stress", "crosshair"]
    if targets == ["all"]:
        targets = ["startup"] + ALL_SCENES

    env = make_env()
    script_path = ensure_wheel_script()
    sa, sb = os.path.getsize(args.bin_a), os.path.getsize(args.bin_b)
    print(f"Size: A={sa:,} B ({sa/1048576:.2f} MiB)  B={sb:,} B ({sb/1048576:.2f} MiB)  delta={sb-sa:+,} B ({(sb-sa)*100/sa:+.2f}%)")

    for t in targets:
        if t == "startup":
            run_startup(args.bin_a, env)
            run_startup(args.bin_b, env)
            a_list, b_list = [], []
            for i in range(args.startup_n):
                if i % 2 == 0:
                    a_list.append(run_startup(args.bin_a, env))
                    b_list.append(run_startup(args.bin_b, env))
                else:
                    b_list.append(run_startup(args.bin_b, env))
                    a_list.append(run_startup(args.bin_a, env))
            print(f"Startup headless (n={args.startup_n} paired):")
            for k, u in [("wall", "ms"), ("first", "ms"), ("rss", "MB"), ("foot", "MB"), ("inst", "M")]:
                fmt_pair(k, [x[k] for x in a_list], [x[k] for x in b_list], u)
        else:
            run_scene(args.bin_a, env, t, script_path)
            run_scene(args.bin_b, env, t, script_path)
            a_list, b_list = [], []
            for i in range(args.scene_n):
                if i % 2 == 0:
                    a_list.append(run_scene(args.bin_a, env, t, script_path))
                    b_list.append(run_scene(args.bin_b, env, t, script_path))
                else:
                    b_list.append(run_scene(args.bin_b, env, t, script_path))
                    a_list.append(run_scene(args.bin_a, env, t, script_path))
            print(f"Scene {t} (n={args.scene_n} paired):")
            keys = [("first", "ms"), ("mean", "ms"), ("p50", "ms"), ("p95", "ms"), ("max", "ms"), ("rss", "MB"), ("foot", "MB"), ("inst", "M")]
            if a_list[0]["cpu"] > 0:
                keys += [("upd", "ms"), ("pnt", "ms"), ("cpu", "ms"), ("alloc", "")]
            for k, u in keys:
                fmt_pair(k, [x[k] for x in a_list], [x[k] for x in b_list], u)


if __name__ == "__main__":
    main()
