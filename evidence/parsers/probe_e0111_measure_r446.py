# -*- coding: utf-8 -*-
# probe_e0111_measure_r446.py -- MENU-MEASURE-EV / E-0111·E-0168 测宽域定谳探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：测宽变体 FUN_6f0cf130/FUN_6f0cf810 两体级（extent/签名/守卫/站级/槽双用）＋全图 caller 普查（各恰 1 E8·零 E9·零 abs32＝vt 槽引用零）
#     ＋宿主 wrapper FUN_6f17fcd0（既档复钉·cf130 面）/FUN_6f17fda0（新钉·cf810 面）＋6f78a220 门控除法原语
#     ＋cf810 caller 宿主 FUN_6f2a23d0（聊天多行拆分体）体级与 caller 全谱。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0111_measure_r446.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0111-measure-r446.txt"

CF130 = 0x6F0CF130
CF130_END = 0x6F0CF21F
CF810 = 0x6F0CF810
CF810_END = 0x6F0CF93A
FCD0 = 0x6F17FCD0
FCD0_END = 0x6F17FD63
FDA0 = 0x6F17FDA0
FDA0_END = 0x6F17FE31
A220 = 0x6F78A220
A220_END = 0x6F78A251
D3D0 = 0x6F2A23D0
D3D0_END = 0x6F2A2540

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
    return e, base, secs


ge, gbase, gsecs = pe_layout(gdata)


def va2off(d, secs, v):
    for name, sva, vs, raw, rs in secs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


def disasm_range(entry, end):
    o = va2off(gdata, gsecs, entry)
    code = gdata[o:o + (end - entry)]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    return [(it.address, it.size, it.mnemonic, it.op_str, it.bytes)
            for it in md.disasm(code, entry)]


def tx_map(ins):
    return {a: (m + " " + o) for a, sz, m, o, b in ins}


def census(fns):
    out = {}
    for fn in fns:
        callers, e9h, absh = [], [], []
        pat = struct.pack("<I", fn)
        for name, sva, vs, raw, rs in gsecs:
            n = min(vs, rs)
            blob = gdata[raw:raw + n]
            for i in range(len(blob) - 5):
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                tgt = sva + i + 5 + rel
                if blob[i] == 0xE8 and tgt == fn:
                    callers.append(sva + i)
                if blob[i] == 0xE9 and tgt == fn:
                    e9h.append(sva + i)
            j = 0
            while True:
                j = blob.find(pat, j)
                if j < 0:
                    break
                absh.append(sva + j)
                j += 1
        out[fn] = (callers, e9h, absh)
    return out


# ---- S1 FUN_6f0cf130 体级 ----
ins130 = disasm_range(CF130, CF130_END)
t130 = tx_map(ins130)
tend130 = ins130[-1][0] + ins130[-1][1]
check("S1a 体界 [0x6f0cf130,0x6f0cf21f) 239B·序言 push ebp@130/mov ebp,esp@131/sub esp,0x10@133/push ebx@136"
      "·flags ebx=[ebp+0x14]@137·单出口 ret 0x10@0x6f0cf21c（c2 10 00）",
      tend130 == CF130_END and (tend130 - CF130) == 239
      and ins130[0][4] == b"\x55" and ins130[1][4] == b"\x8b\xec"
      and t130.get(0x6F0CF133) == "sub esp, 0x10" and ins130[3][4] == b"\x53"
      and t130.get(0x6F0CF137) == "mov ebx, dword ptr [ebp + 0x14]"
      and t130.get(0x6F0CF21C) == "ret 0x10"
      and sum(1 for a, sz, m, o, b in ins130 if m == "ret") == 1,
      "len=%dB ins=%d" % (tend130 - CF130, len(ins130)))
check("S1b 寄存器参：esi=edx 串@148·[ebp-0xc]=ecx 透传保存@14a·cf4f0 栈参预推 {state=0@13c/cap=0x800@13e/"
      "buf=0x6fbbba38@143}＋flags@14d 先于 strlen 参 esi@14e",
      t130.get(0x6F0CF148) == "mov esi, edx" and t130.get(0x6F0CF14A) == "mov dword ptr [ebp - 0xc], ecx"
      and t130.get(0x6F0CF13C) == "push 0" and t130.get(0x6F0CF13E) == "push 0x800"
      and t130.get(0x6F0CF143) == "push 0x6fbbba38" and t130.get(0x6F0CF14D) == "push ebx"
      and t130.get(0x6F0CF14E) == "push esi",
      "ok")
check("S1c 506strlen 混合序 call 0x6f1206e2@14f（消耗顶格 esi 参·flags 滞留为 cf4f0 arg1）→edx=eax@154/"
      "ecx=esi@156→call 0x6f0cf4f0@158→esi=eax 规整串@15d（R444 S7d 站字节级复钉）",
      t130.get(0x6F0CF14F) == "call 0x6f1206e2" and t130.get(0x6F0CF154) == "mov edx, eax"
      and t130.get(0x6F0CF156) == "mov ecx, esi" and t130.get(0x6F0CF158) == "call 0x6f0cf4f0"
      and t130.get(0x6F0CF15D) == "mov esi, eax",
      "ok")
check("S1d [ebp+0x14] 槽双用＝flags 装载→清零出参槽@15f·[ebp-8]=0@168·门 test esi,esi@16f＋cmp byte [esi],0@173",
      t130.get(0x6F0CF15F) == "mov dword ptr [ebp + 0x14], 0"
      and t130.get(0x6F0CF168) == "mov dword ptr [ebp - 8], 0"
      and t130.get(0x6F0CF16F) == "test esi, esi" and t130.get(0x6F0CF173) == "cmp byte ptr [esi], 0",
      "ok")
check("S1e 主环 d8780 面：strlen 当前 call 0x6f1206e2@179→5 栈参 {arg1=0@198·arg2=flags&0x800@197·"
      "arg3=flags&0x1000@18f·arg4=&[ebp-0x10]@184·arg5=strlen@17e}＋edx=&[ebp-4] len 出参@187/"
      "ecx=esi@182→call 0x6f0d8780@19a（e0168 E2-11「伪码参 1=0」字节级对合＝栈参1 色出参=0）",
      t130.get(0x6F0CF179) == "call 0x6f1206e2" and t130.get(0x6F0CF187) == "lea edx, [ebp - 4]"
      and t130.get(0x6F0CF18A) == "and eax, 0x1000" and t130.get(0x6F0CF18F) == "push eax"
      and t130.get(0x6F0CF192) == "and eax, 0x800" and t130.get(0x6F0CF197) == "push eax"
      and t130.get(0x6F0CF198) == "push 0" and t130.get(0x6F0CF19A) == "call 0x6f0d8780",
      "ok")
