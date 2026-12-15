# probe_prefs_fill_ev.py v1 — PREFS-FILL-EV 数据核 [CSaveGame+0x3f0/+0x3f4] 填充写方取证窗
#   （menu 台账 R424·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（menu 台账 R423 沿留①＝R420 增补 O 沿留①：[核+0x3f0]/[+0x3f4] 填充写方＝写站定位）：
#   ① 填充主链（disp8 带基形）：slot15 尾段 0x6f22ff8e → FUN_6f2834c0(装载+校验薄壳·ecx=核+0x3ec 带,
#      edx=[ebp-0x114c] apply 缓冲) → FUN_6f842fd0(应用驱动·u16 头+迭代器 vt 0x6f95211c) →
#      FUN_6f841960(逐记录应用体·[带+4] count 写站 0x6f8419c9/清零支三站/尾段三字段通道) →
#      FUN_6f230010(带重建核·[带+0]=count 站 0x6f23002c/[带+8]=新 base 站 0x6f230033/min 拷贝)；
#   ② 转换与搬运：slot15 旧 7B/新 8B→9B 转换入栈上 staging 集 [ebp-0x1174]（FUN_6f2300b0 两站
#      0x6f22fd0a/0x6f22fdd3 预分配）→ FUN_6f2834b0(jmp 6f842cd0 搬运体·序列化器上界 0x80·
#      word 头+memcpy) → apply 缓冲 [ebp-0x114c] → 释放转换 blob（键 0x6fb8278c）；
#   ③ 全图 disp32 写站普查（写形白名单＋sweep 边界规则）：0x3fd 全图零站；核侧唯 init/清零 6 站
#      （ctor FUN_6f1bb0f0 0x6f1bb150/15a/164＋FUN_6f1bab90 0x6f1bae07/11/1b·值全 0）＝
#      填充真值 disp32 形全图零命中（R420 段位普查 0x6f28/29/2d 升全图）；
#   ④ 核带 accessor 面：取址体形 0x6f1c3440（7B lea eax,[ecx+0x3ec]; ret·E8 零 caller）、
#      析构清理体 FUN_6f1bd940（+0x40c/+0x418/+0x424 三子对象 join O1·[核+0x3f4] blob 释放键
#      0x6fb8278c·32 caller 首站 slot4 join）、异类对 FUN_6f1c35b0/FUN_6f1ce010（[0x6fbe4238]
#      族·非核）、init 体 FUN_6f1bab90（+0x3ec/+0x3f0/+0x3f4 清零·caller 恰 2）；
#   ⑤ GS 带第二装载通道 join：FUN_6f284d80（GS 方法集·E8 零 caller·栈集三清→staging=arg+0x14→
#      FUN_6f2834c0→FUN_6f286bd0 拷带→散字段三写站 0x6f284e19/20/27）＋FUN_6f1c2330 双站链
#      （staging=this+0x33c→栈集→NGS getter→FUN_6f281ec0）＋FUN_6f286bd0 带+0=count 写站。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_prefs_fill_ev.py [--write|--check]
import argparse
import hashlib
import os
import re
import struct
import sys

import capstone
from capstone.x86 import X86_OP_MEM, X86_INS_LEA

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "prefs-fill-ev.txt")

EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


D, SECS = load_pe(GAME_DLL)


def va2off(va):
    for _, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在节内" % va)


def bb(va, n):
    return D[va2off(va):va2off(va) + n]


def h(b):
    return b.hex()


def u32(va):
    return struct.unpack("<I", bb(va, 4))[0]


def rel32_target(site):
    return site + 5 + struct.unpack("<i", bb(site + 1, 4))[0]


# .text 全像（口径与 cells.Img 一致：tn=min(vsize,rsize)）
_TVA = _TRAW = _TN = None
for _n, _sva, _vs, _raw, _rs in SECS:
    if _n == ".text":
        _TVA, _TRAW, _TN = _sva, _raw, min(_vs, _rs)
TVA, TRAW, TN = _TVA, _TRAW, _TN

traw = D[TRAW:TRAW + TN]


def e8_callers(target):
    out = []
    i = traw.find(b"\xe8")
    while i >= 0:
        if i + 5 <= TN:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
        i = traw.find(b"\xe8", i + 1)
    return sorted(out)


# 锚点与调用目标集合（cells.Img 同口径·VA 单位）
ANCHOR_VAS = set()
if traw[:1] != b"\xcc":
    ANCHOR_VAS.add(TVA)
for _m in re.finditer(rb"(?<=\xcc)[^\xcc]", traw):
    ANCHOR_VAS.add(TVA + _m.start())
CALL_TARGETS = set()
_i = traw.find(b"\xe8")
while _i >= 0:
    if _i + 5 <= TN:
        CALL_TARGETS.add(TVA + _i + 5 + struct.unpack_from("<i", traw, _i + 1)[0])
    _i = traw.find(b"\xe8", _i + 1)

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md_detail = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md_detail.detail = True


def _direct_tgt_va(ins):
    if (ins.mnemonic == "call" or ins.mnemonic[:1] == "j") \
            and re.fullmatch(r"0x[0-9a-f]+", ins.op_str):
        return int(ins.op_str, 16)
    return None


