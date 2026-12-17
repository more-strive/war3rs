# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev14.py -- E-0328 R488 取证窗（DOTA-CINEGATE-EV14）：
R487 沿留②FUN_6f150af0 own-body（candidate 记录取值族·双极值扫描体共同 callee＝
末记录指针取值原语逐句＋caller E8/E9/imm32 三通道普查＋四站宿主归容）＋
④FUN_6f183f40「realloc 体」角色名与 #401 alloc 语义裁定（own-body 逐句三路：
堆→堆 Storm 重分配 FUN_6f12062e／alloc+copy+free 形／失败回退＝realloc 语义成立）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev14.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev14.txt"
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


# ── E1 FUN_6f150af0 own-body（R487 沿留②闭合）──
ins1, = (extent_of(0x6F150AF0),)
last1 = ins1[-1]
eq("E1 FUN_6f150af0 extent", (ins1[0][0], last1[0] + last1[1]), (0x6F150AF0, 0x6F150B04))
eq("E1 insns/size", (len(ins1), last1[0] + last1[1] - ins1[0][0]), (9, 20))
eq("E1 tail", last1[2], "ret ")  # capstone 裸 ret 渲染带尾空格
T1 = txt(ins1)
for st, want in (
    ("0x6f150af0", "mov edx, dword ptr [ecx + 4]"),
    ("0x6f150af3", "test edx, edx"),
    ("0x6f150af5", "je 0x6f150b01"),
    ("0x6f150af7", "mov eax, dword ptr [ecx + 8]"),
    ("0x6f150afa", "lea eax, [eax + edx*4]"),
    ("0x6f150afd", "add eax, -4"),
    ("0x6f150b00", "ret "),
    ("0x6f150b01", "xor eax, eax"),
    ("0x6f150b03", "ret "),
):
    got = next((t for t in T1 if t.startswith(st + ":")), None)
    eq(f"E1 {st}", got and got.split(": ", 1)[1], want)
eq(
    "E1 双出口（0x6f150b00/0x6f150b03）",
    (contains(T1, "0x6f150b00: ret"), contains(T1, "0x6f150b03: ret")),
    (True, True),
)
eq(
    "E1 caller E8 恰 6",
    [hex(h) for h in sorted(e8_callers(0x6F150AF0))],
    ["0x6f182e73", "0x6f18307b", "0x6f18323f", "0x6f1a229d", "0x6f1a239a", "0x6f1a249a"],
)
eq("E1 caller E9 恰 0", [hex(h) for h in e9_callers(0x6F150AF0)], [])
eq("E1 imm32 引用恰 0", [hex(h) for h in imm32_refs(0x6F150AF0)], [])
# twin 站消费形（取末记录首 dword 入局部表）
insA = extent_of(0x6F1A2300)
insB = extent_of(0x6F1A2400)
TA, TB = txt(insA), txt(insB)
check("E1 A 站 0x6f1a239a call＋0x6f1a239f 解引用", contains(TA, "0x6f1a239a: call 0x6f150af0") and contains(TA, "0x6f1a239f: mov eax, dword ptr [eax]"))
check("E1 B 站 0x6f1a249a call＋0x6f1a249f 解引用", contains(TB, "0x6f1a249a: call 0x6f150af0") and contains(TB, "0x6f1a249f: mov eax, dword ptr [eax]"))
# 四站宿主归容
for host, want_ext, want_n, want_tail, station in (
    (0x6F1A21F0, (0x6F1A21F0, 0x6F1A22F9), 97, "ret 8", 0x6F1A229D),
    (0x6F182EF0, (0x6F182EF0, 0x6F1830C1), 173, "ret 0x10", 0x6F18307B),
    (0x6F1830D0, (0x6F1830D0, 0x6F183288), 166, "ret 0x10", 0x6F18323F),
    (0x6F182CE0, (0x6F182CE0, 0x6F182EEE), 195, "ret 0x10", 0x6F182E73),
):
    insH = extent_of(host)
    lastH = insH[-1]
    got_ext = (insH[0][0], lastH[0] + lastH[1])
    eq(f"E1 宿主 {host:#x} extent", got_ext, want_ext)
    eq(f"E1 宿主 {host:#x} insns/tail", (len(insH), lastH[2]), (want_n, want_tail))
    check(f"E1 站 {station:#x}∈{host:#x} 域", any(a == station for a, _, _ in insH))

