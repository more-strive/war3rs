# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev23.py -- E-0328 R503 取证窗（DOTA-CINEGATE-EV23）：
R502 沿留②闭合＝FUN_6f6a1170 own-body 逐句＝CWar3Image vt slot14 专有覆写体＝
e0213「slot14（模型装配/参数同步体·set 族 0x6f04e0xx·与 slot15 对偶）」家族形实例＝
extent [0x6f6a1170,0x6f6a11b8) 72B/30 ret 4＝55 8b ec 无 SEH 无 cookie＝
基体调用 FUN_6f0390d0（CAgent slot14 基体·重销毁带·e0213/e0178 既档）→vt+0x50
环体恰 1 次（esi=0xd0000 单次 0x400·静态靶 vt+0x50 slot20=0x6f039300＝CAgent slot20
注册/注销带基体·与 slot15 vt+0x54 对偶偏移 −4）→FUN_6f186330（CSpriteUber 存档
序列化/设侧·e0213/e0279 既档·ecx=&[edi+0x28]/edx=ebx·与 slot15 FUN_6f185d80
反序列化/装侧对偶·同容器）→FUN_6f04e110(ecx=ebx,arg=[edi+0x24] 值)＝set 族 dword
写（e0213 既档·尾 ret 4 自弹＝pop edi 实为寄存器恢复 ABI 机械闭合·与 slot15
FUN_6f04d490 读入成读/写对偶域）＋caller E8 恰 11 八带散布宿主归容 11＋vt 落位
恰 1 表＝CWar3Image 专有（vs slot21 基体广域共享 1077 表对照）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev23.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev23.txt"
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


def host_of(station):
    so = station - tva
    k = so
    lo = max(0, so - 8192)
    while k >= lo:
        if traw[k : k + 3] == b"\x55\x8b\xec":
            ok = False
            for it in md.disasm(traw[k : so + 16], tva + k):
                if it.address + it.size > station:
                    ok = True
                    break
                if it.mnemonic == "ret":
                    break
            if ok:
                return tva + k
        k -= 1
    return None


def seq(name, T, table):
    for st, want in table:
        got = next((t for t in T if t.startswith(st + ":")), None)
        eq(f"{name} {st}", got and got.split(": ", 1)[1], want)


# ── E1 extent＋序言 ──
ins1 = extent_of(0x6F6A1170)
l1 = ins1[-1]
eq("E1 extent", (ins1[0][0], l1[0] + l1[1]), (0x6F6A1170, 0x6F6A11B8))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (30, 72))
eq("E1 tail", l1[2], "ret 4")
off1, _ = va2off(0x6F6A1170)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 尾后 8B 0xCC 填充", data[off1 + 72 : off1 + 80].hex(), "cc" * 8)
T1 = txt(ins1)
check("E1 体无 SEH push imm32 handler", not any(t.startswith("0x6f6a11") and "push 0x6f8" in t for t in T1))
check("E1 体无 cookie 校验 call", not any(t.endswith("call 0x6f771125") for t in T1))

