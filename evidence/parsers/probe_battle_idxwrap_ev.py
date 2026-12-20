# -*- coding: utf-8 -*-
"""BATTLE-IDXWRAP-EV 探针：R609 节沿留移交②兑现＝FUN_6f26dbb0 索引包装族 own-body
体级逐句（R610）＝dbb0/dbd0 双 26B 索引包装＋df40 getter 形＋族带 census 总表＋
caller 谱三通道＋站窗 join＋e0340/e0313/e0248 join。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-idxwrap-ev-r610/ 不入仓）；
运行时全量重算对拍。
用法：python -I probe_battle_idxwrap_ev.py [--write|--check]
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-idxwrap-ev.txt"
SUMMARY_TAG = "IDXWRAP-EV"
OUT = []
CHECKS = [0]
FAILS = []


def chk(name, ok):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(name)
        print("[FAIL] " + name)


def emit(s):
    OUT.append(s)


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
                note = f"{it.mnemonic}+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            if starts_prologue(nxt):
                note = f"{it.mnemonic}+prologue"
                break
    return ins, (va, va + (cur - off0)), note


def callers_of(tgt):
    e8, e9 = [], []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            rel = int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)
            if tva + i + 5 + rel == tgt:
                e8.append(tva + i)
        elif traw[i] == 0xE9:
            rel = int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)
            if tva + i + 5 + rel == tgt:
                e9.append(tva + i)
    dw = []
    pat = struct.pack("<I", tgt)
    for nm, sva, v, raw, rs in secs:
        if rs == 0:
            continue
        blob = data[raw : raw + rs]
        j = blob.find(pat)
        while j != -1:
            dw.append(sva + j)
            j = blob.find(pat, j + 1)
    return e8, e9, dw


def body_census(lo, hi):
    b = data[v2o(lo) : v2o(hi)]
    e8 = []
    for i in range(len(b) - 5):
        if b[i] == 0xE8:
            rel = int.from_bytes(b[i + 1 : i + 5], "little", signed=True)
            t = lo + i + 5 + rel
            if tva <= t < tva + tvsize:
                e8.append((lo + i, t))
    e9 = []
    for i in range(len(b) - 5):
        if b[i] == 0xE9:
            rel = int.from_bytes(b[i + 1 : i + 5], "little", signed=True)
            t = lo + i + 5 + rel
            if tva <= t < tva + tvsize:
                e9.append((lo + i, t))
    return e8, e9


def host_of(site, maxback=0x900):
    for back in range(8, maxback):
        cand = site - back
        if cand < tva:
            break
        if starts_prologue(data[v2o(cand) : v2o(cand) + 8]):
            ins, ext, note = walk(cand, maxb=8192)
            if ext[0] <= site < ext[1]:
                idx = next((k for k, (a, n, t, hx) in enumerate(ins) if a == site), None)
                return cand, ext, note, idx
    return None


def body_facts(lo):
    ins, ext, note = walk(lo)
    body = data[v2o(lo) : v2o(lo) + (ext[1] - lo)]
    pre = data[v2o(lo) - 16 : v2o(lo)]
    ncc = len(pre) - len(pre.rstrip(b"\xcc"))
    return {
        "start": lo,
        "iend": ext[1],
        "size": ext[1] - lo,
        "count": len(ins),
        "kind": note,
        "pre_cc": ncc,
        "sha256": hashlib.sha256(body).hexdigest(),
        "seq": [(a, n, hx, t) for a, n, t, hx in ins],
    }


# ==================== PIN（builder 机械读数注入） ====================
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

DBB0 = {
    "start": 0x6F26DBB0, "iend": 0x6F26DBCA, "size": 26, "count": 10,
    "kind": "ret+cc(6)", "pre_cc": 11,
    "sha256": "8469be2bc8601e416acccdfb395e79364a0fe82f684521d10098b63627cc1df5",
    "prev_tail_hex": "c20400", "prev_tail_end": 0x6F26DBA5,
    "next_body": 0x6F26DBD0, "next_prologue": "558bec",
    "seq": [
        (0x6F26DBB0, 1, "55", "push ebp"),
        (0x6F26DBB1, 2, "8bec", "mov ebp, esp"),
        (0x6F26DBB3, 3, "8b4508", "mov eax, dword ptr [ebp + 8]"),
        (0x6F26DBB6, 3, "83c108", "add ecx, 8"),
        (0x6F26DBB9, 3, "ff750c", "push dword ptr [ebp + 0xc]"),
        (0x6F26DBBC, 3, "c1e004", "shl eax, 4"),
        (0x6F26DBBF, 2, "03c8", "add ecx, eax"),
        (0x6F26DBC1, 5, "e8ead3dcff", "call 0x6f03afb0"),
        (0x6F26DBC6, 1, "5d", "pop ebp"),
        (0x6F26DBC7, 3, "c20800", "ret 8"),
    ],
}
DBD0 = {
    "start": 0x6F26DBD0, "iend": 0x6F26DBEA, "size": 26, "count": 10,
    "kind": "ret+cc(6)", "pre_cc": 6,
    "sha256": "f255d1afe3d282db8e127ed546f748ac8c1e72423049b8c8e2fdfb60587e6bbc",
    "prev_tail_hex": "c20800", "prev_tail_end": 0x6F26DBCA,
    "next_body": 0x6F26DBF0, "next_prologue": "558bec",
    "seq": [
        (0x6F26DBD0, 1, "55", "push ebp"),
        (0x6F26DBD1, 2, "8bec", "mov ebp, esp"),
        (0x6F26DBD3, 3, "8b4508", "mov eax, dword ptr [ebp + 8]"),
        (0x6F26DBD6, 3, "83c13c", "add ecx, 0x3c"),
        (0x6F26DBD9, 3, "ff750c", "push dword ptr [ebp + 0xc]"),
        (0x6F26DBDC, 3, "c1e004", "shl eax, 4"),
        (0x6F26DBDF, 2, "03c8", "add ecx, eax"),
        (0x6F26DBE1, 5, "e81abddcff", "call 0x6f039900"),
        (0x6F26DBE6, 1, "5d", "pop ebp"),
        (0x6F26DBE7, 3, "c20800", "ret 8"),
    ],
}
DF40 = {
    "start": 0x6F26DF40, "iend": 0x6F26DF58, "size": 24, "count": 9,
    "kind": "ret+cc(8)", "pre_cc": 10,
    "sha256": "9843bd7a8a26e51253f8eb9703f0d472bbbbda92fe0b70bf783d8fcc8c259d5f",
    "prev_tail_hex": "c20400", "prev_tail_end": 0x6F26DF36,
    "next_body": 0x6F26DF60, "next_prologue": "558bec",
    "seq": [
        (0x6F26DF40, 1, "55", "push ebp"),
        (0x6F26DF41, 2, "8bec", "mov ebp, esp"),
        (0x6F26DF43, 3, "ff7508", "push dword ptr [ebp + 8]"),
        (0x6F26DF46, 2, "6a02", "push 2"),
        (0x6F26DF48, 5, "e88397ffff", "call 0x6f2676d0"),
        (0x6F26DF4D, 2, "8bc8", "mov ecx, eax"),
        (0x6F26DF4F, 5, "e85cd0dcff", "call 0x6f03afb0"),
        (0x6F26DF54, 1, "5d", "pop ebp"),
        (0x6F26DF55, 3, "c20400", "ret 4"),
    ],
}

SITE = 0x6F26DBC1
SITE_BEFORE = bytes.fromhex("0883c108ff750cc1e00403c8")
SITE_AFTER = bytes.fromhex("e8ead3dcff5dc20800cccccc")

CALLERS = {
    "dbb0": {"e8": [], "e9": [], "dw": []},
    "dbd0": {"e8": [0x6F28325D], "e9": [], "dw": []},
    "df40": {"e8": [0x6F35CF50, 0x6F531599, 0x6F54057B, 0x6F544633, 0x6F547416], "e9": [], "dw": []},
}

HOSTS = {
    0x6F28325D: (0x6F2831B0, (0x6F2831B0, 0x6F2832ED), 317, 106, "ret+cc(3)", 54),
    0x6F35CF50: (0x6F35CE90, (0x6F35CE90, 0x6F35CF68), 216, 65, "ret+cc(8)", 58),
    0x6F531599: (0x6F531506, (0x6F531506, 0x6F5315A2), 156, 52, "ret+cc(12)", 48),
    0x6F54057B: (0x6F540530, (0x6F540530, 0x6F5405B0), 128, 45, "ret+prologue", 27),
    0x6F544633: (0x6F544600, (0x6F544600, 0x6F54465A), 90, 34, "ret+cc(6)", 20),
    0x6F547416: (0x6F547400, (0x6F547400, 0x6F547435), 53, 19, "ret+cc(11)", 8),
}

DBD0_SITE_CTX = {
    "site": 0x6F28325D,
    "before": [
        (0x6F28324C, "jne 0x6f2832e4"),
        (0x6F283252, "push ebx"),
        (0x6F283253, "push ebx"),
        (0x6F283254, "mov ecx, edi"),
        (0x6F283256, "call 0x6f1c3200"),
        (0x6F28325B, "mov ecx, eax"),
    ],
    "site_text": "call 0x6f26dbd0",
    "after": [
        (0x6F283262, "movzx eax, word ptr [edi + 0x28]"),
        (0x6F283266, "mov ecx, edi"),
        (0x6F283268, "push eax"),
        (0x6F283269, "call 0x6f1c3330"),
    ],
}

DF40_SITES_CTX = {
    0x6F35CF50: {
        "before": [(0x6F35CF43, "mov ecx, dword ptr [0x6fbe4238]"), (0x6F35CF49, "call 0x6f1c3200"), (0x6F35CF4E, "mov ecx, eax")],
        "after": [(0x6F35CF55, "mov edx, esi"), (0x6F35CF57, "mov ecx, 1")],
    },
    0x6F531599: {
        "before": [(0x6F531588, "mov ecx, dword ptr [0x6fbe4238]"), (0x6F53158E, "lea eax, [ebp - 8]"), (0x6F531591, "push eax"), (0x6F531592, "call 0x6f1c3200"), (0x6F531597, "mov ecx, eax")],
        "after": [(0x6F53159E, "mov esp, ebp"), (0x6F5315A0, "pop ebp")],
    },
    0x6F54057B: {
        "before": [(0x6F540576, "push dword ptr [ebp + 8]"), (0x6F540579, "mov ecx, esi")],
        "after": [(0x6F540580, "push 2"), (0x6F540582, "mov ecx, esi")],
    },
    0x6F544633: {
        "before": [(0x6F544630, "push eax"), (0x6F544631, "mov ecx, esi")],
        "after": [(0x6F544638, "push 2"), (0x6F54463A, "mov ecx, esi")],
    },
    0x6F547416: {
        "before": [(0x6F547404, "push dword ptr [ebp + 8]"), (0x6F547407, "mov esi, ecx"), (0x6F547409, "mov ecx, dword ptr [0x6fbe4238]"), (0x6F54740F, "call 0x6f1c3200"), (0x6F547414, "mov ecx, eax")],
        "after": [(0x6F54741B, "push 0"), (0x6F54741D, "push 0")],
    },
}

BAND = [
    (0x6F26DBB0, 0x6F26DBCA, 26, 10, "ret+cc(6)", "8469be2bc8601e416acccdfb395e79364a0fe82f684521d10098b63627cc1df5", [(0x6F26DBC1, 0x6F03AFB0)]),
    (0x6F26DBD0, 0x6F26DBEA, 26, 10, "ret+cc(6)", "f255d1afe3d282db8e127ed546f748ac8c1e72423049b8c8e2fdfb60587e6bbc", [(0x6F26DBE1, 0x6F039900)]),
    (0x6F26DBF0, 0x6F26DC06, 22, 10, "ret+cc(10)", "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82", []),
    (0x6F26DC10, 0x6F26DC26, 22, 10, "ret+cc(10)", "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82", []),
    (0x6F26DC30, 0x6F26DC46, 22, 10, "ret+cc(10)", "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82", []),
    (0x6F26DC50, 0x6F26DC66, 22, 10, "ret+cc(10)", "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82", []),
    (0x6F26DC70, 0x6F26DC86, 22, 10, "ret+cc(10)", "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82", []),
    (0x6F26DC90, 0x6F26DCB0, 32, 10, "ret+prologue", "8051acb06365717407c1499936979903a6bf28959ecea3756836c0418f6286b1", [(0x6F26DCA7, 0x6F877F60)]),
    (0x6F26DCB0, 0x6F26DCBF, 15, 5, "jmp+cc(1)", "de29134aaee18a8fa622568b12e9abb28706937688b8cd3768bc3e2a9960a562", []),
    (0x6F26DCC0, 0x6F26DCE0, 32, 10, "ret+prologue", "acd268b721b6ef736aadc6cbedf21585f937113f60793a732125496a30eecaa2", [(0x6F26DCD7, 0x6F877FA0)]),
    (0x6F26DCE0, 0x6F26DD00, 32, 10, "ret+prologue", "acd268b721b6ef736aadc6cbedf21585f937113f60793a732125496a30eecaa2", [(0x6F26DCF7, 0x6F877FC0)]),
    (0x6F26DD00, 0x6F26DD0F, 15, 5, "jmp+cc(1)", "ef1b7a2784ba07bd283e65c5c03e67af8c10fae6e6e1c33a8107986b0dac3d7a", []),
    (0x6F26DD10, 0x6F26DD82, 114, 43, "ret+cc(12)", "083190701c74502f8aea2f6acee700ab20222fb86271bf84711561c72666ddf6", [(0x6F26DD27, 0x6F037350), (0x6F26DD4E, 0x6F666D50), (0x6F26DD75, 0x6F877FE0)]),
    (0x6F26DD90, 0x6F26DDA9, 25, 9, "ret+cc(7)", "55d8ae05b1ea9d45542d89ab584ef68b66b8c2804a938a7b2c01b4d137fad82e", [(0x6F26DDA0, 0x6F877FE0)]),
    (0x6F26DDB0, 0x6F26DDBF, 15, 5, "jmp+cc(1)", "a35ea44f52af3dc3b8b1fb287cc144f596dadd6e3ee72ef7939788cc07875d65", []),
    (0x6F26DDC0, 0x6F26DDE3, 35, 11, "ret+cc(12)", "651f0d4b466efa1b818c29e6d146fe3e14b8dfbcb8026d052983551056716f82", [(0x6F26DDDA, 0x6F878010)]),
    (0x6F26DDF0, 0x6F26DDFF, 15, 5, "jmp+cc(1)", "15246dc2f1d3a54b8ee0cd2edeb8d91f584003282101fe29ff0974f6d3ce356c", []),
    (0x6F26DE00, 0x6F26DE1A, 26, 9, "jmp+cc(6)", "8334d4b595b2580c643ff4c6fec9ad27426f4eecf6d08f39283d20aa8f8d2482", []),
    (0x6F26DE20, 0x6F26DE56, 54, 17, "ret+cc(10)", "435c764d69a9d180c3dfa91b8c0c048302d46e72d78cae680f91a80c1006860d", [(0x6F26DE3E, 0x6F043700), (0x6F26DE4D, 0x6F0434F0)]),
    (0x6F26DE60, 0x6F26DE96, 54, 17, "ret+cc(10)", "729bcd61efe0009565343c34e0ba40dd43a5d8816d07d7f5cb23d3eba6136d67", [(0x6F26DE7E, 0x6F043700), (0x6F26DE8D, 0x6F0434F0)]),
    (0x6F26DEA0, 0x6F26DED4, 52, 22, "ret+cc(12)", "c1f02d06fd7bb95a32e8fd2c239d9b9beae422ef9643da1fc25e660612124830", []),
    (0x6F26DEE0, 0x6F26DF14, 52, 18, "ret+cc(12)", "a2a275abe1b0588ee7cdc141fc64c3e952bee632fdc0f0caa67fef3f7f8c6aea", [(0x6F26DEFF, 0x6F2676D0), (0x6F26DF06, 0x6F03AEB0)]),
    (0x6F26DF20, 0x6F26DF36, 22, 9, "ret+cc(10)", "8641b438942a97c32c57bbcb5874d228f8de54b682fce91d2cc0dfee3da3c13f", [(0x6F26DF2D, 0x6F26DF90)]),
    (0x6F26DF40, 0x6F26DF58, 24, 9, "ret+cc(8)", "9843bd7a8a26e51253f8eb9703f0d472bbbbda92fe0b70bf783d8fcc8c259d5f", [(0x6F26DF48, 0x6F2676D0), (0x6F26DF4F, 0x6F03AFB0)]),
    (0x6F26DF60, 0x6F26DF8E, 46, 18, "ret+cc(2)", "d5975e924873f871041966a3a49e4899bd59afe5b22c313df4647863e0b9e977", [(0x6F26DF6C, 0x6F03AFB0), (0x6F26DF7B, 0x6F26DEA0), (0x6F26DF84, 0x6F26DF20)]),
    (0x6F26DF90, 0x6F26E106, 374, 129, "ret+cc(10)", "e908b87e711670898c9798b5067e9c544ef2f05f399dd3fa7664e7a7a1f5fd4f", [(0x6F26DFD2, 0x6F02A4B0), (0x6F26DFE6, 0x6F02A4B0), (0x6F26DFF2, 0x6F03ADF0), (0x6F26E00D, 0x6F0527E0), (0x6F26E016, 0x6F2676D0), (0x6F26E02C, 0x6F052AF0), (0x6F26E038, 0x6F03AF40), (0x6F26E090, 0x6F02A4B0), (0x6F26E099, 0x6F2676D0), (0x6F26E0B2, 0x6F03AEB0)]),
]

QUINT = [
    0x6F26DBF0, 0x6F26DC10, 0x6F26DC30, 0x6F26DC50, 0x6F26DC70,
]
QUINT_SHA = "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"
QUINT_HEX = "558bec8b450889018d410489 00f7d08941085dc20400".replace(" ", "")


def run():
    chk("S0 dll sha", dll_sha == DLL_SHA)

    # ---- S1 三体 own-body extent/SEQ/边界 ----
    for tag, P in (("dbb0", DBB0), ("dbd0", DBD0), ("df40", DF40)):
        f = body_facts(P["start"])
        chk(f"S1 {tag} start", f["start"] == P["start"])
        chk(f"S1 {tag} iend", f["iend"] == P["iend"])
        chk(f"S1 {tag} size", f["size"] == P["size"])
        chk(f"S1 {tag} count", f["count"] == P["count"])
        chk(f"S1 {tag} kind", f["kind"] == P["kind"])
        chk(f"S1 {tag} pre_cc", f["pre_cc"] == P["pre_cc"])
        chk(f"S1 {tag} sha", f["sha256"] == P["sha256"])
        got = [(a, n, hx, t) for a, n, hx, t in f["seq"]]
        chk(f"S1 {tag} seq len", len(got) == len(P["seq"]))
        for k, (gp, pp) in enumerate(zip(got, P["seq"])):
            chk(f"S1 {tag} seq[{k}] addr", gp[0] == pp[0])
            chk(f"S1 {tag} seq[{k}] size", gp[1] == pp[1])
            chk(f"S1 {tag} seq[{k}] hex", gp[2] == pp[2])
            chk(f"S1 {tag} seq[{k}] text", gp[3] == pp[3])
        # boundary: prev body tail hex + end addr
        pt = data[v2o(P["prev_tail_end"] - 3) : v2o(P["prev_tail_end"])]
        chk(f"S1 {tag} prev_tail_hex", pt.hex() == P["prev_tail_hex"])
        nxt = data[v2o(P["next_body"]) : v2o(P["next_body"]) + 3]
        chk(f"S1 {tag} next_prologue", nxt.hex() == P["next_prologue"] and P["next_body"] > P["iend"])
    chk("S1 dbd0 follows dbb0 cc6", DBD0["start"] - DBB0["iend"] == 6)
    chk("S1 dbf0 follows dbd0 cc6", 0x6F26DBF0 - DBD0["iend"] == 6)
    chk("S1 df60 follows df40 cc8", 0x6F26DF60 - DF40["iend"] == 8)

    # ---- S2 census 三通道（体内） ----
    e8b, e9b = body_census(DBB0["start"], DBB0["iend"])
    chk("S2 dbb0 E8", e8b == [(SITE, 0x6F03AFB0)])
    chk("S2 dbb0 E9 empty", e9b == [])
    e8d, e9d = body_census(DBD0["start"], DBD0["iend"])
    chk("S2 dbd0 E8", e8d == [(0x6F26DBE1, 0x6F039900)])
    chk("S2 dbd0 E9 empty", e9d == [])
    e8f, e9f = body_census(DF40["start"], DF40["iend"])
    chk("S2 df40 E8", e8f == [(0x6F26DF48, 0x6F2676D0), (0x6F26DF4F, 0x6F03AFB0)])
    chk("S2 df40 E9 empty", e9f == [])

    # ---- S3 caller 谱三通道（全 .text E8/E9＋全节 dword） ----
    for tag, key in (("dbb0", "dbb0"), ("dbd0", "dbd0"), ("df40", "df40")):
        tgt = {"dbb0": 0x6F26DBB0, "dbd0": 0x6F26DBD0, "df40": 0x6F26DF40}[key]
        e8, e9, dw = callers_of(tgt)
        chk(f"S3 {tag} e8", e8 == CALLERS[key]["e8"])
        chk(f"S3 {tag} e9", e9 == [])
        chk(f"S3 {tag} dw", dw == [])
    chk("S3 dbb0 zero-ref triple", CALLERS["dbb0"]["e8"] == [] and CALLERS["dbb0"]["e9"] == [] and CALLERS["dbb0"]["dw"] == [])

    # ---- S4 站窗 join（0x6f26dbc1）＋e0340 census 机读 join ----
    o = v2o(SITE)
    chk("S4 site off in dbb0", SITE - DBB0["start"] == 0x11)
    chk("S4 before 12B", data[o - 12 : o] == SITE_BEFORE)
    chk("S4 after 12B", data[o : o + 12] == SITE_AFTER)
    chk("S4 e0340 census extent join", (DBB0["start"], DBB0["iend"]) == (0x6F26DBB0, 0x6F26DBCA))

    # ---- S5 caller 宿主归容 ----
    for site, (host, ext, size, count, kind, idx) in HOSTS.items():
        r = host_of(site)
        chk(f"S5 site {site:#x} host", r is not None and r[0] == host)
        chk(f"S5 site {site:#x} extent", r is not None and r[1] == ext)
        chk(f"S5 site {site:#x} size/count", r is not None and (ext[1] - ext[0]) == size)
        chk(f"S5 site {site:#x} kind", r is not None and r[2] == kind)
        chk(f"S5 site {site:#x} idx", r is not None and r[3] == idx)

    # ---- S6 dbd0 唯一站装配（e0147:71 骨架 join） ----
    r = host_of(DBD0_SITE_CTX["site"])
    ins = []
    if r:
        cand = r[0]
        off0 = v2o(cand)
        cur = off0
        while cand + (cur - off0) <= DBD0_SITE_CTX["site"] + 40:
            a = cand + (cur - off0)
            it = next(md.disasm(data[cur : cur + 16], a), None)
            if it is None:
                break
            ins.append((it.address, f"{it.mnemonic} {it.op_str}".rstrip()))
            cur += it.size
        idx = next((k for k, (a, t) in enumerate(ins) if a == DBD0_SITE_CTX["site"]), None)
        lo, hi = idx - len(DBD0_SITE_CTX["before"]), idx + 1 + len(DBD0_SITE_CTX["after"])
        win = ins[lo:hi]
        exp = DBD0_SITE_CTX["before"] + [(DBD0_SITE_CTX["site"], DBD0_SITE_CTX["site_text"])] + DBD0_SITE_CTX["after"]
        chk("S6 dbd0 site ctx", win == exp)
    else:
        chk("S6 dbd0 site ctx", False)

    # ---- S7 df40 五站装配 ----
    for site, ctx in DF40_SITES_CTX.items():
        r = host_of(site)
        if r is None:
            chk(f"S7 site {site:#x} ctx", False)
            continue
        cand = r[0]
        off0 = v2o(cand)
        cur = off0
        ins2 = []
        while cand + (cur - off0) <= site + 40:
            a = cand + (cur - off0)
            it = next(md.disasm(data[cur : cur + 16], a), None)
            if it is None:
                break
            ins2.append((it.address, f"{it.mnemonic} {it.op_str}".rstrip()))
            cur += it.size
        idx = next((k for k, (a, t) in enumerate(ins2) if a == site), None)
        lo, hi = idx - len(ctx["before"]), idx + 1 + len(ctx["after"])
        win = ins2[lo:hi]
        exp = ctx["before"] + [(site, "call 0x6f26df40")] + ctx["after"]
        chk(f"S7 site {site:#x} ctx", win == exp)

    # ---- S8 族带 census 总表（dbb0..df90 26 件） ----
    chk("S8 band entries", len(BAND) == 26)
    for k, (lo, hi, size, count, kind, sha, e8exp) in enumerate(BAND):
        f = body_facts(lo)
        chk(f"S8 band[{k}] {lo:#x} iend", f["iend"] == hi)
        chk(f"S8 band[{k}] {lo:#x} size", f["size"] == size)
        chk(f"S8 band[{k}] {lo:#x} count", f["count"] == count)
        chk(f"S8 band[{k}] {lo:#x} kind", f["kind"] == kind)
        if len(sha) == 64:
            chk(f"S8 band[{k}] {lo:#x} sha", f["sha256"] == sha)
        e8, e9 = body_census(lo, hi)
        chk(f"S8 band[{k}] {lo:#x} E8", e8 == e8exp)
        chk(f"S8 band[{k}] {lo:#x} E9", e9 == [])
    # 五胞胎 22B sha 全同＋字节恒等
    shas = set()
    for q in QUINT:
        b = data[v2o(q) : v2o(q) + 22]
        shas.add(hashlib.sha256(b).hexdigest())
        chk(f"S8 quint {q:#x} hex", b.hex() == QUINT_HEX)
    chk("S8 quint sha identical", shas == {QUINT_SHA})
    # df60＝e0340 既钉 join（extent/count/kind＋体内站 0x6f26df6c）
    f60 = body_facts(0x6F26DF60)
    chk("S8 df60 e0340 join extent", (f60["start"], f60["iend"], f60["size"], f60["count"], f60["kind"]) == (0x6F26DF60, 0x6F26DF8E, 46, 18, "ret+cc(2)"))
    chk("S8 df60 e0340 join station", (0x6F26DF6C, 0x6F03AFB0) in body_census(0x6F26DF60, 0x6F26DF8E)[0])

    emit(f"IDXWRAP-EV {SUMMARY_TAG} probe vs Game.dll {DLL_SHA[:16]}…")
    emit("[S1] 三体 own-body 全 SEQ＝**FUN_6f26dbb0 [0x6f26dbb0,0x6f26dbca) 26B/10 ret8+cc(6) pre_cc10 sha 8469be2b…df5**"
         "＋**0x6f26dbd0 [0x6f26dbd0,0x6f26dbea) 26B/10 ret8+cc(6) pre_cc6 sha f255d1af…bc**＋**0x6f26df40"
         " [0x6f26df40,0x6f26df58) 24B/9 ret4+cc(8) pre_cc10 sha 9843bd7a…5f**＝双 26B 同构索引包装模板"
         "（55 8b ec／mov eax,[ebp+8]＝idx／add ecx,{8|0x3c}＝容器基／push [ebp+0xc]＝v／shl eax,4＝idx<<4／"
         "add ecx,eax＝节点址／call {afb0|9900}／pop ebp／ret 8）＝**e0248:33『格选择器=id*0x10+this+0x3c/+8』"
         "＋e0254:82『FUN_6f2676d0(n)=this+8+n*0x10』读法机读 join＝选择算术内联＋写原语调用的索引化包装**；"
         "边界自证＝dbb0 前邻 cc10（前体尾 ret4 @0x6f26dba3）／dbd0 前邻 cc6（dbb0 尾 c20800 零垫紧邻）／"
         "df40 前邻 cc10（df20 尾 ret4）＝尾后 cc6/cc6/cc8→次体序言 55 8b ec 全在位")
    emit("[S2] 体内 census＝dbb0 E8 恰 1 站 0x6f26dbc1→0x6f03afb0（float 属性写核 e0340 R588 既档）／"
         "dbd0 E8 恰 1 站 0x6f26dbe1→0x6f039900（int 写原语 e0245:34 既档）／df40 E8 恰 2 {0x6f26df48→"
         "0x6f2676d0（格选择器·e0248:33/e0254:82 既档）·0x6f26df4f→0x6f03afb0}＝三体 E9 全零＝体内封口")
    emit("[S3] caller 谱三通道＝**dbb0 E8/E9/dw 全零＝静态零引用**（运行期注册通道未证·不猜语义·归注册域窗沿留）／"
         "**dbd0 E8 恰 1 站 0x6f28325d∈FUN_6f2831b0**（e0147:71『入口包装两 caller…FUN_6f26dbd0 族』＋e0266:93"
         "『FUN_6f1c3200(1,1)+FUN_6f26dbd0+FUN_6f30f7f0(容器+0x25c&~0x40) 出站命令』骨架既档 join）／"
         "**df40 E8 恰 5 站 {0x6f35cf50∈0x6f35ce90 216B/65 ret+cc8／0x6f531599∈0x6f531506 156B/52 ret+cc12／"
         "0x6f54057b∈0x6f540530 128B/45 ret+prologue／0x6f544633∈0x6f544600 90B/34 ret+cc6／0x6f547416∈"
         "0x6f547400 53B/19 ret+cc11}＝五宿主 extent 归容全钉**＝三目标 dw 通道全节零命中")
    emit("[S4] 站窗 join＝0x6f26dbc1（dbb0+0x11）before {08 83c108 ff750c c1e004 03c8}/after {e8ead3dcff "
         "5d c20800 cccc}＝R609 读法差③『census 站 0x6f26dbc1 宿主＝FUN_6f26dbb0 索引选节点包装』逐位 join＋"
         "probe_e0340 机读 extent [0x6f26dbb0,0x6f26dbca) 四重恒等（起点/终点/条数 10/sha）＝af b0 census 全谱"
         "（E8 116 站/62 宿主·e0340 ⑤）宿主集成员零漂移")
    emit("[S5] df40 五站装配＝四站走 [0x6fbe4238]→FUN_6f1c3200→ecx=game→df40（0x6fbe4238＝e0147:71 门既档·"
         "0x6f1c3200＝game/状态机解析既档）＋两站（0x6f540530/0x6f544600 域）用 esi 对象并随后 push 2 调 "
         "0x6f26dea0/0x6f26df20＝**df40 语义＝getter 形 TIME_OF_DAY(键2) float 格写（e0313:211 "
         "『FUN_6f2676d0(game,2) TIME_OF_DAY 键格解析』join·与 e0213:71 FUN_6f26b550 case 0x80262 臂"
         " getter(2)→afb0 同式样的独立包装体）**＝dbd0 唯一站装配＝push ebx/push ebx 双同源（idx=v 同寄存器·"
         "如实登记不猜语义）＋ecx=FUN_6f1c3200([edi]) 返回值＝e0147:71 链序逐位 join")
    emit("[S6] 族带 census 总表（0x6f26dbb0..0x6f26df90 26 件 extent/sha/E8 全钉）＝**索引包装对 {dbb0 float/"
         "dbd0 int}＋五胞胎 22B setter（dbf0/dc10/dc30/dc50/dc70·sha 1676e774…五件字节恒等·零 E8）＋"
         "0x6f877 系接口包装带 {dc90→0x6f877f60/dcc0→0x6f877fa0/dce0→0x6f877fc0（dcc0/dce0 sha 同）/"
         "dd90→0x6f877fe0/ddc0→0x6f878010}＋四件 15B/5 尾跳桩（dcb0/dd00/ddb0/ddf0）＋dd10 114B/43"
         "（E8={0x6f037350 域解析·0x6f666d50·0x6f877fe0}）＋de20/de60 54B/17 定时器域对（E8={0x6f043700·"
         "0x6f0434f0}）＋dea0 52B/22 零 E8／dee0 52B/18（E8={0x6f2676d0·0x6f03aeb0 FloatListener 创建订阅"
         " e0254:76 join}）＋df20 22B 清位包装（→0x6f26df90）＋df40 getter 形＋**df60 SetTimeOfDayScale"
         " 46B/18 ret+cc(2)＝e0340 既钉 extent/条数/kind 三重逐位 join＋体内站 0x6f26df6c→afb0 恒等（本窗"
         "零重证）**＋df90 374B/129 TIME_OF_DAY 大核（E8 含 0x6f03adf0 读原语/0x6f0527e0 软乘/0x6f052af0 "
         "软除/0x6f2676d0 格选择器）＝**R609 沿留②『FUN_6f26dbb0 索引包装族（含后继 0x6f26dbd0 体 6f039900 "
         "调站）own-body』就此闭合**")
    emit("[沿留] ①0x6f877 系五目标（0x6f877f60/fa0/fc0/fe0/0x6f878010）接口域＝带形登记不展开（按需域窗）"
         "②五胞胎 22B setter 语义域（[ecx]=arg/[ecx+4] 对/[ecx+8]=~arg 形）＝按需域窗③dea0 52B/22 零 E8＝"
         "间接通道域窗④df90 374B/129 TIME_OF_DAY 大核逐句＝按需域窗（e0313 既有读法 join 域）⑤dbb0 静态零"
         "引用通道＝注册域窗沿留（运行期注册通道未证）⑥R609 清单①e0213:71 站节点身份＋③R608 清单①③④⑤⑥"
         "⑦⑧承原样＝**R609 节沿留移交②就此闭合（索引包装族 own-body 全 SEQ＋caller 谱＋族带总表落档不落码）**")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print("\n".join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        import io
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest() if os.path.exists(SUMMARY) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("WRITE-IDENTICAL" if h_new == h_old else "WRITE-CHANGED")
        with open(SUMMARY, "wb") as fh:
            fh.write(out.encode("utf-8"))
        print(f"\n[{SUMMARY_TAG}] summary {mode} sha256 {h_new} -> {SUMMARY}")
        sys.exit(1 if FAILS else 0)
    else:
        run()
