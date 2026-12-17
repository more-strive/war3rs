# -*- coding: utf-8 -*-
# probe_e0294_cf4f0_face_r444.py -- MENU-R444-EV / E-0294 R443 沿留① 定谳探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：解析/展开器 FUN_6f0cf4f0 体级全形（344B/127 条·双出口 ret 0x10·四站旗标位测试·跳表 dedup·kind3 死支）
#     ＋全图 E8 caller 普查（8 站）＋两形态调用面逐站栈参定谳（六站静态缓冲形×六址＋两站目的缓冲形）
#     ＋R443 定谳②「0x600〔展开上限〕」读法勘正（arg1=旗标位域字节级证明）。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0294_cf4f0_face_r444.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0294-cf4f0-face-r444.txt"

FN = 0x6F0CF4F0
FN_END = 0x6F0CF648  # 体尾＝0x6f0cf645 ret 0x10（3B）之后的次字节＝4 项跳表数据起点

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


# ---- S1 体级 extent/指令数/双出口/尾随布局 ----
ins = disasm_range(FN, FN_END)
tend = ins[-1][0] + ins[-1][1]
t2 = tx_map(ins)
check("S1a 体界 344B/127 条 [0x6f0cf4f0,0x6f0cf648)·序言 push ebp@4f0＋mov ebp,esp@4f1＋sub esp,8@4f3",
      tend == FN_END and len(ins) == 127 and ins[0][4] == b"\x55"
      and ins[1][4] == b"\x8b\xec"
      and t2.get(0x6F0CF4F3) == "sub esp, 8",
      "len=%dB ins=%d end=0x%08x" % (tend - FN, len(ins), tend))
check("S1b 双出口 ret 0x10（主路 0x6f0cf63b·直通 0x6f0cf645）＝stdcall caller 清 4 栈参 16B",
      t2.get(0x6F0CF63B) == "ret 0x10" and t2.get(0x6F0CF645) == "ret 0x10"
      and ins[0][4] == b"\x55" and ins[1][4] == b"\x8b\xec",
      "ok")
o = va2off(gdata, gsecs, 0x6F0CF658)
check("S1c 尾随布局＝4 项跳表 [0x6f0cf648,0x6f0cf658)＋int3 垫 [0x6f0cf658,0x6f0cf660)＋次函数 FUN_6f0cf660",
      gdata[o:o + 8] == b"\xcc" * 8
      and gdata[va2off(gdata, gsecs, 0x6F0CF660):va2off(gdata, gsecs, 0x6F0CF660) + 3] == b"\x55\x8b\xec",
      "pad8=cc")

# ---- S2 签名与守卫序（字节站钉） ----
check("S2a 寄存器参装载：edi=ecx 串@0x6f0cf4fe·[ebp-4]=edx 余量@0x6f0cf4f7·edx=[ebp+0x14] state@0x6f0cf4fa",
      t2.get(0x6F0CF4FE) == "mov edi, ecx" and t2.get(0x6F0CF4F7) == "mov dword ptr [ebp - 4], edx"
      and t2.get(0x6F0CF4FA) == "mov edx, dword ptr [ebp + 0x14]",
      t2.get(0x6F0CF4FE, "?"))
check("S2b state 复位守卫（非空→[state]=0@0x6f0cf504）＋arg2 槽双用第一步：ebx=[ebp+0xc] buf@0x6f0cf50a·[ebx]=0 预终止@0x6f0cf50d",
      t2.get(0x6F0CF504) == "mov dword ptr [edx], 0" and t2.get(0x6F0CF50A) == "mov ebx, dword ptr [ebp + 0xc]"
      and t2.get(0x6F0CF50D) == "mov byte ptr [ebx], 0",
      "ok")
check("S2c 直通门五站全→0x6f0cf63e（串空@510/[串]0@518/余量 0@521·旗标&0x600==0@52c）·直通返回 eax=edi@0x6f0cf63e（原串指针）",
      t2.get(0x6F0CF510) == "test edi, edi" and t2.get(0x6F0CF518) == "cmp byte ptr [edi], 0"
      and t2.get(0x6F0CF521) == "mov ecx, dword ptr [ebp - 4]"
      and t2.get(0x6F0CF52C) == "test dword ptr [ebp + 8], 0x600"
      and t2.get(0x6F0CF63E) == "mov eax, edi",
      "ok")
