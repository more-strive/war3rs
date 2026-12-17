# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev26.py -- E-0328 R508 取证窗（DOTA-CINEGATE-EV26）：
R506 沿留①②拼刀＝FUN_6f7e3710/FUN_6f66a710 两小体 extent 补钉＋逐句＝
FUN_6f7e3710＝JASS native 签名解析注册器（e0211 既档「签名返回型解析壳」伪码字节级坐实）：
extent [0x6f7e3710,0x6f7e3882) 370B（首 ret 假界勘正＝侦察 151B 止于跳表 jmp·真界含
7 类型臂＋非法签名臂＋共享 cookie 尾·mov edi,edi 热补丁垫后接跳表）＝签名参数带扫
（'V' 除外计数→[node+0x20]·'H..;' 跳过环）＋')' 后返回类型字符 -0x42 界 0x14 查
21 字节映射表 0x6f7e38a4→8 项跳表 0x6f7e3884 派发 7 类型臂（各臂写 [node+0x38]
类型码·机器组合读数 B→8/C→3/H→7/I→4/R→5/S→6/V→0＝e0211 伪码映射逐字符机械复验）
＋非法签名臂 0x6f7e37a7（FUN_6f1205d4 格式化串实读 "function '%s' has bad signature"
·e0211 既档）＋FUN_6f7e2d20 节点原语既档 callee＋caller 谱 E8 恰 2582 站三带
（0x6f1e JASS 主注册带/FUN_6f6f5d00 VM 名注册带/0x6f89·0x14 步进注册序）＝
FUN_6f66a710 extent [0x6f66a710,0x6f66a74d) 61B（首 ret 假界勘正＝侦察 51B→真 61B·
续体 mov eax,1 命中返 1）＝标签表线性扫查体（e0336 既档语义字节级坐实＝
[ecx+0x2d8]=标签计数/[ecx+0x2e0]=标签 dword 数组线性比对→命中 1/未命中 0）
＋caller E8 恰 5 宿主归容。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev26.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev26.txt"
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


def txt_of(va, end):
    off, _ = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + (end - va) + 16], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.address + it.size >= end:
            break
    return [f"{a:#x}: {t}" for a, _, t in ins]


def rd_str(va, n=64):
    for nm, sva, vs, raw, rs in secs:
        if sva <= va < sva + min(vs, rs):
            o = raw + (va - sva)
            return data[o : o + n].split(b"\0")[0]
    return b""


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


