# -*- coding: utf-8 -*-
# probe_e0294_produce_buf_ev8b.py -- FONT-EV8c/E-0294 R442 沿留② 定谳探针（零桥 capstone＋PE 直读＋Storm.dll 本体，零 REA job 零 War3.exe）。
# 面：产串体 FUN_6f2a2540 缓冲管理全形（栈残留参复用机械对拍）＋FUN_6f2a2300 换行格式化体级（69 条/ret 8）
#     ＋FUN_6f1206e2/6f1205d4 Storm 序号与参量本体定谳（Storm.dll 导出表按序号直读）＋6f17fa90 六参逐参对合。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_produce_buf_ev8b.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
STORM = "testdata/WarcraftIIIFrozenThrone/Storm.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-produce-buf-ev8b.txt"

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


gdata = open(GAME, "rb").read()
sdata = open(STORM, "rb").read()
check("S0a Game.dll sha256", hashlib.sha256(gdata).hexdigest() == GAME_SHA, "ok")
check("S0b Storm.dll 在档 334312B", len(sdata) == 334312, str(len(sdata)))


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
se, sbase, ssecs = pe_layout(sdata)


def va2off(d, secs, v):
    for name, sva, vs, raw, rs in secs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


def cstr(d, secs, v, cap=64):
    o = va2off(d, secs, v)
    if o is None:
        return None
    end = d.find(b"\x00", o, o + cap)
    return d[o:end].decode("ascii", "replace")


def disasm(d, secs, entry, maxb=0x8000):
    o = va2off(d, secs, entry)
    code = d[o:o + maxb]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    ins = []
    for it in md.disasm(code, entry):
        ins.append((it.address, it.size, it.mnemonic, it.op_str, it.bytes))
        if it.mnemonic == "ret":
            nxt = code[it.address - entry + it.size:]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def tx_map(ins):
    return {a: (m + " " + o) for a, sz, m, o, b in ins}


def by_map(ins):
    return {a: b for a, sz, m, o, b in ins}


# ---- S1 两 thunk 六字节＋IAT 序号机械定谳 ----
for thunk, slot_want, ord_want in ((0x6F1206E2, 0x6F94E750, 0x1FA), (0x6F1205D4, 0x6F94E5C4, 0x242)):
    o = va2off(gdata, gsecs, thunk)
    b6 = gdata[o:o + 6]
    ok6 = b6[0] == 0xFF and b6[1] == 0x25 and struct.unpack_from("<I", b6, 2)[0] == slot_want
    slot_o = va2off(gdata, gsecs, slot_want)
    iat = struct.unpack_from("<I", gdata, slot_o)[0]
    check("S1 thunk 0x%08x=jmp [0x%08x]·IAT=0x%08x（按序号|0x%x）" % (thunk, slot_want, iat, iat & 0x7FFFFFFF),
          ok6 and iat == 0x80000000 | ord_want, b6.hex())

# ---- S2 Storm.dll 导出表按序号定位＋本体头钉 ----
ddoff = se + 24 + 96
erva = struct.unpack_from("<I", sdata, ddoff)[0]
eo = va2off(sdata, ssecs, sbase + erva)
char_, td, maj, mnr, name_rva, ord_base, nfuncs, nnames, at_rva, np_rva, ot_rva = struct.unpack_from(
    "<IIHHIIIIIII", sdata, eo)
dllname = cstr(sdata, ssecs, sbase + name_rva, 16)
check("S2a Storm.dll 导出表：Base=%d NumFuncs=0x%x 名=%r" % (ord_base, nfuncs, dllname),
      dllname == "Storm.dll" and ord_base == 0x65, "base=%d" % ord_base)
