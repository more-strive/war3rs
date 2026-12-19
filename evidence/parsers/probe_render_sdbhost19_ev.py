# -*- coding: utf-8 -*-
# R219 探针（RENDER-SDBHOST13-EV·第 219 轮＝R218 沿留①⑥闭合＋宽带真界全账·零桥 capstone＋PE 直读）：
# R1=宽带 [0x6f017800,0x6f017d00) 真界全账 35 函数（cc 分块 36＝35 入口＋1 指令内 cc 字面量伪块）＋动态 init 表成员 idx；
# R2=R219 登记桩 15 件 own-body SEQ 全元组＋四通道 census；R3=登记析构体 7 件 own-body＋push 站↔析构体 dw 恰 1 对合；
# R4=浮点初始化器 12 件值表（R218 五件复钉＋R219 七件）；R5=四字符 writer 三联（'alev'／'glvl'／'dvar'）；
# R6=余力⑥两件 own-body（CModelCinematic slot27／双槽释放体＋EH unwind funclet→FuncInfo→SEH handler→属主链）；
# R7=既档邻件 8 件 extent 复钉（引用即闭·不重录 SEQ）。
# 期望值＝侦察读数直拷（recon19g.py → recon_out19g.json·builder bp19.py 机械注入·零手抄）。
# 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
import hashlib
import os
import struct
import sys
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline=chr(10))

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost19-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
NL = chr(10)
CC = bytes.fromhex("cc")
ALO, AHI = 0x6F001000, 0x70000000


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    line = ("[PASS] " if cond else "[FAIL] ") + name
    if detail:
        line = line + "  " + detail
    emit(line)


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def u32(va):
    return struct.unpack("<I", rb(va, 4))[0]


def s32(v):
    return v - (1 << 32) if v >= (1 << 31) else v


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=12000):
    seq = []
    va = start
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob"
        if b[0] == 0xCC:
            return seq, va, "hit_cc"
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode"
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            ok = True
            for (a, hx_, mn, ops) in seq:
                if mn in JCC and ops.startswith("0x"):
                    t = int(ops, 16)
                    if not (start <= t < nxt):
                        if not (mn == "jmp" and a + ins.size == nxt):
                            ok = False
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc
                if external and ok:
                    return seq, nxt, "jmp_tail_seamless"
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc
            nb3 = rb(nxt, 3) or b""
            if ok and nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue"
            va = nxt
            continue
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long"


def body_facts(start):
    seq, iend, kind = walk(start)
    body = rb(start, iend - start)
    pre = 0
    while rb(start - pre - 1, 1) == bytes([0xCC]) and pre < 0x100:
        pre += 1
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind, "seq": seq,
            "body_sha": hashlib.sha256(body).hexdigest(), "pre_cc": pre}


def blocks(lo, hi):
    out = []
    i = lo
    while i < hi:
        if rb(i, 1) == bytes([0xCC]):
            i += 1
            continue
        j = i
        while j < hi and rb(j, 1) != bytes([0xCC]):
            j += 1
        va = i
        cnt = 0
        last = ""
        ok = True
        while va < j:
            try:
                ins = next(md.disasm(rb(va, min(16, j - va + 8)), va))
            except StopIteration:
                ok = False
                break
            if va + ins.size > j:
                ok = False
                break
            cnt += 1
            last = ins.mnemonic + (" " + ins.op_str if ins.op_str else "")
            va += ins.size
        out.append((i, j, cnt, last, bool(ok and va == j)))
        i = j
    return out


def sites(seq):
    calls, pushes, jmps, imms = [], [], [], []
    for a, h, mn, op in seq:
        if mn == "call":
            if op.startswith("0x") and len(h) == 10 and h.startswith("e8"):
                calls.append([a, int(op, 16)])
            else:
                calls.append([a, op])
        elif mn == "push":
            if (len(h) == 10 and h.startswith("68")) or (len(h) == 4 and h.startswith("6a")):
                pushes.append([a, op])
        elif mn == "jmp" and op.startswith("0x"):
            jmps.append([a, int(op, 16), h])
        elif mn == "mov" and "," in op and op.split(",")[1].strip().startswith("0x") and len(h) == 10 and h[:2] in ("b8", "b9", "ba", "bb", "bc", "bd", "be", "bf"):
            imms.append([a, op.split(",")[0].strip(), int(op.split(",")[1].strip(), 16)])
    return calls, pushes, jmps, imms


# ---- 单遍 census 索引（E8／E9／jcc rel32＝0F 8x rel32）＋dword 全节查找 ----
IDX8, IDX9, IDXJ = {}, {}, {}
for _name, _va0, _vsize, _roff, _rsize in secs:
    _blob = data[_roff:_roff + _rsize]
    _n = len(_blob)
    for _op, _idx in ((0xE8, IDX8), (0xE9, IDX9)):
        _i = _blob.find(bytes([_op]))
        while _i >= 0:
            if _i <= _n - 5:
                _idx.setdefault(_va0 + _i + 5 + struct.unpack_from("<i", _blob, _i + 1)[0], []).append(_va0 + _i)
            _i = _blob.find(bytes([_op]), _i + 1)
    _i = _blob.find(b"\x0f")
    while _i >= 0:
        if _i <= _n - 6 and 0x80 <= _blob[_i + 1] <= 0x8F:
            IDXJ.setdefault(_va0 + _i + 6 + struct.unpack_from("<i", _blob, _i + 2)[0], []).append(_va0 + _i)
        _i = _blob.find(b"\x0f", _i + 1)


def dwfind(target):
    tb = struct.pack("<I", target)
    out = []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        i = blob.find(tb)
        while i >= 0:
            if i <= len(blob) - 5:
                out.append(va0 + i)
            i = blob.find(tb, i + 1)
    return sorted(out)


def census(t):
    return sorted(IDX8.get(t, [])), sorted(IDX9.get(t, [])), dwfind(t)


def jcensus(t):
    return sorted(IDXJ.get(t, []))


def facts(start, seq=True):
    f = body_facts(start)
    seq_ = f.pop("seq")
    f["seq"] = [[hx(a), h, m, o] for a, h, m, o in seq_]
    e8, e9, d = census(start)
    f["jcc"] = [hx(v) for v in jcensus(start)]
    f["e8"], f["e9"], f["dw"] = [hx(v) for v in e8], [hx(v) for v in e9], [hx(v) for v in d]
    calls, pushes, jmps, imms = sites(seq_)
    f["calls"] = [[hx(a), (hx(b) if isinstance(b, int) else b)] for a, b in calls]
    f["pushes"] = [[hx(a), v] for a, v in pushes]
    f["jmps"] = [[hx(a), hx(b)] for a, b, c in jmps]
    f["movimm"] = [[hx(a), r, hx(v)] for a, r, v in imms]
    if not seq:
        f.pop("seq")
    f["start"] = hx(f["start"])
    f["iend"] = hx(f["iend"])
    f["next16"] = rb(int(f["iend"], 16), 16).hex()
    return f


def sl(lst):
    return "[" + ", ".join(lst) + "]"


def cstr(va, cap=128):
    b = rb(va, cap)
    k = b.find(bytes([0]))
    return (b[:k] if k >= 0 else b).decode("ascii", "replace")


def vt_of(slot):
    for k in range(0, 96):
        b = slot - 4 * k
        col = u32(b - 4)
        if va2off(secs, col) is None or u32(col) not in (0, 1):
            continue
        td = u32(col + 12)
        if va2off(secs, td) is None:
            continue
        nm = rb(td + 8, 200).split(bytes([0]))[0].decode("ascii", "replace")
        if nm.startswith(".?A"):
            return {"slot": hx(slot), "base": hx(b), "idx": k, "col": hx(col), "sig": u32(col), "off": u32(col + 4), "name": nm}
    return {"slot": hx(slot), "base": None, "idx": -1, "col": None, "sig": None, "off": None, "name": None}


def lin_cover(start, site, cap=40000):
    """自 start 线性解码至含 site 的指令＝返回 (a,h,mn,op)；途中遇指令起点 cc／解码失败／越过 site 即 None。"""
    va = start
    for _ in range(cap):
        if va > site:
            return None
        b = rb(va, 16)
        if len(b) < 16 or b[0] == 0xCC:
            return None
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return None
        if ins.address <= site < ins.address + ins.size:
            return (ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str)
        va += ins.size
    return None


def host_of3(site):
    """caller 站宿主＝站前最近的 ≥3 连续 cc 垫之后的起点 H，且自 H 线性解码可达该站。"""
    p = site - 3
    while p > site - 0x4000:
        if rb(p, 3) == b"\xcc\xcc\xcc" and rb(p + 3, 1) != CC:
            st = p + 3
            r = lin_cover(st, site)
            if r is not None:
                f = body_facts(st)
                return (st, r, f["iend"], f["size"], f["count"], f["pre_cc"])
        p -= 1
    return None


def mask43(start):
    """四字符 writer 归一＝imm32／两字节立即数／目标 disp32 清零。"""
    f = body_facts(start)
    b = bytearray(rb(start, f["size"]))
    for a, h, mn, op in f["seq"]:
        off = a - start
        if len(h) == 10 and h[:2] == "a3":
            for k in range(off + 1, off + 5):
                b[k] = 0
        elif len(h) == 20 and h[:2] == "c7":
            for k in range(off + 6, off + 10):
                b[k] = 0
        elif len(h) == 14 and h[:2] == "c7":
            for k in range(off + 3, off + 7):
                b[k] = 0
        elif len(h) == 8 and h[:2] == "c6":
            b[off + 3] = 0
    return bytes(b).hex()


ROT_SEQ = ["push", "mov", "push"] + ["mov"] * 10 + ["pop", "ret"]


def rotate43(start):
    """四字符 writer 字节级小执行（指令序先断言）＝(写入 dword, 目标槽, imm32, 内存形四字符)。"""
    seq = body_facts(start)["seq"]
    assert [x[2] for x in seq] == ROT_SEQ, "ROT-SEQ"
    mem = bytearray(4)
    imm = tgt = al = cl = eax = None
    for a, h, mn, op in seq:
        if mn == "mov" and op.startswith("dword ptr [ebp - 4], 0x") and len(h) == 14:
            imm = int(op.split(", ")[1], 16)
            mem = bytearray(struct.pack("<I", imm))
        elif mn == "mov" and op == "al, byte ptr [ebp - 2]":
            al = mem[2]
        elif mn == "mov" and op == "cl, byte ptr [ebp - 3]":
            cl = mem[1]
        elif mn == "mov" and op.startswith("byte ptr [ebp - ") and ", 0x" in op and len(h) == 8:
            mem[-int(op.split("ebp - ")[1].split("]")[0])] = int(op.split(", ")[1], 16)
        elif mn == "mov" and op == "byte ptr [ebp - 3], al":
            mem[1] = al
        elif mn == "mov" and op == "byte ptr [ebp - 2], cl":
            mem[2] = cl
        elif mn == "mov" and op == "eax, dword ptr [ebp - 4]":
            eax = struct.unpack("<I", bytes(mem))[0]
        elif mn == "mov" and op.startswith("dword ptr [0x") and op.endswith("], eax"):
            tgt = int(op[op.index("[") + 1:op.index("]")], 16)
    assert None not in (eax, tgt, imm), "ROT-INCOMPLETE"
    return eax, tgt, imm, bytes(mem).decode("ascii")


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def next_f32(b, d):
    return struct.unpack("<f", struct.pack("<I", (b + d) & 0xFFFFFFFF))[0]


def div_f32_exact(a, b):
    """float32 单次舍入的正确商（Fraction 精确值＋三候选取最近·平手取偶）。"""
    q = Fraction(a) / Fraction(b)
    base = bits(f32(a / b))
    best = None
    for d in (-1, 0, 1):
        c = next_f32(base, d)
        cb = bits(c)
        key = (abs(Fraction(c) - q), cb & 1)
        if best is None or key < best[0]:
            best = (key, c)
    return best[1]


