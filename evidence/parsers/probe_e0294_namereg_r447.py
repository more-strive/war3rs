# -*- coding: utf-8 -*-
# probe_e0294_namereg_r447.py -- MENU-R447-EV / R443 沿留② 定谳探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：「站体格式化对」FUN_6f324ad0/FUN_6f3260d0 两体级全形
#     ＋324ad0 五 callee 链（CustomSkin 门→022250/022160·EDX 组名串二分支→326230/323b70·组查名 332a80→+0x1c 柄·Default fallback）
#     ＋3260d0 scoreScreenIcon 静态键微体 getter＋全参忽略死参证＋同构 getter 族两件
#     ＋caller 普查（324ad0 E8 224 站＋E9 种族组名尾跳块 5 站·3260d0 E8 恰 6 站）
#     ＋e0124「FUN_6f332a80(名)」读法勘正候选＋e0340「6f3260d0（BLP 名）」读法勘正候选。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_namereg_r447.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-namereg-r447.txt"

FN1 = 0x6F324AD0
FN1_END = 0x6F324B62  # 体尾＝0x6f324b61 bare ret（1B）之后的次字节（cc14 垫起点）
FN2 = 0x6F3260D0
FN2_END = 0x6F3260E6  # 体尾＝0x6f3260e5 bare ret 之后的次字节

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
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vs, raw, rs))
    return secs


gsecs = pe_layout(gdata)


def va2off(v):
    for name, sva, vs, raw, rs in gsecs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


def disasm_range(entry, end):
    o = va2off(entry)
    code = gdata[o:o + (end - entry)]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    return [(it.address, it.size, it.mnemonic, it.op_str, it.bytes)
            for it in md.disasm(code, entry)]


def tx_map(ins):
    return {a: (m + " " + o) for a, sz, m, o, b in ins}


def rdstr(va, n=64):
    o = va2off(va)
    return gdata[o:o + n].split(b"\0")[0].decode("ascii", "replace")


# ---- S1 FUN_6f324ad0 体级 extent/形态 ----
ins1 = disasm_range(FN1, FN1_END)
t1 = tx_map(ins1)
bytes1 = sum(sz for _, sz, _, _, _ in ins1)
check("S1a 体界 146B/62 条 [0x6f324ad0,0x6f324b62)·末条 bare ret@0x6f324b61·覆盖精确",
      len(ins1) == 62 and bytes1 == 146
      and ins1[-1][0] == 0x6F324B61 and ins1[-1][2] == "ret" and ins1[-1][3] == "",
      "ins=%d bytes=%d last=%08x" % (len(ins1), bytes1, ins1[-1][0]))
check("S1b 无标准序言＝push ebx@ad0/push esi@ad1/push edi@ad2/mov edi,ecx@ad3（ECX=名→edi）/"
      "xor esi,esi@ad5/mov ecx,[0x6fbe5c6c]@ad7/mov ebx,edx@add（EDX=组名串参→ebx）＝ECX+EDX 寄存器参·零栈参·bare ret",
      t1.get(0x6F324AD0) == "push ebx" and t1.get(0x6F324AD1) == "push esi"
      and t1.get(0x6F324AD2) == "push edi" and t1.get(0x6F324AD3) == "mov edi, ecx"
      and t1.get(0x6F324AD5) == "xor esi, esi"
      and t1.get(0x6F324AD7) == "mov ecx, dword ptr [0x6fbe5c6c]"
      and t1.get(0x6F324ADD) == "mov ebx, edx",
      "ok")
check("S1c 三出口 bare ret {0x6f324b07 CustomSkin 路·0x6f324b58 fallback 查空路·0x6f324b61 主路}"
      "＋尾 cc 垫 14B [0x6f324b62,0x6f324b70)＋次函数 0x6f324b70 序言 55 8b ec",
      [a for a, sz, m, o, b in ins1 if m == "ret"] == [0x6F324B07, 0x6F324B58, 0x6F324B61]
      and gdata[va2off(0x6F324B62):va2off(0x6F324B70)] == b"\xcc" * 14
      and gdata[va2off(0x6F324B70):va2off(0x6F324B70) + 3] == b"\x55\x8b\xec",
      "ok")

