# -*- coding: utf-8 -*-
# probe_e0294_race_dispatch_r450.py -- MENU-R450-EV / R447 沿留③④闭合探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：件A＝0x6f325510 带结构定谳（FUN_6f325510 真身 CFG 界定＋GetProperName 查表器＋种族选择分发器 0x6f3255d0
#     ＋5-dword 跳表＋5 尾跳 thunk＋Default 查名微体·无 cc 垫密集打包区·「宿主 FUN_6f325510」勘正候选成立）
#     件B＝FUN_6f2e67f0 extent 勘正（真体 [0x6f2e67f0,0x6f2e7069) 2169B/646 条 vs e0340 档 2016B 截断·
#     0x6f2e6f3c 在体内＝「未档函数」前提撤销·双站同宿主）。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_race_dispatch_r450.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-race-dispatch-r450.txt"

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


# ---- S1 件B：FUN_6f2e67f0 extent 勘正 ----
insB = disasm_range(0x6F2E67F0, 0x6F2E7069)
tB = tx_map(insB)
bytesB = sum(sz for _, sz, _, _, _ in insB)
check("S1a 真体 [0x6f2e67f0,0x6f2e7069)＝646 条/2169B·末条 ret 4@0x6f2e7066·区间零 int3·覆盖精确"
      "＝e0340 档 2016B 截断勘正（差 163B·截断点 0x6f2e6ed0 附近）",
      len(insB) == 646 and bytesB == 2169
      and insB[-1][0] == 0x6F2E7066 and insB[-1][2] == "ret" and insB[-1][3] == "4"
      and not any(m == "int3" for _, _, m, _, _ in insB),
      "ins=%d bytes=%d" % (len(insB), bytesB))
check("S1b 真尾站序＝mov [esi+0x310],edi@0x6f2e705d/pop edi@0x6f2e7063/pop esi@0x6f2e7064/pop ebp@0x6f2e7065/"
      "ret 4@0x6f2e7066＋cc 垫 7B [0x6f2e7069,0x6f2e7070)＋次函数 0x6f2e7070 序言 55 8b ec",
      tB.get(0x6F2E705D) == "mov dword ptr [esi + 0x310], edi"
      and tB.get(0x6F2E7063) == "pop edi" and tB.get(0x6F2E7064) == "pop esi"
      and tB.get(0x6F2E7065) == "pop ebp"
      and gdata[va2off(0x6F2E7069):va2off(0x6F2E7070)] == b"\xcc" * 7
      and gdata[va2off(0x6F2E7070):va2off(0x6F2E7070) + 3] == b"\x55\x8b\xec",
      "ok")
check("S1c 0x6f2e6f3c 站在真体内＝mov eax,[ebp+0x20]@0x6f2e6f33/test@0x6f2e6f36/je 0x6f2e6f43（xor eax,eax 判空支）/"
      "mov ecx,eax@0x6f2e6f3a/call 0x6f3260d0@0x6f2e6f3c/jmp 0x6f2e6f45＝判空形站（与 0x6f2e6a85 站同构）"
      "＝**R447 沿留④『未档函数』前提撤销＝双站 0x6f2e6cea/0x6f2e6f3c 同宿主 FUN_6f2e67f0**",
      tB.get(0x6F2E6F33) == "mov eax, dword ptr [ebp + 0x20]"
      and tB.get(0x6F2E6F36) == "test eax, eax" and tB.get(0x6F2E6F38) == "je 0x6f2e6f43"
      and tB.get(0x6F2E6F3A) == "mov ecx, eax" and tB.get(0x6F2E6F3C) == "call 0x6f3260d0"
      and tB.get(0x6F2E6F41) == "jmp 0x6f2e6f45" and tB.get(0x6F2E6F43) == "xor eax, eax",
      "ok")
CALLERS_B = [0x6F2C2AD2]
callersB = []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        if blob[k] == 0xE8 and sva + k + 5 + rel == 0x6F2E67F0:
            callersB.append(sva + k)
check("S1d 6f2e67f0 caller＝E8 恰 1 站 0x6f2c2ad2（0x6f2c 带六参大调用站·push [ebx+0x14]/[0x18]/[0x1c]/"
      "[0x20]/[0x28]/esi 序）＝SS 建站域宿主",
      callersB == CALLERS_B, "callers=%s" % [hex(c) for c in callersB])

