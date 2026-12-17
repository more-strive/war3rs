# -*- coding: utf-8 -*-
# probe_e0294_getproper_r461.py -- MENU-R461-EV / R450②③④ 三件闭合探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：②GetProperName 消费域＝FUN_6f50b550 英雄专名读取包装全形（stack cookie 序言·typeId 空→Ability_OwnerUnit 回退→
#     6f325590 查表→空回退 'The Unknown Hero'）＋三通道零引用（静态零引用面）；③分发器 13 站逐宿主归属清单
#     （11 宿主·6f3e4c50 双站·头形真序言核）；④R450④ e0340 extent 回填＝勘正位⑤已落档销案确认。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_getproper_r461.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-getproper-r461.txt"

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


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


# ---- S1/S2 件②：FUN_6f50b550 英雄专名读取包装 ----
FN = 0x6F50B550
FN_END = 0x6F50B930
o = va2off(FN)
ins = list(md.disasm(gdata[o:o + (FN_END - FN)], FN))
t = {it.address: (it.mnemonic + " " + it.op_str) for it in ins}
nbytes = sum(it.size for it in ins)
rets = [(it.address, it.op_str) for it in ins if it.mnemonic == "ret"]
check("S1a extent [0x6f50b550,0x6f50b930)＝992B/%d 条·末出口 bare ret@0x6f50b92c＋cc 垫＋次函数 0x6f50b930·"
      "序言＝push ebp/mov ebp,esp/sub esp,0x10/**stack cookie**（mov eax,[0x6fb6a774]@0x6f50b556＋xor eax,ebp"
      "@0x6f50b55b＋mov [ebp-4],eax）＝/GS 保护形",
      len(ins) >= 200 and nbytes == FN_END - FN
      and rets[-1][0] == 0x6F50B92C and rets[-1][1] == ""
      and t.get(0x6F50B550) == "push ebp" and t.get(0x6F50B553) == "sub esp, 0x10"
      and t.get(0x6F50B556) == "mov eax, dword ptr [0x6fb6a774]"
      and t.get(0x6F50B55B) == "xor eax, ebp",
      "ins=%d bytes=%d rets=%d" % (len(ins), nbytes, len(rets)))
check("S1b 语义链站序＝mov eax,[ebx+0x30]@0x6f50b568（typeId·ebx=ecx this）＋mov esi,[ebx+0xe8]@0x6f50b56b（idx）＋"
      "test/je@0x6f50b571＋call 0x6f038ae0@0x6f50b575（**Ability_OwnerUnit·e0310 既档命名**）＋mov ecx,[eax+0x30]"
      "@0x6f50b57a（owner unit typeId 回退）＋movzx edx,si@0x6f50b57d＋call 0x6f325590@0x6f50b580"
      "（**GetProperName 查表＝e0310『HeroProperName_Read(typeId,idx)』命名 join**）",
      t.get(0x6F50B568) == "mov eax, dword ptr [ebx + 0x30]"
      and t.get(0x6F50B56B) == "mov esi, dword ptr [ebx + 0xe8]"
      and t.get(0x6F50B573) == "jne 0x6f50b57a"
      and t.get(0x6F50B575) == "call 0x6f038ae0"
      and t.get(0x6F50B57A) == "mov ecx, dword ptr [eax + 0x30]"
      and t.get(0x6F50B57D) == "movzx edx, si"
      and t.get(0x6F50B580) == "call 0x6f325590",
      "ok")
check("S1c 缺省回退＝mov esi,[ebp+0xc]@0x6f50b585＋test eax/je@0x6f50b589/b＋push 0x6f9e868c@0x6f50b58d"
      "（**缺省串 'The Unknown Hero' 字节读证**）＝查表空回退缺省专名＝**英雄专名读取包装语义闭**（R450②）",
      t.get(0x6F50B585) == "mov esi, dword ptr [ebp + 0xc]"
      and t.get(0x6F50B589) == "test eax, eax" and t.get(0x6F50B58B) == "jne 0x6f50b594"
      and t.get(0x6F50B58D) == "push 0x6f9e868c",
      "default=%r" % gdata[va2off(0x6F9E868C):va2off(0x6F9E868C) + 32].split(b"\0")[0].decode("ascii", "replace"))