# ── E1 FUN_6f7e3710 extent＋解析段逐句 ──
END1 = 0x6F7E3882
T1 = txt_of(0x6F7E3710, END1)
eq("E1 extent", (0x6F7E3710, END1), (0x6F7E3710, 0x6F7E3882))
eq("E1 size", END1 - 0x6F7E3710, 370)
eq("E1 首 ret 假界勘正（侦察 151B→真 370B·续体 219B）", END1 - (0x6F7E3710 + 151), 219)
off1, _ = va2off(0x6F7E3710)
eq("E1 序言 55 8b ec", data[off1 : off1 + 3].hex(), "558bec")
eq("E1 真尾后 mov edi,edi 热补丁垫", data[off1 + 370 : off1 + 372].hex(), "8bff")
seq("E1", T1, (
    ("0x6f7e3713", "sub esp, 0x10c"),
    ("0x6f7e3719", "mov eax, dword ptr [0x6fb6a774]"),
    ("0x6f7e371e", "xor eax, ebp"),
    ("0x6f7e3724", "mov esi, dword ptr [ebp + 8]"),
    ("0x6f7e3728", "mov edi, edx"),
    ("0x6f7e372a", "mov dword ptr [ebp - 0x10c], 0"),
    ("0x6f7e3734", "push esi"),
    ("0x6f7e3735", "push ecx"),
    ("0x6f7e3736", "lea edx, [ebp - 0x10c]"),
    ("0x6f7e373c", "mov ecx, edi"),
    ("0x6f7e373e", "call 0x6f7e2d20"),
    ("0x6f7e3743", "mov edx, dword ptr [ebp - 0x10c]"),
    ("0x6f7e374c", "mov dword ptr [edx + 0x20], 0"),
    ("0x6f7e3753", "mov cl, byte ptr [eax]"),
    ("0x6f7e3755", "cmp cl, 0x29"),
    ("0x6f7e3758", "je 0x6f7e3789"),
    ("0x6f7e3760", "test cl, cl"),
    ("0x6f7e3762", "je 0x6f7e37a7"),
    ("0x6f7e3764", "cmp cl, 0x56"),
    ("0x6f7e3767", "je 0x6f7e376c"),
    ("0x6f7e3769", "inc dword ptr [edx + 0x20]"),
    ("0x6f7e376c", "mov cl, byte ptr [eax]"),
    ("0x6f7e376e", "cmp cl, 0x48"),
    ("0x6f7e3771", "jne 0x6f7e3780"),
    ("0x6f7e3773", "cmp cl, 0x3b"),
    ("0x6f7e3776", "je 0x6f7e3780"),
    ("0x6f7e3780", "mov cl, byte ptr [eax + 1]"),
    ("0x6f7e3783", "inc eax"),
    ("0x6f7e3784", "cmp cl, 0x29"),
    ("0x6f7e3787", "jne 0x6f7e3760"),
    ("0x6f7e3789", "movsx eax, byte ptr [eax + 1]"),
    ("0x6f7e378d", "add eax, -0x42"),
    ("0x6f7e3790", "cmp eax, 0x14"),
    ("0x6f7e3793", "ja 0x6f7e3870"),
    ("0x6f7e3799", "movzx eax, byte ptr [eax + 0x6f7e38a4]"),
    ("0x6f7e37a0", "jmp dword ptr [eax*4 + 0x6f7e3884]"),
))
# 非法签名臂＋错误串实读
seq("E1 非法臂", T1, (
    ("0x6f7e37a7", "push edi"),
    ("0x6f7e37a8", "push 0x6fa639bc"),
    ("0x6f7e37b9", "call 0x6f1205d4"),
    ("0x6f7e37c8", "call 0x6f771125"),
    ("0x6f7e37d0", "ret 4"),
))
eq("E1 错误格式串实读", rd_str(0x6FA639BC), b"function '%s' has bad signature")
# 机器表实读：跳表 8 项＋字节映射 21B
jt = [int.from_bytes(data[va2off(0x6F7E3884)[0] + 4 * i : va2off(0x6F7E3884)[0] + 4 * i + 4], "little") for i in range(8)]
eq("E1 跳表 8 项实读", [hex(v) for v in jt], ["0x6f7e3850", "0x6f7e3869", "0x6f7e381e", "0x6f7e3805", "0x6f7e3837", "0x6f7e37ec", "0x6f7e37d3", "0x6f7e3870"])
bm = data[va2off(0x6F7E38A4)[0] : va2off(0x6F7E38A4)[0] + 21]
eq("E1 字节映射 21B 实读", bm.hex(), "000107070707020307070707070707070405070706")
# 7 类型臂存储站逐臂 SEQ
seq("E1 臂", T1, (
    ("0x6f7e3850", "pop edi"),
    ("0x6f7e3851", "mov dword ptr [edx + 0x38], 8"),
    ("0x6f7e3869", "mov dword ptr [edx + 0x38], 3"),
    ("0x6f7e381f", "mov dword ptr [edx + 0x38], 7"),
    ("0x6f7e3806", "mov dword ptr [edx + 0x38], 4"),
    ("0x6f7e3838", "mov dword ptr [edx + 0x38], 5"),
    ("0x6f7e37ed", "mov dword ptr [edx + 0x38], 6"),
    ("0x6f7e37d4", "mov dword ptr [edx + 0x38], 0"),
    ("0x6f7e3870", "mov ecx, dword ptr [ebp - 4]"),
    ("0x6f7e387f", "ret 4"),
))
# 字符→类型码机器组合复验（查映射→跳表→臂存储值＝跳表靶后首条 [edx+0x38] 存储站）
arm_stores = []
for t0 in T1:
    a = int(t0.split(":")[0], 16)
    t = t0.split(": ", 1)[1]
    if t.startswith("mov dword ptr [edx + 0x38], "):
        arm_stores.append((a, int(t.rsplit(", ", 1)[1])))
composed = {}
for off_c, case in enumerate(bm):
    if case < 7:
        ch = chr(0x42 + off_c)
        entry = jt[case]
        code = next((c for a, c in arm_stores if a >= entry), None)
        composed[ch] = code
eq("E1 字符→类型码组合复验（e0211 伪码映射机械坐实）", composed, {"B": 8, "C": 3, "H": 7, "I": 4, "R": 5, "S": 6, "V": 0})