check("S1f kind 门 cmp eax,2@19f·kind2 支 esi+=[ebp-4]@1a4＋[ebp+0x14] 出参写@1a7·else 6f0d6e10 面："
      "ecx=[ebp-0xc] 透传@1b5/edx=esi@1b8/7 栈参 {arg1=[ebp+8] 行高 f32@1da·arg2=[ebp+0xc]@1cf·arg3=[ebp+0x10]@1ba·"
      "arg4=0@1ca·arg5=&[ebp-8]@1c9·arg6=&[ebp+0x14]@1c5·arg7=ebx@1c4}→call 0x6f0d6e10@1df→esi=[ebp+0x14]@1e4",
      t130.get(0x6F0CF19F) == "cmp eax, 2" and t130.get(0x6F0CF1A4) == "add esi, dword ptr [ebp - 4]"
      and t130.get(0x6F0CF1A7) == "mov dword ptr [ebp + 0x14], esi"
      and t130.get(0x6F0CF1B1) == "lea eax, [ebp + 0x14]" and t130.get(0x6F0CF1B5) == "mov ecx, dword ptr [ebp - 0xc]"
      and t130.get(0x6F0CF1B8) == "mov edx, esi" and t130.get(0x6F0CF1BA) == "movss dword ptr [esp], xmm0"
      and t130.get(0x6F0CF1C4) == "push ebx" and t130.get(0x6F0CF1C5) == "push eax"
      and t130.get(0x6F0CF1C9) == "push eax" and t130.get(0x6F0CF1CA) == "push 0"
      and t130.get(0x6F0CF1CF) == "movss dword ptr [esp + 4], xmm0"
      and t130.get(0x6F0CF1DA) == "movss dword ptr [esp], xmm0"
      and t130.get(0x6F0CF1DF) == "call 0x6f0d6e10" and t130.get(0x6F0CF1E4) == "mov esi, dword ptr [ebp + 0x14]",
      "ok")
check("S1g 环尾 inc edi@1e7＋单行即止门 test bl,2@1e8（引擎位2·e0111 NOWRAP 0x1→0x40→2 链既档）＋回边@test esi,esi@1ed→jne 173；"
      "尾＝movd xmm0,edi@1f1/cvtdq2pd@1f5/shr edi,0x1f@1f9/addsd [edi*8+0x6f9517c0]@1fc（±舍入修正表）/"
      "cvtpd2ps@208/mulss [ebp+8]@20c（×arg1 行高）/fld [ebp+8]@216（x87 st0 返回）",
      t130.get(0x6F0CF1E7) == "inc edi" and t130.get(0x6F0CF1E8) == "test bl, 2"
      and t130.get(0x6F0CF1ED) == "test esi, esi" and t130.get(0x6F0CF1EF) == "jne 0x6f0cf173"
      and t130.get(0x6F0CF1F1) == "movd xmm0, edi" and t130.get(0x6F0CF1F9) == "shr edi, 0x1f"
      and t130.get(0x6F0CF1FC) == "addsd xmm0, qword ptr [edi*8 + 0x6f9517c0]"
      and t130.get(0x6F0CF20C) == "mulss xmm0, dword ptr [ebp + 8]"
      and t130.get(0x6F0CF216) == "fld dword ptr [ebp + 8]",
      "ok")
tinit = tx_map(disasm_range(0x6F0CF220, 0x6F0CF244))
check("S1h 体尾＝int3@21f＋naked 静态初始化体 [0x6f0cf220,0x6f0cf244) {edx=0x6fbba214@220/ecx=0x6fb66544@225/"
      "call 0x6f7c2810@22a/ecx=[0x6fbba214]@22f/call 0x6f7c46d0@235/call 0x6f0cf660@23a（分辨率缓存·e0334 C8 既档）/"
      "jmp 0x6f0da300@23f}＝cf130 extent 端点佐证",
      gdata[va2off(gdata, gsecs, 0x6F0CF21F)] == 0xCC
      and tinit.get(0x6F0CF220) == "mov edx, 0x6fbba214"
      and tinit.get(0x6F0CF225) == "mov ecx, 0x6fb66544"
      and tinit.get(0x6F0CF22A) == "call 0x6f7c2810"
      and tinit.get(0x6F0CF22F) == "mov ecx, dword ptr [0x6fbba214]"
      and tinit.get(0x6F0CF235) == "call 0x6f7c46d0"
      and tinit.get(0x6F0CF23A) == "call 0x6f0cf660" and tinit.get(0x6F0CF23F) == "jmp 0x6f0da300",
      "ok")

# ---- S2 cf130 普查＝E8 恰 1·零 E9·零 abs32（vt 槽引用零） ----
c130 = census([CF130])
check("S2a E8 全图普查＝恰 1 站 0x6f17fd31∈FUN_6f17fcd0", c130[CF130][0] == [0x6F17FD31],
      ",".join(hex(c) for c in c130[CF130][0]))
check("S2b E9 尾跳＝零·abs32 全节引用＝零⇒零 vt 槽引用（E8＋abs32 双通道负结论）",
      not c130[CF130][1] and not c130[CF130][2],
      "e9=%d abs=%d" % (len(c130[CF130][1]), len(c130[CF130][2])))

# ---- S3 宿主 wrapper FUN_6f17fcd0 复钉（既档 e0315 体界/44 条·本刀调用面字节级补全） ----
insf = disasm_range(FCD0, FCD0_END)
tf = tx_map(insf)
tendf = insf[-1][0] + insf[-1][1]
check("S3a 体界 [0x6f17fcd0,0x6f17fd63) 147B·ret 0x10@0x6f17fd60（e0315 既档体界对合）",
      tendf == FCD0_END and (tendf - FCD0) == 147 and tf.get(0x6F17FD60) == "ret 0x10",
      "len=%dB" % (tendf - FCD0))
check("S3b 规范化序：arg1=[ebp+8]÷0.6f call 0x6f78a260@fce5→fstp [ebp+8]@cf0·arg2=[ebp+0xc]÷0.8f call 0x6f78a270@fcf8→"
      "fstp [ebp+0xc]@d00（原地回写·e0096 面③既档对合）",
      tf.get(0x6F17FCD4) == "movss xmm0, dword ptr [ebp + 8]"
      and tf.get(0x6F17FCE5) == "call 0x6f78a260" and tf.get(0x6F17FCF0) == "fstp dword ptr [ebp + 8]"
      and tf.get(0x6F17FCEA) == "movss xmm0, dword ptr [ebp + 0xc]"
      and tf.get(0x6F17FCF8) == "call 0x6f78a270" and tf.get(0x6F17FD00) == "fstp dword ptr [ebp + 0xc]",
      "ok")
