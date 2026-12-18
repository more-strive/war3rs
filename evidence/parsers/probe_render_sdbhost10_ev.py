# -*- coding: utf-8 -*-
"""RENDER-SDBHOST8-EV 末棒探针（render worldrender 线·R209 沿留①②③④＝第 210 轮）：
① FUN_6f6e90d0 伪码全形与机器转录差对面＝SEQ 134 条全转录＋e0212 伪码字面量对合
  （Map.tga@0x6fa56d74/Preview.tga@0x6fa56d7c/Ordinal_288 IAT 绑定 0x80000120＝#288 机器坐实）；
② FUN_6f335e90 menu 域宿主深走查＝SEQ 225 条全转录＋业务名串读机器坐实
  （TeamColors/TeamGlow/%s%02u/ColorIndex{Player,Ally,Creep,Enemy}/SelectionCircle Color{Friend,Neutral,Enemy}）；
③ FUN_6f7078b0 CImVector 域宿主深走查＝SEQ 216 条全转录（调色板展开→c9f0 SetCount→0d20d0 重缩放
  →alpha/区域写双臂→逐像素三通道插值 255.0f/1.0f 同址 join→双提交臂）；
④ 0x6f7013e0/0x6f6fe9d0 own-body（13B/4×2 惰建壳对）＋0x6f7026f0 引用即闭复钉（查库反转＝e0300
  既档 55B/12·R209 沿留④三 callee 名单单名漏检）。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost10_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost10_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost10_ev.py --check  # 校验盘面摘要字节一致
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost10-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag, expect=None):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    if expect is not None:
        check(f"{tag}.count", len(seq) == expect, f"{len(seq)} 条（期望 {expect}）")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


TARGET_SET = {0x6f335e90, 0x6f6e90d0, 0x6f6fe9d0, 0x6f7013e0, 0x6f7026f0, 0x6f7078b0}

CEN = {t: ([], [], []) for t in TARGET_SET}


def census_batch():
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                dst = va0 + i + 5 + rel
                if dst in CEN:
                    (CEN[dst][0] if op == 0xE8 else CEN[dst][1]).append(va0 + i)
        for i in range(n - 4):
            v = struct.unpack_from("<I", blob, i)[0]
            if v in CEN:
                CEN[v][2].append(va0 + i)


census_batch()


def cstr(va, cap=96):
    b = rb(va, cap)
    i = b.find(b"\x00")
    return b[:i] if i >= 0 else b[:cap]


# ---------- R1 FUN_6f6e90d0 伪码全形与机器转录差对面 [0x6f6e90d0,0x6f6e92a2) 466B ----------
emit("")
emit("[R1] FUN_6f6e90d0 伪码全形与机器转录差对面 [0x6f6e90d0,0x6f6e92a2) 466B")
emit("  FUN_6f6e90d0 伪码全形与机器转录差对面 [0x6f6e90d0,0x6f6e92a2) 466B＝地图小预览纹理装载体（e0212 伪码摘录差对面闭合＝Map.tga 主图→Preview.tga 预览〔Ordinal_288 存在门〕→f0640 .tga/.blp 回退臂·全 SEQ 见下）")
seq_r1 = dis_dump(0x6f6e90d0, 0x6f6e92a2, "R1", expect=134)
body_r1 = rb(0x6f6e90d0, 466)
check("R1.body_sha", hashlib.sha256(body_r1).hexdigest() == "733ae874156c5c1502f29f456cc89167cee2a10396b8b825a9c0bbdd37d5282a",
      hashlib.sha256(body_r1).hexdigest()[:16] + "…＝整流锚（recon2 机器读）")
bad_r1 = pins(0x6f6e90d0, 0x6f6e92a2, {
    0x6f6e90d0: ("push", "ebp"),
    0x6f6e9156: ("call", "0x6f120634"),
    0x6f6e9162: ("call", "0x6f1206e2"),
    0x6f6e9184: ("jmp", "0x6f6e918e"),
    0x6f6e919f: ("call", "0x6f1206e2"),
    0x6f6e91ac: ("call", "0x6f120634"),
    0x6f6e91c3: ("call", "0x6f6fe6d0"),
    0x6f6e91ca: ("jmp", "0x6f6e9282"),
    0x6f6e91dc: ("call", "0x6f120634"),
    0x6f6e91e8: ("call", "0x6f1206e2"),
    0x6f6e9204: ("jmp", "0x6f6e920e"),
    0x6f6e921f: ("call", "0x6f1206e2"),
    0x6f6e922c: ("call", "0x6f120634"),
    0x6f6e9238: ("call", "0x6f819118"),
    0x6f6e924d: ("call", "0x6f6fe6d0"),
    0x6f6e9266: ("call", "0x6f6f0640"),
    0x6f6e9271: ("call", "0x6f6ef6b0"),
    0x6f6e929f: ("ret", "8"),
})
check("R1.pins", not bad_r1, "关键站钉值全符（18 站）")
e8_r1, e9_r1, dw_r1 = CEN[0x6f6e90d0]
check("R1.census", (len(e8_r1), len(e9_r1), len(dw_r1)) == (2, 0, 0),
      f"E8={len(e8_r1)}{hl(e8_r1)} E9={len(e9_r1)}{hl(e9_r1)} dw={len(dw_r1)}{hl(dw_r1)}")


# ---------- R2 FUN_6f335e90 menu 域宿主深走查 [0x6f335e90,0x6f3361be) 814B ----------
emit("")
emit("[R2] FUN_6f335e90 menu 域宿主深走查 [0x6f335e90,0x6f3361be) 814B")
emit("  FUN_6f335e90 menu 域宿主深走查 [0x6f335e90,0x6f3361be) 814B＝队色/选圈纹理带装载器（TeamColors/TeamGlow %s%02u 双带重建倒环＋SelectionCircle 位图带＋装饰位图七键惰建＋CImVector 临时释放臂）")
seq_r2 = dis_dump(0x6f335e90, 0x6f3361be, "R2", expect=225)
body_r2 = rb(0x6f335e90, 814)
check("R2.body_sha", hashlib.sha256(body_r2).hexdigest() == "f0b11e8197c2aeb43026758c14583358da5618dd2b19a588f2e6ca041dcadab4",
      hashlib.sha256(body_r2).hexdigest()[:16] + "…＝整流锚（recon2 机器读）")
bad_r2 = pins(0x6f335e90, 0x6f3361be, {
    0x6f335e90: ("push", "ebp"),
    0x6f335ec3: ("call", "0x6f324120"),
    0x6f335ee9: ("call", "0x6f1205ce"),
    0x6f335eff: ("jmp", "0x6f335f0e"),
    0x6f335f07: ("call", "0x6f1352b0"),
    0x6f335f1f: ("call", "0x6f7716ba"),
    0x6f335f3a: ("call", "0x6f324ad0"),
    0x6f335f51: ("call", "0x6f1205d4"),
    0x6f335f6d: ("call", "0x6f6fe6d0"),
    0x6f335f97: ("call", "0x6f1205ce"),
    0x6f335fad: ("jmp", "0x6f335fbc"),
    0x6f335fb5: ("call", "0x6f1352b0"),
    0x6f335fcd: ("call", "0x6f7716ba"),
    0x6f335fe9: ("call", "0x6f324ad0"),
    0x6f336000: ("call", "0x6f1205d4"),
    0x6f33601c: ("call", "0x6f6fe6d0"),
    0x6f33602d: ("call", "0x6f0f1cf0"),
    0x6f3361bd: ("ret", ""),
})
check("R2.pins", not bad_r2, "关键站钉值全符（18 站）")
e8_r2, e9_r2, dw_r2 = CEN[0x6f335e90]
check("R2.census", (len(e8_r2), len(e9_r2), len(dw_r2)) == (0, 1, 0),
      f"E8={len(e8_r2)}{hl(e8_r2)} E9={len(e9_r2)}{hl(e9_r2)} dw={len(dw_r2)}{hl(dw_r2)}")


# ---------- R3 FUN_6f7078b0 CImVector 域宿主深走查 [0x6f7078b0,0x6f707b3e) 654B ----------
emit("")
emit("[R3] FUN_6f7078b0 CImVector 域宿主深走查 [0x6f7078b0,0x6f707b3e) 654B")
emit("  FUN_6f7078b0 CImVector 域宿主深走查 [0x6f7078b0,0x6f707b3e) 654B＝图像重缩放合成执行体（调色板展开→c9f0 SetCount→0d20d0 重缩放→6ef4e0 alpha 臂/6ef3a0 区域写臂→逐像素三通道插值→14fbd0/14fb80 双提交臂）")
seq_r3 = dis_dump(0x6f7078b0, 0x6f707b3e, "R3", expect=216)
body_r3 = rb(0x6f7078b0, 654)
check("R3.body_sha", hashlib.sha256(body_r3).hexdigest() == "32dedcc9a5bbc9d24b298db78e5160e038b3bdea587e6c963319bb784e40ad55",
      hashlib.sha256(body_r3).hexdigest()[:16] + "…＝整流锚（recon2 机器读）")
bad_r3 = pins(0x6f7078b0, 0x6f707b3e, {
    0x6f7078b0: ("push", "ebp"),
    0x6f707900: ("call", "0x6f3ae8f0"),
    0x6f70793b: ("call", "0x6f14a300"),
    0x6f70795d: ("call", "0x6f14a300"),
    0x6f707987: ("call", "0x6f6fc9f0"),
    0x6f7079b2: ("call", "0x6f0d20d0"),
    0x6f7079d8: ("call", "0x6f14b180"),
    0x6f7079e8: ("call", "0x6f6ef4e0"),
    0x6f7079ed: ("jmp", "0x6f707a0a"),
    0x6f707a05: ("call", "0x6f6ef3a0"),
    0x6f707a19: ("call", "0x6f14d570"),
    0x6f707aec: ("jmp", "0x6f707af1"),
    0x6f707afd: ("call", "0x6f14fbd0"),
    0x6f707b0f: ("call", "0x6f14fb80"),
    0x6f707b25: ("call", "0x6f1205ce"),
    0x6f707b3b: ("ret", "0xc"),
})
check("R3.pins", not bad_r3, "关键站钉值全符（16 站）")
e8_r3, e9_r3, dw_r3 = CEN[0x6f7078b0]
check("R3.census", (len(e8_r3), len(e9_r3), len(dw_r3)) == (2, 0, 0),
      f"E8={len(e8_r3)}{hl(e8_r3)} E9={len(e9_r3)}{hl(e9_r3)} dw={len(dw_r3)}{hl(dw_r3)}")


emit("")
emit("[R4] FUN_0x6f7013e0 own-body [0x6f7013e0,0x6f7013ed) 13B＝0x6f7013e0 13B/4＝0x6fbedb30 全局槽惰建供给壳（push 0＋mov ecx,0x6fbedb30＋call 0f6ef7e0＋ret·尾五连站第三站体级化·callee 零在档新登记沿留）")
seq_r4 = decode_win(0x6f7013e0, 0x6f7013ed)
check("R4.extent", len(seq_r4) == 4, f"{len(seq_r4)} 条（期望 4）·13B")
bsha_r4 = hashlib.sha256(rb(0x6f7013e0, 13)).hexdigest()
check("R4.body_sha", bsha_r4 == "d08c1f572d6d20bc5e6463a33285884aebdec797861987220ff92df92482b9e4", bsha_r4[:16] + "…＝整流锚")
e8_r4, e9_r4, dw_r4 = CEN[0x6f7013e0]
check("R4.census", (len(e8_r4), len(e9_r4), len(dw_r4)) == (1, 0, 0),
      f"E8={len(e8_r4)}{hl(e8_r4)} E9={len(e9_r4)}{hl(e9_r4)} dw={len(dw_r4)}{hl(dw_r4)}")
bad_r4 = pins(0x6f7013e0, 0x6f7013ed, {
    0x6f7013e0: ("push", "0"),
    0x6f7013e7: ("call", "0x6f6ef7e0"),
    0x6f7013ec: ("ret", ""),
})
check("R4.pins", not bad_r4, "关键站钉值全符（3 站）")


emit("")
emit("[R5] FUN_0x6f6fe9d0 own-body [0x6f6fe9d0,0x6f6fe9dd) 13B＝0x6f6fe9d0 13B/4＝0x6fbeda80 图像装载缓存名域惰建供给壳（同构·R208 第六域·尾五连站第五站体级化）")
seq_r5 = decode_win(0x6f6fe9d0, 0x6f6fe9dd)
check("R5.extent", len(seq_r5) == 4, f"{len(seq_r5)} 条（期望 4）·13B")
bsha_r5 = hashlib.sha256(rb(0x6f6fe9d0, 13)).hexdigest()
check("R5.body_sha", bsha_r5 == "a08ca8e8bc92c64022c00b240fe25d925875cbb44379881cd72808463b932eea", bsha_r5[:16] + "…＝整流锚")
e8_r5, e9_r5, dw_r5 = CEN[0x6f6fe9d0]
check("R5.census", (len(e8_r5), len(e9_r5), len(dw_r5)) == (1, 0, 0),
      f"E8={len(e8_r5)}{hl(e8_r5)} E9={len(e9_r5)}{hl(e9_r5)} dw={len(dw_r5)}{hl(dw_r5)}")
bad_r5 = pins(0x6f6fe9d0, 0x6f6fe9dd, {
    0x6f6fe9d0: ("push", "0"),
    0x6f6fe9d7: ("call", "0x6f6ef750"),
    0x6f6fe9dc: ("ret", ""),
})
check("R5.pins", not bad_r5, "关键站钉值全符（3 站）")


emit("")
emit("[R6] 复钉 FUN_6f7026f0＝e0300/SKIRT23 既档＝WEUTimer 带释放清零体（查库反转＝R209 沿留④三 callee 名单单名漏检）")
rep = rb(0x6F7026F0, 55)
check("R6.extent", len(rep) == 55 and len(decode_win(0x6F7026F0, 0x6F702727)) == 12,
      f"{len(decode_win(0x6F7026F0, 0x6F702727))} 条（期望 12）·55B＝在档读数零漂移")
check("R6.body_sha", hashlib.sha256(rep).hexdigest() == "a969cd923fd0c1a9ac0ab09e7a0aa55b2aa8a33b76a96d6ca4850feefbb7c2d5",
      hashlib.sha256(rep).hexdigest()[:16] + "…＝整流锚")
tag = cstr(0x6FBB3518)
check("R6.tag", tag == b".?AUWEUTimer@@", str(tag) + "＝Storm!403 释放 tag 机器读（e0300 既档 join）")
bad_r6 = pins(0x6F7026F0, 0x6F702727, {
    0x6F7026F0: ("mov", "eax, dword ptr [0x6fbedb28]"),
    0x6F702703: ("call", "0x6f1205ce"),
    0x6F702708: ("mov", "dword ptr [0x6fbedb20], 0"),
    0x6F702712: ("mov", "dword ptr [0x6fbedb24], 0"),
    0x6F70271C: ("mov", "dword ptr [0x6fbedb28], 0"),
    0x6F702726: ("ret", ""),
})
check("R6.pins", not bad_r6, "关键站钉值全符（6 站）＝{6fbedb20/24/28} 三域清零＋Storm!403 释放站")
e8_r6, e9_r6, dw_r6 = CEN[0x6F7026F0]
check("R6.census", (len(e8_r6), len(e9_r6), len(dw_r6)) == (1, 0, 0),
      f"E8={len(e8_r6)}{hl(e8_r6)}＝{hex(e8_r6[0])}∈FUN_6f702650 全局清理聚合体〔SKIRT23 D7 join〕单 caller 闭环")


# ---------- S 串与常量读数（142 号配方机器读） ----------
emit("")
emit("[S] 串与常量读数机器钉")

check("S.0x6fa56d74", cstr(0x6fa56d74) == b'Map.tga', str(cstr(0x6fa56d74)))
check("S.0x6fa56d7c", cstr(0x6fa56d7c) == b'Preview.tga', str(cstr(0x6fa56d7c)))
check("S.0x6f98b200", cstr(0x6f98b200) == b'%s%02u', str(cstr(0x6f98b200)))
check("S.0x6f98b1e8", cstr(0x6f98b1e8) == b'TeamColors', str(cstr(0x6f98b1e8)))
check("S.0x6f98b1f4", cstr(0x6f98b1f4) == b'TeamColor', str(cstr(0x6f98b1f4)))
check("S.0x6f98b208", cstr(0x6f98b208) == b'TeamGlow', str(cstr(0x6f98b208)))
check("S.0x6f98955c", cstr(0x6f98955c) == b'ColorIndexPlayer', str(cstr(0x6f98955c)))
check("S.0x6f989580", cstr(0x6f989580) == b'ColorIndexAlly', str(cstr(0x6f989580)))
check("S.0x6f989590", cstr(0x6f989590) == b'ColorIndexCreep', str(cstr(0x6f989590)))
check("S.0x6f9895a0", cstr(0x6f9895a0) == b'ColorIndexEnemy', str(cstr(0x6f9895a0)))
check("S.0x6f989524", cstr(0x6f989524) == b'SelectionCircle', str(cstr(0x6f989524)))
check("S.0x6f989534", cstr(0x6f989534) == b'ColorFriend', str(cstr(0x6f989534)))
check("S.0x6f989540", cstr(0x6f989540) == b'ColorNeutral', str(cstr(0x6f989540)))
check("S.0x6f989550", cstr(0x6f989550) == b'ColorEnemy', str(cstr(0x6f989550)))

f255 = struct.unpack("<f", rb(0x6F956AB0, 4))[0]
f1 = struct.unpack("<f", rb(0x6F950D8C, 4))[0]
check("S.float255", f255 == 255.0, str(f255) + "＝@0x6f956ab0（R210 B3/R207 014d0 同址 join）")
check("S.float1", f1 == 1.0, str(f1) + "＝@0x6f950d8c（同上）")
hdr = rb(0x6F819118, 6)
iat = struct.unpack("<I", hdr[2:6])[0] if hdr[:2] == b"\xff\x25" else None
bound = struct.unpack("<I", rb(0x6F94E720, 4))[0] if iat else None
check("S.6f819118_thunk", hdr[:2] == b"\xff\x25" and iat == 0x6F94E720,
      hdr.hex() + "＝jmp [0x6f94e720] IAT thunk")
check("S.6f819118_bind", bound is not None and bound == 0x80000120,
      hex(bound) + "＝绑定值 0x80000120＝0x80000000|0x120＝ordinal 288 机器坐实（伪码 Ordinal_288 闭环）")


# ---------- I 查库反转与差对面 ----------
emit("")
emit("[I] 查库定谳与差对面汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① R209 沿留④三 callee 清单查库反转 1 件引用即闭＝0x6f7026f0（e0300 既档 own-body 55B/12＝"
"WEUTimer 带释放清零体·SKIRT23 D7 caller E8 恰 1＝0x6f7026d3∈FUN_6f702650 在档）＝单名漏检"
"（沿留清单自身引用非查库）＝本刀实做 2 件＋复钉 1 件＝尾五连站五 callee 单 caller 全闭＝"
"FUN_6f702650 全局清理聚合体既档机器对合")
emit("  ② B1 伪码差对面五点＝e0212 摘录伪码字面量机器对合：'Map.tga'@0x6fa56d74/'Preview.tga'"
"@0x6fa56d7c（伪码串字面量＝S 读数逐字节坐实）／Ordinal_288＝jmp [0x6f94e720] IAT thunk＋绑定值"
"0x80000120＝0x80000000|0x120＝#288 机器闭环／Ordinal_501/506＝0f120634/0f1206e2 Storm 原语族"
"（E-0046/R208 C19 既档 join）／伪码 local_21c[260]/local_118[260] 数组界＝记法近似（机器缓冲"
"0x218/0x114 栈帧跨距）／伪码 Ordinal_501(local_21c+iVar1) 无参形＝Ghidra 栈参伪影（机器 push 一参）"
"＝FUN_6f6e90d0 业务名＝地图小预览纹理装载体（Map.tga 主图→Preview.tga 预览〔Ordinal_288 存在门〕"
"→f0640 .tga/.blp 回退臂）")
emit("  ③ B2 业务名定谳＝队色/选圈纹理带装载器＝组一 TeamColors（0x6f98b1e8）×组二 TeamGlow"
"（0x6f98b208）fmt '%s%02u'@0x6f98b200 拼 TeamColorNN/TeamGlowNN 带重建＋装饰位图七键惰建"
"＝ColorIndex{Player,Ally,Creep,Enemy}（0f02a380 四键→0x6fbe62f0/f4/f8/fc）＋SelectionCircle 域"
"Color{Friend,Neutral,Enemy}（0f02a260 三键→0x6fbe61a4/a8/ac）＝串读机器坐实（0x6f98955c/80/90/"
"a0/24/34/40/50）")
emit("  ④ B3 常量 join＝255.0f@0x6f956ab0/1.0f@0x6f950d8c 与 R207 C3 014d0 逐像素混合器同址"
"＝同域既档 join＝CImVector 图像重缩放合成执行体全形（调色板展开 14a300→c9f0 站 0x6f707987"
"〔R208 C20 join〕→0d20d0 站 0x6f7079b2〔R208 C16/R21 join〕→6ef4e0 alpha 臂/6ef3a0 区域写臂"
"→逐像素三通道插值→14fbd0/14fb80 双提交臂）")
emit("  ⑤ D1/D2 惰建壳对＝push 0＋mov ecx,{0x6fbedb30/0x6fbeda80}＋call {0f6ef7e0/0f6ef750}＋ret"
"＝13B/4×2 同构＝{0x6fbedb30 全局槽/R208 第六域 0x6fbeda80 图像装载缓存名域}惰建供给壳＝census "
"E8=1 各＝FUN_6f702650 尾五连站宿主（0x6f7026xx 站域）＝callee 0f6ef7e0/0f6ef750 零在档新登记沿留")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝e0300 增补七十一～七十五（SDBHOST 世系五棒）＋e0212（6e90d0 伪码摘录＝差对面"
"本刀闭合）＋E-0046（501/506 族/f0640）＋R207 C3 014d0 常量同址＋R208 C16/C20/R21（c9f0/0d20d0 "
"站 join）＋SKIRT23 D7（7026f0 caller）＋e0300 计时带（7026f0 {6fbedb20/24/28} 三域）＋R208 第六域"
"（6fbeda80）＝零重证")
emit("  沿留移交（第 211 轮起·按需域窗·本会话续棒 2/2 满＝调度换新窗）＝①B2 三组带出参域语义"
"（0x6fbe6180/98/618c 三带消费方＝menu 域窗）②B3 六 callee own-body（3ae8f0/14a300/14b180/"
"6ef4e0/6ef3a0/14d570/14fbd0/14fb80·查库后按需）③D1/D2 callee 0f6ef7e0/0f6ef750 own-body"
"（惰建供给核·按需）④B1 callee 0f6ef6b0/0f6ee3d0 own-body（回退臂后段·按需）⑤R209 沿留⑤6d5300 "
"dw 四场语义（e0340 域窗·承原样）⑥死码候选七件运行期判别归他机（承原样）⑦E-0134 域窗复核两记法"
"（承原样）＝承原样＝R209 沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/"
"R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R209 沿留①②③④就此闭合**"
"·本刀落库即收班不自任接续〔落库即补位制·本会话续棒 2/2 满＝调度换新窗〕＝调度检索锚：本刀按提交"
"哈希（本提交）或台账 R210 节「R209 沿留①②③④就此闭合」句核落库＝提交后收班")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  "
     f"FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)