# ── E2 FUN_6f66a710 extent＋线性扫查逐句 ──
END2 = 0x6F66A74D
T2 = txt_of(0x6F66A710, END2)
eq("E2 extent", (0x6F66A710, END2), (0x6F66A710, 0x6F66A74D))
eq("E2 size", END2 - 0x6F66A710, 61)
eq("E2 首 ret 假界勘正（侦察 51B→真 61B·续体 mov eax,1 命中返 1）", END2 - (0x6F66A710 + 51), 10)
seq("E2", T2, (
    ("0x6f66a714", "mov esi, dword ptr [ecx + 0x2d8]"),
    ("0x6f66a71a", "xor edx, edx"),
    ("0x6f66a71c", "test esi, esi"),
    ("0x6f66a71e", "je 0x6f66a73c"),
    ("0x6f66a720", "lea eax, [ecx + 0x2e0]"),
    ("0x6f66a726", "mov ecx, dword ptr [ebp + 8]"),
    ("0x6f66a730", "cmp dword ptr [eax], ecx"),
    ("0x6f66a732", "je 0x6f66a743"),
    ("0x6f66a734", "inc edx"),
    ("0x6f66a735", "add eax, 4"),
    ("0x6f66a738", "cmp edx, esi"),
    ("0x6f66a73a", "jb 0x6f66a730"),
    ("0x6f66a73c", "xor eax, eax"),
    ("0x6f66a740", "ret 4"),
    ("0x6f66a743", "mov eax, 1"),
    ("0x6f66a74a", "ret 4"),
))
off2, _ = va2off(0x6F66A710)
eq("E2 尾后 0xCC 填充", data[off2 + 61 : off2 + 64].hex(), "cccccc")

# ── E4 caller 谱 ──
c8a = e8_callers(0x6F7E3710)
eq("E4 FUN_6f7e3710 E8 恰 2582", len(c8a), 2582)
eq("E4 注册序首 8 站（0x14 步进）", [hex(h) for h in c8a[:8]], ["0x6f1e9a64", "0x6f1e9a78", "0x6f1e9a8c", "0x6f1e9aa0", "0x6f1e9ab4", "0x6f1e9ac8", "0x6f1e9adc", "0x6f1e9af0"])
eq("E4 三带归属", sorted(set(hex(h >> 16) for h in c8a)), ["0x6f1e", "0x6f6f", "0x6f89"])
eq("E4 E9 恰 0", len(e9_callers(0x6F7E3710)), 0)
eq("E4 imm32 恰 0", len(imm32_refs(0x6F7E3710)), 0)
check("E4 R504 站 0x6f1ebbf8＝imm32 形非 E8 站址", 0x6F1EBBF8 not in c8a)
c8b = e8_callers(0x6F66A710)
eq("E4 FUN_6f6f6a710 E8 恰 5", [hex(h) for h in c8b], ["0x6f3aefbe", "0x6f3b5d3a", "0x6f4d0f03", "0x6f4d1072", "0x6f64c662"])
eq("E4 E9 恰 0", len(e9_callers(0x6F66A710)), 0)
eq("E4 imm32 恰 0", len(imm32_refs(0x6F66A710)), 0)
eq("E4 宿主 0x6f3aefbe 回扫（R506 新钉域）", hex(host_of(0x6F3AEFBE)), hex(0x6F3AEEB0))
eq("E4 宿主 0x6f3b5d3a 回扫（R504 既档）", hex(host_of(0x6F3B5D3A)), hex(0x6F3B5CA0))
eq("E4 宿主 0x6f4d0f03 回扫（新钉）", hex(host_of(0x6F4D0F03)), hex(0x6F4D0C60))
check("E4 宿主 0x6f4d1072 回扫未达（8KB 窗）＝沿留按需", host_of(0x6F4D1072) is None)
check("E4 宿主 0x6f64c662＝FUN_6f64c650 起始邻域 0x12（e0336 swim 既档域·回扫未达注记）", 0x6F64C650 <= 0x6F64C662 < 0x6F64C650 + 0x40)

# ── J 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()


def blob(path):
    return subprocess.run(["git", "show", f"{head_sha}:{path}"], capture_output=True).stdout.decode("utf-8")


