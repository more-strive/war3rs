# -*- coding: utf-8 -*-
# R216 探针（RENDER-SDBHOST11-EV·第 216 轮＝R215 沿留①②闭合·零桥 capstone＋PE 直读）：
# R1=0x6f6ed『碎片』A/B 真入口定谳＝FUN_6f6ed970／FUN_6f6ed9b0 own-body 55B/13（非标序言 56 6a 01 8b f1·前界 int3 填充）＝R215 尾段为本体后缀＋两带虚表 slot3（+0xc）成员 join；
# R2=两带虚表四槽全图；R3=head 检验勘正＝R215 R3.head 原检验逐字复刻（界含尾 int3＝任何候选必判负＝空转）
#   ＋修正检验入口唯一＋『ff ff ff ff 数据带』定性反转（mov [esi+0x24],-1 的 imm32）；
# R4=非标序言族普查（.text 恰 209／cc 前界 175）；R5=0x6f6ed 域窗 [0x6f6ed8b0,0x6f6eda30) 六块函数地图＋邻体四件 own-body；
# R6=stub 远亲 callee 族 own-body（四址既档引用＋SEQ 补录·0x6f6ea640 新钉＋孪生 0x6f6ea6d0）＋caller containment＋stub 第五项形。
# 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline=chr(10))

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost16-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []
NL = chr(10)
CC = bytes.fromhex("cc")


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


def cstr(va, cap=96):
    b = rb(va, cap)
    z = b.find(bytes([0]))
    return b[:z] if z >= 0 else b


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag, expect=None):
    seq = decode_win(va, end)
    emit("  " + tag + " SEQ〔" + str(len(seq)) + " 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit("  " + hex(a) + "  " + h.ljust(14) + " " + mn + " " + op)
    if expect is not None:
        check(tag + ".count", len(seq) == expect, str(len(seq)) + " 条（期望 " + str(expect) + "）")
    return seq


def census_all(target):
    e8, e9, dw = [], [], []
    tb = struct.pack("<I", target)
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for op, lst in ((0xE8, e8), (0xE9, e9)):
            i = blob.find(bytes([op]))
            while i >= 0:
                if i <= n - 6:
                    rel = struct.unpack_from("<i", blob, i + 1)[0]
                    if va0 + i + 5 + rel == target:
                        lst.append(va0 + i)
                i = blob.find(bytes([op]), i + 1)
        i = blob.find(tb)
        while i >= 0:
            if i <= n - 5:
                dw.append(va0 + i)
            i = blob.find(tb, i + 1)
    return e8, e9, dw


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))
NONSTD = (bytes.fromhex("566a018bf1"), bytes.fromhex("566a008bf1"))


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


def host_of(site, back=0x600):
    for k in range(0, back):
        va = site - k
        b = rb(va, 5)
        std = b[:3] in PROLOGUES or b[:2] in (bytes.fromhex("8bff"),)
        non = b[:5] in NONSTD
        if not (std or non):
            continue
        if rb(va - 1, 1) != bytes([0xCC]):
            continue
        seq, iend, kind = walk(va)
        if va <= site < iend:
            return (va, iend, len(seq), kind)
    return None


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


def head_check(cand, stop):
    va = cand
    good = True
    while va < stop and good:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            good = False
            break
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            good = False
            break
        va += ins.size
    return bool(good and va == stop)


def stub_info(site):
    info = {"site": site}
    if rb(site - 3, 3) == bytes.fromhex("8b4df0"):
        info.update(form="frame_noadd", entry=site - 3, entry_len=8)
    elif rb(site - 3, 3) == bytes.fromhex("8b4d08"):
        info.update(form="frame_arg8", entry=site - 3, entry_len=8)
    elif rb(site - 6, 5) == bytes.fromhex("8b4df083c1"):
        info.update(form="frame_add8", entry=site - 6, entry_len=11)
    elif rb(site - 9, 5) == bytes.fromhex("8b4df081c1"):
        info.update(form="frame_add32", entry=site - 9, entry_len=14)
    elif rb(site - 5, 1) == bytes.fromhex("b9"):
        info.update(form="band", entry=site - 5, entry_len=10)
    elif rb(site, 1) == bytes.fromhex("e9") and rb(site - 1, 1) == bytes([0xCC]) and rb(site + 5, 1) == bytes([0xCC]):
        info.update(form="thunk5", entry=site, entry_len=5)
    else:
        info.update(form="unknown", entry=None, entry_len=0)
    if info.get("entry") is not None:
        info["entry_hex"] = rb(info["entry"], info["entry_len"]).hex()
        info["handler_after"] = rb(info["entry"] + info["entry_len"], 3).hex()
        info["scope_dw"] = census_all(info["entry"])[2]
    return info


