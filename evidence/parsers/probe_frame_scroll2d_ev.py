# -*- coding: utf-8 -*-
"""probe_frame_scroll2d_ev.py -- E-0333 R497 取证窗（FRAME-SCROLL2D-EV）：
R490 沿留②子集两件批（R484 定谳③ caller 宿主 own-body·深夜拆小批）：
E1 FUN_6f288780 own-body 全形（53B/16 条 ret 4＝派生类包装 ctor 简形：esi=this→
   FUN_6f0ae290(this,[ebp+8],0,0,0) 基类大 ctor 复用站（R490 own-body 全形既档体·
   E8 恰 5 宿主之一本件）→[esi]=0x6f9760f4 主 vt 覆写＋[esi+0xb4]=0x6f97620c 布局
   次 vt 覆写（两 vt 值 e0108 世系既档 join·本刀站级补钉）＋[esi+0x274]=0 新域清零
   ＋ret 4）＋caller E8 恰 1 {0x6f02615f∈FUN_6f026110（新钉宿主名）}·E9 恰 0；
E2 FUN_6f288fa0 own-body 全形（122B/37 条 ret 0xc＝派生类包装 ctor SEH 形：SEH 装设
   （push -1/0x6f8cf3e8/fs:[0]）＋cookie 0x6fb6a774→esi=this→FUN_6f0ae290(this,
   [ebp+8],[ebp+0xc],[ebp+0x10],0) 基类大 ctor 复用站（三栈参透传·R484 定谳③
   0x6f288fd4 既钉复验）→[esi]=0x6f977278/[esi+0xb4]=0x6f977390 vt 对覆写（e0325/
   e0064 既档 join）＋**0x400b006a 事件码新钉**（邻码 0x400b0068 e0169 既档对合）→
   FUN_6f0b01b0(esi,0x400b006a,esi,1) 事件接线（e0166/e0192 既档 callee）→
   [esi+0x274]=0 同域清零→fs:[0] 摘链＋mov eax,esi＋ret 0xc）＋caller E8 恰 3
   {0x6f025e56∈FUN_6f025e00（新钉）/0x6f2a5f0d∈FUN_6f2a5f00（新钉）/
   0x6f37f79f∈FUN_6f37f790（e0334 既档）}·E9 恰 0＝双通道归容一致。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/frame-scroll2d-ev.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/frame-scroll2d-ev.txt"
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


# ═══ E1 FUN_6f288780 own-body 全形 ═══
print("── E1 FUN_6f288780 own-body 全形 ──")

eq("E1 head bytes", bytes_at(0x6F288780, 8), "558bec566a006a00")
eq("E1 extent size", 0x6F2887B5 - 0x6F288780, 53)
ins1 = window(0x6F288780, 0x35)
eq("E1 instr count", len(ins1), 16)
eq("E1 last instr", ins1[-1][2], "ret 4")
eq("E1 body-end cc", bytes_at(0x6F2887B5, 3), "cccccc")

at(0x6F288780, "push ebp")
at(0x6F288781, "mov ebp, esp")
at(0x6F288783, "push esi")
at(0x6F288784, "push 0")
at(0x6F288786, "push 0")
at(0x6F288788, "push 0")
at(0x6F28878A, "push dword ptr [ebp + 8]")
at(0x6F28878D, "mov esi, ecx")
at(0x6F28878F, "call 0x6f0ae290")
at(0x6F288794, "mov dword ptr [esi], 0x6f9760f4")
at(0x6F28879A, "mov eax, esi")
at(0x6F28879C, "mov dword ptr [esi + 0xb4], 0x6f97620c")
at(0x6F2887A6, "mov dword ptr [esi + 0x274], 0")
at(0x6F2887B0, "pop esi")
at(0x6F2887B1, "pop ebp")
at(0x6F2887B2, "ret 4")

e8 = text_callers(0x6F288780, b"\xe8")
e9 = text_callers(0x6F288780, b"\xe9")
eq("E1 E8 caller count", len(e8), 1)
eq("E1 E8 caller", f"{e8[0]:#x}", "0x6f02615f")
eq("E1 E9 caller count", len(e9), 0)

# ═══ E2 FUN_6f288fa0 own-body 全形 ═══
print("── E2 FUN_6f288fa0 own-body 全形 ──")

eq("E2 head bytes", bytes_at(0x6F288FA0, 8), "558bec6aff68e8f3")
eq("E2 extent size", 0x6F28901A - 0x6F288FA0, 122)
ins2 = window(0x6F288FA0, 0x7A)
eq("E2 instr count", len(ins2), 37)
eq("E2 last instr", ins2[-1][2], "ret 0xc")
eq("E2 body-end cc", bytes_at(0x6F28901A, 3), "cccccc")

at(0x6F288FA0, "push ebp")
at(0x6F288FA1, "mov ebp, esp")
at(0x6F288FA3, "push -1")
at(0x6F288FA5, "push 0x6f8cf3e8")
at(0x6F288FAA, "mov eax, dword ptr fs:[0]")
at(0x6F288FB0, "push eax")
at(0x6F288FB1, "push ecx")
at(0x6F288FB2, "push esi")
at(0x6F288FB3, "mov eax, dword ptr [0x6fb6a774]")
at(0x6F288FB8, "xor eax, ebp")
at(0x6F288FBA, "push eax")
at(0x6F288FBB, "lea eax, [ebp - 0xc]")
at(0x6F288FBE, "mov dword ptr fs:[0], eax")
at(0x6F288FC4, "mov esi, ecx")
at(0x6F288FC6, "mov dword ptr [ebp - 0x10], esi")
at(0x6F288FC9, "push 0")
at(0x6F288FCB, "push dword ptr [ebp + 0x10]")
at(0x6F288FCE, "push dword ptr [ebp + 0xc]")
at(0x6F288FD1, "push dword ptr [ebp + 8]")
at(0x6F288FD4, "call 0x6f0ae290")
at(0x6F288FD9, "push 1")
at(0x6F288FDB, "push esi")
at(0x6F288FDC, "push 0x400b006a")
at(0x6F288FE1, "mov ecx, esi")
at(0x6F288FE3, "mov dword ptr [ebp - 4], 0")
at(0x6F288FEA, "mov dword ptr [esi], 0x6f977278")
at(0x6F288FF0, "mov dword ptr [esi + 0xb4], 0x6f977390")
at(0x6F288FFA, "call 0x6f0b01b0")
at(0x6F288FFF, "mov byte ptr [esi + 0x274], 0")
at(0x6F289006, "mov eax, esi")
at(0x6F289008, "mov ecx, dword ptr [ebp - 0xc]")
at(0x6F28900B, "mov dword ptr fs:[0], ecx")
at(0x6F289012, "pop ecx")
at(0x6F289013, "pop esi")
at(0x6F289014, "mov esp, ebp")
at(0x6F289016, "pop ebp")
at(0x6F289017, "ret 0xc")

e8 = text_callers(0x6F288FA0, b"\xe8")
e9 = text_callers(0x6F288FA0, b"\xe9")
eq("E2 E8 caller count", len(e8), 3)
eq(
    "E2 E8 callers",
    [f"{h:#x}" for h in e8],
    ["0x6f025e56", "0x6f2a5f0d", "0x6f37f79f"],
)
eq("E2 E9 caller count", len(e9), 0)

# R484 定谳③既钉复验（两宿主 R490 后段 caller 站）
at(0x6F28878F, "call 0x6f0ae290")
check("E1 host is R484 caller-band host (station 0x6f28878f in FUN_6f0ae290 E8 band)", bytes_at(0x6F28878F, 1) == "e8")
check("E2 host is R484 caller-band host (station 0x6f288fd4 in FUN_6f0ae290 E8 band)", bytes_at(0x6F288FD4, 1) == "e8")

# ═══ 摘要 ═══
summary_head = (
    "probe_frame_scroll2d_ev.py -- E-0333 R497 取证窗（FRAME-SCROLL2D-EV）\n"
    f"R490 沿留②子集两件批＝{PASS} PASS / {FAIL} FAIL\n"
    "\n"
)
summary_body = """E1 FUN_6f288780 own-body 全形＝[0x6f288780,0x6f2887b5) 53B/16 条 ret 4＝派生类包装
  ctor 简形（R484 定谳③宿主 own-body·55 8b ec 56 6a 00 非标序言族）：esi=this→
  三 push 0＋push [ebp+8]→FUN_6f0ae290(this,[ebp+8],0,0,0) 基类大 ctor 复用站
  @0x6f28878f（R490 own-body 全形既档体·R484 caller E8 恰 5 宿主之一·站既钉复验）→
  [esi]=0x6f9760f4 主 vt 覆写@0x6f288794＋mov eax,esi＋[esi+0xb4]=0x6f97620c 布局次
  vt 覆写@0x6f28879c（两 vt 值 e0108 世系既档 join·本刀站级补钉）＋[esi+0x274]=0
  新域清零@0x6f2887a6→pop esi/pop ebp/ret 4＝arg 形 (arg1) thiscall·无 SEH 简形。
  caller E8 恰 1 {0x6f02615f∈FUN_6f026110（新钉宿主名）}·E9 恰 0。
