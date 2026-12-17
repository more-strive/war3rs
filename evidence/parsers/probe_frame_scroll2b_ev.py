# -*- coding: utf-8 -*-
"""probe_frame_scroll2b_ev.py -- E-0333 R494 取证窗（FRAME-SCROLL2B-EV）：
R490 沿留③子集三件批（R490 后段直接消费站·深夜拆小批）：
E1 FUN_6f0b0210 own-body 全形（22B/8 条 ret 4＝颜色 setter 转发壳：mov ecx,[ecx+0x258]
   读主对象颜色子对象→lea eax,[ebp+8]→FUN_6f0aa210(子对象,&arg) 转传（E-0334
   EditCursorColor 位 8 语境既档·「覆写 +0x258」表述精化＝+0x258 为子对象柄读取）＋
   caller E8 恰 2 {0x6f093929∈FUN_6f0937d0（E-0111 CTextFrame APPLY 族既档·新站）/
   0x6f0ae7fe∈FUN_6f0ae290（R490 站复验）}·E9 恰 0；
E2 FUN_6f0a1290 own-body 全形（22B/7 条 ret 4＝E-0061「静默合并器 this+0x124|=+0x128|n」
   逐句吻合站级补钉）＋caller E8 恰 2 {0x6f0ae828∈FUN_6f0ae290（R490 站复验·arg=2）/
   0x6f0bdeaa∈FUN_6f0bddc0（glue 基类 ctor R484 世系既钉·新站）}·E9 恰 0；
E3 FUN_6f0bd750 own-body 全形（109B/34 条 ret 8＝E-0070「锚点对装配」逐句吻合＋精化：
   FUN_6f0bcca0 子件数组激活→FUN_6f0ca670×2（栈 (0,0)·edx=0/8）→[edi+8]/[edi+0x28]
   锚点对→FUN_6f0bd520 id 注册（参 0xf）→[ebp+0xc] 零门→FUN_6f0bd630 条件重排队）
   ＝R490 站 0x6f0ae6eb 复验＋caller E8 恰 139 站带界登记（通用装配原语全域铺用·
   首 0x6f095b79 末 0x6f3c354b·139 站宿主谱不逐站归容＝沿留另窗）·E9 恰 0；
E4 销案与侦察＝FUN_6f0b0a70 own-body 销案（E-0334 CEditBox::slot66 真体域
   [0x6f0b0a70,0x6f0b0fb6) 363 条全式既档＝引用不重证）＋FUN_6f0b0450 extent 侦察
   （[0x6f0b0450,0x6f0b04c7) 119B/43 条 ret 8）＋FUN_6f0ae8e0 extent 侦察
   （[0x6f0ae8e0,0x6f0aeb28) 584B/149 条 ret 4）＝两件沿留另批。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/frame-scroll2b-ev.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/frame-scroll2b-ev.txt"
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


# ═══ E1 FUN_6f0b0210 own-body 全形 ═══
print("── E1 FUN_6f0b0210 own-body 全形 ──")

eq("E1 head bytes", bytes_at(0x6F0B0210, 8), "558bec8b89580200")
eq("E1 extent size", 0x6F0B0226 - 0x6F0B0210, 22)
ins1 = window(0x6F0B0210, 0x16)
eq("E1 instr count", len(ins1), 8)
eq("E1 last instr", ins1[-1][2], "ret 4")
eq("E1 body-end cc", bytes_at(0x6F0B0226, 4), "cccccccc")

at(0x6F0B0210, "push ebp")
at(0x6F0B0211, "mov ebp, esp")
at(0x6F0B0213, "mov ecx, dword ptr [ecx + 0x258]")
at(0x6F0B0219, "lea eax, [ebp + 8]")
at(0x6F0B021C, "push eax")
at(0x6F0B021D, "call 0x6f0aa210")
at(0x6F0B0222, "pop ebp")
at(0x6F0B0223, "ret 4")

e8 = text_callers(0x6F0B0210, b"\xe8")
e9 = text_callers(0x6F0B0210, b"\xe9")
eq("E1 E8 caller count", len(e8), 2)
eq("E1 E8 callers", [f"{h:#x}" for h in e8], ["0x6f093929", "0x6f0ae7fe"])
eq("E1 E9 caller count", len(e9), 0)
at(0x6F0AE7FE, "call 0x6f0b0210")  # R490 站复验

# ═══ E2 FUN_6f0a1290 own-body 全形 ═══
print("── E2 FUN_6f0a1290 own-body 全形 ──")

eq("E2 head bytes", bytes_at(0x6F0A1290, 8), "558bec8b81280100")
eq("E2 extent size", 0x6F0A12A6 - 0x6F0A1290, 22)
ins2 = window(0x6F0A1290, 0x16)
eq("E2 instr count", len(ins2), 7)
eq("E2 last instr", ins2[-1][2], "ret 4")
eq("E2 body-end cc", bytes_at(0x6F0A12A6, 4), "cccccccc")

at(0x6F0A1290, "push ebp")
at(0x6F0A1291, "mov ebp, esp")
at(0x6F0A1293, "mov eax, dword ptr [ecx + 0x128]")
at(0x6F0A1299, "or eax, dword ptr [ebp + 8]")
at(0x6F0A129C, "or dword ptr [ecx + 0x124], eax")
at(0x6F0A12A2, "pop ebp")
at(0x6F0A12A3, "ret 4")

e8 = text_callers(0x6F0A1290, b"\xe8")
e9 = text_callers(0x6F0A1290, b"\xe9")
eq("E2 E8 caller count", len(e8), 2)
eq("E2 E8 callers", [f"{h:#x}" for h in e8], ["0x6f0ae828", "0x6f0bdeaa"])
eq("E2 E9 caller count", len(e9), 0)
at(0x6F0AE828, "call 0x6f0a1290")  # R490 站复验（arg=2·站 0x6f0ae824 push 2）
at(0x6F0AE824, "push 2")

# ═══ E3 FUN_6f0bd750 own-body 全形 ═══
print("── E3 FUN_6f0bd750 own-body 全形 ──")

eq("E3 head bytes", bytes_at(0x6F0BD750, 8), "558bec56578bf9e8")
eq("E3 extent size", 0x6F0BD7BD - 0x6F0BD750, 109)
ins3 = window(0x6F0BD750, 0x6D)
eq("E3 instr count", len(ins3), 34)
eq("E3 last instr", ins3[-1][2], "ret 8")
eq("E3 body-end cc", bytes_at(0x6F0BD7BD, 3), "cccccc")

at(0x6F0BD750, "push ebp")
at(0x6F0BD751, "mov ebp, esp")
at(0x6F0BD753, "push esi")
at(0x6F0BD754, "push edi")
at(0x6F0BD755, "mov edi, ecx")
at(0x6F0BD757, "call 0x6f0bcca0")
at(0x6F0BD75C, "mov esi, dword ptr [ebp + 8]")
at(0x6F0BD75F, "sub esp, 8")
at(0x6F0BD762, "xor edx, edx")
at(0x6F0BD764, "mov ecx, esi")
at(0x6F0BD766, "mov dword ptr [esp + 4], 0")
at(0x6F0BD76E, "mov dword ptr [esp], 0")
at(0x6F0BD775, "call 0x6f0ca670")
at(0x6F0BD77A, "sub esp, 8")
at(0x6F0BD77D, "mov dword ptr [edi + 8], eax")
at(0x6F0BD780, "mov edx, 8")
at(0x6F0BD785, "mov ecx, esi")
at(0x6F0BD787, "mov dword ptr [esp + 4], 0")
at(0x6F0BD78F, "mov dword ptr [esp], 0")
at(0x6F0BD796, "call 0x6f0ca670")
at(0x6F0BD79B, "push 0xf")
at(0x6F0BD79D, "push edi")
at(0x6F0BD79E, "mov ecx, esi")
at(0x6F0BD7A0, "mov dword ptr [edi + 0x28], eax")
at(0x6F0BD7A3, "call 0x6f0bd520")
at(0x6F0BD7A8, "cmp dword ptr [ebp + 0xc], 0")
at(0x6F0BD7AC, "je 0x6f0bd7b7")
at(0x6F0BD7AE, "push 0")
at(0x6F0BD7B0, "mov ecx, edi")
at(0x6F0BD7B2, "call 0x6f0bd630")
at(0x6F0BD7B7, "pop edi")
at(0x6F0BD7B8, "pop esi")
at(0x6F0BD7B9, "pop ebp")
at(0x6F0BD7BA, "ret 8")

e8 = text_callers(0x6F0BD750, b"\xe8")
e9 = text_callers(0x6F0BD750, b"\xe9")
eq("E3 E8 caller count (band-registered)", len(e8), 139)
eq("E3 E8 first caller", f"{e8[0]:#x}", "0x6f095b79")
eq("E3 E8 last caller", f"{e8[-1]:#x}", "0x6f3c354b")
check("E3 R490 station 0x6f0ae6eb in caller band", 0x6F0AE6EB in e8)
eq("E3 E9 caller count", len(e9), 0)
at(0x6F0AE6EB, "call 0x6f0bd750")  # R490 站复验

# ═══ E4 销案与侦察 ═══
print("── E4 销案与侦察 ──")

# FUN_6f0b0a70 销案：E-0334 既档 extent 复验（引用不重证）
eq("E4 FUN_6f0b0a70 extent head", bytes_at(0x6F0B0A70, 4), "558bec83")
eq("E4 FUN_6f0b0a70 extent size", 0x6F0B0FB6 - 0x6F0B0A70, 1350)

# FUN_6f0b0450 extent 侦察（沿留另批）
eq("E4 FUN_6f0b0450 extent head", bytes_at(0x6F0B0450, 8), "558bec538b5d0856")
eq("E4 FUN_6f0b0450 extent size", 0x6F0B04C7 - 0x6F0B0450, 119)
ins_450 = window(0x6F0B0450, 0x77)
eq("E4 FUN_6f0b0450 instr count", len(ins_450), 43)
eq("E4 FUN_6f0b0450 last instr", ins_450[-1][2], "ret 8")

# FUN_6f0ae8e0 extent 侦察（沿留另批）
eq("E4 FUN_6f0ae8e0 extent head", bytes_at(0x6F0AE8E0, 8), "558bec83ec10568b")
eq("E4 FUN_6f0ae8e0 extent size", 0x6F0AEB28 - 0x6F0AE8E0, 584)
ins_8e0 = window(0x6F0AE8E0, 0x248)
eq("E4 FUN_6f0ae8e0 instr count", len(ins_8e0), 149)
eq("E4 FUN_6f0ae8e0 last instr", ins_8e0[-1][2], "ret 4")

# ═══ 摘要 ═══
summary_head = (
    "probe_frame_scroll2b_ev.py -- E-0333 R494 取证窗（FRAME-SCROLL2B-EV）\n"
    f"R490 沿留③子集三件批＝{PASS} PASS / {FAIL} FAIL\n"
    "\n"
)
summary_body = """E1 FUN_6f0b0210 own-body 全形＝[0x6f0b0210,0x6f0b0226) 22B/8 条 ret 4＝颜色 setter
  转发壳：mov ecx,[ecx+0x258]（读主对象颜色子对象柄）→lea eax,[ebp+8]（栈参地址）→
  FUN_6f0aa210(子对象,&arg) 转传@0x6f0b021d＝E-0334「EditCursorColor（位 8）→
  FUN_6f0b0210 随后覆写 +0x258 主色」既档语境·机器读数精化＝+0x258 为子对象柄读取
  （非本层覆写字段·写面在 FUN_6f0aa210 内）＋caller 谱＝E8 恰 2 {0x6f093929∈
  FUN_6f0937d0（E-0111 CTextFrame APPLY 族既档宿主·新站）/0x6f0ae7fe∈FUN_6f0ae290
  （R490 站复验·栈值 0xffffffff）}·E9 恰 0＝封闭小谱。