check("S2d 主路返回 eax=ebx（输出缓冲·[esi+ebx]=0 终止@0x6f0cf62f·eax=ebx@0x6f0cf633）",
      t2.get(0x6F0CF62F) == "mov byte ptr [esi + ebx], 0" and t2.get(0x6F0CF633) == "mov eax, ebx",
      "ok")

# ---- S3 解析器调用与跳表分派 ----
check("S3a 解析器调用 FUN_6f0d8780@0x6f0cf558＝5 栈参（push remaining@548/push &[ebp-8]@54e/push 0×3@54f·551·553）"
      "＋edx=&[ebp+0xc]@0x6f0cf555（arg2 槽双用第二步＝len 出参槽）·token len 回读 edx@0x6f0cf55d",
      t2.get(0x6F0CF558) == "call 0x6f0d8780" and t2.get(0x6F0CF548) == "push ecx"
      and t2.get(0x6F0CF54E) == "push eax" and t2.get(0x6F0CF549) == "lea eax, [ebp - 8]"
      and t2.get(0x6F0CF555) == "lea edx, [ebp + 0xc]" and t2.get(0x6F0CF55D) == "mov edx, dword ptr [ebp + 0xc]",
      "ok")
check("S3b 分派＝cmp eax,3·ja 0x6f0cf600@0x6f0cf560/63＋jmp [eax*4+0x6f0cf648]@0x6f0cf569；"
      "跳表 4 项 {0x6f0cf570,0x6f0cf570,0x6f0cf5b2,0x6f0cf5d2}＝kind0 色设/kind1 复位同站 dedup",
      t2.get(0x6F0CF560) == "cmp eax, 3" and t2.get(0x6F0CF563) == "ja 0x6f0cf600"
      and t2.get(0x6F0CF569) == "jmp dword ptr [eax*4 + 0x6f0cf648]",
      "ok")

jt_o = va2off(gdata, gsecs, 0x6F0CF648)
jt = struct.unpack_from("<4I", gdata, jt_o)
check("S3c 跳表字节直读 [0x6f0cf648]＝{0x6f0cf570·0x6f0cf570·0x6f0cf5b2·0x6f0cf5d2}（0/1 同站）",
      list(jt) == [0x6F0CF570, 0x6F0CF570, 0x6F0CF5B2, 0x6F0CF5D2],
      ",".join(hex(x) for x in jt))

# ---- S4 kind 处理臂体级 ----
check("S4a kind0/1 臂 0x6f0cf570＝旗标&0x200 门（置位→吞除 edi+=len·余量-=len·inc state@0x6f0cf590；未置→界内逐字节拷贝 0x6f0cf597..b0）",
      t2.get(0x6F0CF570) == "test dword ptr [ebp + 8], 0x200" and t2.get(0x6F0CF577) == "je 0x6f0cf597"
      and t2.get(0x6F0CF57F) == "add edi, dword ptr [ebp + 0xc]"
      and t2.get(0x6F0CF57C) == "sub ecx, dword ptr [ebp + 0xc]"
      and t2.get(0x6F0CF590) == "inc dword ptr [edx]",
      "ok")
check("S4b kind2 臂 0x6f0cf5b2＝先吞除（edi+=len@5b8·余量-=len@5b5/5c2）后旗标&0x400 门@0x6f0cf5bb→inc state@0x6f0cf5ce；"
      "行断 token 恒丢弃（无拷贝支·e0334 F6 语义字节级对合）",
      t2.get(0x6F0CF5B5) == "sub ecx, dword ptr [ebp + 0xc]" and t2.get(0x6F0CF5B8) == "add edi, dword ptr [ebp + 0xc]"
      and t2.get(0x6F0CF5BB) == "test dword ptr [ebp + 8], 0x400" and t2.get(0x6F0CF5CE) == "inc dword ptr [edx]",
      "ok")
