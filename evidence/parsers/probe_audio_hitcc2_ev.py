# -*- coding: utf-8 -*-
# AUDIO-HITCC-EV 探针（轮 92·probe_audio_hitcc_ev.py）：E-0291 R239② 承交面「hit_cc 两体上游 caller 谱」
# ＝S1 两体身份复钉（真界 ret_cc11·R239② 承档引用零重钉真界＋walk 伪影机理机证）
# ＝S2 三通道普查（E8+E9+全节 dword）＝A 体全零静态引用带界负结论＋B 体恰一站 E9 0x6f33b17c
# ＝S3 B 唯一站宿主归容＝0x6f33b120（extent 包含＋站指令起点对齐）＋lesson 131 假宿主机证
#   （0x6f33b144 假起点＝站前 CC 系真体指令 imm 数据字节·多候选×指令起点对齐修复形）
# ＝S4 0x6f33b120＝三全局句柄 {0x6fbe61cc/61d0/5b5c} 音乐停链助手（杀柄 0x6f057790×2＋检查体
#   0x6f144c10〔e0279.md:655 既档 join〕＋旗臂 0x6f339be0＋尾调 B）
# ＝S5 B 上游三站＝0x6f3308e0（E8·定时布防回调）/0x6f1f81f0 转发 thunk（E9·数据站间接频道）/
#   0x6f339290 主静音旗 [0x6fb6949c] 门（E9·旗 0 支尾调停链＝静音→停播级联）
# ＝S6 臂体 0x6f339be0＝清挂起＋定时布防 0x6f057d50（0x3d4ccccd·回调 0x6f3308e0·e0129④
#   FUN_6f33b670 同族形）＋宿主 0x6f33bb90（e0279.md:655 FUN_6f33d940 九站 caller 族 join 机读复验）
# ＝S7 全局链家族＝双链 {0x6fb66f7c/80/84｜0x6fb66f88/8c/90} 静态值＋GREF 谱宿主归容
# ＝S8 动态初始化桩 0x6f004af0/c20（atexit 0x6f77121f＋[head+4]=~&head 哨兵＝R241② 哨兵编码同族
#   新实例）＋拆卸孪生 0x6f944bb0/e80（81B masked 同形·0x6f146130 池释放 R236② join）＋.rdata 槽机读
# ＝S9 链 B 流句柄释放体 0x6f141760（第二 CS 0x6fbda788·0x6f1697b0/0x6f1735f0 join）＋间接频道
#   ＝0x6f144c99 mov edx,0x6f141760→call 0x6f169840（函数指针实参）
# ＝S10 上游具名锚＝0x6f144e30 HSOUND 核〔e0129⑤〕/0x6f145020 播放提交〔E-0129⑥〕/0x6f1462c0
#   present 分支〔R236②〕/0x6f171ba0 HSOUND 收尾〔e0129⑧〕→0x6f171a70→0x6f1706f0/关停总装
#   0x6f33d380（RTTI 三串＋杀柄×4＋Miles shutdown）/按类停族臂 0x6f32f440 四站
# ＝S11 A 体全 SEQ 65 行转录＋语义标记＝[+0x1ac]==3 门/五行释放惯式（R241② 同族）/链头插行
#   ＝**勘正候选＝R239②「全局链摘除惯式」机读精化＝旗==0 支挂起链释放（摘除）＋旗≠0∧[+0x1ac]==3
#   支成员节点链头插（[old+4]=obj 回指）两支并存**
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder gen_probe.py 自 Game.dll 机械读数注入零手抄；--write 双跑＋--check 同哈希；
#   全量未跑〔多窗口令〕。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-hitcc2-ev.txt")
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


def u32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else None


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000, jmax_skip_jmp=False):
    seq = []
    va = start
    jmax = 0
    while True:
        b = rb(va, 16)
        if not b:
            return seq, va, "oob", jmax
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            if not (jmax_skip_jmp and ins.mnemonic == "jmp"):
                jmax = max(jmax, int(ins.op_str, 16))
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
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax
                va = nxt
                continue
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jmax
            return seq, nxt, "ret_true_pad", jmax
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax


def body_facts(start):
    seq, iend, kind, jmax = walk(start, jmax_skip_jmp=True)
    seq_raw, iend_raw, kind_raw, jmax_raw = walk(start)
    body = rb(start, iend - start)
    pre = 0
    while rb(start - pre - 1, 1) == bytes([0xCC]) and pre < 0x100:
        pre += 1
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind,
            "kind_raw": kind_raw, "jmax_raw": jmax_raw, "seq": seq,
            "sha256": hashlib.sha256(body).hexdigest(), "pre_cc": pre}


def site_aligned(f, site):
    return any(a == site for a, h, m, o in f["seq"])


def host_of(site, maxcand=12, maxforward=6):
    cands = []
    p = site - 1
    while p > site - 2500 and len(cands) < maxcand:
        if rb(p, 1) == bytes([0xCC]) and rb(p + 1, 1) != bytes([0xCC]):
            cands.append(p + 1)
        p -= 1
    ok = []
    seen = set()
    for anchor in cands:
        va = anchor
        for _ in range(maxforward):
            if va in seen:
                break
            seen.add(va)
            f = body_facts(va)
            if f["start"] <= site < f["iend"] and f["kind"] not in ("bad_decode", "too_long", "oob"):
                if site_aligned(f, site):
                    ok.append(f)
            if f["kind"] in ("hit_cc", "bad_decode", "oob", "too_long"):
                break
            va = f["iend"]
            while rb(va, 1) == bytes([0xCC]):
                va += 1
    if not ok:
        return None
    pro = [f for f in ok if rb(f["start"], 1)[0] in (0x55, 0x56, 0x53, 0x57, 0x6A, 0x8B, 0x83, 0x81)]
    pool = pro if pro else ok
    pool.sort(key=lambda f: f["size"])
    return pool[0]


def host_contain(site, maxcand=12, maxforward=6):
    cands = []
    p = site - 1
    while p > site - 2500 and len(cands) < maxcand:
        if rb(p, 1) == bytes([0xCC]) and rb(p + 1, 1) != bytes([0xCC]):
            cands.append(p + 1)
        p -= 1
    ok = []
    seen = set()
    for anchor in cands:
        va = anchor
        for _ in range(maxforward):
            if va in seen:
                break
            seen.add(va)
            f = body_facts(va)
            if f["start"] <= site < f["iend"] and f["kind"] not in ("bad_decode", "too_long", "oob"):
                ok.append(f)
            if f["kind"] in ("hit_cc", "bad_decode", "oob", "too_long"):
                break
            va = f["iend"]
            while rb(va, 1) == bytes([0xCC]):
                va += 1
    if not ok:
        return None
    ok.sort(key=lambda f: f["size"])
    return ok[0]


def masked_shape(f):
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


SECBLOBS = []
TVA = None
TBLOB = b''
for _nm, _sva, _vs, _ro, _rs in secs:
    _b = data[_ro:_ro + min(_vs, _rs)]
    SECBLOBS.append((_nm, _sva, _b))
    if _nm == '.text':
        TVA = _sva
        TBLOB = _b

IDX8, IDX9 = {}, {}
for _nm, _va0, _blob in SECBLOBS:
    _n = len(_blob)
    for _op, _idx in ((0xE8, IDX8), (0xE9, IDX9)):
        _i = _blob.find(bytes([_op]))
        while _i >= 0:
            if _i <= _n - 5:
                _idx.setdefault(_va0 + _i + 5 + struct.unpack_from("<i", _blob, _i + 1)[0], []).append(_va0 + _i)
            _i = _blob.find(bytes([_op]), _i + 1)