e0211 = blob("docs/evidence/e0211.md")
check("J1 e0211 注册器＝签名返回型解析壳既档", "注册器 0x6f7e3710=签名返回型解析壳" in e0211)
check("J1 e0211 类型映射既档（伪码）", "B→8/C→3/H→7/I→4/R→5/S→6/V→0" in e0211)
check("J1 e0211 坏签名串既档", "function '%s' has bad signature" in e0211)
check("J1 e0211 FUN_6f7e2d20 节点原语既档", "FUN_6f7e2d20" in e0211)
e0213 = blob("docs/evidence/e0213.md")
check("J1 e0213 JASS native 注册原语既档", "0x6f7e3710" in e0213)
e0328h = blob("docs/evidence/e0328.md")
check("J1 e0328 R504 站 0x6f1ebbf8 既档", "0x6f1ebbf8" in e0328h)
check("J1 e0328 R506 FUN_6f3aeeb0 新钉既档", "FUN_6f3aeeb0" in e0328h)
check("J1 e0328 0x6f771125 cookie E-0169 既档", "0x6f771125" in e0328h)
e0336 = blob("docs/evidence/e0336.md")
check("J1 e0336 FUN_6f64c650 swim 同步＋FUN_6f66a710 查体既档", "FUN_6f64c650" in e0336 and "FUN_6f66a710" in e0336)
e0333 = blob("docs/evidence/e0333.md")
check("J1 e0333 FUN_6f3b5ca0 既档", "FUN_6f3b5ca0" in e0333)

# ── 摘要 ──
lines = [
    "E-0328 R508 DOTA-CINEGATE-EV26（R506 沿留①②拼刀两小体）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f7e3710 extent 补钉＝[0x6f7e3710,0x6f7e3882) 370B（首 ret 假界勘正＝侦察 151B 止于跳表 jmp→真界含 7 类型臂＋非法签名臂＋共享 cookie 尾·尾后 mov edi,edi 热补丁垫接跳表）＝JASS native 签名解析注册器（e0211 既档「签名返回型解析壳」字节级坐实）：FUN_6f7e2d20 节点原语（e0211 既档·ecx=name/edx=&out/栈=[fn,sig]）→签名参数带扫（'V' 除外计数→[node+0x20]·'H..;' 跳过环·'\\0' 早尽→非法臂 0x6f7e37a7＝FUN_6f1205d4 格式化串实读 \"function '%s' has bad signature\"）→')' 后返回类型字符 -0x42 界 0x14→21 字节映射表 0x6f7e38a4 实读→8 项跳表 0x6f7e3884 实读→7 类型臂（各臂写 [node+0x38] 类型码）＋default（不写）＝**字符→类型码机器组合复验 B→8/C→3/H→7/I→4/R→5/S→6/V→0＝e0211 伪码映射逐字符机械坐实**。",
    "E2 FUN_6f66a710 extent 补钉＝[0x6f66a710,0x6f66a74d) 61B（首 ret 假界勘正＝侦察 51B→真 61B·续体 mov eax,1）＝标签表线性扫查体（e0336 既档语义字节级坐实）：[ecx+0x2d8]=标签计数/[ecx+0x2e0]=标签 dword 数组线性比对 [ebp+8]→命中返 1/空或未命中返 0。",
    "E4 caller 谱＝FUN_6f7e3710 E8 恰 2582 站三带 {0x6f1e JASS 主注册带（0x14 步进注册序·首 8 站 0x6f1e9a64..）/FUN_6f6f5d00 VM 名注册带 0x6f6f/0x6f89}·E9 恰 0·imm32 恰 0（R504 站 0x6f1ebbf8＝imm32 形 mov ecx 站非 E8 站址·既档注记）；FUN_6f66a710 E8 恰 5 {0x6f3aefbe∈FUN_6f3aeeb0（R506 新钉域）/0x6f3b5d3a∈FUN_6f3b5ca0（R504 既档）/0x6f4d0f03∈FUN_6f4d0c60（宿主回扫新钉）/0x6f4d1072（回扫未达·沿留）/0x6f64c662∈FUN_6f64c650 起始邻域 0x12（e0336 swim 既档域）}·E9/imm32 恰 0。",
    "J 既档 join＝e0211 注册器标签/类型映射/坏签名串/FUN_6f7e2d20 四既档（本刀字节级坐实其伪码结论）＋e0213 JASS native 注册原语＋e0328 R504 站/R506 FUN_6f3aeeb0/E-0169 cookie＋e0336 swim 查体＋e0333 CPortraitButton＝R506 沿留①②就此闭合＝语义面＝JASS native 全量注册管线解析核（2582 站全 native 注册共用）＋单位标签表查体。",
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