def func_end(fn_start):
    """体末文件偏移（cells.func_range 同规则）。"""
    pos = va2off(fn_start)
    limit = min(pos + 0x20000, TRAW + TN)
    bmax = -1
    end = None
    n = 0
    while pos < limit and n < 40000:
        if D[pos] == 0xCC:
            break
        ins = next(iter(md.disasm(D[pos:pos + 16], TVA + (pos - TRAW))), None)
        if ins is None:
            break
        nxt = ins.address + ins.size
        pos += ins.size
        n += 1
        mn = ins.mnemonic
        tgt = _direct_tgt_va(ins)
        if (mn == "ret" or mn == "jmp") and bmax < nxt:
            end = pos
            break
        if tgt is not None and mn.startswith("j"):
            internal = mn != "jmp" or (tgt not in CALL_TARGETS and tgt not in ANCHOR_VAS)
            if internal and tgt > bmax:
                bmax = tgt
    if end is None:
        end = pos
    return end


def end_va(fn_start):
    return TVA + (func_end(fn_start) - TRAW)


WRITE_MN = {"mov", "add", "or", "adc", "sbb", "and", "sub", "xor", "inc", "dec",
            "neg", "not", "shl", "shr", "sar", "rol", "ror", "xchg",
            "movq", "movd", "movups", "movss", "movsd", "pxor", "xorps"}


def linear_scan(fn_start, fn_end, disps=None):
    """线性解码 [fn_start,fn_end)：返回 (含目标 disp 指令表, 全 mem 写指令表)。"""
    key_ins, writes = [], []
    va = fn_start
    while va < fn_end:
        o = va2off(va)
        if o is None or D[o] == 0xCC:
            break
        ins = next(iter(md_detail.disasm(D[o:o + 16], va)), None)
        if ins is None:
            break
        txt = ins.mnemonic + " " + ins.op_str
        if disps:
            for d in disps:
                if ("0x%x" % d) in txt:
                    key_ins.append((ins.address, txt))
                    break
        if ins.operands and ins.operands[0].type == X86_OP_MEM \
                and ins.mnemonic in WRITE_MN:
            d = ins.operands[0].mem.disp
            if disps is None or d in disps:
                writes.append((ins.address, txt))
        va += ins.size
    return key_ins, writes


# ---------------------------------------------------------------- 常量
FN_S15 = 0x6F22FB40
FN_2834C0 = 0x6F2834C0
FN_842FD0 = 0x6F842FD0
FN_841960 = 0x6F841960
FN_230010 = 0x6F230010
FN_2300B0 = 0x6F2300B0
FN_2834B0 = 0x6F2834B0
FN_842CD0 = 0x6F842CD0
FN_284D80 = 0x6F284D80
FN_1C2330 = 0x6F1C2330
FN_286BD0 = 0x6F286BD0
FN_1C3440 = 0x6F1C3440
FN_1BD940 = 0x6F1BD940
FN_1C35B0 = 0x6F1C35B0
FN_1CE010 = 0x6F1CE010
FN_1BAB90 = 0x6F1BAB90


# ---------------------------------------------------------------- §0
def sec0():
    p("\n## §0 目标身份锚")
    w = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    g = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    chk("S0.war3_sha", w == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % w)
    chk("S0.game_sha", g == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % g)


# ---------------------------------------------------------------- §1 slot15
def sec1():
    p("\n## §1 slot15＝存档流装载注册体（尾段＝填充发起站·全体 disp 写站零）")
    ev = end_va(FN_S15)
    chk("S1.s15_end", ev == 0x6F22FFCC, "体末=0x6f22ffcc（ret 4）")
    chk("S1.lea_band", h(bb(0x6F22FF80, 6)) == "8d8fec030000",
        "站 0x6f22ff80 lea ecx,[edi+0x3ec]＝核带带基（edi=this=核）")
    chk("S1.lea_buf", h(bb(0x6F22FF88, 6)) == "8d95b4eeffff",
        "站 0x6f22ff88 lea edx,[ebp-0x114c]＝apply 缓冲（§6 搬运产物）")
    chk("S1.call_2834c0", rel32_target(0x6F22FF8E) == FN_2834C0,
        "站 0x6f22ff8e call FUN_6f2834c0＝装载+校验薄壳（ecx=带·edx=缓冲）")
    chk("S1.mov400", h(bb(0x6F22FF9B, 10)) == "c7870004000001000000",
        "站 0x6f22ff9b mov dword [edi+0x400],1＝装载完成旗（R420 O2 复钉）")
    ki, wr = linear_scan(FN_S15, ev, {0x3EC, 0x3F0, 0x3F4, 0x3FD, 0x400})
    kaddrs = sorted(a for a, _ in ki)
    chk("S1.key_ins", kaddrs == [0x6F22FF80, 0x6F22FF9B],
        "全体关键指令恰 2 站 {0x6f22ff80,0x6f22ff9b}（实得 %s）" % [hex(a) for a in kaddrs])
    band_writes = [a for a, _ in wr if "0x3ec" in _ or "0x3f0" in _ or "0x3f4" in _ or "0x3fd" in _]
    chk("S1.zero_disp_writes", band_writes == [],
        "slot15 全体 [核+0x3ec..0x3fd] disp32 写站恰 0＝填充不经本体内联 disp32（R420 负结论本体级坐实）")