# ── E2 own-body SEQ＝slot14 对偶体逐句 ──
seq("E2", T1, (
    ("0x6f6a1174", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f6a117a", "mov edi, ecx"),
    ("0x6f6a117c", "call 0x6f0390d0"),
    ("0x6f6a1181", "mov esi, 0xd0000"),
    ("0x6f6a1186", "mov eax, dword ptr [edi]"),
    ("0x6f6a1188", "mov ecx, edi"),
    ("0x6f6a118a", "push 0x400"),
    ("0x6f6a118f", "push esi"),
    ("0x6f6a1190", "push ebx"),
    ("0x6f6a1191", "call dword ptr [eax + 0x50]"),
    ("0x6f6a1194", "inc esi"),
    ("0x6f6a1195", "cmp esi, 0xd0400"),
    ("0x6f6a119b", "jb 0x6f6a1186"),
    ("0x6f6a119d", "mov ecx, dword ptr [edi + 0x28]"),
    ("0x6f6a11a0", "mov edx, ebx"),
    ("0x6f6a11a2", "call 0x6f186330"),
    ("0x6f6a11a7", "push dword ptr [edi + 0x24]"),
    ("0x6f6a11aa", "mov ecx, ebx"),
    ("0x6f6a11ac", "call 0x6f04e110"),
    ("0x6f6a11b1", "pop edi"),
    ("0x6f6a11b2", "pop esi"),
    ("0x6f6a11b3", "pop ebx"),
    ("0x6f6a11b4", "pop ebp"),
    ("0x6f6a11b5", "ret 4"),
))
# 环迭代算术＝0xd0000+0x400 恰一步＝环体恰 1 次（slot15 同款）
esi, calls = 0xD0000, []
while esi < 0xD0400:
    calls.append(esi)
    esi += 0x400
eq("E2 环迭代算术（恰 1 次）", [hex(v) for v in calls], ["0xd0000"])
# vt+0x50 slot20 静态分派靶＋对偶位 vt+0x54 复验（R501 既钉）
rsec = [s for s in secs if s[0] == ".rdata"][0]
rraw, rva = rsec[3], rsec[1]
o = rraw + (0x6F970694 - rva)
eq("E2 CWar3Image vt+0x50 slot20 静态靶", hex(int.from_bytes(data[o + 0x50 : o + 0x54], "little")), hex(0x6F039300))
eq("E2 CWar3Image vt+0x54 slot21 对偶位复验（R501）", hex(int.from_bytes(data[o + 0x54 : o + 0x58], "little")), hex(0x6F038DA0))
# FUN_6f04e110 ABI 自弹 cross-check（e0213 set 族既档 ret 4）
insw = extent_of(0x6F04E110)
eq("E2 FUN_6f04e110 尾 ret 4（set 族自弹·pop edi＝寄存器恢复）", insw[-1][2], "ret 4")

# ── E3 caller 谱＝E8 恰 11 八带散布＋宿主归容／E9·imm32 恰 0 ──
c8 = e8_callers(0x6F6A1170)
eq(
    "E3 E8 恰 11",
    (len(c8), [hex(h) for h in c8]),
    (
        11,
        ["0x6f22908b", "0x6f410ef9", "0x6f410f20", "0x6f4cd74b", "0x6f4cd77b", "0x6f50533b",
         "0x6f50538b", "0x6f62b50b", "0x6f635c7b", "0x6f6b85bc", "0x6f6b878c"],
    ),
)
eq("E3 E9 恰 0", len(e9_callers(0x6F6A1170)), 0)
eq("E3 imm32 恰 0", len(imm32_refs(0x6F6A1170)), 0)
hosts = [host_of(st) for st in c8]
eq(
    "E3 11 宿主归容",
    [hex(h) for h in hosts],
    ["0x6f229080", "0x6f410ef0", "0x6f410f10", "0x6f4cd740", "0x6f4cd770", "0x6f505330",
     "0x6f505380", "0x6f62b500", "0x6f635c70", "0x6f6b85b0", "0x6f6b8780"],
)

# ── E4 vt 落位谱＝恰 1 表 CWar3Image 专有（vs slot21 广域共享对照） ──
rdata = data[rraw : rraw + rsec[4]]
pat = struct.pack("<I", 0x6F6A1170)
hits, k = [], 0
while True:
    k = rdata.find(pat, k)
    if k < 0:
        break
    hits.append(k)
    k += 1
eq("E4 .rdata 落位恰 1", len(hits), 1)
vtbase = hits[0]
while True:
    v = int.from_bytes(rdata[vtbase - 4 : vtbase], "little")
    if not (0x6F001000 <= v < 0x6F920000):
        break
    vtbase -= 4
eq("E4 唯一落位 vt 表基", hex(rva + vtbase), hex(0x6F970694))
eq("E4 落位偏移＝0x38＝slot14", hex(hits[0] - vtbase), hex(0x38))
eq("E4 slot14 值复验", hex(int.from_bytes(data[o + 0x38 : o + 0x3C], "little")), hex(0x6F6A1170))
# 对偶对照＝slot21 基体 0x6f038da0 广域共享（R501 既钉 1077 表复验）
p21 = struct.pack("<I", 0x6F038DA0)
n21, k = 0, 0
while True:
    k = rdata.find(p21, k)
    if k < 0:
        break
    n21 += 1
    k += 1
eq("E4 对偶对照 slot21 基体落位恰 1077（R501 复验）", n21, 1077)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0213 = blob("docs/evidence/e0213.md")
check("J1 e0213 slot14 模型装配/参数同步体家族形既档", "slot14（模型装配/参数同步体·set 族 0x6f04e0xx" in e0213)
check("J1 e0213 FUN_6f186330＝CSpriteUber 序列化/设侧既档", "FUN_6f186330＝CSpriteUber 存档序列化/设侧" in e0213)
check("J1 e0213 FUN_6f0390d0＝CAgent slot14 基体既档", "FUN_6f0390d0＝CAgent slot14 基体" in e0213)
check("J1 e0213 FUN_6f04e110 dword 写 set 族既档", "FUN_6f04e110（dword·+0x54/+0x58/+0x5c 臂）" in e0213)
e0178 = blob("docs/evidence/e0178.md")
check("J1 e0178 row14＝0x6f0390d0 重销毁带既档", "0x6f0390d0 | 重销毁带（虚调槽18+FUN_6f055ce0 引用释放+FUN_6f056960）" in e0178)
e0279 = blob("docs/evidence/e0279.md")
check("J1 e0279 FUN_6f186330/FUN_6f185d80 序列化/反序列化对既档", "FUN_6f186330" in e0279 and "存档序列化/反序列化对" in e0279)
e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R499 slot14 对偶＝0x6f6a1170 既钉", "slot14 对偶＝0x6f6a1170" in e0328h)
ledh = blob(".zcode/plans/battle-parity-ledger.md")
check("J1 台账 R502 移交②本面既档", "slot14 对偶 FUN_6f6a1170 own-body＝留后续" in ledh)

# ── 摘要 ──
lines = [
    "E-0328 R503 DOTA-CINEGATE-EV23（R502 沿留②闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f6a1170 extent 补钉＝[0x6f6a1170,0x6f6a11b8) 72B/30 ret 4＝55 8b ec 标准序言（无 SEH 无 cookie）＋尾后 8B 0xCC 填充＝extent 干净闭＝thiscall（ecx 参对象＋栈参 [ebp+8]）。",
    "E2 own-body 语义链＝CWar3Image vt slot14 专有覆写体（e0213「slot14（模型装配/参数同步体·set 族 0x6f04e0xx·与 slot15 对偶）」家族形实例）：0x6f6a117c call FUN_6f0390d0（CAgent slot14 基体·重销毁带·e0213/e0178 既档·ecx 原值传递＝基类调用形）→vt+0x50 环体恰 1 次＝mov eax,[edi]＋push 0x400/esi/ebx＋call [eax+0x50]（esi=0xd0000 单次 0x400·静态靶 vt+0x50 slot20=0x6f039300＝CAgent slot20 注册/注销带基体·e0178 row20 既档·与 slot15 vt+0x54 对偶偏移 −4）→FUN_6f186330（CSpriteUber 存档序列化/设侧·e0213/e0279 既档·ecx=&[edi+0x28]/edx=ebx·与 slot15 FUN_6f185d80 反序列化/装侧对偶·同容器）→FUN_6f04e110(ecx=ebx,push [edi+0x24])＝set 族 dword 写出 [edi+0x24] 值（e0213 既档·尾 ret 4 自弹＝pop edi 实为寄存器恢复 ABI 机械闭合·与 slot15 FUN_6f04d490 读入 [edi+0x24] 成读/写对偶域）→pop×4 ret 4。",
    "E3 caller 谱＝FUN_6f6a1170 E8 恰 11 八带散布 {0x6f22908b/0x6f410ef9/0x6f410f20/0x6f4cd74b/0x6f4cd77b/0x6f50533b/0x6f50538b/0x6f62b50b/0x6f635c7b/0x6f6b85bc/0x6f6b878c}·E9 恰 0·imm32 恰 0＝宿主归容恰 11 {0x6f229080/0x6f410ef0/0x6f410f10/0x6f4cd740/0x6f4cd770/0x6f505330/0x6f505380/0x6f62b500/0x6f635c70/0x6f6b85b0/0x6f6b8780}（全零在档新钉·own-body 沿留按需）。",
    "E4 vt 落位谱＝全文件 dword 0x6f6a1170 恰 1 处＝.rdata＝唯一 vt 表基 0x6f970694（CWar3Image）+0x38＝slot14＝**CWar3Image 专有覆写体**；对偶对照＝slot21 基体 0x6f038da0 落位恰 1077 表（R501 复验）＝slot14 专有 1 表 vs slot21 广域共享 1077 表强对照。",
    "J 既档 join＝e0213 slot14 家族形＋FUN_6f186330 序列化/设侧＋FUN_6f0390d0 基体＋FUN_6f04e110 set 族＋e0178 row14＋e0279 序列化/反序列化对＋e0328 R499「slot14=0x6f6a1170 对偶」既钉＋台账 R502 移交②＝语义面＝CWar3Image 模型保存方向：基体重销毁带→slot20 注册/注销带单次 0x400 块调用→CSpriteUber 序列化→[edi+0x24] dword 写出＝与 R499 slot15 模型装载方向（反序列化＋读入）成对偶体对＝R502 沿留②就此闭合。",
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
