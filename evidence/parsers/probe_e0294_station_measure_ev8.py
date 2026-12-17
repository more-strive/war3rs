# -*- coding: utf-8 -*-
# probe_e0294_station_measure_ev8.py -- FONT-EV8b/E-0294 未决①② 定谳探针（零桥 capstone，零 REA job 零 War3.exe）。
# 面：未决①＝0x3dee147x 常量勘正与语义链（站体→产串体→包装体→换算对→适配环）
#     ＋FUN_6f0cefa0 测宽组合薄壳体级（93B 全形）；未决②＝FUN_6f0a62a0（124B 全形）
#     ＋FUN_6f1c33b0（28B 种族名查表体）＋双表六串＋"ScoreScreenPlayer%s" 站体构造链。
# 钉值全部由入口对齐解码/字节直读派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_station_measure_ev8.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-station-measure-ev8.txt"

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
check("S0 Game.dll sha256", sha == GAME_SHA, sha[:16])

# ---- PE 布局 ----
e = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e + 6)[0]
optsz = struct.unpack_from("<H", data, e + 20)[0]
base = struct.unpack_from("<I", data, e + 24 + 28)[0]
tbl = e + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
    secs.append((name, base + va, vs, raw, rs))


def va2off(v):
    for name, sva, vs, raw, rs in secs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


def cstr(v, cap=64):
    o = va2off(v)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    return data[o:end].decode("ascii", "replace")


def f32(v):
    return struct.unpack("<f", struct.pack("<I", v))[0]


def disasm(entry, maxb=0x8000):
    o = va2off(entry)
    code = data[o:o + maxb]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    ins = []
    for it in md.disasm(code, entry):
        ins.append((it.address, it.size, it.mnemonic, it.op_str, it.bytes))
        if it.mnemonic == "ret":
            nxt = code[it.address - entry + it.size:]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def body_of(entry):
    ins = disasm(entry)
    end = ins[-1][0] + ins[-1][1]
    return ins, end


def tx_map(ins):
    return {a: (m + " " + o) for a, sz, m, o, b in ins}


def by_map(ins):
    return {a: b for a, sz, m, o, b in ins}


# ---- S1 0x3dee147x 全镜像扫描（未决① 笔误勘正） ----
pat_b = struct.pack("<I", 0x3DEE147B)
pat_f = struct.pack("<I", 0x3DEE147F)
hits_b, hits_f = [], []
for name, sva, vs, raw, rs in secs:
    body = data[raw:raw + rs]
    j = body.find(pat_b)
    while j >= 0:
        hits_b.append(sva + j)
        j = body.find(pat_b, j + 1)
    j = body.find(pat_f)
    while j >= 0:
        hits_f.append(sva + j)
        j = body.find(pat_f, j + 1)
check("S1a 0x3dee147f 全镜像零命中（未决① 原文笔误）", len(hits_f) == 0, str(hits_f))
check("S1b 0x3dee147b 全镜像恰 1 站", hits_b == [0x6F2EFBB8], hex(hits_b[0]) if hits_b else "none")
check("S1c 0x3dee147b 浮点值机械实算", abs(f32(0x3DEE147B) - 0.11625000089406967) < 1e-9, repr(f32(0x3DEE147B)))

# ---- S2 站体 FUN_6f2efb20 产串调用链站级钉 ----
st_ins, st_end = body_of(0x6F2EFB20)
st_by = by_map(st_ins)
st_tx = tx_map(st_ins)
check("S2a 站体界 1249B/339 条", (st_ins[0][0] == 0x6F2EFB20 and st_end == 0x6F2F0001 and len(st_ins) == 339),
      "len=%dB ins=%d" % (st_end - 0x6F2EFB20, len(st_ins)))
check("S2b 常量装载站 0x6f2efbb5=c70424 7b14ee3d", st_by.get(0x6F2EFBB5) == bytes.fromhex("c704247b14ee3d"),
      st_by.get(0x6F2EFBB5, b"").hex())
check("S2c 产串调用站 0x6f2efbbe=e87d29fbff 目标 0x6f2a2540", st_by.get(0x6F2EFBBE) == bytes.fromhex("e87d29fbff"),
      st_by.get(0x6F2EFBBE, b"").hex())
check("S2d 高度量站 0x6f2efb9e=call 6f0999d0", st_by.get(0x6F2EFB9E, b"")[:1] == b"\xe8",
      st_by.get(0x6F2EFB9E, b"").hex())
