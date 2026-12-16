# probe_prefs_gsbflag_ev.py v1 — PREFS-GSBFLAG-EV GS 带 +0x18 flag 域名定谳取证窗
#   （menu 台账 R425·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（menu 台账 R424 沿留③＝R423 沿留② 余件：GS 带 +0x18 flag 域名＝读方半边定谳·
#   「band 读站 22 站逐站 GS 基判定未逐·需带基持有体定位法」）：
#   ① 方法集封闭集普查（增补 N4/N5 既档 18 体＝ecx-thiscall 不动点＋带域补充体）：
#      [x+0x18] 访问全表＝lea 带基生产 5 站＋清零写 2 站＝带首 dword 纯读站恰 0；
#   ② FUN_6f2822d0＝带全清体新钉（85B 全形·站 0x6f282300＝带首清零＝R423「写站静态零命中」
#      漏站 c7 86 disp32 形·E8 单呼 0x6f2814f6∈FUN_6f281460 工厂体）；
#   ③ 工厂存槽站 0x6f2814e4 mov [0x6fbe4fe0],esi＝FUN_6f2822d0/方法集宿主=[0x6fbe4fe0]（R403 名
#      NGS）＝「GS 方法集」归名精化候选⑪＋「GS 带=NGS 带」同带三体直证；
#   ④ 带基持有体 disp0 读销案（0x6f29a5ac 行项数组/0x6f2873d8 记录块/FUN_6f2998f0 读回链仅
#      [eax+8] base）＝带首 dword 只写镜像字段裁定（写值域 {0,count}＝R424 勘误候选⑨⑩升格成立候选）；
#   ⑤ 站 0x6f2872cd cmp byte [eax+0x11],1＝[NGS+0x29] cap byte 读站（R423 沿留⑤「GS 侧 cap 读方
#      静态零命中」翻案站·体 0x6f2872a0）。
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_prefs_gsbflag_ev.py [--write|--check]
import argparse
import hashlib
import os
import re
import struct
import sys

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
DATA_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
GAME_DLL = os.path.join(DATA_DIR, "Game.dll")
WAR3_EXE = os.path.join(DATA_DIR, "War3.exe")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "prefs-gsbflag-ev.txt")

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


def rel32_target(site):
    return site + 5 + struct.unpack("<i", bb(site + 1, 4))[0]


traw = None
for _n, _sva, _vs, _raw, _rs in SECS:
    if _n == ".text":
        traw = D[_raw:_raw + min(_vs, _rs)]
        TVA = _sva
        TN = min(_vs, _rs)


def e8_callers(target):
    out = []
    i = traw.find(b"\xe8")
    while i >= 0:
        if i + 5 <= TN:
            if TVA + i + 5 + struct.unpack_from("<i", traw, i + 1)[0] == target:
                out.append(TVA + i)
        i = traw.find(b"\xe8", i + 1)
    return sorted(out)


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
mdd.detail = True


def func_end(fn_start):
    pos = va2off(fn_start)
    limit = min(pos + 0x20000, va2off(TVA) + TN)
    bmax = -1
    end = None
    n = 0
    while pos < limit and n < 40000:
        if D[pos] == 0xCC:
            break
        ins = next(iter(md.disasm(D[pos:pos + 16], TVA + (pos - va2off(TVA)))), None)
        if ins is None:
            break
        nxt = ins.address + ins.size
        pos += ins.size
        n += 1
        mn = ins.mnemonic
        tgt = None
        if (ins.mnemonic == "call" or ins.mnemonic[:1] == "j") \
                and re.fullmatch(r"0x[0-9a-f]+", ins.op_str):
            tgt = int(ins.op_str, 16)
        if (mn == "ret" or mn == "jmp") and bmax < nxt:
            end = pos
            break
        if tgt is not None and mn.startswith("j"):
            if mn != "jmp" or (tgt not in E8TARGETS):
                if tgt > bmax:
                    bmax = tgt
    if end is None:
        end = pos
    return end


E8TARGETS = set()
_i = traw.find(b"\xe8")
while _i >= 0:
    if _i + 5 <= TN:
        E8TARGETS.add(TVA + _i + 5 + struct.unpack_from("<i", traw, _i + 1)[0])
    _i = traw.find(b"\xe8", _i + 1)