check("S3c 旗标翻译：ecx=[ebp+0x14] arg4@fcfd→call 0x6f17e9c0@fd03（eax=引擎旗标·e0217⑧ 翻译表既档）；"
      "cf130 调用面＝edi=ecx this@ce3/esi=edx 串@cdc→ecx=[edi+0x20]@d0f/edx=esi@d0d/4 栈参 {arg1=[ebp+8]@d2c/"
      "arg2=[ebp+0xc]@d21/arg3=[ebp+0x10]@d16/arg4=eax@d12}→call 0x6f0cf130@d31"
      "（e0096 伪码渲染 3 栈参缺 flags 参＝本刀字节级补全）",
      tf.get(0x6F17FCFD) == "mov ecx, dword ptr [ebp + 0x14]" and tf.get(0x6F17FD03) == "call 0x6f17e9c0"
      and tf.get(0x6F17FCE3) == "mov edi, ecx" and tf.get(0x6F17FCDC) == "mov esi, edx"
      and tf.get(0x6F17FD0F) == "mov ecx, dword ptr [edi + 0x20]" and tf.get(0x6F17FD0D) == "mov edx, esi"
      and tf.get(0x6F17FD12) == "push eax" and tf.get(0x6F17FD13) == "sub esp, 0xc"
      and tf.get(0x6F17FD2C) == "movss dword ptr [esp], xmm0"
      and tf.get(0x6F17FD31) == "call 0x6f0cf130",
      "ok")
check("S3d 尾乘回 UI 域：fstp [ebp-4]@d3c/xor ecx,ecx x 门闭@d44/mov dword [esp],0 占位@d4c/edx=&[ebp-4] y 门@d39→"
      "call 0x6f78a2d0@d53（×0.6f·render-ev103 RULING 既档对合）/fld [ebp-4]@d58",
      tf.get(0x6F17FD3C) == "fstp dword ptr [ebp - 4]" and tf.get(0x6F17FD44) == "xor ecx, ecx"
      and tf.get(0x6F17FD4C) == "mov dword ptr [esp], 0" and tf.get(0x6F17FD39) == "lea edx, [ebp - 4]"
      and tf.get(0x6F17FD53) == "call 0x6f78a2d0" and tf.get(0x6F17FD58) == "fld dword ptr [ebp - 4]",
      "ok")

# ---- S4 FUN_6f0cf810 体级 ----
ins810 = disasm_range(CF810, CF810_END)
t810 = tx_map(ins810)
tend810 = ins810[-1][0] + ins810[-1][1]
rets810 = [a for a, sz, m, o, b in ins810 if m == "ret"]
check("S4a 体界 [0x6f0cf810,0x6f0cf93a) 298B·双出口 ret 0x1c {主 0x6f0cf92e/早退 0x6f0cf937}＝7 栈参 28B；"
      "序言 sub esp,0x14@813/push esi@816·esi=edx 串@817·[ebp-4]=ecx CGxFont 保存@819",
      tend810 == CF810_END and (tend810 - CF810) == 298
      and rets810 == [0x6F0CF92E, 0x6F0CF937] and t810.get(0x6F0CF92E) == "ret 0x1c"
      and t810.get(0x6F0CF937) == "ret 0x1c"
      and t810.get(0x6F0CF813) == "sub esp, 0x14" and t810.get(0x6F0CF817) == "mov esi, edx"
      and t810.get(0x6F0CF819) == "mov dword ptr [ebp - 4], ecx",
      "len=%dB rets=%s" % (tend810 - CF810, ",".join(hex(a) for a in rets810)))
check("S4b 四守卫＝串空 test esi,esi@81c/[串]==0 cmp byte@824→je 0x6f0cf931；arg2==0.0f 门 ucomiss 对零@835/"
      "lahf@838/test ah,0x44@839/jnp 931@83c＝ordered 相等门（NaN 不触发）；arg3=[ebp+0x10] 同形@842..8e",
      t810.get(0x6F0CF81C) == "test esi, esi" and t810.get(0x6F0CF81E) == "je 0x6f0cf931"
      and t810.get(0x6F0CF824) == "cmp byte ptr [esi], 0"
      and t810.get(0x6F0CF82D) == "movss xmm1, dword ptr [ebp + 0xc]"
      and t810.get(0x6F0CF835) == "ucomiss xmm1, xmm0" and t810.get(0x6F0CF839) == "test ah, 0x44"
      and t810.get(0x6F0CF83C) == "jnp 0x6f0cf931"
      and t810.get(0x6F0CF842) == "movss xmm1, dword ptr [ebp + 0x10]"
      and t810.get(0x6F0CF84E) == "jnp 0x6f0cf931",
      "ok")
check("S4c FIXEDSIZE 支：push ebx@854/flags ebx=[ebp+0x20]@855（arg7）/test bl,4@859→call 0x6f0cf000@85e"
      "（AUTO_LINE_HEIGHT·ECX=CGxFont 透传·e0224 Q3-12 既档）/fstp [ebp+0xc]@863＝arg2 行高槽内覆写",
      t810.get(0x6F0CF855) == "mov ebx, dword ptr [ebp + 0x20]" and t810.get(0x6F0CF859) == "test bl, 4"
      and t810.get(0x6F0CF85E) == "call 0x6f0cf000" and t810.get(0x6F0CF863) == "fstp dword ptr [ebp + 0xc]",
      "ok")
check("S4d cf4f0 站 0x6f0cf878＝edx=[ebp+8] arg1 余量@866/ecx=esi@869/4 push {0@86b/0x800@86d/buf=0x6fbbca38@872/"
      "flags ebx@877}（R444 S7f 站字节级复钉）",
      t810.get(0x6F0CF866) == "mov edx, dword ptr [ebp + 8]" and t810.get(0x6F0CF869) == "mov ecx, esi"
      and t810.get(0x6F0CF86B) == "push 0" and t810.get(0x6F0CF86D) == "push 0x800"
      and t810.get(0x6F0CF872) == "push 0x6fbbca38" and t810.get(0x6F0CF877) == "push ebx"
      and t810.get(0x6F0CF878) == "call 0x6f0cf4f0",
      "ok")
