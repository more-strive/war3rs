#!/usr/bin/env python3
"""Summarize archived E-0342 C/F startup observations without merging runs."""

import argparse
import gzip
import hashlib
import json
import struct
from pathlib import Path


EVIDENCE = Path(__file__).resolve().parents[1]
OUT = EVIDENCE / "summaries/e0342-local-start-runtime.txt"
CASES = (
    ("Booty Bay alias / menu Play", "e0342c-rt-menuplay-melee"),
    ("Booty Bay alias / -loadfile", "e0342c-rt-loadfile-melee"),
    ("DotA v6.83d / menu Play", "e0342c-rt-menuplay-dota"),
)


def read_capture(name):
    path = EVIDENCE / "experiments" / f"{name}.jsonl.gz"
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    with gzip.open(path, "rt", encoding="utf-8") as stream:
        rows = [json.loads(line) for line in stream if line.strip()]
    return f"{path.name} sha256={digest} rows={len(rows)}", rows


def phase_changes(rows):
    previous = None
    for row in rows:
        phase = (row["scr"], row["st278"])
        if phase != previous:
            yield row
            previous = phase


def session_samples(lines):
    for label, name in CASES:
        source, rows = read_capture(name)
        assert all(row["610"] == row["614"] == 0 for row in rows), label
        assert [row["st278"] for row in phase_changes(rows) if row["scr"] == 17] == [4], label
        playing = [row for row in rows if row["st278"] == 4]
        assert playing[-1]["1c70"] > playing[0]["1c70"], label
        if label.startswith("Booty Bay"):
            assert playing[0]["scr"] == 1, label

        lines.extend((label, f"  {source}", "  env+0x610=0 env+0x614=0 throughout"))
        for row in phase_changes(rows):
            lines.append(f"  t={row['t']:.4f}s screen={row['scr']} state={row['st278']} game_ms={row['1c70']}")
        last = playing[-1]
        lines.append(f"  last t={last['t']:.4f}s game_ms={last['1c70']}")
        for code in (0x10, 0x1B, 0x1C):
            hits = [row for row in rows if any(node[0] == code for node in row["q"] or [])]
            detail = ""
            if hits:
                row = hits[0]
                detail = f" first t={row['t']:.4f}s screen={row['scr']} state={row['st278']}"
            lines.append(f"  env queue type=0x{code:02x} samples={len(hits)}{detail}")
        lines.append("")


def event_samples(lines):
    for run in (1, 2):
        source, rows = read_capture(f"e0342u-rt-fast-1c-run{run}")
        create = next(row for row in rows if row["ev"] == "queue_head_positive" and row["type"] == 0x10)
        ready = next(row for row in rows if row["ev"] == "CAPTURE_1C_RESIDUE")
        started = next(row for row in rows if row["ev"] == "state" and row["st"] == 3)
        playing = next(row for row in rows if row["ev"] == "state" and row["st"] == 4)
        assert create["t"] < started["t"] < ready["t"] < playing["t"], run
        lines.extend((f"DotA v6.83d / menu Play + loading Space / run {run}", f"  {source}"))
        for label, row, expected_type, expected_size in (
            ("live queue head", create, 0x10, 127), ("pool residue", ready, 0x1C, 4),
        ):
            slot, tick, code, _, size, capacity = struct.unpack_from("<6I", bytes.fromhex(row["block"]), 0xC)
            assert (slot, code, size, capacity) == (0x18, expected_type, expected_size, 0x100), run
            assert (slot, tick, code, size, capacity) == tuple(row[key] for key in ("slot", "tick", "type", "len", "alloc")), run
            lines.append(f"  t={row['t']:.5f}s {label} slot=0x{slot:02x} type=0x{code:02x} tick={tick} len={size}")
        lines.append(f"  record state 3 observed t={started['t']:.5f}s; state 4 observed t={playing['t']:.5f}s")
        lines.append("")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = cli.parse_args()

    lines = ["# E-0342 L local startup observations from the archived C/F captures", ""]
    session_samples(lines)
    event_samples(lines)
    lines.append("Times are relative to each run. Queue misses are limited by polling. Residue payload bytes can be reused.")
    result = ("\n".join(lines) + "\n").encode("utf-8")
    if args.write:
        OUT.write_bytes(result)
    elif OUT.read_bytes() != result:
        cli.exit(1, "archived runtime summary differs\n")
    print(f"{'WROTE' if args.write else 'CHECK OK'} {OUT.name} sha256={hashlib.sha256(result).hexdigest()}")


if __name__ == "__main__":
    main()
