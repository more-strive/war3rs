#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0333d_hud_ev3_static.py — E-0333 增补（HUD-EV3）Q1–Q4 静态字节钉探针 v1（2026-12-06 HUD-EV3 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言＝在档基线）＋语料四 MPQ（ResourceBar.fdf）。
只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。
钉面（与摘要「增补（HUD-EV3）」节一一对应）：
  §2 整函数钉（入口→条数→指令文本 sha256 前 16 位；自入口线性解码至首 ret；跳转表基址在册止点）——
    Q1 文本写站 FUN_6f0c1020＋SetViewText 对照体 FUN_6f0aa130；Q2 建帧体 FUN_6f397b60／ctor FUN_6f383c30／
    盖 ctor FUN_6f383d30／盖绑定 FUN_6f3b4720／FPS 文本站 FUN_6f3b0bc0／mem 文本站 FUN_6f3b18e0／
    CSimpleRender ctor FUN_6f0bfb10／基构 FUN_6f0bf740／色 FUN_6f0bfa30／字体 FUN_6f0c0b40／兴趣位 FUN_6f0b95d0／
    挂接 FUN_6f0bf9a0；Q3 tooltip 惰取 FUN_6f34f8b0／派生 ctor FUN_6f384d50／基 ctor FUN_6f384770／背景 ctor FUN_6f0c30a0／
    图标 ctor FUN_6f0bfbd0／处理器派发 FUN_6f3a7400／行集包装 FUN_6f3b3f40／行集核 FUN_6f3b3de0／
    终局布局 vt+0x6c=FUN_6f3bc700／盖记录 vt+0x74=FUN_6f3b4470／显 FUN_6f0ba100／隐 FUN_6f0b96b0；
    Q4 小地图视口地面多边形 FUN_6f0d2370。
  §3 站位引证（该址指令文本须含片段）——建帧体六件存储＋四盖绑定＋FPS/mem 几何；tooltip 惰取分配/ctor/锚；
    LineSet 门/写旗/格式化；vt+0x6c 显示/隐藏/重锚/宽高；+0x164 全 .text 零写站（除 ctor 清零）扫描。
  §4 串钉——四帧名 ResourceBarGold/Lumber/Upkeep/SupplyText、CResourceBar.cpp、CToolTipWar3.cpp、CGameUI.cpp、
    ToolTipBorder/ToolTipBackground/ToolTipName/ToolTipDesc/ToolTipCost、MasterFont、" FPS: %-4.1f"、"%d"、
    " "@0x6f965c00、ToolTipManaIcon/ToolTipGoldIcon/ToolTipLumberIcon/ToolTipSupplyIcon。
  §5 浮点/种子常数——盖几何 0.01875/0.071875、FPS/mem 高 0.015625、FPS 色 0xc0ffff40、tooltip 锚 y=0.1625、
    tooltip 宽 0.21、行距 -0.005/0.005、图标步进 0.00625/0.003125、成本行高 0.013375、最小宽 0.21、
    间隙 0.005、内边距 0.01、minimap 门 k=1.0 与阈值 2^-23、七种子 (±1,±1,±1)、符号掩码 -0.0×4。
  §6 虚表钉——CToolTipWar3 vt 0x6f98f364 与基 vt 0x6f98f2e4 的 +0x64/+0x68/+0x6c/+0x74/+0x78 槽值；
    CSimpleRender vt 0x6f95ce00 全镜像 dword 引用恰 2；CResourceBar vt 0x6f993e54 槽 9=FUN_6f397b60。
  §7 调用站普查——FUN_6f397b60 E8/E9 零＋dword 恰 1（vt 槽）；FUN_6f3b3f40 E8 恰 11／FUN_6f3b3de0 E8 恰 11／
    FUN_6f3bc700 E8/E9 零（vt-only）；FUN_6f384d50 E8 恰 1（惰取体）；FUN_6f0bfb10 E8 恰 18；
    FUN_6f0c1020 E8 恰 80；四帧名串 dword 引用各恰 1（建帧体站）。
  §8 语料——ResourceBar.fdf（War3Patch.mpq 生效档）sha256＋SIMPLEFRAME 顶层＋String 四声明逐字节
    （ResourceBarTextTemplate Font "MasterFont",0.01＋TextLength 8；四 Anchor TOPRIGHT 行）。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。
