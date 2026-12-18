# -*- coding: utf-8 -*-
"""RENDER-SDBHOST9-EV 探针（render worldrender 线·第 211 轮＝R210 沿留②③④闭合）：
② B3 八 callee own-body＝0x6f3ae8f0/0x6f14a300/0x6f14b180/0x6f6ef4e0/0x6f6ef3a0/
  0x6f14d570/0x6f14fbd0/0x6f14fb80（FUN_6f7078b0 CImVector 域宿主 callee 面）——SEQ 全元组
  对拍＋census＋extent＋body_sha＋IAT 导入名定谳（USER32.GetWindowRect/SendMessageA/
  GetSysColor/GetDC/DeleteObject/ReleaseDC）＋e0176 读法五点对合＋R210 §D 勘正候选两笔；
③ D1/D2＝0x6f6ef7e0/0x6f6ef750 own-body＝桶表遍历摘挂核孪生对（143B/59×2·唯一差＝
  兄弟 callee 0f6ff190/0f6ff140·arg==0 支＝每桶虚调 [esi] slot0）；
④ B1＝0x6f6ef6b0/0x6f6ee3d0 own-body＝设备查询门＋.mmp 图标叠加编排体（单 caller 各 1＝
  0x6f6e9271/0x6f6e927d ∈ FUN_6f6e90d0 回退臂站·R210① 闭环；'.?AUMinimapPreviewIcon@@'
  tag@0x6fbb34a4 机器坐实）。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost11_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost11_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost11_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost11-ev.txt")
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


TARGET_SET = {0x6f3ae8f0, 0x6f14a300, 0x6f14b180, 0x6f6ef4e0, 0x6f6ef3a0, 0x6f14d570, 0x6f14fbd0, 0x6f14fb80, 0x6f6ef7e0, 0x6f6ef750, 0x6f6ef6b0, 0x6f6ee3d0}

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


# ---- 导入目录解析（IAT VA -> (dll, name)） ----
_e = struct.unpack_from("<I", data, 0x3C)[0]
_dd = _e + 24 + 96
_imp_rva = struct.unpack_from("<I", data, _dd + 8)[0]
IMP = {}
if _imp_rva:
    _desc = _imp_rva
    while True:
        _o = va2off(secs, base + _desc)
        if _o is None:
            break
        _oft, _tds, _fwd, _name_rva, _ft = struct.unpack_from("<IIIII", data, _o)
        if _oft == 0 and _ft == 0:
            break
        _no = va2off(secs, base + _name_rva)
        _dll = data[_no:data.find(b"\x00", _no)].decode("ascii", "replace") if _no else "?"
        _ti = 0
        while True:
            _ho = va2off(secs, base + _oft + 4 * _ti) if _oft else None
            _io = va2off(secs, base + _ft + 4 * _ti) if _ft else None
            if _ho is None or _io is None:
                break
            _hv = struct.unpack_from("<I", data, _ho)[0]
            if _hv == 0:
                break
            if _hv & 0x80000000:
                IMP[base + _ft + 4 * _ti] = (_dll, "ordinal#%d" % (_hv & 0x7FFFFFFF))
            else:
                _hno = va2off(secs, base + _hv)
                IMP[base + _ft + 4 * _ti] = (_dll, data[_hno + 2:data.find(b"\x00", _hno + 2)].decode("ascii", "replace") if _hno else "?")
            _ti += 1
        _desc += 20


# ---------- R1 FUN_6f3ae8f0 own-body [0x6f3ae8f0,0x6f3ae952) 98B＝体级闭合 ----------
emit("")
emit("[R1] FUN_6f3ae8f0 own-body [0x6f3ae8f0,0x6f3ae952) 98B＝体级闭合")
emit("  FUN_6f3ae8f0 own-body [0x6f3ae8f0,0x6f3ae952) 98B/42＝CImVector 网格 SetSize＋逐 dword 拷贝体（Storm!realloc tag 0x6fb7dfec '.?AVCImVector@NTempest@@'·call 0f12062e 族〔E-0046 501/506 邻〕·[edi]=count/[edi+4]=count/[edi+8]=新缓冲·拷贝环逐 dword·ret 8）＝e0176「向量拷贝」对合＋R210③①「调色板展开」相容＝census E8→entry 15（含宿主站 0x6f707900）")
seq_r1 = dis_dump(0x6f3ae8f0, 0x6f3ae952, "R1", expect=42)
body_r1 = rb(0x6f3ae8f0, 98)
check("R1.body_sha", hashlib.sha256(body_r1).hexdigest() == "ef60dd3f670016fa22aeffb818002cad53a4b3f365af57e2f6291087e247ef28",
      hashlib.sha256(body_r1).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r1 = pins(0x6f3ae8f0, 0x6f3ae952, {
    0x6f3ae8f0: ("push", "ebp"),
    0x6f3ae90b: ("push", "0x6fb7dfec"),
    0x6f3ae919: ("call", "0x6f12062e"),
    0x6f3ae92b: ("jmp", "0x6f3ae930"),
    0x6f3ae94f: ("ret", "8"),
})
check("R1.pins", not bad_r1, "关键站钉值全符（5 站）")
e8_r1, e9_r1, dw_r1 = CEN[0x6f3ae8f0]
check("R1.census", (len(e8_r1), len(e9_r1), len(dw_r1)) == (15, 0, 0),
      f"E8={len(e8_r1)}{hl(e8_r1)} E9={len(e9_r1)}{hl(e9_r1)} dw={len(dw_r1)}{hl(dw_r1)}")


# ---------- R2 FUN_6f14a300 own-body [0x6f14a300,0x6f14a347) 71B＝体级闭合 ----------
emit("")
emit("[R2] FUN_6f14a300 own-body [0x6f14a300,0x6f14a347) 71B＝体级闭合")
emit("  FUN_6f14a300 own-body [0x6f14a300,0x6f14a347) 71B/28＝GetWindowRect 宽高包装体（this+0x14=hwnd→USER32.GetWindowRect@[0x6f94e7f0] 机器坐实→[arg1]=right-left 宽/[arg2]=bottom-top 高·cookie 0x6fb6a774＋call 0f771125〔R200 族〕·ret 8）＝**e0176 读法体级坐实＝R210 §D「调色板索引展开器」称谓勘正候选（历史节原文不回改·本节正引）**·census E8→entry 9＋E9 1（0x6f6eec80 尾跳壳）·宿主双站 0x6f70793b/0x6f70795d〔R210「双槽」读法机器坐实〕")
seq_r2 = dis_dump(0x6f14a300, 0x6f14a347, "R2", expect=28)
body_r2 = rb(0x6f14a300, 71)
check("R2.body_sha", hashlib.sha256(body_r2).hexdigest() == "5a79002e6938dd6a4afdc6244397573ed527ef96c1d2356a10b50b3bdad2081a",
      hashlib.sha256(body_r2).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r2 = pins(0x6f14a300, 0x6f14a347, {
    0x6f14a300: ("push", "ebp"),
    0x6f14a306: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6f14a31f: ("call", "dword ptr [0x6f94e7f0]"),
    0x6f14a32e: ("mov", "dword ptr [esi], eax"),
    0x6f14a33c: ("call", "0x6f771125"),
    0x6f14a344: ("ret", "8"),
})
check("R2.pins", not bad_r2, "关键站钉值全符（6 站）")
e8_r2, e9_r2, dw_r2 = CEN[0x6f14a300]
check("R2.census", (len(e8_r2), len(e9_r2), len(dw_r2)) == (9, 1, 0),
      f"E8={len(e8_r2)}{hl(e8_r2)} E9={len(e9_r2)}{hl(e9_r2)} dw={len(dw_r2)}{hl(dw_r2)}")


# ---------- R3 FUN_6f14b180 own-body [0x6f14b180,0x6f14b19d) 29B＝体级闭合 ----------
emit("")
emit("[R3] FUN_6f14b180 own-body [0x6f14b180,0x6f14b19d) 29B＝体级闭合")
emit("  FUN_6f14b180 own-body [0x6f14b180,0x6f14b19d) 29B/10＝BM_GETSTATE(0xf2)==4 布尔谓词体（USER32.SendMessageA(hwnd,0xf2,0,0)→cmp eax,4→sete cl·裸 ret）＝e0176 读法逐站坐实＝census E8 恰 1＝0x6f7079d8∈FUN_6f7078b0＝**R210 §D④「6ef4e0＋14b180 测试」括注勘正候选（14b180 真实 caller＝宿主 6f7078b0 体内·6ef4e0 体内零 14b180 站）**")
seq_r3 = dis_dump(0x6f14b180, 0x6f14b19d, "R3", expect=10)
body_r3 = rb(0x6f14b180, 29)
check("R3.body_sha", hashlib.sha256(body_r3).hexdigest() == "c781d593bf526efa9727848edd4a820e1398b1345286c93f103393e0b6e93b9d",
      hashlib.sha256(body_r3).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r3 = pins(0x6f14b180, 0x6f14b19d, {
    0x6f14b180: ("push", "0"),
    0x6f14b18c: ("call", "dword ptr [0x6f94e888]"),
    0x6f14b194: ("cmp", "eax, 4"),
    0x6f14b197: ("sete", "cl"),
    0x6f14b19c: ("ret", ""),
})
check("R3.pins", not bad_r3, "关键站钉值全符（5 站）")
e8_r3, e9_r3, dw_r3 = CEN[0x6f14b180]
check("R3.census", (len(e8_r3), len(e9_r3), len(dw_r3)) == (1, 0, 0),
      f"E8={len(e8_r3)}{hl(e8_r3)} E9={len(e9_r3)}{hl(e9_r3)} dw={len(dw_r3)}{hl(dw_r3)}")


# ---------- R4 FUN_6f6ef4e0 own-body [0x6f6ef4e0,0x6f6ef51a) 58B＝体级闭合 ----------
emit("")
emit("[R4] FUN_6f6ef4e0 own-body [0x6f6ef4e0,0x6f6ef51a) 58B＝体级闭合")
emit("  FUN_6f6ef4e0 own-body [0x6f6ef4e0,0x6f6ef51a) 58B/25＝SelectedButtonOverlay 惰取＋边框混色薄壳（0f701d50(ecx=&色, edx='WorldEditColors'@0x6fa5701c, 栈 'SelectedButtonOverlay'@0x6fa57004, 0)〔e0264 Q1 签名 join＋e0300 0xAARRGGBB 装配〕→0f6ef3a0(R5) 调用（栈 {宽cursor, 0x10 边宽, &色, 0 mode}）·ret 4）＝e0176「SelectedButtonOverlay 皮肤色」体级坐实·census E8 恰 1＝0x6f7079e8∈6f7078b0＝**R210 §D④「[esi+8]/[arg2+4] 双门」括注勘正候选（6ef4e0 体内零此双门站·SEQ 25 条全转录）**")
seq_r4 = dis_dump(0x6f6ef4e0, 0x6f6ef51a, "R4", expect=25)
body_r4 = rb(0x6f6ef4e0, 58)
check("R4.body_sha", hashlib.sha256(body_r4).hexdigest() == "6c1cdef6358928b26ea037436466710c5bef402649831e3e281ae3e4b75d3716",
      hashlib.sha256(body_r4).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r4 = pins(0x6f6ef4e0, 0x6f6ef51a, {
    0x6f6ef4e0: ("push", "ebp"),
    0x6f6ef4ec: ("push", "0x6fa57004"),
    0x6f6ef4f1: ("mov", "edx, 0x6fa5701c"),
    0x6f6ef4f9: ("call", "0x6f701d50"),
    0x6f6ef506: ("push", "0x10"),
    0x6f6ef50d: ("call", "0x6f6ef3a0"),
    0x6f6ef517: ("ret", "4"),
})
check("R4.pins", not bad_r4, "关键站钉值全符（7 站）")
e8_r4, e9_r4, dw_r4 = CEN[0x6f6ef4e0]
check("R4.census", (len(e8_r4), len(e9_r4), len(dw_r4)) == (1, 0, 0),
      f"E8={len(e8_r4)}{hl(e8_r4)} E9={len(e9_r4)}{hl(e9_r4)} dw={len(dw_r4)}{hl(dw_r4)}")


# ---------- R5 FUN_6f6ef3a0 own-body [0x6f6ef3a0,0x6f6ef4d4) 308B＝体级闭合 ----------
emit("")
emit("[R5] FUN_6f6ef3a0 own-body [0x6f6ef3a0,0x6f6ef4d4) 308B＝体级闭合")
emit("  FUN_6f6ef3a0 own-body [0x6f6ef3a0,0x6f6ef4d4) 308B/99＝矩形边框环逐像素三通道 alpha 混合写臂（宽 cursor 前移 1·边宽门 4 比较（y<border/y>=H-border/x<border/x>=W-border 内＝混色·环内跳过）·mode!=0 支＝[edx-1]=overlay dword 直写·mode==0 支＝w=overlay[3]/255.0f 三通道混合 {byte0,1,2}·cvttss2si 写回·4B stride·ret 0x10）＝e0176「边框混色 /255.0 alpha」体级坐实＋255.0f@0x6f956ab0/1.0f@0x6f950d8c 同址 join（R207 C3＋R210③⑤ 7078b0 内联环 xmm7/xmm2＝姊妹环两形并存）·census E8→entry 2 {0x6f6ef50d=R4 尾调站/0x6f707a05∈宿主}")
seq_r5 = dis_dump(0x6f6ef3a0, 0x6f6ef4d4, "R5", expect=99)
body_r5 = rb(0x6f6ef3a0, 308)
check("R5.body_sha", hashlib.sha256(body_r5).hexdigest() == "7dfb627fe0f8da08e3c0e9387fcf9f7b1f75e3b0a42e4ad668591e78d7d2a7c6",
      hashlib.sha256(body_r5).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r5 = pins(0x6f6ef3a0, 0x6f6ef4d4, {
    0x6f6ef3a0: ("push", "ebp"),
    0x6f6ef3ba: ("movss", "xmm4, dword ptr [0x6f956ab0]"),
    0x6f6ef3c3: ("movss", "xmm5, dword ptr [0x6f950d8c]"),
    0x6f6ef408: ("jmp", "0x6f6ef4a4"),
    0x6f6ef422: ("divss", "xmm3, xmm4"),
    0x6f6ef4a4: ("mov", "eax, dword ptr [ebp - 4]"),
    0x6f6ef4d1: ("ret", "0x10"),
})
check("R5.pins", not bad_r5, "关键站钉值全符（7 站）")
e8_r5, e9_r5, dw_r5 = CEN[0x6f6ef3a0]
check("R5.census", (len(e8_r5), len(e9_r5), len(dw_r5)) == (2, 0, 0),
      f"E8={len(e8_r5)}{hl(e8_r5)} E9={len(e9_r5)}{hl(e9_r5)} dw={len(dw_r5)}{hl(dw_r5)}")


# ---------- R6 FUN_6f14d570 own-body [0x6f14d570,0x6f14d5b4) 68B＝体级闭合 ----------
emit("")
emit("[R6] FUN_6f14d570 own-body [0x6f14d570,0x6f14d5b4) 68B＝体级闭合")
emit("  FUN_6f14d570 own-body [0x6f14d570,0x6f14d5b4) 68B/26＝GetSysColor 三映射→COLORREF 拆 BGRA＋0xff alpha 装配体（edx==0→0xf/==1→5/==2→0x11/>2 早退·USER32.GetSysColor@[0x6f94e7a0]·[esi+2]=R al/[esi+1]=G shr8/[esi]=B shr16/[esi+3]=0xff·返 esi·裸 ret）＝e0176 {0→0xf,1→5,2→0x11}→RGBA(0xff) 逐项坐实＝R210③「颜色上下文装配」相容·census E8→entry 2 {0x6f14ab82 域内/0x6f707a19∈宿主}")
seq_r6 = dis_dump(0x6f14d570, 0x6f14d5b4, "R6", expect=26)
body_r6 = rb(0x6f14d570, 68)
check("R6.body_sha", hashlib.sha256(body_r6).hexdigest() == "16c5d6508a2d28269770a5556c10d92bbd82f8f4aa7c1fa75941c992b4b710ee",
      hashlib.sha256(body_r6).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r6 = pins(0x6f14d570, 0x6f14d5b4, {
    0x6f14d570: ("push", "esi"),
    0x6f14d584: ("lea", "eax, [edx + 0x11]"),
    0x6f14d587: ("jmp", "0x6f14d595"),
    0x6f14d589: ("mov", "eax, 5"),
    0x6f14d58e: ("jmp", "0x6f14d595"),
    0x6f14d590: ("mov", "eax, 0xf"),
    0x6f14d596: ("call", "dword ptr [0x6f94e7a0]"),
    0x6f14d5ac: ("mov", "byte ptr [esi + 3], 0xff"),
    0x6f14d5b3: ("ret", ""),
})
check("R6.pins", not bad_r6, "关键站钉值全符（9 站）")
e8_r6, e9_r6, dw_r6 = CEN[0x6f14d570]
check("R6.census", (len(e8_r6), len(e9_r6), len(dw_r6)) == (2, 0, 0),
      f"E8={len(e8_r6)}{hl(e8_r6)} E9={len(e9_r6)}{hl(e9_r6)} dw={len(dw_r6)}{hl(dw_r6)}")


# ---------- R7 FUN_6f14fbd0 own-body [0x6f14fbd0,0x6f14fc3c) 108B＝体级闭合 ----------
emit("")
emit("[R7] FUN_6f14fbd0 own-body [0x6f14fbd0,0x6f14fc3c) 108B＝体级闭合")
emit("  FUN_6f14fbd0 own-body [0x6f14fbd0,0x6f14fc3c) 108B/41＝STM_SETIMAGE(0x172) 装备原语（call 0f14a300(R2) 宽高出参〔e0176「另带 GetWindowRect 出参」坐实〕→GetDC(this+0x14)→0f150e30 CreateDIBitmap〔e0128/e0176 join〕→SendMessageA(hwnd,0x172,0,hbmp)→旧柄 DeleteObject→ReleaseDC→末虚调 [eax+0xc](高,宽)·ret 0xc）＝e0176 逐站坐实·census E8→entry 3 {0x6f6edabb∈6f6edaf0 四辅体/0x6f6fd868∈6f6fd850 STM/BM 对/0x6f707afd∈宿主双提交臂甲}")
seq_r7 = dis_dump(0x6f14fbd0, 0x6f14fc3c, "R7", expect=41)
body_r7 = rb(0x6f14fbd0, 108)
check("R7.body_sha", hashlib.sha256(body_r7).hexdigest() == "b448db772c8b87d30627872a74790aa81ee9c37f7b94abae133a16f9efcc190c",
      hashlib.sha256(body_r7).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r7 = pins(0x6f14fbd0, 0x6f14fc3c, {
    0x6f14fbd0: ("push", "ebp"),
    0x6f14fbe2: ("call", "0x6f14a300"),
    0x6f14fbea: ("call", "dword ptr [0x6f94e820]"),
    0x6f14fbfc: ("call", "0x6f150e30"),
    0x6f14fc04: ("push", "0x172"),
    0x6f14fc0c: ("call", "dword ptr [0x6f94e888]"),
    0x6f14fc17: ("call", "dword ptr [0x6f94e064]"),
    0x6f14fc21: ("call", "dword ptr [0x6f94e824]"),
    0x6f14fc31: ("call", "dword ptr [eax + 0xc]"),
    0x6f14fc39: ("ret", "0xc"),
})
check("R7.pins", not bad_r7, "关键站钉值全符（10 站）")
e8_r7, e9_r7, dw_r7 = CEN[0x6f14fbd0]
check("R7.census", (len(e8_r7), len(e9_r7), len(dw_r7)) == (3, 0, 0),
      f"E8={len(e8_r7)}{hl(e8_r7)} E9={len(e9_r7)}{hl(e9_r7)} dw={len(dw_r7)}{hl(dw_r7)}")


# ---------- R8 FUN_6f14fb80 own-body [0x6f14fb80,0x6f14fbcd) 77B＝体级闭合 ----------
emit("")
emit("[R8] FUN_6f14fb80 own-body [0x6f14fb80,0x6f14fbcd) 77B＝体级闭合")
emit("  FUN_6f14fb80 own-body [0x6f14fb80,0x6f14fbcd) 77B/29＝BM_SETIMAGE(0xf7) 装备原语（GetDC→0f150e30 CreateDIBitmap→SendMessageA(hwnd,0xf7,0,hbmp)→旧柄 DeleteObject→ReleaseDC·IMAGE_BITMAP=0 机器坐实·ret 0xc）＝e0176 坐实＋E-0146 未决⑤ join·census E8→entry 2 {0x6f6fd880∈6f6fd850 STM/BM 对/0x6f707b0f∈宿主双提交臂乙}＝尾邻 3cc 接 14fbd0 序言（55 8b ec 83 ec）")
seq_r8 = dis_dump(0x6f14fb80, 0x6f14fbcd, "R8", expect=29)
body_r8 = rb(0x6f14fb80, 77)
check("R8.body_sha", hashlib.sha256(body_r8).hexdigest() == "c4439bf25d3d506803488fd71e0db699654796f0011a937540bbda7a87eda7e2",
      hashlib.sha256(body_r8).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r8 = pins(0x6f14fb80, 0x6f14fbcd, {
    0x6f14fb80: ("push", "ebp"),
    0x6f14fb8a: ("call", "dword ptr [0x6f94e820]"),
    0x6f14fb9c: ("call", "0x6f150e30"),
    0x6f14fba4: ("push", "0xf7"),
    0x6f14fbac: ("call", "dword ptr [0x6f94e888]"),
    0x6f14fbb7: ("call", "dword ptr [0x6f94e064]"),
    0x6f14fbc1: ("call", "dword ptr [0x6f94e824]"),
    0x6f14fbca: ("ret", "0xc"),
})
check("R8.pins", not bad_r8, "关键站钉值全符（8 站）")
e8_r8, e9_r8, dw_r8 = CEN[0x6f14fb80]
check("R8.census", (len(e8_r8), len(e9_r8), len(dw_r8)) == (2, 0, 0),
      f"E8={len(e8_r8)}{hl(e8_r8)} E9={len(e9_r8)}{hl(e9_r8)} dw={len(dw_r8)}{hl(dw_r8)}")


# ---------- R9 FUN_6f6ef7e0 own-body [0x6f6ef7e0,0x6f6ef86f) 143B＝体级闭合 ----------
emit("")
emit("[R9] FUN_6f6ef7e0 own-body [0x6f6ef7e0,0x6f6ef86f) 143B＝体级闭合")
emit("  FUN_6f6ef7e0 own-body [0x6f6ef7e0,0x6f6ef86f) 143B/59＝桶表遍历摘挂核·孪生甲（[esi+0x10]=0→call 0f6ff190(this+4)＝兄弟内核·全库零在档新登记沿留→桶环 {[esi+0x18] 计数/0xc 步/[esi+0x1c] 基·桶 +8 计数门}·arg==0 支＝每桶虚调 [esi] slot0（push ecx 形）·arg!=0 支＝节点摘挂（[eax+4] 派生目的址＋[node+4] 回写＋表项 {eax,eax+4} 清零环）·ret 4）＝census E8→entry 5＝4 真站 {0x6f6ea828/0x6f6ecb92/0x6f6ed9b5/0x6f7013e7〔R210④壳站 join〕}＋1 数据形假站 0x6f94c73a（{dword 1,rel32} 记录形·与 D2 假站 0x6f94c66a 双生镜像）")
seq_r9 = dis_dump(0x6f6ef7e0, 0x6f6ef86f, "R9", expect=59)
body_r9 = rb(0x6f6ef7e0, 143)
check("R9.body_sha", hashlib.sha256(body_r9).hexdigest() == "1f4e84138e5ea1d8473c5f70c4cdb2fc5403da2dbb228e6bc8c754397f2010ab",
      hashlib.sha256(body_r9).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r9 = pins(0x6f6ef7e0, 0x6f6ef86f, {
    0x6f6ef7e0: ("push", "ebp"),
    0x6f6ef7f0: ("mov", "dword ptr [esi + 0x10], 0"),
    0x6f6ef7f7: ("call", "0x6f6ff190"),
    0x6f6ef811: ("cmp", "dword ptr [ebp + 8], 0"),
    0x6f6ef82b: ("jmp", "0x6f6ef83b"),
    0x6f6ef852: ("jmp", "0x6f6ef806"),
    0x6f6ef859: ("call", "dword ptr [eax]"),
    0x6f6ef85b: ("jmp", "0x6f6ef806"),
    0x6f6ef86c: ("ret", "4"),
})
check("R9.pins", not bad_r9, "关键站钉值全符（9 站）")
e8_r9, e9_r9, dw_r9 = CEN[0x6f6ef7e0]
check("R9.census", (len(e8_r9), len(e9_r9), len(dw_r9)) == (5, 0, 0),
      f"E8={len(e8_r9)}{hl(e8_r9)} E9={len(e9_r9)}{hl(e9_r9)} dw={len(dw_r9)}{hl(dw_r9)}")


# ---------- R10 FUN_6f6ef750 own-body [0x6f6ef750,0x6f6ef7df) 143B＝体级闭合 ----------
emit("")
emit("[R10] FUN_6f6ef750 own-body [0x6f6ef750,0x6f6ef7df) 143B＝体级闭合")
emit("  FUN_6f6ef750 own-body [0x6f6ef750,0x6f6ef7df) 143B/59＝桶表遍历摘挂核·孪生乙（与 D1 逐字节同构·唯一差＝0f6ff140 兄弟内核·全库零在档新登记沿留）＝band2 伪码 'if (DAT_6fb6a4f4 != ECX) {…if (ECX==0) FUN_6f6ef750(0);}'〔e0300-band2 摘要既档〕join＝census E8→entry 5＝4 真站 {0x6f6ea798/0x6f6ecb82/0x6f6ed975/0x6f6fe9d7〔R210④壳站 join〕}＋1 数据形假站 0x6f94c66a")
seq_r10 = dis_dump(0x6f6ef750, 0x6f6ef7df, "R10", expect=59)
body_r10 = rb(0x6f6ef750, 143)
check("R10.body_sha", hashlib.sha256(body_r10).hexdigest() == "9860e56866e1db948a9ed358a39b68ed2674f1a52c79a8e117a688ccec65856d",
      hashlib.sha256(body_r10).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r10 = pins(0x6f6ef750, 0x6f6ef7df, {
    0x6f6ef750: ("push", "ebp"),
    0x6f6ef760: ("mov", "dword ptr [esi + 0x10], 0"),
    0x6f6ef767: ("call", "0x6f6ff140"),
    0x6f6ef781: ("cmp", "dword ptr [ebp + 8], 0"),
    0x6f6ef79b: ("jmp", "0x6f6ef7ab"),
    0x6f6ef7c2: ("jmp", "0x6f6ef776"),
    0x6f6ef7c9: ("call", "dword ptr [eax]"),
    0x6f6ef7cb: ("jmp", "0x6f6ef776"),
    0x6f6ef7dc: ("ret", "4"),
})
check("R10.pins", not bad_r10, "关键站钉值全符（9 站）")
e8_r10, e9_r10, dw_r10 = CEN[0x6f6ef750]
check("R10.census", (len(e8_r10), len(e9_r10), len(dw_r10)) == (5, 0, 0),
      f"E8={len(e8_r10)}{hl(e8_r10)} E9={len(e9_r10)}{hl(e9_r10)} dw={len(dw_r10)}{hl(dw_r10)}")


# ---------- R11 FUN_6f6ef6b0 own-body [0x6f6ef6b0,0x6f6ef70d) 93B＝体级闭合 ----------
emit("")
emit("[R11] FUN_6f6ef6b0 own-body [0x6f6ef6b0,0x6f6ef70d) 93B＝体级闭合")
emit("  FUN_6f6ef6b0 own-body [0x6f6ef6b0,0x6f6ef70d) 93B/36＝设备能力查询门＋贴图取得薄核（栈描述子 7 场 {[esi+8],[esi+0xc],0,([-4]残值 & 0xffffffc1)|1 读前未写站〔机器事实如实登记·源语义未决〕,this,0x6f70a380 函数指针〔新登记沿留·字节 558bec83f9…〕,未写}→call 0f0e37c0(ecx=&desc)〔e0252 链序 join＋w44g census join〕→test 零早退裸 ret 返 0→call 0f197400(ecx=[esi+4]) 贴图取得〔e0333 join〕→[esi]=贴图·返 1＝**e0321 待取证①甲闭合**）＝census E8 恰 1＝0x6f6e9271∈FUN_6f6e90d0〔R210① 回退臂站 0f6ef6b0(this) 闭环〕")
seq_r11 = dis_dump(0x6f6ef6b0, 0x6f6ef70d, "R11", expect=36)
body_r11 = rb(0x6f6ef6b0, 93)
check("R11.body_sha", hashlib.sha256(body_r11).hexdigest() == "b5fd334e8139f1b004cc304b4aa30883397bdbbb05c6be980ffcac5fd8b3edab",
      hashlib.sha256(body_r11).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r11 = pins(0x6f6ef6b0, 0x6f6ef70d, {
    0x6f6ef6b0: ("push", "ebp"),
    0x6f6ef6c7: ("mov", "dword ptr [ebp - 8], 0x6f70a380"),
    0x6f6ef6dd: ("mov", "eax, dword ptr [ebp - 4]"),
    0x6f6ef6e0: ("and", "eax, 0xffffffc1"),
    0x6f6ef6e3: ("or", "eax, 1"),
    0x6f6ef6e9: ("call", "0x6f0e37c0"),
    0x6f6ef6fb: ("call", "0x6f197400"),
    0x6f6ef700: ("mov", "dword ptr [esi], eax"),
    0x6f6ef70c: ("ret", ""),
})
check("R11.pins", not bad_r11, "关键站钉值全符（9 站）")
e8_r11, e9_r11, dw_r11 = CEN[0x6f6ef6b0]
check("R11.census", (len(e8_r11), len(e9_r11), len(dw_r11)) == (1, 0, 0),
      f"E8={len(e8_r11)}{hl(e8_r11)} E9={len(e9_r11)}{hl(e9_r11)} dw={len(dw_r11)}{hl(dw_r11)}")


# ---------- R12 FUN_6f6ee3d0 own-body [0x6f6ee3d0,0x6f6ee478) 168B＝体级闭合 ----------
emit("")
emit("[R12] FUN_6f6ee3d0 own-body [0x6f6ee3d0,0x6f6ee478) 168B＝体级闭合")
emit("  FUN_6f6ee3d0 own-body [0x6f6ee3d0,0x6f6ee478) 168B/53＝.mmp 图标叠加编排体（序言 SEH {push -1; push 0x6f9316f8; fs:[0] 挂链 [ebp-0xc]}＋cookie 0x6fb6a774→图标四 dword 槽清零→call 0f6f19a0(ecx=[ebp+8] ctx, edx=&四槽)＝.mmp 走查壳〔e0229 join〕→非零→call 0f6f1720(ecx=&四槽图标, edx=[esi+8], 栈 {[esi+0xc],&[esi+0x10]})＝BGRA 图标混合〔e0329 既档语义·非本刀重证〕→[esi+4] 门→call 0f0e38a0(ecx=[esi+4], edx=0, 0,0,0) 画布提交〔e0333 join〕→尾板 [ebp-0x14] 非零→Storm!403(buf,'.?AUMinimapPreviewIcon@@'@0x6fbb34a4,-2,0) 临时释放→fs:[0] 恢复·ret 4＝**e0321 待取证①乙闭合**〔逐像素细节＝6f6f1720 体内·e0329 既档〕）＝census E8 恰 1＝0x6f6e927d∈FUN_6f6e90d0〔R210① 回退臂站 0f6ee3d0(this,ebx) 闭环〕")
seq_r12 = dis_dump(0x6f6ee3d0, 0x6f6ee478, "R12", expect=53)
body_r12 = rb(0x6f6ee3d0, 168)
check("R12.body_sha", hashlib.sha256(body_r12).hexdigest() == "2b1db4c9ee9479e4025a07750861ab8efeb1df3ea97cf0f34efadcd400f9947c",
      hashlib.sha256(body_r12).hexdigest()[:16] + "…＝整流锚（recon 机器读）")
bad_r12 = pins(0x6f6ee3d0, 0x6f6ee478, {
    0x6f6ee3d0: ("push", "ebp"),
    0x6f6ee3d5: ("push", "0x6f9316f8"),
    0x6f6ee3e5: ("mov", "eax, dword ptr [0x6fb6a774]"),
    0x6f6ee421: ("call", "0x6f6f19a0"),
    0x6f6ee437: ("call", "0x6f6f1720"),
    0x6f6ee44b: ("call", "0x6f0e38a0"),
    0x6f6ee45b: ("push", "0x6fbb34a4"),
    0x6f6ee461: ("call", "0x6f1205ce"),
    0x6f6ee475: ("ret", "4"),
})
check("R12.pins", not bad_r12, "关键站钉值全符（9 站）")
e8_r12, e9_r12, dw_r12 = CEN[0x6f6ee3d0]
check("R12.census", (len(e8_r12), len(e9_r12), len(dw_r12)) == (1, 0, 0),
      f"E8={len(e8_r12)}{hl(e8_r12)} E9={len(e9_r12)}{hl(e9_r12)} dw={len(dw_r12)}{hl(dw_r12)}")


# ---------- D 数据形假站读数（census 噪声机器形） ----------
emit("")
emit("[D] census 数据形假站读数（{dword 1, rel32} 记录形·双生镜像）")
emit("  0x6f94c73a→D1/0x6f94c66a→D2＝前缀 dword 1＋e8 rel32 形·非指令起点＝数据形假站机器坐实")
for va, tgt in [(0x6F94C73A, 0x6F6EF7E0), (0x6F94C66A, 0x6F6EF750)]:
    b4 = rb(va - 4, 4)
    e5 = rb(va, 5)
    rel = struct.unpack("<i", e5[1:5])[0]
    check("D.%08x.prefix" % va, b4 == b"\x01\x00\x00\x00", b4.hex() + "＝前缀 dword 1")
    check("D.%08x.rel" % va, e5[0] == 0xE8 and va + 5 + rel == tgt,
          e5.hex() + "→" + hex(va + 5 + rel))


# ---------- S 串、tag、导入与常量读数（机器读） ----------
emit("")
emit("[S] 串/tag/导入/常量读数机器钉")
check("S.WorldEditColors", cstr(0x6FA5701C) == b"WorldEditColors", str(cstr(0x6FA5701C)))
check("S.SelectedButtonOverlay", cstr(0x6FA57004) == b"SelectedButtonOverlay", str(cstr(0x6FA57004)))
check("S.tag.MinimapPreviewIcon", cstr(0x6FBB34A4) == b".?AUMinimapPreviewIcon@@", str(cstr(0x6FBB34A4)))
check("S.fnptr.6f70a380", rb(0x6F70A380, 4) == bytes.fromhex("558bec83"),
      rb(0x6F70A380, 4).hex() + "＝函数指针真身序言（B1a 描述子第 6 场·新登记沿留）")
iat_checks = [
    (0x6F94E7F0, "USER32.dll", "GetWindowRect", "R2/R7"),
    (0x6F94E888, "USER32.dll", "SendMessageA", "R3/R7/R8"),
    (0x6F94E7A0, "USER32.dll", "GetSysColor", "R6"),
    (0x6F94E820, "USER32.dll", "GetDC", "R7/R8"),
    (0x6F94E064, "GDI32.dll", "DeleteObject", "R7/R8"),
    (0x6F94E824, "USER32.dll", "ReleaseDC", "R7/R8"),
]
for slot, dll, name, users in iat_checks:
    check("S.iat.%08x" % slot, IMP.get(slot) == (dll, name),
          "%s!%s＝Hint/Name 导入目录解析（消费 %s）" % (dll, name, users))
f255 = struct.unpack("<f", rb(0x6F956AB0, 4))[0]
f1 = struct.unpack("<f", rb(0x6F950D8C, 4))[0]
check("S.float255", f255 == 255.0, str(f255) + "＝@0x6f956ab0（R5 xmm4＋R210③ 7078b0 xmm7 同址 join）")
check("S.float1", f1 == 1.0, str(f1) + "＝@0x6f950d8c（R5 xmm5＋R210③ 7078b0 xmm2 同址 join）")


# ---------- I 查库定谳与差对面 ----------
emit("")
emit("[I] 查库定谳与差对面汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① e0176 五点对合（OsGui 包装层真签名精化读法＝本刀体级零漂移坐实）＝14fbd0 STM_SETIMAGE(0x172)"
"＋GetWindowRect 出参＋末虚调 vt+0xc／14fb80 BM_SETIMAGE(0xf7)／14a300 GetWindowRect 宽高／14d570 "
"GetSysColor{0→0xf,1→5,2→0x11}→RGBA(0xff)／14b180 BM_GETSTATE(0xf2)==4·另 6ef4e0 SelectedButtonOverlay"
"皮肤色／6ef3a0 边框混色 /255.0 alpha／3ae8f0 向量拷贝＝三件 caller 站语义体级坐实")
emit("  ② R210 §D 勘正候选两笔（历史节原文不回改·本节正引）＝⑴「0f14a300 调色板索引展开器」＝"
"GetWindowRect 宽高包装体（USER32.GetWindowRect@0x6f94e7f0 体级机器坐实·其「[esi]/[esi+4] 双槽」"
"读法保留＝宿主双站 0x6f70793b/0x6f70795d 机器坐实）；⑵「0f6ef4e0 alpha 臂（[esi+8]/[arg2+4] 双门＋"
"0f14b180 测试）」括注＝6ef4e0 体内零双门零 14b180 站（SEQ 25 条全转录·census E8 恰 1＝14b180 真实 "
"caller＝宿主站 0x6f7079d8∈6f7078b0）＝6ef4e0 本名＝SelectedButtonOverlay 惰取＋边框混色薄壳·门在宿主侧")
emit("  ③ B3e 姊妹环两形并存＝7078b0 内联环（xmm7/xmm2·R210③⑤ 既档 SEQ）与 6ef3a0 体内环（xmm4/xmm5"
"·本刀 SEQ 99 条）＝同址常量 255.0f/1.0f join＝非同一环·读法相容")
emit("  ④ D1/D2 孪生对＝143B/59×2 逐字节同构·唯一差＝兄弟内核 {0f6ff190/0f6ff140}＝桶表遍历摘挂核"
"（arg==0 支＝每桶虚调 [esi] slot0＝R210④壳 push 0 形机器对合）＝band2 伪码 'if (ECX==0) "
"FUN_6f6ef750(0)' 既档 join·census 各 4 真站＋1 数据形假站（{dword 1,rel32} 记录形·双生镜像）")
emit("  ⑤ B1 对＝6f6ef6b0 设备查询门＋贴图取得薄核（描述子 7 场·[-4] 读前未写站如实登记）＋"
"6f6ee3d0 .mmp 图标叠加编排体（MinimapPreviewIcon tag 释放）＝单 caller 各 1＝0x6f6e9271/0x6f6e927d"
"∈FUN_6f6e90d0〔R210① 回退臂两站闭环〕＝e0321 待取证①两件闭合（逐像素细节＝6f6f1720 体内·"
"e0329 既档非本刀重证）＝e0321 遗留清单该行就此闭合")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝e0176（OsGui 包装层五点＋六主/四辅 caller 带）＋e0264 Q1（0f701d50 签名）＋e0300 "
"（0f701d50 0xAARRGGBB 装配＋7013e0/6fe9d0 壳 join）＋e0329（6f6f1720 BGRA 混合语义）＋e0333 "
"（0f197400 贴图取得/0f0e38a0 画布提交）＋e0252（6f6ef6b0 设备查询链序）＋e0229（6f6f19a0 .mmp 走查壳）"
"＋E-0146⑤（BM_SETIMAGE）＋e0128（CreateDIBitmap 0f150e30）＋R200 族（cookie 0x6fb6a774/0f771125）"
"＋E-0046（Storm 0f12062e 族）＝零重证")
emit("  沿留移交（第 212 轮起·按需域窗）＝①新登记沿留三件 own-body＝0f6ff190/0f6ff140（D1/D2 兄弟内核）"
"＋0x6f70a380（B1a 描述子回调函数指针）②R210 沿留①B2 三组带出参域语义（0x6fbe6180/98/618c 消费方＝"
"menu 域窗·承原样不自取）③B1a 描述子第 4 场 [-4] 读前未写站源语义未决（如实登记）④B1b SEH scope "
"0x6f9316f8 handler 形判读（函数化处理桩候选）⑤死码候选七件运行期判别归他机（承原样）＝承原样＝R209 "
"沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋"
"E-0229＋R197 +0xb7＋R200 新增按需①④＝**R210 沿留②③④就此闭合**·本刀落库即收班不自任接续〔落库即"
"补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R211 节「R210 沿留②③④就此闭合」句核落库＝提交后收班")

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

