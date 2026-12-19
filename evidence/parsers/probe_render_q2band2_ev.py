# -*- coding: utf-8 -*-
# R233 探针（RENDER-Q2BAND-EV2 续棒·probe_render_q2band2_ev.py）：R231 沿留移交五件
# ＝①stub 农农场段全谱 [0x6f944690,0x6f944a8a) 43 体清单＋角色表＋dc1 后延续带沿留界钉
# ＝②'.G' tag＝全库共享分配标签串（2B·tag 表项 {名+共享指针 0x6fa5aa9c}·邻项 RTTI 形·124 站）
# ＝③池活构造源定谳＝init idx 259-278+307 活注册块（四池活 ctor {4700/46e0/46c0/46a0}·
#   dtor thunk 四副本唯 cluster1 活·余副本链死码候选·R231 沿留③销案）
# ＝④三迭代 helper 体语义＝步索引元素三元组读取原语三实例（常量差 {stride,子对象偏移}）
# ＝⑤q1 walker 0x6f1380a0 细体＝预算 10000 截断→指针带 0x6fbc6be8→qsort(比较器 0x6f1378b0
#   →共享比较核 0x6f137d50 双消费)→逐记录组切换检测+双路径 {0x6f13a780/0x6f13a5e0}+段间 flush
# ＝零桥 capstone＋PE 直读；PIN=gen_probe2.py 机械注入（零手抄）；--write 双跑＋--check 同哈希；
#   零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。世系＝R231 2658f8d9f 同会话续棒。
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2band2-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

FAILS = []
CHECKS = [0]


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000):
    seq = []
    va = start
    jcc_max = 0
    rets = []
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", jcc_max, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jcc_max, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jcc_max, rets
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            jcc_max = max(jcc_max, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, jcc_max, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jcc_max, rets
                va = nxt
                continue
            rets.append(hx(ins.address))
            if jcc_max > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jcc_max, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jcc_max, rets
            return seq, nxt, "ret_true_pad", jcc_max, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jcc_max, rets


def body(start):
    seq, iend, kind, jmax, rets = walk(start)
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq),
            "kind": kind, "seq": seq, "jcc_max": jmax, "rets": rets,
            "sha": hashlib.sha256(rb(start, iend - start)).hexdigest()}


def cstr(va, cap=48):
    raw = rb(va, cap)
    z = raw.find(b"\0")
    if z < 0:
        z = cap
    return raw[:z]


_CALLMAP = {}


def _build_callmap():
    for nm, sva, vs, ro, rs in secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        for off in range(len(blob) - 5):
            b0 = blob[off]
            if b0 == 0xE8 or b0 == 0xE9:
                rel = int.from_bytes(blob[off + 1:off + 5], "little", signed=True)
                tgt = sva + off + 5 + rel
                _CALLMAP.setdefault(tgt, [[], []])[0 if b0 == 0xE8 else 1].append(sva + off)


def e8_e9(target):
    if not _CALLMAP:
        _build_callmap()
    e8, e9 = _CALLMAP.get(target, [[], []])
    return {"e8": list(e8), "e9": list(e9)}


def dw_all(target):
    needle = int(target).to_bytes(4, "little")
    out = []
    for nm, sva, vs, ro, rs in secs:
        blob = data[ro:ro + min(vs, rs)]
        j = blob.find(needle)
        while j >= 0:
            out.append([sva + j, nm])
            j = blob.find(needle, j + 1)
    return out


def emit(s):
    sys.stdout.write(s + NL)


def check_body(key, tag):
    b = body(META4[key]["start"])
    m = META4[key]
    chk(b["size"] == m["size"] and b["count"] == m["count"],
        tag + " extent 期望 %d/%d 实测 %d/%d" % (m["size"], m["count"], b["size"], b["count"]))
    chk(b["kind"] == m["kind"], tag + " 尾形 期望 %s 实测 %s" % (m["kind"], b["kind"]))
    chk(b["sha"] == m["sha"], tag + " sha 期望 %s 实测 %s" % (m["sha"][:12], b["sha"][:12]))
    return b


def pin_seq(b, pins, tag):
    by_addr = {a: (h, m, o) for a, h, m, o in b["seq"]}
    for a, h, m, o in pins:
        got = by_addr.get(a)
        if got is None:
            chk(False, tag + " 站 0x%x 缺失" % a)
            continue
        chk(got == (h, m, o),
            tag + " 站 0x%x 期望 (%s,%s,%s) 实测 (%s,%s,%s)" % (a, h, m, o, got[0], got[1], got[2]))