# ---- 期望值＝侦察读数直拷（recon16.py → recon_out16.json·builder bp16.py 机械注入·零手抄）----
EXP = {
    "A": {"start": 0x6f6ed970, "iend": 0x6f6ed9a7, "size": 55, "count": 13, "kind": "ret_cc9", "pre_cc": 3, "body_sha": "33d303687902b791718a301b8ad63340ad5cec5eb59ff019d6dcb03bef55305e", "pad_end": 0x6f6ed9a8, "pad_count": 14, "pad_sha": "87c5910e3cb42f7f22ae4e20faad17dc9c00257f016d4ec166870b6b869c0fe7", "e8": [], "e9": [], "dw": ["0x6fa56fa4"]},
    "B": {"start": 0x6f6ed9b0, "iend": 0x6f6ed9e7, "size": 55, "count": 13, "kind": "ret_cc9", "pre_cc": 9, "body_sha": "b90d84f5d8ad1c371a3344eb905058ec4e331adec1ca8f7d3b37779419472ba1", "pad_end": 0x6f6ed9e8, "pad_count": 14, "pad_sha": "dd6702ac1ab134b13875ec0f627f2bcc6b7e603db45ec9287c51e5502cc20411", "e8": [], "e9": [], "dw": ["0x6fa575b8"]},
    "N8B0": {"start": 0x6f6ed8b0, "iend": 0x6f6ed928, "size": 120, "count": 45, "kind": "ret_cc8", "pre_cc": 7, "body_sha": "cdbb944fbce542b48317c142a24bf28464d3d8ffeffe87f9ee2ac3bbd9b5227d", "pad_end": 0x6f6ed928, "pad_count": 45, "pad_sha": "cdbb944fbce542b48317c142a24bf28464d3d8ffeffe87f9ee2ac3bbd9b5227d", "e8": [], "e9": [], "dw": []},
    "N930": {"start": 0x6f6ed930, "iend": 0x6f6ed96d, "size": 61, "count": 27, "kind": "ret_cc3", "pre_cc": 8, "body_sha": "522ebffb0cadf2561f1d89ce40a5e863dbf764dbc73f388455a3ddabc58294b9", "pad_end": 0x6f6ed96d, "pad_count": 27, "pad_sha": "522ebffb0cadf2561f1d89ce40a5e863dbf764dbc73f388455a3ddabc58294b9", "e8": [], "e9": [], "dw": []},
    "N9F0": {"start": 0x6f6ed9f0, "iend": 0x6f6eda14, "size": 36, "count": 12, "kind": "ret_cc12", "pre_cc": 9, "body_sha": "aea4ed7b4abc5f42ba276ac04f427450112226929e655ef7902a7477029a6b78", "pad_end": 0x6f6eda14, "pad_count": 12, "pad_sha": "aea4ed7b4abc5f42ba276ac04f427450112226929e655ef7902a7477029a6b78", "e8": [], "e9": [], "dw": []},
    "NA20": {"start": 0x6f6eda20, "iend": 0x6f6eda29, "size": 9, "count": 4, "kind": "jmp_tail_cc7", "pre_cc": 12, "body_sha": "05ffbc5206b97a6669b5362c19639890544baa5cb499a7ba5e1a11a95c14a066", "pad_end": 0x6f6eda29, "pad_count": 4, "pad_sha": "05ffbc5206b97a6669b5362c19639890544baa5cb499a7ba5e1a11a95c14a066", "e8": [], "e9": [], "dw": []},
    "AA80": {"start": 0x6f6eaa80, "iend": 0x6f6eaa87, "size": 7, "count": 2, "kind": "ret_cc9", "pre_cc": 15, "body_sha": "fa9f7aa3e74ae796af527f540291a589ab93da416f891aebce57c86500ef8cfd", "pad_end": 0x6f6eaa87, "pad_count": 2, "pad_sha": "fa9f7aa3e74ae796af527f540291a589ab93da416f891aebce57c86500ef8cfd", "e8": [], "e9": ["0x6f931423", "0x6f9325f3"], "dw": []},
    "A460": {"start": 0x6f6ea460, "iend": 0x6f6ea477, "size": 23, "count": 9, "kind": "ret_cc9", "pre_cc": 3, "body_sha": "14587e20e8c5c79a30ff510d12f00d73d8ab1377cd484535c130a87572f9a2bb", "pad_end": 0x6f6ea477, "pad_count": 9, "pad_sha": "14587e20e8c5c79a30ff510d12f00d73d8ab1377cd484535c130a87572f9a2bb", "e8": [], "e9": ["0x6f93142e", "0x6f931456"], "dw": []},
    "A640": {"start": 0x6f6ea640, "iend": 0x6f6ea6c5, "size": 133, "count": 49, "kind": "ret_cc11", "pre_cc": 11, "body_sha": "6e4fbee476834c9121f5eac69cd4f0472701482a036ead9e8b7638eb7e86ba00", "pad_end": 0x6f6ea6c5, "pad_count": 49, "pad_sha": "6e4fbee476834c9121f5eac69cd4f0472701482a036ead9e8b7638eb7e86ba00", "e8": ["0x6f6eadfe", "0x6f6eb70e", "0x6f6ed8ff", "0x6f6ef8ab"], "e9": ["0x6f931483", "0x6f9314b3", "0x6f9315a3", "0x6f931723"], "dw": []},
    "AD70": {"start": 0x6f6ead70, "iend": 0x6f6ead75, "size": 5, "count": 1, "kind": "jmp_tail_cc11", "pre_cc": 9, "body_sha": "2dc59db5b717bede91d4aa5ffa397568ce92f35ab19500f262a24937a06fc5e4", "pad_end": 0x6f6ead75, "pad_count": 1, "pad_sha": "2dc59db5b717bede91d4aa5ffa397568ce92f35ab19500f262a24937a06fc5e4", "e8": [], "e9": ["0x6f9312e9", "0x6f9313f9"], "dw": []},
    "D4EE0": {"start": 0x6f0d4ee0, "iend": 0x6f0d4ef7, "size": 23, "count": 9, "kind": "ret_cc9", "pre_cc": 9, "body_sha": "4d983fc3d8278abaa58bbedee1289379c8f7adb201e4ebb06586ac3c4c37d43f", "pad_end": 0x6f0d4ef7, "pad_count": 9, "pad_sha": "4d983fc3d8278abaa58bbedee1289379c8f7adb201e4ebb06586ac3c4c37d43f", "e8": [], "e9": ["0x6f8c18d6", "0x6f8d8326", "0x6f8dbd4e", "0x6f8dbf1e", "0x6f9312a9", "0x6f9313c6", "0x6f931543", "0x6f9315d3", "0x6f931606", "0x6f931646", "0x6f931686", "0x6f931853", "0x6f9318f3", "0x6f931e93", "0x6f931ec3", "0x6f931ef6", "0x6f9320a4", "0x6f93214c", "0x6f93245c", "0x6f932504", "0x6f932da3", "0x6f933753", "0x6f933993", "0x6f93399b", "0x6f933a03", "0x6f933a41"], "dw": ["0x6f017ab1", "0x6f94c611"]},
    "A6D0": {"start": 0x6f6ea6d0, "iend": 0x6f6ea755, "size": 133, "count": 49, "kind": "ret_cc11", "pre_cc": 11, "body_sha": "3d33a8b2ebb6036b4ad54fc0433b927c401c5141b8c5ce8d5115c2c5ccdf856e", "pad_end": 0x6f6ea755, "pad_count": 49, "pad_sha": "3d33a8b2ebb6036b4ad54fc0433b927c401c5141b8c5ce8d5115c2c5ccdf856e", "e8": ["0x6f6eb7b6", "0x6f6ed951", "0x6f6ef8e6"], "e9": ["0x6f6eae50"], "dw": []},
}
VT = {
    "A": {"vt": 0x6fa56f98, "col": 0x6facb624, "col_sig": 0x0, "td": 0x6fbb3664, "name_hex": "2e3f41563f245453486173685461626c654055546578496d61676548617368404056484153484b45595f535452494040404000", "slots": [0x6f6ef870, 0x6f6ef900, 0x6f6eb4b0, 0x6f6ed970], "after_hex": "443a5c4275696c64"},
    "B": {"vt": 0x6fa575ac, "col": 0x6facb66c, "col_sig": 0x0, "td": 0x6fbb36a0, "name_hex": "2e3f41563f245453486173685461626c6540555745555761726e696e6748617368404056484153484b45595f535452494040404000", "slots": [0x6f6ef8e0, 0x6f6ef9e0, 0x6f6eb4e0, 0x6f6ed9b0], "after_hex": "2573207475726e65"},
}
CALLS = {
    "A": [0x6f6ef750, 0x6f6ea310],
    "B": [0x6f6ef7e0, 0x6f6ea390],
    "N8B0": [0x6f6ed8e4, 0x6f197ab0, 0x6f6ea640, 0x6f1205ce],
    "N930": [0x6f6ed945, 0x6f6ea6d0, 0x6f1205ce],
    "N9F0": [0x6f04f1a0],
    "NA20": [0x6f6cac30],
    "A460": [0x6f1205ce],
    "A640": [0x6f1205ce, 0x6f6ea677, 0x6f6ea6ac],
    "AD70": [0x6f6ea070],
    "D4EE0": [0x6f1205ce],
    "A6D0": [0x6f1205ce, 0x6f6ea707, 0x6f6ea73c],
}
CALL_SITES = {
    "A": [0x6f6ed975, 0x6f6ed98b],
    "B": [0x6f6ed9b5, 0x6f6ed9cb],
    "N8B0": [0x6f6ed8df, 0x6f6ed8f8, 0x6f6ed8ff, 0x6f6ed90e],
    "N930": [0x6f6ed940, 0x6f6ed951, 0x6f6ed960],
    "N9F0": [0x6f6ed9fc],
    "NA20": [0x6f6eda24],
    "A460": [0x6f6ea471],
    "A640": [0x6f6ea657, 0x6f6ea66d, 0x6f6ea6a3],
    "AD70": [0x6f6ead70],
    "D4EE0": [0x6f0d4ef1],
    "A6D0": [0x6f6ea6e7, 0x6f6ea6fd, 0x6f6ea733],
}
TWIN_DIFF = [0x6, 0x7, 0x1c]
TWIN640_DIFF = [0x18, 0x19]
R215_TAIL = {"A": {"site": 0x6f6ed975, "sha": "9f16a566f8d04366f17a49c313c2ba880ddc565ae2ebcdea8410bb62a5508bc2"}, "B": {"site": 0x6f6ed9b5, "sha": "0cd35d6e7378f77bc4a07761eb62f3b8a14586d6dbbb9551ab4b97e30596ece3"}}
NEW_HITS = {"A": [0x6f6ed970, 0x6f6ed971, 0x6f6ed972, 0x6f6ed973, 0x6f6ed974, 0x6f6ed975], "B": [0x6f6ed9b0, 0x6f6ed9b1, 0x6f6ed9b2, 0x6f6ed9b3, 0x6f6ed9b4, 0x6f6ed9b5]}
FFF = {
    "A": {"ins": 0x6f6ed984, "imm": 0x6f6ed987, "ins_hex": "c74624ffffffff", "imm_hex": "ffffffff", "op": "dword ptr [esi + 0x24], 0xffffffff"},
    "B": {"ins": 0x6f6ed9c4, "imm": 0x6f6ed9c7, "ins_hex": "c74624ffffffff", "imm_hex": "ffffffff", "op": "dword ptr [esi + 0x24], 0xffffffff"},
}
WIN_BLOCKS = [
    (0x6f6ed8b0, 0x6f6ed928, 45, "ret 4", True),
    (0x6f6ed930, 0x6f6ed96d, 27, "ret 4", True),
    (0x6f6ed970, 0x6f6ed9a7, 13, "ret", True),
    (0x6f6ed9b0, 0x6f6ed9e7, 13, "ret", True),
    (0x6f6ed9f0, 0x6f6eda14, 12, "ret", True),
    (0x6f6eda20, 0x6f6eda29, 4, "jmp 0x6f6cac30", True),
]
NONSTD_CENSUS = {
    "566a018bf1": (209, 175, True, True),
    "566a008bf1": (67, 22, False, False),
}
HOSTS = {
    "0x6f6eadfe": (0x6f6eadc0, 0x6f6eae13, 29, "ret_cc13"),
    "0x6f6eb70e": (0x6f6eb6d0, 0x6f6eb73c, 37, "ret_cc4"),
    "0x6f6ed8ff": (0x6f6ed8b0, 0x6f6ed928, 45, "ret_cc8"),
    "0x6f6ef8ab": (0x6f6ef870, 0x6f6ef8d1, 32, "ret_cc15"),
    "0x6f6eb7b6": (0x6f6eb7b0, 0x6f6eb7db, 18, "ret_cc5"),
    "0x6f6ed951": (0x6f6ed930, 0x6f6ed96d, 27, "ret_cc3"),
    "0x6f6ef8e6": (0x6f6ef8e0, 0x6f6ef900, 11, "ret_seamless_prologue"),
}
STUBS = {
    "A640": [(0x6f931483, "frame_noadd", 0x6f931480, 8, "8b4df0e9b891dbff", ["0x6fb46308"], "8b5424"), (0x6f9314b3, "frame_noadd", 0x6f9314b0, 8, "8b4df0e98891dbff", ["0x6fb46334"], "8b5424"), (0x6f9315a3, "frame_arg8", 0x6f9315a0, 8, "8b4d08e99890dbff", ["0x6fb46360"], "8b5424"), (0x6f931723, "frame_arg8", 0x6f931720, 8, "8b4d08e9188fdbff", ["0x6fb4638c"], "8b5424")],
    "A6D0": [(0x6f6eae50, "thunk5", 0x6f6eae50, 5, "e97bf8ffff", [], "cccccc")],
}
THUNK_EAE50 = (0, 0, [])
SCOPE_PUSH = {
    "0x6f9315a8": (["0x6f6ed8b6"], 0x6f6ed8b0, 0x6f6ed928),
    "0x6f931728": (["0x6f6ef876"], 0x6f6ef870, 0x6f6ef8d1),
}
STR_HEX = {
    "0x6f9518fc": "443a5c4275696c645365727665725c335c776f726b2d6769745c7761726372616674332d7265706f7369746f72795c53746f726d5c485c7374706c2e6800",
    "0x6fb7dfec": "2e3f415643496d566563746f72404e54656d70657374404000",
    "0x6fbb33dc": "2e3f4155546578496d61676548617368404000",
    "0x6fbb33f8": "2e3f41555745555761726e696e6748617368404000",
    "0x6fbb348c": "2e50415643556e646f61626c65404000",
    "0x6fbb366c": "2e3f41563f245453486173685461626c654055546578496d61676548617368404056484153484b45595f535452494040404000",
    "0x6fbb36a8": "2e3f41563f245453486173685461626c6540555745555761726e696e6748617368404056484153484b45595f535452494040404000",
}
E0134_SITES = [0x6f9320a4, 0x6f93214c, 0x6f93245c, 0x6f932504]
DW_OP = {
    "0x6f017ab1": "68",
    "0x6f94c611": "68",
}
A_ENTRY, B_ENTRY = 0x6f6ed970, 0x6f6ed9b0

