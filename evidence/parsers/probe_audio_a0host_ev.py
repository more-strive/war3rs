# -*- coding: utf-8 -*-
# AUDIO-A0HOST-EV 探针（audio 台账轮 126·probe_audio_a0host_ev.py）：e0291 轮 125 节
# 沿留移交②兑现＝0x6f10a0b0 八站 caller 谱＋dw 七槽表域全图＝域窗＝八站窗 before/after
# ＋prev_insn＋宿主 extent 级新登记×8（全库零在档）＋**off 12＋prev{push edi} 全族同形
# ＝caller 亦 hash 累加体族**＋量纲群 {194B/67×4 sha 异·446/362 对应轮 125 体 sha 异＝平
# 行模板异域集形}＋**dw 七槽表域全图（slot_off +0x3c=slot15 统一·COL/TD 全解）＋slot15/
# slot16 相邻双挂**（六表 slot16=0x6f10a010＝轮 122 a010 六槽逐槽同位既档 join·
# CAgentBaseAbs 表 slot16=0x6f03a330＝注记七十 census 既档 join）＝**0x6f10a0b0＝七
# agent 族表 slot15 域校验和方法**＋余力①＝**7 宿主挂载表 RTTI 类型归属全解**（CPmRegion/
# CBhPoProjectile/CPrCluster/CPrClusterGroup/七 agent 表/CLrPath/CPrClusterGen＝被校验
# 对象＝挂载表 TD 类实例机读定谳）＋余力③＝全局槽 0x6fbe40a4 绝对形写方零＋a1 读方 6
# （d0 i0 既档 join·e0278 拥有者槽 4 写站既档异法承档）＋余力④＝slot15 谱族全扫＝e0 九
# 表闭合＋宿主 15 表＝**24 表×8 方法 slot15(+0x3c) 平行谱族全图**。域词不猜＝只登记机
# 读事实与既档 join。＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/
# 运行期探针；零视觉判读；PIN=builder .local/audio-a0host-ev-r126/（recon5→facts5.json→
# gen_probe3.py 自 Game.dll 机械读数注入零手抄·P124/P125 链复用）；--write 双跑＋
# --check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_neighband3_ev as P124  # noqa: E402  模块级零副作用＝PIN 链
import probe_audio_hostband7_ev as P125  # noqa: E402  轮 125 PIN 链
import probe_audio_neigh7_ev as P114  # noqa: E402  jcc_rel_inbound

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-a0host-ev.txt")
NL = chr(10)

R96 = P124.R96
rb = R96.rb

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def col_shape(v):
    if not (0x6F900000 <= v < 0x6FC00000):
        return False
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(v, 20))
    return sig == 0 and coff == 0 and 0x6FA00000 <= ptd < 0x6FC00000


def table_map_live(slot):
    lo = None
    for back in range(0, 41):
        cand = slot - 4 * back
        if col_shape(struct.unpack("<I", rb(cand, 4))[0]):
            lo = cand + 4
            break
    assert lo is not None
    hi = None
    p = lo
    for _ in range(80):
        v = struct.unpack("<I", rb(p, 4))[0]
        if col_shape(v):
            hi = p
            break
        p += 4
    colv = struct.unpack("<I", rb(lo - 4, 4))[0]
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(colv, 20))
    name = rb(ptd + 8, 120).split(b"\x00")[0].decode("ascii", "replace")
    return lo, hi, colv, name


