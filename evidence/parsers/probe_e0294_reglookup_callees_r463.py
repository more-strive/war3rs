# -*- coding: utf-8 -*-
# probe_e0294_reglookup_callees_r463.py -- MENU-MEASURE-EV 续跑二 R463 探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：R462 沿留④兑现＝五 callee own-body 体级（6f17a710 哈希核/6f32d970+6f32d330 GetOrAdd 核孪生/6f6d5df0 布尔化谓词/6f6d0c80 取值薄壳）
#     ＋全局三元组六址 abs32 普查（静态写站面）。
# 用法：python -I probe_e0294_reglookup_callees_r463.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-reglookup-callees-r463.txt"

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


# ---- S1 FUN_6f17a710 哈希核 own-body ----
H, H_END = 0x6F17A710, 0x6F17A75D
ins = disasm_range(H, H_END)
t = tx_map(ins)
tend = ins[-1][0] + ins[-1][1]
check("S1a extent＝[0x6f17a710,0x6f17a75d) 77B/31 条·bare ret@0x6f17a75c（H 空间裁至 int3 垫）",
      tend == H_END and (tend - H) == 77 and len(ins) == 31
      and t.get(0x6F17A75C) in ("ret", "ret "),
      "len=%dB ins=%d" % (tend - H, len(ins)))
check("S1b 哈希核字节级＝ecx 解引 mov ebx,[ecx]@0x6f17a711（键=指向 fourCC 的指针）·初值 esi=0x7fed7fed@0x6f17a714/"
      "edi=0xeeeeeeee@0x6f17a71a·查表差分 mov ecx,[ecx*4+0x6f964420]@0x6f17a735−sub [eax*4+0x6f964420]@0x6f17a73c"
      "（表 0x6f964420 256 项 dword·[高4位]−[低4位]）·每字节环 xor esi,ecx@0x6f17a743/lea edi,[esi+3]@0x6f17a74e·"
      "返回 eax=esi@0x6f17a758",
      t.get(0x6F17A711) == "mov ebx, dword ptr [ecx]"
      and t.get(0x6F17A714) == "mov esi, 0x7fed7fed"
      and t.get(0x6F17A71A) == "mov edi, 0xeeeeeeee"
      and t.get(0x6F17A735) == "mov ecx, dword ptr [ecx*4 + 0x6f964420]"
      and t.get(0x6F17A73C) == "sub ecx, dword ptr [eax*4 + 0x6f964420]"
      and t.get(0x6F17A743) == "xor esi, ecx"
      and t.get(0x6F17A74E) == "lea edi, [esi + 3]"
      and t.get(0x6F17A758) == "mov eax, esi"
      and t.get(0x6F17A75C) in ("ret", "ret "),
      "ok")
c1 = census(H)
check("S1c caller 普查＝" + str(len(c1)) + " 站（首站钉 0x6f322c3f/0x6f32702f 双惰建体＋E-0258 族）",
      len(c1) >= 2 and 0x6F322C3F in c1 and 0x6F32702F in c1,
      "n=%d" % len(c1))

# ---- S2 FUN_6f6d5df0 命中谓词薄壳（布尔化） ----
P, P_END = 0x6F6D5DF0, 0x6F6D5E0D
ins2 = disasm_range(P, P_END)
t2 = tx_map(ins2)
tend2 = ins2[-1][0] + ins2[-1][1]
check("S2a extent＝[0x6f6d5df0,0x6f6d5e0d) 29B/12 条·ret 8@0x6f6d5e0a",
      tend2 == P_END and (tend2 - P) == 29 and len(ins2) == 12
      and t2.get(0x6F6D5E0A) == "ret 8",
      "len=%dB ins=%d" % (tend2 - P, len(ins2)))
check("S2b 全形＝edx=[ebp+8]@0x6f6d5df3·ecx=[ecx+4] thiscall 换参（子域→6f18b190 this）@0x6f6d5df6·"
      "call 6f18b190(ecx=子域, edx=arg1, 栈{0, arg2})@0x6f6d5dfe·布尔化三站 neg eax/sbb eax,eax/neg eax"
      "@0x6f6d5e03/05/07＝非零→1/零→0",
      t2.get(0x6F6D5DF3) == "mov edx, dword ptr [ebp + 8]"
      and t2.get(0x6F6D5DF6) == "mov ecx, dword ptr [ecx + 4]"
      and t2.get(0x6F6D5DF9) == "push 0"
      and t2.get(0x6F6D5DFB) == "push dword ptr [ebp + 0xc]"
      and t2.get(0x6F6D5DFE) == "call 0x6f18b190"
      and t2.get(0x6F6D5E03) == "neg eax" and t2.get(0x6F6D5E05) == "sbb eax, eax"
      and t2.get(0x6F6D5E07) == "neg eax",
      "ok")