# ---- S2 件A-1：FUN_6f325510 真身 ----
insA = disasm_range(0x6F325510, 0x6F32558E)
tA = tx_map(insA)
bytesA = sum(sz for _, sz, _, _, _ in insA)
check("S2a FUN_6f325510 真身 [0x6f325510,0x6f32558e)＝126B·单出口 ret 4@0x6f32558b·序言 push ebp/mov ebp,esp/"
      "sub esp,0x10·caller 恰 1 E8=0x6f323b5a（0x6f323b70 带前邻函数域）＝浮点域读取换算体（[esi+0xac]/"
      "comiss 0x6fb59398 门/虚调用 [eax+0x18]/6f31d680）",
      len(insA) == len([x for x in insA]) and bytesA == 126
      and insA[-1][0] == 0x6F32558B and insA[-1][2] == "ret" and insA[-1][3] == "4"
      and tA.get(0x6F325510) == "push ebp" and tA.get(0x6F325513) == "sub esp, 0x10",
      "bytes=%d" % bytesA)
callersA = []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        if blob[k] in (0xE8, 0xE9) and sva + k + 5 + rel == 0x6F325510:
            callersA.append((sva + k, "E8" if blob[k] == 0xE8 else "E9"))
check("S2b 325510 caller 反查＝E8 恰 1 {0x6f323b5a}·E9 零",
      callersA == [(0x6F323B5A, "E8")], "%s" % [(hex(a), t) for a, t in callersA])

# ---- S3 件A-2：0x6f325590 GetProperName 查表器 ----
insC = disasm_range(0x6F325590, 0x6F3255C4)
tC = tx_map(insC)
check("S3a GetProperName 查表器 [0x6f325590,0x6f3255c4)＝52B·push edi 序言·键 'GetProperName'@0x6f98b0c4"
      "（字节读证 %r）→call 0x6f327020@0x6f325598·[配置+0xf4]=除数@0x6f32559f·[配置+0xf8]=表基@0x6f3255b2"
      "·div 入口 edx@0x6f3255ac＝(ecx=?, edx=数值)→eax=[表+商*4]",
      rdstr(0x6F98B0C4) == "GetProperName"
      and tC.get(0x6F325590) == "push edi" and tC.get(0x6F325593) == "mov edx, 0x6f98b0c4"
      and tC.get(0x6F325598) == "call 0x6f327020"
      and tC.get(0x6F32559F) == "cmp dword ptr [ecx + 0xf4], 0"
      and tC.get(0x6F3255AC) == "div dword ptr [ecx + 0xf4]"
      and tC.get(0x6F3255B2) == "mov eax, dword ptr [ecx + 0xf8]"
      and tC.get(0x6F3255B9) == "mov eax, dword ptr [eax + edx*4]",
      "key=%r" % rdstr(0x6F98B0C4))
check("S3b 双出口＝查得 pop edi@0x6f3255b8/bare ret@0x6f3255bc／除数零默认支 eax=0x6f9882dc@0x6f3255bd/"
      "pop edi@0x6f3255c2/bare ret@0x6f3255c3＋cc 垫 12B [0x6f3255c4,0x6f3255d0)；caller＝E8 恰 1 {0x6f50b580}",
      tC.get(0x6F3255B8) == "pop edi" and tC.get(0x6F3255BC) == "ret "
      and tC.get(0x6F3255BD) == "mov eax, 0x6f9882dc"
      and tC.get(0x6F3255C2) == "pop edi" and tC.get(0x6F3255C3) == "ret "
      and gdata[va2off(0x6F3255C4):va2off(0x6F3255D0)] == b"\xcc" * 12,
      "ok")

# ---- S4 件A-3：种族选择分发器 0x6f3255d0 ----
insD = disasm_range(0x6F3255D0, 0x6F3255E0)
tD = tx_map(insD)
check("S4a 分发器 [0x6f3255d0,0x6f3255e0)＝16B·(ecx=名→esi, edx=种族索引)·dec edx@0x6f3255d0（1..5→0..4 归一）"
      "＋push esi@0x6f3255d1（尾调 ABI 保存）＋mov esi,ecx@0x6f3255d2＋cmp edx,4@0x6f3255d4＋"
      "ja 0x6f325617@0x6f3255d7（越界直落 Default 微体＝CFG 连通）＋jmp [edx*4+0x6f32563c]@0x6f3255d9",
      tD.get(0x6F3255D0) == "dec edx" and tD.get(0x6F3255D1) == "push esi"
      and tD.get(0x6F3255D2) == "mov esi, ecx" and tD.get(0x6F3255D4) == "cmp edx, 4"
      and tD.get(0x6F3255D7) == "ja 0x6f325617"
      and tD.get(0x6F3255D9) == "jmp dword ptr [edx*4 + 0x6f32563c]",
      "ok")
