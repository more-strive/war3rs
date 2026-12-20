# -*- coding: utf-8 -*-
# AUDIO-E2B0SEQ-EV 探针（audio 台账轮 123·probe_audio_e2b0seq_ev.py）：e0291 轮 121 节
# 沿留移交②兑现＝终收 callee 出站靶 0x6f1ae2b0 own-body 逐句＝extent 复钉 join（注记
# 六十九 S6 OUTCAL 登记值＋final7790 探针既钉模块级复用零手抄双既档 live 对拍）＋全 SEQ
# 27 条＋机械解（thiscall 双栈参 ret 8＝经典 ebp 帧＝arg1 符号门 test/jns 双臂五参转发
# 0x6f1ae2f0＝臂 A 负域表 {+0x20,+0x44,+0x4c}＋arg1 符号位屏蔽 0x7fffffff／臂 B 正域表
# {+0x40,+0x48}＋this 直传＝e0250 L1390 域表既档 join）＋census 三通道 E8=2/E9=0/dw=0
# ＋jcc/rel 第二通道零＋2 站窗 before/after＋prev_insn 宿主行＋宿主 extent（0x6f0fa240
# 74B/22 新登记 extent 级＋0x6f1a7790 注记六十九 S1 既档 live join）＋调用侧全局槽对
# {0x6fbe40a8/0x6fbe40a4} 机读（.data 零填充尾区＝VSIZE>RAWSIZE raw_backed=False 两槽）
# ＋前邻带 2 体＋后邻体 0x6f1ae2f0（兼双臂转发靶）extent 级＝注记六十九查库先行段
# 「0x6f1ae2b0/0x6fbe40a8 全库零在档」两处勘正（e0267b L11 摘链角色＋e0231 L1168 双域
# 句柄表既档在库）。域词不猜＝只登记机读事实与既档 join（正域/负域/句柄域/摘链域词承
# e0250/e0267b/e0231 锚）。
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-e2b0seq-ev-r123/（recon.py→facts.json→gen_probe.py 自
#   Game.dll 机械读数注入零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_final7790_ev as P121  # noqa: E402  模块级零副作用＝PIN 链
import probe_audio_neigh7_ev as P114     # noqa: E402  jcc_rel_inbound 第二通道

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-e2b0seq-ev.txt")
NL = chr(10)

R96 = P121.R96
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


B = 0x6F1AE2B0
BODY = {'start': '6f1ae2b0', 'iend': '6f1ae2ef', 'size': 63, 'count': 27, 'kind': 'ret_cc1', 'pre_cc': 9, 'post_cc': 1, 'sha256': '6bb8bd13ecd9a345cedabdb5cc86852132388cc2740a2b4f176ccea61b6b58f8', 'head8': '558bec8b550885d2', 'tail6': '00005dc20800', 'masked_sha256': '1d9274a1d621fe82fbedebbfa93dadb51ad7c8db1b44c820d5b5852fc4948e6d', 'next_start': '6f1ae2f0', 'seq': [[1864032944, '55', 'push', 'ebp'], [1864032945, '8bec', 'mov', 'ebp, esp'], [1864032947, '8b5508', 'mov', 'edx, dword ptr [ebp + 8]'], [1864032950, '85d2', 'test', 'edx, edx'], [1864032952, '791f', 'jns', '0x6f1ae2d9'], [1864032954, '8d414c', 'lea', 'eax, [ecx + 0x4c]'], [1864032957, '81e2ffffff7f', 'and', 'edx, 0x7fffffff'], [1864032963, '50', 'push', 'eax'], [1864032964, '8d4144', 'lea', 'eax, [ecx + 0x44]'], [1864032967, '50', 'push', 'eax'], [1864032968, '8d4120', 'lea', 'eax, [ecx + 0x20]'], [1864032971, '50', 'push', 'eax'], [1864032972, 'ff750c', 'push', 'dword ptr [ebp + 0xc]'], [1864032975, '52', 'push', 'edx'], [1864032976, 'e81b000000', 'call', '0x6f1ae2f0'], [1864032981, '5d', 'pop', 'ebp'], [1864032982, 'c20800', 'ret', '8'], [1864032985, '8d4148', 'lea', 'eax, [ecx + 0x48]'], [1864032988, '50', 'push', 'eax'], [1864032989, '8d4140', 'lea', 'eax, [ecx + 0x40]'], [1864032992, '50', 'push', 'eax'], [1864032993, '51', 'push', 'ecx'], [1864032994, 'ff750c', 'push', 'dword ptr [ebp + 0xc]'], [1864032997, '52', 'push', 'edx'], [1864032998, 'e805000000', 'call', '0x6f1ae2f0'], [1864033003, '5d', 'pop', 'ebp'], [1864033004, 'c20800', 'ret', '8']]}          # recon/gen 自 Game.dll 机械读数（extent＋全 SEQ＋masked）
REG69 = ['6f1ae2b0', '6f1ae2ef', 63, 27, 'ret_cc1', 9,
         '6bb8bd13ecd9a345cedabdb5cc86852132388cc2740a2b4f176ccea61b6b58f8']        # 注记六十九 S6 登记值 [start,iend,63,27,kind,pre_cc,sha]
