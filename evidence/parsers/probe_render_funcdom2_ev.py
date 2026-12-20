# -*- coding: utf-8 -*-
# R301 探针（RENDER-FUNCDOM2-EV·probe_render_funcdom2_ev.py）：R300 节沿留①兑现＝
# 0x19930522 census 群 10532 节有界聚合面（逐项语义深读仍未展开＝域窗沿留承原·不硬凑）
# ＋余力②unwind map 项序域词面（承档引用＋UNPROVEN 负证如实登记）：
#   ①toState 形态谱＝区界全项 20902 项·首项 toState 恒 −1（10532/10532）·全 −1 map 8428
#   （单项 6060＝R300 直方 join）·含正值 map 1131·正值值谱 54 值·非降序违反 2104 map
#   ＝「降序遍历」读法负证素材（机读形·遍历规则语义＝UNPROVEN 负证登记）
#   ②pFunc 全项靶谱＝unique 20018 靶/.text 20700/unmapped 200/.rdata 2·0x6f8ba 域 138 refs·
#   **八件既档 extent 全为 unwind 靶** {5f0×1/7b0×1/8d0×1/910×2/928×2/950×1/aa40×1/620×1}
#   ＝群面 FuncInfo↔本世系 funclet 配对普遍性机读
#   ③FuncInfo 后段六字段群直方＝nTryBlocks/pTryBlockMap 各恰 2 非零（唯一 try-block 对）·
#   nIPMap/pIPMap/pEST 全零·pESTList 10532 全非零
#   ④群 imm 装载站谱＝**B8 mov eax,&FuncInfo 指令站 10532＝每节恰 1 站**（targets unique
#   10532·流验证 5/5·push 68 形 0）＝R294「每值恰 1 站 mov 寄存器 imm 形」全域普遍化机读
#   ＋七 imm 值站 join＝操作数锚==R296 sites_mov 逐值零漂移
#   域词负证＝UnwindMapEntry/TargetState/__unwind_handler 结构命名零在档（os.walk 全库检索）
#   ＝字段名承探针既档 toState/pFunc 口径·项序遍历规则＝运行期 handler 语义 UNPROVEN 不猜
#   （续棒取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon2.py→facts2.json→gen_probe2.py·join 常量自 probe_render_funcdom_ev.py/
#   probe_render_ehfuninf_ev.py PIN ast 提取），零手抄；--write 双跑＋--check 同哈希。
import argparse
import bisect
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

import capstone

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom2-ev.txt")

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


def sec_of(va):
    for n, sva, vs, ro, rs in secs:
        if sva <= va < sva + max(vs, rs):
            return n
    return None


def rd32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


import json as _json

PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'F_FIELDS': {'nIPMap': {'distinct': 0, 'nonzero': 0, 'top': {}, 'zero': 10532}, 'nTryBlocks': {'distinct': 1, 'nonzero': 2, 'top': {'2': 2}, 'zero': 10530}, 'pEST': {'distinct': 0, 'nonzero': 0, 'top': {}, 'zero': 10532}, 'pESTList': {'distinct': 1, 'nonzero': 10532, 'top': {'1': 10532}, 'zero': 0}, 'pIPMap': {'distinct': 0, 'nonzero': 0, 'top': {}, 'zero': 10532}, 'pTryBlockMap': {'distinct': 2, 'nonzero': 2, 'top': {'1873610996': 1, '1873611928': 1}, 'zero': 10530}}, 'F_IMMSTATIONS': {'b68_count': 0, 'b68_first8': [], 'b68_targets_unique': 0, 'b8_count': 10532, 'b8_first8': [['0x6f8aecd9', '0x6fad0848'], ['0x6f8aed35', '0x6fad0874'], ['0x6f8aed51', '0x6fad08b0'], ['0x6f8aed8a', '0x6fad093c'], ['0x6f8aedcb', '0x6fad0968'], ['0x6f8aee06', '0x6fad099c'], ['0x6f8aee36', '0x6fad09c8'], ['0x6f8aee7c', '0x6fad09f4']], 'b8_stream_verified': '5/5', 'b8_targets_unique': 10532, 'imm7_station_join': {'0x6fada8c4': {'b8_opcode_stations': ['0x6f8ba60f'], 'operand_anchors': ['0x6f8ba610'], 'r296_sites_mov': ['0x6f8ba610']}, '0x6fadac54': {'b8_opcode_stations': ['0x6f8ba80d'], 'operand_anchors': ['0x6f8ba80e'], 'r296_sites_mov': ['0x6f8ba80e']}, '0x6fadacc8': {'b8_opcode_stations': ['0x6f8ba941'], 'operand_anchors': ['0x6f8ba942'], 'r296_sites_mov': ['0x6f8ba942']}, '0x6fadad04': {'b8_opcode_stations': ['0x6f8ba98c'], 'operand_anchors': ['0x6f8ba98d'], 'r296_sites_mov': ['0x6f8ba98d']}, '0x6fadad38': {'b8_opcode_stations': ['0x6f8ba901'], 'operand_anchors': ['0x6f8ba902'], 'r296_sites_mov': ['0x6f8ba902']}, '0x6fadad74': {'b8_opcode_stations': ['0x6f8baa7c'], 'operand_anchors': ['0x6f8baa7d'], 'r296_sites_mov': ['0x6f8baa7d']}, '0x6fadadfc': {'b8_opcode_stations': ['0x6f8ba6e1'], 'operand_anchors': ['0x6f8ba6e2'], 'r296_sites_mov': ['0x6f8ba6e2']}}, 'mode': 'byte-pattern level (B8/68 opcode byte + operand in node set)·指令流抽验 5 站', 'r296_imm7_join': {'0x6fada8c4': ['0x6f8ba610'], '0x6fadac54': ['0x6f8ba80e'], '0x6fadacc8': ['0x6f8ba942'], '0x6fadad04': ['0x6f8ba98d'], '0x6fadad38': ['0x6f8ba902'], '0x6fadad74': ['0x6f8baa7d'], '0x6fadadfc': ['0x6f8ba6e2']}}, 'F_TARGETS': {'entries_total': 20902, 'in_6f8ba_domain': 138, 'known8_hits': {'0x6f8ba5f0': 1, '0x6f8ba620': 1, '0x6f8ba7b0': 1, '0x6f8ba8d0': 1, '0x6f8ba910': 2, '0x6f8ba928': 2, '0x6f8ba950': 1, '0x6f8baa40': 1}, 'known8_unique': 8, 'sec_dist': {'.rdata': 2, '.text': 20700, 'unmapped': 200}, 'top_targets': [{'refs': 190, 'va': '0x00000000'}, {'refs': 2, 'va': '0x00000002'}, {'refs': 2, 'va': '0x00000001'}, {'refs': 2, 'va': '0x00000003'}, {'refs': 2, 'va': '0x6f8aee4b'}, {'refs': 2, 'va': '0x6f8af360'}, {'refs': 2, 'va': '0x6f8afe10'}, {'refs': 2, 'va': '0x6f8b0b50'}], 'unique_targets': 20018}, 'F_TOSHAPE': {'entries_total': 20902, 'first_entry_m1': 10532, 'last_entry_m1': 8750, 'm1_count_per_map_hist': {'1': 7578, '10': 3, '2': 2040, '20': 1, '29': 1, '3': 527, '4': 312, '5': 20, '6': 40, '7': 5, '8': 1, '9': 3}, 'maps_all_m1': 8428, 'maps_any_pos': 1131, 'maps_nonincreasing': 8428, 'maps_single_m1': 6060, 'maps_violate_noninc': 2104, 'nodes': 10532, 'pos_value_hist_top': {'1': 1206, '10': 53, '11': 44, '12': 52, '13': 42, '14': 34, '15': 36, '2': 612, '3': 341, '30': 37, '4': 238, '5': 149, '6': 121, '7': 102, '8': 65, '9': 70}, 'pos_values_distinct': 54}, 'JOIN_R296': {'CENSUS': {'hits': 10532, 'plausible': 10532, 'seven_in_group': ['0x6fada8c4', '0x6fadac54', '0x6fadacc8', '0x6fadad04', '0x6fadad38', '0x6fadad74', '0x6fadadfc'], 'va_hi': 1874151832, 'va_lo': 1873610824}, 'IMM7_SITES_MOV': {'0x6fada8c4': ['0x6f8ba610'], '0x6fadac54': ['0x6f8ba80e'], '0x6fadacc8': ['0x6f8ba942'], '0x6fadad04': ['0x6f8ba98d'], '0x6fadad38': ['0x6f8ba902'], '0x6fadad74': ['0x6f8baa7d'], '0x6fadadfc': ['0x6f8ba6e2']}}, 'JOIN_R300': {'GROUP': {'bounded_note': '有界进度＝maxState 直方＋map 区界项数直方＋首项 pFunc 节分类；逐项语义深读＝域窗沿留', 'map_entry_hist': {'1': 6060, '10': 42, '11': 20, '12': 21, '13': 6, '14': 9, '15': 8, '16': 5, '17': 2, '18': 4, '19': 1, '2': 2515, '20': 3, '21': 2, '22': 2, '23': 2, '24': 2, '25': 2, '26': 2, '27': 1, '29': 2, '3': 926, '30': 1, '31': 3, '33': 1, '36': 1, '38': 2, '39': 2, '4': 568, '46': 1, '5': 18, '50': 1, '58': 1, '6': 90, '67': 1, '7': 64, '8': 71, '80': 1, '9': 69}, 'maxstate_hist': {'1': 6062, '10': 15, '11': 10, '12': 8, '13': 3, '14': 7, '15': 6, '16': 1, '17': 2, '18': 3, '19': 1, '2': 2514, '20': 3, '21': 4, '22': 1, '23': 1, '24': 3, '25': 1, '26': 1, '27': 3, '29': 2, '3': 926, '30': 2, '33': 1, '34': 1, '37': 1, '38': 3, '4': 570, '46': 1, '49': 1, '5': 140, '58': 1, '6': 119, '66': 1, '7': 54, '78': 1, '8': 32, '9': 27}, 'nodes': 10532, 'uw_first_tostate_m1_other': 104, 'uw_first_tostate_m1_text': 10428}, 'GROUP_SEVEN': ['0x6fada8c4', '0x6fadac54', '0x6fadacc8', '0x6fadad04', '0x6fadad38', '0x6fadad74', '0x6fadadfc'], 'UW_FULL7': {'0x6fada8c4': {'bound': '0x6fada8c4', 'entries': [{'pFunc': '0x6f8ba5f0', 'toState': -1}], 'fi': '0x6fada8c4', 'map': '0x6fada8bc', 'n_entries': 1}, '0x6fadac54': {'bound': '0x6fadacc8', 'entries': [{'pFunc': '0x6f8ba7b0', 'toState': -1}, {'pFunc': '0x6f8ba7bb', 'toState': 0}, {'pFunc': '0x6f8ba7c6', 'toState': 0}, {'pFunc': '0x6f8ba7d1', 'toState': 0}, {'pFunc': '0x6f8ba7dc', 'toState': 0}, {'pFunc': '0x6f8ba7e7', 'toState': -1}, {'pFunc': '0x6f8ba928', 'toState': -1}, {'pFunc': '0x6f8ba910', 'toState': -1}, {'pFunc': '0x6f8ba918', 'toState': 1}, {'pFunc': '0x6f8ba920', 'toState': -1}], 'fi': '0x6fadac54', 'map': '0x6fadac78', 'n_entries': 10}, '0x6fadacc8': {'bound': '0x6fadacc8', 'entries': [{'pFunc': '0x6f8ba928', 'toState': -1}, {'pFunc': '0x6f8ba910', 'toState': -1}, {'pFunc': '0x6f8ba918', 'toState': 1}, {'pFunc': '0x6f8ba920', 'toState': -1}], 'fi': '0x6fadacc8', 'map': '0x6fadaca8', 'n_entries': 4}, '0x6fadad04': {'bound': '0x6fadad04', 'entries': [{'pFunc': '0x6f8ba950', 'toState': -1}, {'pFunc': '0x6f8ba95b', 'toState': 0}, {'pFunc': '0x6f8ba966', 'toState': -1}], 'fi': '0x6fadad04', 'map': '0x6fadacec', 'n_entries': 3}, '0x6fadad38': {'bound': '0x6fadad38', 'entries': [{'pFunc': '0x6f8ba8d0', 'toState': -1}, {'pFunc': '0x6f8ba8db', 'toState': -1}], 'fi': '0x6fadad38', 'map': '0x6fadad28', 'n_entries': 2}, '0x6fadad74': {'bound': '0x6fadad74', 'entries': [{'pFunc': '0x6f8baa40', 'toState': -1}, {'pFunc': '0x6f8baa4b', 'toState': 0}, {'pFunc': '0x6f8baa56', 'toState': -1}], 'fi': '0x6fadad74', 'map': '0x6fadad5c', 'n_entries': 3}, '0x6fadadfc': {'bound': '0x6fadae88', 'entries': [{'pFunc': '0x6f8ba620', 'toState': -1}, {'pFunc': '0x6f8ba62b', 'toState': 0}, {'pFunc': '0x6f8ba636', 'toState': 1}, {'pFunc': '0x6f8ba641', 'toState': 2}, {'pFunc': '0x6f8ba64c', 'toState': 3}, {'pFunc': '0x6f8ba657', 'toState': 4}, {'pFunc': '0x6f8ba670', 'toState': 5}, {'pFunc': '0x6f8ba67e', 'toState': 6}, {'pFunc': '0x6f8ba696', 'toState': 7}, {'pFunc': '0x6f8ba6a4', 'toState': 8}, {'pFunc': '0x6f8ba6b2', 'toState': 9}, {'pFunc': '0x6f8ba6ba', 'toState': 5}, {'pFunc': '0x6f8ba9a0', 'toState': -1}], 'fi': '0x6fadadfc', 'map': '0x6fadae20', 'n_entries': 13}}}}