def dis_dump(f, tag, expect=None):
    seq = f["seq"]
    emit("  " + tag + " SEQ〔" + str(len(seq)) + " 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit("  " + a + "  " + h.ljust(20) + " " + mn + " " + op)
    if expect is not None:
        check(tag + ".count", len(seq) == expect, str(len(seq)) + " 条（期望 " + str(expect) + "）")
    return seq



# ---- 期望值＝侦察读数直拷（builder bp19.py 机械注入·零手抄）----
EXP = {'sha': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a', 'wide_raw': [['0x6f017800', '0x6f017823', 35, 11, 'mov eax, dword ptr [ebp - 4]', False, 'cc'], ['0x6f017824', '0x6f01782b', 7, 2, 'ret', True, 'cc'], ['0x6f017830', '0x6f01785b', 43, 15, 'ret', True, 'cc'], ['0x6f017860', '0x6f0179f4', 404, 105, 'ret', True, 'cc'], ['0x6f017a00', '0x6f017a2b', 43, 15, 'ret', True, 'cc'], ['0x6f017a30', '0x6f017a3c', 12, 4, 'ret', True, 'cc'], ['0x6f017a40', '0x6f017a4c', 12, 4, 'ret', True, 'cc'], ['0x6f017a50', '0x6f017a5a', 10, 2, 'jmp 0x6f0e44a0', True, 'cc'], ['0x6f017a60', '0x6f017a84', 36, 10, 'ret', True, 'cc'], ['0x6f017a90', '0x6f017a9c', 12, 4, 'ret', True, 'cc'], ['0x6f017aa0', '0x6f017aac', 12, 4, 'ret', True, 'cc'], ['0x6f017ab0', '0x6f017ad4', 36, 10, 'ret', True, 'cc'], ['0x6f017ae0', '0x6f017af6', 22, 6, 'ret', True, 'cc'], ['0x6f017b00', '0x6f017b0c', 12, 4, 'ret', True, 'cc'], ['0x6f017b10', '0x6f017b26', 22, 6, 'ret', True, 'cc'], ['0x6f017b30', '0x6f017b4d', 29, 8, 'ret', True, 'cc'], ['0x6f017b50', '0x6f017b6d', 29, 8, 'ret', True, 'cc'], ['0x6f017b70', '0x6f017b8d', 29, 8, 'ret', True, 'cc'], ['0x6f017b90', '0x6f017b9f', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017ba0', '0x6f017baf', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017bb0', '0x6f017bc9', 25, 4, 'ret', True, 'cc'], ['0x6f017bd0', '0x6f017bdf', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017be0', '0x6f017bef', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017bf0', '0x6f017c09', 25, 4, 'ret', True, 'cc'], ['0x6f017c10', '0x6f017c29', 25, 4, 'ret', True, 'cc'], ['0x6f017c30', '0x6f017c49', 25, 4, 'ret', True, 'cc'], ['0x6f017c50', '0x6f017c5f', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017c60', '0x6f017c6f', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017c70', '0x6f017c7f', 15, 3, 'jmp 0x6f053b90', True, 'cc'], ['0x6f017c80', '0x6f017c99', 25, 4, 'ret', True, 'cc'], ['0x6f017ca0', '0x6f017cac', 12, 4, 'ret', True, 'cc'], ['0x6f017cb0', '0x6f017cbc', 12, 4, 'ret', True, 'cc'], ['0x6f017cc0', '0x6f017ccc', 12, 4, 'ret', True, 'cc'], ['0x6f017cd0', '0x6f017cdc', 12, 4, 'ret', True, 'cc'], ['0x6f017ce0', '0x6f017cec', 12, 4, 'ret', True, 'cc'], ['0x6f017cf0', '0x6f017cfc', 12, 4, 'ret', True, 'cc']], 'wide_entries': [['0x6f017800', '0x6f01782b', 43, 15, 'ret_cc5', 7, 'cf74fc7fe65813a991768310f96920b81c52a32bf75bf7fc4f04d80471fae581', False, '0x6f017823'], ['0x6f017830', '0x6f01785b', 43, 15, 'ret_cc5', 5, '3a4c89afc8563182cb6072a6c2d1ca114d88fc418f32a43eebd610d9702e8be5', True, '0x6f01785b'], ['0x6f017860', '0x6f0179f4', 404, 105, 'ret_cc12', 5, 'f728065aefbdf6fd856ca869205f050b1becb799cbf89ab714aefd79a37e37f9', True, '0x6f0179f4'], ['0x6f017a00', '0x6f017a2b', 43, 15, 'ret_cc5', 12, 'a7c4b931940168a7ff3faf239da2c8f672e801ccfa19bdaaca5989bfe84fd915', True, '0x6f017a2b'], ['0x6f017a30', '0x6f017a3c', 12, 4, 'ret_cc4', 5, 'a167ea4f79dde601cb78c0a8216eaa2a949099d681e5db5f0b30373565e1bec2', True, '0x6f017a3c'], ['0x6f017a40', '0x6f017a4c', 12, 4, 'ret_cc4', 4, '6678a459ce9503fadcf1ff154bc98516f1c023b66613da7e3fb763e412dc7543', True, '0x6f017a4c'], ['0x6f017a50', '0x6f017a5a', 10, 2, 'jmp_tail_cc6', 4, '59f50c69a19e9ca0de3b98920ce58f1c2249d6fe162a51d3aeef0c3086994d0b', True, '0x6f017a5a'], ['0x6f017a60', '0x6f017a84', 36, 10, 'ret_cc12', 6, '892ebe5953772dc2fce1cbde717bb95dec5745c8aae986c4015fe2024db97df2', True, '0x6f017a84'], ['0x6f017a90', '0x6f017a9c', 12, 4, 'ret_cc4', 12, 'd0c947cc0d7c952a5086275df251bc9133a422e70211d5aa56512a7923395ec4', True, '0x6f017a9c'], ['0x6f017aa0', '0x6f017aac', 12, 4, 'ret_cc4', 4, '8042b7b7a6e0dcdbd295d5b53c5d078de6d5b1bf509e7e61cfefd8674846cc78', True, '0x6f017aac'], ['0x6f017ab0', '0x6f017ad4', 36, 10, 'ret_cc12', 4, '9daebd2acf6998a1089c127d27a5bbe27ac72659233cb24cef813fd0c08445d2', True, '0x6f017ad4'], ['0x6f017ae0', '0x6f017af6', 22, 6, 'ret_cc10', 12, '9807b858628af04db4d2f3496356df9b00c3be7f339cb2304f78c4da1ae6b5e1', True, '0x6f017af6'], ['0x6f017b00', '0x6f017b0c', 12, 4, 'ret_cc4', 10, 'a66176c0d60492a578a4d6409440e11ac04be561e35938823d233d7b27b83841', True, '0x6f017b0c'], ['0x6f017b10', '0x6f017b26', 22, 6, 'ret_cc10', 4, '7e0b3a916f11470c51ff68dd6c7589e374a64e601e9a162fdba2484e928840e5', True, '0x6f017b26'], ['0x6f017b30', '0x6f017b4d', 29, 8, 'ret_cc3', 10, '1acd3ae9b222c205d280ba1e4ee3a4d2365af648eef9c097e826598194ba5857', True, '0x6f017b4d'], ['0x6f017b50', '0x6f017b6d', 29, 8, 'ret_cc3', 3, '826b342c19f360c24f3862f4994839421f24c64e46a992a8f2b5c7d4a6d3a17f', True, '0x6f017b6d'], ['0x6f017b70', '0x6f017b8d', 29, 8, 'ret_cc3', 3, 'fbe846789175a5b137b8ceb9475b8d87bdc8885ecf06b77d00abccf117515c7a', True, '0x6f017b8d'], ['0x6f017b90', '0x6f017b9f', 15, 3, 'jmp_tail_cc1', 3, 'be6357c979154f8043072c1c20c6be8f85ef15c21cb40919e7b9b7fbf58facd6', True, '0x6f017b9f'], ['0x6f017ba0', '0x6f017baf', 15, 3, 'jmp_tail_cc1', 1, '7683addfcfb2b4b4073fab1dcb0a6161004eece74cd88b8a4cf30b129fa81991', True, '0x6f017baf'], ['0x6f017bb0', '0x6f017bc9', 25, 4, 'ret_cc7', 1, 'c55aecc6f697ce948f40ec049ed4e557e660bfe73a3f22fb19219ce03517f6fa', True, '0x6f017bc9'], ['0x6f017bd0', '0x6f017bdf', 15, 3, 'jmp_tail_cc1', 7, 'e384f231bedeac11d695d7f15af5df008df5346cc86c4be15ca56a8d6ec8c50c', True, '0x6f017bdf'], ['0x6f017be0', '0x6f017bef', 15, 3, 'jmp_tail_cc1', 1, 'd758b09068625e8c3a4ac8c2e8113b876f2b5221b00ebae194a0d55507b86ac9', True, '0x6f017bef'], ['0x6f017bf0', '0x6f017c09', 25, 4, 'ret_cc7', 1, '7eb5733c59421bbc89e8f5eea867b89abcf0fe8883c7a8d4b689368eead5c163', True, '0x6f017c09'], ['0x6f017c10', '0x6f017c29', 25, 4, 'ret_cc7', 7, 'e76d3191fba6e894ff84493e7123a2e90444d5a2e818b96a1df046f4e279db7f', True, '0x6f017c29'], ['0x6f017c30', '0x6f017c49', 25, 4, 'ret_cc7', 7, 'b27cb7bade7e9e1b8a98103db8622aa5d3d069e4d83851d6176ce3f0746eff11', True, '0x6f017c49'], ['0x6f017c50', '0x6f017c5f', 15, 3, 'jmp_tail_cc1', 7, '4fd805ef8426d99e6927f558be1e2e19a72b728dd16bf789e95a10cc86f0800b', True, '0x6f017c5f'], ['0x6f017c60', '0x6f017c6f', 15, 3, 'jmp_tail_cc1', 1, 'f35b2008befa6c9b56761c1fc8b764c41d3f8eea531dd8edafad9b502626315c', True, '0x6f017c6f'], ['0x6f017c70', '0x6f017c7f', 15, 3, 'jmp_tail_cc1', 1, '8b9d9bf56b73c6025e461b6f874c167e920e6c70182afb040469cda478947889', True, '0x6f017c7f'], ['0x6f017c80', '0x6f017c99', 25, 4, 'ret_cc7', 1, 'ba90dce9b1de37c510517d6c01971302d8d4844072c37ac59ad40e3a087c6967', True, '0x6f017c99'], ['0x6f017ca0', '0x6f017cac', 12, 4, 'ret_cc4', 7, '7527e182e81ea4af43721b35d1db447c3f9bdbbcd7e7737ea7d3f35329d42636', True, '0x6f017cac'], ['0x6f017cb0', '0x6f017cbc', 12, 4, 'ret_cc4', 4, 'ff9034c82e5dc1eea8b92c89c25fd5abaeb47e8a7a9d502cac570e3628562193', True, '0x6f017cbc'], ['0x6f017cc0', '0x6f017ccc', 12, 4, 'ret_cc4', 4, 'a1e8e20f1d7c42bd281bc5405db2cfcfee876758fe21d60434de930aa4718f8e', True, '0x6f017ccc'], ['0x6f017cd0', '0x6f017cdc', 12, 4, 'ret_cc4', 4, 'c8f825bf3173e7b1dbf2c0638b5198a1da974c4d1ecaf6e48c5bf5521644bdc6', True, '0x6f017cdc'], ['0x6f017ce0', '0x6f017cec', 12, 4, 'ret_cc4', 4, '215be1ca4406603c5d20e30cf243ce052fd0dad23de6e82db91200342dec0da2', True, '0x6f017cec'], ['0x6f017cf0', '0x6f017cfc', 12, 4, 'ret_cc4', 4, '1d429b235275eca0dd131d5c53730c699450431b10a86b636c89da9d0ddf0aab', True, '0x6f017cfc']], 'wide_pseudo': [['0x6f017824', '0x6f01782b', 7, 2, 'ret', True, '0x6f017800']], 'pseudo_cause': [{'pseudo': '0x6f017824', 'host': '0x6f017800', 'host_iend': '0x6f01782b', 'ins': ['0x6f017822', 'a3ccd3be6f', 'mov', 'dword ptr [0x6fbed3cc], eax']}], 'wide_class': [['0x6f017a60', 'R218'], ['0x6f017a90', 'R218'], ['0x6f017aa0', 'R218'], ['0x6f017ab0', 'R218'], ['0x6f017ae0', 'R218'], ['0x6f017b00', 'R218'], ['0x6f017b10', 'R218'], ['0x6f017b30', 'R218'], ['0x6f017b50', 'R218'], ['0x6f017b70', 'R218'], ['0x6f017b90', 'R218'], ['0x6f017ba0', 'R218'], ['0x6f017830', 'R219'], ['0x6f017a30', 'R219'], ['0x6f017bd0', 'R219'], ['0x6f017be0', 'R219'], ['0x6f017c30', 'R219'], ['0x6f017c50', 'R219'], ['0x6f017c60', 'R219'], ['0x6f017c70', 'R219'], ['0x6f017c80', 'R219'], ['0x6f017ca0', 'R219'], ['0x6f017cb0', 'R219'], ['0x6f017cc0', 'R219'], ['0x6f017cd0', 'R219'], ['0x6f017ce0', 'R219'], ['0x6f017cf0', 'R219'], ['0x6f017800', 'ARC'], ['0x6f017860', 'ARC'], ['0x6f017a00', 'ARC'], ['0x6f017a40', 'ARC'], ['0x6f017a50', 'ARC'], ['0x6f017bb0', 'ARC'], ['0x6f017bf0', 'ARC'], ['0x6f017c10', 'ARC']], 'inittab': {'lo': '0x6f94eb58', 'hi': '0x6f950a94', 'n': 1999, 'uniq': 1999}, 'wide_tab': [['0x6f017800', 1836, '0x6f950808', 1], ['0x6f017830', 1838, '0x6f950810', 1], ['0x6f017860', 1839, '0x6f950814', 1], ['0x6f017a00', 1837, '0x6f95080c', 1], ['0x6f017a30', 1842, '0x6f950820', 1], ['0x6f017a40', 1849, '0x6f95083c', 1], ['0x6f017a50', 1845, '0x6f95082c', 1], ['0x6f017a60', 1840, '0x6f950818', 1], ['0x6f017a90', 1848, '0x6f950838', 1], ['0x6f017aa0', 1841, '0x6f95081c', 1], ['0x6f017ab0', 1844, '0x6f950828', 1], ['0x6f017ae0', 1843, '0x6f950824', 1], ['0x6f017b00', 1846, '0x6f950830', 1], ['0x6f017b10', 1847, '0x6f950834', 1], ['0x6f017b30', -1, None, 0], ['0x6f017b50', -1, None, 0], ['0x6f017b70', -1, None, 0], ['0x6f017b90', 1854, '0x6f950850', 1], ['0x6f017ba0', 1855, '0x6f950854', 1], ['0x6f017bb0', 1853, '0x6f95084c', 1], ['0x6f017bd0', 1860, '0x6f950868', 1], ['0x6f017be0', 1859, '0x6f950864', 1], ['0x6f017bf0', 1851, '0x6f950844', 1], ['0x6f017c10', 1852, '0x6f950848', 1], ['0x6f017c30', 1865, '0x6f95087c', 1], ['0x6f017c50', 1856, '0x6f950858', 1], ['0x6f017c60', 1857, '0x6f95085c', 1], ['0x6f017c70', 1858, '0x6f950860', 1], ['0x6f017c80', 1850, '0x6f950840', 1], ['0x6f017ca0', 1863, '0x6f950874', 1], ['0x6f017cb0', 1864, '0x6f950878', 1], ['0x6f017cc0', 1862, '0x6f950870', 1], ['0x6f017cd0', 1866, '0x6f950880', 1], ['0x6f017ce0', 1867, '0x6f950884', 1], ['0x6f017cf0', 1868, '0x6f950888', 1]], 'band_idx': {'min': 1836, 'max': 1868, 'n': 32, 'gaps': [1861], 'nonband_in_range': [[1861, '0x6f017d60']]}, 'stubs': {'0x6f017830': {'start': '0x6f017830', 'iend': '0x6f01785b', 'size': 43, 'count': 15, 'kind': 'ret_cc5', 'body_sha': '3a4c89afc8563182cb6072a6c2d1ca114d88fc418f32a43eebd610d9702e8be5', 'pre_cc': 5, 'seq': [['0x6f017830', '55', 'push', 'ebp'], ['0x6f017831', '8bec', 'mov', 'ebp, esp'], ['0x6f017833', '51', 'push', 'ecx'], ['0x6f017834', 'c745fc72617664', 'mov', 'dword ptr [ebp - 4], 0x64766172'], ['0x6f01783b', '8a45fe', 'mov', 'al, byte ptr [ebp - 2]'], ['0x6f01783e', '8a4dfd', 'mov', 'cl, byte ptr [ebp - 3]'], ['0x6f017841', 'c645fc64', 'mov', 'byte ptr [ebp - 4], 0x64'], ['0x6f017845', 'c645ff72', 'mov', 'byte ptr [ebp - 1], 0x72'], ['0x6f017849', '8845fd', 'mov', 'byte ptr [ebp - 3], al'], ['0x6f01784c', '884dfe', 'mov', 'byte ptr [ebp - 2], cl'], ['0x6f01784f', '8b45fc', 'mov', 'eax, dword ptr [ebp - 4]'], ['0x6f017852', 'a3d4d3be6f', 'mov', 'dword ptr [0x6fbed3d4], eax'], ['0x6f017857', '8be5', 'mov', 'esp, ebp'], ['0x6f017859', '5d', 'pop', 'ebp'], ['0x6f01785a', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950810'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccc558bec51c745fc544c4154'}, '0x6f017a30': {'start': '0x6f017a30', 'iend': '0x6f017a3c', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': 'a167ea4f79dde601cb78c0a8216eaa2a949099d681e5db5f0b30373565e1bec2', 'pre_cc': 5, 'seq': [['0x6f017a30', '6870c5946f', 'push', '0x6f94c570'], ['0x6f017a35', 'e8e5977500', 'call', '0x6f77121f'], ['0x6f017a3a', '59', 'pop', 'ecx'], ['0x6f017a3b', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950820'], 'calls': [['0x6f017a35', '0x6f77121f']], 'pushes': [['0x6f017a30', '0x6f94c570']], 'jmps': [], 'movimm': [], 'next16': 'cccccccc6890c5946fe8d597750059c3'}, '0x6f017bd0': {'start': '0x6f017bd0', 'iend': '0x6f017bdf', 'size': 15, 'count': 3, 'kind': 'jmp_tail_cc1', 'body_sha': 'e384f231bedeac11d695d7f15af5df008df5346cc86c4be15ca56a8d6ec8c50c', 'pre_cc': 7, 'seq': [['0x6f017bd0', 'ba00ffffff', 'mov', 'edx, 0xffffff00'], ['0x6f017bd5', 'b988debe6f', 'mov', 'ecx, 0x6fbede88'], ['0x6f017bda', 'e9b1bf0300', 'jmp', '0x6f053b90']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950868'], 'calls': [], 'pushes': [], 'jmps': [['0x6f017bda', '0x6f053b90']], 'movimm': [['0x6f017bd0', 'edx', '0xffffff00'], ['0x6f017bd5', 'ecx', '0x6fbede88']], 'next16': 'ccba80000000b984debe6fe9a1bf0300'}, '0x6f017be0': {'start': '0x6f017be0', 'iend': '0x6f017bef', 'size': 15, 'count': 3, 'kind': 'jmp_tail_cc1', 'body_sha': 'd758b09068625e8c3a4ac8c2e8113b876f2b5221b00ebae194a0d55507b86ac9', 'pre_cc': 1, 'seq': [['0x6f017be0', 'ba80000000', 'mov', 'edx, 0x80'], ['0x6f017be5', 'b984debe6f', 'mov', 'ecx, 0x6fbede84'], ['0x6f017bea', 'e9a1bf0300', 'jmp', '0x6f053b90']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950864'], 'calls': [], 'pushes': [], 'jmps': [['0x6f017bea', '0x6f053b90']], 'movimm': [['0x6f017be0', 'edx', '0x80'], ['0x6f017be5', 'ecx', '0x6fbede84']], 'next16': 'ccf30f100574a6b66ff30f5905880d95'}, '0x6f017c30': {'start': '0x6f017c30', 'iend': '0x6f017c49', 'size': 25, 'count': 4, 'kind': 'ret_cc7', 'body_sha': 'b27cb7bade7e9e1b8a98103db8622aa5d3d069e4d83851d6176ce3f0746eff11', 'pre_cc': 7, 'seq': [['0x6f017c30', 'f30f1005a4a6b66f', 'movss', 'xmm0, dword ptr [0x6fb6a6a4]'], ['0x6f017c38', 'f30f59057cfe956f', 'mulss', 'xmm0, dword ptr [0x6f95fe7c]'], ['0x6f017c40', 'f30f1105a0debe6f', 'movss', 'dword ptr [0x6fbedea0], xmm0'], ['0x6f017c48', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f95087c'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccba00020000b978debe'}, '0x6f017c50': {'start': '0x6f017c50', 'iend': '0x6f017c5f', 'size': 15, 'count': 3, 'kind': 'jmp_tail_cc1', 'body_sha': '4fd805ef8426d99e6927f558be1e2e19a72b728dd16bf789e95a10cc86f0800b', 'pre_cc': 7, 'seq': [['0x6f017c50', 'ba00020000', 'mov', 'edx, 0x200'], ['0x6f017c55', 'b978debe6f', 'mov', 'ecx, 0x6fbede78'], ['0x6f017c5a', 'e931bf0300', 'jmp', '0x6f053b90']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950858'], 'calls': [], 'pushes': [], 'jmps': [['0x6f017c5a', '0x6f053b90']], 'movimm': [['0x6f017c50', 'edx', '0x200'], ['0x6f017c55', 'ecx', '0x6fbede78']], 'next16': 'ccba00020000b97cdebe6fe921bf0300'}, '0x6f017c60': {'start': '0x6f017c60', 'iend': '0x6f017c6f', 'size': 15, 'count': 3, 'kind': 'jmp_tail_cc1', 'body_sha': 'f35b2008befa6c9b56761c1fc8b764c41d3f8eea531dd8edafad9b502626315c', 'pre_cc': 1, 'seq': [['0x6f017c60', 'ba00020000', 'mov', 'edx, 0x200'], ['0x6f017c65', 'b97cdebe6f', 'mov', 'ecx, 0x6fbede7c'], ['0x6f017c6a', 'e921bf0300', 'jmp', '0x6f053b90']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f95085c'], 'calls': [], 'pushes': [], 'jmps': [['0x6f017c6a', '0x6f053b90']], 'movimm': [['0x6f017c60', 'edx', '0x200'], ['0x6f017c65', 'ecx', '0x6fbede7c']], 'next16': 'ccba20000000b980debe6fe911bf0300'}, '0x6f017c70': {'start': '0x6f017c70', 'iend': '0x6f017c7f', 'size': 15, 'count': 3, 'kind': 'jmp_tail_cc1', 'body_sha': '8b9d9bf56b73c6025e461b6f874c167e920e6c70182afb040469cda478947889', 'pre_cc': 1, 'seq': [['0x6f017c70', 'ba20000000', 'mov', 'edx, 0x20'], ['0x6f017c75', 'b980debe6f', 'mov', 'ecx, 0x6fbede80'], ['0x6f017c7a', 'e911bf0300', 'jmp', '0x6f053b90']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950860'], 'calls': [], 'pushes': [], 'jmps': [['0x6f017c7a', '0x6f053b90']], 'movimm': [['0x6f017c70', 'edx', '0x20'], ['0x6f017c75', 'ecx', '0x6fbede80']], 'next16': 'ccf30f10058c0d956ff30f5e056ca6b6'}, '0x6f017c80': {'start': '0x6f017c80', 'iend': '0x6f017c99', 'size': 25, 'count': 4, 'kind': 'ret_cc7', 'body_sha': 'ba90dce9b1de37c510517d6c01971302d8d4844072c37ac59ad40e3a087c6967', 'pre_cc': 1, 'seq': [['0x6f017c80', 'f30f10058c0d956f', 'movss', 'xmm0, dword ptr [0x6f950d8c]'], ['0x6f017c88', 'f30f5e056ca6b66f', 'divss', 'xmm0, dword ptr [0x6fb6a66c]'], ['0x6f017c90', 'f30f110590debe6f', 'movss', 'dword ptr [0x6fbede90], xmm0'], ['0x6f017c98', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950840'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccccccc68e0c7946fe8759575'}, '0x6f017ca0': {'start': '0x6f017ca0', 'iend': '0x6f017cac', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': '7527e182e81ea4af43721b35d1db447c3f9bdbbcd7e7737ea7d3f35329d42636', 'pre_cc': 7, 'seq': [['0x6f017ca0', '68e0c7946f', 'push', '0x6f94c7e0'], ['0x6f017ca5', 'e875957500', 'call', '0x6f77121f'], ['0x6f017caa', '59', 'pop', 'ecx'], ['0x6f017cab', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950874'], 'calls': [['0x6f017ca5', '0x6f77121f']], 'pushes': [['0x6f017ca0', '0x6f94c7e0']], 'jmps': [], 'movimm': [], 'next16': 'cccccccc68f0c7946fe86595750059c3'}, '0x6f017cb0': {'start': '0x6f017cb0', 'iend': '0x6f017cbc', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': 'ff9034c82e5dc1eea8b92c89c25fd5abaeb47e8a7a9d502cac570e3628562193', 'pre_cc': 4, 'seq': [['0x6f017cb0', '68f0c7946f', 'push', '0x6f94c7f0'], ['0x6f017cb5', 'e865957500', 'call', '0x6f77121f'], ['0x6f017cba', '59', 'pop', 'ecx'], ['0x6f017cbb', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950878'], 'calls': [['0x6f017cb5', '0x6f77121f']], 'pushes': [['0x6f017cb0', '0x6f94c7f0']], 'jmps': [], 'movimm': [], 'next16': 'cccccccc6800c8946fe85595750059c3'}, '0x6f017cc0': {'start': '0x6f017cc0', 'iend': '0x6f017ccc', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': 'a1e8e20f1d7c42bd281bc5405db2cfcfee876758fe21d60434de930aa4718f8e', 'pre_cc': 4, 'seq': [['0x6f017cc0', '6800c8946f', 'push', '0x6f94c800'], ['0x6f017cc5', 'e855957500', 'call', '0x6f77121f'], ['0x6f017cca', '59', 'pop', 'ecx'], ['0x6f017ccb', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950870'], 'calls': [['0x6f017cc5', '0x6f77121f']], 'pushes': [['0x6f017cc0', '0x6f94c800']], 'jmps': [], 'movimm': [], 'next16': 'cccccccc6810c8946fe84595750059c3'}, '0x6f017cd0': {'start': '0x6f017cd0', 'iend': '0x6f017cdc', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': 'c8f825bf3173e7b1dbf2c0638b5198a1da974c4d1ecaf6e48c5bf5521644bdc6', 'pre_cc': 4, 'seq': [['0x6f017cd0', '6810c8946f', 'push', '0x6f94c810'], ['0x6f017cd5', 'e845957500', 'call', '0x6f77121f'], ['0x6f017cda', '59', 'pop', 'ecx'], ['0x6f017cdb', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950880'], 'calls': [['0x6f017cd5', '0x6f77121f']], 'pushes': [['0x6f017cd0', '0x6f94c810']], 'jmps': [], 'movimm': [], 'next16': 'cccccccc6820c8946fe83595750059c3'}, '0x6f017ce0': {'start': '0x6f017ce0', 'iend': '0x6f017cec', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': '215be1ca4406603c5d20e30cf243ce052fd0dad23de6e82db91200342dec0da2', 'pre_cc': 4, 'seq': [['0x6f017ce0', '6820c8946f', 'push', '0x6f94c820'], ['0x6f017ce5', 'e835957500', 'call', '0x6f77121f'], ['0x6f017cea', '59', 'pop', 'ecx'], ['0x6f017ceb', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950884'], 'calls': [['0x6f017ce5', '0x6f77121f']], 'pushes': [['0x6f017ce0', '0x6f94c820']], 'jmps': [], 'movimm': [], 'next16': 'cccccccc6830c8946fe82595750059c3'}, '0x6f017cf0': {'start': '0x6f017cf0', 'iend': '0x6f017cfc', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': '1d429b235275eca0dd131d5c53730c699450431b10a86b636c89da9d0ddf0aab', 'pre_cc': 4, 'seq': [['0x6f017cf0', '6830c8946f', 'push', '0x6f94c830'], ['0x6f017cf5', 'e825957500', 'call', '0x6f77121f'], ['0x6f017cfa', '59', 'pop', 'ecx'], ['0x6f017cfb', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950888'], 'calls': [['0x6f017cf5', '0x6f77121f']], 'pushes': [['0x6f017cf0', '0x6f94c830']], 'jmps': [], 'movimm': [], 'next16': 'ccccccccb9a8debe6fe8c63a6f006840'}}, 'dtors': {'0x6f94c570': {'start': '0x6f94c570', 'iend': '0x6f94c589', 'size': 25, 'count': 9, 'kind': 'ret_cc7', 'body_sha': '974dc2e94d19b2c9398eb03049b3745d603b43f995ffd247dff5a35964f6a25e', 'pre_cc': 7, 'seq': [['0x6f94c570', 'a178dabe6f', 'mov', 'eax, dword ptr [0x6fbeda78]'], ['0x6f94c575', '85c0', 'test', 'eax, eax'], ['0x6f94c577', '740f', 'je', '0x6f94c588'], ['0x6f94c579', '6a00', 'push', '0'], ['0x6f94c57b', '6afe', 'push', '-2'], ['0x6f94c57d', '680035bb6f', 'push', '0x6fbb3500'], ['0x6f94c582', '50', 'push', 'eax'], ['0x6f94c583', 'e846407dff', 'call', '0x6f1205ce'], ['0x6f94c588', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017a31'], 'calls': [['0x6f94c583', '0x6f1205ce']], 'pushes': [['0x6f94c579', '0'], ['0x6f94c57b', '-2'], ['0x6f94c57d', '0x6fbb3500']], 'jmps': [], 'movimm': [], 'next16': 'cccccccccccccca170dbbe6f85c0740f'}, '0x6f94c7e0': {'start': '0x6f94c7e0', 'iend': '0x6f94c7e1', 'size': 1, 'count': 1, 'kind': 'ret_cc15', 'body_sha': 'ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e', 'pre_cc': 6, 'seq': [['0x6f94c7e0', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017ca1'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccccccccccccccccccc3'}, '0x6f94c7f0': {'start': '0x6f94c7f0', 'iend': '0x6f94c7f1', 'size': 1, 'count': 1, 'kind': 'ret_cc15', 'body_sha': 'ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e', 'pre_cc': 15, 'seq': [['0x6f94c7f0', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017cb1'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccccccccccccccccccc3'}, '0x6f94c800': {'start': '0x6f94c800', 'iend': '0x6f94c801', 'size': 1, 'count': 1, 'kind': 'ret_cc15', 'body_sha': 'ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e', 'pre_cc': 15, 'seq': [['0x6f94c800', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017cc1'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccccccccccccccccccc3'}, '0x6f94c810': {'start': '0x6f94c810', 'iend': '0x6f94c811', 'size': 1, 'count': 1, 'kind': 'ret_cc15', 'body_sha': 'ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e', 'pre_cc': 15, 'seq': [['0x6f94c810', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017cd1'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccccccccccccccccccc3'}, '0x6f94c820': {'start': '0x6f94c820', 'iend': '0x6f94c821', 'size': 1, 'count': 1, 'kind': 'ret_cc15', 'body_sha': 'ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e', 'pre_cc': 15, 'seq': [['0x6f94c820', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017ce1'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccccccccccccccccccc3'}, '0x6f94c830': {'start': '0x6f94c830', 'iend': '0x6f94c831', 'size': 1, 'count': 1, 'kind': 'ret_cc15', 'body_sha': 'ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e', 'pre_cc': 15, 'seq': [['0x6f94c830', 'c3', 'ret', '']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f017cf1'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccccccccccccccccccccccc55'}}, 'pair': [['0x6f017a30', '0x6f017a30', '0x6f94c570', ['0x6f017a31'], True], ['0x6f017ca0', '0x6f017ca0', '0x6f94c7e0', ['0x6f017ca1'], True], ['0x6f017cb0', '0x6f017cb0', '0x6f94c7f0', ['0x6f017cb1'], True], ['0x6f017cc0', '0x6f017cc0', '0x6f94c800', ['0x6f017cc1'], True], ['0x6f017cd0', '0x6f017cd0', '0x6f94c810', ['0x6f017cd1'], True], ['0x6f017ce0', '0x6f017ce0', '0x6f94c820', ['0x6f017ce1'], True], ['0x6f017cf0', '0x6f017cf0', '0x6f94c830', ['0x6f017cf1'], True]], 'neighbors': {'0x6f017800': {'start': '0x6f017800', 'iend': '0x6f01782b', 'size': 43, 'count': 15, 'kind': 'ret_cc5', 'body_sha': 'cf74fc7fe65813a991768310f96920b81c52a32bf75bf7fc4f04d80471fae581', 'pre_cc': 7, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950808'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccc558bec51c745fc72617664'}, '0x6f017860': {'start': '0x6f017860', 'iend': '0x6f0179f4', 'size': 404, 'count': 105, 'kind': 'ret_cc12', 'body_sha': 'f728065aefbdf6fd856ca869205f050b1becb799cbf89ab714aefd79a37e37f9', 'pre_cc': 5, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950814'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccccccccccccccccc558bec51'}, '0x6f017a00': {'start': '0x6f017a00', 'iend': '0x6f017a2b', 'size': 43, 'count': 15, 'kind': 'ret_cc5', 'body_sha': 'a7c4b931940168a7ff3faf239da2c8f672e801ccfa19bdaaca5989bfe84fd915', 'pre_cc': 12, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f95080c'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccc6870c5946fe8e597750059'}, '0x6f017a40': {'start': '0x6f017a40', 'iend': '0x6f017a4c', 'size': 12, 'count': 4, 'kind': 'ret_cc4', 'body_sha': '6678a459ce9503fadcf1ff154bc98516f1c023b66613da7e3fb763e412dc7543', 'pre_cc': 4, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f95083c'], 'calls': [['0x6f017a45', '0x6f77121f']], 'pushes': [['0x6f017a40', '0x6f94c590']], 'jmps': [], 'movimm': [], 'next16': 'ccccccccb908dbbe6fe946ca0c00cccc'}, '0x6f017a50': {'start': '0x6f017a50', 'iend': '0x6f017a5a', 'size': 10, 'count': 2, 'kind': 'jmp_tail_cc6', 'body_sha': '59f50c69a19e9ca0de3b98920ce58f1c2249d6fe162a51d3aeef0c3086994d0b', 'pre_cc': 4, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f95082c'], 'calls': [], 'pushes': [], 'jmps': [['0x6f017a55', '0x6f0e44a0']], 'movimm': [['0x6f017a50', 'ecx', '0x6fbedb08']], 'next16': 'cccccccccccc6830ad6e6f68309a6e6f'}, '0x6f017bb0': {'start': '0x6f017bb0', 'iend': '0x6f017bc9', 'size': 25, 'count': 4, 'kind': 'ret_cc7', 'body_sha': 'c55aecc6f697ce948f40ec049ed4e557e660bfe73a3f22fb19219ce03517f6fa', 'pre_cc': 1, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f95084c'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccba00ffffffb988debe'}, '0x6f017bf0': {'start': '0x6f017bf0', 'iend': '0x6f017c09', 'size': 25, 'count': 4, 'kind': 'ret_cc7', 'body_sha': '7eb5733c59421bbc89e8f5eea867b89abcf0fe8883c7a8d4b689368eead5c163', 'pre_cc': 1, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950844'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccf30f100578a6b66ff3'}, '0x6f017c10': {'start': '0x6f017c10', 'iend': '0x6f017c29', 'size': 25, 'count': 4, 'kind': 'ret_cc7', 'body_sha': 'e76d3191fba6e894ff84493e7123a2e90444d5a2e818b96a1df046f4e279db7f', 'pre_cc': 7, 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f950848'], 'calls': [], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'ccccccccccccccf30f1005a4a6b66ff3'}}, 'pool': [['0x6f017b90', 'i2f', [128], [], '0x6fbede70', '128.0', '43000000'], ['0x6f017ba0', 'i2f', [64], [], '0x6fbede74', '64.0', '42800000'], ['0x6f017bb0', 'mulss', ['0x6fb6a6a4', '0x6f95d54c'], ['128.0', '-2.0'], '0x6fbede6c', '-256.0', 'c3800000'], ['0x6f017bd0', 'i2f', [-256], [], '0x6fbede88', '-256.0', 'c3800000'], ['0x6f017be0', 'i2f', [128], [], '0x6fbede84', '128.0', '43000000'], ['0x6f017bf0', 'mulss', ['0x6fb6a674', '0x6f950d88'], ['512.0', '0.5'], '0x6fbede94', '256.0', '43800000'], ['0x6f017c10', 'mulss', ['0x6fb6a678', '0x6f950d88'], ['512.0', '0.5'], '0x6fbede98', '256.0', '43800000'], ['0x6f017c30', 'mulss', ['0x6fb6a6a4', '0x6f95fe7c'], ['128.0', '3.0'], '0x6fbedea0', '384.0', '43c00000'], ['0x6f017c50', 'i2f', [512], [], '0x6fbede78', '512.0', '44000000'], ['0x6f017c60', 'i2f', [512], [], '0x6fbede7c', '512.0', '44000000'], ['0x6f017c70', 'i2f', [32], [], '0x6fbede80', '32.0', '42000000'], ['0x6f017c80', 'divss', ['0x6f950d8c', '0x6fb6a66c'], ['1.0', '0.01745329238474369'], '0x6fbede90', '57.295780181884766', '42652ee1']], 'pool_slots': [['0x6fbede70', ['0x6f017b96', '0x6f22ef0f', '0x6f232f00', '0x6f232f17', '0x6f39a97b', '0x6f4721de', '0x6f472202', '0x6f47223a', '0x6f472347', '0x6f47237b', '0x6f47239a', '0x6f4723bd', '0x6f4723fa', '0x6f47256f', '0x6f4725c7', '0x6f47261e', '0x6f47267d', '0x6f472dd0', '0x6f472e40', '0x6f472e90', '0x6f4731c3', '0x6f4731d5', '0x6f4731f5', '0x6f473256', '0x6f4732b1', '0x6f473308', '0x6f4733c8', '0x6f4733eb', '0x6f473455', '0x6f4734a7', '0x6f47350c', '0x6f47352d', '0x6f47357e', '0x6f47359f', '0x6f4736ad', '0x6f4736cb', '0x6f4736ef', '0x6f47370e', '0x6f47382c', '0x6f47384a', '0x6f47386b', '0x6f47388a', '0x6f473989', '0x6f47399c', '0x6f4739b1', '0x6f4739c6', '0x6f634158', '0x6f63455f', '0x6f651e74', '0x6f651ebd', '0x6f652259', '0x6f726b9e', '0x6f726bc7', '0x6f726bf3', '0x6f726c1e', '0x6fb69e1c']], ['0x6fbede74', ['0x6f017ba6', '0x6f472181', '0x6f4721b8', '0x6f472226', '0x6f472338', '0x6f472369', '0x6f472537', '0x6f4725a2', '0x6f4725f8', '0x6f472655', '0x6f472db3', '0x6f472e17', '0x6f472e62', '0x6f4731eb', '0x6f473226', '0x6f47328e']], ['0x6fbede6c', ['0x6f017bc4', '0x6f70c802', '0x6f71c897', '0x6f71fbe6', '0x6f725b66', '0x6f725b72', '0x6f727a21', '0x6f7293d0', '0x6f738bc4', '0x6f73f72c', '0x6f74221a']], ['0x6fbede88', ['0x6f017bd6', '0x6f727b26']], ['0x6fbede84', ['0x6f017be6', '0x6f726fdd', '0x6f727b0e']], ['0x6fbede94', ['0x6f017c04', '0x6f71f4e8', '0x6f726512']], ['0x6fbede98', ['0x6f017c24', '0x6f71f4e0', '0x6f726523']], ['0x6fbedea0', ['0x6f017c44', '0x6f72aae1']], ['0x6fbede78', ['0x6f017c56']], ['0x6fbede7c', ['0x6f017c66']], ['0x6fbede80', ['0x6f017c76', '0x6f651a43', '0x6f656a9c', '0x6f767246', '0x6f767262', '0x6f76ebd7', '0x6f770b45', '0x6f770b6e', '0x6f88bedc', '0x6f88bef8', '0x6f88d109', '0x6f88d151']], ['0x6fbede90', ['0x6f017c94', '0x6f71ed0b']]], 'cc4': [['0x6f017800', '558bec51c745fc000000008a45fe8a4dfdc645fc00c645ff008845fd884dfe8b45fca3000000008be55dc3', '0x76656c61', '0x6fbed3cc', '0x616c6576', 'alev'], ['0x6f017a00', '558bec51c745fc000000008a45fe8a4dfdc645fc00c645ff008845fd884dfe8b45fca3000000008be55dc3', '0x6c766c67', '0x6fbed3d0', '0x676c766c', 'glvl'], ['0x6f017830', '558bec51c745fc000000008a45fe8a4dfdc645fc00c645ff008845fd884dfe8b45fca3000000008be55dc3', '0x72617664', '0x6fbed3d4', '0x64766172', 'dvar']], 'cc4_slotdw': [['0x6fbed3cc', ['0x6f017823', '0x6f6dd787'], [], []], ['0x6fbed3d0', ['0x6f017a23', '0x6f6dd7c7'], [], []], ['0x6fbed3d4', ['0x6f017853'], [], []]], 'opt6': {'N7270': {'f': {'start': '0x6f2d7270', 'iend': '0x6f2d7282', 'size': 18, 'count': 7, 'kind': 'jmp_tail_cc14', 'body_sha': 'b6a59aeddaf9528cb205a4cfb74d79a92dae5b98d04aba30da01f93904aef84e', 'pre_cc': 15, 'seq': [['0x6f2d7270', '56', 'push', 'esi'], ['0x6f2d7271', '6a00', 'push', '0'], ['0x6f2d7273', '8bf1', 'mov', 'esi, ecx'], ['0x6f2d7275', 'e8d6730100', 'call', '0x6f2ee650'], ['0x6f2d727a', '8bce', 'mov', 'ecx, esi'], ['0x6f2d727c', '5e', 'pop', 'esi'], ['0x6f2d727d', 'e9bec2dcff', 'jmp', '0x6f0a3540']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f984c28'], 'calls': [['0x6f2d7275', '0x6f2ee650']], 'pushes': [['0x6f2d7271', '0']], 'jmps': [['0x6f2d727d', '0x6f0a3540']], 'movimm': [], 'next16': 'cccccccccccccccccccccccccccc568b'}, 'vt': [{'slot': '0x6f984c28', 'base': '0x6f984bbc', 'idx': 27, 'col': '0x6fa800b8', 'sig': 0, 'off': 0, 'name': '.?AVCModelCinematic@@'}], 'hosts': []}, 'N6880': {'f': {'start': '0x6f7f6880', 'iend': '0x6f7f68b4', 'size': 52, 'count': 15, 'kind': 'ret_cc12', 'body_sha': '5c51718f4cf39dffb90e2845900808b7ac08a7e37a5ef4074016866de5abd3af', 'pre_cc': 8, 'seq': [['0x6f7f6880', '56', 'push', 'esi'], ['0x6f7f6881', '6a00', 'push', '0'], ['0x6f7f6883', '8bf1', 'mov', 'esi, ecx'], ['0x6f7f6885', '68cb030000', 'push', '0x3cb'], ['0x6f7f688a', '68bc40a66f', 'push', '0x6fa640bc'], ['0x6f7f688f', 'ff760c', 'push', 'dword ptr [esi + 0xc]'], ['0x6f7f6892', 'e8379d92ff', 'call', '0x6f1205ce'], ['0x6f7f6897', '6a00', 'push', '0'], ['0x6f7f6899', '68cc030000', 'push', '0x3cc'], ['0x6f7f689e', '68bc40a66f', 'push', '0x6fa640bc'], ['0x6f7f68a3', 'ff7610', 'push', 'dword ptr [esi + 0x10]'], ['0x6f7f68a6', 'e8239d92ff', 'call', '0x6f1205ce'], ['0x6f7f68ab', 'c7460c00000000', 'mov', 'dword ptr [esi + 0xc], 0'], ['0x6f7f68b2', '5e', 'pop', 'esi'], ['0x6f7f68b3', 'c3', 'ret', '']], 'jcc': [], 'e8': ['0x6f7ea36a'], 'e9': ['0x6f939bf6'], 'dw': [], 'calls': [['0x6f7f6892', '0x6f1205ce'], ['0x6f7f68a6', '0x6f1205ce']], 'pushes': [['0x6f7f6881', '0'], ['0x6f7f6885', '0x3cb'], ['0x6f7f688a', '0x6fa640bc'], ['0x6f7f6897', '0'], ['0x6f7f6899', '0x3cc'], ['0x6f7f689e', '0x6fa640bc']], 'jmps': [], 'movimm': [], 'next16': 'cccccccccccccccccccccccc558bec8b'}, 'vt': [], 'hosts': [['e8', '0x6f7ea36a', '0x6f7ea210', '0x6f7ea38d', 381, 103, 13, '0x6f7ea36a', 'call', '0x6f7f6880'], ['e9', '0x6f939bf6', '0x6f939bf0', '0x6f939bfb', 11, 2, 13, '0x6f939bf6', 'jmp', '0x6f7f6880']]}}, 'c570_tag': '.?AUC4Pixel@@', 'c570_tag_hex': '2e3f41554334506978656c40400000009caaa56f000000002e3f415557455554696d6572404000009caaa56f00000000', 'c570_slot': {'slot': '0x6fbeda78', 'e8': [], 'e9': [], 'dw': ['0x6f6fe586', '0x6f6fe5c0', '0x6f94c571']}, 'thunk939bf0': {'start': '0x6f939bf0', 'iend': '0x6f939bfb', 'size': 11, 'count': 2, 'kind': 'jmp_tail_seamless', 'body_sha': '81d1e97d7862d436b0299ff93c03d43d8dd8352144f088b92083feb6c2c47107', 'pre_cc': 13, 'seq': [['0x6f939bf0', '8d8d7cfeffff', 'lea', 'ecx, [ebp - 0x184]'], ['0x6f939bf6', 'e985ccebff', 'jmp', '0x6f7f6880']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6fb4cfec'], 'calls': [], 'pushes': [], 'jmps': [['0x6f939bf6', '0x6f7f6880']], 'movimm': [], 'next16': '8d8dc8feffffe9baefeaff8b5424088d'}, 'n6880_str': 'parser.cpp', 'n6880_str_hex': '7061727365722e63707000007363616e', 'cc4_hosts': [['0x6fbed3cc', '0x6f6dd787', '0x6f6dd780', '0x6f6dd7b8', 56, 16, 12, '0x6f6dd786', 'mov', 'eax, dword ptr [0x6fbed3cc]'], ['0x6fbed3d0', '0x6f6dd7c7', '0x6f6dd7c0', '0x6f6dd7f8', 56, 16, 8, '0x6f6dd7c6', 'mov', 'eax, dword ptr [0x6fbed3d0]']], 'n7270_join': {'callee': '0x6f2ee650', 'tail': '0x6f0a3540', 'callee_facts': {'start': '0x6f2ee650', 'iend': '0x6f2ee682', 'size': 50, 'count': 15, 'kind': 'ret_cc14', 'body_sha': '6fec8175debaafa1272eb0986dae84c6a375a55378cf13d172ebf9c1076624f5', 'pre_cc': 9, 'jcc': [], 'e8': ['0x6f2abb76', '0x6f2d7275', '0x6f2e9288', '0x6f2ee5c7'], 'e9': [], 'dw': [], 'calls': [['0x6f2ee663', '0x6f33d940'], ['0x6f2ee66e', '0x6f33a300']], 'pushes': [], 'jmps': [], 'movimm': [], 'next16': 'cccccccccccccccccccccccccccc8a41'}, 'tail_facts': {'start': '0x6f0a3540', 'iend': '0x6f0a3583', 'size': 67, 'count': 24, 'kind': 'jmp_tail_cc13', 'body_sha': 'bc7e7eda09dbb471908bfb253a1c6c3b4317cbf1cd345b2c312bbc6deecb921d', 'pre_cc': 3, 'jcc': [], 'e8': [], 'e9': ['0x6f0beb8f', '0x6f2d727d'], 'dw': ['0x6f95a910', '0x6f95b21c', '0x6f95d128', '0x6f983314', '0x6f992eac', '0x6f99468c'], 'calls': [['0x6f0a354b', '0x6f0cab80'], ['0x6f0a3567', '0x6f04f1a0']], 'pushes': [], 'jmps': [['0x6f0a357e', '0x6f0a1f40']], 'movimm': [], 'next16': 'cccccccccccccccccccccccccc568db1'}}, 'funclet': {'start': '0x6f939bf0', 'iend': '0x6f939bfb', 'size': 11, 'count': 2, 'kind': 'jmp_tail_seamless', 'body_sha': '81d1e97d7862d436b0299ff93c03d43d8dd8352144f088b92083feb6c2c47107', 'pre_cc': 13, 'seq': [['0x6f939bf0', '8d8d7cfeffff', 'lea', 'ecx, [ebp - 0x184]'], ['0x6f939bf6', 'e985ccebff', 'jmp', '0x6f7f6880']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6fb4cfec'], 'calls': [], 'pushes': [], 'jmps': [['0x6f939bf6', '0x6f7f6880']], 'movimm': [], 'next16': '8d8dc8feffffe9baefeaff8b5424088d'}, 'funcinfo': {'va': '0x6fb4cff8', 'magic': '19930522', 'max_state': 2, 'unwind_map': '0x6fb4cfe8', 'n_try': 0, 'entries': [[-1, '0x6f939bf0'], [0, '0x6f939bfb']]}, 'funclet2': {'start': '0x6f939bfb', 'iend': '0x6f939c06', 'size': 11, 'count': 2, 'kind': 'jmp_tail_seamless', 'body_sha': '37b472047fbb646de61fe931915c153760477b46aed55ad2f76d54b18794c2ac', 'pre_cc': 0, 'seq': [['0x6f939bfb', '8d8dc8feffff', 'lea', 'ecx, [ebp - 0x138]'], ['0x6f939c01', 'e9baefeaff', 'jmp', '0x6f7e8bc0']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6fb4cff4'], 'calls': [], 'pushes': [], 'jmps': [['0x6f939c01', '0x6f7e8bc0']], 'movimm': [], 'next16': '8b5424088d420c8b8a78feffff33c8e8'}, 'ehstub': {'start': '0x6f939c06', 'iend': '0x6f939c2e', 'size': 40, 'count': 10, 'kind': 'jmp_tail_cc2', 'body_sha': '22fb732cebb454ddee26c70b89b14c359533669a986a35828ff8ab792a3841c6', 'pre_cc': 0, 'seq': [['0x6f939c06', '8b542408', 'mov', 'edx, dword ptr [esp + 8]'], ['0x6f939c0a', '8d420c', 'lea', 'eax, [edx + 0xc]'], ['0x6f939c0d', '8b8a78feffff', 'mov', 'ecx, dword ptr [edx - 0x188]'], ['0x6f939c13', '33c8', 'xor', 'ecx, eax'], ['0x6f939c15', 'e80b75e3ff', 'call', '0x6f771125'], ['0x6f939c1a', '8b4afc', 'mov', 'ecx, dword ptr [edx - 4]'], ['0x6f939c1d', '33c8', 'xor', 'ecx, eax'], ['0x6f939c1f', 'e80175e3ff', 'call', '0x6f771125'], ['0x6f939c24', 'b8f8cfb46f', 'mov', 'eax, 0x6fb4cff8'], ['0x6f939c29', 'e90676e3ff', 'jmp', '0x6f771234']], 'jcc': [], 'e8': [], 'e9': [], 'dw': ['0x6f7ea216'], 'calls': [['0x6f939c15', '0x6f771125'], ['0x6f939c1f', '0x6f771125']], 'pushes': [], 'jmps': [['0x6f939c29', '0x6f771234']], 'movimm': [['0x6f939c24', 'eax', '0x6fb4cff8']], 'next16': 'cccc8d8d10ffffffe9d50fecff8d8d10'}, 'ehstub_ref': {'site': '0x6f7ea216', 'host': '0x6f7ea210', 'iend': '0x6f7ea38d', 'size': 381, 'count': 103, 'ins': ['0x6f7ea215', '68069c936f', 'push', '0x6f939c06']}, 'iat': {'slot': '0x6f94e480', 'bound': '00b5584e', 'hint': 372, 'name': '__CxxFrameHandler3', 'name_hex': '74015f5f4378784672616d6548616e646c6572330000f00561746f6c00002905'}, 'ehprolog': {'va': '0x6f771234', 'seq': [['0x6f771234', 'ff2580e4946f', 'jmp', 'dword ptr [0x6f94e480]']]}, 'parent': {'start': '0x6f7ea210', 'iend': '0x6f7ea38d', 'size': 381, 'count': 103, 'kind': 'ret_cc3', 'body_sha': 'd5a11e980226e28fd37bc4da07994bfa0667716ca96d060247459d0555672eff', 'pre_cc': 13, 'seq': [['0x6f7ea210', '55', 'push', 'ebp'], ['0x6f7ea211', '8bec', 'mov', 'ebp, esp'], ['0x6f7ea213', '6aff', 'push', '-1'], ['0x6f7ea215', '68069c936f', 'push', '0x6f939c06'], ['0x6f7ea21a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'], ['0x6f7ea220', '50', 'push', 'eax'], ['0x6f7ea221', '81ec78010000', 'sub', 'esp, 0x178'], ['0x6f7ea227', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'], ['0x6f7ea22c', '33c5', 'xor', 'eax, ebp'], ['0x6f7ea22e', '8945f0', 'mov', 'dword ptr [ebp - 0x10], eax'], ['0x6f7ea231', '53', 'push', 'ebx'], ['0x6f7ea232', '56', 'push', 'esi'], ['0x6f7ea233', '57', 'push', 'edi'], ['0x6f7ea234', '50', 'push', 'eax'], ['0x6f7ea235', '8d45f4', 'lea', 'eax, [ebp - 0xc]'], ['0x6f7ea238', '64a300000000', 'mov', 'dword ptr fs:[0], eax'], ['0x6f7ea23e', '8bf9', 'mov', 'edi, ecx'], ['0x6f7ea240', '8b450c', 'mov', 'eax, dword ptr [ebp + 0xc]'], ['0x6f7ea243', '8d8d7cfeffff', 'lea', 'ecx, [ebp - 0x184]'], ['0x6f7ea249', '8b5d08', 'mov', 'ebx, dword ptr [ebp + 8]'], ['0x6f7ea24c', '6858020000', 'push', '0x258'], ['0x6f7ea251', '8985c4feffff', 'mov', 'dword ptr [ebp - 0x13c], eax'], ['0x6f7ea257', 'e874ad0000', 'call', '0x6f7f4fd0'], ['0x6f7ea25c', '8b87d8000000', 'mov', 'eax, dword ptr [edi + 0xd8]'], ['0x6f7ea262', '8d8d7cfeffff', 'lea', 'ecx, [ebp - 0x184]'], ['0x6f7ea268', '57', 'push', 'edi'], ['0x6f7ea269', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'], ['0x6f7ea270', '8985b8feffff', 'mov', 'dword ptr [ebp - 0x148], eax'], ['0x6f7ea276', 'e8f5ed0000', 'call', '0x6f7f9070'], ['0x6f7ea27b', '8bf0', 'mov', 'esi, eax'], ['0x6f7ea27d', 'f7de', 'neg', 'esi'], ['0x6f7ea27f', '1bf6', 'sbb', 'esi, esi'], ['0x6f7ea281', '46', 'inc', 'esi'], ['0x6f7ea282', '7472', 'je', '0x6f7ea2f6'], ['0x6f7ea284', 'ff7728', 'push', 'dword ptr [edi + 0x28]'], ['0x6f7ea287', '8d8dc8feffff', 'lea', 'ecx, [ebp - 0x138]'], ['0x6f7ea28d', 'e85ee3ffff', 'call', '0x6f7e85f0'], ['0x6f7ea292', '8b8db0feffff', 'mov', 'ecx, dword ptr [ebp - 0x150]'], ['0x6f7ea298', '8d95c8feffff', 'lea', 'edx, [ebp - 0x138]'], ['0x6f7ea29e', '52', 'push', 'edx'], ['0x6f7ea29f', 'c645fc01', 'mov', 'byte ptr [ebp - 4], 1'], ['0x6f7ea2a3', '8b01', 'mov', 'eax, dword ptr [ecx]'], ['0x6f7ea2a5', 'ff5008', 'call', 'dword ptr [eax + 8]'], ['0x6f7ea2a8', '6800000001', 'push', '0x1000000'], ['0x6f7ea2ad', '8d8dc8feffff', 'lea', 'ecx, [ebp - 0x138]'], ['0x6f7ea2b3', 'e8180f0000', 'call', '0x6f7eb1d0'], ['0x6f7ea2b8', '6a00', 'push', '0'], ['0x6f7ea2ba', '8d8dc8feffff', 'lea', 'ecx, [ebp - 0x138]'], ['0x6f7ea2c0', 'e80b0f0000', 'call', '0x6f7eb1d0'], ['0x6f7ea2c5', '53', 'push', 'ebx'], ['0x6f7ea2c6', '8d8dc8feffff', 'lea', 'ecx, [ebp - 0x138]'], ['0x6f7ea2cc', 'e84f020000', 'call', '0x6f7ea520'], ['0x6f7ea2d1', '8b8dc4feffff', 'mov', 'ecx, dword ptr [ebp - 0x13c]'], ['0x6f7ea2d7', '8987d0000000', 'mov', 'dword ptr [edi + 0xd0], eax'], ['0x6f7ea2dd', '8b85ccfeffff', 'mov', 'eax, dword ptr [ebp - 0x134]'], ['0x6f7ea2e3', 'c645fc00', 'mov', 'byte ptr [ebp - 4], 0'], ['0x6f7ea2e7', '8901', 'mov', 'dword ptr [ecx], eax'], ['0x6f7ea2e9', '8d8dc8feffff', 'lea', 'ecx, [ebp - 0x138]'], ['0x6f7ea2ef', 'e8cce8ffff', 'call', '0x6f7e8bc0'], ['0x6f7ea2f4', 'eb2e', 'jmp', '0x6f7ea324'], ['0x6f7ea2f6', '8b5f28', 'mov', 'ebx, dword ptr [edi + 0x28]'], ['0x6f7ea2f9', 'c787d000000000000000', 'mov', 'dword ptr [edi + 0xd0], 0'], ['0x6f7ea303', '85db', 'test', 'ebx, ebx'], ['0x6f7ea305', '741d', 'je', '0x6f7ea324'], ['0x6f7ea307', '8bcb', 'mov', 'ecx, ebx'], ['0x6f7ea309', 'e8f236ffff', 'call', '0x6f7dda00'], ['0x6f7ea30e', '6a00', 'push', '0'], ['0x6f7ea310', '6aff', 'push', '-1'], ['0x6f7ea312', '68700b956f', 'push', '0x6f950b70'], ['0x6f7ea317', '53', 'push', 'ebx'], ['0x6f7ea318', 'e8b16293ff', 'call', '0x6f1205ce'], ['0x6f7ea31d', 'c7472800000000', 'mov', 'dword ptr [edi + 0x28], 0'], ['0x6f7ea324', '8b8db0feffff', 'mov', 'ecx, dword ptr [ebp - 0x150]'], ['0x6f7ea32a', '85c9', 'test', 'ecx, ecx'], ['0x6f7ea32c', '741a', 'je', '0x6f7ea348'], ['0x6f7ea32e', '8b01', 'mov', 'eax, dword ptr [ecx]'], ['0x6f7ea330', '6a00', 'push', '0'], ['0x6f7ea332', 'ff10', 'call', 'dword ptr [eax]'], ['0x6f7ea334', '6a00', 'push', '0'], ['0x6f7ea336', '6a00', 'push', '0'], ['0x6f7ea338', 'ffb5b0feffff', 'push', 'dword ptr [ebp - 0x150]'], ['0x6f7ea33e', 'b9a4f9be6f', 'mov', 'ecx, 0x6fbef9a4'], ['0x6f7ea343', 'e8a82e86ff', 'call', '0x6f04d1f0'], ['0x6f7ea348', '56', 'push', 'esi'], ['0x6f7ea349', '6881000000', 'push', '0x81'], ['0x6f7ea34e', '68103ba66f', 'push', '0x6fa63b10'], ['0x6f7ea353', 'b9a4f9be6f', 'mov', 'ecx, 0x6fbef9a4'], ['0x6f7ea358', 'e8932d86ff', 'call', '0x6f04d0f0'], ['0x6f7ea35d', '8d8d7cfeffff', 'lea', 'ecx, [ebp - 0x184]'], ['0x6f7ea363', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'], ['0x6f7ea36a', 'e811c50000', 'call', '0x6f7f6880'], ['0x6f7ea36f', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'], ['0x6f7ea372', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'], ['0x6f7ea379', '59', 'pop', 'ecx'], ['0x6f7ea37a', '5f', 'pop', 'edi'], ['0x6f7ea37b', '5e', 'pop', 'esi'], ['0x6f7ea37c', '5b', 'pop', 'ebx'], ['0x6f7ea37d', '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'], ['0x6f7ea380', '33cd', 'xor', 'ecx, ebp'], ['0x6f7ea382', 'e89e6df8ff', 'call', '0x6f771125'], ['0x6f7ea387', '8be5', 'mov', 'esp, ebp'], ['0x6f7ea389', '5d', 'pop', 'ebp'], ['0x6f7ea38a', 'c20800', 'ret', '8']], 'jcc': [], 'e8': ['0x6f7ead4b'], 'e9': [], 'dw': [], 'calls': [['0x6f7ea257', '0x6f7f4fd0'], ['0x6f7ea276', '0x6f7f9070'], ['0x6f7ea28d', '0x6f7e85f0'], ['0x6f7ea2a5', 'dword ptr [eax + 8]'], ['0x6f7ea2b3', '0x6f7eb1d0'], ['0x6f7ea2c0', '0x6f7eb1d0'], ['0x6f7ea2cc', '0x6f7ea520'], ['0x6f7ea2ef', '0x6f7e8bc0'], ['0x6f7ea309', '0x6f7dda00'], ['0x6f7ea318', '0x6f1205ce'], ['0x6f7ea332', 'dword ptr [eax]'], ['0x6f7ea343', '0x6f04d1f0'], ['0x6f7ea358', '0x6f04d0f0'], ['0x6f7ea36a', '0x6f7f6880'], ['0x6f7ea382', '0x6f771125']], 'pushes': [['0x6f7ea213', '-1'], ['0x6f7ea215', '0x6f939c06'], ['0x6f7ea24c', '0x258'], ['0x6f7ea2a8', '0x1000000'], ['0x6f7ea2b8', '0'], ['0x6f7ea30e', '0'], ['0x6f7ea310', '-1'], ['0x6f7ea312', '0x6f950b70'], ['0x6f7ea330', '0'], ['0x6f7ea334', '0'], ['0x6f7ea336', '0'], ['0x6f7ea349', '0x81'], ['0x6f7ea34e', '0x6fa63b10']], 'jmps': [['0x6f7ea2f4', '0x6f7ea324']], 'movimm': [['0x6f7ea33e', 'ecx', '0x6fbef9a4'], ['0x6f7ea353', 'ecx', '0x6fbef9a4']], 'next16': 'cccccc558bec8b41242345085dc20400'}, 'parent_sites': {'e8_call': ['0x6f7ea36a', 'e811c50000', 'call', '0x6f7f6880'], 'stub_ref': [['0x6f7ea215', '68069c936f', 'push', '0x6f939c06'], None]}}
# ================= R1 宽带真界全账 =================
BLO, BHI = 0x6F017800, 0x6F017D00
NEW = [0x6F017830, 0x6F017A30, 0x6F017BD0, 0x6F017BE0, 0x6F017C30, 0x6F017C50, 0x6F017C60, 0x6F017C70, 0x6F017C80,
       0x6F017CA0, 0x6F017CB0, 0x6F017CC0, 0x6F017CD0, 0x6F017CE0, 0x6F017CF0]
DT = [0x6F94C570, 0x6F94C7E0, 0x6F94C7F0, 0x6F94C800, 0x6F94C810, 0x6F94C820, 0x6F94C830]
ARC = [0x6F017800, 0x6F017860, 0x6F017A00, 0x6F017A40, 0x6F017A50, 0x6F017BB0, 0x6F017BF0, 0x6F017C10]
R218 = [0x6F017A60, 0x6F017A90, 0x6F017AA0, 0x6F017AB0, 0x6F017AE0, 0x6F017B00, 0x6F017B10, 0x6F017B30, 0x6F017B50, 0x6F017B70, 0x6F017B90, 0x6F017BA0]

emit("[R1] ①宽带 [0x6f017800,0x6f017d00) 真界全账＝cc 界分块 36＝35 函数入口＋1 指令内 cc 字面量伪块＋动态 init 表成员 idx")
bl = blocks(BLO, BHI)
wide_raw = [[hx(a), hx(b), b - a, c, d, bool(e), rb(a - 1, 1).hex()] for a, b, c, d, e in bl]
check("R1.raw", wide_raw == EXP["wide_raw"] and len(bl) == 36, "cc 界分块 " + str(len(bl)) + " 行逐行读数全符（起止·字节数·指令数·末指令·整块可解·块前一字节）")
entries = []
covered = BLO
pseudo = []
last_host = None
for a, b, c, d, e in bl:
    if a < covered:
        pseudo.append([hx(a), hx(b), b - a, c, d, bool(e), hx(last_host)])
        continue
    f = body_facts(a)
    assert f["iend"] >= b, (hx(a), hx(f["iend"]), hx(b))
    covered = max(covered, f["iend"])
    last_host = a
    entries.append([hx(a), hx(f["iend"]), f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"], e, hx(b)])
check("R1.entries", entries == EXP["wide_entries"] and len(entries) == 35, "35 函数入口逐件读数全符（走查 extent·size/count/kind·前界 cc 数·体 sha256·原块可解标志）")
check("R1.pseudo", pseudo == EXP["wide_pseudo"] and len(pseudo) == 1 and pseudo[0][0] == "0x6f017824" and pseudo[0][6] == "0x6f017800",
      "被前件走查 extent 覆盖的块恰 1＝" + pseudo[0][0] + " [" + pseudo[0][0] + "," + pseudo[0][1] + ") " + str(pseudo[0][2]) + "B/" + str(pseudo[0][3]) +
      "＝落 FUN_6f017800 [.,0x6f01782b) 之内＝伪块")
pc = []
for pb in pseudo:
    pbi = int(pb[0], 16)
    host = int(pb[6], 16)
    hseq = body_facts(host)["seq"]
    hit = None
    for a_, h_, m_, o_ in hseq:
        nb = len(h_) // 2
        if a_ < pbi - 1 and pbi - 1 < a_ + nb:
            hit = [hx(a_), h_, m_, o_]
    assert hit is not None, (pb, hx(host))
    pc.append({"pseudo": pb[0], "host": hx(host), "host_iend": entries[0][1], "ins": hit})
check("R1.cause", pc == EXP["pseudo_cause"] and pc[0]["ins"][1] == "a3ccd3be6f" and rb(0x6F017823, 1) == CC and (0x6FBED3CC & 0xFF) == 0xCC,
      "伪块成因＝FUN_6f017800 站 " + pc[0]["ins"][0] + " `" + pc[0]["ins"][1] + "`（mov [0x6fbed3cc],eax）的 disp32 最低字节＝目标槽地址 0x6fbed3cc 的最低字节 cc＝指令内字面量·非指令界")
check("R1.prewall", all(int(r[0], 16) >= BLO and rb(int(r[0], 16) - 1, 1) == CC and r[5] >= 1 for r in entries) and rb(0x6F017824 - 1, 1) == CC,
      "35 入口块起点前一字节全为 cc（前界 cc 数≥1）＝但伪块 0x6f017824 起点前一字节亦为 cc＝「块起点落 cc 墙后」单判据不足以定入口·须并核「不被前件走查 extent 覆盖」")
check("R1.blockok", entries[0][7] is False and all(r[7] for r in entries[1:]),
      "原块可解标志＝首块 [0x6f017800,0x6f017823) 被指令内 cc 切短＝不可解（走查 extent 0x6f01782b 越过原块尾）·余 34 块全可解")
starts = [int(r[0], 16) for r in entries]
cls = dict(EXP["wide_class"])
check("R1.class", sorted(R218 + NEW + ARC) == sorted(starts) and len(R218) == 12 and len(NEW) == 15 and len(ARC) == 8 and
      all(cls[hx(s)] == "R218" for s in R218) and all(cls[hx(s)] == "R219" for s in NEW) and all(cls[hx(s)] == "ARC" for s in ARC),
      "35 入口分类＝R218 已录 12（a60／a90／aa0／ab0／ae0／b00／b10／b30／b50／b70／b90／ba0）＋R219 本刀 15＋既档邻件 8（800／860／a00／a40／a50／bb0／bf0／c10）")
for r in entries:
    emit("   " + r[0] + " [" + r[0] + "," + r[1] + ") " + str(r[2]) + "B/" + str(r[3]) + " " + r[4] + " pre_cc " + str(r[5]) + " sha " + r[6][:16] + "… ← " + cls[r[0]])

# ---- 动态 init 表 ----
text = [s for s in secs if s[0] == ".text"][0]
tlo, thi = text[1], text[1] + min(text[2], text[4])
lo = 0x6F950808
while tlo <= u32(lo - 4) < thi:
    lo -= 4
hi = 0x6F950808
while tlo <= u32(hi) < thi:
    hi += 4
tab = [u32(lo + 4 * k) for k in range((hi - lo) // 4)]
init = {"lo": hx(lo), "hi": hx(hi), "n": len(tab), "uniq": len(set(tab))}
check("R1.inittab", init == EXP["inittab"] and len(tab) == 1999 and len(set(tab)) == 1999,
      "动态初始化函数指针表 [" + init["lo"] + "," + init["hi"] + ") 共 " + str(len(tab)) + " 项零重复（R218 全界定界复钉）")
wide_tab = [[hx(s), tab.index(s) if s in tab else -1, hx(lo + 4 * tab.index(s)) if s in tab else None, tab.count(s)] for s in starts]
check("R1.tab", wide_tab == EXP["wide_tab"] and sum(1 for r in wide_tab if r[1] >= 0) == 32 and [r[0] for r in wide_tab if r[1] < 0] == ["0x6f017b30", "0x6f017b50", "0x6f017b70"],
      "35 入口在表 32（各恰 1 项）·不在表 3＝b30／b50／b70（R218 静态死码候选簇·复钉）")
band_idx = sorted(i for i, v in enumerate(tab) if BLO <= v < BHI)
bi = {"min": band_idx[0], "max": band_idx[-1], "n": len(band_idx), "gaps": [i for i in range(band_idx[0], band_idx[-1] + 1) if i not in band_idx],
      "nonband_in_range": [[i, hx(tab[i])] for i in range(band_idx[0], band_idx[-1] + 1) if i not in band_idx]}
check("R1.bandidx", bi == EXP["band_idx"] and bi["min"] == 1836 and bi["max"] == 1868 and bi["n"] == 32 and bi["gaps"] == [1861] and bi["nonband_in_range"] == [[1861, "0x6f017d60"]],
      "带内成员 idx " + str(bi["min"]) + "–" + str(bi["max"]) + " 共 " + str(bi["n"]) + " 项·缺号 " + str(bi["gaps"]) + "＝带外邻件 0x6f017d60")
for r in wide_tab:
    emit("   " + r[0] + " → idx " + (str(r[1]) + "（槽 " + r[2] + "）" if r[1] >= 0 else "不在表"))

# ================= R2 15 登记桩 own-body =================
emit("")
emit("[R2] ②R219 登记桩 15 件 own-body SEQ 全元组转录＋全镜像 E8／E9／dword／jcc 四通道引用普查")
S = {}
for s in NEW:
    f = facts(s)
    S[hx(s)] = f
    check("R2." + hx(s), f == EXP["stubs"][hx(s)], "extent／size·count／kind／前界／体 sha256／SEQ 全元组／四通道 census／call·push·jmp·movimm 钉值／尾 16 字节逐项全符")
    emit("  FUN_" + ("%08x" % s) + " [" + f["start"] + "," + f["iend"] + ") " + str(f["size"]) + "B/" + str(f["count"]) + " " + f["kind"] + " 前界 cc×" + str(f["pre_cc"]) +
         " sha256 " + f["body_sha"] + "｜E8 " + str(len(f["e8"])) + " E9 " + str(len(f["e9"])) + " dw " + sl(f["dw"]) + " jcc " + str(len(f["jcc"])))
    dis_dump(f, "FUN_" + ("%08x" % s), f["count"])
check("R2.census", all(f["e8"] == [] and f["e9"] == [] and f["jcc"] == [] for f in S.values()) and all(len(f["dw"]) == 1 for f in S.values()),
      "15 件全镜像四通道＝E8 直调 0／E9 尾跳 0／jcc rel32 0／dword 引用各恰 1")
slotmap = dict((r[0], r[2]) for r in wide_tab)
check("R2.dweq", all(S[k]["dw"] == [slotmap[k]] for k in S) and all(len(S[k]["dw"]) == 1 for k in S),
      "15 件的唯一 dword 引用站＝各自动态 init 表槽地址（0x6f950810…0x6f950888）＝除表项外全镜像零指针引用")
grp = {}
for s in NEW:
    f = S[hx(s)]
    grp.setdefault((f["size"], f["count"]), []).append(hx(s))
check("R2.forms", sorted(grp) == [(12, 4), (15, 3), (25, 4), (43, 15)] and len(grp[(12, 4)]) == 7 and len(grp[(15, 3)]) == 5 and len(grp[(25, 4)]) == 2 and len(grp[(43, 15)]) == 1,
      "形态分组＝12B/4 纯 atexit 登记桩×7（" + "／".join(x[7:] for x in grp[(12, 4)]) + "）＋15B/3 int→float thunk×5（" + "／".join(x[7:] for x in grp[(15, 3)]) +
      "）＋25B/4 SSE 乘除体×2（" + "／".join(x[7:] for x in grp[(25, 4)]) + "）＋43B/15 四字符 writer×1（" + grp[(43, 15)][0][7:] + "）")
check("R2.atexit", all(S[hx(s)]["calls"] == [["0x%x" % (s + 5), "0x6f77121f"]] for s in NEW if S[hx(s)]["size"] == 12) and
      all(len(S[hx(s)]["pushes"]) == 1 and S[hx(s)]["pushes"][0][1].startswith("0x6f94c") for s in NEW if S[hx(s)]["size"] == 12),
      "7 个 atexit 登记桩同形＝`push <析构体>; call 0x6f77121f〔atexit〕; pop ecx; ret`")

# ================= R3 登记析构体 7 件 =================
emit("")
emit("[R3] ③登记析构体 own-body 7 件＋登记桩 push 站↔析构体 dword 引用恰 1 对合")
D = {}
for s in DT:
    f = facts(s)
    D[hx(s)] = f
    check("R3." + hx(s), f == EXP["dtors"][hx(s)], "extent／size·count／kind／前界／体 sha256／SEQ／四通道 census／call·push 钉值逐项全符")
    emit("  FUN_" + ("%08x" % s) + " [" + f["start"] + "," + f["iend"] + ") " + str(f["size"]) + "B/" + str(f["count"]) + " " + f["kind"] + " 前界 cc×" + str(f["pre_cc"]) +
         " sha256 " + f["body_sha"] + "｜E8 " + str(len(f["e8"])) + " E9 " + str(len(f["e9"])) + " dw " + sl(f["dw"]) + " jcc " + str(len(f["jcc"])))
    dis_dump(f, "FUN_" + ("%08x" % s), f["count"])
pair = []
for s in NEW:
    f = S[hx(s)]
    for a, v in f["pushes"]:
        t = int(v, 16)
        if ALO <= t < AHI:
            df = D[hx(t)]
            pair.append([hx(s), a, hx(t), df["dw"], [int(x, 16) for x in df["dw"]] == [int(a, 16) + 1]])
check("R3.pair", pair == EXP["pair"] and len(pair) == 7 and all(p[4] for p in pair),
      "7 对全对合＝push imm32 站 a 的 dword 引用站＝a+1（imm32 首字节）且全镜像恰 1＝" + "；".join(p[0] + "→" + p[2] for p in pair))
check("R3.forms", D["0x6f94c570"]["size"] == 25 and D["0x6f94c570"]["count"] == 9 and all(D[hx(s)]["size"] == 1 and D[hx(s)]["count"] == 1 and D[hx(s)]["seq"] == [[hx(s), "c3", "ret", ""]] for s in DT[1:]) and
      len(set(D[hx(s)]["body_sha"] for s in DT[1:])) == 1,
      "FUN_6f94c570 25B/9＝静态指针槽释放体·余 6 件＝1B/1 `ret` 空析构（c7e0／c7f0／c800／c810／c820／c830·体 sha256 全同）")
_c5 = census(0x6FBEDA78)
check("R3.c570slot", {"slot": "0x6fbeda78", "e8": [hx(v) for v in _c5[0]], "e9": [hx(v) for v in _c5[1]], "dw": [hx(v) for v in _c5[2]]} == EXP["c570_slot"],
      "槽 0x6fbeda78 全镜像 dword 引用站 " + str(len(_c5[2])) + "（E8／E9 零）＝" + " ".join(hx(v) for v in _c5[2]) + "（sdbhost7 既档 CImVector2.data 槽）")
check("R3.c570tag", cstr(0x6FBB3500) == EXP["c570_tag"] == ".?AUC4Pixel@@" and rb(0x6FBB3500, 48).hex() == EXP["c570_tag_hex"],
      "FUN_6f94c570 push 的标签串 0x6fbb3500＝" + EXP["c570_tag"] + "＝与 R218 槽 0x6fbeda68 释放体同标签（R218 §D 既档）")
check("R3.c570form", D["0x6f94c570"]["calls"] == [["0x6f94c583", "0x6f1205ce"]] and D["0x6f94c570"]["pushes"] == [["0x6f94c579", "0"], ["0x6f94c57b", "-2"], ["0x6f94c57d", "0x6fbb3500"]],
      "FUN_6f94c570＝`mov eax,[0x6fbeda78]; test; je; push 0; push -2; push 0x6fbb3500; push eax; call 0x6f1205ce〔Storm!#403 free 桩〕; ret`＝R218 c5d0／c5f0 同形")

# ================= R4 浮点初始化器 12 件值表 =================
emit("")
emit("[R4] ④浮点初始化器 12 件值表＝R219 七件（bd0／be0／c30／c50／c60／c70／c80）＋R218 既档五件复钉（b90／ba0／bb0／bf0／c10）")
POOL = [0x6F017B90, 0x6F017BA0, 0x6F017BB0, 0x6F017BD0, 0x6F017BE0, 0x6F017BF0, 0x6F017C10, 0x6F017C30, 0x6F017C50, 0x6F017C60, 0x6F017C70, 0x6F017C80]
pool = []
for s in POOL:
    seq = body_facts(s)["seq"]
    dd = [(mn, op) for a, h, mn, op in seq]
    if dd[0][0] == "mov" and dd[0][1].startswith("edx, ") and dd[1][0] == "mov" and dd[1][1].startswith("ecx, "):
        iv = int(dd[0][1].split(", ")[1], 16)
        iv = s32(iv)
        slot = int(dd[1][1].split(", ")[1], 16)
        val = f32(float(iv))
        assert val == float(iv) and dd[2] == ("jmp", "0x6f053b90")
        pool.append([hx(s), "i2f", [iv], [], hx(slot), repr(val), "%08x" % bits(val)])
    else:
        a_va = int(dd[0][1].split("[")[1].split("]")[0], 16)
        opn = dd[1][0]
        b_va = int(dd[1][1].split("[")[1].split("]")[0], 16)
        slot = int(dd[2][1].split("[")[1].split("]")[0], 16)
        A = struct.unpack("<f", rb(a_va, 4))[0]
        Bv = struct.unpack("<f", rb(b_va, 4))[0]
        assert dd[2][0] == "movss" and dd[3][0] == "ret"
        if opn == "mulss":
            val = f32(A * Bv)
        else:
            assert opn == "divss"
            val = div_f32_exact(A, Bv)
        pool.append([hx(s), opn, [hx(a_va), hx(b_va)], [repr(A), repr(Bv)], hx(slot), repr(val), "%08x" % bits(val)])
check("R4.pool", pool == EXP["pool"] and len(pool) == 12, "12 件初始化值机器算得（int→float 助手 0x6f053b90 尾跳形 7＋SSE mulss 4＋divss 1·float32 单次舍入）")
pool_slots = [[r[4], [hex(v) for v in census(int(r[4], 16))[2]]] for r in pool]
check("R4.slots", pool_slots == EXP["pool_slots"], "12 个目标槽的全镜像 dword 引用站逐槽全符")
for r in pool:
    src = ("int(" + str(r[2][0]) + ")") if r[1] == "i2f" else (r[2][0] + "(" + r[3][0] + ") " + r[1] + " " + r[2][1] + "(" + r[3][1] + ")")
    emit("   FUN_" + r[0][2:] + " → [" + r[4] + "] = " + r[5] + "（" + r[6] + "）＝" + src + "｜槽 dword 站 " + str(len(pool_slots[POOL.index(int(r[0], 16))][1])))
R219POOL = [r for r in pool if int(r[0], 16) in NEW]
check("R4.new", [r[4] for r in R219POOL] == ["0x6fbede88", "0x6fbede84", "0x6fbedea0", "0x6fbede78", "0x6fbede7c", "0x6fbede80", "0x6fbede90"] and
      [r[5] for r in R219POOL] == ["-256.0", "128.0", "384.0", "512.0", "512.0", "32.0", "57.295780181884766"] and R219POOL[6][6] == "42652ee1",
      "R219 七槽初值＝[0x6fbede88] −256.0／[0x6fbede84] 128.0／[0x6fbedea0] 384.0／[0x6fbede78] 512.0／[0x6fbede7c] 512.0／[0x6fbede80] 32.0／[0x6fbede90] 57.29578（=float32(1.0/0.01745329238474369)）")

# ================= R5 四字符 writer 三联 =================
emit("")
emit("[R5] ⑤四字符 writer 三联＝'alev'（既档 E-0340⑦）／'glvl'（既档）／'dvar'（R219 新钉）")
cc4 = []
for s in (0x6F017800, 0x6F017A00, 0x6F017830):
    eax, tgt, imm, s4 = rotate43(s)
    cc4.append([hx(s), mask43(s), hx(eax), hx(tgt), hx(imm), s4])
check("R5.cc4", cc4 == EXP["cc4"] and cc4[0][1] == cc4[1][1] == cc4[2][1] and [r[5] for r in cc4] == ["alev", "glvl", "dvar"] and
      [r[3] for r in cc4] == ["0x6fbed3cc", "0x6fbed3d0", "0x6fbed3d4"],
      "三体归一（mov [imm32],eax 的目标 disp32／mov [ebp-4],imm32 的 imm32／字节立即数 imm8 清零）逐字节恒等＝写入 dword／目标槽＝" +
      "；".join(r[5] + "→" + r[3] + "（eax " + r[2] + "·imm " + r[4] + "）" for r in cc4))
cc4_slotdw = []
for t in (0x6FBED3CC, 0x6FBED3D0, 0x6FBED3D4):
    e8, e9, d = census(t)
    cc4_slotdw.append([hx(t), [hex(v) for v in d], [hex(v) for v in e8], [hex(v) for v in e9]])
check("R5.slotdw", cc4_slotdw == EXP["cc4_slotdw"] and [len(r[1]) for r in cc4_slotdw] == [2, 2, 1] and all(r[2] == [] and r[3] == [] for r in cc4_slotdw),
      "三槽全镜像 dword 引用站＝'alev' 2（0x6f017823 写站＋0x6f6dd787）／'glvl' 2（0x6f017a23 写站＋0x6f6dd7c7）／'dvar' 1（0x6f017853 写站·零读站）·E8／E9 零")
cc4h = []
for t, ssites in ((0x6FBED3CC, [0x6F6DD787]), (0x6FBED3D0, [0x6F6DD7C7])):
    for s in ssites:
        H = host_of3(s)
        assert H is not None, hx(s)
        st, ins, iend, size, cnt, pre = H
        cc4h.append([hx(t), hx(s), hx(st), hx(iend), size, cnt, pre, hx(ins[0]), ins[2], ins[3]])
check("R5.hosts", cc4h == EXP["cc4_hosts"] and [r[4] for r in cc4h] == [56, 56],
      "'alev'／'glvl' 槽他域读站宿主＝FUN_6f6dd780 [.,0x6f6dd7b8) 56B/16 ／ FUN_6f6dd7c0 [.,0x6f6dd7f8) 56B/16（孪生 reader·wsim-ev33 C5 域·E-0340⑦）")

# ================= R6 余力⑥ 两件 own-body =================
emit("")
emit("[R6] ⑥余力＝R218 沿留⑥两件 own-body（非同形 multi 7／dw-only 11 中零在档两件·交接待核值以机械重解为准）")
O = {}
for tag, s in (("N7270", 0x6F2D7270), ("N6880", 0x6F7F6880)):
    f = facts(s)
    vt = [vt_of(v) for v in [int(q, 16) for q in f["dw"]]]
    hosts = []
    for kind in ("e8", "e9"):
        for q in f[kind]:
            H = host_of3(int(q, 16))
            assert H is not None, (tag, q)
            st, ins, iend, size, cnt, pre = H
            hosts.append([kind, q, hx(st), hx(iend), size, cnt, pre, hx(ins[0]), ins[2], ins[3]])
    O[tag] = {"f": f, "vt": vt, "hosts": hosts}
    check("R6." + tag, f == EXP["opt6"][tag]["f"] and vt == EXP["opt6"][tag]["vt"] and hosts == EXP["opt6"][tag]["hosts"],
          "extent／size·count／kind／前界／体 sha256／SEQ 全元组／四通道 census／钉值＋caller 站宿主 extent 包含核逐项全符")
    emit("  FUN_" + ("%08x" % s) + " [" + f["start"] + "," + f["iend"] + ") " + str(f["size"]) + "B/" + str(f["count"]) + " " + f["kind"] + " 前界 cc×" + str(f["pre_cc"]) +
         " sha256 " + f["body_sha"] + "｜E8 " + sl(f["e8"]) + " E9 " + sl(f["e9"]) + " dw " + sl(f["dw"]) + " jcc " + str(len(f["jcc"])))
    dis_dump(f, "FUN_" + ("%08x" % s), f["count"])
    for h in hosts:
        emit("   caller 站 " + h[1] + "（" + h[0] + "）∈ [" + h[2] + "," + h[3] + ") " + str(h[4]) + "B/" + str(h[5]) + " 前界 cc×" + str(h[6]) + "＝`" + h[8] + " " + h[9] + "`")
check("R6.N7270.vt", O["N7270"]["f"]["size"] == 18 and O["N7270"]["f"]["count"] == 7 and O["N7270"]["vt"] == [EXP["opt6"]["N7270"]["vt"][0]] and
      O["N7270"]["vt"][0]["idx"] == 27 and O["N7270"]["vt"][0]["name"] == ".?AVCModelCinematic@@" and O["N7270"]["vt"][0]["base"] == "0x6f984bbc" and
      u32(0x6F984BBC + 4 * 27) == 0x6F2D7270,
      "FUN_6f2d7270 18B/7＝CModelCinematic 虚表 0x6f984bbc slot27 成员（唯一 dword 引用＝槽 0x6f984c28·E8／E9／jcc 零）＝交接待核值一致")
check("R6.N7270.body", O["N7270"]["f"]["calls"] == [["0x6f2d7275", "0x6f2ee650"]] and O["N7270"]["f"]["pushes"] == [["0x6f2d7271", "0"]] and
      O["N7270"]["f"]["jmps"] == [["0x6f2d727d", "0x6f0a3540"]] and u32(0x6F9832A8 + 4 * 27) == 0x6F0A3540,
      "体＝`push esi; push 0; mov esi,ecx; call 0x6f2ee650; mov ecx,esi; pop esi; jmp 0x6f0a3540`＝先调 FUN_6f2ee650(this,0)〔e0279 站级在档＝FUN_6f33d940 按类停播体 caller 之一〕再尾跳 0x6f0a3540＝CMinimapImage 虚表 0x6f9832a8 slot27 成员〔e0070-family-overrides 在档〕")
check("R6.N6880.chan", len(O["N6880"]["f"]["e8"]) == 1 and len(O["N6880"]["f"]["e9"]) == 1 and O["N6880"]["f"]["dw"] == [] and O["N6880"]["f"]["jcc"] == [] and
      O["N6880"]["f"]["size"] == 52 and O["N6880"]["f"]["count"] == 15,
      "FUN_6f7f6880 52B/15＝E8＋E9 双通道（R217「multi」通道之一）·dword／jcc 零＝交接待核值一致")
check("R6.N6880.body", O["N6880"]["f"]["calls"] == [["0x6f7f6892", "0x6f1205ce"], ["0x6f7f68a6", "0x6f1205ce"]] and
      O["N6880"]["f"]["pushes"] == [["0x6f7f6881", "0"], ["0x6f7f6885", "0x3cb"], ["0x6f7f688a", "0x6fa640bc"], ["0x6f7f6897", "0"], ["0x6f7f6899", "0x3cc"], ["0x6f7f689e", "0x6fa640bc"]] and
      cstr(0x6FA640BC) == EXP["n6880_str"] == "parser.cpp" and rb(0x6FA640BC, 16).hex() == EXP["n6880_str_hex"],
      "体＝双槽释放＝`[this+0xc]→Storm!#403 free 桩 0x6f1205ce(ptr,'parser.cpp'〔0x6fa640bc〕,0x3cb,0)`＋`[this+0x10]→free(ptr,'parser.cpp',0x3cc,0)`→`[this+0xc]=0`（[this+0x10] 不置零）")
# ---- N6880 E9 站宿主链＝EH unwind funclet→FuncInfo→SEH handler 体→属主函数 ----
FI, UMAP, STUB, PAR = 0x6FB4CFF8, 0x6FB4CFE8, 0x6F939C06, 0x6F7EA210
fc = facts(0x6F939BF0)
check("R6.funclet", fc == EXP["funclet"] and fc["seq"] == [["0x6f939bf0", "8d8d7cfeffff", "lea", "ecx, [ebp - 0x184]"], ["0x6f939bf6", "e985ccebff", "jmp", "0x6f7f6880"]] and
      O["N6880"]["hosts"][1][2] == "0x6f939bf0" and O["N6880"]["hosts"][1][1] == "0x6f939bf6",
      "E9 站 0x6f939bf6 ∈ EH unwind funclet [0x6f939bf0,0x6f939bfb) 11B/2＝`lea ecx,[ebp-0x184]; jmp 0x6f7f6880`（父帧局部对象析构 funclet·前界 cc×13·无标准序言）")
funcinfo = {"va": hx(FI), "magic": "%08x" % u32(FI), "max_state": u32(FI + 4), "unwind_map": hx(u32(FI + 8)), "n_try": u32(FI + 12),
            "entries": [[s32(u32(UMAP + 8 * k)), hx(u32(UMAP + 8 * k + 4))] for k in range(u32(FI + 4))]}
check("R6.funcinfo", funcinfo == EXP["funcinfo"] and funcinfo["magic"] == "19930522" and funcinfo["max_state"] == 2 and funcinfo["unwind_map"] == "0x6fb4cfe8" and
      funcinfo["entries"] == [[-1, "0x6f939bf0"], [0, "0x6f939bfb"]],
      "FuncInfo 0x6fb4cff8（magic 0x19930522·maxState 2·try 块 0）unwind map 0x6fb4cfe8 两项＝{−1→0x6f939bf0}／{0→0x6f939bfb}")
f2 = facts(0x6F939BFB)
check("R6.funclet2", f2 == EXP["funclet2"] and f2["seq"] == [["0x6f939bfb", "8d8dc8feffff", "lea", "ecx, [ebp - 0x138]"], ["0x6f939c01", "e9baefeaff", "jmp", "0x6f7e8bc0"]],
      "同表第二 unwind funclet 0x6f939bfb 11B/2＝`lea ecx,[ebp-0x138]; jmp 0x6f7e8bc0`（同属主·另一局部对象）")
es = facts(STUB)
check("R6.ehstub", es == EXP["ehstub"] and es["size"] == 40 and es["count"] == 10 and es["seq"][-2] == ["0x6f939c24", "b8f8cfb46f", "mov", "eax, 0x6fb4cff8"] and
      es["seq"][-1] == ["0x6f939c29", "e90676e3ff", "jmp", "0x6f771234"] and census(STUB)[2] == [0x6F7EA216],
      "SEH handler 体 0x6f939c06 [.,0x6f939c2e) 40B/10＝`mov edx,[esp+8]→双 cookie 核（call 0x6f771125×2）→mov eax,0x6fb4cff8→jmp 0x6f771234`·全镜像唯一引用站 0x6f7ea216")
dis_dump(es, "FUN_6f939c06", 10)
H = host_of3(0x6F7EA216)
st_, ins_, iend_, size_, cnt_, pre_ = H
esref = {"site": "0x6f7ea216", "host": hx(st_), "iend": hx(iend_), "size": size_, "count": cnt_, "ins": [hx(ins_[0]), ins_[1], ins_[2], ins_[3]]}
check("R6.ehstubref", st_ == PAR and ins_[0] == 0x6F7EA215 and esref == EXP["ehstub_ref"],
      "引用站 0x6f7ea216＝`push 0x6f939c06`（站 0x6f7ea215）∈ FUN_6f7ea210 序言＝SEH handler 登记")
_rva = u32(0x6F94E480)
_hn = base + _rva
iat = {"slot": hx(0x6F94E480), "bound": "%08x" % _rva, "hint": struct.unpack("<H", rb(_hn, 2))[0], "name": cstr(_hn + 2, 64), "name_hex": rb(_hn, 32).hex()}
check("R6.iat", iat == EXP["iat"] and iat["name"] == "__CxxFrameHandler3" and iat["hint"] == 372 and iat["bound"] == "00b5584e",
      "0x6f771234＝`jmp [0x6f94e480]` IAT thunk＝Hint/Name RVA 0xb5584e·hint 372·__CxxFrameHandler3（e0278 R543 既档定谳一致·本窗机器复读）")
ehp = [[hx(a), h, m, o] for a, h, m, o in decode_win(0x6F771234, 0x6F77123A)]
check("R6.ehprolog", ehp == EXP["ehprolog"]["seq"] and ehp == [["0x6f771234", "ff2580e4946f", "jmp", "dword ptr [0x6f94e480]"]], "IAT thunk 6B own-body")
pf = facts(PAR)
pseq = dict((int(r[0], 16), r) for r in pf["seq"])
psites = {"e8_call": pseq[0x6F7EA36A], "stub_ref": [pseq.get(0x6F7EA215), pseq.get(0x6F7EA216)]}
check("R6.parent", pf == EXP["parent"] and psites == EXP["parent_sites"] and pf["size"] == 381 and pf["count"] == 103 and
      len(pf["e8"]) == 1 and pf["e9"] == [] and O["N6880"]["hosts"][0][2] == "0x6f7ea210" and O["N6880"]["hosts"][0][1] == "0x6f7ea36a",
      "属主 FUN_6f7ea210 [0x6f7ea210,0x6f7ea38d) 381B/103＝体内站 0x6f7ea36a 直调 FUN_6f7f6880（正常路径）＋序言站 0x6f7ea215 `push 0x6f939c06` 登记 SEH handler（自身 E8 引用 1／E9 0／dw 0）＝**FUN_6f7f6880 两 caller 站同属 FUN_6f7ea210**")
check("R6.N6880.own", census(0x6F7F6880)[0] == [0x6F7EA36A] and census(0x6F7F6880)[1] == [0x6F939BF6],
      "FUN_6f7f6880 进入通道定谳＝E8 直调 1（FUN_6f7ea210 体内站 0x6f7ea36a）＋E9 尾跳 1（其 unwind funclet 0x6f939bf0）")
check("R6.N7270.join", (facts(0x6F2EE650, seq=False), facts(0x6F0A3540, seq=False)) == (EXP["n7270_join"]["callee_facts"], EXP["n7270_join"]["tail_facts"]),
      "callee FUN_6f2ee650 [.,0x6f2ee682) 50B/15 ／ 尾跳靶 FUN_6f0a3540 [.,0x6f0a3583) 67B/24 extent 复钉（own-body 按需·不重录）")

# ================= R7 既档邻件 8 件复钉 =================
emit("")
emit("[R7] ⑦既档邻件 8 件 extent／四通道复钉（引用即闭·不重录 SEQ）")
nb = {}
for s in ARC:
    nb[hx(s)] = facts(s, seq=False)
    emit("   " + hx(s) + " [" + nb[hx(s)]["start"] + "," + nb[hx(s)]["iend"] + ") " + str(nb[hx(s)]["size"]) + "B/" + str(nb[hx(s)]["count"]) + " " + nb[hx(s)]["kind"] +
         " 前界 cc×" + str(nb[hx(s)]["pre_cc"]) + "｜E8 " + str(len(nb[hx(s)]["e8"])) + " E9 " + str(len(nb[hx(s)]["e9"])) + " dw " + str(len(nb[hx(s)]["dw"])) + " jcc " + str(len(nb[hx(s)]["jcc"])))
check("R7.neighbors", nb == EXP["neighbors"] and len(nb) == 8, "8 件 extent／kind／前界／体 sha256／四通道 census／call·push·jmp·movimm 钉值逐件全符")

# ================= 叙事与收尾 =================
emit("")
emit("  既档 join＝R218 增补八十四（登记桩带真界 11 块·atexit 析构体 c5b0／c5d0／c5f0／c7b0／c7c0／c7d0·动态 init 表全界 1999 项·b90／ba0／bb0／bf0／c10 浮点初始化器既档五件·b30／b50／b70 不在表死簇）＋E-0340⑦／wsim-ev33 C5（'alev'／'glvl' writer 与槽 0x6fbed3cc／0x6fbed3d0·reader 孪生 0x6f6dd780／0x6f6dd7c0）＋E-0327／e0328／e0250g／blight-ev2（[0x6fbede70]／[0x6fbede74] 128.0f／64.0f 助手 0x6f053b90）＋e0300 早节（[0x6fbede6c] 写方 0x6f017bb0＝−256.0f 十读站）＋e0254（DAT_6fbede80 十二站·含 0x6f017c75 int→float thunk 站级「零引用死件」）＋sdbhost7（CImVector2.data 槽 0x6fbeda78）＋E-0279／E-0333（atexit 0x6f77121f）＋e0053 事实⑧（Storm!#403 free 桩 0x6f1205ce）＋e0099／e0278 R543（cookie 核 0x6f771125 与 __CxxFrameHandler3 IAT thunk 0x6f771234）＋e0070-family-overrides（CMinimapImage slot27＝0x6f0a3540）＋e0279（0x6f2ee650＝FUN_6f33d940 停播体 caller 之一）＝零重证")
emit("  方法注记＝cc 界分块定入口须双判据＝①块起点前一字节为 cc（带下界不切体）②块起点不被更早入口的线性走查 extent 覆盖（指令内 cc 字面量切出的伪块·本刀 0x6f017824＝'alev' writer 目标槽地址 0x6fbed3cc 最低字节形）；push imm32 站 a 的 dword 引用站在 a+1；caller 站宿主回扫遇无序言块（EH unwind funclet）须走 FuncInfo→SEH handler 体→属主函数序言 push 站三跳归容")
emit("  勘正候选一笔（历史节原文不回改·本节正引）＝e0254「B8 站 1（0x6f017c75＝…int→float thunk，零引用死件）」措辞精化候选＝该站属 FUN_6f017c70 [.,0x6f017c7f) 15B/3 int→float thunk·在动态 init 表 idx 1858（槽 0x6f950860）＝装载期动态初始化在表件（「零引用」仅指 E8／E9 直调零·表项引用 1）·归 e0254 域窗裁定·本窗零代修")
emit("  沿留移交（第 220 轮起·按需域窗）＝①R218 沿留②死簇运行期判别（池对象死簇 83 桩＋83 atexit thunk·归他机）②R218 沿留③三静态池对象元素类型业务名（归其域窗）③R218 沿留④MinimapIconArtCache 元素 16B 布局写方（E-0329 域）④R218 沿留⑤同形 156 体两 call 目标逐族 own-body（按需）⑤R218 沿留⑦静态指针槽 0x6fbedb60／0x6fbeda68 写方普查（按需）⑥本刀新增＝7 个 float 目标槽读方（含取址传参）语义 {0x6fbede88 写 1＋读 1／0x6fbede84 写 1＋读 2／0x6fbedea0 写 1＋读 1／0x6fbede90 写 1＋读 1／0x6fbede78·0x6fbede7c 仅写站（零读站）／0x6fbede80 写 1＋其余 11 站（e0254 既档）}（terrain／blight 域窗）＋'dvar' 槽 0x6fbed3d4 零读站＝fourcc 业务名（field 常量域窗）＋FUN_6f2ee650／0x6f0a3540 own-body（按需）＋FUN_6f7e8bc0（第二 unwind funclet 靶·按需）＋FUN_6f7ea210 own-body 381B/103（e0211 域 raw 在档·按需）＋CModelCinematic 虚表 0x6f984bbc 全槽 join（CModelCinematic 域窗·按需）＝承原样＝R217 沿留②④＋R215③④⑤＋R214②③＋R213③⑥＋R212②③④＋R211④＋R209⑤＋R208④⑤⑥＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R218 沿留①⑥就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R219 节「R218 沿留①⑥就此闭合」句核落库＝提交后收班")
emit("")
emit("")
emit("TOTAL " + str(len(CHECKS)) + "  PASS " + str(sum(1 for _, ok in CHECKS if ok)) + "  FAIL "
     + str(sum(1 for _, ok in CHECKS if not ok)))
print(NL.join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED" + NL)
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print("summary written: " + path + " (" + str(len(payload)) + " bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = (NL.join(EMIT_LINES) + NL).encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF", hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
