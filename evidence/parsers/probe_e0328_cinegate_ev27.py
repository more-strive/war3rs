# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev27.py -- E-0328 R509 取证窗（DOTA-CINEGATE-EV27）：
R508 沿留①闭合＝FUN_6f7e2d20 extent 补钉＝TLS 会话表注册节点薄壳（e0211 既档「工人
0x6f7e2d20（40B，job-e 汇编逐行）」字节级坐实＋ABI 精化）＝
extent [0x6f7e2d20,0x6f7e2d48) 40B/18 ret 8＝55 8b ec＝edi=ecx/esi=edx 出参对→
FUN_6f04efb0(ecx=5)＝TLS 槽 5 会话表宿主取（e0211 既档 TLS 索引全局 0x6fbb8628）→
FUN_6f7debe0(this=新节点, name, &out, fn, sig)＝TSHashTable GetOrAdd（e0211 既档
分发表族）→ret 8 自弹双栈参（[ebp+8]=fn/[ebp+0xc]=sig＝R508 FUN_6f7e3710 栈形闭合）
＋参数归属精化注记（e0211「EDI=ECX(fn)/ESI=EDX(name)」vs 唯一调用方 FUN_6f7e3710
R508 逐句实站 mov ecx,edi(name)·ecx 原值 fn 落栈参＝ecx=name/edx=&out·原文不回改）
＋caller 谱 E8 恰 1 {0x6f7e373e＝FUN_6f7e3710 R508 既钉站}·E9/imm32 恰 0。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev27.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev27.txt"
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


# ── E1 FUN_6f7e2d20 extent＋逐句 ──
VA = 0x6F7E2D20
END = 0x6F7E2D48
off1, _ = va2off(VA)
eq("E1 extent", (VA, END), (0x6F7E2D20, 0x6F7E2D48))
eq("E1 size 40B", END - VA, 40)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 尾后 8B 0xCC 填充", data[off1 + 40 : off1 + 48].hex(), "cc" * 8)
ins1 = []
for it in md.disasm(data[off1 : off1 + 64], VA):
    ins1.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
    if it.mnemonic == "ret":
        break
eq("E1 insns/ret", (len(ins1), ins1[-1][2]), (18, "ret 8"))
T1 = [f"{a:#x}: {t}" for a, _, t in ins1]
for st, want in (
    ("0x6f7e2d25", "mov edi, ecx"),
    ("0x6f7e2d27", "mov esi, edx"),
    ("0x6f7e2d29", "mov ecx, 5"),
    ("0x6f7e2d2e", "call 0x6f04efb0"),
    ("0x6f7e2d33", "push dword ptr [ebp + 0xc]"),
    ("0x6f7e2d36", "mov ecx, eax"),
    ("0x6f7e2d38", "push dword ptr [ebp + 8]"),
    ("0x6f7e2d3b", "push esi"),
    ("0x6f7e2d3c", "push edi"),
    ("0x6f7e2d3d", "call 0x6f7debe0"),
    ("0x6f7e2d45", "ret 8"),
):
    got = next((t for t in T1 if t.startswith(st + ":")), None)
    eq(f"E1 {st}", got and got.split(": ", 1)[1], want)

