# probe_battle_carry15_ev.py -- BATTLE-CARRY16-EV（battle 台账 R554）零桥 capstone PE 直读取证探针
#   件名沿 battle carry 探针谱下一号（carry14 之后＝carry15）；窗名＝CARRY16（R553 沿留移交⑦②主面）。
#   面：⑦callee 五件 own-body {FUN_6f41e160／FUN_6f47faf0／FUN_6f4799e0／FUN_6f676ef0／FUN_6f656a50}＋②T1/T2 宿主语义
#     （T1 FUN_6f34d500 引用即闭＋真界勘正＋[0x6fbb828c] 半径实参走查／T2 FUN_6f5e94a0＝CAbilityManaBattery vt[50] 全转录＋真界勘正）
#     ③byref 受方读侧（soft_mul／工厂→ctor→FUN_6f046390→soft_sub 四跳链）⑤owner+0x164 槽语境＋余力仅提及族 M1–M5。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（构建器 .local/battle-carry16-ev/build_probe16.py 机械产出·SEQ 零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry15_ev.py [--write] [--check]
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry15-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


DATA = open(GAME_DLL, "rb").read()
sha = hashlib.sha256(DATA).hexdigest()
ck("P0.game_dll_sha256", sha == EXPECT_SHA256, sha)

# ============ 零桥助手（zb16 verbatim 内嵌：PE 直读／定窗解码／线性走查／三通道普查／宿主定位） ============
_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e + 6)[0]
_optsz = struct.unpack_from("<H", DATA, _e + 20)[0]
_base = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
_tbl = _e + 24 + _optsz
SECS = []
for i in range(_nsec):
    s = DATA[_tbl + 40 * i: _tbl + 40 * (i + 1)]
    SECS.append((s[0:8].rstrip(b"\0").decode("ascii", "replace"), _base + struct.unpack_from("<I", s, 12)[0],
                 struct.unpack_from("<I", s, 8)[0], struct.unpack_from("<I", s, 20)[0], struct.unpack_from("<I", s, 16)[0]))


def va2off(va):
    for _n, sva, vsize, r0, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return r0 + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off:off + n]


def sha_body(va, n):
    return hashlib.sha256(raw(va, n)).hexdigest()


TEXT = [s for s in SECS if s[0] == ".text"][0]
TEXT_VA = TEXT[1]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True

JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp", "jcxz", "jecxz", "loop", "loope", "loopne")

PUSH = set(range(0x50, 0x58))
WHT = (b"\x55\x8b\xec", b"\x8b\xff\x55", b"\x6a\xff\x68", b"\x8b\xff\x8b")


def prologue_like(b):
    """无缝界候选序言判定（扩表白名单）。b＝候选入口起 8 字节。返回形名或 None。"""
    if b[0:3] in WHT:
        return "whitelist"
    if b[0] in PUSH:
        if b[1] == 0x8B and (b[2] & 0xC0) == 0xC0 and (b[2] & 7) in (1, 2):
            return "push+mov_r,r{ecx,edx}"
        if b[1] == 0x6A and b[3:5] in (b"\x8b\xf1", b"\x8b\xf2", b"\x8b\xf9", b"\x8b\xfa", b"\x8b\xd9", b"\x8b\xda"):
            return "push+imm8+mov"
        if b[1] == 0x8B and b[2] in (0x44, 0x4C) and b[3] == 0x24:   # push; mov eax,[esp+4]
            return "push+mov_r,[esp+4]"
    if b[0:3] in (b"\x8b\x44\x24", b"\x8b\x4c\x24", b"\x8b\x54\x24", b"\x8b\x74\x24",
                  b"\x8d\x44\x24", b"\x8d\x4c\x24", b"\x8d\x54\x24") and b[3] == 0x04:
        return "mov/lea_r,[esp+4]"
    if b[0:2] in (b"\x83\xec", b"\x81\xec"):
        return "sub_esp"
    if b[0] in (0xB9, 0x68, 0xB8, 0x6A):
        return "imm_head"
    return None