CEN = {'e8': ['6f0fa26c', '6f1a77a3'], 'e9': [], 'dw': []}
E8ST = [{'site': '6f0fa26c', 'bytes': 'e83f400b00', 'target': '6f1ae2b0', 'before': 'ffff8b0da440be6f', 'after': '8b4e2c56c74618ff', 'prev_insn': [1863295590, '8b0da440be6f', 'mov', 'ecx, dword ptr [0x6fbe40a4]'], 'host': {'start': '6f0fa240', 'iend': '6f0fa28a', 'size': 74, 'count': 22, 'kind': 'ret_cc6', 'pre_cc': 5, 'sha256': '467d861fab35e088dcda259e150688eb1a6082f2689cdf8f00c98bf57bac46aa', 'head8': '568bf1f746400000'}}, {'site': '6f1a77a3', 'bytes': 'e8086b0000', 'target': '6f1ae2b0', 'before': '8b0da840be6f5650', 'after': '8b068bcec74618ff', 'prev_insn': [1864005538, '50', 'push', 'eax'], 'host': {'start': '6f1a7790', 'iend': '6f1a77c1', 'size': 49, 'count': 16, 'kind': 'ret_cc15', 'pre_cc': 7, 'sha256': '4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae', 'head8': '568bf18b461483f8'}}]          # 两站 bytes/target/before/after/prev_insn(宿主行)＋host extent
PREV = [{'start': '6f1ae1c0', 'iend': '6f1ae240', 'size': 128, 'count': 52, 'kind': 'ret_seamless_prologue', 'pre_cc': 10, 'post_cc': 0, 'sha256': '84cb29d2e2dd805611ec61111f7623d95341dff8b9f30d6d7c1a5a542d78699c', 'head8': '558bec8b451083f8', 'tail6': '00005dc20c00'}, {'start': '6f1ae240', 'iend': '6f1ae2a7', 'size': 103, 'count': 42, 'kind': 'ret_cc9', 'pre_cc': 0, 'post_cc': 9, 'sha256': '505abecf2b29957a70403be3bec334939da2bb8797dd968505e0ab6e3a3a45c5', 'head8': '558bec83ec085657', 'tail6': '8be55dc21000'}]          # 前邻带 2 体（0x6f1ae1c0 seamless／0x6f1ae240 直接前邻）
NEXT = {'start': '6f1ae2f0', 'iend': '6f1ae31a', 'size': 42, 'count': 17, 'kind': 'ret_cc6', 'pre_cc': 1, 'post_cc': 6, 'sha256': '1e4c8b7b8fb2a09a50bb3095c99328fb590ba256ab0486a1f914fa6cda908fc4', 'head8': '558bec8b45108b4d'}          # 后邻体 0x6f1ae2f0（兼双臂转发靶）
GSLOT = {'site': '6fbe40a8', 'sec': '.data', 'va0': '6fb59000', 'vsize': '0xa163c', 'off_in_sec': '0x8b0a8', 'rawsize': '0x5f000', 'raw_backed': False}        # 0x6fbe40a8 .data 节区机读（零填充尾区 raw_backed=False）
GSLOT2 = {'site': '6fbe40a4', 'sec': '.data', 'raw_backed': False}      # 0x6fbe40a4 姊妹槽（第二宿主 0x6f0fa240 i13 装载）
FFA = {'push14': [1863295580, 'ff7614', 'push', 'dword ptr [esi + 0x14]'], 'gslot_a4': [1863295590, '8b0da440be6f', 'mov', 'ecx, dword ptr [0x6fbe40a4]'], 'call_site': [1863295596, 'e83f400b00', 'call', '0x6f1ae2b0']}            # 宿主 0x6f0fa240 行 i11/i13/i14（域 +0x14 栈参／槽 a4／call）
E0250_NEG = [0x20, 0x44, 0x4c]     # e0250.md L1390 负域表既档引用（参考级）
E0250_POS = [0x40, 0x48]           # e0250.md L1390 正域表既档引用（参考级）


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..121 PIN 链"
         " import（probe_audio_final7790←neigh7←2d30←23b0←fwdpad←notifchain←…）复用零手抄")

    # ---- S1 own extent 复钉＝注记六十九 S6 登记＋final7790 探针 OUTCAL 既钉双既档 join ----
    f = R96.body_facts(B)
    live = (("%08x" % f["start"]), ("%08x" % f["iend"]), f["iend"] - f["start"],
            len(f["seq"]), f["kind"], f["pre_cc"])
    chk(live == (BODY["start"], BODY["iend"], BODY["size"], BODY["count"], BODY["kind"],
                 BODY["pre_cc"]), "S1 extent PIN")
    chk(f["sha256"] == BODY["sha256"], "S1 body sha")
    chk(list(live) == REG69[:6], "S1 reg69 extent join (注记六十九 S6)")
    chk(f["sha256"] == REG69[6], "S1 reg69 sha join")
    oc = P121.OUTCAL
    chk((live[0], live[1], live[2], live[3], live[5], live[4]) ==
        (oc["start"], oc["iend"], oc["size"], oc["count"], oc["pre_cc"], oc["kind"]),
        "S1 final7790 OUTCAL extent live join (轮 121 既钉)")
    chk(f["sha256"] == oc["sha256"], "S1 OUTCAL sha join")
    pre = BODY["pre_cc"]
    chk(rb(B - pre, pre) == bytes([0xCC]) * pre, "S1 pre-wall cc9 @0x6f1ae2a7")
    chk(rb(f["iend"], BODY["post_cc"]) == bytes([0xCC]) * BODY["post_cc"],
        "S1 post-wall cc1")
    chk(("%08x" % (f["iend"] + BODY["post_cc"])) == BODY["next_start"], "S1 wall chain next")
    chk(rb(B, 8).hex() == BODY["head8"] == oc["head8"], "S1 head8 join")
    chk(rb(f["iend"] - 6, 6).hex() == BODY["tail6"] == oc["tail6"], "S1 tail6 join")
    chk(rb(f["iend"] - 3, 3).hex() == oc["tail3"] == "c20800", "S1 tail ret 8 c20800")
    chk(masked(B, BODY["size"], f["seq"]) == BODY["masked_sha256"], "S1 masked sha (new)")
    emit("[S1] 0x6f1ae2b0 own-body extent 复钉＝[0x6f1ae2b0,0x6f1ae2ef) 63B/27 ret_cc1"
         " pre_cc9 post_cc1 sha " + BODY["sha256"] + "＝**双既档 join 全中**＝注记六十九 S6"
         " 登记值逐位恒等（登记不展开→本窗展开）＋final7790 探针 OUTCAL 轮 121 既钉模块级"
         "复用 live join（零手抄）＝pre_cc9 前壁 0x6f1ae2a7（前邻体 0x6f1ae240 尾·S5）／"
         "post_cc1 后壁→次体 0x6f1ae2f0（兼双臂转发靶·S5）＝head8 " + BODY["head8"] +
         "＝tail6 " + BODY["tail6"] + "＝尾 ret 8（c20800 机读·双参清栈平衡）＝masked sha " +
         BODY["masked_sha256"] + "（本窗新钉）")

    # ---- S2 全 SEQ 27 条＋机械解 ----
    got_seq = [[a, h, m, o] for a, h, m, o in f["seq"]]
    chk(got_seq == BODY["seq"], "S2 seq rows equality (%d)" % len(got_seq))
    chk(len(f["seq"]) == 27, "S2 count 27")
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(f["seq"])}
    chk(idx[0] == ("push", "ebp") and idx[1] == ("mov", "ebp, esp"), "S2 i0/i1 ebp frame")
    chk(idx[2] == ("mov", "edx, dword ptr [ebp + 8]"), "S2 i2 arg1 read")
    chk(idx[3] == ("test", "edx, edx"), "S2 i3 test arg1")
    chk(idx[4] == ("jns", "0x6f1ae2d9"), "S2 i4 jns sign gate")
    chk(idx[5] == ("lea", "eax, [ecx + 0x4c]"), "S2 i5 armA slot +0x4c")
    chk(idx[6] == ("and", "edx, 0x7fffffff"), "S2 i6 arg1 mask bit31")
    chk(idx[7] == ("push", "eax"), "S2 i7 push")
    chk(idx[8] == ("lea", "eax, [ecx + 0x44]"), "S2 i8 armA slot +0x44")
    chk(idx[9] == ("push", "eax"), "S2 i9 push")
    chk(idx[10] == ("lea", "eax, [ecx + 0x20]"), "S2 i10 armA slot +0x20")
    chk(idx[11] == ("push", "eax"), "S2 i11 push")
    chk(idx[12] == ("push", "dword ptr [ebp + 0xc]"), "S2 i12 push arg2")
    chk(idx[13] == ("push", "edx"), "S2 i13 push masked key")
    chk(idx[14] == ("call", "0x6f1ae2f0"), "S2 i14 armA forward call")
    chk(idx[15] == ("pop", "ebp") and idx[16] == ("ret", "8"), "S2 i15/i16 armA epilogue")
    chk(idx[17] == ("lea", "eax, [ecx + 0x48]"), "S2 i17 armB slot +0x48")
    chk(idx[18] == ("push", "eax"), "S2 i18 push")
    chk(idx[19] == ("lea", "eax, [ecx + 0x40]"), "S2 i19 armB slot +0x40")
    chk(idx[20] == ("push", "eax"), "S2 i20 push")
    chk(idx[21] == ("push", "ecx"), "S2 i21 push this")
    chk(idx[22] == ("push", "dword ptr [ebp + 0xc]"), "S2 i22 push arg2")
    chk(idx[23] == ("push", "edx"), "S2 i23 push key")
    chk(idx[24] == ("call", "0x6f1ae2f0"), "S2 i24 armB forward call")
    chk(idx[25] == ("pop", "ebp") and idx[26] == ("ret", "8"), "S2 i25/i26 armB epilogue")
    jcc_rows = [r for r in f["seq"] if r[2].startswith("j") and r[2] != "jmp"]
    chk(len(jcc_rows) == 1 and jcc_rows[0][2] == "jns", "S2 jcc count==1 in-body (jns)")
    chk(not [r for r in f["seq"] if r[2] == "jmp"], "S2 zero jmp out")

    def lea_offs(lo, hi):
        offs = []
        for k in range(lo, hi + 1):
            m, o = idx[k]
            if m == "lea" and o.startswith("eax, [ecx + 0x"):
                offs.append(int(o.split("[ecx + 0x")[1].rstrip("]"), 16))
        return offs

    oa = lea_offs(5, 10)
    ob = lea_offs(17, 19)
    chk(oa == [0x4C, 0x44, 0x20], "S2 armA lea offsets %s" % oa)
    chk(ob == [0x48, 0x40], "S2 armB lea offsets %s" % ob)
    chk(sorted(oa) == sorted(E0250_NEG), "S4 armA == e0250 负域表 join")
    chk(sorted(ob) == sorted(E0250_POS), "S4 armB == e0250 正域表 join")
    pa = [["%08x" % f["seq"][k][0], f["seq"][k][3]] for k in (7, 9, 11, 12, 13)]
    pb = [["%08x" % f["seq"][k][0], f["seq"][k][3]] for k in (18, 20, 21, 22, 23)]
    chk(all(p[1] == "eax" for p in pa[:3]) and pa[3][1] == "dword ptr [ebp + 0xc]" and
        pa[4][1] == "edx", "S2 armA push order")
    chk(all(p[1] == "eax" for p in pb[:2]) and pb[2][1] == "ecx" and
        pb[3][1] == "dword ptr [ebp + 0xc]" and pb[4][1] == "edx", "S2 armB push order")
    emit("[S2] 0x6f1ae2b0 全 27 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f["seq"])))
    emit("[S2b] 机械解＝签名 thiscall 双栈参（ecx=句柄表对象＝调用侧全局槽值·[ebp+8]=arg1·"
         "[ebp+0xc]=arg2·ret 8＝双参清栈平衡＝注记六十九 i6/i7 压栈对自洽）＝**经典 ebp 帧"
         "形**（push ebp/mov ebp,esp＝8B 序言族＝终收体 0x6f109f90 同形·对照 0x6f1a7790 无 "
         "ebp 帧形＝机读形差如实）＝i2 mov edx,[ebp+8]（arg1 读）→i3/i4 test edx,edx·jns "
         "0x6f1ae2d9（**arg1 符号门**＝≥0 跳臂 B）＝**臂 A（arg1<0）i5–i16**：lea eax,"
         "[ecx+0x4c]→and edx,0x7fffffff（**arg1 符号位屏蔽**）→push eax→lea eax,[ecx+0x44]"
         "→push eax→lea eax,[ecx+0x20]→push eax→push [ebp+0xc]→push edx→call 0x6f1ae2f0"
         "（**五栈参转发**＝栈序 [key 屏蔽值,arg2,ecx+0x20,ecx+0x44,ecx+0x4c]）→pop ebp/"
         "ret 8＝**臂 B（arg1≥0）i17–i26**：lea eax,[ecx+0x48]→push eax→lea eax,[ecx+0x40]"
         "→push eax→push ecx→push [ebp+0xc]→push edx→call 0x6f1ae2f0（栈序 [key,arg2,"
         "ecx,ecx+0x40,ecx+0x48]）→pop ebp/ret 8＝**双臂同靶 0x6f1ae2f0（后邻体·S5）＝"
         "e0250 L1390 域表既档 join**（臂 A lea 集 {0x4c,0x44,0x20}＝负域表 {+0x20,+0x44,"
         "+0x4c}／臂 B lea 集 {0x48,0x40}＝正域表 {+0x40,+0x48}·域选词承档＝bit31=句柄域符"
         "号位·e0250 L1390）＝体内 jcc 恰 1 站（jns 域内前跳 0x6f1ae2b8→0x6f1ae2d9）＝零 "
         "jmp＝push 序臂 A {eax,eax,eax,[ebp+0xc],edx}／臂 B {eax,eax,ecx,[ebp+0xc],edx}"
         "＝域词不猜（arg1/arg2/key/域表槽转发语义全部 UNPROVEN＝句柄域窗沿留·机读形只钉）")
    emit("[S2m] masked sha " + BODY["masked_sha256"] + "＝臂 A push 序 " + repr(pa) +
         "／臂 B push 序 " + repr(pb))

    # ---- S3 census 三通道＋站窗＋宿主 extent ----
    e8, e9, dw = R96.callers_of(B)
    e8h = sorted("%08x" % x for x in e8)
    e9h = sorted("%08x" % x for x in e9)
    dwh = sorted([nm, "%08x" % va] for nm, va in dw)
    chk(e8h == sorted(CEN["e8"]), "S3 e8 two stations (%d)" % len(e8h))
    chk(e9h == sorted(CEN["e9"]) == [], "S3 e9 zero")
    chk(dwh == sorted(CEN["dw"]) == [], "S3 dw zero")
    j2 = P114.jcc_rel_inbound(B)
    chk(len(j2) == 0, "S3 jcc/rel second channel zero")
    for st in E8ST:
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        raw = rb(a, n)
        chk(raw.hex() == st["bytes"], "S3 station %s bytes" % st["site"])
        rel = struct.unpack("<i", raw[1:5])[0]
        chk("%08x" % (a + 5 + rel) == st["target"] == BODY["start"],
            "S3 station %s target decode" % st["site"])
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
        pi = st["prev_insn"]
        hit = [r for r in g["seq"] if ("%08x" % r[0]) == ("%08x" % pi[0]) and
               r[1] == pi[1] and r[2] == pi[2] and r[3] == pi[3]]
        chk(len(hit) == 1, "S3 station %s prev row live in host" % st["site"])
    st2 = [s for s in E8ST if s["site"] == "6f1a77a3"][0]
    g90 = R96.body_facts(0x6F1A7790)
    chk(("%08x" % g90["start"], ("%08x" % g90["iend"]), g90["iend"] - g90["start"],
         len(g90["seq"]), g90["kind"], g90["pre_cc"]) ==
        (P121.BODY["start"], P121.BODY["iend"], P121.BODY["size"], P121.BODY["count"],
         P121.BODY["kind"], P121.BODY["pre_cc"]), "S3 station 0f1a77a3 host==P121.BODY")
    chk(g90["sha256"] == P121.BODY["sha256"], "S3 station 0f1a77a3 host sha join (注记六十九 S1)")
    chk([list(r) for r in g90["seq"] if r[2] == "call" and r[3] == "0x6f1ae2b0"] ==
        [P121.BODY["seq"][8]], "S3 caller i8 row live join (轮 121)")
    chk(st2["prev_insn"][3] == "eax" and st2["prev_insn"][2] == "push",
        "S3 station 0f1a77a3 prev==i7 push eax (注记六十九 i6/i7 压栈对)")
    emit("[S3] census 三通道＝**E8=2 {0x6f0fa26c∈0x6f0fa240(74B/22 ret_cc6 pre_cc5·新登记"
         " extent 级)／0x6f1a77a3∈0x6f1a7790(49B/16 ret_cc15·注记六十九既档 live join)}／"
         "E9=0／dw=0**＝jcc/rel 第二通道恰 0＝双通道负证成立＝站 0x6f1a77a3 prev=i7 push "
         "eax（注记六十九 i6/i7 压栈对 join）＝站 0x6f0fa26c prev=i13 mov ecx,[0x6fbe40a4]"
         "（宿主 0x6f0fa240 行级）＝**宿主 0x6f0fa240 角色 e0267b L11 既档 join＝释放镜像**"
         "（slot13 析构 FUN_6f0425c0→FUN_6f0fa240：[条目+0x40]&0x10000000 门→FUN_6f0fa0c0"
         "(条目+0x1c rect,条目,0) 格清除→**FUN_6f1ae2b0 摘链**→+0x38/+0x18/+0x14=−1）＝"
         "两站 after 尾 mov dword [esi+0x18],0xff.. 哨兵写族机读＝before 尾 mov ecx,"
         "[0x6fbe40aX] 全局槽装族机读（域词承档不猜）")
    emit("[S3b] E8 站窗＝" + "／".join(
        "%s bytes{%s} prev{%s %s %s} before{%s} after{%s}" %
        (st["site"], st["bytes"], st["prev_insn"][2], st["prev_insn"][3],
         st["prev_insn"][1], st["before"], st["after"]) for st in E8ST))

    # ---- S4 调用侧机读＋全局槽对＋勘正 ----
    rows90 = [[("%08x" % r[0]), r[1], r[2], r[3]] for r in g90["seq"]]
    chk(rows90[2] == [("%08x" % P121.BODY["seq"][2][0]), P121.BODY["seq"][2][1],
                      P121.BODY["seq"][2][2], P121.BODY["seq"][2][3]] and
        rows90[2][3] == "eax, dword ptr [esi + 0x14]", "S4 caller 0f1a7790 i2 arg1=[esi+0x14]")
    chk(rows90[5] == [("%08x" % P121.BODY["seq"][5][0]), P121.BODY["seq"][5][1],
                      P121.BODY["seq"][5][2], P121.BODY["seq"][5][3]] and
        "0x6fbe40a8" in rows90[5][3], "S4 caller 0f1a7790 i5 slot 0x6fbe40a8")
    fa = R96.body_facts(0x6F0FA240)
    rowsfa = [[("%08x" % r[0]), r[1], r[2], r[3]] for r in fa["seq"]]
    for k, key in ((11, "push14"), (13, "gslot_a4"), (14, "call_site")):
        chk(rowsfa[k] == [("%08x" % FFA[key][0]), FFA[key][1], FFA[key][2], FFA[key][3]],
            "S4 caller 0f0fa240 row %d live (%s)" % (k, key))
    chk(FFA["push14"][3] == "dword ptr [esi + 0x14]" and FFA["push14"][2] == "push",
        "S4 caller 0f0fa240 i11 arg1=[esi+0x14]")
    chk("0x6fbe40a4" in FFA["gslot_a4"][3], "S4 caller 0f0fa240 i13 slot 0x6fbe40a4")
    chk(FFA["call_site"][2] == "call" and FFA["call_site"][3] == "0x6f1ae2b0",
        "S4 caller 0f0fa240 i14 call site")

    def slot_facts(site):
        out = []
        for nm, va0, vs, ro, rs in R96.secs:
            if va0 <= site < va0 + vs:
                oin = site - va0
                val = struct.unpack("<I", R96.data[ro + oin:ro + oin + 4])[0] if oin < rs else None
                out.append((nm, "%08x" % va0, "0x%x" % vs, "0x%x" % oin, "0x%x" % rs,
                            oin < rs, val))
        return out

    s8 = int(GSLOT["site"], 16)
    s4 = int(GSLOT2["site"], 16)
    lf8 = slot_facts(s8)
    lf4 = slot_facts(s4)
    chk(len(lf8) == 1 and lf8[0][0] == GSLOT["sec"] == ".data" and
        "%08x" % int(lf8[0][1], 16) == GSLOT["va0"] and
        lf8[0][3] == GSLOT["off_in_sec"] and lf8[0][4] == GSLOT["rawsize"] and
        lf8[0][5] is False, "S4 gslot 0x6fbe40a8 .data raw_backed=False live")
    chk(len(lf4) == 1 and lf4[0][0] == GSLOT2["sec"] == ".data" and lf4[0][5] is False,
        "S4 gslot 0x6fbe40a4 .data raw_backed=False live")
    emit("[S4] 调用侧机读＋全局槽对＝**双宿主同构调用形**（push esi/this→push [esi+0x14] 值"
         "＝arg1=[esi+0x14] 域值·arg2=esi(this)＝注记六十九 i6/i7 同形）＝ecx 装 slot 族＝"
         "宿主 0x6f1a7790 i5 mov ecx,[0x6fbe40a8]／宿主 0x6f0fa240 i13 mov ecx,"
         "[0x6fbe40a4]＝**全局槽对 {0x6fbe40a8,0x6fbe40a4} 姊妹双槽机读**＝两槽同落 .data "
         "零填充尾区（off_in_sec 0x8b0a8≥rawsize 0x5f000＝VSIZE>RAWSIZE raw_backed=False "
         "文件映像无 raw 字节）＝**槽 0x6fbe40a8 承档 e0231 L1168＝双域句柄表解析全局新钉**"
         "（ecx bit31 选域→低位域 [esi+0x1c] 计数）＋e0231 L1806 序号补配体负支 +0x54／正支 "
         "+0x50 后置递增＝**槽 0x6fbe40a4 承档 e0278 L1286＝拥有者槽 4 写站**＋e0219 L209 "
         "DAT_6fbe40a4 rol3 哈希链（+0x40==−1 时 +0x1c／+0x50）＝**臂域表 join＝e0250 L1390"
         "**（负域表 {+0x20,+0x44,+0x4c}／正域表 {+0x40,+0x48}·bit31=句柄域符号位·本靶臂 A"
         " lea 集/臂 B lea 集两 join 全中）＝**勘正登记**＝注记六十九查库先行段「出站 callee "
         "0x6f1ae2b0／全局槽 0x6fbe40a8 全库零在档＝本窗新登记」两处与库内既档相抵（e0267b "
         "L11 摘链角色＋e0267.md L163＋e0231.md L1168 双域句柄表全局）＝本窗按边界 grep 实"
         "测登记勘正两处；dw 槽 0x6f95276c 断言复核成立（全库仅注记六十九自引三件）＝域词"
         "不猜（句柄域/摘链域词承档引用非本窗发明）")

    # ---- S5 前邻带 2 体＋后邻体（兼转发靶）extent 级 ----
    for row in PREV:
        st = int(row["start"], 16)
        g = R96.body_facts(st)
        chk(("%08x" % g["start"], ("%08x" % g["iend"]), g["iend"] - st, len(g["seq"]),
             g["kind"], g["pre_cc"]) ==
            (row["start"], row["iend"], row["size"], row["count"], row["kind"],
             row["pre_cc"]), "S5 prev %s extent" % row["start"])
        chk(g["sha256"] == row["sha256"], "S5 prev %s sha" % row["start"])
        chk(rb(st, 8).hex() == row["head8"] and
            rb(int(row["iend"], 16) - 6, 6).hex() == row["tail6"],
            "S5 prev %s head/tail" % row["start"])
        pe = int(row["iend"], 16)
        c2 = 0
        while rb(pe + c2, 1) == b"\xcc":
            c2 += 1
        chk(c2 == row["post_cc"], "S5 prev %s post cc" % row["start"])
    chk(int(PREV[0]["iend"], 16) == int(PREV[1]["start"], 16) and PREV[0]["post_cc"] == 0,
        "S5 seamless chain 0f1ae1c0→0f1ae240 (post_cc0)")
    chk(int(PREV[1]["iend"], 16) == B - pre, "S5 prev wall chain == pre-wall 0f1ae2a7")
    gn = R96.body_facts(int(NEXT["start"], 16))
    chk(("%08x" % gn["start"], ("%08x" % gn["iend"]), gn["iend"] - gn["start"],
         len(gn["seq"]), gn["kind"], gn["pre_cc"]) ==
        (NEXT["start"], NEXT["iend"], NEXT["size"], NEXT["count"], NEXT["kind"],
         NEXT["pre_cc"]), "S5 next extent")
    chk(gn["sha256"] == NEXT["sha256"], "S5 next sha")
    chk(rb(int(NEXT["start"], 16), 8).hex() == NEXT["head8"], "S5 next head8")
    chk(NEXT["pre_cc"] == BODY["post_cc"] == 1, "S5 wall chain BODY post_cc1==NEXT pre_cc1")
    chk(idx[14][1] == "0x" + NEXT["start"] and idx[24][1] == "0x" + NEXT["start"],
        "S5 forward target == next body 0x6f1ae2f0")
    emit("[S5] 前邻带＋后邻体＝**前邻带 2 体 {0x6f1ae1c0 [0x6f1ae1c0,0x6f1ae240) 128B/52 "
         "ret_seamless_prologue pre_cc10 sha " + PREV[0]["sha256"] + "＝e0250 L1390 负域"
         "句柄分配原语体级既档 join（OR EAX,0x80000000＝bit31 域符号位）／0x6f1ae240 "
         "[0x6f1ae240,0x6f1ae2a7) 103B/42 ret_cc9 pre_cc0 sha " + PREV[1]["sha256"] +
         "＝e0231 L1842 空闲链游标自动分配原语既档 join}**＝seamless 链（0x6f1ae1c0 "
         "post_cc0→0x6f1ae240 直连）＝0x6f1ae240 iend 0x6f1ae2a7＝pre 壁 0x6f1ae2a7 链闭合"
         "＝**后邻体 0x6f1ae2f0 [0x6f1ae2f0,0x6f1ae31a) 42B/17 ret_cc6 pre_cc1 sha " +
         NEXT["sha256"] + "＝兼双臂转发靶（i14/i24 call 0x6f1ae2f0）＝墙链闭合（本靶 "
         "post_cc1＝后邻 pre_cc1）**＝extent 级登记不展开（逐句归域窗沿留·0x6f1ae2f0 全库"
         "零在档＝本窗新登记 extent）")

    # ---- S6 全局槽节区机读汇总 ----
    emit("[S6] 全局槽节区＝0x6fbe40a8 {sec .data va0 " + GSLOT["va0"] + " vsize " +
         GSLOT["vsize"] + " off_in_sec " + GSLOT["off_in_sec"] + " rawsize " +
         GSLOT["rawsize"] + " raw_backed False}＝0x6fbe40a4 {sec .data raw_backed False}"
         "＝两槽姊妹相邻（差 4）＝零填充尾区机读（读值＝运行期态·静态不可达＝域窗沿留）")

    emit("[沿留] ①arg1/arg2/key 与域表槽转发语义＝句柄域窗沿留（本窗只钉机读形＋e0250/"
         "e0231 域表既档 join）②后邻体兼转发靶 0x6f1ae2f0 own-body 逐句（extent 本窗已钉"
         "·登记不展开·全库零在档新登记）③宿主 0x6f0fa240 own-body 逐句（extent 本窗已钉"
         "·角色 e0267b L11 既档）④槽 0x6fbe40a8/0x6fbe40a4 读方写方全谱＝域窗沿留（e0231/"
         "e0278 既档局部）⑤运行期（ecx 装载通道/虚调）＝他机承原样⑥注记六十九沿留③④⑤⑥"
         "⑦承原样＝**轮 121 沿留移交②「出站 callee 0x6f1ae2b0 own-body 逐句」就此闭合"
         "（extent 双既档 join＋27 条 SEQ＋机械解＋census 三通道 2 站＋域表 join＋全局槽对"
         "机读＋前邻带/后邻体 extent 级＋勘正两处落档不落码）**＝调度检索锚：本刀按提交哈"
         "希或台账轮 123 节「0x6f1ae2b0 own-body 就此闭合」句核落库")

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