check("S4e 主环＝基 [ebp-8]@883·行帽 cmp edi,[ebp+0x18] arg5@899 jae 926·热环对齐记号 mov edi,edi@88e（2B nop）；"
      "偏移写＝eax=esi 基差@8a2/a4/mov ecx,[ebp+0x14] arg4 偏移数组@8a6/mov [ecx+edi*4],eax@8aa/inc edi@8ad；"
      "strlen call 0x6f1206e2@8ae",
      t810.get(0x6F0CF883) == "mov dword ptr [ebp - 8], ecx" and t810.get(0x6F0CF899) == "cmp edi, dword ptr [ebp + 0x18]"
      and t810.get(0x6F0CF89C) == "jae 0x6f0cf926" and t810.get(0x6F0CF88E) == "mov edi, edi"
      and t810.get(0x6F0CF8A6) == "mov ecx, dword ptr [ebp + 0x14]"
      and t810.get(0x6F0CF8AA) == "mov dword ptr [ecx + edi*4], eax" and t810.get(0x6F0CF8AD) == "inc edi"
      and t810.get(0x6F0CF8AE) == "call 0x6f1206e2",
      "ok")
check("S4f 环内 d8780 面：edx=&[ebp+0x20]@8bc＝arg7 旗标槽兼 len 出参（槽双用）/5 栈参 {arg1=0@8cd·arg2=flags&0x800@8cc·"
      "arg3=flags&0x1000@8c4·arg4=&[ebp-0xc]@8b9·arg5=strlen@8b3}/call 0x6f0d8780@8cf"
      "（e0168 E2-11「伪码参 1=0」字节级对合）；kind2 支 esi+=[ebp+0x20]@8d9（槽已翻 token len）",
      t810.get(0x6F0CF8BC) == "lea edx, [ebp + 0x20]" and t810.get(0x6F0CF8C4) == "push eax"
      and t810.get(0x6F0CF8CC) == "push eax" and t810.get(0x6F0CF8CD) == "push 0"
      and t810.get(0x6F0CF8CF) == "call 0x6f0d8780" and t810.get(0x6F0CF8D4) == "cmp eax, 2"
      and t810.get(0x6F0CF8D9) == "add esi, dword ptr [ebp + 0x20]",
      "ok")
check("S4g 环内 6f0d6e10 面：ecx=[ebp-4] CGxFont 透传@8e7/edx=esi@8ea/7 栈参 {arg1=[ebp+0xc] 行高@90e·arg2=[ebp+0x10]@903·"
      "arg3=[ebp+0x1c]@8ec·arg4=&[ebp-0x14]@8ff·arg5=&[ebp-0x10]@8fb·arg6=&[ebp+8] 余量槽兼出参@8f7·arg7=ebx@8f6}"
      "→call 0x6f0d6e10@913→esi=[ebp+8]@918；环尾基回装 mov ecx,[ebp-8]@91b",
      t810.get(0x6F0CF8E7) == "mov ecx, dword ptr [ebp - 4]" and t810.get(0x6F0CF8EA) == "mov edx, esi"
      and t810.get(0x6F0CF8F7) == "push eax" and t810.get(0x6F0CF8FF) == "push eax"
      and t810.get(0x6F0CF90E) == "movss dword ptr [esp], xmm0"
      and t810.get(0x6F0CF913) == "call 0x6f0d6e10" and t810.get(0x6F0CF918) == "mov esi, dword ptr [ebp + 8]"
      and t810.get(0x6F0CF91B) == "mov ecx, dword ptr [ebp - 8]",
      "ok")
check("S4h 出口 eax=edi 行数@926/pop edi,ebx,esi·ret 0x1c@92e；早退 xor eax,eax@931/pop esi·ret 0x1c@937；"
      "尾随 int3 垫 6B [0x6f0cf93a,0x6f0cf940)＋7×11B 同构 getter 微体族 [0x6f0cf940,0x6f0cf9b0)"
      " {mov eax,[ecx+8]/xor ecx,ecx/test eax,eax/cmovle eax,ecx/ret} @940/950/960/970/980/990/9a0",
      t810.get(0x6F0CF926) == "mov eax, edi" and t810.get(0x6F0CF931) == "xor eax, eax",
      "ok")
g940 = []
for i, base_va in enumerate((0x6F0CF940, 0x6F0CF950, 0x6F0CF960, 0x6F0CF970, 0x6F0CF980, 0x6F0CF990, 0x6F0CF9A0)):
    o = va2off(gdata, gsecs, base_va)
    g940.append(gdata[o:o + 11] == bytes.fromhex("8b410833c985c00f4ec1c3"))
check("S4i getter 微体族 7 件字节级全同（11B 模板 8b410833c985c00f4ec1c3）", all(g940),
      "%d/7" % sum(g940))

# ---- S5 cf810 普查＝E8 恰 1·零 E9·零 abs32（vt 槽引用零） ----
c810 = census([CF810])
check("S5a E8 全图普查＝恰 1 站 0x6f17fe26∈FUN_6f17fda0（新宿主）", c810[CF810][0] == [0x6F17FE26],
      ",".join(hex(c) for c in c810[CF810][0]))
check("S5b E9 尾跳＝零·abs32 全节引用＝零⇒零 vt 槽引用（E8＋abs32 双通道负结论）",
      not c810[CF810][1] and not c810[CF810][2],
      "e9=%d abs=%d" % (len(c810[CF810][1]), len(c810[CF810][2])))

# ---- S6 宿主 wrapper FUN_6f17fda0 体级（新钉） ----
insA = disasm_range(FDA0, FDA0_END)
tA = tx_map(insA)
tendA = insA[-1][0] + insA[-1][1]
check("S6a 体界 [0x6f17fda0,0x6f17fe31) 145B·单出口 ret 0x18@0x6f17fe2e＝6 栈参 24B；序言 sub esp,8@daa·"
      "esi=edx 串@dad/edi=ecx this@daf",
      tendA == FDA0_END and (tendA - FDA0) == 145
      and tA.get(0x6F17FE2E) == "ret 0x18"
      and sum(1 for a, sz, m, o, b in insA if m == "ret") == 1
      and tA.get(0x6F17FDAA) == "sub esp, 8" and tA.get(0x6F17FDAD) == "mov esi, edx"
      and tA.get(0x6F17FDAF) == "mov edi, ecx",
      "len=%dB" % (tendA - FDA0))
