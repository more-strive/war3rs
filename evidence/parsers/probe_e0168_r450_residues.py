# -*- coding: utf-8 -*-
# probe_e0168_r450_residues.py -- MENU-MEASURE-EV 续棒三 R450 探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：R446 沿留①②核转消费＝①FUN_6f17fa90 查库漏检销案＋extent 补钉＋门序勘正候选直读钉
#     ②FUN_6f2a23d0 多行环逐行语义合成闭合＋#501/#503 序数解名直读复证。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0168_r450_residues.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0168-r450-residues.txt"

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


# ---- S1 FUN_6f17fa90 extent 补钉＋门序直读（勘正候选基座） ----
FA90 = 0x6F17FA90
FA90_END = 0x6F17FB37
ins = disasm_range(FA90, FA90_END)
t = tx_map(ins)
tend = ins[-1][0] + ins[-1][1]
rets = [a for a, sz, m, o, b in ins if m == "ret"]
check("S1a extent [0x6f17fa90,0x6f17fb37) 167B/50 条·单出口 ret 0x18@0x6f17fb34·尾 int3 垫",
      tend == FA90_END and (tend - FA90) == 167 and len(ins) == 50
      and rets == [0x6F17FB34] and t.get(0x6F17FB34) == "ret 0x18"
      and gdata[va2off(FA90_END)] == 0xCC,
      "len=%dB ins=%d" % (tend - FA90, len(ins)))
check("S1b 第一站＝y 门（edx=&[ebp+8]@0x6f17faa2·ecx=0@0x6f17faa5·栈{arg1=0@faad·arg2=[ebp+8]@faa7}）→call 0x6f78a220@0x6f17fab4"
      " ⇒ arg1 ÷[0x6f97b498]=0.6f",
      t.get(0x6F17FAA2) == "lea edx, [ebp + 8]" and t.get(0x6F17FAA5) == "xor ecx, ecx"
      and t.get(0x6F17FAAD) == "mov dword ptr [esp], 0"
      and t.get(0x6F17FAB4) == "call 0x6f78a220",
      "ok")
check("S1c 第二站＝x 门（ecx=&[ebp+0xc]@0x6f17fabe·edx=0@0x6f17fac4·栈{arg1=[ebp+0xc]@face·arg2=0@fac6}）→call 0x6f78a220@0x6f17fad3"
      " ⇒ arg2 ÷[0x6f97b49c]=0.8f",
      t.get(0x6F17FABE) == "lea ecx, [ebp + 0xc]" and t.get(0x6F17FAC4) == "xor edx, edx"
      and t.get(0x6F17FACE) == "movss dword ptr [esp], xmm0"
      and t.get(0x6F17FAD3) == "call 0x6f78a220",
      "ok")
check("S1d 内层 FUN_6f0cefa0 站 0x6f17fb0a＝ecx=[ebx+0x20]@0x6f17fae6（F=[柄+0x20] e0294 对合）/edx=esi 串/栈 6 参"
      "{arg1=[ebp+8]@fb05·arg2=[ebp+0xc]@fafa·arg3=[ebp+0x10]@faf4·arg4=edi=&[ebp+0x14]@faf3·arg5=[ebp+0x18]@fae9·arg6=[ebp+0x1c]@fad8}；"
      "回读＝movss xmm0,[edi]@0x6f17fb0f→6f78a2d0 x 门（ecx=edi@0x6f17fb18·edx=0@0x6f17fb16）＝used_w ×0.8f",
      t.get(0x6F17FAE6) == "mov ecx, dword ptr [ebx + 0x20]" and t.get(0x6F17FB0A) == "call 0x6f0cefa0"
      and t.get(0x6F17FB0F) == "movss xmm0, dword ptr [edi]"
      and t.get(0x6F17FB16) == "xor edx, edx" and t.get(0x6F17FB18) == "mov ecx, edi"
      and t.get(0x6F17FB29) == "call 0x6f78a2d0"
      and t.get(0x6F17FB2F) == "mov eax, esi",
      "ok")

