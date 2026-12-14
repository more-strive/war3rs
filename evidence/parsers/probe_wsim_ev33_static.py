#!/usr/bin/env python3
"""WSIM-EV33 (R326) static zero-bridge + REA raw cross-verification probe.

Covers WSIM-W29 (R325) handoff item (1) for docs/evidence/e0340.md (Suppl 23):
FUN_6f6cdf50 miss-fallback body, FUN_6f6d0090 custom-record lookup core,
FUN_6f6e4700 setter, FUN_6f6cdfc0 base-read tail, CCustom{Upgrade,Ability,Unit}Data
vftables (numeric addresses via factory asm + jump table bytes), vt+0x4 twin bodies
with runtime field constants (DAT_6fbed3cc='alev' LSB-form / DAT_6fbed3d0='glvl'
LSB-form via .rdata-table dynamic-init writers), vt+0x18 type-id getters, and
vt+0x8 E9-thunk -> lazy WEUtilities singleton accessors.
Read-only against testdata/WarcraftIIIFrozenThrone/Game.dll and evidence/raw/*.json.
"""
import argparse
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.abspath(".local/pylib"))
import capstone

DLL_PATH = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECTED_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/wsim-ev33-20261214.txt"

RAW_FILES = {
    "a": ("evidence/jobs/ev33-a-cdf50-d0090-vtab.json", "evidence/raw/out-20261214020946-ev33-a-cdf50-d0090-vtab-5j0a.json"),
    "b": ("evidence/jobs/ev33-b-vtab-read-cdfc0.json", "evidence/raw/out-20261214021341-ev33-b-vtab-read-cdfc0-2e1i.json"),
    "c": ("evidence/jobs/ev33-c-slots.json", "evidence/raw/out-20261214021941-ev33-c-slots-iblf.json"),
    "d": ("evidence/jobs/ev33-d-field-consts-thunks.json", "evidence/raw/out-20261214022101-ev33-d-field-consts-thunks-tae2.json"),
    "e": ("evidence/jobs/ev33-e-vt8-bodies.json", "evidence/raw/out-20261214022627-ev33-e-vt8-bodies-qtiq.json"),
}


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        pe_off = struct.unpack_from("<I", self.data, 0x3C)[0]
        num_sec = struct.unpack_from("<H", self.data, pe_off + 6)[0]
        opt_sz = struct.unpack_from("<H", self.data, pe_off + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        self.secs = []
        for i in range(num_sec):
            o = sec_off + i * 40
            name = self.data[o : o + 8].rstrip(b"\x00").decode("ascii", "replace")
            vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((name, self.image_base + vaddr, vsize, rptr, rsize))
        self.text = [s for s in self.secs if s[0] == ".text"][0]
        self.rdata = [s for s in self.secs if s[0] == ".rdata"][0]
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def va_to_off(self, va):
        for _, sv, vs, rp, rs in self.secs:
            if sv <= va < sv + max(vs, rs):
                off = rp + (va - sv)
                if off < rp + rs:
                    return off
        return None

    def read(self, va, n):
        off = self.va_to_off(va)
        assert off is not None, f"unmapped VA {hex(va)}"
        return self.data[off : off + n]

    def disasm(self, va, n):
        return list(self.md.disasm(self.read(va, n), va))

    def scan_calls(self, target_va):
        _, tv, _, trp, trs = self.text
        tb = self.data[trp : trp + trs]
        e8, e9 = [], []
        for pos in range(len(tb) - 5):
            op = tb[pos]
            if op in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", tb, pos + 1)[0]
                va = tv + pos
                if ((va + 5 + rel) & 0xFFFFFFFF) == target_va:
                    (e8 if op == 0xE8 else e9).append(va)
        return e8, e9

    def dword_refs_outside_text(self, target_va):
        tb = struct.pack("<I", target_va)
        _, tv, _, trp, trs = self.text
        tlo, thi = trp, trp + trs
        hits = []
        pos = 0
        while True:
            i = self.data.find(tb, pos)
            if i < 0:
                break
            pos = i + 1
            if not (tlo <= i < thi):
                hits.append(i)
        return hits


def body_ins(pe, va, size):
    return pe.disasm(va, size)


def run_probe():
    checks = []
    lines = ["WSIM-EV33 static probe (R326) — " "CCustomUpgradeData read-chain tail closure"]

    def check(name, cond, note):
        checks.append((name, bool(cond), note))
        lines.append(f"[{'PASS' if cond else 'FAIL'}] {name} :: {note}")

    pe = PE(DLL_PATH)
    lines.append(f"dll_sha256={pe.sha256}")
    check("C0_dll_hash", pe.sha256 == EXPECTED_DLL_SHA256, "Game.dll digest pinned")

    # C1 FUN_6f6cdf50 body (102B 4bb) — miss-fallback: parent-db door, 6f6ddd80 presence,
    # recursive 6f6d0260, else base-id remap + vt+0x8 singleton + 6f6cdfc0 tail.
    ins_cdf50 = pe.disasm(0x6F6CDF50, 0x66)
    calls = {i.address: (i.mnemonic, i.op_str) for i in ins_cdf50}
    check(
        "C1_6f6cdf50_body",
        pe.read(0x6F6CDF50, 7).hex() == "558bec83ec1456"
        and calls.get(0x6F6CDF67) == ("call", "0x6f6ddd80")
        and calls.get(0x6F6CDF74) == ("call", "0x6f6d0260")
        and calls.get(0x6F6CDF94) == ("call", "0x6f6cd480")
        and calls.get(0x6F6CDFA4) == ("call", "dword ptr [eax + 8]")
        and calls.get(0x6F6CDFA9) == ("call", "0x6f6cdfc0")
        and pe.read(0x6F6CDFB3, 3) == bytes.fromhex("c20400"),
        "102B: [+0x28] door->6f6ddd80(presence)->6f6d0260; else 6f6cd480 remap->vt+0x8->6f6cdfc0",
    )
    e8_cdf50, e9_cdf50 = pe.scan_calls(0x6F6CDF50)
    dw_cdf50 = pe.dword_refs_outside_text(0x6F6CDF50)
    check(
        "C2_6f6cdf50_caller_census",
        e8_cdf50 == [0x6F6D02A9, 0x6F6E470C] and len(e9_cdf50) == 0 and len(dw_cdf50) == 0,
        "E8=2 sites {0x6f6d02a9, 0x6f6e470c} == REA callers; E9=0; no vtable/data dword ref",
    )

    # C3 FUN_6f6e4700 setter (69B): read 6f6cdf50, equal-shortcut 6f6e1740, else
    # 6f6d0090(&key,1) create-slot write [+0x10] + dirty [+0x24]=1.
    ins_e4700 = pe.disasm(0x6F6E4700, 0x45)
    t_e4700 = {i.address: (i.mnemonic, i.op_str) for i in ins_e4700}
    check(
        "C3_6f6e4700_setter",
        t_e4700.get(0x6F6E470C) == ("call", "0x6f6cdf50")
        and t_e4700.get(0x6F6E471B) == ("call", "0x6f6e1740")
        and t_e4700.get(0x6F6E472A) == ("call", "0x6f6d0090")
        and t_e4700.get(0x6F6E4737) == ("mov", "dword ptr [esi + 0x24], 1"),
        "setter: 6f6cdf50 read->equal shortcut 6f6e1740; else record[+0x10]=p2, dirty [+0x24]=1",
    )

    # C4 FUN_6f6d0090 core (364B 19bb): 0x418 record stride, DAT_6fbb81d4 default,
    # return idx*0x418+[desc+0x10].
    ins_d0090 = pe.disasm(0x6F6D0090, 0x16C)
    t_d0090 = {i.address: (i.mnemonic, i.op_str) for i in ins_d0090}
    check(
        "C4_6f6d0090_core",
        t_d0090.get(0x6F6D019B) == ("mov", "ecx, dword ptr [0x6fbb81d4]")
        and t_d0090.get(0x6F6D01DB) == ("imul", "eax, eax, 0x418")
        and t_d0090.get(0x6F6D01E1) == ("pop", "edi")
        and t_d0090.get(0x6F6D01E2) == ("add", "eax, dword ptr [esi + 0x10]")
        and any(m == "mov" and o == "dword ptr [esi + 0x410], ecx" for _, (m, o) in t_d0090.items())
        and any(m == "push" and o == "0x418" for _, (m, o) in t_d0090.items()),
        "record 0x418B stride, [+0x410]=DAT_6fbb81d4, ret idx*0x418+[desc+0x10]",
    )

    # C5 vt+0x4 twins (56B each) with runtime field constants.
    ins_d7c0 = pe.disasm(0x6F6DD7C0, 0x38)
    t_d7c0 = {i.address: (i.mnemonic, i.op_str) for i in ins_d7c0}
    ins_d780 = pe.disasm(0x6F6DD780, 0x38)
    t_d780 = {i.address: (i.mnemonic, i.op_str) for i in ins_d780}
    check(
        "C5_vt4_twins_alev_glvl",
        pe.read(0x6F6DD7C6, 5).hex() == "a1d0d3be6f"
        and pe.read(0x6F6DD786, 5).hex() == "a1ccd3be6f"
        and t_d7c0.get(0x6F6DD7ED) == ("call", "0x6f6d0260")
        and t_d780.get(0x6F6DD7AD) == ("call", "0x6f6d0260"),
        "56B twins: key{id, DAT_6fbed3d0/0x6fbed3cc, 0,0,0} -> 6f6d0260 tail call",
    )

    # C6 type-id getters bytes.
    check(
        "C6_type_id_getters",
        pe.read(0x6F6962B0, 6).hex() == "b806000000c3"
        and pe.read(0x6F696250, 6).hex() == "b804000000c3"
        and pe.read(0x6F6962A0, 3).hex() == "33c0c3"
        and pe.read(0x6F696100, 5).hex() == "33c0c20400",
        "Upgrade MOV EAX,6;RET / Ability MOV EAX,4;RET / Unit XOR EAX,EAX(33-form);RET (+vt+0x4 RET 0x4 stub)",
    )

    # C7 factory jump table (7 dwords) maps case6->0x6f69575e (Upgrade vtable writer block).
    jt = [struct.unpack_from("<I", pe.read(0x6F695884 + 4 * k, 4), 0)[0] for k in range(7)]
    check(
        "C7_factory_jump_table",
        jt == [0x6F69562A, 0x6F695669, 0x6F6956A8, 0x6F6956E7, 0x6F695726, 0x6F695796, 0x6F69575E],
        "case0..6 -> blocks; case6=0x6f69575e writes CCustomUpgradeData::vftable",
    )

    # C8 factory vtable writes (7 blocks).
    blocks = {
        0x6F69565E: 0x6FA4DDEC, 0x6F69569D: 0x6FA4DE14, 0x6F6956DC: 0x6FA4DEC4,
        0x6F69571B: 0x6FA4DEEC, 0x6F695756: 0x6FA4DE44, 0x6F69578E: 0x6FA4DE9C,
        0x6F6957C6: 0x6FA4DE6C,
    }
    ok8 = True
    for va, vt in blocks.items():
        ins = pe.disasm(va, 6)
        if not (ins and ins[0].mnemonic == "mov" and ins[0].op_str == f"dword ptr [esi], {hex(vt)}"):
            ok8 = False
    check("C8_factory_vtable_writes", ok8, "7 writes: Unit/Item/Destr/Doodad/Ability/Buff/Upgrade vftables")

    # C9 vtable slot dwords (three tables, 10 slots each).
    def dwords(va, n):
        return [struct.unpack_from("<I", pe.read(va + 4 * k, 4), 0)[0] for k in range(n)]

    vt_ability = dwords(0x6FA4DE44, 10)
    vt_upgrade = dwords(0x6FA4DE9C, 10)
    vt_unit = dwords(0x6FA4DDEC, 10)
    check(
        "C9_vtable_slot_dwords",
        vt_upgrade == [0x6F688130, 0x6F6DD7C0, 0x6F695CC0, 0x6F6961B0, 0x6F68C980, 0x6F699560, 0x6F6962B0, 0x6F696320, 0x6F696310, 0x6FAC738C]
        and vt_ability == [0x6F687FE0, 0x6F6DD780, 0x6F695C60, 0x6F696150, 0x6F68C920, 0x6F699540, 0x6F696250, 0x6F6DDF10, 0x6F696310, 0x6FAC72F4]
        and vt_unit == [0x6F688100, 0x6F696100, 0x6F695CB0, 0x6F6961A0, 0x6F68C970, 0x6F699550, 0x6F6962A0, 0x6F696320, 0x6F696310, 0x6FAC71DC],
        "vt+0x4: Upg 6f6dd7c0/Abl 6f6dd780/Unit 6f696100 stub; vt+0x8 thunks; vt+0x18 id getters",
    )

    # C10 vt+0x8 E9 thunks -> lazy singleton accessors.
    b1 = pe.read(0x6F695CC0, 5)
    b2 = pe.read(0x6F695C60, 5)
    t1 = 0x6F695CC5 + struct.unpack_from("<i", b1, 1)[0]
    t2 = 0x6F695C65 + struct.unpack_from("<i", b2, 1)[0]
    check(
        "C10_vt8_thunks",
        b1.hex() == "e90b060700" and t1 == 0x6F7062D0
        and b2.hex() == "e9fba80600" and t2 == 0x6F700560,
        "Upgrade vt+0x8 0x6f695cc0->0x6f7062d0; Ability vt+0x8 0x6f695c60->0x6f700560 (E9 thunks)",
    )

    # C11 lazy singleton accessors (133B each, WEUtilities.cpp 0x224 alloc).
    ins_62d0 = pe.disasm(0x6F7062D0, 0x85)
    t_62d0 = {i.address: (i.mnemonic, i.op_str) for i in ins_62d0}
    ins_0560 = pe.disasm(0x6F700560, 0x85)
    t_0560 = {i.address: (i.mnemonic, i.op_str) for i in ins_0560}
    check(
        "C11_singleton_accessors",
        t_62d0.get(0x6F7062F5) == ("mov", "eax, dword ptr [0x6fbed4bc]")
        and t_62d0.get(0x6F706326) == ("call", "0x6f6c05f0")
        and t_62d0.get(0x6F7062FF) == ("push", "0xd6e")
        and t_62d0.get(0x6F706304) == ("push", "0x6fa57448")
        and t_62d0.get(0x6F706309) == ("push", "0x224")
        and t_0560.get(0x6F700585) == ("mov", "eax, dword ptr [0x6fbed4b4]")
        and t_0560.get(0x6F7005B6) == ("call", "0x6f6bf480")
        and t_0560.get(0x6F70058F) == ("push", "0xd6c"),
        "lazy singletons: Upg DAT_6fbed4bc ctor 6f6c05f0 / Abl DAT_6fbed4b4 ctor 6f6bf480, Ordinal_401(0x224, WEUtilities.cpp)",
    )

    # C12 dynamic-init writers (43B straight-line 4CC byte rotations).
    ins_w1 = pe.disasm(0x6F017800, 0x2B)
    t_w1 = {i.address: (i.mnemonic, i.op_str) for i in ins_w1}
    ins_w2 = pe.disasm(0x6F017A00, 0x2B)
    t_w2 = {i.address: (i.mnemonic, i.op_str) for i in ins_w2}
    check(
        "C12_init_writers",
        t_w1.get(0x6F017804) == ("mov", "dword ptr [ebp - 4], 0x616c6576")
        and t_w1.get(0x6F017822) == ("mov", "dword ptr [0x6fbed3cc], eax")
        and t_w1.get(0x6F01782A) == ("ret", "")
        and t_w2.get(0x6F017A04) == ("mov", "dword ptr [ebp - 4], 0x676c766c")
        and t_w2.get(0x6F017A22) == ("mov", "dword ptr [0x6fbed3d0], eax")
        and t_w2.get(0x6F017A2A) == ("ret", ""),
        "FUN_6f017800: 'alev'(MSB 0x616c6576) rotate -> DAT_6fbed3cc=0x76656c61; FUN_6f017a00: 'glvl'(0x676c766c) -> DAT_6fbed3d0=0x6c766c67",
    )

    # C13 init table slots in .rdata.
    check(
        "C13_init_table_slots",
        dwords(0x6F950808, 2) == [0x6F017800, 0x6F017A00],
        ".rdata 0x6f950808/0x6f95080c adjacent dynamic-init fnptr slots",
    )

    # C14 census negatives: no direct .text calls into the two init writers.
    w1e8, w1e9 = pe.scan_calls(0x6F017800)
    w2e8, w2e9 = pe.scan_calls(0x6F017A00)
    check(
        "C14_writer_census_negative",
        len(w1e8) == 0 and len(w1e9) == 0 and len(w2e8) == 0 and len(w2e9) == 0,
        "E8/E9 census 0/0/0/0; sole refs are the two .rdata slots (load-time dynamic init)",
    )

    # C15 REA raw cross-verification: pinned asm lines exist in the REA evidence.
    def raw_text(path):
        d = json.load(open(path, encoding="utf-8"))
        out = []
        for r in d["results"]:
            sc = r.get("result", {}).get("structuredContent", {})
            nr = sc.get("normalized_result")
            if isinstance(nr, str):
                out.append(nr)
        return "\n".join(out)

    ta = raw_text(RAW_FILES["a"][1])
    tc = raw_text(RAW_FILES["c"][1])
    te = raw_text(RAW_FILES["e"][1])
    check(
        "C15_raw_cross",
        "0x6f6cdf67: CALL 0x6f6ddd80" in ta
        and "0x6f6cdf74: CALL 0x6f6d0260" in ta
        and "0x6f6dd7c6: MOV EAX, [0x6fbed3d0]" in tc
        and "0x6f6dd786: MOV EAX, [0x6fbed3cc]" in tc
        and "0x6f6962b0: MOV EAX, 0x6" in tc
        and "0x6f696250: MOV EAX, 0x4" in tc
        and "0x6f7062f5: MOV EAX, [0x6fbed4bc]" in te
        and "0x6f700585: MOV EAX, [0x6fbed4b4]" in te,
        "REA raw asm lines match zero-bridge disasm (ev33-a/c/e)",
    )

    passed = sum(1 for _, c, _ in checks if c)
    total = len(checks)
    lines.append("")
    lines.append(f"SUMMARY: {passed}/{total} PASS")
    return "\n".join(lines) + "\n", passed == total, passed, total


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    text, ok, passed, total = run_probe()
    data = text.encode("utf-8")
    digest = hashlib.sha256(data).hexdigest()
    print(f"PROBE: {passed}/{total} PASS sha256={digest}")
    if not ok:
        for line in text.splitlines():
            if line.startswith("[FAIL]"):
                print(line)
        sys.exit(1)
    if args.write:
        with open(SUMMARY_PATH, "wb") as f:
            f.write(data)
        print(f"WROTE {SUMMARY_PATH} ({len(data)} bytes)")
    if args.check:
        disk = open(SUMMARY_PATH, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        if disk != data:
            print(f"CHECK MISMATCH: disk={disk_sha} vs live={digest}")
            sys.exit(2)
        print(f"CHECK OK: {SUMMARY_PATH} sha256={disk_sha}")


if __name__ == "__main__":
    main()