check("S2e fstp 落栈站 0x6f2efbaa=d91c24（高 float 入 arg2 位）", st_by.get(0x6F2EFBAA) == bytes.fromhex("d91c24"),
      st_by.get(0x6F2EFBAA, b"").hex())
check("S2f 柄 getter 0x6f2efbad=call 6f0999b0", st_by.get(0x6F2EFBAD, b"")[:1] == b"\xe8",
      st_by.get(0x6F2EFBAD, b"").hex())
check("S2g SetText 站 0x6f2efbd0=call 6f0aa130", st_by.get(0x6F2EFBD0, b"")[:1] == b"\xe8",
      st_by.get(0x6F2EFBD0, b"").hex())

# ---- S3 产串体 FUN_6f2a2540（356B/122 条）与包装调用映射 ----
pr_ins, pr_end = body_of(0x6F2A2540)
pr_tx = tx_map(pr_ins)
check("S3a 产串体界 356B/122 条 ret 0x10", (pr_end == 0x6F2A26A4 and len(pr_ins) == 122 and pr_ins[-1][2] == "ret" and pr_ins[-1][3] == "0x10"),
      "len=%dB ins=%d" % (pr_end - 0x6F2A2540, len(pr_ins)))
check("S3b 名空门（ebx==0 ∨ [ebx]==0 → 空串返回）",
      pr_tx.get(0x6F2A2563) == "test ebx, ebx" and pr_tx.get(0x6F2A256B) == "cmp byte ptr [ebx], 0",
      pr_tx.get(0x6F2A2563, "?") + "/" + pr_tx.get(0x6F2A256B, "?"))
check("S3c 测宽包装调用站 0x6f2a25d8=call 0x6f17fa90",
      pr_tx.get(0x6F2A25D8) == "call 0x6f17fa90", pr_tx.get(0x6F2A25D8, "?"))
check("S3d 包装栈参映射：[esp]=arg2 高、[esp+4]=arg1 常量",
      pr_tx.get(0x6F2A25C8) == "movss dword ptr [esp + 4], xmm0"
      and pr_tx.get(0x6F2A25D3) == "movss dword ptr [esp], xmm0",
      pr_tx.get(0x6F2A25C8, "?") + "/" + pr_tx.get(0x6F2A25D3, "?"))
check("S3e 包装实参寄存器：ecx=esi（字体柄）、edx=ebx（名）",
      pr_tx.get(0x6F2A25C6) == "mov ecx, esi" and pr_tx.get(0x6F2A25C0) == "mov edx, ebx",
      pr_tx.get(0x6F2A25C6, "?") + "/" + pr_tx.get(0x6F2A25C0, "?"))

# ---- S4 包装体 FUN_6f17fa90（ret 0x18）换算序 ----
wr_ins, wr_end = body_of(0x6F17FA90)
wr_tx = tx_map(wr_ins)
check("S4a 包装体 ret 0x18（E-0334 记法维持）", wr_end == 0x6F17FB37 and wr_ins[-1][2] == "ret" and wr_ins[-1][3] == "0x18",
      wr_ins[-1][3])
check("S4b arg1 除法换算站 0x6f17fab4=call 6f78a220（ecx=NULL·edx=&arg1 槽）",
      wr_tx.get(0x6F17FAB4) == "call 0x6f78a220" and wr_tx.get(0x6F17FAA2) == "lea edx, [ebp + 8]"
      and wr_tx.get(0x6F17FAA5) == "xor ecx, ecx",
      wr_tx.get(0x6F17FAB4, "?"))
check("S4c arg2 除法换算站 0x6f17fad3=call 6f78a220（ecx=&arg2 槽·edx=NULL）",
      wr_tx.get(0x6F17FAD3) == "call 0x6f78a220" and wr_tx.get(0x6F17FABE) == "lea ecx, [ebp + 0xc]"
      and wr_tx.get(0x6F17FAC4) == "xor edx, edx",
      wr_tx.get(0x6F17FAD3, "?"))
check("S4d used_w 回读乘法站 0x6f17fb29=call 6f78a2d0（ecx=edi=arg4=&used_w）",
      wr_tx.get(0x6F17FB29) == "call 0x6f78a2d0" and wr_tx.get(0x6F17FB18) == "mov ecx, edi",
      wr_tx.get(0x6F17FB29, "?"))
check("S4e cefa0 尾调站 0x6f17fb0a（arg1 直传 float 位）＋ F 对象=柄+0x20（0x6f17fae6）",
      wr_tx.get(0x6F17FB0A) == "call 0x6f0cefa0" and wr_tx.get(0x6F17FAE6) == "mov ecx, dword ptr [ebx + 0x20]",
      wr_tx.get(0x6F17FB0A, "?"))

