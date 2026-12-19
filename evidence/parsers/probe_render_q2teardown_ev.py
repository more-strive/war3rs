# -*- coding: utf-8 -*-
# R243 探针（RENDER-Q2TEARDOWN-EV·probe_render_q2teardown_ev.py）：R242 写码窗沿留未决四件＋R241 取证沿留静态件
# ＝A U2 eh 迭代器族 own-body 七体＋体内逐元素序（eh vector constructor iterator 正序／destructor iterator 逆序）
# ＝B U3 atexit 原语 own-body 与 exit 期遍历体（__onexit／MSVCR120!__dllonexit／__doexit 逆序环／DLL 入口点）
# ＝C U5 回调体尾 6 条逐条 SEQ 补钉（十回调完整 22 条＋模板归一）
# ＝D U6 SEH scope 入口体语义（13 handler 七条形＋FuncInfo 26＋unwind funclet 52＋构造/析构状态对称）
# ＝E +8 armed 写方谱静态面（栈上租约元素属主样本＋取槽原语三实例读方谱＋写站形普查带界负结论）
# ＝F 0x6f157040/100/1f0/1e0 四原语 own-body＋一层 callee；G E-0071 池原语四体深层（R241 注记十三③ 叙述勘正候选）
# ＝零桥 capstone＋PE 直读；PIN=builder gen_probe.py 自 Game.dll 机读机械注入（零手抄数字·站标签表同源查询）；
#   --write 双跑＋--check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2teardown-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

# ==== helpers（builder 同源注入·两侧同函数同口径）====
# ==== q2t helpers（builder 与探针同源注入·两侧同函数同口径）====
import hashlib
import struct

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


def i32(v):
    return v - 0x100000000 if v & 0x80000000 else v


def r32(va):
    o = va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


def cstr(va, maxlen=64):
    o = va2off(secs, va)
    if o is None:
        return None
    return data[o:o + maxlen].split(b"\0", 1)[0].decode("latin-1")


def rva2off(rva):
    for _, sva, vs, ro, rs in secs:
        if sva - base <= rva < sva - base + max(vs, rs):
            return ro + (rva - (sva - base))
    return None


def parse_imports():
    """IAT 槽 VA -> 'DLL!Name'（绑定前 file dword＝Hint/Name RVA；0x80000000 旗＝序号导入）。"""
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


def pe_entry():
    e = struct.unpack_from("<I", data, 0x3C)[0]
    opt = e + 24
    return base + struct.unpack_from("<I", data, opt + 16)[0], struct.unpack_from("<H", data, opt + 2)[0]


def _text():
    for nm, sva, vs, ro, rs in secs:
        if nm == ".text":
            return sva, data[ro:ro + min(vs, rs)]
    raise RuntimeError("no .text")


def walk(start, cap=40000, jmax_skip_jmp=False):
    """线性走查到 cc 墙（口径沿 probe_render_q2band7_ev.py）。"""
    seq = []
    va = start
    jmax = 0
    rets = []
    while True:
        b = rb(va, 16)
        if b is None or len(b) < 1:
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


def body_walk(start):
    seq, iend, kind, jmax, rets = walk(start)
    size = iend - start
    return {"start": start, "end": iend, "size": size, "insns": len(seq), "kind": kind,
            "rets": rets, "sha": hashlib.sha256(rb(start, size)).hexdigest(), "seq": seq}