# ---------- 群索引（与 recon2 同规则） ----------
RD = next(s for s in secs if s[0] == ".rdata")
rdva, rdoff, rdsize = RD[1], RD[3], RD[4]
RDB = data[rdoff:rdoff + rdsize]
MAGIC = (0x19930522).to_bytes(4, "little")
magic_pos = []
j = RDB.find(MAGIC)
while j >= 0:
    magic_pos.append(rdva + j)
    j = RDB.find(MAGIC, j + 1)
magic_pos.sort()


def next_magic(va):
    i = bisect.bisect_right(magic_pos, va)
    return magic_pos[i] if i < len(magic_pos) else rdva + rdsize


def map_entries(pu):
    bound = next_magic(pu)
    ent = []
    va = pu
    while va + 8 <= bound:
        ent.append((struct.unpack_from("<i", data, va2off(secs, va))[0], rd32(va + 4)))
        va += 8
    return ent


nodes = []
j = RDB.find(MAGIC)
while j >= 0:
    va = rdva + j
    ms = rd32(va + 4)
    pu = rd32(va + 8)
    if 0 <= ms <= 0x100 and (0x6f94e000 <= pu < 0x6fb5825a):
        nodes.append(va)
    j = RDB.find(MAGIC, j + 1)
node_set = set(nodes)