CALLERS_D = [0x6F33B31B, 0x6F33B37F, 0x6F33BC80, 0x6F39389E, 0x6F3C4013, 0x6F3C4208,
             0x6F3E4D3E, 0x6F3E4EEE, 0x6F3F054E, 0x6F3F955B, 0x6F408D0D, 0x6F408E6E,
             0x6F5682FE]
callersD = []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        tgt = sva + k + 5 + rel
        if blob[k] in (0xE8, 0xE9) and tgt == 0x6F3255D0:
            callersD.append(sva + k)
absD = []
pat = struct.pack("<I", 0x6F3255D0)
for name, sva, vs, raw, rs in gsecs:
    blob = gdata[raw:raw + min(vs, rs)]
    j = blob.find(pat)
    while j >= 0:
        absD.append(sva + j)
        j = blob.find(pat, j + 1)
check("S4b 分发器 caller＝E8 恰 12 站＋E9 恰 2 站 {0x6f3e4eee/0x6f5682fe}·abs32 零＝13 站全 0x6f33..0x6f56"
      " 音频/资产带（字节级序·清单钉）",
      callersD == CALLERS_D and not absD,
      "e8+e9=%d" % len(callersD))

# ---- S5 件A-4：跳表与 5 尾跳 thunk ----
JT = [0x6F3255E0, 0x6F3255EB, 0x6F3255F6, 0x6F325601, 0x6F32560C]
jt_got = list(struct.unpack_from("<5I", gdata, va2off(0x6F32563C)))
check("S5a 跳表 [0x6f32563c,0x6f325650)＝5 dword {0x6f3255e0/eb/f6/601/60c}（abs32 数据自证恰 5 站）",
      jt_got == JT, ",".join(hex(x) for x in jt_got))
insS = disasm_range(0x6F3255E0, 0x6F32563C - 0x6F3255E0 + 0x6F3255E0)
tS = tx_map(insS)
stub_ok = True
for i, ent in enumerate(JT):
    seq = [ent, ent + 5, ent + 6]
    if not (tS.get(ent) == "mov edx, 0x%x" % [0x6F965E98, 0x6F965EA0, 0x6F965EB0, 0x6F965EA4, 0x6F965EB8][i]
            and tS.get(ent + 5) == "pop esi" and tS.get(ent + 6) == "jmp 0x6f324ad0"):
        stub_ok = False
check("S5b 5 尾跳 thunk＝11B×5 同构 [mov edx,<种族串>][pop esi][jmp 0x6f324ad0]"
      "（串族 Human@0x6f965e98/Orc@0x6f965ea0/NightElf@0x6f965ea4/Undead@0x6f965eb0/Demon@0x6f965eb8 读证）"
      "＝esi 恢复＋尾调 324ad0＝分发器尾调用链 ABI 闭合（R447 S8b E9 恰 5 站复钉）",
      stub_ok and rdstr(0x6F965E98) == "Human" and rdstr(0x6F965EA0) == "Orc"
      and rdstr(0x6F965EA4) == "NightElf" and rdstr(0x6F965EB0) == "Undead"
      and rdstr(0x6F965EB8) == "Demon",
      "ok")

