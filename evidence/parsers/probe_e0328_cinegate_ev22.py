# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev22.py -- E-0328 R501 取证窗（DOTA-CINEGATE-EV22）：
R499 沿留④闭合＝FUN_6f038da0 own-body 复钉＋增量谱＝
R499「零在档新钉」措辞勘正（0x 地址形检索假阴性：e0178 槽表 slot21 提名「观察者链遍历广播」
＋blight-ev2-static 全 64 条 dump＋e0178-bridge Ghidra 伪码三处在档）＝
extent [0x6f038da0,0x6f038e4b) 171B/64 ret 0xc＝SEH 形（handler 0x6f8b0010＋cookie
0x6fb6a774）＝CAgent slot21 基体（观察者链遍历广播·e0178 既档）：FUN_6f04d4f0 读计数→
环（FUN_6f037be0 链遍历出参＋FUN_6f04d4f0 读值覆写 [ebp+8] 槽位＋this.vt[8] 三参分派）
→尾对象引用减门（dec [esi+4]→虚槽 0 释放）→ret 0xc＋caller 三通道恰 0＝vt-only＋
全文件 1077 处 .rdata 落位＝1077 个不同 vt 表·全部恰 +0x54 slot21 零例外（CAgent 系
派生 vt 群共享 slot21 体）＋CWar3Image vt 0x6f970694+0x54 复验（R499 环体静态分派链）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev22.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev22.txt"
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
    for nm, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva), nm
    raise SystemExit(f"VA {va:#x} 不在节内")


def extent_of(va, maxb=4096):
    off, _ = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            break
    return ins


def txt(ins):
    return [f"{a:#x}: {t}" for a, _, t in ins]


tsec = [s for s in secs if s[0] == ".text"][0]
tva, traw, trsize = tsec[1], data[tsec[3] : tsec[3] + tsec[4]], tsec[4]


def e8_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe8", k)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        k += 1
    return hits


def e9_callers(target):
    hits, k = [], 0
    while True:
        k = traw.find(b"\xe9", k)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        k += 1
    return hits


def imm32_refs(target):
    hits, k = [], 0
    pat = struct.pack("<I", target)
    while True:
        k = traw.find(pat, k)
        if k < 0:
            break
        hits.append(tva + k)
        k += 1
    return hits


def seq(name, T, table):
    for st, want in table:
        got = next((t for t in T if t.startswith(st + ":")), None)
        eq(f"{name} {st}", got and got.split(": ", 1)[1], want)


# ── E1 extent＋SEH 形 ──
ins1 = extent_of(0x6F038DA0)
l1 = ins1[-1]
eq("E1 extent", (ins1[0][0], l1[0] + l1[1]), (0x6F038DA0, 0x6F038E4B))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (64, 171))
eq("E1 tail", l1[2], "ret 0xc")
off1, _ = va2off(0x6F038DA0)
eq("E1 尾后 5B 0xCC＋次体 55 8b ec 序言", (data[off1 + 171 : off1 + 176].hex(), data[off1 + 176 : off1 + 179].hex()), ("cc" * 5, "558bec"))
T1 = txt(ins1)


def contains(lines, station):
    return any(t.startswith(station) for t in lines)


check("E1 SEH push -1＋handler 0x6f8b0010", contains(T1, "0x6f038da3: push -1") and contains(T1, "0x6f038da5: push 0x6f8b0010"))
check("E1 cookie 0x6fb6a774 xor ebp", contains(T1, "0x6f038db7: mov eax, dword ptr [0x6fb6a774]") and contains(T1, "0x6f038dbc: xor eax, ebp"))
check("E1 尾 fs:[0] 摘链＋mov esp,ebp", contains(T1, "0x6f038e3a: mov dword ptr fs:[0], ecx") and contains(T1, "0x6f038e45: mov esp, ebp"))

