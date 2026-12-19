# -*- coding: utf-8 -*-
# R244 探针（RENDER-Q2LEASE-EV·probe_render_q2lease_ev.py）：R243 沿留移交四件＋副产品裁定一件
# ＝A ①0x6f7af0a0 lease_exec_big 提交执行体 own-body 全 SEQ（GS cookie 帧＋[edi+0x14] 类型特判＋[edi+0x20] 七臂跳表＋caller 四站宿主）
# ＝B ②0x6f7b8390 owner_pre／0x6f7b87e0 task_lookup own-body（0x3e4 锁域分态清理＋全局租约 ctx 0x6fbef820 链走查）
# ＝C ③lock 二层 0x6f158610/0x6f1586d0 全 SEQ＋0x6f1574a0 子对象 ctor own-body＋锁域辅助面（壳/CAS 族/nop 垫/表初始化/全局 CS Leave 桩对）
# ＝D ④0x6f7a7590 元素析构体＝R240 注记十二①既档 own-body 本窗复读互证（沿留④登记错误勘正候选·非新空洞）
# ＝E ⑧R241 注记十三③ pool_drain 叙述勘正候选裁定＝drain 0x6f04d0f0 环结构机读定谳（块链逐块 Storm!#403 free·环内恰 1 call·零逐节点 delete）
# ＝零桥 capstone＋PE 直读；PIN=builder gen_probe.py 自 Game.dll 机读机械注入（零手抄数字·站查询键为模板字面量·值断言全 PIN 引用）；
#   --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；零视觉判读；全量未跑〔多窗口令〕。
import argparse
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(6):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join(REPO, "evidence/summaries/render-q2lease-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

TEXT = next(s for s in secs if s[0] == ".text")
_TVA, _TVSZ, _TROFF, _TRSZ = TEXT[1], TEXT[2], TEXT[3], TEXT[4]
_T0 = _TVA - base
_BLOB = data[_TROFF:_TROFF + _TRSZ]

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def hx(v):
    return "0x%08x" % v


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def r32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


def cstr(va, maxlen=64):
    o = va2off(secs, va)
    if o is None:
        return None
    return data[o:o + maxlen].split(b"\0", 1)[0].decode("latin-1")


def rva2off(rva):
    for _, sva_, vsz_, roff_, rsz_ in secs:
        if sva_ - base <= rva < sva_ - base + max(vsz_, rsz_):
            return roff_ + (rva - (sva_ - base))
    return None


def walk(start, cap=40000):
    seq = []
    va = start
    jmax = 0
    rets = []
    while True:
        b = rb(va, 16)
        if not b or len(b) < 1:
            return seq, va, "oob", jmax, rets
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax, rets
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax, rets
        seq.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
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
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in
                                    [(x[0] + start, x[1], x[2], x[3]) for x in seq]
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(ins.address - start)
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax, rets
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jmax, rets
            return seq, nxt, "ret_true_pad", jmax, rets
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax, rets


def census8(opcode, target):
    hits = []
    i = 0
    n = len(_BLOB)
    while i + 5 <= n:
        if _BLOB[i] == opcode:
            rel = struct.unpack_from("<i", _BLOB, i + 1)[0]
            if base + _T0 + i + 5 + rel == target:
                hits.append(base + _T0 + i)
        i += 1
    return hits


def parse_imports():
    e = struct.unpack_from("<I", data, 0x3C)[0]
    imp_rva = struct.unpack_from("<I", data, e + 24 + 104)[0]
    iat = {}
    o = rva2off(imp_rva)
    idx = 0
    while True:
        oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", data, o + 20 * idx)
        if not (oft or ft or name_rva):
            break
        dll = cstr(base + name_rva, 32)
        j = 0
        while True:
            t = struct.unpack_from("<I", data, rva2off(oft or ft) + 4 * j)[0]
            if t == 0:
                break
            if t & 0x80000000:
                nm = "%s!#%d" % (dll, t & 0xFFFF)
            else:
                nm = "%s!%s" % (dll, cstr(base + t + 2))
            iat[base + ft + 4 * j] = nm
            j += 1
        idx += 1
    return iat


def body_walk(start):
    seq, iend, kind, jmax, rets = walk(start)
    size = iend - start
    return {"start": start, "end": iend, "size": size, "insns": len(seq), "kind": kind,
            "rets": rets, "sha": hashlib.sha256(rb(start, size)).hexdigest(), "seq": seq}


def shape(va):
    b = body_walk(va)
    return {"va": va, "size": b["size"], "insns": b["insns"], "kind": b["kind"], "sha": b["sha"]}


def _opmatch(op, pat):
    if pat is None:
        return True
    if pat.startswith("*") and pat.endswith("*"):
        return pat[1:-1] in op
    if pat.startswith("*"):
        return op.endswith(pat[1:])
    if pat.endswith("*"):
        return op.startswith(pat[:-1])
    return op == pat


def ops(body, mnem=None, op=None):
    return [o for o, h, m, x in body["seq"] if (mnem is None or m == mnem) and _opmatch(x, op)]


def n_(body, mnem=None, op=None):
    return len(ops(body, mnem, op))


def u_(body, mnem, op=None):
    s = ops(body, mnem, op)
    assert len(s) == 1, "u_ 站数 %d 非 1（%s %s）" % (len(s), mnem, op)
    return s[0]


def first_diff(a, b):
    for i in range(max(len(a), len(b))):
        x = a[i] if i < len(a) else None
        y = b[i] if i < len(b) else None
        if x != y:
            return i, x, y
    return None


def check_body(tag, want):
    got = body_walk(want["start"])
    for k in ("start", "end", "size", "insns", "kind", "sha"):
        assert got[k] == want[k], "%s %s: want %r got %r" % (tag, k, want[k], got[k])
    assert got["seq"] == [tuple(x) for x in want["seq"]], "%s SEQ 漂移首差 %r" % ((tag,) + (first_diff(got["seq"], [tuple(x) for x in want["seq"]]) or (None, None, None)))
    return got


def shape_of(tag, want):
    got = shape(want["va"])
    for k in ("va", "size", "insns", "kind", "sha"):
        assert got[k] == want[k], "%s %s: want %r got %r" % (tag, k, want[k], got[k])
    return got


LINES = []


def emit(s):
    LINES.append(s)


FAILS = [0, 0]


def chk(ok, msg):
    if ok:
        FAILS[1] += 1
    else:
        FAILS[0] += 1
        print("[FAIL] " + msg)


PIN = {'bodies': {'lease_exec': {'start': 1870327968, 'end': 1870328726, 'size': 758, 'insns': 208, 'kind': 'ret_true_pad', 'jmax': 1870328674, 'rets': [755], 'sha': '01d111b394fd0f31234954e788268eae98c9a2045a5394171442b009691653af', 'seq': [(0, '55', 'push', 'ebp'), (1, '8bec', 'mov', 'ebp, esp'), (3, 'b8a0130000', 'mov', 'eax, 0x13a0'), (8, 'e80322fcff', 'call', '0x6f7712b0'), (13, 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'), (18, '33c5', 'xor', 'eax, ebp'), (20, '8945fc', 'mov', 'dword ptr [ebp - 4], eax'), (23, '53', 'push', 'ebx'), (24, '56', 'push', 'esi'), (25, '57', 'push', 'edi'), (26, '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'), (29, '8bf1', 'mov', 'esi, ecx'), (31, '8b4714', 'mov', 'eax, dword ptr [edi + 0x14]'), (34, '83e807', 'sub', 'eax, 7'), (37, '741b', 'je', '0x6f7af0e2'), (39, '48', 'dec', 'eax'), (40, '7411', 'je', '0x6f7af0db'), (42, '48', 'dec', 'eax'), (43, '7407', 'je', '0x6f7af0d4'), (45, 'bb2d000000', 'mov', 'ebx, 0x2d'), (50, 'eb13', 'jmp', '0x6f7af0e7'), (52, 'bb01000000', 'mov', 'ebx, 1'), (57, 'eb0c', 'jmp', '0x6f7af0e7'), (59, 'bb33000000', 'mov', 'ebx, 0x33'), (64, 'eb05', 'jmp', '0x6f7af0e7'), (66, 'bb35000000', 'mov', 'ebx, 0x35'), (71, '8b4720', 'mov', 'eax, dword ptr [edi + 0x20]'), (74, '33c9', 'xor', 'ecx, ecx'), (76, '83fb01', 'cmp', 'ebx, 1'), (79, '0f94c1', 'sete', 'cl'), (82, '05ffffff7f', 'add', 'eax, 0x7fffffff'), (87, '83f806', 'cmp', 'eax, 6'), (90, '0f8762020000', 'ja', '0x6f7af362'), (96, 'ff248598f37a6f', 'jmp', 'dword ptr [eax*4 + 0x6f7af398]'), (103, '8b4728', 'mov', 'eax, dword ptr [edi + 0x28]'), (106, '898560ecffff', 'mov', 'dword ptr [ebp - 0x13a0], eax'), (112, '85c9', 'test', 'ecx, ecx'), (114, '0f8413010000', 'je', '0x6f7af22b'), (120, '6803010000', 'push', '0x103'), (125, '8d85f5fdffff', 'lea', 'eax, [ebp - 0x20b]'), (131, 'c78568ecffff00000000', 'mov', 'dword ptr [ebp - 0x1398], 0'), (141, '6a00', 'push', '0'), (143, '50', 'push', 'eax'), (144, 'c78564ecffff00000000', 'mov', 'dword ptr [ebp - 0x139c], 0'), (154, 'c68570fcffff00', 'mov', 'byte ptr [ebp - 0x390], 0'), (161, 'c685f4fdffff00', 'mov', 'byte ptr [ebp - 0x20c], 0'), (168, 'e86d25fcff', 'call', '0x6f7716ba'), (173, '6803010000', 'push', '0x103'), (178, '8d85f1fcffff', 'lea', 'eax, [ebp - 0x30f]'), (184, 'c685f0fcffff00', 'mov', 'byte ptr [ebp - 0x310], 0'), (191, '6a00', 'push', '0'), (193, '50', 'push', 'eax'), (194, 'e85325fcff', 'call', '0x6f7716ba'), (199, '6803010000', 'push', '0x103'), (204, '8d85f9feffff', 'lea', 'eax, [ebp - 0x107]'), (210, 'c685f8feffff00', 'mov', 'byte ptr [ebp - 0x108], 0'), (217, '6a00', 'push', '0'), (219, '50', 'push', 'eax'), (220, 'e83925fcff', 'call', '0x6f7716ba'), (225, '83c424', 'add', 'esp, 0x24'), (228, '8d8df4fdffff', 'lea', 'ecx, [ebp - 0x20c]'), (234, 'ba04010000', 'mov', 'edx, 0x104'), (239, 'e8bc4d9aff', 'call', '0x6f153f50'), (244, 'ba04010000', 'mov', 'edx, 0x104'), (249, '8d8df0fcffff', 'lea', 'ecx, [ebp - 0x310]'), (255, 'e80c4e9aff', 'call', '0x6f153fb0'), (260, '6804010000', 'push', '0x104'), (265, '8d95f8feffff', 'lea', 'edx, [ebp - 0x108]'), (271, 'b9656d6167', 'mov', 'ecx, 0x67616d65'), (276, 'e8b74d9aff', 'call', '0x6f153f70'), (281, '8b9560ecffff', 'mov', 'edx, dword ptr [ebp - 0x13a0]'), (287, '8d85f8feffff', 'lea', 'eax, [ebp - 0x108]'), (293, '50', 'push', 'eax'), (294, '8d85f0fcffff', 'lea', 'eax, [ebp - 0x310]'), (300, '83c238', 'add', 'edx, 0x38'), (303, '50', 'push', 'eax'), (304, '8d85f4fdffff', 'lea', 'eax, [ebp - 0x20c]'), (310, '50', 'push', 'eax'), (311, '8d8570fcffff', 'lea', 'eax, [ebp - 0x390]'), (317, '50', 'push', 'eax'), (318, '8d8564ecffff', 'lea', 'eax, [ebp - 0x139c]'), (324, '50', 'push', 'eax'), (325, '8d8568ecffff', 'lea', 'eax, [ebp - 0x1398]'), (331, '50', 'push', 'eax'), (332, '8d8f8c010000', 'lea', 'ecx, [edi + 0x18c]'), (338, 'e8696d9aff', 'call', '0x6f155f60'), (343, '83f801', 'cmp', 'eax, 1'), (346, '751f', 'jne', '0x6f7af21b'), (348, '8d8570fcffff', 'lea', 'eax, [ebp - 0x390]'), (354, '8bce', 'mov', 'ecx, esi'), (356, '50', 'push', 'eax'), (357, 'ffb564ecffff', 'push', 'dword ptr [ebp - 0x139c]'), (363, 'ffb568ecffff', 'push', 'dword ptr [ebp - 0x1398]'), (369, 'e84ab00000', 'call', '0x6f7ba260'), (374, 'e947010000', 'jmp', '0x6f7af362'), (379, '83f805', 'cmp', 'eax, 5'), (382, 'bb11000000', 'mov', 'ebx, 0x11'), (387, 'b935000000', 'mov', 'ecx, 0x35'), (392, '0f44d9', 'cmove', 'ebx, ecx'), (395, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (401, 'e8aa859aff', 'call', '0x6f1577e0'), (406, '8b8e14040000', 'mov', 'ecx, dword ptr [esi + 0x414]'), (412, '85c9', 'test', 'ecx, ecx'), (414, '740b', 'je', '0x6f7af24b'), (416, '899e00040000', 'mov', 'dword ptr [esi + 0x400], ebx'), (422, 'e865539bff', 'call', '0x6f1645b0'), (427, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (433, 'e8ea919aff', 'call', '0x6f158440'), (438, 'e907010000', 'jmp', '0x6f7af362'), (443, '85c9', 'test', 'ecx, ecx'), (445, '0f84ff000000', 'je', '0x6f7af362'), (451, '83bfa402000000', 'cmp', 'dword ptr [edi + 0x2a4], 0'), (458, '740d', 'je', '0x6f7af279'), (460, '8d4f70', 'lea', 'ecx, [edi + 0x70]'), (463, 'e8bc729aff', 'call', '0x6f156530'), (468, 'e9e9000000', 'jmp', '0x6f7af362'), (473, '85c9', 'test', 'ecx, ecx'), (475, '0f84e1000000', 'je', '0x6f7af362'), (481, '8d4f70', 'lea', 'ecx, [edi + 0x70]'), (484, '8d956cecffff', 'lea', 'edx, [ebp - 0x1394]'), (490, 'e8816e9aff', 'call', '0x6f156110'), (495, '83f801', 'cmp', 'eax, 1'), (498, '0f85ca000000', 'jne', '0x6f7af362'), (504, '8d856cecffff', 'lea', 'eax, [ebp - 0x1394]'), (510, '8bce', 'mov', 'ecx, esi'), (512, '50', 'push', 'eax'), (513, 'e86ab30000', 'call', '0x6f7ba610'), (518, 'e9b7000000', 'jmp', '0x6f7af362'), (523, '8d4770', 'lea', 'eax, [edi + 0x70]'), (526, '8bce', 'mov', 'ecx, esi'), (528, '50', 'push', 'eax'), (529, '8b4728', 'mov', 'eax, dword ptr [edi + 0x28]'), (532, '53', 'push', 'ebx'), (533, 'ff700c', 'push', 'dword ptr [eax + 0xc]'), (536, 'e8d3820000', 'call', '0x6f7b7590'), (541, 'e9a0000000', 'jmp', '0x6f7af362'), (546, '8b4724', 'mov', 'eax, dword ptr [edi + 0x24]'), (549, 'd1e8', 'shr', 'eax, 1'), (551, '83e001', 'and', 'eax, 1'), (554, '750e', 'jne', '0x6f7af2da'), (556, '8b8f9c020000', 'mov', 'ecx, dword ptr [edi + 0x29c]'), (562, '8b9798020000', 'mov', 'edx, dword ptr [edi + 0x298]'), (568, 'eb04', 'jmp', '0x6f7af2de'), (570, '33c9', 'xor', 'ecx, ecx'), (572, '33d2', 'xor', 'edx, edx'), (574, '51', 'push', 'ecx'), (575, '52', 'push', 'edx'), (576, '50', 'push', 'eax'), (577, '8d4740', 'lea', 'eax, [edi + 0x40]'), (580, '8bce', 'mov', 'ecx, esi'), (582, '50', 'push', 'eax'), (583, '8d4770', 'lea', 'eax, [edi + 0x70]'), (586, '50', 'push', 'eax'), (587, '8b4728', 'mov', 'eax, dword ptr [edi + 0x28]'), (590, '53', 'push', 'ebx'), (591, 'ff700c', 'push', 'dword ptr [eax + 0xc]'), (594, 'e819810000', 'call', '0x6f7b7410'), (599, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (605, 'e8de849aff', 'call', '0x6f1577e0'), (610, '8b9e20060000', 'mov', 'ebx, dword ptr [esi + 0x620]'), (616, '85db', 'test', 'ebx, ebx'), (618, '7e14', 'jle', '0x6f7af320'), (620, '53', 'push', 'ebx'), (621, '8d8e18060000', 'lea', 'ecx, [esi + 0x618]'), (627, 'e848d30000', 'call', '0x6f7bc660'), (632, '53', 'push', 'ebx'), (633, '8bce', 'mov', 'ecx, esi'), (635, 'e860ab0000', 'call', '0x6f7b9e80'), (640, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (646, 'e815919aff', 'call', '0x6f158440'), (651, 'eb35', 'jmp', '0x6f7af362'), (653, '8b4724', 'mov', 'eax, dword ptr [edi + 0x24]'), (656, 'd1e8', 'shr', 'eax, 1'), (658, '83e001', 'and', 'eax, 1'), (661, '750e', 'jne', '0x6f7af345'), (663, '8b8f9c020000', 'mov', 'ecx, dword ptr [edi + 0x29c]'), (669, '8b9798020000', 'mov', 'edx, dword ptr [edi + 0x298]'), (675, 'eb04', 'jmp', '0x6f7af349'), (677, '33c9', 'xor', 'ecx, ecx'), (679, '33d2', 'xor', 'edx, edx'), (681, '51', 'push', 'ecx'), (682, '52', 'push', 'edx'), (683, '50', 'push', 'eax'), (684, '8d4740', 'lea', 'eax, [edi + 0x40]'), (687, '8bce', 'mov', 'ecx, esi'), (689, '50', 'push', 'eax'), (690, '8d4770', 'lea', 'eax, [edi + 0x70]'), (693, '50', 'push', 'eax'), (694, '8b4728', 'mov', 'eax, dword ptr [edi + 0x28]'), (697, '53', 'push', 'ebx'), (698, 'ff700c', 'push', 'dword ptr [eax + 0xc]'), (701, 'e8ae800000', 'call', '0x6f7b7410'), (706, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (712, 'e873849aff', 'call', '0x6f1577e0'), (717, '57', 'push', 'edi'), (718, 'b998f8be6f', 'mov', 'ecx, 0x6fbef898'), (723, 'e808950000', 'call', '0x6f7b8880'), (728, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (734, 'e8bd909aff', 'call', '0x6f158440'), (739, '8b4dfc', 'mov', 'ecx, dword ptr [ebp - 4]'), (742, '5f', 'pop', 'edi'), (743, '5e', 'pop', 'esi'), (744, '33cd', 'xor', 'ecx, ebp'), (746, '5b', 'pop', 'ebx'), (747, 'e8951dfcff', 'call', '0x6f771125'), (752, '8be5', 'mov', 'esp, ebp'), (754, '5d', 'pop', 'ebp'), (755, 'c20400', 'ret', '4')]}, 'owner_pre': {'start': 1870365584, 'end': 1870365816, 'size': 232, 'insns': 68, 'kind': 'ret_cc8', 'jmax': 1870365800, 'rets': [231], 'sha': '840d21f1ed40c6a1ca57d0dd622f9d6da5a436244cf54f8eb827a2775d5446a3', 'seq': [(0, '56', 'push', 'esi'), (1, '8bf1', 'mov', 'esi, ecx'), (3, '57', 'push', 'edi'), (4, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (10, 'e841f499ff', 'call', '0x6f1577e0'), (15, '8b8618040000', 'mov', 'eax, dword ptr [esi + 0x418]'), (21, '85c0', 'test', 'eax, eax'), (23, '7415', 'je', '0x6f7b83be'), (25, '50', 'push', 'eax'), (26, 'b920f8be6f', 'mov', 'ecx, 0x6fbef820'), (31, 'e82c040000', 'call', '0x6f7b87e0'), (36, 'c7861804000000000000', 'mov', 'dword ptr [esi + 0x418], 0'), (46, '8b86fc030000', 'mov', 'eax, dword ptr [esi + 0x3fc]'), (52, '85c0', 'test', 'eax, eax'), (54, '7460', 'je', '0x6f7b8428'), (56, '83f802', 'cmp', 'eax, 2'), (59, '7c20', 'jl', '0x6f7b83ed'), (61, '83f805', 'cmp', 'eax, 5'), (64, '7d1b', 'jge', '0x6f7b83ed'), (66, '6a00', 'push', '0'), (68, '6a00', 'push', '0'), (70, '6a00', 'push', '0'), (72, '6a00', 'push', '0'), (74, '6a00', 'push', '0'), (76, '6a00', 'push', '0'), (78, 'ffb600040000', 'push', 'dword ptr [esi + 0x400]'), (84, '8bce', 'mov', 'ecx, esi'), (86, 'e805efffff', 'call', '0x6f7b72f0'), (91, 'eb32', 'jmp', '0x6f7b841f'), (93, '83f807', 'cmp', 'eax, 7'), (96, '7c20', 'jl', '0x6f7b8412'), (98, '83f808', 'cmp', 'eax, 8'), (101, '7e10', 'jle', '0x6f7b8407'), (103, '83f80b', 'cmp', 'eax, 0xb'), (106, '7516', 'jne', '0x6f7b8412'), (108, '6a0c', 'push', '0xc'), (110, '8bce', 'mov', 'ecx, esi'), (112, 'e8abefffff', 'call', '0x6f7b73b0'), (117, 'eb0b', 'jmp', '0x6f7b8412'), (119, '6a00', 'push', '0'), (121, '6a0c', 'push', '0xc'), (123, '8bce', 'mov', 'ecx, esi'), (125, 'e8cef4ffff', 'call', '0x6f7b78e0'), (130, 'ffb628030000', 'push', 'dword ptr [esi + 0x328]'), (136, '8bce', 'mov', 'ecx, esi'), (138, 'e8c1efffff', 'call', '0x6f7b73e0'), (143, '6a00', 'push', '0'), (145, '8bce', 'mov', 'ecx, esi'), (147, 'e8e87effff', 'call', '0x6f7b0310'), (152, '83be3006000000', 'cmp', 'dword ptr [esi + 0x630], 0'), (159, '7413', 'je', '0x6f7b8444'), (161, '6a0c', 'push', '0xc'), (163, '8bce', 'mov', 'ecx, esi'), (165, 'c7863006000000000000', 'mov', 'dword ptr [esi + 0x630], 0'), (175, 'e89cf6ffff', 'call', '0x6f7b7ae0'), (180, '8b8e14040000', 'mov', 'ecx, dword ptr [esi + 0x414]'), (186, '85c9', 'test', 'ecx, ecx'), (188, '741a', 'je', '0x6f7b8468'), (190, 'e85dc19aff', 'call', '0x6f1645b0'), (195, '8b8e14040000', 'mov', 'ecx, dword ptr [esi + 0x414]'), (201, 'e892c19aff', 'call', '0x6f1645f0'), (206, 'c7861404000000000000', 'mov', 'dword ptr [esi + 0x414], 0'), (216, '8d8ee4030000', 'lea', 'ecx, [esi + 0x3e4]'), (222, 'e8cdff99ff', 'call', '0x6f158440'), (227, '5f', 'pop', 'edi'), (228, '33c0', 'xor', 'eax, eax'), (230, '5e', 'pop', 'esi'), (231, 'c3', 'ret', '')]}, 'task_lookup': {'start': 1870366688, 'end': 1870366841, 'size': 153, 'insns': 65, 'kind': 'ret_cc7', 'jmax': 1870366806, 'rets': [96, 150], 'sha': 'cf61ed8f7efe7a95a721adc85ce2ad35773d838f249e46c5bb8655f549a1bf01', 'seq': [(0, '55', 'push', 'ebp'), (1, '8bec', 'mov', 'ebp, esp'), (3, '83ec08', 'sub', 'esp, 8'), (6, '53', 'push', 'ebx'), (7, '56', 'push', 'esi'), (8, '8bf1', 'mov', 'esi, ecx'), (10, '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'), (13, '57', 'push', 'edi'), (14, '8975fc', 'mov', 'dword ptr [ebp - 4], esi'), (17, '33ff', 'xor', 'edi, edi'), (19, '8b590c', 'mov', 'ebx, dword ptr [ecx + 0xc]'), (22, '83c110', 'add', 'ecx, 0x10'), (25, 'e8c2a299ff', 'call', '0x6f152ac0'), (30, '85c0', 'test', 'eax, eax'), (32, '7536', 'jne', '0x6f7b8838'), (34, '83c604', 'add', 'esi, 4'), (37, '897508', 'mov', 'dword ptr [ebp + 8], esi'), (40, '85db', 'test', 'ebx, ebx'), (42, '742c', 'je', '0x6f7b8838'), (44, '8d4620', 'lea', 'eax, [esi + 0x20]'), (47, '6a01', 'push', '1'), (49, '8bc8', 'mov', 'ecx, eax'), (51, '8945f8', 'mov', 'dword ptr [ebp - 8], eax'), (54, 'e825f099ff', 'call', '0x6f157840'), (59, '8b7634', 'mov', 'esi, dword ptr [esi + 0x34]'), (62, '85f6', 'test', 'esi, esi'), (64, '7e0c', 'jle', '0x6f7b882e'), (66, '395e0c', 'cmp', 'dword ptr [esi + 0xc], ebx'), (69, '741c', 'je', '0x6f7b8843'), (71, '8b7608', 'mov', 'esi, dword ptr [esi + 8]'), (74, '85f6', 'test', 'esi, esi'), (76, '7ff4', 'jg', '0x6f7b8822'), (78, '8b4df8', 'mov', 'ecx, dword ptr [ebp - 8]'), (81, '6a01', 'push', '1'), (83, 'e828fc99ff', 'call', '0x6f158460'), (88, '8bc7', 'mov', 'eax, edi'), (90, '5f', 'pop', 'edi'), (91, '5e', 'pop', 'esi'), (92, '5b', 'pop', 'ebx'), (93, '8be5', 'mov', 'esp, ebp'), (95, '5d', 'pop', 'ebp'), (96, 'c20400', 'ret', '4'), (99, '397e10', 'cmp', 'dword ptr [esi + 0x10], edi'), (102, '750e', 'jne', '0x6f7b8856'), (104, '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'), (107, '56', 'push', 'esi'), (108, 'e81f360000', 'call', '0x6f7bbe70'), (113, 'bf01000000', 'mov', 'edi, 1'), (118, '8b5dfc', 'mov', 'ebx, dword ptr [ebp - 4]'), (121, '6a01', 'push', '1'), (123, '8d4b24', 'lea', 'ecx, [ebx + 0x24]'), (126, 'e8fdfb99ff', 'call', '0x6f158460'), (131, '85ff', 'test', 'edi, edi'), (133, '74d1', 'je', '0x6f7b8838'), (135, '8b13', 'mov', 'edx, dword ptr [ebx]'), (137, '8bcb', 'mov', 'ecx, ebx'), (139, '56', 'push', 'esi'), (140, 'ff12', 'call', 'dword ptr [edx]'), (142, '8bc7', 'mov', 'eax, edi'), (144, '5f', 'pop', 'edi'), (145, '5e', 'pop', 'esi'), (146, '5b', 'pop', 'ebx'), (147, '8be5', 'mov', 'esp, ebp'), (149, '5d', 'pop', 'ebp'), (150, 'c20400', 'ret', '4')]}, 'lock_enter_L2': {'start': 1863681552, 'end': 1863681717, 'size': 165, 'insns': 52, 'kind': 'hit_cc', 'jmax': 1863681648, 'rets': [83], 'sha': '8478acee0fb2a12c0cb8a4e310dd9b493f12f0055fba149b4a3d1027d4df7cb3', 'seq': [(0, '56', 'push', 'esi'), (1, '8bf1', 'mov', 'esi, ecx'), (3, '85d2', 'test', 'edx, edx'), (5, '7406', 'je', '0x6f15861d'), (7, '5e', 'pop', 'esi'), (8, 'e9c3feffff', 'jmp', '0x6f1584e0'), (13, '53', 'push', 'ebx'), (14, '57', 'push', 'edi'), (15, '8d7e08', 'lea', 'edi, [esi + 8]'), (18, 'b901000000', 'mov', 'ecx, 1'), (23, '6a02', 'push', '2'), (25, '8bd7', 'mov', 'edx, edi'), (27, 'e8f0f3ffff', 'call', '0x6f157a20'), (32, '8bd8', 'mov', 'ebx, eax'), (34, '8bd3', 'mov', 'edx, ebx'), (36, '81e20000e0ff', 'and', 'edx, 0xffe00000'), (42, '3bda', 'cmp', 'ebx, edx'), (44, '7526', 'jne', '0x6f158664'), (46, '8bce', 'mov', 'ecx, esi'), (48, 'e89bfeffff', 'call', '0x6f1584e0'), (53, '8bcf', 'mov', 'ecx, edi'), (55, 'e8c4a5ffff', 'call', '0x6f152c10'), (60, '85db', 'test', 'ebx, ebx'), (62, '7410', 'je', '0x6f158660'), (64, 'c1eb15', 'shr', 'ebx, 0x15'), (67, 'ff349d2cbcbd6f', 'push', 'dword ptr [ebx*4 + 0x6fbdbc2c]'), (74, 'ff1558e1946f', 'call', 'dword ptr [0x6f94e158]'), (80, '5f', 'pop', 'edi'), (81, '5b', 'pop', 'ebx'), (82, '5e', 'pop', 'esi'), (83, 'c3', 'ret', ''), (84, '8b35cc84b66f', 'mov', 'esi, dword ptr [0x6fb684cc]'), (90, '8d9b00000000', 'lea', 'ebx, [ebx]'), (96, '8b07', 'mov', 'eax, dword ptr [edi]'), (98, 'a801', 'test', 'al, 1'), (100, '75ea', 'jne', '0x6f158660'), (102, 'e885d1ffff', 'call', '0x6f155800'), (107, '4e', 'dec', 'esi'), (108, '75f2', 'jne', '0x6f158670'), (110, '8bc3', 'mov', 'eax, ebx'), (112, 'c1e815', 'shr', 'eax, 0x15'), (115, '6860ea0000', 'push', '0xea60'), (120, 'ff34852cbcbd6f', 'push', 'dword ptr [eax*4 + 0x6fbdbc2c]'), (127, 'ff1560e2946f', 'call', 'dword ptr [0x6f94e260]'), (133, '85c0', 'test', 'eax, eax'), (135, '74c7', 'je', '0x6f158660'), (137, 'b9480cbe6f', 'mov', 'ecx, 0x6fbe0c48'), (142, 'e86da5ffff', 'call', '0x6f152c10'), (147, 'ff1564e2946f', 'call', 'dword ptr [0x6f94e264]'), (153, 'e8d2efffff', 'call', '0x6f157680'), (158, 'e8ddefffff', 'call', '0x6f157690'), (163, 'ebaf', 'jmp', '0x6f158664')]}, 'lock_exit_L2': {'start': 1863681744, 'end': 1863681796, 'size': 52, 'insns': 21, 'kind': 'ret_cc12', 'jmax': 1863681794, 'rets': [51], 'sha': 'b89eb2212cc7192c086a0d0aaae8dabb88afa20621cc768507468a509d12deb8', 'seq': [(0, '56', 'push', 'esi'), (1, '8bf1', 'mov', 'esi, ecx'), (3, '85d2', 'test', 'edx, edx'), (5, '7406', 'je', '0x6f1586dd'), (7, '5e', 'pop', 'esi'), (8, 'e9d3feffff', 'jmp', '0x6f1585b0'), (13, '8b4608', 'mov', 'eax, dword ptr [esi + 8]'), (16, '8d5608', 'lea', 'edx, [esi + 8]'), (19, '250000e0ff', 'and', 'eax, 0xffe00000'), (24, 'b901000000', 'mov', 'ecx, 1'), (29, '40', 'inc', 'eax'), (30, '6a02', 'push', '2'), (32, '50', 'push', 'eax'), (33, 'e80af4ffff', 'call', '0x6f157b00'), (38, '85c0', 'test', 'eax, eax'), (40, '7408', 'je', '0x6f158702'), (42, '8bce', 'mov', 'ecx, esi'), (44, '5e', 'pop', 'esi'), (45, 'e9aefeffff', 'jmp', '0x6f1585b0'), (50, '5e', 'pop', 'esi'), (51, 'c3', 'ret', '')]}, 'subobj_ctor': {'start': 1863677088, 'end': 1863677141, 'size': 53, 'insns': 14, 'kind': 'jmp_tail_cc11', 'jmax': 1863680432, 'rets': [], 'sha': 'f6299430de7836328d83113d3c73c0a0d7c53e0d913042edb5efc755ab07dbde', 'seq': [(0, '56', 'push', 'esi'), (1, '8bf1', 'mov', 'esi, ecx'), (3, 'c70600000000', 'mov', 'dword ptr [esi], 0'), (9, 'c7460400000000', 'mov', 'dword ptr [esi + 4], 0'), (16, 'e86b0a0000', 'call', '0x6f157f20'), (21, 'a19420be6f', 'mov', 'eax, dword ptr [0x6fbe2094]'), (26, '85c0', 'test', 'eax, eax'), (28, '7408', 'je', '0x6f1574c6'), (30, '897004', 'mov', 'dword ptr [eax + 4], esi'), (33, 'a19420be6f', 'mov', 'eax, dword ptr [0x6fbe2094]'), (38, '894608', 'mov', 'dword ptr [esi + 8], eax'), (41, '89359420be6f', 'mov', 'dword ptr [0x6fbe2094], esi'), (47, '5e', 'pop', 'esi'), (48, 'e9db0c0000', 'jmp', '0x6f1581b0')]}, 'elem_dtor': {'start': 1870296464, 'end': 1870296525, 'size': 61, 'insns': 22, 'kind': 'ret_cc3', 'jmax': 1870296523, 'rets': [60], 'sha': '35bbf74bc58363bac44302fee7c0b6961e92a52feed74541d26e3d4ae3955a68', 'seq': [(0, '56', 'push', 'esi'), (1, '8bf1', 'mov', 'esi, ecx'), (3, 'e8a84e0100', 'call', '0x6f7bc440'), (8, '8b5604', 'mov', 'edx, dword ptr [esi + 4]'), (11, '85d2', 'test', 'edx, edx'), (13, '742c', 'je', '0x6f7a75cb'), (15, '8b4e08', 'mov', 'ecx, dword ptr [esi + 8]'), (18, '85c9', 'test', 'ecx, ecx'), (20, '7f04', 'jg', '0x6f7a75aa'), (22, 'f7d1', 'not', 'ecx'), (24, 'eb08', 'jmp', '0x6f7a75b2'), (26, '8d4604', 'lea', 'eax, [esi + 4]'), (29, '2b4204', 'sub', 'eax, dword ptr [edx + 4]'), (32, '03c8', 'add', 'ecx, eax'), (34, '8911', 'mov', 'dword ptr [ecx], edx'), (36, '8b4e04', 'mov', 'ecx, dword ptr [esi + 4]'), (39, '8b4608', 'mov', 'eax, dword ptr [esi + 8]'), (42, '894104', 'mov', 'dword ptr [ecx + 4], eax'), (45, 'c7460400000000', 'mov', 'dword ptr [esi + 4], 0'), (52, 'c7460800000000', 'mov', 'dword ptr [esi + 8], 0'), (59, '5e', 'pop', 'esi'), (60, 'c3', 'ret', '')]}, 'drain': {'start': 1862586608, 'end': 1862586689, 'size': 81, 'insns': 31, 'kind': 'ret_cc15', 'jmax': 1862586670, 'rets': [78], 'sha': '4733b1f1b771ca1d0f7e8050f3bf5db915cd67d02ee7b1247b9517958184d5d7', 'seq': [(0, '55', 'push', 'ebp'), (1, '8bec', 'mov', 'ebp, esp'), (3, '56', 'push', 'esi'), (4, '8bf1', 'mov', 'esi, ecx'), (6, '837e0c00', 'cmp', 'dword ptr [esi + 0xc], 0'), (10, '7432', 'je', '0x6f04d12e'), (12, '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'), (15, '85c0', 'test', 'eax, eax'), (17, '53', 'push', 'ebx'), (18, '57', 'push', 'edi'), (19, 'bf7f000000', 'mov', 'edi, 0x7f'), (24, 'bb742d956f', 'mov', 'ebx, 0x6f952d74'), (29, '0f457d0c', 'cmovne', 'edi, dword ptr [ebp + 0xc]'), (33, '0f45d8', 'cmovne', 'ebx, eax'), (36, '8b4e0c', 'mov', 'ecx, dword ptr [esi + 0xc]'), (39, '6a00', 'push', '0'), (41, '57', 'push', 'edi'), (42, '53', 'push', 'ebx'), (43, '8b01', 'mov', 'eax, dword ptr [ecx]'), (45, '51', 'push', 'ecx'), (46, '89460c', 'mov', 'dword ptr [esi + 0xc], eax'), (49, 'e8a8340d00', 'call', '0x6f1205ce'), (54, '837e0c00', 'cmp', 'dword ptr [esi + 0xc], 0'), (58, '75e8', 'jne', '0x6f04d114'), (60, '5f', 'pop', 'edi'), (61, '5b', 'pop', 'ebx'), (62, 'c7461000000000', 'mov', 'dword ptr [esi + 0x10], 0'), (69, 'c7460800000000', 'mov', 'dword ptr [esi + 8], 0'), (76, '5e', 'pop', 'esi'), (77, '5d', 'pop', 'ebp'), (78, 'c20c00', 'ret', '0xc')]}}, 'aux': {'lock_enter_shell': {'va': 1863678016, 'size': 15, 'insns': 6, 'kind': 'ret_cc1', 'sha': '06b7745affd9a5fa1fcdc00b378560e3b057b73d30d4b1a7604017118199f28b'}, 'lock_exit_shell': {'va': 1863681120, 'size': 15, 'insns': 6, 'kind': 'ret_cc1', 'sha': '4ba370b8e621790835860b6ebc59ad4d3be20aa2a94aafefe17a7f08acefd366'}, 'enter_cs_wrap': {'va': 1863677920, 'size': 8, 'insns': 3, 'kind': 'ret_cc8', 'sha': 'b63fb794623e87560c9abd89bc89c56ef8c8f47a8006944f3925f40c021c8176'}, 'exit_cs_wrap': {'va': 1863681088, 'size': 8, 'insns': 3, 'kind': 'ret_cc8', 'sha': '357a3636a12232dd4bbb56eed8a0d3647c090d7e047c21e0bce7c8a7657c98f1'}, 'cmpxchg_a70': {'va': 1863678496, 'size': 106, 'insns': 49, 'kind': 'ret_cc6', 'sha': '61b2b71dd561153075a294a3deef4138ed41fc823049395654ba5138073db2df'}, 'cas_a70_11b': {'va': 1863658096, 'size': 11, 'insns': 3, 'kind': 'ret_cc5', 'sha': '3faf94b12a065381c144cda9f54f144bbd470a9dffb95f2c4216979bf0ed0775'}, 'dec_ac0': {'va': 1863658176, 'size': 11, 'insns': 4, 'kind': 'ret_cc5', 'sha': 'bf237ff59a386d293687cbda949062ef212a6180d006b3b9f6dc9e09ba4bdd77'}, 'xchg_af0': {'va': 1863658224, 'size': 6, 'insns': 3, 'kind': 'ret_cc10', 'sha': 'c15a80bfdc692453fe95522b9869d0d7f234bfde152e98a6771854ce08924461'}, 'inc_2c10': {'va': 1863658512, 'size': 11, 'insns': 4, 'kind': 'ret_cc5', 'sha': '798690f1d5bba715fc91c82a101e77702a9aa86b8343b56ffa523855941cfd23'}, 'nop_pad_5800': {'va': 1863669760, 'size': 41, 'insns': 41, 'kind': 'ret_cc7', 'sha': '40313c2385dfaa3d72dbb37304994494645ec133346388bcf888b2fd5c63db96'}, 'cs_leave_1a0': {'va': 1863680416, 'size': 13, 'insns': 3, 'kind': 'ret_cc3', 'sha': 'df28272a6e60e9f8d892c8dfa1be7267d7497420616b39234337c5a488ecf52f'}, 'cs_leave_1b0': {'va': 1863680432, 'size': 13, 'insns': 3, 'kind': 'ret_cc3', 'sha': '48aeb9af29c480494a32f1c3d41f4d3b57d2cbf9e550e4f79b14b06b891b1326'}, 'tab_init_f20': {'va': 1863679776, 'size': 76, 'insns': 19, 'kind': 'ret_cc4', 'sha': 'f2749887ba6180affdee41529ded95503a241b98e89ff34ceadb5315b31d3d2f'}, 'fwd_4e0': {'va': 1863681248, 'size': 185, 'insns': 61, 'kind': 'ret_cc7', 'sha': '819b668d8812b7da0ea6abb804f903dce0b33639a56ad87bb4cd6f1c0ee6a629'}, 'fwd_5b0': {'va': 1863681456, 'size': 30, 'insns': 8, 'kind': 'ret_cc2', 'sha': '519e4b37ee6ae2d7159c5859528915f0ab0323fdca70c10ad3a244708ccdb771'}, 'fwd_680': {'va': 1863677568, 'size': 15, 'insns': 3, 'kind': 'jmp_tail_cc1', 'sha': 'ebf1eb22dbdba89e2f43c5d79ea8481582e3e1ae48e975e9acdc54c0aefeb767'}, 'fwd_690': {'va': 1863677584, 'size': 15, 'insns': 3, 'kind': 'jmp_tail_cc1', 'sha': 'b01d9c27a27012a4e2189b1a51198145e42335f53545632d039cebeb76b2f620'}, 'chkstk_12b0': {'va': 1870074544, 'size': 43, 'insns': 19, 'kind': 'hit_cc', 'sha': 'f8675b4976f7b8efc0bd917aebab734d11ca90222d20bcd2a166ce9914ed2b6e'}, 'atomic_slow_a20': {'va': 1863678496, 'size': 106, 'insns': 49, 'kind': 'ret_cc6', 'sha': '61b2b71dd561153075a294a3deef4138ed41fc823049395654ba5138073db2df'}, 'atomic_slow_b00': {'va': 1863678720, 'size': 102, 'insns': 49, 'kind': 'ret_cc10', 'sha': 'a559947269c5d7bc3612110d5b34c33f8f682e15d820ab0a8e4656f2fbbc34da'}, 'slow_980_host': {'va': 1870326144, 'size': 1602, 'insns': 420, 'kind': 'ret_true_pad', 'sha': 'ef0c892a7c27e9a26d7f26545573017077d6ba3027070e7efe0fb621bf01f12c'}, 'owner2_host': {'va': 1870314844, 'size': 269, 'insns': 87, 'kind': 'ret_true_pad', 'sha': 'f8f4d63a4edd78d2d6f61c6bb41facea0687c66415f8c9beec8a45d79089ab42'}, 'exit_l2_host2': {'va': 1863681924, 'size': 32, 'insns': 13, 'kind': 'ret_cc12', 'sha': '4d839ec4b1c6466ec8cb2e786c4e0363b14f5ce6c108e06a2d9ab2d5fe9e3ffc'}, 'flush_host_9d50': {'va': 1870372176, 'size': 291, 'insns': 78, 'kind': 'ret_cc13', 'sha': '70804214bb1c94d3c29c89421149f3e435dd81876dada306b27b61ce8bacc041'}, 'be_45b0': {'va': 1863730608, 'size': 17, 'insns': 7, 'kind': 'hit_cc', 'sha': 'cb5715cd0a05f646c837bc18a87f0c0b1569500bde4edcbc4bc8cdf1f49cfa4b'}, 'be_45f0': {'va': 1863730672, 'size': 17, 'insns': 6, 'kind': 'jmp_tail_cc15', 'sha': '6cc4fad5e6c2518fb103db07a2ba2da811ad1622a07eea372db56f8a83438432'}}, 'iat': {'0x6f94e158': 'KERNEL32.dll!SetEvent', '0x6f94e260': 'KERNEL32.dll!WaitForSingleObject', '0x6f94e264': 'KERNEL32.dll!GetCurrentThreadId', '0x6f94e280': 'KERNEL32.dll!EnterCriticalSection', '0x6f94e284': 'KERNEL32.dll!LeaveCriticalSection', '0x6f94e5c8': 'Storm.dll!#403', '0x6f94e268': 'KERNEL32.dll!InitializeCriticalSection', '0x6f94e288': 'KERNEL32.dll!DeleteCriticalSection'}, 'st_lease': {'frame_size': 3, 'chkstk_call': 8, 'cookie_read': 13, 'cookie_xor': 18, 'tail_gs_check': 747, 't_read': 31, 't_sub': 34, 'ebx': {'t7': (1870328034, 53), 't8': (1870328027, 51), 't9': (1870328020, 1), 'default': (1870328013, 45)}, 'sete': 79, 'ob_read': 71, 'ob_add': 82, 'ob_cmp': 87, 'ob_ja': 90, 'jtable_va': 1870328728, 'jtable': [1870328071, 1870328491, 1870328674, 1870328514, 1870328411, 1870328441, 1870328621], 'jmp_tbl': 96, 'arm0': {'p28_reads': [103, 529, 587, 694], 'memset_n': [120, 173, 199], 'memset_call': [168, 194, 220], 'game_imm': 271, 'fmt_call': 338, 'fmt_va': 1863671648, 'cb_call': 369, 'cb_site': 1870328337}, 'arm4': {'cmp5': 379, 'ebx11': 382, 'cmove35': 392, 'lock_enters': [401, 605, 712], 'lock_exits': [433, 646, 734], 'f400_write': 416, 'be45b0': 422}, 'bit_gates': [549, 656], 'cal7410': [594, 701], 'arm3': {'c660': 627, 'c620_read': 610, 'c618': 621, 'flush9e80': 635}, 'arm6': {'push_edi': 717, 'reg_call': 723, 'reg_ctx': 718}, 'arm1': {'cal7590': 536}, 'arm5': {'cal6110': 490, 'cb_a610': 513}, 'arm4b': {'cal6530': 463}, 'callers': [{'site': 1870323847, 'host': 1870323440}, {'site': 1870326349, 'host': 1870326144}, {'site': 1870326832, 'host': 1870326144}, {'site': 1870372456, 'host': 1870372176}]}, 'st_owner': {'lock_enter': 10, 'slot_leas': [4, 216], 't418_read': 15, 'lookup_call': 31, 'lookup_ctx': 26, 't418_clear': 36, 'state_read': 46, 'gates': [56, 61, 93, 98, 103], 'cln72f0': 86, 'cln73b0': 112, 'cln78e0': 125, 'cln73e0': 138, 'cln0310': 147, 'cln7ae0': 175, 't630': 152, 'be45b0': 190, 'be45f0': 201, 't414_clear': 206, 'lock_exit': 222, 'callers': [{'site': 1870323549, 'host': 1870323440}, {'site': 1870314972, 'host': 1870314844}]}, 'st_task': {'dec_gate': 25, 'busy_ret': 32, 'lock_enter': 54, 'lock_slot': 44, 'lock_idx': 47, 'head_read': 59, 'empty_exit': 64, 'match_cmp': 66, 'next_read': 71, 'loop_back': 76, 'empty_unlock': 83, 'match_gate': 99, 'unhash': 108, 'lock_exit': 126, 'vt0_call': 140, 'hit_ret1': 142, 'callers': [{'site': 1870315076, 'host': 1870314844}, {'site': 1870365615, 'host': 1870365584}]}, 'st_enter_l2': {'edx0_je': 5, 'edx0_fwd': 8, 'cas_call': 27, 'mask': 36, 'slow_je': 44, 'inner_call': 48, 'inc_calls': [55, 142], 'tbl_pushes': [67, 120], 'setev_call': 74, 'slow_shift': 64, 'timeout': 115, 'wait_call': 127, 'tid_call': 147, 'fwd_pair': [153, 158], 'nop_pad_call': 102, 'retry_cnt': 84, 'callers': [{'site': 1863678022, 'host': 1863678016}]}, 'st_exit_l2': {'edx0_je': 5, 'edx0_fwd': 8, 'cnt_read': 13, 'mask': 19, 'inc': 29, 'cas_call': 33, 'ok_je': 40, 'fail_jmps': [8, 45], 'callers': [{'site': 1863681126, 'host': 1863681120}, {'site': 1863681945, 'host': 1863681924}]}, 'st_subobj': {'zero1': 3, 'zero2': 9, 'init_call': 16, 'head_reads': [21, 33], 'head_write': 41, 'tail_jmp': 48, 'caller': [{'site': 1863675947, 'host': 1863675936}]}, 'st_elem_dtor': {'flush_call': 3, 'node_read': 8, 'cnt_read': 15, 'jg_arm': 20, 'not': 22, 'put': 34, 'cnt_write': 42, 'dbl_clear': [45, 52], 'e9_sites': [1871939107], 'e8_sites_n': 0}, 'st_drain': {'head_gate_cmp': 6, 'head_gate_je': 10, 'flavor_def': 19, 'tag_def': 24, 'tag_va': 1872047476, 'cmov': [29, 33], 'loop_head_read': 36, 'next_read': 43, 'unlink': 46, 'free_call': 49, 'loop_back': 58, 'calls_in_loop': [49], 'free_iat': 'Storm.dll!#403', 'thunk': {'va': 1863452110, 'size': 408, 'insns': 70, 'kind': 'ret_cc10', 'sha': '3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f'}, 'tail_clears': [62, 69]}, 'census': {'lock_enter_e8': 252, 'lock_exit_e8': 414, 'enter_cs_e8': 321, 'exit_cs_e8': 377, 'enter_l2_e8': 1, 'exit_l2_e8': 2, 'subobj_e8': 1}, 'dll_sha': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致（builder/探针两侧同 load_pe＋同 walk）；零桥 capstone＋PE 直读；PIN=builder gen_probe.py 自 Game.dll 机读机械注入零手抄；本窗＝R243 沿留移交①②③④四件 own-body＋⑧R241 注记十三③ pool_drain 叙述勘正候选裁定（e0291 取证注记十五）"
         % hashlib.sha256(data).hexdigest()[:16])
    iat = parse_imports()
    for slot, name in PIN["iat"].items():
        chk(iat.get(int(slot, 16)) == name, "S0 IAT %s exp %s got %r" % (slot, name, iat.get(int(slot, 16))))
    emit("[S0] IAT 定谳＝SetEvent@0x6f94e158／WaitForSingleObject@0x6f94e260／GetCurrentThreadId@0x6f94e264／EnterCriticalSection@0x6f94e280／LeaveCriticalSection@0x6f94e284／Storm!#403@0x6f94e5c8（%s 等）＝锁域等待/唤醒原语名面齐"
         % PIN["iat"][hex(0x6F94E5C8)])

    # ================= A ①lease_exec_big =================
    S = PIN["st_lease"]
    le = check_body("lease_exec", PIN["bodies"]["lease_exec"])
    chk(u_(le, "mov", "eax, 0x13a0") == S["frame_size"] and u_(le, "call", hx(0x6F7712B0)) == S["chkstk_call"],
        "A GS 帧 0x13a0＋__chkstk 站")
    chk(u_(le, "mov", "eax, dword ptr [0x6fb6a774]") == S["cookie_read"] and u_(le, "xor", "eax, ebp") == S["cookie_xor"],
        "A GS cookie 读/异或站")
    chk(u_(le, "call", hx(0x6F771125)) == S["tail_gs_check"], "A 尾 GS 校验站")
    chk(u_(le, "mov", "eax, dword ptr [edi + 0x14]") == S["t_read"] and u_(le, "sub", "eax, 7") == S["t_sub"],
        "A 类型读 [edi+0x14]＋sub 7 特判链头")
    for k in ("t7", "t8", "t9", "default"):
        site, val = S["ebx"][k]
        mn = "ebx, 0x35" if val == 0x35 else ("ebx, 0x33" if val == 0x33 else ("ebx, 1" if val == 1 else "ebx, 0x2d"))
        chk(0x6F7AF0A0 + u_(le, "mov", mn) == site, "A ebx 特判支 %s 站=%s" % (k, hx(site)))
    chk(u_(le, "sete", "cl") == S["sete"], "A sete cl（ebx==1 旗）")
    chk(u_(le, "mov", "eax, dword ptr [edi + 0x20]") == S["ob_read"] and u_(le, "add", "eax, 0x7fffffff") == S["ob_add"]
        and u_(le, "cmp", "eax, 6") == S["ob_cmp"] and 0x6F7AF0A0 + u_(le, "ja") == 0x6F7AF0A0 + S["ob_ja"],
        "A [edi+0x20] 七码越界门 add/cmp/ja")
    chk(S["jtable"] == [r32(S["jtable_va"] + 4 * i) for i in range(7)], "A 七臂跳表值表 PIN 一致（r32 复读）")
    chk(len(set(S["jtable"])) == 7 and PIN["bodies"]["lease_exec"]["start"] < S["jtable"][2] < PIN["bodies"]["lease_exec"]["end"]
        and S["jtable"][2] == max(S["jtable"]),
        "A 七臂跳表值域（7 值互异·臂2=体内尾段空支＝最大靶）")
    chk(u_(le, "jmp", "*0x6f7af398*") == S["jmp_tbl"], "A jmp [eax*4+0x6f7af398] 站")
    a0 = S["arm0"]
    chk(len(a0["p28_reads"]) == 4 and a0["p28_reads"][0] < 0x70 and n_(le, "push", "0x103") == 3
        and n_(le, "call", hx(0x6F7716BA)) == 3, "A 臂0＝[edi+0x28] 读恰 4 站（臂0/1/3/6·首站=臂0）＋三 memset 0x103 站")
    chk(u_(le, "mov", "ecx, 0x67616d65") == a0["game_imm"] and u_(le, "call", hx(0x6F155F60)) == a0["fmt_call"]
        and u_(le, "call", hx(0x6F7BA260)) == a0["cb_call"], "A 臂0＝'game' 立即数串＋格式化 0x6f155f60＋回调 0x6f7ba260")
    a4 = S["arm4"]
    chk(u_(le, "cmp", "eax, 5") == a4["cmp5"] and u_(le, "mov", "ebx, 0x11") == a4["ebx11"]
        and u_(le, "cmove", "ebx, ecx") == a4["cmove35"], "A 臂4＝eax==5→ebx 0x35/0x11 cmove 双值")
    chk(len(a4["lock_enters"]) == 3 and len(a4["lock_exits"]) == 3 and u_(le, "mov", "dword ptr [esi + 0x400], ebx") == a4["f400_write"]
        and u_(le, "call", hx(0x6F1645B0)) == a4["be45b0"],
        "A 锁进出＝0x3e4 域 0x6f1577e0/0x6f158440 各恰 3 站（臂3/4/6 对）＋臂4 [esi+0x400] 写码→[esi+0x414] 对象 0x6f1645b0")
    chk(len(S["bit_gates"]) == 2 and n_(le, "shr", "eax, 1") == 2 and n_(le, "and", "eax, 1") == 2,
        "A 臂3/6＝[edi+0x24]>>1&1 位门双站")
    chk(sorted(S["cal7410"]) == sorted(ops(le, "call", hx(0x6F7B7410))), "A 0x6f7b7410 六参调用恰 2 站（臂3/6）")
    a3 = S["arm3"]
    chk(u_(le, "mov", "ebx, dword ptr [esi + 0x620]") == a3["c620_read"] and u_(le, "lea", "ecx, [esi + 0x618]") == a3["c618"]
        and u_(le, "call", hx(0x6F7BC660)) == a3["c660"] and u_(le, "call", hx(0x6F7B9E80)) == a3["flush9e80"],
        "A 臂3＝0x618/0x620 计数冲刷对（0x6f7bc660＋0x6f7b9e80）＋0x3e4 锁进出")
    a6 = S["arm6"]
    pe = ops(le, "push", "edi")
    chk(u_(le, "mov", "ecx, 0x6fbef898") == a6["reg_ctx"] and u_(le, "call", hx(0x6F7B8880)) == a6["reg_call"]
        and len(pe) == 2 and 0x6F7AF0A0 + pe[1] == 0x6F7AF0A0 + a6["push_edi"],
        "A 臂6＝push 任务记录（序言＋臂6 共 2 站·末站=臂6）→全局 ctx 0x6fbef898 注册 0x6f7b8880")
    chk(u_(le, "call", hx(0x6F7B7590)) == S["arm1"]["cal7590"], "A 臂1＝0x6f7b7590 三参调用")
    chk(u_(le, "call", hx(0x6F156110)) == S["arm5"]["cal6110"] and u_(le, "call", hx(0x6F7BA610)) == S["arm5"]["cb_a610"],
        "A 臂5＝[edi+0x70] 0x6f156110 查询＋==1 支回调 0x6f7ba610")
    chk(u_(le, "call", hx(0x6F156530)) == S["arm4b"]["cal6530"], "A 臂4b＝[edi+0x70] 0x6f156530")
    chk(S["callers"] == [{"site": s, "host": h} for s, h in
                         ((0x6F7AE087, 0x6F7ADEF0), (0x6F7AEA4D, 0x6F7AE980), (0x6F7AEC30, 0x6F7AE980), (0x6F7B9E68, 0x6F7B9D50))]
        and all(census8(0xE8, 0x6F7AF0A0).count(c["site"]) for c in S["callers"]),
        "A caller E8 恰 4 站宿主表 {0x6f7adef0 栈属主·0x6f7ae980×2·0x6f7b9d50}")
    L, B_ = le["size"], le["insns"]
    emit("[PASS] A.①0x6f7af0a0 lease_exec_big own-body 全 SEQ＝%dB/%d 条 ret_true_pad sha %s＝**GS cookie 提交执行体**（帧 0x13a0 经 __chkstk 0x6f7712b0 探测·cookie [0x6fb6a774]^ebp 存 [ebp-4]·尾 call __security_check_cookie 0x6f771125）＝edi=[ebp+8] 任务记录 esi=this＝**[edi+0x14] 类型特判链**（==7→ebx=0x35·==8→ebx=0x33·==9→ebx=1 且 sete cl 旗·默认 ebx=0x2d）＝**[edi+0x20] 七码门**（add 0x7fffffff/cmp 6/ja 尾）→**jmp [eax*4+0x6f7af398] 七臂**＝{臂0 type1＝[edi+0x28] 读＋三 memset 0x103＋'game'(0x67616d65) 立即数串＋格式化 0x6f155f60→==1 支回调 0x6f7ba260｜臂1 type2＝[edi+0x70]＋0x6f7b7590｜臂2 type3＝**空支直退**｜臂3 type4＝[edi+0x24]>>1&1 位门双读 0x298/0x29c→0x6f7b7410 六参→0x3e4 锁→0x618/0x620 计数冲刷（0x6f7bc660＋0x6f7b9e80）→锁 exit｜臂4 type5＝eax==5→ebx cmove 0x35/0x11→0x3e4 锁 enter→[esi+0x400] 写码→[esi+0x414] 对象 0x6f1645b0→锁 exit｜臂4b＝[edi+0x70] 0x6f156530｜臂5 type6＝[edi+0x70] 0x6f156110→==1 支回调 0x6f7ba610｜臂6 type7＝位门→0x6f7b7410→锁→push 任务记录→全局 ctx 0x6fbef898 注册 0x6f7b8880→锁 exit}＝**caller E8 恰 4 站宿主全解** {0x6f7ae087∈0x6f7adef0 栈属主〔R243 既档 pend>0 支〕·0x6f7aea4d/0x6f7aec30∈0x6f7ae980 1602B 大体·0x6f7b9e68∈0x6f7b9d50 291B}＝esi 域 {0x3e4 锁项·0x400 字符码·0x414 对象} 与 owner_pre 同对象互证"
         % (L, B_, PIN["bodies"]["lease_exec"]["sha"][:16]))

    # ================= B ②owner_pre＋task_lookup =================
    S2 = PIN["st_owner"]
    opb = check_body("owner_pre", PIN["bodies"]["owner_pre"])
    chk(len(S2["slot_leas"]) == 2 and u_(opb, "call", hx(0x6F1577E0)) == S2["lock_enter"],
        "B owner_pre＝0x3e4 锁域（lea 进/出各一站）＋enter 站")
    chk(u_(opb, "mov", "eax, dword ptr [esi + 0x418]") == S2["t418_read"]
        and u_(opb, "mov", "ecx, 0x6fbef820") == S2["lookup_ctx"] and u_(opb, "call", hx(0x6F7B87E0)) == S2["lookup_call"]
        and u_(opb, "mov", "dword ptr [esi + 0x418], 0") == S2["t418_clear"],
        "B owner_pre＝[esi+0x418] 非零→task_lookup(全局 ctx 0x6fbef820)→清零")
    chk(u_(opb, "mov", "eax, dword ptr [esi + 0x3fc]") == S2["state_read"] and len(S2["gates"]) == 5
        and set(S2["gates"]) <= set(ops(opb, "cmp")), "B owner_pre＝[esi+0x3fc] 分态门 cmp 链五站")
    chk(u_(opb, "call", hx(0x6F7B72F0)) == S2["cln72f0"] and u_(opb, "call", hx(0x6F7B73B0)) == S2["cln73b0"]
        and u_(opb, "call", hx(0x6F7B78E0)) == S2["cln78e0"] and u_(opb, "call", hx(0x6F7B73E0)) == S2["cln73e0"]
        and u_(opb, "call", hx(0x6F7B0310)) == S2["cln0310"] and u_(opb, "call", hx(0x6F7B7AE0)) == S2["cln7ae0"],
        "B owner_pre＝六清理 callee 站（0x6f7b72f0/73b0/78e0/73e0/0310/7ae0）")
    chk(u_(opb, "cmp", "dword ptr [esi + 0x630], 0") == S2["t630"] and u_(opb, "call", hx(0x6F1645B0)) == S2["be45b0"]
        and u_(opb, "call", hx(0x6F1645F0)) == S2["be45f0"] and u_(opb, "mov", "dword ptr [esi + 0x414], 0") == S2["t414_clear"]
        and u_(opb, "call", hx(0x6F158440)) == S2["lock_exit"] and opb["seq"][-1][2] == "ret",
        "B owner_pre＝0x630 域门＋[esi+0x414] 对象 0x6f1645b0/5f0 对＋清零＋锁 exit＋返 0")
    chk(S2["callers"] == [{"site": 0x6F7ADF5D, "host": 0x6F7ADEF0}, {"site": 0x6F7ABDDC, "host": 0x6F7ABD5C}]
        and len(census8(0xE8, 0x6F7B8390)) == 2, "B owner_pre caller E8 恰 2 站宿主 {0x6f7adef0 栈属主·0x6f7abd5c}")

    S3 = PIN["st_task"]
    tlb = check_body("task_lookup", PIN["bodies"]["task_lookup"])
    chk(u_(tlb, "call", hx(0x6F152AC0)) == S3["dec_gate"] and u_(tlb, "jne", hx(0x6F7B8838)) == S3["busy_ret"],
        "B task_lookup＝入口 0x6f152ac0 原子门（非零→busy 返 0）")
    chk(u_(tlb, "lea", "eax, [esi + 0x20]") == S3["lock_slot"] and u_(tlb, "call", hx(0x6F157840)) == S3["lock_enter"],
        "B task_lookup＝lock_enter(锁项 esi+0x20·索引 1)")
    chk(u_(tlb, "mov", "esi, dword ptr [esi + 0x34]") == S3["head_read"] and u_(tlb, "jle", hx(0x6F7B882E)) == S3["empty_exit"],
        "B task_lookup＝[esi+0x34] 链头读＋空表出口")
    chk(u_(tlb, "cmp", "dword ptr [esi + 0xc], ebx") == S3["match_cmp"] and u_(tlb, "mov", "esi, dword ptr [esi + 8]") == S3["next_read"]
        and u_(tlb, "jg", hx(0x6F7B8822)) == S3["loop_back"], "B task_lookup＝链环 {+0xc 匹配→+8 next→jg 回边}")
    ue = ops(tlb, "call", hx(0x6F158460))
    chk(len(ue) == 2 and ue[0] == S3["empty_unlock"] and ue[1] == S3["lock_exit"],
        "B task_lookup＝lock_exit 恰 2 站（空表支＋命中支）")
    chk(u_(tlb, "cmp", "dword ptr [esi + 0x10], edi") == S3["match_gate"] and u_(tlb, "call", hx(0x6F7BBE70)) == S3["unhash"]
        and u_(tlb, "call", "dword ptr [edx]") == S3["vt0_call"],
        "B task_lookup＝命中支 [esi+0x10]==0 门→0x6f7bbe70 注销→lock_exit（上条恰 2 站）→vt[0](this, node) 回调→返 1")
    chk(S3["callers"] == [{"site": 0x6F7ABE44, "host": 0x6F7ABD5C}, {"site": 0x6F7B83AF, "host": 0x6F7B8390}]
        and len(census8(0xE8, 0x6F7B87E0)) == 2, "B task_lookup caller E8 恰 2 站宿主 {0x6f7abd5c·owner_pre}")
    emit("[PASS] B.②0x6f7b8390 owner_pre own-body＝%dB/%d 条 ret_cc8 sha %s＝0x3e4 锁域保护分态清理体（enter 0x6f1577e0→[esi+0x418] 非零支 task_lookup(全局租约 ctx 0x6fbef820)＋清零→[esi+0x3fc] 状态码分态门 {==0→0x630 域门支·2≤v≤4→0x6f7b72f0 六参·5≤v≤8→0x6f7b78e0(0xc,0)·v==0xb→0x6f7b73b0(0xc)·余→直落 0x6f7b73e0/0x6f7b0310}→[esi+0x414] 对象 0x6f1645b0/0x6f1645f0 对＋清零→锁 exit 0x6f158440→xor eax,eax 返 0）＋0x6f7b87e0 task_lookup own-body＝%dB/%d 条 ret_cc7 rets[96,150] sha %s＝**全局租约 ctx 0x6fbef820 任务链走查体**（入口 0x6f152ac0 InterlockedDecrement 自实现原子门·非零即 busy 返 0→esi=ctx+4〔=0x6fbef824＝R243 既档三槽首〕→lock_enter(esi+0x20·索引 1)→[esi+0x34] 链头→链环 {[esi+0xc]==ebx 匹配·esi=[esi+0x8] next·jg 回边}→空表支 lock_exit 返 0→命中支 [esi+0x10]==0 门→0x6f7bbe70 注销（唯一 E8 caller）→lock_exit→**vt[0](this, node) 虚回调**→返 1）＝两体 caller 全解 {owner_pre 恰 2 站 {0x6f7adf5d∈0x6f7adef0 栈属主·0x6f7abddc∈0x6f7abd5c 269B}·task_lookup 恰 2 站 {0x6f7abe44∈0x6f7abd5c 同宿主·0x6f7b83af∈owner_pre}}＝0x6f7abd5c＝两体共同上游宿主"
         % (opb["size"], opb["insns"], PIN["bodies"]["owner_pre"]["sha"][:16],
            tlb["size"], tlb["insns"], PIN["bodies"]["task_lookup"]["sha"][:16]))

    # ================= C ③lock 二层＋subobj ctor＋锁域辅助面 =================
    S4 = PIN["st_enter_l2"]
    enb = check_body("lock_enter_L2", PIN["bodies"]["lock_enter_L2"])
    chk(u_(enb, "je", hx(0x6F15861D)) == S4["edx0_je"] and u_(enb, "jmp", hx(0x6F1584E0)) == S4["edx0_fwd"],
        "C enter_L2＝edx==0 支尾跳 0x6f1584e0")
    chk(u_(enb, "call", hx(0x6F157A20)) == S4["cas_call"] and u_(enb, "and", "edx, 0xffe00000") == S4["mask"]
        and u_(enb, "jne", hx(0x6F158664)) == S4["slow_je"], "C enter_L2＝CAS(0x6f157a20)＋0xffe00000 掩码门")
    chk(u_(enb, "call", hx(0x6F1584E0)) == S4["inner_call"] and len(S4["inc_calls"]) == 2,
        "C enter_L2＝快路径 0x6f1584e0 递归进锁＋0x6f152c10 lock xadd 计数恰 2 站（快路径＋慢路径成功后）")
    chk(len(S4["tbl_pushes"]) == 2 and u_(enb, "call", "*[0x6f94e158]*") == S4["setev_call"],
        "C enter_L2＝[ebx>>21][0x6fbdbc2c] 事件表 push 恰 2 站（快 SetEvent＋慢 Wait）＋SetEvent 站")
    chk(u_(enb, "shr", "ebx, 0x15") == S4["slow_shift"] and u_(enb, "push", "0xea60") == S4["timeout"]
        and u_(enb, "call", "*[0x6f94e260]*") == S4["wait_call"] and u_(enb, "call", "*[0x6f94e264]*") == S4["tid_call"],
        "C enter_L2＝慢路径 WaitForSingleObject(60000ms)＋GetCurrentThreadId")
    chk(u_(enb, "call", hx(0x6F157680)) == S4["fwd_pair"][0] and u_(enb, "call", hx(0x6F157690)) == S4["fwd_pair"][1]
        and u_(enb, "call", hx(0x6F155800)) == S4["nop_pad_call"]
        and u_(enb, "mov", "esi, dword ptr [0x6fb684cc]") == S4["retry_cnt"],
        "C enter_L2＝自旋垫 0x6f155800（nop 占位形）＋重试计数 [0x6fb684cc]＋成功后 0x6f157680/0x6f157690 转发对（尾跳全局 CS Leave 桩 0x6f1581a0/0x6f1581b0·重初始化 0x6f157f20）")
    chk(S4["callers"] == [{"site": 0x6F157846, "host": 0x6F157840}] and PIN["census"]["enter_l2_e8"] == 1,
        "C enter_L2 caller＝lock_enter 壳唯一站")

    S5 = PIN["st_exit_l2"]
    exb = check_body("lock_exit_L2", PIN["bodies"]["lock_exit_L2"])
    chk(u_(exb, "je", hx(0x6F1586DD)) == S5["edx0_je"] and n_(exb, "jmp", hx(0x6F1585B0)) == 2,
        "C exit_L2＝edx==0 支尾跳＋失败支 jmp 0x6f1585b0 双站")
    chk(u_(exb, "mov", "eax, dword ptr [esi + 8]") == S5["cnt_read"] and u_(exb, "and", "eax, 0xffe00000") == S5["mask"]
        and u_(exb, "inc", "eax") == S5["inc"] and u_(exb, "call", hx(0x6F157B00)) == S5["cas_call"],
        "C exit_L2＝[esi+8] 读→掩码高位→inc→CAS 0x6f157b00")
    chk(u_(exb, "je", hx(0x6F158702)) == S5["ok_je"], "C exit_L2＝成功 ret/失败 jmp 双支")
    chk(S5["callers"] == [{"site": 0x6F158466, "host": 0x6F158460}, {"site": 0x6F158799, "host": 0x6F158784}]
        and PIN["census"]["exit_l2_e8"] == 2, "C exit_L2 caller 恰 2 站 {lock_exit 壳·0x6f158784 32B 小体}")

    S6 = PIN["st_subobj"]
    scb = check_body("subobj_ctor", PIN["bodies"]["subobj_ctor"])
    chk(u_(scb, "mov", "dword ptr [esi], 0") == S6["zero1"] and u_(scb, "mov", "dword ptr [esi + 4], 0") == S6["zero2"],
        "C subobj ctor＝双清 [esi]/[esi+4]")
    chk(u_(scb, "call", hx(0x6F157F20)) == S6["init_call"] and len(ops(scb, "mov", "eax, dword ptr [0x6fbe2094]")) == 2
        and u_(scb, "mov", "dword ptr [0x6fbe2094], esi") == S6["head_write"],
        "C subobj ctor＝0x6f157f20 表初始化调用＋全局链头 0x6fbe2094 读×2/写×1（单链头插三站）")
    chk(u_(scb, "jmp", hx(0x6F1581B0)) == S6["tail_jmp"], "C subobj ctor＝尾跳 0x6f1581b0 全局 CS Leave 桩")
    chk(S6["caller"] == [{"site": 0x6F15702B, "host": 0x6F157020}] and PIN["census"]["subobj_e8"] == 1,
        "C subobj ctor caller＝组合 ctor 0x6f157020 唯一站")

    aux_expect = ["lock_enter_shell", "lock_exit_shell", "enter_cs_wrap", "exit_cs_wrap", "cas_a70_11b", "dec_ac0",
                  "xchg_af0", "inc_2c10", "nop_pad_5800", "cs_leave_1a0", "cs_leave_1b0", "tab_init_f20", "fwd_4e0",
                  "fwd_5b0", "fwd_680", "fwd_690", "chkstk_12b0", "atomic_slow_a20", "atomic_slow_b00",
                  "slow_980_host", "owner2_host", "exit_l2_host2", "flush_host_9d50", "be_45b0", "be_45f0"]
    for tag in aux_expect:
        shape_of(tag, PIN["aux"][tag])
    chk(PIN["aux"]["lock_enter_shell"]["size"] == PIN["aux"]["lock_exit_shell"]["size"]
        and PIN["aux"]["enter_cs_wrap"]["size"] == PIN["aux"]["exit_cs_wrap"]["size"]
        and PIN["aux"]["cs_leave_1a0"]["size"] == PIN["aux"]["cs_leave_1b0"]["size"]
        and PIN["aux"]["fwd_680"]["size"] == PIN["aux"]["fwd_690"]["size"],
        "C 锁域成对体同形（索引壳对·CS 包装对·全局 CS Leave 桩对·转发对）")
    C = PIN["census"]
    chk(C["lock_enter_e8"] == 252 and C["lock_exit_e8"] == 414, "C census 索引锁壳 E8 {enter 252·exit 414＝R243 对合}")
    chk(C["enter_cs_e8"] == 321 and C["exit_cs_e8"] == 377, "C census CS 包装壳 E8 {Enter 321·Leave 377}")
    emit("[PASS] C.③lock 二层全 SEQ＋子对象 ctor own-body＝lock_enter_L2 0x6f158610（%dB/%d 条 hit_cc sha %s）＝**索引锁二层进入体**（edx==0 支尾跳 0x6f1584e0 转发体→CAS 0x6f157a20 自实现原子链→0xffe00000 高位掩码门（高位形=慢路径·普通值=快路径 0x6f1584e0 内层＋0x6f152c10 xadd 计数）→快路径 ebx==0 空锁即得·否则 shr 0x15→[ebx*4+0x6fbdbc2c] 事件表→SetEvent 唤醒→慢路径自旋垫 0x6f155800〔41×nop＝SpinCount 0 热补丁占位〕＋重试计数 [0x6fb684cc]→耗尽 WaitForSingleObject([表]·0xea60=60000ms)→成功 GetCurrentThreadId＋0x6f152c10＋0x6f157680/0x6f157690 转发对〔重初始化 0x6f157f20 256 项×0x14B 锁表＋表尾就绪旗 0x6fbe3498〕→0x6f1581a0 全局 CS(0x6fbe0c50) Leave 桩）＝caller＝lock_enter 壳 0x6f157840 唯一 E8 站＋lock_exit_L2 0x6f1586d0（%dB/%d 条 ret_cc12 sha %s）＝**索引锁二层退出体**（edx==0 支尾跳 0x6f1585b0 置旗转发体→[esi+8] 读→0xffe00000 掩码→inc→CAS 0x6f157b00→成功 pop esi ret·失败 jmp 0x6f1585b0）＝caller 恰 2 站 {lock_exit 壳·0x6f158784 32B 小体}＝0x6f1574a0 子对象 ctor own-body＝%dB/%d 条 jmp_tail_cc11 sha %s＝[esi]/[esi+4] 双清→0x6f157f20 表初始化→全局链头 0x6fbe2094 单链头插三站→尾跳 0x6f1581b0 全局 CS(0x6fbe2078) Leave 桩＝caller＝组合 ctor 0x6f157020 唯一站＝**锁域辅助面全形状登记 25 体** {四壳 15B/15B/8B/8B·CAS 族 0x6f157a20 106B/0x6f157b00 102B·原子三形 11B/6B/11B·nop 垫 41B·全局 CS Leave 桩对 13B×2·表初始化 76B·转发体 0x6f1584e0 185B/0x6f1585b0 30B·转发对 0x6f157680/0x6f157690 15B×2·__chkstk 43B·慢原子 0x6f157a20/0x6f157b00·宿主体 0x6f7ae980 1602B/0x6f7abd5c 269B/0x6f158784 32B/0x6f7b9d50 291B·0x6f1645b0/45f0 17B×2}＝census {索引壳 enter 252/exit 414＝R243 对合·CS 包装壳 Enter 321/Leave 377·enter_L2 E8 恰 1·exit_L2 恰 2·subobj 恰 1}"
         % (enb["size"], enb["insns"], PIN["bodies"]["lock_enter_L2"]["sha"][:16],
            exb["size"], exb["insns"], PIN["bodies"]["lock_exit_L2"]["sha"][:16],
            scb["size"], scb["insns"], PIN["bodies"]["subobj_ctor"]["sha"][:16]))

    # ================= D ④elem_dtor 复读互证 =================
    S7 = PIN["st_elem_dtor"]
    edb = check_body("elem_dtor", PIN["bodies"]["elem_dtor"])
    chk(u_(edb, "call", hx(0x6F7BC440)) == S7["flush_call"], "D elem_dtor＝私有冲刷原语 0x6f7bc440 站（R240 对合）")
    chk(u_(edb, "mov", "edx, dword ptr [esi + 4]") == S7["node_read"] and u_(edb, "mov", "ecx, dword ptr [esi + 8]") == S7["cnt_read"]
        and u_(edb, "jg", hx(0x6F7A75AA)) == S7["jg_arm"] and u_(edb, "not", "ecx") == S7["not"],
        "D elem_dtor＝+4 节点/+8 计数读＋jg 挂起支＋not 取反惯式")
    chk(u_(edb, "mov", "dword ptr [ecx], edx") == S7["put"] and u_(edb, "mov", "dword ptr [ecx + 4], eax") == S7["cnt_write"]
        and len(ops(edb, "mov", "*[esi + 4], 0*")) == 1 and len(ops(edb, "mov", "*[esi + 8], 0*")) == 1,
        "D elem_dtor＝自由位入位＋计数回写＋双清")
    chk(S7["e9_sites"] == [0x6F938623] and S7["e8_sites_n"] == 0, "D elem_dtor census＝E9 恰 1 站 0x6f938623＋E8 全零")
    emit("[PASS] D.④0x6f7a7590 元素析构体＝**R240 注记十二①既档 own-body 本窗复读互证**＝%dB/%d 条 ret_cc3 sha %s（与 R240 十回调全族 61B/22 ret_cc3 对合·逐体 sha 全异族表既档）＝体形 {push esi→call 私有冲刷原语 0x6f7bc440〔R240 十回调↔十冲刷一一映射表 0x6f7a7590→0x6f7bc440 对合〕→esi+4 节点/esi+8 计数→je 空退→计数 ≤0 取反 not ecx 惯式→对齐自由位 lea/sub/add 入位→[ecx+4] 计数回写→esi+4/esi+8 双清→pop esi ret}＝census E9 恰 1 站 0x6f938623（0x6f7adef0 栈属主 unwind funclet 尾跳站·R243 既档）＋E8 全零＝**沿留④登记勘正候选成立：0x6f7a7590 own-body 已于 R240 在档（注记十二①八回调 own-body 全表·SHA 全钉），R243 沿留④『FUN_6f7a7590 元素析构体 own-body（租约域窗）』系登记错误（funclet 尾跳靶误判为未钉空洞）·本刀复读互证零新证据面·引用即闭·R243 节原文不回改**"
         % (edb["size"], edb["insns"], PIN["bodies"]["elem_dtor"]["sha"][:16]))

    # ================= E ⑧drain 裁定 =================
    S8 = PIN["st_drain"]
    drb = check_body("drain", PIN["bodies"]["drain"])
    hc = ops(drb, "cmp", "dword ptr [esi + 0xc], 0")
    chk(len(hc) == 2 and hc[0] == S8["head_gate_cmp"] and u_(drb, "je", hx(0x6F04D12E)) == S8["head_gate_je"],
        "E drain＝cmp [esi+0xc],0 恰 2 站（环头门＋回边判）＋环头 je 退出")
    chk(u_(drb, "mov", "edi, 0x7f") == S8["flavor_def"] and u_(drb, "mov", "ebx, 0x6f952d74") == S8["tag_def"]
        and len(ops(drb, "cmovne")) == 2, "E drain＝缺省 tag/flavor 双站＋cmovne 双支")
    chk(u_(drb, "mov", "ecx, dword ptr [esi + 0xc]") == S8["loop_head_read"] and u_(drb, "mov", "eax, dword ptr [ecx]") == S8["next_read"]
        and u_(drb, "mov", "dword ptr [esi + 0xc], eax") == S8["unlink"] and u_(drb, "call", hx(0x6F1205CE)) == S8["free_call"]
        and u_(drb, "jne", hx(0x6F04D114)) == S8["loop_back"], "E drain＝环体四站 {头读→[ecx] next→摘链→free→jne 回边}")
    chk(len(ops(drb, "call")) == 1 and 0x14 <= S8["free_call"] < 0x36, "E drain＝全体唯一 call＝Storm!#403 thunk（环内恰 1 call）")
    chk(S8["free_iat"] == "Storm.dll!#403" and u_(drb, "mov", "dword ptr [esi + 0x10], 0") == S8["tail_clears"][0]
        and u_(drb, "mov", "dword ptr [esi + 8], 0") == S8["tail_clears"][1], "E drain＝尾双清 {+0x10 自由链头·+8 计数}")
    emit("[PASS] E.⑧R241 注记十三③ pool_drain 叙述勘正候选裁定＝drain 0x6f04d0f0 own-body 本窗独立复读＝%dB/%d 条 ret_cc15 sha %s＝环结构机读 {环头 cmp [esi+0xc],0/je 退出→环体 mov ecx,[esi+0xc] **迭代变量=块链头**→mov eax,[ecx] 取块首 next→push 0/flavor/tag/块→**mov [esi+0xc],eax 先摘链**→call 0x6f1205ce（thunk→IAT 0x6f94e5c8 Storm!#403）→cmp/jne 回边→环外尾 [+0x10]/[+8] 双清}＝**环内恰 1 call·零内层节点环·零逐节点 delete**＝缺省 tag 0x6f952d74 \"CDataAllocator.cpp\"＋flavor 0x7f＋cmovne 双支＝**裁定：R241 注记十三③『ctx 挂起链清扫环＋Ordinal_403（0x6f1205ce）逐节点 delete＋ctx+8/+0x10 清零』叙述不成立——+0xc 域是 CDataAllocator.cpp 具名池分配块链（alloc 0x6f04d150 块链头插域）非『挂起链』，Storm!#403 释放对象是块（每块恰一次）非节点，节点随块整体消亡·正确读法＝『ctx+0xc 块链逐块 Storm!#403 free·先摘链后 free·环内恰 1 call』＝与 R243 注记十四机读及 e0223.md:604『逐块摘链』既档一致＝勘正候选成立·R241 历史节原文不回改·本裁定笔落 e0291 取证注记十五**"
         % (drb["size"], drb["insns"], PIN["bodies"]["drain"]["sha"][:16]))

    total = FAILS[0] + FAILS[1]
    if FAILS[0] == 0:
        emit("[SELF-CHECK ALL PASS] %d/%d" % (FAILS[1], total))
    else:
        emit("[SELF-CHECK FAILURES] %d/%d" % (FAILS[0], total))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    run()
    txt = NL.join(LINES) + NL
    if a.write:
        io.open(SUMMARY_REL, "w", encoding="utf-8", newline="\n").write(txt)
        print("summary written:", SUMMARY_REL, len(txt.encode("utf-8")), "bytes")
    if a.check:
        old = io.open(SUMMARY_REL, encoding="utf-8").read()
        h_new = hashlib.sha256(txt.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(old.encode("utf-8")).hexdigest()
        print("check:", "SAME" if h_new == h_old else "MISMATCH", h_new[:16])
        if h_new != h_old:
            sys.exit(1)
    if not (a.write or a.check):
        print(txt)
    if FAILS[0]:
        sys.exit(2)


if __name__ == "__main__":
    main()