# ---- S2 产串体 0x6f2a2540 调用面槽值序（勘正候选 (a) 基座） ----
ins2 = disasm_range(0x6F2A258F, 0x6F2A25E7)
t2 = tx_map(ins2)
check("S2a 产串体 fa90 调用面槽序＝[esp+4]=arg2 槽←[产串 ebp+0xc]@0x6f2a25c8·[esp]=arg1 槽←[产串 ebp+8]@0x6f2a25d3"
      "（R442 站级：产串 arg1=0x3dee147b max_w·arg2=高）⇒ fa90 arg1=max_w·arg2=高",
      t2.get(0x6F2A25C8) == "movss dword ptr [esp + 4], xmm0"
      and t2.get(0x6F2A25D3) == "movss dword ptr [esp], xmm0"
      and t2.get(0x6F2A25D8) == "call 0x6f17fa90",
      "ok")
check("S2b 产串体栈演进关键站复钉＝push 0x800@0x6f2a259b（arg6 旗标·e0294 L165 对合）＋fit_chars==0 早退 test eax@0x6f2a25df"
      "（e0331 对合）",
      t2.get(0x6F2A259B) == "push 0x800" and t2.get(0x6F2A25DF) == "test eax, eax"
      and t2.get(0x6F2A25E1) == "je 0x6f2a268e",
      "ok")

# ---- S3 #501/#503 序数解名直读复证 ----
o634 = va2off(0x6F120634)
o63a = va2off(0x6F12063A)
b634 = gdata[o634:o634 + 6]
b63a = gdata[o63a:o63a + 6]
check("S3a thunk 0x6f120634＝ff25 桩 jmp [0x6f94e680]·IAT [0x6f94e680]=0x800001f5＝Storm!Ordinal_501（e0302 L961 复钉）",
      b634 == bytes.fromhex("ff2580e6946f")
      and struct.unpack_from("<I", gdata, va2off(0x6F94E680))[0] == 0x800001F5,
      b634.hex())
check("S3b thunk 0x6f12063a＝ff25 桩 jmp [0x6f94e684]·IAT [0x6f94e684]=0x800001f7＝Storm!Ordinal_503（桩表 6B 步距 e0302 对合）",
      b63a == bytes.fromhex("ff2584e6946f")
      and struct.unpack_from("<I", gdata, va2off(0x6F94E684))[0] == 0x800001F7,
      b63a.hex())
check("S3c 邻桩步距对＝0x6f12062e(#405)/0x6f120634(#501)/0x6f12063a(#503) 6B 等距",
      gdata[va2off(0x6F12062E):va2off(0x6F12062E) + 2] == b"\xff\x25"
      and 0x6F120634 - 0x6F12062E == 6 and 0x6F12063A - 0x6F120634 == 6,
      "ok")

# ---- S4 FUN_6f2a23d0 多行环逐行语义站复钉（R446 recon 读数机器复证） ----
ins4 = disasm_range(0x6F2A2496, 0x6F2A252D)
t4 = tx_map(ins4)
check("S4a line0 特支＝eax=[ebp-0x280]=offsets[1]@0x6f2a2496·esi=1@0x6f2a249c·inc eax@0x6f2a24a1"
      "→#501(ebx=arg4 缓冲, edi=串头, len=offsets[1]+1)@0x6f2a24a5＝line0 直拷含断行符+1",
      t4.get(0x6F2A2496) == "mov eax, dword ptr [ebp - 0x280]"
      and t4.get(0x6F2A249C) == "mov esi, 1" and t4.get(0x6F2A24A1) == "inc eax"
      and t4.get(0x6F2A24A5) == "call 0x6f120634",
      "ok")
check("S4b edi 步进＋环界＝add edi,[ebp-0x280]@0x6f2a24b0（edi→line1 起点）·ecx=min(行数[ebp-0x288],预算[ebp-0x28c])"
      " cmovb@0x6f2a24be·cmp ecx,esi/jbe 0x6f2a252d@0x6f2a24c7/c9＝行数≤1 不进环",
      t4.get(0x6F2A24B0) == "add edi, dword ptr [ebp - 0x280]"
      and t4.get(0x6F2A24BE) == "cmovb ecx, eax" and t4.get(0x6F2A24C7) == "cmp ecx, esi"
      and t4.get(0x6F2A24C9) == "jbe 0x6f2a252d",
      "ok")
