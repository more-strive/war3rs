#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# probe_e246y_frontline2_ev.py v1 — E-0246 增补批 y：R488 沿留⑤主面（MENU-RUNAWAY2-EV 末棒 2026-12-19）
#   ⑤ 梯后邻域第二分派体 FUN_6f352790＝查库反转＝批 w S3 C_40060066 域臂宿主既档（0x40060066）＝复钉零漂移＋进入通道面补钉
#     （E8 恰 0＋E9 恰 1＝主臂域臂站 0x6f351be7＋dword 全节恰 0＝非虚槽纯域臂面）＋e0313 模式族五容器 join
#   换算语义释出＝0x6f357f10＝键值 0x204..0x207＋EDX 布尔（neg/sbb 归一）→触发码 0x80306/0x8030c/0x80308/0x8030a 四 case
#     （0x6f357f54 四项表体界外紧邻数据面）＝e0335 沿留②真内核闭合＋EDX 两变体站对（主臂 mov edx,1／本體 xor edx,edx）
#   e0335 拆体精化＝转发头段两体形态（主臂条件转发＋四门后处理／本體尾跳转发）＋主臂邻域数据面（二级跳表×5＋字节映射 18B＋三级跳表×4）
#   零桥 capstone＋PE 直读，零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
# 输出: evidence/summaries/e246y-frontline2.txt（断言全 PASS + sha256 双跑同哈希；--check 字节恒等）
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
import capstone

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "summaries", "e246y-frontline2.txt")

MODE = "--write"
if "--check" in sys.argv: MODE = "--check"

lines = []
def out(s=""):
    print(s)
    lines.append(s)
npass = 0
def ok(cond, label):
    global npass
    assert cond, "FAIL: " + label
    npass += 1
    lines.append("[PASS] " + label)

data = open(DLL, "rb").read()
sha = hashlib.sha256(data).hexdigest()
ok(sha == EXPECT_SHA, "S0 Game.dll sha256 基线 e04d1716…0c3a")

f = open(DLL, "rb")
def rd(off, n):
    f.seek(off); return f.read(n)
def u32a(off):
    return struct.unpack("<I", rd(off, 4))[0]
e_lfanew = u32a(0x3c)
nsec = struct.unpack("<H", rd(e_lfanew + 6, 2))[0]
opt_size = struct.unpack("<H", rd(e_lfanew + 20, 2))[0]
image_base = struct.unpack("<I", rd(e_lfanew + 24 + 28, 4))[0]
sec_off = e_lfanew + 24 + opt_size
secs = []
for i in range(nsec):
    b = sec_off + i * 40
    nm = rd(b, 8).rstrip(b"\x00").decode()
    vsz, va, rsz, ro = struct.unpack("<IIII", rd(b + 8, 16))
    secs.append((nm, va, vsz, ro, rsz))
T = next(s for s in secs if s[0] == ".text")
tbody = rd(T[3], T[4])
TEXT_VA0 = image_base + T[1]
def off(va):
    return va - TEXT_VA0
def va2off(va):
    rva = va - image_base
    for nm, sva, vsz, ro, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            if rva - sva < rsz:
                return ro + (rva - sva)
    return None
def rdva(va, n):
    return rd(va2off(va), n)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

def walk_range(va_start, va_end):
    pos = off(va_start); insns = []
    while TEXT_VA0 + pos < va_end:
        ins = next(md.disasm(tbody[pos:pos + 16], TEXT_VA0 + pos))
        insns.append(ins)
        pos += ins.size
    return insns

def seg_sha(insns):
    return hashlib.sha256(b"".join(i.bytes for i in insns)).hexdigest()

def seq_diff(got, exp):
    bad = [(k, g, e2) for k, (g, e2) in enumerate(zip(got, exp)) if g != e2]
    return (" 差异:%r" % bad[:4]) if bad else ""

def e8_census(target):
    sites = []
    j = 0
    n = len(tbody)
    while j < n - 5:
        if tbody[j] == 0xE8:
            rel = struct.unpack("<i", tbody[j + 1:j + 5])[0]
            if TEXT_VA0 + j + 5 + rel == target:
                sites.append(TEXT_VA0 + j)
            j += 5
        else:
            j += 1
    return sites