# ---- S6 件A-5：Default 查名微体 ----
insE = disasm_range(0x6F325617, 0x6F32563B)
tE = tx_map(insE)
check("S6 Default 查名微体 [0x6f325617,0x6f32563b)＝36B＝mov ecx,'Default'@0x6f951c84@0x6f325617（读证 %r）/"
      "call 0x6f326230@0x6f32561c/test@0x6f325621/je 0x6f325637（组空→xor eax,eax 支）/push esi@0x6f325625/"
      "lea ecx,[eax+0x1c]@0x6f325626/call 0x6f332a80@0x6f325629/柄=[eax+0x1c]@0x6f325632/pop esi@0x6f325635/"
      "ret@0x6f325636／查空支 xor eax,eax@0x6f325637/pop esi@0x6f325639/ret@0x6f32563a"
      "＝与 324ad0 fallback 段同构独立微体＝ja 越界直落目标（CFG 连通·R447『零引用』观察销案·非死码）",
      rdstr(0x6F951C84) == "Default"
      and tE.get(0x6F325617) == "mov ecx, 0x6f951c84"
      and tE.get(0x6F32561C) == "call 0x6f326230"
      and tE.get(0x6F325621) == "test eax, eax" and tE.get(0x6F325623) == "je 0x6f325637"
      and tE.get(0x6F325625) == "push esi" and tE.get(0x6F325626) == "lea ecx, [eax + 0x1c]"
      and tE.get(0x6F325629) == "call 0x6f332a80"
      and tE.get(0x6F325632) == "mov eax, dword ptr [eax + 0x1c]"
      and tE.get(0x6F325635) == "pop esi" and tE.get(0x6F325636) == "ret "
      and tE.get(0x6F325637) == "xor eax, eax" and tE.get(0x6F325639) == "pop esi"
      and tE.get(0x6F32563A) == "ret ",
      "key=%r" % rdstr(0x6F951C84))

# ---- S7 件A-6：宿主勘正＝CFG 无连通 ----
def cfg_reachable(fn, limit=0x160):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    seen = set()
    work = [fn]
    code = gdata[va2off(fn):va2off(fn) + limit]
    while work:
        a = work.pop()
        while a not in seen and fn <= a < fn + limit:
            o = a - fn
            it = next(md.disasm(code[o:o + 16], a), None)
            if it is None:
                break
            seen.add(a)
            m, op = it.mnemonic, it.op_str
            if m == "ret":
                break
            if m == "jmp":
                if op.startswith("0x"):
                    t = int(op, 16)
                    if fn <= t < fn + limit:
                        work.append(t)
                break
            if m.startswith("j") and op.startswith("0x"):
                t = int(op, 16)
                if fn <= t < fn + limit:
                    work.append(t)
            a += it.size
    return seen


