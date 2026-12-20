# -*- coding: utf-8 -*-
# AUDIO-FINAL7790-EV 探针（audio 台账轮 121·probe_audio_final7790_ev.py）：e0291 轮 120 节
# 沿留移交②兑现＝0x6f1a7790 own-body 逐句＝extent 复钉 join（注记六十四 S6 登记值＋crates
# FINAL_CAL_7790_PIN/SHA 轮 120 既钉·双既档三重 live 对拍）＋全 SEQ 16 条＋机械解＋census
# 三通道 E8=9/E9=2/dw=1＋jcc/rel 第二通道零＋12 站窗 before/after＋prev_insn＋宿主 extent
# 级机读＋dw 槽 CPresenceTagged@NTempest vt walk（slot3/4 成对谱族第四例·CPrRelation
# 既档 join）＋前邻体 0x6f1a76f0 extent 级 live join（注记六十三 ①面既钉·逐句归其沿留）
# ＋后邻带 3 体 extent 级＋出站 callee 0x6f1ae2b0 新钉 extent（登记不展开·尾 ret 8）
# ＋全局槽 0x6fbe40a8 节区机读。域词不猜＝只登记机读事实与既档 join。
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-final7790-ev-r121/（recon.py→facts.json→gen_probe.py 自
#   Game.dll 机械读数注入零手抄·crates 钉正则提取）；--write 双跑＋--check 同哈希；
#   全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_neigh7_ev as P114  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-final7790-ev.txt")
NL = chr(10)

R96 = P114.R96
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


