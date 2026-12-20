# -*- coding: utf-8 -*-
# AUDIO-NOTIFMGR-EV 探针（audio 台账轮 117·probe_audio_notifmgr_ev.py）：e0291 轮 110/111
# 沿留移交②兑现＝0x6f109f90 own-body extent＋全 SEQ 24 条＋census 三通道＋机械解
# ＋0x6f109 系兄弟体邻域带 extent 级 11 体＋vt 槽归容（CPrRelation@NIpse slot4·e0250e 既档 join）
# ＝S0 基线＋轮 99..114 PIN 链 import（probe_audio_neigh7_ev←2d30←23b0←fwdpad←notifchain←…）
# ＝S1 own extent PIN 82B/24 ret_cc14 pre_cc7＋轮 110 CALLEES['6f109f90'] live join
#   ＋0x6f0f23b0 body sha live join＋head8 558bec568bf1814e 与 0x6f0f2420 同族 join
# ＝S2 24 条 SEQ＋bit24 旗写（+0x4c）＋位门孪生双调（0x6f10afe0/0x6f10af80 无门直呼形·
#   注记六十 join）＋{+0x1c,+0x20} 双域节点 bit16 取消旗＋清零（wsim_ev13 S8 join）＋
#   push [ebp+8]→0x6f1a7790 终收（extent 登记不展开）
# ＝S3 census 三通道 E8=4/E9=7/dw=1＋jcc/rel 第二通道零＋四 E8 站窗
#   （0x6f0f2409 轮 110 STATIONS 逐位 join＋0x6f0f2476∈0x6f0f2420＝双宿主共享终收新事实）
# ＝S4 vt 槽归容＝0x6f9527d8∈[0x6f9527c8,0x6f952814) 19 槽 slot4(+0x10)·COL 0x6fa6c42c sig0
#   TD 0x6fb7ad88 .?AVCPrRelation@NIpse@@（e0250e 既档逐点 join·带内 7 槽计数 join）
# ＝S5 邻域带 extent 11 体（back 8＋fwd 3）＋0x6f109ef0 三 join（wsim S8 容器 or 站
#   0x6f109efa＋注记六十 E8 站 0x6f109f11/E9 站 0x6f109f22）＋0x6f109f60＝NOTIF9 轮 115/116
#   面·extent 级零逐句零消费
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-notifmgr-ev-r117/（recon.py→facts.json→gen_probe.py 自 Game.dll
#   机械读数注入零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_neigh7_ev as P114  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-notifmgr-ev.txt")
NL = chr(10)

R96 = P114.R96
rb = R96.rb
P110 = P114.P111.P110

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def masked(start, size, seq):
    raw = bytearray(rb(start, size))
    for a, h, m, o in seq:
        off = a - start
        bs = bytes.fromhex(h)
        if m in ("call", "jmp") and h[:2] in ("e8", "e9") and len(bs) == 5:
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6F000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return hashlib.sha256(bytes(raw)).hexdigest()