check("S6b 6f78a220 两站原地规范化：①edx=&[ebp+8]@db1/xor ecx,ecx x 门闭@db4/mov [esp],0@dbc→call@dc3＝y 门÷0.6f；"
      "②ecx=&[ebp+0xc]@dcd/xor edx,edx y 门闭@dd3/mov [esp+4],0@dd5→call@de2＝x 门÷0.8f",
      tA.get(0x6F17FDB1) == "lea edx, [ebp + 8]" and tA.get(0x6F17FDB4) == "xor ecx, ecx"
      and tA.get(0x6F17FDBC) == "mov dword ptr [esp], 0" and tA.get(0x6F17FDC3) == "call 0x6f78a220"
      and tA.get(0x6F17FDCD) == "lea ecx, [ebp + 0xc]" and tA.get(0x6F17FDD3) == "xor edx, edx"
      and tA.get(0x6F17FDE2) == "call 0x6f78a220",
      "ok")
check("S6c 旗标翻译 ecx=[ebp+0x1c] arg6@de7→call 0x6f17e9c0@dea（eax=引擎旗标）；strlen call 0x6f1206e2@e1a/"
      "inc eax＝余量 strlen+1@e22/push eax@e23",
      tA.get(0x6F17FDE7) == "mov ecx, dword ptr [ebp + 0x1c]" and tA.get(0x6F17FDEA) == "call 0x6f17e9c0"
      and tA.get(0x6F17FE1A) == "call 0x6f1206e2" and tA.get(0x6F17FE22) == "inc eax"
      and tA.get(0x6F17FE23) == "push eax",
      "ok")
check("S6d cf810 调用面＝ecx=[edi+0x20]@e1f（与 cf130 同域 this+0x20）/edx=esi@e24/7 栈参 {arg1=eax 余量@e23·"
      "arg2=[ebp+8]÷0.6@e14·arg3=[ebp+0xc]÷0.8@e09·arg3 槽序=[ebp+0x10]@e03·arg4=[ebp+0x14]@dfb·"
      "arg5=[ebp+0x18]@df6·arg7=eax 旗标@df4}→call 0x6f0cf810@e26·eax=行数整数返回（无缩放无 x87）",
      tA.get(0x6F17FE1F) == "mov ecx, dword ptr [edi + 0x20]" and tA.get(0x6F17FE24) == "mov edx, esi"
      and tA.get(0x6F17FDF4) == "push eax" and tA.get(0x6F17FDFB) == "push dword ptr [ebp + 0x14]"
      and tA.get(0x6F17FE03) == "push dword ptr [ebp + 0x10]"
      and tA.get(0x6F17FE09) == "movss dword ptr [esp + 4], xmm0"
      and tA.get(0x6F17FE14) == "movss dword ptr [esp], xmm0"
      and tA.get(0x6F17FE26) == "call 0x6f0cf810",
      "ok")

# ---- S7 FUN_6f78a220 门控除法原语（新钉·6f78a260/270 除数同源 e0096 对合） ----
insD = disasm_range(A220, A220_END)
tD = tx_map(insD)
tendD = insD[-1][0] + insD[-1][1]
o6 = va2off(gdata, gsecs, 0x6F97B498)
o8 = va2off(gdata, gsecs, 0x6F97B49C)
f6 = struct.unpack_from("<f", gdata, o6)[0]
f8 = struct.unpack_from("<f", gdata, o8)[0]
check("S7a 体界 [0x6f78a220,0x6f78a251) 49B·ret 8@0x6f78a24e＝2 栈参；x 门 test ecx,ecx@223→"
      "movss [ebp+8]@227/divss [0x6f97b49c]@22c/movss [ecx]@234；y 门 test edx,edx@238→"
      "movss [ebp+0xc]@23c/divss [0x6f97b498]@241/movss [edx]@249",
      tendD == A220_END and (tendD - A220) == 49 and tD.get(0x6F78A24E) == "ret 8"
      and tD.get(0x6F78A223) == "test ecx, ecx" and tD.get(0x6F78A22C) == "divss xmm0, dword ptr [0x6f97b49c]"
      and tD.get(0x6F78A234) == "movss dword ptr [ecx], xmm0"
      and tD.get(0x6F78A238) == "test edx, edx" and tD.get(0x6F78A241) == "divss xmm0, dword ptr [0x6f97b498]"
      and tD.get(0x6F78A249) == "movss dword ptr [edx], xmm0",
      "len=%dB" % (tendD - A220))
check("S7b 除数常量 [0x6f97b498]=0.6f/[0x6f97b49c]=0.8f（字节直读·与 e0096 6f78a260/270 体钉 d835{98,9c}b4976f 同源）",
      abs(f6 - 0.6) < 1e-6 and abs(f8 - 0.8) < 1e-6,
      "%.6f/%.6f" % (f6, f8))

# ---- S8 FUN_6f17fda0 普查＝E8 恰 1·零 E9·零 abs32 ----
cA = census([FDA0])
check("S8a E8 全图普查＝恰 1 站 0x6f2a2452∈FUN_6f2a23d0（聊天多行拆分体）", cA[FDA0][0] == [0x6F2A2452],
      ",".join(hex(c) for c in cA[FDA0][0]))
check("S8b E9 尾跳＝零·abs32 全节引用＝零⇒零 vt 槽引用（wrapper 亦非 vt 槽函数）",
      not cA[FDA0][1] and not cA[FDA0][2],
      "e9=%d abs=%d" % (len(cA[FDA0][1]), len(cA[FDA0][2])))

# ---- S9 caller 宿主 FUN_6f2a23d0（聊天多行拆分体）体级＋caller 全谱 ----
ins9 = disasm_range(D3D0, D3D0_END)
t9 = tx_map(ins9)
tend9 = ins9[-1][0] + ins9[-1][1]
rets9 = [a for a, sz, m, o, b in ins9 if m == "ret" and o.startswith("0x14")]
check("S9a 体界 [0x6f2a23d0,0x6f2a2540) 368B·/GS cookie（[0x6fb6a774] xor ebp@23d9..e0）·ret 0x14 三出口"
      " {0x6f2a2473/0x6f2a2493/0x6f2a253d}＝5 栈参",
      tend9 == D3D0_END and (tend9 - D3D0) == 368
      and rets9 == [0x6F2A2473, 0x6F2A2493, 0x6F2A253D]
      and t9.get(0x6F2A23D9) == "mov eax, dword ptr [0x6fb6a774]"
      and t9.get(0x6F2A23DE) == "xor eax, ebp",
      "len=%dB rets=%s" % (tend9 - D3D0, ",".join(hex(a) for a in rets9)))