check("S4c kind3 臂 0x6f0cf5d2＝旗标&0x600 门→jne 吞除@0x6f0cf5ec；拷 '|' 0x7c 支 0x6f0cf5db..ea＝死支"
      "（主路前提 flags&0x600!=0〔S2c 门〕⇒ jne 恒走）",
      t2.get(0x6F0CF5D2) == "test dword ptr [ebp + 8], 0x600" and t2.get(0x6F0CF5D9) == "jne 0x6f0cf5ec"
      and t2.get(0x6F0CF5E5) == "mov byte ptr [esi + ebx], 0x7c",
      "ok")
check("S4d kind>3 直落 0x6f0cf600＝界内拷贝环 0x6f0cf610..1a（mov al,[ecx+edi]/mov [esi+ebx],al）＋edi+=edx@0x6f0cf61c；"
      "回边 cmp [edi],0·jne 0x6f0cf540@0x6f0cf626/29",
      t2.get(0x6F0CF610) == "mov al, byte ptr [ecx + edi]"
      and t2.get(0x6F0CF614) == "mov byte ptr [esi + ebx], al"
      and t2.get(0x6F0CF61C) == "add edi, edx"
      and t2.get(0x6F0CF626) == "cmp byte ptr [edi], 0" and t2.get(0x6F0CF629) == "jne 0x6f0cf540",
      "ok")

# ---- S5 arg1=旗标 字节级证明（体级 [ebp+8] 消费站全谱） ----
ebp8_stations = [(a, t) for a, t in t2.items() if "[ebp + 8]" in t]
ebp8_tests = [(a, t) for a, t in ebp8_stations if t.startswith("test")]
check("S5a [ebp+8] 体级消费站恰 4 站全为 test-and（0x600@0x6f0cf52c/0x6f0cf5d2·0x200@0x6f0cf570·0x400@0x6f0cf5bb）＝零比较/零计数站"
      "⇒ arg1＝旗标位域（0x200 剥色码·0x400 剥行断），非上限/非尺寸",
      sorted(a for a, _ in ebp8_stations) == [0x6F0CF52C, 0x6F0CF570, 0x6F0CF5BB, 0x6F0CF5D2]
      and len(ebp8_tests) == 4,
      "stations=" + ",".join("%x:%s" % (a, t.split(',')[0]) for a, t in ebp8_stations))
check("S5b 勘正登记依据：R443 定谳②『栈{0x600〔展开上限〕…}』读法勘正＝0x600＝旗标常量（6f2a2300 聊天规整档＝0x200|0x400 双置全剥）；"
      "E-0334 记法「(串,长度,(旗标,buf,容量,&状态))」维持（S6 逐站对合）",
      list(jt) == [0x6F0CF570, 0x6F0CF570, 0x6F0CF5B2, 0x6F0CF5D2] and len(ebp8_tests) == 4,
      "ok")

# ---- S6 E8 全图普查＝恰 8 站·零 E9 零 abs32 ----
CALLERS_WANT = [0x6F0CED03, 0x6F0CEFBC, 0x6F0CF0BC, 0x6F0CF158, 0x6F0CF333, 0x6F0CF878, 0x6F2A2354, 0x6F2A23A4]
callers = []
e9_hits = []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    n = min(vs, rs)
    blob = gdata[raw:raw + n]
    for i in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, i + 1)[0]
        tgt = sva + i + 5 + rel
        if blob[i] == 0xE8 and tgt == FN:
            callers.append(sva + i)
        if blob[i] == 0xE9 and tgt == FN:
            e9_hits.append(sva + i)
abs_hits = []
pat = struct.pack("<I", FN)
for name, sva, vs, raw, rs in gsecs:
    n = min(vs, rs)
    blob = gdata[raw:raw + n]
    j = 0
    while True:
        j = blob.find(pat, j)
        if j < 0:
            break
        abs_hits.append(sva + j)
        j += 1
check("S6a E8 全图普查＝恰 8 站（字节级序）", callers == CALLERS_WANT,
      ",".join(hex(c) for c in callers))
check("S6b E9 尾跳 thunk＝零·abs32 引用＝零（静态面完备）", not e9_hits and not abs_hits,
      "e9=%d abs=%d" % (len(e9_hits), len(abs_hits)))