# ---------------------------------------------------------------- §2 薄壳
def sec2():
    p("\n## §2 FUN_6f2834c0＝装载+校验薄壳（842fd0 单呼＋校验读站复钉）")
    chk("S2.head", h(bb(0x6F2834C0, 3)) == "568bf1", "push esi; mov esi,ecx（esi=带基）")
    chk("S2.call_842fd0", rel32_target(0x6F2834C3) == FN_842FD0,
        "站 0x6f2834c3 call FUN_6f842fd0（装载驱动·ecx=带·edx=缓冲转发）")
    chk("S2.fail_ret", h(bb(0x6F2834C8, 6)) == "85c0750433c0",
        "test eax,eax; jne +4; xor eax,eax＝装载失败返 0 面")
    chk("S2.count_read", h(bb(0x6F2834D0, 3)) == "8b5604",
        "mov edx,[esi+4]＝count 读（R420 O2 复钉·[核+0x3f0]）")
    chk("S2.cap_read", h(bb(0x6F2834D7, 4)) == "0fb64611",
        "movzx eax,byte [esi+0x11]＝cap 读（复钉·[核+0x3fd]）")
    chk("S2.cmp_ja", h(bb(0x6F2834DB, 4)) == "3bc277ed",
        "cmp eax,edx; ja＝count≤cap 上界校验（R423 定谳⑤ join 复钉）")
    chk("S2.base_read", h(bb(0x6F2834E0, 3)) == "8b7e08",
        "mov edi,[esi+8]＝base 读（复钉·[核+0x3f4]）")
    _, wr = linear_scan(FN_2834C0, end_va(FN_2834C0))
    chk("S2.zero_writes", wr == [],
        "薄壳全体 mem 写指令恰 0（127B 纯读校验·装载委派 842fd0；实得 %s）" % wr)
    cs = e8_callers(FN_2834C0)
    chk("S2.callers", cs == [0x6F1C2454, 0x6F1CAE47, 0x6F22FF8E, 0x6F2803EA, 0x6F28071B, 0x6F284DEF],
        "E8 caller 恰 6 站（slot15=核带/0x6f28 系 4 站=栈集装载/0x6f1c 系 1 站）")


# ---------------------------------------------------------------- §3 驱动
def sec3():
    p("\n## §3 FUN_6f842fd0＝记录块应用驱动（u16 头+迭代器构造+单呼链）")
    chk("S3.u16", h(bb(0x6F842FF7, 3)) == "0fb732", "movzx esi,word [edx]＝缓冲头 u16 记录数")
    chk("S3.lea_recs", h(bb(0x6F842FFA, 3)) == "8d4202", "lea eax,[edx+2]＝记录串基")
    chk("S3.iter_vt", h(bb(0x6F842FFD, 10)) == "c745dc1c21956f8945e0",
        "[ebp-0x24]=0x6f95211c（迭代器 vt·R420 O4 join）＋[ebp-0x20]=记录基")
    chk("S3.sentinel", h(bb(0x6F84300E, 7)) == "c745e8ffffffff",
        "[ebp-0x18]=-1＝哨兵（R420 O4 哨兵 join）")
    chk("S3.fwd", h(bb(0x6F84301F, 2)) == "8bd1", "mov edx,ecx＝带基转发（edx=驱动入参）")
    chk("S3.call_841960", h(bb(0x6F843028, 4)) == "8d4ddce8"
        and rel32_target(0x6F84302B) == FN_841960,
        "lea ecx,[ebp-0x24]（迭代器）→call FUN_6f841960（ecx=迭代器·edx=带）")
    chk("S3.sete", h(bb(0x6F843035, 3)) == "3b45ec" and h(bb(0x6F84303F, 3)) == "0f94c3",
        "cmp eax,[ebp-0x14]（done vs total）→sete bl＝全部应用完判定")
    cs = e8_callers(FN_842FD0)
    chk("S3.callers", cs == [0x6F2834C3], "E8 caller 恰 1 站 0x6f2834c3（薄壳单呼）")