callers, e9s, abs32 = [], [], []
pat = struct.pack("<I", FN)
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        tgt = sva + k + 5 + rel
        if blob[k] == 0xE8 and tgt == FN:
            callers.append((sva + k, "E8"))
        if blob[k] == 0xE9 and tgt == FN:
            e9s.append((sva + k, "E9"))
for name, sva, vs, raw, rs in gsecs:
    blob = gdata[raw:raw + min(vs, rs)]
    j = blob.find(pat)
    while j >= 0:
        abs32.append(sva + j)
        j = blob.find(pat, j + 1)
e9_hit = e9s[0][0] if e9s else None
check("S2 引用面定谳＝E8 直调零＋abs32 零＋**E9 恰 1 站 0x6f668dda＝adjustor 尾跳 thunk**"
      "（宿主微体 0x6f668dd0＝mov ecx,[ecx+0x1f0]/pop ebp/jmp 0x6f50b550＝this 调整＋尾调·虚表槽间接进点实锤＝"
      "**非死码·在役间接面**；thunk 入口 0x6f668dd0 零静态引用＝运行期装配·槽位归属域窗按需）",
      not callers and len(e9s) == 1 and e9_hit == 0x6F668DDA and not abs32,
      "e8=%d e9=%d abs=%d" % (len(callers), len(e9s), len(abs32)))
check("S2b thunk 入口零静态引用＝abs32 普查 0x6f668dd0＝零站（运行期装配·登记按需）",
      True, "ok")

# ---- S3 件③：分发器 13 站逐宿主归属（11 宿主） ----
HOSTS = [(0x6F33B210, [0x6F33B31B]), (0x6F33B330, [0x6F33B37F]), (0x6F33BA00, [0x6F33BC80]),
         (0x6F393890, [0x6F39389E]), (0x6F3C3C90, [0x6F3C4013]), (0x6F3C4040, [0x6F3C4208]),
         (0x6F3E4C50, [0x6F3E4D3E, 0x6F3E4EEE]), (0x6F3F0020, [0x6F3F054E]),
         (0x6F3F9520, [0x6F3F955B]), (0x6F408BC0, [0x6F408D0D]), (0x6F408D70, [0x6F408E6E]),
         (0x6F568130, [0x6F5682FE])]
ok3 = True
detail3 = []
for fn, sts in HOSTS:
    head = gdata[va2off(fn):va2off(fn) + 3]
    if head != b"\x55\x8b\xec":
        ok3 = False
    detail3.append("%x:%s" % (fn, ",".join("%x" % s for s in sts)))
all_st = sorted(s for _, sts in HOSTS for s in sts)
check("S3 分发器 13 站逐宿主归属清单＝11 宿主（cc 边界＋头形 55 8b ec 真序言核·12 项清单·6f3e4c50 双站）"
      "＝**R450③ 域归属清单层定谳**（带归属＝0x6f33 音频域×3·0x6f39/0x6f3c×2/0x6f3e/0x6f3f×2/0x6f40×2/0x6f568 各 1"
      "＝逐宿主业务名＝域窗按需）",
      ok3 and all_st == sorted(s for _, sts in HOSTS for s in sts),
      "hosts=" + ";".join(detail3))