def band18_accesses(entry):
    """体线性解码：返回 (disp∈{0x18,0x1c,0x20} mem 访问表, [reg] disp0 mov 读表)"""
    end = TVA + (func_end(entry) - va2off(TVA))
    acc18, disp0_reads = [], []
    x = entry
    while x < end:
        o = va2off(x)
        if o is None or D[o] == 0xCC:
            break
        ins = next(iter(mdd.disasm(D[o:o + 16], x)), None)
        if ins is None:
            break
        txt = ins.mnemonic + " " + ins.op_str
        for i, op in enumerate(ins.operands):
            if op.type == X86_OP_MEM:
                d = op.mem.disp
                if d in (0x18, 0x1C, 0x20):
                    acc18.append((ins.address, txt, d))
                elif d == 0 and ins.mnemonic == "mov" and i == 1 \
                        and "ptr [" in ins.op_str:
                    inner = ins.op_str[ins.op_str.index("[") + 1:ins.op_str.rindex("]")]
                    if "+" not in inner and "*" not in inner:
                        disp0_reads.append((ins.address, txt))
        x += ins.size
    return acc18, disp0_reads


# ---------------------------------------------------------------- §0
def sec0():
    p("\n## §0 目标身份锚")
    w = hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest()
    g = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    chk("S0.war3_sha", w == EXPECTED_WAR3_SHA, "War3.exe sha256=%s" % w)
    chk("S0.game_sha", g == EXPECTED_GAME_SHA, "Game.dll sha256=%s" % g)


# ---------------------------------------------------------------- 常量
GS_METHODS = [0x6F1205CE, 0x6F1C62B0, 0x6F2800F0, 0x6F2810D0, 0x6F281EA0, 0x6F281EC0,
              0x6F2822D0, 0x6F282B20, 0x6F282B40, 0x6F282DF0, 0x6F284140, 0x6F285BB0,
              0x6F2864C0, 0x6F286A90, 0x6F286D70, 0x6F287280, 0x6F30E890, 0x6F83FCA0]
EXTRA = [0x6F282D40, 0x6F282AD0, 0x6F280310, 0x6F280690, 0x6F284D80, 0x6F2917F0,
         0x6F2998F0, 0x6F29A520]


# ---------------------------------------------------------------- §1 方法集普查
EXP_18_LEA = {0x6F281F23, 0x6F282B9B, 0x6F286ADF, 0x6F287280, 0x6F284DF8}
EXP_18_CLEAR = {0x6F282300, 0x6F282B83}
EXP_18_1C_R = {0x6F2822E5, 0x6F282B65, 0x6F282DF0, 0x6F299CFB, 0x6F299D91, 0x6F299ED6}
EXP_18_20_R = {0x6F28018C, 0x6F281130, 0x6F281178, 0x6F281F01, 0x6F281F60, 0x6F281FE0,
               0x6F281FF6, 0x6F2822EA, 0x6F282B6E, 0x6F282BF0, 0x6F282CA0, 0x6F286530,
               0x6F286ABA}


def sec1():
    p("\n## §1 方法集封闭集普查（18 体＋带域补充体·[x+0x18/1c/20] 访问全表）")
    lea18, wr18, rd18_1c, rd18_20, other18, acc_all = set(), set(), set(), set(), [], []
    for fn in GS_METHODS + EXTRA:
        accs, _ = band18_accesses(fn)
        for va, txt, d in accs:
            acc_all.append((va, txt, d, fn))
            is_write_imm = txt.startswith("mov dword ptr [")
            if d == 0x18:
                if txt.startswith("lea"):
                    lea18.add(va)
                elif is_write_imm:
                    wr18.add(va)
                else:
                    other18.append((va, txt))
            elif d == 0x1C and not is_write_imm:
                rd18_1c.add(va)
            elif d == 0x20 and not is_write_imm:
                rd18_20.add(va)
    chk("S1.lea_prod", lea18 == EXP_18_LEA,
        "+0x18 lea 带基生产恰 5 站（实得 %s）" % sorted(hex(a) for a in lea18))
    chk("S1.clear_w", wr18 == EXP_18_CLEAR,
        "+0x18 清零写恰 2 站（实得 %s）" % sorted(hex(a) for a in wr18))
    chk("S1.read_zero", not other18,
        "带首 dword [x+0x18] 纯读站恰 0＝带首只写镜像字段（读方零裁定·GS 域封闭集全域；"
        "杂散表 %s）" % [(hex(a), t) for a, t in other18])
    chk("S1.count_ref", rd18_1c == EXP_18_1C_R,
        "[x+0x1c] count 读/比对照站恰 6（实得 %d）" % len(rd18_1c))
    chk("S1.base_ref", rd18_20 == EXP_18_20_R,
        "[x+0x20] base 读/取址对照站恰 13（实得 %d）" % len(rd18_20))