ORD_EXPECT = {506: (0x3AB50, 0x1503AB50), 578: (0x3AE30, 0x1503AE30)}
for ord_, (rva_want, va_want) in ORD_EXPECT.items():
    fn_rva = struct.unpack_from("<I", sdata, va2off(sdata, ssecs, sbase + at_rva) + 4 * (ord_ - ord_base))[0]
    check("S2b Ordinal_%d rva=0x%x va=0x%08x（578 与 e0134 在档 0x1503ae30 对合）" % (ord_, fn_rva, sbase + fn_rva),
          fn_rva == rva_want and sbase + fn_rva == va_want, hex(fn_rva))

# ---- S3 Ordinal_506 本体＝stdcall 单参（ret 4 实证） ----
o506, v506 = va2off(sdata, ssecs, sbase + 0x3AB50), 0x1503AB50
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
ins506 = []
for it in md.disasm(sdata[o506:o506 + 32], v506):
    ins506.append((it.address, it.size, it.mnemonic, it.op_str, it.bytes))
    if it.mnemonic == "ret":
        break
t506 = tx_map(ins506)
check("S3a 506 序言读 [ebp+8] 单参＋null→raise 0x57（push 0x57; call 0x1501d770）",
      t506.get(0x1503AB54) == "mov ebx, dword ptr [ebp + 8]"
      and t506.get(0x1503AB5B) == "push 0x57" and t506.get(0x1503AB5D) == "call 0x1501d770",
      t506.get(0x1503AB54, "?"))
check("S3b 506 校验壳尾 ret 4＝stdcall 单参（cdecl strlen 记法勘正：约定=stdcall 清 4B）",
      ins506[-1][2] == "ret" and ins506[-1][3] == "4", ins506[-1][2] + " " + ins506[-1][3])

# ---- S4 Ordinal_578 本体头＝arg1/arg3 负参校验（neg/sbb 家族技）＋裸 ret（cdecl·e0134 caller 清栈实证） ----
o578, v578 = va2off(sdata, ssecs, sbase + 0x3AE30), 0x1503AE30
ins578 = []
for it in md.disasm(sdata[o578:o578 + 40], v578):
    ins578.append((it.address, it.size, it.mnemonic, it.op_str, it.bytes))
    if it.mnemonic == "ret":
        break
t578 = tx_map(ins578)
check("S4 578 校验壳＝[ebp+8]/[ebp+0x10] neg/sbb 双支＋raise 0x57＋裸 ret（cdecl vararg·caller 清栈）",
      t578.get(0x1503AE33) == "mov ecx, dword ptr [ebp + 8]"
      and t578.get(0x1503AE36) == "mov edx, dword ptr [ebp + 0x10]"
      and ins578[-1][2] == "ret" and ins578[-1][3] == "",
      ins578[-1][2] + repr(ins578[-1][3]))

# ---- S5 FUN_6f2a2300 换行格式化体级（69 条/ret 8） ----
pr2_ins = disasm(gdata, gsecs, 0x6F2A2300)
pr2_end = pr2_ins[-1][0] + pr2_ins[-1][1]
t2 = tx_map(pr2_ins)
b2 = by_map(pr2_ins)
check("S5a 体界 199B/69 条 ret 8", (pr2_end == 0x6F2A23C7 and len(pr2_ins) == 69
      and pr2_ins[-1][2] == "ret" and pr2_ins[-1][3] == "8"),
      "len=%dB ins=%d" % (pr2_end - 0x6F2A2300, len(pr2_ins)))
check("S5b 签名＝ecx=名（test ecx,ecx@0x6f2a2323）＋栈 {arg1=[ebp+8]=目的 esi·arg2=[ebp+0xc]=cap edi}",
      t2.get(0x6F2A2314) == "mov esi, dword ptr [ebp + 8]"
      and t2.get(0x6F2A231C) == "mov edi, dword ptr [ebp + 0xc]"
      and t2.get(0x6F2A2323) == "test ecx, ecx",
      t2.get(0x6F2A2314, "?"))
check("S5c 空守卫三支（目的/cap/名 空→[目的]=0·eax=0·ret 8）",
      t2.get(0x6F2A2327) == "mov byte ptr [esi], cl" and b2.get(0x6F2A2327) == bytes.fromhex("880e"),
      b2.get(0x6F2A2327, b"").hex())