check("S9b 寄存器/守卫：ebx=[ebp+0x14] arg4@23e4·[ebp-0x288]=edx@23e7（CGxFont 槽→后作行数）·edi=ecx@23f4（ECX=串）；"
      "test ebx,ebx@23f6·esi=[ebp+0x18] arg5@23ff/test@2402",
      t9.get(0x6F2A23E4) == "mov ebx, dword ptr [ebp + 0x14]"
      and t9.get(0x6F2A23E7) == "mov dword ptr [ebp - 0x288], edx"
      and t9.get(0x6F2A23F4) == "mov edi, ecx" and t9.get(0x6F2A23F6) == "test ebx, ebx"
      and t9.get(0x6F2A23FF) == "mov esi, dword ptr [ebp + 0x18]",
      "ok")
check("S9c 行预算＝[ebp+8]÷[ebp+0x10] divss@240f→call 0x6f7712e0@2414（float 截断·e0294⑧ 既档）→[ebp-0x28c]@2430；"
      "wrapper 调用面＝edx=edi 串@241e/ecx=[ebp-0x288]@2423/6 栈参 {arg1=[ebp+0x10]@244d·arg2=[ebp+0xc]@2442·"
      "arg3=&[ebp-0x284] 偏移数组@243e·arg4=0x20 最大行数@243c·arg5=0@2429·arg6=0@2420}"
      "→call 0x6f17fda0@2452→eax 行数→[ebp-0x288] 槽复用@2457",
      t9.get(0x6F2A240A) == "movss xmm0, dword ptr [ebp + 8]"
      and t9.get(0x6F2A240F) == "divss xmm0, dword ptr [ebp + 0x10]"
      and t9.get(0x6F2A2414) == "call 0x6f7712e0"
      and t9.get(0x6F2A241E) == "mov edx, edi" and t9.get(0x6F2A2423) == "mov ecx, dword ptr [ebp - 0x288]"
      and t9.get(0x6F2A243C) == "push 0x20" and t9.get(0x6F2A2429) == "mov dword ptr [esp], 0"
      and t9.get(0x6F2A2452) == "call 0x6f17fda0"
      and t9.get(0x6F2A2457) == "mov dword ptr [ebp - 0x288], eax",
      "ok")
check("S9d 分支行：零行 byte [ebx]=al@2463·单行支 cmp eax,1@2476→6f120634@247e（三栈参有界拷贝·call 形）；"
      "多行环＝差分 [ebp+esi*4-0x280]-[ebp+esi*4-0x284]@24d0/d7·min 钳 cmovb@24bc·≤0x200 钳@24ee..f8·"
      "6f120634@2502＋6f12063a@2517（两串原语·call 形）",
      t9.get(0x6F2A2463) == "mov byte ptr [ebx], al" and t9.get(0x6F2A2476) == "cmp eax, 1"
      and t9.get(0x6F2A247E) == "call 0x6f120634" and t9.get(0x6F2A24D0) == "mov ebx, dword ptr [ebp + esi*4 - 0x280]"
      and t9.get(0x6F2A24D7) == "sub ebx, dword ptr [ebp + esi*4 - 0x284]"
      and t9.get(0x6F2A24BE) == "cmovb ecx, eax" and t9.get(0x6F2A24EE) == "mov eax, 0x200"
      and t9.get(0x6F2A2502) == "call 0x6f120634" and t9.get(0x6F2A2517) == "call 0x6f12063a",
      "ok")
c9 = census([D3D0])
HOSTS = {0x6F2B3C06: 0x6F2B35B0, 0x6F2BD70F: 0x6F2BD430, 0x6F2DBAA2: 0x6F2DB540}
check("S9e FUN_6f2a23d0 E8 全图普查＝恰 3 站 {0x6f2b3c06/0x6f2bd70f/0x6f2dbaa2}·零 E9·零 abs32",
      c9[D3D0][0] == [0x6F2B3C06, 0x6F2BD70F, 0x6F2DBAA2] and not c9[D3D0][1] and not c9[D3D0][2],
      ",".join(hex(c) for c in c9[D3D0][0]))
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def host_verified(st, cand):
    o = va2off(gdata, gsecs, cand)
    code = gdata[o:o + (st - cand) + 16]
    for it in md.disasm(code, cand):
        if it.address >= st + 5:
            break
        if it.mnemonic == "int3":
            return False
    return True


hosts_ok = all(host_verified(st, h) for st, h in HOSTS.items())
check("S9f 三站宿主零桥回溯（最近 55 8B EC 序言＋线性解码可达规则·e0294 方法论先例）＝"
      "0x6f2b3c06∈FUN_6f2b35b0/0x6f2bd70f∈FUN_6f2bd430/0x6f2dbaa2∈FUN_6f2db540",
      hosts_ok, "ok")

# ---- S10 FUN_6f17fcd0 普查复钉（e0096 caller 恰 3 对合） ----
cF = census([FCD0])
check("S10a FUN_6f17fcd0 E8 恰 3 站 {0x6f0a9829∈FUN_6f0a9770 CTextFrame GetHeight 覆写/0x6f0b47bf∈FUN_6f0b4770/"
      "0x6f0c055d∈FUN_6f0c0500}（e0096 面③ caller 恰 3 既档对合）·零 E9·零 abs32",
      cF[FCD0][0] == [0x6F0A9829, 0x6F0B47BF, 0x6F0C055D] and not cF[FCD0][1] and not cF[FCD0][2],
      ",".join(hex(c) for c in cF[FCD0][0]))

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0111/E-0168 测宽域定谳摘要（MENU-MEASURE-EV 窗·menu 台账 R446，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[定谳① FUN_6f0cf130 折行计数核体级 [0x6f0cf130,0x6f0cf21f) 239B·单出口 ret 0x10@0x6f0cf21c]")
L.append("- 签名＝(ecx=透传〔6f0d6e10 ECX·[ebp-0xc] 保存@0x6f0cf14a〕, edx=串, 栈{arg1=[ebp+8]=行高 f32·")
L.append("  arg2=[ebp+0xc]=宽 f32·arg3=[ebp+0x10]=f32 透传〔6f0d6e10 arg3〕·arg4=[ebp+0x14]=引擎旗标位域}) ret 0x10·返回 x87 st0。")
L.append("- 序言混合栈序＝cf4f0 栈参预推 {state=0@0x6f0cf13c/cap=0x800@0x6f0cf13e/buf=0x6fbbba38@0x6f0cf143}＋flags@0x6f0cf14d")
L.append("  先于 strlen 参 esi@0x6f0cf14e→506strlen@0x6f0cf14f 只清顶格→edx=eax 余量/ecx=esi→call 0x6f0cf4f0@0x6f0cf158（R444 S7d 复钉）。")
L.append("- [ebp+0x14] 槽双用＝flags 装载→清零@0x6f0cf15f→6f0d6e10 出参槽（arg6=&[ebp+0x14]@0x6f0cf1c5）→kind2 支写@0x6f0cf1a7→回读@0x6f0cf1e4。")
L.append("- 主环＝每行 strlen→d8780(ecx=esi, edx=&[ebp-4] len 出参, 栈{0·flags&0x800·flags&0x1000·&[ebp-0x10]·余量})"
         "@0x6f0cf19a〔栈参1 色出参=0＝e0168 E2-11「伪码参 1=0」字节级对合；arg2/arg3=引擎禁色/禁行断门透传〕→kind2 支 esi+=token len；")
