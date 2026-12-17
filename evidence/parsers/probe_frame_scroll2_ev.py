# -*- coding: utf-8 -*-
"""probe_frame_scroll2_ev.py -- E-0333 R490 取证窗（FRAME-SCROLL2-EV）：
R486 沿留①②闭合：
E1 FUN_6f0ae290 后段全形（0x6f0ae533..0x6f0ae858＝R484 沿留①承继：bd8a0 复用站三
   （7/eax/7·1/eax/1·7/eax/7）＋TEXT 三/四/五构造（FUN_6f0a9560→[esi+0x25c/0x260/0x268]
   ＋习语站变体 or [eax+0xc],[eax+0x10]|2 形）＋颜色常量四钉（0xffffff00 白/0xffff8000 黄
   /0xd0003000 事件码新钉/0x80ffffff）＋Storm 分配三/四 (0x2a4,0x6f95bdf8,0xaf,0)与
   (0x2a4,0x6f95a2f8,0x47,0)（scope state 3/4·FUN_6f0a66a0 父挂接 esi 与子帧 edi 双站）
   ＋新 callee 七名（FUN_6f0aa210/FUN_6f0bd750/FUN_6f0b0210/FUN_6f0ae8e0/FUN_6f0b0450
   /FUN_6f0a1290/FUN_6f0b0a70）＋0x400b0068→FUN_6f0bf060 既档 join＋fs:[0] 摘链＋ret 0x10）；
E2 FUN_6f0ae290 extent 全形复验（1480B/367 条/ret 0x10@0x6f0ae855/体尾 cc）；
E3 0x6f0bd240 own-body 全形（25 条/50B＝布局求值编排转发体：序言 55 8b ec 83 ec 10 56＋
   栈 16B rect 出参 xorps/movups 清零＋FUN_6f0bc910 瀑布求值门（E-0223 既档 callee）→
   eax 非零才转发主 vt slot3 call [eax+0xc]（&rect）＝失败 early 裸 ret@0x6f0bd261/
   成功尾裸 ret@0x6f0bd271＋体尾 cc）；
E4 0x6f0bd240 caller 谱与宿主链（E8 恰 4 {0x6f0a43c3/0x6f0a6c79/0x6f0adaf1/0x6f0b4dbf}
   ＋E9 恰 2 {0x6f0a3cf0/0x6f0b6064}＝机器读数 6 站＝E-0143「callers=5」粗估口径勘正记法
   ＝新站 0x6f0a3cf0＝CScrollFrame ctor FUN_6f0a3c20 体后无缝直落尾跳块（ret 4 @0x6f0a3ced
   后零 cc 分隔·jmp 转发形）＋0x6f0b6064∈FUN_6f0b6050 脏标置位尾跳（E-0209d17 复验）
   ＋CScrollFrame 布局次表 0x6f95b010 slot1=0x6f0bd240 直指本体（新钉·九槽读数）
   ＋CScoreScreen 次表 0x6f984b94 slot1=0x6f0bd240（E-0294 既档复验）＝虚槽面封闭）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/frame-scroll2-ev.txt。
"""
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/frame-scroll2-ev.txt"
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


def dword_at(va):
    off = va2off(va)
    return int.from_bytes(data[off : off + 4], "little")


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


# ═══ E1 FUN_6f0ae290 后段全形 ═══
print("── E1 FUN_6f0ae290 后段 (0x6f0ae533..0x6f0ae858) ──")

eq("E1 head bytes (prologue)", bytes_at(0x6F0AE290, 8), "558bec6aff68dc55")

# 子帧/域读站（CScrollFrame 子帧 [esi+0x250] 与前段新子对象 [esi+0x264]）
at(0x6F0AE533, "mov eax, dword ptr [esi + 0x250]")
at(0x6F0AE546, "mov ecx, dword ptr [esi + 0x264]")
at(0x6F0AE53D, "add eax, 0xb4")

