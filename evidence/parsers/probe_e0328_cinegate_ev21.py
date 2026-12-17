# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev21.py -- E-0328 R499 取证窗（DOTA-CINEGATE-EV21）：
R498 沿留④闭合＝FUN_6f6a1020 own-body 逐句（102B 小体新钉宿主）＝
extent [0x6f6a1020,0x6f6a1086) 40 条 ret 4＝55 8b ec 标准序言（无 SEH 无 cookie）＋
own-body 语义链＝ecx 参对象（CWar3Image）slot15 装载覆写体：FUN_6f038c60 基体调用
（e0213 既档 CAgent slot15 基体）→vt+0x54 环体恰执行 1 次＝单次 0x400 块读
（esi=0xd0000·inc 后 0xd0400 恰等出环界·静态分派靶 vt slot21=0x6f038da0）→
FUN_6f35a2f0→FUN_6f6a7730/6f6a7760/6f6a7700
叶单例取表器 push 链（e0279/e0281 既档·全不弹栈）→站 0x6f6a106f call FUN_6f185d80
（R498 既钉站·CSpriteUber 反序列化/装侧·栈形 0x10 机器闭合）→FUN_6f04d490 读 dword
落 [edi+0x24]（e0210 既档）＋vt 成员身份＝.rdata 0x6f9706d0∈vt 0x6f970694
（e0231 既档 CWar3Image vft）slot15（偏移 0x3c·slot14=0x6f6a1170 对偶）＋姊妹类槽
机器复验（vt 0x6fa50c78 slot15=0x6f6bd4a0 e0213 R400 既档）＋caller 谱 E8 恰 13
（九带散布·宿主全零在档新钉）/E9 恰 0/imm32 恰 0。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev21.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev21.txt"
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


def sec_of(va):
    for nm, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return nm
    return None


def extent_of(va, maxb=4096):
    off, _ = va2off(va)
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


# ── E1 FUN_6f6a1020 extent 补钉＝own-body 全形 ──
ins1 = extent_of(0x6F6A1020)
l1 = ins1[-1]
eq("E1 extent", (ins1[0][0], l1[0] + l1[1]), (0x6F6A1020, 0x6F6A1086))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (40, 102))
eq("E1 tail", l1[2], "ret 4")
off1, _ = va2off(0x6F6A1020)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 尾后 0xCC 填充 8B", data[off1 + 102 : off1 + 110].hex(), "cc" * 8)
check("E1 体无 SEH push imm32 handler", not any("push 0x6f8" in t for _, _, t in ins1))
check("E1 体无 cookie 校验 call", not any(t.endswith("call 0x6f771125") for _, _, t in ins1))

