# -*- coding: utf-8 -*-
# probe_e0294_reglookup_r462.py -- MENU-MEASURE-EV 续棒七 R462 探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：R447① 六查表原语体级闭合＝332a80/332f60 extent 补钉＋三出口＋孪生 byte diff／327020/322c30 own-body 新钉＋同构孪生／
#     022250/022160 extent 补钉＋单域勘正候选／caller 普查。
# 用法：python -I probe_e0294_reglookup_r462.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-reglookup-r462.txt"

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


gdata = open(GAME, "rb").read()
check("S0 Game.dll sha256", hashlib.sha256(gdata).hexdigest() == GAME_SHA, "ok")


def pe_layout(d):
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((base + va, vs, raw, rs))
    return secs


gsecs = pe_layout(gdata)


def va2off(v):
    for sva, vs, raw, rs in gsecs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm_range(entry, end):
    o = va2off(entry)
    code = gdata[o:o + (end - entry)]
    return [(it.address, it.size, it.mnemonic, it.op_str, it.bytes)
            for it in md.disasm(code, entry)]


def tx_map(ins):
    return {a: (m + " " + o) for a, sz, m, o, b in ins}


def census(fn):
    callers = []
    for sva, vs, raw, rs in gsecs:
        n = min(vs, rs)
        blob = gdata[raw:raw + n]
        for i in range(len(blob) - 5):
            if blob[i] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if sva + i + 5 + rel == fn:
                    callers.append(sva + i)
    return callers


# ---- S1 FUN_6f022250 优先域命中谓词体 ----
ins = disasm_range(0x6F022250, 0x6F022276)
t = tx_map(ins)
tend = ins[-1][0] + ins[-1][1]
check("S1a extent [0x6f022250,0x6f022276) 38B/16 条·单出口 ret 8@0x6f022273（je 0x6f022276＝出口汇入同一 ret）",
      tend == 0x6F022276 and (tend - 0x6F022250) == 38 and len(ins) == 16
      and t.get(0x6F022273) == "ret 8",
      "len=%dB ins=%d" % (tend - 0x6F022250, len(ins)))
check("S1b 单域读法＝仅 [esi+4] 优先子域@0x6f022256（this+8 回退子域体内不可见＝e0134『两子域序查』勘正候选·登记待裁定）"
      "＋6f6d5df0 命中谓词站@0x6f022263（栈{arg2,arg1}·e0134 薄壳既档）＋命中 eax=1",
      t.get(0x6F022256) == "mov ecx, dword ptr [esi + 4]"
      and t.get(0x6F02225D) == "push dword ptr [ebp + 0xc]"
      and t.get(0x6F022260) == "push dword ptr [ebp + 8]"
      and t.get(0x6F022263) == "call 0x6f6d5df0"
      and t.get(0x6F02226C) == "mov eax, 1",
      "ok")

# ---- S2 FUN_6f022160 优先域取值体 ----
ins2 = disasm_range(0x6F022160, 0x6F022194)
t2 = tx_map(ins2)
tend2 = ins2[-1][0] + ins2[-1][1]
check("S2a extent [0x6f022160,0x6f022194) 52B/26 条·单出口 ret 0xc@0x6f022191",
      tend2 == 0x6F022194 and (tend2 - 0x6F022160) == 52 and len(ins2) == 26
      and t2.get(0x6F022191) == "ret 0xc",
      "len=%dB ins=%d" % (tend2 - 0x6F022160, len(ins2)))
check("S2b 单域＋取值链＝[esi+4]@0x6f02216e·6f6d5df0 命中@0x6f022177→6f6d0c80 取值站@0x6f022188"
      "（栈{arg3,arg2,arg1}·ecx=[esi+4] 同域）＝e0134『命中谓词/取值均为 FUN_6f18b190 薄壳』既档对合",
      t2.get(0x6F02216E) == "mov ecx, dword ptr [esi + 4]"
      and t2.get(0x6F022177) == "call 0x6f6d5df0"
      and t2.get(0x6F022188) == "call 0x6f6d0c80"
      and t2.get(0x6F022183) == "mov ecx, dword ptr [esi + 4]",
      "ok")