# ---- S3 FUN_6f6d0c80 取值薄壳 ----
V, V_END = 0x6F6D0C80, 0x6F6D0C98
ins3 = disasm_range(V, V_END)
t3 = tx_map(ins3)
tend3 = ins3[-1][0] + ins3[-1][1]
check("S3 extent＝[0x6f6d0c80,0x6f6d0c98) 24B/9 条·ret 0xc@0x6f6d0c95·全形＝push [ebp+0x10]@0x6f6d0c83/"
      "edx=[ebp+8]@0x6f6d0c86/push [ebp+0xc]@0x6f6d0c89/ecx=[ecx+4]@0x6f6d0c8c/call 6f18b190@0x6f6d0c8f"
      "＝eax=6f18b190 返回直通（无布尔化）",
      tend3 == V_END and (tend3 - V) == 24 and len(ins3) == 9
      and t3.get(0x6F6D0C95) == "ret 0xc"
      and t3.get(0x6F6D0C83) == "push dword ptr [ebp + 0x10]"
      and t3.get(0x6F6D0C86) == "mov edx, dword ptr [ebp + 8]"
      and t3.get(0x6F6D0C89) == "push dword ptr [ebp + 0xc]"
      and t3.get(0x6F6D0C8C) == "mov ecx, dword ptr [ecx + 4]"
      and t3.get(0x6F6D0C8F) == "call 0x6f18b190",
      "len=%dB ins=%d" % (tend3 - V, len(ins3)))

# ---- S4 FUN_6f32d970 GetOrAdd 核（平键域插入器） ----
D1, D1_END = 0x6F32D970, 0x6F32DA0C
ins4 = disasm_range(D1, D1_END)
t4 = tx_map(ins4)
tend4 = ins4[-1][0] + ins4[-1][1]
check("S4a extent＝[0x6f32d970,0x6f32da0c) 156B/64 条·ret 0xc@0x6f32da09",
      tend4 == D1_END and (tend4 - D1) == 156 and len(ins4) == 64
      and t4.get(0x6F32DA09) == "ret 0xc",
      "len=%dB ins=%d" % (tend4 - D1, len(ins4)))
check("S4b 全形＝空表门 cmp [esi+0x24],-1@0x6f32d978→扩容 call 0x6f32a250@0x6f32d97e·"
      "溢出保障 call 0x6f330850@0x6f32d98e（edi=键&掩码 修正）·桶走查 lea ecx,[edi+edi*2]@0x6f32d99f"
      "（桶项 stride 12）·GetOrAdd 虚调 call dword ptr [edx+4]@0x6f32d9b0（栈{桶基,arg2,arg3}·edx=[esi] 宿主 vt）·"
      "失败回退 lea edx,[esi+8]@0x6f32d9c0（宿主头框）＝E-0157 GetOrAdd 核族同形",
      t4.get(0x6F32D978) == "cmp dword ptr [esi + 0x24], -1"
      and t4.get(0x6F32D97E) == "call 0x6f32a250"
      and t4.get(0x6F32D98E) == "call 0x6f330850"
      and t4.get(0x6F32D99F) == "lea ecx, [edi + edi*2]"
      and t4.get(0x6F32D9B0) == "call dword ptr [edx + 4]"
      and t4.get(0x6F32D9C0) == "lea edx, [esi + 8]",
      "ok")
