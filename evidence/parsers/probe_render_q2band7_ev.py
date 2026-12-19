# -*- coding: utf-8 -*-
# R239 探针（RENDER-Q2BAND-EV4·probe_render_q2band7_ev.py）：R238 沿留移交三件
# ＝E1 SEH 群 13 体逐体语义字段全表（回调靶/计数/槽三元组/init10/seh 入口）＋掩组 7 sha 复钉
#     ＋掩组勘正＝七 sha 组中 123B flag=1 三体同构被拆三形＝滑窗掩码伪差（init10 imm k 窗泄漏）
#     ＝语义亚形实 5（115B-c2｜115B-c1｜123B-c1｜123B-c4｜123B-c8）
# ＝E2 十回调三通道普查（E8 全零·E9 恰 6f7a7590 一站·dw 三站类）＋13/13 init 孪生双向对拍
#     （mov ecx,slot3→call 0x6f157040＋2×call 0x6f771ab4 逐字段全中＋push SEH 体→call 0x6f77121f
#     atexit）＋e0341 既档 join（0x6f018e60/0x6f018f20 PDB 名承档）
# ＝E3 hit_cc 两体尾判定（0x6f144440/0x6f144e00）＝真界闭合 ret＋E9 尾出 0x6f158440（LeaveCS R238
#     既档）＋jmax 充大伪影机证（E9 外跳靶计入 jmax→ret 判非真尾→线性续走撞 cc 墙）＋修正 walk
#     （jmax 摒 jmp）ret_cc11 同界＝勘正候选（hit_cc→ret_cc11）
# ＝E4 0x6f7947a0/0x6f7bc360 深层＝67B/27 ret_cc13 孪生（hex 流逐字节恒等·delta 0x27bc0·相对渲染
#     行恰 5）＋三通道普查（E8 恰 1＝各自回调宿主·E9/DW 全零＝私有助写）＋挂起释放链冲刷原语
#     27 条 SEQ 全钉
# ＝零桥 capstone＋PE 直读；PIN=gen_probe7.py 自 recon 机械注入（零手抄）；--write 双跑＋--check
#   同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2band7-ev.txt")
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


TVA = None
TBLOB = b""
for nm, sva, vs, ro, rs in secs:
    if nm == ".text":
        TVA = sva
        TBLOB = data[ro:ro + min(vs, rs)]

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000, jmax_skip_jmp=False):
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
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax, rets
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax, rets
                va = nxt
                continue
            rets.append(ins.address)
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


def mask_shape(bd):
    raw = bytearray(rb(bd["start"], bd["size"]))
    for a, h, m, o in bd["seq"]:
        off = a - bd["start"]
        bs = bytes.fromhex(h)
        if len(bs) == 5 and m in ("call", "jmp"):
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6f000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return bytes(raw)


def emit(s):
    sys.stdout.write(s + NL)


def dword_sites(target):
    needle = struct.pack("<I", target)
    out = []
    j = TBLOB.find(needle)
    while j >= 0:
        out.append(TVA + j)
        j = TBLOB.find(needle, j + 1)
    return out


def e8_sites(target):
    out = []
    n = len(TBLOB)
    i = TBLOB.find(b"\xe8")
    while i >= 0 and i < n - 5:
        rel = struct.unpack_from("<i", TBLOB, i + 1)[0]
        if TVA + i + 5 + rel == target:
            out.append(TVA + i)
        i = TBLOB.find(b"\xe8", i + 1)
    return out


def e9_sites(target):
    out = []
    n = len(TBLOB)
    i = TBLOB.find(b"\xe9")
    while i >= 0 and i < n - 5:
        rel = struct.unpack_from("<i", TBLOB, i + 1)[0]
        if TVA + i + 5 + rel == target:
            out.append(TVA + i)
        i = TBLOB.find(b"\xe9", i + 1)
    return out


def parse_imm(o):
    try:
        return int(o, 16) if o.startswith("0x") else int(o)
    except ValueError:
        return None


