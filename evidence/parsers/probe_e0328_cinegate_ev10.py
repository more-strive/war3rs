# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev10.py -- E-0328 R481 取证窗（DOTA-CINEGATE-EV10）：
R480 沿留③FUN_6f1828a0 caller 另一站 0x6f18434d 宿主域（FUN_6f184330 own-body＋
同胞 FUN_6f1842f0＝reserve/expand 双宿主对·死码候选三通道零引用）＋
④R477 沿留①余四 callee extent 补钉（FUN_6f183f40/FUN_6f1816a0/FUN_6f1a2300/FUN_6f184260）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev10.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev10.txt"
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


def disasm_func(va, maxb=1024):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[off + it.address - va + it.size : off + it.address - va + it.size + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def extent_of(va, maxb=1024):
    ins = disasm_func(va, maxb)
    last = ins[-1]
    return ins, (va, last[0] + last[1])


def contains(ins, station):
    if ins and isinstance(ins[0], str):
        return any(t.startswith(station) for t in ins)
    return any(f"{a:#x}: {t}".startswith(station) for a, sz, t in ins)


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
    pat = struct.pack("<I", target)
    hits = []
    for _, sva, vsize, raw, rsize in secs:
        blob = data[raw : raw + min(rsize, vsize)]
        k = 0
        while True:
            k = blob.find(pat, k)
            if k < 0:
                break
            hits.append(sva + k)
            k += 1
    return hits


# ── E1 FUN_6f184330 own-body（0x6f18434d 站宿主·reserve/expand 包装体 pow2≤9 版）──
ins1, (lo1, hi1) = extent_of(0x6F184330)
eq("E1 extent", (lo1, hi1), (0x6F184330, 0x6F184370))
eq("E1 insns", len(ins1), 30)
eq("E1 size", hi1 - lo1, 64)
eq("E1 tail", ins1[-1][2], "ret 8")
txt1 = [f"{a:#x}: {t}" for a, sz, t in ins1]
check("E1 容量门 cmp esi,[edi]+jbe 早退", contains(txt1, "0x6f18433d: cmp esi, dword ptr [edi]") and contains(txt1, "0x6f18433f: jbe 0x6f18436a"))
check("E1 对齐旗门 cmp [ebp+0xc],0", contains(txt1, "0x6f184341: cmp dword ptr [ebp + 0xc], 0"))
check("E1 ≤1 钳位门 cmp esi,1", contains(txt1, "0x6f184347: cmp esi, 1"))
check("E1 call 6f1828a0 站（R480 复钉）", contains(txt1, "0x6f18434d: call 0x6f1828a0"))
check("E1 div/取整环（test edx; sub ecx,edx; add esi,ecx）", contains(txt1, "0x6f184358: div ecx") and contains(txt1, "0x6f18435e: sub ecx, edx") and contains(txt1, "0x6f184360: add esi, ecx"))
check("E1 call 6f1840e0 扩容原语 B 站", contains(txt1, "0x6f184365: call 0x6f1840e0"))
eq("E1 callers E8 恰 0（死码候选）", len(e8_callers(0x6F184330)), 0)
eq("E1 callers E9 恰 0", len(e9_callers(0x6F184330)), 0)
eq("E1 imm32 引用恰 0（三通道静态零引用·运行期间接面 unknown）", imm32_refs(0x6F184330), [])

# ── E2 FUN_6f1842f0 own-body（同胞·0x40 域版包装体）──
ins2, (lo2, hi2) = extent_of(0x6F1842F0)
eq("E2 extent", (lo2, hi2), (0x6F1842F0, 0x6F184330))
eq("E2 insns", len(ins2), 30)
eq("E2 size", hi2 - lo2, 64)
eq("E2 tail", ins2[-1][2], "ret 8")
txt2 = [f"{a:#x}: {t}" for a, sz, t in ins2]
check("E2 对齐旗门 cmp [ebp+0xc],0", contains(txt2, "0x6f184301: cmp dword ptr [ebp + 0xc], 0"))
check("E2 ≤0x40 钳位门", contains(txt2, "0x6f184307: cmp esi, 0x40"))
check("E2 call 6f182860 站（pow2 0x40 版）", contains(txt2, "0x6f18430d: call 0x6f182860"))
check("E2 call 6f184010 扩容原语 A 站", contains(txt2, "0x6f184325: call 0x6f184010"))
eq("E2 callers E8 恰 0（死码候选）", len(e8_callers(0x6F1842F0)), 0)
eq("E2 callers E9 恰 0", len(e9_callers(0x6F1842F0)), 0)
eq("E2 imm32 引用恰 0", imm32_refs(0x6F1842F0), [])

# ── E3 FUN_6f182860 own-body＝pow2 族 CMP 0x40 版（三实例族闭合）──
ins3, (lo3, hi3) = extent_of(0x6F182860)
eq("E3 extent", (lo3, hi3), (0x6F182860, 0x6F182892))
eq("E3 insns", len(ins3), 20)
eq("E3 size", hi3 - lo3, 50)
eq("E3 tail", ins3[-1][2], "ret 4")
txt3 = [f"{a:#x}: {t}" for a, sz, t in ins3]
check("E3 ≥0x40 钳位门", contains(txt3, "0x6f182866: cmp eax, 0x40") and contains(txt3, "0x6f182869: jae 0x6f182889"))
check("E3 pow2 收敛环同构", contains(txt3, "0x6f18286b: lea ecx, [eax - 1]") and contains(txt3, "0x6f18286e: and ecx, eax") and contains(txt3, "0x6f182874: lea ecx, [eax - 1]"))
check("E3 cmovb 下钳 1", contains(txt3, "0x6f182882: cmovb eax, ecx"))
check("E3 ≥0x40 支 mov eax,0x40", contains(txt3, "0x6f182889: mov eax, 0x40"))
eq("E3 callers E8 恰 6", [hex(h) for h in e8_callers(0x6F182860)], ["0x6f18204a", "0x6f182f69", "0x6f183149", "0x6f18430d", "0x6f18471e", "0x6f1a24bc"])

# ── E4 扩容原语 A/B extent（新 callee 补钉）──
insA, (loA, hiA) = extent_of(0x6F184010)
eq("E4a FUN_6f184010 extent", (loA, hiA), (0x6F184010, 0x6F1840D4))
eq("E4a insns/size", (len(insA), hiA - loA), (76, 196))
eq("E4a tail", insA[-1][2], "ret 4")
eq("E4a callers E8 恰 11 含 0x6f184325", len(e8_callers(0x6F184010)), 11)
check("E4a FUN_6f1842f0 站 0x6f184325 在列", 0x6F184325 in e8_callers(0x6F184010))
insB, (loB, hiB) = extent_of(0x6F1840E0)
eq("E4b FUN_6f1840e0 extent", (loB, hiB), (0x6F1840E0, 0x6F184253))
eq("E4b insns/size", (len(insB), hiB - loB), (130, 371))
eq("E4b tail", insB[-1][2], "ret 4")
eq("E4b callers E8 恰 2 {0x6f184365,0x6f18478c}", [hex(h) for h in e8_callers(0x6F1840E0)], ["0x6f184365", "0x6f18478c"])

# ── E5a FUN_6f183f40 own-body extent（realloc 扩容体）──
insF, (loF, hiF) = extent_of(0x6F183F40)
eq("E5a extent", (loF, hiF), (0x6F183F40, 0x6F184004))
eq("E5a insns/size", (len(insF), hiF - loF), (76, 196))
eq("E5a tail", insF[-1][2], "ret 4")
txtF = [f"{a:#x}: {t}" for a, sz, t in insF]
check("E5a ≤2 门 cmp edi,2", contains(txtF, "0x6f183f4e: cmp edi, 2"))
check("E5a lea eax,[edi*4]（4 字节/元素）", contains(txtF, "0x6f183f5a: lea eax, [edi*4]"))
check("E5a push 0x6fb7a270", contains(txtF, "0x6f183f67: push 0x6fb7a270"))
check("E5a call 0x6f120628（Storm 堆族）", contains(txtF, "0x6f183f6d: call 0x6f120628"))
check("E5a [esi+8]=eax/[esi]=edi（数组/容量域写）", contains(txtF, "0x6f183f72: mov dword ptr [esi + 8], eax") and contains(txtF, "0x6f183f75: mov dword ptr [esi], edi"))
cf = e8_callers(0x6F183F40)
eq("E5a callers E8 恰 10", len(cf), 10)
check("E5a FUN_6f186590 域站 0x6f1866ed 在列", 0x6F1866ED in cf)
check("E5a FUN_6f1a2300 域站 0x6f1a23db 在列（扫描体复用 realloc）", 0x6F1A23DB in cf)

# ── E5b FUN_6f1816a0 own-body extent（记录拷贝构造体）──
insG, (loG, hiG) = extent_of(0x6F1816A0)
eq("E5b extent", (loG, hiG), (0x6F1816A0, 0x6F1816CF))
eq("E5b insns/size", (len(insG), hiG - loG), (20, 47))
eq("E5b tail", insG[-1][2], "ret 4")
txtG = [f"{a:#x}: {t}" for a, sz, t in insG]
check("E5b [edx]→[esi]/[edx+4]→[esi+4] 平拷", contains(txtG, "0x6f1816a9: mov eax, dword ptr [edx]") and contains(txtG, "0x6f1816ab: mov dword ptr [esi], eax") and contains(txtG, "0x6f1816b6: mov dword ptr [esi + 4], eax"))
check("E5b 自指守卫 cmp esi+8,edx+8/je", contains(txtG, "0x6f1816b9: cmp ecx, edx") and contains(txtG, "0x6f1816bb: je 0x6f1816c8"))
check("E5b call 0x6f1844b0 子对象拷贝站", contains(txtG, "0x6f1816c3: call 0x6f1844b0"))
check("E5b 返 this mov eax,esi", contains(txtG, "0x6f1816c8: mov eax, esi"))
cg = e8_callers(0x6F1816A0)
eq("E5b callers E8 恰 2", [hex(h) for h in cg], ["0x6f1867b3", "0x6f1869cc"])

# ── E5c FUN_6f1a2300 own-body extent（极值 weight 扫描体·e0306 事实⑳既档引用）──
insH, (loH, hiH) = extent_of(0x6F1A2300)
eq("E5c extent", (loH, hiH), (0x6F1A2300, 0x6F1A23F6))
eq("E5c insns/size", (len(insH), hiH - loH), (93, 246))
eq("E5c tail", insH[-1][2], "ret 8")
txtH = [f"{a:#x}: {t}" for a, sz, t in insH]
check("E5c 1.0f 初值 [0x6f950d8c]", contains(txtH, "0x6f1a2323: movss xmm1, dword ptr [0x6f950d8c]"))
check("E5c ×7 stride weight 域 [..+0x18]", contains(txtH, "0x6f1a233e: lea ecx, [eax*8]") and contains(txtH, "0x6f1a2345: sub ecx, eax") and contains(txtH, "0x6f1a2347: movss xmm0, dword ptr [edi + ecx*4 + 0x18]"))
check("E5c comiss 极值选择环", contains(txtH, "0x6f1a2351: comiss xmm1, xmm0") and contains(txtH, "0x6f1a2356: comiss xmm0, xmm1"))
ch = e8_callers(0x6F1A2300)
eq("E5c callers E8 恰 1 {0x6f1866d1∈FUN_6f186590}", [hex(h) for h in ch], ["0x6f1866d1"])

# ── E5d FUN_6f184260 own-body extent（序列栈计数递减原语·e0270 事实⑤既档引用＋DL 余数勘正候选）──
insD, (loD, hiD) = extent_of(0x6F184260)
eq("E5d extent", (loD, hiD), (0x6F184260, 0x6F184281))
eq("E5d insns/size", (len(insD), hiD - loD), (15, 33))
eq("E5d tail", insD[-1][2], "ret ")
txtD = [f"{a:#x}: {t}" for a, sz, t in insD]
check("E5d dec byte ptr [esi]（*ECX--）", contains(txtD, "0x6f184263: dec byte ptr [esi]"))
check("E5d 清零支 mov word ptr [esi+1],0（清 [1]/[2]）", contains(txtD, "0x6f184267: mov word ptr [esi + 1], 0"))
check("E5d 模递减支 movzx [esi+2]/div [esi+8]", contains(txtD, "0x6f18426f: movzx eax, byte ptr [esi + 2]") and contains(txtD, "0x6f184279: div dword ptr [esi + 8]"))
check("E5d 存 DL 余数 mov byte ptr [esi+2],dl（e0270「步进商」勘正候选）", contains(txtD, "0x6f18427c: mov byte ptr [esi + 2], dl"))
cd = e8_callers(0x6F184260)
eq("E5d callers E8 恰 4", [hex(h) for h in cd], ["0x6f18676e", "0x6f1867c0", "0x6f186989", "0x6f1869d9"])
check("E5d FUN_6f186590 域站 0x6f18676e/0x6f1867c0 在列", 0x6F18676E in cd and 0x6F1867C0 in cd)

# ── E6 R477 宿主域 join（FUN_6f186590 extent 复验）──
ins590, (lo590, hi590) = extent_of(0x6F186590, 2048)
eq("E6 FUN_6f186590 extent（R477 既档复验）", (lo590, hi590), (0x6F186590, 0x6F18681C))
eq("E6 insns", len(ins590), 226)
check("E6 四 callee 站全落 6590 域", all(0x6F186590 <= s < 0x6F18681C for s in (0x6F1866D1, 0x6F1866ED, 0x6F1867B3, 0x6F18676E)))

# ── 摘要 ──
lines = [
    "E-0328 R481 DOTA-CINEGATE-EV10（R480 沿留③＋R477 沿留①余四 callee）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 FUN_6f184330 [0x6f184330,0x6f184370) 64B/30 ret 8＝reserve/expand 包装体（pow2≤9 版·esi=usage+delta→[edi] 容量门→对齐旗/≤1 钳→call 6f1828a0（0x6f18434d 站 R480 复钉）→div 向上取整到 pow2 倍数→call 6f1840e0）·E8/E9/imm32 三通道静态零引用＝死码候选（运行期间接面 unknown）",
    "E2 FUN_6f1842f0 [0x6f1842f0,0x6f184330) 64B/30 ret 8＝同胞包装体（0x40 域版·call 6f182860+6f184010）·三通道静态零引用＝死码候选",
    "E3 FUN_6f182860 [0x6f182860,0x6f182892) 50B/20 ret 4＝pow2 族 CMP 0x40 版（下钳 1/上钳 0x40·EV3 增补④对合＝pow2 工具族三实例闭合）·caller E8 恰 6 含 0x6f18430d（E2 站）",
    "E4 扩容原语对＝FUN_6f184010 196B/76 ret 4（caller 恰 11）/FUN_6f1840e0 371B/130 ret 4（caller 恰 2 {0x6f184365,0x6f18478c 第三包装域}）",
    "E5 四 callee extent 补钉＝FUN_6f183f40 196B/76（realloc 体·edi*4 字节/call 0x6f120628/[esi+8] 数组 [esi] 容量域·caller 恰 10 含 6590 域站+1a2300 域站）＋FUN_6f1816a0 47B/20（记录拷贝构造·[edx]→[esi] 平拷/call 6f1844b0/返 this·caller 恰 2）＋FUN_6f1a2300 246B/93 ret 8（极值 weight 扫描体·1.0f 初值 0x6f950d8c/×7 stride +0x18 weight 域·caller 恰 1∈6590·e0306 事实⑳既档引用不重证）＋FUN_6f184260 33B/15 裸 ret（序列栈计数递减·dec [esi]→0 清 [1]/[2] 非零存 DL 余数＝e0270「步进商」称谓勘正候选归 e0270 域窗·caller 恰 4 含 6590 域两站）",
    "E6 FUN_6f186590 [0x6f186590,0x6f18681c) 652B/226（R477 既档复验）＝四 callee 站全落域 join 闭合",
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