# FUN_6f0bd8a0 复用站一（锚点/尺寸约束 7/eax/7）
at(0x6F0AE56B, "call 0x6f0bd8a0")
at(0x6F0AE566, "push 7")
at(0x6F0AE569, "push 7")
at(0x6F0AE54C, "push 1")

# slot52 虚调站一
at(0x6F0AE578, "call dword ptr [eax + 0xd0]")

# TEXT 三构造（FUN_6f0a9560 → [esi+0x25c]）
at(0x6F0AE588, "call 0x6f0a9560")
at(0x6F0AE58D, "mov dword ptr [esi + 0x25c], eax")
at(0x6F0AE598, "or ecx, 2")
at(0x6F0AE59B, "or dword ptr [eax + 0xc], ecx")
at(0x6F0AE5A4, "call 0x6f0a93e0")

# 颜色常量 0xffffff00（白）→FUN_6f0aa210
at(0x6F0AE5AF, "lea eax, [ebp + 0x10]")
at(0x6F0AE5B3, "mov dword ptr [ebp + 0x10], 0xffffff00")
at(0x6F0AE5BA, "call 0x6f0aa210")
at(0x6F0AE5C7, "call 0x6f0aa2b0")

# TEXT 四构造 → [esi+0x260]
at(0x6F0AE5E0, "call 0x6f0a9560")
at(0x6F0AE5E5, "mov dword ptr [esi + 0x260], eax")
at(0x6F0AE5F3, "or dword ptr [eax + 0xc], ecx")

# 颜色常量 0xffff8000（黄）→FUN_6f0aa210
at(0x6F0AE60B, "mov dword ptr [ebp + 0x10], 0xffff8000")
at(0x6F0AE612, "call 0x6f0aa210")

# FUN_6f0aa130 站（参 0x6f950d90）
at(0x6F0AE62A, "push 0x6f950d90")
at(0x6F0AE62F, "call 0x6f0aa130")

# Storm 分配三 (0x2a4, 0x6f95bdf8, 0xaf, 0) ＋ scope state 3
at(0x6F0AE644, "push 0xaf")
at(0x6F0AE649, "push 0x6f95bdf8")
at(0x6F0AE64E, "push 0x2a4")
at(0x6F0AE653, "call 0x6f120628")
at(0x6F0AE65E, "mov byte ptr [ebp - 4], 3")
at(0x6F0AE66D, "call 0x6f0a66a0")
at(0x6F0AE676, "mov dword ptr [esi + 0x26c], eax")

# 事件码常量 0xd0003000（新钉）→FUN_6f0a6e40
at(0x6F0AE683, "mov dword ptr [eax], 0xd0003000")
at(0x6F0AE68F, "call 0x6f0a6e40")
at(0x6F0AE69C, "call 0x6f0a6e70")

# TEXT 五构造 → [esi+0x268]
at(0x6F0AE6A7, "call 0x6f0a9560")
at(0x6F0AE6AC, "mov dword ptr [esi + 0x268], eax")
at(0x6F0AE6B8, "or dword ptr [eax + 0xc], ecx")

# FUN_6f0bd750 新 callee 站
at(0x6F0AE6EB, "call 0x6f0bd750")

# Storm 分配四 (0x2a4, 0x6f95a2f8, 0x47, 0) ＋ scope state 4
at(0x6F0AE706, "push 0x47")
at(0x6F0AE708, "push 0x6f95a2f8")
at(0x6F0AE70D, "push 0x2a4")
at(0x6F0AE712, "call 0x6f120628")
at(0x6F0AE71D, "mov byte ptr [ebp - 4], 4")
at(0x6F0AE72C, "call 0x6f0a66a0")
at(0x6F0AE737, "mov dword ptr [esi + 0x270], ecx")
at(0x6F0AE747, "or dword ptr [ecx + 0xc], eax")

# 颜色常量 0x80ffffff →FUN_6f0a6e40
at(0x6F0AE75A, "mov dword ptr [eax], 0x80ffffff")
at(0x6F0AE766, "call 0x6f0a6e40")

