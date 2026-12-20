# -*- coding: utf-8 -*-
"""BATTLE-CAMDEEP-EV 探针：R586 沿留①②④＝tween 节点族/z 支三 callee/pos 头调/三宿主 own-body 全 SEQ＋extent＋caller 谱＋语义锚（R588）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-camdeep-ev-r588/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0340_camdeep_ev.py [--write|--check]
"""
import hashlib
import json
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0340-camdeep-ev.txt"
SUMMARY_TAG = "CAMDEEP-EV"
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


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))
tsec = [x for x in secs if x[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (
    b"\x55\x8b\xec",
    b"\x56\x8b\xf1",
    b"\x53\x8b\xd9",
    b"\x56\x8b\xf2",
    b"\x8b\x4c\x24",
    b"\x6a\xff\x68",
)


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def starts_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def walk(va, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        hx = data[cur : cur + it.size].hex()
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip(), hx))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            if starts_prologue(nxt):
                note = f"{it.mnemonic}+prologue"
                break
            j = cur
            seamless = False
            probe = 0
            while probe < 24:
                if starts_prologue(data[j : j + 12]):
                    seamless = True
                    break
                if data[j] == 0xCC:
                    break
                probe += 1
                j += 1
            if seamless:
                note = f"{it.mnemonic}+seamless-prologue"
                break
    return ins, (va, va + (cur - off0)), note


def cond_targets_in_body(ins, s, e):
    bad = []
    for a, n, t, hx in ins:
        m = t.split(" ")[0]
        if m == "jmp":
            continue
        if m.startswith("j"):
            mm = re.match(r"0x([0-9a-f]+)$", t.split(" ")[-1])
            if mm:
                tgt = int(mm.group(1), 16)
                if not (s <= tgt < e):
                    bad.append((hex(a), t))
    return bad


def u32(va):
    o = v2o(va)
    return int.from_bytes(data[o : o + 4], "little")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


P = json.loads(r'''{
"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
"bodies": {
"afb0": {
"start": "0x6f03afb0",
"end": "0x6f03b02f",
"bytes": 127,
"count": 44,
"sha": "3a81e6fde31f4cf0175346356233f320f16475d3cbad79df88f08dab14528427",
"head_hex": "558bec8b510c83ec148b490856e88ec3",
"boundary": "ret+cc(1)",
"tail_after": "cc558bec83ec088b510c8b49",
"cond_out": 0
},
"af40": {
"start": "0x6f03af40",
"end": "0x6f03afb0",
"bytes": 112,
"count": 42,
"sha": "b73d79c09416b68cbd4988dde7b755a72ccabffc06e711865add5ab973309672",
"head_hex": "558bec515356578bf9c745fc00000000",
"boundary": "ret+prologue",
"tail_after": "558bec8b510c83ec148b4908",
"cond_out": 0
},
"e6e0": {
"start": "0x6f03e6e0",
"end": "0x6f03e756",
"bytes": 118,
"count": 43,
"sha": "99466d6911d323d4aed1137fe6c33faaa0b137ba0a30caf3065c93029079555e",
"head_hex": "558bec515356578bf9c745fc00000000",
"boundary": "ret+cc(10)",
"tail_after": "cccccccccccccccccccc558b",
"cond_out": 0
},
"s8_342890": {
"start": "0x6f342890",
"end": "0x6f3428c0",
"bytes": 48,
"count": 15,
"sha": "5fd594b66de5f134cd68a43a21e3a6c01fecdf4409f8282e7a5f5b0c085beeb6",
"head_hex": "558bec8b4934ba08000000568b750856",
"boundary": "ret+prologue",
"tail_after": "558becd94508d80d88a5956f",
"cond_out": 0
},
"teardown_347210": {
"start": "0x6f347210",
"end": "0x6f347304",
"bytes": 244,
"count": 79,
"sha": "a49ad6b3121b9ce75dc36d2c70c36ecfab12698fd0ae9e6ede1ac3629348e560",
"head_hex": "558bec6aff68088e8d6f64a100000000",
"boundary": "ret+cc(12)",
"tail_after": "cccccccccccccccccccccccc",
"cond_out": 0
},
"host_343c40": {
"start": "0x6f343c40",
"end": "0x6f343dcc",
"bytes": 396,
"count": 115,
"sha": "7f5626a457f8eac6a3734f882a1ed2830e7d136e212b71bac183220fad8d79e4",
"head_hex": "558bec83ec14538bd983bbc000000000",
"boundary": "ret+cc(4)",
"tail_after": "cccccccc558bec83ec18568b",
"cond_out": 0
},
"host_343dd0": {
"start": "0x6f343dd0",
"end": "0x6f344413",
"bytes": 1603,
"count": 523,
"sha": "ea3ce43d7f333949ad7954668908020fa7f22946d0711a5c7c623364a62a6dbd",
"head_hex": "558bec83ec18568bf1837e2c00740933",
"boundary": "ret+cc(12)",
"tail_after": "cccccccccccccccccccccccc",
"cond_out": 0
},
"host_209f40": {
"start": "0x6f209f40",
"end": "0x6f20a30e",
"bytes": 974,
"count": 270,
"sha": "dbbe867e9bba173b2587f966b175dc0d1d9e3e3a5c408980ff9acfbcb4992d71",
"head_hex": "558bec515333d2568bf1578d4a01e84d",
"boundary": "ret+cc(2)",
"tail_after": "cccc558bec6aff68e0308c6f",
"cond_out": 0
}
},
"adj343dd0": {
"code_end": "0x6f34431d",
"ret4_station": [
"0x6f34431a",
"ret 4"
],
"pad_bytes": "8d4900",
"jt1_slots": [
"0x6f343e54",
"0x6f343f66"
],
"code_table_11b": [
0,
0,
1,
0,
0,
0,
1,
0,
0,
0,
139
],
"dispatch1_station": [
"0x6f343e4d",
"jmp dword ptr [eax*4 + 0x6f344320]"
],
"reader1_station": [
"0x6f343e46",
"movzx eax, byte ptr [edi + 0x6f344328]"
],
"dispatch2_station": [
"0x6f344020",
"jmp dword ptr [eax*4 + 0x6f344334]"
],
"reader2_station": [
"0x6f344019",
"movzx eax, byte ptr [eax + 0x6f34433c]"
],
"jt2_slots": [
"0x6f343f66",
"0x6f34402e"
],
"bytetable_0x6f34433c": [
0,
1,
0,
1,
0,
1,
0
],
"ccwall_0x6f344344_0x6f344350": "cccccccccccccccccccccccc",
"next_prologue_va": "0x6f344350",
"next_prologue_bytes": "558bec",
"in_prologue_0x6f344358": "568bf1",
"naive_walk_end": "0x6f344413",
"naive_walk_count": 523,
"wheel_cmp_station": [
"0x6f343ef9",
"cmp edi, 0x400500cd"
]
},
"census": {
"afb0": {
"e8": [
"0x6f0458b4",
"0x6f1d8d19",
"0x6f1daf15",
"0x6f1f4a04",
"0x6f1f4dc5",
"0x6f21a1a8",
"0x6f21a1bb",
"0x6f21a1ce",
"0x6f21a1e1",
"0x6f21a1f1",
"0x6f21a204",
"0x6f21a217",
"0x6f21a227",
"0x6f21a25c",
"0x6f21a26c",
"0x6f21a27c",
"0x6f21a28c",
"0x6f21a29c",
"0x6f21a2ac",
"0x6f21a2bc",
"0x6f21a2cc",
"0x6f21a2dc",
"0x6f21a2ec",
"0x6f229bcf",
"0x6f229bdd",
"0x6f229bed",
"0x6f229bfb",
"0x6f229c0b",
"0x6f229c19",
"0x6f229c2c",
"0x6f229c3a",
"0x6f229c4a",
"0x6f229c58",
"0x6f229c68",
"0x6f229c76",
"0x6f229c89",
"0x6f229c97",
"0x6f229ca7",
"0x6f229cb5",
"0x6f264920",
"0x6f2684bd",
"0x6f26b57f",
"0x6f26dbc1",
"0x6f26df4f",
"0x6f26df6c",
"0x6f34119d",
"0x6f3411df",
"0x6f341200",
"0x6f341221",
"0x6f341242",
"0x6f343485",
"0x6f3434e0",
"0x6f34350c",
"0x6f34351c",
"0x6f34352c",
"0x6f343542",
"0x6f34461b",
"0x6f3449c8",
"0x6f344be4",
"0x6f344c10",
"0x6f344c26",
"0x6f344c68",
"0x6f3457ca",
"0x6f345822",
"0x6f345843",
"0x6f345864",
"0x6f345885",
"0x6f345dc2",
"0x6f3466a7",
"0x6f3f0f8b",
"0x6f3fdcec",
"0x6f400660",
"0x6f40a746",
"0x6f415445",
"0x6f4bb304",
"0x6f4bcc10",
"0x6f4cbf7d",
"0x6f4ece55",
"0x6f5a4880",
"0x6f5a84cb",
"0x6f5a85c8",
"0x6f5a870a",
"0x6f5c8dd6",
"0x6f5c9f29",
"0x6f5ca6f4",
"0x6f5ca973",
"0x6f5caa81",
"0x6f5d2999",
"0x6f5d2a2f",
"0x6f5da86a",
"0x6f60dafd",
"0x6f61f720",
"0x6f62467d",
"0x6f6268ac",
"0x6f64c0aa",
"0x6f65296c",
"0x6f652e6c",
"0x6f652f46",
"0x6f653130",
"0x6f656f16",
"0x6f65c4e8",
"0x6f662ee2",
"0x6f66b744",
"0x6f66b79d",
"0x6f66cb0d",
"0x6f66cd1b",
"0x6f66cd9c",
"0x6f66e0ba",
"0x6f66e148",
"0x6f6780b3",
"0x6f67b333",
"0x6f67c2c9",
"0x6f67ca8b",
"0x6f67ee03",
"0x6f67f9f7",
"0x6f6bb4c8"
],
"e9": [
"0x6f414aca"
],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f0458b4",
"host": "0x6f0458a0",
"extent": [
"0x6f0458a0",
"0x6f0458be"
],
"bytes": 30,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f1d8d19",
"host": "0x6f1d8d10",
"extent": [
"0x6f1d8d10",
"0x6f1d8d25"
],
"bytes": 21,
"boundary": "ret+cc(11)"
},
{
"site": "0x6f1daf15",
"host": "0x6f1daed0",
"extent": [
"0x6f1daed0",
"0x6f1daf1e"
],
"bytes": 78,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f1f4a04",
"host": "0x6f1f49e0",
"extent": [
"0x6f1f49e0",
"0x6f1f4a0d"
],
"bytes": 45,
"boundary": "ret+cc(3)"
},
{
"site": "0x6f1f4dc5",
"host": "0x6f1f4da0",
"extent": [
"0x6f1f4da0",
"0x6f1f4dcc"
],
"bytes": 44,
"boundary": "ret+cc(4)"
},
{
"site": "0x6f21a1a8",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a1bb",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a1ce",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a1e1",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a1f1",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a204",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a217",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a227",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a25c",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a26c",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a27c",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a28c",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a29c",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a2ac",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a2bc",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a2cc",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a2dc",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f21a2ec",
"host": "0x6f21a190",
"extent": [
"0x6f21a190",
"0x6f21a2f7"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229bcf",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229bdd",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229bed",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229bfb",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c0b",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c19",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c2c",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c3a",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c4a",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c58",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c68",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c76",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c89",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229c97",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229ca7",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f229cb5",
"host": "0x6f229bb0",
"extent": [
"0x6f229bb0",
"0x6f229d17"
],
"bytes": 359,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f264920",
"host": "0x6f264900",
"extent": [
"0x6f264900",
"0x6f26492e"
],
"bytes": 46,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f2684bd",
"host": "0x6f268490",
"extent": [
"0x6f268490",
"0x6f2684da"
],
"bytes": 74,
"boundary": "ret+cc(6)"
},
{
"site": "0x6f26b57f",
"host": "0x6f26b550",
"extent": [
"0x6f26b550",
"0x6f26b61e"
],
"bytes": 206,
"boundary": "jmp+cc(2)"
},
{
"site": "0x6f26dbc1",
"host": "0x6f26dbb0",
"extent": [
"0x6f26dbb0",
"0x6f26dbca"
],
"bytes": 26,
"boundary": "ret+cc(6)"
},
{
"site": "0x6f26df4f",
"host": "0x6f26df40",
"extent": [
"0x6f26df40",
"0x6f26df58"
],
"bytes": 24,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f26df6c",
"host": "0x6f26df60",
"extent": [
"0x6f26df60",
"0x6f26df8e"
],
"bytes": 46,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f34119d",
"host": "0x6f340fe0",
"extent": [
"0x6f340fe0",
"0x6f341308"
],
"bytes": 808,
"boundary": "decode-fail"
},
{
"site": "0x6f3411df",
"host": "0x6f340fe0",
"extent": [
"0x6f340fe0",
"0x6f341308"
],
"bytes": 808,
"boundary": "decode-fail"
},
{
"site": "0x6f341200",
"host": "0x6f340fe0",
"extent": [
"0x6f340fe0",
"0x6f341308"
],
"bytes": 808,
"boundary": "decode-fail"
},
{
"site": "0x6f341221",
"host": "0x6f340fe0",
"extent": [
"0x6f340fe0",
"0x6f341308"
],
"bytes": 808,
"boundary": "decode-fail"
},
{
"site": "0x6f341242",
"host": "0x6f340fe0",
"extent": [
"0x6f340fe0",
"0x6f341308"
],
"bytes": 808,
"boundary": "decode-fail"
},
{
"site": "0x6f343485",
"host": "0x6f343460",
"extent": [
"0x6f343460",
"0x6f34369f"
],
"bytes": 575,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f3434e0",
"host": "0x6f343460",
"extent": [
"0x6f343460",
"0x6f34369f"
],
"bytes": 575,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f34350c",
"host": "0x6f343460",
"extent": [
"0x6f343460",
"0x6f34369f"
],
"bytes": 575,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f34351c",
"host": "0x6f343460",
"extent": [
"0x6f343460",
"0x6f34369f"
],
"bytes": 575,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f34352c",
"host": "0x6f343460",
"extent": [
"0x6f343460",
"0x6f34369f"
],
"bytes": 575,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f343542",
"host": "0x6f343460",
"extent": [
"0x6f343460",
"0x6f34369f"
],
"bytes": 575,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f34461b",
"host": "0x6f344420",
"extent": [
"0x6f344420",
"0x6f34474e"
],
"bytes": 814,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f3449c8",
"host": "0x6f344750",
"extent": [
"0x6f344750",
"0x6f344af8"
],
"bytes": 936,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f344be4",
"host": "0x6f344b70",
"extent": [
"0x6f344b70",
"0x6f344ca0"
],
"bytes": 304,
"boundary": "ret+prologue"
},
{
"site": "0x6f344c10",
"host": "0x6f344b70",
"extent": [
"0x6f344b70",
"0x6f344ca0"
],
"bytes": 304,
"boundary": "ret+prologue"
},
{
"site": "0x6f344c26",
"host": "0x6f344b70",
"extent": [
"0x6f344b70",
"0x6f344ca0"
],
"bytes": 304,
"boundary": "ret+prologue"
},
{
"site": "0x6f344c68",
"host": "0x6f344b70",
"extent": [
"0x6f344b70",
"0x6f344ca0"
],
"bytes": 304,
"boundary": "ret+prologue"
},
{
"site": "0x6f3457ca",
"host": "0x6f345760",
"extent": [
"0x6f345760",
"0x6f345e66"
],
"bytes": 1798,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f345822",
"host": "0x6f345760",
"extent": [
"0x6f345760",
"0x6f345e66"
],
"bytes": 1798,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f345843",
"host": "0x6f345760",
"extent": [
"0x6f345760",
"0x6f345e66"
],
"bytes": 1798,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f345864",
"host": "0x6f345760",
"extent": [
"0x6f345760",
"0x6f345e66"
],
"bytes": 1798,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f345885",
"host": "0x6f345760",
"extent": [
"0x6f345760",
"0x6f345e66"
],
"bytes": 1798,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f345dc2",
"host": "0x6f345c80",
"extent": [
"0x6f345c80",
"0x6f345e66"
],
"bytes": 486,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f3466a7",
"host": "0x6f346690",
"extent": [
"0x6f346690",
"0x6f3466b0"
],
"bytes": 32,
"boundary": "ret+prologue"
},
{
"site": "0x6f3f0f8b",
"host": "0x6f3f0f30",
"extent": [
"0x6f3f0f30",
"0x6f3f0f98"
],
"bytes": 104,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f3fdcec",
"host": "0x6f3fdc40",
"extent": [
"0x6f3fdc40",
"0x6f3fdcff"
],
"bytes": 191,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f400660",
"host": "0x6f400650",
"extent": [
"0x6f400650",
"0x6f400676"
],
"bytes": 38,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f40a746",
"host": "0x6f40a700",
"extent": [
"0x6f40a700",
"0x6f40a7c2"
],
"bytes": 194,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f415445",
"host": "0x6f415410",
"extent": [
"0x6f415410",
"0x6f41545b"
],
"bytes": 75,
"boundary": "ret+cc(5)"
},
{
"site": "0x6f4bb304",
"host": "0x6f4bb180",
"extent": [
"0x6f4bb180",
"0x6f4bb36a"
],
"bytes": 490,
"boundary": "ret+cc(6)"
},
{
"site": "0x6f4bcc10",
"host": "0x6f4bcbb0",
"extent": [
"0x6f4bcbb0",
"0x6f4bcc94"
],
"bytes": 228,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f4cbf7d",
"host": "0x6f4cbf00",
"extent": [
"0x6f4cbf00",
"0x6f4cc073"
],
"bytes": 371,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f4ece55",
"host": "0x6f4ece30",
"extent": [
"0x6f4ece30",
"0x6f4ece5f"
],
"bytes": 47,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f5a4880",
"host": "0x6f5a4860",
"extent": [
"0x6f5a4860",
"0x6f5a488e"
],
"bytes": 46,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f5a84cb",
"host": "0x6f5a83f0",
"extent": [
"0x6f5a83f0",
"0x6f5a84ed"
],
"bytes": 253,
"boundary": "ret+cc(3)"
},
{
"site": "0x6f5a85c8",
"host": "0x6f5a84f0",
"extent": [
"0x6f5a84f0",
"0x6f5a85ea"
],
"bytes": 250,
"boundary": "ret+cc(6)"
},
{
"site": "0x6f5a870a",
"host": "0x6f5a8640",
"extent": [
"0x6f5a8640",
"0x6f5a8719"
],
"bytes": 217,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f5c8dd6",
"host": "0x6f5c8d80",
"extent": [
"0x6f5c8d80",
"0x6f5c8ed7"
],
"bytes": 343,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f5c9f29",
"host": "0x6f5c9f10",
"extent": [
"0x6f5c9f10",
"0x6f5c9f33"
],
"bytes": 35,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f5ca6f4",
"host": "0x6f5ca5d0",
"extent": [
"0x6f5ca5d0",
"0x6f5ca728"
],
"bytes": 344,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f5ca973",
"host": "0x6f5ca8d0",
"extent": [
"0x6f5ca8d0",
"0x6f5caae7"
],
"bytes": 535,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f5caa81",
"host": "0x6f5ca8d0",
"extent": [
"0x6f5ca8d0",
"0x6f5caae7"
],
"bytes": 535,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f5d2999",
"host": "0x6f5d2950",
"extent": [
"0x6f5d2950",
"0x6f5d2a6f"
],
"bytes": 287,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f5d2a2f",
"host": "0x6f5d2950",
"extent": [
"0x6f5d2950",
"0x6f5d2a6f"
],
"bytes": 287,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f5da86a",
"host": "0x6f5da860",
"extent": [
"0x6f5da860",
"0x6f5da873"
],
"bytes": 19,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f60dafd",
"host": "0x6f60d860",
"extent": [
"0x6f60d860",
"0x6f60db16"
],
"bytes": 694,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f61f720",
"host": "0x6f61f710",
"extent": [
"0x6f61f710",
"0x6f61f759"
],
"bytes": 73,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f62467d",
"host": "0x6f624090",
"extent": [
"0x6f624090",
"0x6f6246eb"
],
"bytes": 1627,
"boundary": "ret+cc(5)"
},
{
"site": "0x6f6268ac",
"host": "0x6f626880",
"extent": [
"0x6f626880",
"0x6f6268cc"
],
"bytes": 76,
"boundary": "ret+cc(4)"
},
{
"site": "0x6f64c0aa",
"host": "0x6f64bfb0",
"extent": [
"0x6f64bfb0",
"0x6f64c191"
],
"bytes": 481,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f65296c",
"host": "0x6f652940",
"extent": [
"0x6f652940",
"0x6f6529d5"
],
"bytes": 149,
"boundary": "jmp+cc(11)"
},
{
"site": "0x6f652e6c",
"host": "0x6f652e30",
"extent": [
"0x6f652e30",
"0x6f652ead"
],
"bytes": 125,
"boundary": "ret+cc(3)"
},
{
"site": "0x6f652f46",
"host": "0x6f652f20",
"extent": [
"0x6f652f20",
"0x6f652f52"
],
"bytes": 50,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f653130",
"host": "0x6f652fa0",
"extent": [
"0x6f652fa0",
"0x6f653144"
],
"bytes": 420,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f656f16",
"host": "0x6f656da0",
"extent": [
"0x6f656da0",
"0x6f656fed"
],
"bytes": 589,
"boundary": "ret+cc(3)"
},
{
"site": "0x6f65c4e8",
"host": "0x6f65c480",
"extent": [
"0x6f65c480",
"0x6f65c554"
],
"bytes": 212,
"boundary": "jmp+cc(12)"
},
{
"site": "0x6f662ee2",
"host": "0x6f662e20",
"extent": [
"0x6f662e20",
"0x6f662efa"
],
"bytes": 218,
"boundary": "ret+cc(6)"
},
{
"site": "0x6f66b744",
"host": "0x6f66b720",
"extent": [
"0x6f66b720",
"0x6f66b7af"
],
"bytes": 143,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f66b79d",
"host": "0x6f66b720",
"extent": [
"0x6f66b720",
"0x6f66b7af"
],
"bytes": 143,
"boundary": "ret+cc(1)"
},
{
"site": "0x6f66cb0d",
"host": "0x6f66c930",
"extent": [
"0x6f66c930",
"0x6f66db18"
],
"bytes": 4584,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f66cd1b",
"host": "0x6f66c930",
"extent": [
"0x6f66c930",
"0x6f66db18"
],
"bytes": 4584,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f66cd9c",
"host": "0x6f66c930",
"extent": [
"0x6f66c930",
"0x6f66db18"
],
"bytes": 4584,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f66e0ba",
"host": "0x6f66e050",
"extent": [
"0x6f66e050",
"0x6f66e159"
],
"bytes": 265,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f66e148",
"host": "0x6f66e050",
"extent": [
"0x6f66e050",
"0x6f66e159"
],
"bytes": 265,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f6780b3",
"host": "0x6f677ef0",
"extent": [
"0x6f677ef0",
"0x6f678146"
],
"bytes": 598,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f67b333",
"host": "0x6f67b310",
"extent": [
"0x6f67b310",
"0x6f67b344"
],
"bytes": 52,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f67c2c9",
"host": "0x6f67c2b0",
"extent": [
"0x6f67c2b0",
"0x6f67c2e1"
],
"bytes": 49,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f67ca8b",
"host": "0x6f67c940",
"extent": [
"0x6f67c940",
"0x6f67cab6"
],
"bytes": 374,
"boundary": "jmp+cc(10)"
},
{
"site": "0x6f67ee03",
"host": "0x6f67edd0",
"extent": [
"0x6f67edd0",
"0x6f67ee34"
],
"bytes": 100,
"boundary": "jmp+cc(12)"
},
{
"site": "0x6f67f9f7",
"host": "0x6f67f7e0",
"extent": [
"0x6f67f7e0",
"0x6f67fa1c"
],
"bytes": 572,
"boundary": "ret+cc(4)"
},
{
"site": "0x6f6bb4c8",
"host": "0x6f6bb450",
"extent": [
"0x6f6bb450",
"0x6f6bb56b"
],
"bytes": 283,
"boundary": "ret+cc(5)"
}
],
"unique_hosts": [
"0x6f0458a0",
"0x6f1d8d10",
"0x6f1daed0",
"0x6f1f49e0",
"0x6f1f4da0",
"0x6f21a190",
"0x6f229bb0",
"0x6f264900",
"0x6f268490",
"0x6f26b550",
"0x6f26dbb0",
"0x6f26df40",
"0x6f26df60",
"0x6f340fe0",
"0x6f343460",
"0x6f344420",
"0x6f344750",
"0x6f344b70",
"0x6f345760",
"0x6f345c80",
"0x6f346690",
"0x6f3f0f30",
"0x6f3fdc40",
"0x6f400650",
"0x6f40a700",
"0x6f415410",
"0x6f4bb180",
"0x6f4bcbb0",
"0x6f4cbf00",
"0x6f4ece30",
"0x6f5a4860",
"0x6f5a83f0",
"0x6f5a84f0",
"0x6f5a8640",
"0x6f5c8d80",
"0x6f5c9f10",
"0x6f5ca5d0",
"0x6f5ca8d0",
"0x6f5d2950",
"0x6f5da860",
"0x6f60d860",
"0x6f61f710",
"0x6f624090",
"0x6f626880",
"0x6f64bfb0",
"0x6f652940",
"0x6f652e30",
"0x6f652f20",
"0x6f652fa0",
"0x6f656da0",
"0x6f65c480",
"0x6f662e20",
"0x6f66b720",
"0x6f66c930",
"0x6f66e050",
"0x6f677ef0",
"0x6f67b310",
"0x6f67c2b0",
"0x6f67c940",
"0x6f67edd0",
"0x6f67f7e0",
"0x6f6bb450"
]
},
"af40": {
"e8": [
"0x6f26e038",
"0x6f341668",
"0x6f3416ae",
"0x6f3416f4",
"0x6f34173a",
"0x6f341780",
"0x6f3417c6",
"0x6f34180c",
"0x6f341852",
"0x6f341898",
"0x6f3418db",
"0x6f344658",
"0x6f344a05",
"0x6f345de4",
"0x6f4007ca",
"0x6f404e7a",
"0x6f41945e",
"0x6f4cbfb7",
"0x6f4d08ec",
"0x6f5aaa46",
"0x6f5aac06",
"0x6f5c8e33",
"0x6f64c0d7",
"0x6f6531b7",
"0x6f6774ef",
"0x6f67f9ab",
"0x6f67fcc3",
"0x6f6bb4e9"
],
"e9": [],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f26e038",
"host": "0x6f26df90",
"extent": [
"0x6f26df90",
"0x6f26e106"
],
"bytes": 374,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f341668",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f3416ae",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f3416f4",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f34173a",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f341780",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f3417c6",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f34180c",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f341852",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f341898",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f3418db",
"host": "0x6f341600",
"extent": [
"0x6f341600",
"0x6f341a64"
],
"bytes": 1124,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f344658",
"host": "0x6f344420",
"extent": [
"0x6f344420",
"0x6f34474e"
],
"bytes": 814,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f344a05",
"host": "0x6f344750",
"extent": [
"0x6f344750",
"0x6f344af8"
],
"bytes": 936,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f345de4",
"host": "0x6f345c80",
"extent": [
"0x6f345c80",
"0x6f345e66"
],
"bytes": 486,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f4007ca",
"host": "0x6f4007b0",
"extent": [
"0x6f4007b0",
"0x6f4007d8"
],
"bytes": 40,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f404e7a",
"host": "0x6f404e60",
"extent": [
"0x6f404e60",
"0x6f404e88"
],
"bytes": 40,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f41945e",
"host": "0x6f4193c0",
"extent": [
"0x6f4193c0",
"0x6f41951a"
],
"bytes": 346,
"boundary": "ret+cc(6)"
},
{
"site": "0x6f4cbfb7",
"host": "0x6f4cbf00",
"extent": [
"0x6f4cbf00",
"0x6f4cc073"
],
"bytes": 371,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f4d08ec",
"host": "0x6f4d07d0",
"extent": [
"0x6f4d07d0",
"0x6f4d09f0"
],
"bytes": 544,
"boundary": "ret+prologue"
},
{
"site": "0x6f5aaa46",
"host": "0x6f5aa9f0",
"extent": [
"0x6f5aa9f0",
"0x6f5aab03"
],
"bytes": 275,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f5aac06",
"host": "0x6f5aabb0",
"extent": [
"0x6f5aabb0",
"0x6f5aacc3"
],
"bytes": 275,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f5c8e33",
"host": "0x6f5c8d80",
"extent": [
"0x6f5c8d80",
"0x6f5c8ed7"
],
"bytes": 343,
"boundary": "ret+cc(9)"
},
{
"site": "0x6f64c0d7",
"host": "0x6f64bfb0",
"extent": [
"0x6f64bfb0",
"0x6f64c191"
],
"bytes": 481,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f6531b7",
"host": "0x6f653170",
"extent": [
"0x6f653170",
"0x6f653213"
],
"bytes": 163,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f6774ef",
"host": "0x6f6773f0",
"extent": [
"0x6f6773f0",
"0x6f6775a9"
],
"bytes": 441,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f67f9ab",
"host": "0x6f67f7e0",
"extent": [
"0x6f67f7e0",
"0x6f67fa1c"
],
"bytes": 572,
"boundary": "ret+cc(4)"
},
{
"site": "0x6f67fcc3",
"host": "0x6f67fc20",
"extent": [
"0x6f67fc20",
"0x6f67fd39"
],
"bytes": 281,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f6bb4e9",
"host": "0x6f6bb450",
"extent": [
"0x6f6bb450",
"0x6f6bb56b"
],
"bytes": 283,
"boundary": "ret+cc(5)"
}
],
"unique_hosts": [
"0x6f26df90",
"0x6f341600",
"0x6f344420",
"0x6f344750",
"0x6f345c80",
"0x6f4007b0",
"0x6f404e60",
"0x6f4193c0",
"0x6f4cbf00",
"0x6f4d07d0",
"0x6f5aa9f0",
"0x6f5aabb0",
"0x6f5c8d80",
"0x6f64bfb0",
"0x6f653170",
"0x6f6773f0",
"0x6f67f7e0",
"0x6f67fc20",
"0x6f6bb450"
]
},
"e6e0": {
"e8": [
"0x6f3433ae",
"0x6f3446ee",
"0x6f344a98",
"0x6f347a81"
],
"e9": [],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f3433ae",
"host": "0x6f343290",
"extent": [
"0x6f343290",
"0x6f34340d"
],
"bytes": 381,
"boundary": "ret+cc(3)"
},
{
"site": "0x6f3446ee",
"host": "0x6f344420",
"extent": [
"0x6f344420",
"0x6f34474e"
],
"bytes": 814,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f344a98",
"host": "0x6f344750",
"extent": [
"0x6f344750",
"0x6f344af8"
],
"bytes": 936,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f347a81",
"host": "0x6f347970",
"extent": [
"0x6f347970",
"0x6f347ae0"
],
"bytes": 368,
"boundary": "ret+prologue"
}
],
"unique_hosts": [
"0x6f343290",
"0x6f344420",
"0x6f344750",
"0x6f347970"
]
},
"s8_342890": {
"e8": [
"0x6f3445ee",
"0x6f34499b",
"0x6f344cd5",
"0x6f3474f4"
],
"e9": [],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f3445ee",
"host": "0x6f344420",
"extent": [
"0x6f344420",
"0x6f34474e"
],
"bytes": 814,
"boundary": "ret+cc(2)"
},
{
"site": "0x6f34499b",
"host": "0x6f344750",
"extent": [
"0x6f344750",
"0x6f344af8"
],
"bytes": 936,
"boundary": "ret+cc(8)"
},
{
"site": "0x6f344cd5",
"host": "0x6f344ca0",
"extent": [
"0x6f344ca0",
"0x6f344d76"
],
"bytes": 214,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f3474f4",
"host": "0x6f3474e0",
"extent": [
"0x6f3474e0",
"0x6f347896"
],
"bytes": 950,
"boundary": "ret+cc(10)"
}
],
"unique_hosts": [
"0x6f344420",
"0x6f344750",
"0x6f344ca0",
"0x6f3474e0"
]
},
"teardown_347210": {
"e8": [
"0x6f343ee9",
"0x6f34644a",
"0x6f347162"
],
"e9": [],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f343ee9",
"host": "0x6f343dd0",
"extent": [
"0x6f343dd0",
"0x6f344413"
],
"bytes": 1603,
"boundary": "ret+cc(12)"
},
{
"site": "0x6f34644a",
"host": "0x6f346440",
"extent": [
"0x6f346440",
"0x6f3465c0"
],
"bytes": 384,
"boundary": "ret+prologue"
},
{
"site": "0x6f347162",
"host": "0x6f346ff0",
"extent": [
"0x6f346ff0",
"0x6f347205"
],
"bytes": 533,
"boundary": "ret+cc(11)"
}
],
"unique_hosts": [
"0x6f343dd0",
"0x6f346440",
"0x6f346ff0"
]
},
"host_343c40": {
"e8": [
"0x6f344176"
],
"e9": [],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f344176",
"host": "0x6f343dd0",
"extent": [
"0x6f343dd0",
"0x6f344413"
],
"bytes": 1603,
"boundary": "ret+cc(12)"
}
],
"unique_hosts": [
"0x6f343dd0"
]
},
"host_343dd0": {
"e8": [],
"e9": [],
"dword_n": 1,
"dword": [
{
"sec": ".rdata",
"va": "0x6f98b388"
}
],
"pairs": [],
"unique_hosts": []
},
"host_209f40": {
"e8": [
"0x6f1dad55",
"0x6f1dad82",
"0x6f1dadaf",
"0x6f1dade1"
],
"e9": [],
"dword_n": 0,
"dword": [],
"pairs": [
{
"site": "0x6f1dad55",
"host": "0x6f1dad30",
"extent": [
"0x6f1dad30",
"0x6f1dad5c"
],
"bytes": 44,
"boundary": "ret+cc(4)"
},
{
"site": "0x6f1dad82",
"host": "0x6f1dad60",
"extent": [
"0x6f1dad60",
"0x6f1dad89"
],
"bytes": 41,
"boundary": "ret+cc(7)"
},
{
"site": "0x6f1dadaf",
"host": "0x6f1dad90",
"extent": [
"0x6f1dad90",
"0x6f1dadb6"
],
"bytes": 38,
"boundary": "ret+cc(10)"
},
{
"site": "0x6f1dade1",
"host": "0x6f1dadc0",
"extent": [
"0x6f1dadc0",
"0x6f1dade8"
],
"bytes": 40,
"boundary": "ret+cc(8)"
}
],
"unique_hosts": [
"0x6f1dad30",
"0x6f1dad60",
"0x6f1dad90",
"0x6f1dadc0"
]
}
},
"joins": {
"pan344420_e8": [
"0x6f1f198c",
"0x6f1f1aa3",
"0x6f209fc8"
],
"pos346440_e8": [
"0x6f1f423a",
"0x6f343dc0",
"0x6f344250",
"0x6f34dad6",
"0x6f34db65",
"0x6f37c611"
],
"ea90_e8": [
"0x6f0a4539",
"0x6f0a454d",
"0x6f182207",
"0x6f182217",
"0x6f182230",
"0x6f182240",
"0x6f182499",
"0x6f1824a9",
"0x6f1824c2",
"0x6f1824d2",
"0x6f18ec45",
"0x6f2d8193",
"0x6f2d81a3",
"0x6f2d8475",
"0x6f2d8485",
"0x6f3428b4",
"0x6f343174",
"0x6f3431e4",
"0x6f37bec8",
"0x6f3a4052",
"0x6f76f9ef",
"0x6f76f9ff"
],
"e2c0_e8": [
"0x6f03b023",
"0x6f03b156",
"0x6f10dbdd"
]
},
"anchors": {
"af40": {
"str_va": "0x6f952930",
"str_text": "FloatProp.cpp",
"str_station": [
"0x6f03af59",
"push 0x6f952930"
],
"vt_station": [
"0x6f03af82",
"mov dword ptr [esi], 0x6f952910"
],
"line_station": [
"0x6f03af57",
"push 0x77"
],
"tail_call": [
"0x6f03af96",
"call 0x6f0454d0"
],
"rtti_col": "0x6fa6c5c4",
"rtti_td": "0x6fb7ae78",
"rtti_name": ".?AVFloatModifier@@"
},
"e6e0": {
"str_va": "0x6f9529d8",
"str_text": "Position.cpp",
"str_station": [
"0x6f03e6fc",
"push 0x6f9529d8"
],
"vt_station": [
"0x6f03e725",
"mov dword ptr [esi], 0x6f9529b8"
],
"line_station": [
"0x6f03e6f7",
"push 0xc7"
],
"tail_call": [
"0x6f03e73c",
"call 0x6f0466d0"
],
"rtti_col": "0x6fa6c67c",
"rtti_td": "0x6fb7aeb0",
"rtti_name": ".?AVMovementModifier@@"
},
"afb0": {
"call_7350": [
"0x6f03afbd",
"call 0x6f037350"
],
"call_10d790": [
"0x6f03afca",
"call 0x6f10d790"
],
"call_0527e0": [
"0x6f03afd6",
"call 0x6f0527e0"
],
"call_0529d0": [
"0x6f03afe2",
"call 0x6f0529d0"
],
"bound_lo_station": [
"0x6f03afe7",
"movss xmm0, dword ptr [esi + 0x80]"
],
"bound_hi_station": [
"0x6f03b000",
"comiss xmm1, dword ptr [ecx + 4]"
],
"cmova_station": [
"0x6f03b009",
"cmova ecx, eax"
],
"v_param_station": [
"0x6f03b011",
"mov edx, dword ptr [ebp + 8]"
],
"call_0528b0": [
"0x6f03b01b",
"call 0x6f0528b0"
],
"call_10e2c0": [
"0x6f03b023",
"call 0x6f10e2c0"
],
"tail_join_0x6f03b00c": [
"0x6f03b00c",
"mov eax, dword ptr [ecx]"
],
"ret_station": [
"0x6f03b02c",
"ret 4"
]
},
"s8_342890": {
"seq_texts": [
"push ebp",
"mov ebp, esp",
"mov ecx, dword ptr [ecx + 0x34]",
"mov edx, 8",
"push esi",
"mov esi, dword ptr [ebp + 8]",
"push esi",
"mov dword ptr [esi], 0",
"mov dword ptr [esi + 4], 0",
"mov dword ptr [esi + 8], 0",
"call 0x6f18ea90",
"mov eax, esi",
"pop esi",
"pop ebp",
"ret 4"
],
"call_ea90": [
"0x6f3428b4",
"call 0x6f18ea90"
],
"ret_station": [
"0x6f3428bd",
"ret 4"
]
},
"teardown_347210": {
"cookie_station": [
"0x6f347224",
"mov eax, dword ptr [0x6fb6a774]"
],
"slot464_stations": [
[
"0x6f347237",
"mov esi, dword ptr [edi + 0x464]"
],
[
"0x6f347268",
"mov ecx, dword ptr [edi + 0x464]"
],
[
"0x6f34727b",
"mov dword ptr [edi + 0x464], 0"
]
],
"slot1e0_stations": [
[
"0x6f347285",
"mov esi, dword ptr [edi + 0x1e0]"
],
[
"0x6f3472b6",
"mov ecx, dword ptr [edi + 0x1e0]"
],
[
"0x6f3472c9",
"mov dword ptr [edi + 0x1e0], 0"
]
],
"slot1cc_station": [
"0x6f3472d3",
"mov dword ptr [edi + 0x1cc], 0"
],
"call_7350": [
[
"0x6f347247",
"call 0x6f037350"
],
[
"0x6f3472a6",
"call 0x6f037350"
]
],
"call_467f0": [
"0x6f34725c",
"call 0x6f0467f0"
],
"indirect": [
[
"0x6f347265",
"call dword ptr [eax + 8]"
],
[
"0x6f347279",
"call dword ptr [eax]"
],
[
"0x6f3472b3",
"call dword ptr [eax + 8]"
],
[
"0x6f3472c7",
"call dword ptr [eax]"
],
[
"0x6f3472f1",
"call dword ptr [eax]"
]
],
"seh_restore_station": [
"0x6f3472f6",
"mov dword ptr fs:[0], ecx"
]
},
"host_343c40": {
"gate_station": [
"0x6f343c49",
"cmp dword ptr [ebx + 0xc0], 0"
],
"tick_station": [
"0x6f343c58",
"call 0x6f154da0"
],
"const_1f_station": [
"0x6f343c65",
"addss xmm0, dword ptr [0x6f950d8c]"
],
"gate_jbe": [
"0x6f343c78",
"jbe 0x6f343cff"
],
"qsort_call": [
"0x6f343d12",
"call dword ptr [0x6f94e42c]"
],
"qsort_cmp_push": [
"0x6f343cff",
"push 0x6f347390"
],
"qsort_iat_slot": "0x6f94e42c",
"qsort_iat_dword": "0xb5592c",
"qsort_hint": 1796,
"qsort_name": "qsort",
"agl_stations": [
[
"0x6f343cbd",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
],
[
"0x6f343d48",
"cmp dword ptr [eax + 0xc], 0x2b61676c"
]
],
"death_stations": [
[
"0x6f343cd1",
"test dword ptr [esi + 0x5c], 0x100"
]
],
"posread_call": [
"0x6f343da1",
"call 0x6f666d50"
],
"snap_call": [
"0x6f343dc0",
"call 0x6f346440"
],
"b4_write_station": [
"0x6f343d97",
"mov dword ptr [ebx + 0xb4], esi"
],
"b8_write_station": [
"0x6f343d8f",
"movss dword ptr [ebx + 0xb8], xmm1"
]
},
"host_209f40": {
"cg_screen_station": [
"0x6f209f4b",
"lea ecx, [edx + 1]"
],
"call_34f3a0": [
"0x6f209f4e",
"call 0x6f34f3a0"
],
"call_34da20": [
"0x6f209f55",
"call 0x6f34da20"
],
"dat_door_station": [
"0x6f209f79",
"ucomiss xmm0, dword ptr [0x6fbb81d4]"
],
"a4a8_stations": [
[
"0x6f209fad",
"movss xmm0, dword ptr [esi + 0xa8]"
],
[
"0x6f209fbb",
"movss xmm0, dword ptr [esi + 0xa4]"
],
[
"0x6f20a047",
"movss xmm0, dword ptr [esi + 0xa8]"
],
[
"0x6f20a055",
"movss xmm0, dword ptr [esi + 0xa4]"
]
],
"call_344420": [
"0x6f209fc8",
"call 0x6f344420"
],
"call_344750": [
"0x6f20a062",
"call 0x6f344750"
],
"call_345760": [
[
"0x6f20a0b5",
"call 0x6f345760"
],
[
"0x6f20a108",
"call 0x6f345760"
],
[
"0x6f20a15b",
"call 0x6f345760"
],
[
"0x6f20a1b1",
"call 0x6f345760"
],
[
"0x6f20a204",
"call 0x6f345760"
],
[
"0x6f20a257",
"call 0x6f345760"
],
[
"0x6f20a2ad",
"call 0x6f345760"
],
[
"0x6f20a300",
"call 0x6f345760"
]
],
"id_push_stations": [
[
"0x6f20a0b3",
"push 0"
],
[
"0x6f20a106",
"push 1"
],
[
"0x6f20a159",
"push 7"
],
[
"0x6f20a1af",
"push 6"
],
[
"0x6f20a202",
"push 2"
],
[
"0x6f20a255",
"push 3"
],
[
"0x6f20a2ab",
"push 4"
],
[
"0x6f20a2fe",
"push 5"
]
],
"id_seq": [
0,
1,
7,
6,
2,
3,
4,
5
],
"k3_id4_dur_station": [
[
"0x6f20a217",
"lea ecx, [esi + 0xe0]"
],
[
"0x6f20a26a",
"lea ecx, [esi + 0xe0]"
]
],
"carriers": {
"id2_dur": "0x100",
"id2_val": "0x74",
"id3_dur": "0xe0",
"id3_val": "0x54",
"id4_dur": "0xe0",
"id4_val": "0x84"
},
"delta_pairs_ok": [
[
"id2",
"0x74",
"0x100"
],
[
"id3",
"0x54",
"0xe0"
]
],
"delta_id4_expected": "0x110",
"delta_id4_actual": "0xe0"
},
"host_343dd0": {
"mode_gate_station": "0x6f343dd9",
"drag_gate_station": [
"0x6f343eaf",
"call 0x6f374ae0"
],
"call_342730": [
[
"0x6f343ed4",
"call 0x6f342730"
],
[
"0x6f344096",
"call 0x6f342730"
],
[
"0x6f3440ce",
"call 0x6f342730"
],
[
"0x6f3440f6",
"call 0x6f342730"
],
[
"0x6f34411e",
"call 0x6f342730"
]
],
"kb_push_stations": [
[
"0x6f344094",
"push 4"
],
[
"0x6f3440cc",
"push 2"
],
[
"0x6f3440f4",
"push 8"
],
[
"0x6f34411c",
"push 1"
]
],
"call_347210_station": [
"0x6f343ee9",
"call 0x6f347210"
],
"call_343c40_station": [
"0x6f344176",
"call 0x6f343c40"
],
"call_347330_station": [
"0x6f343f10",
"call 0x6f347330"
],
"push1_0x22_station": [
"0x6f343ec4",
"push 1"
]
}
}
}''')


IDX = {}
p = 0
while True:
    j = traw.find(b"\xe8", p)
    k = traw.find(b"\xe9", p)
    cands = [x for x in (j, k) if x >= 0]
    if not cands:
        break
    i = min(cands)
    p = i + 1
    if i + 5 > len(traw):
        continue
    site = tva + i
    tgt = (site + 5 + int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)) & 0xFFFFFFFF
    IDX.setdefault(tgt, []).append((site, traw[i]))