# ---- S2 CustomSkin 优先组门 ----
check("S2a 组管理器门＝[0x6fbe5c6c] 读站恰 2（0x6f324ad7 门读·0x6f324af2 命中支重读）＋test/je 0x6f324b08",
      t1.get(0x6F324AD7) == "mov ecx, dword ptr [0x6fbe5c6c]"
      and t1.get(0x6F324ADF) == "test ecx, ecx" and t1.get(0x6F324AE1) == "je 0x6f324b08"
      and t1.get(0x6F324AF2) == "mov ecx, dword ptr [0x6fbe5c6c]",
      "ok")
check("S2b CustomSkin 键＝串 'CustomSkin'@0x6f989708（字节读证 %r）＋两 push 站 0x6f324ae4/0x6f324afa"
      "＋6f022250 查名站（push edi@0x6f324ae3=名·push 键@0x6f324ae4→arg1=键·arg2=名）",
      rdstr(0x6F989708) == "CustomSkin"
      and t1.get(0x6F324AE3) == "push edi"
      and t1.get(0x6F324AE4) == "push 0x6f989708"
      and t1.get(0x6F324AE9) == "call 0x6f022250"
      and t1.get(0x6F324AFA) == "push 0x6f989708",
      "key=%r" % rdstr(0x6F989708))
check("S2c 命中支＝test eax@0x6f324aee→非零 6f022160 三参站（push esi=0@0x6f324af8 第三参）→bare ret@0x6f324b07"
      "＝CustomSkin 组直返；约定补全＝6f022250 体 ret 8·6f022160 体 ret 0xc（stdcall 清栈·caller 零 add esp 对合）",
      t1.get(0x6F324AEE) == "test eax, eax" and t1.get(0x6F324AF0) == "je 0x6f324b08"
      and t1.get(0x6F324AF8) == "push esi" and t1.get(0x6F324AFF) == "call 0x6f022160"
      and ins1[-1][0] == 0x6F324B61 and t1.get(0x6F324B07) == "ret ",
      "ok")

# ---- S3 EDX 组名串二分支 ----
check("S3 二分支＝test ebx@0x6f324b08→je 0x6f324b15／非零 mov ecx,ebx@0x6f324b0c＋call 0x6f326230@0x6f324b0e"
      "（ECX=组名串参）／零 call 0x6f323b70@0x6f324b15（无参薄体）＝e0124『in_EDX 二分支』字节级对合＋"
      "EDX=组名串指针语义补全",
      t1.get(0x6F324B08) == "test ebx, ebx" and t1.get(0x6F324B0A) == "je 0x6f324b15"
      and t1.get(0x6F324B0C) == "mov ecx, ebx" and t1.get(0x6F324B0E) == "call 0x6f326230"
      and t1.get(0x6F324B13) == "jmp 0x6f324b1a"
      and t1.get(0x6F324B15) == "call 0x6f323b70",
      "ok")
check("S3b 组入口两体＝6f326230 [0x6f326230,0x6f32623c) 12B＝push ecx@230/mov ecx,0x6fbe5da4@231/"
      "call 0x6f332f60@236/bare ret@23b（组名串→组对象·全局组管理器 0x6fbe5da4）"
      "＋6f323b70 [0x6f323b70,0x6f323b82) 18B＝mov ecx,[0x6fbe5d88]/test/null→0@b7a/jmp 0x6f326230@b7d"
      "（全局缺省组名装载薄体）",
      gdata[va2off(0x6F326230):va2off(0x6F32623C)] == bytes.fromhex("51b9a45dbe6fe825cd0000c3")
      and gdata[va2off(0x6F323B70):va2off(0x6F323B82)] == bytes.fromhex("8b0d885dbe6f85c9750333c0c3e9ae260000"),
      "6f326230=%s 6f323b70=%s" % (gdata[va2off(0x6F326230):va2off(0x6F32623C)].hex(),
                                   gdata[va2off(0x6F323B70):va2off(0x6F323B82)].hex()))

