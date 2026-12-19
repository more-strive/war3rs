# probe_battle_carry18_ev.py -- BATTLE-CARRY18-EV（battle 台账 R555）零桥 capstone PE 直读取证探针
#   件名沿 battle carry 探针谱（前棒 CARRY16/CARRY17 窗探针未落库＝谱号跳空·沿任务书指定 carry18）；窗名＝CARRY18。
#   面：①R554 沿留⑤二级 callee own-body SEQ 全录五件 {FUN_6f477ee0／FUN_6f677d50／FUN_6f6776c0／FUN_6f62f7b0／CTOR 0x6f045f20}
#     ＋M1 FUN_6f46f440 caller containment 937 站（逐站宿主＋extent 区间包含核验＋查库 join 五档分类）
#     ②R554 沿留⑥ D 三累加器静态槽 [0x6fbf1954/1958/195c] 全镜像读写方普查＋REL1 FUN_6f667a20／REL2 FUN_6f1c5010 关系判定 ABI
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（生成器 .local/battle-carry18-ev/build_probe18.py
#   自 recon_out18.json／cont18.json／libidx18.json 机械产出·SEQ 零手抄）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry18_ev.py [--write] [--check]

import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

SUMMARY_PATH = "evidence/summaries/battle-carry18-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        FAILS.append((name, detail))


# ============ 零桥助手（zb18 verbatim 内嵌：PE 直读／定窗解码／线性走查／三通道普查／宿主定位） ============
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


# ============ 机械钉值（build_probe18 自 recon18/cont18/libidx18 注入） ============
SUM_CAL1 = "== S-CAL1 FUN_6f477ee0 own-body 全转录（199B/73 条·sha 728a579e…6927·ret×2 bare·尾 cc×9·pre cc×5·全库零 own-body＝本刀新钉）＝**K2 条件门谓词：'RootAngle' 朝向容差判定体** thiscall()（K2 站 0x6f47fafc 被调·R554 既档 join）：esi=[ecx+0x30] 惰取 0x6f038ae0→FUN_6f66ea60(esi,0)==0 ∨ [esi+0x1ec]==0→转下路订单臂；上路：[[esi]]+0xb8(esi) 取部件→部件 vt+0x1c(&[ebp-4]) 浮点 getter→**C1a FUN_6f40f760(&[ebp-0xc])〔本刀同批新钉 75B/26〕＝MiscData 读 0x6f02a4b0（源 'Misc'〔0x6f951b14 既档〕·键 'RootAngle'〔0x6f995ae0 全库首钉〕）→ftol 0x6f052f30→idiv 0x168(360)→int→f32 0x6f053b90→soft_mul 0x6f0527e0 ×[0x6fb5943c]（0x35fa8e3c＝0.01745329238474369＝π/180·机器直读 .data）→返 &dst**＝0x6f0528b0 soft_sub(&[ebp-8],&[ebp-4],栈顶共享=&[ebp-0xc])＝角度差→位型 &0x7fffffff 取绝对值→comiss xmm0=[0x6fb593d8]（0x3e99999a＝0.3f·机器直读）setbe→**返 {角度差 ≥ 0.3f}**；下路订单臂：[ecx+0x2b4]/[ecx+0x2ac]/[ecx+0x27c] 三字入栈槽→vt+0xb8(&y,&x,&z,0)→0x6f03e260 判真归一（neg/sbb/inc〔dump e0250-mov-a2 既档 join〕）→ret＝census E8 恰 2 {0x6f47b903∈FUN_6f47b8c0 62B／0x6f47fafc∈K2 FUN_6f47faf0 63B〔R554 既钉〕}·E9 0·dword 0＝caller containment 2 站全过 =="

SUM_CAL2 = '== S-CAL2 FUN_6f677d50 own-body 全转录（87B/23 条·sha 14288192…93bb·ret×2 bare·尾 cc×9·pre cc×0＝前邻 ret 8 终止形无缝）＝**K3 前站被调：播点选择分派体** thiscall()（K3 站 0x6f4799f5 被调·R554 既档 join）：[ecx+0x1ec]==0→FUN_6f186f60(this=[ecx+0x28]·xmm0=[ecx+0x300]·栈参同值拷贝·ret 4〔23B/9 R554 量级钉·本刀 extent/sha 复钉〕)；≠0→ucomiss [ecx+0x2f8],[ecx+0x2fc]→lahf/test ah,0x44/jp→**无序取回调 0x6f67f270／有序取 0x6f67f1e0**〔e0332/e0336 既档 join·world_runtime/unit_anim sprite_event/switch 消费〕→FUN_6f18ed70(this=[ecx+0x28]·edx=7·栈参 {eax=回调,ecx=单位,−1.0f〔前站 push ecx 槽共享〕}·ret 0xc〔31B/11 量级钉〕)→ret＝census E8 恰 11·E9 0·dword 0＝caller containment 11 站全过 =='

SUM_CAL3 = '== S-CAL3 FUN_6f6776c0 own-body 全转录（86B/32 条·sha a4170293…cc94·ret 4×2·尾 cc×10·pre cc×8·全库零 own-body＝本刀新钉）＝**K3 后站被调：值表移除谓词体** thiscall(arg1)：edx=1→esi=[ecx+0x2d8]（计数）→esi≤1→`xor eax,eax; ret 4`；否则线性扫描槽 [ecx+0x2e0+4×edx]（edx=1..esi−1＝**槽 0..计数−2·末槽为换入源不参与扫描**＝carry15 S-K3 读法精化）找 ==arg1（K3 传 0x13）→未命中→返 0；命中→**末槽 [ecx+0x2e0+4×(esi−1)] 换入命中槽→[ecx+0x2d8]=esi−1→`mov eax,1; ret 4`**＝扫描-交换删除（尾元素填补·无序表）＝census E8 恰 65·E9 0·dword 0＝caller containment 65 站全过 =='

SUM_CAL4 = '== S-CAL4 FUN_6f62f7b0 own-body 全转录（95B/31 条·sha 7c5323b9…0aa6·ret×3 bare·尾 cc×1·pre cc×5＝前邻 pop ebp;ret 终止形·全库零 own-body＝本刀新钉）＝**T2 入口 thunk 0x6f613ce0 尾跳靶：能力就绪沿触发旗门体** thiscall()（R554 S-T2『5B 尾跳 thunk→0x6f62f7b0』join）：edx=1 当且仅当 {[ecx+0x3c]≤0 ∧ !([ecx+0x20]&0x200) ∧ (byte[ecx+0x20]&0x82)≠0}（三重门·任一不满足→edx=0）；bit19=([ecx+0x20]>>19)&1→**沿触发**：〔edx==1 ∧ bit19==0〕→[ecx+0x20]|=0x80000→vt+0x42c()→返 1；〔edx==0 ∧ bit19==1〕→[ecx+0x20]&=~0x80000→vt+0x430()→返 1；〔无沿〕→返 0＝icalls 恰 2 {vt+0x42c@0x6f62f7e7／vt+0x430@0x6f62f800}＝census E8 恰 1·E9 恰 7（含 0x6f613ce0 5B thunk＝T2 站〔R554 既钉〕）·dword 0＝caller containment 8 站全过 =='

SUM_CTOR = '== S-CTOR FUN_6f045f20 own-body 全转录（85B/32 条·sha bb13e0a6…8335＝**R554 既钉 extent/sha 零漂移**·SEQ 本刀全录·ret 0x1c·尾 cc×11·pre cc×13）＝**RangeListener 工厂内层 ctor**（FUN_6f03ee40 工厂壳站 0x6f03eea2 唯一 E8·R554 既钉 join）：ecx=[ebp+0xc]（查询参数块）→edx=[ecx+0xc]/ecx=[ecx+8]→0x6f037350 句柄解析（单位）→esi；edx=[ebp+0x20]→[esi+0x14] 位型 test 0x80000000→cmovne edx=2（负位型类码 2）→FUN_6f045ab0(this·[ebp+8]·单位·[ebp+0x10]·[ebp+0x14]·[ebp+0x18]·type)〔240B/75·R554 量级钉 join〕→push [ebp+0x1c]→FUN_6f046390(this·单位·半径参)〔同步设值核·R554 既钉〕→[[edi]]+0x18(esi)（vt 虚调·单位挂接·icalls 恰 1@0x6f045f6c）→ret 0x1c＝**ctor ABI：thiscall 7 栈参 callee 清栈·p7=[ebp+0x20] 位型<0 改 2·半径 [target+0x50] 同步由 FUN_6f046390 承接**＝census E8 恰 1·E9 0·dword 0＝caller containment 1 站全过 =='

SUM_REL1 = '== S-REL1 FUN_6f667a20 own-body 全转录（25B/8 条·sha f0161358…758e·末条外跳 0x6f667100 尾 cc×7·pre cc×4·全库零 own-body＝本刀新钉）＝**关系判定取值原语 ABI（carry14 S-CB 站级『val＝float(FUN_6f667a20(esi))×…』引用即闭→本刀体闭合）**：thiscall(ecx=单位) 零栈参→eax:int：[ecx+0x1f0]==0→**尾跳 FUN_6f667100**（CTXGET 126B/49·R554 S-M5 复钉 sha 396e2dae…4c23 零漂移·e0318 Q1-04 行为级 join）；≠0→lea ecx,[obj+0x6c]→**FUN_6f039860**（G1 15B/5·dump e0256-s 伪码既档 join：句柄对 [+8/+0xc]→0x6f037350 解析→[eax+0x78] 读）→inc eax→ret＝**返值＝查表值＋1（空查得 1）／无对象时走 CTXGET 夹取链**；调用方消费形＝CB 0x6f8a5ae1/0x6f8a5b51 `mov edx,eax`（int 直接转 float 入口）·census E8 恰 47＋E9 恰 2·dword 0＝caller containment 49 站全过 =='

SUM_REL2 = '== S-REL2 FUN_6f1c5010 own-body 全转录（33B/14 条·sha 6e471139…fc0e·ret 8·尾 cc×15·pre cc×0＝前邻 ret 8 终止形·全库零 own-body＝本刀新钉）＝**关系判定谓词 ABI**：thiscall(ecx=[0x6fbe4238]〔e0109/e0124/e0126 既档全局〕·栈参 {arg1=单位 esi, arg2=累加上下文 edi}〔CB 寄存器参形·carry14 S-CB join〕)→eax:0/1：ecx=arg2→`mov eax,[ecx]; call [eax+0xec]`（**arg2 vt+0xec 虚调取位码**）→FUN_6f1c4fe0(this·arg1·位码)〔REL3 48B/17·本刀同批新钉·e0257 raw 既档提及〕→透传返值→ret 8＝**比较方向＝位成员测试（REL3 内 `1<<位码 & bits`）·返 1＝成员成立**；调用方消费形＝CB `test eax,eax; jne→soft_add／je→soft_sub`（0x6f8a5b07/0x6f8a5b77 两站·机器核）＝census E8 恰 17·E9 0·dword 0＝caller containment 17 站全过 =='

SUM_RELCAL = "== S-RELCAL 关系判定链 callee 复钉（G1/REL3/CTXGET）＝**G1 FUN_6f039860 [0x6f039860,0x6f03986f) 15B/5 条**（sha 471085d9…c37a·dump e0256-s 伪码既档 join·E8 恰 326＋E9 恰 26 全库高频原语·零重证复钉）＝`mov edx,[ecx+0xc]; mov ecx,[ecx+8]; call 0x6f037350; mov eax,[eax+0x78]; ret`＝句柄对解析→[+0x78] 读；**REL3 FUN_6f1c4fe0 [0x6f1c4fe0,0x6f1c5010) 48B/17 条**（sha 87fc6674…577c·ret 8·walk 端点＝REL2 入口无缝（ret 后零垫直落 55 8b ec）＝独立体三证：cc 前界 15＋walk 终点＝REL2 入口＋E8 恰 28 收敛·e0257 raw 既档提及）＝`push arg1→0x6f1c3330（dump e0256-s join）→0x6f23de10（既档）→lea ecx,[eax+0x38]→G1→bits→ecx=arg2→edx=1<<cl→and→neg/sbb/neg 归一→ret 8`＝**位成员测试体（返 0/1·比较方向 `1<<arg2 & bits`）**；CTXGET 复钉〔R554 S-M5〕＝0x6f667100 [.,0x6f66717e) 126B/49·sha 396e2dae…4c23 零漂移＋串锚 {'MaxHeroLevel'@0x6f951f34／'MaxUnitLevel'@0x6f951f44·e0318 行为级 join·本刀字节复验} =="

SUM_M1CONT = '== S-M1CONT M1 FUN_6f46f440 caller containment 闭合（R554 沿留⑤之 containment 项·站表 sha256 43b0ecb9…0b38 零漂移＝carry15 钉续认）＝**census E8 恰 937 站（E9 0·dword 0）逐站宿主＋extent 区间包含核验全过：AGREE 11（既钉 extent 通道 A 与 walk 通道 B 同宿主）＋WALK-ONLY 926（零先验 walk 归容）＝DIFFER 0／NONE 0·unique hosts 669**＝宿主查库 join（libidx18 五档·HEAD 2d6ef4608 全树扫描）：doc 214／sum 147／dump·raw 226／crates-only 0／zero 82（**zero 82 宿主 extent/sha16 本刀新钉**·逐宿主表在探针 M1_HOSTS 钉）＝旗标行 25 全列举（containment 本体不受影响＝站均在宿主 extent 内且指令边界对齐）：IND 18（宿主 walk 终形 hit_cc/bad_decode/体内间接 jmp＝extent 下界确证）；UNCONF+SEAM 7（宿主 0x6f5ddda0 cc6×2 站＋0x6f5e1b20 cc2×5 站·入口链未由前体尾确证＝降级登记沿 R554『UNCONFIRMED 降级人工核接受』先例）＝AGREE 11 = {0x6f480557→FUN_6f47ff50〔battle_carry15〕／0x6f480611→FUN_6f47ff50〔battle_carry15〕／0x6f4806a2→FUN_6f47ff50〔battle_carry15〕／0x6f4806c3→FUN_6f47ff50〔battle_carry15〕／0x6f4806e2→FUN_6f47ff50〔battle_carry15〕／0x6f4806fb→FUN_6f47ff50〔battle_carry15〕／0x6f5dd977→FUN_6f5dd920〔battle_carry15〕／0x6f5dd98e→FUN_6f5dd920〔battle_carry15〕／0x6f5dda4c→FUN_6f5dd9f0〔battle_carry15〕／0x6f5ddc34→FUN_6f5dda70〔battle_carry15〕／0x6f66711f→FUN_6f667100〔this-window〕} =='

SUM_DACC = "== S-DACC D 三累加器静态槽读写方普查（R554 沿留⑥·R549 S-D/S-CB own-body 既钉之上的全镜像补查）＝**全镜像（六节全扫）dword 场：[0x6fbf1954] 恰 5／[0x6fbf1958] 恰 5／[0x6fbf195c] 恰 7·全部 .text·全部落 D FUN_6f8a58c0〔491B/140 sha 7df4168b…b035＝R549 零漂移复钉〕／CB FUN_6f8a5ab0〔330B/116 sha 7c0fd2bf…5c35＝R549 零漂移复钉〕两体＝写站 {1954:3〔D 0x6f8a5934＋CB 0x6f8a5b21/0x6f8a5b38〕／1958:2〔D 0x6f8a5939＋CB 0x6f8a5bea〕／195c:3〔D 0x6f8a593e＋CB 0x6f8a5bae/0x6f8a5bc9〕}·读站 {1954:1〔D movss 0x6f8a5982〕／1958:2〔D movss 0x6f8a5971/0x6f8a59a9〕／195c:0（唯取址）}·取址站 {1954:1〔CB mov edx 0x6f8a5b0f〕／1958:1〔CB mov edx 0x6f8a5bdb〕／195c:4〔D 0x6f8a5963/0x6f8a599d＋CB 0x6f8a5b9c/0x6f8a5bbc〕}＝soft 原语 byref 传参形（R554 S-BYREF ABI join）＝**邻域盲区扫描：.text imm32 ∈[0x6fbf1900,0x6fbf1970) 恰 91 场/26 值·三槽 imm 场≡dword 场（逐场恒等·零额外形）**＝**三槽零 CRT 初始化 thunk（0x6f019xxx 邻域 thunk 表不含 1954/58/5c）＝纯 BSS 运行期累加器·唯一清底/置值方＝D 枚举前置 [0x6fbb81d4]（0.0f·R549 既档 join）三连写**＝BSS 五槽 {0x6fbf1928/0x6fbf192c/0x6fbf1944/0x6fbb81d4/0x6fbb828c} 文件字节不存在（UNMAPPED-BSS·机器核）＝初值沿 R549 静态初始化函数表 join {0x6fbf192c=0.6f／0x6fbf1928=1.5f／0x6fbf1944=0.4f}＋R554 CRT thunk join {0x6fbb81dc=2.0f／0x6fbb828c=1200.0f}＝CB 消费语境复述（carry14 S-CB join）：字类〔'A'..'Z'〕关系判定≠0→soft_add／==0→soft_sub 入 [0x6fbf1954]；非字类 ≠0→soft_add 入 [0x6fbf1958]／==0→vt+0xec()≥0xc→soft_mul(0.9f) 否则原值→soft_add 入 [0x6fbf195c] =="

SUM_SLOTS = '== S-SLOTROWS 槽站逐行（机械）：1954 {0x6f8a5935(.text)W站 insn@0x6f8a5934 `mov dword ptr [0x6fbf1954], eax`＋0x6f8a5986(.text)R站 insn@0x6f8a5982 `movss xmm0, dword ptr [0x6fbf1954]`＋0x6f8a5b10(.text)ADDR站 insn@0x6f8a5b0f `mov edx, 0x6fbf1954`＋0x6f8a5b21(.text)W站 insn@0x6f8a5b20 `mov dword ptr [0x6fbf1954], eax`＋0x6f8a5b38(.text)W站 insn@0x6f8a5b37 `mov dword ptr [0x6fbf1954], eax`}／1958 {0x6f8a593a(.text)W站 insn@0x6f8a5939 `mov dword ptr [0x6fbf1958], eax`＋0x6f8a5975(.text)R站 insn@0x6f8a5971 `movss xmm0, dword ptr [0x6fbf1958]`＋0x6f8a59ad(.text)R站 insn@0x6f8a59a9 `movss xmm0, dword ptr [0x6fbf1958]`＋0x6f8a5bdb(.text)ADDR站 insn@0x6f8a5bda `mov edx, 0x6fbf1958`＋0x6f8a5beb(.text)W站 insn@0x6f8a5bea `mov dword ptr [0x6fbf1958], eax`}／195c {0x6f8a593f(.text)W站 insn@0x6f8a593e `mov dword ptr [0x6fbf195c], eax`＋0x6f8a5963(.text)ADDR站 insn@0x6f8a5962 `mov edx, 0x6fbf195c`＋0x6f8a599d(.text)ADDR站 insn@0x6f8a599c `mov edx, 0x6fbf195c`＋0x6f8a5b9d(.text)ADDR站 insn@0x6f8a5b9c `mov edx, 0x6fbf195c`＋0x6f8a5bae(.text)W站 insn@0x6f8a5bad `mov dword ptr [0x6fbf195c], eax`＋0x6f8a5bbc(.text)ADDR站 insn@0x6f8a5bbb `mov edx, 0x6fbf195c`＋0x6f8a5bca(.text)W站 insn@0x6f8a5bc9 `mov dword ptr [0x6fbf195c], eax`}'

SUM_JOIN = "== S-JOIN 查库对账（落库历史节原文不回改·本节正引）＝**ChkP-1** R554 沿留⑤交接五件量级钉逐字节复验一致：FUN_6f477ee0 199B/73／FUN_6f677d50 87B/23／FUN_6f6776c0 86B/32／FUN_6f62f7b0 95B/31／CTOR 0x6f045f20 85B/32（五件全库零 own-body＝本刀 SEQ 全录·CTOR extent/sha R554 既钉零漂移）＝**ChkP-2** 交接件 FUN_6f046390『窗钉已落』核真＝R554 S-BYREF 既钉·本刀零重录＝**ChkP-3** REL1/REL2 全库零 own-body（R554『关系判定 ABI·消费时 join』之体闭合）＝**ChkP-4** D/CB/CTXGET 三件复钉零漂移（R549/R554 既钉 sha 逐字节同）＝**ChkP-5** 串锚 'RootAngle'@0x6f995ae0 全库首钉（docs/evidence＋evidence 全树 grep 零命中）；'MaxHeroLevel'/'MaxUnitLevel'〔e0318 行为级既档〕'Misc'〔既档〕＝**ChkP-6** M1 站表 sha 43b0ecb9…0b38 续认＋containment 937 站闭合＝**ChkP-7（读法精化候选）** carry15 S-K3『[arg1+0x2e4..] 值表内查找 0x13』＝本刀 CAL3 机读精化：扫描域为槽 0..计数−2（基址 [ecx+0x2e0]·edx=1 起·末槽为换入源不扫描）·命中即尾元素交换删（返 1）／计数≤1 或未命中返 0；caller 消费语境 carry15 S-K3『K3 传 0x13』不变＝**ChkP-8（新钉 caller 宿主）** CAL4 唯一 E8 站宿主 0x6f62d4f0 与 E9 站 0x6f610deb 宿主＝查库零提及（extent/sha16 随探针 M1_HOSTS 旁证钉·own-body 不转录）=="

SUM_STR = "== S-STR 静态常量／串锚（机器直读）＝.data 已映射 { [0x6fb593d8]=0x3e99999a＝0.3f（CAL1 容差）／[0x6fb5943c]=0x35fa8e3c＝0.01745329238474369＝π/180（C1a 换算）／[0x6fb5940c]=0x3fcccccd＝0.9f（CB 0.9 乘数·R549 join）}＝BSS 五槽 UNMAPPED（初值沿既档 join 见 S-DACC）＝串锚 {'RootAngle'@0x6f995ae0（全库首钉）／'MaxHeroLevel'@0x6f951f34／'MaxUnitLevel'@0x6f951f44／'Misc'@0x6f951b14（既档）}＝CB dword 场恰 1＝0x6f8a5953（D 内 push imm32@0x6f8a5952 的 imm32 域＝CB 唯一引用站·R549 读数一致）＝D dword 场 0＝M1 census dword 0＝与本刀 Bodies 全体 dword 读数一致 =="

BODY = {
    'CAL1': (0x6f477ee0, 0x6f477fa7, 199, 73, '728a579e8387788d46c7c665e7ce5647c1296f9b4919891a081bc00adb686927', 9, '558bec', 5, '558bec', 0x6f477fa7, 'ret_cc9'),
    'CAL2': (0x6f677d50, 0x6f677da7, 87, 23, '1428819241537ed75418001183214b1daddc52a420f35abfff1b45e1823f93bb', 9, '83b9ec', 0, '568bf1', 0x6f677da7, 'ret_cc9'),
    'CAL3': (0x6f6776c0, 0x6f677716, 86, 32, 'a4170293a657ec2d652cdcfe6242bc360100272950ebb2a00823ab18d8c3cc94', 10, '558bec', 8, '568bf1', 0x6f677716, 'ret_cc10'),
    'CAL4': (0x6f62f7b0, 0x6f62f80f, 95, 31, '7c5323b9762f680cfa41b6bc73c766690b16b7657297fa8e7f39788d3b320aa6', 1, '83793c', 5, '558bec', 0x6f62f80f, 'ret_cc1'),
    'CTOR': (0x6f045f20, 0x6f045f75, 85, 32, 'bb13e0a6a9cb76c57176793a90b48ad042ecb955126ba9183f494fc3e4f58335', 11, '558bec', 13, '558bec', 0x6f045f75, 'ret_cc11'),
    'REL1': (0x6f667a20, 0x6f667a39, 25, 8, 'f01613589bb23bf09d263ba8ba5ff472ce1618f4d096126ad9305a818b96758e', 7, '8b81f0', 4, '558bec', 0x6f667a39, 'jmp_tail_cc7'),
    'REL2': (0x6f1c5010, 0x6f1c5031, 33, 14, '6e471139807c597e04d172917818de85d8cdeac93849e0953f989e9edb00fc0e', 15, '558bec', 0, '558bec', 0x6f1c5031, 'ret_cc15'),
    'G1': (0x6f039860, 0x6f03986f, 15, 5, '471085d981fa57807bd1e27fc125d90cc14895e9070df472822583d7de1fc37a', 1, '8b510c', 12, '8b510c', 0x6f03986f, 'ret_cc1'),
    'REL3': (0x6f1c4fe0, 0x6f1c5010, 48, 17, '87fc6674ace8323e37c61c90ae51c42d04383016ed7708d7d1d9195a25f4577c', 0, '558bec', 15, '558bec', 0x6f1c5010, 'ret_seamless_prologue'),
    'D': (0x6f8a58c0, 0x6f8a5aab, 491, 140, '7df4168b59b9b96fd87249331eef444983dac1c6526cd95f643508559bd7b035', 5, '558bec', 0, '558bec', 0x6f8a5aab, 'ret_cc5'),
    'CB': (0x6f8a5ab0, 0x6f8a5bfa, 330, 116, '7c0fd2bfa84fae5787e90e0328714b6f2f8a88b2f1964ae6006d7c94e1155c35', 6, '558bec', 5, 'c70560', 0x6f8a5bfa, 'ret_cc6'),
    'CTXGET': (0x6f667100, 0x6f66717e, 126, 49, '396e2daefbc2cc62d406a4b29de4e69ac7f99318835e606406dd11bbfaee4c23', 2, '538bd9', 9, '558bec', 0x6f66717e, 'ret_cc2'),
}

SEQ = {
    'CAL1': [
        ('0x6f477ee0', '55', 'push', 'ebp'),
        ('0x6f477ee1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f477ee3', '83ec0c', 'sub', 'esp, 0xc'),
        ('0x6f477ee6', '56', 'push', 'esi'),
        ('0x6f477ee7', '57', 'push', 'edi'),
        ('0x6f477ee8', '8bf9', 'mov', 'edi, ecx'),
        ('0x6f477eea', '8b7730', 'mov', 'esi, dword ptr [edi + 0x30]'),
        ('0x6f477eed', '85f6', 'test', 'esi, esi'),
        ('0x6f477eef', '7507', 'jne', '0x6f477ef8'),
        ('0x6f477ef1', 'e8ea0bbcff', 'call', '0x6f038ae0'),
        ('0x6f477ef6', '8bf0', 'mov', 'esi, eax'),
        ('0x6f477ef8', '6a00', 'push', '0'),
        ('0x6f477efa', '8bce', 'mov', 'ecx, esi'),
        ('0x6f477efc', 'e85f6b1f00', 'call', '0x6f66ea60'),
        ('0x6f477f01', '85c0', 'test', 'eax, eax'),
        ('0x6f477f03', '745d', 'je', '0x6f477f62'),
        ('0x6f477f05', '8b86ec010000', 'mov', 'eax, dword ptr [esi + 0x1ec]'),
        ('0x6f477f0b', '85c0', 'test', 'eax, eax'),
        ('0x6f477f0d', '7453', 'je', '0x6f477f62'),
        ('0x6f477f0f', '83787c00', 'cmp', 'dword ptr [eax + 0x7c], 0'),
        ('0x6f477f13', '7e4d', 'jle', '0x6f477f62'),
        ('0x6f477f15', '8b06', 'mov', 'eax, dword ptr [esi]'),
        ('0x6f477f17', '8bce', 'mov', 'ecx, esi'),
        ('0x6f477f19', 'ff90b8000000', 'call', 'dword ptr [eax + 0xb8]'),
        ('0x6f477f1f', '8d4dfc', 'lea', 'ecx, [ebp - 4]'),
        ('0x6f477f22', '51', 'push', 'ecx'),
        ('0x6f477f23', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f477f25', '8b10', 'mov', 'edx, dword ptr [eax]'),
        ('0x6f477f27', 'ff521c', 'call', 'dword ptr [edx + 0x1c]'),
        ('0x6f477f2a', '8d4df4', 'lea', 'ecx, [ebp - 0xc]'),
        ('0x6f477f2d', 'e82e78f9ff', 'call', '0x6f40f760'),
        ('0x6f477f32', '50', 'push', 'eax'),
        ('0x6f477f33', '8d55fc', 'lea', 'edx, [ebp - 4]'),
        ('0x6f477f36', '8d4df8', 'lea', 'ecx, [ebp - 8]'),
        ('0x6f477f39', 'e872a9bdff', 'call', '0x6f0528b0'),
        ('0x6f477f3e', 'f30f1005d893b56f', 'movss', 'xmm0, dword ptr [0x6fb593d8]'),
        ('0x6f477f46', '5f', 'pop', 'edi'),
        ('0x6f477f47', '5e', 'pop', 'esi'),
        ('0x6f477f48', '8b00', 'mov', 'eax, dword ptr [eax]'),
        ('0x6f477f4a', '25ffffff7f', 'and', 'eax, 0x7fffffff'),
        ('0x6f477f4f', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'),
        ('0x6f477f52', 'b800000000', 'mov', 'eax, 0'),
        ('0x6f477f57', '0f2f45fc', 'comiss', 'xmm0, dword ptr [ebp - 4]'),
        ('0x6f477f5b', '0f96c0', 'setbe', 'al'),
        ('0x6f477f5e', '8be5', 'mov', 'esp, ebp'),
        ('0x6f477f60', '5d', 'pop', 'ebp'),
        ('0x6f477f61', 'c3', 'ret', ''),
        ('0x6f477f62', '8b87b4020000', 'mov', 'eax, dword ptr [edi + 0x2b4]'),
        ('0x6f477f68', '8bce', 'mov', 'ecx, esi'),
        ('0x6f477f6a', '8945fc', 'mov', 'dword ptr [ebp - 4], eax'),
        ('0x6f477f6d', '8b87ac020000', 'mov', 'eax, dword ptr [edi + 0x2ac]'),
        ('0x6f477f73', '8945f8', 'mov', 'dword ptr [ebp - 8], eax'),
        ('0x6f477f76', '8b877c020000', 'mov', 'eax, dword ptr [edi + 0x27c]'),
        ('0x6f477f7c', '8945f4', 'mov', 'dword ptr [ebp - 0xc], eax'),
        ('0x6f477f7f', '8d45fc', 'lea', 'eax, [ebp - 4]'),
        ('0x6f477f82', '6a00', 'push', '0'),
        ('0x6f477f84', '50', 'push', 'eax'),
        ('0x6f477f85', '8d45f8', 'lea', 'eax, [ebp - 8]'),
        ('0x6f477f88', '50', 'push', 'eax'),
        ('0x6f477f89', '8d45f4', 'lea', 'eax, [ebp - 0xc]'),
        ('0x6f477f8c', '50', 'push', 'eax'),
        ('0x6f477f8d', '8b06', 'mov', 'eax, dword ptr [esi]'),
        ('0x6f477f8f', 'ff90b8000000', 'call', 'dword ptr [eax + 0xb8]'),
        ('0x6f477f95', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f477f97', 'e8c462bcff', 'call', '0x6f03e260'),
        ('0x6f477f9c', 'f7d8', 'neg', 'eax'),
        ('0x6f477f9e', '5f', 'pop', 'edi'),
        ('0x6f477f9f', '1bc0', 'sbb', 'eax, eax'),
        ('0x6f477fa1', '40', 'inc', 'eax'),
        ('0x6f477fa2', '5e', 'pop', 'esi'),
        ('0x6f477fa3', '8be5', 'mov', 'esp, ebp'),
        ('0x6f477fa5', '5d', 'pop', 'ebp'),
        ('0x6f477fa6', 'c3', 'ret', ''),
    ],
    'CAL2': [
        ('0x6f677d50', '83b9ec01000000', 'cmp', 'dword ptr [ecx + 0x1ec], 0'),
        ('0x6f677d57', '7437', 'je', '0x6f677d90'),
        ('0x6f677d59', 'f30f1081f8020000', 'movss', 'xmm0, dword ptr [ecx + 0x2f8]'),
        ('0x6f677d61', '0f2e81fc020000', 'ucomiss', 'xmm0, dword ptr [ecx + 0x2fc]'),
        ('0x6f677d68', '9f', 'lahf', ''),
        ('0x6f677d69', 'f6c444', 'test', 'ah, 0x44'),
        ('0x6f677d6c', 'b870f2676f', 'mov', 'eax, 0x6f67f270'),
        ('0x6f677d71', '7a05', 'jp', '0x6f677d78'),
        ('0x6f677d73', 'b8e0f1676f', 'mov', 'eax, 0x6f67f1e0'),
        ('0x6f677d78', '51', 'push', 'ecx'),
        ('0x6f677d79', 'c70424000080bf', 'mov', 'dword ptr [esp], 0xbf800000'),
        ('0x6f677d80', 'ba07000000', 'mov', 'edx, 7'),
        ('0x6f677d85', '51', 'push', 'ecx'),
        ('0x6f677d86', '8b4928', 'mov', 'ecx, dword ptr [ecx + 0x28]'),
        ('0x6f677d89', '50', 'push', 'eax'),
        ('0x6f677d8a', 'e8e16fb1ff', 'call', '0x6f18ed70'),
        ('0x6f677d8f', 'c3', 'ret', ''),
        ('0x6f677d90', 'f30f108100030000', 'movss', 'xmm0, dword ptr [ecx + 0x300]'),
        ('0x6f677d98', '51', 'push', 'ecx'),
        ('0x6f677d99', '8b4928', 'mov', 'ecx, dword ptr [ecx + 0x28]'),
        ('0x6f677d9c', 'f30f110424', 'movss', 'dword ptr [esp], xmm0'),
        ('0x6f677da1', 'e8baf1b0ff', 'call', '0x6f186f60'),
        ('0x6f677da6', 'c3', 'ret', ''),
    ],
    'CAL3': [
        ('0x6f6776c0', '55', 'push', 'ebp'),
        ('0x6f6776c1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f6776c3', '56', 'push', 'esi'),
        ('0x6f6776c4', '57', 'push', 'edi'),
        ('0x6f6776c5', '8bf9', 'mov', 'edi, ecx'),
        ('0x6f6776c7', 'ba01000000', 'mov', 'edx, 1'),
        ('0x6f6776cc', '8bb7d8020000', 'mov', 'esi, dword ptr [edi + 0x2d8]'),
        ('0x6f6776d2', '3bf2', 'cmp', 'esi, edx'),
        ('0x6f6776d4', '7616', 'jbe', '0x6f6776ec'),
        ('0x6f6776d6', '8b4d08', 'mov', 'ecx, dword ptr [ebp + 8]'),
        ('0x6f6776d9', '8d87e4020000', 'lea', 'eax, [edi + 0x2e4]'),
        ('0x6f6776df', '90', 'nop', ''),
        ('0x6f6776e0', '3b08', 'cmp', 'ecx, dword ptr [eax]'),
        ('0x6f6776e2', '7410', 'je', '0x6f6776f4'),
        ('0x6f6776e4', '42', 'inc', 'edx'),
        ('0x6f6776e5', '83c004', 'add', 'eax, 4'),
        ('0x6f6776e8', '3bd6', 'cmp', 'edx, esi'),
        ('0x6f6776ea', '72f4', 'jb', '0x6f6776e0'),
        ('0x6f6776ec', '5f', 'pop', 'edi'),
        ('0x6f6776ed', '33c0', 'xor', 'eax, eax'),
        ('0x6f6776ef', '5e', 'pop', 'esi'),
        ('0x6f6776f0', '5d', 'pop', 'ebp'),
        ('0x6f6776f1', 'c20400', 'ret', '4'),
        ('0x6f6776f4', '8d46ff', 'lea', 'eax, [esi - 1]'),
        ('0x6f6776f7', '8987d8020000', 'mov', 'dword ptr [edi + 0x2d8], eax'),
        ('0x6f6776fd', '8b8487e0020000', 'mov', 'eax, dword ptr [edi + eax*4 + 0x2e0]'),
        ('0x6f677704', '898497e0020000', 'mov', 'dword ptr [edi + edx*4 + 0x2e0], eax'),
        ('0x6f67770b', 'b801000000', 'mov', 'eax, 1'),
        ('0x6f677710', '5f', 'pop', 'edi'),
        ('0x6f677711', '5e', 'pop', 'esi'),
        ('0x6f677712', '5d', 'pop', 'ebp'),
        ('0x6f677713', 'c20400', 'ret', '4'),
    ],
    'CAL4': [
        ('0x6f62f7b0', '83793c00', 'cmp', 'dword ptr [ecx + 0x3c], 0'),
        ('0x6f62f7b4', '7f15', 'jg', '0x6f62f7cb'),
        ('0x6f62f7b6', '8b4120', 'mov', 'eax, dword ptr [ecx + 0x20]'),
        ('0x6f62f7b9', 'a900020000', 'test', 'eax, 0x200'),
        ('0x6f62f7be', '750b', 'jne', '0x6f62f7cb'),
        ('0x6f62f7c0', 'a882', 'test', 'al, 0x82'),
        ('0x6f62f7c2', '7407', 'je', '0x6f62f7cb'),
        ('0x6f62f7c4', 'ba01000000', 'mov', 'edx, 1'),
        ('0x6f62f7c9', 'eb02', 'jmp', '0x6f62f7cd'),
        ('0x6f62f7cb', '33d2', 'xor', 'edx, edx'),
        ('0x6f62f7cd', '8b4120', 'mov', 'eax, dword ptr [ecx + 0x20]'),
        ('0x6f62f7d0', 'c1e813', 'shr', 'eax, 0x13'),
        ('0x6f62f7d3', '83e001', 'and', 'eax, 1'),
        ('0x6f62f7d6', '85d2', 'test', 'edx, edx'),
        ('0x6f62f7d8', '7419', 'je', '0x6f62f7f3'),
        ('0x6f62f7da', '85c0', 'test', 'eax, eax'),
        ('0x6f62f7dc', '752e', 'jne', '0x6f62f80c'),
        ('0x6f62f7de', '81492000000800', 'or', 'dword ptr [ecx + 0x20], 0x80000'),
        ('0x6f62f7e5', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f62f7e7', 'ff902c040000', 'call', 'dword ptr [eax + 0x42c]'),
        ('0x6f62f7ed', 'b801000000', 'mov', 'eax, 1'),
        ('0x6f62f7f2', 'c3', 'ret', ''),
        ('0x6f62f7f3', '85c0', 'test', 'eax, eax'),
        ('0x6f62f7f5', '7415', 'je', '0x6f62f80c'),
        ('0x6f62f7f7', '816120fffff7ff', 'and', 'dword ptr [ecx + 0x20], 0xfff7ffff'),
        ('0x6f62f7fe', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f62f800', 'ff9030040000', 'call', 'dword ptr [eax + 0x430]'),
        ('0x6f62f806', 'b801000000', 'mov', 'eax, 1'),
        ('0x6f62f80b', 'c3', 'ret', ''),
        ('0x6f62f80c', '33c0', 'xor', 'eax, eax'),
        ('0x6f62f80e', 'c3', 'ret', ''),
    ],
    'CTOR': [
        ('0x6f045f20', '55', 'push', 'ebp'),
        ('0x6f045f21', '8bec', 'mov', 'ebp, esp'),
        ('0x6f045f23', '56', 'push', 'esi'),
        ('0x6f045f24', '57', 'push', 'edi'),
        ('0x6f045f25', '8bf9', 'mov', 'edi, ecx'),
        ('0x6f045f27', '8b4d0c', 'mov', 'ecx, dword ptr [ebp + 0xc]'),
        ('0x6f045f2a', '8b510c', 'mov', 'edx, dword ptr [ecx + 0xc]'),
        ('0x6f045f2d', '8b4908', 'mov', 'ecx, dword ptr [ecx + 8]'),
        ('0x6f045f30', 'e81b14ffff', 'call', '0x6f037350'),
        ('0x6f045f35', '8b5520', 'mov', 'edx, dword ptr [ebp + 0x20]'),
        ('0x6f045f38', '8bf0', 'mov', 'esi, eax'),
        ('0x6f045f3a', 'b802000000', 'mov', 'eax, 2'),
        ('0x6f045f3f', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f045f41', 'f7461400000080', 'test', 'dword ptr [esi + 0x14], 0x80000000'),
        ('0x6f045f48', '0f45d0', 'cmovne', 'edx, eax'),
        ('0x6f045f4b', '52', 'push', 'edx'),
        ('0x6f045f4c', 'ff7518', 'push', 'dword ptr [ebp + 0x18]'),
        ('0x6f045f4f', 'ff7514', 'push', 'dword ptr [ebp + 0x14]'),
        ('0x6f045f52', 'ff7510', 'push', 'dword ptr [ebp + 0x10]'),
        ('0x6f045f55', 'ff7508', 'push', 'dword ptr [ebp + 8]'),
        ('0x6f045f58', 'e853fbffff', 'call', '0x6f045ab0'),
        ('0x6f045f5d', 'ff751c', 'push', 'dword ptr [ebp + 0x1c]'),
        ('0x6f045f60', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f045f62', 'e829040000', 'call', '0x6f046390'),
        ('0x6f045f67', '8b07', 'mov', 'eax, dword ptr [edi]'),
        ('0x6f045f69', '8bcf', 'mov', 'ecx, edi'),
        ('0x6f045f6b', '56', 'push', 'esi'),
        ('0x6f045f6c', 'ff5018', 'call', 'dword ptr [eax + 0x18]'),
        ('0x6f045f6f', '5f', 'pop', 'edi'),
        ('0x6f045f70', '5e', 'pop', 'esi'),
        ('0x6f045f71', '5d', 'pop', 'ebp'),
        ('0x6f045f72', 'c21c00', 'ret', '0x1c'),
    ],
    'REL1': [
        ('0x6f667a20', '8b81f0010000', 'mov', 'eax, dword ptr [ecx + 0x1f0]'),
        ('0x6f667a26', '85c0', 'test', 'eax, eax'),
        ('0x6f667a28', '740a', 'je', '0x6f667a34'),
        ('0x6f667a2a', '8d486c', 'lea', 'ecx, [eax + 0x6c]'),
        ('0x6f667a2d', 'e82e1e9dff', 'call', '0x6f039860'),
        ('0x6f667a32', '40', 'inc', 'eax'),
        ('0x6f667a33', 'c3', 'ret', ''),
        ('0x6f667a34', 'e9c7f6ffff', 'jmp', '0x6f667100'),
    ],
    'REL2': [
        ('0x6f1c5010', '55', 'push', 'ebp'),
        ('0x6f1c5011', '8bec', 'mov', 'ebp, esp'),
        ('0x6f1c5013', '56', 'push', 'esi'),
        ('0x6f1c5014', '8bf1', 'mov', 'esi, ecx'),
        ('0x6f1c5016', '8b4d0c', 'mov', 'ecx, dword ptr [ebp + 0xc]'),
        ('0x6f1c5019', '8b01', 'mov', 'eax, dword ptr [ecx]'),
        ('0x6f1c501b', 'ff90ec000000', 'call', 'dword ptr [eax + 0xec]'),
        ('0x6f1c5021', '50', 'push', 'eax'),
        ('0x6f1c5022', 'ff7508', 'push', 'dword ptr [ebp + 8]'),
        ('0x6f1c5025', '8bce', 'mov', 'ecx, esi'),
        ('0x6f1c5027', 'e8b4ffffff', 'call', '0x6f1c4fe0'),
        ('0x6f1c502c', '5e', 'pop', 'esi'),
        ('0x6f1c502d', '5d', 'pop', 'ebp'),
        ('0x6f1c502e', 'c20800', 'ret', '8'),
    ],
    'G1': [
        ('0x6f039860', '8b510c', 'mov', 'edx, dword ptr [ecx + 0xc]'),
        ('0x6f039863', '8b4908', 'mov', 'ecx, dword ptr [ecx + 8]'),
        ('0x6f039866', 'e8e5daffff', 'call', '0x6f037350'),
        ('0x6f03986b', '8b4078', 'mov', 'eax, dword ptr [eax + 0x78]'),
        ('0x6f03986e', 'c3', 'ret', ''),
    ],
    'REL3': [
        ('0x6f1c4fe0', '55', 'push', 'ebp'),
        ('0x6f1c4fe1', '8bec', 'mov', 'ebp, esp'),
        ('0x6f1c4fe3', 'ff7508', 'push', 'dword ptr [ebp + 8]'),
        ('0x6f1c4fe6', 'e845e3ffff', 'call', '0x6f1c3330'),
        ('0x6f1c4feb', '8bc8', 'mov', 'ecx, eax'),
        ('0x6f1c4fed', 'e81e8e0700', 'call', '0x6f23de10'),
        ('0x6f1c4ff2', '8d4838', 'lea', 'ecx, [eax + 0x38]'),
        ('0x6f1c4ff5', 'e86648e7ff', 'call', '0x6f039860'),
        ('0x6f1c4ffa', '8b4d0c', 'mov', 'ecx, dword ptr [ebp + 0xc]'),
        ('0x6f1c4ffd', 'ba01000000', 'mov', 'edx, 1'),
        ('0x6f1c5002', 'd3e2', 'shl', 'edx, cl'),
        ('0x6f1c5004', '23c2', 'and', 'eax, edx'),
        ('0x6f1c5006', 'f7d8', 'neg', 'eax'),
        ('0x6f1c5008', '1bc0', 'sbb', 'eax, eax'),
        ('0x6f1c500a', 'f7d8', 'neg', 'eax'),
        ('0x6f1c500c', '5d', 'pop', 'ebp'),
        ('0x6f1c500d', 'c20800', 'ret', '8'),
    ],
}

RETS = {
    'CAL1': [['0x6f477f61', ''], ['0x6f477fa6', '']],
    'CAL2': [['0x6f677d8f', ''], ['0x6f677da6', '']],
    'CAL3': [['0x6f6776f1', '4'], ['0x6f677713', '4']],
    'CAL4': [['0x6f62f7f2', ''], ['0x6f62f80b', ''], ['0x6f62f80e', '']],
    'CTOR': [['0x6f045f72', '0x1c']],
    'REL1': [['0x6f667a33', '']],
    'REL2': [['0x6f1c502e', '8']],
    'G1': [['0x6f03986e', '']],
    'REL3': [['0x6f1c500d', '8']],
    'D': [['0x6f8a5a8e', ''], ['0x6f8a5aaa', '']],
    'CB': [['0x6f8a5b2d', ''], ['0x6f8a5b44', ''], ['0x6f8a5bba', ''], ['0x6f8a5bd6', ''], ['0x6f8a5bf9', '']],
    'CTXGET': [['0x6f667172', ''], ['0x6f66717d', '']],
}
CALLS = {
    'CAL1': [['0x6f477ef1', 'call', '0x6f038ae0'], ['0x6f477efc', 'call', '0x6f66ea60'], ['0x6f477f2d', 'call', '0x6f40f760'], ['0x6f477f39', 'call', '0x6f0528b0'], ['0x6f477f97', 'call', '0x6f03e260']],
    'CAL2': [['0x6f677d8a', 'call', '0x6f18ed70'], ['0x6f677da1', 'call', '0x6f186f60']],
    'CAL3': [],
    'CAL4': [],
    'CTOR': [['0x6f045f30', 'call', '0x6f037350'], ['0x6f045f58', 'call', '0x6f045ab0'], ['0x6f045f62', 'call', '0x6f046390']],
    'REL1': [['0x6f667a2d', 'call', '0x6f039860'], ['0x6f667a34', 'jmp', '0x6f667100']],
    'REL2': [['0x6f1c5027', 'call', '0x6f1c4fe0']],
    'G1': [['0x6f039866', 'call', '0x6f037350']],
    'REL3': [['0x6f1c4fe6', 'call', '0x6f1c3330'], ['0x6f1c4fed', 'call', '0x6f23de10'], ['0x6f1c4ff5', 'call', '0x6f039860']],
    'D': [['0x6f8a58ff', 'call', '0x6f044150'], ['0x6f8a5920', 'call', '0x6f044150'], ['0x6f8a5957', 'call', '0x6f661060'], ['0x6f8a596c', 'call', '0x6f0527e0'], ['0x6f8a59a4', 'call', '0x6f0527e0'], ['0x6f8a59d1', 'call', '0x6f044150'], ['0x6f8a59da', 'call', '0x6f597800'], ['0x6f8a59ed', 'call', '0x6f038ae0'], ['0x6f8a5a1b', 'call', '0x6f398ff0'], ['0x6f8a5a41', 'call', '0x6f044150'], ['0x6f8a5a4a', 'call', '0x6f5a41e0'], ['0x6f8a5a56', 'call', '0x6f038ae0']],
    'CB': [['0x6f8a5ad9', 'call', '0x6f398ff0'], ['0x6f8a5ae1', 'call', '0x6f667a20'], ['0x6f8a5aeb', 'call', '0x6f053b90'], ['0x6f8a5af5', 'call', '0x6f0527e0'], ['0x6f8a5b02', 'call', '0x6f1c5010'], ['0x6f8a5b17', 'call', '0x6f0528b0'], ['0x6f8a5b2e', 'call', '0x6f0529d0'], ['0x6f8a5b49', 'call', '0x6f398ff0'], ['0x6f8a5b51', 'call', '0x6f667a20'], ['0x6f8a5b5b', 'call', '0x6f053b90'], ['0x6f8a5b65', 'call', '0x6f0527e0'], ['0x6f8a5b72', 'call', '0x6f1c5010'], ['0x6f8a5b96', 'call', '0x6f0527e0'], ['0x6f8a5ba4', 'call', '0x6f0529d0'], ['0x6f8a5bc0', 'call', '0x6f0529d0'], ['0x6f8a5be3', 'call', '0x6f0529d0']],
    'CTXGET': [['0x6f667108', 'call', '0x6f661c70'], ['0x6f667117', 'call', '0x6f61be20'], ['0x6f66711f', 'call', '0x6f46f440'], ['0x6f667164', 'call', '0x6f02a380']],
}
ICALLS = {
    'CAL1': [['0x6f477f19', 'call', 'dword ptr [eax + 0xb8]'], ['0x6f477f27', 'call', 'dword ptr [edx + 0x1c]'], ['0x6f477f8f', 'call', 'dword ptr [eax + 0xb8]']],
    'CAL2': [],
    'CAL3': [],
    'CAL4': [['0x6f62f7e7', 'call', 'dword ptr [eax + 0x42c]'], ['0x6f62f800', 'call', 'dword ptr [eax + 0x430]']],
    'CTOR': [['0x6f045f6c', 'call', 'dword ptr [eax + 0x18]']],
    'REL1': [],
    'REL2': [['0x6f1c501b', 'call', 'dword ptr [eax + 0xec]']],
    'G1': [],
    'REL3': [],
    'D': [['0x6f8a5a7d', 'call', 'dword ptr [eax]']],
    'CB': [['0x6f8a5b7f', 'call', 'dword ptr [eax + 0xec]']],
    'CTXGET': [['0x6f66712e', 'call', 'dword ptr [edx + 0x36c]']],
}

CENSUS = {
    'CAL1': [('0x6f47b903', 'E8'), ('0x6f47fafc', 'E8')],
    'CAL2': [('0x6f3eee3a', 'E8'), ('0x6f4799f5', 'E8'), ('0x6f47cc81', 'E8'), ('0x6f47feee', 'E8'), ('0x6f4f04ea', 'E8'), ('0x6f654200', 'E8'), ('0x6f654213', 'E8'), ('0x6f660a19', 'E8'), ('0x6f66d615', 'E8'), ('0x6f66d628', 'E8'), ('0x6f673cc8', 'E8')],
    'CAL3': [('0x6f1da5ab', 'E8'), ('0x6f3db3ed', 'E8'), ('0x6f3dd277', 'E8'), ('0x6f3e4e76', 'E8'), ('0x6f3ea418', 'E8'), ('0x6f3ea460', 'E8'), ('0x6f3eda58', 'E8'), ('0x6f3edada', 'E8'), ('0x6f40075b', 'E8'), ('0x6f404f73', 'E8'), ('0x6f40536a', 'E8'), ('0x6f408ecd', 'E8'), ('0x6f408f86', 'E8'), ('0x6f419576', 'E8'), ('0x6f41e133', 'E8'), ('0x6f4799fe', 'E8'), ('0x6f47a787', 'E8'), ('0x6f47bc50', 'E8'), ('0x6f47fea5', 'E8'), ('0x6f4ab32a', 'E8'), ('0x6f4aea7d', 'E8'), ('0x6f4af3a3', 'E8'), ('0x6f4af3d3', 'E8'), ('0x6f4afea7', 'E8'), ('0x6f4affe1', 'E8'), ('0x6f4c5513', 'E8'), ('0x6f4ed16d', 'E8'), ('0x6f4ed725', 'E8'), ('0x6f4ed73e', 'E8'), ('0x6f52749f', 'E8'), ('0x6f5274bd', 'E8'), ('0x6f53e898', 'E8'), ('0x6f5495cd', 'E8'), ('0x6f5495d5', 'E8'), ('0x6f562e70', 'E8'), ('0x6f562eb0', 'E8'), ('0x6f5709d3', 'E8'), ('0x6f570f59', 'E8'), ('0x6f5710f9', 'E8'), ('0x6f571153', 'E8'), ('0x6f571183', 'E8'), ('0x6f57211b', 'E8'), ('0x6f57223b', 'E8'), ('0x6f586f21', 'E8'), ('0x6f5872db', 'E8'), ('0x6f59122b', 'E8'), ('0x6f5afe38', 'E8'), ('0x6f5b377a', 'E8'), ('0x6f5b40dd', 'E8'), ('0x6f5b6d6a', 'E8'), ('0x6f5b954d', 'E8'), ('0x6f5bbe21', 'E8'), ('0x6f5bc3e8', 'E8'), ('0x6f5cd490', 'E8'), ('0x6f5cd75f', 'E8'), ('0x6f5d6bee', 'E8'), ('0x6f6147fc', 'E8'), ('0x6f61f95b', 'E8'), ('0x6f64c685', 'E8'), ('0x6f64c80b', 'E8'), ('0x6f64c86c', 'E8'), ('0x6f656ec4', 'E8'), ('0x6f677025', 'E8'), ('0x6f677fe0', 'E8'), ('0x6f67e9ec', 'E8')],
    'CAL4': [('0x6f62d4f0', 'E8'), ('0x6f610deb', 'E9'), ('0x6f610f20', 'E9'), ('0x6f610f40', 'E9'), ('0x6f6111b0', 'E9'), ('0x6f613bfb', 'E9'), ('0x6f613ce0', 'E9'), ('0x6f6147db', 'E9')],
    'CTOR': [('0x6f03eea2', 'E8')],
    'REL1': [('0x6f1f583c', 'E8'), ('0x6f22d705', 'E8'), ('0x6f23df76', 'E8'), ('0x6f23e411', 'E8'), ('0x6f23e4dd', 'E8'), ('0x6f34ffef', 'E8'), ('0x6f391d2e', 'E8'), ('0x6f3a9b10', 'E8'), ('0x6f3ac950', 'E8'), ('0x6f3b4305', 'E8'), ('0x6f3b4895', 'E8'), ('0x6f3b9093', 'E8'), ('0x6f3bc175', 'E8'), ('0x6f3bd5c3', 'E8'), ('0x6f3dc2a5', 'E8'), ('0x6f3dc3cb', 'E8'), ('0x6f3f8627', 'E8'), ('0x6f3f8687', 'E8'), ('0x6f3fb093', 'E8'), ('0x6f3fb263', 'E8'), ('0x6f404773', 'E8'), ('0x6f404943', 'E8'), ('0x6f40f616', 'E8'), ('0x6f413dd1', 'E8'), ('0x6f413f00', 'E8'), ('0x6f413f9e', 'E8'), ('0x6f47a334', 'E8'), ('0x6f4801b5', 'E8'), ('0x6f480938', 'E8'), ('0x6f49b4db', 'E8'), ('0x6f4a55ff', 'E8'), ('0x6f4a560b', 'E8'), ('0x6f4a5621', 'E8'), ('0x6f4a562a', 'E8'), ('0x6f4abd8b', 'E8'), ('0x6f4afd0f', 'E8'), ('0x6f5309db', 'E8'), ('0x6f5e561a', 'E8'), ('0x6f5edf3a', 'E8'), ('0x6f5f1bdb', 'E8'), ('0x6f61ff7c', 'E8'), ('0x6f631683', 'E8'), ('0x6f66718b', 'E8'), ('0x6f88ffe8', 'E8'), ('0x6f88fffb', 'E8'), ('0x6f8a5ae1', 'E8'), ('0x6f8a5b51', 'E8'), ('0x6f1e28c0', 'E9'), ('0x6f1e6260', 'E9')],
    'REL2': [('0x6f365162', 'E8'), ('0x6f36518c', 'E8'), ('0x6f3651ff', 'E8'), ('0x6f36522e', 'E8'), ('0x6f366c79', 'E8'), ('0x6f3777f6', 'E8'), ('0x6f377806', 'E8'), ('0x6f3a6091', 'E8'), ('0x6f3a609f', 'E8'), ('0x6f66e63f', 'E8'), ('0x6f66e83e', 'E8'), ('0x6f66e87f', 'E8'), ('0x6f8a0ee4', 'E8'), ('0x6f8a4334', 'E8'), ('0x6f8a5b02', 'E8'), ('0x6f8a5b72', 'E8'), ('0x6f8a8b32', 'E8')],
    'G1': [('0x6f1bf7f8', 'E8'), ('0x6f1c3325', 'E8'), ('0x6f1c3371', 'E8'), ('0x6f1c33f5', 'E8'), ('0x6f1c3435', 'E8'), ('0x6f1c347f', 'E8'), ('0x6f1c349f', 'E8'), ('0x6f1c34d8', 'E8'), ('0x6f1c3515', 'E8'), ('0x6f1c3545', 'E8'), ('0x6f1c3b09', 'E8'), ('0x6f1c3b39', 'E8'), ('0x6f1c4f4e', 'E8'), ('0x6f1c4fb6', 'E8'), ('0x6f1c4ff5', 'E8'), ('0x6f1c76b9', 'E8'), ('0x6f1c7d75', 'E8'), ('0x6f1c7e48', 'E8'), ('0x6f1c7fb6', 'E8'), ('0x6f1c81b8', 'E8'), ('0x6f1c9ea6', 'E8'), ('0x6f1c9ee5', 'E8'), ('0x6f1ca6e6', 'E8'), ('0x6f1ca725', 'E8'), ('0x6f1cc3b1', 'E8'), ('0x6f1cc7a6', 'E8'), ('0x6f1cc7fd', 'E8'), ('0x6f1cce99', 'E8'), ('0x6f1cceaf', 'E8'), ('0x6f1ccf48', 'E8'), ('0x6f1ccfa6', 'E8'), ('0x6f1ccfe5', 'E8'), ('0x6f1cd036', 'E8'), ('0x6f1cd075', 'E8'), ('0x6f1ce07e', 'E8'), ('0x6f1df121', 'E8'), ('0x6f1e3c84', 'E8'), ('0x6f1e40a8', 'E8'), ('0x6f1e8072', 'E8'), ('0x6f1e80c2', 'E8'), ('0x6f1e855e', 'E8'), ('0x6f207844', 'E8'), ('0x6f2078b6', 'E8'), ('0x6f2078d6', 'E8'), ('0x6f209bfa', 'E8'), ('0x6f209c07', 'E8'), ('0x6f209c20', 'E8'), ('0x6f209c44', 'E8'), ('0x6f209e19', 'E8'), ('0x6f211323', 'E8'), ('0x6f2113e1', 'E8'), ('0x6f212222', 'E8'), ('0x6f218eb9', 'E8'), ('0x6f21cd56', 'E8'), ('0x6f21cd86', 'E8'), ('0x6f226e4f', 'E8'), ('0x6f226e5f', 'E8'), ('0x6f226e76', 'E8'), ('0x6f226ea2', 'E8'), ('0x6f227059', 'E8'), ('0x6f233e23', 'E8'), ('0x6f233ebb', 'E8'), ('0x6f2344f1', 'E8'), ('0x6f2346a5', 'E8'), ('0x6f23dace', 'E8'), ('0x6f23daee', 'E8'), ('0x6f23dbcb', 'E8'), ('0x6f23dcbc', 'E8'), ('0x6f23dd30', 'E8'), ('0x6f247cea', 'E8'), ('0x6f247cf7', 'E8'), ('0x6f247d33', 'E8'), ('0x6f248083', 'E8'), ('0x6f248726', 'E8'), ('0x6f248746', 'E8'), ('0x6f248766', 'E8'), ('0x6f248af9', 'E8'), ('0x6f249152', 'E8'), ('0x6f2491b2', 'E8'), ('0x6f24a446', 'E8'), ('0x6f24a466', 'E8'), ('0x6f24a486', 'E8'), ('0x6f24a7e4', 'E8'), ('0x6f24bf0e', 'E8'), ('0x6f24bf21', 'E8'), ('0x6f24bf40', 'E8'), ('0x6f24d7d4', 'E8'), ('0x6f24d80d', 'E8'), ('0x6f24d8c4', 'E8'), ('0x6f25126e', 'E8'), ('0x6f251281', 'E8'), ('0x6f25ed4f', 'E8'), ('0x6f25f14d', 'E8'), ('0x6f264936', 'E8'), ('0x6f266264', 'E8'), ('0x6f26776e', 'E8'), ('0x6f268521', 'E8'), ('0x6f268533', 'E8'), ('0x6f278be2', 'E8'), ('0x6f278bee', 'E8'), ('0x6f279197', 'E8'), ('0x6f27c029', 'E8'), ('0x6f280430', 'E8'), ('0x6f280c8a', 'E8'), ('0x6f280d09', 'E8'), ('0x6f2832d4', 'E8'), ('0x6f2c28a3', 'E8'), ('0x6f2c2b24', 'E8'), ('0x6f2c3d79', 'E8'), ('0x6f2dddf8', 'E8'), ('0x6f2eb132', 'E8'), ('0x6f2eb27a', 'E8'), ('0x6f2eb448', 'E8'), ('0x6f30dc1e', 'E8'), ('0x6f30e47c', 'E8'), ('0x6f322cec', 'E8'), ('0x6f322d0f', 'E8'), ('0x6f322d41', 'E8'), ('0x6f32df59', 'E8'), ('0x6f32df68', 'E8'), ('0x6f34f6f4', 'E8'), ('0x6f34ff4f', 'E8'), ('0x6f350b11', 'E8'), ('0x6f351604', 'E8'), ('0x6f351822', 'E8'), ('0x6f36195d', 'E8'), ('0x6f37f30e', 'E8'), ('0x6f37f33a', 'E8'), ('0x6f38dbd6', 'E8'), ('0x6f38dceb', 'E8'), ('0x6f38dd04', 'E8'), ('0x6f38dd1d', 'E8'), ('0x6f38dd36', 'E8'), ('0x6f398649', 'E8'), ('0x6f398e64', 'E8'), ('0x6f398e71', 'E8'), ('0x6f399519', 'E8'), ('0x6f3a0774', 'E8'), ('0x6f3a5879', 'E8'), ('0x6f3a58dc', 'E8'), ('0x6f3a9056', 'E8'), ('0x6f3a909c', 'E8'), ('0x6f3a910f', 'E8'), ('0x6f3a9378', 'E8'), ('0x6f3a9489', 'E8'), ('0x6f3aa9e6', 'E8'), ('0x6f3aaa10', 'E8'), ('0x6f3ac387', 'E8'), ('0x6f3ac3f1', 'E8'), ('0x6f3b0e2c', 'E8'), ('0x6f3b0e4f', 'E8'), ('0x6f3b158c', 'E8'), ('0x6f3b15af', 'E8'), ('0x6f3b2aac', 'E8'), ('0x6f3b2afe', 'E8'), ('0x6f3b2b50', 'E8'), ('0x6f3b2bef', 'E8'), ('0x6f3b398c', 'E8'), ('0x6f3b66e2', 'E8'), ('0x6f3b67c4', 'E8'), ('0x6f3b6af4', 'E8'), ('0x6f3b7b0c', 'E8'), ('0x6f3b7c1e', 'E8'), ('0x6f3b7d2b', 'E8'), ('0x6f3b7d3e', 'E8'), ('0x6f3b885c', 'E8'), ('0x6f3bafb5', 'E8'), ('0x6f3bd8ac', 'E8'), ('0x6f3bd8c2', 'E8'), ('0x6f3bd906', 'E8'), ('0x6f3bd91a', 'E8'), ('0x6f3be653', 'E8'), ('0x6f3be6c2', 'E8'), ('0x6f3be779', 'E8'), ('0x6f3bebac', 'E8'), ('0x6f3c165d', 'E8'), ('0x6f3c1681', 'E8'), ('0x6f3d853e', 'E8'), ('0x6f3d855e', 'E8'), ('0x6f3d8589', 'E8'), ('0x6f3dc221', 'E8'), ('0x6f3dc715', 'E8'), ('0x6f3dc749', 'E8'), ('0x6f3dc7c0', 'E8'), ('0x6f3dc7f7', 'E8'), ('0x6f3dc837', 'E8'), ('0x6f3dc871', 'E8'), ('0x6f3dc8e7', 'E8'), ('0x6f3dc91e', 'E8'), ('0x6f3dc99a', 'E8'), ('0x6f3dc9c9', 'E8'), ('0x6f3dca5b', 'E8'), ('0x6f3dcaad', 'E8'), ('0x6f3dcada', 'E8'), ('0x6f3dcb5d', 'E8'), ('0x6f3dcb97', 'E8'), ('0x6f3dcbf7', 'E8'), ('0x6f3dcc2b', 'E8'), ('0x6f3dcc93', 'E8'), ('0x6f3dd9d6', 'E8'), ('0x6f3e149d', 'E8'), ('0x6f3e14d7', 'E8'), ('0x6f3e553d', 'E8'), ('0x6f3ebd72', 'E8'), ('0x6f3ebdab', 'E8'), ('0x6f3eefca', 'E8'), ('0x6f3fc586', 'E8'), ('0x6f3fc5d6', 'E8'), ('0x6f3fc6d6', 'E8'), ('0x6f3fc8b1', 'E8'), ('0x6f40a9a1', 'E8'), ('0x6f40a9c0', 'E8'), ('0x6f4182dc', 'E8'), ('0x6f418373', 'E8'), ('0x6f4d2594', 'E8'), ('0x6f4f00c1', 'E8'), ('0x6f4fa4b8', 'E8'), ('0x6f4fbcd3', 'E8'), ('0x6f4fbea3', 'E8'), ('0x6f507705', 'E8'), ('0x6f508423', 'E8'), ('0x6f509d14', 'E8'), ('0x6f50a01a', 'E8'), ('0x6f50a49e', 'E8'), ('0x6f50a4aa', 'E8'), ('0x6f50ab49', 'E8'), ('0x6f50ac4f', 'E8'), ('0x6f50ac76', 'E8'), ('0x6f50ac88', 'E8'), ('0x6f50acb3', 'E8'), ('0x6f50acd3', 'E8'), ('0x6f50b049', 'E8'), ('0x6f50b0e0', 'E8'), ('0x6f50b169', 'E8'), ('0x6f50b1f3', 'E8'), ('0x6f50b219', 'E8'), ('0x6f50b2b4', 'E8'), ('0x6f50b2c1', 'E8'), ('0x6f50b334', 'E8'), ('0x6f50b341', 'E8'), ('0x6f50b3d9', 'E8'), ('0x6f50b4e4', 'E8'), ('0x6f50b51d', 'E8'), ('0x6f50b689', 'E8'), ('0x6f50bc34', 'E8'), ('0x6f50d9a0', 'E8'), ('0x6f50d9f9', 'E8'), ('0x6f50dd55', 'E8'), ('0x6f50dd6e', 'E8'), ('0x6f50dd80', 'E8'), ('0x6f50de4b', 'E8'), ('0x6f50df5e', 'E8'), ('0x6f50df7b', 'E8'), ('0x6f526609', 'E8'), ('0x6f526623', 'E8'), ('0x6f526b71', 'E8'), ('0x6f526b8b', 'E8'), ('0x6f526efa', 'E8'), ('0x6f526f2e', 'E8'), ('0x6f526fd2', 'E8'), ('0x6f526fff', 'E8'), ('0x6f54d58e', 'E8'), ('0x6f54d5b0', 'E8'), ('0x6f5638d3', 'E8'), ('0x6f56397b', 'E8'), ('0x6f5639a6', 'E8'), ('0x6f563d91', 'E8'), ('0x6f5683a9', 'E8'), ('0x6f58b906', 'E8'), ('0x6f5dda2a', 'E8'), ('0x6f5dfe2b', 'E8'), ('0x6f5dfedf', 'E8'), ('0x6f5f059b', 'E8'), ('0x6f609e1e', 'E8'), ('0x6f613b7a', 'E8'), ('0x6f621382', 'E8'), ('0x6f625c0a', 'E8'), ('0x6f6269cf', 'E8'), ('0x6f62d1be', 'E8'), ('0x6f63208d', 'E8'), ('0x6f64c5b8', 'E8'), ('0x6f64ca0e', 'E8'), ('0x6f64ca2b', 'E8'), ('0x6f64cf63', 'E8'), ('0x6f64e7a1', 'E8'), ('0x6f651186', 'E8'), ('0x6f6511a2', 'E8'), ('0x6f65167b', 'E8'), ('0x6f6527e9', 'E8'), ('0x6f652812', 'E8'), ('0x6f652d40', 'E8'), ('0x6f652d5a', 'E8'), ('0x6f652dd7', 'E8'), ('0x6f652df1', 'E8'), ('0x6f6535ab', 'E8'), ('0x6f656e5c', 'E8'), ('0x6f656e76', 'E8'), ('0x6f65a4c2', 'E8'), ('0x6f65a4df', 'E8'), ('0x6f65aa65', 'E8'), ('0x6f666aa3', 'E8'), ('0x6f66781d', 'E8'), ('0x6f66782d', 'E8'), ('0x6f667a2d', 'E8'), ('0x6f669023', 'E8'), ('0x6f66b75a', 'E8'), ('0x6f66d6b4', 'E8'), ('0x6f66e732', 'E8'), ('0x6f66e8c9', 'E8'), ('0x6f66e978', 'E8'), ('0x6f66ea18', 'E8'), ('0x6f677f8b', 'E8'), ('0x6f677fa5', 'E8'), ('0x6f67a592', 'E8'), ('0x6f67b701', 'E8'), ('0x6f67b71b', 'E8'), ('0x6f67b786', 'E8'), ('0x6f67b7a0', 'E8'), ('0x6f67b7fb', 'E8'), ('0x6f68eeef', 'E8'), ('0x6f68eefa', 'E8'), ('0x6f88fe90', 'E8'), ('0x6f89083e', 'E8'), ('0x6f89089e', 'E8'), ('0x6f89ac40', 'E8'), ('0x6f89ae9b', 'E8'), ('0x6f1be6f0', 'E9'), ('0x6f1c3303', 'E9'), ('0x6f1c33d3', 'E9'), ('0x6f1c3413', 'E9'), ('0x6f1c3456', 'E9'), ('0x6f1c34b6', 'E9'), ('0x6f1c34f3', 'E9'), ('0x6f1c3523', 'E9'), ('0x6f1c4fa6', 'E9'), ('0x6f1e00d3', 'E9'), ('0x6f1e2b55', 'E9'), ('0x6f1e8188', 'E9'), ('0x6f1e84c5', 'E9'), ('0x6f1f1ef3', 'E9'), ('0x6f215596', 'E9'), ('0x6f232226', 'E9'), ('0x6f247d26', 'E9'), ('0x6f2487a6', 'E9'), ('0x6f2487b6', 'E9'), ('0x6f249326', 'E9'), ('0x6f24a4a6', 'E9'), ('0x6f24a4b6', 'E9'), ('0x6f350ade', 'E9'), ('0x6f4bb0d6', 'E9'), ('0x6f4fbd66', 'E9'), ('0x6f5df776', 'E9')],
    'REL3': [('0x6f1c5027', 'E8'), ('0x6f1c5060', 'E8'), ('0x6f2113a1', 'E8'), ('0x6f2113be', 'E8'), ('0x6f21cc19', 'E8'), ('0x6f25124a', 'E8'), ('0x6f25125f', 'E8'), ('0x6f26fa8d', 'E8'), ('0x6f271995', 'E8'), ('0x6f2747b3', 'E8'), ('0x6f31f134', 'E8'), ('0x6f31f141', 'E8'), ('0x6f31f175', 'E8'), ('0x6f375bd3', 'E8'), ('0x6f375be1', 'E8'), ('0x6f37a4ec', 'E8'), ('0x6f37a507', 'E8'), ('0x6f37cc63', 'E8'), ('0x6f3a1856', 'E8'), ('0x6f3a1864', 'E8'), ('0x6f3bd95b', 'E8'), ('0x6f56f9df', 'E8'), ('0x6f5ea221', 'E8'), ('0x6f66e61f', 'E8'), ('0x6f66e85f', 'E8'), ('0x6f68a6f1', 'E8'), ('0x6f6af96b', 'E8'), ('0x6f89aebe', 'E8')],
    'D': [('0x6f8acb9d', 'E8')],
    'CB': [],
    'CTXGET': [('0x6f22d6e6', 'E8'), ('0x6f391c9f', 'E8'), ('0x6f391cd9', 'E8'), ('0x6f3d8a55', 'E8'), ('0x6f3d8dc5', 'E8'), ('0x6f3d8f55', 'E8'), ('0x6f3d907d', 'E8'), ('0x6f4d22b8', 'E8'), ('0x6f5e31b9', 'E8'), ('0x6f89ac57', 'E8'), ('0x6f89aeaf', 'E8'), ('0x6f1e6269', 'E9'), ('0x6f667a34', 'E9')],
    'M1': [('0x6f1d9ff2', 'E8'), ('0x6f1da632', 'E8'), ('0x6f1dd988', 'E8'), ('0x6f1df1f4', 'E8'), ('0x6f1e5f34', 'E8'), ('0x6f1e6446', 'E8'), ('0x6f1e64ec', 'E8'), ('0x6f1e6586', 'E8'), ('0x6f1e7385', 'E8'), ('0x6f1f2d62', 'E8'), ('0x6f1f2fe2', 'E8'), ('0x6f1f5d52', 'E8'), ('0x6f1f7190', 'E8'), ('0x6f1f7b22', 'E8'), ('0x6f1fa534', 'E8'), ('0x6f1fa872', 'E8'), ('0x6f1fa8c2', 'E8'), ('0x6f1fa9e5', 'E8'), ('0x6f1faa25', 'E8'), ('0x6f1fae67', 'E8'), ('0x6f1faec7', 'E8'), ('0x6f1faf32', 'E8'), ('0x6f1fafc0', 'E8'), ('0x6f1fb0d4', 'E8'), ('0x6f1fb5b2', 'E8'), ('0x6f1fb772', 'E8'), ('0x6f1fb7bc', 'E8'), ('0x6f1fb80c', 'E8'), ('0x6f1fb857', 'E8'), ('0x6f1fb892', 'E8'), ('0x6f350984', 'E8'), ('0x6f35099d', 'E8'), ('0x6f37625c', 'E8'), ('0x6f391c10', 'E8'), ('0x6f39a275', 'E8'), ('0x6f3a1b29', 'E8'), ('0x6f3a780b', 'E8'), ('0x6f3a9ee6', 'E8'), ('0x6f3a9efe', 'E8'), ('0x6f3a9f73', 'E8'), ('0x6f3a9fda', 'E8'), ('0x6f3aa026', 'E8'), ('0x6f3aa074', 'E8'), ('0x6f3aa0c2', 'E8'), ('0x6f3aa105', 'E8'), ('0x6f3aa384', 'E8'), ('0x6f3aa474', 'E8'), ('0x6f3aadec', 'E8'), ('0x6f3ab257', 'E8'), ('0x6f3ab279', 'E8'), ('0x6f3abb9a', 'E8'), ('0x6f3ad185', 'E8'), ('0x6f3ad1ce', 'E8'), ('0x6f3ad22d', 'E8'), ('0x6f3ad276', 'E8'), ('0x6f3ad2c1', 'E8'), ('0x6f3ad30c', 'E8'), ('0x6f3ad34c', 'E8'), ('0x6f3aef76', 'E8'), ('0x6f3b380f', 'E8'), ('0x6f3b4216', 'E8'), ('0x6f3b571a', 'E8'), ('0x6f3b8f6e', 'E8'), ('0x6f3b95ed', 'E8'), ('0x6f3bcff8', 'E8'), ('0x6f3bd306', 'E8'), ('0x6f3d7cae', 'E8'), ('0x6f3d7cc6', 'E8'), ('0x6f3d7cdd', 'E8'), ('0x6f3d9287', 'E8'), ('0x6f3d9abe', 'E8'), ('0x6f3da4c3', 'E8'), ('0x6f3da5c7', 'E8'), ('0x6f3da61e', 'E8'), ('0x6f3dac95', 'E8'), ('0x6f3dd2d9', 'E8'), ('0x6f3dd3d7', 'E8'), ('0x6f3dd46f', 'E8'), ('0x6f3dd487', 'E8'), ('0x6f3dd49f', 'E8'), ('0x6f3dd4b7', 'E8'), ('0x6f3dd4cf', 'E8'), ('0x6f3dd4e6', 'E8'), ('0x6f3dd5c6', 'E8'), ('0x6f3df09d', 'E8'), ('0x6f3df0d6', 'E8'), ('0x6f3df1f8', 'E8'), ('0x6f3df478', 'E8'), ('0x6f3df5f2', 'E8'), ('0x6f3dfeb8', 'E8'), ('0x6f3e03cc', 'E8'), ('0x6f3e0406', 'E8'), ('0x6f3e086e', 'E8'), ('0x6f3e0e09', 'E8'), ('0x6f3e114a', 'E8'), ('0x6f3e16fa', 'E8'), ('0x6f3e19e5', 'E8'), ('0x6f3e1a7e', 'E8'), ('0x6f3e1ac1', 'E8'), ('0x6f3e1d7d', 'E8'), ('0x6f3e1dee', 'E8'), ('0x6f3e1e72', 'E8'), ('0x6f3e4aa8', 'E8'), ('0x6f3e4e5e', 'E8'), ('0x6f3e7ee6', 'E8'), ('0x6f3ea080', 'E8'), ('0x6f3ea0a9', 'E8'), ('0x6f3ea0e2', 'E8'), ('0x6f3ea106', 'E8'), ('0x6f3ea12a', 'E8'), ('0x6f3ea14e', 'E8'), ('0x6f3ea18c', 'E8'), ('0x6f3ea1b7', 'E8'), ('0x6f3eab37', 'E8'), ('0x6f3eab4f', 'E8'), ('0x6f3eab67', 'E8'), ('0x6f3eab7f', 'E8'), ('0x6f3eab97', 'E8'), ('0x6f3eabae', 'E8'), ('0x6f3eb790', 'E8'), ('0x6f3eb7b1', 'E8'), ('0x6f3eb7d2', 'E8'), ('0x6f3eb9f5', 'E8'), ('0x6f3eba0d', 'E8'), ('0x6f3eba25', 'E8'), ('0x6f3eba3d', 'E8'), ('0x6f3eba55', 'E8'), ('0x6f3eba6c', 'E8'), ('0x6f3ebbaf', 'E8'), ('0x6f3ebfb7', 'E8'), ('0x6f3ec0cf', 'E8'), ('0x6f3ee4ad', 'E8'), ('0x6f3ee4e9', 'E8'), ('0x6f3ee8af', 'E8'), ('0x6f3ee8c7', 'E8'), ('0x6f3ee8df', 'E8'), ('0x6f3ee8f7', 'E8'), ('0x6f3ee90f', 'E8'), ('0x6f3ee927', 'E8'), ('0x6f3ee93f', 'E8'), ('0x6f3ee957', 'E8'), ('0x6f3eebbd', 'E8'), ('0x6f3eebd5', 'E8'), ('0x6f3eebed', 'E8'), ('0x6f3eec05', 'E8'), ('0x6f3eec1d', 'E8'), ('0x6f3eec34', 'E8'), ('0x6f3ef6f6', 'E8'), ('0x6f3f060e', 'E8'), ('0x6f3f6812', 'E8'), ('0x6f3f6892', 'E8'), ('0x6f3f91ff', 'E8'), ('0x6f3f92c0', 'E8'), ('0x6f3fefbf', 'E8'), ('0x6f3fefd6', 'E8'), ('0x6f3fefed', 'E8'), ('0x6f404d30', 'E8'), ('0x6f405352', 'E8'), ('0x6f405f22', 'E8'), ('0x6f4070c5', 'E8'), ('0x6f408225', 'E8'), ('0x6f408eb5', 'E8'), ('0x6f40bd1c', 'E8'), ('0x6f40c3c0', 'E8'), ('0x6f40c411', 'E8'), ('0x6f40c435', 'E8'), ('0x6f40c459', 'E8'), ('0x6f40c47d', 'E8'), ('0x6f40c4ac', 'E8'), ('0x6f412b24', 'E8'), ('0x6f412be2', 'E8'), ('0x6f412fe6', 'E8'), ('0x6f413087', 'E8'), ('0x6f4136e8', 'E8'), ('0x6f41386a', 'E8'), ('0x6f413b97', 'E8'), ('0x6f413c45', 'E8'), ('0x6f413c6f', 'E8'), ('0x6f413c97', 'E8'), ('0x6f413d7e', 'E8'), ('0x6f414d60', 'E8'), ('0x6f41572a', 'E8'), ('0x6f41637d', 'E8'), ('0x6f41651b', 'E8'), ('0x6f4168ed', 'E8'), ('0x6f41753b', 'E8'), ('0x6f41764d', 'E8'), ('0x6f417740', 'E8'), ('0x6f418ac8', 'E8'), ('0x6f418ae0', 'E8'), ('0x6f418af8', 'E8'), ('0x6f418b10', 'E8'), ('0x6f418b28', 'E8'), ('0x6f418b40', 'E8'), ('0x6f418b58', 'E8'), ('0x6f418b70', 'E8'), ('0x6f418c79', 'E8'), ('0x6f41914e', 'E8'), ('0x6f41992b', 'E8'), ('0x6f419998', 'E8'), ('0x6f41a4b2', 'E8'), ('0x6f41aad1', 'E8'), ('0x6f41abc8', 'E8'), ('0x6f41cb65', 'E8'), ('0x6f41ce00', 'E8'), ('0x6f41d03e', 'E8'), ('0x6f41d362', 'E8'), ('0x6f41d3b4', 'E8'), ('0x6f41da2d', 'E8'), ('0x6f46db28', 'E8'), ('0x6f46db78', 'E8'), ('0x6f46e198', 'E8'), ('0x6f46e583', 'E8'), ('0x6f46e5ff', 'E8'), ('0x6f46fc0d', 'E8'), ('0x6f46ffd3', 'E8'), ('0x6f470c8d', 'E8'), ('0x6f471843', 'E8'), ('0x6f471979', 'E8'), ('0x6f471aa4', 'E8'), ('0x6f471b20', 'E8'), ('0x6f471bc3', 'E8'), ('0x6f47a247', 'E8'), ('0x6f47b8e9', 'E8'), ('0x6f47bd17', 'E8'), ('0x6f480557', 'E8'), ('0x6f480611', 'E8'), ('0x6f4806a2', 'E8'), ('0x6f4806c3', 'E8'), ('0x6f4806e2', 'E8'), ('0x6f4806fb', 'E8'), ('0x6f49b3bd', 'E8'), ('0x6f49b505', 'E8'), ('0x6f49b54c', 'E8'), ('0x6f49b6b2', 'E8'), ('0x6f49b842', 'E8'), ('0x6f49b9a0', 'E8'), ('0x6f49ba8d', 'E8'), ('0x6f49bb60', 'E8'), ('0x6f49bc4d', 'E8'), ('0x6f49bd18', 'E8'), ('0x6f49bdf8', 'E8'), ('0x6f49beda', 'E8'), ('0x6f49bfba', 'E8'), ('0x6f49c117', 'E8'), ('0x6f49c4d9', 'E8'), ('0x6f49c549', 'E8'), ('0x6f49c66a', 'E8'), ('0x6f49c72a', 'E8'), ('0x6f49c7f7', 'E8'), ('0x6f49c811', 'E8'), ('0x6f49c8ff', 'E8'), ('0x6f49c9a9', 'E8'), ('0x6f49caea', 'E8'), ('0x6f49cb9a', 'E8'), ('0x6f49cc29', 'E8'), ('0x6f49cf67', 'E8'), ('0x6f49da70', 'E8'), ('0x6f49f907', 'E8'), ('0x6f49f9ae', 'E8'), ('0x6f4a04aa', 'E8'), ('0x6f4a080e', 'E8'), ('0x6f4a0827', 'E8'), ('0x6f4a083e', 'E8'), ('0x6f4a0855', 'E8'), ('0x6f4a14e0', 'E8'), ('0x6f4a15a1', 'E8'), ('0x6f4a1742', 'E8'), ('0x6f4a1c44', 'E8'), ('0x6f4a20bc', 'E8'), ('0x6f4aabe8', 'E8'), ('0x6f4aad0f', 'E8'), ('0x6f4aadf0', 'E8'), ('0x6f4ab10d', 'E8'), ('0x6f4abbb8', 'E8'), ('0x6f4abdb5', 'E8'), ('0x6f4abddd', 'E8'), ('0x6f4ac5ce', 'E8'), ('0x6f4ac5ed', 'E8'), ('0x6f4ac92d', 'E8'), ('0x6f4acc17', 'E8'), ('0x6f4ad0be', 'E8'), ('0x6f4ad111', 'E8'), ('0x6f4add63', 'E8'), ('0x6f4ae22a', 'E8'), ('0x6f4ae378', 'E8'), ('0x6f4ae40f', 'E8'), ('0x6f4aeba9', 'E8'), ('0x6f4aec5f', 'E8'), ('0x6f4aec77', 'E8'), ('0x6f4af216', 'E8'), ('0x6f4af2b1', 'E8'), ('0x6f4af9b3', 'E8'), ('0x6f4afd39', 'E8'), ('0x6f4afdef', 'E8'), ('0x6f4b0507', 'E8'), ('0x6f4b9b53', 'E8'), ('0x6f4be8a1', 'E8'), ('0x6f4bf369', 'E8'), ('0x6f4c510a', 'E8'), ('0x6f4c6c3b', 'E8'), ('0x6f4c6c53', 'E8'), ('0x6f4c6c6b', 'E8'), ('0x6f4c6c83', 'E8'), ('0x6f4c6c9a', 'E8'), ('0x6f4c6cb1', 'E8'), ('0x6f4c6fbb', 'E8'), ('0x6f4c70a9', 'E8'), ('0x6f4c7406', 'E8'), ('0x6f4c7464', 'E8'), ('0x6f4c74a2', 'E8'), ('0x6f4c8efa', 'E8'), ('0x6f4c8f5a', 'E8'), ('0x6f4c8fe5', 'E8'), ('0x6f4cb824', 'E8'), ('0x6f4cb864', 'E8'), ('0x6f4cbbff', 'E8'), ('0x6f4d02e1', 'E8'), ('0x6f4d0cf6', 'E8'), ('0x6f4d0d25', 'E8'), ('0x6f4d200f', 'E8'), ('0x6f4d277b', 'E8'), ('0x6f4d2793', 'E8'), ('0x6f4d27ab', 'E8'), ('0x6f4d27c3', 'E8'), ('0x6f4d27da', 'E8'), ('0x6f4d27f1', 'E8'), ('0x6f4e31b0', 'E8'), ('0x6f4e31c7', 'E8'), ('0x6f4e340b', 'E8'), ('0x6f4e3519', 'E8'), ('0x6f4e375d', 'E8'), ('0x6f4e3999', 'E8'), ('0x6f4e3ad9', 'E8'), ('0x6f4e4109', 'E8'), ('0x6f4e5180', 'E8'), ('0x6f4e521e', 'E8'), ('0x6f4e5328', 'E8'), ('0x6f4e6d2e', 'E8'), ('0x6f4e6eb7', 'E8'), ('0x6f4e6edd', 'E8'), ('0x6f4edb83', 'E8'), ('0x6f4eddaf', 'E8'), ('0x6f4ee0d7', 'E8'), ('0x6f4eea50', 'E8'), ('0x6f4eeae3', 'E8'), ('0x6f4eeafb', 'E8'), ('0x6f4eede1', 'E8'), ('0x6f4ef33a', 'E8'), ('0x6f4ef35c', 'E8'), ('0x6f4ef37d', 'E8'), ('0x6f4f0339', 'E8'), ('0x6f4f0350', 'E8'), ('0x6f4f09e0', 'E8'), ('0x6f4f0c3c', 'E8'), ('0x6f4f71cc', 'E8'), ('0x6f4f966b', 'E8'), ('0x6f4fbad4', 'E8'), ('0x6f504188', 'E8'), ('0x6f5041a0', 'E8'), ('0x6f5041c4', 'E8'), ('0x6f5044cc', 'E8'), ('0x6f50467c', 'E8'), ('0x6f507731', 'E8'), ('0x6f507748', 'E8'), ('0x6f50775f', 'E8'), ('0x6f507776', 'E8'), ('0x6f50778d', 'E8'), ('0x6f507d69', 'E8'), ('0x6f5087c0', 'E8'), ('0x6f5092bb', 'E8'), ('0x6f5092d2', 'E8'), ('0x6f5092e9', 'E8'), ('0x6f509300', 'E8'), ('0x6f509317', 'E8'), ('0x6f50a544', 'E8'), ('0x6f50a65c', 'E8'), ('0x6f50adde', 'E8'), ('0x6f50b61b', 'E8'), ('0x6f50b7f5', 'E8'), ('0x6f50be1d', 'E8'), ('0x6f50ce11', 'E8'), ('0x6f50d497', 'E8'), ('0x6f50dc5b', 'E8'), ('0x6f50ddaf', 'E8'), ('0x6f50de98', 'E8'), ('0x6f50dedd', 'E8'), ('0x6f50e0fd', 'E8'), ('0x6f50f986', 'E8'), ('0x6f50f99d', 'E8'), ('0x6f50f9b4', 'E8'), ('0x6f512ede', 'E8'), ('0x6f512ef5', 'E8'), ('0x6f512f0c', 'E8'), ('0x6f513db8', 'E8'), ('0x6f5155a3', 'E8'), ('0x6f5155d5', 'E8'), ('0x6f523952', 'E8'), ('0x6f523a02', 'E8'), ('0x6f523b35', 'E8'), ('0x6f523c65', 'E8'), ('0x6f523d71', 'E8'), ('0x6f523f01', 'E8'), ('0x6f5242d9', 'E8'), ('0x6f5244b2', 'E8'), ('0x6f524670', 'E8'), ('0x6f5246f5', 'E8'), ('0x6f52475d', 'E8'), ('0x6f524aea', 'E8'), ('0x6f524b59', 'E8'), ('0x6f524c86', 'E8'), ('0x6f5267cb', 'E8'), ('0x6f526c02', 'E8'), ('0x6f527910', 'E8'), ('0x6f528879', 'E8'), ('0x6f528bf3', 'E8'), ('0x6f528fec', 'E8'), ('0x6f529289', 'E8'), ('0x6f52b7c2', 'E8'), ('0x6f52b7d7', 'E8'), ('0x6f52cfbf', 'E8'), ('0x6f52ed08', 'E8'), ('0x6f52f14a', 'E8'), ('0x6f52f44d', 'E8'), ('0x6f5301f5', 'E8'), ('0x6f5306af', 'E8'), ('0x6f53095a', 'E8'), ('0x6f531477', 'E8'), ('0x6f531963', 'E8'), ('0x6f532563', 'E8'), ('0x6f532959', 'E8'), ('0x6f53326b', 'E8'), ('0x6f53369d', 'E8'), ('0x6f533a5e', 'E8'), ('0x6f533b3e', 'E8'), ('0x6f533dae', 'E8'), ('0x6f534065', 'E8'), ('0x6f5340f5', 'E8'), ('0x6f534853', 'E8'), ('0x6f540b6e', 'E8'), ('0x6f54954e', 'E8'), ('0x6f54bd7a', 'E8'), ('0x6f54c73d', 'E8'), ('0x6f54d4fe', 'E8'), ('0x6f54db4d', 'E8'), ('0x6f54dffd', 'E8'), ('0x6f5614b4', 'E8'), ('0x6f561584', 'E8'), ('0x6f561654', 'E8'), ('0x6f561784', 'E8'), ('0x6f5618d0', 'E8'), ('0x6f561a1b', 'E8'), ('0x6f561bb6', 'E8'), ('0x6f561d99', 'E8'), ('0x6f561fa9', 'E8'), ('0x6f5620bb', 'E8'), ('0x6f5622d7', 'E8'), ('0x6f56247a', 'E8'), ('0x6f56251a', 'E8'), ('0x6f56263a', 'E8'), ('0x6f562728', 'E8'), ('0x6f562819', 'E8'), ('0x6f562cf7', 'E8'), ('0x6f564957', 'E8'), ('0x6f564a80', 'E8'), ('0x6f564bed', 'E8'), ('0x6f564dd8', 'E8'), ('0x6f564e92', 'E8'), ('0x6f564fcf', 'E8'), ('0x6f56539e', 'E8'), ('0x6f5656fe', 'E8'), ('0x6f56573c', 'E8'), ('0x6f565838', 'E8'), ('0x6f5681a5', 'E8'), ('0x6f56a994', 'E8'), ('0x6f56ab5a', 'E8'), ('0x6f56b4a2', 'E8'), ('0x6f56b757', 'E8'), ('0x6f56d51f', 'E8'), ('0x6f56d885', 'E8'), ('0x6f56d8f7', 'E8'), ('0x6f56dbc8', 'E8'), ('0x6f56dbe9', 'E8'), ('0x6f56dc0a', 'E8'), ('0x6f56e073', 'E8'), ('0x6f56e0d8', 'E8'), ('0x6f56e558', 'E8'), ('0x6f56e579', 'E8'), ('0x6f56e59a', 'E8'), ('0x6f56e695', 'E8'), ('0x6f56e6b6', 'E8'), ('0x6f56e6d7', 'E8'), ('0x6f56ec53', 'E8'), ('0x6f56ed01', 'E8'), ('0x6f56ed22', 'E8'), ('0x6f56ed43', 'E8'), ('0x6f56efdb', 'E8'), ('0x6f56effc', 'E8'), ('0x6f56f01d', 'E8'), ('0x6f56f26d', 'E8'), ('0x6f56f28e', 'E8'), ('0x6f56f2af', 'E8'), ('0x6f56f68b', 'E8'), ('0x6f56f6a2', 'E8'), ('0x6f56fa80', 'E8'), ('0x6f56fd60', 'E8'), ('0x6f56fed9', 'E8'), ('0x6f5701c5', 'E8'), ('0x6f5701dc', 'E8'), ('0x6f5707af', 'E8'), ('0x6f57093f', 'E8'), ('0x6f570fdd', 'E8'), ('0x6f570ff4', 'E8'), ('0x6f57106a', 'E8'), ('0x6f571a8e', 'E8'), ('0x6f5737cc', 'E8'), ('0x6f57aac3', 'E8'), ('0x6f57db53', 'E8'), ('0x6f57f037', 'E8'), ('0x6f57f09a', 'E8'), ('0x6f5800c9', 'E8'), ('0x6f5802a6', 'E8'), ('0x6f5813fb', 'E8'), ('0x6f581594', 'E8'), ('0x6f581636', 'E8'), ('0x6f58243b', 'E8'), ('0x6f5825e4', 'E8'), ('0x6f58312d', 'E8'), ('0x6f583308', 'E8'), ('0x6f5833a4', 'E8'), ('0x6f5833ca', 'E8'), ('0x6f585d75', 'E8'), ('0x6f585fca', 'E8'), ('0x6f58629d', 'E8'), ('0x6f5872c3', 'E8'), ('0x6f5873a1', 'E8'), ('0x6f5875e5', 'E8'), ('0x6f5877ec', 'E8'), ('0x6f5878cf', 'E8'), ('0x6f588887', 'E8'), ('0x6f5889bd', 'E8'), ('0x6f58b932', 'E8'), ('0x6f58ce74', 'E8'), ('0x6f58ceb4', 'E8'), ('0x6f58cef4', 'E8'), ('0x6f58cf34', 'E8'), ('0x6f58cf74', 'E8'), ('0x6f590155', 'E8'), ('0x6f5901a5', 'E8'), ('0x6f5901f5', 'E8'), ('0x6f590be1', 'E8'), ('0x6f590dc1', 'E8'), ('0x6f5919fa', 'E8'), ('0x6f591d32', 'E8'), ('0x6f591e52', 'E8'), ('0x6f591f36', 'E8'), ('0x6f591fe9', 'E8'), ('0x6f59237f', 'E8'), ('0x6f592440', 'E8'), ('0x6f5a8bbe', 'E8'), ('0x6f5a8c6a', 'E8'), ('0x6f5a8c81', 'E8'), ('0x6f5a8e21', 'E8'), ('0x6f5a8f19', 'E8'), ('0x6f5a94cb', 'E8'), ('0x6f5a9626', 'E8'), ('0x6f5a97c9', 'E8'), ('0x6f5a9849', 'E8'), ('0x6f5a98b9', 'E8'), ('0x6f5a98d0', 'E8'), ('0x6f5a9979', 'E8'), ('0x6f5a99f9', 'E8'), ('0x6f5a9a81', 'E8'), ('0x6f5a9af9', 'E8'), ('0x6f5a9bc9', 'E8'), ('0x6f5a9c39', 'E8'), ('0x6f5a9cd2', 'E8'), ('0x6f5a9d19', 'E8'), ('0x6f5aa099', 'E8'), ('0x6f5aa0c9', 'E8'), ('0x6f5ac3b7', 'E8'), ('0x6f5ac8bf', 'E8'), ('0x6f5acd2a', 'E8'), ('0x6f5acdf8', 'E8'), ('0x6f5b2c52', 'E8'), ('0x6f5b3d77', 'E8'), ('0x6f5b3e8f', 'E8'), ('0x6f5b6d5c', 'E8'), ('0x6f5b7220', 'E8'), ('0x6f5b7241', 'E8'), ('0x6f5b7262', 'E8'), ('0x6f5b80db', 'E8'), ('0x6f5b8138', 'E8'), ('0x6f5b8171', 'E8'), ('0x6f5b89c4', 'E8'), ('0x6f5b89e5', 'E8'), ('0x6f5b8a06', 'E8'), ('0x6f5b9581', 'E8'), ('0x6f5ba61a', 'E8'), ('0x6f5ba97d', 'E8'), ('0x6f5ba99e', 'E8'), ('0x6f5ba9bf', 'E8'), ('0x6f5bb075', 'E8'), ('0x6f5bb359', 'E8'), ('0x6f5bb40a', 'E8'), ('0x6f5bc3db', 'E8'), ('0x6f5c879a', 'E8'), ('0x6f5c88f1', 'E8'), ('0x6f5c8aed', 'E8'), ('0x6f5c8b5c', 'E8'), ('0x6f5ca525', 'E8'), ('0x6f5cc15f', 'E8'), ('0x6f5cc2b6', 'E8'), ('0x6f5cc364', 'E8'), ('0x6f5d1a8a', 'E8'), ('0x6f5d2b80', 'E8'), ('0x6f5d2b98', 'E8'), ('0x6f5d3428', 'E8'), ('0x6f5d4f3a', 'E8'), ('0x6f5d4f9a', 'E8'), ('0x6f5d5973', 'E8'), ('0x6f5d6d64', 'E8'), ('0x6f5d6da4', 'E8'), ('0x6f5da491', 'E8'), ('0x6f5db083', 'E8'), ('0x6f5db0ba', 'E8'), ('0x6f5db659', 'E8'), ('0x6f5dc620', 'E8'), ('0x6f5dd6f5', 'E8'), ('0x6f5dd72e', 'E8'), ('0x6f5dd977', 'E8'), ('0x6f5dd98e', 'E8'), ('0x6f5dda4c', 'E8'), ('0x6f5ddc34', 'E8'), ('0x6f5ddde3', 'E8'), ('0x6f5dde58', 'E8'), ('0x6f5ddf29', 'E8'), ('0x6f5ddff0', 'E8'), ('0x6f5de5aa', 'E8'), ('0x6f5deab1', 'E8'), ('0x6f5defc5', 'E8'), ('0x6f5df261', 'E8'), ('0x6f5df321', 'E8'), ('0x6f5df6e2', 'E8'), ('0x6f5dfcf3', 'E8'), ('0x6f5e0d84', 'E8'), ('0x6f5e14a3', 'E8'), ('0x6f5e17c4', 'E8'), ('0x6f5e17e6', 'E8'), ('0x6f5e1bcc', 'E8'), ('0x6f5e1be6', 'E8'), ('0x6f5e1c2b', 'E8'), ('0x6f5e1c6a', 'E8'), ('0x6f5e1cd8', 'E8'), ('0x6f5e1e76', 'E8'), ('0x6f5e20c8', 'E8'), ('0x6f5e2921', 'E8'), ('0x6f5e2a60', 'E8'), ('0x6f5e2a77', 'E8'), ('0x6f5e2cc2', 'E8'), ('0x6f5e2d91', 'E8'), ('0x6f5e43c5', 'E8'), ('0x6f5e4840', 'E8'), ('0x6f5e4859', 'E8'), ('0x6f5e4872', 'E8'), ('0x6f5e488b', 'E8'), ('0x6f5e63fd', 'E8'), ('0x6f5e6455', 'E8'), ('0x6f5e64e7', 'E8'), ('0x6f5e659a', 'E8'), ('0x6f5e6af4', 'E8'), ('0x6f5e7064', 'E8'), ('0x6f5e70d1', 'E8'), ('0x6f5e75a6', 'E8'), ('0x6f5e76ff', 'E8'), ('0x6f5e7717', 'E8'), ('0x6f5e7868', 'E8'), ('0x6f5e79d3', 'E8'), ('0x6f5e7acd', 'E8'), ('0x6f5e87e9', 'E8'), ('0x6f5ea25c', 'E8'), ('0x6f5ea351', 'E8'), ('0x6f5ea369', 'E8'), ('0x6f5ea613', 'E8'), ('0x6f5eb1bf', 'E8'), ('0x6f5eb353', 'E8'), ('0x6f5eb43b', 'E8'), ('0x6f5ebf90', 'E8'), ('0x6f5ec6d8', 'E8'), ('0x6f5ec90f', 'E8'), ('0x6f5ec9f5', 'E8'), ('0x6f5ed577', 'E8'), ('0x6f5edd29', 'E8'), ('0x6f5ee06a', 'E8'), ('0x6f5ee33d', 'E8'), ('0x6f5ee389', 'E8'), ('0x6f5ee3d8', 'E8'), ('0x6f5ee7a1', 'E8'), ('0x6f5eebc9', 'E8'), ('0x6f5ef4b7', 'E8'), ('0x6f5efbc8', 'E8'), ('0x6f5efe4b', 'E8'), ('0x6f5f08bb', 'E8'), ('0x6f5f0b53', 'E8'), ('0x6f5f0de8', 'E8'), ('0x6f5f1140', 'E8'), ('0x6f5f117c', 'E8'), ('0x6f5f1192', 'E8'), ('0x6f5f1452', 'E8'), ('0x6f5f1819', 'E8'), ('0x6f5f1cb9', 'E8'), ('0x6f5f2631', 'E8'), ('0x6f5f2e0a', 'E8'), ('0x6f5f2e3a', 'E8'), ('0x6f5f31b4', 'E8'), ('0x6f5f3586', 'E8'), ('0x6f603e91', 'E8'), ('0x6f604b0a', 'E8'), ('0x6f604bba', 'E8'), ('0x6f604cb4', 'E8'), ('0x6f604deb', 'E8'), ('0x6f604f8b', 'E8'), ('0x6f60512b', 'E8'), ('0x6f6052cb', 'E8'), ('0x6f6053ee', 'E8'), ('0x6f60542e', 'E8'), ('0x6f6058ad', 'E8'), ('0x6f605b42', 'E8'), ('0x6f605c48', 'E8'), ('0x6f605c89', 'E8'), ('0x6f605d09', 'E8'), ('0x6f605da1', 'E8'), ('0x6f605ea9', 'E8'), ('0x6f606076', 'E8'), ('0x6f6061a3', 'E8'), ('0x6f608b67', 'E8'), ('0x6f608bfa', 'E8'), ('0x6f608d07', 'E8'), ('0x6f608d38', 'E8'), ('0x6f608ff2', 'E8'), ('0x6f60b408', 'E8'), ('0x6f60b459', 'E8'), ('0x6f60b470', 'E8'), ('0x6f60b486', 'E8'), ('0x6f60d8b4', 'E8'), ('0x6f60d8f5', 'E8'), ('0x6f60d9a2', 'E8'), ('0x6f60e40e', 'E8'), ('0x6f60e5c3', 'E8'), ('0x6f60e94b', 'E8'), ('0x6f60ea34', 'E8'), ('0x6f6105d8', 'E8'), ('0x6f610718', 'E8'), ('0x6f610836', 'E8'), ('0x6f610934', 'E8'), ('0x6f6109b6', 'E8'), ('0x6f61104a', 'E8'), ('0x6f6111da', 'E8'), ('0x6f6119a1', 'E8'), ('0x6f611bce', 'E8'), ('0x6f611cae', 'E8'), ('0x6f6120a2', 'E8'), ('0x6f612686', 'E8'), ('0x6f612931', 'E8'), ('0x6f6129fe', 'E8'), ('0x6f612aa1', 'E8'), ('0x6f61364e', 'E8'), ('0x6f61399c', 'E8'), ('0x6f613a28', 'E8'), ('0x6f613e99', 'E8'), ('0x6f614122', 'E8'), ('0x6f614144', 'E8'), ('0x6f620950', 'E8'), ('0x6f620aab', 'E8'), ('0x6f620b7f', 'E8'), ('0x6f621378', 'E8'), ('0x6f6240c6', 'E8'), ('0x6f6240de', 'E8'), ('0x6f6240f6', 'E8'), ('0x6f62410e', 'E8'), ('0x6f624126', 'E8'), ('0x6f62413e', 'E8'), ('0x6f6241d7', 'E8'), ('0x6f624251', 'E8'), ('0x6f6264f9', 'E8'), ('0x6f626968', 'E8'), ('0x6f626a59', 'E8'), ('0x6f626a98', 'E8'), ('0x6f628318', 'E8'), ('0x6f629cd4', 'E8'), ('0x6f62a129', 'E8'), ('0x6f62a16f', 'E8'), ('0x6f62d3d6', 'E8'), ('0x6f62dbc4', 'E8'), ('0x6f62e763', 'E8'), ('0x6f62e779', 'E8'), ('0x6f62e790', 'E8'), ('0x6f62e9b7', 'E8'), ('0x6f62e9cf', 'E8'), ('0x6f62e9e7', 'E8'), ('0x6f62e9ff', 'E8'), ('0x6f62ea17', 'E8'), ('0x6f62ea2f', 'E8'), ('0x6f62f094', 'E8'), ('0x6f62f0b6', 'E8'), ('0x6f62f2e1', 'E8'), ('0x6f6388bc', 'E8'), ('0x6f639754', 'E8'), ('0x6f63add2', 'E8'), ('0x6f63d896', 'E8'), ('0x6f64c1b6', 'E8'), ('0x6f64c2d1', 'E8'), ('0x6f64c9c3', 'E8'), ('0x6f651561', 'E8'), ('0x6f651579', 'E8'), ('0x6f6529fe', 'E8'), ('0x6f652a24', 'E8'), ('0x6f6537c9', 'E8'), ('0x6f653814', 'E8'), ('0x6f653850', 'E8'), ('0x6f6539b1', 'E8'), ('0x6f653c46', 'E8'), ('0x6f65402f', 'E8'), ('0x6f6540a3', 'E8'), ('0x6f6540dd', 'E8'), ('0x6f66711f', 'E8'), ('0x6f6671a2', 'E8'), ('0x6f667b08', 'E8'), ('0x6f668f13', 'E8'), ('0x6f668f80', 'E8'), ('0x6f669d7e', 'E8'), ('0x6f66b145', 'E8'), ('0x6f66d408', 'E8'), ('0x6f66d41f', 'E8'), ('0x6f66d46e', 'E8'), ('0x6f66d7ce', 'E8'), ('0x6f66eb9e', 'E8'), ('0x6f66ebbf', 'E8'), ('0x6f66ed53', 'E8'), ('0x6f66ee95', 'E8'), ('0x6f6718b6', 'E8'), ('0x6f672cd7', 'E8'), ('0x6f673177', 'E8'), ('0x6f6781b4', 'E8'), ('0x6f67824a', 'E8'), ('0x6f67a20e', 'E8'), ('0x6f67a537', 'E8'), ('0x6f67a5fe', 'E8'), ('0x6f67a629', 'E8'), ('0x6f67a640', 'E8'), ('0x6f67ab3b', 'E8'), ('0x6f67b6c3', 'E8'), ('0x6f67bc66', 'E8'), ('0x6f67c5d2', 'E8'), ('0x6f67f74a', 'E8'), ('0x6f680e8e', 'E8'), ('0x6f68abff', 'E8'), ('0x6f69870a', 'E8'), ('0x6f698adb', 'E8'), ('0x6f698c09', 'E8'), ('0x6f698cca', 'E8'), ('0x6f698d5f', 'E8'), ('0x6f698de9', 'E8'), ('0x6f698fa9', 'E8'), ('0x6f6990c9', 'E8'), ('0x6f699129', 'E8'), ('0x6f6991e6', 'E8'), ('0x6f6992d9', 'E8'), ('0x6f699339', 'E8'), ('0x6f6b0ce9', 'E8'), ('0x6f6bbd94', 'E8'), ('0x6f6bbdb6', 'E8'), ('0x6f6bc484', 'E8'), ('0x6f6bc4a6', 'E8'), ('0x6f88e188', 'E8'), ('0x6f88ea93', 'E8'), ('0x6f88fe0e', 'E8'), ('0x6f890189', 'E8'), ('0x6f89028e', 'E8'), ('0x6f8902cb', 'E8'), ('0x6f8982fb', 'E8'), ('0x6f8983a6', 'E8'), ('0x6f8986ee', 'E8'), ('0x6f8987b2', 'E8'), ('0x6f8988a4', 'E8'), ('0x6f89895f', 'E8'), ('0x6f898d75', 'E8'), ('0x6f898e43', 'E8'), ('0x6f899afd', 'E8'), ('0x6f899d06', 'E8'), ('0x6f89b427', 'E8'), ('0x6f89b43e', 'E8'), ('0x6f89b716', 'E8'), ('0x6f89b9d4', 'E8'), ('0x6f89ba04', 'E8'), ('0x6f89ba96', 'E8'), ('0x6f89bac2', 'E8'), ('0x6f89bd9f', 'E8'), ('0x6f89bdb6', 'E8'), ('0x6f89c3b0', 'E8'), ('0x6f89c553', 'E8'), ('0x6f89d998', 'E8'), ('0x6f89d9b0', 'E8'), ('0x6f89da4c', 'E8'), ('0x6f89da64', 'E8'), ('0x6f89ed1f', 'E8'), ('0x6f89ff51', 'E8'), ('0x6f8a0008', 'E8'), ('0x6f8a04c1', 'E8'), ('0x6f8a04d9', 'E8'), ('0x6f8a0827', 'E8'), ('0x6f8a1104', 'E8'), ('0x6f8a111b', 'E8'), ('0x6f8a1285', 'E8'), ('0x6f8a16ce', 'E8'), ('0x6f8a16f5', 'E8'), ('0x6f8a1717', 'E8'), ('0x6f8a1b97', 'E8'), ('0x6f8a212e', 'E8'), ('0x6f8a22fb', 'E8'), ('0x6f8a2339', 'E8'), ('0x6f8a237d', 'E8'), ('0x6f8a23c1', 'E8'), ('0x6f8a2404', 'E8'), ('0x6f8a2708', 'E8'), ('0x6f8a28cc', 'E8'), ('0x6f8a28e3', 'E8'), ('0x6f8a66cf', 'E8'), ('0x6f8a73bd', 'E8'), ('0x6f8a9c64', 'E8'), ('0x6f8aa112', 'E8'), ('0x6f8aa82d', 'E8'), ('0x6f8abc98', 'E8'), ('0x6f8ac276', 'E8'), ('0x6f8acff4', 'E8'), ('0x6f8ad032', 'E8'), ('0x6f8ad629', 'E8')],
}

M1_ENTRY = 0x6f46f440
M1_DIGEST = '43b0ecb9d2cee6a0565c6c985ea5110a63d93bc7e494d1d13d00573b04bc0b38'
M1_CLS = {'AGREE': 11, 'DIFFER': 0, 'WALK-ONLY': 926, 'KNOWN-ONLY': 0, 'NONE': 0}
M1_FLAGS = {'UNCONF': 7, 'SEAM': 7, 'IND': 18}
M1_ROWS = [
    # (st, kind, cls, known(host,end,src)|None, walk(host,end,cnt,sha16,how,pre,kind,flags)|None)
    ('0x6f1d9ff2', 'E8', 'WALK-ONLY', None, ('0x6f1d9fd0', '0x6f1da00e', 26, '970c54e120db7d0b', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f1da632', 'E8', 'WALK-ONLY', None, ('0x6f1da610', '0x6f1da64e', 26, '03769e786cc93ebb', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f1dd988', 'E8', 'WALK-ONLY', None, ('0x6f1dd900', '0x6f1dd9b4', 71, '574aac59ad310265', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc12', [])),
    ('0x6f1df1f4', 'E8', 'WALK-ONLY', None, ('0x6f1df1b0', '0x6f1df21b', 44, '3aff1f173970b464', 'padded55', 'cc11:confirmed', 'ret_cc5', [])),
    ('0x6f1e5f34', 'E8', 'WALK-ONLY', None, ('0x6f1e5ef0', '0x6f1e5f49', 38, '2dcfe82ffc29dd3e', 'padded55', 'cc11:confirmed', 'ret_cc7', [])),
    ('0x6f1e6446', 'E8', 'WALK-ONLY', None, ('0x6f1e63f0', '0x6f1e64bf', 78, 'ca3ed4cbefc51bed', 'padded55', 'cc6:confirmed', 'ret_cc1', [])),
    ('0x6f1e64ec', 'E8', 'WALK-ONLY', None, ('0x6f1e64c0', '0x6f1e652e', 43, '61779c71c136f6d9', 'padded55', 'cc1:confirmed', 'ret_cc2', [])),
    ('0x6f1e6586', 'E8', 'WALK-ONLY', None, ('0x6f1e6530', '0x6f1e65ff', 78, 'd6d026433c2c74be', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f1e7385', 'E8', 'WALK-ONLY', None, ('0x6f1e7340', '0x6f1e73b9', 53, 'c56bb52cac48497c', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f1f2d62', 'E8', 'WALK-ONLY', None, ('0x6f1f2d40', '0x6f1f2d78', 24, 'fe91871bfa6be94d', 'padded55', 'cc4:confirmed', 'ret_cc8', [])),
    ('0x6f1f2fe2', 'E8', 'WALK-ONLY', None, ('0x6f1f2fc0', '0x6f1f2ff8', 24, '4916e2f644ac5a1c', 'padded55', 'cc4:confirmed', 'ret_cc8', [])),
    ('0x6f1f5d52', 'E8', 'WALK-ONLY', None, ('0x6f1f5d30', '0x6f1f5d68', 24, 'afa0070716399706', 'padded55', 'cc15:confirmed', 'ret_cc8', [])),
    ('0x6f1f7190', 'E8', 'WALK-ONLY', None, ('0x6f1f7140', '0x6f1f7201', 76, 'b056d5ccd075af4f', 'padded55', 'cc10:confirmed', 'ret_cc15', [])),
    ('0x6f1f7b22', 'E8', 'WALK-ONLY', None, ('0x6f1f7b00', '0x6f1f7b38', 24, '999b74af6281683f', 'padded55', 'cc2:confirmed', 'ret_cc8', [])),
    ('0x6f1fa534', 'E8', 'WALK-ONLY', None, ('0x6f1fa510', '0x6f1fa577', 49, 'b3584636e4d0dd32', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f1fa872', 'E8', 'WALK-ONLY', None, ('0x6f1fa850', '0x6f1fa899', 32, '8ad064f35d9bcf8d', 'padded55', 'cc2:confirmed', 'jmp_tail_cc7', [])),
    ('0x6f1fa8c2', 'E8', 'WALK-ONLY', None, ('0x6f1fa8a0', '0x6f1fa8e9', 32, 'ee3dc0e095e5046d', 'padded55', 'cc7:confirmed', 'jmp_tail_cc7', [])),
    ('0x6f1fa9e5', 'E8', 'WALK-ONLY', None, ('0x6f1fa9c0', '0x6f1fa9f3', 25, '8c873b45ce0e0cb0', 'padded55', 'cc4:confirmed', 'ret_cc13', [])),
    ('0x6f1faa25', 'E8', 'WALK-ONLY', None, ('0x6f1faa00', '0x6f1faa33', 25, 'f66f3c2db06e7cc4', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f1fae67', 'E8', 'WALK-ONLY', None, ('0x6f1fae40', '0x6f1fae94', 34, '28ac4cc18a54225e', 'padded55', 'cc11:confirmed', 'ret_cc12', [])),
    ('0x6f1faec7', 'E8', 'WALK-ONLY', None, ('0x6f1faea0', '0x6f1faedc', 28, 'ab0f3daa6dc8d459', 'padded55', 'cc12:confirmed', 'ret_cc4', [])),
    ('0x6f1faf32', 'E8', 'WALK-ONLY', None, ('0x6f1faf10', '0x6f1faf4c', 28, 'e32c0a59e95d95f0', 'padded55', 'cc5:confirmed', 'ret_cc4', [])),
    ('0x6f1fafc0', 'E8', 'WALK-ONLY', None, ('0x6f1fafa0', '0x6f1fafe3', 28, '58652103de5ca49c', 'padded55', 'cc6:confirmed', 'ret_cc13', [])),
    ('0x6f1fb0d4', 'E8', 'WALK-ONLY', None, ('0x6f1fb0b0', '0x6f1fb0f4', 30, 'be3ad0c277acbb5c', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f1fb5b2', 'E8', 'WALK-ONLY', None, ('0x6f1fb590', '0x6f1fb5cc', 26, '8a0b68b069fce94c', 'padded55', 'cc7:confirmed', 'ret_cc4', [])),
    ('0x6f1fb772', 'E8', 'WALK-ONLY', None, ('0x6f1fb750', '0x6f1fb788', 24, '69599b3b6631da79', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f1fb7bc', 'E8', 'WALK-ONLY', None, ('0x6f1fb790', '0x6f1fb7d7', 33, 'bc7e1ae8c86258ff', 'padded55', 'cc8:confirmed', 'ret_cc9', [])),
    ('0x6f1fb80c', 'E8', 'WALK-ONLY', None, ('0x6f1fb7e0', '0x6f1fb828', 33, '52073ad1e9fee77d', 'padded55', 'cc9:confirmed', 'ret_cc8', [])),
    ('0x6f1fb857', 'E8', 'WALK-ONLY', None, ('0x6f1fb830', '0x6f1fb869', 26, '372f70ee5eb7adaf', 'padded55', 'cc8:confirmed', 'jmp_tail_cc7', [])),
    ('0x6f1fb892', 'E8', 'WALK-ONLY', None, ('0x6f1fb870', '0x6f1fb8ab', 25, 'c9876760167bbb9b', 'padded55', 'cc7:confirmed', 'ret_cc5', [])),
    ('0x6f350984', 'E8', 'WALK-ONLY', None, ('0x6f350900', '0x6f3509f1', 91, '423e01cc19d32c10', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f35099d', 'E8', 'WALK-ONLY', None, ('0x6f350900', '0x6f3509f1', 91, '423e01cc19d32c10', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f37625c', 'E8', 'WALK-ONLY', None, ('0x6f376170', '0x6f376359', 162, '6b818af3c931b40f', 'padded55', 'cc3:confirmed', 'ret_cc7', [])),
    ('0x6f391c10', 'E8', 'WALK-ONLY', None, ('0x6f391bc0', '0x6f391d71', 128, 'c4be086a8cc9a6c4', 'padded55', 'cc15:confirmed', 'ret_cc15', [])),
    ('0x6f39a275', 'E8', 'WALK-ONLY', None, ('0x6f39a0e0', '0x6f39a4a4', 301, '1794be7afcc3d242', 'padded55', 'cc5:confirmed', 'jmp_tail_cc12', [])),
    ('0x6f3a1b29', 'E8', 'WALK-ONLY', None, ('0x6f3a1aa0', '0x6f3a1c08', 133, 'de0f9eb739e5a2de', 'padded55', 'cc7:confirmed', 'ret_cc8', [])),
    ('0x6f3a780b', 'E8', 'WALK-ONLY', None, ('0x6f3a77b0', '0x6f3a7863', 70, '1a8f8b597285ae89', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f3a9ee6', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3a9efe', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3a9f73', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3a9fda', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3aa026', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3aa074', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3aa0c2', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3aa105', 'E8', 'WALK-ONLY', None, ('0x6f3a9d20', '0x6f3aa245', 444, '37ec2d68fdc5d89d', 'padded55', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f3aa384', 'E8', 'WALK-ONLY', None, ('0x6f3aa260', '0x6f3aa410', 122, '23a3d8880e8d924b', 'padded55', 'cc15:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f3aa474', 'E8', 'WALK-ONLY', None, ('0x6f3aa410', '0x6f3aa532', 90, '81a2efeb1bbff581', 'seamless55', 'seamless:ret:confirmed', 'ret_cc14', [])),
    ('0x6f3aadec', 'E8', 'WALK-ONLY', None, ('0x6f3aa840', '0x6f3ab17b', 583, '2ff7bfc578fe8ee2', 'ccrun', 'cc14:confirmed', 'ret_cc5', [])),
    ('0x6f3ab257', 'E8', 'WALK-ONLY', None, ('0x6f3ab180', '0x6f3abb28', 684, 'cbc3f3875081cc20', 'padded55', 'cc5:confirmed', 'hit_cc', ['IND'])),
    ('0x6f3ab279', 'E8', 'WALK-ONLY', None, ('0x6f3ab180', '0x6f3abb28', 684, 'cbc3f3875081cc20', 'padded55', 'cc5:confirmed', 'hit_cc', ['IND'])),
    ('0x6f3abb9a', 'E8', 'WALK-ONLY', None, ('0x6f3abb40', '0x6f3abdd5', 201, 'd310a68a3cbf2daf', 'padded55', 'cc2:confirmed', 'ret_cc11', [])),
    ('0x6f3ad185', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3ad1ce', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3ad22d', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3ad276', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3ad2c1', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3ad30c', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3ad34c', 'E8', 'WALK-ONLY', None, ('0x6f3ad030', '0x6f3ad488', 366, 'f760f31a85203d07', 'padded55', 'cc12:confirmed', 'ret_cc8', [])),
    ('0x6f3aef76', 'E8', 'WALK-ONLY', None, ('0x6f3aeeb0', '0x6f3af01a', 116, '45c78fd910052073', 'padded55', 'cc10:confirmed', 'ret_cc6', [])),
    ('0x6f3b380f', 'E8', 'WALK-ONLY', None, ('0x6f3b37f0', '0x6f3b3950', 108, '4b32a60ce9f5e290', 'padded55', 'cc9:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f3b4216', 'E8', 'WALK-ONLY', None, ('0x6f3b3fa0', '0x6f3b4467', 315, '8df9b07d162213ac', 'padded55', 'cc1:confirmed', 'ret_cc9', [])),
    ('0x6f3b571a', 'E8', 'WALK-ONLY', None, ('0x6f3b56c0', '0x6f3b580f', 98, '07c946507b2c5963', 'padded55', 'cc12:confirmed', 'ret_cc1', [])),
    ('0x6f3b8f6e', 'E8', 'WALK-ONLY', None, ('0x6f3b8eb0', '0x6f3b8ff3', 106, '513368ae97a2807b', 'padded55', 'cc8:confirmed', 'ret_cc13', [])),
    ('0x6f3b95ed', 'E8', 'WALK-ONLY', None, ('0x6f3b9520', '0x6f3b96c0', 142, '335015bf56549485', 'padded55', 'cc6:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f3bcff8', 'E8', 'WALK-ONLY', None, ('0x6f3bcdd0', '0x6f3bd14c', 242, '09638f9c0ccf150f', 'padded55', 'cc3:confirmed', 'ret_cc4', [])),
    ('0x6f3bd306', 'E8', 'WALK-ONLY', None, ('0x6f3bd260', '0x6f3bd483', 168, '905746d9e2604655', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3d7cae', 'E8', 'WALK-ONLY', None, ('0x6f3d7c80', '0x6f3d7d1b', 66, '10fec43c926de431', 'seamless55', 'seamless:jmp_rel32:confirmed', 'ret_cc5', [])),
    ('0x6f3d7cc6', 'E8', 'WALK-ONLY', None, ('0x6f3d7c80', '0x6f3d7d1b', 66, '10fec43c926de431', 'seamless55', 'seamless:jmp_rel32:confirmed', 'ret_cc5', [])),
    ('0x6f3d7cdd', 'E8', 'WALK-ONLY', None, ('0x6f3d7c80', '0x6f3d7d1b', 66, '10fec43c926de431', 'seamless55', 'seamless:jmp_rel32:confirmed', 'ret_cc5', [])),
    ('0x6f3d9287', 'E8', 'WALK-ONLY', None, ('0x6f3d9270', '0x6f3d92ef', 54, '8db4371bf016c4e8', 'ccrun', 'cc1:confirmed', 'ret_cc1', [])),
    ('0x6f3d9abe', 'E8', 'WALK-ONLY', None, ('0x6f3d99a0', '0x6f3d9af6', 110, '05e810c5010dd414', 'padded55', 'cc15:confirmed', 'ret_cc10', [])),
    ('0x6f3da4c3', 'E8', 'WALK-ONLY', None, ('0x6f3da3c0', '0x6f3da539', 128, '5b5633f19b913a9f', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f3da5c7', 'E8', 'WALK-ONLY', None, ('0x6f3da540', '0x6f3da672', 112, '0c7236f4f01d3924', 'padded55', 'cc7:confirmed', 'ret_cc14', [])),
    ('0x6f3da61e', 'E8', 'WALK-ONLY', None, ('0x6f3da540', '0x6f3da672', 112, '0c7236f4f01d3924', 'padded55', 'cc7:confirmed', 'ret_cc14', [])),
    ('0x6f3dac95', 'E8', 'WALK-ONLY', None, ('0x6f3dac10', '0x6f3dae2e', 191, '45afaa84a06f077b', 'padded55', 'cc14:confirmed', 'ret_cc2', [])),
    ('0x6f3dd2d9', 'E8', 'WALK-ONLY', None, ('0x6f3dd180', '0x6f3dd312', 131, 'cb32c38949029170', 'padded55', 'cc2:confirmed', 'ret_cc14', [])),
    ('0x6f3dd3d7', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd46f', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd487', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd49f', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd4b7', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd4cf', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd4e6', 'E8', 'WALK-ONLY', None, ('0x6f3dd320', '0x6f3dd563', 194, '27d183e9d34dcd1f', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f3dd5c6', 'E8', 'WALK-ONLY', None, ('0x6f3dd570', '0x6f3dd6af', 96, '50df0ee22a46cd06', 'padded55', 'cc13:confirmed', 'ret_cc1', [])),
    ('0x6f3df09d', 'E8', 'WALK-ONLY', None, ('0x6f3df040', '0x6f3df173', 115, 'fac6075b1262cd5a', 'padded55', 'cc6:confirmed', 'ret_cc13', [])),
    ('0x6f3df0d6', 'E8', 'WALK-ONLY', None, ('0x6f3df040', '0x6f3df173', 115, 'fac6075b1262cd5a', 'padded55', 'cc6:confirmed', 'ret_cc13', [])),
    ('0x6f3df1f8', 'E8', 'WALK-ONLY', None, ('0x6f3df1c0', '0x6f3df22d', 45, '919a11662bb48f2e', 'padded55', 'cc8:confirmed', 'ret_cc3', [])),
    ('0x6f3df478', 'E8', 'WALK-ONLY', None, ('0x6f3df340', '0x6f3df54c', 179, '8e2ff94d0beaf495', 'padded55', 'cc6:confirmed', 'jmp_tail_cc4', [])),
    ('0x6f3df5f2', 'E8', 'WALK-ONLY', None, ('0x6f3df5d0', '0x6f3df62e', 40, 'e8ff0c9e0de38d45', 'padded55', 'cc15:confirmed', 'ret_cc2', [])),
    ('0x6f3dfeb8', 'E8', 'WALK-ONLY', None, ('0x6f3dfda0', '0x6f3dff08', 125, '813faa3995e67ac7', 'padded55', 'cc11:confirmed', 'ret_cc8', [])),
    ('0x6f3e03cc', 'E8', 'WALK-ONLY', None, ('0x6f3e0360', '0x6f3e0427', 80, 'd881c1e6a242c2b8', 'padded55', 'cc2:confirmed', 'ret_cc9', [])),
    ('0x6f3e0406', 'E8', 'WALK-ONLY', None, ('0x6f3e0360', '0x6f3e0427', 80, 'd881c1e6a242c2b8', 'padded55', 'cc2:confirmed', 'ret_cc9', [])),
    ('0x6f3e086e', 'E8', 'WALK-ONLY', None, ('0x6f3e0820', '0x6f3e09af', 144, '9fcfdb6f511286f8', 'padded55', 'cc7:confirmed', 'ret_cc1', [])),
    ('0x6f3e0e09', 'E8', 'WALK-ONLY', None, ('0x6f3e0db0', '0x6f3e0e2f', 47, '122cebbd3ac1bd65', 'padded55', 'cc8:confirmed', 'ret_cc1', [])),
    ('0x6f3e114a', 'E8', 'WALK-ONLY', None, ('0x6f3e1080', '0x6f3e1379', 265, 'e1cde7297f28e6d2', 'padded55', 'cc8:confirmed', 'ret_cc7', [])),
    ('0x6f3e16fa', 'E8', 'WALK-ONLY', None, ('0x6f3e1690', '0x6f3e171e', 56, 'f696a1a1c13f1574', 'padded55', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f3e19e5', 'E8', 'WALK-ONLY', None, ('0x6f3e19b0', '0x6f3e1a1f', 47, 'c7aac531249f3323', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc1', [])),
    ('0x6f3e1a7e', 'E8', 'WALK-ONLY', None, ('0x6f3e1a20', '0x6f3e1c1b', 195, 'cf9aeead34fc9bda', 'padded55', 'cc1:confirmed', 'ret_cc5', [])),
    ('0x6f3e1ac1', 'E8', 'WALK-ONLY', None, ('0x6f3e1a20', '0x6f3e1c1b', 195, 'cf9aeead34fc9bda', 'padded55', 'cc1:confirmed', 'ret_cc5', [])),
    ('0x6f3e1d7d', 'E8', 'WALK-ONLY', None, ('0x6f3e1d10', '0x6f3e1eb5', 134, 'abde7eadc6094ab0', 'padded55', 'cc9:confirmed', 'ret_cc11', [])),
    ('0x6f3e1dee', 'E8', 'WALK-ONLY', None, ('0x6f3e1d10', '0x6f3e1eb5', 134, 'abde7eadc6094ab0', 'padded55', 'cc9:confirmed', 'ret_cc11', [])),
    ('0x6f3e1e72', 'E8', 'WALK-ONLY', None, ('0x6f3e1d10', '0x6f3e1eb5', 134, 'abde7eadc6094ab0', 'padded55', 'cc9:confirmed', 'ret_cc11', [])),
    ('0x6f3e4aa8', 'E8', 'WALK-ONLY', None, ('0x6f3e4a20', '0x6f3e4c49', 188, '9c9322ede107a51e', 'padded55', 'cc5:confirmed', 'ret_cc7', [])),
    ('0x6f3e4e5e', 'E8', 'WALK-ONLY', None, ('0x6f3e4c50', '0x6f3e4ecc', 184, 'd15cdf5d7c73b5f6', 'padded55', 'cc7:confirmed', 'ret_cc4', [])),
    ('0x6f3e7ee6', 'E8', 'WALK-ONLY', None, ('0x6f3e7df0', '0x6f3e7f14', 106, '527a5511292f65ac', 'padded55', 'cc2:confirmed', 'ret_cc12', [])),
    ('0x6f3ea080', 'E8', 'WALK-ONLY', None, ('0x6f3ea020', '0x6f3ea098', 46, 'fd48edce915ddd26', 'ccrun', 'cc14:confirmed', 'ret_cc8', [])),
    ('0x6f3ea0a9', 'E8', 'WALK-ONLY', None, ('0x6f3ea0a0', '0x6f3ea0be', 13, 'f4f596e356bcb202', 'ccrun', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f3ea0e2', 'E8', 'WALK-ONLY', None, ('0x6f3ea0c0', '0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 'ccrun', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f3ea106', 'E8', 'WALK-ONLY', None, ('0x6f3ea0c0', '0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 'ccrun', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f3ea12a', 'E8', 'WALK-ONLY', None, ('0x6f3ea0c0', '0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 'ccrun', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f3ea14e', 'E8', 'WALK-ONLY', None, ('0x6f3ea0c0', '0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 'ccrun', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f3ea18c', 'E8', 'WALK-ONLY', None, ('0x6f3ea0c0', '0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 'ccrun', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f3ea1b7', 'E8', 'WALK-ONLY', None, ('0x6f3ea0c0', '0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 'ccrun', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f3eab37', 'E8', 'WALK-ONLY', None, ('0x6f3ea640', '0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f3eab4f', 'E8', 'WALK-ONLY', None, ('0x6f3ea640', '0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f3eab67', 'E8', 'WALK-ONLY', None, ('0x6f3ea640', '0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f3eab7f', 'E8', 'WALK-ONLY', None, ('0x6f3ea640', '0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f3eab97', 'E8', 'WALK-ONLY', None, ('0x6f3ea640', '0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f3eabae', 'E8', 'WALK-ONLY', None, ('0x6f3ea640', '0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f3eb790', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eb7b1', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eb7d2', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eb9f5', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eba0d', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eba25', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eba3d', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eba55', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3eba6c', 'E8', 'WALK-ONLY', None, ('0x6f3eb760', '0x6f3ebae2', 313, '355ca240556bb1d7', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f3ebbaf', 'E8', 'WALK-ONLY', None, ('0x6f3ebb90', '0x6f3ebbce', 24, 'dfb77f1fa9843aa6', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f3ebfb7', 'E8', 'WALK-ONLY', None, ('0x6f3ebef0', '0x6f3ec41f', 411, 'd3e828fee3015220', 'padded55', 'cc10:confirmed', 'ret_cc1', [])),
    ('0x6f3ec0cf', 'E8', 'WALK-ONLY', None, ('0x6f3ebef0', '0x6f3ec41f', 411, 'd3e828fee3015220', 'padded55', 'cc10:confirmed', 'ret_cc1', [])),
    ('0x6f3ee4ad', 'E8', 'WALK-ONLY', None, ('0x6f3ee470', '0x6f3ee4dd', 44, 'a0006e0c6e4bb6b6', 'padded55', 'cc6:confirmed', 'ret_cc3', [])),
    ('0x6f3ee4e9', 'E8', 'WALK-ONLY', None, ('0x6f3ee4e0', '0x6f3ee4fe', 13, '98ad2707d17e6f99', 'ccrun', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f3ee8af', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee8c7', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee8df', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee8f7', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee90f', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee927', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee93f', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3ee957', 'E8', 'WALK-ONLY', None, ('0x6f3ee6f0', '0x6f3eea2e', 275, 'e57f5d30ba35e625', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f3eebbd', 'E8', 'WALK-ONLY', None, ('0x6f3eea30', '0x6f3eecaf', 211, '773016818403de93', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f3eebd5', 'E8', 'WALK-ONLY', None, ('0x6f3eea30', '0x6f3eecaf', 211, '773016818403de93', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f3eebed', 'E8', 'WALK-ONLY', None, ('0x6f3eea30', '0x6f3eecaf', 211, '773016818403de93', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f3eec05', 'E8', 'WALK-ONLY', None, ('0x6f3eea30', '0x6f3eecaf', 211, '773016818403de93', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f3eec1d', 'E8', 'WALK-ONLY', None, ('0x6f3eea30', '0x6f3eecaf', 211, '773016818403de93', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f3eec34', 'E8', 'WALK-ONLY', None, ('0x6f3eea30', '0x6f3eecaf', 211, '773016818403de93', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f3ef6f6', 'E8', 'WALK-ONLY', None, ('0x6f3ef680', '0x6f3ef812', 137, 'c5be3ed24473ec50', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f3f060e', 'E8', 'WALK-ONLY', None, ('0x6f3f0360', '0x6f3f08ea', 380, '20625a393dbdc89e', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc6', [])),
    ('0x6f3f6812', 'E8', 'WALK-ONLY', None, ('0x6f3f67c0', '0x6f3f683a', 53, '649536fe4265f918', 'padded55', 'cc9:confirmed', 'ret_cc6', [])),
    ('0x6f3f6892', 'E8', 'WALK-ONLY', None, ('0x6f3f6840', '0x6f3f68ba', 53, '35d1164187d275e3', 'padded55', 'cc6:confirmed', 'ret_cc6', [])),
    ('0x6f3f91ff', 'E8', 'WALK-ONLY', None, ('0x6f3f9170', '0x6f3f9257', 87, '7b9d4e8a692d1587', 'padded55', 'cc12:confirmed', 'ret_cc9', [])),
    ('0x6f3f92c0', 'E8', 'WALK-ONLY', None, ('0x6f3f9260', '0x6f3f9318', 70, '1e71694b71593d83', 'padded55', 'cc9:confirmed', 'ret_cc8', [])),
    ('0x6f3fefbf', 'E8', 'WALK-ONLY', None, ('0x6f3fefa0', '0x6f3ff028', 58, 'e9fb6a7d4d156aee', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f3fefd6', 'E8', 'WALK-ONLY', None, ('0x6f3fefa0', '0x6f3ff028', 58, 'e9fb6a7d4d156aee', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f3fefed', 'E8', 'WALK-ONLY', None, ('0x6f3fefa0', '0x6f3ff028', 58, 'e9fb6a7d4d156aee', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f404d30', 'E8', 'WALK-ONLY', None, ('0x6f404cd0', '0x6f404d68', 62, '11d5c08a0b381bdc', 'padded55', 'cc3:confirmed', 'ret_cc8', [])),
    ('0x6f405352', 'E8', 'WALK-ONLY', None, ('0x6f405270', '0x6f405399', 105, '7b6516ae28446adb', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f405f22', 'E8', 'WALK-ONLY', None, ('0x6f405ed0', '0x6f405fd9', 93, '0a4286692e5aa293', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f4070c5', 'E8', 'WALK-ONLY', None, ('0x6f407000', '0x6f407255', 216, 'fdf3b1a43c3706be', 'padded55', 'cc1:confirmed', 'ret_cc11', [])),
    ('0x6f408225', 'E8', 'WALK-ONLY', None, ('0x6f407f90', '0x6f4082a0', 283, '89b47fbeaf71280f', 'padded55', 'cc14:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f408eb5', 'E8', 'WALK-ONLY', None, ('0x6f408d70', '0x6f408f1f', 127, '1e353de5aa7f5d52', 'padded55', 'cc8:confirmed', 'ret_cc1', [])),
    ('0x6f40bd1c', 'E8', 'WALK-ONLY', None, ('0x6f40bc30', '0x6f40bde6', 154, '4bb3e2118ae4db86', 'padded55', 'cc11:confirmed', 'ret_cc10', [])),
    ('0x6f40c3c0', 'E8', 'WALK-ONLY', None, ('0x6f40c360', '0x6f40c3d8', 46, '17a2ddbb56749501', 'ccrun', 'cc1:confirmed', 'ret_cc8', [])),
    ('0x6f40c411', 'E8', 'WALK-ONLY', None, ('0x6f40c3e0', '0x6f40c4de', 102, '0e8ac50c9c9788ce', 'ccrun', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f40c435', 'E8', 'WALK-ONLY', None, ('0x6f40c3e0', '0x6f40c4de', 102, '0e8ac50c9c9788ce', 'ccrun', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f40c459', 'E8', 'WALK-ONLY', None, ('0x6f40c3e0', '0x6f40c4de', 102, '0e8ac50c9c9788ce', 'ccrun', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f40c47d', 'E8', 'WALK-ONLY', None, ('0x6f40c3e0', '0x6f40c4de', 102, '0e8ac50c9c9788ce', 'ccrun', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f40c4ac', 'E8', 'WALK-ONLY', None, ('0x6f40c3e0', '0x6f40c4de', 102, '0e8ac50c9c9788ce', 'ccrun', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f412b24', 'E8', 'WALK-ONLY', None, ('0x6f412b00', '0x6f412bac', 70, '69bdda3c3f2e2e57', 'padded55', 'cc12:confirmed', 'ret_cc4', [])),
    ('0x6f412be2', 'E8', 'WALK-ONLY', None, ('0x6f412bb0', '0x6f412cdc', 107, 'ca9a126f399a3843', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f412fe6', 'E8', 'WALK-ONLY', None, ('0x6f412f90', '0x6f41310d', 130, '48384de73bd80dd5', 'padded55', 'cc13:confirmed', 'ret_cc3', [])),
    ('0x6f413087', 'E8', 'WALK-ONLY', None, ('0x6f412f90', '0x6f41310d', 130, '48384de73bd80dd5', 'padded55', 'cc13:confirmed', 'ret_cc3', [])),
    ('0x6f4136e8', 'E8', 'WALK-ONLY', None, ('0x6f4136b0', '0x6f41375a', 61, 'eab70d412c31742f', 'padded55', 'cc1:confirmed', 'ret_cc6', [])),
    ('0x6f41386a', 'E8', 'WALK-ONLY', None, ('0x6f413760', '0x6f413913', 145, '29e5de40346b65a3', 'padded55', 'cc6:confirmed', 'ret_cc13', [])),
    ('0x6f413b97', 'E8', 'WALK-ONLY', None, ('0x6f413af0', '0x6f413c1f', 102, '28bf16cf96b3f25d', 'padded55', 'cc10:confirmed', 'ret_cc1', [])),
    ('0x6f413c45', 'E8', 'WALK-ONLY', None, ('0x6f413c20', '0x6f413ceb', 75, '6912bd661f1379ab', 'padded55', 'cc1:confirmed', 'ret_cc5', [])),
    ('0x6f413c6f', 'E8', 'WALK-ONLY', None, ('0x6f413c20', '0x6f413ceb', 75, '6912bd661f1379ab', 'padded55', 'cc1:confirmed', 'ret_cc5', [])),
    ('0x6f413c97', 'E8', 'WALK-ONLY', None, ('0x6f413c20', '0x6f413ceb', 75, '6912bd661f1379ab', 'padded55', 'cc1:confirmed', 'ret_cc5', [])),
    ('0x6f413d7e', 'E8', 'WALK-ONLY', None, ('0x6f413d30', '0x6f413e06', 78, '20242bf529b7e873', 'padded55', 'cc13:confirmed', 'ret_cc10', [])),
    ('0x6f414d60', 'E8', 'WALK-ONLY', None, ('0x6f414cb0', '0x6f414d90', 93, 'f410ac3177f710a0', 'padded55', 'cc11:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f41572a', 'E8', 'WALK-ONLY', None, ('0x6f4156c0', '0x6f41584a', 124, '275e223bee11f505', 'padded55', 'cc13:confirmed', 'ret_cc6', [])),
    ('0x6f41637d', 'E8', 'WALK-ONLY', None, ('0x6f4162d0', '0x6f4163ff', 97, '8e6c72f0858138de', 'padded55', 'cc12:confirmed', 'ret_cc1', [])),
    ('0x6f41651b', 'E8', 'WALK-ONLY', None, ('0x6f416400', '0x6f41665a', 195, 'd87eca7709f8b0af', 'padded55', 'cc1:confirmed', 'ret_cc6', [])),
    ('0x6f4168ed', 'E8', 'WALK-ONLY', None, ('0x6f416860', '0x6f4169d8', 123, 'ee3ef20b6f369bcc', 'padded55', 'cc15:confirmed', 'ret_cc8', [])),
    ('0x6f41753b', 'E8', 'WALK-ONLY', None, ('0x6f4174b0', '0x6f4175d7', 102, '9370303837ed0859', 'padded55', 'cc4:confirmed', 'ret_cc9', [])),
    ('0x6f41764d', 'E8', 'WALK-ONLY', None, ('0x6f417610', '0x6f41777e', 130, '5934ceabda864457', 'padded55', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f417740', 'E8', 'WALK-ONLY', None, ('0x6f417610', '0x6f41777e', 130, '5934ceabda864457', 'padded55', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f418ac8', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418ae0', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418af8', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418b10', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418b28', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418b40', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418b58', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418b70', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f418c79', 'E8', 'WALK-ONLY', None, ('0x6f4187d0', '0x6f418ca8', 413, '0cdbc6b702b5f791', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f41914e', 'E8', 'WALK-ONLY', None, ('0x6f4190a0', '0x6f41922a', 133, '7d80ae4d4b7e88d3', 'padded55', 'cc4:confirmed', 'ret_cc6', [])),
    ('0x6f41992b', 'E8', 'WALK-ONLY', None, ('0x6f4196d0', '0x6f4199ca', 224, '3d52214879ade085', 'padded55', 'cc1:confirmed', 'ret_cc6', [])),
    ('0x6f419998', 'E8', 'WALK-ONLY', None, ('0x6f4196d0', '0x6f4199ca', 224, '3d52214879ade085', 'padded55', 'cc1:confirmed', 'ret_cc6', [])),
    ('0x6f41a4b2', 'E8', 'WALK-ONLY', None, ('0x6f41a3a0', '0x6f41a7b7', 303, '1c7fcdd9172d1322', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f41aad1', 'E8', 'WALK-ONLY', None, ('0x6f41aa50', '0x6f41ab7d', 102, '5a2c3b594b6fef6c', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f41abc8', 'E8', 'WALK-ONLY', None, ('0x6f41ab80', '0x6f41acb5', 102, '2b4ab88ed3910bcf', 'padded55', 'cc3:confirmed', 'ret_cc11', [])),
    ('0x6f41cb65', 'E8', 'WALK-ONLY', None, ('0x6f41cac0', '0x6f41cba0', 86, 'c1ba02b794c21073', 'padded55', 'cc4:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f41ce00', 'E8', 'WALK-ONLY', None, ('0x6f41cbd0', '0x6f41cf46', 313, '5fb031f9306eaaf1', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f41d03e', 'E8', 'WALK-ONLY', None, ('0x6f41cfd0', '0x6f41d057', 56, 'd99ca208814dc5b1', 'padded55', 'cc6:confirmed', 'ret_cc9', [])),
    ('0x6f41d362', 'E8', 'WALK-ONLY', None, ('0x6f41d310', '0x6f41d3fb', 85, '2f7ac8b53b8b28ee', 'padded55', 'cc8:confirmed', 'ret_cc5', [])),
    ('0x6f41d3b4', 'E8', 'WALK-ONLY', None, ('0x6f41d310', '0x6f41d3fb', 85, '2f7ac8b53b8b28ee', 'padded55', 'cc8:confirmed', 'ret_cc5', [])),
    ('0x6f41da2d', 'E8', 'WALK-ONLY', None, ('0x6f41da10', '0x6f41dac5', 78, '1b528aa9afc4449d', 'padded55', 'cc14:confirmed', 'ret_cc11', [])),
    ('0x6f46db28', 'E8', 'WALK-ONLY', None, ('0x6f46daf0', '0x6f46dc4a', 126, '4deb5b4b936c4c1c', 'padded55', 'cc13:confirmed', 'ret_cc6', [])),
    ('0x6f46db78', 'E8', 'WALK-ONLY', None, ('0x6f46daf0', '0x6f46dc4a', 126, '4deb5b4b936c4c1c', 'padded55', 'cc13:confirmed', 'ret_cc6', [])),
    ('0x6f46e198', 'E8', 'WALK-ONLY', None, ('0x6f46e150', '0x6f46e1c7', 45, 'e37eb3fa84c7ddf9', 'padded55', 'cc3:confirmed', 'ret_cc9', [])),
    ('0x6f46e583', 'E8', 'WALK-ONLY', None, ('0x6f46e570', '0x6f46e596', 16, 'dd3f88f26649d859', 'ccrun', 'cc4:confirmed', 'ret_cc10', [])),
    ('0x6f46e5ff', 'E8', 'WALK-ONLY', None, ('0x6f46e5a0', '0x6f46e624', 57, 'b78b79b828b42110', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f46fc0d', 'E8', 'WALK-ONLY', None, ('0x6f46fbf0', '0x6f46fc4a', 38, '3f51511566761f86', 'padded55', 'cc13:confirmed', 'ret_cc6', [])),
    ('0x6f46ffd3', 'E8', 'WALK-ONLY', None, ('0x6f46ffc0', '0x6f46fff1', 20, 'ee63e83b3573e6d0', 'ccrun', 'cc11:confirmed', 'ret_cc15', [])),
    ('0x6f470c8d', 'E8', 'WALK-ONLY', None, ('0x6f470c80', '0x6f470c99', 10, 'e25a86a7d5c26081', 'ccrun', 'cc5:confirmed', 'ret_cc7', [])),
    ('0x6f471843', 'E8', 'WALK-ONLY', None, ('0x6f471810', '0x6f4718bb', 64, '0bc584d484994b3c', 'padded55', 'cc4:confirmed', 'ret_cc5', [])),
    ('0x6f471979', 'E8', 'WALK-ONLY', None, ('0x6f471940', '0x6f471a16', 74, '5581718a8b530dc7', 'padded55', 'cc15:confirmed', 'ret_cc10', [])),
    ('0x6f471aa4', 'E8', 'WALK-ONLY', None, ('0x6f471a90', '0x6f471b04', 46, '24ee6936472d73da', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc12', [])),
    ('0x6f471b20', 'E8', 'WALK-ONLY', None, ('0x6f471b10', '0x6f471b35', 15, '5146fe0511ea6851', 'padded55', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f471bc3', 'E8', 'WALK-ONLY', None, ('0x6f471b90', '0x6f471c3b', 64, 'edc521526b16c1b7', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc5', [])),
    ('0x6f47a247', 'E8', 'WALK-ONLY', None, ('0x6f47a160', '0x6f47a2f0', 148, 'f922a13ad2fa5a8a', 'padded55', 'cc10:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f47b8e9', 'E8', 'WALK-ONLY', None, ('0x6f47b8c0', '0x6f47b8fe', 26, '69cd18b42ffc2230', 'ccrun', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f47bd17', 'E8', 'WALK-ONLY', None, ('0x6f47bc80', '0x6f47bdb4', 102, '4a09e2d8111e8e7d', 'padded55', 'cc2:confirmed', 'ret_cc12', [])),
    ('0x6f480557', 'E8', 'AGREE', ('0x6f47ff50', '0x6f4809fb', 'probe_battle_carry15_ev.py'), ('0x6f47ff50', '0x6f4809fb', 768, 'd2e9b87088737978', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f480611', 'E8', 'AGREE', ('0x6f47ff50', '0x6f4809fb', 'probe_battle_carry15_ev.py'), ('0x6f47ff50', '0x6f4809fb', 768, 'd2e9b87088737978', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f4806a2', 'E8', 'AGREE', ('0x6f47ff50', '0x6f4809fb', 'probe_battle_carry15_ev.py'), ('0x6f47ff50', '0x6f4809fb', 768, 'd2e9b87088737978', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f4806c3', 'E8', 'AGREE', ('0x6f47ff50', '0x6f4809fb', 'probe_battle_carry15_ev.py'), ('0x6f47ff50', '0x6f4809fb', 768, 'd2e9b87088737978', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f4806e2', 'E8', 'AGREE', ('0x6f47ff50', '0x6f4809fb', 'probe_battle_carry15_ev.py'), ('0x6f47ff50', '0x6f4809fb', 768, 'd2e9b87088737978', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f4806fb', 'E8', 'AGREE', ('0x6f47ff50', '0x6f4809fb', 'probe_battle_carry15_ev.py'), ('0x6f47ff50', '0x6f4809fb', 768, 'd2e9b87088737978', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f49b3bd', 'E8', 'WALK-ONLY', None, ('0x6f49b330', '0x6f49b48c', 124, 'b900b3965b28810d', 'padded55', 'cc11:confirmed', 'ret_cc4', [])),
    ('0x6f49b505', 'E8', 'WALK-ONLY', None, ('0x6f49b490', '0x6f49b605', 120, '1363ba1fcac67e88', 'padded55', 'cc4:confirmed', 'ret_cc11', [])),
    ('0x6f49b54c', 'E8', 'WALK-ONLY', None, ('0x6f49b490', '0x6f49b605', 120, '1363ba1fcac67e88', 'padded55', 'cc4:confirmed', 'ret_cc11', [])),
    ('0x6f49b6b2', 'E8', 'WALK-ONLY', None, ('0x6f49b610', '0x6f49b79d', 144, '823af9c7873d41cc', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f49b842', 'E8', 'WALK-ONLY', None, ('0x6f49b7a0', '0x6f49b92d', 144, 'aab6311752d2cca2', 'padded55', 'cc3:confirmed', 'ret_cc3', [])),
    ('0x6f49b9a0', 'E8', 'WALK-ONLY', None, ('0x6f49b930', '0x6f49baec', 162, 'bd6547adf8f1065a', 'padded55', 'cc3:confirmed', 'ret_cc4', [])),
    ('0x6f49ba8d', 'E8', 'WALK-ONLY', None, ('0x6f49b930', '0x6f49baec', 162, 'bd6547adf8f1065a', 'padded55', 'cc3:confirmed', 'ret_cc4', [])),
    ('0x6f49bb60', 'E8', 'WALK-ONLY', None, ('0x6f49baf0', '0x6f49bcac', 162, '448db72be2e7ff7b', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f49bc4d', 'E8', 'WALK-ONLY', None, ('0x6f49baf0', '0x6f49bcac', 162, '448db72be2e7ff7b', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f49bd18', 'E8', 'WALK-ONLY', None, ('0x6f49bcb0', '0x6f49bd8e', 82, '87d0c6e28eeb08d7', 'padded55', 'cc4:confirmed', 'ret_cc2', [])),
    ('0x6f49bdf8', 'E8', 'WALK-ONLY', None, ('0x6f49bd90', '0x6f49be6e', 82, '11450ecb509c6e1f', 'padded55', 'cc2:confirmed', 'ret_cc2', [])),
    ('0x6f49beda', 'E8', 'WALK-ONLY', None, ('0x6f49be70', '0x6f49bf50', 83, '6e78fcf0230ccc2d', 'padded55', 'cc2:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f49bfba', 'E8', 'WALK-ONLY', None, ('0x6f49bf50', '0x6f49c030', 83, '7df2aa27b0dee16e', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f49c117', 'E8', 'WALK-ONLY', None, ('0x6f49c030', '0x6f49c1c8', 150, 'bbd3c6ab20053523', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f49c4d9', 'E8', 'WALK-ONLY', None, ('0x6f49c4c0', '0x6f49c52c', 47, 'e372db5e2f9ad867', 'padded55', 'cc9:confirmed', 'ret_cc4', [])),
    ('0x6f49c549', 'E8', 'WALK-ONLY', None, ('0x6f49c530', '0x6f49c5a8', 51, '456b10a0aba4d8f2', 'padded55', 'cc4:confirmed', 'ret_cc8', [])),
    ('0x6f49c66a', 'E8', 'WALK-ONLY', None, ('0x6f49c650', '0x6f49c70d', 65, '49d346356b53d12f', 'padded55', 'cc15:confirmed', 'ret_cc3', [])),
    ('0x6f49c72a', 'E8', 'WALK-ONLY', None, ('0x6f49c710', '0x6f49c77b', 41, '32105163597759ce', 'padded55', 'cc3:confirmed', 'ret_cc5', [])),
    ('0x6f49c7f7', 'E8', 'WALK-ONLY', None, ('0x6f49c780', '0x6f49c885', 95, 'd77f695ccdf8f94b', 'padded55', 'cc5:confirmed', 'ret_cc11', [])),
    ('0x6f49c811', 'E8', 'WALK-ONLY', None, ('0x6f49c780', '0x6f49c885', 95, 'd77f695ccdf8f94b', 'padded55', 'cc5:confirmed', 'ret_cc11', [])),
    ('0x6f49c8ff', 'E8', 'WALK-ONLY', None, ('0x6f49c890', '0x6f49c985', 89, '0e08f05786c66304', 'padded55', 'cc11:confirmed', 'ret_cc11', [])),
    ('0x6f49c9a9', 'E8', 'WALK-ONLY', None, ('0x6f49c990', '0x6f49ca0e', 53, '3777c24fa8c47af4', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f49caea', 'E8', 'WALK-ONLY', None, ('0x6f49cab0', '0x6f49cb59', 67, '19d2597a8f84ee5e', 'padded55', 'cc15:confirmed', 'ret_cc7', [])),
    ('0x6f49cb9a', 'E8', 'WALK-ONLY', None, ('0x6f49cb60', '0x6f49cc09', 67, '8c6d289f84d10dc5', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f49cc29', 'E8', 'WALK-ONLY', None, ('0x6f49cc10', '0x6f49cc88', 51, '6805b4660db16d26', 'padded55', 'cc7:confirmed', 'ret_cc8', [])),
    ('0x6f49cf67', 'E8', 'WALK-ONLY', None, ('0x6f49ceb0', '0x6f49d072', 155, '12fc8914be29d5db', 'padded55', 'cc2:confirmed', 'ret_cc14', [])),
    ('0x6f49da70', 'E8', 'WALK-ONLY', None, ('0x6f49d9c0', '0x6f49daf3', 115, '63759c190fe51600', 'padded55', 'cc2:confirmed', 'ret_cc13', [])),
    ('0x6f49f907', 'E8', 'WALK-ONLY', None, ('0x6f49f8c0', '0x6f49f957', 57, 'e80af4ddcb396e1c', 'ccrun', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f49f9ae', 'E8', 'WALK-ONLY', None, ('0x6f49f960', '0x6f49fa76', 96, '2a3dfc66281776f7', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f4a04aa', 'E8', 'WALK-ONLY', None, ('0x6f4a0440', '0x6f4a04cf', 59, '8bc2cfa8a5d927bb', 'padded55', 'cc12:confirmed', 'ret_cc1', [])),
    ('0x6f4a080e', 'E8', 'WALK-ONLY', None, ('0x6f4a07d0', '0x6f4a086f', 65, 'a264d4f16b9a14ab', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f4a0827', 'E8', 'WALK-ONLY', None, ('0x6f4a07d0', '0x6f4a086f', 65, 'a264d4f16b9a14ab', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f4a083e', 'E8', 'WALK-ONLY', None, ('0x6f4a07d0', '0x6f4a086f', 65, 'a264d4f16b9a14ab', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f4a0855', 'E8', 'WALK-ONLY', None, ('0x6f4a07d0', '0x6f4a086f', 65, 'a264d4f16b9a14ab', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f4a14e0', 'E8', 'WALK-ONLY', None, ('0x6f4a13f0', '0x6f4a1555', 123, '56513196609faacc', 'padded55', 'cc11:confirmed', 'ret_cc11', [])),
    ('0x6f4a15a1', 'E8', 'WALK-ONLY', None, ('0x6f4a1570', '0x6f4a15b9', 31, 'cc4e9e915577192d', 'padded55', 'cc8:confirmed', 'ret_cc7', [])),
    ('0x6f4a1742', 'E8', 'WALK-ONLY', None, ('0x6f4a1660', '0x6f4a1782', 115, 'eba5fa9414771fa7', 'padded55', 'cc14:confirmed', 'ret_cc14', [])),
    ('0x6f4a1c44', 'E8', 'WALK-ONLY', None, ('0x6f4a1c30', '0x6f4a1c56', 15, '449322372e3bc3bd', 'padded55', 'cc11:confirmed', 'ret_cc10', [])),
    ('0x6f4a20bc', 'E8', 'WALK-ONLY', None, ('0x6f4a1e80', '0x6f4a21a9', 274, 'f45ac08dacfae624', 'padded55', 'cc3:confirmed', 'ret_cc7', [])),
    ('0x6f4aabe8', 'E8', 'WALK-ONLY', None, ('0x6f4aaba0', '0x6f4aacdf', 106, '9230db49f4e081f8', 'padded55', 'cc9:confirmed', 'ret_cc1', [])),
    ('0x6f4aad0f', 'E8', 'WALK-ONLY', None, ('0x6f4aacf0', '0x6f4aad22', 21, 'cdf64bbb500c6acd', 'ccrun', 'cc15:confirmed', 'ret_cc14', [])),
    ('0x6f4aadf0', 'E8', 'WALK-ONLY', None, ('0x6f4aad80', '0x6f4aae54', 79, 'b28b432bdfb064ee', 'padded55', 'cc13:confirmed', 'ret_cc12', [])),
    ('0x6f4ab10d', 'E8', 'WALK-ONLY', None, ('0x6f4ab0b0', '0x6f4ab247', 139, 'bd1a29280dd9f930', 'padded55', 'cc13:confirmed', 'ret_cc9', [])),
    ('0x6f4abbb8', 'E8', 'WALK-ONLY', None, ('0x6f4abb00', '0x6f4abc23', 115, 'dfcbaa7a394e5474', 'padded55', 'cc5:confirmed', 'ret_cc13', [])),
    ('0x6f4abdb5', 'E8', 'WALK-ONLY', None, ('0x6f4abcc0', '0x6f4abe76', 159, '638dc42528f8151f', 'padded55', 'cc7:confirmed', 'ret_cc10', [])),
    ('0x6f4abddd', 'E8', 'WALK-ONLY', None, ('0x6f4abcc0', '0x6f4abe76', 159, '638dc42528f8151f', 'padded55', 'cc7:confirmed', 'ret_cc10', [])),
    ('0x6f4ac5ce', 'E8', 'WALK-ONLY', None, ('0x6f4ac5a0', '0x6f4ac5ff', 37, 'a0632f6ff182f5e9', 'ccrun', 'cc15:confirmed', 'ret_cc1', [])),
    ('0x6f4ac5ed', 'E8', 'WALK-ONLY', None, ('0x6f4ac5a0', '0x6f4ac5ff', 37, 'a0632f6ff182f5e9', 'ccrun', 'cc15:confirmed', 'ret_cc1', [])),
    ('0x6f4ac92d', 'E8', 'WALK-ONLY', None, ('0x6f4ac8e0', '0x6f4aca35', 122, '40467504c9048dec', 'padded55', 'cc11:confirmed', 'ret_cc11', [])),
    ('0x6f4acc17', 'E8', 'WALK-ONLY', None, ('0x6f4aca40', '0x6f4accd6', 226, 'f337f1cd1764bcae', 'padded55', 'cc11:confirmed', 'ret_cc10', [])),
    ('0x6f4ad0be', 'E8', 'WALK-ONLY', None, ('0x6f4acf10', '0x6f4ad1df', 257, '5b2e6058f523d64a', 'padded55', 'cc6:confirmed', 'ret_cc1', [])),
    ('0x6f4ad111', 'E8', 'WALK-ONLY', None, ('0x6f4acf10', '0x6f4ad1df', 257, '5b2e6058f523d64a', 'padded55', 'cc6:confirmed', 'ret_cc1', [])),
    ('0x6f4add63', 'E8', 'WALK-ONLY', None, ('0x6f4adcf0', '0x6f4addcb', 89, '130e668643e3f3a0', 'padded55', 'cc12:confirmed', 'ret_cc5', [])),
    ('0x6f4ae22a', 'E8', 'WALK-ONLY', None, ('0x6f4ae140', '0x6f4ae2c1', 130, '906f46c3e992853b', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f4ae378', 'E8', 'WALK-ONLY', None, ('0x6f4ae2d0', '0x6f4ae3e5', 114, '9dff3754693f1da7', 'padded55', 'cc15:confirmed', 'ret_cc11', [])),
    ('0x6f4ae40f', 'E8', 'WALK-ONLY', None, ('0x6f4ae3f0', '0x6f4ae425', 22, 'e6d496fd8e4f83ff', 'ccrun', 'cc11:confirmed', 'ret_cc11', [])),
    ('0x6f4aeba9', 'E8', 'WALK-ONLY', None, ('0x6f4aeb80', '0x6f4aebcd', 32, '5583bbbd733be3cd', 'ccrun', 'cc2:confirmed', 'ret_cc3', [])),
    ('0x6f4aec5f', 'E8', 'WALK-ONLY', None, ('0x6f4aebe0', '0x6f4aed59', 133, '7ee470cb65d40f59', 'padded55', 'cc11:confirmed', 'ret_cc7', [])),
    ('0x6f4aec77', 'E8', 'WALK-ONLY', None, ('0x6f4aebe0', '0x6f4aed59', 133, '7ee470cb65d40f59', 'padded55', 'cc11:confirmed', 'ret_cc7', [])),
    ('0x6f4af216', 'E8', 'WALK-ONLY', None, ('0x6f4af1b0', '0x6f4af304', 119, '430b2413fdce61a8', 'seamless55', 'seamless:jmp_rel32:confirmed', 'ret_cc12', [])),
    ('0x6f4af2b1', 'E8', 'WALK-ONLY', None, ('0x6f4af1b0', '0x6f4af304', 119, '430b2413fdce61a8', 'seamless55', 'seamless:jmp_rel32:confirmed', 'ret_cc12', [])),
    ('0x6f4af9b3', 'E8', 'WALK-ONLY', None, ('0x6f4af930', '0x6f4afa3e', 100, '28a8cc10a86062d0', 'padded55', 'cc14:confirmed', 'ret_cc2', [])),
    ('0x6f4afd39', 'E8', 'WALK-ONLY', None, ('0x6f4afce0', '0x6f4afe6c', 144, 'a455e1d0c33e7141', 'padded55', 'cc10:confirmed', 'ret_cc4', [])),
    ('0x6f4afdef', 'E8', 'WALK-ONLY', None, ('0x6f4afce0', '0x6f4afe6c', 144, 'a455e1d0c33e7141', 'padded55', 'cc10:confirmed', 'ret_cc4', [])),
    ('0x6f4b0507', 'E8', 'WALK-ONLY', None, ('0x6f4b0460', '0x6f4b0638', 164, '63e65d55456e5b70', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f4b9b53', 'E8', 'WALK-ONLY', None, ('0x6f4b9b30', '0x6f4b9b6b', 23, '7ced5d4c1e124dc9', 'ccrun', 'cc12:confirmed', 'jmp_tail_cc5', [])),
    ('0x6f4be8a1', 'E8', 'WALK-ONLY', None, ('0x6f4be810', '0x6f4be978', 127, '52942bcd4f970785', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f4bf369', 'E8', 'WALK-ONLY', None, ('0x6f4bf280', '0x6f4bf3e5', 127, '85c867dd983b5a7c', 'padded55', 'cc5:confirmed', 'ret_cc11', [])),
    ('0x6f4c510a', 'E8', 'WALK-ONLY', None, ('0x6f4c50b0', '0x6f4c51fd', 108, 'a743e8421f1ee6ab', 'padded55', 'cc4:confirmed', 'ret_cc3', [])),
    ('0x6f4c6c3b', 'E8', 'WALK-ONLY', None, ('0x6f4c6c00', '0x6f4c6d24', 111, 'b5fb4520f4b9899c', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f4c6c53', 'E8', 'WALK-ONLY', None, ('0x6f4c6c00', '0x6f4c6d24', 111, 'b5fb4520f4b9899c', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f4c6c6b', 'E8', 'WALK-ONLY', None, ('0x6f4c6c00', '0x6f4c6d24', 111, 'b5fb4520f4b9899c', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f4c6c83', 'E8', 'WALK-ONLY', None, ('0x6f4c6c00', '0x6f4c6d24', 111, 'b5fb4520f4b9899c', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f4c6c9a', 'E8', 'WALK-ONLY', None, ('0x6f4c6c00', '0x6f4c6d24', 111, 'b5fb4520f4b9899c', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f4c6cb1', 'E8', 'WALK-ONLY', None, ('0x6f4c6c00', '0x6f4c6d24', 111, 'b5fb4520f4b9899c', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f4c6fbb', 'E8', 'WALK-ONLY', None, ('0x6f4c6fa0', '0x6f4c7051', 68, 'e1fc8f0f339104ac', 'padded55', 'cc1:confirmed', 'ret_cc15', [])),
    ('0x6f4c70a9', 'E8', 'WALK-ONLY', None, ('0x6f4c7090', '0x6f4c715c', 71, '7f354c5922935a48', 'padded55', 'cc13:confirmed', 'ret_cc4', [])),
    ('0x6f4c7406', 'E8', 'WALK-ONLY', None, ('0x6f4c73e0', '0x6f4c7425', 27, 'bb0dce77687eba50', 'ccrun', 'cc10:confirmed', 'ret_cc11', [])),
    ('0x6f4c7464', 'E8', 'WALK-ONLY', None, ('0x6f4c7430', '0x6f4c74e4', 71, 'c8a4b05d16edad15', 'padded55', 'cc11:confirmed', 'ret_cc12', [])),
    ('0x6f4c74a2', 'E8', 'WALK-ONLY', None, ('0x6f4c7430', '0x6f4c74e4', 71, 'c8a4b05d16edad15', 'padded55', 'cc11:confirmed', 'ret_cc12', [])),
    ('0x6f4c8efa', 'E8', 'WALK-ONLY', None, ('0x6f4c8ee0', '0x6f4c8f3d', 37, 'a1ab31644f1cb1c4', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f4c8f5a', 'E8', 'WALK-ONLY', None, ('0x6f4c8f40', '0x6f4c8f9d', 37, 'a486831ae3f7aeef', 'padded55', 'cc3:confirmed', 'ret_cc3', [])),
    ('0x6f4c8fe5', 'E8', 'WALK-ONLY', None, ('0x6f4c8fa0', '0x6f4c91f3', 210, '6ed0718ddd015931', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f4cb824', 'E8', 'WALK-ONLY', None, ('0x6f4cb810', '0x6f4cb84d', 21, '1ef9ea120832321e', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f4cb864', 'E8', 'WALK-ONLY', None, ('0x6f4cb850', '0x6f4cb88d', 21, '85725cbf554de4d1', 'padded55', 'cc3:confirmed', 'ret_cc3', [])),
    ('0x6f4cbbff', 'E8', 'WALK-ONLY', None, ('0x6f4cbbe0', '0x6f4cbc12', 21, '4d7392479e561b4f', 'ccrun', 'cc9:confirmed', 'ret_cc14', [])),
    ('0x6f4d02e1', 'E8', 'WALK-ONLY', None, ('0x6f4d02c0', '0x6f4d0303', 26, '790792c34e6dc56b', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f4d0cf6', 'E8', 'WALK-ONLY', None, ('0x6f4d0c60', '0x6f4d10a3', 371, '0e534b7e643703cf', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f4d0d25', 'E8', 'WALK-ONLY', None, ('0x6f4d0c60', '0x6f4d10a3', 371, '0e534b7e643703cf', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f4d200f', 'E8', 'WALK-ONLY', None, ('0x6f4d1fc0', '0x6f4d2099', 87, '21e144eec593fe50', 'padded55', 'cc15:confirmed', 'ret_cc7', [])),
    ('0x6f4d277b', 'E8', 'WALK-ONLY', None, ('0x6f4d2740', '0x6f4d2864', 111, '7f72563aaed42da0', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f4d2793', 'E8', 'WALK-ONLY', None, ('0x6f4d2740', '0x6f4d2864', 111, '7f72563aaed42da0', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f4d27ab', 'E8', 'WALK-ONLY', None, ('0x6f4d2740', '0x6f4d2864', 111, '7f72563aaed42da0', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f4d27c3', 'E8', 'WALK-ONLY', None, ('0x6f4d2740', '0x6f4d2864', 111, '7f72563aaed42da0', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f4d27da', 'E8', 'WALK-ONLY', None, ('0x6f4d2740', '0x6f4d2864', 111, '7f72563aaed42da0', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f4d27f1', 'E8', 'WALK-ONLY', None, ('0x6f4d2740', '0x6f4d2864', 111, '7f72563aaed42da0', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f4e31b0', 'E8', 'WALK-ONLY', None, ('0x6f4e3170', '0x6f4e31e9', 48, '0a12e4e6db872fa9', 'padded55', 'cc11:confirmed', 'ret_cc7', [])),
    ('0x6f4e31c7', 'E8', 'WALK-ONLY', None, ('0x6f4e3170', '0x6f4e31e9', 48, '0a12e4e6db872fa9', 'padded55', 'cc11:confirmed', 'ret_cc7', [])),
    ('0x6f4e340b', 'E8', 'WALK-ONLY', None, ('0x6f4e3330', '0x6f4e348e', 127, '57786acc7ed44297', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f4e3519', 'E8', 'WALK-ONLY', None, ('0x6f4e3500', '0x6f4e357e', 53, 'b771a6a6f05df037', 'padded55', 'cc8:confirmed', 'ret_cc2', [])),
    ('0x6f4e375d', 'E8', 'WALK-ONLY', None, ('0x6f4e36d0', '0x6f4e37e1', 109, '867406c1f64e7239', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f4e3999', 'E8', 'WALK-ONLY', None, ('0x6f4e3980', '0x6f4e39fe', 53, '4553c6b5d154c832', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f4e3ad9', 'E8', 'WALK-ONLY', None, ('0x6f4e3ac0', '0x6f4e3b35', 50, 'bd278585f54e7b51', 'padded55', 'cc11:confirmed', 'ret_cc11', [])),
    ('0x6f4e4109', 'E8', 'WALK-ONLY', None, ('0x6f4e40f0', '0x6f4e415c', 47, '93d18830bc914b4d', 'padded55', 'cc3:confirmed', 'ret_cc4', [])),
    ('0x6f4e5180', 'E8', 'WALK-ONLY', None, ('0x6f4e5140', '0x6f4e527b', 120, 'd33002c7d29755f5', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f4e521e', 'E8', 'WALK-ONLY', None, ('0x6f4e5140', '0x6f4e527b', 120, 'd33002c7d29755f5', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f4e5328', 'E8', 'WALK-ONLY', None, ('0x6f4e5280', '0x6f4e5338', 68, '1419e1a08eaed74e', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f4e6d2e', 'E8', 'WALK-ONLY', None, ('0x6f4e6b20', '0x6f4e6da8', 240, '7e449edeb375c591', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f4e6eb7', 'E8', 'WALK-ONLY', None, ('0x6f4e6ea0', '0x6f4e6f10', 47, '60b1768693abce56', 'padded55', 'cc8:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f4e6edd', 'E8', 'WALK-ONLY', None, ('0x6f4e6ea0', '0x6f4e6f10', 47, '60b1768693abce56', 'padded55', 'cc8:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f4edb83', 'E8', 'WALK-ONLY', None, ('0x6f4edb10', '0x6f4edc0f', 101, 'dcdb31e8f496daee', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc1', [])),
    ('0x6f4eddaf', 'E8', 'WALK-ONLY', None, ('0x6f4edd20', '0x6f4ede27', 107, 'a8fac3d50b7ee691', 'padded55', 'cc12:confirmed', 'ret_cc9', [])),
    ('0x6f4ee0d7', 'E8', 'WALK-ONLY', None, ('0x6f4ee0c0', '0x6f4ee0fd', 26, 'e50fe703e5480c35', 'padded55', 'cc5:confirmed', 'ret_cc3', [])),
    ('0x6f4eea50', 'E8', 'WALK-ONLY', None, ('0x6f4ee9d0', '0x6f4eebc3', 194, '52b54c9a8cd596e2', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f4eeae3', 'E8', 'WALK-ONLY', None, ('0x6f4ee9d0', '0x6f4eebc3', 194, '52b54c9a8cd596e2', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f4eeafb', 'E8', 'WALK-ONLY', None, ('0x6f4ee9d0', '0x6f4eebc3', 194, '52b54c9a8cd596e2', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f4eede1', 'E8', 'WALK-ONLY', None, ('0x6f4eed70', '0x6f4eee38', 79, '246c95c8a2222f25', 'padded55', 'cc7:confirmed', 'ret_cc8', [])),
    ('0x6f4ef33a', 'E8', 'WALK-ONLY', None, ('0x6f4ef270', '0x6f4ef42e', 155, '963427bd6e963324', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f4ef35c', 'E8', 'WALK-ONLY', None, ('0x6f4ef270', '0x6f4ef42e', 155, '963427bd6e963324', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f4ef37d', 'E8', 'WALK-ONLY', None, ('0x6f4ef270', '0x6f4ef42e', 155, '963427bd6e963324', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f4f0339', 'E8', 'WALK-ONLY', None, ('0x6f4f02f0', '0x6f4f03ed', 92, '07cac2d52df837cb', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f4f0350', 'E8', 'WALK-ONLY', None, ('0x6f4f02f0', '0x6f4f03ed', 92, '07cac2d52df837cb', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f4f09e0', 'E8', 'WALK-ONLY', None, ('0x6f4f0930', '0x6f4f0a64', 111, '08bde5b6e098e79f', 'padded55', 'cc4:confirmed', 'ret_cc12', [])),
    ('0x6f4f0c3c', 'E8', 'WALK-ONLY', None, ('0x6f4f0be0', '0x6f4f0d62', 131, '9f966609aa4556b6', 'padded55', 'cc5:confirmed', 'ret_cc14', [])),
    ('0x6f4f71cc', 'E8', 'WALK-ONLY', None, ('0x6f4f71b0', '0x6f4f71d5', 15, 'b756708b9a4eb194', 'padded55', 'cc8:confirmed', 'ret_cc11', [])),
    ('0x6f4f966b', 'E8', 'WALK-ONLY', None, ('0x6f4f94c0', '0x6f4f96fb', 198, '87e1f1e041b0247e', 'padded55', 'cc7:confirmed', 'ret_cc5', [])),
    ('0x6f4fbad4', 'E8', 'WALK-ONLY', None, ('0x6f4fba60', '0x6f4fbbc9', 124, 'ee7d15aaab23680f', 'padded55', 'cc8:confirmed', 'ret_cc7', [])),
    ('0x6f504188', 'E8', 'WALK-ONLY', None, ('0x6f504010', '0x6f5042d1', 245, '2b3ccc0a3046c602', 'padded55', 'cc13:confirmed', 'ret_cc15', [])),
    ('0x6f5041a0', 'E8', 'WALK-ONLY', None, ('0x6f504010', '0x6f5042d1', 245, '2b3ccc0a3046c602', 'padded55', 'cc13:confirmed', 'ret_cc15', [])),
    ('0x6f5041c4', 'E8', 'WALK-ONLY', None, ('0x6f504010', '0x6f5042d1', 245, '2b3ccc0a3046c602', 'padded55', 'cc13:confirmed', 'ret_cc15', [])),
    ('0x6f5044cc', 'E8', 'WALK-ONLY', None, ('0x6f504490', '0x6f50463f', 161, 'd8abac32ed0b4e60', 'seamless55', 'seamless:ret:confirmed', 'ret_cc1', [])),
    ('0x6f50467c', 'E8', 'WALK-ONLY', None, ('0x6f504640', '0x6f5047de', 155, 'e15c9f9c76b10090', 'padded55', 'cc1:confirmed', 'ret_cc2', [])),
    ('0x6f507731', 'E8', 'WALK-ONLY', None, ('0x6f5076c0', '0x6f50785a', 145, '9036fece1b1626a8', 'padded55', 'cc5:confirmed', 'ret_cc6', [])),
    ('0x6f507748', 'E8', 'WALK-ONLY', None, ('0x6f5076c0', '0x6f50785a', 145, '9036fece1b1626a8', 'padded55', 'cc5:confirmed', 'ret_cc6', [])),
    ('0x6f50775f', 'E8', 'WALK-ONLY', None, ('0x6f5076c0', '0x6f50785a', 145, '9036fece1b1626a8', 'padded55', 'cc5:confirmed', 'ret_cc6', [])),
    ('0x6f507776', 'E8', 'WALK-ONLY', None, ('0x6f5076c0', '0x6f50785a', 145, '9036fece1b1626a8', 'padded55', 'cc5:confirmed', 'ret_cc6', [])),
    ('0x6f50778d', 'E8', 'WALK-ONLY', None, ('0x6f5076c0', '0x6f50785a', 145, '9036fece1b1626a8', 'padded55', 'cc5:confirmed', 'ret_cc6', [])),
    ('0x6f507d69', 'E8', 'WALK-ONLY', None, ('0x6f507cd0', '0x6f507de2', 100, 'f4fbd133ccc443f5', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f5087c0', 'E8', 'WALK-ONLY', None, ('0x6f508540', '0x6f508b7d', 371, '843bcc7eea52a6e0', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f5092bb', 'E8', 'WALK-ONLY', None, ('0x6f509200', '0x6f5093a1', 146, 'ddb76828cd4c21dc', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f5092d2', 'E8', 'WALK-ONLY', None, ('0x6f509200', '0x6f5093a1', 146, 'ddb76828cd4c21dc', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f5092e9', 'E8', 'WALK-ONLY', None, ('0x6f509200', '0x6f5093a1', 146, 'ddb76828cd4c21dc', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f509300', 'E8', 'WALK-ONLY', None, ('0x6f509200', '0x6f5093a1', 146, 'ddb76828cd4c21dc', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f509317', 'E8', 'WALK-ONLY', None, ('0x6f509200', '0x6f5093a1', 146, 'ddb76828cd4c21dc', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f50a544', 'E8', 'WALK-ONLY', None, ('0x6f50a450', '0x6f50a628', 143, '8b5bd4aeb51e29b5', 'padded55', 'cc9:confirmed', 'ret_cc8', [])),
    ('0x6f50a65c', 'E8', 'WALK-ONLY', None, ('0x6f50a640', '0x6f50a673', 22, '4df6bf46a7275286', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f50adde', 'E8', 'WALK-ONLY', None, ('0x6f50a9d0', '0x6f50ae0a', 344, '32966c29f6a0ffa2', 'seamless55', 'seamless:jmp_rel32:confirmed', 'ret_cc6', [])),
    ('0x6f50b61b', 'E8', 'WALK-ONLY', None, ('0x6f50b5e0', '0x6f50b6fa', 105, '1753ba46b9df1254', 'padded55', 'cc5:confirmed', 'ret_cc6', [])),
    ('0x6f50b7f5', 'E8', 'WALK-ONLY', None, ('0x6f50b790', '0x6f50b8ce', 116, 'ac90312be5b18d57', 'padded55', 'cc1:confirmed', 'ret_cc2', [])),
    ('0x6f50be1d', 'E8', 'WALK-ONLY', None, ('0x6f50bd70', '0x6f50be86', 107, '7b28a82c55d5ee6e', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f50ce11', 'E8', 'WALK-ONLY', None, ('0x6f50cdc0', '0x6f50cea1', 82, 'c32fd1095faf5381', 'padded55', 'cc12:confirmed', 'ret_cc15', [])),
    ('0x6f50d497', 'E8', 'WALK-ONLY', None, ('0x6f50d3f0', '0x6f50d6c9', 220, '8c49f12f9f739f56', 'padded55', 'cc12:confirmed', 'ret_cc7', [])),
    ('0x6f50dc5b', 'E8', 'WALK-ONLY', None, ('0x6f50d940', '0x6f50dd27', 319, 'f6d22f6f1ef5d354', 'padded55', 'cc15:confirmed', 'ret_cc9', [])),
    ('0x6f50ddaf', 'E8', 'WALK-ONLY', None, ('0x6f50dd30', '0x6f50df41', 189, 'ec51aba1bda37804', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f50de98', 'E8', 'WALK-ONLY', None, ('0x6f50dd30', '0x6f50df41', 189, 'ec51aba1bda37804', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f50dedd', 'E8', 'WALK-ONLY', None, ('0x6f50dd30', '0x6f50df41', 189, 'ec51aba1bda37804', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f50e0fd', 'E8', 'WALK-ONLY', None, ('0x6f50e0a0', '0x6f50e1e2', 113, 'e2597f4195457a19', 'padded55', 'cc6:confirmed', 'hit_cc', ['IND'])),
    ('0x6f50f986', 'E8', 'WALK-ONLY', None, ('0x6f50f910', '0x6f50fa82', 131, 'c73eac35908f7045', 'padded55', 'cc13:confirmed', 'ret_cc14', [])),
    ('0x6f50f99d', 'E8', 'WALK-ONLY', None, ('0x6f50f910', '0x6f50fa82', 131, 'c73eac35908f7045', 'padded55', 'cc13:confirmed', 'ret_cc14', [])),
    ('0x6f50f9b4', 'E8', 'WALK-ONLY', None, ('0x6f50f910', '0x6f50fa82', 131, 'c73eac35908f7045', 'padded55', 'cc13:confirmed', 'ret_cc14', [])),
    ('0x6f512ede', 'E8', 'WALK-ONLY', None, ('0x6f512e10', '0x6f512f72', 122, '01daeac0d5635644', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f512ef5', 'E8', 'WALK-ONLY', None, ('0x6f512e10', '0x6f512f72', 122, '01daeac0d5635644', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f512f0c', 'E8', 'WALK-ONLY', None, ('0x6f512e10', '0x6f512f72', 122, '01daeac0d5635644', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f513db8', 'E8', 'WALK-ONLY', None, ('0x6f513d90', '0x6f513f15', 132, '44f57434adc4c4f7', 'padded55', 'cc13:confirmed', 'ret_cc11', [])),
    ('0x6f5155a3', 'E8', 'WALK-ONLY', None, ('0x6f5154f0', '0x6f5157db', 257, '909b08fdca50cb5c', 'padded55', 'cc8:confirmed', 'ret_cc5', [])),
    ('0x6f5155d5', 'E8', 'WALK-ONLY', None, ('0x6f5154f0', '0x6f5157db', 257, '909b08fdca50cb5c', 'padded55', 'cc8:confirmed', 'ret_cc5', [])),
    ('0x6f523952', 'E8', 'WALK-ONLY', None, ('0x6f523910', '0x6f5239b1', 61, '108645dac355fb6f', 'padded55', 'cc15:confirmed', 'ret_cc15', [])),
    ('0x6f523a02', 'E8', 'WALK-ONLY', None, ('0x6f5239c0', '0x6f523a61', 61, 'b2eb64ff079a7b7a', 'padded55', 'cc15:confirmed', 'ret_cc15', [])),
    ('0x6f523b35', 'E8', 'WALK-ONLY', None, ('0x6f523a70', '0x6f523b92', 109, '94b35191a539449c', 'padded55', 'cc15:confirmed', 'ret_cc14', [])),
    ('0x6f523c65', 'E8', 'WALK-ONLY', None, ('0x6f523ba0', '0x6f523cc2', 109, '09ef8b012cfcb098', 'padded55', 'cc14:confirmed', 'ret_cc14', [])),
    ('0x6f523d71', 'E8', 'WALK-ONLY', None, ('0x6f523cd0', '0x6f523e5c', 145, '9f8a331c2bb50a37', 'padded55', 'cc14:confirmed', 'ret_cc4', [])),
    ('0x6f523f01', 'E8', 'WALK-ONLY', None, ('0x6f523e60', '0x6f523fec', 145, '764a8ab47055c4a3', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f5242d9', 'E8', 'WALK-ONLY', None, ('0x6f524220', '0x6f524349', 114, '1783a8962f554247', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f5244b2', 'E8', 'WALK-ONLY', None, ('0x6f5243b0', '0x6f524594', 184, 'b47d8aa236741275', 'padded55', 'cc6:confirmed', 'ret_cc12', [])),
    ('0x6f524670', 'E8', 'WALK-ONLY', None, ('0x6f524640', '0x6f5247c7', 154, '880329271b4f4850', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f5246f5', 'E8', 'WALK-ONLY', None, ('0x6f524640', '0x6f5247c7', 154, '880329271b4f4850', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f52475d', 'E8', 'WALK-ONLY', None, ('0x6f524640', '0x6f5247c7', 154, '880329271b4f4850', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f524aea', 'E8', 'WALK-ONLY', None, ('0x6f524ad0', '0x6f524b39', 44, 'e50de48bad926305', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f524b59', 'E8', 'WALK-ONLY', None, ('0x6f524b40', '0x6f524bbe', 53, '55e486cf377f5788', 'padded55', 'cc7:confirmed', 'ret_cc2', [])),
    ('0x6f524c86', 'E8', 'WALK-ONLY', None, ('0x6f524bc0', '0x6f524d91', 160, 'd8cd81b749db2748', 'padded55', 'cc2:confirmed', 'ret_cc15', [])),
    ('0x6f5267cb', 'E8', 'WALK-ONLY', None, ('0x6f526790', '0x6f52684f', 74, 'dfdcacee401e2247', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc1', [])),
    ('0x6f526c02', 'E8', 'WALK-ONLY', None, ('0x6f526be0', '0x6f526cf3', 93, '7e0b88eb7a50f1a4', 'padded55', 'cc9:confirmed', 'ret_cc13', [])),
    ('0x6f527910', 'E8', 'WALK-ONLY', None, ('0x6f527870', '0x6f527969', 93, '0dd171965da9d31b', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc7', [])),
    ('0x6f528879', 'E8', 'WALK-ONLY', None, ('0x6f528760', '0x6f52893d', 163, '06179ca5dad39fdb', 'padded55', 'cc1:confirmed', 'ret_cc3', [])),
    ('0x6f528bf3', 'E8', 'WALK-ONLY', None, ('0x6f528bc0', '0x6f528c0c', 31, 'c2a150e4b5163bcd', 'padded55', 'cc13:confirmed', 'ret_cc4', [])),
    ('0x6f528fec', 'E8', 'WALK-ONLY', None, ('0x6f528fc0', '0x6f52902c', 44, 'a2a3297a51b39a68', 'padded55', 'cc3:confirmed', 'ret_cc4', [])),
    ('0x6f529289', 'E8', 'WALK-ONLY', None, ('0x6f529200', '0x6f5292d6', 81, 'be8392c4dc49ea86', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f52b7c2', 'E8', 'WALK-ONLY', None, ('0x6f52b7a0', '0x6f52b8e1', 109, '7a712b06516efa88', 'padded55', 'cc4:confirmed', 'ret_cc15', [])),
    ('0x6f52b7d7', 'E8', 'WALK-ONLY', None, ('0x6f52b7a0', '0x6f52b8e1', 109, '7a712b06516efa88', 'padded55', 'cc4:confirmed', 'ret_cc15', [])),
    ('0x6f52cfbf', 'E8', 'WALK-ONLY', None, ('0x6f52ce40', '0x6f52cfda', 149, 'a56271e4c537d9b5', 'padded55', 'cc10:confirmed', 'ret_cc6', [])),
    ('0x6f52ed08', 'E8', 'WALK-ONLY', None, ('0x6f52ecc0', '0x6f52edff', 106, 'daa882d8fda9e796', 'padded55', 'cc9:confirmed', 'ret_cc1', [])),
    ('0x6f52f14a', 'E8', 'WALK-ONLY', None, ('0x6f52f120', '0x6f52f2f2', 178, '8f89772222eb147d', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f52f44d', 'E8', 'WALK-ONLY', None, ('0x6f52f3e0', '0x6f52f4c8', 87, 'b268fa4fea55263e', 'padded55', 'cc2:confirmed', 'ret_cc8', [])),
    ('0x6f5301f5', 'E8', 'WALK-ONLY', None, ('0x6f530130', '0x6f53025d', 110, '38a6879f51566a94', 'padded55', 'cc4:confirmed', 'ret_cc3', [])),
    ('0x6f5306af', 'E8', 'WALK-ONLY', None, ('0x6f530690', '0x6f5306c3', 21, 'b0e82b71b08629b0', 'ccrun', 'cc7:confirmed', 'ret_cc13', [])),
    ('0x6f53095a', 'E8', 'WALK-ONLY', None, ('0x6f5308c0', '0x6f5309be', 104, 'f0ab6d49be30264b', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f531477', 'E8', 'WALK-ONLY', None, ('0x6f531410', '0x6f5314f8', 87, 'ce76d8de6ff7816b', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f531963', 'E8', 'WALK-ONLY', None, ('0x6f531870', '0x6f531b46', 239, '4cf138a5dafb13e7', 'padded55', 'cc8:confirmed', 'ret_cc10', [])),
    ('0x6f532563', 'E8', 'WALK-ONLY', None, ('0x6f5324e0', '0x6f5325ee', 100, '7fdc8df7aae40e65', 'padded55', 'cc7:confirmed', 'ret_cc2', [])),
    ('0x6f532959', 'E8', 'WALK-ONLY', None, ('0x6f532860', '0x6f5329fd', 150, 'edd9d03d3d4c1038', 'padded55', 'cc10:confirmed', 'ret_cc3', [])),
    ('0x6f53326b', 'E8', 'WALK-ONLY', None, ('0x6f5331a0', '0x6f53330f', 132, '0b28a00c3bd0cd85', 'padded55', 'cc13:confirmed', 'ret_cc1', [])),
    ('0x6f53369d', 'E8', 'WALK-ONLY', None, ('0x6f5335c0', '0x6f533741', 142, '028a0d1299bcff50', 'padded55', 'cc13:confirmed', 'ret_cc15', [])),
    ('0x6f533a5e', 'E8', 'WALK-ONLY', None, ('0x6f533a00', '0x6f533aac', 70, 'e36e1f3f274e3128', 'padded55', 'cc13:confirmed', 'ret_cc4', [])),
    ('0x6f533b3e', 'E8', 'WALK-ONLY', None, ('0x6f533ab0', '0x6f533d12', 221, '1be094bb3c8a3fb4', 'padded55', 'cc4:confirmed', 'ret_cc14', [])),
    ('0x6f533dae', 'E8', 'WALK-ONLY', None, ('0x6f533d20', '0x6f533f73', 216, '62e575f4c15fad5a', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f534065', 'E8', 'WALK-ONLY', None, ('0x6f534010', '0x6f534098', 57, '201562917a034692', 'padded55', 'cc2:confirmed', 'ret_cc8', [])),
    ('0x6f5340f5', 'E8', 'WALK-ONLY', None, ('0x6f5340a0', '0x6f534128', 57, '905668e3077dd356', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f534853', 'E8', 'WALK-ONLY', None, ('0x6f534800', '0x6f5349a2', 138, 'a0aa763d5285071a', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f540b6e', 'E8', 'WALK-ONLY', None, ('0x6f540af0', '0x6f540bb3', 70, '5961eabbed80a20a', 'padded55', 'cc8:confirmed', 'ret_cc13', [])),
    ('0x6f54954e', 'E8', 'WALK-ONLY', None, ('0x6f549520', '0x6f549651', 112, '77a645c5be8e2f40', 'padded55', 'cc7:confirmed', 'jmp_tail_seamless', ['IND'])),
    ('0x6f54bd7a', 'E8', 'WALK-ONLY', None, ('0x6f54bd60', '0x6f54be23', 76, 'a196423726399359', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f54c73d', 'E8', 'WALK-ONLY', None, ('0x6f54c6c0', '0x6f54c7dd', 99, 'fc6ee51373c4e07a', 'padded55', 'cc12:confirmed', 'ret_cc3', [])),
    ('0x6f54d4fe', 'E8', 'WALK-ONLY', None, ('0x6f54d420', '0x6f54d51f', 98, 'a1e6a050a4292ae1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f54db4d', 'E8', 'WALK-ONLY', None, ('0x6f54dab0', '0x6f54dbc2', 101, 'bce1f726beff3dd2', 'padded55', 'cc14:confirmed', 'ret_cc14', [])),
    ('0x6f54dffd', 'E8', 'WALK-ONLY', None, ('0x6f54dff0', '0x6f54e011', 13, '4d0b0dca15c4301b', 'ccrun', 'cc11:confirmed', 'ret_cc15', [])),
    ('0x6f5614b4', 'E8', 'WALK-ONLY', None, ('0x6f561460', '0x6f561525', 77, '69f469184a8f8948', 'padded55', 'cc14:confirmed', 'ret_cc11', [])),
    ('0x6f561584', 'E8', 'WALK-ONLY', None, ('0x6f561530', '0x6f5615f5', 77, '34b9c0ac622b37ce', 'padded55', 'cc11:confirmed', 'ret_cc11', [])),
    ('0x6f561654', 'E8', 'WALK-ONLY', None, ('0x6f561600', '0x6f56172b', 110, 'bfe7afa02904d6e6', 'padded55', 'cc11:confirmed', 'ret_cc5', [])),
    ('0x6f561784', 'E8', 'WALK-ONLY', None, ('0x6f561730', '0x6f56185b', 110, '9488cda6273ad1e0', 'padded55', 'cc5:confirmed', 'ret_cc5', [])),
    ('0x6f5618d0', 'E8', 'WALK-ONLY', None, ('0x6f561860', '0x6f56193f', 81, 'da901b58b6e17536', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f561a1b', 'E8', 'WALK-ONLY', None, ('0x6f561960', '0x6f561a93', 118, 'ecdf97b085b52199', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f561bb6', 'E8', 'WALK-ONLY', None, ('0x6f561b30', '0x6f561c15', 93, '77e96fe2baba3220', 'padded55', 'cc10:confirmed', 'ret_cc11', [])),
    ('0x6f561d99', 'E8', 'WALK-ONLY', None, ('0x6f561d10', '0x6f561e12', 101, '6ddbeb414b9cbdb0', 'padded55', 'cc1:confirmed', 'ret_cc14', [])),
    ('0x6f561fa9', 'E8', 'WALK-ONLY', None, ('0x6f561f10', '0x6f561ffa', 93, '0d2f80c6c34f4f40', 'padded55', 'cc9:confirmed', 'ret_cc6', [])),
    ('0x6f5620bb', 'E8', 'WALK-ONLY', None, ('0x6f562000', '0x6f562133', 118, '8cc1d77c4add58b3', 'padded55', 'cc6:confirmed', 'ret_cc13', [])),
    ('0x6f5622d7', 'E8', 'WALK-ONLY', None, ('0x6f562230', '0x6f562455', 184, '84400d52e223bffe', 'padded55', 'cc9:confirmed', 'ret_cc11', [])),
    ('0x6f56247a', 'E8', 'WALK-ONLY', None, ('0x6f562460', '0x6f5624cb', 41, '15fa69345617a9ce', 'padded55', 'cc11:confirmed', 'ret_cc5', [])),
    ('0x6f56251a', 'E8', 'WALK-ONLY', None, ('0x6f5624d0', '0x6f5625f0', 96, '66f36ba9355b9bcd', 'padded55', 'cc5:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f56263a', 'E8', 'WALK-ONLY', None, ('0x6f5625f0', '0x6f562710', 96, '8d06fd02589c9552', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f562728', 'E8', 'WALK-ONLY', None, ('0x6f562710', '0x6f56278e', 47, '5117c56d9066b776', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc2', [])),
    ('0x6f562819', 'E8', 'WALK-ONLY', None, ('0x6f562800', '0x6f562878', 51, '5b101feab407c520', 'padded55', 'cc2:confirmed', 'ret_cc8', [])),
    ('0x6f562cf7', 'E8', 'WALK-ONLY', None, ('0x6f562cb0', '0x6f562d4e', 63, '0debb12a8c78c225', 'padded55', 'cc1:confirmed', 'ret_cc2', [])),
    ('0x6f564957', 'E8', 'WALK-ONLY', None, ('0x6f564900', '0x6f564a0f', 90, 'd659d21f87726318', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f564a80', 'E8', 'WALK-ONLY', None, ('0x6f564a40', '0x6f564b3d', 110, '3bd7051e0827fef4', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f564bed', 'E8', 'WALK-ONLY', None, ('0x6f564b80', '0x6f564c8a', 114, 'ac9c2ee5a4197cb4', 'padded55', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f564dd8', 'E8', 'WALK-ONLY', None, ('0x6f564d90', '0x6f564df1', 39, '371a433e25393b58', 'padded55', 'cc6:confirmed', 'ret_cc15', [])),
    ('0x6f564e92', 'E8', 'WALK-ONLY', None, ('0x6f564e00', '0x6f564f8f', 136, '8ee38ee883f82730', 'padded55', 'cc15:confirmed', 'ret_cc1', [])),
    ('0x6f564fcf', 'E8', 'WALK-ONLY', None, ('0x6f564f90', '0x6f564ffc', 44, 'c93d7e53f730e0f9', 'padded55', 'cc1:confirmed', 'ret_cc4', [])),
    ('0x6f56539e', 'E8', 'WALK-ONLY', None, ('0x6f565340', '0x6f5653d3', 61, 'c97ae7d6b1e18938', 'padded55', 'cc2:confirmed', 'ret_cc13', [])),
    ('0x6f5656fe', 'E8', 'WALK-ONLY', None, ('0x6f5656e0', '0x6f56570b', 16, '6b39de0a64259f12', 'padded55', 'cc8:confirmed', 'jmp_tail_cc5', [])),
    ('0x6f56573c', 'E8', 'WALK-ONLY', None, ('0x6f565710', '0x6f56576c', 39, 'cda1bce9366efc8d', 'padded55', 'cc5:confirmed', 'ret_cc4', [])),
    ('0x6f565838', 'E8', 'WALK-ONLY', None, ('0x6f565810', '0x6f56585c', 29, '71daca5676ac76b4', 'ccrun', 'cc5:confirmed', 'ret_cc4', [])),
    ('0x6f5681a5', 'E8', 'WALK-ONLY', None, ('0x6f568130', '0x6f5682de', 153, '6afb74db3ef3f76f', 'padded55', 'cc6:confirmed', 'ret_cc2', [])),
    ('0x6f56a994', 'E8', 'WALK-ONLY', None, ('0x6f56a910', '0x6f56aac9', 147, 'abf4afcfddb9ddbe', 'padded55', 'cc14:confirmed', 'ret_cc7', [])),
    ('0x6f56ab5a', 'E8', 'WALK-ONLY', None, ('0x6f56aad0', '0x6f56abc8', 92, '72a277841766446e', 'padded55', 'cc7:confirmed', 'ret_cc8', [])),
    ('0x6f56b4a2', 'E8', 'WALK-ONLY', None, ('0x6f56b300', '0x6f56b51d', 174, '2e3d3b594b24a2d1', 'padded55', 'cc14:confirmed', 'ret_cc3', [])),
    ('0x6f56b757', 'E8', 'WALK-ONLY', None, ('0x6f56b690', '0x6f56b7c3', 113, '70c67320b16b1936', 'padded55', 'cc2:confirmed', 'ret_cc13', [])),
    ('0x6f56d51f', 'E8', 'WALK-ONLY', None, ('0x6f56d4f0', '0x6f56d85f', 302, '765a2bb7934a1904', 'padded55', 'cc13:confirmed', 'ret_cc1', [])),
    ('0x6f56d885', 'E8', 'WALK-ONLY', None, ('0x6f56d860', '0x6f56d8cf', 40, 'f9c057f15e0fcfbd', 'padded55', 'cc1:confirmed', 'ret_cc1', [])),
    ('0x6f56d8f7', 'E8', 'WALK-ONLY', None, ('0x6f56d8d0', '0x6f56d977', 68, '09d7e9290faf1d83', 'padded55', 'cc1:confirmed', 'ret_cc9', [])),
    ('0x6f56dbc8', 'E8', 'WALK-ONLY', None, ('0x6f56db50', '0x6f56ddf8', 233, 'a5ad2d3157d53f0a', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f56dbe9', 'E8', 'WALK-ONLY', None, ('0x6f56db50', '0x6f56ddf8', 233, 'a5ad2d3157d53f0a', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f56dc0a', 'E8', 'WALK-ONLY', None, ('0x6f56db50', '0x6f56ddf8', 233, 'a5ad2d3157d53f0a', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f56e073', 'E8', 'WALK-ONLY', None, ('0x6f56e050', '0x6f56e0bd', 42, 'd9cf095d28fbcc70', 'padded55', 'cc9:confirmed', 'ret_cc3', [])),
    ('0x6f56e0d8', 'E8', 'WALK-ONLY', None, ('0x6f56e0c0', '0x6f56e103', 29, '32b35d4a403f94ec', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f56e558', 'E8', 'WALK-ONLY', None, ('0x6f56e500', '0x6f56e75f', 213, 'ff7d7057c160eee1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f56e579', 'E8', 'WALK-ONLY', None, ('0x6f56e500', '0x6f56e75f', 213, 'ff7d7057c160eee1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f56e59a', 'E8', 'WALK-ONLY', None, ('0x6f56e500', '0x6f56e75f', 213, 'ff7d7057c160eee1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f56e695', 'E8', 'WALK-ONLY', None, ('0x6f56e500', '0x6f56e75f', 213, 'ff7d7057c160eee1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f56e6b6', 'E8', 'WALK-ONLY', None, ('0x6f56e500', '0x6f56e75f', 213, 'ff7d7057c160eee1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f56e6d7', 'E8', 'WALK-ONLY', None, ('0x6f56e500', '0x6f56e75f', 213, 'ff7d7057c160eee1', 'padded55', 'cc5:confirmed', 'ret_cc1', [])),
    ('0x6f56ec53', 'E8', 'WALK-ONLY', None, ('0x6f56ec30', '0x6f56ec79', 31, 'e10a79aca8789611', 'padded55', 'cc5:confirmed', 'ret_cc7', [])),
    ('0x6f56ed01', 'E8', 'WALK-ONLY', None, ('0x6f56ec80', '0x6f56ef5d', 246, 'a4e91fc3e4fd6990', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f56ed22', 'E8', 'WALK-ONLY', None, ('0x6f56ec80', '0x6f56ef5d', 246, 'a4e91fc3e4fd6990', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f56ed43', 'E8', 'WALK-ONLY', None, ('0x6f56ec80', '0x6f56ef5d', 246, 'a4e91fc3e4fd6990', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f56efdb', 'E8', 'WALK-ONLY', None, ('0x6f56ef60', '0x6f56f205', 230, 'a44c355c2144e799', 'padded55', 'cc3:confirmed', 'ret_cc11', [])),
    ('0x6f56effc', 'E8', 'WALK-ONLY', None, ('0x6f56ef60', '0x6f56f205', 230, 'a44c355c2144e799', 'padded55', 'cc3:confirmed', 'ret_cc11', [])),
    ('0x6f56f01d', 'E8', 'WALK-ONLY', None, ('0x6f56ef60', '0x6f56f205', 230, 'a44c355c2144e799', 'padded55', 'cc3:confirmed', 'ret_cc11', [])),
    ('0x6f56f26d', 'E8', 'WALK-ONLY', None, ('0x6f56f210', '0x6f56f460', 195, '9147ca2ac28ebc20', 'padded55', 'cc11:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f56f28e', 'E8', 'WALK-ONLY', None, ('0x6f56f210', '0x6f56f460', 195, '9147ca2ac28ebc20', 'padded55', 'cc11:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f56f2af', 'E8', 'WALK-ONLY', None, ('0x6f56f210', '0x6f56f460', 195, '9147ca2ac28ebc20', 'padded55', 'cc11:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f56f68b', 'E8', 'WALK-ONLY', None, ('0x6f56f570', '0x6f56f6f0', 134, '88f674a5ecb79ca3', 'padded55', 'cc1:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f56f6a2', 'E8', 'WALK-ONLY', None, ('0x6f56f570', '0x6f56f6f0', 134, '88f674a5ecb79ca3', 'padded55', 'cc1:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f56fa80', 'E8', 'WALK-ONLY', None, ('0x6f56f980', '0x6f56fae4', 131, 'b65656b3060cbed7', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f56fd60', 'E8', 'WALK-ONLY', None, ('0x6f56fcb0', '0x6f56fd73', 44, '69dbed7677cec0d2', 'ccrun', 'cc12:confirmed', 'ret_cc13', [])),
    ('0x6f56fed9', 'E8', 'WALK-ONLY', None, ('0x6f56feb0', '0x6f57018d', 261, 'da40ecc03833e699', 'padded55', 'cc2:confirmed', 'ret_cc3', [])),
    ('0x6f5701c5', 'E8', 'WALK-ONLY', None, ('0x6f570190', '0x6f570337', 159, '6f053cfaec5741a1', 'padded55', 'cc3:confirmed', 'ret_cc9', [])),
    ('0x6f5701dc', 'E8', 'WALK-ONLY', None, ('0x6f570190', '0x6f570337', 159, '6f053cfaec5741a1', 'padded55', 'cc3:confirmed', 'ret_cc9', [])),
    ('0x6f5707af', 'E8', 'WALK-ONLY', None, ('0x6f570780', '0x6f5707c5', 25, '9be76e2dddb62cc2', 'ccrun', 'cc12:confirmed', 'ret_cc11', [])),
    ('0x6f57093f', 'E8', 'WALK-ONLY', None, ('0x6f5708f0', '0x6f57095c', 41, 'bc48ebe43265073d', 'ccrun', 'cc11:confirmed', 'ret_cc4', [])),
    ('0x6f570fdd', 'E8', 'WALK-ONLY', None, ('0x6f570f20', '0x6f5710c9', 152, '308a8a3bdf5ef0a6', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f570ff4', 'E8', 'WALK-ONLY', None, ('0x6f570f20', '0x6f5710c9', 152, '308a8a3bdf5ef0a6', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f57106a', 'E8', 'WALK-ONLY', None, ('0x6f570f20', '0x6f5710c9', 152, '308a8a3bdf5ef0a6', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f571a8e', 'E8', 'WALK-ONLY', None, ('0x6f571a60', '0x6f571ad2', 44, '578623fceda1f8ef', 'padded55', 'cc14:confirmed', 'ret_cc14', [])),
    ('0x6f5737cc', 'E8', 'WALK-ONLY', None, ('0x6f573780', '0x6f5737fe', 50, '523e6311674c114b', 'ccrun', 'cc10:confirmed', 'ret_cc2', [])),
    ('0x6f57aac3', 'E8', 'WALK-ONLY', None, ('0x6f57aa50', '0x6f57ab37', 87, 'a0511ea61617efe6', 'padded55', 'cc11:confirmed', 'ret_cc9', [])),
    ('0x6f57db53', 'E8', 'WALK-ONLY', None, ('0x6f57dac0', '0x6f57ded8', 327, '8437f8759f1cae3f', 'padded55', 'cc3:confirmed', 'ret_cc8', [])),
    ('0x6f57f037', 'E8', 'WALK-ONLY', None, ('0x6f57f010', '0x6f57f06c', 38, 'b0c908cca425250f', 'padded55', 'cc13:confirmed', 'ret_cc4', [])),
    ('0x6f57f09a', 'E8', 'WALK-ONLY', None, ('0x6f57f070', '0x6f57f0cf', 39, 'e2c0edcb79bc56df', 'padded55', 'cc4:confirmed', 'ret_cc1', [])),
    ('0x6f5800c9', 'E8', 'WALK-ONLY', None, ('0x6f5800a0', '0x6f5800e2', 25, 'fc9614e584d9e6a6', 'padded55', 'cc5:confirmed', 'ret_cc14', [])),
    ('0x6f5802a6', 'E8', 'WALK-ONLY', None, ('0x6f580260', '0x6f5802f2', 53, 'bf2ebd23e28c7e6d', 'padded55', 'cc3:confirmed', 'ret_cc14', [])),
    ('0x6f5813fb', 'E8', 'WALK-ONLY', None, ('0x6f5813e0', '0x6f581532', 129, '3592241c2d176ece', 'padded55', 'cc6:confirmed', 'ret_cc14', [])),
    ('0x6f581594', 'E8', 'WALK-ONLY', None, ('0x6f581540', '0x6f581744', 178, '707766fc66fadb1e', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f581636', 'E8', 'WALK-ONLY', None, ('0x6f581540', '0x6f581744', 178, '707766fc66fadb1e', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f58243b', 'E8', 'WALK-ONLY', None, ('0x6f582330', '0x6f582602', 255, 'f3988c3be9458469', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f5825e4', 'E8', 'WALK-ONLY', None, ('0x6f582330', '0x6f582602', 255, 'f3988c3be9458469', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f58312d', 'E8', 'WALK-ONLY', None, ('0x6f5830c0', '0x6f58316e', 67, 'bf5c8d512f63ee40', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f583308', 'E8', 'WALK-ONLY', None, ('0x6f583230', '0x6f583418', 195, 'b4bd2f3f1def61df', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f5833a4', 'E8', 'WALK-ONLY', None, ('0x6f583230', '0x6f583418', 195, 'b4bd2f3f1def61df', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f5833ca', 'E8', 'WALK-ONLY', None, ('0x6f583230', '0x6f583418', 195, 'b4bd2f3f1def61df', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f585d75', 'E8', 'WALK-ONLY', None, ('0x6f585c90', '0x6f585da5', 101, '29c6a49c2f51d38b', 'padded55', 'cc9:confirmed', 'ret_cc11', [])),
    ('0x6f585fca', 'E8', 'WALK-ONLY', None, ('0x6f585f20', '0x6f5860b5', 126, '0c40e80380f685d2', 'padded55', 'cc4:confirmed', 'ret_cc11', [])),
    ('0x6f58629d', 'E8', 'WALK-ONLY', None, ('0x6f586210', '0x6f586324', 100, '514335ec70afc3a4', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f5872c3', 'E8', 'WALK-ONLY', None, ('0x6f5871d0', '0x6f587304', 115, 'a4d7caa2f52ebb52', 'padded55', 'cc8:confirmed', 'ret_cc12', [])),
    ('0x6f5873a1', 'E8', 'WALK-ONLY', None, ('0x6f587350', '0x6f5873bb', 45, '2c2da922ee650fd1', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f5875e5', 'E8', 'WALK-ONLY', None, ('0x6f5874e0', '0x6f587702', 187, '7cad6cd194573850', 'padded55', 'cc1:confirmed', 'ret_cc14', [])),
    ('0x6f5877ec', 'E8', 'WALK-ONLY', None, ('0x6f587750', '0x6f5878fb', 154, '3ceb6fa5b273f601', 'padded55', 'cc4:confirmed', 'ret_cc5', [])),
    ('0x6f5878cf', 'E8', 'WALK-ONLY', None, ('0x6f587750', '0x6f5878fb', 154, '3ceb6fa5b273f601', 'padded55', 'cc4:confirmed', 'ret_cc5', [])),
    ('0x6f588887', 'E8', 'WALK-ONLY', None, ('0x6f588800', '0x6f5889e9', 166, '4438f44da95e43ed', 'padded55', 'cc1:confirmed', 'ret_cc7', [])),
    ('0x6f5889bd', 'E8', 'WALK-ONLY', None, ('0x6f588800', '0x6f5889e9', 166, '4438f44da95e43ed', 'padded55', 'cc1:confirmed', 'ret_cc7', [])),
    ('0x6f58b932', 'E8', 'WALK-ONLY', None, ('0x6f58b840', '0x6f58ba2b', 180, 'fd49b222fea56b30', 'padded55', 'cc11:confirmed', 'ret_cc5', [])),
    ('0x6f58ce74', 'E8', 'WALK-ONLY', None, ('0x6f58ce60', '0x6f58ce9d', 21, 'df698d26eb5daf40', 'padded55', 'cc9:confirmed', 'ret_cc3', [])),
    ('0x6f58ceb4', 'E8', 'WALK-ONLY', None, ('0x6f58cea0', '0x6f58cedd', 21, '644ce15883330cf7', 'padded55', 'cc3:confirmed', 'ret_cc3', [])),
    ('0x6f58cef4', 'E8', 'WALK-ONLY', None, ('0x6f58cee0', '0x6f58cf17', 21, 'f976ca8213c3ce9a', 'padded55', 'cc3:confirmed', 'ret_cc9', [])),
    ('0x6f58cf34', 'E8', 'WALK-ONLY', None, ('0x6f58cf20', '0x6f58cf57', 21, 'b28a9f5bf290dfe1', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f58cf74', 'E8', 'WALK-ONLY', None, ('0x6f58cf60', '0x6f58cf9d', 21, '6c8649584f18119d', 'padded55', 'cc9:confirmed', 'ret_cc3', [])),
    ('0x6f590155', 'E8', 'WALK-ONLY', None, ('0x6f590130', '0x6f590177', 30, '2b9eaf4a08aa7336', 'padded55', 'cc15:confirmed', 'ret_cc9', [])),
    ('0x6f5901a5', 'E8', 'WALK-ONLY', None, ('0x6f590180', '0x6f5901c7', 30, '8a14ae8b353ad252', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f5901f5', 'E8', 'WALK-ONLY', None, ('0x6f5901d0', '0x6f59021c', 32, '00e7f591a731636d', 'padded55', 'cc9:confirmed', 'ret_cc4', [])),
    ('0x6f590be1', 'E8', 'WALK-ONLY', None, ('0x6f590a80', '0x6f590c58', 152, 'af3026487ee85026', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f590dc1', 'E8', 'WALK-ONLY', None, ('0x6f590c60', '0x6f590e38', 152, 'bfbcf58cdf2f7160', 'padded55', 'cc8:confirmed', 'ret_cc8', [])),
    ('0x6f5919fa', 'E8', 'WALK-ONLY', None, ('0x6f591970', '0x6f591a10', 57, '6372dee14e58bb52', 'padded55', 'cc5:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f591d32', 'E8', 'WALK-ONLY', None, ('0x6f591c50', '0x6f591d6d', 97, 'b48e4029b497f393', 'padded55', 'cc6:confirmed', 'ret_cc3', [])),
    ('0x6f591e52', 'E8', 'WALK-ONLY', None, ('0x6f591d70', '0x6f591e8d', 97, 'ad88c3fbc8cc5452', 'padded55', 'cc3:confirmed', 'ret_cc3', [])),
    ('0x6f591f36', 'E8', 'WALK-ONLY', None, ('0x6f591e90', '0x6f591f85', 89, '89fdcb010c8ef349', 'padded55', 'cc3:confirmed', 'ret_cc11', [])),
    ('0x6f591fe9', 'E8', 'WALK-ONLY', None, ('0x6f591f90', '0x6f5920a2', 98, 'e83a2f667f101c87', 'padded55', 'cc11:confirmed', 'ret_cc14', [])),
    ('0x6f59237f', 'E8', 'WALK-ONLY', None, ('0x6f592300', '0x6f59240c', 99, '47c774c2d8e6caeb', 'padded55', 'cc15:confirmed', 'ret_cc4', [])),
    ('0x6f592440', 'E8', 'WALK-ONLY', None, ('0x6f592410', '0x6f5924f2', 93, 'b23c4b27edf49cf0', 'padded55', 'cc4:confirmed', 'ret_cc14', [])),
    ('0x6f5a8bbe', 'E8', 'WALK-ONLY', None, ('0x6f5a8b10', '0x6f5a8c23', 101, '64ad3e73a6e9fa65', 'padded55', 'cc15:confirmed', 'ret_cc13', [])),
    ('0x6f5a8c6a', 'E8', 'WALK-ONLY', None, ('0x6f5a8c30', '0x6f5a8d16', 89, '3a966f6ab31dc546', 'padded55', 'cc13:confirmed', 'ret_cc10', [])),
    ('0x6f5a8c81', 'E8', 'WALK-ONLY', None, ('0x6f5a8c30', '0x6f5a8d16', 89, '3a966f6ab31dc546', 'padded55', 'cc13:confirmed', 'ret_cc10', [])),
    ('0x6f5a8e21', 'E8', 'WALK-ONLY', None, ('0x6f5a8d70', '0x6f5a8e7c', 94, 'affbdbf25fcad2e7', 'padded55', 'cc2:confirmed', 'ret_cc4', [])),
    ('0x6f5a8f19', 'E8', 'WALK-ONLY', None, ('0x6f5a8e80', '0x6f5a8f91', 101, '6841695d8705f6b2', 'padded55', 'cc4:confirmed', 'ret_cc15', [])),
    ('0x6f5a94cb', 'E8', 'WALK-ONLY', None, ('0x6f5a9490', '0x6f5a9586', 83, '036b5bc7251d675d', 'padded55', 'cc3:confirmed', 'ret_cc10', [])),
    ('0x6f5a9626', 'E8', 'WALK-ONLY', None, ('0x6f5a9590', '0x6f5a97a4', 179, 'f551b5ea4e690485', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f5a97c9', 'E8', 'WALK-ONLY', None, ('0x6f5a97b0', '0x6f5a9822', 49, 'efb754d9f1d2849f', 'padded55', 'cc12:confirmed', 'ret_cc14', [])),
    ('0x6f5a9849', 'E8', 'WALK-ONLY', None, ('0x6f5a9830', '0x6f5a989c', 47, '53c9e4a11e6a4a79', 'padded55', 'cc14:confirmed', 'ret_cc4', [])),
    ('0x6f5a98b9', 'E8', 'WALK-ONLY', None, ('0x6f5a98a0', '0x6f5a995b', 76, 'a0fabb68a85102e2', 'padded55', 'cc4:confirmed', 'ret_cc5', [])),
    ('0x6f5a98d0', 'E8', 'WALK-ONLY', None, ('0x6f5a98a0', '0x6f5a995b', 76, 'a0fabb68a85102e2', 'padded55', 'cc4:confirmed', 'ret_cc5', [])),
    ('0x6f5a9979', 'E8', 'WALK-ONLY', None, ('0x6f5a9960', '0x6f5a99d2', 49, 'abad8a5b7da58db7', 'padded55', 'cc5:confirmed', 'ret_cc14', [])),
    ('0x6f5a99f9', 'E8', 'WALK-ONLY', None, ('0x6f5a99e0', '0x6f5a9a58', 51, 'f40393822a6a4796', 'padded55', 'cc14:confirmed', 'ret_cc8', [])),
    ('0x6f5a9a81', 'E8', 'WALK-ONLY', None, ('0x6f5a9a60', '0x6f5a9ad7', 50, '033ae7267a815315', 'padded55', 'cc8:confirmed', 'ret_cc9', [])),
    ('0x6f5a9af9', 'E8', 'WALK-ONLY', None, ('0x6f5a9ae0', '0x6f5a9b7c', 63, '8f7fa7b2fbf5c537', 'padded55', 'cc9:confirmed', 'ret_cc4', [])),
    ('0x6f5a9bc9', 'E8', 'WALK-ONLY', None, ('0x6f5a9bb0', '0x6f5a9c1f', 48, 'a71ea00bcfe62fc9', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc1', [])),
    ('0x6f5a9c39', 'E8', 'WALK-ONLY', None, ('0x6f5a9c20', '0x6f5a9caa', 57, 'ee4836ec4421422c', 'padded55', 'cc1:confirmed', 'ret_cc6', [])),
    ('0x6f5a9cd2', 'E8', 'WALK-ONLY', None, ('0x6f5a9cb0', '0x6f5a9cf5', 29, 'd3b8673565952d4b', 'ccrun', 'cc6:confirmed', 'ret_cc11', [])),
    ('0x6f5a9d19', 'E8', 'WALK-ONLY', None, ('0x6f5a9d00', '0x6f5a9d7e', 53, 'c34ee938b961ffe6', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f5aa099', 'E8', 'WALK-ONLY', None, ('0x6f5aa080', '0x6f5aa138', 74, '6b82509751dbe873', 'padded55', 'cc15:confirmed', 'ret_cc8', [])),
    ('0x6f5aa0c9', 'E8', 'WALK-ONLY', None, ('0x6f5aa080', '0x6f5aa138', 74, '6b82509751dbe873', 'padded55', 'cc15:confirmed', 'ret_cc8', [])),
    ('0x6f5ac3b7', 'E8', 'WALK-ONLY', None, ('0x6f5ac320', '0x6f5ac48e', 130, 'b69492a7f7f553d8', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f5ac8bf', 'E8', 'WALK-ONLY', None, ('0x6f5ac880', '0x6f5ac8f4', 47, '0f68105a6a741fb0', 'padded55', 'cc2:confirmed', 'ret_cc12', [])),
    ('0x6f5acd2a', 'E8', 'WALK-ONLY', None, ('0x6f5acd10', '0x6f5acd8d', 51, 'dbbabd063dd0fbfa', 'padded55', 'cc12:confirmed', 'ret_cc3', [])),
    ('0x6f5acdf8', 'E8', 'WALK-ONLY', None, ('0x6f5acd90', '0x6f5ace0e', 52, '5c438df7adfadefb', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f5b2c52', 'E8', 'WALK-ONLY', None, ('0x6f5b2a50', '0x6f5b2cc8', 216, '846e222f55f03236', 'padded55', 'cc6:confirmed', 'ret_cc8', [])),
    ('0x6f5b3d77', 'E8', 'WALK-ONLY', None, ('0x6f5b3d40', '0x6f5b3e03', 73, '0d20fd30c64d582a', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f5b3e8f', 'E8', 'WALK-ONLY', None, ('0x6f5b3e70', '0x6f5b3ef2', 50, 'f4043d3b72b60e3b', 'ccrun', 'cc14:confirmed', 'hit_cc', ['IND'])),
    ('0x6f5b6d5c', 'E8', 'WALK-ONLY', None, ('0x6f5b6d00', '0x6f5b6d78', 43, '39239d36f0397d83', 'seamless', 'seamless:ret:confirmed', 'jmp_tail_cc8', [])),
    ('0x6f5b7220', 'E8', 'WALK-ONLY', None, ('0x6f5b71c0', '0x6f5b74a9', 253, 'eb86d0f7c7e12556', 'padded55', 'cc10:confirmed', 'ret_cc7', [])),
    ('0x6f5b7241', 'E8', 'WALK-ONLY', None, ('0x6f5b71c0', '0x6f5b74a9', 253, 'eb86d0f7c7e12556', 'padded55', 'cc10:confirmed', 'ret_cc7', [])),
    ('0x6f5b7262', 'E8', 'WALK-ONLY', None, ('0x6f5b71c0', '0x6f5b74a9', 253, 'eb86d0f7c7e12556', 'padded55', 'cc10:confirmed', 'ret_cc7', [])),
    ('0x6f5b80db', 'E8', 'WALK-ONLY', None, ('0x6f5b7e00', '0x6f5b86c2', 692, 'dd89d573eb9e6d56', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f5b8138', 'E8', 'WALK-ONLY', None, ('0x6f5b7e00', '0x6f5b86c2', 692, 'dd89d573eb9e6d56', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f5b8171', 'E8', 'WALK-ONLY', None, ('0x6f5b7e00', '0x6f5b86c2', 692, 'dd89d573eb9e6d56', 'padded55', 'cc8:confirmed', 'ret_cc14', [])),
    ('0x6f5b89c4', 'E8', 'WALK-ONLY', None, ('0x6f5b8950', '0x6f5b8a24', 79, '84fc7a5f5e302522', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f5b89e5', 'E8', 'WALK-ONLY', None, ('0x6f5b8950', '0x6f5b8a24', 79, '84fc7a5f5e302522', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f5b8a06', 'E8', 'WALK-ONLY', None, ('0x6f5b8950', '0x6f5b8a24', 79, '84fc7a5f5e302522', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f5b9581', 'E8', 'WALK-ONLY', None, ('0x6f5b94b0', '0x6f5b95d6', 106, '9ef287cad11d0719', 'padded55', 'cc4:confirmed', 'ret_cc10', [])),
    ('0x6f5ba61a', 'E8', 'WALK-ONLY', None, ('0x6f5ba590', '0x6f5ba66b', 84, 'c3bd5ddbd13fbce3', 'padded55', 'cc1:confirmed', 'ret_cc5', [])),
    ('0x6f5ba97d', 'E8', 'WALK-ONLY', None, ('0x6f5ba920', '0x6f5bada2', 370, 'ee870de1f80160c6', 'padded55', 'cc5:confirmed', 'ret_cc14', [])),
    ('0x6f5ba99e', 'E8', 'WALK-ONLY', None, ('0x6f5ba920', '0x6f5bada2', 370, 'ee870de1f80160c6', 'padded55', 'cc5:confirmed', 'ret_cc14', [])),
    ('0x6f5ba9bf', 'E8', 'WALK-ONLY', None, ('0x6f5ba920', '0x6f5bada2', 370, 'ee870de1f80160c6', 'padded55', 'cc5:confirmed', 'ret_cc14', [])),
    ('0x6f5bb075', 'E8', 'WALK-ONLY', None, ('0x6f5baff0', '0x6f5bb137', 113, '564b1a674f8c149e', 'padded55', 'cc1:confirmed', 'ret_cc9', [])),
    ('0x6f5bb359', 'E8', 'WALK-ONLY', None, ('0x6f5bb2b0', '0x6f5bb4e1', 193, 'c60d25f7cf6d914c', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f5bb40a', 'E8', 'WALK-ONLY', None, ('0x6f5bb2b0', '0x6f5bb4e1', 193, 'c60d25f7cf6d914c', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f5bc3db', 'E8', 'WALK-ONLY', None, ('0x6f5bc3b0', '0x6f5bc40a', 35, '0a59eafcc045a2a0', 'ccrun', 'cc10:confirmed', 'jmp_tail_cc6', [])),
    ('0x6f5c879a', 'E8', 'WALK-ONLY', None, ('0x6f5c8710', '0x6f5c880c', 101, '8e40b1a7f628e505', 'padded55', 'cc6:confirmed', 'ret_cc4', [])),
    ('0x6f5c88f1', 'E8', 'WALK-ONLY', None, ('0x6f5c8810', '0x6f5c8963', 128, 'fb12a7a351fcbc35', 'padded55', 'cc4:confirmed', 'ret_cc13', [])),
    ('0x6f5c8aed', 'E8', 'WALK-ONLY', None, ('0x6f5c8a80', '0x6f5c8b2a', 61, 'd39b9f150d2dbe5a', 'padded55', 'cc9:confirmed', 'ret_cc6', [])),
    ('0x6f5c8b5c', 'E8', 'WALK-ONLY', None, ('0x6f5c8b30', '0x6f5c8ce6', 154, 'd113aa96561d3035', 'padded55', 'cc6:confirmed', 'ret_cc10', [])),
    ('0x6f5ca525', 'E8', 'WALK-ONLY', None, ('0x6f5ca500', '0x6f5ca566', 42, '0e6e373d8d6d15e7', 'padded55', 'cc5:confirmed', 'ret_cc10', [])),
    ('0x6f5cc15f', 'E8', 'WALK-ONLY', None, ('0x6f5cc0a0', '0x6f5cc1a1', 98, '221b997d42e26132', 'padded55', 'cc1:confirmed', 'ret_cc15', [])),
    ('0x6f5cc2b6', 'E8', 'WALK-ONLY', None, ('0x6f5cc1b0', '0x6f5cc303', 119, '71a2e50b2b324443', 'padded55', 'cc15:confirmed', 'ret_cc13', [])),
    ('0x6f5cc364', 'E8', 'WALK-ONLY', None, ('0x6f5cc310', '0x6f5cc3f7', 86, 'a3319b66257ac593', 'padded55', 'cc13:confirmed', 'ret_cc9', [])),
    ('0x6f5d1a8a', 'E8', 'WALK-ONLY', None, ('0x6f5d1a70', '0x6f5d1ad7', 43, 'c0e1c4cbbd9bdaa4', 'padded55', 'cc1:confirmed', 'ret_cc9', [])),
    ('0x6f5d2b80', 'E8', 'WALK-ONLY', None, ('0x6f5d2b50', '0x6f5d2c0b', 75, '0770cad170768ad6', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f5d2b98', 'E8', 'WALK-ONLY', None, ('0x6f5d2b50', '0x6f5d2c0b', 75, '0770cad170768ad6', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f5d3428', 'E8', 'WALK-ONLY', None, ('0x6f5d3400', '0x6f5d3577', 130, 'eeddca87b6ac733c', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f5d4f3a', 'E8', 'WALK-ONLY', None, ('0x6f5d4f20', '0x6f5d4f7d', 37, '88a41140433561d7', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f5d4f9a', 'E8', 'WALK-ONLY', None, ('0x6f5d4f80', '0x6f5d4fdf', 38, '5218bcd318d1fd98', 'padded55', 'cc3:confirmed', 'ret_cc1', [])),
    ('0x6f5d5973', 'E8', 'WALK-ONLY', None, ('0x6f5d5960', '0x6f5d598c', 18, '35aa7aa2181ecce4', 'ccrun', 'cc6:confirmed', 'ret_cc4', [])),
    ('0x6f5d6d64', 'E8', 'WALK-ONLY', None, ('0x6f5d6d50', '0x6f5d6d8d', 21, '8a5d531f02aec41b', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f5d6da4', 'E8', 'WALK-ONLY', None, ('0x6f5d6d90', '0x6f5d6dcd', 21, 'f6de49ecfa9951ff', 'padded55', 'cc3:confirmed', 'ret_cc3', [])),
    ('0x6f5da491', 'E8', 'WALK-ONLY', None, ('0x6f5da470', '0x6f5da4b2', 26, '55ea07623e95cf7c', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc14', [])),
    ('0x6f5db083', 'E8', 'WALK-ONLY', None, ('0x6f5daf10', '0x6f5db1b2', 232, '6fd29e92835d559e', 'padded55', 'cc1:confirmed', 'ret_cc14', [])),
    ('0x6f5db0ba', 'E8', 'WALK-ONLY', None, ('0x6f5daf10', '0x6f5db1b2', 232, '6fd29e92835d559e', 'padded55', 'cc1:confirmed', 'ret_cc14', [])),
    ('0x6f5db659', 'E8', 'WALK-ONLY', None, ('0x6f5db630', '0x6f5db67d', 32, '1f32efffcc1cc801', 'ccrun', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f5dc620', 'E8', 'WALK-ONLY', None, ('0x6f5dc610', '0x6f5dc633', 15, '1c87326034cc0ee5', 'ccrun', 'cc11:confirmed', 'ret_cc13', [])),
    ('0x6f5dd6f5', 'E8', 'WALK-ONLY', None, ('0x6f5dd610', '0x6f5dd8f7', 234, '787b3df5e6ac98cf', 'padded55', 'cc14:confirmed', 'ret_cc9', [])),
    ('0x6f5dd72e', 'E8', 'WALK-ONLY', None, ('0x6f5dd610', '0x6f5dd8f7', 234, '787b3df5e6ac98cf', 'padded55', 'cc14:confirmed', 'ret_cc9', [])),
    ('0x6f5dd977', 'E8', 'AGREE', ('0x6f5dd920', '0x6f5dd9f0', 'probe_battle_carry15_ev.py'), ('0x6f5dd920', '0x6f5dd9f0', 81, '111063353d8209da', 'padded55', 'cc13:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f5dd98e', 'E8', 'AGREE', ('0x6f5dd920', '0x6f5dd9f0', 'probe_battle_carry15_ev.py'), ('0x6f5dd920', '0x6f5dd9f0', 81, '111063353d8209da', 'padded55', 'cc13:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f5dda4c', 'E8', 'AGREE', ('0x6f5dd9f0', '0x6f5dda68', 'probe_battle_carry15_ev.py'), ('0x6f5dd9f0', '0x6f5dda68', 44, 'cfe3f8e5fe666039', 'seamless', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f5ddc34', 'E8', 'AGREE', ('0x6f5dda70', '0x6f5ddd36', 'probe_battle_carry15_ev.py'), ('0x6f5dda70', '0x6f5ddd3c', 245, '282ccbf42c2c8cec', 'padded55', 'cc8:confirmed', 'bad_decode', ['IND'])),
    ('0x6f5ddde3', 'E8', 'WALK-ONLY', None, ('0x6f5ddda0', '0x6f5ddefa', 134, 'a8e7c2ea3cfd7ac2', 'padded55', 'cc6:UNCONFIRMED:CROSSES-SEAM', 'ret_cc6', ['UNCONF', 'SEAM'])),
    ('0x6f5dde58', 'E8', 'WALK-ONLY', None, ('0x6f5ddda0', '0x6f5ddefa', 134, 'a8e7c2ea3cfd7ac2', 'padded55', 'cc6:UNCONFIRMED:CROSSES-SEAM', 'ret_cc6', ['UNCONF', 'SEAM'])),
    ('0x6f5ddf29', 'E8', 'WALK-ONLY', None, ('0x6f5ddf00', '0x6f5ddfbf', 75, '63f59229a70be30d', 'padded55', 'cc6:confirmed', 'ret_cc1', [])),
    ('0x6f5ddff0', 'E8', 'WALK-ONLY', None, ('0x6f5ddfc0', '0x6f5de019', 35, 'b0082c36d2b31f68', 'ccrun', 'cc1:confirmed', 'ret_cc7', [])),
    ('0x6f5de5aa', 'E8', 'WALK-ONLY', None, ('0x6f5de3b0', '0x6f5de66d', 224, 'c403e0f7e807c12e', 'padded55', 'cc10:confirmed', 'jmp_tail_cc3', [])),
    ('0x6f5deab1', 'E8', 'WALK-ONLY', None, ('0x6f5dea00', '0x6f5deb57', 110, '7a58e0b9aa1c81ca', 'ccrun', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f5defc5', 'E8', 'WALK-ONLY', None, ('0x6f5def20', '0x6f5df03e', 100, '8ed09c16246ed8ba', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f5df261', 'E8', 'WALK-ONLY', None, ('0x6f5df1e0', '0x6f5df3f8', 177, 'b066281836fad100', 'padded55', 'cc10:confirmed', 'ret_cc8', [])),
    ('0x6f5df321', 'E8', 'WALK-ONLY', None, ('0x6f5df1e0', '0x6f5df3f8', 177, 'b066281836fad100', 'padded55', 'cc10:confirmed', 'ret_cc8', [])),
    ('0x6f5df6e2', 'E8', 'WALK-ONLY', None, ('0x6f5df660', '0x6f5df6f9', 55, '2205d4287da030ef', 'padded55', 'cc5:confirmed', 'ret_cc7', [])),
    ('0x6f5dfcf3', 'E8', 'WALK-ONLY', None, ('0x6f5dfb50', '0x6f5e02e8', 604, 'b86b1837b94d7e78', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f5e0d84', 'E8', 'WALK-ONLY', None, ('0x6f5e0cc0', '0x6f5e0e63', 132, '44a77fc97f0d5e33', 'padded55', 'cc11:confirmed', 'ret_cc13', [])),
    ('0x6f5e14a3', 'E8', 'WALK-ONLY', None, ('0x6f5e1440', '0x6f5e14f3', 65, '73ccea14b118b718', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f5e17c4', 'E8', 'WALK-ONLY', None, ('0x6f5e1760', '0x6f5e18f6', 152, '7643ebfa2514ec21', 'padded55', 'cc1:confirmed', 'ret_cc10', [])),
    ('0x6f5e17e6', 'E8', 'WALK-ONLY', None, ('0x6f5e1760', '0x6f5e18f6', 152, '7643ebfa2514ec21', 'padded55', 'cc1:confirmed', 'ret_cc10', [])),
    ('0x6f5e1bcc', 'E8', 'WALK-ONLY', None, ('0x6f5e1b20', '0x6f5e1d57', 202, 'b40ed8a34ff5d4b3', 'padded55', 'cc2:UNCONFIRMED:CROSSES-SEAM', 'ret_cc9', ['UNCONF', 'SEAM'])),
    ('0x6f5e1be6', 'E8', 'WALK-ONLY', None, ('0x6f5e1b20', '0x6f5e1d57', 202, 'b40ed8a34ff5d4b3', 'padded55', 'cc2:UNCONFIRMED:CROSSES-SEAM', 'ret_cc9', ['UNCONF', 'SEAM'])),
    ('0x6f5e1c2b', 'E8', 'WALK-ONLY', None, ('0x6f5e1b20', '0x6f5e1d57', 202, 'b40ed8a34ff5d4b3', 'padded55', 'cc2:UNCONFIRMED:CROSSES-SEAM', 'ret_cc9', ['UNCONF', 'SEAM'])),
    ('0x6f5e1c6a', 'E8', 'WALK-ONLY', None, ('0x6f5e1b20', '0x6f5e1d57', 202, 'b40ed8a34ff5d4b3', 'padded55', 'cc2:UNCONFIRMED:CROSSES-SEAM', 'ret_cc9', ['UNCONF', 'SEAM'])),
    ('0x6f5e1cd8', 'E8', 'WALK-ONLY', None, ('0x6f5e1b20', '0x6f5e1d57', 202, 'b40ed8a34ff5d4b3', 'padded55', 'cc2:UNCONFIRMED:CROSSES-SEAM', 'ret_cc9', ['UNCONF', 'SEAM'])),
    ('0x6f5e1e76', 'E8', 'WALK-ONLY', None, ('0x6f5e1d70', '0x6f5e2024', 242, '58e0b1186889407d', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f5e20c8', 'E8', 'WALK-ONLY', None, ('0x6f5e2030', '0x6f5e2183', 107, '201409a4b843f2d6', 'padded55', 'cc12:confirmed', 'ret_cc13', [])),
    ('0x6f5e2921', 'E8', 'WALK-ONLY', None, ('0x6f5e28e0', '0x6f5e2959', 50, '5c28a58b4a6298fe', 'padded55', 'cc15:confirmed', 'ret_cc7', [])),
    ('0x6f5e2a60', 'E8', 'WALK-ONLY', None, ('0x6f5e2960', '0x6f5e2b83', 187, '40f12b8484292f17', 'padded55', 'cc7:confirmed', 'ret_cc13', [])),
    ('0x6f5e2a77', 'E8', 'WALK-ONLY', None, ('0x6f5e2960', '0x6f5e2b83', 187, '40f12b8484292f17', 'padded55', 'cc7:confirmed', 'ret_cc13', [])),
    ('0x6f5e2cc2', 'E8', 'WALK-ONLY', None, ('0x6f5e2c20', '0x6f5e2d31', 81, '29c1a8a5e2f18672', 'seamless', 'seamless:ret_imm16:confirmed', 'ret_cc15', [])),
    ('0x6f5e2d91', 'E8', 'WALK-ONLY', None, ('0x6f5e2d40', '0x6f5e2e0d', 74, '36176d73e6ab706c', 'padded55', 'cc15:confirmed', 'ret_cc3', [])),
    ('0x6f5e43c5', 'E8', 'WALK-ONLY', None, ('0x6f5e4330', '0x6f5e445a', 92, '8c68dfbd10656f8b', 'padded55', 'cc4:confirmed', 'ret_cc6', [])),
    ('0x6f5e4840', 'E8', 'WALK-ONLY', None, ('0x6f5e4720', '0x6f5e48fc', 155, '24ec144a8ac65e7b', 'padded55', 'cc11:confirmed', 'ret_cc4', [])),
    ('0x6f5e4859', 'E8', 'WALK-ONLY', None, ('0x6f5e4720', '0x6f5e48fc', 155, '24ec144a8ac65e7b', 'padded55', 'cc11:confirmed', 'ret_cc4', [])),
    ('0x6f5e4872', 'E8', 'WALK-ONLY', None, ('0x6f5e4720', '0x6f5e48fc', 155, '24ec144a8ac65e7b', 'padded55', 'cc11:confirmed', 'ret_cc4', [])),
    ('0x6f5e488b', 'E8', 'WALK-ONLY', None, ('0x6f5e4720', '0x6f5e48fc', 155, '24ec144a8ac65e7b', 'padded55', 'cc11:confirmed', 'ret_cc4', [])),
    ('0x6f5e63fd', 'E8', 'WALK-ONLY', None, ('0x6f5e63e0', '0x6f5e6648', 218, '350ced872d8f9d1b', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f5e6455', 'E8', 'WALK-ONLY', None, ('0x6f5e63e0', '0x6f5e6648', 218, '350ced872d8f9d1b', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f5e64e7', 'E8', 'WALK-ONLY', None, ('0x6f5e63e0', '0x6f5e6648', 218, '350ced872d8f9d1b', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f5e659a', 'E8', 'WALK-ONLY', None, ('0x6f5e63e0', '0x6f5e6648', 218, '350ced872d8f9d1b', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f5e6af4', 'E8', 'WALK-ONLY', None, ('0x6f5e6a10', '0x6f5e6b51', 103, '732f67c0b5256813', 'padded55', 'cc5:confirmed', 'ret_cc15', [])),
    ('0x6f5e7064', 'E8', 'WALK-ONLY', None, ('0x6f5e6ff0', '0x6f5e709f', 71, '7f1eff604d54cdc2', 'padded55', 'cc8:confirmed', 'ret_cc1', [])),
    ('0x6f5e70d1', 'E8', 'WALK-ONLY', None, ('0x6f5e70a0', '0x6f5e7106', 43, '41a87c24533a3d87', 'padded55', 'cc1:confirmed', 'ret_cc10', [])),
    ('0x6f5e75a6', 'E8', 'WALK-ONLY', None, ('0x6f5e7530', '0x6f5e7667', 100, 'b926eb1bbd57e9f6', 'padded55', 'cc7:confirmed', 'ret_cc9', [])),
    ('0x6f5e76ff', 'E8', 'WALK-ONLY', None, ('0x6f5e7670', '0x6f5e78d7', 195, 'be467ae9d2094bd9', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f5e7717', 'E8', 'WALK-ONLY', None, ('0x6f5e7670', '0x6f5e78d7', 195, 'be467ae9d2094bd9', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f5e7868', 'E8', 'WALK-ONLY', None, ('0x6f5e7670', '0x6f5e78d7', 195, 'be467ae9d2094bd9', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f5e79d3', 'E8', 'WALK-ONLY', None, ('0x6f5e7980', '0x6f5e7a5f', 87, '14714f9a771948ec', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f5e7acd', 'E8', 'WALK-ONLY', None, ('0x6f5e7aa0', '0x6f5e7bd8', 123, '5bf2ee2b49a39695', 'padded55', 'cc3:confirmed', 'ret_cc8', [])),
    ('0x6f5e87e9', 'E8', 'WALK-ONLY', None, ('0x6f5e8700', '0x6f5e8939', 196, '2ab7af0a0282b045', 'padded55', 'cc5:confirmed', 'ret_cc7', [])),
    ('0x6f5ea25c', 'E8', 'WALK-ONLY', None, ('0x6f5ea240', '0x6f5ea3e4', 135, '11ab8df20880503c', 'padded55', 'cc15:confirmed', 'ret_cc12', [])),
    ('0x6f5ea351', 'E8', 'WALK-ONLY', None, ('0x6f5ea240', '0x6f5ea3e4', 135, '11ab8df20880503c', 'padded55', 'cc15:confirmed', 'ret_cc12', [])),
    ('0x6f5ea369', 'E8', 'WALK-ONLY', None, ('0x6f5ea240', '0x6f5ea3e4', 135, '11ab8df20880503c', 'padded55', 'cc15:confirmed', 'ret_cc12', [])),
    ('0x6f5ea613', 'E8', 'WALK-ONLY', None, ('0x6f5ea490', '0x6f5ea81f', 266, 'fbbdcaf5ea5dfc9b', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f5eb1bf', 'E8', 'WALK-ONLY', None, ('0x6f5eb170', '0x6f5eb30d', 162, 'cf0620d223cd9691', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f5eb353', 'E8', 'WALK-ONLY', None, ('0x6f5eb310', '0x6f5eb383', 47, '6d05e406a151ed78', 'padded55', 'cc3:confirmed', 'ret_cc13', [])),
    ('0x6f5eb43b', 'E8', 'WALK-ONLY', None, ('0x6f5eb390', '0x6f5eb513', 134, '6138e6e939844c23', 'padded55', 'cc13:confirmed', 'ret_cc13', [])),
    ('0x6f5ebf90', 'E8', 'WALK-ONLY', None, ('0x6f5ebee0', '0x6f5ec019', 128, 'cd09522b109b4074', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f5ec6d8', 'E8', 'WALK-ONLY', None, ('0x6f5ec690', '0x6f5ec7c7', 113, 'dbf1a6a9d84d8e0f', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f5ec90f', 'E8', 'WALK-ONLY', None, ('0x6f5ec890', '0x6f5ec998', 88, 'f7c00b97d5635732', 'padded55', 'cc13:confirmed', 'ret_cc8', [])),
    ('0x6f5ec9f5', 'E8', 'WALK-ONLY', None, ('0x6f5ec9a0', '0x6f5ecb87', 160, '57d28b92de4d917e', 'padded55', 'cc8:confirmed', 'ret_cc9', [])),
    ('0x6f5ed577', 'E8', 'WALK-ONLY', None, ('0x6f5ed4f0', '0x6f5ed600', 91, '605c8b70a514ed8e', 'padded55', 'cc3:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f5edd29', 'E8', 'WALK-ONLY', None, ('0x6f5edcb0', '0x6f5ede81', 158, '564f8c86021b9cf1', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc15', [])),
    ('0x6f5ee06a', 'E8', 'WALK-ONLY', None, ('0x6f5ee000', '0x6f5ee140', 104, '3320dc624d087c7a', 'padded55', 'cc4:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f5ee33d', 'E8', 'WALK-ONLY', None, ('0x6f5ee300', '0x6f5ee419', 108, 'c49a4a2706bf6b87', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f5ee389', 'E8', 'WALK-ONLY', None, ('0x6f5ee300', '0x6f5ee419', 108, 'c49a4a2706bf6b87', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f5ee3d8', 'E8', 'WALK-ONLY', None, ('0x6f5ee300', '0x6f5ee419', 108, 'c49a4a2706bf6b87', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f5ee7a1', 'E8', 'WALK-ONLY', None, ('0x6f5ee750', '0x6f5ee803', 67, 'f961c2b9eba76065', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f5eebc9', 'E8', 'WALK-ONLY', None, ('0x6f5eeb40', '0x6f5eec63', 99, '11dc24be8e996fc1', 'padded55', 'cc15:confirmed', 'ret_cc13', [])),
    ('0x6f5ef4b7', 'E8', 'WALK-ONLY', None, ('0x6f5ef460', '0x6f5ef58a', 102, '8b2b447d4281376b', 'padded55', 'cc13:confirmed', 'ret_cc6', [])),
    ('0x6f5efbc8', 'E8', 'WALK-ONLY', None, ('0x6f5efb30', '0x6f5efc98', 124, '09aa8280bdedd81e', 'padded55', 'cc10:confirmed', 'ret_cc8', [])),
    ('0x6f5efe4b', 'E8', 'WALK-ONLY', None, ('0x6f5efdb0', '0x6f5eff13', 120, '12ec201179d20d18', 'padded55', 'cc7:confirmed', 'ret_cc13', [])),
    ('0x6f5f08bb', 'E8', 'WALK-ONLY', None, ('0x6f5f07e0', '0x6f5f094a', 122, 'cdb71613fc6f7804', 'padded55', 'cc2:confirmed', 'ret_cc6', [])),
    ('0x6f5f0b53', 'E8', 'WALK-ONLY', None, ('0x6f5f0ac0', '0x6f5f0bf0', 104, 'ffc980b0e48595e1', 'padded55', 'cc1:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f5f0de8', 'E8', 'WALK-ONLY', None, ('0x6f5f0ce0', '0x6f5f0e91', 146, '8a7537c5d0734ab7', 'padded55', 'cc11:confirmed', 'ret_cc15', [])),
    ('0x6f5f1140', 'E8', 'WALK-ONLY', None, ('0x6f5f1100', '0x6f5f12bb', 154, '3e6423ec2f73ec93', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f5f117c', 'E8', 'WALK-ONLY', None, ('0x6f5f1100', '0x6f5f12bb', 154, '3e6423ec2f73ec93', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f5f1192', 'E8', 'WALK-ONLY', None, ('0x6f5f1100', '0x6f5f12bb', 154, '3e6423ec2f73ec93', 'padded55', 'cc13:confirmed', 'ret_cc5', [])),
    ('0x6f5f1452', 'E8', 'WALK-ONLY', None, ('0x6f5f1400', '0x6f5f14d9', 87, '196f9ef6f8bdce09', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f5f1819', 'E8', 'WALK-ONLY', None, ('0x6f5f17a0', '0x6f5f19b5', 180, 'f1626df945391478', 'padded55', 'cc4:confirmed', 'ret_cc11', [])),
    ('0x6f5f1cb9', 'E8', 'WALK-ONLY', None, ('0x6f5f1c40', '0x6f5f1e11', 158, '1056558ac398ba2b', 'padded55', 'cc13:confirmed', 'ret_cc15', [])),
    ('0x6f5f2631', 'E8', 'WALK-ONLY', None, ('0x6f5f25e0', '0x6f5f2693', 67, '9ce83bfc80e2c394', 'padded55', 'cc12:confirmed', 'ret_cc13', [])),
    ('0x6f5f2e0a', 'E8', 'WALK-ONLY', None, ('0x6f5f2dd0', '0x6f5f2eb9', 90, 'dfb986333f25971e', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f5f2e3a', 'E8', 'WALK-ONLY', None, ('0x6f5f2dd0', '0x6f5f2eb9', 90, 'dfb986333f25971e', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f5f31b4', 'E8', 'WALK-ONLY', None, ('0x6f5f3110', '0x6f5f3293', 134, '6424155c2ef066d9', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f5f3586', 'E8', 'WALK-ONLY', None, ('0x6f5f3550', '0x6f5f367e', 118, '12461f9bf5eef198', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f603e91', 'E8', 'WALK-ONLY', None, ('0x6f603e50', '0x6f603ef0', 56, 'b761da543afbca2f', 'padded55', 'cc11:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f604b0a', 'E8', 'WALK-ONLY', None, ('0x6f604ae0', '0x6f604c55', 129, 'a209fcb6cc7a66c8', 'padded55', 'cc5:confirmed', 'ret_cc11', [])),
    ('0x6f604bba', 'E8', 'WALK-ONLY', None, ('0x6f604ae0', '0x6f604c55', 129, 'a209fcb6cc7a66c8', 'padded55', 'cc5:confirmed', 'ret_cc11', [])),
    ('0x6f604cb4', 'E8', 'WALK-ONLY', None, ('0x6f604c60', '0x6f604d3b', 84, '409eb6694f9aa2ee', 'padded55', 'cc11:confirmed', 'ret_cc5', [])),
    ('0x6f604deb', 'E8', 'WALK-ONLY', None, ('0x6f604d40', '0x6f604ed6', 147, '6b28d2a71f7e340e', 'padded55', 'cc5:confirmed', 'ret_cc10', [])),
    ('0x6f604f8b', 'E8', 'WALK-ONLY', None, ('0x6f604ee0', '0x6f605076', 147, 'a36a0e1a70fc761e', 'padded55', 'cc10:confirmed', 'ret_cc10', [])),
    ('0x6f60512b', 'E8', 'WALK-ONLY', None, ('0x6f605080', '0x6f605216', 147, '2afb293f03f11c81', 'padded55', 'cc10:confirmed', 'ret_cc10', [])),
    ('0x6f6052cb', 'E8', 'WALK-ONLY', None, ('0x6f605220', '0x6f6053b6', 147, '147e759ca3bf2857', 'padded55', 'cc10:confirmed', 'ret_cc10', [])),
    ('0x6f6053ee', 'E8', 'WALK-ONLY', None, ('0x6f6053c0', '0x6f60547f', 79, 'cfa52b56ff82934f', 'padded55', 'cc10:confirmed', 'ret_cc1', [])),
    ('0x6f60542e', 'E8', 'WALK-ONLY', None, ('0x6f6053c0', '0x6f60547f', 79, 'cfa52b56ff82934f', 'padded55', 'cc10:confirmed', 'ret_cc1', [])),
    ('0x6f6058ad', 'E8', 'WALK-ONLY', None, ('0x6f6057b0', '0x6f605991', 183, '96ffd0aadf8ca70f', 'padded55', 'cc4:confirmed', 'ret_cc15', [])),
    ('0x6f605b42', 'E8', 'WALK-ONLY', None, ('0x6f605a40', '0x6f605c24', 184, '6285fcdb64cf9553', 'padded55', 'cc4:confirmed', 'ret_cc12', [])),
    ('0x6f605c48', 'E8', 'WALK-ONLY', None, ('0x6f605c30', '0x6f605c6f', 28, 'e4e7a905fe20a682', 'padded55', 'cc12:confirmed', 'ret_cc1', [])),
    ('0x6f605c89', 'E8', 'WALK-ONLY', None, ('0x6f605c70', '0x6f605cee', 53, 'e63f8ed77d5af6ba', 'padded55', 'cc1:confirmed', 'ret_cc2', [])),
    ('0x6f605d09', 'E8', 'WALK-ONLY', None, ('0x6f605cf0', '0x6f605d80', 59, '8bd055256d61d5fb', 'padded55', 'cc2:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f605da1', 'E8', 'WALK-ONLY', None, ('0x6f605d80', '0x6f605df7', 50, 'ff967a34e4bc1415', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc9', [])),
    ('0x6f605ea9', 'E8', 'WALK-ONLY', None, ('0x6f605e00', '0x6f605fa9', 146, '42b82607ca434343', 'padded55', 'cc9:confirmed', 'ret_cc7', [])),
    ('0x6f606076', 'E8', 'WALK-ONLY', None, ('0x6f605fb0', '0x6f606181', 160, '526e0142152ab9f1', 'padded55', 'cc7:confirmed', 'ret_cc15', [])),
    ('0x6f6061a3', 'E8', 'WALK-ONLY', None, ('0x6f606190', '0x6f6061f1', 39, '72ee4d1b2b82482b', 'ccrun', 'cc15:confirmed', 'ret_cc15', [])),
    ('0x6f608b67', 'E8', 'WALK-ONLY', None, ('0x6f608b10', '0x6f608b9a', 54, '15c742092d73d618', 'padded55', 'cc9:confirmed', 'ret_cc6', [])),
    ('0x6f608bfa', 'E8', 'WALK-ONLY', None, ('0x6f608ba0', '0x6f608c7b', 84, 'db120cb0d83a9bfd', 'padded55', 'cc6:confirmed', 'ret_cc5', [])),
    ('0x6f608d07', 'E8', 'WALK-ONLY', None, ('0x6f608cf0', '0x6f608d5b', 42, '5ebcff3bdb10ee41', 'padded55', 'cc15:confirmed', 'ret_cc5', [])),
    ('0x6f608d38', 'E8', 'WALK-ONLY', None, ('0x6f608cf0', '0x6f608d5b', 42, '5ebcff3bdb10ee41', 'padded55', 'cc15:confirmed', 'ret_cc5', [])),
    ('0x6f608ff2', 'E8', 'WALK-ONLY', None, ('0x6f608fb0', '0x6f60900e', 35, '58e00cc568c5914b', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f60b408', 'E8', 'WALK-ONLY', None, ('0x6f60b3d0', '0x6f60b418', 33, 'c7c3d67fbfab03d0', 'padded55', 'cc9:confirmed', 'ret_cc8', [])),
    ('0x6f60b459', 'E8', 'WALK-ONLY', None, ('0x6f60b440', '0x6f60b4f7', 75, '0833302ff10d9412', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f60b470', 'E8', 'WALK-ONLY', None, ('0x6f60b440', '0x6f60b4f7', 75, '0833302ff10d9412', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f60b486', 'E8', 'WALK-ONLY', None, ('0x6f60b440', '0x6f60b4f7', 75, '0833302ff10d9412', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f60d8b4', 'E8', 'WALK-ONLY', None, ('0x6f60d860', '0x6f60db16', 247, 'be4ebb53aef9fe9b', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f60d8f5', 'E8', 'WALK-ONLY', None, ('0x6f60d860', '0x6f60db16', 247, 'be4ebb53aef9fe9b', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f60d9a2', 'E8', 'WALK-ONLY', None, ('0x6f60d860', '0x6f60db16', 247, 'be4ebb53aef9fe9b', 'padded55', 'cc9:confirmed', 'ret_cc10', [])),
    ('0x6f60e40e', 'E8', 'WALK-ONLY', None, ('0x6f60e360', '0x6f60e532', 155, '38c774493fe2deaf', 'padded55', 'cc15:confirmed', 'ret_cc14', [])),
    ('0x6f60e5c3', 'E8', 'WALK-ONLY', None, ('0x6f60e540', '0x6f60e746', 173, '3d9d461da2dbcee2', 'padded55', 'cc14:confirmed', 'ret_cc10', [])),
    ('0x6f60e94b', 'E8', 'WALK-ONLY', None, ('0x6f60e860', '0x6f60e9bb', 114, '8f557d3f7cb2f504', 'padded55', 'cc3:confirmed', 'ret_cc5', [])),
    ('0x6f60ea34', 'E8', 'WALK-ONLY', None, ('0x6f60e9c0', '0x6f60eb2c', 118, '62f033e55c1f46f6', 'padded55', 'cc5:confirmed', 'ret_cc4', [])),
    ('0x6f6105d8', 'E8', 'WALK-ONLY', None, ('0x6f610590', '0x6f6106cf', 106, 'b28a0b934249544a', 'padded55', 'cc9:confirmed', 'ret_cc1', [])),
    ('0x6f610718', 'E8', 'WALK-ONLY', None, ('0x6f6106d0', '0x6f61080f', 106, '769ff3449e2d3c94', 'padded55', 'cc1:confirmed', 'ret_cc1', [])),
    ('0x6f610836', 'E8', 'WALK-ONLY', None, ('0x6f610810', '0x6f61087d', 42, '16b632e72cb7c6c1', 'padded55', 'cc1:confirmed', 'ret_cc3', [])),
    ('0x6f610934', 'E8', 'WALK-ONLY', None, ('0x6f6108c0', '0x6f610a0f', 119, '184a73b87e449ca9', 'padded55', 'cc6:confirmed', 'ret_cc1', [])),
    ('0x6f6109b6', 'E8', 'WALK-ONLY', None, ('0x6f6108c0', '0x6f610a0f', 119, '184a73b87e449ca9', 'padded55', 'cc6:confirmed', 'ret_cc1', [])),
    ('0x6f61104a', 'E8', 'WALK-ONLY', None, ('0x6f611010', '0x6f6110ec', 78, '26a50e7490128149', 'padded55', 'cc7:confirmed', 'ret_cc4', [])),
    ('0x6f6111da', 'E8', 'WALK-ONLY', None, ('0x6f6111c0', '0x6f6112e1', 98, 'b53a7517db157852', 'padded55', 'cc11:confirmed', 'ret_cc15', [])),
    ('0x6f6119a1', 'E8', 'WALK-ONLY', None, ('0x6f611920', '0x6f6119fe', 90, '7d00f80c86a68988', 'padded55', 'cc4:confirmed', 'ret_cc2', [])),
    ('0x6f611bce', 'E8', 'WALK-ONLY', None, ('0x6f611b50', '0x6f611c27', 87, 'e116a5061d90e705', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f611cae', 'E8', 'WALK-ONLY', None, ('0x6f611c30', '0x6f611d02', 86, '88ef53f6624782b3', 'padded55', 'cc9:confirmed', 'ret_cc14', [])),
    ('0x6f6120a2', 'E8', 'WALK-ONLY', None, ('0x6f611ff0', '0x6f612329', 257, '6e7d4d4d72e67780', 'padded55', 'cc4:confirmed', 'ret_cc7', [])),
    ('0x6f612686', 'E8', 'WALK-ONLY', None, ('0x6f612610', '0x6f612887', 222, 'fd1f33f93192c4d5', 'padded55', 'cc2:confirmed', 'ret_cc9', [])),
    ('0x6f612931', 'E8', 'WALK-ONLY', None, ('0x6f612890', '0x6f6129df', 124, '12d53ee8dda10f13', 'padded55', 'cc9:confirmed', 'ret_cc1', [])),
    ('0x6f6129fe', 'E8', 'WALK-ONLY', None, ('0x6f6129e0', '0x6f612a13', 19, 'e9b4fdc5113128a2', 'padded55', 'cc1:confirmed', 'ret_cc13', [])),
    ('0x6f612aa1', 'E8', 'WALK-ONLY', None, ('0x6f612a20', '0x6f612aff', 91, '0d466b3ced98aded', 'padded55', 'cc13:confirmed', 'ret_cc1', [])),
    ('0x6f61364e', 'E8', 'WALK-ONLY', None, ('0x6f613630', '0x6f613669', 21, 'ea6fdb91caf130c1', 'ccrun', 'cc3:confirmed', 'jmp_tail_cc7', [])),
    ('0x6f61399c', 'E8', 'WALK-ONLY', None, ('0x6f613940', '0x6f6139ed', 70, '0d0a91d826b15e5e', 'padded55', 'cc1:confirmed', 'ret_cc3', [])),
    ('0x6f613a28', 'E8', 'WALK-ONLY', None, ('0x6f6139f0', '0x6f613a54', 41, 'c06aa76476a333e9', 'padded55', 'cc3:confirmed', 'ret_cc12', [])),
    ('0x6f613e99', 'E8', 'WALK-ONLY', None, ('0x6f613e20', '0x6f613eef', 75, '1b14bc6a148feee0', 'padded55', 'cc15:confirmed', 'ret_cc1', [])),
    ('0x6f614122', 'E8', 'WALK-ONLY', None, ('0x6f614030', '0x6f61415d', 109, '3d2afd60a376f0de', 'padded55', 'cc8:confirmed', 'ret_cc3', [])),
    ('0x6f614144', 'E8', 'WALK-ONLY', None, ('0x6f614030', '0x6f61415d', 109, '3d2afd60a376f0de', 'padded55', 'cc8:confirmed', 'ret_cc3', [])),
    ('0x6f620950', 'E8', 'WALK-ONLY', None, ('0x6f620870', '0x6f620a20', 149, '87ac1e55b4cf2ec6', 'padded55', 'cc10:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f620aab', 'E8', 'WALK-ONLY', None, ('0x6f620a20', '0x6f620af8', 73, 'ba9c784ecda294f8', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc8', [])),
    ('0x6f620b7f', 'E8', 'WALK-ONLY', None, ('0x6f620b50', '0x6f620b9c', 36, '31c4efd24a576d76', 'padded55', 'cc12:confirmed', 'ret_cc4', [])),
    ('0x6f621378', 'E8', 'WALK-ONLY', None, ('0x6f621330', '0x6f6213c9', 59, '8e4223e6e30ccd3f', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f6240c6', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f6240de', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f6240f6', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f62410e', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f624126', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f62413e', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f6241d7', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f624251', 'E8', 'WALK-ONLY', None, ('0x6f624090', '0x6f6246eb', 535, '7533b884ab9fc9e8', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f6264f9', 'E8', 'WALK-ONLY', None, ('0x6f6264c0', '0x6f626532', 48, 'ade453d0d8871e57', 'ccrun', 'cc10:confirmed', 'ret_cc14', [])),
    ('0x6f626968', 'E8', 'WALK-ONLY', None, ('0x6f626920', '0x6f6269af', 53, '96c0e9ded8ae7073', 'ccrun', 'cc13:confirmed', 'ret_cc1', [])),
    ('0x6f626a59', 'E8', 'WALK-ONLY', None, ('0x6f626a30', '0x6f626a6c', 24, 'b88b4ebc6a48cf29', 'ccrun', 'cc15:confirmed', 'ret_cc4', [])),
    ('0x6f626a98', 'E8', 'WALK-ONLY', None, ('0x6f626a70', '0x6f626aab', 24, '536052a9eb408cf3', 'ccrun', 'cc4:confirmed', 'ret_cc5', [])),
    ('0x6f628318', 'E8', 'WALK-ONLY', None, ('0x6f628250', '0x6f62839c', 109, 'd3c42ef1282a2cf6', 'padded55', 'cc12:confirmed', 'ret_cc4', [])),
    ('0x6f629cd4', 'E8', 'WALK-ONLY', None, ('0x6f629ba0', '0x6f629d39', 139, '59d293456961eb54', 'padded55', 'cc13:confirmed', 'ret_cc7', [])),
    ('0x6f62a129', 'E8', 'WALK-ONLY', None, ('0x6f62a100', '0x6f62a144', 26, '059e7da610f52706', 'ccrun', 'cc9:confirmed', 'ret_cc12', [])),
    ('0x6f62a16f', 'E8', 'WALK-ONLY', None, ('0x6f62a150', '0x6f62a182', 21, '8e3007af407ac190', 'ccrun', 'cc12:confirmed', 'ret_cc14', [])),
    ('0x6f62d3d6', 'E8', 'WALK-ONLY', None, ('0x6f62d390', '0x6f62d49e', 89, '0a092fff2034e9d7', 'padded55', 'cc10:confirmed', 'ret_cc2', [])),
    ('0x6f62dbc4', 'E8', 'WALK-ONLY', None, ('0x6f62db50', '0x6f62dc3a', 90, '5630d4d533c844f8', 'padded55', 'cc15:confirmed', 'ret_cc6', [])),
    ('0x6f62e763', 'E8', 'WALK-ONLY', None, ('0x6f62e730', '0x6f62e82d', 99, '5292d75e796071f2', 'padded55', 'cc14:confirmed', 'ret_cc3', [])),
    ('0x6f62e779', 'E8', 'WALK-ONLY', None, ('0x6f62e730', '0x6f62e82d', 99, '5292d75e796071f2', 'padded55', 'cc14:confirmed', 'ret_cc3', [])),
    ('0x6f62e790', 'E8', 'WALK-ONLY', None, ('0x6f62e730', '0x6f62e82d', 99, '5292d75e796071f2', 'padded55', 'cc14:confirmed', 'ret_cc3', [])),
    ('0x6f62e9b7', 'E8', 'WALK-ONLY', None, ('0x6f62e960', '0x6f62eee4', 474, '049c94c88f03839b', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f62e9cf', 'E8', 'WALK-ONLY', None, ('0x6f62e960', '0x6f62eee4', 474, '049c94c88f03839b', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f62e9e7', 'E8', 'WALK-ONLY', None, ('0x6f62e960', '0x6f62eee4', 474, '049c94c88f03839b', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f62e9ff', 'E8', 'WALK-ONLY', None, ('0x6f62e960', '0x6f62eee4', 474, '049c94c88f03839b', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f62ea17', 'E8', 'WALK-ONLY', None, ('0x6f62e960', '0x6f62eee4', 474, '049c94c88f03839b', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f62ea2f', 'E8', 'WALK-ONLY', None, ('0x6f62e960', '0x6f62eee4', 474, '049c94c88f03839b', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f62f094', 'E8', 'WALK-ONLY', None, ('0x6f62efb0', '0x6f62f1d6', 187, 'a02fbdd0d0653433', 'padded55', 'cc10:confirmed', 'ret_cc10', [])),
    ('0x6f62f0b6', 'E8', 'WALK-ONLY', None, ('0x6f62efb0', '0x6f62f1d6', 187, 'a02fbdd0d0653433', 'padded55', 'cc10:confirmed', 'ret_cc10', [])),
    ('0x6f62f2e1', 'E8', 'WALK-ONLY', None, ('0x6f62f1e0', '0x6f62f34e', 133, '42ca31196620d1fa', 'padded55', 'cc10:confirmed', 'ret_cc2', [])),
    ('0x6f6388bc', 'E8', 'WALK-ONLY', None, ('0x6f6387f0', '0x6f638bd1', 276, 'a370438d147701f8', 'padded55', 'cc10:confirmed', 'ret_cc15', [])),
    ('0x6f639754', 'E8', 'WALK-ONLY', None, ('0x6f6394e0', '0x6f639929', 309, '465a77bc95c4fdae', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f63add2', 'E8', 'WALK-ONLY', None, ('0x6f63ada0', '0x6f63adec', 32, '09586bd6e742e310', 'ccrun', 'cc12:confirmed', 'ret_cc4', [])),
    ('0x6f63d896', 'E8', 'WALK-ONLY', None, ('0x6f63d860', '0x6f63d8e7', 53, '1ac1bda9f73ce181', 'padded55', 'cc3:confirmed', 'ret_cc9', [])),
    ('0x6f64c1b6', 'E8', 'WALK-ONLY', None, ('0x6f64c1a0', '0x6f64c1d1', 21, 'e195d46294d0491e', 'padded55', 'cc15:confirmed', 'ret_cc15', [])),
    ('0x6f64c2d1', 'E8', 'WALK-ONLY', None, ('0x6f64c1e0', '0x6f64c418', 167, '80a6112ce708261e', 'padded55', 'cc15:confirmed', 'ret_cc8', [])),
    ('0x6f64c9c3', 'E8', 'WALK-ONLY', None, ('0x6f64c990', '0x6f64ca42', 70, '5ae9db62bbf24042', 'padded55', 'cc15:confirmed', 'ret_cc14', [])),
    ('0x6f651561', 'E8', 'WALK-ONLY', None, ('0x6f651540', '0x6f6515ed', 69, 'd338142edfa79bd1', 'seamless55', 'seamless:ret:confirmed', 'ret_cc3', [])),
    ('0x6f651579', 'E8', 'WALK-ONLY', None, ('0x6f651540', '0x6f6515ed', 69, 'd338142edfa79bd1', 'seamless55', 'seamless:ret:confirmed', 'ret_cc3', [])),
    ('0x6f6529fe', 'E8', 'WALK-ONLY', None, ('0x6f6529e0', '0x6f652a35', 35, '8926b83f1309f48d', 'ccrun', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f652a24', 'E8', 'WALK-ONLY', None, ('0x6f6529e0', '0x6f652a35', 35, '8926b83f1309f48d', 'ccrun', 'cc11:confirmed', 'jmp_tail_cc11', [])),
    ('0x6f6537c9', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f653814', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f653850', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f6539b1', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f653c46', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f65402f', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f6540a3', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f6540dd', 'E8', 'WALK-ONLY', None, ('0x6f653220', '0x6f654344', 1247, '43931bafdd367e9a', 'padded55', 'cc13:confirmed', 'bad_decode', ['IND'])),
    ('0x6f66711f', 'E8', 'AGREE', ('0x6f667100', '0x6f66717e', 'this-window'), ('0x6f667100', '0x6f66717e', 49, '396e2daefbc2cc62', 'ccrun', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f6671a2', 'E8', 'WALK-ONLY', None, ('0x6f667180', '0x6f66726f', 84, '2b5755724f94a197', 'padded55', 'cc2:confirmed', 'ret_cc1', [])),
    ('0x6f667b08', 'E8', 'WALK-ONLY', None, ('0x6f667ae0', '0x6f667b1e', 24, 'a79dee697ce1180b', 'ccrun', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f668f13', 'E8', 'WALK-ONLY', None, ('0x6f668f00', '0x6f668f22', 16, '2cbb010da28d9a91', 'ccrun', 'cc14:confirmed', 'ret_cc14', [])),
    ('0x6f668f80', 'E8', 'WALK-ONLY', None, ('0x6f668f40', '0x6f668f9a', 36, 'fb9fdecf0889f8c2', 'ccrun', 'cc12:confirmed', 'ret_cc6', [])),
    ('0x6f669d7e', 'E8', 'WALK-ONLY', None, ('0x6f669d60', '0x6f669df4', 59, '99372f0c9aaa7f93', 'padded55', 'cc10:confirmed', 'ret_cc12', [])),
    ('0x6f66b145', 'E8', 'WALK-ONLY', None, ('0x6f66b120', '0x6f66b19a', 48, '70c9046da15715d4', 'padded55', 'cc7:confirmed', 'ret_cc6', [])),
    ('0x6f66d408', 'E8', 'WALK-ONLY', None, ('0x6f66c930', '0x6f66db18', 1341, 'c88c319f1754ac52', 'padded55', 'cc11:confirmed', 'ret_cc8', ['IND'])),
    ('0x6f66d41f', 'E8', 'WALK-ONLY', None, ('0x6f66c930', '0x6f66db18', 1341, 'c88c319f1754ac52', 'padded55', 'cc11:confirmed', 'ret_cc8', ['IND'])),
    ('0x6f66d46e', 'E8', 'WALK-ONLY', None, ('0x6f66c930', '0x6f66db18', 1341, 'c88c319f1754ac52', 'padded55', 'cc11:confirmed', 'ret_cc8', ['IND'])),
    ('0x6f66d7ce', 'E8', 'WALK-ONLY', None, ('0x6f66c930', '0x6f66db18', 1341, 'c88c319f1754ac52', 'padded55', 'cc11:confirmed', 'ret_cc8', ['IND'])),
    ('0x6f66eb9e', 'E8', 'WALK-ONLY', None, ('0x6f66eb80', '0x6f66ebda', 38, '363ea875d884c1f7', 'ccrun', 'cc6:confirmed', 'ret_cc6', [])),
    ('0x6f66ebbf', 'E8', 'WALK-ONLY', None, ('0x6f66eb80', '0x6f66ebda', 38, '363ea875d884c1f7', 'ccrun', 'cc6:confirmed', 'ret_cc6', [])),
    ('0x6f66ed53', 'E8', 'WALK-ONLY', None, ('0x6f66ed10', '0x6f66eda6', 50, 'ce0e0ea79ccb83d7', 'padded55', 'cc7:confirmed', 'ret_cc10', [])),
    ('0x6f66ee95', 'E8', 'WALK-ONLY', None, ('0x6f66ee80', '0x6f66eec0', 27, '4a43421b9f0658b0', 'padded55', 'cc8:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f6718b6', 'E8', 'WALK-ONLY', None, ('0x6f6718a0', '0x6f6718d2', 23, '1bee11fbb609f531', 'ccrun', 'cc15:confirmed', 'ret_cc14', [])),
    ('0x6f672cd7', 'E8', 'WALK-ONLY', None, ('0x6f672c70', '0x6f672d51', 79, '479e8b1450605d07', 'padded55', 'cc9:confirmed', 'ret_cc15', [])),
    ('0x6f673177', 'E8', 'WALK-ONLY', None, ('0x6f673110', '0x6f6731f1', 79, 'c627639bb601070a', 'padded55', 'cc6:confirmed', 'ret_cc15', [])),
    ('0x6f6781b4', 'E8', 'WALK-ONLY', None, ('0x6f6781a0', '0x6f678217', 47, '55648fcd5564aa24', 'padded55', 'cc4:confirmed', 'ret_cc9', [])),
    ('0x6f67824a', 'E8', 'WALK-ONLY', None, ('0x6f678230', '0x6f678287', 32, '524be16c0b1c77af', 'ccrun', 'cc6:confirmed', 'ret_cc9', [])),
    ('0x6f67a20e', 'E8', 'WALK-ONLY', None, ('0x6f67a1e0', '0x6f67a2d5', 80, '795f382e43bb9edb', 'padded55', 'cc3:confirmed', 'ret_cc11', [])),
    ('0x6f67a537', 'E8', 'WALK-ONLY', None, ('0x6f67a2e0', '0x6f67a71f', 339, '4c4c308a65ba0efd', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f67a5fe', 'E8', 'WALK-ONLY', None, ('0x6f67a2e0', '0x6f67a71f', 339, '4c4c308a65ba0efd', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f67a629', 'E8', 'WALK-ONLY', None, ('0x6f67a2e0', '0x6f67a71f', 339, '4c4c308a65ba0efd', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f67a640', 'E8', 'WALK-ONLY', None, ('0x6f67a2e0', '0x6f67a71f', 339, '4c4c308a65ba0efd', 'padded55', 'cc11:confirmed', 'ret_cc1', [])),
    ('0x6f67ab3b', 'E8', 'WALK-ONLY', None, ('0x6f67a920', '0x6f67ab54', 185, '54ed6babebf79801', 'padded55', 'cc7:confirmed', 'ret_cc12', [])),
    ('0x6f67b6c3', 'E8', 'WALK-ONLY', None, ('0x6f67b5b0', '0x6f67bac2', 417, '4334cedcd91dc6b0', 'seamless55', 'seamless:ret_imm16:confirmed', 'ret_cc14', [])),
    ('0x6f67bc66', 'E8', 'WALK-ONLY', None, ('0x6f67bc50', '0x6f67bc81', 21, 'a53878cbed671980', 'padded55', 'cc3:confirmed', 'ret_cc15', [])),
    ('0x6f67c5d2', 'E8', 'WALK-ONLY', None, ('0x6f67c4d0', '0x6f67c648', 129, '96566bd5134a2f8e', 'padded55', 'cc5:confirmed', 'ret_cc8', [])),
    ('0x6f67f74a', 'E8', 'WALK-ONLY', None, ('0x6f67f730', '0x6f67f785', 32, '8cb0182fa1156f29', 'ccrun', 'cc8:confirmed', 'ret_cc11', [])),
    ('0x6f680e8e', 'E8', 'WALK-ONLY', None, ('0x6f680e70', '0x6f680f07', 59, '2c967eab84780353', 'padded55', 'cc4:confirmed', 'ret_cc9', [])),
    ('0x6f68abff', 'E8', 'WALK-ONLY', None, ('0x6f68abb0', '0x6f68aca2', 95, 'ed321145d3df9e04', 'padded55', 'cc12:confirmed', 'ret_cc14', [])),
    ('0x6f69870a', 'E8', 'WALK-ONLY', None, ('0x6f6986a0', '0x6f698723', 50, '91484bec0c9e81e6', 'padded55', 'cc14:confirmed', 'ret_cc13', [])),
    ('0x6f698adb', 'E8', 'WALK-ONLY', None, ('0x6f698aa0', '0x6f698b7e', 83, 'c7cd8673c8ce12f7', 'padded55', 'cc13:confirmed', 'ret_cc2', [])),
    ('0x6f698c09', 'E8', 'WALK-ONLY', None, ('0x6f698bf0', '0x6f698c51', 39, '3d0cc5f56035f854', 'padded55', 'cc3:confirmed', 'ret_cc15', [])),
    ('0x6f698cca', 'E8', 'WALK-ONLY', None, ('0x6f698c60', '0x6f698ce5', 53, '045bf45a49213ba5', 'padded55', 'cc15:confirmed', 'ret_cc11', [])),
    ('0x6f698d5f', 'E8', 'WALK-ONLY', None, ('0x6f698cf0', '0x6f698d7a', 53, '9f7c83fa23c07d0a', 'padded55', 'cc11:confirmed', 'ret_cc6', [])),
    ('0x6f698de9', 'E8', 'WALK-ONLY', None, ('0x6f698dd0', '0x6f698e36', 42, '3a415d9e4b8705c4', 'padded55', 'cc15:confirmed', 'ret_cc10', [])),
    ('0x6f698fa9', 'E8', 'WALK-ONLY', None, ('0x6f698f90', '0x6f698ff6', 42, '9b9f77c3a5274259', 'padded55', 'cc15:confirmed', 'ret_cc10', [])),
    ('0x6f6990c9', 'E8', 'WALK-ONLY', None, ('0x6f6990b0', '0x6f69910e', 40, 'd8e31e2527798ea9', 'padded55', 'cc3:confirmed', 'ret_cc2', [])),
    ('0x6f699129', 'E8', 'WALK-ONLY', None, ('0x6f699110', '0x6f699173', 41, '2523a9646148cc7d', 'padded55', 'cc2:confirmed', 'ret_cc13', [])),
    ('0x6f6991e6', 'E8', 'WALK-ONLY', None, ('0x6f6991d0', '0x6f6992b5', 77, 'b0a83d427b512e17', 'padded55', 'cc15:confirmed', 'ret_cc11', [])),
    ('0x6f6992d9', 'E8', 'WALK-ONLY', None, ('0x6f6992c0', '0x6f69931e', 40, 'e12ee1bce2e3fa99', 'padded55', 'cc11:confirmed', 'ret_cc2', [])),
    ('0x6f699339', 'E8', 'WALK-ONLY', None, ('0x6f699320', '0x6f699383', 41, '36c8572cd9a197fd', 'padded55', 'cc2:confirmed', 'ret_cc13', [])),
    ('0x6f6b0ce9', 'E8', 'WALK-ONLY', None, ('0x6f6b0c60', '0x6f6b0d38', 79, 'cad5fd0073ef98ce', 'padded55', 'cc15:confirmed', 'ret_cc8', [])),
    ('0x6f6bbd94', 'E8', 'WALK-ONLY', None, ('0x6f6bbcc0', '0x6f6bbe4a', 142, 'daf533bdcf608696', 'padded55', 'cc11:confirmed', 'ret_cc6', [])),
    ('0x6f6bbdb6', 'E8', 'WALK-ONLY', None, ('0x6f6bbcc0', '0x6f6bbe4a', 142, 'daf533bdcf608696', 'padded55', 'cc11:confirmed', 'ret_cc6', [])),
    ('0x6f6bc484', 'E8', 'WALK-ONLY', None, ('0x6f6bc3b0', '0x6f6bc536', 140, '626845bff7fef89f', 'padded55', 'cc11:confirmed', 'ret_cc10', [])),
    ('0x6f6bc4a6', 'E8', 'WALK-ONLY', None, ('0x6f6bc3b0', '0x6f6bc536', 140, '626845bff7fef89f', 'padded55', 'cc11:confirmed', 'ret_cc10', [])),
    ('0x6f88e188', 'E8', 'WALK-ONLY', None, ('0x6f88e130', '0x6f88e22a', 87, '25ae520667422870', 'ccrun', 'cc8:confirmed', 'ret_cc6', [])),
    ('0x6f88ea93', 'E8', 'WALK-ONLY', None, ('0x6f88ea80', '0x6f88eaa9', 20, 'e880550f12b2e831', 'ccrun', 'cc8:confirmed', 'ret_cc7', [])),
    ('0x6f88fe0e', 'E8', 'WALK-ONLY', None, ('0x6f88fdd0', '0x6f88fe45', 48, '228a92e30b4ec22a', 'ccrun', 'cc2:confirmed', 'ret_cc11', [])),
    ('0x6f890189', 'E8', 'WALK-ONLY', None, ('0x6f890110', '0x6f8905b1', 358, 'ae01194451dd8f55', 'padded55', 'cc8:confirmed', 'jmp_tail_cc15', [])),
    ('0x6f89028e', 'E8', 'WALK-ONLY', None, ('0x6f890110', '0x6f8905b1', 358, 'ae01194451dd8f55', 'padded55', 'cc8:confirmed', 'jmp_tail_cc15', [])),
    ('0x6f8902cb', 'E8', 'WALK-ONLY', None, ('0x6f890110', '0x6f8905b1', 358, 'ae01194451dd8f55', 'padded55', 'cc8:confirmed', 'jmp_tail_cc15', [])),
    ('0x6f8982fb', 'E8', 'WALK-ONLY', None, ('0x6f8981d0', '0x6f898445', 205, '08b8a71554a59a8f', 'padded55', 'cc6:confirmed', 'ret_cc11', [])),
    ('0x6f8983a6', 'E8', 'WALK-ONLY', None, ('0x6f8981d0', '0x6f898445', 205, '08b8a71554a59a8f', 'padded55', 'cc6:confirmed', 'ret_cc11', [])),
    ('0x6f8986ee', 'E8', 'WALK-ONLY', None, ('0x6f898560', '0x6f898816', 213, 'daae69048c19ecfe', 'padded55', 'cc2:confirmed', 'ret_cc10', [])),
    ('0x6f8987b2', 'E8', 'WALK-ONLY', None, ('0x6f898560', '0x6f898816', 213, 'daae69048c19ecfe', 'padded55', 'cc2:confirmed', 'ret_cc10', [])),
    ('0x6f8988a4', 'E8', 'WALK-ONLY', None, ('0x6f898820', '0x6f898baa', 298, 'fad068824590a610', 'padded55', 'cc10:confirmed', 'ret_cc6', [])),
    ('0x6f89895f', 'E8', 'WALK-ONLY', None, ('0x6f898820', '0x6f898baa', 298, 'fad068824590a610', 'padded55', 'cc10:confirmed', 'ret_cc6', [])),
    ('0x6f898d75', 'E8', 'WALK-ONLY', None, ('0x6f898ce0', '0x6f898f7d', 215, '76b4315134124bf2', 'padded55', 'cc14:confirmed', 'ret_cc3', [])),
    ('0x6f898e43', 'E8', 'WALK-ONLY', None, ('0x6f898ce0', '0x6f898f7d', 215, '76b4315134124bf2', 'padded55', 'cc14:confirmed', 'ret_cc3', [])),
    ('0x6f899afd', 'E8', 'WALK-ONLY', None, ('0x6f899ab0', '0x6f899beb', 113, '0ff76eab2643f9b3', 'padded55', 'cc15:confirmed', 'ret_cc5', [])),
    ('0x6f899d06', 'E8', 'WALK-ONLY', None, ('0x6f899c20', '0x6f899d9c', 133, '3316c3e9148b3ecd', 'padded55', 'cc13:confirmed', 'ret_cc4', [])),
    ('0x6f89b427', 'E8', 'WALK-ONLY', None, ('0x6f89b3f0', '0x6f89b4be', 87, 'fc582ff2188be2e8', 'padded55', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f89b43e', 'E8', 'WALK-ONLY', None, ('0x6f89b3f0', '0x6f89b4be', 87, 'fc582ff2188be2e8', 'padded55', 'cc9:confirmed', 'ret_cc2', [])),
    ('0x6f89b716', 'E8', 'WALK-ONLY', None, ('0x6f89b700', '0x6f89b75e', 39, 'e5b942cd4328a0c7', 'ccrun', 'cc6:confirmed', 'ret_cc2', [])),
    ('0x6f89b9d4', 'E8', 'WALK-ONLY', None, ('0x6f89b980', '0x6f89ba1d', 62, 'e497db596f375d24', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f89ba04', 'E8', 'WALK-ONLY', None, ('0x6f89b980', '0x6f89ba1d', 62, 'e497db596f375d24', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f89ba96', 'E8', 'WALK-ONLY', None, ('0x6f89ba40', '0x6f89bbb4', 135, '99d278f20f1be3ee', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f89bac2', 'E8', 'WALK-ONLY', None, ('0x6f89ba40', '0x6f89bbb4', 135, '99d278f20f1be3ee', 'padded55', 'cc5:confirmed', 'ret_cc12', [])),
    ('0x6f89bd9f', 'E8', 'WALK-ONLY', None, ('0x6f89bd40', '0x6f89bed9', 146, '25e7e66fc11436b0', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f89bdb6', 'E8', 'WALK-ONLY', None, ('0x6f89bd40', '0x6f89bed9', 146, '25e7e66fc11436b0', 'padded55', 'cc6:confirmed', 'ret_cc7', [])),
    ('0x6f89c3b0', 'E8', 'WALK-ONLY', None, ('0x6f89c310', '0x6f89c5f8', 260, '6ee78b7dbdb4e081', 'padded55', 'cc11:confirmed', 'ret_cc8', [])),
    ('0x6f89c553', 'E8', 'WALK-ONLY', None, ('0x6f89c310', '0x6f89c5f8', 260, '6ee78b7dbdb4e081', 'padded55', 'cc11:confirmed', 'ret_cc8', [])),
    ('0x6f89d998', 'E8', 'WALK-ONLY', None, ('0x6f89d930', '0x6f89db0c', 183, '158c08547bebd912', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f89d9b0', 'E8', 'WALK-ONLY', None, ('0x6f89d930', '0x6f89db0c', 183, '158c08547bebd912', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f89da4c', 'E8', 'WALK-ONLY', None, ('0x6f89d930', '0x6f89db0c', 183, '158c08547bebd912', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f89da64', 'E8', 'WALK-ONLY', None, ('0x6f89d930', '0x6f89db0c', 183, '158c08547bebd912', 'padded55', 'cc4:confirmed', 'ret_cc4', [])),
    ('0x6f89ed1f', 'E8', 'WALK-ONLY', None, ('0x6f89ec60', '0x6f89edd6', 130, 'a83e62a994da1462', 'padded55', 'cc4:confirmed', 'ret_cc10', [])),
    ('0x6f89ff51', 'E8', 'WALK-ONLY', None, ('0x6f89fef0', '0x6f8a012d', 201, '4a0eb6c9c17be964', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f8a0008', 'E8', 'WALK-ONLY', None, ('0x6f89fef0', '0x6f8a012d', 201, '4a0eb6c9c17be964', 'padded55', 'cc7:confirmed', 'ret_cc3', [])),
    ('0x6f8a04c1', 'E8', 'WALK-ONLY', None, ('0x6f8a0430', '0x6f8a06b9', 227, '6f7401661575af97', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f8a04d9', 'E8', 'WALK-ONLY', None, ('0x6f8a0430', '0x6f8a06b9', 227, '6f7401661575af97', 'padded55', 'cc7:confirmed', 'ret_cc7', [])),
    ('0x6f8a0827', 'E8', 'WALK-ONLY', None, ('0x6f8a06c0', '0x6f8a08e7', 205, 'f9bba8bb290addf3', 'padded55', 'cc7:confirmed', 'ret_cc9', [])),
    ('0x6f8a1104', 'E8', 'WALK-ONLY', None, ('0x6f8a10b0', '0x6f8a1257', 152, '9fd83c1d9ce418cb', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f8a111b', 'E8', 'WALK-ONLY', None, ('0x6f8a10b0', '0x6f8a1257', 152, '9fd83c1d9ce418cb', 'padded55', 'cc10:confirmed', 'ret_cc9', [])),
    ('0x6f8a1285', 'E8', 'WALK-ONLY', None, ('0x6f8a1260', '0x6f8a12dd', 51, '32fdd598bcfd324c', 'padded55', 'cc9:confirmed', 'ret_cc3', [])),
    ('0x6f8a16ce', 'E8', 'WALK-ONLY', None, ('0x6f8a1690', '0x6f8a1741', 66, 'cd74f5d5d62348fb', 'padded55', 'cc2:confirmed', 'ret_cc15', [])),
    ('0x6f8a16f5', 'E8', 'WALK-ONLY', None, ('0x6f8a1690', '0x6f8a1741', 66, 'cd74f5d5d62348fb', 'padded55', 'cc2:confirmed', 'ret_cc15', [])),
    ('0x6f8a1717', 'E8', 'WALK-ONLY', None, ('0x6f8a1690', '0x6f8a1741', 66, 'cd74f5d5d62348fb', 'padded55', 'cc2:confirmed', 'ret_cc15', [])),
    ('0x6f8a1b97', 'E8', 'WALK-ONLY', None, ('0x6f8a1ad0', '0x6f8a1cad', 158, 'c9de72afe791a595', 'padded55', 'cc11:confirmed', 'ret_cc3', [])),
    ('0x6f8a212e', 'E8', 'WALK-ONLY', None, ('0x6f8a2070', '0x6f8a2286', 202, '34a78eaafd7e204e', 'padded55', 'cc14:confirmed', 'ret_cc10', [])),
    ('0x6f8a22fb', 'E8', 'WALK-ONLY', None, ('0x6f8a2290', '0x6f8a252b', 225, '034a7e56fae631aa', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f8a2339', 'E8', 'WALK-ONLY', None, ('0x6f8a2290', '0x6f8a252b', 225, '034a7e56fae631aa', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f8a237d', 'E8', 'WALK-ONLY', None, ('0x6f8a2290', '0x6f8a252b', 225, '034a7e56fae631aa', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f8a23c1', 'E8', 'WALK-ONLY', None, ('0x6f8a2290', '0x6f8a252b', 225, '034a7e56fae631aa', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f8a2404', 'E8', 'WALK-ONLY', None, ('0x6f8a2290', '0x6f8a252b', 225, '034a7e56fae631aa', 'padded55', 'cc10:confirmed', 'ret_cc5', [])),
    ('0x6f8a2708', 'E8', 'WALK-ONLY', None, ('0x6f8a26d0', '0x6f8a27d4', 104, '93a3f91705bb4694', 'padded55', 'cc14:confirmed', 'ret_cc12', [])),
    ('0x6f8a28cc', 'E8', 'WALK-ONLY', None, ('0x6f8a2880', '0x6f8a2998', 103, '2a8c51b4bb20e3a9', 'padded55', 'cc4:confirmed', 'ret_cc8', [])),
    ('0x6f8a28e3', 'E8', 'WALK-ONLY', None, ('0x6f8a2880', '0x6f8a2998', 103, '2a8c51b4bb20e3a9', 'padded55', 'cc4:confirmed', 'ret_cc8', [])),
    ('0x6f8a66cf', 'E8', 'WALK-ONLY', None, ('0x6f8a65c0', '0x6f8a70f3', 805, 'eff2e2f67b5767d3', 'padded55', 'cc9:confirmed', 'ret_cc13', [])),
    ('0x6f8a73bd', 'E8', 'WALK-ONLY', None, ('0x6f8a7280', '0x6f8a74fe', 201, '9691289926a06e21', 'padded55', 'cc10:confirmed', 'ret_cc2', [])),
    ('0x6f8a9c64', 'E8', 'WALK-ONLY', None, ('0x6f8a9b30', '0x6f8a9e57', 254, '863f249d5d42f959', 'padded55', 'cc9:confirmed', 'ret_cc9', [])),
    ('0x6f8aa112', 'E8', 'WALK-ONLY', None, ('0x6f8aa0a0', '0x6f8aa13e', 57, 'f8bf4d225b6c8d2e', 'ccrun', 'cc1:confirmed', 'ret_cc2', [])),
    ('0x6f8aa82d', 'E8', 'WALK-ONLY', None, ('0x6f8aa730', '0x6f8aa980', 203, '4f21046da30a1d90', 'padded55', 'cc13:confirmed', 'ret_seamless_prologue', [])),
    ('0x6f8abc98', 'E8', 'WALK-ONLY', None, ('0x6f8abbd0', '0x6f8abd49', 136, '4bd918d39f62a1d9', 'padded55', 'cc15:confirmed', 'jmp_tail_cc7', [])),
    ('0x6f8ac276', 'E8', 'WALK-ONLY', None, ('0x6f8ac260', '0x6f8ac2b6', 31, '848787a23c95b019', 'padded55', 'cc4:confirmed', 'ret_cc10', [])),
    ('0x6f8acff4', 'E8', 'WALK-ONLY', None, ('0x6f8ace50', '0x6f8ad366', 417, '0b1b6c83bcf99101', 'padded55', 'cc4:confirmed', 'ret_cc10', [])),
    ('0x6f8ad032', 'E8', 'WALK-ONLY', None, ('0x6f8ace50', '0x6f8ad366', 417, '0b1b6c83bcf99101', 'padded55', 'cc4:confirmed', 'ret_cc10', [])),
    ('0x6f8ad629', 'E8', 'WALK-ONLY', None, ('0x6f8ad600', '0x6f8ad6de', 71, 'cfe1c20b3fcfbdd9', 'padded55', 'cc7:confirmed', 'ret_cc2', [])),
]
M1_HOSTS = {
    '0x6f1d9fd0': ('0x6f1da00e', 26, '970c54e120db7d0b', 1),
    '0x6f1da610': ('0x6f1da64e', 26, '03769e786cc93ebb', 1),
    '0x6f1dd900': ('0x6f1dd9b4', 71, '574aac59ad310265', 1),
    '0x6f1df1b0': ('0x6f1df21b', 44, '3aff1f173970b464', 1),
    '0x6f1e5ef0': ('0x6f1e5f49', 38, '2dcfe82ffc29dd3e', 1),
    '0x6f1e63f0': ('0x6f1e64bf', 78, 'ca3ed4cbefc51bed', 1),
    '0x6f1e64c0': ('0x6f1e652e', 43, '61779c71c136f6d9', 1),
    '0x6f1e6530': ('0x6f1e65ff', 78, 'd6d026433c2c74be', 1),
    '0x6f1e7340': ('0x6f1e73b9', 53, 'c56bb52cac48497c', 1),
    '0x6f1f2d40': ('0x6f1f2d78', 24, 'fe91871bfa6be94d', 1),
    '0x6f1f2fc0': ('0x6f1f2ff8', 24, '4916e2f644ac5a1c', 1),
    '0x6f1f5d30': ('0x6f1f5d68', 24, 'afa0070716399706', 1),
    '0x6f1f7140': ('0x6f1f7201', 76, 'b056d5ccd075af4f', 1),
    '0x6f1f7b00': ('0x6f1f7b38', 24, '999b74af6281683f', 1),
    '0x6f1fa510': ('0x6f1fa577', 49, 'b3584636e4d0dd32', 1),
    '0x6f1fa850': ('0x6f1fa899', 32, '8ad064f35d9bcf8d', 1),
    '0x6f1fa8a0': ('0x6f1fa8e9', 32, 'ee3dc0e095e5046d', 1),
    '0x6f1fa9c0': ('0x6f1fa9f3', 25, '8c873b45ce0e0cb0', 1),
    '0x6f1faa00': ('0x6f1faa33', 25, 'f66f3c2db06e7cc4', 1),
    '0x6f1fae40': ('0x6f1fae94', 34, '28ac4cc18a54225e', 1),
    '0x6f1faea0': ('0x6f1faedc', 28, 'ab0f3daa6dc8d459', 1),
    '0x6f1faf10': ('0x6f1faf4c', 28, 'e32c0a59e95d95f0', 1),
    '0x6f1fafa0': ('0x6f1fafe3', 28, '58652103de5ca49c', 1),
    '0x6f1fb0b0': ('0x6f1fb0f4', 30, 'be3ad0c277acbb5c', 1),
    '0x6f1fb590': ('0x6f1fb5cc', 26, '8a0b68b069fce94c', 1),
    '0x6f1fb750': ('0x6f1fb788', 24, '69599b3b6631da79', 1),
    '0x6f1fb790': ('0x6f1fb7d7', 33, 'bc7e1ae8c86258ff', 1),
    '0x6f1fb7e0': ('0x6f1fb828', 33, '52073ad1e9fee77d', 1),
    '0x6f1fb830': ('0x6f1fb869', 26, '372f70ee5eb7adaf', 1),
    '0x6f1fb870': ('0x6f1fb8ab', 25, 'c9876760167bbb9b', 1),
    '0x6f350900': ('0x6f3509f1', 91, '423e01cc19d32c10', 2),
    '0x6f376170': ('0x6f376359', 162, '6b818af3c931b40f', 1),
    '0x6f391bc0': ('0x6f391d71', 128, 'c4be086a8cc9a6c4', 1),
    '0x6f39a0e0': ('0x6f39a4a4', 301, '1794be7afcc3d242', 1),
    '0x6f3a1aa0': ('0x6f3a1c08', 133, 'de0f9eb739e5a2de', 1),
    '0x6f3a77b0': ('0x6f3a7863', 70, '1a8f8b597285ae89', 1),
    '0x6f3a9d20': ('0x6f3aa245', 444, '37ec2d68fdc5d89d', 8),
    '0x6f3aa260': ('0x6f3aa410', 122, '23a3d8880e8d924b', 1),
    '0x6f3aa410': ('0x6f3aa532', 90, '81a2efeb1bbff581', 1),
    '0x6f3aa840': ('0x6f3ab17b', 583, '2ff7bfc578fe8ee2', 1),
    '0x6f3ab180': ('0x6f3abb28', 684, 'cbc3f3875081cc20', 2),
    '0x6f3abb40': ('0x6f3abdd5', 201, 'd310a68a3cbf2daf', 1),
    '0x6f3ad030': ('0x6f3ad488', 366, 'f760f31a85203d07', 7),
    '0x6f3aeeb0': ('0x6f3af01a', 116, '45c78fd910052073', 1),
    '0x6f3b37f0': ('0x6f3b3950', 108, '4b32a60ce9f5e290', 1),
    '0x6f3b3fa0': ('0x6f3b4467', 315, '8df9b07d162213ac', 1),
    '0x6f3b56c0': ('0x6f3b580f', 98, '07c946507b2c5963', 1),
    '0x6f3b8eb0': ('0x6f3b8ff3', 106, '513368ae97a2807b', 1),
    '0x6f3b9520': ('0x6f3b96c0', 142, '335015bf56549485', 1),
    '0x6f3bcdd0': ('0x6f3bd14c', 242, '09638f9c0ccf150f', 1),
    '0x6f3bd260': ('0x6f3bd483', 168, '905746d9e2604655', 1),
    '0x6f3d7c80': ('0x6f3d7d1b', 66, '10fec43c926de431', 3),
    '0x6f3d9270': ('0x6f3d92ef', 54, '8db4371bf016c4e8', 1),
    '0x6f3d99a0': ('0x6f3d9af6', 110, '05e810c5010dd414', 1),
    '0x6f3da3c0': ('0x6f3da539', 128, '5b5633f19b913a9f', 1),
    '0x6f3da540': ('0x6f3da672', 112, '0c7236f4f01d3924', 2),
    '0x6f3dac10': ('0x6f3dae2e', 191, '45afaa84a06f077b', 1),
    '0x6f3dd180': ('0x6f3dd312', 131, 'cb32c38949029170', 1),
    '0x6f3dd320': ('0x6f3dd563', 194, '27d183e9d34dcd1f', 7),
    '0x6f3dd570': ('0x6f3dd6af', 96, '50df0ee22a46cd06', 1),
    '0x6f3df040': ('0x6f3df173', 115, 'fac6075b1262cd5a', 2),
    '0x6f3df1c0': ('0x6f3df22d', 45, '919a11662bb48f2e', 1),
    '0x6f3df340': ('0x6f3df54c', 179, '8e2ff94d0beaf495', 1),
    '0x6f3df5d0': ('0x6f3df62e', 40, 'e8ff0c9e0de38d45', 1),
    '0x6f3dfda0': ('0x6f3dff08', 125, '813faa3995e67ac7', 1),
    '0x6f3e0360': ('0x6f3e0427', 80, 'd881c1e6a242c2b8', 2),
    '0x6f3e0820': ('0x6f3e09af', 144, '9fcfdb6f511286f8', 1),
    '0x6f3e0db0': ('0x6f3e0e2f', 47, '122cebbd3ac1bd65', 1),
    '0x6f3e1080': ('0x6f3e1379', 265, 'e1cde7297f28e6d2', 1),
    '0x6f3e1690': ('0x6f3e171e', 56, 'f696a1a1c13f1574', 1),
    '0x6f3e19b0': ('0x6f3e1a1f', 47, 'c7aac531249f3323', 1),
    '0x6f3e1a20': ('0x6f3e1c1b', 195, 'cf9aeead34fc9bda', 2),
    '0x6f3e1d10': ('0x6f3e1eb5', 134, 'abde7eadc6094ab0', 3),
    '0x6f3e4a20': ('0x6f3e4c49', 188, '9c9322ede107a51e', 1),
    '0x6f3e4c50': ('0x6f3e4ecc', 184, 'd15cdf5d7c73b5f6', 1),
    '0x6f3e7df0': ('0x6f3e7f14', 106, '527a5511292f65ac', 1),
    '0x6f3ea020': ('0x6f3ea098', 46, 'fd48edce915ddd26', 1),
    '0x6f3ea0a0': ('0x6f3ea0be', 13, 'f4f596e356bcb202', 1),
    '0x6f3ea0c0': ('0x6f3ea1ca', 104, 'b9bbf84d0d21f6af', 6),
    '0x6f3ea640': ('0x6f3eac45', 499, 'dc1c5ae2608c4d0e', 6),
    '0x6f3eb760': ('0x6f3ebae2', 313, '355ca240556bb1d7', 9),
    '0x6f3ebb90': ('0x6f3ebbce', 24, 'dfb77f1fa9843aa6', 1),
    '0x6f3ebef0': ('0x6f3ec41f', 411, 'd3e828fee3015220', 2),
    '0x6f3ee470': ('0x6f3ee4dd', 44, 'a0006e0c6e4bb6b6', 1),
    '0x6f3ee4e0': ('0x6f3ee4fe', 13, '98ad2707d17e6f99', 1),
    '0x6f3ee6f0': ('0x6f3eea2e', 275, 'e57f5d30ba35e625', 8),
    '0x6f3eea30': ('0x6f3eecaf', 211, '773016818403de93', 6),
    '0x6f3ef680': ('0x6f3ef812', 137, 'c5be3ed24473ec50', 1),
    '0x6f3f0360': ('0x6f3f08ea', 380, '20625a393dbdc89e', 1),
    '0x6f3f67c0': ('0x6f3f683a', 53, '649536fe4265f918', 1),
    '0x6f3f6840': ('0x6f3f68ba', 53, '35d1164187d275e3', 1),
    '0x6f3f9170': ('0x6f3f9257', 87, '7b9d4e8a692d1587', 1),
    '0x6f3f9260': ('0x6f3f9318', 70, '1e71694b71593d83', 1),
    '0x6f3fefa0': ('0x6f3ff028', 58, 'e9fb6a7d4d156aee', 3),
    '0x6f404cd0': ('0x6f404d68', 62, '11d5c08a0b381bdc', 1),
    '0x6f405270': ('0x6f405399', 105, '7b6516ae28446adb', 1),
    '0x6f405ed0': ('0x6f405fd9', 93, '0a4286692e5aa293', 1),
    '0x6f407000': ('0x6f407255', 216, 'fdf3b1a43c3706be', 1),
    '0x6f407f90': ('0x6f4082a0', 283, '89b47fbeaf71280f', 1),
    '0x6f408d70': ('0x6f408f1f', 127, '1e353de5aa7f5d52', 1),
    '0x6f40bc30': ('0x6f40bde6', 154, '4bb3e2118ae4db86', 1),
    '0x6f40c360': ('0x6f40c3d8', 46, '17a2ddbb56749501', 1),
    '0x6f40c3e0': ('0x6f40c4de', 102, '0e8ac50c9c9788ce', 5),
    '0x6f412b00': ('0x6f412bac', 70, '69bdda3c3f2e2e57', 1),
    '0x6f412bb0': ('0x6f412cdc', 107, 'ca9a126f399a3843', 1),
    '0x6f412f90': ('0x6f41310d', 130, '48384de73bd80dd5', 2),
    '0x6f4136b0': ('0x6f41375a', 61, 'eab70d412c31742f', 1),
    '0x6f413760': ('0x6f413913', 145, '29e5de40346b65a3', 1),
    '0x6f413af0': ('0x6f413c1f', 102, '28bf16cf96b3f25d', 1),
    '0x6f413c20': ('0x6f413ceb', 75, '6912bd661f1379ab', 3),
    '0x6f413d30': ('0x6f413e06', 78, '20242bf529b7e873', 1),
    '0x6f414cb0': ('0x6f414d90', 93, 'f410ac3177f710a0', 1),
    '0x6f4156c0': ('0x6f41584a', 124, '275e223bee11f505', 1),
    '0x6f4162d0': ('0x6f4163ff', 97, '8e6c72f0858138de', 1),
    '0x6f416400': ('0x6f41665a', 195, 'd87eca7709f8b0af', 1),
    '0x6f416860': ('0x6f4169d8', 123, 'ee3ef20b6f369bcc', 1),
    '0x6f4174b0': ('0x6f4175d7', 102, '9370303837ed0859', 1),
    '0x6f417610': ('0x6f41777e', 130, '5934ceabda864457', 2),
    '0x6f4187d0': ('0x6f418ca8', 413, '0cdbc6b702b5f791', 9),
    '0x6f4190a0': ('0x6f41922a', 133, '7d80ae4d4b7e88d3', 1),
    '0x6f4196d0': ('0x6f4199ca', 224, '3d52214879ade085', 2),
    '0x6f41a3a0': ('0x6f41a7b7', 303, '1c7fcdd9172d1322', 1),
    '0x6f41aa50': ('0x6f41ab7d', 102, '5a2c3b594b6fef6c', 1),
    '0x6f41ab80': ('0x6f41acb5', 102, '2b4ab88ed3910bcf', 1),
    '0x6f41cac0': ('0x6f41cba0', 86, 'c1ba02b794c21073', 1),
    '0x6f41cbd0': ('0x6f41cf46', 313, '5fb031f9306eaaf1', 1),
    '0x6f41cfd0': ('0x6f41d057', 56, 'd99ca208814dc5b1', 1),
    '0x6f41d310': ('0x6f41d3fb', 85, '2f7ac8b53b8b28ee', 2),
    '0x6f41da10': ('0x6f41dac5', 78, '1b528aa9afc4449d', 1),
    '0x6f46daf0': ('0x6f46dc4a', 126, '4deb5b4b936c4c1c', 2),
    '0x6f46e150': ('0x6f46e1c7', 45, 'e37eb3fa84c7ddf9', 1),
    '0x6f46e570': ('0x6f46e596', 16, 'dd3f88f26649d859', 1),
    '0x6f46e5a0': ('0x6f46e624', 57, 'b78b79b828b42110', 1),
    '0x6f46fbf0': ('0x6f46fc4a', 38, '3f51511566761f86', 1),
    '0x6f46ffc0': ('0x6f46fff1', 20, 'ee63e83b3573e6d0', 1),
    '0x6f470c80': ('0x6f470c99', 10, 'e25a86a7d5c26081', 1),
    '0x6f471810': ('0x6f4718bb', 64, '0bc584d484994b3c', 1),
    '0x6f471940': ('0x6f471a16', 74, '5581718a8b530dc7', 1),
    '0x6f471a90': ('0x6f471b04', 46, '24ee6936472d73da', 1),
    '0x6f471b10': ('0x6f471b35', 15, '5146fe0511ea6851', 1),
    '0x6f471b90': ('0x6f471c3b', 64, 'edc521526b16c1b7', 1),
    '0x6f47a160': ('0x6f47a2f0', 148, 'f922a13ad2fa5a8a', 1),
    '0x6f47b8c0': ('0x6f47b8fe', 26, '69cd18b42ffc2230', 1),
    '0x6f47bc80': ('0x6f47bdb4', 102, '4a09e2d8111e8e7d', 1),
    '0x6f47ff50': ('0x6f4809fb', 768, 'd2e9b87088737978', 6),
    '0x6f49b330': ('0x6f49b48c', 124, 'b900b3965b28810d', 1),
    '0x6f49b490': ('0x6f49b605', 120, '1363ba1fcac67e88', 2),
    '0x6f49b610': ('0x6f49b79d', 144, '823af9c7873d41cc', 1),
    '0x6f49b7a0': ('0x6f49b92d', 144, 'aab6311752d2cca2', 1),
    '0x6f49b930': ('0x6f49baec', 162, 'bd6547adf8f1065a', 2),
    '0x6f49baf0': ('0x6f49bcac', 162, '448db72be2e7ff7b', 2),
    '0x6f49bcb0': ('0x6f49bd8e', 82, '87d0c6e28eeb08d7', 1),
    '0x6f49bd90': ('0x6f49be6e', 82, '11450ecb509c6e1f', 1),
    '0x6f49be70': ('0x6f49bf50', 83, '6e78fcf0230ccc2d', 1),
    '0x6f49bf50': ('0x6f49c030', 83, '7df2aa27b0dee16e', 1),
    '0x6f49c030': ('0x6f49c1c8', 150, 'bbd3c6ab20053523', 1),
    '0x6f49c4c0': ('0x6f49c52c', 47, 'e372db5e2f9ad867', 1),
    '0x6f49c530': ('0x6f49c5a8', 51, '456b10a0aba4d8f2', 1),
    '0x6f49c650': ('0x6f49c70d', 65, '49d346356b53d12f', 1),
    '0x6f49c710': ('0x6f49c77b', 41, '32105163597759ce', 1),
    '0x6f49c780': ('0x6f49c885', 95, 'd77f695ccdf8f94b', 2),
    '0x6f49c890': ('0x6f49c985', 89, '0e08f05786c66304', 1),
    '0x6f49c990': ('0x6f49ca0e', 53, '3777c24fa8c47af4', 1),
    '0x6f49cab0': ('0x6f49cb59', 67, '19d2597a8f84ee5e', 1),
    '0x6f49cb60': ('0x6f49cc09', 67, '8c6d289f84d10dc5', 1),
    '0x6f49cc10': ('0x6f49cc88', 51, '6805b4660db16d26', 1),
    '0x6f49ceb0': ('0x6f49d072', 155, '12fc8914be29d5db', 1),
    '0x6f49d9c0': ('0x6f49daf3', 115, '63759c190fe51600', 1),
    '0x6f49f8c0': ('0x6f49f957', 57, 'e80af4ddcb396e1c', 1),
    '0x6f49f960': ('0x6f49fa76', 96, '2a3dfc66281776f7', 1),
    '0x6f4a0440': ('0x6f4a04cf', 59, '8bc2cfa8a5d927bb', 1),
    '0x6f4a07d0': ('0x6f4a086f', 65, 'a264d4f16b9a14ab', 4),
    '0x6f4a13f0': ('0x6f4a1555', 123, '56513196609faacc', 1),
    '0x6f4a1570': ('0x6f4a15b9', 31, 'cc4e9e915577192d', 1),
    '0x6f4a1660': ('0x6f4a1782', 115, 'eba5fa9414771fa7', 1),
    '0x6f4a1c30': ('0x6f4a1c56', 15, '449322372e3bc3bd', 1),
    '0x6f4a1e80': ('0x6f4a21a9', 274, 'f45ac08dacfae624', 1),
    '0x6f4aaba0': ('0x6f4aacdf', 106, '9230db49f4e081f8', 1),
    '0x6f4aacf0': ('0x6f4aad22', 21, 'cdf64bbb500c6acd', 1),
    '0x6f4aad80': ('0x6f4aae54', 79, 'b28b432bdfb064ee', 1),
    '0x6f4ab0b0': ('0x6f4ab247', 139, 'bd1a29280dd9f930', 1),
    '0x6f4abb00': ('0x6f4abc23', 115, 'dfcbaa7a394e5474', 1),
    '0x6f4abcc0': ('0x6f4abe76', 159, '638dc42528f8151f', 2),
    '0x6f4ac5a0': ('0x6f4ac5ff', 37, 'a0632f6ff182f5e9', 2),
    '0x6f4ac8e0': ('0x6f4aca35', 122, '40467504c9048dec', 1),
    '0x6f4aca40': ('0x6f4accd6', 226, 'f337f1cd1764bcae', 1),
    '0x6f4acf10': ('0x6f4ad1df', 257, '5b2e6058f523d64a', 2),
    '0x6f4adcf0': ('0x6f4addcb', 89, '130e668643e3f3a0', 1),
    '0x6f4ae140': ('0x6f4ae2c1', 130, '906f46c3e992853b', 1),
    '0x6f4ae2d0': ('0x6f4ae3e5', 114, '9dff3754693f1da7', 1),
    '0x6f4ae3f0': ('0x6f4ae425', 22, 'e6d496fd8e4f83ff', 1),
    '0x6f4aeb80': ('0x6f4aebcd', 32, '5583bbbd733be3cd', 1),
    '0x6f4aebe0': ('0x6f4aed59', 133, '7ee470cb65d40f59', 2),
    '0x6f4af1b0': ('0x6f4af304', 119, '430b2413fdce61a8', 2),
    '0x6f4af930': ('0x6f4afa3e', 100, '28a8cc10a86062d0', 1),
    '0x6f4afce0': ('0x6f4afe6c', 144, 'a455e1d0c33e7141', 2),
    '0x6f4b0460': ('0x6f4b0638', 164, '63e65d55456e5b70', 1),
    '0x6f4b9b30': ('0x6f4b9b6b', 23, '7ced5d4c1e124dc9', 1),
    '0x6f4be810': ('0x6f4be978', 127, '52942bcd4f970785', 1),
    '0x6f4bf280': ('0x6f4bf3e5', 127, '85c867dd983b5a7c', 1),
    '0x6f4c50b0': ('0x6f4c51fd', 108, 'a743e8421f1ee6ab', 1),
    '0x6f4c6c00': ('0x6f4c6d24', 111, 'b5fb4520f4b9899c', 6),
    '0x6f4c6fa0': ('0x6f4c7051', 68, 'e1fc8f0f339104ac', 1),
    '0x6f4c7090': ('0x6f4c715c', 71, '7f354c5922935a48', 1),
    '0x6f4c73e0': ('0x6f4c7425', 27, 'bb0dce77687eba50', 1),
    '0x6f4c7430': ('0x6f4c74e4', 71, 'c8a4b05d16edad15', 2),
    '0x6f4c8ee0': ('0x6f4c8f3d', 37, 'a1ab31644f1cb1c4', 1),
    '0x6f4c8f40': ('0x6f4c8f9d', 37, 'a486831ae3f7aeef', 1),
    '0x6f4c8fa0': ('0x6f4c91f3', 210, '6ed0718ddd015931', 1),
    '0x6f4cb810': ('0x6f4cb84d', 21, '1ef9ea120832321e', 1),
    '0x6f4cb850': ('0x6f4cb88d', 21, '85725cbf554de4d1', 1),
    '0x6f4cbbe0': ('0x6f4cbc12', 21, '4d7392479e561b4f', 1),
    '0x6f4d02c0': ('0x6f4d0303', 26, '790792c34e6dc56b', 1),
    '0x6f4d0c60': ('0x6f4d10a3', 371, '0e534b7e643703cf', 2),
    '0x6f4d1fc0': ('0x6f4d2099', 87, '21e144eec593fe50', 1),
    '0x6f4d2740': ('0x6f4d2864', 111, '7f72563aaed42da0', 6),
    '0x6f4e3170': ('0x6f4e31e9', 48, '0a12e4e6db872fa9', 2),
    '0x6f4e3330': ('0x6f4e348e', 127, '57786acc7ed44297', 1),
    '0x6f4e3500': ('0x6f4e357e', 53, 'b771a6a6f05df037', 1),
    '0x6f4e36d0': ('0x6f4e37e1', 109, '867406c1f64e7239', 1),
    '0x6f4e3980': ('0x6f4e39fe', 53, '4553c6b5d154c832', 1),
    '0x6f4e3ac0': ('0x6f4e3b35', 50, 'bd278585f54e7b51', 1),
    '0x6f4e40f0': ('0x6f4e415c', 47, '93d18830bc914b4d', 1),
    '0x6f4e5140': ('0x6f4e527b', 120, 'd33002c7d29755f5', 2),
    '0x6f4e5280': ('0x6f4e5338', 68, '1419e1a08eaed74e', 1),
    '0x6f4e6b20': ('0x6f4e6da8', 240, '7e449edeb375c591', 1),
    '0x6f4e6ea0': ('0x6f4e6f10', 47, '60b1768693abce56', 2),
    '0x6f4edb10': ('0x6f4edc0f', 101, 'dcdb31e8f496daee', 1),
    '0x6f4edd20': ('0x6f4ede27', 107, 'a8fac3d50b7ee691', 1),
    '0x6f4ee0c0': ('0x6f4ee0fd', 26, 'e50fe703e5480c35', 1),
    '0x6f4ee9d0': ('0x6f4eebc3', 194, '52b54c9a8cd596e2', 3),
    '0x6f4eed70': ('0x6f4eee38', 79, '246c95c8a2222f25', 1),
    '0x6f4ef270': ('0x6f4ef42e', 155, '963427bd6e963324', 3),
    '0x6f4f02f0': ('0x6f4f03ed', 92, '07cac2d52df837cb', 2),
    '0x6f4f0930': ('0x6f4f0a64', 111, '08bde5b6e098e79f', 1),
    '0x6f4f0be0': ('0x6f4f0d62', 131, '9f966609aa4556b6', 1),
    '0x6f4f71b0': ('0x6f4f71d5', 15, 'b756708b9a4eb194', 1),
    '0x6f4f94c0': ('0x6f4f96fb', 198, '87e1f1e041b0247e', 1),
    '0x6f4fba60': ('0x6f4fbbc9', 124, 'ee7d15aaab23680f', 1),
    '0x6f504010': ('0x6f5042d1', 245, '2b3ccc0a3046c602', 3),
    '0x6f504490': ('0x6f50463f', 161, 'd8abac32ed0b4e60', 1),
    '0x6f504640': ('0x6f5047de', 155, 'e15c9f9c76b10090', 1),
    '0x6f5076c0': ('0x6f50785a', 145, '9036fece1b1626a8', 5),
    '0x6f507cd0': ('0x6f507de2', 100, 'f4fbd133ccc443f5', 1),
    '0x6f508540': ('0x6f508b7d', 371, '843bcc7eea52a6e0', 1),
    '0x6f509200': ('0x6f5093a1', 146, 'ddb76828cd4c21dc', 5),
    '0x6f50a450': ('0x6f50a628', 143, '8b5bd4aeb51e29b5', 1),
    '0x6f50a640': ('0x6f50a673', 22, '4df6bf46a7275286', 1),
    '0x6f50a9d0': ('0x6f50ae0a', 344, '32966c29f6a0ffa2', 1),
    '0x6f50b5e0': ('0x6f50b6fa', 105, '1753ba46b9df1254', 1),
    '0x6f50b790': ('0x6f50b8ce', 116, 'ac90312be5b18d57', 1),
    '0x6f50bd70': ('0x6f50be86', 107, '7b28a82c55d5ee6e', 1),
    '0x6f50cdc0': ('0x6f50cea1', 82, 'c32fd1095faf5381', 1),
    '0x6f50d3f0': ('0x6f50d6c9', 220, '8c49f12f9f739f56', 1),
    '0x6f50d940': ('0x6f50dd27', 319, 'f6d22f6f1ef5d354', 1),
    '0x6f50dd30': ('0x6f50df41', 189, 'ec51aba1bda37804', 3),
    '0x6f50e0a0': ('0x6f50e1e2', 113, 'e2597f4195457a19', 1),
    '0x6f50f910': ('0x6f50fa82', 131, 'c73eac35908f7045', 3),
    '0x6f512e10': ('0x6f512f72', 122, '01daeac0d5635644', 3),
    '0x6f513d90': ('0x6f513f15', 132, '44f57434adc4c4f7', 1),
    '0x6f5154f0': ('0x6f5157db', 257, '909b08fdca50cb5c', 2),
    '0x6f523910': ('0x6f5239b1', 61, '108645dac355fb6f', 1),
    '0x6f5239c0': ('0x6f523a61', 61, 'b2eb64ff079a7b7a', 1),
    '0x6f523a70': ('0x6f523b92', 109, '94b35191a539449c', 1),
    '0x6f523ba0': ('0x6f523cc2', 109, '09ef8b012cfcb098', 1),
    '0x6f523cd0': ('0x6f523e5c', 145, '9f8a331c2bb50a37', 1),
    '0x6f523e60': ('0x6f523fec', 145, '764a8ab47055c4a3', 1),
    '0x6f524220': ('0x6f524349', 114, '1783a8962f554247', 1),
    '0x6f5243b0': ('0x6f524594', 184, 'b47d8aa236741275', 1),
    '0x6f524640': ('0x6f5247c7', 154, '880329271b4f4850', 3),
    '0x6f524ad0': ('0x6f524b39', 44, 'e50de48bad926305', 1),
    '0x6f524b40': ('0x6f524bbe', 53, '55e486cf377f5788', 1),
    '0x6f524bc0': ('0x6f524d91', 160, 'd8cd81b749db2748', 1),
    '0x6f526790': ('0x6f52684f', 74, 'dfdcacee401e2247', 1),
    '0x6f526be0': ('0x6f526cf3', 93, '7e0b88eb7a50f1a4', 1),
    '0x6f527870': ('0x6f527969', 93, '0dd171965da9d31b', 1),
    '0x6f528760': ('0x6f52893d', 163, '06179ca5dad39fdb', 1),
    '0x6f528bc0': ('0x6f528c0c', 31, 'c2a150e4b5163bcd', 1),
    '0x6f528fc0': ('0x6f52902c', 44, 'a2a3297a51b39a68', 1),
    '0x6f529200': ('0x6f5292d6', 81, 'be8392c4dc49ea86', 1),
    '0x6f52b7a0': ('0x6f52b8e1', 109, '7a712b06516efa88', 2),
    '0x6f52ce40': ('0x6f52cfda', 149, 'a56271e4c537d9b5', 1),
    '0x6f52ecc0': ('0x6f52edff', 106, 'daa882d8fda9e796', 1),
    '0x6f52f120': ('0x6f52f2f2', 178, '8f89772222eb147d', 1),
    '0x6f52f3e0': ('0x6f52f4c8', 87, 'b268fa4fea55263e', 1),
    '0x6f530130': ('0x6f53025d', 110, '38a6879f51566a94', 1),
    '0x6f530690': ('0x6f5306c3', 21, 'b0e82b71b08629b0', 1),
    '0x6f5308c0': ('0x6f5309be', 104, 'f0ab6d49be30264b', 1),
    '0x6f531410': ('0x6f5314f8', 87, 'ce76d8de6ff7816b', 1),
    '0x6f531870': ('0x6f531b46', 239, '4cf138a5dafb13e7', 1),
    '0x6f5324e0': ('0x6f5325ee', 100, '7fdc8df7aae40e65', 1),
    '0x6f532860': ('0x6f5329fd', 150, 'edd9d03d3d4c1038', 1),
    '0x6f5331a0': ('0x6f53330f', 132, '0b28a00c3bd0cd85', 1),
    '0x6f5335c0': ('0x6f533741', 142, '028a0d1299bcff50', 1),
    '0x6f533a00': ('0x6f533aac', 70, 'e36e1f3f274e3128', 1),
    '0x6f533ab0': ('0x6f533d12', 221, '1be094bb3c8a3fb4', 1),
    '0x6f533d20': ('0x6f533f73', 216, '62e575f4c15fad5a', 1),
    '0x6f534010': ('0x6f534098', 57, '201562917a034692', 1),
    '0x6f5340a0': ('0x6f534128', 57, '905668e3077dd356', 1),
    '0x6f534800': ('0x6f5349a2', 138, 'a0aa763d5285071a', 1),
    '0x6f540af0': ('0x6f540bb3', 70, '5961eabbed80a20a', 1),
    '0x6f549520': ('0x6f549651', 112, '77a645c5be8e2f40', 1),
    '0x6f54bd60': ('0x6f54be23', 76, 'a196423726399359', 1),
    '0x6f54c6c0': ('0x6f54c7dd', 99, 'fc6ee51373c4e07a', 1),
    '0x6f54d420': ('0x6f54d51f', 98, 'a1e6a050a4292ae1', 1),
    '0x6f54dab0': ('0x6f54dbc2', 101, 'bce1f726beff3dd2', 1),
    '0x6f54dff0': ('0x6f54e011', 13, '4d0b0dca15c4301b', 1),
    '0x6f561460': ('0x6f561525', 77, '69f469184a8f8948', 1),
    '0x6f561530': ('0x6f5615f5', 77, '34b9c0ac622b37ce', 1),
    '0x6f561600': ('0x6f56172b', 110, 'bfe7afa02904d6e6', 1),
    '0x6f561730': ('0x6f56185b', 110, '9488cda6273ad1e0', 1),
    '0x6f561860': ('0x6f56193f', 81, 'da901b58b6e17536', 1),
    '0x6f561960': ('0x6f561a93', 118, 'ecdf97b085b52199', 1),
    '0x6f561b30': ('0x6f561c15', 93, '77e96fe2baba3220', 1),
    '0x6f561d10': ('0x6f561e12', 101, '6ddbeb414b9cbdb0', 1),
    '0x6f561f10': ('0x6f561ffa', 93, '0d2f80c6c34f4f40', 1),
    '0x6f562000': ('0x6f562133', 118, '8cc1d77c4add58b3', 1),
    '0x6f562230': ('0x6f562455', 184, '84400d52e223bffe', 1),
    '0x6f562460': ('0x6f5624cb', 41, '15fa69345617a9ce', 1),
    '0x6f5624d0': ('0x6f5625f0', 96, '66f36ba9355b9bcd', 1),
    '0x6f5625f0': ('0x6f562710', 96, '8d06fd02589c9552', 1),
    '0x6f562710': ('0x6f56278e', 47, '5117c56d9066b776', 1),
    '0x6f562800': ('0x6f562878', 51, '5b101feab407c520', 1),
    '0x6f562cb0': ('0x6f562d4e', 63, '0debb12a8c78c225', 1),
    '0x6f564900': ('0x6f564a0f', 90, 'd659d21f87726318', 1),
    '0x6f564a40': ('0x6f564b3d', 110, '3bd7051e0827fef4', 1),
    '0x6f564b80': ('0x6f564c8a', 114, 'ac9c2ee5a4197cb4', 1),
    '0x6f564d90': ('0x6f564df1', 39, '371a433e25393b58', 1),
    '0x6f564e00': ('0x6f564f8f', 136, '8ee38ee883f82730', 1),
    '0x6f564f90': ('0x6f564ffc', 44, 'c93d7e53f730e0f9', 1),
    '0x6f565340': ('0x6f5653d3', 61, 'c97ae7d6b1e18938', 1),
    '0x6f5656e0': ('0x6f56570b', 16, '6b39de0a64259f12', 1),
    '0x6f565710': ('0x6f56576c', 39, 'cda1bce9366efc8d', 1),
    '0x6f565810': ('0x6f56585c', 29, '71daca5676ac76b4', 1),
    '0x6f568130': ('0x6f5682de', 153, '6afb74db3ef3f76f', 1),
    '0x6f56a910': ('0x6f56aac9', 147, 'abf4afcfddb9ddbe', 1),
    '0x6f56aad0': ('0x6f56abc8', 92, '72a277841766446e', 1),
    '0x6f56b300': ('0x6f56b51d', 174, '2e3d3b594b24a2d1', 1),
    '0x6f56b690': ('0x6f56b7c3', 113, '70c67320b16b1936', 1),
    '0x6f56d4f0': ('0x6f56d85f', 302, '765a2bb7934a1904', 1),
    '0x6f56d860': ('0x6f56d8cf', 40, 'f9c057f15e0fcfbd', 1),
    '0x6f56d8d0': ('0x6f56d977', 68, '09d7e9290faf1d83', 1),
    '0x6f56db50': ('0x6f56ddf8', 233, 'a5ad2d3157d53f0a', 3),
    '0x6f56e050': ('0x6f56e0bd', 42, 'd9cf095d28fbcc70', 1),
    '0x6f56e0c0': ('0x6f56e103', 29, '32b35d4a403f94ec', 1),
    '0x6f56e500': ('0x6f56e75f', 213, 'ff7d7057c160eee1', 6),
    '0x6f56ec30': ('0x6f56ec79', 31, 'e10a79aca8789611', 1),
    '0x6f56ec80': ('0x6f56ef5d', 246, 'a4e91fc3e4fd6990', 3),
    '0x6f56ef60': ('0x6f56f205', 230, 'a44c355c2144e799', 3),
    '0x6f56f210': ('0x6f56f460', 195, '9147ca2ac28ebc20', 3),
    '0x6f56f570': ('0x6f56f6f0', 134, '88f674a5ecb79ca3', 2),
    '0x6f56f980': ('0x6f56fae4', 131, 'b65656b3060cbed7', 1),
    '0x6f56fcb0': ('0x6f56fd73', 44, '69dbed7677cec0d2', 1),
    '0x6f56feb0': ('0x6f57018d', 261, 'da40ecc03833e699', 1),
    '0x6f570190': ('0x6f570337', 159, '6f053cfaec5741a1', 2),
    '0x6f570780': ('0x6f5707c5', 25, '9be76e2dddb62cc2', 1),
    '0x6f5708f0': ('0x6f57095c', 41, 'bc48ebe43265073d', 1),
    '0x6f570f20': ('0x6f5710c9', 152, '308a8a3bdf5ef0a6', 3),
    '0x6f571a60': ('0x6f571ad2', 44, '578623fceda1f8ef', 1),
    '0x6f573780': ('0x6f5737fe', 50, '523e6311674c114b', 1),
    '0x6f57aa50': ('0x6f57ab37', 87, 'a0511ea61617efe6', 1),
    '0x6f57dac0': ('0x6f57ded8', 327, '8437f8759f1cae3f', 1),
    '0x6f57f010': ('0x6f57f06c', 38, 'b0c908cca425250f', 1),
    '0x6f57f070': ('0x6f57f0cf', 39, 'e2c0edcb79bc56df', 1),
    '0x6f5800a0': ('0x6f5800e2', 25, 'fc9614e584d9e6a6', 1),
    '0x6f580260': ('0x6f5802f2', 53, 'bf2ebd23e28c7e6d', 1),
    '0x6f5813e0': ('0x6f581532', 129, '3592241c2d176ece', 1),
    '0x6f581540': ('0x6f581744', 178, '707766fc66fadb1e', 2),
    '0x6f582330': ('0x6f582602', 255, 'f3988c3be9458469', 2),
    '0x6f5830c0': ('0x6f58316e', 67, 'bf5c8d512f63ee40', 1),
    '0x6f583230': ('0x6f583418', 195, 'b4bd2f3f1def61df', 3),
    '0x6f585c90': ('0x6f585da5', 101, '29c6a49c2f51d38b', 1),
    '0x6f585f20': ('0x6f5860b5', 126, '0c40e80380f685d2', 1),
    '0x6f586210': ('0x6f586324', 100, '514335ec70afc3a4', 1),
    '0x6f5871d0': ('0x6f587304', 115, 'a4d7caa2f52ebb52', 1),
    '0x6f587350': ('0x6f5873bb', 45, '2c2da922ee650fd1', 1),
    '0x6f5874e0': ('0x6f587702', 187, '7cad6cd194573850', 1),
    '0x6f587750': ('0x6f5878fb', 154, '3ceb6fa5b273f601', 2),
    '0x6f588800': ('0x6f5889e9', 166, '4438f44da95e43ed', 2),
    '0x6f58b840': ('0x6f58ba2b', 180, 'fd49b222fea56b30', 1),
    '0x6f58ce60': ('0x6f58ce9d', 21, 'df698d26eb5daf40', 1),
    '0x6f58cea0': ('0x6f58cedd', 21, '644ce15883330cf7', 1),
    '0x6f58cee0': ('0x6f58cf17', 21, 'f976ca8213c3ce9a', 1),
    '0x6f58cf20': ('0x6f58cf57', 21, 'b28a9f5bf290dfe1', 1),
    '0x6f58cf60': ('0x6f58cf9d', 21, '6c8649584f18119d', 1),
    '0x6f590130': ('0x6f590177', 30, '2b9eaf4a08aa7336', 1),
    '0x6f590180': ('0x6f5901c7', 30, '8a14ae8b353ad252', 1),
    '0x6f5901d0': ('0x6f59021c', 32, '00e7f591a731636d', 1),
    '0x6f590a80': ('0x6f590c58', 152, 'af3026487ee85026', 1),
    '0x6f590c60': ('0x6f590e38', 152, 'bfbcf58cdf2f7160', 1),
    '0x6f591970': ('0x6f591a10', 57, '6372dee14e58bb52', 1),
    '0x6f591c50': ('0x6f591d6d', 97, 'b48e4029b497f393', 1),
    '0x6f591d70': ('0x6f591e8d', 97, 'ad88c3fbc8cc5452', 1),
    '0x6f591e90': ('0x6f591f85', 89, '89fdcb010c8ef349', 1),
    '0x6f591f90': ('0x6f5920a2', 98, 'e83a2f667f101c87', 1),
    '0x6f592300': ('0x6f59240c', 99, '47c774c2d8e6caeb', 1),
    '0x6f592410': ('0x6f5924f2', 93, 'b23c4b27edf49cf0', 1),
    '0x6f5a8b10': ('0x6f5a8c23', 101, '64ad3e73a6e9fa65', 1),
    '0x6f5a8c30': ('0x6f5a8d16', 89, '3a966f6ab31dc546', 2),
    '0x6f5a8d70': ('0x6f5a8e7c', 94, 'affbdbf25fcad2e7', 1),
    '0x6f5a8e80': ('0x6f5a8f91', 101, '6841695d8705f6b2', 1),
    '0x6f5a9490': ('0x6f5a9586', 83, '036b5bc7251d675d', 1),
    '0x6f5a9590': ('0x6f5a97a4', 179, 'f551b5ea4e690485', 1),
    '0x6f5a97b0': ('0x6f5a9822', 49, 'efb754d9f1d2849f', 1),
    '0x6f5a9830': ('0x6f5a989c', 47, '53c9e4a11e6a4a79', 1),
    '0x6f5a98a0': ('0x6f5a995b', 76, 'a0fabb68a85102e2', 2),
    '0x6f5a9960': ('0x6f5a99d2', 49, 'abad8a5b7da58db7', 1),
    '0x6f5a99e0': ('0x6f5a9a58', 51, 'f40393822a6a4796', 1),
    '0x6f5a9a60': ('0x6f5a9ad7', 50, '033ae7267a815315', 1),
    '0x6f5a9ae0': ('0x6f5a9b7c', 63, '8f7fa7b2fbf5c537', 1),
    '0x6f5a9bb0': ('0x6f5a9c1f', 48, 'a71ea00bcfe62fc9', 1),
    '0x6f5a9c20': ('0x6f5a9caa', 57, 'ee4836ec4421422c', 1),
    '0x6f5a9cb0': ('0x6f5a9cf5', 29, 'd3b8673565952d4b', 1),
    '0x6f5a9d00': ('0x6f5a9d7e', 53, 'c34ee938b961ffe6', 1),
    '0x6f5aa080': ('0x6f5aa138', 74, '6b82509751dbe873', 2),
    '0x6f5ac320': ('0x6f5ac48e', 130, 'b69492a7f7f553d8', 1),
    '0x6f5ac880': ('0x6f5ac8f4', 47, '0f68105a6a741fb0', 1),
    '0x6f5acd10': ('0x6f5acd8d', 51, 'dbbabd063dd0fbfa', 1),
    '0x6f5acd90': ('0x6f5ace0e', 52, '5c438df7adfadefb', 1),
    '0x6f5b2a50': ('0x6f5b2cc8', 216, '846e222f55f03236', 1),
    '0x6f5b3d40': ('0x6f5b3e03', 73, '0d20fd30c64d582a', 1),
    '0x6f5b3e70': ('0x6f5b3ef2', 50, 'f4043d3b72b60e3b', 1),
    '0x6f5b6d00': ('0x6f5b6d78', 43, '39239d36f0397d83', 1),
    '0x6f5b71c0': ('0x6f5b74a9', 253, 'eb86d0f7c7e12556', 3),
    '0x6f5b7e00': ('0x6f5b86c2', 692, 'dd89d573eb9e6d56', 3),
    '0x6f5b8950': ('0x6f5b8a24', 79, '84fc7a5f5e302522', 3),
    '0x6f5b94b0': ('0x6f5b95d6', 106, '9ef287cad11d0719', 1),
    '0x6f5ba590': ('0x6f5ba66b', 84, 'c3bd5ddbd13fbce3', 1),
    '0x6f5ba920': ('0x6f5bada2', 370, 'ee870de1f80160c6', 3),
    '0x6f5baff0': ('0x6f5bb137', 113, '564b1a674f8c149e', 1),
    '0x6f5bb2b0': ('0x6f5bb4e1', 193, 'c60d25f7cf6d914c', 2),
    '0x6f5bc3b0': ('0x6f5bc40a', 35, '0a59eafcc045a2a0', 1),
    '0x6f5c8710': ('0x6f5c880c', 101, '8e40b1a7f628e505', 1),
    '0x6f5c8810': ('0x6f5c8963', 128, 'fb12a7a351fcbc35', 1),
    '0x6f5c8a80': ('0x6f5c8b2a', 61, 'd39b9f150d2dbe5a', 1),
    '0x6f5c8b30': ('0x6f5c8ce6', 154, 'd113aa96561d3035', 1),
    '0x6f5ca500': ('0x6f5ca566', 42, '0e6e373d8d6d15e7', 1),
    '0x6f5cc0a0': ('0x6f5cc1a1', 98, '221b997d42e26132', 1),
    '0x6f5cc1b0': ('0x6f5cc303', 119, '71a2e50b2b324443', 1),
    '0x6f5cc310': ('0x6f5cc3f7', 86, 'a3319b66257ac593', 1),
    '0x6f5d1a70': ('0x6f5d1ad7', 43, 'c0e1c4cbbd9bdaa4', 1),
    '0x6f5d2b50': ('0x6f5d2c0b', 75, '0770cad170768ad6', 2),
    '0x6f5d3400': ('0x6f5d3577', 130, 'eeddca87b6ac733c', 1),
    '0x6f5d4f20': ('0x6f5d4f7d', 37, '88a41140433561d7', 1),
    '0x6f5d4f80': ('0x6f5d4fdf', 38, '5218bcd318d1fd98', 1),
    '0x6f5d5960': ('0x6f5d598c', 18, '35aa7aa2181ecce4', 1),
    '0x6f5d6d50': ('0x6f5d6d8d', 21, '8a5d531f02aec41b', 1),
    '0x6f5d6d90': ('0x6f5d6dcd', 21, 'f6de49ecfa9951ff', 1),
    '0x6f5da470': ('0x6f5da4b2', 26, '55ea07623e95cf7c', 1),
    '0x6f5daf10': ('0x6f5db1b2', 232, '6fd29e92835d559e', 2),
    '0x6f5db630': ('0x6f5db67d', 32, '1f32efffcc1cc801', 1),
    '0x6f5dc610': ('0x6f5dc633', 15, '1c87326034cc0ee5', 1),
    '0x6f5dd610': ('0x6f5dd8f7', 234, '787b3df5e6ac98cf', 2),
    '0x6f5dd920': ('0x6f5dd9f0', 81, '111063353d8209da', 2),
    '0x6f5dd9f0': ('0x6f5dda68', 44, 'cfe3f8e5fe666039', 1),
    '0x6f5dda70': ('0x6f5ddd3c', 245, '282ccbf42c2c8cec', 1),
    '0x6f5ddda0': ('0x6f5ddefa', 134, 'a8e7c2ea3cfd7ac2', 2),
    '0x6f5ddf00': ('0x6f5ddfbf', 75, '63f59229a70be30d', 1),
    '0x6f5ddfc0': ('0x6f5de019', 35, 'b0082c36d2b31f68', 1),
    '0x6f5de3b0': ('0x6f5de66d', 224, 'c403e0f7e807c12e', 1),
    '0x6f5dea00': ('0x6f5deb57', 110, '7a58e0b9aa1c81ca', 1),
    '0x6f5def20': ('0x6f5df03e', 100, '8ed09c16246ed8ba', 1),
    '0x6f5df1e0': ('0x6f5df3f8', 177, 'b066281836fad100', 2),
    '0x6f5df660': ('0x6f5df6f9', 55, '2205d4287da030ef', 1),
    '0x6f5dfb50': ('0x6f5e02e8', 604, 'b86b1837b94d7e78', 1),
    '0x6f5e0cc0': ('0x6f5e0e63', 132, '44a77fc97f0d5e33', 1),
    '0x6f5e1440': ('0x6f5e14f3', 65, '73ccea14b118b718', 1),
    '0x6f5e1760': ('0x6f5e18f6', 152, '7643ebfa2514ec21', 2),
    '0x6f5e1b20': ('0x6f5e1d57', 202, 'b40ed8a34ff5d4b3', 5),
    '0x6f5e1d70': ('0x6f5e2024', 242, '58e0b1186889407d', 1),
    '0x6f5e2030': ('0x6f5e2183', 107, '201409a4b843f2d6', 1),
    '0x6f5e28e0': ('0x6f5e2959', 50, '5c28a58b4a6298fe', 1),
    '0x6f5e2960': ('0x6f5e2b83', 187, '40f12b8484292f17', 2),
    '0x6f5e2c20': ('0x6f5e2d31', 81, '29c1a8a5e2f18672', 1),
    '0x6f5e2d40': ('0x6f5e2e0d', 74, '36176d73e6ab706c', 1),
    '0x6f5e4330': ('0x6f5e445a', 92, '8c68dfbd10656f8b', 1),
    '0x6f5e4720': ('0x6f5e48fc', 155, '24ec144a8ac65e7b', 4),
    '0x6f5e63e0': ('0x6f5e6648', 218, '350ced872d8f9d1b', 4),
    '0x6f5e6a10': ('0x6f5e6b51', 103, '732f67c0b5256813', 1),
    '0x6f5e6ff0': ('0x6f5e709f', 71, '7f1eff604d54cdc2', 1),
    '0x6f5e70a0': ('0x6f5e7106', 43, '41a87c24533a3d87', 1),
    '0x6f5e7530': ('0x6f5e7667', 100, 'b926eb1bbd57e9f6', 1),
    '0x6f5e7670': ('0x6f5e78d7', 195, 'be467ae9d2094bd9', 3),
    '0x6f5e7980': ('0x6f5e7a5f', 87, '14714f9a771948ec', 1),
    '0x6f5e7aa0': ('0x6f5e7bd8', 123, '5bf2ee2b49a39695', 1),
    '0x6f5e8700': ('0x6f5e8939', 196, '2ab7af0a0282b045', 1),
    '0x6f5ea240': ('0x6f5ea3e4', 135, '11ab8df20880503c', 3),
    '0x6f5ea490': ('0x6f5ea81f', 266, 'fbbdcaf5ea5dfc9b', 1),
    '0x6f5eb170': ('0x6f5eb30d', 162, 'cf0620d223cd9691', 1),
    '0x6f5eb310': ('0x6f5eb383', 47, '6d05e406a151ed78', 1),
    '0x6f5eb390': ('0x6f5eb513', 134, '6138e6e939844c23', 1),
    '0x6f5ebee0': ('0x6f5ec019', 128, 'cd09522b109b4074', 1),
    '0x6f5ec690': ('0x6f5ec7c7', 113, 'dbf1a6a9d84d8e0f', 1),
    '0x6f5ec890': ('0x6f5ec998', 88, 'f7c00b97d5635732', 1),
    '0x6f5ec9a0': ('0x6f5ecb87', 160, '57d28b92de4d917e', 1),
    '0x6f5ed4f0': ('0x6f5ed600', 91, '605c8b70a514ed8e', 1),
    '0x6f5edcb0': ('0x6f5ede81', 158, '564f8c86021b9cf1', 1),
    '0x6f5ee000': ('0x6f5ee140', 104, '3320dc624d087c7a', 1),
    '0x6f5ee300': ('0x6f5ee419', 108, 'c49a4a2706bf6b87', 3),
    '0x6f5ee750': ('0x6f5ee803', 67, 'f961c2b9eba76065', 1),
    '0x6f5eeb40': ('0x6f5eec63', 99, '11dc24be8e996fc1', 1),
    '0x6f5ef460': ('0x6f5ef58a', 102, '8b2b447d4281376b', 1),
    '0x6f5efb30': ('0x6f5efc98', 124, '09aa8280bdedd81e', 1),
    '0x6f5efdb0': ('0x6f5eff13', 120, '12ec201179d20d18', 1),
    '0x6f5f07e0': ('0x6f5f094a', 122, 'cdb71613fc6f7804', 1),
    '0x6f5f0ac0': ('0x6f5f0bf0', 104, 'ffc980b0e48595e1', 1),
    '0x6f5f0ce0': ('0x6f5f0e91', 146, '8a7537c5d0734ab7', 1),
    '0x6f5f1100': ('0x6f5f12bb', 154, '3e6423ec2f73ec93', 3),
    '0x6f5f1400': ('0x6f5f14d9', 87, '196f9ef6f8bdce09', 1),
    '0x6f5f17a0': ('0x6f5f19b5', 180, 'f1626df945391478', 1),
    '0x6f5f1c40': ('0x6f5f1e11', 158, '1056558ac398ba2b', 1),
    '0x6f5f25e0': ('0x6f5f2693', 67, '9ce83bfc80e2c394', 1),
    '0x6f5f2dd0': ('0x6f5f2eb9', 90, 'dfb986333f25971e', 2),
    '0x6f5f3110': ('0x6f5f3293', 134, '6424155c2ef066d9', 1),
    '0x6f5f3550': ('0x6f5f367e', 118, '12461f9bf5eef198', 1),
    '0x6f603e50': ('0x6f603ef0', 56, 'b761da543afbca2f', 1),
    '0x6f604ae0': ('0x6f604c55', 129, 'a209fcb6cc7a66c8', 2),
    '0x6f604c60': ('0x6f604d3b', 84, '409eb6694f9aa2ee', 1),
    '0x6f604d40': ('0x6f604ed6', 147, '6b28d2a71f7e340e', 1),
    '0x6f604ee0': ('0x6f605076', 147, 'a36a0e1a70fc761e', 1),
    '0x6f605080': ('0x6f605216', 147, '2afb293f03f11c81', 1),
    '0x6f605220': ('0x6f6053b6', 147, '147e759ca3bf2857', 1),
    '0x6f6053c0': ('0x6f60547f', 79, 'cfa52b56ff82934f', 2),
    '0x6f6057b0': ('0x6f605991', 183, '96ffd0aadf8ca70f', 1),
    '0x6f605a40': ('0x6f605c24', 184, '6285fcdb64cf9553', 1),
    '0x6f605c30': ('0x6f605c6f', 28, 'e4e7a905fe20a682', 1),
    '0x6f605c70': ('0x6f605cee', 53, 'e63f8ed77d5af6ba', 1),
    '0x6f605cf0': ('0x6f605d80', 59, '8bd055256d61d5fb', 1),
    '0x6f605d80': ('0x6f605df7', 50, 'ff967a34e4bc1415', 1),
    '0x6f605e00': ('0x6f605fa9', 146, '42b82607ca434343', 1),
    '0x6f605fb0': ('0x6f606181', 160, '526e0142152ab9f1', 1),
    '0x6f606190': ('0x6f6061f1', 39, '72ee4d1b2b82482b', 1),
    '0x6f608b10': ('0x6f608b9a', 54, '15c742092d73d618', 1),
    '0x6f608ba0': ('0x6f608c7b', 84, 'db120cb0d83a9bfd', 1),
    '0x6f608cf0': ('0x6f608d5b', 42, '5ebcff3bdb10ee41', 2),
    '0x6f608fb0': ('0x6f60900e', 35, '58e00cc568c5914b', 1),
    '0x6f60b3d0': ('0x6f60b418', 33, 'c7c3d67fbfab03d0', 1),
    '0x6f60b440': ('0x6f60b4f7', 75, '0833302ff10d9412', 3),
    '0x6f60d860': ('0x6f60db16', 247, 'be4ebb53aef9fe9b', 3),
    '0x6f60e360': ('0x6f60e532', 155, '38c774493fe2deaf', 1),
    '0x6f60e540': ('0x6f60e746', 173, '3d9d461da2dbcee2', 1),
    '0x6f60e860': ('0x6f60e9bb', 114, '8f557d3f7cb2f504', 1),
    '0x6f60e9c0': ('0x6f60eb2c', 118, '62f033e55c1f46f6', 1),
    '0x6f610590': ('0x6f6106cf', 106, 'b28a0b934249544a', 1),
    '0x6f6106d0': ('0x6f61080f', 106, '769ff3449e2d3c94', 1),
    '0x6f610810': ('0x6f61087d', 42, '16b632e72cb7c6c1', 1),
    '0x6f6108c0': ('0x6f610a0f', 119, '184a73b87e449ca9', 2),
    '0x6f611010': ('0x6f6110ec', 78, '26a50e7490128149', 1),
    '0x6f6111c0': ('0x6f6112e1', 98, 'b53a7517db157852', 1),
    '0x6f611920': ('0x6f6119fe', 90, '7d00f80c86a68988', 1),
    '0x6f611b50': ('0x6f611c27', 87, 'e116a5061d90e705', 1),
    '0x6f611c30': ('0x6f611d02', 86, '88ef53f6624782b3', 1),
    '0x6f611ff0': ('0x6f612329', 257, '6e7d4d4d72e67780', 1),
    '0x6f612610': ('0x6f612887', 222, 'fd1f33f93192c4d5', 1),
    '0x6f612890': ('0x6f6129df', 124, '12d53ee8dda10f13', 1),
    '0x6f6129e0': ('0x6f612a13', 19, 'e9b4fdc5113128a2', 1),
    '0x6f612a20': ('0x6f612aff', 91, '0d466b3ced98aded', 1),
    '0x6f613630': ('0x6f613669', 21, 'ea6fdb91caf130c1', 1),
    '0x6f613940': ('0x6f6139ed', 70, '0d0a91d826b15e5e', 1),
    '0x6f6139f0': ('0x6f613a54', 41, 'c06aa76476a333e9', 1),
    '0x6f613e20': ('0x6f613eef', 75, '1b14bc6a148feee0', 1),
    '0x6f614030': ('0x6f61415d', 109, '3d2afd60a376f0de', 2),
    '0x6f620870': ('0x6f620a20', 149, '87ac1e55b4cf2ec6', 1),
    '0x6f620a20': ('0x6f620af8', 73, 'ba9c784ecda294f8', 1),
    '0x6f620b50': ('0x6f620b9c', 36, '31c4efd24a576d76', 1),
    '0x6f621330': ('0x6f6213c9', 59, '8e4223e6e30ccd3f', 1),
    '0x6f624090': ('0x6f6246eb', 535, '7533b884ab9fc9e8', 8),
    '0x6f6264c0': ('0x6f626532', 48, 'ade453d0d8871e57', 1),
    '0x6f626920': ('0x6f6269af', 53, '96c0e9ded8ae7073', 1),
    '0x6f626a30': ('0x6f626a6c', 24, 'b88b4ebc6a48cf29', 1),
    '0x6f626a70': ('0x6f626aab', 24, '536052a9eb408cf3', 1),
    '0x6f628250': ('0x6f62839c', 109, 'd3c42ef1282a2cf6', 1),
    '0x6f629ba0': ('0x6f629d39', 139, '59d293456961eb54', 1),
    '0x6f62a100': ('0x6f62a144', 26, '059e7da610f52706', 1),
    '0x6f62a150': ('0x6f62a182', 21, '8e3007af407ac190', 1),
    '0x6f62d390': ('0x6f62d49e', 89, '0a092fff2034e9d7', 1),
    '0x6f62db50': ('0x6f62dc3a', 90, '5630d4d533c844f8', 1),
    '0x6f62e730': ('0x6f62e82d', 99, '5292d75e796071f2', 3),
    '0x6f62e960': ('0x6f62eee4', 474, '049c94c88f03839b', 6),
    '0x6f62efb0': ('0x6f62f1d6', 187, 'a02fbdd0d0653433', 2),
    '0x6f62f1e0': ('0x6f62f34e', 133, '42ca31196620d1fa', 1),
    '0x6f6387f0': ('0x6f638bd1', 276, 'a370438d147701f8', 1),
    '0x6f6394e0': ('0x6f639929', 309, '465a77bc95c4fdae', 1),
    '0x6f63ada0': ('0x6f63adec', 32, '09586bd6e742e310', 1),
    '0x6f63d860': ('0x6f63d8e7', 53, '1ac1bda9f73ce181', 1),
    '0x6f64c1a0': ('0x6f64c1d1', 21, 'e195d46294d0491e', 1),
    '0x6f64c1e0': ('0x6f64c418', 167, '80a6112ce708261e', 1),
    '0x6f64c990': ('0x6f64ca42', 70, '5ae9db62bbf24042', 1),
    '0x6f651540': ('0x6f6515ed', 69, 'd338142edfa79bd1', 2),
    '0x6f6529e0': ('0x6f652a35', 35, '8926b83f1309f48d', 2),
    '0x6f653220': ('0x6f654344', 1247, '43931bafdd367e9a', 8),
    '0x6f667100': ('0x6f66717e', 49, '396e2daefbc2cc62', 1),
    '0x6f667180': ('0x6f66726f', 84, '2b5755724f94a197', 1),
    '0x6f667ae0': ('0x6f667b1e', 24, 'a79dee697ce1180b', 1),
    '0x6f668f00': ('0x6f668f22', 16, '2cbb010da28d9a91', 1),
    '0x6f668f40': ('0x6f668f9a', 36, 'fb9fdecf0889f8c2', 1),
    '0x6f669d60': ('0x6f669df4', 59, '99372f0c9aaa7f93', 1),
    '0x6f66b120': ('0x6f66b19a', 48, '70c9046da15715d4', 1),
    '0x6f66c930': ('0x6f66db18', 1341, 'c88c319f1754ac52', 4),
    '0x6f66eb80': ('0x6f66ebda', 38, '363ea875d884c1f7', 2),
    '0x6f66ed10': ('0x6f66eda6', 50, 'ce0e0ea79ccb83d7', 1),
    '0x6f66ee80': ('0x6f66eec0', 27, '4a43421b9f0658b0', 1),
    '0x6f6718a0': ('0x6f6718d2', 23, '1bee11fbb609f531', 1),
    '0x6f672c70': ('0x6f672d51', 79, '479e8b1450605d07', 1),
    '0x6f673110': ('0x6f6731f1', 79, 'c627639bb601070a', 1),
    '0x6f6781a0': ('0x6f678217', 47, '55648fcd5564aa24', 1),
    '0x6f678230': ('0x6f678287', 32, '524be16c0b1c77af', 1),
    '0x6f67a1e0': ('0x6f67a2d5', 80, '795f382e43bb9edb', 1),
    '0x6f67a2e0': ('0x6f67a71f', 339, '4c4c308a65ba0efd', 4),
    '0x6f67a920': ('0x6f67ab54', 185, '54ed6babebf79801', 1),
    '0x6f67b5b0': ('0x6f67bac2', 417, '4334cedcd91dc6b0', 1),
    '0x6f67bc50': ('0x6f67bc81', 21, 'a53878cbed671980', 1),
    '0x6f67c4d0': ('0x6f67c648', 129, '96566bd5134a2f8e', 1),
    '0x6f67f730': ('0x6f67f785', 32, '8cb0182fa1156f29', 1),
    '0x6f680e70': ('0x6f680f07', 59, '2c967eab84780353', 1),
    '0x6f68abb0': ('0x6f68aca2', 95, 'ed321145d3df9e04', 1),
    '0x6f6986a0': ('0x6f698723', 50, '91484bec0c9e81e6', 1),
    '0x6f698aa0': ('0x6f698b7e', 83, 'c7cd8673c8ce12f7', 1),
    '0x6f698bf0': ('0x6f698c51', 39, '3d0cc5f56035f854', 1),
    '0x6f698c60': ('0x6f698ce5', 53, '045bf45a49213ba5', 1),
    '0x6f698cf0': ('0x6f698d7a', 53, '9f7c83fa23c07d0a', 1),
    '0x6f698dd0': ('0x6f698e36', 42, '3a415d9e4b8705c4', 1),
    '0x6f698f90': ('0x6f698ff6', 42, '9b9f77c3a5274259', 1),
    '0x6f6990b0': ('0x6f69910e', 40, 'd8e31e2527798ea9', 1),
    '0x6f699110': ('0x6f699173', 41, '2523a9646148cc7d', 1),
    '0x6f6991d0': ('0x6f6992b5', 77, 'b0a83d427b512e17', 1),
    '0x6f6992c0': ('0x6f69931e', 40, 'e12ee1bce2e3fa99', 1),
    '0x6f699320': ('0x6f699383', 41, '36c8572cd9a197fd', 1),
    '0x6f6b0c60': ('0x6f6b0d38', 79, 'cad5fd0073ef98ce', 1),
    '0x6f6bbcc0': ('0x6f6bbe4a', 142, 'daf533bdcf608696', 2),
    '0x6f6bc3b0': ('0x6f6bc536', 140, '626845bff7fef89f', 2),
    '0x6f88e130': ('0x6f88e22a', 87, '25ae520667422870', 1),
    '0x6f88ea80': ('0x6f88eaa9', 20, 'e880550f12b2e831', 1),
    '0x6f88fdd0': ('0x6f88fe45', 48, '228a92e30b4ec22a', 1),
    '0x6f890110': ('0x6f8905b1', 358, 'ae01194451dd8f55', 3),
    '0x6f8981d0': ('0x6f898445', 205, '08b8a71554a59a8f', 2),
    '0x6f898560': ('0x6f898816', 213, 'daae69048c19ecfe', 2),
    '0x6f898820': ('0x6f898baa', 298, 'fad068824590a610', 2),
    '0x6f898ce0': ('0x6f898f7d', 215, '76b4315134124bf2', 2),
    '0x6f899ab0': ('0x6f899beb', 113, '0ff76eab2643f9b3', 1),
    '0x6f899c20': ('0x6f899d9c', 133, '3316c3e9148b3ecd', 1),
    '0x6f89b3f0': ('0x6f89b4be', 87, 'fc582ff2188be2e8', 2),
    '0x6f89b700': ('0x6f89b75e', 39, 'e5b942cd4328a0c7', 1),
    '0x6f89b980': ('0x6f89ba1d', 62, 'e497db596f375d24', 2),
    '0x6f89ba40': ('0x6f89bbb4', 135, '99d278f20f1be3ee', 2),
    '0x6f89bd40': ('0x6f89bed9', 146, '25e7e66fc11436b0', 2),
    '0x6f89c310': ('0x6f89c5f8', 260, '6ee78b7dbdb4e081', 2),
    '0x6f89d930': ('0x6f89db0c', 183, '158c08547bebd912', 4),
    '0x6f89ec60': ('0x6f89edd6', 130, 'a83e62a994da1462', 1),
    '0x6f89fef0': ('0x6f8a012d', 201, '4a0eb6c9c17be964', 2),
    '0x6f8a0430': ('0x6f8a06b9', 227, '6f7401661575af97', 2),
    '0x6f8a06c0': ('0x6f8a08e7', 205, 'f9bba8bb290addf3', 1),
    '0x6f8a10b0': ('0x6f8a1257', 152, '9fd83c1d9ce418cb', 2),
    '0x6f8a1260': ('0x6f8a12dd', 51, '32fdd598bcfd324c', 1),
    '0x6f8a1690': ('0x6f8a1741', 66, 'cd74f5d5d62348fb', 3),
    '0x6f8a1ad0': ('0x6f8a1cad', 158, 'c9de72afe791a595', 1),
    '0x6f8a2070': ('0x6f8a2286', 202, '34a78eaafd7e204e', 1),
    '0x6f8a2290': ('0x6f8a252b', 225, '034a7e56fae631aa', 5),
    '0x6f8a26d0': ('0x6f8a27d4', 104, '93a3f91705bb4694', 1),
    '0x6f8a2880': ('0x6f8a2998', 103, '2a8c51b4bb20e3a9', 2),
    '0x6f8a65c0': ('0x6f8a70f3', 805, 'eff2e2f67b5767d3', 1),
    '0x6f8a7280': ('0x6f8a74fe', 201, '9691289926a06e21', 1),
    '0x6f8a9b30': ('0x6f8a9e57', 254, '863f249d5d42f959', 1),
    '0x6f8aa0a0': ('0x6f8aa13e', 57, 'f8bf4d225b6c8d2e', 1),
    '0x6f8aa730': ('0x6f8aa980', 203, '4f21046da30a1d90', 1),
    '0x6f8abbd0': ('0x6f8abd49', 136, '4bd918d39f62a1d9', 1),
    '0x6f8ac260': ('0x6f8ac2b6', 31, '848787a23c95b019', 1),
    '0x6f8ace50': ('0x6f8ad366', 417, '0b1b6c83bcf99101', 2),
    '0x6f8ad600': ('0x6f8ad6de', 71, 'cfe1c20b3fcfbdd9', 1),
}
HOSTCLS = {'0x6f1d9fd0': 'doc', '0x6f1da610': 'doc', '0x6f1dd900': 'doc', '0x6f1df1b0': 'doc', '0x6f1e5ef0': 'doc', '0x6f1e63f0': 'doc', '0x6f1e64c0': 'doc', '0x6f1e6530': 'doc', '0x6f1e7340': 'doc', '0x6f1f2d40': 'doc', '0x6f1f2fc0': 'doc', '0x6f1f5d30': 'doc', '0x6f1f7140': 'doc', '0x6f1f7b00': 'sum', '0x6f1fa510': 'doc', '0x6f1fa850': 'sum', '0x6f1fa8a0': 'doc', '0x6f1fa9c0': 'sum', '0x6f1faa00': 'doc', '0x6f1fae40': 'sum', '0x6f1faea0': 'sum', '0x6f1faf10': 'doc', '0x6f1fafa0': 'doc', '0x6f1fb0b0': 'doc', '0x6f1fb590': 'doc', '0x6f1fb750': 'doc', '0x6f1fb790': 'sum', '0x6f1fb7e0': 'sum', '0x6f1fb830': 'doc', '0x6f1fb870': 'doc', '0x6f350900': 'doc', '0x6f376170': 'doc', '0x6f391bc0': 'sum', '0x6f39a0e0': 'doc', '0x6f3a1aa0': 'doc', '0x6f3a77b0': 'doc', '0x6f3a9d20': 'doc', '0x6f3aa260': 'doc', '0x6f3aa410': 'sum', '0x6f3aa840': 'sum', '0x6f3ab180': 'doc', '0x6f3abb40': 'doc', '0x6f3ad030': 'doc', '0x6f3aeeb0': 'doc', '0x6f3b37f0': 'doc', '0x6f3b3fa0': 'sum', '0x6f3b56c0': 'doc', '0x6f3b8eb0': 'sum', '0x6f3b9520': 'doc', '0x6f3bcdd0': 'doc', '0x6f3bd260': 'doc', '0x6f3d7c80': 'dump/raw', '0x6f3d9270': 'doc', '0x6f3d99a0': 'sum', '0x6f3da3c0': 'doc', '0x6f3da540': 'dump/raw', '0x6f3dac10': 'doc', '0x6f3dd180': 'doc', '0x6f3dd320': 'dump/raw', '0x6f3dd570': 'doc', '0x6f3df040': 'doc', '0x6f3df1c0': 'doc', '0x6f3df340': 'sum', '0x6f3df5d0': 'doc', '0x6f3dfda0': 'doc', '0x6f3e0360': 'zero', '0x6f3e0820': 'doc', '0x6f3e0db0': 'zero', '0x6f3e1080': 'doc', '0x6f3e1690': 'doc', '0x6f3e19b0': 'zero', '0x6f3e1a20': 'zero', '0x6f3e1d10': 'sum', '0x6f3e4a20': 'doc', '0x6f3e4c50': 'doc', '0x6f3e7df0': 'dump/raw', '0x6f3ea020': 'dump/raw', '0x6f3ea0a0': 'zero', '0x6f3ea0c0': 'sum', '0x6f3ea640': 'dump/raw', '0x6f3eb760': 'sum', '0x6f3ebb90': 'dump/raw', '0x6f3ebef0': 'doc', '0x6f3ee470': 'dump/raw', '0x6f3ee4e0': 'zero', '0x6f3ee6f0': 'dump/raw', '0x6f3eea30': 'sum', '0x6f3ef680': 'dump/raw', '0x6f3f0360': 'doc', '0x6f3f67c0': 'zero', '0x6f3f6840': 'doc', '0x6f3f9170': 'sum', '0x6f3f9260': 'sum', '0x6f3fefa0': 'dump/raw', '0x6f404cd0': 'sum', '0x6f405270': 'dump/raw', '0x6f405ed0': 'doc', '0x6f407000': 'zero', '0x6f407f90': 'doc', '0x6f408d70': 'doc', '0x6f40bc30': 'sum', '0x6f40c360': 'dump/raw', '0x6f40c3e0': 'dump/raw', '0x6f412b00': 'dump/raw', '0x6f412bb0': 'dump/raw', '0x6f412f90': 'sum', '0x6f4136b0': 'zero', '0x6f413760': 'sum', '0x6f413af0': 'dump/raw', '0x6f413c20': 'dump/raw', '0x6f413d30': 'sum', '0x6f414cb0': 'sum', '0x6f4156c0': 'sum', '0x6f4162d0': 'dump/raw', '0x6f416400': 'sum', '0x6f416860': 'dump/raw', '0x6f4174b0': 'sum', '0x6f417610': 'dump/raw', '0x6f4187d0': 'dump/raw', '0x6f4190a0': 'sum', '0x6f4196d0': 'doc', '0x6f41a3a0': 'doc', '0x6f41aa50': 'doc', '0x6f41ab80': 'doc', '0x6f41cac0': 'doc', '0x6f41cbd0': 'doc', '0x6f41cfd0': 'dump/raw', '0x6f41d310': 'zero', '0x6f41da10': 'doc', '0x6f46daf0': 'dump/raw', '0x6f46e150': 'zero', '0x6f46e570': 'doc', '0x6f46e5a0': 'dump/raw', '0x6f46fbf0': 'doc', '0x6f46ffc0': 'doc', '0x6f470c80': 'zero', '0x6f471810': 'doc', '0x6f471940': 'doc', '0x6f471a90': 'doc', '0x6f471b10': 'doc', '0x6f471b90': 'doc', '0x6f47a160': 'doc', '0x6f47b8c0': 'sum', '0x6f47bc80': 'doc', '0x6f47ff50': 'doc', '0x6f49b330': 'dump/raw', '0x6f49b490': 'dump/raw', '0x6f49b610': 'dump/raw', '0x6f49b7a0': 'dump/raw', '0x6f49b930': 'sum', '0x6f49baf0': 'sum', '0x6f49bcb0': 'dump/raw', '0x6f49bd90': 'dump/raw', '0x6f49be70': 'dump/raw', '0x6f49bf50': 'dump/raw', '0x6f49c030': 'dump/raw', '0x6f49c4c0': 'dump/raw', '0x6f49c530': 'doc', '0x6f49c650': 'sum', '0x6f49c710': 'sum', '0x6f49c780': 'dump/raw', '0x6f49c890': 'dump/raw', '0x6f49c990': 'dump/raw', '0x6f49cab0': 'dump/raw', '0x6f49cb60': 'dump/raw', '0x6f49cc10': 'dump/raw', '0x6f49ceb0': 'sum', '0x6f49d9c0': 'dump/raw', '0x6f49f8c0': 'dump/raw', '0x6f49f960': 'dump/raw', '0x6f4a0440': 'doc', '0x6f4a07d0': 'zero', '0x6f4a13f0': 'dump/raw', '0x6f4a1570': 'zero', '0x6f4a1660': 'zero', '0x6f4a1c30': 'zero', '0x6f4a1e80': 'dump/raw', '0x6f4aaba0': 'sum', '0x6f4aacf0': 'zero', '0x6f4aad80': 'dump/raw', '0x6f4ab0b0': 'doc', '0x6f4abb00': 'dump/raw', '0x6f4abcc0': 'dump/raw', '0x6f4ac5a0': 'dump/raw', '0x6f4ac8e0': 'dump/raw', '0x6f4aca40': 'sum', '0x6f4acf10': 'doc', '0x6f4adcf0': 'dump/raw', '0x6f4ae140': 'sum', '0x6f4ae2d0': 'doc', '0x6f4ae3f0': 'dump/raw', '0x6f4aeb80': 'zero', '0x6f4aebe0': 'doc', '0x6f4af1b0': 'doc', '0x6f4af930': 'doc', '0x6f4afce0': 'dump/raw', '0x6f4b0460': 'dump/raw', '0x6f4b9b30': 'zero', '0x6f4be810': 'sum', '0x6f4bf280': 'sum', '0x6f4c50b0': 'dump/raw', '0x6f4c6c00': 'zero', '0x6f4c6fa0': 'sum', '0x6f4c7090': 'doc', '0x6f4c73e0': 'dump/raw', '0x6f4c7430': 'dump/raw', '0x6f4c8ee0': 'dump/raw', '0x6f4c8f40': 'dump/raw', '0x6f4c8fa0': 'doc', '0x6f4cb810': 'zero', '0x6f4cb850': 'zero', '0x6f4cbbe0': 'zero', '0x6f4d02c0': 'dump/raw', '0x6f4d0c60': 'doc', '0x6f4d1fc0': 'doc', '0x6f4d2740': 'doc', '0x6f4e3170': 'sum', '0x6f4e3330': 'sum', '0x6f4e3500': 'dump/raw', '0x6f4e36d0': 'dump/raw', '0x6f4e3980': 'dump/raw', '0x6f4e3ac0': 'dump/raw', '0x6f4e40f0': 'dump/raw', '0x6f4e5140': 'dump/raw', '0x6f4e5280': 'zero', '0x6f4e6b20': 'dump/raw', '0x6f4e6ea0': 'zero', '0x6f4edb10': 'sum', '0x6f4edd20': 'dump/raw', '0x6f4ee0c0': 'zero', '0x6f4ee9d0': 'dump/raw', '0x6f4eed70': 'dump/raw', '0x6f4ef270': 'sum', '0x6f4f02f0': 'sum', '0x6f4f0930': 'doc', '0x6f4f0be0': 'doc', '0x6f4f71b0': 'zero', '0x6f4f94c0': 'dump/raw', '0x6f4fba60': 'dump/raw', '0x6f504010': 'dump/raw', '0x6f504490': 'dump/raw', '0x6f504640': 'dump/raw', '0x6f5076c0': 'sum', '0x6f507cd0': 'dump/raw', '0x6f508540': 'doc', '0x6f509200': 'dump/raw', '0x6f50a450': 'sum', '0x6f50a640': 'zero', '0x6f50a9d0': 'doc', '0x6f50b5e0': 'doc', '0x6f50b790': 'zero', '0x6f50bd70': 'doc', '0x6f50cdc0': 'dump/raw', '0x6f50d3f0': 'dump/raw', '0x6f50d940': 'sum', '0x6f50dd30': 'doc', '0x6f50e0a0': 'dump/raw', '0x6f50f910': 'doc', '0x6f512e10': 'sum', '0x6f513d90': 'dump/raw', '0x6f5154f0': 'doc', '0x6f523910': 'dump/raw', '0x6f5239c0': 'dump/raw', '0x6f523a70': 'dump/raw', '0x6f523ba0': 'dump/raw', '0x6f523cd0': 'dump/raw', '0x6f523e60': 'dump/raw', '0x6f524220': 'dump/raw', '0x6f5243b0': 'dump/raw', '0x6f524640': 'dump/raw', '0x6f524ad0': 'dump/raw', '0x6f524b40': 'dump/raw', '0x6f524bc0': 'sum', '0x6f526790': 'dump/raw', '0x6f526be0': 'sum', '0x6f527870': 'zero', '0x6f528760': 'zero', '0x6f528bc0': 'zero', '0x6f528fc0': 'dump/raw', '0x6f529200': 'dump/raw', '0x6f52b7a0': 'sum', '0x6f52ce40': 'doc', '0x6f52ecc0': 'sum', '0x6f52f120': 'doc', '0x6f52f3e0': 'dump/raw', '0x6f530130': 'dump/raw', '0x6f530690': 'dump/raw', '0x6f5308c0': 'dump/raw', '0x6f531410': 'dump/raw', '0x6f531870': 'zero', '0x6f5324e0': 'doc', '0x6f532860': 'dump/raw', '0x6f5331a0': 'dump/raw', '0x6f5335c0': 'dump/raw', '0x6f533a00': 'dump/raw', '0x6f533ab0': 'sum', '0x6f533d20': 'sum', '0x6f534010': 'zero', '0x6f5340a0': 'zero', '0x6f534800': 'dump/raw', '0x6f540af0': 'dump/raw', '0x6f549520': 'dump/raw', '0x6f54bd60': 'sum', '0x6f54c6c0': 'sum', '0x6f54d420': 'sum', '0x6f54dab0': 'dump/raw', '0x6f54dff0': 'dump/raw', '0x6f561460': 'dump/raw', '0x6f561530': 'dump/raw', '0x6f561600': 'dump/raw', '0x6f561730': 'dump/raw', '0x6f561860': 'dump/raw', '0x6f561960': 'dump/raw', '0x6f561b30': 'doc', '0x6f561d10': 'doc', '0x6f561f10': 'dump/raw', '0x6f562000': 'doc', '0x6f562230': 'dump/raw', '0x6f562460': 'sum', '0x6f5624d0': 'dump/raw', '0x6f5625f0': 'dump/raw', '0x6f562710': 'dump/raw', '0x6f562800': 'dump/raw', '0x6f562cb0': 'dump/raw', '0x6f564900': 'sum', '0x6f564a40': 'doc', '0x6f564b80': 'doc', '0x6f564d90': 'zero', '0x6f564e00': 'dump/raw', '0x6f564f90': 'zero', '0x6f565340': 'zero', '0x6f5656e0': 'zero', '0x6f565710': 'zero', '0x6f565810': 'zero', '0x6f568130': 'doc', '0x6f56a910': 'dump/raw', '0x6f56aad0': 'sum', '0x6f56b300': 'sum', '0x6f56b690': 'doc', '0x6f56d4f0': 'doc', '0x6f56d860': 'dump/raw', '0x6f56d8d0': 'sum', '0x6f56db50': 'sum', '0x6f56e050': 'sum', '0x6f56e0c0': 'dump/raw', '0x6f56e500': 'doc', '0x6f56ec30': 'doc', '0x6f56ec80': 'sum', '0x6f56ef60': 'sum', '0x6f56f210': 'sum', '0x6f56f570': 'dump/raw', '0x6f56f980': 'sum', '0x6f56fcb0': 'doc', '0x6f56feb0': 'doc', '0x6f570190': 'doc', '0x6f570780': 'zero', '0x6f5708f0': 'doc', '0x6f570f20': 'dump/raw', '0x6f571a60': 'dump/raw', '0x6f573780': 'doc', '0x6f57aa50': 'dump/raw', '0x6f57dac0': 'doc', '0x6f57f010': 'sum', '0x6f57f070': 'sum', '0x6f5800a0': 'dump/raw', '0x6f580260': 'doc', '0x6f5813e0': 'sum', '0x6f581540': 'doc', '0x6f582330': 'doc', '0x6f5830c0': 'dump/raw', '0x6f583230': 'doc', '0x6f585c90': 'doc', '0x6f585f20': 'doc', '0x6f586210': 'doc', '0x6f5871d0': 'dump/raw', '0x6f587350': 'dump/raw', '0x6f5874e0': 'dump/raw', '0x6f587750': 'sum', '0x6f588800': 'sum', '0x6f58b840': 'sum', '0x6f58ce60': 'zero', '0x6f58cea0': 'zero', '0x6f58cee0': 'zero', '0x6f58cf20': 'zero', '0x6f58cf60': 'zero', '0x6f590130': 'dump/raw', '0x6f590180': 'dump/raw', '0x6f5901d0': 'dump/raw', '0x6f590a80': 'sum', '0x6f590c60': 'sum', '0x6f591970': 'doc', '0x6f591c50': 'dump/raw', '0x6f591d70': 'dump/raw', '0x6f591e90': 'zero', '0x6f591f90': 'dump/raw', '0x6f592300': 'sum', '0x6f592410': 'doc', '0x6f5a8b10': 'doc', '0x6f5a8c30': 'dump/raw', '0x6f5a8d70': 'dump/raw', '0x6f5a8e80': 'dump/raw', '0x6f5a9490': 'dump/raw', '0x6f5a9590': 'dump/raw', '0x6f5a97b0': 'dump/raw', '0x6f5a9830': 'dump/raw', '0x6f5a98a0': 'dump/raw', '0x6f5a9960': 'dump/raw', '0x6f5a99e0': 'dump/raw', '0x6f5a9a60': 'sum', '0x6f5a9ae0': 'dump/raw', '0x6f5a9bb0': 'dump/raw', '0x6f5a9c20': 'dump/raw', '0x6f5a9cb0': 'zero', '0x6f5a9d00': 'dump/raw', '0x6f5aa080': 'dump/raw', '0x6f5ac320': 'doc', '0x6f5ac880': 'sum', '0x6f5acd10': 'zero', '0x6f5acd90': 'zero', '0x6f5b2a50': 'sum', '0x6f5b3d40': 'sum', '0x6f5b3e70': 'dump/raw', '0x6f5b6d00': 'dump/raw', '0x6f5b71c0': 'sum', '0x6f5b7e00': 'sum', '0x6f5b8950': 'zero', '0x6f5b94b0': 'doc', '0x6f5ba590': 'dump/raw', '0x6f5ba920': 'sum', '0x6f5baff0': 'sum', '0x6f5bb2b0': 'doc', '0x6f5bc3b0': 'dump/raw', '0x6f5c8710': 'sum', '0x6f5c8810': 'dump/raw', '0x6f5c8a80': 'doc', '0x6f5c8b30': 'doc', '0x6f5ca500': 'dump/raw', '0x6f5cc0a0': 'dump/raw', '0x6f5cc1b0': 'sum', '0x6f5cc310': 'sum', '0x6f5d1a70': 'sum', '0x6f5d2b50': 'dump/raw', '0x6f5d3400': 'dump/raw', '0x6f5d4f20': 'dump/raw', '0x6f5d4f80': 'dump/raw', '0x6f5d5960': 'zero', '0x6f5d6d50': 'zero', '0x6f5d6d90': 'zero', '0x6f5da470': 'dump/raw', '0x6f5daf10': 'doc', '0x6f5db630': 'zero', '0x6f5dc610': 'doc', '0x6f5dd610': 'sum', '0x6f5dd920': 'doc', '0x6f5dd9f0': 'doc', '0x6f5dda70': 'doc', '0x6f5ddda0': 'sum', '0x6f5ddf00': 'dump/raw', '0x6f5ddfc0': 'zero', '0x6f5de3b0': 'doc', '0x6f5dea00': 'doc', '0x6f5def20': 'doc', '0x6f5df1e0': 'doc', '0x6f5df660': 'sum', '0x6f5dfb50': 'doc', '0x6f5e0cc0': 'sum', '0x6f5e1440': 'doc', '0x6f5e1760': 'sum', '0x6f5e1b20': 'dump/raw', '0x6f5e1d70': 'doc', '0x6f5e2030': 'dump/raw', '0x6f5e28e0': 'dump/raw', '0x6f5e2960': 'doc', '0x6f5e2c20': 'doc', '0x6f5e2d40': 'dump/raw', '0x6f5e4330': 'dump/raw', '0x6f5e4720': 'sum', '0x6f5e63e0': 'dump/raw', '0x6f5e6a10': 'dump/raw', '0x6f5e6ff0': 'dump/raw', '0x6f5e70a0': 'dump/raw', '0x6f5e7530': 'sum', '0x6f5e7670': 'sum', '0x6f5e7980': 'sum', '0x6f5e7aa0': 'dump/raw', '0x6f5e8700': 'doc', '0x6f5ea240': 'doc', '0x6f5ea490': 'sum', '0x6f5eb170': 'doc', '0x6f5eb310': 'sum', '0x6f5eb390': 'doc', '0x6f5ebee0': 'dump/raw', '0x6f5ec690': 'dump/raw', '0x6f5ec890': 'dump/raw', '0x6f5ec9a0': 'dump/raw', '0x6f5ed4f0': 'dump/raw', '0x6f5edcb0': 'sum', '0x6f5ee000': 'dump/raw', '0x6f5ee300': 'dump/raw', '0x6f5ee750': 'zero', '0x6f5eeb40': 'dump/raw', '0x6f5ef460': 'sum', '0x6f5efb30': 'dump/raw', '0x6f5efdb0': 'sum', '0x6f5f07e0': 'dump/raw', '0x6f5f0ac0': 'sum', '0x6f5f0ce0': 'sum', '0x6f5f1100': 'sum', '0x6f5f1400': 'sum', '0x6f5f17a0': 'sum', '0x6f5f1c40': 'sum', '0x6f5f25e0': 'zero', '0x6f5f2dd0': 'dump/raw', '0x6f5f3110': 'dump/raw', '0x6f5f3550': 'dump/raw', '0x6f603e50': 'sum', '0x6f604ae0': 'dump/raw', '0x6f604c60': 'dump/raw', '0x6f604d40': 'dump/raw', '0x6f604ee0': 'dump/raw', '0x6f605080': 'dump/raw', '0x6f605220': 'dump/raw', '0x6f6053c0': 'doc', '0x6f6057b0': 'dump/raw', '0x6f605a40': 'dump/raw', '0x6f605c30': 'zero', '0x6f605c70': 'dump/raw', '0x6f605cf0': 'dump/raw', '0x6f605d80': 'sum', '0x6f605e00': 'sum', '0x6f605fb0': 'sum', '0x6f606190': 'dump/raw', '0x6f608b10': 'zero', '0x6f608ba0': 'zero', '0x6f608cf0': 'zero', '0x6f608fb0': 'zero', '0x6f60b3d0': 'zero', '0x6f60b440': 'dump/raw', '0x6f60d860': 'doc', '0x6f60e360': 'dump/raw', '0x6f60e540': 'sum', '0x6f60e860': 'doc', '0x6f60e9c0': 'dump/raw', '0x6f610590': 'sum', '0x6f6106d0': 'sum', '0x6f610810': 'sum', '0x6f6108c0': 'dump/raw', '0x6f611010': 'sum', '0x6f6111c0': 'sum', '0x6f611920': 'dump/raw', '0x6f611b50': 'dump/raw', '0x6f611c30': 'dump/raw', '0x6f611ff0': 'sum', '0x6f612610': 'sum', '0x6f612890': 'sum', '0x6f6129e0': 'sum', '0x6f612a20': 'dump/raw', '0x6f613630': 'dump/raw', '0x6f613940': 'sum', '0x6f6139f0': 'sum', '0x6f613e20': 'doc', '0x6f614030': 'sum', '0x6f620870': 'sum', '0x6f620a20': 'zero', '0x6f620b50': 'zero', '0x6f621330': 'doc', '0x6f624090': 'doc', '0x6f6264c0': 'zero', '0x6f626920': 'sum', '0x6f626a30': 'zero', '0x6f626a70': 'doc', '0x6f628250': 'sum', '0x6f629ba0': 'sum', '0x6f62a100': 'zero', '0x6f62a150': 'zero', '0x6f62d390': 'dump/raw', '0x6f62db50': 'dump/raw', '0x6f62e730': 'dump/raw', '0x6f62e960': 'doc', '0x6f62efb0': 'dump/raw', '0x6f62f1e0': 'doc', '0x6f6387f0': 'doc', '0x6f6394e0': 'doc', '0x6f63ada0': 'doc', '0x6f63d860': 'dump/raw', '0x6f64c1a0': 'doc', '0x6f64c1e0': 'doc', '0x6f64c990': 'doc', '0x6f651540': 'doc', '0x6f6529e0': 'doc', '0x6f653220': 'doc', '0x6f667100': 'doc', '0x6f667180': 'dump/raw', '0x6f667ae0': 'zero', '0x6f668f00': 'doc', '0x6f668f40': 'doc', '0x6f669d60': 'sum', '0x6f66b120': 'doc', '0x6f66c930': 'doc', '0x6f66eb80': 'doc', '0x6f66ed10': 'doc', '0x6f66ee80': 'doc', '0x6f6718a0': 'zero', '0x6f672c70': 'doc', '0x6f673110': 'doc', '0x6f6781a0': 'sum', '0x6f678230': 'doc', '0x6f67a1e0': 'sum', '0x6f67a2e0': 'doc', '0x6f67a920': 'doc', '0x6f67b5b0': 'doc', '0x6f67bc50': 'doc', '0x6f67c4d0': 'doc', '0x6f67f730': 'sum', '0x6f680e70': 'sum', '0x6f68abb0': 'doc', '0x6f6986a0': 'dump/raw', '0x6f698aa0': 'zero', '0x6f698bf0': 'zero', '0x6f698c60': 'zero', '0x6f698cf0': 'zero', '0x6f698dd0': 'doc', '0x6f698f90': 'doc', '0x6f6990b0': 'zero', '0x6f699110': 'dump/raw', '0x6f6991d0': 'sum', '0x6f6992c0': 'zero', '0x6f699320': 'dump/raw', '0x6f6b0c60': 'doc', '0x6f6bbcc0': 'doc', '0x6f6bc3b0': 'doc', '0x6f88e130': 'doc', '0x6f88ea80': 'zero', '0x6f88fdd0': 'doc', '0x6f890110': 'doc', '0x6f8981d0': 'doc', '0x6f898560': 'doc', '0x6f898820': 'sum', '0x6f898ce0': 'sum', '0x6f899ab0': 'doc', '0x6f899c20': 'doc', '0x6f89b3f0': 'dump/raw', '0x6f89b700': 'zero', '0x6f89b980': 'dump/raw', '0x6f89ba40': 'doc', '0x6f89bd40': 'doc', '0x6f89c310': 'doc', '0x6f89d930': 'doc', '0x6f89ec60': 'doc', '0x6f89fef0': 'sum', '0x6f8a0430': 'doc', '0x6f8a06c0': 'doc', '0x6f8a10b0': 'doc', '0x6f8a1260': 'sum', '0x6f8a1690': 'sum', '0x6f8a1ad0': 'doc', '0x6f8a2070': 'sum', '0x6f8a2290': 'dump/raw', '0x6f8a26d0': 'doc', '0x6f8a2880': 'dump/raw', '0x6f8a65c0': 'doc', '0x6f8a7280': 'sum', '0x6f8a9b30': 'doc', '0x6f8aa0a0': 'doc', '0x6f8aa730': 'doc', '0x6f8abbd0': 'doc', '0x6f8ac260': 'zero', '0x6f8ace50': 'doc', '0x6f8ad600': 'sum'}
ZERO_HOSTS = ['0x6f3e0360', '0x6f3e0db0', '0x6f3e19b0', '0x6f3e1a20', '0x6f3ea0a0', '0x6f3ee4e0', '0x6f3f67c0', '0x6f407000', '0x6f4136b0', '0x6f41d310', '0x6f46e150', '0x6f470c80', '0x6f4a07d0', '0x6f4a1570', '0x6f4a1660', '0x6f4a1c30', '0x6f4aacf0', '0x6f4aeb80', '0x6f4b9b30', '0x6f4c6c00', '0x6f4cb810', '0x6f4cb850', '0x6f4cbbe0', '0x6f4e5280', '0x6f4e6ea0', '0x6f4ee0c0', '0x6f4f71b0', '0x6f50a640', '0x6f50b790', '0x6f527870', '0x6f528760', '0x6f528bc0', '0x6f531870', '0x6f534010', '0x6f5340a0', '0x6f564d90', '0x6f564f90', '0x6f565340', '0x6f5656e0', '0x6f565710', '0x6f565810', '0x6f570780', '0x6f58ce60', '0x6f58cea0', '0x6f58cee0', '0x6f58cf20', '0x6f58cf60', '0x6f591e90', '0x6f5a9cb0', '0x6f5acd10', '0x6f5acd90', '0x6f5b8950', '0x6f5d5960', '0x6f5d6d50', '0x6f5d6d90', '0x6f5db630', '0x6f5ddfc0', '0x6f5ee750', '0x6f5f25e0', '0x6f605c30', '0x6f608b10', '0x6f608ba0', '0x6f608cf0', '0x6f608fb0', '0x6f60b3d0', '0x6f620a20', '0x6f620b50', '0x6f6264c0', '0x6f626a30', '0x6f62a100', '0x6f62a150', '0x6f667ae0', '0x6f6718a0', '0x6f698aa0', '0x6f698bf0', '0x6f698c60', '0x6f698cf0', '0x6f6990b0', '0x6f6992c0', '0x6f88ea80', '0x6f89b700', '0x6f8ac260']

BCALLS = {
    'CAL1': [
        ('0x6f47b903', 'E8', '0x6f47b900', '0x6f47b916'),
        ('0x6f47fafc', 'E8', '0x6f47faf0', '0x6f47fb2f'),
    ],
    'CAL2': [
        ('0x6f3eee3a', 'E8', '0x6f3eede0', '0x6f3eee45'),
        ('0x6f4799f5', 'E8', '0x6f4799e0', '0x6f479a45'),
        ('0x6f47cc81', 'E8', '0x6f47cc60', '0x6f47cdbf'),
        ('0x6f47feee', 'E8', '0x6f47fe80', '0x6f47ff38'),
        ('0x6f4f04ea', 'E8', '0x6f4f04d0', '0x6f4f04f7'),
        ('0x6f654200', 'E8', '0x6f653220', '0x6f654344'),
        ('0x6f654213', 'E8', '0x6f653220', '0x6f654344'),
        ('0x6f660a19', 'E8', '0x6f660a00', '0x6f660a27'),
        ('0x6f66d615', 'E8', '0x6f66c930', '0x6f66db18'),
        ('0x6f66d628', 'E8', '0x6f66c930', '0x6f66db18'),
        ('0x6f673cc8', 'E8', '0x6f673c30', '0x6f6740cd'),
    ],
    'CAL3': [
        ('0x6f1da5ab', 'E8', '0x6f1da540', '0x6f1da5e2'),
        ('0x6f3db3ed', 'E8', '0x6f3db390', '0x6f3db4a2'),
        ('0x6f3dd277', 'E8', '0x6f3dd180', '0x6f3dd312'),
        ('0x6f3e4e76', 'E8', '0x6f3e4c50', '0x6f3e4ecc'),
        ('0x6f3ea418', 'E8', '0x6f3ea2c0', '0x6f3ea42c'),
        ('0x6f3ea460', 'E8', '0x6f3ea430', '0x6f3ea46c'),
        ('0x6f3eda58', 'E8', '0x6f3eda10', '0x6f3edb7d'),
        ('0x6f3edada', 'E8', '0x6f3eda10', '0x6f3edb7d'),
        ('0x6f40075b', 'E8', '0x6f400710', '0x6f400777'),
        ('0x6f404f73', 'E8', '0x6f404f20', '0x6f405038'),
        ('0x6f40536a', 'E8', '0x6f405270', '0x6f405399'),
        ('0x6f408ecd', 'E8', '0x6f408d70', '0x6f408f1f'),
        ('0x6f408f86', 'E8', '0x6f408f50', '0x6f408fa4'),
        ('0x6f419576', 'E8', '0x6f419560', '0x6f4195bd'),
        ('0x6f41e133', 'E8', '0x6f41e100', '0x6f41e152'),
        ('0x6f4799fe', 'E8', '0x6f4799e0', '0x6f479a45'),
        ('0x6f47a787', 'E8', '0x6f47a6f0', '0x6f47a851'),
        ('0x6f47bc50', 'E8', '0x6f47bbe0', '0x6f47bc7e'),
        ('0x6f47fea5', 'E8', '0x6f47fe80', '0x6f47ff38'),
        ('0x6f4ab32a', 'E8', '0x6f4ab310', '0x6f4ab353'),
        ('0x6f4aea7d', 'E8', '0x6f4ae9f0', '0x6f4aea9c'),
        ('0x6f4af3a3', 'E8', '0x6f4af380', '0x6f4af3ac'),
        ('0x6f4af3d3', 'E8', '0x6f4af3b0', '0x6f4af3dc'),
        ('0x6f4afea7', 'E8', '0x6f4afe70', '0x6f4affff'),
        ('0x6f4affe1', 'E8', '0x6f4afe70', '0x6f4affff'),
        ('0x6f4c5513', 'E8', '0x6f4c54e0', '0x6f4c55be'),
        ('0x6f4ed16d', 'E8', '0x6f4ed0f0', '0x6f4ed1a0'),
        ('0x6f4ed725', 'E8', '0x6f4ed530', '0x6f4ed74f'),
        ('0x6f4ed73e', 'E8', '0x6f4ed530', '0x6f4ed74f'),
        ('0x6f52749f', 'E8', '0x6f527400', '0x6f5274dc'),
        ('0x6f5274bd', 'E8', '0x6f527400', '0x6f5274dc'),
        ('0x6f53e898', 'E8', '0x6f53e840', '0x6f53e8a8'),
        ('0x6f5495cd', 'E8', '0x6f549520', '0x6f549651'),
        ('0x6f5495d5', 'E8', '0x6f549520', '0x6f549651'),
        ('0x6f562e70', 'E8', '0x6f562e50', '0x6f562e78'),
        ('0x6f562eb0', 'E8', '0x6f562e80', '0x6f562f8d'),
        ('0x6f5709d3', 'E8', '0x6f5709b0', '0x6f570a73'),
        ('0x6f570f59', 'E8', '0x6f570f20', '0x6f5710c9'),
        ('0x6f5710f9', 'E8', '0x6f5710d0', '0x6f571102'),
        ('0x6f571153', 'E8', '0x6f571130', '0x6f57115c'),
        ('0x6f571183', 'E8', '0x6f571160', '0x6f57118c'),
        ('0x6f57211b', 'E8', '0x6f572070', '0x6f57218d'),
        ('0x6f57223b', 'E8', '0x6f572190', '0x6f5722ae'),
        ('0x6f586f21', 'E8', '0x6f586f00', '0x6f586f6d'),
        ('0x6f5872db', 'E8', '0x6f5871d0', '0x6f587304'),
        ('0x6f59122b', 'E8', '0x6f5911f0', '0x6f5912fa'),
        ('0x6f5afe38', 'E8', '0x6f5afde0', '0x6f5afe5f'),
        ('0x6f5b377a', 'E8', '0x6f5b3750', '0x6f5b37b0'),
        ('0x6f5b40dd', 'E8', '0x6f5b4090', '0x6f5b40fc'),
        ('0x6f5b6d6a', 'E8', '0x6f5b6d00', '0x6f5b6d78'),
        ('0x6f5b954d', 'E8', '0x6f5b94b0', '0x6f5b95d6'),
        ('0x6f5bbe21', 'E8', '0x6f5bbde0', '0x6f5bbe51'),
        ('0x6f5bc3e8', 'E8', '0x6f5bc3b0', '0x6f5bc40a'),
        ('0x6f5cd490', 'E8', '0x6f5cd430', '0x6f5cd700'),
        ('0x6f5cd75f', 'E8', '0x6f5cd700', '0x6f5cd9ec'),
        ('0x6f5d6bee', 'E8', '0x6f5d6b70', '0x6f5d6c24'),
        ('0x6f6147fc', 'E8', '0x6f6147e0', '0x6f614852'),
        ('0x6f61f95b', 'E8', '0x6f61f880', '0x6f61f9f0'),
        ('0x6f64c685', 'E8', '0x6f64c650', '0x6f64c692'),
        ('0x6f64c80b', 'E8', '0x6f64c780', '0x6f64c8b0'),
        ('0x6f64c86c', 'E8', '0x6f64c780', '0x6f64c8b0'),
        ('0x6f656ec4', 'E8', '0x6f656da0', '0x6f656fed'),
        ('0x6f677025', 'E8', '0x6f677000', '0x6f677035'),
        ('0x6f677fe0', 'E8', '0x6f677ef0', '0x6f678146'),
        ('0x6f67e9ec', 'E8', '0x6f67e9d0', '0x6f67eab1'),
    ],
    'CAL4': [
        ('0x6f62d4f0', 'E8', '0x6f62d4e0', '0x6f62d4fa'),
        ('0x6f610deb', 'E9', '0x6f610de0', '0x6f610df0'),
        ('0x6f610f20', 'E9', '0x6f610f20', '0x6f610f25'),
        ('0x6f610f40', 'E9', '0x6f610f40', '0x6f610f45'),
        ('0x6f6111b0', 'E9', '0x6f6111b0', '0x6f6111b5'),
        ('0x6f613bfb', 'E9', '0x6f613bf0', '0x6f613c00'),
        ('0x6f613ce0', 'E9', '0x6f613ce0', '0x6f613ce5'),
        ('0x6f6147db', 'E9', '0x6f6147d0', '0x6f6147e0'),
    ],
    'CTOR': [
        ('0x6f03eea2', 'E8', '0x6f03ee40', '0x6f03eebc'),
    ],
    'REL1': [
        ('0x6f1f583c', 'E8', '0x6f1f57e0', '0x6f1f5882'),
        ('0x6f22d705', 'E8', '0x6f22d6b0', '0x6f22d743'),
        ('0x6f23df76', 'E8', '0x6f23de30', '0x6f23e185'),
        ('0x6f23e411', 'E8', '0x6f23e390', '0x6f23e561'),
        ('0x6f23e4dd', 'E8', '0x6f23e390', '0x6f23e561'),
        ('0x6f34ffef', 'E8', '0x6f34fe80', '0x6f350064'),
        ('0x6f391d2e', 'E8', '0x6f391bc0', '0x6f391d71'),
        ('0x6f3a9b10', 'E8', '0x6f3a9780', '0x6f3a9d0c'),
        ('0x6f3ac950', 'E8', '0x6f3ac8a0', '0x6f3ac9e2'),
        ('0x6f3b4305', 'E8', '0x6f3b3fa0', '0x6f3b4467'),
        ('0x6f3b4895', 'E8', '0x6f3b4830', '0x6f3b495d'),
        ('0x6f3b9093', 'E8', '0x6f3b9000', '0x6f3b90fa'),
        ('0x6f3bc175', 'E8', '0x6f3bc020', '0x6f3bc214'),
        ('0x6f3bd5c3', 'E8', '0x6f3bd490', '0x6f3bd6ac'),
        ('0x6f3dc2a5', 'E8', '0x6f3dc270', '0x6f3dc4cf'),
        ('0x6f3dc3cb', 'E8', '0x6f3dc270', '0x6f3dc4cf'),
        ('0x6f3f8627', 'E8', '0x6f3f8600', '0x6f3f8654'),
        ('0x6f3f8687', 'E8', '0x6f3f8660', '0x6f3f86b4'),
        ('0x6f3fb093', 'E8', '0x6f3fb060', '0x6f3fb18f'),
        ('0x6f3fb263', 'E8', '0x6f3fb230', '0x6f3fb35f'),
        ('0x6f404773', 'E8', '0x6f404740', '0x6f40486f'),
        ('0x6f404943', 'E8', '0x6f404910', '0x6f404a3f'),
        ('0x6f40f616', 'E8', '0x6f40f5f0', '0x6f40f713'),
        ('0x6f413dd1', 'E8', '0x6f413d30', '0x6f413e06'),
        ('0x6f413f00', 'E8', '0x6f413e80', '0x6f413f36'),
        ('0x6f413f9e', 'E8', '0x6f413f40', '0x6f413fd2'),
        ('0x6f47a334', 'E8', '0x6f47a2f0', '0x6f47a3c1'),
        ('0x6f4801b5', 'E8', '0x6f47ff50', '0x6f4809fb'),
        ('0x6f480938', 'E8', '0x6f47ff50', '0x6f4809fb'),
        ('0x6f49b4db', 'E8', '0x6f49b490', '0x6f49b605'),
        ('0x6f4a55ff', 'E8', '0x6f4a55f0', '0x6f4a565a'),
        ('0x6f4a560b', 'E8', '0x6f4a55f0', '0x6f4a565a'),
        ('0x6f4a5621', 'E8', '0x6f4a55f0', '0x6f4a565a'),
        ('0x6f4a562a', 'E8', '0x6f4a55f0', '0x6f4a565a'),
        ('0x6f4abd8b', 'E8', '0x6f4abcc0', '0x6f4abe76'),
        ('0x6f4afd0f', 'E8', '0x6f4afce0', '0x6f4afe6c'),
        ('0x6f5309db', 'E8', '0x6f5309c0', '0x6f530a95'),
        ('0x6f5e561a', 'E8', '0x6f5e5460', '0x6f5e5702'),
        ('0x6f5edf3a', 'E8', '0x6f5edee0', '0x6f5edf92'),
        ('0x6f5f1bdb', 'E8', '0x6f5f1b20', '0x6f5f1c33'),
        ('0x6f61ff7c', 'E8', '0x6f61ff70', '0x6f6200c6'),
        ('0x6f631683', 'E8', '0x6f631680', '0x6f631691'),
        ('0x6f66718b', 'E8', '0x6f667180', '0x6f66726f'),
        ('0x6f88ffe8', 'E8', '0x6f88ff40', '0x6f890046'),
        ('0x6f88fffb', 'E8', '0x6f88ff40', '0x6f890046'),
        ('0x6f8a5ae1', 'E8', '0x6f8a5ab0', '0x6f8a5bfa'),
        ('0x6f8a5b51', 'E8', '0x6f8a5ab0', '0x6f8a5bfa'),
        ('0x6f1e28c0', 'E9', '0x6f1e2870', '0x6f1e28ca'),
        ('0x6f1e6260', 'E9', '0x6f1e6210', '0x6f1e6273'),
    ],
    'REL2': [
        ('0x6f365162', 'E8', '0x6f364f80', '0x6f3654cc'),
        ('0x6f36518c', 'E8', '0x6f364f80', '0x6f3654cc'),
        ('0x6f3651ff', 'E8', '0x6f364f80', '0x6f3654cc'),
        ('0x6f36522e', 'E8', '0x6f364f80', '0x6f3654cc'),
        ('0x6f366c79', 'E8', '0x6f366c70', '0x6f366c87'),
        ('0x6f3777f6', 'E8', '0x6f3775c0', '0x6f37795b'),
        ('0x6f377806', 'E8', '0x6f3775c0', '0x6f37795b'),
        ('0x6f3a6091', 'E8', '0x6f3a5e40', '0x6f3a6297'),
        ('0x6f3a609f', 'E8', '0x6f3a5e40', '0x6f3a6297'),
        ('0x6f66e63f', 'E8', '0x6f66e630', '0x6f66e64d'),
        ('0x6f66e83e', 'E8', '0x6f66e830', '0x6f66e844'),
        ('0x6f66e87f', 'E8', '0x6f66e870', '0x6f66e888'),
        ('0x6f8a0ee4', 'E8', '0x6f8a0ec0', '0x6f8a10a6'),
        ('0x6f8a4334', 'E8', '0x6f8a4310', '0x6f8a4572'),
        ('0x6f8a5b02', 'E8', '0x6f8a5ab0', '0x6f8a5bfa'),
        ('0x6f8a5b72', 'E8', '0x6f8a5ab0', '0x6f8a5bfa'),
        ('0x6f8a8b32', 'E8', '0x6f8a8ad0', '0x6f8a8e8b'),
    ],
}

SLOTS = {
    '0x6fbf1954': (
        5,
        [
        ('0x6f8a5935', '.text', 'W', 'D', '0x6f8a5934', 'mov|dword ptr [0x6fbf1954], eax'),
        ('0x6f8a5986', '.text', 'R', 'D', '0x6f8a5982', 'movss|xmm0, dword ptr [0x6fbf1954]'),
        ('0x6f8a5b10', '.text', 'ADDR', 'CB', '0x6f8a5b0f', 'mov|edx, 0x6fbf1954'),
        ('0x6f8a5b21', '.text', 'W', 'CB', '0x6f8a5b20', 'mov|dword ptr [0x6fbf1954], eax'),
        ('0x6f8a5b38', '.text', 'W', 'CB', '0x6f8a5b37', 'mov|dword ptr [0x6fbf1954], eax'),
        ],
    ),
    '0x6fbf1958': (
        5,
        [
        ('0x6f8a593a', '.text', 'W', 'D', '0x6f8a5939', 'mov|dword ptr [0x6fbf1958], eax'),
        ('0x6f8a5975', '.text', 'R', 'D', '0x6f8a5971', 'movss|xmm0, dword ptr [0x6fbf1958]'),
        ('0x6f8a59ad', '.text', 'R', 'D', '0x6f8a59a9', 'movss|xmm0, dword ptr [0x6fbf1958]'),
        ('0x6f8a5bdb', '.text', 'ADDR', 'CB', '0x6f8a5bda', 'mov|edx, 0x6fbf1958'),
        ('0x6f8a5beb', '.text', 'W', 'CB', '0x6f8a5bea', 'mov|dword ptr [0x6fbf1958], eax'),
        ],
    ),
    '0x6fbf195c': (
        7,
        [
        ('0x6f8a593f', '.text', 'W', 'D', '0x6f8a593e', 'mov|dword ptr [0x6fbf195c], eax'),
        ('0x6f8a5963', '.text', 'ADDR', 'D', '0x6f8a5962', 'mov|edx, 0x6fbf195c'),
        ('0x6f8a599d', '.text', 'ADDR', 'D', '0x6f8a599c', 'mov|edx, 0x6fbf195c'),
        ('0x6f8a5b9d', '.text', 'ADDR', 'CB', '0x6f8a5b9c', 'mov|edx, 0x6fbf195c'),
        ('0x6f8a5bae', '.text', 'W', 'CB', '0x6f8a5bad', 'mov|dword ptr [0x6fbf195c], eax'),
        ('0x6f8a5bbc', '.text', 'ADDR', 'CB', '0x6f8a5bbb', 'mov|edx, 0x6fbf195c'),
        ('0x6f8a5bca', '.text', 'W', 'CB', '0x6f8a5bc9', 'mov|dword ptr [0x6fbf195c], eax'),
        ],
    ),
}

FLAGGED = ['0x6f3ab257 flags=IND 宿主 FUN_6f3ab180 [0x6f3ab180,0x6f3abb28) 2472B/684条 hit_cc cc5:confirmed', '0x6f3ab279 flags=IND 宿主 FUN_6f3ab180 [0x6f3ab180,0x6f3abb28) 2472B/684条 hit_cc cc5:confirmed', '0x6f50e0fd flags=IND 宿主 FUN_6f50e0a0 [0x6f50e0a0,0x6f50e1e2) 322B/113条 hit_cc cc6:confirmed', '0x6f54954e flags=IND 宿主 FUN_6f549520 [0x6f549520,0x6f549651) 305B/112条 jmp_tail_seamless cc7:confirmed', '0x6f5b3e8f flags=IND 宿主 FUN_6f5b3e70 [0x6f5b3e70,0x6f5b3ef2) 130B/50条 hit_cc cc14:confirmed', '0x6f5ddc34 flags=IND 宿主 FUN_6f5dda70 [0x6f5dda70,0x6f5ddd3c) 716B/245条 bad_decode cc8:confirmed', '0x6f5ddde3 flags=UNCONF/SEAM 宿主 FUN_6f5ddda0 [0x6f5ddda0,0x6f5ddefa) 346B/134条 ret_cc6 cc6:UNCONFIRMED:CROSSES-SEAM', '0x6f5dde58 flags=UNCONF/SEAM 宿主 FUN_6f5ddda0 [0x6f5ddda0,0x6f5ddefa) 346B/134条 ret_cc6 cc6:UNCONFIRMED:CROSSES-SEAM', '0x6f5e1bcc flags=UNCONF/SEAM 宿主 FUN_6f5e1b20 [0x6f5e1b20,0x6f5e1d57) 567B/202条 ret_cc9 cc2:UNCONFIRMED:CROSSES-SEAM', '0x6f5e1be6 flags=UNCONF/SEAM 宿主 FUN_6f5e1b20 [0x6f5e1b20,0x6f5e1d57) 567B/202条 ret_cc9 cc2:UNCONFIRMED:CROSSES-SEAM', '0x6f5e1c2b flags=UNCONF/SEAM 宿主 FUN_6f5e1b20 [0x6f5e1b20,0x6f5e1d57) 567B/202条 ret_cc9 cc2:UNCONFIRMED:CROSSES-SEAM', '0x6f5e1c6a flags=UNCONF/SEAM 宿主 FUN_6f5e1b20 [0x6f5e1b20,0x6f5e1d57) 567B/202条 ret_cc9 cc2:UNCONFIRMED:CROSSES-SEAM', '0x6f5e1cd8 flags=UNCONF/SEAM 宿主 FUN_6f5e1b20 [0x6f5e1b20,0x6f5e1d57) 567B/202条 ret_cc9 cc2:UNCONFIRMED:CROSSES-SEAM', '0x6f6537c9 flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f653814 flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f653850 flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f6539b1 flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f653c46 flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f65402f flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f6540a3 flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f6540dd flags=IND 宿主 FUN_6f653220 [0x6f653220,0x6f654344) 4388B/1247条 bad_decode cc13:confirmed', '0x6f66d408 flags=IND 宿主 FUN_6f66c930 [0x6f66c930,0x6f66db18) 4584B/1341条 ret_cc8 cc11:confirmed', '0x6f66d41f flags=IND 宿主 FUN_6f66c930 [0x6f66c930,0x6f66db18) 4584B/1341条 ret_cc8 cc11:confirmed', '0x6f66d46e flags=IND 宿主 FUN_6f66c930 [0x6f66c930,0x6f66db18) 4584B/1341条 ret_cc8 cc11:confirmed', '0x6f66d7ce flags=IND 宿主 FUN_6f66c930 [0x6f66c930,0x6f66db18) 4584B/1341条 ret_cc8 cc11:confirmed']
AGREE = ['0x6f480557→FUN_6f47ff50〔battle_carry15〕', '0x6f480611→FUN_6f47ff50〔battle_carry15〕', '0x6f4806a2→FUN_6f47ff50〔battle_carry15〕', '0x6f4806c3→FUN_6f47ff50〔battle_carry15〕', '0x6f4806e2→FUN_6f47ff50〔battle_carry15〕', '0x6f4806fb→FUN_6f47ff50〔battle_carry15〕', '0x6f5dd977→FUN_6f5dd920〔battle_carry15〕', '0x6f5dd98e→FUN_6f5dd920〔battle_carry15〕', '0x6f5dda4c→FUN_6f5dd9f0〔battle_carry15〕', '0x6f5ddc34→FUN_6f5dda70〔battle_carry15〕', '0x6f66711f→FUN_6f667100〔this-window〕']
IMM_TOTAL = 91
IMM_NVAL = 26
IMM_BYVAL = {'0x6fbf1904': ['0x6f019826', '0x6f8a563b'], '0x6fbf1908': ['0x6f019766', '0x6f8a8e3a', '0x6f8a9562'], '0x6fbf190c': ['0x6f019606', '0x6f898bed', '0x6f8a4458', '0x6f8a455c', '0x6f8a4a17', '0x6f8a4deb', '0x6f8a4e04', '0x6f8a4e26', '0x6f8a4e5c', '0x6f8a4f0f', '0x6f8a4f51', '0x6f8a4fb3', '0x6f8a51a4', '0x6f8a5d2d', '0x6f8a65a1', '0x6f8a7011', '0x6f8a7667', '0x6f8a8215', '0x6f8a8b6a', '0x6f8a8e50', '0x6f8a9533', '0x6f8aa12c', '0x6f8abb9a', '0x6f8ac8cc', '0x6f8ac8e4', '0x6f8ac8f8', '0x6f8ae04e'], '0x6fbf1910': ['0x6f019626', '0x6f8a807f'], '0x6fbf1914': ['0x6f0197f6', '0x6f8a812b'], '0x6fbf1918': ['0x6f019806', '0x6f8a80d5'], '0x6fbf191c': ['0x6f0195b6', '0x6f8a8021'], '0x6fbf1920': ['0x6f019664', '0x6f8a80cb', '0x6f8a8121'], '0x6fbf1924': ['0x6f0195e4', '0x6f8a800e', '0x6f8a8075'], '0x6fbf1928': ['0x6f0197d4', '0x6f8a5998'], '0x6fbf192c': ['0x6f019794', '0x6f8a5968'], '0x6fbf1930': ['0x6f019816', '0x6f8a7e00'], '0x6fbf1934': ['0x6f019836', '0x6f8a7e07'], '0x6fbf1938': ['0x6f019846', '0x6f8ad641'], '0x6fbf193c': ['0x6f019704', '0x6f8a9de7'], '0x6fbf1940': ['0x6f019744', '0x6f8a9de2'], '0x6fbf1944': ['0x6f0196a4', '0x6f8a5a27'], '0x6fbf1948': ['0x6f019616', '0x6f8ad692', '0x6f8ad69d'], '0x6fbf194c': ['0x6f019636', '0x6f8ad66a'], '0x6fbf1950': ['0x6f0196d6', '0x6f8a9657'], '0x6fbf1954': ['0x6f8a5935', '0x6f8a5986', '0x6f8a5b10', '0x6f8a5b21', '0x6f8a5b38'], '0x6fbf1958': ['0x6f8a593a', '0x6f8a5975', '0x6f8a59ad', '0x6f8a5bdb', '0x6f8a5beb'], '0x6fbf195c': ['0x6f8a593f', '0x6f8a5963', '0x6f8a599d', '0x6f8a5b9d', '0x6f8a5bae', '0x6f8a5bbc', '0x6f8a5bca'], '0x6fbf1960': ['0x6f8a508a', '0x6f8a50aa', '0x6f8a5c02'], '0x6fbf1968': ['0x6f0198e4'], '0x6fbf196c': ['0x6f019904']}
CONSTS = {'0x6fb593d8': ['9a99993e', '0.30000001192092896'], '0x6fb5940c': ['6666663f', '0.8999999761581421'], '0x6fb5943c': ['35fa8e3c', '0.01745329238474369'], '0x6fbb81d4': ['UNMAPPED-BSS', None], '0x6fbb81dc': ['UNMAPPED-BSS', None], '0x6fbb828c': ['UNMAPPED-BSS', None], '0x6fbf1928': ['UNMAPPED-BSS', None], '0x6fbf192c': ['UNMAPPED-BSS', None], '0x6fbf1944': ['UNMAPPED-BSS', None]}
STRINGS = {'0x6f951b14': 'Misc', '0x6f951f34': 'MaxHeroLevel', '0x6f951f44': 'MaxUnitLevel', '0x6f995ae0': 'RootAngle'}
SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
KNOWN = {'0x6f0310b0': '0x6f0310cc', '0x6f039860': '0x6f03986f', '0x6f03ee40': '0x6f03eebc', '0x6f045f20': '0x6f045f75', '0x6f046390': '0x6f046407', '0x6f0527e0': '0x6f0528ab', '0x6f052f30': '0x6f052f79', '0x6f1c4fe0': '0x6f1c5010', '0x6f1c5010': '0x6f1c5031', '0x6f34d500': '0x6f34d850', '0x6f34d850': '0x6f34d867', '0x6f41e160': '0x6f41e168', '0x6f46f440': '0x6f46f56c', '0x6f475eb0': '0x6f4763ec', '0x6f4768c0': '0x6f476aad', '0x6f476cc0': '0x6f476f7b', '0x6f477a50': '0x6f477e44', '0x6f477ee0': '0x6f477fa7', '0x6f4782c0': '0x6f478458', '0x6f4799e0': '0x6f479a45', '0x6f479a60': '0x6f479aed', '0x6f479c00': '0x6f479c4d', '0x6f47f380': '0x6f47f805', '0x6f47faf0': '0x6f47fb2f', '0x6f47fb50': '0x6f47fd7b', '0x6f47ff50': '0x6f4809fb', '0x6f480a00': '0x6f480c70', '0x6f480c70': '0x6f480ddc', '0x6f4f7b30': '0x6f4f7b36', '0x6f597800': '0x6f597896', '0x6f5a41e0': '0x6f5a4239', '0x6f5dd920': '0x6f5dd9f0', '0x6f5dd9f0': '0x6f5dda68', '0x6f5dda70': '0x6f5ddd36', '0x6f5e94a0': '0x6f5e9550', '0x6f5e9550': '0x6f5e956b', '0x6f62f7b0': '0x6f62f80f', '0x6f656a50': '0x6f656a71', '0x6f660a00': '0x6f660a27', '0x6f667100': '0x6f66717e', '0x6f667a20': '0x6f667a39', '0x6f672d60': '0x6f672fe8', '0x6f673b30': '0x6f673c24', '0x6f676ef0': '0x6f676ef3', '0x6f6776c0': '0x6f677716', '0x6f677d50': '0x6f677da7', '0x6f8a58c0': '0x6f8a5aab', '0x6f8a5ab0': '0x6f8a5bfa', '0x6f8aca10': '0x6f8ace4c'}


# ============ 槽站辅助（D/CB 指令映射＋形归类） ============
_IMAP = {}
for _tg in ("D", "CB"):
    for (a, hx, m, o) in decomp(BODY[_tg][0], BODY[_tg][2]):
        _IMAP.setdefault(int(a, 16), []).append((_tg, a, hx, m, o))


def _insn_at(va):
    best = None
    for ad in sorted(_IMAP):
        if ad <= va:
            best = ad
        else:
            break
    if best is None:
        return None
    for (tg, a, hx, m, o) in _IMAP[best]:
        if best <= va < best + len(hx) // 2:
            return (tg, a, hx, m, o)
    return None


def _form_of(insn, slot):
    if insn is None:
        return "OUT-OF-MAP"
    tg, a, hx, m, o = insn
    if (o.startswith("dword ptr [0x%x]" % slot) or o.startswith("word ptr [0x%x]" % slot) or
            o.startswith("byte ptr [0x%x]" % slot) or o.startswith("[0x%x]" % slot)):
        return "W" if m == "mov" else "RMW"
    if "[" not in o and ("0x%x" % slot) in o:
        return "ADDR"
    if ("0x%x" % slot) in o:
        return "R"
    return "OTHER:" + o



# ============ 自检（机器读数 live 重解 vs 钉值） ============
def fmt(v):
    return "0x%08x" % v


ck("P0.game_dll_sha256", SHA == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", SHA)

# -- 体级：walk 重解／边界元／sha／ret/call/icall 对拍 --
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
    ck("B.%s.rets" % _n, [(a, o) for (a, h, m, o) in _seq if m == "ret"] == [tuple(x) for x in RETS[_n]], str(RETS[_n]))
    ck("B.%s.calls" % _n, [(hex(s), m, hex(t)) for (s, m, t) in calls_in(_seq)] == [tuple(x) for x in CALLS[_n]],
       str(CALLS[_n]))
    _ic = [(a, m, o) for (a, h, m, o) in _seq if m == "call" and not o.startswith("0x")]
    ck("B.%s.icalls" % _n, [tuple(x) for x in _ic] == [tuple(x) for x in ICALLS[_n]], str(_ic))

# -- SEQ 全录九体：定窗解码逐元组对拍 --
for _n, _tuples in SEQ.items():
    _e = BODY[_n][0]
    _got = [(a, hx, m, o) for (a, hx, m, o) in decomp(_e, BODY[_n][2])]
    _exp = [tuple(x) for x in _tuples]
    _d = next((str((x, y)) for x, y in zip(_got, _exp) if x != y), None)
    ck("SEQ.%s" % _n, _got == _exp, "diff=%s n=%d/%d" % (_d, len(_got), len(_exp)))

# -- census（十二体＋M1）＋M1 站表摘要 --
for _n, _st in CENSUS.items():
    _e = M1_ENTRY if _n == "M1" else BODY[_n][0]
    _live, _dw = census(_e)
    _livef = [(fmt(a), k) for (a, k) in _live]
    ck("CENSUS.%s" % _n, _livef == [tuple(x) for x in _st], "n=%d vs %d" % (len(_livef), len(_st)))
_m1digest = hashlib.sha256((",".join("%x:%s" % (int(a, 16), k) for (a, k) in CENSUS["M1"])).encode()).hexdigest()
ck("CENSUS.M1.digest", _m1digest == M1_DIGEST, _m1digest)

# -- M1 containment live 重解（通道 A/B 与 cont18 同规则） --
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


def _host_known(station):
    for _a, _b in KNOWN.items():
        _ai, _bi = int(_a, 16), int(_b, 16)
        if _ai <= station < _bi:
            if station in BOUND[_ai]:
                return _ai, _bi
            return _ai, _bi, "NOT-ON-BOUNDARY"
    return None


def _host_walk(station):
    global walk
    walk = _wcache
    try:
        h = host_of2(station, None)
    finally:
        walk = _ORIG
    if h is None:
        return None
    nj = " ".join(h.get("notes") or [])
    fl = []
    if h["kind"] in ("bad_decode", "hit_cc") or "indirect jmp" in nj:
        fl.append("IND")
    if "UNCONFIRMED" in (h.get("pre") or ""):
        fl.append("UNCONF")
    if "CROSSES-SEAM" in (h.get("pre") or ""):
        fl.append("SEAM")
    return h["host"], h["end"], h["cnt"], h["sha"][:16], h["how"], h.get("pre"), h["kind"], fl


_cls = {c: 0 for c in ("AGREE", "DIFFER", "WALK-ONLY", "KNOWN-ONLY", "NONE")}
_flg = {f: 0 for f in ("UNCONF", "SEAM", "IND")}
_live_hosts = {}
for (_st, _kind, _cls_pin, _known_pin, _walk_pin) in M1_ROWS:
    _si = int(_st, 16)
    hk = _host_known(_si)
    hw = _host_walk(_si)
    _hk = hk[0] if hk else None
    _hw = hw[0] if hw else None
    c = ("AGREE" if (_hk is not None and _hw is not None and _hk == _hw) else
         ("DIFFER" if (_hk is not None and _hw is not None) else
          ("KNOWN-ONLY" if _hk is not None else ("WALK-ONLY" if _hw is not None else "NONE"))))
    _cls[c] += 1
    ck("M1.%s.cls" % _st, c == _cls_pin, "%s vs %s" % (c, _cls_pin))
    if _known_pin is None:
        ck("M1.%s.known-none" % _st, hk is None, "live=%s" % (hk,))
    else:
        ck("M1.%s.known" % _st, hk is not None and fmt(hk[0]) == _known_pin[0] and fmt(hk[1]) == _known_pin[1],
           "live=%s pin=%s" % (hk, _known_pin))
    if hw is not None:
        for f in _flg:
            if f in hw[7]:
                _flg[f] += 1
        ck("M1.%s.walk" % _st, (fmt(hw[0]), fmt(hw[1]), hw[3], tuple(hw[7])) ==
           (_walk_pin[0], _walk_pin[1], _walk_pin[3], tuple(_walk_pin[7])),
           "live=(%s,%s,%s,%s) pin=%s" % (fmt(hw[0]), fmt(hw[1]), hw[3], hw[7], _walk_pin))
        _live_hosts[fmt(hw[0])] = _live_hosts.get(fmt(hw[0]), 0) + 1
ck("M1.cls_counts", _cls == M1_CLS, "%s vs %s" % (_cls, M1_CLS))
ck("M1.flag_counts", _flg == M1_FLAGS, "%s vs %s" % (_flg, M1_FLAGS))
ck("M1.unique_hosts", len(_live_hosts) == len(M1_HOSTS), "%d vs %d" % (len(_live_hosts), len(M1_HOSTS)))
ck("M1.host_set", set(_live_hosts) == set(M1_HOSTS), "set-diff %s" % (set(_live_hosts) ^ set(M1_HOSTS)))
_pin_hosts = {}
for (_st, _kind, _c, _kp, _wp) in M1_ROWS:
    if _wp is not None:
        _pin_hosts[_wp[0]] = _pin_hosts.get(_wp[0], 0) + 1
for _h, _n in _pin_hosts.items():
    ck("M1.hostcnt.%s" % _h, M1_HOSTS[_h][3] == _n, "%d vs %d" % (M1_HOSTS[_h][3], _n))
ck("M1.flag_lines", sum(1 for r in M1_ROWS if r[4] is not None and r[4][7]) == len(FLAGGED), "")
ck("M1.agree_lines", sum(1 for r in M1_ROWS if r[3] is not None and r[2] == "AGREE") == len(AGREE), "")

# -- 七体 caller 站宿主（live 对拍） --
for _n, _rows in BCALLS.items():
    for (_st, _kind, _host, _hend) in _rows:
        _si = int(_st, 16)
        hw = _host_walk(_si)
        ck("BC.%s.%s" % (_n, _st), hw is not None and fmt(hw[0]) == _host and fmt(hw[1]) == _hend,
           "live=%s" % (fmt(hw[0]) if hw else None))

# -- 槽站：全镜像 dword 扫描 live 对拍＋宿主限制 {D, CB}＋IMM 盲区恒等 --
for _slot, (_tot, _rows) in SLOTS.items():
    _vi = int(_slot, 16)
    _pat = struct.pack("<I", _vi)
    _hits = []
    for (_nm, _sva, _vs, _r0, _rs) in SECS:
        if _r0 == 0 or _rs == 0:
            continue
        blob = DATA[_r0:_r0 + _rs]
        j = 0
        while True:
            j = blob.find(_pat, j)
            if j < 0:
                break
            _hits.append(_sva + j)
            j += 1
    ck("SLOT.%s.total" % _slot, len(_hits) == _tot, "%d vs %d" % (len(_hits), _tot))
    ck("SLOT.%s.vas" % _slot, [fmt(v) for v in _hits] == [r[0] for r in _rows], "misaligned")
    for v, (_va, _sec, _form, _host, _istart, _itxt) in zip(_hits, _rows):
        ins = _insn_at(v)
        ck("SLOT.%s.%x.insn" % (_slot, v), ins is not None and ins[1] == _istart and
           (ins[3] + "|" + ins[4]) == _itxt and ins[0] == _host, "live=%s pin=%s|%s" % (ins, _istart, _itxt))
        ck("SLOT.%s.%x.form" % (_slot, v), _form_of(ins, _vi) == _form, str(_form_of(ins, _vi)))
        ck("SLOT.%s.%x.host" % (_slot, v), _host in ("D", "CB"), _host)

_tb = DATA[TEXT[3]:TEXT[3] + min(TEXT[2], len(DATA) - TEXT[3])]
_imm = []
for _off in range(0x6FBF1900, 0x6FBF1970):
    _pat = struct.pack("<I", _off)
    i = 0
    while True:
        i = _tb.find(_pat, i)
        if i < 0:
            break
        _imm.append((TEXT_VA + i, _off))
        i += 1
ck("IMM.total", len(_imm) == IMM_TOTAL, "%d vs %d" % (len(_imm), IMM_TOTAL))
ck("IMM.nval", len(set(v for (_a, v) in _imm)) == IMM_NVAL, str(len(set(v for (_a, v) in _imm))))
_byv = {}
for (_a, v) in _imm:
    _byv.setdefault("0x%08x" % v, []).append(fmt(_a))
ck("IMM.byval", _byv == dict(IMM_BYVAL), "byval mismatch")
for _slot in ("0x6fbf1954", "0x6fbf1958", "0x6fbf195c"):
    ck("IMM.%s.eq-dword" % _slot, sorted(_byv.get(_slot, [])) == sorted(r[0] for r in SLOTS[_slot][1]), "imm!=dword")

# -- 静态常量／BSS／串锚 --
for _va, (_hx, _fv) in CONSTS.items():
    _b = raw(int(_va, 16), 4)
    if _hx == "UNMAPPED-BSS":
        ck("CONST.%s.unmapped" % _va, _b is None, "mapped")
    else:
        ck("CONST.%s.bytes" % _va, _b is not None and _b.hex() == _hx, str(_b.hex() if _b else None))
for _va, _s in STRINGS.items():
    _b = raw(int(_va, 16), len(_s) + 1) or b""
    ck("STR.%s" % _va, _b == (_s + chr(0)).encode("ascii"), repr(_b))

# -- D/CB/CTXGET 既档 sha 逐字节（R549/R554 钉值复验） --
ck("REP.D.sha", BODY["D"][4] == "7df4168b59b9b96fd87249331eef444983dac1c6526cd95f643508559bd7b035", BODY["D"][4])
ck("REP.CB.sha", BODY["CB"][4] == "7c0fd2bfa84fae5787e90e0328714b6f2f8a88b2f1964ae6006d7c94e1155c35", BODY["CB"][4])
ck("REP.CTXGET.sha", BODY["CTXGET"][4] == "396e2daefbc2cc62d406a4b29de4e69ac7f99318835e606406dd11bbfaee4c23", BODY["CTXGET"][4])

# -- join 分类计数 --
_jc = {}
for _h, _c in HOSTCLS.items():
    _jc[_c] = _jc.get(_c, 0) + 1
ck("JOIN.zero_count", _jc.get("zero", 0) == len(ZERO_HOSTS), str(_jc))
ck("JOIN.cls_total", sum(_jc.values()) == len(M1_HOSTS), str(_jc))


def build_summary():
    Ls = []
    Ls.append("# BATTLE-CARRY18-EV 摘要（battle 台账 R555·零桥 capstone PE 直读·机械生成）")
    Ls.append("# 源数据：Game.dll sha256=%s" % SHA)
    Ls.append("# 面：R554 沿留⑤二级 callee own-body SEQ 全录五件＋M1 caller containment 937 站＋沿留⑥ D 三累加器读写方普查＋REL1/REL2 关系判定 ABI")
    Ls.append("# 计数：体 12（SEQ 全录 9 体 %d 条）＋复钉 3＋containment M1 937 站＋七体 caller 站 %d＋槽站 17＋旗标行 %d" % (
        sum(len(v) for v in SEQ.values()),
        sum(len(v) for v in BCALLS.values()), len(FLAGGED)))
    for s in (SUM_CAL1, SUM_CAL2, SUM_CAL3, SUM_CAL4, SUM_CTOR, SUM_REL1, SUM_REL2,
              SUM_RELCAL, SUM_M1CONT, SUM_DACC, SUM_SLOTS, SUM_JOIN, SUM_STR):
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