BAND = [[1871988368, 10, 2, "jmp_tail_cc6", ["dtor", 1874567632]], [1871988384, 10, 2, "jmp_tail_cc6", ["dtor", 1874567612]], [1871988400, 25, 9, "ret_cc7", ["free", 1874613292, 1874322328]], [1871988432, 10, 2, "jmp_tail_cc6", ["dtor", 1874559408]], [1871988448, 10, 2, "jmp_tail_cc6", ["dtor", 1874559408]], [1871988464, 10, 2, "jmp_tail_cc6", ["dtor", 1874613392]], [1871988480, 25, 9, "ret_cc7", ["free", 1874613384, 1874311272]], [1871988512, 20, 6, "ret_cc12", ["other", 6]], [1871988544, 10, 2, "jmp_tail_cc6", ["dtor", 1874559408]], [1871988560, 10, 2, "jmp_tail_cc6", ["dtor", 1874619020]], [1871988576, 10, 2, "jmp_tail_cc6", ["dtor", 1874619000]], [1871988592, 10, 2, "jmp_tail_cc6", ["dtor", 1874618980]], [1871988608, 10, 2, "jmp_tail_cc6", ["dtor", 1874618960]], [1871988624, 10, 2, "jmp_tail_cc6", ["dtor", 1874619040]], [1871988640, 10, 2, "jmp_tail_cc6", ["dtor", 1874619204]], [1871988656, 10, 2, "jmp_tail_cc6", ["dtor", 1874619060]], [1871988672, 25, 9, "ret_cc7", ["free", 1874619196, 1874329672]], [1871988704, 168, 43, "ret_cc8", ["other", 43]], [1871988880, 10, 2, "jmp_tail_cc6", ["dtor", 1874619120]], [1871988896, 10, 2, "jmp_tail_cc6", ["dtor", 1874226740]], [1871988912, 25, 9, "ret_cc7", ["free", 1874619248, 1874311272]], [1871988944, 25, 9, "ret_cc7", ["free", 1874619232, 1874328804]], [1871988976, 10, 2, "jmp_tail_cc6", ["dtor", 1874619020]], [1871988992, 10, 2, "jmp_tail_cc6", ["dtor", 1874619000]], [1871989008, 10, 2, "jmp_tail_cc6", ["dtor", 1874618980]], [1871989024, 10, 2, "jmp_tail_cc6", ["dtor", 1874618960]], [1871989040, 25, 9, "ret_cc7", ["free", 1874619288, 1874321456]], [1871989072, 25, 9, "ret_cc7", ["free", 1874619272, 1874330512]], [1871989104, 25, 9, "ret_cc7", ["free", 1874619344, 1874328804]], [1871989136, 25, 9, "ret_cc7", ["free", 1874619312, 1874330540]], [1871989168, 25, 9, "ret_cc7", ["free", 1874619328, 1874330568]], [1871989200, 10, 2, "jmp_tail_cc6", ["dtor", 1874619020]], [1871989216, 10, 2, "jmp_tail_cc6", ["dtor", 1874619000]], [1871989232, 10, 2, "jmp_tail_cc6", ["dtor", 1874618980]], [1871989248, 10, 2, "jmp_tail_cc6", ["dtor", 1874618960]], [1871989264, 10, 2, "jmp_tail_cc6", ["dtor", 1874619040]], [1871989280, 10, 2, "jmp_tail_cc6", ["dtor", 1874619060]], [1871989296, 10, 2, "jmp_tail_cc6", ["dtor", 1874559408]], [1871989312, 10, 2, "jmp_tail_cc6", ["dtor", 1874619020]], [1871989328, 10, 2, "jmp_tail_cc6", ["dtor", 1874619000]], [1871989344, 10, 2, "jmp_tail_cc6", ["dtor", 1874618980]], [1871989360, 10, 2, "jmp_tail_cc6", ["dtor", 1874618960]], [1871989376, 25, 9, "ret_cc7", ["free", 1874699512, 1874311272]]]
BAND_CONT = [[1871989408, 10, 2], [1871989424, 10, 2], [1871989440, 10, 2], [1871989456, 25, 9], [1871989488, 81, 20], [1871989584, 81, 20], [1871989680, 81, 20], [1871989776, 10, 2], [1871989792, 10, 2], [1871989808, 81, 20], [1871989904, 81, 20], [1871990000, 168, 43], [1871990176, 81, 20]]
TAG_RAW = "2e470000"
TAG_REFS_N = 118
TAG_SENTINELS = [["0x6f94493e", "stub_930 push \u573a"], ["0x6f133fe4", "\u60f0\u6027\u5bbf\u4e3b 133f00 \u57df\u5185"]]
TAG_NEIGHBORS = {"0x6fb7e000": "st@@", "0x6fb7e008": "���o", "0x6fb7e010": ".?AVC2Vector@NTempest@@", "0x6fb7e014": "C2Vector@NTempest@@", "0x6fb7e018": "ctor@NTempest@@", "0x6fb7e01c": "@NTempest@@", "0x6fb7e020": "mpest@@", "0x6fb7e024": "t@@", "0x6fb7e028": "���o", "0x6fb7e030": ".G", "0x6fb7e034": "���o", "0x6fb7e03c": ".PAUIGXUTEXTLINE@@", "0x6fb7e040": "IGXUTEXTLINE@@", "0x6fb7e044": "TEXTLINE@@", "0x6fb7e048": "LINE@@", "0x6fb7e04c": "@@", "0x6fb7e050": "���o", "0x6fb7e058": ".?AUTEXTURECACHEROW@@", "0x6fb7e05c": "TEXTURECACHEROW@@", "0x6fb7e060": "URECACHEROW@@", "0x6fb7e064": "ACHEROW@@", "0x6fb7e068": "ROW@@", "0x6fb7e070": "���o", "0x6fb7e078": ".?AV?$TSExplicitList@UGL", "0x6fb7e07c": "?$TSExplicitList@UGLYPHB"}
LIVE_CTORS = {"0x6fbc6a50": ["r_6f004700", 262], "0x6fbc6a64": ["r_6f0046e0", 263], "0x6fbc6a78": ["r_6f0046c0", 264], "0x6fbc6a8c": ["r_6f0046a0", 265]}
INIT_REG = {"r_6f004630": 259, "r_6f004650": 260, "r_6f004690": 261, "r_6f004700": 262, "r_6f0046c0": 264, "r_6f0046a0": 265, "r_6f004720": 266, "r_6f004790": 268, "r_6f0047b0": 269, "r_6f0047d0": 271, "r_6f004740": 272, "r_6f004800": 273, "r_6f0047f0": 274, "r_6f0048a0": 275, "r_6f0048b0": 276, "r_6f004890": 277, "r_6f0049a0": 278, "r_6f004a40": 307, "r_6f0046e0": 263}
DEAD_COPIES = ["r_6f004810", "r_6f004830", "r_6f004870", "r_6f0048c0", "r_6f0048e0", "r_6f004920", "r_6f004940", "r_6f004960", "r_6f0049c0", "r_6f0049e0", "r_6f004a20"]
DW_PAIRS = {"0x6f944700": ["0x6f003381"], "0x6f9447c0": ["0x6f004781"], "0x6f9448b0": ["0x6f0047f1"], "0x6f944930": ["0x6f133f67"], "0x6f944950": ["0x6f133f2b"], "0x6f944970": ["0x6f004891"], "0x6f944990": ["0x6f0048a1"], "0x6f9449b0": ["0x6f0048b1"], "0x6f944a80": ["0x6f13c407"], "0x6f944ad0": ["0x6f004aa1"], "0x6f9447e0": ["0x6f00479b"], "0x6f944cf0": ["0x6f004b9b"]}
HELPER_CONSTS = {"iter_777cc0": [424, 104], "iter_777d00": [392, 96], "iter_777d80": [364, 112]}
CORE_CALLERS = [[1863547069, "cmp_78b0 \u5185@0x6f1378bd"], [1863547316, "q2 \u6bd4\u8f83\u5668 0x6f1378d0 \u57df\u5185(E-0274 \u4e8b\u5b9e\u2463 \u65e2\u6863)"]]
META4 = {"cmp_78b0": {"start": 1863547056, "iend": 1863547084, "size": 28, "count": 13, "kind": "ret_cc4", "sha": "038f0a22179473a119ea9d6b0bb099794887370f0917bc0e7dca7999d36337e5", "jcc_max": 0, "rets": ["0x6f1378cb"]}, "path_a780": {"start": 1863559040, "iend": 1863559201, "size": 161, "count": 50, "kind": "ret_cc15", "sha": "8ef79b627d1aff725be444f799b3c070a904364b7fa942bc91cfd27ae508b7a0", "jcc_max": 1863559195, "rets": ["0x6f13a81e"]}, "path_a5e0": {"start": 1863558624, "iend": 1863558918, "size": 294, "count": 88, "kind": "ret_cc10", "sha": "50ef1ff35b265991368e1e60a9ca84fc04794b21e1eb462a843b90282751b23d", "jcc_max": 1863558909, "rets": ["0x6f13a703"]}, "flush_a9b0": {"start": 1863559600, "iend": 1863559791, "size": 191, "count": 58, "kind": "ret_cc1", "sha": "a8de6d568928ac9dab62e69879700893c63a854080fc121edbcb8bd6eff79b7d", "jcc_max": 1863559774, "rets": ["0x6f13aa6e"]}, "core_137d50": {"start": 1863548240, "iend": 1863548624, "size": 384, "count": 179, "kind": "ret_true_pad", "sha": "2adddc7f983b7fe40d6a6438a88e614b9a998ff69914c5b328dc21f9f8fa9f62", "jcc_max": 1863548604, "rets": ["0x6f137d88", "0x6f137da3", "0x6f137e00", "0x6f137e2c", "0x6f137e3f", "0x6f137e4c", "0x6f137e67", "0x6f137ebb", "0x6f137ecf"]}, "x_13a710": {"start": 1863558928, "iend": 1863559038, "size": 110, "count": 40, "kind": "ret_cc2", "sha": "342c1b321ac062a53e9f6f82c6dbab0a2a836bf9bd6fe2f0d1f551634e4a2e6a", "jcc_max": 1863559029, "rets": ["0x6f13a77b"]}, "x_13a510": {"start": 1863558416, "iend": 1863558621, "size": 205, "count": 63, "kind": "ret_cc3", "sha": "7e735cf45ebe19409afc4a923428932262b5eab52429a573324d6673595072b6", "jcc_max": 1863558589, "rets": ["0x6f13a598", "0x6f13a5ba", "0x6f13a5da"]}, "x_13ac70": {"start": 1863560304, "iend": 1863560463, "size": 159, "count": 75, "kind": "ret_cc1", "sha": "7d84a0cbd4fb00a3ec8e3f00bb6fa55b8f7be8d385ba281303c489baceb5d5c0", "jcc_max": 1863560454, "rets": ["0x6f13ac88", "0x6f13acf2", "0x6f13ad0e"]}, "x_13a4a0": {"start": 1863558304, "iend": 1863558404, "size": 100, "count": 41, "kind": "ret_cc12", "sha": "ba6e52ebf96897156eee492845e5a4ee8b5c14da6232278313cc0d39aeb92bcd", "jcc_max": 0, "rets": ["0x6f13a501"]}, "x_13a180": {"start": 1863557504, "iend": 1863558017, "size": 513, "count": 163, "kind": "ret_cc15", "sha": "cfdc89e4657edaf8559f5b2bc573e4aa1abdccb1eeb864e91314803890e04118", "jcc_max": 1863558003, "rets": ["0x6f13a37e"]}, "x_1289f0": {"start": 1863485936, "iend": 1863486079, "size": 143, "count": 59, "kind": "ret_cc1", "sha": "c7d7128ced2fdbf6cdd560618104626d1ebd02803fd62340c0b177b80d38992b", "jcc_max": 1863486071, "rets": ["0x6f128a7c"]}, "r_6f004700": {"start": 1862289152, "iend": 1862289181, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "919cd06d228c28bdb6b66a0812a4b1cfc1c0d53cb1124134f80e24f07d8b78ea"}, "r_6f0046a0": {"start": 1862289056, "iend": 1862289085, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "5c0e10452453d85db9cd391ca08dacb30515a7a41551effc009a03b975978999"}, "r_6f0046c0": {"start": 1862289088, "iend": 1862289120, "size": 32, "count": 8, "kind": "ret_true_pad", "sha": "0ac2f60d73a2b57d76a314bfa33af8ffef2eb4ebd7d438fb70a7519c217cfffd"}, "r_6f0046e0": {"start": 1862289120, "iend": 1862289149, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "4b2df03cd57f76a78c5fc8e192e6c64ef8a6dcef3c263a061017661a9f9d7a46", "jcc_max": 0, "rets": ["0x6f0046fc"]}, "r_6f004630": {"start": 1862288944, "iend": 1862288969, "size": 25, "count": 4, "kind": "ret_cc7", "sha": "f75a3098b1ea3d269d314e7f8b46e8896abb503f35228483596bde4b2c26c4cc"}, "r_6f004650": {"start": 1862288976, "iend": 1862289025, "size": 49, "count": 16, "kind": "ret_cc15", "sha": "c50398b1020432ca14edb29dbd44bec083a995c258145358d3f737b9993b23a1"}, "r_6f004690": {"start": 1862289040, "iend": 1862289055, "size": 15, "count": 3, "kind": "jmp_tail_cc1", "sha": "94fdf922a81d2ace7c0d8914adc9ba750a4bcd36f19dce505beebcaf806b3d67"}, "r_6f004720": {"start": 1862289184, "iend": 1862289213, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "681099d9d03c852ff4feeface214ecd56c3e8a65bc29cba9a65475f6b465163b"}, "r_6f004790": {"start": 1862289296, "iend": 1862289318, "size": 22, "count": 6, "kind": "ret_cc10", "sha": "7fdf065821a0e9c0324e22813e6fe2f19a8c76d3be01129c6007e9e19475c2fc"}, "r_6f0049a0": {"start": 1862289824, "iend": 1862289849, "size": 25, "count": 4, "kind": "ret_cc7", "sha": "b72542caf383d5d186651380c1f6337c402b60f9ffb002ae054e0c92a83288b0"}, "r_6f004a40": {"start": 1862289984, "iend": 1862290013, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "9d5b95f1c469c982f219d74e3132b9e954270566cba8d0ee5b21cc570d5db5f7"}, "r_6f0047f0": {"start": 1862289392, "iend": 1862289404, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "719140c320ebb43f3270704214a6db2c40a4119dd50e4ecbea3a82288306b893"}, "r_6f004800": {"start": 1862289408, "iend": 1862289420, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "ac35af4df6776764625841819388f89b4cba02e953804e330560983b41ce82b3"}, "r_6f004890": {"start": 1862289552, "iend": 1862289564, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "f4585967ea89f866c69fade099919864c0fd6649ac0fbdd99da04a84fa5dd593"}, "r_6f0048a0": {"start": 1862289568, "iend": 1862289580, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "dab0455cba67919041015ae34a445eb96594e82358f6c095ebf0999b3c9acf4f"}, "r_6f0048b0": {"start": 1862289584, "iend": 1862289596, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "0a8395372acebfb2b201704fd6e4e673079f46950c5d977a3e645d9dc2995597"}, "b_6f944700": {"start": 1871988480, "iend": 1871988505, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "42d470cb76a3c7fffce68051fb187bcf12d206241bb9f2d67f541dcaad9c8249", "jcc_max": 1871988504, "rets": ["0x6f944718"]}, "b_6f9447c0": {"start": 1871988672, "iend": 1871988697, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "8e3ebcdc2c55fdaf8f18029ae4db9285220d4d808d77682d077922aa4eb67a76", "jcc_max": 1871988696, "rets": ["0x6f9447d8"]}, "b_6f9448b0": {"start": 1871988912, "iend": 1871988937, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "e2bcc198a2f3ca16964ba7f5101eca86c00065678a24bbfbf47715b95abb7ec3", "jcc_max": 1871988936, "rets": ["0x6f9448c8"]}, "b_6f944a80": {"start": 1871989376, "iend": 1871989401, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "3042b187f79b16996e217bd1e9c47229bbf17ed788d5a4945bc69e184be95b2e", "jcc_max": 1871989400, "rets": ["0x6f944a98"]}, "b_6f944ad0": {"start": 1871989456, "iend": 1871989481, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "719b60d84b234dd5aebe045258d520570cac0a30a37d341877aba684ea942657", "jcc_max": 1871989480, "rets": ["0x6f944ae8"]}, "b_6f944720": {"start": 1871988512, "iend": 1871988532, "size": 20, "count": 6, "kind": "ret_cc12", "sha": "e06972a69d852ae5c6f54ecae8c537d8b8c7c3fba389b398c8440346de125e9f", "jcc_max": 0, "rets": ["0x6f944733"]}, "r_6f004810": {"start": 1862289424, "iend": 1862289453, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "f1c31ac423e688ce06a0cb2a5c514dfc4e7e56b2391b7b8053ad0e22633f1d1c"}, "r_6f004830": {"start": 1862289456, "iend": 1862289488, "size": 32, "count": 8, "kind": "ret_true_pad", "sha": "0296706eed6ea5da7703cddea7f507c8ee0b215116b4546125f27c7406dccf41"}, "r_6f004870": {"start": 1862289520, "iend": 1862289549, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "e88a20e2211a71849cbeafd44d47966f2ba238f90c718344a5cae1305877fb84"}, "r_6f0048c0": {"start": 1862289600, "iend": 1862289629, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "3f71f5bb257b1b0d6eecf0ac8f8d04619ae5d78e5762da5cf535ec0f57521b60"}, "r_6f0048e0": {"start": 1862289632, "iend": 1862289664, "size": 32, "count": 8, "kind": "ret_true_pad", "sha": "378e098f28c034a49f9fd8638d1527f4cce936d340f720afc86e78291aa07386"}, "r_6f004920": {"start": 1862289696, "iend": 1862289725, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "4f7b0685946c9e01d51c2c338eb626a29a0ea6db750757ea012339d6d871e8e0"}, "r_6f004940": {"start": 1862289728, "iend": 1862289757, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "19b3939b65ebeb532299a70f4ffd6b7a06566535fffd7c2f2dabb16307589567"}, "r_6f004960": {"start": 1862289760, "iend": 1862289792, "size": 32, "count": 8, "kind": "ret_true_pad", "sha": "9e51b2a7f9c7bdc6bf03764e540907006e375fd92b2125567909f8e225a321ab"}, "r_6f0049c0": {"start": 1862289856, "iend": 1862289885, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "44c73ae22144160f04ab5b0b0ba9ec6b3c064191299bb2209eabbb22895fefef"}, "r_6f0049e0": {"start": 1862289888, "iend": 1862289920, "size": 32, "count": 8, "kind": "ret_true_pad", "sha": "2f23d517994c016d7e2ca9a7938acbd327321d87e445c807e67a17b4c9da1336"}, "r_6f004a20": {"start": 1862289952, "iend": 1862289981, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "85b119d6f1d67db7753cd99ec262728d6029499b30a2cce572db3f2e669837b1"}, "q1walker": {"start": 1863549088, "iend": 1863549449, "size": 361, "count": 117, "kind": "ret_cc7", "sha": "020c50a314b25edd407e5720a644b72c1dc59c0313da9724ec3d15f487635978", "jcc_max": 1863549445, "rets": ["0x6f138208"]}, "iter_777cc0": {"start": 1870101696, "iend": 1870101752, "size": 56, "count": 17, "kind": "ret_cc8", "sha": "887bd05e60b345938530413c8ff3c3406fb9e340e5c7172d3c63e4551a5d633e", "jcc_max": 0, "rets": ["0x6f777cf5"]}, "iter_777d00": {"start": 1870101760, "iend": 1870101816, "size": 56, "count": 17, "kind": "ret_cc8", "sha": "70041c4ed40abe597788952990d89a3d76497bd8a2a1f46e2bf07751f35124b2", "jcc_max": 0, "rets": ["0x6f777d35"]}, "iter_777d80": {"start": 1870101888, "iend": 1870101944, "size": 56, "count": 17, "kind": "ret_cc8", "sha": "3a2b71c1b50e10204cb0e151bd76de7cb908ecbe215f6b069ef5874e9a40f7c4", "jcc_max": 0, "rets": ["0x6f777db5"]}}
SEQ4 = {"q1walker": [[1863549088, "55", "push", "ebp"], [1863549089, "8bec", "mov", "ebp, esp"], [1863549091, "a1ac6bbc6f", "mov", "eax, dword ptr [0x6fbc6bac]"], [1863549096, "83ec10", "sub", "esp, 0x10"], [1863549099, "85c0", "test", "eax, eax"], [1863549101, "0f8452010000", "je", "0x6f138205"], [1863549107, "8b0db06bbc6f", "mov", "ecx, dword ptr [0x6fbc6bb0]"], [1863549113, "ba10270000", "mov", "edx, 0x2710"], [1863549118, "3bc2", "cmp", "eax, edx"], [1863549120, "0f42d0", "cmovb", "edx, eax"], [1863549123, "33c0", "xor", "eax, eax"], [1863549125, "8915a06bbc6f", "mov", "dword ptr [0x6fbc6ba0], edx"], [1863549131, "85d2", "test", "edx, edx"], [1863549133, "7410", "je", "0x6f1380df"], [1863549135, "90", "nop", ""], [1863549136, "890c85e86bbc6f", "mov", "dword ptr [eax*4 + 0x6fbc6be8], ecx"], [1863549143, "40", "inc", "eax"], [1863549144, "83c114", "add", "ecx, 0x14"], [1863549147, "3bc2", "cmp", "eax, edx"], [1863549149, "72f1", "jb", "0x6f1380d0"], [1863549151, "53", "push", "ebx"], [1863549152, "56", "push", "esi"], [1863549153, "68b078136f", "push", "0x6f1378b0"], [1863549158, "6a04", "push", "4"], [1863549160, "52", "push", "edx"], [1863549161, "68e86bbc6f", "push", "0x6fbc6be8"], [1863549166, "ff152ce4946f", "call", "dword ptr [0x6f94e42c]"], [1863549172, "a1e86bbc6f", "mov", "eax, dword ptr [0x6fbc6be8]"], [1863549177, "83c410", "add", "esp, 0x10"], [1863549180, "33db", "xor", "ebx, ebx"], [1863549182, "895df8", "mov", "dword ptr [ebp - 8], ebx"], [1863549185, "895dfc", "mov", "dword ptr [ebp - 4], ebx"], [1863549188, "8b7010", "mov", "esi, dword ptr [eax + 0x10]"], [1863549191, "8bce", "mov", "ecx, esi"], [1863549193, "e8a2b3faff", "call", "0x6f0e34b0"], [1863549198, "33c0", "xor", "eax, eax"], [1863549200, "8945f4", "mov", "dword ptr [ebp - 0xc], eax"], [1863549203, "3905a06bbc6f", "cmp", "dword ptr [0x6fbc6ba0], eax"], [1863549209, "0f86c7000000", "jbe", "0x6f1381e6"], [1863549215, "57", "push", "edi"], [1863549216, "833dd0a4bd6f00", "cmp", "dword ptr [0x6fbda4d0], 0"], [1863549223, "8b3c85e86bbc6f", "mov", "edi, dword ptr [eax*4 + 0x6fbc6be8]"], [1863549230, "8b0f", "mov", "ecx, dword ptr [edi]"], [1863549232, "8b510c", "mov", "edx, dword ptr [ecx + 0xc]"], [1863549235, "8955f0", "mov", "dword ptr [ebp - 0x10], edx"], [1863549238, "741a", "je", "0x6f138152"], [1863549240, "3b55f8", "cmp", "edx, dword ptr [ebp - 8]"], [1863549243, "7515", "jne", "0x6f138152"], [1863549245, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1863549248, "3b4708", "cmp", "eax, dword ptr [edi + 8]"], [1863549251, "750d", "jne", "0x6f138152"], [1863549253, "83ba0401000000", "cmp", "dword ptr [edx + 0x104], 0"], [1863549260, "7504", "jne", "0x6f138152"], [1863549262, "33d2", "xor", "edx, edx"], [1863549264, "eb05", "jmp", "0x6f138157"], [1863549266, "ba01000000", "mov", "edx, 1"], [1863549271, "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"], [1863549274, "8945f8", "mov", "dword ptr [ebp - 8], eax"], [1863549277, "8b4704", "mov", "eax, dword ptr [edi + 4]"], [1863549280, "83e003", "and", "eax, 3"], [1863549283, "8955fc", "mov", "dword ptr [ebp - 4], edx"], [1863549286, "3c03", "cmp", "al, 3"], [1863549288, "7510", "jne", "0x6f13817a"], [1863549290, "52", "push", "edx"], [1863549291, "ff7708", "push", "dword ptr [edi + 8]"], [1863549294, "8bd1", "mov", "edx, ecx"], [1863549296, "8b4df8", "mov", "ecx, dword ptr [ebp - 8]"], [1863549299, "e808260000", "call", "0x6f13a780"], [1863549304, "eb35", "jmp", "0x6f1381af"], [1863549306, "85db", "test", "ebx, ebx"], [1863549308, "751b", "jne", "0x6f138199"], [1863549310, "8b4f10", "mov", "ecx, dword ptr [edi + 0x10]"], [1863549313, "8d5314", "lea", "edx, [ebx + 0x14]"], [1863549316, "8b06", "mov", "eax, dword ptr [esi]"], [1863549318, "3b01", "cmp", "eax, dword ptr [ecx]"], [1863549320, "750f", "jne", "0x6f138199"], [1863549322, "83c604", "add", "esi, 4"], [1863549325, "83c104", "add", "ecx, 4"], [1863549328, "83ea04", "sub", "edx, 4"], [1863549331, "73ef", "jae", "0x6f138184"], [1863549333, "33c0", "xor", "eax, eax"], [1863549335, "eb05", "jmp", "0x6f13819e"], [1863549337, "b801000000", "mov", "eax, 1"], [1863549342, "ff75fc", "push", "dword ptr [ebp - 4]"], [1863549345, "8b17", "mov", "edx, dword ptr [edi]"], [1863549347, "8b4df8", "mov", "ecx, dword ptr [ebp - 8]"], [1863549350, "50", "push", "eax"], [1863549351, "ff7708", "push", "dword ptr [edi + 8]"], [1863549354, "e831240000", "call", "0x6f13a5e0"], [1863549359, "8b4704", "mov", "eax, dword ptr [edi + 4]"], [1863549362, "33db", "xor", "ebx, ebx"], [1863549364, "8b7710", "mov", "esi, dword ptr [edi + 0x10]"], [1863549367, "83e003", "and", "eax, 3"], [1863549370, "3c03", "cmp", "al, 3"], [1863549372, "8b45f0", "mov", "eax, dword ptr [ebp - 0x10]"], [1863549375, "8945f8", "mov", "dword ptr [ebp - 8], eax"], [1863549378, "8b4708", "mov", "eax, dword ptr [edi + 8]"], [1863549381, "0f94c3", "sete", "bl"], [1863549384, "33c9", "xor", "ecx, ecx"], [1863549386, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1863549389, "e8de270000", "call", "0x6f13a9b0"], [1863549394, "8b45f4", "mov", "eax, dword ptr [ebp - 0xc]"], [1863549397, "40", "inc", "eax"], [1863549398, "8945f4", "mov", "dword ptr [ebp - 0xc], eax"], [1863549401, "3b05a06bbc6f", "cmp", "eax, dword ptr [0x6fbc6ba0]"], [1863549407, "0f823bffffff", "jb", "0x6f138120"], [1863549413, "5f", "pop", "edi"], [1863549414, "833dd4a4bd6f00", "cmp", "dword ptr [0x6fbda4d4], 0"], [1863549421, "5e", "pop", "esi"], [1863549422, "5b", "pop", "ebx"], [1863549423, "7414", "je", "0x6f138205"], [1863549425, "e84ab4faff", "call", "0x6f0e3640"], [1863549430, "e875b4faff", "call", "0x6f0e3670"], [1863549435, "c705d4a4bd6f00000000", "mov", "dword ptr [0x6fbda4d4], 0"], [1863549445, "8be5", "mov", "esp, ebp"], [1863549447, "5d", "pop", "ebp"], [1863549448, "c3", "ret", ""]], "iter_777cc0": [[1870101696, "55", "push", "ebp"], [1870101697, "8bec", "mov", "ebp, esp"], [1870101699, "8b4144", "mov", "eax, dword ptr [ecx + 0x44]"], [1870101702, "69caa8010000", "imul", "ecx, edx, 0x1a8"], [1870101708, "8b4068", "mov", "eax, dword ptr [eax + 0x68]"], [1870101711, "8b8408a8000000", "mov", "eax, dword ptr [eax + ecx + 0xa8]"], [1870101718, "8d0c40", "lea", "ecx, [eax + eax*2]"], [1870101721, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1870101724, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101727, "f30f7e0488", "movq", "xmm0, qword ptr [eax + ecx*4]"], [1870101732, "8d0488", "lea", "eax, [eax + ecx*4]"], [1870101735, "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"], [1870101738, "660fd601", "movq", "qword ptr [ecx], xmm0"], [1870101742, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101745, "894108", "mov", "dword ptr [ecx + 8], eax"], [1870101748, "5d", "pop", "ebp"], [1870101749, "c20800", "ret", "8"]], "iter_777d00": [[1870101760, "55", "push", "ebp"], [1870101761, "8bec", "mov", "ebp, esp"], [1870101763, "8b4144", "mov", "eax, dword ptr [ecx + 0x44]"], [1870101766, "69ca88010000", "imul", "ecx, edx, 0x188"], [1870101772, "8b4060", "mov", "eax, dword ptr [eax + 0x60]"], [1870101775, "8b8408a8000000", "mov", "eax, dword ptr [eax + ecx + 0xa8]"], [1870101782, "8d0c40", "lea", "ecx, [eax + eax*2]"], [1870101785, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1870101788, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101791, "f30f7e0488", "movq", "xmm0, qword ptr [eax + ecx*4]"], [1870101796, "8d0488", "lea", "eax, [eax + ecx*4]"], [1870101799, "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"], [1870101802, "660fd601", "movq", "qword ptr [ecx], xmm0"], [1870101806, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101809, "894108", "mov", "dword ptr [ecx + 8], eax"], [1870101812, "5d", "pop", "ebp"], [1870101813, "c20800", "ret", "8"]], "iter_777d80": [[1870101888, "55", "push", "ebp"], [1870101889, "8bec", "mov", "ebp, esp"], [1870101891, "8b4144", "mov", "eax, dword ptr [ecx + 0x44]"], [1870101894, "69ca6c010000", "imul", "ecx, edx, 0x16c"], [1870101900, "8b4070", "mov", "eax, dword ptr [eax + 0x70]"], [1870101903, "8b8408a8000000", "mov", "eax, dword ptr [eax + ecx + 0xa8]"], [1870101910, "8d0c40", "lea", "ecx, [eax + eax*2]"], [1870101913, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1870101916, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101919, "f30f7e0488", "movq", "xmm0, qword ptr [eax + ecx*4]"], [1870101924, "8d0488", "lea", "eax, [eax + ecx*4]"], [1870101927, "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"], [1870101930, "660fd601", "movq", "qword ptr [ecx], xmm0"], [1870101934, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101937, "894108", "mov", "dword ptr [ecx + 8], eax"], [1870101940, "5d", "pop", "ebp"], [1870101941, "c20800", "ret", "8"]], "cmp_78b0": [[1863547056, "55", "push", "ebp"], [1863547057, "8bec", "mov", "ebp, esp"], [1863547059, "8b550c", "mov", "edx, dword ptr [ebp + 0xc]"], [1863547062, "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"], [1863547065, "8b12", "mov", "edx, dword ptr [edx]"], [1863547067, "8b09", "mov", "ecx, dword ptr [ecx]"], [1863547069, "e88e040000", "call", "0x6f137d50"], [1863547074, "f7d8", "neg", "eax"], [1863547076, "1bc0", "sbb", "eax, eax"], [1863547078, "83e0fe", "and", "eax, 0xfffffffe"], [1863547081, "40", "inc", "eax"], [1863547082, "5d", "pop", "ebp"], [1863547083, "c3", "ret", ""]], "path_a780": [[1863559040, "55", "push", "ebp"], [1863559041, "8bec", "mov", "ebp, esp"], [1863559043, "83ec30", "sub", "esp, 0x30"], [1863559046, "53", "push", "ebx"], [1863559047, "56", "push", "esi"], [1863559048, "8b720c", "mov", "esi, dword ptr [edx + 0xc]"], [1863559051, "57", "push", "edi"], [1863559052, "56", "push", "esi"], [1863559053, "8bf9", "mov", "edi, ecx"], [1863559055, "e87cfdffff", "call", "0x6f13a510"], [1863559060, "8b9608010000", "mov", "edx, dword ptr [esi + 0x108]"], [1863559066, "8bcf", "mov", "ecx, edi"], [1863559068, "8b4730", "mov", "eax, dword ptr [edi + 0x30]"], [1863559071, "8b1c90", "mov", "ebx, dword ptr [eax + edx*4]"], [1863559074, "8bd3", "mov", "edx, ebx"], [1863559076, "e8c7040000", "call", "0x6f13ac70"], [1863559081, "85c0", "test", "eax, eax"], [1863559083, "7412", "je", "0x6f13a7bf"], [1863559085, "ff750c", "push", "dword ptr [ebp + 0xc]"], [1863559088, "8bd6", "mov", "edx, esi"], [1863559090, "8bcf", "mov", "ecx, edi"], [1863559092, "ff7508", "push", "dword ptr [ebp + 8]"], [1863559095, "53", "push", "ebx"], [1863559096, "e8e3fcffff", "call", "0x6f13a4a0"], [1863559101, "eb27", "jmp", "0x6f13a7e6"], [1863559103, "833dd4a4bd6f00", "cmp", "dword ptr [0x6fbda4d4], 0"], [1863559110, "7414", "je", "0x6f13a7dc"], [1863559112, "e8738efaff", "call", "0x6f0e3640"], [1863559117, "e89e8efaff", "call", "0x6f0e3670"], [1863559122, "c705d4a4bd6f00000000", "mov", "dword ptr [0x6fbda4d4], 0"], [1863559132, "53", "push", "ebx"], [1863559133, "8bd6", "mov", "edx, esi"], [1863559135, "8bcf", "mov", "ecx, edi"], [1863559137, "e89af9ffff", "call", "0x6f13a180"], [1863559142, "83be0401000000", "cmp", "dword ptr [esi + 0x104], 0"], [1863559149, "5f", "pop", "edi"], [1863559150, "5e", "pop", "esi"], [1863559151, "5b", "pop", "ebx"], [1863559152, "7529", "jne", "0x6f13a81b"], [1863559154, "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], [1863559161, "8d4dd0", "lea", "ecx, [ebp - 0x30]"], [1863559164, "0f1145d0", "movups", "xmmword ptr [ebp - 0x30], xmm0"], [1863559168, "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], [1863559175, "0f1145e0", "movups", "xmmword ptr [ebp - 0x20], xmm0"], [1863559179, "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], [1863559186, "0f1145f0", "movups", "xmmword ptr [ebp - 0x10], xmm0"], [1863559190, "e8c591faff", "call", "0x6f0e39e0"], [1863559195, "8be5", "mov", "esp, ebp"], [1863559197, "5d", "pop", "ebp"], [1863559198, "c20800", "ret", "8"]], "path_a5e0": [[1863558624, "55", "push", "ebp"], [1863558625, "8bec", "mov", "ebp, esp"], [1863558627, "83ec3c", "sub", "esp, 0x3c"], [1863558630, "53", "push", "ebx"], [1863558631, "56", "push", "esi"], [1863558632, "8b720c", "mov", "esi, dword ptr [edx + 0xc]"], [1863558635, "8bd9", "mov", "ebx, ecx"], [1863558637, "57", "push", "edi"], [1863558638, "56", "push", "esi"], [1863558639, "8975f8", "mov", "dword ptr [ebp - 8], esi"], [1863558642, "e819ffffff", "call", "0x6f13a510"], [1863558647, "8b9608010000", "mov", "edx, dword ptr [esi + 0x108]"], [1863558653, "8bcb", "mov", "ecx, ebx"], [1863558655, "8b4330", "mov", "eax, dword ptr [ebx + 0x30]"], [1863558658, "6b75082c", "imul", "esi, dword ptr [ebp + 8], 0x2c"], [1863558662, "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"], [1863558669, "8b0490", "mov", "eax, dword ptr [eax + edx*4]"], [1863558672, "8b55f8", "mov", "edx, dword ptr [ebp - 8]"], [1863558675, "8945f4", "mov", "dword ptr [ebp - 0xc], eax"], [1863558678, "8b7838", "mov", "edi, dword ptr [eax + 0x38]"], [1863558681, "8d45fc", "lea", "eax, [ebp - 4]"], [1863558684, "50", "push", "eax"], [1863558685, "8b4710", "mov", "eax, dword ptr [edi + 0x10]"], [1863558688, "ff74061c", "push", "dword ptr [esi + eax + 0x1c]"], [1863558692, "e8a7d5ffff", "call", "0x6f137bd0"], [1863558697, "ff7510", "push", "dword ptr [ebp + 0x10]"], [1863558700, "8b55f8", "mov", "edx, dword ptr [ebp - 8]"], [1863558703, "8bcb", "mov", "ecx, ebx"], [1863558705, "ff7508", "push", "dword ptr [ebp + 8]"], [1863558708, "57", "push", "edi"], [1863558709, "ff75f4", "push", "dword ptr [ebp - 0xc]"], [1863558712, "e8d3000000", "call", "0x6f13a710"], [1863558717, "e88e90faff", "call", "0x6f0e36d0"], [1863558722, "8b9394000000", "mov", "edx, dword ptr [ebx + 0x94]"], [1863558728, "b903000000", "mov", "ecx, 3"], [1863558733, "83e204", "and", "edx, 4"], [1863558736, "e88b90faff", "call", "0x6f0e36e0"], [1863558741, "8b4710", "mov", "eax, dword ptr [edi + 0x10]"], [1863558744, "51", "push", "ecx"], [1863558745, "8bcc", "mov", "ecx, esp"], [1863558747, "f644062001", "test", "byte ptr [esi + eax + 0x20], 1"], [1863558752, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"], [1863558755, "8901", "mov", "dword ptr [ecx], eax"], [1863558757, "741d", "je", "0x6f13a684"], [1863558759, "b902000000", "mov", "ecx, 2"], [1863558764, "e89f90faff", "call", "0x6f0e3710"], [1863558769, "0fb645ff", "movzx", "eax, byte ptr [ebp - 1]"], [1863558773, "51", "push", "ecx"], [1863558774, "8bcc", "mov", "ecx, esp"], [1863558776, "c1e018", "shl", "eax, 0x18"], [1863558779, "8901", "mov", "dword ptr [ecx], eax"], [1863558781, "b901000000", "mov", "ecx, 1"], [1863558786, "eb18", "jmp", "0x6f13a69c"], [1863558788, "b901000000", "mov", "ecx, 1"], [1863558793, "e88290faff", "call", "0x6f0e3710"], [1863558798, "51", "push", "ecx"], [1863558799, "8bc4", "mov", "eax, esp"], [1863558801, "b902000000", "mov", "ecx, 2"], [1863558806, "c70000000000", "mov", "dword ptr [eax], 0"], [1863558812, "e86f90faff", "call", "0x6f0e3710"], [1863558817, "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"], [1863558821, "7417", "je", "0x6f13a6be"], [1863558823, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863558826, "8d0cc0", "lea", "ecx, [eax + eax*8]"], [1863558829, "8b45f4", "mov", "eax, dword ptr [ebp - 0xc]"], [1863558832, "8d4901", "lea", "ecx, [ecx + 1]"], [1863558835, "8b4010", "mov", "eax, dword ptr [eax + 0x10]"], [1863558838, "8d0c88", "lea", "ecx, [eax + ecx*4]"], [1863558841, "e8f28dfaff", "call", "0x6f0e34b0"], [1863558846, "e87d8efaff", "call", "0x6f0e3540"], [1863558851, "e8f88ffaff", "call", "0x6f0e36c0"], [1863558856, "8b45f8", "mov", "eax, dword ptr [ebp - 8]"], [1863558859, "83b80401000000", "cmp", "dword ptr [eax + 0x104], 0"], [1863558866, "7529", "jne", "0x6f13a6fd"], [1863558868, "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], [1863558875, "8d4dc4", "lea", "ecx, [ebp - 0x3c]"], [1863558878, "0f1145c4", "movups", "xmmword ptr [ebp - 0x3c], xmm0"], [1863558882, "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], [1863558889, "0f1145d4", "movups", "xmmword ptr [ebp - 0x2c], xmm0"], [1863558893, "0f280520ac956f", "movaps", "xmm0, xmmword ptr [0x6f95ac20]"], [1863558900, "0f1145e4", "movups", "xmmword ptr [ebp - 0x1c], xmm0"], [1863558904, "e8e392faff", "call", "0x6f0e39e0"], [1863558909, "5f", "pop", "edi"], [1863558910, "5e", "pop", "esi"], [1863558911, "5b", "pop", "ebx"], [1863558912, "8be5", "mov", "esp, ebp"], [1863558914, "5d", "pop", "ebp"], [1863558915, "c20c00", "ret", "0xc"]], "flush_a9b0": [[1863559600, "55", "push", "ebp"], [1863559601, "8bec", "mov", "ebp, esp"], [1863559603, "6aff", "push", "-1"], [1863559605, "688e9a8b6f", "push", "0x6f8b9a8e"], [1863559610, "64a100000000", "mov", "eax, dword ptr fs:[0]"], [1863559616, "50", "push", "eax"], [1863559617, "83ec50", "sub", "esp, 0x50"], [1863559620, "56", "push", "esi"], [1863559621, "57", "push", "edi"], [1863559622, "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"], [1863559627, "33c5", "xor", "eax, ebp"], [1863559629, "50", "push", "eax"], [1863559630, "8d45f4", "lea", "eax, [ebp - 0xc]"], [1863559633, "64a300000000", "mov", "dword ptr fs:[0], eax"], [1863559639, "8bf9", "mov", "edi, ecx"], [1863559641, "a1e4a4bd6f", "mov", "eax, dword ptr [0x6fbda4e4]"], [1863559646, "a801", "test", "al, 1"], [1863559648, "7542", "jne", "0x6f13aa24"], [1863559650, "83c801", "or", "eax, 1"], [1863559653, "a3e4a4bd6f", "mov", "dword ptr [0x6fbda4e4], eax"], [1863559658, "8d45a4", "lea", "eax, [ebp - 0x5c]"], [1863559661, "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"], [1863559668, "50", "push", "eax"], [1863559669, "e8a683faff", "call", "0x6f0e2da0"], [1863559674, "c745fcffffffff", "mov", "dword ptr [ebp - 4], 0xffffffff"], [1863559681, "f30f6f4010", "movdqu", "xmm0, xmmword ptr [eax + 0x10]"], [1863559686, "f30f6f08", "movdqu", "xmm1, xmmword ptr [eax]"], [1863559690, "f30f7f45dc", "movdqu", "xmmword ptr [ebp - 0x24], xmm0"], [1863559695, "f30f7e4020", "movq", "xmm0, qword ptr [eax + 0x20]"], [1863559700, "660f7ec8", "movd", "eax, xmm1"], [1863559704, "660fd645ec", "movq", "qword ptr [ebp - 0x14], xmm0"], [1863559709, "a3e0a4bd6f", "mov", "dword ptr [0x6fbda4e0], eax"], [1863559714, "eb05", "jmp", "0x6f13aa29"], [1863559716, "a1e0a4bd6f", "mov", "eax, dword ptr [0x6fbda4e0]"], [1863559721, "33f6", "xor", "esi, esi"], [1863559723, "85c0", "test", "eax, eax"], [1863559725, "742f", "je", "0x6f13aa5e"], [1863559727, "90", "nop", ""], [1863559728, "85ff", "test", "edi, edi"], [1863559730, "7509", "jne", "0x6f13aa3d"], [1863559732, "393cb5d8a4bd6f", "cmp", "dword ptr [esi*4 + 0x6fbda4d8], edi"], [1863559739, "751c", "jne", "0x6f13aa59"], [1863559741, "ba486eb66f", "mov", "edx, 0x6fb66e48"], [1863559746, "8bce", "mov", "ecx, esi"], [1863559748, "e8078ffaff", "call", "0x6f0e3950"], [1863559753, "a1e0a4bd6f", "mov", "eax, dword ptr [0x6fbda4e0]"], [1863559758, "c704b5d8a4bd6f01000000", "mov", "dword ptr [esi*4 + 0x6fbda4d8], 1"], [1863559769, "46", "inc", "esi"], [1863559770, "3bf0", "cmp", "esi, eax"], [1863559772, "75d2", "jne", "0x6f13aa30"], [1863559774, "8b4df4", "mov", "ecx, dword ptr [ebp - 0xc]"], [1863559777, "64890d00000000", "mov", "dword ptr fs:[0], ecx"], [1863559784, "59", "pop", "ecx"], [1863559785, "5f", "pop", "edi"], [1863559786, "5e", "pop", "esi"], [1863559787, "8be5", "mov", "esp, ebp"], [1863559789, "5d", "pop", "ebp"], [1863559790, "c3", "ret", ""]], "core_137d50": [[1863548240, "55", "push", "ebp"], [1863548241, "8bec", "mov", "ebp, esp"], [1863548243, "51", "push", "ecx"], [1863548244, "53", "push", "ebx"], [1863548245, "8bd9", "mov", "ebx, ecx"], [1863548247, "33c9", "xor", "ecx, ecx"], [1863548249, "57", "push", "edi"], [1863548250, "8bfa", "mov", "edi, edx"], [1863548252, "8b4304", "mov", "eax, dword ptr [ebx + 4]"], [1863548255, "83e003", "and", "eax, 3"], [1863548258, "3c03", "cmp", "al, 3"], [1863548260, "8b4704", "mov", "eax, dword ptr [edi + 4]"], [1863548263, "0f94c1", "sete", "cl"], [1863548266, "33d2", "xor", "edx, edx"], [1863548268, "894dfc", "mov", "dword ptr [ebp - 4], ecx"], [1863548271, "8bc8", "mov", "ecx, eax"], [1863548273, "83e103", "and", "ecx, 3"], [1863548276, "80f903", "cmp", "cl, 3"], [1863548279, "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"], [1863548282, "0f94c2", "sete", "dl"], [1863548285, "3bca", "cmp", "ecx, edx"], [1863548287, "7408", "je", "0x6f137d89"], [1863548289, "5f", "pop", "edi"], [1863548290, "8bc1", "mov", "eax, ecx"], [1863548292, "5b", "pop", "ebx"], [1863548293, "8be5", "mov", "esp, ebp"], [1863548295, "5d", "pop", "ebp"], [1863548296, "c3", "ret", ""], [1863548297, "f6430402", "test", "byte ptr [ebx + 4], 2"], [1863548301, "56", "push", "esi"], [1863548302, "0f84ac000000", "je", "0x6f137e40"], [1863548308, "a802", "test", "al, 2"], [1863548310, "750c", "jne", "0x6f137da4"], [1863548312, "5e", "pop", "esi"], [1863548313, "5f", "pop", "edi"], [1863548314, "b801000000", "mov", "eax, 1"], [1863548319, "5b", "pop", "ebx"], [1863548320, "8be5", "mov", "esp, ebp"], [1863548322, "5d", "pop", "ebp"], [1863548323, "c3", "ret", ""], [1863548324, "8b03", "mov", "eax, dword ptr [ebx]"], [1863548326, "8b480c", "mov", "ecx, dword ptr [eax + 0xc]"], [1863548329, "8b07", "mov", "eax, dword ptr [edi]"], [1863548331, "8b400c", "mov", "eax, dword ptr [eax + 0xc]"], [1863548334, "3bc8", "cmp", "ecx, eax"], [1863548336, "0f85a7000000", "jne", "0x6f137e5d"], [1863548342, "8b430c", "mov", "eax, dword ptr [ebx + 0xc]"], [1863548345, "8b4f0c", "mov", "ecx, dword ptr [edi + 0xc]"], [1863548348, "3bc1", "cmp", "eax, ecx"], [1863548350, "0f8599000000", "jne", "0x6f137e5d"], [1863548356, "8b4b10", "mov", "ecx, dword ptr [ebx + 0x10]"], [1863548359, "8b5710", "mov", "edx, dword ptr [edi + 0x10]"], [1863548362, "8b410c", "mov", "eax, dword ptr [ecx + 0xc]"], [1863548365, "8b720c", "mov", "esi, dword ptr [edx + 0xc]"], [1863548368, "3bc6", "cmp", "eax, esi"], [1863548370, "0f8585000000", "jne", "0x6f137e5d"], [1863548376, "be14000000", "mov", "esi, 0x14"], [1863548381, "8d4900", "lea", "ecx, [ecx]"], [1863548384, "8b01", "mov", "eax, dword ptr [ecx]"], [1863548386, "3b02", "cmp", "eax, dword ptr [edx]"], [1863548388, "751b", "jne", "0x6f137e01"], [1863548390, "83c104", "add", "ecx, 4"], [1863548393, "83c204", "add", "edx, 4"], [1863548396, "83ee04", "sub", "esi, 4"], [1863548399, "73ef", "jae", "0x6f137de0"], [1863548401, "33c9", "xor", "ecx, ecx"], [1863548403, "33c0", "xor", "eax, eax"], [1863548405, "5e", "pop", "esi"], [1863548406, "85c9", "test", "ecx, ecx"], [1863548408, "5f", "pop", "edi"], [1863548409, "0f9ec0", "setle", "al"], [1863548412, "5b", "pop", "ebx"], [1863548413, "8be5", "mov", "esp, ebp"], [1863548415, "5d", "pop", "ebp"], [1863548416, "c3", "ret", ""], [1863548417, "3a02", "cmp", "al, byte ptr [edx]"], [1863548419, "7528", "jne", "0x6f137e2d"], [1863548421, "8a4101", "mov", "al, byte ptr [ecx + 1]"], [1863548424, "3a4201", "cmp", "al, byte ptr [edx + 1]"], [1863548427, "7520", "jne", "0x6f137e2d"], [1863548429, "8a4102", "mov", "al, byte ptr [ecx + 2]"], [1863548432, "3a4202", "cmp", "al, byte ptr [edx + 2]"], [1863548435, "7518", "jne", "0x6f137e2d"], [1863548437, "8a4103", "mov", "al, byte ptr [ecx + 3]"], [1863548440, "3a4203", "cmp", "al, byte ptr [edx + 3]"], [1863548443, "7510", "jne", "0x6f137e2d"], [1863548445, "33c9", "xor", "ecx, ecx"], [1863548447, "33c0", "xor", "eax, eax"], [1863548449, "5e", "pop", "esi"], [1863548450, "85c9", "test", "ecx, ecx"], [1863548452, "5f", "pop", "edi"], [1863548453, "0f9ec0", "setle", "al"], [1863548456, "5b", "pop", "ebx"], [1863548457, "8be5", "mov", "esp, ebp"], [1863548459, "5d", "pop", "ebp"], [1863548460, "c3", "ret", ""], [1863548461, "1bc9", "sbb", "ecx, ecx"], [1863548463, "33c0", "xor", "eax, eax"], [1863548465, "83c901", "or", "ecx, 1"], [1863548468, "5e", "pop", "esi"], [1863548469, "85c9", "test", "ecx, ecx"], [1863548471, "5f", "pop", "edi"], [1863548472, "0f9ec0", "setle", "al"], [1863548475, "5b", "pop", "ebx"], [1863548476, "8be5", "mov", "esp, ebp"], [1863548478, "5d", "pop", "ebp"], [1863548479, "c3", "ret", ""], [1863548480, "a802", "test", "al, 2"], [1863548482, "7409", "je", "0x6f137e4d"], [1863548484, "5e", "pop", "esi"], [1863548485, "5f", "pop", "edi"], [1863548486, "33c0", "xor", "eax, eax"], [1863548488, "5b", "pop", "ebx"], [1863548489, "8be5", "mov", "esp, ebp"], [1863548491, "5d", "pop", "ebp"], [1863548492, "c3", "ret", ""], [1863548493, "8b4b10", "mov", "ecx, dword ptr [ebx + 0x10]"], [1863548496, "8b5710", "mov", "edx, dword ptr [edi + 0x10]"], [1863548499, "8b410c", "mov", "eax, dword ptr [ecx + 0xc]"], [1863548502, "8b720c", "mov", "esi, dword ptr [edx + 0xc]"], [1863548505, "3bc6", "cmp", "eax, esi"], [1863548507, "740b", "je", "0x6f137e68"], [1863548509, "5e", "pop", "esi"], [1863548510, "1bc0", "sbb", "eax, eax"], [1863548512, "5f", "pop", "edi"], [1863548513, "f7d8", "neg", "eax"], [1863548515, "5b", "pop", "ebx"], [1863548516, "8be5", "mov", "esp, ebp"], [1863548518, "5d", "pop", "ebp"], [1863548519, "c3", "ret", ""], [1863548520, "be14000000", "mov", "esi, 0x14"], [1863548525, "8d4900", "lea", "ecx, [ecx]"], [1863548528, "8b01", "mov", "eax, dword ptr [ecx]"], [1863548530, "3b02", "cmp", "eax, dword ptr [edx]"], [1863548532, "750f", "jne", "0x6f137e85"], [1863548534, "83c104", "add", "ecx, 4"], [1863548537, "83c204", "add", "edx, 4"], [1863548540, "83ee04", "sub", "esi, 4"], [1863548543, "73ef", "jae", "0x6f137e70"], [1863548545, "33c9", "xor", "ecx, ecx"], [1863548547, "eb25", "jmp", "0x6f137eaa"], [1863548549, "3a02", "cmp", "al, byte ptr [edx]"], [1863548551, "751c", "jne", "0x6f137ea5"], [1863548553, "8a4101", "mov", "al, byte ptr [ecx + 1]"], [1863548556, "3a4201", "cmp", "al, byte ptr [edx + 1]"], [1863548559, "7514", "jne", "0x6f137ea5"], [1863548561, "8a4102", "mov", "al, byte ptr [ecx + 2]"], [1863548564, "3a4202", "cmp", "al, byte ptr [edx + 2]"], [1863548567, "750c", "jne", "0x6f137ea5"], [1863548569, "8a4103", "mov", "al, byte ptr [ecx + 3]"], [1863548572, "3a4203", "cmp", "al, byte ptr [edx + 3]"], [1863548575, "7504", "jne", "0x6f137ea5"], [1863548577, "33c9", "xor", "ecx, ecx"], [1863548579, "eb05", "jmp", "0x6f137eaa"], [1863548581, "1bc9", "sbb", "ecx, ecx"], [1863548583, "83c901", "or", "ecx, 1"], [1863548586, "85c9", "test", "ecx, ecx"], [1863548588, "740e", "je", "0x6f137ebc"], [1863548590, "33c0", "xor", "eax, eax"], [1863548592, "85c9", "test", "ecx, ecx"], [1863548594, "5e", "pop", "esi"], [1863548595, "5f", "pop", "edi"], [1863548596, "0f98c0", "sets", "al"], [1863548599, "5b", "pop", "ebx"], [1863548600, "8be5", "mov", "esp, ebp"], [1863548602, "5d", "pop", "ebp"], [1863548603, "c3", "ret", ""], [1863548604, "8b03", "mov", "eax, dword ptr [ebx]"], [1863548606, "8b0f", "mov", "ecx, dword ptr [edi]"], [1863548608, "5e", "pop", "esi"], [1863548609, "5f", "pop", "edi"], [1863548610, "8b400c", "mov", "eax, dword ptr [eax + 0xc]"], [1863548613, "39410c", "cmp", "dword ptr [ecx + 0xc], eax"], [1863548616, "5b", "pop", "ebx"], [1863548617, "1bc0", "sbb", "eax, eax"], [1863548619, "40", "inc", "eax"], [1863548620, "8be5", "mov", "esp, ebp"], [1863548622, "5d", "pop", "ebp"], [1863548623, "c3", "ret", ""]], "x_13a710": [[1863558928, "55", "push", "ebp"], [1863558929, "8bec", "mov", "ebp, esp"], [1863558931, "51", "push", "ecx"], [1863558932, "8b4510", "mov", "eax, dword ptr [ebp + 0x10]"], [1863558935, "53", "push", "ebx"], [1863558936, "8b5d0c", "mov", "ebx, dword ptr [ebp + 0xc]"], [1863558939, "56", "push", "esi"], [1863558940, "57", "push", "edi"], [1863558941, "8955fc", "mov", "dword ptr [ebp - 4], edx"], [1863558944, "8d34c0", "lea", "esi, [eax + eax*8]"], [1863558947, "8b5508", "mov", "edx, dword ptr [ebp + 8]"], [1863558950, "6bf82c", "imul", "edi, eax, 0x2c"], [1863558953, "8b4310", "mov", "eax, dword ptr [ebx + 0x10]"], [1863558956, "c1e602", "shl", "esi, 2"], [1863558959, "8b5210", "mov", "edx, dword ptr [edx + 0x10]"], [1863558962, "03d6", "add", "edx, esi"], [1863558964, "03c7", "add", "eax, edi"], [1863558966, "50", "push", "eax"], [1863558967, "e8c4040000", "call", "0x6f13ac00"], [1863558972, "837d1400", "cmp", "dword ptr [ebp + 0x14], 0"], [1863558976, "7433", "je", "0x6f13a775"], [1863558978, "833dd4a4bd6f00", "cmp", "dword ptr [0x6fbda4d4], 0"], [1863558985, "740a", "je", "0x6f13a755"], [1863558987, "e8f08efaff", "call", "0x6f0e3640"], [1863558992, "e81b8ffaff", "call", "0x6f0e3670"], [1863558997, "8b4310", "mov", "eax, dword ptr [ebx + 0x10]"], [1863559000, "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"], [1863559003, "03c7", "add", "eax, edi"], [1863559005, "50", "push", "eax"], [1863559006, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863559009, "8b5010", "mov", "edx, dword ptr [eax + 0x10]"], [1863559012, "03d6", "add", "edx, esi"], [1863559014, "e805e8ffff", "call", "0x6f138f70"], [1863559019, "c705d4a4bd6f01000000", "mov", "dword ptr [0x6fbda4d4], 1"], [1863559029, "5f", "pop", "edi"], [1863559030, "5e", "pop", "esi"], [1863559031, "5b", "pop", "ebx"], [1863559032, "8be5", "mov", "esp, ebp"], [1863559034, "5d", "pop", "ebp"], [1863559035, "c21000", "ret", "0x10"]], "r_6f004700": [[1862289152, "6800020000", "push", "0x200"], [1862289157, "6a40", "push", "0x40"], [1862289159, "b9506abc6f", "mov", "ecx, 0x6fbc6a50"], [1862289164, "e88f890400", "call", "0x6f04d0a0"], [1862289169, "688047946f", "push", "0x6f944780"], [1862289174, "e804cb7600", "call", "0x6f77121f"], [1862289179, "59", "pop", "ecx"], [1862289180, "c3", "ret", ""]], "r_6f0046a0": [[1862289056, "6800040000", "push", "0x400"], [1862289061, "6a18", "push", "0x18"], [1862289063, "b98c6abc6f", "mov", "ecx, 0x6fbc6a8c"], [1862289068, "e8ef890400", "call", "0x6f04d0a0"], [1862289073, "685047946f", "push", "0x6f944750"], [1862289078, "e864cb7600", "call", "0x6f77121f"], [1862289083, "59", "pop", "ecx"], [1862289084, "c3", "ret", ""]], "r_6f0046c0": [[1862289088, "6800020000", "push", "0x200"], [1862289093, "6828010000", "push", "0x128"], [1862289098, "b9786abc6f", "mov", "ecx, 0x6fbc6a78"], [1862289103, "e8cc890400", "call", "0x6f04d0a0"], [1862289108, "686047946f", "push", "0x6f944760"], [1862289113, "e841cb7600", "call", "0x6f77121f"], [1862289118, "59", "pop", "ecx"], [1862289119, "c3", "ret", ""]], "r_6f0046e0": [[1862289120, "6800020000", "push", "0x200"], [1862289125, "6a3c", "push", "0x3c"], [1862289127, "b9646abc6f", "mov", "ecx, 0x6fbc6a64"], [1862289132, "e8af890400", "call", "0x6f04d0a0"], [1862289137, "687047946f", "push", "0x6f944770"], [1862289142, "e824cb7600", "call", "0x6f77121f"], [1862289147, "59", "pop", "ecx"], [1862289148, "c3", "ret", ""]], "r_6f004630": [[1862288944, "f30f10058c0d956f", "movss", "xmm0, dword ptr [0x6f950d8c]"], [1862288952, "f30f5e052c6eb66f", "divss", "xmm0, dword ptr [0x6fb66e2c]"], [1862288960, "f30f1105446abc6f", "movss", "dword ptr [0x6fbc6a44], xmm0"], [1862288968, "c3", "ret", ""]], "r_6f004650": [[1862288976, "55", "push", "ebp"], [1862288977, "8bec", "mov", "ebp, esp"], [1862288979, "83ec08", "sub", "esp, 8"], [1862288982, "8d4dfc", "lea", "ecx, [ebp - 4]"], [1862288985, "ba64000000", "mov", "edx, 0x64"], [1862288990, "e82df50400", "call", "0x6f053b90"], [1862288995, "50", "push", "eax"], [1862288996, "ba01000000", "mov", "edx, 1"], [1862289001, "8d4df8", "lea", "ecx, [ebp - 8]"], [1862289004, "e81ff50400", "call", "0x6f053b90"], [1862289009, "8bd0", "mov", "edx, eax"], [1862289011, "b9486abc6f", "mov", "ecx, 0x6fbc6a48"], [1862289016, "e873e40400", "call", "0x6f052af0"], [1862289021, "8be5", "mov", "esp, ebp"], [1862289023, "5d", "pop", "ebp"], [1862289024, "c3", "ret", ""]], "r_6f004690": [[1862289040, "bafcffffff", "mov", "edx, 0xfffffffc"], [1862289045, "b94c6abc6f", "mov", "ecx, 0x6fbc6a4c"], [1862289050, "e9f1f40400", "jmp", "0x6f053b90"]], "r_6f004720": [[1862289184, "6880000000", "push", "0x80"], [1862289189, "6a7c", "push", "0x7c"], [1862289191, "b9a06abc6f", "mov", "ecx, 0x6fbc6aa0"], [1862289196, "e86f890400", "call", "0x6f04d0a0"], [1862289201, "689047946f", "push", "0x6f944790"], [1862289206, "e8e4ca7600", "call", "0x6f77121f"], [1862289211, "59", "pop", "ecx"], [1862289212, "c3", "ret", ""]], "r_6f004790": [[1862289296, "b9c86abc6f", "mov", "ecx, 0x6fbc6ac8"], [1862289301, "e816c71100", "call", "0x6f120eb0"], [1862289306, "68e047946f", "push", "0x6f9447e0"], [1862289311, "e87bca7600", "call", "0x6f77121f"], [1862289316, "59", "pop", "ecx"], [1862289317, "c3", "ret", ""]], "r_6f0049a0": [[1862289824, "f30f10058c0d956f", "movss", "xmm0, dword ptr [0x6f950d8c]"], [1862289832, "f30f5e057c6eb66f", "divss", "xmm0, dword ptr [0x6fb66e7c]"], [1862289840, "f30f1105eca4bd6f", "movss", "dword ptr [0x6fbda4ec], xmm0"], [1862289848, "c3", "ret", ""]], "r_6f004a40": [[1862289984, "6a20", "push", "0x20"], [1862289986, "6874020000", "push", "0x274"], [1862289991, "b978a9bd6f", "mov", "ecx, 0x6fbda978"], [1862289996, "e84f860400", "call", "0x6f04d0a0"], [1862290001, "68a04a946f", "push", "0x6f944aa0"], [1862290006, "e8c4c77600", "call", "0x6f77121f"], [1862290011, "59", "pop", "ecx"], [1862290012, "c3", "ret", ""]], "r_6f0047f0": [[1862289392, "68b048946f", "push", "0x6f9448b0"], [1862289397, "e825ca7600", "call", "0x6f77121f"], [1862289402, "59", "pop", "ecx"], [1862289403, "c3", "ret", ""]], "r_6f004800": [[1862289408, "68d048946f", "push", "0x6f9448d0"], [1862289413, "e815ca7600", "call", "0x6f77121f"], [1862289418, "59", "pop", "ecx"], [1862289419, "c3", "ret", ""]], "r_6f004890": [[1862289552, "687049946f", "push", "0x6f944970"], [1862289557, "e885c97600", "call", "0x6f77121f"], [1862289562, "59", "pop", "ecx"], [1862289563, "c3", "ret", ""]], "r_6f0048a0": [[1862289568, "689049946f", "push", "0x6f944990"], [1862289573, "e875c97600", "call", "0x6f77121f"], [1862289578, "59", "pop", "ecx"], [1862289579, "c3", "ret", ""]], "r_6f0048b0": [[1862289584, "68b049946f", "push", "0x6f9449b0"], [1862289589, "e865c97600", "call", "0x6f77121f"], [1862289594, "59", "pop", "ecx"], [1862289595, "c3", "ret", ""]], "b_6f944700": [[1871988480, "a18854bc6f", "mov", "eax, dword ptr [0x6fbc5488]"], [1871988485, "85c0", "test", "eax, eax"], [1871988487, "740f", "je", "0x6f944718"], [1871988489, "6a00", "push", "0"], [1871988491, "6afe", "push", "-2"], [1871988493, "6868b8b76f", "push", "0x6fb7b868"], [1871988498, "50", "push", "eax"], [1871988499, "e8b6be7dff", "call", "0x6f1205ce"], [1871988504, "c3", "ret", ""]], "b_6f9447c0": [[1871988672, "a13c6bbc6f", "mov", "eax, dword ptr [0x6fbc6b3c]"], [1871988677, "85c0", "test", "eax, eax"], [1871988679, "740f", "je", "0x6f9447d8"], [1871988681, "6a00", "push", "0"], [1871988683, "6afe", "push", "-2"], [1871988685, "684800b86f", "push", "0x6fb80048"], [1871988690, "50", "push", "eax"], [1871988691, "e8f6bd7dff", "call", "0x6f1205ce"], [1871988696, "c3", "ret", ""]], "b_6f9448b0": [[1871988912, "a1706bbc6f", "mov", "eax, dword ptr [0x6fbc6b70]"], [1871988917, "85c0", "test", "eax, eax"], [1871988919, "740f", "je", "0x6f9448c8"], [1871988921, "6a00", "push", "0"], [1871988923, "6afe", "push", "-2"], [1871988925, "6868b8b76f", "push", "0x6fb7b868"], [1871988930, "50", "push", "eax"], [1871988931, "e806bd7dff", "call", "0x6f1205ce"], [1871988936, "c3", "ret", ""]], "b_6f944a80": [[1871989376, "a1f8a4bd6f", "mov", "eax, dword ptr [0x6fbda4f8]"], [1871989381, "85c0", "test", "eax, eax"], [1871989383, "740f", "je", "0x6f944a98"], [1871989385, "6a00", "push", "0"], [1871989387, "6afe", "push", "-2"], [1871989389, "6868b8b76f", "push", "0x6fb7b868"], [1871989394, "50", "push", "eax"], [1871989395, "e836bb7dff", "call", "0x6f1205ce"], [1871989400, "c3", "ret", ""]], "b_6f944ad0": [[1871989456, "a138a5bd6f", "mov", "eax, dword ptr [0x6fbda538]"], [1871989461, "85c0", "test", "eax, eax"], [1871989463, "740f", "je", "0x6f944ae8"], [1871989465, "6a00", "push", "0"], [1871989467, "6afe", "push", "-2"], [1871989469, "688c04b86f", "push", "0x6fb8048c"], [1871989474, "50", "push", "eax"], [1871989475, "e8e6ba7dff", "call", "0x6f1205ce"], [1871989480, "c3", "ret", ""]], "b_6f944720": [[1871988512, "68c020116f", "push", "0x6f1120c0"], [1871988517, "6a10", "push", "0x10"], [1871988519, "6a70", "push", "0x70"], [1871988521, "68f85fbc6f", "push", "0x6fbc5ff8"], [1871988526, "e8e3d3e2ff", "call", "0x6f771b16"], [1871988531, "c3", "ret", ""]]}


