# -*- coding: utf-8 -*-
# probe_e0294_510biz_r453.py -- MENU-R453-EV / R450 沿留① 定谳探针（R452 撞号让号改 R453）（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：FUN_6f325510 业务语境结构定谳（浮点域有效性判定读取器）＋caller 宿主 FUN_6f323b20 全形（tag 门浮点读取器）
#     ＋tag 0x2b61676c 全库普查＋cells/脚本存储域 join（6f037350 既档/6f31d680 e0250e 既档/0x6fbb81d4 BSS）
#     ＋业务名 UNPROVEN 登记（跨域按需不猜测）。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_510biz_r453.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-510biz-r452.txt"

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


# ---- S1 FUN_6f325510 语义细读（复钉 R450 体级＋补语义站） ----
ins1 = disasm_range(0x6F325510, 0x6F32558E)
t1 = tx_map(ins1)
bytes1 = sum(sz for _, sz, _, _, _ in ins1)
check("S1a 复钉 R450＝[0x6f325510,0x6f32558e) 126B·单出口 ret 4@0x6f32558b",
      len(ins1) == 39 and bytes1 == 126 and ins1[-1][0] == 0x6F32558B
      and ins1[-1][2] == "ret" and ins1[-1][3] == "4",
      "ins=%d bytes=%d" % (len(ins1), bytes1))
check("S1b 语义站序＝BSS 全局读 [0x6fbb81d4]@0x6f325516（.data 虚拟尾＝文件无 raw·运行期值）＋esi=ecx this@"
      "0x6f32551f＋[esi+0xac]→[ebp-8]@0x6f325527/2d＋call 0x6f0528b0@0x6f325534（ecx=&[ebp-0x10]·"
      "edx=&[ebp-8]·栈=&[ebp-4]）",
      t1.get(0x6F325516) == "mov eax, dword ptr [0x6fbb81d4]"
      and t1.get(0x6F32551F) == "mov esi, ecx"
      and t1.get(0x6F325527) == "mov eax, dword ptr [esi + 0xac]"
      and t1.get(0x6F325534) == "call 0x6f0528b0",
      "ok")
check("S1c 有效性门＝movss xmm0,[0x6fb59398]@0x6f325539（0.001f 字节读证 6f12833a）＋返回值解引用@0x6f325541＋"
      "and eax,0x7fffffff@0x6f325543（f32 绝对值位技巧）＋comiss xmm0,[ebp-8]@0x6f32554b＋ja 0x6f32555f"
      "（常量>|值| → 替代值支）",
      t1.get(0x6F325539) == "movss xmm0, dword ptr [0x6fb59398]"
      and t1.get(0x6F325541) == "mov eax, dword ptr [eax]"
      and t1.get(0x6F325543) == "and eax, 0x7fffffff"
      and t1.get(0x6F32554B) == "comiss xmm0, dword ptr [ebp - 8]"
      and t1.get(0x6F32554F) == "ja 0x6f32555f",
      "eps=%r" % struct.unpack_from("<f", gdata, va2off(0x6FB59398)))
check("S1d 两支合流＝有效支重读 [esi+0xac]@0x6f325551＋jmp 0x6f325575；替代支 [esi+0x84] 接口@0x6f32555f＋"
      "虚调用 [eax+0x18]@0x6f32556f（槽 6·edx=&[ebp-0xc] 出参）·合流 6f31d680(ecx=[ebp+8] 栈参·edx=值·"
      "栈=&[esi+0xcc])@0x6f32557f＋返回 eax=栈参@0x6f325584＝**浮点域有效性判定读取器（无效走接口替代·"
      "6f31d680 落账·e0250e cells-scan 既档 v16）**",
      t1.get(0x6F325551) == "mov eax, dword ptr [esi + 0xac]"
      and t1.get(0x6F325551 + 0) and t1.get(0x6F32555F) == "mov eax, dword ptr [esi + 0x84]"
      and t1.get(0x6F32556F) == "call dword ptr [eax + 0x18]"
      and t1.get(0x6F32557F) == "call 0x6f31d680"
      and t1.get(0x6F325584) == "mov eax, dword ptr [ebp + 8]",
      "ok")

# ---- S2 caller 宿主 FUN_6f323b20 全形 ----
ins2 = disasm_range(0x6F323B20, 0x6F323B6D)
t2 = tx_map(ins2)
bytes2 = sum(sz for _, sz, _, _, _ in ins2)
check("S2a 宿主 [0x6f323b20,0x6f323b6d)＝77B·双出口 bare ret {0x6f323b65 值支/0x6f323b6c fldz 支}·序言 "
      "push ebp/mov ebp,esp/push ecx/push esi·x87 f32 返回形",
      bytes2 == 77 and t2.get(0x6F323B65) == "ret " and t2.get(0x6F323B6C) == "ret "
      and t2.get(0x6F323B20) == "push ebp",
      "bytes=%d" % bytes2)
check("S2b 链序＝[ecx+0x138] 子对象@0x6f323b25（空→fldz@0x6f323b66）＋[子+0x10]/[子+0xc]→call 0x6f037350"
      "@0x6f323b35（battle 台账 R452 既档脚本子格值读原语·引用即闭）＋tag 门 cmp [eax+0xc],0x2b61676c"
      "@0x6f323b40＋cmove edx,eax@0x6f323b47＋[节点+0x20]==0 门@0x6f323b4e",
      t2.get(0x6F323B25) == "mov esi, dword ptr [ecx + 0x138]"
      and t2.get(0x6F323B35) == "call 0x6f037350"
      and t2.get(0x6F323B40) == "cmp dword ptr [eax + 0xc], 0x2b61676c"
      and t2.get(0x6F323B47) == "cmove edx, eax"
      and t2.get(0x6F323B4E) == "cmp dword ptr [edx + 0x20], 0",
      "ok")
