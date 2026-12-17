# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev20.py -- E-0328 R498 取证窗（DOTA-CINEGATE-EV20）：
R495 沿留②闭合＝FUN_6f181700 唯一站宿主（0x6f185f98 域）裁定＝join 刀＝
宿主 FUN_6f185d80（CSpriteUber 反序列化/装侧·e0213 S4 模型域三体＋e0279 序列化对＋
e0295「模型装载体」称谓既档 join 引用不重证）＋FUN_6f185d80 extent 补钉
（[0x6f185d80,0x6f1860ff) 895B/230·ret 0x10·SEH cookie 0x6fb6a774＋sub esp 0x84c）＋
站语境 SEQ（0x6f185f8c call FUN_6f186a90 前置站→FASTCALL ABI join 站 0x6f185f98
call FUN_6f181700：ecx=edi/edx=&[esi+0x34] 容器描述符）＋caller 谱（E8 恰 2 两宿主
归容：FUN_6f6a1020 零在档新钉/FUN_6f6bd4a0 vt slot15 e0213 既档）＋邻体
FUN_6f186a90 E8 恰 21 站机器复验（e0281 事实⑳ join）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev20.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev20.txt"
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


def extent_of(va, maxb=4096):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            k = off + it.address - va + it.size
            nxt = data[k : k + 3]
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


# ── E1 FUN_6f185d80 extent 补钉＝CSpriteUber 反序列化/装侧体级 ──
ins1 = extent_of(0x6F185D80)
l1 = ins1[-1]
eq("E1 FUN_6f185d80 extent 补钉", (ins1[0][0], l1[0] + l1[1]), (0x6F185D80, 0x6F1860FF))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (230, 895))
eq("E1 tail", l1[2], "ret 0x10")
check("E1 站 0x6f185f98∈FUN_6f185d80 域", any(a == 0x6F185F98 for a, _, _ in ins1))
T1 = txt(ins1)
check("E1 SEH 大帧 sub esp, 0x84c", contains(T1, "0x6f185d91: sub esp, 0x84c"))
check("E1 cookie 0x6fb6a774 装载", contains(T1, "0x6f185d97: mov eax, dword ptr [0x6fb6a774]"))
check("E1 尾 cookie 校验 FUN_6f771125（E-0169 既档）", contains(T1, "0x6f1860f4: call 0x6f771125"))

# ── E2 站语境 SEQ＝前置站 FUN_6f186a90＋ABI join 站 FUN_6f181700＋返流双域写 ──
seq("E2", T1, (
    ("0x6f185f80", "push dword ptr [ebp - 0x850]"),
    ("0x6f185f86", "push dword ptr [ebp - 0x858]"),
    ("0x6f185f8c", "call 0x6f186a90"),
    ("0x6f185f91", "mov esi, dword ptr [ebx]"),
    ("0x6f185f93", "mov ecx, edi"),
    ("0x6f185f95", "lea edx, [esi + 0x34]"),
    ("0x6f185f98", "call 0x6f181700"),
    ("0x6f185f9d", "mov eax, dword ptr [ebp - 0x820]"),
    ("0x6f185fa3", "mov ecx, esi"),
    ("0x6f185fa5", "mov dword ptr [esi + 0x28], eax"),
    ("0x6f185fa8", "mov ax, word ptr [ebp - 0x818]"),
    ("0x6f185faf", "mov word ptr [esi + 0x2c], ax"),
))

# ── E3 caller 谱＋邻体 join＋SITE 解码复验 ──
eq(
    "E3 FUN_6f185d80 caller E8 恰 2·E9/imm32 恰 0",
    (len(e8_callers(0x6F185D80)), [hex(h) for h in e8_callers(0x6F185D80)], len(e9_callers(0x6F185D80)), len(imm32_refs(0x6F185D80))),
    (2, ["0x6f6a106f", "0x6f6bd4c9"], 0, 0),
)
n8 = e8_callers(0x6F186A90)
eq("E3 邻体 FUN_6f186a90 E8 恰 21 站（e0281 事实⑳机器复验）", len(n8), 21)
check("E3 前置站 0x6f185f8c∈FUN_6f186a90 站表", 0x6F185F8C in n8)
rel = struct.unpack_from("<i", traw, 0x6F185F98 - tva + 1)[0]
eq("E3 站 0x6f185f98 rel32 解码", hex(tva + 0x6F185F98 - tva + 5 + rel), hex(0x6F181700))