def run():
    emit("R233 探针＝R231 沿留五件（带农场段全谱/'.G' tag/池活构造源/迭代 helper 语义/q1 walker 细体）（零桥 capstone＋PE 直读）")
    emit("S0 sha 门＝Game.dll %s…（基线对合）" % GAME_DLL_SHA256[:16])

    # ---- D1: band segment inventory ----
    for st, size, count, kind, role in BAND:
        bd = body(st)
        ok = (bd["size"] == size and bd["count"] == count and bd["kind"] == kind)
        chk(ok, "D1 体 0x%x 期望 %d/%d/%s 实测 %d/%d/%s" % (st, size, count, kind, bd["size"], bd["count"], bd["kind"]))
        if role[0] == "free":
            chk(len(bd["seq"]) == 9, "D1 0x%x 桩条数" % st)
            slot = int(bd["seq"][0][3].split("[")[1].rstrip("]"), 16)
            tag = int(bd["seq"][5][3], 16)
            chk([slot, tag] == [role[1], role[2]], "D1 0x%x slot/tag" % st)
        elif role[0] == "dtor":
            chk(len(bd["seq"]) == 2, "D1 0x%x thunk 条数" % st)
            bound = int(bd["seq"][0][3].split(", ")[1], 16)
            chk(bound == role[1], "D1 0x%x bound 期望 %s 实测 %s" % (st, hx(role[1]), hx(bound)))
    cont = []
    va = 0x6F944A8A
    while va < 0x6F944E00:
        b = rb(va, 1)
        if b and b[0] != 0xCC:
            prev = rb(va - 1, 1)
            if prev and prev[0] == 0xCC:
                bd = body(va)
                if bd["iend"] <= 0x6F944E00 and bd["size"] > 0:
                    cont.append([va, bd["size"], bd["count"]])
                    va = bd["iend"]
                    continue
        va += 1
    chk(cont == BAND_CONT, "D1 延续带清单 期望 %s 实测 %s" % (BAND_CONT, cont))
    for slot_addr, sites in DW_PAIRS.items():
        d = dw_all(int(slot_addr, 16))
        chk([x[0] for x in d] == [int(x, 16) for x in sites],
            "D1 dw 0x%x 期望 %s 实测 %s" % (int(slot_addr, 16), sites, [hx(a) for a, _ in d]))
    emit("[PASS] D1.带农场段全谱 [0x6f944690,0x6f944a8a)＝43 体清单全钉 {9×typed-free 拆卸桩 25B/9（新 {0x6f944700=[0x6fbc5488]+'.?AU…b868 tag'·0x6f9447c0=[0x6fbc6b3c]+0x6fb80048·0x6f9448b0=[0x6fbc6b70]+b868·0x6f944a80=[0x6fbda4f8]+b868＝新槽区 0x6fbda4xx}＋20×池 dtor thunk 10B/2（绑定 {a50/a64/a78/a8c 各四副本＋aa0/b44/ab4/af0/6fbb81b0/6fb66e34 句柄}）＋0x6f944720=静态数组 eh 向量析构体 {push 0x6f1120c0(dtor)·0x10×0x70·数组 0x6fbc5ff8→call 0x6f771b16 带参 free 既档}＋0x6f9447e0=168B/43 SEH 池对象拆卸体（vt 写 [0x6fbc6ac8]=0x6f961788→call 0x6f1289f0(1)·dw@0x6f00479b 登记）}＝dw push 配对全钉 {700←0x6f003381(0x6f0033xx 新登记域)·7c0←0x6f004781·8b0←0x6f0047f1·a80←0x6f13c407(0x6f13cxxx 新登记域)·R231 五桩对合}＝延续带 [0x6f944aa0,0x6f944dc1) 14 体（81B/20 体×6＋cf0 168B/43＋ad0 拆卸桩 [0x6fbc5f60 区]+新槽区）＝**全农场界归专门农场窗沿留（e0223 M 通道 0x6f944278+0x500 既档东北延续）**")

    # ---- D2: '.G' tag ----
    raw = rb(0x6FB7E030, 4)
    chk(raw.hex() == TAG_RAW[:8], "D2 '.G' 字节 期望 %s 实测 %s" % (TAG_RAW[:8], raw.hex()))
    refs = dw_all(0x6FB7E030)
    chk(len(refs) == TAG_REFS_N, "D2 refs N 期望 %d 实测 %d" % (TAG_REFS_N, len(refs)))
    sites = [hex(a) for a, _ in refs]
    for sa, note in TAG_SENTINELS:
        chk(sa in sites, "D2 哨兵 %s (%s)" % (sa, note))
    n1 = cstr(0x6FB7E010, 40).decode("ascii", "replace")
    chk(n1.startswith(".?AVC2Vector@NTempest@@"), "D2 邻项 C2Vector")
    n2 = cstr(0x6FB7E03C, 40).decode("ascii", "replace")
    chk(n2.startswith(".PAUIGXUTEXTLINE@@"), "D2 邻项 IGXUTEXTLINE")
    n3 = cstr(0x6FB7E058, 40).decode("ascii", "replace")
    chk(n3.startswith(".?AUTEXTURECACHEROW@@"), "D2 邻项 TEXTURECACHEROW")
    emit("[PASS] D2.'.G' tag 语义＝0x6fb7e030 字节 2e 47 00 00（2B 串＋双 NUL·非 RTTI TD 名形）＝tag 表项形 {名 8B 对齐＋共享指针 0x6fa5aa9c}·邻项 {.?AVC2Vector@NTempest@@@e010｜.PAUIGXUTEXTLINE@@@e03c｜.?AUTEXTURECACHEROW@@@e058｜.?AV?$TSExplicitList<UGLYPH…@@@e078}＝**全库共享分配标签串**（dw 全镜像恰 %d 站·哨兵 {0x6f94493e∈b98 拆卸桩(R231 join)·0x6f133fe4∈惰性宿主 133f00 域内}＝b98 带拆卸仅同用此串非专属）＝语义=Storm 调试分配器短标签（分配/释放两侧同串对账用·具体语义名沿留不推断）" % TAG_REFS_N)

    # ---- D3: live pool ctors ----
    for pool, (key, idx) in LIVE_CTORS.items():
        st = META4[key]["start"]
        bd = body(st)
        pin_seq(bd, SEQ4[key], "D3.ctor " + hx(st))
        chk(bd["size"] == META4[key]["size"], "D3 ctor extent")
        d = dw_all(int(pool, 16))
        found = False
        for a, h, m, o in bd["seq"]:
            if m == "mov" and o == "ecx, " + pool:
                found = True
        chk(found, "D3 ctor 0x%x 绑定池 %s" % (st, pool))
        chk(INIT_REG[key] == idx, "D3 init idx 期望 %d 实测 %s" % (idx, INIT_REG.get(key)))
        del d
    for key in DEAD_COPIES:
        st = META4[key]["start"]
        c = e8_e9(st)
        chk(not c["e8"] and not c["e9"], "D3 死副本 0x%x E8/E9 零" % st)
        chk(key not in INIT_REG, "D3 死副本 0x%x 不在 init 表" % st)
    for key in ("r_6f004630", "r_6f004650", "r_6f004690", "r_6f004720",
                "r_6f004790", "r_6f0049a0", "r_6f004a40",
                "r_6f0047f0", "r_6f004800", "r_6f004890", "r_6f0048a0", "r_6f0048b0"):
        chk(key in INIT_REG, "D3 活注册体 " + key + " 在表")
        bd = body(META4[key]["start"])
        pin_seq(bd, SEQ4[key], "D3." + key)
    emit("[PASS] D3.池活构造源定谳＝**init 活注册块 idx 259-278＋307**＝四池活 ctor 全在表 {0x6fbc6a50←0x6f004700(idx 262·push {0x200,0x40})｜0x6fbc6a64←0x6f0046e0(idx 263)｜0x6fbc6a78←0x6f0046c0(idx 264·push {0x200,0x128})｜0x6fbc6a8c←0x6f0046a0(idx 265·push {0x400,0x18})＝ctor 0x6f04d0a0(E-0071 既档)＋atexit 0x6f77121f 注册各池 dtor thunk}＋teardown 桩活注册 {8d0←0x6f004800@273·8b0←0x6f0047f0@274·990←0x6f0048a0@275·9b0←0x6f0048b0@276·970←0x6f004890@277（R231 idx 复钉）}＋0x6f004790@268→168B SEH 拆卸体 7e0＋杂项活体 {4630@259·4650@260·4690@261·4720@266(池 aa0 ctor·push {0x80,0x7c})·4790@268·49a0@278·4a40@307(池 0x6fbc6a?? 新池·push {0x20,0x274}→thunk 0x6f944aa0)}＝**dtor thunk 四副本结构＝每池 {cluster1 副本(活 ctor 注册 750/760/770/780)·余三副本 pusher 未入表＝死链}**＝死副本 census 11 件全零 {4810/4830/4870/48c0/48e0/4920/4940/4960/49c0/49e0/4a20}（R218「未入表副本」同构·R231 沿留③『4870/48c0 池活构造源带外沿留』就此销案＝活源在登记带 cluster1/2 在表）")

    # ---- D4: iteration helpers ----
    for k in ("iter_777cc0", "iter_777d00", "iter_777d80"):
        bd = body(META4[k]["start"])
        pin_seq(bd, SEQ4[k], "D4." + k)
        stride, off = HELPER_CONSTS[k]
        found_s = found_o = False
        for a, h, m, o in bd["seq"]:
            if m == "imul" and ("0x%x" % stride) in o:
                found_s = True
            if m == "mov" and o.startswith("eax, dword ptr [eax + 0x") and ("0x%x]" % off) in o:
                found_o = True
        chk(found_s and found_o, "D4 " + k + " 常量对 ({}, {})".format(hx(stride), hx(off)))
    emit("[PASS] D4.三迭代 helper 体语义＝**步索引元素三元组读取原语三实例**（0x6f777cc0/6f777d00/6f777d80 各 56B/17 ret_cc8·余字节恒等·差异仅常量对）＝协议 this=[渲染对象+0x98]→M=[this+0x44]→count=[[M+子对象偏移]+步索引×stride+0xa8]→自 arg1([ebp+8]) 域 +8 元素带读 offset count×0xc 的 12B（movq 8B＋dword 4B）→写 arg2([ebp+0xc]) out·ret 8＝常量对 {cc0={stride 0x1a8·+0x68}｜d00={0x188·+0x60}｜d80={0x16c·+0x70}·**0x188=doo 记录步长（E-0229 对合·e0265 世界对象 0x188 步带既档 join）**}＝k1/k2/k3 消费侧接线＝R231 C3 caller 站 {0x6f137583/0x6f137503/0x6f1377d3}（ecx=[esi+0x98]·edx=游标·栈 {源块,out 12B}）＝**e0301 未决①『三迭代 helper 体』extent 级闭合后的语义层闭合（收集步按附件域读元素数据原语·业务名不发明承结构描述）**")

    # ---- D5: q1 walker detail ----
    bd = body(META4["q1walker"]["start"])
    pin_seq(bd, SEQ4["q1walker"], "D5.q1walker")
    b2 = body(META4["cmp_78b0"]["start"])
    pin_seq(b2, SEQ4["cmp_78b0"], "D5.cmp78b0")
    c = e8_e9(0x6F137D50)
    chk([x for x in c["e8"]] == [x[0] for x in CORE_CALLERS], "D5 共享核 callers 期望 %s 实测 %s" % ([hx(x[0]) for x in CORE_CALLERS], [hx(x) for x in c["e8"]]))
    for k in ("path_a780", "path_a5e0", "flush_a9b0", "core_137d50",
              "x_13a710", "x_13a510", "x_13ac70", "x_13a4a0", "x_13a180", "x_1289f0"):
        check_body(k, "D5." + k)
    for k in ("path_a780", "path_a5e0", "flush_a9b0", "x_13a710"):
        pin_seq(body(META4[k]["start"]), SEQ4[k], "D5." + k)
    emit("[PASS] D5.q1 walker 0x6f1380a0 细体（361B/117 ret_cc7·R231 extent 复钉）＝**q1 层记录带消费体**＝count=[0x6fbc6bac] 读→零则跳尾→base=[0x6fbc6bb0]→预算=min(count,0x2710)（**10000 截断＝q2 walker 同预算形·R225 既档对合**）→快照写 [0x6fbc6ba0]（**新锚 ba0**）→指针带 [0x6fbc6be8]（**新锚 be8·0x14 步元素指针 i*4**）建→qsort(带,预算,4,0x6f1378b0)＝**IAT [0x6f94e42c] 与 q2 walker 同槽（R225 qsort 既档 join）**→首记录 [eax+0x10]→call 0x6f0e34b0（设备态既档）→逐记录环 {组切换检测 {[obj+0xc] 组指针·[obj+0x14]·[组+0x104]==0 门·[rec+8] 趟号配对}→旗标 [rec+4]&3 分双路径 {==3→call 0x6f13a780(ecx=[obj+0x14],edx=obj,栈 {[rec+8]})｜else→0x14 步 5 dword memcmp 分选（esi=[eax+0x10] 游标·jae 环）→call 0x6f13a5e0(ecx=[ebp-8],edx=[rec+0],栈 {[ebp-4],[match 0/1],[rec+8]})}→段间 flush call 0x6f13a9b0（e0291 事实① 既档）}→尾 [0x6fbda4d4]≠0→call 0x6f0e3640（槽 29 既档）+0x6f0e3670→清 [0x6fbda4d4]＝比较器 0x6f1378b0（28B/13 ret_cc4）=双解引→call **共享比较核 0x6f137d50（384B/179 ret_true_pad·caller 恰 2 {0x6f1378bd∈q1 比较器·0x6f1379b4∈q2 比较器 0x6f1378d0 域（E-0274 事实④ 既档）}＝双带共享比较核定谳）**→neg/sbb/and/inc 归一 ±1/0＝路径体 {0x6f13a780 161B/50（calls {0x6f13a510 装配 e0291 事实③ 既档·0x6f13ac70 159B/75·0x6f13a4a0 100B/41·0x6f0e3640 槽29·0x6f0e3670·0x6f13a180 趟色 E-0274 既档 513B/163 extent 新钉·0x6f0e39e0}）｜0x6f13a5e0 294B/88（calls {0x6f13a510·0x6f137bd0 趟记录读出 e0291 事实③ 既档·0x6f13a710 110B/40（caller 恰 2 {a4e7∈a4a0·a638∈a5e0}）·0x6f0e36d0/6e0/3710×3/34b0/3540 槽28/36c0/39e0 设备态族既档}）}＝**q1 walker 业务名承既档结构描述＝q1 带逐趟分选提交体（e0265「繁路=逐趟入 q1」消费端·e0303 L302 带构既档）·双绘制路径业务名沿留**")

    emit("")
    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else None
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes", "sha256", h_new[:16], "prev", (h_old or "none")[:16], "SAME" if h_new == h_old else ("DIFF" if h_old else "NEW"))
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest()
        print("--check", "CHECK SAME" if h_new == h_old else "CHECK DIFF", "sha256", h_new[:16])
        sys.exit(0 if h_new == h_old else 1)
    else:
        run()