def extract_seh_fields(seq):
    pushes = [o for a, h, m, o in seq if m == "push"]
    i_seh = next(i for i, o in enumerate(pushes)
                 if o.startswith("0x") and 0x6f930000 <= int(o, 16) < 0x6f945000)
    f = {"seh_entry": int(pushes[i_seh], 16)}
    ok_reg = pushes[i_seh + 1] == "eax"
    j = i_seh + 1
    while pushes[j] in ("eax", "ecx", "ebx", "edx", "ebp", "esi", "edi", "esp"):
        j += 1
    ok_reg = ok_reg and (j - i_seh) in (3, 4)
    f["reg_pair_ok"] = ok_reg
    f["cb"] = int(pushes[j], 16)
    f["count"] = parse_imm(pushes[j + 1])
    f["elemsz1"] = parse_imm(pushes[j + 2])
    f["slot1"] = int(pushes[j + 3], 16)
    f["dtor2"] = int(pushes[j + 4], 16)
    f["flag2"] = parse_imm(pushes[j + 5])
    f["elemsz2"] = parse_imm(pushes[j + 6])
    f["slot2"] = int(pushes[j + 7], 16)
    f["init10"] = None
    f["slot3"] = None
    f["fin_dtor"] = None
    f["state_flags"] = []
    for a, h, m, o in seq:
        if m == "mov" and o.startswith("dword ptr [ebp - 0x10], "):
            f["init10"] = parse_imm(o.split(", ")[1])
        if m == "mov" and o.startswith("ecx, 0x") and "ptr" not in o and f["slot3"] is None:
            f["slot3"] = parse_imm(o.split(", ")[1])
        if m == "call" and o.startswith("0x") and int(o, 16) == 0x6f1571e0:
            f["fin_dtor"] = int(o, 16)
        if m == "mov" and (o.startswith("dword ptr [ebp - 4], ") or o.startswith("byte ptr [ebp - 4], ")):
            f["state_flags"].append(parse_imm(o.split(", ")[1]))
    return f


def find_body(site, back=400):
    for b in range(3, back):
        if rb(site - b, 3) == bytes.fromhex("558bec"):
            return site - b
    return None


def decode_window(st, limit):
    res = []
    va = st
    while va < limit:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            break
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            break
        res.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    return res


def parse_twin(site, seh_start):
    st = find_body(site)
    if st is None:
        return None
    ins = decode_window(st, site + 96)
    g = {"body": st, "slot3": None, "init157040": False, "calls": [],
         "atexit_push": None, "atexit_call": None}
    for i, (a, h, m, o) in enumerate(ins):
        if m == "mov" and o.startswith("ecx, 0x") and "ptr" not in o and g["slot3"] is None:
            g["slot3"] = parse_imm(o.split(", ")[1])
        if m == "call" and o == hx(0x6f157040):
            g["init157040"] = True
        if m == "call" and o == hx(0x6f771ab4):
            back = ins[max(0, i - 12):i]
            pushes = [oo for aa, hh, mm, oo in back if mm == "push"]
            if len(pushes) >= 5:
                dtor, ctor, count, elemsz, slot = (pushes[-5], pushes[-4], pushes[-3],
                                                   pushes[-2], pushes[-1])
                g["calls"].append((parse_imm(dtor), parse_imm(ctor), parse_imm(count),
                                   parse_imm(elemsz), parse_imm(slot)))
        if m == "push" and o == hx(seh_start):
            g["atexit_push"] = a
            for aa, hh, mm, oo in ins[i + 1:i + 4]:
                if mm == "call":
                    g["atexit_call"] = parse_imm(oo)
                    break
    return g


def imm_mask_union(imm32, off):
    # mask window union on the 7B mov dword ptr [ebp-0x10], imm32 at body offset off
    b0 = imm32 & 0xFF
    b1 = (imm32 >> 8) & 0xFF
    b2 = (imm32 >> 16) & 0xFF
    thr = 0x6f000000
    cov = set()
    w0 = 0xC7 | (0x45 << 8) | (0xF0 << 16) | (b0 << 24)
    w1 = 0x45 | (0xF0 << 8) | (b0 << 16) | (b1 << 24)
    w2 = 0xF0 | (b0 << 8) | (b1 << 16) | (b2 << 24)
    w3 = imm32
    for k, w in ((0, w0), (1, w1), (2, w2), (3, w3)):
        if w >= thr:
            for p in range(off + k, off + k + 4):
                cov.add(p)
    return cov