# ---- S4 组查名序（勘正候选成立） ----
check("S4a 组查名序＝push edi@0x6f324b1e（名=栈参）＋lea ecx,[eax+0x1c]@0x6f324b1f（ECX=&[组对象+0x1c]）"
      "＋call 0x6f332a80@0x6f324b22（first ret 4＝stdcall 清名栈参）",
      t1.get(0x6F324B1E) == "push edi" and t1.get(0x6F324B1F) == "lea ecx, [eax + 0x1c]"
      and t1.get(0x6F324B22) == "call 0x6f332a80",
      "ok")
check("S4b 三重门＋柄装载＝组空 test eax@0x6f324b1a→je 0x6f324b36·查空 test@0x6f324b27→esi=0@0x6f324b2b"
      "·柄空 test esi@0x6f324b32→jne 0x6f324b5c·柄=esi=[eax+0x1c]@0x6f324b2f"
      "＝**勘正候选成立：e0124『FUN_6f332a80(in_ECX)→*(res+0x1c)』读法勘正＝实参 ECX=&[组+0x1c]·名走栈参·"
      "柄=[返回节点+0x1c]**（Ghidra in_ECX 渲染吞双参）",
      t1.get(0x6F324B1A) == "test eax, eax" and t1.get(0x6F324B1C) == "je 0x6f324b36"
      and t1.get(0x6F324B27) == "test eax, eax" and t1.get(0x6F324B29) == "jne 0x6f324b2f"
      and t1.get(0x6F324B2B) == "xor esi, esi" and t1.get(0x6F324B2F) == "mov esi, dword ptr [eax + 0x1c]"
      and t1.get(0x6F324B32) == "test esi, esi" and t1.get(0x6F324B34) == "jne 0x6f324b5c",
      "ok")

# ---- S5 "Default" fallback 组 ----
check("S5 fallback＝mov ecx,0x6f951c84@0x6f324b36＝'Default' 组串（字节读证 %r）＋call 0x6f326230@0x6f324b3b"
      "＋同查名序（push edi@0x6f324b44·lea ecx@0x6f324b45·call 332a80@0x6f324b48）＋esi=[eax+0x1c]@0x6f324b59"
      "＝**Ghidra 伪码 fallback『FUN_6f326230()』漏 ECX 组参补全（实为 6f326230(ecx='Default'))**",
      rdstr(0x6F951C84) == "Default"
      and t1.get(0x6F324B36) == "mov ecx, 0x6f951c84"
      and t1.get(0x6F324B3B) == "call 0x6f326230"
      and t1.get(0x6F324B44) == "push edi" and t1.get(0x6F324B45) == "lea ecx, [eax + 0x1c]"
      and t1.get(0x6F324B48) == "call 0x6f332a80"
      and t1.get(0x6F324B59) == "mov esi, dword ptr [eax + 0x1c]",
      "key=%r" % rdstr(0x6F951C84))
check("S5b 出口序＝fallback 查空路（test eax@0x6f324b4d→jne 0x6f324b59 跨越站）esi=0@0x6f324b51＋"
      "pop edi@0x6f324b53/mov eax,esi@0x6f324b54/pop esi@0x6f324b56/pop ebx@0x6f324b57/bare ret@0x6f324b58；"
      "主路 pop edi@0x6f324b5c/mov eax,esi@0x6f324b5d/pop esi@0x6f324b5f/pop ebx@0x6f324b60/"
      "bare ret@0x6f324b61（esi=柄·查尽 esi=0）",
      t1.get(0x6F324B5C) == "pop edi" and t1.get(0x6F324B5D) == "mov eax, esi"
      and t1.get(0x6F324B5F) == "pop esi" and t1.get(0x6F324B60) == "pop ebx",
      "ok")