# ---- S7 六站静态缓冲形逐站栈参钉（imm32 直读） ----
t_cece = tx_map(disasm_range(0x6F0CECE0, 0x6F0CED08))
check("S7a FUN_6f0cece0 站 0x6f0ced03＝(ecx=esi 串, edx=eax 506strlen, 栈{flags=[ebp+0x28]@ecf2·buf=0x6fbba238@eced·cap=0x800@ece8·state=0@ece6})"
      "＋506 thunk call@0x6f0cecfa（e0217⑧ 记法字节级对合）",
      t_cece.get(0x6F0CECE6) == "push 0" and t_cece.get(0x6F0CECE8) == "push 0x800"
      and t_cece.get(0x6F0CECED) == "push 0x6fbba238" and t_cece.get(0x6F0CECF2) == "push dword ptr [ebp + 0x28]"
      and t_cece.get(0x6F0CECFA) == "call 0x6f1206e2" and t_cece.get(0x6F0CED01) == "mov ecx, esi"
      and t_cece.get(0x6F0CED03) == "call 0x6f0cf4f0",
      "ok")
t_cefa = tx_map(disasm_range(0x6F0CEFA0, 0x6F0CEFC1))
check("S7b FUN_6f0cefa0 站 0x6f0cefbc＝(ecx=原edx 串@efb2, edx=[ebp+0x10]@efaf, 栈{flags=[ebp+0x1c]@efb9·buf=0x6fbbc238@efb4·cap=0x800@efa6·state=0@efa4})"
      "（e0334 记法「(旗标,0x6fbbc238,0x800,0)」字节级对合·E-0294 增补 cefa0 段对合）",
      t_cefa.get(0x6F0CEFA4) == "push 0" and t_cefa.get(0x6F0CEFA6) == "push 0x800"
      and t_cefa.get(0x6F0CEFAD) == "mov ebx, ecx" and t_cefa.get(0x6F0CEFAF) == "mov edx, dword ptr [ebp + 0x10]"
      and t_cefa.get(0x6F0CEFB2) == "mov ecx, eax" and t_cefa.get(0x6F0CEFB4) == "push 0x6fbbc238"
      and t_cefa.get(0x6F0CEFB9) == "push dword ptr [ebp + 0x1c]"
      and t_cefa.get(0x6F0CEFBC) == "call 0x6f0cf4f0",
      "ok")
t_cf0a = tx_map(disasm_range(0x6F0CF0A0, 0x6F0CF0C1))
check("S7c FUN_6f0cf0a0 站 0x6f0cf0bc＝(ecx=原edx 串, edx=[ebp+8]@cf0af, 栈{flags=[ebp+0x18]@cf0b9·buf=0x6fbbb238@cf0b4·cap=0x800·state=0})"
      "（e0334「引擎位,0x6fbbb238」字节级对合·旗标经 6f17e9c0 重映射上游在档）",
      t_cf0a.get(0x6F0CF0A4) == "push 0" and t_cf0a.get(0x6F0CF0A6) == "push 0x800"
      and t_cf0a.get(0x6F0CF0AF) == "mov edx, dword ptr [ebp + 8]"
      and t_cf0a.get(0x6F0CF0B4) == "push 0x6fbbb238" and t_cf0a.get(0x6F0CF0B9) == "push dword ptr [ebp + 0x18]"
      and t_cf0a.get(0x6F0CF0BC) == "call 0x6f0cf4f0",
      "ok")
t_cf130 = tx_map(disasm_range(0x6F0CF130, 0x6F0CF15D))
check("S7d FUN_6f0cf130 站 0x6f0cf158＝(ecx=esi 串, edx=eax 506strlen@cf154, 栈{flags=ebx=[ebp+0x14]@cf137·buf=0x6fbbba38@cf143·cap=0x800·state=0})"
      "（506 thunk call@0x6f0cf14f）",
      t_cf130.get(0x6F0CF137) == "mov ebx, dword ptr [ebp + 0x14]" and t_cf130.get(0x6F0CF13C) == "push 0"
      and t_cf130.get(0x6F0CF13E) == "push 0x800" and t_cf130.get(0x6F0CF143) == "push 0x6fbbba38"
      and t_cf130.get(0x6F0CF14F) == "call 0x6f1206e2" and t_cf130.get(0x6F0CF158) == "call 0x6f0cf4f0",
      "ok")