E2 FUN_6f288fa0 own-body 全形＝[0x6f288fa0,0x6f28901a) 122B/37 条 ret 0xc＝派生类
  包装 ctor SEH 形（R484 定谳③宿主 own-body·55 8b ec 6a ff 68 标准序言）：SEH 装设
  （push -1/0x6f8cf3e8 handler/fs:[0] 链）＋cookie 0x6fb6a774 xor 守卫→esi=this→
  [ebp-0x10]=esi（scope 槽）→push 0/[ebp+0x10]/[ebp+0xc]/[ebp+8]→FUN_6f0ae290
  基类大 ctor 复用站@0x6f288fd4（三栈参透传·R484 站既钉复验）→push 1/esi/
  0x400b006a→[ebp-4]=0（scope 消费）→[esi]=0x6f977278＋[esi+0xb4]=0x6f977390
  vt 对覆写@0x6f288fea/0x6f288ff0（e0325/e0064 既档 join）→FUN_6f0b01b0
  (esi,0x400b006a,esi,1) 事件接线@0x6f288ffa（e0166/e0192 既档 callee·
  0x400b006a 事件码新钉·邻码 0x400b0068 e0169 既档对合＝事件码族 +2 步进）→
  byte [esi+0x274]=0 同域清零@0x6f288fff→fs:[0] 摘链＋mov eax,esi 返 this＋ret 0xc
  ＝arg 形 (arg1,arg2,arg3) thiscall。caller E8 恰 3 {0x6f025e56∈FUN_6f025e00（新钉）/
  0x6f2a5f0d∈FUN_6f2a5f00（新钉）/0x6f37f79f∈FUN_6f37f790（e0334 既档）}·E9 恰 0
  ＝双通道归容一致（55 8b ec 锚＋cc 边界法逐站互证）。
两件＝「基类大 ctor FUN_6f0ae290 复用＋派生 vt 对覆写（＋E2 事件接线）」包装构造器
  模板双实例：[esi+0x274] 域同款清零＝族域；E1 无 SEH 简形/E2 SEH＋接线全形＝
  派生需求分档；vt 对四值全既档 join（e0108/e0325/e0064 世系）＝站级补钉。

S0 Game.dll sha256 门 e04d1716…核符。
零桥 capstone＋PE 直读（零 REA job·桥冷）；零 War3.exe 启动/attach 零运行期探针。
"""
summary = summary_head + summary_body
if __name__ == "__main__":
    if "--write" in sys.argv:
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(summary)
        import hashlib as _h
        print(f"summary written: {SUMMARY}")
        print("summary sha256:", _h.sha256(summary.encode("utf-8")).hexdigest())
    print(f"RESULT: {PASS} PASS / {FAIL} FAIL")
    sys.exit(1 if FAIL else 0)