# ---------------------------------------------------------------- §2 FUN_6f2822d0
def sec2():
    p("\n## §2 FUN_6f2822d0＝带全清体新钉（85B 全形·工厂单呼）")
    chk("S2.head", h(bb(0x6F2822D3, 3)) == "8b4508" and h(bb(0x6F2822D9, 3)) == "89460c",
        "mov eax,[ebp+8]→mov [esi+0xc],eax＝[+0xc]←arg（R419 [GS+0xc]=对局型写 join·宿主精化 NGS）")
    chk("S2.pred", rel32_target(0x6F2822DC) == 0x6F282B20 and h(bb(0x6F2822E1, 2)) == "85c0"
        and h(bb(0x6F2822E3, 2)) == "753b",
        "call FUN_6f282b20（谓词）→test→jne 直返＝谓词真不动带")
    chk("S2.cmp_cnt", h(bb(0x6F2822E5, 3)) == "39461c",
        "cmp dword [esi+0x1c],eax＝count 比对（相等跳过三清）")
    chk("S2.free", h(bb(0x6F2822F5, 5)) == "688c27b86f"
        and rel32_target(0x6F2822FB) == 0x6F1205CE,
        "Ordinal_402(0x6fb8278c)＝旧 blob 释放（键 join）")
    chk("S2.clr18", h(bb(0x6F282300, 7)) == "c7461800000000",
        "站 0x6f282300 mov dword [esi+0x18],0＝**带首 dword 清零站（新钉·c7 46 disp8 imm32 形＝R423 写站字节形清单漏 c7/0 族）**")
    chk("S2.clr1c20", h(bb(0x6F282307, 7)) == "c7461c00000000"
        and h(bb(0x6F28230E, 7)) == "c7462000000000",
        "[+0x1c]/[+0x20] 清零站（三清与 FUN_6f282b40 esi==0 支同构）")
    chk("S2.clr2429", h(bb(0x6F282315, 7)) == "c7462400000000"
        and h(bb(0x6F28231C, 4)) == "c6462900",
        "jmp 落点 [+0x24]=0/[+0x29]=0（cap byte 清零）＝带全清体语义")
    cs = e8_callers(0x6F2822D0)
    chk("S2.callers", cs == [0x6F2814F6], "E8 caller 恰 1 站 0x6f2814f6∈FUN_6f281460 工厂体")


# ---------------------------------------------------------------- §3 谓词
def sec3():
    p("\n## §3 FUN_6f282b20 谓词薄壳＋工厂语境")
    chk("S3.pred_body", rel32_target(0x6F282B20) == 0x6F2820B0
        and h(bb(0x6F282B25, 6)) == "f7d81bc040c3",
        "call FUN_6f2820b0→neg eax; sbb eax,eax; inc eax; ret＝布尔化（M7 族 [GS+0xc]==4 门 getter 形）")
    chk("S3.factory_slot", h(bb(0x6F2814E4, 6)) == "8935e04fbe6f",
        "站 0x6f2814e4 mov dword [0x6fbe4fe0],esi＝工厂存槽（R403 NGS 槽·本窗新钉）")
    chk("S3.factory_call", h(bb(0x6F2814EF, 6)) == "8b0de04fbe6f"
        and rel32_target(0x6F2814F6) == 0x6F2822D0,
        "站 0x6f2814f6：mov ecx,[0x6fbe4fe0]→call FUN_6f2822d0＝清体宿主=[0x6fbe4fe0] 对象")