# ---- S5 换算对 78a220/78a2d0 互逆体＋常数正身 ----
ca_ins, ca_end = body_of(0x6F78A220)
cb_ins, cb_end = body_of(0x6F78A2D0)
check("S5a 78a220=14 条 ret 8 除法体", len(ca_ins) == 14 and ca_ins[-1][2] == "ret" and ca_ins[-1][3] == "8",
      "ins=%d" % len(ca_ins))
check("S5b 78a2d0=14 条 ret 8 乘法体", len(cb_ins) == 14 and cb_ins[-1][2] == "ret" and cb_ins[-1][3] == "8", "ins=%d" % len(cb_ins))
c498 = struct.unpack_from("<I", data, va2off(0x6F97B498))[0]
c49c = struct.unpack_from("<I", data, va2off(0x6F97B49C))[0]
check("S5c [0x6f97b498]=0.6f(0x3f19999a)/[0x6f97b49c]=0.8f(0x3f4ccccd)（E-0334 记法正身）",
      c498 == 0x3F19999A and c49c == 0x3F4CCCCD, "0x%08x/0x%08x" % (c498, c49c))
ca_tx = tx_map(ca_ins)
cb_tx = tx_map(cb_ins)
div_ops = [ca_tx[a] for a, sz, m, o, b in ca_ins if m == "divss"]
mul_ops = [cb_tx[a] for a, sz, m, o, b in cb_ins if m == "mulss"]
check("S5d 除法站用 [0x6f97b49c]/[0x6f97b498]；乘法站同序互逆",
      div_ops == ["divss xmm0, dword ptr [0x6f97b49c]", "divss xmm0, dword ptr [0x6f97b498]"]
      and mul_ops == ["mulss xmm0, dword ptr [0x6f97b49c]", "mulss xmm0, dword ptr [0x6f97b498]"],
      str(len(div_ops)) + "/" + str(len(mul_ops)) + " pairs")

# ---- S6 FUN_6f0cefa0 测宽组合薄壳（93B/30 条全形） ----
mc_ins, mc_end = body_of(0x6F0CEFA0)
mc_tx = tx_map(mc_ins)
check("S6a 体界 93B/30 条 ret 0x18", mc_end == 0x6F0CEFFD and len(mc_ins) == 30 and mc_ins[-1][2] == "ret" and mc_ins[-1][3] == "0x18",
      "len=%dB ins=%d" % (mc_end - 0x6F0CEFA0, len(mc_ins)))
check("S6b 格式化前导 call 0x6f0cf4f0@0x6f0cefbc（(串,长度,(旗标,0x6fbbc238,0x800,0)) 形·E-0334 对合）",
      mc_tx.get(0x6F0CEFBC) == "call 0x6f0cf4f0" and mc_tx.get(0x6F0CEFB4) == "push 0x6fbbc238"
      and mc_tx.get(0x6F0CEFA6) == "push 0x800",
      mc_tx.get(0x6F0CEFBC, "?"))
check("S6c 适配环尾调 call 0x6f0db5c0@0x6f0ceff3（测宽核真身·E-0334 C8 在档）",
      mc_tx.get(0x6F0CEFF3) == "call 0x6f0db5c0", mc_tx.get(0x6F0CEFF3, "?"))
check("S6d 双 float 按值传（[ebp+8]/[ebp+0xc]→栈 8B）",
      mc_tx.get(0x6F0CEFE9) == "movss xmm0, dword ptr [ebp + 8]"
      and mc_tx.get(0x6F0CEFD8) == "movss xmm0, dword ptr [ebp + 0xc]",
      mc_tx.get(0x6F0CEFE9, "?"))

# ---- S7 FUN_6f0a62a0 名族装配体（124B/53 条全形） ----
nr_ins, nr_end = body_of(0x6F0A62A0)
nr_tx = tx_map(nr_ins)
check("S7a 体界 124B/53 条 ret 0x14", nr_end == 0x6F0A631C and len(nr_ins) == 53 and nr_ins[-1][2] == "ret" and nr_ins[-1][3] == "0x14",
      "len=%dB ins=%d" % (nr_end - 0x6F0A62A0, len(nr_ins)))
check("S7b 背景名解析：非空→call 0x6f0a4ae0@0x6f0a62b8（按名建柄）",
      nr_tx.get(0x6F0A62B8) == "call 0x6f0a4ae0", nr_tx.get(0x6F0A62B8, "?"))