# ---------------------------------------------------------------- §4 应用体
def sec4():
    p("\n## §4 FUN_6f841960＝逐记录应用体（带 disp8 写站全形）")
    chk("S4.regs", h(bb(0x6F84196E, 4)) == "8bf28bf9", "mov esi,edx（带）mov edi,ecx（迭代器）")
    chk("S4.cnt_gate", h(bb(0x6F84197A, 8)) == "3c100f8391000000",
        "cmp al,0x10; jae＝记录数上界 0x10 门（越界支 0x6f841a13）")
    chk("S4.eq_early", h(bb(0x6F841986, 5)) == "3b5e047441",
        "cmp ebx,[esi+4]; je＝新 count==带 count 相等早退")
    chk("S4.zero_branch", h(bb(0x6F84198B, 4)) == "84c0752f",
        "test al,al; jne＝al==0 清零支分派")
    chk("S4.clr_readbase", h(bb(0x6F84198F, 3)) == "8b4e08", "mov ecx,[esi+8]＝旧 base 读（清零支）")
    chk("S4.clr_key", h(bb(0x6F841998, 7)) == "6afe688c27b86f"
        and rel32_target(0x6F8419A0) == 0x6F1205CE,
        "push -2; push 0x6fb8278c→call Ordinal_402＝旧 blob 释放（键 join）")
    chk("S4.clr_band0", h(bb(0x6F8419A8, 6)) == "c70600000000",
        "mov dword [esi],0＝[带+0] 清零站（[核+0x3ec]）")
    chk("S4.clr_band4", h(bb(0x6F8419AE, 7)) == "c7460400000000",
        "mov dword [esi+4],0＝[带+4] 清零站（**[核+0x3f0] count 清零支写站**）")
    chk("S4.clr_band8", h(bb(0x6F8419B5, 7)) == "c7460800000000",
        "mov dword [esi+8],0＝[带+8] 清零站（**[核+0x3f4] base 清零支写站**）")
    chk("S4.reb_call", h(bb(0x6F8419BE, 5)) == "538bcee84a"
        and rel32_target(0x6F8419C1) == FN_230010,
        "push ebx（新 count）→mov ecx,esi（带）→call FUN_6f230010＝带重建核")
    chk("S4.reb_band4", h(bb(0x6F8419C9, 3)) == "895e04",
        "mov [esi+4],ebx＝**[带+4]=新 count 主写站（[核+0x3f0] 填充写站）**")
    chk("S4.loop_lea", h(bb(0x6F8419D7, 3)) == "8d14c0",
        "lea edx,[eax+eax*8]＝记录下标×9（SIB C0）")
    chk("S4.loop_base", h(bb(0x6F8419DA, 3)) == "035608",
        "add edx,[esi+8]＝&带记录[i]（edx=逐记录应用体入参）")
    chk("S4.rec_call", rel32_target(0x6F8419DD) == 0x6F841AB0,
        "call FUN_6f841ab0＝逐记录 9B 写体（6f841a30 +0..6 逐字节/6f841a90 +7/6f841ab0 +8 经 6f04d3b0 原语）")
    chk("S4.tail_c", h(bb(0x6F8419E9, 3)) == "8d460c" and rel32_target(0x6F8419EF) == 0x6F04D4F0,
        "lea eax,[esi+0xc]→6f04d4f0＝[带+0xc]（dword）迭代器尾段读入")
    chk("S4.tail_10", h(bb(0x6F8419F4, 3)) == "8d4610" and rel32_target(0x6F8419FA) == 0x6F04D3B0,
        "lea eax,[esi+0x10]→6f04d3b0＝[带+0x10]（byte）读入")
    chk("S4.tail_11", h(bb(0x6F8419FF, 3)) == "8d4611" and rel32_target(0x6F841A05) == 0x6F04D3B0,
        "lea eax,[esi+0x11]→6f04d3b0＝**[带+0x11] cap 写通道（[核+0x3fd] 填充写站）**")
    cs = e8_callers(FN_841960)
    chk("S4.callers", cs == [0x6F84302B], "E8 caller 恰 1 站 0x6f84302b（驱动单呼）")


# ---------------------------------------------------------------- §5 重建核
def sec5():
    p("\n## §5 FUN_6f230010＝带重建核（[带+0]=count/[带+8]=新 base·min 拷贝）")
    chk("S5.movedi_lea9", h(bb(0x6F23001D, 5)) == "8bf98d34c0",
        "mov edi,ecx（带）＋lea esi,[eax+eax*8]＝new_count×9（SIB C0）")
    chk("S5.key", h(bb(0x6F230022, 5)) == "688c27b86f", "push 0x6fb8278c＝Ordinal_402 注册键")
    chk("S5.oldbase", h(bb(0x6F230028, 3)) == "8b5f08", "mov ebx,[edi+8]＝旧 base")
    chk("S5.band0", h(bb(0x6F23002C, 2)) == "8907",
        "mov dword [edi],eax＝**[带+0]=new_count 写站（[核+0x3ec]）**")
    chk("S5.thunk1", rel32_target(0x6F23002E) == 0x6F12062E,
        "call 0x6f12062e＝Ordinal_402 重分配 thunk1")
    chk("S5.band8", h(bb(0x6F230033, 3)) == "894708",
        "mov [edi+8],eax＝**[带+8]=新 base 主写站（[核+0x3f4] 填充写站）**")
    chk("S5.thunk2_fb", rel32_target(0x6F230043) == 0x6F120628
        and h(bb(0x6F230048, 3)) == "894708",
        "回退支 call 0x6f120628（Ordinal_401）→mov [edi+8],eax＝base 回退写站")
    chk("S5.mincopy", h(bb(0x6F23004F, 12)) == "8b77043975080f42750885f6",
        "mov esi,[edi+4]（旧 count）＋cmp [ebp+8],esi＋cmovb esi＝min(new,old) 保留拷贝（R423 join 复钉）")
    chk("S5.step9", h(bb(0x6F230077, 3)) == "83c009", "add eax,9＝9B/记录步进")
    cs = e8_callers(FN_230010)
    chk("S5.callers", cs == [0x6F2300F3, 0x6F282B9E, 0x6F8419C1],
        "E8 caller 恰 3 站（0x6f282b9e=REBUILD R423 join/0x6f8419c1=本窗主链/0x6f2300f3=2300b0）")