check("S4c 头插法链重挂五站族＝mov edi,[edx]@0x6f32d9c3·mov [ecx],edi@0x6f32d9db·mov ecx,[edx]@0x6f32d9dd·"
      "mov eax,[edx+4]@0x6f32d9df·mov [edx+4],eax@0x6f32d9fb（旧头摘下挂新节点·新节点+4=旧头）",
      t4.get(0x6F32D9C3) == "mov edi, dword ptr [edx]"
      and t4.get(0x6F32D9DB) == "mov dword ptr [ecx], edi"
      and t4.get(0x6F32D9DD) == "mov ecx, dword ptr [edx]"
      and t4.get(0x6F32D9DF) == "mov eax, dword ptr [edx + 4]"
      and t4.get(0x6F32D9FB) == "mov dword ptr [edx + 4], eax",
      "ok")

# ---- S5 FUN_6f32d330 GetOrAdd 核孪生（scriptName 域插入器） ----
D2, D2_END = 0x6F32D330, 0x6F32D3CC
ins5 = disasm_range(D2, D2_END)
t5 = tx_map(ins5)
tend5 = ins5[-1][0] + ins5[-1][1]
a5 = gdata[va2off(D1):va2off(D1) + 156]
b5 = gdata[va2off(D2):va2off(D2) + 156]
d5 = [i for i in range(156) if a5[i] != b5[i]]
check("S5a extent＝[0x6f32d330,0x6f32d3cc) 156B/64 条·ret 0xc@0x6f32d3c9·与 6f32d970 byte diff 全为"
      "扩容器/保障器 rel32 重定位", tend5 == D2_END and (tend5 - D2) == 156 and len(ins5) == 64
      and t5.get(0x6F32D3C9) == "ret 0xc"
      and all(i in (16, 31, 32) for i in d5),
      "len=%dB ins=%d diffs=%s" % (tend5 - D2, len(ins5), d5))
check("S5b 孪生差站＝扩容 call 0x6f329d10@0x6f32d33e（vs 0x6f32a250）·保障 call 0x6f330070@0x6f32d34e（vs 0x6f330850）",
      t5.get(0x6F32D33E) == "call 0x6f329d10" and t5.get(0x6F32D34E) == "call 0x6f330070",
      "ok")

# ---- S6 全局三元组六址 abs32 普查（静态写站面） ----
def absrefs(gaddr):
    pat = struct.pack("<I", gaddr)
    hits = []
    for sva, vs, raw, rs in gsecs:
        n = min(vs, rs)
        blob = gdata[raw:raw + n]
        j = 0
        while True:
            j = blob.find(pat, j)
            if j < 0:
                break
            hits.append(sva + j)
            j += 1
    return hits


r6114 = absrefs(0x6FBE6114)
r6130 = absrefs(0x6FBE6130)
r6138 = absrefs(0x6FBE6138)
r613c = absrefs(0x6FBE613C)
r6158 = absrefs(0x6FBE6158)
r6160 = absrefs(0x6FBE6160)
check("S6a 平键域三元组＝[0x6fbe6114] 6 refs {0x6f008c31/0x6f008c41 CRT 初始化带·0x6f322043 0x6f322 带·0x6f327072＝327020 imm32·"
      "0x6f9470f4/0x6f9470ff .rdata 邻区}·[0x6fbe6130] 恰 1 ref 0x6f327042（327020 读）·[0x6fbe6138] 恰 1 ref 0x6f327037（327020 读）",
      r6114 == [0x6F008C31, 0x6F008C41, 0x6F322043, 0x6F327072, 0x6F9470F4, 0x6F9470FF]
      and r6130 == [0x6F327042] and r6138 == [0x6F327037],
      "ok")
check("S6b scriptName 域三元组＝[0x6fbe613c] 6 refs {0x6f008af1/0x6f008b01 CRT 带·0x6f32204f 0x6f322 带·0x6f322c82＝322c30 imm32·"
      "0x6f946f14/0x6f946f1f .rdata 邻区}·[0x6fbe6158] 恰 1 ref 0x6f322c52（322c30 读）·[0x6fbe6160] 恰 1 ref 0x6f322c47（322c30 读）"
      "＝桶基/掩码/宿主六址静态写站零＝运行期初始化域（静态无写方负证·E-0220 同形）",
      r613c == [0x6F008AF1, 0x6F008B01, 0x6F32204F, 0x6F322C82, 0x6F946F14, 0x6F946F1F]
      and r6158 == [0x6F322C52] and r6160 == [0x6F322C47],
      "ok")