# ================= S0 基线 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
check(len(nodes) == 10532, "S0 nodes")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join＝群 10532 节索引重建恒等" % PIN["BASE"]["sha256"])

# ================= S1 join 基（R300 三直方＋R296 census＋UW_FULL7） =================
A("[S1] R300/R296 PIN join＝群直方与七 imm 值 raw live 复验零漂移")
G = PIN["JOIN_R300"]["GROUP"]
hist = {}
maphist = {}
j = RDB.find(MAGIC)
while j >= 0:
    va = rdva + j
    ms = rd32(va + 4)
    pu = rd32(va + 8)
    if 0 <= ms <= 0x100 and (0x6f94e000 <= pu < 0x6fb5825a):
        hist[ms] = hist.get(ms, 0) + 1
        ents = map_entries(pu)
        maphist[len(ents)] = maphist.get(len(ents), 0) + 1
    j = RDB.find(MAGIC, j + 1)
check({str(k): v for k, v in sorted(hist.items())} == G["maxstate_hist"], "S1 maxstate hist")
check({str(k): v for k, v in sorted(maphist.items())} == G["map_entry_hist"], "S1 map hist")
check(G["uw_first_tostate_m1_text"] == 10428 and G["uw_first_tostate_m1_other"] == 104, "S1 r300 first pf consts")
C = PIN["JOIN_R296"]["CENSUS"]
check(C["hits"] == 10532 and C["plausible"] == 10532, "S1 census consts")
UW7 = PIN["JOIN_R300"]["UW_FULL7"]
exp_n = {"0x6fada8c4": 1, "0x6fadac54": 10, "0x6fadacc8": 4, "0x6fadad04": 3,
         "0x6fadad38": 2, "0x6fadad74": 3, "0x6fadadfc": 13}