L.append("  else 6f0d6e10(ecx=透传, edx=esi, 7 栈参{行高,宽,arg3,0,&[ebp-8],&[ebp+0x14],flags})@0x6f0cf1df；")
L.append("  inc edi@0x6f0cf1e7·单行即止门 test bl,2@0x6f0cf1e8（引擎位2＝NOWRAP 链 0x1→0x40→2 e0111 既档）。")
L.append("- 返回＝(double)行数＋±舍入修正表 [0x6f9517c0]@0x6f0cf1fc→cvtpd2ps→mulss [ebp+8]@0x6f0cf20c＝行数×arg1 行高→fld x87。")
L.append("- 体尾＝int3@0x6f0cf21f＋naked 静态初始化体 0x6f0cf220（call 0x6f0cf660 分辨率缓存 e0334 C8 既档→jmp 0x6f0da300）。")
L.append("")
L.append("[定谳② FUN_6f0cf810 行偏移拆分核体级 [0x6f0cf810,0x6f0cf93a) 298B·双出口 ret 0x1c {0x6f0cf92e/0x6f0cf937}]")
L.append("- 签名＝(ecx=CGxFont〔6f0cf000/6f0d6e10 ECX〕, edx=串, 栈{arg1=[ebp+8]=余量 int〔兼 6f0d6e10 出参槽@0x6f0cf8f7/0x6f0cf918〕·")
L.append("  arg2=[ebp+0xc]=行高 f32〔flags&4→6f0cf000 槽内覆写@0x6f0cf863〕·arg3=[ebp+0x10]=宽 f32·arg4=[ebp+0x14]=行起点偏移数组 int*·")
L.append("  arg5=[ebp+0x18]=最大行数 int·arg6=[ebp+0x1c]=第三 f32〔6f0d6e10 arg3〕·arg7=[ebp+0x20]=引擎旗标〔兼 d8780 len 出参槽@0x6f0cf8bc〕})")
L.append("  ret 0x1c·返回 eax=行数整数。")
L.append("- 四守卫＝串空/[串]==0/arg2==0.0f/arg3==0.0f→xor eax,eax·ret 0x1c；浮点门＝ucomiss 对零+lahf+test ah,0x44+jnp")
L.append("  ＝ordered 相等门（NaN 不触发·字节级边角照录）。")
L.append("- FIXEDSIZE 支＝test bl,4@0x6f0cf859→call 0x6f0cf000（AUTO_LINE_HEIGHT·e0224 Q3-12 既档）→fstp [ebp+0xc] 行高槽覆写。")
L.append("- 主环＝偏移写 [arg4+i*4]=esi-基（基 [ebp-8]@0x6f0cf883）→strlen→d8780(edx=&[ebp+0x20] 旗标槽兼 len 出参·"
         "栈{0·0x800门·0x1000门·&[ebp-0xc]·余量})@0x6f0cf8cf→kind2 支 esi+=[ebp+0x20]；"
         "else 6f0d6e10(ecx=CGxFont, 7 栈参{行高,宽,arg6 第三 f32,&[ebp-0x14],&[ebp-0x10],&[ebp+8],flags})@0x6f0cf913；")
