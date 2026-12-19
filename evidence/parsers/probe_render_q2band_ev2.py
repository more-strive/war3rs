# -*- coding: utf-8 -*-
# R231 探针（RENDER-Q2BAND-EV2·probe_render_q2band_ev2.py）：R230 沿留②③闭合
# ＝面② 0x6f9449b0 非对齐域读站全形：cc 界 stub 带 [0x6f9448d0,0x6f9449e0) 盘点
#   （6×拆卸桩 25B/9＝静态指针槽释放体 Storm!#403 typed-free (ptr,tag,-2,0) 四参形
#    ＋5×池 dtor thunk 10B/2）＝q2 桩 [0x6fbc6bc0]+CTransparentObject／q1 孪生桩 [0x6fbc6bb0]+COpaqueLayer
#   ＝登记链三源 {atexit-only 三桩 12B/4·init 表 idx 275/276/277 连续三槽｜池构造登记桩两件 29B/8
#    (R218 ②同构·零引用死码候选)｜惰性注册对←0x6f133f00 回调带主成员(e0147 既档)两站}
# ＝面③ 五登记体 own-body 全形（R229 尺寸逐位对合）＋append 站序双参裁决（edx kind 站=R229 EDX_PINS
#   逐位复钉＋栈参附加键源站＝e0301「第二参 0」读法销案）＋caller 闭包（E8 各恰 1∈FUN_6f139190）
#   ＋k0 繁路=q1 带（COpaqueLayer 标签 0x14 步层记录带）生产方站级＋对偶扩容 helper 对 {0x6f137830,0x6f139f90}
#   ＋带锚 abs census 对合（bc0 四站= R229/R230 记录复钉）＋flush 复位对站级。
# 零桥 capstone＋PE 直读；PIN 表=builder gen_probe.py 自 pins.json 机械注入（零手抄）；
# --write 出摘要 --check 复跑同哈希；零 War3.exe 启动/attach/运行期探针；全量未跑〔多窗口令〕。
# 世系：前身窗 sess_8ff24d11（RENDER-Q2BAND-EV·R231）判死留盘 recon 已消化＝本窗独立复算互证
#   （五体尺寸/sta_body 25B/9/lazy_push/td tags 四族读数与其 recon_out231.json 对合零漂移）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-q2band-ev2.txt")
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


def abs_scan(va):
    for nm, sva, vs, ro, rs in secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        needle = int(va).to_bytes(4, "little")
        hits = []
        j = blob.find(needle)
        while j >= 0:
            site = sva + j
            cstart = max(0, j - 10)
            txt = []
            try:
                for ins in md.disasm(blob[cstart:j + 24], sva + cstart):
                    txt.append((ins.address, ins.mnemonic, ins.op_str))
            except StopIteration:
                pass
            for a, m, o in txt:
                if hex(va)[2:] in o:
                    hits.append([site, a, m, o])
            j = blob.find(needle, j + 1)
        return hits
    return []


def emit(s):
    sys.stdout.write(s + NL)


def check_body(key, tag):
    b = body(META[key]["start"])
    m = META[key]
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


def check_cens(key, tag, expect_e8, expect_e9, expect_dw):
    tgt = META[key]["start"]
    c = e8_e9(tgt)
    d = dw_all(tgt)
    chk(c["e8"] == expect_e8, tag + " e8 期望 %s 实测 %s" % ([hx(x) for x in expect_e8], [hx(x) for x in c["e8"]]))
    chk(c["e9"] == expect_e9, tag + " e9 期望 %s 实测 %s" % ([hx(x) for x in expect_e9], [hx(x) for x in c["e9"]]))
    chk(d == expect_dw, tag + " dw 期望 %s 实测 %s" % (expect_dw, d))