# FUN_6f0bd8a0 复用站二/三（1/eax/1 与 7/eax/7）
at(0x6F0AE79E, "push 1")
at(0x6F0AE7A1, "push 1")
at(0x6F0AE7A3, "call 0x6f0bd8a0")
at(0x6F0AE7DB, "push 7")
at(0x6F0AE7DE, "push 7")
at(0x6F0AE7E0, "call 0x6f0bd8a0")

# 尾段新 callee 群
at(0x6F0AE7F8, "mov dword ptr [eax], 0xffffffff")
at(0x6F0AE7FE, "call 0x6f0b0210")
at(0x6F0AE807, "call 0x6f0ae8e0")
at(0x6F0AE81A, "push 0x6f950d90")
at(0x6F0AE81F, "call 0x6f0b0450")
at(0x6F0AE828, "call 0x6f0a1290")
at(0x6F0AE82F, "call 0x6f0b0a70")
at(0x6F0AE837, "push 0x400b0068")
at(0x6F0AE83E, "call 0x6f0bf060")

# 尾段：fs:[0] 摘链＋ret 0x10
at(0x6F0AE843, "mov eax, esi")
at(0x6F0AE848, "mov dword ptr fs:[0], ecx")
at(0x6F0AE855, "ret 0x10")
eq("E1 extent size", 0x6F0AE858 - 0x6F0AE290, 1480)

# ═══ E2 FUN_6f0ae290 extent 全形复验 ═══
print("── E2 FUN_6f0ae290 extent 复验 ──")

eq("E2 ret site bytes", bytes_at(0x6F0AE855, 4), "c21000cc")
eq("E2 body-end cc", bytes_at(0x6F0AE858, 4), "cccccccc")
ins_all = window(0x6F0AE290, 0x5C8)
eq("E2 instr count", len(ins_all), 367)
eq("E2 last instr", ins_all[-1][2], "ret 0x10")

# ═══ E3 0x6f0bd240 own-body 全形 ═══
print("── E3 0x6f0bd240 own-body 全形 ──")

eq("E3 head bytes", bytes_at(0x6F0BD240, 8), "558bec83ec10568d")
eq("E3 extent size", 0x6F0BD272 - 0x6F0BD240, 50)
ins_bd = window(0x6F0BD240, 0x32)
eq("E3 instr count", len(ins_bd), 25)
eq("E3 last instr (bare ret)", ins_bd[-1][2].rstrip(), "ret")
eq("E3 body-end cc", bytes_at(0x6F0BD272, 2), "cccc")

at(0x6F0BD240, "push ebp")
at(0x6F0BD241, "mov ebp, esp")
at(0x6F0BD243, "sub esp, 0x10")
at(0x6F0BD246, "push esi")
at(0x6F0BD247, "lea eax, [ebp - 0x10]")
at(0x6F0BD24A, "xorps xmm0, xmm0")
at(0x6F0BD24D, "push eax")
at(0x6F0BD24E, "mov esi, ecx")
at(0x6F0BD250, "movups xmmword ptr [ebp - 0x10], xmm0")
at(0x6F0BD254, "call 0x6f0bc910")
at(0x6F0BD259, "test eax, eax")
at(0x6F0BD25B, "jne 0x6f0bd262")
at(0x6F0BD25D, "pop esi")
at(0x6F0BD261, "ret")
at(0x6F0BD262, "mov eax, dword ptr [esi]")
at(0x6F0BD264, "lea ecx, [ebp - 0x10]")
at(0x6F0BD267, "push ecx")
at(0x6F0BD268, "mov ecx, esi")
at(0x6F0BD26A, "call dword ptr [eax + 0xc]")
at(0x6F0BD26D, "pop esi")
at(0x6F0BD271, "ret")

# ═══ E4 0x6f0bd240 caller 谱与宿主链 ═══
print("── E4 caller 谱与宿主链 ──")

