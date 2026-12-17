# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev15.py -- E-0328 R489 取证窗（DOTA-CINEGATE-EV15）：
R488 沿留②FUN_6f1856f0 own-body 逐句（B 实例宿主·285B/83 ret 8·SEH 形＝flags 三路门
采集/极值扫描/选序宿主＋尾栈副本清理）＋③FUN_6f1a21f0 新宿主 own-body 逐句（265B/97 ret 8
＝极值 weight 阈值候选压实剔除体·swap-with-last·第三容器族配对 FUN_6f029dd0↔FUN_6f02a6e0 新钉）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev15.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev15.txt"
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


def extent_of(va, maxb=2048):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def txt(ins):
    return [f"{a:#x}: {t}" for a, _, t in ins]


def contains(lines, station):
    return any(t.startswith(station) for t in lines)


tva = traw = trsize = None
for nm, sva, vsize, raw, rsize in secs:
    if nm == ".text":
        tva, traw, trsize = sva, data[raw : raw + rsize], rsize
        break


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


def seq(name, T, table):
    for st, want in table:
        got = next((t for t in T if t.startswith(st + ":")), None)
        eq(f"{name} {st}", got and got.split(": ", 1)[1], want)


# ── E1 FUN_6f1856f0 own-body 逐句（R488 沿留②闭合）──
ins1 = extent_of(0x6F1856F0)
last1 = ins1[-1]
eq("E1 FUN_6f1856f0 extent（R487 复验）", (ins1[0][0], last1[0] + last1[1]), (0x6F1856F0, 0x6F18580D))
eq("E1 insns/size", (len(ins1), last1[0] + last1[1] - ins1[0][0]), (83, 285))
eq("E1 tail", last1[2], "ret 8")
T1 = txt(ins1)
seq("E1", T1, (
    # SEH 装设＋cookie 守卫（R487「push -1 SEH 形」复验）
    ("0x6f1856f3", "push -1"),
    ("0x6f1856f5", "push 0x6f8bb86b"),
    ("0x6f1856fa", "mov eax, dword ptr fs:[0]"),
    ("0x6f185701", "sub esp, 0x110"),
    ("0x6f185707", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f18570e", "mov dword ptr [ebp - 0x10], eax"),
    # [esi+0x30] 容器柄门（零→返 NULL）
    ("0x6f18571d", "mov esi, ecx"),
    ("0x6f18571f", "mov ecx, dword ptr [esi + 0x30]"),
    ("0x6f185722", "test ecx, ecx"),
    ("0x6f185726", "xor eax, eax"),
    # 栈记录块三清（{count=[-0x11c],usage=[-0x118],array=[-0x114]}）
    ("0x6f18572d", "mov dword ptr [ebp - 0x11c], 0"),
    ("0x6f185737", "mov dword ptr [ebp - 0x118], 0"),
    ("0x6f185741", "mov dword ptr [ebp - 0x114], 0"),
    # flags 栈参＋记录块址
    ("0x6f18574b", "mov ebx, dword ptr [ebp + 0xc]"),
    ("0x6f185757", "mov dword ptr [ebp - 4], 0"),
    ("0x6f18575e", "and eax, 4"),
    ("0x6f185761", "add ecx, 0x18"),
    # 采集主站（FUN_6f182ef0·八站新宿主④）
    ("0x6f185769", "call 0x6f182ef0"),
    # bit4/5 门→B 极值扫描体
    ("0x6f18576e", "test bl, 0x30"),
    ("0x6f185773", "mov ecx, dword ptr [esi + 0x30]"),
    ("0x6f18577f", "and eax, 0x10"),
    ("0x6f185783", "call 0x6f1a2400"),
    # 结果门→bit3 门→保底扩容 1＋usage=1
    ("0x6f185788", "mov eax, dword ptr [ebp - 0x118]"),
    ("0x6f185796", "test bl, 8"),
    ("0x6f1857a9", "push 1"),
    ("0x6f1857b1", "call 0x6f184010"),
    ("0x6f1857b6", "mov dword ptr [ebp - 0x118], 1"),
    # 多命中选序终站（e0306 既档 join）
    ("0x6f1857c0", "mov ecx, dword ptr [esi + 0x30]"),
    ("0x6f1857ca", "call 0x6f1a2f40"),
    # 尾：栈副本 count>0x40→free 堆数组
    ("0x6f1857d1", "cmp dword ptr [ebp - 0x11c], 0x40"),
    ("0x6f1857da", "push 0"),
    ("0x6f1857de", "push 0x6fb7a270"),
    ("0x6f1857e3", "push dword ptr [ebp - 0x114]"),
    ("0x6f1857e9", "call 0x6f1205ce"),
    ("0x6f1857ee", "mov eax, esi"),
    # cookie 校验尾＋ret 8
    ("0x6f185802", "call 0x6f771125"),
    ("0x6f18580a", "ret 8"),
))
# caller 复验：FUN_6f1a2400 E8 恰 1 {0x6f185783}（R487 既钉）
eq("E1 FUN_6f1a2400 caller E8 恰 1", [hex(h) for h in e8_callers(0x6F1A2400)], ["0x6f185783"])
eq("E1 FUN_6f184010 caller 恰 11 含 0x6f1857b1", (len(e8_callers(0x6F184010)), 0x6F1857B1 in e8_callers(0x6F184010)), (11, True))

# ── E2 FUN_6f1a21f0 own-body 逐句（R488 沿留③闭合）──
ins2 = extent_of(0x6F1A21F0)
last2 = ins2[-1]
eq("E2 FUN_6f1a21f0 extent（R488 复验）", (ins2[0][0], last2[0] + last2[1]), (0x6F1A21F0, 0x6F1A22F9))
eq("E2 insns/size", (len(ins2), last2[0] + last2[1] - ins2[0][0]), (97, 265))
eq("E2 tail", last2[2], "ret 8")
T2 = txt(ins2)
seq("E2", T2, (
    # 形参（ecx=this 上下文·[ebp+8]=bool 方向·[ebp+0xc]=容器描述符）
    ("0x6f1a21f7", "mov esi, dword ptr [ebp + 0xc]"),
    ("0x6f1a21fa", "mov dword ptr [ebp - 8], ecx"),
    # count 零门→早退（输出走 [ebp+8] 栈参写回·非返值）
    ("0x6f1a21fd", "mov eax, dword ptr [esi + 4]"),
    ("0x6f1a2200", "test eax, eax"),
    # bool 方向参：零→[0x6f950d8c] 1.0f min 初值／非零→xorps max 初值（R481 同款）
    ("0x6f1a2209", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f1a2210", "xorps xmm1, xmm1"),
    ("0x6f1a2215", "movss xmm1, dword ptr [0x6f950d8c]"),
    # weight 域基（[ecx+0x24]）＋候选尾指针倒序遍历一
    ("0x6f1a2222", "mov esi, dword ptr [ecx + 0x24]"),
    ("0x6f1a2226", "lea edi, [eax + edx*4]"),
    ("0x6f1a2230", "mov eax, dword ptr [edi - 4]"),
    ("0x6f1a2237", "lea ecx, [eax*8]"),
    ("0x6f1a223e", "sub ecx, eax"),
    ("0x6f1a2240", "movss xmm0, dword ptr [esi + ecx*4 + 0x18]"),
    # comiss 选择环（ja→换 xmm1）
    ("0x6f1a224a", "comiss xmm1, xmm0"),
    ("0x6f1a224f", "comiss xmm0, xmm1"),
    ("0x6f1a2254", "movaps xmm1, xmm0"),
    # 极值 weight 写回栈参＋保留计数清零
    ("0x6f1a2260", "movss dword ptr [ebp + 8], xmm1"),
    ("0x6f1a2268", "cmp dword ptr [esi + 4], ebx"),
    # 正序遍历二（候选 id→stride→weight）
    ("0x6f1a2271", "mov edi, dword ptr [esi + 8]"),
    ("0x6f1a2274", "mov eax, dword ptr [edi + ebx*4]"),
    ("0x6f1a2286", "movss xmm0, dword ptr [eax + ecx*4 + 0x18]"),
    # ucomiss+lahf+test ah,0x44+jp＝相等判别惯式（保留支 vs 剔除支）
    ("0x6f1a228c", "ucomiss xmm0, xmm1"),
    ("0x6f1a228f", "lahf "),  # capstone 裸助记符渲染带尾空格（同裸 ret 族）
    ("0x6f1a2290", "test ah, 0x44"),
    ("0x6f1a2293", "jp 0x6f1a229b"),
    ("0x6f1a2295", "inc ebx"),
    # 剔除支：末记录 id 覆盖当前槽（swap-with-last）
    ("0x6f1a229b", "mov ecx, esi"),
    ("0x6f1a229d", "call 0x6f150af0"),
    ("0x6f1a22a2", "mov eax, dword ptr [eax]"),
    ("0x6f1a22a4", "mov dword ptr [edi + ebx*4], eax"),
    # usage-1 门→inline grow 块（第三容器族原语）
    ("0x6f1a22a7", "mov eax, dword ptr [esi + 4]"),
    ("0x6f1a22aa", "lea edi, [eax - 1]"),
    ("0x6f1a22b5", "mov ebx, dword ptr [esi + 0xc]"),
    ("0x6f1a22bc", "push edi"),
    ("0x6f1a22bf", "call 0x6f029dd0"),
    ("0x6f1a22c4", "mov ebx, eax"),
    ("0x6f1a22ca", "div ebx"),
    ("0x6f1a22d2", "mov ecx, ebx"),
    ("0x6f1a22d4", "sub ecx, edx"),
    ("0x6f1a22d6", "add ecx, edi"),
    ("0x6f1a22d8", "push ecx"),
    ("0x6f1a22db", "call 0x6f02a6e0"),
    ("0x6f1a22e0", "mov ebx, dword ptr [ebp - 4]"),
    # 恢复极值/usage 写回/环尾
    ("0x6f1a22e3", "movss xmm1, dword ptr [ebp + 8]"),
    ("0x6f1a22e8", "mov dword ptr [esi + 4], edi"),
    ("0x6f1a22ee", "jb 0x6f1a2271"),
    ("0x6f1a22f6", "ret 8"),
))
check("E2 FUN_6f150af0 站 0x6f1a229d∈body（R488 复验）", contains(T2, "0x6f1a229d: call 0x6f150af0"))

# ── E3 两新 callee extent＋caller＋既档 join ──
ins3 = extent_of(0x6F029DD0)
l3 = ins3[-1]
eq("E3 FUN_6f029dd0 extent", (ins3[0][0], l3[0] + l3[1]), (0x6F029DD0, 0x6F029E09))
eq("E3 FUN_6f029dd0 insns/tail", (len(ins3), l3[2]), (21, "ret 4"))
T3 = txt(ins3)
check("E3 grain 回写支 [ecx+0xc]=0x40", contains(T3, "0x6f029df9: mov dword ptr [ecx + 0xc], 0x40"))
check("E3 pow2 收敛环 (n-1)&n", contains(T3, "0x6f29ddb"[:10] + "") or contains(T3, "0x6f029ddb: lea ecx, [eax - 1]"))
eq("E3 FUN_6f029dd0 caller E8 恰 28 含 0x6f1a22bf", (len(e8_callers(0x6F029DD0)), 0x6F1A22BF in e8_callers(0x6F029DD0)), (28, True))
ins4 = extent_of(0x6F02A6E0)
l4 = ins4[-1]
eq("E3 FUN_6f02a6e0 extent", (ins4[0][0], l4[0] + l4[1]), (0x6F02A6E0, 0x6F02A761))
eq("E3 FUN_6f02a6e0 insns/tail", (len(ins4), l4[2]), (52, "ret 4"))
T4 = txt(ins4)
check("E3 重分配主路 call FUN_6f12062e", contains(T4, "0x6f02a702: call 0x6f12062e"))
check("E3 失败回退 #401 alloc", contains(T4, "0x6f02a717: call 0x6f120628"))
check("E3 旧数组 #403 free", contains(T4, "0x6f02a755: call 0x6f1205ce"))
eq("E3 FUN_6f02a6e0 caller E8 恰 56 含 0x6f1a22db", (len(e8_callers(0x6F02A6E0)), 0x6F1A22DB in e8_callers(0x6F02A6E0)), (56, True))
# 既档 join（HEAD blob 权威面）
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0169 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0169.md"], capture_output=True).stdout.decode("utf-8")
check("E3 join e0169 FUN_6f771125＝CRT __security_check_cookie", "6f771125" in e0169)
e0306 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0306.md"], capture_output=True).stdout.decode("utf-8")
check("E3 join e0306 FUN_6f1a2f40 多命中选序体既档", "FUN_6f1a2f40" in e0306)
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("E3 join R481 [0x6f950d8c] 1.0f 初值既档", "0x6f950d8c" in e0328h)

# ── 摘要 ──
lines = [
    "E-0328 R489 DOTA-CINEGATE-EV15（R488 沿留②＋③闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f1856f0 own-body＝[0x6f1856f0,0x6f18580d) 285B/83 ret 8（R487 复验）＝B 族候选采集+极值扫描+选序宿主（push -1 SEH 形＋cookie 0x6fb6a774 守卫＋尾 FUN_6f771125＝e0169 既档）：[esi+0x30] 容器柄零门→返 NULL；栈记录块三清 {count=[-0x11c],usage=[-0x118],array=[-0x114]}；主站 0x6f185769 call FUN_6f182ef0（ecx=[esi+0x30]+0x18·栈参 {p1,edx,p3=flags&4,&block}）；test bl,0x30 门→0x6f185783 call FUN_6f1a2400（push &block·push flags&0x10·R487 站复验恰 1）；结果门→test bl,8→保底扩容 push 1; call FUN_6f184010（0x6f1857b1∈R481 caller 恰 11 复验）＋usage=1；0x6f1857ca call FUN_6f1a2f40（e0306 多命中选序既档 join）→返 esi；尾 count>0x40→free 栈副本数组（#403·tag 0x6fb7a270）",
    "E2 FUN_6f1a21f0 own-body＝[0x6f1a21f0,0x6f1a22f9) 265B/97 ret 8（R488 复验）＝极值 weight 阈值候选压实剔除体：count 零早退（输出走 [ebp+8] 栈参写回）；bool 方向参零→[0x6f950d8c] 1.0f min 初值／非零→xorps max（R481 同款）；遍历一倒序环 stride 28B weight 域 [esi+ecx*4+0x18] comiss 选择环＝极值 weight 内联展开（FUN_6f1a2300 内业同构·就地不调扫描体）→[ebp+8]=xmm1 写回；遍历二 ucomiss+lahf+test ah,0x44+jp 相等判别＝统计极值相等候选；不相等支站 0x6f1a229d call FUN_6f150af0→末记录首 dword 覆盖当前槽＝swap-with-last＋usage-1；inline grow 块＝grain 零→FUN_6f029dd0（新钉 57B/21 ret 4＝pow2 工具族四实例 CMP 0x40 带 grain 回写·caller E8 恰 28）＋取整环→FUN_6f02a6e0（新钉 129B/52 ret 4＝realloc 语义第三实例纯堆形·重分配主路/失败回退/free 三 thunk 同构 FUN_6f183f40·caller E8 恰 56）＝与 FUN_6f1a2300 inline grow 同构·原语绑定不同＝第三容器族配对（FUN_6f029dd0↔FUN_6f02a6e0·R483 配对结构同型）",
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
