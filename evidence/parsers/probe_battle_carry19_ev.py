# probe_battle_carry19_ev.py -- BATTLE-CARRY19-EV（battle 台账 R556）零桥 capstone PE 直读取证探针
#   面：①R555 沿留② D2 途 byref 受方读侧＝D2 FUN_6f47b330 三出参查询体复钉＋ABI 精化＋唯受方 C1 FUN_6f4782c0 读侧逐句
#     （R551 SEQ 既档 join·caller containment）②R555 沿留③ D8 FUN_6f21cb10 [obj+0x200] 槽域语义（全镜像 disp32=0x200
#     dword 形普查＋CUnit 域 +0x5c 共现切片）＋D1/D8 bit29（0x20000000）旗语义（全镜像 imm32 普查·跨字段假阳性剔除）
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/battle-carry19-ev/build_probe19.py
#   自 recon_out19.json／post19.json／libidx19.json 机械产出·零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry19_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/battle-carry19-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（zb19 verbatim 内嵌） ============
GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

DATA = open(GAME_DLL, "rb").read()
SHA = hashlib.sha256(DATA).hexdigest()
assert SHA == EXPECT_SHA256, SHA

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
        # CARRY17 扩：E9 尾跳后零垫直落序言形（jmp_tail_seamless·thunk 连排 `56 8b f1` 起头无 cc 垫）终点同为次入口候选
        if kind in ("ret_seamless_prologue", "jmp_tail_seamless") and s < end <= station and end not in cands:
            if kind == "ret_seamless_prologue" or prologue_like(raw(end, 8) or b"") is not None:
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


# ============ 机械钉值（build_probe19 注入） ============
SUM_D2 = '== S-D2 FUN_6f47b330 复钉＋ABI 机读精化（362B/110 条·sha 8985830c…71b6＝R552 S-D2 既钉零漂移·SEQ 本刀复钉逐元组对拍·rets 2 站 ret 0xc·尾 cc×6·SEH 帧＋cookie 0x6fb6a774）＝**三出参查询体 thiscall(ecx=unit·3 栈参 ret 0xc)**＝双门 {soft_sub 0x6f0528b0(&t,&[esi+0x40c],&[0x6fbb81d4]＝0.0f)→|位型&0x7fffffff| comiss [0x6fb59398]（1e-3f·R554 既档 ε）ja→早退 0＝[+0x40c] 近零门／comiss 0.0f,[esi+0x40c] ja→早退 0＝[+0x40c] 负值门}→[esi+0x3ec/0x3f0] 句柄对→0x6f044150→**0x6f1d5720 换算体**〔e0213:668 既档 join·本刀 extent/sha 首钉 150B/60 sha 17f161c8…7836·E8 恰 24 对合 ChkL-2〕→obj vt+0xb8(&[ebp-0x34])→0x6f03b720〔e0313 既档〕→**[[esi+0x3f8]] vt slot0(obj,1)＋[[esi+0x400]] vt slot0(&[ebp-0x24],1)＝换算产物对 [+0x3f8]/[+0x400] 双槽挂接调用**→**三出参写站 {*[ebp+8]=[esi+0x3fc]／*[ebp+0xc]=[esi+0x404]／*[ebp+0x10]=[esi+0x40c]}（0x6f47b448/0x6f47b453/0x6f47b45e）**→换算 obj 引用计数释放→mov eax,1 ret 0xc＝census E8 恰 1 {0x6f4782f5∈C1}·dword 0 =='

SUM_READ = '== S-READSIDE D2 受方读侧逐句（R555 沿留②主面·R554 沿留②之 D2 途闭合·唯受方＝C1）＝**装配（0x6f4782e7..0x6f4782f5）**：`lea eax,[ebp+0xc]; push`→`lea eax,[ebp+8]; push`→`lea eax,[ebp-4]; push`→`call 0x6f47b330`（ecx=edi=unit）＝三栈槽出参 {out_a=[ebp-4]←unit+0x3fc／out_b=[ebp+8]←unit+0x404／out_c=[ebp+0xc]←unit+0x40c}＝**0x6f4782fa `test eax,eax; je 0x6f478338`＝D2 返 0（双门未过）→跳派单支**；非零支：**D3 0x6f47ae90(ecx=edi·&[ebp-0xc])**〔R552 双槽现值查询 max 形既档〕→push 返值→**soft_add 0x6f0529d0(&[ebp-8],&[ebp+0xc]＝out_c,栈顶＝D3 返值)**〔e0278:1666 E3 soft_add 274B/108 既档 join〕＝[ebp-8]＝out_c＋D3 现值→`[[esi]+0xb8](esi)` 部件→**0x6f03e260(部件,&[ebp-8],&[ebp-4],&[ebp+8],1) 订单下发判定包装**〔CAL1 下路订单臂同原语 join·e0250 dump〕→test eax→je 0x6f4782dd＝**三出参消费形＝{out_c 合成后作参 1／out_a 作参 2／out_b 作参 3／常量 1 尾参}直通订单下发判定**＝汇合后段（0x6f478338..）ebx=[edi+0x30] 惰取→门 {[esi+0xec]>0 ∧ byte[ebx+0x5c]&4}／byte[esi+0x60]&1→D4 0x6f479450(&[ebp-8])〔e0257 武器槽选择体既档〕→D5 0x6f651900(ebx,1,·)〔转发体既档〕…＝本窗零行为推断·站级机器转录 =='

SUM_CHOST = '== S-CHOST C1 FUN_6f4782c0 复钉＋双宿主（408B/152 条·sha 7aa96ef9…0860＝R551 S-C1 既钉零漂移·SEQ 既档不重录）＝census E8 恰 2 {0x6f476423∈**K1 FUN_6f4763f0**〔R550 既钉 344B/126 sha 675526fc…0cd4 零漂移复钉〕／0x6f480bed∈**FUN_6f480a00**〔carry12b K3＝e0340 L635 逐句既档引用即闭·624B/194 sha fb1d2f9c…448c 零漂移复钉·extent 尾端 0x6f480c70＝次序言起点无缝〕}＝caller containment 2 站全过·D2/D1/D8 三体 caller 站宿主全归（11 站） =='

SUM_D8 = '== S-D8/D1 复钉＝**D8 FUN_6f21cb10 27B/8 条 sha 1474d3d6…9e2＝R552 既钉零漂移**＝`test [ecx+0x5c],0x20000000`（站 0x6f21cb13·bit29）＋`cmp [ecx+0x200],0`（站 0x6f21cb1b·jbe 门）→1/0＝**旗29 ∧ 子组链非空** 谓词（+0x200 域语义见 S-DISP200）·census E8 恰 6＝**D1 FUN_6f47bf10 74B/32 条 sha e87808e6…929d＝R552 既钉零漂移**＝`test [ecx+0x20],0x20000000`（站 0x6f47bf16·bit29 早退门）＋[ecx+0x2d4..+0x334] 8 槽×12B 双 dword 匹配→1/0·census E8 恰 2 =='

SUM_BIT29 = '== S-BIT29 bit29（0x20000000）全镜像旗语义普查＝.text imm32 字节场 141（跨字段假阳性剔除后）**真站 101** {GATE 65／SET-OR 28／PUSH-ARG 5／SET-MOV 2／CLEAR 1}＝数据侧非指令场 {.rdata 631／.data 73／_RDATA 4／.rsrc 3／.reloc 89}＝**槽位族**：CUnit+0x5c 43 站（GATE 40＝D8 同槽同位家族〔0x6f20aeb0/0x6f234710/0x6f3ed9b0/0x6f476580/0x6f47a160/0x6f47bea0/0x6f4ffb10/0x6f57d7d0/0x6f57d920/0x6f5e51b0/0x6f5e5850/0x6f5e9fd0/0x6f5ea3f0/0x6f5ef370/0x6f5ef870/0x6f5f0ea0/0x6f5f1510/0x6f5f3110/0x6f636960/0x6f650050/0x6f650260×2/0x6f69b4d0/0x6f69ce50/0x6f69d0c0/0x6f69deb0/0x6f69e060/0x6f69e770/0x6f6b4de0/0x6f88ff40/0x6f890e80/0x6f898560/0x6f8a4b00/0x6f8a8910/0x6f8aad10/0x6f8ad6e0 等·全表在探针 BIT29〕＋SET-OR 3＝**0x6f653220/0x6f66c930/0x6f67b1c0**＝CUnit+0x5c bit29 唯三直写站）／+0x20 族 21 站（GATE 11＋SET-OR 10＝{0x6f414410/0x6f414c00/0x6f47e4b0〔同体 test+or 对〕/0x6f515320/0x6f53f890/0x6f67afe0/0x6f67dba0/0x6f6af9f0/0x6f6afb60/0x6f6afcb0}＝D1 同槽同位家族）／+0x1b0 3 站（1 GATE＋2 SET-OR）＝第三类旗字／+0x10 3 站∈**0x6f661060 枚举查询核**〔e0250:471 既档〕旗字＝寄存器合成族（H1 FUN_6f47ff50〔R553 订单域发起核〕3 站 mov ebx/or edi/or ebx＋0x6f7ae230 or eax＋0x6f8163f0 test edx＋0x6f81dd60 cmp eax＋0x6f119c5b/0x6f18255c/0x6f5ea12b/0x6f851500/0x6f851790 test reg）＝**e0257j 攻击允许位掩码族 join**：0x6f691240 SET-MOV（组装体·carry13b ChkL-2 既档名）＋0x6f68aa30 CLEAR＝**全镜像唯一 and 清位站（瀑布门·e0257j/k 既档名）**＝push-arg 5（0x6f2148b0/0x6f22b500×2/0x6f8319f0/0x6f831b40）＝异槽散站 {+0x4c×2/+0x48/+0x40×2/+0x88〔or〕/+0x10〔0x6f851290〕/[eax]}＝宿主 join（libidx19 五档）：doc 56／sum 8／dump·raw 12／zero 13＝**D1/D8 bit29 旗语义＝攻击允许掩码族成员位·CUnit+0x5c 支直写站唯三·CAbility+0x20 支直写站 10·全镜像唯一清位站＝0x6f68aa30 瀑布门** =='

SUM_DISP200 = '== S-DISP200 D8 [obj+0x200] 槽域语义（全镜像 disp32=0x200 dword 形普查）＝.text 字节场 1975（modrm 形预过滤＋覆盖指令mem-operAND disp==0x200 dword 字段级核验·跨字段假阳性剔除）**真站 448**（287 宿主·类 {W 120/R 246/RMW 18/CMP 62/UNRESOLVED 2}·宿主 join {doc 153/sum 45/dump·raw 54/zero 35}）＝**CUnit 域机械界定＝宿主体含 [reg+0x5c] 旗字共现（55 宿主）→切片 71 站 {CMP 43/R 20/W 8}**＝D8 本体站 0x6f21cb1b `cmp [ecx+0x200],0`＝CMP 43 站家族（0x6f20aeb0/0x6f234710 同款门）＝**W 8 站 {清零 4＝0x6f05c620/0x6f643580/0x6f682b00×2/0x6f70be00＋挂链值写 4＝FUN_6f270630×2（0x6f270962/0x6f270a51）＋0x6f66f310}**＝**FUN_6f270630 链域形状机读坐实（本刀逐站表 CHAIN630）：[+0x200] 头（mov/lea×6）＋[+0x204] 读＋[+0x208] inc×3 计数＋[+0x20c] 写＝1135B/360 条 ret_cc1〔本刀 extent/sha 新钉〕＝**e0213 定谳②『CSelectionWar3 [this+0x200] 子组链域』同构域·异类同位移 join（[+0x204] 头节点域＋[+0x208] 组计数域＋[+0x20c]）＝CUnit+0x200 域＝子组链域头**＝**D8 门语义＝旗29 ∧ 子组链非空（[+0x200]>0）**·既有档案 CUnit+0x200 零语义名（e0213 +0x200 提及系 CSelectionWar3 异类） =='

SUM_JOIN = '== S-JOIN 查库对账（落库历史节原文不回改·本节正引）＝**ChkR-1** R555 沿留②『D2 途 byref 受方读侧』闭合＝唯受方 C1（census E8 恰 1 续认）·R552 S-D2『三出参 {[ebp+8]=+0x3fc/[ebp+0xc]=+0x404/[ebp+0x10]=+0x40c}』本刀机读精化＝出参槽为调用方栈槽（指针）·源域为 unit+0x3fc/0x404/0x40c 三 float 直出＝**ChkR-2** R552 S-D2『[esi+0x3f8/0x400] vt slot0 双调用』本刀 ABI 精化＝换算产物 obj 挂接调用（edx=obj/edx=&栈槽·尾参 1）·语义名沿留＝**ChkR-3** R555 沿留③闭合：D8 [obj+0x200] 域＝子组链域头（e0213 CSelectionWar3+0x200 同构异类 join·CUnit+0x200 档内零语义名→本刀域定谳）＋D1/D8 bit29＝攻击允许掩码族成员位（e0257j/k 既档名 join·全镜像唯一清位站 0x6f68aa30）＝**ChkR-4** FUN_6f480a00 双名对账＝carry12b 命名 K3／R551 S-C1 宿主注记同址＝e0340 L635 逐句既档引用即闭（本刀 extent/sha 零漂移复钉）＝**ChkR-5（读法精化）** carry13b S-D8『0x6f480b94∈K3』之 K3＝FUN_6f480a00（非 R550 K3 FUN_6f4799e0·后者 101B/38 为 K2 callee 族）＝避免跨轮名碰撞·本刀以地址为准 =='

BODY = {
    'D2': (0x6f47b330, 0x6f47b49a, 362, 110, '8985830cfe64863e4f22caf4b77958aa697695bb250e63c6cc48eaa43f7671b6', 6, '558bec', 10, '558bec', 0x6f47b49a, 'ret_cc6'),
    'C1': (0x6f4782c0, 0x6f478458, 408, 152, '7aa96ef9d8c3c04f2723607e5c0356cc59a920a45b7d1f29ca72027e951a0860', 8, '558bec', 4, '83793c', 0x6f478458, 'ret_cc8'),
    'D1': (0x6f47bf10, 0x6f47bf5a, 74, 32, 'e87808e6551d1d2adb58568d289f691e7eed9c8e56dd135336f7dd46ed50292d', 6, '558bec', 6, '33c039', 0x6f47bf5a, 'ret_cc6'),
    'D8': (0x6f21cb10, 0x6f21cb2b, 27, 8, '1474d3d670e897db1bf10351ba25e01a2e8b9ef578ef64d760667768cc72f9e2', 5, 'f7415c', 10, '558bec', 0x6f21cb2b, 'ret_cc5'),
    'CONV': (0x6f1d5720, 0x6f1d57b6, 150, 60, '17f161c878d23836fef4fdeb4b1bff57012e8b525910a99751f861cf0d07ece2', 10, '558bec', 9, '558bec', 0x6f1d57b6, 'ret_cc10'),
    'K1': (0x6f4763f0, 0x6f476548, 344, 126, '675526fc0c22068015c6410937072e35326c31baa875dc3acaedfc9eddc60cd4', 8, '558bec', 4, '568bf2', 0x6f476548, 'ret_cc8'),
    'H1B': (0x6f480a00, 0x6f480c70, 624, 194, 'fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c', 0, '558bec', 5, '558bec', 0x6f480c70, 'ret_seamless_prologue'),
}

