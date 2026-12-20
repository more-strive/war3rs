# -*- coding: utf-8 -*-
# R302 探针（RENDER-FUNCDOM3-EV·probe_render_funcdom3_ev.py）：R301 节沿留打包
# ＝②unmapped 200 靶域归属定谳（本世系自修勘正候选）＋③.rdata 2 靶指向体归属
# ＋④try-block FuncInfo 对 own-body＋宿主＋余力①增量批次：
#   ②unmapped 200 refs 拆分＝**pFunc==0 合法空槽 190 refs/122 maps**（map 表空槽形机读）
#   ＋**非零过读产物 10 refs/7 值 {1×2,2×2,3×2,0xffffffc4(-60),0xffffffe4(-28),0xfffffffe(-2),
#   0xffffffff(-1)}**＝近 1 常量域＝R301「unmapped 靶域归属」读法勘正候选（两类拆分·非真
#   funclet 靶·原文不回改）
#   ③.rdata 2 靶 {0x6fad092c/0x6fad0cd0}＝各落 try-block 对源节自身 next-magic 过读区间内
#   ＝同笔勘正候选（区间内后继结构字节被读作 pFunc·非真靶）
#   ④try-block 对 {0x6fad08b0/0x6fad0c54}＝record 36B 全字段钉 {magic·maxState 4·nTryBlocks 2·
#   pTryBlockMap}＋**真 unwind map 区界精化＝pTryBlockMap 锚＝恰 4 项且 pFunc 恰全 0**（合法
#   空槽形·next-magic 对其过读 13 项＝勘正候选同笔）＋tbm 区间 raw 48B 如实登记（entry 划分
#   域词不猜）＋**B8 站宿主 join＝{0x6f8aed40/0x6f8af110} 各 27B/7 cc_wall（EH-handler 子体
#   头锚宿主＝R300 handler 27B/7 同构族·流验证 True）**
#   ⑤增量批次＝m1 per-map 全表 13 keys（R301 PIN 只 top12）＋pFunc==0 per-map 直方 {1×74/
#   2×41/3×3/5×1/6×1/7×2}＝逐项语义深读仍未展开＝域窗沿留承原（不硬凑·进度如实）
#   （续棒取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-funcdom-ev-r299/
#   recon3.py→facts3.json→gen_probe3.py·join 常量自 probe_render_funcdom2_ev.py PIN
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
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-funcdom3-ev.txt")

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


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'F_INCR': {'m1_per_map_hist_full': {'1': 7578, '10': 3, '2': 2040, '20': 1, '29': 1, '3': 527, '4': 312, '5': 20, '6': 40, '67': 1, '7': 5, '8': 1, '9': 3}, 'zero_pfunc_per_map_hist': {'1': 74, '2': 41, '3': 3, '5': 1, '6': 1, '7': 2}}, 'F_RDATA_TARGETS': {'targets': {'0x6fad092c': {'from_nodes': ['0x6fad08b0'], 'refs': 1}, '0x6fad0cd0': {'from_nodes': ['0x6fad0c54'], 'refs': 1}}, 'tb_regions': {'0x6fad08b0': {'map_start': '0x6fad08d4', 'overread_end': '0x6fad093c'}, '0x6fad0c54': {'map_start': '0x6fad0c78', 'overread_end': '0x6fad0ce0'}}, 'verdict': '两靶均落 try-block 对 next-magic 过读区间内＝非真 funclet 靶＝R301 面③读法勘正候选'}, 'F_TRYBLOCK': [{'b8_station': '0x6f8aed51', 'host': '0x6f8aed40', 'host_insns_head12': [[0, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [4, '8d420c', 'lea', 'eax, [edx + 0xc]'], [7, '8b4ae4', 'mov', 'ecx, dword ptr [edx - 0x1c]'], [10, '33c8', 'xor', 'ecx, eax'], [12, 'e8d423ecff', 'call', '0x6f771125'], [17, 'b8b008ad6f', 'mov', 'eax, 0x6fad08b0'], [22, 'e9d924ecff', 'jmp', '0x6f771234']], 'host_pin': {'end': '0x6f8aed5b', 'form': 'cc_wall', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'next_head8': '8b45f083e0010f84', 'post_cc': 5, 'pre_cc': 1, 'prev_tail3': 'ecffcc', 'sha256': '9eff890504bc895d49c9d6c4689aa1ccd15c904d65e675ebfd8f2573618ce2cb', 'size': 27, 'start': '0x6f8aed40'}, 'host_stream_verified': True, 'maxState': 4, 'nTryBlocks': 2, 'nextmagic_overread_entries': 13, 'node': '0x6fad08b0', 'pTryBlockMap': '0x6fad08f4', 'pUnwindMap': '0x6fad08d4', 'record36': '2205931904000000d408ad6f02000000f408ad6f00000000000000000000000001000000', 'refined_map': [[-1, '0x00000000'], [-1, '0x00000000'], [1, '0x00000000'], [1, '0x00000000']], 'refined_note': '真区界＝pTryBlockMap 锚＝4 项且 pFunc 恰全 0（合法空槽形机读）', 'tbm_note': 'tbm 区间 [pTryBlockMap, 次节头) raw 48B 如实登记·entry 划分域词不猜', 'tbm_raw48': '020000000200000003000000010000001c09ad6f000000000000000003000000010000002c09ad6f4000000000000000'}, {'b8_station': '0x6f8af121', 'host': '0x6f8af110', 'host_insns_head12': [[0, '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], [4, '8d420c', 'lea', 'eax, [edx + 0xc]'], [7, '8b4ae4', 'mov', 'ecx, dword ptr [edx - 0x1c]'], [10, '33c8', 'xor', 'ecx, eax'], [12, 'e80420ecff', 'call', '0x6f771125'], [17, 'b8540cad6f', 'mov', 'eax, 0x6fad0c54'], [22, 'e90921ecff', 'jmp', '0x6f771234']], 'host_pin': {'end': '0x6f8af12b', 'form': 'cc_wall', 'head8': '8b5424088d420c8b', 'insns_n': 7, 'next_head8': '8d4d08e9f8b776ff', 'post_cc': 5, 'pre_cc': 5, 'prev_tail3': 'cccccc', 'sha256': '912b55ac8b9e0affaeb4e6e0cc58af5089244f8becdb5956174e4a551468f589', 'size': 27, 'start': '0x6f8af110'}, 'host_stream_verified': True, 'maxState': 4, 'nTryBlocks': 2, 'nextmagic_overread_entries': 13, 'node': '0x6fad0c54', 'pTryBlockMap': '0x6fad0c98', 'pUnwindMap': '0x6fad0c78', 'record36': '2205931904000000780cad6f02000000980cad6f00000000000000000000000001000000', 'refined_map': [[-1, '0x00000000'], [-1, '0x00000000'], [1, '0x00000000'], [1, '0x00000000']], 'refined_note': '真区界＝pTryBlockMap 锚＝4 项且 pFunc 恰全 0（合法空槽形机读）', 'tbm_note': 'tbm 区间 [pTryBlockMap, 次节头) raw 48B 如实登记·entry 划分域词不猜', 'tbm_raw48': '02000000020000000300000001000000c00cad6f00000000000000000300000001000000d00cad6f4000000000000000'}], 'F_UNMAPPED': {'other_unm_refs': 10, 'other_unm_unique': 7, 'other_unm_values': {'0x00000001': 2, '0x00000002': 2, '0x00000003': 2, '0xffffffc4': 1, '0xffffffe4': 1, '0xfffffffe': 1, '0xffffffff': 1}, 'zero_pfunc_maps': 122, 'zero_pfunc_refs': 190}, 'JOIN_R301': {'F_FIELDS': {'nIPMap': {'distinct': 0, 'nonzero': 0, 'top': {}, 'zero': 10532}, 'nTryBlocks': {'distinct': 1, 'nonzero': 2, 'top': {'2': 2}, 'zero': 10530}, 'pEST': {'distinct': 0, 'nonzero': 0, 'top': {}, 'zero': 10532}, 'pESTList': {'distinct': 1, 'nonzero': 10532, 'top': {'1': 10532}, 'zero': 0}, 'pIPMap': {'distinct': 0, 'nonzero': 0, 'top': {}, 'zero': 10532}, 'pTryBlockMap': {'distinct': 2, 'nonzero': 2, 'top': {'1873610996': 1, '1873611928': 1}, 'zero': 10530}}, 'F_TARGETS': {'entries_total': 20902, 'in_6f8ba_domain': 138, 'known8_hits': {'0x6f8ba5f0': 1, '0x6f8ba620': 1, '0x6f8ba7b0': 1, '0x6f8ba8d0': 1, '0x6f8ba910': 2, '0x6f8ba928': 2, '0x6f8ba950': 1, '0x6f8baa40': 1}, 'known8_unique': 8, 'sec_dist': {'.rdata': 2, '.text': 20700, 'unmapped': 200}, 'top_targets': [{'refs': 190, 'va': '0x00000000'}, {'refs': 2, 'va': '0x00000002'}, {'refs': 2, 'va': '0x00000001'}, {'refs': 2, 'va': '0x00000003'}, {'refs': 2, 'va': '0x6f8aee4b'}, {'refs': 2, 'va': '0x6f8af360'}, {'refs': 2, 'va': '0x6f8afe10'}, {'refs': 2, 'va': '0x6f8b0b50'}], 'unique_targets': 20018}, 'F_TOSHAPE': {'entries_total': 20902, 'first_entry_m1': 10532, 'last_entry_m1': 8750, 'm1_count_per_map_hist': {'1': 7578, '10': 3, '2': 2040, '20': 1, '29': 1, '3': 527, '4': 312, '5': 20, '6': 40, '7': 5, '8': 1, '9': 3}, 'maps_all_m1': 8428, 'maps_any_pos': 1131, 'maps_nonincreasing': 8428, 'maps_single_m1': 6060, 'maps_violate_noninc': 2104, 'nodes': 10532, 'pos_value_hist_top': {'1': 1206, '10': 53, '11': 44, '12': 52, '13': 42, '14': 34, '15': 36, '2': 612, '3': 341, '30': 37, '4': 238, '5': 149, '6': 121, '7': 102, '8': 65, '9': 70}, 'pos_values_distinct': 54}}}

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
    subs = []
    va = start
    form = "cc_wall"
    if not _rb(start, 1) or _rb(start, 1) == bytes([0xCC]):
        return {"start": "0x%08x" % start, "end": "0x%08x" % start, "size": 0,
                "insns_n": 0, "form": "cc_wall", "sha256": hashlib.sha256(b"").hexdigest(),
                "pre_cc": pre, "prev_tail3": _rb(start - 3, 3).hex(),
                "post_cc": _fwd(start), "next_head8": _rb(start + _fwd(start), 8).hex(),
                "head8": _rb(start, 8).hex()}, []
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
            subs.append((nxt - start, "ret%s_nocc" % ins.op_str))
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


# ================= S0 基线＋R301 join =================
A("[S0] 基线＋R301 PIN join")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 join")
check(len(nodes) == 10532, "S0 nodes")
JT = PIN["JOIN_R301"]["F_TARGETS"]
sd = {}
n_total = 0
for va in nodes:
    for t, pf in map_entries(rd32(va + 8)):
        n_total += 1
        s = sec_of(pf) or "unmapped"
        sd[s] = sd.get(s, 0) + 1
check({k: v for k, v in sorted(sd.items(), key=lambda kv: -kv[1])} == JT["sec_dist"], "S0 sec dist")
check(sd.get("unmapped") == 200, "S0 unmapped 200")
check(sd.get(".rdata") == 2, "S0 rdata 2")
A("  Game.dll sha256 join＝群 10532 节重建＝R301 靶谱节分布 live==PIN（unmapped 200/.rdata 2 入参）")

# ================= S2 面②：unmapped 拆分 =================
A("[S2] 面②＝unmapped 200 refs 拆分＝pFunc==0 合法空槽 190＋非零过读 10（勘正候选）")
zr = 0
zmaps = 0
ou = {}
for va in nodes:
    has0 = False
    for t, pf in map_entries(rd32(va + 8)):
        if sec_of(pf) is None:
            if pf == 0:
                zr += 1
                has0 = True
            else:
                ou[pf] = ou.get(pf, 0) + 1
    if has0:
        zmaps += 1
U = PIN["F_UNMAPPED"]
check(zr == U["zero_pfunc_refs"] == 190, "S2 zero refs")
check(zmaps == U["zero_pfunc_maps"] == 122, "S2 zero maps")
check(sum(ou.values()) == U["other_unm_refs"] == 10, "S2 other refs")
check(len(ou) == U["other_unm_unique"] == 7, "S2 other unique")
check({("0x%08x" % k): v for k, v in sorted(ou.items())} == U["other_unm_values"], "S2 other values")
A("  **pFunc==0 合法空槽形＝190 refs/122 maps**（map 表空槽机读·域词不猜）＝非真 funclet 靶")
A("  **非零过读产物＝10 refs/7 值 {0x1×2,0x2×2,0x3×2,0xffffffc4(-60),0xffffffe4(-28),0xfffffffe(-2),0xffffffff(-1)}**＝近 1 常量域＝区界过读产物机读")
A("  **勘正候选＝R301「unmapped 200 靶域归属」读法拆分＝两类（合法空槽＋过读）皆非真 funclet 靶〔本世系自修·原文不回改〕**")

# ================= S3 面③：.rdata 2 靶归属 =================
A("[S3] 面③＝.rdata 2 靶归属＝try-block 对源节过读区间内（勘正候选同笔）")
rt = {}
for va in nodes:
    for t, pf in map_entries(rd32(va + 8)):
        if sec_of(pf) == ".rdata":
            rt.setdefault(pf, []).append(va)
check(len(rt) == 2, "S3 two targets")
R3 = PIN["F_RDATA_TARGETS"]
for k, rec in sorted(R3["targets"].items()):
    kv = int(k, 16)
    src = int(rec["from_nodes"][0], 16)
    check(rt.get(kv) == [src], "S3 %s from node" % k)
    reg = R3["tb_regions"][hex(src)]
    lo = int(reg["map_start"], 16)
    hi = int(reg["overread_end"], 16)
    check(lo <= kv < hi, "S3 %s in overread region" % k)
    check(nxt_check := (next_magic(lo) == hi), "S3 region bound")
A("  {0x6fad092c←0x6fad08b0/0x6fad0cd0←0x6fad0c54}＝各落源节自身 next-magic 过读区间内")
A("  ＝**同笔勘正候选＝区间内后继结构字节被读作 pFunc·非真 funclet 靶〔原文不回改〕**")

# ================= S4 面④：try-block 对 own-body＋宿主 =================
A("[S4] 面④＝try-block 对 {0x6fad08b0/0x6fad0c54} 全字段钉＋真区界精化＋宿主 join")
TB = PIN["F_TRYBLOCK"]
check([e["node"] for e in TB] == ["0x6fad08b0", "0x6fad0c54"], "S4 nodes")
for e in TB:
    v = int(e["node"], 16)
    check(rb(v, 36).hex() == e["record36"], "S4 %s record36" % e["node"])
    check(rd32(v + 4) == e["maxState"] == 4, "S4 %s maxState" % e["node"])
    check(rd32(v + 12) == e["nTryBlocks"] == 2, "S4 %s nTryBlocks" % e["node"])
    check("0x%08x" % rd32(v + 16) == e["pTryBlockMap"], "S4 %s ptbm" % e["node"])
    pu = rd32(v + 8)
    check("0x%08x" % pu == e["pUnwindMap"], "S4 %s puw" % e["node"])
    refined = []
    va = pu
    while va + 8 <= int(e["pTryBlockMap"], 16):
        refined.append((struct.unpack_from("<i", data, va2off(secs, va))[0], rd32(va + 4)))
        va += 8
    check([[t, "0x%08x" % pf] for t, pf in refined] == e["refined_map"], "S4 %s refined map" % e["node"])
    check(len(refined) == 4 and all(pf == 0 for _, pf in refined), "S4 %s refined all zero pfunc" % e["node"])
    check(len(map_entries(pu)) == e["nextmagic_overread_entries"] == 13, "S4 %s overread 13" % e["node"])
    check(rb(int(e["pTryBlockMap"], 16), 48).hex() == e["tbm_raw48"], "S4 %s tbm raw" % e["node"])
    st = int(e["b8_station"], 16)
    TX = next(s for s in secs if s[0] == ".text")
    TXB = data[TX[3]:TX[3] + TX[4]]
    pat = struct.pack("<I", v)
    stations = []
    jj = TXB.find(b"\xb8")
    while jj >= 0:
        if jj + 5 <= len(TXB) and struct.unpack_from("<I", TXB, jj + 1)[0] == v:
            stations.append(TX[1] + jj)
        jj = TXB.find(b"\xb8", jj + 1)
    check(stations == [st], "S4 %s b8 station unique" % e["node"])
    hh = int(e["host"], 16)
    hp, hins = pin_canon_local(hh)
    P = e["host_pin"]
    check(hp["size"] == P["size"] == 27, "S4 %s host size" % e["node"])
    check(hp["insns_n"] == P["insns_n"] == 7, "S4 %s host insns" % e["node"])
    check(hp["form"] == P["form"] == "cc_wall", "S4 %s host form" % e["node"])
    check(hp["sha256"] == P["sha256"], "S4 %s host sha" % e["node"])
    check(int(hp["start"], 16) <= st < int(hp["end"], 16), "S4 %s membership" % e["node"])
    check(any(off == st - hh for off, _h, _m, _op in hins), "S4 %s on stream" % e["node"])
    check(hins[-1][2] == "jmp" and int(hins[-1][3], 16) == 0x6f771234, "S4 %s tail jmp" % e["node"])
    A("  节 %s＝record 36B 全字段钉 {maxState 4·nTryBlocks 2·pUnwindMap %s·pTryBlockMap %s}" %
      (e["node"], e["pUnwindMap"], e["pTryBlockMap"]))
    A("    真区界精化＝pTryBlockMap 锚＝map 恰 4 项且 pFunc 恰全 0（合法空槽形·next-magic 过读 13 项＝勘正候选同笔）")
    A("    tbm 区间 raw 48B＝%s（entry 划分域词不猜·raw 如实登记）" % e["tbm_raw48"])
    A("    B8 站 %s＝宿主 %s 27B/7 cc_wall sha %s…＝EH-handler 子体头锚宿主（R300 handler 27B/7 同构族·尾 jmp 0x6f771234·流验证 True）" %
      (e["b8_station"], e["host"], e["host_pin"]["sha256"][:16]))

# ================= S5 增量批次 =================
A("[S5] 增量批次＝m1 per-map 全表＋pFunc==0 per-map 直方（逐项深读未展开＝沿留承原）")
I = PIN["F_INCR"]
m1f = {}
zph = {}
for va in nodes:
    ent = map_entries(rd32(va + 8))
    m1n = sum(1 for t, _ in ent if t == -1)
    m1f[m1n] = m1f.get(m1n, 0) + 1
    zn = sum(1 for _, pf in ent if pf == 0)
    if zn:
        zph[zn] = zph.get(zn, 0) + 1
check({str(k): v for k, v in sorted(m1f.items())} == I["m1_per_map_hist_full"], "S5 m1 full")
check({str(k): v for k, v in sorted(zph.items())} == I["zero_pfunc_per_map_hist"], "S5 zero hist")
A("  m1 per-map 全表 %d keys（R301 PIN 只 top12＝本笔补全）＝pFunc==0 per-map 直方 {1×74/2×41/3×3/5×1/6×1/7×2}" % len(I["m1_per_map_hist_full"]))
A("  群 10532 节逐项语义深读仍未展开＝域窗沿留承原（不硬凑·进度如实）")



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