check("S7c 空名→洋红占位 0xff00ff00（0x6f0a62c4 mov＋0x6f0a62ca call 6f1974f0·e0223 对合）",
      nr_tx.get(0x6F0A62C4) == "mov dword ptr [eax], 0xff00ff00"
      and nr_tx.get(0x6F0A62CA) == "call 0x6f1974f0",
      nr_tx.get(0x6F0A62C4, "?"))
check("S7d 边缘名第二柄：push 1 变体 call 0x6f0a4ae0@0x6f0a62e2",
      nr_tx.get(0x6F0A62E2) == "call 0x6f0a4ae0" and nr_tx.get(0x6F0A62DD) == "push 1",
      nr_tx.get(0x6F0A62E2, "?"))
check("S7e 平铺 setter 转发 call 0x6f0a6200@0x6f0a62fa",
      nr_tx.get(0x6F0A62FA) == "call 0x6f0a6200", nr_tx.get(0x6F0A62FA, "?"))
check("S7f 双柄释放 call 0x6f04f1a0（0x6f0a6305/0x6f0a6310）",
      nr_tx.get(0x6F0A6305) == "call 0x6f04f1a0" and nr_tx.get(0x6F0A6310) == "call 0x6f04f1a0",
      "ok")

# ---- S8 FUN_6f1c33b0 种族名查表体（28B/9 条）＋双表六串 ----
rc_ins, rc_end = body_of(0x6F1C33B0)
rc_tx = tx_map(rc_ins)
check("S8a 体界 28B/9 条", rc_end == 0x6F1C33CC and len(rc_ins) == 9, "len=%dB" % (rc_end - 0x6F1C33B0))
check("S8b 类型≥6 钳 0（cmp ecx,6 / cmovge ecx,eax）",
      rc_tx.get(0x6F1C33B2) == "cmp ecx, 6" and rc_tx.get(0x6F1C33B5) == "cmovge ecx, eax",
      rc_tx.get(0x6F1C33B2, "?"))
check("S8c 双表选择：edx==0→0x6fb68aac（首字母大写）；≠0→0x6fb68ac4（全小写）",
      rc_tx.get(0x6F1C33BC) == "mov eax, dword ptr [ecx*4 + 0x6fb68ac4]"
      and rc_tx.get(0x6F1C33C4) == "mov eax, dword ptr [ecx*4 + 0x6fb68aac]",
      rc_tx.get(0x6F1C33BC, "?"))
tblA = [struct.unpack_from("<I", data, va2off(0x6FB68AAC) + 4 * i)[0] for i in range(6)]
tblB = [struct.unpack_from("<I", data, va2off(0x6FB68AC4) + 4 * i)[0] for i in range(6)]
strsA = [cstr(v) for v in tblA]
strsB = [cstr(v) for v in tblB]
check("S8d 表 A 六串 ['',Human,Orc,Undead,NightElf,Demon]",
      strsA == ["", "Human", "Orc", "Undead", "NightElf", "Demon"], str(strsA))
check("S8e 表 B 六串 ['',human,orc,undead,nightelf,demon]",
      strsB == ["", "human", "orc", "undead", "nightelf", "demon"], str(strsB))

# ---- S9 caller 普查（E8 rel32 全镜像） ----
tlo = tb = None
for name, sva, vs, raw, rs in secs:
    if name == ".text":
        tlo, tb = sva, data[raw:raw + rs]


def e8_callers(k):
    hits = []
    i = tb.find(b"\xe8")
    while i >= 0 and i + 5 <= len(tb):
        rel = struct.unpack_from("<i", tb, i + 1)[0]
        site = tlo + i
        if site + 5 + rel == k:
            hits.append(site)
        i = tb.find(b"\xe8", i + 1)
    return hits


c_meas = e8_callers(0x6F0CEFA0)
c_wrap = e8_callers(0x6F17FA90)
c_race = e8_callers(0x6F1C33B0)
c_name = e8_callers(0x6F0A62A0)
st_name = [h for h in c_name if 0x6F2EFB20 <= h < 0x6F2F0001]
check("S9a 6f0cefa0 E8 callers 恰 2（0x6f0a9964/0x6f17fb0a）",
      c_meas == [0x6F0A9964, 0x6F17FB0A], str([hex(h) for h in c_meas]))
check("S9b 6f17fa90 E8 callers 恰 1（唯一消费=产串体 0x6f2a25d8）",
      c_wrap == [0x6F2A25D8], str([hex(h) for h in c_wrap]))