emit("")
emit("[R1] 0x6f6ed『碎片』A/B＝真入口定谳＝FUN_6f6ed970／FUN_6f6ed9b0 own-body 55B/13（非标序言 56 6a 01 8b f1）＝R215 沿留①闭合")
emit("  入口证据＝前界 int3 填充（A 前 3／B 前 9）后首字节 56（push esi）→6a 01（push 1 实参）→8b f1（mov esi,ecx）；R215 尾段 [975,9a8)/[9b5,9e8)＝本体后缀（seq_pad[3:] 逐元组恒等）＝尾段登记形升格为整函登记＝非大函数·非碎片·非数据带")
emit("  体语义＝push 1→call D2/D1（0x6f6ef750／0x6f6ef7e0·节点重挂支·callee ret 4 自弹）→lea ecx,[esi+0x14]→[esi+0x10]=0→[esi+0x24]=-1→call T2/T3（0x6f6ea310／0x6f6ea390·桶阵拆除）→[esi+0x14/0x18/0x1c] 三 dword 清零→pop esi/裸 ret＝TSHashTable 实例清理形（业务名未定谳·与 R214 实例析构体 760/7f0 之差＝无 SEH·无种子写·无 S 核摘挂）")
e = EXP["A"]
f = body_facts(e["start"])
dis_dump(e["start"], e["pad_end"], "A", expect=e["pad_count"])
check("A.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"]),
      "真界 [" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]))