def walk(start, maxn=6000):
    """线性解码走查（zb15.walk 同规则＋扩表无缝界）。返回 (seq, end, kind, notes)。
    seq 元组＝(hex(addr), bytes.hex(), mnemonic, op_str)。"""
    seq = []
    va = start
    notes = []
    indirect = False
    while True:
        b = raw(va, 16)
        if b is None or len(b) < 1:
            return seq, va, "oob", notes
        if b[0] == 0xCC:
            return seq, va, "hit_cc", notes
        try:
            ins = next(MD.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", notes
        seq.append((hex(ins.address), ins.bytes.hex(), ins.mnemonic, ins.op_str))
        size = ins.size
        nxt = va + size
        if ins.mnemonic == "jmp" and not ins.op_str.startswith("0x"):
            indirect = True
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = raw(nxt, 1)
            cc = 0
            while nb == b"\xcc":
                cc += 1
                nb = raw(nxt + cc, 1)
            ok = True
            for (a, hx, mn, ops) in seq:
                if mn in JCC and ops.startswith("0x"):
                    t = int(ops, 16)
                    if not (start <= t < nxt):
                        if not (mn == "jmp" and int(a, 16) + len(hx) // 2 == nxt):
                            ok = False
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, notes
                if external and ok:
                    return seq, nxt, "jmp_tail_seamless", notes
                notes.append("jmp@%s internal/unresolved, continue" % hex(ins.address))
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, notes
            nb8 = raw(nxt, 8) or b""
            pl = prologue_like(nb8)
            if ok and pl is not None and not indirect:
                notes.append("seamless-prologue:%s@%s" % (pl, hex(nxt)))
                return seq, nxt, "ret_seamless_prologue", notes
            if not ok:
                notes.append("ret@%s targets beyond, continue" % hex(ins.address))
            elif indirect:
                notes.append("ret@%s no pad, prologue-like=%s but body has indirect jmp, continue" % (hex(ins.address), pl))
            else:
                notes.append("ret@%s no pad, prologue inconclusive (%s), continue" % (hex(ins.address), pl))
            va = nxt
            continue
        va = nxt
        if len(seq) > maxn:
            return seq, va, "too_long", notes


def census(target):
    """三通道普查：.text 全节 E8/E9 rel32 命中＋全节 dword 场。返回 (stations[(va,'E8'|'E9')], dwords[(va,sec)])"""
    tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
    st = []
    for op in (b"\xe8", b"\xe9"):
        i = 0
        while True:
            i = tb.find(op, i)
            if i < 0:
                break
            rel = struct.unpack_from("<i", tb, i + 1)[0]
            if TEXT_VA + i + 5 + rel == target:
                st.append((TEXT_VA + i, "E8" if op == b"\xe8" else "E9"))
            i += 1
    dws = []
    for (_n, sva, vsize, r0, rsize) in SECS:
        if r0 == 0 or rsize == 0:
            continue
        blob = DATA[r0:r0 + rsize]
        j = 0
        tgt = struct.pack("<I", target)
        while True:
            j = blob.find(tgt, j)
            if j < 0:
                break
            dws.append((sva + j, _n))
            j += 1
    return st, dws


def tail_cc(end):
    cc = 0
    while raw(end + cc, 1) == b"\xcc":
        cc += 1
    return cc


def cc_run_before(entry):
    n = 0
    while raw(entry - 1 - n, 1) == b"\xcc":
        n += 1
    return n, (raw(entry - n - 3, 3) or b"").hex()


def tail_term_before(entry):
    """无缝入口界核验：entry 前一字节起是否为 ret / ret imm16 / jmp rel32 终止形。返回形名或 None。"""
    if raw(entry - 1, 1) == b"\xc3":
        return "ret"
    if raw(entry - 3, 1) == b"\xc2":
        return "ret_imm16"
    if raw(entry - 5, 1) == b"\xe9":
        return "jmp_rel32"
    if raw(entry - 2, 1) == b"\xeb":
        return "jmp_rel8"
    return None


def cand_starts(station, window=0x2000):
    """station 前 window 内全部候选入口：cc-run 后位＋55 8b ec 位（升序）。"""
    starts = set()
    lo = station - window
    p = station - 1
    while p > lo:
        if raw(p, 1) == b"\xcc":
            q = p
            while q > lo and raw(q - 1, 1) == b"\xcc":
                q -= 1
            starts.add(p + 1)
            p = q - 1
        else:
            p -= 1
    for c in range(lo, station):
        if raw(c, 3) == b"\x55\x8b\xec":
            starts.add(c)
    return sorted(starts)


def _mk(s, end, seq, kind, notes, n, pre, known):
    is55 = raw(s, 3) == b"\x55\x8b\xec"
    how = ("known" if (known and known[0] == s) else
           ("padded55" if (is55 and n) else ("seamless55" if is55 else ("ccrun" if n else "seamless"))))
    return dict(host=s, end=end, cnt=len(seq), kind=kind, how=how, pre=pre, boundary=True,
                sha=sha_body(s, end - s), head=seq[:3], notes=notes, seq=seq)


def decomp(va, n):
    """定窗线性解码：返回 [(hex(addr), bytes.hex(), mnemonic, op_str)]。"""
    off = va2off(va)
    return [(hex(i.address), i.bytes.hex(), i.mnemonic, i.op_str) for i in MD.disasm(DATA[off:off + n], va)]


def calls_in(seq):
    """E8/E9 直调/直跳目标表：[(站址, 'call'|'jmp', 目标)]。"""
    out = []
    for (a, hx, mn, ops) in seq:
        if mn in ("call", "jmp") and ops.startswith("0x") and hx[:2] in ("e8", "e9"):
            out.append((int(a, 16), mn, int(ops, 16)))
    return out


def host_of2(station, known=None):
    """宿主定位（zb15.host_of2 同规则）：候选起点升序逐一 walk，取最早「入口界确证∧含站∧站在指令边界」的候选。
    known＝dict name->(entry,end) 已钉 extent 表（先验命中直接核验）。"""
    if known:
        for _n, (a, b) in known.items():
            if a <= station < b:
                seq = decomp(a, b - a)
                if any(int(x[0], 16) <= station < int(x[0], 16) + len(x[1]) // 2 for x in seq):
                    return dict(host=a, end=b, cnt=len(seq), kind="known", how="known", pre=None, boundary=True,
                                sha=sha_body(a, b - a), head=seq[:3], notes=[], seq=seq)
    cands = list(cand_starts(station))
    walks = {}
    fallback = []
    idx = 0
    while idx < len(cands):
        s = cands[idx]
        n = cc_run_before(s)[0]
        earlier_ends = [walks[c][0] for c in cands[:idx] if c in walks]
        if not earlier_ends:
            entry_state = None
            pre = ("cc%d" % n) if n else "seamless"
        elif n:
            entry_state = (s - n) in earlier_ends
            pre = "cc%d%s" % (n, ":confirmed" if entry_state else ":UNCONFIRMED")
        else:
            tt = tail_term_before(s)
            entry_state = (tt is not None) and (s in earlier_ends)
            pre = "seamless:%s%s" % (tt, ":confirmed" if entry_state else ":UNCONFIRMED")
        seq, end, kind, notes = walk(s)
        walks[s] = (end, kind)
        # 无缝链：walk 停于「ret 后零垫＋序言形」＝该终点即非 55 序言函数入口候选（lesson SDBHOST10 ③ 族）——并入候选表
        if kind == "ret_seamless_prologue" and s < end <= station and end not in cands:
            j = idx + 1
            while j < len(cands) and cands[j] < end:
                j += 1
            cands.insert(j, end)
        boundary = any(int(a, 16) <= station < int(a, 16) + len(hx) // 2 for (a, hx, mn, ops) in seq)
        if seq and s <= station < end and boundary:
            if entry_state is True:
                return _mk(s, end, seq, kind, notes, n, pre, None)
            clean = not any(("inconclusive" in x) or ("indirect jmp" in x) or ("targets beyond" in x) for x in notes)
            fallback.append((s, pre, seq, end, kind, notes, n, clean))
        idx += 1
    if fallback:
        s, pre, seq, end, kind, notes, n, clean = fallback[0]
        if not clean:
            pre = pre + ":CROSSES-SEAM"
        return _mk(s, end, seq, kind, notes, n, pre, None)
    return None



def mnops(seq):
    return "|".join(m + ((" " + o) if o else "") for (a, h, m, o) in seq)


def cstr(va, n=80):
    b = raw(va, n) or b""
    i = b.find(bytes.fromhex("00"))
    return (b if i < 0 else b[:i]).decode("ascii", "replace")


u32 = lambda va: struct.unpack("<I", raw(va, 4))[0]

# ============ 机械注入表（生成期自 Game.dll 现读） ============
KNOWN = {
    'A1': (0x6f5dd920, 0x6f5dd9f0),
    'A2': (0x6f5dd9f0, 0x6f5dda68),
    'B': (0x6f47fb50, 0x6f47fd7b),
    'C': (0x6f476cc0, 0x6f476f7b),
    'D': (0x6f8a58c0, 0x6f8a5aab),
    'E1': (0x6f673b30, 0x6f673c24),
    'E2': (0x6f660a00, 0x6f660a27),
    'XH': (0x6f479a60, 0x6f479aed),
    'H1': (0x6f47ff50, 0x6f4809fb),
    'FUN_6f477a50': (0x6f477a50, 0x6f477e44),
    'FUN_6f47f380': (0x6f47f380, 0x6f47f805),
    'K3R550': (0x6f480a00, 0x6f480c70),
    'K2R550': (0x6f480c70, 0x6f480ddc),
    'FUN_6f475eb0': (0x6f475eb0, 0x6f4763ec),
    'FUN_6f4768c0': (0x6f4768c0, 0x6f476aad),
    'C1': (0x6f4782c0, 0x6f478458),
    'FUN_6f672d60': (0x6f672d60, 0x6f672fe8),
    'FUN_6f8aca10': (0x6f8aca10, 0x6f8ace4c),
    'FUN_6f5dda70': (0x6f5dda70, 0x6f5ddd36),
    'K1': (0x6f41e160, 0x6f41e168),
    'K1t': (0x6f0310b0, 0x6f0310cc),
    'K2': (0x6f47faf0, 0x6f47fb2f),
    'K2a': (0x6f479c00, 0x6f479c4d),
    'K3': (0x6f4799e0, 0x6f479a45),
    'K4': (0x6f676ef0, 0x6f676ef3),
    'K5': (0x6f656a50, 0x6f656a71),
    'T2': (0x6f5e94a0, 0x6f5e9550),
    'T2n': (0x6f5e9550, 0x6f5e956b),
    'T1n': (0x6f34d850, 0x6f34d867),
    'M1': (0x6f46f440, 0x6f46f56c),
    'M2': (0x6f4f7b30, 0x6f4f7b36),
    'M3': (0x6f5a41e0, 0x6f5a4239),
    'T1': (0x6f34d500, 0x6f34d850),
    'M4': (0x6f597800, 0x6f597896),
    'M5': (0x6f667100, 0x6f66717e),
    'R2': (0x6f03ee40, 0x6f03eebc),
    'CTOR': (0x6f045f20, 0x6f045f75),
    'CT3': (0x6f046390, 0x6f046407),
    'SMUL': (0x6f0527e0, 0x6f0528ab),
    'FTOL': (0x6f052f30, 0x6f052f79),
}
# name: (entry, end, bytes, cnt, sha256, tail_cc, tail_next3, pre_cc, pre_next3, walk_end, walk_kind)
BODY = {
    'K1': (0x6f41e160, 0x6f41e168, 8, 2, '65274799cacebbd6499734c0bc41fea3f972d095cbd43385222a3a626da9b3b5', 8, '558bec', 14, 'c20400', 0x6f41e168, 'jmp_tail_cc8'),
    'K1t': (0x6f0310b0, 0x6f0310cc, 28, 10, '4c456cd9ad801a74c3fa23400fdc0ee164c1166844550be4106ffb025521fa70', 4, '558bec', 14, 'e55dc3', 0x6f0310cc, 'ret_cc4'),
    'K2': (0x6f47faf0, 0x6f47fb2f, 63, 24, '627d4b22cd09270224ae98a380fd0a8f56e1a487a29d0caa1c6c7d509953580e', 1, '816120', 10, 'c20800', 0x6f47fb2f, 'ret_cc1'),
    'K2a': (0x6f479c00, 0x6f479c4d, 77, 27, '30dfea8d1f549086f13b40bc8922a60793abe720d2855237f8007ef5201cf2ba', 3, '8b01c3', 6, 'bcffc3', 0x6f479c4d, 'ret_cc3'),
    'K3': (0x6f4799e0, 0x6f479a45, 101, 38, 'c07a0c1462e167877c5dec0c741a32974904a1a4128ff664ad1a5ae1d891bfb1', 11, '816120', 1, 'bdffc3', 0x6f479a45, 'ret_cc11'),
    'K4': (0x6f676ef0, 0x6f676ef3, 3, 1, 'e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99', 13, '538b1d', 13, 'c20400', 0x6f676ef3, 'ret_cc13'),
    'K5': (0x6f656a50, 0x6f656a71, 33, 10, 'db43011a835a9c1a8e976de9de0d225a2988655030257f4f0c4bdc877b6e15c9', 15, '836120', 8, '00bfc3', 0x6f656a71, 'ret_cc15'),
    'T2': (0x6f5e94a0, 0x6f5e9550, 176, 61, '4bcd9cf2fac19157e8d17d7bd4e72bbb8e607b9ee7152ab0629b2957142d5709', 0, '6a006a', 7, 'e55dc3', 0x6f5e9550, 'ret_seamless_prologue'),
    'T2n': (0x6f5e9550, 0x6f5e956b, 27, 8, 'c2257ef63af8bc8fb94eac69e2ac59a1c9a80d35c0046903aeb0d6a6572bdeec', 5, '558bec', 0, 'e55dc3', 0x6f5e956b, 'ret_cc5'),
    'T1n': (0x6f34d850, 0x6f34d867, 23, 9, '774e448bcfd952d2a3e191eb2cc572272e921970ce1564f8c46f51f932c9141f', 9, '565268', 0, 'c20400', 0x6f34d867, 'ret_cc9'),
    'M1': (0x6f46f440, 0x6f46f56c, 300, 108, 'fd6b2fca5a9564dc04c3f59a0fd52abd4cde61895c1a947826ec641a1fee3202', 4, '558bec', 4, 'c20800', 0x6f46f56c, 'ret_cc4'),
    'M2': (0x6f4f7b30, 0x6f4f7b36, 6, 2, 'd8af297d905627069fb7bca2fcde1f41d90997782698c111df201312d2d01042', 10, 'b86f6c', 10, '5541c3', 0x6f4f7b36, 'ret_cc10'),
    'M3': (0x6f5a41e0, 0x6f5a4239, 89, 43, '378b6dcd15c14ae045dcfefebdd7ea1c3345670fdbbc3c937f56c04d9864bdd7', 7, '558bec', 7, 'c20400', 0x6f5a4239, 'ret_cc7'),
    'T1': (0x6f34d500, 0x6f34d850, 848, 261, 'bfece02712d806d5053a5839e6122227bd1fefb8226e49231675d912dc05bd07', 0, '565268', 10, 'c20400', 0x6f34d867, 'ret_cc9'),
    'M4': (0x6f597800, 0x6f597896, 150, 60, '17fb164b52d4d43f02f8e5b2cdd58a1f9a0e20c7ab005de99982c1633b96fbe1', 10, '558bec', 10, 'c20400', 0x6f597896, 'ret_cc10'),
    'M5': (0x6f667100, 0x6f66717e, 126, 49, '396e2daefbc2cc62d406a4b29de4e69ac7f99318835e606406dd11bbfaee4c23', 2, '558bec', 9, 'c20800', 0x6f66717e, 'ret_cc2'),
    'R2': (0x6f03ee40, 0x6f03eebc, 124, 45, '4cbda963446db2f83b89af47129b1a6597d70f4455a00772907a19167fde3c88', 4, '8b510c', 7, 'ff00c3', 0x6f03eebc, 'ret_cc4'),
    'CTOR': (0x6f045f20, 0x6f045f75, 85, 32, 'bb13e0a6a9cb76c57176793a90b48ad042ecb955126ba9183f494fc3e4f58335', 11, '558bec', 13, 'c20400', 0x6f045f75, 'ret_cc11'),
    'CT3': (0x6f046390, 0x6f046407, 119, 42, '0e49523ec43e37b436656283b98ef67766a3fa1748357270135877f657c2f753', 9, '558bec', 1, 'c20400', 0x6f046407, 'ret_cc9'),
    'SMUL': (0x6f0527e0, 0x6f0528ab, 203, 78, '6a25acc3738ebef14776e129dc491710fb92843947fd30b4f7754ebf8db02cb5', 5, '558bec', 2, 'c65ec3', 0x6f0528ab, 'ret_cc5'),
    'FTOL': (0x6f052f30, 0x6f052f79, 73, 31, '0c78593fb155516f6cc9f3c6d5ae697e3c6672f19d19536d6b5a5f19e67ccb5b', 7, '8b118b', 8, 'e55dc3', 0x6f052f79, 'ret_cc7'),
}
SEQ = {
    'K1': [
        ('0x6f41e160', '8b496c', 'mov', 'ecx, dword ptr [ecx + 0x6c]'),
        ('0x6f41e163', 'e9482fc1ff', 'jmp', '0x6f0310b0'),
    ],
    'K1t': [
        ('0x6f0310b0', '85c9', 'test', 'ecx, ecx'),
        ('0x6f0310b2', '7415', 'je', '0x6f0310c9'),
        ('0x6f0310b4', '81f9ff000000', 'cmp', 'ecx, 0xff'),
        ('0x6f0310ba', '770d', 'ja', '0x6f0310c9'),
        ('0x6f0310bc', '51', 'push', 'ecx'),
        ('0x6f0310bd', '8b0db05fbc6f', 'mov', 'ecx, dword ptr [0x6fbc5fb0]'),
        ('0x6f0310c3', 'e8588c0d00', 'call', '0x6f109d20'),
        ('0x6f0310c8', 'c3', 'ret', ''),
        ('0x6f0310c9', '33c0', 'xor', 'eax, eax'),
        ('0x6f0310cb', 'c3', 'ret', ''),
    ],
    'K2': [
        ('0x6f47faf0', '55', 'push', 'ebp'),
        ('0x6f47faf1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f47faf3', '837d0800', 'cmp', 'dword ptr [ebp + 8], 0'),
        ('0x6f47faf7', '56', 'push', 'esi'),
        ('0x6f47faf8', '8bf1', 'mov', 'esi, ecx'),
        ('0x6f47fafa', '7527', 'jne', '0x6f47fb23'),
        ('0x6f47fafc', 'e8df83ffff', 'call', '0x6f477ee0'),
        ('0x6f47fb01', '85c0', 'test', 'eax, eax'),
        ('0x6f47fb03', '751e', 'jne', '0x6f47fb23'),
        ('0x6f47fb05', '50', 'push', 'eax'),
        ('0x6f47fb06', '6a01', 'push', '1'),
        ('0x6f47fb08', '56', 'push', 'esi'),
        ('0x6f47fb09', '68ad010d00', 'push', '0xd01ad'),
        ('0x6f47fb0e', '68f879be6f', 'push', '0x6fbe79f8'),
        ('0x6f47fb13', '8d8e80020000', 'lea', 'ecx, [esi + 0x280]'),
        ('0x6f47fb19', 'e8e23bbcff', 'call', '0x6f043700'),
        ('0x6f47fb1e', '5e', 'pop', 'esi'),
        ('0x6f47fb1f', '5d', 'pop', 'ebp'),
        ('0x6f47fb20', 'c20400', 'ret', '4'),
        ('0x6f47fb23', '8bce', 'mov', 'ecx, esi'),
        ('0x6f47fb25', 'e8d6a0ffff', 'call', '0x6f479c00'),
        ('0x6f47fb2a', '5e', 'pop', 'esi'),
        ('0x6f47fb2b', '5d', 'pop', 'ebp'),
        ('0x6f47fb2c', 'c20400', 'ret', '4'),
    ],
    'K2a': [
        ('0x6f479c00', '55', 'push', 'ebp'),
        ('0x6f479c01', '8bec', 'mov', 'ebp, esp'),
        ('0x6f479c03', '51', 'push', 'ecx'),
        ('0x6f479c04', '56', 'push', 'esi'),
        ('0x6f479c05', '57', 'push', 'edi'),
        ('0x6f479c06', '8bf9', 'mov', 'edi, ecx'),
        ('0x6f479c08', '814f2000040000', 'or', 'dword ptr [edi + 0x20], 0x400'),
        ('0x6f479c0f', '8d8f80020000', 'lea', 'ecx, [edi + 0x280]'),
        ('0x6f479c15', 'e8d698bcff', 'call', '0x6f0434f0'),
        ('0x6f479c1a', '6a00', 'push', '0'),
        ('0x6f479c1c', '68fce09a6f', 'push', '0x6f9ae0fc'),
        ('0x6f479c21', 'ba141b956f', 'mov', 'edx, 0x6f951b14'),
        ('0x6f479c26', '8d4dfc', 'lea', 'ecx, [ebp - 4]'),
        ('0x6f479c29', 'e88208bbff', 'call', '0x6f02a4b0'),
        ('0x6f479c2e', '6a00', 'push', '0'),
        ('0x6f479c30', '6a00', 'push', '0'),
        ('0x6f479c32', '57', 'push', 'edi'),
        ('0x6f479c33', '68ae010d00', 'push', '0xd01ae'),
        ('0x6f479c38', '8d45fc', 'lea', 'eax, [ebp - 4]'),
        ('0x6f479c3b', '50', 'push', 'eax'),
        ('0x6f479c3c', '8d8f80020000', 'lea', 'ecx, [edi + 0x280]'),
        ('0x6f479c42', 'e8b99abcff', 'call', '0x6f043700'),
        ('0x6f479c47', '5f', 'pop', 'edi'),
        ('0x6f479c48', '5e', 'pop', 'esi'),
        ('0x6f479c49', '8be5', 'mov', 'esp, ebp'),
        ('0x6f479c4b', '5d', 'pop', 'ebp'),
        ('0x6f479c4c', 'c3', 'ret', ''),
    ],
    'K3': [
        ('0x6f4799e0', '55', 'push', 'ebp'),
        ('0x6f4799e1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f4799e3', '57', 'push', 'edi'),
        ('0x6f4799e4', '8bf9', 'mov', 'edi, ecx'),
        ('0x6f4799e6', 'f7472000010000', 'test', 'dword ptr [edi + 0x20], 0x100'),
        ('0x6f4799ed', '7451', 'je', '0x6f479a40'),
        ('0x6f4799ef', '56', 'push', 'esi'),
        ('0x6f4799f0', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'),
        ('0x6f4799f3', '8bce', 'mov', 'ecx, esi'),
        ('0x6f4799f5', 'e856e31f00', 'call', '0x6f677d50'),
        ('0x6f4799fa', '6a13', 'push', '0x13'),
        ('0x6f4799fc', '8bce', 'mov', 'ecx, esi'),
        ('0x6f4799fe', 'e8bddc1f00', 'call', '0x6f6776c0'),
        ('0x6f479a03', '837d0c00', 'cmp', 'dword ptr [ebp + 0xc], 0'),
        ('0x6f479a07', '8bce', 'mov', 'ecx, esi'),
        ('0x6f479a09', '8b06', 'mov', 'eax, dword ptr [esi]'),
        ('0x6f479a0b', '6a01', 'push', '1'),
        ('0x6f479a0d', '741b', 'je', '0x6f479a2a'),
        ('0x6f479a0f', '8b8090000000', 'mov', 'eax, dword ptr [eax + 0x90]'),
        ('0x6f479a15', '6a02', 'push', '2'),
        ('0x6f479a17', '6a04', 'push', '4'),
        ('0x6f479a19', 'ffd0', 'call', 'eax'),
        ('0x6f479a1b', '816720fffeffff', 'and', 'dword ptr [edi + 0x20], 0xfffffeff'),
        ('0x6f479a22', 'ddd8', 'fstp', 'st(0)'),
        ('0x6f479a24', '5e', 'pop', 'esi'),
        ('0x6f479a25', '5f', 'pop', 'edi'),
        ('0x6f479a26', '5d', 'pop', 'ebp'),
        ('0x6f479a27', 'c20800', 'ret', '8'),
        ('0x6f479a2a', '8b808c000000', 'mov', 'eax, dword ptr [eax + 0x8c]'),
        ('0x6f479a30', '6a00', 'push', '0'),
        ('0x6f479a32', '6a04', 'push', '4'),
        ('0x6f479a34', 'ffd0', 'call', 'eax'),
        ('0x6f479a36', '816720fffeffff', 'and', 'dword ptr [edi + 0x20], 0xfffffeff'),
        ('0x6f479a3d', 'ddd8', 'fstp', 'st(0)'),
        ('0x6f479a3f', '5e', 'pop', 'esi'),
        ('0x6f479a40', '5f', 'pop', 'edi'),
        ('0x6f479a41', '5d', 'pop', 'ebp'),
        ('0x6f479a42', 'c20800', 'ret', '8'),
    ],
    'K4': [
        ('0x6f676ef0', 'c20400', 'ret', '4'),
    ],
    'K5': [
        ('0x6f656a50', '8b81a0010000', 'mov', 'eax, dword ptr [ecx + 0x1a0]'),
        ('0x6f656a56', '81c19c010000', 'add', 'ecx, 0x19c'),
        ('0x6f656a5c', '2301', 'and', 'eax, dword ptr [ecx]'),
        ('0x6f656a5e', '83f8ff', 'cmp', 'eax, -1'),
        ('0x6f656a61', '740d', 'je', '0x6f656a70'),
        ('0x6f656a63', 'e8e8d69eff', 'call', '0x6f044150'),
        ('0x6f656a68', '85c0', 'test', 'eax, eax'),
        ('0x6f656a6a', '7404', 'je', '0x6f656a70'),
        ('0x6f656a6c', '836020fb', 'and', 'dword ptr [eax + 0x20], 0xfffffffb'),
        ('0x6f656a70', 'c3', 'ret', ''),
    ],
    'T2': [
        ('0x6f5e94a0', '55', 'push', 'ebp'),
        ('0x6f5e94a1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f5e94a3', '6aff', 'push', '-1'),
        ('0x6f5e94a5', '68d8ca916f', 'push', '0x6f91cad8'),
        ('0x6f5e94aa', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'),
        ('0x6f5e94b0', '50', 'push', 'eax'),
        ('0x6f5e94b1', '51', 'push', 'ecx'),
        ('0x6f5e94b2', '56', 'push', 'esi'),
        ('0x6f5e94b3', '57', 'push', 'edi'),
        ('0x6f5e94b4', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'),
        ('0x6f5e94b9', '33c5', 'xor', 'eax, ebp'),
        ('0x6f5e94bb', '50', 'push', 'eax'),
        ('0x6f5e94bc', '8d45f4', 'lea', 'eax, [ebp - 0xc]'),
        ('0x6f5e94bf', '64a300000000', 'mov', 'dword ptr fs:[0], eax'),
        ('0x6f5e94c5', '8bf1', 'mov', 'esi, ecx'),
        ('0x6f5e94c7', 'e814a80200', 'call', '0x6f613ce0'),
        ('0x6f5e94cc', '8b4630', 'mov', 'eax, dword ptr [esi + 0x30]'),
        ('0x6f5e94cf', '85c0', 'test', 'eax, eax'),
        ('0x6f5e94d1', '7507', 'jne', '0x6f5e94da'),
        ('0x6f5e94d3', '8bce', 'mov', 'ecx, esi'),
        ('0x6f5e94d5', 'e806f6a4ff', 'call', '0x6f038ae0'),
        ('0x6f5e94da', '6a00', 'push', '0'),
        ('0x6f5e94dc', '56', 'push', 'esi'),
        ('0x6f5e94dd', '68dc81bb6f', 'push', '0x6fbb81dc'),
        ('0x6f5e94e2', '68aa010d00', 'push', '0xd01aa'),
        ('0x6f5e94e7', '688c82bb6f', 'push', '0x6fbb828c'),
        ('0x6f5e94ec', '8d4df0', 'lea', 'ecx, [ebp - 0x10]'),
        ('0x6f5e94ef', '51', 'push', 'ecx'),
        ('0x6f5e94f0', '8d8864010000', 'lea', 'ecx, [eax + 0x164]'),
        ('0x6f5e94f6', 'e84559a5ff', 'call', '0x6f03ee40'),
        ('0x6f5e94fb', '8bf8', 'mov', 'edi, eax'),
        ('0x6f5e94fd', '8b0f', 'mov', 'ecx, dword ptr [edi]'),
        ('0x6f5e94ff', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'),
        ('0x6f5e9506', '85c9', 'test', 'ecx, ecx'),
        ('0x6f5e9508', '7403', 'je', '0x6f5e950d'),
        ('0x6f5e950a', 'ff4104', 'inc', 'dword ptr [ecx + 4]'),
        ('0x6f5e950d', '8b8e74010000', 'mov', 'ecx, dword ptr [esi + 0x174]'),
        ('0x6f5e9513', '85c9', 'test', 'ecx, ecx'),
        ('0x6f5e9515', '7409', 'je', '0x6f5e9520'),
        ('0x6f5e9517', 'ff4904', 'dec', 'dword ptr [ecx + 4]'),
        ('0x6f5e951a', '7504', 'jne', '0x6f5e9520'),
        ('0x6f5e951c', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f5e951e', 'ff10', 'call', 'dword ptr [eax]'),
        ('0x6f5e9520', '8b4df0', 'mov', 'ecx, dword ptr [ebp - 0x10]'),
        ('0x6f5e9523', '8b07', 'mov', 'eax, dword ptr [edi]'),
        ('0x6f5e9525', '898674010000', 'mov', 'dword ptr [esi + 0x174], eax'),
        ('0x6f5e952b', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'),
        ('0x6f5e9532', '85c9', 'test', 'ecx, ecx'),
        ('0x6f5e9534', '7409', 'je', '0x6f5e953f'),
        ('0x6f5e9536', 'ff4904', 'dec', 'dword ptr [ecx + 4]'),
        ('0x6f5e9539', '7504', 'jne', '0x6f5e953f'),
        ('0x6f5e953b', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f5e953d', 'ff10', 'call', 'dword ptr [eax]'),
        ('0x6f5e953f', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'),
        ('0x6f5e9542', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'),
        ('0x6f5e9549', '59', 'pop', 'ecx'),
        ('0x6f5e954a', '5f', 'pop', 'edi'),
        ('0x6f5e954b', '5e', 'pop', 'esi'),
        ('0x6f5e954c', '8be5', 'mov', 'esp, ebp'),
        ('0x6f5e954e', '5d', 'pop', 'ebp'),
        ('0x6f5e954f', 'c3', 'ret', ''),
    ],
    'T2n': [
        ('0x6f5e9550', '6a00', 'push', '0'),
        ('0x6f5e9552', '6a01', 'push', '1'),
        ('0x6f5e9554', '51', 'push', 'ecx'),
        ('0x6f5e9555', '68bf010d00', 'push', '0xd01bf'),
        ('0x6f5e955a', '68dc81bb6f', 'push', '0x6fbb81dc'),
        ('0x6f5e955f', '81c130010000', 'add', 'ecx, 0x130'),
        ('0x6f5e9565', 'e896a1a5ff', 'call', '0x6f043700'),
        ('0x6f5e956a', 'c3', 'ret', ''),
    ],
    'T1n': [
        ('0x6f34d850', '56', 'push', 'esi'),
        ('0x6f34d851', '52', 'push', 'edx'),
        ('0x6f34d852', '686cb8986f', 'push', '0x6f98b86c'),
        ('0x6f34d857', 'ba141b956f', 'mov', 'edx, 0x6f951b14'),
        ('0x6f34d85c', '8bf1', 'mov', 'esi, ecx'),
        ('0x6f34d85e', 'e84dcccdff', 'call', '0x6f02a4b0'),
        ('0x6f34d863', '8bc6', 'mov', 'eax, esi'),
        ('0x6f34d865', '5e', 'pop', 'esi'),
        ('0x6f34d866', 'c3', 'ret', ''),
    ],
    'M1': [
        ('0x6f46f440', '55', 'push', 'ebp'),
        ('0x6f46f441', '8bec', 'mov', 'ebp, esp'),
        ('0x6f46f443', '56', 'push', 'esi'),
        ('0x6f46f444', '8b7508', 'mov', 'esi, dword ptr [ebp + 8]'),
        ('0x6f46f447', '81fe75624e41', 'cmp', 'esi, 0x414e6275'),
        ('0x6f46f44d', '7f44', 'jg', '0x6f46f493'),
        ('0x6f46f44f', '745c', 'je', '0x6f46f4ad'),
        ('0x6f46f451', '81fe75624841', 'cmp', 'esi, 0x41486275'),
        ('0x6f46f457', '7f14', 'jg', '0x6f46f46d'),
        ('0x6f46f459', '7452', 'je', '0x6f46f4ad'),
        ('0x6f46f45b', '81fe75624541', 'cmp', 'esi, 0x41456275'),
        ('0x6f46f461', '744a', 'je', '0x6f46f4ad'),
        ('0x6f46f463', '81fe75624741', 'cmp', 'esi, 0x41476275'),
        ('0x6f46f469', '7442', 'je', '0x6f46f4ad'),
        ('0x6f46f46b', 'eb62', 'jmp', '0x6f46f4cf'),
        ('0x6f46f46d', '81fe72654841', 'cmp', 'esi, 0x41486572'),
        ('0x6f46f473', '7413', 'je', '0x6f46f488'),
        ('0x6f46f475', '81fe766e4941', 'cmp', 'esi, 0x41496e76'),
        ('0x6f46f47b', '7552', 'jne', '0x6f46f4cf'),
        ('0x6f46f47d', '8b81f8010000', 'mov', 'eax, dword ptr [ecx + 0x1f8]'),
        ('0x6f46f483', '5e', 'pop', 'esi'),
        ('0x6f46f484', '5d', 'pop', 'ebp'),
        ('0x6f46f485', 'c21400', 'ret', '0x14'),
        ('0x6f46f488', '8b81f0010000', 'mov', 'eax, dword ptr [ecx + 0x1f0]'),
        ('0x6f46f48e', '5e', 'pop', 'esi'),
        ('0x6f46f48f', '5d', 'pop', 'ebp'),
        ('0x6f46f490', 'c21400', 'ret', '0x14'),
        ('0x6f46f493', '81fe6b746141', 'cmp', 'esi, 0x4161746b'),
        ('0x6f46f499', '7f28', 'jg', '0x6f46f4c3'),
        ('0x6f46f49b', '741b', 'je', '0x6f46f4b8'),
        ('0x6f46f49d', '81fe75624f41', 'cmp', 'esi, 0x414f6275'),
        ('0x6f46f4a3', '7408', 'je', '0x6f46f4ad'),
        ('0x6f46f4a5', '81fe75625541', 'cmp', 'esi, 0x41556275'),
        ('0x6f46f4ab', '7522', 'jne', '0x6f46f4cf'),
        ('0x6f46f4ad', '8b81f4010000', 'mov', 'eax, dword ptr [ecx + 0x1f4]'),
        ('0x6f46f4b3', '5e', 'pop', 'esi'),
        ('0x6f46f4b4', '5d', 'pop', 'ebp'),
        ('0x6f46f4b5', 'c21400', 'ret', '0x14'),
        ('0x6f46f4b8', '8b81e8010000', 'mov', 'eax, dword ptr [ecx + 0x1e8]'),
        ('0x6f46f4be', '5e', 'pop', 'esi'),
        ('0x6f46f4bf', '5d', 'pop', 'ebp'),
        ('0x6f46f4c0', 'c21400', 'ret', '0x14'),
        ('0x6f46f4c3', '81fe766f6d41', 'cmp', 'esi, 0x416d6f76'),
        ('0x6f46f4c9', '0f8492000000', 'je', '0x6f46f561'),
        ('0x6f46f4cf', '8b81e0010000', 'mov', 'eax, dword ptr [ecx + 0x1e0]'),
        ('0x6f46f4d5', '81c1dc010000', 'add', 'ecx, 0x1dc'),
        ('0x6f46f4db', '53', 'push', 'ebx'),
        ('0x6f46f4dc', '57', 'push', 'edi'),
        ('0x6f46f4dd', '2301', 'and', 'eax, dword ptr [ecx]'),
        ('0x6f46f4df', '83f8ff', 'cmp', 'eax, -1'),
        ('0x6f46f4e2', '746b', 'je', '0x6f46f54f'),
        ('0x6f46f4e4', 'e8674cbdff', 'call', '0x6f044150'),
        ('0x6f46f4e9', '8bf8', 'mov', 'edi, eax'),
        ('0x6f46f4eb', '85ff', 'test', 'edi, edi'),
        ('0x6f46f4ed', '7460', 'je', '0x6f46f54f'),
        ('0x6f46f4ef', '90', 'nop', ''),
        ('0x6f46f4f0', '8b4728', 'mov', 'eax, dword ptr [edi + 0x28]'),
        ('0x6f46f4f3', '8d4f24', 'lea', 'ecx, [edi + 0x24]'),
        ('0x6f46f4f6', '2301', 'and', 'eax, dword ptr [ecx]'),
        ('0x6f46f4f8', '8bdf', 'mov', 'ebx, edi'),
        ('0x6f46f4fa', '83f8ff', 'cmp', 'eax, -1'),
        ('0x6f46f4fd', '7504', 'jne', '0x6f46f503'),
        ('0x6f46f4ff', '33ff', 'xor', 'edi, edi'),
        ('0x6f46f501', 'eb07', 'jmp', '0x6f46f50a'),
        ('0x6f46f503', 'e8484cbdff', 'call', '0x6f044150'),
        ('0x6f46f508', '8bf8', 'mov', 'edi, eax'),
        ('0x6f46f50a', 'f6432020', 'test', 'byte ptr [ebx + 0x20], 0x20'),
        ('0x6f46f50e', '7406', 'je', '0x6f46f516'),
        ('0x6f46f510', '837d1800', 'cmp', 'dword ptr [ebp + 0x18], 0'),
        ('0x6f46f514', 'eb04', 'jmp', '0x6f46f51a'),
        ('0x6f46f516', '837d1400', 'cmp', 'dword ptr [ebp + 0x14], 0'),
        ('0x6f46f51a', '742f', 'je', '0x6f46f54b'),
        ('0x6f46f51c', '8b4334', 'mov', 'eax, dword ptr [ebx + 0x34]'),
        ('0x6f46f51f', '8bcb', 'mov', 'ecx, ebx'),
        ('0x6f46f521', '894508', 'mov', 'dword ptr [ebp + 8], eax'),
        ('0x6f46f524', '8b03', 'mov', 'eax, dword ptr [ebx]'),
        ('0x6f46f526', 'ff501c', 'call', 'dword ptr [eax + 0x1c]'),
        ('0x6f46f529', '837d1000', 'cmp', 'dword ptr [ebp + 0x10], 0'),
        ('0x6f46f52d', '7405', 'je', '0x6f46f534'),
        ('0x6f46f52f', '397508', 'cmp', 'dword ptr [ebp + 8], esi'),
        ('0x6f46f532', 'eb02', 'jmp', '0x6f46f536'),
        ('0x6f46f534', '3bc6', 'cmp', 'eax, esi'),
        ('0x6f46f536', '7420', 'je', '0x6f46f558'),
        ('0x6f46f538', '837d0c00', 'cmp', 'dword ptr [ebp + 0xc], 0'),
        ('0x6f46f53c', '740d', 'je', '0x6f46f54b'),
        ('0x6f46f53e', '8bd6', 'mov', 'edx, esi'),
        ('0x6f46f540', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f46f542', 'e8a906bcff', 'call', '0x6f02fbf0'),
        ('0x6f46f547', '85c0', 'test', 'eax, eax'),
        ('0x6f46f549', '750d', 'jne', '0x6f46f558'),
        ('0x6f46f54b', '85ff', 'test', 'edi, edi'),
        ('0x6f46f54d', '75a1', 'jne', '0x6f46f4f0'),
        ('0x6f46f54f', '5f', 'pop', 'edi'),
        ('0x6f46f550', '5b', 'pop', 'ebx'),
        ('0x6f46f551', '33c0', 'xor', 'eax, eax'),
        ('0x6f46f553', '5e', 'pop', 'esi'),
        ('0x6f46f554', '5d', 'pop', 'ebp'),
        ('0x6f46f555', 'c21400', 'ret', '0x14'),
        ('0x6f46f558', '5f', 'pop', 'edi'),
        ('0x6f46f559', '8bc3', 'mov', 'eax, ebx'),
        ('0x6f46f55b', '5b', 'pop', 'ebx'),
        ('0x6f46f55c', '5e', 'pop', 'esi'),
        ('0x6f46f55d', '5d', 'pop', 'ebp'),
        ('0x6f46f55e', 'c21400', 'ret', '0x14'),
        ('0x6f46f561', '8b81ec010000', 'mov', 'eax, dword ptr [ecx + 0x1ec]'),
        ('0x6f46f567', '5e', 'pop', 'esi'),
        ('0x6f46f568', '5d', 'pop', 'ebp'),
        ('0x6f46f569', 'c21400', 'ret', '0x14'),
    ],
    'M2': [
        ('0x6f4f7b30', 'b8616c7341', 'mov', 'eax, 0x41736c61'),
        ('0x6f4f7b35', 'c3', 'ret', ''),
    ],
    'M3': [
        ('0x6f5a41e0', '55', 'push', 'ebp'),
        ('0x6f5a41e1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f5a41e3', '53', 'push', 'ebx'),
        ('0x6f5a41e4', '56', 'push', 'esi'),
        ('0x6f5a41e5', '57', 'push', 'edi'),
        ('0x6f5a41e6', '8b7d08', 'mov', 'edi, dword ptr [ebp + 8]'),
        ('0x6f5a41e9', '8bd9', 'mov', 'ebx, ecx'),
        ('0x6f5a41eb', '85ff', 'test', 'edi, edi'),
        ('0x6f5a41ed', '741f', 'je', '0x6f5a420e'),
        ('0x6f5a41ef', 'e8dc330c00', 'call', '0x6f6675d0'),
        ('0x6f5a41f4', '8b17', 'mov', 'edx, dword ptr [edi]'),
        ('0x6f5a41f6', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f5a41f8', '8bf0', 'mov', 'esi, eax'),
        ('0x6f5a41fa', 'ff521c', 'call', 'dword ptr [edx + 0x1c]'),
        ('0x6f5a41fd', '8bd6', 'mov', 'edx, esi'),
        ('0x6f5a41ff', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f5a4201', 'e8eab9a8ff', 'call', '0x6f02fbf0'),
        ('0x6f5a4206', '85c0', 'test', 'eax, eax'),
        ('0x6f5a4208', '7404', 'je', '0x6f5a420e'),
        ('0x6f5a420a', '8bf7', 'mov', 'esi, edi'),
        ('0x6f5a420c', 'eb02', 'jmp', '0x6f5a4210'),
        ('0x6f5a420e', '33f6', 'xor', 'esi, esi'),
        ('0x6f5a4210', '8b0b', 'mov', 'ecx, dword ptr [ebx]'),
        ('0x6f5a4212', '3bce', 'cmp', 'ecx, esi'),
        ('0x6f5a4214', '741a', 'je', '0x6f5a4230'),
        ('0x6f5a4216', '85c9', 'test', 'ecx, ecx'),
        ('0x6f5a4218', '7409', 'je', '0x6f5a4223'),
        ('0x6f5a421a', 'ff4904', 'dec', 'dword ptr [ecx + 4]'),
        ('0x6f5a421d', '7504', 'jne', '0x6f5a4223'),
        ('0x6f5a421f', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f5a4221', 'ff10', 'call', 'dword ptr [eax]'),
        ('0x6f5a4223', '85f6', 'test', 'esi, esi'),
        ('0x6f5a4225', '7407', 'je', '0x6f5a422e'),
        ('0x6f5a4227', '85ff', 'test', 'edi, edi'),
        ('0x6f5a4229', '7403', 'je', '0x6f5a422e'),
        ('0x6f5a422b', 'ff4704', 'inc', 'dword ptr [edi + 4]'),
        ('0x6f5a422e', '8933', 'mov', 'dword ptr [ebx], esi'),
        ('0x6f5a4230', '5f', 'pop', 'edi'),
        ('0x6f5a4231', '5e', 'pop', 'esi'),
        ('0x6f5a4232', '8bc3', 'mov', 'eax, ebx'),
        ('0x6f5a4234', '5b', 'pop', 'ebx'),
        ('0x6f5a4235', '5d', 'pop', 'ebp'),
        ('0x6f5a4236', 'c20400', 'ret', '4'),
    ],
}
CENS = {
    'K1': ([(1868421719, 'E8'), (1868430674, 'E8'), (1868442272, 'E8'), (1864349796, 'E9')], []),
    'K1t': ([(1866588515, 'E9')], []),
    'K2': ([(1866952181, 'E8'), (1866966354, 'E8'), (1866988459, 'E8'), (1866994169, 'E8'), (1867577886, 'E8'), (1867602231, 'E8'), (1868063508, 'E8'), (1868643933, 'E8'), (1868745459, 'E8')], []),
    'K2a': ([(1866948719, 'E8'), (1866988325, 'E8'), (1866971407, 'E9')], []),
    'K3': ([(1866988756, 'E8'), (1866995408, 'E8')], []),
    'K4': ([(1866955430, 'E8'), (1866988831, 'E8'), (1868419426, 'E8'), (1868425822, 'E8'), (1868442691, 'E8')], []),
    'K5': ([(1868419582, 'E8'), (1869036540, 'E8')], []),
    'T2': ([], [(1873012812, '.rdata')]),
    'T2n': ([], [(1873014104, '.rdata')]),
    'T1n': ([], []),
    'M1': ([(1864212466, 'E8'), (1864214066, 'E8'), (1864227208, 'E8'), (1864233460, 'E8'), (1864261428, 'E8'), (1864262726, 'E8'), (1864262892, 'E8'), (1864263046, 'E8'), (1864266629, 'E8'), (1864314210, 'E8'), (1864314850, 'E8'), (1864326482, 'E8'), (1864331664, 'E8'), (1864334114, 'E8'), (1864344884, 'E8'), (1864345714, 'E8'), (1864345794, 'E8'), (1864346085, 'E8'), (1864346149, 'E8'), (1864347239, 'E8'), (1864347335, 'E8'), (1864347442, 'E8'), (1864347584, 'E8'), (1864347860, 'E8'), (1864349106, 'E8'), (1864349554, 'E8'), (1864349628, 'E8'), (1864349708, 'E8'), (1864349783, 'E8'), (1864349842, 'E8'), (1865746820, 'E8'), (1865746845, 'E8'), (1865900636, 'E8'), (1866013712, 'E8'), (1866048117, 'E8'), (1866079017, 'E8'), (1866102795, 'E8'), (1866112742, 'E8'), (1866112766, 'E8'), (1866112883, 'E8'), (1866112986, 'E8'), (1866113062, 'E8'), (1866113140, 'E8'), (1866113218, 'E8'), (1866113285, 'E8'), (1866113924, 'E8'), (1866114164, 'E8'), (1866116588, 'E8'), (1866117719, 'E8'), (1866117753, 'E8'), (1866120090, 'E8'), (1866125701, 'E8'), (1866125774, 'E8'), (1866125869, 'E8'), (1866125942, 'E8'), (1866126017, 'E8'), (1866126092, 'E8'), (1866126156, 'E8'), (1866133366, 'E8'), (1866151951, 'E8'), (1866154518, 'E8'), (1866159898, 'E8'), (1866174318, 'E8'), (1866175981, 'E8'), (1866190840, 'E8'), (1866191622, 'E8'), (1866300590, 'E8'), (1866300614, 'E8'), (1866300637, 'E8'), (1866306183, 'E8'), (1866308286, 'E8'), (1866310851, 'E8'), (1866311111, 'E8'), (1866311198, 'E8'), (1866312853, 'E8'), (1866322649, 'E8'), (1866322903, 'E8'), (1866323055, 'E8'), (1866323079, 'E8'), (1866323103, 'E8'), (1866323127, 'E8'), (1866323151, 'E8'), (1866323174, 'E8'), (1866323398, 'E8'), (1866330269, 'E8'), (1866330326, 'E8'), (1866330616, 'E8'), (1866331256, 'E8'), (1866331634, 'E8'), (1866333880, 'E8'), (1866335180, 'E8'), (1866335238, 'E8'), (1866336366, 'E8'), (1866337801, 'E8'), (1866338634, 'E8'), (1866340090, 'E8'), (1866340837, 'E8'), (1866340990, 'E8'), (1866341057, 'E8'), (1866341757, 'E8'), (1866341870, 'E8'), (1866342002, 'E8'), (1866353320, 'E8'), (1866354270, 'E8'), (1866366694, 'E8'), (1866375296, 'E8'), (1866375337, 'E8'), (1866375394, 'E8'), (1866375430, 'E8'), (1866375466, 'E8'), (1866375502, 'E8'), (1866375564, 'E8'), (1866375607, 'E8'), (1866378039, 'E8'), (1866378063, 'E8'), (1866378087, 'E8'), (1866378111, 'E8'), (1866378135, 'E8'), (1866378158, 'E8'), (1866381200, 'E8'), (1866381233, 'E8'), (1866381266, 'E8'), (1866381813, 'E8'), (1866381837, 'E8'), (1866381861, 'E8'), (1866381885, 'E8'), (1866381909, 'E8'), (1866381932, 'E8'), (1866382255, 'E8'), (1866383287, 'E8'), (1866383567, 'E8'), (1866392749, 'E8'), (1866392809, 'E8'), (1866393775, 'E8'), (1866393799, 'E8'), (1866393823, 'E8'), (1866393847, 'E8'), (1866393871, 'E8'), (1866393895, 'E8'), (1866393919, 'E8'), (1866393943, 'E8'), (1866394557, 'E8'), (1866394581, 'E8'), (1866394605, 'E8'), (1866394629, 'E8'), (1866394653, 'E8'), (1866394676, 'E8'), (1866397430, 'E8'), (1866401294, 'E8'), (1866426386, 'E8'), (1866426514, 'E8'), (1866437119, 'E8'), (1866437312, 'E8'), (1866461119, 'E8'), (1866461142, 'E8'), (1866461165, 'E8'), (1866485040, 'E8'), (1866486610, 'E8'), (1866489634, 'E8'), (1866494149, 'E8'), (1866498597, 'E8'), (1866501813, 'E8'), (1866513692, 'E8'), (1866515392, 'E8'), (1866515473, 'E8'), (1866515509, 'E8'), (1866515545, 'E8'), (1866515581, 'E8'), (1866515628, 'E8'), (1866541860, 'E8'), (1866542050, 'E8'), (1866543078, 'E8'), (1866543239, 'E8'), (1866544872, 'E8'), (1866545258, 'E8'), (1866546071, 'E8'), (1866546245, 'E8'), (1866546287, 'E8'), (1866546327, 'E8'), (1866546558, 'E8'), (1866550624, 'E8'), (1866553130, 'E8'), (1866556285, 'E8'), (1866556699, 'E8'), (1866557677, 'E8'), (1866560827, 'E8'), (1866561101, 'E8'), (1866561344, 'E8'), (1866566344, 'E8'), (1866566368, 'E8'), (1866566392, 'E8'), (1866566416, 'E8'), (1866566440, 'E8'), (1866566464, 'E8'), (1866566488, 'E8'), (1866566512, 'E8'), (1866566777, 'E8'), (1866568014, 'E8'), (1866570027, 'E8'), (1866570136, 'E8'), (1866572978, 'E8'), (1866574545, 'E8'), (1866574792, 'E8'), (1866582885, 'E8'), (1866583552, 'E8'), (1866584126, 'E8'), (1866584930, 'E8'), (1866585012, 'E8'), (1866586669, 'E8'), (1866914600, 'E8'), (1866914680, 'E8'), (1866916248, 'E8'), (1866917251, 'E8'), (1866917375, 'E8'), (1866923021, 'E8'), (1866923987, 'E8'), (1866927245, 'E8'), (1866930243, 'E8'), (1866930553, 'E8'), (1866930852, 'E8'), (1866930976, 'E8'), (1866931139, 'E8'), (1866965575, 'E8'), (1866971369, 'E8'), (1866972439, 'E8'), (1866990935, 'E8'), (1866991121, 'E8'), (1866991266, 'E8'), (1866991299, 'E8'), (1866991330, 'E8'), (1866991355, 'E8'), (1867101117, 'E8'), (1867101445, 'E8'), (1867101516, 'E8'), (1867101874, 'E8'), (1867102274, 'E8'), (1867102624, 'E8'), (1867102861, 'E8'), (1867103072, 'E8'), (1867103309, 'E8'), (1867103512, 'E8'), (1867103736, 'E8'), (1867103962, 'E8'), (1867104186, 'E8'), (1867104535, 'E8'), (1867105497, 'E8'), (1867105609, 'E8'), (1867105898, 'E8'), (1867106090, 'E8'), (1867106295, 'E8'), (1867106321, 'E8'), (1867106559, 'E8'), (1867106729, 'E8'), (1867107050, 'E8'), (1867107226, 'E8'), (1867107369, 'E8'), (1867108199, 'E8'), (1867111024, 'E8'), (1867118855, 'E8'), (1867119022, 'E8'), (1867121834, 'E8'), (1867122702, 'E8'), (1867122727, 'E8'), (1867122750, 'E8'), (1867122773, 'E8'), (1867125984, 'E8'), (1867126177, 'E8'), (1867126594, 'E8'), (1867127876, 'E8'), (1867129020, 'E8'), (1867164648, 'E8'), (1867164943, 'E8'), (1867165168, 'E8'), (1867165965, 'E8'), (1867168696, 'E8'), (1867169205, 'E8'), (1867169245, 'E8'), (1867171278, 'E8'), (1867171309, 'E8'), (1867172141, 'E8'), (1867172887, 'E8'), (1867174078, 'E8'), (1867174161, 'E8'), (1867177315, 'E8'), (1867178538, 'E8'), (1867178872, 'E8'), (1867179023, 'E8'), (1867180969, 'E8'), (1867181151, 'E8'), (1867181175, 'E8'), (1867182614, 'E8'), (1867182769, 'E8'), (1867184563, 'E8'), (1867185465, 'E8'), (1867185647, 'E8'), (1867187463, 'E8'), (1867225939, 'E8'), (1867245729, 'E8'), (1867248489, 'E8'), (1867272458, 'E8'), (1867279419, 'E8'), (1867279443, 'E8'), (1867279467, 'E8'), (1867279491, 'E8'), (1867279514, 'E8'), (1867279537, 'E8'), (1867280315, 'E8'), (1867280553, 'E8'), (1867281414, 'E8'), (1867281508, 'E8'), (1867281570, 'E8'), (1867288314, 'E8'), (1867288410, 'E8'), (1867288549, 'E8'), (1867298852, 'E8'), (1867298916, 'E8'), (1867299839, 'E8'), (1867317985, 'E8'), (1867320566, 'E8'), (1867320613, 'E8'), (1867325455, 'E8'), (1867327355, 'E8'), (1867327379, 'E8'), (1867327403, 'E8'), (1867327427, 'E8'), (1867327450, 'E8'), (1867327473, 'E8'), (1867395504, 'E8'), (1867395527, 'E8'), (1867396107, 'E8'), (1867396377, 'E8'), (1867396957, 'E8'), (1867397529, 'E8'), (1867397849, 'E8'), (1867399433, 'E8'), (1867403648, 'E8'), (1867403806, 'E8'), (1867404072, 'E8'), (1867410734, 'E8'), (1867411127, 'E8'), (1867411165, 'E8'), (1867438979, 'E8'), (1867439535, 'E8'), (1867440343, 'E8'), (1867442768, 'E8'), (1867442915, 'E8'), (1867442939, 'E8'), (1867443681, 'E8'), (1867445050, 'E8'), (1867445084, 'E8'), (1867445117, 'E8'), (1867449145, 'E8'), (1867449168, 'E8'), (1867450848, 'E8'), (1867451452, 'E8'), (1867477452, 'E8'), (1867486827, 'E8'), (1867496148, 'E8'), (1867530632, 'E8'), (1867530656, 'E8'), (1867530692, 'E8'), (1867531468, 'E8'), (1867531900, 'E8'), (1867544369, 'E8'), (1867544392, 'E8'), (1867544415, 'E8'), (1867544438, 'E8'), (1867544461, 'E8'), (1867545961, 'E8'), (1867548608, 'E8'), (1867551419, 'E8'), (1867551442, 'E8'), (1867551465, 'E8'), (1867551488, 'E8'), (1867551511, 'E8'), (1867556164, 'E8'), (1867556444, 'E8'), (1867558366, 'E8'), (1867560475, 'E8'), (1867560949, 'E8'), (1867562525, 'E8'), (1867566609, 'E8'), (1867568279, 'E8'), (1867570267, 'E8'), (1867570607, 'E8'), (1867570840, 'E8'), (1867570909, 'E8'), (1867571453, 'E8'), (1867577734, 'E8'), (1867577757, 'E8'), (1867577780, 'E8'), (1867591390, 'E8'), (1867591413, 'E8'), (1867591436, 'E8'), (1867595192, 'E8'), (1867601315, 'E8'), (1867601365, 'E8'), (1867659602, 'E8'), (1867659778, 'E8'), (1867660085, 'E8'), (1867660389, 'E8'), (1867660657, 'E8'), (1867661057, 'E8'), (1867662041, 'E8'), (1867662514, 'E8'), (1867662960, 'E8'), (1867663093, 'E8'), (1867663197, 'E8'), (1867664106, 'E8'), (1867664217, 'E8'), (1867664518, 'E8'), (1867671499, 'E8'), (1867672578, 'E8'), (1867675920, 'E8'), (1867679865, 'E8'), (1867680755, 'E8'), (1867681772, 'E8'), (1867682441, 'E8'), (1867691970, 'E8'), (1867691991, 'E8'), (1867698111, 'E8'), (1867705608, 'E8'), (1867706698, 'E8'), (1867707469, 'E8'), (1867710965, 'E8'), (1867712175, 'E8'), (1867712858, 'E8'), (1867715703, 'E8'), (1867716963, 'E8'), (1867720035, 'E8'), (1867721049, 'E8'), (1867723371, 'E8'), (1867724445, 'E8'), (1867725406, 'E8'), (1867725630, 'E8'), (1867726254, 'E8'), (1867726949, 'E8'), (1867727093, 'E8'), (1867728979, 'E8'), (1867778926, 'E8'), (1867814222, 'E8'), (1867824506, 'E8'), (1867827005, 'E8'), (1867830526, 'E8'), (1867832141, 'E8'), (1867833341, 'E8'), (1867912372, 'E8'), (1867912580, 'E8'), (1867912788, 'E8'), (1867913092, 'E8'), (1867913424, 'E8'), (1867913755, 'E8'), (1867914166, 'E8'), (1867914649, 'E8'), (1867915177, 'E8'), (1867915451, 'E8'), (1867915991, 'E8'), (1867916410, 'E8'), (1867916570, 'E8'), (1867916858, 'E8'), (1867917096, 'E8'), (1867917337, 'E8'), (1867918583, 'E8'), (1867925847, 'E8'), (1867926144, 'E8'), (1867926509, 'E8'), (1867927000, 'E8'), (1867927186, 'E8'), (1867927503, 'E8'), (1867928478, 'E8'), (1867929342, 'E8'), (1867929404, 'E8'), (1867929656, 'E8'), (1867940261, 'E8'), (1867950484, 'E8'), (1867950938, 'E8'), (1867953314, 'E8'), (1867954007, 'E8'), (1867961631, 'E8'), (1867962501, 'E8'), (1867962615, 'E8'), (1867963336, 'E8'), (1867963369, 'E8'), (1867963402, 'E8'), (1867964531, 'E8'), (1867964632, 'E8'), (1867965784, 'E8'), (1867965817, 'E8'), (1867965850, 'E8'), (1867966101, 'E8'), (1867966134, 'E8'), (1867966167, 'E8'), (1867967571, 'E8'), (1867967745, 'E8'), (1867967778, 'E8'), (1867967811, 'E8'), (1867968475, 'E8'), (1867968508, 'E8'), (1867968541, 'E8'), (1867969133, 'E8'), (1867969166, 'E8'), (1867969199, 'E8'), (1867970187, 'E8'), (1867970210, 'E8'), (1867971200, 'E8'), (1867971936, 'E8'), (1867972313, 'E8'), (1867973061, 'E8'), (1867973084, 'E8'), (1867974575, 'E8'), (1867974975, 'E8'), (1867976669, 'E8'), (1867976692, 'E8'), (1867976810, 'E8'), (1867979406, 'E8'), (1867986892, 'E8'), (1868016323, 'E8'), (1868028755, 'E8'), (1868034103, 'E8'), (1868034202, 'E8'), (1868038345, 'E8'), (1868038822, 'E8'), (1868043259, 'E8'), (1868043668, 'E8'), (1868043830, 'E8'), (1868047419, 'E8'), (1868047844, 'E8'), (1868050733, 'E8'), (1868051208, 'E8'), (1868051364, 'E8'), (1868051402, 'E8'), (1868062069, 'E8'), (1868062666, 'E8'), (1868063389, 'E8'), (1868067523, 'E8'), (1868067745, 'E8'), (1868068325, 'E8'), (1868068844, 'E8'), (1868069071, 'E8'), (1868073095, 'E8'), (1868073405, 'E8'), (1868085554, 'E8'), (1868090996, 'E8'), (1868091060, 'E8'), (1868091124, 'E8'), (1868091188, 'E8'), (1868091252, 'E8'), (1868104021, 'E8'), (1868104101, 'E8'), (1868104181, 'E8'), (1868106721, 'E8'), (1868107201, 'E8'), (1868110330, 'E8'), (1868111154, 'E8'), (1868111442, 'E8'), (1868111670, 'E8'), (1868111849, 'E8'), (1868112767, 'E8'), (1868112960, 'E8'), (1868204990, 'E8'), (1868205162, 'E8'), (1868205185, 'E8'), (1868205601, 'E8'), (1868205849, 'E8'), (1868207307, 'E8'), (1868207654, 'E8'), (1868208073, 'E8'), (1868208201, 'E8'), (1868208313, 'E8'), (1868208336, 'E8'), (1868208505, 'E8'), (1868208633, 'E8'), (1868208769, 'E8'), (1868208889, 'E8'), (1868209097, 'E8'), (1868209209, 'E8'), (1868209362, 'E8'), (1868209433, 'E8'), (1868210329, 'E8'), (1868210377, 'E8'), (1868219319, 'E8'), (1868220607, 'E8'), (1868221738, 'E8'), (1868221944, 'E8'), (1868246098, 'E8'), (1868250487, 'E8'), (1868250767, 'E8'), (1868262748, 'E8'), (1868263968, 'E8'), (1868264001, 'E8'), (1868264034, 'E8'), (1868267739, 'E8'), (1868267832, 'E8'), (1868267889, 'E8'), (1868270020, 'E8'), (1868270053, 'E8'), (1868270086, 'E8'), (1868273025, 'E8'), (1868277274, 'E8'), (1868278141, 'E8'), (1868278174, 'E8'), (1868278207, 'E8'), (1868279925, 'E8'), (1868280665, 'E8'), (1868280842, 'E8'), (1868284891, 'E8'), (1868335002, 'E8'), (1868335345, 'E8'), (1868335853, 'E8'), (1868335964, 'E8'), (1868342565, 'E8'), (1868349791, 'E8'), (1868350134, 'E8'), (1868350308, 'E8'), (1868372618, 'E8'), (1868376960, 'E8'), (1868376984, 'E8'), (1868379176, 'E8'), (1868386106, 'E8'), (1868386202, 'E8'), (1868388723, 'E8'), (1868393828, 'E8'), (1868393892, 'E8'), (1868407953, 'E8'), (1868411011, 'E8'), (1868411066, 'E8'), (1868412505, 'E8'), (1868416544, 'E8'), (1868420853, 'E8'), (1868420910, 'E8'), (1868421495, 'E8'), (1868421518, 'E8'), (1868421708, 'E8'), (1868422196, 'E8'), (1868422627, 'E8'), (1868422744, 'E8'), (1868422953, 'E8'), (1868423152, 'E8'), (1868424618, 'E8'), (1868425905, 'E8'), (1868427205, 'E8'), (1868427873, 'E8'), (1868428065, 'E8'), (1868429026, 'E8'), (1868430579, 'E8'), (1868434820, 'E8'), (1868436643, 'E8'), (1868437444, 'E8'), (1868437478, 'E8'), (1868438476, 'E8'), (1868438502, 'E8'), (1868438571, 'E8'), (1868438634, 'E8'), (1868438744, 'E8'), (1868439158, 'E8'), (1868439752, 'E8'), (1868441889, 'E8'), (1868442208, 'E8'), (1868442231, 'E8'), (1868442818, 'E8'), (1868443025, 'E8'), (1868448709, 'E8'), (1868449856, 'E8'), (1868449881, 'E8'), (1868449906, 'E8'), (1868449931, 'E8'), (1868456957, 'E8'), (1868457045, 'E8'), (1868457191, 'E8'), (1868457370, 'E8'), (1868458740, 'E8'), (1868460132, 'E8'), (1868460241, 'E8'), (1868461478, 'E8'), (1868461823, 'E8'), (1868461847, 'E8'), (1868462184, 'E8'), (1868462547, 'E8'), (1868462797, 'E8'), (1868466153, 'E8'), (1868472924, 'E8'), (1868473169, 'E8'), (1868473193, 'E8'), (1868473875, 'E8'), (1868476863, 'E8'), (1868477267, 'E8'), (1868477499, 'E8'), (1868480400, 'E8'), (1868482264, 'E8'), (1868482831, 'E8'), (1868483061, 'E8'), (1868486007, 'E8'), (1868487977, 'E8'), (1868488810, 'E8'), (1868489533, 'E8'), (1868489609, 'E8'), (1868489688, 'E8'), (1868490657, 'E8'), (1868491721, 'E8'), (1868494007, 'E8'), (1868495816, 'E8'), (1868496459, 'E8'), (1868499131, 'E8'), (1868499795, 'E8'), (1868500456, 'E8'), (1868501312, 'E8'), (1868501372, 'E8'), (1868501394, 'E8'), (1868502098, 'E8'), (1868503065, 'E8'), (1868504249, 'E8'), (1868506673, 'E8'), (1868508682, 'E8'), (1868508730, 'E8'), (1868509620, 'E8'), (1868510598, 'E8'), (1868578449, 'E8'), (1868581642, 'E8'), (1868581818, 'E8'), (1868582068, 'E8'), (1868582379, 'E8'), (1868582795, 'E8'), (1868583211, 'E8'), (1868583627, 'E8'), (1868583918, 'E8'), (1868583982, 'E8'), (1868585133, 'E8'), (1868585794, 'E8'), (1868586056, 'E8'), (1868586121, 'E8'), (1868586249, 'E8'), (1868586401, 'E8'), (1868586665, 'E8'), (1868587126, 'E8'), (1868587427, 'E8'), (1868598119, 'E8'), (1868598266, 'E8'), (1868598535, 'E8'), (1868598584, 'E8'), (1868599282, 'E8'), (1868608520, 'E8'), (1868608601, 'E8'), (1868608624, 'E8'), (1868608646, 'E8'), (1868617908, 'E8'), (1868617973, 'E8'), (1868618146, 'E8'), (1868620814, 'E8'), (1868621251, 'E8'), (1868622155, 'E8'), (1868622388, 'E8'), (1868629464, 'E8'), (1868629784, 'E8'), (1868630070, 'E8'), (1868630324, 'E8'), (1868630454, 'E8'), (1868632138, 'E8'), (1868632538, 'E8'), (1868634529, 'E8'), (1868635086, 'E8'), (1868635310, 'E8'), (1868636322, 'E8'), (1868637830, 'E8'), (1868638513, 'E8'), (1868638718, 'E8'), (1868638881, 'E8'), (1868641870, 'E8'), (1868642716, 'E8'), (1868642856, 'E8'), (1868643993, 'E8'), (1868644642, 'E8'), (1868644676, 'E8'), (1868695888, 'E8'), (1868696235, 'E8'), (1868696447, 'E8'), (1868698488, 'E8'), (1868710086, 'E8'), (1868710110, 'E8'), (1868710134, 'E8'), (1868710158, 'E8'), (1868710182, 'E8'), (1868710206, 'E8'), (1868710359, 'E8'), (1868710481, 'E8'), (1868719353, 'E8'), (1868720488, 'E8'), (1868720729, 'E8'), (1868720792, 'E8'), (1868727064, 'E8'), (1868733652, 'E8'), (1868734761, 'E8'), (1868734831, 'E8'), (1868747734, 'E8'), (1868749764, 'E8'), (1868752739, 'E8'), (1868752761, 'E8'), (1868752784, 'E8'), (1868753335, 'E8'), (1868753359, 'E8'), (1868753383, 'E8'), (1868753407, 'E8'), (1868753431, 'E8'), (1868753455, 'E8'), (1868755092, 'E8'), (1868755126, 'E8'), (1868755681, 'E8'), (1868794044, 'E8'), (1868797780, 'E8'), (1868803538, 'E8'), (1868814486, 'E8'), (1868874166, 'E8'), (1868874449, 'E8'), (1868876227, 'E8'), (1868895585, 'E8'), (1868895609, 'E8'), (1868900862, 'E8'), (1868900900, 'E8'), (1868904393, 'E8'), (1868904468, 'E8'), (1868904528, 'E8'), (1868904881, 'E8'), (1868905542, 'E8'), (1868906543, 'E8'), (1868906659, 'E8'), (1868906717, 'E8'), (1868984607, 'E8'), (1868984738, 'E8'), (1868987144, 'E8'), (1868992275, 'E8'), (1868992384, 'E8'), (1868995966, 'E8'), (1869001029, 'E8'), (1869009928, 'E8'), (1869009951, 'E8'), (1869010030, 'E8'), (1869010894, 'E8'), (1869015966, 'E8'), (1869015999, 'E8'), (1869016403, 'E8'), (1869016725, 'E8'), (1869027510, 'E8'), (1869032663, 'E8'), (1869033847, 'E8'), (1869054388, 'E8'), (1869054538, 'E8'), (1869062670, 'E8'), (1869063479, 'E8'), (1869063678, 'E8'), (1869063721, 'E8'), (1869063744, 'E8'), (1869065019, 'E8'), (1869067971, 'E8'), (1869069414, 'E8'), (1869071826, 'E8'), (1869084490, 'E8'), (1869090446, 'E8'), (1869130751, 'E8'), (1869186826, 'E8'), (1869187803, 'E8'), (1869188105, 'E8'), (1869188298, 'E8'), (1869188447, 'E8'), (1869188585, 'E8'), (1869189033, 'E8'), (1869189321, 'E8'), (1869189417, 'E8'), (1869189606, 'E8'), (1869189849, 'E8'), (1869189945, 'E8'), (1869286633, 'E8'), (1869331860, 'E8'), (1869331894, 'E8'), (1869333636, 'E8'), (1869333670, 'E8'), (1871241608, 'E8'), (1871243923, 'E8'), (1871248910, 'E8'), (1871249801, 'E8'), (1871250062, 'E8'), (1871250123, 'E8'), (1871282939, 'E8'), (1871283110, 'E8'), (1871283950, 'E8'), (1871284146, 'E8'), (1871284388, 'E8'), (1871284575, 'E8'), (1871285621, 'E8'), (1871285827, 'E8'), (1871289085, 'E8'), (1871289606, 'E8'), (1871295527, 'E8'), (1871295550, 'E8'), (1871296278, 'E8'), (1871296980, 'E8'), (1871297028, 'E8'), (1871297174, 'E8'), (1871297218, 'E8'), (1871297951, 'E8'), (1871297974, 'E8'), (1871299504, 'E8'), (1871299923, 'E8'), (1871305112, 'E8'), (1871305136, 'E8'), (1871305292, 'E8'), (1871305316, 'E8'), (1871310111, 'E8'), (1871314769, 'E8'), (1871314952, 'E8'), (1871316161, 'E8'), (1871316185, 'E8'), (1871317031, 'E8'), (1871319300, 'E8'), (1871319323, 'E8'), (1871319685, 'E8'), (1871320782, 'E8'), (1871320821, 'E8'), (1871320855, 'E8'), (1871322007, 'E8'), (1871323438, 'E8'), (1871323899, 'E8'), (1871323961, 'E8'), (1871324029, 'E8'), (1871324097, 'E8'), (1871324164, 'E8'), (1871324936, 'E8'), (1871325388, 'E8'), (1871325411, 'E8'), (1871341263, 'E8'), (1871344573, 'E8'), (1871354980, 'E8'), (1871356178, 'E8'), (1871357997, 'E8'), (1871363224, 'E8'), (1871364726, 'E8'), (1871368180, 'E8'), (1871368242, 'E8'), (1871369769, 'E8')], []),
    'M2': ([(1864345786, 'E8'), (1864346141, 'E8'), (1864347434, 'E8'), (1864349098, 'E8'), (1866660807, 'E8'), (1866660822, 'E8'), (1866660864, 'E8'), (1866729775, 'E8'), (1866799807, 'E8'), (1866883141, 'E8'), (1866883156, 'E8'), (1866883210, 'E8'), (1866965567, 'E8'), (1866971361, 'E8'), (1867397743, 'E8'), (1867526261, 'E8'), (1867551698, 'E8'), (1868063381, 'E8'), (1868421510, 'E8')], []),
    'M3': ([(1871336220, 'E8'), (1871338058, 'E8'), (1871342980, 'E8'), (1871351228, 'E8'), (1871369551, 'E8')], []),
    'T1': ([(1865778663, 'E8')], []),
    'M4': ([(1871333692, 'E8'), (1871334270, 'E8'), (1871336078, 'E8'), (1871337946, 'E8'), (1871341206, 'E8'), (1871341778, 'E8'), (1871342267, 'E8'), (1871342793, 'E8'), (1871343130, 'E8'), (1871344483, 'E8'), (1871350793, 'E8'), (1871354805, 'E8'), (1871357904, 'E8'), (1871362452, 'E8'), (1871365940, 'E8'), (1871366759, 'E8'), (1871367389, 'E8'), (1871369460, 'E8')], []),
    'M5': ([(1864554214, 'E8'), (1866013855, 'E8'), (1866013913, 'E8'), (1866304085, 'E8'), (1866304965, 'E8'), (1866305365, 'E8'), (1866305661, 'E8'), (1867326136, 'E8'), (1868444089, 'E8'), (1871293527, 'E8'), (1871294127, 'E8'), (1864262249, 'E9'), (1868986932, 'E9')], []),
    'R2': ([(1864747798, 'E8'), (1866313674, 'E8'), (1866391358, 'E8'), (1866391948, 'E8'), (1866392131, 'E8'), (1866392348, 'E8'), (1866460724, 'E8'), (1866550161, 'E8'), (1866567267, 'E8'), (1867542025, 'E8'), (1867545599, 'E8'), (1867590885, 'E8'), (1867969308, 'E8'), (1868466829, 'E8'), (1868467132, 'E8'), (1868467327, 'E8'), (1868467549, 'E8'), (1868467759, 'E8'), (1868467987, 'E8'), (1868468191, 'E8'), (1868468367, 'E8'), (1868468617, 'E8'), (1868468909, 'E8'), (1868469129, 'E8'), (1868469311, 'E8'), (1868469494, 'E8'), (1868469724, 'E8'), (1868470415, 'E8'), (1868470620, 'E8'), (1868470830, 'E8'), (1868471039, 'E8'), (1868471267, 'E8'), (1868471555, 'E8'), (1868713474, 'E8'), (1869291728, 'E8'), (1869293658, 'E8'), (1869334297, 'E8'), (1871347764, 'E8'), (1871347850, 'E8'), (1871347936, 'E8'), (1871348022, 'E8')], []),
    'CTOR': ([(1862528674, 'E8')], []),
    'CT3': ([(1862557538, 'E8'), (1862557634, 'E8'), (1866366899, 'E8'), (1866454483, 'E8'), (1866547938, 'E8'), (1867542167, 'E8'), (1871337067, 'E8'), (1871337079, 'E8'), (1871337109, 'E8'), (1871337136, 'E8')], []),
    'SMUL': ([(1862446813, 'E8'), (1862446829, 'E8'), (1862447132, 'E8'), (1862447148, 'E8'), (1862447689, 'E8'), (1862447705, 'E8'), (1862460966, 'E8'), (1862460981, 'E8'), (1862464812, 'E8'), (1862464829, 'E8'), (1862465046, 'E8'), (1862465063, 'E8'), (1862465268, 'E8'), (1862512150, 'E8'), (1862512598, 'E8'), (1862512905, 'E8'), (1862513033, 'E8'), (1862513120, 'E8'), (1862514539, 'E8'), (1862514552, 'E8'), (1862514766, 'E8'), (1862516912, 'E8'), (1862516944, 'E8'), (1862517840, 'E8'), (1862517857, 'E8'), (1862517982, 'E8'), (1862517999, 'E8'), (1862518409, 'E8'), (1862518474, 'E8'), (1862519678, 'E8'), (1862519695, 'E8'), (1862519825, 'E8'), (1862519842, 'E8'), (1862520070, 'E8'), (1862520138, 'E8'), (1862520204, 'E8'), (1862520272, 'E8'), (1862520356, 'E8'), (1862520430, 'E8'), (1862520894, 'E8'), (1862520909, 'E8'), (1862521275, 'E8'), (1862521343, 'E8'), (1862521409, 'E8'), (1862521477, 'E8'), (1862521580, 'E8'), (1862521654, 'E8'), (1862522393, 'E8'), (1862522410, 'E8'), (1862523677, 'E8'), (1862523709, 'E8'), (1862524249, 'E8'), (1862524264, 'E8'), (1862524651, 'E8'), (1862524666, 'E8'), (1862525623, 'E8'), (1862526017, 'E8'), (1862526592, 'E8'), (1862526604, 'E8'), (1862526931, 'E8'), (1862528019, 'E8'), (1862528039, 'E8'), (1862528862, 'E8'), (1862528881, 'E8'), (1862531136, 'E8'), (1862531148, 'E8'), (1862532027, 'E8'), (1862532117, 'E8'), (1862532731, 'E8'), (1862532821, 'E8'), (1862533419, 'E8'), (1862533509, 'E8'), (1862534139, 'E8'), (1862534811, 'E8'), (1862535467, 'E8'), (1862539390, 'E8'), (1862539408, 'E8'), (1862539425, 'E8'), (1862539439, 'E8'), (1862546476, 'E8'), (1862547004, 'E8'), (1862547794, 'E8'), (1862555508, 'E8'), (1862555532, 'E8'), (1862609679, 'E8'), (1862609836, 'E8'), (1862609853, 'E8'), (1862609879, 'E8'), (1862609922, 'E8'), (1862610094, 'E8'), (1862610114, 'E8'), (1862610134, 'E8'), (1862610154, 'E8'), (1862610174, 'E8'), (1862610220, 'E8'), (1862610296, 'E8'), (1862610319, 'E8'), (1862611229, 'E8'), (1862612004, 'E8'), (1862612064, 'E8'), (1862612081, 'E8'), (1862612113, 'E8'), (1862612139, 'E8'), (1862612406, 'E8'), (1862614293, 'E8'), (1862614454, 'E8'), (1862614498, 'E8'), (1862614555, 'E8'), (1862614579, 'E8'), (1862614872, 'E8'), (1862614974, 'E8'), (1862614992, 'E8'), (1862615206, 'E8'), (1862615398, 'E8'), (1862615843, 'E8'), (1863297439, 'E8'), (1863297602, 'E8'), (1863357639, 'E8'), (1863357655, 'E8'), (1863357873, 'E8'), (1863358017, 'E8'), (1863359839, 'E8'), (1863359855, 'E8'), (1863365253, 'E8'), (1863365472, 'E8'), (1863365484, 'E8'), (1863368197, 'E8'), (1863368212, 'E8'), (1863368280, 'E8'), (1863368295, 'E8'), (1863369683, 'E8'), (1863369695, 'E8'), (1863369730, 'E8'), (1863369744, 'E8'), (1863369762, 'E8'), (1863370418, 'E8'), (1863370430, 'E8'), (1863370695, 'E8'), (1863370707, 'E8'), (1863370769, 'E8'), (1863370781, 'E8'), (1863371587, 'E8'), (1863371604, 'E8'), (1863372412, 'E8'), (1863372424, 'E8'), (1863372883, 'E8'), (1863372895, 'E8'), (1863376925, 'E8'), (1863379479, 'E8'), (1863379626, 'E8'), (1863394006, 'E8'), (1863394022, 'E8'), (1863394062, 'E8'), (1863394078, 'E8'), (1863394967, 'E8'), (1863398185, 'E8'), (1863398205, 'E8'), (1863398810, 'E8'), (1863398826, 'E8'), (1863399396, 'E8'), (1863399722, 'E8'), (1863399738, 'E8'), (1863399831, 'E8'), (1863399847, 'E8'), (1863401926, 'E8'), (1863401941, 'E8'), (1863402167, 'E8'), (1863402182, 'E8'), (1863402763, 'E8'), (1863402779, 'E8'), (1863403368, 'E8'), (1863403432, 'E8'), (1863404006, 'E8'), (1863404018, 'E8'), (1863404075, 'E8'), (1863404093, 'E8'), (1863404257, 'E8'), (1863404269, 'E8'), (1863404369, 'E8'), (1863404381, 'E8'), (1863406831, 'E8'), (1863406848, 'E8'), (1863409230, 'E8'), (1863409245, 'E8'), (1863409287, 'E8'), (1863411149, 'E8'), (1863411165, 'E8'), (1863411195, 'E8'), (1863411211, 'E8'), (1863411343, 'E8'), (1863411363, 'E8'), (1863411513, 'E8'), (1863411532, 'E8'), (1863412727, 'E8'), (1863412747, 'E8'), (1863412855, 'E8'), (1863412870, 'E8'), (1863413568, 'E8'), (1863413583, 'E8'), (1863416162, 'E8'), (1863416182, 'E8'), (1863416293, 'E8'), (1863416308, 'E8'), (1863416552, 'E8'), (1863416578, 'E8'), (1863416678, 'E8'), (1863416703, 'E8'), (1863417315, 'E8'), (1863417376, 'E8'), (1863417775, 'E8'), (1863417792, 'E8'), (1863418035, 'E8'), (1863418052, 'E8'), (1863418260, 'E8'), (1863418275, 'E8'), (1863418654, 'E8'), (1863418673, 'E8'), (1863418825, 'E8'), (1863418845, 'E8'), (1863420836, 'E8'), (1863420851, 'E8'), (1863421607, 'E8'), (1863421627, 'E8'), (1863421735, 'E8'), (1863421750, 'E8'), (1863422855, 'E8'), (1863422871, 'E8'), (1863422960, 'E8'), (1863422976, 'E8'), (1863423016, 'E8'), (1863423032, 'E8'), (1863423680, 'E8'), (1863423774, 'E8'), (1863423809, 'E8'), (1863424635, 'E8'), (1863424651, 'E8'), (1863426161, 'E8'), (1863426176, 'E8'), (1863428764, 'E8'), (1863428781, 'E8'), (1863428815, 'E8'), (1863428832, 'E8'), (1863430305, 'E8'), (1863430320, 'E8'), (1863431380, 'E8'), (1863431397, 'E8'), (1863431546, 'E8'), (1863431560, 'E8'), (1863433623, 'E8'), (1863433635, 'E8'), (1863435722, 'E8'), (1863435738, 'E8'), (1863436036, 'E8'), (1863436048, 'E8'), (1863437155, 'E8'), (1863437170, 'E8'), (1863437248, 'E8'), (1863437263, 'E8'), (1863437322, 'E8'), (1863437352, 'E8'), (1863437362, 'E8'), (1863437439, 'E8'), (1863437451, 'E8'), (1863437487, 'E8'), (1863437957, 'E8'), (1863444437, 'E8'), (1863444453, 'E8'), (1863444594, 'E8'), (1863444606, 'E8'), (1863444693, 'E8'), (1863444705, 'E8'), (1863448158, 'E8'), (1863448168, 'E8'), (1863448178, 'E8'), (1863448194, 'E8'), (1863449000, 'E8'), (1863449012, 'E8'), (1863449405, 'E8'), (1863449424, 'E8'), (1863449434, 'E8'), (1863449805, 'E8'), (1863449817, 'E8'), (1863450431, 'E8'), (1863450446, 'E8'), (1863450492, 'E8'), (1863450502, 'E8'), (1863450576, 'E8'), (1863450593, 'E8'), (1863450622, 'E8'), (1863450632, 'E8'), (1863450647, 'E8'), (1863450673, 'E8'), (1863451177, 'E8'), (1863451189, 'E8'), (1864032515, 'E8'), (1864055960, 'E8'), (1864056072, 'E8'), (1864056256, 'E8'), (1864057327, 'E8'), (1864057347, 'E8'), (1864057367, 'E8'), (1864057387, 'E8'), (1864057422, 'E8'), (1864057447, 'E8'), (1864057482, 'E8'), (1864057502, 'E8'), (1864057537, 'E8'), (1864057565, 'E8'), (1864057611, 'E8'), (1864057652, 'E8'), (1864057705, 'E8'), (1864057763, 'E8'), (1864057819, 'E8'), (1864058226, 'E8'), (1864058248, 'E8'), (1864058270, 'E8'), (1864058340, 'E8'), (1864058362, 'E8'), (1864058384, 'E8'), (1864058454, 'E8'), (1864058476, 'E8'), (1864058498, 'E8'), (1864058567, 'E8'), (1864058589, 'E8'), (1864058611, 'E8'), (1864058732, 'E8'), (1864058751, 'E8'), (1864058787, 'E8'), (1864058846, 'E8'), (1864058865, 'E8'), (1864058901, 'E8'), (1864058960, 'E8'), (1864058979, 'E8'), (1864059015, 'E8'), (1864059074, 'E8'), (1864059093, 'E8'), (1864059129, 'E8'), (1864059191, 'E8'), (1864059213, 'E8'), (1864059255, 'E8'), (1864059350, 'E8'), (1864059384, 'E8'), (1864059416, 'E8'), (1864059429, 'E8'), (1864059755, 'E8'), (1864059775, 'E8'), (1864059795, 'E8'), (1864059826, 'E8'), (1864059878, 'E8'), (1864059922, 'E8'), (1864059978, 'E8'), (1864060042, 'E8'), (1864060098, 'E8'), (1864060134, 'E8'), (1864060169, 'E8'), (1864060200, 'E8'), (1864060235, 'E8'), (1864060266, 'E8'), (1864060301, 'E8'), (1864060686, 'E8'), (1864060711, 'E8'), (1864060736, 'E8'), (1864060808, 'E8'), (1864060833, 'E8'), (1864060858, 'E8'), (1864060931, 'E8'), (1864060956, 'E8'), (1864060981, 'E8'), (1864061054, 'E8'), (1864061079, 'E8'), (1864061104, 'E8'), (1864061578, 'E8'), (1864061603, 'E8'), (1864061628, 'E8'), (1864061700, 'E8'), (1864061725, 'E8'), (1864061750, 'E8'), (1864061823, 'E8'), (1864061848, 'E8'), (1864061873, 'E8'), (1864061946, 'E8'), (1864061971, 'E8'), (1864061996, 'E8'), (1864062096, 'E8'), (1864062118, 'E8'), (1864062157, 'E8'), (1864062219, 'E8'), (1864062241, 'E8'), (1864062280, 'E8'), (1864062342, 'E8'), (1864062364, 'E8'), (1864062403, 'E8'), (1864062465, 'E8'), (1864062487, 'E8'), (1864062529, 'E8'), (1864062645, 'E8'), (1864062670, 'E8'), (1864062695, 'E8'), (1864062762, 'E8'), (1864062784, 'E8'), (1864062823, 'E8'), (1864062885, 'E8'), (1864062907, 'E8'), (1864062946, 'E8'), (1864063008, 'E8'), (1864063030, 'E8'), (1864063072, 'E8'), (1864063101, 'E8'), (1864063123, 'E8'), (1864063162, 'E8'), (1864063276, 'E8'), (1864063298, 'E8'), (1864063337, 'E8'), (1864063399, 'E8'), (1864063421, 'E8'), (1864063460, 'E8'), (1864063522, 'E8'), (1864063544, 'E8'), (1864063583, 'E8'), (1864063609, 'E8'), (1864063631, 'E8'), (1864063670, 'E8'), (1864063785, 'E8'), (1864063815, 'E8'), (1864063845, 'E8'), (1864063873, 'E8'), (1864063911, 'E8'), (1864063949, 'E8'), (1864063990, 'E8'), (1864064031, 'E8'), (1864064072, 'E8'), (1864064113, 'E8'), (1864064154, 'E8'), (1864064195, 'E8'), (1864064244, 'E8'), (1864064282, 'E8'), (1864064307, 'E8'), (1864064374, 'E8'), (1864064412, 'E8'), (1864064437, 'E8'), (1864064499, 'E8'), (1864064537, 'E8'), (1864064562, 'E8'), (1864064616, 'E8'), (1864064650, 'E8'), (1864064682, 'E8'), (1864064695, 'E8'), (1864065062, 'E8'), (1864065076, 'E8'), (1864065163, 'E8'), (1864065189, 'E8'), (1864065206, 'E8'), (1864065235, 'E8'), (1864065326, 'E8'), (1864065355, 'E8'), (1864065432, 'E8'), (1864065473, 'E8'), (1864065553, 'E8'), (1864065605, 'E8'), (1864065624, 'E8'), (1864065660, 'E8'), (1864065713, 'E8'), (1864065732, 'E8'), (1864065765, 'E8'), (1864065854, 'E8'), (1864065873, 'E8'), (1864065906, 'E8'), (1864065959, 'E8'), (1864065978, 'E8'), (1864066011, 'E8'), (1864066082, 'E8'), (1864066125, 'E8'), (1864066144, 'E8'), (1864066180, 'E8'), (1864066264, 'E8'), (1864066294, 'E8'), (1864066307, 'E8'), (1864066578, 'E8'), (1864066595, 'E8'), (1864066621, 'E8'), (1864066652, 'E8'), (1864066681, 'E8'), (1864066706, 'E8'), (1864066722, 'E8'), (1864066738, 'E8'), (1864066791, 'E8'), (1864066823, 'E8'), (1864066852, 'E8'), (1864066862, 'E8'), (1864067038, 'E8'), (1864067230, 'E8'), (1864067279, 'E8'), (1864067304, 'E8'), (1864067319, 'E8'), (1864067386, 'E8'), (1864067732, 'E8'), (1864067748, 'E8'), (1864067764, 'E8'), (1864067784, 'E8'), (1864067888, 'E8'), (1864067905, 'E8'), (1864067922, 'E8'), (1864067942, 'E8'), (1864068041, 'E8'), (1864068058, 'E8'), (1864068075, 'E8'), (1864068095, 'E8'), (1864068194, 'E8'), (1864068211, 'E8'), (1864068228, 'E8'), (1864068248, 'E8'), (1864068343, 'E8'), (1864068449, 'E8'), (1864068511, 'E8'), (1864068528, 'E8'), (1864165027, 'E8'), (1864165075, 'E8'), (1864208945, 'E8'), (1864208977, 'E8'), (1864217718, 'E8'), (1864217750, 'E8'), (1864217785, 'E8'), (1864217815, 'E8'), (1864227108, 'E8'), (1864227541, 'E8'), (1864227696, 'E8'), (1864227776, 'E8'), (1864227936, 'E8'), (1864228016, 'E8'), (1864232728, 'E8'), (1864233288, 'E8'), (1864233839, 'E8'), (1864254637, 'E8'), (1864254725, 'E8'), (1864254755, 'E8'), (1864254817, 'E8'), (1864254849, 'E8'), (1864262025, 'E8'), (1864306561, 'E8'), (1864306593, 'E8'), (1864310066, 'E8'), (1864312744, 'E8'), (1864312831, 'E8'), (1864315498, 'E8'), (1864322601, 'E8'), (1864329798, 'E8'), (1864329830, 'E8'), (1864329865, 'E8'), (1864329895, 'E8'), (1864332552, 'E8'), (1864332648, 'E8'), (1864342509, 'E8'), (1864350522, 'E8'), (1864371242, 'E8'), (1864371269, 'E8'), (1864437111, 'E8'), (1864437138, 'E8'), (1864439136, 'E8'), (1864439162, 'E8'), (1864554125, 'E8'), (1864560422, 'E8'), (1864571840, 'E8'), (1864637819, 'E8'), (1864637873, 'E8'), (1864780011, 'E8'), (1864818701, 'E8'), (1864866681, 'E8'), (1865694068, 'E8'), (1865694080, 'E8'), (1865694092, 'E8'), (1865704779, 'E8'), (1865704794, 'E8'), (1865704809, 'E8'), (1865706020, 'E8'), (1865706032, 'E8'), (1865706044, 'E8'), (1865733741, 'E8'), (1865733930, 'E8'), (1865734159, 'E8'), (1865816264, 'E8'), (1865819704, 'E8'), (1865820703, 'E8'), (1865869336, 'E8'), (1865870037, 'E8'), (1866008392, 'E8'), (1866040929, 'E8'), (1866043017, 'E8'), (1866044721, 'E8'), (1866122660, 'E8'), (1866122711, 'E8'), (1866135109, 'E8'), (1866165337, 'E8'), (1866169133, 'E8'), (1866169407, 'E8'), (1866169695, 'E8'), (1866284364, 'E8'), (1866284412, 'E8'), (1866304103, 'E8'), (1866304118, 'E8'), (1866304133, 'E8'), (1866304983, 'E8'), (1866304998, 'E8'), (1866305013, 'E8'), (1866305383, 'E8'), (1866305398, 'E8'), (1866305413, 'E8'), (1866305678, 'E8'), (1866305693, 'E8'), (1866305708, 'E8'), (1866309148, 'E8'), (1866309452, 'E8'), (1866309760, 'E8'), (1866313108, 'E8'), (1866313173, 'E8'), (1866318524, 'E8'), (1866318648, 'E8'), (1866318706, 'E8'), (1866318818, 'E8'), (1866318942, 'E8'), (1866319000, 'E8'), (1866324170, 'E8'), (1866324226, 'E8'), (1866324481, 'E8'), (1866324528, 'E8'), (1866324902, 'E8'), (1866324954, 'E8'), (1866346416, 'E8'), (1866352616, 'E8'), (1866352631, 'E8'), (1866353530, 'E8'), (1866353591, 'E8'), (1866354090, 'E8'), (1866354161, 'E8'), (1866365352, 'E8'), (1866382598, 'E8'), (1866382613, 'E8'), (1866382642, 'E8'), (1866383452, 'E8'), (1866383466, 'E8'), (1866383498, 'E8'), (1866396362, 'E8'), (1866398010, 'E8'), (1866398025, 'E8'), (1866398762, 'E8'), (1866398777, 'E8'), (1866399194, 'E8'), (1866399209, 'E8'), (1866401752, 'E8'), (1866401831, 'E8'), (1866403711, 'E8'), (1866403839, 'E8'), (1866444970, 'E8'), (1866445094, 'E8'), (1866445152, 'E8'), (1866445434, 'E8'), (1866445558, 'E8'), (1866445616, 'E8'), (1866456224, 'E8'), (1866458075, 'E8'), (1866460047, 'E8'), (1866460117, 'E8'), (1866483594, 'E8'), (1866483718, 'E8'), (1866483776, 'E8'), (1866484058, 'E8'), (1866484182, 'E8'), (1866484240, 'E8'), (1866504545, 'E8'), (1866504686, 'E8'), (1866504701, 'E8'), (1866507871, 'E8'), (1866507923, 'E8'), (1866516685, 'E8'), (1866528298, 'E8'), (1866528398, 'E8'), (1866528446, 'E8'), (1866528671, 'E8'), (1866549233, 'E8'), (1866549285, 'E8'), (1866568319, 'E8'), (1866573158, 'E8'), (1866573251, 'E8'), (1866573321, 'E8'), (1866934650, 'E8'), (1866936778, 'E8'), (1866936796, 'E8'), (1866938049, 'E8'), (1866938080, 'E8'), (1866938114, 'E8'), (1866938142, 'E8'), (1866938432, 'E8'), (1866938463, 'E8'), (1866938494, 'E8'), (1866938522, 'E8'), (1866956450, 'E8'), (1866956481, 'E8'), (1866966008, 'E8'), (1866972526, 'E8'), (1866994570, 'E8'), (1867079684, 'E8'), (1867099907, 'E8'), (1867099927, 'E8'), (1867100664, 'E8'), (1867100684, 'E8'), (1867104943, 'E8'), (1867104958, 'E8'), (1867111701, 'E8'), (1867111974, 'E8'), (1867112449, 'E8'), (1867112738, 'E8'), (1867112972, 'E8'), (1867113545, 'E8'), (1867116378, 'E8'), (1867116393, 'E8'), (1867116515, 'E8'), (1867116531, 'E8'), (1867117680, 'E8'), (1867117861, 'E8'), (1867117889, 'E8'), (1867118075, 'E8'), (1867118134, 'E8'), (1867124324, 'E8'), (1867124339, 'E8'), (1867124364, 'E8'), (1867155292, 'E8'), (1867155397, 'E8'), (1867167891, 'E8'), (1867167920, 'E8'), (1867183779, 'E8'), (1867183835, 'E8'), (1867183850, 'E8'), (1867183929, 'E8'), (1867184120, 'E8'), (1867184208, 'E8'), (1867184227, 'E8'), (1867184264, 'E8'), (1867184288, 'E8'), (1867184730, 'E8'), (1867184746, 'E8'), (1867184798, 'E8'), (1867184821, 'E8'), (1867184859, 'E8'), (1867184885, 'E8'), (1867184925, 'E8'), (1867184965, 'E8'), (1867185925, 'E8'), (1867185942, 'E8'), (1867186083, 'E8'), (1867220473, 'E8'), (1867220662, 'E8'), (1867228954, 'E8'), (1867228990, 'E8'), (1867229023, 'E8'), (1867244683, 'E8'), (1867271503, 'E8'), (1867271557, 'E8'), (1867271776, 'E8'), (1867273547, 'E8'), (1867273905, 'E8'), (1867273924, 'E8'), (1867274291, 'E8'), (1867274303, 'E8'), (1867274337, 'E8'), (1867274355, 'E8'), (1867322278, 'E8'), (1867322334, 'E8'), (1867322349, 'E8'), (1867323155, 'E8'), (1867323177, 'E8'), (1867323239, 'E8'), (1867323305, 'E8'), (1867323384, 'E8'), (1867323434, 'E8'), (1867323493, 'E8'), (1867323534, 'E8'), (1867323586, 'E8'), (1867323638, 'E8'), (1867326775, 'E8'), (1867326825, 'E8'), (1867328183, 'E8'), (1867380051, 'E8'), (1867380066, 'E8'), (1867380082, 'E8'), (1867380121, 'E8'), (1867380139, 'E8'), (1867380158, 'E8'), (1867380197, 'E8'), (1867380219, 'E8'), (1867380232, 'E8'), (1867399904, 'E8'), (1867427439, 'E8'), (1867427453, 'E8'), (1867427468, 'E8'), (1867427492, 'E8'), (1867428040, 'E8'), (1867428114, 'E8'), (1867439233, 'E8'), (1867440696, 'E8'), (1867440730, 'E8'), (1867444957, 'E8'), (1867444972, 'E8'), (1867445675, 'E8'), (1867447377, 'E8'), (1867447392, 'E8'), (1867447420, 'E8'), (1867447508, 'E8'), (1867447525, 'E8'), (1867453232, 'E8'), (1867453280, 'E8'), (1867453327, 'E8'), (1867454277, 'E8'), (1867485206, 'E8'), (1867491772, 'E8'), (1867500074, 'E8'), (1867500089, 'E8'), (1867530899, 'E8'), (1867531720, 'E8'), (1867531735, 'E8'), (1867531750, 'E8'), (1867532152, 'E8'), (1867532167, 'E8'), (1867532182, 'E8'), (1867544604, 'E8'), (1867548202, 'E8'), (1867548223, 'E8'), (1867548490, 'E8'), (1867555305, 'E8'), (1867557454, 'E8'), (1867557668, 'E8'), (1867557786, 'E8'), (1867558933, 'E8'), (1867559009, 'E8'), (1867559060, 'E8'), (1867559160, 'E8'), (1867559216, 'E8'), (1867559297, 'E8'), (1867559351, 'E8'), (1867559361, 'E8'), (1867559473, 'E8'), (1867559524, 'E8'), (1867559641, 'E8'), (1867559693, 'E8'), (1867559769, 'E8'), (1867559821, 'E8'), (1867559921, 'E8'), (1867559972, 'E8'), (1867560245, 'E8'), (1867595378, 'E8'), (1867597291, 'E8'), (1867597304, 'E8'), (1867665712, 'E8'), (1867666654, 'E8'), (1867666731, 'E8'), (1867667026, 'E8'), (1867668204, 'E8'), (1867668247, 'E8'), (1867668314, 'E8'), (1867668953, 'E8'), (1867669346, 'E8'), (1867697890, 'E8'), (1867699256, 'E8'), (1867710832, 'E8'), (1867711163, 'E8'), (1867712499, 'E8'), (1867713122, 'E8'), (1867717150, 'E8'), (1867719601, 'E8'), (1867719616, 'E8'), (1867756711, 'E8'), (1867764222, 'E8'), (1867764263, 'E8'), (1867764358, 'E8'), (1867764385, 'E8'), (1867764470, 'E8'), (1867764497, 'E8'), (1867764591, 'E8'), (1867764618, 'E8'), (1867764709, 'E8'), (1867764736, 'E8'), (1867764944, 'E8'), (1867764960, 'E8'), (1867765262, 'E8'), (1867765303, 'E8'), (1867765398, 'E8'), (1867765425, 'E8'), (1867765510, 'E8'), (1867765537, 'E8'), (1867765631, 'E8'), (1867765658, 'E8'), (1867765749, 'E8'), (1867765776, 'E8'), (1867765984, 'E8'), (1867766000, 'E8'), (1867793754, 'E8'), (1867804579, 'E8'), (1867810220, 'E8'), (1867810459, 'E8'), (1867824542, 'E8'), (1867826480, 'E8'), (1867828022, 'E8'), (1867828052, 'E8'), (1867911300, 'E8'), (1867915919, 'E8'), (1867915948, 'E8'), (1867919114, 'E8'), (1867922403, 'E8'), (1867922906, 'E8'), (1867922959, 'E8'), (1867940027, 'E8'), (1867940042, 'E8'), (1867950248, 'E8'), (1867950544, 'E8'), (1867950649, 'E8'), (1867952762, 'E8'), (1867953623, 'E8'), (1867961812, 'E8'), (1867961827, 'E8'), (1867961851, 'E8'), (1867962004, 'E8'), (1867965933, 'E8'), (1867966890, 'E8'), (1867973391, 'E8'), (1867977245, 'E8'), (1867977260, 'E8'), (1867977284, 'E8'), (1867977445, 'E8'), (1867977504, 'E8'), (1867977594, 'E8'), (1867977653, 'E8'), (1867977993, 'E8'), (1867978049, 'E8'), (1867978136, 'E8'), (1867978195, 'E8'), (1867981798, 'E8'), (1867987327, 'E8'), (1867987359, 'E8'), (1868018486, 'E8'), (1868020747, 'E8'), (1868026309, 'E8'), (1868026336, 'E8'), (1868026488, 'E8'), (1868026504, 'E8'), (1868027691, 'E8'), (1868027718, 'E8'), (1868027775, 'E8'), (1868027792, 'E8'), (1868027961, 'E8'), (1868028045, 'E8'), (1868028104, 'E8'), (1868035098, 'E8'), (1868044195, 'E8'), (1868044211, 'E8'), (1868044267, 'E8'), (1868044322, 'E8'), (1868044348, 'E8'), (1868044388, 'E8'), (1868044428, 'E8'), (1868045006, 'E8'), (1868045021, 'E8'), (1868066490, 'E8'), (1868066511, 'E8'), (1868068962, 'E8'), (1868073206, 'E8'), (1868074224, 'E8'), (1868074279, 'E8'), (1868074335, 'E8'), (1868078401, 'E8'), (1868078448, 'E8'), (1868086228, 'E8'), (1868114084, 'E8'), (1868114107, 'E8'), (1868114334, 'E8'), (1868114399, 'E8'), (1868115471, 'E8'), (1868115487, 'E8'), (1868115566, 'E8'), (1868115635, 'E8'), (1868115742, 'E8'), (1868203660, 'E8'), (1868203992, 'E8'), (1868204012, 'E8'), (1868204408, 'E8'), (1868204428, 'E8'), (1868204641, 'E8'), (1868205298, 'E8'), (1868207599, 'E8'), (1868207628, 'E8'), (1868211866, 'E8'), (1868212643, 'E8'), (1868213095, 'E8'), (1868215755, 'E8'), (1868215785, 'E8'), (1868245839, 'E8'), (1868245875, 'E8'), (1868245906, 'E8'), (1868246424, 'E8'), (1868246638, 'E8'), (1868246743, 'E8'), (1868247406, 'E8'), (1868247701, 'E8'), (1868247789, 'E8'), (1868247864, 'E8'), (1868248054, 'E8'), (1868248208, 'E8'), (1868248255, 'E8'), (1868248279, 'E8'), (1868248358, 'E8'), (1868248417, 'E8'), (1868248458, 'E8'), (1868248492, 'E8'), (1868248526, 'E8'), (1868248812, 'E8'), (1868250185, 'E8'), (1868250211, 'E8'), (1868253412, 'E8'), (1868253440, 'E8'), (1868253517, 'E8'), (1868263503, 'E8'), (1868263565, 'E8'), (1868264777, 'E8'), (1868265883, 'E8'), (1868265924, 'E8'), (1868272670, 'E8'), (1868274661, 'E8'), (1868275506, 'E8'), (1868275770, 'E8'), (1868277701, 'E8'), (1868277763, 'E8'), (1868278811, 'E8'), (1868278879, 'E8'), (1868279077, 'E8'), (1868280434, 'E8'), (1868285270, 'E8'), (1868289357, 'E8'), (1868289378, 'E8'), (1868289424, 'E8'), (1868289448, 'E8'), (1868289480, 'E8'), (1868289593, 'E8'), (1868321446, 'E8'), (1868321484, 'E8'), (1868321516, 'E8'), (1868322854, 'E8'), (1868322934, 'E8'), (1868341432, 'E8'), (1868341468, 'E8'), (1868341499, 'E8'), (1868342847, 'E8'), (1868372069, 'E8'), (1868372089, 'E8'), (1868372143, 'E8'), (1868372163, 'E8'), (1868374557, 'E8'), (1868379362, 'E8'), (1868396133, 'E8'), (1868409293, 'E8'), (1868409309, 'E8'), (1868409396, 'E8'), (1868409450, 'E8'), (1868409568, 'E8'), (1868409602, 'E8'), (1868409640, 'E8'), (1868409666, 'E8'), (1868409706, 'E8'), (1868409746, 'E8'), (1868410013, 'E8'), (1868410029, 'E8'), (1868410116, 'E8'), (1868410170, 'E8'), (1868410288, 'E8'), (1868410322, 'E8'), (1868410360, 'E8'), (1868410386, 'E8'), (1868410426, 'E8'), (1868410466, 'E8'), (1868411632, 'E8'), (1868426495, 'E8'), (1868426510, 'E8'), (1868426525, 'E8'), (1868426665, 'E8'), (1868426684, 'E8'), (1868426894, 'E8'), (1868426909, 'E8'), (1868427837, 'E8'), (1868434342, 'E8'), (1868434357, 'E8'), (1868444008, 'E8'), (1868444230, 'E8'), (1868445626, 'E8'), (1868446870, 'E8'), (1868451429, 'E8'), (1868452891, 'E8'), (1868452906, 'E8'), (1868456258, 'E8'), (1868456473, 'E8'), (1868459480, 'E8'), (1868462410, 'E8'), (1868474806, 'E8'), (1868474821, 'E8'), (1868475344, 'E8'), (1868475359, 'E8'), (1868475374, 'E8'), (1868479759, 'E8'), (1868479774, 'E8'), (1868479789, 'E8'), (1868481778, 'E8'), (1868481793, 'E8'), (1868481831, 'E8'), (1868481911, 'E8'), (1868483187, 'E8'), (1868488130, 'E8'), (1868489997, 'E8'), (1868490012, 'E8'), (1868490152, 'E8'), (1868491300, 'E8'), (1868492238, 'E8'), (1868492846, 'E8'), (1868493116, 'E8'), (1868493176, 'E8'), (1868493334, 'E8'), (1868494144, 'E8'), (1868494174, 'E8'), (1868497403, 'E8'), (1868500401, 'E8'), (1868501618, 'E8'), (1868502200, 'E8'), (1868502389, 'E8'), (1868503232, 'E8'), (1868504402, 'E8'), (1868506392, 'E8'), (1868506990, 'E8'), (1868507023, 'E8'), (1868510714, 'E8'), (1868510729, 'E8'), (1868580922, 'E8'), (1868581045, 'E8'), (1868581292, 'E8'), (1868581312, 'E8'), (1868587989, 'E8'), (1868588117, 'E8'), (1868588955, 'E8'), (1868590629, 'E8'), (1868593060, 'E8'), (1868593074, 'E8'), (1868593089, 'E8'), (1868593113, 'E8'), (1868620616, 'E8'), (1868622085, 'E8'), (1868633490, 'E8'), (1868633505, 'E8'), (1868633587, 'E8'), (1868633604, 'E8'), (1868645100, 'E8'), (1868645172, 'E8'), (1868679230, 'E8'), (1868681677, 'E8'), (1868681720, 'E8'), (1868682358, 'E8'), (1868682408, 'E8'), (1868687398, 'E8'), (1868687436, 'E8'), (1868687468, 'E8'), (1868709932, 'E8'), (1868709952, 'E8'), (1868710813, 'E8'), (1868718404, 'E8'), (1868718443, 'E8'), (1868718477, 'E8'), (1868718511, 'E8'), (1868727452, 'E8'), (1868727477, 'E8'), (1868727508, 'E8'), (1868727533, 'E8'), (1868727710, 'E8'), (1868727735, 'E8'), (1868727766, 'E8'), (1868727791, 'E8'), (1868747821, 'E8'), (1868753854, 'E8'), (1868757082, 'E8'), (1868757096, 'E8'), (1868757159, 'E8'), (1868757214, 'E8'), (1868758382, 'E8'), (1868771815, 'E8'), (1868775777, 'E8'), (1868776846, 'E8'), (1868786320, 'E8'), (1868786383, 'E8'), (1868786445, 'E8'), (1868800472, 'E8'), (1868800719, 'E8'), (1868810981, 'E8'), (1868811050, 'E8'), (1868811146, 'E8'), (1868811489, 'E8'), (1868836540, 'E8'), (1868876396, 'E8'), (1868879192, 'E8'), (1868883553, 'E8'), (1868889126, 'E8'), (1868893985, 'E8'), (1868894000, 'E8'), (1868894053, 'E8'), (1868896852, 'E8'), (1868897970, 'E8'), (1868897998, 'E8'), (1868898855, 'E8'), (1868898891, 'E8'), (1868902673, 'E8'), (1868917416, 'E8'), (1868932456, 'E8'), (1868934920, 'E8'), (1868982980, 'E8'), (1868984918, 'E8'), (1868986446, 'E8'), (1868992580, 'E8'), (1868997882, 'E8'), (1868997897, 'E8'), (1868997912, 'E8'), (1868997948, 'E8'), (1868998244, 'E8'), (1868998259, 'E8'), (1868998274, 'E8'), (1868998310, 'E8'), (1868999501, 'E8'), (1868999516, 'E8'), (1869013733, 'E8'), (1869013743, 'E8'), (1869038276, 'E8'), (1869045464, 'E8'), (1869055397, 'E8'), (1869078801, 'E8'), (1869126510, 'E8'), (1869136937, 'E8'), (1869181393, 'E8'), (1869181412, 'E8'), (1869188264, 'E8'), (1869188413, 'E8'), (1869188792, 'E8'), (1869189194, 'E8'), (1869232085, 'E8'), (1869279819, 'E8'), (1869280265, 'E8'), (1869280730, 'E8'), (1869281221, 'E8'), (1869283343, 'E8'), (1869283363, 'E8'), (1869289582, 'E8'), (1869289611, 'E8'), (1869291861, 'E8'), (1869291876, 'E8'), (1869292831, 'E8'), (1869293797, 'E8'), (1869293812, 'E8'), (1869303617, 'E8'), (1869303632, 'E8'), (1869303647, 'E8'), (1869303721, 'E8'), (1869304165, 'E8'), (1869304193, 'E8'), (1869304442, 'E8'), (1869304457, 'E8'), (1869304485, 'E8'), (1869304575, 'E8'), (1869304592, 'E8'), (1869304701, 'E8'), (1869304716, 'E8'), (1869307383, 'E8'), (1869307403, 'E8'), (1869307527, 'E8'), (1869307542, 'E8'), (1869307567, 'E8'), (1869307583, 'E8'), (1869307607, 'E8'), (1869307622, 'E8'), (1869307660, 'E8'), (1869307676, 'E8'), (1869307720, 'E8'), (1869307737, 'E8'), (1869308355, 'E8'), (1869308370, 'E8'), (1869308398, 'E8'), (1869308482, 'E8'), (1869308499, 'E8'), (1869308654, 'E8'), (1869308669, 'E8'), (1869308912, 'E8'), (1869308932, 'E8'), (1869318567, 'E8'), (1869318579, 'E8'), (1869318591, 'E8'), (1869318636, 'E8'), (1869318650, 'E8'), (1869318668, 'E8'), (1869318686, 'E8'), (1869322883, 'E8'), (1869322896, 'E8'), (1869322908, 'E8'), (1869769644, 'E8'), (1869769688, 'E8'), (1869769731, 'E8'), (1869769774, 'E8'), (1869770721, 'E8'), (1869773599, 'E8'), (1869788430, 'E8'), (1869945080, 'E8'), (1870085575, 'E8'), (1870085587, 'E8'), (1870085599, 'E8'), (1870085643, 'E8'), (1870085661, 'E8'), (1870085679, 'E8'), (1870085814, 'E8'), (1870085829, 'E8'), (1870085844, 'E8'), (1870603912, 'E8'), (1871185619, 'E8'), (1871188697, 'E8'), (1871188715, 'E8'), (1871188733, 'E8'), (1871188779, 'E8'), (1871188797, 'E8'), (1871188818, 'E8'), (1871188861, 'E8'), (1871188882, 'E8'), (1871188894, 'E8'), (1871188952, 'E8'), (1871188970, 'E8'), (1871188991, 'E8'), (1871189034, 'E8'), (1871189055, 'E8'), (1871189073, 'E8'), (1871189113, 'E8'), (1871189131, 'E8'), (1871189143, 'E8'), (1871189192, 'E8'), (1871189207, 'E8'), (1871189223, 'E8'), (1871189268, 'E8'), (1871189289, 'E8'), (1871189311, 'E8'), (1871189359, 'E8'), (1871189384, 'E8'), (1871189400, 'E8'), (1871189547, 'E8'), (1871189562, 'E8'), (1871189577, 'E8'), (1871189592, 'E8'), (1871189607, 'E8'), (1871189622, 'E8'), (1871189636, 'E8'), (1871189653, 'E8'), (1871189669, 'E8'), (1871189776, 'E8'), (1871189794, 'E8'), (1871189841, 'E8'), (1871189857, 'E8'), (1871189874, 'E8'), (1871189942, 'E8'), (1871189954, 'E8'), (1871189985, 'E8'), (1871190000, 'E8'), (1871190033, 'E8'), (1871190048, 'E8'), (1871190081, 'E8'), (1871190096, 'E8'), (1871190131, 'E8'), (1871190144, 'E8'), (1871190166, 'E8'), (1871190179, 'E8'), (1871190211, 'E8'), (1871190226, 'E8'), (1871190249, 'E8'), (1871190262, 'E8'), (1871190295, 'E8'), (1871190308, 'E8'), (1871190422, 'E8'), (1871190434, 'E8'), (1871190467, 'E8'), (1871190482, 'E8'), (1871190517, 'E8'), (1871190532, 'E8'), (1871190563, 'E8'), (1871190578, 'E8'), (1871190613, 'E8'), (1871190626, 'E8'), (1871190649, 'E8'), (1871190662, 'E8'), (1871190693, 'E8'), (1871190708, 'E8'), (1871190730, 'E8'), (1871190743, 'E8'), (1871190776, 'E8'), (1871190789, 'E8'), (1871190898, 'E8'), (1871190912, 'E8'), (1871190975, 'E8'), (1871190985, 'E8'), (1871191005, 'E8'), (1871191015, 'E8'), (1871191037, 'E8'), (1871191047, 'E8'), (1871191060, 'E8'), (1871191070, 'E8'), (1871191093, 'E8'), (1871191103, 'E8'), (1871191122, 'E8'), (1871191132, 'E8'), (1871193920, 'E8'), (1871193934, 'E8'), (1871193948, 'E8'), (1871193963, 'E8'), (1871193978, 'E8'), (1871193993, 'E8'), (1871194008, 'E8'), (1871194023, 'E8'), (1871194038, 'E8'), (1871194077, 'E8'), (1871194109, 'E8'), (1871194141, 'E8'), (1871194176, 'E8'), (1871194208, 'E8'), (1871194243, 'E8'), (1871194274, 'E8'), (1871194305, 'E8'), (1871194339, 'E8'), (1871194529, 'E8'), (1871194545, 'E8'), (1871194565, 'E8'), (1871194582, 'E8'), (1871194628, 'E8'), (1871194644, 'E8'), (1871194661, 'E8'), (1871194681, 'E8'), (1871194698, 'E8'), (1871194715, 'E8'), (1871194738, 'E8'), (1871194755, 'E8'), (1871194772, 'E8'), (1871196216, 'E8'), (1871196228, 'E8'), (1871196270, 'E8'), (1871196285, 'E8'), (1871196440, 'E8'), (1871196450, 'E8'), (1871196461, 'E8'), (1871196559, 'E8'), (1871196578, 'E8'), (1871196606, 'E8'), (1871196616, 'E8'), (1871196632, 'E8'), (1871196642, 'E8'), (1871196821, 'E8'), (1871196891, 'E8'), (1871196906, 'E8'), (1871196924, 'E8'), (1871196939, 'E8'), (1871196983, 'E8'), (1871196998, 'E8'), (1871197016, 'E8'), (1871197031, 'E8'), (1871197075, 'E8'), (1871197090, 'E8'), (1871197140, 'E8'), (1871197160, 'E8'), (1871197180, 'E8'), (1871197238, 'E8'), (1871197250, 'E8'), (1871197262, 'E8'), (1871197295, 'E8'), (1871197308, 'E8'), (1871197322, 'E8'), (1871197425, 'E8'), (1871232226, 'E8'), (1871232250, 'E8'), (1871237436, 'E8'), (1871237476, 'E8'), (1871237542, 'E8'), (1871237584, 'E8'), (1871238306, 'E8'), (1871238360, 'E8'), (1871240902, 'E8'), (1871240974, 'E8'), (1871241133, 'E8'), (1871241148, 'E8'), (1871241163, 'E8'), (1871250328, 'E8'), (1871250346, 'E8'), (1871250364, 'E8'), (1871256347, 'E8'), (1871256377, 'E8'), (1871256962, 'E8'), (1871257032, 'E8'), (1871260200, 'E8'), (1871260340, 'E8'), (1871260418, 'E8'), (1871269477, 'E8'), (1871269516, 'E8'), (1871269585, 'E8'), (1871269595, 'E8'), (1871269638, 'E8'), (1871269648, 'E8'), (1871310410, 'E8'), (1871310425, 'E8'), (1871337026, 'E8'), (1871337059, 'E8'), (1871337836, 'E8'), (1871337892, 'E8'), (1871338229, 'E8'), (1871338341, 'E8'), (1871338390, 'E8'), (1871343297, 'E8'), (1871343318, 'E8'), (1871347224, 'E8'), (1871347234, 'E8'), (1871355381, 'E8'), (1871355403, 'E8'), (1871355650, 'E8'), (1871355665, 'E8'), (1871356965, 'E8'), (1871356995, 'E8'), (1871357025, 'E8'), (1871369816, 'E8')], []),
    'FTOL': ([(1862446868, 'E8'), (1862447187, 'E8'), (1862447749, 'E8'), (1862465353, 'E8'), (1862465400, 'E8'), (1862468989, 'E8'), (1862469009, 'E8'), (1862469133, 'E8'), (1862469156, 'E8'), (1862469403, 'E8'), (1862469423, 'E8'), (1862473065, 'E8'), (1862473084, 'E8'), (1862486438, 'E8'), (1862486457, 'E8'), (1862486502, 'E8'), (1862486521, 'E8'), (1862499120, 'E8'), (1862499152, 'E8'), (1862520952, 'E8'), (1862521093, 'E8'), (1862521113, 'E8'), (1862521182, 'E8'), (1862521202, 'E8'), (1862527646, 'E8'), (1862527656, 'E8'), (1862535941, 'E8'), (1862535952, 'E8'), (1862535963, 'E8'), (1862535974, 'E8'), (1862536789, 'E8'), (1862536800, 'E8'), (1862536811, 'E8'), (1862536822, 'E8'), (1862537621, 'E8'), (1862537632, 'E8'), (1862537643, 'E8'), (1862537654, 'E8'), (1862538517, 'E8'), (1862538528, 'E8'), (1862538539, 'E8'), (1862538550, 'E8'), (1862540409, 'E8'), (1862540430, 'E8'), (1862540450, 'E8'), (1862540469, 'E8'), (1862543614, 'E8'), (1862543634, 'E8'), (1862544081, 'E8'), (1862544101, 'E8'), (1862545680, 'E8'), (1862545692, 'E8'), (1862561070, 'E8'), (1862561090, 'E8'), (1862561438, 'E8'), (1862561458, 'E8'), (1862610192, 'E8'), (1862610394, 'E8'), (1862611041, 'E8'), (1862611171, 'E8'), (1862611247, 'E8'), (1862611418, 'E8'), (1862612417, 'E8'), (1862614822, 'E8'), (1862615217, 'E8'), (1862615411, 'E8'), (1863271864, 'E8'), (1863271884, 'E8'), (1863271907, 'E8'), (1863271927, 'E8'), (1863272451, 'E8'), (1863272470, 'E8'), (1863277219, 'E8'), (1863277238, 'E8'), (1863277291, 'E8'), (1863277310, 'E8'), (1863277427, 'E8'), (1863277446, 'E8'), (1863282235, 'E8'), (1863282254, 'E8'), (1863283945, 'E8'), (1863283965, 'E8'), (1863283997, 'E8'), (1863284017, 'E8'), (1863297446, 'E8'), (1863297609, 'E8'), (1863349037, 'E8'), (1863349069, 'E8'), (1863349101, 'E8'), (1863349137, 'E8'), (1863352809, 'E8'), (1863352830, 'E8'), (1863352850, 'E8'), (1863352869, 'E8'), (1863359923, 'E8'), (1863359942, 'E8'), (1863380856, 'E8'), (1863380875, 'E8'), (1863380898, 'E8'), (1863380918, 'E8'), (1863384220, 'E8'), (1863384230, 'E8'), (1863384247, 'E8'), (1863384260, 'E8'), (1863389963, 'E8'), (1863389982, 'E8'), (1863390184, 'E8'), (1863390203, 'E8'), (1863390236, 'E8'), (1863390255, 'E8'), (1863394643, 'E8'), (1863395584, 'E8'), (1863395606, 'E8'), (1863395670, 'E8'), (1863395690, 'E8'), (1863395981, 'E8'), (1863396000, 'E8'), (1863402923, 'E8'), (1863402943, 'E8'), (1863402978, 'E8'), (1863402998, 'E8'), (1863406750, 'E8'), (1863406767, 'E8'), (1863406918, 'E8'), (1863406938, 'E8'), (1863409304, 'E8'), (1863418304, 'E8'), (1863434646, 'E8'), (1863434665, 'E8'), (1864057112, 'E8'), (1864057121, 'E8'), (1864057130, 'E8'), (1864059537, 'E8'), (1864059546, 'E8'), (1864059555, 'E8'), (1864064771, 'E8'), (1864064780, 'E8'), (1864066368, 'E8'), (1864165040, 'E8'), (1864165088, 'E8'), (1864252942, 'E8'), (1864259952, 'E8'), (1864260010, 'E8'), (1864322609, 'E8'), (1864410942, 'E8'), (1864425090, 'E8'), (1864425101, 'E8'), (1864439834, 'E8'), (1864439845, 'E8'), (1864561572, 'E8'), (1864571880, 'E8'), (1864576785, 'E8'), (1864576811, 'E8'), (1864580216, 'E8'), (1864580275, 'E8'), (1864580292, 'E8'), (1864583299, 'E8'), (1864637836, 'E8'), (1864637890, 'E8'), (1864866688, 'E8'), (1865708688, 'E8'), (1865733937, 'E8'), (1865844355, 'E8'), (1865844429, 'E8'), (1865844503, 'E8'), (1865844577, 'E8'), (1866040936, 'E8'), (1866043024, 'E8'), (1866044728, 'E8'), (1866064280, 'E8'), (1866114227, 'E8'), (1866119151, 'E8'), (1866122667, 'E8'), (1866122718, 'E8'), (1866152147, 'E8'), (1866162179, 'E8'), (1866169140, 'E8'), (1866169414, 'E8'), (1866169702, 'E8'), (1866170106, 'E8'), (1866170409, 'E8'), (1866170808, 'E8'), (1866171194, 'E8'), (1866173379, 'E8'), (1866173393, 'E8'), (1866185963, 'E8'), (1866186047, 'E8'), (1866186465, 'E8'), (1866186543, 'E8'), (1866187016, 'E8'), (1866187045, 'E8'), (1866187072, 'E8'), (1866187103, 'E8'), (1866199280, 'E8'), (1866304161, 'E8'), (1866305041, 'E8'), (1866305441, 'E8'), (1866305736, 'E8'), (1866314855, 'E8'), (1866318686, 'E8'), (1866318719, 'E8'), (1866318980, 'E8'), (1866319013, 'E8'), (1866321707, 'E8'), (1866324177, 'E8'), (1866324233, 'E8'), (1866324488, 'E8'), (1866324535, 'E8'), (1866324909, 'E8'), (1866324961, 'E8'), (1866354097, 'E8'), (1866354168, 'E8'), (1866376856, 'E8'), (1866378910, 'E8'), (1866379958, 'E8'), (1866399951, 'E8'), (1866430434, 'E8'), (1866430466, 'E8'), (1866430498, 'E8'), (1866430530, 'E8'), (1866430562, 'E8'), (1866430594, 'E8'), (1866430626, 'E8'), (1866434498, 'E8'), (1866434530, 'E8'), (1866434562, 'E8'), (1866434594, 'E8'), (1866444241, 'E8'), (1866445132, 'E8'), (1866445165, 'E8'), (1866445218, 'E8'), (1866445250, 'E8'), (1866445282, 'E8'), (1866445314, 'E8'), (1866445346, 'E8'), (1866445596, 'E8'), (1866445629, 'E8'), (1866456726, 'E8'), (1866456980, 'E8'), (1866457036, 'E8'), (1866458687, 'E8'), (1866458743, 'E8'), (1866483756, 'E8'), (1866483789, 'E8'), (1866483842, 'E8'), (1866483874, 'E8'), (1866483906, 'E8'), (1866483938, 'E8'), (1866483970, 'E8'), (1866484220, 'E8'), (1866484253, 'E8'), (1866504513, 'E8'), (1866507878, 'E8'), (1866507930, 'E8'), (1866528213, 'E8'), (1866528426, 'E8'), (1866528574, 'E8'), (1866528640, 'E8'), (1866551588, 'E8'), (1866551689, 'E8'), (1866554573, 'E8'), (1866560007, 'E8'), (1866568287, 'E8'), (1866933213, 'E8'), (1866933221, 'E8'), (1866937119, 'E8'), (1867102731, 'E8'), (1867103179, 'E8'), (1867111718, 'E8'), (1867112466, 'E8'), (1867117126, 'E8'), (1867117182, 'E8'), (1867117213, 'E8'), (1867122649, 'E8'), (1867125657, 'E8'), (1867129459, 'E8'), (1867168024, 'E8'), (1867169102, 'E8'), (1867171665, 'E8'), (1867173808, 'E8'), (1867176720, 'E8'), (1867178101, 'E8'), (1867178620, 'E8'), (1867186597, 'E8'), (1867187170, 'E8'), (1867187596, 'E8'), (1867218546, 'E8'), (1867219378, 'E8'), (1867219841, 'E8'), (1867223154, 'E8'), (1867223218, 'E8'), (1867223250, 'E8'), (1867225873, 'E8'), (1867228834, 'E8'), (1867229361, 'E8'), (1867229554, 'E8'), (1867229714, 'E8'), (1867230466, 'E8'), (1867230498, 'E8'), (1867230594, 'E8'), (1867230626, 'E8'), (1867230786, 'E8'), (1867232218, 'E8'), (1867233083, 'E8'), (1867233106, 'E8'), (1867233141, 'E8'), (1867233260, 'E8'), (1867237113, 'E8'), (1867237207, 'E8'), (1867244252, 'E8'), (1867244387, 'E8'), (1867244441, 'E8'), (1867246370, 'E8'), (1867247506, 'E8'), (1867249318, 'E8'), (1867273226, 'E8'), (1867318053, 'E8'), (1867326792, 'E8'), (1867326842, 'E8'), (1867328154, 'E8'), (1867328560, 'E8'), (1867395944, 'E8'), (1867398077, 'E8'), (1867398107, 'E8'), (1867398452, 'E8'), (1867398586, 'E8'), (1867399538, 'E8'), (1867407276, 'E8'), (1867407644, 'E8'), (1867411234, 'E8'), (1867430757, 'E8'), (1867438200, 'E8'), (1867440111, 'E8'), (1867440193, 'E8'), (1867440221, 'E8'), (1867442415, 'E8'), (1867442597, 'E8'), (1867444665, 'E8'), (1867446488, 'E8'), (1867447013, 'E8'), (1867450299, 'E8'), (1867477389, 'E8'), (1867480834, 'E8'), (1867481282, 'E8'), (1867481346, 'E8'), (1867485554, 'E8'), (1867485858, 'E8'), (1867490257, 'E8'), (1867500505, 'E8'), (1867510754, 'E8'), (1867510786, 'E8'), (1867510818, 'E8'), (1867510850, 'E8'), (1867518843, 'E8'), (1867531394, 'E8'), (1867555312, 'E8'), (1867557917, 'E8'), (1867557940, 'E8'), (1867559016, 'E8'), (1867559167, 'E8'), (1867559304, 'E8'), (1867559480, 'E8'), (1867559648, 'E8'), (1867559776, 'E8'), (1867559928, 'E8'), (1867560252, 'E8'), (1867566318, 'E8'), (1867566328, 'E8'), (1867569978, 'E8'), (1867570128, 'E8'), (1867658185, 'E8'), (1867662455, 'E8'), (1867665442, 'E8'), (1867665474, 'E8'), (1867667263, 'E8'), (1867667682, 'E8'), (1867667816, 'E8'), (1867667843, 'E8'), (1867667870, 'E8'), (1867668369, 'E8'), (1867673962, 'E8'), (1867673983, 'E8'), (1867681160, 'E8'), (1867683105, 'E8'), (1867683131, 'E8'), (1867698522, 'E8'), (1867699047, 'E8'), (1867711779, 'E8'), (1867713129, 'E8'), (1867713761, 'E8'), (1867713782, 'E8'), (1867714705, 'E8'), (1867714732, 'E8'), (1867715082, 'E8'), (1867715109, 'E8'), (1867715506, 'E8'), (1867715532, 'E8'), (1867720280, 'E8'), (1867720338, 'E8'), (1867730098, 'E8'), (1867755266, 'E8'), (1867756021, 'E8'), (1867756290, 'E8'), (1867758530, 'E8'), (1867759042, 'E8'), (1867761074, 'E8'), (1867763585, 'E8'), (1867763617, 'E8'), (1867763866, 'E8'), (1867764986, 'E8'), (1867766026, 'E8'), (1867766378, 'E8'), (1867766530, 'E8'), (1867766562, 'E8'), (1867766626, 'E8'), (1867767578, 'E8'), (1867768180, 'E8'), (1867770091, 'E8'), (1867770116, 'E8'), (1867773502, 'E8'), (1867773558, 'E8'), (1867773614, 'E8'), (1867773784, 'E8'), (1867773840, 'E8'), (1867773896, 'E8'), (1867774241, 'E8'), (1867774521, 'E8'), (1867775027, 'E8'), (1867775902, 'E8'), (1867780417, 'E8'), (1867780462, 'E8'), (1867780748, 'E8'), (1867780787, 'E8'), (1867790034, 'E8'), (1867812479, 'E8'), (1867812914, 'E8'), (1867814246, 'E8'), (1867824549, 'E8'), (1867824582, 'E8'), (1867826407, 'E8'), (1867828258, 'E8'), (1867917615, 'E8'), (1867919270, 'E8'), (1867922913, 'E8'), (1867922966, 'E8'), (1867960725, 'E8'), (1867964965, 'E8'), (1867966689, 'E8'), (1867966808, 'E8'), (1867969745, 'E8'), (1867980785, 'E8'), (1867986317, 'E8'), (1868017058, 'E8'), (1868020706, 'E8'), (1868026531, 'E8'), (1868026786, 'E8'), (1868026850, 'E8'), (1868027538, 'E8'), (1868028425, 'E8'), (1868037090, 'E8'), (1868041617, 'E8'), (1868044145, 'E8'), (1868064994, 'E8'), (1868074630, 'E8'), (1868074762, 'E8'), (1868077591, 'E8'), (1868078408, 'E8'), (1868078455, 'E8'), (1868103802, 'E8'), (1868114341, 'E8'), (1868115517, 'E8'), (1868207078, 'E8'), (1868207166, 'E8'), (1868221774, 'E8'), (1868221862, 'E8'), (1868222741, 'E8'), (1868222883, 'E8'), (1868253555, 'E8'), (1868266919, 'E8'), (1868269661, 'E8'), (1868273361, 'E8'), (1868273658, 'E8'), (1868273713, 'E8'), (1868274122, 'E8'), (1868274411, 'E8'), (1868274579, 'E8'), (1868275295, 'E8'), (1868276379, 'E8'), (1868278301, 'E8'), (1868278616, 'E8'), (1868278643, 'E8'), (1868278688, 'E8'), (1868279047, 'E8'), (1868289184, 'E8'), (1868321554, 'E8'), (1868321602, 'E8'), (1868321634, 'E8'), (1868323201, 'E8'), (1868323233, 'E8'), (1868323681, 'E8'), (1868326369, 'E8'), (1868327202, 'E8'), (1868327234, 'E8'), (1868327266, 'E8'), (1868327298, 'E8'), (1868327330, 'E8'), (1868327458, 'E8'), (1868327490, 'E8'), (1868329890, 'E8'), (1868332610, 'E8'), (1868333650, 'E8'), (1868333954, 'E8'), (1868334754, 'E8'), (1868335235, 'E8'), (1868335259, 'E8'), (1868335283, 'E8'), (1868340257, 'E8'), (1868340402, 'E8'), (1868340650, 'E8'), (1868341203, 'E8'), (1868345760, 'E8'), (1868371410, 'E8'), (1868409340, 'E8'), (1868410060, 'E8'), (1868412386, 'E8'), (1868444247, 'E8'), (1868458152, 'E8'), (1868463259, 'E8'), (1868482292, 'E8'), (1868482328, 'E8'), (1868482374, 'E8'), (1868488092, 'E8'), (1868490382, 'E8'), (1868492186, 'E8'), (1868495547, 'E8'), (1868497346, 'E8'), (1868503180, 'E8'), (1868504364, 'E8'), (1868581586, 'E8'), (1868585077, 'E8'), (1868585735, 'E8'), (1868588977, 'E8'), (1868592642, 'E8'), (1868592690, 'E8'), (1868592738, 'E8'), (1868592770, 'E8'), (1868595346, 'E8'), (1868599427, 'E8'), (1868618906, 'E8'), (1868619431, 'E8'), (1868619946, 'E8'), (1868620471, 'E8'), (1868623305, 'E8'), (1868633379, 'E8'), (1868636000, 'E8'), (1868639430, 'E8'), (1868639467, 'E8'), (1868640332, 'E8'), (1868640361, 'E8'), (1868640390, 'E8'), (1868640421, 'E8'), (1868643439, 'E8'), (1868647552, 'E8'), (1868648144, 'E8'), (1868677202, 'E8'), (1868679265, 'E8'), (1868679298, 'E8'), (1868679362, 'E8'), (1868679458, 'E8'), (1868679490, 'E8'), (1868681874, 'E8'), (1868687233, 'E8'), (1868687290, 'E8'), (1868696978, 'E8'), (1868708963, 'E8'), (1868719672, 'E8'), (1868720094, 'E8'), (1868733707, 'E8'), (1868746943, 'E8'), (1868751087, 'E8'), (1868751143, 'E8'), (1868775214, 'E8'), (1868775272, 'E8'), (1868778360, 'E8'), (1868778417, 'E8'), (1868784568, 'E8'), (1868784626, 'E8'), (1868785980, 'E8'), (1868785989, 'E8'), (1868787345, 'E8'), (1868787403, 'E8'), (1868811057, 'E8'), (1868811153, 'E8'), (1868889169, 'E8'), (1868893833, 'E8'), (1868893890, 'E8'), (1868894061, 'E8'), (1868963290, 'E8'), (1868963348, 'E8'), (1868982987, 'E8'), (1868984169, 'E8'), (1868984931, 'E8'), (1868986453, 'E8'), (1868992587, 'E8'), (1868996072, 'E8'), (1868997956, 'E8'), (1868998318, 'E8'), (1869064636, 'E8'), (1869064694, 'E8'), (1869090555, 'E8'), (1869186561, 'E8'), (1869186769, 'E8'), (1869187149, 'E8'), (1869187261, 'E8'), (1869187708, 'E8'), (1869188036, 'E8'), (1869188158, 'E8'), (1869188640, 'E8'), (1869189088, 'E8'), (1869189470, 'E8'), (1869189998, 'E8'), (1869309891, 'E8'), (1869309947, 'E8'), (1869312614, 'E8'), (1869312634, 'E8'), (1869312665, 'E8'), (1869312685, 'E8'), (1869394065, 'E8'), (1870033500, 'E8'), (1870033526, 'E8'), (1870072675, 'E8'), (1870072714, 'E8'), (1871196834, 'E8'), (1871232455, 'E8'), (1871232513, 'E8'), (1871232609, 'E8'), (1871232667, 'E8'), (1871237549, 'E8'), (1871237591, 'E8'), (1871238313, 'E8'), (1871238367, 'E8'), (1871248573, 'E8'), (1871248701, 'E8'), (1871256395, 'E8'), (1871256404, 'E8'), (1871256473, 'E8'), (1871260157, 'E8'), (1871260297, 'E8'), (1871297435, 'E8'), (1871308736, 'E8'), (1871327790, 'E8'), (1871357126, 'E8'), (1871359801, 'E8'), (1863299904, 'E9'), (1863395239, 'E9')], []),
}
CALLERS = {
    'K1': [
        (0x6f5dda57, 'E8', 0x6f5dd9f0, 0x6f5dda68, 44, 'cfe3f8e5fe6660396fd36fbe69a7e5632317e8dc2566fbbf84ba60806594ec78'),
        (0x6f5dfd52, 'E8', 0x6f5dfb50, 0x6f5e02e8, 604, 'b86b1837b94d7e7817c5e6fe7c70bd1d11f1f37dd4d74106f69dfe0d4fd4ac2f'),
        (0x6f5e2aa0, 'E8', 0x6f5e2960, 0x6f5e2b83, 187, '40f12b8484292f1716fa742cf71c780fc55bd5f8fdbc38f2b6f5c1459bae09b0'),
        (0x6f1fb864, 'E9', 0x6f1fb830, 0x6f1fb869, 26, '372f70ee5eb7adaf408aee2212d20a7fd78c13d62a1c46b8afb4d534d8689913'),
    ],
    'K1t': [
        (0x6f41e163, 'E9', 0x6f41e160, 0x6f41e168, 2, '65274799cacebbd6499734c0bc41fea3f972d095cbd43385222a3a626da9b3b5'),
    ],
    'K2': [
        (0x6f476df5, 'E8', 0x6f476cc0, 0x6f476f7b, 234, '2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3'),
        (0x6f47a552, 'E8', 0x6f47a520, 0x6f47a593, 42, 'fd1163960ed53764f0e54ea3beb3ca4ce9dbdcbcf5603bb4e73ccd01724155b6'),
        (0x6f47fbab, 'E8', 0x6f47fb50, 0x6f47fd7b, 172, '304b188cef6e75a17c5fe9fd164d35c536be372aea53efa7d985cb73410db1e9'),
        (0x6f4811f9, 'E8', 0x6f481150, 0x6f481204, 62, '29f9840649d851f079f779fe0ffb6a5d595278bb6c4c4c38aafc78d873839ab3'),
        (0x6f50fa1e, 'E8', 0x6f50f910, 0x6f50fa82, 131, 'c73eac35908f7045621e3f78c9f88a5c7d2f34fceff153c24ce3e963e32c0c0d'),
        (0x6f515937, 'E8', 0x6f515890, 0x6f51594c, 67, 'c1eac154e82580bc4a448d329faedb037678fdf89f7be154b197c30f94fa3691'),
        (0x6f586314, 'E8', 0x6f586210, 0x6f586324, 100, '514335ec70afc3a41bfd7c33073ac11caa3c66074e8f8edec8e98d4c2d946e49'),
        (0x6f613e5d, 'E8', 0x6f613e20, 0x6f613eef, 75, '1b14bc6a148feee0250c369850b79a1a46d8f8dcb12a5d389f132bdccd49a837'),
        (0x6f62caf3, 'E8', 0x6f62cac0, 0x6f62cafe, 24, '6902a93bc5cd65a33c5940784518770b8386ed1f9ed05c27c50084ec7fa35bc4'),
    ],
    'K2a': [
        (0x6f47606f, 'E8', 0x6f475eb0, 0x6f4763ec, 391, '4caac23bb1b4b3f0a28a897a22d41f12f70ec43c8d67e1e24d1aef7ad28149b3'),
        (0x6f47fb25, 'E8', 0x6f47faf0, 0x6f47fb2f, 24, '627d4b22cd09270224ae98a380fd0a8f56e1a487a29d0caa1c6c7d509953580e'),
        (0x6f47b90f, 'E9', 0x6f47b900, 0x6f47b916, 10, '0247a7e8c9ec8285d3553085e22ccb5928012b7f73ad734cb503589525cdcb0d'),
    ],
    'K3': [
        (0x6f47fcd4, 'E8', 0x6f47fb50, 0x6f47fd7b, 172, '304b188cef6e75a17c5fe9fd164d35c536be372aea53efa7d985cb73410db1e9'),
        (0x6f4816d0, 'E8', 0x6f481620, 0x6f481703, 78, '166bb02226c52edec88faa18da977c6e2eb07f0dfe7957afa675abd0b97396e2'),
    ],
    'K4': [
        (0x6f477aa6, 'E8', 0x6f477a50, 0x6f477e44, 341, '929d000725efad5197415ffbd715505a68a78f2a2fec3bdde60e5ee248c7e527'),
        (0x6f47fd1f, 'E8', 0x6f47fb50, 0x6f47fd7b, 172, '304b188cef6e75a17c5fe9fd164d35c536be372aea53efa7d985cb73410db1e9'),
        (0x6f5dd162, 'E8', 0x6f5dd080, 0x6f5dd222, 131, '5cfde70514c1bbe5cebb6b8664875daabf596efa6f05f75821e46e52cd98d6dc'),
        (0x6f5dea5e, 'E8', 0x6f5dea00, 0x6f5deb57, 110, '7a58e0b9aa1c81caf4734c176833f2e9b26a570cd6245e2593f80bb4bb3db36c'),
        (0x6f5e2c43, 'E8', 0x6f5e2c20, 0x6f5e2d31, 81, '29c1a8a5e2f18672cc5e2103355d78b92ccd61ad926eda3a383b7af10687fefc'),
    ],
    'K5': [
        (0x6f5dd1fe, 'E8', 0x6f5dd080, 0x6f5dd222, 131, '5cfde70514c1bbe5cebb6b8664875daabf596efa6f05f75821e46e52cd98d6dc'),
        (0x6f673bfc, 'E8', 0x6f673b30, 0x6f673c24, 76, '64ac7fbcb49c5e9524ceef9c32584e8fba8df9a83ac3866338950d1cdf8b6282'),
    ],
    'M2': [
        (0x6f1fa8ba, 'E8', 0x6f1fa8a0, 0x6f1fa8e9, 32, 'ee3dc0e095e5046d9b05402c7de6bd4127a5c3b3c936b48ad75ab8a964b9ee1e'),
        (0x6f1faa1d, 'E8', 0x6f1faa00, 0x6f1faa33, 25, 'f66f3c2db06e7cc497d1ea3187a99397aec0faa7fd5e174081f452af37ae413a'),
        (0x6f1faf2a, 'E8', 0x6f1faf10, 0x6f1faf4c, 28, 'e32c0a59e95d95f050968700fce35f0ff794e2069f43cca23ac1dbbf2e3f0605'),
        (0x6f1fb5aa, 'E8', 0x6f1fb590, 0x6f1fb5cc, 26, '8a0b68b069fce94cd4d806bb9d1a9ce144552bbcfb08c59546b317b0193c2cc6'),
        (0x6f42fbc7, 'E8', 0x6f42fb90, 0x6f42fc54, 68, '603bf2b20018e18e85be866e9d02f6aea056dfd0a067358519a5423db7d7658c'),
        (0x6f42fbd6, 'E8', 0x6f42fb90, 0x6f42fc54, 68, '603bf2b20018e18e85be866e9d02f6aea056dfd0a067358519a5423db7d7658c'),
        (0x6f42fc00, 'E8', 0x6f42fb90, 0x6f42fc54, 68, '603bf2b20018e18e85be866e9d02f6aea056dfd0a067358519a5423db7d7658c'),
        (0x6f44092f, 'E8', 0x6f4408f0, 0x6f440986, 60, '495d211d1066191f60661638255ba05c8c701f90f4931d1fa7680c7bf2708367'),
        (0x6f451abf, 'E8', 0x6f451ab0, 0x6f451b09, 43, '2b5fa28bda9ffa81c86c9d04c74db6f13f9c04476e61a997ffb162fa449624b4'),
        (0x6f466045, 'E8', 0x6f466030, 0x6f4660e0, 69, 'f001bc4659b40f288b13ef34c65ef66f6f7f12c133a7d08461cda892a359ad85'),
        (0x6f466054, 'E8', 0x6f466030, 0x6f4660e0, 69, 'f001bc4659b40f288b13ef34c65ef66f6f7f12c133a7d08461cda892a359ad85'),
        (0x6f46608a, 'E8', 0x6f466030, 0x6f4660e0, 69, 'f001bc4659b40f288b13ef34c65ef66f6f7f12c133a7d08461cda892a359ad85'),
        (0x6f47a23f, 'E8', 0x6f47a160, 0x6f47a2f0, 148, 'f922a13ad2fa5a8a0ed663e5860152560d7c15056d0d89a11de5c7c7ff178f4e'),
        (0x6f47b8e1, 'E8', 0x6f47b8c0, 0x6f47b8fe, 26, '69cd18b42ffc22304d1ad9e49d479a0999227f4dab87d3f1b766530edd53944a'),
        (0x6f4e3a6f, 'E8', 0x6f4e3a60, 0x6f4e3ab5, 34, '19524dc2090616c9b062e4a8f3388a517687196434e87c25561241ce8611aad1'),
        (0x6f503075, 'E8', 0x6f503070, 0x6f503087, 6, 'ddc37a6ee210bde39727ac896aa50c866d869186edc90c7751cab08ac595368f'),
        (0x6f5093d2, 'E8', 0x6f5093b0, 0x6f5093e9, 21, '16495ead0c9a4226124ab82943115a89c4c8180e511f2aa79ab97a5bd3908221'),
        (0x6f586295, 'E8', 0x6f586210, 0x6f586324, 100, '514335ec70afc3a41bfd7c33073ac11caa3c66074e8f8edec8e98d4c2d946e49'),
        (0x6f5dd986, 'E8', 0x6f5dd920, 0x6f5dd9f0, 81, '111063353d8209da565d9bece27651a0fd89c1d61237fecec1a2fb740c7ed48e'),
    ],
    'M3': [
        (0x6f8a531c, 'E8', 0x6f8a51c0, 0x6f8a5397, 159, '0c742ab4bd95aecd2fb947abf4d851ef8c7e9da3c0ef59c350890bf51da77864'),
        (0x6f8a5a4a, 'E8', 0x6f8a58c0, 0x6f8a5aab, 140, '7df4168b59b9b96fd87249331eef444983dac1c6526cd95f643508559bd7b035'),
        (0x6f8a6d84, 'E8', 0x6f8a65c0, 0x6f8a70f3, 805, 'eff2e2f67b5767d3f7db65f8ef55f33a8248d9c2cceb4c075b4ea365dd77a2c7'),
        (0x6f8a8dbc, 'E8', 0x6f8a8ad0, 0x6f8a8e8b, 316, 'a9c5b3111c6d6f9c155920ba67c43dfdbb66b12f8f386dd267fc021154b41d84'),
        (0x6f8ad54f, 'E8', 0x6f8ad370, 0x6f8ad5f9, 222, '797f31ee6a90a95e6c9b75319e1c5a7145c847a99c5eb3806eff8a260f8e3337'),
    ],
    'R2': [
        (0x6f25cb16, 'E8', 0x6f25cac0, 0x6f25cbcb, 102, '7f382b5b076292e6d909225de91bec4c43e2cf0d7c9c310cb4c48e740256c00d'),
        (0x6f3dafca, 'E8', 0x6f3daf00, 0x6f3db029, 104, '16700ea79d3ed7c73322b965fdca720d9f64336691e24da64ded64bb79be4ddc'),
        (0x6f3edf3e, 'E8', 0x6f3edea0, 0x6f3edfc4, 102, '25170f5a24f3ed1fa580e293e3452524e318bfb85d2156bb53b35440015abc4b'),
        (0x6f3ee18c, 'E8', 0x6f3ee120, 0x6f3ee1e0, 70, '83fdeb5f0c659d6bdc5cd05e3023a794fa995df0a44b5a4ea5161949155c35f2'),
        (0x6f3ee243, 'E8', 0x6f3ee1e0, 0x6f3ee297, 68, '0bbd37d1de8545d202e7fa51ced1853405be69f560967aaedbc73c0675087509'),
        (0x6f3ee31c, 'E8', 0x6f3ee2a0, 0x6f3ee370, 74, '70e78d63539413c2412e112692c4993e4e6e58d639af317406a074ad6d19785e'),
        (0x6f3fee34, 'E8', 0x6f3fecb0, 0x6f3feea7, 166, 'ef68acc3691c0709d75ab0d37de8994bec6c1ce094612bf675724350c49a0e93'),
        (0x6f414b91, 'E8', 0x6f414b40, 0x6f414be5, 61, '3838b82ee94eaa8c2a930fea5b75ae9c95abd661930893752709e0f69417018a'),
        (0x6f418e63, 'E8', 0x6f418dd0, 0x6f418edd, 94, '20f0c63b70079bab865424617f469eec1ed48df456b4dc3ff7b9286551eeecba'),
        (0x6f506e09, 'E8', 0x6f506d60, 0x6f506eb0, 117, 'c7d3da09da5121487785f71f804f384a77964e979728f93a2b9430a190623ca6'),
        (0x6f507bff, 'E8', 0x6f507b80, 0x6f507c79, 83, '0e4a5d5d1b2f335b1523ec4a0c761158b7d231b42ee284225994d96258a784aa'),
        (0x6f512ce5, 'E8', 0x6f512c90, 0x6f512d5b, 70, '5e4a3e70b5c9699615406edef24bfcc96f8a30095f7f1a14fd8709c840d37eec'),
        (0x6f56f31c, 'E8', 0x6f56f210, 0x6f56f460, 195, '9147ca2ac28ebc201b770d795bd6a1c462827b556d0aa9e726a7e3f865a75ed8'),
        (0x6f5e8a8d, 'E8', 0x6f5e8a30, 0x6f5e8ae7, 65, '08b54cf6f04da27e78a7c16a2f26f3fff2068e985bd842c7528c865e5dcc91c5'),
        (0x6f5e8bbc, 'E8', 0x6f5e8b50, 0x6f5e8c16, 69, '6cffc550c5ac8d4ea24ab54e83a381e87d3e35e4c8bd95de64da6a12c82f3f98'),
        (0x6f5e8c7f, 'E8', 0x6f5e8c20, 0x6f5e8cf4, 75, '23d69489b528af1e6978ed5eb96fa0ed9b00efe1962395008f5470af42d06e61'),
        (0x6f5e8d5d, 'E8', 0x6f5e8d00, 0x6f5e8db7, 65, '722632739be3c4bef82cdc8bcab791b1ab93c881e8c807bf22d6d7d7d9c2c43d'),
        (0x6f5e8e2f, 'E8', 0x6f5e8de0, 0x6f5e8e89, 59, '6b8da4f1c64230d917e66e88124a6a12bf35bec9b112df2a54f0d768acfff44e'),
        (0x6f5e8f13, 'E8', 0x6f5e8eb0, 0x6f5e8f6d, 68, 'e5947722717567384fc36ea7d298ae8a57ca0ea3e1a4ed86c14aae259700cd30'),
        (0x6f5e8fdf, 'E8', 0x6f5e8f70, 0x6f5e9039, 70, '2609a83448874906f7056ae8c3ff43f6b758a4a584cb35b7f95bbc9d037bbafc'),
        (0x6f5e908f, 'E8', 0x6f5e9040, 0x6f5e9103, 66, 'b923ed3fafdfcc7a806b27369f0b045f86277ff46ba514875aaaaa907bd01902'),
        (0x6f5e9189, 'E8', 0x6f5e9110, 0x6f5e91e3, 73, '1fb2972ea4b735d7354e2d5ee96f8b8e4d4276c579ee7ab2bf8801e6b63984c9'),
        (0x6f5e92ad, 'E8', 0x6f5e9250, 0x6f5e9307, 65, '1cef6182ad3b7a11dc31a26a9f511debf31e49ae1e931259d9d95c501d1c52c3'),
        (0x6f5e9389, 'E8', 0x6f5e9310, 0x6f5e93e3, 72, '6b1826d88c60d7a5fe2f1796a64e7ba162146b818cc6519c509ca33cf9aca267'),
        (0x6f5e943f, 'E8', 0x6f5e93f0, 0x6f5e9499, 59, 'b9e1b8064ca7661e370bb467da2ac59ffca0f4f39c8fddd8afccc0e09b227ff9'),
        (0x6f5e94f6, 'E8', 0x6f5e94a0, 0x6f5e9550, 61, '4bcd9cf2fac19157e8d17d7bd4e72bbb8e607b9ee7152ab0629b2957142d5709'),
        (0x6f5e95dc, 'E8', 0x6f5e9570, 0x6f5e9636, 69, '2aae5f1bad36a233ecb9a27c16ffad1b649ee5c4ce0c0f33f83fb6e14d98469e'),
        (0x6f5e988f, 'E8', 0x6f5e9840, 0x6f5e98e9, 59, 'a415c85c736f74732a640fc341c0842b2b607038a64ff4de3daf379caf4aa2c3'),
        (0x6f5e995c, 'E8', 0x6f5e98f0, 0x6f5e99b6, 69, '82a14a91e93a75203e5909f2b3ad0b677d048f329989b9566e2ea2d4b6a853f2'),
        (0x6f5e9a2e, 'E8', 0x6f5e99c0, 0x6f5e9aa3, 79, '1286c469d46ceef1e9dab39d58d3faf78ec6b185019cce2e255e292731236512'),
        (0x6f5e9aff, 'E8', 0x6f5e9ab0, 0x6f5e9b59, 59, '9f5d36ff299aa0fabd69c8f54d94d7ca25a3b893e3caea155a4a61a917a134af'),
        (0x6f5e9be3, 'E8', 0x6f5e9b80, 0x6f5e9c57, 75, 'be6b755aa91f124e2cc4d548f5a9ac948171194c2c2d92adde8a67896d924378'),
        (0x6f5e9d03, 'E8', 0x6f5e9ca0, 0x6f5e9d5d, 68, 'bb10eea45d2e024c607e1b77a99cfa403453e2b6421aa6c9dfdce0b42bd9a374'),
        (0x6f624e02, 'E8', 0x6f624d60, 0x6f624f76, 171, 'd101e9ddd884fb5d1791713e3786e5a4d19089c131ce8fb99a8f9db093799c93'),
        (0x6f6b20d0, 'E8', 0x6f6b1ea0, 0x6f6b21f9, 287, 'c8078635eef4a18e3c19e410492e79aef78218f97672c0c97ed7256d7e99234e'),
        (0x6f6b285a, 'E8', 0x6f6b26c0, 0x6f6b2962, 228, 'cbbb402dcad9c94f0ab5795093dbd3c07242a9a8c59d4c98a13e3de66578e5f5'),
        (0x6f6bc719, 'E8', 0x6f6bc6c0, 0x6f6bc7d3, 90, 'e7456f0aaa34d7df2cb3f9a9361ccdd790c864510717bbb00b68ea7f7b51ba59'),
        (0x6f8a8034, 'E8', 0x6f8a7ea0, 0x6f8a8365, 334, '7223c725f9af8386b0a4774e154efb0062d2949d5d8aa29c5a85c23a3c93945c'),
        (0x6f8a808a, 'E8', 0x6f8a7ea0, 0x6f8a8365, 334, '7223c725f9af8386b0a4774e154efb0062d2949d5d8aa29c5a85c23a3c93945c'),
        (0x6f8a80e0, 'E8', 0x6f8a7ea0, 0x6f8a8365, 334, '7223c725f9af8386b0a4774e154efb0062d2949d5d8aa29c5a85c23a3c93945c'),
        (0x6f8a8136, 'E8', 0x6f8a7ea0, 0x6f8a8365, 334, '7223c725f9af8386b0a4774e154efb0062d2949d5d8aa29c5a85c23a3c93945c'),
    ],
    'T1': [
        (0x6f3585e7, 'E8', 0x6f3585d0, 0x6f3585ee, 14, 'a0997718e0372be875c0512a3ceeef75d2484df9ad7177974fff955cd4f2c7e6'),
    ],
}
PINS = [
    ('K1.all', 0x6f41e160, 8, '8b496ce9482fc1ff', 'mov ecx, dword ptr [ecx + 0x6c]|jmp 0x6f0310b0'),
    ('K1t.all', 0x6f0310b0, 28, '85c9741581f9ff000000770d518b0db05fbc6fe8588c0d00c333c0c3', 'test ecx, ecx|je 0x6f0310c9|cmp ecx, 0xff|ja 0x6f0310c9|push ecx|mov ecx, dword ptr [0x6fbc5fb0]|call 0x6f109d20|ret|xor eax, eax|ret'),
    ('K1t.shim', 0x6f109d20, 15, '558bec8b89500200005de9217c0000', 'push ebp|mov ebp, esp|mov ecx, dword ptr [ecx + 0x250]|pop ebp|jmp 0x6f111950'),
    ('K2.gate', 0x6f47faf0, 12, '558bec837d0800568bf17527', 'push ebp|mov ebp, esp|cmp dword ptr [ebp + 8], 0|push esi|mov esi, ecx|jne 0x6f47fb23'),
    ('K2.probe', 0x6f47fafc, 9, 'e8df83ffff85c0751e', 'call 0x6f477ee0|test eax, eax|jne 0x6f47fb23'),
    ('K2.issue', 0x6f47fb05, 25, '506a015668ad010d0068f879be6f8d8e80020000e8e23bbcff', 'push eax|push 1|push esi|push 0xd01ad|push 0x6fbe79f8|lea ecx, [esi + 0x280]|call 0x6f043700'),
    ('K2.ret4', 0x6f47fb1e, 5, '5e5dc20400', 'pop esi|pop ebp|ret 4'),
    ('K2.else', 0x6f47fb23, 12, '8bcee8d6a0ffff5e5dc20400', 'mov ecx, esi|call 0x6f479c00|pop esi|pop ebp|ret 4'),
    ('K2a.head', 0x6f479c00, 15, '558bec5156578bf9814f2000040000', 'push ebp|mov ebp, esp|push ecx|push esi|push edi|mov edi, ecx|or dword ptr [edi + 0x20], 0x400'),
    ('K2a.clear', 0x6f479c0f, 11, '8d8f80020000e8d698bcff', 'lea ecx, [edi + 0x280]|call 0x6f0434f0'),
    ('K2a.misc', 0x6f479c1a, 20, '6a0068fce09a6fba141b956f8d4dfce88208bbff', 'push 0|push 0x6f9ae0fc|mov edx, 0x6f951b14|lea ecx, [ebp - 4]|call 0x6f02a4b0'),
    ('K2a.issue', 0x6f479c2e, 25, '6a006a005768ae010d008d45fc508d8f80020000e8b99abcff', 'push 0|push 0|push edi|push 0xd01ae|lea eax, [ebp - 4]|push eax|lea ecx, [edi + 0x280]|call 0x6f043700'),
    ('K2a.tail', 0x6f479c47, 6, '5f5e8be55dc3', 'pop edi|pop esi|mov esp, ebp|pop ebp|ret'),
    ('K3.gate', 0x6f4799e0, 15, '558bec578bf9f74720000100007451', 'push ebp|mov ebp, esp|push edi|mov edi, ecx|test dword ptr [edi + 0x20], 0x100|je 0x6f479a40'),
    ('K3.callees', 0x6f4799ef, 20, '568b75088bcee856e31f006a138bcee8bddc1f00', 'push esi|mov esi, dword ptr [ebp + 8]|mov ecx, esi|call 0x6f677d50|push 0x13|mov ecx, esi|call 0x6f6776c0'),
    ('K3.sel', 0x6f479a03, 12, '837d0c008bce8b066a01741b', 'cmp dword ptr [ebp + 0xc], 0|mov ecx, esi|mov eax, dword ptr [esi]|push 1|je 0x6f479a2a'),
    ('K3.vt90', 0x6f479a0f, 27, '8b80900000006a026a04ffd0816720fffeffffddd85e5f5dc20800', 'mov eax, dword ptr [eax + 0x90]|push 2|push 4|call eax|and dword ptr [edi + 0x20], 0xfffffeff|fstp st(0)|pop esi|pop edi|pop ebp|ret 8'),
    ('K3.vt8c', 0x6f479a2a, 27, '8b808c0000006a006a04ffd0816720fffeffffddd85e5f5dc20800', 'mov eax, dword ptr [eax + 0x8c]|push 0|push 4|call eax|and dword ptr [edi + 0x20], 0xfffffeff|fstp st(0)|pop esi|pop edi|pop ebp|ret 8'),
    ('K4.all', 0x6f676ef0, 3, 'c20400', 'ret 4'),
    ('K5.all', 0x6f656a50, 33, '8b81a001000081c19c010000230183f8ff740de8e8d69eff85c07404836020fbc3', 'mov eax, dword ptr [ecx + 0x1a0]|add ecx, 0x19c|and eax, dword ptr [ecx]|cmp eax, -1|je 0x6f656a70|call 0x6f044150|test eax, eax|je 0x6f656a70|and dword ptr [eax + 0x20], 0xfffffffb|ret'),
    ('T2.seh', 0x6f5e94a0, 37, '558bec6aff68d8ca916f64a10000000050515657a174a7b66f33c5508d45f464a300000000', 'push ebp|mov ebp, esp|push -1|push 0x6f91cad8|mov eax, dword ptr fs:[0]|push eax|push ecx|push esi|push edi|mov eax, dword ptr [0x6fb6a774]|xor eax, ebp|push eax|lea eax, [ebp - 0xc]|mov dword ptr fs:[0], eax'),
    ('T2.first', 0x6f5e94c5, 7, '8bf1e814a80200', 'mov esi, ecx|call 0x6f613ce0'),
    ('T2.owner', 0x6f5e94cc, 14, '8b463085c075078bcee806f6a4ff', 'mov eax, dword ptr [esi + 0x30]|test eax, eax|jne 0x6f5e94da|mov ecx, esi|call 0x6f038ae0'),
    ('T2.factory', 0x6f5e94da, 33, '6a005668dc81bb6f68aa010d00688c82bb6f8d4df0518d8864010000e84559a5ff', 'push 0|push esi|push 0x6fbb81dc|push 0xd01aa|push 0x6fbb828c|lea ecx, [ebp - 0x10]|push ecx|lea ecx, [eax + 0x164]|call 0x6f03ee40'),
    ('T2.addref', 0x6f5e94fb, 18, '8bf88b0fc745fc0000000085c97403ff4104', 'mov edi, eax|mov ecx, dword ptr [edi]|mov dword ptr [ebp - 4], 0|test ecx, ecx|je 0x6f5e950d|inc dword ptr [ecx + 4]'),
    ('T2.release_old', 0x6f5e950d, 19, '8b8e7401000085c97409ff490475048b01ff10', 'mov ecx, dword ptr [esi + 0x174]|test ecx, ecx|je 0x6f5e9520|dec dword ptr [ecx + 4]|jne 0x6f5e9520|mov eax, dword ptr [ecx]|call dword ptr [eax]'),
    ('T2.store', 0x6f5e9520, 11, '8b4df08b07898674010000', 'mov ecx, dword ptr [ebp - 0x10]|mov eax, dword ptr [edi]|mov dword ptr [esi + 0x174], eax'),
    ('T2.release_fac', 0x6f5e952b, 20, 'c745fcffffffff85c97409ff490475048b01ff10', 'mov dword ptr [ebp - 4], 0xffffffff|test ecx, ecx|je 0x6f5e953f|dec dword ptr [ecx + 4]|jne 0x6f5e953f|mov eax, dword ptr [ecx]|call dword ptr [eax]'),
    ('T2.epilogue', 0x6f5e953f, 17, '8b4df464890d00000000595f5e8be55dc3', 'mov ecx, dword ptr [ebp - 0xc]|mov dword ptr fs:[0], ecx|pop ecx|pop edi|pop esi|mov esp, ebp|pop ebp|ret'),
    ('T2n.all', 0x6f5e9550, 27, '6a006a015168bf010d0068dc81bb6f81c130010000e896a1a5ffc3', 'push 0|push 1|push ecx|push 0xd01bf|push 0x6fbb81dc|add ecx, 0x130|call 0x6f043700|ret'),
    ('T1.head', 0x6f34d500, 24, '558bec83ec30a13842be6f53568b7508570fb778288945e4', 'push ebp|mov ebp, esp|sub esp, 0x30|mov eax, dword ptr [0x6fbe4238]|push ebx|push esi|mov esi, dword ptr [ebp + 8]|push edi|movzx edi, word ptr [eax + 0x28]|mov dword ptr [ebp - 0x1c], eax'),
    ('T1.owner_gate', 0x6f34d518, 48, '8b06894df48bce897decff90ec00000033db8945e83bf80f94c3e8893500008bf88bce6a01897dfce81b1532008945e0', 'mov eax, dword ptr [esi]|mov dword ptr [ebp - 0xc], ecx|mov ecx, esi|mov dword ptr [ebp - 0x14], edi|call dword ptr [eax + 0xec]|xor ebx, ebx|mov dword ptr [ebp - 0x18], eax|cmp edi, eax|sete bl|call 0x6f350ac0|mov edi, eax|mov ecx, esi|push 1|mov dword ptr [ebp - 4], edi|call 0x6f66ea60|mov dword ptr [ebp - 0x20], eax'),
    ('T1.player_gates', 0x6f34d589, 50, 'ff75ec8b4de4ff75e8e839c9e7ff85c00f84a8020000ff75e88b4de4ff75ece863d1e7ff85c00f8492020000837de0007516', 'push dword ptr [ebp - 0x14]|mov ecx, dword ptr [ebp - 0x1c]|push dword ptr [ebp - 0x18]|call 0x6f1c9ed0|test eax, eax|je 0x6f34d847|push dword ptr [ebp - 0x18]|mov ecx, dword ptr [ebp - 0x1c]|push dword ptr [ebp - 0x14]|call 0x6f1ca710|test eax, eax|je 0x6f34d847|cmp dword ptr [ebp - 0x20], 0|jne 0x6f34d5d1'),
    ('T1.delay_read', 0x6f34d631, 20, '6a00686cb8986fba141b956f8d4d08e86bcecdff', 'push 0|push 0x6f98b86c|mov edx, 0x6f951b14|lea ecx, [ebp + 8]|call 0x6f02a4b0'),
    ('T1.delay_clamp', 0x6f34d645, 25, 'f30f1045080f2f051082bb6f8b45080f47051082bb6f894508', 'movss xmm0, dword ptr [ebp + 8]|comiss xmm0, dword ptr [0x6fbb8210]|mov eax, dword ptr [ebp + 8]|cmova eax, dword ptr [0x6fbb8210]|mov dword ptr [ebp + 8], eax'),
    ('T1.delay_x2', 0x6f34d65e, 25, '85db741568dc81bb6f8d55088d4de0e86e51d0ff8b00894508', 'test ebx, ebx|je 0x6f34d677|push 0x6fbb81dc|lea edx, [ebp + 8]|lea ecx, [ebp - 0x20]|call 0x6f0527e0|mov eax, dword ptr [eax]|mov dword ptr [ebp + 8], eax'),
    ('T1.stamps', 0x6f34d67c, 45, '8b8e900000008986900000008945e48d45d0508b45f4894dfc8b8e94000000894dec8b8854020000e8175bffff', 'mov ecx, dword ptr [esi + 0x90]|mov dword ptr [esi + 0x90], eax|mov dword ptr [ebp - 0x1c], eax|lea eax, [ebp - 0x30]|push eax|mov eax, dword ptr [ebp - 0xc]|mov dword ptr [ebp - 4], ecx|mov ecx, dword ptr [esi + 0x94]|mov dword ptr [ebp - 0x14], ecx|mov ecx, dword ptr [eax + 0x254]|call 0x6f3431c0'),
    ('T1.range_read', 0x6f34d6a9, 20, '6a006880b8986fba141b956f8d4df8e8f3cdcdff', 'push 0|push 0x6f98b880|mov edx, 0x6f951b14|lea ecx, [ebp - 8]|call 0x6f02a4b0'),
    ('T1.vt_b8', 0x6f34d6fa, 8, '8b06ff90b8000000', 'mov eax, dword ptr [esi]|call dword ptr [eax + 0xb8]'),
    ('T1.in_range_ret', 0x6f34d702, 29, '8bc8e8570bcfff85c074128b45e48986940000005f5e5b8be55dc20400', 'mov ecx, eax|call 0x6f03e260|test eax, eax|je 0x6f34d71f|mov eax, dword ptr [ebp - 0x1c]|mov dword ptr [esi + 0x94], eax|pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 4'),
    ('T1.radius', 0x6f34d71f, 23, '688c82bb6f8d55088d4de0e8b150d0ff8bc8e8fa57d0ff', 'push 0x6fbb828c|lea edx, [ebp + 8]|lea ecx, [ebp - 0x20]|call 0x6f0527e0|mov ecx, eax|call 0x6f052f30'),
    ('T1.cmp', 0x6f34d736, 28, '8b55e48bca2b4dec3bc873108bc22b45fc3db80b00000f82f5000000', 'mov edx, dword ptr [ebp - 0x1c]|mov ecx, edx|sub ecx, dword ptr [ebp - 0x14]|cmp ecx, eax|jae 0x6f34d752|mov eax, edx|sub eax, dword ptr [ebp - 4]|cmp eax, 0xbb8|jb 0x6f34d847'),
    ('T1.ping_color', 0x6f34d794, 37, '6a0068a0b8986fba94b8986f8d4ddce8b8cacdff6a006a008d45dc33d2508bcee857c80000', 'push 0|push 0x6f98b8a0|mov edx, 0x6f98b894|lea ecx, [ebp - 0x24]|call 0x6f02a260|push 0|push 0|lea eax, [ebp - 0x24]|xor edx, edx|push eax|mov ecx, esi|call 0x6f35a010'),
    ('T1.epilogue', 0x6f34d847, 9, '5f5e5b8be55dc20400', 'pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 4'),
    ('T1n.all', 0x6f34d850, 23, '5652686cb8986fba141b956f8bf1e84dcccdff8bc65ec3', 'push esi|push edx|push 0x6f98b86c|mov edx, 0x6f951b14|mov esi, ecx|call 0x6f02a4b0|mov eax, esi|pop esi|ret'),
    ('M1.tag_switch', 0x6f46f440, 45, '558bec568b750881fe75624e417f44745c81fe756248417f14745281fe75624541744a81fe756247417442eb62', 'push ebp|mov ebp, esp|push esi|mov esi, dword ptr [ebp + 8]|cmp esi, 0x414e6275|jg 0x6f46f493|je 0x6f46f4ad|cmp esi, 0x41486275|jg 0x6f46f46d|je 0x6f46f4ad|cmp esi, 0x41456275|je 0x6f46f4ad|cmp esi, 0x41476275|je 0x6f46f4ad|jmp 0x6f46f4cf'),
    ('M1.fast_her_inv', 0x6f46f46d, 38, '81fe72654841741381fe766e494175528b81f80100005e5dc214008b81f00100005e5dc21400', 'cmp esi, 0x41486572|je 0x6f46f488|cmp esi, 0x41496e76|jne 0x6f46f4cf|mov eax, dword ptr [ecx + 0x1f8]|pop esi|pop ebp|ret 0x14|mov eax, dword ptr [ecx + 0x1f0]|pop esi|pop ebp|ret 0x14'),
    ('M1.fast_rest', 0x6f46f493, 60, '81fe6b7461417f28741b81fe75624f41740881fe7562554175228b81f40100005e5dc214008b81e80100005e5dc2140081fe766f6d410f8492000000', 'cmp esi, 0x4161746b|jg 0x6f46f4c3|je 0x6f46f4b8|cmp esi, 0x414f6275|je 0x6f46f4ad|cmp esi, 0x41556275|jne 0x6f46f4cf|mov eax, dword ptr [ecx + 0x1f4]|pop esi|pop ebp|ret 0x14|mov eax, dword ptr [ecx + 0x1e8]|pop esi|pop ebp|ret 0x14|cmp esi, 0x416d6f76|je 0x6f46f561'),
    ('M1.walk_head', 0x6f46f4cf, 33, '8b81e001000081c1dc0100005357230183f8ff746be8674cbdff8bf885ff746090', 'mov eax, dword ptr [ecx + 0x1e0]|add ecx, 0x1dc|push ebx|push edi|and eax, dword ptr [ecx]|cmp eax, -1|je 0x6f46f54f|call 0x6f044150|mov edi, eax|test edi, edi|je 0x6f46f54f|nop'),
    ('M1.node_gate', 0x6f46f4f0, 44, '8b47288d4f2423018bdf83f8ff750433ffeb07e8484cbdff8bf8f64320207406837d1800eb04837d1400742f', 'mov eax, dword ptr [edi + 0x28]|lea ecx, [edi + 0x24]|and eax, dword ptr [ecx]|mov ebx, edi|cmp eax, -1|jne 0x6f46f503|xor edi, edi|jmp 0x6f46f50a|call 0x6f044150|mov edi, eax|test byte ptr [ebx + 0x20], 0x20|je 0x6f46f516|cmp dword ptr [ebp + 0x18], 0|jmp 0x6f46f51a|cmp dword ptr [ebp + 0x14], 0|je 0x6f46f54b'),
    ('M1.match', 0x6f46f51c, 26, '8b43348bcb8945088b03ff501c837d10007405397508eb023bc6', 'mov eax, dword ptr [ebx + 0x34]|mov ecx, ebx|mov dword ptr [ebp + 8], eax|mov eax, dword ptr [ebx]|call dword ptr [eax + 0x1c]|cmp dword ptr [ebp + 0x10], 0|je 0x6f46f534|cmp dword ptr [ebp + 8], esi|jmp 0x6f46f536|cmp eax, esi'),
    ('M1.typegate', 0x6f46f536, 21, '7420837d0c00740d8bd68bc8e8a906bcff85c0750d', 'je 0x6f46f558|cmp dword ptr [ebp + 0xc], 0|je 0x6f46f54b|mov edx, esi|mov ecx, eax|call 0x6f02fbf0|test eax, eax|jne 0x6f46f558'),
    ('M1.tail', 0x6f46f54b, 33, '85ff75a15f5b33c05e5dc214005f8bc35b5e5dc214008b81ec0100005e5dc21400', 'test edi, edi|jne 0x6f46f4f0|pop edi|pop ebx|xor eax, eax|pop esi|pop ebp|ret 0x14|pop edi|mov eax, ebx|pop ebx|pop esi|pop ebp|ret 0x14|mov eax, dword ptr [ecx + 0x1ec]|pop esi|pop ebp|ret 0x14'),
    ('M2.all', 0x6f4f7b30, 6, 'b8616c7341c3', 'mov eax, 0x41736c61|ret'),
    ('M3.head', 0x6f5a41e0, 15, '558bec5356578b7d088bd985ff741f', 'push ebp|mov ebp, esp|push ebx|push esi|push edi|mov edi, dword ptr [ebp + 8]|mov ebx, ecx|test edi, edi|je 0x6f5a420e'),
    ('M3.typegate', 0x6f5a41ef, 33, 'e8dc330c008b178bcf8bf0ff521c8bd68bc8e8eab9a8ff85c074048bf7eb0233f6', 'call 0x6f6675d0|mov edx, dword ptr [edi]|mov ecx, edi|mov esi, eax|call dword ptr [edx + 0x1c]|mov edx, esi|mov ecx, eax|call 0x6f02fbf0|test eax, eax|je 0x6f5a420e|mov esi, edi|jmp 0x6f5a4210|xor esi, esi'),
    ('M3.swap', 0x6f5a4210, 32, '8b0b3bce741a85c97409ff490475048b01ff1085f6740785ff7403ff47048933', 'mov ecx, dword ptr [ebx]|cmp ecx, esi|je 0x6f5a4230|test ecx, ecx|je 0x6f5a4223|dec dword ptr [ecx + 4]|jne 0x6f5a4223|mov eax, dword ptr [ecx]|call dword ptr [eax]|test esi, esi|je 0x6f5a422e|test edi, edi|je 0x6f5a422e|inc dword ptr [edi + 4]|mov dword ptr [ebx], esi'),
    ('M3.ret', 0x6f5a4230, 9, '5f5e8bc35b5dc20400', 'pop edi|pop esi|mov eax, ebx|pop ebx|pop ebp|ret 4'),
    ('R2.head', 0x6f03ee40, 21, '558bec515356578bf9c745fc000000008b07ff5014', 'push ebp|mov ebp, esp|push ecx|push ebx|push esi|push edi|mov edi, ecx|mov dword ptr [ebp - 4], 0|mov eax, dword ptr [edi]|call dword ptr [eax + 0x14]'),
    ('R2.alloc', 0x6f03ee55, 21, '6a0068b600000068d829956f6a108bd8e8be170e00', 'push 0|push 0xb6|push 0x6f9529d8|push 0x10|mov ebx, eax|call 0x6f120628'),
    ('R2.init', 0x6f03ee6a, 37, '8bf085f6741dc7460400000000c74608ffffffffc7460cffffffffc7069429956feb0233f6', 'mov esi, eax|test esi, esi|je 0x6f03ee8d|mov dword ptr [esi + 4], 0|mov dword ptr [esi + 8], 0xffffffff|mov dword ptr [esi + 0xc], 0xffffffff|mov dword ptr [esi], 0x6f952994|jmp 0x6f03ee8f|xor esi, esi'),
    ('R2.ctor_call', 0x6f03ee8f, 24, 'ff751c8bceff750cff7518ff7514ff75105753e879700000', 'push dword ptr [ebp + 0x1c]|mov ecx, esi|push dword ptr [ebp + 0xc]|push dword ptr [ebp + 0x18]|push dword ptr [ebp + 0x14]|push dword ptr [ebp + 0x10]|push edi|push ebx|call 0x6f045f20'),
    ('R2.out', 0x6f03eea7, 12, '8b4508893085f67403ff4604', 'mov eax, dword ptr [ebp + 8]|mov dword ptr [eax], esi|test esi, esi|je 0x6f03eeb3|inc dword ptr [esi + 4]'),
    ('R2.ret', 0x6f03eeb3, 9, '5f5e5b8be55dc21800', 'pop edi|pop esi|pop ebx|mov esp, ebp|pop ebp|ret 0x18'),
    ('CTOR.resolve', 0x6f045f20, 21, '558bec56578bf98b4d0c8b510c8b4908e81b14ffff', 'push ebp|mov ebp, esp|push esi|push edi|mov edi, ecx|mov ecx, dword ptr [ebp + 0xc]|mov edx, dword ptr [ecx + 0xc]|mov ecx, dword ptr [ecx + 8]|call 0x6f037350'),
    ('CTOR.base', 0x6f045f35, 40, '8b55208bf0b8020000008bcff74614000000800f45d052ff7518ff7514ff7510ff7508e853fbffff', 'mov edx, dword ptr [ebp + 0x20]|mov esi, eax|mov eax, 2|mov ecx, edi|test dword ptr [esi + 0x14], 0x80000000|cmovne edx, eax|push edx|push dword ptr [ebp + 0x18]|push dword ptr [ebp + 0x14]|push dword ptr [ebp + 0x10]|push dword ptr [ebp + 8]|call 0x6f045ab0'),
    ('CTOR.pass', 0x6f045f5d, 10, 'ff751c8bcfe829040000', 'push dword ptr [ebp + 0x1c]|mov ecx, edi|call 0x6f046390'),
    ('CTOR.vt18', 0x6f045f67, 14, '8b078bcf56ff50185f5e5dc21c00', 'mov eax, dword ptr [edi]|mov ecx, edi|push esi|call dword ptr [eax + 0x18]|pop edi|pop esi|pop ebp|ret 0x1c'),
    ('CT3.resolve', 0x6f046390, 17, '558bec518b510c8b49085657e8af0fffff', 'push ebp|mov ebp, esp|push ecx|mov edx, dword ptr [ecx + 0xc]|mov ecx, dword ptr [ecx + 8]|push esi|push edi|call 0x6f037350'),
    ('CT3.load', 0x6f0463a1, 5, '8b7d088bf0', 'mov edi, dword ptr [ebp + 8]|mov esi, eax'),
    ('CT3.f2i', 0x6f0463a6, 27, '8d45fc508b4e508bd181e20000807ff7da1bd281e20000800203ca', 'lea eax, [ebp - 4]|push eax|mov ecx, dword ptr [esi + 0x50]|mov edx, ecx|and edx, 0x7f800000|neg edx|sbb edx, edx|and edx, 0x2800000|add ecx, edx'),
    ('CT3.softsub', 0x6f0463c1, 13, '8bd7894dfc8d4d08e8e2c40000', 'mov edx, edi|mov dword ptr [ebp - 4], ecx|lea ecx, [ebp + 8]|call 0x6f0528b0'),
    ('CT3.gate', 0x6f0463ce, 24, 'f30f10056894b56f8b0025ffffff7f8945080f2f45087719', 'movss xmm0, dword ptr [0x6fb59468]|mov eax, dword ptr [eax]|and eax, 0x7fffffff|mov dword ptr [ebp + 8], eax|comiss xmm0, dword ptr [ebp + 8]|ja 0x6f0463ff'),
    ('CT3.store', 0x6f0463e6, 33, '8b078d88000000fd33c805000080fdc1f91ff7d123c8894e505f5e8be55dc20400', 'mov eax, dword ptr [edi]|lea ecx, [eax - 0x3000000]|xor ecx, eax|add eax, 0xfd800000|sar ecx, 0x1f|not ecx|and ecx, eax|mov dword ptr [esi + 0x50], ecx|pop edi|pop esi|mov esp, ebp|pop ebp|ret 4'),
    ('SMUL.read', 0x6f0527e0, 17, '558bec8b4508538b1a568b108bf2578bf9', 'push ebp|mov ebp, esp|mov eax, dword ptr [ebp + 8]|push ebx|mov ebx, dword ptr [edx]|push esi|mov edx, dword ptr [eax]|mov esi, edx|push edi|mov edi, ecx'),
    ('SMUL.store', 0x6f052862, 11, '8bc789175f5e5b5dc20400', 'mov eax, edi|mov dword ptr [edi], edx|pop edi|pop esi|pop ebx|pop ebp|ret 4'),
    ('SSUB.read', 0x6f0528b0, 15, '558bec518b45088b1253568b008bf1', 'push ebp|mov ebp, esp|push ecx|mov eax, dword ptr [ebp + 8]|mov edx, dword ptr [edx]|push ebx|push esi|mov eax, dword ptr [eax]|mov esi, ecx'),
]
QTY = {
    'K3a': (0x6f677d50, 0x6f677da7, 23, '1428819241537ed75418001183214b1daddc52a420f35abfff1b45e1823f93bb'),
    'K3b': (0x6f6776c0, 0x6f677716, 32, 'a4170293a657ec2d652cdcfe6242bc360100272950ebb2a00823ab18d8c3cc94'),
    'K2b': (0x6f477ee0, 0x6f477fa7, 73, '728a579e8387788d46c7c665e7ce5647c1296f9b4919891a081bc00adb686927'),
    'S014': (0x6f62f7b0, 0x6f62f80f, 31, '7c5323b9762f680cfa41b6bc73c766690b16b7657297fa8e7f39788d3b320aa6'),
    'K1t.shim': (0x6f109d20, 0x6f109d2f, 5, '31a52b47b83bd4163cf4ef8dad9d410e7ecd04d66626b574aba3dab8903b0f72'),
    'K1t.bit0': (0x6f111950, 0x6f111966, 9, '88842318be1dc25897372289439aa7eb81571e1c58d309a0711e1455346d4b37'),
    'P43': (0x6f043700, 0x6f0437d9, 76, '4dc74488818f0c559eb08d3861032e498a8a8fd6d9dfc6259843a4d7a8093e0e'),
    'CFGF': (0x6f02a4b0, 0x6f02a554, 70, '016cdba8f969776945280500bcbf1761e8938d912aacd82e730a9b0cddff2bb8'),
}
STRS = [(1872279660, 'AttackNotifyDelay'), (1872279680, 'AttackNotifyRange'), (1872279712, 'PingAttackColor'), (1872279700, 'PingColor'), (1872046552, 'Position.cpp'), (1872042772, 'Misc'), (1872421116, 'GuardReturnTime')]
THUNKS = [(1874559628, 1862277776, 1200, 1862613904), (1874559452, 1862278112, 2, 1862613904), (1874559504, 1862277872, 15, 1862613904), (1874559624, 1862277712, 1000, 1862613904), (1874559456, 1862278192, 3, 1862613904), (1874754040, 1862317344, 2, 1862613904), (1874754044, 1862317440, 32, 1862613904)]
RTTI = [(1873012812, 1868469408, 1873012612, 1873536516, 1874501504, '.?AVCAbilityManaBattery@@'), (1873014104, 1868469584, 1873013904, 1873536808, 1874501540, '.?AVCAbilityManaBurn@@'), (0, 0, 1872046484, 1873200672, 1874308756, '.?AVRangeListener@@')]
CONSTS = [(1874170860, 1056964608, '0.5f'), (1874171000, 2139095039, 'FLT_MAX'), (1874170892, 1063675494, '0.9f'), (1874170776, 981668463, '1e-3f'), (1874170984, 878100373, '2.0e-7f')]
OIDS = {852394: [(1866391934, '.text'), (1866392312, '.text'), (1866495197, '.text'), (1867275371, '.text'), (1867792423, '.text'), (1868373802, '.text'), (1868467086, '.text'), (1868467300, '.text'), (1868467518, '.text'), (1868467740, '.text'), (1868467960, '.text'), (1868468348, '.text'), (1868468586, '.text'), (1868468878, '.text'), (1868469092, '.text'), (1868469292, '.text'), (1868469475, '.text'), (1868469678, '.text'), (1868470396, '.text'), (1868470574, '.text'), (1868470788, '.text'), (1868471020, '.text'), (1868471240, '.text'), (1868471528, '.text'), (1868482620, '.text'), (1868482749, '.text'), (1868483482, '.text'), (1868483789, '.text'), (1868484380, '.text'), (1868484876, '.text'), (1868485626, '.text'), (1868485804, '.text'), (1868485917, '.text'), (1868486157, '.text'), (1868713273, '.text'), (1868714492, '.text'), (1869291714, '.text'), (1869293644, '.text'), (1871347737, '.text')], 852397: [(1866988298, '.text'), (1867489588, '.text'), (1867512553, '.text')], 852398: [(1866964020, '.text')], 852415: [(1866403349, '.text'), (1867275433, '.text'), (1867490607, '.text'), (1867491797, '.text'), (1867514332, '.text'), (1867514478, '.text'), (1867551326, '.text'), (1867962933, '.text'), (1867975436, '.text'), (1868091901, '.text'), (1868279135, '.text'), (1868450013, '.text'), (1868459337, '.text'), (1868463526, '.text'), (1868466614, '.text'), (1868466646, '.text'), (1868466678, '.text'), (1868466710, '.text'), (1868466798, '.text'), (1868466934, '.text'), (1868466966, '.text'), (1868466998, '.text'), (1868467406, '.text'), (1868467654, '.text'), (1868467862, '.text'), (1868468177, '.text'), (1868468446, '.text'), (1868468543, '.text'), (1868468726, '.text'), (1868468758, '.text'), (1868468790, '.text'), (1868469590, '.text'), (1868469990, '.text'), (1868470022, '.text'), (1868470054, '.text'), (1868470107, '.text'), (1868470909, '.text'), (1868471142, '.text'), (1868471346, '.text'), (1868471430, '.text'), (1868480556, '.text'), (1868480668, '.text'), (1868480921, '.text'), (1868480972, '.text'), (1868481085, '.text'), (1868481276, '.text'), (1868481436, '.text'), (1868482090, '.text'), (1868482153, '.text'), (1868482204, '.text'), (1868482524, '.text'), (1868482900, '.text'), (1868482988, '.text'), (1868483545, '.text'), (1868483597, '.text'), (1868483758, '.text'), (1868483916, '.text'), (1868484141, '.text'), (1868484329, '.text'), (1868484588, '.text'), (1868484764, '.text'), (1868484956, '.text'), (1868485321, '.text'), (1868485372, '.text'), (1868485426, '.text'), (1868485520, '.text'), (1868485737, '.text'), (1868486076, '.text'), (1868486377, '.text'), (1868486428, '.text'), (1868488995, '.text'), (1868489363, '.text'), (1868489433, '.text'), (1868490851, '.text'), (1868499759, '.text'), (1868500883, '.text'), (1868502364, '.text'), (1868508222, '.text'), (1868508375, '.text'), (1871258473, '.text'), (1871258814, '.text'), (1871264834, '.text')]}
INB = {852394: 1868469475, 852397: 1866988298, 852398: 1866964020, 852415: 1868469590}
M1_DIGEST = "43b0ecb9d2cee6a0565c6c985ea5110a63d93bc7e494d1d13d00573b04bc0b38"
R552_T1 = "2ebab65703891ac8e5b8322769ae37f61a510e03755006822941144ce9c97666"
R552_T2 = "eaf1b7db6767ca3bb6928378c12265b90538f17d36c9707028f6de80f25cd6d7"
PS_SHA = "5c466c35abf644d883cdd594f49380aafd9e8c75cdd7dc80d2271cc5efd09f06"
EV24_L = 'PASS S1 FUN_6f34d500 len=848 blocks=35 | got len=848 blk=35'
C11_L = '[0x6F597800,0x6F597896) 150B/60 条·sha256 17fb164b52d4d43f02f8e5b2cdd58a1f9a0e20c7ab005de99982c1633b96fbe1'
P1_PATH = 'evidence/raw/out-20261207061145-e0313f-lightdom2-p1fg.json'

# ============ 检查 ============
for _n, _b in BODY.items():
    _e, _end, _by, _cnt, _sha, _tcc, _tn3, _pcc, _pn3, _wend, _wk = _b
    _seq = decomp(_e, _end - _e)
    ck("B.%s.last" % _n, bool(_seq) and int(_seq[-1][0], 16) + len(_seq[-1][1]) // 2 == _end and _seq[-1][2] in ("ret", "jmp"), str(_seq[-1:]) if _seq else "empty")
    ck("B.%s.cnt" % _n, len(_seq) == _cnt and _end - _e == _by, "%d/%d" % (len(_seq), _cnt))
    ck("B.%s.sha" % _n, sha_body(_e, _end - _e) == _sha, sha_body(_e, _end - _e))
    ck("B.%s.tail" % _n, raw(_end, _tcc) == bytes.fromhex("cc") * _tcc and (raw(_end + _tcc, 3) or b"").hex() == _tn3, (raw(_end, 6) or b"").hex())
    ck("B.%s.pre" % _n, raw(_e - _pcc, _pcc) == bytes.fromhex("cc") * _pcc and (raw(_e - _pcc - 3, 3) or b"").hex() == _pn3, (raw(_e - 8, 8) or b"").hex())
    _w = walk(_e)
    ck("B.%s.walk" % _n, _w[1] == _wend and _w[2] == _wk, "%x %s" % (_w[1], _w[2]))
    _st, _dw = census(_e)
    ck("C.%s" % _n, _st == [tuple(x) for x in CENS[_n][0]] and _dw == [tuple(x) for x in CENS[_n][1]], "%d %d" % (len(_st), len(_dw)))
    if _n in SEQ:
        ck("Q.%s" % _n, [tuple(x) for x in _seq] == [tuple(x) for x in SEQ[_n]], "SEQ full-tuple compare")
for _n, _rows in CALLERS.items():
    _e = BODY[_n][0]
    for (_s, _k, _h, _hend, _hcnt, _hsha) in _rows:
        _x = host_of2(_s, KNOWN)
        ck("H.%s.%x" % (_n, _s), _x is not None and (_x["host"], _x["end"], _x["cnt"], _x["sha"]) == (_h, _hend, _hcnt, _hsha),
           "host=%s" % (hex(_x["host"]) if _x else None))
        if _x is not None:
            ck("H.%s.%x.op" % (_n, _s), raw(_s, 1) == (bytes.fromhex("e8") if _k == "E8" else bytes.fromhex("e9")) and _s + 5 + struct.unpack("<i", raw(_s + 1, 4))[0] == _e)
for (_nm, _a, _n, _hx, _tx) in PINS:
    ck("P.%s" % _nm, raw(_a, _n) == bytes.fromhex(_hx) and mnops(decomp(_a, _n)) == _tx, "%s: got %s" % (_nm, mnops(decomp(_a, _n))))
for _nm, (_e, _end, _cnt, _sha) in QTY.items():
    _sq = decomp(_e, _end - _e)
    ck("Q.%s" % _nm, bool(_sq) and int(_sq[-1][0], 16) + len(_sq[-1][1]) // 2 == _end and len(_sq) == _cnt and sha_body(_e, _end - _e) == _sha)
for (_va, _s) in STRS:
    ck("S.%x" % _va, cstr(_va) == _s, cstr(_va))
for (_slot, _th, _imm, _tgt) in THUNKS:
    ck("T.%x" % _slot, raw(_th, 1) == bytes.fromhex("ba") and u32(_th + 1) == _imm and raw(_th + 5, 1) == bytes.fromhex("b9") and u32(_th + 6) == _slot
       and raw(_th + 10, 1) == bytes.fromhex("e9") and _th + 15 + struct.unpack("<i", raw(_th + 11, 4))[0] == _tgt and (_th + 6, ".text") in census(_slot)[1],
       (raw(_th, 15) or b"").hex())
for (_i, (_slotva, _fn, _vt, _col, _td, _name)) in enumerate(RTTI):
    _ok = u32(_vt - 4) == _col and u32(_col) == 0 and u32(_col + 0xc) == _td and cstr(_td + 8) == _name
    if _slotva:
        _ok = _ok and u32(_slotva) == _fn and _slotva - _vt == 0xc8 and census(_fn) == ([], [(_slotva, ".rdata")])
    ck("R.%d" % _i, _ok, _name)
for (_va, _v, _lb) in CONSTS:
    ck("K.%x" % _va, u32(_va) == _v, hex(u32(_va)))
for _oid, _rows in OIDS.items():
    _st, _dw = census(_oid)
    ck("O.%x" % _oid, _st == [] and _dw == [tuple(x) for x in _rows] and (INB[_oid], ".text") in _dw and raw(INB[_oid], 4) == struct.pack("<I", _oid), "%d" % len(_dw))
_m1 = ",".join("%x:%s" % (s, k) for (s, k) in census(0x6f46f440)[0]).encode("ascii")
ck("X.m1_digest", len(census(0x6f46f440)[0]) == 937 and hashlib.sha256(_m1).hexdigest() == M1_DIGEST, hashlib.sha256(_m1).hexdigest())
# 真界勘正三证（T1/T2）：定窗末条 ret·体内零越界分支零间接 jmp·R552 缝合窗读数对合
for (_n, _sx, _n_sha, _n_cnt) in (("T1", 0x367, R552_T1, 270), ("T2", 0xcb, R552_T2, 69)):
    _e = BODY[_n][0]
    _sq = decomp(_e, BODY[_n][1] - _e)
    _beyond = [x for x in _sq if x[2] in JCC and x[3].startswith("0x") and int(x[3], 16) >= BODY[_n][1]]
    _ind = [x for x in _sq if x[2] == "jmp" and not x[3].startswith("0x")]
    ck("X.%s.no_branch_beyond" % _n, _beyond == [] and _ind == [], str(_beyond[:2]) + str(_ind[:2]))
    ck("X.%s.r552_stitched" % _n, sha_body(_e, _sx) == _n_sha and len(decomp(_e, _sx)) == _n_cnt and _sq[-1][2] == "ret", sha_body(_e, _sx))
    _nb = BODY[_n + "n"]
    ck("X.%s.seam" % _n, _nb[7] == 0 and _nb[0] == BODY[_n][1] and tail_term_before(_nb[0]) in ("ret", "ret_imm16"), tail_term_before(_nb[0]))
# 库内不可变件对合：Ghidra 伪码 raw（T1）／ev24 钉行／S-C7 钉行
try:
    _ps = open(P1_PATH, "rb").read().decode("utf-8", "replace").replace(chr(13), "")
    _hits = []
    _stack = [json.loads(_ps)]
    while _stack:
        _o = _stack.pop()
        if isinstance(_o, dict):
            if _o.get("address") == "0x6f34d500" and "pseudocode" in _o:
                _hits.append(_o)
            _stack.extend(_o.values())
        elif isinstance(_o, list):
            _stack.extend(_o)
    _pt = _hits[0]["pseudocode"].replace(chr(13), "") if len(_hits) == 1 else ""
    ck("L.t1_pseudo_raw", len(_hits) == 1 and hashlib.sha256(_pt.encode("utf-8")).hexdigest() == PS_SHA and len(_pt.split(chr(10))) == 134 and "void FUN_6f34d500(int *param_1)" in _pt and "FUN_6f0527e0(&DAT_6fbb828c)" in _pt, "%d hits" % len(_hits))
except Exception as _ex:  # noqa: BLE001
    ck("L.t1_pseudo_raw", False, repr(_ex))
try:
    ck("L.ev24_t1_len848", EV24_L in open("evidence/summaries/ev24-20261213.txt", "rb").read().decode("utf-8", "replace").replace(chr(13), ""))
except Exception as _ex:  # noqa: BLE001
    ck("L.ev24_t1_len848", False, repr(_ex))
try:
    ck("L.c11_m4_pin", C11_L in open("evidence/summaries/battle-carry11-ev.txt", "rb").read().decode("utf-8", "replace").replace(chr(13), ""))
except Exception as _ex:  # noqa: BLE001
    ck("L.c11_m4_pin", False, repr(_ex))
# ============ 摘要叙述常量（生成器注入·机器值） ============
SUM_K1 = "== S-K1 FUN_6f41e160 own-body 全转录（8B/2 条·sha 65274799…b3b5·jmp_tail_cc8·pre cc×14·全库零在档＝新钉）＝**'Arwp' 对象 [+0x6c] 槽读取转发体** `mov ecx,[ecx+0x6c]; jmp FUN_6f0310b0`（ecx 改写后尾跳）＝A2 FUN_6f5dd9f0〔R553〕『tag 0x41777270（BE 读 Arwp）查 0x6f46f440→命中→0x6f41e160≠0 返 0 否则返 1』之被调体·census E8 恰 3＋E9 恰 1 {0x6f5dda57(E8)∈A2 FUN_6f5dd9f0 120B/44／0x6f5dfd52(E8)∈FUN_6f5dfb50 1944B/604／0x6f5e2aa0(E8)∈FUN_6f5e2960 547B/187／0x6f1fb864(E9)∈FUN_6f1fb830 57B/26}·dword 0 ＝caller containment 4 站全过 =="
SUM_K1t = "== S-K1t FUN_6f0310b0 own-body 全转录（28B/10 条·sha 4c456cd9…fa70·bare ret×2·pre cc×14·全库零在档＝新钉）＝**索引门读返转发体**：ecx∈[0,0xff] 外→`xor eax,eax; ret`／内→`push ecx; mov ecx,[0x6fbc5fb0]; call 0x6f109d20`＝[0x6fbc5fb0] 运动/位置管理器单例〔e0250.md:744 既档 join〕→shim FUN_6f109d20 `mov ecx,[ecx+0x250]; jmp 0x6f111950`〔15B/5 钉·e0250 增补『FUN_6f109d20（15B/1 块）栈架保持尾跳 shim·E9 复算』在档〕→FUN_6f111950 22B/9〔量级钉·`eax=[[this+0x3c]+idx*12]&1; ret 4`·e0250 记法区间尾 0x6f111965 差 1＝勘正候选（真尾 ret 4@0x6f111963）〕＝格行 bit0 读返〔同档『AND EAX,1 bit0 读返』join〕＝**K1 链定谳：'Arwp' 对象 [+0x6c]＝格行索引→CIpse 格行 bit0 读返值（非零→A2 返 0）**·census E8 恰 0＋E9 恰 1 {0x6f41e163(E9)∈K1 8B/2}·dword 0 =="
SUM_K2 = '== S-K2 FUN_6f47faf0 own-body 全转录（63B/24 条·sha 627d4b22…580e·push ebp 序言·pre cc×10·ret 4×2·全库零在档＝新钉）＝**条件订单下发体** thiscall(arg1)：〔arg1≠0 ∨ FUN_6f477ee0(this)≠0〕→K2a FUN_6f479c00(this)／〔arg1==0 ∧ FUN_6f477ee0(this)==0〕→FUN_6f043700(ecx=&this[0x280]·栈参 {&槽 0x6fbe79f8〔thunk 0x6f00b520 初值 2.0f·byref〕,0xd01ad,this,1,0})→ret 4〔FUN_6f043700＝订单下发包装体·Ghidra 伪码既档（crossnotify-b-band batch_decompile_n2）：第 3 参 0→in_ECX[2] 缺省目标／否则句柄解析→vt+8(target,p1,p2,p4,p5)·尾 ret 0x14＝callee 清栈 5 参·217B/76 量级钉〕·census E8 恰 9 {0x6f476df5(E8)∈C FUN_6f476cc0 699B/234／0x6f47a552(E8)∈FUN_6f47a520 115B/42／0x6f47fbab(E8)∈B FUN_6f47fb50 555B/172／0x6f4811f9(E8)∈FUN_6f481150 180B/62／0x6f50fa1e(E8)∈FUN_6f50f910 370B/131／0x6f515937(E8)∈FUN_6f515890 188B/67／0x6f586314(E8)∈FUN_6f586210 276B/100／0x6f613e5d(E8)∈FUN_6f613e20 207B/75／0x6f62caf3(E8)∈FUN_6f62cac0 62B/24}·dword 0（含 UNCONFIRMED 降级行 1：站 0x6f50fa1e 宿主 FUN_6f50f910＝标准序言＋真垫 cc×13〔前邻 ret〕＋walk 洁净＝人工核接受）＝B『FUN_6f47faf0(this,0)』／C『([this+0x20]&0x2000000)∧!(&0x400)→FUN_6f47faf0(this,0)』R553 调用形之体闭合（FUN_6f477ee0 199B/73 量级钉·转录按需） =='
SUM_K2a = "== S-K2a FUN_6f479c00 own-body 全转录（77B/27 条·sha 30dfea8d…f2ba·pre cc×6·bare ret·全库零在档＝新钉）＝**K2 else 支体** thiscall()：[this+0x20] |= 0x400→FUN_6f0434f0(&this[0x280]) 清旧〔E2 同原语 join〕→FUN_6f02a4b0(out=&[ebp-4]·'Misc'〔0x6f951b14〕·'GuardReturnTime'〔0x6f9ae0fc 全库首钉〕·0) 读配置浮点→FUN_6f043700(ecx=&this[0x280]·栈参 {&out,0xd01ae,this,0,0})→ret·census E8 恰 2＋E9 恰 1 {0x6f47606f(E8)∈FUN_6f475eb0 1340B/391／0x6f47fb25(E8)∈K2 63B/24／0x6f47b90f(E9)∈FUN_6f47b900 22B/10}·dword 0 =="
SUM_K3 = '== S-K3 FUN_6f4799e0 own-body 全转录（101B/38 条·sha c07a0c14…bfb1·push ebp 序言·pre cc×1〔前邻尾 bare ret〕·ret 8×2·全库零在档＝新钉·R550 探针 carry13 X-B.C2.unknown4 排除区间 [0x6f4799e0,0x6f479a45) 同界）＝**旗 bit 0x100 门控浮点虚调体** thiscall(arg1, arg2)：[this+0x20]&0x100==0→直接 ret 8→FUN_6f677d50(arg1)〔[arg1+0x1ec]≠0 支：ucomiss [+0x2f8],[+0x2fc]→无序取回调 0x6f67f270／有序取 0x6f67f1e0→FUN_6f18ed70(this=[arg1+0x28]·edx=7·栈参 {cb,arg1,−1.0f〔占先 push ecx 槽＝栈共享〕}·ret 0xc)／否则 FUN_6f186f60(this=[arg1+0x28]·xmm0=[arg1+0x300]·栈参同值拷贝·ret 4)〕→FUN_6f6776c0(arg1, 0x13)〔[arg1+0x2e4..] 值表（计数 [+0x2d8]）内查找 0x13→命中则末项换入·计数−1 返 1／未命中返 0〕→〔arg2≠0→arg1 vt+0x90(4, 2, 1)／arg2==0→arg1 vt+0x8c(4, 0, 1)〕浮点返回值弃（fstp st(0)）→[this+0x20] &= ~0x100→ret 8·census E8 恰 2 {0x6f47fcd4(E8)∈B FUN_6f47fb50 555B/172／0x6f4816d0(E8)∈FUN_6f481620 227B/78}·dword 0 ＝B『FUN_6f4799e0(this,owner,1)』之体闭合（二级 callee FUN_6f677d50 87B/23·FUN_6f6776c0 86B/32 量级钉·转录按需） =='
SUM_K4 = '== S-K4 FUN_6f676ef0 own-body 全转录（3B/1 条·sha e598d0c3…7e99·`ret 4`·pre cc×13·tail cc×13·全库零在档＝新钉）＝**空桩**（thiscall 1 栈参·零副作用·eax 不定）＝五调用站前序全为 `push 2; mov ecx,edi`（机器核）＝B『0x6f676ef0(owner,2)』／FUN_6f477a50 0x6f477aa6〔ev25-a-bigband asm 在档 `PUSH 0x2; MOV ECX, EDI; CALL 0x6f676ef0`〕之被调体＝**该桩当前构建为 no-op（功能留桩·业务名不可静态得）**·census E8 恰 5 {0x6f477aa6(E8)∈FUN_6f477a50 1012B/341／0x6f47fd1f(E8)∈B FUN_6f47fb50 555B/172／0x6f5dd162(E8)∈FUN_6f5dd080 418B/131／0x6f5dea5e(E8)∈FUN_6f5dea00 343B/110／0x6f5e2c43(E8)∈FUN_6f5e2c20 273B/81}·dword 0（站 0x6f5e2c43 宿主＝无缝链候选 FUN_6f5e2c20〔push esi/mov esi,ecx 非 55 序言·前邻 FUN_6f5e2b90 尾 ret 4〕＝zb16 host_of2 无缝链并入候选后归容） =='
SUM_K5 = '== S-K5 FUN_6f656a50 own-body 全转录（33B/10 条·sha db43011a…15c9·bare ret·pre cc×8·全库零在档＝新钉）＝**次级句柄对旗 bit2 清除体**：[this+0x1a0]&[this+0x19c]==−1→ret／0x6f044150(&pair)→obj≠0→[obj+0x20] &= ~4→ret＝E1 任务栈弹出体〔R553〕『弹出任务 id∈{…}→0x6f656a50(this)』之被调体（伪码既档 e0258-f dump `FUN_6f656a50();` 调用形 join）＝[unit+0x19c/0x1a0] 句柄对（与 R553 C『[owner+0x19c/0x1a0] 对解析为空→0x6f3d81f0』同槽对 join）所指对象旗 bit2 清·census E8 恰 2 {0x6f5dd1fe(E8)∈FUN_6f5dd080 418B/131／0x6f673bfc(E8)∈E1 FUN_6f673b30 244B/76}·dword 0 =='
SUM_T2 = "== S-T2 FUN_6f5e94a0 own-body 全转录（176B/61 条·sha 4bcd9cf2…5709·SEH 帧 handler 0x6f91cad8〔标准 __ehhandler funclet〕·pre cc×7·**CAbilityManaBattery vt slot50（0xc8）**〔槽 0x6fa3e84c 唯一 dword·vt 0x6fa3e784·RTTI .?AVCAbilityManaBattery@@〕·**真界勘正**＝R552 X4 钉『[.,0x6f5e956b) 203B/69 sha eaf1b7db…d6d7』系缝合假界：SEH 完整尾声 `ret`@0x6f5e954f 后零垫直落 0x6f5e9550 次函数（`push 0` 起头非标序言不在前棒 walk 白名单＝成因））＝**射程监听挂接体** thiscall()：FUN_6f613ce0(this)〔5B 尾跳 thunk→0x6f62f7b0 95B/31 量级钉〕→owner=[this+0x30] 惰取 0x6f038ae0→**FUN_6f03ee40(this=&owner[0x164]·栈参 {&out[ebp-0x10],&槽 0x6fbb828c〔thunk 0x6f001a90 初值 1200.0f·byref 半径〕,0xd01aa,&槽 0x6fbb81dc〔thunk 0x6f001be0 初值 2.0f·byref〕,this,0})＝RangeListener 工厂〔e0263.md:85 既档·Position.cpp:0xb6 alloc 0x10B·新对象 vt 0x6f952994＝RTTI .?AVRangeListener@@〕返 out 智能指针**→edi=out·ecx=[edi] 非空→inc [ecx+4]（持方加引用）→释放旧 [this+0x174]（dec [ecx+4]→归零调 vt slot0）→[this+0x174]=[edi]→释放工厂引用（dec→vt slot0）＝**[this+0x174]＝RangeListener 持有槽（净持 1）**＝[0x6fbb828c] T2 站『半径实参』去向定谳·census E8 恰 0·dword 恰 1 [('0x6fa3e84c', '.rdata')]（vt-only 成员·E8 callers 0＝R552 读数一致） =="
SUM_T2n = "== S-T2n FUN_6f5e9550 own-body 新登记（无缝邻体·27B/8 条·sha c2257ef6…deec·ret_cc5·pre cc×0〔前邻 T2 尾 ret〕·push imm 起头非标序言·**CAbilityManaBurn vt slot50（0xc8）**〔槽 0x6fa3ed58 唯一 dword·vt 0x6fa3ec90·RTTI .?AVCAbilityManaBurn@@＝同槽姊妹类覆写＝独立体三证之二〕）＝thiscall()：FUN_6f043700(ecx=&this[0x130]·栈参 {&槽 0x6fbb81dc〔2.0f byref〕,0xd01bf,this,1,0})→ret（0xd01bf＝crates render/healthbar.rs HOST_EVENT_KEY 既档同值 join）·census E8 恰 0·dword 恰 1 [('0x6fa3ed58', '.rdata')] =="
SUM_T1 = "== S-T1 FUN_6f34d500 引用即闭＋真界勘正＋半径实参语义（**Ghidra 全式伪码既档**：evidence/raw/out-20261207061145-e0313f-lightdom2-p1fg.json batch_decompile 134 行 `void FUN_6f34d500(int *param_1)`〔CR 剥除 sha256 5c466c35…9f06〕＋ev24-20261213.txt S1 钉『len=848 blocks=35』＋e0340.md:564 语义名『单位交互玩家门判定体』＋unit_attrs/mod.rs:324 join＝不重转录）＝**真界勘正**：[0x6f34d500,0x6f34d850) 848B/261 条·sha bfece027…bd07（末条 ret 4@0x6f34d84d·体内零越界分支零间接 jmp）＝Ghidra len=848 逐字节对合；R552 X4 钉『[.,0x6f34d867) 871B/270 sha 2ebab657…9766』＝缝合假界（ret 4 后零垫直落 0x6f34d850 独立小体 T1n 23B/9）·census E8 恰 1 {0x6f3585e7(E8)∈FUN_6f3585d0 30B/14}·dword 0 ＝**半径实参语义走查**（T1 站 0x6f34d71f `push 0x6fbb828c`）：入口门＝CGameState [0x6fbe4238]+0x28 本机玩家 id vs 对象 vt+0xec 属主→FUN_6f350ac0 观察者门→FUN_6f66ea60(·,1)→四态 ebx/edi→玩家双查 0x6f1c9ed0/0x6f1ca710/0x6f1cce70 零即退场→[+0x68] 子对象 vt+0x18(&out) 取位→〔x>0.0 跳过·其余含无序〕FUN_6f043700(&this[0x68],{&槽 0x6fbb81e0〔thunk 0x6f001c30 初值 3.0f〕,−1,0,0,1})→**arg1 改写＝MiscData『AttackNotifyDelay』〔0x6f98b86c 全库首钉·源 'Misc' 0x6f951b14〕浮点读 0x6f02a4b0→上钳 [0x6fbb8210]〔thunk 0x6f001af0 初值 15.0f〕→〔本机即属主 ebx〕×[0x6fbb81dc]〔2.0f〕soft_mul**→[esi+0x90/0x94] 时间戳对暂存（旧值 [ebp-4]/[ebp-0x14]·新值 [ebp-0x1c]）→MiscData『AttackNotifyRange』〔0x6f98b880〕上钳 [0x6fbb8288]〔thunk 0x6f001a50 初值 1000.0f〕→vt+0xb8(&range,&y,&x,1)→其返经 0x6f03e260 判真→[esi+0x94] 复位返；否则**半径站：v＝FUN_6f052f30(soft_mul(&out, &arg1, &[0x6fbb828c]))＝ftol(arg1′×1200.0f)**→无符号门 {(newA−oldB) ≥ v} ∨ {(newA−oldA) ≥ 0xbb8}→MiscData『PingAttackColor』〔0x6f98b8a0〕/『PingColor』〔0x6f98b894〕配色 0x6f02a260→FUN_6f35a010(…,&color,0)→[esi+0x94] 回写→[this+0x380] 域（步进 idx×20 字节·edi/edi+4 两槽）双记录门（记录 [域+idx*20+0xc] 非空∧byte[rec+0x12] bit0==0→退场）→FUN_6f043700×2（{arg1′,−1,0,0,1}／{max(arg1′×0.5f〔0x6fb593ec 静态〕,2.0f),−1,0,0,1}）＝**[0x6fbb828c] 在 T1 非枚举半径：系『AttackNotifyDelay×1200.0f』取整的时间差阈值标尺（与 T3–T7 五站枚举查询半径用法判然两途）**·串锚『AttackNotifyDelay』『AttackNotifyRange』〔e0340 既档提及〕『PingAttackColor』『PingColor』〔e0313 既档〕 =="
SUM_T1n = "== S-T1n FUN_6f34d850 own-body 新登记（无缝邻体·23B/9 条·sha 774e448b…141f·pre cc×0〔前邻 T1 尾 ret 4〕·push esi/push edx 起头非标序言＝R552 walk 续走吞并成因）＝**『AttackNotifyDelay』配置浮点读薄壳**：`push esi; push edx; push 'AttackNotifyDelay'; mov edx,'Misc'; mov esi,ecx; call 0x6f02a4b0`＝FUN_6f02a4b0(ecx=this〔出参槽〕·edx='Misc'·栈参 {'AttackNotifyDelay',调用方 edx 原值})＝向 [this] 写配置浮点·返回 this 的 setter 薄壳〔FUN_6f02a4b0 尾 ret 8＝callee 清栈 2 参·量级钉〕·census E8 恰 0·dword 0＝**三通道零引用＝死码候选（带界·与 T1 体内同键读站 0x6f34d640 同形＝内联重复形）** =="
SUM_M1 = "== S-M1 FUN_6f46f440 own-body 全转录（300B/108 条·sha fd6b2fca…3202·thiscall 5 栈参 ret 0x14·pre cc×4·R553『仅提及族·57 档提及』＝全库零定义·本刀首钉）＝**fourcc 标签取对象原语** (this=unit, p1=tag, p2..p5)：快路字段直取 {'AHer'→[this+0x1f0]／'AInv'→[this+0x1f8]／'Aatk'→[this+0x1e8]／'Amov'→[this+0x1ec]／'ANbu','AHbu','AEbu','AGbu','AObu','AUbu'→[this+0x1f4]}；其余 tag→[this+0x1dc/0x1e0] 句柄链走查：节点 0x6f044150 解析→next 对 [node+0x24/0x28]→门 {byte[node+0x20]&0x20 ? p4≠0 : p3≠0}→[p1 槽]=[node+0x34]→vt+0x1c 取型→{p2≠0 ? 比较 [node+0x34] : 比较 vt+0x1c 返值}==tag→〔p5≠0→0x6f02fbf0(型,tag) 类型门〕→命中返节点／尽返 0·census E8 恰 937（站表 sha256 43b0ecb9…0b38·caller containment 未做＝按需域窗）＋E9 恰 0·dword 0·tag 常量 BE 读 10 枚机器钉 =="
SUM_M2 = "== S-M2 FUN_6f4f7b30 own-body 全转录（6B/2 条·sha d8af297d…1042·`mov eax, 0x41736c61; ret`·pre cc×10·全库零定义＝本刀首钉）＝**'Asla' fourcc 零参取值器**（bare ret 零清栈）＝e0318『UnitAddSleepPerm/CanSleepPerm/IsSleeping/WakeUp 前置 0x6f4f7b30』之体＝R553 A1『tag 0x4255736c 查 0x6f46f440→0x6f4f7b30→0x6f46f440』读法精化候选：其前四枚 push（1/1/0/1）系第二次 0x6f46f440 查询实参（栈共享惯式）＝A1 实为 M1('BUsl',0,0,1,1)→M1('Asla',1,0,1,1)〔e0318『查询四实参 1,0,1,1』对合〕·census E8 恰 19 {0x6f1fa8ba(E8)∈FUN_6f1fa8a0 73B/32／0x6f1faa1d(E8)∈FUN_6f1faa00 51B/25／0x6f1faf2a(E8)∈FUN_6f1faf10 60B/28／0x6f1fb5aa(E8)∈FUN_6f1fb590 60B/26／0x6f42fbc7(E8)∈FUN_6f42fb90 196B/68／0x6f42fbd6(E8)∈FUN_6f42fb90 196B/68／0x6f42fc00(E8)∈FUN_6f42fb90 196B/68／0x6f44092f(E8)∈FUN_6f4408f0 150B/60／0x6f451abf(E8)∈FUN_6f451ab0 89B/43／0x6f466045(E8)∈FUN_6f466030 176B/69／0x6f466054(E8)∈FUN_6f466030 176B/69／0x6f46608a(E8)∈FUN_6f466030 176B/69／0x6f47a23f(E8)∈FUN_6f47a160 400B/148／0x6f47b8e1(E8)∈FUN_6f47b8c0 62B/26／0x6f4e3a6f(E8)∈FUN_6f4e3a60 85B/34／0x6f503075(E8)∈FUN_6f503070 23B/6／0x6f5093d2(E8)∈FUN_6f5093b0 57B/21／0x6f586295(E8)∈FUN_6f586210 276B/100／0x6f5dd986(E8)∈A1 FUN_6f5dd920 208B/81}·dword 0 =="
SUM_M3 = "== S-M3 FUN_6f5a41e0 own-body 全转录（89B/43 条·sha 378b6dcd…bdd7·push ebp 序言·pre cc×7·ret 4·全库零定义＝本刀首钉）＝**AGILE 智能指针改指派体** thiscall(arg1 节点)：arg1≠0→tag=this→0x6f6675d0('uref')→arg1 vt+0x1c(tag) 查接口→0x6f02fbf0(接口,tag) 类型门≠0→esi=arg1／否则 esi=0→旧 [this]≠esi→释放旧（dec [old+4]→vt slot0）→esi∧arg1→inc [arg1+4]→[this]=esi→返 this＝R553 D『链走查 0x6f5a41e0(next)』读法精化候选（非 next 取值·系对 [ebp-0x10] 智能指针的改指派；节点步进 0x24 在 D 体内）·与 M4 FUN_6f597800〔R545 S-C7 'uref' 借出 setter 150B/60 sha 17fb164b…fbe1 零漂移复钉〕同核异帧（M3 无 SEH·带旧值≠新值门）·census E8 恰 5 {0x6f8a531c(E8)∈FUN_6f8a51c0 471B/159／0x6f8a5a4a(E8)∈D FUN_6f8a58c0 491B/140／0x6f8a6d84(E8)∈FUN_6f8a65c0 2867B/805／0x6f8a8dbc(E8)∈FUN_6f8a8ad0 955B/316／0x6f8ad54f(E8)∈FUN_6f8ad370 649B/222}·dword 0 =="
SUM_M45 = '== S-M4/M5 引用即闭：M4 FUN_6f597800 [0x6f597800,0x6f597896) 150B/60 条·sha 17fb164b…fbe1＝R545 S-C7 体级在档零漂移复钉（R553 ChkM-4『仅提及无伪码』归类勘正候选）／M5 FUN_6f667100 [0x6f667100,0x6f66717e) 126B/49 条·sha 396e2dae…4c23＝e0318-deep-static Q1-04『非英雄体：记录 [+0xe4] 后经 Misc/MaxUnitLevel getter 夹取（cmovg 上界）』行为级在档·本刀 extent/sha 复钉不重录（census E8 恰 11＋E9 恰 2·dword 0） =='
SUM_BYREF = '== S-BYREF byref 受方读侧逐句（R553 沿留③『D2/T1/T2 byref 受方读侧推定未逐句』之 T1/T2 两途闭合·D2 途未取＝按需沿留）＝**T1 途（soft_mul 0x6f0527e0 203B/78 条·sha 6a25acc3…2cb5 零漂移复钉）**：ABI ecx=&dst／edx=&lhs／栈=&rhs·读侧站 0x6f0527e3 `mov eax,[ebp+8]`（rhs 指针）／0x6f0527e7 `mov ebx,[edx]`（lhs 解引）／0x6f0527ea `mov edx,[eax]`（rhs 解引）／0x6f0527ef `mov edi,ecx`（dst）→0x6f052864 `mov [edi],edx`＋`mov eax,edi`（返 &dst）＝T1 站 0x6f34d71f 实参 {rhs=&[0x6fbb828c]·lhs=&arg1·dst=&[ebp-0x20]}→0x6f34d72f `mov ecx,eax`→FUN_6f052f30 73B/31 条·sha 0c78593f…cb5b（`mov esi,[ecx]` 解引·向零取整）＝v＝(int)(arg1′×1200.0f)＝**T2 途四跳传递**：T2 站 0x6f5e94e7 `push 0x6fbb828c`（栈参 p2）→FUN_6f03ee40 124B/45 条·sha 4cbda963…3c88〔e0263:85 既档〕0x6f03ee94 `push [ebp+0xc]` 透传→FUN_6f045f20 ctor 85B/32 条·sha bb13e0a6…8335：p5=[ebp+0x1c]→0x6f045f5d `push [ebp+0x1c]` 透传→**FUN_6f046390 119B/42 条·sha 0e49523e…f753＝半径消费核**：0x6f0463a1 `mov edi,[ebp+8]`（指针入 edi）→this 句柄对 {+8,+0xc} 0x6f037350 解析→esi=target→[target+0x50] 位型×2^5（指数域加 0x02800000·指数域 0 时保持＝零保持）入 [ebp-4]→0x6f0463c1 `mov edx,edi`＋`lea ecx,[ebp+8]`→**0x6f0528b0 soft_sub（读侧站 0x6f0528b7 `mov edx,[edx]`＝半径槽 1200.0f 在此首次解引）**→→栈槽 = 1200.0f − 32×[target+0x50]→|·| 与 [0x6fb59468]〔静态 0x3456bf95＝2.0e-7f〕comiss（const > |diff|→不动返）→否则 [target+0x50] = 半径×2^−5（位型 +0xfd800000·半径位型 <0x03000000 时写 0）＝**同步设值核：|32×[target+0x50]−半径|≥2e-7f 时置 [target+0x50]←半径/32（1200.0f→37.5f）**·byref 链四站全钉 =='
SUM_JOIN = "== S-JOIN 查库对账勘正 ChkN（落库历史节原文不回改·本节正引）＝**ChkN-1** T1 FUN_6f34d500＝Ghidra 伪码既档（raw 两份＋ev24 S1/S2/S3 钉＋e0340:564 语义名）→R553 沿留②之 T1 引用即闭＝**ChkN-2** R552 X4『T1 [.,0x6f34d867) 871B/270』＝缝合假界→真界 848B/261（Ghidra len=848 对合·邻体 T1n 新登记）＝**ChkN-3** R552 X4『T2 [.,0x6f5e956b) 203B/69』＝缝合假界→真界 176B/61（邻体 T2n＝CAbilityManaBurn vt[50] 新登记）＝**ChkN-4** R553 ChkM-4『仅提及无伪码 {…0x6f597800 R548…}』＝实为 R545 S-C7 体级在档（150B/60 sha 17fb164b…）；同清单 0x6f4f7b30＝'Asla' 取值器（本刀首钉）·0x6f667100＝e0318 行为级在档·0x6f5a41e0／0x6f46f440＝本刀首钉＝**ChkN-5（读法精化候选）** R553 A1『查 0x6f46f440→0x6f4f7b30→0x6f46f440』＝0x6f4f7b30 零参 fourcc 取值器·其前四枚 push 属第二次查询实参（栈共享惯式·CARRY14 教训②族）＝**ChkN-6（读法精化候选）** R553 D『0x6f597800→链走查 0x6f5a41e0(next)』＝两者皆 AGILE 智能指针体（M4 借出 setter／M3 改指派体）·非 next 取值＝**ChkN-7** R553 沿留⑤『D7 owner+0x164 槽消费语境』闭合：owner+0x164＝内嵌多态子对象（[+0] 为 vt·vt+0x14 取器·[+8/+0xc] 句柄对经 0x6f037350 解析回 owner 单位）＝RangeListener 工厂 FUN_6f03ee40 的 this（R552 X3 以 &unit+0x164 作枚举查询第 2 实参同槽）＝**ChkN-8** 异类同位移登记：CAbility+0x174（T2：RangeListener 持有槽·引用计数对象指针）vs CUnit+0x174/0x178（R553 E1：任务栈顶句柄对）＝同偏移异类·消费时按类分读＝**ChkN-9** 新见订单 id {0xd01aa／0xd01ad／0xd01ae 全库零在档·imm32 站 39/3/1}＋0xd01bf〔既档 HOST_EVENT_KEY·站 82〕＝业务名沿留（订单名域窗·R553 沿留①同族） =="
SUM_STR = "== S-STR 串锚／thunk 初值／RTTI／静态常量（机器钉）＝串锚 {'AttackNotifyDelay'@0x6f98b86c／'AttackNotifyRange'@0x6f98b880／'PingAttackColor'@0x6f98b8a0／'PingColor'@0x6f98b894／'Position.cpp'@0x6f9529d8〔alloc 标签〕／'Misc'@0x6f951b14〔配置源〕／'GuardReturnTime'@0x6f9ae0fc}＝CRT thunk 族 `mov edx,imm; mov ecx,&slot; jmp 0x6f053b90`（int→f32 构造器）初值 {[0x6fbb828c]←1200→1200.0f@[0x6f001a90]／[0x6fbb81dc]←2→2.0f@[0x6f001be0]／[0x6fbb8210]←15→15.0f@[0x6f001af0]／[0x6fbb8288]←1000→1000.0f@[0x6f001a50]／[0x6fbb81e0]←3→3.0f@[0x6f001c30]／[0x6fbe79f8]←2→2.0f@[0x6f00b520]／[0x6fbe79fc]←32→32.0f@[0x6f00b580]〔R553 C『DAT_6fbe79fc comiss/cmovbe 上钳』常量定值〕}·dword 引用数 [0x6fbb828c] 8／[0x6fbb81dc] 98／[0x6fbb8210] 4／[0x6fbb8288] 27／[0x6fbb81e0] 43／[0x6fbe79f8] 2／[0x6fbe79fc] 29＝RTTI {vt 0x6fa3e784 slot50→0x6f5e94a0 .?AVCAbilityManaBattery@@／vt 0x6fa3ec90 slot50→0x6f5e9550 .?AVCAbilityManaBurn@@／vt 0x6f952994 .?AVRangeListener@@}＝静态常量 {[0x6fb593ec] 0.5f／[0x6fb59478] FLT_MAX／[0x6fb5940c] 0.9f／[0x6fb59398] 1e-3f／[0x6fb59468] 0x3456bf95＝2.0e-7f} =="


def build_summary():
    L = []
    L.append("# BATTLE-CARRY16-EV 摘要（battle 台账 R554·零桥 capstone PE 直读·机械生成）")
    L.append("# 源数据：Game.dll sha256=%s" % sha)
    L.append("# 面：R553 沿留⑦callee 五件 own-body＋②T1/T2 宿主语义（[0x6fbb828c] 半径实参消费者）＋③byref 受方读侧＋⑤owner+0x164 槽语境＋余力仅提及族 M1–M5")
    L.append("# 计数：体 %d 全转录（%d 条）＋引用即闭/复钉 %d＋caller containment %d 站＋钉值 %d＋量级钉 %d" % (len(SEQ), sum(len(v) for v in SEQ.values()), len(BODY) - len(SEQ), sum(len(v) for v in CALLERS.values()), len(PINS), len(QTY)))
    L.append(SUM_K1)
    L.append("")
    L.append(SUM_K1t)
    L.append("")
    L.append(SUM_K2)
    L.append("")
    L.append(SUM_K2a)
    L.append("")
    L.append(SUM_K3)
    L.append("")
    L.append(SUM_K4)
    L.append("")
    L.append(SUM_K5)
    L.append("")
    L.append(SUM_T2)
    L.append("")
    L.append(SUM_T2n)
    L.append("")
    L.append(SUM_T1)
    L.append("")
    L.append(SUM_T1n)
    L.append("")
    L.append(SUM_M1)
    L.append("")
    L.append(SUM_M2)
    L.append("")
    L.append(SUM_M3)
    L.append("")
    L.append(SUM_M45)
    L.append("")
    L.append(SUM_BYREF)
    L.append("")
    L.append(SUM_JOIN)
    L.append("")
    L.append(SUM_STR)
    L.append("")
    L.append("== 验证 ==")
    L.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return chr(10).join(L) + chr(10)


if "--write" in sys.argv and not FAILS:
    open(SUMMARY_PATH, "w", encoding="utf-8", newline=chr(10)).write(build_summary())
    print("written:", SUMMARY_PATH)
if "--check" in sys.argv:
    _old = open(SUMMARY_PATH, "rb").read()
    _new = build_summary().encode("utf-8")
    if _old == _new:
        print("CHECK SAME", hashlib.sha256(_old).hexdigest())
    else:
        print("CHECK MISMATCH disk=%s built=%s" % (hashlib.sha256(_old).hexdigest(), hashlib.sha256(_new).hexdigest()))
        FAILS.append(("CHECK.summary_mismatch", ""))
print("checks=%d fail=%d" % (len(CHECKS), len(FAILS)))
for _n, _d in FAILS:
    print("FAIL:", _n, _d)
if FAILS:
    sys.exit(1)
print("SELF-CHECK ALL PASS")