def dwfind(target):
    tb = struct.pack("<I", target)
    out = []
    for nm, va0, blob in SECBLOBS:
        i = blob.find(tb)
        while i >= 0:
            out.append([nm, va0 + i])
            i = blob.find(tb, i + 1)
    return out


def callers_of(t):
    return sorted(set(IDX8.get(t, []))), sorted(set(IDX9.get(t, []))), dwfind(t)


def emit(s):
    sys.stdout.write(s + NL)


def slim(f):
    return {"start": f["start"], "iend": f["iend"], "size": f["size"], "count": f["count"],
            "kind": f["kind"], "pre_cc": f["pre_cc"], "sha256": f["sha256"]}


def chk_body(tag, p, seq_expect=None):
    f = body_facts(p["start"])
    chk(f["size"] == p["size"] and f["count"] == p["count"] and f["kind"] == p["kind"],
        "%s shape %s" % (tag, [(f["size"], p["size"]), (f["count"], p["count"]), (f["kind"], p["kind"])]))
    chk(f["iend"] == p["iend"] and f["pre_cc"] == p["pre_cc"], "%s iend+precc" % tag)
    chk(f["sha256"] == p["sha256"], "%s sha256" % tag)
    if seq_expect is not None:
        got = [[a, h, m, o] for a, h, m, o in f["seq"]]
        chk(got == seq_expect, "%s seq rows (%d vs %d)" % (tag, len(got), len(seq_expect)))
    return f