check("A.entry5", rb(e["start"], 5).hex() == "566a018bf1" and rb(e["iend"], 1) == CC and rb(e["start"] - 1, 1) == CC,
      "入口五字节 " + rb(e["start"], 5).hex() + "＝非标序言（push esi; push 1; mov esi,ecx）·码尾 int3·入口前字节 int3")
check("A.body_sha", f["body_sha"] == e["body_sha"], f["body_sha"][:16] + "…＝码体整流锚（不含尾 int3）")
pad = hashlib.sha256(rb(e["start"], e["pad_end"] - e["start"])).hexdigest()
check("A.pad_sha", pad == e["pad_sha"] and e["pad_end"] - e["start"] == e["size"] + 1, pad[:16] + "…＝含尾 int3 整流锚（R215 尾段口径延伸）")
d = dict((a, (mn, op)) for a, h, mn, op in f["seq"])
st = [(a, t) for a, t in zip(CALL_SITES["A"], CALLS["A"]) if d.get(a) != ("call", hex(t))]
check("A.stations", not st, "站 join 零漂移＝" + "／".join(hex(a) + " call " + hex(t) for a, t in zip(CALL_SITES["A"], CALLS["A"])))
c = census_all(e["start"])
check("A.census", c[0] == [] and c[1] == [] and [hex(x) for x in c[2]] == e["dw"],
      "E8 0/E9 0/dw 恰 " + str(len(c[2])) + " " + hl(c[2]) + "＝两带虚表 slot3（+0xc）〔vt 活域〕")
e = EXP["B"]
f = body_facts(e["start"])
dis_dump(e["start"], e["pad_end"], "B", expect=e["pad_count"])
check("B.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"]),
      "真界 [" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]))
check("B.entry5", rb(e["start"], 5).hex() == "566a018bf1" and rb(e["iend"], 1) == CC and rb(e["start"] - 1, 1) == CC,
      "入口五字节 " + rb(e["start"], 5).hex() + "＝非标序言（push esi; push 1; mov esi,ecx）·码尾 int3·入口前字节 int3")
check("B.body_sha", f["body_sha"] == e["body_sha"], f["body_sha"][:16] + "…＝码体整流锚（不含尾 int3）")
pad = hashlib.sha256(rb(e["start"], e["pad_end"] - e["start"])).hexdigest()
check("B.pad_sha", pad == e["pad_sha"] and e["pad_end"] - e["start"] == e["size"] + 1, pad[:16] + "…＝含尾 int3 整流锚（R215 尾段口径延伸）")
d = dict((a, (mn, op)) for a, h, mn, op in f["seq"])
st = [(a, t) for a, t in zip(CALL_SITES["B"], CALLS["B"]) if d.get(a) != ("call", hex(t))]
check("B.stations", not st, "站 join 零漂移＝" + "／".join(hex(a) + " call " + hex(t) for a, t in zip(CALL_SITES["B"], CALLS["B"])))
c = census_all(e["start"])
check("B.census", c[0] == [] and c[1] == [] and [hex(x) for x in c[2]] == e["dw"],
      "E8 0/E9 0/dw 恰 " + str(len(c[2])) + " " + hl(c[2]) + "＝两带虚表 slot3（+0xc）〔vt 活域〕")
n = min(EXP["A"]["size"], EXP["B"]["size"])
ba, bb = rb(A_ENTRY, n), rb(B_ENTRY, n)
mdiff = [i for i in range(n) if ba[i] != bb[i]]
check("R1.twin", EXP["A"]["size"] == EXP["B"]["size"] and mdiff == TWIN_DIFF,
      "970/9b0 孪生＝逐字节 diff 恰 " + str(mdiff) + "＝call D2↔D1／T2↔T3 rel32 站址位移差")
t = R215_TAIL["A"]
tail = hashlib.sha256(rb(t["site"], 51)).hexdigest()
check("R1.r215tailA", tail == t["sha"] and decode_win(t["site"], t["site"] + 51) == decode_win(t["site"], EXP["A"]["pad_end"]),
      "R215 尾段 sha 零漂移 " + tail[:16] + "…＝本体第 4 条指令起的后缀（整函登记与尾段登记相容）")
t = R215_TAIL["B"]
tail = hashlib.sha256(rb(t["site"], 51)).hexdigest()
check("R1.r215tailB", tail == t["sha"] and decode_win(t["site"], t["site"] + 51) == decode_win(t["site"], EXP["B"]["pad_end"]),
      "R215 尾段 sha 零漂移 " + tail[:16] + "…＝本体第 4 条指令起的后缀（整函登记与尾段登记相容）")