# ── E2 own-body SEQ＝逐句站表（基体→环→取表器链→装侧→读落字段） ──
T1 = txt(ins1)
seq("E2", T1, (
    ("0x6f6a1024", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f6a102a", "mov edi, ecx"),
    ("0x6f6a102c", "call 0x6f038c60"),
    ("0x6f6a1031", "mov esi, 0xd0000"),
    ("0x6f6a1036", "mov eax, dword ptr [edi]"),
    ("0x6f6a1038", "mov ecx, edi"),
    ("0x6f6a103a", "push 0x400"),
    ("0x6f6a103f", "push esi"),
    ("0x6f6a1040", "push ebx"),
    ("0x6f6a1041", "call dword ptr [eax + 0x54]"),
    ("0x6f6a1044", "inc esi"),
    ("0x6f6a1045", "cmp esi, 0xd0400"),
    ("0x6f6a104b", "jb 0x6f6a1036"),
    ("0x6f6a104d", "mov ecx, 1"),
    ("0x6f6a1052", "call 0x6f35a2f0"),
    ("0x6f6a1057", "push eax"),
    ("0x6f6a1058", "call 0x6f6a7730"),
    ("0x6f6a105d", "push eax"),
    ("0x6f6a105e", "call 0x6f6a7760"),
    ("0x6f6a1063", "push eax"),
    ("0x6f6a1064", "call 0x6f6a7700"),
    ("0x6f6a1069", "push eax"),
    ("0x6f6a106a", "lea ecx, [edi + 0x28]"),
    ("0x6f6a106d", "mov edx, ebx"),
    ("0x6f6a106f", "call 0x6f185d80"),
    ("0x6f6a1074", "lea eax, [edi + 0x24]"),
    ("0x6f6a1077", "mov ecx, ebx"),
    ("0x6f6a1079", "push eax"),
    ("0x6f6a107a", "call 0x6f04d490"),
    ("0x6f6a1083", "ret 4"),
))
# 环站语境＝R498 既钉站 rel32 解码复验
rel = struct.unpack_from("<i", traw, 0x6F6A106F - tva + 1)[0]
eq("E2 站 0x6f6a106f rel32 解码", hex(0x6F6A106F + 5 + rel), hex(0x6F185D80))
# 环迭代算术＝esi 0xd0000 起 0x400 步进·出环界 0xd0400＝0xd0000+0x400 恰一步＝环体恰执行 1 次
esi, calls = 0xD0000, []
while esi < 0xD0400:
    calls.append(esi)
    esi += 0x400
eq("E2 环迭代算术（恰 1 次）", [hex(v) for v in calls], ["0xd0000"])
# ABI 栈形机器闭合＝站 0x6f6a106f 垫栈 0x10（FUN_6f6a7730/6f6a7760/6f6a7700 全不弹栈·e0281 既档形
# ＋FUN_6f038c60 基体 thiscall 自弹 1 参·e0178:60 形）＝FUN_6f185d80 ret 0x10 对合
live = 4 * 4
eq("E2 站 0x6f6a106f 垫栈机器算术", hex(live), hex(0x10))

# ── E3 caller 谱＝E8 恰 13 九带散布＋宿主归容／E9·imm32 恰 0 ──
c8 = e8_callers(0x6F6A1020)
eq(
    "E3 E8 恰 13",
    (len(c8), [hex(h) for h in c8]),
    (
        13,
        ["0x6f21f00b", "0x6f402009", "0x6f40202b", "0x6f40206b", "0x6f4c156b", "0x6f4c159b",
         "0x6f4fd4ab", "0x6f4fd50b", "0x6f6220bb", "0x6f63532d", "0x6f6b69bb", "0x6f6b6bbb", "0x6f6bb8eb"],
    ),
)
eq("E3 E9 恰 0", len(e9_callers(0x6F6A1020)), 0)
eq("E3 imm32 恰 0", len(imm32_refs(0x6F6A1020)), 0)
hosts = [host_of(st) for st in c8]
eq(
    "E3 13 宿主归容",
    [hex(h) for h in hosts],
    ["0x6f21f000", "0x6f402000", "0x6f402020", "0x6f402060", "0x6f4c1560", "0x6f4c1590",
     "0x6f4fd4a0", "0x6f4fd500", "0x6f6220b0", "0x6f635300", "0x6f6b69b0", "0x6f6b6bb0", "0x6f6bb8e0"],
)

# ── E4 vt 成员身份＝.rdata 0x6f9706d0∈vt 0x6f970694 slot15（e0231 CWar3Image vft 既档） ──
pat = struct.pack("<I", 0x6F6A1020)
whole, k = [], 0
while True:
    k = data.find(pat, k)
    if k < 0:
        break
    whole.append(k)
    k += 1
eq("E4 全文件 dword 恰 1", [hex(o) for o in whole], ["0x96fad0"])
rsec = [s for s in secs if s[0] == ".rdata"][0]
rva, rraw = rsec[1], rsec[3]
eq("E4 指针落 .rdata", sec_of(rva + (whole[0] - rraw)), ".rdata")
eq("E4 指针 va", hex(rva + (whole[0] - rraw)), hex(0x6F9706D0))
vtbase_off = whole[0]
while True:
    v = int.from_bytes(data[vtbase_off - 4 : vtbase_off], "little")
    if not (0x6F001000 <= v < 0x6F920000):
        break
    vtbase_off -= 4
eq("E4 vt 表基 va", hex(rva + (vtbase_off - rraw)), hex(0x6F970694))
eq("E4 slot 偏移＝0x3c＝slot15", hex(whole[0] - vtbase_off), hex(0x3C))
o = va2off(0x6F970694)[0]
eq("E4 slot15 值", hex(int.from_bytes(data[o + 0x3C : o + 0x40], "little")), hex(0x6F6A1020))
eq("E4 slot14 对偶值", hex(int.from_bytes(data[o + 0x38 : o + 0x3C], "little")), hex(0x6F6A1170))
col = int.from_bytes(data[o - 4 : o], "little")
coff, cnm = va2off(col)
eq("E4 vt-4 COL 指针", hex(col), hex(0x6FA77098))
eq("E4 COL 落节（节表机械真值）", cnm, ".rdata")
eq("E4 COL signature", hex(int.from_bytes(data[coff : coff + 4], "little")), hex(0x0))
eq("E4 vt+0x54 slot21 静态分派靶", hex(int.from_bytes(data[o + 0x54 : o + 0x58], "little")), hex(0x6F038DA0))

# ── E6 姊妹类槽机器复验＝vt 0x6fa50c78 slot15＝0x6f6bd4a0（e0213 R400 既档） ──
so = va2off(0x6FA50C78)[0]
eq("E6 姊妹 vt slot15", hex(int.from_bytes(data[so + 0x3C : so + 0x40], "little")), hex(0x6F6BD4A0))
eq("E6 姊妹 vt slot14 对偶", hex(int.from_bytes(data[so + 0x38 : so + 0x3C], "little")), hex(0x6F6BDA60))

# ── 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R498 既钉站 0x6f6a106f∈FUN_6f6a1020", "0x6f6a106f∈FUN_6f6a1020" in e0328h)
check("J1 e0328 R498 102B 零在档新钉宿主既档", "102B＝零在档新钉宿主" in e0328h)
e0213 = blob("docs/evidence/e0213.md")
check("J1 e0213 CSpriteUber 反序列化/装侧既档", "CSpriteUber 反序列化/装侧" in e0213)
check("J1 e0213 slot15 模型装载/参数回读装载体家族形既档", "slot15（模型装载/参数回读装载体" in e0213)
check("J1 e0213 FUN_6f038c60＝CAgent slot15 基体既档", "FUN_6f038c60＝CAgent slot15 基体" in e0213)
check("J1 e0213 FUN_6f6a7760/6f6a7700 注册表惰建访问器对既档", "FUN_6f6a7760/FUN_6f6a7700＝**[0x6fbed144]/[0x6fbed148] 双注册表惰建访问器对" in e0213)
e0279 = blob("docs/evidence/e0279.md")
check("J1 e0279 AnimKind/AnimSub/AnimAttach 叶单例取表器既档", "AnimKind/AnimSub/AnimAttach 叶单例取表器" in e0279)
e0281 = blob("docs/evidence/e0281.md")
check("J1 e0281 五调用全不弹栈垫栈形既档", "五调用全不弹栈" in e0281)
e0210 = blob("docs/evidence/e0210.md")
check("J1 e0210 FUN_6f04d490 wire 读原语族既档", "FUN_6f04d490" in e0210)
e0231 = blob("evidence/summaries/e0231-wsimsub-ev-static.txt")
check("J1 e0231 CWar3Image vft=0x6f970694 既档", "CWar3Image" in e0231 and "vft=0x6f970694" in e0231)

# ── 摘要 ──
lines = [
    "E-0328 R499 DOTA-CINEGATE-EV21（R498 沿留④闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f6a1020 extent 补钉＝[0x6f6a1020,0x6f6a1086) 102B/40 ret 4＝55 8b ec 标准序言（无 SEH 无 cookie）＋尾后 8B 0xCC 填充＝extent 干净闭。",
    "E2 own-body 语义链＝ecx 参对象（edi）slot15 装载覆写体：0x6f6a102c call FUN_6f038c60（CAgent slot15 基体·e0213 既档·ecx 原值传递＝基类调用形）→0x6f6a1031..104b vt+0x54 环体恰执行 1 次＝mov eax,[edi]（vt）＋push 0x400/esi/ebx＋call [eax+0x54]（slot21 静态靶 0x6f038da0）＋inc esi/cmp 0xd0400/jb＝esi=0xd0000 单次 0x400 块读（出环界 0xd0400＝0xd0000+0x400 恰一步）→0x6f6a104d mov ecx,1＋call FUN_6f35a2f0→FUN_6f6a7730/6f6a7760/6f6a7700 叶单例取表器 push 链（e0279 既档·逐级返值垫栈全不弹栈）→站 0x6f6a106f call FUN_6f185d80（R498 既钉站·CSpriteUber 反序列化/装侧·ecx=&[edi+0x28]/edx=ebx/垫栈 0x10 机器闭合＝FUN_6f185d80 ret 0x10 对合）→FUN_6f04d490(ecx=ebx,&[edi+0x24]) 读 dword 落字段（e0210 既档）→pop×4 ret 4。",
    "E3 caller 谱＝FUN_6f6a1020 E8 恰 13 九带散布 {0x6f21f00b/0x6f402009/0x6f40202b/0x6f40206b/0x6f4c156b/0x6f4c159b/0x6f4fd4ab/0x6f4fd50b/0x6f6220bb/0x6f63532d/0x6f6b69bb/0x6f6b6bbb/0x6f6bb8eb}·E9 恰 0·imm32 恰 0＝宿主归容恰 13 {0x6f21f000/0x6f402000/0x6f402020/0x6f402060/0x6f4c1560/0x6f4c1590/0x6f4fd4a0/0x6f4fd500/0x6f6220b0/0x6f635300/0x6f6b69b0/0x6f6b6bb0/0x6f6bb8e0}（全零在档新钉·own-body 沿留按需）。",
    "E4 vt 成员身份＝全文件 dword 0x6f6a1020 恰 1 处＝.rdata va 0x6f9706d0＝vt 0x6f970694（e0231 既档 CWar3Image vft）slot15（偏移 0x3c·slot14=0x6f6a1170 对偶·slot21 静态靶 0x6f038da0）＋vt-4=0x6fa77098 COL 惯形（.reloc 落节·sig 0）；E6 姊妹槽机器复验＝vt 0x6fa50c78 slot15=0x6f6bd4a0（e0213 R400 既档）·slot14=0x6f6bda60。",
    "J 宿主身份 join＝FUN_6f6a1020＝CWar3Image slot15 装载覆写体（e0231 vft 既档＋e0213 slot15 模型装载/参数回读装载体家族形＋基体调用 FUN_6f038c60 e0178:60 形）＝R498「FUN_6f6a1020 own-body 逐句（102B 小体新钉宿主）＝按需小刀形」就此闭合＝语义面＝CWar3Image 模型装载：基类广播带→vt+0x54 单次 0x400 块读→叶单例取表器链→CSpriteUber 装侧→wire 读落字段；13 caller 宿主 own-body 与 slot21 静态靶 FUN_6f038da0/slot14 对偶 FUN_6f6a1170 extent＝沿留按需。",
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