# ── 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 EV19 0x6f185f98 体未档沿留既档", "宿主 0x6f185f98 体未档＝沿留" in e0328h)
check("J1 e0328 FUN_6f181700 extent 既档", "FUN_6f181700" in e0328h)
check("J1 e0328 0x6f771125 cookie 校验 E-0169 既档", "0x6f771125" in e0328h)
e0213 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0213.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0213 FUN_6f185d80＝CSpriteUber 反序列化/装侧", "CSpriteUber 反序列化/装侧" in e0213)
check("J1 e0213 vt slot15 0x6f6bd4a0 既档", "0x6f6bd4a0" in e0213)
e0279 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0279.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0279 CSpriteUber 序列化/反序列化对既档", "存档序列化/反序列化对" in e0279)
e0281 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0281.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0281 事实⑳ 0x6f185f8c∈FUN_6f185d80 既档", "0x6f185f8c∈FUN_6f185d80" in e0281)
e0295 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0295.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0295 FUN_6f185d80 模型装载体称谓既档", "落 FUN_6f185d80 模型装载体中段" in e0295)

# ── 摘要 ──
lines = [
    "E-0328 R498 DOTA-CINEGATE-EV20（R495 沿留②闭合＝join 刀）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f185d80 extent 补钉＝[0x6f185d80,0x6f1860ff) 895B/230 ret 0x10＝55 8b ec 标准序言＋push 0x6f8bb901 SEH handler＋cookie 0x6fb6a774 异或 ebp＋sub esp 0x84c 大栈帧＋尾 cookie 校验 call FUN_6f771125（E-0169 既档）→mov esp,ebp/pop ebp/ret 0x10（栈形＝4 栈参 [ebp+8/0xc/0x10/0x14]＋ecx/edx 寄存器参）＝站 0x6f185f98∈域机械成立＝宿主面零在档（extent 全库未钉）空洞成立",
    "E2 站语境 SEQ＝同宿主前置站 0x6f185f8c call FUN_6f186a90（模型装载族·推 [ebp-0x850]/[ebp-0x858] 两参）→0x6f185f91 mov esi,[ebx]（ebx=ecx 参对象首 dword＝流基）→0x6f185f93 mov ecx,edi（edi=edx 参＝流值对象）→0x6f185f95 lea edx,[esi+0x34]（容器描述符）→0x6f185f98 call FUN_6f181700＝FASTCALL ABI join（ecx=edi 流值对象·edx=&[esi+0x34] 容器描述符·[esi+0..2] byte 三域对合 EV19 既档 ABI）→返流对象写 [esi+0x28]=[ebp-0x820]/[esi+0x2c](word)=[ebp-0x818] 双域",
    "E3 caller 谱＝FUN_6f185d80 E8 恰 2 两宿主归容 {0x6f6a106f∈FUN_6f6a1020（[0x6f6a1020,0x6f6a1086) 102B＝零在档新钉宿主）/0x6f6bd4c9∈FUN_6f6bd4a0（vt 0x6fa50c78 slot15 模型装载体·e0213 R400 既档 slot 值 join·[0x6f6bd4a0,0x6f6bd681)）}·E9 恰 0·imm32 恰 0＝邻体机器复验＝FUN_6f186a90 E8 恰 21 站·0x6f185f8c∈站表（e0281 事实⑳「21 站 16 容器」站点级机器复验）＝站 0x6f185f98 rel32 解码→0x6f181700 复验",
    "J 宿主身份 join＝FUN_6f185d80＝CSpriteUber 反序列化/装侧（e0213 S4 模型域三体既档＋e0279 CSpriteUber 存档序列化/反序列化对＋e0295「模型装载体」称谓同源·引用不重证）＝EV19「0x6f185f98 宿主未档沿留」就此落位闭合＝宿主 own-body 逐句（895B 大体）沿留另批（同 FUN_6f186820 622B 先例）＝R495 沿留②就此闭合",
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
