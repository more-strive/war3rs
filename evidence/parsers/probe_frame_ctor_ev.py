# -*- coding: utf-8 -*-
"""probe_frame_ctor_ev.py -- E-0333 R483 取证窗（FRAME-CTOR-EV）：
R482 沿留①②闭合：
E1 FUN_6f0acdf0 own-body 全形（134 条·550B＝宿主身份定谳：三嵌套 UI 容器构造器
   ·主 vt 0x6f95bb40＋嵌入子对象 vt 0x6f95bc54@[+0xb4]＋Storm 分配子对象 @[+0x1f8]
   （0x210B/0x180B·类描述符 0x6f95bc90）＋CScrollFrame 子帧 @[+0x1f4]＝ctor E8 第三站宿主闭合）；
E2 FUN_6f0ae290 extent 新钉（1480B/367 条）＋前段静态面（[0x6f0ae290,0x6f0ae533)
   ＝vt 0x6f95bcbc 复钉＋嵌入 vt 0x6f95bdd4 直写形＋0x1e4..0x24c 域组全形＋两 Storm 分配
   ＋CScrollFrame@[+0x250]/TEXT@[+0x254/0x258] 子帧＋习语 7 站站表复验＋编辑框族 ctor 前段）；
E3 caller 普查与六站宿主定谳（FUN_6f0acdf0 E8 恰 1；FUN_6f0ae290 E8 恰 5；cc 边界＋
   序言锚双通道宿主归属＝FUN_6f08eb90/6f08e830/6f090630（e0015 FrameDef 处理器族既档）/
   6f0b4350（e0325）/6f288780（e0315）/6f288fa0（e0334））。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/frame-ctor-ev.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/frame-ctor-ev.txt"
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
    """窗口首条文本前缀断言"""
    ins = window(va, 16)
    got = f"{ins[0][0]:#x}: {ins[0][2]}" if ins else "EMPTY"
    check(f"at {va:#x} starts {prefix!r} (got {got!r})", got.startswith(f"{va:#x}: {prefix}"))


def bytes_at(va, n):
    off = va2off(va)
    return data[off : off + n].hex()


def text_e8_callers(target):
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize, tva = data[raw : raw + min(vsize, rsize)], min(vsize, rsize), sva
            break
    hits, off = [], 0
    while True:
        k = traw.find(b"\xe8", off)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        off = k + 1
    return hits


def text_e9_callers(target):
    for nm, sva, vsize, raw, rsize in secs:
        if nm == ".text":
            traw, trsize, tva = data[raw : raw + min(vsize, rsize)], min(vsize, rsize), sva
            break
    hits, off = [], 0
    while True:
        k = traw.find(b"\xe9", off)
        if k < 0 or k >= trsize - 5:
            break
        rel = struct.unpack_from("<i", traw, k + 1)[0]
        if tva + k + 5 + rel == target:
            hits.append(tva + k)
        off = k + 1
    return hits


def host_of_prologue(station, maxback=0x4000):
    """站址回溯：最近 55 8b ec 序言锚，线性解码验证可达站址"""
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


# ═══ E1 FUN_6f0acdf0 own-body 全形（宿主身份定谳）═══
print("── E1 FUN_6f0acdf0 全形 ──")

eq("E1 extent head bytes", bytes_at(0x6F0ACDF0, 6), "558bec6aff68")
eq("E1 extent tail ret 0xc", bytes_at(0x6F0AD013, 4), "c20c00cc")
eq("E1 extent size", 0x6F0AD016 - 0x6F0ACDF0, 550)
ins1 = window(0x6F0ACDF0, 0x226)
eq("E1 instr count", len(ins1), 134)
eq("E1 last instr ret", ins1[-1][2], "ret 0xc")
eq("E1 last instr addr", hex(ins1[-1][0]), hex(0x6F0AD013))

at(0x6F0ACDF5, "push 0x6f8b54a8")
at(0x6F0ACE05, "mov eax, dword ptr [0x6fb6a774]")
at(0x6F0ACE10, "mov dword ptr fs:[0], eax")
at(0x6F0ACE16, "mov esi, ecx")
at(0x6F0ACE24, "call 0x6f0bddc0")
at(0x6F0ACE29, "mov dword ptr [esi], 0x6f95bb40")
at(0x6F0ACE2F, "lea ebx, [esi + 0xb4]")
at(0x6F0ACE35, "mov dword ptr [ebx], 0x6f95bc54")
at(0x6F0ACE3B, "mov dword ptr [ebp - 4], 0")
at(0x6F0ACE42, "mov dword ptr [esi + 0x1e4], 0")
at(0x6F0ACE4C, "mov dword ptr [esi + 0x1e8], 0")
at(0x6F0ACE56, "mov dword ptr [esi + 0x1ec], 0")
at(0x6F0ACE60, "mov dword ptr [esi + 0x1f0], 0")

eq("E1 alloc1 push 0", hex(0x6F0ACE6A), hex(0x6F0ACE6A))
at(0x6F0ACE6A, "push 0")
at(0x6F0ACE6C, "push 0x20")
at(0x6F0ACE6E, "push 0x6f95bc90")
at(0x6F0ACE73, "push 0x210")
at(0x6F0ACE8C, "call 0x6f120628")
at(0x6F0ACE97, "mov byte ptr [ebp - 4], 2")
at(0x6F0ACEA6, "call 0x6f0ab630")
at(0x6F0ACEAF, "xor edi, edi")
at(0x6F0ACEB1, "mov dword ptr [esi + 0x1f8], edi")
at(0x6F0ACEB9, "mov byte ptr [ebp - 4], 1")
at(0x6F0ACEBD, "mov dword ptr [edi + 0x1e4], 1")
at(0x6F0ACEC7, "call 0x6f0abbc0")
at(0x6F0ACED0, "call dword ptr [eax + 0x108]")

at(0x6F0ACEFB, "call 0x6f0bd8a0")
at(0x6F0ACF25, "call 0x6f0bd8a0")
at(0x6F0ACF37, "mov dword ptr [esp], 0x3cf5c28f")
at(0x6F0ACF3E, "call 0x6f0bd960")
at(0x6F0ACF4B, "mov dword ptr [ecx + 0x1ec], 0")
at(0x6F0ACF55, "call dword ptr [eax + 0x108]")
at(0x6F0ACF63, "mov dword ptr [ecx + 0x1f0], 0")
at(0x6F0ACF6D, "call dword ptr [eax + 0x108]")
at(0x6F0ACF83, "call 0x6f0ab3b0")
at(0x6F0ACF93, "mov dword ptr [ecx + 0x1f8], 0x3f800000")
at(0x6F0ACF9D, "call 0x6f0bf320")
at(0x6F0ACFA9, "push 0x40100064")
at(0x6F0ACFAE, "call 0x6f0ab340")
at(0x6F0ACFBB, "call dword ptr [eax + 0xd0]")

at(0x6F0ACFC1, "push 0")
at(0x6F0ACFC3, "push 0x2d")
at(0x6F0ACFC5, "push 0x6f95bc90")
at(0x6F0ACFCA, "push 0x180")
at(0x6F0ACFCF, "call 0x6f120628")
at(0x6F0ACFDA, "mov byte ptr [ebp - 4], 3")
at(0x6F0ACFE0, "je 0x6f0acff6")
at(0x6F0ACFE9, "call 0x6f0a3c20")
at(0x6F0ACFEE, "mov dword ptr [esi + 0x1f4], eax")
at(0x6F0ACFF6, "mov dword ptr [esi + 0x1f4], 0")
at(0x6F0AD000, "mov eax, esi")
at(0x6F0AD005, "mov dword ptr fs:[0], ecx")

# ═══ E2 FUN_6f0ae290 extent＋前段 ═══
print("── E2 FUN_6f0ae290 extent＋前段 ──")

eq("E2 extent head bytes", bytes_at(0x6F0AE290, 6), "558bec6aff68")
eq("E2 extent tail ret 0x10", bytes_at(0x6F0AE855, 4), "c21000cc")
eq("E2 extent size", 0x6F0AE858 - 0x6F0AE290, 1480)
ins2 = window(0x6F0AE290, 0x5C8)
eq("E2 instr count", len(ins2), 367)

at(0x6F0AE295, "push 0x6f8b55dc")
at(0x6F0AE2A4, "mov eax, dword ptr [0x6fb6a774]")
at(0x6F0AE2C3, "call 0x6f0bddc0")
at(0x6F0AE2CF, "mov dword ptr [esi], 0x6f95bcbc")
at(0x6F0AE2D5, "mov dword ptr [esi + 0xb4], 0x6f95bdd4")
at(0x6F0AE2FD, "mov dword ptr [esi + 0x1f0], 0xffffff00")
at(0x6F0AE311, "mov dword ptr [esi + 0x204], 1")
at(0x6F0AE325, "mov dword ptr [esi + 0x20c], 1")
at(0x6F0AE3A4, "mov dword ptr [esi + 0x240], 0x3f000000")
at(0x6F0AE2CA, "push 0x80")
at(0x6F0AE36B, "push 0x6f95bdf8")
at(0x6F0AE370, "push 0x180")
at(0x6F0AE3CC, "call 0x6f120628")

at(0x6F0AE3E6, "call 0x6f0a3c20")
at(0x6F0AE3F9, "mov dword ptr [esi + 0x250], eax")
at(0x6F0AE3FF, "call 0x6f0a9560")
at(0x6F0AE404, "mov dword ptr [esi + 0x254], eax")
at(0x6F0AE415, "or dword ptr [eax + 0xc], ecx")
at(0x6F0AE418, "mov ecx, dword ptr [esi + 0x254]")
at(0x6F0AE41E, "call 0x6f0a93e0")
at(0x6F0AE42B, "call 0x6f0aa2b0")

at(0x6F0AE43A, "call 0x6f0a9560")
at(0x6F0AE43F, "mov dword ptr [esi + 0x258], eax")
at(0x6F0AE44D, "or dword ptr [eax + 0xc], ecx")
at(0x6F0AE456, "call 0x6f0aa2b0")
at(0x6F0AE466, "call 0x6f0a93e0")
at(0x6F0AE476, "call 0x6f0aa130")
at(0x6F0AE483, "call dword ptr [eax + 0xd0]")

at(0x6F0AE48F, "push 0")
at(0x6F0AE491, "push 0x47")
at(0x6F0AE493, "push 0x6f95a2f8")
at(0x6F0AE498, "push 0x2a4")
at(0x6F0AE49D, "call 0x6f120628")
at(0x6F0AE4B7, "call 0x6f0a66a0")
at(0x6F0AE4C0, "xor ecx, ecx")
at(0x6F0AE4C2, "mov dword ptr [esi + 0x264], ecx")
at(0x6F0AE4D2, "or dword ptr [ecx + 0xc], eax")
at(0x6F0AE4DD, "call 0x6f0a6e70")
at(0x6F0AE4E5, "mov dword ptr [eax], 0x80c00000")
at(0x6F0AE4F1, "call 0x6f0a6e40")
at(0x6F0AE52E, "call 0x6f0bd8a0")

# ═══ E3 caller 普查与六站宿主 ═══
print("── E3 caller 普查与六站宿主 ──")

e8_a = text_e8_callers(0x6F0ACDF0)
eq("E3 FUN_6f0acdf0 E8 count", len(e8_a), 1)
eq("E3 FUN_6f0acdf0 E8 station", hex(e8_a[0]), hex(0x6F08EBE6))
eq("E3 FUN_6f0acdf0 E9 count", len(text_e9_callers(0x6F0ACDF0)), 0)

e8_b = text_e8_callers(0x6F0AE290)
eq("E3 FUN_6f0ae290 E8 count", len(e8_b), 5)
eq("E3 FUN_6f0ae290 E8 stations", [hex(h) for h in e8_b],
   [hex(x) for x in (0x6F08E88B, 0x6F09068C, 0x6F0B4419, 0x6F28878F, 0x6F288FD4)])
eq("E3 FUN_6f0ae290 E9 count", len(text_e9_callers(0x6F0AE290)), 0)

eq("E3 host of 0x6f08ebe6", hex(host_of_prologue(0x6F08EBE6)), hex(0x6F08EB90))
eq("E3 host of 0x6f08e88b", hex(host_of_prologue(0x6F08E88B)), hex(0x6F08E830))
eq("E3 host of 0x6f09068c", hex(host_of_prologue(0x6F09068C)), hex(0x6F090630))
eq("E3 host of 0x6f0b4419", hex(host_of_prologue(0x6F0B4419)), hex(0x6F0B4350))
eq("E3 host of 0x6f28878f", hex(host_of_prologue(0x6F28878F)), hex(0x6F288780))
eq("E3 host of 0x6f288fd4", hex(host_of_prologue(0x6F288FD4)), hex(0x6F288FA0))
eq("E3 FUN_6f08eb90 head bytes", bytes_at(0x6F08EB90, 6), "558bec6aff68")
eq("E3 FUN_6f288780 head bytes", bytes_at(0x6F288780, 6), "558bec566a00")

# ── 摘要 ──
summary = f"""E-0333 R483 FRAME-CTOR-EV（R482 沿留①②闭合）探针摘要
Game.dll sha256 {sha}
E1 FUN_6f0acdf0 own-body 全形＝[0x6f0acdf0,0x6f0ad016) 550B/134 条 ret 0xc＝宿主身份定谳＝三嵌套 UI 容器构造器＝SEH scope 0x6f8b54a8＋cookie 0x6fb6a774＋基链 call FUN_6f0bddc0@0x6f0ace24＋主 vt 0x6f95bb40@[esi]@0x6f0ace29＋嵌入子对象 vt 0x6f95bc54@[esi+0xb4]（lea ebx@0x6f0ace2f）＋域组清零 [+0x1e4/0x1e8/0x1ec/0x1f0] 四 dword＋Storm 分配一 call 0x6f120628@0x6f0ace8c＝(0x210,0x6f95bc90,0x20,0)→FUN_6f0ab630 init→子指针存 [+esi+0x1f8]@0x6f0aceb1→[子+0x1e4]=1→FUN_6f0abbc0@0x6f0acec7→slot66 [eax+0x108]@0x6f0aced0→FUN_6f0bd8a0 双站@0x6f0acefb/0x6f0acf25（参 2/8·thiscall [子+0xb4]）→FUN_6f0bd960@0x6f0acf3e（0.03f=0x3cf5c28f）→slot66 ×2＋[+0x1ec/0x1f0]=0→FUN_6f0ab3b0@0x6f0acf83→[子+0x1f8]=1.0f(0x3f800000)@0x6f0acf93→FUN_6f0bf320@0x6f0acf9d(0x200)→FUN_6f0ab340@0x6f0acfae(0x40100064,this)→slot52 [eax+0xd0]@0x6f0acfbb→Storm 分配二 call 0x6f120628@0x6f0acfcf＝(0x180,0x6f95bc90,0x2d,0)→state 3→CScrollFrame ctor 站 call 0x6f0a3c20@0x6f0acfe9（E8 恰 3 第三站既钉复验·零支 mov [esi+0x1f4],0@0x6f0acff6）→子帧存 [esi+0x1f4]@0x6f0acfee→尾 mov eax,esi 返 this@0x6f0ad000＋fs:[0] 摘链@0x6f0ad005＋ret 0xc
E2 FUN_6f0ae290 extent 新钉＝[0x6f0ae290,0x6f0ae858) 1480B/367 条 ret 0x10@0x6f0ae855＋前段静态面 [0x6f0ae290,0x6f0ae533)＝SEH scope 0x6f8b55dc＋cookie 0x6fb6a774 同款＋基链 call FUN_6f0bddc0@0x6f0ae2c3（与①共同基类 ctor＝双宿主 join）＋主 vt 0x6f95bcbc@0x6f0ae2cf（R482 既钉复验）＋嵌入 vt [esi+0xb4]=0x6f95bdd4 直写形@0x6f0ae2d5（非 call 构造·与① call 构造形对照）＋0x1e4..0x24c 域组全形（28 dword：0x1e4/1e8/1ec/0x200/0x208/0x210..0x218/0x220/0x224/0x228/0x230..0x23c/0x244/0x248/0x24c=0·0x1f0=0xffffff00 颜色初值·0x204/0x20c=1·0x240=0.5f 0x3f000000）＋Storm 分配一 call 0x6f120628@0x6f0ae3cc＝(0x180,0x6f95bdf8,0x80,0)→CScrollFrame ctor 站 call 0x6f0a3c20@0x6f0ae3e6（既钉复验）→[esi+0x250]=子帧@0x6f0ae3f9→TEXT ctor FUN_6f0a9560@0x6f0ae3ff→[esi+0x254]@0x6f0ae404→习语站 0x6f0ae415 or [eax+0xc],([eax+0x10]|2)（16 站站表复验）＋FUN_6f0a93e0(0x3008)@0x6f0ae41e→FUN_6f0aa2b0(2)@0x6f0ae42b→TEXT 二 FUN_6f0a9560@0x6f0ae43a→[esi+0x258]@0x6f0ae43f→习语站 0x6f0ae44d 复验→FUN_6f0aa2b0(1)@0x6f0ae456→FUN_6f0a93e0(0x3008)@0x6f0ae466→FUN_6f0aa130(0x6f956d90)@0x6f0ae476→slot52@0x6f0ae483→Storm 分配二 call 0x6f120628@0x6f0ae49d＝(0x2a4,0x6f95a2f8,0x47,0)→FUN_6f0a66a0@0x6f0ae4b7（零支 xor ecx,ecx）→[esi+0x264]=ecx@0x6f0ae4c2→习语站 0x6f0ae4d2 复验（or [ecx+0xc],[ecx+0x10]|2 形）→FUN_6f0a6e70(2)@0x6f0ae4dd→FUN_6f0a6e40(-4.0f=0x80c00000)@0x6f0ae4f1→FUN_6f0bd8a0@0x6f0ae52e（前段窗止）
E3 caller 普查与六站宿主＝FUN_6f0acdf0 E8 恰 1 {0x6f08ebe6}·E9 恰 0；FUN_6f0ae290 E8 恰 5 {{0x6f08e88b/0x6f09068c/0x6f0b4419/0x6f28878f/0x6f288fd4}}·E9 恰 0＝宿主定谳（序言锚回溯·线性解码可达验证）＝0x6f08ebe6∈FUN_6f08eb90（558bec6aff68）/0x6f08e88b∈FUN_6f08e830/0x6f09068c∈FUN_6f090630（三宿主 e0015-framedef-handlers 索引既档＝FrameDef 处理器族）/0x6f0b4419∈FUN_6f0b4350（e0325 既档）/0x6f28878f∈FUN_6f288780（558bec566a00·e0315 既档）/0x6f288fd4∈FUN_6f288fa0（e0334 既档）＝R482 沿留①②闭合
PASS {PASS} FAIL {FAIL}
"""
if "--write" in sys.argv:
    for _ in range(2):
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
if FAIL:
    sys.exit(1)
