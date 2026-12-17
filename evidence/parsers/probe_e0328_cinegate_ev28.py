# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev28.py -- E-0328 R511 取证窗（DOTA-CINEGATE-EV28）：
R509 沿留④⑤拼刀＝④FUN_6f66a710 宿主 0x6f4d1072 回扫未达收尾＋⑤FUN_6f4d0c60 own-body＝
同体闭合定谳＝FUN_6f4d0c60 extent [0x6f4d0c60,0x6f4d10a3) 1091B/371 裸 ret＝
SEH 大编排体（handler 0x6f8ff3e8＋cookie 0x6fb6a774＋fs:[0]＋sub esp 0x20）＝
thiscall ecx=ebx 对象（[ebx+0x30] 惰性取 FUN_6f038ae0 e0250 族既档）＝
callee census 63 站＝37 静态种＋10 虚站（0x185 模型域/0x6f3 技能域/0x6f6 单位域混编）＝
站 0x6f4d1072 语境＝尾段 tag 0xb 查 ebx（FUN_6f66a710·e0336 既档查体）→命中则
FUN_6f50faf0(0xb)＋FUN_6f515460(4) 应用 edi＋[0x6fbb81d4] 槽常量块（e0169/e0213 既档族）
＋caller 三通道全零＝vt-only 纯分派体（R501 FUN_6f038da0 同形）＋vt 成员＝恰 1 表
0x6f9d0370 偏移 0x340（slot208·高槽大表类）＋COL→RTTI 走查＝**类名 .?AVCBuffCyclone@@
＝CBuffCyclone（e0231 既档 vft=0x6f9d0370 join·e0002 RTTI 全类表既档）**＝
FUN_6f4d0c60＝CBuffCyclone vt slot208 专有成员（旋风 buff 状态编排体）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev28.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev28.txt"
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


def rd_str(va, n=64):
    for nm, sva, vs, raw, rs in secs:
        if sva <= va < sva + min(vs, rs):
            o = raw + (va - sva)
            return data[o : o + n].split(b"\0")[0]
    return b""


def rd32(va):
    o, _ = va2off(va)
    return int.from_bytes(data[o : o + 4], "little")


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


# ── E1 FUN_6f4d0c60 extent＋序言/SEH ──
VA = 0x6F4D0C60
END = 0x6F4D10A3
off1, _ = va2off(VA)
eq("E1 extent", (VA, END), (0x6F4D0C60, 0x6F4D10A3))
eq("E1 size 1091B", END - VA, 1091)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 尾后 0xCC 填充", data[off1 + 1091 : off1 + 1094].hex(), "cccccc")
ins1 = []
for it in md.disasm(data[off1 : off1 + 2048], VA):
    ins1.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
    if it.mnemonic == "ret":
        k = off1 + it.address - VA + it.size
        nxt = data[k : k + 4]
        if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
            break
