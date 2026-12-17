#!/usr/bin/env python3
"""Inspect binary size breakdown for macOS Mach-O and Windows PE Sigil executables."""
import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path


def get_crate(sym):
    s = sym.lstrip("_")
    m = re.search(r"Cs[0-9A-Za-z]+_(\d+)", s)
    if m:
        pos = m.end()
        ln = int(m.group(1))
        return s[pos : pos + ln]
    if s.startswith("ZN"):
        m2 = re.match(r"ZN(\d+)", s)
        if m2:
            ln = int(m2.group(1))
            return s[m2.end() : m2.end() + ln]
    return "C/other"


def analyze_pe(path: Path):
    sz = path.stat().st_size
    print(f"PE Binary: {path}  ({sz:,} B / {sz/1048576:.2f} MiB)")
    for tool in ["llvm-objdump", "objdump"]:
        try:
            res = subprocess.run([tool, "-h", str(path)], capture_output=True, text=True)
            if res.returncode == 0:
                print(res.stdout)
                return
        except FileNotFoundError:
            pass
    # Minimal pure-Python PE section table parser as fallback
    data = path.read_bytes()
    pe_off = int.from_bytes(data[0x3C:0x40], "little")
    n_sec = int.from_bytes(data[pe_off + 6 : pe_off + 8], "little")
    opt_sz = int.from_bytes(data[pe_off + 20 : pe_off + 22], "little")
    sec_off = pe_off + 24 + opt_sz
    print(f"{'Section':10s} {'VirtSize':>12s} {'RawSize':>12s} {'MiB':>8s}")
    for i in range(n_sec):
        o = sec_off + i * 40
        name = data[o : o + 8].rstrip(b"\x00").decode("ascii", "replace")
        vsz = int.from_bytes(data[o + 8 : o + 12], "little")
        rsz = int.from_bytes(data[o + 16 : o + 20], "little")
        print(f"{name:10s} {vsz:12,d} {rsz:12,d} {rsz/1048576:8.2f}")


def analyze_macho(path: Path):
    sz = path.stat().st_size
    print(f"Mach-O Binary: {path}  ({sz:,} B / {sz/1048576:.2f} MiB)")
    s = subprocess.run(["/usr/bin/size", "-m", str(path)], capture_output=True, text=True)
    if s.returncode == 0:
        for line in s.stdout.splitlines()[:28]:
            print(" ", line)
    nm = subprocess.run(["nm", "-S", "--size-sort", str(path)], capture_output=True, text=True)
    if nm.returncode != 0:
        return
    by_text = defaultdict(int)
    by_ro = defaultdict(int)
    for line in nm.stdout.splitlines():
        parts = line.split()
        if len(parts) < 4:
            continue
        val = int(parts[1], 16)
        kind = parts[2]
        crate = get_crate(parts[3])
        if kind in ("t", "T"):
            by_text[crate] += val
        else:
            by_ro[crate] += val
    tot_t = sum(by_text.values()) or 1
    print("\nTop 20 crates (__text):")
    for c, v in sorted(by_text.items(), key=lambda x: -x[1])[:20]:
        print(f"  {v/1048576:7.2f} MiB ({v*100/tot_t:5.1f}%)  {c}")
    tot_r = sum(by_ro.values()) or 1
    print("\nTop 12 crates (ro/data):")
    for c, v in sorted(by_ro.items(), key=lambda x: -x[1])[:12]:
        print(f"  {v/1048576:7.2f} MiB ({v*100/tot_r:5.1f}%)  {c}")


def main():
    for arg in sys.argv[1:]:
        p = Path(arg)
        if not p.exists():
            print(f"Missing: {p}", file=sys.stderr)
            continue
        magic = p.read_bytes()[:2]
        if magic == b"MZ":
            analyze_pe(p)
        else:
            analyze_macho(p)
        print()


if __name__ == "__main__":
    main()