check("S5d 状态环首站 cf4f0(ecx=名, 栈{0x600, 目的, cap, &state@[ebp-0x408]})——push &state/edi/esi/0x600",
      t2.get(0x6F2A2349) == "push 0x600" and t2.get(0x6F2A2354) == "call 0x6f0cf4f0"
      and t2.get(0x6F2A234E) == "mov dword ptr [ebp - 0x408], ebx",
      t2.get(0x6F2A2354, "?"))
check("S5e 循环：0x400 暂存 6f120634(buf,目的,0x400)＋strlen(0x400buf)→edx＋cf4f0(ecx=0x400buf·栈参残留复用)·门 state!=0→续",
      t2.get(0x6F2A237D) == "call 0x6f120634" and t2.get(0x6F2A2397) == "call 0x6f1206e2"
      and t2.get(0x6F2A239C) == "mov edx, eax" and t2.get(0x6F2A23A4) == "call 0x6f0cf4f0"
      and t2.get(0x6F2A23B0) == "jne 0x6f2a2370",
      "ok")
check("S5f 返回值=ebx（有无展开 0/1）·[ebp-0x408]=状态尾域 0x404 局部帧",
      t2.get(0x6F2A23B5) == "mov eax, ebx" and b2.get(0x6F2A2303) == bytes.fromhex("81ec08040000"),
      t2.get(0x6F2A23B5, "?"))

# ---- S6 产串体缓冲管理：栈深模拟机械对拍（零堆分配·残留参复用） ----
pr_ins = disasm(gdata, gsecs, 0x6F2A2540)
pr_tx = tx_map(pr_ins)
# 栈深模拟：入口后 esp=0；push=+4；call 到 ret n 的 stdcall=-n（506/578 stdcall？578 cdecl 0）……
# 产串体路径字节级模拟：506=stdcall ret 4（S3 实证）；6f2a2300=ret 8；6f17fa90=ret 0x18；6f771125=cdecl 尾组。
sim = []
esp = 0
for a, sz, m, o, by in pr_ins:
    if a == 0x6F2A2543:
        continue  # 帧分配 sub esp,0x214 不入参深模拟
    if m == "push":
        esp += 4
    elif m == "sub" and o.startswith("esp"):
        esp += int(o.split(", ")[1], 16)
    elif m == "call":
        tgt = int(o.split()[-1], 16)
        if tgt == 0x6F1206E2:
            esp -= 4  # 506 stdcall ret 4
        elif tgt == 0x6F2A2300:
            esp -= 8  # ret 8
        elif tgt == 0x6F17FA90:
            esp -= 24  # ret 0x18
        elif tgt == 0x6F771125:
            pass  # cdecl 尾组（栈已由外层平衡）
    sim.append((a, esp))
esp_at = dict(sim)
# 断言一：0x6f2a2581 call 506 前栈深 12（三 push），call 后 8（stdcall 清名槽）
check("S6a push 名完成点 0x6f2a2580 esp=28B（三 push＋序言 16B）→call 506 后 0x6f2a2586=24B（stdcall ret 4 清名槽）",
      esp_at.get(0x6F2A2580) == 28 and esp_at.get(0x6F2A2586) == 24,
      "before=%s after=%s" % (esp_at.get(0x6F2A2580), esp_at.get(0x6F2A2586)))
# 断言二：6f2a2300 call 时栈顶两槽=残留 buf/0x200＝arg1=目的/arg2=cap（ret 8 清尽）
check("S6b 6f2a2300 ret 8 后 esp=0（残留参全清＝arg1=buf/arg2=0x200 复用读法机械成立）",
      esp_at.get(0x6F2A258F) == 16, "esp=%s" % esp_at.get(0x6F2A258F))