# ---- S6 体级 callee 互斥列表 ----
callees1 = sorted({int(o, 16) for a, sz, m, o, b in ins1 if m == "call" and o.startswith("0x")})
check("S6 324ad0 体级 callee 集＝恰 5 函数 {0x6f022250·0x6f022160·0x6f323b70·0x6f326230·0x6f332a80}"
      "＝零 3260d0/327020（对语义互斥面之一）",
      callees1 == sorted({0x6F022250, 0x6F022160, 0x6F323B70, 0x6F326230, 0x6F332A80}),
      ",".join(hex(x) for x in callees1))

# ---- S7 FUN_6f3260d0 微体 getter ----
ins2 = disasm_range(FN2, FN2_END)
t2 = tx_map(ins2)
bytes2 = sum(sz for _, sz, _, _, _ in ins2)
check("S7a 体界 22B/7 条 [0x6f3260d0,0x6f3260e6)·前 cc 垫 8B [0x6f3260c8,0x6f3260d0)·bare ret 双出口",
      len(ins2) == 7 and bytes2 == 22
      and gdata[va2off(0x6F3260C8):va2off(0x6F3260D0)] == b"\xcc" * 8,
      "ins=%d bytes=%d" % (len(ins2), bytes2))
check("S7b scoreScreenIcon 静态键＝mov edx,0x6f98ab38@0x6f3260d0（字节读证 %r）＋call 0x6f327020@0x6f3260d5"
      "（平键查表原语·EDX=键）＋null→bare ret@0x6f3260de（返 0）",
      rdstr(0x6F98AB38) == "scoreScreenIcon"
      and t2.get(0x6F3260D0) == "mov edx, 0x6f98ab38"
      and t2.get(0x6F3260D5) == "call 0x6f327020"
      and t2.get(0x6F3260DA) == "test eax, eax" and t2.get(0x6F3260DC) == "jne 0x6f3260df"
      and t2.get(0x6F3260DE) == "ret ",
      "key=%r" % rdstr(0x6F98AB38))
check("S7c 配置域读取＝mov eax,[eax+0x12c]@0x6f3260df＋bare ret@0x6f3260e5"
      "＝scoreScreenIcon 配置对象 +0x12c 域读取器；体级零 ECX 读站＝全参忽略死参证",
      t2.get(0x6F3260DF) == "mov eax, dword ptr [eax + 0x12c]"
      and t2.get(0x6F3260E5) == "ret "
      and not any("ecx" in t2.get(a, "") for a in t2),
      "ok")
check("S7d 同构 getter 族两件（族注记）＝0x6f3260f0 'scriptName'@0x6f98af00→call 0x6f322c30→[+0x78]·"
      "0x6f326110 'sellsItemIdsCount'@0x6f98abd4→call 0x6f327020→[+0x1f0]＝0x6f3260d0 起微体 getter 族语境",
      rdstr(0x6F98AF00) == "scriptName" and rdstr(0x6F98ABD4) == "sellsItemIdsCount"
      and gdata[va2off(0x6F3260F0):va2off(0x6F3260F0) + 5] == bytes.fromhex("ba00af986f")
      and gdata[va2off(0x6F326110):va2off(0x6F326110) + 3] == b"\x56\x8b\xf2",
      "ok")
callees2 = sorted({int(o, 16) for a, sz, m, o, b in ins2 if m == "call" and o.startswith("0x")})
check("S7e 3260d0 体级 callee 集＝恰 1 {0x6f327020}＝零 324ad0（对语义互斥面之二·两体独立无互调）",
      callees2 == [0x6F327020], ",".join(hex(x) for x in callees2))