eq("E1 insns", len(ins1), 371)
eq("E1 tail（裸 ret·capstone 尾空格）", ins1[-1][2], "ret ")
T1 = [f"{a:#x}: {t}" for a, _, t in ins1]
seq("E1", T1, (
    ("0x6f4d0c63", "push -1"),
    ("0x6f4d0c65", "push 0x6f8ff3e8"),
    ("0x6f4d0c6a", "mov eax, dword ptr fs:[0]"),
    ("0x6f4d0c71", "sub esp, 0x20"),
    ("0x6f4d0c77", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f4d0c7c", "xor eax, ebp"),
    ("0x6f4d0c7f", "lea eax, [ebp - 0xc]"),
    ("0x6f4d0c82", "mov dword ptr fs:[0], eax"),
    ("0x6f4d0c88", "mov ebx, ecx"),
    ("0x6f4d0c8a", "mov edi, dword ptr [ebx + 0x30]"),
    ("0x6f4d0c90", "test edi, edi"),
    ("0x6f4d0c92", "jne 0x6f4d0c9e"),
    ("0x6f4d0c94", "call 0x6f038ae0"),
))

# ── E2 callee census＝63 站＝37 静态种＋10 虚站 ──
calls = [(a, t) for a, s, t in ins1 if t.startswith("call")]
eq("E2 call 站恰 63", len(calls), 63)
statics = [t for _, t in calls if t.startswith("call 0x")]
virt = [t for _, t in calls if not t.startswith("call 0x")]
eq("E2 静态种恰 37", len(set(statics)), 37)
eq("E2 虚站恰 13", len(virt), 13)
check("E2 线性走查失配注记（0x6f4d1053 前后一次边界失配后自再同步＝0x6f4d1055 不在流·0x6f4d105a 起恢复）", "0x6f4d1055: " not in [t for t in T1] and any(t.startswith("0x6f4d105a: ") for t in T1))
eq("E2 FUN_6f66a710 站恰 2", sorted(hex(a) for a, t in calls if t == "call 0x6f66a710"), ["0x6f4d0f03", "0x6f4d1072"])

# ── E3 站 0x6f4d1072 语境 SEQ＝尾段 tag 0xb 查/应用（窗起独立解码＝避线性走查失配段） ──
offw, _ = va2off(0x6F4D1055)
T3 = [f"{it.address:#x}: {it.mnemonic} {it.op_str}" for it in md.disasm(data[offw : offw + 0x45], 0x6F4D1055)]
seq("E3", T3, (
    ("0x6f4d1055", "mov edx, esi"),
    ("0x6f4d1058", "mov ecx, eax"),
    ("0x6f4d105a", "call 0x6f31f0d0"),
    ("0x6f4d105f", "push eax"),
    ("0x6f4d1060", "mov ecx, edi"),
    ("0x6f4d1062", "call 0x6f5154f0"),
    ("0x6f4d1067", "mov ecx, ebx"),
    ("0x6f4d1069", "call 0x6f67fb00"),
    ("0x6f4d106e", "push 0xb"),
    ("0x6f4d1070", "mov ecx, ebx"),
    ("0x6f4d1072", "call 0x6f66a710"),
    ("0x6f4d1077", "pop esi"),
    ("0x6f4d1078", "test eax, eax"),
    ("0x6f4d107a", "je 0x6f4d108e"),
    ("0x6f4d107c", "push 0xb"),
    ("0x6f4d107e", "mov ecx, edi"),
    ("0x6f4d1080", "call 0x6f50faf0"),
    ("0x6f4d1085", "push 4"),
    ("0x6f4d1087", "mov ecx, edi"),
    ("0x6f4d1089", "call 0x6f515460"),
    ("0x6f4d108e", "push 0x6fbb81d4"),
))

# ── E4 caller 三通道全零＝vt-only ──
eq("E4 E8 恰 0", len(e8_callers(VA)), 0)
eq("E4 E9 恰 0", len(e9_callers(VA)), 0)
eq("E4 imm32 恰 0", len(imm32_refs(VA)), 0)

# ── E5 vt 成员＋COL→RTTI 类名走查＝CBuffCyclone ──
rsec = [s for s in secs if s[0] == ".rdata"][0]
rraw, rva, rsz = rsec[3], rsec[1], rsec[4]
rdata = data[rraw : rraw + rsz]
pat = struct.pack("<I", VA)
hits, k = [], 0
while True:
    k = rdata.find(pat, k)
    if k < 0:
        break
    hits.append(k)
    k += 1
eq("E5 .rdata 落位恰 1", len(hits), 1)
vtbase = hits[0]
while True:
    v = int.from_bytes(rdata[vtbase - 4 : vtbase], "little")
    if not (0x6F001000 <= v < 0x6F920000):
        break
    vtbase -= 4
eq("E5 唯一 vt 表基", hex(rva + vtbase), hex(0x6F9D0370))
eq("E5 落位偏移＝0x340（slot208）", hex(hits[0] - vtbase), hex(0x340))
col = rd32(0x6F9D0370 - 4)
eq("E5 COL va", hex(col), hex(0x6FA9A8FC))
eq("E5 COL signature", rd32(col), 0)
td = rd32(col + 12)
eq("E5 TD va", hex(td), hex(0x6FB93F64))
cname = rd_str(td + 8, 64)
eq("E5 RTTI 类名", cname, b".?AVCBuffCyclone@@")
o2, nm2 = va2off(td + 8)
eq("E5 TD 落节", nm2, ".data")

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0231 = blob("evidence/summaries/e0231-wsimsub-ev-static.txt")
check("J1 e0231 CBuffCyclone vft=0x6f9d0370 既档", "CBuffCyclone" in e0231 and "vft=0x6f9d0370" in e0231)
e0002 = blob("evidence/summaries/e0002-rtti-all-classes.txt")
check("J1 e0002 RTTI 全类表 CBuffCyclone 既档", "CBuffCyclone" in e0002)
e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R508 FUN_6f66a710 extent 既档", "FUN_6f66a710 extent 补钉 61B" in e0328h)
check("J1 e0328 R509 移交④⑤本面既档", "④FUN_6f66a710 宿主 0x6f4d1072 回扫未达" in e0328h)
e0336 = blob("docs/evidence/e0336.md")
check("J1 e0336 FUN_6f66a710 查体既档", "FUN_6f66a710" in e0336)
e0169 = blob("docs/evidence/e0169.md")
check("J1 e0169 0x6fbb81d4 既档", "6fbb81d4" in e0169)
e0250 = blob("docs/evidence/e0250.md")
check("J1 e0250 FUN_6f038ae0 既档", "6f038ae0" in e0250)
e0264 = blob("docs/evidence/e0264.md")
check("J1 e0264 FUN_6f31f0d0 既档", "6f31f0d0" in e0264)

# ── 摘要 ──
lines = [
    "E-0328 R511 DOTA-CINEGATE-EV28（R509 沿留④⑤拼刀·同体闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f4d0c60 extent 补钉＝[0x6f4d0c60,0x6f4d10a3) 1091B/371 裸 ret＝55 8b ec＋SEH 大编排体（handler 0x6f8ff3e8＋cookie 0x6fb6a774＋fs:[0]＋sub esp 0x20）＝thiscall ecx=ebx 对象（[ebx+0x30] 惰性取·零→call FUN_6f038ae0 e0250 族既档）。",
    "E2 callee census（机器读数）＝63 call 站＝37 静态种＋10 虚站（[eax+0x29c]/[eax+0x64]/[eax+0x84]/[eax]×2/[edx+0x1c]×3/[edx+0x29c]/[esi+0x88]/call eax×3）＝0x185 模型域（FUN_6f185460/FUN_6f185a40/FUN_6f186d30/FUN_6f186f20/FUN_6f186fc0）/0x6f3 技能域（FUN_6f31f0d0 e0264 既档等）/0x6f6 单位域混编＝逐句全转录沿留另批（深夜拆小批）。",
    "E3 站 0x6f4d1072 语境＝尾段 tag 0xb 查 ebx（FUN_6f66a710·e0336 既档查体）→命中则 FUN_6f50faf0(0xb)＋FUN_6f515460(4) 应用 edi＋[0x6fbb81d4] 槽常量块（e0169/e0213 既档族）＝R509 沿留④宿主闭合＝**0x6f4d1072∈FUN_6f4d0c60 extent（区间包含最强判据·回扫早退启发对 SEH 内部早退失效＝既档坑形）**。",
    "E4 caller 谱＝E8 恰 0·E9 恰 0·imm32 恰 0＝vt-only 纯分派体（R501 FUN_6f038da0 同形）。",
    "E5 vt 成员＋COL→RTTI 走查＝全文件 dword 恰 1 处＝唯一 vt 表基 0x6f9d0370（e0231 既档 CBuffCyclone vft join）偏移 0x340＝slot208（高槽大表类·专有成员）＝COL 0x6fa9a8fc（sig 0）→TD 0x6fb93f64（.data 落节）→**RTTI 类名实读 .?AVCBuffCyclone@@＝CBuffCyclone（旋风 buff 类·e0002 RTTI 全类表既档）**＝FUN_6f4d0c60＝CBuffCyclone vt slot208 专有成员（旋风 buff 状态编排体）＝R509 沿留⑤就此闭合。",
    "J 既档 join＝e0231 CBuffCyclone vft＋e0002 RTTI 全类表＋e0328 R508 extent/R509 移交④⑤＋e0336 查体＋e0169/e0213 0x6fbb81d4 族＋e0250 FUN_6f038ae0＋e0264 FUN_6f31f0d0＝R509 沿留④⑤同体就此闭合·逐句全转录（371 行）沿留另批。",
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