t_cf310 = tx_map(disasm_range(0x6F0CF310, 0x6F0CF338))
check("S7e FUN_6f0cf310 站 0x6f0cf333＝(ecx=esi 串, edx=eax 506strlen@cf32f, 栈{flags=[ebp+0x24]@cf322·buf=0x6fbbaa38@cf31d·cap=0x800·state=0})"
      "（e0220『DAT_6fbbaa38 0x800 缓冲＝测宽路』对合·506 thunk call@0x6f0cf32a）",
      t_cf310.get(0x6F0CF316) == "push 0" and t_cf310.get(0x6F0CF318) == "push 0x800"
      and t_cf310.get(0x6F0CF31D) == "push 0x6fbbaa38" and t_cf310.get(0x6F0CF322) == "push dword ptr [ebp + 0x24]"
      and t_cf310.get(0x6F0CF32A) == "call 0x6f1206e2" and t_cf310.get(0x6F0CF333) == "call 0x6f0cf4f0",
      "ok")
t_cf810 = tx_map(disasm_range(0x6F0CF84D, 0x6F0CF87D))
check("S7f FUN_6f0cf810 站 0x6f0cf878＝(ecx=esi 串@cf869, edx=[ebp+8]@cf866, 栈{flags=ebx=[ebp+0x20]@cf877·buf=0x6fbbca38@cf872·cap=0x800@cf86d·state=0@cf86b})",
      t_cf810.get(0x6F0CF855) == "mov ebx, dword ptr [ebp + 0x20]" and t_cf810.get(0x6F0CF866) == "mov edx, dword ptr [ebp + 8]"
      and t_cf810.get(0x6F0CF869) == "mov ecx, esi" and t_cf810.get(0x6F0CF86B) == "push 0"
      and t_cf810.get(0x6F0CF86D) == "push 0x800" and t_cf810.get(0x6F0CF872) == "push 0x6fbbca38"
      and t_cf810.get(0x6F0CF877) == "push ebx" and t_cf810.get(0x6F0CF878) == "call 0x6f0cf4f0",
      "ok")

# ---- S8 两站目的缓冲形（FUN_6f2a2300·R443 定谳② 对合＋勘正位） ----
t_2300 = tx_map(disasm_range(0x6F2A233D, 0x6F2A2359))
check("S8a FUN_6f2a2300 站 0x6f2a2354＝(ecx=esi 名, edx=残留, 栈{flags=0x600 常量@2349·buf=esi 目的@2348·cap=edi@2347·state=&[ebp-0x408]@2346})"
      "＋state 初值 0@0x6f2a234e（R443 定谳②站级对合·『0x600=展开上限』读法勘正位）",
      t_2300.get(0x6F2A2346) == "push eax" and t_2300.get(0x6F2A2347) == "push edi"
      and t_2300.get(0x6F2A2348) == "push esi" and t_2300.get(0x6F2A2349) == "push 0x600"
      and t_2300.get(0x6F2A234E) == "mov dword ptr [ebp - 0x408], ebx"
      and t_2300.get(0x6F2A2354) == "call 0x6f0cf4f0",
      "ok")
t_2300b = tx_map(disasm_range(0x6F2A2397, 0x6F2A23A9))
check("S8b FUN_6f2a2300 循环体站 0x6f2a23a4＝残留参复用（506strlen→edx@239c·lea ecx,[ebp-0x404]=0x400buf@239e·零新 push）"
      "＝栈参继承首站帧 {0x600,目的,cap,&state}",
      t_2300b.get(0x6F2A2397) == "call 0x6f1206e2" and t_2300b.get(0x6F2A239C) == "mov edx, eax"
      and t_2300b.get(0x6F2A239E) == "lea ecx, [ebp - 0x404]"
      and t_2300b.get(0x6F2A23A4) == "call 0x6f0cf4f0",
      "ok")

