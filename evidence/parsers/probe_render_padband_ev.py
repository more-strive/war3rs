# -*- coding: utf-8 -*-
# R274 探针（RENDER-PADBAND-EV·probe_render_padband_ev.py）：R269 节沿留移交①取证
# ＝0x6f120628 垫带逐桩谱（取证窗·调度派工新窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面①＝垫带 extent R269 既档 join＝[0x6f120628,0x6f120766) 318B/55 条（pre_cc0 无缝
#   ＋prev tail3 e6946f＋post cc run 10＋post 邻体真身片段
#   c601008bc1c3＋tail3 8bc1c3＝R269 注记五十六垫带指纹 sha 9a5157c1… live join）
# ＝主面②＝52 桩逐桩谱＝52 条 ff25 [IAT 槽] 尾跳桩 6B 步距纯紧邻（垫带内真 cc 填充＝0；
#   唯一 0xCC 字节＝桩 0x6f1206a6 的 disp32 LSB＝槽 VA 0x6f94e6cc 低字节巧合）＋尾段真身
#   3 条（mov byte ptr [ecx],0／mov eax,ecx／ret @0x6f120760..0x6f120766）＝52*6+3+2+1=318B
#   逐字节闭合＝垫带形态学＝非单一函数＝IAT 尾跳垫带＋尾部真身收尾（R269 先例承档不猜单一体）
# ＝主面③＝逐桩 IAT resolve＝52 槽全落 Storm.dll IAT 区间 [0x6f94e590,0x6f94e754) 113 槽
#   （导入目录 DataDirectory[1] 手解）＝51 序号形（0x8000|ord）＋1 名称形（桩 0x6f1206d6→
#   槽 0x6f94e6ec raw 0x00b557da hint36 '?SErrSetBlizzardErrorFunction@@YIXP6IXPADH000HH@Z@Z'
#   ＝52 桩唯一名称导入）＝序号语义只登记既档有据项：#401 alloc（R217 slot1＋R269）、
#   #403 free／#507 strdup（e0053 事实⑧四键）、#263／#270／#474（E-0044 既档），其余不猜
# ＝主面④＝census 三通道＝E8 恰 6631 站（头桩 #401 恰 2615＝全游戏最热分配垫）＋E9 恰 1
#   站（唯一＝名称桩 0x6f1206d6←站 0x6f027d6a bytes e967890f00 live join）＋dw 恰 0
#   ＝52 桩全通道零引用桩＝0＝纯代码直调通道（无数据间接引用）
# ＝主面⑤＝Storm!#401 分配垫链路 join＝R269 两站 0x6f162d6e/0x6f162e09（bytes/target live
#   join＝e8b5d8fbff/e81ad8fbff→0x6f120628）＋R217 slot1 站 0x6f6ef91b（e8080da3ff→
#   0x6f120628）＝三站∈头桩 E8 站谱（2615 站机读含）＝IAT 槽 0x6f94e678 raw 0x80000191=#401
#   （R217 既档 join）
# ＝主面⑥＝Storm 桩带前链＋带外锚 join＝前链 15 桩 [0x6f1205ce,0x6f120628) 与垫带无缝相接
#   （6B 步距 ff25 连续 67 桩零 cc＝本区 Storm 桩带簇；链首前=真身 ret4 尾 8be55dc20400+cc1）
#   ＝三带外锚全在前链：0x6f1205ce→#403（e0053 既档）／0x6f1205ec→#263／0x6f120616→#270
#   （E-0044 既档）＋垫带内既档锚：0x6f120688→#507 strdup（e0053）／0x6f1206ee→#474（E-0044）
#   ＝桩序与槽序交错特例＝桩 0x6f1206e2→槽 0x6f94e750（#506）跳引用；垫带未引用槽 3 个
#   {0x6f94e71c(#291)/0x6f94e720(#288)/0x6f94e724(#275)}＝Storm 桩带全域窗沿留（登记不展开）
# ＝join＝R269 注记五十六垫带指纹＋R217 slot1 既档＋e0053 事实⑧四键＋E-0044 既档＋e0046:67
#   memcpy 垫先例形＝骨架引用即闭零重证。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/padband-ev-r274/
#   build_facts→facts.json→gen_probe 模板替换零手抄）；--write 双跑＋--check 同哈希。
import argparse
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-padband-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
RD = next(s for s in secs if s[0] == ".rdata")
DA = next(s for s in secs if s[0] == ".data")

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else 0


def slot_label(slot):
    raw = r32(slot)
    if raw & 0x80000000:
        return ("ordinal", raw & 0x7FFFFFFF, None, None)
    ho = va2off(secs, base + raw)
    hint = struct.unpack("<H", data[ho:ho + 2])[0]
    nm = data[ho + 2:data.find(b"\x00", ho + 2)].decode()
    return ("name", None, nm, hint)


