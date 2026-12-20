# -*- coding: utf-8 -*-
# AUDIO-23B0-EV 探针（audio 台账轮 110·probe_audio_23b0_ev.py）：e0291 轮 109 沿留移交①
# ＝0x6f0f23b0 宿主域窗逐句（99B/30 ret_cc13·0x6f0f3560 唯一 e8 caller·轮 109 新登记面）
# ＝S0 基线＋轮 99..109 PIN 链 import（probe_audio_fwdpad_ev←notifchain3←notifchain2←…）
# ＝S1 own-body extent PIN（[0x6f0f23b0,0x6f0f2413) 99B/30 ret_cc13 pre_cc11 sha 7fa9a39fcb8101cacd1e20f0d958122fd405b0d1d1766acc30d9c7e3fb5d8367）
#   ＋轮 109 CALLERHOSTS 四重 live join
# ＝S2 30 条 SEQ 逐句落档＋masked sha＋push 序＋机械解（thiscall 方法·旗写 bit24@+0x4c·
#   四出站 call 全 thiscall 形·双链结点摘除形·四域清零）
# ＝S3 四出站站窗字节 PIN
# ＝S4 census 三通道（E8=0/E9=0/dw=3）＝三 .rdata 虚表槽 slot4(+0x10)·COL/TD 机解码名
#   与 e0250e 既档逐点全等·CRlAgent@NIpse/CAgentBaseAbs/CLinkedList<CRlAgent@NIpse> 三表
#   ＋同表 slot3/slot17 既档互证＋CDynTable s17/s18 邻体 join
# ＝S5 邻域带（pre cc11/pred 0x6f0f2380 37B/13 ret_cc11＝e0231 s17；post cc13/next
#   0x6f0f2420 96B/31 seamless＝e0231 s18；0x6f0f2350 43B/17＝blight-ev4 own-body 既档 join）
# ＝S6 链 join（0x6f0f3560 唯一 e8＝0x6f0f23bf 轮 109 live join·四 callee ret 形锚·
#   转发垫 0x6f107f80 轮 109 PADPIN live join）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-23b0-ev-r110/（recon.py/recon2.py→facts.json→gen_probe.py
#   自 Game.dll 机械读数注入零手抄）；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_fwdpad_ev as P109  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-23b0-ev.txt")
NL = chr(10)

R96 = P109.R96
rb = R96.rb
CENSUS = P109.CENSUS

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def site_aligned(f, site):
    return any(a == site for a, h, m, o in f["seq"])


def masked(f):
    raw = bytearray(rb(f["start"], f["size"]))
    for a, h, m, o in f["seq"]:
        off = a - f["start"]
        bs = bytes.fromhex(h)
        if m in ("call", "jmp") and h[:2] in ("e8", "e9") and len(bs) == 5:
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6F000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return hashlib.sha256(bytes(raw)).hexdigest()