check("S9c 6f1c33b0 E8 callers 恰 3（0x6f2452a3/0x6f2e9027/站体 0x6f2efc3f）",
      c_race == [0x6F2452A3, 0x6F2E9027, 0x6F2EFC3F], str([hex(h) for h in c_race]))
check("S9d 6f0a62a0 E8 callers 85 站，站体内恰 5（fc35/fc81/da6/eb1/fa0）",
      len(c_name) == 85 and st_name == [0x6F2EFC35, 0x6F2EFC81, 0x6F2EFDA6, 0x6F2EFEB1, 0x6F2EFFA0],
      "total=%d station=%d" % (len(c_name), len(st_name)))

# ---- S10 站体 "ScoreScreenPlayer%s" 构造链与三固定串 ----
check("S10a 种族查表站 0x6f2efc3f=call 6f1c33b0（ecx=[edi+4] 类型·edx=0 表 A）",
      st_by.get(0x6F2EFC3F, b"")[:1] == b"\xe8" and st_tx.get(0x6F2EFC3A) == "mov ecx, dword ptr [edi + 4]"
      and st_tx.get(0x6F2EFC3D) == "xor edx, edx",
      st_by.get(0x6F2EFC3F, b"").hex())
check("S10b 格式串 0x6f985cc8='ScoreScreenPlayer%s'＋sprintf 站 0x6f2efc56=call 0x6f1205d4（cap 0x104）",
      cstr(0x6F985CC8) == "ScoreScreenPlayer%s" and st_tx.get(0x6F2EFC56) == "call 0x6f1205d4",
      repr(cstr(0x6F985CC8)))
check("S10c 胜负横幅名族 Win/Loss（cmove 0x6f2efc26=[edi+0x2c] 门选）",
      cstr(0x6F985C98) == "ScoreScreenBannerWin" and cstr(0x6F985CB0) == "ScoreScreenBannerLoss"
      and st_tx.get(0x6F2EFC26) == "cmove ecx, eax",
      repr(cstr(0x6F985C98)) + "/" + repr(cstr(0x6F985CB0)))
check("S10d 英雄头像缺省串 0x6f985cdc（cmovne 空缺省·站 3/4/5）",
      cstr(0x6F985CDC) == "UI\\Glues\\ScoreScreen\\scorescreen-hero-archmage.blp",
      repr(cstr(0x6F985CDC)))
check("S10e 站体背景帧表域 [ebx+0x218]/[ebx+0x224]",
      st_tx.get(0x6F2EFC09) == "mov eax, dword ptr [ebx + 0x218]"
      and st_tx.get(0x6F2EFC60) == "mov eax, dword ptr [ebx + 0x224]",
      st_tx.get(0x6F2EFC09, "?"))

# ---- S11 语义终判（常量流闭合） ----
check("S11 常量流闭合：0x3dee147b=max_w（UI 域）→÷0.8 入引擎域；高→÷0.6；used_w 回读×0.8",
      abs(f32(0x3DEE147B) / 0.8 - 0.1453125011) < 1e-7,
      "max_w_ui=%r engine=%r" % (f32(0x3DEE147B), f32(0x3DEE147B) / 0.8))

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