# ---------------------------------------------------------------- §6 转换与搬运
def sec6():
    p("\n## §6 转换 staging＋搬运链（FUN_6f2300b0→2834b0→842cd0→apply 缓冲）")
    chk("S6.2300b0_eq", h(bb(0x6F2300BA, 3)) == "3b7e04",
        "cmp edi,[esi+4]＝新 count 相等早退（count setter 形）")
    chk("S6.2300b0_zero", h(bb(0x6F2300D9, 20)) ==
        "c70600000000c7460400000000c7460800000000",
        "edi==0 支三清 {+0,+4,+8}（Ordinal_402 释放后）")
    chk("S6.2300b0_cnt", h(bb(0x6F2300F8, 3)) == "897e04",
        "mov [esi+4],edi＝重建支 count 写站")
    chk("S6.s15_stg1", h(bb(0x6F22FD03, 6)) == "8d8d8ceeffff"
        and rel32_target(0x6F22FD0A) == FN_2300B0,
        "站 0x6f22fd0a：lea ecx,[ebp-0x1174]（旧格式 staging 集）→call FUN_6f2300b0（预分配）")
    chk("S6.s15_stg2", rel32_target(0x6F22FDD3) == FN_2300B0,
        "站 0x6f22fdd3：同 staging 集→FUN_6f2300b0（新格式 8B→9B 预分配·ecx 同 [ebp-0x1174]）")
    cs = e8_callers(FN_2300B0)
    chk("S6.2300b0_callers", cs == [0x6F22FD0A, 0x6F22FDD3, 0x6F280815],
        "E8 caller 恰 3 站（slot15 两站＋FUN_6f280690 一站·均 staging 集非带）")
    chk("S6.thunk2834b0", h(bb(0x6F2834B0, 1)) == "e9" and rel32_target(0x6F2834B0) == FN_842CD0,
        "FUN_6f2834b0＝5B jmp thunk→FUN_6f842cd0（搬运体本体·E8 caller 0 站）")
    chk("S6.ser_vt", h(bb(0x6F842D47, 10)) == "c78558ffffff8870a66f",
        "[ebp-0xa8]=0x6fa67088＝序列化器对象（.data 槽分发形）")
    chk("S6.ser_call", rel32_target(0x6F842D74) == 0x6F841D60,
        "call FUN_6f841d60＝staging 集内容收集体")
    chk("S6.bound", h(bb(0x6F842D79, 10)) == "81bd68ffffff80000000",
        "cmp dword [ebp-0x98],0x80＝序列化尺寸上界 128B 门")
    chk("S6.word_head", h(bb(0x6F842DAA, 3)) == "668907",
        "mov word [edi],ax＝apply 缓冲头 u16 记录数（§3 0x6f842ff7 解析形对合）")
    chk("S6.memcpy", h(bb(0x6F842DB7, 3)) == "8d4702" and rel32_target(0x6F842DBB) == 0x6F771A66
        and h(bb(0x6F842DC0, 3)) == "83c40c",
        "lea eax,[edi+2]→call 0x6f771a66（memcpy）→add esp,0xc＝记录串搬运（cdecl 3 参）")
    chk("S6.s15_xfer", h(bb(0x6F22FE6C, 6)) == "8d958ceeffff"
        and h(bb(0x6F22FE72, 6)) == "8d8db4eeffff" and rel32_target(0x6F22FE78) == FN_2834B0,
        "slot15 站 0x6f22fe6c-fe78：lea edx,[ebp-0x1174]（转换 staging）→lea ecx,[ebp-0x114c]"
        "（apply 缓冲）→call FUN_6f2834b0＝搬运")
    chk("S6.s15_free", h(bb(0x6F22FE7D, 6)) == "8b8594eeffff"
        and h(bb(0x6F22FE8B, 5)) == "688c27b86f" and rel32_target(0x6F22FE91) == 0x6F1205CE,
        "搬运后读 [ebp-0x116c]（staging base）→Ordinal_402(0x6fb8278c) 释放转换 blob")
    chk("S6.s15_sentinel", h(bb(0x6F22FE96, 7)) == "83bd78eeffffff"
        and h(bb(0x6F22FEA4, 10)) == "c7856ceeffff1c21956f",
        "cmp [ebp-0x1188],-1（旧迭代器哨兵·R420 O4 join）＋[ebp-0x1194]=0x6f95211c（dtor 相）")