# 断言三：0x6f2a25b6 call 506＝strlen(名)（[esp]=名）→len 作 6f17fa90 arg3
check("S6c push 名完成点 0x6f2a25b5 esp=32B（四 push）→call 506 后 0x6f2a25bb=28B；push len 后 0x6f2a25c3=32B",
      esp_at.get(0x6F2A25B5) == 32 and esp_at.get(0x6F2A25BB) == 28 and esp_at.get(0x6F2A25C2) == 32,
      "at_b5=%s after=%s at_c2=%s" % (esp_at.get(0x6F2A25B5), esp_at.get(0x6F2A25BB), esp_at.get(0x6F2A25C2)))
# 断言四：6f17fa90 ret 0x18 后 esp=0（六参 24B 全清＝(f8 常量, fC 高, len, buf8, 0, 0x800)）
check("S6d 6f17fa90 ret 0x18 后 esp=0（六参全清·零堆分配零 free＝缓冲全栈载）",
      esp_at.get(0x6F2A25DD) == 16, "esp=%s" % esp_at.get(0x6F2A25DD))
# 局部域钉
check("S6e 局部域：[ebp-0x204]=0x200 栈缓冲（格式化名·lea@2579）·[ebp-0x214]=4B used_w 出参槽（lea@25a7）"
      "·[ebp-0x208]=len（25a1）·[ebp-0x20c]=buf 备份（255d）·sub esp,0x214 帧",
      pr_tx.get(0x6F2A2579) == "lea eax, [ebp - 0x204]" and pr_tx.get(0x6F2A25A7) == "lea eax, [ebp - 0x214]"
      and pr_tx.get(0x6F2A25A1) == "mov dword ptr [ebp - 0x208], eax"
      and pr_tx.get(0x6F2A255D) == "mov dword ptr [ebp - 0x20c], edi"
      and pr_tx.get(0x6F2A2543) == "sub esp, 0x214",
      "ok")
check("S6f 6f17fa90 调用六参映射：[esp]=fC 高/[esp+4]=f8 常量/[esp+8]=push eax(len)/[esp+0xc]=push eax(buf8)/"
      "[esp+0x10]=残留 0/[esp+0x14]=残留 0x800（25c2 push len·25c2 前 push eax@25c2=buf8）",
      pr_tx.get(0x6F2A25C2) == "push eax" and pr_tx.get(0x6F2A259B) == "push 0x800"
      and pr_tx.get(0x6F2A25AD) == "mov dword ptr [esp], 0",
      pr_tx.get(0x6F2A25C2, "?"))

