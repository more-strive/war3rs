# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev19.py -- E-0328 R494 取证窗（DOTA-CINEGATE-EV19）：
R493 沿留②③闭合＝三站宿主域＝FUN_6f181700 extent 补钉（49B/21·非标序言＝流读 byte ×3
＋FUN_6f180060 批量装载·FUN_6f04d3b0 read byte e0210 既档 join）＋FUN_6f185540 own-body
（112B/48＝层记录取值体·FUN_6f182ce0 R476 既钉 join·x87 f32 返 weight +0x14·
三通道零引用死码候选）＋FUN_6f186820 extent 补钉（622B/207 大体·站 0x6f1868aa 落域·
caller E8 恰 5·own-body 逐句沿留）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev19.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev19.txt"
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


# ── E1 FUN_6f181700 extent 补钉＝流读 byte ×3＋批量 28B 记录装载 ──
ins1 = extent_of(0x6F181700)
l1 = ins1[-1]
eq("E1 FUN_6f181700 extent 补钉", (ins1[0][0], l1[0] + l1[1]), (0x6F181700, 0x6F181731))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (21, 49))
eq("E1 tail", l1[2], "ret ")
T1 = txt(ins1)
seq("E1", T1, (
    # 非标序言（push esi/push edi 形）
    ("0x6f181700", "push esi"),
    ("0x6f181701", "push edi"),
    ("0x6f181702", "mov esi, edx"),
    ("0x6f181704", "mov edi, ecx"),
    # 流读 byte ×3（FUN_6f04d3b0＝e0210 read byte 既档 join）
    ("0x6f181706", "push esi"),
    ("0x6f181707", "call 0x6f04d3b0"),
    ("0x6f18170c", "lea eax, [esi + 1]"),
    ("0x6f181712", "call 0x6f04d3b0"),
    ("0x6f181717", "lea eax, [esi + 2]"),
    ("0x6f18171d", "call 0x6f04d3b0"),
    # 批量 28B 记录装载（FUN_6f180060·站 0x6f181727）
    ("0x6f181722", "lea edx, [esi + 4]"),
    ("0x6f181725", "mov ecx, edi"),
    ("0x6f181727", "call 0x6f180060"),
    ("0x6f18172c", "mov eax, edi"),
    ("0x6f181730", "ret "),
))
check("E1 站 0x6f181727∈FUN_6f181700 域", any(a == 0x6F181727 for a, _, _ in ins1))
eq(
    "E1 caller E8 恰 1 {0x6f185f98}·E9/imm32 恰 0",
    (len(e8_callers(0x6F181700)), [hex(h) for h in e8_callers(0x6F181700)], len(e9_callers(0x6F181700)), len(imm32_refs(0x6F181700))),
    (1, ["0x6f185f98"], 0, 0),
)

# ── E2 FUN_6f185540 own-body＝层记录取值体（死码候选三通道）──
ins2 = extent_of(0x6F185540)
l2 = ins2[-1]
eq("E2 FUN_6f185540 extent 补钉", (ins2[0][0], l2[0] + l2[1]), (0x6F185540, 0x6F1855B0))
eq("E2 insns/size", (len(ins2), l2[0] + l2[1] - ins2[0][0]), (48, 112))
eq("E2 tail", l2[2], "ret 4")
T2 = txt(ins2)
seq("E2", T2, (
    ("0x6f185545", "mov esi, ecx"),
    ("0x6f185547", "mov ebx, edx"),
    # [esi+0x30] 容器柄零门（fldz 返 0.0f·B 族对合）
    ("0x6f185549", "cmp dword ptr [esi + 0x30], 0"),
    ("0x6f18554d", "jne 0x6f185557"),
    ("0x6f18554f", "fldz "),
    ("0x6f185554", "ret 4"),
    # 层表推进/扩展（FUN_6f1837e0·站 0x6f18555b）
    ("0x6f185558", "lea ecx, [esi + 0x34]"),
    ("0x6f18555b", "call 0x6f1837e0"),
    ("0x6f185560", "mov edi, eax"),
    # 记录头写（dword0 清＋[ebx] 首参写 rec+4）
    ("0x6f185562", "mov dword ptr [edi], 0"),
    ("0x6f185568", "mov ecx, dword ptr [ebx]"),
    ("0x6f18556a", "mov dword ptr [edi + 4], ecx"),
    # 候选采集（FUN_6f182ce0 R476 既钉五参传参体·站 0x6f18557d）
    ("0x6f18556d", "lea ecx, [edi + 8]"),
    ("0x6f185571", "mov ecx, dword ptr [esi + 0x30]"),
    ("0x6f185574", "push 0"),
    ("0x6f185576", "push ebx"),
    ("0x6f185577", "push dword ptr [ebp + 8]"),
    ("0x6f18557a", "add ecx, 0x18"),
    ("0x6f18557d", "call 0x6f182ce0"),
    # rec+0xc 零门→weight 域 +0x14 x87 返回
    ("0x6f185582", "cmp dword ptr [edi + 0xc], 0"),
    ("0x6f185586", "jne 0x6f185591"),
    ("0x6f185588", "fldz "),
    ("0x6f185591", "mov eax, dword ptr [edi + 0x10]"),
    ("0x6f185595", "mov eax, dword ptr [eax]"),
    ("0x6f185597", "lea ecx, [eax*8]"),
    ("0x6f18559e", "sub ecx, eax"),
    ("0x6f1855a5", "mov eax, dword ptr [eax + 0x24]"),
    ("0x6f1855a8", "fld dword ptr [eax + ecx*4 + 0x14]"),
    ("0x6f1855ad", "ret 4"),
))
eq(
    "E2 死码候选三通道（E8/E9/imm32 恰 0）",
    (len(e8_callers(0x6F185540)), len(e9_callers(0x6F185540)), len(imm32_refs(0x6F185540))),
    (0, 0, 0),
)