# ---------------------------------------------------------------- §7 accessor 面
def sec7():
    p("\n## §7 核带 accessor 面（取址体形/析构清理体/异类对/init 体）")
    chk("S7.getter", h(bb(0x6F1C3440, 7)) == "8d81ec030000c3",
        "0x6f1c3440＝7B lea eax,[ecx+0x3ec]; ret＝核带取址体形（GS 带取址体 FUN_6f287280 同构）")
    chk("S7.getter_callers", e8_callers(FN_1C3440) == [],
        "0x6f1c3440 E8 caller 恰 0 站（死码或虚表通道·登记）")
    chk("S7.dt_sub424", h(bb(0x6F1BD969, 6)) == "8d8e24040000",
        "FUN_6f1bd940 lea ecx,[esi+0x424]＝子对象 3（O1 join）")
    chk("S7.dt_sub418", h(bb(0x6F1BD97B, 6)) == "8d8e18040000",
        "lea ecx,[esi+0x418]＝子对象 2（O1 join）")
    chk("S7.dt_sub40c", h(bb(0x6F1BD98A, 6)) == "8d8e0c040000",
        "lea ecx,[esi+0x40c]＝子对象 1（O1 join）")
    chk("S7.dt_read", h(bb(0x6F1BD999, 6)) == "8b86f4030000",
        "mov eax,[esi+0x3f4]＝带基读（[核+0x3f4]）")
    chk("S7.dt_free", h(bb(0x6F1BD9A7, 5)) == "688c27b86f"
        and rel32_target(0x6F1BD9AD) == 0x6F1205CE,
        "Ordinal_402(0x6fb8278c)＝带 blob 释放站（键 join·核带释放通道）")
    dtcs = e8_callers(FN_1BD940)
    chk("S7.dt_callers", len(dtcs) == 32 and dtcs[0] == 0x6F1BF1F6,
        "E8 caller 恰 32 站·首站 0x6f1bf1f6∈slot4 体（R420 O1 slot4=0x6f1bf1f0 join）")
    chk("S7.lz_cmp", h(bb(0x6F1C35D6, 7)) == "83beec03000000",
        "FUN_6f1c35b0 cmp dword [esi+0x3ec],0＝+0x3ec 懒建判空")
    chk("S7.lz_alloc", h(bb(0x6F1C35E7, 10)) == "68a313000068e45d966f",
        "push 0x13a3; push 0x6f965de4＝懒建尺寸 5003B＋Storm 键（异类对象·非带）")
    chk("S7.lz_write", h(bb(0x6F1C3614, 6)) == "8986ec030000",
        "mov [esi+0x3ec],eax＝+0x3ec 懒建 blob 指针写（disp32 形·异类站）")
    chk("S7.lz_callers", e8_callers(FN_1C35B0) == [0x6F1C6266, 0x6F1FBA34],
        "FUN_6f1c35b0 E8 caller 恰 2 站（0x6f1fba23 this=[0x6fbe4238] 单例＝异类非核）")
    chk("S7.lz2_read", h(bb(0x6F1CE014, 6)) == "8bbeec030000"
        and h(bb(0x6F1CE035, 10)) == "c786ec03000000000000",
        "FUN_6f1ce010＝同族释放体（读+清零 [esi+0x3ec]·E8 caller 恰 1 站 0x6f1c2141）")
    chk("S7.init_pins", h(bb(0x6F1BAE07, 10)) == "c786ec03000000000000"
        and h(bb(0x6F1BAE11, 10)) == "c786f003000000000000"
        and h(bb(0x6F1BAE1B, 10)) == "c786f403000000000000",
        "FUN_6f1bab90 init 体 [esi+0x3ec/+0x3f0/+0x3f4] 清零三站（disp32 形·值全 0·核侧写站族）")
    chk("S7.init_callers", e8_callers(FN_1BAB90) == [0x6F0261EB, 0x6F2344B8],
        "FUN_6f1bab90 E8 caller 恰 2 站（0x6f0261eb∈prefs 域/0x6f2344b8）")
    chk("S7.alien_3f4", h(bb(0x6F2D1877, 6)) == "8b86f4030000",
        "FUN_6f2d186e mov eax,[esi+0x3f4]＝+0x3f4 异类读站（0x6f2d 字符串域对象·R420 异类注记同族）")


# ---------------------------------------------------------------- §8 普查
TVA2, TN2 = TVA, TN


def census(targets):
    starts = sorted(set(ANCHOR_VAS) | CALL_TARGETS)
    starts = [v for v in starts if TVA2 <= v < TVA2 + TN2]
    start_set = set(starts)
    hits = {}
    leas = set()
    for s in starts:
        va = s
        bmax = -1
        n = 0
        while va < TVA2 + TN2 and n < 12000:
            if va in start_set and va != s:
                break
            o = va2off(va)
            if o is None or D[o] == 0xCC:
                break
            ins = next(iter(md_detail.disasm(D[o:o + 16], va)), None)
            if ins is None:
                break
            tgt = _direct_tgt_va(ins)
            nxt = ins.address + ins.size
            mn = ins.mnemonic
            if (mn == "ret" or mn == "jmp") and bmax < nxt:
                break
            if tgt is not None and mn.startswith("j"):
                internal = mn != "jmp" or (tgt not in CALL_TARGETS and tgt not in ANCHOR_VAS)
                if internal and tgt > bmax:
                    bmax = tgt
            if ins.id == X86_INS_LEA:
                for op in ins.operands:
                    if op.type == X86_OP_MEM and op.mem.disp == 0x3EC:
                        leas.add(ins.address)
            elif mn in WRITE_MN and ins.operands and ins.operands[0].type == X86_OP_MEM:
                d = ins.operands[0].mem.disp
                if d in targets:
                    hits.setdefault(d, {}).setdefault(ins.address, mn)
            va = nxt
            n += 1
    return {d: sorted(v) for d, v in hits.items()}, sorted(leas)


EXP_3EC = [0x6F1BAE07, 0x6F1BB150, 0x6F1C3614, 0x6F1CE035, 0x6F2BC981, 0x6F2BE891,
           0x6F34B27B, 0x6F474F52, 0x6F479B1A, 0x6F47F0BB, 0x6F47F133, 0x6F47F14E,
           0x6F59DB9B, 0x6F68346D, 0x6F684763, 0x6F7FDAED, 0x6F7FDD75, 0x6F804A20,
           0x6F804A2E, 0x6F80710E, 0x6F807314]
EXP_3F0 = [0x6F1BAE11, 0x6F1BB15A, 0x6F2BC8B6, 0x6F2BE8A7, 0x6F34B060, 0x6F474F48,
           0x6F479B10, 0x6F47F0B1, 0x6F47F13C, 0x6F47F144, 0x6F59DBA5, 0x6F683477,
           0x6F68476D, 0x6F7FDAF4, 0x6F7FDD7C, 0x6F804564, 0x6F804A10, 0x6F804A54,
           0x6F804C15, 0x6F807117, 0x6F80731B]