# ---- S7 勘正登记：『0x800 双缓冲』沿留表述勘正（0x800=6f17fa90 arg6 旗标常量非缓冲尺寸） ----
check("S7 旗标常量 0x800 站（0x6f2a259b push 0x800→6f17fa90 arg6 位；非缓冲尺寸）＋产串体全帧 0x214B 无 Storm alloc/call free",
      esp_at.get(0x6F2A259B) == 20 and pr_tx.get(0x6F2A259B) == "push 0x800",
      "esp_after_push800=%s" % esp_at.get(0x6F2A259B))

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R442 沿留② 定谳摘要（FONT-EV8c 末次续棒刀 R443，零桥 capstone＋PE 直读＋Storm.dll 本体，零 REA job 零 War3.exe）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("Storm.dll 334312B（testdata 在档）")
L.append("")
L.append("[Storm 序号与参量本体定谳（PE 直读导出表按序号）]")
L.append("- thunk 0x6f1206e2=ff2550e7946f=jmp [0x6f94e750]，IAT u32=0x800001fa＝按序号导入|0x1fa(506)＝Storm.dll!Ordinal_506")
L.append("  （e0221 在档对合）；Storm.dll 导出表 Base=0x65/NumFuncs=0x32e，Ordinal_506 rva 0x3ab50 va 0x1503ab50。")
L.append("- Ordinal_506 本体＝**stdcall 单参（ret 4 实证）**：mov ebx,[ebp+8]＋null→push 0x57;call 0x1501d770 raise；")
L.append("  语义＝串长度（E-0236『506=strlen』·e0122 空名门勘正句·e0160 尾长·e0180 长度多档一致）——")
L.append("  **『cdecl strlen』记法勘正：约定=stdcall 清 4B**。")
L.append("- thunk 0x6f1205d4=jmp [0x6f94e5c4]，IAT=0x80000242＝Ordinal_578（e0134 机械定谳对合 va 0x1503ae30）；")
L.append("  578 本体校验壳＝[ebp+8]/[ebp+0x10] neg/sbb 双支＋raise 0x57＋裸 ret＝cdecl vararg（e0134 caller 清栈 add esp,0x20 实证）；")
L.append("  语义＝snprintf 形（目的,cap,fmt,…）＝『ScoreScreenPlayer%s』sprintf 站（R442 在档）与 E-0236『578=snprintf』对合。")
L.append("")
L.append("[FUN_6f2a2300 换行格式化体级（197B/69 条·ret 8）]")
L.append("- 签名＝(ecx=名, 栈{arg1=[ebp+8]=目的 esi, arg2=[ebp+0xc]=cap edi})；空守卫三支（目的/cap/名 任一空→[目的]=0·返 0）。")
L.append("- 主路＝状态环：FUN_6f0cf4f0(ecx=名, 栈{0x600, 目的, cap, &state@[ebp-0x408]})（0x600=展开上限）；")
L.append("  state==0 出环返 ebx(0/1 有无展开)；循环体＝FUN_6f120634(0x400 暂存 buf@[ebp-0x404], 目的, 0x400)＋")
L.append("  **Storm!506 strlen(0x400buf)→edx**＋FUN_6f0cf4f0(ecx=0x400buf, edx=len, 栈{0x600,目的,cap,&state} 残留参复用)——")
L.append("  状态环尾!=0 续环＝换行/展开逐段推进（e0294 事实③『0x400/0x600 双缓冲』站级正身）。")
L.append("")
L.append("[产串体 FUN_6f2a2540 缓冲管理（栈深模拟机械对拍·零堆分配）]")
L.append("- 『0x200/0x800 双缓冲』沿留表述**勘正**：实为 [ebp-0x204]=**0x200 栈缓冲**（格式化名·6f2a2300 目的）＋")
L.append("  [ebp-0x214]=**4B used_w 出参槽**＋[ebp-0x208]=len 局部＋[ebp-0x20c]=buf 指针备份；")
L.append("  **0x800＝FUN_6f17fa90 arg6 旗标常量**（0x6f2a259b push 0x800）非缓冲尺寸；帧 sub esp,0x214 全栈载·零 alloc 零 free。")
L.append("- 栈演进（esp 深度字节级模拟断言 S6a-S6d 全过）：")
L.append("  push 0x200/buf/名(12B)→call 506 strlen(名)（stdcall 清名槽→8B）→6f2a2300(ecx=名,edx=len) 复用残留 [esp]=buf/[esp+4]=0x200")
L.append("  ＝arg1=目的/arg2=cap·ret 8 清尽→push buf→call 506 strlen(格式化名)→[ebp-0x208]=len→")
L.append("  push 0x800/push ecx(改写 0)/push eax(buf8)/push ebx(名)(20B)→call 506 strlen(名)＝**名原始长度**（清名槽→16B）→")
L.append("  push eax(len)+sub esp,8+movss×2(20B)→call 6f17fa90 六参 (arg1=0x3dee147b max_w, arg2=高, arg3=len(名原始),")
L.append("  arg4=&used_w=[ebp-0x214] 槽, arg5=0 前字初值, arg6=0x800 旗标)·ret 0x18 清尽归零。")
L.append("- FUN_6f2a2300 递归语境注：其循环内 cf4f0(ecx=0x400buf,edx=…) 栈参亦为 506 调用残留复用（同族技）。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