# ---- S3 FUN_6f332a80 组查名体 extent 补钉＋三出口 ----
A80, A80_END = 0x6F332A80, 0x6F332AF3
ins3 = disasm_range(A80, A80_END)
t3 = tx_map(ins3)
tend3 = ins3[-1][0] + ins3[-1][1]
rets3 = [a for a, sz, m, o, b in ins3 if m == "ret"]
check("S3a extent 补钉＝[0x6f332a80,0x6f332af3) 115B/50 条·三出口全 ret 4 {空表早退 0x6f332a90/miss 0x6f332ae7/命中 0x6f332af0}"
      "＝e0147『RET 0x4 三出口』既档·extent 数值本刀补钉",
      tend3 == A80_END and (tend3 - A80) == 115 and len(ins3) == 50
      and rets3 == [0x6F332A90, 0x6F332AE7, 0x6F332AF0]
      and all(t3.get(a) == "ret 4" for a in rets3)
      and gdata[va2off(A80_END)] == 0xCC,
      "len=%dB ins=%d rets=%s" % (tend3 - A80, len(ins3), ",".join(hex(a) for a in rets3)))
check("S3b 全式站级＝空表门 cmp [ebx+0x24],-1@0x6f332a86·哈希 call 0x6f120694@0x6f332a98（→edi）·掩码 and ecx,[ebx+0x24]@0x6f332aa1·"
      "桶基 [ebx+0x1c]@0x6f332aa7·桶项 {+8 计数,+4 步进}·节点双门 {+4==edi@0x6f332ab2·0x6f120682(名串,名,0x7fffffff)@0x6f332ac2}·"
      "命中 eax=esi@0x6f332aeb＝e0134 全式/e0147 汇编钉逐站对合零漂移",
      t3.get(0x6F332A86) == "cmp dword ptr [ebx + 0x24], -1"
      and t3.get(0x6F332A98) == "call 0x6f120694"
      and t3.get(0x6F332AA1) == "and ecx, dword ptr [ebx + 0x24]"
      and t3.get(0x6F332AA7) == "mov ecx, dword ptr [ebx + 0x1c]"
      and t3.get(0x6F332AB2) == "cmp dword ptr [esi + 4], edi"
      and t3.get(0x6F332AC2) == "call 0x6f120682"
      and t3.get(0x6F332AEB) == "mov eax, esi",
      "ok")
c3 = census(A80)
check("S3c caller 普查（E8+E9 双码）＝7 站 {0x6f324161/0x6f324187/0x6f3241e9∈FUN_6f324120 帯·0x6f324b22/0x6f324b48/0x6f324b79∈FUN_6f324ad0·"
      "0x6f325629∈Default 查名微体（R450⑤）}＝e0134 五查询点读法以本站级表为准",
      c3 == [0x6F324161, 0x6F324187, 0x6F3241E9, 0x6F324B22, 0x6F324B48, 0x6F324B79, 0x6F325629],
      ",".join(hex(c) for c in c3))

# ---- S4 FUN_6f332f60 克隆体＋byte diff ----
F60, F60_END = 0x6F332F60, 0x6F332FD3
ins4 = disasm_range(F60, F60_END)
t4 = tx_map(ins4)
tend4 = ins4[-1][0] + ins4[-1][1]
a = gdata[va2off(A80):va2off(A80) + 115]
f = gdata[va2off(F60):va2off(F60) + 115]
diffs = [i for i in range(115) if a[i] != f[i]]
check("S4a extent [0x6f332f60,0x6f332fd3) 115B/50 条·三出口同构·与 332a80 byte diff＝4 字节全为两处 call rel32 重定位"
      "（off25/26=6f120694 rel32·off67/68=6f120682 rel32）＝e0134『字节级同体（克隆副本）』读法精化＝逐指令同构克隆（非同字节）",
      tend4 == F60_END and (tend4 - F60) == 115 and len(ins4) == 50 and diffs == [25, 26, 67, 68],
      "diffs=%s" % diffs)
c4 = census(F60)
check("S4b caller＝恰 1 站 0x6f326236（∈FUN_6f326230 组入口尾调链）＝e0134『callers=[0x6f326230] 唯一』既档对合",
      c4 == [0x6F326236], hex(c4[0]) if c4 else "none")

# ---- S5 FUN_6f327020 平键查表惰建体 own-body 新钉 ----
T20, T20_END = 0x6F327020, 0x6F327096
ins5 = disasm_range(T20, T20_END)
t5 = tx_map(ins5)
tend5 = ins5[-1][0] + ins5[-1][1]
check("S5a extent＝[0x6f327020,0x6f327096) 118B/50 条·bare ret@0x6f327095（尾段）·序言 push ecx 局部 [ebp-4]=ecx@0x6f32702c",
      tend5 == T20_END and (tend5 - T20) == 118 and len(ins5) == 50
      and t5.get(0x6F327095) == "ret " and t5.get(0x6F32702C) == "mov dword ptr [ebp - 4], ebx",
      "len=%dB ins=%d" % (tend5 - T20, len(ins5)))