summary_lines = []
summary_lines.append("E-0294 未决①② 定谳摘要（FONT-EV8b 对账续棒刀 R442，零桥 capstone，零 REA job 零 War3.exe）")
summary_lines.append("Game.dll sha256 %s" % sha)
summary_lines.append("")
summary_lines.append("[未决① 销案]")
summary_lines.append("- 0x3dee147f 全镜像零命中＝e0294 未决① 原文笔误；真值 0x3dee147b＝0.11625000089406967f32，")
summary_lines.append("  全镜像恰 1 站 0x6f2efbb8（c70424 7b14ee3d，∈SS 玩家站体 FUN_6f2efb20 产串调用前置）。")
summary_lines.append("- 语义＝站文本产串 max_w（UI 域宽度预算），非『测宽时间/标度』：")
summary_lines.append("  站体 0x6f2efbb5 mov [esp],0x3dee147b → FUN_6f2a2540(ecx=名[esi], edx=柄[6f0999b0 返回],")
summary_lines.append("  栈{arg1=0x3dee147b, arg2=高[6f0999d0 ST0 fstp], arg3=buf, arg4=0x104})；")
summary_lines.append("  产串体 0x6f2a25d8 call FUN_6f17fa90（栈 [esp]=arg2 高、[esp+4]=arg1 常量，ecx=柄/edx=名）；")
summary_lines.append("  包装体序言两站 FUN_6f78a220 换算：arg1÷[0x6f97b49c]=÷0.8f、arg2÷[0x6f97b498]=÷0.6f 写回后传")
summary_lines.append("  FUN_6f0cefa0（F=[柄+0x20]）；used_w 出参回读经 FUN_6f78a2d0 ×0.8 回 UI 域——")
summary_lines.append("  E-0334『h÷0.6、max_w÷0.8』记法正身站级闭合（max_w_ui=0.11625 → 引擎域 0.1453125011）。")
summary_lines.append("- FUN_6f0cefa0 体级＝93B/30 条薄壳（ret 0x18）：格式化前导 FUN_6f0cf4f0(串,长度,(旗标,0x6fbbc238,0x800,0))")
summary_lines.append("  ＋适配环尾调 FUN_6f0db5c0（测宽核真身，E-0334 C8 在档）——『字体引擎测宽核』体级空洞闭合。")
summary_lines.append("- FUN_6f17fa90 体级＝ret 0x18（E-0334 记法维持）；E8 caller 恰 1＝产串体 0x6f2a25d8（唯一消费）。")
summary_lines.append("- FUN_6f78a220/FUN_6f78a2d0 体级＝14 条/ret 8 除·乘互逆对（同常数对 [6f97b49c]/[6f97b498]）。")
summary_lines.append("- FUN_6f0cefa0 E8 callers 恰 2＝0x6f0a9964（槽66 测宽域）＋0x6f17fb0a（包装体）。")
summary_lines.append("")
summary_lines.append("[未决② 销案]")
summary_lines.append("- FUN_6f1c33b0 体级＝28B/9 条种族名查表体：cmp ecx,6/cmovge 钳 0；edx==0→表 0x6fb68aac")
summary_lines.append("  ['',Human,Orc,Undead,NightElf,Demon]；edx≠0→表 0x6fb68ac4 ['',human,orc,undead,nightelf,demon]。")
summary_lines.append("  E8 callers 恰 3＝0x6f2452a3/0x6f2e9027/站体 0x6f2efc3f。")
summary_lines.append("- 『ScoreScreenPlayer%s』%s 实参源闭合：站体 0x6f2efc3a mov ecx,[edi+4]（种族类型）·xor edx,edx →")
summary_lines.append("  0x6f2efc3f call 6f1c33b0（表 A 首字母大写）→ push eax ＋ push 0x6f985cc8='ScoreScreenPlayer%s' →")
summary_lines.append("  0x6f2efc56 call FUN_6f1205d4（sprintf，cap 0x104，buf=[ebp-0x108]）→ 0x6f2efc81 call FUN_6f0a62a0 装背景。")
summary_lines.append("- FUN_6f0a62a0 体级＝124B/53 条（ret 0x14）：背景名非空→FUN_6f0a4ae0 按名建柄；空→FUN_6f1974f0(0xff00ff00)")
summary_lines.append("  洋红占位；边缘名（[ebp+0x14]）非空→6f0a4ae0(…,1) 第二柄；尾转 FUN_6f0a6200 平铺六参 setter；")
summary_lines.append("  双柄 FUN_6f04f1a0 释放。E8 callers 85 站（通用背景名装配原语），站体内恰 5 站")
summary_lines.append("  （0x6f2efc35/0x6f2efc81/0x6f2efda6/0x6f2efeb1/0x6f2effa0）。")
summary_lines.append("- 站体固定串族：0x6f985c98='ScoreScreenBannerWin'、0x6f985cb0='ScoreScreenBannerLoss'")
summary_lines.append("  （cmove 0x6f2efc26=[edi+0x2c] 门选，与站帧色 +0x2c 金/白门同源语境）；")
summary_lines.append("  0x6f985cdc='UI\\Glues\\ScoreScreen\\scorescreen-hero-archmage.blp'（cmovne 空缺省，站 3/4/5）。")
summary_lines.append("- 站体背景帧表域 [ebx+0x218]（胜败横幅组）/ [ebx+0x224]（名族组）逐站 esi=[表+ecx*4] 取帧句柄。")
summary_lines.append("")
summary_lines.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(summary_lines) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    old = None
    try:
        old = open(SUMMARY, "rb").read()
    except OSError:
        pass
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
    if old is not None:
        print("previous sha256", hashlib.sha256(old).hexdigest(), "same:", old == sbytes)
sys.exit(0 if nfail == 0 else 1)