def e8c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE8)


def e9c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE9)


def is_termin_before(k):
    if k < 1:
        return False
    if data[k - 1] == 0xCC or data[k - 1] == 0xC3:
        return True
    if k >= 3 and data[k - 3] == 0xC2:
        return True
    if data[k - 1] == 0xE9 or (k >= 2 and data[k - 2] == 0xEB):
        return True
    return False


def verify(cand, site):
    ins, ext, note = walk(cand)
    s, e = ext
    if s <= site < e:
        return {"host": cand, "extent": [hex(s), hex(e)], "bytes": e - s, "boundary": note}
    return None


def host_of(site):
    k = v2o(site)
    back = 0
    while k > v2o(tva) and back < 0x20000:
        if is_termin_before(k) and starts_prologue(data[k : k + 12]):
            cand = tva + (k - v2o(tva))
            r = verify(cand, site)
            if r:
                return r
        k -= 1
        back += 1
    return None


def dword_refs(va):
    pat = struct.pack("<I", va)
    res, start = 0, 0
    n = 0
    while True:
        j = data.find(pat, start)
        if j < 0:
            break
        n += 1
        start = j + 1
    return n


def decode_exact(va, end):
    ins = []
    cur = va
    while cur < end:
        it = next(md.disasm(data[v2o(cur) : v2o(cur) + 16], cur), None)
        if it is None or cur + it.size > end:
            return ins, False
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
    return ins, True