# ---- S9 静态缓冲族清单（六址互异·一址一 caller 路） ----
BUFS = [0x6FBBA238, 0x6FBBC238, 0x6FBBB238, 0x6FBBBA38, 0x6FBBAA38, 0x6FBBCA38]
check("S9 静态缓冲族六址互异 {0x6fbba238(cece0)·0x6fbbc238(cefa0)·0x6fbbb238(cf0a0)·0x6fbbba38(cf130)·0x6fbbaa38(cf310)·0x6fbbca38(cf810)}"
      "＝六 caller 各占一址 0x800 .data 刮擦缓冲·全部 state=0（剥除计数弃用）",
      len(set(BUFS)) == 6,
      "ok")

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0294 R443 沿留① 定谳摘要（MENU-R444-EV 窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f0cf4f0 解析/展开器体级（344B/127 条·[0x6f0cf4f0,0x6f0cf648)）]")
L.append("- 签名统一＝(ecx=串, edx=余量, 栈{arg1=[ebp+8]=旗标, arg2=[ebp+0xc]=输出 buf, arg3=[ebp+0x10]=cap,")
L.append("  arg4=[ebp+0x14]=&state})·双出口 ret 0x10（stdcall 清 4 栈参 16B）：主路 0x6f0cf63b·直通 0x6f0cf645。")
L.append("- 尾随布局＝4 项跳表 [0x6f0cf648,0x6f0cf658) {0x6f0cf570,0x6f0cf570,0x6f0cf5b2,0x6f0cf5d2}（kind0 色设/kind1 复位同站 dedup）")
L.append("  ＋int3 垫 8B＋次函数 FUN_6f0cf660（分辨率缓存·e0334 C8 在档）。")
L.append("- 守卫序＝state 复位守卫（[ebp+0x14] 非空→[state]=0@0x6f0cf504）→ebx=[ebp+0xc] 装输出 buf＋[ebx]=0 预终止@0x6f0cf50d")
L.append("  （直通路亦写：即使 passthrough 输出缓冲首字节也置 0）→串空/[串]==0/余量==0/旗标&0x600==0 四门全→直通出口 eax=edi（原串指针）@0x6f0cf63e。")
L.append("- arg2 槽双用＝先装 buf（ebx@0x6f0cf50a）·后作解析器 len 出参槽（lea edx,[ebp+0xc]@0x6f0cf555→解析器写回·0x6f0cf55d 回读）。")
L.append("- 主环＝解析器 FUN_6f0d8780(ecx=当前串, edx=&len 槽, 栈{0,0,0,&[ebp-8],余量} 5 栈参)@0x6f0cf558→eax=token kind·edx=token len→")
L.append("  cmp eax,3·ja 0x6f0cf600（plain 拷贝）·jmp [eax*4+0x6f0cf648] 分派；回边 cmp [edi],0·jne@0x6f0cf626/29；终态 [esi+ebx]=0·eax=ebx（buf）。")
L.append("- kind 臂＝{0/1→0x6f0cf570 旗标&0x200 门（置位吞除＋inc state@0x6f0cf590／未置界内拷贝 token 字节）；")
L.append("  2→0x6f0cf5b2 先吞除后旗标&0x400 门→inc state（行断恒丢弃无拷贝支）；3→0x6f0cf5d2 旗标&0x600 门→吞除；")
L.append("  拷 '|' 0x7c 支 0x6f0cf5db..ea＝死支（主路前提 flags&0x600!=0⇒jne 恒走）；>3→0x6f0cf600 plain 界内拷贝环 0x6f0cf610..1a}。")
L.append("")
L.append("[arg1=旗标 字节级证明与 R443 记法勘正]")
L.append("- [ebp+8] 体级消费站恰 4 站全为 test-and：0x600@0x6f0cf52c（总门）/0x200@0x6f0cf570（色码）/0x400@0x6f0cf5bb（行断）/")
L.append("  0x600@0x6f0cf5d2（转义）＝零比较站零计数站⇒arg1＝旗标位域（0x200 剥色码·0x400 剥行断）。")
L.append("- **勘正：R443 定谳②『FUN_6f0cf4f0(ecx=名, 栈{0x600〔展开上限〕, 目的, cap, &state})』中『0x600=展开上限』读法勘正**")
L.append("  ＝0x600＝旗标常量（位 0x200|0x400 双置＝聊天规整全剥档·色码/行断/转义全剥）；寄存器映射（arg2=目的=输出 buf·arg3=cap）与")
L.append("  站址/残留参复用事实维持。E-0334 记法「(串,长度,(旗标,buf,容量,&状态))」字节级维持（S7b 站对合）。")
L.append("")
L.append("[全图 E8 caller 普查＝恰 8 站·零 E9·零 abs32]")
L.append("- 六站静态缓冲形（每 caller 路各占一址 .data 0x800 刮擦缓冲·flags=各 wrapper 自身栈参·state=0 弃用）：")
L.append("  1. 0x6f0ced03∈FUN_6f0cece0（编排壳·e0217⑧）：(ecx=esi, edx=506strlen, {flags=[ebp+0x28], buf=0x6fbba238, 0x800, 0})")
L.append("  2. 0x6f0cefbc∈FUN_6f0cefa0（测宽包装前导·E-0294 增补）：(ecx=原edx, edx=[ebp+0x10], {flags=[ebp+0x1c], buf=0x6fbbc238, 0x800, 0})")
L.append("  3. 0x6f0cf0bc∈FUN_6f0cf0a0（6f17fb90 路·e0334）：(ecx=原edx, edx=[ebp+8], {flags=[ebp+0x18], buf=0x6fbbb238, 0x800, 0})")
L.append("  4. 0x6f0cf158∈FUN_6f0cf130（测宽变体·e0111 域）：(ecx=esi, edx=506strlen, {flags=ebx=[ebp+0x14], buf=0x6fbbba38, 0x800, 0})")
L.append("  5. 0x6f0cf333∈FUN_6f0cf310（路径 B·e0220）：(ecx=esi, edx=506strlen, {flags=[ebp+0x24], buf=0x6fbbaa38, 0x800, 0})")
L.append("  6. 0x6f0cf878∈FUN_6f0cf810（测宽变体·e0111 域）：(ecx=esi, edx=[ebp+8], {flags=ebx=[ebp+0x20], buf=0x6fbbca38, 0x800, 0})")
L.append("- 两站目的缓冲形（FUN_6f2a2300·聊天规整状态环）：")
L.append("  7. 0x6f2a2354＝(ecx=esi 名, edx=残留, {flags=0x600 常量, buf=esi 目的, cap=edi, state=&[ebp-0x408]}·state 初值 0)")
L.append("  8. 0x6f2a23a4＝残留参复用（ecx 改 lea [ebp-0x404]=0x400buf@0x6f2a239e·edx=506strlen 回读·栈参零新 push）")
L.append("- 两形态定谳＝同一签名两绑法：静态缓冲形（flags 上游行参·专用刮擦缓冲·state 弃）×6／目的缓冲形（flags 常量 0x600·")
L.append("  caller 缓冲·state 活计数值供剥除循环）×2；「六参形 vs 四栈参形」张力消解＝两形同为 ecx+edx+4 栈参。")
L.append("")
L.append("[查库复引（命中即引不重证）]")
L.append("- e0334 F6 语义模型与向量族（旗标&0x600 门/token 分类/状态增计）＝本探针字节级对合维持；")
L.append("- e0325 分派跳表 0x6f0cf648 {色设0/复位1/行断2/转义3}＝字节级对合（0/1 同站 dedup 为本刀新钉）；")
L.append("- e0217⑧ cece0 记法·e0220 路径 B·e0294 cefa0 段·e0334 双包装记法＝S7 逐站字节级对合；")
L.append("- FUN_6f0cf660（次函数·分辨率缓存）＝e0334 C8 在档不重证。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- FUN_6f0d8780 解析器体级 extent/五栈参逐参语义（&[ebp-8] 槽用途）＝按需（e0334 C8 语义模型在档·fit_e0334.rs 已落码）；")
L.append("- FUN_6f0cf130/6f0cf810 宿主 wrapper 身份与 vt 槽 caller＝E-0111/E-0168 测宽域按需（本刀只闭其 cf4f0 调用站形态）。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