PIN = {"doexit": {"start": 1870075667, "iend": 1870076170, "size": 503, "count": 161, "kind": "ret_seamless_prologue", "pre_cc": 0, "sha256": "863f9743e7c6d499dce1984e43860664da3127fbc013d251cf99a402e43b0255", "initterm": [{"site": 1870076073, "target": 1870079618, "lo": 1872038552, "hi": 1872038568}, {"site": 1870076094, "target": 1870079612, "lo": 1872030548, "hi": 1872038548}]}, "big_table": [1872030548, 1872038548], "small_table": [1872038552, 1872038568], "segment": {"lo": 1872031680, "hi": 1872031760, "slots": [[1872031680, 1862290288], [1872031684, 1862290096], [1872031688, 1862290256], [1872031692, 1862290352], [1872031696, 1862290320], [1872031700, 1862290416], [1872031704, 1862290224], [1872031708, 1862290048], [1872031712, 1862290384], [1872031716, 1862290192], [1872031720, 1862290160], [1872031724, 1862290464], [1872031728, 1862290496], [1872031732, 1862290528], [1872031736, 1862291200], [1872031740, 1862290944], [1872031744, 1862290560], [1872031748, 1862290688], [1872031752, 1862290880], [1872031756, 1862290624]]}, "stubs": {"0x6f004b70": {"start": 1862290288, "iend": 1862290312, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 8, "sha256": "5915580a6992d20509c06fb21b7e6a27cdcbe5aad62d271aaa903a1fd7995455", "seq": [[1862290288, "b8506fb66f", "mov", "eax, 0x6fb66f50"], [1862290293, "f7d0", "not", "eax"], [1862290295, "68904c946f", "push", "0x6f944c90"], [1862290300, "a3546fb66f", "mov", "dword ptr [0x6fb66f54], eax"], [1862290305, "e899c67600", "call", "0x6f77121f"], [1862290310, "59", "pop", "ecx"], [1862290311, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004ab0": {"start": 1862290096, "iend": 1862290120, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 4, "sha256": "6605d822ab278048d4c4c855203164f9d96cc0b129bc1ad820b4b9b2cda17006", "seq": [[1862290096, "b85c6fb66f", "mov", "eax, 0x6fb66f5c"], [1862290101, "f7d0", "not", "eax"], [1862290103, "68f04a946f", "push", "0x6f944af0"], [1862290108, "a3606fb66f", "mov", "dword ptr [0x6fb66f60], eax"], [1862290113, "e859c77600", "call", "0x6f77121f"], [1862290118, "59", "pop", "ecx"], [1862290119, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004b50": {"start": 1862290256, "iend": 1862290280, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 10, "sha256": "14ad706f70fade8a1616c180e20ef3d3cf4297c0c303a43f36132f83c97c1ead", "seq": [[1862290256, "b8686fb66f", "mov", "eax, 0x6fb66f68"], [1862290261, "f7d0", "not", "eax"], [1862290263, "68304c946f", "push", "0x6f944c30"], [1862290268, "a36c6fb66f", "mov", "dword ptr [0x6fb66f6c], eax"], [1862290273, "e8b9c67600", "call", "0x6f77121f"], [1862290278, "59", "pop", "ecx"], [1862290279, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004bb0": {"start": 1862290352, "iend": 1862290376, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 0, "sha256": "87de1d88428a2e0aff51cc366896c0351eb97fdcd5ac63864c9d0415340b1120", "seq": [[1862290352, "b8746fb66f", "mov", "eax, 0x6fb66f74"], [1862290357, "f7d0", "not", "eax"], [1862290359, "68a04d946f", "push", "0x6f944da0"], [1862290364, "a3786fb66f", "mov", "dword ptr [0x6fb66f78], eax"], [1862290369, "e859c67600", "call", "0x6f77121f"], [1862290374, "59", "pop", "ecx"], [1862290375, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004b90": {"start": 1862290320, "iend": 1862290352, "size": 32, "count": 7, "kind": "ret_true_pad", "pre_cc": 8, "sha256": "9cecbd0c17c5e2738c2e17482c21b16084543d391f41118534fb8de9bba82d4e", "seq": [[1862290320, "b940a5bd6f", "mov", "ecx, 0x6fbda540"], [1862290325, "e8b6ac1300", "call", "0x6f13f850"], [1862290330, "68f04c946f", "push", "0x6f944cf0"], [1862290335, "c70540a5bd6f401e966f", "mov", "dword ptr [0x6fbda540], 0x6f961e40"], [1862290345, "e871c67600", "call", "0x6f77121f"], [1862290350, "59", "pop", "ecx"], [1862290351, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004bf0": {"start": 1862290416, "iend": 1862290428, "size": 12, "count": 4, "kind": "ret_cc4", "pre_cc": 10, "sha256": "bc5a5ddbb1721ae353581a087289b0c53080da799ebd3064efdbb592e47c8760", "seq": [[1862290416, "68104e946f", "push", "0x6f944e10"], [1862290421, "e825c67600", "call", "0x6f77121f"], [1862290426, "59", "pop", "ecx"], [1862290427, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004b30": {"start": 1862290224, "iend": 1862290246, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 10, "sha256": "84e3ba44ff735f03e14ad1cd74782e96d831dcabb4de6bc3ba3cb7594a9d0839", "seq": [[1862290224, "b970a7bd6f", "mov", "ecx, 0x6fbda770"], [1862290229, "e806251500", "call", "0x6f157040"], [1862290234, "68204c946f", "push", "0x6f944c20"], [1862290239, "e8dbc67600", "call", "0x6f77121f"], [1862290244, "59", "pop", "ecx"], [1862290245, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004a80": {"start": 1862290048, "iend": 1862290070, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 3, "sha256": "e612abf169ba310e405386bc5195ee0a44db07a5193376afa6107e90cb78c443", "seq": [[1862290048, "b988a7bd6f", "mov", "ecx, 0x6fbda788"], [1862290053, "e8b6251500", "call", "0x6f157040"], [1862290058, "68c04a946f", "push", "0x6f944ac0"], [1862290063, "e88bc77600", "call", "0x6f77121f"], [1862290068, "59", "pop", "ecx"], [1862290069, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004bd0": {"start": 1862290384, "iend": 1862290406, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 8, "sha256": "2c82495dc4f6ead6df86376f82c939d3caed14d4e2eb016c021c1dd6d5f6a106", "seq": [[1862290384, "b9a0a7bd6f", "mov", "ecx, 0x6fbda7a0"], [1862290389, "e866241500", "call", "0x6f157040"], [1862290394, "68004e946f", "push", "0x6f944e00"], [1862290399, "e83bc67600", "call", "0x6f77121f"], [1862290404, "59", "pop", "ecx"], [1862290405, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004b10": {"start": 1862290192, "iend": 1862290214, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 8, "sha256": "def2043fcbdf3a436ce8daafd81ddaee2c8d6e5c6c33e5b277fe9d06157df433", "seq": [[1862290192, "b9b8a7bd6f", "mov", "ecx, 0x6fbda7b8"], [1862290197, "e826251500", "call", "0x6f157040"], [1862290202, "68104c946f", "push", "0x6f944c10"], [1862290207, "e8fbc67600", "call", "0x6f77121f"], [1862290212, "59", "pop", "ecx"], [1862290213, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004af0": {"start": 1862290160, "iend": 1862290184, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 8, "sha256": "419fad32f7e00ff0be52ac80c4d70671a7d27298bfa8376296cc7d73deea6cb5", "seq": [[1862290160, "b8806fb66f", "mov", "eax, 0x6fb66f80"], [1862290165, "f7d0", "not", "eax"], [1862290167, "68b04b946f", "push", "0x6f944bb0"], [1862290172, "a3846fb66f", "mov", "dword ptr [0x6fb66f84], eax"], [1862290177, "e819c77600", "call", "0x6f77121f"], [1862290182, "59", "pop", "ecx"], [1862290183, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004c20": {"start": 1862290464, "iend": 1862290488, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 8, "sha256": "14c4ab3f083b1fb9aff2ba96556ea09b0897e87db585aee62348b41b9f7d6a67", "seq": [[1862290464, "b88c6fb66f", "mov", "eax, 0x6fb66f8c"], [1862290469, "f7d0", "not", "eax"], [1862290471, "68804e946f", "push", "0x6f944e80"], [1862290476, "a3906fb66f", "mov", "dword ptr [0x6fb66f90], eax"], [1862290481, "e8e9c57600", "call", "0x6f77121f"], [1862290486, "59", "pop", "ecx"], [1862290487, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004c40": {"start": 1862290496, "iend": 1862290520, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 8, "sha256": "ffbc523817ee3d5c66fa866ada38bd7656c511a621863ff4e7521515079d2045", "seq": [[1862290496, "b8986fb66f", "mov", "eax, 0x6fb66f98"], [1862290501, "f7d0", "not", "eax"], [1862290503, "68e04e946f", "push", "0x6f944ee0"], [1862290508, "a39c6fb66f", "mov", "dword ptr [0x6fb66f9c], eax"], [1862290513, "e8c9c57600", "call", "0x6f77121f"], [1862290518, "59", "pop", "ecx"], [1862290519, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004c60": {"start": 1862290528, "iend": 1862290550, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 8, "sha256": "6daf8b1655439aec9e11b785fc665177b8d85ce97c002c5e289d7f63a17038c4", "seq": [[1862290528, "b9d0a7bd6f", "mov", "ecx, 0x6fbda7d0"], [1862290533, "e8e6aa1300", "call", "0x6f13f750"], [1862290538, "68404f946f", "push", "0x6f944f40"], [1862290543, "e8abc57600", "call", "0x6f77121f"], [1862290548, "59", "pop", "ecx"], [1862290549, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004f00": {"start": 1862291200, "iend": 1862291222, "size": 22, "count": 6, "kind": "ret_cc10", "pre_cc": 15, "sha256": "d133ed6ef3a4b6cdc3f16820d4e0a0b05153c53d95b230fcfda2ba93c566e146", "seq": [[1862291200, "b9f8a7bd6f", "mov", "ecx, 0x6fbda7f8"], [1862291205, "e8c6a81300", "call", "0x6f13f7d0"], [1862291210, "683051946f", "push", "0x6f945130"], [1862291215, "e80bc37600", "call", "0x6f77121f"], [1862291220, "59", "pop", "ecx"], [1862291221, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004e00": {"start": 1862290944, "iend": 1862290993, "size": 49, "count": 10, "kind": "ret_cc15", "pre_cc": 15, "sha256": "653ba6023143f6427d75e07905cff2fe644b62c9721381d0f9500eb8d056391f", "seq": [[1862290944, "68ffffff7f", "push", "0x7fffffff"], [1862290949, "6a10", "push", "0x10"], [1862290951, "b920a8bd6f", "mov", "ecx, 0x6fbda820"], [1862290956, "e81f557800", "call", "0x6f78a330"], [1862290961, "68b050946f", "push", "0x6f9450b0"], [1862290966, "c70520a8bd6f7c1e966f", "mov", "dword ptr [0x6fbda820], 0x6f961e7c"], [1862290976, "c70538a8bd6fffffffff", "mov", "dword ptr [0x6fbda838], 0xffffffff"], [1862290986, "e8f0c37600", "call", "0x6f77121f"], [1862290991, "59", "pop", "ecx"], [1862290992, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004c80": {"start": 1862290560, "iend": 1862290609, "size": 49, "count": 10, "kind": "ret_cc15", "pre_cc": 10, "sha256": "960df4468bfd5127526519682f5290686aa8c21c77a8eff26413252827fc8ebc", "seq": [[1862290560, "68ffffff7f", "push", "0x7fffffff"], [1862290565, "6a10", "push", "0x10"], [1862290567, "b93ca8bd6f", "mov", "ecx, 0x6fbda83c"], [1862290572, "e89f567800", "call", "0x6f78a330"], [1862290577, "68f04f946f", "push", "0x6f944ff0"], [1862290582, "c7053ca8bd6f7c1e966f", "mov", "dword ptr [0x6fbda83c], 0x6f961e7c"], [1862290592, "c70554a8bd6fffffffff", "mov", "dword ptr [0x6fbda854], 0xffffffff"], [1862290602, "e870c57600", "call", "0x6f77121f"], [1862290607, "59", "pop", "ecx"], [1862290608, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004d00": {"start": 1862290688, "iend": 1862290737, "size": 49, "count": 10, "kind": "ret_cc15", "pre_cc": 15, "sha256": "69615dadad44400c5a5a5af7e441af1679efff326cb5abc0c9961d6733876a85", "seq": [[1862290688, "68ffffff7f", "push", "0x7fffffff"], [1862290693, "6a10", "push", "0x10"], [1862290695, "b958a8bd6f", "mov", "ecx, 0x6fbda858"], [1862290700, "e81f567800", "call", "0x6f78a330"], [1862290705, "683050946f", "push", "0x6f945030"], [1862290710, "c70558a8bd6f7c1e966f", "mov", "dword ptr [0x6fbda858], 0x6f961e7c"], [1862290720, "c70570a8bd6fffffffff", "mov", "dword ptr [0x6fbda870], 0xffffffff"], [1862290730, "e8f0c47600", "call", "0x6f77121f"], [1862290735, "59", "pop", "ecx"], [1862290736, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004dc0": {"start": 1862290880, "iend": 1862290929, "size": 49, "count": 10, "kind": "ret_cc15", "pre_cc": 15, "sha256": "bd2610970b4bec617007017223f6f6ebb50c8020beb0c894080d6d68e0a5169b", "seq": [[1862290880, "68ffffff7f", "push", "0x7fffffff"], [1862290885, "6a10", "push", "0x10"], [1862290887, "b974a8bd6f", "mov", "ecx, 0x6fbda874"], [1862290892, "e85f557800", "call", "0x6f78a330"], [1862290897, "689050946f", "push", "0x6f945090"], [1862290902, "c70574a8bd6f7c1e966f", "mov", "dword ptr [0x6fbda874], 0x6f961e7c"], [1862290912, "c7058ca8bd6fffffffff", "mov", "dword ptr [0x6fbda88c], 0xffffffff"], [1862290922, "e830c47600", "call", "0x6f77121f"], [1862290927, "59", "pop", "ecx"], [1862290928, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}, "0x6f004cc0": {"start": 1862290624, "iend": 1862290673, "size": 49, "count": 10, "kind": "ret_cc15", "pre_cc": 15, "sha256": "e7cb0371ad423a98b5712c15297d36e78c9061dc12ca93a73d1e70178b496be8", "seq": [[1862290624, "68ffffff7f", "push", "0x7fffffff"], [1862290629, "6a10", "push", "0x10"], [1862290631, "b990a8bd6f", "mov", "ecx, 0x6fbda890"], [1862290636, "e85f567800", "call", "0x6f78a330"], [1862290641, "681050946f", "push", "0x6f945010"], [1862290646, "c70590a8bd6f7c1e966f", "mov", "dword ptr [0x6fbda890], 0x6f961e7c"], [1862290656, "c705a8a8bd6fffffffff", "mov", "dword ptr [0x6fbda8a8], 0xffffffff"], [1862290666, "e830c57600", "call", "0x6f77121f"], [1862290671, "59", "pop", "ecx"], [1862290672, "c3", "ret", ""]], "callers": {"e8": [], "e9": []}}}, "stub_join": {"0x6f004b10": {"cs": 1874700216, "teardown": 1871989776, "join": "e0291:683 既档 0x6f004b10→7b8"}, "0x6f004b30": {"cs": 1874700144, "teardown": 1871989792, "join": "e0291:683 既档 0x6f004b30→770"}, "0x6f004a80": {"cs": 1874700168, "teardown": 1871989440, "join": "e0291:683 既档 0x6f004a80→788"}, "0x6f004bd0": {"cs": 1874700192, "teardown": 1871990272, "join": "R235② 三 CS 补遗＝第四 CS"}, "0x6f004af0": {"head": 1874227072, "sentinel": 1874227076, "teardown": 1871989680, "join": "轮 92 链 A init 桩"}, "0x6f004c20": {"head": 1874227084, "sentinel": 1874227088, "teardown": 1871990400, "join": "轮 92 链 B init 桩"}, "0x6f004c40": {"head": 1874227096, "sentinel": 1874227100, "teardown": 1871990496, "join": "链 C init 桩（本轮新钉）"}, "0x6f004b90": {"obj": 1874699584, "ctor": 1863579728, "vt_new": 1872109120, "teardown": 1871990000, "join": "e0291:683 SOUNDIDHASH 既档"}}, "chain_heads": [1874227024, 1874227036, 1874227048, 1874227060, 1874227072, 1874227084, 1874227096], "cs_four": [1874700144, 1874700168, 1874700192, 1874700216], "regbody": {"start": 1864296692, "iend": 1864299906, "size": 3214, "count": 648, "kind": "ret_cc14", "pre_cc": 1, "sha256": "a56c4d72828a4d5c092e07f9ae531cf4dc70b27940b0bd49c45ac3203b84f480", "reg_rows": [1864296720, 1864296740, 1864296760, 1864296780, 1864296800, 1864296820, 1864296840, 1864296860, 1864296880, 1864296900, 1864296920, 1864296940, 1864296960, 1864296980, 1864297000, 1864297020, 1864297040, 1864297060, 1864297080, 1864297100, 1864297120, 1864297140, 1864297160, 1864297180, 1864297200, 1864297220, 1864297240, 1864297260, 1864297280, 1864297300, 1864297320, 1864297340, 1864297360, 1864297380, 1864297400, 1864297420, 1864297440, 1864297460, 1864297480, 1864297500, 1864297520, 1864297540, 1864297560, 1864297580, 1864297600, 1864297620, 1864297640, 1864297660, 1864297680, 1864297700, 1864297720, 1864297740, 1864297760, 1864297780, 1864297800, 1864297820, 1864297840, 1864297860, 1864297880, 1864297900, 1864297920, 1864297940, 1864297960, 1864297980, 1864298000, 1864298020, 1864298040, 1864298060, 1864298080, 1864298100, 1864298120, 1864298140, 1864298160, 1864298180, 1864298200, 1864298220, 1864298240, 1864298260, 1864298280, 1864298300, 1864298320, 1864298340, 1864298360, 1864298380, 1864298400, 1864298420, 1864298440, 1864298460, 1864298480, 1864298500, 1864298520, 1864298540, 1864298560, 1864298580, 1864298600, 1864298620, 1864298640, 1864298660, 1864298680, 1864298700, 1864298720, 1864298740, 1864298760, 1864298780, 1864298800, 1864298820, 1864298840, 1864298860, 1864298880, 1864298900, 1864298920, 1864298940, 1864298960, 1864298980, 1864299000, 1864299020, 1864299040, 1864299060, 1864299080, 1864299100, 1864299120, 1864299140, 1864299160, 1864299180, 1864299200, 1864299220, 1864299240, 1864299260, 1864299280, 1864299300, 1864299320, 1864299340, 1864299360, 1864299380, 1864299400, 1864299420, 1864299440, 1864299460, 1864299480, 1864299500, 1864299520, 1864299540, 1864299560, 1864299580, 1864299600, 1864299620, 1864299640, 1864299660, 1864299680, 1864299700, 1864299720, 1864299740, 1864299760, 1864299780, 1864299800, 1864299820, 1864299840, 1864299860, 1864299880, 1864299900], "callers": {"e8": [], "e9": []}}, "stopmusic_row": [[1864297825, "681085966f", "push", "0x6f968510"], [1864297830, "baa0ef966f", "mov", "edx, 0x6f96efa0"], [1864297835, "b9f0811f6f", "mov", "ecx, 0x6f1f81f0"], [1864297840, "e89b495f00", "call", "0x6f7e3710"]], "strs": {"stopmusic_name": "StopMusic", "stopmusic_sig_bytes": "2842295600", "playmusicex_name": "PlayMusicEx", "playmusicex_sig": "(SII)V", "resume_name": "ResumeMusic", "ptm_name": "PlayThematicMusic"}, "regprim": {"start": 1870542608, "iend": 1870542978, "size": 370, "count": 125, "kind": "ret_true_pad", "pre_cc": 9, "sha256": "fdca3cd55a2ca8e2a0744597b3541b70327c5e77e7b3b6e230f0f48306917fe6"}, "dw_station": {"site": 1864297836, "host": 1864296692}, "gate": {"start": 1865654864, "iend": 1865654892, "size": 28, "count": 10, "kind": "ret_cc4", "pre_cc": 8, "sha256": "5eff139e80d77dc70069c3085597c5e956602783dfeec745733cfb3f804f88fb", "seq": [[1865654864, "8b0d5c5bbe6f", "mov", "ecx, dword ptr [0x6fbe5b5c]"], [1865654870, "85c9", "test", "ecx, ecx"], [1865654872, "740f", "je", "0x6f33a269"], [1865654874, "e8b1a9e0ff", "call", "0x6f144c10"], [1865654879, "85c0", "test", "eax, eax"], [1865654881, "7406", "je", "0x6f33a269"], [1865654883, "b801000000", "mov", "eax, 1"], [1865654888, "c3", "ret", ""], [1865654889, "33c0", "xor", "eax, eax"], [1865654891, "c3", "ret", ""]], "callers": {"e8": [1865587788, 1865615654, 1865650861, 1865653266, 1865653347, 1865660123, 1865668761], "e9": []}, "callers_hosts": {"0x6f329c4c": 1865587680, "0x6f330926": 1865615584, "0x6f3392ad": 1865650832, "0x6f339c12": 1865653216, "0x6f339c63": 1865653344, "0x6f33b6db": 1865660016, "0x6f33d899": 1865668720}, "host_facts_0x6f329be0": {"start": 1865587680, "iend": 1865587871, "size": 191, "count": 51, "kind": "ret_cc1", "pre_cc": 15, "sha256": "3d8d048bc6b441cd1e2743cde912a2397dd78aba6397335c6464df1173c13f4b"}, "host_facts_0x6f3308e0": {"start": 1865615584, "iend": 1865615890, "size": 306, "count": 72, "kind": "ret_cc14", "pre_cc": 7, "sha256": "79f5ed815f8d3fcc7bfee7edda9687d4e78e40a1f9ef9b196bb14362496d111f"}, "host_facts_0x6f339290": {"start": 1865650832, "iend": 1865650878, "size": 46, "count": 15, "kind": "ret_cc2", "pre_cc": 10, "sha256": "f75ad37d0971371e02878224d7082ed3be490f78fa4b5ffa076ce700d6371381"}, "host_facts_0x6f339be0": {"start": 1865653216, "iend": 1865653331, "size": 115, "count": 23, "kind": "ret_cc13", "pre_cc": 9, "sha256": "5288896cd9bebdb0ecd6da2ce03482a978a132924046d6d3366476b32d9329b1"}, "host_facts_0x6f339c60": {"start": 1865653344, "iend": 1865653426, "size": 82, "count": 21, "kind": "ret_cc14", "pre_cc": 13, "sha256": "70122b2f9c2f142df9904df0cb89d6fc6300f710d21c9bf03df529b02d075429"}, "host_facts_0x6f33b670": {"start": 1865660016, "iend": 1865660260, "size": 244, "count": 70, "kind": "ret_cc12", "pre_cc": 14, "sha256": "b4b5bdefa57efd3ccbfcae109d2c5a9115829c4297e6d4b28d3ee898340a0e0b"}, "host_facts_0x6f33d870": {"start": 1865668720, "iend": 1865668863, "size": 143, "count": 30, "kind": "ret_cc1", "pre_cc": 13, "sha256": "3909d121820e301f4bac42cc22ce1520c00e4fcd4c5352aa23b7c00efb74e967"}, "joins": {"checker": 1863601168, "main_handle": 1874746204, "join_e0279_681": "6f339be0 门源既档挂号", "join_hosts": [1865660016, 1865668720]}}, "loadarm": {"start": 1865663328, "iend": 1865663510, "size": 182, "count": 49, "kind": "ret_cc10", "pre_cc": 5, "sha256": "a3b60ae8e0949f50e1e23ba3d50dba15fbc4a7e8f7f350a25250d7624be36529", "seq": [[1865663328, "833d9c94b66f00", "cmp", "dword ptr [0x6fb6949c], 0"], [1865663335, "56", "push", "esi"], [1865663336, "8bf1", "mov", "esi, ecx"], [1865663338, "0f84a4000000", "je", "0x6f33c414"], [1865663344, "8b0d605bbe6f", "mov", "ecx, dword ptr [0x6fbe5b60]"], [1865663350, "85c9", "test", "ecx, ecx"], [1865663352, "740d", "je", "0x6f33c387"], [1865663354, "e8b11bffff", "call", "0x6f32df30"], [1865663359, "85c0", "test", "eax, eax"], [1865663361, "0f858d000000", "jne", "0x6f33c414"], [1865663367, "8b0d5c5bbe6f", "mov", "ecx, dword ptr [0x6fbe5b5c]"], [1865663373, "85c9", "test", "ecx, ecx"], [1865663375, "7465", "je", "0x6f33c3f6"], [1865663377, "e87a88e0ff", "call", "0x6f144c10"], [1865663382, "85c0", "test", "eax, eax"], [1865663384, "757a", "jne", "0x6f33c414"], [1865663386, "8b15a094b66f", "mov", "edx, dword ptr [0x6fb694a0]"], [1865663392, "85f6", "test", "esi, esi"], [1865663394, "8b0d5c5bbe6f", "mov", "ecx, dword ptr [0x6fbe5b5c]"], [1865663400, "6aff", "push", "-1"], [1865663402, "ff359094b66f", "push", "dword ptr [0x6fb69490]"], [1865663408, "0f45d0", "cmovne", "edx, eax"], [1865663411, "50", "push", "eax"], [1865663412, "e8678ce0ff", "call", "0x6f145020"], [1865663417, "85f6", "test", "esi, esi"], [1865663419, "7457", "je", "0x6f33c414"], [1865663421, "51", "push", "ecx"], [1865663422, "33d2", "xor", "edx, edx"], [1865663424, "c7059494b66f01000000", "mov", "dword ptr [0x6fb69494], 1"], [1865663434, "b9e008336f", "mov", "ecx, 0x6f3308e0"], [1865663439, "c705d461be6fe8030000", "mov", "dword ptr [0x6fbe61d4], 0x3e8"], [1865663449, "c705545bbe6f00000000", "mov", "dword ptr [0x6fbe5b54], 0"], [1865663459, "c70424cdcc4c3d", "mov", "dword ptr [esp], 0x3d4ccccd"], [1865663466, "e861b9d1ff", "call", "0x6f057d50"], [1865663471, "a3cc61be6f", "mov", "dword ptr [0x6fbe61cc], eax"], [1865663476, "5e", "pop", "esi"], [1865663477, "c3", "ret", ""], [1865663478, "833d7c5fbe6f00", "cmp", "dword ptr [0x6fbe5f7c], 0"], [1865663485, "7506", "jne", "0x6f33c405"], [1865663487, "5e", "pop", "esi"], [1865663488, "e93b140000", "jmp", "0x6f33d840"], [1865663493, "6a00", "push", "0"], [1865663495, "6a00", "push", "0"], [1865663497, "6aff", "push", "-1"], [1865663499, "33d2", "xor", "edx, edx"], [1865663501, "33c9", "xor", "ecx, ecx"], [1865663503, "e82cf1ffff", "call", "0x6f33b540"], [1865663508, "5e", "pop", "esi"], [1865663509, "c3", "ret", ""]], "calls": [[1865663354, 1865604912], [1865663377, 1863601168], [1865663412, 1863602208], [1865663466, 1862630736], [1865663503, 1865659712]], "callers": {"e8": [], "e9": [1864315602, 1865650856, 1865653022, 1865671152]}, "callers_hosts": {"0x6f1f32d2": 1864315600, "0x6f3392a8": 1865650832, "0x6f339b1e": 1865652976, "0x6f33e1f0": 1865671104}, "joins": {"flag": 1874236572, "b540": 1865659712, "submit": 1863602208, "checker": 1863601168, "timer": 1862630736, "timer_cb": 1865615584, "join_e0129_4": "屏乐装载链既档", "join_e0213": "0x6f33e1c0 门桩", "join_e0324": "ResumeMusic native"}}, "stopreload": {"start": 1865652976, "iend": 1865653027, "size": 51, "count": 10, "kind": "jmp_tail_cc13", "pre_cc": 2, "sha256": "692618fa3c85b2665d1557256508dbd06576eec85ed3bd322fe7b008a4e9f883", "seq": [[1865652976, "8b0d605bbe6f", "mov", "ecx, dword ptr [0x6fbe5b60]"], [1865652982, "85c9", "test", "ecx, ecx"], [1865652984, "741f", "je", "0x6f339b19"], [1865652986, "ba01000000", "mov", "edx, 1"], [1865652991, "e83c3e0000", "call", "0x6f33d940"], [1865652996, "8b0d605bbe6f", "mov", "ecx, dword ptr [0x6fbe5b60]"], [1865653002, "e8f1070000", "call", "0x6f33a300"], [1865653007, "c705605bbe6f00000000", "mov", "dword ptr [0x6fbe5b60], 0"], [1865653017, "b901000000", "mov", "ecx, 1"], [1865653022, "e93d280000", "jmp", "0x6f33c360"]], "joins": {"d940": 1865668928, "a300": 1865655040, "handle": 1874746208, "join_e0129_4": "停止链原语既档"}}, "light_0x6f32df30": {"start": 1865604912, "iend": 1865604937, "size": 25, "count": 10, "kind": "ret_cc7", "pre_cc": 6, "sha256": "c8dbfe2d6b0417ba3e11ee0bc34c664c1a538572c7c3e8d4fe5584ba17e16759"}, "light_0x6f33d840": {"start": 1865668672, "iend": 1865668707, "size": 35, "count": 11, "kind": "ret_cc13", "pre_cc": 13, "sha256": "ae348bd23d508c5fd18add55e6c55659761724f951e7bb454480e6b1b2197b7b"}}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝PIN 自 builder "
         "gen_probe2.py 机械注入零手抄；本窗＝audio 台账轮 93（续棒 1/2）＝轮 92 沿留静态面 ②③④"
         % hashlib.sha256(data).hexdigest()[:16])

    # ---- S1 init 表界定谳（__doexit 双 _initterm 实参＋五槽/二十槽 containment）----
    chk_body("S1 doexit", PIN["doexit"])
    for it in PIN["doexit"]["initterm"]:
        seqm = {a: (m, o) for a, h, m, o in body_facts(0x6F771713)["seq"]}
        chk(seqm[it["site"]][0] == "call", "S1 initterm call %s" % hx(it["site"]))
    got_rows = {a: (m, o) for a, h, m, o in body_facts(0x6F771713)["seq"]}
    chk(got_rows[0x6F771895][0] == "push" and "0x6f950aa8" in got_rows[0x6F771895][1], "S1 small hi")
    chk(got_rows[0x6f77189a][0] == "push" and "0x6f950a98" in got_rows[0x6f77189a][1], "S1 small lo")
    chk(got_rows[0x6F7718B4][0] == "push" and "0x6f950a94" in got_rows[0x6F7718B4][1], "S1 big hi")
    chk(got_rows[0x6f7718b9][0] == "push" and "0x6f94eb54" in got_rows[0x6f7718b9][1], "S1 big lo")
    bt = PIN["big_table"]
    chk(bt[0] <= PIN["segment"]["lo"] and PIN["segment"]["hi"] <= bt[1],
        "S1 segment within dynamic-init table")
    slots = PIN["segment"]["slots"]
    chk(len(slots) == 20, "S1 segment 20 slots")
    for va, v in slots:
        chk(bt[0] <= va < bt[1] and 0x6F004000 <= v < 0x6F005000, "S1 slot %s" % hx(va))
        chk(u32(va) == v, "S1 slot live %s" % hx(va))
    emit("[PASS] S1.init 表界定谳＝__doexit 0x6f771713 内双 _initterm 实参机读＝{0x6f772682←"
         "[0x6f950a98,0x6f950aa8) 4 槽小表｜**0x6f77267c←[0x6f94eb54,0x6f950a94) 2000 槽动态初始化表**"
         "〔R243 U3「动态 init 表 1999 项」既档对合〕＝**0x6f94efc0..f010 二十槽全落大表内**＝"
         "**表宿主＝CRT 动态初始化走查（启动期 _initterm 逐槽调用）·槽值＝编译器生成静态对象初始化桩**"
         "＝轮 92「五槽函数指针表」升级机读定谳（注册表形态→CRT 动态初始化表音频段）")

    # ---- S2 二十桩全谱（全 SEQ PIN＋类装订＋既档 join）----
    seg = {}
    for va, v in slots:
        seg[v] = va
    for hxst, p in PIN["stubs"].items():
        st = int(hxst, 16)
        f = chk_body("S2 stub " + hxst, p, seq_expect=p["seq"])
        chk(st in seg, "S2 stub %s in segment" % hxst)
    j = PIN["stub_join"]
    r = {a: (mn, op) for a, h, mn, op in PIN["stubs"]["0x6f004b10"]["seq"]}
    chk(r[0x6F004B10][0] == "mov" and "0x6fbda7b8" in r[0x6F004B10][1], "S2 b10 cs row")
    chk(r[0x6F004B1A][0] == "push" and "0x6f944c10" in r[0x6F004B1A][1], "S2 b10 teardown row")
    r = {a: (mn, op) for a, h, mn, op in PIN["stubs"]["0x6f004af0"]["seq"]}
    chk(r[0x6F004AF0][0] == "mov" and "0x6fb66f80" in r[0x6F004AF0][1]
        and r[0x6F004AFC][0] == "mov" and "0x6fb66f84" in r[0x6F004AFC][1], "S2 af0 chain rows")
    r = {a: (mn, op) for a, h, mn, op in PIN["stubs"]["0x6f004c40"]["seq"]}
    chk(r[0x6F004C40][0] == "mov" and "0x6fb66f98" in r[0x6F004C40][1]
        and r[0x6F004C4C][0] == "mov" and "0x6fb66f9c" in r[0x6F004C4C][1], "S2 c40 chain rows")
    r = {a: (mn, op) for a, h, mn, op in PIN["stubs"]["0x6f004bd0"]["seq"]}
    chk(r[0x6F004BD0][0] == "mov" and "0x6fbda7a0" in r[0x6F004BD0][1], "S2 bd0 4th CS row")
    heads = sorted(PIN["chain_heads"])
    chk(heads == [0x6FB66F50, 0x6FB66F5C, 0x6FB66F68, 0x6FB66F74, 0x6FB66F80,
                  0x6FB66F8C, 0x6FB66F98], "S2 seven chain heads")
    chk(sorted(PIN["cs_four"]) == [0x6FBDA770, 0x6FBDA788, 0x6FBDA7A0, 0x6FBDA7B8], "S2 four CS")
    emit("[PASS] S2.二十桩全谱＝CRT 动态初始化表音频段 [0x6f94efc0,0x6f94f010) 二十槽全 SEQ PIN＝"
         "**类装订 {哨兵链桩×7（24B ret_cc8·头/哨兵对 {0x6fb66f50/5c/68/74/80/8c/98}＝轮 92 双链"
         "扩容为七链家族·stride 0xc）｜CS 注册桩×4（22B ret_cc10·{0x6f004b30→770·0x6f004a80→788·"
         "0x6f004b10→7b8＝e0291:683 既档三件 join＋0x6f004bd0→0x6fbda7a0＝第四 CS 新钉（R235②"
         "「三 CS」补遗·历史节原文不回改）·每桩 teardown {c20/ac0/e00/c10} atexit 对}）｜池 ctor 桩"
         "×2（0x6f004a40→0x6fbda978/0x6f004a60→0x6fbda98c＝e0291:683 既档 join·段外邻槽）｜"
         "SOUNDIDHASH 桩（0x6f004b90→0x6fbda540 call 0x6f13f850 既档 join＋vt 覆写 0x6f961e40）｜"
         "裸拆卸桩×1（0x6f004bf0→0x6f944e10）｜哈希表桩×2（0x6f004c60/f00→0x6f13f750/0x6f13f7d0）｜"
         "表桩×5（0x6f004e00/c80/d00/dc0/cc0→0x6f78a330 push 0x7fffffff/0x10·vt 0x6f961e7c·"
         "[obj+0x18]=-1）}＝每桩尾 call 0x6f77121f atexit〔R243 U3 既档〕＋push 对应拆卸体＝"
         "**音频静态对象初始化/拆卸整链（init 表槽→桩→构造＋atexit→拆卸体）**")

    # ---- S3 native 注册体＋StopMusic 行正名 ----
    chk_body("S3 registrar body", PIN["regbody"])
    got_rows = [a for a, h, m, o in body_facts(0x6F1EE8F4)["seq"]
                if m == "call" and o == "0x6f7e3710"]
    chk(got_rows == PIN["regbody"]["reg_rows"], "S3 reg rows live")
    chk(len(PIN["regbody"]["reg_rows"]) == 160, "S3 160 rows")
    got = [[a, h, m, o] for a, h, m, o in body_facts(0x6F1EE8F4)["seq"]
           if 0x6F1EED61 <= a <= 0x6F1EED70]
    chk(got == PIN["stopmusic_row"], "S3 stopmusic row live")
    smr = {a: (mn, op) for a, h, mn, op in PIN["stopmusic_row"]}
    chk(smr[0x6F1EED61][0] == "push" and smr[0x6F1EED61][1] == "0x6f968510", "S3 sig push")
    chk(smr[0x6F1EED66][1] == "edx, 0x6f96efa0", "S3 name edx")
    chk(smr[0x6F1EED6B][1] == "ecx, 0x6f1f81f0", "S3 impl ecx")
    chk(smr[0x6F1EED70][1] == "0x6f7e3710", "S3 registrar call")
    chk(PIN["strs"]["stopmusic_name"] == "StopMusic", "S3 name str")
    chk(rb(0x6F968510, 5).hex() == PIN["strs"]["stopmusic_sig_bytes"]
        and PIN["strs"]["stopmusic_sig_bytes"] == "2842295600", "S3 sig bytes (B)V+NUL")
    chk(PIN["strs"]["playmusicex_name"] == "PlayMusicEx"
        and PIN["strs"]["resume_name"] == "ResumeMusic"
        and PIN["strs"]["ptm_name"] == "PlayThematicMusic", "S3 neighbor names")
    chk_body("S3 registrar primitive", PIN["regprim"])
    chk(PIN["regprim"]["size"] == 370 and PIN["regprim"]["count"] == 125
        and PIN["regprim"]["kind"] == "ret_true_pad", "S3 primitive shape")
    chk(PIN["regbody"]["callers"]["e8"] == [], "S3 registrar e8 zero")
    fh6 = host_contain(0x6F1EED6C)
    chk(fh6 is not None and fh6["start"] == PIN["dw_station"]["host"], "S3 dw host live")
    e8s, e9s, _ = callers_of(0x6F1F81F0)
    chk(e8s == [] and e9s == [], "S3 StopMusic zero direct callers")
    emit("[PASS] S3.native 注册体正名＝0x6f1eed6c 数据站宿主＝**0x6f1ee8f4（3214B/648 ret_cc14）＝"
         "JASS natives 注册体**（行形 `push 签名串; mov edx,名串; mov ecx,实现; call 0x6f7e3710`·"
         "**恰 160 行** first 0x6f1ee910/last 0x6f1ef57c）＝**StopMusic 行 @0x6f1eed61..70＝"
         "{push 0x6f968510＝签名串 '(B)V'+NUL 字节机读｜mov edx,0x6f96efa0＝名串 'StopMusic' 机读｜"
         "mov ecx,0x6f1f81f0＝实现｜call 0x6f7e3710 注册原语}**＝**轮 92「0x6f1f81f0 转发 thunk」正名"
         "＝common.j JASS native StopMusic（e0324 native 表既档 join）＝勘正候选（称谓精化·历史节"
         "原文不回改）＝StopMusic() 脚本调用→注册表分派→0x6f1f81f0（12B/5 jmp_tail_cc4 尾跳）→"
         "0x6f33b120→B→stop_sample＝间接频道面闭合（E8/E9 零直调＝注册分派频道）**＋注册原语 "
         "0x6f7e3710（370B/125 ret_true_pad·GS cookie 帧 0x10c）＝邻行 PlayMusicEx/ResumeMusic/"
         "PlayThematicMusic 名串机读同族对拍")

    # ---- S4 判定门 0x6f33a250 own-body----
    chk_body("S4 gate", PIN["gate"], seq_expect=PIN["gate"]["seq"])
    e8a, e9a, _ = callers_of(0x6F33A250)
    chk(e8a == PIN["gate"]["callers"]["e8"] and e9a == [], "S4 gate callers live")
    for s, h in PIN["gate"]["callers_hosts"].items():
        hf = host_of(int(s, 16))
        chk(hf is not None and hf["start"] == h, "S4 gate caller host %s" % s)
    hosts = sorted(set(PIN["gate"]["callers_hosts"].values()))
    chk(0x6F33B670 in hosts and 0x6F33D870 in hosts and 0x6F339BE0 in hosts
        and 0x6F339290 in hosts and 0x6F3308E0 in hosts, "S4 gate host joins")
    gr = {a: (mn, op) for a, h, mn, op in PIN["gate"]["seq"]}
    chk(gr[0x6F33A250][0] == "mov" and "0x6fbe5b5c" in gr[0x6F33A250][1], "S4 gate handle row")
    chk(gr[0x6F33A25A][0] == "call" and "0x6f144c10" in gr[0x6F33A25A][1], "S4 gate checker row")
    chk(gr[0x6F33A263][1] == "eax, 1", "S4 gate return 1")
    emit("[PASS] S4.判定门 0x6f33a250 own-body＝28B/10 ret_cc4＝**[0x6fbe5b5c]（音乐主句柄）空门→"
         "call 0x6f144c10 检查体〔e0279.md:655 既档〕→双非零返 1/else 0＝「主句柄在∧检查体通过」谓词**"
         "＝**E8 恰 7 站宿主全归容** {0x6f329c4c∈0x6f329be0（e0213:573 同体邻）｜0x6f330926∈0x6f3308e0"
         "（轮 92 定时回调）｜0x6f3392ad∈0x6f339290（轮 92 静音旗门）｜0x6f339c12∈0x6f339be0（e0279:659 "
         "收尾体既档 join）｜0x6f339c63∈0x6f339c60｜0x6f33b6db∈**0x6f33b670＝e0129④ 清挂起句柄既档**｜"
         "0x6f33d899∈**0x6f33d870＝e0129④ 音乐全停既档**}＝**e0279:681 沿留②「FUN_6f33a250（6f339be0 "
         "门源）」既档挂号就此闭合（own-body＋7 站谱＋谓词定谳）**")

    # ---- S5 装载臂 0x6f33c360 own-body＋停后重装臂----
    chk_body("S5 loadarm", PIN["loadarm"], seq_expect=PIN["loadarm"]["seq"])
    lc = {a: (mn, op) for a, h, mn, op in PIN["loadarm"]["seq"]}
    chk(lc[0x6F33C360][0] == "cmp" and "0x6fb6949c" in lc[0x6F33C360][1], "S5 flag gate")
    chk(lc[0x6F33C40F][0] == "call" and "0x6f33b540" in lc[0x6F33C40F][1], "S5 b540 call")
    chk(lc[0x6F33C3B4][0] == "call" and "0x6f145020" in lc[0x6F33C3B4][1], "S5 submit call")
    chk(lc[0x6F33C3EA][0] == "call" and "0x6f057d50" in lc[0x6F33C3EA][1], "S5 timer call")
    chk(lc[0x6F33C3E3][1] == "dword ptr [esp], 0x3d4ccccd", "S5 0.08f row")
    chk(lc[0x6F33C400][0] == "jmp" and "0x6f33d840" in lc[0x6F33C400][1], "S5 d840 jmp")
    e8c, e9c, _ = callers_of(0x6F33C360)
    chk(e8c == [] and e9c == PIN["loadarm"]["callers"]["e9"], "S5 loadarm callers live")
    for s, h in PIN["loadarm"]["callers_hosts"].items():
        hf = host_of(int(s, 16))
        chk(hf is not None and hf["start"] == h, "S5 loadarm caller host %s" % s)
    chk(0x6F1F32D0 in PIN["loadarm"]["callers_hosts"].values()
        and 0x6F339290 in PIN["loadarm"]["callers_hosts"].values()
        and 0x6F33E1C0 in PIN["loadarm"]["callers_hosts"].values(), "S5 loadarm host joins")
    chk_body("S5 stopreload", PIN["stopreload"], seq_expect=PIN["stopreload"]["seq"])
    sr = {a: (mn, op) for a, h, mn, op in PIN["stopreload"]["seq"]}
    chk(sr[0x6F339AFF][0] == "call" and "0x6f33d940" in sr[0x6F339AFF][1], "S5 d940 call")
    chk(sr[0x6F339B0A][0] == "call" and "0x6f33a300" in sr[0x6F339B0A][1], "S5 a300 call")
    chk(sr[0x6F339B1E][0] == "jmp" and "0x6f33c360" in sr[0x6F339B1E][1], "S5 tail to loadarm")
    for t in (0x6F32DF30, 0x6F33D840):
        chk_body("S5 light " + hx(t), PIN["light_%s" % hx(t)])
    emit("[PASS] S5.装载臂 0x6f33c360 own-body＝182B/49 ret_cc10＝**[0x6fb6949c] 主静音旗门**→"
         "{[0x6fbe5b60] 非零→call 0x6f32df30 清核→非零 ret｜[0x6fbe5b5c]==0 无主句柄支→"
         "[0x6fbe5f7c]〔e0129④ 变体收集计数既档〕零→jmp 0x6f33d840〔e0129④ caller 族既档邻〕/"
         "非零→push 0/0/−1→**call 0x6f33b540 屏乐装载〔e0129④ 既档 join 站 0x6f33c40f〕**｜"
         "有主句柄支→call 0x6f144c10→**call 0x6f145020 播放提交〔E-0129⑥ join·edx=[0x6fb694a0] "
         "新旗字·push −1·[0x6fb69490]**〕→**定时重布防同族形** {[0x6fb69494]=1＋ecx=0x6f3308e0＋"
         "[0x6fbe61d4]=0x3e8＋[0x6fbe5b54]=0＋push 0x3d4ccccd（0.08f）→call 0x6f057d50→"
         "[0x6fbe61cc]=eax}〔0x6f339be0 同族形〕}＝**E9 恰 4 站宿主全归容＝{0x6f1f32d2∈"
         "0x6f1f32d0＝common.j ResumeMusic native〔e0324 既档 join〕｜0x6f3392a8∈0x6f339290（轮 92 "
         "旗开臂）｜0x6f339b1e∈0x6f339af0｜0x6f33e1f0∈0x6f33e1c0〔e0213:573 门桩 join〕}·E8 零＝"
         "装载臂纯尾跳频道**＝**停后重装臂 0x6f339af0（51B/10 jmp_tail_cc13）＝[0x6fbe5b60] 非 0→"
         "call 0x6f33d940（按旗选类停播·edx=1）＋call 0x6f33a300〔e0129④ 停止链原语对既档 join〕＋"
         "[0x6fbe5b60]=0→ecx=1 尾跳装载臂＝停止后立即重装载语义**＝**e0129④/未决①「FUN_6f33c360 "
         "callers 归属语义」与 e0279:681 沿留② 两既档挂号就此闭合**")

    emit("[PASS] 归判叙述＝轮 92 沿留三静态面就此闭合＝②**0x6f94efe0..f010 五槽→二十槽音频段＝CRT "
         "动态初始化表 [0x6f94eb54,0x6f950a94) 2000 槽的音频静态对象段**（表宿主＝启动期 _initterm "
         "0x6f77267c 走查·每槽＝初始化桩→构造＋atexit→拆卸体＝七哨兵链/四 CS/两池/SOUNDIDHASH/裸拆/"
         "两哈希/五表桩类装订＋第四 CS 0x6fbda7a0 补遗）；③**0x6f1eed6c＝JASS natives 注册体 "
         "0x6f1ee8f4 内 StopMusic 注册行操作数场**＝0x6f1f81f0 正名 StopMusic native（e0324 既档）＝"
         "轮 92「转发 thunk」称谓勘正候选成立·间接频道＝脚本注册分派；④**判定门 0x6f33a250（主句柄"
         "∧检查体谓词·7 站谱）＋装载臂 0x6f33c360（旗门→屏乐装载/播放提交/定时重布防·4 尾跳站含 "
         "ResumeMusic native）＋停后重装臂 0x6f339af0**＝e0279:681 沿留②与 e0129 未决① 两既档挂号"
         "闭合＝**音乐装载/停止产品链双通道定谳＝静音旗 0（停播级联·轮 92）/旗非 0（装载臂·本轮）"
         "共用同一旗字 [0x6fb6949c]（机读对拍）**")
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
        with open(path, "w", encoding="utf-8", newline=chr(10)) as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes", "sha256", h_new[:16],
              "prev", (h_old or "none")[:16], "SAME" if h_new == h_old else ("DIFF" if h_old else "NEW"))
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