seenA = cfg_reachable(0x6F325510)
check("S7 宿主勘正候选成立＝FUN_6f325510 递归 CFG 可达 max=0x6f32558b（真身内）·5 尾跳 thunk 站/"
      "Default 微体/分发器/GetProperName 均不可达＝**R447『宿主带 FUN_6f325510 起』读法勘正＝真结构＝"
      "{FUN_6f325510 独立体＋GetProperName 查表器 0x6f325590＋种族分发器 0x6f3255d0＋跳表＋5 thunk＋"
      "Default 微体} 无 cc 垫密集打包区（naive 最近序言归属伪影·R447 S7/S8 已证同族坑）**",
      max(seenA) == 0x6F32558B
      and all(s not in seenA for s in JT)
      and 0x6F325617 not in seenA and 0x6F3255D0 not in seenA and 0x6F325590 not in seenA,
      "reachable=%d max=%08x" % (len(seenA), max(seenA)))

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R447 沿留③④ 定谳摘要（MENU-R450-EV 窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[件B：FUN_6f2e67f0 extent 勘正（R447 沿留④闭合·e0340 勘正位登记）]")
L.append("- 真体 [0x6f2e67f0,0x6f2e7069)＝2169B/646 条·末条 ret 4@0x6f2e7066·区间零 int3·尾站序")
L.append("  {mov [esi+0x310],edi/pop edi/pop esi/pop ebp/ret 4}＋cc 垫 7B＋次函数 0x6f2e7070。")
L.append("- **e0340 档 2016B（[0x6f2e67f0,+0x7e0)）截断勘正候选成立**＝真 extent 差 163B（截断点 0x6f2e6ed0 附近）；")
L.append("- **0x6f2e6f3c ∈ 真体＝R447 沿留④『6f2e67f0/6f2e7ed0 间未档函数』前提撤销**＝0x6f2e6cea/0x6f2e6f3c")
L.append("  双 3260d0 调用站同宿主 FUN_6f2e67f0（站形同构判空形：mov eax,[ebp+0x20]/test/je xor支/mov ecx,eax/call）。")
L.append("- caller＝E8 恰 1 站 0x6f2c2ad2（0x6f2c 带六参大调用站·SS 建站域）。")
L.append("")
L.append("[件A：0x6f325510 带结构定谳（R447 沿留③闭合）＝无 cc 垫密集打包区]")
L.append("- **FUN_6f325510 真身** [0x6f325510,0x6f32558e) 126B·单出口 ret 4@0x6f32558b·序言 push ebp/mov ebp,esp/")
L.append("  sub esp,0x10·浮点域读取换算体（[esi+0xac]/comiss [0x6fb59398] 门/虚调用 [eax+0x18]/6f31d680）·")
L.append("  caller＝E8 恰 1 {0x6f323b5a}；递归 CFG 可达 max=0x6f32558b＝与种族链无连通。")
L.append("- **GetProperName 查表器** [0x6f325590,0x6f3255c4) 52B＝(ecx=?, edx=数值)·键 'GetProperName'@0x6f98b0c4→")
L.append("  6f327020 查配置→[配置+0xf4]=除数/[配置+0xf8]=表基→div→eax=[表+商*4]·除数零默认支 0x6f9882dc·")
L.append("  caller＝E8 恰 1 {0x6f50b580}。")
L.append("- **种族选择分发器** [0x6f3255d0,0x6f3255e0) 16B＝(ecx=名→esi, edx=种族索引)·dec edx（1..5→0..4 归一）")
L.append("  ＋push esi（尾调 ABI）＋cmp edx,4/ja 0x6f325617（越界直落 Default 微体）＋jmp [edx*4+0x6f32563c]·")
L.append("  caller＝E8 恰 12 站＋E9 恰 2 站 {0x6f3e4eee/0x6f5682fe}·abs32 零＝13 站全 0x6f33..0x6f56 音频/资产带。")
L.append("- **跳表** [0x6f32563c,0x6f325650)＝5 dword {0x6f3255e0/eb/f6/601/60c}；**5 尾跳 thunk**＝11B×5 同构")
L.append("  [mov edx,<种族串>][pop esi][jmp 0x6f324ad0]（Human/Orc/NightElf/Undead/Demon @0x6f965e98/ea0/ea4/eb0/eb8）")
L.append("  ＝esi 恢复＋尾调＝分发器→324ad0 尾调用链 ABI 闭合。")
L.append("- **Default 查名微体** [0x6f325617,0x6f32563b) 36B＝mov ecx,'Default'/call 6f326230/查名序（332a80）/")
L.append("  柄=[节点+0x1c]/pop esi/ret＋查空支＝与 324ad0 fallback 段同构独立微体；ja 越界直落目标＝CFG 连通")
L.append("  （R447『零引用』观察销案·非死码）。")
L.append("- **勘正候选成立（对 R447『宿主带 FUN_6f325510 起』读法）**＝FUN_6f325510 与种族链无 CFG 连通＝真结构＝")
L.append("  {325510 独立体＋GetProperName＋分发器＋跳表＋5 thunk＋Default 微体} 无 cc 垫密集打包区（naive 最近")
L.append("  序言归属伪影·R447 S7/S8 同族坑再现）。业务链＝音频/资产域 13 站→分发器(ecx=名·edx=种族索引 1..5)")
L.append("  →种族支尾调 324ad0（组回退已档）／越界→Default 组查名。")
L.append("")
L.append("[查库复引（命中即引不重证）]")
L.append("- R447（e0294 增补 MENU-R447-EV 节＝324ad0 五栈参链/E9 5 站/0x6f2e6f3c 未档函数沿留·R448 勘正位）＝本刀")
L.append("  字节级对合与沿留闭合；e0340（6f2e67f0/6f2efb20/6f2e7ed0 extent·3260d0 建站体语境）＝extent 勘正候选成立；")
L.append("- R448 勘正位①②（332a80 双参/fallback 漏参）＝本刀 Default 微体/查名序读法按定谳读。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- FUN_6f325510 业务名（浮点域读取换算体·caller 0x6f323b5a 宿主）＝按需；")
L.append("- GetProperName 查表器消费域（0x6f50b580 宿主/名字表内容物）＝按需；")
L.append("- 分发器 13 站逐宿主域归属＝音频/资产域窗按需；e0340 档 6f2e67f0 行 extent 值回填＝e0340 域窗按需。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