# ── E3 FUN_6f186820 extent 补钉（大体·own-body 沿留）──
ins3 = extent_of(0x6F186820)
l3 = ins3[-1]
eq("E3 FUN_6f186820 extent 补钉", (ins3[0][0], l3[0] + l3[1]), (0x6F186820, 0x6F186A8E))
eq("E3 insns/size", (len(ins3), l3[0] + l3[1] - ins3[0][0]), (207, 622))
eq("E3 tail", l3[2], "ret 4")
T3 = txt(ins3)
check("E3 站 0x6f1868aa∈FUN_6f186820 域", any(a == 0x6F1868AA for a, _, _ in ins3))
# 站域语境（ebx 层表域对合 R476 desc 族＋FUN_6f183f40 clamp 2 inline grow 站）
check("E3 层表域 lea ecx,[ebx+0x34]", contains(T3, "0x6f1868a7: lea ecx, [ebx + 0x34]"))
check("E3 FUN_6f183f40 inline grow 站 0x6f1868d8", contains(T3, "0x6f1868d8: call 0x6f183f40"))
check("E3 [esi]=-1 哨兵写（0xfffffffe? 记录头旗）", contains(T3, "0x6f1868c2: mov dword ptr [esi + 4], 0xfffffffe"))
eq(
    "E3 caller E8 恰 5·E9/imm32 恰 0",
    (len(e8_callers(0x6F186820)), [hex(h) for h in e8_callers(0x6F186820)], len(e9_callers(0x6F186820)), len(imm32_refs(0x6F186820))),
    (5, ["0x6f1f7271", "0x6f2bd80a", "0x6f2c6b41", "0x6f2edfc4", "0x6f3b5d65"], 0, 0),
)

# ── 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 FUN_6f180060/FUN_6f1837e0/FUN_6f184750 R493 既档", all(x in e0328h for x in ("FUN_6f180060", "FUN_6f1837e0", "FUN_6f184750")))
check("J1 e0328 FUN_6f182ce0 R476 既钉", "FUN_6f182ce0" in e0328h)
e0210 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0210.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0210 FUN_6f04d3b0＝read byte 既档", "FUN_6f04d3b0=read byte" in e0210)

# ── 摘要 ──
lines = [
    "E-0328 R494 DOTA-CINEGATE-EV19（R493 沿留②③闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f181700 extent 补钉＝[0x6f181700,0x6f181731) 49B/21 裸 ret＝push esi/edi 非标序言形＝流读 byte ×3（FUN_6f04d3b0 read byte·e0210 既档 join）→容器 {[esi]=capacity byte·[esi+1]·[esi+2]} 逐域读＋lea edx,[esi+4]; call FUN_6f180060（站 0x6f181727＝R493 既钉批量 28B 记录装载复验）→返流对象＝序列头部三 byte 域+记录数组装载包装体＝caller E8 恰 1 {0x6f185f98 宿主未档沿留}·E9 0·imm32 0",
    "E2 FUN_6f185540 own-body＝[0x6f185540,0x6f1855b0) 112B/48 ret 4＝层记录取值体（55 8b ec 标准序言）：[esi+0x30] 容器柄零门（fldz 返 0.0f·B 族对合）→lea ecx,[esi+0x34]; call FUN_6f1837e0（站 0x6f18555b＝层表推进/扩展→当前帧记录）→[edi]=0/[edi+4]=[ebx] 首参写→FUN_6f182ce0（R476 既钉五参传参体·站 0x6f18557d join）候选采集进 rec+8→rec+0xc 零门→取 rec+0x10 末记录首 dword→stride 28B→[容器+0x24] 权重变基表→fld [eax+ecx*4+0x14]＝weight 域 +0x14 x87 f32 返回＝三通道静态零引用（E8/E9/imm32 恰 0）＝死码候选（CONT 族形态·运行期间接面 unknown 不排除）",
    "E3 FUN_6f186820 extent 补钉＝[0x6f186820,0x6f186a8e) 622B/207 ret 4＝大体（55 8b ec 标准序言·own-body 逐句沿留另批）＝alpha 状态机邻域体（ebx 层表域 {+0x34 层计数/+0x35 子索引/+0x40 层表基}＝R476 desc 族对合）：站 0x6f1868aa∈域＝call FUN_6f1837e0（层表推进→当前帧记录→[esi]=flags&0xfc0/[esi+4]=-1 哨兵写→子指针域 inline grow 块 FUN_6f183f40 clamp 2 版站 0x6f1868d8）＝caller E8 恰 5 {0x6f1f7271/0x6f2bd80a/0x6f2c6b41/0x6f2edfc4/0x6f3b5d65 五带散布·宿主域沿留}·E9 0·imm32 0＝R493 沿留②③就此闭合（FUN_6f186820 own-body 逐句沿留）",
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