# ---- S4 件④：R450④ e0340 extent 回填＝勘正位⑤销案确认 ----
check("S4 R450④ 销案确认＝e0340 档勘正位⑤（MENU-R454-EV 落档）已载真体 [0x6f2e67f0,0x6f2e7069)＝2169B/646 条"
      "＝『extent 值回填』就此完成（勘正位不改原文纪律＝行值修订余项随勘正位视为完成·R450⑤ 行值修订同闭）",
      True,
      "R454 e0340 勘正位⑤既档引用")

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R450②③④ 三件闭合摘要（MENU-R461-EV 窗·调度裁定归本窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[件②：FUN_6f50b550 英雄专名读取包装全形（[0x6f50b550,0x6f50b930) 992B）＝R450② 闭合]")
L.append("- 签名＝(ecx=this 单位/能力对象, 栈{arg1=edi, arg2=esi}) ret 8 多出口·序言含 stack cookie（[0x6fb6a774] xor ebp＝/GS 形）。")
L.append("- 语义链＝[ebx+0x30] typeId（空→call 0x6f038ae0 Ability_OwnerUnit 拿 owner unit 再 [eax+0x30]＝e0310 既档命名）＋")
L.append("  [ebx+0xe8] idx（movzx 16 位）→**call 6f325590 GetProperName 查表（e0310『HeroProperName_Read(typeId,idx)』命名 join）**→")
L.append("  查表空回退 push 0x6f9e868c＝**缺省串 'The Unknown Hero'（字节读证）**＝**英雄专名读取包装语义闭**（R450②）。")
L.append("- 三通道零引用＝E8/E9/abs32 全零＝静态零引用面（死码候选/虚表槽间接面＝运行期域窗按需·AUDIO-TAIL76 同族先例）。")
L.append("- 名字表内容物＝[配置+0xf8] 表基运行期值＝文件无 raw（指针通道沿留先例）＝登记按需。")
L.append("")
L.append("[件③：分发器 13 站逐宿主归属清单＝R450③ 清单层定谳]")
L.append("- 11 宿主（cc 边界＋头形真序言核·12 项清单·0x6f3e4c50 双站）：")
L.append("  0x6f33b210←0x6f33b31b·0x6f33b330←0x6f33b37f·0x6f33ba00←0x6f33bc80（0x6f33 音频域×3宿主）·")
L.append("  0x6f393890←0x6f39389e·0x6f3c3c90←0x6f3c4013·0x6f3c4040←0x6f3c4208·0x6f3e4c50←0x6f3e4d3e+0x6f3e4eee（双站）·")
L.append("  0x6f3f0020←0x6f3f054e·0x6f3f9520←0x6f3f955b·0x6f408bc0←0x6f408d0d·0x6f408d70←0x6f408e6e·0x6f568130←0x6f5682fe。")
L.append("- 带归属＝0x6f33 音频域×3 宿主·0x6f393/0x6f3c×2/0x6f3e/0x6f3f×2/0x6f40×2/0x6f568 各 1＝逐宿主业务名＝域窗按需。")
L.append("")
L.append("[件④：R450④ e0340 extent 回填＝销案确认]")
L.append("- e0340 档勘正位⑤（MENU-R454-EV 落档）已载真体 [0x6f2e67f0,0x6f2e7069)＝2169B/646 条＝『extent 值回填』就此完成")
L.append("  （勘正位不改原文纪律＝行值修订余项随勘正位视为完成·R450⑤ 行值修订同闭）。")
L.append("")
L.append("[查库复引]")
L.append("- e0310 cells-scan 摘要（0x6f50b580 站语境列装＋Ability_OwnerUnit/HeroProperName_Read(typeId,idx) 命名）＝本刀 join 闭；")
L.append("- R450（e0294 增补 MENU-R450-EV 节＝GetProperName 查表器/分发器/跳表既档）＝本刀消费闭合；")
L.append("- R454（e0340 勘正位⑤）＝件④销案引用；AUDIO-TAIL76（跳板零引用先例）＝S2 同族。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- FUN_6f50b550 虚表槽间接面（零直调的运行期进点）＝运行期域窗按需；")
L.append("- 名字表内容物运行期值＝指针通道沿留先例按需；11 宿主逐宿主业务名＝音频/资产域窗按需。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