# ===================== PIN（builder 注入·零手抄） =====================
PAD = 0x6F120628
SZ = 318
END = PAD + SZ
PIN_BAND_SHA = "9a5157c1f5e7c76318e22a9caebcd95889fc182be917766543058774da7e39b9"
PIN_PREV_TAIL3 = "e6946f"
PIN_POST_CC_RUN = 10
PIN_POST_NEXT6 = "c601008bc1c3"
PIN_TAIL3 = "8bc1c3"
PIN_SEQ55 = [[1863452200, "ff2578e6946f", "jmp", "dword ptr [0x6f94e678]"], [1863452206, "ff257ce6946f", "jmp", "dword ptr [0x6f94e67c]"], [1863452212, "ff2580e6946f", "jmp", "dword ptr [0x6f94e680]"], [1863452218, "ff2584e6946f", "jmp", "dword ptr [0x6f94e684]"], [1863452224, "ff2588e6946f", "jmp", "dword ptr [0x6f94e688]"], [1863452230, "ff258ce6946f", "jmp", "dword ptr [0x6f94e68c]"], [1863452236, "ff2590e6946f", "jmp", "dword ptr [0x6f94e690]"], [1863452242, "ff2594e6946f", "jmp", "dword ptr [0x6f94e694]"], [1863452248, "ff2598e6946f", "jmp", "dword ptr [0x6f94e698]"], [1863452254, "ff259ce6946f", "jmp", "dword ptr [0x6f94e69c]"], [1863452260, "ff25a0e6946f", "jmp", "dword ptr [0x6f94e6a0]"], [1863452266, "ff25a4e6946f", "jmp", "dword ptr [0x6f94e6a4]"], [1863452272, "ff25a8e6946f", "jmp", "dword ptr [0x6f94e6a8]"], [1863452278, "ff25ace6946f", "jmp", "dword ptr [0x6f94e6ac]"], [1863452284, "ff25b0e6946f", "jmp", "dword ptr [0x6f94e6b0]"], [1863452290, "ff25b4e6946f", "jmp", "dword ptr [0x6f94e6b4]"], [1863452296, "ff25b8e6946f", "jmp", "dword ptr [0x6f94e6b8]"], [1863452302, "ff25bce6946f", "jmp", "dword ptr [0x6f94e6bc]"], [1863452308, "ff25c0e6946f", "jmp", "dword ptr [0x6f94e6c0]"], [1863452314, "ff25c4e6946f", "jmp", "dword ptr [0x6f94e6c4]"], [1863452320, "ff25c8e6946f", "jmp", "dword ptr [0x6f94e6c8]"], [1863452326, "ff25cce6946f", "jmp", "dword ptr [0x6f94e6cc]"], [1863452332, "ff25d0e6946f", "jmp", "dword ptr [0x6f94e6d0]"], [1863452338, "ff25d4e6946f", "jmp", "dword ptr [0x6f94e6d4]"], [1863452344, "ff25d8e6946f", "jmp", "dword ptr [0x6f94e6d8]"], [1863452350, "ff25dce6946f", "jmp", "dword ptr [0x6f94e6dc]"], [1863452356, "ff25e0e6946f", "jmp", "dword ptr [0x6f94e6e0]"], [1863452362, "ff25e4e6946f", "jmp", "dword ptr [0x6f94e6e4]"], [1863452368, "ff25e8e6946f", "jmp", "dword ptr [0x6f94e6e8]"], [1863452374, "ff25ece6946f", "jmp", "dword ptr [0x6f94e6ec]"], [1863452380, "ff25f0e6946f", "jmp", "dword ptr [0x6f94e6f0]"], [1863452386, "ff2550e7946f", "jmp", "dword ptr [0x6f94e750]"], [1863452392, "ff25f4e6946f", "jmp", "dword ptr [0x6f94e6f4]"], [1863452398, "ff25f8e6946f", "jmp", "dword ptr [0x6f94e6f8]"], [1863452404, "ff25fce6946f", "jmp", "dword ptr [0x6f94e6fc]"], [1863452410, "ff2500e7946f", "jmp", "dword ptr [0x6f94e700]"], [1863452416, "ff2504e7946f", "jmp", "dword ptr [0x6f94e704]"], [1863452422, "ff2508e7946f", "jmp", "dword ptr [0x6f94e708]"], [1863452428, "ff250ce7946f", "jmp", "dword ptr [0x6f94e70c]"], [1863452434, "ff2510e7946f", "jmp", "dword ptr [0x6f94e710]"], [1863452440, "ff2514e7946f", "jmp", "dword ptr [0x6f94e714]"], [1863452446, "ff2518e7946f", "jmp", "dword ptr [0x6f94e718]"], [1863452452, "ff2528e7946f", "jmp", "dword ptr [0x6f94e728]"], [1863452458, "ff252ce7946f", "jmp", "dword ptr [0x6f94e72c]"], [1863452464, "ff2530e7946f", "jmp", "dword ptr [0x6f94e730]"], [1863452470, "ff2534e7946f", "jmp", "dword ptr [0x6f94e734]"], [1863452476, "ff2538e7946f", "jmp", "dword ptr [0x6f94e738]"], [1863452482, "ff253ce7946f", "jmp", "dword ptr [0x6f94e73c]"], [1863452488, "ff2540e7946f", "jmp", "dword ptr [0x6f94e740]"], [1863452494, "ff2544e7946f", "jmp", "dword ptr [0x6f94e744]"], [1863452500, "ff2548e7946f", "jmp", "dword ptr [0x6f94e748]"], [1863452506, "ff254ce7946f", "jmp", "dword ptr [0x6f94e74c]"], [1863452512, "c60100", "mov", "byte ptr [ecx], 0"], [1863452515, "8bc1", "mov", "eax, ecx"], [1863452517, "c3", "ret", ""]]
PIN_STUBS = [{"va": 1863452200, "slot": 1872029304, "raw": 2147484049, "kind": "ordinal", "ordinal": 401, "name": None, "hint": None, "e8_count": 2615, "e8_sites": [1862409627, 1862410202, 1862411026, 1862411076, 1862411176, 1862417839, 1862417942, 1862420077], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452206, "slot": 1872029308, "raw": 2147484053, "kind": "ordinal", "ordinal": 405, "name": None, "hint": None, "e8_count": 881, "e8_sites": [1862423035, 1862423355, 1862438178, 1862438327, 1862438571, 1862444802, 1862444949, 1862489595], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452212, "slot": 1872029312, "raw": 2147484149, "kind": "ordinal", "ordinal": 501, "name": None, "hint": None, "e8_count": 872, "e8_sites": [1862417644, 1862418105, 1862421607, 1862424007, 1862424970, 1862510860, 1862570310, 1862570485], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452218, "slot": 1872029316, "raw": 2147484151, "kind": "ordinal", "ordinal": 503, "name": None, "hint": None, "e8_count": 350, "e8_sites": [1862417677, 1862421642, 1862424042, 1862440997, 1862603161, 1862740153, 1862740170, 1862740249], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452224, "slot": 1872029320, "raw": 2147484070, "kind": "ordinal", "ordinal": 422, "name": None, "hint": None, "e8_count": 13, "e8_sites": [1862417742, 1862421688, 1862431971, 1864389064, 1864389300, 1864443685, 1864443918, 1864444159], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452230, "slot": 1872029324, "raw": 2147484073, "kind": "ordinal", "ordinal": 425, "name": None, "hint": None, "e8_count": 12, "e8_sites": [1862424107, 1869611293, 1869611421, 1869623837, 1870325509, 1870383461, 1870383479, 1870383503], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452236, "slot": 1872029328, "raw": 2147484074, "kind": "ordinal", "ordinal": 426, "name": None, "hint": None, "e8_count": 4, "e8_sites": [1862424202, 1869611204, 1869611261, 1869611514], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452242, "slot": 1872029332, "raw": 2147484215, "kind": "ordinal", "ordinal": 567, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862434775], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452248, "slot": 1872029336, "raw": 2147484117, "kind": "ordinal", "ordinal": 469, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1862434805, 1863200736], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452254, "slot": 1872029340, "raw": 2147484213, "kind": "ordinal", "ordinal": 565, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862434785], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452260, "slot": 1872029344, "raw": 2147484216, "kind": "ordinal", "ordinal": 568, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862434815], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452266, "slot": 1872029348, "raw": 2147484118, "kind": "ordinal", "ordinal": 470, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1862432501, 1863201040], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452272, "slot": 1872029352, "raw": 2147484108, "kind": "ordinal", "ordinal": 460, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862434795], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452278, "slot": 1872029356, "raw": 2147484144, "kind": "ordinal", "ordinal": 496, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862432371], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452284, "slot": 1872029360, "raw": 2147484220, "kind": "ordinal", "ordinal": 572, "name": None, "hint": None, "e8_count": 19, "e8_sites": [1862440124, 1863589184, 1863663299, 1863663711, 1863663722, 1863923347, 1863939523, 1864942144], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452290, "slot": 1872029364, "raw": 2147484157, "kind": "ordinal", "ordinal": 509, "name": None, "hint": None, "e8_count": 258, "e8_sites": [1862429421, 1862438033, 1862440144, 1862567437, 1862569834, 1862582545, 1862582673, 1862582801], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452296, "slot": 1872029368, "raw": 2147484155, "kind": "ordinal", "ordinal": 507, "name": None, "hint": None, "e8_count": 295, "e8_sites": [1862429328, 1862429392, 1862430771, 1862437283, 1862437389, 1862571905, 1862576251, 1862577183], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452302, "slot": 1872029372, "raw": 2147484152, "kind": "ordinal", "ordinal": 504, "name": None, "hint": None, "e8_count": 75, "e8_sites": [1862432890, 1862710122, 1862740004, 1862740554, 1862740714, 1862740916, 1862796362, 1862796522], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452308, "slot": 1872029376, "raw": 2147484238, "kind": "ordinal", "ordinal": 590, "name": None, "hint": None, "e8_count": 301, "e8_sites": [1862430698, 1862437324, 1862437992, 1862571839, 1862576187, 1862577211, 1862581100, 1862581244], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452314, "slot": 1872029380, "raw": 2147483927, "kind": "ordinal", "ordinal": 279, "name": None, "hint": None, "e8_count": 21, "e8_sites": [1862432840, 1862465521, 1862569242, 1862569682, 1862576340, 1862708734, 1863195687, 1863531840], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452320, "slot": 1872029384, "raw": 2147483920, "kind": "ordinal", "ordinal": 272, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862435172], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452326, "slot": 1872029388, "raw": 2147483928, "kind": "ordinal", "ordinal": 280, "name": None, "hint": None, "e8_count": 39, "e8_sites": [1862432911, 1862465919, 1862465981, 1862567310, 1862568430, 1862570284, 1862572069, 1862573520], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452332, "slot": 1872029392, "raw": 2147484189, "kind": "ordinal", "ordinal": 541, "name": None, "hint": None, "e8_count": 15, "e8_sites": [1862429132, 1862429160, 1862429871, 1862435944, 1862468129, 1863599398, 1863713889, 1864164797], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452338, "slot": 1872029396, "raw": 2147484190, "kind": "ordinal", "ordinal": 542, "name": None, "hint": None, "e8_count": 30, "e8_sites": [1862427833, 1862431377, 1862431998, 1862433433, 1862435498, 1862439215, 1862439332, 1862440820], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452344, "slot": 1872029400, "raw": 2147484193, "kind": "ordinal", "ordinal": 545, "name": None, "hint": None, "e8_count": 9, "e8_sites": [1862433419, 1862433441, 1862439343, 1863724756, 1863724909, 1864389380, 1864444431, 1864823165], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452350, "slot": 1872029404, "raw": 2147484235, "kind": "ordinal", "ordinal": 587, "name": None, "hint": None, "e8_count": 16, "e8_sites": [1862431320, 1862433368, 1862439138, 1862439255, 1862440763, 1864388817, 1864388978, 1864389214], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452356, "slot": 1872029408, "raw": 2147484233, "kind": "ordinal", "ordinal": 585, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862441009], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452362, "slot": 1872029412, "raw": 2147484191, "kind": "ordinal", "ordinal": 543, "name": None, "hint": None, "e8_count": 12, "e8_sites": [1862432013, 1862467624, 1864388916, 1864389110, 1864389346, 1864443318, 1864443731, 1864443964], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452368, "slot": 1872029416, "raw": 2147484196, "kind": "ordinal", "ordinal": 548, "name": None, "hint": None, "e8_count": 59, "e8_sites": [1862430138, 1862439238, 1862440836, 1862467640, 1862467670, 1862467689, 1862467705, 1862467721], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452374, "slot": 1872029420, "raw": 11884506, "kind": "name", "ordinal": None, "name": "?SErrSetBlizzardErrorFunction@@YIXP6IXPADH000HH@Z@Z", "hint": 36, "e8_count": 0, "e8_sites": [], "e9_count": 1, "e9_sites": [1862434154], "dw_count": 0, "dw_sites": []}, {"va": 1863452380, "slot": 1872029424, "raw": 2147483937, "kind": "ordinal", "ordinal": 289, "name": None, "hint": None, "e8_count": 13, "e8_sites": [1862441435, 1863201307, 1864496610, 1864911258, 1864913115, 1865245435, 1865254587, 1865254827], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452386, "slot": 1872029520, "raw": 2147484154, "kind": "ordinal", "ordinal": 506, "name": None, "hint": None, "e8_count": 334, "e8_sites": [1862468569, 1862570650, 1862576459, 1862580317, 1862593134, 1862596456, 1862596618, 1862604083], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452392, "slot": 1872029428, "raw": 2147484120, "kind": "ordinal", "ordinal": 472, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1862563233, 1869616257], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452398, "slot": 1872029432, "raw": 2147484122, "kind": "ordinal", "ordinal": 474, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1862563259, 1869616280], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452404, "slot": 1872029436, "raw": 2147484127, "kind": "ordinal", "ordinal": 479, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1862563296, 1869616320], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452410, "slot": 1872029440, "raw": 2147484124, "kind": "ordinal", "ordinal": 476, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1862563287, 1869616311], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452416, "slot": 1872029444, "raw": 2147484243, "kind": "ordinal", "ordinal": 595, "name": None, "hint": None, "e8_count": 5, "e8_sites": [1862569737, 1862569876, 1862570967, 1862571030, 1862584678], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452422, "slot": 1872029448, "raw": 2147484218, "kind": "ordinal", "ordinal": 570, "name": None, "hint": None, "e8_count": 24, "e8_sites": [1862580419, 1863663639, 1863663650, 1863663836, 1863663851, 1863663890, 1863663905, 1863664183], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452428, "slot": 1872029452, "raw": 2147484156, "kind": "ordinal", "ordinal": 508, "name": None, "hint": None, "e8_count": 256, "e8_sites": [1862569774, 1862601853, 1862606152, 1862607170, 1862709042, 1862709169, 1862709361, 1862735773], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452434, "slot": 1872029456, "raw": 2147484199, "kind": "ordinal", "ordinal": 551, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862570869], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452440, "slot": 1872029460, "raw": 2147484200, "kind": "ordinal", "ordinal": 552, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862569939], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452446, "slot": 1872029464, "raw": 2147483913, "kind": "ordinal", "ordinal": 265, "name": None, "hint": None, "e8_count": 10, "e8_sites": [1862620281, 1862709946, 1863225394, 1863600756, 1863670274, 1863670699, 1863671055, 1863751264], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452452, "slot": 1872029480, "raw": 2147483917, "kind": "ordinal", "ordinal": 269, "name": None, "hint": None, "e8_count": 14, "e8_sites": [1862619322, 1862619378, 1862619548, 1862620122, 1862620362, 1862710042, 1863225450, 1863596851], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452458, "slot": 1872029484, "raw": 2147483919, "kind": "ordinal", "ordinal": 271, "name": None, "hint": None, "e8_count": 5, "e8_sites": [1862620008, 1862620341, 1863598079, 1863598102, 1863598122], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452464, "slot": 1872029488, "raw": 2147484211, "kind": "ordinal", "ordinal": 563, "name": None, "hint": None, "e8_count": 1, "e8_sites": [1862643435], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452470, "slot": 1872029492, "raw": 2147484110, "kind": "ordinal", "ordinal": 462, "name": None, "hint": None, "e8_count": 3, "e8_sites": [1862708761, 1863926079, 1870765867], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452476, "slot": 1872029496, "raw": 2147484111, "kind": "ordinal", "ordinal": 463, "name": None, "hint": None, "e8_count": 4, "e8_sites": [1862708755, 1863218939, 1863926073, 1870765861], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452482, "slot": 1872029500, "raw": 2147484229, "kind": "ordinal", "ordinal": 581, "name": None, "hint": None, "e8_count": 4, "e8_sites": [1862718484, 1863724853, 1865543290, 1870770132], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452488, "slot": 1872029504, "raw": 2147484222, "kind": "ordinal", "ordinal": 574, "name": None, "hint": None, "e8_count": 6, "e8_sites": [1862719887, 1863888978, 1865591163, 1869448927, 1869449021, 1870787301], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452494, "slot": 1872029508, "raw": 2147484223, "kind": "ordinal", "ordinal": 575, "name": None, "hint": None, "e8_count": 19, "e8_sites": [1862719829, 1863730425, 1865003845, 1865041891, 1865042003, 1865042115, 1865097094, 1865175571], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452500, "slot": 1872029512, "raw": 2147484109, "kind": "ordinal", "ordinal": 461, "name": None, "hint": None, "e8_count": 2, "e8_sites": [1863218945, 1863294442], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}, {"va": 1863452506, "slot": 1872029516, "raw": 2147484217, "kind": "ordinal", "ordinal": 569, "name": None, "hint": None, "e8_count": 14, "e8_sites": [1863226102, 1863226121, 1863670218, 1863670883, 1863672992, 1863673030, 1863715942, 1863893669], "e9_count": 0, "e9_sites": [], "dw_count": 0, "dw_sites": []}]
PIN_CC_BYTES = [{"off": 128, "va": 1863452328}]
PIN_CENSUS = {"e8": 6631, "e9": 1, "dw": 0}
PIN_ZERO_REF = 0
PIN_FRONT_CHAIN = [{"va": 1863452110, "slot": 1872029128, "raw": 2147484051, "kind": "ordinal", "ordinal": 403, "name": None, "hint": None}, {"va": 1863452116, "slot": 1872029124, "raw": 2147484226, "kind": "ordinal", "ordinal": 578, "name": None, "hint": None}, {"va": 1863452122, "slot": 1872029120, "raw": 2147483900, "kind": "ordinal", "ordinal": 252, "name": None, "hint": None}, {"va": 1863452128, "slot": 1872029116, "raw": 2147483901, "kind": "ordinal", "ordinal": 253, "name": None, "hint": None}, {"va": 1863452134, "slot": 1872029112, "raw": 2147483799, "kind": "ordinal", "ordinal": 151, "name": None, "hint": None}, {"va": 1863452140, "slot": 1872029108, "raw": 2147483911, "kind": "ordinal", "ordinal": 263, "name": None, "hint": None}, {"va": 1863452146, "slot": 1872029104, "raw": 2147483912, "kind": "ordinal", "ordinal": 264, "name": None, "hint": None}, {"va": 1863452152, "slot": 1872029100, "raw": 2147483914, "kind": "ordinal", "ordinal": 266, "name": None, "hint": None}, {"va": 1863452158, "slot": 1872029092, "raw": 2147483948, "kind": "ordinal", "ordinal": 300, "name": None, "hint": None}, {"va": 1863452164, "slot": 1872029088, "raw": 2147483915, "kind": "ordinal", "ordinal": 267, "name": None, "hint": None}, {"va": 1863452170, "slot": 1872029084, "raw": 2147483941, "kind": "ordinal", "ordinal": 293, "name": None, "hint": None}, {"va": 1863452176, "slot": 1872029080, "raw": 2147483916, "kind": "ordinal", "ordinal": 268, "name": None, "hint": None}, {"va": 1863452182, "slot": 1872029076, "raw": 2147483918, "kind": "ordinal", "ordinal": 270, "name": None, "hint": None}, {"va": 1863452188, "slot": 1872029072, "raw": 2147484071, "kind": "ordinal", "ordinal": 423, "name": None, "hint": None}, {"va": 1863452194, "slot": 1872029300, "raw": 2147484113, "kind": "ordinal", "ordinal": 465, "name": None, "hint": None}]
PIN_FRONT_PRE_HEAD8 = "5b8be55dc20400cc"
PIN_STORM_IAT = {"dll": "Storm.dll", "iat_lo": 1872029072, "iat_hi": 1872029524, "entries": 113}
PIN_SLOTSEG = [{"va": 1872029304, "raw": 2147484049, "kind": "ordinal", "ordinal": 401, "name": None, "hint": None}, {"va": 1872029308, "raw": 2147484053, "kind": "ordinal", "ordinal": 405, "name": None, "hint": None}, {"va": 1872029312, "raw": 2147484149, "kind": "ordinal", "ordinal": 501, "name": None, "hint": None}, {"va": 1872029316, "raw": 2147484151, "kind": "ordinal", "ordinal": 503, "name": None, "hint": None}, {"va": 1872029320, "raw": 2147484070, "kind": "ordinal", "ordinal": 422, "name": None, "hint": None}, {"va": 1872029324, "raw": 2147484073, "kind": "ordinal", "ordinal": 425, "name": None, "hint": None}, {"va": 1872029328, "raw": 2147484074, "kind": "ordinal", "ordinal": 426, "name": None, "hint": None}, {"va": 1872029332, "raw": 2147484215, "kind": "ordinal", "ordinal": 567, "name": None, "hint": None}, {"va": 1872029336, "raw": 2147484117, "kind": "ordinal", "ordinal": 469, "name": None, "hint": None}, {"va": 1872029340, "raw": 2147484213, "kind": "ordinal", "ordinal": 565, "name": None, "hint": None}, {"va": 1872029344, "raw": 2147484216, "kind": "ordinal", "ordinal": 568, "name": None, "hint": None}, {"va": 1872029348, "raw": 2147484118, "kind": "ordinal", "ordinal": 470, "name": None, "hint": None}, {"va": 1872029352, "raw": 2147484108, "kind": "ordinal", "ordinal": 460, "name": None, "hint": None}, {"va": 1872029356, "raw": 2147484144, "kind": "ordinal", "ordinal": 496, "name": None, "hint": None}, {"va": 1872029360, "raw": 2147484220, "kind": "ordinal", "ordinal": 572, "name": None, "hint": None}, {"va": 1872029364, "raw": 2147484157, "kind": "ordinal", "ordinal": 509, "name": None, "hint": None}, {"va": 1872029368, "raw": 2147484155, "kind": "ordinal", "ordinal": 507, "name": None, "hint": None}, {"va": 1872029372, "raw": 2147484152, "kind": "ordinal", "ordinal": 504, "name": None, "hint": None}, {"va": 1872029376, "raw": 2147484238, "kind": "ordinal", "ordinal": 590, "name": None, "hint": None}, {"va": 1872029380, "raw": 2147483927, "kind": "ordinal", "ordinal": 279, "name": None, "hint": None}, {"va": 1872029384, "raw": 2147483920, "kind": "ordinal", "ordinal": 272, "name": None, "hint": None}, {"va": 1872029388, "raw": 2147483928, "kind": "ordinal", "ordinal": 280, "name": None, "hint": None}, {"va": 1872029392, "raw": 2147484189, "kind": "ordinal", "ordinal": 541, "name": None, "hint": None}, {"va": 1872029396, "raw": 2147484190, "kind": "ordinal", "ordinal": 542, "name": None, "hint": None}, {"va": 1872029400, "raw": 2147484193, "kind": "ordinal", "ordinal": 545, "name": None, "hint": None}, {"va": 1872029404, "raw": 2147484235, "kind": "ordinal", "ordinal": 587, "name": None, "hint": None}, {"va": 1872029408, "raw": 2147484233, "kind": "ordinal", "ordinal": 585, "name": None, "hint": None}, {"va": 1872029412, "raw": 2147484191, "kind": "ordinal", "ordinal": 543, "name": None, "hint": None}, {"va": 1872029416, "raw": 2147484196, "kind": "ordinal", "ordinal": 548, "name": None, "hint": None}, {"va": 1872029420, "raw": 11884506, "kind": "name", "ordinal": None, "name": "?SErrSetBlizzardErrorFunction@@YIXP6IXPADH000HH@Z@Z", "hint": 36}, {"va": 1872029424, "raw": 2147483937, "kind": "ordinal", "ordinal": 289, "name": None, "hint": None}, {"va": 1872029428, "raw": 2147484120, "kind": "ordinal", "ordinal": 472, "name": None, "hint": None}, {"va": 1872029432, "raw": 2147484122, "kind": "ordinal", "ordinal": 474, "name": None, "hint": None}, {"va": 1872029436, "raw": 2147484127, "kind": "ordinal", "ordinal": 479, "name": None, "hint": None}, {"va": 1872029440, "raw": 2147484124, "kind": "ordinal", "ordinal": 476, "name": None, "hint": None}, {"va": 1872029444, "raw": 2147484243, "kind": "ordinal", "ordinal": 595, "name": None, "hint": None}, {"va": 1872029448, "raw": 2147484218, "kind": "ordinal", "ordinal": 570, "name": None, "hint": None}, {"va": 1872029452, "raw": 2147484156, "kind": "ordinal", "ordinal": 508, "name": None, "hint": None}, {"va": 1872029456, "raw": 2147484199, "kind": "ordinal", "ordinal": 551, "name": None, "hint": None}, {"va": 1872029460, "raw": 2147484200, "kind": "ordinal", "ordinal": 552, "name": None, "hint": None}, {"va": 1872029464, "raw": 2147483913, "kind": "ordinal", "ordinal": 265, "name": None, "hint": None}, {"va": 1872029468, "raw": 2147483939, "kind": "ordinal", "ordinal": 291, "name": None, "hint": None}, {"va": 1872029472, "raw": 2147483936, "kind": "ordinal", "ordinal": 288, "name": None, "hint": None}, {"va": 1872029476, "raw": 2147483923, "kind": "ordinal", "ordinal": 275, "name": None, "hint": None}, {"va": 1872029480, "raw": 2147483917, "kind": "ordinal", "ordinal": 269, "name": None, "hint": None}, {"va": 1872029484, "raw": 2147483919, "kind": "ordinal", "ordinal": 271, "name": None, "hint": None}, {"va": 1872029488, "raw": 2147484211, "kind": "ordinal", "ordinal": 563, "name": None, "hint": None}, {"va": 1872029492, "raw": 2147484110, "kind": "ordinal", "ordinal": 462, "name": None, "hint": None}, {"va": 1872029496, "raw": 2147484111, "kind": "ordinal", "ordinal": 463, "name": None, "hint": None}, {"va": 1872029500, "raw": 2147484229, "kind": "ordinal", "ordinal": 581, "name": None, "hint": None}, {"va": 1872029504, "raw": 2147484222, "kind": "ordinal", "ordinal": 574, "name": None, "hint": None}, {"va": 1872029508, "raw": 2147484223, "kind": "ordinal", "ordinal": 575, "name": None, "hint": None}, {"va": 1872029512, "raw": 2147484109, "kind": "ordinal", "ordinal": 461, "name": None, "hint": None}, {"va": 1872029516, "raw": 2147484217, "kind": "ordinal", "ordinal": 569, "name": None, "hint": None}, {"va": 1872029520, "raw": 2147484154, "kind": "ordinal", "ordinal": 506, "name": None, "hint": None}]
PIN_SLOTSEG_UNREF = [1872029468, 1872029472, 1872029476]
PIN_JOINS = {"r269_s1": {"site": 1863724398, "bytes": "e8b5d8fbff", "target": 1863452200}, "r269_s2": {"site": 1863724553, "bytes": "e81ad8fbff", "target": 1863452200}, "r217_s1": {"site": 1869543707, "bytes": "e8080da3ff", "target": 1863452200}, "e9_name_stub": {"site": 1862434154, "bytes": "e967890f00", "target": 1863452374}}
# =====================================================================


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    A("RENDER-PADBAND-EV R274 probe — 0x6f120628 垫带逐桩谱（52 桩 IAT resolve＋尾段真身）")
    A("G0 Game.dll sha256 = %s" % GAME_DLL_SHA256)
    check(GAME_DLL_SHA256.startswith("e04d1716"), "G0 sha prefix")

    # ---- S1 垫带 extent R269 join ----
    body = rb(PAD, SZ)
    band_sha = hashlib.sha256(body).hexdigest()
    check(len(body) == SZ, "S1 band size 318")
    check(band_sha == PIN_BAND_SHA, "S1 band sha live==PIN")
    check(PIN_BAND_SHA.startswith("9a5157c1"), "S1 band sha R269 既档指纹 join")
    check(rb(PAD - 3, 3).hex() == PIN_PREV_TAIL3, "S1 prev_tail3")
    check(PIN_PREV_TAIL3 == "e6946f", "S1 prev_tail3 R269 既档 join")
    run = 0
    post = rb(END, 64)
    while post[run] == 0xCC:
        run += 1
    check(run == PIN_POST_CC_RUN, "S1 post cc run live==PIN")
    check(run == 10, "S1 post cc run=10 R269 既档 join")
    check(rb(END + run, 6).hex() == PIN_POST_NEXT6, "S1 post next head6 live==PIN")
    check(PIN_POST_NEXT6 == "c601008bc1c3", "S1 post 邻体真身片段形")
    check(rb(END - 3, 3).hex() == PIN_TAIL3, "S1 tail3 live==PIN")
    check(PIN_TAIL3 == "8bc1c3", "S1 tail3 R269 既档 join")
    A("S1 垫带 [0x6f120628,0x6f120766) 318B sha=%s…（R269 指纹 join）prev_tail3=%s post_cc=%d post_next=%s tail3=%s"
      % (PIN_BAND_SHA[:8], PIN_PREV_TAIL3, run, PIN_POST_NEXT6, PIN_TAIL3))

    # ---- S2 全 SEQ 55 条 ----
    insns = []
    for ins in md.disasm(body, PAD):
        insns.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
    check(len(insns) == 55, "S2 seq count 55")
    check(len(PIN_SEQ55) == 55, "S2 PIN seq count 55")
    live = [(a, h, m, o) for a, h, m, o in insns]
    pin = [(a, h, m, o) for a, h, m, o in PIN_SEQ55]
    check(live == pin, "S2 SEQ55 live==PIN 逐位")
    last_end = insns[-1][0] + len(bytes.fromhex(insns[-1][1]))
    check(last_end == END, "S2 seq covers band")
    stubs_live = [i for i in insns if i[2] == "jmp" and i[1].startswith("ff25")]
    tails_live = [i for i in insns if not (i[2] == "jmp" and i[1].startswith("ff25"))]
    check(len(stubs_live) == 52, "S2 52 stub insns")
    check(len(tails_live) == 3, "S2 3 tail insns")
    check(tails_live[0][1] == "c60100" and tails_live[1][1] == "8bc1" and tails_live[2][1] == "c3",
          "S2 tail body c60100/8bc1/c3")
    check(52 * 6 + 3 + 2 + 1 == SZ, "S2 52*6+6=318B 闭合")
    A("S2 SEQ55＝52 jmp 桩＋3 真身（%s/%s/%s @0x6f120760）＝52*6+3+2+1=318B"
      % (tails_live[0][1], tails_live[1][1], tails_live[2][1]))

    # ---- S3 逐桩 IAT resolve ----
    check(len(PIN_STUBS) == 52, "S3 PIN stubs 52")
    ordn = 0
    namen = 0
    for i, ps in enumerate(PIN_STUBS):
        va = ps["va"]
        b = rb(va, 6)
        check(b[:2] == b"\xff\x25", "S3 stub %d bytes" % i)
        slot = struct.unpack("<I", b[2:6])[0]
        check(slot == ps["slot"], "S3 stub %d slot" % i)
        check(va == PAD + i * 6, "S3 stub %d 6B 步距" % i)
        kind, ordinal, nm, hint = slot_label(slot)
        check(kind == ps["kind"], "S3 stub %d kind" % i)
        if kind == "ordinal":
            check(ordinal == ps["ordinal"], "S3 stub %d ordinal" % i)
            ordn += 1
        else:
            check(nm == ps["name"], "S3 stub %d name" % i)
            check(hint == ps["hint"], "S3 stub %d hint" % i)
            namen += 1
    check(ordn == 51 and namen == 1, "S3 51 ordinal + 1 name")
    # 桩序与槽序交错特例
    idx_e2 = next(i for i, s in enumerate(PIN_STUBS) if s["va"] == 0x6F1206E2)
    check(PIN_STUBS[idx_e2]["slot"] == 0x6F94E750, "S3 交错桩 0x6f1206e2→0x6f94e750")
    slot_seq = [s["slot"] for s in PIN_STUBS]
    check(slot_seq != sorted(slot_seq), "S3 桩序≠槽序（交错形）")
    A("S3 52 桩 IAT resolve：51 序号形＋1 名称形；交错特例 0x6f1206e2→[0x6f94e750]")

    # ---- S4 名称桩 ----
    nps = next(s for s in PIN_STUBS if s["kind"] == "name")
    check(nps["va"] == 0x6F1206D6, "S4 name stub va")
    check(nps["slot"] == 0x6F94E6EC, "S4 name slot")
    check(nps["raw"] == 0x00B557DA, "S4 name raw RVA")
    check(nps["hint"] == 36, "S4 name hint 36")
    check(nps["name"] == "?SErrSetBlizzardErrorFunction@@YIXP6IXPADH000HH@Z@Z",
          "S4 name string")
    A("S4 名称桩 0x6f1206d6→[0x6f94e6ec] raw=0x00b557da hint36 '%s'" % nps["name"])

    # ---- S5 垫带内真 cc＝0（唯一 0xCC＝disp32 LSB 巧合）----
    ccs = [(i, body[i]) for i in range(SZ) if body[i] == 0xCC]
    check(len(ccs) == len(PIN_CC_BYTES), "S5 cc byte count live==PIN")
    check(len(ccs) == 1, "S5 唯一 0xCC 字节")
    check(ccs[0][0] == 0x80 and PAD + ccs[0][0] == 0x6F1206A8, "S5 cc@band+0x80=0x6f1206a8")
    check(0x6F94E6CC & 0xFF == 0xCC, "S5 slot VA 0x6f94e6cc low byte=cc")
    A("S5 垫带真 cc 填充=0；唯一 0xCC@0x6f1206a8＝桩 0x6f1206a6 disp32 LSB（槽 0x6f94e6cc 低字节）巧合")

    # ---- S6 census 三通道 ----
    TEXTB = data[TEXT[3]:TEXT[3] + TEXT[4]]
    stub_vas = set(s["va"] for s in PIN_STUBS)
    e8h = {a: [] for a in stub_vas}
    e9h = {a: [] for a in stub_vas}
    for i in range(len(TEXTB) - 5):
        op = TEXTB[i]
        if op == 0xE8 or op == 0xE9:
            rel = struct.unpack("<i", TEXTB[i + 1:i + 5])[0]
            tgt = TEXT[1] + i + 5 + rel
            if tgt in stub_vas:
                (e8h if op == 0xE8 else e9h)[tgt].append(TEXT[1] + i)
    dwh = {a: [] for a in stub_vas}
    tb = {struct.pack("<I", a): a for a in stub_vas}
    for sec, buf in ((TEXT, TEXTB), (RD, data[RD[3]:RD[3] + RD[4]]),
                     (DA, data[DA[3]:DA[3] + DA[4]])):
        for i in range(len(buf) - 3):
            a = tb.get(buf[i:i + 4])
            if a is not None:
                dwh[a].append(sec[1] + i)
    tot_e8 = sum(len(e8h[a]) for a in stub_vas)
    tot_e9 = sum(len(e9h[a]) for a in stub_vas)
    tot_dw = sum(len(dwh[a]) for a in stub_vas)
    check(tot_e8 == PIN_CENSUS["e8"] == 6631, "S6 E8 total 6631")
    check(tot_e9 == PIN_CENSUS["e9"] == 1, "S6 E9 total 1")
    check(tot_dw == PIN_CENSUS["dw"] == 0, "S6 dw total 0")
    zero = sum(1 for a in stub_vas if not (e8h[a] or e9h[a] or dwh[a]))
    check(zero == PIN_ZERO_REF == 0, "S6 零引用桩=0")
    head_e8 = len(e8h[0x6F120628])
    check(head_e8 == 2615, "S6 头桩 #401 E8=2615")
    for ps in PIN_STUBS:
        a = ps["va"]
        check(len(e8h[a]) == ps["e8_count"], "S6 stub %08x e8 count" % a)
        check(e8h[a][:8] == ps["e8_sites"], "S6 stub %08x e8 sites" % a)
        check(len(e9h[a]) == ps["e9_count"], "S6 stub %08x e9 count" % a)
        check(len(dwh[a]) == 0, "S6 stub %08x dw=0" % a)
    j = PIN_JOINS["e9_name_stub"]
    check(j["target"] == 0x6F1206D6, "S6 E9 站靶=名称桩")
    b5 = rb(j["site"], 5)
    check(b5.hex() == j["bytes"] == "e967890f00", "S6 E9 站 bytes live join")
    A("S6 census：E8=%d（头桩 #401=%d）E9=1（唯一站 0x6f027d6a→名称桩）dw=0 零引用桩=0"
      % (tot_e8, head_e8))

    # ---- S7 Storm!#401 链路 join ----
    for tag in ("r269_s1", "r269_s2", "r217_s1"):
        js = PIN_JOINS[tag]
        b = rb(js["site"], 5)
        check(b.hex() == js["bytes"], "S7 %s bytes live" % tag)
        rel = struct.unpack("<i", b[1:5])[0]
        check(js["site"] + 5 + rel == js["target"] == 0x6F120628, "S7 %s target=#401 桩" % tag)
        check(js["site"] in e8h[0x6F120628], "S7 %s ∈头桩 E8 站谱" % tag)
    check(r32(0x6F94E678) == 0x80000191, "S7 头桩槽 raw=0x80000191")
    check(PIN_STUBS[0]["va"] == PAD and PIN_STUBS[0]["ordinal"] == 401, "S7 头桩=#401")
    A("S7 Storm!#401 链路：R269 站 0x6f162d6e/0x6f162e09＋R217 站 0x6f6ef91b 三站 live join；槽 0x6f94e678 raw=0x80000191")

    # ---- S8 前链＋带外锚 join ----
    fc = PIN_FRONT_CHAIN
    check(len(fc) == 15, "S8 前链 15 桩")
    check(fc[0]["va"] == 0x6F1205CE, "S8 前链首=0x6f1205ce")
    va = fc[0]["va"]
    for ps in fc:
        b = rb(va, 6)
        check(b[:2] == b"\xff\x25", "S8 前链桩 %08x ff25" % va)
        slot = struct.unpack("<I", b[2:6])[0]
        check(slot == ps["slot"], "S8 前链桩 %08x slot" % va)
        va += 6
    check(va == PAD, "S8 前链尾无缝接垫带")
    check(rb(fc[0]["va"] - 8, 8).hex() == PIN_FRONT_PRE_HEAD8, "S8 链首前 bytes live")
    check(PIN_FRONT_PRE_HEAD8.endswith("cc"), "S8 链首前=真身尾+cc1")
    anchor_map = {0x6F1205CE: 403, 0x6F1205EC: 263, 0x6F120616: 270}
    for a, o in anchor_map.items():
        fs = next(s for s in fc if s["va"] == a)
        check(fs["ordinal"] == o, "S8 锚 %08x=#%d" % (a, o))
    in_band = {s["va"]: s for s in PIN_STUBS}
    check(in_band[0x6F120688]["ordinal"] == 507, "S8 垫带桩 0x6f120688=#507")
    check(in_band[0x6F1206EE]["ordinal"] == 474, "S8 垫带桩 0x6f1206ee=#474")
    check(len(fc) + len(PIN_STUBS) == 67, "S8 67 桩连续簇")
    A("S8 前链 15 桩 [0x6f1205ce,0x6f120628)＋垫带 52 桩＝67 桩连续簇零 cc；三带外锚（#403/#263/#270）＋垫带锚（#507/#474）全 join")

    # ---- S9 Storm IAT 区间＋槽段 dump ----
    si = PIN_STORM_IAT
    check(si["dll"] == "Storm.dll" and si["iat_lo"] == 0x6F94E590
          and si["iat_hi"] == 0x6F94E754 and si["entries"] == 113, "S9 Storm IAT 区间/槽数")
    for ps in PIN_STUBS:
        check(si["iat_lo"] <= ps["slot"] < si["iat_hi"], "S9 桩 %08x 槽∈Storm IAT" % ps["va"])
    check(len(PIN_SLOTSEG) == 55, "S9 槽段 55 槽")
    seg_refd = set(s["slot"] for s in PIN_STUBS)
    unref = [r["va"] for r in PIN_SLOTSEG if r["va"] not in seg_refd]
    check(unref == PIN_SLOTSEG_UNREF == [0x6F94E71C, 0x6F94E720, 0x6F94E724],
          "S9 未引用槽 3 个")
    for r in PIN_SLOTSEG:
        raw = r32(r["va"])
        check(raw == r["raw"], "S9 槽 %08x raw live==PIN" % r["va"])
    A("S9 Storm.dll IAT=[0x6f94e590,0x6f94e754) 113 槽；垫带 52 桩槽全∈区间；槽段未引用 3 槽 {0x6f94e71c/0x6f94e720/0x6f94e724}＝桩带全域窗沿留")

    A("SELF-CHECK %d/%d ALL PASS" % (len(CHECKS), len(CHECKS)) if not FAILS
      else "SELF-CHECK FAILED: %d/%d" % (len(CHECKS) - len(FAILS), len(CHECKS)))
    for f in FAILS:
        print("FAIL:", f)
    content = NL.join(OUT) + NL
    h = hashlib.sha256(content.encode("utf-8")).hexdigest()
    if args.write:
        with io.open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(content)
        print("SUMMARY written:", SUMMARY, len(content.encode("utf-8")), "bytes")
    print("CONTENT sha256 =", h)
    if args.check:
        old = io.open(SUMMARY, encoding="utf-8").read()
        print("CHECK", "MATCH" if old == content else "MISMATCH")
    return 0 if not FAILS else 1


if __name__ == "__main__":
    sys.exit(main())