E2 FUN_6f0a1290 own-body 全形＝[0x6f0a1290,0x6f0a12a6) 22B/7 条 ret 4＝静默合并器
  （E-0061 既档语义「this+0x124|=+0x128|n」逐句吻合站级补钉）：eax=[ecx+0x128]|
  [ebp+8]→[ecx+0x124]|=eax＝双标志域掩码合并单写＋caller 谱＝E8 恰 2 {0x6f0ae828∈
  FUN_6f0ae290（R490 站复验·arg=2 站 0x6f0ae824 push 2）/0x6f0bdeaa∈FUN_6f0bddc0
  （glue 基类 ctor·R484 世系既钉宿主·新站）}·E9 恰 0＝封闭小谱。
E3 FUN_6f0bd750 own-body 全形＝[0x6f0bd750,0x6f0bd7bd) 109B/34 条 ret 8＝锚点对装配体
  （E-0070 既档语义「锚点对装配（FUN_6f0ca670 CFramePointRelative×2→this+8/+0x28）」
  逐句吻合＋参形精化）：FUN_6f0bcca0(this) 子件数组激活@0x6f0bd757（E-0061 既档）→
  esi=[ebp+8]＝锚宿主对象→FUN_6f0ca670(esi,(0,0),edx=0)@0x6f0bd775→[edi+8]=eax
  ＝锚点一＋FUN_6f0ca670(esi,(0,0),edx=8)@0x6f0bd796→[edi+0x28]=eax＝锚点二
  （edx 参 0/8＝锚点槽位标识对）→FUN_6f0bd520(esi,edi,0xf)@0x6f0bd7a3＝FRAMENODE
  按 id 聚合注册（E-0061 既档·参 0xf）→[ebp+0xc]（arg2）零门→非零 FUN_6f0bd630(edi,0)
  @0x6f0bd7b2＝条件插入第二全局环重排队（E-0061 既档）→ret 8＝R490 站 0x6f0ae6eb
  复验（ecx=布局次面 [esi+0x268]+0xb4·arg1=锚宿主条件 lea·arg2=1）＋caller 谱＝
  E8 恰 139 站带界登记（通用装配原语全域铺用·首 0x6f095b79 末 0x6f3c354b·含 R490
  站·139 站宿主谱不逐站归容＝沿留另窗带界）·E9 恰 0。
E4 销案与侦察＝FUN_6f0b0a70 own-body 销案（E-0334 CEditBox::slot66 真体域
  [0x6f0b0a70,0x6f0b0fb6) 363 条全式既档＝引用不重证·extent 头尾机读复验）＋
  FUN_6f0b0450 extent 侦察（[0x6f0b0450,0x6f0b04c7) 119B/43 条 ret 8·SetText 族
  E-0111/E-0152 语境既档）＋FUN_6f0ae8e0 extent 侦察（[0x6f0ae8e0,0x6f0aeb28)
  584B/149 条 ret 4·E-0176 IME 面语境既档）＝两件沿留另批。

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
