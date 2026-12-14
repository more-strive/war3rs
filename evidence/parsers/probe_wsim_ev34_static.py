#!/usr/bin/env python3
"""WSIM-EV34 (R328) static zero-bridge + REA raw cross-verification probe.

Covers WSIM-W30 (R327) handoff items: EV33 leave-list (1) FUN_6f6cdfc0 dependency
family deep bodies {FUN_6f6e6090 field-display wrapper, FUN_6f6c62f0 id gate,
FUN_6f6cdb70 record-kind lookup, FUN_6f6cae10 canonical-name+suffix, FUN_6f6de410
slot number, FUN_6f6ce0c0 type-conversion dispatch} + metadata-DB singleton ctors
{FUN_6f6c05f0 CUpgradeMetaDB, FUN_6f6bf480 CAbilityMetaDB}, and leave-list (2)
FUN_6f6e1740 removal primitive (correcting the EV33-2 "equality short-circuit"
reading: the setter's equal branch REMOVES the redundant custom override).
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
SUMMARY_PATH = "evidence/summaries/wsim-ev34-20261214.txt"

RAW_FILES = {
    "a": "evidence/raw/out-20261214040140-ev34b-a-dep-family-1-o11y.json",
    "b": "evidence/raw/out-20261214040217-ev34b-b-dep-family-2-p8ct.json",
    "c": "evidence/raw/out-20261214040335-ev34b-c-meta-ctors-7x9o.json",
    "d": "evidence/raw/out-20261214040337-ev34b-d-eq-short-circuit-e6k7.json",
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

    def cstr(self, va, maxn=48):
        b = self.read(va, maxn)
        return b.split(b"\x00")[0].decode("ascii", "replace")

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
                    (e8 if op == 0xE9 and False else e8 if op == 0xE8 else e9).append(va)
        return e8, e9


def asm_lines(raw_path):
    out = []
    top = json.load(open(raw_path, encoding="utf-8"))
    for r in top["results"]:
        if r["call"]["tool"] != "procedure_assembly":
            continue
        nr = r["result"]["structuredContent"].get("normalized_result")
        if isinstance(nr, str):
            out.extend(l.strip() for l in nr.splitlines() if l.strip())
    return out


def run_probe():
    checks = []
    lines = ["WSIM-EV34 static probe (R328) — CCustomData base-read dependency family closure"]

    def check(name, cond, note):
        checks.append((name, bool(cond), note))
        lines.append(f"[{'PASS' if cond else 'FAIL'}] {name} :: {note}")

    pe = PE(DLL_PATH)
    lines.append(f"dll_sha256={pe.sha256}")
    check("C0_dll_hash", pe.sha256 == EXPECTED_DLL_SHA256, "Game.dll digest pinned")

    # C1 FUN_6f6e6090 (68B 1bb) — field display-name wrapper: vt+0x14(id,6,buf,0x400)
    # then FUN_6f6cc910(buf) text->id mapper, cookie check, stdcall ret 4.
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6E6090, 0x43)}
    check(
        "C1_6f6e6090_body",
        pe.read(0x6F6E6090, 9).hex() == "558bec81ec04040000"
        and ins.get(0x6F6E60B6) == ("call", "dword ptr [eax + 0x14]")
        and ins.get(0x6F6E60BF) == ("call", "0x6f6cc910")
        and ins.get(0x6F6E60C9) == ("call", "0x6f771125")
        and pe.read(0x6F6E60D1, 3) == bytes.fromhex("c20400"),
        "68B: vt+0x14(field,6,buf1024,0x400)->6f6cc910(buf)->cookie; stdcall ret 4",
    )

    # C2 FUN_6f6c62f0 (20B 3bb) — field-id valid gate: id<=0x49 ->
    # dword[0x6fa5124c + id*12] (12B-stride descriptor table, 0x4a entries); else -1.
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6C62F0, 0x14)}
    check(
        "C2_6f6c62f0_gate",
        pe.read(0x6F6C62F0, 3).hex() == "83f949"
        and ins.get(0x6F6C62F3) == ("ja", "0x6f6c6300")
        and ins.get(0x6F6C62F5) == ("lea", "eax, [ecx + ecx*2]")
        and ins.get(0x6F6C62F8) == ("mov", "eax, dword ptr [eax*4 + 0x6fa5124c]")
        and ins.get(0x6F6C62FF) == ("ret", "")
        and ins.get(0x6F6C6300) == ("or", "eax, 0xffffffff")
        and ins.get(0x6F6C6303) == ("ret", ""),
        "20B: CMP ECX,0x49 JA fail; LEA x3; MOV [0x6fa5124c+id*0xc]; OR EAX,-1 fail",
    )

    # C3 FUN_6f6cdb70 (99B 11bb) — record-kind lookup: 6f6cb3b0 table-type id ->
    # jump table 0x6f6cdbd4 {1..5 -> 6f706020, 6 -> 6f704510, 7 -> 6f7004d0,
    # 8 -> 6f700b90, 9 -> 6f702730, 10 -> 6f702ac0, 11 -> 6f7061b0};
    # unconditional *param_2 = dword[0x6fb6a2d8 + type*4]; stdcall ret 8.
    jt = list(struct.unpack_from("<11I", pe.read(0x6F6CDBD4, 44)))
    rec_tbl = list(struct.unpack_from("<12I", pe.read(0x6FB6A2D8, 48)))
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6CDB70, 0x63)}
    check(
        "C3_6f6cdb70_lookup",
        pe.read(0x6F6CDB70, 4).hex() == "558bec56"
        and ins.get(0x6F6CDB77) == ("call", "0x6f6cb3b0")
        and ins.get(0x6F6CDBC3) == ("mov", "ecx, dword ptr [esi*4 + 0x6fb6a2d8]")
        and pe.read(0x6F6CDBD0, 3) == bytes.fromhex("c20800")
        and jt == [0x6F6CDB8F] * 5 + [0x6F6CDB96, 0x6F6CDB9D, 0x6F6CDBA4, 0x6F6CDBAB, 0x6F6CDBB2, 0x6F6CDBB9]
        and rec_tbl == [0x0, 0x1, 0x0, 0x2, 0x3, 0x4, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
        "99B: type dispatch 7 getters (jumptable bytes) + *out=rec_tbl[type] {1:1,2:0,3:2,4:3,5:4}",
    )

    # C4 FUN_6f6cae10 (183B 10bb) — canonical name: 6f6caed0 display name; key[+0xc]
    # dim; type id != 0 -> clamp dim<=4 if arg4, vt+0x40 picks fmt %02d(1-based)/%d,
    # type==0 -> vt+0x3c gate + fixed %d with dim-1 (skip when dim<=1); snprintf into
    # 16B local via 6f1205d4 then append via 6f12063a; stdcall ret 0x10.
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6CAE10, 0xB7)}
    check(
        "C4_6f6cae10_canonical",
        pe.read(0x6F6CAE10, 6).hex() == "558bec83ec18"
        and ins.get(0x6F6CAE33) == ("call", "0x6f6caed0")
        and ins.get(0x6F6CAE44) == ("call", "0x6f6cb3b0")
        and ins.get(0x6F6CAE65) == ("call", "dword ptr [eax + 0x40]")
        and ins.get(0x6F6CAE81) == ("call", "dword ptr [eax + 0x3c]")
        and ins.get(0x6F6CAE6A) == ("mov", "ecx, 0x6f986298")
        and ins.get(0x6F6CAE6F) == ("mov", "edx, 0x6f952fb0")
        and ins.get(0x6F6CAE77) == ("push", "ecx")
        and ins.get(0x6F6CAE91) == ("push", "0x6f952fb0")
        and ins.get(0x6F6CAE9C) == ("call", "0x6f1205d4")
        and ins.get(0x6F6CAEAF) == ("call", "0x6f12063a")
        and pe.read(0x6F6CAEC4, 3) == bytes.fromhex("c21000")
        and pe.cstr(0x6F952FB0, 4) == "%d"
        and pe.cstr(0x6F986298, 6) == "%02d",
        "183B: display name + dec-index suffix; %02d when vt+0x40!=0 else %d; type==0: %d dim-1",
    )

    # C5 FUN_6f6de410 (62B 4bb) — slot number: vt+0x38 count>0 and vt+0x3c==0 ->
    # key[+0xc]-1 (0-based array slot); else FUN_6f6de450(key[4]) fallback.
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6DE410, 0x3E)}
    check(
        "C5_6f6de410_slot",
        ins.get(0x6F6DE41F) == ("call", "dword ptr [eax + 0x38]")
        and ins.get(0x6F6DE42D) == ("call", "dword ptr [eax + 0x3c]")
        and ins.get(0x6F6DE438) == ("dec", "eax")
        and ins.get(0x6F6DE443) == ("call", "0x6f6de450")
        and pe.read(0x6F6DE44B, 3) == bytes.fromhex("c20400"),
        "62B: vt+0x38 count, vt+0x3c array flag, slot=key[+0xc]-1; else 6f6de450(id)",
    )

    # C6 FUN_6f6ce0c0 (65B 3bb) — type conversion dispatch: holder [this+0x21c]
    # present -> thiscall 6f18aff0(EDX=desc; text,&out,slot) into local; absent ->
    # 6f701fb0(this=desc, EDX=text, stack slot); stdcall ret 0xc.
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6CE0C0, 0x41)}
    check(
        "C6_6f6ce0c0_convert",
        ins.get(0x6F6CE0C4) == ("mov", "ecx, dword ptr [ecx + 0x21c]")
        and ins.get(0x6F6CE0E2) == ("call", "0x6f18aff0")
        and ins.get(0x6F6CE0F6) == ("call", "0x6f701fb0")
        and pe.read(0x6F6CE0ED, 3) == bytes.fromhex("c20c00")
        and pe.read(0x6F6CE0FE, 3) == bytes.fromhex("c20c00"),
        "65B: [this+0x21c] holder gate -> 6f18aff0(record; text,&out,slot) | 6f701fb0(desc;EDX=text)",
    )

    # C7 FUN_6f6e1740 (397B 27bb) — removal primitive: 6f6cc790 table-1 (named
    # CWiauPropertyList::LookupPropId), miss 6f6cb5e0(id,1) table-2, 6f6cc580 field
    # index, 0x418B record shift (0x106 dwords), capacity shrink 6f6c6a90/6f6df9f0,
    # empty-entry compaction 6f6e33a0/6f6e3830, dirty [this+0x24]=1.
    body = pe.disasm(0x6F6E1740, 397 - 1)
    calls = {i.address: (i.mnemonic, i.op_str) for i in body}
    dirty = any(
        m == "mov" and ("0x24" in o) and o.split(",")[-1].strip() == "1"
        for m, o in calls.values()
    )
    check(
        "C7_6f6e1740_remove",
        pe.read(0x6F6E1740, 8).hex() == "558bec83ec185356"
        and calls.get(0x6F6E175B) == ("call", "0x6f6cc790")
        and calls.get(0x6F6E1774) == ("call", "0x6f6cb5e0")
        and calls.get(0x6F6E17A1) == ("call", "0x6f6cc580")
        and calls.get(0x6F6E181A) == ("call", "0x6f6c6a90")
        and calls.get(0x6F6E1843) == ("call", "0x6f6df9f0")
        and calls.get(0x6F6E1899) == ("call", "0x6f6e33a0")
        and calls.get(0x6F6E18B8) == ("call", "0x6f6e3830")
        and dirty,
        "397B: t1 lookup/t2 fallback/field idx + 0x418B shift + shrink + compact + dirty",
    )

    # C8 FUN_6f6e4700 (69B 5bb, zero-bridge re-disasm) — setter equal branch =
    # REMOVE override (correction of EV33-2 "equality short-circuit" reading).
    ins = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6E4700, 69)}
    check(
        "C8_6f6e4700_equal_branch_removes",
        ins.get(0x6F6E470C) == ("call", "0x6f6cdf50")
        and ins.get(0x6F6E4716) == ("cmp", "ebx, eax")
        and ins.get(0x6F6E471B) == ("call", "0x6f6e1740")
        and pe.read(0x6F6E4724, 3) == bytes.fromhex("c20800")
        and ins.get(0x6F6E472A) == ("call", "0x6f6d0090")
        and ins.get(0x6F6E4737) == ("mov", "dword ptr [esi + 0x24], 1"),
        "69B: read 6f6cdf50; equal -> CALL 6f6e1740 (remove) + ret 8; else 6f6d0090 write+dirty",
    )

    # C9 metadata DB twin ctors (118B body each, non-contiguous 121 span):
    # SEH frame + shared loader core 6f6bfd30(path, "ID\0\0INHERITS\0") + vftable
    # store + band-name pointer table loop with shared 6f6c5880 init.
    ins_u = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6C05F0, 0x79)}
    ins_a = {i.address: (i.mnemonic, i.op_str) for i in pe.disasm(0x6F6BF480, 0x79)}
    check(
        "C9_meta_db_ctors",
        ins_u.get(0x6F6C061A) == ("push", "0x6f95956c")
        and ins_u.get(0x6F6C061F) == ("push", "0x6fa53368")
        and ins_u.get(0x6F6C0624) == ("call", "0x6f6bfd30")
        and ins_u.get(0x6F6C0635) == ("mov", "dword ptr [edi], 0x6fa525e8")
        and ins_u.get(0x6F6C0646) == ("call", "0x6f6c5880")
        and ins_a.get(0x6F6BF4AA) == ("push", "0x6f95956c")
        and ins_a.get(0x6F6BF4AF) == ("push", "0x6fa53300")
        and ins_a.get(0x6F6BF4B4) == ("call", "0x6f6bfd30")
        and ins_a.get(0x6F6BF4C5) == ("mov", "dword ptr [edi], 0x6fa524b8")
        and ins_a.get(0x6F6BF4D6) == ("call", "0x6f6c5880"),
        "118B twins: 6f6bfd30(Units\\UpgradeMetaData|Units\\AbilityMetaData, ID/INHERITS) + vftable + 6f6c5880 bands",
    )

    # C10 data plane: path strings, loader-arg column pair, vtables (slot1..5
    # identical), band-name tables (Upgrade 4 / Ability 8), descriptor table
    # stride/window, record-kind table.
    up_bands = [struct.unpack_from("<I", pe.read(0x6FA511C8 + 4 * i, 4))[0] for i in range(4)]
    ab_bands = [struct.unpack_from("<I", pe.read(0x6FA510A0 + 4 * i, 4))[0] for i in range(8)]
    vt_u = list(struct.unpack_from("<6I", pe.read(0x6FA525E8, 24)))
    vt_a = list(struct.unpack_from("<6I", pe.read(0x6FA524B8, 24)))
    check(
        "C10_data_plane",
        pe.cstr(0x6FA53368, 22) == "Units\\UpgradeMetaData"
        and pe.cstr(0x6FA53300, 22) == "Units\\AbilityMetaData"
        and pe.read(0x6F95956C, 15) == b"ID\x00\x00INHERITS\x00\x00\x00"
        and vt_u[0] == 0x6F6C4BA0
        and vt_a[0] == 0x6F6C45B0
        and vt_u[1:6] == vt_a[1:6] == [0x6F6D0E60, 0x6F6CF340, 0x6F6CEB40, 0x6F6D1D80, 0x6F6D0D30]
        and [pe.cstr(b, 16) for b in up_bands] == ["repeat", "appendIndex", "effectType", "effectIndex"]
        and [pe.cstr(b, 16) for b in ab_bands]
        == ["repeat", "data", "useUnit", "useHero", "useItem", "useCreep", "useSpecific", "notSpecific"]
        and struct.unpack_from("<4I", pe.read(0x6FA5124C, 16)) == (0x0, 0xFFFFFFFF, 0x6FA51780, 0x1),
        "strings/ID-INHERITS pair/vtables slot0 differs slots1-5 equal/band names/desc table e0..3",
    )

    # C11 caller census for 6f6e1740: exactly the 5 REA-reported stations via E8,
    # no E9 thunk entries.
    e8, e9 = pe.scan_calls(0x6F6E1740)
    check(
        "C11_6f6e1740_callers",
        sorted(e8) == sorted([0x6F6E1631, 0x6F6E46A1, 0x6F6E471B, 0x6F6E47A6, 0x6F6E4886])
        and e9 == [],
        "E8 census == {6f6e1370,6f6e4660,6f6e4700,6f6e4750,6f6e4840} sites; E9 == 0",
    )

    # C12 REA raw cross-verification — specific asm lines must match zero-bridge
    # disasm provenance (job ev34b-a..d).
    ta, tb_, tc, td = (asm_lines(RAW_FILES[k]) for k in ("a", "b", "c", "d"))
    check(
        "C12_rea_raw_asm_lines",
        "0x6f6e60b6: CALL dword ptr [EAX + 0x14]" in ta
        and "0x6f6c62f8: MOV EAX, dword ptr [EAX*0x4 + 0x6fa5124c]" in ta
        and "0x6f6cdbc3: MOV ECX, dword ptr [ESI*0x4 + 0x6fb6a2d8]" in ta
        and "0x6f6cae6a: MOV ECX, 0x6f986298" in tb_
        and "0x6f6cae91: PUSH 0x6f952fb0" in tb_
        and "0x6f6de438: DEC EAX" in tb_
        and "0x6f6ce0c4: MOV ECX, dword ptr [ECX + 0x21c]" in tb_
        and "0x6f6c0635: MOV dword ptr [EDI], 0x6fa525e8" in tc
        and "0x6f6bf4c5: MOV dword ptr [EDI], 0x6fa524b8" in tc
        and "0x6f6e175b: CALL 0x6f6cc790" in td
        and "0x6f6e18b8: CALL 0x6f6e3830" in td,
        "REA raw asm lines match zero-bridge disasm (ev34b-a/b/c/d)",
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