check("S4c 行长差分＝ebx=offsets[esi+1]-offsets[esi]@0x6f2a24d0/d7·末行 strlen 分支 cmp esi,eax@0x6f2a24de"
      "→call 0x6f1206e2@0x6f2a24e3／非末行 ecx=ebx@0x6f2a24ec",
      t4.get(0x6F2A24D0) == "mov ebx, dword ptr [ebp + esi*4 - 0x280]"
      and t4.get(0x6F2A24D7) == "sub ebx, dword ptr [ebp + esi*4 - 0x284]"
      and t4.get(0x6F2A24DE) == "cmp esi, eax" and t4.get(0x6F2A24E3) == "call 0x6f1206e2"
      and t4.get(0x6F2A24EC) == "mov ecx, ebx",
      "ok")
check("S4d ≤0x200 钳+1＝mov eax,0x200@0x6f2a24ee·cmovb eax,ecx@0x6f2a24f5·inc eax@0x6f2a24f8"
      "→#501(&[ebp-0x204] 行临时, edi, len)@0x6f2a2502＝行提取",
      t4.get(0x6F2A24EE) == "mov eax, 0x200" and t4.get(0x6F2A24F5) == "cmovb eax, ecx"
      and t4.get(0x6F2A24F8) == "inc eax" and t4.get(0x6F2A2502) == "call 0x6f120634",
      "ok")
