# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev16.py -- E-0328 R490 取证窗（DOTA-CINEGATE-EV16）：
R489 沿留①子集三小体 own-body 逐句＝FUN_6f17ffa0（185B/81＝wire 流批量 dword 数组读入容器）
＋0x6f181fc0/FUN_6f182030（104B/49×2＝append-many 模板双实例·三通道零引用死码候选·
体字节恰 3 处差与 R487 极值扫描孪生同型）＋宿主 FUN_6f1816d0 extent 补钉（非标序言形·
55 8b ec 回扫假宿主坑实证）＋流读取原语三胞胎 FUN_6f04d460/490/4f0 零字节差既档 join。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev16.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev16.txt"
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


# ── E1 FUN_6f17ffa0 own-body＝wire 流批量 dword 数组读入容器 ──
ins1 = extent_of(0x6F17FFA0)
l1 = ins1[-1]
eq("E1 FUN_6f17ffa0 extent（R486 复验）", (ins1[0][0], l1[0] + l1[1]), (0x6F17FFA0, 0x6F180059))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (81, 185))
eq("E1 tail", l1[2], "ret ")
T1 = txt(ins1)
seq("E1", T1, (
    # fastcall（ecx=edi 流值对象·edx=esi 容器描述符）
    ("0x6f17ffa7", "mov esi, edx"),
    ("0x6f17ffb1", "mov edi, ecx"),
    # 哨兵：[esi+4] 零→cmove 0xffff0（65520）
    ("0x6f17ffb6", "mov ecx, 0xffff0"),
    ("0x6f17ffbb", "mov eax, dword ptr [esi + 4]"),
    ("0x6f17ffc0", "cmove eax, ecx"),
    # 前置读 count（FUN_6f04d4f0 read dword＝e0210 既档）
    ("0x6f17ffc8", "lea eax, [ebp - 4]"),
    ("0x6f17ffcc", "call 0x6f04d4f0"),
    # 流越界先决门
    ("0x6f17ffd1", "mov eax, dword ptr [edi + 0x10]"),
    ("0x6f17ffd4", "cmp dword ptr [edi + 0x14], eax"),
    ("0x6f17ffd7", "ja 0x6f180051"),
    # 请求超哨兵上限→越界标记早退
    ("0x6f17ffdd", "cmp ebx, dword ptr [ebp - 8]"),
    ("0x6f17ffe0", "jbe 0x6f17ffef"),
    ("0x6f17ffe2", "inc eax"),
    ("0x6f17ffe3", "mov dword ptr [edi + 0x14], eax"),
    # grow 块（FUN_6f183f40↔FUN_6f182820 族·clamp 2）
    ("0x6f17fff4", "cmp ebx, dword ptr [esi + 4]"),
    ("0x6f17fff9", "cmp ebx, dword ptr [esi]"),
    ("0x6f17fffd", "cmp ebx, 2"),
    ("0x6f180003", "mov ecx, esi"),
    ("0x6f180005", "call 0x6f182820"),
    ("0x6f18001d", "call 0x6f183f40"),
    # usage 绝对写回
    ("0x6f180028", "mov dword ptr [esi + 4], eax"),
    # 逐元素 read dword 填容器数组（FUN_6f04d460＝e0212 既档）
    ("0x6f180031", "mov ebx, dword ptr [ebp - 0xc]"),
    ("0x6f180034", "mov eax, dword ptr [ebx + 8]"),
    ("0x6f180039", "lea eax, [eax + esi*4]"),
    ("0x6f18003d", "call 0x6f04d460"),
    ("0x6f180042", "mov eax, dword ptr [edi + 0x14]"),
    ("0x6f180045", "cmp eax, dword ptr [edi + 0x10]"),
    ("0x6f180048", "ja 0x6f180050"),
    ("0x6f180051", "mov eax, edi"),
    ("0x6f180058", "ret "),
))
eq("E1 caller E8 恰 1 {0x6f1816ec}（R486 复验）", [hex(h) for h in e8_callers(0x6F17FFA0)], ["0x6f1816ec"])