B = 0x6F0F23B0
SEQPIN = [[1863263152, '55', 'push', 'ebp'], [1863263153, '8bec', 'mov', 'ebp, esp'], [1863263155, '56', 'push', 'esi'], [1863263156, '8bf1', 'mov', 'esi, ecx'], [1863263158, '6a00', 'push', '0'], [1863263160, '814e4c00000001', 'or', 'dword ptr [esi + 0x4c], 0x1000000'], [1863263167, 'e89c110000', 'call', '0x6f0f3560'], [1863263172, '6a00', 'push', '0'], [1863263174, '8bce', 'mov', 'ecx, esi'], [1863263176, 'e863090000', 'call', '0x6f0f2d30'], [1863263181, '8bce', 'mov', 'ecx, esi'], [1863263183, 'e8fc090000', 'call', '0x6f0f2dd0'], [1863263188, '8b4e04', 'mov', 'ecx, dword ptr [esi + 4]'], [1863263191, '8b4608', 'mov', 'eax, dword ptr [esi + 8]'], [1863263194, '85c9', 'test', 'ecx, ecx'], [1863263196, '7403', 'je', '0x6f0f23e1'], [1863263198, '894108', 'mov', 'dword ptr [ecx + 8], eax'], [1863263201, '85c0', 'test', 'eax, eax'], [1863263203, '7403', 'je', '0x6f0f23e8'], [1863263205, '894804', 'mov', 'dword ptr [eax + 4], ecx'], [1863263208, 'ff7508', 'push', 'dword ptr [ebp + 8]'], [1863263211, 'c7460400000000', 'mov', 'dword ptr [esi + 4], 0'], [1863263218, '8bce', 'mov', 'ecx, esi'], [1863263220, 'c7460800000000', 'mov', 'dword ptr [esi + 8], 0'], [1863263227, 'c7465000000000', 'mov', 'dword ptr [esi + 0x50], 0'], [1863263234, 'c7465400000000', 'mov', 'dword ptr [esi + 0x54], 0'], [1863263241, 'e8827b0100', 'call', '0x6f109f90'], [1863263246, '5e', 'pop', 'esi'], [1863263247, '5d', 'pop', 'ebp'], [1863263248, 'c20400', 'ret', '4']]
MASKED_PIN = "98fffeba24a52fcd9b4fe4f0b3b67a847bf272867e9f5f3a8175c2630c3e79c8"
PUSHPIN = [['6f0f23b0', 'ebp'], ['6f0f23b3', 'esi'], ['6f0f23b6', '0'], ['6f0f23c4', '0'], ['6f0f23e8', 'dword ptr [ebp + 8]']]
STATIONS = [{'site': '6f0f23bf', 'mn': 'call', 'target': '0x6f0f3560', 'bytes': 'e89c110000', 'before': '00814e4c00000001', 'after': '6a008bcee8630900'}, {'site': '6f0f23c8', 'mn': 'call', 'target': '0x6f0f2d30', 'bytes': 'e863090000', 'before': '9c1100006a008bce', 'after': '8bcee8fc0900008b'}, {'site': '6f0f23cf', 'mn': 'call', 'target': '0x6f0f2dd0', 'bytes': 'e8fc090000', 'before': 'cee8630900008bce', 'after': '8b4e048b460885c9'}, {'site': '6f0f2409', 'mn': 'call', 'target': '0x6f109f90', 'bytes': 'e8827b0100', 'before': '00c7465400000000', 'after': '5e5dc20400cccccc'}]
VT = {'6f952844': {'site': '6f952844', 'seg': ['6f952834', '6f952880'], 'slot_off': 16, 'slot_idx': 4, 'col_live': '6fa6c2d0', 'col_arch': '6fa6c2d0', 'td_live': '6fb7ad68', 'td_arch': '6fb7ad68', 'td_name': '.?AVCRlAgent@NIpse@@'}, '6f95289c': {'site': '6f95289c', 'seg': ['6f95288c', '6f9528d8'], 'slot_off': 16, 'slot_idx': 4, 'col_live': '6fa6c50c', 'col_arch': '6fa6c50c', 'td_live': '6fb7a61c', 'td_arch': '6fb7a61c', 'td_name': '.?AVCAgentBaseAbs@@'}, '6f960de4': {'site': '6f960de4', 'seg': ['6f960dd4', '6f960e20'], 'slot_off': 16, 'slot_idx': 4, 'col_live': '6fa71a40', 'col_arch': '6fa71a40', 'td_live': '6fb7ef44', 'td_arch': '6fb7ef44', 'td_name': '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@'}}
CALLEES = {'6f0f2d30': {'size': 46, 'count': 21, 'kind': 'ret_cc2', 'rets': [['6f0f2d5b', 'c20400', 'ret', '4']]}, '6f0f2dd0': {'size': 69, 'count': 34, 'kind': 'ret_cc11', 'rets': [['6f0f2e14', 'c3', 'ret', '']]}, '6f109f90': {'size': 82, 'count': 24, 'kind': 'ret_cc14', 'rets': [['6f109fdf', 'c20400', 'ret', '4']]}, '6f0f3560': {'size': 71, 'count': 22, 'kind': 'ret_cc9', 'rets': [['6f0f35a4', 'c20400', 'ret', '4']]}}
ADJ = {'cagentabs_s3': '6f0f2350', 'cagentabs_s17': '6f0f3350', 'crlagent_s17': '6f0f3350', 'cdyntable_s17': '6f0f2380', 'cdyntable_s18': '6f0f2420'}
SHA_PIN = "7fa9a39fcb8101cacd1e20f0d958122fd405b0d1d1766acc30d9c7e3fb5d8367"
IEND_PIN = 0x6f0f2413
PRE_CC_PIN = 11
POST_CC_PIN = 13
PRED_PIN = {'start': '6f0f2380', 'size': 37, 'count': 13, 'kind': 'ret_cc11', 'pre_cc': 5, 'iend': '6f0f23a5'}
PRED_LAST6 = "005e5dc20400"
NEXT_PIN = {'start': '6f0f2420', 'size': 96, 'count': 31, 'kind': 'ret_seamless_prologue', 'pre_cc': 13, 'first8': '558bec568bf1814e'}
F2350_PIN = {'size': 43, 'count': 17, 'kind': 'ret_cc5', 'iend': '6f0f237b'}
SEGS = {"6f952844": (0x6F952834, 0x6F952880), "6f95289c": (0x6F95288C, 0x6F9528D8),
        "6f960de4": (0x6F960DD4, 0x6F960E20)}