# ---- 汇总 ----
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R462 沿留④ 五 callee 体级＋全局三元组普查摘要（MENU-MEASURE-EV 续跑二 R463，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f17a710 哈希核 own-body（E-0257 沿留①后半/未决⑧ 域件·本刀闭合核转）]")
L.append("- extent＝[0x6f17a710,0x6f17a75d) 77B/31 条·bare ret 0·thiscall 变形（ecx=键指针·mov ebx,[ecx] 解引首 dword）。")
L.append("- 算法＝查表差分哈希：初值 esi=0x7fed7fed/edi=0xeeeeeeee·逐字节环（movzx bl→查表 [高4位]−[低4位] @0x6f964420 256 项 dword 差分→xor esi→edi×32+字节+edi→lea edi,[esi+3]）→eax=esi。")
L.append("- 族谱＝Game.dll 本地哈希核（327020/322c30 两惰建体用）·与 332a80 线 Storm!#590（6f120694 thunk）＝**双哈希并存**（族谱发现）。")
L.append("- caller 普查＝%d 站（含 0x6f322c3f/0x6f32702f 双惰建体·E-0258 HASHKEY_4CC 族·e0134 文件系统带）。" % len(c1))
L.append("")
L.append("[FUN_6f6d5df0 命中谓词薄壳 29B/12 条·ret 8]")
L.append("- 全形＝edx=[ebp+8]/ecx=[ecx+4] thiscall 换参（子域→6f18b190 this）/call 6f18b190(ecx=子域, edx=arg1, 栈{0, arg2})/布尔化三站 neg/sbb/neg＝非零→1·零→0。e0134『薄壳』既档＋布尔化三指令新钉。")
L.append("")
L.append("[FUN_6f6d0c80 取值薄壳 24B/9 条·ret 0xc]")
L.append("- 全形＝push [ebp+0x10]/edx=[ebp+8]/push [ebp+0xc]/ecx=[ecx+4]/call 6f18b190＝eax=返回直通（无布尔化）。")
L.append("")
L.append("[FUN_6f32d970/FUN_6f32d330 GetOrAdd 核孪生 各 156B/64 条·ret 0xc]")
L.append("- 全形＝空表门（[esi+0x24]==-1→扩容器 6f32a250/6f329d10）→溢出保障器（6f330850/6f330070·edi=键&掩码 修正）→桶走查（[esi+0x1c]·edi*12 stride）→GetOrAdd 虚调 call [edx+4]（宿主 vt·栈{桶基,arg2,arg3}）→失败回退宿主头框→头插法链重挂五站族→eax=节点。")
L.append("- 孪生 byte diff＝扩容器/保障器 rel32 重定位（逻辑零差异）。**E-0157『GetOrAdd 核族』对合候选**（五件既档族外两实例·join 候选登记）。")
L.append("")
L.append("[全局三元组六址 abs32 普查（静态写站面销案）]")
L.append("- 平键域 [0x6fbe6114]=6 refs {0x6f008c31/0x6f008c41 CRT 初始化带·0x6f322043·0x6f327072 imm32·0x6f9470f4/ff}·[0x6fbe6130]/[0x6fbe6138] 各恰 1 ref（327020 读）。")
L.append("- scriptName 域 [0x6fbe613c]=6 refs {0x6f008af1/0x6f008b01·0x6f32204f·0x6f322c82 imm32·0x6f946f14/1f}·[0x6fbe6158]/[0x6fbe6160] 各恰 1 ref（322c30 读）。")
L.append("- **六址静态写站零**＝桶基/掩码/宿主指针＝运行期初始化域（静态无写方负证·E-0220 同形）＝「运行期填充谱」静态面销案·运行期值谱归他机窗。")
L.append("")
L.append("[查库复引]")
L.append("- e0257（327020/322c30 调用形·RET 0 平衡推导·L598/602 callee 体级沿留＝本刀核转闭合）/e0258（6f17a710=HASHKEY_4CC::Hash uc 5 组实证既档）/e0245（fourCC 哈希互证）/e0134（6f6d5df0/6f6d0c80 薄壳·6f18b190 文件系统句柄查询）/e0157（GetOrAdd 核族）。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- 6f18b190 own-body（文件系统句柄查询核）＝文件系统域按需；0x6f964420 哈希表 256 项内容物 dump＝按需；6f32a250/6f329d10 扩容器/6f330850/6f330070 保障器 own-body＝按需。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