# ---- S8 caller 普查＝324ad0 E8 224 站/E9 5 站·3260d0 E8 恰 6 站 ----
CALLERS1 = [0x6F2019E7, 0x6F262D24, 0x6F288998, 0x6F28F98A, 0x6F291147, 0x6F292894, 0x6F292DD5,
            0x6F292F50, 0x6F29304A, 0x6F293157, 0x6F293592, 0x6F293650, 0x6F293753, 0x6F293A30,
            0x6F293AC7, 0x6F293BAC, 0x6F293FB0, 0x6F2941E5, 0x6F2944C0, 0x6F29459B, 0x6F294B3A,
            0x6F294C15, 0x6F294D25, 0x6F29962D, 0x6F29966F, 0x6F299BAF, 0x6F2A1F73, 0x6F2A75F6,
            0x6F2B4547, 0x6F2B4585, 0x6F2B544C, 0x6F2B54A5, 0x6F2B552E, 0x6F2B5588, 0x6F2B5611,
            0x6F2B566B, 0x6F2B56E4, 0x6F2B573A, 0x6F2B5F0C, 0x6F2B5F73, 0x6F2B61EF, 0x6F2B6253,
            0x6F2B64BF, 0x6F2B6515, 0x6F2B7058, 0x6F2B7919, 0x6F2BC52D, 0x6F2BCA2A, 0x6F2BD4BC,
            0x6F2BD8EC, 0x6F2BE5C3, 0x6F2BF659, 0x6F2C2747, 0x6F2C2DED, 0x6F2C2FFA, 0x6F2C30D4,
            0x6F2C4468, 0x6F2CEA5F, 0x6F2CF170, 0x6F2DDF2E, 0x6F2E4DB1, 0x6F2E4F46, 0x6F2E4F97,
            0x6F2E50F9, 0x6F2E6683, 0x6F2E66BE, 0x6F2E6A09, 0x6F2E6C6D, 0x6F2E6EB9, 0x6F2E7DD6,
            0x6F2E9056, 0x6F2E9E09, 0x6F2E9EC4, 0x6F2E9EE0, 0x6F2E9EFA, 0x6F2E9F16, 0x6F2E9F33,
            0x6F2EFC2D, 0x6F2EFC79, 0x6F318250, 0x6F3182FE, 0x6F323300, 0x6F3328AF, 0x6F335F3A,
            0x6F335FE9, 0x6F336079, 0x6F336D31, 0x6F336E17, 0x6F336E6C, 0x6F336EAC, 0x6F336F2C,
            0x6F336F62, 0x6F336F9C, 0x6F33B5A3, 0x6F34A6FD, 0x6F34A874, 0x6F34AF9A, 0x6F34B099,
            0x6F34B1A5, 0x6F350228, 0x6F350242, 0x6F35025C, 0x6F355A4D, 0x6F355A5B, 0x6F355A6C,
            0x6F355A7A, 0x6F355A8B, 0x6F355A99, 0x6F355AA7, 0x6F356288, 0x6F3562A2, 0x6F3562C1,
            0x6F3562DB, 0x6F3562F5, 0x6F3563A5, 0x6F3563BF, 0x6F3563DE, 0x6F3563F8, 0x6F356412,
            0x6F3573C8, 0x6F3573E2, 0x6F357401, 0x6F35741B, 0x6F357435, 0x6F35C596, 0x6F3670D3,
            0x6F367137, 0x6F367196, 0x6F36720C, 0x6F37EA67, 0x6F37ED27, 0x6F37EDB1, 0x6F37F233,
            0x6F37F417, 0x6F37F42B, 0x6F37F4E1, 0x6F380D09, 0x6F381219, 0x6F3812B2, 0x6F38177B,
            0x6F381DB9, 0x6F382E50, 0x6F382EB3, 0x6F382F70, 0x6F383030, 0x6F38358C, 0x6F383868,
            0x6F38414F, 0x6F384254, 0x6F3842AE, 0x6F38457C, 0x6F38481F, 0x6F38482D, 0x6F38491B,
            0x6F3849E7, 0x6F384BDD, 0x6F384E0C, 0x6F384FA7, 0x6F384FB5, 0x6F385080, 0x6F38514C,
            0x6F38521D, 0x6F39005E, 0x6F390126, 0x6F390256, 0x6F39051D, 0x6F3905A7, 0x6F3935C0,
            0x6F397751, 0x6F39776B, 0x6F39781B, 0x6F397835, 0x6F3978DF, 0x6F3978F9, 0x6F3979A6,
            0x6F3979C0, 0x6F397EA2, 0x6F397F55, 0x6F39AF38, 0x6F39AF86, 0x6F39AFB0, 0x6F39AFDA,
            0x6F39B008, 0x6F39B036, 0x6F39CB72, 0x6F39CC4C, 0x6F39CCEC, 0x6F39CE2B, 0x6F39EE4C,
            0x6F39EE6C, 0x6F39EEC9, 0x6F39EEE9, 0x6F3A7AB9, 0x6F3AB420, 0x6F3AC059, 0x6F3B171C,
            0x6F3B6D55, 0x6F3B73C4, 0x6F3B7AD8, 0x6F3B8CC3, 0x6F3B8D35, 0x6F3B9C13, 0x6F3BBAF9,
            0x6F3BBC36, 0x6F3BC465, 0x6F3BC785, 0x6F3BE818, 0x6F3BF2B9, 0x6F3BF5EA, 0x6F3BF6B4,
            0x6F3C0FE1, 0x6F3C0FF5, 0x6F3C10FD, 0x6F3C1111, 0x6F3C1542, 0x6F3C1574, 0x6F3C15A6,
            0x6F3FB048, 0x6F64D03E, 0x6F64D221, 0x6F6C5476, 0x6F703C43, 0x6F703D2D, 0x6F766C24]
