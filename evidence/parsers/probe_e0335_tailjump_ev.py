# -*- coding: utf-8 -*-
'''BATTLE-TAILJUMP-EV 探针：E-0335 OVR340-EV 沿留②＝尾跳靶 0x6f65c480/0x6f6ba9a0 两体体级逐句（battle 台账 R608）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-tailjump-ev-r608/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_tailjump_ev.py [--write|--check]
'''
import hashlib
import json
import re
import sys
from collections import Counter

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-tailjump-ev.txt"
SUMMARY_TAG = "TAILJUMP"
PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


P = json.loads(r'''{"g480": {"start": "0x6f65c480", "end": "0x6f65c554", "bytes": 212, "count": 57, "boundary": "jmp+cc(12)", "sha": "8fc4b173479e27c8504a14f95a0410105f8711c6a933f7de0cf665db7d34b26e", "seq": [["0x6f65c480", "push esi"], ["0x6f65c481", "mov esi, ecx"], ["0x6f65c483", "test dword ptr [esi + 0x5c], 0x100"], ["0x6f65c48a", "jne 0x6f65c4b0"], ["0x6f65c48c", "call 0x6f470310"], ["0x6f65c491", "test eax, eax"], ["0x6f65c493", "je 0x6f65c4b2"], ["0x6f65c495", "and dword ptr [esi + 0x5c], 0xffffdfff"], ["0x6f65c49c", "mov dword ptr [esi + 0x254], 0xffffffff"], ["0x6f65c4a6", "mov dword ptr [esi + 0x250], 0xffffffff"], ["0x6f65c4b0", "pop esi"], ["0x6f65c4b1", "ret"], ["0x6f65c4b2", "mov ecx, esi"], ["0x6f65c4b4", "call 0x6f671540"], ["0x6f65c4b9", "or dword ptr [esi + 0x5c], 0x100"], ["0x6f65c4c0", "mov ecx, esi"], ["0x6f65c4c2", "mov eax, dword ptr [esi]"], ["0x6f65c4c4", "push 0"], ["0x6f65c4c6", "call dword ptr [eax + 0xa0]"], ["0x6f65c4cc", "or dword ptr [esi + 0x5c], 0x20"], ["0x6f65c4d0", "lea ecx, [esi + 0x164]"], ["0x6f65c4d6", "push 1"], ["0x6f65c4d8", "call 0x6f03ed90"], ["0x6f65c4dd", "push 0x6fbb81d4"], ["0x6f65c4e2", "lea ecx, [esi + 0x98]"], ["0x6f65c4e8", "call 0x6f03afb0"], ["0x6f65c4ed", "mov ecx, esi"], ["0x6f65c4ef", "call 0x6f676670"], ["0x6f65c4f4", "push -1"], ["0x6f65c4f6", "push -1"], ["0x6f65c4f8", "mov ecx, esi"], ["0x6f65c4fa", "call 0x6f6338e0"], ["0x6f65c4ff", "mov ecx, esi"], ["0x6f65c501", "call 0x6f633650"], ["0x6f65c506", "mov ecx, esi"], ["0x6f65c508", "call 0x6f33c290"], ["0x6f65c50d", "mov ecx, esi"], ["0x6f65c50f", "call 0x6f655ee0"], ["0x6f65c514", "push 1"], ["0x6f65c516", "push 1"], ["0x6f65c518", "mov ecx, esi"], ["0x6f65c51a", "call 0x6f65ab50"], ["0x6f65c51f", "push 0xd0153"], ["0x6f65c524", "mov ecx, esi"], ["0x6f65c526", "call 0x6f6747f0"], ["0x6f65c52b", "push 0xd0178"], ["0x6f65c530", "mov ecx, esi"], ["0x6f65c532", "call 0x6f6747f0"], ["0x6f65c537", "push 0xd0144"], ["0x6f65c53c", "mov ecx, esi"], ["0x6f65c53e", "call 0x6f6747f0"], ["0x6f65c543", "push 4"], ["0x6f65c545", "mov ecx, esi"], ["0x6f65c547", "call 0x6f675070"], ["0x6f65c54c", "mov ecx, esi"], ["0x6f65c54e", "pop esi"], ["0x6f65c54f", "jmp 0x6f6607d0"]]}, "g480_seq": [["0x6f65c480", "push esi"], ["0x6f65c481", "mov esi, ecx"], ["0x6f65c483", "test dword ptr [esi + 0x5c], 0x100"], ["0x6f65c48a", "jne 0x6f65c4b0"], ["0x6f65c48c", "call 0x6f470310"], ["0x6f65c491", "test eax, eax"], ["0x6f65c493", "je 0x6f65c4b2"], ["0x6f65c495", "and dword ptr [esi + 0x5c], 0xffffdfff"], ["0x6f65c49c", "mov dword ptr [esi + 0x254], 0xffffffff"], ["0x6f65c4a6", "mov dword ptr [esi + 0x250], 0xffffffff"], ["0x6f65c4b0", "pop esi"], ["0x6f65c4b1", "ret"], ["0x6f65c4b2", "mov ecx, esi"], ["0x6f65c4b4", "call 0x6f671540"], ["0x6f65c4b9", "or dword ptr [esi + 0x5c], 0x100"], ["0x6f65c4c0", "mov ecx, esi"], ["0x6f65c4c2", "mov eax, dword ptr [esi]"], ["0x6f65c4c4", "push 0"], ["0x6f65c4c6", "call dword ptr [eax + 0xa0]"], ["0x6f65c4cc", "or dword ptr [esi + 0x5c], 0x20"], ["0x6f65c4d0", "lea ecx, [esi + 0x164]"], ["0x6f65c4d6", "push 1"], ["0x6f65c4d8", "call 0x6f03ed90"], ["0x6f65c4dd", "push 0x6fbb81d4"], ["0x6f65c4e2", "lea ecx, [esi + 0x98]"], ["0x6f65c4e8", "call 0x6f03afb0"], ["0x6f65c4ed", "mov ecx, esi"], ["0x6f65c4ef", "call 0x6f676670"], ["0x6f65c4f4", "push -1"], ["0x6f65c4f6", "push -1"], ["0x6f65c4f8", "mov ecx, esi"], ["0x6f65c4fa", "call 0x6f6338e0"], ["0x6f65c4ff", "mov ecx, esi"], ["0x6f65c501", "call 0x6f633650"], ["0x6f65c506", "mov ecx, esi"], ["0x6f65c508", "call 0x6f33c290"], ["0x6f65c50d", "mov ecx, esi"], ["0x6f65c50f", "call 0x6f655ee0"], ["0x6f65c514", "push 1"], ["0x6f65c516", "push 1"], ["0x6f65c518", "mov ecx, esi"], ["0x6f65c51a", "call 0x6f65ab50"], ["0x6f65c51f", "push 0xd0153"], ["0x6f65c524", "mov ecx, esi"], ["0x6f65c526", "call 0x6f6747f0"], ["0x6f65c52b", "push 0xd0178"], ["0x6f65c530", "mov ecx, esi"], ["0x6f65c532", "call 0x6f6747f0"], ["0x6f65c537", "push 0xd0144"], ["0x6f65c53c", "mov ecx, esi"], ["0x6f65c53e", "call 0x6f6747f0"], ["0x6f65c543", "push 4"], ["0x6f65c545", "mov ecx, esi"], ["0x6f65c547", "call 0x6f675070"], ["0x6f65c54c", "mov ecx, esi"], ["0x6f65c54e", "pop esi"], ["0x6f65c54f", "jmp 0x6f6607d0"]], "g480_census": {"e8": ["0x6f4e29fa", "0x6f57dc50", "0x6f5b6b05", "0x6f672f85"], "e9": ["0x6f49ae4b", "0x6f4e934f"], "text_imm32_n": 0, "file_dwords_n": 0}, "t9a0": {"start": "0x6f6ba9a0", "end": "0x6f6ba9a8", "bytes": 8, "count": 2, "boundary": "jmp+cc(8)", "sha": "7cbb1d002c401fcc4c3c2feabe57bf4990a684c1baa534ff143554249556cd51", "seq": [["0x6f6ba9a0", "add ecx, 0x40"], ["0x6f6ba9a3", "jmp 0x6f3c64c0"]]}, "t9a0_seq": [["0x6f6ba9a0", "add ecx, 0x40"], ["0x6f6ba9a3", "jmp 0x6f3c64c0"]], "t9a0_census": {"e8": [], "e9": ["0x6f50a8ec"], "text_imm32_n": 0, "file_dwords_n": 1, "rdata_station": "0x6f9e8214"}, "rtti": {"vtable_va": "0x6f9e81e0", "col_va": "0x6faa1ad0", "sig": 0, "pTD": "0x6fb9b7b4", "pCD": "0x6faa1ae4", "td_name": ".?AVCEffectProcedural@@", "station": "0x6f9e8214", "slot": 13, "slot_offset": "0x34"}, "host_a8b0_seq": [["0x6f50a8b0", "push esi"], ["0x6f50a8b1", "mov esi, ecx"], ["0x6f50a8b3", "mov eax, dword ptr [esi + 0x38]"], ["0x6f50a8b6", "lea ecx, [esi + 0x34]"], ["0x6f50a8b9", "and eax, dword ptr [ecx]"], ["0x6f50a8bb", "cmp eax, -1"], ["0x6f50a8be", "je 0x6f50a8e1"], ["0x6f50a8c0", "call 0x6f044150"], ["0x6f50a8c5", "test eax, eax"], ["0x6f50a8c7", "je 0x6f50a8e1"], ["0x6f50a8c9", "push 0xff"], ["0x6f50a8ce", "mov ecx, eax"], ["0x6f50a8d0", "call 0x6f6a0ad0"], ["0x6f50a8d5", "mov edx, 6"], ["0x6f50a8da", "mov ecx, eax"], ["0x6f50a8dc", "call 0x6f18ed90"], ["0x6f50a8e1", "lea ecx, [esi + 0x44]"], ["0x6f50a8e4", "call 0x6f3c64c0"], ["0x6f50a8e9", "mov ecx, esi"], ["0x6f50a8eb", "pop esi"], ["0x6f50a8ec", "jmp 0x6f6ba9a0"]], "host_a8b0": {"start": "0x6f50a8b0", "end": "0x6f50a8f1", "bytes": 65, "count": 21, "sha": "86958fe8098063d0bea425518ebc69b4d14124c35ff7690e753309bd579893cc"}, "host_92d0_tail": [["0x6f4e933e", "call 0x6f038ae0"], ["0x6f4e9343", "push eax"], ["0x6f4e9344", "mov ecx, edi"], ["0x6f4e9346", "call 0x6f67b290"], ["0x6f4e934b", "mov ecx, edi"], ["0x6f4e934d", "pop edi"], ["0x6f4e934e", "pop esi"], ["0x6f4e934f", "jmp 0x6f65c480"]], "host_92d0": {"start": "0x6f4e92d0", "end": "0x6f4e9354", "bytes": 132, "count": 44, "sha": "d3e8c7f7b09772860796c7dc1f4aa1ba9234d40d14d3dd02df061660cd91c239"}, "closure": {"0x6f6607d0": {"start": "0x6f6607d0", "end": "0x6f66089e", "bytes": 206, "count": 60, "boundary": "ret+cc(2)", "sha": "8ec0c2e82b22b7aab3b9f89c60718e85ad80904aa0d8ea816a02c485837d15e4", "e8_n": 33, "e9_n": 18, "e8_sites": ["0x6f1ddb39", "0x6f3dd253", "0x6f3dd2a3", "0x6f3dd35d", "0x6f3e9e9d", "0x6f3f0cd2", "0x6f3f0e04", "0x6f405007", "0x6f40f319", "0x6f476db7", "0x6f476f6d", "0x6f47a4b4"], "e9_sites": ["0x6f1fb41c", "0x6f3dd77c", "0x6f3e9470", "0x6f3e94a0", "0x6f3e9f52", "0x6f3f0dbb", "0x6f4195b5", "0x6f41a25b", "0x6f47dcc0", "0x6f49f94e", "0x6f563cd5", "0x6f59266c"], "file_dwords_n": 0}, "0x6f3c64c0": {"start": "0x6f3c64c0", "end": "0x6f3c64e5", "bytes": 37, "count": 17, "boundary": "ret+cc(11)", "sha": "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde", "e8_n": 30, "e9_n": 7, "e8_sites": ["0x6f3e9ecf", "0x6f3fc70f", "0x6f4053af", "0x6f40f0bf", "0x6f419c29", "0x6f4a43a9", "0x6f4ab003", "0x6f4ab404", "0x6f4ac206", "0x6f4cbf6d", "0x6f4d08c6", "0x6f4d1d0a"], "e9_sites": ["0x6f49abe5", "0x6f4c6d3f", "0x6f50f8ba", "0x6f5d6ea0", "0x6f5d6ef0", "0x6f60414a", "0x6f6ba9a3"], "file_dwords_n": 0}, "0x6f470310": {"start": "0x6f470310", "end": "0x6f470398", "bytes": 136, "count": 58, "boundary": "ret+cc(8)", "sha": "2a7142cba6cc47a0b59f71f094a9debf6b23f1414199221df703367596517c67", "e8_n": 1, "e9_n": 0, "e8_sites": ["0x6f65c48c"], "e9_sites": [], "file_dwords_n": 0}}}''')