emit("")
emit("[R2] 两带虚表四槽全图＝A/B 为 slot3（+0xc）成员（R214 种子 vtable／deleting-dtor slot2 join）")
v = VT["A"]
slots = [u32(v["vt"] + 4 * i) for i in range(4)]
col = u32(v["vt"] - 4)
td = u32(col + 12)
emit("  VT_A " + hex(v["vt"]) + "（COL " + hex(col) + " sig " + str(u32(col)) + "→TD " + hex(td) + "→名串机读）＝槽 {" + "／".join("slot" + str(i) + " " + hex(s) for i, s in enumerate(slots)) + "}＝表尾 +0x10 起 " + rb(v["vt"] + 16, 8).hex() + "（非代码 dword·串字节）")
check("A.vt", slots == v["slots"] and col == v["col"] and u32(col) == v["col_sig"] and td == v["td"],
      "槽表/COL/TD 逐项机器对拍（slot3＝" + hex(slots[3]) + "＝本刀 A/B 入口）")
check("A.vtname", (cstr(td + 8, 96) + bytes([0])).hex() == v["name_hex"],
      "RTTI 名串机读（TD+8）＝" + cstr(td + 8, 96).decode("latin1") + "〔存串机读原样·R214 HASHKEY_STRING 读法 join·截短成因未核〕")
check("A.vtslot3", EXP["A"]["dw"] == [hex(v["vt"] + 0xc)] and u32(v["vt"] + 0xc) == EXP["A"]["start"],
      "A/B 的唯一 dword 引用＝自家虚表 slot3 槽位（" + hex(v["vt"] + 0xc) + "）＝vt 活域成员·非死码")
check("A.vttail", rb(v["vt"] + 16, 8).hex() == v["after_hex"], "表尾字节零漂移")
v = VT["B"]
slots = [u32(v["vt"] + 4 * i) for i in range(4)]
col = u32(v["vt"] - 4)
td = u32(col + 12)
emit("  VT_B " + hex(v["vt"]) + "（COL " + hex(col) + " sig " + str(u32(col)) + "→TD " + hex(td) + "→名串机读）＝槽 {" + "／".join("slot" + str(i) + " " + hex(s) for i, s in enumerate(slots)) + "}＝表尾 +0x10 起 " + rb(v["vt"] + 16, 8).hex() + "（非代码 dword·串字节）")
check("B.vt", slots == v["slots"] and col == v["col"] and u32(col) == v["col_sig"] and td == v["td"],
      "槽表/COL/TD 逐项机器对拍（slot3＝" + hex(slots[3]) + "＝本刀 A/B 入口）")
check("B.vtname", (cstr(td + 8, 96) + bytes([0])).hex() == v["name_hex"],
      "RTTI 名串机读（TD+8）＝" + cstr(td + 8, 96).decode("latin1") + "〔存串机读原样·R214 HASHKEY_STRING 读法 join·截短成因未核〕")
check("B.vtslot3", EXP["B"]["dw"] == [hex(v["vt"] + 0xc)] and u32(v["vt"] + 0xc) == EXP["B"]["start"],
      "A/B 的唯一 dword 引用＝自家虚表 slot3 槽位（" + hex(v["vt"] + 0xc) + "）＝vt 活域成员·非死码")
check("B.vttail", rb(v["vt"] + 16, 8).hex() == v["after_hex"], "表尾字节零漂移")
check("R2.seedjoin", VT["A"]["vt"] == 0x6fa56f98 and VT["B"]["vt"] == 0x6fa575ac, "种子 vtable 0x6fa56f98／0x6fa575ac＝R214 带对象类定谳既钉 join")
check("R2.slot2join", VT["A"]["slots"][2] == 0x6f6eb4b0 and VT["B"]["slots"][2] == 0x6f6eb4e0, "slot2＝R214 deleting-dtor 对 4b0/4e0〔dw join 0x6fa56fa0／0x6fa575b4〕零漂移")

emit("")
emit("[R3] head 检验勘正＝R215 R3.head 设计缺陷机器证明（历史节原文不回改·本节正引）")
emit("  原检验逐字复刻＝线性走查至 stop＝含尾 int3 的界（0x9a8／0x9e8）·遇 int3 判负＝窗 [entry-0x1b,entry+6) 候选零命中（A 侧＝R215 原 0x20 窗·B 侧同逻辑）·且自真入口 0x970／0x9b0 起跑亦判负＝**任何候选必在尾 int3 处失败＝空转结论**＝『0x20 窗逐偏移线性对齐零命中＝内嵌数据带形』读法不成立")
e = EXP["A"]
old = [c for c in range(e["start"] - 0x1b, e["start"] + 6) if head_check(c, e["pad_end"])]
check("A.oldvacuous", old == [] and not head_check(e["start"], e["pad_end"]),
      "旧检验：窗候选 " + str(len(old)) + "·自入口起跑判真 " + str(head_check(e["start"], e["pad_end"])) + "＝空转（界含尾 int3）")
new = [c for c in range(e["start"] - 0x1b, e["start"] + 6) if head_check(c, e["iend"])]
check("A.newhits", new == NEW_HITS["A"] and min(new) == e["start"] and all(c >= e["start"] for c in new),
      "修正检验（码尾界）：候选 " + hl(new) + "＝全 ≥ 入口·最小值＝入口·[entry-0x1b,entry) 零候选")
e = EXP["B"]
old = [c for c in range(e["start"] - 0x1b, e["start"] + 6) if head_check(c, e["pad_end"])]
check("B.oldvacuous", old == [] and not head_check(e["start"], e["pad_end"]),
      "旧检验：窗候选 " + str(len(old)) + "·自入口起跑判真 " + str(head_check(e["start"], e["pad_end"])) + "＝空转（界含尾 int3）")
new = [c for c in range(e["start"] - 0x1b, e["start"] + 6) if head_check(c, e["iend"])]
check("B.newhits", new == NEW_HITS["B"] and min(new) == e["start"] and all(c >= e["start"] for c in new),
      "修正检验（码尾界）：候选 " + hl(new) + "＝全 ≥ 入口·最小值＝入口·[entry-0x1b,entry) 零候选")
check("R3.prologue_blindspot", not any(rb(A_ENTRY, 5).startswith(p) for p in PROLOGUES),
      "结构成因二＝recon15 PROLOGUES 八形表对真入口零匹配（56 6a 01 8b f1 不在表＝宽窗回扫结构性盲区）")
ff = FFF["A"]
ins = next(md.disasm(rb(ff["ins"], 7), ff["ins"]))
check("A.fff", rb(ff["imm"], 4).hex() == ff["imm_hex"] == "ffffffff" and ins.bytes.hex() == ff["ins_hex"] and ins.mnemonic + " " + ins.op_str == "mov " + ff["op"],
      "站前四字节 ff ff ff ff＝c7 46 24 ff ff ff ff（mov [esi+0x24],-1）的 imm32 @" + hex(ff["imm"]) + "＝指令立即数·非数据带")