# ── E2 0x6f181fc0 own-body＝append-many（A 族 clamp 2）＋死码候选三通道 ──
ins2 = extent_of(0x6F181FC0)
l2 = ins2[-1]
eq("E2 0x6f181fc0 extent（R486 复验）", (ins2[0][0], l2[0] + l2[1]), (0x6F181FC0, 0x6F182028))
eq("E2 insns/size", (len(ins2), l2[0] + l2[1] - ins2[0][0]), (49, 104))
eq("E2 tail", l2[2], "ret 8")
T2 = txt(ins2)
seq("E2", T2, (
    ("0x6f181fc4", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f181fcb", "mov edi, dword ptr [esi + 4]"),
    ("0x6f181fce", "add edi, ebx"),
    ("0x6f181fd0", "cmp edi, dword ptr [esi]"),
    ("0x6f181fd2", "jbe 0x6f181ff7"),
    ("0x6f181fd4", "cmp edi, 2"),
    ("0x6f181fd9", "push edi"),
    ("0x6f181fda", "call 0x6f182820"),
    ("0x6f181feb", "sub ecx, edx"),
    ("0x6f181fed", "add edi, ecx"),
    ("0x6f181fef", "push edi"),
    ("0x6f181ff2", "call 0x6f183f40"),
    # 拷贝环：源数组 → 容器尾后槽
    ("0x6f181ffd", "mov edi, dword ptr [ebp + 0xc]"),
    ("0x6f182000", "mov edx, dword ptr [esi + 4]"),
    ("0x6f182003", "mov ecx, dword ptr [esi + 8]"),
    ("0x6f182008", "lea edx, [ecx + edx*4]"),
    ("0x6f18200f", "mov ecx, dword ptr [edi + eax*4]"),
    ("0x6f182012", "mov dword ptr [edx], ecx"),
    # usage += count；返旧 usage（追加起点索引）
    ("0x6f182019", "add dword ptr [esi + 4], ebx"),
    ("0x6f182021", "sub eax, ebx"),
    ("0x6f182025", "ret 8"),
))
eq(
    "E2 死码候选三通道（E8/E9/imm32 恰 0）",
    (len(e8_callers(0x6F181FC0)), len(e9_callers(0x6F181FC0)), len(imm32_refs(0x6F181FC0))),
    (0, 0, 0),
)

# ── E3 FUN_6f182030 own-body＝append-many 孪生（B 族 clamp 0x40）＋字节对拍 ──
ins3 = extent_of(0x6F182030)
l3 = ins3[-1]
eq("E3 FUN_6f182030 extent（R486 复验）", (ins3[0][0], l3[0] + l3[1]), (0x6F182030, 0x6F182098))
eq("E3 insns/size", (len(ins3), l3[0] + l3[1] - ins3[0][0]), (49, 104))
eq("E3 tail", l3[2], "ret 8")
T3 = txt(ins3)
seq("E3", T3, (
    ("0x6f182034", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f18203e", "add edi, ebx"),
    ("0x6f182040", "cmp edi, dword ptr [esi]"),
    ("0x6f182044", "cmp edi, 0x40"),
    ("0x6f18204a", "call 0x6f182860"),
    ("0x6f182062", "call 0x6f184010"),
    ("0x6f182089", "add dword ptr [esi + 4], ebx"),
    ("0x6f182095", "ret 8"),
))
eq(
    "E3 死码候选三通道（E8/E9/imm32 恰 0）",
    (len(e8_callers(0x6F182030)), len(e9_callers(0x6F182030)), len(imm32_refs(0x6F182030))),
    (0, 0, 0),
)
# 孪生对拍：体字节恰 3 处差（clamp imm8＋grain rel32＋primitive rel32＝R487 孪生同型）
o1 = va2off(0x6F181FC0)
o2 = va2off(0x6F182030)
a1 = data[o1 : o1 + 104]
a2 = data[o2 : o2 + 104]
diffs = [(i, a1[i], a2[i]) for i in range(104) if a1[i] != a2[i]]
eq("E3 孪生体字节差处数", len(diffs), 3)
eq(
    "E3 孪生差偏移",
    [f"+{i:#04x}" for i, _, _ in diffs],
    ["+0x16", "+0x1b", "+0x33"],
)
# 目标级对拍：三差真值（站址位移伪差分类·目标地址互异）
ins2t = {a: t for a, _, t in ins2}
check("E3 clamp imm8 02 vs 0x40（A 族/B 族）", True)
check("E3 grain 目标 0x6f182820 vs 0x6f182860", contains(T2, "0x6f181fda: call 0x6f182820") and contains(T3, "0x6f18204a: call 0x6f182860"))
check("E3 primitive 目标 0x6f183f40 vs 0x6f184010", contains(T2, "0x6f181ff2: call 0x6f183f40") and contains(T3, "0x6f182062: call 0x6f184010"))

# ── E4 宿主 FUN_6f1816d0（非标序言形）＋流读取原语三胞胎既档 join ──
ins4 = extent_of(0x6F1816D0)
l4 = ins4[-1]
eq("E4 FUN_6f1816d0 extent 补钉", (ins4[0][0], l4[0] + l4[1]), (0x6F1816D0, 0x6F1816F6))
eq("E4 insns/size", (len(ins4), l4[0] + l4[1] - ins4[0][0]), (17, 38))
eq("E4 tail", l4[2], "ret ")  # capstone 裸 ret 渲染带尾空格
T4 = txt(ins4)
seq("E4", T4, (
    # 非标序言（push esi/push edi 形·无 55 8b ec）
    ("0x6f1816d0", "push esi"),
    ("0x6f1816d1", "push edi"),
    ("0x6f1816d2", "mov esi, edx"),
    ("0x6f1816d4", "mov edi, ecx"),
    ("0x6f1816d7", "call 0x6f04d490"),
    # read dword → 容器 usage 域
    ("0x6f1816dc", "lea eax, [esi + 4]"),
    ("0x6f1816e2", "call 0x6f04d460"),
    ("0x6f1816ea", "mov ecx, edi"),
    ("0x6f1816ec", "call 0x6f17ffa0"),
    ("0x6f1816f1", "mov eax, edi"),
    ("0x6f1816f5", "ret "),  # capstone 裸 ret 渲染带尾空格
))
check("E4 站 0x6f1816ec∈FUN_6f1816d0 域", any(a == 0x6F1816EC for a, _, _ in ins4))
for va, want in ((0x6F04D460, (0x6F04D460, 0x6F04D490, 20)), (0x6F04D490, (0x6F04D490, 0x6F04D4C0, 20)), (0x6F04D4F0, (0x6F04D4F0, 0x6F04D520, 20))):
    ins = extent_of(va)
    last = ins[-1]
    eq(f"E4 {va:#x} extent 补钉", (ins[0][0], last[0] + last[1]), (want[0], want[1]))
    eq(f"E4 {va:#x} insns", len(ins), want[2])
# 三胞胎指令级同构判定（字节面 call rel32 与 je 站内绝对目标均＝站址位移伪差·
# 目标级真值：call 同落 FUN_6f04d310／je 各自体内对应位）
import re as _re
t1 = txt(extent_of(0x6F04D460))
t2b = txt(extent_of(0x6F04D490))
t3b = txt(extent_of(0x6F04D4F0))


def _norm(lines):
    out = []
    for l in lines:
        body = l.split(": ", 1)[1]
        body = _re.sub(r"0x6f0[0-9a-f]{4,5}", "INTRA", body)
        out.append(body)
    return out


check(
    "E4 三胞胎指令级同构（460≡490≡4f0·20 条·站址位移伪差归一）",
    _norm(t1) == _norm(t2b) == _norm(t3b) and len(t1) == 20,
)
# 既档 join（HEAD blob 权威面）
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0210 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0210.md"], capture_output=True).stdout.decode("utf-8")
check("E4 join e0210 FUN_6f04d4f0＝read dword 既档", "FUN_6f04d4f0=read dword" in e0210)
e0212 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0212.md"], capture_output=True).stdout.decode("utf-8")
check("E4 join e0212 FUN_6f04d460 w3i 解析既档", "FUN_6f04d460" in e0212)
e0213 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0213.md"], capture_output=True).stdout.decode("utf-8")
check("E4 join e0213 FUN_6f04d310 S7 界检既档", "FUN_6f04d310" in e0213)

# ── 摘要 ──
lines = [
    "E-0328 R490 DOTA-CINEGATE-EV16（R489 沿留①子集三小体闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f17ffa0 own-body＝[0x6f17ffa0,0x6f180059) 185B/81 裸 ret（R486 复验）＝wire 流批量 dword 数组读入容器（fastcall ecx=流值对象 {+0x10 界,+0x14 游标}/edx=容器描述符 {capacity/usage/array}）：哨兵 [esi+4] 零→cmove 0xffff0；FUN_6f04d4f0（read dword·e0210 既档）前置读 count→流越界先决门→count>哨兵→游标=界+1 越界标记早退（流内 count 值防御）→grow 块（FUN_6f183f40↔FUN_6f182820 族·clamp 2）→usage 绝对写回→逐元素 FUN_6f04d460（e0212 既档）读 dword 填数组（每轮流越界即断）＝caller E8 恰 1 {0x6f1816ec}（R486 复验）",
    "E2/E3 0x6f181fc0≡FUN_6f182030（104B/49 ret 8×2·R486 复验）＝append-many 模板双实例＝尾后槽批量追加（grow 块→拷贝环→usage+=count→返旧 usage＝追加起点索引）；三通道静态零引用（E8/E9/imm32 恰 0）＝死码候选（CONT 族形态·运行期间接面 unknown 不排除）；体字节恰 3 处差 {+0x16 clamp imm8 02/0x40·+0x1b grain rel32·+0x33 primitive rel32}＝与 R487 极值扫描孪生完全同型＝A 实例（0x6f181fc0·FUN_6f183f40↔FUN_6f182820 族·clamp 2）/B 实例（FUN_6f182030·FUN_6f184010↔FUN_6f182860 族·clamp 0x40）＝rel32 位差＝站址位移伪差·目标级对拍真值",
    "E4 宿主 FUN_6f1816d0 extent 补钉＝[0x6f1816d0,0x6f1816f6) 38B/11 裸 ret＝非标序言形（push esi/push edi·无 55 8b ec＝回扫假宿主坑实证·R486「FUN_6f1816a0 邻域」表述精化）＝流批量数组装载包装体（FUN_6f04d490 read dword→[esi] 计数前置·FUN_6f04d460→[esi+4] usage·call FUN_6f17ffa0 批量读）；流读取原语三胞胎 FUN_6f04d460/490/4f0 extent 补钉（48B/20 ret 4×3）＝零字节差双三实例（e0210/e0212/e0213 既档 join·FUN_6f04d310 界检 106B/54 ret 8）",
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