data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6: e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20: e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28: e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k: k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    return None


def sec_of(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return nm
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def walk(va, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur: cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur: cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if data[j: j + 3] in (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9"):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    end_va = va + (cur - off0)
    return ins, (va, end_va), note


TEXT_VA = next(sva for nm, sva, v, raw, rs in secs if nm == ".text")
TEXT_VSZ = next(v for nm, sva, v, raw, rs in secs if nm == ".text")
TEXT_RAW = next(raw for nm, sva, v, raw, rs in secs if nm == ".text")
TEXT_RSZ = next(rs for nm, sva, v, raw, rs in secs if nm == ".text")
TEXT = data[TEXT_RAW: TEXT_RAW + min(TEXT_VSZ, TEXT_RSZ)]


def scan_rel(tgt):
    e8, e9 = [], []
    for i in range(len(TEXT) - 5):
        b = TEXT[i]
        if b in (0xE8, 0xE9):
            rel = int.from_bytes(TEXT[i + 1: i + 5], "little", signed=True)
            site = TEXT_VA + i
            if site + 5 + rel == tgt:
                (e8 if b == 0xE8 else e9).append(site)
    return e8, e9


def scan_imm32(tgt):
    pat = tgt.to_bytes(4, "little")
    hits = []
    s0 = 0
    while True:
        i = TEXT.find(pat, s0)
        if i < 0:
            break
        hits.append(TEXT_VA + i)
        s0 = i + 1
    return hits


def scan_file_dwords(tgt):
    pat = tgt.to_bytes(4, "little")
    out = []
    s0 = 0
    while True:
        i = data.find(pat, s0)
        if i < 0:
            break
        out.append(i)
        s0 = i + 1
    return out


def off2va(off):
    for nm, sva, v, raw, rs in secs:
        if raw <= off < raw + min(v, rs):
            return nm, sva + (off - raw)
    return "header/other", None


check("S01 DLL sha256 e04d1716…0c3a", dll_sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")

# ===== face 1: 0x6f65c480 own-body (e0247 archive join) =====
g = P["g480"]
ins, ext, note = walk(int(g["start"], 16))
sha = hashlib.sha256(data[v2o(ext[0]): v2o(ext[0]) + (ext[1] - ext[0])]).hexdigest()
seq = [[hex(a), t] for a, _, t in ins]
check("S02 0x6f65c480 extent [%s,%s) %dB（e0247 L186 既档 join）" % (g["start"], g["end"], g["bytes"]),
      hex(ext[0]) == g["start"] and hex(ext[1]) == g["end"] and ext[1] - ext[0] == g["bytes"])
check("S03 0x6f65c480 %d ins / boundary %s" % (g["count"], g["boundary"]),
      len(ins) == g["count"] and note == g["boundary"])
check("S04 0x6f65c480 sha256 %s…" % g["sha"][:16], sha == g["sha"])
check("S05 0x6f65c480 全 SEQ %d 条逐位对拍" % len(g["seq"]), seq == g["seq"])
check("S06 尾条 0x6f65c54f jmp 0x6f6607d0（e0247 L186 尾跳 join）", seq[-1] == ["0x6f65c54f", "jmp 0x6f6607d0"])
gs = dict(g["seq"])
check("S07 e0247 门① bit8 已死门 test [esi+0x5c],0x100 → jne 0x6f65c4b0",
      gs.get("0x6f65c483") == "test dword ptr [esi + 0x5c], 0x100" and gs.get("0x6f65c48a") == "jne 0x6f65c4b0")
check("S08 e0247 门② 守卫再检体 call 0x6f470310 → test eax → je 0x6f65c4b2（e0247 L189 join）",
      gs.get("0x6f65c48c") == "call 0x6f470310" and gs.get("0x6f65c491") == "test eax, eax"
      and gs.get("0x6f65c493") == "je 0x6f65c4b2")
check("S09 e0247 阻死支 and [esi+0x5c],0xffffdfff（清 0x2000）＋[+0x254]/[+0x250] 双 -1",
      gs.get("0x6f65c495") == "and dword ptr [esi + 0x5c], 0xffffdfff"
      and gs.get("0x6f65c49c") == "mov dword ptr [esi + 0x254], 0xffffffff"
      and gs.get("0x6f65c4a6") == "mov dword ptr [esi + 0x250], 0xffffffff")
check("S10 e0250:679 站 0x6f65c4b9 or [esi+0x5c],0x100（死亡域置旗逐位 join）",
      gs.get("0x6f65c4b9") == "or dword ptr [esi + 0x5c], 0x100")
check("S11 e0247 vt+0xa0 虚调 push 0; call [eax+0xa0]",
      gs.get("0x6f65c4c2") == "mov eax, dword ptr [esi]" and gs.get("0x6f65c4c4") == "push 0"
      and gs.get("0x6f65c4c6") == "call dword ptr [eax + 0xa0]")
check("S12 e0213:540 站 0x6f65c508 call 0x6f33c290（250ms 节流撤销逐位 join）",
      gs.get("0x6f65c508") == "call 0x6f33c290")
check("S13 e0247:247 站 0x6f65c51a push 1;push 1; call 0x6f65ab50（死亡转移(1,1)逐位 join）",
      gs.get("0x6f65c514") == "push 1" and gs.get("0x6f65c516") == "push 1"
      and gs.get("0x6f65c51a") == "call 0x6f65ab50")
check("S14 尾三投 0xd0153/0xd0178/0xd0144 经 0x6f6747f0 ＋ 0x6f675070(4)（e0247 L190 序 join）",
      gs.get("0x6f65c51f") == "push 0xd0153" and gs.get("0x6f65c526") == "call 0x6f6747f0"
      and gs.get("0x6f65c52b") == "push 0xd0178" and gs.get("0x6f65c532") == "call 0x6f6747f0"
      and gs.get("0x6f65c537") == "push 0xd0144" and gs.get("0x6f65c53e") == "call 0x6f6747f0"
      and gs.get("0x6f65c543") == "push 4" and gs.get("0x6f65c547") == "call 0x6f675070")
check("S15 尾跳形 mov ecx,esi; pop esi; jmp 0x6f6607d0（ecx=this 直传）",
      gs.get("0x6f65c54c") == "mov ecx, esi" and gs.get("0x6f65c54e") == "pop esi")

# census 0x6f65c480
c = P["g480_census"]
e8, e9 = scan_rel(0x6F65C480)
imm = scan_imm32(0x6F65C480)
dws = scan_file_dwords(0x6F65C480)
check("S16 census E8 恰 4 站逐位 %s" % c["e8"], [hex(x) for x in e8] == c["e8"] and len(e8) == 4)
check("S17 census E9 恰 2 站逐位 %s" % c["e9"], [hex(x) for x in e9] == c["e9"] and len(e9) == 2)
check("S18 .text imm32 恰 0（纯代码通道·无函数指针直载）", len(imm) == 0 and c["text_imm32_n"] == 0)
check("S19 全文件 dword 恰 0（数据通道经 stub 带间接＝跳转表槽值 stub 非本体·e0336:191 join）",
      len(dws) == 0 and c["file_dwords_n"] == 0)
check("S20 E8 站归容 {0x6f4e29fa∈FUN_6f4e2900(e0333:1438 slot41 直调 12 站谱成员)·0x6f57dc50∈FUN_6f57dac0(e0336:193 join)·0x6f5b6b05∈FUN_6f5b6ac0(e0336:193 join)·0x6f672f85∈stub 带 D019F 臂(e0336:191 join)}",
      set(c["e8"]) == {"0x6f4e29fa", "0x6f57dc50", "0x6f5b6b05", "0x6f672f85"})
check("S21 E9 站归容 {0x6f4e934f∈0x6f4e92d0 CAbilitySacrifice s344 尾跳(R607 join)·0x6f49ae4b 宿主归容沿留(16KB 扫无覆盖 prologue 墙)}",
      set(c["e9"]) == {"0x6f49ae4b", "0x6f4e934f"})

# ===== face 2: 0x6f6ba9a0 own-body (new pin, zero archive) =====
t = P["t9a0"]
ins2, ext2, note2 = walk(int(t["start"], 16))
sha2 = hashlib.sha256(data[v2o(ext2[0]): v2o(ext2[0]) + (ext2[1] - ext2[0])]).hexdigest()
seq2 = [[hex(a), t2] for a, _, t2 in ins2]
check("S22 0x6f6ba9a0 extent [%s,%s) %dB（零既档·本窗新钉）" % (t["start"], t["end"], t["bytes"]),
      hex(ext2[0]) == t["start"] and hex(ext2[1]) == t["end"] and ext2[1] - ext2[0] == t["bytes"])
check("S23 0x6f6ba9a0 %d ins / boundary %s / sha %s…" % (t["count"], t["boundary"], t["sha"][:16]),
      len(ins2) == t["count"] and note2 == t["boundary"] and sha2 == t["sha"])
check("S24 0x6f6ba9a0 SEQ 逐位＝{add ecx,0x40; jmp 0x6f3c64c0}＝+0x40 偏移转发垫",
      seq2 == t["seq"] and seq2[0][1] == "add ecx, 0x40" and seq2[1][1] == "jmp 0x6f3c64c0")
c2 = P["t9a0_census"]
e8b, e9b = scan_rel(0x6F6BA9A0)
imm2 = scan_imm32(0x6F6BA9A0)
dws2 = scan_file_dwords(0x6F6BA9A0)
sec_dws = [off2va(o) for o in dws2]
check("S25 census E8 恰 0", len(e8b) == 0 and len(c2["e8"]) == 0)
check("S26 census E9 恰 1 站 0x6f50a8ec（CAbilityHero s340 覆写体尾跳独占·R607 join）",
      [hex(x) for x in e9b] == c2["e9"] == ["0x6f50a8ec"])
check("S27 .text imm32 恰 0", len(imm2) == 0)
check("S28 全文件 dword 恰 1 站∈.rdata＝%s" % c2["rdata_station"],
      len(dws2) == 1 and sec_dws[0][0] == ".rdata" and hex(sec_dws[0][1]) == c2["rdata_station"])
r = P["rtti"]
check("S29 数据站 0x6f9e8214＝vtable 0x6f9e81e0 slot13（偏移 0x34）",
      int(c2["rdata_station"], 16) == 0x6F9E81E0 + 4 * 13 and r["slot_offset"] == "0x34")
check("S30 vtable 0x6f9e81e0 RTTI＝%s（COL@%s sig=%d pTD=%s）" % (r["td_name"], r["col_va"], r["sig"], r["pTD"]),
      r["td_name"] == ".?AVCEffectProcedural@@" and r["col_va"] == "0x6faa1ad0" and r["sig"] == 0)

# ===== face 3: host join (R607 committed PIN) =====
h = P["host_a8b0"]
ins3, ext3, note3 = walk(int(h["start"], 16))
sha3 = hashlib.sha256(data[v2o(ext3[0]): v2o(ext3[0]) + (ext3[1] - ext3[0])]).hexdigest()
seq3 = [[hex(a), t2] for a, _, t2 in ins3]
check("S31 宿主 0x6f50a8b0 extent/SHA R607 committed join（CAbilityHero s340 +0x340 覆写体）",
      hex(ext3[0]) == h["start"] and hex(ext3[1]) == h["end"] and sha3 == h["sha"] and len(ins3) == h["count"])
check("S32 宿主全 SEQ %d 条逐位（R607 PIN live join）" % len(P["host_a8b0_seq"]), seq3 == P["host_a8b0_seq"])
hs = dict(seq3)
check("S33 宿主门序 [esi+0x38]&[esi+0x34] cmp -1 门 → je 0x6f50a8e1 ＋ 0x6f044150 解析 ＋ push 0xff;call 0x6f6a0ad0 ＋ mov edx,6;call 0x6f18ed90（机读照录）",
      hs.get("0x6f50a8b3") == "mov eax, dword ptr [esi + 0x38]" and hs.get("0x6f50a8bb") == "cmp eax, -1"
      and hs.get("0x6f50a8be") == "je 0x6f50a8e1" and hs.get("0x6f50a8c0") == "call 0x6f044150"
      and hs.get("0x6f50a8c9") == "push 0xff" and hs.get("0x6f50a8d0") == "call 0x6f6a0ad0"
      and hs.get("0x6f50a8d5") == "mov edx, 6" and hs.get("0x6f50a8dc") == "call 0x6f18ed90")
check("S34 中段 call 0x6f3c64c0(this+0x44) 站 0x6f50a8e4（lea ecx,[esi+0x44] 形）",
      hs.get("0x6f50a8e1") == "lea ecx, [esi + 0x44]" and hs.get("0x6f50a8e4") == "call 0x6f3c64c0")
check("S35 尾跳通道 mov ecx,esi;pop esi;jmp 0x6f6ba9a0 站 0x6f50a8ec → 垫 add ecx,0x40 → 0x6f3c64c0(this+0x40)＝同 callee 双子对象偏移各调一次",
      hs.get("0x6f50a8e9") == "mov ecx, esi" and hs.get("0x6f50a8eb") == "pop esi"
      and hs.get("0x6f50a8ec") == "jmp 0x6f6ba9a0")
h2 = P["host_92d0"]
check("S36 宿主 0x6f4e92d0 R607 committed join（CAbilitySacrifice s344）尾 8 条逐位＝…call 0x6f67b290→mov ecx,edi;pop edi;pop esi;jmp 0x6f65c480 站 0x6f4e934f",
      seq3 and P["host_92d0_tail"][-1] == ["0x6f4e934f", "jmp 0x6f65c480"]
      and P["host_92d0_tail"][-2] == ["0x6f4e934e", "pop esi"]
      and P["host_92d0_tail"][-3] == ["0x6f4e934d", "pop edi"]
      and P["host_92d0_tail"][-4] == ["0x6f4e934b", "mov ecx, edi"]
      and P["host_92d0_tail"][-5] == ["0x6f4e9346", "call 0x6f67b290"])

# ===== face 4: downstream closure snapshots =====
cl = P["closure"]
for vh, want in (
    ("0x6f6607d0", "转尸体体（e0328:90 语义承·多站共享出口）"),
    ("0x6f3c64c0", "死亡七步 callee 对成员（e0264:51 join）"),
    ("0x6f470310", "守卫再检体（e0247 L189 join·未决⑧逐句沿留承原样）"),
):
    w = cl[vh]
    insx, extx, notex = walk(int(w["start"], 16))
    shax = hashlib.sha256(data[v2o(extx[0]): v2o(extx[0]) + (extx[1] - extx[0])]).hexdigest()
    e8x, e9x = scan_rel(int(vh, 16))
    dwx = scan_file_dwords(int(vh, 16))
    check("S37+ closure %s [%s,%s) %dB %d ins %s（%s）" % (vh, w["start"], w["end"], w["bytes"], w["count"], w["boundary"], want),
          hex(extx[0]) == w["start"] and hex(extx[1]) == w["end"]
          and extx[1] - extx[0] == w["bytes"] and len(insx) == w["count"] and notex == w["boundary"]
          and shax == w["sha"])
    check("S38+ closure %s census E8=%d/E9=%d/dw=%d" % (vh, w["e8_n"], w["e9_n"], w["file_dwords_n"]),
          len(e8x) == w["e8_n"] and len(e9x) == w["e9_n"] and len(dwx) == w["file_dwords_n"])

# ===== face 5: stub band (D019F arm + jump-table data island) =====
ins4, ext4, note4 = walk(0x6F672F70, maxb=256)
ss = dict([[hex(a), t2] for a, _, t2 in ins4])
check("S39 stub D019F 臂 0x6f672f83 mov ecx,esi → 0x6f672f85 call 0x6f65c480 → mov eax,1（e0336:191 stub 形逐位 join）",
      ss.get("0x6f672f83") == "mov ecx, esi" and ss.get("0x6f672f85") == "call 0x6f65c480"
      and ss.get("0x6f672f8a") == "mov eax, 1")
o_fe8 = v2o(0x6F672FE8)
dw_fe8 = int.from_bytes(data[o_fe8: o_fe8 + 4], "little")
check("S40 0x6f672fe8＝跳转表数据岛（e0247:248 表基 join·首 dword＝stub 带内 VA %s·e0336:191 stub 带全域 0x6f672e41..0x6f673050）" % hex(dw_fe8),
      0x6F672E41 <= dw_fe8 < 0x6F673050)

# ===== summary =====
lines = []
lines.append("e0335 TAILJUMP 增补＝E-0335 OVR340-EV 沿留②兑现（battle 台账 R608·取证窗·零桥 capstone＋PE 直读·零 REA job·零 crates·零 War3.exe）")
lines.append("")
lines.append("== 面一 0x6f65c480 own-body 体级逐句（e0247 archive extent join） ==")
lines.append("extent [%s,%s) %dB/%d 条 boundary=%s sha=%s" % (g["start"], g["end"], g["bytes"], g["count"], g["boundary"], g["sha"]))
lines.append("门序＝bit8 已死门→守卫再检体 0x6f470310(e0247 未决⑧沿留)→阻死支 and 0xffffdfff＋[+0x254]/[+0x250] 双 -1→死亡主路＝0x6f671540→or 0x100(e0250 站)→vt+0xa0(0)→or 0x20→0x6f03ed90(1)→push 0x6fbb81d4(.data 全局·797 push 站广域表头)＋lea ecx,[esi+0x98]＋call 0x6f03afb0＝e0213 L71 定时器族移除站级 join（e0247 L190 SetLife(0.0) 定性在本站窗与该 join 张力＝归属窗复核沿留）→0x6f676670→0x6f6338e0(-1,-1)→0x6f633650→0x6f33c290(e0213 站)→0x6f655ee0→0x6f65ab50(1,1)(e0247:247 站)→0xd0153/0xd0178/0xd0144 三投→0x6f675070(4)→尾跳 0x6f6607d0(转尸体体·e0328:90 语义承)")
lines.append("")
lines.append("== 面二 0x6f6ba9a0 own-body（零既档新钉） ==")
lines.append("extent [%s,%s) %dB/%d 条 boundary=%s sha=%s＝add ecx,0x40; jmp 0x6f3c64c0＝+0x40 偏移转发垫（thiscall·零返回）" % (t["start"], t["end"], t["bytes"], t["count"], t["boundary"], t["sha"]))
lines.append("census＝E8 恰 0／E9 恰 1 站 0x6f50a8ec（CAbilityHero s340 +0x340 覆写体尾跳独占）／.text imm32 恰 0／全文件 dword 恰 1 站∈.rdata")
lines.append("数据通道＝0x6f9e8214＝vtable 0x6f9e81e0 slot13（偏移 0x34）＝RTTI %s（COL@0x6faa1ad0 sig=0 pTD=0x6fb9b7b4 pCD=0x6faa1ae4）＝CEffectProcedural 系表驱动通道与代码通道（CAbilityHero 尾跳）双源合流＝垫体承接 0x6f3c64c0（e0264:51 死亡七步 callee 对成员既档 join）" % r["td_name"])
lines.append("")
lines.append("== 面三 宿主通道（R607 committed PIN join） ==")
lines.append("0x6f50a8b0（CAbilityHero s340·%dB/%d 条·sha %s…）＝[esi+0x38]&[esi+0x34] cmp -1 门→0x6f044150 解析→push 0xff;call 0x6f6a0ad0→mov edx,6;call 0x6f18ed90→lea ecx,[esi+0x44];call 0x6f3c64c0→mov ecx,esi;pop esi;jmp 0x6f6ba9a0＝同 callee 双子对象偏移各调一次（+0x44 直调＋+0x40 经垫）" % (h["bytes"], h["count"], h["sha"][:16]))
lines.append("0x6f4e92d0（CAbilitySacrifice s344·%dB/%d 条·sha %s…）尾段＝call 0x6f038ae0→push eax;call 0x6f67b290→mov ecx,edi;pop edi;pop esi;jmp 0x6f65c480＝能力执行毕直入死亡守卫（ecx=edi=记录）＝e0335:560 面三既档叙事逐位 join" % (h2["bytes"], h2["count"], h2["sha"][:16]))
lines.append("")
lines.append("== 面四 census 与下游封口 ==")
lines.append("0x6f65c480 census＝E8 恰 4 {0x6f4e29fa∈FUN_6f4e2900(e0333:1438 slot41 直调 12 站谱成员·extent 301B/113 本窗新钉)/0x6f57dc50∈FUN_6f57dac0(e0336:193)/0x6f5b6b05∈FUN_6f5b6ac0(e0336:193)/0x6f672f85∈stub D019F 臂(e0336:191)}＋E9 恰 2 {0x6f4e934f∈0x6f4e92d0/0x6f49ae4b 宿主归容沿留(16KB 扫无覆盖 prologue 墙)}＋imm32/dw 恰 0")
lines.append("closure 快照＝0x6f6607d0 [%s,%s) %dB/%d ins %s E8=%d/E9=%d/dw=%d（转尸体·33 直调＋18 尾跳多站共享出口）／0x6f3c64c0 [%s,%s) %dB/%d ins %s E8=%d/E9=%d/dw=%d／0x6f470310 [%s,%s) %dB/%d ins %s E8=%d/E9=%d/dw=%d（守卫再检体 extent 封口·逐句承 e0247 未决⑧沿留）" % (
    cl["0x6f6607d0"]["start"], cl["0x6f6607d0"]["end"], cl["0x6f6607d0"]["bytes"], cl["0x6f6607d0"]["count"], cl["0x6f6607d0"]["boundary"], cl["0x6f6607d0"]["e8_n"], cl["0x6f6607d0"]["e9_n"], cl["0x6f6607d0"]["file_dwords_n"],
    cl["0x6f3c64c0"]["start"], cl["0x6f3c64c0"]["end"], cl["0x6f3c64c0"]["bytes"], cl["0x6f3c64c0"]["count"], cl["0x6f3c64c0"]["boundary"], cl["0x6f3c64c0"]["e8_n"], cl["0x6f3c64c0"]["e9_n"], cl["0x6f3c64c0"]["file_dwords_n"],
    cl["0x6f470310"]["start"], cl["0x6f470310"]["end"], cl["0x6f470310"]["bytes"], cl["0x6f470310"]["count"], cl["0x6f470310"]["boundary"], cl["0x6f470310"]["e8_n"], cl["0x6f470310"]["e9_n"], cl["0x6f470310"]["file_dwords_n"]))
lines.append("stub 带＝0xD019F 臂 0x6f672f83 mov ecx,esi;call 0x6f65c480;mov eax,1（e0336:191 join）＋0x6f672fe8＝跳转表数据岛（e0247:248 表基 join·首 dword 落 stub 带内）")
lines.append("")
lines.append("== provenance ==")
lines.append("探针 evidence/parsers/probe_e0335_tailjump_ev.py（builder recon1/2/3/4/5→gen_probe PIN 机械注入·工作件 .local/battle-tailjump-ev-r608/ 不入仓·R607 committed facts join 基）＝%d/%d SELF-CHECK" % (PASS, PASS + FAIL))

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and SUMMARY_TAG.encode("utf-8") not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