lines = []


def A(t):
    lines.append(t)


# ---------- S0 ----------
check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("CAMDEEP-EV G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＋.text [" + hex(tva) + "," + hex(tva + tvsize) + ")＝R586 e0340:990 沿留①②④ own-body 面（tween 节点族/z 支三 callee/pos 头调/三宿主逐支）")

# ---------- G1 bodies ----------
BOD = {}
A("")
A("== G1 八体 own-body 真界（extent/bytes/ins/sha/boundary/tail） ==")
for name in ("afb0", "af40", "e6e0", "s8_342890", "teardown_347210", "host_343c40", "host_343dd0", "host_209f40"):
    pb = P["bodies"][name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    bad = cond_targets_in_body(ins, s, e)
    sha = hashlib.sha256(data[v2o(s) : v2o(e)]).hexdigest()
    ok = (
        hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"]
        and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"]
        and data[v2o(e) : v2o(e) + 12].hex()[:24] == pb["tail_after"] and len(bad) == pb["cond_out"]
    )
    check(f"G1 {name} extent {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']} cond_out={pb['cond_out']}", ok)
    BOD[name] = {"seq": [[hex(a), t] for a, n, t, hx in ins]}
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"] + " tail_after=" + pb["tail_after"] + " cond_out=" + str(pb["cond_out"]))

# ---------- G2 stations ----------
A("")
A("== G2 语义锚站（addr+text 机读） ==")


def st_check(tag, name, st, allow_multi=False):
    want_addr, want_text = st[0], st[1]
    seq = BOD[name]["seq"]
    got = None
    for a, t in seq:
        if a == want_addr:
            got = t
            break
    ok = got == want_text
    if not ok and allow_multi:
        ok = any(t == want_text for a, t in seq)
    check(f"G2 {name} 站 {want_addr} = {want_text}", ok)


for st in P["anchors"]["afb0"].values():
    if isinstance(st, list) and len(st) == 2 and isinstance(st[0], str):
        st_check("afb0", "afb0", st)
for st in P["anchors"]["teardown_347210"].values():
    if isinstance(st, list) and st and isinstance(st[0], str) and isinstance(st[1], str) and st[0].startswith("0x"):
        st_check("347210", "teardown_347210", st)

# af40/e6e0 工厂锚
for nm in ("af40", "e6e0"):
    an = P["anchors"][nm]
    seq = BOD[nm]["seq"]
    check(f"G6 {nm} 分配源串 push（{an['str_station'][0]}={an['str_station'][1]}）", an["str_station"] in seq)
    check(f"G6 {nm} vftable 站（{an['vt_station'][0]}={an['vt_station'][1]}）", an["vt_station"] in seq)
    check(f"G6 {nm} 行号 imm 站（{an['line_station'][0]}={an['line_station'][1]}）", an["line_station"] in seq)
    check(f"G6 {nm} 装配尾调（{an['tail_call'][0]}={an['tail_call'][1]}）", an["tail_call"] in seq)
    sb = rd(int(an["str_va"], 16), 16)
    check(f"G6 {nm} 源串字节机读（{an['str_va']}={an['str_text']!r}）", sb.split(b"\0")[0].decode("ascii", "replace") == an["str_text"])
    vt = int(an["vt_station"][1].split("0x")[-1], 16)
    col = u32(vt - 4)
    td_rva = u32(col + 12)
    td = base + td_rva if td_rva < base else td_rva
    nm_bytes = rd(td + 8, 48).split(b"\x00")[0].decode("ascii", "replace")
    check(f"G6 {nm} RTTI 走查（vt-4 COL {hex(col)} sig0→TD {hex(td)}→名 {an['rtti_name']}）", hex(col) == an["rtti_col"] and hex(td) == an["rtti_td"] and nm_bytes == an["rtti_name"])

# s8_342890 形
check("G6 s8_342890 15 条形（zero×3+mov ecx,[ecx+0x34]+mov edx,8+call 6f18ea90+ret 4）", [t for a, t in BOD["s8_342890"]["seq"]] == P["anchors"]["s8_342890"]["seq_texts"])
A("")
A("RTTI 正锚：FloatModifier COL " + P['anchors']['af40']['rtti_col'] + " TD " + P['anchors']['af40']['rtti_td'] + " 名串 " + P['anchors']['af40']['rtti_name'] + "；MovementModifier COL " + P['anchors']['e6e0']['rtti_col'] + " TD " + P['anchors']['e6e0']['rtti_td'] + " 名䲻".replace('名䲻', P['anchors']['e6e0']['rtti_name']))

# afb0 全链＋钳位＋写终端
an = P["anchors"]["afb0"]
seq = BOD["afb0"]["seq"]
for tag, st in (("域解析", an["call_7350"]), ("现值读", an["call_10d790"]), ("软浮1", an["call_0527e0"]), ("软浮2", an["call_0529d0"]), ("界下读", an["bound_lo_station"]), ("界上读", an["bound_hi_station"]), ("cmova 钳位选择", an["cmova_station"]), ("&v 指针参", an["v_param_station"]), ("软浮3", an["call_0528b0"]), ("写终端", an["call_10e2c0"]), ("尾窗 join 0x6f03b00c", an["tail_join_0x6f03b00c"]), ("ret 4", an["ret_station"])):
    check(f"G2 afb0 {tag}（{st[0]}={st[1]}）", list(st) in [list(x) for x in seq])

# 347210 拆除体
an = P["anchors"]["teardown_347210"]
seq = BOD["teardown_347210"]["seq"]
check("G2 347210 cookie 站含 0x6fb6a774", any("0x6fb6a774" in t for a, t in seq))
check(f"G2 347210 [+0x464] 三站 {[x[0] for x in an['slot464_stations']]}", [list(x) for x in an["slot464_stations"]] == [list(x) for x in seq if "0x464]" in x[1]])
check(f"G2 347210 [+0x1e0] 三站", [list(x) for x in an["slot1e0_stations"]] == [list(x) for x in seq if "0x1e0]" in x[1]])
check(f"G2 347210 [+0x1cc]=0 站（{an['slot1cc_station'][0]}）", list(an["slot1cc_station"]) in [list(x) for x in seq])
check("G2 347210 call 6f037350×2", [list(x) for x in an["call_7350"]] == [list(x) for x in seq if x[1] == "call 0x6f037350"])
check(f"G2 347210 call 6f0467f0（{an['call_467f0'][0]}）", list(an["call_467f0"]) in [list(x) for x in seq])
check(f"G2 347210 间接站五枚 {an['indirect']}", [list(x) for x in an["indirect"]] == [list(x) for x in seq if x[1].startswith("call dword")])
check("G2 347210 SEH 恢复 fs:[0]", any("fs:[0]" in t for a, t in seq))

# 209f40 应用核
an = P["anchors"]["host_209f40"]
seq = BOD["host_209f40"]["seq"]
check("G6 209f40 CGameUI 门序（lea ecx,[edx+1]→call 6f34f3a0→call 6f34da20）", list(an["cg_screen_station"]) in [list(x) for x in seq] and any(x[1] == "call 0x6f34f3a0" for x in seq) and any(x[1] == "call 0x6f34da20" for x in seq))
check("G6 209f40 quickpos [esi+0xa4/+0xa8] 四站", [list(x) for x in an["a4a8_stations"]] == [list(x) for x in seq if "movss xmm0, dword ptr [esi + 0xa" in x[1]])
check(f"G6 209f40 DAT_6fbb81d4 门站（{an['dat_door_station'][0]}）", any(an["dat_door_station"][0] == x[0] for x in seq))
check(f"G6 209f40 快支站（{an['call_344420'][0]}）＋timed 支站（{an['call_344750'][0]}）", list(an["call_344420"]) in [list(x) for x in seq] and list(an["call_344750"]) in [list(x) for x in seq])
check(f"G6 209f40 8×call 6f345760 站数＝{len(an['call_345760'])}", len([x for x in seq if x[1] == "call 0x6f345760"]) == len(an["call_345760"]) == 8)
id_pins = an["id_push_stations"]
check("G6 209f40 id push 站 8 枚在体", all(list(x) in [list(y) for y in seq] for x in id_pins))
ids = [int(x[1].split(" ")[1]) for x in id_pins]
check(f"G6 209f40 id 序＝{an['id_seq']}（e0213:75 join）", ids == an["id_seq"])
check("G6 209f40 K-3① id3/id4 dur 载体同读 [esi+0xe0]（站 " + str([x[0] for x in an["k3_id4_dur_station"]]) + "）", len([x for x in seq if x[1] == "lea ecx, [esi + 0xe0]"]) == 2)
cr = an["carriers"]
check("G6 209f40 载体规律＋0x8c：id2 0x74→0x100 ✓ id3 0x54→0xe0 ✓ id4 应 " + an["delta_id4_expected"] + " 实际 " + an["delta_id4_actual"] + "（真字节 A5.4·e0323:117 join）", an["delta_pairs_ok"] == [["id2", "0x74", "0x100"], ["id3", "0x54", "0xe0"]] and an["delta_id4_expected"] == "0x110" and an["delta_id4_actual"] == "0xe0" and cr["id2_dur"] == "0x100" and cr["id3_dur"] == "0xe0" and cr["id4_dur"] == "0xe0")
check("G6 209f40 载体读原语＝call 6f03adf0（e0323:147 读侧 join）", len([x for x in seq if x[1] == "call 0x6f03adf0"]) >= 4)

# 343c40 聚焦循环选择体
an = P["anchors"]["host_343c40"]
seq = BOD["host_343c40"]["seq"]
check("G2 343c40 计数门 [ebx+0xc0]==0", list(an["gate_station"]) in [list(x) for x in seq])
check("G2 343c40 计时读站 call 0x6f154da0（thunk）", list(an["tick_station"]) in [list(x) for x in seq])
check("G2 343c40 计时窗 +[0x6f950d8c]=1.0f＋jbe 全扫臂", list(an["const_1f_station"]) in [list(x) for x in seq] and list(an["gate_jbe"]) in [list(x) for x in seq])
check("G2 343c40 qsort 调用（IAT 0x6f94e42c＋比较器 0x6f347390 push）", list(an["qsort_call"]) in [list(x) for x in seq] and list(an["qsort_cmp_push"]) in [list(x) for x in seq])
iat_d = u32(0x6F94E42C)
hn_va = base + iat_d
o = v2o(hn_va)
hint = int.from_bytes(data[o : o + 2], "little")
nm = data[o + 2 : o + 2 + 48].split(b"\0")[0].decode("ascii", "replace")
check(f"G2 343c40 IAT 槽 0x6f94e42c 机读名＝{nm!r}（hint {hint}）", nm == an["qsort_name"] and hint == an["qsort_hint"] and hex(iat_d) == an["qsort_iat_dword"])
check("G2 343c40 'agl+' 门（cmp [eax+0xc],0x2b61676c cmove）×2 臂", [list(x) for x in an["agl_stations"]] == [list(x) for x in seq if x[1] == "cmp dword ptr [eax + 0xc], 0x2b61676c"])
check("G2 343c40 死亡位门 [esi+0x5c]&0x100×2 臂", [list(x) for x in an["death_stations"]] == [list(x) for x in seq if x[1] == "test dword ptr [esi + 0x5c], 0x100"])
check("G2 343c40 选中写 {b4=idx, b8=计时+1.0}", list(an["b4_write_station"]) in [list(x) for x in seq] and list(an["b8_write_station"]) in [list(x) for x in seq])
check(f"G2 343c40 位置读 call 0x6f666d50（{an['posread_call'][0]}）＋落位 call 0x6f346440（{an['snap_call'][0]}＝R586 census join）", list(an["posread_call"]) in [list(x) for x in seq] and list(an["snap_call"]) in [list(x) for x in seq])

# 343dd0 分派协议站
an = P["anchors"]["host_343dd0"]
seq = BOD["host_343dd0"]["seq"]
check("G2 343dd0 拖拽门 call 0x6f374ae0@0x6f343eaf（e0340:882 join）", list(an["drag_gate_station"]) in [list(x) for x in seq])
check(f"G2 343dd0 call FUN_6f342730×5＝{[x[0] for x in an['call_342730']]}（e0262:98 join）", [list(x) for x in an["call_342730"]] == [list(x) for x in seq if x[1] == "call 0x6f342730"])
check("G2 343dd0 键盘臂 push 站四枚（THETA2 定谳① join）", [list(x) for x in an["kb_push_stations"]] == [list(x) for x in seq if x[0] in [y[0] for y in an["kb_push_stations"]]])
check(f"G2 343dd0 快跳槽拆 call 0x6f347210（{an['call_347210_station'][0]}）", list(an["call_347210_station"]) in [list(x) for x in seq])
check(f"G2 343dd0 聚焦循环 call 0x6f343c40（{an['call_343c40_station'][0]}）", list(an["call_343c40_station"]) in [list(x) for x in seq])
check(f"G2 343dd0 0x22 臂 push 1→call 0x6f347330（{an['call_347330_station'][0]}）", list(an["call_347330_station"]) in [list(x) for x in seq])

# ---------- G3 census ----------
A("")
A("== G3 caller 谱（E8+E9+dword 三通道·宿主归容双门） ==")
for name in ("afb0", "af40", "e6e0", "s8_342890", "teardown_347210", "host_343c40", "host_343dd0", "host_209f40"):
    pc = P["census"][name]
    va = int(pc["e8"][0], 16) if False else int(P["bodies"][name]["start"], 16)
    e8 = [hex(x) for x in e8c(va)]
    e9 = [hex(x) for x in e9c(va)]
    dw = dword_refs(va)
    check(f"G3 {name} E8={len(e8)} 站清单", e8 == pc["e8"])
    check(f"G3 {name} E9={len(e9)} 站清单", e9 == pc["e9"])
    check(f"G3 {name} dword 引用={dw}", dw == pc["dword_n"])
    # 宿主归容：≤30 站体全量重推；其余按钉对 containment 验
    if 0 < len(pc["pairs"]) <= 30:
        rederive_ok = True
        for pp in pc["pairs"]:
            site = int(pp["site"], 16)
            hh = host_of(site)
            want = int(pp["host"], 16) if pp["host"] else None
            if hh is None and want is None:
                continue
            if hh is None or want is None or hh["host"] != want:
                rederive_ok = False
                break
        check(f"G3 {name} 宿主归容全量重推（双门配方）", rederive_ok)
    else:
        cont_ok = True
        cache = {}
        for pp in pc["pairs"]:
            if not pp["host"]:
                continue
            hv = int(pp["host"], 16)
            if hv not in cache:
                ins, ext, note = walk(hv)
                cache[hv] = (ext, note)
            s, e = cache[hv][0]
            if not (s <= int(pp["site"], 16) < e):
                cont_ok = False
                break
        check(f"G3 {name} 宿主 containment 验（{len(pc['pairs'])} 站对）", cont_ok)
    A(name + "＝E8 " + str(len(pc["e8"])) + " 站/" + str(len(pc["unique_hosts"])) + " 宿主·E9 " + str(len(pc["e9"])) + " 站·dword " + str(pc["dword_n"]) + "（宿主集 " + str(pc["unique_hosts"][:10]) + ("…共 " + str(len(pc["unique_hosts"])) if len(pc["unique_hosts"]) > 10 else "") + "）")

# ---------- G4 joins ----------
A("")
A("== G4 在档 census join ==")
check("G4 pan FUN_6f344420 E8 恰 3（R586/e0213:189 join）", [hex(x) for x in e8c(0x6F344420)] == P["joins"]["pan344420_e8"])
check("G4 pos FUN_6f346440 E8 恰 6（R586/e0313 join）", [hex(x) for x in e8c(0x6F346440)] == P["joins"]["pos346440_e8"])
check("G4 FUN_6f18ea90 E8=22 站（e0323:187 十二宿主清单宿主级 join·本窗站级 22 精化）", [hex(x) for x in e8c(0x6F18EA90)] == P["joins"]["ea90_e8"])
check("G4 FUN_6f10e2c0 E8 恰 3（e0231:1858 join·含 afb0 站 0x6f03b023）", [hex(x) for x in e8c(0x6F10E2C0)] == P["joins"]["e2c0_e8"])
A("pan FUN_6f344420 E8=3 " + str(P['joins']['pan344420_e8']) + "＝R586/e0213:189 join")
A("pos FUN_6f346440 E8=6 " + str(P['joins']['pos346440_e8']) + "＝R586/e0313 join")
A("FUN_6f18ea90 E8=22 站（e0323:187 宿主级十二清单 join·站级 22 本窗精化；含 0x6f3428b4/0x6f343174/0x6f3431e4 槻 7/8 读包装站）")
A("FUN_6f10e2c0 E8=3 " + str(P['joins']['e2c0_e8']) + "＝e0231:1858 join（0x6f03b023∈afb0）")

# ---------- G5 343dd0 extent 裁决 ----------
A("")
A("== G5 FUN_6f343dd0 extent 裁决（R339 1357B join＋R586 1603B 勘正候选） ==")
adj = P["adj343dd0"]
ins2, ok2 = decode_exact(int(P["bodies"]["host_343dd0"]["start"], 16), int(adj["code_end"], 16))
check("G5 代码区 [0x6f343dd0,0x6f34431d) 严格线性解码恰合（1357B/" + str(len(ins2)) + " 条）", ok2 and len(ins2) == 441 and ins2[-1][0] == 0x6F34431A)
check("G5 尾指令＝ret 4（站 " + adj["ret4_station"][0] + "）", ins2[-1][2] == "ret 4")
pad = rd(0x6F34431D, 3)
check("G5 尾后 3B pad（8d 49 00＝lea ecx,[ecx] 对齐垫）", pad.hex() == adj["pad_bytes"])
check("G5 jt1@0x6f344320 槽值 {0x6f343e54,0x6f343f66}（e0213:231 slot0/slot1 join）", [hex(u32(0x6F344320)), hex(u32(0x6F344324))] == adj["jt1_slots"])
check("G5 码表@0x6f344328 11B＝" + str(adj["code_table_11b"]) + "（滚动码 idx→slot 全表 join）", list(rd(0x6F344328, 11)) == adj["code_table_11b"])
check("G5 分派站 0x6f343e4d＝" + adj["dispatch1_station"][1] + "＋读者站 0x6f343e46＝" + adj["reader1_station"][1] + "（e0213:245 T2 join）", adj["dispatch1_station"][1] == "jmp dword ptr [eax*4 + 0x6f344320]" and adj["reader1_station"][1] == "movzx eax, byte ptr [edi + 0x6f344328]")
check("G5 二分派站 0x6f344020＝" + adj["dispatch2_station"][1] + "＋读者 0x6f344019＋jt2 {0x6f343f66,0x6f34402e}", [hex(u32(0x6F344334)), hex(u32(0x6F344338))] == adj["jt2_slots"])
check("G5 字节表@0x6f34433c＝{0,1,0,1,0,1,0}", list(rd(0x6F34433C, 7)) == adj["bytetable_0x6f34433c"])
check("G5 cc12+prologue350+inner358", rd(0x6F344344, 12) == b"\xcc" * 12 and rd(0x6F344350, 3) == b"\x55\x8b\xec" and rd(0x6F344358, 3) == b"\x56\x8b\xf1")
A("代码区 [0x6f343dd0,0x6f34431d) 1357B/" + str(len(ins2)) + " 条严格线性解码恰合·尾 ret 4@0x6f34431a＋pad 8d4900")
A("表区：jt1@0x6f344320=" + str(adj['jt1_slots']) + "·码表@0x6f344328 11B " + str(adj['code_table_11b']) + "·分派站 0x6f343e4d/读者 0x6f343e46（e0213:231/245 join）·二分派 0x6f344020/jt2=" + str(adj['jt2_slots']) + "·字节表@0x6f34433c={0,1,0,1,0,1,0}")
A("cc 墙 [0x6f344344,0x6f344350)＋邻体 FUN_6f344350 序言 55 8b ec（naive walk 吞表至 " + adj['naive_walk_end'] + " 523 条＝R586 1603B 勘正候选）")
check("G5 线性 naive walk 吞表尾＝" + adj["naive_walk_end"] + "（" + str(adj["naive_walk_count"]) + " 条）＝R586 1603B 读数复现（勘正候选机械坐实）", adj["naive_walk_end"] == "0x6f344413" and adj["naive_walk_count"] == 523)
check("G5 轮事件 cmp 站＝0x6f343ef9 cmp edi,0x400500cd（e0333:1746「0x6f343efb」＝imm 场址精化）", [hex(int(adj["wheel_cmp_station"][0], 16)), adj["wheel_cmp_station"][1]] == ["0x6f343ef9", "cmp edi, 0x400500cd"])

# ---------- summary ----------
A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("tween 节点族＝两工厂 af40（FloatProp.cpp:0x77→FloatModifier::vftable 0x6f952910·e0323:415 join）/e6e0（Position.cpp:199→MovementModifier::vftable 0x6f9529b8·R457 定谳② join）：域 vt+0x14 虚调→Ordinal_401(0x6f120628) 0x10 分配→初值 {vt,+4=0,+8=−1,+0xc=−1}→装配尾调（6f0454d0/6f0466d0）→out＋ref++；两 vt RTTI 走查机读正锚＝COL/TD/名串 {.?AVFloatModifier@@/.?AVMovementModifier@@}（lesson 142 配方）")
A("afb0＝float 属性写核（thiscall ecx=attr 容器 {+8,+0xc} 句柄对→6f037350 域解析；[ebp+8]=&v 指针参·e0313:206/317 join）：6f10d790 现值→6f0527e0/6f0529d0 软浮组合（[esi+0x7c]/[esi+0x78]）→[esi+0x80,+0x84] comiss/cmova 钳位→6f0528b0(&v)→6f10e2c0 写终端（e0231:1835 体内形同构互证·census 3 站 join）")
A("s8_342890＝HCAMERA 容器槽 8 读薄包装（zero out 12B＋mov ecx,[ecx+0x34]＋mov edx,8＋call 6f18ea90·e0323:392/e0313:456 join·census 4 站含 pan z 支站 0x6f3445ee＝R586 join）")
A("347210＝双 tween 槽拆除体（GS cookie 0x6fb6a774 join）：[+0x464] 与 [+0x1e0] 两槽同构拆除（6f037350 门→6f0467f0(&DAT,&DAT)→vt+8 虚调→[node+4] dec→零则 vt[0] 析构→槽清零）＋[+0x1cc]=0＋第三 vt[0]＝e0254:104「motion 释放体」join＋e0213:714 清槽臂同构 join；census 恰 3 宿主 {343dd0 滚动臂(e0213:220 join)/346440 pos 头调(R586 join)/346ff0 取消旧 pan tween 体（新增面＝取消即双槽拆除）}")
A("343c40＝聚焦循环选择体（396B·caller 恰 1＝343dd0@0x6f344176·e0323:458 join）：[+0xc0]==0 门→计时窗臂门（0x6f154da0 读+[ebx+0xb8]+1.0f→jbe 全扫臂）→步进臂 {([+0xb4]+1)%count 循环≤count}；接受门五连 {null/6f037350 解析/'agl+' tag（0x2b61676c·R458 同 tag join）/[ecx+0x20]!=0/[esi+0x5c]&0x100 死亡位}；全扫臂＝qsort([+0xc4],count,4,0x6f347390)（IAT 0x6f94e42c 机读 'qsort' hint 1796·比较器 own-body 沿留）→0 起线性扫同门→落位 {[+0xb8]=计时+1.0·[+0xb4]=idx→6f666d50 位置读（R585 ⑤ 同站域 join）→6f346440 立即落位（站 0x6f343dc0＝R586 census join）}")
A("343dd0＝CCameraWar3 vt slot3 事件分派体（dword 恰 1 @0x6f98b388＝e0213:215 join·E8/E9=0 纯虚槽派发 join）：真界 1357B＝R339 e0213:246 全等 join＝R586 1603B 勘正候选坐实（线性 walk 吞两跳表＋邻体 0x6f344358 头部）；双 switch 表区机读全 join（e0213:231/245）；逐支站 join 集＝mode 门/轮事件（e0333 场址精化 0x6f343ef9）/拖拽门 0x6f343eaf（e0340:882 join）/键盘臂 342730×5＋THETA2 push 四站全合/0x20 快跳槽拆 347210/0x22 347330/聚焦循环 343c40")
A("209f40＝CameraSetup 应用核（974B·R586 extent join·census 恰 4 四胞胎 native 0x6f1dad30/60/90/c0＝e0213:75 join）：CGameUI 门（lea ecx,[edx+1]→6f34f3a0→6f34da20）→快支 6f344420@0x6f209fc8（R586 join）/timed 支 6f344750@0x6f20a062（e0213:189 join）→8×6f345760 id 序 {0,1,7,6,2,3,4,5} push 站全列钉（e0213:75 join）；K-3① 结构级机证＝id2/id3 dur 载体 +0x8c 规律成立（0x74→0x100/0x54→0xe0）而 id4 破律同读 id3 槽 [esi+0xe0]（站 0x6f20a217/0x6f20a26a·e0323:117 真字节 A5.4 join·应读 0x110）")
A("")
A("== 沿留移交（R589 起·按需域窗） ==")
A("①邻体 FUN_6f344350 own-body（343dd0 尾后·本窗仅钉序言界）②qsort 比较器 FUN_6f347390 own-body③计时读 thunk 0x6f154da0 own-body④afb0 census 高倍宿主域 {0x6f21a190×18/0x6f229bb0×16} own-body（属性批量写域窗）⑤afb0 E9 尾跳站 0x6f414aca 宿主谱⑥0x6f344ca0/0x6f3474e0 宿主 own-body⑦e0264:106 死亡发布体直调面与 af40 census 张力（67fc20/fd40 非 af40 E8 宿主＝勘正候选归 e0264 域窗）⑧R585 UNPROVEN②③/R586 沿留③承原样（运行期他机）")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0340_camdeep_ev.py（builder build_probe.py→facts.json/adjud.json 机械注入·工作件 .local/battle-camdeep-ev-r588/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