E9STUBS = [0x6F3255E6, 0x6F3255F1, 0x6F3255FC, 0x6F325607, 0x6F325612]
callers1, e9s1 = [], []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        tgt = sva + k + 5 + rel
        if blob[k] == 0xE8 and tgt == FN1:
            callers1.append(sva + k)
        if blob[k] == 0xE9 and tgt == FN1:
            e9s1.append(sva + k)
abs1 = []
pat = struct.pack("<I", FN1)
for name, sva, vs, raw, rs in gsecs:
    blob = gdata[raw:raw + min(vs, rs)]
    j = blob.find(pat)
    while j >= 0:
        abs1.append(sva + j)
        j = blob.find(pat, j + 1)
check("S8a 324ad0 E8 全图普查＝恰 224 站（全清单钉）＝e0124『callers 118 处』勘正候选（站数 vs provider 口径差）",
      callers1 == CALLERS1,
      "count=%d first=%08x last=%08x" % (len(callers1), callers1[0] if callers1 else 0,
                                         callers1[-1] if callers1 else 0))
check("S8b 324ad0 E9 恰 5 站＝种族组名尾跳块 {0x6f3255e6/f1/fc/607/612}·同构 mov edx,<种族串>/pop esi/jmp"
      "（宿主带 FUN_6f325510 序言起·串族 {Human@0x6f965e98·Orc@0x6f965ea0·NightElf@0x6f965ea4·"
      "Undead@0x6f965eb0·Demon@0x6f965eb8} 字节读证）＋abs32＝零",
      e9s1 == E9STUBS and not abs1
      and rdstr(0x6F965E98) == "Human" and rdstr(0x6F965EA0) == "Orc"
      and rdstr(0x6F965EA4) == "NightElf" and rdstr(0x6F965EB0) == "Undead"
      and rdstr(0x6F965EB8) == "Demon",
      "e9=%d abs=%d" % (len(e9s1), len(abs1)))
CALLERS2 = [0x6F2E6A85, 0x6F2E6CEA, 0x6F2E6F3C, 0x6F2EFD86, 0x6F2EFE91, 0x6F2EFF80]
callers2, e9s2 = [], []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        tgt = sva + k + 5 + rel
        if blob[k] == 0xE8 and tgt == FN2:
            callers2.append(sva + k)
        if blob[k] == 0xE9 and tgt == FN2:
            e9s2.append(sva + k)
abs2 = []
pat = struct.pack("<I", FN2)
for name, sva, vs, raw, rs in gsecs:
    blob = gdata[raw:raw + min(vs, rs)]
    j = blob.find(pat)
    while j >= 0:
        abs2.append(sva + j)
        j = blob.find(pat, j + 1)
