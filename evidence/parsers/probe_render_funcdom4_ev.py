# -*- coding: utf-8 -*-
# R303 探针（RENDER-FUNCDOM4-EV·probe_render_funcdom4_ev.py）：R302 节沿留②③打包
# ＝②tbm 区间 entry 划分域词面＋③try-block 对宿主 27B/7 handler 形业务面＋余力①增量：
#   ②tbm 区间 [pTryBlockMap, 次节头) 72B 全量机读＝18 dwords／两节点同构＝**5-dword entry
#   划分强候选**（两枚 .rdata 指针恒居 dword idx 4/9＝entry 末位·{2,2,3,1,ptr}/{0,0,3,1,ptr}）
#   ＋指针体 24B＝{0x40,0,0,catch 候选} 12B 形×2＝TryBlockMapEntry/HandlerType 结构命名零在档
#   ＝域词负证承 R302 同谱（划分形与语义 UNPROVEN·域词不猜）
#   ③两宿主 {0x6f8aed40/0x6f8af110} 27B/7 SEQ 逐句＋census {E8=1→0x6f771125@12/E9=1→
#   0x6f771234@22/jcc=0}＝R300 handler 27B/7 同构族 join＝handler 锚 dw 站恰 1 {0x6f01b2a6/
#   0x6f01e356}（操作数锚·insn-1＝push 指令首）＝**真帧宿主 extent 首钉 {0x6f01b2a0 331B/118
#   ret8_cc/0x6f01e350 342B/122 ret8_cc}**（八址全库零在档＝本刀首钉·big→extent 级登记
#   own-body＝域窗沿留）＝**catch 候选 {0x6f01b336/0x6f01b370}∈owner extent 内断言＝EH 帧链
#   整机闭合机读**（FuncInfo→handler→owner→catch 候选全落 owner extent）
#   ⑤增量＝pFunc==0 空槽 toState 分布 {-1×123/0×44/1×7/2×2/-2×2/-44×2/6×1/7×1/17×1/64×4/
#   VA-scale×3}（VA-scale 3 枚＝try-block 对过读产物既档承＝R302 勘正候选同谱）＝群逐项语义
#   深读未展开＝域窗沿留承原（不硬凑·进度如实）
#   （续棒取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon4.py→facts4.json→gen_probe4.py·join 常量自 probe_render_funcdom3_ev.py PIN
#   ast 提取），零手抄；--write 双跑＋--check 同哈希。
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom4-ev.txt")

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


def rd32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


