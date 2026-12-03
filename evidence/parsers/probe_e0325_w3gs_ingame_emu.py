#!/usr/bin/env python3
"""E-0325 Supplement 2: uc_emu32 real-byte equivalence probes for the W3GS in-game protocol.

Runs real Game.dll bytes (sha256 e04d1716...0c3a) on Unicorn x86-32 (uc_emu32 rig):

E1. CRC-32 kernel 0x6f841200 (whole function, pure compute) against an independent
    Python IEEE 802.3 reference model on 4 vectors (incl. b"123456789" -> 0xCBF43926);
E2. Turn-broadcaster gap/op window 0x6f874ab6..0x6f874b18 (real instruction stream):
    op stays 0x48 while the pending queue node [+4] > 0, flips to 0x0C otherwise;
    gap = max(1, now - [+0x1ac]) capped at [0x6fbf1558] << 2 (latency*4);
E3. MAPSIZE progress formula window 0x6f872933..0x6f872961 (real instruction stream):
    state 0 -> 0xFF, state 5 -> 0xFE, else (state*100/total) truncated, previous byte
    kept unchanged when equal, and [ebp+0x10] flag = changed;
E4. Client batch-wait formula window 0x6f85c2f6..0x6f85c326 (real instruction stream):
    wait_ms = max(200, (n*1000 * 0xd1b71759 mod 2^64) >> 42);
E5. C->H 0x26 total-length window 0x6f8639e0..0x6f863a12 (real instruction stream):
    total_len = 6 + to_count + payload_len (u16 truncated).
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.join(".local", "pylib"))

import unicorn as uc
import unicorn.x86_const as xc

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXPECTED_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

STACK = 0x00200000
SCRATCH = 0x00300000


def crc32_ref(data: bytes) -> int:
    """Independent IEEE 802.3 CRC-32 reference (bitwise, table-free)."""
    crc = 0xFFFFFFFF
    for b in data:
        crc ^= b
        for _ in range(8):
            crc = (crc >> 1) ^ (0xEDB88320 if crc & 1 else 0)
    return crc ^ 0xFFFFFFFF


class Rig:
    """Game.dll image mapped at preferred base 0x6f000000 + scratch stack."""

    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        num_sec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        size_of_image = struct.unpack_from("<I", self.data, pe_off + 24 + 56)[0]
        self.mu = uc.Uc(uc.UC_ARCH_X86, uc.UC_MODE_32)
        self.mu.mem_map(self.image_base, (size_of_image + 0xFFF) & ~0xFFF)
        # section raw data -> mapped VAs
        for i in range(num_sec):
            off = pe_off + 24 + opt_sz + i * 40
            vsz, va, rsz, ra = struct.unpack_from("<IIII", self.data, off + 8)
            if rsz:
                self.mu.mem_write(self.image_base + va, self.data[ra : ra + rsz])
        self.mu.mem_map(STACK, 0x10000)
        self.mu.mem_map(SCRATCH, 0x10000)

    def w32(self, va, val):
        self.mu.mem_write(va, struct.pack("<I", val & 0xFFFFFFFF))

    def r32(self, va):
        return struct.unpack("<I", self.mu.mem_read(va, 4))[0]

    def run_window(self, begin, until, regs, mem_writes, timeout=0, count=0):
        """Run a real-instruction window; returns {reg: value} after the run."""
        for va, val in mem_writes:
            self.w32(va, val)
        for name, val in regs.items():
            self.mu.reg_write(getattr(xc, f"UC_X86_REG_{name}"), val)
        self.mu.emu_start(begin, until, timeout=timeout, count=count)
        return {
            name: self.mu.reg_read(getattr(xc, f"UC_X86_REG_{name}"))
            for name in ("EAX", "ECX", "EDX", "EBX", "ESP", "EBP", "ESI", "EDI")
        }


def main():
    checks = []

    def check(cid, ok, detail):
        checks.append((cid, ok, detail))

    rig = Rig(GAME_DLL)
    check("H0-game-dll-sha256", rig.sha == EXPECTED_SHA256, f"sha256={rig.sha}")

    # ---- E1: CRC-32 kernel vs reference model ----
    vectors = [
        b"123456789",
        b"W3GS-in-game",
        bytes(range(32)),
        bytes([0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02, 0x03, 0x04, 0x05]),
    ]
    buf_va = SCRATCH + 0x100
    ok_all = True
    details = []
    for vec in vectors:
        rig.mu.mem_write(buf_va, vec)
        got = rig.run_window(
            0x6F841200, 0x6F841246,
            regs={"ECX": buf_va, "EDX": len(vec), "ESP": STACK + 0x8000, "EBP": STACK + 0x9000},
            mem_writes=[],
        )["EAX"] & 0xFFFFFFFF
        ref = crc32_ref(vec)
        ok_all = ok_all and (got == ref)
        details.append(f"{vec[:8]!r}..:{got:#x}=={ref:#x}")
    check("E1-crc32-real-bytes-vs-reference", ok_all, f"4 vectors real 0x6f841200 == IEEE ref; " + ", ".join(details))

    # ---- E2: turn broadcaster op/gap window ----
    lat = 3  # [0x6fbf1558]
    base = SCRATCH + 0x400
    router = SCRATCH + 0x800
    queue = SCRATCH + 0xC00

    cases = [
        # (esi, queue_node_count [esi+4], now, last, exp_op, exp_gap)
        # gap is computed ONLY on the 0x0C (no pending node) branch; 0x48 broadcasts immediately
        (queue, 5, 10_000, 9_990, 0x48, 0),     # pending node -> op 0x48, gap 0
        (queue, 0, 10_000, 9_990, 0x0C, 10),    # empty -> op 0x0C, gap=max(1,delta)=10
        (0, 0, 10_000, 0, 0x0C, 3),             # last==0: sub skipped, EAX holds latency -> gap=latency
        (queue, 7, 10_000, 9_995, 0x48, 0),
        (0, 0, 10_000, 9_000, 0x0C, 12),        # delta 1000 capped at latency*4 = 12
        (0, 0, 10_000, 9_999, 0x0C, 1),         # delta 1 floor
    ]
    ok_all = True
    details = []
    for esi_va, cnt, now, last, exp_op, exp_gap in cases:
        rig.w32(router + 0x1AC, last)
        rig.w32(router + 0x1A4, 0)
        rig.w32(router + 0x1A8, 0)
        rig.w32(0x6FBF1558, lat)
        rig.w32(queue + 4, cnt)
        res = rig.run_window(
            0x6F874AB6, 0x6F874B18,
            regs={
                "ECX": 0, "ESI": esi_va, "EDI": now, "EBX": router,
                "ESP": STACK + 0x8000, "EBP": STACK + 0x9000,
            },
            mem_writes=[(STACK + 0x9000 - 0x20, 0)],
        )
        op = rig.r32(STACK + 0x9000 - 0x20) & 0xFF
        gap = res["EDI"] & 0xFFFFFFFF
        ok = op == exp_op and gap == exp_gap
        ok_all = ok_all and ok
        details.append(f"(esi={'q' if esi_va else '0'},n={cnt},now={now},last={last})->op={op:#x},gap={gap}")
    check("E2-turn-gap-op-window", ok_all, "6 cases real 0x6f874ab6 (gap only on 0x0C branch): " + "; ".join(details))

    # ---- E3: MAPSIZE progress formula window ----
    prog_cases = [
        # (state, offset(ECX), total(divisor), prev, exp_byte, exp_flag) — window has total==0 skip gate
        (0, 300, 1000, 7, 0xFF, 1),   # state 0 shortcut -> 0xFF (full)
        (5, 300, 1000, 7, 0xFE, 1),   # state 5 shortcut -> 0xFE
        (3, 300, 1000, 7, 30, 1),     # offset*100/total
        (3, 0, 1000, 7, 0, 1),
        (3, 0, 0, 7, 7, 0),           # total==0: formula skipped, byte+flag unchanged
        (3, 1000, 1000, 30, 100, 1),
        (2, 2, 3, 7, 66, 1),
    ]
    ok_all = True
    details = []
    for state, offset, total, prev, exp_byte, exp_flag in prog_cases:
        rec = SCRATCH + 0x1000  # [rec+0]=state_out [rec+4]=offset [rec+8]=prev byte
        rec2 = SCRATCH + 0x1200  # EBX slot record: [+0x110] = total size (divisor)
        rig.w32(rec, 0)
        rig.w32(rec + 4, 0)
        rig.w32(rec + 8, prev)
        rig.w32(rec2 + 0x110, total)
        rig.w32(STACK + 0x9000 + 0x10, 0)  # [ebp+0x10] change flag
        res = rig.run_window(
            0x6F872910, 0x6F872961,
            regs={
                "ECX": offset, "EDI": rec, "EBX": rec2,
                "ESP": STACK + 0x8000, "EBP": STACK + 0x9000,
            },
            mem_writes=[(STACK + 0x9000 - 0x14, state)],
        )
        got_byte = rig.r32(rec + 8) & 0xFF
        got_flag = rig.r32(STACK + 0x9000 + 0x10)
        got_state = rig.r32(rec) & 0xFF
        got_off = rig.r32(rec + 4)
        ok = got_byte == exp_byte and got_flag == exp_flag and got_state == state and got_off == offset
        ok_all = ok_all and ok
        details.append(f"(st={state},off={offset},tot={total},prev={prev})->byte={got_byte},flag={got_flag},st={got_state},off={got_off}")
    check("E3-mapsize-progress-window", ok_all, "7 cases real 0x6f872910: " + "; ".join(details))

    # ---- E4: client batch-wait formula window ----
    K = 0xD1B71759
    batch_cases = [0, 1, 64, 200, 1000, 2000, 0xFFFFFFFF]
    ok_all = True
    details = []
    for n in batch_cases:
        node = SCRATCH + 0x1400
        rig.w32(node + 0xC, n)
        res = rig.run_window(
            0x6F85C2F6, 0x6F85C326,
            regs={
                "EDI": node, "ESI": SCRATCH + 0x1800,
                "ESP": STACK + 0x8000, "EBP": STACK + 0x9000,
            },
            mem_writes=[(STACK + 0x9000 - 4, 2)],
        )
        got = res["EDX"] & 0xFFFFFFFF
        prod = (((n * 1000) & 0xFFFFFFFF) * K) % (1 << 64)
        exp = max(200, prod >> 42)
        ok = got == exp
        ok_all = ok_all and ok
        details.append(f"(n={n})->wait={got}(exp={exp})")
    check("E4-batch-wait-window", ok_all, "7 cases real 0x6f85c2f6: " + "; ".join(details))

    # ---- E5: C->H 0x26 total length window ----
    len_cases = [(0, 0), (1, 10), (3, 255), (12, 0x200), (16, 0x3FF)]
    ok_all = True
    details = []
    for count, plen in len_cases:
        res = rig.run_window(
            0x6F8639FA, 0x6F863A15,
            regs={
                "ECX": count, "EDI": plen, "ESI": 0,
                "ESP": STACK + 0x8000, "EBP": STACK + 0x9000,
            },
            mem_writes=[(STACK + 0x9000 - 0x40, 0), (STACK + 0x9000 - 0x3C, 0)],
        )
        got = res["ESI"] & 0xFFFF
        exp = (6 + count + plen) & 0xFFFF
        ok = got == exp
        ok_all = ok_all and ok
        details.append(f"(count={count},plen={plen})->len={got}")
    check("E5-send26-total-len-window", ok_all, "5 cases real 0x6f8639fa: " + "; ".join(details))

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines = [
        "E-0325 Supplement 2: uc_emu32 real-byte equivalence (CRC32 kernel + 4 asm windows)",
        f"Target: {GAME_DLL} sha256={rig.sha}",
        f"Assertions: {passed}/{total} PASS",
        "",
    ]
    for cid, ok, detail in checks:
        lines.append(f"[{'PASS' if ok else 'FAIL'}] {cid}: {detail}")
    out_text = "\n".join(lines) + "\n"
    out_path = os.path.join("evidence", "summaries", "e0325-w3gs-ingame-emu.txt")
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Summary written to {out_path} ({passed}/{total} PASS, sha256={out_sha})")
    if passed != total:
        for cid, ok, detail in checks:
            if not ok:
                print(f"FAIL {cid}: {detail}")
        sys.exit(1)


if __name__ == "__main__":
    main()
