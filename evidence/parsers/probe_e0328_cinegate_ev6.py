# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev6.py -- E-0328 R477 取证窗（DOTA-CINEGATE-EV6）：
R476 沿留①FUN_6f186590 own-body 逐句（652B/226 条·分层 alpha 状态机处理体）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev6.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev6.txt"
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


# ── S0 ──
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

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


def disasm_func(va, maxb=1024):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def extent_of(va, maxb=1024):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def stations(ins):
    return {a: t for a, sz, t in ins}


# ── E1 extent/入口/零支 ──
ins, (lo, hi) = extent_of(0x6F186590)
eq("E1 extent", (lo, hi), (0x6F186590, 0x6F18681C))
eq("E1 insns", len(ins), 226)
eq("E1 size", hi - lo, 652)
eq("E1 tail", ins[-1][2], "ret 8")
st = stations(ins)
eq("E1 head", st[0x6F186590], "push ebp")
eq("E1 [ebx+0x30] 门", st[0x6F18659D], "mov esi, dword ptr [ebx + 0x30]")
eq("E1 零支 fldz", st[0x6F1865A4], "fldz ")
eq("E1 零支 ret 8", st[0x6F1865AB], "ret 8")
eq("E1 flags 清高位", st[0x6F1865AE], "and dword ptr [ebp + 0xc], 0xffffff")
# 层表 stride 7（lea ecx,[eax*8]; sub ecx,eax＝×7）双支。
eq("E1 stride×7 ①", st[0x6F1865C7], "lea ecx, [eax*8]")
eq("E1 stride sub ①", st[0x6F1865CE], "sub ecx, eax")
eq("E1 stride×7 ②", st[0x6F1865DF], "lea ecx, [eax*8]")
eq("E1 层表基 0x40", st[0x6F1865D0], "mov eax, dword ptr [ebx + 0x40]")
eq("E1 可见性反转", st[0x6F1865EF], "not eax")
eq("E1 反转位写", st[0x6F1865F4], "mov dword ptr [ebp - 0x10], eax")
eq("E1 0x1000000 位支", st[0x6F18661D], "and eax, 0x1000000")

# ── E2 计数体/传参体两 callee＋五参栈 ──
eq("E2 call 6f1837e0", st[0x6F186628], "call 0x6f1837e0")
eq("E2 flags 0xfc0", st[0x6F186637], "and ecx, 0xfc0")
eq("E2 flags 4", st[0x6F18663D], "and eax, 4")
eq("E2 传参体 6f182ce0", st[0x6F18665B], "call 0x6f182ce0")
eq("E2 五参栈 esi", st[0x6F186648], "push esi")
eq("E2 [edx+4]=[ecx]", st[0x6F186652], "mov dword ptr [edx + 4], ecx")
eq("E2 ecx+0x18", st[0x6F186658], "add ecx, 0x18")

# ── E3 层回退环（dec/div 形两处＋第三处 inc 形）──
eq("E3 dec ①", st[0x6F186669], "dec byte ptr [ebx + 0x34]")
eq("E3 div ①", st[0x6F186680], "div dword ptr [ebx + 0x3c]")
eq("E3 div ②", st[0x6F1866AA], "div dword ptr [ebx + 0x3c]")
eq("E3 inc ③", st[0x6F18673C], "inc eax")
eq("E3 test al,3", st[0x6F186689], "test al, 3")
eq("E3 ret 8 中出口", st[0x6F1866BE], "ret 8")

# ── E4 面板域支（0x30/0x8/0x1000 三门）──
eq("E4 test dl,0x30", st[0x6F1866C4], "test dl, 0x30")
eq("E4 call 6f1a2300", st[0x6F1866D1], "call 0x6f1a2300")
eq("E4 test dl,8", st[0x6F1866D9], "test dl, 8")
eq("E4 容量扩张臂", st[0x6F1866ED], "call 0x6f183f40")
eq("E4 f32 载入", st[0x6F186713], "movss xmm0, dword ptr [eax + ecx*4 + 0x14]")
eq("E4 f32 写回 arg", st[0x6F186719], "movss dword ptr [ebp + 8], xmm0")
eq("E4 test 0x1000", st[0x6F18677F], "test edx, 0x1000")
eq("E4 call 6f1816a0", st[0x6F1867B3], "call 0x6f1816a0")
eq("E4 call 6f184260", st[0x6F18676E], "call 0x6f184260")

# ── E5 尾段 vt 两虚调＋0x2c word 清＋返回 ──
eq("E5 0x2c=0xfffe", st[0x6F18674A], "mov word ptr [ebx + 0x2c], ax")
eq("E5 vt+0x20 push-1", st[0x6F186752], "call dword ptr [eax + 0x20]")
eq("E5 vt+0x40", st[0x6F1867FD], "call dword ptr [eax + 0x40]")
eq("E5 尾 fld", st[0x6F186810], "fld dword ptr [ebp + 8]")
eq("E5 尾 ret 8", st[0x6F186819], "ret 8")

# ── E6 既档 join（e0124 调用形 (2,0x200)/(0,0)——HEAD blob）──
import subprocess as _sp

p = _sp.run(["git", "show", "HEAD:docs/evidence/e0124.md"], capture_output=True)
eq("E6 e0124 blob readable", p.returncode, 0)
blob = p.stdout.decode("utf-8", errors="replace")
check("E6 e0124 调用形在档", "FUN_6f186590(2,0x200)/(0,0)" in blob)
check("E6 e0124 6f184f00 转发在档", "FUN_6f184f00" in blob)

# ── 摘要 ──
lines = [
    "E-0328 R477 DOTA-CINEGATE-EV6（R476 沿留①闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f186590 [0x6f186590,0x6f18681c) 652B/226 条 ret 8＝分层 alpha/透明度状态机处理体（[ebx+0x30] 对象门零→fldz/[ebp+0xc]&0xffffff/层表 stride 7×[+0x40]/可见性反转 not+and 1/0x1000000 位支）",
    "E2 callee 五钉＝6f1837e0（计数体）/6f182ce0（五参传参体·[edx]/[edx+4] 两槽写）/6f1a2300（0x10 位面板域）/6f183f40（容量扩张臂）/6f1816a0＋6f184260（0x1000 位支对）",
    "E3 层回退环三处（dec [ebx+0x34]＋div [ebx+0x3c]×2＋inc 形）＋test al,3 中出口 ret 8",
    "E4 尾段 vt 两虚调（[eax+0x20] push-1／[eax+0x40]）＋[ebx+0x2c]=0xfffe word 清＋f32 表载 [eax+ecx*4+0x14]→写回 [ebp+8]→fld 返回",
    f"PASS {PASS} FAIL {FAIL}",
]
summary = "\n".join(lines) + "\n"

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
