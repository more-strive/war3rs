# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev17.py -- E-0328 R492 取证窗（DOTA-CINEGATE-EV17）：
R491 沿留②FUN_6f184010/FUN_6f1840e0 扩容原语对 own-body 逐句（FUN_6f184010＝FUN_6f183f40
精确同构孪生＝realloc set-capacity 0x40 版·体字节恰 8 处差＝2 imm8＋3 对 rel32 站址位移伪差；
FUN_6f1840e0＝28B 记录数组 set-capacity·三路 realloc 语义同构＋深拷贝精化 FUN_6f1844b0
子对象拷贝＋专用 tag 0x6fb817ec）＋③0x6f18478c 第三包装域站宿主 FUN_6f184750 extent 补钉
（213B/82＝28B 记录域 set-usage 体·子对象生命周期管理·caller E8 恰 2）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev17.txt。
"""
import hashlib
import struct
import subprocess
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev17.txt"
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


# ── E1 FUN_6f184010 own-body＝realloc set-capacity 0x40 版＝FUN_6f183f40 同构孪生 ──
ins1 = extent_of(0x6F184010)
l1 = ins1[-1]
eq("E1 FUN_6f184010 extent（R481 复验）", (ins1[0][0], l1[0] + l1[1]), (0x6F184010, 0x6F1840D4))
eq("E1 insns/size", (len(ins1), l1[0] + l1[1] - ins1[0][0]), (76, 196))
eq("E1 tail", l1[2], "ret 4")
T1 = txt(ins1)
seq("E1", T1, (
    ("0x6f184015", "mov esi, ecx"),
    ("0x6f184018", "mov edi, dword ptr [ebp + 8]"),
    ("0x6f18401b", "mov ebx, dword ptr [esi + 8]"),
    # 小容门（0x40 版）
    ("0x6f18401e", "cmp edi, 0x40"),
    ("0x6f184021", "jbe 0x6f1840c0"),
    # 旧容量门（0x40 版）
    ("0x6f184027", "cmp dword ptr [esi], 0x40"),
    ("0x6f18402a", "lea eax, [edi*4]"),
    ("0x6f184031", "ja 0x6f184095"),
    # alloc+copy+free 路（#401）
    ("0x6f184033", "push 0"),
    ("0x6f184037", "push 0x6fb7a270"),
    ("0x6f18403d", "call 0x6f120628"),
    ("0x6f184042", "mov dword ptr [esi + 8], eax"),
    ("0x6f184045", "mov dword ptr [esi], edi"),
    ("0x6f184050", "cmovb eax, edi"),
    ("0x6f18406e", "mov eax, dword ptr [eax + ebx]"),
    ("0x6f184071", "mov dword ptr [edx], eax"),
    # 旧堆块释放（#403）
    ("0x6f18407f", "push 0"),
    ("0x6f184089", "call 0x6f1205ce"),
    # 真重分配主路（堆→堆）
    ("0x6f184095", "push 0x10"),
    ("0x6f184099", "push 0x6fb7a270"),
    ("0x6f1840a0", "call 0x6f12062e"),
    # 失败回退转 alloc 路
    ("0x6f1840aa", "jne 0x6f1840cb"),
    ("0x6f1840bb", "jmp 0x6f18403c"),
    # 小容 inline 特例
    ("0x6f1840c0", "lea eax, [esi + 0xc]"),
    ("0x6f1840c3", "cmp ebx, eax"),
    ("0x6f1840c5", "jne 0x6f184042"),
    ("0x6f1840cb", "mov dword ptr [esi], edi"),
    ("0x6f1840d1", "ret 4"),
))
# 孪生对拍：FUN_6f183f40≡FUN_6f184010 体字节恰 8 处差
o1 = va2off(0x6F183F40)
o2 = va2off(0x6F184010)
b1 = data[o1 : o1 + 196]
b2 = data[o2 : o2 + 196]
diffs = [i for i in range(196) if b1[i] != b2[i]]
eq("E1 孪生体字节差处数（2 imm8＋3 对 rel32）", len(diffs), 8)
eq(
    "E1 孪生差偏移",
    ["+%#04x" % i for i in diffs],
    ["+0x10", "+0x19", "+0x2e", "+0x2f", "+0x7a", "+0x7b", "+0x91", "+0x92"],
)
eq(
    "E1 clamp imm8 真差（02 vs 0x40）",
    (b1[0x10], b2[0x10], b1[0x19], b2[0x19]),
    (0x02, 0x40, 0x02, 0x40),
)
# rel32 三对＝站址位移伪差：目标级解码同 thunk（0x6f120628/0x6f12062e/0x6f1205ce）
check("E1 alloc thunk 目标同 0x6f120628", contains(T1, "0x6f18403d: call 0x6f120628"))
check("E1 free thunk 目标同 0x6f1205ce", contains(T1, "0x6f184089: call 0x6f1205ce"))
check("E1 realloc thunk 目标同 0x6f12062e", contains(T1, "0x6f1840a0: call 0x6f12062e"))

# ── E2 FUN_6f1840e0 own-body＝28B 记录数组 set-capacity·深拷贝精化 ──
ins2 = extent_of(0x6F1840E0)
l2 = ins2[-1]
eq("E2 FUN_6f1840e0 extent（R481 复验）", (ins2[0][0], l2[0] + l2[1]), (0x6F1840E0, 0x6F184253))
eq("E2 insns/size", (len(ins2), l2[0] + l2[1] - ins2[0][0]), (130, 371))
eq("E2 tail", l2[2], "ret 4")
T2 = txt(ins2)
seq("E2", T2, (
    ("0x6f1840e5", "mov ebx, dword ptr [ebp + 8]"),
    ("0x6f1840ea", "mov edi, ecx"),
    ("0x6f1840f1", "mov edx, dword ptr [edi + 8]"),
    ("0x6f1840f4", "mov dword ptr [ebp - 4], edx"),
    # 收缩删除环（新计数<usage）
    ("0x6f1840f7", "cmp ebx, dword ptr [edi + 4]"),
    ("0x6f1840fa", "jae 0x6f184138"),
    ("0x6f1840fc", "lea esi, [ebx*8]"),
    ("0x6f184103", "sub esi, ebx"),
    ("0x6f184105", "add esi, 2"),
    ("0x6f184108", "lea esi, [edx + esi*4]"),
    ("0x6f184110", "cmp dword ptr [esi], 2"),
    ("0x6f18411e", "push dword ptr [esi + 8]"),
    ("0x6f184121", "call 0x6f1205ce"),
    ("0x6f18412a", "add esi, 0x1c"),
    ("0x6f184130", "cmp ecx, dword ptr [edi + 4]"),
    # ≤1 特路 / 旧容量门
    ("0x6f184138", "cmp ebx, 1"),
    ("0x6f18413b", "jbe 0x6f18423c"),
    ("0x6f184141", "cmp dword ptr [edi], 1"),
    ("0x6f184144", "ja 0x6f18420b"),
    # inline→堆：alloc 28*ebx（tag 0x6fb817ec）
    ("0x6f18414c", "lea eax, [ebx*8]"),
    ("0x6f184155", "sub eax, ebx"),
    ("0x6f184157", "push 0x6fb817ec"),
    ("0x6f18415c", "shl eax, 2"),
    ("0x6f184160", "call 0x6f120628"),
    ("0x6f184168", "mov dword ptr [edi + 8], eax"),
    ("0x6f18416b", "mov dword ptr [edi], ebx"),
    # 逐记录深拷贝（头 8B 浅拷＋+0x10 区三清＋FUN_6f1844b0 子对象拷贝＋旧子指针 free）
    ("0x6f184189", "lea esi, [ecx + 0x10]"),
    ("0x6f184198", "mov eax, dword ptr [esi - 0x10]"),
    ("0x6f18419b", "mov dword ptr [ecx], eax"),
    ("0x6f18419d", "mov eax, dword ptr [esi - 0xc]"),
    ("0x6f1841a0", "mov dword ptr [ecx + 4], eax"),
    ("0x6f1841a6", "mov dword ptr [ecx], 0"),
    ("0x6f1841b3", "mov dword ptr [ecx + 8], 0"),
    ("0x6f1841ba", "push dword ptr [esi]"),
    ("0x6f1841bc", "push dword ptr [esi - 4]"),
    ("0x6f1841bf", "call 0x6f1844b0"),
    ("0x6f1841c7", "cmp dword ptr [esi - 8], 2"),
    ("0x6f1841d6", "push dword ptr [esi]"),
    ("0x6f1841d8", "call 0x6f1205ce"),
    ("0x6f1841e0", "add esi, 0x1c"),
    # 尾：旧数组≠inline 则 free（tag 0x6fb817ec）
    ("0x6f1841ec", "lea eax, [edi + 0xc]"),
    ("0x6f1841ef", "cmp ecx, eax"),
    ("0x6f1841f1", "je 0x6f184202"),
    ("0x6f1841f7", "push 0x6fb817ec"),
    ("0x6f1841fd", "call 0x6f1205ce"),
    # 堆→堆真重分配主路（tag 0x6fb817ec）
    ("0x6f18420b", "push 0x10"),
    ("0x6f184218", "push 0x6fb817ec"),
    ("0x6f18421d", "shl esi, 2"),
    ("0x6f184222", "call 0x6f12062e"),
    # 失败回退转 alloc 路
    ("0x6f18422c", "jne 0x6f184248"),
    ("0x6f184237", "jmp 0x6f184160"),
    # ≤1 inline 特路
    ("0x6f18423c", "lea eax, [edi + 0xc]"),
    ("0x6f18423f", "cmp dword ptr [edi + 8], eax"),
    ("0x6f184242", "jne 0x6f184165"),
    ("0x6f184248", "mov dword ptr [edi], ebx"),
    ("0x6f184250", "ret 4"),
))
check("E2 FUN_6f1844b0 子对象拷贝站 0x6f1841bf（R481 既档 join 域）", contains(T2, "0x6f1841bf: call 0x6f1844b0"))
eq("E2 FUN_6f184010 caller 恰 11 复验", len(e8_callers(0x6F184010)), 11)
eq(
    "E2 FUN_6f1840e0 caller E8 恰 2（R481 复验）",
    [hex(h) for h in e8_callers(0x6F1840E0)],
    ["0x6f184365", "0x6f18478c"],
)

# ── E3 宿主 FUN_6f184750 extent 补钉＝28B 记录域 set-usage 体 ──
ins3 = extent_of(0x6F184750)
l3 = ins3[-1]
eq("E3 FUN_6f184750 extent 补钉", (ins3[0][0], l3[0] + l3[1]), (0x6F184750, 0x6F184825))
eq("E3 insns/size", (len(ins3), l3[0] + l3[1] - ins3[0][0]), (82, 213))
eq("E3 tail", l3[2], "ret 4")
T3 = txt(ins3)
seq("E3", T3, (
    ("0x6f184755", "mov esi, ecx"),
    ("0x6f184758", "mov edi, dword ptr [ebp + 8]"),
    # grow 块（usage/容量/≤1 门→grain ≤9 版→FUN_6f1840e0 站 0x6f18478c）
    ("0x6f18475b", "mov eax, dword ptr [esi + 4]"),
    ("0x6f18475e", "cmp edi, eax"),
    ("0x6f184760", "jbe 0x6f1847dc"),
    ("0x6f184764", "cmp edi, dword ptr [esi]"),
    ("0x6f184768", "cmp edi, 1"),
    ("0x6f184770", "call 0x6f1828a0"),
    ("0x6f184789", "push ecx"),
    ("0x6f18478c", "call 0x6f1840e0"),
    # 扩展清零环（新记录 [rec+8]/[+0xc]/[+0x10] 三清）
    ("0x6f184791", "mov eax, dword ptr [esi + 4]"),
    ("0x6f18479c", "lea ecx, [eax*8]"),
    ("0x6f1847a5", "sub ecx, eax"),
    ("0x6f1847a7", "shl ecx, 2"),
    ("0x6f1847b7", "mov dword ptr [eax + 8], 0"),
    ("0x6f1847be", "mov dword ptr [eax + 0xc], 0"),
    ("0x6f1847c5", "mov dword ptr [eax + 0x10], 0"),
    ("0x6f1847cc", "add ecx, 0x1c"),
    ("0x6f1847d2", "mov dword ptr [esi + 4], edi"),
    # 收缩释放环（[rec+8]>2→free [rec+0x10]）
    ("0x6f1847dc", "jae 0x6f18481b"),
    ("0x6f1847de", "lea ebx, [edi*8]"),
    ("0x6f1847e7", "sub ebx, edi"),
    ("0x6f1847ec", "shl ebx, 2"),
    ("0x6f1847f3", "cmp dword ptr [eax + ebx + 8], 2"),
    ("0x6f184803", "push dword ptr [eax + ebx + 0x10]"),
    ("0x6f184807", "call 0x6f1205ce"),
    ("0x6f184810", "add ebx, 0x1c"),
    ("0x6f18481b", "mov dword ptr [esi + 4], edi"),
    ("0x6f184822", "ret 4"),
))
eq(
    "E3 FUN_6f184750 caller E8 恰 2",
    [hex(h) for h in e8_callers(0x6F184750)],
    ["0x6f1800ae", "0x6f1837fa"],
)
eq("E3 FUN_6f184750 E9/imm32 恰 0", (len(e9_callers(0x6F184750)), len(imm32_refs(0x6F184750))), (0, 0))

# ── 既档 join（HEAD blob 权威面）──
head_sha = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True).stdout.decode().strip()
e0328h = subprocess.run(["git", "show", f"{head_sha}:docs/evidence/e0328.md"], capture_output=True).stdout.decode("utf-8")
check("J1 e0328 R481 FUN_6f1844b0 子对象拷贝既档", "FUN_6f1844b0" in e0328h)
check("J1 e0328 R481 FUN_6f1840e0 extent 既档", "FUN_6f1840e0" in e0328h)
check("J1 e0328 R483 FUN_6f184650 tag 0x6fb817d0 对合", "0x6fb817d0" in e0328h)
check("J1 e0328 R487 realloc 体裁定既档", "realloc" in e0328h)

# ── 摘要 ──
lines = [
    "E-0328 R492 DOTA-CINEGATE-EV17（R491 沿留②＋③闭合）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f184010 own-body＝[0x6f184010,0x6f1840d4) 196B/76 ret 4（R481 复验）＝FUN_6f183f40 精确同构孪生＝realloc 语义容器 set-capacity 模板 0x40 版（三路同构：alloc+copy+free／Storm 重分配 FUN_6f12062e／失败回退；inline 阈值 2→0x40）＝体字节恰 8 处差 {+0x10/+0x19 clamp imm8 02→0x40·+0x2e/2f/+0x7a/7b/+0x91/92 三对 call rel32 站址位移伪差·thunk 目标同 0x6f120628/0x6f12062e/0x6f1205ce}＝set-capacity 模板双实例（2 版/0x40 版）＝R487「realloc 体」裁定直接推广",
    "E2 FUN_6f1840e0 own-body＝[0x6f1840e0,0x6f184253) 371B/130 ret 4（R481 复验）＝28B 记录数组 set-capacity·三路 realloc 语义同构＋深拷贝精化：收缩删除环（新计数<usage→[rec+8]>2→free [rec+0x10]·tag 0x6fb7a270）；inline→堆＝alloc 28*ebx（tag 0x6fb817ec 新钉·与 R483 FUN_6f184650 0x6fb817d0 对合）＋逐记录深拷贝（头 8B 浅拷＋rec+0x10 区 20B 清零＋push [esi-4]; push [esi]; call FUN_6f1844b0（R481 子对象拷贝既档）＋旧子指针 free）；堆→堆＝Storm 重分配（tag 0x6fb817ec）失败回退转 alloc 路；≤1 inline 特路＝R481「扩容原语 B」记法精化＝desc 族 28B 记录域专用深拷贝 set-capacity＝caller E8 恰 2 {0x6f184365/0x6f18478c} 复验",
    "E3 宿主 FUN_6f184750 extent 补钉＝[0x6f184750,0x6f184825) 213B/82 ret 4＝28B 记录域 set-usage 体（resize-to-absolute·子对象生命周期管理）：grow 块（≤1 门→grain FUN_6f1828a0≤9 版站 0x6f184770→取整环→FUN_6f1840e0 站 0x6f18478c＝R483「FUN_6f1840e0↔FUN_6f1828a0 仅 grow 0x6f184330」第三站补钉·0x6f184330 非唯一 grow 站＝R483 记法勘正候选）；扩展清零环（新记录三清）；收缩释放环（同 E2 同构）→usage 写回＝caller E8 恰 2 {0x6f1800ae/0x6f1837fa}·E9 0·imm32 0（两站宿主域 own-body 沿留）＝R489 沿留③闭合",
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