SEQ_D2 = [
        ('0x6f47b330', '55', 'push', 'ebp'),
        ('0x6f47b331', '8bec', 'mov', 'ebp, esp'),
        ('0x6f47b333', '6aff', 'push', '-1'),
        ('0x6f47b335', '68485b8f6f', 'push', '0x6f8f5b48'),
        ('0x6f47b33a', '64a100000000', 'mov', 'eax, dword ptr fs:[0]'),
        ('0x6f47b340', '50', 'push', 'eax'),
        ('0x6f47b341', '83ec28', 'sub', 'esp, 0x28'),
        ('0x6f47b344', '56', 'push', 'esi'),
        ('0x6f47b345', 'a174a7b66f', 'mov', 'eax, dword ptr [0x6fb6a774]'),
        ('0x6f47b34a', '33c5', 'xor', 'eax, ebp'),
        ('0x6f47b34c', '50', 'push', 'eax'),
        ('0x6f47b34d', '8d45f4', 'lea', 'eax, [ebp - 0xc]'),
        ('0x6f47b350', '64a300000000', 'mov', 'dword ptr fs:[0], eax'),
        ('0x6f47b356', '8bf1', 'mov', 'esi, ecx'),
        ('0x6f47b358', '8b860c040000', 'mov', 'eax, dword ptr [esi + 0x40c]'),
        ('0x6f47b35e', '8d4de4', 'lea', 'ecx, [ebp - 0x1c]'),
        ('0x6f47b361', '8b15d481bb6f', 'mov', 'edx, dword ptr [0x6fbb81d4]'),
        ('0x6f47b367', '8945e8', 'mov', 'dword ptr [ebp - 0x18], eax'),
        ('0x6f47b36a', '8d45ec', 'lea', 'eax, [ebp - 0x14]'),
        ('0x6f47b36d', '8955ec', 'mov', 'dword ptr [ebp - 0x14], edx'),
        ('0x6f47b370', '8d55e8', 'lea', 'edx, [ebp - 0x18]'),
        ('0x6f47b373', '50', 'push', 'eax'),
        ('0x6f47b374', 'e83775bdff', 'call', '0x6f0528b0'),
        ('0x6f47b379', 'f30f10059893b56f', 'movss', 'xmm0, dword ptr [0x6fb59398]'),
        ('0x6f47b381', '8b00', 'mov', 'eax, dword ptr [eax]'),
        ('0x6f47b383', '25ffffff7f', 'and', 'eax, 0x7fffffff'),
        ('0x6f47b388', '8945e8', 'mov', 'dword ptr [ebp - 0x18], eax'),
        ('0x6f47b38b', '0f2f45e8', 'comiss', 'xmm0, dword ptr [ebp - 0x18]'),
        ('0x6f47b38f', '0f87f1000000', 'ja', '0x6f47b486'),
        ('0x6f47b395', '8b0dd481bb6f', 'mov', 'ecx, dword ptr [0x6fbb81d4]'),
        ('0x6f47b39b', '8b860c040000', 'mov', 'eax, dword ptr [esi + 0x40c]'),
        ('0x6f47b3a1', '894de8', 'mov', 'dword ptr [ebp - 0x18], ecx'),
        ('0x6f47b3a4', 'f30f1045e8', 'movss', 'xmm0, dword ptr [ebp - 0x18]'),
        ('0x6f47b3a9', '8945ec', 'mov', 'dword ptr [ebp - 0x14], eax'),
        ('0x6f47b3ac', '0f2f45ec', 'comiss', 'xmm0, dword ptr [ebp - 0x14]'),
        ('0x6f47b3b0', '0f87d0000000', 'ja', '0x6f47b486'),
        ('0x6f47b3b6', '8b86ec030000', 'mov', 'eax, dword ptr [esi + 0x3ec]'),
        ('0x6f47b3bc', '8d8eec030000', 'lea', 'ecx, [esi + 0x3ec]'),
        ('0x6f47b3c2', '234104', 'and', 'eax, dword ptr [ecx + 4]'),
        ('0x6f47b3c5', '83f8ff', 'cmp', 'eax, -1'),
        ('0x6f47b3c8', '7504', 'jne', '0x6f47b3ce'),
        ('0x6f47b3ca', '33c0', 'xor', 'eax, eax'),
        ('0x6f47b3cc', 'eb05', 'jmp', '0x6f47b3d3'),
        ('0x6f47b3ce', 'e87d8dbcff', 'call', '0x6f044150'),
        ('0x6f47b3d3', '50', 'push', 'eax'),
        ('0x6f47b3d4', '8d4df0', 'lea', 'ecx, [ebp - 0x10]'),
        ('0x6f47b3d7', 'e844a3d5ff', 'call', '0x6f1d5720'),
        ('0x6f47b3dc', '8b55f0', 'mov', 'edx, dword ptr [ebp - 0x10]'),
        ('0x6f47b3df', 'c745fc00000000', 'mov', 'dword ptr [ebp - 4], 0'),
        ('0x6f47b3e6', '85d2', 'test', 'edx, edx'),
        ('0x6f47b3e8', '744e', 'je', '0x6f47b438'),
        ('0x6f47b3ea', '8d45cc', 'lea', 'eax, [ebp - 0x34]'),
        ('0x6f47b3ed', '8bca', 'mov', 'ecx, edx'),
        ('0x6f47b3ef', '50', 'push', 'eax'),
        ('0x6f47b3f0', '8b02', 'mov', 'eax, dword ptr [edx]'),
        ('0x6f47b3f2', 'ff90b8000000', 'call', 'dword ptr [eax + 0xb8]'),
        ('0x6f47b3f8', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f47b3fa', 'e82103bcff', 'call', '0x6f03b720'),
        ('0x6f47b3ff', '8b45cc', 'mov', 'eax, dword ptr [ebp - 0x34]'),
        ('0x6f47b402', '8d8ef8030000', 'lea', 'ecx, [esi + 0x3f8]'),
        ('0x6f47b408', '8945d8', 'mov', 'dword ptr [ebp - 0x28], eax'),
        ('0x6f47b40b', '8d55d8', 'lea', 'edx, [ebp - 0x28]'),
        ('0x6f47b40e', '8b45d0', 'mov', 'eax, dword ptr [ebp - 0x30]'),
        ('0x6f47b411', '8945dc', 'mov', 'dword ptr [ebp - 0x24], eax'),
        ('0x6f47b414', '8b45d4', 'mov', 'eax, dword ptr [ebp - 0x2c]'),
        ('0x6f47b417', '8945e0', 'mov', 'dword ptr [ebp - 0x20], eax'),
        ('0x6f47b41a', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f47b41c', '6a01', 'push', '1'),
        ('0x6f47b41e', '52', 'push', 'edx'),
        ('0x6f47b41f', 'ff10', 'call', 'dword ptr [eax]'),
        ('0x6f47b421', '8b8600040000', 'mov', 'eax, dword ptr [esi + 0x400]'),
        ('0x6f47b427', '8d8e00040000', 'lea', 'ecx, [esi + 0x400]'),
        ('0x6f47b42d', '6a01', 'push', '1'),
        ('0x6f47b42f', '8d55dc', 'lea', 'edx, [ebp - 0x24]'),
        ('0x6f47b432', '52', 'push', 'edx'),
        ('0x6f47b433', 'ff10', 'call', 'dword ptr [eax]'),
        ('0x6f47b435', '8b55f0', 'mov', 'edx, dword ptr [ebp - 0x10]'),
        ('0x6f47b438', '8b4508', 'mov', 'eax, dword ptr [ebp + 8]'),
        ('0x6f47b43b', '8b8efc030000', 'mov', 'ecx, dword ptr [esi + 0x3fc]'),
        ('0x6f47b441', 'c745fcffffffff', 'mov', 'dword ptr [ebp - 4], 0xffffffff'),
        ('0x6f47b448', '8908', 'mov', 'dword ptr [eax], ecx'),
        ('0x6f47b44a', '8b450c', 'mov', 'eax, dword ptr [ebp + 0xc]'),
        ('0x6f47b44d', '8b8e04040000', 'mov', 'ecx, dword ptr [esi + 0x404]'),
        ('0x6f47b453', '8908', 'mov', 'dword ptr [eax], ecx'),
        ('0x6f47b455', '8b4510', 'mov', 'eax, dword ptr [ebp + 0x10]'),
        ('0x6f47b458', '8b8e0c040000', 'mov', 'ecx, dword ptr [esi + 0x40c]'),
        ('0x6f47b45e', '8908', 'mov', 'dword ptr [eax], ecx'),
        ('0x6f47b460', '85d2', 'test', 'edx, edx'),
        ('0x6f47b462', '740b', 'je', '0x6f47b46f'),
        ('0x6f47b464', 'ff4a04', 'dec', 'dword ptr [edx + 4]'),
        ('0x6f47b467', '7506', 'jne', '0x6f47b46f'),
        ('0x6f47b469', '8b02', 'mov', 'eax, dword ptr [edx]'),
        ('0x6f47b46b', '8bca', 'mov', 'ecx, edx'),
        ('0x6f47b46d', 'ff10', 'call', 'dword ptr [eax]'),
        ('0x6f47b46f', 'b801000000', 'mov', 'eax, 1'),
        ('0x6f47b474', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'),
        ('0x6f47b477', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'),
        ('0x6f47b47e', '59', 'pop', 'ecx'),
        ('0x6f47b47f', '5e', 'pop', 'esi'),
        ('0x6f47b480', '8be5', 'mov', 'esp, ebp'),
        ('0x6f47b482', '5d', 'pop', 'ebp'),
        ('0x6f47b483', 'c20c00', 'ret', '0xc'),
        ('0x6f47b486', '33c0', 'xor', 'eax, eax'),
        ('0x6f47b488', '8b4df4', 'mov', 'ecx, dword ptr [ebp - 0xc]'),
        ('0x6f47b48b', '64890d00000000', 'mov', 'dword ptr fs:[0], ecx'),
        ('0x6f47b492', '59', 'pop', 'ecx'),
        ('0x6f47b493', '5e', 'pop', 'esi'),
        ('0x6f47b494', '8be5', 'mov', 'esp, ebp'),
        ('0x6f47b496', '5d', 'pop', 'ebp'),
        ('0x6f47b497', 'c20c00', 'ret', '0xc'),
]

READSIDE_SETUP = [
        ('0x6f4782de', '33c0', 'xor', 'eax, eax'),
        ('0x6f4782e0', '5e', 'pop', 'esi'),
        ('0x6f4782e1', '8be5', 'mov', 'esp, ebp'),
        ('0x6f4782e3', '5d', 'pop', 'ebp'),
        ('0x6f4782e4', 'c20800', 'ret', '8'),
        ('0x6f4782e7', '8d450c', 'lea', 'eax, [ebp + 0xc]'),
        ('0x6f4782ea', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f4782ec', '50', 'push', 'eax'),
        ('0x6f4782ed', '8d4508', 'lea', 'eax, [ebp + 8]'),
        ('0x6f4782f0', '50', 'push', 'eax'),
        ('0x6f4782f1', '8d45fc', 'lea', 'eax, [ebp - 4]'),
        ('0x6f4782f4', '50', 'push', 'eax'),
        ('0x6f4782f5', 'e836300000', 'call', '0x6f47b330'),
]
READSIDE_AFTER = [
        ('0x6f4782fa', '85c0', 'test', 'eax, eax'),
        ('0x6f4782fc', '743a', 'je', '0x6f478338'),
        ('0x6f4782fe', '8d45f4', 'lea', 'eax, [ebp - 0xc]'),
        ('0x6f478301', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f478303', '50', 'push', 'eax'),
        ('0x6f478304', 'e8872b0000', 'call', '0x6f47ae90'),
        ('0x6f478309', '50', 'push', 'eax'),
        ('0x6f47830a', '8d550c', 'lea', 'edx, [ebp + 0xc]'),
        ('0x6f47830d', '8d4df8', 'lea', 'ecx, [ebp - 8]'),
        ('0x6f478310', 'e8bba6bdff', 'call', '0x6f0529d0'),
        ('0x6f478315', '8b06', 'mov', 'eax, dword ptr [esi]'),
        ('0x6f478317', '8bce', 'mov', 'ecx, esi'),
        ('0x6f478319', 'ff90b8000000', 'call', 'dword ptr [eax + 0xb8]'),
        ('0x6f47831f', '6a01', 'push', '1'),
        ('0x6f478321', '8d4d08', 'lea', 'ecx, [ebp + 8]'),
        ('0x6f478324', '51', 'push', 'ecx'),
        ('0x6f478325', '8d4dfc', 'lea', 'ecx, [ebp - 4]'),
        ('0x6f478328', '51', 'push', 'ecx'),
        ('0x6f478329', '8d4df8', 'lea', 'ecx, [ebp - 8]'),
        ('0x6f47832c', '51', 'push', 'ecx'),
        ('0x6f47832d', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f47832f', 'e82c5fbcff', 'call', '0x6f03e260'),
        ('0x6f478334', '85c0', 'test', 'eax, eax'),
        ('0x6f478336', '74a5', 'je', '0x6f4782dd'),
        ('0x6f478338', '53', 'push', 'ebx'),
        ('0x6f478339', '8b5f30', 'mov', 'ebx, dword ptr [edi + 0x30]'),
        ('0x6f47833c', '85db', 'test', 'ebx, ebx'),
        ('0x6f47833e', '7509', 'jne', '0x6f478349'),
        ('0x6f478340', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f478342', 'e89907bcff', 'call', '0x6f038ae0'),
        ('0x6f478347', '8bd8', 'mov', 'ebx, eax'),
        ('0x6f478349', '83beec00000000', 'cmp', 'dword ptr [esi + 0xec], 0'),
        ('0x6f478350', '7e0a', 'jle', '0x6f47835c'),
        ('0x6f478352', 'f6435c04', 'test', 'byte ptr [ebx + 0x5c], 4'),
        ('0x6f478356', '0f84e3000000', 'je', '0x6f47843f'),
        ('0x6f47835c', 'f6466001', 'test', 'byte ptr [esi + 0x60], 1'),
        ('0x6f478360', '0f85d9000000', 'jne', '0x6f47843f'),
        ('0x6f478366', '8d45f8', 'lea', 'eax, [ebp - 8]'),
        ('0x6f478369', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f47836b', '50', 'push', 'eax'),
        ('0x6f47836c', '56', 'push', 'esi'),
        ('0x6f47836d', 'e8de100000', 'call', '0x6f479450'),
        ('0x6f478372', '85c0', 'test', 'eax, eax'),
        ('0x6f478374', '0f85c5000000', 'jne', '0x6f47843f'),
        ('0x6f47837a', '50', 'push', 'eax'),
        ('0x6f47837b', '6a01', 'push', '1'),
        ('0x6f47837d', '8bcb', 'mov', 'ecx, ebx'),
        ('0x6f47837f', 'e87c951d00', 'call', '0x6f651900'),
        ('0x6f478384', '85c0', 'test', 'eax, eax'),
        ('0x6f478386', '7532', 'jne', '0x6f4783ba'),
        ('0x6f478388', '8b06', 'mov', 'eax, dword ptr [esi]'),
        ('0x6f47838a', '8bce', 'mov', 'ecx, esi'),
        ('0x6f47838c', '6a01', 'push', '1'),
        ('0x6f47838e', 'ff90b8000000', 'call', 'dword ptr [eax + 0xb8]'),
        ('0x6f478394', '50', 'push', 'eax'),
        ('0x6f478395', 'ff75f8', 'push', 'dword ptr [ebp - 8]'),
        ('0x6f478398', '8d45f4', 'lea', 'eax, [ebp - 0xc]'),
        ('0x6f47839b', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f47839d', '50', 'push', 'eax'),
]

CHAIN630 = [
        ('0x6f270648', '8b8704020000', 'mov', 'eax, dword ptr [edi + 0x204]'),
        ('0x6f27064f', '8db700020000', 'lea', 'esi, [edi + 0x200]'),
        ('0x6f2708b7', 'ff8008020000', 'inc', 'dword ptr [eax + 0x208]'),
        ('0x6f2708f3', '8db000020000', 'lea', 'esi, [eax + 0x200]'),
        ('0x6f270913', '8d9700020000', 'lea', 'edx, [edi + 0x200]'),
        ('0x6f27094f', '8b8f00020000', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f270960', '899700020000', 'mov', 'dword ptr [edi + 0x200], edx'),
        ('0x6f27099a', 'ff8708020000', 'inc', 'dword ptr [edi + 0x208]'),
        ('0x6f2709fe', '8db700020000', 'lea', 'esi, [edi + 0x200]'),
        ('0x6f270a3a', '8b8f00020000', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f270a4f', '89b700020000', 'mov', 'dword ptr [edi + 0x200], esi'),
        ('0x6f270a6a', 'ff8708020000', 'inc', 'dword ptr [edi + 0x208]'),
        ('0x6f270a90', '89b70c020000', 'mov', 'dword ptr [edi + 0x20c], esi'),
]

CALLERS = {
    'D2': [
        ('0x6f4782f5', 'E8', '0x6f4782c0', '0x6f478458'),
    ],
    'C1': [
        ('0x6f476423', 'E8', '0x6f4763f0', '0x6f476548'),
        ('0x6f480bed', 'E8', '0x6f480a00', '0x6f480c70'),
    ],
    'D1': [
        ('0x6f475f36', 'E8', '0x6f475eb0', '0x6f4763ec'),
        ('0x6f4782d4', 'E8', '0x6f4782c0', '0x6f478458'),
    ],
    'D8': [
        ('0x6f477c2c', 'E8', '0x6f477a50', '0x6f477e44'),
        ('0x6f47841e', 'E8', '0x6f4782c0', '0x6f478458'),
        ('0x6f479313', 'E8', '0x6f4791b0', '0x6f4793c5'),
        ('0x6f480b94', 'E8', '0x6f480a00', '0x6f480c70'),
        ('0x6f5e5995', 'E8', '0x6f5e5850', '0x6f5e59ac'),
        ('0x6f8a2437', 'E8', '0x6f8a2290', '0x6f8a252b'),
    ],
    'CONV': [
        ('0x6f1d1830', 'E8', '0x6f1d17d0', '0x6f1d1906'),
        ('0x6f35e340', 'E8', '0x6f35e330', '0x6f35e34e'),
        ('0x6f364fc6', 'E8', '0x6f364f80', '0x6f3654cc'),
        ('0x6f364fd8', 'E8', '0x6f364f80', '0x6f3654cc'),
        ('0x6f36ed1a', 'E8', '0x6f36ec40', '0x6f36f203'),
        ('0x6f370085', 'E8', '0x6f370030', '0x6f37015e'),
        ('0x6f37073e', 'E8', '0x6f3702a0', '0x6f3708c5'),
        ('0x6f3711f3', 'E8', '0x6f371180', '0x6f3712ef'),
        ('0x6f374eca', 'E8', '0x6f374e60', '0x6f3750f3'),
        ('0x6f3770ff', 'E8', '0x6f3770b0', '0x6f3773f7'),
        ('0x6f37766c', 'E8', '0x6f3775c0', '0x6f37795b'),
        ('0x6f3995fc', 'E8', '0x6f3995d0', '0x6f39961a'),
        ('0x6f3a5f03', 'E8', '0x6f3a5e40', '0x6f3a6297'),
        ('0x6f3a6341', 'E8', '0x6f3a62a0', '0x6f3a69f4'),
        ('0x6f3e10d8', 'E8', '0x6f3e1080', '0x6f3e1379'),
        ('0x6f3e51fc', 'E8', '0x6f3e5110', '0x6f3e5485'),
        ('0x6f3f9c41', 'E8', '0x6f3f9ba0', '0x6f3f9d01'),
        ('0x6f404650', 'E8', '0x6f4045a0', '0x6f40471e'),
        ('0x6f419b17', 'E8', '0x6f419a70', '0x6f419bc7'),
        ('0x6f419b4c', 'E8', '0x6f419a70', '0x6f419bc7'),
        ('0x6f47b3d7', 'E8', '0x6f47b330', '0x6f47b49a'),
        ('0x6f4afc81', 'E8', '0x6f4afc30', '0x6f4afcd6'),
        ('0x6f5dd0de', 'E8', '0x6f5dd080', '0x6f5dd222'),
        ('0x6f5e5aa9', 'E8', '0x6f5e59f0', '0x6f5e5cbf'),
    ],
    'K1': [
        ('0x6f47655c', 'E8', '0x6f476550', '0x6f476578'),
        ('0x6f4765c4', 'E8', '0x6f476580', '0x6f4765e2'),
    ],
    'H1B': [
        ('0x6f47d062', 'E8', '0x6f47cec0', '0x6f47d1b0'),
    ],
}

BIT29 = [
        ('0x6f02f93a', '0x6f02f680', 'SET-OR', 'or', 'dword ptr [eax], 0x20000000'),
        ('0x6f02fac6', '0x6f02f680', 'SET-OR', 'or', 'dword ptr [eax], 0x20000000'),
        ('0x6f04440c', '0x6f0443f0', 'SET-OR', 'or', 'dword ptr [esi + 0x4c], 0x20000000'),
        ('0x6f0445ac', '0x6f0445a0', 'SET-OR', 'or', 'dword ptr [ecx + 0x4c], 0x20000000'),
        ('0x6f08d849', '0x6f08d7e0', 'SET-OR', 'or', 'dword ptr [esi + 0x48], 0x20000000'),
        ('0x6f10c5d3', '0x6f10c5d0', 'SET-OR', 'or', 'dword ptr [ecx + 0x40], 0x20000000'),
        ('0x6f10cf28', '0x6f10ce30', 'SET-OR', 'or', 'dword ptr [eax + 0x40], 0x20000000'),
        ('0x6f1135c5', '0x6f113380', 'SET-OR', 'or', 'dword ptr [ebx + 0x88], 0x20000000'),
        ('0x6f119c5b', '0x6f119c30', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f18255c', '0x6f182300', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f20aecc', '0x6f20aeb0', 'GATE', 'test', 'dword ptr [edx + 0x5c], 0x20000000'),
        ('0x6f2148b4', '0x6f2148b0', 'PUSH-ARG', 'push', '0x20000000'),
        ('0x6f21cb13', '0x6f21cb10', 'GATE', 'test', 'dword ptr [ecx + 0x5c], 0x20000000'),
        ('0x6f22b50e', '0x6f22b500', 'PUSH-ARG', 'push', '0x20000000'),
        ('0x6f22b521', '0x6f22b500', 'PUSH-ARG', 'push', '0x20000000'),
        ('0x6f234745', '0x6f234710', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f3dee24', '0x6f3dee00', 'GATE', 'test', 'dword ptr [edi + 0x20], 0x20000000'),
        ('0x6f3def15', '0x6f3def00', 'GATE', 'test', 'dword ptr [edi + 0x20], 0x20000000'),
        ('0x6f3ed9df', '0x6f3ed9b0', 'GATE', 'test', 'dword ptr [eax + 0x5c], 0x20000000'),
        ('0x6f400503', '0x6f400500', 'GATE', 'test', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f414413', '0x6f414410', 'SET-OR', 'or', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f414c03', '0x6f414c00', 'SET-OR', 'or', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f46e750', '0x6f46e630', 'GATE', 'test', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f46fd95', '0x6f46fc90', 'GATE', 'test', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f47054a', '0x6f470430', 'GATE', 'test', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f470665', '0x6f470570', 'GATE', 'test', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f4714ec', '0x6f4713d0', 'GATE', 'test', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f47658d', '0x6f476580', 'GATE', 'test', 'dword ptr [ebx + 0x5c], 0x20000000'),
        ('0x6f47a1e1', '0x6f47a160', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f47beac', '0x6f47bea0', 'GATE', 'test', 'dword ptr [ecx + 0x5c], 0x20000000'),
        ('0x6f47bf16', '0x6f47bf10', 'GATE', 'test', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f47e4b3', '0x6f47e4b0', 'GATE', 'test', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f47e4bc', '0x6f47e4b0', 'SET-OR', 'or', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f47ffdb', '0x6f47ff50', 'SET-MOV', 'mov', 'ebx, 0x20000000'),
        ('0x6f48092f', '0x6f47ff50', 'SET-OR', 'or', 'edi, 0x20000000'),
        ('0x6f4809b8', '0x6f47ff50', 'SET-OR', 'or', 'ebx, 0x20000000'),
        ('0x6f4ecf01', '0x6f4ece60', 'GATE', 'test', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f4ffb98', '0x6f4ffb10', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f515349', '0x6f515320', 'SET-OR', 'or', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f53f8c3', '0x6f53f890', 'SET-OR', 'or', 'dword ptr [esi + 0x20], 0x20000000'),
        ('0x6f57d80f', '0x6f57d7d0', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f57d935', '0x6f57d920', 'GATE', 'test', 'dword ptr [eax + 0x5c], 0x20000000'),
        ('0x6f5e51d1', '0x6f5e51b0', 'GATE', 'test', 'dword ptr [eax + 0x5c], 0x20000000'),
        ('0x6f5e58bf', '0x6f5e5850', 'GATE', 'test', 'dword ptr [edi + 0x5c], 0x20000000'),
        ('0x6f5ea025', '0x6f5e9fd0', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f5ea12b', '0x6f5ea100', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f5ea400', '0x6f5ea3f0', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f5ef3c8', '0x6f5ef370', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f5ef8be', '0x6f5ef870', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f5f0ecf', '0x6f5f0ea0', 'GATE', 'test', 'dword ptr [edi + 0x5c], 0x20000000'),
        ('0x6f5f1534', '0x6f5f1510', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f5f3162', '0x6f5f3110', 'GATE', 'test', 'dword ptr [edi + 0x5c], 0x20000000'),
        ('0x6f604269', '0x6f604260', 'GATE', 'test', 'dword ptr [esi + 0x1b0], 0x20000000'),
        ('0x6f6210a6', '0x6f6210a0', 'SET-OR', 'or', 'dword ptr [ecx + 0x1b0], 0x20000000'),
        ('0x6f62cc16', '0x6f62cc10', 'SET-OR', 'or', 'dword ptr [ecx + 0x1b0], 0x20000000'),
        ('0x6f636a33', '0x6f636960', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f650199', '0x6f650050', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f650473', '0x6f650260', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f650978', '0x6f650260', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f6509c7', '0x6f650260', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f6536c2', '0x6f653220', 'SET-OR', 'or', 'dword ptr [ebx + 0x5c], 0x20000000'),
        ('0x6f661367', '0x6f661060', 'SET-OR', 'or', 'dword ptr [esi + 0x10], 0x20000000'),
        ('0x6f66144a', '0x6f661060', 'GATE', 'test', 'dword ptr [esi + 0x10], 0x20000000'),
        ('0x6f6618a1', '0x6f661060', 'GATE', 'test', 'dword ptr [esi + 0x10], 0x20000000'),
        ('0x6f66c9a8', '0x6f66c930', 'SET-OR', 'or', 'dword ptr [ebx + 0x5c], 0x20000000'),
        ('0x6f672c31', '0x6f672c20', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f67afe3', '0x6f67afe0', 'SET-OR', 'or', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f67b1c3', '0x6f67b1c0', 'SET-OR', 'or', 'dword ptr [ecx + 0x5c], 0x20000000'),
        ('0x6f67dba3', '0x6f67dba0', 'SET-OR', 'or', 'dword ptr [ecx + 0x20], 0x20000000'),
        ('0x6f680239', '0x6f680220', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f68ab67', '0x6f68aa30', 'CLEAR', 'and', 'ebx, 0x20000000'),
        ('0x6f6912a5', '0x6f691240', 'SET-MOV', 'mov', 'eax, 0x20000000'),
        ('0x6f69b504', '0x6f69b4d0', 'GATE', 'test', 'dword ptr [edi + 0x5c], 0x20000000'),
        ('0x6f69cfec', '0x6f69ce50', 'GATE', 'test', 'dword ptr [ebx + 0x5c], 0x20000000'),
        ('0x6f69d24f', '0x6f69d0c0', 'GATE', 'test', 'dword ptr [ebx + 0x5c], 0x20000000'),
        ('0x6f69dfa3', '0x6f69deb0', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f69e17e', '0x6f69e060', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f69e83e', '0x6f69e770', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f6afa1e', '0x6f6af9f0', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f6afae0', '0x6f6af9f0', 'SET-OR', 'or', 'dword ptr [edi + 0x20], 0x20000000'),
        ('0x6f6afb8e', '0x6f6afb60', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f6afc39', '0x6f6afb60', 'SET-OR', 'or', 'dword ptr [edi + 0x20], 0x20000000'),
        ('0x6f6afcde', '0x6f6afcb0', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f6afd89', '0x6f6afcb0', 'SET-OR', 'or', 'dword ptr [edi + 0x20], 0x20000000'),
        ('0x6f6b1551', '0x6f6b1500', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f6b5056', '0x6f6b4de0', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f7ae29f', '0x6f7ae230', 'SET-OR', 'or', 'eax, 0x20000000'),
        ('0x6f81643a', '0x6f8163f0', 'GATE', 'test', 'edx, 0x20000000'),
        ('0x6f81ddb6', '0x6f81dd60', 'GATE', 'cmp', 'eax, 0x20000000'),
        ('0x6f831ac0', '0x6f8319f0', 'PUSH-ARG', 'push', '0x20000000'),
        ('0x6f831c26', '0x6f831b40', 'PUSH-ARG', 'push', '0x20000000'),
        ('0x6f8513ff', '0x6f851290', 'SET-OR', 'or', 'dword ptr [ebx + 0x10], 0x20000000'),
        ('0x6f851577', '0x6f851500', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f8517c4', '0x6f851790', 'GATE', 'test', 'eax, 0x20000000'),
        ('0x6f88ffd7', '0x6f88ff40', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f890f02', '0x6f890e80', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f8986d0', '0x6f898560', 'GATE', 'test', 'dword ptr [ebx + 0x5c], 0x20000000'),
        ('0x6f8a4ba5', '0x6f8a4b00', 'GATE', 'test', 'dword ptr [eax + 0x5c], 0x20000000'),
        ('0x6f8a89d3', '0x6f8a8910', 'GATE', 'test', 'dword ptr [edi + 0x5c], 0x20000000'),
        ('0x6f8ab9c3', '0x6f8aad10', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
        ('0x6f8ad79a', '0x6f8ad6e0', 'GATE', 'test', 'dword ptr [esi + 0x5c], 0x20000000'),
]

DISP200 = [
        ('0x6f05c75e', '0x6f05c620', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f087f02', '0x6f087ee0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f093e14', '0x6f093ca0', 'R', 'push', 'dword ptr [edi + 0x200]'),
        ('0x6f093f2c', '0x6f093ef0', 'RMW', 'movss', 'xmm0, dword ptr [esi + 0x200]'),
        ('0x6f094055', '0x6f094010', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f0945f0', '0x6f0945a0', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f094ef2', '0x6f094ef0', 'R', 'mov', 'eax, dword ptr [ecx + 0x200]'),
        ('0x6f09528c', '0x6f095280', 'RMW', 'movss', 'dword ptr [ecx + 0x200], xmm0'),
        ('0x6f0952ac', '0x6f0952a0', 'RMW', 'movss', 'dword ptr [ecx + 0x200], xmm0'),
        ('0x6f0a90bc', '0x6f0a9000', 'W', 'mov', 'dword ptr [esi + 0x200], 0xff000000'),
        ('0x6f0a93a0', '0x6f0a9390', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f0aa497', '0x6f0aa2d0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f0ab774', '0x6f0ab630', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f0ab77f', '0x6f0ab630', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0ab78c', '0x6f0ab630', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0ab799', '0x6f0ab630', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0ab7a9', '0x6f0ab630', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0ab7bc', '0x6f0ab630', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0ab894', '0x6f0ab880', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0ab987', '0x6f0ab930', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0abba1', '0x6f0abb70', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f0abbd9', '0x6f0abbc0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f0abc25', '0x6f0abbc0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f0abc5c', '0x6f0abbc0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f0abcc5', '0x6f0abcc0', 'R', 'mov', 'ecx, dword ptr [ecx + 0x200]'),
        ('0x6f0ace84', '0x6f0acdf0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f0ad826', '0x6f0ad810', 'R', 'fld', 'dword ptr [esi + 0x200]'),
        ('0x6f0adbc8', '0x6f0adbb0', 'RMW', 'movss', 'xmm0, dword ptr [edi + 0x200]'),
        ('0x6f0adc06', '0x6f0adbb0', 'RMW', 'movss', 'xmm0, dword ptr [edi + 0x200]'),
        ('0x6f0adc36', '0x6f0adbb0', 'RMW', 'movss', 'xmm0, dword ptr [edi + 0x200]'),
        ('0x6f0adc79', '0x6f0adbb0', 'RMW', 'movss', 'xmm0, dword ptr [edi + 0x200]'),
        ('0x6f0ae309', '0x6f0ae290', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f0afae1', '0x6f0afac0', 'W', 'mov', 'dword ptr [edi + 0x200], 0'),
        ('0x6f0b10c8', '0x6f0b0fc0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f0b10e5', '0x6f0b0fc0', 'W', 'mov', 'dword ptr [esi + 0x200], 1'),
        ('0x6f0b2e2c', '0x6f0b2dc0', 'W', 'mov', 'dword ptr [esi + 0x200], 0x3ba3d70a'),
        ('0x6f0b3475', '0x6f0b3430', 'RMW', 'movss', 'xmm0, dword ptr [esi + 0x200]'),
        ('0x6f0b34f1', '0x6f0b3430', 'RMW', 'movss', 'xmm1, dword ptr [esi + 0x200]'),
        ('0x6f0b3566', '0x6f0b3430', 'RMW', 'movss', 'xmm1, dword ptr [esi + 0x200]'),
        ('0x6f0b35f1', '0x6f0b3430', 'RMW', 'movss', 'xmm1, dword ptr [esi + 0x200]'),
        ('0x6f0b365b', '0x6f0b3430', 'RMW', 'movss', 'xmm1, dword ptr [esi + 0x200]'),
        ('0x6f0b43e7', '0x6f0b4350', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f0b5777', '0x6f0b56e0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f0b5df4', '0x6f0b5c90', 'R', 'mov', 'edi, dword ptr [esi + 0x200]'),
        ('0x6f0b6199', '0x6f0b6180', 'R', 'mov', 'ebx, dword ptr [edi + 0x200]'),
        ('0x6f0b63b2', '0x6f0b63b0', 'R', 'mov', 'eax, dword ptr [ecx + 0x200]'),
        ('0x6f0b63f2', '0x6f0b63b0', 'R', 'mov', 'eax, dword ptr [ecx + 0x200]'),
        ('0x6f0e41b8', '0x6f0e3ee0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f13f3e2', '0x6f13f3e0', 'W', 'mov', 'dword ptr [ecx + 0x200], 0'),
        ('0x6f141388', '0x6f141380', 'W', 'mov', 'dword ptr [ecx + 0x200], eax'),
        ('0x6f141708', '0x6f141700', 'RMW', 'sub', 'eax, dword ptr [ecx + 0x200]'),
        ('0x6f1419b2', '0x6f1419b0', 'R', 'mov', 'edx, dword ptr [ecx + 0x200]'),
        ('0x6f1419c1', '0x6f1419b0', 'W', 'mov', 'dword ptr [ecx + 0x200], edx'),
        ('0x6f20aed4', '0x6f20aeb0', 'CMP', 'cmp', 'dword ptr [edx + 0x200], 0'),
        ('0x6f21cb1b', '0x6f21cb10', 'CMP', 'cmp', 'dword ptr [ecx + 0x200], 0'),
        ('0x6f22d6a4', '0x6f22d6a0', 'CMP', 'cmp', 'dword ptr [ecx + 0x200], eax'),
        ('0x6f23474d', '0x6f234710', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f26eed3', '0x6f26ed70', 'R', 'lea', 'eax, [esi + 0x200]'),
        ('0x6f270651', '0x6f270630', 'R', 'lea', 'esi, [edi + 0x200]'),
        ('0x6f2708f5', '0x6f270630', 'R', 'lea', 'esi, [eax + 0x200]'),
        ('0x6f270915', '0x6f270630', 'R', 'lea', 'edx, [edi + 0x200]'),
        ('0x6f270951', '0x6f270630', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f270962', '0x6f270630', 'W', 'mov', 'dword ptr [edi + 0x200], edx'),
        ('0x6f270a00', '0x6f270630', 'R', 'lea', 'esi, [edi + 0x200]'),
        ('0x6f270a3c', '0x6f270630', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f270a51', '0x6f270630', 'W', 'mov', 'dword ptr [edi + 0x200], esi'),
        ('0x6f272583', '0x6f272570', 'R', 'lea', 'edi, [ecx + 0x200]'),
        ('0x6f2727b9', '0x6f2727a0', 'R', 'lea', 'edi, [ecx + 0x200]'),
        ('0x6f274b10', '0x6f274ae0', 'R', 'lea', 'eax, [esi + 0x200]'),
        ('0x6f2750f2', '0x6f274fb0', 'R', 'lea', 'eax, [ebx + 0x200]'),
        ('0x6f2751f1', '0x6f2751c0', 'R', 'lea', 'edx, [esi + 0x200]'),
        ('0x6f27579a', '0x6f275770', 'R', 'lea', 'eax, [ebx + 0x200]'),
        ('0x6f27595b', '0x6f275930', 'R', 'lea', 'eax, [ebx + 0x200]'),
        ('0x6f275a7d', '0x6f275a50', 'R', 'lea', 'ebx, [ecx + 0x200]'),
        ('0x6f275bc8', '0x6f275b80', 'R', 'lea', 'eax, [edi + 0x200]'),
        ('0x6f287e71', '0x6f287de0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28834a', '0x6f2882c0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f288636', '0x6f288600', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f288b75', '0x6f288a90', 'W', 'mov', 'dword ptr [esi + 0x200], 0x3c570a3d'),
        ('0x6f288d46', '0x6f288d10', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28be0a', '0x6f28be00', 'R', 'lea', 'ecx, [ebx + 0x200]'),
        ('0x6f28cf96', '0x6f28cf90', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f28cfa3', '0x6f28cf90', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f28d812', '0x6f28d7a0', 'W', 'mov', 'dword ptr [esi + 0x200], edi'),
        ('0x6f28de9c', '0x6f28de20', 'R', 'addss', 'xmm0, dword ptr [esi + 0x200]'),
        ('0x6f28debf', '0x6f28de20', 'RMW', 'movss', 'xmm0, dword ptr [esi + 0x200]'),
        ('0x6f28df9e', '0x6f28df10', 'R', 'addss', 'xmm0, dword ptr [edi + 0x200]'),
        ('0x6f28dfbb', '0x6f28df10', 'RMW', 'movss', 'xmm0, dword ptr [edi + 0x200]'),
        ('0x6f28e00f', '0x6f28df10', 'R', 'addss', 'xmm1, dword ptr [edi + 0x200]'),
        ('0x6f28e226', '0x6f28df10', 'R', 'addss', 'xmm1, dword ptr [edi + 0x200]'),
        ('0x6f28e350', '0x6f28e290', 'RMW', 'movss', 'xmm1, dword ptr [edi + 0x200]'),
        ('0x6f28ed1f', '0x6f28ec60', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28ee1f', '0x6f28ed60', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28f025', '0x6f28ef70', 'W', 'mov', 'dword ptr [esi + 0x200], 0x3bcccccd'),
        ('0x6f28f12f', '0x6f28f070', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28f1df', '0x6f28f170', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f28f292', '0x6f28f170', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28fadf', '0x6f28fa20', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f28fbdf', '0x6f28fb20', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f290346', '0x6f2902c0', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f29040b', '0x6f2902c0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29107c', '0x6f290fb0', 'W', 'mov', 'dword ptr [esi + 0x200], 0x3c03126f'),
        ('0x6f291f25', '0x6f291f20', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f2926f9', '0x6f292420', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f292719', '0x6f292420', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292732', '0x6f292420', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292755', '0x6f292420', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292797', '0x6f292420', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292ce5', '0x6f292970', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f292d1e', '0x6f292970', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292d37', '0x6f292970', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292d5a', '0x6f292970', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292d70', '0x6f292970', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f292e8c', '0x6f292970', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2935ff', '0x6f293200', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f293657', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f293663', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29367c', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2936a3', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2936ae', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2936bb', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2936c8', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2936d5', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2937ef', '0x6f293200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f293b3e', '0x6f293890', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f293b76', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f293bb3', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f293bda', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f293be5', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f293bf2', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f293c02', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f293c41', '0x6f293890', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f294461', '0x6f294260', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f2944c7', '0x6f294260', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2944d3', '0x6f294260', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2944e9', '0x6f294260', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f294513', '0x6f294260', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29451e', '0x6f294260', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2948ea', '0x6f294610', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f29490a', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f294923', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29493b', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29494b', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29495b', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29496b', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f294978', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f294988', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f294996', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2949b9', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2949dc', '0x6f294610', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f295075', '0x6f295030', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f297137', '0x6f297120', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29738a', '0x6f297380', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f298489', '0x6f298460', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29849f', '0x6f298460', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f298d75', '0x6f298d40', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29b275', '0x6f29b260', 'R', 'mov', 'edx, dword ptr [esi + 0x200]'),
        ('0x6f29c7ec', '0x6f29c7e0', 'RMW', 'movss', 'dword ptr [ecx + 0x200], xmm0'),
        ('0x6f29cc98', '0x6f29cc90', 'W', 'mov', 'dword ptr [ecx + 0x200], eax'),
        ('0x6f29d2cf', '0x6f29d2a0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29d2ed', '0x6f29d2a0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29d334', '0x6f29d2a0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29eb40', '0x6f29eac0', 'R', 'addss', 'xmm3, dword ptr [ebx + 0x200]'),
        ('0x6f29f5d5', '0x6f29f5d0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f29f5e3', '0x6f29f5d0', 'W', 'mov', 'dword ptr [esi + 0x200], 1'),
        ('0x6f29f645', '0x6f29f640', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f29f672', '0x6f29f640', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f29fd40', '0x6f29fca0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29fec9', '0x6f29fde0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29fee9', '0x6f29fde0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f29fef9', '0x6f29fde0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2a05de', '0x6f2a01c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0911', '0x6f2a0790', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2a091d', '0x6f2a0790', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2a092d', '0x6f2a0790', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2a0a09', '0x6f2a09c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0a3d', '0x6f2a09c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0b2a', '0x6f2a09c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0b3f', '0x6f2a09c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0b68', '0x6f2a09c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0b7a', '0x6f2a09c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0d2c', '0x6f2a0c30', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a0d48', '0x6f2a0c30', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f2a10f6', '0x6f2a1020', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a110c', '0x6f2a1020', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a1117', '0x6f2a1020', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a13ae', '0x6f2a11b0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2a5fef', '0x6f2a5f30', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2a6394', '0x6f2a62e0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2a663c', '0x6f2a65a0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2a707d', '0x6f2a6fd0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2a7573', '0x6f2a74f0', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f2a854d', '0x6f2a8440', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2a88f7', '0x6f2a8440', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2aa8be', '0x6f2aa7f0', 'R', 'lea', 'esi, [edi + 0x200]'),
        ('0x6f2aafcb', '0x6f2aaf90', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2ab387', '0x6f2ab2e0', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f2abd60', '0x6f2abc80', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2b0add', '0x6f2b0aa0', 'R', 'lea', 'ebx, [eax + 0x200]'),
        ('0x6f2b1602', '0x6f2b1600', 'R', 'mov', 'ecx, dword ptr [ecx + 0x200]'),
        ('0x6f2b4c11', '0x6f2b4b50', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f2b4e40', '0x6f2b4d50', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2b750c', '0x6f2b7410', 'W', 'mov', 'dword ptr [edi + 0x200], 0x3ccccccd'),
        ('0x6f2b8fe5', '0x6f2b8da0', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f2b9025', '0x6f2b8da0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2b9093', '0x6f2b8da0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2b90a7', '0x6f2b8da0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2b9e7f', '0x6f2b9d60', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f2b9fad', '0x6f2b9d60', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2b9fbf', '0x6f2b9d60', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2ba023', '0x6f2b9d60', 'R', 'push', 'dword ptr [esi + 0x200]'),
        ('0x6f2baabc', '0x6f2baa70', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f2bac44', '0x6f2baa70', 'R', 'push', 'dword ptr [edi + 0x200]'),
        ('0x6f2bb2bd', '0x6f2baa70', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2bb331', '0x6f2baa70', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2bce19', '0x6f2bcd60', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f2bce52', '0x6f2bcd60', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2bce77', '0x6f2bcd60', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2bce87', '0x6f2bcd60', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2bce97', '0x6f2bcd60', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2bdd0f', '0x6f2bda90', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f2bdd2d', '0x6f2bda90', 'R', 'push', 'dword ptr [esi + 0x200]'),
        ('0x6f2c2565', '0x6f2c2560', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2c8256', '0x6f2c8220', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2ccb9b', '0x6f2cc9f0', 'W', 'mov', 'dword ptr [edi + 0x200], 0'),
        ('0x6f2d1b98', '0x6f2d1b70', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2d443e', '0x6f2d43e0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2d44c7', '0x6f2d43e0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2d6eef', '0x6f2d6e60', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f2d6f71', '0x6f2d6f50', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2d6f85', '0x6f2d6f50', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2d74d2', '0x6f2d74b0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2d9578', '0x6f2d9550', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2dad20', '0x6f2dad10', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f2dc411', '0x6f2dc3e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2dc526', '0x6f2dc3e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2dd443', '0x6f2dd3d0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2df126', '0x6f2df100', 'R', 'mov', 'eax, dword ptr [ecx + 0x200]'),
        ('0x6f2df158', '0x6f2df140', 'R', 'mov', 'edx, dword ptr [edi + 0x200]'),
        ('0x6f2e10ed', '0x6f2e0a00', 'R', 'addss', 'xmm1, dword ptr [ebx + 0x200]'),
        ('0x6f2e4f19', '0x6f2e4de0', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f2e6216', '0x6f2e6200', 'R', 'push', 'dword ptr [esi + 0x200]'),
        ('0x6f2e622d', '0x6f2e6200', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2e7b40', '0x6f2e7b20', 'R', 'mov', 'ecx, dword ptr [ebx + 0x200]'),
        ('0x6f2e7cab', '0x6f2e7b70', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f2e7cc5', '0x6f2e7b70', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f2ea67c', '0x6f2ea290', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f2ebcd5', '0x6f2ebcd0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2ebcf5', '0x6f2ebcd0', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f2ebd20', '0x6f2ebcd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2ebd30', '0x6f2ebcd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2ebd40', '0x6f2ebcd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2ebd4e', '0x6f2ebcd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f2edb58', '0x6f2edb40', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2edbf2', '0x6f2edb40', 'W', 'mov', 'dword ptr [esi + 0x200], 1'),
        ('0x6f2ee4d8', '0x6f2ee4c0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2ee51b', '0x6f2ee4c0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f2efb49', '0x6f2efb20', 'R', 'mov', 'ecx, dword ptr [ebx + 0x200]'),
        ('0x6f380458', '0x6f380310', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f380685', '0x6f3804f0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f38208e', '0x6f382030', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f38231a', '0x6f382140', 'W', 'mov', 'dword ptr [edi + 0x200], 0'),
        ('0x6f38361e', '0x6f3835c0', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f383aac', '0x6f383a80', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f386c4c', '0x6f386b50', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f386fb9', '0x6f386e60', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f387cc5', '0x6f387c80', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f388264', '0x6f388210', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f38edef', '0x6f38ed40', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f38ee0c', '0x6f38ed40', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3924a5', '0x6f3924a0', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f39418b', '0x6f3940e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f3941a0', '0x6f3940e0', 'W', 'mov', 'dword ptr [edi + 0x200], esi'),
        ('0x6f3941fa', '0x6f3940e0', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f39429e', '0x6f3940e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f3942b7', '0x6f3940e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f394cbb', '0x6f394700', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f394d88', '0x6f394700', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f394e99', '0x6f394700', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f394ea9', '0x6f394700', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f394ebf', '0x6f394700', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f39535b', '0x6f394700', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f39755e', '0x6f397520', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f3975b6', '0x6f397520', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f3975fa', '0x6f397520', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f39760c', '0x6f397520', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f397633', '0x6f397520', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f39b1fa', '0x6f39a680', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f39caea', '0x6f39ca70', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f39cb02', '0x6f39ca70', 'W', 'mov', 'dword ptr [edi + 0x200], esi'),
        ('0x6f39cb2d', '0x6f39ca70', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f39cb46', '0x6f39ca70', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f39cb5f', '0x6f39ca70', 'R', 'mov', 'esi, dword ptr [edi + 0x200]'),
        ('0x6f39cba9', '0x6f39ca70', 'R', 'push', 'dword ptr [edi + 0x200]'),
        ('0x6f39cc88', '0x6f39ca70', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f39e080', '0x6f39df90', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f3a2bf4', '0x6f3a2bb0', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f3a7649', '0x6f3a75d0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f3ae48f', '0x6f3ae350', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f3afd89', '0x6f3afd10', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f3b1f34', '0x6f3b1ea0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3b20f4', '0x6f3b1ea0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3b523e', '0x6f3b5200', 'R', 'addss', 'xmm0, dword ptr [ecx + 0x200]'),
        ('0x6f3b970c', '0x6f3b96e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f3b9720', '0x6f3b96e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f3b973e', '0x6f3b96e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'),
        ('0x6f3b977d', '0x6f3b96e0', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f3b98a5', '0x6f3b96e0', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f3b9c66', '0x6f3b9bd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3b9c75', '0x6f3b9bd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3b9c92', '0x6f3b9bd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3b9cc4', '0x6f3b9bd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3b9cdf', '0x6f3b9bd0', 'R', 'mov', 'ecx, dword ptr [esi + 0x200]'),
        ('0x6f3bf7b4', '0x6f3bf760', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f3c00e8', '0x6f3c0050', 'R', 'fadd', 'dword ptr [ecx + 0x200]'),
        ('0x6f3cb965', '0x6f3cb8a0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f3ed9e7', '0x6f3ed9b0', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'),
        ('0x6f474cbf', '0x6f4747f0', 'W', 'mov', 'dword ptr [esi + 0x200], 0x6f95254c'),
        ('0x6f4755bd', '0x6f475530', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f475dfc', '0x6f475df0', 'R', 'lea', 'ecx, [ebx + 0x200]'),
        ('0x6f476595', '0x6f476580', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'),
        ('0x6f4789b3', '0x6f4787c0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f4789bd', '0x6f4787c0', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f478a10', '0x6f4787c0', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f47a1e9', '0x6f47a160', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f47beb4', '0x6f47bea0', 'CMP', 'cmp', 'dword ptr [ecx + 0x200], 0'),
        ('0x6f47c349', '0x6f47c130', 'R', 'mov', 'eax, dword ptr [ebx + 0x200]'),
        ('0x6f47c34f', '0x6f47c130', 'R', 'lea', 'ecx, [ebx + 0x200]'),
        ('0x6f47e901', '0x6f47e630', 'R', 'mov', 'eax, dword ptr [ebx + 0x200]'),
        ('0x6f47e907', '0x6f47e630', 'R', 'lea', 'ecx, [ebx + 0x200]'),
        ('0x6f47f9ea', '0x6f47f920', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f47fec5', '0x6f47fe80', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f47fecb', '0x6f47fe80', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f47ffe8', '0x6f47ff50', 'CMP', 'cmp', 'dword ptr [esi + 0x200], edi'),
        ('0x6f480001', '0x6f47ff50', 'CMP', 'cmp', 'dword ptr [eax + 0x200], edi'),
        ('0x6f480fcc', '0x6f480f80', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f480fd2', '0x6f480f80', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f4a0502', '0x6f4a04d0', 'R', 'call', 'dword ptr [eax + 0x200]'),
        ('0x6f4ffba0', '0x6f4ffb10', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f528cf1', '0x6f528cb0', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f57d817', '0x6f57d7d0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f57d93d', '0x6f57d920', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'),
        ('0x6f57f21a', '0x6f57f0d0', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f5821e2', '0x6f582020', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f5e51d9', '0x6f5e51b0', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'),
        ('0x6f5e58c7', '0x6f5e5850', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f5ea02d', '0x6f5e9fd0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f5ea133', '0x6f5ea100', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f5ea408', '0x6f5ea3f0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f5ef3d0', '0x6f5ef370', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f5ef8c6', '0x6f5ef870', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f5f0ed7', '0x6f5f0ea0', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f5f153c', '0x6f5f1510', 'CMP', 'cmp', 'dword ptr [esi + 0x200], eax'),
        ('0x6f5f316e', '0x6f5f3110', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f636a3b', '0x6f636960', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6439c2', '0x6f643580', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f644d44', '0x6f644ce0', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6501a4', '0x6f650050', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f65047b', '0x6f650260', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f650980', '0x6f650260', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6509d3', '0x6f650260', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6551b0', '0x6f654ff0', 'R', 'lea', 'ecx, [edi + 0x200]'),
        ('0x6f66798a', '0x6f667920', 'R', 'mov', 'eax, dword ptr [ecx + 0x200]'),
        ('0x6f66a088', '0x6f66a080', 'R', 'mov', 'edx, dword ptr [edi + 0x200]'),
        ('0x6f66a091', '0x6f66a080', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f66fa1d', '0x6f66f310', 'W', 'mov', 'dword ptr [ebx + 0x200], eax'),
        ('0x6f672c39', '0x6f672c20', 'CMP', 'cmp', 'dword ptr [esi + 0x200], eax'),
        ('0x6f6730e5', '0x6f6730e0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f67917b', '0x6f678d60', 'R', 'push', 'dword ptr [ebx + 0x200]'),
        ('0x6f67afa4', '0x6f67af50', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f67f108', '0x6f67f100', 'RMW', 'dec', 'dword ptr [edi + 0x200]'),
        ('0x6f67f80c', '0x6f67f7e0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f68025d', '0x6f680220', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f682fa1', '0x6f682b00', 'W', 'mov', 'dword ptr [ecx + 0x200], 0'),
        ('0x6f684431', '0x6f682b00', 'W', 'mov', 'dword ptr [ecx + 0x200], 0'),
        ('0x6f686674', '0x6f686430', 'R', 'lea', 'eax, [edi + 0x200]'),
        ('0x6f69345d', '0x6f693130', 'R', 'lea', 'eax, [esi + 0x200]'),
        ('0x6f698135', '0x6f698130', 'R', 'lea', 'eax, [ecx + 0x200]'),
        ('0x6f69b50c', '0x6f69b4d0', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f69cff4', '0x6f69ce50', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'),
        ('0x6f69d257', '0x6f69d0c0', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'),
        ('0x6f69dfab', '0x6f69deb0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f69e186', '0x6f69e060', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f69e846', '0x6f69e770', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6b5062', '0x6f6b4de0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6bf95c', '0x6f6bf8f0', 'W', 'mov', 'dword ptr [edi + 0x200], 0'),
        ('0x6f6bfa48', '0x6f6bf8f0', 'R', 'lea', 'eax, [edi + 0x200]'),
        ('0x6f6c2c9b', '0x6f6c2c40', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f6d173d', '0x6f6d1720', 'R', 'mov', 'eax, dword ptr [ebx + 0x200]'),
        ('0x6f70c185', '0x6f70be00', 'W', 'mov', 'dword ptr [ebx + 0x200], 0'),
        ('0x6f7242a9', '0x6f7240e0', 'R', 'mov', 'ecx, dword ptr [edx + 0x200]'),
        ('0x6f73b05f', '0x6f73aff0', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f7446ee', '0x6f744680', 'W', 'mov', 'dword ptr [edi + 0x200], 0x3f800000'),
        ('0x6f744791', '0x6f744680', 'W', 'mov', 'dword ptr [edi + 0x200], 0x3f800000'),
        ('0x6f745854', '0x6f745840', 'R', 'lea', 'eax, [esi + 0x200]'),
        ('0x6f74770c', '0x6f7476c0', 'R', 'lea', 'esi, [edi + 0x200]'),
        ('0x6f77580d', '0x6f7756f0', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'),
        ('0x6f7d501c', '0x6f7d5010', 'W', 'mov', 'dword ptr [ecx + 0x200], 0x6f7d5500'),
        ('0x6f7d5e1c', '0x6f7d5d50', 'R', 'mov', 'eax, dword ptr [ebx + 0x200]'),
        ('0x6f7d6dd0', '0x6f7d6b70', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f7fd8f0', '0x6f7fd540', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f80c57a', '0x6f80c4d0', 'W', 'mov', 'dword ptr [edx + 0x200], 2'),
        ('0x6f80c668', '0x6f80c5c0', 'W', 'mov', 'dword ptr [edx + 0x200], 2'),
        ('0x6f80c750', None, 'UNRESOLVED', '-', '-'),
        ('0x6f80c83c', '0x6f80c790', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80c936', '0x6f80c880', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80ca1c', '0x6f80c970', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80cb12', '0x6f80ca60', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80cbfb', '0x6f80cb50', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80ccea', '0x6f80cc40', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80cdd6', '0x6f80cd30', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80cebb', '0x6f80ce10', 'W', 'mov', 'dword ptr [edx + 0x200], 4'),
        ('0x6f80cfa9', '0x6f80cf00', 'W', 'mov', 'dword ptr [edx + 0x200], 4'),
        ('0x6f80d09a', '0x6f80cff0', 'W', 'mov', 'dword ptr [edx + 0x200], 2'),
        ('0x6f80d188', '0x6f80d0e0', 'W', 'mov', 'dword ptr [edx + 0x200], 2'),
        ('0x6f80d270', None, 'UNRESOLVED', '-', '-'),
        ('0x6f80d35c', '0x6f80d2b0', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d456', '0x6f80d3a0', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d53c', '0x6f80d490', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d632', '0x6f80d580', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d71b', '0x6f80d670', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d80a', '0x6f80d760', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d8f6', '0x6f80d850', 'W', 'mov', 'dword ptr [edx + 0x200], 1'),
        ('0x6f80d9cf', '0x6f80d930', 'W', 'mov', 'dword ptr [edx + 0x200], 6'),
        ('0x6f80dacb', '0x6f80da20', 'W', 'mov', 'dword ptr [edx + 0x200], 6'),
        ('0x6f80dbac', '0x6f80db10', 'W', 'mov', 'dword ptr [edx + 0x200], 3'),
        ('0x6f80dca9', '0x6f80dc00', 'W', 'mov', 'dword ptr [edx + 0x200], 3'),
        ('0x6f80dd9b', '0x6f80dcf0', 'W', 'mov', 'dword ptr [edx + 0x200], 8'),
        ('0x6f80de89', '0x6f80dde0', 'W', 'mov', 'dword ptr [edx + 0x200], 8'),
        ('0x6f80df7b', '0x6f80ded0', 'W', 'mov', 'dword ptr [edx + 0x200], 4'),
        ('0x6f80e069', '0x6f80dfc0', 'W', 'mov', 'dword ptr [edx + 0x200], 4'),
        ('0x6f80fdcc', '0x6f80fd10', 'R', 'mov', 'ecx, dword ptr [eax + 0x200]'),
        ('0x6f821852', '0x6f821410', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'),
        ('0x6f821858', '0x6f821410', 'W', 'mov', 'dword ptr [ebx + 0x200], eax'),
        ('0x6f83529d', '0x6f834f20', 'W', 'mov', 'dword ptr [esi + 0x200], 0'),
        ('0x6f83596c', '0x6f8358e0', 'W', 'mov', 'dword ptr [eax + 0x200], 1'),
        ('0x6f83618c', '0x6f835e90', 'R', 'push', 'dword ptr [edi + 0x200]'),
        ('0x6f8363d2', '0x6f836320', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f836b11', '0x6f836840', 'W', 'mov', 'dword ptr [edi + 0x200], eax'),
        ('0x6f85c31d', '0x6f85c2d0', 'R', 'lea', 'ecx, [esi + 0x200]'),
        ('0x6f85c65f', '0x6f85c620', 'W', 'mov', 'dword ptr [esi + 0x200], eax'),
        ('0x6f88ffdf', '0x6f88ff40', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f890f0a', '0x6f890e80', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f8986d8', '0x6f898560', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'),
        ('0x6f8a4bb1', '0x6f8a4b00', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'),
        ('0x6f8a89db', '0x6f8a8910', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'),
        ('0x6f8ab9cb', '0x6f8aad10', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
        ('0x6f8ad7a2', '0x6f8ad6e0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'),
]

SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
KNOWN = {'0x6f0310b0': '0x6f0310cc', '0x6f03ee40': '0x6f03eebc', '0x6f045f20': '0x6f045f75', '0x6f046390': '0x6f046407', '0x6f0527e0': '0x6f0528ab', '0x6f052f30': '0x6f052f79', '0x6f1d5720': '0x6f1d57b6', '0x6f21cb10': '0x6f21cb2b', '0x6f34d500': '0x6f34d850', '0x6f34d850': '0x6f34d867', '0x6f41e160': '0x6f41e168', '0x6f46f440': '0x6f46f56c', '0x6f475eb0': '0x6f4763ec', '0x6f4763f0': '0x6f476548', '0x6f4768c0': '0x6f476aad', '0x6f476cc0': '0x6f476f7b', '0x6f477a50': '0x6f477e44', '0x6f4782c0': '0x6f478458', '0x6f4799e0': '0x6f479a45', '0x6f479a60': '0x6f479aed', '0x6f479c00': '0x6f479c4d', '0x6f47b330': '0x6f47b49a', '0x6f47bf10': '0x6f47bf5a', '0x6f47f380': '0x6f47f805', '0x6f47faf0': '0x6f47fb2f', '0x6f47fb50': '0x6f47fd7b', '0x6f47ff50': '0x6f4809fb', '0x6f480a00': '0x6f480c70', '0x6f480c70': '0x6f480ddc', '0x6f4f7b30': '0x6f4f7b36', '0x6f597800': '0x6f597896', '0x6f5a41e0': '0x6f5a4239', '0x6f5dd920': '0x6f5dd9f0', '0x6f5dd9f0': '0x6f5dda68', '0x6f5dda70': '0x6f5ddd36', '0x6f5e94a0': '0x6f5e9550', '0x6f5e9550': '0x6f5e956b', '0x6f656a50': '0x6f656a71', '0x6f660a00': '0x6f660a27', '0x6f667100': '0x6f66717e', '0x6f672d60': '0x6f672fe8', '0x6f673b30': '0x6f673c24', '0x6f676ef0': '0x6f676ef3', '0x6f8a58c0': '0x6f8a5aab', '0x6f8aca10': '0x6f8ace4c'}
BIT29_TEXT_HITS = 141
BIT29_DATA = [['0x6f952709', '.rdata'], ['0x6f952949', '.rdata'], ['0x6f952aed', '.rdata'], ['0x6f956d91', '.rdata'], ['0x6f9571bd', '.rdata'], ['0x6f9572ad', '.rdata'], ['0x6f957cbd', '.rdata'], ['0x6f957cd1', '.rdata'], ['0x6f957ce5', '.rdata'], ['0x6f957cf9', '.rdata'], ['0x6f957d0d', '.rdata'], ['0x6f957d21', '.rdata'], ['0x6f95f9f2', '.rdata'], ['0x6f9612dd', '.rdata'], ['0x6f9612f5', '.rdata'], ['0x6f961af5', '.rdata'], ['0x6f961af9', '.rdata'], ['0x6f961b05', '.rdata'], ['0x6f961b09', '.rdata'], ['0x6f961bf9', '.rdata'], ['0x6f961c09', '.rdata'], ['0x6f962161', '.rdata'], ['0x6f9621ad', '.rdata'], ['0x6f963bdf', '.rdata'], ['0x6f963bf3', '.rdata'], ['0x6f963c07', '.rdata'], ['0x6f9641df', '.rdata'], ['0x6f9643f5', '.rdata'], ['0x6f9654cb', '.rdata'], ['0x6f965bfd', '.rdata'], ['0x6f965f65', '.rdata'], ['0x6f965f75', '.rdata'], ['0x6f965fc5', '.rdata'], ['0x6f96646d', '.rdata'], ['0x6f970c55', '.rdata'], ['0x6f973435', '.rdata'], ['0x6f973d6d', '.rdata'], ['0x6f973ffd', '.rdata'], ['0x6f97c88d', '.rdata'], ['0x6f984fed', '.rdata'], ['0x6f988065', '.rdata'], ['0x6f98a2f9', '.rdata'], ['0x6f98b48d', '.rdata'], ['0x6f98d961', '.rdata'], ['0x6f98daa7', '.rdata'], ['0x6f991bd5', '.rdata'], ['0x6f991e39', '.rdata'], ['0x6f994005', '.rdata'], ['0x6f9bd295', '.rdata'], ['0x6fa515be', '.rdata'], ['0x6fa5385d', '.rdata'], ['0x6fa53a4d', '.rdata'], ['0x6fa53ced', '.rdata'], ['0x6fa53f1d', '.rdata'], ['0x6fa57415', '.rdata'], ['0x6fa57511', '.rdata'], ['0x6fa57685', '.rdata'], ['0x6fa580a9', '.rdata'], ['0x6fa581b9', '.rdata'], ['0x6fa58229', '.rdata'], ['0x6fa58395', '.rdata'], ['0x6fa58ccd', '.rdata'], ['0x6fa58ce1', '.rdata'], ['0x6fa58cf5', '.rdata'], ['0x6fa58d09', '.rdata'], ['0x6fa58d1d', '.rdata'], ['0x6fa58d31', '.rdata'], ['0x6fa5961d', '.rdata'], ['0x6fa5963e', '.rdata'], ['0x6fa5965e', '.rdata'], ['0x6fa5967e', '.rdata'], ['0x6fa5969e', '.rdata'], ['0x6fa596be', '.rdata'], ['0x6fa596de', '.rdata'], ['0x6fa596fe', '.rdata'], ['0x6fa5a985', '.rdata'], ['0x6fa5a9b6', '.rdata'], ['0x6fa5a9d6', '.rdata'], ['0x6fa5a9f6', '.rdata'], ['0x6fa5aa16', '.rdata'], ['0x6fa5aa36', '.rdata'], ['0x6fa5aa56', '.rdata'], ['0x6fa5aa76', '.rdata'], ['0x6fa5d91d', '.rdata'], ['0x6fa5d95e', '.rdata'], ['0x6fa5d99f', '.rdata'], ['0x6fa5d9e0', '.rdata'], ['0x6fa5dc31', '.rdata'], ['0x6fa5dc35', '.rdata'], ['0x6fa5dc39', '.rdata'], ['0x6fa5dfd1', '.rdata'], ['0x6fa5e221', '.rdata'], ['0x6fa5e2bd', '.rdata'], ['0x6fa5e805', '.rdata'], ['0x6fa5ea45', '.rdata'], ['0x6fa607ef', '.rdata'], ['0x6fa62c13', '.rdata'], ['0x6fa62ddd', '.rdata'], ['0x6fa62fcd', '.rdata'], ['0x6fa630ed', '.rdata'], ['0x6fa63319', '.rdata'], ['0x6fa6411d', '.rdata'], ['0x6fa6416d', '.rdata'], ['0x6fa641a1', '.rdata'], ['0x6fa641ad', '.rdata'], ['0x6fa641b5', '.rdata'], ['0x6fa641bd', '.rdata'], ['0x6fa641c5', '.rdata'], ['0x6fa641cd', '.rdata'], ['0x6fa641d5', '.rdata'], ['0x6fa64209', '.rdata'], ['0x6fa65871', '.rdata'], ['0x6fa659fd', '.rdata'], ['0x6fa67115', '.rdata'], ['0x6fa67135', '.rdata'], ['0x6fa69f5d', '.rdata'], ['0x6fa69fbd', '.rdata'], ['0x6fa69ffe', '.rdata'], ['0x6fa6a0cd', '.rdata'], ['0x6fa6acd5', '.rdata'], ['0x6fa6acf5', '.rdata'], ['0x6fa6ad09', '.rdata'], ['0x6fa6ad19', '.rdata'], ['0x6fa6b24d', '.rdata'], ['0x6fa6b419', '.rdata'], ['0x6fa6bb8d', '.rdata'], ['0x6fa6bbbd', '.rdata'], ['0x6fa6c501', '.rdata'], ['0x6fa6c561', '.rdata'], ['0x6fa6c87d', '.rdata'], ['0x6fa6c8a9', '.rdata'], ['0x6fa6d419', '.rdata'], ['0x6fa6d819', '.rdata'], ['0x6fa6da19', '.rdata'], ['0x6fa6e119', '.rdata'], ['0x6fa6e751', '.rdata'], ['0x6fa6f3f1', '.rdata'], ['0x6fa6f419', '.rdata'], ['0x6fa6fecd', '.rdata'], ['0x6fa6fef5', '.rdata'], ['0x6fa707b5', '.rdata'], ['0x6fa71119', '.rdata'], ['0x6fa71159', '.rdata'], ['0x6fa71185', '.rdata'], ['0x6fa718d9', '.rdata'], ['0x6fa71c19', '.rdata'], ['0x6fa71f11', '.rdata'], ['0x6fa71f41', '.rdata'], ['0x6fa71ffa', '.rdata'], ['0x6fa72619', '.rdata'], ['0x6fa72731', '.rdata'], ['0x6fa72831', '.rdata'], ['0x6fa72855', '.rdata'], ['0x6fa72c19', '.rdata'], ['0x6fa73b4d', '.rdata'], ['0x6fa73d51', '.rdata'], ['0x6fa74819', '.rdata'], ['0x6fa74c19', '.rdata'], ['0x6fa74f4d', '.rdata'], ['0x6fa75019', '.rdata'], ['0x6fa75419', '.rdata'], ['0x6fa76119', '.rdata'], ['0x6fa7635d', '.rdata'], ['0x6fa764b5', '.rdata'], ['0x6fa764e1', '.rdata'], ['0x6fa76acd', '.rdata'], ['0x6fa76d51', '.rdata'], ['0x6fa76d7d', '.rdata'], ['0x6fa77f59', '.rdata'], ['0x6fa78c19', '.rdata'], ['0x6fa78e19', '.rdata'], ['0x6fa78e51', '.rdata'], ['0x6fa795f9', '.rdata'], ['0x6fa79625', '.rdata'], ['0x6fa7a0dd', '.rdata'], ['0x6fa7a119', '.rdata'], ['0x6fa7b661', '.rdata'], ['0x6fa7b671', '.rdata'], ['0x6fa7b6a5', '.rdata'], ['0x6fa7c161', '.rdata'], ['0x6fa7c619', '.rdata'], ['0x6fa7c719', '.rdata'], ['0x6fa7e119', '.rdata'], ['0x6fa7e355', '.rdata'], ['0x6fa7e419', '.rdata'], ['0x6fa7e685', '.rdata'], ['0x6fa7e6ad', '.rdata'], ['0x6fa7e855', '.rdata'], ['0x6fa7ef6d', '.rdata'], ['0x6fa7f3d9', '.rdata'], ['0x6fa7f40d', '.rdata'], ['0x6fa7f435', '.rdata'], ['0x6fa7f56d', '.rdata'], ['0x6fa7fc19', '.rdata'], ['0x6fa801f9', '.rdata'], ['0x6fa8022d', '.rdata'], ['0x6fa80255', '.rdata'], ['0x6fa81019', '.rdata'], ['0x6fa81729', '.rdata'], ['0x6fa8175d', '.rdata'], ['0x6fa81785', '.rdata'], ['0x6fa82759', '.rdata'], ['0x6fa82b19', '.rdata'], ['0x6fa83b59', '.rdata'], ['0x6fa83f19', '.rdata'], ['0x6fa84265', '.rdata'], ['0x6fa8535d', '.rdata'], ['0x6fa8537d', '.rdata'], ['0x6fa85c11', '.rdata'], ['0x6fa86115', '.rdata'], ['0x6fa8613d', '.rdata'], ['0x6fa86155', '.rdata'], ['0x6fa86b51', '.rdata'], ['0x6fa86b7d', '.rdata'], ['0x6fa87151', '.rdata'], ['0x6fa87161', '.rdata'], ['0x6fa87189', '.rdata'], ['0x6fa87455', '.rdata'], ['0x6fa87819', '.rdata'], ['0x6fa87f65', '.rdata'], ['0x6fa88419', '.rdata'], ['0x6fa88661', '.rdata'], ['0x6fa88ce1', '.rdata'], ['0x6fa88d0d', '.rdata'], ['0x6fa88f19', '.rdata'], ['0x6fa8a619', '.rdata'], ['0x6fa8a629', '.rdata'], ['0x6fa8afe5', '.rdata'], ['0x6fa8b02d', '.rdata'], ['0x6fa8b265', '.rdata'], ['0x6fa8c459', '.rdata'], ['0x6fa8ca79', '.rdata'], ['0x6fa8d819', '.rdata'], ['0x6fa8e401', '.rdata'], ['0x6fa8f2fd', '.rdata'], ['0x6fa8f339', '.rdata'], ['0x6fa8f569', '.rdata'], ['0x6fa90175', '.rdata'], ['0x6fa91d79', '.rdata'], ['0x6fa91dc1', '.rdata'], ['0x6fa92059', '.rdata'], ['0x6fa92e19', '.rdata'], ['0x6fa93d6d', '.rdata'], ['0x6fa940bd', '.rdata'], ['0x6fa940e9', '.rdata'], ['0x6fa94279', '.rdata'], ['0x6fa942b9', '.rdata'], ['0x6fa94519', '.rdata'], ['0x6fa94585', '.rdata'], ['0x6fa9526d', '.rdata'], ['0x6fa957cd', '.rdata'], ['0x6fa96219', '.rdata'], ['0x6fa96251', '.rdata'], ['0x6fa966cd', '.rdata'], ['0x6fa97d19', '.rdata'], ['0x6fa97d51', '.rdata'], ['0x6fa98059', '.rdata'], ['0x6fa985f1', '.rdata'], ['0x6fa98635', '.rdata'], ['0x6fa98719', '.rdata'], ['0x6fa9886d', '.rdata'], ['0x6fa98b19', '.rdata'], ['0x6fa98b51', '.rdata'], ['0x6fa99405', '.rdata'], ['0x6fa99ba5', '.rdata'], ['0x6fa99e19', '.rdata'], ['0x6fa9a119', '.rdata'], ['0x6fa9a151', '.rdata'], ['0x6fa9a919', '.rdata'], ['0x6fa9aa71', '.rdata'], ['0x6fa9b455', '.rdata'], ['0x6fa9bc19', '.rdata'], ['0x6fa9c819', '.rdata'], ['0x6fa9d681', '.rdata'], ['0x6fa9d6ad', '.rdata'], ['0x6fa9ec65', '.rdata'], ['0x6fa9f019', '.rdata'], ['0x6fa9f051', '.rdata'], ['0x6faa0019', '.rdata'], ['0x6faa01b5', '.rdata'], ['0x6faa01f1', '.rdata'], ['0x6faa1159', '.rdata'], ['0x6faa1ffa', '.rdata'], ['0x6faa2619', '.rdata'], ['0x6faa2651', '.rdata'], ['0x6faa2919', '.rdata'], ['0x6faa2951', '.rdata'], ['0x6faa3919', '.rdata'], ['0x6faa4119', '.rdata'], ['0x6faa4151', '.rdata'], ['0x6faa4519', '.rdata'], ['0x6faa4619', '.rdata'], ['0x6faa4651', '.rdata'], ['0x6faa4e6d', '.rdata'], ['0x6faa5e19', '.rdata'], ['0x6faa5e51', '.rdata'], ['0x6faa6259', '.rdata'], ['0x6faa65ed', '.rdata'], ['0x6faa662d', '.rdata'], ['0x6faa6c19', '.rdata'], ['0x6faa7191', '.rdata'], ['0x6faa75c1', '.rdata'], ['0x6faa760d', '.rdata'], ['0x6faa7b11', '.rdata'], ['0x6faa7c19', '.rdata'], ['0x6faa8819', '.rdata'], ['0x6faa8851', '.rdata'], ['0x6faa8c59', '.rdata'], ['0x6faa8db5', '.rdata'], ['0x6faa9319', '.rdata'], ['0x6faa9351', '.rdata'], ['0x6faa9b19', '.rdata'], ['0x6faaa019', '.rdata'], ['0x6faaaf19', '.rdata'], ['0x6faab219', '.rdata'], ['0x6faab251', '.rdata'], ['0x6faac319', '.rdata'], ['0x6faac5a1', '.rdata'], ['0x6faac5cd', '.rdata'], ['0x6faac719', '.rdata'], ['0x6faacc19', '.rdata'], ['0x6faad481', '.rdata'], ['0x6faadb75', '.rdata'], ['0x6faade19', '.rdata'], ['0x6faade51', '.rdata'], ['0x6faae619', '.rdata'], ['0x6faaea19', '.rdata'], ['0x6faaea51', '.rdata'], ['0x6faafd19', '.rdata'], ['0x6faafd51', '.rdata'], ['0x6fab0019', '.rdata'], ['0x6fab0c19', '.rdata'], ['0x6fab0c51', '.rdata'], ['0x6fab1819', '.rdata'], ['0x6fab193d', '.rdata'], ['0x6fab2b19', '.rdata'], ['0x6fab2c25', '.rdata'], ['0x6fab2c51', '.rdata'], ['0x6fab3b59', '.rdata'], ['0x6fab4519', '.rdata'], ['0x6fab5885', '.rdata'], ['0x6fab58b1', '.rdata'], ['0x6fab5dc9', '.rdata'], ['0x6fab5f19', '.rdata'], ['0x6fab6249', '.rdata'], ['0x6fab6275', '.rdata'], ['0x6fab6619', '.rdata'], ['0x6fab6e59', '.rdata'], ['0x6fab7f19', '.rdata'], ['0x6fab7f51', '.rdata'], ['0x6fab8539', '.rdata'], ['0x6fab8565', '.rdata'], ['0x6fab877d', '.rdata'], ['0x6fab87a9', '.rdata'], ['0x6fab8e19', '.rdata'], ['0x6fab9459', '.rdata'], ['0x6faba0e9', '.rdata'], ['0x6faba26d', '.rdata'], ['0x6fabb3f1', '.rdata'], ['0x6fabc419', '.rdata'], ['0x6fabc479', '.rdata'], ['0x6fabc4a5', '.rdata'], ['0x6fabcb19', '.rdata'], ['0x6fabd219', '.rdata'], ['0x6fabe8a9', '.rdata'], ['0x6fabe8d5', '.rdata'], ['0x6fabe919', '.rdata'], ['0x6fabf519', '.rdata'], ['0x6fabf619', '.rdata'], ['0x6fabf651', '.rdata'], ['0x6fac0a19', '.rdata'], ['0x6fac2c51', '.rdata'], ['0x6fac3351', '.rdata'], ['0x6fac3619', '.rdata'], ['0x6fac3651', '.rdata'], ['0x6fac40bd', '.rdata'], ['0x6fac40e9', '.rdata'], ['0x6fac4e19', '.rdata'], ['0x6fac4f89', '.rdata'], ['0x6fac5a19', '.rdata'], ['0x6fac5c59', '.rdata'], ['0x6fac5f31', '.rdata'], ['0x6fac5f5d', '.rdata'], ['0x6fac6419', '.rdata'], ['0x6fac7ff5', '.rdata'], ['0x6fac8029', '.rdata'], ['0x6fac8419', '.rdata'], ['0x6fac8711', '.rdata'], ['0x6fac8745', '.rdata'], ['0x6fac8861', '.rdata'], ['0x6fac9521', '.rdata'], ['0x6fac9719', '.rdata'], ['0x6fac9919', '.rdata'], ['0x6facb1f9', '.rdata'], ['0x6facb221', '.rdata'], ['0x6facb719', '.rdata'], ['0x6facb975', '.rdata'], ['0x6facb999', '.rdata'], ['0x6facbdd5', '.rdata'], ['0x6facbdf5', '.rdata'], ['0x6facc04d', '.rdata'], ['0x6facc145', '.rdata'], ['0x6facc165', '.rdata'], ['0x6facc34d', '.rdata'], ['0x6facc719', '.rdata'], ['0x6facc919', '.rdata'], ['0x6facd419', '.rdata'], ['0x6facf4c9', '.rdata'], ['0x6facf589', '.rdata'], ['0x6facf5ad', '.rdata'], ['0x6facfa6d', '.rdata'], ['0x6facfaa1', '.rdata'], ['0x6facfd59', '.rdata'], ['0x6fad102d', '.rdata'], ['0x6fad142d', '.rdata'], ['0x6fad1b2d', '.rdata'], ['0x6fad2335', '.rdata'], ['0x6fad2735', '.rdata'], ['0x6fad3855', '.rdata'], ['0x6fad4835', '.rdata'], ['0x6fad502d', '.rdata'], ['0x6fad592d', '.rdata'], ['0x6fad6901', '.rdata'], ['0x6fad6c2d', '.rdata'], ['0x6fad7735', '.rdata'], ['0x6fad812d', '.rdata'], ['0x6fad852d', '.rdata'], ['0x6fad8b2d', '.rdata'], ['0x6fad962d', '.rdata'], ['0x6fada3b1', '.rdata'], ['0x6fada435', '.rdata'], ['0x6fadac35', '.rdata'], ['0x6fadae01', '.rdata'], ['0x6fadbc2d', '.rdata'], ['0x6fadc52d', '.rdata'], ['0x6fadcf01', '.rdata'], ['0x6fade849', '.rdata'], ['0x6faded35', '.rdata'], ['0x6fadef35', '.rdata'], ['0x6fae102d', '.rdata'], ['0x6fae172d', '.rdata'], ['0x6fae1e3d', '.rdata'], ['0x6fae239d', '.rdata'], ['0x6fae32c1', '.rdata'], ['0x6fae3435', '.rdata'], ['0x6fae422d', '.rdata'], ['0x6fae4c35', '.rdata'], ['0x6fae4e2d', '.rdata'], ['0x6fae522d', '.rdata'], ['0x6fae582d', '.rdata'], ['0x6fae632d', '.rdata'], ['0x6fae6e2d', '.rdata'], ['0x6fae7b61', '.rdata'], ['0x6fae822d', '.rdata'], ['0x6fae85c1', '.rdata'], ['0x6fae9c15', '.rdata'], ['0x6faeb42d', '.rdata'], ['0x6faeb4b1', '.rdata'], ['0x6faec135', '.rdata'], ['0x6faec52d', '.rdata'], ['0x6faecc35', '.rdata'], ['0x6faecf2d', '.rdata'], ['0x6faed72d', '.rdata'], ['0x6faee02d', '.rdata'], ['0x6faee62d', '.rdata'], ['0x6faef02d', '.rdata'], ['0x6faef101', '.rdata'], ['0x6faefa2d', '.rdata'], ['0x6faefad5', '.rdata'], ['0x6faf232d', '.rdata'], ['0x6faf2e2d', '.rdata'], ['0x6faf372d', '.rdata'], ['0x6faf3c2d', '.rdata'], ['0x6faf4351', '.rdata'], ['0x6faf5101', '.rdata'], ['0x6faf5435', '.rdata'], ['0x6faf5b2d', '.rdata'], ['0x6faf6269', '.rdata'], ['0x6faf682d', '.rdata'], ['0x6faf71fd', '.rdata'], ['0x6faf7435', '.rdata'], ['0x6faf7aa9', '.rdata'], ['0x6faf7f2d', '.rdata'], ['0x6faf8095', '.rdata'], ['0x6faf8271', '.rdata'], ['0x6faf8401', '.rdata'], ['0x6faf852d', '.rdata'], ['0x6faf8b81', '.rdata'], ['0x6faf932d', '.rdata'], ['0x6faf95c5', '.rdata'], ['0x6faf9805', '.rdata'], ['0x6faf9d75', '.rdata'], ['0x6fafa145', '.rdata'], ['0x6fafb801', '.rdata'], ['0x6fafc52d', '.rdata'], ['0x6fafcd3d', '.rdata'], ['0x6fafd63d', '.rdata'], ['0x6faff1d1', '.rdata'], ['0x6faff335', '.rdata'], ['0x6faff82d', '.rdata'], ['0x6faffc05', '.rdata'], ['0x6fb011a9', '.rdata'], ['0x6fb02235', '.rdata'], ['0x6fb03c2d', '.rdata'], ['0x6fb04035', '.rdata'], ['0x6fb04d35', '.rdata'], ['0x6fb05a35', '.rdata'], ['0x6fb06735', '.rdata'], ['0x6fb07435', '.rdata'], ['0x6fb08135', '.rdata'], ['0x6fb08e35', '.rdata'], ['0x6fb0962d', '.rdata'], ['0x6fb0a12d', '.rdata'], ['0x6fb0ac2d', '.rdata'], ['0x6fb0b72d', '.rdata'], ['0x6fb0c22d', '.rdata'], ['0x6fb0cd2d', '.rdata'], ['0x6fb0dc35', '.rdata'], ['0x6fb0e775', '.rdata'], ['0x6fb0ea2d', '.rdata'], ['0x6fb0ee45', '.rdata'], ['0x6fb0f4d1', '.rdata'], ['0x6fb1042d', '.rdata'], ['0x6fb10f4d', '.rdata'], ['0x6fb13861', '.rdata'], ['0x6fb13d35', '.rdata'], ['0x6fb1412d', '.rdata'], ['0x6fb1442d', '.rdata'], ['0x6fb1482d', '.rdata'], ['0x6fb14e39', '.rdata'], ['0x6fb15c2d', '.rdata'], ['0x6fb1622d', '.rdata'], ['0x6fb16435', '.rdata'], ['0x6fb1682d', '.rdata'], ['0x6fb1722d', '.rdata'], ['0x6fb180d9', '.rdata'], ['0x6fb1852d', '.rdata'], ['0x6fb19045', '.rdata'], ['0x6fb19635', '.rdata'], ['0x6fb19ec1', '.rdata'], ['0x6fb1b645', '.rdata'], ['0x6fb1cb2d', '.rdata'], ['0x6fb1ce45', '.rdata'], ['0x6fb1d72d', '.rdata'], ['0x6fb1df35', '.rdata'], ['0x6fb1e181', '.rdata'], ['0x6fb1e8fd', '.rdata'], ['0x6fb1f945', '.rdata'], ['0x6fb20c3d', '.rdata'], ['0x6fb20e2d', '.rdata'], ['0x6fb21a3d', '.rdata'], ['0x6fb21db9', '.rdata'], ['0x6fb22599', '.rdata'], ['0x6fb2302d', '.rdata'], ['0x6fb23f2d', '.rdata'], ['0x6fb2492d', '.rdata'], ['0x6fb2552d', '.rdata'], ['0x6fb25a45', '.rdata'], ['0x6fb25dd1', '.rdata'], ['0x6fb2632d', '.rdata'], ['0x6fb2703d', '.rdata'], ['0x6fb27435', '.rdata'], ['0x6fb2782d', '.rdata'], ['0x6fb27e35', '.rdata'], ['0x6fb28635', '.rdata'], ['0x6fb29b2d', '.rdata'], ['0x6fb2aa2d', '.rdata'], ['0x6fb2b045', '.rdata'], ['0x6fb2bd2d', '.rdata'], ['0x6fb2bf35', '.rdata'], ['0x6fb2c32d', '.rdata'], ['0x6fb2c735', '.rdata'], ['0x6fb2cc89', '.rdata'], ['0x6fb2f42d', '.rdata'], ['0x6fb2f92d', '.rdata'], ['0x6fb30035', '.rdata'], ['0x6fb301c1', '.rdata'], ['0x6fb30c2d', '.rdata'], ['0x6fb30e2d', '.rdata'], ['0x6fb310cd', '.rdata'], ['0x6fb31635', '.rdata'], ['0x6fb3332d', '.rdata'], ['0x6fb3353d', '.rdata'], ['0x6fb3422d', '.rdata'], ['0x6fb3452d', '.rdata'], ['0x6fb35d01', '.rdata'], ['0x6fb35d45', '.rdata'], ['0x6fb3612d', '.rdata'], ['0x6fb36e2d', '.rdata'], ['0x6fb37b2d', '.rdata'], ['0x6fb3952d', '.rdata'], ['0x6fb39e2d', '.rdata'], ['0x6fb3a4dd', '.rdata'], ['0x6fb3aa21', '.rdata'], ['0x6fb3b935', '.rdata'], ['0x6fb3be45', '.rdata'], ['0x6fb3d42d', '.rdata'], ['0x6fb3d735', '.rdata'], ['0x6fb3e02d', '.rdata'], ['0x6fb3eb2d', '.rdata'], ['0x6fb3f62d', '.rdata'], ['0x6fb4022d', '.rdata'], ['0x6fb40f2d', '.rdata'], ['0x6fb4192d', '.rdata'], ['0x6fb41fe2', '.rdata'], ['0x6fb43d01', '.rdata'], ['0x6fb4412d', '.rdata'], ['0x6fb44b35', '.rdata'], ['0x6fb44e75', '.rdata'], ['0x6fb45335', '.rdata'], ['0x6fb46e2d', '.rdata'], ['0x6fb4853d', '.rdata'], ['0x6fb4a03d', '.rdata'], ['0x6fb4c22d', '.rdata'], ['0x6fb4dd2d', '.rdata'], ['0x6fb4e435', '.rdata'], ['0x6fb4e82d', '.rdata'], ['0x6fb4f32d', '.rdata'], ['0x6fb4f53d', '.rdata'], ['0x6fb4f735', '.rdata'], ['0x6fb4fe2d', '.rdata'], ['0x6fb50335', '.rdata'], ['0x6fb50c2d', '.rdata'], ['0x6fb51a2d', '.rdata'], ['0x6fb5243d', '.rdata'], ['0x6fb52735', '.rdata'], ['0x6fb52d2d', '.rdata'], ['0x6fb53301', '.rdata'], ['0x6fb5432d', '.rdata'], ['0x6fb54935', '.rdata'], ['0x6fb54b75', '.rdata'], ['0x6fb5937f', '.data'], ['0x6fb59489', '.data'], ['0x6fb594ad', '.data'], ['0x6fb59965', '.data'], ['0x6fb5b86d', '.data'], ['0x6fb5d50d', '.data'], ['0x6fb604bd', '.data'], ['0x6fb665d1', '.data'], ['0x6fb6662d', '.data'], ['0x6fb66aad', '.data'], ['0x6fb66abd', '.data'], ['0x6fb66acd', '.data'], ['0x6fb66add', '.data'], ['0x6fb66aed', '.data'], ['0x6fb66afd', '.data'], ['0x6fb66b0d', '.data'], ['0x6fb66b9d', '.data'], ['0x6fb66bad', '.data'], ['0x6fb66bbd', '.data'], ['0x6fb66bcd', '.data'], ['0x6fb66e95', '.data'], ['0x6fb66f79', '.data'], ['0x6fb66f85', '.data'], ['0x6fb66f91', '.data'], ['0x6fb674ed', '.data'], ['0x6fb678ed', '.data'], ['0x6fb67ced', '.data'], ['0x6fb67ea5', '.data'], ['0x6fb67ea9', '.data'], ['0x6fb67ead', '.data'], ['0x6fb67ee5', '.data'], ['0x6fb680ed', '.data'], ['0x6fb68275', '.data'], ['0x6fb68279', '.data'], ['0x6fb6827d', '.data'], ['0x6fb68289', '.data'], ['0x6fb6828d', '.data'], ['0x6fb68291', '.data'], ['0x6fb68295', '.data'], ['0x6fb68299', '.data'], ['0x6fb6829d', '.data'], ['0x6fb682a1', '.data'], ['0x6fb682a5', '.data'], ['0x6fb682a9', '.data'], ['0x6fb682ad', '.data'], ['0x6fb682d1', '.data'], ['0x6fb682d5', '.data'], ['0x6fb682d9', '.data'], ['0x6fb682dd', '.data'], ['0x6fb682e1', '.data'], ['0x6fb682e5', '.data'], ['0x6fb682e9', '.data'], ['0x6fb683dd', '.data'], ['0x6fb683e1', '.data'], ['0x6fb683e5', '.data'], ['0x6fb68461', '.data'], ['0x6fb68465', '.data'], ['0x6fb68469', '.data'], ['0x6fb689af', '.data'], ['0x6fb68bbd', '.data'], ['0x6fb69079', '.data'], ['0x6fb6a1ec', '.data'], ['0x6fb6a319', '.data'], ['0x6fb6a381', '.data'], ['0x6fb6a3c9', '.data'], ['0x6fb6c96d', '.data'], ['0x6fb6cadd', '.data'], ['0x6fb6d7ad', '.data'], ['0x6fb6e4e9', '.data'], ['0x6fb6fc61', '.data'], ['0x6fb71191', '.data'], ['0x6fb74585', '.data'], ['0x6fb74589', '.data'], ['0x6fbfb201', '_RDATA'], ['0x6fbfb209', '_RDATA'], ['0x6fbfb741', '_RDATA'], ['0x6fbfb749', '_RDATA'], ['0x6fbfc011', '.rsrc'], ['0x6fbfc371', '.rsrc'], ['0x6fbfc421', '.rsrc'], ['0x6fc01181', '.reloc'], ['0x6fc037de', '.reloc'], ['0x6fc04342', '.reloc'], ['0x6fc04826', '.reloc'], ['0x6fc04a29', '.reloc'], ['0x6fc04e22', '.reloc'], ['0x6fc05782', '.reloc'], ['0x6fc06276', '.reloc'], ['0x6fc06d82', '.reloc'], ['0x6fc07f22', '.reloc'], ['0x6fc08af6', '.reloc'], ['0x6fc0a3f6', '.reloc'], ['0x6fc0add6', '.reloc'], ['0x6fc0b412', '.reloc'], ['0x6fc0bfda', '.reloc'], ['0x6fc0c541', '.reloc'], ['0x6fc0e7ef', '.reloc'], ['0x6fc0f002', '.reloc'], ['0x6fc0f4b6', '.reloc'], ['0x6fc0ff6a', '.reloc'], ['0x6fc12cbe', '.reloc'], ['0x6fc1352a', '.reloc'], ['0x6fc13ec2', '.reloc'], ['0x6fc149ca', '.reloc'], ['0x6fc158fa', '.reloc'], ['0x6fc16c96', '.reloc'], ['0x6fc1723e', '.reloc'], ['0x6fc17846', '.reloc'], ['0x6fc189b6', '.reloc'], ['0x6fc19406', '.reloc'], ['0x6fc19745', '.reloc'], ['0x6fc1a439', '.reloc'], ['0x6fc1b3c6', '.reloc'], ['0x6fc1cdda', '.reloc'], ['0x6fc1d7d6', '.reloc'], ['0x6fc1e2ce', '.reloc'], ['0x6fc1f31e', '.reloc'], ['0x6fc235fa', '.reloc'], ['0x6fc23f92', '.reloc'], ['0x6fc27ebe', '.reloc'], ['0x6fc294f6', '.reloc'], ['0x6fc2b01a', '.reloc'], ['0x6fc2e2fe', '.reloc'], ['0x6fc312ed', '.reloc'], ['0x6fc31e52', '.reloc'], ['0x6fc3504e', '.reloc'], ['0x6fc3541e', '.reloc'], ['0x6fc361ce', '.reloc'], ['0x6fc365b2', '.reloc'], ['0x6fc36c4e', '.reloc'], ['0x6fc373b6', '.reloc'], ['0x6fc38ecd', '.reloc'], ['0x6fc3981e', '.reloc'], ['0x6fc3a8aa', '.reloc'], ['0x6fc3adbe', '.reloc'], ['0x6fc3b902', '.reloc'], ['0x6fc3bdc6', '.reloc'], ['0x6fc3c5c2', '.reloc'], ['0x6fc3d412', '.reloc'], ['0x6fc3d9d2', '.reloc'], ['0x6fc3dfc2', '.reloc'], ['0x6fc3ecde', '.reloc'], ['0x6fc408e6', '.reloc'], ['0x6fc4126a', '.reloc'], ['0x6fc41c5e', '.reloc'], ['0x6fc43066', '.reloc'], ['0x6fc43a9a', '.reloc'], ['0x6fc43dd5', '.reloc'], ['0x6fc4709e', '.reloc'], ['0x6fc4987e', '.reloc'], ['0x6fc4b266', '.reloc'], ['0x6fc6f63a', '.reloc'], ['0x6fc86c4a', '.reloc'], ['0x6fc9e316', '.reloc'], ['0x6fcad062', '.reloc'], ['0x6fcaf472', '.reloc'], ['0x6fcb2a82', '.reloc'], ['0x6fcb9eea', '.reloc'], ['0x6fcbd956', '.reloc'], ['0x6fcc4526', '.reloc'], ['0x6fccbcfa', '.reloc'], ['0x6fcd1366', '.reloc'], ['0x6fcd30be', '.reloc'], ['0x6fcd4df6', '.reloc'], ['0x6fcd5169', '.reloc'], ['0x6fcd58e5', '.reloc'], ['0x6fcd5a0a', '.reloc'], ['0x6fcd67e5', '.reloc'], ['0x6fcd69b1', '.reloc']]
BIT29_CLS = {'SET-OR': 28, 'GATE': 65, 'PUSH-ARG': 5, 'SET-MOV': 2, 'CLEAR': 1}
BIT29_JOIN = {'0x6f02f680': 'doc', '0x6f0443f0': 'doc', '0x6f0445a0': 'zero', '0x6f08d7e0': 'doc', '0x6f10c5d0': 'sum', '0x6f10ce30': 'doc', '0x6f113380': 'doc', '0x6f119c30': 'doc', '0x6f182300': 'doc', '0x6f20aeb0': 'doc', '0x6f2148b0': 'doc', '0x6f21cb10': 'doc', '0x6f22b500': 'dump/raw', '0x6f234710': 'doc', '0x6f3dee00': 'dump/raw', '0x6f3def00': 'zero', '0x6f3ed9b0': 'zero', '0x6f400500': 'zero', '0x6f414410': 'zero', '0x6f414c00': 'zero', '0x6f46e630': 'doc', '0x6f46fc90': 'dump/raw', '0x6f470430': 'doc', '0x6f470570': 'dump/raw', '0x6f4713d0': 'doc', '0x6f476580': 'doc', '0x6f47a160': 'doc', '0x6f47bea0': 'doc', '0x6f47bf10': 'doc', '0x6f47e4b0': 'zero', '0x6f47ff50': 'doc', '0x6f4ece60': 'sum', '0x6f4ffb10': 'sum', '0x6f515320': 'sum', '0x6f53f890': 'zero', '0x6f57d7d0': 'dump/raw', '0x6f57d920': 'doc', '0x6f5e51b0': 'dump/raw', '0x6f5e5850': 'zero', '0x6f5e9fd0': 'doc', '0x6f5ea100': 'doc', '0x6f5ea3f0': 'doc', '0x6f5ef370': 'dump/raw', '0x6f5ef870': 'dump/raw', '0x6f5f0ea0': 'sum', '0x6f5f1510': 'dump/raw', '0x6f5f3110': 'dump/raw', '0x6f604260': 'dump/raw', '0x6f6210a0': 'sum', '0x6f62cc10': 'zero', '0x6f636960': 'doc', '0x6f650050': 'doc', '0x6f650260': 'sum', '0x6f653220': 'doc', '0x6f661060': 'doc', '0x6f66c930': 'doc', '0x6f672c20': 'doc', '0x6f67afe0': 'doc', '0x6f67b1c0': 'zero', '0x6f67dba0': 'zero', '0x6f680220': 'doc', '0x6f68aa30': 'doc', '0x6f691240': 'doc', '0x6f69b4d0': 'doc', '0x6f69ce50': 'doc', '0x6f69d0c0': 'doc', '0x6f69deb0': 'doc', '0x6f69e060': 'doc', '0x6f69e770': 'doc', '0x6f6af9f0': 'doc', '0x6f6afb60': 'doc', '0x6f6afcb0': 'sum', '0x6f6b1500': 'doc', '0x6f6b4de0': 'doc', '0x6f7ae230': 'dump/raw', '0x6f8163f0': 'doc', '0x6f81dd60': 'doc', '0x6f8319f0': 'doc', '0x6f831b40': 'zero', '0x6f851290': 'doc', '0x6f851500': 'doc', '0x6f851790': 'doc', '0x6f88ff40': 'doc', '0x6f890e80': 'doc', '0x6f898560': 'doc', '0x6f8a4b00': 'doc', '0x6f8a8910': 'doc', '0x6f8aad10': 'doc', '0x6f8ad6e0': 'doc'}
DISP200_RAW = 1975
DISP200_CLS = {'W': 120, 'R': 246, 'RMW': 18, 'CMP': 62, 'UNRESOLVED': 2}
DISP200_NHOST = 287
DISP200_JOIN = {'0x6f05c620': 'doc', '0x6f087ee0': 'sum', '0x6f093ca0': 'doc', '0x6f093ef0': 'doc', '0x6f094010': 'doc', '0x6f0945a0': 'doc', '0x6f094ef0': 'zero', '0x6f095280': 'zero', '0x6f0952a0': 'zero', '0x6f0a9000': 'doc', '0x6f0a9390': 'doc', '0x6f0aa2d0': 'doc', '0x6f0ab630': 'doc', '0x6f0ab880': 'zero', '0x6f0ab930': 'zero', '0x6f0abb70': 'doc', '0x6f0abbc0': 'doc', '0x6f0abcc0': 'sum', '0x6f0acdf0': 'doc', '0x6f0ad810': 'zero', '0x6f0adbb0': 'doc', '0x6f0ae290': 'doc', '0x6f0afac0': 'doc', '0x6f0b0fc0': 'doc', '0x6f0b2dc0': 'doc', '0x6f0b3430': 'doc', '0x6f0b4350': 'doc', '0x6f0b56e0': 'doc', '0x6f0b5c90': 'doc', '0x6f0b6180': 'doc', '0x6f0b63b0': 'doc', '0x6f0e3ee0': 'doc', '0x6f13f3e0': 'zero', '0x6f141380': 'zero', '0x6f141700': 'zero', '0x6f1419b0': 'zero', '0x6f20aeb0': 'doc', '0x6f21cb10': 'doc', '0x6f22d6a0': 'zero', '0x6f234710': 'doc', '0x6f26ed70': 'doc', '0x6f270630': 'doc', '0x6f272570': 'zero', '0x6f2727a0': 'zero', '0x6f274ae0': 'doc', '0x6f274fb0': 'dump/raw', '0x6f2751c0': 'doc', '0x6f275770': 'doc', '0x6f275930': 'doc', '0x6f275a50': 'zero', '0x6f275b80': 'doc', '0x6f287de0': 'sum', '0x6f2882c0': 'sum', '0x6f288600': 'zero', '0x6f288a90': 'doc', '0x6f288d10': 'zero', '0x6f28be00': 'dump/raw', '0x6f28cf90': 'dump/raw', '0x6f28d7a0': 'zero', '0x6f28de20': 'dump/raw', '0x6f28df10': 'doc', '0x6f28e290': 'doc', '0x6f28ec60': 'doc', '0x6f28ed60': 'sum', '0x6f28ef70': 'sum', '0x6f28f070': 'doc', '0x6f28f170': 'doc', '0x6f28fa20': 'sum', '0x6f28fb20': 'sum', '0x6f2902c0': 'doc', '0x6f290fb0': 'doc', '0x6f291f20': 'sum', '0x6f292420': 'doc', '0x6f292970': 'doc', '0x6f293200': 'doc', '0x6f293890': 'doc', '0x6f294260': 'doc', '0x6f294610': 'doc', '0x6f295030': 'doc', '0x6f297120': 'dump/raw', '0x6f297380': 'zero', '0x6f298460': 'dump/raw', '0x6f298d40': 'sum', '0x6f29b260': 'doc', '0x6f29c7e0': 'doc', '0x6f29cc90': 'zero', '0x6f29d2a0': 'dump/raw', '0x6f29eac0': 'doc', '0x6f29f5d0': 'sum', '0x6f29f640': 'zero', '0x6f29fca0': 'sum', '0x6f29fde0': 'sum', '0x6f2a01c0': 'doc', '0x6f2a0790': 'sum', '0x6f2a09c0': 'doc', '0x6f2a0c30': 'sum', '0x6f2a1020': 'doc', '0x6f2a11b0': 'dump/raw', '0x6f2a5f30': 'sum', '0x6f2a62e0': 'sum', '0x6f2a65a0': 'sum', '0x6f2a6fd0': 'sum', '0x6f2a74f0': 'doc', '0x6f2a8440': 'doc', '0x6f2aa7f0': 'sum', '0x6f2aaf90': 'sum', '0x6f2ab2e0': 'dump/raw', '0x6f2abc80': 'dump/raw', '0x6f2b0aa0': 'sum', '0x6f2b1600': 'dump/raw', '0x6f2b4b50': 'doc', '0x6f2b4d50': 'doc', '0x6f2b7410': 'sum', '0x6f2b8da0': 'sum', '0x6f2b9d60': 'doc', '0x6f2baa70': 'doc', '0x6f2bcd60': 'doc', '0x6f2bda90': 'doc', '0x6f2c2560': 'zero', '0x6f2c8220': 'sum', '0x6f2cc9f0': 'doc', '0x6f2d1b70': 'doc', '0x6f2d43e0': 'sum', '0x6f2d6e60': 'sum', '0x6f2d6f50': 'zero', '0x6f2d74b0': 'sum', '0x6f2d9550': 'dump/raw', '0x6f2dad10': 'dump/raw', '0x6f2dc3e0': 'doc', '0x6f2dd3d0': 'doc', '0x6f2df100': 'zero', '0x6f2df140': 'zero', '0x6f2e0a00': 'doc', '0x6f2e4de0': 'doc', '0x6f2e6200': 'sum', '0x6f2e7b20': 'doc', '0x6f2e7b70': 'doc', '0x6f2ea290': 'doc', '0x6f2ebcd0': 'doc', '0x6f2edb40': 'sum', '0x6f2ee4c0': 'sum', '0x6f2efb20': 'doc', '0x6f380310': 'doc', '0x6f3804f0': 'doc', '0x6f382030': 'zero', '0x6f382140': 'doc', '0x6f3835c0': 'doc', '0x6f383a80': 'doc', '0x6f386b50': 'doc', '0x6f386e60': 'sum', '0x6f387c80': 'zero', '0x6f388210': 'zero', '0x6f38ed40': 'doc', '0x6f3924a0': 'doc', '0x6f3940e0': 'doc', '0x6f394700': 'doc', '0x6f397520': 'doc', '0x6f39a680': 'doc', '0x6f39ca70': 'doc', '0x6f39df90': 'doc', '0x6f3a2bb0': 'sum', '0x6f3a75d0': 'doc', '0x6f3ae350': 'doc', '0x6f3afd10': 'doc', '0x6f3b1ea0': 'doc', '0x6f3b5200': 'zero', '0x6f3b96e0': 'doc', '0x6f3b9bd0': 'sum', '0x6f3bf760': 'zero', '0x6f3c0050': 'doc', '0x6f3cb8a0': 'dump/raw', '0x6f3ed9b0': 'zero', '0x6f4747f0': 'doc', '0x6f475530': 'zero', '0x6f475df0': 'dump/raw', '0x6f476580': 'doc', '0x6f4787c0': 'doc', '0x6f47a160': 'doc', '0x6f47bea0': 'doc', '0x6f47c130': 'doc', '0x6f47e630': 'doc', '0x6f47f920': 'dump/raw', '0x6f47fe80': 'dump/raw', '0x6f47ff50': 'doc', '0x6f480f80': 'dump/raw', '0x6f4a04d0': 'zero', '0x6f4ffb10': 'sum', '0x6f528cb0': 'doc', '0x6f57d7d0': 'dump/raw', '0x6f57d920': 'doc', '0x6f57f0d0': 'sum', '0x6f582020': 'doc', '0x6f5e51b0': 'dump/raw', '0x6f5e5850': 'zero', '0x6f5e9fd0': 'doc', '0x6f5ea100': 'doc', '0x6f5ea3f0': 'doc', '0x6f5ef370': 'dump/raw', '0x6f5ef870': 'dump/raw', '0x6f5f0ea0': 'sum', '0x6f5f1510': 'dump/raw', '0x6f5f3110': 'dump/raw', '0x6f636960': 'doc', '0x6f643580': 'doc', '0x6f644ce0': 'zero', '0x6f650050': 'doc', '0x6f650260': 'sum', '0x6f654ff0': 'sum', '0x6f667920': 'doc', '0x6f66a080': 'doc', '0x6f66f310': 'doc', '0x6f672c20': 'doc', '0x6f6730e0': 'doc', '0x6f678d60': 'sum', '0x6f67af50': 'doc', '0x6f67f100': 'doc', '0x6f67f7e0': 'doc', '0x6f680220': 'doc', '0x6f682b00': 'doc', '0x6f686430': 'doc', '0x6f693130': 'doc', '0x6f698130': 'dump/raw', '0x6f69b4d0': 'doc', '0x6f69ce50': 'doc', '0x6f69d0c0': 'doc', '0x6f69deb0': 'doc', '0x6f69e060': 'doc', '0x6f69e770': 'doc', '0x6f6b4de0': 'doc', '0x6f6bf8f0': 'doc', '0x6f6c2c40': 'dump/raw', '0x6f6d1720': 'doc', '0x6f70be00': 'doc', '0x6f7240e0': 'doc', '0x6f73aff0': 'doc', '0x6f744680': 'doc', '0x6f745840': 'doc', '0x6f7476c0': 'doc', '0x6f7756f0': 'doc', '0x6f7d5010': 'zero', '0x6f7d5d50': 'dump/raw', '0x6f7d6b70': 'sum', '0x6f7fd540': 'sum', '0x6f80c4d0': 'doc', '0x6f80c5c0': 'dump/raw', '0x6f80c790': 'dump/raw', '0x6f80c880': 'dump/raw', '0x6f80c970': 'dump/raw', '0x6f80ca60': 'dump/raw', '0x6f80cb50': 'dump/raw', '0x6f80cc40': 'dump/raw', '0x6f80cd30': 'dump/raw', '0x6f80ce10': 'dump/raw', '0x6f80cf00': 'dump/raw', '0x6f80cff0': 'dump/raw', '0x6f80d0e0': 'dump/raw', '0x6f80d2b0': 'dump/raw', '0x6f80d3a0': 'dump/raw', '0x6f80d490': 'dump/raw', '0x6f80d580': 'dump/raw', '0x6f80d670': 'dump/raw', '0x6f80d760': 'dump/raw', '0x6f80d850': 'dump/raw', '0x6f80d930': 'dump/raw', '0x6f80da20': 'dump/raw', '0x6f80db10': 'dump/raw', '0x6f80dc00': 'dump/raw', '0x6f80dcf0': 'dump/raw', '0x6f80dde0': 'dump/raw', '0x6f80ded0': 'doc', '0x6f80dfc0': 'dump/raw', '0x6f80fd10': 'doc', '0x6f821410': 'sum', '0x6f834f20': 'doc', '0x6f8358e0': 'dump/raw', '0x6f835e90': 'sum', '0x6f836320': 'sum', '0x6f836840': 'doc', '0x6f85c2d0': 'doc', '0x6f85c620': 'doc', '0x6f88ff40': 'doc', '0x6f890e80': 'doc', '0x6f898560': 'doc', '0x6f8a4b00': 'doc', '0x6f8a8910': 'doc', '0x6f8aad10': 'doc', '0x6f8ad6e0': 'doc'}
BIT29_JOIN_COUNTS = {'doc': 56, 'zero': 13, 'sum': 8, 'dump/raw': 12}
DISP200_JOIN_COUNTS = {'doc': 153, 'sum': 45, 'zero': 35, 'dump/raw': 54}
CU_HOSTS = ['0x6f05c620', '0x6f20aeb0', '0x6f21cb10', '0x6f234710', '0x6f270630', '0x6f2a01c0', '0x6f3b96e0', '0x6f3ed9b0', '0x6f475df0', '0x6f476580', '0x6f47a160', '0x6f47bea0', '0x6f47ff50', '0x6f480f80', '0x6f4ffb10', '0x6f57d7d0', '0x6f57d920', '0x6f5e51b0', '0x6f5e5850', '0x6f5e9fd0', '0x6f5ea100', '0x6f5ea3f0', '0x6f5ef370', '0x6f5ef870', '0x6f5f0ea0', '0x6f5f1510', '0x6f5f3110', '0x6f636960', '0x6f643580', '0x6f650050', '0x6f650260', '0x6f654ff0', '0x6f66f310', '0x6f672c20', '0x6f678d60', '0x6f680220', '0x6f682b00', '0x6f686430', '0x6f693130', '0x6f69b4d0', '0x6f69ce50', '0x6f69d0c0', '0x6f69deb0', '0x6f69e060', '0x6f69e770', '0x6f6b4de0', '0x6f70be00', '0x6f7d6b70', '0x6f88ff40', '0x6f890e80', '0x6f898560', '0x6f8a4b00', '0x6f8a8910', '0x6f8aad10', '0x6f8ad6e0']
SLICE_CLS = {'W': 8, 'CMP': 43, 'R': 20}

SLICE_ROWS = [('0x6f05c75e', '0x6f05c620', 'W', 'mov', 'dword ptr [esi + 0x200], 0'), ('0x6f20aed4', '0x6f20aeb0', 'CMP', 'cmp', 'dword ptr [edx + 0x200], 0'), ('0x6f21cb1b', '0x6f21cb10', 'CMP', 'cmp', 'dword ptr [ecx + 0x200], 0'), ('0x6f23474d', '0x6f234710', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f270651', '0x6f270630', 'R', 'lea', 'esi, [edi + 0x200]'), ('0x6f2708f5', '0x6f270630', 'R', 'lea', 'esi, [eax + 0x200]'), ('0x6f270915', '0x6f270630', 'R', 'lea', 'edx, [edi + 0x200]'), ('0x6f270951', '0x6f270630', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'), ('0x6f270962', '0x6f270630', 'W', 'mov', 'dword ptr [edi + 0x200], edx'), ('0x6f270a00', '0x6f270630', 'R', 'lea', 'esi, [edi + 0x200]'), ('0x6f270a3c', '0x6f270630', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'), ('0x6f270a51', '0x6f270630', 'W', 'mov', 'dword ptr [edi + 0x200], esi'), ('0x6f2a05de', '0x6f2a01c0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'), ('0x6f3b970c', '0x6f3b96e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'), ('0x6f3b9720', '0x6f3b96e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'), ('0x6f3b973e', '0x6f3b96e0', 'R', 'mov', 'ecx, dword ptr [edi + 0x200]'), ('0x6f3b977d', '0x6f3b96e0', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'), ('0x6f3b98a5', '0x6f3b96e0', 'R', 'mov', 'eax, dword ptr [edi + 0x200]'), ('0x6f3ed9e7', '0x6f3ed9b0', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'), ('0x6f475dfc', '0x6f475df0', 'R', 'lea', 'ecx, [ebx + 0x200]'), ('0x6f476595', '0x6f476580', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'), ('0x6f47a1e9', '0x6f47a160', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f47beb4', '0x6f47bea0', 'CMP', 'cmp', 'dword ptr [ecx + 0x200], 0'), ('0x6f47ffe8', '0x6f47ff50', 'CMP', 'cmp', 'dword ptr [esi + 0x200], edi'), ('0x6f480001', '0x6f47ff50', 'CMP', 'cmp', 'dword ptr [eax + 0x200], edi'), ('0x6f480fcc', '0x6f480f80', 'R', 'mov', 'eax, dword ptr [esi + 0x200]'), ('0x6f480fd2', '0x6f480f80', 'R', 'lea', 'ecx, [esi + 0x200]'), ('0x6f4ffba0', '0x6f4ffb10', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f57d817', '0x6f57d7d0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f57d93d', '0x6f57d920', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'), ('0x6f5e51d9', '0x6f5e51b0', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'), ('0x6f5e58c7', '0x6f5e5850', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'), ('0x6f5ea02d', '0x6f5e9fd0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f5ea133', '0x6f5ea100', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f5ea408', '0x6f5ea3f0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f5ef3d0', '0x6f5ef370', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f5ef8c6', '0x6f5ef870', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f5f0ed7', '0x6f5f0ea0', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'), ('0x6f5f153c', '0x6f5f1510', 'CMP', 'cmp', 'dword ptr [esi + 0x200], eax'), ('0x6f5f316e', '0x6f5f3110', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'), ('0x6f636a3b', '0x6f636960', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f6439c2', '0x6f643580', 'W', 'mov', 'dword ptr [esi + 0x200], 0'), ('0x6f6501a4', '0x6f650050', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f65047b', '0x6f650260', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f650980', '0x6f650260', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f6509d3', '0x6f650260', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f6551b0', '0x6f654ff0', 'R', 'lea', 'ecx, [edi + 0x200]'), ('0x6f66fa1d', '0x6f66f310', 'W', 'mov', 'dword ptr [ebx + 0x200], eax'), ('0x6f672c39', '0x6f672c20', 'CMP', 'cmp', 'dword ptr [esi + 0x200], eax'), ('0x6f67917b', '0x6f678d60', 'R', 'push', 'dword ptr [ebx + 0x200]'), ('0x6f68025d', '0x6f680220', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f682fa1', '0x6f682b00', 'W', 'mov', 'dword ptr [ecx + 0x200], 0'), ('0x6f684431', '0x6f682b00', 'W', 'mov', 'dword ptr [ecx + 0x200], 0'), ('0x6f686674', '0x6f686430', 'R', 'lea', 'eax, [edi + 0x200]'), ('0x6f69345d', '0x6f693130', 'R', 'lea', 'eax, [esi + 0x200]'), ('0x6f69b50c', '0x6f69b4d0', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'), ('0x6f69cff4', '0x6f69ce50', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'), ('0x6f69d257', '0x6f69d0c0', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'), ('0x6f69dfab', '0x6f69deb0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f69e186', '0x6f69e060', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f69e846', '0x6f69e770', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f6b5062', '0x6f6b4de0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f70c185', '0x6f70be00', 'W', 'mov', 'dword ptr [ebx + 0x200], 0'), ('0x6f7d6dd0', '0x6f7d6b70', 'R', 'lea', 'ecx, [esi + 0x200]'), ('0x6f88ffdf', '0x6f88ff40', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f890f0a', '0x6f890e80', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f8986d8', '0x6f898560', 'CMP', 'cmp', 'dword ptr [ebx + 0x200], 0'), ('0x6f8a4bb1', '0x6f8a4b00', 'CMP', 'cmp', 'dword ptr [eax + 0x200], 0'), ('0x6f8a89db', '0x6f8a8910', 'CMP', 'cmp', 'dword ptr [edi + 0x200], 0'), ('0x6f8ab9cb', '0x6f8aad10', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0'), ('0x6f8ad7a2', '0x6f8ad6e0', 'CMP', 'cmp', 'dword ptr [esi + 0x200], 0')]
SLICE_ROWS_N = 71


# ============ 覆盖指令解析（字段级核验用） ============
import capstone as _cs

MD2 = _cs.Cs(_cs.CS_ARCH_X86, _cs.CS_MODE_32)
MD2.detail = True


def ins_ops(addr, hx):
    ins = next(MD2.disasm(bytes.fromhex(hx), addr))
    out = []
    for op in ins.operands:
        if op.type == _cs.x86.X86_OP_IMM:
            out.append(("IMM", op.imm, op.size))
        elif op.type == _cs.x86.X86_OP_MEM:
            out.append(("MEM", op.mem.disp, op.size))
    return out



# ============ 自检（live 重解 vs 钉值） ============
def fmt(v):
    return "0x%08x" % v


ck("P0.game_dll_sha256", SHA == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", SHA)

# -- 体级复钉 --
for _n, (_e, _end, _nb, _cnt, _sha, _tcc, _h3, _pcc, _tn3, _wend_pin, _wk) in BODY.items():
    _n2, _pre3 = cc_run_before(_e)
    ck("B.%s.pre_cc" % _n, _n2 == _pcc, "%d vs %d" % (_n2, _pcc))
    ck("B.%s.head3" % _n, (raw(_e, 3) or b"").hex() == _h3, (raw(_e, 3) or b"").hex())
    _seq, _wend, _kind, _notes = walk(_e)
    ck("B.%s.walk" % _n, (_wend, _kind) == (_end, _wk), "%s %s" % (hex(_wend), _kind))
    ck("B.%s.sha" % _n, sha_body(_e, _nb) == _sha, sha_body(_e, _nb))
    ck("B.%s.cnt" % _n, len(_seq) == _cnt, "%d vs %d" % (len(_seq), _cnt))
    ck("B.%s.tail_cc" % _n, tail_cc(_end) == _tcc, str(tail_cc(_end)))
    ck("B.%s.tail_next3" % _n, (raw(_end + _tcc, 3) or b"").hex() == _tn3, (raw(_end + _tcc, 3) or b"").hex())

# -- D2 SEQ 全元组对拍 --
_got = [(a, hx, m, o) for (a, hx, m, o) in decomp(BODY["D2"][0], BODY["D2"][2])]
_exp = [tuple(x) for x in SEQ_D2]
_d = next((str((x, y)) for x, y in zip(_got, _exp) if x != y), None)
ck("SEQ.D2", _got == _exp, "diff=%s n=%d/%d" % (_d, len(_got), len(_exp)))

# -- 受方读侧窗逐元组（C1 体域内定窗解码） --
_gsu = [(a, hx, m, o) for (a, hx, m, o) in decomp(int(READSIDE_SETUP[0][0], 16),
                                                 int(READSIDE_SETUP[-1][0], 16) - int(READSIDE_SETUP[0][0], 16)
                                                 + len(READSIDE_SETUP[-1][1]) // 2)]
_exp_s = [tuple(x) for x in READSIDE_SETUP]
_d = next((str((x, y)) for x, y in zip(_gsu, _exp_s) if x != y), None)
ck("READSIDE.setup", _gsu == _exp_s, "diff=%s n=%d/%d" % (_d, len(_gsu), len(_exp_s)))
_gaf = [(a, hx, m, o) for (a, hx, m, o) in decomp(int(READSIDE_AFTER[0][0], 16),
                                                  int(READSIDE_AFTER[-1][0], 16) - int(READSIDE_AFTER[0][0], 16)
                                                  + len(READSIDE_AFTER[-1][1]) // 2)]
_exp_a = [tuple(x) for x in READSIDE_AFTER]
_d = next((str((x, y)) for x, y in zip(_gaf, _exp_a) if x != y), None)
ck("READSIDE.after", _gaf == _exp_a, "diff=%s n=%d/%d" % (_d, len(_gaf), len(_exp_a)))
# 派生事实：三出参槽装配（setup 窗）＋被调 {D2｜after 窗 D3/soft_add/0x6f03e260}
_leas = [x[3] for x in _exp_s if x[2] == "lea" and x[3].startswith("eax, [ebp")]
ck("READSIDE.lea_slots", _leas == ["eax, [ebp + 0xc]", "eax, [ebp + 8]", "eax, [ebp - 4]"], str(_leas))
_calls_s = [(x[2], x[3]) for x in _exp_s if x[2] == "call"]
ck("READSIDE.callee_D2", ("call", "0x6f47b330") in _calls_s, str(_calls_s))
_calls_a = [(x[2], x[3]) for x in _exp_a if x[2] == "call"]
ck("READSIDE.callee_D3", ("call", "0x6f47ae90") in _calls_a, str(_calls_a))
ck("READSIDE.callee_softadd", ("call", "0x6f0529d0") in _calls_a, str(_calls_a))
ck("READSIDE.callee_0x6f03e260", ("call", "0x6f03e260") in _calls_a, str(_calls_a))

# -- FUN_6f270630 链域形状逐元组 --
_s630, _e630, _k630, _n630 = walk(0x6f270630)
ck("C630.walk", (_e630, _k630) == (0x6f270a9f, "ret_cc1"), "%s %s" % (hex(_e630), _k630))
_f630 = [row for row in _s630 if any(("+ 0x%x]" % dd) in row[3] for dd in (0x1FC, 0x200, 0x204, 0x208, 0x20C, 0x210))]
_exp = [tuple(x) for x in CHAIN630]
_d = next((str((x, y)) for x, y in zip(_f630, _exp) if x != y), None)
ck("C630.chain_rows", _f630 == _exp, "diff=%s n=%d/%d" % (_d, len(_f630), len(_exp)))

# -- caller containment（七体 census 站 live 归容） --
BOUND = {}
for _a, _b in KNOWN.items():
    _ai, _bi = int(_a, 16), int(_b, 16)
    BOUND[_ai] = set(int(ad, 16) for (ad, hx, m, o) in decomp(_ai, _bi - _ai))

_WC = {}
_ORIG = walk


def _wcache(s):
    if s not in _WC:
        _WC[s] = _ORIG(s)
    return _WC[s]


def _host_walk(station):
    global walk
    walk = _wcache
    try:
        h = host_of2(station, None)
    finally:
        walk = _ORIG
    if h is None:
        return None
    return h["host"], h["end"]


for _n, _rows in CALLERS.items():
    _e = BODY[_n][0]
    _live, _dw = census(_e)
    _livef = [(fmt(a), k) for (a, k) in _live]
    _pinf = [(a, k) for (a, k, _h, _he) in _rows]
    ck("CENSUS.%s" % _n, _livef == _pinf, "n=%d vs %d" % (len(_livef), len(_pinf)))
    for (_sa, _kind, _host, _hend) in _rows:
        hw = _host_walk(int(_sa, 16))
        ck("BC.%s.%s" % (_n, _sa), hw is not None and fmt(hw[0]) == _host and fmt(hw[1]) == _hend,
           "live=%s" % (fmt(hw[0]) if hw else None))

# -- bit29 全镜像普查 live 重解（真站表逐行） --
_tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
_PAT = struct.pack("<I", 0x20000000)
_hits = []
_i = 0
while True:
    _i = _tb.find(_PAT, _i)
    if _i < 0:
        break
    _hits.append(TEXT_VA + _i)
    _i += 1
ck("BIT29.raw_hits", len(_hits) == BIT29_TEXT_HITS, "%d vs %d" % (len(_hits), BIT29_TEXT_HITS))
_dh = []
for (_nm, _sva, _vs, _r0, _rs) in SECS:
    if _r0 == 0 or _rs == 0 or _nm == ".text":
        continue
    blob = DATA[_r0:_r0 + _rs]
    j = 0
    while True:
        j = blob.find(_PAT, j)
        if j < 0:
            break
        _dh.append((fmt(_sva + j), _nm))
        j += 1
ck("BIT29.data_hits", sorted(_dh) == [tuple(x) for x in BIT29_DATA], "n=%d" % len(_dh))

# 宿主解析（known 通道＋walk 回退·缓存）
_IMAPS = {}


def _cover(va):
    hk = None
    for _a, _b in KNOWN.items():
        _ai, _bi = int(_a, 16), int(_b, 16)
        if _ai <= va < _bi:
            hk = (_ai, _bi)
            break
    if hk is not None and va in BOUND.get(hk[0], set()):
        host, end = hk
    else:
        hw = _host_walk(va)
        if hw is None:
            return None, None
        host, end = hw
    if host not in _IMAPS:
        _IMAPS[host] = decomp(host, end - host)
    for (a, hx, m, o) in _IMAPS[host]:
        ai = int(a, 16)
        if ai <= va < ai + len(hx) // 2:
            return host, (a, hx, m, o)
    return host, None


_seen = set()
_live29 = []
for _va in _hits:
    host, ins = _cover(_va)
    if ins is None:
        continue
    ai = int(ins[0], 16)
    if ai in _seen:
        continue
    ops = ins_ops(ai, ins[1])
    if not any(k == "IMM" and v == 0x20000000 for (k, v, sz) in ops):
        continue
    _seen.add(ai)
    mn = ins[2]
    cls = ("GATE" if mn in ("test", "cmp") else
           ("SET-OR" if mn == "or" else
            ("CLEAR" if mn == "and" else
             ("SET-MOV" if mn == "mov" else
              ("PUSH-ARG" if mn == "push" else "OTHER:" + mn)))))
    _live29.append((fmt(_va), fmt(host), cls, mn, ins[3]))
ck("BIT29.rows", _live29 == [tuple(x) for x in BIT29], "n=%d vs %d" % (len(_live29), len(BIT29)))
_lc = {}
for r in _live29:
    _lc[r[2]] = _lc.get(r[2], 0) + 1
ck("BIT29.cls", _lc == {k: v for k, v in BIT29_CLS.items()}, "%s vs %s" % (_lc, BIT29_CLS))
_lh = set(r[1] for r in _live29 if r[1])
ck("BIT29.join_coverage", _lh == set(BIT29_JOIN.keys()), "n=%d vs %d" % (len(_lh), len(BIT29_JOIN)))
_ckc = {}
for _h, _c in BIT29_JOIN.items():
    _ckc[_c] = _ckc.get(_c, 0) + 1
ck("BIT29.join_counts", _ckc == BIT29_JOIN_COUNTS, "%s vs %s" % (_ckc, BIT29_JOIN_COUNTS))

# -- disp200 全镜像普查 live 重解 --
_P2 = struct.pack("<I", 0x200)
_raw = []
_i = 0
while True:
    _i = _tb.find(_P2, _i)
    if _i < 0:
        break
    _raw.append(TEXT_VA + _i)
    _i += 1
ck("DISP200.raw_hits", len(_raw) == DISP200_RAW, "%d vs %d" % (len(_raw), DISP200_RAW))
_seen2 = set()
_unres = 0
_live2 = []
for _va in _raw:
    _mr = raw(_va - 1, 1)
    if _mr is None or (_mr[0] & 0xC0) != 0x80 or (_mr[0] & 7) == 4:
        continue
    host, ins = _cover(_va)
    if ins is None:
        _unres += 1
        _live2.append((fmt(_va), None, "UNRESOLVED", "-", "-"))
        continue
    ai = int(ins[0], 16)
    if ai in _seen2:
        continue
    ops = ins_ops(ai, ins[1])
    if not any(k == "MEM" and v == 0x200 and sz == 4 for (k, v, sz) in ops):
        continue
    if "+ 0x200]" not in ins[3]:
        continue
    _seen2.add(ai)
    mn = ins[2]
    dst = ins[3].split(",")[0]
    cls = ("W" if (mn == "mov" and dst.strip().endswith("0x200]")) else
           ("RMW" if mn in ("add", "sub", "or", "and", "xor", "inc", "dec", "movss", "movsd") else "R"))
    if mn in ("cmp", "test"):
        cls = "CMP"
    _live2.append((fmt(_va), fmt(host), cls, mn, ins[3]))
ck("DISP200.rows", _live2 == [tuple(x) for x in DISP200], "n=%d vs %d" % (len(_live2), len(DISP200)))
_lc2 = {}
for r in _live2:
    _lc2[r[2]] = _lc2.get(r[2], 0) + 1
ck("DISP200.cls", _lc2 == {k: v for k, v in DISP200_CLS.items()}, "%s vs %s" % (_lc2, DISP200_CLS))
_h2 = set(r[1] for r in _live2 if r[1])
ck("DISP200.nhost", len(_h2) == DISP200_NHOST, "%d vs %d" % (len(_h2), DISP200_NHOST))
_lh2 = set(r[1] for r in _live2 if r[1])
ck("DISP200.join_coverage", _lh2 == set(DISP200_JOIN.keys()), "n=%d vs %d" % (len(_lh2), len(DISP200_JOIN)))
_ckd = {}
for _h, _c in DISP200_JOIN.items():
    _ckd[_c] = _ckd.get(_c, 0) + 1
ck("DISP200.join_counts", _ckd == DISP200_JOIN_COUNTS, "%s vs %s" % (_ckd, DISP200_JOIN_COUNTS))

# -- CUnit 域切片：全宿主逐体 +0x5c 共现 live 重解 --
_slive = []
_ch = []
_hosts = {}
for r in _live2:
    if r[1] and r[1] not in _hosts:
        _hosts[r[1]] = int(r[0], 16)
_hok = {}
for _h, _rep in sorted(_hosts.items(), key=lambda kv: int(kv[0], 16)):
    he = _host_walk(_rep)
    if he is None:
        continue
    host, end = he
    if host not in _IMAPS:
        _IMAPS[host] = decomp(host, end - host)
    has5c = any("+ 0x5c]" in o for (a, hx, m, o) in _IMAPS[host])
    _hok[_h] = has5c
    if has5c:
        _ch.append(_h)
        for r in _live2:
            if r[1] == _h and r[3] != "-":
                _slive.append(r)
ck("SLICE.hosts", sorted(_ch) == sorted(CU_HOSTS), "n=%d vs %d" % (len(_ch), len(CU_HOSTS)))
ck("SLICE.rows_n", len(_slive) == SLICE_ROWS_N, "n=%d vs %d" % (len(_slive), SLICE_ROWS_N))
_exp_sl = [tuple(x) for x in SLICE_ROWS]
_d = next((str((x, y)) for x, y in zip(_slive, _exp_sl) if x != y), None)
ck("SLICE.rows", [tuple(x) for x in _slive] == _exp_sl, "diff=%s" % _d)
_slc = {}
for r in _slive:
    _slc[r[2]] = _slc.get(r[2], 0) + 1
ck("SLICE.cls", _slc == {k: v for k, v in SLICE_CLS.items()}, "%s vs %s" % (_slc, SLICE_CLS))
ck("SLICE.has_d8", "0x6f21cb10" in _ch and "0x6f270630" in _ch, "d8/270630 in slice")

# -- 既档 sha 逐字节复验 --
_REPSHA = {
    "D2": "8985830cfe64863e4f22caf4b77958aa697695bb250e63c6cc48eaa43f7671b6",
    "C1": "7aa96ef9d8c3c04f2723607e5c0356cc59a920a45b7d1f29ca72027e951a0860",
    "D1": "e87808e6551d1d2adb58568d289f691e7eed9c8e56dd135336f7dd46ed50292d",
    "D8": "1474d3d670e897db1bf10351ba25e01a2e8b9ef578ef64d760667768cc72f9e2",
    "K1": "675526fc0c22068015c6410937072e35326c31baa875dc3acaedfc9eddc60cd4",
    "H1B": "fb1d2f9ce6ee160a6cc71bc39099754ae0b81cc340d03cb7aaa6a15f2a84448c",
}
for _n, _s in _REPSHA.items():
    ck("REP.%s.sha" % _n, BODY[_n][4] == _s, BODY[_n][4])


def build_summary():
    Ls = []
    Ls.append("# BATTLE-CARRY19-EV 摘要（battle 台账 R556·零桥 capstone PE 直读·机械生成）")
    Ls.append("# 源数据：Game.dll sha256=%s" % SHA)
    Ls.append("# 面：R555 沿留② D2 途 byref 受方读侧＋沿留③ D8 [obj+0x200] 槽域语义＋D1/D8 bit29 旗语义")
    Ls.append("# 计数：体 7 复钉（D2 SEQ 110 条全元组）＋受方读侧窗 %d 条＋caller 站 %d＋bit29 真站 %d＋disp200 真站 %d＋CUnit 域切片 %d" % (
        len(READSIDE_SETUP) + len(READSIDE_AFTER),
        sum(len(v) for v in CALLERS.values()), len(BIT29), len(DISP200), SLICE_ROWS_N))
    for s in (SUM_D2, SUM_READ, SUM_CHOST, SUM_D8, SUM_BIT29, SUM_DISP200, SUM_JOIN):
        Ls.append(s)
        Ls.append("")
    Ls.append("== 验证 ==")
    Ls.append("  checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok, _ in CHECKS if ok), len(FAILS)))
    return chr(10).join(Ls) + chr(10)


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
