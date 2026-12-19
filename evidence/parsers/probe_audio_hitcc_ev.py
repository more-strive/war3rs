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
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-hitcc-ev.txt")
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


PIN = {"A": {"start": 1863599168, "iend": 1863599365, "size": 197, "count": 65, "kind": "ret_cc11", "pre_cc": 2, "sha256": "c07e21421a809f4fe53339dc6fb3a6c3f55faff3c78db782c5f6ecb493912830", "seq": [[1863599168, "56", "push", "esi"], [1863599169, "57", "push", "edi"], [1863599170, "8bf9", "mov", "edi, ecx"], [1863599172, "8bf2", "mov", "esi, edx"], [1863599174, "85ff", "test", "edi, edi"], [1863599176, "0f84b4000000", "je", "0x6f144502"], [1863599182, "b970a7bd6f", "mov", "ecx, 0x6fbda770"], [1863599187, "e888330100", "call", "0x6f1577e0"], [1863599192, "85f6", "test", "esi, esi"], [1863599194, "7543", "jne", "0x6f14449f"], [1863599196, "8b7720", "mov", "esi, dword ptr [edi + 0x20]"], [1863599199, "85f6", "test", "esi, esi"], [1863599201, "0f848f000000", "je", "0x6f1444f6"], [1863599207, "8b4f24", "mov", "ecx, dword ptr [edi + 0x24]"], [1863599210, "85c9", "test", "ecx, ecx"], [1863599212, "7f04", "jg", "0x6f144472"], [1863599214, "f7d1", "not", "ecx"], [1863599216, "eb08", "jmp", "0x6f14447a"], [1863599218, "8d4720", "lea", "eax, [edi + 0x20]"], [1863599221, "2b4604", "sub", "eax, dword ptr [esi + 4]"], [1863599224, "03c8", "add", "ecx, eax"], [1863599226, "8931", "mov", "dword ptr [ecx], esi"], [1863599228, "8b4f20", "mov", "ecx, dword ptr [edi + 0x20]"], [1863599231, "8b4724", "mov", "eax, dword ptr [edi + 0x24]"], [1863599234, "894104", "mov", "dword ptr [ecx + 4], eax"], [1863599237, "b970a7bd6f", "mov", "ecx, 0x6fbda770"], [1863599242, "c7472000000000", "mov", "dword ptr [edi + 0x20], 0"], [1863599249, "c7472400000000", "mov", "dword ptr [edi + 0x24], 0"], [1863599256, "5f", "pop", "edi"], [1863599257, "5e", "pop", "esi"], [1863599258, "e9a13f0100", "jmp", "0x6f158440"], [1863599263, "83bfac01000003", "cmp", "dword ptr [edi + 0x1ac], 3"], [1863599270, "754e", "jne", "0x6f1444f6"], [1863599272, "8b357c6fb66f", "mov", "esi, dword ptr [0x6fb66f7c]"], [1863599278, "03f7", "add", "esi, edi"], [1863599280, "8b16", "mov", "edx, dword ptr [esi]"], [1863599282, "85d2", "test", "edx, edx"], [1863599284, "7429", "je", "0x6f1444df"], [1863599286, "8b4e04", "mov", "ecx, dword ptr [esi + 4]"], [1863599289, "85c9", "test", "ecx, ecx"], [1863599291, "7f04", "jg", "0x6f1444c1"], [1863599293, "f7d1", "not", "ecx"], [1863599295, "eb07", "jmp", "0x6f1444c8"], [1863599297, "8bc6", "mov", "eax, esi"], [1863599299, "2b4204", "sub", "eax, dword ptr [edx + 4]"], [1863599302, "03c8", "add", "ecx, eax"], [1863599304, "8911", "mov", "dword ptr [ecx], edx"], [1863599306, "8b0e", "mov", "ecx, dword ptr [esi]"], [1863599308, "8b4604", "mov", "eax, dword ptr [esi + 4]"], [1863599311, "894104", "mov", "dword ptr [ecx + 4], eax"], [1863599314, "c70600000000", "mov", "dword ptr [esi], 0"], [1863599320, "c7460400000000", "mov", "dword ptr [esi + 4], 0"], [1863599327, "8b15806fb66f", "mov", "edx, dword ptr [0x6fb66f80]"], [1863599333, "8916", "mov", "dword ptr [esi], edx"], [1863599335, "8b4204", "mov", "eax, dword ptr [edx + 4]"], [1863599338, "894604", "mov", "dword ptr [esi + 4], eax"], [1863599341, "897a04", "mov", "dword ptr [edx + 4], edi"], [1863599344, "8935806fb66f", "mov", "dword ptr [0x6fb66f80], esi"], [1863599350, "5f", "pop", "edi"], [1863599351, "b970a7bd6f", "mov", "ecx, 0x6fbda770"], [1863599356, "5e", "pop", "esi"], [1863599357, "e93e3f0100", "jmp", "0x6f158440"], [1863599362, "5f", "pop", "edi"], [1863599363, "5e", "pop", "esi"], [1863599364, "c3", "ret", ""]], "calls": [[1863599187, 1863677920]], "e9_sites": [1863599258, 1863599357], "ret": [1863599364], "cc_wall": 11, "wall_next": "c3cccc"}, "B": {"start": 1863601664, "iend": 1863601701, "size": 37, "count": 13, "kind": "ret_cc11", "pre_cc": 1, "sha256": "b3d0a37eaa6567b5a0d45fd62f8e3162dcbdff12bd840d8d7931701029cb0430", "seq": [[1863601664, "56", "push", "esi"], [1863601665, "8bf1", "mov", "esi, ecx"], [1863601667, "85f6", "test", "esi, esi"], [1863601669, "741c", "je", "0x6f144e23"], [1863601671, "b970a7bd6f", "mov", "ecx, 0x6fbda770"], [1863601676, "e8cf290100", "call", "0x6f1577e0"], [1863601681, "8bce", "mov", "ecx, esi"], [1863601683, "e8b8c40200", "call", "0x6f1712d0"], [1863601688, "b970a7bd6f", "mov", "ecx, 0x6fbda770"], [1863601693, "5e", "pop", "esi"], [1863601694, "e91d360100", "jmp", "0x6f158440"], [1863601699, "5e", "pop", "esi"], [1863601700, "c3", "ret", ""]], "calls": [[1863601676, 1863677920], [1863601683, 1863783120]], "e9_sites": [1863601694], "ret": [1863601700], "cc_wall": 11, "wall_next": "558bec"}, "census": {"A": {"e8": [], "e9": [], "dw": []}, "B": {"e8": [], "e9": [1865658748], "dw": []}}, "host9": {"start": 1865658656, "iend": 1865658755, "size": 99, "count": 25, "kind": "ret_cc13", "pre_cc": 6, "sha256": "75ab44d85c267c5ecec12a7e109f90216f192b4fa60e07efa64eb83f83b7d2e3", "seq": [[1865658656, "833d5c5bbe6f00", "cmp", "dword ptr [0x6fbe5b5c], 0"], [1865658663, "56", "push", "esi"], [1865658664, "8bf1", "mov", "esi, ecx"], [1865658666, "7455", "je", "0x6f33b181"], [1865658668, "8b0dcc61be6f", "mov", "ecx, dword ptr [0x6fbe61cc]"], [1865658674, "85c9", "test", "ecx, ecx"], [1865658676, "7405", "je", "0x6f33b13b"], [1865658678, "e855c6d1ff", "call", "0x6f057790"], [1865658683, "8b0dd061be6f", "mov", "ecx, dword ptr [0x6fbe61d0]"], [1865658689, "c705cc61be6f00000000", "mov", "dword ptr [0x6fbe61cc], 0"], [1865658699, "85c9", "test", "ecx, ecx"], [1865658701, "7405", "je", "0x6f33b154"], [1865658703, "e83cc6d1ff", "call", "0x6f057790"], [1865658708, "8b0d5c5bbe6f", "mov", "ecx, dword ptr [0x6fbe5b5c]"], [1865658714, "c705d061be6f00000000", "mov", "dword ptr [0x6fbe61d0], 0"], [1865658724, "e8a79ae0ff", "call", "0x6f144c10"], [1865658729, "85c0", "test", "eax, eax"], [1865658731, "7414", "je", "0x6f33b181"], [1865658733, "85f6", "test", "esi, esi"], [1865658735, "5e", "pop", "esi"], [1865658736, "0f856aeaffff", "jne", "0x6f339be0"], [1865658742, "8b0d5c5bbe6f", "mov", "ecx, dword ptr [0x6fbe5b5c]"], [1865658748, "e97f9ce0ff", "jmp", "0x6f144e00"], [1865658753, "5e", "pop", "esi"], [1865658754, "c3", "ret", ""]], "station": 1865658748, "false_start": 1865658692, "cc_byte_at": 1865658691, "cc_byte_val": "cc", "false_size": 63, "false_aligned": True, "true_aligned": True, "false_is_start": False, "false_in_bytes": True, "calls": [[1865658678, 1862629264], [1865658703, 1862629264], [1865658724, 1863601168]]}, "h1": {"start": 1865615584, "iend": 1865615890, "size": 306, "count": 72, "kind": "ret_cc14", "pre_cc": 7, "sha256": "79f5ed815f8d3fcc7bfee7edda9687d4e78e40a1f9ef9b196bb14362496d111f", "station": 1865615699}, "thunk": {"start": 1864335856, "iend": 1864335868, "size": 12, "count": 5, "kind": "jmp_tail_cc4", "pre_cc": 5, "sha256": "cb34cbd1e30ba8f40bc2b2c6194c776ee2768fbdd5b8b7f9237466e6ac6a5f87", "seq": [[1864335856, "55", "push", "ebp"], [1864335857, "8bec", "mov", "ebp, esp"], [1864335859, "8b4d08", "mov", "ecx, dword ptr [ebp + 8]"], [1864335862, "5d", "pop", "ebp"], [1864335863, "e9242f1400", "jmp", "0x6f33b120"]], "station": 1864335863, "dw": [[".text", 1864297836]]}, "flag": {"start": 1865650832, "iend": 1865650878, "size": 46, "count": 15, "kind": "ret_cc2", "pre_cc": 10, "sha256": "f75ad37d0971371e02878224d7082ed3be490f78fa4b5ffa076ce700d6371381", "seq": [[1865650832, "390d9c94b66f", "cmp", "dword ptr [0x6fb6949c], ecx"], [1865650838, "7504", "jne", "0x6f33929c"], [1865650840, "85d2", "test", "edx, edx"], [1865650842, "7421", "je", "0x6f3392bd"], [1865650844, "890d9c94b66f", "mov", "dword ptr [0x6fb6949c], ecx"], [1865650850, "85c9", "test", "ecx, ecx"], [1865650852, "7407", "je", "0x6f3392ad"], [1865650854, "33c9", "xor", "ecx, ecx"], [1865650856, "e9b3300000", "jmp", "0x6f33c360"], [1865650861, "e89e0f0000", "call", "0x6f33a250"], [1865650866, "85c0", "test", "eax, eax"], [1865650868, "7407", "je", "0x6f3392bd"], [1865650870, "33c9", "xor", "ecx, ecx"], [1865650872, "e9631e0000", "jmp", "0x6f33b120"], [1865650877, "c3", "ret", ""]], "station": 1865650872, "callers": {"e8": [], "e9": [1865652820, 1865652966], "dw": []}, "caller_hosts": {"0x6f339a54": 1865652688, "0x6f339ae6": 1865652832}}, "flagbit": {"clear": {"start": 1865652688, "iend": 1865652828, "size": 140, "count": 49, "kind": "ret_cc4", "pre_cc": 0, "sha256": "3ba26043d0d0898e58885f434e21fc271fbf8323fa93167f4de48c51eccd9d8d", "e9_station": 1865652820, "word_row": [1865652689, "8b1da494b66f", "mov", "ebx, dword ptr [0x6fb694a4]"], "tail_row": [1865652820, "e937f8ffff", "jmp", "0x6f339290"], "not_count": 1}, "raise": {"start": 1865652832, "iend": 1865652974, "size": 142, "count": 47, "kind": "ret_cc2", "pre_cc": 4, "sha256": "b38527ecd1592ab3a122b0a03a8524cde455a69ed4f8591ed883a9cc4909d1db", "e9_station": 1865652966, "word_row": [1865652833, "8b1da494b66f", "mov", "ebx, dword ptr [0x6fb694a4]"], "tail_row": [1865652966, "e9a5f7ffff", "jmp", "0x6f339290"], "not_count": 0}}, "arm": {"start": 1865653216, "iend": 1865653331, "size": 115, "count": 23, "kind": "ret_cc13", "pre_cc": 9, "sha256": "5288896cd9bebdb0ecd6da2ce03482a978a132924046d6d3366476b32d9329b1", "seq": [[1865653216, "8b0dd061be6f", "mov", "ecx, dword ptr [0x6fbe61d0]"], [1865653222, "85c9", "test", "ecx, ecx"], [1865653224, "7405", "je", "0x6f339bef"], [1865653226, "e8a1dbd1ff", "call", "0x6f057790"], [1865653231, "8b0dcc61be6f", "mov", "ecx, dword ptr [0x6fbe61cc]"], [1865653237, "c705d061be6f00000000", "mov", "dword ptr [0x6fbe61d0], 0"], [1865653247, "85c9", "test", "ecx, ecx"], [1865653249, "7405", "je", "0x6f339c08"], [1865653251, "e888dbd1ff", "call", "0x6f057790"], [1865653256, "c705cc61be6f00000000", "mov", "dword ptr [0x6fbe61cc], 0"], [1865653266, "e839060000", "call", "0x6f33a250"], [1865653271, "85c0", "test", "eax, eax"], [1865653273, "7437", "je", "0x6f339c52"], [1865653275, "51", "push", "ecx"], [1865653276, "33d2", "xor", "edx, edx"], [1865653278, "c7059494b66f01000000", "mov", "dword ptr [0x6fb69494], 1"], [1865653288, "b9e008336f", "mov", "ecx, 0x6f3308e0"], [1865653293, "c705d461be6fe8030000", "mov", "dword ptr [0x6fbe61d4], 0x3e8"], [1865653303, "c705545bbe6f01000000", "mov", "dword ptr [0x6fbe5b54], 1"], [1865653313, "c70424cdcc4c3d", "mov", "dword ptr [esp], 0x3d4ccccd"], [1865653320, "e803e1d1ff", "call", "0x6f057d50"], [1865653325, "a3cc61be6f", "mov", "dword ptr [0x6fbe61cc], eax"], [1865653330, "c3", "ret", ""]], "caller_station": 1865661452, "caller_host": {"start": 1865661328, "iend": 1865661462, "size": 134, "count": 47, "kind": "ret_cc10", "pre_cc": 2, "sha256": "a1a693cc7b0f6509fd045c2b3d3f916190fd26c0d5ceb89ef228a684e5cb98d7"}, "d940_sites": [1864548624, 1865344156, 1865344611, 1865604751, 1865636852, 1865652991, 1865661358, 1865668735, 1865671551, 1865677230], "d940_site_in_bb90": [1865661358], "timer_rows": [[1865653278, "c7059494b66f01000000", "mov", "dword ptr [0x6fb69494], 1"], [1865653288, "b9e008336f", "mov", "ecx, 0x6f3308e0"], [1865653293, "c705d461be6fe8030000", "mov", "dword ptr [0x6fbe61d4], 0x3e8"], [1865653303, "c705545bbe6f01000000", "mov", "dword ptr [0x6fbe5b54], 1"], [1865653313, "c70424cdcc4c3d", "mov", "dword ptr [esp], 0x3d4ccccd"], [1865653320, "e803e1d1ff", "call", "0x6f057d50"]]}, "globals": {"0x6fb66f7c": {"off": 11949948, "bytes16": "20000000806fb66f0000000020000000", "value": 32, "gref_sites": [1863599274, 1863604870, 1863605848, 1863780150, 1871989681], "gref_hosts": {"0x6f1444aa": 1863599168, "0x6f145a86": 1863604832, "0x6f145e58": 1863605808, "0x6f170736": 1863780080, "0x6f944bb1": 1871989680}}, "0x6fb66f80": {"off": 11949952, "bytes16": "806fb66f00000000200000008c6fb66f", "value": 1874227072, "gref_sites": [1862290161, 1863599329, 1863599346, 1863780205, 1863780222, 1871989692, 1871989715, 1871989728, 1871989742], "gref_hosts": {"0x6f004af1": 1862290160, "0x6f1444e1": 1863599168, "0x6f1444f2": 1863599168, "0x6f17076d": 1863780080, "0x6f17077e": 1863780080, "0x6f944bbc": 1871989680, "0x6f944bd3": 1871989680, "0x6f944be0": 1871989680, "0x6f944bee": 1871989680}}, "0x6fb66f84": {"off": 11949956, "bytes16": "00000000200000008c6fb66f00000000", "value": 0, "gref_sites": [1862290173, 1863605829, 1871989702, 1871989733, 1871989752], "gref_hosts": {"0x6f004afd": 1862290160, "0x6f145e45": 1863605808, "0x6f944bc6": 1871989680, "0x6f944be5": 1871989680, "0x6f944bf8": 1871989680}}, "0x6fb66f88": {"off": 11949960, "bytes16": "200000008c6fb66f0000000020000000", "value": 32, "gref_sites": [1863587739, 1863601388, 1871990401], "gref_hosts": {"0x6f14179b": 1863587680, "0x6f144cec": 1863601184, "0x6f944e81": 1871990400}}, "0x6fb66f8c": {"off": 11949964, "bytes16": "8c6fb66f0000000020000000986fb66f", "value": 1874227084, "gref_sites": [1862290465, 1863587795, 1863587817, 1863601446, 1863601468, 1871990412, 1871990435, 1871990448, 1871990462], "gref_hosts": {"0x6f004c21": 1862290464, "0x6f1417d3": 1863587680, "0x6f1417e9": 1863587680, "0x6f144d26": 1863601184, "0x6f144d3c": 1863601184, "0x6f944e8c": 1871990400, "0x6f944ea3": 1871990400, "0x6f944eb0": 1871990400, "0x6f944ebe": 1871990400}}, "0x6fb66f90": {"off": 11949968, "bytes16": "0000000020000000986fb66f00000000", "value": 0, "gref_sites": [1862290477, 1863591394, 1863605256, 1871990422, 1871990453, 1871990472], "gref_hosts": {"0x6f004c2d": 1862290464, "0x6f1425e2": 1863591387, "0x6f145c08": 1863604832, "0x6f944e96": 1871990400, "0x6f944eb5": 1871990400, "0x6f944ec8": 1871990400}}}, "initA": {"start": 1862290160, "iend": 1862290184, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 8, "sha256": "419fad32f7e00ff0be52ac80c4d70671a7d27298bfa8376296cc7d73deea6cb5", "seq": [[1862290160, "b8806fb66f", "mov", "eax, 0x6fb66f80"], [1862290165, "f7d0", "not", "eax"], [1862290167, "68b04b946f", "push", "0x6f944bb0"], [1862290172, "a3846fb66f", "mov", "dword ptr [0x6fb66f84], eax"], [1862290177, "e819c77600", "call", "0x6f77121f"], [1862290182, "59", "pop", "ecx"], [1862290183, "c3", "ret", ""]], "masked256": "9c412f091ae42dcf3a7480b6ad5f0ab10fe0751080060a8c4b59625505e19cab", "callers": {"e8": [], "e9": [], "dw": [[".rdata", 1872031720]]}}, "initB": {"start": 1862290464, "iend": 1862290488, "size": 24, "count": 7, "kind": "ret_cc8", "pre_cc": 8, "sha256": "14c4ab3f083b1fb9aff2ba96556ea09b0897e87db585aee62348b41b9f7d6a67", "masked256": "9c412f091ae42dcf3a7480b6ad5f0ab10fe0751080060a8c4b59625505e19cab", "callers": {"e8": [], "e9": [], "dw": [[".rdata", 1872031724]]}}, "tdA": {"start": 1871989680, "iend": 1871989761, "size": 81, "count": 20, "kind": "ret_cc15", "pre_cc": 15, "sha256": "8b4bc3978840514f02277bfc20e6a43bbdfc6c9391c0a6040cdfedb23bff7890", "seq": [[1871989680, "b97c6fb66f", "mov", "ecx, 0x6fb66f7c"], [1871989685, "e8761580ff", "call", "0x6f146130"], [1871989690, "8b15806fb66f", "mov", "edx, dword ptr [0x6fb66f80]"], [1871989696, "85d2", "test", "edx, edx"], [1871989698, "743c", "je", "0x6f944c00"], [1871989700, "8b0d846fb66f", "mov", "ecx, dword ptr [0x6fb66f84]"], [1871989706, "85c9", "test", "ecx, ecx"], [1871989708, "7f04", "jg", "0x6f944bd2"], [1871989710, "f7d1", "not", "ecx"], [1871989712, "eb0a", "jmp", "0x6f944bdc"], [1871989714, "b8806fb66f", "mov", "eax, 0x6fb66f80"], [1871989719, "2b4204", "sub", "eax, dword ptr [edx + 4]"], [1871989722, "03c8", "add", "ecx, eax"], [1871989724, "8911", "mov", "dword ptr [ecx], edx"], [1871989726, "8b0d806fb66f", "mov", "ecx, dword ptr [0x6fb66f80]"], [1871989732, "a1846fb66f", "mov", "eax, dword ptr [0x6fb66f84]"], [1871989737, "894104", "mov", "dword ptr [ecx + 4], eax"], [1871989740, "c705806fb66f00000000", "mov", "dword ptr [0x6fb66f80], 0"], [1871989750, "c705846fb66f00000000", "mov", "dword ptr [0x6fb66f84], 0"], [1871989760, "c3", "ret", ""]], "masked256": "97a8ae24f3937d52113e88c90b46d718ae1dc60ab0a77c55e671bad0a3a4094d", "callers": {"e8": [], "e9": [], "dw": [[".text", 1862290168]]}}, "tdB": {"start": 1871990400, "iend": 1871990481, "size": 81, "count": 20, "kind": "ret_cc15", "pre_cc": 15, "sha256": "6172222ecb45e9ed2c6edf8b4679c0a29f69453fa73187c77989a8972be35076", "masked256": "97a8ae24f3937d52113e88c90b46d718ae1dc60ab0a77c55e671bad0a3a4094d", "callers": {"e8": [], "e9": [], "dw": [[".text", 1862290472]]}}, "rdata_slots": {"at_efe8": 1862290160, "at_efec": 1862290464, "at_efe0": 1862290384, "at_efe4": 1862290192, "at_eff0": 1862290496, "col_cand": 1862290192, "col_sig": 3181885625}, "stream": {"start": 1863587680, "iend": 1863587874, "size": 194, "count": 62, "kind": "ret_cc14", "pre_cc": 13, "sha256": "09cdd3b53d06d5ab6d6698a0b96daa3054efd7c6e296ae2c4f439644f3b8b038", "calls": [[1863587704, 1863677920], [1863587720, 1863681088], [1863587821, 1863681088], [1863587850, 1863751600], [1863587863, 1863792112]], "dw": [[".text", 1863601306]], "cs": 1874700168, "indirect_row": ["0x6f144c99", "ba6017146f", "mov", "edx, 0x6f141760"], "indirect_host": {"start": 1863601184, "iend": 1863601616, "size": 432, "count": 153, "kind": "ret_seamless_prologue", "pre_cc": 1, "sha256": "cacc98d3cf4892da2e4782ccf2dae0f3d571f549a2f16c2439a0e378055bdc73"}, "indirect_call": 1863751744}, "u_hsounds_core": {"start": 1863601712, "iend": 1863602206, "size": 494, "count": 154, "kind": "ret_cc2", "pre_cc": 11, "sha256": "51d82fe1278984c545e5e118b9a43316825e3c6efb97427ad6fdb4757d84a0fa", "strings": [["0x6f144ecd", "HSOUND"], ["0x6f145007", "All sounds disabled, ignoring play request for sound %s"]], "calls": [[1863601731, 1863769968], [1863601862, 1863677920], [1863601881, 1862586704], [1863601892, 1863580496], [1863601908, 1863681088], [1863601915, 1863764640], [1863601984, 1863774416], [1863602042, 1863792752], [1863602064, 1863677920], [1863602082, 1863785376], [1863602095, 1863794576], [1863602113, 1863780080], [1863602123, 1863681088], [1863602147, 1863677920], [1863602164, 1863681088]]}, "u_submit": {"start": 1863602208, "iend": 1863602495, "size": 287, "count": 109, "kind": "ret_cc1", "pre_cc": 2, "sha256": "45725e618492d48f534c284598f5d99e14e74663f5e01df5e8238891edea43af", "strings": [["0x6f1450e7", "Sound disabled, ignored play request for sound %s."], ["0x6f145128", "Sound disabled, delayed play request for sound %s."]], "calls": [[1863602225, 1863769968], [1863602282, 1863677920], [1863602296, 1863785376], [1863602309, 1863794576], [1863602319, 1863681088], [1863602344, 1863793360], [1863602360, 1863780080], [1863602370, 1863681088], [1863602448, 1863584000], [1863602461, 1863779264]]}, "u_present": {"start": 1863606976, "iend": 1863607233, "size": 257, "count": 85, "kind": "ret_cc15", "pre_cc": 8, "sha256": "c0dbc78bdd69e7d71f4f09fe9d805b7f2320d605057189adec8d4d4f1dc09555", "calls": [[1863606998, 1863677920], [1863607062, 1863785376], [1863607082, 1863780080], [1863607091, 1863794576], [1863607172, 1863768800], [1863607179, 1863794576], [1863607190, 1863777952], [1863607201, 1863783120], [1863607208, 1863779264]]}, "u_rel2": {"start": 1863605808, "iend": 1863606065, "size": 257, "count": 88, "kind": "ret_cc15", "pre_cc": 9, "sha256": "0801b54d3c10bf988068e3226c3da2026a33752556f6ecaa9ece5f20cc0567b4", "calls": [[1863605812, 1863586448], [1863605822, 1863677920], [1863605857, 1863766400], [1863605871, 1863681088], [1863605881, 1863677920], [1863605898, 1863796032], [1863605968, 1863751600], [1863605985, 1863794576], [1863606000, 1863766512], [1863606029, 1863785376], [1863606040, 1863780080], [1863606054, 1863681088]]}, "u_171a70": {"start": 1863785072, "iend": 1863785349, "size": 277, "count": 78, "kind": "ret_true_pad", "pre_cc": 4, "sha256": "946d112bf1ddb7d29276131944ebc22f8539e76fba02f1981361c27c05926318", "calls": [[1863785104, 1863780720], [1863785137, 1863779536], [1863785151, 1863780080], [1863785165, 1863769504], [1863785178, 1863769472], [1863785237, 1863793840], [1863785264, 1863768800]]}, "u_hs_tail": {"start": 1863785376, "iend": 1863785607, "size": 231, "count": 75, "kind": "ret_cc9", "pre_cc": 8, "sha256": "0ef6057d8809d707d3f345917ad4259d484497636e3d7a1c8053b1795e98b0a9", "calls": [[1863785401, 1863584000], [1863785456, 1863766240], [1863785483, 1863783296], [1863785516, 1863785616], [1863785543, 1863785072], [1863785572, 1863784272], [1863785592, 1863784688]]}, "u_shutdown": {"start": 1865667456, "iend": 1865668637, "size": 1181, "count": 311, "kind": "ret_cc3", "pre_cc": 6, "sha256": "4f24fc028a98cde664cdb729e5789786b27bc6001676e5f340f374d0ca962f50", "strings": [["0x6f33d447", ".?AUSOUNDDEF@@"], ["0x6f33d5ae", ".?AUMASTERSOUNDENTRY@@"], ["0x6f33d6ae", ".?AUANIMSOUND@@"]], "calls": [[1865667468, 1865593872], [1865667500, 1862631504], [1865667510, 1863818848], [1865667520, 1863818848], [1865667530, 1863818848], [1865667540, 1863818848], [1865667550, 1863818848], [1865667560, 1863818848], [1865667570, 1863818848], [1865667580, 1863818848], [1865667590, 1863818848], [1865667600, 1863818848], [1865667610, 1863818848], [1865667622, 1865594736], [1865667634, 1865595312], [1865667646, 1865594592], [1865667665, 1862586608], [1865667670, 1865549312], [1865667685, 1862629264], [1865667700, 1862629264], [1865667715, 1862629264], [1865667730, 1862629264], [1865667777, 1865668720], [1865667798, 1865549440], [1865667809, 1865549376], [1865667822, 1863599936], [1865667827, 1863599376], [1865667832, 1863604832], [1865667839, 1863202736], [1865667868, 1865674640], [1865667945, 1865674640], [1865668024, 1862586608], [1865668044, 1865674400], [1865668121, 1865674560], [1865668201, 1865674160], [1865668280, 1862586608], [1865668300, 1865674800], [1865668377, 1865674720], [1865668442, 1865549200], [1865668452, 1870177280], [1865668462, 1865548512], [1865668482, 1865675264], [1865668556, 1862623808]], "callers": {"e8": [1864990939], "e9": [1862440710], "dw": []}}, "u_classstop": {"start": 1865610304, "iend": 1865610373, "size": 69, "count": 22, "kind": "ret_cc11", "pre_cc": 10, "sha256": "80d5b2eaafbf02dcee58c081242ca28e974312666bd841f6b5f24e982d6ae4e5", "calls": [[1865610335, 1862594976], [1865610349, 1863601184]], "callers": {"e8": [1865586728, 1865660852, 1865670568, 1865677481], "e9": [], "dw": []}}, "u_144c20": {"start": 1863601184, "iend": 1863601616, "size": 432, "count": 153, "kind": "ret_seamless_prologue", "pre_cc": 1, "sha256": "cacc98d3cf4892da2e4782ccf2dae0f3d571f549a2f16c2439a0e378055bdc73", "calls": [[1863601229, 1863596336], [1863601245, 1862595008], [1863601267, 1863595248], [1863601297, 1863452116], [1863601314, 1863751744], [1863601350, 1863677920], [1863601364, 1863751600], [1863601472, 1863681088], [1863601489, 1863792112], [1863601581, 1863681088], [1863601593, 1862595008]]}, "u_145df0": {"start": 1863605744, "iend": 1863605799, "size": 55, "count": 12, "kind": "ret_cc9", "pre_cc": 2, "sha256": "a9e5ffa5029b71713356b641a37ec4fa1e63ffaa4d39beaad49176714dbf7dde", "calls": [[1863605763, 1863605808], [1863605783, 1862630736]]}, "u_3297e0": {"start": 1865586656, "iend": 1865586813, "size": 157, "count": 52, "kind": "ret_cc3", "pre_cc": 14, "sha256": "8fdbe9985f259c3d594cd5cf3e77605fb4053a7b1796fb21e9bd1ab569a8e2e5", "calls": [[1865586719, 1865609728], [1865586728, 1865610304], [1865586755, 1863602208], [1865586770, 1865609728], [1865586781, 1865609728]]}, "u_midi": {"start": 1865660736, "iend": 1865660914, "size": 178, "count": 64, "kind": "ret_cc14", "pre_cc": 12, "sha256": "28b687e9ecdc9f34117724b346653554fa66005d42d19575de3a5611af07eb24", "strings": [["0x6f33b9d0", "Midi sound disabled."]], "calls": [[1865660797, 1863601168], [1865660812, 1865609728], [1865660827, 1863605696], [1865660838, 1865609728], [1865660852, 1865610304], [1865660863, 1865609728], [1865660902, 1865609728]]}, "u_33df70": {"start": 1865670512, "iend": 1865670636, "size": 124, "count": 52, "kind": "ret_cc4", "pre_cc": 7, "sha256": "78ebeb404124393187406cb97dcd9a6ac80dc95235e8a871fca3cc490070220f", "calls": [[1865670568, 1865610304], [1865670588, 1863602208], [1865670603, 1865609728], [1865670617, 1865609728]]}, "u_33fa20": {"start": 1865677344, "iend": 1865677687, "size": 343, "count": 105, "kind": "ret_cc9", "pre_cc": 1, "sha256": "1bf35e46a4acab052c0dc4a62257c3384b0e53b884a6f333837cdbe15bb37623", "calls": [[1865677415, 1863602208], [1865677433, 1865609728], [1865677481, 1865610304], [1865677508, 1863602208], [1865677531, 1865609728], [1865677545, 1865556224], [1865677557, 1865556224], [1865677569, 1865556224], [1865677581, 1865556224], [1865677593, 1865556224], [1865677605, 1865556224], [1865677617, 1865556128], [1865677629, 1865556128], [1865677641, 1865556128], [1865677653, 1865556128], [1865677665, 1865556128]]}, "u_298040": {"start": 1864990784, "iend": 1864991232, "size": 448, "count": 123, "kind": "ret_true_pad", "pre_cc": 9, "sha256": "de0a618323ee870b5adf880e4941a9b179e7d1efabaf71a42776f8b53e7d029f", "calls": [[1864990834, 1862935296], [1864990849, 1870074149], [1864990862, 1862417920], [1864990891, 1865156896], [1864990902, 1865344144], [1864990939, 1865667456], [1864990954, 1865653744], [1864990959, 1865653632], [1864990995, 1862863616], [1864991021, 1865017584], [1864991041, 1865651472], [1864991066, 1862863616], [1864991092, 1865017584], [1864991097, 1865653456], [1864991109, 1862425200], [1864991121, 1863008672], [1864991146, 1863050080], [1864991155, 1864991360], [1864991162, 1864992512], [1864991176, 1865667264], [1864991181, 1865340384], [1864991193, 1865667296], [1864991221, 1870074149]]}, "u_0296f0": {"start": 1862440688, "iend": 1862440715, "size": 27, "count": 6, "kind": "jmp_tail_cc5", "pre_cc": 14, "sha256": "a405ea435808c42964695906aa8393621df9f137a80e77631580215fbc719515", "calls": [[1862440688, 1864163840], [1862440693, 1865785616], [1862440698, 1868767696], [1862440703, 1865100640]]}, "checker": {"start": 1863601168, "iend": 1863601183, "size": 15, "count": 7, "kind": "ret_cc1", "pre_cc": 5, "sha256": "922e0309c044bdc09e7ad3bcfac1074deaca11dfc5244ba67b9f7aaa0d266c75", "calls": [[1863601174, 1863777952]]}, "u_1706f0": {"e8_sites": [1863602113, 1863602360, 1863606040, 1863607082, 1863785151], "hosts": {"0x6f144fc1": 1863601712, "0x6f1450b8": 1863602208, "0x6f145f18": 1863605808, "0x6f14632a": 1863606976, "0x6f171abf": 1863785072}}, "cs_objects": {"A": 1874700144, "B": 1874700168}}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝PIN 自 builder "
         "gen_probe.py 机械注入零手抄；本窗＝audio 台账轮 92＝E-0291 R239② 承交面「hit_cc 两体上游 caller 谱」"
         % hashlib.sha256(data).hexdigest()[:16])

    # ---- S1 两体身份（真界 ret_cc11·R239② 承档＋walk 伪影机理机证）----
    for key in ("A", "B"):
        p = PIN[key]
        f = chk_body("S1 " + key, p, seq_expect=p["seq"])
        chk(f["kind_raw"] == "hit_cc", "S1 %s raw kind" % key)
        chk(f["jmax_raw"] > p["ret"][0] and f["jmax_raw"] == 0x6F158440,
            "S1 %s artifact jmax" % key)
        chk(p["ret"] == [p["iend"] - 1], "S1 %s ret pos" % key)
        chk(p["cc_wall"] == 11, "S1 %s cc wall" % key)
        got_wall = 0
        nb = rb(p["iend"], 1)
        while nb == bytes([0xCC]):
            got_wall += 1
            nb = rb(p["iend"] + got_wall, 1)
        chk(got_wall == p["cc_wall"] and rb(p["iend"] + got_wall, 3).hex() == p["wall_next"],
            "S1 %s wall live" % key)
        got_calls = [[a, int(o, 16)] for a, h, m, o in f["seq"] if m == "call" and o.startswith("0x")]
        chk(got_calls == p["calls"], "S1 %s calls" % key)
        got_e9 = [a for a, h, m, o in f["seq"] if m == "jmp" and h.startswith("e9")]
        chk(got_e9 == p["e9_sites"], "S1 %s e9 sites" % key)
        chk(all(t == 0x6F158440 for t in [int(o, 16) for a, h, m, o in f["seq"]
                                          if m == "jmp" and h.startswith("e9")]),
            "S1 %s e9 targets LeaveCS" % key)
    chk(PIN["A"]["calls"] == [[0x6F144453, 0x6F1577E0]], "S1 A calls exact")
    chk(PIN["B"]["calls"] == [[0x6F144E0C, 0x6F1577E0], [0x6F144E13, 0x6F1712D0]], "S1 B calls exact")
    emit("[PASS] S1.两体身份复钉＝A 0x6f144440 %dB/%d 条 ret_cc11〔早退 ret@%s＋cc 墙 11B 后 wall_next %s〕"
         "＋B 0x6f144e00 %dB/%d 条 ret_cc11〔早退 ret@%s＋cc 墙 11B 后无缝邻体序言 %s〕＝R239② 真界承档引用零重钉"
         "＝walk 伪影机理机证复现（jmax=E9 尾出靶 LeaveCS 0x6f158440>末 ret→raw kind hit_cc·修正 walk 摒 jmp＝ret_cc11）"
         "＝A 体唯一 call＝EnterCS 0x6f1577e0；B 体两 call＝EnterCS＋0x6f1712d0（stop_sample+set_sample_volume·e0129⑧ 既档 join）"
         % (PIN["A"]["size"], PIN["A"]["count"], hx(PIN["A"]["ret"][0]), PIN["A"]["wall_next"],
            PIN["B"]["size"], PIN["B"]["count"], hx(PIN["B"]["ret"][0]), PIN["B"]["wall_next"]))

    # ---- S2 三通道普查 ----
    for key in ("A", "B"):
        e8, e9, dw = callers_of(PIN[key]["start"])
        c = PIN["census"][key]
        chk(e8 == c["e8"], "S2 %s E8" % key)
        chk(e9 == c["e9"], "S2 %s E9" % key)
        chk(dw == c["dw"], "S2 %s DW" % key)
    chk(PIN["census"]["A"]["e8"] == [] and PIN["census"]["A"]["e9"] == []
        and PIN["census"]["A"]["dw"] == [], "S2 A triple zero")
    chk(PIN["census"]["B"]["e8"] == [] and PIN["census"]["B"]["dw"] == []
        and PIN["census"]["B"]["e9"] == [0x6F33B17C], "S2 B shape")
    emit("[PASS] S2.三通道普查（E8+E9+全节 dword·全初始化节含 .rdata/.data）＝**A 体全零静态引用"
         "（E8/E9/dword 三通道全节零＝死体候选带界负结论·比 imm32 注册原语更彻底＝零注册站零表槽）**＋"
         "**B 体恰一站 E9 尾跳 0x6f33b17c**（E8/dword 全零＝无 vtable 槽无表项·可达性全挂其宿主）")

    # ---- S3 B 唯一站宿主归容＋lesson 131 假宿主机证 ----
    hb = host_of(0x6F33B17C)
    chk(hb is not None and hb["start"] == PIN["host9"]["start"], "S3 host9 resolve")
    chk_body("S3 host9", PIN["host9"], seq_expect=PIN["host9"]["seq"])
    chk(site_aligned(hb, 0x6F33B17C), "S3 station aligned")
    chk(PIN["host9"]["cc_byte_val"] == "cc" and PIN["host9"]["false_is_start"] is False
        and PIN["host9"]["false_in_bytes"] is True, "S3 lesson131 evidence")
    ff = body_facts(PIN["host9"]["false_start"])
    chk(ff["size"] == PIN["host9"]["false_size"] and ff["size"] == 63, "S3 false shape")
    emit("[PASS] S3.B 唯一站宿主归容＝站 0x6f33b17c∈**0x6f33b120 [0x6f33b120,0x6f33b183) %dB/%d 条 ret_cc13**"
         "（extent 区间包含＋站指令起点对齐双核）＋**lesson 131 假宿主机证（第三度复发形）**＝最近 cc 回扫候选"
         "0x6f33b144（size 63）含站且 E9 起点恰对齐＝假宿主（0x6f33b143 CC 字节＝真体 0x6f33b120 指令流内"
         " imm 数据字节·非指令起点·真体解码字节覆盖核）＝多候选×序言首字节×指令起点对齐修复形归容"
         % (PIN["host9"]["size"], PIN["host9"]["count"]))

    # ---- S4 0x6f33b120 内容＝三全局句柄停链助手 ----
    h9 = PIN["host9"]
    seq = h9["seq"]
    rows = {a: (hh, mn, op) for a, hh, mn, op in seq}
    chk(rows[0x6F33B120][1] == "cmp" and "0x6fbe5b5c" in rows[0x6F33B120][2], "S4 gate row")
    chk(h9["calls"] == [[0x6F33B136, 0x6F057790], [0x6F33B14F, 0x6F057790], [0x6F33B164, 0x6F144C10]],
        "S4 calls")
    chk(rows[0x6F33B141][1] == "mov" and "0x6fbe61cc" in rows[0x6F33B141][2]
        and rows[0x6F33B15A][1] == "mov" and "0x6fbe61d0" in rows[0x6F33B15A][2], "S4 double zero")
    chk(rows[0x6F33B170][1] == "jne" and "0x6f339be0" in rows[0x6F33B170][2], "S4 arm target")
    chk(rows[0x6F33B176][1] == "mov" and "0x6fbe5b5c" in rows[0x6F33B176][2], "S4 ecx reload")
    chk(rows[0x6F33B17C][0].startswith("e9") and "0x6f144e00" in rows[0x6F33B17C][2],
        "S4 tail jmp B")
    emit("[PASS] S4.0x6f33b120＝三全局句柄 {0x6fbe61cc/0x6fbe61d0/0x6fbe5b5c} 音乐停链助手＝"
         "主句柄空门 cmp [0x6fbe5b5c],0→ret＋**杀柄 0x6f057790（e0328/E-0129 既档 join）×2 站**"
         "＋[0x6fbe61cc]/[0x6fbe61d0] 双清＋**检查体 0x6f144c10（e0279.md:655 FUN_6f33d940 门"
         "「EDX!=0∧FUN_6f144c10」既档 join）站 0x6f33b164**＋旗臂 jne 0x6f339be0＋"
         "**尾调站 0x6f33b17c jmp 0x6f144e00（ecx=[0x6fbe5b5c] 重载后 E9）→B＝B 上游恰一站**")

    # ---- S5 B 上游三站宿主 ----
    chk_body("S5 h1 0x6f3308e0", PIN["h1"])
    chk_body("S5 thunk 0x6f1f81f0", PIN["thunk"], seq_expect=PIN["thunk"]["seq"])
    chk_body("S5 flag 0x6f339290", PIN["flag"], seq_expect=PIN["flag"]["seq"])
    chk(PIN["thunk"]["kind"] == "jmp_tail_cc4" and PIN["thunk"]["size"] == 12, "S5 thunk shape")
    chk(len(PIN["thunk"]["dw"]) >= 1, "S5 thunk dw nonempty")
    _e8f, _e9f, _dwf = callers_of(0x6F339290)
    chk(_e8f == PIN["flag"]["callers"]["e8"] and _e9f == PIN["flag"]["callers"]["e9"]
        and _dwf == PIN["flag"]["callers"]["dw"], "S5 flag callers live")
    fr = {a: (mn, op) for a, hh, mn, op in PIN["flag"]["seq"]}
    chk(fr[0x6F339290][0] == "cmp" and "0x6fb6949c" in fr[0x6F339290][1], "S5 flag gate")
    chk(fr[0x6F33929C][0] == "mov" and "0x6fb6949c" in fr[0x6F33929C][1], "S5 flag store")
    chk(fr[0x6F3392A8][0] == "jmp" and "0x6f33c360" in fr[0x6F3392A8][1], "S5 open arm")
    chk(fr[0x6F3392AD][0] == "call" and "0x6f33a250" in fr[0x6F3392AD][1], "S5 checker call")
    chk(fr[0x6F3392B8][0] == "jmp" and "0x6f33b120" in fr[0x6F3392B8][1], "S5 stop arm")
    chk(host_of(0x6F3392B8)["start"] == 0x6F339290, "S5 flag host live")
    chk(host_of(0x6F330953)["start"] == PIN["h1"]["start"], "S5 h1 host live")
    for _s, _h in PIN["flag"]["caller_hosts"].items():
        _hf = host_of(int(_s, 16))
        chk(_hf is not None and _hf["start"] == _h, "S5 flag caller host %s" % _s)
    for _k in ("clear", "raise"):
        fb = PIN["flagbit"][_k]
        fbf = body_facts(fb["start"])
        chk(fbf["size"] == fb["size"] and fbf["count"] == fb["count"] and fbf["kind"] == fb["kind"],
            "S5 flagbit %s shape" % _k)
        rows = {a: (hh, mn, op) for a, hh, mn, op in fbf["seq"]}
        st = fb["e9_station"]
        chk(st in rows and rows[st][0].startswith("e9") and "0x6f339290" in rows[st][2],
            "S5 flagbit %s tail jmp" % _k)
        wr = fb["word_row"]
        chk(rows[wr[0]][1] == "mov" and rows[wr[0]][2] == wr[3] and "0x6fb694a4" in rows[wr[0]][2],
            "S5 flagbit %s word row" % _k)
    emit("[PASS] S5.B 上游三站宿主＝{E8 0x6f330953∈**0x6f3308e0**（%dB/%d 条 ret_cc14·0x6f339be0 "
         "定时布防回调＝运行期可达频道）｜E9 0x6f1f81f7∈**0x6f1f81f0**（12B/5 条 jmp_tail_cc4 转发 thunk"
         "·dword 数据站 %s＝函数指针间接频道）｜E9 0x6f3392b8∈**0x6f339290**（46B/15 条 ret_cc2·"
         "**主静音旗 [0x6fb6949c] 门/存体**＝cmp [0x6fb6949c],ecx→jne 存→旗==0 支 call 0x6f33a250 "
         "判定门→尾调 0x6f33b120＝**静音→停播级联闭合**；旗≠0 支 jmp 0x6f33c360 装载臂〔e0129④ "
         "FUN_6f33c360 join〕）}＝0x6f339290 自身上游＝E9 恰两站 {%s}（E8/dw 零）宿主 {%s}"
         "＝静音位字原语带尾跳进入旗门〔tr-audio R82 已落码 AudioDirector.master_flags 位字原语 "
         "clear/raise＝FUN_6f3399d0/6f339a60 原语形既档 join＝已落码模型与停播级联通·位字 [0x6fb694a4] "
         "行机读对拍〕"
         % (PIN["h1"]["size"], PIN["h1"]["count"],
            "+".join("%s@%s" % (n, hx(v)) for n, v in PIN["thunk"]["dw"]),
            "+".join(hx(int(s, 16)) for s in PIN["flag"]["caller_hosts"].keys()),
            "+".join(("0x%x" % v if v else "NONE") for v in PIN["flag"]["caller_hosts"].values())))

    # ---- S6 臂体＋宿主＋e0279 join 复验 ----
    chk_body("S6 arm 0x6f339be0", PIN["arm"], seq_expect=PIN["arm"]["seq"])
    chk_body("S6 arm host 0x6f33bb90", PIN["arm"]["caller_host"])
    ar = {a: (mn, op) for a, hh, mn, op in PIN["arm"]["seq"]}
    chk(ar[0x6F339BEA][0] == "call" and "0x6f057790" in ar[0x6F339BEA][1], "S6 kill1")
    chk(ar[0x6F339C03][0] == "call" and "0x6f057790" in ar[0x6F339C03][1], "S6 kill2")
    chk(ar[0x6F339C12][0] == "call" and "0x6f33a250" in ar[0x6F339C12][1], "S6 checker")
    chk(ar[0x6F339C28][0] == "mov" and "0x6f3308e0" in ar[0x6F339C28][1], "S6 timer cb")
    chk(ar[0x6F339C41][0] == "mov" and "0x3d4ccccd" in ar[0x6F339C41][1], "S6 0.08f const")
    chk(ar[0x6F339C48][0] == "call" and "0x6f057d50" in ar[0x6F339C48][1], "S6 timer install")
    chk(ar[0x6F339C4D][0] == "mov" and "0x6fbe61cc" in ar[0x6F339C4D][1], "S6 handle store")
    chk(PIN["arm"]["caller_station"] == 0x6F33BC0C
        and PIN["arm"]["caller_host"]["start"] == 0x6F33BB90, "S6 arm caller")
    chk(host_of(0x6F33BC0C)["start"] == 0x6F33BB90, "S6 arm caller live")
    chk(len(PIN["arm"]["d940_site_in_bb90"]) == 1, "S6 e0279 join site")
    emit("[PASS] S6.臂体 0x6f339be0（115B/23 条 ret_cc13）＝**清挂起句柄体**＝杀柄 0x6f057790×2"
         "＋[0x6fbe61d0]/[0x6fbe61cc] 双清＋call 0x6f33a250 判定门→**定时布防＝[0x6fb69494]=1＋"
         "ecx=0x6f3308e0（回调＝0x6f3308e0 自身）＋[0x6fbe61d4]=0x3e8＋[0x6fbe5b54]=1＋push "
         "0x3d4ccccd（0.08f）→call 0x6f057d50→[0x6fbe61cc]=eax**＝e0129④「0 即置 DAT_6fb69494＋"
         "定时 FUN_6f057d50(0x3d4ccccd=0.08f)」FUN_6f33b670 同族形机读 join＝宿主 **0x6f33bb90**"
         "（134B/47 ret_cc10）＝站 0x6f33bc0c→0x6f339be0＋**e0279.md:655「FUN_6f33d940 九站 caller 族"
         "{…0x6f33bb90 ptm…}」机读复验＝IDX8[0x6f33d940] 恰一站∈0x6f33bb90 extent**")

    # ---- S7 全局链家族 ----
    g = PIN["globals"]
    chk(g["0x6fb66f7c"]["value"] == 0x20 and g["0x6fb66f80"]["value"] == 0x6FB66F80
        and g["0x6fb66f84"]["value"] == 0, "S7 chain A static")
    chk(g["0x6fb66f88"]["value"] == 0x20 and g["0x6fb66f8c"]["value"] == 0x6FB66F8C
        and g["0x6fb66f90"]["value"] == 0, "S7 chain B static")
    for k in ("0x6fb66f7c", "0x6fb66f80", "0x6fb66f88", "0x6fb66f8c"):
        tb = struct.pack("<I", int(k, 16))
        blob = TBLOB
        sites = []
        i = blob.find(tb)
        while i >= 0:
            sites.append(TVA + i)
            i = blob.find(tb, i + 1)
        chk(sites == g[k]["gref_sites"], "S7 gref sites %s" % k)
        for s, hst in g[k]["gref_hosts"].items():
            if hst is None:
                continue
            f2 = host_contain(int(s, 16))
            chk(f2 is not None and f2["start"] == hst, "S7 gref host %s@%s" % (k, s))
    chk(g["0x6fb66f80"]["gref_hosts"].get("0x6f1444e1") == 0x6F144440
        and g["0x6fb66f80"]["gref_hosts"].get("0x6f1444f2") == 0x6F144440, "S7 A push sites")
    chk(g["0x6fb66f7c"]["gref_hosts"].get("0x6f145a86") == 0x6F145A60, "S7 miles shutdown reader")
    emit("[PASS] S7.全局链家族＝**双链** {链 A＝偏移常量 [0x6fb66f7c]=0x20＋头 [0x6fb66f80]=自指＋哨兵 "
         "[0x6fb66f84]=0｜链 B＝[0x6fb66f88]=0x20＋头 [0x6fb66f8c]=自指＋哨兵 [0x6fb66f90]=0}（.data "
         "静态字节机读）＝**GREF 站谱宿主归容**＝链 A 头写站恰 A 体两站 {0x6f1444e1/0x6f1444f2}＋读方"
         "{0x6f145a60〔e0129 Miles shutdown〕/0x6f145e30/0x6f1706f0/0x6f944bb0/0x6f004af0}；链 B 头写站"
         "{0x6f1417d9/0x6f1417e7∈0x6f141760}＋读方 {0x6f144c20/0x6f141760/0x6f944e80/0x6f004c20}")

    # ---- S8 初始化桩＋拆卸孪生＋.rdata 槽 ----
    chk_body("S8 initA 0x6f004af0", PIN["initA"], seq_expect=PIN["initA"]["seq"])
    chk_body("S8 initB 0x6f004c20", PIN["initB"])
    chk_body("S8 tdA 0x6f944bb0", PIN["tdA"], seq_expect=PIN["tdA"]["seq"])
    chk_body("S8 tdB 0x6f944e80", PIN["tdB"])
    chk(PIN["initA"]["masked256"][:16] == PIN["initB"]["masked256"][:16], "S8 init twins masked")
    chk(PIN["tdA"]["masked256"] == PIN["tdB"]["masked256"], "S8 teardown twins masked exact")
    ia = {a: (mn, op) for a, hh, mn, op in PIN["initA"]["seq"]}
    chk(ia[0x6F004AF7][0] == "push" and "0x6f944bb0" in ia[0x6F004AF7][1], "S8 push teardown")
    chk(ia[0x6F004B01][0] == "call" and "0x6f77121f" in ia[0x6F004B01][1], "S8 atexit")
    chk(ia[0x6F004AF5][0] == "not" and ia[0x6F004AFC][0] == "mov"
        and "0x6fb66f84" in ia[0x6F004AFC][1], "S8 sentinel init")
    tda = {a: (mn, op) for a, hh, mn, op in PIN["tdA"]["seq"]}
    chk(tda[0x6F944BB5][0] == "call" and "0x6f146130" in tda[0x6F944BB5][1], "S8 free prim")
    chk(tda[0x6F944BEC][0] == "mov" and "0x6fb66f80" in tda[0x6F944BEC][1]
        and tda[0x6F944BEC][1].endswith(", 0"), "S8 head zero")
    chk(PIN["rdata_slots"]["at_efe8"] == 0x6F004AF0 and PIN["rdata_slots"]["at_efec"] == 0x6F004C20,
        "S8 rdata slots")
    chk(PIN["rdata_slots"]["at_efe0"] == 0x6F004BD0 and PIN["rdata_slots"]["at_efe4"] == 0x6F004B10
        and PIN["rdata_slots"]["at_eff0"] == 0x6F004C40, "S8 rdata table band")
    emit("[PASS] S8.动态初始化桩×2＝**0x6f004af0/0x6f004c20（24B/7 条 ret_cc8·masked 同形 %s…）**＝"
         "mov eax,&head→not eax→**[head+4]=~&head 哨兵初始化（R241②「计数 ≤0 取反」哨兵编码同族新实例）**"
         "＋push 拆卸体→call 0x6f77121f atexit〔R243 U3 既档〕＝引用通道＝**.rdata 五槽函数指针表 "
         "0x6f94efe0..eff0＝{0x6f004bd0/0x6f004b10/0x6f004af0/0x6f004c20/0x6f004c40} 全 0x6f004 桩相邻"
         "机读＝注册表形态（COL 判定负＝col_cand 0x6f004b10 指向代码字节非 .data 类型记录·非 vtable）**"
         "＝E8/E9 全零＝槽分派频道（表宿主语义沿留·静态止于表槽）；拆卸孪生×2＝**0x6f944bb0/0x6f944e80"
         "（81B/20 条 ret_cc15·masked sha 全同 %s）**＝"
         "链参化对 {链 A 头 0x6fb66f80/哨兵 0x6fb66f84｜链 B 头 0x6fb66f8c/哨兵 0x6fb66f90}＝call "
         "0x6f146130（R236② 81B 家族 21 池释放原语既档 join）逐节点池回收＋头/哨兵双 dword 清零"
         % (PIN["initA"]["masked256"][:16], PIN["tdA"]["masked256"]))

    # ---- S9 链 B 流句柄释放体＋间接频道 ----
    chk_body("S9 stream 0x6f141760", PIN["stream"])
    scalls = PIN["stream"]["calls"]
    chk([0x6F141778, 0x6F1577E0] in scalls and [0x6F141788, 0x6F158440] in scalls
        and [0x6F1417ED, 0x6F158440] in scalls, "S9 cs pair")
    chk([0x6F14180A, 0x6F1697B0] in scalls and [0x6F141817, 0x6F1735F0] in scalls, "S9 sound joins")
    chk(PIN["stream"]["dw"] == [[".text", 0x6F144C9A]], "S9 stream dw")
    f95 = host_of(0x6F144C99)
    chk(f95 is not None and f95["start"] == PIN["stream"]["indirect_host"]["start"], "S9 indirect host")
    chk(PIN["stream"]["indirect_row"] == ["0x6f144c99", "ba6017146f", "mov", "edx, 0x6f141760"],
        "S9 indirect row")
    chk(PIN["stream"]["indirect_call"] == 0x6F169840, "S9 indirect via call")
    emit("[PASS] S9.链 B 流句柄释放体 **0x6f141760**（%dB/%d 条 ret_cc14·pre_cc %d）＝门 [esi+0x28]!=0→"
         "EnterCS(**0x6fbda788＝第二 CS 对象**)→[esi+0x2c]==2 早退门→置 2→成员节点（esi+0x20）旧内容"
         "池释放＋双清→**链 B 头插**（[old+4]=esi 回指＋[0x6fb66f8c]=edx）→LeaveCS→**0x6f1697b0"
         "（HSOUND 收尾族·R238③ 谱既档 join）＋0x6f1735f0**＝**非 A 体字节孪生**（ebp 帧/62 条/门域"
         "[esi+0x28]/[esi+0x2c] 异＝结构同族〔释放+头插惯式共享〕）＝**零直调频道＋dword 恰一站"
         " .text@0x6f144c9a＝`mov edx, 0x6f141760` 行（∈0x6f144c20 体）→call 0x6f169840（R238③ 谱"
         " callee）＝函数指针实参间接频道机读闭环**"
         % (PIN["stream"]["size"], PIN["stream"]["count"], PIN["stream"]["pre_cc"]))

    # ---- S10 上游具名锚 ----
    for key, start in (("u_hsounds_core", 0x6F144E30), ("u_submit", 0x6F145020),
                       ("u_present", 0x6F1462C0), ("u_rel2", 0x6F145E30), ("u_171a70", 0x6F171A70),
                       ("u_hs_tail", 0x6F171BA0), ("u_shutdown", 0x6F33D380),
                       ("u_classstop", 0x6F32F440), ("u_144c20", 0x6F144C20),
                       ("u_145df0", 0x6F145DF0), ("u_3297e0", 0x6F3297E0), ("u_midi", 0x6F33B940),
                       ("u_33df70", 0x6F33DF70), ("u_33fa20", 0x6F33FA20), ("u_298040", 0x6F298040),
                       ("u_0296f0", 0x6F0296F0), ("checker", 0x6F144C10)):
        chk_body("S10 " + key, PIN[key])
    chk(PIN["checker"]["size"] == 15 and PIN["checker"]["count"] == 7
        and PIN["checker"]["kind"] == "ret_cc1", "S10 checker shape")
    s170 = sorted(set(IDX8.get(0x6F1706F0, [])))
    chk(s170 == PIN["u_1706f0"]["e8_sites"], "S10 1706f0 sites")
    for s, hst in PIN["u_1706f0"]["hosts"].items():
        f2 = host_of(int(s, 16))
        chk(f2 is not None and f2["start"] == hst, "S10 1706f0 host %s" % s)
    hosts170 = sorted(set(PIN["u_1706f0"]["hosts"].values()))
    chk(hosts170 == sorted([0x6F144E30, 0x6F145020, 0x6F145E30, 0x6F1462C0, 0x6F171A70]),
        "S10 1706f0 host set")
    pcall = PIN["u_present"]["calls"]
    chk([0x6F1463A1, 0x6F1712D0] in pcall, "S10 present direct stop")
    sd = PIN["u_shutdown"]
    chk([0x6F33D4F8, 0x6F145A60] in sd["calls"], "S10 miles shutdown call")
    chk(sum(1 for a, b in sd["calls"] if b == 0x6F057790) == 4, "S10 kill x4")
    sstr = [x[1] for x in sd.get("strings", [])]
    chk(".?AUSOUNDDEF@@" in sstr and ".?AUMASTERSOUNDENTRY@@" in sstr and ".?AUANIMSOUND@@" in sstr,
        "S10 rtti strings")
    chk(sd["callers"]["e8"] == [0x6F2980DB] and sd["callers"]["e9"] == [0x6F029706],
        "S10 shutdown callers")
    cs4 = PIN["u_classstop"]["callers"]["e8"]
    chk(cs4 == [0x6F329828, 0x6F33B9B4, 0x6F33DFA8, 0x6F33FAA9], "S10 classstop callers")
    mstr = [x[1] for x in PIN["u_midi"].get("strings", [])]
    chk("Midi sound disabled." in mstr, "S10 midi string")
    e8c, e9c, dwc = callers_of(0x6F32F440)
    chk(e8c == [0x6F329828, 0x6F33B9B4, 0x6F33DFA8, 0x6F33FAA9], "S10 classstop live")
    emit("[PASS] S10.上游具名锚全谱＝链 A 读方五站宿主 {**0x6f144e30＝e0129⑤ HSOUND 引擎核**（站 "
         "0x6f144fc1·串带 HSOUND/All sounds disabled…既档）/ **0x6f145020＝E-0129⑥ 播放提交原语**"
         "（站 0x6f1450b8·禁音/延迟串带既档）/ **0x6f145e30**←0x6f145df0（55B）/ **0x6f1462c0＝R236② "
         "e0216 present 请求分支体**（站 0x6f14632a＋**直调 stop_sample 站 0x6f1463a1**）/ "
         "**0x6f171a70**←0x6f171ba0＝e0129⑧ HSOUND 收尾（站 0x6f171c47）}→**0x6f1706f0**（227B "
         "ret_cc13·链 A 池释放读方·E8 恰五站全归容）＝**关停总装 0x6f33d380**（1181B/311 条 ret_cc3·"
         "RTTI {SOUNDDEF/MASTERSOUNDENTRY/ANIMSOUND} 三串＋杀柄 0x6f057790×4＋Miles shutdown "
         "0x6f145a60 站 0x6f33d4f8〔e0129 既档 join〕·上游 E8 0x6f2980db∈0x6f298040＋E9 0x6f029706∈"
         "0x6f0296f0 thunk）＝**按类停族臂 0x6f32f440**（69B/22 条 ret_cc11·e0279.md:655 FUN_6f32f200 "
         "族邻既档 join）四站 {0x6f329828∈0x6f3297e0｜0x6f33b9b4∈0x6f33b940（**Midi sound disabled. "
         "串带**）｜0x6f33dfa8∈0x6f33df70｜0x6f33faa9∈0x6f33fa20}→0x6f144c20（432B/153 条 "
         "ret_seamless_prologue·0x6f144c9a 数据站 R238③ 既档）→0x6f141760 链 B＝检查体 0x6f144c10"
         "（15B/7 ret_cc1·e0279.md:655 既档）")

    # ---- S11 A 体全 SEQ＋语义标记 ----
    aseq = PIN["A"]["seq"]
    arow = {a: (hh, mn, op) for a, hh, mn, op in aseq}
    chk(arow[0x6F144446][1] == "test" and arow[0x6F144448][0].startswith("0f84"), "S11 null gate")
    chk(arow[0x6F14449F][1] == "cmp" and "0x1ac" in arow[0x6F14449F][2]
        and ", 3" in arow[0x6F14449F][2], "S11 type3 gate")
    chk(arow[0x6F1444A8][1] == "mov" and "0x6fb66f7c" in arow[0x6F1444A8][2], "S11 off const read")
    chk(arow[0x6F1444AE][1] == "add" and arow[0x6F1444AE][2] == "esi, edi", "S11 member node")
    chk(arow[0x6F14448A][2] == "dword ptr [edi + 0x20], 0"
        and arow[0x6F144491][2] == "dword ptr [edi + 0x24], 0", "S11 five-row clear")
    chk(arow[0x6F1444ED][2] == "dword ptr [edx + 4], edi", "S11 backpointer")
    chk(arow[0x6F1444F0][1] == "mov" and "0x6fb66f80" in arow[0x6F1444F0][2]
        and arow[0x6F1444F0][2].endswith("esi"), "S11 head insert")
    chk(arow[0x6F14446E][1] == "not", "S11 not pattern")
    emit("[PASS] S11.A 体全 SEQ %d 行转录（PIN seq 零手抄机读对拍）＋语义标记＝空门 test edi,edi→je 早退"
         "＋EnterCS(0x6fbda770)＋**双支**＝{esi==0 支＝[edi+0x20]/[edi+0x24] 挂起链逐节点池释放"
         "（R241② 哨兵编码同族五行 {mov esi,[edi+0x20]／mov ecx,[edi+0x24]／not 或对齐自由位／"
         "[edi+0x20]=0／[edi+0x24]=0}）｜esi!=0 ∧ [edi+0x1ac]==3 门支＝成员节点（esi=[0x6fb66f7c]+edi"
         "＝edi+0x20）旧内容池释放＋双清→**链头插 [0x6fb66f80]**（[esi]=edx 头·[esi+4]=eax·"
         "**[edx+4]=edi 回指写**·[0x6fb66f80]=esi）}＝LeaveCS 尾出双站 {0x6f14449a/0x6f1444fd}＋早退 ret"
         "＝**勘正候选＝R239②「全局链摘除惯式」机读精化＝旗==0 支摘除（释放）＋旗≠0 门支链头插两支并存**"
         % len(aseq))

    emit("[PASS] 归判叙述＝**B 体 0x6f144e00＝单句柄停播体**（esi=ecx 句柄空门早退＋EnterCS(0x6fbda770)"
         "→stop_sample+set_sample_volume 0x6f1712d0〔e0129⑧ 既档〕→LeaveCS 尾出）＝上游恰一站链闭合"
         "＝**主静音旗 [0x6fb6949c]→0（0x6f339290）→判定门 0x6f33a250→0x6f33b120（三全局句柄"
         " {61cc/61d0/5b5c} 杀柄×2＋检查体 0x6f144c10）→B→stop_sample＝静音→停播级联产品链**；"
         "旗≠0 重开臂 0x6f33c360；延迟重试装载臂 0x6f339be0（e0129④ FUN_6f33b670 同族形）其定时回调"
         "＝0x6f3308e0；0x6f33bb90＝e0279.md:655 FUN_6f33d940 九站 caller 族 ptm 既档（机读复验站∈extent）"
         "＝**A 体 0x6f144440＝声效对象链 A 摘挂复合体·三通道全零静态引用＝死体候选带界负结论**"
         "（链 A 读方全谱＝HSOUND 核/播放提交/present 分支/HSOUND 收尾/关停总装 0x6f33d380 五站宿主"
         "＋拆卸链 0x6f004af0→0x6f944bb0）＝0x6f141760 链 B 流句柄释放体经 0x6f169840 函数指针间接频道"
         "＝0x6f144c20←按类停族臂 0x6f32f440（Midi/类停四站）＝**归判＝B 体与上游链落声域停播/静音"
         "产品链成立（机读 callee 谱＋既档 join 承载·业务名不发明）；A 体消费面缺位沿留登记**")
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