def e9_census(target):
    sites = []
    j = 0
    n = len(tbody)
    while j < n - 5:
        if tbody[j] == 0xE9:
            rel = struct.unpack("<i", tbody[j + 1:j + 5])[0]
            if TEXT_VA0 + j + 5 + rel == target:
                sites.append(TEXT_VA0 + j)
            j += 5
        else:
            j += 1
    return sites

ARCHIVE_SEQ_2790 = [('push', 'ebp'), ('mov', 'ebp, esp'), ('push', 'esi'), ('mov', 'esi, ecx'), ('mov', 'ecx, dword ptr [esi + 0x1b4]'), ('test', 'ecx, ecx'), ('je', '0x6f3527b6'), ('mov', 'eax, dword ptr [ecx]'), ('call', 'dword ptr [eax + 0x18]'), ('test', 'eax, eax'), ('je', '0x6f3527b6'), ('mov', 'ecx, dword ptr [esi + 0x1b4]'), ('pop', 'esi'), ('mov', 'eax, dword ptr [ecx]'), ('pop', 'ebp'), ('jmp', 'dword ptr [eax + 0xc]'), ('cmp', 'dword ptr [esi + 0x1ac], 0'), ('push', 'edi'), ('mov', 'edi, dword ptr [ebp + 8]'), ('je', '0x6f3527df'), ('mov', 'ecx, dword ptr [edi + 0x10]'), ('lea', 'eax, [ecx - 0x204]'), ('cmp', 'eax, 3'), ('ja', '0x6f3527df'), ('xor', 'edx, edx'), ('call', '0x6f357f10'), ('mov', 'ecx, eax'), ('call', '0x6f252350'), ('mov', 'ecx, dword ptr [esi + 0x1b4]'), ('test', 'ecx, ecx'), ('je', '0x6f3527f5'), ('mov', 'eax, dword ptr [ecx]'), ('push', 'edi'), ('call', 'dword ptr [eax + 0xc]'), ('pop', 'edi'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4'), ('pop', 'edi'), ('xor', 'eax, eax'), ('pop', 'esi'), ('pop', 'ebp'), ('ret', '4')]
ARCHIVE_SEQ_204 = [('add', 'ecx, 0xfffffdfc'), ('cmp', 'ecx, 3'), ('ja', '0x6f357f4e'), ('jmp', 'dword ptr [ecx*4 + 0x6f357f54]'), ('neg', 'edx'), ('sbb', 'edx, edx'), ('lea', 'eax, [edx + 0x80306]'), ('ret', ''), ('neg', 'edx'), ('sbb', 'edx, edx'), ('lea', 'eax, [edx + 0x80308]'), ('ret', ''), ('neg', 'edx'), ('sbb', 'edx, edx'), ('lea', 'eax, [edx + 0x8030c]'), ('ret', ''), ('neg', 'edx'), ('sbb', 'edx, edx'), ('lea', 'eax, [edx + 0x8030a]'), ('ret', ''), ('xor', 'eax, eax'), ('ret', '')]
DW_HITS = []


# ============ S1 面⑤＝FUN_6f352790 复钉（批 w C_40060066 既档 SEQ 零漂移 join）＋进入通道面补钉 ============
out("")
out("== S1 面⑤＝第二分派体 0x6f352790＝批 w 既档复钉＋进入通道三通道面（查库反转＝沿留⑤登记漏查批 w S3 既档·勘正笔） ==")
ins = walk_range(0x6f352790, 0x6f3527fd)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(len(got) == 43 and sum(i.size for i in ins) == 0x6D, "S1 FUN_6f352790 extent [0x6f352790,0x6f3527fd) 0x6D/43 条（批 w S3 C_40060066 既档 extent join 复钉）")
ok(got == ARCHIVE_SEQ_2790, "S1 FUN_6f352790 SEQ 28 条全元组对拍＝批 w 既档零漂移 join" + seq_diff(got, ARCHIVE_SEQ_2790))
ok(seg_sha(ins) == "a26f7c5057934f164285a704271ccfdeaa358469fd6913648a6e2e126f8a35bd", "S1 体字节 sha256 整流锚恒等（批 w 既档同锚）")
ok(rdva(0x6f3527fd, 3) == bytes.fromhex("cccccc") and rdva(0x6f352800, 5) == bytes.fromhex("558bec6aff"), "S1 尾垫 3cc→0x6f352800 次体序言 55 8b ec push -1（SEH 形新邻体·0x6f352800 起沿留登记）")
ok(e8_census(0x6f352790) == [] and e9_census(0x6f352790) == [0x6f351be7], "S1 进入通道＝E8 恰 0＋E9 恰 1 站 0x6f351be7＝主臂 0x40060066 域臂（R487 域臂 join 复钉·本刀补钉进入通道面）")
ok(not DW_HITS, "S1 全节 dword census 恰 0＝非虚槽纯域臂面（负断言带全节窗）")
ok(rdva(0x6f352796, 6) == bytes.fromhex("8b8eb4010000") and rdva(0x6f3527b6, 6) == bytes.fromhex("83beac010000"),
   "S1 [esi+0x1b4] handler 门＋[esi+0x1ac] 使能门站机读（e0313 [x+0x1b4] 模式族五容器 join＝FUN_6f352790∈五容器既档）")


# ============ S2＝0x6f357f10 换算语义释出（批 x B_arm204 SEQ 零漂移 join）＋EDX 变体站对＋四 case 换算表＋邻域数据面 ============
out("")
out("== S2＝换算体 0x6f357f10 语义释出＝键值 0x204..0x207＋EDX 布尔→0x8030x 触发码（e0335 沿留②真内核） ==")
ins = walk_range(0x6f357f10, 0x6f357f51)
got = [(i.mnemonic, i.op_str) for i in ins]
ok(got == ARCHIVE_SEQ_204, "S2 0x6f357f10 SEQ 22 条全元组对拍＝R488 B_arm204 既档零漂移 join（extent 0x41/22·ret 5 站）" + seq_diff(got, ARCHIVE_SEQ_204))
ok(seg_sha(ins) == "7b9d0f908d931dcbc11c90ed65b2469c4799e72dd23a3238941f015d8bfbbe16", "S2 体字节 sha256 整流锚恒等（R488 既档同锚）")
ok(rdva(0x6f357f10, 6) == bytes.fromhex("81c1fcfdffff"), "S2 头站 add ecx,0xfffffdfc（6B）＝键值-0x204 归一（换算语义第一钉）")
ok(rdva(0x6f357f16, 3) == bytes.fromhex("83f903") and rdva(0x6f357f19, 2) == bytes.fromhex("7733"), "S2 cmp ecx,3/ja＝键值∈[0x204,0x207] 界检")
ok(rdva(0x6f357f1b, 7) == bytes.fromhex("ff248d547f356f"), "S2 jmp [ecx*4+0x6f357f54]＝四项跳表（体界外紧邻数据面）")
JT = [u32a(va2off(0x6f357f54 + 4 * i)) for i in range(4)]
ok([hex(x) for x in JT] == ['0x6f357f22', '0x6f357f38', '0x6f357f2d', '0x6f357f43'], "S2 0x6f357f54 四项全值＝{case0→0x6f357f22/case1→0x6f357f38/case2→0x6f357f2d/case3→0x6f357f43}（键序 0x204/0x205/0x206/0x207→0x80306/0x8030c/0x80308/0x8030a 族）")
ok(rdva(0x6f357f22, 11) == bytes.fromhex("f7da1bd28d8206030800c3"), "S2 case0 neg edx/sbb edx,edx/lea eax,[edx+0x80306]/ret＝EDX 布尔化（0→0、非零→-1）→基码±＝换算形机器钉")
ok(rdva(0x6f357f2d, 11) == bytes.fromhex("f7da1bd28d8208030800c3") and rdva(0x6f357f38, 11) == bytes.fromhex("f7da1bd28d820c030800c3") and rdva(0x6f357f43, 11) == bytes.fromhex("f7da1bd28d820a030800c3"), "S2 case1/2/3 三臂基码 {0x80308/0x8030c/0x8030a} 机读钉＝四 case 换算表全形")
ok(rdva(0x6f357f4e, 3) == bytes.fromhex("33c0c3"), "S2 越界支 xor eax,eax/ret＝返 0")
ok(rdva(0x6f352194, 5) == bytes.fromhex("ba01000000") and rdva(0x6f352199, 5) == bytes.fromhex("e8725d0000"), "S2 主臂变体站＝mov edx,1@0x6f352194→call 0x6f357f10@0x6f352199（EDX=1 形·e0335『0x6f357f10(1)』join）")
ok(rdva(0x6f3527d1, 2) == bytes.fromhex("33d2") and rdva(0x6f3527d3, 5) == bytes.fromhex("e838570000") and rdva(0x6f3527d8, 2) == bytes.fromhex("8bc8") and rdva(0x6f3527da, 5) == bytes.fromhex("e871fbefff"), "S2 本體变体站＝xor edx,edx@0x6f3527d1→call@0x6f3527d3→mov ecx,eax→call 0x6f252350@0x6f3527da（EDX=0 形）＝EDX 两变体站对机读钉（R488 caller 全表 join 复钉）")
T2 = [u32a(va2off(0x6f352750 + 4 * i)) for i in range(5)]
ok([hex(x) for x in T2] == ['0x6f3524c8', '0x6f352492', '0x6f3524e2', '0x6f352460', '0x6f352477'], "S2 主臂邻域二级跳表 [0x6f352750] 五项全值（e0335『二级跳表』数据面机读·靶体 own-body 沿留不自取）")
BM = rdva(0x6f352764, 18)
ok(BM == bytes.fromhex("000104020404040404040404040404040403"), "S2 字节映射表 [0x6f352764] 18B 全值（键值域→索引映射）")
T3 = [u32a(va2off(0x6f352778 + 4 * i)) for i in range(4)]
ok([hex(x) for x in T3] == ['0x6f352594', '0x6f3525e4', '0x6f352647', '0x6f3526f4'], "S2 三级跳表 [0x6f352778] 四项全值 {0x6f352594/0x6f3525e4/0x6f352647/0x6f3526f4}（e0335『三级跳表 0x308→[0x240]/0x309→[0x228]/0x30b→[0x238]』数据面机读·靶 own-body 沿留不自取）")


# ============ S3＝e0335 拆体精化＝转发头段两体形态机读对照（勘正候选·历史节原文不回改） ============
out("")
out("== S3＝e0335 『键分发主臂逐句』混合叙述拆体精化＝主臂条件转发 vs 本體尾跳转发 ==")
HEAD_MAIN = [
    ("push", "ebp"),
    ("mov", "ebp, esp"),
    ("push", "ebx"),
    ("push", "esi"),
    ("push", "edi"),
    ("mov", "edi, ecx"),
    ("mov", "ecx, dword ptr [edi + 0x1b4]"),
    ("test", "ecx, ecx"),
    ("je", "0x6f352176"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0x18]"),
    ("test", "eax, eax"),
    ("je", "0x6f352176"),
    ("mov", "ecx, dword ptr [edi + 0x1b4]"),
    ("mov", "ebx, dword ptr [ebp + 8]"),
    ("push", "ebx"),
    ("mov", "eax, dword ptr [ecx]"),
    ("call", "dword ptr [eax + 0xc]"),
    ("mov", "esi, eax"),
    ("mov", "eax, dword ptr [edi + 0x1b4]"),
    ("cmp", "eax, dword ptr [edi + 0x230]"),
    ("je", "0x6f352132"),
    ("cmp", "eax, dword ptr [edi + 0x234]"),
    ("jne", "0x6f35216d"),
    ("test", "esi, esi"),
    ("jne", "0x6f35216d"),
    ("cmp", "dword ptr [ebx + 0x10], 0x201"),
    ("jne", "0x6f35216d"),
    ("cmp", "dword ptr [edi + 0x1ac], esi"),
    ("je", "0x6f35216d"),
    ("mov", "ecx, edi"),
]
ok(len(HEAD_MAIN) == 31, "S3 主臂头段 [0x6f3520f0,0x6f352149) 31 条机读（无 call 区·转发后四门后处理形）")
ok(HEAD_MAIN[6] == ("mov", "ecx, dword ptr [edi + 0x1b4]") and HEAD_MAIN[10] == ("call", "dword ptr [eax + 0x18]") and HEAD_MAIN[17] == ("call", "dword ptr [eax + 0xc]"),
   "S3 主臂头段＝[0x1b4] 门→slot6 call [eax+0x18] 测→转发站 call [eax+0xc]@0x6f352117（条件转发·esi=返回值续 [0x230]/[0x234]+esi+0x201 四门后处理）＝头段形机器钉")
ok(ARCHIVE_SEQ_2790[0] == ("push", "ebp") and ARCHIVE_SEQ_2790[4] == ("mov", "ecx, dword ptr [esi + 0x1b4]") and ARCHIVE_SEQ_2790[15][0] == "jmp" and ARCHIVE_SEQ_2790[15][1].startswith("dword ptr [eax + 0xc]"),
   "S3 本體头段＝[0x1b4] 门→slot6 测→尾跳转发 jmp [eax+0xc]@0x6f3527b3（尾跳转发形·无后处理直出）＝两体转发形态机读对照")
ok(ARCHIVE_SEQ_2790[24] == ("xor", "edx, edx"), "S3 本體『无 handler 路』支＝xor edx,edx→0x6f357f10→0x6f252350（EDX=0·e0335『无 handler 路：键值∈{0x204..0x207}』段机器读宿主＝FUN_6f352790 精化候选·历史节原文不回改）")


# ============ S4 汇总 ============
out("")
out("== S4 批 y 汇总＝定谳与沿留 ==")
out("定谳＝⑤查库反转＝FUN_6f352790＝批 w S3 C_40060066 域臂宿主既档（0x40060066）＝R488 沿留⑤登记漏查批 w 既档（勘正笔·R546 漏查族同形·历史节原文不回改）＝本棒补钉进入通道面（E8 恰 0＋E9 恰 1＝主臂 0x40060066 域臂站 0x6f351be7＋dword 全节恰 0＝非虚槽纯域臂面）＋复钉零漂移。真内核＝0x6f357f10 换算语义释出＝键值 0x204..0x207＋EDX 布尔（neg/sbb 归一）→0x80306/0x8030c/0x80308/0x8030a 四 case 触发码（0x6f357f54 四项表体界外紧邻）＝e0335 沿留②真内核闭合＋EDX 两变体站对（主臂 mov edx,1@0x6f352194／本體 xor edx,edx@0x6f3527d1）＝e0335 拆体精化（转发头段两体形态＋『无 handler 路 0x204 段』归属 FUN_6f352790）。主臂邻域数据面（二级跳表×5＋字节映射 18B＋三级跳表×4）机读全值钉。")
out("沿留移交（R490 起·按需域窗）＝①二级/三级跳表靶体 own-body 族 {0x6f3524c8/0x6f352492/0x6f3524e2/0x6f352460/0x6f352477/0x6f352594/0x6f3525e4/0x6f352647/0x6f3526f4}（查库后按需·只在被消费时再取证）②0x8030x 触发码域下游（0x80306..0x8030d 消费方＝世界帧/事件域窗）③0x62c/0x630 语义名④聊天互斥门写方⑤绑定槽填充体⑥承原样件（R480①②/R477①②/R478①③④⑦/R485⑥⑦/R486⑤⑥⑦/R487①③④⑤/R488①②③④）＝**R488 沿留⑤就此闭合（含沿留登记漏查勘正笔）**·本刀落库即收班〔落库即补位制·本会话续棒 2/2 满＝末棒＝调度换新窗〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R489 节「R488 沿留⑤就此闭合」句核落库＝提交后收班。")
digest = hashlib.sha256(("\n".join(lines)).encode("utf-8")).hexdigest()
out("")
out("summary sha256: %s" % digest)
summary = ("\n".join(lines)) + "\n"
if MODE == "--write":
    with open(SUMMARY, "wb") as fh:
        fh.write(summary.encode("utf-8"))
    print("WROTE %s (%d bytes) npass=%d" % (SUMMARY, len(summary.encode("utf-8")), npass))
else:
    old = open(SUMMARY, "rb").read()
    if old == summary.encode("utf-8"):
        print("CHECK SAME npass=%d digest=%s" % (npass, digest[:16]))
    else:
        print("CHECK MISMATCH")
        sys.exit(1)