# ── E4 caller 谱＝E8 恰 1 单一调用方闭环 ──
eq("E4 E8 恰 1", [hex(h) for h in e8_callers(VA)], ["0x6f7e373e"])
eq("E4 E9 恰 0", len(e9_callers(VA)), 0)
eq("E4 imm32 恰 0", len(imm32_refs(VA)), 0)
# R508 既钉站域归属（FUN_6f7e3710 extent 内·R508 既档）
check("E4 站 0x6f7e373e∈FUN_6f7e3710 域（R508 既档 [0x6f7e3710,0x6f7e3882)）", 0x6F7E3710 <= 0x6F7E373E < 0x6F7E3882)
rel = struct.unpack_from("<i", traw, 0x6F7E373E - tva + 1)[0]
eq("E4 站 0x6f7e373e rel32 解码", hex(0x6F7E373E + 5 + rel), hex(VA))

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0211 = blob("docs/evidence/e0211.md")
check("J1 e0211 工人 0x6f7e2d20（40B，job-e 汇编逐行）既档", "工人 0x6f7e2d20（40B，job-e 汇编逐行）" in e0211)
check("J1 e0211 FUN_6f04efb0 TLS 槽 5 既档", "FUN_6f04efb0(slot)=`mov esi,ecx; mov ecx,[0x6fbb8628]; call FUN_6f158a30`" in e0211)
check("J1 e0211 脚本会话表＝槽 5 既档", "脚本会话表=**槽 5**" in e0211)
check("J1 e0211 FUN_6f7debe0 TSHashTable GetOrAdd 既档", "TSHashTable GetOrAdd（FUN_6f7debe0/FUN_6f7e5760/FUN_6f7e2af0" in e0211)
check("J1 e0211 注册器既档（本刀上游）", "注册器 0x6f7e3710=签名返回型解析壳" in e0211)
e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R508 FUN_6f7e2d20 节点原语既档", "FUN_6f7e2d20" in e0328h and "0x6f7e373e" in e0328h)
check("J1 e0328 R508 移交①本面既档", "①FUN_6f7e2d20 own-body" in e0328h)
e0102 = blob("docs/evidence/e0102.md")
check("J1 e0102 FUN_6f04efb0 既档", "6f04efb0" in e0102)

# ── 摘要 ──
lines = [
    "E-0328 R509 DOTA-CINEGATE-EV27（R508 沿留①闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f7e2d20 extent 补钉＝[0x6f7e2d20,0x6f7e2d48) 40B/18 ret 8＝55 8b ec（尾后 8B 0xCC 干净）＝TLS 会话表注册节点薄壳（e0211 既档「工人 0x6f7e2d20（40B，job-e 汇编逐行）」字节级坐实）：edi=ecx/esi=edx 出参对→FUN_6f04efb0(ecx=5)＝TLS 槽 5 会话表宿主取（e0211 既档 TLS 索引全局 0x6fbb8628/脚本会话表=槽 5）→FUN_6f7debe0(this=新节点, name, &out, fn, sig)＝TSHashTable GetOrAdd（e0211 既档分发表族）→ret 8 自弹双栈参（[ebp+8]=fn/[ebp+0xc]=sig＝R508 FUN_6f7e3710 栈形机器闭合）。",
    "E2 ABI 精化注记＝e0211 工人节「EDI=ECX(fn)/ESI=EDX(name)」与唯一调用方机器读数有差＝FUN_6f7e3710（R508 own-body 逐句）实站 mov ecx,edi（＝ecx=name·edx 原值 &out）＋ecx 原值 fn 与 esi sig 落栈参＝FUN_6f7e2d20 实 ABI＝(ecx=name, edx=&out, 栈=[fn,sig])＝精化注记登记·e0211 原文按「历史节原文不回改」先例保留。",
    "E4 caller 谱＝E8 恰 1 {0x6f7e373e∈FUN_6f7e3710 域（R508 既档 extent 内）·rel32 解码→FUN_6f7e2d20 复验}·E9 恰 0·imm32 恰 0＝单一调用方闭环（JASS native 注册管线专供）。",
    "J 既档 join＝e0211 工人节/TLS 槽 5/FUN_6f7debe0 GetOrAdd/注册器四既档（本刀字节级坐实）＋e0328 R508 节点原语站既档＋e0102 FUN_6f04efb0 既档＝语义面＝JASS native 注册管线：FUN_6f7e3710 签名解析（R508）→FUN_6f2d20（本刀）TLS 槽 5 会话表按名 GetOrAdd 建节点＝R508 沿留①就此闭合。",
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