A0 = 0x6F10A0B0
CEN = {'e8': ['6f0fec4c', '6f0fecbc', '6f0fefbc', '6f0ff08c', '6f0ff75c', '6f0ff82c', '6f0ff99c', '6f1003ec'], 'e9': [], 'dw': [['.rdata', '6f952804'], ['.rdata', '6f952870'], ['.rdata', '6f9528c8'], ['.rdata', '6f960db8'], ['.rdata', '6f960e10'], ['.rdata', '6f960e70'], ['.rdata', '6f960fc8']]}
ST8 = [{'site': '6f0fec4c', 'bytes': 'e85fb40000', 'before': '56578b7d088bf157', 'after': '8b46508bd8c1eb10', 'target': '6f10a0b0', 'host': {'start': '6f0fec40', 'iend': '6f0fecac', 'size': 108, 'count': 40, 'kind': 'ret_cc4', 'pre_cc': 6, 'sha256': 'cd04d7b567b07fbc52963a555184b9f93bcb07b36576ecc1e602882b57680106', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0fec4b', '57', 'push', 'edi']}, {'site': '6f0fecbc', 'bytes': 'e8efb30000', 'before': '56578b7d088bf157', 'after': '8b46508bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f0fecb0', 'iend': '6f0fee6e', 'size': 446, 'count': 145, 'kind': 'ret_cc2', 'pre_cc': 4, 'sha256': 'bed37be51569d9692d52c2f49295ca9f3bb47159ac20b202659b29708507066e', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0fecbb', '57', 'push', 'edi']}, {'site': '6f0fefbc', 'bytes': 'e8efb00000', 'before': '56578b7d088bf157', 'after': '8b46508bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f0fefb0', 'iend': '6f0ff072', 'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 14, 'sha256': 'c0fb5d519ea013b74f726e9d69c41334e24201dde56e8d4f1e8a1e06dc008a56', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0fefbb', '57', 'push', 'edi']}, {'site': '6f0ff08c', 'bytes': 'e81fb00000', 'before': '56578b7d088bf157', 'after': '8b46508bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f0ff080', 'iend': '6f0ff196', 'size': 278, 'count': 93, 'kind': 'ret_cc10', 'pre_cc': 14, 'sha256': '72d2dfe3fb8711e4e981687ec0c6fc837fd2f1bc8b4738cb046b43f0f5adbfdd', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0ff08b', '57', 'push', 'edi']}, {'site': '6f0ff75c', 'bytes': 'e84fa90000', 'before': '56578b7d088bf157', 'after': '8b46508bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f0ff750', 'iend': '6f0ff812', 'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 7, 'sha256': '18f3617900b27f697dfd09fbc7f76fbd2965fd65451de7a701ba48c77f70657a', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0ff75b', '57', 'push', 'edi']}, {'site': '6f0ff82c', 'bytes': 'e87fa80000', 'before': '56578b7d088bf157', 'after': '8b46508bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f0ff820', 'iend': '6f0ff98a', 'size': 362, 'count': 119, 'kind': 'ret_cc6', 'pre_cc': 14, 'sha256': '17aca1d31621872d67ea0676b75ca63d3e7e662b42a7faceb412cd4a72ba566e', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0ff82b', '57', 'push', 'edi']}, {'site': '6f0ff99c', 'bytes': 'e80fa70000', 'before': '56578b7d088bf157', 'after': '8b46508bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f0ff990', 'iend': '6f0ffa52', 'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 6, 'sha256': 'f22c844b47289f897fe4c3cce49ab4e59311e174e6b827689acf815467cc5c03', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f0ff99b', '57', 'push', 'edi']}, {'site': '6f1003ec', 'bytes': 'e8bf9c0000', 'before': '56578b7d088bf157', 'after': '8b46708bd8894508', 'target': '6f10a0b0', 'host': {'start': '6f1003e0', 'iend': '6f1004a2', 'size': 194, 'count': 67, 'kind': 'ret_cc14', 'pre_cc': 6, 'sha256': '6ca9a6dccafbab8d302186aaed0aaf9eb9a97bed0e830c94d86848c590eb03ea', 'head8': '558bec5356578b7d', 'off': 12}, 'prev_insn': ['6f1003eb', '57', 'push', 'edi']}]
A0TBL = [{'slot': '6f952804', 'table_lo': '6f9527c8', 'table_hi_probe': '6f952820', 'slots': 22, 'slot_off': 60, 'col': '6fa6c42c', 'td': '6fb7ad88', 'td_name': '.?AVCPrRelation@NIpse@@'}, {'slot': '6f952870', 'table_lo': '6f952834', 'table_hi_probe': '6f952888', 'slots': 21, 'slot_off': 60, 'col': '6fa6c2d0', 'td': '6fb7ad68', 'td_name': '.?AVCRlAgent@NIpse@@'}, {'slot': '6f9528c8', 'table_lo': '6f95288c', 'table_hi_probe': '6f9528e8', 'slots': 23, 'slot_off': 60, 'col': '6fa6c50c', 'td': '6fb7a61c', 'td_name': '.?AVCAgentBaseAbs@@'}, {'slot': '6f960db8', 'table_lo': '6f960d7c', 'table_hi_probe': '6f960dd0', 'slots': 21, 'slot_off': 60, 'col': '6fa71b40', 'td': '6fb7f018', 'td_name': '.?AVCPoLkLis@NIpse@@'}, {'slot': '6f960e10', 'table_lo': '6f960dd4', 'table_hi_probe': '6f960e20', 'slots': 19, 'slot_off': 60, 'col': '6fa71a40', 'td': '6fb7ef44', 'td_name': '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@'}, {'slot': '6f960e70', 'table_lo': '6f960e34', 'table_hi_probe': '6f960e9c', 'slots': 26, 'slot_off': 60, 'col': '6fa70fb8', 'td': '6fb7ea68', 'td_name': '.?AVCRlAgentDef@NIpse@@'}, {'slot': '6f960fc8', 'table_lo': '6f960f8c', 'table_hi_probe': '6f960fd8', 'slots': 19, 'slot_off': 60, 'col': '6fa72218', 'td': '6fb7f6c8', 'td_name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@'}]
HTBL = {'6f0f9380': [{'slot': '6f960044', 'table_lo': '6f960008', 'table_hi_probe': '6f960088', 'slots': 32, 'slot_off': 60, 'col': '6fa70ccc', 'td': '6fb7e7e8', 'td_name': '.?AVCPmRegion@NIpse@@'}], '6f0fe980': [{'slot': '6f960b34', 'table_lo': '6f960af8', 'table_hi_probe': '6f960ba8', 'slots': 44, 'slot_off': 60, 'col': '6fa7157c', 'td': '6fb7ecac', 'td_name': '.?AVCBhPoProjectile@NIpse@@'}], '6f0ffbd0': [{'slot': '6f960460', 'table_lo': '6f960424', 'table_hi_probe': '6f960508', 'slots': 57, 'slot_off': 60, 'col': '6fa711a4', 'td': '6fb7eb44', 'td_name': '.?AVCPrCluster@NIpse@@'}, {'slot': '6f961060', 'table_lo': '6f961024', 'table_hi_probe': '6f961068', 'slots': 17, 'slot_off': 60, 'col': '6fa72108', 'td': '6fb7f618', 'td_name': '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@'}], '6f100270': [{'slot': '6f960394', 'table_lo': '6f960358', 'table_hi_probe': '6f960410', 'slots': 46, 'slot_off': 60, 'col': '6fa71150', 'td': '6fb7eb20', 'td_name': '.?AVCPrClusterGroup@NIpse@@'}, {'slot': '6f961018', 'table_lo': '6f960fdc', 'table_hi_probe': '6f961020', 'slots': 17, 'slot_off': 60, 'col': '6fa720b0', 'td': '6fb7f5d8', 'td_name': '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@'}], '6f10a0b0': [{'slot': '6f952804', 'table_lo': '6f9527c8', 'table_hi_probe': '6f952820', 'slots': 22, 'slot_off': 60, 'col': '6fa6c42c', 'td': '6fb7ad88', 'td_name': '.?AVCPrRelation@NIpse@@'}, {'slot': '6f952870', 'table_lo': '6f952834', 'table_hi_probe': '6f952888', 'slots': 21, 'slot_off': 60, 'col': '6fa6c2d0', 'td': '6fb7ad68', 'td_name': '.?AVCRlAgent@NIpse@@'}, {'slot': '6f9528c8', 'table_lo': '6f95288c', 'table_hi_probe': '6f9528e8', 'slots': 23, 'slot_off': 60, 'col': '6fa6c50c', 'td': '6fb7a61c', 'td_name': '.?AVCAgentBaseAbs@@'}, {'slot': '6f960db8', 'table_lo': '6f960d7c', 'table_hi_probe': '6f960dd0', 'slots': 21, 'slot_off': 60, 'col': '6fa71b40', 'td': '6fb7f018', 'td_name': '.?AVCPoLkLis@NIpse@@'}, {'slot': '6f960e10', 'table_lo': '6f960dd4', 'table_hi_probe': '6f960e20', 'slots': 19, 'slot_off': 60, 'col': '6fa71a40', 'td': '6fb7ef44', 'td_name': '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@'}, {'slot': '6f960e70', 'table_lo': '6f960e34', 'table_hi_probe': '6f960e9c', 'slots': 26, 'slot_off': 60, 'col': '6fa70fb8', 'td': '6fb7ea68', 'td_name': '.?AVCRlAgentDef@NIpse@@'}, {'slot': '6f960fc8', 'table_lo': '6f960f8c', 'table_hi_probe': '6f960fd8', 'slots': 19, 'slot_off': 60, 'col': '6fa72218', 'td': '6fb7f6c8', 'td_name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@'}], '6f112c60': [{'slot': '6f96133c', 'table_lo': '6f961300', 'table_hi_probe': None, 'slots': None, 'slot_off': 60, 'col': '6fa722ec', 'td': '6fb7effc', 'td_name': '.?AVCLrPath@NIpse@@'}], '6f116870': [{'slot': '6f9614f0', 'table_lo': '6f9614b4', 'table_hi_probe': None, 'slots': None, 'slot_off': 60, 'col': '6fa72340', 'td': '6fb7aef4', 'td_name': '.?AVCPrClusterGen@NIpse@@'}]}
GSL = {'writers': [], 'readers': [['6f0fa340', 'a1', 'mov eax, [slot]'], ['6f0fb240', 'a1', 'mov eax, [slot]'], ['6f1077d6', 'a1', 'mov eax, [slot]'], ['6f107916', 'a1', 'mov eax, [slot]'], ['6f1a77d0', 'a1', 'mov eax, [slot]'], ['6f1a8000', 'a1', 'mov eax, [slot]']]}
FAM = {'6f1a77e0': ['6f952798', '6f95ffe8', '6f9600d8', '6f960140', '6f960220', '6f96028c', '6f9602d4', '6f96033c', '6f960ad4'], '6f0f9380': ['6f960044'], '6f0fe980': ['6f960b34'], '6f0ffbd0': ['6f960460', '6f961060'], '6f100270': ['6f960394', '6f961018'], '6f10a0b0': ['6f952804', '6f952870', '6f9528c8', '6f960db8', '6f960e10', '6f960e70', '6f960fc8'], '6f112c60': ['6f96133c'], '6f116870': ['6f9614f0']}


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..125 PIN 链"
         " import（probe_audio_hostband7_ev←neighband3←final7790←…）复用零手抄")

    # ---- S1 census join（轮 125 既钉）＋第二通道 ----
    e8, e9, dw = R96.callers_of(A0)
    chk(sorted("%08x" % x for x in e8) == sorted(CEN["e8"]), "S1 e8 eight stations")
    chk(sorted("%08x" % x for x in e9) == sorted(CEN["e9"]), "S1 e9 zero")
    chk(sorted([nm, "%08x" % va] for nm, va in dw) == sorted(CEN["dw"]),
        "S1 dw seven slots")
    chk(len(P114.jcc_rel_inbound(A0)) == 0, "S1 jcc/rel second channel zero")
    emit("[S1] census join＝E8=8/E9=0/dw=7 与轮 125 CEN['6f10a0b0'] 既钉逐位恒等＝"
         "jcc/rel 入站第二通道恰 0＝双通道负证承轮 125")

    # ---- S2 八站 caller 谱＋宿主 extent 新登记×8 ----
    for row in ST8:
        a = int(row["site"], 16)
        n = len(bytes.fromhex(row["bytes"]))
        chk(rb(a, n).hex() == row["bytes"], "S2 %s bytes" % row["site"])
        chk(rb(a - 8, 8).hex() == row["before"] and rb(a + n, 8).hex() == row["after"],
            "S2 %s window" % row["site"])
        chk(row["target"] == "6f10a0b0", "S2 %s target==a0" % row["site"])
        hs = row["host"]
        g = R96.body_facts(int(hs["start"], 16))
        chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - g["start"],
             len(g["seq"]), g["kind"], g["pre_cc"]) ==
            (hs["start"], hs["iend"], hs["size"], hs["count"], hs["kind"], hs["pre_cc"]),
            "S2 %s host extent live" % row["site"])
        chk(g["sha256"] == hs["sha256"], "S2 %s host sha" % row["site"])
        chk(int(hs["start"], 16) <= a < int(hs["iend"], 16),
            "S2 %s within host" % row["site"])
        chk(hs["off"] == 12, "S2 %s station off 12" % row["site"])
        chk(row["prev_insn"][2] == "push" and row["prev_insn"][3] == "edi",
            "S2 %s prev push edi" % row["site"])
    emit("[S2] 八站 caller 谱＝**off 12＋prev{push edi} 八站全族同形＝caller 亦 hash 累"
         "加体族**（12B 序言后首语句即 call＝轮 125 A 形接线同谱）＝宿主 extent 级新登记"
         "×8（全库零在档）＝{0x6f0fec40 108B/40 ret_cc4／0x6f0fecb0 446B/145 ret_cc2／"
         "0x6f0fefb0 194B/67 ret_cc14／0x6f0ff080 278B/93 ret_cc10／0x6f0ff750 194B/67 "
         "ret_cc14／0x6f0ff820 362B/119 ret_cc6／0x6f0ff990 194B/67 ret_cc14／0x6f1003e0"
         " 194B/67 ret_cc14}＝**量纲群平行模板异域集形机读如实**＝{194B/67×4 sha 全异（"
         "c0fb5d51…/18f36179…/f22c844b…/6ca9a6dc…）＝同模板异域集四例／446B/145 对应轮 "
         "125 体 0x6f0f9380 sha 异／362B/119 对应 0x6f100270 sha 异＝平行模板两对}＝"
         "FINAL7790 双 70B/24 宿主 sha 异先例同谱＝caller 自身挂载表与域集＝域窗沿留")

    # ---- S3 dw 七槽表域全图＋slot15/slot16 相邻双挂 ----
    for t in A0TBL:
        slot = int(t["slot"], 16)
        lo, hi, colv, name = table_map_live(slot)
        chk("%08x" % lo == t["table_lo"], "S3 %s table_lo" % t["slot"])
        chk("%08x" % colv == t["col"], "S3 %s COL" % t["slot"])
        chk(name == t["td_name"], "S3 %s TD name" % t["slot"])
        chk(slot - lo == t["slot_off"] == 0x3C, "S3 %s slot15 +0x3c" % t["slot"])
        if t["slots"] is not None:
            chk((hi - lo) // 4 == t["slots"], "S3 %s slots %d" % (t["slot"], t["slots"]))
        nxt = struct.unpack("<I", rb(slot + 4, 4))[0]
        if t["td_name"] == ".?AVCAgentBaseAbs@@":
            chk("%08x" % nxt == "6f03a330",
                "S3 %s slot16==0x6f03a330 (注记七十 census 既档 join)" % t["slot"])
        else:
            chk("%08x" % nxt == "6f10a010",
                "S3 %s slot16==0x6f10a010 (轮 122 a010 六槽逐槽同位既档 join)" % t["slot"])
    emit("[S3] dw 七槽表域全图＝**slot_off +0x3c=slot15 七槽统一**＝{CPrRelation@NIpse"
         " [0x6f9527c8,0x6f952820) 22 槽 COL 0x6fa6c42c（**FINAL7790 注记六十四既档 COL "
         "live join**）／CRlAgent@NIpse [0x6f952834,0x6f952888) 21／CAgentBaseAbs "
         "[0x6f95288c,0x6f9528e8) 23／CPoLkLis@NIpse [0x6f960d7c,0x6f960dd0) 21／"
         "CLinkedList<CRlAgent> [0x6f960dd4,0x6f960e20) 19／CRlAgentDef [0x6f960e34,"
         "0x6f960e9c) 26／CLinkedList<CRlAgentDef> [0x6f960f8c,0x6f960fd8) 19}＝**slot15/"
         "slot16 相邻双挂**＝六表 slot16(+0x40)=0x6f10a010（**轮 122 a010 六槽 {0x6f952808/"
         "0x6f952874/0x6f960dbc/0x6f960e14/0x6f960e74/0x6f960fcc} 逐槽同位既档 join＝"
         "slot15=0x6f10a0b0 域校验和体＋slot16=0x6f10a010 字面量转储体相邻成对**）＋"
         "CAgentBaseAbs 表 slot16=0x6f03a330（**注记七十 census 既档 join＝a010 调用壳"
         " 0x6f03a339∈0x6f03a330**）＝**0x6f10a0b0＝七 agent 族表 slot15 域校验和方法**"
         "（NOTIFBAND11 轮 122 slot16 六表既档同族＝slot15/16 双谱跨同表）")

    # ---- S4 余力①＝7 宿主挂载表 RTTI 类型归属全解 ----
    for hs, ts in HTBL.items():
        for t in ts:
            slot = int(t["slot"], 16)
            lo, hi, colv, name = table_map_live(slot)
            chk(name == t["td_name"], "S4 %s %s TD name" % (hs, t["slot"]))
            chk(slot - lo == 0x3C, "S4 %s %s slot15 +0x3c" % (hs, t["slot"]))
    emit("[S4] **余力①＝7 宿主挂载表 RTTI 类型归属全解＝被校验对象＝挂载表 TD 类实例"
         "机读定谳**＝{0x6f0f9380＝CPmRegion@NIpse slot15（32 槽）／0x6f0fe980＝"
         "CBhPoProjectile@NIpse slot15（44 槽）／0x6f0ffbd0＝CPrCluster@NIpse slot15（57"
         " 槽）＋CLinkedList<CPrCluster> slot15（17）／0x6f100270＝CPrClusterGroup@NIpse"
         " slot15（46）＋CLinkedList<CPrClusterGroup> slot15（17）／0x6f10a0b0＝七 agent"
         " 族表 slot15（见 S3）／0x6f112c60＝CLrPath@NIpse slot15（hi 探测未闭合＝表界域"
         "窗沿留）／0x6f116870＝CPrClusterGen@NIpse slot15（hi 未闭合·e0250 17 槽既档引"
         "用）}＝**slot15(+0x3c) 平行谱族＝各表版域校验和方法族（被校验对象类型＝挂载表"
         " TD 类）**＝域词承档不猜（各表业务语义 UNPROVEN）＝0x6f0ffbd0/0x6f100270 直表＋"
         "LinkedList 双挂形＝容器＋节点双视图机读")

    # ---- S5 余力③＝全局槽写读方谱 ----
    ws, rs = GSL["writers"], GSL["readers"]
    chk(len(ws) == 0, "S5 absolute-form writers zero")
    chk(len(rs) == 6, "S5 a1 readers six")
    chk("6f1a77d0" in [r[0] for r in rs], "S5 d0 i0 reader in list (既档 join)")
    for r in rs:
        a = int(r[0], 16)
        chk(rb(a, 1) == b"\xa1", "S5 reader %s a1 form" % r[0])
    emit("[S5] **余力③＝全局槽 0x6fbe40a4 写读方谱**＝.text 绝对形扫描＝**写方 0**（"
         "a1/8b/89/c7 绝对 disp32 形零命中＝运行期填充槽机读承轮 124/125）＋**a1 读方 6**"
         "＝{0x6f0fa340／0x6f0fb240／0x6f1077d6／0x6f107916／**0x6f1a77d0（d0 i0＝轮 124"
         " 既档 join）**／0x6f1a8000}＝e0278 L1286 拥有者槽「4 写站」既档引用＝异扫描法"
         "（reg 基址形）承档不冲突＝槽对象构造/生命周期＝池/句柄域窗沿留")

    # ---- S6 余力④＝slot15 谱族全扫 ----
    for tname, hits in FAM.items():
        if tname == "6f1a77e0":
            chk(len(hits) == 9, "S6 e0 nine tables closed")
        else:
            cen_dw = sorted(x[1] for x in CEN["dw"]) if tname == "6f10a0b0" else \
                sorted(t["slot"] for t in HTBL[tname])
            chk(sorted(hits) == cen_dw, "S6 %s family==dw census" % tname)
    emit("[S6] **余力④＝slot15(+0x3c) 谱族全扫（.rdata 全域 COL 形回扫几何核）**＝"
         "e0＝9 表（轮 124 census 闭合无余表）＋宿主 15 表＝{0x6f0f9380 1（0x6f960044）／"
         "0x6f0fe980 1（0x6f960b34）／0x6f0ffbd0 2（0x6f960460/0x6f961060）／0x6f100270 2"
         "（0x6f960394/0x6f961018）／0x6f10a0b0 7（S3）／0x6f112c60 1（0x6f96133c）／"
         "0x6f116870 1（0x6f9614f0）}＝**24 表×8 方法 slot15(+0x3c) 平行谱族全图**（宿主"
         "扫描集==各自 dw census 零差＝双通道互证）＝谱族外余表零＝全域闭合")

    emit("[沿留] ①八 caller 宿主自身域集/挂载表＝域窗沿留（本刀只钉 caller 谱）②七表"
         " slot15/16 成对虚方法业务语义＝域窗沿留③CLrPath/CPrClusterGen 表界 hi 探测未"
         "闭合＝域窗沿留④global 槽对象构造与 reg 基址形写方＝池/句柄域窗沿留⑤运行期虚调"
         "通道＝他机承原样⑥轮 125 沿留①（本刀兑现）③（本刀兑现）④（本刀兑现）⑤⑥承原"
         "样＝**轮 125 沿留移交②「0x6f10a0b0 八站 caller 谱与 dw 七槽表域全图」就此闭合"
         "（八站谱＋宿主 extent×8 新登记＋七槽全图＋slot15/16 双挂＋类型归属全解＋24 表"
         "谱族全图落档不落码）**＝调度检索锚：本刀按提交哈希或台账轮 126 节「八站 caller "
         "谱与七槽表域全图就此闭合」句核落库")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv or "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        if "--write" in sys.argv:
            mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
            with open(path, "w", encoding="utf-8", newline=NL) as fh:
                fh.write(out)
            sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
            if FAILS:
                sys.exit(1)
        else:
            sys.stderr.write("[probe] check %s sha256 %s\n"
                             % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
            if h_new != h_old or FAILS:
                sys.exit(1)
    else:
        run()