check("S5b 全式＝6f17a710 哈希站@0x6f32702f（→edi）·全局三元组 {掩码 [0x6fbe6138]@0x6f327036·-1 空门@0x6f32703b·桶基 [0x6fbe6130]@0x6f327040}·"
      "桶走查 {桶项+8 计数@0x6f32704e·节点+4==edi@0x6f327058·节点+0x18==[ebp-4]@0x6f32705d 命中出}·"
      "miss 惰建＝6f32d970(ecx=0x6fbe6114, 栈{0,0,edi})@0x6f327076→节点写 {+4=edi@0x6f327080·+0x18=[ebp-4]@0x6f327086}→vt[0] call [edx]@0x6f32708b→eax=esi@0x6f32708e",
      t5.get(0x6F32702F) == "call 0x6f17a710" and t5.get(0x6F327036) == "mov eax, dword ptr [0x6fbe6138]"
      and t5.get(0x6F327040) == "mov ecx, dword ptr [0x6fbe6130]"
      and t5.get(0x6F327076) == "call 0x6f32d970"
      and t5.get(0x6F327080) == "mov dword ptr [esi + 4], edi"
      and t5.get(0x6F32708B) == "call dword ptr [edx]",
      "ok")
c5 = census(T20)
check("S5c caller 普查＝117 站（0x6f31f..0x6f32 带·清单首 8 站钉）", len(c5) == 117
      and c5[:8] == [0x6F31F315, 0x6F31F805, 0x6F3221E5, 0x6F322205, 0x6F322E18, 0x6F322E45, 0x6F323025, 0x6F323048],
      "n=%d" % len(c5))

# ---- S6 FUN_6f322c30 scriptName 查表孪生 own-body 新钉 ----
C30, C30_END = 0x6F322C30, 0x6F322CA6
ins6 = disasm_range(C30, C30_END)
t6 = tx_map(ins6)
tend6 = ins6[-1][0] + ins6[-1][1]
a6 = gdata[va2off(T20):va2off(T20) + 118]
b6 = gdata[va2off(C30):va2off(C30) + 118]
d6 = [i for i in range(118) if a6[i] != b6[i]]
check("S6a extent＝[0x6f322c30,0x6f322ca6) 118B/50 条·bare ret@0x6f322ca5·与 327020 byte diff＝7 字节全为重定位"
      "（off16/17=6f17a710 rel32·off23=[ebp-4] encode·off34=掩码 imm32·off82=插入器 rel32·off87/88=宿主 imm32）＝同构孪生",
      tend6 == C30_END and (tend6 - C30) == 118 and len(ins6) == 50 and d6 == [16, 17, 23, 34, 82, 87, 88],
      "diffs=%s" % d6)
check("S6b 全局三元组＝{掩码 [0x6fbe6160]@0x6f322c46·桶基 [0x6fbe6158]@0x6f322c50·宿主 0x6fbe613c@0x6f322c81·插入器 6f32d330@0x6f322c86}"
      "（对合 327020 的 {0x6fbe6138/6fbe6130/0x6fbe6114/6f32d970}）＝scriptName 查表域孪生（R447②『scriptName→6f322c30→+0x78』调用面既档）",
      t6.get(0x6F322C46) == "mov eax, dword ptr [0x6fbe6160]"
      and t6.get(0x6F322C50) == "mov ecx, dword ptr [0x6fbe6158]"
      and t6.get(0x6F322C81) == "mov ecx, 0x6fbe613c"
      and t6.get(0x6F322C86) == "call 0x6f32d330",
      "ok")
c6 = census(C30)
check("S6c caller 普查＝124 站（首 8 站钉·0x6f2487d9∈0x6f24 带）", len(c6) == 124
      and c6[:8] == [0x6F2487D9, 0x6F322D7B, 0x6F322DD8, 0x6F322E68, 0x6F322E95, 0x6F323115, 0x6F323138, 0x6F323178],
      "n=%d" % len(c6))

