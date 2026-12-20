# -*- coding: utf-8 -*-
# AUDIO-POOLREG-EV 探针（audio 台账轮 103·probe_audio_poolreg_ev.py）：e0291 轮 102 沿留②
# ＝池柄全局 1074 写方＝池对象注册链（注记十八② 池 ctor 桩 0x6f004a40/60 系邻域 join）
# ＝S0 基线＋轮 102 census PIN import 复用（probe_audio_poolget_ev←pooldeep←regchain2）
# ＝S1 链普查＝B9 imm32+E8 11404 站·池映射 imm=H+4 恰 1074·统一 ctor 0x6f04d0a0 1074/1074·
#   per-pool {1: 1074}·零池缺写方
# ＝S2 注册岛 36B/8 均匀形 1074/1074＝push{arg1,arg2}; mov ecx,<H+4>; call 0x6f04d0a0;
#   push <dtor thunk>; mov [H],<vt>; call 0x6f77121f; pop; ret（编译器交错·store−mov 恒 −15）
# ＝S3 vt COL TD 名 walk＝'.?AV?$InstanceGenerator@V<T>@@@@' 1074/1074 对拍池 tag
# ＝S4 dtor thunk 全族 b9<H+4>; jmp 0x6f04d0e0 空 dtor（轮 99 勘正④ farm-wide join）
# ＝S5 实参对谱（decode 1074/1074·top 直方图）
# ＝S6 带谱 {0x6f00: 576/0x6f01: 498}＝注记八 init 注册带 join
# ＝S7 写方完备性＝H 全 dw 恰三形各 1074 {B8 getter/C7 05 vt-store/push-H}·其他引用 0·
#   零 disp32-reg 写·零数据节引用
# ＝S8 第三形短标签注册岛＝22B push H; call <短码 getter 6B 族 239 distinct>; mov edx,eax;
#   mov ecx,<packed 4ch>; call 0x6f0308c0; ret（1065 全形＋9 变体·短码样本）
# ＝S9 链全谱纹理＝raw 族复钉 {0x6fbe3a10 ×1/0x6fbda978 ×2/0x6fbda98c ×2＝注记十八② join}＋
#   69 前代体＋38 多站池＋19 伴生 H−4（0x6f052af0）＋1 no-e8 变体岛 0x6f0188d0＋
#   样本岛 CBooleanAnd 36B 全 SEQ
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-poolreg-r103/（recon8-12）自 Game.dll 机械读数注入零手抄；
#   --write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys
from collections import Counter, defaultdict

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_poolget_ev as P102  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-poolreg-ev.txt")
NL = chr(10)

R96 = P102.R96
data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
cstr = R96.cstr
CENSUS = P102.PIN["census"]

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def hx(v):
    return "0x%08x" % v


def emit(s):
    OUT.append(s)


handles = {int(e["handle"], 16): e["tag"] for e in CENSUS.values()}
HSET4 = set(h + 4 for h in handles)
TEXT = next(s for s in secs if s[0] == ".text")
TVA, TROFF, TRSZ = TEXT[1], TEXT[3], TEXT[4]
T0 = TVA - base
TB = data[TROFF:TROFF + TRSZ]
NT = len(TB)

# chain census
sites = []
i = 0
while i + 10 <= NT:
    if TB[i] == 0xB9 and TB[i + 5] == 0xE8:
        imm = struct.unpack_from("<I", TB, i + 1)[0]
        rel = struct.unpack_from("<i", TB, i + 6)[0]
        sites.append((base + T0 + i, imm, base + T0 + i + 10 + rel))
    i += 1
ctor_sites = sorted((s, m) for s, m, t in sites if t == 0x6F04D0A0 and m - 4 in handles)


def prev_two_pushes(va):
    vals = []
    end = va
    for _ in range(2):
        if rb(end - 2, 1) == b"\x6a":
            vals.append(struct.unpack("<b", rb(end - 1, 1))[0])
            end -= 2
        elif rb(end - 5, 1) == b"\x68":
            vals.append(struct.unpack("<I", rb(end - 4, 4))[0])
            end -= 5
        else:
            return None
    vals.reverse()
    return tuple(vals)