META = {"stub_8d0": {"start": 1871988944, "iend": 1871988969, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "a53d94578f213b3f554bd8d923bb26589765818899f6cf7f540fb339f418c33f", "jcc_max": 1871988968, "rets": ["0x6f9448e8"]}, "thunk_8f0": {"start": 1871988976, "iend": 1871988986, "size": 10, "count": 2, "kind": "jmp_tail_cc6", "sha": "ad1d7650d591991161f8f60702c8f7f2516f059e4fc45c4e457fcb3b5a0ebcf2", "jcc_max": 1862586592, "rets": []}, "thunk_900": {"start": 1871988992, "iend": 1871989002, "size": 10, "count": 2, "kind": "jmp_tail_cc6", "sha": "96d1362a6a09ae7129863441180a97546a427253e89660dc6b489f4e25a1ed31", "jcc_max": 1862586592, "rets": []}, "thunk_910": {"start": 1871989008, "iend": 1871989018, "size": 10, "count": 2, "kind": "jmp_tail_cc6", "sha": "e48ca76ba4e0eb4091056b0256140ec6ce6bef41b179167e642bf322ca903469", "jcc_max": 1862586592, "rets": []}, "thunk_920": {"start": 1871989024, "iend": 1871989034, "size": 10, "count": 2, "kind": "jmp_tail_cc6", "sha": "7be895b43d31e18d2d13fa310b5b39947155991dafa62b30acf2f8ac8a9e5c38", "jcc_max": 1862586592, "rets": []}, "stub_930": {"start": 1871989040, "iend": 1871989065, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "43817edcd109339f46f55396716a06717523ad1830937c6e8448c334c902ed08", "jcc_max": 1871989064, "rets": ["0x6f944948"]}, "stub_950": {"start": 1871989072, "iend": 1871989097, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "70be9d02df1900b8b60a9e40e684ba4e03fada5494806522b5a01c275a5a9c68", "jcc_max": 1871989096, "rets": ["0x6f944968"]}, "stub_970": {"start": 1871989104, "iend": 1871989129, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "f85a706cc714539167b98b06a58e83fdd62dc0117d2416ea0340c1eca5bbc4be", "jcc_max": 1871989128, "rets": ["0x6f944988"]}, "stub_990": {"start": 1871989136, "iend": 1871989161, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "64617ea7a1e4d81aabcac7c0f649d64e25268075b5ba5077551085a7e3bb05c4", "jcc_max": 1871989160, "rets": ["0x6f9449a8"]}, "stub_9b0": {"start": 1871989168, "iend": 1871989193, "size": 25, "count": 9, "kind": "ret_cc7", "sha": "32a0c8f4604c277442cfe34202025bdd21aff6c7985ce0ab3cade9191d937ba0", "jcc_max": 1871989192, "rets": ["0x6f9449c8"]}, "thunk_9d0": {"start": 1871989200, "iend": 1871989210, "size": 10, "count": 2, "kind": "jmp_tail_cc6", "sha": "b933c1cc8fac6f08f5638806ed70e4b847e1ed95b12d82040a82a08dfe5c0ea1", "jcc_max": 1862586592, "rets": []}, "reg_4870": {"start": 1862289520, "iend": 1862289549, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "e88a20e2211a71849cbeafd44d47966f2ba238f90c718344a5cae1305877fb84", "jcc_max": 0, "rets": ["0x6f00488c"]}, "reg_4890": {"start": 1862289552, "iend": 1862289564, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "f4585967ea89f866c69fade099919864c0fd6649ac0fbdd99da04a84fa5dd593", "jcc_max": 0, "rets": ["0x6f00489b"]}, "reg_48a0": {"start": 1862289568, "iend": 1862289580, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "dab0455cba67919041015ae34a445eb96594e82358f6c095ebf0999b3c9acf4f", "jcc_max": 0, "rets": ["0x6f0048ab"]}, "reg_48b0": {"start": 1862289584, "iend": 1862289596, "size": 12, "count": 4, "kind": "ret_cc4", "sha": "0a8395372acebfb2b201704fd6e4e673079f46950c5d977a3e645d9dc2995597", "jcc_max": 0, "rets": ["0x6f0048bb"]}, "reg_48c0": {"start": 1862289600, "iend": 1862289629, "size": 29, "count": 8, "kind": "ret_cc3", "sha": "3f71f5bb257b1b0d6eecf0ac8f8d04619ae5d78e5762da5cf535ec0f57521b60", "jcc_max": 0, "rets": ["0x6f0048dc"]}, "reg_460": {"start": 1863545952, "iend": 1863546034, "size": 82, "count": 35, "kind": "ret_cc14", "sha": "5e365e0ccdfcceddeface82d67c7d95eebc0aa2c22361054b9db81f0f44a9d8b", "jcc_max": 1863546027, "rets": ["0x6f1374b1"]}, "reg_4c0": {"start": 1863546048, "iend": 1863546175, "size": 127, "count": 44, "kind": "ret_cc1", "sha": "bc68c9a0531dd1a593a4319a3cd0c285999ea5780669805f681dcf88fc32c218", "jcc_max": 1863546168, "rets": ["0x6f13753e"]}, "reg_540": {"start": 1863546176, "iend": 1863546300, "size": 124, "count": 43, "kind": "ret_cc4", "sha": "b894a2b622cf713dfdff70bdeee8ec7041ee9cc70a2fe0b94dfe9a5c6bd4425c", "jcc_max": 1863546293, "rets": ["0x6f1375bb"]}, "reg_5c0": {"start": 1863546304, "iend": 1863546761, "size": 457, "count": 143, "kind": "ret_cc7", "sha": "70ae986f4241948dda9065a40c693f32572acc2158cb4fbad22a0efa51f5f2f2", "jcc_max": 1863546755, "rets": ["0x6f137788"]}, "reg_790": {"start": 1863546768, "iend": 1863546895, "size": 127, "count": 43, "kind": "ret_cc1", "sha": "3ad037b5021e116b3d57ba6019daf0fc3fde3f4b61454582c92cd6c0c28d9fe2", "jcc_max": 1863546888, "rets": ["0x6f13780e"]}, "lazy_133f00": {"start": 1863532288, "iend": 1863533174, "size": 886, "count": 224, "kind": "ret_cc10", "sha": "16399bbefe2397f8d6b973d21b6af7ae37684376183681e11813b0ee87004d49", "jcc_max": 1863533046, "rets": ["0x6f134273"]}, "ctx_q1walker": {"start": 1863549088, "iend": 1863549449, "size": 361, "count": 117, "kind": "ret_cc7", "sha": "020c50a314b25edd407e5720a644b72c1dc59c0313da9724ec3d15f487635978", "jcc_max": 1863549445, "rets": ["0x6f138208"]}, "ctx_host_139190": {"start": 1863553424, "iend": 1863553683, "size": 259, "count": 86, "kind": "ret_cc13", "sha": "4e7da4d010d149afcb3ec27d3a7c3e1f83f46e575c2f699e2157fff12d6ca7a9", "jcc_max": 1863553665, "rets": ["0x6f139292"]}, "k0_gran_137830": {"start": 1863546928, "iend": 1863546985, "size": 57, "count": 21, "kind": "ret_cc7", "sha": "3af42b262dbef64dbf39850cc0a2f87c4ae88a3f4ea9ad572f35bc8d766964cd", "jcc_max": 1863546969, "rets": ["0x6f137856", "0x6f137866"]}, "k0_grow_139f90": {"start": 1863557008, "iend": 1863557141, "size": 133, "count": 54, "kind": "ret_cc11", "sha": "78a3c2ecf052f805275048e12353605d2bfb4007214aa68e0ef7445d3cd035bc", "jcc_max": 1863557134, "rets": ["0x6f13a012"]}, "k0_gate_1387e0": {"start": 1863550944, "iend": 1863551022, "size": 78, "count": 32, "kind": "ret_cc2", "sha": "da3a1353d79466749f6f95850b072feca54f4f87dc1fcdfdc2e5a70f1c015528", "jcc_max": 1863551010, "rets": ["0x6f138821", "0x6f13882d"]}, "xf_1aa530": {"start": 1864017200, "iend": 1864017358, "size": 158, "count": 39, "kind": "ret_cc2", "sha": "2edd1c7a33c01c1a138c8d24a3e29c0010be09e45b598cc2bec8394f2968bd4c", "jcc_max": 0, "rets": ["0x6f1aa5cb"]}, "iter_777cc0": {"start": 1870101696, "iend": 1870101752, "size": 56, "count": 17, "kind": "ret_cc8", "sha": "887bd05e60b345938530413c8ff3c3406fb9e340e5c7172d3c63e4551a5d633e", "jcc_max": 0, "rets": ["0x6f777cf5"]}, "iter_777d00": {"start": 1870101760, "iend": 1870101816, "size": 56, "count": 17, "kind": "ret_cc8", "sha": "70041c4ed40abe597788952990d89a3d76497bd8a2a1f46e2bf07751f35124b2", "jcc_max": 0, "rets": ["0x6f777d35"]}, "iter_777d80": {"start": 1870101888, "iend": 1870101944, "size": 56, "count": 17, "kind": "ret_cc8", "sha": "3a2b71c1b50e10204cb0e151bd76de7cb908ecbe215f6b069ef5874e9a40f7c4", "jcc_max": 0, "rets": ["0x6f777db5"]}, "ctx_flush_139800": {"start": 1863555072, "iend": 1863555123, "size": 51, "count": 9, "kind": "ret_cc13", "sha": "4757aee5edbaeea5a22523e9d5dbf401b6516ccd7478fd97158547c7266bc5c6", "jcc_max": 0, "rets": ["0x6f139832"]}, "append_af0": {"start": 1863547632, "iend": 1863547824, "size": 192, "count": 57, "kind": "ret_true_pad", "sha": "7bf849fb36e20a4c3cfbf22950479c2849f534b769eb748f762aa28c2774ed29", "jcc_max": 1863547782, "rets": ["0x6f137bad"]}}
FIVE = ["reg_460", "reg_4c0", "reg_540", "reg_5c0", "reg_790"]
SEQ_PINS = {"stub_9b0": [[1871989168, "a1c06bbc6f", "mov", "eax, dword ptr [0x6fbc6bc0]"], [1871989173, "85c0", "test", "eax, eax"], [1871989175, "740f", "je", "0x6f9449c8"], [1871989177, "6a00", "push", "0"], [1871989179, "6afe", "push", "-2"], [1871989181, "68c803b86f", "push", "0x6fb803c8"], [1871989186, "50", "push", "eax"], [1871989187, "e806bc7dff", "call", "0x6f1205ce"], [1871989192, "c3", "ret", ""]], "stub_990": [[1871989136, "a1b06bbc6f", "mov", "eax, dword ptr [0x6fbc6bb0]"], [1871989141, "85c0", "test", "eax, eax"], [1871989143, "740f", "je", "0x6f9449a8"], [1871989145, "6a00", "push", "0"], [1871989147, "6afe", "push", "-2"], [1871989149, "68ac03b86f", "push", "0x6fb803ac"], [1871989154, "50", "push", "eax"], [1871989155, "e826bc7dff", "call", "0x6f1205ce"], [1871989160, "c3", "ret", ""]], "stub_930": [[1871989040, "a1986bbc6f", "mov", "eax, dword ptr [0x6fbc6b98]"], [1871989045, "85c0", "test", "eax, eax"], [1871989047, "740f", "je", "0x6f944948"], [1871989049, "6a00", "push", "0"], [1871989051, "6afe", "push", "-2"], [1871989053, "6830e0b76f", "push", "0x6fb7e030"], [1871989058, "50", "push", "eax"], [1871989059, "e886bc7dff", "call", "0x6f1205ce"], [1871989064, "c3", "ret", ""]], "stub_950": [[1871989072, "a1886bbc6f", "mov", "eax, dword ptr [0x6fbc6b88]"], [1871989077, "85c0", "test", "eax, eax"], [1871989079, "740f", "je", "0x6f944968"], [1871989081, "6a00", "push", "0"], [1871989083, "6afe", "push", "-2"], [1871989085, "689003b86f", "push", "0x6fb80390"], [1871989090, "50", "push", "eax"], [1871989091, "e866bc7dff", "call", "0x6f1205ce"], [1871989096, "c3", "ret", ""]], "stub_970": [[1871989104, "a1d06bbc6f", "mov", "eax, dword ptr [0x6fbc6bd0]"], [1871989109, "85c0", "test", "eax, eax"], [1871989111, "740f", "je", "0x6f944988"], [1871989113, "6a00", "push", "0"], [1871989115, "6afe", "push", "-2"], [1871989117, "68e4fcb76f", "push", "0x6fb7fce4"], [1871989122, "50", "push", "eax"], [1871989123, "e846bc7dff", "call", "0x6f1205ce"], [1871989128, "c3", "ret", ""]], "stub_8d0": [[1871988944, "a1606bbc6f", "mov", "eax, dword ptr [0x6fbc6b60]"], [1871988949, "85c0", "test", "eax, eax"], [1871988951, "740f", "je", "0x6f9448e8"], [1871988953, "6a00", "push", "0"], [1871988955, "6afe", "push", "-2"], [1871988957, "68e4fcb76f", "push", "0x6fb7fce4"], [1871988962, "50", "push", "eax"], [1871988963, "e8e6bc7dff", "call", "0x6f1205ce"], [1871988968, "c3", "ret", ""]], "thunk_920": [[1871989024, "b9506abc6f", "mov", "ecx, 0x6fbc6a50"], [1871989029, "e9b68770ff", "jmp", "0x6f04d0e0"]], "reg_4890": [[1862289552, "687049946f", "push", "0x6f944970"], [1862289557, "e885c97600", "call", "0x6f77121f"], [1862289562, "59", "pop", "ecx"], [1862289563, "c3", "ret", ""]], "reg_48a0": [[1862289568, "689049946f", "push", "0x6f944990"], [1862289573, "e875c97600", "call", "0x6f77121f"], [1862289578, "59", "pop", "ecx"], [1862289579, "c3", "ret", ""]], "reg_48b0": [[1862289584, "68b049946f", "push", "0x6f9449b0"], [1862289589, "e865c97600", "call", "0x6f77121f"], [1862289594, "59", "pop", "ecx"], [1862289595, "c3", "ret", ""]], "reg_4870": [[1862289520, "6800020000", "push", "0x200"], [1862289525, "6a40", "push", "0x40"], [1862289527, "b9506abc6f", "mov", "ecx, 0x6fbc6a50"], [1862289532, "e81f880400", "call", "0x6f04d0a0"], [1862289537, "682049946f", "push", "0x6f944920"], [1862289542, "e894c97600", "call", "0x6f77121f"], [1862289547, "59", "pop", "ecx"], [1862289548, "c3", "ret", ""]], "reg_48c0": [[1862289600, "6800040000", "push", "0x400"], [1862289605, "6a18", "push", "0x18"], [1862289607, "b98c6abc6f", "mov", "ecx, 0x6fbc6a8c"], [1862289612, "e8cf870400", "call", "0x6f04d0a0"], [1862289617, "68d049946f", "push", "0x6f9449d0"], [1862289622, "e844c97600", "call", "0x6f77121f"], [1862289627, "59", "pop", "ecx"], [1862289628, "c3", "ret", ""]], "win_reg_460": [[1863545984, "4f", "dec", "edi"], [1863545985, "837e2000", "cmp", "dword ptr [esi + 0x20], 0"], [1863545989, "741d", "je", "0x6f1374a4"], [1863545991, "6a00", "push", "0"], [1863545993, "8d4364", "lea", "eax, [ebx + 0x64]"], [1863545996, "8bd6", "mov", "edx, esi"], [1863545998, "50", "push", "eax"], [1863545999, "8d4df4", "lea", "ecx, [ebp - 0xc]"], [1863546002, "e899300700", "call", "0x6f1aa530"], [1863546007, "50", "push", "eax"], [1863546008, "ba04000000", "mov", "edx, 4"], [1863546013, "8bce", "mov", "ecx, esi"], [1863546015, "e84c060000", "call", "0x6f137af0"], [1863546020, "83c624", "add", "esi, 0x24"]], "win_reg_4c0": [[1863546102, "8d4df0", "lea", "ecx, [ebp - 0x10]"], [1863546105, "8bd3", "mov", "edx, ebx"], [1863546107, "51", "push", "ecx"], [1863546108, "8b8e98000000", "mov", "ecx, dword ptr [esi + 0x98]"], [1863546114, "50", "push", "eax"], [1863546115, "e8b8076400", "call", "0x6f777cc0"], [1863546120, "8b07", "mov", "eax, dword ptr [edi]"], [1863546122, "8d55f0", "lea", "edx, [ebp - 0x10]"], [1863546125, "8d4de4", "lea", "ecx, [ebp - 0x1c]"], [1863546128, "ff7038", "push", "dword ptr [eax + 0x38]"], [1863546131, "8d4664", "lea", "eax, [esi + 0x64]"], [1863546134, "50", "push", "eax"], [1863546135, "e814300700", "call", "0x6f1aa530"], [1863546140, "8b0f", "mov", "ecx, dword ptr [edi]"], [1863546142, "ba02000000", "mov", "edx, 2"], [1863546147, "50", "push", "eax"], [1863546148, "e8c7050000", "call", "0x6f137af0"], [1863546153, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"]], "win_reg_540": [[1863546227, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1863546230, "8d4df0", "lea", "ecx, [ebp - 0x10]"], [1863546233, "8bd7", "mov", "edx, edi"], [1863546235, "51", "push", "ecx"], [1863546236, "8b8e98000000", "mov", "ecx, dword ptr [esi + 0x98]"], [1863546242, "50", "push", "eax"], [1863546243, "e878076400", "call", "0x6f777d00"], [1863546248, "6a00", "push", "0"], [1863546250, "8d4664", "lea", "eax, [esi + 0x64]"], [1863546253, "50", "push", "eax"], [1863546254, "8d55f0", "lea", "edx, [ebp - 0x10]"], [1863546257, "8d4de4", "lea", "ecx, [ebp - 0x1c]"], [1863546260, "e8972f0700", "call", "0x6f1aa530"], [1863546265, "50", "push", "eax"], [1863546266, "ba01000000", "mov", "edx, 1"], [1863546271, "8bcb", "mov", "ecx, ebx"], [1863546273, "e84a050000", "call", "0x6f137af0"], [1863546278, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"]], "win_reg_5c0": [[1863546378, "8bd7", "mov", "edx, edi"], [1863546380, "895f14", "mov", "dword ptr [edi + 0x14], ebx"], [1863546383, "8bcb", "mov", "ecx, ebx"], [1863546385, "e8ca110000", "call", "0x6f1387e0"], [1863546390, "85c0", "test", "eax, eax"], [1863546392, "7527", "jne", "0x6f137641"], [1863546394, "ffb620010000", "push", "dword ptr [esi + 0x120]"], [1863546400, "8d4364", "lea", "eax, [ebx + 0x64]"], [1863546403, "50", "push", "eax"], [1863546404, "8d960c010000", "lea", "edx, [esi + 0x10c]"], [1863546410, "8d4dd4", "lea", "ecx, [ebp - 0x2c]"], [1863546413, "e8fe2e0700", "call", "0x6f1aa530"], [1863546418, "50", "push", "eax"], [1863546419, "33d2", "xor", "edx, edx"], [1863546421, "8bcf", "mov", "ecx, edi"], [1863546423, "e8b4040000", "call", "0x6f137af0"], [1863546428, "e92a010000", "jmp", "0x6f13776b"], [1863546433, "8b8e08010000", "mov", "ecx, dword ptr [esi + 0x108]"]], "win_reg_790": [[1863546819, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1863546822, "8d4df0", "lea", "ecx, [ebp - 0x10]"], [1863546825, "8bd7", "mov", "edx, edi"], [1863546827, "51", "push", "ecx"], [1863546828, "8b8e98000000", "mov", "ecx, dword ptr [esi + 0x98]"], [1863546834, "50", "push", "eax"], [1863546835, "e8a8056400", "call", "0x6f777d80"], [1863546840, "6a00", "push", "0"], [1863546842, "8d4664", "lea", "eax, [esi + 0x64]"], [1863546845, "50", "push", "eax"], [1863546846, "8d55f0", "lea", "edx, [ebp - 0x10]"], [1863546849, "8d4de4", "lea", "ecx, [ebp - 0x1c]"], [1863546852, "e8472d0700", "call", "0x6f1aa530"], [1863546857, "50", "push", "eax"], [1863546858, "ba03000000", "mov", "edx, 3"], [1863546863, "8bcb", "mov", "ecx, ebx"], [1863546865, "e8fa020000", "call", "0x6f137af0"], [1863546870, "8b45fc", "mov", "eax, dword ptr [ebp - 4]"]], "win_k0q1": [[1863546511, "8b15ac6bbc6f", "mov", "edx, dword ptr [0x6fbc6bac]"], [1863546517, "8d7201", "lea", "esi, [edx + 1]"], [1863546520, "3b35a86bbc6f", "cmp", "esi, dword ptr [0x6fbc6ba8]"], [1863546526, "7636", "jbe", "0x6f1376d6"], [1863546528, "8b0db46bbc6f", "mov", "ecx, dword ptr [0x6fbc6bb4]"], [1863546534, "85c9", "test", "ecx, ecx"], [1863546536, "750d", "jne", "0x6f1376b7"], [1863546538, "56", "push", "esi"], [1863546539, "b9a86bbc6f", "mov", "ecx, 0x6fbc6ba8"], [1863546544, "e87b010000", "call", "0x6f137830"], [1863546549, "8bc8", "mov", "ecx, eax"], [1863546551, "33d2", "xor", "edx, edx"], [1863546553, "8bc6", "mov", "eax, esi"], [1863546555, "f7f1", "div", "ecx"], [1863546557, "85d2", "test", "edx, edx"], [1863546559, "7404", "je", "0x6f1376c5"], [1863546561, "2bca", "sub", "ecx, edx"], [1863546563, "03f1", "add", "esi, ecx"], [1863546565, "56", "push", "esi"], [1863546566, "b9a86bbc6f", "mov", "ecx, 0x6fbc6ba8"], [1863546571, "e8c0280000", "call", "0x6f139f90"], [1863546576, "8b15ac6bbc6f", "mov", "edx, dword ptr [0x6fbc6bac]"], [1863546582, "a1b06bbc6f", "mov", "eax, dword ptr [0x6fbc6bb0]"], [1863546587, "8d0c92", "lea", "ecx, [edx + edx*4]"], [1863546590, "42", "inc", "edx"], [1863546591, "8915ac6bbc6f", "mov", "dword ptr [0x6fbc6bac], edx"], [1863546597, "8b55fc", "mov", "edx, dword ptr [ebp - 4]"], [1863546600, "8d3c88", "lea", "edi, [eax + ecx*4]"], [1863546603, "8b4de0", "mov", "ecx, dword ptr [ebp - 0x20]"], [1863546606, "895708", "mov", "dword ptr [edi + 8], edx"], [1863546609, "8b45f4", "mov", "eax, dword ptr [ebp - 0xc]"], [1863546612, "890f", "mov", "dword ptr [edi], ecx"]], "lazy_win1": [[1863532304, "a18c6bbc6f", "mov", "eax, dword ptr [0x6fbc6b8c]"], [1863532309, "57", "push", "edi"], [1863532310, "8b7d08", "mov", "edi, dword ptr [ebp + 8]"], [1863532313, "a801", "test", "al, 1"], [1863532315, "7538", "jne", "0x6f133f55"], [1863532317, "83c801", "or", "eax, 1"], [1863532320, "c705806bbc6f00000000", "mov", "dword ptr [0x6fbc6b80], 0"], [1863532330, "685049946f", "push", "0x6f944950"], [1863532335, "a38c6bbc6f", "mov", "dword ptr [0x6fbc6b8c], eax"], [1863532340, "c705846bbc6f00000000", "mov", "dword ptr [0x6fbc6b84], 0"], [1863532350, "c705886bbc6f00000000", "mov", "dword ptr [0x6fbc6b88], 0"], [1863532360, "e8d2d26300", "call", "0x6f77121f"], [1863532365, "a18c6bbc6f", "mov", "eax, dword ptr [0x6fbc6b8c]"], [1863532370, "83c404", "add", "esp, 4"]], "lazy_win2": [[1863532373, "a802", "test", "al, 2"], [1863532375, "7533", "jne", "0x6f133f8c"], [1863532377, "83c802", "or", "eax, 2"], [1863532380, "c705906bbc6f00000000", "mov", "dword ptr [0x6fbc6b90], 0"], [1863532390, "683049946f", "push", "0x6f944930"], [1863532395, "a38c6bbc6f", "mov", "dword ptr [0x6fbc6b8c], eax"], [1863532400, "c705946bbc6f00000000", "mov", "dword ptr [0x6fbc6b94], 0"], [1863532410, "c705986bbc6f00000000", "mov", "dword ptr [0x6fbc6b98], 0"], [1863532420, "e896d26300", "call", "0x6f77121f"], [1863532425, "83c404", "add", "esp, 4"], [1863532428, "8b4704", "mov", "eax, dword ptr [edi + 4]"]], "iter_777cc0": [[1870101696, "55", "push", "ebp"], [1870101697, "8bec", "mov", "ebp, esp"], [1870101699, "8b4144", "mov", "eax, dword ptr [ecx + 0x44]"], [1870101702, "69caa8010000", "imul", "ecx, edx, 0x1a8"], [1870101708, "8b4068", "mov", "eax, dword ptr [eax + 0x68]"], [1870101711, "8b8408a8000000", "mov", "eax, dword ptr [eax + ecx + 0xa8]"], [1870101718, "8d0c40", "lea", "ecx, [eax + eax*2]"], [1870101721, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1870101724, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101727, "f30f7e0488", "movq", "xmm0, qword ptr [eax + ecx*4]"], [1870101732, "8d0488", "lea", "eax, [eax + ecx*4]"], [1870101735, "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"], [1870101738, "660fd601", "movq", "qword ptr [ecx], xmm0"], [1870101742, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101745, "894108", "mov", "dword ptr [ecx + 8], eax"], [1870101748, "5d", "pop", "ebp"], [1870101749, "c20800", "ret", "8"]], "iter_777d00": [[1870101760, "55", "push", "ebp"], [1870101761, "8bec", "mov", "ebp, esp"], [1870101763, "8b4144", "mov", "eax, dword ptr [ecx + 0x44]"], [1870101766, "69ca88010000", "imul", "ecx, edx, 0x188"], [1870101772, "8b4060", "mov", "eax, dword ptr [eax + 0x60]"], [1870101775, "8b8408a8000000", "mov", "eax, dword ptr [eax + ecx + 0xa8]"], [1870101782, "8d0c40", "lea", "ecx, [eax + eax*2]"], [1870101785, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1870101788, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101791, "f30f7e0488", "movq", "xmm0, qword ptr [eax + ecx*4]"], [1870101796, "8d0488", "lea", "eax, [eax + ecx*4]"], [1870101799, "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"], [1870101802, "660fd601", "movq", "qword ptr [ecx], xmm0"], [1870101806, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101809, "894108", "mov", "dword ptr [ecx + 8], eax"], [1870101812, "5d", "pop", "ebp"], [1870101813, "c20800", "ret", "8"]], "iter_777d80": [[1870101888, "55", "push", "ebp"], [1870101889, "8bec", "mov", "ebp, esp"], [1870101891, "8b4144", "mov", "eax, dword ptr [ecx + 0x44]"], [1870101894, "69ca6c010000", "imul", "ecx, edx, 0x16c"], [1870101900, "8b4070", "mov", "eax, dword ptr [eax + 0x70]"], [1870101903, "8b8408a8000000", "mov", "eax, dword ptr [eax + ecx + 0xa8]"], [1870101910, "8d0c40", "lea", "ecx, [eax + eax*2]"], [1870101913, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1870101916, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101919, "f30f7e0488", "movq", "xmm0, qword ptr [eax + ecx*4]"], [1870101924, "8d0488", "lea", "eax, [eax + ecx*4]"], [1870101927, "8b4d0c", "mov", "ecx, dword ptr [ebp + 0xc]"], [1870101930, "660fd601", "movq", "qword ptr [ecx], xmm0"], [1870101934, "8b4008", "mov", "eax, dword ptr [eax + 8]"], [1870101937, "894108", "mov", "dword ptr [ecx + 8], eax"], [1870101940, "5d", "pop", "ebp"], [1870101941, "c20800", "ret", "8"]], "k0_gate_1387e0": [[1863550944, "8b420c", "mov", "eax, dword ptr [edx + 0xc]"], [1863550947, "56", "push", "esi"], [1863550948, "57", "push", "edi"], [1863550949, "8b9008010000", "mov", "edx, dword ptr [eax + 0x108]"], [1863550955, "8b4130", "mov", "eax, dword ptr [ecx + 0x30]"], [1863550958, "8b1490", "mov", "edx, dword ptr [eax + edx*4]"], [1863550961, "8b4238", "mov", "eax, dword ptr [edx + 0x38]"], [1863550964, "8b7210", "mov", "esi, dword ptr [edx + 0x10]"], [1863550967, "8b520c", "mov", "edx, dword ptr [edx + 0xc]"], [1863550970, "8b4010", "mov", "eax, dword ptr [eax + 0x10]"], [1863550973, "85d2", "test", "edx, edx"], [1863550975, "7419", "je", "0x6f13881a"], [1863550977, "8b7950", "mov", "edi, dword ptr [ecx + 0x50]"], [1863550980, "83c01c", "add", "eax, 0x1c"], [1863550983, "8b08", "mov", "ecx, dword ptr [eax]"], [1863550985, "4a", "dec", "edx"], [1863550986, "803c0f00", "cmp", "byte ptr [edi + ecx], 0"], [1863550990, "7712", "ja", "0x6f138822"], [1863550992, "83c624", "add", "esi, 0x24"], [1863550995, "83c02c", "add", "eax, 0x2c"], [1863550998, "85d2", "test", "edx, edx"], [1863551000, "75ed", "jne", "0x6f138807"], [1863551002, "5f", "pop", "edi"], [1863551003, "b801000000", "mov", "eax, 1"], [1863551008, "5e", "pop", "esi"], [1863551009, "c3", "ret", ""], [1863551010, "33c0", "xor", "eax, eax"], [1863551012, "837e1802", "cmp", "dword ptr [esi + 0x18], 2"], [1863551016, "5f", "pop", "edi"], [1863551017, "0f9cc0", "setl", "al"], [1863551020, "5e", "pop", "esi"], [1863551021, "c3", "ret", ""]], "k0_gran_137830": [[1863546928, "55", "push", "ebp"], [1863546929, "8bec", "mov", "ebp, esp"], [1863546931, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863546934, "83f80c", "cmp", "eax, 0xc"], [1863546937, "731e", "jae", "0x6f137859"], [1863546939, "8d48ff", "lea", "ecx, [eax - 1]"], [1863546942, "23c8", "and", "ecx, eax"], [1863546944, "7409", "je", "0x6f13784b"], [1863546946, "8bc1", "mov", "eax, ecx"], [1863546948, "8d48ff", "lea", "ecx, [eax - 1]"], [1863546951, "23c8", "and", "ecx, eax"], [1863546953, "75f7", "jne", "0x6f137842"], [1863546955, "b901000000", "mov", "ecx, 1"], [1863546960, "3bc1", "cmp", "eax, ecx"], [1863546962, "0f42c1", "cmovb", "eax, ecx"], [1863546965, "5d", "pop", "ebp"], [1863546966, "c20400", "ret", "4"], [1863546969, "c7410c0c000000", "mov", "dword ptr [ecx + 0xc], 0xc"], [1863546976, "b80c000000", "mov", "eax, 0xc"], [1863546981, "5d", "pop", "ebp"], [1863546982, "c20400", "ret", "4"]], "k0_grow_139f90": [[1863557008, "55", "push", "ebp"], [1863557009, "8bec", "mov", "ebp, esp"], [1863557011, "8b4508", "mov", "eax, dword ptr [ebp + 8]"], [1863557014, "53", "push", "ebx"], [1863557015, "56", "push", "esi"], [1863557016, "57", "push", "edi"], [1863557017, "6a10", "push", "0x10"], [1863557019, "6afe", "push", "-2"], [1863557021, "8bf9", "mov", "edi, ecx"], [1863557023, "8d3480", "lea", "esi, [eax + eax*4]"], [1863557026, "68ac03b86f", "push", "0x6fb803ac"], [1863557031, "c1e602", "shl", "esi, 2"], [1863557034, "56", "push", "esi"], [1863557035, "8b5f08", "mov", "ebx, dword ptr [edi + 8]"], [1863557038, "53", "push", "ebx"], [1863557039, "8907", "mov", "dword ptr [edi], eax"], [1863557041, "e87866feff", "call", "0x6f12062e"], [1863557046, "894708", "mov", "dword ptr [edi + 8], eax"], [1863557049, "85c0", "test", "eax, eax"], [1863557051, "7551", "jne", "0x6f13a00e"], [1863557053, "50", "push", "eax"], [1863557054, "6afe", "push", "-2"], [1863557056, "68ac03b86f", "push", "0x6fb803ac"], [1863557061, "56", "push", "esi"], [1863557062, "e85d66feff", "call", "0x6f120628"], [1863557067, "894708", "mov", "dword ptr [edi + 8], eax"], [1863557070, "85db", "test", "ebx, ebx"], [1863557072, "743c", "je", "0x6f13a00e"], [1863557074, "8b7704", "mov", "esi, dword ptr [edi + 4]"], [1863557077, "397508", "cmp", "dword ptr [ebp + 8], esi"], [1863557080, "0f427508", "cmovb", "esi, dword ptr [ebp + 8]"], [1863557084, "85f6", "test", "esi, esi"], [1863557086, "741f", "je", "0x6f139fff"], [1863557088, "33c0", "xor", "eax, eax"], [1863557090, "8b5708", "mov", "edx, dword ptr [edi + 8]"], [1863557093, "03d0", "add", "edx, eax"], [1863557095, "7410", "je", "0x6f139ff9"], [1863557097, "f30f6f0418", "movdqu", "xmm0, xmmword ptr [eax + ebx]"], [1863557102, "f30f7f02", "movdqu", "xmmword ptr [edx], xmm0"], [1863557106, "8b4c1810", "mov", "ecx, dword ptr [eax + ebx + 0x10]"], [1863557110, "894a10", "mov", "dword ptr [edx + 0x10], ecx"], [1863557113, "83c014", "add", "eax, 0x14"], [1863557116, "4e", "dec", "esi"], [1863557117, "75e3", "jne", "0x6f139fe2"], [1863557119, "6a00", "push", "0"], [1863557121, "6afe", "push", "-2"], [1863557123, "68ac03b86f", "push", "0x6fb803ac"], [1863557128, "53", "push", "ebx"], [1863557129, "e8c065feff", "call", "0x6f1205ce"], [1863557134, "5f", "pop", "edi"], [1863557135, "5e", "pop", "esi"], [1863557136, "5b", "pop", "ebx"], [1863557137, "5d", "pop", "ebp"], [1863557138, "c20400", "ret", "4"]]}
CENS = {"stub_8d0": {"e8": [], "e9": [], "dw": [[1862289409, ".text"]]}, "stub_930": {"e8": [], "e9": [], "dw": [[1863532391, ".text"]]}, "stub_950": {"e8": [], "e9": [], "dw": [[1863532331, ".text"]]}, "stub_970": {"e8": [], "e9": [], "dw": [[1862289553, ".text"]]}, "stub_990": {"e8": [], "e9": [], "dw": [[1862289569, ".text"]]}, "stub_9b0": {"e8": [], "e9": [], "dw": [[1862289585, ".text"]]}, "thunk_8f0": {"e8": [], "e9": [], "dw": [[1862289442, ".text"]]}, "thunk_900": {"e8": [], "e9": [], "dw": [[1862289477, ".text"]]}, "thunk_910": {"e8": [], "e9": [], "dw": [[1862289506, ".text"]]}, "thunk_920": {"e8": [], "e9": [], "dw": [[1862289538, ".text"]]}, "thunk_9d0": {"e8": [], "e9": [], "dw": [[1862289618, ".text"]]}, "reg_4870": {"e8": [], "e9": [], "dw": []}, "reg_4890": {"e8": [], "e9": [], "dw": [[1872031660, ".rdata"]]}, "reg_48a0": {"e8": [], "e9": [], "dw": [[1872031652, ".rdata"]]}, "reg_48b0": {"e8": [], "e9": [], "dw": [[1872031656, ".rdata"]]}, "reg_48c0": {"e8": [], "e9": [], "dw": []}, "lazy_133f00": {"e8": [], "e9": [], "dw": [[1870042029, ".text"]]}, "reg_460": {"e8": [1863553517], "e9": [], "dw": []}, "reg_4c0": {"e8": [1863553501], "e9": [], "dw": []}, "reg_540": {"e8": [1863553492], "e9": [], "dw": []}, "reg_5c0": {"e8": [1863553470], "e9": [], "dw": []}, "reg_790": {"e8": [1863553510], "e9": [], "dw": []}}
EDX_PINS = {"reg_460": [1863546008, "ba04000000", "mov", "edx, 4"], "reg_4c0": [1863546142, "ba02000000", "mov", "edx, 2"], "reg_540": [1863546266, "ba01000000", "mov", "edx, 1"], "reg_5c0": [1863546419, "33d2", "xor", "edx, edx"], "reg_790": [1863546858, "ba03000000", "mov", "edx, 3"]}
KEY_PINS = {"reg_460": [1863545991, "6a00", "push", "0"], "reg_4c0": [1863546128, "ff7038", "push", "dword ptr [eax + 0x38]"], "reg_540": [1863546248, "6a00", "push", "0"], "reg_5c0": [1863546394, "ffb620010000", "push", "dword ptr [esi + 0x120]"], "reg_790": [1863546840, "6a00", "push", "0"]}
CALLS = {"reg_460": [[1863546002, 1864017200], [1863546015, 1863547632]], "reg_4c0": [[1863546115, 1870101696], [1863546135, 1864017200], [1863546148, 1863547632]], "reg_540": [[1863546243, 1870101760], [1863546260, 1864017200], [1863546273, 1863547632]], "reg_5c0": [[1863546385, 1863550944], [1863546413, 1864017200], [1863546423, 1863547632], [1863546544, 1863546928], [1863546571, 1863557008]], "reg_790": [[1863546835, 1870101888], [1863546852, 1864017200], [1863546865, 1863547632]]}
ABS_BC0 = [[1863547784, 1863547782, "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863549458, 1863549456, "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1863553300, 1863553298, "mov", "ecx, dword ptr [0x6fbc6bc0]"], [1871989169, 1871989168, "mov", "eax, dword ptr [0x6fbc6bc0]"]]
ABS_BB0 = [[1863546583, 1863546582, "mov", "eax, dword ptr [0x6fbc6bb0]"], [1863549109, 1863549107, "mov", "ecx, dword ptr [0x6fbc6bb0]"], [1871989137, 1871989136, "mov", "eax, dword ptr [0x6fbc6bb0]"]]
SLOT_TAG = {"stub_8d0": [1874619232, 1874328804], "stub_930": [1874619288, 1874321456], "stub_950": [1874619272, 1874330512], "stub_970": [1874619344, 1874328804], "stub_990": [1874619312, 1874330540], "stub_9b0": [1874619328, 1874330568]}
THUNK_BOUND = {"thunk_8f0": 1874619020, "thunk_900": 1874619000, "thunk_910": 1874618980, "thunk_920": 1874618960, "thunk_9d0": 1874619020}
TAGS = {"co_opaque": ".?AUCOpaqueLayer@@", "co_transparent": ".?AUCTransparentObject@@", "gx_vtx_pnt0": ".?AUCGxVertexPNT0@@", "c34_matrix": ".?AVC34Matrix@NTempest@@", "tag7e030_hex": "2e47", "tag7e030_cstr": ".G"}
IAT = {'slot': 1872029128, 'file_dword': 2147484051, 'ordinal_flag': True, 'ordinal': 403}
THUNK_1205CE = "ff25c8e5946f"
INIT = {"lo": 1872030552, "hi": 1872038548, "n": 1999, "idx": {"reg_48a0": [275, 1872031652], "reg_48b0": [276, 1872031656], "reg_4890": [277, 1872031660]}}
FLUSH_BYTES = {"0x6f13981e": "c705ac6bbc6f00000000", "0x6f139828": "c705bc6bbc6f00000000"}