PIN = {'seh13': [{'start': 1872024512, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '73cfcad95261c34d258c81e40eefb5969d9510a4eab27fe4918f1a11abfa0a1b', 'seh_entry': 1871925838, 'cb': 1870190560, 'count_n': 2, 'slot1': 1874781840, 'slot2': 1874781816, 'slot3': 1874781784, 'init10': None, 'msha8': 'dfa7a10e', 'twin_site': 1862370376, 'twin_body': 1862370272, 'twin_ctor': 1870190176}, {'start': 1872024640, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '777093645f5b042b53188b1f7ee4cc610599800ee658052bbd97efd14fec951b', 'seh_entry': 1871938734, 'cb': 1870190560, 'count_n': 2, 'slot1': 1874781840, 'slot2': 1874781816, 'slot3': 1874781784, 'init10': None, 'msha8': 'dfa7a10e', 'twin_site': 1862370520, 'twin_body': 1862370416, 'twin_ctor': 1870190176}, {'start': 1872024768, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '38bb6e9468927fca68670cc3c35a602265180dc0927b2c2a453eaa65579021d0', 'seh_entry': 1871938798, 'cb': 1870296592, 'count_n': 1, 'slot1': 1874786440, 'slot2': 1874786428, 'slot3': 1874786396, 'init10': None, 'msha8': 'ae0b97c7', 'twin_site': 1862370664, 'twin_body': 1862370560, 'twin_ctor': 1870288112}, {'start': 1872024896, 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '9f5d5f3ba4b844c79193717400bbb6bd6df8b1b815ad01dea8d51f024235708d', 'seh_entry': 1871938862, 'cb': 1870296272, 'count_n': 1, 'slot1': 1874786384, 'slot2': 1874786372, 'slot3': 1874786340, 'init10': 1874786340, 'msha8': '56e1251c', 'twin_site': 1862370816, 'twin_body': 1862370704, 'twin_ctor': 1870287952}, {'start': 1872025024, 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '1165c8cd1f91d8198172f95fcd3effbc6ffa19ae1fbb1ba9d53f06d41a978222', 'seh_entry': 1871938926, 'cb': 1870296464, 'count_n': 4, 'slot1': 1874786540, 'slot2': 1874786492, 'slot3': 1874786460, 'init10': 1874786460, 'msha8': '8c0b2758', 'twin_site': 1862370976, 'twin_body': 1862370864, 'twin_ctor': 1870288048}, {'start': 1872025728, 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '84976d09efc15742bb7f8b446e8524d4fb168830d396a74789048b79dee58b82', 'seh_entry': 1871952590, 'cb': 1870913152, 'count_n': 1, 'slot1': 1874788792, 'slot2': 1874788780, 'slot3': 1874788748, 'init10': 1874788748, 'msha8': '2bad54e7', 'twin_site': 1862372416, 'twin_body': 1862372304, 'twin_ctor': 1870912672}, {'start': 1872025904, 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': 'f4c81fcfa3a7a28eb9ab5e3a494110dfd3a394168f36ea0489fd512701ea8091', 'seh_entry': 1871956302, 'cb': 1870913152, 'count_n': 1, 'slot1': 1874788792, 'slot2': 1874788780, 'slot3': 1874788748, 'init10': 1874788748, 'msha8': '2bad54e7', 'twin_site': 1862372736, 'twin_body': 1862372624, 'twin_ctor': 1870912672}, {'start': 1872026048, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': 'b6ef8dc8a1610e1aeda17486e5b301e60cf6c078f78e31328fef557b06a0174e', 'seh_entry': 1871964238, 'cb': 1871023088, 'count_n': 1, 'slot1': 1874793572, 'slot2': 1874793560, 'slot3': 1874793528, 'init10': None, 'msha8': 'ae0b97c7', 'twin_site': 1862372920, 'twin_body': 1862372816, 'twin_ctor': 1871019616}, {'start': 1872026176, 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': '2d92f4fb25575ef236e2aadaabd0b023596c8f75b07963d18708df2e0cb23a5b', 'seh_entry': 1871964302, 'cb': 1871023280, 'count_n': 8, 'slot1': 1874793716, 'slot2': 1874793620, 'slot3': 1874793588, 'init10': 1874793588, 'msha8': 'f46ef029', 'twin_site': 1862373072, 'twin_body': 1862372960, 'twin_ctor': 1871019712}, {'start': 1872026320, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': '8bebc9dfd25a7d7ad2eadaee5fc0447565370578b0cfc472241b71cecc23153a', 'seh_entry': 1871969614, 'cb': 1871106016, 'count_n': 1, 'slot1': 1874794040, 'slot2': 1874794028, 'slot3': 1874793996, 'init10': None, 'msha8': 'ae0b97c7', 'twin_site': 1862373256, 'twin_body': 1862373152, 'twin_ctor': 1871103488}, {'start': 1872026448, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': 'd1901dc19a07cade54634b0acd2907f9c406e6ef372b988dc6692e17ff6f3ce8', 'seh_entry': 1871969678, 'cb': 1871106080, 'count_n': 1, 'slot1': 1874793984, 'slot2': 1874793972, 'slot3': 1874793940, 'init10': None, 'msha8': 'ae0b97c7', 'twin_site': 1862373400, 'twin_body': 1862373296, 'twin_ctor': 1871103520}, {'start': 1872026592, 'size': 123, 'count': 34, 'kind': 'ret_cc5', 'sha': 'a6d80dcff15bafe9dc1301c7219da4b51987f6adb1d42a79009b749c3a96508b', 'seh_entry': 1871969742, 'cb': 1871023280, 'count_n': 1, 'slot1': 1874793872, 'slot2': 1874793860, 'slot3': 1874793828, 'init10': 1874793828, 'msha8': 'ce13f84c', 'twin_site': 1862373616, 'twin_body': 1862373504, 'twin_ctor': 1871019712}, {'start': 1872026800, 'size': 115, 'count': 32, 'kind': 'ret_cc13', 'sha': 'de130b67cb82ff1bdcc9f453bf48019ae083bc3c40ebb3e58af60423f90beacf', 'seh_entry': 1871971502, 'cb': 1871153584, 'count_n': 1, 'slot1': 1874794132, 'slot2': 1874794120, 'slot3': 1874794088, 'init10': None, 'msha8': 'ae0b97c7', 'twin_site': 1862373848, 'twin_body': 1862373744, 'twin_ctor': 1871152912}], 'r238_groups': {'dfa7a10e': [1872024512, 1872024640], 'ae0b97c7': [1872024768, 1872026048, 1872026320, 1872026448, 1872026800], '56e1251c': [1872024896], '8c0b2758': [1872025024], '2bad54e7': [1872025728, 1872025904], 'f46ef029': [1872026176], 'ce13f84c': [1872026592]}, 'sem5': {'115B-c2': [1872024512, 1872024640], '115B-c1': [1872024768, 1872026048, 1872026320, 1872026448, 1872026800], '123B-c1': [1872024896, 1872025728, 1872025904, 1872026592], '123B-c4': [1872025024], '123B-c8': [1872026176]}, 'artifact_diffs': {(1872024896, 1872025728): [35], (1872024896, 1872026592): [36], (1872025728, 1872026592): [35, 36]}, 'cbs': [{'cb': 1870190560, 'e9': [], 'dw': [1862370348, 1862370492, 1870190045, 1870190378, 1872024547, 1872024675], 'seh_sites': [1872024547, 1872024675], 'init_sites': [1862370348, 1862370492], 'domain_sites': [1870190045, 1870190378]}, {'cb': 1870296272, 'e9': [], 'dw': [1862370788, 1870286429, 1870286915, 1870293898, 1870294411, 1872024939], 'seh_sites': [1872024939], 'init_sites': [1862370788], 'domain_sites': [1870286429, 1870286915, 1870293898, 1870294411]}, {'cb': 1870296464, 'e9': [1871939107], 'dw': [1862370948, 1870286557, 1870287059, 1870294026, 1870294539, 1872025067], 'seh_sites': [1872025067], 'init_sites': [1862370948], 'domain_sites': [1870286557, 1870287059, 1870294026, 1870294539]}, {'cb': 1870296592, 'e9': [], 'dw': [1862370636, 1870286685, 1870294154, 1872024803], 'seh_sites': [1872024803], 'init_sites': [1862370636], 'domain_sites': [1870286685, 1870294154]}, {'cb': 1870913152, 'e9': [], 'dw': [1862372388, 1862372708, 1870912461, 1870912595, 1870912842, 1870912971, 1872025771, 1872025947], 'seh_sites': [1872025771, 1872025947], 'init_sites': [1862372388, 1862372708], 'domain_sites': [1870912461, 1870912595, 1870912842, 1870912971]}, {'cb': 1871023088, 'e9': [], 'dw': [1862372892, 1871018637, 1871021466, 1872026083], 'seh_sites': [1872026083], 'init_sites': [1862372892], 'domain_sites': [1871018637, 1871021466]}, {'cb': 1871023280, 'e9': [], 'dw': [1862373044, 1862373588, 1871018765, 1871019011, 1871021594, 1871021819, 1871102717, 1871103011, 1871104339, 1871104890, 1871105163, 1871107435, 1872026219, 1872026635], 'seh_sites': [1872026219, 1872026635], 'init_sites': [1862373044, 1862373588], 'domain_sites': [1871018765, 1871019011, 1871021594, 1871021819, 1871102717, 1871103011, 1871104339, 1871104890, 1871105163, 1871107435]}, {'cb': 1871106016, 'e9': [], 'dw': [1862373228, 1871102589, 1871104762, 1872026355], 'seh_sites': [1872026355], 'init_sites': [1862373228], 'domain_sites': [1871102589, 1871104762]}, {'cb': 1871106080, 'e9': [], 'dw': [1862373372, 1871102845, 1871105018, 1872026483], 'seh_sites': [1872026483], 'init_sites': [1862373372], 'domain_sites': [1871102845, 1871105018]}, {'cb': 1871153584, 'e9': [], 'dw': [1862373820, 1871152781, 1871153354, 1872026835], 'seh_sites': [1872026835], 'init_sites': [1862373820], 'domain_sites': [1871152781, 1871153354]}], 'hitcc': {'A': {'start': 1863599168, 'iend': 1863599365, 'count': 65, 'jmax': 1863681088, 'ret': 1863599364, 'e9_target': 1863681088, 'e9_sites': [1863599258, 1863599357], 'calls': ['0x6f1577e0'], 'cc_wall': 11, 'wall_next': 'c3cccc', 'corrected_kind': 'ret_cc11'}, 'B': {'start': 1863601664, 'iend': 1863601701, 'count': 13, 'jmax': 1863681088, 'ret': 1863601700, 'e9_target': 1863681088, 'e9_sites': [1863601694], 'calls': ['0x6f1577e0', '0x6f1712d0'], 'cc_wall': 11, 'wall_next': '558bec', 'corrected_kind': 'ret_cc11'}}, 'deepA': {'start': 1870219168, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'seq': [(0, '56', 'push', 'esi'), (1, '57', 'push', 'edi'), (2, '8bf9', 'mov', 'edi, ecx'), (4, '8b4708', 'mov', 'eax, dword ptr [edi + 8]'), (7, '85c0', 'test', 'eax, eax'), (9, '7e35', 'jle', '0x6f7947e0'), (11, '8b7004', 'mov', 'esi, dword ptr [eax + 4]'), (14, '85f6', 'test', 'esi, esi'), (16, '74f2', 'je', '0x6f7947a4'), (18, '8b5008', 'mov', 'edx, dword ptr [eax + 8]'), (21, '85d2', 'test', 'edx, edx'), (23, '7f04', 'jg', '0x6f7947bd'), (25, 'f7d2', 'not', 'edx'), (27, 'eb08', 'jmp', '0x6f7947c5'), (29, '8d4804', 'lea', 'ecx, [eax + 4]'), (32, '2b4e04', 'sub', 'ecx, dword ptr [esi + 4]'), (35, '03d1', 'add', 'edx, ecx'), (37, '8932', 'mov', 'dword ptr [edx], esi'), (39, '8b5004', 'mov', 'edx, dword ptr [eax + 4]'), (42, '8b4808', 'mov', 'ecx, dword ptr [eax + 8]'), (45, '894a04', 'mov', 'dword ptr [edx + 4], ecx'), (48, 'c7400400000000', 'mov', 'dword ptr [eax + 4], 0'), (55, 'c7400800000000', 'mov', 'dword ptr [eax + 8], 0'), (62, 'ebc4', 'jmp', '0x6f7947a4'), (64, '5f', 'pop', 'edi'), (65, '5e', 'pop', 'esi'), (66, 'c3', 'ret', '')], 'delta': 162752, 'rel_rows': 5, 'e8': [1870190563]}, 'deepB': {'start': 1870381920, 'size': 67, 'count': 27, 'kind': 'ret_cc13', 'sha': 'a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae', 'e8': [1870296275]}}


def run():
    emit("[S0] 目标＝Game.dll sha256 %s＝动前实跑一致；零桥 capstone＋PE 直读；期望值＝PIN 自 builder gen_probe7 机械注入零手抄；本窗＝R238 沿留移交三件（①SEH 群七亚形逐形语义②hit_cc 两体尾判定③0x6f7947a0/0x6f7bc360 深层·④⑤运行期/他机承原样不派）"
         % hashlib.sha256(data).hexdigest()[:16])

    # ---- E1 SEH 13-body semantic fields ----
    bodies = {}
    msha_groups = {}
    for row in PIN["seh13"]:
        s = row["start"]
        seq, iend, kind, jmax, rets = walk(s)
        b = {"start": s, "size": iend - s, "seq": seq}
        mk = mask_shape(b)
        f = extract_seh_fields(seq)
        bodies[s] = f
        msha_groups.setdefault(hashlib.sha256(mk).hexdigest()[:8], []).append(s)
        chk(iend - s == row["size"] and len(seq) == row["count"] and kind == row["kind"],
            "E1 %s shape" % hx(s))
        chk(hashlib.sha256(rb(s, iend - s)).hexdigest() == row["sha"], "E1 %s sha" % hx(s))
        chk(f["reg_pair_ok"], "E1 %s reg pair" % hx(s))
        chk(f["seh_entry"] == row["seh_entry"], "E1 %s seh_entry" % hx(s))
        chk(f["cb"] == row["cb"], "E1 %s cb" % hx(s))
        chk(f["count"] == row["count_n"] and f["flag2"] == row["count_n"], "E1 %s count pair" % hx(s))
        chk(f["elemsz1"] == 0xC and f["elemsz2"] == 0xC, "E1 %s elemsz" % hx(s))
        chk(f["dtor2"] == 0x6F1571F0, "E1 %s dtor2" % hx(s))
        chk(f["slot1"] == row["slot1"] and f["slot2"] == row["slot2"] and f["slot3"] == row["slot3"],
            "E1 %s slots" % hx(s))
        chk(f["init10"] == row["init10"] and (row["init10"] is None or f["init10"] == f["slot3"]),
            "E1 %s init10" % hx(s))
        chk(f["fin_dtor"] == 0x6F1571E0, "E1 %s fin dtor" % hx(s))
        chk(f["state_flags"] == [1, 0, 0xFFFFFFFF], "E1 %s state flags" % hx(s))
        chk(hashlib.sha256(mk).hexdigest()[:8] == row["msha8"], "E1 %s msha" % hx(s))
    got_groups = {k: sorted(v) for k, v in msha_groups.items()}
    exp_groups = {}
    for row in PIN["seh13"]:
        exp_groups.setdefault(row["msha8"], []).append(row["start"])
    exp_groups = {k: sorted(v) for k, v in exp_groups.items()}
    chk(got_groups == exp_groups, "E1 msha grouping")
    r238 = PIN["r238_groups"]
    chk({k: sorted(v) for k, v in r238.items()} == exp_groups, "E1 R238 七 sha 组复钉")
    # semantic forms = structure x count
    sem = {}
    for s, f in bodies.items():
        key = "%dB-c%d" % (123 if f["init10"] is not None else 115, f["count"])
        sem.setdefault(key, []).append(s)
    sem = {k: sorted(v) for k, v in sem.items()}
    chk(sem == PIN["sem5"], "E1 语义亚形 5")
    chk(len(sem) == 5 and len(msha_groups) == 7, "E1 form counts")
    # artifact: 123B flag=1 triple split = init10 imm mask-window leak
    t540, t880, tbe0 = 0x6F94D540, 0x6F94D880, 0x6F94DBE0
    for st in (t540, t880, tbe0):
        seq, iend, kind, jmax, rets = walk(st)
        b = {"start": st, "size": iend - st, "seq": seq}
        mk = mask_shape(b)
        raw7 = rb(st, iend - st)
        exp_cov = imm_mask_union(bodies[st]["init10"], 35)
        got_cov = set(p for p in range(35, 42) if mk[p] == 0 and raw7[p] != 0)
        chk(exp_cov == got_cov, "E1 art window union %s exp %s got %s" % (hx(st), sorted(exp_cov), sorted(got_cov)))
    diffs = PIN["artifact_diffs"]
    raws = {}
    for st in (t540, t880, tbe0):
        seq, iend, kind, jmax, rets = walk(st)
        raws[st] = mask_shape({"start": st, "size": iend - st, "seq": seq})
    for (x, y), pos in diffs.items():
        d = [p for p in range(len(raws[x])) if raws[x][p] != raws[y][p]]
        chk(d == pos, "E1 art diff %s vs %s got %s" % (hx(x), hx(y), d))
    emit("[PASS] E1.SEH 群 13 体逐体语义字段全表＝逐体机读 {回调靶/计数 flag1==flag2/elemsz 0xc×2/slot 三元组/init10/seh 入口/state 旗 [1,0,0xffffffff]/尾 call 0x6f1571e0}＋逐体 sha＋掩组 sha 复钉＝**R238 七 sha 组精确复现**＋**勘正候选＝七 sha 组中 123B flag=1 三体（540/880+930/be0）结构同构（init10==slot3·计数同 1）被滑窗掩码拆三形＝mov [ebp-0x10],imm32 的 k 窗 straddle 泄漏（imm 字节值决定 c7/45 前导字节存留）＝语义亚形实 5 {115B-c2×2｜115B-c1×5｜123B-c1×4｜123B-c4×1｜123B-c8×1}（窗口并集预测与机读掩后数组双锁）**")

    # ---- E2 cb census + init twins ----
    seh_extents = []
    for row in PIN["seh13"]:
        seh_extents.append((row["start"], row["start"] + row["size"]))
    for row in PIN["cbs"]:
        c = row["cb"]
        chk(e8_sites(c) == [], "E2 %s E8 zero" % hx(c))
        chk(e9_sites(c) == row["e9"], "E2 %s E9" % hx(c))
        dws = dword_sites(c)
        chk(sorted(dws) == sorted(row["dw"]), "E2 %s dw list" % hx(c))
        seh_hits = sorted(x for x in dws
                          if any(a <= x < b and rb(x - 1, 1) == bytes([0x68]) for a, b in seh_extents))
        chk(seh_hits == sorted(row["seh_sites"]), "E2 %s seh sites" % hx(c))
        init_hits = sorted(x for x in dws if 0x6F018000 <= x < 0x6F01A000)
        chk(init_hits == sorted(row["init_sites"]), "E2 %s init sites" % hx(c))
        dom = sorted(x for x in dws
                     if x not in seh_hits and x not in init_hits)
        chk(dom == sorted(row["domain_sites"]), "E2 %s domain sites" % hx(c))
    for row in PIN["seh13"]:
        s = row["start"]
        g = parse_twin(row["twin_site"], s)
        chk(g is not None and g["body"] == row["twin_body"], "E2 %s twin body" % hx(s))
        chk(g["slot3"] == bodies[s]["slot3"] and g["init157040"], "E2 %s twin slot3+157040" % hx(s))
        calls = g["calls"]
        chk(len(calls) >= 2, "E2 %s twin calls" % hx(s))
        c1 = calls[-1]
        c2 = calls[-2]
        chk(c1[0] == bodies[s]["cb"] and c1[2] == bodies[s]["count"] and c1[3] == 0xC
            and c1[4] == bodies[s]["slot1"], "E2 %s twin c1" % hx(s))
        chk(c2[0] == 0x6F1571F0 and c2[1] == 0x6F157100 and c2[2] == bodies[s]["count"]
            and c2[3] == 0xC and c2[4] == bodies[s]["slot2"], "E2 %s twin c2" % hx(s))
        chk(g["atexit_push"] is not None and g["atexit_call"] == 0x6F77121F, "E2 %s twin atexit" % hx(s))
    emit("[PASS] E2.十回调三通道普查＝**E8 全零（十回调零直调＝纯注册形）**＋E9 恰 0x6f7a7590 一站（0x6f938623＝SEH scope 表内 unwind 转发 thunk）＋dw 站三类＝{SEH 体 push 站恰＝其亚形组体数｜0x6f018xxx init 带站｜域内重复体站}逐回调全表钉＋**13/13 init 孪生双向对拍全中**＝每 SEH 体恰一 init 体 {mov ecx,slot3→call 0x6f157040＋call 0x6f771ab4(&slot2,0xc,count,0x6f157100,0x6f1571f0)＋call 0x6f771ab4(&slot1,0xc,count,ctor,cb)＋push SEH 体→call 0x6f77121f atexit}逐字段（slot3/slot2/slot1/count/cb）全中＝**MSVC 动态析构机制整链机读闭环（动态初始化体→atexit 0x6f77121f→SEH 拆卸体→eh dtor 迭代器×2→元素 dtor→0x6f1571e0 终拆）**＋e0341 既档 join＝a40 孪生 0x6f018e60＝TRefInstanceIdTable<Net::NetPlayer,8> ctor、ad0 孪生 0x6f018f20＝锁对象 ctx+0x20 域（PDB 名承档不另证）")

    # ---- E3 hit_cc two bodies ----
    for key in ("A", "B"):
        meta = PIN["hitcc"][key]
        s = meta["start"]
        seq, iend, kind, jmax, rets = walk(s)
        chk(kind == "hit_cc" and iend == meta["iend"], "E3 %s base walk" % key)
        chk(len(seq) == meta["count"] and jmax == meta["jmax"], "E3 %s count+jmax" % key)
        chk(rets == [meta["ret"]], "E3 %s rets" % key)
        last_ret = rets[-1]
        chk(jmax > last_ret and jmax == meta["e9_target"], "E3 %s artifact cond" % key)
        bad_jcc = [o for a, h, m, o in seq if m in JCC and o.startswith("0x")
                   and int(o, 16) != meta["e9_target"] and not (s <= int(o, 16) < iend)]
        chk(bad_jcc == [], "E3 %s internal jcc %s" % (key, bad_jcc))
        e9s = [a for a, h, m, o in seq if m == "jmp" and o.startswith("0x") and not (s <= int(o, 16) < iend)]
        chk(e9s == meta["e9_sites"], "E3 %s e9 sites" % key)
        chk(all(int(o, 16) == meta["e9_target"] for a, h, m, o in seq
                if m == "jmp" and o.startswith("0x") and a in e9s), "E3 %s e9 target" % key)
        e8s = [o for a, h, m, o in seq if m == "call"]
        chk(e8s == meta["calls"], "E3 %s calls" % key)
        wall = rb(iend, meta["cc_wall"])
        chk(all(x == 0xCC for x in wall), "E3 %s cc wall" % key)
        after = rb(iend + meta["cc_wall"], 3)
        chk(after == bytes.fromhex(meta["wall_next"]), "E3 %s wall next" % key)
        seq2, iend2, kind2, jmax2, rets2 = walk(s, jmax_skip_jmp=True)
        chk(iend2 == iend and kind2 == meta["corrected_kind"], "E3 %s corrected walk" % key)
        chk(rets2 == [meta["ret"]], "E3 %s corrected rets" % key)
    emit("[PASS] E3.hit_cc 两体尾判定＝**0x6f144440（197B/65）与 0x6f144e00（37B/13）真界闭合勘正候选＝hit_cc 系 walk 伪影非体界**＝机理机证 {E9 尾出站靶 0x6f158440（LeaveCS·R238 ③既档）计入 jmax→jmax>末 ret 地址→ret 判非真尾→线性续走撞 cc 墙}＋两体内部 jcc 目标全在 [start,iend) 内（闭合判据）＋**A 体 197B 双 E9 尾出 {0x6f14449a/0x6f1444fd}→LeaveCS＋早退 ret@0x6f144504＋cc 墙 11B 后 1B 裸 ret 占位体@0x6f144510（R237 ④既档形）＋**B 体 37B 单 E9 尾出 {0x6f144e1e}→LeaveCS＋早退 ret@0x6f144e24＋cc 墙 11B 后无缝邻体序言 558bec@0x6f144e30**＋修正 walk（jmax 摒 jmp）＝两体同界 ret_cc11（A/B cc 墙均恰 11B）＝**尾判定勘正候选（hit_cc→ret_cc11·真界不变）**＝语义承 R238 声域归判（EnterCS 0x6f1577e0/LeaveCS 尾出对·B 内 call 0x6f1712d0 声效原语既档谱）")

    # ---- E4 deep twins ----
    metaA = PIN["deepA"]
    metaB = PIN["deepB"]
    seqA, iendA, kindA, jmaxA, retsA = walk(metaA["start"])
    seqB, iendB, kindB, jmaxB, retsB = walk(metaB["start"])
    chk(iendA - metaA["start"] == metaA["size"] and len(seqA) == metaA["count"] and kindA == metaA["kind"],
        "E4 A shape")
    chk(hashlib.sha256(rb(metaA["start"], iendA - metaA["start"])).hexdigest() == metaA["sha"], "E4 A sha")
    chk(iendB - metaB["start"] == metaB["size"] and len(seqB) == metaB["count"] and kindB == metaB["kind"],
        "E4 B shape")
    chk(hashlib.sha256(rb(metaB["start"], iendB - metaB["start"])).hexdigest() == metaB["sha"], "E4 B sha")
    gotA = [(h, m, o) for a, h, m, o in seqA]
    chk(gotA == [(r[1], r[2], r[3]) for r in metaA["seq"]], "E4 A seq rows")
    hexA = [h for a, h, m, o in seqA]
    hexB = [h for a, h, m, o in seqB]
    chk(hexA == hexB, "E4 hex streams identical")
    delta = metaB["start"] - metaA["start"]
    chk(delta == metaA["delta"], "E4 delta")
    diff_ops = sum(1 for x, y in zip(seqA, seqB) if x[3] != y[3])
    chk(diff_ops == metaA["rel_rows"], "E4 rel rows %d" % diff_ops)
    chk(e8_sites(metaA["start"]) == metaA["e8"], "E4 A e8")
    chk(e8_sites(metaB["start"]) == metaB["e8"], "E4 B e8")
    chk(e9_sites(metaA["start"]) == [] and e9_sites(metaB["start"]) == [], "E4 E9 zero")
    chk(dword_sites(metaA["start"]) == [] and dword_sites(metaB["start"]) == [], "E4 dw zero")
    no_call = all(m != "call" for a, h, m, o in seqA)
    chk(no_call, "E4 no inner call")
    emit("[PASS] E4.0x6f7947a0/0x6f7bc360 深层＝**67B/27 条 ret_cc13 双孪生体（hex 流逐字节恒等·delta 0x27bc0·相对渲染行恰 5·op_str 相对跳转绝对渲染伪差）**＝挂起释放链冲刷原语全钉 {this=ecx→edi；环头 [edi+8]>0 门→jle 出；esi=[eax+4] 空则 je 回边；edx=[eax+8] 计数 ≤0 取反惯式；对齐自由位算术 lea/sub/add→[edx]=esi 入位；[edx+4]=[eax+8] 计数回写；[eax+4]/[eax+8] 双清；jmp 回边}＋27 条 SEQ 全表钉＋**三通道普查＝E8 恰 1 {0x6f78d7e3∈回调 0x6f78d7e0 体首站｜0x6f7a74d3∈回调 0x6f7a74d0 体首站}＋E9/DW 全零＝SEH 群回调私有助写定谳**＝R238 ⑤『双同形带参释放包装』先冲刷后自卸链闭环（回调=call 冲刷原语→同惯式卸自身节点；原语=逐槽冲刷 [this+8] 挂起链）＝环终止性承 [edi+8] 外部再置语义＝静态未决（不臆断）")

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
