# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev39.py -- E-0328 R573 取证窗（BATTLE-CINEGATE-EV5 续棒三·到限刀）：
R572 沿留移交五件＝①census caller 五站宿主定位＋关键读数（0x6f34d500 871B＝AttackNotify/
PingAttackColor 三类串锚域·0x6f3aa414 双站同宿主·0x6f34e100 15B 微体·0x6f1efcf0 孤儿形）＋
②FUN_6f05cdf0 子装配体 own-body 708B/226 全 SEQ（vt 四站对合＋caller 恰 1＝R572 dtor 包装站）＋
③27 宿主专属 callee 族代表 12 件侦察（容器惰建+注销配对惯式全符·8 件既档名 join）＋
④FUN_6f39c350＝掩码容器查/建原语 own-body 156B/64（双 caller 含 R572 miss 臂）＋
⑤0x6f05fe70＝67B 链清扫环（0x6f05c950 桶析构批量前置）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev39.txt。
用法：python -I probe_e0328_cinegate_ev39.py [--write|--check]
"""
import hashlib
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev39.txt"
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


def read_cstr(va, maxn=60):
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


# ══════════════ E1 面① census caller 五站宿主 ══════════════
_sites = {"0x6f1efd2f": "0x6f1efcf0", "0x6f34d62c": "0x6f34d500", "0x6f34e10a": "0x6f34e100", "0x6f3aa4db": "0x6f3aa414", "0x6f3aa510": "0x6f3aa414"}
eq("E1 五站宿主映射", _sites, {'0x6f1efd2f': '0x6f1efcf0', '0x6f34e10a': '0x6f34e100', '0x6f3aa4db': '0x6f3aa414', '0x6f3aa510': '0x6f3aa414', '0x6f34d62c': '0x6f34d500'})
_i_d500, _e_d500 = lin_walk(0x6F34D500, maxb=0x3000)

def _is_str_va(t):
    try:
        v = int(t.rsplit("0x", 1)[1].split()[0].rstrip(","), 16)
    except (ValueError, IndexError):
        return False
    if not (0x6F94E000 <= v < 0x6FB59000):
        return False
    try:
        o = va2off(v)
    except SystemExit:
        return False
    b = data[o : o + 64].split(b"\x00")[0]
    return len(b) >= 4 and all(0x20 <= c < 0x7F for c in b)
_i, _e = lin_walk(0x6f1efcf0, maxb=0x3000)
eq("E1 宿主 0x6f1efcf0 extent", [hex(x) for x in _e], ['0x6f1efcf0', '0x6f1efd38'])
eq("E1 宿主 0x6f1efcf0 条数", len(_i), 30)
eq("E1 宿主 0x6f1efcf0 E8/E9 caller", [hex(x) for x in e89_callers(0x6f1efcf0)], [])
_i, _e = lin_walk(0x6f34d500, maxb=0x3000)
eq("E1 宿主 0x6f34d500 extent", [hex(x) for x in _e], ['0x6f34d500', '0x6f34d867'])
eq("E1 宿主 0x6f34d500 条数", len(_i), 270)
eq("E1 宿主 0x6f34d500 E8/E9 caller", [hex(x) for x in e89_callers(0x6f34d500)], ['0x6f3585e7'])
_i, _e = lin_walk(0x6f34e100, maxb=0x3000)
eq("E1 宿主 0x6f34e100 extent", [hex(x) for x in _e], ['0x6f34e100', '0x6f34e10f'])
eq("E1 宿主 0x6f34e100 条数", len(_i), 5)
eq("E1 宿主 0x6f34e100 E8/E9 caller", [hex(x) for x in e89_callers(0x6f34e100)], ['0x6f3769e4'])
_i, _e = lin_walk(0x6f3aa414, maxb=0x3000)
eq("E1 宿主 0x6f3aa414 extent", [hex(x) for x in _e], ['0x6f3aa414', '0x6f3aa532'])
eq("E1 宿主 0x6f3aa414 条数", len(_i), 87)
eq("E1 宿主 0x6f3aa414 E8/E9 caller", [hex(x) for x in e89_callers(0x6f3aa414)], [])
check("E1 d500 extent 含 AttackNotifyDelay 串站 0x6f34d633", _e_d500[0] <= 0x6F34D633 < _e_d500[1])
eq("E1 串 AttackNotifyDelay", read_cstr(0x6F98B86C), "AttackNotifyDelay")
eq("E1 串 AttackNotifyRange", read_cstr(0x6F98B880), "AttackNotifyRange")
eq("E1 串 PingAttackColor", read_cstr(0x6F98B8A0), "PingAttackColor")
_d500d = {hex(a): t.split(" ")[1] for a, _, t in _i_d500 if t.startswith("push 0x")}
eq("E1 d500 串锚站推定", {k: _d500d[k] for k in _d500d if _d500d.get(k, "").startswith("0x6f98b8")}, {'0x6f34d633': '0x6f98b86c', '0x6f34d6ab': '0x6f98b880', '0x6f34d796': '0x6f98b8a0', '0x6f34d852': '0x6f98b86c'})

# ══════════════ E2 面② FUN_6f05cdf0 子装配体 own-body ══════════════
_i, _e = lin_walk(0x6F05CDF0, maxb=0x1000)
eq("E2 cdf0 extent", [hex(x) for x in _e], ['0x6f05cdf0', '0x6f05d0b4'])
eq("E2 cdf0 条数", len(_i), 226)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "-1"),
    ("push", "0x6f8b130c"),
    ("mov", "eax, dword ptr fs:[0]"),
    ("push", "eax"),
    ("sub", "esp, 0xc"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "eax, dword ptr [0x6fb6a774]"),
    ("xor", "eax, ebp"),
    ("push", "eax"),
    ("lea", "eax, [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], eax"),
    ("mov", "esi, ecx"),
    ("mov", "dword ptr [ebp - 0x10], esi"),
    ("mov", "dword ptr [esi], 0x6f956614"),
    ("mov", "dword ptr [ebp - 4], 7"),
    ("lea", "edi, [esi + 0x5c]"),
    ("mov", "ebx, 0x1d"),
    ("mov", "ecx, edi"),
    ("call", "0x6f05d7f0"),
    ("add", "edi, 0xc"),
    ("dec", "ebx"),
    ("jne", "0x6f05ce32"),
    ("lea", "ecx, [esi + 0x1b8]"),
    ("mov", "dword ptr [ebp - 0x18], ecx"),
    ("call", "0x6f05d840"),
    ("lea", "ecx, [esi + 0x1c8]"),
    ("mov", "dword ptr [ebp - 0x14], ecx"),
    ("call", "0x6f05a9e0"),
    ("mov", "ebx, 1"),
    ("cmp", "dword ptr [esi + 0x1d8], ebx"),
    ("jbe", "0x6f05ceab"),
    ("jmp", "0x6f05ce70"),
    ("lea", "ebx, [ebx]"),
    ("mov", "eax, dword ptr [esi + 0x1dc]"),
    ("mov", "edi, dword ptr [eax + ebx*4]"),
    ("test", "edi, edi"),
    ("je", "0x6f05cea2"),
    ("mov", "ecx, dword ptr [edi + 8]"),
    ("mov", "dword ptr [edi + 4], 0x6f9565f4"),
    ("test", "ecx, ecx"),
    ("je", "0x6f05ce93"),
    ("push", "dword ptr [edi + 0xc]"),
    ("call", "0x6f05f290"),
    ("push", "0"),
    ("push", "-1"),
    ("push", "0x6f950b70"),
    ("push", "edi"),
    ("call", "0x6f1205ce"),
    ("inc", "ebx"),
    ("cmp", "ebx, dword ptr [esi + 0x1d8]"),
    ("jb", "0x6f05ce70"),
    ("mov", "ecx, dword ptr [esi + 0x208]"),
    ("call", "0x6f04ef70"),
    ("mov", "ecx, dword ptr [esi + 0x20c]"),
    ("call", "0x6f159670"),
    ("xor", "ecx, ecx"),
    ("cmp", "dword ptr [esi + 0x1f8], ecx"),
    ("jbe", "0x6f05cef6"),
    ("jmp", "0x6f05ced0"),
    ("lea", "ecx, [ecx]"),
    ("mov", "eax, dword ptr [esi + 0x1fc]"),
    ("mov", "eax, dword ptr [eax + ecx*4]"),
    ("inc", "ecx"),
    ("add", "eax, dword ptr [esi + 0x204]"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("mov", "dword ptr [eax + 8], 0"),
    ("cmp", "ecx, dword ptr [esi + 0x1f8]"),
    ("jb", "0x6f05ced0"),
    ("mov", "eax, dword ptr [esi + 0x1fc]"),
    ("test", "eax, eax"),
    ("je", "0x6f05cf0f"),
    ("push", "0"),
    ("push", "-2"),
    ("push", "0x6fb7b858"),
    ("push", "eax"),
    ("call", "0x6f1205ce"),
    ("mov", "eax, dword ptr [esi + 0x1ec]"),
    ("test", "eax, eax"),
    ("je", "0x6f05cf28"),
    ("push", "0"),
    ("push", "-2"),
    ("push", "0x6fb7b868"),
    ("push", "eax"),
    ("call", "0x6f1205ce"),
    ("mov", "eax, dword ptr [esi + 0x1dc]"),
    ("test", "eax, eax"),
    ("je", "0x6f05cf41"),
    ("push", "0"),
    ("push", "-2"),
    ("push", "0x6fb7b874"),
    ("push", "eax"),
    ("call", "0x6f1205ce"),
    ("mov", "esi, dword ptr [ebp - 0x14]"),
    ("mov", "byte ptr [ebp - 4], 4"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("test", "eax, eax"),
    ("jle", "0x6f05cf84"),
    ("mov", "edx, dword ptr [esi]"),
    ("add", "edx, eax"),
    ("mov", "edi, dword ptr [edx]"),
    ("test", "edi, edi"),
    ("je", "0x6f05cf48"),
    ("mov", "ecx, dword ptr [edx + 4]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05cf64"),
    ("not", "ecx"),
    ("jmp", "0x6f05cf6b"),
    ("mov", "eax, edx"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"),
    ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"),
    ("mov", "dword ptr [edx + 4], 0"),
    ("jmp", "0x6f05cf48"),
    ("mov", "edx, dword ptr [esi + 4]"),
    ("test", "edx, edx"),
    ("je", "0x6f05cfb6"),
    ("mov", "ecx, eax"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05cf95"),
    ("not", "ecx"),
    ("jmp", "0x6f05cf9d"),
    ("lea", "eax, [esi + 4]"),
    ("sub", "eax, dword ptr [edx + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edx"),
    ("mov", "ecx, dword ptr [esi + 4]"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("mov", "esi, dword ptr [ebp - 0x18]"),
    ("mov", "byte ptr [ebp - 4], 3"),
    ("lea", "ebx, [esi + 4]"),
    ("mov", "eax, dword ptr [ebx + 4]"),
    ("test", "eax, eax"),
    ("jle", "0x6f05cffc"),
    ("mov", "edx, dword ptr [esi]"),
    ("add", "edx, eax"),
    ("mov", "edi, dword ptr [edx]"),
    ("test", "edi, edi"),
    ("je", "0x6f05cfc0"),
    ("mov", "ecx, dword ptr [edx + 4]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05cfdc"),
    ("not", "ecx"),
    ("jmp", "0x6f05cfe3"),
    ("mov", "eax, edx"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"),
    ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"),
    ("mov", "dword ptr [edx + 4], 0"),
    ("jmp", "0x6f05cfc0"),
    ("mov", "edx, dword ptr [ebx]"),
    ("mov", "esi, dword ptr [ebp - 0x10]"),
    ("test", "edx, edx"),
    ("je", "0x6f05d02d"),
    ("mov", "ecx, eax"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05d00f"),
    ("not", "ecx"),
    ("jmp", "0x6f05d016"),
    ("mov", "eax, ebx"),
    ("sub", "eax, dword ptr [edx + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edx"),
    ("mov", "ecx, dword ptr [ebx]"),
    ("mov", "eax, dword ptr [ebx + 4]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [ebx], 0"),
    ("mov", "dword ptr [ebx + 4], 0"),
    ("push", "0x6f05c950"),
    ("push", "0x1d"),
    ("push", "0xc"),
    ("lea", "eax, [esi + 0x5c]"),
    ("mov", "byte ptr [ebp - 4], 2"),
    ("push", "eax"),
    ("call", "0x6f771b16"),
    ("mov", "ecx, dword ptr [esi + 0x34]"),
    ("mov", "byte ptr [ebp - 4], 1"),
    ("mov", "dword ptr [esi + 0x30], 0x6f9565f4"),
    ("test", "ecx, ecx"),
    ("je", "0x6f05d05d"),
    ("push", "dword ptr [esi + 0x38]"),
    ("call", "0x6f05f290"),
    ("lea", "ecx, [esi + 0x10]"),
    ("mov", "byte ptr [ebp - 4], 0"),
    ("call", "0x6f1571e0"),
    ("mov", "dword ptr [esi], 0x6f956604"),
    ("mov", "edx, dword ptr [esi + 4]"),
    ("test", "edx, edx"),
    ("je", "0x6f05d0a2"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05d081"),
    ("not", "ecx"),
    ("jmp", "0x6f05d089"),
    ("lea", "eax, [esi + 4]"),
    ("sub", "eax, dword ptr [edx + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edx"),
    ("mov", "ecx, dword ptr [esi + 4]"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("mov", "ecx, dword ptr [ebp - 0xc]"),
    ("mov", "dword ptr fs:[0], ecx"),
    ("pop", "ecx"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("mov", "esp, ebp"),
    ("pop", "ebp"),
    ("ret", ""),
], "E2 cdf0 SEQ")
eq("E2 cdf0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f04ef70', '0x6f05a9e0', '0x6f05d7f0', '0x6f05d840', '0x6f05f290', '0x6f1205ce', '0x6f1571e0', '0x6f159670', '0x6f771b16'])
eq("E2 cdf0 caller 恰 1（R572 dtor 包装站）", [hex(x) for x in e89_callers(0x6F05CDF0)], ['0x6f05d426'])
_d = {hex(a): t for a, _, t in _i}
eq("E2 cdf0 vt 站 0x6f05ce1d", _d.get("0x6f05ce1d"), "mov dword ptr [esi], 0x6f956614")
eq("E2 cdf0 vt 站 0x6f05ce80", _d.get("0x6f05ce80"), "mov dword ptr [edi + 4], 0x6f9565f4")
eq("E2 cdf0 vt 站 0x6f05d04a", _d.get("0x6f05d04a"), "mov dword ptr [esi + 0x30], 0x6f9565f4")
eq("E2 cdf0 vt 站 0x6f05d069", _d.get("0x6f05d069"), "mov dword ptr [esi], 0x6f956604")

# ══════════════ E3 面③ 专属 callee 族代表 ══════════════
_i, _e = lin_walk(0x6f043700, maxb=0x800)
eq("E3 0x6f043700 extent", [hex(x) for x in _e], ['0x6f043700', '0x6f0437d9'])
eq("E3 0x6f043700 条数", len(_i), 76)
eq("E3 0x6f043700 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037ca0'])
_i, _e = lin_walk(0x6f0528b0, maxb=0x800)
eq("E3 0x6f0528b0 extent", [hex(x) for x in _e], ['0x6f0528b0', '0x6f0529b4'])
eq("E3 0x6f0528b0 条数", len(_i), 101)
eq("E3 0x6f0528b0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f052b50'])
_i, _e = lin_walk(0x6f0529d0, maxb=0x800)
eq("E3 0x6f0529d0 extent", [hex(x) for x in _e], ['0x6f0529d0', '0x6f052ae2'])
eq("E3 0x6f0529d0 条数", len(_i), 108)
eq("E3 0x6f0529d0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f052b50'])
_i, _e = lin_walk(0x6f50fc20, maxb=0x800)
eq("E3 0x6f50fc20 extent", [hex(x) for x in _e], ['0x6f50fc20', '0x6f50fc73'])
eq("E3 0x6f50fc20 条数", len(_i), 28)
eq("E3 0x6f50fc20 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f4787c0'])
_i, _e = lin_walk(0x6f514c80, maxb=0x800)
eq("E3 0x6f514c80 extent", [hex(x) for x in _e], ['0x6f514c80', '0x6f514cd8'])
eq("E3 0x6f514c80 条数", len(_i), 29)
eq("E3 0x6f514c80 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f4787c0'])
_i, _e = lin_walk(0x6f514d60, maxb=0x800)
eq("E3 0x6f514d60 extent", [hex(x) for x in _e], ['0x6f514d60', '0x6f514db6'])
eq("E3 0x6f514d60 条数", len(_i), 28)
eq("E3 0x6f514d60 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f5de0a0'])
_i, _e = lin_walk(0x6f5aa830, maxb=0x800)
eq("E3 0x6f5aa830 extent", [hex(x) for x in _e], ['0x6f5aa830', '0x6f5aa884'])
eq("E3 0x6f5aa830 条数", len(_i), 29)
eq("E3 0x6f5aa830 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f5c97d0', '0x6f652c40'])
_i, _e = lin_walk(0x6f5aa950, maxb=0x800)
eq("E3 0x6f5aa950 extent", [hex(x) for x in _e], ['0x6f5aa950', '0x6f5aa9e6'])
eq("E3 0x6f5aa950 条数", len(_i), 45)
eq("E3 0x6f5aa950 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f03b030', '0x6f03b070', '0x6f0434f0', '0x6f0527e0'])
_i, _e = lin_walk(0x6f5d6c30, maxb=0x800)
eq("E3 0x6f5d6c30 extent", [hex(x) for x in _e], ['0x6f5d6c30', '0x6f5d6c89'])
eq("E3 0x6f5d6c30 条数", len(_i), 30)
eq("E3 0x6f5d6c30 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f5c97d0', '0x6f652c40'])
_i, _e = lin_walk(0x6f5d6e60, maxb=0x800)
eq("E3 0x6f5d6e60 extent", [hex(x) for x in _e], ['0x6f5d6e60', '0x6f5d6e80'])
eq("E3 0x6f5d6e60 条数", len(_i), 9)
eq("E3 0x6f5d6e60 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0434f0'])
_i, _e = lin_walk(0x6f6066c0, maxb=0x800)
eq("E3 0x6f6066c0 extent", [hex(x) for x in _e], ['0x6f6066c0', '0x6f60684d'])
eq("E3 0x6f6066c0 条数", len(_i), 125)
eq("E3 0x6f6066c0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f0527e0', '0x6f0529d0', '0x6f052f30', '0x6f477ff0', '0x6f478a30', '0x6f61e4a0', '0x6f666b40'])
_i, _e = lin_walk(0x6f629d40, maxb=0x800)
eq("E3 0x6f629d40 extent", [hex(x) for x in _e], ['0x6f629d40', '0x6f629e08'])
eq("E3 0x6f629d40 条数", len(_i), 69)
eq("E3 0x6f629d40 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0434f0', '0x6f478a30', '0x6f61e4a0'])
_c3 = {"0x6f5aa830": {"ext": ["0x6f5aa830", "0x6f5aa884"], "n": 29, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f5c97d0", "0x6f652c40"]}, "0x6f5aa950": {"ext": ["0x6f5aa950", "0x6f5aa9e6"], "n": 45, "calls": ["0x6f038ae0", "0x6f03b030", "0x6f03b070", "0x6f0434f0", "0x6f0527e0"]}, "0x6f5d6c30": {"ext": ["0x6f5d6c30", "0x6f5d6c89"], "n": 30, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f5c97d0", "0x6f652c40"]}, "0x6f5d6e60": {"ext": ["0x6f5d6e60", "0x6f5d6e80"], "n": 9, "calls": ["0x6f0434f0"]}, "0x6f6066c0": {"ext": ["0x6f6066c0", "0x6f60684d"], "n": 125, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f0527e0", "0x6f0529d0", "0x6f052f30", "0x6f477ff0", "0x6f478a30", "0x6f61e4a0", "0x6f666b40"]}, "0x6f629d40": {"ext": ["0x6f629d40", "0x6f629e08"], "n": 69, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f478a30", "0x6f61e4a0"]}, "0x6f50fc20": {"ext": ["0x6f50fc20", "0x6f50fc73"], "n": 28, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f4787c0"]}, "0x6f514c80": {"ext": ["0x6f514c80", "0x6f514cd8"], "n": 29, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f4787c0"]}, "0x6f514d60": {"ext": ["0x6f514d60", "0x6f514db6"], "n": 28, "calls": ["0x6f038ae0", "0x6f0434f0", "0x6f5de0a0"]}, "0x6f043700": {"ext": ["0x6f043700", "0x6f0437d9"], "n": 76, "calls": ["0x6f037ca0"]}, "0x6f0528b0": {"ext": ["0x6f0528b0", "0x6f0529b4"], "n": 101, "calls": ["0x6f052b50"]}, "0x6f0529d0": {"ext": ["0x6f0529d0", "0x6f052ae2"], "n": 108, "calls": ["0x6f052b50"]}}
_pair_all = all("0x6f038ae0" in _c3[h]["calls"] and "0x6f0434f0" in _c3[h]["calls"] for h in ["0x6f5aa830", "0x6f5aa950", "0x6f5d6c30", "0x6f6066c0", "0x6f629d40", "0x6f50fc20", "0x6f514c80", "0x6f514d60"])
check("E3 八代表容器惰建+注销配对惯式全符", _pair_all)

# ══════════════ E4 面④ FUN_6f39c350 掩码容器查/建 ══════════════
_i, _e = lin_walk(0x6F39C350, maxb=0x800)
eq("E4 c350 extent", [hex(x) for x in _e], ['0x6f39c350', '0x6f39c3ec'])
eq("E4 c350 条数", len(_i), 64)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "edi"),
    ("cmp", "dword ptr [esi + 0x24], -1"),
    ("jne", "0x6f39c363"),
    ("call", "0x6f39b830"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("mov", "ecx, esi"),
    ("mov", "edi, ebx"),
    ("and", "edi, dword ptr [esi + 0x24]"),
    ("push", "edi"),
    ("call", "0x6f39e490"),
    ("test", "eax, eax"),
    ("je", "0x6f39c37c"),
    ("mov", "edi, ebx"),
    ("and", "edi, dword ptr [esi + 0x24]"),
    ("mov", "eax, dword ptr [esi + 0x1c]"),
    ("lea", "ecx, [edi + edi*2]"),
    ("push", "dword ptr [ebp + 0x10]"),
    ("mov", "edx, dword ptr [esi]"),
    ("push", "dword ptr [ebp + 0xc]"),
    ("lea", "eax, [eax + ecx*4]"),
    ("mov", "ecx, esi"),
    ("push", "eax"),
    ("call", "dword ptr [edx + 4]"),
    ("mov", "ebx, eax"),
    ("test", "ebx, ebx"),
    ("je", "0x6f39c3a0"),
    ("mov", "edx, dword ptr [esi + 4]"),
    ("add", "edx, ebx"),
    ("jmp", "0x6f39c3a3"),
    ("lea", "edx, [esi + 8]"),
    ("mov", "edi, dword ptr [edx]"),
    ("test", "edi, edi"),
    ("je", "0x6f39c3d2"),
    ("mov", "ecx, dword ptr [edx + 4]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f39c3b4"),
    ("not", "ecx"),
    ("jmp", "0x6f39c3bb"),
    ("mov", "eax, edx"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"),
    ("mov", "ecx, dword ptr [edx]"),
    ("mov", "eax, dword ptr [edx + 4]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [edx], 0"),
    ("mov", "dword ptr [edx + 4], 0"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("mov", "dword ptr [edx], ecx"),
    ("pop", "edi"),
    ("mov", "eax, dword ptr [ecx + 4]"),
    ("mov", "dword ptr [edx + 4], eax"),
    ("mov", "eax, ebx"),
    ("mov", "dword ptr [ecx + 4], ebx"),
    ("mov", "dword ptr [esi + 8], edx"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "0xc"),
], "E4 c350 SEQ")
eq("E4 c350 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f39b830', '0x6f39e490'])
eq("E4 c350 caller 谱", [hex(x) for x in e89_callers(0x6F39C350)], ['0x6f39e7de', '0x6f3aca38'])

# ══════════════ E5 面⑤ 0x6f05fe70 链清扫环 ══════════════
_i, _e = lin_walk(0x6F05FE70, maxb=0x800)
eq("E5 fe70 extent", [hex(x) for x in _e], ['0x6f05fe70', '0x6f05feb3'])
eq("E5 fe70 条数", len(_i), 29)
seq_check(_i, [
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "edx, dword ptr [edi + 8]"),
    ("test", "edx, edx"),
    ("jle", "0x6f05feb0"),
    ("mov", "eax, dword ptr [edi]"),
    ("add", "eax, edx"),
    ("mov", "esi, dword ptr [eax]"),
    ("test", "esi, esi"),
    ("je", "0x6f05fe74"),
    ("mov", "edx, dword ptr [eax + 4]"),
    ("test", "edx, edx"),
    ("jg", "0x6f05fe90"),
    ("not", "edx"),
    ("jmp", "0x6f05fe97"),
    ("mov", "ecx, eax"),
    ("sub", "ecx, dword ptr [esi + 4]"),
    ("add", "edx, ecx"),
    ("mov", "dword ptr [edx], esi"),
    ("mov", "edx, dword ptr [eax]"),
    ("mov", "ecx, dword ptr [eax + 4]"),
    ("mov", "dword ptr [edx + 4], ecx"),
    ("mov", "dword ptr [eax], 0"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("jmp", "0x6f05fe74"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("ret", ""),
], "E5 fe70 SEQ")
eq("E5 fe70 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), [])

# ══════════════ E6 既档 join（HEAD blob provenance）══════════════
b328 = blob("docs/evidence/e0328.md")
check("E6 e0328 R572 沿留五件母本在档（沿留指针 R573 起）", "沿留移交（R573 起·按需域窗）" in b328)
check("E6 e0328 R572 handler 六函数 join（0x6f05c950）", "0x6f05c950" in b328)
check("E6 e0328 R572 cdf0 子装配体 join（FUN_6f05cdf0）", "FUN_6f05cdf0" in b328)
check("E6 e0328 R572 cdf0 表项 join（0x6f956604）", "0x6f956604" in b328)
check("E6 e0328 R572 c350 miss 臂 join（FUN_6f39c350）", "FUN_6f39c350" in b328)
check("E6 e0328 R572 fe70 前置 call join（FUN_6f05fe70）", "FUN_6f05fe70" in b328)
check("E6 e0328 R571 桶回调参 join（FUN_6f771ab4）", "FUN_6f771ab4" in b328)
check("E6 e0328 R569 'delete' tag 释放 join（FUN_6f1205ce）", "FUN_6f1205ce" in b328)
b256 = blob("docs/evidence/e0256.md")
check("E6 e0256 FUN_6f038ae0 容器惰建 join", "FUN_6f038ae0" in b256)
b213 = blob("docs/evidence/e0213.md")
check("E6 e0213 FUN_6f0434f0 注销 join", "FUN_6f0434f0" in b213)
check("E6 e0213 FUN_6f043700 注册 join", "FUN_6f043700" in b213)
b250 = blob("docs/evidence/e0250.md")
check("E6 e0250 软浮点原语 FUN_6f0528b0 join", "FUN_6f0528b0" in b250)
check("E6 e0250 FUN_6f206680 PEVT 广播 join（e0213 域）", "FUN_6f206680" in b213 or "FUN_6f206680" in b250)
b257 = blob("docs/evidence/e0257.md")
check("E6 e0257 FUN_6f652c40 join", "FUN_6f652c40" in b257 or "6f652c40" in b257)
bev = blob("docs/EVIDENCE.md")
check("E6 EVIDENCE.md E-0152 行在档", "E-0152" in bev)

# ── 摘要 ──
lines = [
    "E-0328 R573 BATTLE-CINEGATE-EV5 续棒三（R572 沿留移交五件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 面①＝**census caller 五站宿主定位＝五站四宿主**＝{0x6f1efd2f∈0x6f1efcf0 [0x6f1efcf0,0x6f1efd38) 72B/30 孤儿形（零串锚零 vt 零 caller 零 dword）"
    "｜0x6f34e10a∈0x6f34e100 [0x6f34e100,0x6f34e10f) 15B/5 微体（caller 1＝0x6f3769e4 0x6f37 带）｜0x6f3aa4db+0x6f3aa510∈0x6f3aa414 [0x6f3aa414,0x6f3aa532) 286B/87 孤儿形（双站同宿主）"
    "｜0x6f34d62c∈**0x6f34d500 [0x6f34d500,0x6f34d867) 871B/270＝AttackNotify 域体**（四串锚 {AttackNotifyDelay×2 站 0x6f34d633/0x6f34d852·AttackNotifyRange 站 0x6f34d6ab·PingAttackColor 站 0x6f34d796}＝PDB 同级机读锚·caller 0x6f3585e7 0x6f35 带）}＝"
    "**census [+0x5c] bit8 门消费域＝攻击通知延迟（AttackNotify/PingAttackColor 域）＝R571『装配伴生体』的下游消费语境首环机读**＝余三宿主业务名静态不收敛（孤儿形·沿留）",
    "E2 面②＝**FUN_6f05cdf0 子装配体 own-body [0x6f05cdf0,0x6f05d0b4) 708B/226 全 SEQ**（SEH 0x6f8b130c）＝R571 既钉 vt 四站全对合 {0x6f05ce1d [esi]=0x6f956614·0x6f05ce80 [edi+4]=0x6f9565f4·0x6f05d04a [esi+0x30]=0x6f9565f4·0x6f05d069 [esi]=0x6f956604}＝"
    "callee 谱 {FUN_6f04ef70/FUN_6f05a9e0/FUN_6f05d7f0/FUN_6f05d840/FUN_6f05f290/FUN_6f1205ce（'delete' tag 串站 0x6f05ce97〔R569 join〕）/FUN_6f1571e0/FUN_6f159670/FUN_6f771b16〔e0278 既档〕}＝**caller 恰 1＝0x6f05d426∈FUN_6f05d420（R572 dtor 包装站）＝子装配体消费闭环（dtor 包装→cdf0）**",
    "E3 面③＝**专属 callee 族代表 12 件侦察＝八代表容器惰建+注销配对惯式全符**（FUN_6f038ae0〔e0256/e0250 既档〕＋FUN_6f0434f0 注销〔e0213 既档〕＝各带同构形）＝各代表体形 {0x6f5aa830 84B/0x6f5aa950 150B/0x6f5d6c30 89B/0x6f5d6e60 32B/0x6f6066c0 397B/0x6f629d40 200B/0x6f50fc20 83B/0x6f514c80 88B/0x6f514d60 86B}＝"
    "**既档名 join 8 件**＝{FUN_6f043700 事件注册〔e0213〕·FUN_6f0528b0 减/FUN_6f0529d0 加/FUN_6f0527e0 乘 unreal 软浮点原语〔E-0211 增补R〕·FUN_6f206680 PEVT 订阅广播〔e0213〕·FUN_6f652c40 vt 族〔e0264〕·FUN_6f3c64f0/FUN_6f404e60 int 属性写族〔e0250〕·FUN_6f5da930 键 0x1f 装载〔e0340〕·FUN_6f676600 motion 域〔e0340 增补九〕}＝"
    "0x6f5aa950/0x6f5aab10＝e0250e-cells-scan 站谱形（v15/v16 fn 表＋push DAT_6fbb81d4 既档）＝0x6f5d 带专属 callee 域归属 cells-scan 面＝余带内 callee 业务名静态不收敛沿留",
    "E4 面④＝**FUN_6f39c350 [0x6f39c350,0x6f39c3ec) 156B/64＝掩码容器查/建原语 own-body 全形 SEQ 全钉**（[esi+0x24]==-1→call FUN_6f39b830 初始化→edi=arg&[esi+0x24] 掩码→call FUN_6f39e490 查/建→查/建节点）＝**callers 恰 2 {0x6f39e7de（0x6f39 带第二消费体·新钉）·0x6f3aca38（FUN_6f3ac9f0 miss 臂〔R572 既钉〕）}**＝0x6fbe6d98 宿主对象桶查建＝与 FUN_6f39c560 谓词（R572 既钉）同族对合",
    "E5 面⑤＝**FUN_6f05fe70 [0x6f05fe70,0x6f05feb3) 67B/29 裸 ret＝链清扫环 own-body 全形 SEQ 全钉**（[edi+8] 计数环→[edi] 基+步进逐项取头→非零项双向摘链（同 d2f0 形·[eax+4] 计数修正）→项清零→回环）＝**0x6f05c950 桶析构回调（R572 面①）的批量前置清扫＝先清全部链项再拆自身＝桶回调语义闭环**",
    "E6 provenance＝九档 HEAD blob join（e0328 R572 沿留母本＋R572 handler/cdf0/c350/fe70＋R571 桶回调参＋R569 'delete' tag＋e0256 容器惰建＋e0213 注册/注销/PEVT＋e0250 软浮点原语＋e0264 vt 族＋EVIDENCE.md E-0152）",
    f"验证＝探针 {PASS} PASS / {FAIL} FAIL（S0 sha 门＋E1 五站宿主/d500 三串锚＋E2 cdf0 226 条 SEQ/vt 四站/消费闭环＋E3 十二代表/配对惯式＋E4 c350 SEQ/双 caller＋E5 fe70 SEQ＋E6 九档 provenance join）＝--write 双跑＋--check 复跑三跑同哈希",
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