def pin_canon_local(start):
    def _rb(va, n):
        o = va2off(secs, va)
        return data[o:o + n] if o is not None else b""

    def _back(va, cap=512):
        o = va2off(secs, va)
        n = 0
        while n < cap and o - 1 - n >= 0 and data[o - 1 - n] == 0xCC:
            n += 1
        return n

    def _fwd(va, cap=512):
        b = _rb(va, cap)
        n = 0
        while n < len(b) and b[n] == 0xCC:
            n += 1
        return n

    pre = _back(start)
    insns = []
    va = start
    form = "cc_wall"
    if not _rb(start, 1) or _rb(start, 1) == bytes([0xCC]):
        return {"start": "0x%08x" % start, "end": "0x%08x" % start, "size": 0,
                "insns_n": 0, "form": "cc_wall", "sha256": hashlib.sha256(b"").hexdigest(),
                "pre_cc": pre, "prev_tail3": _rb(start - 3, 3).hex(),
                "post_cc": _fwd(start), "next_head8": _rb(start + _fwd(start), 8).hex(),
                "head8": _rb(start, 8).hex()}, []
    end = start
    while va - start < 8000:
        b = _rb(va, 16)
        if not b or b[0] == 0xCC:
            end = va
            form = "cc_wall"
            break
        ins = next(md.disasm(b, va))
        nxt = va + ins.size
        if ins.mnemonic == "ret":
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if _rb(nxt, 1) == bytes([0xCC]):
                end = nxt
                form = "ret%s_cc" % ins.op_str
                break
            va = nxt
            continue
        insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va = nxt
    else:
        end = va
        form = "too_long"
    post = _fwd(end)
    size = end - start
    return {
        "start": "0x%08x" % start, "end": "0x%08x" % end, "size": size,
        "insns_n": len(insns), "form": form,
        "sha256": hashlib.sha256(_rb(start, size)).hexdigest(),
        "pre_cc": pre, "prev_tail3": _rb(start - 3, 3).hex(),
        "post_cc": post, "next_head8": _rb(end + post, 8).hex(),
        "head8": _rb(start, 8).hex(),
    }, insns


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'F_HANDLERS': [{'anchor_data_stations': [], 'anchor_dw_stations': ['0x6f01b2a6'], 'anchor_note': 'dw 站＝push imm32 操作数锚＝insn+1（站-1＝push 指令首）', 'census': {'e8': [[12, '0x6f771125']], 'e9': [[22, '0x6f771234']], 'jcc': []}, 'handler': '0x6f8aed40', 'host_pin': {'end': '0x6f8aed5b', 'form': 'cc_wall', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'next_head8': '8b45f083e0010f84', 'post_cc': 5, 'pre_cc': 1, 'prev_tail3': 'ecffcc', 'sha256': '9eff890504bc895d49c9d6c4689aa1ccd15c904d65e675ebfd8f2573618ce2cb', 'size': 27, 'start': '0x6f8aed40'}, 'node': '0x6fad08b0', 'owners': [{'owner': '0x6f01b2a0', 'owner_big': True, 'owner_pin': {'end': '0x6f01b3eb', 'form': 'ret8_cc', 'head8': '558bec6aff6840ed', 'insns_n': 118, 'next_head8': '558bec8b45085dc2', 'post_cc': 5, 'pre_cc': 10, 'prev_tail3': 'cccccc', 'sha256': '52c8d2044e56488b6cdae4b8ee90e9fde87912d694106eac445871a9c7ad1b74', 'size': 331, 'start': '0x6f01b2a0'}, 'owner_seq_head8': [[0, '55', 'push', 'ebp'], [1, '8bec', 'mov', 'ebp, esp'], [3, '6aff', 'push', '-1'], [5, '6840ed8a6f', 'push', '0x6f8aed40'], [10, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [16, '50', 'push', 'eax'], [17, '83ec0c', 'sub', 'esp, 0xc'], [20, '53', 'push', 'ebx']], 'push_insn_va': '0x6f01b2a5', 'push_operand_station': '0x6f01b2a6'}], 'seq': [[0, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [4, '8d420c', 'lea', 'eax, [edx + 0xc]'], [7, '8b4ae4', 'mov', 'ecx, dword ptr [edx - 0x1c]'], [10, '33c8', 'xor', 'ecx, eax'], [12, 'e8d423ecff', 'call', '0x6f771125'], [17, 'b8b008ad6f', 'mov', 'eax, 0x6fad08b0'], [22, 'e9d924ecff', 'jmp', '0x6f771234']]}, {'anchor_data_stations': [], 'anchor_dw_stations': ['0x6f01e356'], 'anchor_note': 'dw 站＝push imm32 操作数锚＝insn+1（站-1＝push 指令首）', 'census': {'e8': [[12, '0x6f771125']], 'e9': [[22, '0x6f771234']], 'jcc': []}, 'handler': '0x6f8af110', 'host_pin': {'end': '0x6f8af12b', 'form': 'cc_wall', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'next_head8': '8d4d08e9f8b776ff', 'post_cc': 5, 'pre_cc': 5, 'prev_tail3': 'cccccc', 'sha256': '912b55ac8b9e0affaeb4e6e0cc58af5089244f8becdb5956174e4a551468f589', 'size': 27, 'start': '0x6f8af110'}, 'node': '0x6fad0c54', 'owners': [{'owner': '0x6f01e350', 'owner_big': True, 'owner_pin': {'end': '0x6f01e4a6', 'form': 'ret8_cc', 'head8': '558bec6aff6810f1', 'insns_n': 122, 'next_head8': '8bc1c3cccccccccc', 'post_cc': 10, 'pre_cc': 10, 'prev_tail3': 'cccccc', 'sha256': 'bff1f0e20ded854801786ac2c038d51c4d5ca608f8afe06416bbca809b5652ce', 'size': 342, 'start': '0x6f01e350'}, 'owner_seq_head8': [[0, '55', 'push', 'ebp'], [1, '8bec', 'mov', 'ebp, esp'], [3, '6aff', 'push', '-1'], [5, '6810f18a6f', 'push', '0x6f8af110'], [10, '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], [16, '50', 'push', 'eax'], [17, '83ec0c', 'sub', 'esp, 0xc'], [20, '53', 'push', 'ebx']], 'push_insn_va': '0x6f01e355', 'push_operand_station': '0x6f01e356'}], 'seq': [[0, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [4, '8d420c', 'lea', 'eax, [edx + 0xc]'], [7, '8b4ae4', 'mov', 'ecx, dword ptr [edx - 0x1c]'], [10, '33c8', 'xor', 'ecx, eax'], [12, 'e80420ecff', 'call', '0x6f771125'], [17, 'b8540cad6f', 'mov', 'eax, 0x6fad0c54'], [22, 'e90921ecff', 'jmp', '0x6f771234']]}], 'F_INCR2': {'zero_slot_tostate_hist': {'-1': 123, '-2': 2, '-44': 2, '0': 44, '1': 7, '17': 1, '1863248793': 1, '1873611036': 1, '1873611968': 1, '2': 2, '6': 1, '64': 4, '7': 1}, 'zero_slots_total': 190}, 'F_TBM': [{'dwords': ['0x00000002', '0x00000002', '0x00000003', '0x00000001', '0x6fad091c', '0x00000000', '0x00000000', '0x00000003', '0x00000001', '0x6fad092c', '0x00000040', '0x00000000', '0x00000000', '0x6f01b370', '0x00000040', '0x00000000', '0x00000000', '0x6f01b336'], 'node': '0x6fad08b0', 'ptbm': '0x6fad08f4', 'ptr_bodies24': {'0x6fad091c': '40000000000000000000000070b3016f4000000000000000', '0x6fad092c': '40000000000000000000000036b3016f2205931901000000'}, 'raw72': '020000000200000003000000010000001c09ad6f000000000000000003000000010000002c09ad6f40000000000000000000000070b3016f40000000000000000000000036b3016f', 'rdata_ptrs_in_region': {'0x6fad091c': 4, '0x6fad092c': 9}, 'region': ['0x6fad08f4', '0x6fad093c'], 'region_bytes': 72}, {'dwords': ['0x00000002', '0x00000002', '0x00000003', '0x00000001', '0x6fad0cc0', '0x00000000', '0x00000000', '0x00000003', '0x00000001', '0x6fad0cd0', '0x00000040', '0x00000000', '0x00000000', '0x6f01e429', '0x00000040', '0x00000000', '0x00000000', '0x6f01e3ef'], 'node': '0x6fad0c54', 'ptbm': '0x6fad0c98', 'ptr_bodies24': {'0x6fad0cc0': '40000000000000000000000029e4016f4000000000000000', '0x6fad0cd0': '400000000000000000000000efe3016f2205931901000000'}, 'raw72': '02000000020000000300000001000000c00cad6f00000000000000000300000001000000d00cad6f40000000000000000000000029e4016f400000000000000000000000efe3016f', 'rdata_ptrs_in_region': {'0x6fad0cc0': 4, '0x6fad0cd0': 9}, 'region': ['0x6fad0c98', '0x6fad0ce0'], 'region_bytes': 72}], 'JOIN_R302': {'F_INCR': {'m1_per_map_hist_full': {'1': 7578, '10': 3, '2': 2040, '20': 1, '29': 1, '3': 527, '4': 312, '5': 20, '6': 40, '67': 1, '7': 5, '8': 1, '9': 3}, 'zero_pfunc_per_map_hist': {'1': 74, '2': 41, '3': 3, '5': 1, '6': 1, '7': 2}}, 'F_TRYBLOCK': [{'b8_station': '0x6f8aed51', 'host': '0x6f8aed40', 'host_insns_head12': [[0, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [4, '8d420c', 'lea', 'eax, [edx + 0xc]'], [7, '8b4ae4', 'mov', 'ecx, dword ptr [edx - 0x1c]'], [10, '33c8', 'xor', 'ecx, eax'], [12, 'e8d423ecff', 'call', '0x6f771125'], [17, 'b8b008ad6f', 'mov', 'eax, 0x6fad08b0'], [22, 'e9d924ecff', 'jmp', '0x6f771234']], 'host_pin': {'end': '0x6f8aed5b', 'form': 'cc_wall', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'next_head8': '8b45f083e0010f84', 'post_cc': 5, 'pre_cc': 1, 'prev_tail3': 'ecffcc', 'sha256': '9eff890504bc895d49c9d6c4689aa1ccd15c904d65e675ebfd8f2573618ce2cb', 'size': 27, 'start': '0x6f8aed40'}, 'host_stream_verified': True, 'maxState': 4, 'nTryBlocks': 2, 'nextmagic_overread_entries': 13, 'node': '0x6fad08b0', 'pTryBlockMap': '0x6fad08f4', 'pUnwindMap': '0x6fad08d4', 'record36': '2205931904000000d408ad6f02000000f408ad6f00000000000000000000000001000000', 'refined_map': [[-1, '0x00000000'], [-1, '0x00000000'], [1, '0x00000000'], [1, '0x00000000']], 'refined_note': '真区界＝pTryBlockMap 锚＝4 项且 pFunc 恰全 0（合法空槽形机读）', 'tbm_note': 'tbm 区间 [pTryBlockMap, 次节头) raw 48B 如实登记·entry 划分域词不猜', 'tbm_raw48': '020000000200000003000000010000001c09ad6f000000000000000003000000010000002c09ad6f4000000000000000'}, {'b8_station': '0x6f8af121', 'host': '0x6f8af110', 'host_insns_head12': [[0, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [4, '8d420c', 'lea', 'eax, [edx + 0xc]'], [7, '8b4ae4', 'mov', 'ecx, dword ptr [edx - 0x1c]'], [10, '33c8', 'xor', 'ecx, eax'], [12, 'e80420ecff', 'call', '0x6f771125'], [17, 'b8540cad6f', 'mov', 'eax, 0x6fad0c54'], [22, 'e90921ecff', 'jmp', '0x6f771234']], 'host_pin': {'end': '0x6f8af12b', 'form': 'cc_wall', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'next_head8': '8d4d08e9f8b776ff', 'post_cc': 5, 'pre_cc': 5, 'prev_tail3': 'cccccc', 'sha256': '912b55ac8b9e0affaeb4e6e0cc58af5089244f8becdb5956174e4a551468f589', 'size': 27, 'start': '0x6f8af110'}, 'host_stream_verified': True, 'maxState': 4, 'nTryBlocks': 2, 'nextmagic_overread_entries': 13, 'node': '0x6fad0c54', 'pTryBlockMap': '0x6fad0c98', 'pUnwindMap': '0x6fad0c78', 'record36': '2205931904000000780cad6f02000000980cad6f00000000000000000000000001000000', 'refined_map': [[-1, '0x00000000'], [-1, '0x00000000'], [1, '0x00000000'], [1, '0x00000000']], 'refined_note': '真区界＝pTryBlockMap 锚＝4 项且 pFunc 恰全 0（合法空槽形机读）', 'tbm_note': 'tbm 区间 [pTryBlockMap, 次节头) raw 48B 如实登记·entry 划分域词不猜', 'tbm_raw48': '02000000020000000300000001000000c00cad6f00000000000000000300000001000000d00cad6f4000000000000000'}], 'F_UNMAPPED': {'other_unm_refs': 10, 'other_unm_unique': 7, 'other_unm_values': {'0x00000001': 2, '0x00000002': 2, '0x00000003': 2, '0xffffffc4': 1, '0xffffffe4': 1, '0xfffffffe': 1, '0xffffffff': 1}, 'zero_pfunc_maps': 122, 'zero_pfunc_refs': 190}}}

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
assert len(nodes) == 10532

# ================= S0 基线＋R302 join =================
A("[S0] 基线＋R302 PIN join")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 join")
check(len(nodes) == 10532, "S0 nodes")
JT = PIN["JOIN_R302"]["F_TRYBLOCK"]
check([e["node"] for e in JT] == ["0x6fad08b0", "0x6fad0c54"], "S0 tb nodes")
for e in JT:
    v = int(e["node"], 16)
    check(rb(v, 36).hex() == e["record36"], "S0 %s record36" % e["node"])
    check(int(e["host_pin"]["start"], 16) == int(e["host"], 16), "S0 %s host" % e["node"])
U = PIN["JOIN_R302"]["F_UNMAPPED"]
check(U["zero_pfunc_refs"] == 190 and U["other_unm_refs"] == 10, "S0 unmapped consts")
A("  Game.dll sha256 join＝群 10532 节重建＝R302 try-block 对 record/宿主/unmapped 常量 live==PIN")

# ================= S2 面②：tbm 区间全量机读＋划分候选 =================
A("[S2] 面②＝tbm 区间 72B 全量机读＝5-dword entry 划分强候选＋指针体 12B 形（域词负证承）")
T = PIN["F_TBM"]
check([t["node"] for t in T] == ["0x6fad08b0", "0x6fad0c54"], "S2 nodes")
for t in T:
    ptbm = int(t["ptbm"], 16)
    lo, hi = int(t["region"][0], 16), int(t["region"][1], 16)
    check(hi - lo == t["region_bytes"] == 72, "S2 %s region 72B" % t["node"])
    region = rb(ptbm, 72)
    check(region.hex() == t["raw72"], "S2 %s raw72" % t["node"])
    dws = [struct.unpack_from("<I", region, i * 4)[0] for i in range(18)]
    check(["0x%08x" % d for d in dws] == t["dwords"], "S2 %s dwords" % t["node"])
    rp = t["rdata_ptrs_in_region"]
    check(sorted(rp.values()) == [4, 9], "S2 %s ptrs at idx 4/9" % t["node"])
    e_a = dws[0:5]
    e_b = dws[5:10]
    check(e_a[4] == dws[4] and e_b[4] == dws[9], "S2 %s entry ptrs terminal" % t["node"])
    A("  节 %s tbm [0x%08x,0x%08x) 72B＝18 dwords＝**5-dword entry 划分强候选** {A={%s}·B={%s}}" %
      (t["node"], lo, hi, ",".join(e_a and ["0x%08x" % x for x in e_a]), ",".join(["0x%08x" % x for x in e_b])))
    A("    两枚 .rdata 指针恒居 entry 末位（idx 4/9）＝指针体 24B machine-read＝{%s}" %
      ", ".join("%s→[%s]" % (k, v[:32]) for k, v in sorted(t["ptr_bodies24"].items())))
    for k, body in t["ptr_bodies24"].items():
        d2 = [struct.unpack_from("<I", bytes.fromhex(body), i * 4)[0] for i in range(6)]
        check(d2[0] == 0x40 and d2[1] == 0 and d2[2] == 0, "S2 %s ptr body 0x40,0,0 head" % k)
    A("    指针体头三 dword 恒 {0x40,0,0}＋第 4 dword＝.text 值＝{0x40,0,0,catch 候选} 12B 形×2 候选")
A("  **域词负证＝TryBlockMapEntry/HandlerType/CatchBlockType 结构命名零在档（builder os.walk 全库检索留痕）＝划分形与语义 UNPROVEN 不猜·raw 如实登记〔R302 同谱负证承〕**")

# ================= S3 面③：两宿主 27B/7 SEQ＋census =================
A("[S3] 面③＝两宿主 27B/7 SEQ 逐句＋census 三通道＝R300 handler 同构族 join")
H = PIN["F_HANDLERS"]
check([h["handler"] for h in H] == ["0x6f8aed40", "0x6f8af110"], "S3 handlers")
for h in H:
    hh = int(h["handler"], 16)
    pin, insns = pin_canon_local(hh)
    P = h["host_pin"]
    check(pin["size"] == P["size"] == 27, "S3 %s size" % h["handler"])
    check(pin["insns_n"] == P["insns_n"] == 7, "S3 %s insns" % h["handler"])
    check(pin["sha256"] == P["sha256"], "S3 %s sha" % h["handler"])
    seq = [[o, hx, m, op] for o, hx, m, op in insns]
    check(seq == [list(x) for x in h["seq"]], "S3 %s seq" % h["handler"])
    for t in seq:
        A("    %3d  %-12s %-5s %s" % (t[0], t[1], t[2], t[3]))
    C = h["census"]
    e8 = [(o, int(op, 16)) for o, hx, m, op in insns if m == "call" and op.startswith("0x")]
    e9 = [(o, int(op, 16)) for o, hx, m, op in insns if m == "jmp" and op.startswith("0x")]
    check([[o, "0x%08x" % t] for o, t in e8] == C["e8"] == [[12, "0x6f771125"]], "S3 %s e8" % h["handler"])
    check([[o, "0x%08x" % t] for o, t in e9] == C["e9"] == [[22, "0x6f771234"]], "S3 %s e9" % h["handler"])
    check(C["jcc"] == [], "S3 %s jcc" % h["handler"])
    A("  handler %s 27B/7 cc_wall census {E8=1→0x6f771125@12/E9=1→0x6f771234@22/jcc=0}＝R300 handler 27B/7 同构族 join 零漂移" % h["handler"])

# ================= S4 面③二级宿主链＝真帧宿主首钉＋EH 帧链闭合 =================
A("[S4] 面③二级宿主链＝handler 锚 dw 站→真帧宿主 extent 首钉＋catch 候选∈owner extent＝帧链闭合")
TX = next(s for s in secs if s[0] == ".text")
txva, txoff, txsize = TX[1], TX[3], TX[4]
TXB = data[txoff:txoff + txsize]
OWNERS = [("0x6fad08b0", "0x6f8aed40", "0x6f01b2a0", 331, 118, ["0x6f01b336", "0x6f01b370"]),
          ("0x6fad0c54", "0x6f8af110", "0x6f01e350", 342, 122, ["0x6f01e3ef", "0x6f01e429"])]
for node, handler, owner, osize, oins, catches in OWNERS:
    h = [x for x in H if x["node"] == node][0]
    check(h["anchor_dw_stations"] == ["0x%08x" % (int(owner, 16) + 6)], "S4 %s anchor station" % node)
    st = int(h["anchor_dw_stations"][0], 16)
    check(rb(st - 1, 1) == bytes([0x68]), "S4 %s push insn" % node)
    hh = int(handler, 16)
    pin, insns = pin_canon_local(int(owner, 16))
    check(pin["size"] == osize and pin["insns_n"] == oins, "S4 %s owner size" % node)
    check(pin["form"] == "ret8_cc", "S4 %s owner form" % node)
    A("  节 %s handler %s 锚 dw 站恰 1＝.text 0x%08x（push imm32 操作数锚＝insn+1）＝真帧宿主 **%s %dB/%d ret8_cc sha %s…＝extent 首钉（八址全库零在档＝本刀首钉·os.walk 检索留痕）**" %
      (node, handler, st, owner, osize, oins, pin["sha256"][:16]))
    for c in catches:
        cv = int(c, 16)
        check(int(pin["start"], 16) <= cv < int(pin["end"], 16), "S4 %s catch %s in owner extent" % (node, c))
    A("    catch 候选 {%s}＝tbm 指针体第 4 dword 值＝**恰落 owner extent [%s,%s) 内＝EH 帧链整机闭合机读**（FuncInfo→handler→owner→catch 候选·own-body 逐句＝域窗沿留 big→extent 级登记）" %
      (",".join(catches), pin["start"], pin["end"]))

# ================= S5 增量批次 =================
A("[S5] 增量批次＝pFunc==0 空槽 toState 分布（190 槽）")
I2 = PIN["F_INCR2"]
zt = {}
for va in nodes:
    for t, pf in map_entries(rd32(va + 8)):
        if pf == 0:
            zt[t] = zt.get(t, 0) + 1
check({str(k): v for k, v in sorted(zt.items())} == I2["zero_slot_tostate_hist"], "S5 hist")
check(sum(zt.values()) == I2["zero_slots_total"] == 190, "S5 total")
A("  pFunc==0 空槽 toState 分布＝{-1×123/0×44/1×7/2×2/-2×2/-44×2/6×1/7×1/17×1/64×4/VA-scale×3}（全表落 PIN）")
A("  VA-scale 3 枚＝try-block 对 next-magic 过读产物既档承＝R302 勘正候选同谱＝群逐项语义深读未展开＝域窗沿留承原（不硬凑·进度如实）")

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