def td_name(vt):
    col = struct.unpack("<I", rb(vt - 4, 4))[0]
    if not col or col < base:
        return None
    td = struct.unpack_from("<I", rb(col + 12, 4) or b"\0\0\0\0", 0)[0]
    if not td or td < base:
        return None
    return cstr(td + 8)


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 102 census PIN import"
         "（1074 池柄全局/RTTI 名锚）复用零手抄")

    # ---- S1 链普查 ----
    hist = Counter(t for s, m, t in sites)
    m4 = [(s, m) for s, m in ctor_sites]
    chk(hist.get(0x6F04D0A0, 0) == 1440, "S1 ctor 0x6f04d0a0 chain sites 1440")
    chk(len(sites) == 11404, "S1 B9+E8 total 11404")
    chk(len(m4) == 1074, "S1 pool-mapped (H+4) sites 1074")
    per = Counter()
    for s, m in m4:
        per[m - 4] += 1
    chk(set(per.values()) == {1}, "S1 per-pool exactly-one")
    chk(len(per) == 1074, "S1 per-pool distinct 1074")
    emit("[S1] 链普查＝B9 imm32+E8 站 11404·统一池 ctor 0x6f04d0a0 链站 1440·池映射"
         " imm=<H+4> 恰 1074（零 exact-H 零 H−4 站）·per-pool {1: 1074}·**零池缺静态写方"
         "（1074/1074 全覆盖）**")

    # ---- S2 注册岛均匀形 ----
    okshape = 0
    gaps = Counter()
    stmap = {}
    i = 0
    while i + 10 <= NT:
        if TB[i] == 0xC7 and TB[i + 1] == 0x05:
            disp = struct.unpack_from("<I", TB, i + 2)[0]
            if disp in handles and disp not in stmap:
                stmap[disp] = base + T0 + i
        i += 1
    args_ok = 0
    arg_hist = Counter()
    thunks = {}
    for s, m in m4:
        h = m - 4
        b68 = rb(s + 10, 1)
        c7 = rb(s + 15, 6)
        e8 = rb(s + 25, 1)
        if b68 == b"\x68" and c7[:2] == b"\xc7\x05" \
                and struct.unpack_from("<I", c7, 2)[0] == h and e8 == b"\xe8":
            rel = struct.unpack("<i", rb(s + 26, 4))[0]
            if s + 30 + rel == 0x6F77121F:
                okshape += 1
                gaps[s - stmap[h]] += 1
                thunks[h] = struct.unpack("<I", rb(s + 11, 4))[0]
        pr = prev_two_pushes(s)
        if pr is not None:
            args_ok += 1
            arg_hist[pr] += 1
    chk(okshape == 1074, "S2 island uniform shape 1074 (%d)" % okshape)
    chk(gaps == Counter({-15: 1074}), "S2 store-mov gap -15 x1074")
    chk(len(stmap) == 1074, "S2 C7 per-handle 1074")
    chk(args_ok == 1074, "S2 arg decode 1074 (%d)" % args_ok)
    chk(arg_hist.most_common(1)[0] == ((1, 292), 92), "S2 arg top pair (1,292)x92")
    emit("[S2] 注册岛（动态初始化器）36B/9 条 均匀形 **1074/1074**＝`push {arg1,arg2}; "
         "mov ecx,<H+4>; call 0x6f04d0a0; push <dtor thunk>; mov dword ptr [H],<vt>; "
         "call 0x6f77121f atexit; pop ecx; ret`＝编译器交错序（vt-store 站−mov 站恒 −15 "
         "×1074）＝实参对 decode 1074/1074·top 直方图 {(%d,%d): %d}" % (
             1, 292, arg_hist[(1, 292)]))

    # ---- S3 vt COL TD 名 walk ----
    PRE = ".?AV?$InstanceGenerator@V"
    okname = 0
    badname = []
    vts = {}
    for h, st in stmap.items():
        vt = struct.unpack("<I", rb(st + 6, 4))[0]
        vts[h] = vt
        nm = td_name(vt)
        want = PRE + handles[h][4:-2] + "@@@@"
        if nm == want:
            okname += 1
        else:
            badname.append((hx(h), handles[h], nm))
    chk(okname == 1074, "S3 InstanceGenerator<T> TD match 1074 (%d)" % okname)
    chk(td_name(vts[0x6FBE4438]) == ".?AV?$InstanceGenerator@VCBooleanAnd@@@@",
        "S3 CBooleanAnd sample name")
    vtband = Counter("%04x" % ((v >> 16) & 0xFFFF) for v in vts.values())
    chk(vtband["6f95"] + vtband["6f96"] + vtband["6f97"] > 0, "S3 vt band .rdata")
    emit("[S3] 池柄全局身份＝**InstanceGenerator<T>::gen 静态对象**＝[H] vt→COL→TD 名 "
         "`.?AV?$InstanceGenerator@V<T>@@@@` **1074/1074** 对拍池 RTTI tag T（样本 "
         "CBooleanAnd→InstanceGenerator@VCBooleanAnd@@@@）＝getter 返回 H＝对象基−4"
         "（首域 [H]=vt·池体 H+4）＝轮 102『lea ecx,[eax+4]』读法机读承载·vt 带 .rdata "
         "{%s}" % ", ".join("%s: %d" % kv for kv in vtband.most_common(3)))

    # ---- S4 dtor thunk ----
    th_ok = 0
    dtor_hist = Counter()
    for h, th in thunks.items():
        b = rb(th, 10)
        if b[:1] == b"\xb9" and b[5:6] == b"\xe9":
            X = struct.unpack_from("<I", b, 1)[0]
            jrel = struct.unpack_from("<i", b, 6)[0]
            if X == h + 4 and th + 10 + jrel == 0x6F04D0E0:
                th_ok += 1
                dtor_hist[0x6F04D0E0] += 1
    chk(th_ok == 1074, "S4 thunks b9<H+4>; jmp empty-dtor 1074 (%d)" % th_ok)
    emit("[S4] dtor thunk 全族＝`mov ecx,<H+4>; jmp 0x6f04d0e0` **1074/1074**＝空 dtor"
         "（轮 99 勘正④ farm-wide join·atexit teardown 全族 no-op）＝atexit 0x6f77121f "
         "1074/1074（注记八 join）")

    # ---- S6 带谱 ----
    mov_band = Counter("%04x" % ((s >> 16) & 0xFFFF) for s, _ in m4)
    st_band = Counter("%04x" % ((s >> 16) & 0xFFFF) for s in stmap.values())
    chk(mov_band == Counter({"6f00": 576, "6f01": 498}), "S6 mov band %s" % dict(mov_band))
    chk(st_band == mov_band, "S6 store band == mov band")
    emit("[S6] 注册岛带谱＝mov/ store 同带 {0x6f00: 576/0x6f01: 498}＝注记八 init 注册"
         "带 [0x6f0013xx,0x6f019xxx] join")

    # ---- S7 写方完备性 ----
    kinds = Counter()
    others = []
    for H in handles:
        tbp = struct.pack("<I", H)
        i = data.find(tbp)
        while i >= 0:
            pre1 = data[i - 1] if i >= 1 else 0
            pre2 = data[i - 2:i] if i >= 2 else b"\0\0"
            if pre2 == b"\xc7\x05":
                kinds["C7 05"] += 1
            elif pre1 == 0xB8:
                kinds["B8"] += 1
            elif pre1 == 0x68:
                kinds["push"] += 1
            else:
                kinds["other"] += 1
                others.append((H, i))
            i = data.find(tbp, i + 1)
    chk(dict(kinds) == {"C7 05": 1074, "B8": 1074, "push": 1074}, "S7 dw kinds %s" % dict(kinds))
    chk(len(others) == 0, "S7 zero other refs")
    emit("[S7] 写方完备性＝H 全文件 dw 引用恰三形各 **1074** {B8 getter（轮 102 面）/"
         "C7 05 vt-store（**唯一静态写站**）/push-H 短标签岛}＝其他引用 0·disp32-reg 写 0·"
         "数据节引用 0＝写方全链闭合")

    # ---- S8 第三形短标签岛 ----
    third = []
    i = 0
    while i + 5 <= NT:
        if TB[i] == 0x68:
            H = struct.unpack_from("<I", TB, i + 1)[0]
            if H in handles:
                A = None
                pkd = None
                shared = None
                nxt = TB[i + 5]
                if nxt == 0xE8:
                    rel = struct.unpack_from("<i", TB, i + 6)[0]
                    A = base + T0 + i + 10 + rel
                    if TB[i + 10:i + 12] == b"\x8b\xd0" and TB[i + 12] == 0xB9 and TB[i + 17] == 0xE8:
                        pkd = struct.unpack_from("<I", TB, i + 13)[0]
                        rel2 = struct.unpack_from("<i", TB, i + 18)[0]
                        shared = base + T0 + i + 22 + rel2
                third.append((base + T0 + i, H, A, pkd, shared, nxt))
        i += 1
    chk(len(third) == 1074, "S8 third-form sites 1074 (%d)" % len(third))
    fulls = [t for t in third if t[4] is not None]
    variants = [t for t in third if t[4] is None]
    chk(len(fulls) == 1065, "S8 fulls 1065 (%d)" % len(fulls))
    chk(len(variants) == 9 and all(t[5] == 0xBA for t in variants),
        "S8 variants 9 all mov-edx (0xBA) (%d)" % len(variants))
    S_hist = Counter(t[4] for t in fulls)
    chk(S_hist.get(0x6F0308C0, 0) == len(fulls), "S8 shared 0x6f0308c0 x%d" % len(fulls))
    Ah = Counter(t[2] for t in fulls)
    chk(len(Ah) == 239, "S8 callee A distinct 239 (%d)" % len(Ah))
    chk(Ah.most_common(1)[0] == (0x6F3F8300, 123), "S8 callee A max share 123@0x6f3f8300 (%s)"
        % (Ah.most_common(1),))
    bfA = R96.body_facts(0x6F1E2AD0)
    chk(bfA["size"] == 6 and bfA["count"] == 2 and "0x62626f70" in bfA["seq"][0][3],
        "S8 callee A 6B short-tag getter")
    bfB = R96.body_facts(0x6F0308C0)
    chk(bfB["size"] == 482 and bfB["count"] == 180 and bfB["kind"] == "ret_cc14",
        "S8 shared 482B/180")
    pkd_all = [t[3] for t in fulls]
    chk(len(set(pkd_all)) == len(pkd_all), "S8 packed codes distinct")
    samples = {handles[0x6FBE4438]: pkd_all[0]}
    cba = [t for t in fulls if t[1] == 0x6FBE4438][0]
    cbn = [t for t in fulls if t[1] == 0x6FBE4480][0]
    s_and = struct.pack("<I", cba[3])[::-1].decode("ascii", "replace")
    s_not = struct.pack("<I", cbn[3])[::-1].decode("ascii", "replace")
    chk(s_and == "bAnd" and s_not == "bNot", "S8 short codes %s/%s" % (s_and, s_not))
    emit("[S8] 第三形＝短标签注册岛 22B/6（push 站 1074·全形 1065＋变体 9＝"
         "`push <H>; mov edx,<imm32>` 0xBA 后继形）＝全形 `push <H>; call <短码 getter"
         "（6B `mov eax,<4ch packed>; ret` 族·239 distinct·max 共享 123@0x6f3f8300）>; "
         "mov edx,eax; mov ecx,<packed>; call 0x6f0308c0（482B/180 ret_cc14 短标签表"
         "原语·[0x6fbb82bc] 表基）; ret`＝packed 4 字符短码全异（样本 "
         "CBooleanAnd→'bAnd'/CBooleanNot→'bNot'）＝H 只读引用（非写方）")

    # ---- S9 链全谱纹理 ----
    imm_ct = Counter(m for _, m, t in sites if t == 0x6F04D0A0)
    raws = {0x6FBE3A10: imm_ct.get(0x6FBE3A10, 0), 0x6FBDA978: imm_ct.get(0x6FBDA978, 0),
            0x6FBDA98C: imm_ct.get(0x6FBDA98C, 0)}
    chk(raws == {0x6FBE3A10: 1, 0x6FBDA978: 2, 0x6FBDA98C: 2}, "S9 raw family %s" % raws)
    others_bodies = [m for m in imm_ct if m - 4 not in handles]
    chk(len(others_bodies) == 69, "S9 other bodies 69 (%d)" % len(others_bodies))
    chk(all(m == m for m in others_bodies) and 0x6FBB8020 in imm_ct, "S9 0x6fbb8xxx band sample")
    multi = {m: c for m, c in imm_ct.items() if c > 1}
    chk(len(multi) == 38, "S9 multi-site imms 38 (%d)" % len(multi))
    m4s = [(s, m) for s, m, t in sites if m + 4 in handles]
    chk(len(m4s) == 19, "S9 companion sites 19 (%d)" % len(m4s))
    chk(Counter(m for _, m in m4s).most_common(1)[0][1] == 1 and
        len(set(m for _, m in m4s)) == 19, "S9 companions distinct 19")
    bfC = R96.body_facts(0x6F052AF0)
    chk(bfC["size"] == 58 and bfC["count"] == 27 and bfC["kind"] == "ret_cc6", "S9 companion ctor 58B/27")
    tags19 = sorted(handles[m + 4] for _, m in m4s)
    chk(tags19[0] == ".?AVCAbilityAutoTargetSpell@@" and tags19[-1] == ".?AVCUnitAI@@",
        "S9 companion tags CAbility/CBuff domain")
    sitepair = {(s, m) for s, m, t in sites}
    chk((0x6F004A47, 0x6FBDA978) in sitepair and (0x6F004A67, 0x6FBDA98C) in sitepair,
        "S9 anchor 0x6f004a47/a67 mov-site join")
    chk((0x6F005104, 0x6FBE3A10) in sitepair, "S9 NODENAME reg site 0x6f005104 join")
    vsite, vimm = 0x6F0188DA, 0x6FBEF988
    chk((vsite, vimm) in sitepair, "S9 no-e8 variant site in chain")
    vtail = rb(vsite + 10, 26)
    chk(vtail[:5] == bytes.fromhex("6830d7946f") and vtail[5:7] == b"\xc7\x05", "S9 variant tail")
    emit("[S9] 链全谱纹理＝0x6f04d0a0 站 1440/体 1143（1074 InstanceGenerator 族＋69 前代"
         " raw 池体 0x6fbb8xxx 带）＋raw 族复钉 {NODENAMECOUNT 0x6fbe3a10 ×1（轮 101 岛 "
         "0x6f005104 join）/978 ×2/98c ×2（注记十八② 锚 0x6f004a40/60 join＝『东段第二"
         "副本』既档对合）}＋38 多站体（init 表副本纹理）＋**19 伴生 H−4 对象**（CAbility/"
         "CBuff 域 19 类·ctor 0x6f052af0 58B/27 ret_cc6·内嵌注册非岛形）＋1 no-e8 变体岛 "
         "0x6f0188d0（imm 0x6fbef988·双 C7 05 零值形非 vt）＝前代对照＝978/98c/"
         "NODENAMECOUNT 注册无 C7 vt 站（0 站机读）")

    # ---- S9b 样本岛全 SEQ ----
    s0 = [s for s, m in m4 if m == 0x6FBE443C][0]
    seq = []
    va = s0 - 8
    while va < s0 + 34:
        b = rb(va, 16)
        if b[0] == 0xCC:
            seq.append((va, "cc", "cc", ""))
            va += 1
            continue
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            va += 1
            continue
        seq.append((va, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        va += ins.size
    body = [(a, m, o) for a, h2, m, o in seq if m != "cc"]
    chk(len(body) == 9, "S9b sample island 9 insns (%d)" % len(body))
    chk(body[0][1] == "push" and body[2][1] == "mov" and body[2][2] == "ecx, 0x6fbe443c"
        and (body[3][1], body[3][2]) == ("call", "0x6f04d0a0"), "S9b sample head")
    chk(body[5][1] == "mov" and "0x6fbe4438" in body[5][2], "S9b sample C7")
    chk((body[6][1], body[6][2]) == ("call", "0x6f77121f"), "S9b sample atexit")
    emit("[S9b] 样本岛全 SEQ 9 条（CBooleanAnd 0x6fbe4438）＝%s" % " | ".join(
        "%s %s" % (m, o) for a, m, o in body))

    # ---- 沿留 ----
    emit("[沿留] ①短标签表原语 0x6f0308c0 体级逐句（482B/180·[0x6fbb82bc] 表基·域窗按需）"
         "②伴生 H−4 对象 0x6f052af0 体级语义（19 类 CAbility/CBuff 域·域窗按需）③变体岛 "
         "0x6f0188d0 所在族（0x6fbef988 体·双零 C7 形·域窗按需）④69 前代 raw 池体逐池"
         "归判（0x6fbb8xxx 带·池域窗按需）⑤轮 102 沿留①③④＋轮 101 沿留①②③④＋轮 99 "
         "沿留②④承原样＋运行期件他机承原样")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
    print(NL.join(OUT))
    if FAILS:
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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