EXP_3F4 = [0x6F1BAE1B, 0x6F1BB164, 0x6F2B4C6F, 0x6F346372, 0x6F34A804, 0x6F474F3E,
           0x6F474F5C, 0x6F59DBAF, 0x6F683481, 0x6F7FDAFE, 0x6F7FDD86, 0x6F804A7D,
           0x6F804AA1, 0x6F807120, 0x6F807325]
EXP_LEA = [0x6F1C3440, 0x6F22FF80, 0x6F47B3BC, 0x6F47C53F, 0x6F6868B0, 0x6F69378F,
           0x6F695333]


def sec8():
    p("\n## §8 全图 disp32 写站普查（写形白名单＋operands[0]=mem 方向＋sweep 边界规则）")
    hits, leas = census({0x3EC, 0x3F0, 0x3F4, 0x3FD})
    chk("S8.c3ec", hits.get(0x3EC, []) == EXP_3EC,
        "disp32 [x+0x3ec] 写站恰 21（实得 %s）" % [hex(a) for a in hits.get(0x3EC, [])][:4])
    chk("S8.c3f0", hits.get(0x3F0, []) == EXP_3F0,
        "disp32 [x+0x3f0] 写站恰 21（实得 %d）" % len(hits.get(0x3F0, [])))
    chk("S8.c3f4", hits.get(0x3F4, []) == EXP_3F4,
        "disp32 [x+0x3f4] 写站恰 15（实得 %d）" % len(hits.get(0x3F4, [])))
    chk("S8.c3fd_zero", hits.get(0x3FD, []) == [],
        "disp32 [x+0x3fd] 写站全图恰 0＝cap byte 唯带基 disp8 [x+0x11] 形触碰")
    core = sorted([0x6F1BAE07, 0x6F1BAE11, 0x6F1BAE1B, 0x6F1BB150, 0x6F1BB15A, 0x6F1BB164])
    got = sorted((set(hits.get(0x3EC, [])) | set(hits.get(0x3F0, []))
                  | set(hits.get(0x3F4, []))) & set(core))
    chk("S8.core_init_six", got == core,
        "核侧 disp32 写站=init/清零族恰 6 站（ctor 三＋FUN_6f1bab90 三·值全 0）"
        "＝填充真值 disp32 形全图零命中（R420 段位普查升全图）")
    chk("S8.lea3ec", leas == EXP_LEA,
        "lea [x+0x3ec] 全图恰 7 站（0x6f22ff80=slot15/0x6f1c3440=取址体形/余 5 站异类域）")