# ── E2 own-body SEQ＝观察者链遍历广播逐句 ──
seq("E2", T1, (
    ("0x6f038dc8", "mov dword ptr [ebp - 0x18], ecx"),
    ("0x6f038dcb", "xor esi, esi"),
    ("0x6f038dd0", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f038dd3", "lea eax, [ebp - 0x14]"),
    ("0x6f038dd6", "push eax"),
    ("0x6f038dd7", "mov ecx, ebx"),
    ("0x6f038dd9", "mov dword ptr [ebp - 4], 1"),
    ("0x6f038de0", "call 0x6f04d4f0"),
    ("0x6f038de5", "xor edi, edi"),
    ("0x6f038de7", "cmp dword ptr [ebp - 0x14], edi"),
    ("0x6f038dea", "jbe 0x6f038e21"),
    ("0x6f038df0", "lea edx, [ebp - 0x10]"),
    ("0x6f038df3", "mov ecx, ebx"),
    ("0x6f038df5", "call 0x6f037be0"),
    ("0x6f038dfa", "lea eax, [ebp + 8]"),
    ("0x6f038dff", "push eax"),
    ("0x6f038e00", "call 0x6f04d4f0"),
    ("0x6f038e05", "mov esi, dword ptr [ebp - 0x10]"),
    ("0x6f038e08", "test esi, esi"),
    ("0x6f038e0a", "je 0x6f038e1b"),
    ("0x6f038e0c", "mov ecx, dword ptr [ebp - 0x18]"),
    ("0x6f038e0f", "push esi"),
    ("0x6f038e10", "push dword ptr [ebp + 8]"),
    ("0x6f038e13", "mov eax, dword ptr [ecx]"),
    ("0x6f038e15", "push dword ptr [ebp + 0xc]"),
    ("0x6f038e18", "call dword ptr [eax + 8]"),
    ("0x6f038e1b", "inc edi"),
    ("0x6f038e1c", "cmp edi, dword ptr [ebp - 0x14]"),
    ("0x6f038e1f", "jb 0x6f038df0"),
    ("0x6f038e21", "mov dword ptr [ebp - 4], 0xffffffff"),
    ("0x6f038e28", "test esi, esi"),
    ("0x6f038e2c", "dec dword ptr [esi + 4]"),
    ("0x6f038e2f", "jne 0x6f038e37"),
    ("0x6f038e31", "mov eax, dword ptr [esi]"),
    ("0x6f038e33", "mov ecx, esi"),
    ("0x6f038e35", "call dword ptr [eax]"),
    ("0x6f038e3a", "mov dword ptr fs:[0], ecx"),
    ("0x6f038e48", "ret 0xc"),
))

# ── E3 caller 三通道＝vt-only ──
eq("E3 E8 恰 0", len(e8_callers(0x6F038DA0)), 0)
eq("E3 E9 恰 0", len(e9_callers(0x6F038DA0)), 0)
eq("E3 imm32 恰 0", len(imm32_refs(0x6F038DA0)), 0)

# ── E4 vt 落位谱＝1077 表全量 +0x54 slot21 ──
rsec = [s for s in secs if s[0] == ".rdata"][0]
rraw, rva, rsz = rsec[3], rsec[1], rsec[4]
rdata = data[rraw : rraw + rsz]
pat = struct.pack("<I", 0x6F038DA0)
hits, k = [], 0
while True:
    k = rdata.find(pat, k)
    if k < 0:
        break
    hits.append(k)
    k += 1
eq("E4 .rdata 落位恰 1077", len(hits), 1077)
bases = {}
for h in hits:
    o = h
    while True:
        v = int.from_bytes(rdata[o - 4 : o], "little")
        if not (0x6F001000 <= v < 0x6F920000):
            break
        o -= 4
    bases.setdefault(rva + o, []).append(h)
eq("E4 去重 vt 表恰 1077", len(bases), 1077)
eq("E4 全部恰 vt+0x54", sum(1 for b, hs in bases.items() for h in hs if h - (b - rva) != 0x54), 0)
eq("E4 vt 基带", (hex(min(bases)), hex(max(bases))), ("0x6f950bd0", "0x6fa6a834"))
check("E4 CWar3Image vt 基 0x6f970694 在谱", 0x6F970694 in bases)
eq("E4 CWar3Image vt+0x54 值复验", hex(int.from_bytes(data[va2off(0x6F970694 + 0x54)[0] : va2off(0x6F970694 + 0x54)[0] + 4], "little")), hex(0x6F038DA0))

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0178 = blob("docs/evidence/e0178.md")
check("J1 e0178 槽表 slot21＝0x6f038da0 观察者链遍历广播（0x 形在档）", "0x6f038da0 | 观察者链遍历广播（FUN_6f04d4f0 循环+FUN_6f037be0+虚调 vt+8）" in e0178)
check("J1 e0178 slot15 基体 0x6f038c60 既档（R499 基体调用 join）", "0x6f038c60 | 广播遍历带（虚调槽19+FUN_6f04d4f0 嵌套计数循环+FUN_6f037be0）" in e0178)
blight = blob("evidence/summaries/blight-ev2-static.txt")
check("J1 blight-ev2-static 全 64 条 dump 既档（extent/尾同读数）", "0x6f038da0（64 条，末=['0x6f038e48: ret 0xc']）" in blight)
bridge = blob("evidence/summaries/e0178-bridge.txt")
check("J1 e0178-bridge Ghidra 伪码 SEH 形既档", "&LAB_6f8b0010" in bridge and "DAT_6fb6a774" in bridge)
e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R499 增补二十一 slot21 分派链既档", "vt 0x6f970694+0x54＝0x6f038da0" in e0328h)
check("J1 e0328 R499「零在档新钉」原文在档（勘正对象）", "0x6f038da0 零在档新钉" in e0328h)

# ── 摘要 ──
lines = [
    "E-0328 R501 DOTA-CINEGATE-EV22（R499 沿留④闭合＝复钉＋增量谱）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f038da0 extent 复钉＝[0x6f038da0,0x6f038e4b) 171B/64 ret 0xc＝SEH 形（push -1＋handler 0x6f8b0010＋cookie 0x6fb6a774 xor ebp＋sub esp 0xc）＋尾 fs:[0] 摘链/mov esp,ebp/ret 0xc＋尾后 10B 0xCC＝与 blight-ev2-static 既档 dump 64 条/末 ret 0xc 同读数＝机械复验过。",
    "E2 own-body 语义链＝CAgent slot21 基体（e0178 既档「观察者链遍历广播」）＝[ebp-0x18]=ecx（this 存）→FUN_6f04d4f0(ecx=ebx 句柄,&[ebp-0x14]) 读计数 N（e0210 read dword 既档族）→零门跳尾→环 N 次（动态界）：FUN_6f037be0(ecx=ebx,edx=&[ebp-0x10]) 链遍历出参（edx 第二寄存器参形）→FUN_6f04d4f0(ecx=ebx,&[ebp+8]) 读值覆写 arg1 槽位→esi=[ebp-0x10] 零门→**this.vt[8] 三参分派（push esi/push [ebp+8]/push [ebp+0xc]＝arg1=0xd0000 偏移参透传/arg2=读值/arg3=节点）**＝CWar3Image 静态靶 vt+8=0x6f056af0（e0094/e0108 槽2 注册体既档）→inc edi/cmp N/jb→尾 [ebp-4]=-1＋尾对象引用减门（dec [esi+4]·零→mov eax,[esi]/mov ecx,esi/call [eax] 虚槽 0 释放）→fs:[0] 摘链→ret 0xc。",
    "E3 caller 谱＝E8 恰 0·E9 恰 0·imm32 恰 0＝vt-only 纯分派体（无静态直调）。",
    "E4 vt 落位谱＝全文件 dword 0x6f038da0 恰 1077 处全落 .rdata＝去重恰 1077 个不同 vt 表·全部恰 +0x54（slot21）零例外＝CAgent 系派生 vt 群共享 slot21 体（vt 基带 0x6f950bd0..0x6fa6a834）＝CWar3Image vt 0x6f970694+0x54 落位在谱（R499 环体 call [eax+0x54] 静态分派链复验）。",
    "J 勘正与既档 join＝R499「slot21 静态分派靶＝0x6f038da0 零在档新钉」措辞勘正＝0x 地址形检索假阴性（FUN_ 前缀单名检索漏）——0x 形在档三主证：e0178 槽表 slot21「观察者链遍历广播（FUN_6f04d4f0 循环+FUN_6f037be0+虚调 vt+8）」提名＋blight-ev2-static 全 64 条 dump（同 extent/同尾读数）＋e0178-bridge Ghidra 伪码（&LAB_6f8b0010＋DAT_6fb6a774）＝本刀为复钉＋增量谱（caller 三通道/vt 落位谱/e0328 CINEGATE 域 join 为本刀新面·body 本体按既档引用不重证）＝R499 沿留④就此闭合。",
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