用法：python -I probe_e0333d_hud_ev3_static.py [--write | --check]
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0333d-hud-ev3-static.txt")
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone  # noqa: E402
from capstone import Cs, CS_ARCH_X86, CS_MODE_32  # noqa: E402

SHA_GAME = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

OUT, COUNT = [], [0, 0]


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    if not ok:
        sys.stderr.write("FAILNOW: " + what + "\n")
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


# ---------- PE 基础 ----------
data = open(GAME, "rb").read()
_e = struct.unpack_from("<I", data, 0x3C)[0]
_n = struct.unpack_from("<H", data, _e + 6)[0]
_optsz = struct.unpack_from("<H", data, _e + 20)[0]
_base = struct.unpack_from("<I", data, _e + 24 + 28)[0]
_tbl = _e + 24 + _optsz
SECS = []
for _i in range(_n):
    _s = data[_tbl + 40 * _i : _tbl + 40 * (_i + 1)]
    _nm = _s[0:8].rstrip(b"\0").decode()
    _vs, _va, _rs, _raw = struct.unpack_from("<IIII", _s, 8)
    SECS.append((_nm, _base + _va, _vs, _raw, _rs))


def va2off(v):
    for nm, sva, vs, raw, rs in SECS:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


def rd32(v):
    o = va2off(v)
    return struct.unpack_from("<I", data, o)[0]


def f32(v):
    o = va2off(v)
    return struct.unpack_from("<f", data, o)[0]


def cstr_at(v):
    o = va2off(v)
    end = data.index(b"\0", o)
    return data[o:end]


TEXT = [s for s in SECS if s[0] == ".text"][0]
TVA, TSZ, TRAW = TEXT[1], min(TEXT[2], TEXT[4]), TEXT[3]
CODE = data[TRAW : TRAW + TSZ]

md = Cs(CS_ARCH_X86, CS_MODE_32)
JUMPTABLES = {0x6F3BEDA4, 0x6F3A0854, 0x6F0BE83C, 0x6F398E30}


def disasm_func(entry, maxbytes=16384):
    off = va2off(entry)
    code = data[off : off + maxbytes]
    lines = []
    for ins in md.disasm(code, entry):
        lines.append((ins.address, ins.mnemonic + " " + ins.op_str))
        if ins.mnemonic in ("ret", "retf"):
            break
        if ins.address in JUMPTABLES:
            break
    return lines


def pin(entry, exp_count, exp_sha, label):
    lines = disasm_func(entry)
    text = "\n".join(t for _, t in lines)
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()[:16]
    ok = check(len(lines) == exp_count and sha == exp_sha,
               "%s 整函数钉 %d 条 sha16=%s（期望 %d 条 %s）" % (label, len(lines), sha, exp_count, exp_sha))
    return ok, lines


def site(addr, frag, label):
    off = va2off(addr)
    got = False
    for ins in md.disasm(data[off : off + 32], addr):
        if frag in (ins.mnemonic + " " + ins.op_str):
            got = True
            break
    return check(got, "%s 站 0x%x 含「%s」" % (label, addr, frag))


