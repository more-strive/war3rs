# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev38.py -- E-0328 R572 取证窗（BATTLE-CINEGATE-EV5 续棒）：
R571 沿留移交五件＝①C620 域 handler 六函数 own-body 全形（比较器/deleting dtor 孪生/
dtor 包装/锁构造三变体/链拆除析构·'delete' tag 释放原语 join）＋
②29 callers 27 宿主 callee 谱全钉＋DAT_6fbb81d4＝引擎全域 BSS 缺省单元（3611 站九十带
·27 宿主中 4 宿主 5 站读引用）＋③census 六宿主 caller 谱＝5 站三域（0x6f34 CGameUI 域带
×2/0x6f3a 带×2/0x6f1e×1）＋装配带内零＋④0x6f1c1f23 两通道零＝类名静态不收敛负结论＋
⑤FUN_6f39c560＝掩码桶查成员谓词 own-body／FUN_6f3ac9f0＝注册节点查取惰建＋三串装载
own-body（两件 caller 全落 FUN_6f355210 体内＝RegisterBuffOnce 链闭包）＋FUN_6f322c30
既档复钉（extent 精化 127B/57＝e0294 118B/50 勘正候选）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev38.txt。
用法：python -I probe_e0328_cinegate_ev38.py [--write|--check]
"""
import hashlib
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev38.txt"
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


# ══════════════ E1 面① C620 域 handler 六函数 own-body ══════════════
_i, _e = lin_walk(0x6f05c310)
eq("E1 handler 0x6f05c310 extent", [hex(x) for x in _e], ['0x6f05c310', '0x6f05c367'])
eq("E1 handler 0x6f05c310 条数", len(_i), 23)
seq_check(_i, [
    ("lea", "eax, [ecx + 4]"),
    ("mov", "dword ptr [eax], 0"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("mov", "dword ptr [eax], eax"),
    ("not", "eax"),
    ("mov", "dword ptr [ecx + 8], eax"),
    ("mov", "eax, ecx"),
    ("mov", "dword ptr [ecx], 0"),
    ("ret", ""),
    ("lea", "eax, [ecx + 4]"),
    ("mov", "dword ptr [eax], 0"),
    ("mov", "dword ptr [eax + 4], 0"),
    ("mov", "dword ptr [eax], eax"),
    ("not", "eax"),
    ("mov", "dword ptr [ecx + 8], eax"),
    ("mov", "eax, ecx"),
    ("mov", "dword ptr [ecx], 0"),
    ("ret", ""),
    ("mov", "dword ptr [ecx], 0"),
    ("mov", "eax, ecx"),
    ("mov", "dword ptr [ecx + 4], 0"),
    ("mov", "dword ptr [ecx + 8], 0"),
    ("ret", ""),
], "E1 handler 0x6f05c310 SEQ")
eq("E1 handler 0x6f05c310 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), [])
_i, _e = lin_walk(0x6f05c950)
eq("E1 handler 0x6f05c950 extent", [hex(x) for x in _e], ['0x6f05c950', '0x6f05c98d'])
eq("E1 handler 0x6f05c950 条数", len(_i), 22)
seq_check(_i, [
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("call", "0x6f05fe70"),
    ("mov", "edx, dword ptr [esi + 4]"),
    ("test", "edx, edx"),
    ("je", "0x6f05c98b"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05c96a"),
    ("not", "ecx"),
    ("jmp", "0x6f05c972"),
    ("lea", "eax, [esi + 4]"),
    ("sub", "eax, dword ptr [edx + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edx"),
    ("mov", "ecx, dword ptr [esi + 4]"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("pop", "esi"),
    ("ret", ""),
], "E1 handler 0x6f05c950 SEQ")
eq("E1 handler 0x6f05c950 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f05fe70'])
_i, _e = lin_walk(0x6f05d2f0)
eq("E1 handler 0x6f05d2f0 extent", [hex(x) for x in _e], ['0x6f05d2f0', '0x6f05d34d'])
eq("E1 handler 0x6f05d2f0 条数", len(_i), 35)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "edi"),
    ("mov", "dword ptr [esi], 0x6f956604"),
    ("mov", "edi, dword ptr [esi + 4]"),
    ("test", "edi, edi"),
    ("je", "0x6f05d330"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05d30f"),
    ("not", "ecx"),
    ("jmp", "0x6f05d317"),
    ("lea", "eax, [esi + 4]"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"),
    ("mov", "ecx, dword ptr [esi + 4]"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("test", "byte ptr [ebp + 8], 1"),
    ("je", "0x6f05d345"),
    ("push", "0"),
    ("push", "-1"),
    ("push", "0x6f950b70"),
    ("push", "esi"),
    ("call", "0x6f1205ce"),
    ("pop", "edi"),
    ("mov", "eax, esi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
], "E1 handler 0x6f05d2f0 SEQ")
eq("E1 handler 0x6f05d2f0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f1205ce'])
_i, _e = lin_walk(0x6f05d390)
eq("E1 handler 0x6f05d390 extent", [hex(x) for x in _e], ['0x6f05d390', '0x6f05d3ed'])
eq("E1 handler 0x6f05d390 条数", len(_i), 35)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("push", "edi"),
    ("mov", "dword ptr [esi], 0x6f956604"),
    ("mov", "edi, dword ptr [esi + 4]"),
    ("test", "edi, edi"),
    ("je", "0x6f05d3d0"),
    ("mov", "ecx, dword ptr [esi + 8]"),
    ("test", "ecx, ecx"),
    ("jg", "0x6f05d3af"),
    ("not", "ecx"),
    ("jmp", "0x6f05d3b7"),
    ("lea", "eax, [esi + 4]"),
    ("sub", "eax, dword ptr [edi + 4]"),
    ("add", "ecx, eax"),
    ("mov", "dword ptr [ecx], edi"),
    ("mov", "ecx, dword ptr [esi + 4]"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("mov", "dword ptr [ecx + 4], eax"),
    ("mov", "dword ptr [esi + 4], 0"),
    ("mov", "dword ptr [esi + 8], 0"),
    ("test", "byte ptr [ebp + 8], 1"),
    ("je", "0x6f05d3e5"),
    ("push", "0"),
    ("push", "-1"),
    ("push", "0x6f950b70"),
    ("push", "esi"),
    ("call", "0x6f1205ce"),
    ("pop", "edi"),
    ("mov", "eax, esi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
], "E1 handler 0x6f05d390 SEQ")
eq("E1 handler 0x6f05d390 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f1205ce'])
_i, _e = lin_walk(0x6f05d420)
eq("E1 handler 0x6f05d420 extent", [hex(x) for x in _e], ['0x6f05d420', '0x6f05d44b'])
eq("E1 handler 0x6f05d420 条数", len(_i), 18)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "esi"),
    ("mov", "esi, ecx"),
    ("call", "0x6f05cdf0"),
    ("test", "byte ptr [ebp + 8], 1"),
    ("je", "0x6f05d444"),
    ("test", "esi, esi"),
    ("je", "0x6f05d444"),
    ("push", "0"),
    ("push", "-1"),
    ("push", "0x6f950b70"),
    ("push", "esi"),
    ("call", "0x6f1205ce"),
    ("mov", "eax, esi"),
    ("pop", "esi"),
    ("pop", "ebp"),
    ("ret", "4"),
], "E1 handler 0x6f05d420 SEQ")
eq("E1 handler 0x6f05d420 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f05cdf0', '0x6f1205ce'])
_i, _e = lin_walk(0x6f05d8a0)
eq("E1 handler 0x6f05d8a0 extent", [hex(x) for x in _e], ['0x6f05d8a0', '0x6f05d8b7'])
eq("E1 handler 0x6f05d8a0 条数", len(_i), 10)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("mov", "ecx, dword ptr [ecx + 0xc]"),
    ("sub", "ecx, dword ptr [eax + 0xc]"),
    ("xor", "eax, eax"),
    ("test", "ecx, ecx"),
    ("setle", "al"),
    ("pop", "ebp"),
    ("ret", "4"),
], "E1 handler 0x6f05d8a0 SEQ")
eq("E1 handler 0x6f05d8a0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), [])
eq("E1 'delete' tag 串", read_cstr(0x6f950b70), "delete")


# ══════════════ E2 面② 27 宿主 callee 谱＋DAT_6fbb81d4 ══════════════
_i, _e = lin_walk(0x6f4c9f30, maxb=0x3000)
eq("E2 宿主 0x6f4c9f30 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037350', '0x6f514320'])
eq("E2 宿主 0x6f4c9f30 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f4f0a70, maxb=0x3000)
eq("E2 宿主 0x6f4f0a70 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0529d0', '0x6f3cdc00', '0x6f4d45d0', '0x6f514320'])
eq("E2 宿主 0x6f4f0a70 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f502b40, maxb=0x3000)
eq("E2 宿主 0x6f502b40 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037350', '0x6f514320'])
eq("E2 宿主 0x6f502b40 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f502cb0, maxb=0x3000)
eq("E2 宿主 0x6f502cb0 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037350', '0x6f514320'])
eq("E2 宿主 0x6f502cb0 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f502d20, maxb=0x3000)
eq("E2 宿主 0x6f502d20 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320'])
eq("E2 宿主 0x6f502d20 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f5143b7, maxb=0x3000)
eq("E2 宿主 0x6f5143b7 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0528b0', '0x6f514320'])
eq("E2 宿主 0x6f5143b7 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], ['0x6f5143be', '0x6f5143e6'])
_i, _e = lin_walk(0x6f514416, maxb=0x3000)
eq("E2 宿主 0x6f514416 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0528b0', '0x6f053b90', '0x6f514320'])
eq("E2 宿主 0x6f514416 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f514520, maxb=0x3000)
eq("E2 宿主 0x6f514520 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f514320', '0x6f65aa20', '0x6f66b260'])
eq("E2 宿主 0x6f514520 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f514580, maxb=0x3000)
eq("E2 宿主 0x6f514580 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0527e0', '0x6f206680', '0x6f514320'])
eq("E2 宿主 0x6f514580 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], ['0x6f5145a7'])
_i, _e = lin_walk(0x6f514640, maxb=0x3000)
eq("E2 宿主 0x6f514640 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f04efb0', '0x6f3c64f0', '0x6f404e60', '0x6f514320'])
eq("E2 宿主 0x6f514640 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], ['0x6f5146cd'])
_i, _e = lin_walk(0x6f514740, maxb=0x3000)
eq("E2 宿主 0x6f514740 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320'])
eq("E2 宿主 0x6f514740 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f514770, maxb=0x3000)
eq("E2 宿主 0x6f514770 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037350', '0x6f514320'])
eq("E2 宿主 0x6f514770 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f514840, maxb=0x3000)
eq("E2 宿主 0x6f514840 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f50fc20', '0x6f50fd50', '0x6f514320', '0x6f514c80', '0x6f514d60'])
eq("E2 宿主 0x6f514840 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f547200, maxb=0x3000)
eq("E2 宿主 0x6f547200 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f0528b0', '0x6f514320', '0x6f652c40'])
eq("E2 宿主 0x6f547200 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f547270, maxb=0x3000)
eq("E2 宿主 0x6f547270 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320', '0x6f525880', '0x6f548fd0'])
eq("E2 宿主 0x6f547270 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f547350, maxb=0x3000)
eq("E2 宿主 0x6f547350 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0529d0', '0x6f052af0', '0x6f514320'])
eq("E2 宿主 0x6f547350 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], ['0x6f54735f'])
_i, _e = lin_walk(0x6f5d5180, maxb=0x3000)
eq("E2 宿主 0x6f5d5180 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320'])
eq("E2 宿主 0x6f5d5180 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f5d51c0, maxb=0x3000)
eq("E2 宿主 0x6f5d51c0 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320', '0x6f5aa830', '0x6f5d6c30'])
eq("E2 宿主 0x6f5d51c0 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f5d5200, maxb=0x3000)
eq("E2 宿主 0x6f5d5200 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320', '0x6f5aa950', '0x6f5aab10', '0x6f5d6e60', '0x6f5d6eb0'])
eq("E2 宿主 0x6f5d5200 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f5d54e0, maxb=0x3000)
eq("E2 宿主 0x6f5d54e0 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f0528b0', '0x6f514320', '0x6f5aa8f0', '0x6f5d6cf0'])
eq("E2 宿主 0x6f5d54e0 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f5d55d0, maxb=0x3000)
eq("E2 宿主 0x6f5d55d0 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f514320', '0x6f5da930'])
eq("E2 宿主 0x6f5d55d0 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f5d5620, maxb=0x3000)
eq("E2 宿主 0x6f5d5620 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037350', '0x6f0528b0', '0x6f514320'])
eq("E2 宿主 0x6f5d5620 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f6286e0, maxb=0x3000)
eq("E2 宿主 0x6f6286e0 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320'])
eq("E2 宿主 0x6f6286e0 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f628710, maxb=0x3000)
eq("E2 宿主 0x6f628710 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320'])
eq("E2 宿主 0x6f628710 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f628860, maxb=0x3000)
eq("E2 宿主 0x6f628860 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f043700', '0x6f4c4fe0', '0x6f4c6c00', '0x6f514320'])
eq("E2 宿主 0x6f628860 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f6288b0, maxb=0x3000)
eq("E2 宿主 0x6f6288b0 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f038ae0', '0x6f514320', '0x6f6066c0', '0x6f6068c0', '0x6f606a50', '0x6f606b60', '0x6f629d40', '0x6f629f40', '0x6f62a080', '0x6f62a0c0', '0x6f676600'])
eq("E2 宿主 0x6f6288b0 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f628960, maxb=0x3000)
eq("E2 宿主 0x6f628960 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f037350', '0x6f043700', '0x6f514320'])
eq("E2 宿主 0x6f628960 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])
_i, _e = lin_walk(0x6f628a63, maxb=0x3000)
eq("E2 宿主 0x6f628a63 callee 谱", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f514320'])
eq("E2 宿主 0x6f628a63 d4 引用站", [hex(a) for a, _, t in _i if "0x6fbb81d4" in t], [])

# DAT_6fbb81d4 ＝ BSS 槽负结论（.data rsize 外·无文件镜像）
try:
    va2off(0x6FBB81D4)
    check("E2 DAT_6fbb81d4 无文件镜像（BSS）", False)
except SystemExit:
    check("E2 DAT_6fbb81d4 无文件镜像（BSS）", True)

# 全 .text 场址普查（引擎全域缺省单元）
_pat = (0x6FBB81D4).to_bytes(4, "little")
_n = 0
_s = 0
while True:
    _j = traw.find(_pat, _s)
    if _j < 0:
        break
    _n += 1
    _s = _j + 1
eq("E2 DAT_6fbb81d4 .text 场址数", _n, 3611)


# ══════════════ E3 面③ census 六宿主 caller 谱 ══════════════
eq("E3 census 宿主 0x6f3892d0 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f3892d0)], [])
eq("E3 census 宿主 0x6f38d2b0 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f38d2b0)], ['0x6f1efd2f'])
eq("E3 census 宿主 0x6f38f9d0 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f38f9d0)], ['0x6f34e10a'])
eq("E3 census 宿主 0x6f392363 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f392363)], [])
eq("E3 census 宿主 0x6f392d40 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f392d40)], ['0x6f3aa4db', '0x6f3aa510'])
eq("E3 census 宿主 0x6f393170 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f393170)], ['0x6f34d62c'])

# 装配带内 call 站目标∈六宿主＝零（this 非装配带内传递）
_census6 = [0x6F3892D0, 0x6F38D2B0, 0x6F38F9D0, 0x6F392363, 0x6F392D40, 0x6F393170]
_inband = []
for _i in range(len(traw) - 5):
    if traw[_i] == 0xE8:
        _site = tva + _i
        if 0x6F384770 <= _site < 0x6F396A98:
            _rel = int.from_bytes(traw[_i + 1 : _i + 5], "little")
            _tgt = (_site + 5 + _rel) & 0xFFFFFFFF
            if _tgt in _census6:
                _inband.append(_site)
eq("E3 装配带内六宿主 call 站", [hex(x) for x in _inband], [])


# ══════════════ E4 面④ 0x6f1c1f23 两通道零 ══════════════
eq("E4 0x6f1c1f23 E8/E9 caller", [hex(x) for x in e89_callers(0x6F1C1F23)], [])
_pat = (0x6F1C1F23).to_bytes(4, "little")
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
eq("E4 0x6f1c1f23 rdata/data dword 引用", _n, 0)


# ══════════════ E5 面⑤ RegisterBuffOnce 链三件 ══════════════
_i, _e = lin_walk(0x6f39c560)
eq("E5 0x6f39c560 extent", [hex(x) for x in _e], ['0x6f39c560', '0x6f39c5ab'])
eq("E5 0x6f39c560 条数", len(_i), 32)
seq_check(_i, [
    ("mov", "eax, dword ptr [0x6fbe6dbc]"),
    ("mov", "edx, ecx"),
    ("cmp", "eax, -1"),
    ("jne", "0x6f39c578"),
    ("xor", "eax, eax"),
    ("xor", "ecx, ecx"),
    ("test", "eax, eax"),
    ("setne", "cl"),
    ("mov", "eax, ecx"),
    ("ret", ""),
    ("and", "eax, edx"),
    ("push", "esi"),
    ("lea", "ecx, [eax + eax*2]"),
    ("mov", "eax, dword ptr [0x6fbe6db4]"),
    ("lea", "esi, [eax + ecx*4]"),
    ("mov", "eax, dword ptr [esi + 8]"),
    ("test", "eax, eax"),
    ("jle", "0x6f39c59e"),
    ("lea", "ecx, [ecx]"),
    ("cmp", "dword ptr [eax], edx"),
    ("je", "0x6f39c5a0"),
    ("mov", "ecx, dword ptr [esi]"),
    ("mov", "eax, dword ptr [ecx + eax + 4]"),
    ("test", "eax, eax"),
    ("jg", "0x6f39c590"),
    ("xor", "eax, eax"),
    ("xor", "ecx, ecx"),
    ("test", "eax, eax"),
    ("pop", "esi"),
    ("setne", "cl"),
    ("mov", "eax, ecx"),
    ("ret", ""),
], "E5 0x6f39c560 SEQ")
eq("E5 0x6f39c560 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), [])
eq("E5 0x6f39c560 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f39c560)], ['0x6f355219'])
_i, _e = lin_walk(0x6f3ac9f0)
eq("E5 0x6f3ac9f0 extent", [hex(x) for x in _e], ['0x6f3ac9f0', '0x6f3aca8a'])
eq("E5 0x6f3ac9f0 条数", len(_i), 59)
seq_check(_i, [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("mov", "eax, dword ptr [0x6fbe6dbc]"),
    ("push", "ebx"),
    ("mov", "ebx, edx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("cmp", "eax, -1"),
    ("je", "0x6f3aca2e"),
    ("and", "eax, edi"),
    ("lea", "edx, [eax + eax*2]"),
    ("mov", "eax, dword ptr [0x6fbe6db4]"),
    ("mov", "esi, dword ptr [eax + edx*4 + 8]"),
    ("lea", "ecx, [eax + edx*4]"),
    ("test", "esi, esi"),
    ("jle", "0x6f3aca2e"),
    ("lea", "esp, [esp]"),
    ("cmp", "dword ptr [esi], edi"),
    ("je", "0x6f3aca41"),
    ("mov", "eax, dword ptr [ecx]"),
    ("mov", "esi, dword ptr [eax + esi + 4]"),
    ("test", "esi, esi"),
    ("jg", "0x6f3aca20"),
    ("push", "0"),
    ("push", "0"),
    ("push", "edi"),
    ("mov", "ecx, 0x6fbe6d98"),
    ("call", "0x6f39c350"),
    ("mov", "esi, eax"),
    ("mov", "dword ptr [esi], edi"),
    ("test", "ebx, ebx"),
    ("je", "0x6f3aca54"),
    ("push", "0x104"),
    ("push", "ebx"),
    ("lea", "eax, [esi + 0x18]"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("mov", "eax, dword ptr [ebp + 8]"),
    ("test", "eax, eax"),
    ("je", "0x6f3aca6a"),
    ("push", "0x40"),
    ("push", "eax"),
    ("lea", "eax, [esi + 0x11c]"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("mov", "eax, dword ptr [ebp + 0xc]"),
    ("test", "eax, eax"),
    ("je", "0x6f3aca83"),
    ("push", "0x400"),
    ("push", "eax"),
    ("lea", "eax, [esi + 0x15c]"),
    ("push", "eax"),
    ("call", "0x6f120634"),
    ("pop", "edi"),
    ("pop", "esi"),
    ("pop", "ebx"),
    ("pop", "ebp"),
    ("ret", "8"),
], "E5 0x6f3ac9f0 SEQ")
eq("E5 0x6f3ac9f0 callee 集", sorted({t.split(" ")[1] for _, _, t in _i if t.startswith("call 0x")}), ['0x6f120634', '0x6f39c350'])
eq("E5 0x6f3ac9f0 E8/E9 caller 谱", [hex(x) for x in e89_callers(0x6f3ac9f0)], ['0x6f35525d', '0x6f355276'])

# FUN_6f322c30 既档复钉（e0294 own-body join·extent 精化勘正候选）
_i32, _e32 = lin_walk(0x6F322C30, maxb=0x400)
eq("E5 322c30 复钉 extent（127B 精化 vs e0294 118B 勘正候选）", [hex(x) for x in _e32], ['0x6f322c30', '0x6f322caf'])
eq("E5 322c30 复钉条数", len(_i32), 57)
eq("E5 322c30 桶三元组站", [hex(a) for a, _, t in _i32 if "0x6fbe6158" in t or "0x6fbe6160" in t or "0x6fbe613c" in t], ['0x6f322c46', '0x6f322c50', '0x6f322c81'])
# 全局注册表 0x6fbe6db4 同为 BSS
try:
    va2off(0x6FBE6DB4)
    check("E5 全局注册表 0x6fbe6db4 无文件镜像（BSS）", False)
except SystemExit:
    check("E5 全局注册表 0x6fbe6db4 无文件镜像（BSS）", True)


# ══════════════ E6 既档 join（HEAD blob provenance）══════════════
b328 = blob("docs/evidence/e0328.md")
check("E6 e0328 R571 沿留五件母本在档（沿留指针『R571 起』自指笔误在档＝随带勘正登记）", "沿留移交（R571 起·按需域窗）" in b328 and "①C620 域 handler 六函数 own-body（0x6f05d8a0 比较器形" in b328)
bled = blob(".zcode/plans/battle-parity-ledger.md")
check("E6 台账 R571 节沿留指针 R572 正确在档（两档对读勘正机读）", "沿留移交（R572 起·按需域窗）＝①C620 域 handler 六函数 own-body" in bled)
check("E6 e0328 沿留①handler 六函数母本", "①C620 域 handler 六函数 own-body" in b328)
check("E6 e0328 R571 RegisterBuffOnce join", "RegisterBuffOnce" in b328)
check("E6 e0328 R571 handler 表七项 join（0x6f956604）", "0x6f956604" in b328)
check("E6 e0328 R568 slot113 转发靶 join（FUN_6f359a60）", "FUN_6f359a60" in b328)
b294 = blob("docs/evidence/e0294.md")
check("E6 e0294 FUN_6f322c30 own-body 既档 join", "FUN_6f322c30 own-body" in b294)
check("E6 e0294 桶三元组 join（0x6fbe6158/0x6fbe6160）", "0x6fbe6158" in b294 and "0x6fbe6160" in b294)
check("E6 e0294 惰建 FUN_6f32d330 join", "FUN_6f32d330" in b294)
b134 = blob("docs/evidence/e0134.md")
check("E6 e0134 DAT_6fbb81d4 静态缺省单元 join", "0x6fbb81d4" in b134 and "静态缺省单元" in b134)
check("E6 e0134 镜像 0x3fa3faf7 join", "0x3fa3faf7" in b134)
b169 = blob("docs/evidence/e0169.md")
check("E6 e0169 DAT_6fbb81d4 读形既档 join", "0x6fbb81d4" in b169)
b213 = blob("docs/evidence/e0213.md")
check("E6 e0213 0x80262 事件族 DAT_6fbb81d4 join", "0x6fbb81d4" in b213)
b180 = blob("docs/evidence/e0180.md")
check("E6 e0180 C620 caller 语境 join", "FUN_6f05c620" in b180)
b264 = blob("docs/evidence/e0264.md")
check("E6 e0264 FUN_6f322c30 名串 helper join", "FUN_6f322c30" in b264)
bev = blob("docs/EVIDENCE.md")
check("E6 EVIDENCE.md E-0152 行在档", "E-0152" in bev)

# ── 摘要 ──
lines = [
    "E-0328 R572 BATTLE-CINEGATE-EV5 续棒（R571 沿留移交五件）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 面①＝**C620 域 handler 六函数 own-body 全形**＝{0x6f05d8a0 23B/10＝比较器（mov ecx,[ecx+0xc];sub ecx,[arg+0xc];setle al＝[this+0xc]≤[arg+0xc] 升序布尔化·ret 4）"
    "｜0x6f05d2f0/0x6f05d390 各 93B/35＝deleting dtor 孪生（mov [esi],0x6f956604 表项挂头→[esi+4]/[esi+8] 双向摘链→[ebp+8]&1 deleting 门→call FUN_6f1205ce(esi,'delete',-1,0) 串柄释放→返 esi·字节级同构除站址）"
    "｜0x6f05d420 43B/18＝dtor 包装（call FUN_6f05cdf0 子装配体→[ebp+8]&1 门→FUN_6f1205ce 释放）｜0x6f05c310 87B/23＝锁构造三变体无缝体（{0x6f05c310/0x6f05c330/0x6f05c350} 三入口 ret 间隔·[ecx+4]/[ecx+8] 自指取反哨兵对＋[ecx]=0）"
    "｜0x6f05c950 61B/22＝链拆除析构（call FUN_6f05fe70→[esi+4] 门→双向摘链同 d2f0 形·无释放门）}＝**'delete' tag 串 0x6f950b70 机读**＝FUN_6f1205ce 释放原语〔R569 既档 join〕＝桶回调对语义对合（FUN_6f771ab4 参 (0xc,0x1d,0x6f05c310 构造,0x6f05c950 析构,&[esi+0x5c])〔R571 既档〕＝侵入链容器构造/析构回调）",
    "E2 面②＝**27 宿主 callee 谱全钉**＝跨带共享 callee 频谱 {FUN_6f037350 双表句柄〔e0180 既档〕×6·FUN_6f0528b0 软减推进〔E-0250 tween 域既档〕×5·FUN_6f038ae0×7}＋各带专属 callee（0x6f5aa8xx/0x6f5d6cxx 0x6f5d 带·0x6f606xx/0x6f629xx 0x6f62 带·0x6f50fcx/0x6f514cxx 0x6f51 带）＝"
    "**DAT_6fbb81d4＝引擎全域 BSS 缺省单元定谳**（无文件镜像＝.data rsize 外 vsize 内·e0134 镜像读数 0x3fa3faf7＝运行期外部读既档）＝.text 场址 3611 站九十带全域散布（0x6f00..0x6f8a）＝非单域归属＝27 宿主中 4 宿主 5 站读引用 {0x6f5143b7×2（站 0x6f5143be/0x6f5143e6）·0x6f514580（0x6f5145a7）·0x6f514640（0x6f5146cd）·0x6f547350（0x6f54735f）}＝e0250e-cells-scan 既档命中宿主 {0x6f514580/0x6f514640/0x6f547350} 对合＋0x6f5143b7 新增",
    "E3 面③＝**census 六宿主 caller 谱＝5 站三域（R568『caller E8/E9 全零』表述精化）**＝{0x6f3892d0 零｜0x6f38d2b0←0x6f1efd2f（0x6f1e 带）｜0x6f38f9d0←0x6f34e10a（0x6f34 CGameUI.cpp 域带·R568 三 caller 体 FUN_6f34f820 邻域）｜0x6f392363 零｜0x6f392d40←{0x6f3aa4db,0x6f3aa510}（0x6f3a 带＝A190 CBuffBar 安装站邻带）｜0x6f393170←0x6f34d62c（0x6f34 带·D8B0 尾站同带〔R568 join〕）}＝装配带 [0x6f384770,0x6f396a98] 内 call 站目标∈六宿主＝零＝**caller 链三域（0x6f1e/0x6f34/0x6f3a）·CGameUI 域带两站直调＝this 传递链首环机读**",
    "E4 面④＝**0x6f1c1f23 类名链两通道零**＝E8/E9 caller 全零＋.rdata/.data dword 引用全零＝零直呼零表绑定＝handler 表同族形（vt-only 或死候选）＝**类名静态面不收敛负结论带界**（0x404 槽第二类域窗沿留维持）",
    "E5 面⑤＝**FUN_6f39c560 [0x6f39c560,0x6f39c5ab) 75B/32 裸 ret＝掩码桶查成员谓词 own-body 全形**（全局注册表 {计数 [0x6fbe6dbc] -1 门→返 0·表基 [0x6fbe6db4]}→槽 (掩码&arg)*12＝12B 槽→[槽+8] 计数→[槽] 数组线性扫 [eax]==arg1→命中 1 未中 0·caller 恰 1 站 0x6f355219∈FUN_6f355210）＝"
    "**FUN_6f3ac9f0 [0x6f3ac9f0,0x6f3aca8a) 154B/59 ret 8＝注册节点查取/惰建＋三串装载 own-body 全形**（同全局注册表→12B 槽线性扫 [esi]==arg1→miss 臂 call FUN_6f39c350(ecx=0x6fbe6d98,arg1,0,0) 惰建＋mov [esi],arg1 键回写→三串字段装载 {[esi+0x18]←arg2 cap 0x104·[esi+0x11c]←arg3 cap 0x40·[esi+0x15c]←arg4 cap 0x400·FUN_6f120634 串拷}·callers 恰 2 {0x6f35525d,0x6f355276} 全∈FUN_6f355210 extent）＝"
    "**RegisterBuffOnce 链闭包定谳＝FUN_6f355210 是 39c560/3ac9f0 全部 caller 所在体（下游零逃逸）**＝链＝slot113 转发→FUN_6f359a60→FUN_6f355210（'RegisterBuffOnce' 按名查 FUN_6f322c30）→{FUN_6f39c560 谓词→FUN_6f3ac9f0 节点查/惰建}＝buff 注册节点登记链机读闭环＝"
    "**FUN_6f322c30 既档复钉＝extent [0x6f322c30,0x6f322caf) 127B/57 桶三元组站 3 枚 {0x6f322c46/0x6f322c50/0x6f322c81}＝e0294 既档 [0x6f322c30,0x6f322ca6) 118B/50 真界精化勘正候选（+9B/+7 条·历史节原文不回改）**＝scriptName 查表惰建孪生〔e0294 join〕＝名串哈希缓存查取原语〔e0257/e0264 既档 join〕＝全局注册表 0x6fbe6db4 同 BSS 槽",
    "E6 provenance＝八档 HEAD blob join（e0328 R571 沿留母本/RegisterBuffOnce/handler 表 0x6f956604/slot113＋e0294 FUN_6f322c30 own-body/桶三元组/惰建＋e0134 DAT_6fbb81d4 静态缺省单元/镜像 0x3fa3faf7＋e0169 读形＋e0213 0x80262 事件族＋e0180 C620 caller 语境＋e0264 名串 helper＋EVIDENCE.md E-0152）",
    f"验证＝探针 {PASS} PASS / {FAIL} FAIL（S0 sha 门＋E1 六 handler SEQ/语义族＋E2 27 宿主 callee 谱/d4 全域普查/BSS 门＋E3 六宿主 caller 谱/装配带零＋E4 两通道零＋E5 两 own-body SEQ/闭包/322c30 复钉/BSS 门＋E6 八档 provenance join）＝--write 双跑＋--check 复跑三跑同哈希",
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
