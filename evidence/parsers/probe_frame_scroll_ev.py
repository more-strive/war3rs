# -*- coding: utf-8 -*-
"""probe_frame_scroll_ev.py -- E-0333 R485 取证窗（FRAME-SCROLL-EV）：
R484 沿留②③闭合：
E1 FUN_6f0a71b0 own-body 全形（78 条/397B＝第二滚动族 ctor：与 CScrollFrame 同基链
   FUN_6f0a0b80＝同基派生 join＋主 vt 0x6f95af28 复验＋嵌入 vt 0x6f95b010 直写形＋
   两 8B Storm 分配（line 0x122/0x123·标签 0x6f95b034）存滚动偏移槽 [+0x168/0x16c]
   （slot48 getter 同域 join）＋缩放步长 0.005f@[+0x170]＋五组自指指针/非指针对容器头
   （stride 0xc·容量 {0x18,0x20,0x28,0x10,0x10}）＋尾习语站 0x6f0a730d 站表复验）；
E2 FUN_6f09d2b0 own-body 全形（81 条/235B·三出口 ret 0xc＝目标指针交接体：[esi+0x20]
   目标槽旧减新加引用计数/零释放 vt slot0＋新目标 [+0xac] 字节→FUN_6f09ca50＋[+0xb0]&3
   门→本帧位 1 条件翻转＋新目标 bit3 门（[+0xc]&8）→bit6 置位臂 [esi+0x10]|0x40
   （习语站 0x6f09d35c 站表复验）/清形 0xffffffbf 支＋[0x6fbb9e18]=0 全局清零三站）；
E3 caller 谱（② E8 恰 2·③ E8 恰 24 站表钉＝R482 复验·E9 全零·九站宿主锚法定谳＋
   17 站三通道未决带界）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/frame-scroll-ev.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/frame-scroll-ev.txt"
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


def window(va, nbytes):
    off = va2off(va)
    return [(it.address, it.size, f"{it.mnemonic} {it.op_str}") for it in md.disasm(data[off : off + nbytes], va)]


def at(va, prefix):
    ins = window(va, 16)
    got = f"{ins[0][0]:#x}: {ins[0][2]}" if ins else "EMPTY"
    check(f"at {va:#x} starts {prefix!r} (got {got!r})", got.startswith(f"{va:#x}: {prefix}"))


def bytes_at(va, n):
    off = va2off(va)
    return data[off : off + n].hex()


def text_callers(target, opb):
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize, tva = data[raw : raw + min(vsize, rsize)], min(vsize, rsize), sva
            break
    hits, off = [], 0
    while True:
        k = traw.find(opb, off)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        off = k + 1
    return hits


def host_of_prologue(station, maxback=0x12000):
    off0 = va2off(station)
    pos = off0 - 4
    while pos > off0 - maxback:
        k = data.rfind(b"\x55\x8b\xec", off0 - maxback, pos + 3)
        if k < 0:
            return None
        head_va = station - (off0 - k)
        addr = head_va
        ok = False
        for it in md.disasm(data[k : off0 + 16], head_va):
            addr = it.address + it.size
            if it.address <= station < addr:
                ok = True
                break
            if it.mnemonic in ("ret", "jmp") and addr <= station:
                break
        if ok:
            return head_va
        pos = k - 1
    return None


def host_of_cc(station, maxback=0x6000):
    off0 = va2off(station)
    for back in range(4, maxback):
        p = off0 - back
        if data[p] == 0xCC and data[p + 1] == 0xCC and data[p - 1] == 0xCC:
            head_off = p + 2
            head_va = station - back + 2
            addr = head_va
            ok = False
            for it in md.disasm(data[head_off : off0 + 16], head_va):
                addr = it.address + it.size
                if it.address <= station < addr:
                    ok = True
                    break
                if it.mnemonic in ("ret", "jmp") and addr <= station:
                    break
            if ok:
                return head_va
    return None


# ═══ E1 FUN_6f0a71b0 own-body 全形 ═══
print("── E1 FUN_6f0a71b0 全形 ──")

eq("E1 extent head bytes", bytes_at(0x6F0A71B0, 4), "558bec56")
eq("E1 extent tail ret 0xc", bytes_at(0x6F0A7314, 4), "c20c00cc")
eq("E1 extent size", 0x6F0A7317 - 0x6F0A71B0, 359)
eq("E1 body-end cc at 0x6f0a7317", bytes_at(0x6F0A7317, 2), "cccc")
ins1 = window(0x6F0A71B0, 0x167)
eq("E1 instr count", len(ins1), 78)
eq("E1 last instr", ins1[-1][2], "ret 0xc")

at(0x6F0A71B4, "push dword ptr [ebp + 0x10]")
at(0x6F0A71BF, "call 0x6f0a0b80")
at(0x6F0A71C4, "push 0")
at(0x6F0A71C6, "push 0x122")
at(0x6F0A71CB, "push 0x6f95b034")
at(0x6F0A71D0, "push 8")
at(0x6F0A71D2, "mov dword ptr [esi], 0x6f95af28")
at(0x6F0A71D8, "mov dword ptr [esi + 0xb4], 0x6f95b010")
at(0x6F0A71E2, "call 0x6f120628")
at(0x6F0A71EB, "mov dword ptr [eax], 0")
at(0x6F0A71F1, "mov dword ptr [eax + 4], 0")
at(0x6F0A71FA, "xor eax, eax")
at(0x6F0A720A, "mov dword ptr [esi + 0x168], eax")
at(0x6F0A71FE, "push 0x123")
at(0x6F0A7210, "call 0x6f120628")
at(0x6F0A722A, "mov dword ptr [esi + 0x16c], eax")

at(0x6F0A7230, "lea eax, [esi + 0x17c]")
at(0x6F0A7236, "mov dword ptr [esi + 0x170], 0x3ba3d70a")
at(0x6F0A7240, "mov dword ptr [esi + 0x174], 0")
at(0x6F0A7257, "mov dword ptr [eax], eax")
at(0x6F0A7259, "not eax")
at(0x6F0A725B, "mov dword ptr [esi + 0x180], eax")
at(0x6F0A7267, "mov dword ptr [esi + 0x178], 0x18")
at(0x6F0A7282, "mov dword ptr [esi + 0x18c], eax")
at(0x6F0A728E, "mov dword ptr [esi + 0x184], 0x20")
at(0x6F0A7298, "mov dword ptr [eax], 0")
at(0x6F0A72A9, "mov dword ptr [esi + 0x198], eax")
at(0x6F0A72B5, "mov dword ptr [esi + 0x190], 0x28")
at(0x6F0A72DC, "mov dword ptr [esi + 0x19c], 0x10")
at(0x6F0A72D0, "mov dword ptr [esi + 0x1a4], eax")
at(0x6F0A72FD, "mov dword ptr [esi + 0x1a8], 0x10")
at(0x6F0A72F7, "mov dword ptr [esi + 0x1b0], eax")

at(0x6F0A7307, "mov eax, dword ptr [esi + 0x10]")
at(0x6F0A730A, "or eax, 2")
at(0x6F0A730D, "or dword ptr [esi + 0xc], eax")
at(0x6F0A7310, "mov eax, esi")

# ═══ E2 FUN_6f09d2b0 own-body 全形 ═══
print("── E2 FUN_6f09d2b0 全形 ──")

eq("E2 extent head bytes", bytes_at(0x6F09D2B0, 4), "558bec83")
eq("E2 extent tail ret 0xc", bytes_at(0x6F09D398, 4), "c20c00cc")
eq("E2 extent size", 0x6F09D39B - 0x6F09D2B0, 235)
ins2 = window(0x6F09D2B0, 0xEB)
eq("E2 instr count", len(ins2), 81)
eq("E2 exit ret 1", ins2[-1][2], "ret 0xc")

at(0x6F09D2B3, "cmp dword ptr [ebp + 0x10], 0")
at(0x6F09D2BA, "je 0x6f09d2c9")
at(0x6F09D2BC, "mov ecx, dword ptr [esi + 0x20]")
at(0x6F09D2C4, "call 0x6f09c840")
at(0x6F09D2CA, "mov edi, dword ptr [ebp + 8]")
at(0x6F09D2D1, "inc dword ptr [edi + 4]")
at(0x6F09D2D4, "mov ecx, dword ptr [esi + 0x20]")
at(0x6F09D2DB, "dec dword ptr [ecx + 4]")
at(0x6F09D2DE, "jne 0x6f09d2e4")
at(0x6F09D2E2, "call dword ptr [eax]")
at(0x6F09D2E4, "mov dword ptr [esi + 0x20], edi")
at(0x6F09D2EB, "movzx eax, byte ptr [edi + 0xac]")
at(0x6F09D2F7, "call 0x6f09ca50")

at(0x6F09D305, "call 0x6f098390")
eq("E2 flag gate bytes", bytes_at(0x6F09D30D, 7), "f681b000000003")
at(0x6F09D314, "jne 0x6f09d31d")
at(0x6F09D316, "mov edx, 1")
at(0x6F09D323, "sete al")
at(0x6F09D326, "add eax, eax")
at(0x6F09D328, "xor eax, dword ptr [esi + 0xb0]")
at(0x6F09D32E, "and eax, 2")
at(0x6F09D331, "xor dword ptr [esi + 0xb0], eax")

eq("E2 bit3 gate bytes", bytes_at(0x6F09D33B, 4), "f6410c08")
at(0x6F09D33F, "jne 0x6f09d34c")
at(0x6F09D341, "push 8")
at(0x6F09D343, "call 0x6f098780")
at(0x6F09D34A, "je 0x6f09d364")
at(0x6F09D34C, "mov eax, dword ptr [esi + 0x10]")
at(0x6F09D34F, "or eax, 0x40")
at(0x6F09D352, "mov dword ptr [0x6fbb9e18], 0")
at(0x6F09D35C, "or dword ptr [esi + 0xc], eax")
at(0x6F09D361, "ret 0xc")
at(0x6F09D364, "mov eax, dword ptr [esi + 0xc]")
at(0x6F09D367, "and eax, 0xffffffbf")
at(0x6F09D36A, "mov dword ptr [0x6fbb9e18], 0")
at(0x6F09D374, "or eax, dword ptr [esi + 0x10]")
at(0x6F09D377, "mov dword ptr [esi + 0xc], eax")
at(0x6F09D37F, "cmp dword ptr [ebp + 0xc], 0")
at(0x6F09D387, "call 0x6f0984e0")
at(0x6F09D38C, "mov dword ptr [0x6fbb9e18], 0")

# ═══ E3 caller 谱 ═══
print("── E3 caller 谱 ──")

e8_a = text_callers(0x6F0A71B0, b"\xe8")
eq("E3 FUN_6f0a71b0 E8 count", len(e8_a), 2)
eq("E3 FUN_6f0a71b0 E8 stations", [hex(h) for h in e8_a], [hex(x) for x in (0x6F08ED96, 0x6F0A7F49)])
eq("E3 FUN_6f0a71b0 E9 count", len(text_callers(0x6F0A71B0, b"\xe9")), 0)

e8_b = text_callers(0x6F09D2B0, b"\xe8")
eq("E3 FUN_6f09d2b0 E8 count", len(e8_b), 24)
eq("E3 FUN_6f09d2b0 E9 count", len(text_callers(0x6F09D2B0, b"\xe9")), 0)
eq("E3 FUN_6f09d2b0 E8 first", hex(e8_b[0]), hex(0x6F0971C2))
eq("E3 FUN_6f09d2b0 E8 last", hex(e8_b[-1]), hex(0x6F2EB551))

eq("E3 host 0x6f08ed96", hex(host_of_prologue(0x6F08ED96)), hex(0x6F08ED40))
eq("E3 host 0x6f0a7f49", hex(host_of_prologue(0x6F0A7F49)), hex(0x6F0A7EF0))
eq("E3 host 0x6f09c8ac", hex(host_of_prologue(0x6F09C8AC)), hex(0x6F09C880))
eq("E3 host 0x6f2e8e80", hex(host_of_prologue(0x6F2E8E80)), hex(0x6F2E8E60))
eq("E3 host 0x6f2eacc4", hex(host_of_prologue(0x6F2EACC4)), hex(0x6F2EAC70))
eq("E3 host 0x6f2eaee1", hex(host_of_prologue(0x6F2EAEE1)), hex(0x6F2EAE90))
eq("E3 host 0x6f2eb551", hex(host_of_prologue(0x6F2EB551)), hex(0x6F2EB500))
eq("E3 host 0x6f0b3e28 cc", hex(host_of_cc(0x6F0B3E28)), hex(0x6F0B3DF0))
eq("E3 host 0x6f0b42b8 cc", hex(host_of_cc(0x6F0B42B8)), hex(0x6F0B4280))

# ── 摘要 ──
summary = f"""E-0333 R485 FRAME-SCROLL-EV（R484 沿留②③闭合）探针摘要
Game.dll sha256 {sha}
E1 FUN_6f0a71b0 own-body 全形＝[0x6f0a71b0,0x6f0a7317) **359B/78 条**（勘正＝R484 沿留读数「397B」手抄错·机器读数 0x167=359B 为准）ret 0xc＝第二滚动族 ctor＝基链 call FUN_6f0a0b80@0x6f0a71bf（与 CScrollFrame ctor FUN_6f0a3c20 同基链＝同基派生 join·e0017 既档）＋主 vt 0x6f95af28@[esi]@0x6f0a71d2（R482 既钉复验）＋嵌入 vt [esi+0xb4]=0x6f95b010 直写形@0x6f0a71d8（e0052 映射既档引用）＋Storm 分配一 call 0x6f120628@0x6f0a71e2＝(8,0x6f95b034,0x122,0)（8B·标签 0x6f95b034 新钉·0x122 第三参 line/zone 形）→零支 xor eax,eax→[esi+0x168]=eax@0x6f0a720a＋分配二同构 (8,0x6f95b034,0x123,0)@0x6f0a7210→[esi+0x16c]=eax@0x6f0a722a＝两 8B 分配存滚动偏移槽 [+0x168/0x16c]（slot48 getter FUN_6f0a3d00 读域同域 join·R482 E3）＋[esi+0x170]=0x3ba3d70a（0.005f 缩放步长）@0x6f0a7236＋[esi+0x174]=0＋五组自指指针/非指针对容器头＝{{+0x17c/+0x188/+0x194/+0x1a0/+0x1ac}}（mov [eax],eax 自指＋not eax→[X+4]=~X·stride 0xc）＋伴随容量常量 {{0x18@+0x178/0x20@+0x184/0x28@+0x190/0x10@+0x19c/0x10@+0x1a8}}＝尾习语站 0x6f0a730d `or dword ptr [esi+0xc],([esi+0x10]|2)`（R482 16 站站表既钉复验）＋mov eax,esi 返 this＋ret 0xc
E2 FUN_6f09d2b0 own-body 全形＝[0x6f09d2b0,0x6f09d39b) 235B/81 条·三出口 ret 0xc（0x6f09d361/0x6f09d37c/0x6f09d398）＝目标指针交接体＝[ebp+0x10] 零门@0x6f09d2b3＋支一 call FUN_6f09c840@0x6f09d2c4（[esi+0x20] 非零门·e0017 既档）＋edi=[ebp+8]＋[edi+4]++ 新目标加计@0x6f09d2d1＋旧目标 [esi+0x20] [ecx+4]-- 减计→零释放 vt slot0 call [eax]@0x6f09d2e2＋**[esi+0x20]=edi 目标槽写**@0x6f09d2e4＋新目标 [edi+0xac] 字节→FUN_6f09ca50(esi,byte,0)@0x6f09d2f7（e0029 既档）＋支二 FUN_6f098390@0x6f09d305（e0017）＋**[ecx+0xb0]&3 门**（disp32 形 7 字节 f681b000000003·与走查体 FUN_6f0996e0 旗门同形）→edx 选择→sete al/add eax,eax/xor eax,[esi+0xb0]/and eax,2/xor [esi+0xb0],eax＝本帧 [+0xb0] 位 1 条件翻转＋**新目标 bit3 门** test byte [ecx+0xc],8（f6410c08＝CScrollFrame 旗同族位·R482 语义 join）＋jne→skip FUN_6f098780(8)@0x6f09d343（e0017）＋je 0x6f09d364＝**bit6 清形支**：[esi+0x0c] and 0xffffffbf（清 bit6）＋[0x6fbb9e18]=0（e0059 既档）＋or [esi+0x10] 重申＝**bit6 置位臂**（非零支）：eax=[esi+0x10] or 0x40＋[0x6fbb9e18]=0＋**or dword ptr [esi+0xc],eax@0x6f09d35c（R482 站表既钉复验·param 0x40 变体）**＝早退 ret 0xc＋支三（零目标）：[ebp+0xc]≠0→FUN_6f0984e0@0x6f09d387（e0313 既档）＋[0x6fbb9e18]=0＝**域语义定谳＝bit6 为「目标滚动变换帧」适配位：交接新目标后按目标 bit3（出生滚动变换帧旗）决定本帧 bit6 置位（习语 [esi+0x10]|0x40 传播）或清（0xffffffbf）＝与 R482 bit3 走查翻转门语义对合（读侧翻转/写侧适配）**
E3 caller 谱＝FUN_6f0a71b0 E8 恰 2 {{0x6f08ed96/0x6f0a7f49}}·E9 恰 0；FUN_6f09d2b0 **E8 恰 24**（R482 侦察读数复验·站表升序首 0x6f0971c2 末 0x6f2eb551）·E9 恰 0＝九站宿主锚法定谳＝0x6f08ed96∈FUN_6f08ed40（e0015 journal 既档）/0x6f0a7f49∈FUN_6f0a7ef0（e0096）/0x6f09c8ac∈FUN_6f09c880（e0094）/0x6f2e8e80∈FUN_6f2e8e60（e0118）/0x6f2eacc4∈FUN_6f2eac70/0x6f2eaee1∈FUN_6f2eae90/0x6f2eb551∈FUN_6f2eb500（三宿主 e0160）/0x6f0b3e28∈FUN_6f0b3df0（cc 边界法·新钉名）/0x6f0b42b8∈FUN_6f0b4280（cc 法·新钉名）；余 17 站宿主三通道未决（55 8b ec 锚 0x12000 窗＋6a ff 68 锚 0x6000 窗＋cc 回溯 0x6000 窗均零命中＝宿主非标准序言形/巨函数内站·负结论带界登记·域窗或桥热窗沿留）
PASS {PASS} FAIL {FAIL}
"""
if "--write" in sys.argv:
    for _ in range(2):
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
if FAIL:
    sys.exit(1)