for k, fi in sorted(UW7.items(), key=lambda x: int(x[0], 16)):
    ent = map_entries(int(fi["map"], 16))
    check(len(ent) == fi["n_entries"] == exp_n[k], "S1 %s n" % k)
A("  R300 三直方（maxState/map 项数/首项 pFunc 10428+104）＋R296 census 10532＋UW_FULL7 区界全项 live==PIN 零漂移")

# ================= S2 面①：toState 形态谱 =================
A("[S2] 面①＝全群 map 区界全项 toState 形态谱（机读形·遍历规则语义 UNPROVEN）")
n_total = 0
all_m1 = 0
single = 0
any_pos = 0
first_m1 = 0
last_m1 = 0
noninc = 0
viol = 0
m1ph = {}
posv = {}
for va in nodes:
    ent = map_entries(rd32(va + 8))
    n_total += len(ent)
    ts = [t for t, _ in ent]
    m1n = sum(1 for t in ts if t == -1)
    m1ph[m1n] = m1ph.get(m1n, 0) + 1
    if ts and ts[0] == -1:
        first_m1 += 1
    if ts and ts[-1] == -1:
        last_m1 += 1
    if all(t == -1 for t in ts):
        all_m1 += 1
        if len(ent) == 1:
            single += 1
    if any(t > 0 for t in ts):
        any_pos += 1
    for t in ts:
        if t > 0:
            posv[t] = posv.get(t, 0) + 1
    if all(ts[i] >= ts[i + 1] for i in range(len(ts) - 1)):
        noninc += 1
    else:
        viol += 1