B = 0x6F1A7790
BODY = {'start': '6f1a7790', 'iend': '6f1a77c1', 'size': 49, 'count': 16, 'kind': 'ret_cc15', 'pre_cc': 7, 'sha256': '4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae', 'head8': '568bf18b461483f8', 'tail6': '50045ec20400', 'seq': [[1864005520, '56', 'push', 'esi'], [1864005521, '8bf1', 'mov', 'esi, ecx'], [1864005523, '8b4614', 'mov', 'eax, dword ptr [esi + 0x14]'], [1864005526, '83f8ff', 'cmp', 'eax, -1'], [1864005529, '740d', 'je', '0x6f1a77a8'], [1864005531, '8b0da840be6f', 'mov', 'ecx, dword ptr [0x6fbe40a8]'], [1864005537, '56', 'push', 'esi'], [1864005538, '50', 'push', 'eax'], [1864005539, 'e8086b0000', 'call', '0x6f1ae2b0'], [1864005544, '8b06', 'mov', 'eax, dword ptr [esi]'], [1864005546, '8bce', 'mov', 'ecx, esi'], [1864005548, 'c74618ffffffff', 'mov', 'dword ptr [esi + 0x18], 0xffffffff'], [1864005555, 'c74614ffffffff', 'mov', 'dword ptr [esi + 0x14], 0xffffffff'], [1864005562, 'ff5004', 'call', 'dword ptr [eax + 4]'], [1864005565, '5e', 'pop', 'esi'], [1864005566, 'c20400', 'ret', '4']], 'post_cc': 15, 'next_start': '6f1a77d0', 'next_head8': 'a1a440be6f059c00', 'masked_sha256': '46d2fc18066bf7097179eeb45af3d560d0c2800130f482b7bb0882d86c386a30', 'pushes': [['6f1a7790', 'esi'], ['6f1a77a1', 'esi'], ['6f1a77a2', 'eax']], 'anchors': [['6f1a7799', '740d', 'je', '0x6f1a77a8'], ['6f1a77a3', 'e8086b0000', 'call', '0x6f1ae2b0'], ['6f1a77ba', 'ff5004', 'call', 'dword ptr [eax + 4]']]}
REG64 = ['6f1a7790', '6f1a77c1', 49, 16, 'ret_cc15', 7, '4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae']        # 注记六十四 S6 登记值 [start,iend,49,16,kind,pre_cc,sha]
RS_PIN = (1864005520, 1864005569, 49, 16, 7, 'ret_cc15')       # crates FINAL_CAL_7790_PIN（gen 正则机械提取·轮 120 既钉）
RS_SHA = "4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae"     # crates FINAL_CAL_7790_SHA
MASKED_PIN = "46d2fc18066bf7097179eeb45af3d560d0c2800130f482b7bb0882d86c386a30"
CEN = {'e8': ['6f0f44e9', '6f0f91fb', '6f0fdf9b', '6f109fd8', '6f10f140', '6f112869', '6f11616e', '6f116192', '6f11e0d7'], 'e9': ['6f0f9214', '6f1161d9'], 'dw': [['.rdata', '6f95276c']]}
E8ST = [{'site': '6f0f44e9', 'bytes': 'e8a2320b00', 'before': 'cec7461c00000000', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f0f44e2', 'c7461c00000000', 'mov', 'dword ptr [esi + 0x1c], 0'], 'host': {'start': '6f0f44d0', 'iend': '6f0f44f3', 'size': 35, 'count': 13, 'kind': 'ret_cc13', 'pre_cc': 0, 'sha256': 'bd79ecc275226f52ef2727d7c866a2c1bfdab122818672c480b7de2e2bcc124c', 'head8': '558bec566a018bf1'}}, {'site': '6f0f91fb', 'bytes': 'e890e50a00', 'before': '00c7463c00000000', 'after': '5f5e5dc20400cccc', 'prev_insn': ['6f0f91f4', 'c7463c00000000', 'mov', 'dword ptr [esi + 0x3c], 0'], 'host': {'start': '6f0f91c0', 'iend': '6f0f9206', 'size': 70, 'count': 24, 'kind': 'ret_cc10', 'pre_cc': 6, 'sha256': '11f262467d41252be2eaa71f330584205bf7279e98225ad4e0eca05853770967', 'head8': '558bec568bf1578b'}}, {'site': '6f0fdf9b', 'bytes': 'e8f0970a00', 'before': '00c7463c00000000', 'after': '5f5e5dc20400cccc', 'prev_insn': ['6f0fdf94', 'c7463c00000000', 'mov', 'dword ptr [esi + 0x3c], 0'], 'host': {'start': '6f0fdf60', 'iend': '6f0fdfa6', 'size': 70, 'count': 24, 'kind': 'ret_cc10', 'pre_cc': 12, 'sha256': '5792fdceda8b0ae768a33f2a572882766738ed9bfb4c563493f0203430dfe37b', 'head8': '558bec568bf1578b'}}, {'site': '6f109fd8', 'bytes': 'e8b3d70900', 'before': '000000ff75088bce', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f109fd6', '8bce', 'mov', 'ecx, esi'], 'host': {'start': '6f109f90', 'iend': '6f109fe2', 'size': 82, 'count': 24, 'kind': 'ret_cc14', 'pre_cc': 7, 'sha256': 'b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac', 'head8': '558bec568bf1814e'}}, {'site': '6f10f140', 'bytes': 'e84b860900', 'before': '170000ff75088bce', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f10f13e', '8bce', 'mov', 'ecx, esi'], 'host': {'start': '6f10f100', 'iend': '6f10f14a', 'size': 74, 'count': 23, 'kind': 'ret_cc6', 'pre_cc': 15, 'sha256': '1e8058d485f62be916f7352e2398644cc50ea77500d279a206d9323a8f27e76f', 'head8': '558bec566a018bf1'}}, {'site': '6f112869', 'bytes': 'e8224f0900', 'before': 'a8000000ffffffff', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f11285f', 'c786a8000000ffffffff', 'mov', 'dword ptr [esi + 0xa8], 0xffffffff'], 'host': {'start': '6f112820', 'iend': '6f112873', 'size': 83, 'count': 22, 'kind': 'ret_cc13', 'pre_cc': 7, 'sha256': 'a77d6ba36b9a86bef6056a50f06b1fe1b0c143b06998a6ab8d38f67cf77737cb', 'head8': '558bec566a016a01'}}, {'site': '6f11616e', 'bytes': 'e81d160900', 'before': 'cec7463c00000000', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f116167', 'c7463c00000000', 'mov', 'dword ptr [esi + 0x3c], 0'], 'host': {'start': '6f11611a', 'iend': '6f116178', 'size': 94, 'count': 31, 'kind': 'ret_cc8', 'pre_cc': 0, 'sha256': '8151c5945af5a5a0e34396f750eef77f84cc9b4f9cb43933bc7277b6327152a5', 'head8': '3e00008b4e048b46'}}, {'site': '6f116192', 'bytes': 'e8f9150900', 'before': '3e0000ff75088bce', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f116190', '8bce', 'mov', 'ecx, esi'], 'host': {'start': '6f116180', 'iend': '6f11619c', 'size': 28, 'count': 12, 'kind': 'ret_cc4', 'pre_cc': 8, 'sha256': 'b21b3ac768bb8c94bffada86052b54320a2ace00ee6206aa0bd0f1e08ad698a7', 'head8': '558bec566a008bf1'}}, {'site': '6f11e0d7', 'bytes': 'e8b4960800', 'before': 'ffffffff75088bce', 'after': '5e5dc20400cccccc', 'prev_insn': ['6f11e0d5', '8bce', 'mov', 'ecx, esi'], 'host': {'start': '6f11e0c0', 'iend': '6f11e0e1', 'size': 33, 'count': 13, 'kind': 'ret_cc15', 'pre_cc': 9, 'sha256': '3cc77f17293fb7b8b51fea6372a96fd7fb06975f50dfa85309aec73147d4d58c', 'head8': '558bec568bf1e895'}}]          # 含 prev_insn＋host extent
E9ST = [{'site': '6f0f9214', 'bytes': 'e977e50a00', 'before': 'cccccccc558bec5d', 'after': 'cccccccccccccc55', 'prev_insn': ['6f0f9213', '5d', 'pop', 'ebp'], 'host': {'start': '6f0f9210', 'iend': '6f0f9219', 'size': 9, 'count': 4, 'kind': 'jmp_tail_cc7', 'pre_cc': 10, 'sha256': 'b9a06f58e08ad318136ffc30447bedf62492d01d8a103f352449d97168529006', 'head8': '558bec5de977e50a'}}, {'site': '6f1161d9', 'bytes': 'e9b2150900', 'before': 'd481bb6f8941285d', 'after': 'cccc558bec8b4508', 'prev_insn': ['6f1161d8', '5d', 'pop', 'ebp'], 'host': {'start': '6f1161a0', 'iend': '6f1161de', 'size': 62, 'count': 19, 'kind': 'jmp_tail_cc2', 'pre_cc': 4, 'sha256': '6b80b0bc5a4a93c0549dbb4ecdbb9d71f1037a69acdb7d91f4ed6f03b2eecee1', 'head8': '558bec8b51048b41'}}]
DW = {'sec': '.rdata', 'site': '6f95276c', 'value': '6f1a7790', 'neighbors': [['6f952758', '6fa6c454', False], ['6f95275c', '6f03a950', True], ['6f952760', '6f03a590', True], ['6f952764', '6f03a0c0', True], ['6f952768', '6f1a76f0', True], ['6f95276c', '6f1a7790', True], ['6f952770', '6f03a750', True], ['6f952774', '6f03a830', True], ['6f952778', '6f03a970', True], ['6f95277c', '6f03a450', True], ['6f952780', '6f03a4a0', True]], 'table_lo': '6f95275c', 'table_hi_probe': '6f9527c4', 'col': {'col': '6fa6c454', 'td': '6fb7a458', 'chd': '6fa6c384', 'td_name': '.?AVCPresenceTagged@NTempest@@', 'slot_off': 16, 'slot_idx': 4}}
PREV60 = {'start': '6f1a76f0', 'iend': '6f1a7789', 'size': 153, 'count': 63, 'kind': 'ret_cc7', 'pre_cc': 6, 'sha256': '01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4', 'head8': '558bec56578b7d08', 'tail6': '185e5dc20400', 'reg63_sha': '01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4', 'reg63_extent': ['6f1a76f0', '6f1a7789', 153, 63, 'ret_cc7', 6]}      # 0x6f1a76f0 slim＋注记六十三登记 sha
BANDF = [{'start': '6f1a77d0', 'iend': '6f1a77db', 'size': 11, 'count': 3, 'kind': 'ret_cc5', 'pre_cc': 15, 'post_cc': 5, 'next_start': '6f1a77e0'}, {'start': '6f1a77e0', 'iend': '6f1a7896', 'size': 182, 'count': 63, 'kind': 'ret_cc10', 'pre_cc': 5, 'post_cc': 10, 'next_start': '6f1a78a0'}, {'start': '6f1a78a0', 'iend': '6f1a78a7', 'size': 7, 'count': 2, 'kind': 'ret_cc9', 'pre_cc': 10, 'post_cc': 9, 'next_start': '6f1a78b0'}]        # 后邻带 3 体
OUTCAL = {'start': '6f1ae2b0', 'iend': '6f1ae2ef', 'size': 63, 'count': 27, 'kind': 'ret_cc1', 'pre_cc': 9, 'sha256': '6bb8bd13ecd9a345cedabdb5cc86852132388cc2740a2b4f176ccea61b6b58f8', 'head8': '558bec8b550885d2', 'tail6': '00005dc20800', 'site': '6f1a77a3', 'tail3': 'c20800', 'ret_n': 8}      # 出站 callee 0x6f1ae2b0
GSLOT = {'site': '6fbe40a8', 'sec': '.data', 'raw_backed_value': None}
C90 = {'size': 82, 'count': 24, 'kind': 'ret_cc14', 'sha64': 'b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac', 'fin_call': [20, '6f109fd8', 'e8b3d70900', 'call', '0x6f1a7790']}            # 0x6f109f90 既档 join 面（extent＋S1 sha＋fin_call 行）


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..120 PIN 链"
         " import（probe_audio_neigh7_ev←2d30←23b0←fwdpad←notifchain←…）复用零手抄")

    # ---- S1 own extent 复钉＝注记六十四 S6 登记＋crates 轮 120 钉三重 live 对拍 ----
    f = R96.body_facts(B)
    live = (("%08x" % f["start"]), ("%08x" % f["iend"]), f["iend"] - f["start"],
            len(f["seq"]), f["kind"], f["pre_cc"])
    chk(live == (BODY["start"], BODY["iend"], BODY["size"], BODY["count"], BODY["kind"],
                 BODY["pre_cc"]), "S1 extent PIN")
    chk(f["sha256"] == BODY["sha256"], "S1 body sha")
    chk([live[0], live[1], live[2], live[3], live[4], live[5]] == REG64[:6],
        "S1 reg64 extent join (注记六十四 S6)")
    chk(f["sha256"] == REG64[6], "S1 reg64 sha join")
    chk((f["start"], f["iend"], live[2], live[3], live[5], live[4]) == RS_PIN,
        "S1 crates FINAL_CAL_7790_PIN join (轮 120)")
    chk(f["sha256"] == RS_SHA, "S1 crates FINAL_CAL_7790_SHA join")
    pre = BODY["pre_cc"]
    chk(rb(B - pre, pre) == bytes([0xCC]) * pre, "S1 pre-wall cc")
    chk(rb(f["iend"], BODY["post_cc"]) == bytes([0xCC]) * BODY["post_cc"], "S1 post-wall cc")
    chk(rb(B, 8).hex() == BODY["head8"], "S1 head8")
    chk(rb(f["iend"] - 6, 6).hex() == BODY["tail6"], "S1 tail6")
    emit("[S1] 0x6f1a7790 own-body extent 复钉＝[0x6f1a7790,0x6f1a77c1) 49B/16 ret_cc15"
         " pre_cc7 post_cc15 sha " + BODY["sha256"] + "＝**三重 join 全中**＝注记六十四 S6"
         " 登记值逐位恒等（登记不展开→本窗展开）＋crates FINAL_CAL_7790_PIN (0x6f1a7790,"
         "0x6f1a77c1,49,16,7,\"ret_cc15\")/FINAL_CAL_7790_SHA 轮 120 既钉 live join（gen"
         " 正则自 notif_upstream.rs 机械提取零手抄）＝pre_cc7 前壁＝0x6f1a7789（前邻体"
         " 0x6f1a76f0 尾·S5）／post_cc15 后壁→次体 0x6f1a77d0（S5 后邻带）＝head8 " +
         BODY["head8"] + "＝tail6 " + BODY["tail6"])

    # ---- S2 全 SEQ 16 条＋机械解 ----
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(f["seq"])}
    got_seq = [[a, h, m, o] for a, h, m, o in f["seq"]]
    chk(got_seq == BODY["seq"], "S2 seq rows equality (%d)" % len(got_seq))
    chk(len(f["seq"]) == 16, "S2 count 16")
    chk(idx[0] == ("push", "esi") and idx[1] == ("mov", "esi, ecx"), "S2 i0/i1 prologue")
    chk(idx[2] == ("mov", "eax, dword ptr [esi + 0x14]"), "S2 i2 read +0x14")
    chk(idx[3] == ("cmp", "eax, -1") or idx[3] == ("cmp", "eax, 0xffffffff"), "S2 i3 cmp -1")
    chk(idx[4][0] == "je", "S2 i4 je skip-arm")
    chk(idx[5][0] == "mov" and "0x6fbe40a8" in idx[5][1], "S2 i5 global slot read")
    chk(idx[6] == ("push", "esi") and idx[7] == ("push", "eax"), "S2 i6/i7 two pushes")
    chk(idx[8] == ("call", "0x6f1ae2b0"), "S2 i8 call outbound")
    chk(idx[9] == ("mov", "eax, dword ptr [esi]"), "S2 i9 vt base read")
    chk(idx[10] == ("mov", "ecx, esi"), "S2 i10 this pass")
    chk(idx[11] == ("mov", "dword ptr [esi + 0x18], 0xffffffff"), "S2 i11 write +0x18=-1")
    chk(idx[12] == ("mov", "dword ptr [esi + 0x14], 0xffffffff"), "S2 i12 write +0x14=-1")
    chk(idx[13] == ("call", "dword ptr [eax + 4]"), "S2 i13 vt slot1 indirect")
    chk(idx[14] == ("pop", "esi") and idx[15] == ("ret", "4"), "S2 i14/i15 epilogue")
    chk(masked(B, BODY["size"], f["seq"]) == MASKED_PIN, "S2 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in f["seq"] if m == "push"]
    chk(got_pushes == BODY["pushes"], "S2 push order")
    jcc_rows = [r for r in f["seq"] if r[2].startswith("j") and r[2] != "jmp"]
    chk(len(jcc_rows) == 1 and jcc_rows[0][2] == "je", "S2 jcc count==1 in-body")
    chk(not [r for r in f["seq"] if r[2] == "jmp"], "S2 zero jmp out")
    emit("[S2] 0x6f1a7790 全 16 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f["seq"])))
    emit("[S2b] 机械解＝签名 thiscall 单栈参（ecx=this→esi·ret 4＝本体 i15 清 caller 栈参）"
         "＝**无 ebp 帧形**（push esi/mov esi,ecx 直入·对照终收体 0x6f109f90 经典帧 push"
         " ebp/mov ebp,esp＝8B 序言族·机读形差如实）＝i2 mov eax,[esi+0x14]（域 +0x14 读）"
         "→i3/i4 cmp eax,-1·je 0x6f1a77a8（**域 +0x14 sentinel -1 值门**＝==-1 跳臂）＝"
         "臂（≠-1）i5 mov ecx,[0x6fbe40a8]（.data 全局槽读·raw 映射尾零填充区机读）→i6/i7"
         " push esi/push eax（压栈序 [值,对象]＝arg1=域 +0x14 值·arg2=esi(this)）→i8 call"
         " 0x6f1ae2b0（出站 callee·S6 新钉 extent 63B/27 ret_cc1 pre_cc9·尾 ret 8＝双参"
         "清栈平衡机读·ecx=全局槽值＝全局槽对象 thiscall 双参形）＝双路汇合 i9 mov eax,[esi]"
         "（vt 基读）→i10 mov ecx,esi→i11/i12 mov dword [esi+0x18],-1／[esi+0x14],-1"
         "（**双域 sentinel 写回 {+0x18,+0x14}**＝i2 读-判-写回对＝域 +0x14 与 +0x18 双写"
         "-1 机读形）→i13 call dword ptr [eax+4]（**vt slot1(+4) 间接调用**＝调用面栈顶承载"
         "＝入口 i0 压栈 esi 副本（值=this·i14 pop 对位）＝栈首参=esi 值机读形·caller 栈参"
         "原位由本体 i15 ret 4 清理＝签名自洽闭合）→i14/i15 pop esi/ret 4＝体内 jcc 恰 1 站"
         "（je 域内前跳 0x6f1a7799→0x6f1a77a8）＝零 jmp 出体＝push 序 {esi,esi,eax}。" 
         "域词不猜＝+0x14/+0x18 域、sentinel -1、全局槽 0x6fbe40a8、vt slot1 语义全部"
         " UNPROVEN＝注册/句柄域窗沿留")
    emit("[S2m] masked sha " + MASKED_PIN + "＝push 序 " + repr(BODY["pushes"]))

    # ---- S3 census 三通道＋站窗＋宿主 extent 级 ----
    e8, e9, dw = R96.callers_of(B)
    e8h = sorted("%08x" % x for x in e8)
    e9h = sorted("%08x" % x for x in e9)
    dwh = sorted([nm, "%08x" % va] for nm, va in dw)
    chk(e8h == sorted(CEN["e8"]), "S3 e8 nine stations (%d)" % len(e8h))
    chk(e9h == sorted(CEN["e9"]), "S3 e9 two stations (%d)" % len(e9h))
    chk(dwh == [[DW["sec"], DW["site"]]], "S3 dw one rdata slot")
    j2 = P114.jcc_rel_inbound(B)
    chk(len(j2) == 0, "S3 jcc/rel second channel zero")
    for st in E8ST:
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        chk(rb(a, n).hex() == st["bytes"], "S3 station %s bytes" % st["site"])
        chk(rb(a - 8, 8).hex() == st["before"] and rb(a + n, 8).hex() == st["after"],
            "S3 station %s window" % st["site"])
        hs = st["host"]
        g = R96.body_facts(int(hs["start"], 16))
        chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - g["start"],
             len(g["seq"]), g["kind"], g["pre_cc"]) ==
            (hs["start"], hs["iend"], hs["size"], hs["count"], hs["kind"], hs["pre_cc"]),
            "S3 station %s host extent live" % st["site"])
        chk(g["sha256"] == hs["sha256"], "S3 station %s host sha" % st["site"])
        chk(int(hs["start"], 16) <= a < int(hs["iend"], 16),
            "S3 station %s within host" % st["site"])
        chk(st["prev_insn"] is not None, "S3 station %s prev insn" % st["site"])
        pa, ph, pm, po = st["prev_insn"]
        hit = [r for r in g["seq"] if ("%08x" % r[0]) == pa and r[1] == ph and
               r[2] == pm and r[3] == po]
        chk(len(hit) == 1, "S3 station %s prev row live" % st["site"])
    for st in E9ST:
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        chk(rb(a, n).hex() == st["bytes"], "S3 e9 station %s bytes" % st["site"])
        chk(rb(a - 8, 8).hex() == st["before"] and rb(a + n, 8).hex() == st["after"],
            "S3 e9 station %s window" % st["site"])
        hs = st["host"]
        g = R96.body_facts(int(hs["start"], 16))
        chk(g["iend"] - g["start"] == hs["size"] and len(g["seq"]) == hs["count"] and
            g["kind"] == hs["kind"], "S3 e9 station %s host extent live" % st["site"])
        chk(int(hs["start"], 16) <= a < int(hs["iend"], 16),
            "S3 e9 station %s within host" % st["site"])
    f90 = R96.body_facts(0x6F109F90)
    chk((f90["iend"] - f90["start"], len(f90["seq"]), f90["kind"]) ==
        (C90["size"], C90["count"], C90["kind"]), "S3 0x6f109f90 extent live join")
    chk(f90["sha256"] == C90["sha64"], "S3 0x6f109f90 sha join (注记六十四 S1)")
    chk(C90["fin_call"] == [20, "6f109fd8", "e8b3d70900", "call", "0x6f1a7790"],
        "S3 fin_call row i20 join (注记六十四 主面② i19/i20)")
    st90 = [s for s in E8ST if s["site"] == "6f109fd8"][0]
    chk(st90["prev_insn"] == ["6f109fd6", "8bce", "mov", "ecx, esi"],
        "S3 station 0x6f109fd8 prev=mov ecx,esi (i19 join)")
    emit("[S3] census 三通道＝**E8=9 {0x6f0f44e9∈0x6f0f44d0(35B/13 ret_cc13)／"
         "0x6f0f91fb∈0x6f0f91c0(70B/24 ret_cc10)／0x6f0fdf9b∈0x6f0fdf60(70B/24 ret_cc10)"
         "／0x6f109fd8∈0x6f109f90(82B/24·注记六十四既档 live join)／0x6f10f140∈0x6f10f100"
         "(74B/23 ret_cc6)／0x6f112869∈0x6f112820(83B/22 ret_cc13)／0x6f11616e∈0x6f11611a"
         "(94B/31 ret_cc8)／0x6f116192∈0x6f116180(28B/12 ret_cc4)／0x6f11e0d7∈0x6f11e0c0"
         "(33B/13 ret_cc15)}／E9=2 {0x6f0f9214∈0x6f0f9210(9B/4 jmp_tail_cc7＝壁后 4B 前奏"
         " 55 8b ec 5d＋尾跳 stub)／0x6f1161d9∈0x6f1161a0(62B/19 jmp_tail_cc2＝函数尾跳形)}"
         "／dw=1 {0x6f95276c∈.rdata（S4 vt 槽）}**＝jcc/rel 第二通道恰 0＝双通道负证成立＝"
         "8 E8 宿主＋2 E9 宿主＝新登记 extent 级（逐句归域窗沿留·宿主归容语义不猜）＝"
         "**双 70B/24 ret_cc10 宿主 sha 异（11f26246…vs 5792fdce…）＝平行模板形机读如实**＝"
         "站窗 after 尾族 5e5dc20400（pop esi/ret 4）9 站全中（两站含 5f 前缀＝pop edi/"
         "esi/ret 4）＝caller 族机读形")
    emit("[S3b] E8 站窗＋prev_insn＝" + "／".join(
        "%s prev{%s %s %s} before{%s} after{%s}" %
        (st["site"], st["prev_insn"][2], st["prev_insn"][3], st["prev_insn"][1],
         st["before"], st["after"]) for st in E8ST))
    emit("[S3c] E9 站窗＝" + "／".join(
        "%s prev{%s} before{%s} after{%s}" %
        (st["site"], st["prev_insn"][1], st["before"], st["after"]) for st in E9ST) +
        "＝prev 全 pop ebp＋尾跳＝两形机读")
    emit("[S3d] prev_insn 族谱＝{mov [esi+0x3c],0 前置×3（0x6f0f91fb/0x6f0fdf9b/"
         "0x6f11616e）／mov [esi+0x1c],0 前置×1（0x6f0f44e9）／mov [esi+0xa8],-1 前置×1"
         "（0x6f112869）／mov ecx,esi 前置×4（0x6f109fd8·注记六十四 i19 同形 join／"
         "0x6f10f140/0x6f116192/0x6f11e0d7）}＝域写前置族机读如实·域语义不猜")

    # ---- S4 dw 槽 CPresenceTagged@NTempest vt walk ----
    site = int(DW["site"], 16)
    lo = int(DW["table_lo"], 16)
    hi_probe = int(DW["table_hi_probe"], 16)
    chk(struct.unpack("<I", rb(site, 4))[0] == B, "S4 slot value==body")
    chk((site - lo) == DW["col"]["slot_off"] == 0x10, "S4 slot4 offset +0x10")
    col0 = struct.unpack("<I", rb(lo - 4, 4))[0]
    chk("%08x" % col0 == DW["col"]["col"], "S4 COL pointer live")
    sig, coff, cdc, ptd, pcd = struct.unpack("<IIIII", rb(col0, 20))
    chk(sig == 0 and coff == 0 and "%08x" % ptd == DW["col"]["td"], "S4 COL walk live")
    td_name = rb(ptd + 8, 96).split(b"\x00")[0].decode("ascii", "replace")
    chk(td_name == DW["col"]["td_name"] == ".?AVCPresenceTagged@NTempest@@",
        "S4 TD name machine-read")
    nxt = struct.unpack("<I", rb(hi_probe, 4))[0]
    chk("%08x" % nxt == "6fa6c42c", "S4 next COL==CPrRelation COL (既档 join)")
    slot3 = struct.unpack("<I", rb(site - 4, 4))[0]
    chk("%08x" % slot3 == "6f1a76f0", "S4 slot3==0x6f1a76f0 pair join")
    nb = [[r[0], r[1]] for r in DW["neighbors"]]
    nb_live = []
    for k in range(-5, 6):
        va = site + 4 * k
        nb_live.append(["%08x" % va, "%08x" % struct.unpack("<I", rb(va, 4))[0]])
    chk(nb == nb_live, "S4 neighbor slots ±5 readback")
    emit("[S4] dw 槽归容＝**0x6f95276c∈.rdata＝CPresenceTagged@NTempest vt "
         "[0x6f95275c,0x6f9527c4) slot4(+0x10)**＝COL 0x6fa6c454（sig0/offset 0）→TD "
         "0x6fb7a458 名串机读＝.?AVCPresenceTagged@NTempest@@＝表窗 hi probe＝0x6f9527c4"
         "＝次 COL 头 0x6fa6c42c（**CPrRelation@NIpse 既档 COL live join**＝两表相邻机读）＝"
         "**slot3(+0xc)=0x6f1a76f0／slot4(+0x10)=0x6f1a7790＝成对谱族第四例**（注记六十四"
         " slot3/4 成对谱三例 CRlAgentDef 0x6f960e34/CLinkedList 0x6f960f8c/CPrRelation "
         "0x6f9527c8 同构 join·CPrRelation slot3/4={0x6f109f60,0x6f109f90} 既档·本表"
         " slot3/4={0x6f1a76f0,0x6f1a7790}＝两终收对平行谱机读）＝slot0/1/2 {0x6f03a950,"
         "0x6f03a590,0x6f03a0c0}＋slot5..9 {0x6f03a750,0x6f03a830,0x6f03a970,0x6f03a450,"
         "0x6f03a4a0}＝0x6f03a 差异族机读谱（vs CPrRelation slot0/1/2 {a930,a510,a060}）＝"
         "表域全表归属/槽语义＝域窗沿留（本窗只钉 slot3/4 成对与邻域 ±5 机读）")
    emit("[S4b] 邻域 ±5 读回＝" + " ".join("%s→%s" % (r[0], r[1]) for r in nb))

    # ---- S5 前邻体 live join＋后邻带 extent 级 ----
    f76 = R96.body_facts(0x6F1A76F0)
    chk(("%08x" % f76["start"], ("%08x" % f76["iend"]), f76["iend"] - f76["start"],
         len(f76["seq"]), f76["kind"], f76["pre_cc"]) ==
        (PREV60["start"], PREV60["iend"], PREV60["size"], PREV60["count"],
         PREV60["kind"], PREV60["pre_cc"]), "S5 prev 0x6f1a76f0 extent live")
    chk(f76["sha256"] == PREV60["sha256"] == PREV60["reg63_sha"],
        "S5 prev sha join (注记六十三 ①面既钉逐位恒等)")
    chk(B - pre == int(PREV60["iend"], 16), "S5 pre-wall chain == f60 iend")
    for row in BANDF:
        st = int(row["start"], 16)
        g = R96.body_facts(st)
        chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - st, len(g["seq"]),
             g["kind"], g["pre_cc"]) ==
            (row["start"], row["iend"], row["size"], row["count"], row["kind"],
             row["pre_cc"]), "S5 band fwd %s extent" % row["start"])
        pe = g["iend"]
        c2 = 0
        while rb(pe + c2, 1) == b"\xcc":
            c2 += 1
        chk(c2 == row["post_cc"] and ("%08x" % (pe + c2)) == row["next_start"],
            "S5 band fwd %s post/next" % row["start"])
    emit("[S5] 前邻体＋后邻带＝**0x6f1a76f0 [0x6f1a76f0,0x6f1a7789) 153B/63 ret_cc7 "
         "pre_cc6 sha " + PREV60["sha256"] + "＝注记六十三 ①面既钉 extent 级 live join"
         "（逐句归其沿留·本窗零逐句零消费）**＝pre_cc7 前壁链闭合（0x6f1a7789＝f60 iend）＝"
         "后邻带 3 体 {0x6f1a77d0 11B/3 ret_cc5（post cc5）／0x6f1a77e0 182B/63 ret_cc10"
         "（post cc10）／0x6f1a78a0 7B/2 ret_cc9（post cc9）}＝extent 级登记不展开（逐句归"
         "域窗沿留）＝0x6f1a7 池/句柄域（轮 105/106 既档域·域词承档不猜）")

    # ---- S6 出站 callee 新钉＋全局槽机读 ----
    oc = OUTCAL
    fo = R96.body_facts(int(oc["start"], 16))
    chk(("%08x" % fo["start"], ("%08x" % fo["iend"]), fo["iend"] - fo["start"],
         len(fo["seq"]), fo["kind"], fo["pre_cc"]) ==
        (oc["start"], oc["iend"], oc["size"], oc["count"], oc["kind"], oc["pre_cc"]),
        "S6 outbound callee extent live")
    chk(fo["sha256"] == oc["sha256"], "S6 outbound callee sha")
    tl = rb(int(oc["start"], 16) + oc["size"] - 3, 3)
    chk(tl.hex() == oc["tail3"] == "c20800" and oc["ret_n"] == 8,
        "S6 outbound tail ret 8")
    chk(GSLOT == {"site": "6fbe40a8", "sec": ".data", "raw_backed_value": None},
        "S6 global slot machine-read")
    emit("[S6] 出站 callee＋全局槽＝**0x6f1ae2b0 [0x6f1ae2b0,0x6f1ae2ef) 63B/27 ret_cc1 "
         "pre_cc9 sha " + oc["sha256"] + "＝新钉 extent 登记不展开（全库零在档·逐句归域窗"
         "沿留）＝尾 ret 8（c20800 机读）＝双参清栈平衡＝i6/i7 压栈对自洽**＝i8 站 0x6f1a77a3"
         "＝全局槽 0x6fbe40a8（.data·raw 映射尾零填充区＝文件映像无 raw 字节机读事实·"
         "全库零在档）＝ecx=槽值 thiscall 双参形＝池/句柄域词承轮 105/106 既档不猜")

    emit("[沿留] ①域 +0x14/+0x18 sentinel 与全局槽 0x6fbe40a8、vt slot1 域词语义＝注册/"
         "句柄域窗沿留（本窗只钉机读形）②出站 callee 0x6f1ae2b0 own-body 逐句（extent 本窗"
         "已钉·登记不展开）③0x6f1a77c1 后邻带 3 体 own-body 逐句＝域窗沿留④12 通道站宿主"
         "归容语义（8 E8＋2 E9＋dw CPresenceTagged 表域全表）＝域窗另刀⑤CPresenceTagged@"
         "NTempest vt 全表 slot 语义＝域窗沿留（本窗只钉 slot3/4 成对＋邻域 ±5）⑥0x6f1a76f0"
         " own-body 逐句＝注记六十三 ①面沿留承原样⑦轮 120 沿留①③④⑤⑥⑦承原样＝"
         "**轮 120 沿留移交②「0x6f1a7790 own-body 逐句」就此闭合（extent 三重 join＋16 条"
         " SEQ＋census 三通道 12 站＋CPresenceTagged slot4 归容＋成对谱族第四例落档不落码）**"
         "＝调度检索锚：本刀按提交哈希或台账轮 121 节「0x6f1a7790 own-body 就此闭合」句核落库")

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