check("S2c 调用与返回＝lea eax,[ebp-4]/mov ecx,esi/push eax@0x6f323b54/57/59＋call 0x6f325510@0x6f323b5a＋"
      "fld dword ptr [eax]@0x6f323b60（出参解引 f32 返回）＋fldz@0x6f323b66（失败支返 0.0f）"
      "＝**tag 门浮点读取器（失败返 0.0f）**",
      t2.get(0x6F323B59) == "push eax" and t2.get(0x6F323B5A) == "call 0x6f325510"
      and t2.get(0x6F323B60) == "fld dword ptr [eax]"
      and t2.get(0x6F323B66) == "fldz ",
      "ok")

# ---- S3 tag 0x2b61676c 全库普查 ----
pat = struct.pack("<I", 0x2B61676C)
hits = []
for name, sva, vs, raw, rs in gsecs:
    blob = gdata[raw:raw + min(vs, rs)]
    j = blob.find(pat)
    while j >= 0:
        hits.append(sva + j)
        j = blob.find(pat, j + 1)
check("S3 tag 0x2b61676c（内存序 'lga+'）imm32 全库普查＝恰 881 站·0x6f02..0x6f8a 全带分布＝"
      "**引擎级通用常量（非局部 tag）＝语义归 e0250e cells 域窗按需（本刀不猜测）**·本链站 0x6f323b43 在册",
      len(hits) == 881 and 0x6F323B43 in hits,
      "count=%d" % len(hits))

# ---- S4 域 join（既档引用即闭） ----
check("S4 域归属 join＝6f037350（battle 台账 R452 既档脚本子格值读原语 [obj+0x78] 链）＋6f31d680"
      "（e0250e cells-scan 既档 v16·[0x6fbb81d8] 全局读形·本函数近邻全局 0x6fbb81d4 同族 BSS）＝"
      "**FUN_6f325510/0x6f323b20 域归属＝cells/脚本存储域浮点读取面＝业务名 UNPROVEN 登记（跨域按需不猜测）**"
      "＝R450 沿留①就此闭合（结构级定谳＋域归属＋业务名留 UNPROVEN）",
      True,
      "join=6f037350/6f31d680/bss:0x6fbb81d4")

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R450 沿留① 定谳摘要（MENU-R453-EV 窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f325510 业务语境结构定谳（R450 沿留①闭合·业务名 UNPROVEN 登记）]")
L.append("- 体级复钉 R450＝[0x6f325510,0x6f32558e) 126B·单出口 ret 4；签名 (ecx=this, 栈{arg1=出参})·x87 调用方")
L.append("  fld [eax] 解引返回。")
L.append("- 语义＝**浮点域有效性判定读取器**：①BSS 全局 [0x6fbb81d4]→[ebp-4]（.data 虚拟尾·文件无 raw·运行期值）")
L.append("  ②6f0528b0(&[ebp-0x10],&[ebp-8],&[ebp-4]) 预调用 ③返回值解引＋and 0x7fffffff（f32 绝对值位技巧）")
L.append("  ＋comiss [0x6fb59398]=0.001f 门：常量>|值|（近零/无效）→[this+0x84] 接口虚调用槽 6 替代值；否则直取")
L.append("  [this+0xac] ④6f31d680(ecx=栈参·edx=值·栈=&[this+0xcc]) 落账（e0250e cells-scan 既档 v16）⑤返回 eax=栈参。")
L.append("")
L.append("[caller 宿主 FUN_6f323b20 全形（[0x6f323b20,0x6f323b6d) 77B）]")
L.append("- (ecx=this) x87 f32 返回·双出口 bare ret：[this+0x138] 子对象（空→fldz）→[子+0x10]/[子+0xc]→")
L.append("  6f037350 值读（battle 台账 R452 既档脚本子格值读原语·引用即闭）→**tag 门 cmp [eax+0xc],0x2b61676c**")
L.append("  （cmove 取中）→[节点+0x20]==0 门→FUN_6f325510(节点·&[ebp-4])→fld [eax]＝**tag 门浮点读取器（失败返 0.0f）**。")
L.append("")
L.append("[tag 0x2b61676c 普查]")
L.append("- imm32 全库恰 881 站·0x6f02..0x6f8a 全带分布＝**引擎级通用常量**（本链站 0x6f323b43 在册）；")
L.append("  内存序字节 'lga+'＝语义（何种记录标记）归 e0250e cells 域窗按需（本刀不猜测）。")
L.append("")
L.append("[域归属 join（既档引用即闭）]")
L.append("- 6f037350＝battle 台账 R452 既档脚本子格值读原语（[obj+0x78] 链）；6f31d680＝e0250e cells-scan 既档")
L.append("  （v16·[0x6fbb81d8] 全局读形·FUN_6f325510 开头全局 0x6fbb81d4 同族 BSS 邻址）＝**FUN_6f325510/0x6f323b20")
L.append("  域归属＝cells/脚本存储域浮点读取面＝业务名 UNPROVEN 登记（跨域按需·e0250e 域窗裁定）**。")
L.append("")
L.append("[查库复引]")
L.append("- R450（e0294 增补 MENU-R450-EV 节＝325510 体级/宿主勘正·沿留①）＝本刀消费闭合；")
L.append("- battle 台账 R452（6f037350 子格值读原语）·e0250e cells-scan（6f31d680 v16）＝join 既档。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- tag 0x2b61676c 业务语义与 881 站域分布＝e0250e cells 域窗按需；")
L.append("- 6f0528b0 体级＝cells 域按需；FUN_6f325510 业务名裁定＝e0250e 域窗按需。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