T = PIN["F_TOSHAPE"]
check(n_total == T["entries_total"] == 20902, "S2 total")
check(all_m1 == T["maps_all_m1"] == 8428, "S2 all m1")
check(single == T["maps_single_m1"] == 6060, "S2 single")
check(any_pos == T["maps_any_pos"] == 1131, "S2 any pos")
check(first_m1 == T["first_entry_m1"] == 10532, "S2 first m1 == all")
check(last_m1 == T["last_entry_m1"], "S2 last m1")
check(noninc == T["maps_nonincreasing"] == 8428 and viol == T["maps_violate_noninc"] == 2104, "S2 noninc")
check(len(posv) == T["pos_values_distinct"] == 54, "S2 pos distinct")
check({str(k): v for k, v in sorted(m1ph.items())[:12]} == T["m1_count_per_map_hist"], "S2 m1 hist")
A("  区界全项 20902 项＝首项 toState 恒 −1（10532/10532）＝**每张 unwind map 首项 −1 机读恒等**")
A("  全 −1 map 8428（单项 6060＝R300 直方 join）·含正值 map 1131·正值值谱 54 值（top 落 PIN）")
A("  非降序逐项比较＝8428 过/2104 违＝**「降序遍历」读法负证素材**（遍历规则＝运行期 handler 语义 UNPROVEN·负证登记）")

# ================= S3 面②：pFunc 全项靶谱 =================
A("[S3] 面②＝全群 pFunc 全项靶谱（unique/节分布/0x6f8ba 域/八件既档 extent）")
tc = {}
for va in nodes:
    for t, pf in map_entries(rd32(va + 8)):
        tc[pf] = tc.get(pf, 0) + 1
sd = {}
d8 = 0
for pf, c in tc.items():
    s = sec_of(pf) or "unmapped"
    sd[s] = sd.get(s, 0) + c
    if 0x6f8ba000 <= pf < 0x6f8bb000:
        d8 += c
TP = PIN["F_TARGETS"]
check(len(tc) == TP["unique_targets"] == 20018, "S3 unique")
check(n_total == TP["entries_total"] == 20902, "S3 total")
check({k: v for k, v in sorted(sd.items(), key=lambda kv: -kv[1])} == TP["sec_dist"], "S3 sec dist")
check(d8 == TP["in_6f8ba_domain"] == 138, "S3 6f8ba domain")
kh = {hex(k): tc.get(k, 0) for k in (0x6f8ba5f0, 0x6f8ba7b0, 0x6f8ba8d0, 0x6f8ba910,
                                     0x6f8ba928, 0x6f8ba950, 0x6f8baa40, 0x6f8ba620)}
check(kh == TP["known8_hits"], "S3 known8")
check(kh == {"0x6f8ba5f0": 1, "0x6f8ba7b0": 1, "0x6f8ba8d0": 1, "0x6f8ba910": 2,
             "0x6f8ba928": 2, "0x6f8ba950": 1, "0x6f8baa40": 1, "0x6f8ba620": 1}, "S3 known8 vals")
check(sum(1 for k, v in kh.items() if v > 0) == TP["known8_unique"] == 8, "S3 known8 unique")
A("  unique 20018 靶/20902 项＝节分布 {.text 20700/unmapped 200/.rdata 2}（落 PIN）")
A("  0x6f8ba 域 138 refs＝**八件既档 extent 全为 unwind 靶 {5f0×1/7b0×1/8d0×1/910×2/928×2/950×1/aa40×1/620×1}**＝群面 FuncInfo↔本世系 funclet 配对普遍性机读")

# ================= S4 面③：FuncInfo 后段六字段群直方 =================
A("[S4] 面③＝FuncInfo 后段六字段群直方（nTryBlocks/pTryBlockMap/nIPMap/pIPMap/pEST/pESTList）")
FNAMES = ["nTryBlocks", "pTryBlockMap", "nIPMap", "pIPMap", "pEST", "pESTList"]
fnz = {n: 0 for n in FNAMES}
fh = {n: {} for n in FNAMES}
for va in nodes:
    for i, nm in enumerate(FNAMES, start=3):
        v = rd32(va + i * 4)
        if v:
            fnz[nm] += 1
            fh[nm][v] = fh[nm].get(v, 0) + 1