ff = FFF["B"]
ins = next(md.disasm(rb(ff["ins"], 7), ff["ins"]))
check("B.fff", rb(ff["imm"], 4).hex() == ff["imm_hex"] == "ffffffff" and ins.bytes.hex() == ff["ins_hex"] and ins.mnemonic + " " + ins.op_str == "mov " + ff["op"],
      "站前四字节 ff ff ff ff＝c7 46 24 ff ff ff ff（mov [esi+0x24],-1）的 imm32 @" + hex(ff["imm"]) + "＝指令立即数·非数据带")
emit("  结论＝『ff ff ff ff 数据带』定性反转＝0x6f6ed987／0x6f6ed9c7 四字节是 mov [esi+0x24],-1 的 imm32；『碎片头缺失／内嵌数据带／大函数族』三读法均不成立＝0x6f6ed 四站宿主＝两件 55B 整函（lesson 138 段登记形本案销案＝无大函数）")

emit("")
emit("[R4] 非标序言族普查（.text）＝56 6a 01 8b f1／56 6a 00 8b f1＝『55 8b ec 回扫零命中＝无前界序言』读法的结构性假阴性源")
tot = {}
for pat in NONSTD:
    hits = []
    for name, va0, vsize, roff, rsize in secs:
        if name != ".text":
            continue
        blob = data[roff:roff + rsize]
        i = blob.find(pat)
        while i >= 0:
            hits.append((va0 + i, i > 0 and blob[i - 1] == 0xCC))
            i = blob.find(pat, i + 1)
    tot[pat.hex()] = (len(hits), sum(1 for _, p in hits if p), A_ENTRY in [h[0] for h in hits], B_ENTRY in [h[0] for h in hits])
for k in ("566a018bf1", "566a008bf1"):
    check("R4.census." + k, tot[k] == NONSTD_CENSUS[k], "序列 " + k + "＝.text 内 " + str(tot[k][0]) + " 处·cc 前界 " + str(tot[k][1]) + "·A/B 入口在列 " + str(tot[k][2]) + "/" + str(tot[k][3]))
emit("  56 6a 01 8b f1（push esi; push 1; mov esi,ecx）＝恰 209 处·cc 前界 175（A/B 入口在列）；56 6a 00 8b f1＝67 处·cc 前界 22＝thiscall 单栈参无形帧序言族＝prologue 回扫盲区（全谱逐项归容沿留·按需域窗）")

emit("")
emit("[R5] 0x6f6ed 域窗函数地图 [0x6f6ed8b0,0x6f6eda30)＝cc 界分块×" + str(len(WIN_BLOCKS)) + " 全线性解码成立＝零数据带（数据区走查结论）")
blk = blocks(0x6f6ed8b0, 0x6f6eda30)
check("R5.blocks", blk == WIN_BLOCKS,
      "块表＝" + "｜".join(hex(a) + " " + str(b - a) + "B/" + str(c) + " " + l for (a, b, c, l, d) in blk))