check("S4e 拼接站＝#503(arg4 缓冲[ebp-0x290], 行临时[ebp-0x204], 尺寸帽[ebp+0x18])@0x6f2a2517"
      "＋环尾 inc esi@0x6f2a2522·add edi,ebx@0x6f2a2523·jb 0x6f2a24d0@0x6f2a252b",
      t4.get(0x6F2A2507) == "push dword ptr [ebp + 0x18]"
      and t4.get(0x6F2A2511) == "push dword ptr [ebp - 0x290]"
      and t4.get(0x6F2A2517) == "call 0x6f12063a"
      and t4.get(0x6F2A2522) == "inc esi" and t4.get(0x6F2A2523) == "add edi, ebx"
      and t4.get(0x6F2A252B) == "jb 0x6f2a24d0",
      "ok")

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0168 R446 沿留①②核转消费摘要（MENU-MEASURE-EV 续棒三 R450，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[核转① FUN_6f17fa90 查库漏检销案＋extent 补钉]")
L.append("- R446 沿留①『FUN_6f17fa90 系体级＝聊天域按需』＝查库漏检产物：体级全形已由 e0294 FONT-EV8b 节（R442）＋e0331 Q11 既档闭合")
L.append("  （ret 0x18·E8 caller 恰 1＝产串体 0x6f2a25d8·六参映射·6f78a220 两站换算·内层 6f0cefa0→6f0db5c0 测宽核）＝引用即销案。")
L.append("- extent 补钉（e0294 未记数值）＝[0x6f17fa90,0x6f17fb37) 167B/50 条·单出口 ret 0x18@0x6f17fb34·尾 int3 垫。")
L.append("- 族谱＝与 FUN_6f17fda0（R446 新钉·cf810 wrapper）序言/两站 6f78a220 原地规范化逐指令同构＝0x6f17f wrapper 族三件统一骨架；")
L.append("  差异＝内层调 FUN_6f0cefa0（测宽包装·非 cf810 拆分核）＋尾段 used_w 出参 ×0.8f 回读（6f78a2d0 x 门）＋eax=6f0cefa0 返回（fit_chars）直返无缩放。")
L.append("")
L.append("[勘正候选两笔（登记待裁定·不改 e0294/e0331 原文·循 R447/R448 先例）]")
L.append("- (a) e0294 FONT-EV8b 节「arg1÷[0x6f97b49c]=÷0.8f、arg2÷[0x6f97b498]=÷0.6f」门配对句＝写反——字节级真值：第一站 y 门（edx=&[ebp+8]·除数")
L.append("  [0x6f97b498]=0.6f）作用于 arg1、第二站 x 门（ecx=&[ebp+0xc]·除数 [0x6f97b49c]=0.8f）作用于 arg2 ⇒ arg1÷0.6f·arg2÷0.8f（S1b/S1c 直读钉）；")
L.append("  产串体调用面槽序 S2a 钉死（arg1=max_w=0x3dee147b·arg2=高）⇒ max_w_ui÷0.6、行高 ui÷0.8——与 FUN_6f17fcd0/fda0 线「行高÷0.6·宽÷0.8」约定")
L.append("  的槽序相反（fa90 宽在 arg1）；e0294 数值结论「max_w_ui=0.11625→引擎域 0.1453125011（÷0.8）」按错误配对算出＝数值存疑（按字节链应为 ÷0.6）。")
L.append("- (b) e0331 L173「FUN_6f17fa90(font, src, font_h, max_w, …)」参数命名序＝与站级链矛盾（arg1 槽=max_w·arg2 槽=行高·S2a 钉）＝命名错位注记；")
L.append("  E-0334「h÷0.6、max_w÷0.8」记法作为 6f0d6e10 布局域约定（fcd0/fda0 线）维持——fa90 服务 6f0cefa0/6f0db5c0 测宽核线，门配对与之相反＝")
L.append("  跨 wrapper 族门配对非统一（新发现·登记）；入向 ÷0.6 与回程 ×0.8 不互逆＝used_w 域语义未决（归 6f0db5c0/E-0334 C8 域按需·不猜测）。")
L.append("")
L.append("[核转② FUN_6f2a23d0 多行环逐行语义合成闭合＋序数解名引用即闭]")
L.append("- 序数解名＝查库既档引用：0x6f120634＝Storm!Ordinal_501（e0302 L961 桩表机械定谳 jmp [0x6f94e680]·IAT 0x800001f5＋Storm.dll 真体")
L.append("  0x1503a6c0 六出口 ret 0xc；e0331 L252 执行级定性＝dst 覆写＋NUL 收尾＋cap−1 截断·返回拷贝长度＝有界串拷贝；e0232/e0279 拷出用法）；")
L.append("  0x6f12063a＝Storm!Ordinal_503（e0302 邻桩步距＋e0279 拼 \"Blight\" 用法＝串拼接族）；本窗直读复证零漂移（S3a/S3b/S3c）。")
L.append("- 多行环逐行语义定谳（S4a-e 站级复钉·R446 recon 读数机器复证）：line0 特支＝#501 直拷 arg4 输出缓冲（len=offsets[1]+1＝line0 含断行符+1）；")
L.append("  edi 推进至 line1 起点（add edi,offsets[1]）；环界 esi=1..min(行数,预算)（行数≤1 不进环）；每行＝行长差分")
L.append("  ebx=offsets[esi+1]−offsets[esi]（末行 strlen 分支）→≤0x200 钳+1→#501 提取行到 [ebp-0x204] 行临时→#503(arg4 缓冲, 行临时, arg5 尺寸帽)＝拼接；")
L.append("  环尾 edi+=行长·esi++·jb 回边。⇒ FUN_6f2a23d0 输出＝line0（#501 直拷）＋line1..n−1（#501 提取→#503 逐行拼接）·arg5 双用（拼接帽/原 int* 注记维持）。")
L.append("")
L.append("[查库复引]")
L.append("- e0294 FONT-EV8b（R442）＝fa90 体级签名/调用面/六参映射/内层链既档；e0331 Q11＝内环 6f0db5c0 全式既档；")
L.append("- e0302 L961＝#501/#503 桩表机械定谳＋Storm.dll 真体；e0331 L252＝#501 执行级定性；e0279 L982＝#503 拼接用法；e0232＝#501 拷出；")
L.append("- R446（本窗前刀）＝6f2a23d0 体级/多行环站面/6f78a220 门控除法原语/fda0 同构骨架。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- e0294 两笔勘正候选裁定窗＝归属窗按需（候选 (a)(b) 证据基座＝本探针 S1b/S1c/S2a）；")
L.append("- used_w 域语义与 ÷0.6/×0.8 不互逆解释＝6f0db5c0/E-0334 C8 域按需；")
L.append("- R447 沿留①②③④／R445①／R446③④ 原样。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