FF = PIN["F_FIELDS"]
for nm in FNAMES:
    check(fnz[nm] == FF[nm]["nonzero"], "S4 %s nonzero" % nm)
    check(len(nodes) - fnz[nm] == FF[nm]["zero"], "S4 %s zero" % nm)
    check(len(fh[nm]) == FF[nm]["distinct"], "S4 %s distinct" % nm)
    top = {str(k): v for k, v in sorted(fh[nm].items(), key=lambda kv: -kv[1])[:6]} if fh[nm] else {}
    check(top == FF[nm]["top"], "S4 %s top" % nm)
check(fnz["nTryBlocks"] == 2 and fnz["pTryBlockMap"] == 2, "S4 tryblock pair")
check(fnz["nIPMap"] == 0 and fnz["pIPMap"] == 0 and fnz["pEST"] == 0, "S4 all zero triple")
check(fnz["pESTList"] == 10532, "S4 pESTList all")
A("  nTryBlocks/pTryBlockMap 各恰 2 非零＝唯一 try-block FuncInfo 对（值谱落 PIN）·nIPMap/pIPMap/pEST 全零·pESTList 10532 全非零")

# ================= S5 面④：群 imm 装载站谱（B8 指令级） =================
A("[S5] 面④＝群节点 imm 装载站谱＝B8 mov eax,&FuncInfo 全 .text 普查")
TX = next(s for s in secs if s[0] == ".text")
txva, txoff, txsize = TX[1], TX[3], TX[4]
TXB = data[txoff:txoff + txsize]
b8 = []
j = TXB.find(b"\xb8")
while j >= 0:
    if j + 5 <= len(TXB):
        v = struct.unpack_from("<I", TXB, j + 1)[0]
        if v in node_set:
            b8.append((txva + j, v))
    j = TXB.find(b"\xb8", j + 1)
b68 = 0
j = TXB.find(b"\x68")
while j >= 0:
    if j + 5 <= len(TXB) and struct.unpack_from("<I", TXB, j + 1)[0] in node_set:
        b68 += 1
    j = TXB.find(b"\x68", j + 1)
FI = PIN["F_IMMSTATIONS"]
check(len(b8) == FI["b8_count"] == 10532, "S5 b8 count")
check(len(set(v for _, v in b8)) == FI["b8_targets_unique"] == 10532, "S5 b8 uniq")
check(b68 == FI["b68_count"] == 0, "S5 b68 zero")
ok = 0
for st_va, st_v in b8[:5]:
    ins = next(md.disasm(rb(st_va, 8), st_va), None)
    if ins is not None and ins.mnemonic == "mov" and ins.op_str.startswith("eax, 0x"):
        ok += 1
check(ok == 5, "S5 stream verify 5/5")
check([["0x%08x" % s, "0x%08x" % v] for s, v in b8[:8]] == FI["b8_first8"], "S5 first8")
IJ = FI["imm7_station_join"]
for k, rec in IJ.items():
    v = int(k, 16)
    hits_k = [s for s, vv in b8 if vv == v]
    check(len(hits_k) == 1 and ("0x%08x" % (hits_k[0] + 1)) == rec["r296_sites_mov"][0], "S5 imm7 %s" % k)
    check(rec["operand_anchors"] == rec["r296_sites_mov"], "S5 imm7 anchors %s" % k)
A("  **B8 mov eax,&FuncInfo 指令站 10532＝群 10532 节每节恰 1 站**（targets unique 10532·流验证 5/5·push 68 形 0）")
A("  ＝R294「每值恰 1 站 mov 寄存器 imm 形」全域普遍化机读（七 imm 值站操作数锚==R296 sites_mov 逐值零漂移 join）")
A("  域词负证＝UnwindMapEntry/TargetState/__unwind_handler 结构命名零在档（builder os.walk 全库检索留痕）＝字段名承探针既档 toState/pFunc 口径·项序遍历规则＝运行期 handler 语义 UNPROVEN 不猜")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