emit("  块表＝6f6ed8b0 120B/45 ret 4｜6f6ed930 61B/27 ret 4｜6f6ed970 55B/13 ret｜6f6ed9b0 55B/13 ret｜6f6ed9f0 36B/12 ret｜6f6eda20 9B/4 jmp 0x6f6cac30＝全块线性解码恰达块尾（ret／ret 4／jmp）＝窗内零数据带；邻体四件 own-body SEQ 全转录（own-body 零在档新登记）")
emit("  邻体语义（机器读数）＝FUN_6f6ed8b0＝SEH 节点删除助手（scope 0x6f9315a8〔push 站 0x6f6ed8b5〕·cookie 0x6fb6a774·后继游标取自 (arg?[this]+arg:this+4)+4·[node+0x18] 非零→call 0x6f197ab0〔R208 增补七十四 §C 像素缓冲释放器 join〕→call 0x6f6ea640〔TexImageHash 节点析构形·本刀 R6〕→Storm!free(node·tag .?AUTexImageHash@@@0x6fbb33dc·−2·0)→返后继游标（≤0 钳 0）·ret 4）／FUN_6f6ed930＝同构无 SEH 形（call 0x6f6ea6d0〔WEUWarningHash 节点析构形〕·tag .?AUWEUWarningHash@@@0x6fbb33f8）／FUN_6f6ed9f0＝静态带 [0x6fbed40c,0x6fbed444) 步长 4 清理环（非零槽→call 0x6f04f1a0(ecx=槽值)→槽清零）／FUN_6f6eda20＝帧设置尾跳 thunk→0x6f6cac30")
e = EXP["N8B0"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "N8B0", expect=e["count"])
check("N8B0.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]))
check("N8B0.body_sha", f["body_sha"] == e["body_sha"], f["body_sha"][:16] + "…＝整流锚")
c = census_all(e["start"])
check("N8B0.census", c == ([], [], []), "census 三通道全零（E8 0/E9 0/dw 0）＝死码候选〔lesson 135/171 族〕")
e = EXP["N930"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "N930", expect=e["count"])
check("N930.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]))
check("N930.body_sha", f["body_sha"] == e["body_sha"], f["body_sha"][:16] + "…＝整流锚")
c = census_all(e["start"])
check("N930.census", c == ([], [], []), "census 三通道全零（E8 0/E9 0/dw 0）＝死码候选〔lesson 135/171 族〕")
e = EXP["N9F0"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "N9F0", expect=e["count"])
check("N9F0.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]))
check("N9F0.body_sha", f["body_sha"] == e["body_sha"], f["body_sha"][:16] + "…＝整流锚")
c = census_all(e["start"])
check("N9F0.census", c == ([], [], []), "census 三通道全零（E8 0/E9 0/dw 0）＝死码候选〔lesson 135/171 族〕")
e = EXP["NA20"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "NA20", expect=e["count"])
check("NA20.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]))
check("NA20.body_sha", f["body_sha"] == e["body_sha"], f["body_sha"][:16] + "…＝整流锚")
c = census_all(e["start"])
check("NA20.census", c == ([], [], []), "census 三通道全零（E8 0/E9 0/dw 0）＝死码候选〔lesson 135/171 族〕")
check("R5.thunk_target", CALLS["NA20"] == [0x6f6cac30], "FUN_6f6eda20 尾跳靶＝0x6f6cac30")
check("R5.hostjoin", host_of(0x6f6ed951) == (0x6f6ed930, 0x6f6ed96d, 27, "ret_cc3") and host_of(0x6f6ed8ff) == (0x6f6ed8b0, 0x6f6ed928, 45, "ret_cc8"),
      "邻体＝a6d0／a640 的 E8 站宿主（0x6f6ed951／0x6f6ed8ff）归容零漂移")

emit("")
emit("[R6] stub 远亲 callee 族 own-body＝四址既档引用（R182／R185／R186／E-0134 EV21）＋SEQ 全元组与 body sha 补录·0x6f6ea640 新钉＋孪生 0x6f6ea6d0＝R215 沿留②闭合")
emit("  FUN_6f6eaa80 [0x6f6eaa80,0x6f6eaa87) 7B/2＝mov [ecx],VT_A(0x6fa56cb8); ret＝R182 增补四十八 §B 既钉（同形四编译实例）＋R184 增补五十 §C（E9 恰 2＝0x6f931423／0x6f9325f3＝EH 展开析构语境）＝引用即闭·本刀 SEQ/sha 补录")
emit("  FUN_6f6ea460 [0x6f6ea460,0x6f6ea477) 23B/9＝[+8] 数组释放体（tag .PAVCUndoable@@@0x6fbb348c·Storm!403 0x6f1205ce）＝R185 增补五十一 §B 既钉（E9 恰 2＝0x6f93142e／0x6f931456＝EH 尾跳靶双片）＝引用即闭·本刀 SEQ/sha 补录")
emit("  FUN_6f6ead70 [0x6f6ead70,0x6f6ead75) 5B/1＝jmp 0x6f6ea070 thunk＝R186 增补五十二 §F 既钉（E9 恰 2＝0x6f9312e9／0x6f9313f9＝EH funclet 桩）＝引用即闭·本刀 SEQ/sha 补录＋尾跳靶机器钉")
emit("  FUN_6f0d4ee0 [0x6f0d4ee0,0x6f0d4ef7) 23B/9＝[+8] 数组释放体（tag .?AVCImVector@NTempest@@@0x6fb7dfec）＝E-0134 EV21 摘要 unwind stub 表既列（9 条）·SEQ 全元组本刀补录＝引用即闭")
emit("  **FUN_6f6ea640 [0x6f6ea640,0x6f6ea6c5) 133B/49＝新钉**＝TexImageHash 节点析构形〔caller join：FUN_6f6ed8b0 free tag .?AUTexImageHash@@＋VT_A slot0〕（[+0x14] 指针非零→Storm!free(ptr·tag＝Storm 源文件路径标签 stpl.h@0x6f9518fc·0xac8·0)〔R213 free 形 −2 位在此为 0xac8＝行号形候选·Storm 侧语义沿留〕→[+0xc/+0x10] 节点对摘挂→[+4/+8] 节点对摘挂→pop esi/裸 ret）＝**FUN_6f6ea6d0 孪生 133B/49＝逐字节恒等双副本（diff 恰 [24, 25]＝call rel32 站址位移）**＝WEUWarningHash 节点析构形〔caller join：FUN_6f6ed930 free tag .?AUWEUWarningHash@@＋VT_B slot0〕")
e = EXP["AA80"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "AA80", expect=e["count"])
check("AA80.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:12])
c = census_all(e["start"])
check("AA80.census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]),
      "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + ("" if len(c[1]) > 8 else " " + hl(c[1])) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
e = EXP["A460"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "A460", expect=e["count"])
check("A460.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:12])
c = census_all(e["start"])
check("A460.census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]),
      "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + ("" if len(c[1]) > 8 else " " + hl(c[1])) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
e = EXP["A640"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "A640", expect=e["count"])
check("A640.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:12])
c = census_all(e["start"])
check("A640.census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]),
      "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + ("" if len(c[1]) > 8 else " " + hl(c[1])) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
e = EXP["AD70"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "AD70", expect=e["count"])
check("AD70.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:12])
c = census_all(e["start"])
check("AD70.census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]),
      "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + ("" if len(c[1]) > 8 else " " + hl(c[1])) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
e = EXP["D4EE0"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "D4EE0", expect=e["count"])
check("D4EE0.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:12])
c = census_all(e["start"])
check("D4EE0.census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]),
      "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + ("" if len(c[1]) > 8 else " " + hl(c[1])) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
e = EXP["A6D0"]
f = body_facts(e["start"])
dis_dump(e["start"], e["iend"], "A6D0", expect=e["count"])
check("A6D0.extent", (f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"], f["body_sha"]) == (e["start"], e["iend"], e["size"], e["count"], e["kind"], e["pre_cc"], e["body_sha"]),
      "[" + hex(f["start"]) + "," + hex(f["iend"]) + ") " + str(f["size"]) + "B/" + str(f["count"]) + "·" + f["kind"] + "·前界 int3×" + str(f["pre_cc"]) + "·sha " + f["body_sha"][:12])
c = census_all(e["start"])
check("A6D0.census", ([hex(x) for x in c[0]], [hex(x) for x in c[1]], [hex(x) for x in c[2]]) == (e["e8"], e["e9"], e["dw"]),
      "E8 " + str(len(c[0])) + " " + hl(c[0]) + "｜E9 " + str(len(c[1])) + ("" if len(c[1]) > 8 else " " + hl(c[1])) + "｜dw " + str(len(c[2])) + " " + hl(c[2]))
n6 = min(EXP["A640"]["size"], EXP["A6D0"]["size"])
x6, y6 = rb(0x6f6ea640, n6), rb(0x6f6ea6d0, n6)
d6 = [i for i in range(n6) if x6[i] != y6[i]]
check("R6.twin640", EXP["A640"]["size"] == EXP["A6D0"]["size"] and d6 == TWIN640_DIFF,
      "640/6d0 孪生＝逐字节 diff 恰 " + str(d6) + "＝call Storm!free rel32 站址位移差（链接器未合并同体副本形）")
bad_hosts = [(s, host_of(int(s, 16))) for s, h in HOSTS.items() if host_of(int(s, 16)) != h]
check("R6.hosts", not bad_hosts and len(HOSTS) == 7, "caller 站 containment 表 7 站逐站机器对拍全符（extent 区间包含核验）")
emit("  caller containment 表＝" + "；".join(s + "∈[" + hex(h[0]) + "," + hex(h[1]) + ") " + str(h[1] - h[0]) + "B/" + str(h[2]) + " " + h[3] for s, h in HOSTS.items()))
for tag in ("A640", "A6D0"):
    got = []
    for s in [int(x, 16) for x in EXP[tag]["e9"]]:
        si = stub_info(s)
        got.append((s, si["form"], si.get("entry"), si.get("entry_len", 0), si.get("entry_hex", ""), [hex(x) for x in si.get("scope_dw", [])], si.get("handler_after", "")))
        emit("  E9 站 " + hex(s) + "＝" + si["form"] + " " + (hex(si["entry"]) if si.get("entry") is not None else "-") + " 字节 " + si.get("entry_hex", "")
              + "·scope dw " + hl(si.get("scope_dw", [])) + "·后随 handler 头 " + si.get("handler_after", ""))
    check(tag + ".stubs", got == STUBS[tag], "E9 站 stub 表项形逐站机器对拍（" + str(len(got)) + " 站）")
ct = census_all(0x6f6eae50)
check("R6.thunk_eae50", (len(ct[0]), len(ct[1]), [hex(x) for x in ct[2]]) == THUNK_EAE50,
      "0x6f6eae50 孤儿 thunk 自身 census＝E8 0/E9 0/dw 0（全通道零引用）")
ok_scope = True
det_scope = []
for sc, (dwl, h0, h1) in SCOPE_PUSH.items():
    c = census_all(int(sc, 16))
    h = host_of(int(dwl[0], 16))
    if [hex(x) for x in c[2]] != dwl or h is None or h[0] != h0 or h[1] != h1:
        ok_scope = False
    det_scope.append(sc + "←push 站 " + "／".join(dwl) + "∈[" + hex(h0) + "," + hex(h1) + ")")
check("R6.scopes", ok_scope, "两个 arg 帧形 stub 的 handler funclet 归属＝SEH scope push 站宿主归容：" + "；".join(det_scope))
s_ok = True
s_det = []
for k, want in STR_HEX.items():
    got = cstr(int(k, 16), 120)
    if (got + bytes([0])).hex() != want:
        s_ok = False
    s_det.append(k + " len " + str(len(got)))
check("R6.strings", s_ok, "标签/RTTI 名串逐址机读对拍（" + str(len(STR_HEX)) + " 串·含 NUL 字节 hex 钉）＝" + "；".join(s_det))
check("R6.e0134", all(hex(x) in EXP["D4EE0"]["e9"] for x in E0134_SITES) and len(EXP["D4EE0"]["e9"]) == 26,
      "E-0134 EV21 四站 " + hl(E0134_SITES) + " ⊂ E9 站表（恰 26）")
check("R6.dwop", all(rb(int(s, 16) - 1, 1).hex() == op for s, op in DW_OP.items()) and len(DW_OP) == 2, "dw 恰 2＝push imm32 注册站（前字节 68）＝" + "／".join(DW_OP))
check("R6.ad70_target", CALLS["AD70"] == [0x6f6ea070], "FUN_6f6ead70 尾跳靶＝0x6f6ea070（R186 FUN_6f6ea070 容器拆卸原语 join）")
check("R6.a640_calls", CALLS["A640"][0] == 0x6f1205ce and CALLS["A6D0"][0] == 0x6f1205ce and CALL_SITES["A640"][0] == 0x6f6ea657 and CALL_SITES["A6D0"][0] == 0x6f6ea6e7,
      "a640/a6d0 的 Storm!free 站＝0x6f6ea657／0x6f6ea6e7（e0053 事实⑧ 0f1205ce join）")

emit("")
emit("[I] 查库定谳与勘正汇总（机器读数为准·历史节原文不回改·本节正引）")
emit("  ① 0x6f6ed 四站宿主＝FUN_6f6ed970／FUN_6f6ed9b0 两件 55B 整函（非标序言 56 6a 01 8b f1·cc 前界）＝R213 §E.6／R214 §F.1／R215 §D.1 的『未定谳两站／大函数族形／碎片头缺失·内嵌数据带』三读法勘正＝R215 沿留①『碎片 head 判别』闭合；A/B＝两带虚表 slot3（+0xc）成员＝vt 活域")
emit("  ② R215 R3.head 检验＝界含尾 int3＝任何候选必判负（自真入口起跑亦 False）＝空转结论＝本刀 R3 机器证明；修正检验入口唯一")
emit("  ③ 域窗 [0x6f6ed8b0,0x6f6eda30) 六块全为 cc 界整函＝零数据带；邻体四件 own-body 新登记＝三通道零引用死码候选")
emit("  ④ stub 远亲 callee 族＝四址既档引用即闭（a80→R182／a460→R185／ad70→R186／d4ee0→E-0134 EV21）＋SEQ/sha 补录；a640 新钉＋孪生 a6d0＝TexImageHash／WEUWarningHash 节点析构形恒等双副本＝R215 沿留②闭合")

emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R215 增补八十一（尾段 twin 对 51B/11×2＝本刀本体后缀·stub 表 15 项含 0x6f931480／0x6f9314b0 零漂移）＋R214 增补八十（种子 vtable 0x6fa56f98／0x6fa575ac·deleting-dtor 对 4b0/4e0·实例析构体 760/7f0）＋R213 增补七十九（T2/T3 桶阵拆除核）＋R211 增补七十七（D1/D2 摘挂核）＋R208（0x6f197ab0 像素缓冲释放器）＋R182／R184／R185／R186＋E-0134 EV21 摘要＝零重证")
emit("  沿留移交（第 217 轮起·按需域窗）＝①两带虚表 slot0/slot1 own-body（0x6f6ef870 [0x6f6ef870,0x6f6ef8d1) 97B/32／0x6f6ef900·0x6f6ef8e0 [0x6f6ef8e0,0x6f6ef900) 32B/11／0x6f6ef9e0·extent 本刀 containment 表已钉·SEQ 零在档）②a640/a6d0 caller 宿主 own-body（FUN_6f6eadc0 83B/29／FUN_6f6eb6d0 108B/37／FUN_6f6eb7b0 43B/18·extent 已钉·SEQ 零在档）③A/B 业务名定谳（实例清理形·Clear/RemoveAll 候选·需 slot3 调用站语义·运行期面归他机）④非标序言族 56 6a nn 8b f1 全谱逐项归容（cc 前界 175+22 项·本刀仅普查计数）⑤死码候选族运行期判别（FUN_6f6ed8b0／6f6ed930／6f6ed9f0／6f6eda20 新增四件＋FUN_6f6ea880/6f6eb410/440/ecb80/90＋ecb40/60·归他机·承原样）⑥orch push 站宿主（0x6f017aea/0x6f017b1a·0x6f01 域·承原样）＋0x6f0d4ee0 的 push imm32 注册站宿主（0x6f017ab0／0x6f94c610·同域）⑦带域生命周期精化余项（TSHashTable 桶阵字段 [+0x14] 全形·按需）＝承原样＝R215 沿留③④⑤＋R214 沿留②③＋R213 沿留③⑥＋R212 沿留②③④＋R211 沿留④＋R209 沿留⑤＋R208 沿留④⑤⑥＋R202 沿留②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R215 沿留①②就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R216 节「R215 沿留①②就此闭合」句核落库＝提交后收班")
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