e8 = text_callers(0x6F0BD240, b"\xe8")
e9 = text_callers(0x6F0BD240, b"\xe9")
eq("E4 E8 caller count", len(e8), 4)
eq("E4 E8 callers", [f"{h:#x}" for h in e8], ["0x6f0a43c3", "0x6f0a6c79", "0x6f0adaf1", "0x6f0b4dbf"])
eq("E4 E9 caller count", len(e9), 2)
eq("E4 E9 callers", [f"{h:#x}" for h in e9], ["0x6f0a3cf0", "0x6f0b6064"])

# 新站 0x6f0a3cf0＝CScrollFrame ctor FUN_6f0a3c20 体后无缝直落尾跳块
at(0x6F0A3CED, "ret 4")
at(0x6F0A3CF0, "jmp 0x6f0bd240")
eq("E4 zero cc gap before tail-jmp block", bytes_at(0x6F0A3CEF, 2), "00e9")

# 0x6f0b6064∈FUN_6f0b6050 脏标置位尾跳（E-0209d17 复验）
at(0x6F0B6050, "mov dword ptr [ecx + 0x170], 1")
at(0x6F0B605A, "mov dword ptr [ecx + 0x16c], 1")
at(0x6F0B6064, "jmp 0x6f0bd240")

# CScrollFrame 布局次表 0x6f95b010 九槽（slot1 直指本体·新钉）
slots = [dword_at(0x6F95B010 + 4 * k) for k in range(9)]
eq(
    "E4 CScrollFrame layout vtable 9 slots",
    [f"{v:#x}" for v in slots],
    [
        "0x6f0a8370", "0x6f0bd240", "0x6f0a796e", "0x6f0a2730",
        "0x6f0bce10", "0x6f0a26b0", "0x6f0bce40", "0x6f0bcdf0", "0x6f0a1b70",
    ],
)

# CScoreScreen 次表 0x6f984b94 slot1（E-0294 既档复验）
eq("E4 CScoreScreen layout vtable slot1", f"{dword_at(0x6F984B94 + 4):#x}", "0x6f0bd240")