# ---------------------------------------------------------------- §9 GS 通道 join
def sec9():
    p("\n## §9 GS 带第二装载通道（FUN_6f284d80/FUN_6f1c2330/FUN_6f286bd0）")
    chk("S9.g_movesi", h(bb(0x6F284DA7, 2)) == "8bf1", "FUN_6f284d80 mov esi,ecx（this=GS）")
    chk("S9.g_gate", h(bb(0x6F284DA9, 3)) == "8b4e2c" and rel32_target(0x6F284DAC) == 0x6F30E890,
        "mov ecx,[esi+0x2c]→call FUN_6f30e890＝会话活性门（R420 O6 join）")
    chk("S9.g_setzero", h(bb(0x6F284DCA, 21)) ==
        "c745d000000000c745d400000000c745d800000000",
        "栈集 [ebp-0x30] {flag,count,base} 三清")
    chk("S9.g_staging", h(bb(0x6F284DDF, 3)) == "8b5508" and h(bb(0x6F284DE2, 3)) == "8d4dd0"
        and h(bb(0x6F284DEC, 3)) == "8d5214" and rel32_target(0x6F284DEF) == FN_2834C0,
        "edx=[ebp+8]（arg）+0x14（staging）→ecx=栈集→call FUN_6f2834c0＝装载+校验")
    chk("S9.g_band", h(bb(0x6F284DF8, 3)) == "8d7e18" and h(bb(0x6F284DFB, 7)) == "c7461001000000",
        "lea edi,[esi+0x18]＝GS 带基＋mov dword [esi+0x10],1＝装载完成旗写站")
    chk("S9.g_guard", h(bb(0x6F284E02, 3)) == "8d45d0" and h(bb(0x6F284E05, 2)) == "3bf8",
        "lea eax,[ebp-0x30]＋cmp edi,eax＝自拷贝守卫（FUN_6f281ec0 同构·R423 join）")
    chk("S9.g_copy", h(bb(0x6F284E09, 3)) == "ff75d8" and h(bb(0x6F284E0C, 2)) == "8bcf"
        and h(bb(0x6F284E0E, 3)) == "ff75d4" and rel32_target(0x6F284E11) == FN_286BD0,
        "push [ebp-0x28]（base）→mov ecx,edi（带）→push [ebp-0x2c]（count）→call FUN_6f286bd0"
        "＝栈集→GS 带整带拷贝")
    chk("S9.g_scatter", h(bb(0x6F284E19, 3)) == "89470c" and h(bb(0x6F284E20, 3)) == "884710"
        and h(bb(0x6F284E27, 3)) == "884711",
        "散字段三写站 [带+0xc]/[带+0x10]/[带+0x11]（GS+0x24/0x28/0x29·FUN_6f281ec0 同形第二实例）")
    chk("S9.g_lazy_fire", h(bb(0x6F284E30, 2)) == "8bce" and rel32_target(0x6F284E32) == 0x6F2810D0
        and h(bb(0x6F284E37, 3)) == "894640",
        "mov ecx,esi→call FUN_6f2810d0→mov [esi+0x40],eax＝懒建（e0109 join）")
    chk("S9.g_fire", h(bb(0x6F284E4F, 7)) == "c745e4bc54976f" and h(bb(0x6F284E62, 3)) == "ff5010",
        "[ebp-0x1c]=0x6f9754bc（事件 vt·R415 join）→call [eax+0x10]＝GS slot4 fire")
    chk("S9.g_free", h(bb(0x6F284E70, 5)) == "688c27b86f" and rel32_target(0x6F284E76) == 0x6F1205CE,
        "Ordinal_402(0x6fb8278c)＝栈集 blob 释放")
    chk("S9.g_zero_callers", e8_callers(FN_284D80) == [],
        "FUN_6f284d80 E8 caller 恰 0 站（GS 方法集虚表通道·e0109 既档 GS+0x18 槽表读取体）")
    chk("S9.w_setzero", h(bb(0x6F1C2432, 21)) ==
        "c745c000000000c745c400000000c745c800000000",
        "FUN_6f1c2330 栈集 [ebp-0x40] 三清")
    chk("S9.w_staging", h(bb(0x6F1C2447, 6)) == "8d973c030000" and h(bb(0x6F1C2451, 3)) == "8d4dc0"
        and rel32_target(0x6F1C2454) == FN_2834C0,
        "lea edx,[edi+0x33c]（staging）→ecx=栈集→call FUN_6f2834c0")
    chk("S9.w_ngs", rel32_target(0x6F1C2465) == 0x6F2821E0 and h(bb(0x6F1C246A, 2)) == "6a0c"
        and rel32_target(0x6F1C2472) == 0x6F281EC0,
        "call FUN_6f2821e0（NGS getter·R423 join）→push 0xc→call FUN_6f281ec0＝栈集→NGS+0x18 带"
        "（R423 沿留⑨ 站 0x6f1c2472 前文闭合）")
    chk("S9.w_callers", e8_callers(FN_1C2330) == [0x6F1C2B15, 0x6F284863, 0x6F2C6D9D],
        "FUN_6f1c2330 E8 caller 恰 3 站")
    chk("S9.copy_band0", h(bb(0x6F286BDA, 9)) == "8b4f08893785c97504",
        "FUN_6f286bd0 mov ecx,[edi+8]→mov dword [edi],esi＝**[带+0]=count 写站**＋test ecx 重建门")
    chk("S9.copy_lea9", h(bb(0x6F286BF0, 3)) == "8d04f6",
        "lea eax,[esi+esi*8]＝count×9（SIB F6）")
    chk("S9.copy_band8", h(bb(0x6F286BFA, 3)) == "894708", "mov [edi+8],eax＝[带+8]=新 base 写站")
    chk("S9.copy_band4", h(bb(0x6F286C31, 3)) == "897704",
        "mov [edi+4],esi＝[带+4]=count 写站（尾段）")
    chk("S9.copy_callers", e8_callers(FN_286BD0) ==
        [0x6F27E893, 0x6F27F094, 0x6F27F6F3, 0x6F27F784, 0x6F281F32, 0x6F284E11],
        "FUN_6f286bd0 E8 caller 恰 6 站（0x6f281f32∈FUN_6f281ec0 R423 join/0x6f284e11=本窗新通道"
        "/0x6f27e/f 四站=同族其他集）")


# ---------------------------------------------------------------- main
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# PREFS-FILL-EV（e0287 增补 S·menu 台账 R424·2026-12-16）零桥字节钉摘要")
    p("# 面：[核+0x3f0]/[+0x3f4] 填充写方＝带基 disp8 通道闭合（slot15 尾段→2834c0→842fd0→"
      "841960→230010）＋转换/搬运链＋全图 disp32 普查（0x3fd 零站·核侧唯 init 清零 6 站）＋"
      "核带 accessor 面＋GS 带第二装载通道 join")
    sec0()
    sec1()
    sec2()
    sec3()
    sec4()
    sec5()
    sec6()
    sec7()
    sec8()
    sec9()
    p("\n总计：%d PASS / %d FAIL" % (STATE["pass"], STATE["fail"]))
    out = "\n".join(BUF) + "\n"
    if args.write:
        if STATE["fail"]:
            print(out)
            raise SystemExit("存在 FAIL，拒绝写摘要")
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written:", SUMMARY_OUT)
        print(out.splitlines()[-1])
        print("sha256:", hashlib.sha256(out.encode("utf-8")).hexdigest())
    elif args.check:
        with open(SUMMARY_OUT, "r", encoding="utf-8", newline="") as f:
            old = f.read()
        same = old == out
        print("check same =", same)
        if not same:
            import difflib
            for ln in list(difflib.unified_diff(old.splitlines(), out.splitlines(),
                                                lineterm=""))[:40]:
                print(ln)
        print("sha256:", hashlib.sha256(out.encode("utf-8")).hexdigest())
        raise SystemExit(0 if same else 1)
    else:
        print(out)


if __name__ == "__main__":
    main()