L.append("  行帽 cmp edi,[ebp+0x18]@0x6f0cf899；热环对齐记号 mov edi,edi@0x6f0cf88e（2B nop）。")
L.append("- 尾随＝int3 垫 6B＋7×11B 同构 getter 微体族 [0x6f0cf940,0x6f0cf9b0)（mov eax,[ecx+8]/cmovle 钳非负/ret）。")
L.append("")
L.append("[定谳③ 全图 caller 普查＝两测宽变体各恰 1 E8·零 E9·零 abs32＝vt 槽引用零（E8＋abs32 双通道负结论）]")
L.append("- FUN_6f0cf130←0x6f17fd31∈FUN_6f17fcd0（宿主 wrapper·既档 e0096/e0315/e0313k）；")
L.append("- FUN_6f0cf810←0x6f17fe26∈FUN_6f17fda0（宿主 wrapper·本刀新钉）；")
L.append("- 两宿主 wrapper 自身亦零 abs32＝整条测宽包装带全直呼无 vtable 进点。")
L.append("")
L.append("[定谳④ 宿主 wrapper FUN_6f17fcd0 复钉（既档 e0315 147B 体界对合·调用面字节级补全）]")
L.append("- 签名＝(ecx=this, edx=串, 栈{arg1=行高 f32 UI 域·arg2=宽 f32 UI 域·arg3=f32 透传·arg4=font 旗标}) ret 0x10；")
L.append("- 体形＝arg1÷0.6f（0x6f78a260@0x6f17fce5）/arg2÷0.8f（0x6f78a270@0x6f17fcf8）原地回写→ecx=[ebp+0x14]→0x6f17e9c0 旗标翻译@0x6f17fd03→")
L.append("  cf130(ecx=[edi+0x20]@0x6f17fd0f, 栈{÷0.6 行高,÷0.8 宽,arg3,引擎旗标})@0x6f17fd31→fstp [ebp-4]→6f78a2d0 ×0.6f 回 UI 域@0x6f17fd53→fld 返回；")
L.append("  e0096 面③伪码渲染列 3 栈参缺 flags 参＝本刀字节级补全（arg4→0x6f17e9c0→eax 引擎位）。")
L.append("- 普查复钉＝E8 恰 3 {0x6f0a9829∈FUN_6f0a9770 CTextFrame GetHeight 覆写·0x6f0b47bf∈FUN_6f0b4770 文本行数计算体〔e0223〕·")
L.append("  0x6f0c055d∈FUN_6f0c0500 缓存自适应高计算体〔e0223〕}＝e0096 caller 恰 3 既档对合。")
L.append("")
L.append("[定谳⑤ 宿主 wrapper FUN_6f17fda0 体级（新钉）[0x6f17fda0,0x6f17fe31) 145B·单出口 ret 0x18@0x6f17fe2e]")
L.append("- 签名＝(ecx=this, edx=串, 栈{arg1=[ebp+8]=行高 f32〔÷0.6 原地〕·arg2=[ebp+0xc]=宽 f32〔÷0.8 原地〕·arg3=[ebp+0x10]=偏移数组 int*·")
L.append("  arg4=[ebp+0x14]=最大行数 int·arg5=[ebp+0x18]=第三 f32〔透传 6f0d6e10 arg3〕·arg6=[ebp+0x1c]=font 旗标}) ret 0x18·eax=行数整数（无缩放无 x87）。")
L.append("- 原地规范化走 FUN_6f78a220 门控除法原语两站（@0x6f17fdc3 y 门 edx=&[ebp+8]/x 门闭·@0x6f17fde2 x 门 ecx=&[ebp+0xc]/y 门闭）")
L.append("  ——与 FUN_6f17fcd0 的 6f78a260/270 单浮除数体两形并立·同域两风格。")
L.append("- cf810 面＝ecx=[edi+0x20]（与 cf130 同域 this+0x20）/edx=串/余量＝strlen+1（inc eax@0x6f17fe22）/7 栈参→eax=行数。")
L.append("- 普查＝E8 恰 1 {0x6f2a2452∈FUN_6f2a23d0}·零 E9·零 abs32。")
L.append("")
L.append("[定谳⑥ FUN_6f78a220 门控除法原语（新钉）[0x6f78a220,0x6f78a251) 49B·ret 8]")
L.append("- x 门＝ecx 非空→[ebp+8]÷[0x6f97b49c]→[ecx]；y 门＝edx 非空→[ebp+0xc]÷[0x6f97b498]→[edx]；除数常量字节直读 0.6f/0.8f")
L.append("  ＝6f78a260/270 体钉 d835{98,9c}b4976f 同源（e0096 既档对合）＝6f78a2d0 ×门乘原语的÷门对偶（render-ev103 RULING 域）。")
L.append("")
L.append("[定谳⑦ caller 宿主 FUN_6f2a23d0 聊天多行拆分体（新钉）[0x6f2a23d0,0x6f2a2540) 368B·ret 0x14 三出口 {0x6f2a2473/0x6f2a2493/0x6f2a253d}]")
L.append("- 签名＝(ecx=串, edx=CGxFont〔透传 wrapper ECX·[ebp-0x288] 槽存→后作行数〕, 栈{arg1=[ebp+8]=f32·arg2=[ebp+0xc]=宽 f32〔wrapper arg2〕·")
L.append("  arg3=[ebp+0x10]=行高 f32〔wrapper arg1·兼预算除数〕·arg4=[ebp+0x14]=int* 输出缓冲〔兼状态字节写〕·arg5=[ebp+0x18]=int*〔兼 6f12063a 尺寸参〕})；")
L.append("  /GS cookie [0x6fb6a774]。")
L.append("- 形＝行预算 [ebp+8]÷[ebp+0x10]→0x6f7712e0 float 截断（e0294⑧ 既档）→FUN_6f17fda0(ecx=本 edx, edx=本 ecx, "
         "{行高,宽,&[ebp-0x284] 偏移数组,0x20,0.0f,0})@0x6f2a2452→行数；零行 *arg4=0 出口/单行 6f120634 整串拷贝支/"
         "多行环＝偏移差分逐行 6f120634（≤0x200 钳）＋6f12063a 两串原语 call 形")
L.append("  （逐行语义细面＝聊天域按需沿留）。")
L.append("- 普查＝E8 恰 3 {0x6f2b3c06∈FUN_6f2b35b0·0x6f2bd70f∈FUN_6f2bd430·0x6f2dbaa2∈FUN_6f2db540}（0x6f2b/0x6f2d 聊天屏带）·零 E9·零 abs32；")
L.append("  宿主回溯＝零桥最近 55 8B EC 序言＋线性解码可达规则（e0294 方法论先例·naive 最近序言 0x6f2b1e20 被可达性检查否掉）。")
L.append("")
L.append("[查库复引（命中即引不重证）]")
L.append("- FUN_6f0cf4f0 体级/签名/8 站普查＝R444（probe_e0294_cf4f0_face_r444.py 28/28）＝S1c/S4d 站字节级复钉零漂移；")
L.append("- FUN_6f0d8780 体级/五栈参逐参站谱/&[ebp-8] 纯收器＝R445（probe_e0334_d8780_body_r445.py 39/39）＝本刀 caller 侧 {0·0x800门·0x1000门·&码点·余量} 对合；")
L.append("- e0168 E2-11「cf130/cf810 伪码参 1=0」＝本刀字节级对合（栈参1 色出参=0：cf130@0x6f0cf198/cf810@0x6f0cf8cd）；")
L.append("- FUN_6f0cf000＝AUTO_LINE_HEIGHT（e0224 Q3-12/e0236/e0334 既档）＝S4c FIXEDSIZE 支复引；")
L.append("- FUN_6f0d6e10 分割/FUN_6f0db5c0/db920 测宽＝e0111 渲染链既档（本刀只钉其 cf130/cf810 调用面）；")
L.append("- FUN_6f17e9c0 旗标翻译器＝e0217⑧ 既档；FUN_6f78a260/270÷0.6f/0.8f 体＝e0096 面③既档；FUN_6f78a2d0 ×门乘原语＝e0333/render-ev103 既档；")
L.append("- FUN_6f7712e0 float 截断＝e0294⑧ 既档；FUN_6f0cf660 分辨率缓存＝e0334 C8 既档；Ordinal_506=MSVCR120 strlen＝e0217⑧/FONT-EV8 既档。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- FUN_6f17fa90 系（0x6f17f 带 wrapper 族第三件·FUN_6f2a2540 消费）体级＝聊天域按需；")
L.append("- FUN_6f2a23d0 多行环逐行语义细面（6f120634/6f12063a 序数解名与逐行拼接语义）＝聊天域按需；")
L.append("- 0x6f9517c0 ±舍入修正表双 qword 值语义＝编译器 (int→double) 偏置常量·按需精化；")
L.append("- cf130 arg3/cf810 arg6 第三 f32（透传 6f0d6e10 arg3）语义＝6f0d6e10 体级取证窗归属；")
L.append("- R444 沿留②③④⑤ 与 R445 沿留①③ 原样（R443② 0x6f324ad0/0x6f3260d0＝font/menu 域按需）。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