# ---------------------------------------------------------------- §4 销案面
def sec4():
    p("\n## §4 带基持有体 disp0 读销案（六站五体＋两站个判）")
    chk("S4.f2998f0_reb", h(bb(0x6F299AB9, 6)) == "8b85d0feffff",
        "FUN_6f2998f0 站 0x6f299ab9 mov eax,[ebp-0x130]＝带基槽读回（随后 [eax+8] base 读·O3 join）＝无带首 disp0 读")
    chk("S4.a5ac_ctx", h(bb(0x6F29A5A3, 3)) == "8d3cb0",
        "0x6f29a5a3 lea edi,[eax+esi*4]（[this+0x170] 行项数组·SIB B0）→0x6f29a5ac mov [edi],eax"
        "＝行项槽写非带写销案")
    chk("S4.f73d8_ctx", h(bb(0x6F2873D8, 3)) == "ff7718",
        "0x6f2873d8 push dword [edi+0x18]＝记录块内偏移读（edi=[ebx+0x120] 解引用·0x120 步长记录·非带首）销案")
    zero_bodies = []
    for station, ent in ((0x6F2872C8, 0x6F2872A0), (0x6F291811, 0x6F2917F0),
                         (0x6F299A3E, 0x6F2998F0), (0x6F29A551, 0x6F29A520),
                         (0x6F2DC5B6, None)):
        if ent is None:
            continue
        _, d0 = band18_accesses(ent)
        real = [a for a, t in d0 if "[ebp" not in t and "[esp" not in t and "fs:" not in t]
        zero_bodies.append((ent, real))
    exp_hits = {0x6F2872A0: [0x6F287308], 0x6F2917F0: [], 0x6F2998F0: [0x6F299D3C, 0x6F299D8D,
                0x6F299DB4, 0x6F299E75, 0x6F299ED2], 0x6F29A520: []}
    ok = all(sorted(hits) == exp_hits.get(ent, []) for ent, hits in zero_bodies)
    chk("S4.zero_d0", ok,
        "带基持有体非栈 disp0 mov 读恰 6 站逐站销案（实得 %s）" %
        [(hex(e), [hex(a) for a in h]) for e, h in zero_bodies])
    chk("S4.d0_core", h(bb(0x6F2872D8, 6)) == "8b9720010000",
        "0x6f287308 mov ecx,[edx] 销案＝edx=[edi+0x120] 记录块首（站 0x6f2872d8 join）非带首；"
        "FUN_6f2998f0 四站 mov eax,[esi]＝**[数据核+0] 读**（esi=站 0x6f29997c getter 链·R420 O3 join＝"
        "数据核 +0 读方新钉）＋0x6f299e75 mov eax,[ecx]＝行项 vftable 读（ecx=[edi+0x170]+ebx*4→"
        "call [eax+0xd4] 槽53 join）＝全非带首")


# ---------------------------------------------------------------- §5 NGS 同带直证＋cap 读站
def sec5():
    p("\n## §5 「GS 带=NGS 带」三体直证＋[NGS+0x29] cap 读站翻案")
    chk("S5.f72a0_chain", h(bb(0x6F2872B9, 2)) == "8bd8" and h(bb(0x6F2872C6, 2)) == "8bcb"
        and rel32_target(0x6F2872C8) == 0x6F287280 and rel32_target(0x6F2872AE) == 0x6F2821E0,
        "体 0x6f2872a0：站 0x6f2872ae call FUN_6f2821e0（NGS getter）→mov ebx,eax→mov ecx,ebx→"
        "站 0x6f2872c8 call FUN_6f287280＝取址体 ECX=NGS（同带直证①）")
    chk("S5.f2917f0_chain", rel32_target(0x6F2917FD) == 0x6F2821E0
        and h(bb(0x6F29180F, 2)) == "8bce" and rel32_target(0x6F291811) == 0x6F287280,
        "FUN_6f2917f0：站 0x6f2917fd call FUN_6f2821e0→mov ecx,esi→站 0x6f291811 call FUN_6f287280"
        "＝取址体 ECX=NGS（同带直证②）")
    chk("S5.cap_read", h(bb(0x6F2872CD, 4)) == "80781101",
        "站 0x6f2872cd cmp byte [eax+0x11],1＝**[NGS+0x29] cap byte 读站（R423 沿留⑤「GS 侧 cap 读方"
        "静态零命中」翻案站·体 0x6f2872a0 cap==1 判）**")
    chk("S5.factory", h(bb(0x6F2814E4, 6)) == "8935e04fbe6f",
        "工厂 FUN_6f281460 存槽站 0x6f2814e4＝[0x6fbe4fe0]（R403 名 NGS 槽·方法集宿主归名候选⑪字节基）")


# ---------------------------------------------------------------- main
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    p("# PREFS-GSBFLAG-EV（e0287 增补 T·menu 台账 R425·2026-12-16）零桥字节钉摘要")
    p("# 面：GS 带 +0x18 flag 域名定谳＝带首 dword 纯读站恰 0（方法集封闭集普查）＝只写镜像字段"
      "（写值域 {0,count}·勘误候选⑨⑩升格成立候选）＋FUN_6f2822d0 带全清体新钉＋工厂存槽站"
      " 0x6f2814e4（方法集宿主=[0x6fbe4fe0]·归名候选⑪）＋「GS 带=NGS 带」三体直证＋站 0x6f2872cd"
      " [NGS+0x29] cap 读站翻案")
    sec0()
    sec1()
    sec2()
    sec3()
    sec4()
    sec5()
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