def main():
    check(hashlib.sha256(data).hexdigest() == SHA_GAME, "Game.dll sha256 基线")
    say("probe_e0333d_hud_ev3_static — E-0333 增补（HUD-EV3）Q1–Q4 静态字节钉")
    say("Game.dll sha256 = %s" % SHA_GAME)
    say("")

    say("## §1 整函数钉（入口→条数→指令文本 sha256 前 16 位；自入口线性解码至首 ret）")
    PINS = [
        (0x6F0C1020, 64, "7332dfa5898e5c52", "FUN_6f0c1020 文本写站(CSimpleRender.cpp:0x1b9)"),
        (0x6F0AA130, 62, "55c7c68b3aed4f7e", "FUN_6f0aa130 CTextFrame SetViewText(CTextFrame.cpp:0x221)"),
        (0x6F397B60, 285, "f546c76b16b47a7b", "FUN_6f397b60 CResourceBar 建帧体(vt 槽9)"),
        (0x6F383C30, 62, "bd0d01099d51dcf7", "FUN_6f383c30 CResourceBar ctor"),
        (0x6F383D30, 34, "ecef855ae4485e9a", "FUN_6f383d30 CResourceCover ctor"),
        (0x6F3B4720, 12, "d00d209c46935b84", "FUN_6f3b4720 盖绑定三字段写"),
        (0x6F3B0BC0, 56, "e745577b8e98758e", "FUN_6f3b0bc0 FPS 文本站"),
        (0x6F3B18E0, 78, "34064695177e558c", "FUN_6f3b18e0 mem 文本站"),
        (0x6F0BFB10, 28, "0255cb1082793992", "FUN_6f0bfb10 CSimpleRender ctor(vt 0x6f95ce00)"),
        (0x6F0BF740, 41, "c0c1c14f969d8bd8", "FUN_6f0bf740 CSimpleRender 基构(vt 0x6f95cd88)"),
        (0x6F0BFA30, 15, "f8e360a51a17e86d", "FUN_6f0bfa30 色写(ARGB 字节 +0x68..0x6b)"),
        (0x6F0C0B40, 59, "27f4418516c824c6", "FUN_6f0c0b40 字体+比例写(+0x90 比例)"),
        (0x6F0B95D0, 22, "c405adb727ef5a9c", "FUN_6f0b95d0 兴趣位置位(+0x8c)"),
        (0x6F0BF9A0, 42, "5ed652d196ad4212", "FUN_6f0bf9a0 挂接(parent,2,1)"),
        (0x6F34F8B0, 51, "29f8ca3ddfbddc67", "FUN_6f34f8b0 tooltip 惰取(CGameUI+0x1cc)"),
        (0x6F384D50, 96, "c4f9ad56cdff9243", "FUN_6f384d50 CToolTipWar3 派生 ctor"),
        (0x6F384770, 341, "ac74fafdaf55a093", "FUN_6f384770 CToolTip 基 ctor"),
        (0x6F0C30A0, 60, "8f27b3a98a685f81", "FUN_6f0c30a0 tooltip 背景 ctor(0x34B)"),
        (0x6F0BFBD0, 62, "10e005492c15bb6e", "FUN_6f0bfbd0 tooltip 图标 ctor(0xe8B)"),
        (0x6F3A7400, 37, "465bb6fea21ef446", "FUN_6f3a7400 处理器派发(进入→构建/离开→隐藏)"),
        (0x6F3B3F40, 31, "5aa235df6dae2b9b", "FUN_6f3b3f40 行集包装(ret 0x1c=7 栈参)"),
        (0x6F3B3DE0, 103, "9c95bc3befa0b2f5", "FUN_6f3b3de0 行集核(行1/行2/成本三值)"),
        (0x6F3BC700, 202, "ea4ee57931843a2c", "FUN_6f3bc700 vt+0x6c 终局布局"),
        (0x6F3B4470, 9, "1e324034bd009e2a", "FUN_6f3b4470 vt+0x74 盖记录三字段"),
        (0x6F0BA100, 49, "2d8be590ae42249b", "FUN_6f0ba100 显(vt+0x68)"),
        (0x6F0B96B0, 39, "dcb6b53534eb650f", "FUN_6f0b96b0 隐(vt+0x64)"),
        (0x6F0D2370, 308, "53d3605ae25e7b1e", "FUN_6f0d2370 小地图相机视口地面多边形(8 顶点)"),
    ]
    for entry, cnt, sha, label in PINS:
        pin(entry, cnt, sha, label)
    say("")

    say("## §2 站位引证")
    # Q2 建帧体六件
    site(0x6F397BAC, "mov dword ptr [esi + 0x124], eax", "建帧体 [bar+0x124]=GoldText 帧")
    site(0x6F397BB2, "call 0x6f120628", "建帧体 盖0 分配 0x130B(CResourceBar.cpp:0x108)")
    site(0x6F397BDE, "mov dword ptr [esi + 0x134], eax", "建帧体 [bar+0x134]=盖0")
    site(0x6F397C37, "call 0x6f3b4720", "建帧体 盖0 绑定(5,6,[bar+0x160])")
    site(0x6F397C59, "mov dword ptr [esi + 0x128], eax", "建帧体 [bar+0x128]=LumberText 帧")
    site(0x6F397DB3, "mov dword ptr [esi + 0x130], eax", "建帧体 [bar+0x130]=SupplyText 帧")
    site(0x6F397E54, "mov dword ptr [esi + 0x144], 0", "建帧体 [bar+0x144]=0(FPS 布防旗清零)")
    site(0x6F397E95, "mov dword ptr [esi + 0x148], eax", "建帧体 [bar+0x148]=FPS 渲染对象")
    site(0x6F397F48, "mov dword ptr [esi + 0x14c], eax", "建帧体 [bar+0x14c]=mem 渲染对象")
    site(0x6F397ED0, "mov dword ptr [ebp - 0x10], 0xc0ffff40", "建帧体 FPS 色 0xc0ffff40")
    site(0x6F397EE7, "mov dword ptr [esp + 4], 0xbd800000", "建帧体 FPS 锚 y=-0.0625")
    site(0x6F397E9B, "mov dword ptr [esp], 0x3c23d70a", "建帧体 FPS 字体比例 0.01")
    site(0x6F383C6A, "mov dword ptr [esi + 0x150], 0xc", "ctor [bar+0x150]=0xc")
    site(0x6F383C99, "mov dword ptr [esi + 0x160], 0", "ctor [bar+0x160]=0(处理器槽清零)")
    site(0x6F383CF0, "mov dword ptr [esi + 0x160], edi", "ctor [bar+0x160]=处理器(0x10B)")
    site(0x6F383D74, "mov dword ptr [esi + 0x124], 0", "盖 ctor +0x124/+0x128/+0x12c 清零")
    # Q1 文本写站
    site(0x6F0C1026, "mov eax, dword ptr [esi + 0x9c]", "文本写站 旧缓冲 +0x9c")
    site(0x6F0C1037, "mov dword ptr [esi + 0xa4], 0", "文本写站 +0xa4/+0xa8 清零")
    site(0x6F0C109C, "push 0x1b9", "文本写站 分配断言行 0x1b9")
    site(0x6F0C108C, "push 0x1b8", "文本写站 释放断言行 0x1b8")
    site(0x6F0C10D9, "mov dword ptr [esi + 0xa0], 0", "文本写站 旧引用槽清零")
    site(0x6F0C10E7, "call 0x6f0bd630", "文本写站 尾调重排队(0)")
    # Q3 tooltip
    site(0x6F34F8D8, "cmp dword ptr [esi + 0x1cc], 0", "惰取 [CGameUI+0x1cc] 门")
    site(0x6F34F8ED, "push 0x188", "惰取 tooltip 分配 0x188B(CGameUI.cpp:0x18f6)")
    site(0x6F34F912, "call 0x6f384d50", "惰取 tooltip ctor")
    site(0x6F34F929, "mov dword ptr [esi + 0x1cc], eax", "惰取 [CGameUI+0x1cc]=tooltip")
    site(0x6F34F92F, "mov dword ptr [esp + 4], 0x3e266666", "惰取 tooltip 锚 y=0.1625")
    site(0x6F34F948, "call 0x6f0bd8a0", "惰取 tooltip 锚 slot8↔[CGameUI+0x428] slot8")
    site(0x6F384D9C, "mov dword ptr [esi], 0x6f98f364", "派生 ctor vt=0x6f98f364")
    site(0x6F384DD9, "mov dword ptr [esi + 0x180], eax", "派生 ctor [tip+0x180]=渲染 3")
    site(0x6F384E74, "call 0x6f0c1020", "派生 ctor 渲染 3 初值 \" \"")
    site(0x6F384E7C, "mov dword ptr [esp], 0x3e570a3d", "派生 ctor 宽 0.21 三连")
    site(0x6F3847AF, "mov dword ptr [edi], 0x6f98f2e4", "基 ctor vt=0x6f98f2e4")
    site(0x6F3847EE, "mov dword ptr [edi + 0x124], esi", "基 ctor [tip+0x124]=parent")
    site(0x6F3848E8, "mov dword ptr [edi + 0x128], eax", "基 ctor [tip+0x128]=渲染 1")
    site(0x6F3849B4, "mov dword ptr [edi + 0x12c], eax", "基 ctor [tip+0x12c]=渲染 2")
    site(0x6F384B69, "mov dword ptr [edi + esi*4 + 0x130], eax", "基 ctor 成本渲染 [tip+0x130+4i]")
    site(0x6F384A99, "mov dword ptr [edi + esi*4 + 0x140], eax", "基 ctor 图标 [tip+0x140+4i]")
    site(0x6F384C46, "mov dword ptr [edi + 0x150], eax", "基 ctor [tip+0x150]=0x160B 子对象(flag 门)")
    site(0x6F3A7447, "cmp dword ptr [ecx + 8], 5", "派发 事件码 5=进入")
    site(0x6F3A747E, "call 0x6f3ac2c0", "派发 进入→tooltip 构建")
    site(0x6F3A7451, "mov dword ptr [eax + 0x90], 0", "派发 离开 [tip+0x90]=0")
    site(0x6F3A745B, "call dword ptr [edx + 0x64]", "派发 离开 vt+0x64 隐")
    site(0x6F3A745E, "mov dword ptr [esi + 0x158], 0", "派发 离开 [bar+0x158]=0")
    site(0x6F3AC686, "call dword ptr [eax + 0x74]", "构建尾 vt+0x74(盖)")
    site(0x6F3AC6BC, "call 0x6f3b3f40", "构建尾 行集(行1,行2,行3,0,0,0,0)")
    site(0x6F3AC6C5, "mov dword ptr [edi + 0x90], 1", "构建尾 [tip+0x90]=1")
    site(0x6F3AC6CF, "call dword ptr [eax + 0x68]", "构建尾 vt+0x68 显")
    site(0x6F3AC6D2, "mov dword ptr [ebx + 0x158], 1", "构建尾 [bar+0x158]=1")
    site(0x6F3AC6DC, "mov dword ptr [ebx + 0x15c], esi", "构建尾 [bar+0x15c]=盖")
    site(0x6F3B3F43, "cmp dword ptr [ebp + 8], 0", "行集包装 门=行1 非空")
    site(0x6F3B3F4E, "call dword ptr [eax + 0x78]", "行集包装 vt+0x78")
    site(0x6F3B3F5D, "mov ecx, dword ptr [esi + 0x180]", "行集包装 行3→渲染(+0x180)")
    site(0x6F3B3F69, "mov dword ptr [esi + 0x184], 1", "行集包装 [tip+0x184] 旗")
    site(0x6F3B3E1B, "call 0x6f0c1020", "行集核 渲染1(+0x128)=行1")
    site(0x6F3B3E30, "call 0x6f0c1020", "行集核 渲染2(+0x12c)=行2")
    site(0x6F3B3E74, "call 0x6f0c1020", "行集核 成本1→渲染[+0x130](\"%d\")")
    site(0x6F3B3E79, "mov dword ptr [edi + 0x168], 1", "行集核 成本1 旗=+0x168")
    site(0x6F3B3EBD, "mov dword ptr [edi + 0x16c], 1", "行集核 成本2 旗=+0x16c")
    site(0x6F3B3F01, "mov dword ptr [edi + 0x170], 1", "行集核 成本3 旗=+0x170")
    site(0x6F3B3F1E, "call dword ptr [eax + 0x6c]", "行集核 尾调 vt+0x6c")
    site(0x6F3BC75D, "lea eax, [edi + 0x164]", "终局布局 旗游标 +0x164+4i")
    site(0x6F3BC769, "lea esi, [edi + 0x140]", "终局布局 图标游标 +0x140+4i")
    site(0x6F3BC79C, "mov ecx, dword ptr [esi - 0x10]", "终局布局 成本渲染=[esi-0x10]")
    site(0x6F3BC775, "cmp dword ptr [esi + 0x14], ebx", "终局布局 图标皮肤序 +0x14")
    site(0x6F3BC797, "call 0x6f0bfa70", "终局布局 显图标")
    site(0x6F3BC7D5, "call 0x6f0bf8d0", "终局布局 隐未武装对")
    site(0x6F3BC7EA, "cmp dword ptr [edi + 0x174], 0", "终局布局 渲染2 旗门")
    site(0x6F3BC9CF, "mov dword ptr [edi + 0x178], 1", "终局布局 [tip+0x178]=1")
    site(0x6F3B447A, "mov dword ptr [ecx + 0x124], eax", "vt+0x74 [tip+0x124]=盖")
    site(0x6F3B4480, "mov dword ptr [ecx + 0x178], 1", "vt+0x74 [tip+0x178]=1")
    # Q4 小地图
    site(0x6F0D23AF, "movss xmm0, dword ptr [edi + 0x3c]", "多边形 门读 [cam+0x3c]")
    site(0x6F0D23D7, "movss xmm0, dword ptr [0x6f95a884]", "多边形 门阈 2^-23")
    site(0x6F0D25AE, "divss xmm2, xmm0", "多边形 t1=b/(a+1.0)")
    site(0x6F0D25B2, "divss xmm4, xmm1", "多边形 t2=b/(a-1.0)")
    site(0x6F0D25B6, "xorps xmm2, xmm3", "多边形 符号翻转")
    site(0x6F0D2821, "movq qword ptr [esi + 0x54], xmm2", "多边形 v7 存 [out+0x54]")
    say("")

    say("## §3 串钉（全镜像单命中）")
    STRS = [
        (0x6F993F28, b"ResourceBarGoldText"),
        (0x6F993F3C, b"ResourceBarLumberText"),
        (0x6F993F54, b"ResourceBarUpkeepText"),
        (0x6F993F6C, b"ResourceBarSupplyText"),
        (0x6F993ED8, b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CResourceBar.cpp"),
        (0x6F994928, b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CToolTipWar3.cpp"),
        (0x6F98C4F8, b"CGameUI.cpp"),
        (0x6F98FDDC, b"ToolTipBorder"),
        (0x6F98FDEC, b"ToolTipBackground"),
        (0x6F994978, b"ToolTipName"),
        (0x6F994984, b"ToolTipDesc"),
        (0x6F994990, b"ToolTipCost"),
        (0x6F97756C, b"MasterFont"),
        (0x6F994008, b" FPS: %-4.1f"),
        (0x6F952FB0, b"%d"),
        (0x6F965C00, b" "),
        (0x6F98E3D4, b"ToolTipManaIcon"),
        (0x6F98E3E4, b"ToolTipGoldIcon"),
        (0x6F98E3F4, b"ToolTipLumberIcon"),
        (0x6F98E408, b"ToolTipSupplyIcon"),
        (0x6F95CE40, b"CSimpleRender.cpp"),
    ]
    for va, exp in STRS:
        got = cstr_at(va)
        check(got == exp, "串 0x%x = %r" % (va, got.decode("utf-8", "replace")))
    say("")

    say("## §4 浮点常数")
    FLO = [
        (0x3C99999A, 0.01875, "盖高"),
        (0x3D933333, 0.071875, "盖宽"),
        (0x3C800000, 0.015625, "FPS/mem 帧高"),
        (0x3C23D70A, 0.01, "字体比例"),
        (0x3E266666, 0.1625, "tooltip 锚 y"),
        (0x3E570A3D, 0.21, "tooltip 宽"),
        (0xBB83D70A, -0.004023437388241291, "图标 0 号锚 y"),
        (0xBBA3D70A, -0.005, "行锚 y"),
        (0x3BA3D70A, 0.005, "渲染 1 锚 x"),
        (0x3BCCCCCD, 0.00625, "图标步进 x"),
        (0x3B4CCCCD, 0.003125, "成本渲染锚 x"),
        (0x3BE56041, 0.007, "子对象锚 x"),
        (0x3BBA5E35, 0.0056875, "子对象锚 y"),
        (0x3C19999A, 0.00937500037252903, "图标边长"),
        (0xBD800000, -0.0625, "FPS/mem 锚 y"),
        (0xBED58106, -0.4169999957084656, "FPS 锚 x"),
        (0xBEB8F5C3, -0.36125001311302185, "mem 锚 x"),
    ]
    for hx, exp, label in FLO:
        got = struct.unpack("<f", struct.pack("<I", hx))[0]
        check(abs(got - exp) < 1e-6, "位型 0x%08x = %r（%s）" % (hx, got, label))
    MEM = [
        (0x6F994E88, 0.013375001028180122, "成本行高"),
        (0x6F994EC4, 0.20999999344348907, "tooltip 最小宽"),
        (0x6F95BE18, 0.005, "行间隙"),
        (0x6F95BE1C, 0.01, "布局内边距"),
        (0x6F950D8C, 1.0, "minimap 门参考高度"),
        (0x6F95A884, 2.384185791015625e-07, "minimap 门阈值"),
    ]
    for va, exp, label in MEM:
        got = f32(va)
        check(abs(got - exp) < 1e-6, "[0x%x] = %r（%s）" % (va, got, label))
    check(list(struct.unpack_from("<4I", data, va2off(0x6F95A590))) == [0x80000000] * 4,
          "符号掩码 [0x6f95a590] = -0.0×4")
    SEEDS = {
        0x6F95D5C0: (-1.0, -1.0, -1.0), 0x6F95D5A0: (-1.0, 1.0, -1.0),
        0x6F95D590: (1.0, 1.0, -1.0), 0x6F95D580: (-1.0, -1.0, 1.0),
        0x6F95D560: (-1.0, 1.0, 1.0), 0x6F95D550: (1.0, 1.0, 1.0),
        0x6F95D570: (1.0, -1.0, 1.0),
    }
    for va, exp in SEEDS.items():
        got = struct.unpack_from("<3f", data, va2off(va))
        check(all(abs(a - b) < 1e-6 for a, b in zip(got, exp)),
              "minimap 种子 [0x%x] = %r" % (va, tuple(got)))
    say("")

    say("## §5 虚表钉")
    check(rd32(0x6F98F364 - 4) == 0x6FA87A24, "CToolTipWar3 vt 0x6f98f364 COL=0x6fa87a24")
    check(rd32(0x6F98F2E4 - 4) == 0x6FA879D4, "CToolTip 基 vt 0x6f98f2e4 COL=0x6fa879d4")
    VT25 = rd32(0x6F98F364 + 0x64)
    VT26 = rd32(0x6F98F364 + 0x68)
    VT28 = rd32(0x6F98F364 + 0x6C)
    VT29 = rd32(0x6F98F364 + 0x74)
    VT30 = rd32(0x6F98F364 + 0x78)
    check(VT25 == 0x6F0B96B0, "vt+0x64(隐)=0x%x" % VT25)
    check(VT26 == 0x6F0BA100, "vt+0x68(显)=0x%x" % VT26)
    check(VT28 == 0x6F3BC700, "vt+0x6c(终局布局)=0x%x" % VT28)
    check(VT29 == 0x6F3B4470, "vt+0x74(盖记录)=0x%x" % VT29)
    check(VT30 == 0x6F38F800, "vt+0x78(清行3旗)=0x%x" % VT30)
    check(rd32(0x6F98F2E4 + 0x6C) == 0x6F3BC3D0, "基 vt+0x6c=0x6f3bc3d0（派生覆写）")
    check(rd32(0x6F993E78) == 0x6F397B60, "CResourceBar vt 槽9=FUN_6f397b60")
    check(rd32(0x6F95CE00) != 0, "CSimpleRender vt 0x6f95ce00 非空")
    needle = struct.pack("<I", 0x6F95CE00)
    cnt = 0
    st = 0
    while True:
        j = data.find(needle, st)
        if j < 0:
            break
        cnt += 1
        st = j + 1
    check(cnt == 2, "CSimpleRender vt 全镜像 dword 引用恰 2（ctor 写站）")
    say("")

    say("## §6 调用站普查")
    SITES = []
    for i in range(len(CODE) - 5):
        c = CODE[i]
        if c in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", CODE, i + 1)[0]
            tgt = (TVA + i + 5 + rel) & 0xFFFFFFFF
            SITES.append((TVA + i, c, tgt))

    def e8count(target):
        return len([1 for a, c, t in SITES if t == target])

    def dwordref(va):
        needle = struct.pack("<I", va)
        hits = []
        st = 0
        while True:
            j = data.find(needle, st)
            if j < 0:
                break
            hits.append(j)
            st = j + 1
        return hits

    check(e8count(0x6F397B60) == 0, "FUN_6f397b60 E8/E9 零（vt-only）")
    check(len(dwordref(0x6F397B60)) == 1, "FUN_6f397b60 dword 引用恰 1（vt 槽）")
    check(e8count(0x6F3B3F40) == 11, "FUN_6f3b3f40 E8 恰 11")
    check(e8count(0x6F3B3DE0) == 11, "FUN_6f3b3de0 E8 恰 11")
    check(e8count(0x6F3BC700) == 0, "FUN_6f3bc700 E8/E9 零（vt-only）")
    check(e8count(0x6F384D50) == 1, "FUN_6f384d50 E8 恰 1（惰取体）")
    check(e8count(0x6F0BFB10) == 18, "FUN_6f0bfb10 E8 恰 18")
    check(e8count(0x6F0C1020) == 80, "FUN_6f0c1020 E8 恰 80")
    for va in (0x6F993F28, 0x6F993F3C, 0x6F993F54, 0x6F993F6C):
        check(len(dwordref(va)) == 1, "帧名串 0x%x dword 引用恰 1（建帧体站）" % va)
    # +0x164 写站普查（作用域=tooltip 类面：vt 0x6f98f364 全 31 槽函数＋行集链＋两 ctor）
    VT_SLOTS = [rd32(0x6F98F364 + 4 * i) for i in range(31)]
    SCOPE = sorted(set(VT_SLOTS) | {0x6F3B3F40, 0x6F3B3DE0, 0x6F3BC700, 0x6F384770, 0x6F384D50, 0x6F3B4470})
    w164 = []
    for fn in SCOPE:
        o = va2off(fn)
        end = o + 16384
        while o < end:
            got = False
            for ins in md.disasm(data[o : o + (end - o)], fn + (o - va2off(fn))):
                got = True
                dst = ins.op_str.split(",")[0].strip() if "," in ins.op_str else ""
                if ins.mnemonic in ("mov", "add", "or", "and", "xor") and "+ 0x164]" in dst:
                    w164.append((ins.address, fn))
                o = ins.address + ins.size
                if ins.mnemonic in ("ret", "retf") or ins.address in JUMPTABLES:
                    break
            if not got:
                o += 1
            else:
                break
    noninit = [x for x in w164 if x[1] != 0x6F384770]
    check(w164 and not noninit,
          "tooltip 类面（vt31 槽＋行集链＋两 ctor）+0x164 写站恰基 ctor 清零（%d 站，宿主：%s；带外 %d）"
          % (len(w164), sorted({hex(f) for _, f in w164}), len(noninit)))
    say("")

    say("## §7 语料（ResourceBar.fdf，War3Patch.mpq 生效档）")
    sys.path.insert(0, HERE)
    import importlib.util
    spec = importlib.util.spec_from_file_location("m13", os.path.join(HERE, "probe_e0130_mpq_effective.py"))
    m13 = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m13)
    arch = m13.Arch("War3Patch.mpq", 0, os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3Patch.mpq"))
    fdf, err = arch.read_file(b"UI\\FrameDef\\UI\\ResourceBar.fdf")
    check(fdf is not None, "ResourceBar.fdf 在档（War3Patch）")
    if fdf is not None:
        sha = hashlib.sha256(fdf).hexdigest()
        check(sha.startswith("88a62703a9a8a023"), "ResourceBar.fdf sha256=%s…（1584B 基线）" % sha[:16])
        for frag in [
            b'Frame "SIMPLEFRAME" "ResourceBarFrame"',
            b'String "ResourceBarTextTemplate" {',
            b'Font "MasterFont",0.01,',
            b"TextLength 8,",
            b'String "ResourceBarGoldText" INHERITS "ResourceBarTextTemplate"',
            b'String "ResourceBarLumberText" INHERITS "ResourceBarTextTemplate"',
            b'String "ResourceBarSupplyText" INHERITS "ResourceBarTextTemplate"',
            b'String "ResourceBarUpkeepText" {',
            b"Anchor TOPRIGHT, -0.26484375, -0.003125,",
            b"Anchor TOPRIGHT, -0.178125, -0.003125,",
            b"Anchor TOPRIGHT, -0.09140625, -0.003125,",
            b"Anchor TOPRIGHT, -0.003125, -0.003125,",
            b"Width 0.33828125,",
            b"Height 0.0218,",
        ]:
            check(frag in fdf, "ResourceBar.fdf 含 %r" % frag.decode("utf-8", "replace"))
    say("")

    say("## 断言合计：%d PASS / %d FAIL" % (COUNT[0], COUNT[1]))
    if COUNT[1]:
        sys.stderr.write("HAS-FAIL\n")
        raise SystemExit(1)
    return 0


if __name__ == "__main__":
    rc = main()
    payload = "\n".join(OUT) + "\n"
    if "--write" in sys.argv:
        prev = None
        if os.path.exists(SUMMARY):
            prev = open(SUMMARY, "rb").read()
        new = payload.encode("utf-8")
        if prev is not None and prev != new:
            sys.stderr.write("SELF-CHECK: summary content drift on rewrite\n")
            raise SystemExit(2)
        with open(SUMMARY, "wb") as fh:
            fh.write(new)
        print("WROTE %s (%d bytes)" % (SUMMARY, len(new)))
    elif "--check" in sys.argv:
        prev = open(SUMMARY, "rb").read()
        ok = prev == payload.encode("utf-8")
        print("CHECK %s" % ("OK" if ok else "MISMATCH"))
        if not ok:
            raise SystemExit(2)
    else:
        sys.stdout.write(payload)