# ═══ 摘要 ═══
summary_head = (
    "probe_frame_scroll2_ev.py -- E-0333 R490 取证窗（FRAME-SCROLL2-EV）\n"
    f"R486 沿留①②闭合＝{PASS} PASS / {FAIL} FAIL\n"
    "\n"
)
summary_body = """E1 FUN_6f0ae290 后段全形（0x6f0ae533..0x6f0ae858＝R484 沿留①承继）：
  子帧读站 [esi+0x250]（CScrollFrame）/前段域 [esi+0x264]→FUN_6f0bd8a0 复用站三
  （0x6f0ae56b 7/eax/7·0x6f0ae7a3 1/eax/1·0x6f0ae7e0 7/eax/7·bd8a0 e0015 既档）
  ＋slot52 虚调六站（call [eax+0xd0]）＝TEXT 三/四/五构造 FUN_6f0a9560→[esi+0x25c/0x260/0x268]
  ＋习语站变体形（mov ecx,[eax+0x10]; or ecx,2; or [eax+0xc],ecx）×4
  ＋颜色常量四钉（0xffffff00 白@0x6f0ae5b3→FUN_6f0aa210/0xffff8000 黄@0x6f0ae60b
  /0xd0003000 事件码@0x6f0ae683 新钉/0x80ffffff@0x6f0ae75a）
  ＋FUN_6f0aa130 站（参 0x6f950d90@0x6f0ae62a·e0015 join）
  ＋Storm 分配三 (0x2a4,0x6f95bdf8,0xaf,0)@0x6f0ae653＋scope state 3@0x6f0ae65e
  ＋FUN_6f0a66a0 父挂接 esi@0x6f0ae66d→[esi+0x26c]
  ＋Storm 分配四 (0x2a4,0x6f95a2f8,0x47,0)@0x6f0ae712＋scope state 4@0x6f0ae71d
  ＋FUN_6f0a66a0 父挂接子帧 edi=[esi+0x250]@0x6f0ae72c→[esi+0x270]
  ＋FUN_6f0a6e40 双站（0xd0003000/0x80ffffff）＋FUN_6f0a6e70(2) 双站
  ＋FUN_6f0bd750 新 callee 站@0x6f0ae6eb（bd8a0/bd7c0 族）
  ＋尾段新 callee 群七名＝FUN_6f0b0210@0x6f0ae7fe（参 0xffffffff）/FUN_6f0ae8e0@0x6f0ae807
  （体后邻接后继函数·extent 外）/FUN_6f0b0450@0x6f0ae81f（arg4 [ebp+0x14] 零门→缺省
  0x6f950d90）/FUN_6f0a1290@0x6f0ae828(2)/FUN_6f0b0a70@0x6f0ae82f/FUN_6f0bf060@0x6f0ae83e
  （参 0x400b0068·e0169 既档 join）＝fs:[0] 摘链@0x6f0ae848＋mov eax,esi 返 this＋ret 0x10。
E2 extent 全形复验＝[0x6f0ae290,0x6f0ae858) 1480B/367 条 ret 0x10@0x6f0ae855（R484 既钉复验）
  ＋体尾 cc @0x6f0ae858。
E3 0x6f0bd240 own-body 全形＝[0x6f0bd240,0x6f0bd272) 50B/25 条·双裸 ret 出口＝
  布局求值编排转发体：序言 55 8b ec 83 ec 10 56＋栈 16B rect 出参（xorps xmm0＋movups
  [ebp-0x10],xmm0 清零）→FUN_6f0bc910(this,&rect) 瀑布求值@0x6f0bd254（E-0223 既档 callee）
  →test eax,eax 门：失败（零）early 裸 ret@0x6f0bd261＝不转发；成功（非零 jne）→主 vt
  [esi]→call dword ptr [eax+0xc]（vt slot3＝矩形提交 FUN_6f0bd920 族·E-0143 既档）参
  &rect@0x6f0bd26a→尾裸 ret@0x6f0bd271＋体尾 cc ＝与 E-0264「25 条 bare ret·门体
  FUN_6f0bc910 非零→vt+0xc 查后转」既档概述逐句吻合（本刀补站级钉值）。
E4 caller 谱与宿主链＝E8 恰 4 {0x6f0a43c3∈FUN_6f0a43c0/0x6f0a6c79∈FUN_6f0a6c70/
  0x6f0adaf1∈FUN_6f0adad0/0x6f0b4dbf∈FUN_6f0b4d70}（E-0209d17 五直调触发点既档·四 E8 站复验）
  ＋E9 恰 2 {0x6f0a3cf0/0x6f0b6064}＝机器读数 6 站＝E-0143「callers=5」粗估口径勘正记法
  （新站 0x6f0a3cf0＝CScrollFrame ctor FUN_6f0a3c20 体后无缝直落尾跳块：ret 4 @0x6f0a3ced
  后零 cc 分隔直落 jmp 0x6f0bd240＝slot1 转发 thunk 形；0x6f0b6064∈FUN_6f0b6050 脏标
  [+0x170]/[+0x16c] 置位尾跳＝E-0209d17「脏标置位触发」复验·R486 第五 caller 形态既档）
  ＋虚槽面＝CScrollFrame 布局次表 0x6f95b010 slot1=0x6f0bd240 直指本体（新钉·九槽全读
  {0x6f0a8370/0x6f0bd240/0x6f0a796e/0x6f0a2730/0x6f0bce10/0x6f0a26b0/0x6f0bce40/
  0x6f0bcdf0/0x6f0a1b70}·slot4..8 与 CScoreScreen 次表同族＝CLayoutFrame 基槽族复验）
  ＋CScoreScreen 次表 0x6f984b94 slot1=0x6f0bd240（E-0294 既档复验）＝宿主链封闭：
  四 E8 直调＋双 E9 尾跳＋布局次表 slot1 虚槽。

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