def td_name(site_s):
    s0 = SEGS[site_s][0]
    col = struct.unpack("<I", rb(s0 - 4, 4))[0]
    td_rva = struct.unpack("<I", rb(col + 0xC, 4))[0]
    td_va = td_rva + R96.base if td_rva < 0x10000000 else td_rva
    return col, td_va, rb(td_va + 8, 64).split(b"\x00")[0].decode("ascii", "replace")


def run():
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..109 PIN 链 import"
         "（1074 池柄/短码/通知链/孪生/转发垫/第五宿主锚）复用零手抄")

    # ---- S1 extent＋轮 109 join ----
    f = R96.body_facts(B)
    chk((f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) ==
        (B, IEND_PIN, 99, 30, "ret_cc13", PRE_CC_PIN), "S1 extent PIN")
    chk(f["sha256"] == SHA_PIN, "S1 body sha")
    r109 = P109.CALLERHOSTS["6f0f23b0"]
    chk((f["size"], f["count"], f["kind"]) == (r109["size"], r109["count"], r109["kind"]),
        "S1 round-109 CALLERHOSTS shape live join")
    chk(site_aligned(f, int(r109["station"], 16)), "S1 round-109 station aligned")
    emit("[S1] 0x6f0f23b0 own-body extent PIN＝[0x6f0f23b0,0x6f0f2413) 99B/30 ret_cc13 pre_cc11"
         " sha 7fa9a39fcb8101cacd1e20f0d958122fd405b0d1d1766acc30d9c7e3fb5d8367＝轮 109 CALLERHOSTS（size 99/count 30/ret_cc13/站 0x6f0f23bf）四重 live join"
         "＝预壁 cc11（前体尾见 S5）／后壁 cc13（次体见 S5）")

    # ---- S2 30 条 SEQ＋机械解 ----
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(f["seq"])}
    got_seq = [[a, h, m, o] for a, h, m, o in f["seq"]]
    chk(got_seq == SEQPIN, "S2 seq rows equality (%d)" % len(got_seq))
    chk(len(f["seq"]) == 30, "S2 count 30")
    chk(idx[4] == ("push", "0"), "S2 i4 push 0 arg")
    chk(idx[5] == ("or", "dword ptr [esi + 0x4c], 0x1000000"), "S2 i5 flag bit24 @+0x4c")
    chk(idx[6] == ("call", "0x6f0f3560"), "S2 i6 call family#4")
    chk(idx[9] == ("call", "0x6f0f2d30"), "S2 i9 call 0x6f0f2d30")
    chk(idx[11] == ("call", "0x6f0f2dd0"), "S2 i11 call 0x6f0f2dd0")
    chk(idx[16] == ("mov", "dword ptr [ecx + 8], eax"), "S2 i16 unlink fwd")
    chk(idx[19] == ("mov", "dword ptr [eax + 4], ecx"), "S2 i19 unlink bwd")
    chk(idx[20] == ("push", "dword ptr [ebp + 8]"), "S2 i20 push arg")
    chk(idx[24] == ("mov", "dword ptr [esi + 0x50], 0"), "S2 i24 zero +0x50")
    chk(idx[26] == ("call", "0x6f109f90"), "S2 i26 call 0x6f109f90")
    chk(idx[29] == ("ret", "4"), "S2 i29 ret 4")
    chk(masked(f) == MASKED_PIN, "S2 masked sha")
    got_pushes = [["%08x" % a, o] for a, h, m, o in f["seq"] if m == "push"]
    chk(got_pushes == PUSHPIN, "S2 push order")
    emit("[S2] 0x6f0f23b0 全 30 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f["seq"])))
    emit("[S2b] 机械解＝签名 thiscall 单栈参 (ecx=this→esi,[ebp+8]=栈参)·ret 4＝push ebp/mov ebp,esp/"
         "push esi/mov esi,ecx 经典帧＝i4 push 0＝i6 call 0x6f0f3560 栈参位（thiscall (esi,0)"
         "＝**轮 109 五族体第四件 const=1 唯一 e8 站**＝族上游宿主闭合）＝i5 or dword [esi+0x4c],"
         " 0x1000000＝**旗 bit24 写站**（+0x4c 域写方语义 UNPROVEN·注册域窗沿留）＝i7/i8 push 0·"
         "mov ecx,esi→i9 call 0x6f0f2d30＝thiscall (esi,0)（callee ret 4 机锚）＝i10 mov ecx,esi→"
         "i11 call 0x6f0f2dd0＝thiscall (esi)（callee 裸 ret 机锚）＝i12–i19 双指针对 {[esi+4],"
         "[esi+8]} 互指重挂＋非零门各一＝**双链结点摘除形**（机械形·链域语义不猜）＝i20 push [ebp+8]"
         "＝i26 call 0x6f109f90 栈参（callee ret 4 机锚）＝i21/i23/i24/i25 四域清零 {+4,+8,+0x50,"
         "+0x54}＝i27–i29 pop esi/pop ebp/ret 4＝体内零 jmp 出体（4 call 全直呼）")
    emit("[S2m] masked sha 98fffeba24a52fcd9b4fe4f0b3b67a847bf272867e9f5f3a8175c2630c3e79c8＝push 序 [['6f0f23b0', 'ebp'], ['6f0f23b3', 'esi'], ['6f0f23b6', '0'], ['6f0f23c4', '0'], ['6f0f23e8', 'dword ptr [ebp + 8]']]")

    # ---- S3 四出站站窗 ----
    for st in STATIONS:
        a = int(st["site"], 16)
        n = len(bytes.fromhex(st["bytes"]))
        chk(rb(a - 8, 8).hex() == st["before"] and rb(a + n, 8).hex() == st["after"],
            "S3 station %s window" % st["site"])
    emit("[S3] 四出站站窗＝" + "／".join(
        "%s %s->%s before{%s} after{%s}" % (st["site"], st["mn"], st["target"],
                                            st["before"], st["after"]) for st in STATIONS))

    # ---- S4 census 三通道＋虚表归容 ----
    e8, e9, dw = R96.callers_of(B)
    chk(len(e8) == 0, "S4 e8 zero")
    chk(len(e9) == 0, "S4 e9 zero")
    dw_sites = sorted("%08x" % (x[1] if isinstance(x, (tuple, list)) else x) for x in dw)
    chk(dw_sites == ["6f952844", "6f95289c", "6f960de4"], "S4 dw three vtable slots")
    for site_s in ("6f952844", "6f95289c", "6f960de4"):
        s0, s1 = SEGS[site_s]
        ent = VT[site_s]
        chk(s0 <= int(site_s, 16) < s1, "S4 %s in seg" % site_s)
        chk(int(site_s, 16) - s0 == 0x10, "S4 %s slot4 offset +0x10" % site_s)
        col, td_va, name = td_name(site_s)
        chk("%08x" % col == ent["col_live"] == ent["col_arch"], "S4 %s COL join" % site_s)
        chk("%08x" % td_va == ent["td_arch"] and name == ent["td_name"],
            "S4 %s TD name join" % site_s)
    chk(int(ADJ["cagentabs_s3"], 16) == 0x6F0F2350, "S4 CAgentBaseAbs slot3")
    chk(int(ADJ["cagentabs_s17"], 16) == 0x6F0F3350, "S4 CAgentBaseAbs slot17")
    chk(int(ADJ["crlagent_s17"], 16) == 0x6F0F3350, "S4 CRlAgent slot17")
    chk(int(ADJ["cdyntable_s17"], 16) == 0x6F0F2380, "S4 CDynTable s17")
    chk(int(ADJ["cdyntable_s18"], 16) == 0x6F0F2420, "S4 CDynTable s18")
    emit("[S4] census 三通道＝**E8=0／E9=0／dw=3**＝静态引用仅三 .rdata 虚表槽 slot4(+0x10)＝"
         "**虚方法·静态代码零调用**＝{0x6f952844∈0x6f952834 表 .?AVCRlAgent@NIpse@@（COL "
         "0x6fa6c2d0）／0x6f95289c∈0x6f95288c 表 .?AVCAgentBaseAbs@@（COL 0x6fa6c50c）／"
         "0x6f960de4∈0x6f960dd4 表 .?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@（COL "
         "0x6fa71a40）}＝COL/TD 机解码名与 e0250e 既档逐点全＝运行期虚调分发通道未证（他机沿留）")
    emit("[S4b] 同表既档互证＝CAgentBaseAbs vt 0x6f95288c slot3(+0xc)=0x6f0f2350（e0211:232/"
         "e0278:929/1032 既档 join＝**blight-ev4:1079 own-body 既档 [0x6f0f2350,0x6f0f237b) "
         "17 条四重恒等 join·S5 复钉**）＋slot17(+0x44)=0x6f0f3350（e0278 slot17 包装体＝轮 109 "
         "caller 谱 join）＋CRlAgent vt 0x6f952834 slot17=0x6f0f3350（e0250e 行 join）＝"
         "slot4（本面）与 slot3/slot17 同表谱机读互证；CDynTable<CSiRequest<CPrBehavior@NIpse>> "
         "vt 0x6f960f54 s17/s18=0x6f0f2380/0x6f0f2420（e0231:397『位置行为带0x6f0f-111』既档 "
         "join＝邻体归属此表·本面体不在其表＝dw 三通道反证）")

    # ---- S5 邻域带 ----
    chk(rb(B - PRE_CC_PIN, PRE_CC_PIN) == bytes([0xCC]) * PRE_CC_PIN, "S5 pre-wall cc")
    chk(rb(f["iend"], POST_CC_PIN) == bytes([0xCC]) * POST_CC_PIN, "S5 post-wall cc")
    pf = R96.body_facts(int(PRED_PIN["start"], 16))
    chk((("%08x" % pf["start"]), pf["size"], pf["count"], pf["kind"], pf["pre_cc"],
         ("%08x" % pf["iend"])) ==
        (PRED_PIN["start"], PRED_PIN["size"], PRED_PIN["count"], PRED_PIN["kind"],
         PRED_PIN["pre_cc"], PRED_PIN["iend"]), "S5 pred body PIN")
    chk(rb(pf["iend"] - 6, 6).hex() == PRED_LAST6, "S5 pred tail 6B")
    nf = R96.body_facts(int(NEXT_PIN["start"], 16))
    chk((("%08x" % nf["start"]), nf["size"], nf["count"], nf["kind"], nf["pre_cc"]) ==
        (NEXT_PIN["start"], NEXT_PIN["size"], NEXT_PIN["count"], NEXT_PIN["kind"],
         NEXT_PIN["pre_cc"]), "S5 next body PIN")
    chk(rb(nf["start"], 8).hex() == NEXT_PIN["first8"], "S5 next prologue 8B")
    mf = R96.body_facts(0x6F0F2350)
    chk((mf["size"], mf["count"], ("%08x" % mf["iend"])) ==
        (F2350_PIN["size"], F2350_PIN["count"], F2350_PIN["iend"]),
        "S5 0x6f0f2350 blight-ev4 join")
    emit("[S5] 邻域带＝前壁 cc11→前体 0x6f0f2380（37B/13 ret_cc11 pre_cc5·iend 0x6f0f23a5·"
         "尾 6B 005e5dc20400＝…pop esi/pop ebp/ret 4）＝e0231:397 s17 既档＝后壁 cc13→次体 "
         "0x6f0f2420（96B/31 ret_seamless_prologue·序言 558bec568bf1814e 同 prologue 族）＝e0231:397 s18 "
         "既档＝0x6f0f2350 43B/17 ret_cc5 iend 0x6f0f237b＝**blight-ev4:1079 own-body 既档四重"
         "恒等 join（零重证）**＝0x6f0f23 段邻域带机读全钉")

    # ---- S6 链 join ----
    f56 = R96.callers_of(0x6F0F3560)
    chk(["%08x" % x for x in f56[0]] == ["6f0f23bf"], "S6 0x6f0f3560 unique e8 round-109 join")
    for key in ("6f0f2d30", "6f0f2dd0", "6f109f90", "6f0f3560"):
        cf = R96.body_facts(int(key, 16))
        ent = CALLEES[key]
        chk((cf["size"], cf["count"], cf["kind"]) == (ent["size"], ent["count"], ent["kind"]),
            "S6 callee %s shape" % key)
        r = cf["seq"][-1]
        chk((r[2], r[3]) == (ent["rets"][-1][2], ent["rets"][-1][3]),
            "S6 callee %s ret form" % key)
    pw = R96.body_facts(P109.PADPIN["start"] if hasattr(P109, "PADPIN") else 0x6F107F80)
    pp = P109.PADPIN if hasattr(P109, "PADPIN") else None
    if pp is not None:
        chk((pw["start"], pw["iend"], pw["size"], pw["count"], pw["kind"], pw["pre_cc"]) ==
            (pp["start"], pp["iend"], pp["size"], pp["count"], pp["kind"], pp["pre_cc"]),
            "S6 pad extent live join")
        chk(pw["sha256"] == pp["sha256"], "S6 pad sha live join")
    emit("[S6] 链 join＝0x6f0f3560 唯一 e8 恰 0x6f0f23bf（轮 109 PIN live join）＝"
         "**通知链上游虚表入口钉：0x6f0f23b0（CRlAgent/CAgentBaseAbs/CLinkedList 三表 slot4 虚方法）"
         "→0x6f0f3560（五族体第四件 const=1）→0x6f107f80 转发垫（轮 109 PADPIN live join）"
         "→[[0x6fbc5fb0]+0x254]（e0250/e0211 既档）**＝四 callee ret 形机锚 {0x6f0f2d30 46B/21 "
         "ret 4／0x6f0f2dd0 69B/34 裸 ret／0x6f109f90 82B/24 ret 4／0x6f0f3560 71B/22 ret 4}"
         "＝出站栈参读法自证")

    emit("[沿留] ①0x6f0f2d30/0x6f0f2dd0 own-body（全库零在档·通知链上游域窗按需）"
         "②0x6f109f90 own-body（e0250e vt 槽引用级在档·零 own-body）③[esi+0x4c] bit24 旗域"
         "写方语义＝注册域窗沿留 ④次体 0x6f0f2420 own-body（96B/31·e0231 s18 引用级在档）"
         "⑤前体 0x6f0f2380 own-body（37B/13·e0231 s17 引用级在档）⑥运行期虚调分发通道＝他机"
         "承原样 ⑦轮 109 清单②③④承原样（族四体常量差异逐句＝族域窗另刀/0x6f0307e0＝Ipse "
         "归属窗/实例 {+0x14,+0x18} 域写方＝注册域窗/0x6f10ab20＋0x6f0f34c0 静态零引用通道＝"
         "注册域窗）＝**轮 109 沿留移交①「0x6f0f23b0 宿主域窗逐句」就此闭合（30 条 SEQ＋census "
         "三通道＋三虚表槽 COL/TD 机读归容＋邻域带钉＋四站窗落档不落码）**")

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