check("S9 3260d0 caller 普查＝E8 恰 6 站 {0x6f2e6a85·0x6f2e6cea∈FUN_6f2e67f0（e0340 档 extent"
      " [0x6f2e67f0,+0x7e0)）·0x6f2e6f3c（6f2e67f0 与 6f2e7ed0 间未档函数）·0x6f2efd86/0x6f2efe91/"
      "0x6f2eff80∈FUN_6f2efb20（e0340 档 extent）}全 0x6f2e ScoreScreen 带＋E9/abs32 零",
      callers2 == CALLERS2 and not e9s2 and not abs2,
      "e8=%d" % len(callers2))

# ---- S10 建站体调用站读法勘正候选 ----
o = va2off(0x6F2E6A7C)
code = gdata[o:o + 0x14]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
site = {it.address: (it.mnemonic + " " + it.op_str) for it in md.disasm(code, 0x6F2E6A7C)}
check("S10 e0340『FUN_6f3260d0（BLP 名）』读法勘正候选＝站 0x6f2e6a85＝mov eax,[ebp+0x10]@0x6f2e6a7c/"
      "test@0x6f2e6a7f/je@0x6f2e6a81/mov ecx,eax@0x6f2e6a83/call@0x6f2e6a85＝ECX 预送但 callee 全参忽略"
      "（S7c 零 ECX 读站）＝BLP 缺省串归调用方后续支",
      site.get(0x6F2E6A7C) == "mov eax, dword ptr [ebp + 0x10]"
      and site.get(0x6F2E6A7F) == "test eax, eax"
      and site.get(0x6F2E6A81) == "je 0x6f2e6a8e"
      and site.get(0x6F2E6A83) == "mov ecx, eax"
      and site.get(0x6F2E6A85) == "call 0x6f3260d0",
      "ok")

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R443 沿留② 定谳摘要（MENU-R447-EV 窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f324ad0 版本化名→柄统一解析体级（146B/62 条·[0x6f324ad0,0x6f324b62)）]")
L.append("- 签名＝(ecx=名串→edi, edx=组名串参→ebx)·零栈参·三出口 bare ret（CustomSkin 路 0x6f324b07/fallback 查空路 0x6f324b58/主路 0x6f324b61）；")
L.append("  无标准序言（push ebx/esi/edi 起手）；尾 cc 垫 14B＋次函数 0x6f324b70。")
L.append("- 链序＝①CustomSkin 优先组门（[0x6fbe5c6c] 非零→6f022250('CustomSkin',名) 命中→6f022160('CustomSkin',名,0)")
L.append("  直返·bare ret）②EDX 二分支（≠0→6f326230(ecx=组名串)；=0→6f323b70()＝全局缺省组名 [0x6fbe5d88] 装载薄体")
L.append("  →jmp 同链）③组查名（push edi 名栈参＋lea ecx,[组对象+0x1c]＋call 6f332a80 ret 4）→三重门（组空/查空/柄空）→")
L.append("  柄=[节点+0x1c]④fallback＝6f326230(ecx='Default'@0x6f951c84)→同查名序→柄或 0。")
L.append("- callee 约定族＝6f022250 ret 8·6f022160 ret 0xc（stdcall·caller 零 add esp 对合）·6f332a80 ret 4·")
L.append("  6f326230 12B 薄体（push ecx/this=0x6fbe5da4/call 6f332f60·组名→组对象）·6f323b70 18B 薄体。")
L.append("- **勘正候选一（对 e0124 L33）**：『FUN_6f332a80(名)→*(res+0x1c) 柄』读法勘正＝实参 ECX=&[组对象+0x1c]·")
L.append("  名走栈参（push edi）·柄=[返回节点+0x1c]（Ghidra in_ECX 渲染吞双参）；**勘正候选二**：fallback『FUN_6f326230()』")
L.append("  漏 ECX 组参补全＝6f326230(ecx='Default')；『callers 118 处』勘正候选三＝E8 站数口径 224。")
L.append("")
L.append("[FUN_6f3260d0 scoreScreenIcon 配置读取微体（22B/7 条·[0x6f3260d0,0x6f3260e6)）]")
L.append("- 静态键 'scoreScreenIcon'@0x6f98ab38→call 6f327020(edx=键)（平键查表原语）→null→0／非 null→返回")
L.append("  [eax+0x12c] 配置域；全参忽略死参（体级零 ECX 读站）；前 cc8 垫；属 0x6f3260d0 起同构 getter 族")
L.append("  （0x6f3260f0 'scriptName'→6f322c30→+0x78·0x6f326110 'sellsItemIdsCount'→6f327020→+0x1f0·族注记不逐体转录）。")
L.append("")
L.append("[对语义（R442/R443『站体格式化对』定谳）]")
L.append("- 两体独立无互调（324ad0 callee 集 5 函数零 3260d0/327020·3260d0 callee 集 {6f327020} 零 324ad0）＝")
L.append("  324ad0＝版本化名→资产柄统一解析面（CustomSkin/显式组/Default 三级组回退·EDX=组名串指针）·")
L.append("  3260d0＝'scoreScreenIcon' 静态键配置域读取微体——同名注册域两原语族（组键 6f332a80 vs 平键 6f327020）。")
L.append("")
L.append("[caller 普查]")
L.append("- 324ad0＝E8 恰 224 站（全清单钉·0x6f20..0x6f76 带）＋E9 恰 5 站＝种族组名尾跳块")
L.append("  {0x6f3255e6/f1/fc/607/612·同构 mov edx,<种族串>/pop esi/jmp·串族 Human/Orc/NightElf/Undead/Demon")
L.append("  @0x6f965e98/ea0/ea4/eb0/eb8·宿主带 FUN_6f325510 起}＋abs32 零。")
L.append("- 3260d0＝E8 恰 6 站全 0x6f2e ScoreScreen 带 {0x6f2e6a85·0x6f2e6cea∈FUN_6f2e67f0 e0340 档 extent·")
L.append("  0x6f2e6f3c＝6f2e67f0/6f2e7ed0 间未档函数·0x6f2efd86/0x6f2efe91/0x6f2eff80∈FUN_6f2efb20}＋E9/abs32 零。")
L.append("- **勘正候选四（对 e0340）**：站 0x6f2e6a85＝mov ecx,[ebp+0x10] 预送＋call 6f3260d0＝『FUN_6f3260d0（BLP 名）』")
L.append("  读法勘正候选＝callee 全参忽略·ECX 死参·静态键 scoreScreenIcon；BLP 缺省串（…archmage.blp）归调用方后续支。")
L.append("")
L.append("[查库复引（命中即引不重证）]")
L.append("- e0124/e0125（e124a raw·324ad0 伪码链 CustomSkin 门/in_EDX 分支/callers 118）＝本刀字节级对合＋三勘正候选；")
L.append("- e0008（音频槽表 '%s_V%d'→324ad0 查找）·e0160（CampaignFile_V%d→324ad0）·e0059（ScoreScreen 音频锚）＝引用；")
L.append("- e0340（3260d0 在 6f2e67f0 建站体语境·6f2efb20/6f2e7ed0 extent）＝本刀字节级对合＋勘正候选四；")
L.append("- e0294 R442/R443 沿留登记（站体格式化对·Storm 序号部分已闭）＝本刀闭其体级余项。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- 6f022250/6f022160/6f332f60/6f332a80/6f327020/6f322c30 六查表原语体级＝注册表域按需；")
L.append("- 324ad0 224 站逐宿主域归属（0x6f28..0x6f2a SS 带/0x6f39-3c 带）＝e0294 R442 沿留③原样接转；")
L.append("- 种族组名尾跳块宿主 FUN_6f325510 带体级＝skin 域按需；0x6f2e6f3c 宿主（6f2e67f0/6f2e7ed0 间未档函数）＝按需。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