B = 0x6F109F90
BODY = {'start': '6f109f90', 'iend': '6f109fe2', 'size': 82, 'count': 24, 'kind': 'ret_cc14', 'pre_cc': 7, 'sha256': 'b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac', 'head8': '558bec568bf1814e', 'tail6': '005e5dc20400', 'seq': [[1863360400, '55', 'push', 'ebp'], [1863360401, '8bec', 'mov', 'ebp, esp'], [1863360403, '56', 'push', 'esi'], [1863360404, '8bf1', 'mov', 'esi, ecx'], [1863360406, '814e4c00000001', 'or', 'dword ptr [esi + 0x4c], 0x1000000'], [1863360413, 'e83e100000', 'call', '0x6f10afe0'], [1863360418, '8bce', 'mov', 'ecx, esi'], [1863360420, 'e8d70f0000', 'call', '0x6f10af80'], [1863360425, '8b461c', 'mov', 'eax, dword ptr [esi + 0x1c]'], [1863360428, '85c0', 'test', 'eax, eax'], [1863360430, '740e', 'je', '0x6f109fbe'], [1863360432, '81481000000100', 'or', 'dword ptr [eax + 0x10], 0x10000'], [1863360439, 'c7461c00000000', 'mov', 'dword ptr [esi + 0x1c], 0'], [1863360446, '8b4620', 'mov', 'eax, dword ptr [esi + 0x20]'], [1863360449, '85c0', 'test', 'eax, eax'], [1863360451, '740e', 'je', '0x6f109fd3'], [1863360453, '81481000000100', 'or', 'dword ptr [eax + 0x10], 0x10000'], [1863360460, 'c7462000000000', 'mov', 'dword ptr [esi + 0x20], 0'], [1863360467, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863360470, '8bce', 'mov', 'ecx, esi'], [1863360472, 'e8b3d70900', 'call', '0x6f1a7790'], [1863360477, '5e', 'pop', 'esi'], [1863360478, '5d', 'pop', 'ebp'], [1863360479, 'c20400', 'ret', '4']], 'post_cc': 14, 'next_start': '6f109ff0', 'next_head8': '8d4134c3cccccccc', 'masked_sha256': '1a2023b4c346343404c7f1407cfa3c186bd387a1534ce6643b035272ec5a5184', 'pushes': [['6f109f90', 'ebp'], ['6f109f93', 'esi'], ['6f109fd3', 'dword ptr [ebp + 8]']], 'anchors': [['6f109f9d', 'e83e100000', 'call', '0x6f10afe0'], ['6f109fa4', 'e8d70f0000', 'call', '0x6f10af80'], ['6f109fae', '740e', 'je', '0x6f109fbe'], ['6f109fc3', '740e', 'je', '0x6f109fd3'], ['6f109fd8', 'e8b3d70900', 'call', '0x6f1a7790']]}
SEQPIN = [[1863360400, '55', 'push', 'ebp'], [1863360401, '8bec', 'mov', 'ebp, esp'], [1863360403, '56', 'push', 'esi'], [1863360404, '8bf1', 'mov', 'esi, ecx'], [1863360406, '814e4c00000001', 'or', 'dword ptr [esi + 0x4c], 0x1000000'], [1863360413, 'e83e100000', 'call', '0x6f10afe0'], [1863360418, '8bce', 'mov', 'ecx, esi'], [1863360420, 'e8d70f0000', 'call', '0x6f10af80'], [1863360425, '8b461c', 'mov', 'eax, dword ptr [esi + 0x1c]'], [1863360428, '85c0', 'test', 'eax, eax'], [1863360430, '740e', 'je', '0x6f109fbe'], [1863360432, '81481000000100', 'or', 'dword ptr [eax + 0x10], 0x10000'], [1863360439, 'c7461c00000000', 'mov', 'dword ptr [esi + 0x1c], 0'], [1863360446, '8b4620', 'mov', 'eax, dword ptr [esi + 0x20]'], [1863360449, '85c0', 'test', 'eax, eax'], [1863360451, '740e', 'je', '0x6f109fd3'], [1863360453, '81481000000100', 'or', 'dword ptr [eax + 0x10], 0x10000'], [1863360460, 'c7462000000000', 'mov', 'dword ptr [esi + 0x20], 0'], [1863360467, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863360470, '8bce', 'mov', 'ecx, esi'], [1863360472, 'e8b3d70900', 'call', '0x6f1a7790'], [1863360477, '5e', 'pop', 'esi'], [1863360478, '5d', 'pop', 'ebp'], [1863360479, 'c20400', 'ret', '4']]
MASKED_PIN = "1a2023b4c346343404c7f1407cfa3c186bd387a1534ce6643b035272ec5a5184"
PUSHPIN = [['6f109f90', 'ebp'], ['6f109f93', 'esi'], ['6f109fd3', 'dword ptr [ebp + 8]']]
CEN = {'e8': ['6f0f2409', '6f0f2476', '6f10b594', '6f10d6d7'], 'e9': ['6f10b5a4', '6f10d154', '6f10d164', '6f10dab4', '6f10dac4', '6f10dad4', '6f11dcd4'], 'dw': [['.rdata', '6f9527d8']]}
E8ST = [{'site': '6f0f2409', 'bytes': 'e8827b0100', 'before': '00c7465400000000', 'after': '5e5dc20400cccccc'}, {'site': '6f0f2476', 'bytes': 'e8157b0100', 'before': '38f4ffff75088bce', 'after': '5e5dc20400558bec'}, {'site': '6f10b594', 'bytes': 'e8f7e9ffff', 'before': '4e4c000000018bce', 'after': '5e5dc20400cccc55'}, {'site': '6f10d6d7', 'bytes': 'e8b4c8ffff', 'before': '010000ff75088bce', 'after': '5e5dc20400cccccc'}]
VT = {'site': '6f9527d8', 'seg': ['6f9527c8', '6f952814'], 'slot_off': 16, 'slot_idx': 4, 'col': '6fa6c42c', 'td': '6fb7ad88', 'td_name': '.?AVCPrRelation@NIpse@@', 'bh': ['6f108000', '6f120800'], 'band_hits': 7}
SLOTS19 = [['6f9527c8', '6f03a930'], ['6f9527cc', '6f03a510'], ['6f9527d0', '6f03a060'], ['6f9527d4', '6f109f60'], ['6f9527d8', '6f109f90'], ['6f9527dc', '6f03a750'], ['6f9527e0', '6f03a830'], ['6f9527e4', '6f03a970'], ['6f9527e8', '6f03a450'], ['6f9527ec', '6f10a610'], ['6f9527f0', '6f10a480'], ['6f9527f4', '6f03a4c0'], ['6f9527f8', '6f03a8c0'], ['6f9527fc', '6f03a490'], ['6f952800', '6f03a8a0'], ['6f952804', '6f10a0b0'], ['6f952808', '6f10a010'], ['6f95280c', '6f03a850'], ['6f952810', '6f10ac50']]
BANDB = [{'start': '6f109f60', 'iend': '6f109f89', 'size': 41, 'count': 13, 'kind': 'ret_cc7', 'pre_cc': 6, 'tail6': '005e5dc20400'}, {'start': '6f109f50', 'iend': '6f109f5a', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 6, 'tail6': 'e81283e001c3'}, {'start': '6f109f40', 'iend': '6f109f4a', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 6, 'tail6': 'e81183e001c3'}, {'start': '6f109f30', 'iend': '6f109f3a', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 7, 'tail6': 'e81483e001c3'}, {'start': '6f109ef0', 'iend': '6f109f29', 'size': 57, 'count': 17, 'kind': 'ret_cc7', 'pre_cc': 6, 'tail6': '591000005ec3'}, {'start': '6f109ee0', 'iend': '6f109eea', 'size': 10, 'count': 4, 'kind': 'ret_cc6', 'pre_cc': 4, 'tail6': 'e81383e001c3'}, {'start': '6f109ed0', 'iend': '6f109edc', 'size': 12, 'count': 5, 'kind': 'ret_cc4', 'pre_cc': 15, 'tail6': 'e865ffffffc3'}, {'start': '6f109e9e', 'iend': '6f109ec1', 'size': 35, 'count': 15, 'kind': 'ret_cc15', 'pre_cc': 1, 'tail6': '8be55dc20800'}]
BANDBX = {'6f109f60': {'anchors': [['6f109f69', 'e882d70900', 'call', '0x6f1a76f0']]}, '6f109ef0': {'anchors': [['6f109f11', 'e8ca100000', 'call', '0x6f10afe0'], ['6f109f22', 'e959100000', 'jmp', '0x6f10af80']], 'bit16': [['6f109efa', 'dword ptr [eax + 0x10], 0x10000']]}, '6f109ed0': {'anchors': [['6f109ed6', 'e865ffffff', 'call', '0x6f109e40']]}, '6f109e9e': {'anchors': [['6f109ea7', 'e8b40b0000', 'call', '0x6f10aa60']]}}
BANDF = [{'start': '6f109ff0', 'iend': '6f109ff4', 'size': 4, 'count': 2, 'kind': 'ret_cc12', 'pre_cc': 14, 'post_cc': 12, 'next_start': '6f10a000'}, {'start': '6f10a000', 'iend': '6f10a00b', 'size': 11, 'count': 3, 'kind': 'ret_cc5', 'pre_cc': 12, 'post_cc': 5, 'next_start': '6f10a010'}, {'start': '6f10a010', 'iend': '6f10a0ac', 'size': 156, 'count': 53, 'kind': 'ret_cc4', 'pre_cc': 5, 'post_cc': 4, 'next_start': '6f10a0b0'}]
FIN7790 = {'start': '6f1a7790', 'iend': '6f1a77c1', 'size': 49, 'count': 16, 'kind': 'ret_cc15', 'pre_cc': 7, 'sha256': '4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae', 'tail6': '50045ec20400'}
FIN76F0 = {'start': '6f1a76f0', 'iend': '6f1a7789', 'size': 153, 'count': 63, 'kind': 'ret_cc7', 'pre_cc': 6, 'sha256': '01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4', 'tail6': '185e5dc20400'}
CONTAIN2420 = {'start': '6f0f2420', 'iend': '6f0f2480', 'size': 96, 'count': 31, 'kind': 'ret_seamless_prologue'}
TL = struct


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..114 PIN 链"
         " import（probe_audio_neigh7_ev←2d30←23b0←fwdpad←notifchain←shorttag←poolget←"
         "pooldeep←…）复用零手抄")

    # ---- S1 own extent PIN＋轮 110 live join ----
    f = R96.body_facts(B)
    chk((("%08x" % f["start"]), ("%08x" % f["iend"]), f["iend"] - f["start"],
         len(f["seq"]), f["kind"], f["pre_cc"]) ==
        (BODY["start"], BODY["iend"], BODY["size"], BODY["count"], BODY["kind"],
         BODY["pre_cc"]), "S1 extent PIN")
    chk(f["sha256"] == BODY["sha256"], "S1 body sha")
    rb110 = P110.CALLEES["6f109f90"]
    chk((f["iend"] - f["start"], len(f["seq"]), f["kind"]) ==
        (rb110["size"], rb110["count"], rb110["kind"]), "S1 round-110 CALLEES live join")
    chk(rb110["rets"][-1] == [("%08x" % f["seq"][-1][0])] + [f["seq"][-1][1], f["seq"][-1][2],
        f["seq"][-1][3]], "S1 round-110 ret row live join")
    f23b0 = R96.body_facts(0x6F0F23B0)
    chk(f23b0["sha256"] == P110.SHA_PIN, "S1 0x6f0f23b0 body sha live join")
    chk(rb(B, 8).hex() == BODY["head8"] == P110.NEXT_PIN["first8"],
        "S1 head8 family join (==0x6f0f2420 prologue 8B)")
    pre = BODY["pre_cc"]
    chk(rb(B - pre, pre) == bytes([0xCC]) * pre, "S1 pre-wall cc")
    chk(rb(f["iend"], BODY["post_cc"]) == bytes([0xCC]) * BODY["post_cc"], "S1 post-wall cc")
    emit("[S1] 0x6f109f90 own-body extent PIN＝[0x6f109f90,0x6f109fe2) 82B/24 ret_cc14"
         " pre_cc7 post_cc14 sha " + BODY["sha256"] +
         "＝轮 110 CALLEES['6f109f90']（82B/24 ret_cc14·ret 4@0x6f109fdf）live join"
         "＝预壁 cc7（前体 0x6f109f60 尾·S5）／后壁 cc14→次体 0x6f109ff0（S5）＝head8"
         " 558bec568bf1814e＝0x6f0f2420 同 8B 序言族（轮 110 NEXT_PIN first8 live join）")

    # ---- S2 24 条 SEQ＋机械解 ----
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(f["seq"])}
    got_seq = [[a, h, m, o] for a, h, m, o in f["seq"]]
    chk(got_seq == SEQPIN, "S2 seq rows equality (%d)" % len(got_seq))
    chk(len(f["seq"]) == 24, "S2 count 24")
    chk(idx[4] == ("or", "dword ptr [esi + 0x4c], 0x1000000"), "S2 i4 flag bit24 @+0x4c")
    chk(idx[5] == ("call", "0x6f10afe0"), "S2 i5 call bit15 gate body")
    chk(idx[7] == ("call", "0x6f10af80"), "S2 i7 call bit14 gate body")
    chk(idx[11] == ("or", "dword ptr [eax + 0x10], 0x10000"), "S2 i11 bit16 writer A")
    chk(idx[12] == ("mov", "dword ptr [esi + 0x1c], 0"), "S2 i12 zero +0x1c")
    chk(idx[16] == ("or", "dword ptr [eax + 0x10], 0x10000"), "S2 i16 bit16 writer B")
    chk(idx[17] == ("mov", "dword ptr [esi + 0x20], 0"), "S2 i17 zero +0x20")
    chk(idx[18] == ("push", "dword ptr [ebp + 8]"), "S2 i18 push arg")
    chk(idx[20] == ("call", "0x6f1a7790"), "S2 i20 call finalizer")
    chk(idx[23] == ("ret", "4"), "S2 i23 ret 4")
    chk(masked(B, BODY["size"], f["seq"]) == MASKED_PIN, "S2 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in f["seq"] if m == "push"]
    chk(got_pushes == PUSHPIN, "S2 push order")
    chk(rb(f["iend"] - 6, 6).hex() == BODY["tail6"], "S2 tail 6B")
    emit("[S2] 0x6f109f90 全 24 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f["seq"])))
    emit("[S2b] 机械解＝签名 thiscall 单栈参 (ecx=this→esi,[ebp+8]=栈参)·ret 4＝经典帧"
         " push ebp/mov ebp,esp/push esi/mov esi,ecx＝i4 or dword [esi+0x4c],0x1000000＝"
         "**旗 bit24 写站**（与 0x6f0f23b0 i5/0x6f0f2420 i4 同形同域＋0x4c·域写方语义"
         " UNPROVEN＝注册域窗沿留）＝i5 call 0x6f10afe0（位门体 bit15·站 0x6f109f9d）→"
         "i6/i7 mov ecx,esi·call 0x6f10af80（位门体 bit14·站 0x6f109fa4）＝**位门孪生"
         " callee 无门直呼形**（对照 0x6f0f2d90 有域门形·门在 callee 体内 test [esi+0x4c]"
         " 位面·ecx=this 直传＝机读形）＝i8–i12 {+0x1c} 域非零门→**节点 [eax+0x10] bit16"
         " 取消旗写站 A（wsim_ev13 S8 join）**→域清零＝i13–i17 {+0x20} 域同形→bit16 写站 B"
         "→清零＝**双域 {+0x1c,+0x20} 节点取消旗＋清零对**＝i18 push [ebp+8]（栈参转发·与"
         " 0x6f0f23b0 i20 同形）→i19/i20 mov ecx,esi·call 0x6f1a7790（终收 callee·extent"
         " S6 登记不展开）＝i21–i23 pop esi/pop ebp/ret 4＝体内 jcc 仅两条域内前跳（je）"
         "＝零 jmp 出体")
    emit("[S2m] masked sha " + MASKED_PIN + "＝push 序 " + repr(PUSHPIN))

    # ---- S3 census 三通道＋站窗 ----
    e8, e9, dw = R96.callers_of(B)
    e8h = sorted("%08x" % x for x in e8)
    e9h = sorted("%08x" % x for x in e9)
    dwh = sorted([nm, "%08x" % va] for nm, va in dw)
    chk(e8h == sorted(CEN["e8"]), "S3 e8 four stations (%d)" % len(e8h))
    chk(e9h == sorted(CEN["e9"]), "S3 e9 seven stations (%d)" % len(e9h))
    chk(dwh == CEN["dw"], "S3 dw one rdata slot")
    j2 = P114.jcc_rel_inbound(B)
    chk(len(j2) == 0, "S3 jcc/rel second channel zero")
    for st in E8ST:
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        chk(rb(a, n).hex() == st["bytes"], "S3 station %s bytes" % st["site"])
        chk(rb(a - 8, 8).hex() == st["before"] and rb(a + n, 8).hex() == st["after"],
            "S3 station %s window" % st["site"])
    r110 = [s for s in P110.STATIONS if s["site"] == "6f0f2409"][0]
    st0 = E8ST[0]
    chk(st0["site"] == r110["site"] and st0["bytes"] == r110["bytes"] and
        st0["before"] == r110["before"] and st0["after"] == r110["after"],
        "S3 round-110 station bitwise join")
    f2420 = R96.body_facts(0x6F0F2420)
    chk(("%08x" % f2420["start"], ("%08x" % f2420["iend"]), f2420["iend"] - f2420["start"],
         len(f2420["seq"]), f2420["kind"]) ==
        (CONTAIN2420["start"], CONTAIN2420["iend"], CONTAIN2420["size"],
         CONTAIN2420["count"], CONTAIN2420["kind"]), "S3 0x6f0f2420 extent live")
    chk(int(CONTAIN2420["start"], 16) <= int("6f0f2476", 16) < f2420["iend"],
        "S3 station 0x6f0f2476 within 0x6f0f2420")
    emit("[S3] census 三通道＝**E8=4 {0x6f0f2409∈0x6f0f23b0（轮 110 STATIONS 逐位 live join）"
         "／0x6f0f2476∈0x6f0f2420（站窗 after 头 558bec＝次体 0x6f0f2480 后壁）／0x6f10b594／"
         "0x6f10d6d7}／E9=7 {0x6f10b5a4/0x6f10d154/0x6f10d164/0x6f10dab4/0x6f10dac4/"
         "0x6f10dad4/0x6f11dcd4·尾跳通道}／dw=1 {0x6f9527d8∈.rdata（S4 vt 槽）}**＝"
         "jcc/rel 第二通道（0F 8x/7x/EB 全扫解码复核）恰 0＝双通道负证成立＝"
         "**0x6f0f23b0 与 0x6f0f2420 双宿主共享终收体新事实**（轮 110/111 各自 SEQ 未记此边"
         "·本窗 census 机读补钉）＝E8 0x6f10b594/0x6f10d6d7 与 E9 七站＝0x6f10b/0x6f10d/"
         "0x6f11d 域上游（宿主归容域窗沿留·登记不展开）")
    emit("[S3b] 四 E8 站窗＝" + "／".join(
        "%s %s before{%s} after{%s}" % (st["site"], st["bytes"], st["before"], st["after"])
        for st in E8ST))

    # ---- S4 vt 槽归容 ----
    site = int(VT["site"], 16)
    lo, hi = int(VT["seg"][0], 16), int(VT["seg"][1], 16)
    chk(lo <= site < hi and (site - lo) == VT["slot_off"] == 0x10, "S4 slot4 offset")
    chk(struct.unpack("<I", rb(site, 4))[0] == B, "S4 slot value==body")
    slots_live = []
    va = lo
    while va < hi:
        v = struct.unpack("<I", rb(va, 4))[0]
        slots_live.append(["%08x" % va, "%08x" % v, va - lo])
        va += 4
    chk([[s[0], s[1]] for s in slots_live] == [[s[0], s[1]] for s in SLOTS19],
        "S4 19-slot readback equality")
    col0 = struct.unpack("<I", rb(lo - 4, 4))[0]
    chk("%08x" % col0 == VT["col"], "S4 COL pointer live")
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(col0, 20))
    chk(sig == 0 and "%08x" % ptd == VT["td"], "S4 COL walk live")
    td_name = rb(ptd + 8, 96).split(b"\x00")[0].decode("ascii", "replace")
    chk(td_name == VT["td_name"] == ".?AVCPrRelation@NIpse@@", "S4 TD name join")
    band_hits = sum(1 for s in SLOTS19
                    if int(VT["bh"][0], 16) <= int(s[1], 16) < int(VT["bh"][1], 16))
    chk(band_hits == VT["band_hits"] == 7, "S4 in-band slot count join")
    emit("[S4] vt 槽归容＝**0x6f9527d8∈[0x6f9527c8,0x6f952814) 19 槽 slot4(+0x10)**＝"
         "COL 0x6fa6c42c（sig0/offset 0/cdOffset 0）→TD 0x6fb7ad88 ＝**.?AVCPrRelation@"
         "NIpse@@**＝e0250e 既档段描述逐点 join（段界/槽数/COL/TD/名串全等·零重证）＝"
         "**带内 7 槽 {slot3 0x6f109f60/slot4 0x6f109f90(本面)/+0x24 0x6f10a610/+0x28 "
         "0x6f10a480/+0x3c 0x6f10a0b0/+0x40 0x6f10a010/+0x48 0x6f10ac50} 计数 join（e0250e"
         "『落带内 7 槽』机读复钉）**＝dw 三通道恰 1＝**虚方法＋静态直调双通道共存**（对照"
         " 0x6f0f23b0 E8=0 纯虚调形·机读形差如实）＝运行期虚调分发通道未证（他机沿留）")
    emit("[S4b] 19 槽读回＝" + " ".join("%s→%s" % (s[0], s[1]) for s in SLOTS19))

    # ---- S5 邻域带 extent 级 ----
    for row in BANDB:
        st = int(row["start"], 16)
        g = R96.body_facts(st)
        chk(("%08x" % g["iend"], g["iend"] - st, len(g["seq"]), g["kind"], g["pre_cc"]) ==
            (row["iend"], row["size"], row["count"], row["kind"], row["pre_cc"]),
            "S5 band %s extent" % row["start"])
        chk(rb(g["iend"] - 6, 6).hex() == row["tail6"], "S5 band %s tail6" % row["start"])
        for anc in BANDBX.get(row["start"], {}).get("anchors", []):
            aa, hh, mm, oo = anc
            hit = [r for r in g["seq"] if r[0] == int(aa, 16) and r[1] == hh and
                   r[2] == mm and r[3] == oo]
            chk(len(hit) == 1, "S5 band %s anchor %s" % (row["start"], aa))
        for bw in BANDBX.get(row["start"], {}).get("bit16", []):
            hit = [r for r in g["seq"] if r[0] == int(bw[0], 16) and r[2] == "or" and
                   r[3] == bw[1]]
            chk(len(hit) == 1, "S5 band %s bit16 %s" % (row["start"], bw[0]))
    for row in BANDF:
        st = int(row["start"], 16)
        g = R96.body_facts(st)
        chk(("%08x" % g["iend"], g["iend"] - st, len(g["seq"]), g["kind"], g["pre_cc"]) ==
            (row["iend"], row["size"], row["count"], row["kind"], row["pre_cc"]),
            "S5 band fwd %s extent" % row["start"])
        pe = g["iend"]
        c2 = 0
        while rb(pe + c2, 1) == b"\xcc":
            c2 += 1
        chk(c2 == row["post_cc"] and ("%08x" % (pe + c2)) == row["next_start"],
            "S5 band fwd %s post/next" % row["start"])
    emit("[S5] 邻域带 extent 级 11 体（0x6f109 系兄弟体·不逐句）＝back 8 {0x6f109f60 41B/13"
         " ret_cc7（**＝NOTIF9 轮 115/116 面 0x6f109f60·本窗 extent 级零逐句零消费**·体内"
         " call 0x6f1a76f0 站 0x6f109f69）/0x6f109f50 10B/4/0x6f109f40 10B/4/0x6f109f30 "
         "10B/4 三 10B stub（尾 call+c3 形）/0x6f109ef0 57B/17（**三 join：wsim_ev13 S8 容器"
         " or bit16 站 0x6f109efa＋注记六十 E8 站 0x6f109f11→0x6f10afe0＋E9 站 0x6f109f22→"
         "0x6f10af80 live join**）/0x6f109ee0 10B/4/0x6f109ed0 12B/5（call 0x6f109e40 站 "
         "0x6f109ed6＝wsim S8 余站容器既档名 join）/0x6f109e9e 35B/15（call 0x6f10aa60 站 "
         "0x6f109ea7）}＝mine 0x6f109f90（pre_cc7 接 0x6f109f60 尾 cc7）＝fwd 3 {0x6f109ff0 "
         "4B/2 stub（post cc12）/0x6f10a000 11B/3（post cc5）/0x6f10a010 156B/53（8 站 call "
         "0x6f1a7bf0/0x6f1a7f0 池域族）}＝带界 cc 链闭合（pre/post 逐壁机读）＝带内双 join"
         " 落档不落码")

    # ---- S6 链谱 join＋终收 callee extent 登记 ----
    ffin = R96.body_facts(0x6F1A7790)
    chk(("%08x" % ffin["start"], ("%08x" % ffin["iend"]), ffin["iend"] - ffin["start"],
         len(ffin["seq"]), ffin["kind"], ffin["pre_cc"]) ==
        (FIN7790["start"], FIN7790["iend"], FIN7790["size"], FIN7790["count"],
         FIN7790["kind"], FIN7790["pre_cc"]), "S6 finalizer 0x6f1a7790 extent")
    chk(ffin["sha256"] == FIN7790["sha256"], "S6 finalizer sha")
    f76 = R96.body_facts(0x6F1A76F0)
    chk(("%08x" % f76["start"], ("%08x" % f76["iend"]), f76["iend"] - f76["start"],
         len(f76["seq"]), f76["kind"], f76["pre_cc"]) ==
        (FIN76F0["start"], FIN76F0["iend"], FIN76F0["size"], FIN76F0["count"],
         FIN76F0["kind"], FIN76F0["pre_cc"]), "S6 sibling callee 0x6f1a76f0 extent")
    chk(f76["sha256"] == FIN76F0["sha256"], "S6 sibling callee sha")
    ca = P114.CALLEES["6f10afe0"]
    cb = P114.CALLEES["6f10af80"]
    chk("6f109f9d" in ca["e8"] and "6f109f11" in ca["e8"], "S6 bit15 gate e8 membership join")
    chk("6f109fa4" in cb["e8"] and "6f109f22" in cb["e9"], "S6 bit14 gate station membership join")
    fa = R96.body_facts(0x6F10AFE0)
    fb = R96.body_facts(0x6F10AF80)
    chk((fa["iend"] - fa["start"], len(fa["seq"]), fa["kind"]) ==
        (ca["size"], ca["count"], ca["kind"]), "S6 bit15 gate extent live join")
    chk((fb["iend"] - fb["start"], len(fb["seq"]), fb["kind"]) ==
        (cb["size"], cb["count"], cb["kind"]), "S6 bit14 gate extent live join")
    emit("[S6] 链谱 join＝**0x6f0f23b0（轮 110 sha live join）i26 与 0x6f0f2420（轮 111"
         " ④体）尾站双宿主→0x6f109f90 共享终收体**（两站窗 after 尾同族 5e5dc20400＝各自"
         " ret 4 收尾·机读）＝0x6f109f90 i5/i7 位门孪生 callee {0x6f10afe0/0x6f10af80}＝"
         "注记六十 extent live join＋站窗成员 join（0x6f109f9d/0x6f109fa4∈本面体·"
         "0x6f109f11/0x6f109f22∈带体 0x6f109ef0）＝**带内 0x6f109 系三体共享位门对（本面"
         " 无门直呼形／0x6f109ef0 尾跳形·机读形差如实）**＝终收 callee extent 登记＝"
         "0x6f1a7790 [0x6f1a7790,0x6f1a77c1) 49B/16 ret_cc15 pre_cc7 sha " +
         FIN7790["sha256"] + "（登记不展开）＋0x6f1a76f0 [0x6f1a76f0,0x6f1a7789) 153B/63"
         " ret_cc7 pre_cc6 sha " + FIN76F0["sha256"] + "（0x6f109f60 体内 callee·登记不"
         "展开）＝0x6f1a7 池/句柄域（轮 105/106 既档域）＝**轮 110/111 沿留移交②就此闭合"
         "（24 条 SEQ＋census 三通道＋vt 槽归容＋邻域带 11 体 extent＋双宿主共享终收定谳"
         "落档不落码）**")

    emit("[沿留] ①+0x4c bit24 与节点 [t+0x10] bit16 域词语义＝注册域窗沿留（本窗只钉写站"
         "机读形）②终收 callee 0x6f1a7790/0x6f1a76f0 own-body 逐句（extent 本窗已钉·登记"
         "不展开）③E8 上游 0x6f10b594/0x6f10d6d7 与 E9 七站宿主归容域窗（0x6f10b/0x6f10d/"
         "0x6f11d 域·另刀）④CPrRelation@NIpse vt 0x6f9527c8 表形域窗（19 槽全表归属/slot"
         " 语义/类域＝另刀·slot3 0x6f109f60 归 NOTIF9 面承原样）⑤带内余体 own-body 逐句"
         "（0x6f109ef0 57B/17·0x6f109e9e 35B/15·0x6f10a010 156B/53·0x6f109e40 extent 未钉"
         "＝wsim S8 容器既档）＝按需域窗⑥运行期虚调/直调双通道分发＝他机承原样⑦NOTIF9 轮"
         " 115/116 ⑨面五体承原样（0x6f109f60 本窗仅 extent 级）⑧轮 111 清单③⑦⑩⑪承原样"
         "＝**调度检索锚：本刀按提交哈希或台账轮 117 节「0x6f109f90 own-body 就此闭合」句"
         "核落库**")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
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
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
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
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