# ── E2 FUN_6f183f40 own-body 逐句＝realloc 角色名裁定（R487 沿留④闭合）──
ins2 = extent_of(0x6F183F40)
last2 = ins2[-1]
eq("E2 FUN_6f183f40 extent（R481 复验）", (ins2[0][0], last2[0] + last2[1]), (0x6F183F40, 0x6F184004))
eq("E2 insns/size", (len(ins2), last2[0] + last2[1] - ins2[0][0]), (76, 196))
eq("E2 tail", last2[2], "ret 4")
T2 = txt(ins2)
SEQ2 = (
    ("0x6f183f45", "mov esi, ecx"),
    ("0x6f183f48", "mov edi, dword ptr [ebp + 8]"),
    ("0x6f183f4b", "mov ebx, dword ptr [esi + 8]"),
    ("0x6f183f4e", "cmp edi, 2"),
    ("0x6f183f51", "jbe 0x6f183ff0"),
    ("0x6f183f57", "cmp dword ptr [esi], 2"),
    ("0x6f183f5a", "lea eax, [edi*4]"),
    ("0x6f183f61", "ja 0x6f183fc5"),
    # alloc 路（旧容量≤2·inline→堆）
    ("0x6f183f63", "push 0"),
    ("0x6f183f65", "push -2"),
    ("0x6f183f67", "push 0x6fb7a270"),
    ("0x6f183f6c", "push eax"),
    ("0x6f183f6d", "call 0x6f120628"),
    # 容量/数组双写＋拷贝环（min(旧用量,新计数)·4B 记录）
    ("0x6f183f72", "mov dword ptr [esi + 8], eax"),
    ("0x6f183f75", "mov dword ptr [esi], edi"),
    ("0x6f183f7b", "mov eax, dword ptr [esi + 4]"),
    ("0x6f183f7e", "cmp edi, eax"),
    ("0x6f183f80", "cmovb eax, edi"),
    ("0x6f183f90", "mov edx, dword ptr [esi + 8]"),
    ("0x6f183f9e", "mov eax, dword ptr [eax + ebx]"),
    ("0x6f183fa1", "mov dword ptr [edx], eax"),
    # 旧堆块释放（Storm!#403）
    ("0x6f183faf", "push 0"),
    ("0x6f183fb3", "push 0x6fb7a270"),
    ("0x6f183fb8", "push ebx"),
    ("0x6f183fb9", "call 0x6f1205ce"),
    # 真重分配主路（旧容量>2·堆→堆）
    ("0x6f183fc5", "push 0x10"),
    ("0x6f183fc9", "push 0x6fb7a270"),
    ("0x6f183fce", "push eax"),
    ("0x6f183fcf", "push ebx"),
    ("0x6f183fd0", "call 0x6f12062e"),
    # 失败回退＝转 alloc+copy+free 同一路
    ("0x6f183fd8", "test eax, eax"),
    ("0x6f183fda", "jne 0x6f183ffb"),
    ("0x6f183fdc", "push eax"),
    ("0x6f183fe4", "lea eax, [edi*4]"),
    ("0x6f183feb", "jmp 0x6f183f6c"),
    # 小容特例（≤2 收缩 inline／同 inline 仅写容量域）
    ("0x6f183ff0", "lea eax, [esi + 0xc]"),
    ("0x6f183ff3", "cmp ebx, eax"),
    ("0x6f183ff5", "jne 0x6f183f72"),
    ("0x6f183ffb", "mov dword ptr [esi], edi"),
    ("0x6f184001", "ret 4"),
)
for st, want in SEQ2:
    got = next((t for t in T2 if t.startswith(st + ":")), None)
    eq(f"E2 {st}", got and got.split(": ", 1)[1], want)

# 既档 join：FUN_6f12062e＝Storm 重分配（R466 battle-reserve-ev 摘要）＋
# 0x6f1205ce/0x6f120628 身份（e0053 事实⑧·R487 既档）
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
reserve = subprocess.run(["git", "show", f"{head_sha}:evidence/summaries/battle-reserve-ev.txt"], capture_output=True).stdout.decode("utf-8")
check("E2 join R466 FUN_6f12062e＝重分配既档", "FUN_6f12062e 重分配" in reserve)
e0053 = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0053.md"], capture_output=True).stdout.decode("utf-8")
check("E2 join e0053 0x6f1205ce=Storm!#403 free", "0x6f1205ce=Storm!#403 free" in e0053)
check("E2 join e0053 0x6f120628=#401 alloc", "0x6f120628=#401 alloc" in e0053)

# ── 摘要 ──
lines = [
    "E-0328 R488 DOTA-CINEGATE-EV14（R487 沿留②＋④闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f150af0 own-body＝[0x6f150af0,0x6f150b04) 20B/9 条双出口裸 ret＝末记录指针取值原语（ecx={count=[+4],array=[+8]}；count==0→NULL；&array[count-1]＝top/back）＝caller E8 恰 6 {0x6f182e73∈FUN_6f182ce0（R476 既钉）/0x6f18307b∈FUN_6f182ef0（八站新宿主④）/0x6f18323f∈FUN_6f1830d0（八站新宿主⑤）/0x6f1a229d∈FUN_6f1a21f0（新宿主 265B/97 ret 8·own-body 未档沿留）/0x6f1a239a∈FUN_6f1a2300/0x6f1a249a∈FUN_6f1a2400}·E9 恰 0·imm32 恰 0；twin 站消费形同构＝call→mov eax,[eax] 取末记录首 dword 入局部表＝「candidate 记录取值族」精化为末记录 top 取值",
    "E2 FUN_6f183f40 own-body 逐句裁定＝「realloc 体」称谓成立（R487 注记窄读精化·原文不回改）＝196B/76 条三路 realloc 语义容器 set-capacity（{capacity=[esi],usage=[esi+4],array=[esi+8],inline=[esi+0xc]}·4B 记录·保留 min(旧用量,新计数) 元素）：堆→堆主路＝Storm 重分配 FUN_6f12062e（R466 既档 join·push 0x10/-2/tag 0x6fb7a270/新字节/旧基）；inline→堆＝FUN_6f120628 #401 alloc＋拷贝环＋旧堆块 FUN_6f1205ce #403 free；重分配失败回退 jmp 0x6f183f6c 转同一路；新计数≤2 小路＝收缩 inline 同样拷贝 min(usage,new)／同 inline 仅写容量域；usage 域本體不写（调用方尾写＝twin 尾写 [edi+4] 对合）",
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