# ---- 汇总 ----
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R447① 六查表原语体级闭合摘要（MENU-MEASURE-EV 续棒七 R462，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[既档引用即闭（两件·不重证）]")
L.append("- FUN_6f332a80 全式＝e0134 全式＋e0147 汇编钉既档（桶掩码→Ordinal_590 哈希→开链→节点双门→节点布局 {+4 hash,+0x18 名,+0x1c 柄}）＝本刀 extent/三出口站址补钉＋caller 站级表更新。")
L.append("- FUN_6f332f60＝e0134『≡332a80 字节级同体（克隆副本）·callers=[0x6f326230] 唯一』既档＝本刀 extent 补钉＋diff 精化。")
L.append("")
L.append("[extent/全形补钉（六体）]")
L.append("- FUN_6f022250 [0x6f022250,0x6f022276) 38B/16 条·单出口 ret 8＝优先域命中谓词体（ecx=域对象·[esi+4] 子域·6f6d5df0(名·栈{arg1,arg2}) 命中→eax=1）。")
L.append("- FUN_6f022160 [0x6f022160,0x6f022194) 52B/26 条·单出口 ret 0xc＝优先域取值体（6f6d5df0 命中→6f6d0c80(栈{arg1,arg2,arg3}·ecx 同域) 取值返回）。")
L.append("- FUN_6f332a80 [0x6f332a80,0x6f332af3) 115B/50 条·三出口全 ret 4 {空表早退 0x6f332a90/miss 0x6f332ae7/命中 0x6f332af0}。")
L.append("- FUN_6f332f60 [0x6f332f60,0x6f332fd3) 115B/50 条·三出口同构。")
L.append("- FUN_6f327020 [0x6f327020,0x6f327096) 118B/50 条·bare ret＝平键查表惰建体。")
L.append("- FUN_6f322c30 [0x6f322c30,0x6f322ca6) 118B/50 条·bare ret＝scriptName 查表惰建孪生。")
L.append("")
L.append("[孪生精化]")
L.append("- 332f60 vs 332a80：byte diff 4 字节·全为两处 call rel32 重定位（6f120694/6f120682）＝逐指令同构克隆（e0134『字节级同体』读法精化＝克隆非同字节）。")
L.append("- 322c30 vs 327020：byte diff 7 字节·全为重定位＋全局三元组差＝同构孪生。全局族＝平键域 {掩码 0x6fbe6138/桶基 0x6fbe6130/宿主 0x6fbe6114/插入器 6f32d970} vs scriptName 域 {0x6fbe6160/0x6fbe6158/0x6fbe613c/6f32d330}。")
L.append("- 六体共同骨架（327020/322c30）＝哈希（6f17a710）→掩码桶走查（桶项 {+8 计数,+4 步进}·节点 {+4 键,+0x18 值}）→miss 惰建（插入器+vt[0] 调用）→返回节点。")
L.append("")
L.append("[勘正候选（登记待裁定·不改 e0134 原文）]")
L.append("- e0134『CustomSkin 域（FUN_6f022250/6f022160）：this+4/this+8 两子域序查』＝两体真字节各仅 [esi+4] 优先子域（this+8 体内不可见）＝『两子域序查』若指两体内部则与字节不符（回退域由调用方序实现）＝勘正候选登记·消费窗以单域读法为准。")
L.append("")
L.append("[caller 普查（E8+E9 双码）]")
L.append("- 022250＝18 站（0x6f029/0x6f02a 带）；022160＝2 站 {0x6f324aff/0x6f32523a}；327020＝117 站（0x6f31f..0x6f32 带）；322c30＝124 站（0x6f2487d9/0x6f322..0x6f323 带）；")
L.append("- 332a80＝7 站 {0x6f324161/0x6f324187/0x6f3241e9∈FUN_6f324120 带·0x6f324b22/0x6f324b48/0x6f324b79∈FUN_6f324ad0·0x6f325629∈Default 查名微体}＝e0134 五查询点读法以本站级表为准；332f60＝1 站 0x6f326236＝e0134 既档对合。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- FUN_6f324120（332a80 三站宿主带·324ad0 前邻）＝注册表域按需；6f17a710/6f32d970/6f32d330/6f6d5df0/6f6d0c80 五 callee own-body＝按需；")
L.append("- 全局三元组 {0x6fbe6114/6130/6138 与 0x6fbe613c/6158/6160} 运行期填充谱＝运行期按需；R447②（224 站逐宿主）＝互避区原样。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
