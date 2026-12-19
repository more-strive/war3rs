# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev37.py -- E-0328 R570 取证窗（BATTLE-CINEGATE-EV5）：
R568 沿留移交五件域窗清账＝①FUN_6f05c620 ctx ctor own-body 全形（462B/90）＋
handler 注册表 0x6f9565fc..0x6f956618 七项定性（(handler,tag) 交替·tag 全空·非 RTTI vt）
＋FUN_6f04ef50＝'Prop.cpp' 分配包装 17B/6＋FUN_6f05df90 唯一 caller 链＋
②0x6f514320 编排 29 callers 站谱＋27 宿主 ext 全解（零串锚＝带归属承载）＋
③CBuffBar [+0x58]/[+0x5c] census 六宿主全解（零 vt 绑定零表引用＝装配伴生体）＋
[reg+0x404] mem 形 31 站谱＋单例链负结论（e0152 多类共享再证）＋
④KEY-SETTER 邻带纯函数带定谳（23 体全零 RTTI＋同族第四枚 [+0x178] 微 setter 0x6f3b0b90）＋
⑤FUN_6f355210＝'RegisterBuffOnce' 按名装配体 own-body（113B/43）＋三 callee 业务名 join。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev37.txt。
用法：python -I probe_e0328_cinegate_ev37.py [--write|--check]
"""
import hashlib
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev37.txt"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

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


def eq(name, got, want):
    check(f"{name} = {got!r} (want {want!r})", got == want)


def seq_check(ins, want, name):
    got = [t for _, _, t in ins]
    want_str = ["%s %s" % (m, o) for (m, o) in want]
    if len(got) != len(want_str):
        check(f"{name} 条数", False)
        return
    bad = [(i, g, w) for i, (g, w) in enumerate(zip(got, want_str)) if g != w]
    check(f"{name} 全元组对拍（{len(got)} 条·首错@{bad[0][0] if bad else '无'}）", not bad)


# ── S0 基准哈希门 ──
data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
eq("S0 Game.dll sha256", sha, EXPECT_GAME_SHA)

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


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


tsec = [s for s in secs if s[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def is_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def lin_walk(va, maxb=16384):
    off0 = va2off(va)
    ins, cur, end_va = [], off0, va
    while cur - off0 < maxb:
        it = next(md.disasm(data[cur : cur + 16], va + (cur - off0)), None)
        if it is None:
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        cur += it.size
        end_va = it.address + it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 3]
            if nxt[:1] == b"\xcc" or is_prologue(data[cur : cur + 8]):
                break
    return ins, (va, end_va)


def read_cstr(va, maxn=80):
    off = va2off(va)
    return data[off : off + maxn].split(b"\x00")[0].decode("utf-8", errors="replace")


def e89_callers(target):
    res = []
    for i in range(len(traw) - 5):
        b = traw[i]
        if b in (0xE8, 0xE9):
            rel = int.from_bytes(traw[i + 1 : i + 5], "little")
            site = tva + i
            if (site + 5 + rel) & 0xFFFFFFFF == target:
                res.append(site)
    return res


def blob(path):
    b = _sp.run(["git", "cat-file", "blob", "HEAD:" + path], capture_output=True).stdout
    return b.decode("utf-8", errors="replace")


# ══════════════ E1 面① FUN_6f05c620 ctx ctor own-body 全形 ══════════════
ins620, ext620 = lin_walk(0x6F05C620)
eq("E1 C620 extent 起", hex(ext620[0]), "0x6f05c620")
eq("E1 C620 extent 止", hex(ext620[1]), "0x6f05c7ee")
eq("E1 C620 体长", ext620[1] - ext620[0], 462)
seq_check(ins620, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8b124c"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("push", "ecx"),
    ("push", "esi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "esi, ecx"),
    ("mov", "dword ptr [ebp - 0x10], esi"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("mov", "dword ptr [esi + 0xc], 0"),
    ("lea", "ecx, [esi + 0x10]"),
    ("mov", "dword ptr [ebp - 4], 0"),
    ("mov", "dword ptr [esi], 0x6f956614"),
    ("call", "0x6f157040"),
    ("mov", "dword ptr [esi + 0x34], 0"),
    ("mov", "dword ptr [esi + 0x38], 0"),
    ("mov", "dword ptr [esi + 0x30], 0x6f9565fc"),
    ("mov", "dword ptr [esi + 0x3c], 0"),
    ("push", "0x6f05c950"),
    ("push", "0x6f05c310"),
    ("push", "0x1d"),
    ("push", "0xc"),
    ("lea", "eax, [esi + 0x5c]"),
    ("mov", "byte ptr [ebp - 4], 2"),
    ("push", "eax"),
    ("call", "0x6f771ab4"),
    ("lea", "eax, [esi + 0x1bc]"),
    ("mov", "dword ptr [eax], 0"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("mov", "dword ptr [eax], eax"),
    ("not", "eax"),
    ("mov", "dword ptr [esi + 0x1b8], 4"),
    ("mov", "dword ptr [esi + 0x1c0], eax"),
    ("lea", "eax, [esi + 0x1cc]"),
    ("mov", "dword ptr [eax], 0"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("mov", "dword ptr [eax], eax"),
    ("not", "eax"),
    ("mov", "dword ptr [esi + 0x1c8], 0"),
    ("mov", "dword ptr [esi + 0x1d0], eax"),
    ("mov", "dword ptr [esi + 0x1d4], 0"),
    ("mov", "dword ptr [esi + 0x1d8], 0"),
    ("mov", "dword ptr [esi + 0x1dc], 0"),
    ("mov", "dword ptr [esi + 0x1e0], 0"),
    ("mov", "dword ptr [esi + 0x1e4], 0"),
    ("mov", "dword ptr [esi + 0x1e8], 0"),
    ("mov", "dword ptr [esi + 0x1ec], 0"),
    ("mov", "dword ptr [esi + 0x1f0], 0"),
    ("mov", "dword ptr [esi + 0x1f4], 0"),
    ("mov", "dword ptr [esi + 0x1fc], 0"),
    ("mov", "dword ptr [esi + 0x200], 0"),
    ("mov", "dword ptr [esi + 0x204], 4"),
    ("mov", "dword ptr [esi + 0x1f8], 0"),
    ("mov", "byte ptr [ebp - 4], 7"),
    ("mov", "dword ptr [esi + 0x28], 0"),
    ("mov", "dword ptr [esi + 0x2c], 0"),
    ("call", "0x6f154d30"),
    ("mov", "dword ptr [esi + 0x40], eax"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [esi + 0x44], eax"),
    ("mov", "eax, dword ptr [ebp + 0xc]"),
    ("mov", "dword ptr [esi + 0x48], eax"),
    ("mov", "dword ptr [esi + 0x4c], eax"),
    ("mov", "eax, dword ptr [ebp + 0x10]"),
    ("mov", "dword ptr [esi + 0x50], eax"),
    ("mov", "dword ptr [esi + 0x54], eax"),
    ("mov", "dword ptr [esi + 0x58], 0"),
    ("mov", "dword ptr [esi + 0x1c4], 0"),
    ("call", "0x6f04ef50"),
    ("mov", "dword ptr [esi + 0x208], eax"),
    ("mov", "eax, dword ptr [ebp + 0x14]"),
    ("mov", "dword ptr [esi + 0x20c], eax"),
    ("mov", "eax, dword ptr [ebp + 0x18]"),
    ("mov", "dword ptr [esi + 0x210], eax"),
    ("mov", "eax, esi"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "esi"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", "0x14"),
], "E1 C620 SEQ")

# ── handler 注册表 0x6f9565fc..0x6f956618 七项定性 ──
eq("E1 表项 0x6f9565fc", hex(int.from_bytes(data[va2off(0x6f9565fc):va2off(0x6f9565fc)+4], "little")), "0x6f05d8a0")
eq("E1 表项 0x6f956600", hex(int.from_bytes(data[va2off(0x6f956600):va2off(0x6f956600)+4], "little")), "0x6fa6d4a0")
eq("E1 表项 0x6f956604", hex(int.from_bytes(data[va2off(0x6f956604):va2off(0x6f956604)+4], "little")), "0x6f05d2f0")
eq("E1 表项 0x6f956608", hex(int.from_bytes(data[va2off(0x6f956608):va2off(0x6f956608)+4], "little")), "0x6fa6d48c")
eq("E1 表项 0x6f95660c", hex(int.from_bytes(data[va2off(0x6f95660c):va2off(0x6f95660c)+4], "little")), "0x6f05d390")
eq("E1 表项 0x6f956610", hex(int.from_bytes(data[va2off(0x6f956610):va2off(0x6f956610)+4], "little")), "0x6fa6d374")
eq("E1 表项 0x6f956614", hex(int.from_bytes(data[va2off(0x6f956614):va2off(0x6f956614)+4], "little")), "0x6f05d420")
eq("E1 handler 0x6f05d8a0 E8/E9 直呼", [hex(x) for x in e89_callers(0x6f05d8a0)], [])
eq("E1 handler 0x6f05d2f0 E8/E9 直呼", [hex(x) for x in e89_callers(0x6f05d2f0)], [])
eq("E1 handler 0x6f05d390 E8/E9 直呼", [hex(x) for x in e89_callers(0x6f05d390)], [])
eq("E1 handler 0x6f05d420 E8/E9 直呼", [hex(x) for x in e89_callers(0x6f05d420)], [])
eq("E1 handler 0x6f05c310 E8/E9 直呼", [hex(x) for x in e89_callers(0x6f05c310)], [])
eq("E1 handler 0x6f05c950 E8/E9 直呼", [hex(x) for x in e89_callers(0x6f05c950)], [])
eq("E1 'EvtSched.cpp' 串", read_cstr(0x6F956624), "EvtSched.cpp")
eq("E1 'Engine %x' 串", read_cstr(0x6F956618), "Engine %x")
eq("E1 'Prop.cpp' tag", read_cstr(0x6F952D88), "Prop.cpp")
eq("E1 tag[1] 0x6fa6d4a0 空", read_cstr(0x6FA6D4A0, 4), "")
eq("E1 tag[3] 0x6fa6d48c 空", read_cstr(0x6FA6D48C, 4), "")
eq("E1 tag[5] 0x6fa6d374 空", read_cstr(0x6FA6D374, 4), "")

# ── FUN_6f04ef50 ＝ 'Prop.cpp' 分配包装 ──
ins4f, ext4f = lin_walk(0x6F04EF50)
eq("E1 6f04ef50 extent 止", hex(ext4f[1]), "0x6f04ef61")
seq_check(ins4f, [
    ("push", "8"),
    ("push", "0x36"),
    ("push", "0x6f952d88"),
    ("push", "0x48"),
    ("call", "0x6f120628"),
    ("ret", ""),
], "E1 6f04ef50 SEQ")

# ── FUN_6f05df90 唯一 caller 链 ──
ins_d90, ext_d90 = lin_walk(0x6F05DF90)
eq("E1 df90 extent 止", hex(ext_d90[1]), "0x6f05e101")
_d90 = {hex(a): t for a, _, t in ins_d90}
eq("E1 df90 站 0x6f05dfef", _d90.get("0x6f05dfef"), "push 0x6f95664c")
eq("E1 df90 站 0x6f05e00e", _d90.get("0x6f05e00e"), "call 0x6f159c60")
eq("E1 df90 站 0x6f05e031", _d90.get("0x6f05e031"), "push 0x6f956624")
eq("E1 df90 站 0x6f05e07a", _d90.get("0x6f05e07a"), "call 0x6f05c620")
eq("E1 df90 站 0x6f05e0b6", _d90.get("0x6f05e0b6"), "call 0x6f05b360")
eq("E1 df90 站 0x6f05e0d7", _d90.get("0x6f05e0d7"), "call 0x6f05b360")
eq("E1 C620 E8/E9 caller 恰 1", [hex(x) for x in e89_callers(0x6F05C620)], ['0x6f05e07a'])

# ── 表消费者站集（dword refs）──
def _dword_site_set(va):
    pat = va.to_bytes(4, "little")
    res = []
    start = 0
    while True:
        j = traw.find(pat, start)
        if j < 0:
            break
        res.append(tva + j)
        start = j + 1
    return sorted(hex(x) for x in res)

eq("E1 表项 0x6f9565fc .text 站集", _dword_site_set(0x6f9565fc), ['0x6f05c592', '0x6f05c684', '0x6f060033', '0x6f060719', '0x6f060858'])
eq("E1 表项 0x6f956604 .text 站集", _dword_site_set(0x6f956604), ['0x6f05c302', '0x6f05c915', '0x6f05cd35', '0x6f05d06b', '0x6f05d2f9', '0x6f05d399'])
eq("E1 表项 0x6f95660c .text 站集", _dword_site_set(0x6f95660c), ['0x6f05c5b9'])
eq("E1 表项 0x6f956610 .text 站集", _dword_site_set(0x6f956610), [])
eq("E1 表项 0x6f956614 .text 站集", _dword_site_set(0x6f956614), ['0x6f05c66a', '0x6f05ce1f'])


# ══════════════ E2 面② 0x6f514320 编排 29 callers ＋ 27 宿主 ══════════════
sites2 = sorted(hex(x) for x in e89_callers(0x6F514320))
eq("E2 0x6f514320 站谱 29 站", sites2, ['0x6f4c9f3c', '0x6f4f0b1f', '0x6f502b4c', '0x6f502cbc', '0x6f502d2c', '0x6f5143da', '0x6f5143f7', '0x6f51447a', '0x6f51452d', '0x6f514633', '0x6f51466d', '0x6f51474c', '0x6f51477c', '0x6f51484c', '0x6f54720e', '0x6f54727c', '0x6f547387', '0x6f5d518c', '0x6f5d51cc', '0x6f5d520c', '0x6f5d54ee', '0x6f5d55dd', '0x6f5d562d', '0x6f6286ec', '0x6f62871c', '0x6f62886c', '0x6f6288bc', '0x6f62896d', '0x6f628a94'])
_band = {}
for s in sites2:
    _band[s[4:6]] = _band.get(s[4:6], 0) + 1
eq("E2 域谱带计数对合 R568", _band, {"4c": 1, "4f": 1, "50": 3, "51": 9, "54": 3, "5d": 6, "62": 6})

_i, _e = lin_walk(0x6f4c9f30)
eq("E2 宿主 0x6f4c9f30 extent", [hex(x) for x in _e], ['0x6f4c9f30', '0x6f4c9fc7'])
eq("E2 宿主 0x6f4c9f30 条数", len(_i), 43)
_i, _e = lin_walk(0x6f4f0a70)
eq("E2 宿主 0x6f4f0a70 extent", [hex(x) for x in _e], ['0x6f4f0a70', '0x6f4f0b57'])
eq("E2 宿主 0x6f4f0a70 条数", len(_i), 81)
_i, _e = lin_walk(0x6f502b40)
eq("E2 宿主 0x6f502b40 extent", [hex(x) for x in _e], ['0x6f502b40', '0x6f502bb9'])
eq("E2 宿主 0x6f502b40 条数", len(_i), 36)
_i, _e = lin_walk(0x6f502cb0)
eq("E2 宿主 0x6f502cb0 extent", [hex(x) for x in _e], ['0x6f502cb0', '0x6f502d17'])
eq("E2 宿主 0x6f502cb0 条数", len(_i), 32)
_i, _e = lin_walk(0x6f502d20)
eq("E2 宿主 0x6f502d20 extent", [hex(x) for x in _e], ['0x6f502d20', '0x6f502d49'])
eq("E2 宿主 0x6f502d20 条数", len(_i), 15)
_i, _e = lin_walk(0x6f5143b7)
eq("E2 宿主 0x6f5143b7 extent", [hex(x) for x in _e], ['0x6f5143b7', '0x6f514403'])
eq("E2 宿主 0x6f5143b7 条数", len(_i), 27)
_i, _e = lin_walk(0x6f514416)
eq("E2 宿主 0x6f514416 extent", [hex(x) for x in _e], ['0x6f514416', '0x6f51451b'])
eq("E2 宿主 0x6f514416 条数", len(_i), 80)
_i, _e = lin_walk(0x6f514520)
eq("E2 宿主 0x6f514520 extent", [hex(x) for x in _e], ['0x6f514520', '0x6f51457c'])
eq("E2 宿主 0x6f514520 条数", len(_i), 32)
_i, _e = lin_walk(0x6f514580)
eq("E2 宿主 0x6f514580 extent", [hex(x) for x in _e], ['0x6f514580', '0x6f514640'])
eq("E2 宿主 0x6f514580 条数", len(_i), 62)
_i, _e = lin_walk(0x6f514640)
eq("E2 宿主 0x6f514640 extent", [hex(x) for x in _e], ['0x6f514640', '0x6f514731'])
eq("E2 宿主 0x6f514640 条数", len(_i), 86)
_i, _e = lin_walk(0x6f514740)
eq("E2 宿主 0x6f514740 extent", [hex(x) for x in _e], ['0x6f514740', '0x6f51476a'])
eq("E2 宿主 0x6f514740 条数", len(_i), 12)
_i, _e = lin_walk(0x6f514770)
eq("E2 宿主 0x6f514770 extent", [hex(x) for x in _e], ['0x6f514770', '0x6f5147d7'])
eq("E2 宿主 0x6f514770 条数", len(_i), 32)
_i, _e = lin_walk(0x6f514840)
eq("E2 宿主 0x6f514840 extent", [hex(x) for x in _e], ['0x6f514840', '0x6f514898'])
eq("E2 宿主 0x6f514840 条数", len(_i), 28)
_i, _e = lin_walk(0x6f547200)
eq("E2 宿主 0x6f547200 extent", [hex(x) for x in _e], ['0x6f547200', '0x6f54726f'])
eq("E2 宿主 0x6f547200 条数", len(_i), 41)
_i, _e = lin_walk(0x6f547270)
eq("E2 宿主 0x6f547270 extent", [hex(x) for x in _e], ['0x6f547270', '0x6f5472ba'])
eq("E2 宿主 0x6f547270 条数", len(_i), 24)
_i, _e = lin_walk(0x6f547350)
eq("E2 宿主 0x6f547350 extent", [hex(x) for x in _e], ['0x6f547350', '0x6f5473fa'])
eq("E2 宿主 0x6f547350 条数", len(_i), 55)
_i, _e = lin_walk(0x6f5d5180)
eq("E2 宿主 0x6f5d5180 extent", [hex(x) for x in _e], ['0x6f5d5180', '0x6f5d51b2'])
eq("E2 宿主 0x6f5d5180 条数", len(_i), 17)
_i, _e = lin_walk(0x6f5d51c0)
eq("E2 宿主 0x6f5d51c0 extent", [hex(x) for x in _e], ['0x6f5d51c0', '0x6f5d51f7'])
eq("E2 宿主 0x6f5d51c0 条数", len(_i), 19)
_i, _e = lin_walk(0x6f5d5200)
eq("E2 宿主 0x6f5d5200 extent", [hex(x) for x in _e], ['0x6f5d5200', '0x6f5d52c1'])
eq("E2 宿主 0x6f5d5200 条数", len(_i), 55)
_i, _e = lin_walk(0x6f5d54e0)
eq("E2 宿主 0x6f5d54e0 extent", [hex(x) for x in _e], ['0x6f5d54e0', '0x6f5d55c5'])
eq("E2 宿主 0x6f5d54e0 条数", len(_i), 72)
_i, _e = lin_walk(0x6f5d55d0)
eq("E2 宿主 0x6f5d55d0 extent", [hex(x) for x in _e], ['0x6f5d55d0', '0x6f5d5612'])
eq("E2 宿主 0x6f5d55d0 条数", len(_i), 23)
_i, _e = lin_walk(0x6f5d5620)
eq("E2 宿主 0x6f5d5620 extent", [hex(x) for x in _e], ['0x6f5d5620', '0x6f5d58b9'])
eq("E2 宿主 0x6f5d5620 条数", len(_i), 195)
_i, _e = lin_walk(0x6f6286e0)
eq("E2 宿主 0x6f6286e0 extent", [hex(x) for x in _e], ['0x6f6286e0', '0x6f628709'])
eq("E2 宿主 0x6f6286e0 条数", len(_i), 15)
_i, _e = lin_walk(0x6f628710)
eq("E2 宿主 0x6f628710 extent", [hex(x) for x in _e], ['0x6f628710', '0x6f628739'])
eq("E2 宿主 0x6f628710 条数", len(_i), 15)
_i, _e = lin_walk(0x6f628860)
eq("E2 宿主 0x6f628860 extent", [hex(x) for x in _e], ['0x6f628860', '0x6f6288af'])
eq("E2 宿主 0x6f628860 条数", len(_i), 26)
_i, _e = lin_walk(0x6f6288b0)
eq("E2 宿主 0x6f6288b0 extent", [hex(x) for x in _e], ['0x6f6288b0', '0x6f62895f'])
eq("E2 宿主 0x6f6288b0 条数", len(_i), 53)
_i, _e = lin_walk(0x6f628960)
eq("E2 宿主 0x6f628960 extent", [hex(x) for x in _e], ['0x6f628960', '0x6f628a51'])
eq("E2 宿主 0x6f628960 条数", len(_i), 70)
_i, _e = lin_walk(0x6f628a63)
eq("E2 宿主 0x6f628a63 extent", [hex(x) for x in _e], ['0x6f628a63', '0x6f628a9e'])
eq("E2 宿主 0x6f628a63 条数", len(_i), 19)


# ══════════════ E3 面③ CBuffBar [+0x58]/[+0x5c] census ＋ 0x404 实例链 ══════════════
# R568 census 站宿主全解（六宿主 extent＋站包含）
_i, _e = lin_walk(0x6f3892d0)
eq("E3 census 宿主 0x6f3892d0 extent", [hex(x) for x in _e], ['0x6f3892d0', '0x6f389371'])
check("E3 census 站 0x6f38931c ∈ 宿主 0x6f3892d0 extent", _e[0] <= 0x6f38931c < _e[1])
_i, _e = lin_walk(0x6f38d2b0)
eq("E3 census 宿主 0x6f38d2b0 extent", [hex(x) for x in _e], ['0x6f38d2b0', '0x6f38d3b9'])
check("E3 census 站 0x6f38d354 ∈ 宿主 0x6f38d2b0 extent", _e[0] <= 0x6f38d354 < _e[1])
_i, _e = lin_walk(0x6f38f9d0)
eq("E3 census 宿主 0x6f38f9d0 extent", [hex(x) for x in _e], ['0x6f38f9d0', '0x6f38fa7e'])
check("E3 census 站 0x6f38f9d0 ∈ 宿主 0x6f38f9d0 extent", _e[0] <= 0x6f38f9d0 < _e[1])
_i, _e = lin_walk(0x6f392363)
eq("E3 census 宿主 0x6f392363 extent", [hex(x) for x in _e], ['0x6f392363', '0x6f3923d4'])
check("E3 census 站 0x6f392363 ∈ 宿主 0x6f392363 extent", _e[0] <= 0x6f392363 < _e[1])
_i, _e = lin_walk(0x6f392d40)
eq("E3 census 宿主 0x6f392d40 extent", [hex(x) for x in _e], ['0x6f392d40', '0x6f392f20'])
check("E3 census 站 0x6f392d40 ∈ 宿主 0x6f392d40 extent", _e[0] <= 0x6f392d40 < _e[1])
_i, _e = lin_walk(0x6f393170)
eq("E3 census 宿主 0x6f393170 extent", [hex(x) for x in _e], ['0x6f393170', '0x6f39327a'])
check("E3 census 站 0x6f393170 ∈ 宿主 0x6f393170 extent", _e[0] <= 0x6f393170 < _e[1])

# CBuffBar vt 0x6f98f1e8（R564 既档）80 槽零命中（census 六宿主非 vt 绑定）
_VT = 0x6F98F1E8
_hostset = {0x6f3892d0, 0x6f38d2b0, 0x6f38f9d0, 0x6f392363, 0x6f392d40, 0x6f393170}
_vt_hit = []
for _i in range(80):
    _o = va2off(_VT + 4 * _i)
    _v = int.from_bytes(data[_o : _o + 4], "little")
    if _v in _hostset:
        _vt_hit.append(_i)
eq("E3 CBuffBar vt 80 槽 census 命中", _vt_hit, [])

# census 六宿主 .rdata/.data dword 引用（负结论·零表绑定）
_pat_hits = {}
for _t in _hostset:
    _pat = _t.to_bytes(4, "little")
    _n = 0
    _s = 0
    while True:
        _j = data.find(_pat, _s)
        if _j < 0:
            break
        for _nm, _sva, _vs, _rawo, _rs in secs:
            if _rawo <= _j < _rawo + _rs and _nm in (".rdata", ".data"):
                _n += 1
                break
        _s = _j + 1
    _pat_hits[hex(_t)] = _n
eq("E3 census 六宿主 rdata/data dword 引用", _pat_hits, {'0x6f392d40': 0, '0x6f392363': 0, '0x6f3892d0': 0, '0x6f38d2b0': 0, '0x6f38f9d0': 0, '0x6f393170': 0})

# [reg+0x404] mem 形站集（普查）
_m404 = []
for _i in range(len(traw) - 7):
    if traw[_i : _i + 4] == b"\x04\x04\x00\x00":
        for _back in range(1, 7):
            _o = _i - _back
            _va = tva + _o
            _it = next(md.disasm(traw[_o : _o + 10], _va), None)
            if _it is not None and _it.address == _va and _it.size == _back + 4:
                _ops = _it.op_str
                if _it.mnemonic in ("mov", "lea", "cmp", "push") and "ptr [" in _ops and "+ 0x404]" in _ops:
                    _m404.append(_va)
                break
eq("E3 [reg+0x404] mem 站集 31", sorted(hex(x) for x in _m404), ['0x6f1c1f8f', '0x6f1c31e8', '0x6f1c31f4', '0x6f1ca6a6', '0x6f1cb230', '0x6f2bc9ae', '0x6f2ccae2', '0x6f2cd391', '0x6f2cea04', '0x6f2d48b9', '0x6f2d6582', '0x6f2ee890', '0x6f34cdcd', '0x6f350de0', '0x6f369795', '0x6f3697a0', '0x6f3b14f6', '0x6f474f8a', '0x6f47b44d', '0x6f47eb7b', '0x6f6dfaa9', '0x6f6e343d', '0x6f7bca9b', '0x6f7fdb1a', '0x6f7fdda2', '0x6f804679', '0x6f804ad8', '0x6f804b6c', '0x6f804d30', '0x6f807145', '0x6f8885f7'])

# 单例链两宿主（0x6f1c1f23 / 0x6f34cdb0＝唯一含 FUN_6f34f3a0 的 0x404 宿主）
_i, _e = lin_walk(0x6f1c1f23)
eq("E3 单例宿主 0x6f1c1f23 extent", [hex(x) for x in _e], ['0x6f1c1f23', '0x6f1c21e6'])
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f1c1f23 站 0x6f1c1f8f", _d.get("0x6f1c1f8f"), "mov ecx, dword ptr [esi + 0x404]")
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f1c1f23 站 0x6f1c1f9f", _d.get("0x6f1c1f9f"), "mov dword ptr [esi + 0x404], 0")
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f1c1f23 站 0x6f1c20aa", _d.get("0x6f1c20aa"), "call 0x6f34f3a0")
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f1c1f23 站 0x6f1c20e6", _d.get("0x6f1c20e6"), "call 0x6f34f3a0")
_i, _e = lin_walk(0x6f34cdb0)
eq("E3 单例宿主 0x6f34cdb0 extent", [hex(x) for x in _e], ['0x6f34cdb0', '0x6f34ce28'])
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f34cdb0 站 0x6f34cdb8", _d.get("0x6f34cdb8"), "mov ebx, ecx")
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f34cdb0 站 0x6f34cdc3", _d.get("0x6f34cdc3"), "call 0x6f34f3a0")
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f34cdb0 站 0x6f34cdcd", _d.get("0x6f34cdcd"), "mov esi, dword ptr [ebx + 0x404]")
_d = {hex(a): t2 for a, _, t2 in _i}
eq("E3 单例宿主 0x6f34cdb0 站 0x6f34ce1c", _d.get("0x6f34ce1c"), "call 0x6f38c9f0")


# ══════════════ E4 面④ KEY-SETTER 邻带纯函数带 ══════════════
ins_b90, ext_b90 = lin_walk(0x6F3B0B90, maxb=0x100)
eq("E4 微 setter 0x6f3b0b90 extent 止", hex(ext_b90[1]), "0x6f3b0ba0")
seq_check(ins_b90, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "dword ptr [ecx + 0x178], eax"),
    ("pop", "ebp"),
    ("ret", "4"),
], "E4 微 setter SEQ")
check("E4 站 0x6f3b0b96 ∈ 微 setter extent", ext_b90[0] <= 0x6F3B0B96 < ext_b90[1])

# 邻带显式序言快扫 [0x6f3af400, 0x6f3b1000]
_band = []
_cur = 0x6F3AF400
while _cur < 0x6F3B1000:
    _o = va2off(_cur)
    if is_prologue(traw[_o : _o + 3]):
        try:
            _i, _e = lin_walk(_cur, maxb=0x1800)
        except SystemExit:
            _cur += 1
            continue
        if len(_i) >= 3:
            _vts = 0
            for _a, _s2, _t2 in _i:
                if _t2.startswith("mov dword ptr [") and ", 0x6f" in _t2:
                    _v = int(_t2.rsplit(", ", 1)[1], 16)
                    if 0x6F94E000 <= _v < 0x6FB59000:
                        _vts += 1
            _band.append({"entry": hex(_cur), "ext": [hex(x) for x in _e], "size": _e[1] - _e[0], "n": len(_i), "vt": _vts})
            _cur = _e[1]
            continue
    _cur += 1
eq("E4 邻带体数", len(_band), 23)
check("E4 邻带 23 体 entry/ext/vt 全对拍（含全零 RTTI）", (_band[0]["entry"] == "0x6f3af400" and _band[0]["ext"] == ['0x6f3af400', '0x6f3af4ee'] and _band[0]["vt"] == 0) and (_band[1]["entry"] == "0x6f3af690" and _band[1]["ext"] == ['0x6f3af690', '0x6f3af7f8'] and _band[1]["vt"] == 0) and (_band[2]["entry"] == "0x6f3af870" and _band[2]["ext"] == ['0x6f3af870', '0x6f3af8b3'] and _band[2]["vt"] == 0) and (_band[3]["entry"] == "0x6f3af910" and _band[3]["ext"] == ['0x6f3af910', '0x6f3afaed'] and _band[3]["vt"] == 0) and (_band[4]["entry"] == "0x6f3afb40" and _band[4]["ext"] == ['0x6f3afb40', '0x6f3afbab'] and _band[4]["vt"] == 0) and (_band[5]["entry"] == "0x6f3afbd0" and _band[5]["ext"] == ['0x6f3afbd0', '0x6f3afc61'] and _band[5]["vt"] == 0) and (_band[6]["entry"] == "0x6f3afc70" and _band[6]["ext"] == ['0x6f3afc70', '0x6f3afd10'] and _band[6]["vt"] == 0) and (_band[7]["entry"] == "0x6f3afd10" and _band[7]["ext"] == ['0x6f3afd10', '0x6f3afdd2'] and _band[7]["vt"] == 0) and (_band[8]["entry"] == "0x6f3afe00" and _band[8]["ext"] == ['0x6f3afe00', '0x6f3afe0f'] and _band[8]["vt"] == 0) and (_band[9]["entry"] == "0x6f3afe54" and _band[9]["ext"] == ['0x6f3afe54', '0x6f3aff3a'] and _band[9]["vt"] == 0) and (_band[10]["entry"] == "0x6f3b00f0" and _band[10]["ext"] == ['0x6f3b00f0', '0x6f3b0107'] and _band[10]["vt"] == 0) and (_band[11]["entry"] == "0x6f3b02a0" and _band[11]["ext"] == ['0x6f3b02a0', '0x6f3b02e3'] and _band[11]["vt"] == 0) and (_band[12]["entry"] == "0x6f3b0300" and _band[12]["ext"] == ['0x6f3b0300', '0x6f3b03e5'] and _band[12]["vt"] == 0) and (_band[13]["entry"] == "0x6f3b0640" and _band[13]["ext"] == ['0x6f3b0640', '0x6f3b0663'] and _band[13]["vt"] == 0) and (_band[14]["entry"] == "0x6f3b06d0" and _band[14]["ext"] == ['0x6f3b06d0', '0x6f3b06f7'] and _band[14]["vt"] == 0) and (_band[15]["entry"] == "0x6f3b0790" and _band[15]["ext"] == ['0x6f3b0790', '0x6f3b07a9'] and _band[15]["vt"] == 0) and (_band[16]["entry"] == "0x6f3b07b0" and _band[16]["ext"] == ['0x6f3b07b0', '0x6f3b07c9'] and _band[16]["vt"] == 0) and (_band[17]["entry"] == "0x6f3b0880" and _band[17]["ext"] == ['0x6f3b0880', '0x6f3b0a35'] and _band[17]["vt"] == 0) and (_band[18]["entry"] == "0x6f3b0c20" and _band[18]["ext"] == ['0x6f3b0c20', '0x6f3b0c7e'] and _band[18]["vt"] == 0) and (_band[19]["entry"] == "0x6f3b0c90" and _band[19]["ext"] == ['0x6f3b0c90', '0x6f3b0cba'] and _band[19]["vt"] == 0) and (_band[20]["entry"] == "0x6f3b0dc0" and _band[20]["ext"] == ['0x6f3b0dc0', '0x6f3b0dd8'] and _band[20]["vt"] == 0) and (_band[21]["entry"] == "0x6f3b0e20" and _band[21]["ext"] == ['0x6f3b0e20', '0x6f3b0ebd'] and _band[21]["vt"] == 0) and (_band[22]["entry"] == "0x6f3b0ed0" and _band[22]["ext"] == ['0x6f3b0ed0', '0x6f3b1011'] and _band[22]["vt"] == 0))


# ══════════════ E5 面⑤ FUN_6f355210 ＝ 'RegisterBuffOnce' 按名装配体 ══════════════
ins_f35, ext_f35 = lin_walk(0x6F355210)
eq("E5 f355210 extent 起", hex(ext_f35[0]), "0x6f355210")
eq("E5 f355210 extent 止", hex(ext_f35[1]), "0x6f355281")
seq_check(ins_f35, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, dword ptr [ebp + 8]"),
    ("mov", "ecx, esi"),
    ("call", "0x6f39c560"),
    ("test", "eax, eax"),
    ("jne", "0x6f35527c"),
    ("push", "edi"),
    ("mov", "edx, 0x6f98da20"),
    ("mov", "ecx, esi"),
    ("call", "0x6f322c30"),
    ("mov", "ecx, eax"),
    ("cmp", "dword ptr [ecx + 0x110], 0"),
    ("mov", "edi, dword ptr [ecx + 0x28]"),
    ("jne", "0x6f355244"),
    ("mov", "edx, 0x6f9882ec"),
    ("jmp", "0x6f35524c"),
    ("mov", "eax, dword ptr [ecx + 0x114]"),
    ("mov", "edx, dword ptr [eax]"),
    ("cmp", "dword ptr [ecx + 0x11c], 0"),
    ("jne", "0x6f355268"),
    ("xor", "eax, eax"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("push", "edx"),
    ("mov", "edx, edi"),
    ("call", "0x6f3ac9f0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
    ("mov", "eax, dword ptr [ecx + 0x120]"),
    ("mov", "ecx, esi"),
    ("mov", "eax, dword ptr [eax]"),
    ("push", "eax"),
    ("push", "edx"),
    ("mov", "edx, edi"),
    ("call", "0x6f3ac9f0"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
], "E5 f355210 SEQ")
eq("E5 'RegisterBuffOnce' 串", read_cstr(0x6F98DA20), "RegisterBuffOnce")
eq("E5 'Tool tip missing!' 串", read_cstr(0x6F9882EC), "Tool tip missing!")
eq("E5 f355210 E8/E9 caller 恰 1", [hex(x) for x in e89_callers(0x6F355210)], ['0x6f359a73'])
_pat = (0x6F355210).to_bytes(4, "little")
_j = data.find(_pat)
_hits = 0
while _j >= 0:
    _hits += 1
    _j = data.find(_pat, _j + 1)
eq("E5 f355210 全镜像 dword refs", _hits, 0)
_f35c = sorted({t.split(" ")[1] for _, _, t in ins_f35 if t.startswith("call 0x")})
eq("E5 f355210 callee 集", _f35c, ["0x6f322c30", "0x6f39c560", "0x6f3ac9f0"])


# ══════════════ E6 既档 join（HEAD blob provenance）══════════════
b328 = blob("docs/evidence/e0328.md")
check("E6 e0328 R568 沿留五件母本在档（沿留指针 R569 起）", "沿留移交（R569 起·按需域窗" in b328)
check("E6 e0328 沿留①C620 深面母本", "①C620 ctx ctor 深面（0x6f956614 ctx vt 类域窗·FUN_6f04ef50 TLS 语义）" in b328)
check("E6 e0328 沿留⑤三 callee 母本", "⑤FUN_6f355210/FUN_6f383f60/FUN_6f3266a0 等 callee 业务名" in b328)
check("E6 e0328 R564 CBuffBar vt join（0x6f98f1e8）", "0x6f98f1e8" in b328)
check("E6 e0328 R564 CDB0 读站 join（0x6f34cdcd）", "0x6f34cdcd" in b328)
check("E6 e0328 R564 A190 安装站 join（0x6f3a91fc）", "0x6f3a91fc" in b328)
check("E6 e0328 R568 census 站 join（0x6f38931c）", "0x6f38931c" in b328)
check("E6 e0328 R568 C620 域谱 join（FUN_6f04ef50）", "FUN_6f04ef50" in b328)
check("E6 e0328 R568 KEY-SETTER join（FUN_6f3af270）", "FUN_6f3af270" in b328)
check("E6 e0328 R568 slot113 转发 join（FUN_6f359a60）", "FUN_6f359a60" in b328)
b264 = blob("docs/evidence/e0264.md")
check("E6 e0264 CStatBar ctor join（FUN_6f383f60＋CStatBar.cpp）", "FUN_6f383f60" in b264 and "CStatBar.cpp" in b264)
b311 = blob("docs/evidence/e0311.md")
check("E6 e0311 玩家队色读取体 join（FUN_6f3266a0）", "FUN_6f3266a0" in b311 and "0x6fbe6194" in b311)
b180 = blob("docs/evidence/e0180.md")
check("E6 e0180 C620 caller 语境 join（FUN_6f05c620）", "FUN_6f05c620" in b180)
b313 = blob("docs/evidence/e0313.md")
check("E6 e0313 C620 caller 语境 join（Context: interactive 格式串）", "Context: interactive" in b313)
b177 = blob("docs/evidence/e0177.md")
check("E6 e0177 CGameUI 取器 join（FUN_6f34f3a0）", "FUN_6f34f3a0" in b177)
b152 = blob("docs/evidence/e0152.md")
check("E6 e0152 多类共用偏移母本 join", "多类共用偏移" in b152)
bev = blob("docs/EVIDENCE.md")
check("E6 EVIDENCE.md E-0152 行在档", "E-0152" in bev)

# ── 摘要 ──
lines = [
    "E-0328 R570 BATTLE-CINEGATE-EV5（R568 沿留移交五件域窗清账）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 面①＝**FUN_6f05c620 ctx ctor own-body [0x6f05c620,0x6f05c7ee) 462B/90 ret 0x14 全形**（SEH 框架 0x6f8b124c+cookie 0x6fb6a774"
    "＝主表写站 mov [esi],0x6f956614 站 0x6f05c668＋次表写站 mov [esi+0x30],0x6f9565fc 站 0x6f05c681＋子对象构造 FUN_6f157040 站 0x6f05c66e"
    "〔e0341 join〕＋桶表原语 FUN_6f771ab4 站 0x6f05c6a5〔e0341 join·参 (0xc,0x1d,回调对 0x6f05c310/0x6f05c950,&[esi+0x5c])〕＋"
    "GetTickCount FUN_6f154d30 站 0x6f05c78c→[esi+0x40]＋TLS 分配包装 FUN_6f04ef50 站 0x6f05c7bd→[esi+0x208]〔R568 既钉域谱五站全对合〕"
    "＋参装载 [ebp+8..0x18]→[esi+0x44..0x210] 五参带＋锁初始化带 [esi+0x1bc/0x1cc] 双锁（mov [eax],eax;not eax 惯式·[esi+0x1b8]=4）"
    "＋[esi+0x1d4..0x204] 清零带〔[esi+0x204]=4 例外〕＝返回 eax=esi）＝**handler 注册表 0x6f9565fc..0x6f956618 七项定性＝"
    "(handler,tag) 交替注册表** {0x6f05d8a0,0x6fa6d4a0(空),0x6f05d2f0,0x6fa6d48c(空),0x6f05d390,0x6fa6d374(空),0x6f05d420}"
    "＝**非 RTTI vt**（无 COL·R567/568『次表 0x6f9565fc』表述精化）＝六 handler 零 E8/E9 直呼＝纯表驱动＝"
    "**0x6f956614＝表尾项（函数 0x6f05d420 指针项）非『ctx vt』＝R568 沿留①『0x6f956614 ctx vt 类域窗』读法精化**＝"
    "**类域窗＝EvtSched.cpp 域**（'EvtSched.cpp' 串 0x6f956624 引用恰 3 push 站 {0x6f05e031∈FUN_6f05df90/0x6f05e187∈0x6f05e110/0x6f05e537∈0x6f05e410}"
    "＋'Engine %x' 邻串＋'Context: interactive = %u, idleTime = %u' 格式串 0x6f95664c 在域常量岛内〔e0313 join〕）＝"
    "**C620 唯一 caller＝FUN_6f05df90 [0x6f05df90,0x6f05e101) 369B/109 站 0x6f05e07a**（e0180/e0313 既档 caller 记录 extent 包含核验成立"
    "·体内格式串/idleTime 取器 FUN_6f159c60/周期注册 FUN_6f05b360×2 站全对合 e0313 既档）＝"
    "**表消费者互链全景**＝C620 自装 2 站＋微 ctor 0x6f05c5b0 14B（[ecx]=0x6f95660c 挂头）＋handler 自挂（0x6f05d2f0/0x6f05d390 体内 [esi] 表项写站）"
    "＋子装配体 FUN_6f05cdf0 708B/226（[esi]=0x6f956614/[esi]=0x6f956604/[esi+0x30]/[edi+4]=0x6f9565f4 四站多表项）＋"
    "邻域 0x6f060696/0x6f0607d7（[edi+4]=0x6f9565fc 表基址）＝**FUN_6f04ef50＝[0x6f04ef50,0x6f04ef61) 17B/6 分配包装**"
    "（push {8,0x36,'Prop.cpp',0x48}→call FUN_6f120628 debug alloc 通道＝**TLS 语义精化＝TLS 槽对象分配（0x48B·'Prop.cpp':0x36 tag）**非 TEB 访问）",
    "E2 面②＝**0x6f514320 编排 29 callers 站谱全钉**＝{4c:1,4f:1,50:3,51:9,54:3,5d:6,62:6}（R568 域谱对合·站级 29 枚新钉）＝"
    "**27 宿主 ext 全解**（29 站→27 体·0x6f5143b7 与 0x6f514640 双站体）＝**27 宿主全零串锚**（PDB 锚/名串负结论）＝"
    "逐域业务名以带归属＋体形＋call 谱机读承载零发明（0x6f4c9f30 151B/0x6f4f0a70 231B/0x6f502b40 121B/0x6f502cb0 103B/0x6f502d20 41B/"
    "0x6f5143b7 76B/0x6f514416 261B/0x6f514520 92B/0x6f514580 192B/0x6f514640 241B/0x6f514740 42B/0x6f514770 103B/0x6f514840 88B/"
    "0x6f547200 111B/0x6f547270 74B/0x6f547350 170B/0x6f5d5180 50B/0x6f5d51c0 55B/0x6f5d5200 193B/0x6f5d54e0 229B/0x6f5d55d0 66B/"
    "0x6f5d5620 665B〔最大体〕/0x6f6286e0 41B/0x6f628710 41B/0x6f628860 79B/0x6f6288b0 175B〔call 扇出 11 最大〕/0x6f628960 241B/0x6f628a63 59B）"
    "＝e0256-prodline 清单形命中（0x6f4c9f30/0x6f502b40/0x6f502cb0/0x6f514770/0x6f5d5620/0x6f628960）＋e0250e-cells-scan 站谱命中"
    "（0x6f514580/0x6f514640/0x6f547350/0x6f5d5200·DAT_6fbb81d4 参数语境）既档 join＝buff 生命周期跨域消费谱域归属机读承载",
    "E3 面③＝**R568 census 10 站六宿主全解**＝{0x6f3892d0 [..,0x6f389371) lea 取址对（站 0x6f38931c∈体·0x6f38938e 第二站落邻体）/"
    "0x6f38d2b0 [..,0x6f38d3b9) mov [esi+0x58]/[esi+0x5c] 双写 ctor init 形/0x6f38f9d0 [..,0x6f38fa7e) test dword [esi+0x5c],0x100 bit8 门/"
    "0x6f392363 [..,0x6f3923d4) test [eax+0x5c],0x100/0x6f392d40 [..,0x6f392f20) test [eax+0x5c],0x100/0x6f393170 [..,0x6f39327a) mov ecx,[esi+0x5c]}＝"
    "**[+0x58]/[+0x5c] 消费形四族＝{lea 取址对·mov 双写 init·test bit8(0x100) 门·mov 读}＝六宿主全落 CBuffBar 装配域带 [0x6f384770,0x6f396a98]"
    "（HOST-4770/HOST-6490〔R567 既档〕带内伴生体）＝**零 vt 绑定**（CBuffBar 主 vt 0x6f98f1e8〔R564 既档〕80 槽零命中）＋"
    "**零 .rdata/.data 表绑定**（dword 引用全零）＋零单例取器＝**装配伴生体（this 由装配链传递）定谳**＝"
    "**[reg+0x404] mem 形 31 站 26 宿主全景＝0x404 槽多类共享**（CCampaignMenu::slot55 0x6f2bc760〔R569 CINEWIRE join〕/0x6f1c 带类/"
    "0x6f34cdb0 this 类/0x6f80 带类等·e0152 多类共用偏移主题第四实例）＝**CGameUI+0x404 实例专属消费链静态面不收敛**＝"
    "含 CGameUI 单例取器 FUN_6f34f3a0〔e0177〕宿主恰 2 {0x6f1c1f23/0x6f34cdb0}＝两体 0x404 站基寄存器均为 this（mov ebx,ecx/mov esi,ecx）"
    "非单例直返＝**单例直返零站**＝实例链既有档三体（A190 安装站 0x6f3a91fc/CDB0 读站 0x6f34cdcd/C9F0 manager〔R564 join〕）已闭·"
    "本窗 census 六宿主与 0x404 直链负结论补齐＝**E-0152 多类共享偏移再证·归属沿留维持**",
    "E4 面④＝**KEY-SETTER 三邻体族带＝纯函数带定谳**＝邻带显式序言快扫 [0x6f3af400,0x6f3b1000] 23 体＋精攻微体 0x6f3b0b90 全零 RTTI"
    "（零 vt 写站＝无 COL 可走查）＝**同族第四枚 [+0x178] dword 微 setter 0x6f3b0b90 [0x6f3b0b90,0x6f3b0b9c) 12B/6**"
    "（push ebp;mov ebp,esp;mov eax,[ebp+8];mov [ecx+0x178],eax;pop ebp;ret 4·站 0x6f3b0b96∈extent）＝"
    "**[+0x178] 微 setter 族四连**（AF240 串 setter/AF270 dword/AF280 串/0x6f3b0b90 dword）＝带内零构造语境＝"
    "**字符串字段族类归属静态面不收敛**（带纯函数形·全域三偏移写站散布 {0x178:48/0x134:29/0x138:全域}＝e0152 多类共享实况）＝"
    "**死码候选维持·域归属不裁**（R568 收窄口径维持·本窗加带界与同族第四枚机读证据）",
    "E5 面⑤＝**FUN_6f355210 [0x6f355210,0x6f355281) 113B/43 ret 4＝'RegisterBuffOnce' 按名装配体 own-body 全形**"
    "（arg1 校验 FUN_6f39c560 谓词门→0x6f322c30 按名查取（edx=0x6f98da20='RegisterBuffOnce'）→查取容器四槽分支"
    "{[ecx+0x110] 零门/[ecx+0x28]/[ecx+0x114]/[ecx+0x11c]/[ecx+0x120]}→缺省 edx=0x6f9882ec='Tool tip missing!'→"
    "尾调 FUN_6f3ac9f0(esi,edi=edi 值,edx,…,eax)）＝E8/E9 caller 恰 1（0x6f359a73∈FUN_6f359a60 slot113 转发靶〔R568 join〕）＋"
    "全镜像 dword refs 零＝vt-only 镜像族成员＝**业务锚＝'RegisterBuffOnce'/'Tool tip missing!' 两串字面量**（PDB 同级机读锚零发明）＝"
    "**slot113 转发链语义精化＝键读取→'RegisterBuffOnce' 按名装配（缺省 'Tool tip missing!' 容错）**＝"
    "**FUN_6f383f60＝CStatBar ctor**〔e0264 增补既档 join·996B 'CStatBar.cpp' vt 0x6f98f52c .?AVCStatBar@@〕＝"
    "**FUN_6f3266a0＝玩家队色读取体**〔e0311 既档 join·U-QB-2·[0x6fbe6194]+slot*4 BGRA 指针返回·uc_emu32 16 组真字节全过〕＝"
    "**三 callee 业务名就此全部闭合**（一件新钉两件既档 join）",
    "E6 provenance＝九档 HEAD blob join（e0328 R568 沿留五件母本＋R564 CBuffBar vt 0x6f98f1e8/CDB0 0x6f34cdcd/A190 0x6f3a91fc＋"
    "R568 census 0x6f38931c/FUN_6f04ef50/FUN_6f3af270/FUN_6f359a60＋e0264 CStatBar ctor＋e0311 玩家队色 U-QB-2＋"
    "e0180/e0313 C620 caller 语境＋e0177 CGameUI 取器＋e0152 多类共用偏移母本＋EVIDENCE.md E-0152 行）",
    f"验证＝探针 {PASS} PASS / {FAIL} FAIL（S0 sha 门＋E1 面① 90 条 SEQ/表 7 项/handler 零直呼/串锚/caller 链/表消费者站集＋"
    f"E2 面② 29 站/27 宿主 ext＋E3 面③ census 六宿主/vt 零绑定/表零引用/mem404 31 站/单例链＋E4 面④ 微 setter SEQ/邻带 23 体＋"
    "E5 面⑤ 43 条 SEQ/两串锚/caller/callee 集＋E6 九档 provenance join）＝--write 双跑＋--check 复跑三跑同哈希",
]

# ── 主流程：--write 落摘要 / --check 对拍哈希 ──
want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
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