def window(st, en):
    """定窗线性解码 [st,en)（不早停·遇 cc/oob/坏解码即止）。"""
    out = []
    cur = st
    while cur < en:
        b = rb(cur, 16)
        if not b or b[0] == 0xCC:
            break
        try:
            ins = next(md.disasm(b, cur))
        except StopIteration:
            break
        out.append((ins.address - st, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        cur += ins.size
    return out, cur


def body_window(st, en):
    seq, cur = window(st, en)
    assert cur == en, "定窗未达窗尾 %s..%s（止于 %s）" % (hx(st), hx(en), hx(cur))
    return {"start": st, "end": en, "size": en - st, "insns": len(seq), "kind": "window",
            "rets": [x[0] for x in seq if x[2] == "ret"], "sha": hashlib.sha256(rb(st, en - st)).hexdigest(),
            "seq": seq}


def funclet(st, n=0x60):
    """funclet 定窗：解码到首条 ret 或 E9 外跳（含）。"""
    seq, _ = window(st, st + n)
    cut = next((i for i, x in enumerate(seq) if x[2] == "ret" or (x[2] == "jmp" and x[3].startswith("0x"))),
               len(seq) - 1)
    seq = seq[:cut + 1]
    size = sum(len(x[1]) // 2 for x in seq)
    return {"start": st, "end": st + size, "size": size, "insns": len(seq), "kind": "funclet",
            "sha": sha_of(st, size), "seq": seq}


def sha_of(va, n):
    return hashlib.sha256(rb(va, n)).hexdigest()


def funcinfo(fi):
    """__CxxFrameHandler3 FuncInfo（9 字段）＋逐条 unwind {toState, action funclet}。"""
    d = [r32(fi + 4 * i) for i in range(9)]
    assert d[0] in (0x19930520, 0x19930521, 0x19930522), "FuncInfo magic %08x@%s" % (d[0], hx(fi))
    unw = []
    for s in range(d[1]):
        unw.append({"to": i32(r32(d[2] + 8 * s)), "action": funclet(r32(d[2] + 8 * s + 4))})
    return {"fi": fi, "fields": d, "unwind": unw}


def seh_handler(sc):
    """__ehhandler$ 七条形定窗 27B；返回体与 FuncInfo 地址。"""
    b = body_window(sc, sc + 27)
    fi = int([x for x in b["seq"] if x[2] == "mov" and x[3].startswith("eax, 0x")][0][3].split(", ")[1], 16)
    return {"handler": b, "fi": fi}


_TB = None


def _tb():
    global _TB
    if _TB is None:
        _TB = _text()
    return _TB


def dw_sites(target):
    """.text 内 dword 字节形站（地址＝needle 首字节）。"""
    TVA, TBLOB = _tb()
    needle = struct.pack("<I", target)
    out = []
    j = TBLOB.find(needle)
    while j >= 0:
        out.append(TVA + j)
        j = TBLOB.find(needle, j + 1)
    return out


def dw_all(target):
    """全镜像 dword 站（分节）。"""
    out = {}
    for nm, sva, vs, ro, rs in secs:
        blob = data[ro:ro + min(vs, rs)]
        needle = struct.pack("<I", target)
        hs = []
        j = blob.find(needle)
        while j >= 0:
            hs.append(sva + j)
            j = blob.find(needle, j + 1)
        if hs:
            out[nm] = hs
    return out


def e8_sites(target):
    """E8 字节形站（rel32 目标==target；含指令内假阳·与在档探针同口径）。"""
    TVA, TBLOB = _tb()
    out = []
    i = TBLOB.find(b"\xe8")
    n = len(TBLOB)
    while 0 <= i < n - 5:
        if TVA + i + 5 + struct.unpack_from("<i", TBLOB, i + 1)[0] == target:
            out.append(TVA + i)
        i = TBLOB.find(b"\xe8", i + 1)
    return out


def e9_sites(target):
    TVA, TBLOB = _tb()
    out = []
    i = TBLOB.find(b"\xe9")
    n = len(TBLOB)
    while 0 <= i < n - 5:
        if TVA + i + 5 + struct.unpack_from("<i", TBLOB, i + 1)[0] == target:
            out.append(TVA + i)
        i = TBLOB.find(b"\xe9", i + 1)
    return out


def census(target, keep=8):
    e8, e9, dw = e8_sites(target), e9_sites(target), dw_sites(target)
    return {"target": target, "e8": len(e8), "e9": len(e9), "dw": len(dw),
            "e8_sites": sorted(e8) if len(e8) <= keep else None,
            "e9_sites": sorted(e9) if len(e9) <= keep else None,
            "dw_sites": sorted(dw) if len(dw) <= keep else None}


def ops(body, mnem=None, op=None):
    """SEQ 内 (off) 列表：按助记符/op_str 精确或子串（op 以 '*' 包界＝子串）筛选。"""
    out = []
    for off, h, m, o in body["seq"]:
        if mnem is not None and m != mnem:
            continue
        if op is not None:
            if op.startswith("*") and op.endswith("*"):
                if op[1:-1] not in o:
                    continue
            elif o != op:
                continue
        out.append(off)
    return out


def sub_op(body, needle):
    """SEQ 内 op_str 含 needle 的 (off, mnem, op) 列表。"""
    return [(off, m, o) for off, h, m, o in body["seq"] if needle in o]


def compact_seq(seq):
    """SEQ 紧凑编码（PIN 注入用）：每条 `off|hex|mnem|op` 以 \\n 连接的单字符串。"""
    assert all("|" not in x[3] and "\n" not in x[3] for x in seq)
    return "\n".join("%d|%s|%s|%s" % x for x in seq)


def expand_seq(s):
    """compact_seq 逆变换 → [(off, hex, mnem, op)] 元组列表。"""
    if not s:
        return []
    out = []
    for line in s.split("\n"):
        off, h, m, o = line.split("|", 3)
        out.append((int(off), h, m, o))
    return out


def writeform_census():
    """.text 内 [reg+8] 写站形字节形计数（字节形扫描·含指令内假阳·带界口径）。"""
    TVA, TBLOB = _tb()
    regs = ("eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
    per = {}
    for hi in range(8):
        for lo in (0, 1, 2, 3, 5, 6, 7):
            per["mov [%s+8],%s" % (regs[lo], regs[hi])] = TBLOB.count(bytes([0x89, (hi << 3) | 0x40 | lo, 0x08]))
    return {"mov_reg_sum": sum(per.values()), "mov_reg_top": sorted(per.items(), key=lambda kv: -kv[1])[:6],
            "mov_imm32": sum(TBLOB.count(bytes([0xC7, 0x40 | lo, 0x08])) for lo in (0, 1, 2, 3, 5, 6, 7)),
            "incdec": sum(TBLOB.count(bytes([0xFF, m << 3 | 0x40 | lo, 0x08])) for m in (0, 1)
                          for lo in (0, 1, 2, 3, 5, 6, 7))}


def norm_seq(body, mask_ops=("call", "jmp")):
    """模板归一：call/jmp rel32 站（5 字节指令）hex 置零；跳转目标 op 置空。"""
    out = []
    for off, h, m, o in body["seq"]:
        if m in mask_ops and len(h) == 10 and o.startswith("0x"):
            out.append((off, h[:2] + "00" * 4, m, ""))
        elif m in JCC and o.startswith("0x"):
            out.append((off, h, m, "@%+d" % (int(o, 16) - (body["start"] + off))))
        else:
            out.append((off, h, m, o))
    return out
# ==== end helpers ====

FAILS = []
CHECKS = [0]


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    sys.stdout.write(s + NL)


def hx(v):
    return "0x%08x" % v


PIN = PIN = {
 'S': {
     'entry': 1870076170,
     'linker': 12,
     'pre_slot': 0,
     'init_lo': 1872030552,
     'init_hi': 1872038548,
     'init_n': 1999,
     'init_uniq': 1999,
     'xi': [0, 0, 1870075584, 1870074170, 1870078458, 0],
     'xi_e': [0, 1870075584, 1870074170, 1870078458],
     'xi_e_lo': 1872038552,
     'xi_e_hi': 1872038568,
     'initterm_lo': 1872030548,
     'tag_str': 'CDataAllocator.cpp',
     'tag_rva': 1952531523,
     'storm401_iat': 'Storm.dll!#401',
     'storm403_iat': 'Storm.dll!#403',
     'free_tag': '.?AUFileRequestUser@BattleNetChat@BattleNet@@',
     'farm_counts': {
         'ins': 13,
         'del_e8': 13,
         'del_e9': 26,
         'lctor': 13,
         'ldtor': 52,
        },
    },
 'bodies': {
     'eh_ctor_iter': {
         'start': 1870076596,
         'end': 1870076668,
         'size': 72,
         'insns': 23,
         'kind': 'ret_true_pad',
         'rets': [69],
         'sha': 'f83def7d2f4a98d46c5febf19f962369c633d7c0a8a8f776863f9c9a5aa8464a',
         'seq': '0|6a10|push|0x10\n2|68e089b46f|push|0x6fb489e0\n7|e8f0080000|call|0x6f7723b0\n12|33f6|xor|esi, esi\n14|8975e4|mov|dword ptr [ebp - 0x1c], esi\n17|8975e0|mov|dword ptr [ebp - 0x20], esi\n20|8975fc|mov|dword ptr [ebp - 4], esi\n23|3b7510|cmp|esi, dword ptr [ebp + 0x10]\n26|7d12|jge|0x6f771ae2\n28|8b4d08|mov|ecx, dword ptr [ebp + 8]\n31|ff5514|call|dword ptr [ebp + 0x14]\n34|8b450c|mov|eax, dword ptr [ebp + 0xc]\n37|014508|add|dword ptr [ebp + 8], eax\n40|46|inc|esi\n41|8975e4|mov|dword ptr [ebp - 0x1c], esi\n44|ebe9|jmp|0x6f771acb\n46|33c0|xor|eax, eax\n48|40|inc|eax\n49|8945e0|mov|dword ptr [ebp - 0x20], eax\n52|c745fcfeffffff|mov|dword ptr [ebp - 4], 0xfffffffe\n59|e80e000000|call|0x6f771b02\n64|e8fc080000|call|0x6f7723f5\n69|c21400|ret|0x14',
        },
     'eh_ctor_guard': {
         'start': 1870076674,
         'end': 1870076694,
         'size': 20,
         'insns': 8,
         'kind': 'ret_true_pad',
         'rets': [19],
         'sha': 'ce9c47076620edcee828071a45d03d6b220d1369882d54ed8d540ac7931b3443',
         'seq': '0|85c0|test|eax, eax\n2|750f|jne|0x6f771b15\n4|ff7518|push|dword ptr [ebp + 0x18]\n7|56|push|esi\n8|ff750c|push|dword ptr [ebp + 0xc]\n11|ff7508|push|dword ptr [ebp + 8]\n14|e889000000|call|0x6f771b9e\n19|c3|ret|',
        },
     'eh_ctor_unwind': {
         'start': 1870076830,
         'end': 1870076924,
         'size': 94,
         'insns': 27,
         'kind': 'ret_true_pad',
         'rets': [70, 91],
         'sha': '1c475301165d40f9479476d757ddd9c00f695dbfc88c5c3f32e5d8148b3d1577',
         'seq': '0|6a14|push|0x14\n2|68208ab46f|push|0x6fb48a20\n7|e806080000|call|0x6f7723b0\n12|8365fc00|and|dword ptr [ebp - 4], 0\n16|ff4d10|dec|dword ptr [ebp + 0x10]\n19|783a|js|0x6f771bed\n21|8b4d08|mov|ecx, dword ptr [ebp + 8]\n24|2b4d0c|sub|ecx, dword ptr [ebp + 0xc]\n27|894d08|mov|dword ptr [ebp + 8], ecx\n30|ff5514|call|dword ptr [ebp + 0x14]\n33|ebed|jmp|0x6f771bae\n35|8b45ec|mov|eax, dword ptr [ebp - 0x14]\n38|8945e4|mov|dword ptr [ebp - 0x1c], eax\n41|8b45e4|mov|eax, dword ptr [ebp - 0x1c]\n44|8b00|mov|eax, dword ptr [eax]\n46|8945e0|mov|dword ptr [ebp - 0x20], eax\n49|8b45e0|mov|eax, dword ptr [ebp - 0x20]\n52|813863736de0|cmp|dword ptr [eax], 0xe06d7363\n58|740b|je|0x6f771be5\n60|c745dc00000000|mov|dword ptr [ebp - 0x24], 0\n67|8b45dc|mov|eax, dword ptr [ebp - 0x24]\n70|c3|ret|\n71|e8aa0a0000|call|0x6f772694\n76|8b65e8|mov|esp, dword ptr [ebp - 0x18]\n79|c745fcfeffffff|mov|dword ptr [ebp - 4], 0xfffffffe\n86|e8fc070000|call|0x6f7723f5\n91|c21000|ret|0x10',
        },
     'eh_dtor_iter': {
         'start': 1870076694,
         'end': 1870076777,
         'size': 83,
         'insns': 27,
         'kind': 'ret_true_pad',
         'rets': [80],
         'sha': '753d84a29b214972de80f051c9a058b3ed96dbcd6ad6082c305f4f5aa223c4a9',
         'seq': '0|6a0c|push|0xc\n2|68008ab46f|push|0x6fb48a00\n7|e88e080000|call|0x6f7723b0\n12|8365e400|and|dword ptr [ebp - 0x1c], 0\n16|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]\n19|8bc3|mov|eax, ebx\n21|8b7d10|mov|edi, dword ptr [ebp + 0x10]\n24|0fafc7|imul|eax, edi\n27|8b7508|mov|esi, dword ptr [ebp + 8]\n30|03f0|add|esi, eax\n32|897508|mov|dword ptr [ebp + 8], esi\n35|8365fc00|and|dword ptr [ebp - 4], 0\n39|4f|dec|edi\n40|897d10|mov|dword ptr [ebp + 0x10], edi\n43|780c|js|0x6f771b4f\n45|2bf3|sub|esi, ebx\n47|897508|mov|dword ptr [ebp + 8], esi\n50|8bce|mov|ecx, esi\n52|ff5514|call|dword ptr [ebp + 0x14]\n55|ebee|jmp|0x6f771b3d\n57|33c0|xor|eax, eax\n59|40|inc|eax\n60|8945e4|mov|dword ptr [ebp - 0x1c], eax\n63|c745fcfeffffff|mov|dword ptr [ebp - 4], 0xfffffffe\n70|e814000000|call|0x6f771b75\n75|e88f080000|call|0x6f7723f5\n80|c21000|ret|0x10',
        },
     'eh_dtor_guard': {
         'start': 1870076789,
         'end': 1870076805,
         'size': 16,
         'insns': 8,
         'kind': 'ret_seamless_prologue',
         'rets': [15],
         'sha': '79d17223bd98f4f412432fb27d08a6738e37107d6f5d34393ed83279ce8f3e1c',
         'seq': '0|85c0|test|eax, eax\n2|750b|jne|0x6f771b84\n4|ff7514|push|dword ptr [ebp + 0x14]\n7|57|push|edi\n8|53|push|ebx\n9|56|push|esi\n10|e81a000000|call|0x6f771b9e\n15|c3|ret|',
        },
     'EH_prolog': {
         'start': 1870078896,
         'end': 1870078965,
         'size': 69,
         'insns': 21,
         'kind': 'ret_true_pad',
         'rets': [68],
         'sha': '0b71a70bffda3bbff3d3b566d01c9eee996cb85e1efbec3c0858e44c569d8eec',
         'seq': '0|68bc1f776f|push|0x6f771fbc\n5|64ff3500000000|push|dword ptr fs:[0]\n12|8b442410|mov|eax, dword ptr [esp + 0x10]\n16|896c2410|mov|dword ptr [esp + 0x10], ebp\n20|8d6c2410|lea|ebp, [esp + 0x10]\n24|2be0|sub|esp, eax\n26|53|push|ebx\n27|56|push|esi\n28|57|push|edi\n29|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n34|3145fc|xor|dword ptr [ebp - 4], eax\n37|33c5|xor|eax, ebp\n39|50|push|eax\n40|8965e8|mov|dword ptr [ebp - 0x18], esp\n43|ff75f8|push|dword ptr [ebp - 8]\n46|8b45fc|mov|eax, dword ptr [ebp - 4]\n49|c745fcfeffffff|mov|dword ptr [ebp - 4], 0xfffffffe\n56|8945f8|mov|dword ptr [ebp - 8], eax\n59|8d45f0|lea|eax, [ebp - 0x10]\n62|64a300000000|mov|dword ptr fs:[0], eax\n68|c3|ret|',
        },
     'EH_epilog': {
         'start': 1870078965,
         'end': 1870078985,
         'size': 20,
         'insns': 11,
         'kind': 'ret_cc1',
         'rets': [19],
         'sha': '39142b8d79823b8b3c0dd534ee99caf6c8cce4347b7608cfc004a14c873f7411',
         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|64890d00000000|mov|dword ptr fs:[0], ecx\n10|59|pop|ecx\n11|5f|pop|edi\n12|5f|pop|edi\n13|5e|pop|esi\n14|5b|pop|ebx\n15|8be5|mov|esp, ebp\n17|5d|pop|ebp\n18|51|push|ecx\n19|c3|ret|',
        },
     'atexit': {
         'start': 1870074399,
         'end': 1870074420,
         'size': 21,
         'insns': 11,
         'kind': 'ret_true_pad',
         'rets': [20],
         'sha': 'ebaea710f3fa34ce268a22fb6c18ba81715db89831ddf5df9807c7b6212570c5',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|ff7508|push|dword ptr [ebp + 8]\n6|e84cffffff|call|0x6f771176\n11|f7d8|neg|eax\n13|59|pop|ecx\n14|1bc0|sbb|eax, eax\n16|f7d8|neg|eax\n18|48|dec|eax\n19|5d|pop|ebp\n20|c3|ret|',
        },
     '__onexit': {
         'start': 1870074230,
         'end': 1870074387,
         'size': 157,
         'insns': 47,
         'kind': 'ret_true_pad',
         'rets': [156],
         'sha': '3ead8f315d67b51f3d68d58548e572484f58d866c67c294ed971ad4d7345d279',
         'seq': '0|6a14|push|0x14\n2|689889b46f|push|0x6fb48998\n7|e82e120000|call|0x6f7723b0\n12|8365dc00|and|dword ptr [ebp - 0x24], 0\n16|ff3538a6bf6f|push|dword ptr [0x6fbfa638]\n22|8b3504e1946f|mov|esi, dword ptr [0x6f94e104]\n28|ffd6|call|esi\n30|8945e4|mov|dword ptr [ebp - 0x1c], eax\n33|83f8ff|cmp|eax, -1\n36|750c|jne|0x6f7711a8\n38|ff7508|push|dword ptr [ebp + 8]\n41|ff1570e3946f|call|dword ptr [0x6f94e370]\n47|59|pop|ecx\n48|eb65|jmp|0x6f77120d\n50|6a08|push|8\n52|e8e9110000|call|0x6f772398\n57|59|pop|ecx\n58|8365fc00|and|dword ptr [ebp - 4], 0\n62|ff3538a6bf6f|push|dword ptr [0x6fbfa638]\n68|ffd6|call|esi\n70|8945e4|mov|dword ptr [ebp - 0x1c], eax\n73|ff3534a6bf6f|push|dword ptr [0x6fbfa634]\n79|ffd6|call|esi\n81|8945e0|mov|dword ptr [ebp - 0x20], eax\n84|8d45e0|lea|eax, [ebp - 0x20]\n87|50|push|eax\n88|8d45e4|lea|eax, [ebp - 0x1c]\n91|50|push|eax\n92|ff7508|push|dword ptr [ebp + 8]\n95|8b3508e1946f|mov|esi, dword ptr [0x6f94e108]\n101|ffd6|call|esi\n103|50|push|eax\n104|e8c7110000|call|0x6f7723aa\n109|83c40c|add|esp, 0xc\n112|8bf8|mov|edi, eax\n114|897ddc|mov|dword ptr [ebp - 0x24], edi\n117|ff75e4|push|dword ptr [ebp - 0x1c]\n120|ffd6|call|esi\n122|a338a6bf6f|mov|dword ptr [0x6fbfa638], eax\n127|ff75e0|push|dword ptr [ebp - 0x20]\n130|ffd6|call|esi\n132|a334a6bf6f|mov|dword ptr [0x6fbfa634], eax\n137|c745fcfeffffff|mov|dword ptr [ebp - 4], 0xfffffffe\n144|e80b000000|call|0x6f771216\n149|8bc7|mov|eax, edi\n151|e8e3110000|call|0x6f7723f5\n156|c3|ret|',
        },
     '__doexit': {
         'start': 1870075667,
         'end': 1870076170,
         'size': 503,
         'insns': 161,
         'kind': 'ret_seamless_prologue',
         'rets': [500],
         'sha': '863f9743e7c6d499dce1984e43860664da3127fbc013d251cf99a402e43b0255',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|51|push|ecx\n4|51|push|ecx\n5|837d0c00|cmp|dword ptr [ebp + 0xc], 0\n9|53|push|ebx\n10|56|push|esi\n11|57|push|edi\n12|0f8529010000|jne|0x6f77184e\n18|a194e2be6f|mov|eax, dword ptr [0x6fbee294]\n23|85c0|test|eax, eax\n25|0f8e15010000|jle|0x6f771847\n31|48|dec|eax\n32|bb28a6bf6f|mov|ebx, 0x6fbfa628\n37|a394e2be6f|mov|dword ptr [0x6fbee294], eax\n42|33ff|xor|edi, edi\n44|64a118000000|mov|eax, dword ptr fs:[0x18]\n50|897dfc|mov|dword ptr [ebp - 4], edi\n53|8b5004|mov|edx, dword ptr [eax + 4]\n56|eb04|jmp|0x6f771751\n58|3bc2|cmp|eax, edx\n60|740e|je|0x6f77175f\n62|33c0|xor|eax, eax\n64|8bca|mov|ecx, edx\n66|f00fb10b|lock cmpxchg|dword ptr [ebx], ecx\n70|85c0|test|eax, eax\n72|75f0|jne|0x6f77174d\n74|eb07|jmp|0x6f771766\n76|c745fc01000000|mov|dword ptr [ebp - 4], 1\n83|833d2ca6bf6f02|cmp|dword ptr [0x6fbfa62c], 2\n90|740d|je|0x6f77177c\n92|6a1f|push|0x1f\n94|e8a60c0000|call|0x6f77241c\n99|59|pop|ecx\n100|e982010000|jmp|0x6f7718fe\n105|ff3538a6bf6f|push|dword ptr [0x6fbfa638]\n111|ff1504e1946f|call|dword ptr [0x6f94e104]\n117|8bf0|mov|esi, eax\n119|897510|mov|dword ptr [ebp + 0x10], esi\n122|85f6|test|esi, esi\n124|0f849a000000|je|0x6f77182f\n130|ff3534a6bf6f|push|dword ptr [0x6fbfa634]\n136|ff1504e1946f|call|dword ptr [0x6f94e104]\n142|8bd8|mov|ebx, eax\n144|89750c|mov|dword ptr [ebp + 0xc], esi\n147|895d08|mov|dword ptr [ebp + 8], ebx\n150|83eb04|sub|ebx, 4\n153|3bde|cmp|ebx, esi\n155|725c|jb|0x6f77180c\n157|393b|cmp|dword ptr [ebx], edi\n159|74f5|je|0x6f7717a9\n161|57|push|edi\n162|ff1508e1946f|call|dword ptr [0x6f94e108]\n168|3903|cmp|dword ptr [ebx], eax\n170|74ea|je|0x6f7717a9\n172|ff33|push|dword ptr [ebx]\n174|ff1504e1946f|call|dword ptr [0x6f94e104]\n180|57|push|edi\n181|8bf0|mov|esi, eax\n183|ff1508e1946f|call|dword ptr [0x6f94e108]\n189|8903|mov|dword ptr [ebx], eax\n191|ffd6|call|esi\n193|ff3538a6bf6f|push|dword ptr [0x6fbfa638]\n199|8b3504e1946f|mov|esi, dword ptr [0x6f94e104]\n205|ffd6|call|esi\n207|ff3534a6bf6f|push|dword ptr [0x6fbfa634]\n213|8945f8|mov|dword ptr [ebp - 8], eax\n216|ffd6|call|esi\n218|8b4df8|mov|ecx, dword ptr [ebp - 8]\n221|394d0c|cmp|dword ptr [ebp + 0xc], ecx\n224|7508|jne|0x6f7717fd\n226|8b7510|mov|esi, dword ptr [ebp + 0x10]\n229|394508|cmp|dword ptr [ebp + 8], eax\n232|74ac|je|0x6f7717a9\n234|8bf1|mov|esi, ecx\n236|894d0c|mov|dword ptr [ebp + 0xc], ecx\n239|897510|mov|dword ptr [ebp + 0x10], esi\n242|8bd8|mov|ebx, eax\n244|894508|mov|dword ptr [ebp + 8], eax\n247|eb9d|jmp|0x6f7717a9\n249|83feff|cmp|esi, -1\n252|7408|je|0x6f771819\n254|56|push|esi\n255|ff155ce3946f|call|dword ptr [0x6f94e35c]\n261|59|pop|ecx\n262|57|push|edi\n263|ff1508e1946f|call|dword ptr [0x6f94e108]\n269|a334a6bf6f|mov|dword ptr [0x6fbfa634], eax\n274|bb28a6bf6f|mov|ebx, 0x6fbfa628\n279|a338a6bf6f|mov|dword ptr [0x6fbfa638], eax\n284|893d2ca6bf6f|mov|dword ptr [0x6fbfa62c], edi\n290|397dfc|cmp|dword ptr [ebp - 4], edi\n293|0f85c0000000|jne|0x6f7718fe\n299|33c0|xor|eax, eax\n301|8703|xchg|dword ptr [ebx], eax\n303|e9b7000000|jmp|0x6f7718fe\n308|33c0|xor|eax, eax\n310|e9b3000000|jmp|0x6f771901\n315|837d0c01|cmp|dword ptr [ebp + 0xc], 1\n319|0f85a6000000|jne|0x6f7718fe\n325|64a118000000|mov|eax, dword ptr fs:[0x18]\n331|33ff|xor|edi, edi\n333|8bf7|mov|esi, edi\n335|bb28a6bf6f|mov|ebx, 0x6fbfa628\n340|8b5004|mov|edx, dword ptr [eax + 4]\n343|eb04|jmp|0x6f771870\n345|3bc2|cmp|eax, edx\n347|740e|je|0x6f77187e\n349|33c0|xor|eax, eax\n351|8bca|mov|ecx, edx\n353|f00fb10b|lock cmpxchg|dword ptr [ebx], ecx\n357|85c0|test|eax, eax\n359|75f0|jne|0x6f77186c\n361|eb03|jmp|0x6f771881\n363|33f6|xor|esi, esi\n365|46|inc|esi\n366|393d2ca6bf6f|cmp|dword ptr [0x6fbfa62c], edi\n372|6a02|push|2\n374|5f|pop|edi\n375|7409|je|0x6f771895\n377|6a1f|push|0x1f\n379|e8890b0000|call|0x6f77241c\n384|eb35|jmp|0x6f7718ca\n386|68a80a956f|push|0x6f950aa8\n391|68980a956f|push|0x6f950a98\n396|c7052ca6bf6f01000000|mov|dword ptr [0x6fbfa62c], 1\n406|e8d40d0000|call|0x6f772682\n411|59|pop|ecx\n412|59|pop|ecx\n413|85c0|test|eax, eax\n415|7593|jne|0x6f771847\n417|68940a956f|push|0x6f950a94\n422|6854eb946f|push|0x6f94eb54\n427|e8b90d0000|call|0x6f77267c\n432|59|pop|ecx\n433|893d2ca6bf6f|mov|dword ptr [0x6fbfa62c], edi\n439|59|pop|ecx\n440|85f6|test|esi, esi\n442|7504|jne|0x6f7718d3\n444|33c0|xor|eax, eax\n446|8703|xchg|dword ptr [ebx], eax\n448|833d30a6bf6f00|cmp|dword ptr [0x6fbfa630], 0\n455|741c|je|0x6f7718f8\n457|6830a6bf6f|push|0x6fbfa630\n462|e89a0b0000|call|0x6f772480\n467|59|pop|ecx\n468|85c0|test|eax, eax\n470|740d|je|0x6f7718f8\n472|ff7510|push|dword ptr [ebp + 0x10]\n475|57|push|edi\n476|ff7508|push|dword ptr [ebp + 8]\n479|ff1530a6bf6f|call|dword ptr [0x6fbfa630]\n485|ff0594e2be6f|inc|dword ptr [0x6fbee294]\n491|33c0|xor|eax, eax\n493|40|inc|eax\n494|5f|pop|edi\n495|5e|pop|esi\n496|5b|pop|ebx\n497|8be5|mov|esp, ebp\n499|5d|pop|ebp\n500|c20c00|ret|0xc',
        },
     'dllmain_core': {
         'start': 1870076205,
         'end': 1870076498,
         'size': 293,
         'insns': 106,
         'kind': 'ret_true_pad',
         'rets': [259, 292],
         'sha': '45a033af0718516774a14c4356941120682d78a9c025b8e3d96a7554eb6694fa',
         'seq': '0|6a10|push|0x10\n2|68b889b46f|push|0x6fb489b8\n7|e8770a0000|call|0x6f7723b0\n12|33c0|xor|eax, eax\n14|40|inc|eax\n15|8bf0|mov|esi, eax\n17|8975e4|mov|dword ptr [ebp - 0x1c], esi\n20|33db|xor|ebx, ebx\n22|895dfc|mov|dword ptr [ebp - 4], ebx\n25|8b7d0c|mov|edi, dword ptr [ebp + 0xc]\n28|893d90a7b66f|mov|dword ptr [0x6fb6a790], edi\n34|8945fc|mov|dword ptr [ebp - 4], eax\n37|85ff|test|edi, edi\n39|750c|jne|0x6f771962\n41|393d94e2be6f|cmp|dword ptr [0x6fbee294], edi\n47|0f84d4000000|je|0x6f771a36\n53|3bf8|cmp|edi, eax\n55|7405|je|0x6f77196b\n57|83ff02|cmp|edi, 2\n60|7538|jne|0x6f7719a3\n62|a124aba56f|mov|eax, dword ptr [0x6fa5ab24]\n67|85c0|test|eax, eax\n69|740e|je|0x6f771982\n71|ff7510|push|dword ptr [ebp + 0x10]\n74|57|push|edi\n75|ff7508|push|dword ptr [ebp + 8]\n78|ffd0|call|eax\n80|8bf0|mov|esi, eax\n82|8975e4|mov|dword ptr [ebp - 0x1c], esi\n85|85f6|test|esi, esi\n87|0f84b1000000|je|0x6f771a3b\n93|ff7510|push|dword ptr [ebp + 0x10]\n96|57|push|edi\n97|ff7508|push|dword ptr [ebp + 8]\n100|e87dfdffff|call|0x6f771713\n105|8bf0|mov|esi, eax\n107|8975e4|mov|dword ptr [ebp - 0x1c], esi\n110|85f6|test|esi, esi\n112|0f8498000000|je|0x6f771a3b\n118|ff7510|push|dword ptr [ebp + 0x10]\n121|57|push|edi\n122|ff7508|push|dword ptr [ebp + 8]\n125|e8650c0000|call|0x6f772614\n130|8bf0|mov|esi, eax\n132|8975e4|mov|dword ptr [ebp - 0x1c], esi\n135|83ff01|cmp|edi, 1\n138|752e|jne|0x6f7719e7\n140|85f6|test|esi, esi\n142|752a|jne|0x6f7719e7\n144|ff7510|push|dword ptr [ebp + 0x10]\n147|53|push|ebx\n148|ff7508|push|dword ptr [ebp + 8]\n151|e84b0c0000|call|0x6f772614\n156|ff7510|push|dword ptr [ebp + 0x10]\n159|53|push|ebx\n160|ff7508|push|dword ptr [ebp + 8]\n163|e83efdffff|call|0x6f771713\n168|a124aba56f|mov|eax, dword ptr [0x6fa5ab24]\n173|85c0|test|eax, eax\n175|7409|je|0x6f7719e7\n177|ff7510|push|dword ptr [ebp + 0x10]\n180|53|push|ebx\n181|ff7508|push|dword ptr [ebp + 8]\n184|ffd0|call|eax\n186|85ff|test|edi, edi\n188|7405|je|0x6f7719f0\n190|83ff03|cmp|edi, 3\n193|754b|jne|0x6f771a3b\n195|ff7510|push|dword ptr [ebp + 0x10]\n198|57|push|edi\n199|ff7508|push|dword ptr [ebp + 8]\n202|e817fdffff|call|0x6f771713\n207|f7d8|neg|eax\n209|1bc0|sbb|eax, eax\n211|23f0|and|esi, eax\n213|8975e4|mov|dword ptr [ebp - 0x1c], esi\n216|7434|je|0x6f771a3b\n218|a124aba56f|mov|eax, dword ptr [0x6fa5ab24]\n223|85c0|test|eax, eax\n225|742b|je|0x6f771a3b\n227|ff7510|push|dword ptr [ebp + 0x10]\n230|57|push|edi\n231|ff7508|push|dword ptr [ebp + 8]\n234|ffd0|call|eax\n236|8bf0|mov|esi, eax\n238|eb1b|jmp|0x6f771a38\n240|8b4dec|mov|ecx, dword ptr [ebp - 0x14]\n243|8b01|mov|eax, dword ptr [ecx]\n245|8b00|mov|eax, dword ptr [eax]\n247|8945e0|mov|dword ptr [ebp - 0x20], eax\n250|51|push|ecx\n251|50|push|eax\n252|e8e8090000|call|0x6f772416\n257|59|pop|ecx\n258|59|pop|ecx\n259|c3|ret|\n260|8b65e8|mov|esp, dword ptr [ebp - 0x18]\n263|33db|xor|ebx, ebx\n265|8bf3|mov|esi, ebx\n267|8975e4|mov|dword ptr [ebp - 0x1c], esi\n270|895dfc|mov|dword ptr [ebp - 4], ebx\n273|c745fcfeffffff|mov|dword ptr [ebp - 4], 0xfffffffe\n280|e80b000000|call|0x6f771a55\n285|8bc6|mov|eax, esi\n287|e8a4090000|call|0x6f7723f5\n292|c3|ret|',
        },
     'dllmain_entry': {
         'start': 1870076170,
         'end': 1870076205,
         'size': 35,
         'insns': 12,
         'kind': 'ret_true_pad',
         'rets': [32],
         'sha': 'e6e96edf4c6c5c4172f2f35b585edef39279d51a1f51cd45dc0118d30121666d',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|837d0c01|cmp|dword ptr [ebp + 0xc], 1\n7|7505|jne|0x6f771918\n9|e8600c0000|call|0x6f772578\n14|ff7510|push|dword ptr [ebp + 0x10]\n17|ff750c|push|dword ptr [ebp + 0xc]\n20|ff7508|push|dword ptr [ebp + 8]\n23|e807000000|call|0x6f77192d\n28|83c40c|add|esp, 0xc\n31|5d|pop|ebp\n32|c20c00|ret|0xc',
        },
     'report_gsfailure': {
         'start': 1870077027,
         'end': 1870077278,
         'size': 251,
         'insns': 56,
         'kind': 'ret_seamless_prologue',
         'rets': [250],
         'sha': '73626eae1351b66117596bb8d96f7be0f8bd04ea4e7819464274fb06aaf0b839',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|81ec24030000|sub|esp, 0x324\n9|6a17|push|0x17\n11|e845110000|call|0x6f772db8\n16|85c0|test|eax, eax\n18|7405|je|0x6f771c7c\n20|6a02|push|2\n22|59|pop|ecx\n23|cd29|int|0x29\n25|a398e3be6f|mov|dword ptr [0x6fbee398], eax\n30|890d94e3be6f|mov|dword ptr [0x6fbee394], ecx\n36|891590e3be6f|mov|dword ptr [0x6fbee390], edx\n42|891d8ce3be6f|mov|dword ptr [0x6fbee38c], ebx\n48|893588e3be6f|mov|dword ptr [0x6fbee388], esi\n54|893d84e3be6f|mov|dword ptr [0x6fbee384], edi\n60|668c15b0e3be6f|mov|word ptr [0x6fbee3b0], ss\n67|668c0da4e3be6f|mov|word ptr [0x6fbee3a4], cs\n74|668c1d80e3be6f|mov|word ptr [0x6fbee380], ds\n81|668c057ce3be6f|mov|word ptr [0x6fbee37c], es\n88|668c2578e3be6f|mov|word ptr [0x6fbee378], fs\n95|668c2d74e3be6f|mov|word ptr [0x6fbee374], gs\n102|9c|pushfd|\n103|8f05a8e3be6f|pop|dword ptr [0x6fbee3a8]\n109|8b4500|mov|eax, dword ptr [ebp]\n112|a39ce3be6f|mov|dword ptr [0x6fbee39c], eax\n117|8b4504|mov|eax, dword ptr [ebp + 4]\n120|a3a0e3be6f|mov|dword ptr [0x6fbee3a0], eax\n125|8d4508|lea|eax, [ebp + 8]\n128|a3ace3be6f|mov|dword ptr [0x6fbee3ac], eax\n133|8b85dcfcffff|mov|eax, dword ptr [ebp - 0x324]\n139|c705e8e2be6f01000100|mov|dword ptr [0x6fbee2e8], 0x10001\n149|a1a0e3be6f|mov|eax, dword ptr [0x6fbee3a0]\n154|a3a4e2be6f|mov|dword ptr [0x6fbee2a4], eax\n159|c70598e2be6f090400c0|mov|dword ptr [0x6fbee298], 0xc0000409\n169|c7059ce2be6f01000000|mov|dword ptr [0x6fbee29c], 1\n179|c705a8e2be6f01000000|mov|dword ptr [0x6fbee2a8], 1\n189|6a04|push|4\n191|58|pop|eax\n192|6bc000|imul|eax, eax, 0\n195|c780ace2be6f02000000|mov|dword ptr [eax + 0x6fbee2ac], 2\n205|6a04|push|4\n207|58|pop|eax\n208|6bc000|imul|eax, eax, 0\n211|8b0d74a7b66f|mov|ecx, dword ptr [0x6fb6a774]\n217|894c05f8|mov|dword ptr [ebp + eax - 8], ecx\n221|6a04|push|4\n223|58|pop|eax\n224|c1e000|shl|eax, 0\n227|8b0d78a7b66f|mov|ecx, dword ptr [0x6fb6a778]\n233|894c05f8|mov|dword ptr [ebp + eax - 8], ecx\n237|6828aba56f|push|0x6fa5ab28\n242|e8ccfeffff|call|0x6f771c26\n247|8be5|mov|esp, ebp\n249|5d|pop|ebp\n250|c3|ret|',
        },
     'security_init_cookie': {
         'start': 1870079352,
         'end': 1870079508,
         'size': 156,
         'insns': 53,
         'kind': 'ret_seamless_prologue',
         'rets': [155],
         'sha': '228505fae1fec7e3e3947ed54a7dffc2757d3259e06acb03e26db805f3973e88',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|83ec14|sub|esp, 0x14\n6|8365f400|and|dword ptr [ebp - 0xc], 0\n10|8365f800|and|dword ptr [ebp - 8], 0\n14|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n19|56|push|esi\n20|57|push|edi\n21|bf4ee640bb|mov|edi, 0xbb40e64e\n26|be0000ffff|mov|esi, 0xffff0000\n31|3bc7|cmp|eax, edi\n33|740d|je|0x6f7725a8\n35|85c6|test|esi, eax\n37|7409|je|0x6f7725a8\n39|f7d0|not|eax\n41|a378a7b66f|mov|dword ptr [0x6fb6a778], eax\n46|eb66|jmp|0x6f77260e\n48|8d45f4|lea|eax, [ebp - 0xc]\n51|50|push|eax\n52|ff15fce0946f|call|dword ptr [0x6f94e0fc]\n58|8b45f8|mov|eax, dword ptr [ebp - 8]\n61|3345f4|xor|eax, dword ptr [ebp - 0xc]\n64|8945fc|mov|dword ptr [ebp - 4], eax\n67|ff1564e2946f|call|dword ptr [0x6f94e264]\n73|3145fc|xor|dword ptr [ebp - 4], eax\n76|ff1510e1946f|call|dword ptr [0x6f94e110]\n82|3145fc|xor|dword ptr [ebp - 4], eax\n85|8d45ec|lea|eax, [ebp - 0x14]\n88|50|push|eax\n89|ff15dce1946f|call|dword ptr [0x6f94e1dc]\n95|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n98|8d45fc|lea|eax, [ebp - 4]\n101|334dec|xor|ecx, dword ptr [ebp - 0x14]\n104|334dfc|xor|ecx, dword ptr [ebp - 4]\n107|33c8|xor|ecx, eax\n109|3bcf|cmp|ecx, edi\n111|7507|jne|0x6f7725f0\n113|b94fe640bb|mov|ecx, 0xbb40e64f\n118|eb10|jmp|0x6f772600\n120|85ce|test|esi, ecx\n122|750c|jne|0x6f772600\n124|8bc1|mov|eax, ecx\n126|0d11470000|or|eax, 0x4711\n131|c1e010|shl|eax, 0x10\n134|0bc8|or|ecx, eax\n136|890d74a7b66f|mov|dword ptr [0x6fb6a774], ecx\n142|f7d1|not|ecx\n144|890d78a7b66f|mov|dword ptr [0x6fb6a778], ecx\n150|5f|pop|edi\n151|5e|pop|esi\n152|8be5|mov|esp, ebp\n154|5d|pop|ebp\n155|c3|ret|',
        },
     'inittmp_pre_empty': {
         'start': 1870079548,
         'end': 1870079580,
         'size': 32,
         'insns': 15,
         'kind': 'ret_true_pad',
         'rets': [31],
         'sha': 'c3dda42a6bfabfcdddccdb0d7945ae947f1be05443a3640bf213796297c4157c',
         'seq': '0|56|push|esi\n1|57|push|edi\n2|be3c08ad6f|mov|esi, 0x6fad083c\n7|bf3c08ad6f|mov|edi, 0x6fad083c\n12|eb0b|jmp|0x6f772655\n14|8b06|mov|eax, dword ptr [esi]\n16|85c0|test|eax, eax\n18|7402|je|0x6f772652\n20|ffd0|call|eax\n22|83c604|add|esi, 4\n25|3bf7|cmp|esi, edi\n27|72f1|jb|0x6f77264a\n29|5f|pop|edi\n30|5e|pop|esi\n31|c3|ret|',
        },
     'inittmp_xc_empty': {
         'start': 1870079580,
         'end': 1870079612,
         'size': 32,
         'insns': 15,
         'kind': 'ret_true_pad',
         'rets': [31],
         'sha': 'd74737b885097240d9243da1c33a94fe81c43019de527029de025337c1d2237c',
         'seq': '0|56|push|esi\n1|57|push|edi\n2|be4408ad6f|mov|esi, 0x6fad0844\n7|bf4408ad6f|mov|edi, 0x6fad0844\n12|eb0b|jmp|0x6f772675\n14|8b06|mov|eax, dword ptr [esi]\n16|85c0|test|eax, eax\n18|7402|je|0x6f772672\n20|ffd0|call|eax\n22|83c604|add|esi, 4\n25|3bf7|cmp|esi, edi\n27|72f1|jb|0x6f77266a\n29|5f|pop|edi\n30|5e|pop|esi\n31|c3|ret|',
        },
     'stack_owner': {
         'start': 1870323440,
         'end': 1870324013,
         'size': 573,
         'insns': 180,
         'kind': 'ret_cc3',
         'rets': [572],
         'sha': '2a990188069cd25a924167dbb3b0679f8ded67cf811148794c72c5f1ceb21db2',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|682886936f|push|0x6f938628\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|83ec18|sub|esp, 0x18\n20|53|push|ebx\n21|56|push|esi\n22|57|push|edi\n23|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n28|33c5|xor|eax, ebp\n30|50|push|eax\n31|8d45f4|lea|eax, [ebp - 0xc]\n34|64a300000000|mov|dword ptr fs:[0], eax\n40|8bd9|mov|ebx, ecx\n42|8d4b10|lea|ecx, [ebx + 0x10]\n45|e86e790d00|call|0x6f885890\n50|8d8b28040000|lea|ecx, [ebx + 0x428]\n56|e883a89aff|call|0x6f1587b0\n61|b934a9b66f|mov|ecx, 0x6fb6a934\n66|c70530a9b66f01000000|mov|dword ptr [0x6fb6a930], 1\n76|e87f4b9aff|call|0x6f152ac0\n81|85c0|test|eax, eax\n83|750a|jne|0x6f7adf4f\n85|b938a9b66f|mov|ecx, 0x6fb6a938\n90|e861a89aff|call|0x6f1587b0\n95|6aff|push|-1\n97|b938a9b66f|mov|ecx, 0x6fb6a938\n102|e8e5a99aff|call|0x6f158940\n107|8bcb|mov|ecx, ebx\n109|e82ea40000|call|0x6f7b8390\n114|8dbbe4030000|lea|edi, [ebx + 0x3e4]\n120|8bcf|mov|ecx, edi\n122|e871989aff|call|0x6f1577e0\n127|6a01|push|1\n129|8d4ddc|lea|ecx, [ebp - 0x24]\n132|c745dc24f8be6f|mov|dword ptr [ebp - 0x24], 0x6fbef824\n139|c745e0ffffffff|mov|dword ptr [ebp - 0x20], 0xffffffff\n146|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n153|e812450000|call|0x6f7b24a0\n158|85c0|test|eax, eax\n160|7416|je|0x6f7adfa8\n162|8b10|mov|edx, dword ptr [eax]\n164|8bc8|mov|ecx, eax\n166|6a01|push|1\n168|ff12|call|dword ptr [edx]\n170|6a01|push|1\n172|8d4ddc|lea|ecx, [ebp - 0x24]\n175|e8fc440000|call|0x6f7b24a0\n180|85c0|test|eax, eax\n182|75ea|jne|0x6f7adf92\n184|6a01|push|1\n186|8d4ddc|lea|ecx, [ebp - 0x24]\n189|c745dc5cf8be6f|mov|dword ptr [ebp - 0x24], 0x6fbef85c\n196|c745e0ffffffff|mov|dword ptr [ebp - 0x20], 0xffffffff\n203|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n210|e8d9450000|call|0x6f7b25a0\n215|85c0|test|eax, eax\n217|7416|je|0x6f7adfe1\n219|8b10|mov|edx, dword ptr [eax]\n221|8bc8|mov|ecx, eax\n223|6a01|push|1\n225|ff12|call|dword ptr [edx]\n227|6a01|push|1\n229|8d4ddc|lea|ecx, [ebp - 0x24]\n232|e8c3450000|call|0x6f7b25a0\n237|85c0|test|eax, eax\n239|75ea|jne|0x6f7adfcb\n241|8d45ec|lea|eax, [ebp - 0x14]\n244|c745e800000000|mov|dword ptr [ebp - 0x18], 0\n251|8945ec|mov|dword ptr [ebp - 0x14], eax\n254|f7d0|not|eax\n256|8945f0|mov|dword ptr [ebp - 0x10], eax\n259|6a01|push|1\n261|8d4ddc|lea|ecx, [ebp - 0x24]\n264|c745fc00000000|mov|dword ptr [ebp - 4], 0\n271|c745dc9cf8be6f|mov|dword ptr [ebp - 0x24], 0x6fbef89c\n278|c745e0ffffffff|mov|dword ptr [ebp - 0x20], 0xffffffff\n285|c745e400000000|mov|dword ptr [ebp - 0x1c], 0\n292|e807450000|call|0x6f7b2520\n297|8bf0|mov|esi, eax\n299|85f6|test|esi, esi\n301|745e|je|0x6f7ae07d\n303|8d5604|lea|edx, [esi + 4]\n306|7503|jne|0x6f7ae027\n308|8d55ec|lea|edx, [ebp - 0x14]\n311|8b3a|mov|edi, dword ptr [edx]\n313|85ff|test|edi, edi\n315|7429|je|0x6f7ae056\n317|8b4a04|mov|ecx, dword ptr [edx + 4]\n320|85c9|test|ecx, ecx\n322|7f04|jg|0x6f7ae038\n324|f7d1|not|ecx\n326|eb07|jmp|0x6f7ae03f\n328|8bc2|mov|eax, edx\n330|2b4704|sub|eax, dword ptr [edi + 4]\n333|03c8|add|ecx, eax\n335|8939|mov|dword ptr [ecx], edi\n337|8b0a|mov|ecx, dword ptr [edx]\n339|8b4204|mov|eax, dword ptr [edx + 4]\n342|894104|mov|dword ptr [ecx + 4], eax\n345|c70200000000|mov|dword ptr [edx], 0\n351|c7420400000000|mov|dword ptr [edx + 4], 0\n358|8b4dec|mov|ecx, dword ptr [ebp - 0x14]\n361|890a|mov|dword ptr [edx], ecx\n363|6a01|push|1\n365|8b4104|mov|eax, dword ptr [ecx + 4]\n368|894204|mov|dword ptr [edx + 4], eax\n371|897104|mov|dword ptr [ecx + 4], esi\n374|8d4ddc|lea|ecx, [ebp - 0x24]\n377|8955ec|mov|dword ptr [ebp - 0x14], edx\n380|e8af440000|call|0x6f7b2520\n385|8bf0|mov|esi, eax\n387|85f6|test|esi, esi\n389|75a8|jne|0x6f7ae01f\n391|8dbbe4030000|lea|edi, [ebx + 0x3e4]\n397|8b75f0|mov|esi, dword ptr [ebp - 0x10]\n400|85f6|test|esi, esi\n402|7e17|jle|0x6f7ae09b\n404|56|push|esi\n405|8bcb|mov|ecx, ebx\n407|e814100000|call|0x6f7af0a0\n412|56|push|esi\n413|8d4de8|lea|ecx, [ebp - 0x18]\n416|e89bfcffff|call|0x6f7add30\n421|8bf0|mov|esi, eax\n423|85f6|test|esi, esi\n425|7fe9|jg|0x6f7ae084\n427|8bcf|mov|ecx, edi\n429|e89ea39aff|call|0x6f158440\n434|b934a9b66f|mov|ecx, 0x6fb6a934\n439|e8644b9aff|call|0x6f152c10\n444|c70530a9b66f00000000|mov|dword ptr [0x6fb6a930], 0\n454|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n457|8da42400000000|lea|esp, [esp]\n464|85c9|test|ecx, ecx\n466|7e35|jle|0x6f7ae0f9\n468|8b7104|mov|esi, dword ptr [ecx + 4]\n471|8d5104|lea|edx, [ecx + 4]\n474|85f6|test|esi, esi\n476|74f2|je|0x6f7ae0c0\n478|8b4a04|mov|ecx, dword ptr [edx + 4]\n481|85c9|test|ecx, ecx\n483|7f04|jg|0x6f7ae0d9\n485|f7d1|not|ecx\n487|eb07|jmp|0x6f7ae0e0\n489|8bc2|mov|eax, edx\n491|2b4604|sub|eax, dword ptr [esi + 4]\n494|03c8|add|ecx, eax\n496|8931|mov|dword ptr [ecx], esi\n498|8b0a|mov|ecx, dword ptr [edx]\n500|8b4204|mov|eax, dword ptr [edx + 4]\n503|894104|mov|dword ptr [ecx + 4], eax\n506|c70200000000|mov|dword ptr [edx], 0\n512|c7420400000000|mov|dword ptr [edx + 4], 0\n519|ebbd|jmp|0x6f7ae0b6\n521|8b55ec|mov|edx, dword ptr [ebp - 0x14]\n524|85d2|test|edx, edx\n526|741b|je|0x6f7ae11b\n528|85c9|test|ecx, ecx\n530|7f04|jg|0x6f7ae108\n532|f7d1|not|ecx\n534|eb08|jmp|0x6f7ae110\n536|8d45ec|lea|eax, [ebp - 0x14]\n539|2b4204|sub|eax, dword ptr [edx + 4]\n542|03c8|add|ecx, eax\n544|8911|mov|dword ptr [ecx], edx\n546|8b45ec|mov|eax, dword ptr [ebp - 0x14]\n549|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n552|894804|mov|dword ptr [eax + 4], ecx\n555|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n558|64890d00000000|mov|dword ptr fs:[0], ecx\n565|59|pop|ecx\n566|5f|pop|edi\n567|5e|pop|esi\n568|5b|pop|ebx\n569|8be5|mov|esp, ebp\n571|5d|pop|ebp\n572|c3|ret|',
        },
     'lease_acquire_c1a': {
         'start': 1870341280,
         'end': 1870341399,
         'size': 119,
         'insns': 51,
         'kind': 'ret_cc9',
         'rets': [116],
         'sha': '147c3500425444ffa8df872db12c25b16fdb653176dd8158163a19c43212dc8d',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|56|push|esi\n5|8bf1|mov|esi, ecx\n7|57|push|edi\n8|8b7e08|mov|edi, dword ptr [esi + 8]\n11|85ff|test|edi, edi\n13|7552|jne|0x6f7b2501\n15|8b5d08|mov|ebx, dword ptr [ebp + 8]\n18|8b4604|mov|eax, dword ptr [esi + 4]\n21|85c0|test|eax, eax\n23|7811|js|0x6f7b24ca\n25|8d0c40|lea|ecx, [eax + eax*2]\n28|8b06|mov|eax, dword ptr [esi]\n30|8d4908|lea|ecx, [ecx + 8]\n33|53|push|ebx\n34|8d0c88|lea|ecx, [eax + ecx*4]\n37|e8965f9aff|call|0x6f158460\n42|ff4604|inc|dword ptr [esi + 4]\n45|8b4604|mov|eax, dword ptr [esi + 4]\n48|83f801|cmp|eax, 1\n51|7d28|jge|0x6f7b24fd\n53|8d0c40|lea|ecx, [eax + eax*2]\n56|8b06|mov|eax, dword ptr [esi]\n58|8d4908|lea|ecx, [ecx + 8]\n61|53|push|ebx\n62|8d0c88|lea|ecx, [eax + ecx*4]\n65|e85a539aff|call|0x6f157840\n70|8b4604|mov|eax, dword ptr [esi + 4]\n73|83c004|add|eax, 4\n76|8d0c40|lea|ecx, [eax + eax*2]\n79|8b06|mov|eax, dword ptr [esi]\n81|8b7c8804|mov|edi, dword ptr [eax + ecx*4 + 4]\n85|85ff|test|edi, edi\n87|7f08|jg|0x6f7b2501\n89|33ff|xor|edi, edi\n91|ebb5|jmp|0x6f7b24b2\n93|85ff|test|edi, edi\n95|740d|je|0x6f7b250e\n97|8b4708|mov|eax, dword ptr [edi + 8]\n100|33c9|xor|ecx, ecx\n102|85c0|test|eax, eax\n104|0f4ec1|cmovle|eax, ecx\n107|894608|mov|dword ptr [esi + 8], eax\n110|8bc7|mov|eax, edi\n112|5f|pop|edi\n113|5e|pop|esi\n114|5b|pop|ebx\n115|5d|pop|ebp\n116|c20400|ret|4',
        },
     'lease_acquire_c1b': {
         'start': 1870341536,
         'end': 1870341655,
         'size': 119,
         'insns': 51,
         'kind': 'ret_cc9',
         'rets': [116],
         'sha': '37044142f8c14405c33e7c6a158ff303b85932c316e8b03adc7a04298aef6439',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|56|push|esi\n5|8bf1|mov|esi, ecx\n7|57|push|edi\n8|8b7e08|mov|edi, dword ptr [esi + 8]\n11|85ff|test|edi, edi\n13|7552|jne|0x6f7b2601\n15|8b5d08|mov|ebx, dword ptr [ebp + 8]\n18|8b4604|mov|eax, dword ptr [esi + 4]\n21|85c0|test|eax, eax\n23|7811|js|0x6f7b25ca\n25|8d0c40|lea|ecx, [eax + eax*2]\n28|8b06|mov|eax, dword ptr [esi]\n30|8d4908|lea|ecx, [ecx + 8]\n33|53|push|ebx\n34|8d0c88|lea|ecx, [eax + ecx*4]\n37|e8965e9aff|call|0x6f158460\n42|ff4604|inc|dword ptr [esi + 4]\n45|8b4604|mov|eax, dword ptr [esi + 4]\n48|83f801|cmp|eax, 1\n51|7d28|jge|0x6f7b25fd\n53|8d0c40|lea|ecx, [eax + eax*2]\n56|8b06|mov|eax, dword ptr [esi]\n58|8d4908|lea|ecx, [ecx + 8]\n61|53|push|ebx\n62|8d0c88|lea|ecx, [eax + ecx*4]\n65|e85a529aff|call|0x6f157840\n70|8b4604|mov|eax, dword ptr [esi + 4]\n73|83c004|add|eax, 4\n76|8d0c40|lea|ecx, [eax + eax*2]\n79|8b06|mov|eax, dword ptr [esi]\n81|8b7c8804|mov|edi, dword ptr [eax + ecx*4 + 4]\n85|85ff|test|edi, edi\n87|7f08|jg|0x6f7b2601\n89|33ff|xor|edi, edi\n91|ebb5|jmp|0x6f7b25b2\n93|85ff|test|edi, edi\n95|740d|je|0x6f7b260e\n97|8b4708|mov|eax, dword ptr [edi + 8]\n100|33c9|xor|ecx, ecx\n102|85c0|test|eax, eax\n104|0f4ec1|cmovle|eax, ecx\n107|894608|mov|dword ptr [esi + 8], eax\n110|8bc7|mov|eax, edi\n112|5f|pop|edi\n113|5e|pop|esi\n114|5b|pop|ebx\n115|5d|pop|ebp\n116|c20400|ret|4',
        },
     'lease_acquire_c4': {
         'start': 1870341408,
         'end': 1870341527,
         'size': 119,
         'insns': 51,
         'kind': 'ret_cc9',
         'rets': [116],
         'sha': 'cbf4974ae2f1d1bf4eefd7e187b5ff1f404250f778d6ed64079ec188b0409ce9',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|53|push|ebx\n4|56|push|esi\n5|8bf1|mov|esi, ecx\n7|57|push|edi\n8|8b7e08|mov|edi, dword ptr [esi + 8]\n11|85ff|test|edi, edi\n13|7552|jne|0x6f7b2581\n15|8b5d08|mov|ebx, dword ptr [ebp + 8]\n18|8b4604|mov|eax, dword ptr [esi + 4]\n21|85c0|test|eax, eax\n23|7811|js|0x6f7b254a\n25|8d0c40|lea|ecx, [eax + eax*2]\n28|8b06|mov|eax, dword ptr [esi]\n30|8d4908|lea|ecx, [ecx + 8]\n33|53|push|ebx\n34|8d0c88|lea|ecx, [eax + ecx*4]\n37|e8165f9aff|call|0x6f158460\n42|ff4604|inc|dword ptr [esi + 4]\n45|8b4604|mov|eax, dword ptr [esi + 4]\n48|83f804|cmp|eax, 4\n51|7d28|jge|0x6f7b257d\n53|8d0c40|lea|ecx, [eax + eax*2]\n56|8b06|mov|eax, dword ptr [esi]\n58|8d4908|lea|ecx, [ecx + 8]\n61|53|push|ebx\n62|8d0c88|lea|ecx, [eax + ecx*4]\n65|e8da529aff|call|0x6f157840\n70|8b4604|mov|eax, dword ptr [esi + 4]\n73|83c007|add|eax, 7\n76|8d0c40|lea|ecx, [eax + eax*2]\n79|8b06|mov|eax, dword ptr [esi]\n81|8b7c8804|mov|edi, dword ptr [eax + ecx*4 + 4]\n85|85ff|test|edi, edi\n87|7f08|jg|0x6f7b2581\n89|33ff|xor|edi, edi\n91|ebb5|jmp|0x6f7b2532\n93|85ff|test|edi, edi\n95|740d|je|0x6f7b258e\n97|8b4708|mov|eax, dword ptr [edi + 8]\n100|33c9|xor|ecx, ecx\n102|85c0|test|eax, eax\n104|0f4ec1|cmovle|eax, ecx\n107|894608|mov|dword ptr [esi + 8], eax\n110|8bc7|mov|eax, edi\n112|5f|pop|edi\n113|5e|pop|esi\n114|5b|pop|ebx\n115|5d|pop|ebp\n116|c20400|ret|4',
        },
     'lease_exec_free': {
         'start': 1870322992,
         'end': 1870323050,
         'size': 58,
         'insns': 27,
         'kind': 'ret_cc6',
         'rets': [55],
         'sha': '8ffc85111bde0f3e0715f6e76597e74bf26626e487fe5f9edf1ecc6d8df4f00a',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|57|push|edi\n5|8b7d08|mov|edi, dword ptr [ebp + 8]\n8|8d7704|lea|esi, [edi + 4]\n11|85ff|test|edi, edi\n13|7503|jne|0x6f7add42\n15|8d7104|lea|esi, [ecx + 4]\n18|8b7604|mov|esi, dword ptr [esi + 4]\n21|33c0|xor|eax, eax\n23|8b17|mov|edx, dword ptr [edi]\n25|85f6|test|esi, esi\n27|50|push|eax\n28|8bcf|mov|ecx, edi\n30|0f4ef0|cmovle|esi, eax\n33|ff12|call|dword ptr [edx]\n35|6a00|push|0\n37|6afe|push|-2\n39|688857bb6f|push|0x6fbb5788\n44|57|push|edi\n45|e86c2897ff|call|0x6f1205ce\n50|5f|pop|edi\n51|8bc6|mov|eax, esi\n53|5e|pop|esi\n54|5d|pop|ebp\n55|c20400|ret|4',
        },
     'cs_init': {
         'start': 1863675968,
         'end': 1863675982,
         'size': 14,
         'insns': 7,
         'kind': 'ret_cc2',
         'rets': [13],
         'sha': '8a2e2892c025fa215ece4c2fbee281a2118109df1d0b9c5b31942c20df69d028',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|56|push|esi\n4|ff1568e2946f|call|dword ptr [0x6f94e268]\n10|8bc6|mov|eax, esi\n12|5e|pop|esi\n13|c3|ret|',
        },
     'cs_delete': {
         'start': 1863676384,
         'end': 1863676392,
         'size': 8,
         'insns': 3,
         'kind': 'ret_cc8',
         'rets': [7],
         'sha': '9715c21674855cad6a8b554b446821e199d95a8c8746a55d35bf8da43a6ce830',
         'seq': '0|51|push|ecx\n1|ff1588e2946f|call|dword ptr [0x6f94e288]\n7|c3|ret|',
        },
     'lock_ctor': {
         'start': 1863676160,
         'end': 1863676179,
         'size': 19,
         'insns': 8,
         'kind': 'ret_cc13',
         'rets': [18],
         'sha': '376ad93a73b0a24d6594f74d99d61715638c5d27c347859185c3d030dbe615c0',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8e8100000|call|0x6f1581f0\n8|8bce|mov|ecx, esi\n10|e8b1150000|call|0x6f1586c0\n15|8bc6|mov|eax, esi\n17|5e|pop|esi\n18|c3|ret|',
        },
     'lock_dtor': {
         'start': 1863676400,
         'end': 1863676410,
         'size': 10,
         'insns': 2,
         'kind': 'jmp_tail_cc6',
         'rets': [],
         'sha': 'ef589036c22ae95229210c285aac7024b477c9e8e0a432a338a7da8217532b9f',
         'seq': '0|e8eb130000|call|0x6f1585e0\n5|e9c60f0000|jmp|0x6f1581c0',
        },
     'lock_enter': {
         'start': 1863678016,
         'end': 1863678031,
         'size': 15,
         'insns': 6,
         'kind': 'ret_cc1',
         'rets': [12],
         'sha': '06b7745affd9a5fa1fcdc00b378560e3b057b73d30d4b1a7604017118199f28b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b5508|mov|edx, dword ptr [ebp + 8]\n6|e8c50d0000|call|0x6f158610\n11|5d|pop|ebp\n12|c20400|ret|4',
        },
     'lock_exit': {
         'start': 1863681120,
         'end': 1863681135,
         'size': 15,
         'insns': 6,
         'kind': 'ret_cc1',
         'rets': [12],
         'sha': '4ba370b8e621790835860b6ebc59ad4d3be20aa2a94aafefe17a7f08acefd366',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b5508|mov|edx, dword ptr [ebp + 8]\n6|e865020000|call|0x6f1586d0\n11|5d|pop|ebp\n12|c20400|ret|4',
        },
     'lockitem_m1_ctor': {
         'start': 1863680496,
         'end': 1863680541,
         'size': 45,
         'insns': 12,
         'kind': 'ret_cc3',
         'rets': [44],
         'sha': '8f05b5678d8073b35129218531a7d817616c1bb036405c727b232f3afa640d1f',
         'seq': '0|b908acbd6f|mov|ecx, 0x6fbdac08\n5|e896f5ffff|call|0x6f157790\n10|a128acbd6f|mov|eax, dword ptr [0x6fbdac28]\n15|8bc8|mov|ecx, eax\n17|40|inc|eax\n18|a328acbd6f|mov|dword ptr [0x6fbdac28], eax\n23|85c9|test|ecx, ecx\n25|7505|jne|0x6f158210\n27|e890feffff|call|0x6f1580a0\n32|ff350cacbd6f|push|dword ptr [0x6fbdac0c]\n38|ff1584e2946f|call|dword ptr [0x6f94e284]\n44|c3|ret|',
        },
     'lockitem_m2_ctor': {
         'start': 1863681728,
         'end': 1863681741,
         'size': 13,
         'insns': 3,
         'kind': 'ret_cc3',
         'rets': [12],
         'sha': 'a6a675ffd8f484bb7c88d94b8e7dd46a95a0d6ee3297db0b8ba8db76a3995b08',
         'seq': '0|e8dbfeffff|call|0x6f1585a0\n5|c7410800000000|mov|dword ptr [ecx + 8], 0\n12|c3|ret|',
        },
     'lockitem_dtor_a': {
         'start': 1863681504,
         'end': 1863681542,
         'size': 38,
         'insns': 14,
         'kind': 'ret_cc10',
         'rets': [37],
         'sha': 'c859b029b4aa6bb9f1f6b74354c9a188b800193705f5100d145a822763b8eb5a',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8d8feffff|call|0x6f1584c0\n8|8d4e08|lea|ecx, [esi + 8]\n11|33d2|xor|edx, edx\n13|e8fea4ffff|call|0x6f152af0\n18|5e|pop|esi\n19|85c0|test|eax, eax\n21|740e|je|0x6f158605\n23|6a01|push|1\n25|8bd0|mov|edx, eax\n27|b901000000|mov|ecx, 1\n32|e8fbf9ffff|call|0x6f158000\n37|c3|ret|',
        },
     'lockitem_dtor_b': {
         'start': 1863680448,
         'end': 1863680484,
         'size': 36,
         'insns': 8,
         'kind': 'ret_cc12',
         'rets': [35],
         'sha': '8f852eaef19de438ee55b81e475c11d8a97f83b4629063caddb4eb32a1cc0a5f',
         'seq': '0|b908acbd6f|mov|ecx, 0x6fbdac08\n5|e8c6f5ffff|call|0x6f157790\n10|ff0d28acbd6f|dec|dword ptr [0x6fbdac28]\n16|7505|jne|0x6f1581d7\n18|e8f9faffff|call|0x6f157cd0\n23|ff350cacbd6f|push|dword ptr [0x6fbdac0c]\n29|ff1584e2946f|call|dword ptr [0x6f94e284]\n35|c3|ret|',
        },
     'lock12_plus4_ctor': {
         'start': 1863675936,
         'end': 1863675956,
         'size': 20,
         'insns': 8,
         'kind': 'ret_cc12',
         'rets': [19],
         'sha': '3abca711672fea8d0dfc93ab39d5bb847e2040271292eedf505952212c468245',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8d8000000|call|0x6f157100\n8|8d4e0c|lea|ecx, [esi + 0xc]\n11|e870040000|call|0x6f1574a0\n16|8bc6|mov|eax, esi\n18|5e|pop|esi\n19|c3|ret|',
        },
     'pool_ctor': {
         'start': 1862586528,
         'end': 1862586589,
         'size': 61,
         'insns': 18,
         'kind': 'ret_cc3',
         'rets': [58],
         'sha': 'b0a1c997f0e5fcc84a127be935cdc6b33b6e617000a1bc325d3089ad2d335ec3',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b4508|mov|eax, dword ptr [ebp + 8]\n6|ba04000000|mov|edx, 4\n11|3bc2|cmp|eax, edx\n13|c7410800000000|mov|dword ptr [ecx + 8], 0\n20|c7410c00000000|mov|dword ptr [ecx + 0xc], 0\n27|0f42c2|cmovb|eax, edx\n30|c7411000000000|mov|dword ptr [ecx + 0x10], 0\n37|8901|mov|dword ptr [ecx], eax\n39|ba01000000|mov|edx, 1\n44|8b450c|mov|eax, dword ptr [ebp + 0xc]\n47|3bc2|cmp|eax, edx\n49|0f42c2|cmovb|eax, edx\n52|894104|mov|dword ptr [ecx + 4], eax\n55|8bc1|mov|eax, ecx\n57|5d|pop|ebp\n58|c20800|ret|8',
        },
     'pool_alloc': {
         'start': 1862586704,
         'end': 1862586860,
         'size': 156,
         'insns': 66,
         'kind': 'ret_cc4',
         'rets': [153],
         'sha': '88aed99ec78e79171e21be50264794a09f71933b8455a710e9c7de28e6d8d0a4',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|57|push|edi\n7|8b5604|mov|edx, dword ptr [esi + 4]\n10|83fa01|cmp|edx, 1\n13|7506|jne|0x6f04d165\n15|33c9|xor|ecx, ecx\n17|33ff|xor|edi, edi\n19|eb06|jmp|0x6f04d16b\n21|8b7d10|mov|edi, dword ptr [ebp + 0x10]\n24|8b4d0c|mov|ecx, dword ptr [ebp + 0xc]\n27|837e1000|cmp|dword ptr [esi + 0x10], 0\n31|7555|jne|0x6f04d1c6\n33|53|push|ebx\n34|85c9|test|ecx, ecx\n36|b898000000|mov|eax, 0x98\n41|6a00|push|0\n43|0f45c7|cmovne|eax, edi\n46|50|push|eax\n47|b8742d956f|mov|eax, 0x6f952d74\n52|0f45c1|cmovne|eax, ecx\n55|50|push|eax\n56|8b06|mov|eax, dword ptr [esi]\n58|0fafc2|imul|eax, edx\n61|83c004|add|eax, 4\n64|50|push|eax\n65|e892340d00|call|0x6f120628\n70|8b4e04|mov|ecx, dword ptr [esi + 4]\n73|8bd8|mov|ebx, eax\n75|33ff|xor|edi, edi\n77|8d5304|lea|edx, [ebx + 4]\n80|895610|mov|dword ptr [esi + 0x10], edx\n83|49|dec|ecx\n84|7411|je|0x6f04d1b7\n86|8b06|mov|eax, dword ptr [esi]\n88|47|inc|edi\n89|03c2|add|eax, edx\n91|8902|mov|dword ptr [edx], eax\n93|8bd0|mov|edx, eax\n95|8b4604|mov|eax, dword ptr [esi + 4]\n98|48|dec|eax\n99|3bf8|cmp|edi, eax\n101|72ef|jb|0x6f04d1a6\n103|c70200000000|mov|dword ptr [edx], 0\n109|8b460c|mov|eax, dword ptr [esi + 0xc]\n112|8903|mov|dword ptr [ebx], eax\n114|895e0c|mov|dword ptr [esi + 0xc], ebx\n117|5b|pop|ebx\n118|837d0800|cmp|dword ptr [ebp + 8], 0\n122|8b7e10|mov|edi, dword ptr [esi + 0x10]\n125|8b07|mov|eax, dword ptr [edi]\n127|894610|mov|dword ptr [esi + 0x10], eax\n130|740d|je|0x6f04d1e1\n132|ff36|push|dword ptr [esi]\n134|6a00|push|0\n136|57|push|edi\n137|e8dc447200|call|0x6f7716ba\n142|83c40c|add|esp, 0xc\n145|ff4608|inc|dword ptr [esi + 8]\n148|8bc7|mov|eax, edi\n150|5f|pop|edi\n151|5e|pop|esi\n152|5d|pop|ebp\n153|c20c00|ret|0xc',
        },
     'pool_free': {
         'start': 1862586864,
         'end': 1862586885,
         'size': 21,
         'insns': 9,
         'kind': 'ret_cc11',
         'rets': [18],
         'sha': '1727aa9ff8eaf1bfa0490cf974bf748651cc11b9106e2413f8f3f20aa352b394',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|8b5508|mov|edx, dword ptr [ebp + 8]\n6|8b4110|mov|eax, dword ptr [ecx + 0x10]\n9|8902|mov|dword ptr [edx], eax\n11|ff4908|dec|dword ptr [ecx + 8]\n14|895110|mov|dword ptr [ecx + 0x10], edx\n17|5d|pop|ebp\n18|c20c00|ret|0xc',
        },
     'pool_drain': {
         'start': 1862586608,
         'end': 1862586689,
         'size': 81,
         'insns': 31,
         'kind': 'ret_cc15',
         'rets': [78],
         'sha': '4733b1f1b771ca1d0f7e8050f3bf5db915cd67d02ee7b1247b9517958184d5d7',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|56|push|esi\n4|8bf1|mov|esi, ecx\n6|837e0c00|cmp|dword ptr [esi + 0xc], 0\n10|7432|je|0x6f04d12e\n12|8b4508|mov|eax, dword ptr [ebp + 8]\n15|85c0|test|eax, eax\n17|53|push|ebx\n18|57|push|edi\n19|bf7f000000|mov|edi, 0x7f\n24|bb742d956f|mov|ebx, 0x6f952d74\n29|0f457d0c|cmovne|edi, dword ptr [ebp + 0xc]\n33|0f45d8|cmovne|ebx, eax\n36|8b4e0c|mov|ecx, dword ptr [esi + 0xc]\n39|6a00|push|0\n41|57|push|edi\n42|53|push|ebx\n43|8b01|mov|eax, dword ptr [ecx]\n45|51|push|ecx\n46|89460c|mov|dword ptr [esi + 0xc], eax\n49|e8a8340d00|call|0x6f1205ce\n54|837e0c00|cmp|dword ptr [esi + 0xc], 0\n58|75e8|jne|0x6f04d114\n60|5f|pop|edi\n61|5b|pop|ebx\n62|c7461000000000|mov|dword ptr [esi + 0x10], 0\n69|c7460800000000|mov|dword ptr [esi + 8], 0\n76|5e|pop|esi\n77|5d|pop|ebp\n78|c20c00|ret|0xc',
        },
     '__onexitinit': {
         'start': 1870075584,
         'end': 1870075660,
         'size': 76,
         'insns': 25,
         'kind': 'window',
         'rets': [40, 75],
         'sha': 'b304059805f9935bb66a3de89248dd83fe195ad78502440658be8031720fa4c0',
         'seq': '0|56|push|esi\n1|6880000000|push|0x80\n6|ff153ce3946f|call|dword ptr [0x6f94e33c]\n12|59|pop|ecx\n13|8bf0|mov|esi, eax\n15|56|push|esi\n16|ff1508e1946f|call|dword ptr [0x6f94e108]\n22|a338a6bf6f|mov|dword ptr [0x6fbfa638], eax\n27|a334a6bf6f|mov|dword ptr [0x6fbfa634], eax\n32|85f6|test|esi, esi\n34|7505|jne|0x6f7716e9\n36|33c0|xor|eax, eax\n38|40|inc|eax\n39|5e|pop|esi\n40|c3|ret|\n41|832600|and|dword ptr [esi], 0\n44|e84b0f0000|call|0x6f77263c\n49|685c26776f|push|0x6f77265c\n54|e824fbffff|call|0x6f77121f\n59|c704248826776f|mov|dword ptr [esp], 0x6f772688\n66|e818fbffff|call|0x6f77121f\n71|59|pop|ecx\n72|33c0|xor|eax, eax\n74|5e|pop|esi\n75|c3|ret|',
        },
     'security_check_cookie': {
         'start': 1870074149,
         'end': 1870074164,
         'size': 15,
         'insns': 4,
         'kind': 'window',
         'rets': [],
         'sha': '3dd91d79a52df9327978d93e74a959d209fc4e31f9bdcf575aeff4826ecb700b',
         'seq': '0|3b0d74a7b66f|cmp|ecx, dword ptr [0x6fb6a774]\n6|7502|jne|0x6f77112f\n8|f3c3|repz ret|\n10|e92f0b0000|jmp|0x6f771c63',
        },
     'cleanup_6f772688': {
         'start': 1870079624,
         'end': 1870079636,
         'size': 12,
         'insns': 4,
         'kind': 'window',
         'rets': [11],
         'sha': '182b1663373b2145e98cc17be726564ad98c306cc773493a5b10f03838d31d17',
         'seq': '0|68c0e5be6f|push|0x6fbee5c0\n5|e8fe010000|call|0x6f772890\n10|59|pop|ecx\n11|c3|ret|',
        },
     'cb_d7e0': {
         'start': 1870190560,
         'end': 1870190621,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '4568387df2a35c6e7da601bdaa1f7896eafb865ddb0253a4a96138927575e86c',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8b86f0000|call|0x6f7947a0\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f78d81b\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f78d7fa\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f78d802\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_74d0': {
         'start': 1870296272,
         'end': 1870296333,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '3fc56c97ccf966ad0f88b1a626f6d7631605be73ecc3b2d396d59b589d587f33',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8884e0100|call|0x6f7bc360\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f7a750b\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f7a74ea\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f7a74f2\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_7590': {
         'start': 1870296464,
         'end': 1870296525,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '35bbf74bc58363bac44302fee7c0b6961e92a52feed74541d26e3d4ae3955a68',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8a84e0100|call|0x6f7bc440\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f7a75cb\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f7a75aa\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f7a75b2\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_7610': {
         'start': 1870296592,
         'end': 1870296653,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '53e4b55c4c73f4f88c5697fd990f7662e1ecad7556c83620bde61f04bdf0fb5b',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8b84e0100|call|0x6f7bc4d0\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f7a764b\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f7a762a\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f7a7632\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_de80': {
         'start': 1870913152,
         'end': 1870913213,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': 'f026ac988c218f578f0eca17c5a95d4f40167537b4242c6d97d62a4ec239ce57',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8b8320000|call|0x6f841140\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f83debb\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f83de9a\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f83dea2\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_8bf0': {
         'start': 1871023088,
         'end': 1871023149,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': 'f919c794b2ee570e041a74322374743ef4afd85de43e1c3877de76c567bfc909',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e818c50000|call|0x6f865110\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f858c2b\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f858c0a\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f858c12\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_8cb0': {
         'start': 1871023280,
         'end': 1871023341,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '478b4bbe8d6f804d95393a0bbe7cc2460e2e387e498b8f39650630ca825bc707',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e838c50000|call|0x6f8651f0\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f858ceb\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f858cca\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f858cd2\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_cfe0': {
         'start': 1871106016,
         'end': 1871106077,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '1122198a8756209296be579e3e244ad0b4815f668085aad3750ff1ba28ec94bd',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8388c0000|call|0x6f875c20\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f86d01b\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f86cffa\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f86d002\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_d020': {
         'start': 1871106080,
         'end': 1871106141,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': 'c1377fbf712c8518a1f8a433346df07583b24cc303eef125ecdd924693d77e33',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e8488c0000|call|0x6f875c70\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f86d05b\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f86d03a\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f86d042\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'cb_89b0': {
         'start': 1871153584,
         'end': 1871153645,
         'size': 61,
         'insns': 22,
         'kind': 'ret_cc3',
         'rets': [60],
         'sha': '572dd0184bec92654179a7e971c487969b808aaab8577c731774584dff3e0590',
         'seq': '0|56|push|esi\n1|8bf1|mov|esi, ecx\n3|e898120000|call|0x6f879c50\n8|8b5604|mov|edx, dword ptr [esi + 4]\n11|85d2|test|edx, edx\n13|742c|je|0x6f8789eb\n15|8b4e08|mov|ecx, dword ptr [esi + 8]\n18|85c9|test|ecx, ecx\n20|7f04|jg|0x6f8789ca\n22|f7d1|not|ecx\n24|eb08|jmp|0x6f8789d2\n26|8d4604|lea|eax, [esi + 4]\n29|2b4204|sub|eax, dword ptr [edx + 4]\n32|03c8|add|ecx, eax\n34|8911|mov|dword ptr [ecx], edx\n36|8b4e04|mov|ecx, dword ptr [esi + 4]\n39|8b4608|mov|eax, dword ptr [esi + 8]\n42|894104|mov|dword ptr [ecx + 4], eax\n45|c7460400000000|mov|dword ptr [esi + 4], 0\n52|c7460800000000|mov|dword ptr [esi + 8], 0\n59|5e|pop|esi\n60|c3|ret|',
        },
     'lease_exec_big@shape': {
         'start': 1870327968,
         'end': 1870328726,
         'size': 758,
         'insns': 208,
         'kind': 'ret_true_pad',
         'rets': [755],
         'sha': '01d111b394fd0f31234954e788268eae98c9a2045a5394171442b009691653af',
         'seq': '',
         'shape': True,
        },
     'owner_pre@shape': {
         'start': 1870365584,
         'end': 1870365816,
         'size': 232,
         'insns': 68,
         'kind': 'ret_cc8',
         'rets': [231],
         'sha': '840d21f1ed40c6a1ca57d0dd622f9d6da5a436244cf54f8eb827a2775d5446a3',
         'seq': '',
         'shape': True,
        },
     'task_lookup@shape': {
         'start': 1870366688,
         'end': 1870366841,
         'size': 153,
         'insns': 65,
         'kind': 'ret_cc7',
         'rets': [96, 150],
         'sha': 'cf61ed8f7efe7a95a721adc85ce2ad35773d838f249e46c5bb8655f549a1bf01',
         'seq': '',
         'shape': True,
        },
     'lock_enter_impl@shape': {
         'start': 1863681552,
         'end': 1863681717,
         'size': 165,
         'insns': 52,
         'kind': 'hit_cc',
         'rets': [83],
         'sha': '8478acee0fb2a12c0cb8a4e310dd9b493f12f0055fba149b4a3d1027d4df7cb3',
         'seq': '',
         'shape': True,
        },
     'lock_exit_impl@shape': {
         'start': 1863681744,
         'end': 1863681796,
         'size': 52,
         'insns': 21,
         'kind': 'ret_cc12',
         'rets': [51],
         'sha': 'b89eb2212cc7192c086a0d0aaae8dabb88afa20621cc768507468a509d12deb8',
         'seq': '',
         'shape': True,
        },
     'seh_3c0': {
         'start': 1872024512,
         'end': 1872024627,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': '73cfcad95261c34d258c81e40eefb5969d9510a4eab27fe4918f1a11abfa0a1b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|684e52936f|push|0x6f93524e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|68e0d7786f|push|0x6f78d7e0\n39|6a02|push|2\n41|6a0c|push|0xc\n43|6890e6be6f|push|0x6fbee690\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e81a47e2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a02|push|2\n67|6a0c|push|0xc\n69|6878e6be6f|push|0x6fbee678\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e80347e2ff|call|0x6f771b16\n83|b958e6be6f|mov|ecx, 0x6fbee658\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e8bc9d80ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_3c0': {
         'start': 1862370272,
         'end': 1862370403,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': 'a228e5ea57db7e1310391436bdcf1e1d97fd4eabf1b062c386e0baf502a3802e',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|680e52936f|push|0x6f93520e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b958e6be6f|mov|ecx, 0x6fbee658\n39|e834ec1300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a02|push|2\n56|6a0c|push|0xc\n58|6878e6be6f|push|0x6fbee678\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e889967500|call|0x6f771ab4\n75|68e0d7786f|push|0x6f78d7e0\n80|6860d6786f|push|0x6f78d660\n85|6a02|push|2\n87|6a0c|push|0xc\n89|6890e6be6f|push|0x6fbee690\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e86d967500|call|0x6f771ab4\n103|68c0d3946f|push|0x6f94d3c0\n108|e8ce8d7500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_3c0': {
         'start': 1871925838,
         'end': 1871925865,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '033c1bcfbcf44642467468a6850d3a4f93a5857d991632d2228629dd96094d25',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8c6bee3ff|call|0x6f771125\n17|b87091b46f|mov|eax, 0x6fb49170\n22|e9cbbfe3ff|jmp|0x6f771234',
        },
     'init_handler_3c0': {
         'start': 1871925774,
         'end': 1871925801,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'c0ab62414ac8c1ca82f37a13328f0121ca4e206458f068ee65ca91b030855639',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e806bfe3ff|call|0x6f771125\n17|b83c91b46f|mov|eax, 0x6fb4913c\n22|e90bc0e3ff|jmp|0x6f771234',
        },
     'seh_440': {
         'start': 1872024640,
         'end': 1872024755,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': '777093645f5b042b53188b1f7ee4cc610599800ee658052bbd97efd14fec951b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68ae84936f|push|0x6f9384ae\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|68e0d7786f|push|0x6f78d7e0\n39|6a02|push|2\n41|6a0c|push|0xc\n43|6890e6be6f|push|0x6fbee690\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e89a46e2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a02|push|2\n67|6a0c|push|0xc\n69|6878e6be6f|push|0x6fbee678\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e88346e2ff|call|0x6f771b16\n83|b958e6be6f|mov|ecx, 0x6fbee658\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e83c9d80ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_440': {
         'start': 1862370416,
         'end': 1862370547,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': 'cc138d12b6b287a8b34b4da88107b64cd5afb748bb518a8745c21dcce7d6b729',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68ae83936f|push|0x6f9383ae\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b958e6be6f|mov|ecx, 0x6fbee658\n39|e8a4eb1300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a02|push|2\n56|6a0c|push|0xc\n58|6878e6be6f|push|0x6fbee678\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e8f9957500|call|0x6f771ab4\n75|68e0d7786f|push|0x6f78d7e0\n80|6860d6786f|push|0x6f78d660\n85|6a02|push|2\n87|6a0c|push|0xc\n89|6890e6be6f|push|0x6fbee690\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e8dd957500|call|0x6f771ab4\n103|6840d4946f|push|0x6f94d440\n108|e83e8d7500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_440': {
         'start': 1871938734,
         'end': 1871938761,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '7e46151ee3c4492d560e00acb74088c78e41c4cb7ab88267078600a3acce0884',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8668ce3ff|call|0x6f771125\n17|b8a8c3b46f|mov|eax, 0x6fb4c3a8\n22|e96b8de3ff|jmp|0x6f771234',
        },
     'init_handler_440': {
         'start': 1871938478,
         'end': 1871938505,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '8f41c105300be8285a36a81d3636ac78dba83a2b96527328614aec7e47fb55d7',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8668de3ff|call|0x6f771125\n17|b874c3b46f|mov|eax, 0x6fb4c374\n22|e96b8ee3ff|jmp|0x6f771234',
        },
     'seh_4c0': {
         'start': 1872024768,
         'end': 1872024883,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': '38bb6e9468927fca68670cc3c35a602265180dc0927b2c2a453eaa65579021d0',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68ee84936f|push|0x6f9384ee\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|6810767a6f|push|0x6f7a7610\n39|6a01|push|1\n41|6a0c|push|0xc\n43|6888f8be6f|push|0x6fbef888\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e81a46e2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a01|push|1\n67|6a0c|push|0xc\n69|687cf8be6f|push|0x6fbef87c\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e80346e2ff|call|0x6f771b16\n83|b95cf8be6f|mov|ecx, 0x6fbef85c\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e8bc9c80ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_4c0': {
         'start': 1862370560,
         'end': 1862370691,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': '036cf871fb62f4f932120f3c1703d9aa651cc0fe07b48449a05febc5fb4e508b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68ee83936f|push|0x6f9383ee\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b95cf8be6f|mov|ecx, 0x6fbef85c\n39|e814eb1300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a01|push|1\n56|6a0c|push|0xc\n58|687cf8be6f|push|0x6fbef87c\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e869957500|call|0x6f771ab4\n75|6810767a6f|push|0x6f7a7610\n80|68f0547a6f|push|0x6f7a54f0\n85|6a01|push|1\n87|6a0c|push|0xc\n89|6888f8be6f|push|0x6fbef888\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e84d957500|call|0x6f771ab4\n103|68c0d4946f|push|0x6f94d4c0\n108|e8ae8c7500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_4c0': {
         'start': 1871938798,
         'end': 1871938825,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'ec8e7a38698fde8e52357306927ea0a87d55f1273a140c8f05083882e89dce89',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8268ce3ff|call|0x6f771125\n17|b878c4b46f|mov|eax, 0x6fb4c478\n22|e92b8de3ff|jmp|0x6f771234',
        },
     'init_handler_4c0': {
         'start': 1871938542,
         'end': 1871938569,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'b8efa64c6244b30965f1c01e51cb5dbfe3ed498954d174477d44d7fb0548a21f',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8268de3ff|call|0x6f771125\n17|b844c4b46f|mov|eax, 0x6fb4c444\n22|e92b8ee3ff|jmp|0x6f771234',
        },
     'seh_540': {
         'start': 1872024896,
         'end': 1872025019,
         'size': 123,
         'insns': 34,
         'kind': 'ret_cc5',
         'rets': [122],
         'sha': '9f5d5f3ba4b844c79193717400bbb6bd6df8b1b815ad01dea8d51f024235708d',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|682e85936f|push|0x6f93852e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|c745f024f8be6f|mov|dword ptr [ebp - 0x10], 0x6fbef824\n42|68d0747a6f|push|0x6f7a74d0\n47|6a01|push|1\n49|6a0c|push|0xc\n51|6850f8be6f|push|0x6fbef850\n56|c745fc01000000|mov|dword ptr [ebp - 4], 1\n63|e89245e2ff|call|0x6f771b16\n68|68f071156f|push|0x6f1571f0\n73|6a01|push|1\n75|6a0c|push|0xc\n77|6844f8be6f|push|0x6fbef844\n82|c645fc00|mov|byte ptr [ebp - 4], 0\n86|e87b45e2ff|call|0x6f771b16\n91|b924f8be6f|mov|ecx, 0x6fbef824\n96|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n103|e8349c80ff|call|0x6f1571e0\n108|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n111|64890d00000000|mov|dword ptr fs:[0], ecx\n118|59|pop|ecx\n119|8be5|mov|esp, ebp\n121|5d|pop|ebp\n122|c3|ret|',
        },
     'init_540': {
         'start': 1862370704,
         'end': 1862370853,
         'size': 149,
         'insns': 39,
         'kind': 'ret_cc11',
         'rets': [148],
         'sha': '7a1329f674479dc5362d1d2c7f8b9cf4a3e387e05af9ca7b33e8fcccc7d6f061',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|682e84936f|push|0x6f93842e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|b924f8be6f|mov|ecx, 0x6fbef824\n40|c745f024f8be6f|mov|dword ptr [ebp - 0x10], 0x6fbef824\n47|e87cea1300|call|0x6f157040\n52|68f071156f|push|0x6f1571f0\n57|680071156f|push|0x6f157100\n62|6a01|push|1\n64|6a0c|push|0xc\n66|6844f8be6f|push|0x6fbef844\n71|c745fc00000000|mov|dword ptr [ebp - 4], 0\n78|e8d1947500|call|0x6f771ab4\n83|68d0747a6f|push|0x6f7a74d0\n88|6850547a6f|push|0x6f7a5450\n93|6a01|push|1\n95|6a0c|push|0xc\n97|6850f8be6f|push|0x6fbef850\n102|c645fc01|mov|byte ptr [ebp - 4], 1\n106|e8b5947500|call|0x6f771ab4\n111|6840d5946f|push|0x6f94d540\n116|c70520f8be6f04d3a56f|mov|dword ptr [0x6fbef820], 0x6fa5d304\n126|e80c8c7500|call|0x6f77121f\n131|83c404|add|esp, 4\n134|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n137|64890d00000000|mov|dword ptr fs:[0], ecx\n144|59|pop|ecx\n145|8be5|mov|esp, ebp\n147|5d|pop|ebp\n148|c3|ret|',
        },
     'handler_540': {
         'start': 1871938862,
         'end': 1871938889,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'd947c7e2363b769248d6bb572613cc4db9a43d53f9814bcebcb8f06302b35532',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e8e68be3ff|call|0x6f771125\n17|b810c4b46f|mov|eax, 0x6fb4c410\n22|e9eb8ce3ff|jmp|0x6f771234',
        },
     'init_handler_540': {
         'start': 1871938606,
         'end': 1871938633,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'e3be44f3b953c577512b56b53cb1c1525f541e29185bda06d994bce35ef6e507',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e8e68ce3ff|call|0x6f771125\n17|b8dcc3b46f|mov|eax, 0x6fb4c3dc\n22|e9eb8de3ff|jmp|0x6f771234',
        },
     'seh_5c0': {
         'start': 1872025024,
         'end': 1872025147,
         'size': 123,
         'insns': 34,
         'kind': 'ret_cc5',
         'rets': [122],
         'sha': '1165c8cd1f91d8198172f95fcd3effbc6ffa19ae1fbb1ba9d53f06d41a978222',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|686e85936f|push|0x6f93856e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|c745f09cf8be6f|mov|dword ptr [ebp - 0x10], 0x6fbef89c\n42|6890757a6f|push|0x6f7a7590\n47|6a04|push|4\n49|6a0c|push|0xc\n51|68ecf8be6f|push|0x6fbef8ec\n56|c745fc01000000|mov|dword ptr [ebp - 4], 1\n63|e81245e2ff|call|0x6f771b16\n68|68f071156f|push|0x6f1571f0\n73|6a04|push|4\n75|6a0c|push|0xc\n77|68bcf8be6f|push|0x6fbef8bc\n82|c645fc00|mov|byte ptr [ebp - 4], 0\n86|e8fb44e2ff|call|0x6f771b16\n91|b99cf8be6f|mov|ecx, 0x6fbef89c\n96|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n103|e8b49b80ff|call|0x6f1571e0\n108|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n111|64890d00000000|mov|dword ptr fs:[0], ecx\n118|59|pop|ecx\n119|8be5|mov|esp, ebp\n121|5d|pop|ebp\n122|c3|ret|',
        },
     'init_5c0': {
         'start': 1862370864,
         'end': 1862371013,
         'size': 149,
         'insns': 39,
         'kind': 'ret_cc11',
         'rets': [148],
         'sha': 'bd7d8864147565e33be7b911608d4e55b58f5e34c4f3cc499ae98755f7520d9b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|686e84936f|push|0x6f93846e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|b99cf8be6f|mov|ecx, 0x6fbef89c\n40|c745f09cf8be6f|mov|dword ptr [ebp - 0x10], 0x6fbef89c\n47|e8dce91300|call|0x6f157040\n52|68f071156f|push|0x6f1571f0\n57|680071156f|push|0x6f157100\n62|6a04|push|4\n64|6a0c|push|0xc\n66|68bcf8be6f|push|0x6fbef8bc\n71|c745fc00000000|mov|dword ptr [ebp - 4], 0\n78|e831947500|call|0x6f771ab4\n83|6890757a6f|push|0x6f7a7590\n88|68b0547a6f|push|0x6f7a54b0\n93|6a04|push|4\n95|6a0c|push|0xc\n97|68ecf8be6f|push|0x6fbef8ec\n102|c645fc01|mov|byte ptr [ebp - 4], 1\n106|e815947500|call|0x6f771ab4\n111|68c0d5946f|push|0x6f94d5c0\n116|c70598f8be6f88d3a56f|mov|dword ptr [0x6fbef898], 0x6fa5d388\n126|e86c8b7500|call|0x6f77121f\n131|83c404|add|esp, 4\n134|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n137|64890d00000000|mov|dword ptr fs:[0], ecx\n144|59|pop|ecx\n145|8be5|mov|esp, ebp\n147|5d|pop|ebp\n148|c3|ret|',
        },
     'handler_5c0': {
         'start': 1871938926,
         'end': 1871938953,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '46188756231f2b34aaa8c591d212aa3345047ea2beb2b3e90cc80d8ad0f1b430',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e8a68be3ff|call|0x6f771125\n17|b8e0c4b46f|mov|eax, 0x6fb4c4e0\n22|e9ab8ce3ff|jmp|0x6f771234',
        },
     'init_handler_5c0': {
         'start': 1871938670,
         'end': 1871938697,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'a0ff2b1586ea7dc45baea80ae7a2412fbadad20b7b35a7cfca7a1470722ad7e3',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e8a68ce3ff|call|0x6f771125\n17|b8acc4b46f|mov|eax, 0x6fb4c4ac\n22|e9ab8de3ff|jmp|0x6f771234',
        },
     'seh_880': {
         'start': 1872025728,
         'end': 1872025851,
         'size': 123,
         'insns': 34,
         'kind': 'ret_cc5',
         'rets': [122],
         'sha': '84976d09efc15742bb7f8b446e8524d4fb168830d396a74789048b79dee58b82',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68ceba936f|push|0x6f93bace\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|c745f08c01bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf018c\n42|6880de836f|push|0x6f83de80\n47|6a01|push|1\n49|6a0c|push|0xc\n51|68b801bf6f|push|0x6fbf01b8\n56|c745fc01000000|mov|dword ptr [ebp - 4], 1\n63|e85242e2ff|call|0x6f771b16\n68|68f071156f|push|0x6f1571f0\n73|6a01|push|1\n75|6a0c|push|0xc\n77|68ac01bf6f|push|0x6fbf01ac\n82|c645fc00|mov|byte ptr [ebp - 4], 0\n86|e83b42e2ff|call|0x6f771b16\n91|b98c01bf6f|mov|ecx, 0x6fbf018c\n96|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n103|e8f49880ff|call|0x6f1571e0\n108|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n111|64890d00000000|mov|dword ptr fs:[0], ecx\n118|59|pop|ecx\n119|8be5|mov|esp, ebp\n121|5d|pop|ebp\n122|c3|ret|',
        },
     'init_880': {
         'start': 1862372304,
         'end': 1862372453,
         'size': 149,
         'insns': 39,
         'kind': 'ret_cc11',
         'rets': [148],
         'sha': '3c2620e187a6d992ed8fa71ab1439f77fef2c1ebaab9734d57246ed74b2e12a7',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|688eba936f|push|0x6f93ba8e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|b98c01bf6f|mov|ecx, 0x6fbf018c\n40|c745f08c01bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf018c\n47|e83ce41300|call|0x6f157040\n52|68f071156f|push|0x6f1571f0\n57|680071156f|push|0x6f157100\n62|6a01|push|1\n64|6a0c|push|0xc\n66|68ac01bf6f|push|0x6fbf01ac\n71|c745fc00000000|mov|dword ptr [ebp - 4], 0\n78|e8918e7500|call|0x6f771ab4\n83|6880de836f|push|0x6f83de80\n88|68a0dc836f|push|0x6f83dca0\n93|6a01|push|1\n95|6a0c|push|0xc\n97|68b801bf6f|push|0x6fbf01b8\n102|c645fc01|mov|byte ptr [ebp - 4], 1\n106|e8758e7500|call|0x6f771ab4\n111|6880d8946f|push|0x6f94d880\n116|c7058801bf6fa46ba66f|mov|dword ptr [0x6fbf0188], 0x6fa66ba4\n126|e8cc857500|call|0x6f77121f\n131|83c404|add|esp, 4\n134|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n137|64890d00000000|mov|dword ptr fs:[0], ecx\n144|59|pop|ecx\n145|8be5|mov|esp, ebp\n147|5d|pop|ebp\n148|c3|ret|',
        },
     'handler_880': {
         'start': 1871952590,
         'end': 1871952617,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '2cf505455bda76bb047fd3a5039d2bc6918f72dda0e22b5c288b79707ab0a8c1',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e84656e3ff|call|0x6f771125\n17|b844eab46f|mov|eax, 0x6fb4ea44\n22|e94b57e3ff|jmp|0x6f771234',
        },
     'init_handler_880': {
         'start': 1871952526,
         'end': 1871952553,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'da19ecc82dd0b4f647edf60c6f72d5327d7f73057e51acc4c333c3cdd0e55e02',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e88656e3ff|call|0x6f771125\n17|b810eab46f|mov|eax, 0x6fb4ea10\n22|e98b57e3ff|jmp|0x6f771234',
        },
     'seh_930': {
         'start': 1872025904,
         'end': 1872026027,
         'size': 123,
         'insns': 34,
         'kind': 'ret_cc5',
         'rets': [122],
         'sha': 'f4c81fcfa3a7a28eb9ab5e3a494110dfd3a394168f36ea0489fd512701ea8091',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|684ec9936f|push|0x6f93c94e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|c745f08c01bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf018c\n42|6880de836f|push|0x6f83de80\n47|6a01|push|1\n49|6a0c|push|0xc\n51|68b801bf6f|push|0x6fbf01b8\n56|c745fc01000000|mov|dword ptr [ebp - 4], 1\n63|e8a241e2ff|call|0x6f771b16\n68|68f071156f|push|0x6f1571f0\n73|6a01|push|1\n75|6a0c|push|0xc\n77|68ac01bf6f|push|0x6fbf01ac\n82|c645fc00|mov|byte ptr [ebp - 4], 0\n86|e88b41e2ff|call|0x6f771b16\n91|b98c01bf6f|mov|ecx, 0x6fbf018c\n96|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n103|e8449880ff|call|0x6f1571e0\n108|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n111|64890d00000000|mov|dword ptr fs:[0], ecx\n118|59|pop|ecx\n119|8be5|mov|esp, ebp\n121|5d|pop|ebp\n122|c3|ret|',
        },
     'init_930': {
         'start': 1862372624,
         'end': 1862372773,
         'size': 149,
         'insns': 39,
         'kind': 'ret_cc11',
         'rets': [148],
         'sha': '94769caf0eef369da7729f17a1d4338f2e18f9112172ad8e1342d0d40ac20885',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|680ec9936f|push|0x6f93c90e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|b98c01bf6f|mov|ecx, 0x6fbf018c\n40|c745f08c01bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf018c\n47|e8fce21300|call|0x6f157040\n52|68f071156f|push|0x6f1571f0\n57|680071156f|push|0x6f157100\n62|6a01|push|1\n64|6a0c|push|0xc\n66|68ac01bf6f|push|0x6fbf01ac\n71|c745fc00000000|mov|dword ptr [ebp - 4], 0\n78|e8518d7500|call|0x6f771ab4\n83|6880de836f|push|0x6f83de80\n88|68a0dc836f|push|0x6f83dca0\n93|6a01|push|1\n95|6a0c|push|0xc\n97|68b801bf6f|push|0x6fbf01b8\n102|c645fc01|mov|byte ptr [ebp - 4], 1\n106|e8358d7500|call|0x6f771ab4\n111|6830d9946f|push|0x6f94d930\n116|c7058801bf6fa46ba66f|mov|dword ptr [0x6fbf0188], 0x6fa66ba4\n126|e88c847500|call|0x6f77121f\n131|83c404|add|esp, 4\n134|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n137|64890d00000000|mov|dword ptr fs:[0], ecx\n144|59|pop|ecx\n145|8be5|mov|esp, ebp\n147|5d|pop|ebp\n148|c3|ret|',
        },
     'handler_930': {
         'start': 1871956302,
         'end': 1871956329,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'bc19401d43ff4f3fa0234b1404c6f68da5a21ca13e5d94fd9718b52f2a3ce77c',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e8c647e3ff|call|0x6f771125\n17|b830f7b46f|mov|eax, 0x6fb4f730\n22|e9cb48e3ff|jmp|0x6f771234',
        },
     'init_handler_930': {
         'start': 1871956238,
         'end': 1871956265,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '97e06595ed79a9bce8e97e8402aa09f6a7321f937d0e165340187db720537f16',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e80648e3ff|call|0x6f771125\n17|b8fcf6b46f|mov|eax, 0x6fb4f6fc\n22|e90b49e3ff|jmp|0x6f771234',
        },
     'seh_9c0': {
         'start': 1872026048,
         'end': 1872026163,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': 'b6ef8dc8a1610e1aeda17486e5b301e60cf6c078f78e31328fef557b06a0174e',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|684ee8936f|push|0x6f93e84e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|68f08b856f|push|0x6f858bf0\n39|6a01|push|1\n41|6a0c|push|0xc\n43|686414bf6f|push|0x6fbf1464\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e81a41e2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a01|push|1\n67|6a0c|push|0xc\n69|685814bf6f|push|0x6fbf1458\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e80341e2ff|call|0x6f771b16\n83|b93814bf6f|mov|ecx, 0x6fbf1438\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e8bc9780ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_9c0': {
         'start': 1862372816,
         'end': 1862372947,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': '4ebeab8954d8f4dc67ff6cf968231592bb54ad81608657b754a8bfd4122205d9',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68cee7936f|push|0x6f93e7ce\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b93814bf6f|mov|ecx, 0x6fbf1438\n39|e844e21300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a01|push|1\n56|6a0c|push|0xc\n58|685814bf6f|push|0x6fbf1458\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e8998c7500|call|0x6f771ab4\n75|68f08b856f|push|0x6f858bf0\n80|68607e856f|push|0x6f857e60\n85|6a01|push|1\n87|6a0c|push|0xc\n89|686414bf6f|push|0x6fbf1464\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e87d8c7500|call|0x6f771ab4\n103|68c0d9946f|push|0x6f94d9c0\n108|e8de837500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_9c0': {
         'start': 1871964238,
         'end': 1871964265,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '4ea7d02684d18ea4f0db29072262568c31b602eca34a59f590640cf6d5f546de',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8c628e3ff|call|0x6f771125\n17|b84c14b56f|mov|eax, 0x6fb5144c\n22|e9cb29e3ff|jmp|0x6f771234',
        },
     'init_handler_9c0': {
         'start': 1871964110,
         'end': 1871964137,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '18d3c743b993880cbe215632d44c56063c976ac53bd3e250d621ee395a0c5284',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e84629e3ff|call|0x6f771125\n17|b81814b56f|mov|eax, 0x6fb51418\n22|e94b2ae3ff|jmp|0x6f771234',
        },
     'seh_a40': {
         'start': 1872026176,
         'end': 1872026299,
         'size': 123,
         'insns': 34,
         'kind': 'ret_cc5',
         'rets': [122],
         'sha': '2d92f4fb25575ef236e2aadaabd0b023596c8f75b07963d18708df2e0cb23a5b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|688ee8936f|push|0x6f93e88e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|c745f07414bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf1474\n42|68b08c856f|push|0x6f858cb0\n47|6a08|push|8\n49|6a0c|push|0xc\n51|68f414bf6f|push|0x6fbf14f4\n56|c745fc01000000|mov|dword ptr [ebp - 4], 1\n63|e89240e2ff|call|0x6f771b16\n68|68f071156f|push|0x6f1571f0\n73|6a08|push|8\n75|6a0c|push|0xc\n77|689414bf6f|push|0x6fbf1494\n82|c645fc00|mov|byte ptr [ebp - 4], 0\n86|e87b40e2ff|call|0x6f771b16\n91|b97414bf6f|mov|ecx, 0x6fbf1474\n96|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n103|e8349780ff|call|0x6f1571e0\n108|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n111|64890d00000000|mov|dword ptr fs:[0], ecx\n118|59|pop|ecx\n119|8be5|mov|esp, ebp\n121|5d|pop|ebp\n122|c3|ret|',
        },
     'init_a40': {
         'start': 1862372960,
         'end': 1862373109,
         'size': 149,
         'insns': 39,
         'kind': 'ret_cc11',
         'rets': [148],
         'sha': 'ef7f4a2146cd3a366b124772a19d2537db7fc28bc7d5f36ff9e7359e73e9c08f',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|680ee8936f|push|0x6f93e80e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|b97414bf6f|mov|ecx, 0x6fbf1474\n40|c745f07414bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf1474\n47|e8ace11300|call|0x6f157040\n52|68f071156f|push|0x6f1571f0\n57|680071156f|push|0x6f157100\n62|6a08|push|8\n64|6a0c|push|0xc\n66|689414bf6f|push|0x6fbf1494\n71|c745fc00000000|mov|dword ptr [ebp - 4], 0\n78|e8018c7500|call|0x6f771ab4\n83|68b08c856f|push|0x6f858cb0\n88|68c07e856f|push|0x6f857ec0\n93|6a08|push|8\n95|6a0c|push|0xc\n97|68f414bf6f|push|0x6fbf14f4\n102|c645fc01|mov|byte ptr [ebp - 4], 1\n106|e8e58b7500|call|0x6f771ab4\n111|6840da946f|push|0x6f94da40\n116|c7057014bf6fd078a66f|mov|dword ptr [0x6fbf1470], 0x6fa678d0\n126|e83c837500|call|0x6f77121f\n131|83c404|add|esp, 4\n134|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n137|64890d00000000|mov|dword ptr fs:[0], ecx\n144|59|pop|ecx\n145|8be5|mov|esp, ebp\n147|5d|pop|ebp\n148|c3|ret|',
        },
     'handler_a40': {
         'start': 1871964302,
         'end': 1871964329,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '63f395c86ba52084c3cda24d7b2efb2f58a2933a1547b5b023caaec3f1ea02eb',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e88628e3ff|call|0x6f771125\n17|b81407b56f|mov|eax, 0x6fb50714\n22|e98b29e3ff|jmp|0x6f771234',
        },
     'init_handler_a40': {
         'start': 1871964174,
         'end': 1871964201,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '3ef52c8b34652b4c3ec0544d2c5a9855c4a22bf5ff08069e2244012ce3f9bcbb',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e80629e3ff|call|0x6f771125\n17|b8e006b56f|mov|eax, 0x6fb506e0\n22|e90b2ae3ff|jmp|0x6f771234',
        },
     'seh_ad0': {
         'start': 1872026320,
         'end': 1872026435,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': '8bebc9dfd25a7d7ad2eadaee5fc0447565370578b0cfc472241b71cecc23153a',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|684efd936f|push|0x6f93fd4e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|68e0cf866f|push|0x6f86cfe0\n39|6a01|push|1\n41|6a0c|push|0xc\n43|683816bf6f|push|0x6fbf1638\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e80a40e2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a01|push|1\n67|6a0c|push|0xc\n69|682c16bf6f|push|0x6fbf162c\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e8f33fe2ff|call|0x6f771b16\n83|b90c16bf6f|mov|ecx, 0x6fbf160c\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e8ac9680ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_ad0': {
         'start': 1862373152,
         'end': 1862373283,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': 'cf2e93d412db5c8e62d6109a3d2fb8106c1226ea862e9d508784ca81c4cde2fe',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|688efc936f|push|0x6f93fc8e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b90c16bf6f|mov|ecx, 0x6fbf160c\n39|e8f4e01300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a01|push|1\n56|6a0c|push|0xc\n58|682c16bf6f|push|0x6fbf162c\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e8498b7500|call|0x6f771ab4\n75|68e0cf866f|push|0x6f86cfe0\n80|6800c6866f|push|0x6f86c600\n85|6a01|push|1\n87|6a0c|push|0xc\n89|683816bf6f|push|0x6fbf1638\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e82d8b7500|call|0x6f771ab4\n103|68d0da946f|push|0x6f94dad0\n108|e88e827500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_ad0': {
         'start': 1871969614,
         'end': 1871969641,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'd77025dddb637153b49c7f826b4c44b5d1530e15f0edcc0280d47faf2fbc57c2',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8c613e3ff|call|0x6f771125\n17|b8d41eb56f|mov|eax, 0x6fb51ed4\n22|e9cb14e3ff|jmp|0x6f771234',
        },
     'init_handler_ad0': {
         'start': 1871969422,
         'end': 1871969449,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '81a74f9a50d8f105854f7c171db0a717e0782689f141d59d820467b8a66d2a51',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e88614e3ff|call|0x6f771125\n17|b8a01eb56f|mov|eax, 0x6fb51ea0\n22|e98b15e3ff|jmp|0x6f771234',
        },
     'seh_b50': {
         'start': 1872026448,
         'end': 1872026563,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': 'd1901dc19a07cade54634b0acd2907f9c406e6ef372b988dc6692e17ff6f3ce8',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|688efd936f|push|0x6f93fd8e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|6820d0866f|push|0x6f86d020\n39|6a01|push|1\n41|6a0c|push|0xc\n43|680016bf6f|push|0x6fbf1600\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e88a3fe2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a01|push|1\n67|6a0c|push|0xc\n69|68f415bf6f|push|0x6fbf15f4\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e8733fe2ff|call|0x6f771b16\n83|b9d415bf6f|mov|ecx, 0x6fbf15d4\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e82c9680ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_b50': {
         'start': 1862373296,
         'end': 1862373427,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': 'dd4dc2a037d784b0039813ef096ba4083d948fc6f6d8da9b936bb0b614c6612f',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68cefc936f|push|0x6f93fcce\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b9d415bf6f|mov|ecx, 0x6fbf15d4\n39|e864e01300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a01|push|1\n56|6a0c|push|0xc\n58|68f415bf6f|push|0x6fbf15f4\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e8b98a7500|call|0x6f771ab4\n75|6820d0866f|push|0x6f86d020\n80|6820c6866f|push|0x6f86c620\n85|6a01|push|1\n87|6a0c|push|0xc\n89|680016bf6f|push|0x6fbf1600\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e89d8a7500|call|0x6f771ab4\n103|6850db946f|push|0x6f94db50\n108|e8fe817500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_b50': {
         'start': 1871969678,
         'end': 1871969705,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '3d83aa69b4e900c1b29e26ba2765d22833b1bfcff035b8adda81040097472350',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e88613e3ff|call|0x6f771125\n17|b86c1eb56f|mov|eax, 0x6fb51e6c\n22|e98b14e3ff|jmp|0x6f771234',
        },
     'init_handler_b50': {
         'start': 1871969486,
         'end': 1871969513,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': 'dd7e7f534dca368b8ef7d3ca3820734aaac37d8f33a1cc4d2f3a630349aaf4a9',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e84614e3ff|call|0x6f771125\n17|b8381eb56f|mov|eax, 0x6fb51e38\n22|e94b15e3ff|jmp|0x6f771234',
        },
     'seh_be0': {
         'start': 1872026592,
         'end': 1872026715,
         'size': 123,
         'insns': 34,
         'kind': 'ret_cc5',
         'rets': [122],
         'sha': 'a6d80dcff15bafe9dc1301c7219da4b51987f6adb1d42a79009b749c3a96508b',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68cefd936f|push|0x6f93fdce\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|c745f06415bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf1564\n42|68b08c856f|push|0x6f858cb0\n47|6a01|push|1\n49|6a0c|push|0xc\n51|689015bf6f|push|0x6fbf1590\n56|c745fc01000000|mov|dword ptr [ebp - 4], 1\n63|e8f23ee2ff|call|0x6f771b16\n68|68f071156f|push|0x6f1571f0\n73|6a01|push|1\n75|6a0c|push|0xc\n77|688415bf6f|push|0x6fbf1584\n82|c645fc00|mov|byte ptr [ebp - 4], 0\n86|e8db3ee2ff|call|0x6f771b16\n91|b96415bf6f|mov|ecx, 0x6fbf1564\n96|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n103|e8949580ff|call|0x6f1571e0\n108|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n111|64890d00000000|mov|dword ptr fs:[0], ecx\n118|59|pop|ecx\n119|8be5|mov|esp, ebp\n121|5d|pop|ebp\n122|c3|ret|',
        },
     'init_be0': {
         'start': 1862373504,
         'end': 1862373653,
         'size': 149,
         'insns': 39,
         'kind': 'ret_cc11',
         'rets': [148],
         'sha': '858d3bfedc4e83a509e622686273ccc9b118ba7a298cad79f6bad05cf744bd48',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|680efd936f|push|0x6f93fd0e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|51|push|ecx\n18|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n23|33c5|xor|eax, ebp\n25|50|push|eax\n26|8d45f4|lea|eax, [ebp - 0xc]\n29|64a300000000|mov|dword ptr fs:[0], eax\n35|b96415bf6f|mov|ecx, 0x6fbf1564\n40|c745f06415bf6f|mov|dword ptr [ebp - 0x10], 0x6fbf1564\n47|e88cdf1300|call|0x6f157040\n52|68f071156f|push|0x6f1571f0\n57|680071156f|push|0x6f157100\n62|6a01|push|1\n64|6a0c|push|0xc\n66|688415bf6f|push|0x6fbf1584\n71|c745fc00000000|mov|dword ptr [ebp - 4], 0\n78|e8e1897500|call|0x6f771ab4\n83|68b08c856f|push|0x6f858cb0\n88|68c07e856f|push|0x6f857ec0\n93|6a01|push|1\n95|6a0c|push|0xc\n97|689015bf6f|push|0x6fbf1590\n102|c645fc01|mov|byte ptr [ebp - 4], 1\n106|e8c5897500|call|0x6f771ab4\n111|68e0db946f|push|0x6f94dbe0\n116|c7056015bf6f147aa66f|mov|dword ptr [0x6fbf1560], 0x6fa67a14\n126|e81c817500|call|0x6f77121f\n131|83c404|add|esp, 4\n134|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n137|64890d00000000|mov|dword ptr fs:[0], ecx\n144|59|pop|ecx\n145|8be5|mov|esp, ebp\n147|5d|pop|ebp\n148|c3|ret|',
        },
     'handler_be0': {
         'start': 1871969742,
         'end': 1871969769,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '088b7b9b67be2dd27af954b53f989b95b9438c1a66ab75d0a05f56f8f5ede308',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e84613e3ff|call|0x6f771125\n17|b8901ab56f|mov|eax, 0x6fb51a90\n22|e94b14e3ff|jmp|0x6f771234',
        },
     'init_handler_be0': {
         'start': 1871969550,
         'end': 1871969577,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '1f96ed301fce2c6c62f60255de1563e12914f8634cc338e89c5081ff1d35289f',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4af8|mov|ecx, dword ptr [edx - 8]\n10|33c8|xor|ecx, eax\n12|e80614e3ff|call|0x6f771125\n17|b85c1ab56f|mov|eax, 0x6fb51a5c\n22|e90b15e3ff|jmp|0x6f771234',
        },
     'seh_cb0': {
         'start': 1872026800,
         'end': 1872026915,
         'size': 115,
         'insns': 32,
         'kind': 'ret_cc13',
         'rets': [114],
         'sha': 'de130b67cb82ff1bdcc9f453bf48019ae083bc3c40ebb3e58af60423f90beacf',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|68ae04946f|push|0x6f9404ae\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|68b089876f|push|0x6f8789b0\n39|6a01|push|1\n41|6a0c|push|0xc\n43|689416bf6f|push|0x6fbf1694\n48|c745fc01000000|mov|dword ptr [ebp - 4], 1\n55|e82a3ee2ff|call|0x6f771b16\n60|68f071156f|push|0x6f1571f0\n65|6a01|push|1\n67|6a0c|push|0xc\n69|688816bf6f|push|0x6fbf1688\n74|c645fc00|mov|byte ptr [ebp - 4], 0\n78|e8133ee2ff|call|0x6f771b16\n83|b96816bf6f|mov|ecx, 0x6fbf1668\n88|c745fcffffffff|mov|dword ptr [ebp - 4], 0xffffffff\n95|e8cc9480ff|call|0x6f1571e0\n100|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n103|64890d00000000|mov|dword ptr fs:[0], ecx\n110|59|pop|ecx\n111|8be5|mov|esp, ebp\n113|5d|pop|ebp\n114|c3|ret|',
        },
     'init_cb0': {
         'start': 1862373744,
         'end': 1862373875,
         'size': 131,
         'insns': 36,
         'kind': 'ret_cc13',
         'rets': [130],
         'sha': '48ba85c69b1ad67b0f2d69e3a991218b8cb2bf1ceeba64ea7ab039f543929f73',
         'seq': '0|55|push|ebp\n1|8bec|mov|ebp, esp\n3|6aff|push|-1\n5|686e04946f|push|0x6f94046e\n10|64a100000000|mov|eax, dword ptr fs:[0]\n16|50|push|eax\n17|a174a7b66f|mov|eax, dword ptr [0x6fb6a774]\n22|33c5|xor|eax, ebp\n24|50|push|eax\n25|8d45f4|lea|eax, [ebp - 0xc]\n28|64a300000000|mov|dword ptr fs:[0], eax\n34|b96816bf6f|mov|ecx, 0x6fbf1668\n39|e8a4de1300|call|0x6f157040\n44|68f071156f|push|0x6f1571f0\n49|680071156f|push|0x6f157100\n54|6a01|push|1\n56|6a0c|push|0xc\n58|688816bf6f|push|0x6fbf1688\n63|c745fc00000000|mov|dword ptr [ebp - 4], 0\n70|e8f9887500|call|0x6f771ab4\n75|68b089876f|push|0x6f8789b0\n80|681087876f|push|0x6f878710\n85|6a01|push|1\n87|6a0c|push|0xc\n89|689416bf6f|push|0x6fbf1694\n94|c645fc01|mov|byte ptr [ebp - 4], 1\n98|e8dd887500|call|0x6f771ab4\n103|68b0dc946f|push|0x6f94dcb0\n108|e83e807500|call|0x6f77121f\n113|83c404|add|esp, 4\n116|8b4df4|mov|ecx, dword ptr [ebp - 0xc]\n119|64890d00000000|mov|dword ptr fs:[0], ecx\n126|59|pop|ecx\n127|8be5|mov|esp, ebp\n129|5d|pop|ebp\n130|c3|ret|',
        },
     'handler_cb0': {
         'start': 1871971502,
         'end': 1871971529,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '78c49ba77a9858cd881310ee540c16d6aba76a84f20cfd306e86648cf1430d61',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8660ce3ff|call|0x6f771125\n17|b8ac28b56f|mov|eax, 0x6fb528ac\n22|e96b0de3ff|jmp|0x6f771234',
        },
     'init_handler_cb0': {
         'start': 1871971438,
         'end': 1871971465,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '88398aa0d7c1a20d68ebef6d1e3df32158c44977979933ab193ad56ca097d423',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4afc|mov|ecx, dword ptr [edx - 4]\n10|33c8|xor|ecx, eax\n12|e8a60ce3ff|call|0x6f771125\n17|b87828b56f|mov|eax, 0x6fb52878\n22|e9ab0de3ff|jmp|0x6f771234',
        },
     'stack_owner_handler': {
         'start': 1871939112,
         'end': 1871939139,
         'size': 27,
         'insns': 7,
         'kind': 'window',
         'rets': [],
         'sha': '15a6cfaf31f058f9593aa88be2d74a1e3ff1f1d7d4d1d18599b57bc6e3534785',
         'seq': '0|8b542408|mov|edx, dword ptr [esp + 8]\n4|8d420c|lea|eax, [edx + 0xc]\n7|8b4ad8|mov|ecx, dword ptr [edx - 0x28]\n10|33c8|xor|ecx, eax\n12|e8ec8ae3ff|call|0x6f771125\n17|b8e89ab46f|mov|eax, 0x6fb49ae8\n22|e9f18be3ff|jmp|0x6f771234',
        },
     'stack_elem_funclet': {
         'start': 1871939104,
         'end': 1871939112,
         'size': 8,
         'insns': 2,
         'kind': 'funclet',
         'sha': 'f9a2dc52874cb22ab9c5560eb13e26045bcbfba9ed7431611f506e591865994f',
         'seq': '0|8d4de8|lea|ecx, [ebp - 0x18]\n3|e968efe6ff|jmp|0x6f7a7590',
        },
    },
 'thunks': {
     'dllonexit': [1870078890, 1872028532, 'MSVCR120.dll!__dllonexit'],
     'lock': [1870078872, 1872028544, 'MSVCR120.dll!_lock'],
     'unlock': [1870078878, 1872028540, 'MSVCR120.dll!_unlock'],
     'calloc_crt': [1870078884, 1872028536, 'MSVCR120.dll!_calloc_crt'],
     'initterm': [1870079612, 1872028472, 'MSVCR120.dll!_initterm'],
     'initterm_e': [1870079618, 1872028468, 'MSVCR120.dll!_initterm_e'],
     'memset': [1870075578, 1872028784, 'MSVCR120.dll!memset'],
     'GSHandlerCheck': [1870079660, 1872028448, 'MSVCR120.dll!_except_handler4_common'],
     'CxxFrameHandler3': [1870074420, 1872028800, 'MSVCR120.dll!__CxxFrameHandler3'],
     'purecall': [1870074164, 1872028804, 'MSVCR120.dll!_purecall'],
     'storm401': [1863452200, 1872029304, 'Storm.dll!#401'],
     'storm403': [1863452110, 1872029128, 'Storm.dll!#403'],
    },
 'iat': {
     1872028264: 'KERNEL32.dll!InitializeCriticalSection',
     1872028296: 'KERNEL32.dll!DeleteCriticalSection',
     1872028292: 'KERNEL32.dll!LeaveCriticalSection',
     1872028800: 'MSVCR120.dll!__CxxFrameHandler3',
     1872028804: 'MSVCR120.dll!_purecall',
     1872027908: 'KERNEL32.dll!DecodePointer',
     1872027912: 'KERNEL32.dll!EncodePointer',
     1872028528: 'MSVCR120.dll!_onexit',
     1872028532: 'MSVCR120.dll!__dllonexit',
     1872028544: 'MSVCR120.dll!_lock',
     1872028540: 'MSVCR120.dll!_unlock',
     1872028472: 'MSVCR120.dll!_initterm',
     1872028468: 'MSVCR120.dll!_initterm_e',
     1872028476: 'MSVCR120.dll!_malloc_crt',
     1872028536: 'MSVCR120.dll!_calloc_crt',
     1872028508: 'MSVCR120.dll!free',
     1872028784: 'MSVCR120.dll!memset',
     1872028448: 'MSVCR120.dll!_except_handler4_common',
     1872027896: 'KERNEL32.dll!DisableThreadLibraryCalls',
     1872029304: 'Storm.dll!#401',
     1872029128: 'Storm.dll!#403',
     1872028716: 'MSVCR120.dll!qsort',
    },
 'pairs': {
     '3c0': {
         'seh': 1872024512,
         'init': 1862370272,
         'scope': 1871925838,
         'init_scope': 1871925774,
         'seh_fi': 1874104688,
         'init_fi': 1874104636,
         'seh_funcinfo': {
             'fi': 1874104688,
             'fields': [429065506, 2, 1874104672, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871925808,
                         'end': 1871925818,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '92494e4d7ddf3e7869104d345cf73c55fb1038e8b1c0440d9013398ec1a3cb8f',
                         'seq': '0|b958e6be6f|mov|ecx, 0x6fbee658\n5|e9a61f82ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871925818,
                         'end': 1871925838,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'e5e0f90e40e121d496544611f3c4a1b8445e01acb892deb5e4ad3ee35293da8f',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a02|push|2\n7|6a0c|push|0xc\n9|6878e6be6f|push|0x6fbee678\n14|e8c9c8e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874104636,
             'fields': [429065506, 2, 1874104620, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871925744,
                         'end': 1871925754,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '20154b56d3b055b57fd693e1cad157f15a3b65c31d41a1792f7b038fbb79d43c',
                         'seq': '0|b958e6be6f|mov|ecx, 0x6fbee658\n5|e9e61f82ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871925754,
                         'end': 1871925774,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'cf9181e53bf5a15eb7dfb94bc1f672aa983c783789d62964d375c7b6e211a5de',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a02|push|2\n7|6a0c|push|0xc\n9|6878e6be6f|push|0x6fbee678\n14|e809c9e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870190176,
         'seh_dw': {
             '.text': [1872024518],
            },
         'init_dw': {
             '.text': [1862370278],
            },
        },
     '440': {
         'seh': 1872024640,
         'init': 1862370416,
         'scope': 1871938734,
         'init_scope': 1871938478,
         'seh_fi': 1874117544,
         'init_fi': 1874117492,
         'seh_funcinfo': {
             'fi': 1874117544,
             'fields': [429065506, 2, 1874117528, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938704,
                         'end': 1871938714,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '0802a3f7235f6e5b10351e5984aaea42440c9fee213c0acf5a5f2b1c824a7d62',
                         'seq': '0|b958e6be6f|mov|ecx, 0x6fbee658\n5|e946ed81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938714,
                         'end': 1871938734,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'd0fd695799a9d30b1c656227e95c9589693604c2419def62da2bc940f636dfd0',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a02|push|2\n7|6a0c|push|0xc\n9|6878e6be6f|push|0x6fbee678\n14|e86996e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874117492,
             'fields': [429065506, 2, 1874117476, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938448,
                         'end': 1871938458,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '6077923e3bf38086130576ee3daa321127be805f4fe4185222183711fb3aa4d3',
                         'seq': '0|b958e6be6f|mov|ecx, 0x6fbee658\n5|e946ee81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938458,
                         'end': 1871938478,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '8cca302eb387ba3e0a5366dba1879c24045a7a7db3adbbaa2295d03a36c2fae3',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a02|push|2\n7|6a0c|push|0xc\n9|6878e6be6f|push|0x6fbee678\n14|e86997e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870190176,
         'seh_dw': {
             '.text': [1872024646],
            },
         'init_dw': {
             '.text': [1862370422],
            },
        },
     '4c0': {
         'seh': 1872024768,
         'init': 1862370560,
         'scope': 1871938798,
         'init_scope': 1871938542,
         'seh_fi': 1874117752,
         'init_fi': 1874117700,
         'seh_funcinfo': {
             'fi': 1874117752,
             'fields': [429065506, 2, 1874117736, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938768,
                         'end': 1871938778,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '6bbf818798263b4383c1ba4b6678501b83c83f5a312ecc16b319967a7c07785d',
                         'seq': '0|b95cf8be6f|mov|ecx, 0x6fbef85c\n5|e906ed81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938778,
                         'end': 1871938798,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '6b7cabdc7cda6223fed2cf37ff1898086072a0244191178268c9326027e54b91',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|687cf8be6f|push|0x6fbef87c\n14|e82996e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874117700,
             'fields': [429065506, 2, 1874117684, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938512,
                         'end': 1871938522,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': 'c8fad15f3c8114bea33f9be7c80c77763660a35082b329e87b453463dac5789a',
                         'seq': '0|b95cf8be6f|mov|ecx, 0x6fbef85c\n5|e906ee81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938522,
                         'end': 1871938542,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'fc217a355ebbb981ef3c8188cf9a06d6a2c1c86c82118f2d98c06e2fa532973d',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|687cf8be6f|push|0x6fbef87c\n14|e82997e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870288112,
         'seh_dw': {
             '.text': [1872024774],
            },
         'init_dw': {
             '.text': [1862370566],
            },
        },
     '540': {
         'seh': 1872024896,
         'init': 1862370704,
         'scope': 1871938862,
         'init_scope': 1871938606,
         'seh_fi': 1874117648,
         'init_fi': 1874117596,
         'seh_funcinfo': {
             'fi': 1874117648,
             'fields': [429065506, 2, 1874117632, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938832,
                         'end': 1871938840,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '16c023a941299b1366cece2a1c6f7a40162e4d3c199dbbb43e32eebf6a617a3e',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9c8ec81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938840,
                         'end': 1871938862,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': '1ee2bf073d16a1921bc0efc3bd7e4fa204cfbfb865d5950d1216174a3d26335e',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8e995e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874117596,
             'fields': [429065506, 2, 1874117580, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938576,
                         'end': 1871938584,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '209fe5f0e13ef768c24d21df245ca4082771d3f49f7f794a0708d476cd85e75e',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9c8ed81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938584,
                         'end': 1871938606,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'c2d0e4882f2926a2cb8a20a1cf3bcb3744e9ac912a8ebb955cdac20fa39bab76',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8e996e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870287952,
         'seh_dw': {
             '.text': [1872024902],
            },
         'init_dw': {
             '.text': [1862370710],
            },
        },
     '5c0': {
         'seh': 1872025024,
         'init': 1862370864,
         'scope': 1871938926,
         'init_scope': 1871938670,
         'seh_fi': 1874117856,
         'init_fi': 1874117804,
         'seh_funcinfo': {
             'fi': 1874117856,
             'fields': [429065506, 2, 1874117840, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938896,
                         'end': 1871938904,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': 'c2ecb1420e73ee592831aca772e385008bcd56a2dccfb5f27f2813f96603afd1',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e988ec81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938904,
                         'end': 1871938926,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': '826df2451fbd41d5eebb6e129b31cdbcb26715b4336b62c81d4e93f67361a1cd',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a04|push|4\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8a995e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874117804,
             'fields': [429065506, 2, 1874117788, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871938640,
                         'end': 1871938648,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '87516134559a67a0e4a8e3ced00dabf7fcdd120de42a1152cfba820467d63e59',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e988ed81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871938648,
                         'end': 1871938670,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'dd4a265d2089c13592366df76400d1ae0c7b916acdd17b9e4b765c061d2e7ed1',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a04|push|4\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8a996e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870288048,
         'seh_dw': {
             '.text': [1872025030],
            },
         'init_dw': {
             '.text': [1862370870],
            },
        },
     '880': {
         'seh': 1872025728,
         'init': 1862372304,
         'scope': 1871952590,
         'init_scope': 1871952526,
         'seh_fi': 1874127428,
         'init_fi': 1874127376,
         'seh_funcinfo': {
             'fi': 1874127428,
             'fields': [429065506, 2, 1874127412, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871952560,
                         'end': 1871952568,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': 'cfc34882795540715be19f4df2d8ee3993e698df2330d7ce95711009e6746bae',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e928b781ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871952568,
                         'end': 1871952590,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': '6873a5406254529e01651f30cf70327f786599ed92d6558c39563d298a1392ba',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e84960e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874127376,
             'fields': [429065506, 2, 1874127360, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871952496,
                         'end': 1871952504,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '89ceef6a44a38f01919dc2c964ceca45d538e7db57e657fc8a4faa25b20165bf',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e968b781ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871952504,
                         'end': 1871952526,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'aa16ec08c8dfa4df0fcf89e02683d66d05bc23425a62e09bd3bd70829008be72',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e88960e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870912672,
         'seh_dw': {
             '.text': [1872025734],
            },
         'init_dw': {
             '.text': [1862372310],
            },
        },
     '930': {
         'seh': 1872025904,
         'init': 1862372624,
         'scope': 1871956302,
         'init_scope': 1871956238,
         'seh_fi': 1874130736,
         'init_fi': 1874130684,
         'seh_funcinfo': {
             'fi': 1874130736,
             'fields': [429065506, 2, 1874130720, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871956272,
                         'end': 1871956280,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '51fd002229f712ed6e4a3003bf3572b035d64e511bde8d791df8da15dd06a0fc',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9a8a881ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871956280,
                         'end': 1871956302,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'aa73b4ef34a6c7ac50b33277bdf7b6332fe1bc8c0fe6ea029241c6c2ee7808f1',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8c951e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874130684,
             'fields': [429065506, 2, 1874130668, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871956208,
                         'end': 1871956216,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '64fe2716bea14d2e835b9180d4773f95d4272d69872fb1edf04ec74b8eb72861',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9e8a881ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871956216,
                         'end': 1871956238,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'e653f24d6e0a109f1252906c65e3448ddde2b7564f49bbda3119ff382a835a79',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e80952e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1870912672,
         'seh_dw': {
             '.text': [1872025910],
            },
         'init_dw': {
             '.text': [1862372630],
            },
        },
     '9c0': {
         'seh': 1872026048,
         'init': 1862372816,
         'scope': 1871964238,
         'init_scope': 1871964110,
         'seh_fi': 1874138188,
         'init_fi': 1874138136,
         'seh_funcinfo': {
             'fi': 1874138188,
             'fields': [429065506, 2, 1874138172, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871964208,
                         'end': 1871964218,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '63a6d33fed36f88e62343ba87334232d92d090dbda645600e24ec4382b3dbc99',
                         'seq': '0|b93814bf6f|mov|ecx, 0x6fbf1438\n5|e9a68981ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871964218,
                         'end': 1871964238,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'ff6e6b1fb05f60f831caad2954b9391f6549d1405580719dfc6cc444b62039c1',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|685814bf6f|push|0x6fbf1458\n14|e8c932e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874138136,
             'fields': [429065506, 2, 1874138120, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871964080,
                         'end': 1871964090,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': 'cc650d2d32a54b9e2ec0961a6e83c5205b7f97d87065375d93da81cfa159c369',
                         'seq': '0|b93814bf6f|mov|ecx, 0x6fbf1438\n5|e9268a81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871964090,
                         'end': 1871964110,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'e4062a23deedf0ec268e168be76465284f8f9b43d735bf1db436f24231f0a62c',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|685814bf6f|push|0x6fbf1458\n14|e84933e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1871019616,
         'seh_dw': {
             '.text': [1872026054],
            },
         'init_dw': {
             '.text': [1862372822],
            },
        },
     'a40': {
         'seh': 1872026176,
         'init': 1862372960,
         'scope': 1871964302,
         'init_scope': 1871964174,
         'seh_fi': 1874134804,
         'init_fi': 1874134752,
         'seh_funcinfo': {
             'fi': 1874134804,
             'fields': [429065506, 2, 1874134788, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871964272,
                         'end': 1871964280,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '863cb356939f24ef51720defbaaaf061615ec0c02016805e868e08d33e1c21aa',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9688981ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871964280,
                         'end': 1871964302,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': '4150049d27e580caaa232d5d6b4ad4e6799b80f2d1fc7abe09d440699e85bf09',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a08|push|8\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e88932e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874134752,
             'fields': [429065506, 2, 1874134736, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871964144,
                         'end': 1871964152,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '12e552907be7638303e9e32f8f6a3e58473a4e3f69c009e6f330b4f98e0007aa',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9e88981ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871964152,
                         'end': 1871964174,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': '33bb1b80f8700188f0b0ef5ade4877527dac90e3ac5011798128f3429df66293',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a08|push|8\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e80933e3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1871019712,
         'seh_dw': {
             '.text': [1872026182],
            },
         'init_dw': {
             '.text': [1862372966],
            },
        },
     'ad0': {
         'seh': 1872026320,
         'init': 1862373152,
         'scope': 1871969614,
         'init_scope': 1871969422,
         'seh_fi': 1874140884,
         'init_fi': 1874140832,
         'seh_funcinfo': {
             'fi': 1874140884,
             'fields': [429065506, 2, 1874140868, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871969584,
                         'end': 1871969594,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': 'dd51c4f5e2d1d4b37b020025716ddd736ed746b3e7f70594df22097aac05dac1',
                         'seq': '0|b90c16bf6f|mov|ecx, 0x6fbf160c\n5|e9a67481ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871969594,
                         'end': 1871969614,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '886f7c9233388e1789024a371d270486ef39135a8f2cee8c28efb00599018c40',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|682c16bf6f|push|0x6fbf162c\n14|e8c91de3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874140832,
             'fields': [429065506, 2, 1874140816, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871969392,
                         'end': 1871969402,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '18a96b1584ba11ebd89e68fb9ca7da5eb46da92fb119980c9f1b7452406199e4',
                         'seq': '0|b90c16bf6f|mov|ecx, 0x6fbf160c\n5|e9667581ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871969402,
                         'end': 1871969422,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': 'ff6a6871902604f9d6e8656b4b87a9805f4b36b8e8d596a4e737f059093f5f27',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|682c16bf6f|push|0x6fbf162c\n14|e8891ee3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1871103488,
         'seh_dw': {
             '.text': [1872026326],
            },
         'init_dw': {
             '.text': [1862373158],
            },
        },
     'b50': {
         'seh': 1872026448,
         'init': 1862373296,
         'scope': 1871969678,
         'init_scope': 1871969486,
         'seh_fi': 1874140780,
         'init_fi': 1874140728,
         'seh_funcinfo': {
             'fi': 1874140780,
             'fields': [429065506, 2, 1874140764, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871969648,
                         'end': 1871969658,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '2533ebbfc27e6444032420dd511a60bf1fcf2b9c3aac1984897617348f966bc6',
                         'seq': '0|b9d415bf6f|mov|ecx, 0x6fbf15d4\n5|e9667481ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871969658,
                         'end': 1871969678,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '755b9eb69bf804118b54b1b1d3e4b93b3abf79f06c6ab84c35612afbe5d285e7',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|68f415bf6f|push|0x6fbf15f4\n14|e8891de3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874140728,
             'fields': [429065506, 2, 1874140712, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871969456,
                         'end': 1871969466,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '617d1e6f5612c592740401d23a56c95e942ddbab6faa660d78fc81a451e552c5',
                         'seq': '0|b9d415bf6f|mov|ecx, 0x6fbf15d4\n5|e9267581ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871969466,
                         'end': 1871969486,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '23bedb111a560c3f3cb2eb9d4dece4d56bbf6a4b71be0bb1d68e3b39f90744e0',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|68f415bf6f|push|0x6fbf15f4\n14|e8491ee3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1871103520,
         'seh_dw': {
             '.text': [1872026454],
            },
         'init_dw': {
             '.text': [1862373302],
            },
        },
     'be0': {
         'seh': 1872026592,
         'init': 1862373504,
         'scope': 1871969742,
         'init_scope': 1871969550,
         'seh_fi': 1874139792,
         'init_fi': 1874139740,
         'seh_funcinfo': {
             'fi': 1874139792,
             'fields': [429065506, 2, 1874139776, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871969712,
                         'end': 1871969720,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '128a2632da6a3fb73e153705423ce21be1d873beb1fb137f7e225ef138974647',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9287481ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871969720,
                         'end': 1871969742,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'b8a9b670d0b8e7e8552e8623a14c650f1b984ffef4765cfa4b8ffffecbb842bc',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8491de3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874139740,
             'fields': [429065506, 2, 1874139724, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871969520,
                         'end': 1871969528,
                         'size': 8,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '6d06b03411719520d3e9bbb3002a23289f0bf9709927966af85f52eaae7c74bf',
                         'seq': '0|8b4df0|mov|ecx, dword ptr [ebp - 0x10]\n3|e9e87481ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871969528,
                         'end': 1871969550,
                         'size': 22,
                         'insns': 8,
                         'kind': 'funclet',
                         'sha': 'a559cd81366ef29e91b7a0f2cc3e316ca4ead462b80ca5314220963f54e845f5',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|8b45f0|mov|eax, dword ptr [ebp - 0x10]\n12|83c020|add|eax, 0x20\n15|50|push|eax\n16|e8091ee3ff|call|0x6f771b16\n21|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1871019712,
         'seh_dw': {
             '.text': [1872026598],
            },
         'init_dw': {
             '.text': [1862373510],
            },
        },
     'cb0': {
         'seh': 1872026800,
         'init': 1862373744,
         'scope': 1871971502,
         'init_scope': 1871971438,
         'seh_fi': 1874143404,
         'init_fi': 1874143352,
         'seh_funcinfo': {
             'fi': 1874143404,
             'fields': [429065506, 2, 1874143388, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871971472,
                         'end': 1871971482,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': '4647fdbd1577f28eff0b362321981cf0271fe3fb01a80ac455b41155f62103c1',
                         'seq': '0|b96816bf6f|mov|ecx, 0x6fbf1668\n5|e9466d81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871971482,
                         'end': 1871971502,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '4943bd1e11873b811721fdbc4406d83ecf4a700ad5556a016166ca9e07b9925f',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|688816bf6f|push|0x6fbf1688\n14|e86916e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'init_funcinfo': {
             'fi': 1874143352,
             'fields': [429065506, 2, 1874143336, 0, 0, 0, 0, 0, 1],
             'unwind': [
                 {
                     'to': -1,
                     'action': {
                         'start': 1871971408,
                         'end': 1871971418,
                         'size': 10,
                         'insns': 2,
                         'kind': 'funclet',
                         'sha': 'a82f17b31bc895d0cd676648ab64c415170b0fc7b0bf66cc7998d49ba12d1d63',
                         'seq': '0|b96816bf6f|mov|ecx, 0x6fbf1668\n5|e9866d81ff|jmp|0x6f1571e0',
                        },
                    },
                 {
                     'to': 0,
                     'action': {
                         'start': 1871971418,
                         'end': 1871971438,
                         'size': 20,
                         'insns': 6,
                         'kind': 'funclet',
                         'sha': '598cd31a6bc009079fff0f5cb81a7bd956dee77ab59d2235aa85aa53ecdfb1de',
                         'seq': '0|68f071156f|push|0x6f1571f0\n5|6a01|push|1\n7|6a0c|push|0xc\n9|688816bf6f|push|0x6fbf1688\n14|e8a916e3ff|call|0x6f771b16\n19|c3|ret|',
                        },
                    },
                ],
            },
         'elem_ctor': 1871152912,
         'seh_dw': {
             '.text': [1872026806],
            },
         'init_dw': {
             '.text': [1862373750],
            },
        },
    },
 'stack': {
     'owner': 1870323440,
     'scope': 1871939112,
     'fi': 1874107112,
     'funcinfo': {
         'fi': 1874107112,
         'fields': [429065506, 1, 1874107104, 0, 0, 0, 0, 0, 1],
         'unwind': [
             {
                 'to': -1,
                 'action': {
                     'start': 1871939104,
                     'end': 1871939112,
                     'size': 8,
                     'insns': 2,
                     'kind': 'funclet',
                     'sha': 'f9a2dc52874cb22ab9c5560eb13e26045bcbfba9ed7431611f506e591865994f',
                     'seq': '0|8d4de8|lea|ecx, [ebp - 0x18]\n3|e968efe6ff|jmp|0x6f7a7590',
                    },
                },
            ],
        },
     'scope_dw': {
         '.text': [1870323446],
        },
     'action_dw': {
         '.rdata': [1874107108],
        },
    },
 'st': {
     'eh_ctor_iter': {
         'loop_cmp': 23,
         'loop_jge': 26,
         'this_load': 28,
         'call_ctor': 31,
         'stride_load': 34,
         'ptr_add': 37,
         'idx_inc': 40,
         'back_jmp': 44,
         'tri1': 52,
         'tri0': 20,
         'ret': 69,
         'guard_call': 59,
         'epilog_call': 64,
         'prolog_call': 7,
         'ptr_sub_sites': [],
         'ctor_calls': [31],
        },
     'eh_dtor_iter': {
         'stride_load': 16,
         'count_load': 21,
         'imul': 24,
         'base_load': 27,
         'tail_add': 30,
         'count_dec': 39,
         'count_js': 43,
         'ptr_sub': 45,
         'this_mov': 50,
         'call_dtor': 52,
         'back_jmp': 55,
         'ret': 80,
         'ptr_add_sites': [30],
         'dtor_calls': [52],
        },
     'eh_ctor_unwind': {
         'count_dec': 16,
         'count_js': 19,
         'ptr_sub': 24,
         'call_dtor': 30,
         'back_jmp': 33,
         'ret': 91,
        },
     'eh_ctor_guard': {
         'guard_test': 0,
         'guard_jne': 2,
         'unwind_call': 14,
        },
     'eh_dtor_guard': {
         'guard_test': 0,
         'guard_jne': 2,
         'unwind_call': 10,
        },
     'EH_prolog': {
         'handler_push': 0,
         'cookie_load': 29,
         'cookie_xor_slot': 34,
         'cookie_xor_ebp': 37,
         'cookie_push': 39,
         'trylevel_set': 49,
         'fs_install': 62,
         'calls': [],
        },
     'EH_epilog': {
         'fs_restore': 3,
         'cookie_pop': 10,
         'calls': [],
        },
     'atexit': {
         'onexit_call': 6,
         'neg1': 11,
         'pop_ecx': 13,
         'sbb': 14,
         'neg2': 16,
         'dec': 18,
        },
     '__onexit': {
         'begin_push1': 16,
         'begin_push_sites': [16, 62],
         'decode_load': 22,
         'cmp_m1': 33,
         'jne': 36,
         'delegate_push': 38,
         'delegate_call': 41,
         'lock_push': 50,
         'lock_call': 52,
         'encode_load': 95,
         'end_push1': 73,
         'dllonexit_call': 104,
         'begin_wr': 122,
         'end_wr': 132,
         'trylevel_m2': 137,
         'unlock_call': 144,
        },
     '__doexit': {
         'reason_cmp0': 5,
         'begin_push': 105,
         'begin_decode': 111,
         'end_push': 130,
         'end_decode': 136,
         'ptr_sub4': 150,
         'ptr_cmp': 153,
         'ptr_jb': 155,
         'slot_zero_cmp': 157,
         'slot_je': 60,
         'encnull_call': 162,
         'encnull_cmp': 168,
         'slot_push': 172,
         'fn_decode': 174,
         'slot_clear': 189,
         'call_fn': 191,
         'call_esi_sites': [191, 205, 216],
         'repush_begin': 193,
         'redecode_begin_call': 205,
         'repush_end': 207,
         'redecode_end_call': 216,
         'esi_decode_load': 199,
         'free_push': 10,
         'free_call': 255,
         'end_null': 269,
         'begin_null': 279,
         'initterm_e_hi': 386,
         'initterm_e_lo': 391,
         'initterm_e_call': 406,
         'initterm_hi': 417,
         'initterm_lo': 422,
         'initterm_call': 427,
         'sub4_sites': [150],
         'add4_sites': [],
         'decode_calls': [111, 136, 174],
         'encode_calls': [162, 183, 263],
         'doexit_calls': [100, 163, 202],
         'entry_core_call': 23,
         'entry_cookie_call': 9,
         'core_reason_load': 25,
         'core_edi_test0': 37,
         'core_edi_test_sites': [37, 186],
         'core_edi_cmp1': 135,
         'core_edi_cmp2': 57,
         'core_edi_cmp3': 190,
         'entry_reason_cmp1': 3,
         'core_attach_helper': 125,
         'core_attach_sites': [125, 151],
        },
     '__onexitinit': {
         'malloc_push_size': 1,
         'malloc_call': 6,
         'encode_call': 16,
         'begin_wr': 22,
         'end_wr': 27,
         'atexit_calls': [54, 66],
         'atexit_args': [49, 59],
        },
     'security_check_cookie': {
         'cmp': 0,
         'jne': 6,
         'repz_ret': 8,
         'fail_jmp': 10,
        },
     'report_gsfailure': {
         'status': 159,
         'int29': 23,
         'isprocessorfeature_call': 11,
        },
     'security_init_cookie': {
         'cookie_wr': 136,
         'complement_wr': 144,
        },
     'cb_d7e0': {
         'flush_call': 3,
         'node_load': 8,
         'node_test': 11,
         'node_je': 13,
         'count_load': 15,
         'count_test': 18,
         'count_jg': 20,
         'count_not': 22,
         'lea': 26,
         'sub': 29,
         'add': 32,
         'slot_store': 34,
         'tail_node_load': 36,
         'tail_count_load': 39,
         'tail_count_store': 42,
         'tail_node_clear': 45,
         'tail_count_clear': 52,
         'pop_esi': 59,
         'ret': 60,
        },
     'lease_acquire_c4': {
         'this_load': 5,
         'pend_load': 8,
         'pend_test_sites': [11, 85, 93],
         'pend_jne': 13,
         'cursor_load': 18,
         'cursor_load2': 45,
         'cursor_load_sites': [18, 45, 70],
         'cursor_test_sites': [21, 102],
         'cursor_js': 23,
         'exit_call': 37,
         'cursor_inc': 42,
         'bound_cmp': 48,
         'enter_call': 65,
         'elem_off_add': 73,
         'elem_val_load': 81,
         'elem_test2': 85,
         'elem_jg': 87,
         'found_load': 97,
         'found_cmovle': 104,
         'pend_store': 107,
         'lockidx_lea': 58,
         'lockidx_lea_sites': [30, 58],
         'triple_lea_sites': [25, 53, 76],
         'lockaddr_lea_sites': [34, 62],
         'arg_pushes': [3, 33, 61],
         'zero_edi': 89,
         'ret4': 116,
         'jmps': [91],
        },
     'stack_owner': {
         'scope_push': 5,
         'elem_z0': 244,
         'elem_lea_sites': [241, 536],
         'elem_node_store': 251,
         'elem_not': 254,
         'elem_pend_store': 256,
         'trylevel0': 264,
         'ctx_a': 132,
         'ctx_b': 189,
         'ctx_c': 271,
         'acquire_a_sites': [153, 175],
         'acquire_b_sites': [210, 232],
         'acquire_c_sites': [292, 380],
         'pend_read_sites': [397],
         'pend_read_test_sites': [299, 387, 400, 423, 474],
         'pend_read_jle_sites': [402, 466],
         'pend_off10_writes': [256],
         'elem_inline_flush_sites': [454, 549],
         'exec_call': 407,
         'execfree_call': 416,
         'execfree_lea': 413,
         'cookie_xor': 28,
         'cookie_push': 16,
         'cookie_pop': 565,
         'scc_calls': [],
        },
     'lease_exec_free': {
         'vt_load': 23,
         'vt_call': 33,
         'tag_push': 39,
         'm1_push': 37,
         'zero_push': 35,
         'edi_push_sites': [4, 44],
         'free_call': 45,
        },
     'cs_init': {
         'calls': [
             (4, 'dword ptr [0x6f94e268]'),
            ],
        },
     'cs_delete': {
         'calls': [
             (1, 'dword ptr [0x6f94e288]'),
            ],
        },
     'lock_ctor': {
         'calls': [
             (3, '0x6f1581f0'),
             (10, '0x6f1586c0'),
            ],
        },
     'lock_dtor': {
         'calls': [
             (0, '0x6f1585e0'),
            ],
        },
     'lock_enter': {
         'calls': [
             (6, '0x6f158610'),
            ],
        },
     'lock_exit': {
         'calls': [
             (6, '0x6f1586d0'),
            ],
        },
     'lockitem_m1_ctor': {
         'calls': [
             (5, '0x6f157790'),
             (27, '0x6f1580a0'),
             (38, 'dword ptr [0x6f94e284]'),
            ],
        },
     'lockitem_m2_ctor': {
         'calls': [
             (0, '0x6f1585a0'),
            ],
        },
     'lockitem_dtor_a': {
         'calls': [
             (3, '0x6f1584c0'),
             (13, '0x6f152af0'),
             (32, '0x6f158000'),
            ],
        },
     'lockitem_dtor_b': {
         'calls': [
             (5, '0x6f157790'),
             (18, '0x6f157cd0'),
             (29, 'dword ptr [0x6f94e284]'),
            ],
        },
     'lock12_plus4_ctor': {
         'calls': [
             (3, '0x6f157100'),
             (11, '0x6f1574a0'),
            ],
        },
     'pool_ctor': {
         'calls': [],
         'size_cmp': 11,
         'count_cmp': 47,
         'cmp_sites': [11, 47],
         'size_clamp': 27,
         'count_clamp': 49,
         'size_gate': 6,
         'count_gate': 39,
         'cnt_clear': 13,
         'blk_clear': 20,
         'free_clear': 30,
         'size_store': 37,
         'count_store': 52,
        },
     'pool_alloc': {
         'calls': [
             (65, '0x6f120628'),
             (137, '0x6f7716ba'),
            ],
         'free_cmp': 27,
         'def_flavor': 36,
         'def_tag': 47,
         'bytes_expr': 61,
         'link_store': 91,
         'term_store': 103,
         'blkhead_store': 112,
         'blklist_store': 114,
         'freehead_store': 80,
         'pop_load': 122,
         'pop_next': 125,
         'pop_store': 127,
         'zero_gate': 118,
         'memset_call': 137,
         'count_inc': 145,
         'ret': 153,
         'loop_head': 86,
         'loop_head_sites': [56, 86],
         'jbs': [101],
        },
     'pool_free': {
         'calls': [],
         'push_next': 9,
         'count_dec': 11,
         'free_store': 14,
         'ret': 18,
        },
     'pool_drain': {
         'calls': [
             (49, '0x6f1205ce'),
            ],
         'blk_cmp': 6,
         'blk_cmp_sites': [6, 54],
         'def_flavor': 19,
         'def_tag': 24,
         'loop_load': 36,
         'loop_next': 46,
         'free_call': 49,
         'loop_back': 58,
         'loop_cmp2': 54,
         'free_clear': 62,
         'cnt_clear': 69,
         'ret': 78,
        },
    },
 'census': {
     'atexit': {
         'target': 1870074399,
         'e8': 1817,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     '__onexit': {
         'target': 1870074230,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870074405],
         'e9_sites': [],
         'dw_sites': [],
        },
     '__onexitinit': {
         'target': 1870075584,
         'e8': 0,
         'e9': 0,
         'dw': 0,
         'e8_sites': [],
         'e9_sites': [],
         'dw_sites': [],
        },
     '__doexit': {
         'target': 1870075667,
         'e8': 3,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870076305, 1870076368, 1870076407],
         'e9_sites': [],
         'dw_sites': [],
        },
     'dllmain_core': {
         'target': 1870076205,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870076193],
         'e9_sites': [],
         'dw_sites': [],
        },
     'dllmain_entry': {
         'target': 1870076170,
         'e8': 0,
         'e9': 0,
         'dw': 0,
         'e8_sites': [],
         'e9_sites': [],
         'dw_sites': [],
        },
     'eh_ctor_iter': {
         'target': 1870076596,
         'e8': 177,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'eh_dtor_iter': {
         'target': 1870076694,
         'e8': 389,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'eh_ctor_unwind': {
         'target': 1870076830,
         'e8': 2,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870076688, 1870076799],
         'e9_sites': [],
         'dw_sites': [],
        },
     'EH_prolog': {
         'target': 1870078896,
         'e8': 5,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870074237, 1870076212, 1870076603, 1870076701, 1870076837],
         'e9_sites': [],
         'dw_sites': [],
        },
     'EH_epilog': {
         'target': 1870078965,
         'e8': 5,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870074381, 1870076492, 1870076660, 1870076769, 1870076916],
         'e9_sites': [],
         'dw_sites': [],
        },
     'security_check_cookie': {
         'target': 1870074149,
         'e8': 17320,
         'e9': 0,
         'dw': 1,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [1870077900],
         'dw_rdata': 0,
        },
     'cs_init': {
         'target': 1863675968,
         'e8': 67,
         'e9': 0,
         'dw': 1,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [1862657185],
        },
     'cs_delete': {
         'target': 1863676384,
         'e8': 52,
         'e9': 108,
         'dw': 3,
         'e8_sites': None,
         'e9_sites': None,
         'dw_sites': [1862652561, 1862656965, 1862657180],
        },
     'lock_ctor': {
         'target': 1863676160,
         'e8': 1,
         'e9': 0,
         'dw': 33,
         'e8_sites': [1863675939],
         'e9_sites': [],
         'dw_sites': None,
        },
     'lock_dtor': {
         'target': 1863676400,
         'e8': 0,
         'e9': 1,
         'dw': 132,
         'e8_sites': [],
         'e9_sites': [1863676366],
         'dw_sites': None,
        },
     'lock_enter': {
         'target': 1863678016,
         'e8': 252,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'lock_exit': {
         'target': 1863681120,
         'e8': 414,
         'e9': 4,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [1871065146, 1871065185, 1871070491, 1871070558],
         'dw_sites': [],
        },
     'pool_alloc': {
         'target': 1862586704,
         'e8': 2286,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'pool_free': {
         'target': 1862586864,
         'e8': 2493,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'pool_drain': {
         'target': 1862586608,
         'e8': 2375,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'pool_ctor': {
         'target': 1862586528,
         'e8': 3819,
         'e9': 0,
         'dw': 0,
         'e8_sites': None,
         'e9_sites': [],
         'dw_sites': [],
        },
     'funclet_6f938620': {
         'target': 1871939104,
         'e8': 0,
         'e9': 0,
         'dw': 0,
         'e8_sites': [],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lease_acquire_c1a': {
         'target': 1870341280,
         'e8': 2,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870323593, 1870323615],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lease_acquire_c1b': {
         'target': 1870341536,
         'e8': 2,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870323650, 1870323672],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lease_acquire_c4': {
         'target': 1870341408,
         'e8': 2,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870323732, 1870323820],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lease_exec_free': {
         'target': 1870322992,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870323856],
         'e9_sites': [],
         'dw_sites': [],
        },
     'stack_owner': {
         'target': 1870323440,
         'e8': 3,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1870206702, 1870319460, 1870323241],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lease_elem_dtor': {
         'target': 1870296464,
         'e8': 0,
         'e9': 1,
         'dw': 6,
         'e8_sites': [],
         'e9_sites': [1871939107],
         'dw_sites': [1862370948, 1870286557, 1870287059, 1870294026, 1870294539, 1872025067],
        },
     'lock12_plus4_ctor': {
         'target': 1863675936,
         'e8': 0,
         'e9': 0,
         'dw': 0,
         'e8_sites': [],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lock_enter_impl': {
         'target': 1863681552,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1863678022],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lock_exit_impl': {
         'target': 1863681744,
         'e8': 2,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1863681126, 1863681945],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lockitem_m1_ctor': {
         'target': 1863680496,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1863676163],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lockitem_m2_ctor': {
         'target': 1863681728,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1863676170],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lockitem_dtor_a': {
         'target': 1863681504,
         'e8': 1,
         'e9': 0,
         'dw': 0,
         'e8_sites': [1863676400],
         'e9_sites': [],
         'dw_sites': [],
        },
     'lockitem_dtor_b': {
         'target': 1863680448,
         'e8': 0,
         'e9': 1,
         'dw': 0,
         'e8_sites': [],
         'e9_sites': [1863676405],
         'dw_sites': [],
        },
    },
 'cb_list': [1870190560, 1870296272, 1870296464, 1870296592, 1870913152, 1871023088, 1871023280, 1871106016, 1871106080, 1871153584],
 'cb_map': {
     1870190560: 1870219168,
     1870296272: 1870381920,
     1870296464: 1870382144,
     1870296592: 1870382288,
     1870913152: 1870926144,
     1871023088: 1871073552,
     1871023280: 1871073776,
     1871106016: 1871141920,
     1871106080: 1871142000,
     1871153584: 1871158352,
    },
 'shape_only': [1863681552, 1863681744, 1870327968, 1870365584, 1870366688],
 'writeform': {
     'mov_reg_sum': 11468,
     'mov_reg_top': [
         ('mov [ebp+8],eax', 2806),
         ('mov [ecx+8],eax', 2074),
         ('mov [ebp+8],esi', 1378),
         ('mov [ebx+8],eax', 910),
         ('mov [esi+8],eax', 884),
         ('mov [ebp+8],ecx', 518),
        ],
     'mov_imm32': 6911,
     'incdec': 104,
    },
}

TAG13 = ["3c0", "440", "4c0", "540", "5c0", "880", "930", "9c0", "a40", "ad0", "b50", "be0", "cb0"]


def redoit(b):
    """按 PIN 体定义重解（walk／定窗／funclet 定窗）。"""
    if b.get("kind") in ("window", "funclet"):
        return body_window(b["start"], b["end"])
    return body_walk(b["start"])


def check_body(tag, b):
    got = redoit(b)
    pre = "body %s" % tag
    chk(got["end"] == b["end"] and got["size"] == b["size"],
        "%s size/end exp %s/%d got %s/%d" % (pre, hx(b["end"]), b["size"], hx(got["end"]), got["size"]))
    chk(got["insns"] == b["insns"], "%s insns exp %d got %d" % (pre, b["insns"], got["insns"]))
    if b.get("kind") not in ("window", "funclet", None):
        chk(got["kind"] == b["kind"], "%s kind exp %s got %s" % (pre, b["kind"], got["kind"]))
    chk(got["sha"] == b["sha"], "%s sha exp %s got %s" % (pre, b["sha"][:16], got["sha"][:16]))
    if b.get("shape"):
        return got
    exp = expand_seq(b["seq"])
    bad = next((i for i, (x, y) in enumerate(zip(got["seq"], exp)) if tuple(x) != tuple(y)), None)
    chk(bad is None and len(got["seq"]) == len(exp),
        "%s seq len exp %d got %d first-diff %s" % (pre, len(exp), len(got["seq"]), bad))
    return got


def n_(body, mnem=None, op=None):
    return len(ops(body, mnem, op))


def u_(body, mnem=None, op=None):
    """唯一站 off（恰一站才返回·否则 -1）。"""
    o = ops(body, mnem, op)
    return o[0] if len(o) == 1 else -1


def first_diff(a, b):
    for i, (x, y) in enumerate(zip(a, b)):
        if tuple(x) != tuple(y):
            return i
    return None if len(a) == len(b) else min(len(a), len(b))


def run():
    B = {}
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝PIN 自 builder 机读注入零手抄数字；本窗＝R242 写码窗沿留未决四件（U2/U3/U5/U6）＋R241 取证沿留静态件（四原语／池深层／+8 写方谱）"
         % hashlib.sha256(data).hexdigest()[:16])

    # ================= A U2 eh 迭代器族 =================
    for tag in ("eh_ctor_iter", "eh_ctor_guard", "eh_ctor_unwind", "eh_dtor_iter", "eh_dtor_guard",
                "EH_prolog", "EH_epilog"):
        B[tag] = check_body(tag, PIN["bodies"][tag])
    c, d, u = B["eh_ctor_iter"], B["eh_dtor_iter"], B["eh_ctor_unwind"]
    S = PIN["st"]
    chk(u_(c, "add", "dword ptr [ebp + 8], eax") == S["eh_ctor_iter"]["ptr_add"], "A ctor ptr_add")
    chk(n_(c, "sub", "*[ebp + 8]*") == 0 and S["eh_ctor_iter"]["ptr_sub_sites"] == [], "A ctor 无指针递减站")
    chk(n_(c, "inc", "esi") == 1 and u_(c, "inc", "esi") == S["eh_ctor_iter"]["idx_inc"], "A ctor idx_inc")
    chk(n_(c, "call", "dword ptr [ebp + 0x14]") == 1 and S["eh_ctor_iter"]["ctor_calls"] == [S["eh_ctor_iter"]["call_ctor"]],
        "A ctor 元素 ctor 调用站恰 1")
    chk(n_(c, "jge") == 1 and u_(c, "jge") == S["eh_ctor_iter"]["loop_jge"], "A ctor loop_jge")
    back = [int(o, 16) for off, h, m, o in c["seq"] if m == "jmp" and o.startswith("0x")]
    chk(back == [c["start"] + S["eh_ctor_iter"]["loop_cmp"]], "A ctor 回边目标==循环条件站")
    chk(n_(c, "ret", "0x14") == 1 and n_(c, "call", hx(0x6F771B02)) == 1 and n_(c, "call", hx(0x6F7723B0)) == 1
        and n_(c, "call", hx(0x6F7723F5)) == 1, "A ctor 尾 ret 0x14＋守卫/序言/尾声各 1")
    chk(n_(d, "sub", "esi, ebx") == 1 and u_(d, "sub", "esi, ebx") == S["eh_dtor_iter"]["ptr_sub"], "A dtor ptr_sub")
    chk(n_(d, "add", "esi, eax") == 1 and S["eh_dtor_iter"]["ptr_add_sites"] == [S["eh_dtor_iter"]["tail_add"]],
        "A dtor 指针加法仅数组尾定位站（环内零加法）")
    chk(n_(d, "dec", "edi") == 1 and n_(d, "js") == 1 and n_(d, "imul", "eax, edi") == 1, "A dtor 逆序环三站")
    chk(n_(d, "call", "dword ptr [ebp + 0x14]") == 1 and n_(d, "ret", "0x10") == 1, "A dtor 元素 dtor 调用站恰 1＋ret 0x10")
    dback = [int(o, 16) for off, h, m, o in d["seq"] if m == "jmp" and o.startswith("0x")]
    chk(dback == [d["start"] + S["eh_dtor_iter"]["count_dec"]], "A dtor 回边目标==计数递减站")
    chk(n_(u, "dec", "dword ptr [ebp + 0x10]") == 1 and n_(u, "sub", "ecx, dword ptr [ebp + 0xc]") == 1
        and n_(u, "call", "dword ptr [ebp + 0x14]") == 1 and n_(u, "ret", "0x10") == 1, "A unwind 助手逆序环")
    uback = [int(o, 16) for off, h, m, o in u["seq"] if m == "jmp" and o.startswith("0x")]
    chk(uback == [u["start"] + S["eh_ctor_unwind"]["count_dec"]], "A unwind 回边目标==计数递减站")
    chk(n_(B["eh_ctor_guard"], "call", hx(0x6F771B9E)) == 1 and n_(B["eh_dtor_guard"], "call", hx(0x6F771B9E)) == 1,
        "A 两守卫 callee 恰 1＝unwind 助手")
    chk(u_(c, "mov", "dword ptr [ebp - 4], 0xfffffffe") == S["eh_ctor_iter"]["tri1"]
        and u_(c, "mov", "dword ptr [ebp - 4], esi") == S["eh_ctor_iter"]["tri0"], "A ctor tryLevel 写站")
    p, e = B["EH_prolog"], B["EH_epilog"]
    chk(n_(p, "push", hx(0x6F771FBC)) == 1 and n_(p, "mov", "eax, dword ptr [0x6fb6a774]") == 1
        and n_(p, "xor", "dword ptr [ebp - 4], eax") == 1 and n_(p, "mov", "dword ptr [ebp - 4], 0xfffffffe") == 1
        and n_(p, "call") == 0, "A __EH_prolog＝handler 0x6f771fbc＋cookie 混淆 FuncInfo 槽＋tryLevel=-2＋零 call")
    chk(n_(e, "call") == 0 and n_(e, "pop", "ecx") == 1, "A __EH_epilog 零 call（cookie 槽 pop 丢弃无校验）")
    C = PIN["census"]
    chk(C["eh_ctor_iter"]["e8"] == 177 and C["eh_dtor_iter"]["e8"] == 389, "A census ctor/dtor iter E8")
    chk(C["EH_prolog"]["e8"] == 5 and C["EH_epilog"]["e8"] == 5 and C["EH_prolog"]["e8_sites"] is not None,
        "A census __EH_prolog/epilog E8 各 5")
    chk(C["eh_ctor_iter"]["e9"] == 0 and C["eh_ctor_iter"]["dw"] == 0 and C["eh_dtor_iter"]["dw"] == 0, "A census E9/DW 全零")
    emit("[PASS] A.U2 eh 迭代器族 own-body 七体＋体内逐元素序＝eh vector constructor iterator 0x6f771ab4（%dB/%d 条 ret 0x14）＝**正序构造**（计数 esi 自 0 递增·指针 [ebp+8] 逐 stride 递增·站 add/0x%x inc/0x%x 回边→cmp/0x%x）＋eh vector destructor iterator 0x6f771b16（%dB/%d 条 ret 0x10）＝**逆序析构**（指针先定位数组尾 base+stride×count·环内 sub/0x%x 逐 stride 递减·dec/0x%x 计数递减·元素 dtor 站 call [ebp+0x14]/0x%x thiscall）＋ctor 失败 unwind 助手 0x6f771b9e（%dB/%d·同逆序环·已构造计数递减）＋两守卫 0x6f771b02/0x6f771b75（test eax 门→call 0x6f771b9e）＋__EH_prolog 0x6f7723b0（%dB/%d·handler 恒 0x6f771fbc·FuncInfo 指针经 cookie 异或存 [ebp-8]·tryLevel=-2）／__EH_epilog 0x6f7723f5（%dB/%d·**零 call＝cookie 槽 pop 丢弃无校验**）＝e0231 §6-6 asm 定谳引用（ctor 侧在库）＋本刀新钉逐元素序与 dtor 侧＝census E8 ctor iter %d／dtor iter %d／__EH_prolog %d／__EH_epilog %d（E9/DW 全零）＝农场对合 13 init 体×2 站 ctor iter＋13 SEH 体×2 站 dtor iter"
         % (c["size"], c["insns"], S["eh_ctor_iter"]["ptr_add"], S["eh_ctor_iter"]["idx_inc"], S["eh_ctor_iter"]["loop_cmp"],
            d["size"], d["insns"], S["eh_dtor_iter"]["ptr_sub"], S["eh_dtor_iter"]["count_dec"], S["eh_dtor_iter"]["call_dtor"],
            u["size"], u["insns"], p["size"], p["insns"], e["size"], e["insns"],
            C["eh_ctor_iter"]["e8"], C["eh_dtor_iter"]["e8"], C["EH_prolog"]["e8"], C["EH_epilog"]["e8"]))

    # ================= B U3 atexit 链 =================
    for tag in ("atexit", "__onexit", "__onexitinit", "__doexit", "dllmain_core", "dllmain_entry",
                "security_check_cookie", "report_gsfailure", "security_init_cookie", "cleanup_6f772688"):
        B[tag] = check_body(tag, PIN["bodies"][tag])
    iat = parse_imports()
    for slot, name in PIN["iat"].items():
        chk(iat.get(slot) == name, "B IAT %s exp %s got %s" % (hx(slot), name, iat.get(slot)))
    for tag, (va, slot, name) in PIN["thunks"].items():
        seq, cur = window(va, va + 6)
        chk(cur == va + 6 and len(seq) == 1 and seq[0][1].startswith("ff25") and seq[0][2] == "jmp"
            and int(seq[0][3][len("dword ptr ["):-1], 16) == slot and iat.get(slot) == name, "B thunk %s" % tag)
    a, o, x = B["atexit"], B["__onexit"], B["__doexit"]
    SB = PIN["st"]
    chk(n_(a, "call", hx(0x6F771176)) == 1 and ops(a, "call", hx(0x6F771176)) == [SB["atexit"]["onexit_call"]]
        and ops(a, "neg", "eax") == [SB["atexit"]["neg1"], SB["atexit"]["neg2"]]
        and ops(a, "sbb", "eax, eax") == [SB["atexit"]["sbb"]] and ops(a, "dec", "eax") == [SB["atexit"]["dec"]]
        and ops(a, "pop", "ecx") == [SB["atexit"]["pop_ecx"]], "B atexit＝call __onexit＋neg×2/pop ecx/sbb/dec 站集")
    chk(SB["atexit"]["onexit_call"] < SB["atexit"]["neg1"] < SB["atexit"]["pop_ecx"] < SB["atexit"]["sbb"]
        < SB["atexit"]["neg2"] < SB["atexit"]["dec"], "B atexit 五连站序")
    chk(n_(o, "call", "dword ptr [0x6f94e370]") == 1 and n_(o, "cmp", "eax, -1") == 1
        and u_(o, "call", "dword ptr [0x6f94e370]") == SB["__onexit"]["delegate_call"]
        and ops(o, "push", "dword ptr [0x6fbfa638]") == SB["__onexit"]["begin_push_sites"]
        and u_(o, "push", "dword ptr [0x6fbfa634]") == SB["__onexit"]["end_push1"]
        and n_(o, "call", hx(0x6F7723AA)) == 1 and n_(o, "call", hx(0x6F772398)) == 1 and n_(o, "call", hx(0x6F771216)) == 1
        and u_(o, "mov", "dword ptr [0x6fbfa638], eax") == SB["__onexit"]["begin_wr"]
        and u_(o, "mov", "dword ptr [0x6fbfa634], eax") == SB["__onexit"]["end_wr"], "B __onexit 站链")
    chk(n_(x, "sub", "ebx, 4") == 1 and SB["__doexit"]["sub4_sites"] == [SB["__doexit"]["ptr_sub4"]]
        and n_(x, "add", "ebx, 4") == 0 and SB["__doexit"]["add4_sites"] == [], "B __doexit 指针递减恰 1·递增零")
    chk(n_(x, "call", "esi") == 3 and SB["__doexit"]["call_esi_sites"] == [SB["__doexit"]["call_fn"], SB["__doexit"]["redecode_begin_call"], SB["__doexit"]["redecode_end_call"]],
        "B __doexit call esi 三站（调用/重读 begin/重读 end）")
    chk(u_(x, "mov", "dword ptr [ebx], eax") == SB["__doexit"]["slot_clear"]
        and u_(x, "push", "dword ptr [ebx]") == SB["__doexit"]["slot_push"]
        and SB["__doexit"]["ptr_sub4"] < SB["__doexit"]["ptr_cmp"] < SB["__doexit"]["slot_push"] < SB["__doexit"]["slot_clear"] < SB["__doexit"]["call_fn"]
        < SB["__doexit"]["redecode_begin_call"] < SB["__doexit"]["redecode_end_call"], "B __doexit 环内站序（递减→比较→解码→槽置空→调用→重读）")
    chk(n_(x, "call", "dword ptr [0x6f94e104]") == 3 and len(SB["__doexit"]["decode_calls"]) == 3
        and n_(x, "call", "dword ptr [0x6f94e108]") == 3 and len(SB["__doexit"]["encode_calls"]) == 3
        and n_(x, "call", "dword ptr [0x6f94e35c]") == 1, "B __doexit Decode 3/Encode 3/free 1 直调站计数")
    chk(u_(x, "push", hx(0x6F950A94)) == SB["__doexit"]["initterm_hi"] and u_(x, "push", hx(0x6F94EB54)) == SB["__doexit"]["initterm_lo"]
        and u_(x, "call", hx(0x6F77267C)) == SB["__doexit"]["initterm_call"]
        and u_(x, "push", hx(0x6F950AA8)) == SB["__doexit"]["initterm_e_hi"] and u_(x, "push", hx(0x6F950A98)) == SB["__doexit"]["initterm_e_lo"]
        and u_(x, "call", hx(0x6F772682)) == SB["__doexit"]["initterm_e_call"], "B __doexit 两 _initterm 调用站")
    core, ent = B["dllmain_core"], B["dllmain_entry"]
    doex = [off for off, h, m, op in core["seq"] if m == "call" and op == hx(0x6F771713)]
    chk(doex == SB["__doexit"]["doexit_calls"] and C["__doexit"]["e8"] == 3
        and sorted(C["__doexit"]["e8_sites"]) == sorted(core["start"] + off for off in doex), "B __doexit caller 恰 3∈DLL 核心")
    chk(n_(ent, "call", hx(0x6F77192D)) == 1 and u_(ent, "call", hx(0x6F77192D)) == SB["__doexit"]["entry_core_call"]
        and u_(ent, "call", hx(0x6F772578)) == SB["__doexit"]["entry_cookie_call"]
        and C["dllmain_core"]["e8"] == 1 and C["dllmain_entry"]["e8"] == 0 and C["dllmain_entry"]["e9"] == 0
        and C["dllmain_entry"]["dw"] == 0, "B DLL 核心唯一 caller＝入口 wrapper·入口零直调")
    chk(pe_entry() == (PIN["S"]["entry"], PIN["S"]["linker"]) and PIN["S"]["entry"] == ent["start"]
        and PIN["S"]["linker"] == 12, "B PE AddressOfEntryPoint==入口 wrapper（linker 0xc）")
    chk(u_(ent, "cmp", "dword ptr [ebp + 0xc], 1") == SB["__doexit"]["entry_reason_cmp1"]
        and u_(core, "mov", "edi, dword ptr [ebp + 0xc]") == SB["__doexit"]["core_reason_load"]
        and ops(core, "test", "edi, edi") == SB["__doexit"]["core_edi_test_sites"]
        and u_(core, "cmp", "edi, 1") == SB["__doexit"]["core_edi_cmp1"]
        and u_(core, "cmp", "edi, 2") == SB["__doexit"]["core_edi_cmp2"]
        and u_(core, "cmp", "edi, 3") == SB["__doexit"]["core_edi_cmp3"]
        and ops(core, "call", hx(0x6F772614)) == SB["__doexit"]["core_attach_sites"],
        "B DLL 核心 reason 分支站（0/1/2/3）")
    oi = B["__onexitinit"]
    chk(n_(oi, "call", hx(0x6F77121F)) == 2 and len(SB["__onexitinit"]["atexit_calls"]) == 2
        and n_(oi, "push", "0x80") == 1 and n_(oi, "call", "dword ptr [0x6f94e33c]") == 1, "B __onexitinit＝malloc 0x80＋两次 atexit")
    S_ = PIN["S"]
    chk(r32(0x6F950A9C) == 0x6F7716C0 and r32(0x6F950AA0) == 0x6F77113A and r32(0x6F950AA4) == 0x6F7721FA
        and S_["xi"] == [0, 0, 0x6F7716C0, 0x6F77113A, 0x6F7721FA, 0] and S_["xi_e"] == [0, 0x6F7716C0, 0x6F77113A, 0x6F7721FA],
        "B 预 ctor 表区 0x6f950a94..aa8")
    tab = [r32(S_["init_lo"] + 4 * i) for i in range(S_["init_n"])]
    chk(len(tab) == 1999 and len(set(tab)) == 1999 and tab[0] != 0 and r32(S_["initterm_lo"]) == 0
        and S_["init_uniq"] == 1999 and S_["pre_slot"] == 0, "B 动态 init 表 1999 项零重复＋_initterm 起点前置空槽")
    scc, g, sic = B["security_check_cookie"], B["report_gsfailure"], B["security_init_cookie"]
    chk(n_(scc, "cmp", "ecx, dword ptr [0x6fb6a774]") == 1 and n_(scc, "repz ret") == 1
        and n_(scc, "jmp", hx(0x6F771C63)) == 1 and n_(scc, "call") == 0, "B __security_check_cookie＝cmp/jne/repz ret/失败跳 __report_gsfailure")
    chk(n_(g, "mov", "dword ptr [0x6fbee298], 0xc0000409") == 1 and n_(g, "int", "0x29") == 1, "B __report_gsfailure＝STATUS_STACK_BUFFER_OVERRUN＋int 0x29")
    chk(n_(sic, "mov", "dword ptr [0x6fb6a774], ecx") == 1 and n_(sic, "mov", "dword ptr [0x6fb6a778], ecx") == 1,
        "B __security_init_cookie 写 cookie 与补码各 1")
    chk(C["atexit"]["e8"] == 1817 and C["atexit"]["e9"] == 0 and C["atexit"]["dw"] == 0, "B census atexit E8 1817/E9 0/DW 0")
    chk(C["__onexit"]["e8"] == 1 and C["__onexitinit"]["e8"] == 0 and C["__onexitinit"]["dw"] == 0, "B census __onexit E8 1／__onexitinit 零直调")
    chk(C["security_check_cookie"]["dw"] == 1 and C["security_check_cookie"]["dw_rdata"] == 0, "B census __security_check_cookie DW(.text) 1")
    emit("[PASS] B.U3 atexit 原语 own-body 与 exit 期遍历体＝atexit 0x6f77121f（%dB/%d 条）＝call 0x6f771176＋neg/sbb/neg/dec（__onexit 非 0→0·否则 -1）＋__onexit 0x6f771176（%dB/%d 条）＝DecodePointer([0x6fbfa638])==-1 支委托 MSVCR120!_onexit·否则 _lock(8)→MSVCR120!__dllonexit(func,&begin,&end)（编码指针表·begin=[0x6fbfa638]/end=[0x6fbfa634]）→_unlock(8)＋__onexitinit 0x6f7716c0（%dB/%d 条·_malloc_crt 0x80·预 ctor 表项 0x6f950a9c）＋__doexit 0x6f771713（%dB/%d 条·ret 0xc）＝**exit 期遍历＝自 end 向 begin 逆序**（sub ebx,4/0x%x 恰 1·add ebx,4 零→DecodePointer→槽置 EncodePointer(0)/0x%x→call esi/0x%x→每回调后重读 begin/end 两站→free(begin)·末置空）＋调用链＝DLL 入口 wrapper 0x6f77190a（PE AddressOfEntryPoint·%dB/%d 条·__security_init_cookie→核心）→核心 0x6f77192d（%dB/%d 条·reason 0/1/2/3 分支站·__doexit 调用站 %d∈核心）＋两 _initterm 站（0x6f94eb54..0x6f950a94＝动态 init 表 1999 项零重复·升序遍历模板＝内联空区间循环 0x6f77263c/65c）＋__security_check_cookie 0x6f771125（%dB/%d 条·失败跳 __report_gsfailure 0x6f771c63＝STATUS_STACK_BUFFER_OVERRUN 0xc0000409＋int 0x29）＝**R242 消费注记五 U3 UNPROVEN-STD 就此机读闭合（全局拆卸序＝注册逆序）**＝census atexit E8 %d／__onexit E8 %d／__doexit E8 %d／入口零直调＝IAT 名机读 %d 件＋import thunk %d 件"
         % (a["size"], a["insns"], o["size"], o["insns"], oi["size"], oi["insns"], x["size"], x["insns"],
            SB["__doexit"]["ptr_sub4"], SB["__doexit"]["slot_clear"], SB["__doexit"]["call_fn"],
            ent["size"], ent["insns"], core["size"], core["insns"], len(doex), scc["size"], scc["insns"],
            C["atexit"]["e8"], C["__onexit"]["e8"], C["__doexit"]["e8"], len(PIN["iat"]), len(PIN["thunks"])))

    # ================= C U5 十回调完整 SEQ =================
    cbB = {}
    for cb in PIN["cb_list"]:
        tag = "cb_%02x" % (cb & 0xFFFF)
        cbB[cb] = check_body(tag, PIN["bodies"][tag])
        chk(cbB[cb]["size"] == 61 and cbB[cb]["insns"] == 22 and cbB[cb]["kind"] == "ret_cc3", "C %s 形状 61B/22/ret_cc3" % tag)
    rep = cbB[PIN["cb_list"][0]]
    tmpl = norm_seq(rep)
    for cb, b in cbB.items():
        chk(norm_seq(b) == tmpl, "C %s 模板归一 22/22" % hx(cb))
        fl = [int(op, 16) for off, h, m, op in b["seq"] if m == "call"]
        chk(fl == [PIN["cb_map"][cb]], "C %s 首站 call 靶==私有冲刷原语" % hx(cb))
        je = [(off, int(op, 16)) for off, h, m, op in b["seq"] if m == "je"]
        chk(len(je) == 1 and je[0][1] == b["start"] + 0x3B, "C %s je 尾靶=+0x3b" % hx(cb))
        tail = b["seq"][15:]
        chk([m for off, h, m, op in tail] == ["mov", "mov", "mov", "mov", "mov", "pop", "ret"]
            and tail[0][3] == "ecx, dword ptr [esi + 4]" and tail[1][3] == "eax, dword ptr [esi + 8]"
            and tail[2][3] == "dword ptr [ecx + 4], eax" and tail[3][3] == "dword ptr [esi + 4], 0"
            and tail[4][3] == "dword ptr [esi + 8], 0" and tail[5][2] == "pop" and tail[6][2] == "ret",
            "C %s 尾 7 条 [15]-[21] 结构" % hx(cb))
    SC = PIN["st"]["cb_d7e0"]
    for lab, mnem, op in (("flush_call", "call", None), ("node_load", "mov", "edx, dword ptr [esi + 4]"),
                          ("count_load", "mov", "ecx, dword ptr [esi + 8]"), ("count_not", "not", "ecx"),
                          ("lea", "lea", "eax, [esi + 4]"), ("slot_store", "mov", "dword ptr [ecx], edx"),
                          ("tail_node_load", "mov", "ecx, dword ptr [esi + 4]"), ("tail_count_load", "mov", "eax, dword ptr [esi + 8]"),
                          ("tail_count_store", "mov", "dword ptr [ecx + 4], eax"), ("tail_node_clear", "mov", "dword ptr [esi + 4], 0"),
                          ("tail_count_clear", "mov", "dword ptr [esi + 8], 0")):
        chk(u_(rep, mnem, op) == SC[lab], "C 代表体站 %s" % lab)
    emit("[PASS] C.U5 十回调完整 22 条＝十体全钉 61B/22 条 ret_cc3（模板归一掩 call rel32 逐行恒等 22/22）＋**尾 7 条 [15]-[21] 逐条补钉**＝mov ecx,[esi+4]/0x%x→mov eax,[esi+8]/0x%x→mov [ecx+4],eax/0x%x（计数回写）→mov [esi+4],0/0x%x→mov [esi+8],0/0x%x（双清）→pop esi/0x%x→ret（je 尾靶=+0x3b）＝与冲刷原语 merge 后段同构（寄存器换名）机读确认＝十首站 call 靶==十私有冲刷原语一一映射（R240 表对合）"
         % (SC["tail_node_load"], SC["tail_count_load"], SC["tail_count_store"], SC["tail_node_clear"], SC["tail_count_clear"], SC["pop_esi"]))

    # ================= D U6 SEH scope 入口体语义 =================
    HANDLER_M = ["mov", "lea", "mov", "xor", "call", "mov", "jmp"]

    def nrm(act):
        """funclet 归一（掩 call/jmp rel32·跳转目标转相对）——两侧地址不同·字节不恒等。"""
        return norm_seq({"start": act["start"], "seq": expand_seq(act["seq"])})

    def imm_pushes(b):
        """push 序（滤寄存器 push 与 tryLevel 槽初值 push -1）→ 立即数/地址 push。"""
        regs = ("-1", "eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi")
        return [op for off, hx_, m, op in b["seq"] if m == "push" and op not in regs]

    def tlv(b):
        return [(m, i32(int(op.split(", ")[1], 0))) for off, hx_, m, op in b["seq"]
                if op.startswith("dword ptr [ebp - 4], ") or op.startswith("byte ptr [ebp - 4], ")]

    n_fl, scope_hits, long_tags, vt_tags = 0, 0, [], []
    for k in TAG13:
        P = PIN["pairs"][k]
        sb = check_body("seh_" + k, PIN["bodies"]["seh_" + k])
        ib = check_body("init_" + k, PIN["bodies"]["init_" + k])
        hs = check_body("handler_" + k, PIN["bodies"]["handler_" + k])
        hi = check_body("init_handler_" + k, PIN["bodies"]["init_handler_" + k])
        sf, ifo = P["seh_funcinfo"], P["init_funcinfo"]
        long_form = n_(sb, "push", "ecx") == 1
        if long_form:
            long_tags.append(k)
        for h, sc, owner, F, dw_pin in ((hs, P["scope"], sb, sf, P["seh_dw"]), (hi, P["init_scope"], ib, ifo, P["init_dw"])):
            chk(h["size"] == 27 and h["insns"] == 7 and [m for off, hx_, m, op in h["seq"]] == HANDLER_M
                and h["seq"][4][3] == hx(0x6F771125) and h["seq"][6][3] == hx(0x6F771234), "D %s handler 七条形" % k)
            chk(int(h["seq"][5][3].split(", ")[1], 16) == F["fi"], "D %s handler 载入 FuncInfo 地址" % k)
            cookie_slot = h["seq"][2][3].split(", ", 1)[1]
            chk(cookie_slot == ("dword ptr [edx - 8]" if long_form else "dword ptr [edx - 4]"),
                "D %s handler cookie 槽形↔属主 push ecx" % k)
            dw = dw_all(sc)
            chk(dw == dw_pin and dw.get(".text") == [owner["start"] + 6] and set(dw) == {".text"}, "D %s scope↔push 站 1:1" % k)
            scope_hits += 1
            chk(dw_sites(F["fi"]) == [h["start"] + 0x12], "D %s FuncInfo 地址全 .text 恰 1（handler 载入站）" % k)
            d9 = [r32(F["fi"] + 4 * i) for i in range(9)]
            chk(d9 == F["fields"] and d9[0] == 0x19930522 and d9[1] == 2 and d9[2] == F["fi"] - 0x10
                and d9[3] == 0 and d9[4] == 0 and d9[5] == 0 and d9[6] == 0 and d9[7] == 0 and d9[8] == 1,
                "D %s FuncInfo 9 字段" % k)
            for s_, uw in enumerate(F["unwind"]):
                chk(i32(r32(d9[2] + 8 * s_)) == uw["to"] and r32(d9[2] + 8 * s_ + 4) == uw["action"]["start"],
                    "D %s unwind[%d] 表项" % (k, s_))
                check_body("%s unwind%d" % (k, s_), uw["action"])
            a0, a1 = F["unwind"][0]["action"], F["unwind"][1]["action"]
            chk([u_["to"] for u_ in F["unwind"]] == [-1, 0] and a0["end"] == a1["start"] and a1["end"] == h["start"],
                "D %s toState 链 [-1,0]＋funclet 簇连续布局" % k)
            n_fl += 2
        chk(all(nrm(sf["unwind"][i]["action"]) == nrm(ifo["unwind"][i]["action"]) for i in (0, 1)),
            "D %s init/SEH 侧 funclet 归一恒等" % k)
        # 从 SEH 体 SEQ 提取字段（R239 parse 同法）
        ps = imm_pushes(sb)
        chk(len(ps) == 9 and ps[0] == hx(P["scope"]) and ps[3] == "0xc" and ps[5] == hx(0x6F1571F0) and ps[7] == "0xc"
            and ps[2] == ps[6], "D %s SEH 体 push 序" % k)
        cb, cnt, slot1, slot2 = int(ps[1], 16), int(ps[2], 0), int(ps[4], 16), int(ps[8], 16)
        slot3 = int([op for off, hx_, m, op in sb["seq"] if m == "mov" and op.startswith("ecx, 0x")][0].split(", ")[1], 16)
        chk(slot2 - slot3 == 0x20 and slot1 - slot2 == cnt * 0xC and cnt in (1, 2, 4, 8), "D %s slot 三元组/count" % k)
        a0, a1 = sf["unwind"][0]["action"], sf["unwind"][1]["action"]
        x0, x1 = expand_seq(a0["seq"]), expand_seq(a1["seq"])
        if long_form:
            chk(x0[0][3] == "ecx, dword ptr [ebp - 0x10]" and x1[3][3] == "eax, dword ptr [ebp - 0x10]"
                and x1[4][3] == "eax, 0x20" and x1[5][2] == "push" and sb["size"] == 123 and ib["size"] == 149,
                "D %s 123B/149B 形 funclet 取 this 副本" % k)
        else:
            chk(x0[0][3] == "ecx, %s" % hx(slot3) and x1[3][3] == hx(slot2) and sb["size"] == 115 and ib["size"] == 131,
                "D %s 115B/131B 形 funclet 立即数" % k)
        chk(x0[1][2] == "jmp" and x0[1][3] == hx(0x6F1571E0) and x1[0][3] == hx(0x6F1571F0) and int(x1[1][3]) == cnt
            and x1[2][3] == "0xc" and x1[-2][2] == "call" and x1[-2][3] == hx(0x6F771B16) and x1[-1][2] == "ret",
            "D %s funclet 语义（A0=DeleteCS(slot3)·A1=dtor iter(slot2,0xc,count,lock_dtor)）" % k)
        chk(tlv(sb) == [("mov", 1), ("mov", 0), ("mov", -1)] and tlv(ib) == [("mov", 0), ("mov", 1)], "D %s tryLevel 写序" % k)
        chk(n_(sb, "push", "-1") == 1 and n_(ib, "push", "-1") == 1, "D %s tryLevel 初值 -1" % k)
        chk([op for off, hx_, m, op in sb["seq"] if m == "call"] == [hx(0x6F771B16), hx(0x6F771B16), hx(0x6F1571E0)],
            "D %s SEH 体调用序（元素 dtor iter→锁组 dtor iter→DeleteCS）" % k)
        chk([op for off, hx_, m, op in ib["seq"] if m == "call"] == [hx(0x6F157040), hx(0x6F771AB4), hx(0x6F771AB4), hx(0x6F77121F)],
            "D %s init 体调用序" % k)
        pi = imm_pushes(ib)
        chk(len(pi) == 12 and pi[0] == hx(P["init_scope"]) and pi[1] == hx(0x6F1571F0)
            and pi[2] == hx(0x6F157100) and int(pi[3]) == cnt and pi[4] == "0xc" and int(pi[5], 16) == slot2
            and int(pi[6], 16) == cb and pi[7] == hx(P["elem_ctor"]) and int(pi[8]) == cnt and pi[9] == "0xc"
            and int(pi[10], 16) == slot1 and pi[-1] == hx(P["seh"]), "D %s init 体实参对合（含 elem ctor push）" % k)
        chk(n_(ib, "mov", "ecx, %s" % hx(slot3)) == 1 and n_(ib, "push", hx(0x6F157040)) == 0, "D %s init 体 CS 构造实参" % k)
        chk(n_(ib, "call", hx(0x6F771AB4)) == 2 and n_(ib, "add", "esp, 4") == 1, "D %s init 体 ctor iter 两站＋atexit 调栈清理" % k)
        # 形差三站
        vtw2 = [(off, h, m, o) for off, h, m, o in ib["seq"] if hx(slot3 - 4) in o and m == "mov" and o.startswith("dword ptr [0x")]
        chk(len(vtw2) == (1 if long_form else 0) and (ib["size"] == 149) == long_form and (ib["size"] == 131) == (not long_form),
            "D %s vtable 写站↔131B/149B 形" % k)
        if vtw2:
            vt_tags.append(k)
            chk(int(vtw2[0][3].split(", ")[1], 16) != 0 and vtw2[0][0] > u_(ib, "push", hx(P["seh"])), "D %s vtable 写站位于 atexit 注册 push 之后" % k)
        chk(ib["size"] - sb["size"] == 16 + (10 if vtw2 else 0), "D %s init/SEH 体长差" % k)
        chk(n_(ib, "push", "ecx") == (1 if long_form else 0)
            and n_(ib, "mov", "dword ptr [ebp - 0x10], %s" % hx(slot3)) == (1 if long_form else 0), "D %s init 体 push ecx＋this 副本站" % k)
    chk(n_fl == 52 and scope_hits == 26, "D 52 funclet＋26 scope 对合")
    n_ctor = sum(n_({"seq": expand_seq(PIN["bodies"]["init_" + k]["seq"])}, "call", hx(0x6F771AB4)) for k in TAG13)
    n_dtor = sum(n_({"seq": expand_seq(PIN["bodies"]["seh_" + k]["seq"])}, "call", hx(0x6F771B16)) for k in TAG13)
    chk(n_ctor == 26 and n_dtor == 26, "D 农场 26 站 ctor iter＋26 站 dtor iter")
    chk(long_tags == ["540", "5c0", "880", "930", "a40", "be0"] and vt_tags == long_tags, "D 长形对象清单＝149B 形＝vtable 写站伴生")
    emit("[PASS] D.U6 SEH scope 入口体语义＝13 scope 入口（SEH 侧）＋13（init 侧）全为 __ehhandler 七条形 27B/7（mov edx,[esp+8]／lea eax,[edx+0xc]／mov ecx,[edx-4 或 -8]／xor／call __security_check_cookie 0x6f771125／mov eax,FuncInfo／jmp __CxxFrameHandler3 0x6f771234）＝scope 地址全镜像站恰 1＝属主 push 站（26 对合）·FuncInfo 地址全 .text 恰 1＝handler 载入站＝FuncInfo 26 件同构（magic 0x19930522·maxState 2·nTryBlocks 0·EHFlags 1·pUnwindMap=FuncInfo-0x10）＝unwind 两表项 {toState -1→A0=DeleteCS(slot3)｜toState 0→A1=eh vector dtor iter(slot2,0xc,count,0x6f1571f0)}·funclet %d 件全钉＝funclet 簇连续布局 [A0][A1][handler]＝**init 侧与 SEH 侧 funclet 逐对归一恒等（26 对·掩 rel32）＝构造体与析构体共享同一状态语义**＝tryLevel 写序机读（初值 push -1·SEH 体 1→0→-1·init 体 0→1）＝**115B/123B（SEH）与 131B/149B（init）形差三站解释**＝push ecx（1B）＋mov [ebp-0x10],this（7B·123B/149B 形 funclet 以 [ebp-0x10] 取 this·115B/131B 形 funclet 用立即数）＝长形 %d 体（%s）＝push ecx＋this 副本＋**vtable 写站 mov [slot3-4],vt（10B·149B 形伴生·恰同 %d 体）·位于 atexit 注册 push 之后；131B 形三者皆无**＝funclet 内 add eax,0x20 机读坐实 slot2=slot3+0x20·slot1=slot2+0xc×count＝**cookie 校验站点在 handler（异常路径）·正常路径 epilog pop 丢弃**＝R239 注记十一 115B/123B『语义亚形』形差语义就此定谳"
         % (n_fl, len(long_tags), "/".join(long_tags), len(vt_tags)))

    # ================= E +8 armed 写方谱静态面 =================
    so = check_body("stack_owner", PIN["bodies"]["stack_owner"])
    soh = check_body("stack_owner_handler", PIN["bodies"]["stack_owner_handler"])
    sef = check_body("stack_elem_funclet", PIN["bodies"]["stack_elem_funclet"])
    SK, SS = PIN["stack"], PIN["st"]["stack_owner"]
    d9 = [r32(SK["fi"] + 4 * i) for i in range(9)]
    chk(d9 == SK["funcinfo"]["fields"] and d9[0] == 0x19930522 and d9[1] == 1 and d9[2] == SK["fi"] - 8
        and i32(r32(SK["fi"] - 8)) == -1 and r32(SK["fi"] - 4) == SK["funcinfo"]["unwind"][0]["action"]["start"], "E 栈属主 FuncInfo（maxState 1·单 unwind 表项）")
    chk([m for off, hx_, m, op in soh["seq"]] == HANDLER_M and soh["seq"][2][3].split(", ", 1)[1] == "dword ptr [edx - 0x28]"
        and soh["seq"][4][3] == hx(0x6F771125) and int(soh["seq"][5][3].split(", ")[1], 16) == SK["fi"]
        and soh["seq"][6][3] == hx(0x6F771234), "E 栈属主 handler 七条形（cookie 槽 [edx-0x28]）")
    chk(dw_all(SK["scope"]) == SK["scope_dw"] == {".text": [so["start"] + 6]} and dw_all(sef["start"]) == SK["action_dw"]
        and set(SK["action_dw"]) == {".rdata"}, "E 栈属主 scope/funclet 引用站")
    chk([m for off, hx_, m, op in sef["seq"]] == ["lea", "jmp"] and sef["seq"][0][3] == "ecx, [ebp - 0x18]"
        and sef["seq"][1][3] == hx(0x6F7A7590), "E 栈元素 unwind funclet＝析构 [ebp-0x18]（尾跳 0x6f7a7590）")
    for lab, mnem, op in (("scope_push", "push", hx(SK["scope"])), ("elem_z0", "mov", "dword ptr [ebp - 0x18], 0"),
                          ("elem_node_store", "mov", "dword ptr [ebp - 0x14], eax"),
                          ("elem_not", "not", "eax"), ("elem_pend_store", "mov", "dword ptr [ebp - 0x10], eax"),
                          ("trylevel0", "mov", "dword ptr [ebp - 4], 0"), ("ctx_a", "mov", "dword ptr [ebp - 0x24], 0x6fbef824"),
                          ("ctx_b", "mov", "dword ptr [ebp - 0x24], 0x6fbef85c"), ("ctx_c", "mov", "dword ptr [ebp - 0x24], 0x6fbef89c"),
                          ("exec_call", "call", hx(0x6F7AF0A0)), ("execfree_call", "call", hx(0x6F7ADD30)),
                          ("execfree_lea", "lea", "ecx, [ebp - 0x18]"), ("cookie_xor", "xor", "eax, ebp")):
        chk(u_(so, mnem, op) == SS[lab], "E 栈属主站 %s" % lab)
    for lab, mnem, op in (("elem_lea_sites", "lea", "eax, [ebp - 0x14]"), ("acquire_a_sites", "call", hx(0x6F7B24A0)),
                          ("acquire_b_sites", "call", hx(0x6F7B25A0)), ("pend_read_sites", "mov", "esi, dword ptr [ebp - 0x10]"),
                          ("pend_read_test_sites", "test", "esi, esi"), ("pend_read_jle_sites", "jle", None),
                          ("elem_inline_flush_sites", "mov", "ecx, dword ptr [ebp - 0x10]")):
        chk(ops(so, mnem, op) == SS[lab], "E 栈属主站集 %s" % lab)
    chk(ops(so, "call", hx(0x6F7B2520)) == SS["acquire_c_sites"] and len(SS["acquire_c_sites"]) == 2 and SS["scc_calls"] == []
        and SS["pend_off10_writes"] == [SS["elem_pend_store"]], "E 栈属主取槽三站＋零 cookie 校验")
    chk(SS["elem_lea_sites"][0] < SS["elem_node_store"] < SS["elem_not"] < SS["elem_pend_store"]
        and [op for off, hx_, m, op in so["seq"] if off == SS["elem_not"]][0] == "eax", "E 栈元素 ctor 四站序（+8←~(&+4)）")
    chk(len(ops(so, None, "*dword ptr [ebp - 0x10],*")) == 1 and len(SS["pend_read_sites"]) == 1
        and len(SS["elem_inline_flush_sites"]) == 2, "E 栈元素 +8 写站恰 1（ctor 站）·读站 1＋内联冲刷读 2")
    chk(len(ops(so, "mov", "dword ptr [ebp - 0x20], 0xffffffff")) == 3 and len(ops(so, "mov", "dword ptr [ebp - 0x1c], 0")) == 3
        and len(ops(so, "mov", "*dword ptr [ebp - 0x24], *")) == 3, "E 栈属主 ctx 三元组三写（{-1,0} 各 3）")
    chk(all(n_(so, "mov", "dword ptr [%s + 8], *" % r) == 0 for r in ("eax", "ecx", "edx", "ebx", "esi", "edi"))
        and n_(so, None, "* + 8]*") == 0, "E 栈属主内零 [reg+8] 访问（读写在属主体全零·[edi+8] 读站∈取槽原语体）")

    def la_norm(b):
        out = []
        for off, h, m, o in b["seq"]:
            if m == "call":
                out.append((m, o))
            elif m in JCC and o.startswith("0x"):
                out.append((m, "@%+d" % (int(o, 16) - (b["start"] + off))))
            elif m in ("cmp", "add") and o.startswith("eax, "):
                out.append((m, "eax, #"))
            else:
                out.append((m, o))
        return out

    las = {}
    for tag in ("lease_acquire_c1a", "lease_acquire_c1b", "lease_acquire_c4"):
        las[tag] = check_body(tag, PIN["bodies"][tag])
        chk(las[tag]["size"] == 119 and las[tag]["insns"] == 51 and las[tag]["kind"] == "ret_cc9", "E %s 形状" % tag)
        cm, ad = ops(las[tag], "cmp"), ops(las[tag], "add")
        chk(len(cm) == 1 and len(ad) == 1
            and int([op for off, hx_, m, op in las[tag]["seq"] if off == ad[0]][0].split(", ")[1], 0)
            == int([op for off, hx_, m, op in las[tag]["seq"] if off == cm[0]][0].split(", ")[1], 0) + 3, "E %s 元素下标=count+3" % tag)
        ce = C[tag]
        chk(ce["e8"] == 2 and len(ce["e8_sites"]) == 2 and all(so["start"] <= s < so["end"] for s in ce["e8_sites"])
            and ce["e9"] == 0 and ce["dw"] == 0, "E %s caller 恰 2 全∈栈属主" % tag)
    chk(len({tuple(la_norm(b)) for b in las.values()}) == 1, "E 取槽原语三实例模板归一（仅 count 两站实例化差）")
    la4 = las["lease_acquire_c4"]
    SC = PIN["st"]["lease_acquire_c4"]
    for lab, mnem, op in (("this_load", "mov", "esi, ecx"), ("pend_load", "mov", "edi, dword ptr [esi + 8]"),
                          ("pend_jne", "jne", None), ("exit_call", "call", hx(0x6F158460)),
                          ("cursor_inc", "inc", "dword ptr [esi + 4]"), ("bound_cmp", "cmp", "eax, 4"),
                          ("enter_call", "call", hx(0x6F157840)), ("elem_off_add", "add", "eax, 7"),
                          ("elem_val_load", "mov", "edi, dword ptr [eax + ecx*4 + 4]"),
                          ("elem_jg", "jg", None), ("found_load", "mov", "eax, dword ptr [edi + 8]"),
                          ("found_cmovle", "cmovle", "eax, ecx"), ("pend_store", "mov", "dword ptr [esi + 8], eax")):
        chk(u_(la4, mnem, op) == SC[lab], "E 取槽 c4 站 %s" % lab)
    for lab, mnem, op in (("pend_test_sites", "test", "edi, edi"), ("cursor_load_sites", "mov", "eax, dword ptr [esi + 4]"),
                          ("cursor_test_sites", "test", "eax, eax")):
        chk(ops(la4, mnem, op) == SC[lab], "E 取槽 c4 站集 %s" % lab)
    chk(ops(la4, "lea", "ecx, [ecx + 8]") == SC["lockidx_lea_sites"] and len(SC["lockidx_lea_sites"]) == 2
        and ops(la4, "lea", "ecx, [eax + eax*2]") == SC["triple_lea_sites"] and len(SC["triple_lea_sites"]) == 3
        and ops(la4, "lea", "ecx, [eax + ecx*4]") == SC["lockaddr_lea_sites"] and len(SC["lockaddr_lea_sites"]) == 2
        and ops(la4, "push", "ebx") == SC["arg_pushes"] and len(SC["arg_pushes"]) == 3 and SC["arg_pushes"][0] == 3
        and u_(la4, "xor", "edi, edi") == SC["zero_edi"] and u_(la4, "ret", "4") == SC["ret4"], "E 取槽 c4 锁地址算术站")
    chk(int([op for off, h, m, op in la4["seq"] if m == "jmp"][0], 16) == la4["start"] + SC["cursor_load"]
        and SC["exit_call"] < SC["cursor_inc"] < SC["bound_cmp"] < SC["enter_call"] < SC["elem_off_add"] < SC["elem_val_load"]
        < SC["elem_test2"] < SC["elem_jg"] < SC["found_load"] < SC["pend_store"] and n_(la4, "jmp") == 1, "E 取槽 c4 站序（单回边→cursor_load）")
    chk(C["lease_exec_free"]["e8"] == 1 and so["start"] <= C["lease_exec_free"]["e8_sites"][0] < so["end"], "E 提交体 caller 恰 1∈栈属主")
    ef = check_body("lease_exec_free", PIN["bodies"]["lease_exec_free"])
    SE = PIN["st"]["lease_exec_free"]
    chk([m for off, h, m, op in ef["seq"]] == ["push", "mov", "push", "push", "mov", "lea", "test", "jne", "lea", "mov", "xor", "mov", "test", "push",
                                                 "mov", "cmovle", "call", "push", "push", "push", "push", "call", "pop", "mov", "pop", "pop", "ret"],
        "E 提交体指令形")
    for lab, mnem, op in (("vt_load", "mov", "edx, dword ptr [edi]"), ("vt_call", "call", "dword ptr [edx]"),
                          ("tag_push", "push", hx(0x6FBB5788)), ("m1_push", "push", "-2"), ("zero_push", "push", "0"),
                          ("free_call", "call", hx(0x6F1205CE))):
        chk(u_(ef, mnem, op) == SE[lab], "E 提交体站 %s" % lab)
    chk(ops(ef, "push", "edi") == SE["edi_push_sites"] and SE["edi_push_sites"] == [4, 44]
        and SE["vt_call"] < SE["zero_push"] < SE["m1_push"] < SE["tag_push"] < SE["edi_push_sites"][1] < SE["free_call"]
        and n_(ef, "call") == 2, "E 提交体站序（vt[0] 执行→Storm!#403 free push 序 0/-2/tag/edi）")
    chk(cstr(0x6FBB5788) == PIN["S"]["free_tag"] and PIN["S"]["free_tag"].startswith(".?AU") and iat[0x6F94E5C8].endswith("!#403"),
        "E 提交体 tag＝RTTI 名串＋IAT Storm!#403")
    chk(C["stack_owner"]["e8"] == 3 and C["stack_owner"]["e9"] == 0 and C["lease_elem_dtor"]["e9"] == 1
        and C["lease_elem_dtor"]["e9_sites"] == [sef["start"] + 3] and C["lease_elem_dtor"]["e8"] == 0, "E census 栈属主 E8 3／元素析构体 E9 恰 1＝unwind funclet")
    wf = writeform_census()
    chk(wf == PIN["writeform"] and wf["mov_reg_sum"] > 10000 and wf["mov_imm32"] > 5000 and 0 < wf["incdec"] < 1000
        and wf["mov_reg_top"][0][0] == "mov [ebp+8],eax", "E 写站形普查（字节形·含指令内假阳）")
    shape_tags = sorted(t for t in PIN["bodies"] if t.endswith("@shape"))
    for tag in shape_tags:
        check_body(tag, PIN["bodies"][tag])
    emit("[PASS] E.+8 armed 写方谱静态面＝栈上租约元素属主 0x6f7adef0（%dB/%d 条 ret_cc3·SEH 0x%x·FuncInfo 0x%x maxState 1·unwind[0]→%dB/%d 条 funclet＝lea ecx,[ebp-0x18] 尾跳元素析构 0x6f7a7590）＝栈元素 {[ebp-0x18]=0·[ebp-0x14]=&+4（空链自指）·[ebp-0x10]=~(&+4)} 三站内联 ctor＝**元素 +8 写站恰 1＝ctor 站（值=~指针·非正值）·全程零正值 armed 写**·tryLevel=0 后进 try＝三 ctx 取槽三元组 {0x6fbef824/0x6fbef85c/0x6fbef89c, -1, 0} 经取槽原语三实例 0x6f7b24a0/0x6f7b25a0/0x6f7b2520（各 %dB/%d 条 ret 4·count 实例化 1/1/4·caller 恰 2/2/2 全∈栈属主·E9/DW 零）＝读方谱机读＝游标 [ctx+4]≥0 支先 lock_exit(锁项=ctx[0]+(3*游标+8)*4)→游标++→cmp 游标,count jge 退出→lock_enter(锁项 下标=游标+1)→**元素读 [ctx[0]+(3*(游标+count+3)+8)*4+4] 为 edi·edi>0 即选中**（否则 edi=0 回边续扫）→选中＝[edi+8] 取值·cmovle 归零→写 [ctx+8]·返回 edi＝pend>0 支＝call 0x6f7af0a0(ebx,esi)→提交体 0x6f7add30（%dB/%d 条 ret 4·caller 恰 1∈栈属主）＝vt[0](node,max)→Storm!#403 free{node,tag=RTTI 名串 %s,-2,0}＝**+8 正值写方＝静态不收敛带界负结论**（.text 字节形 mov [reg+8],reg %d／mov [reg+8],imm32 %d／inc|dec [reg+8] %d·首形=栈参写 [ebp+8],eax·含指令内假阳·全域写方不可静态归属）＝沿留形状登记 %d 体（lease_exec_big 0x6f7af0a0／owner_pre 0x6f7b8390／task_lookup 0x6f7b87e0／lock 二层 0x6f158610/0x6f1586d0）"
         % (so["size"], so["insns"], SK["scope"], SK["fi"], sef["size"], sef["insns"],
            la4["size"], la4["insns"], ef["size"], ef["insns"], PIN["S"]["free_tag"],
            wf["mov_reg_sum"], wf["mov_imm32"], wf["incdec"], len(shape_tags)))

    # ================= F 0x6f157040/100/1f0/1e0 四原语 own-body =================
    for tag in ("cs_init", "cs_delete", "lock_ctor", "lock_dtor", "lock_enter", "lock_exit", "lockitem_m1_ctor",
                "lockitem_m2_ctor", "lockitem_dtor_a", "lockitem_dtor_b", "lock12_plus4_ctor"):
        B[tag] = check_body(tag, PIN["bodies"][tag])
        chk([(off, op) for off, h, m, op in B[tag]["seq"] if m == "call"] == [tuple(x) for x in PIN["st"][tag]["calls"]],
            "F %s call 站表" % tag)
    ci, cd, lc, ld = B["cs_init"], B["cs_delete"], B["lock_ctor"], B["lock_dtor"]
    chk([m for off, h, m, op in ci["seq"]] == ["push", "mov", "push", "call", "mov", "pop", "ret"]
        and iat[0x6F94E268].endswith("!InitializeCriticalSection") and n_(ci, "call", "dword ptr [0x6f94e268]") == 1,
        "F cs_init＝InitializeCriticalSection(this) 转发")
    chk([m for off, h, m, op in cd["seq"]] == ["push", "call", "ret"] and iat[0x6F94E288].endswith("!DeleteCriticalSection")
        and n_(cd, "call", "dword ptr [0x6f94e288]") == 1, "F cs_delete＝DeleteCriticalSection(this) 转发")
    chk([op for off, h, m, op in lc["seq"] if m == "call"] == [hx(0x6F1581F0), hx(0x6F1586C0)]
        and [m for off, h, m, op in lc["seq"]] == ["push", "mov", "call", "mov", "call", "mov", "pop", "ret"], "F lock_ctor 调用序")
    chk([op for off, h, m, op in ld["seq"] if m == "call"] == [hx(0x6F1585E0)] and ld["kind"] == "jmp_tail_cc6"
        and [op for off, h, m, op in ld["seq"] if m == "jmp"] == [hx(0x6F1581C0)], "F lock_dtor＝call dtor_a＋尾跳 dtor_b")
    m1, m2, da, db = B["lockitem_m1_ctor"], B["lockitem_m2_ctor"], B["lockitem_dtor_a"], B["lockitem_dtor_b"]
    chk(n_(m1, "mov", "ecx, 0x6fbdac08") == 1 and n_(m1, "call", hx(0x6F157790)) == 1 and n_(m1, "inc", "eax") == 1
        and n_(m1, "mov", "dword ptr [0x6fbdac28], eax") == 1 and n_(m1, "call", hx(0x6F1580A0)) == 1
        and n_(m1, "push", "dword ptr [0x6fbdac0c]") == 1
        and n_(m1, "call", "dword ptr [0x6f94e284]") == 1 and iat[0x6F94E284].endswith("!LeaveCriticalSection")
        and [m for off, h, m, op in m1["seq"]][-3:] == ["push", "call", "ret"], "F 锁项 ctor 一层体（inc eax＋回写计数站＋LeaveCS）")
    chk(n_(db, "mov", "ecx, 0x6fbdac08") == 1 and n_(db, "call", hx(0x6F157790)) == 1 and n_(db, "dec", "dword ptr [0x6fbdac28]") == 1
        and n_(db, "call", hx(0x6F157CD0)) == 1 and n_(db, "push", "dword ptr [0x6fbdac0c]") == 1
        and n_(db, "call", "dword ptr [0x6f94e284]") == 1 and [m for off, h, m, op in db["seq"]][-3:] == ["push", "call", "ret"],
        "F 锁项 dtor 一层体（计数递减站＋LeaveCS）")
    chk([m for off, h, m, op in m2["seq"]] == ["call", "mov", "ret"] and [op for off, h, m, op in m2["seq"] if m == "call"] == [hx(0x6F1585A0)]
        and u_(m2, "mov", "dword ptr [ecx + 8], 0") >= 0, "F 锁项 ctor 二层体（+8 清零）")
    chk([op for off, h, m, op in da["seq"] if m == "call"] == [hx(0x6F1584C0), hx(0x6F152AF0), hx(0x6F158000)]
        and n_(da, "lea", "ecx, [esi + 8]") == 1 and n_(da, "xor", "edx, edx") == 1 and n_(da, "test", "eax, eax") == 1,
        "F 锁项 dtor 二层体调用序")
    le, lx, l12 = B["lock_enter"], B["lock_exit"], B["lock12_plus4_ctor"]
    chk([op for off, h, m, op in le["seq"] if m == "call"] == [hx(0x6F158610)] and u_(le, "mov", "edx, dword ptr [ebp + 8]") >= 0
        and u_(le, "ret", "4") >= 0 and [op for off, h, m, op in lx["seq"] if m == "call"] == [hx(0x6F1586D0)]
        and u_(lx, "ret", "4") >= 0 and le["size"] == lx["size"] == 15, "F lock_enter/lock_exit＝索引→二层体壳")
    chk([op for off, h, m, op in l12["seq"] if m == "call"] == [hx(0x6F157100), hx(0x6F1574A0)] and u_(l12, "lea", "ecx, [esi + 0xc]") >= 0,
        "F 组合 ctor＝lock_ctor(this)＋子对象 ctor(this+0xc)")
    farm_ext = []
    for k in TAG13:
        for b in (PIN["bodies"]["init_" + k], PIN["bodies"]["seh_" + k]):
            farm_ext.append((b["start"], b["end"]))
        for side in ("seh_funcinfo", "init_funcinfo"):
            for uw in PIN["pairs"][k][side]["unwind"]:
                farm_ext.append((uw["action"]["start"], uw["action"]["end"]))

    def in_farm(s):
        return any(a <= s < b for a, b in farm_ext)

    FC = {"ins": len([s for s in e8_sites(0x6F157040) if in_farm(s)]),
          "del_e8": len([s for s in e8_sites(0x6F1571E0) if in_farm(s)]),
          "del_e9": len([s for s in e9_sites(0x6F1571E0) if in_farm(s)]),
          "lctor": len([s for s in dw_sites(0x6F157100) if in_farm(s)]),
          "ldtor": len([s for s in dw_sites(0x6F1571F0) if in_farm(s)])}
    chk(FC == PIN["S"]["farm_counts"], "F 农场侧引用计数机读对合（%s）" % FC)
    chk(FC["ins"] == 13 and FC["del_e9"] == 26, "F 农场侧计数语义（init 体 13×cs_init·funclet A0 26×E9→cs_delete）")
    chk(C["cs_init"]["e8"] == 67 and C["cs_init"]["dw"] == 1 and C["cs_delete"]["e8"] == 52 and C["cs_delete"]["e9"] == 108
        and C["cs_delete"]["dw"] == 3 and C["lock_ctor"]["e8"] == 1 and C["lock_ctor"]["dw"] == 33 and C["lock_dtor"]["e8"] == 0
        and C["lock_dtor"]["e9"] == 1 and C["lock_dtor"]["dw"] == 132 and C["lock_enter"]["e8"] == 252 and C["lock_enter"]["dw"] == 0
        and C["lock_exit"]["e8"] == 414 and C["lock_exit"]["e9"] == 4, "F census 四原语")
    chk(len(C["lock_ctor"]["e8_sites"]) == 1 and l12["start"] <= C["lock_ctor"]["e8_sites"][0] < l12["end"]
        and C["lock_dtor"]["e9_sites"] == [0x6F1571CE], "F lock_ctor 唯一 E8 caller＝组合 ctor／lock_dtor E9 唯一站＝垫内假阳（真尾跳靶为 dtor_b）")
    chk(PIN["bodies"]["lock_enter_impl@shape"]["size"] == 165 and PIN["bodies"]["lock_enter_impl@shape"]["insns"] == 52
        and PIN["bodies"]["lock_enter_impl@shape"]["kind"] == "hit_cc" and PIN["bodies"]["lock_exit_impl@shape"]["size"] == 52
        and PIN["bodies"]["lock_exit_impl@shape"]["insns"] == 21, "F 二层体形状登记")
    emit("[PASS] F.0x6f157040/100/1f0/1e0 四原语 own-body＝cs_init 0x6f157040（%dB/%d 条 ret_cc2＝InitializeCriticalSection(this) 转发·非 cookie 原语〔e0341 称谓交叉注记〕）＋cs_delete 0x6f1571e0（%dB/%d 条 ret_cc8＝DeleteCriticalSection(this) 转发）＋lock_ctor 0x6f157100（%dB/%d 条 ret_cc13＝m1 一层体 0x6f1581f0〔%dB/%d 条·全局 0x6fbdac08/0x6fbdac28/0x6fbdac0c 三件·计数站 inc＋LeaveCS 尾〕→m2 二层体 0x6f1586c0〔%dB/%d 条·[this+8]=0〕）＋lock_dtor 0x6f1571f0（%dB/%d 条 jmp_tail_cc6＝dtor_a 0x6f1585e0〔%dB/%d 条〕→尾跳 dtor_b 0x6f1581c0〔%dB/%d 条·计数 dec 站＋LeaveCS 尾〕）＋lock_enter 0x6f157840／lock_exit 0x6f158460（各 %dB/%d 条 ret 4＝索引→二层体 0x6f158610/0x6f1586d0 形状登记）＋组合 ctor 0x6f157020（%dB/%d 条＝lock_ctor(this)＋子对象 ctor 0x6f1574a0(this+0xc)）＝**锁项＝12B 索引锁对象**（ctor/dtor 各两层体·计数站 inc/dec 对称·LeaveCS 尾〔IAT LeaveCriticalSection〕·二层体语义沿留）＝农场侧引用计数机读对合＝ins %d／del_e8 %d／del_e9 %d／lctor %d／ldtor %d＝census cs_init E8 %d·DW %d／cs_delete E8 %d·E9 %d·DW %d／lock_ctor E8 %d·DW %d（唯一 E8 caller＝组合 ctor）／lock_dtor E8 %d·E9 %d·DW %d（E9 唯一站＝垫内假阳·真尾跳靶为 dtor_b）／lock_enter E8 %d／lock_exit E8 %d·E9 %d"
         % (ci["size"], ci["insns"], cd["size"], cd["insns"], lc["size"], lc["insns"], m1["size"], m1["insns"], m2["size"], m2["insns"],
            ld["size"], ld["insns"], da["size"], da["insns"], db["size"], db["insns"], le["size"], le["insns"], l12["size"], l12["insns"],
            FC["ins"], FC["del_e8"], FC["del_e9"], FC["lctor"], FC["ldtor"],
            C["cs_init"]["e8"], C["cs_init"]["dw"], C["cs_delete"]["e8"], C["cs_delete"]["e9"], C["cs_delete"]["dw"],
            C["lock_ctor"]["e8"], C["lock_ctor"]["dw"], C["lock_dtor"]["e8"], C["lock_dtor"]["e9"], C["lock_dtor"]["dw"],
            C["lock_enter"]["e8"], C["lock_exit"]["e8"], C["lock_exit"]["e9"]))

    # ================= G E-0071 池原语四体深层 =================
    for tag in ("pool_ctor", "pool_alloc", "pool_free", "pool_drain"):
        B[tag] = check_body(tag, PIN["bodies"][tag])
        chk([(off, op) for off, h, m, op in B[tag]["seq"] if m == "call"] == [tuple(x) for x in PIN["st"][tag]["calls"]],
            "G %s call 站表" % tag)
    pc, pa, pf, pd = B["pool_ctor"], B["pool_alloc"], B["pool_free"], B["pool_drain"]
    SG, S_ = PIN["st"], PIN["S"]
    chk(pc["size"] == 61 and pc["insns"] == 18 and pc["kind"] == "ret_cc3" and n_(pc, "ret", "8") == 1 and n_(pc, "call") == 0,
        "G ctor 形状")
    SGp = SG["pool_ctor"]
    chk(ops(pc, "cmp", "eax, edx") == SGp["cmp_sites"] and len(SGp["cmp_sites"]) == 2
        and u_(pc, "mov", "edx, 4") == SGp["size_gate"] and u_(pc, "mov", "edx, 1") == SGp["count_gate"]
        and n_(pc, "cmovb", "eax, edx") == 2, "G ctor＝size≥4／count≥1 下限钳制（cmp 渲染 eax, edx）")
    for lab, op in (("cnt_clear", "dword ptr [ecx + 8], 0"), ("blk_clear", "dword ptr [ecx + 0xc], 0"),
                    ("free_clear", "dword ptr [ecx + 0x10], 0"), ("size_store", "dword ptr [ecx], eax"),
                    ("count_store", "dword ptr [ecx + 4], eax")):
        chk(u_(pc, "mov", op) == SGp[lab], "G ctor 站 %s" % lab)
    chk(SGp["size_gate"] < SGp["size_cmp"] < SGp["cnt_clear"] < SGp["blk_clear"] < SGp["size_clamp"] < SGp["free_clear"]
        < SGp["size_store"] < SGp["count_gate"] < SGp["count_cmp"] < SGp["count_clamp"] < SGp["count_store"], "G ctor 站序")
    chk(pa["size"] == 156 and pa["insns"] == 66 and pa["kind"] == "ret_cc4" and n_(pa, "ret", "0xc") == 1, "G alloc 形状")
    SA = SG["pool_alloc"]
    chk([op for off, h, m, op in pa["seq"] if m == "call"] == [hx(0x6F120628), hx(0x6F7716BA)]
        and PIN["thunks"]["storm401"] == [0x6F120628, 0x6F94E678, S_["storm401_iat"]] and iat[0x6F94E678] == "Storm.dll!#401"
        and iat[0x6F94E470] == "MSVCR120.dll!memset", "G alloc 两 call＝Storm!#401 增配＋memset")
    for lab, mnem, op in (("free_cmp", "cmp", "dword ptr [esi + 0x10], 0"), ("def_flavor", "mov", "eax, 0x98"),
                          ("def_tag", "mov", "eax, 0x6f952d74"), ("bytes_expr", "add", "eax, 4"),
                          ("link_store", "mov", "dword ptr [edx], eax"), ("term_store", "mov", "dword ptr [edx], 0"),
                          ("blkhead_store", "mov", "dword ptr [ebx], eax"), ("blklist_store", "mov", "dword ptr [esi + 0xc], ebx"),
                          ("freehead_store", "mov", "dword ptr [esi + 0x10], edx"), ("pop_load", "mov", "edi, dword ptr [esi + 0x10]"),
                          ("pop_next", "mov", "eax, dword ptr [edi]"), ("pop_store", "mov", "dword ptr [esi + 0x10], eax"),
                          ("zero_gate", "cmp", "dword ptr [ebp + 8], 0"), ("memset_call", "call", hx(0x6F7716BA)),
                          ("count_inc", "inc", "dword ptr [esi + 8]"), ("ret", "ret", "0xc")):
        chk(u_(pa, mnem, op) == SA[lab], "G alloc 站 %s" % lab)
    chk(n_(pa, "imul", "eax, edx") == 1 and n_(pa, "cmovne", "eax, edi") == 1 and n_(pa, "cmovne", "eax, ecx") == 1
        and n_(pa, "add", "esp, 0xc") == 1 and n_(pa, "push", "dword ptr [esi]") == 1 and n_(pa, "cmp", "edx, 1") == 1,
        "G alloc＝size×count+4 字节增配·缺省 tag/flavor·memset 清零")
    chk(int([op for off, h, m, op in pa["seq"] if m == "jb"][0], 16) == pa["start"] + SA["loop_head"] and n_(pa, "jb") == 1
        and ops(pa, "mov", "eax, dword ptr [esi]") == SA["loop_head_sites"] and len(SA["loop_head_sites"]) == 2
        and SA["loop_head_sites"][1] == SA["loop_head"] and SA["loop_head_sites"][0] < SA["freehead_store"],
        "G alloc 自由链搭建环（jb 回边→loop_head＝环内尾项·首站＝增配取 size）")
    chk(SA["free_cmp"] < SA["def_flavor"] < SA["loop_head_sites"][0] < SA["bytes_expr"] < SA["freehead_store"] < SA["loop_head"]
        < SA["link_store"] < SA["term_store"] < SA["blkhead_store"] < SA["blklist_store"] < SA["zero_gate"] < SA["pop_load"]
        < SA["memset_call"] < SA["count_inc"] < SA["ret"], "G alloc 站序（取 size→增配→自由链头→环→块链头插→清零门→弹出→计数++）")
    chk(pf["size"] == 21 and pf["insns"] == 9 and n_(pf, "call") == 0 and n_(pf, "ret", "0xc") == 1
        and u_(pf, "mov", "eax, dword ptr [ecx + 0x10]") >= 0 and n_(pf, None, "*[ebp + 0xc]*") == 0 and n_(pf, None, "*[ebp + 0x10]*") == 0,
        "G free 形状（零 call·tag/flavor 参未用）")
    chk(u_(pf, "mov", "dword ptr [edx], eax") == SG["pool_free"]["push_next"] and u_(pf, "dec", "dword ptr [ecx + 8]") == SG["pool_free"]["count_dec"]
        and u_(pf, "mov", "dword ptr [ecx + 0x10], edx") == SG["pool_free"]["free_store"]
        and u_(pf, "mov", "edx, dword ptr [ebp + 8]") < SG["pool_free"]["push_next"] < SG["pool_free"]["count_dec"] < SG["pool_free"]["free_store"],
        "G free 站序（头插自由链→计数--）")
    chk(pd["size"] == 81 and pd["insns"] == 31 and pd["kind"] == "ret_cc15" and n_(pd, "ret", "0xc") == 1, "G drain 形状")
    SD = SG["pool_drain"]
    chk(ops(pd, "cmp", "dword ptr [esi + 0xc], 0") == SD["blk_cmp_sites"] and len(SD["blk_cmp_sites"]) == 2
        and n_(pd, "push", "0") == 1
        and n_(pd, "mov", "edi, 0x7f") == 1 and n_(pd, "mov", "ebx, 0x6f952d74") == 1
        and n_(pd, "cmovne", "edi, dword ptr [ebp + 0xc]") == 1 and n_(pd, "cmovne", "ebx, eax") == 1
        and n_(pd, "push", "ecx") == 1, "G drain＝块链逐块 Storm!#403 free")
    for lab, mnem, op in (("def_flavor", "mov", "edi, 0x7f"),
                          ("def_tag", "mov", "ebx, 0x6f952d74"), ("loop_load", "mov", "ecx, dword ptr [esi + 0xc]"),
                          ("loop_next", "mov", "dword ptr [esi + 0xc], eax"), ("free_call", "call", hx(0x6F1205CE)),
                          ("loop_back", "jne", None), ("free_clear", "mov", "dword ptr [esi + 0x10], 0"),
                          ("cnt_clear", "mov", "dword ptr [esi + 8], 0"), ("ret", "ret", "0xc")):
        chk(u_(pd, mnem, op) == SD[lab], "G drain 站 %s" % lab)
    chk(int([op for off, h, m, op in pd["seq"] if m == "jne"][0], 16) == pd["start"] + SD["loop_load"] and n_(pd, "jne") == 1
        and n_(pd, "mov", "eax, dword ptr [ecx]") == 1, "G drain 环（jne 回边→loop_load·先摘链后 free）")
    chk(SD["blk_cmp"] < SD["loop_load"] < SD["loop_next"] < SD["free_call"] < SD["loop_back"] < SD["free_clear"] < SD["cnt_clear"] < SD["ret"],
        "G drain 站序")
    chk(cstr(0x6F952D74) == S_["tag_str"] == "CDataAllocator.cpp" and PIN["thunks"]["storm403"] == [0x6F1205CE, 0x6F94E5C8, S_["storm403_iat"]]
        and iat[0x6F94E5C8] == "Storm.dll!#403", "G 缺省 tag 串＋Storm!#403 thunk")
    chk(C["pool_alloc"]["e8"] == 2286 and C["pool_free"]["e8"] == 2493 and C["pool_drain"]["e8"] == 2375 and C["pool_ctor"]["e8"] == 3819
        and all(C[t]["e9"] == 0 and C[t]["dw"] == 0 for t in ("pool_alloc", "pool_free", "pool_drain", "pool_ctor")), "G census 池四体")
    chk(pd["size"] == 0x51 and pd["insns"] == 31 and pf["size"] == 0x15 and pf["insns"] == 9, "G e0223ev93-poolfam 站钉对合")
    emit("[PASS] G.E-0071 池原语四体深层＝ctor 0x6f04d0a0（%dB/%d 条 ret 8＝{+0=max(elemSize,4)·+4=max(n,1)·+8/+0xc/+0x10=0}）＋alloc 0x6f04d150（%dB/%d 条 ret 0xc＝自由链空→按 [esi]×n+4 字节经 Storm!#401 增配〔缺省 tag 串 CDataAllocator.cpp／flavor 0x98·n==1 支取零参〕→块链头插 [block]=旧链头/[this+0xc]=block→自由链搭建 jb 环→弹出 [this+0x10]→a2≠0 支 memset(节点,0,[esi])→inc [this+8]）＋free 0x6f04d1f0（%dB/%d 条 ret 0xc·零 call＝[p]=旧自由头→dec [this+8]→[this+0x10]=p·tag/flavor 参未用）＋drain 0x6f04d0f0（%dB/%d 条 ret 0xc＝**ctx+0xc 块链逐块 Storm!#403 free**〔先摘链 [this+0xc]=[block] 后 free(block,tag,flavor,0)·缺省 tag 同上/flavor 0x7f·环内恰 1 call〕→尾 [this+0x10]=0·[this+8]=0）＝**R241 注记十三③『ctx 挂起链清扫环＋Ordinal_403 逐节点 delete』叙述勘正候选＝实为块链逐块 free·零逐节点 delete**（与 e0223 既档读法一致·站钉 size=0x51/31 条·0x15/9 条对合）＝census E8 alloc %d／free %d／drain %d／ctor %d（E9/DW 全零）"
         % (pc["size"], pc["insns"], pa["size"], pa["insns"], pf["size"], pf["insns"], pd["size"], pd["insns"],
            C["pool_alloc"]["e8"], C["pool_free"]["e8"], C["pool_drain"]["e8"], C["pool_ctor"]["e8"]))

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
        with open(path, "w", encoding="utf-8", newline=chr(10)) as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes", "sha256", h_new[:16], "prev", (h_old or "none")[:16],
              "SAME" if h_new == h_old else ("DIFF" if h_old else "NEW"))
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