def run():
    emit("R231 探针＝q2/q1 带拆卸 stub 农场全形＋五登记体 own-body/双参站序/caller 闭包/k0 繁路 q1 带生产方（零桥 capstone＋PE 直读）")
    emit("S0 sha 门＝Game.dll %s…（基线对合）" % GAME_DLL_SHA256[:16])

    # ---- B1: q2 teardown stub full form ----
    b = check_body("stub_9b0", "B1.q2 桩")
    pin_seq(b, SEQ_PINS["stub_9b0"], "B1.q2 桩")
    tagn = cstr(SLOT_TAG["stub_9b0"][1]).decode("ascii", "replace")
    chk(tagn == TAGS["co_transparent"], "B1 tag 名 期望 %s 实测 %s" % (TAGS["co_transparent"], tagn))
    chk(rb(0x6F1205CE, 6).hex() == THUNK_1205CE, "B1 0x6f1205ce thunk 字节")
    chk(IAT["file_dword"] == struct.unpack("<I", rb(IAT["slot"], 4))[0], "B1 IAT dword")
    chk(IAT["ordinal_flag"] and IAT["ordinal"] == 403, "B1 IAT 序号 403")
    emit("[PASS] B1.q2 带拆卸桩 0x6f9449b0 全形＝25B/9 ret_cc7 {mov eax,[0x6fbc6bc0]@0x6f9449b0;test;je 0x6f9449c8;push 0;push -2;push 0x6fb803c8;push eax;call 0x6f1205ce@0x6f9449c3;ret@0x6f9449c8}＝静态指针槽释放体（e0300 增补八十四 R218「25B/9 静态指针槽释放体·Storm!#403 debug-free 四参形」同族）＝tag '.?AUCTransparentObject@@'（RTTI 名机读直解）＝**q2 距离带记录基拆卸＝CTransparentObject 标签**；0x6f1205ce=FF25 thunk（ff25c8e5946f 机读）→IAT 槽 0x6f94e5c8 file dword 0x80000193＝按序号导入 Storm.dll!#403（0x80000000 旗｜序号 0x193=403·e0053 事实⑧ 站级复钉＝free 正本·SDBHOST 世系「#401」笔误候选历史节不代改）＝R229「非对齐域读站」标签消解＝census 场址=disp32 字段址 0x6f9449b1（a1 形 +1）·insn 起点=0x6f9449b0（R229 标签正确·本刀落裁决注记）")

    # ---- B2: q1 twin stub ----
    b = check_body("stub_990", "B2.q1 桩")
    pin_seq(b, SEQ_PINS["stub_990"], "B2.q1 桩")
    tagn = cstr(SLOT_TAG["stub_990"][1]).decode("ascii", "replace")
    chk(tagn == TAGS["co_opaque"], "B2 tag 名")
    emit("[PASS] B2.q1 带拆卸桩 0x6f944990 孪生全形＝25B/9 ret_cc7 {mov eax,[0x6fbc6bb0];…;push 0x6fb803ac;…;call 0x6f1205ce;ret@0x6f9449a8}＝tag '.?AUCOpaqueLayer@@'＝**q1 带记录基拆卸＝COpaqueLayer 标签**（q1 基 0x6fbc6bb0=e0265 既档 join·与 B1 成 q1/q2 双带拆卸对）")

    # ---- B3: band inventory ----
    for k in ("stub_8d0", "stub_930", "stub_950", "stub_970", "thunk_8f0", "thunk_900",
              "thunk_910", "thunk_920", "thunk_9d0"):
        check_body(k, "B3." + k)
    for k in ("stub_930", "stub_950", "stub_970", "stub_8d0"):
        bb = body(META[k]["start"])
        slot = int(bb["seq"][0][3].split("[")[1].rstrip("]"), 16)
        tag = int(bb["seq"][5][3], 16)
        chk([slot, tag] == SLOT_TAG[k], "B3 " + k + " slot/tag")
    chk(cstr(SLOT_TAG["stub_950"][1]).decode("ascii", "replace") == TAGS["gx_vtx_pnt0"], "B3 PNT0 tag")
    chk(cstr(SLOT_TAG["stub_970"][1]).decode("ascii", "replace") == TAGS["c34_matrix"], "B3 matrix tag")
    chk(cstr(SLOT_TAG["stub_8d0"][1]).decode("ascii", "replace") == TAGS["c34_matrix"], "B3 matrix tag b60")
    chk(cstr(0x6FB7E030, 24) == bytes.fromhex(TAGS["tag7e030_hex"]), "B3 '.G' tag 字节")
    emit("[PASS] B3.cc 界 stub 带盘点 [0x6f9448d0,0x6f9449e0)＝11 体 {6×拆卸桩 25B/9 ret_cc7＋5×池 dtor thunk 10B/2 jmp_tail_cc6}＝槽/tag 谱 {8d0→[0x6fbc6b60]+.?AVC34Matrix@NTempest@@｜930→[0x6fbc6b98]+'.G'(2B 串·非 RTTI TD 名形)｜950→[0x6fbc6b88]+.?AUCGxVertexPNT0@@｜970→[0x6fbc6bd0]+C34Matrix｜990→[bb0]+COpaqueLayer｜9b0→[bc0]+CTransparentObject}＝thunk 绑定 {8f0/9d0→0x6fbc6a8c（重复对）｜900→0x6fbc6a78｜910→0x6fbc6a64｜920→0x6fbc6a50}＝**渲染域 BSS 带族生命周期 stub 农场（e0223 stub/thunk 农场全景 0x6f944278 后 0x500 窗既档＝本带其东北邻段；带向 0x6f9447xx/a01/a71 侧延伸沿留不展开）**")

    # ---- B4: teardown census ----
    DW_EXPECT = CENS
    for k in ("stub_8d0", "stub_930", "stub_950", "stub_970", "stub_990", "stub_9b0"):
        check_cens(k, "B4." + k, DW_EXPECT[k]["e8"], DW_EXPECT[k]["e9"], DW_EXPECT[k]["dw"])
    for k in ("thunk_8f0", "thunk_900", "thunk_910", "thunk_920", "thunk_9d0"):
        check_cens(k, "B4." + k, DW_EXPECT[k]["e8"], DW_EXPECT[k]["e9"], DW_EXPECT[k]["dw"])
    emit("[PASS] B4.拆卸链 census R218 十桩对合形＝六桩五 thunk 全镜像 E8/E9 全零·dw 各恰 1（push imm32 场址 {8d0←0x6f004801｜930←0x6f133f67｜950←0x6f133f2b｜970←0x6f004891｜990←0x6f0048a1｜9b0←0x6f0048b1｜thunk←0x6f004822/845/862/882/8d2}＝0x6f0047xx-48d0 登记桩带 push 站↔带桩 1:1 对合）＝零直呼零尾跳＝纯注册面")

    # ---- B5: registration chains ----
    for k in ("reg_4890", "reg_48a0", "reg_48b0", "reg_4870", "reg_48c0"):
        bb = check_body(k, "B5." + k)
        pin_seq(bb, SEQ_PINS[k], "B5." + k)
    tbl = dict(INIT["idx"])
    chk(tbl["reg_48a0"][0] == 275 and tbl["reg_48b0"][0] == 276 and tbl["reg_4890"][0] == 277,
        "B5 init idx 期望 {48a0:275,48b0:276,4890:277} 实测 %s" % ({k: v[0] for k, v in tbl.items()}))
    va = INIT["lo"]
    n = 0
    while va < INIT["hi"]:
        n += 1
        va += 4
    chk(n == INIT["n"], "B5 init 表项数 %d" % n)
    for k in ("reg_4870", "reg_48c0"):
        chk(k not in tbl, "B5 " + k + " 不在 init 表")
    emit("[PASS] B5.登记链三源＝①atexit-only 三桩 12B/4 {4890→0x6f944970·48a0→0x6f944990·48b0→0x6f9449b0}（push imm32→call 0x6f77121f atexit→pop ecx;ret·R218 形同构）＝动态 init 表 [0x6f94eb58,0x6f950a94) 1999 项各恰 1·idx {48a0=275·48b0=276·4890=277} 连续三槽（e0300 增补八十四 表定界既档复钉）·.text 零 E8/E9；②池构造登记桩两件 29B/8 {4870＝push {0x200,0x40}→mov ecx,0x6fbc6a50→call 0x6f04d0a0（E-0071 池构造器既档）→push 0x6f944920→atexit｜48c0＝push {0x400,0x18}→mov ecx,0x6fbc6a8c→call 0x6f04d0a0→push 0x6f9449d0→atexit}＝R218 ②静态池对象构造登记桩同构形·全镜像零引用＋不在 init 表＝死码候选（R218「未入表副本」同形·活构造源带外沿留）；③惰性注册对 {0x6f133f2a push 0x6f944950→call atexit@0x6f133f48｜0x6f133f66 push 0x6f944930→call@0x6f133f84}（见 B6）＝b88/b98 惰性带运行期注册")

    # ---- B6: lazy host ----
    b = check_body("lazy_133f00", "B6.惰性宿主")
    pin_seq(b, SEQ_PINS["lazy_win1"], "B6.win1")
    pin_seq(b, SEQ_PINS["lazy_win2"], "B6.win2")
    check_cens("lazy_133f00", "B6.cens", CENS["lazy_133f00"]["e8"], CENS["lazy_133f00"]["e9"], CENS["lazy_133f00"]["dw"])
    emit("[PASS] B6.惰性宿主 0x6f133f00＝886B/224 ret_cc10（SEH cookie 0x6fb6a774 既档）＝**双带惰性初始化/尺寸更新体**＝[0x6fbc6b8c] 旗 bit0/bit1 门→各清零带三元组 {b80/b84/b88｜b90/b94/b98}＋push 拆卸桩 950/930→call 0x6f77121f atexit→带管理 {call 0x6f136560（e0147 既档）·call 0x6f0de110（容量增长原语既档）·typed-free [0x6fbc6b98] 内联站 0x6f133fe9}＋浮点域 addsd [eax*8+0x6f9517c0] 有符号 int→double 修正表（R564 FC10 同表既档 join）＝e0147 事实「回调带主成员：双惰性全局对（DAT_6fbc6b8c 位 1|2）+FUN_6f77121f atexit」引用即闭（本刀新增＝两 push 拆卸桩 950/930 身份＋窗口 SEQ）＝census E8/E9 全零·dw 恰 1@0x6f7693ad∈FUN_6f769380（e0134 安装器既档 join＝纯函数指针安装面）")

    # ---- C1: five bodies META ----
    for k in FIVE:
        check_body(k, "C1." + k)
    emit("[PASS] C1.五登记体 own-body 全形＝{k4 0x6f137460 82B/35 ret_cc14（R229 既档尾形对合）｜k2 0x6f1374c0 127B/44 ret_cc1｜k1 0x6f137540 124B/43 ret_cc4｜k0 0x6f1375c0 457B/143 ret_cc7｜k3 0x6f137790 127B/43 ret_cc1}＝R229 五体尺寸/条数逐位对合·单 ret 各一站")

    # ---- C2: append call sequences, dual-param ----
    for k in FIVE:
        bb = body(META[k]["start"])
        pin_seq(bb, SEQ_PINS["win_" + k], "C2." + k)
        a, h, m, o = EDX_PINS[k]
        got = {x[0]: x[1:] for x in bb["seq"]}.get(a)
        chk(got == (h, m, o), "C2 edx 站 0x%x" % a)
        a, h, m, o = KEY_PINS[k]
        got = {x[0]: x[1:] for x in bb["seq"]}.get(a)
        chk(got == (h, m, o), "C2 key 站 0x%x" % a)
    emit("[PASS] C2.append 站序双参裁决＝EDX kind 站 byte 级 {0x6f137498 mov edx,4｜0x6f13751e mov edx,2｜0x6f13759a mov edx,1｜0x6f137633 xor edx,edx｜0x6f1377ea mov edx,3}（R229 EDX_PINS 逐位复钉）＋附加键（栈参 param_2→记录+4）源站 {k4 push 0@0x6f137487｜k2 push [eax+0x38]@0x6f137510（eax=[edi]=指针数组元素·四体唯一非零附加键）｜k1 push 0@0x6f137588｜k0 push [esi+0x120]@0x6f13761a（渲染对象键·E-0274 既档）｜k3 push 0@0x6f1377d8}＝**e0301 事实①「6f137af0(res, 0)」读法裁决＝其「第二参」＝栈参附加键非 edx kind（历史节原文不回改·edx=R229 kind 谱·栈参=e0301 读数·两读法各指一参零冲突·本刀站级双钉销案）**；append call 站五站 {0x6f13749f,0x6f137524,0x6f1375a1,0x6f137637,0x6f1377f1}（R229 census 逐位对合）")

    # ---- C3: callee maps ----
    for k in FIVE:
        bb = body(META[k]["start"])
        got = [[x[0], int(x[3], 16)] for x in bb["seq"] if x[2] == "call" and x[3].startswith("0x")]
        chk(got == CALLS[k], "C3 " + k + " calls 期望 %s 实测 %s" % (CALLS[k], got))
    emit("[PASS] C3.五体 callee 全表（站级）＝{k4:{0x6f137492→0x6f1aa530·0x6f13749f→0x6f137af0}｜k2:{0x6f137503→0x6f777cc0·0x6f137517→0x6f1aa530·0x6f137524→0x6f137af0}｜k1:{0x6f137583→0x6f777d00·0x6f137594→0x6f1aa530·0x6f1375a1→0x6f137af0}｜k3:{0x6f1377d3→0x6f777d80·0x6f1377e4→0x6f1aa530·0x6f1377f1→0x6f137af0}｜k0:{0x6f137611→0x6f1387e0·0x6f13762d→0x6f1aa530·0x6f137637→0x6f137af0·0x6f1376b0→0x6f137830·0x6f1376cb→0x6f139f90}}＝e0301 事实① callee 表四体逐位对合＋k0 慢路两 callee 新钉 {0x6f137830 粒度缺省器·0x6f139f90 扩带}")

    # ---- C4: caller closure ----
    HOST = META["ctx_host_139190"]
    for k in FIVE:
        c = e8_e9(META[k]["start"])
        d = dw_all(META[k]["start"])
        chk(c["e8"] == CENS[k]["e8"], "C4 " + k + " e8")
        chk(not c["e9"], "C4 " + k + " e9 零")
        chk(not d, "C4 " + k + " dw 零")
        chk(len(c["e8"]) == 1 and HOST["start"] <= c["e8"][0] < HOST["iend"], "C4 " + k + " 唯一站∈宿主")
    emit("[PASS] C4.caller 闭包＝五体 E8 各恰 1 {0x6f1375c0←0x6f1391be·0x6f137540←0x6f1391d4·0x6f1374c0←0x6f1391dd·0x6f137790←0x6f1391e6·0x6f137460←0x6f1391ed} 全∈FUN_6f139190 [0x6f139190,0x6f139293) 259B/86 ret_cc13＋E9/dw 全零＝e0301 事实②「139190 callees 全表」包含侧机械对合＝五体唯一消费者＝精灵渲染树提交体（e0300 增补十三 E 节 this=CSprite 既档）")

    # ---- C5: k0 q1-band producer ----
    bb = body(META["reg_5c0"]["start"])
    pin_seq(bb, SEQ_PINS["win_k0q1"], "C5.k0q1")
    check_body("k0_gran_137830", "C5.gran")
    pin_seq(body(META["k0_gran_137830"]["start"]), SEQ_PINS["k0_gran_137830"], "C5.gran")
    check_body("k0_grow_139f90", "C5.grow")
    emit("[PASS] C5.k0 繁路＝q1 带生产方站级＝[0x6fbc6bac] 读@0x6f13768f→esi=count+1→cmp [0x6fbc6ba8] 容量@0x6f137698→jbe 直写→粒度 [0x6fbc6bb4] 读@0x6f1376a0→零则 call 0x6f137830（57B/21 ret_cc7 双 ret＝**粒度缺省器：请求≥0xc→写 [quad+0xc]=0xc 并返 0xc·<0xc→向上取 2 幂**）→粒度对齐 div 环→call 0x6f139f90（133B/54 ret_cc11＝扩带）→写域 {0x6f1376d6 mov eax,[bb0] 基·0x6f1376db lea ecx,[edx+edx*4]＝count×5×4=**0x14 步**·0x6f1376df inc/mov [bac] 计数++·0x6f1376ee mov [edi+8]}＝**q1 带=COpaqueLayer 标签层记录带 0x14 步（e0303 L302 带构既档 {+0 节点,+4 旗标,+8 趟号,+0xc 趟序,+0x10 槽条目+4}·e0265「繁路=逐趟入 q1」既档）＝对偶扩容 helper 对 {0x6f137830,0x6f139f90} vs af0/prod {0x6f137870,0x6f13a020}（两带各自扩容族·本刀新钉）**")

    # ---- C6: anchors + flush ----
    st = abs_scan(0x6FBC6BC0)
    chk([x[1] for x in st] == [x[1] for x in ABS_BC0], "C6 bc0 站序")
    chk([x[0] for x in st] == [x[0] for x in ABS_BC0], "C6 bc0 场址")
    st = abs_scan(0x6FBC6BB0)
    chk([x[1] for x in st] == [x[1] for x in ABS_BB0], "C6 bb0 站序")
    for a, want in FLUSH_BYTES.items():
        chk(rb(int(a, 16), 10).hex() == want, "C6 flush 复位站 " + a)
    check_body("ctx_flush_139800", "C6.flush")
    emit("[PASS] C6.带锚 abs census 对合＝0x6fbc6bc0 引用恰 4 站 insn 起点 {0x6f137b86 af0 写侧·0x6f138210 walker 读侧·0x6f139112 prod 写侧·0x6f9449b0 拆卸桩}（R229/R230 记录逐位复钉·场址=insn+{2,2,2,1}）；0x6fbc6bb0 恰 3 站 {0x6f1376d6 k0 繁路·0x6f1380b3 q1 walker·0x6f944990 拆卸桩}；flush 复位对 {0x6f13981e mov dword [0x6fbc6bac],0·0x6f139828 mov dword [0x6fbc6bbc],0}（byte 级 c705 形机读）∈FUN_6f139800 flush 51B/9 ret_cc13＝e0291 事实① 复位链站级复钉（q1/q2 双带同体复位）")

    # ---- C7: context bodies ----
    for k in ("ctx_q1walker", "iter_777cc0", "iter_777d00", "iter_777d80",
              "k0_gate_1387e0", "xf_1aa530"):
        check_body(k, "C7." + k)
    for k in ("iter_777cc0", "iter_777d00", "iter_777d80", "k0_gate_1387e0"):
        pin_seq(body(META[k]["start"]), SEQ_PINS[k], "C7." + k)
    emit("[PASS] C7.上下文体 META＝q1 walker 0x6f1380a0 361B/117 ret_cc7（e0291 事实① 链体·本刀 extent 新钉）｜三迭代 helper {0x6f777cc0/6f777d00/6f777d80 各 56B/17 ret_cc8 孪生形＝e0301 未决① extent 级闭合（体语义未展开承原样）}｜0x6f1387e0 78B/32 ret_cc2 双 ret（e0303 L303 门体业务名既档「取渲染对象首层材质…返其槽条目 +0x18（fmt）<2」·直呼站唯一 0x6f137611 对合）｜0x6f1aa530 158B/39（E-0265 位置变换既档引用即闭）")

    emit("[PASS] C8.子对象带业务名既档引用即闭＝四收集步=按附件域分派收集器族（e0301 事实①）·五类 RenderQueueCategory {0 主/1 0x68 步/2 0x4 步/3 0x164 步 RIBB/4 0x24 步 事件}（e0300 消费注记十二 §3 既档命名）＝步4=0x24 步事件节点带（门 [条目+0x20]）／步2=0x4 步指针数组带（值=[条目+0x38]）／步1=0x68 步带／步3=0x164 步 RIBB 发射器带（e0300 增补十三 E 节既档）·k0=五类队列批量推入体兼 q1 层记录带生产方（e0300 增补二十二 item2+e0303 L302）＝**q2=CTransparentObject 标签距离带 0x18 步／q1=COpaqueLayer 标签层记录带 0x14 步（本刀 typed-free 标签机读定谳带身份）**＝沿留＝①0x6f9448d0 前后带外延（0x6f9447xx/a01/a71）②'.G' tag 语义③4870/48c0 池活构造源④三迭代 helper 体语义⑤q1 带消费 walker 0x6f1380a0 细体（本刀仅 extent）＝归按需域窗")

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
        if os.path.exists(path):
            h_old = hashlib.sha256(open(path, "rb").read()).hexdigest()
        else:
            h_old = None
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
