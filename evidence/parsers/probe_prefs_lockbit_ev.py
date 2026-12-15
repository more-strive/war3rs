# probe_prefs_lockbit_ev.py v1 — PREFS-LOCKBIT-EV 锁位 0x40 业务级 UI 门＋屏 5 装载体容器类属取证窗
#   （menu 台账 R410·零桥 capstone 通道·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读）
# 任务面（tr-prefs 前沿行沿留＋menu 台账 R409 沿留两件，E-0287 域）：
#   ① 锁位 0x40（9B 槽记录 rec[6] bit6／CPlayerWar3 +0x25c bit6／CPlayerSlot +0x188 bit6）的置位与清位交互入口：
#     写面 FUN_6f286260 粘滞保位字节级＋caller 三通道普查＋REBUILD 三形＋native 三体（SetPlayerRacePreference /
#     SetPlayerRaceSelectable / IsPlayerRacePrefSet）＋成员级锁位对＋slot30/slot15/世界启动/apply 写站＋
#     +0x25c 全域写站普查＋CPlayerSlot +0x188 带内写站普查＋UI 门 FUN_6f282960 Race 行＋common.j 常量语料＋w3i 样本。
#   ② 屏 5 装载体 FUN_6f2bfcd0 四容器（+0x2e0/+0x2e4/+0x2ec/+0x2f8）：名键串→.data 名→工厂注册表→工厂体→
#     ctor→vftable→RTTI 逐体定名。
# 输出确定性：固定 Game.dll/固定语料/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_prefs_lockbit_ev.py [--write|--check]
import hashlib
import importlib.util
import os
import re
import struct
import sys
import tempfile

import capstone
from capstone.x86 import X86_OP_MEM, X86_REG_EBP, X86_REG_ESP

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))


def _load(dashname, fname):
    spec = importlib.util.spec_from_file_location(dashname, os.path.join(HERE, fname))
    mod = importlib.util.module_from_spec(spec)
    mod.__file__ = os.path.join(HERE, fname)
    spec.loader.exec_module(mod)
    return mod


C = _load("cells", "probe_e0250e_cells.py")
W3I = _load("e0212d15", "e0212d15-parse-w3e-w3i.py")
MPQ = _load("e0130mpq", "probe_e0130_mpq_effective.py")

SUMMARY = os.path.join(HERE, "..", "summaries", "prefs-lockbit-ev.txt")
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
CORPUS = "testdata/WarcraftIIIFrozenThrone"

img = C.Img(DLL)
TVA = img.tva
TOFF = img.va2off(TVA)
traw = img.data[TOFF: TOFF + 9752576]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off: off + n]


def u32(va):
    return struct.unpack("<I", read_bytes(va, 4))[0]


def cstr(va, n=80):
    b = read_bytes(va, n)
    z = b.find(b"\0")
    return b[: z if z >= 0 else n]


def cc_entry(site):
    """体界＝向前回溯到首个 int3 之后的字节（CC 界函数起点）。"""
    off = img.va2off(site) - TOFF
    j = off
    while j >= 0 and traw[j - 1] != 0xCC:
        j -= 1
    return TVA + j


def e8_callers(target, op=0xE8):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == op:
            rel = struct.unpack_from("<i", traw, i + 1)[0]
            va = TVA + i
            if va + 5 + rel == target:
                out.append(va)
    return out


def dword_refs(target):
    """全节 4 对齐 dword 绝对引用（vtable 槽／注册表／push imm32 通道）。"""
    out = []
    for name, sva, vsize, raw, rsize, ch in img.secs:
        sz = min(vsize, rsize)
        blob = img.data[raw: raw + sz]
        for i in range(0, len(blob) - 4, 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                out.append("%s:0x%x" % (name, sva + i))
    return out


def imm_refs(target):
    """全 .text 4 字节小端串的非对齐出现（指令立即数通道；dword_refs 只扫 4 对齐）。"""
    out = []
    pat = struct.pack("<I", target)
    i = 0
    while True:
        i = traw.find(pat, i)
        if i < 0:
            break
        out.append(TVA + i)
        i += 1
    return out


def aligned(site):
    """从 CC 界起点线性扫是否恰好落在 site（跳表区会失步→False）。"""
    ent = cc_entry(site)
    off = img.va2off(ent)
    code = img.data[off: off + (site - ent) + 16]
    for ins in md.disasm(code, ent):
        if ins.address == site:
            return True
        if ins.address > site:
            return False
    return False


def fieldscan(disp):
    """全 .text 内存操作数 disp32==disp 的站点（含变址形），按 capstone 操作数访问类型分类。"""
    pat = struct.pack("<I", disp)
    out = []
    i = 0
    while True:
        k = traw.find(pat, i)
        if k < 0:
            break
        i = k + 1
        va_end = TVA + k + 4
        for back in range(1, 8):
            s = k - back
            if s < 0:
                continue
            ins = next(md.disasm(traw[s: k + 16], TVA + s, 1), None)
            if ins is None or ins.address + ins.size < va_end or ins.address > TVA + k:
                continue
            for o in ins.operands:
                if o.type == X86_OP_MEM and o.mem.disp == disp and o.mem.base not in (X86_REG_EBP, X86_REG_ESP):
                    a = o.access
                    acc = "RW" if (a & 3) == 3 else ("W" if a & 2 else "R")
                    out.append((ins.address, "%s %s" % (ins.mnemonic, ins.op_str), acc))
                    break
    return out


def whole_image_ptrs(target):
    """全映像（全节·非对齐）4 字节小端指针出现（第四通道：全镜像字节反扫）。"""
    out = []
    pat = struct.pack("<I", target)
    data = img.data
    i = 0
    while True:
        i = data.find(pat, i)
        if i < 0:
            break
        out.append("0x%x" % i)
        i += 1
    return out


def rtti(vft):
    """vftable-4 → COL → TD+8 装饰名。"""
    col = u32(vft - 4)
    td = u32(col + 0xC)
    return col, u32(col), td, cstr(td + 8)


lines = []
ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        lines.append("PASS %s %s" % (name, detail))
    else:
        bad += 1
        lines.append("FAIL %s %s" % (name, detail))


lines.append("== 基准 ==")
sha = img.sha256
lines.append("Game.dll sha256 %s" % sha)
check("base-sha", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")

# ---------- 钉值表（真字节导出） ----------
PINS = [
    # 面①-A 写面 FUN_6f286260（种族写包装＝粘滞保位）
    ("w-hostgate", 0x6F28628A, "8b4e2ce8fe850800", "FUN_6f286260 mov ecx,[esi+0x2c]; call FUN_6f30e890（S6 房主门）"),
    ("w-recbase", 0x6F2862E5, "8d04db8bce0346208945f0", "lea eax,[ebx+ebx*8]; add eax,[esi+0x20]（rec=[GS+0x20]+idx*9）"),
    ("w-old", 0x6F2862F0, "0fb640068bf8894508", "movzx eax,byte[rec+6]; mov edi,eax; mov [ebp+8],eax"),
    ("w-bit6", 0x6F2862F9, "c1ef0683e701", "shr edi,6; and edi,1（旧 bit6）"),
    ("w-cf", 0x6F2862FF, "e8dcc7ffff85c0740485ff", "call FUN_6f282ae0; test eax,eax; je; test edi,edi"),
    ("w-gate", 0x6F286308, "85ff744e", "test edi,edi; je exit（自定义势力∧bit6 清→拒写）"),
    ("w-range", 0x6F28630C, "8b4d0c8d41ff83f81f7743", "mov ecx,[ebp+0xc]; lea eax,[ecx-1]; cmp eax,0x1f; ja exit（race∈[1,0x20]）"),
    ("w-jmp", 0x6F286317, "0fb6807c63286fff24857463286f", "movzx eax,byte[0x6f28637c+eax]; jmp [eax*4+0x6f286374]"),
    ("w-sticky", 0x6F286325, "85ff740383c940394d08", "test edi,edi; je; or ecx,0x40; cmp [ebp+8],ecx; je exit（粘滞：旧 bit6 置才回置）"),
    ("w-write", 0x6F286331, "8b45f05153884806", "mov eax,[ebp-0x10]; push ecx; push ebx; mov byte[rec+6],cl"),
    ("w-notify", 0x6F28633C, "e83f87ffff", "call FUN_6f27ea80"),
    # 面①-B caller 与消息面
    ("c-site-54b0", 0x6F2854D7, "e8840d0000", "E8→FUN_6f286260 站 1∈FUN_6f2854b0"),
    ("c-site-72a0", 0x6F287423, "e838eeffff", "E8→FUN_6f286260 站 2∈FUN_6f2872a0"),
    ("c-site-8560", 0x6F2985D4, "e887dcfeff", "E8→FUN_6f286260 站 3∈种族选择臂（E-0277 在库·本窗不进体）"),
    ("c-site-910", 0x6F2985E2, "e829e3feff", "E8→FUN_6f286910（本地路）同臂"),
    ("c-72a0-src", 0x6F28741C, "ff77088b4dfc53e838eeffff", "push [edi+8]; push ebx; call FUN_6f286260（请求记录+8=race）"),
    ("c-54b0-pid", 0x6F2854BC, "8a4e15e8bc8908000fb656188bcf520fb6c050", "mov cl,[esi+0x15]; call FUN_6f30de80; movzx edx,byte[esi+0x18]"),
    ("c-54b0-map", 0x6F2854CF, "e86cc8ffff508bcfe8840d0000", "call FUN_6f281d40; push eax; mov ecx,edi; call FUN_6f286260"),
    ("c-910-vft", 0x6F286957, "c745d8a454976f", "mov [ebp-0x28],0x6f9754a4（消息 vftable）"),
    ("c-910-race", 0x6F286967, "b1fec745fc000000008845f0", "mov cl,0xfe; mov [ebp-4],0; mov byte[ebp-0x10],al（消息+0x18=race）"),
    ("c-910-send", 0x6F286973, "e8b87affff", "call FUN_6f27e430"),
    # 面①-C REBUILD 三形
    ("r-arm", 0x6F282BF7, "e8e4feffff8bcf5385c0745a", "call FUN_6f282ae0; test; je 0x6f282c5d（非自定义臂）"),
    ("r-active", 0x6F282C22, "e849f0ffff538bcf884606", "call FUN_6f281c70; push ebx; mov byte[esi+6],al（自定义臂←玩家对象）"),
    ("r-noncustom", 0x6F282C6E, "66c746050c60", "mov word[esi+5],0x600c（非自定义臂 +6=0x60）"),
    ("r-inactive", 0x6F282CA8, "c70000ff0000c740040c0c6001c6400864", "mov dword[eax],0xff00; mov dword[eax+4],0x01600c0c; mov byte[eax+8],0x64（未活跃槽 +6=0x60）"),
    ("r-get", 0x6F281C9D, "8b885c0200008bc183e0bff6c140740383c8405dc2", "mov ecx,[eax+0x25c]; and eax,0xffffffbf; test cl,0x40; je; or eax,0x40; ret 4"),
    # 面①-D native 三体＋注册
    ("n-pref", 0x6F1F62AF, "8b905c02000033550c83e24033550c89905c020000", "SetPlayerRacePreference：[p+0x25c]^new&0x40^new→[p+0x25c]"),
    ("n-sel-set", 0x6F1F62E5, "83885c02000040", "SetPlayerRaceSelectable 真→or [p+0x25c],0x40"),
    ("n-sel-clr", 0x6F1F62EE, "83a05c020000bf", "SetPlayerRaceSelectable 假→and [p+0x25c],0xffffffbf"),
    ("n-is", 0x6F1E81A1, "8b805c02000023450c83e0bff7d81bc0f7d85dc3", "IsPlayerRacePrefSet：[p+0x25c]&pref&0xffffffbf（and eax,imm8 符号扩展形）"),
    ("n-reg-pref", 0x6F1EA27A, "ba287d966fb9a0621f6f", "mov edx,名串; mov ecx,0x6f1f62a0"),
    ("n-reg-sel", 0x6F1EA28E, "ba507d966fb9d0621f6f", "mov edx,名串; mov ecx,0x6f1f62d0"),
    # 成员级锁位对／slot30／slot15／世界启动／apply
    ("m-set", 0x6F1F27D9, "83895c02000040", "FUN_6f1f27d0 or [p+0x25c],0x40"),
    ("m-clr", 0x6F1F27E4, "83a15c020000bf", "FUN_6f1f27d0 and [p+0x25c],0xffffffbf"),
    ("s30", 0x6F249217, "c7865c02000060000000", "slot30 FUN_6f2491f0 mov [p+0x25c],0x60"),
    ("s15-prev", 0x6F2496C0, "8983580200008d85f8f7ffff50e81e3ee0ff8b85f8f7ffff8bce", "+0x258←流; call FUN_6f04d4f0（流读）"),
    ("s15", 0x6F2496DA, "89835c020000", "slot15 FUN_6f249400 mov [p+0x25c],eax（流读回填）"),
    ("ws", 0x6F1CC3A1, "8d8ef0000000c7866002000000000000e8aad4e6ff85c074128b865c02000083e04083c801", "世界启动：[+0x260]=0; 掩码门 FUN_6f039860; (旧&0x40)|1"),
    ("ws-store", 0x6F1CC3C6, "89865c020000", "mov [esi+0x25c],eax"),
    ("a-xor", 0x6F2826E6, "0fb64a06338e5c0200000fb6420683e14033c8898e5c020000", "apply FUN_6f282510：rec6^[p+0x25c]&0x40^rec6→[p+0x25c]"),
    # UI 门 FUN_6f282960 Race 行
    ("u-bit6", 0x6F282A0B, "8b4dfc8b55080fb64906c1e90683e10183", "movzx ecx,byte[rec+6]; shr ecx,6; and ecx,1（race_selectable）"),
    ("u-arm", 0x6F282A4B, "85db740485c9743985ff7435", "test ebx(自定义势力); je; test ecx(selectable); je 返 0; test edi,edi"),
    # 面①-F CPlayerSlot +0x188
    ("p188-ctor", 0x6F288F4E, "c7868801000020000000", "CPlayerSlot ctor mov [esi+0x188],0x20"),
    ("p188-set", 0x6F29CD26, "898188010000", "FUN_6f29cd20 mov [ecx+0x188],eax"),
    ("p188-ts", 0x6F28C6D6, "8981880100005dc20400", "FUN_6f28c6d0 mov [ecx+0x188],eax; ret 4（CTeamSetup setter）"),
    ("p188-ts-ecx", 0x6F2BD0B2, "8b8ff8010000", "屏 11 装载体 mov ecx,[edi+0x1f8]（CTeamSetup 实例）"),
    # 面② 屏 5 装载体四容器
    ("f5-name1", 0x6F2BFD15, "b9d4ba976f", "mov ecx,'MapListBox'"),
    ("f5-store1", 0x6F2BFD27, "8986e0020000", "mov [esi+0x2e0],eax"),
    ("f5-name2", 0x6F2BFD2D, "b950ba976f", "mov ecx,'TeamSetup'"),
    ("f5-store2", 0x6F2BFD3E, "8986e4020000", "mov [esi+0x2e4],eax"),
    ("f5-name3", 0x6F2BFE1D, "b9e0ba976f", "mov ecx,'MapInfoPane'"),
    ("f5-store3", 0x6F2BFE35, "8986ec020000", "mov [esi+0x2ec],eax"),
    ("f5-name4", 0x6F2BFE5F, "b9ecba976f", "mov ecx,'AdvancedOptionsPane'"),
    ("f5-store4", 0x6F2BFE7C, "8986f8020000", "mov [esi+0x2f8],eax"),
    ("f5-key-ps", 0x6F29A596, "b9809f976f", "FUN_6f29a520 mov ecx,'PlayerSlot'（名键·非工厂全局）"),
]

lines.append("")
lines.append("== 字节钉值 ==")
pin_fail = 0
for name, va, hx, desc in PINS:
    got = read_bytes(va, len(hx) // 2).hex()
    if got != hx:
        pin_fail += 1
        lines.append("FAIL pin %s 0x%x want %s got %s" % (name, va, hx, got))
check("pins", pin_fail == 0, "%d 钉全符" % len(PINS))

# ---------- 面①-A 写面 FUN_6f286260：跳表与值域 ----------
lines.append("")
lines.append("== 面①-A 写面 FUN_6f286260（粘滞保位） ==")
jt = struct.unpack("<2I", read_bytes(0x6F286374, 8))
idx = read_bytes(0x6F28637C, 32)
check("w-jt", jt == (0x6F286325, 0x6F28635A), "跳表 0x6f286374={有效臂 0x6f286325, 出口 0x6f28635a}")
check(
    "w-jt-index",
    [i for i, b in enumerate(idx) if b == 0] == [0, 1, 3, 7, 31] and all(b in (0, 1) for b in idx),
    "下标表 0x6f28637c 零位＝race−1∈{0,1,3,7,31}（race∈{1,2,4,8,0x20}）",
)
check("w-arg-no-0x40", 0x40 - 1 > 0x1F, "race 实参 0x40 被 lea eax,[ecx-1]; cmp eax,0x1f; ja 拒（经本包装无人能写 bit6）")

# ---------- 面①-B caller 三通道普查 ----------
lines.append("")
lines.append("== 面①-B FUN_6f286260／FUN_6f286910 caller 三通道 ==")
c26_e8 = e8_callers(0x6F286260)
c26_e9 = e8_callers(0x6F286260, 0xE9)
c26_dw = dword_refs(0x6F286260)
lines.append("FUN_6f286260 E8 callers: %s" % " ".join(hex(x) for x in c26_e8))
check("c26-e8", c26_e8 == [0x6F2854D7, 0x6F287423, 0x6F2985D4], "E8 恰 3 站")
check("c26-e9-dw", c26_e9 == [] and c26_dw == [], "E9 零／dword 零")
c910_e8 = e8_callers(0x6F286910)
check("c910", c910_e8 == [0x6F2985E2] and e8_callers(0x6F286910, 0xE9) == [] and dword_refs(0x6F286910) == [], "FUN_6f286910 E8 恰 1 站同臂")
for site in c26_e8 + c910_e8:
    lines.append("  站 0x%x ∈ CC 界体 0x%x" % (site, cc_entry(site)))
gs_vt = 0x6F975558
col, sig, td, nm = rtti(gs_vt)
check("gs-vt-rtti", nm == b".?AVCNetGlueGameSetup@@", "GS vtable 0x6f975558 RTTI %r" % nm)
check("gs-vt-s14", u32(gs_vt + 0x38) == 0x6F2854B0, "GS vtable +0x38(slot14)=FUN_6f2854b0")
check("gs-vt-s15", u32(gs_vt + 0x3C) == 0x6F285470, "GS vtable +0x3c(slot15)=FUN_6f285470")
col, sig, td, nm = rtti(0x6F9754A4)
check("msg-rtti", nm == b".?AVCNetMessageGluePlayerSelectRacePref@@", "消息 vftable 0x6f9754a4 RTTI %r" % nm)
check(
    "msg-refs",
    imm_refs(0x6F9754A4) == [0x6F27EFB6, 0x6F28695A, 0x6F2869DA, 0x6F2FC755],
    "vftable 0x6f9754a4 立即数引用 %s（含 FUN_6f286910 站 0x6f28695a）" % " ".join(hex(x) for x in imm_refs(0x6F9754A4)),
)

# ---------- 面①-C REBUILD 三形 ----------
lines.append("")
lines.append("== 面①-C REBUILD FUN_6f282b40 记录 +6 三形 ==")
check("r-active-target", 0x6F282BF7 + 5 + struct.unpack("<i", read_bytes(0x6F282BF8, 4))[0] == 0x6F282AE0, "臂选择 call FUN_6f282ae0（自定义势力旗）")
check("r-get-target", 0x6F282C22 + 5 + struct.unpack("<i", read_bytes(0x6F282C23, 4))[0] == 0x6F281C70, "活跃槽 race←FUN_6f281c70")
check("r-noncustom-val", struct.unpack("<H", read_bytes(0x6F282C72, 2))[0] == 0x600C, "word 0x600c → rec+5=0x0c/rec+6=0x60")
check("r-inactive-val", struct.unpack("<I", read_bytes(0x6F282CB1, 4))[0] == 0x01600C0C, "dword 0x01600c0c → rec+4..+7＝0c 0c 60 01")
lines.append("note: FUN_6f281c70＝(x&0xBF)|(x&0x40)＝x（记录 bit6 镜像自玩家对象 +0x25c；位5 清后回置＝identity）")

# ---------- 面①-D native 三体＋注册 ----------
lines.append("")
lines.append("== 面①-D native 三体＋注册站 ==")
check("n-reg-pref-name", cstr(0x6F967D28) == b"SetPlayerRacePreference" and u32(0x6F1EA27B) == 0x6F967D28 and u32(0x6F1EA280) == 0x6F1F62A0, "注册：名 0x6f967d28→体 0x6f1f62a0")
check("n-reg-sel-name", cstr(0x6F967D50) == b"SetPlayerRaceSelectable" and u32(0x6F1EA28F) == 0x6F967D50 and u32(0x6F1EA294) == 0x6F1F62D0, "注册：名 0x6f967d50→体 0x6f1f62d0")
check("n-pref-sig", cstr(0x6F967D0C) == b"(Hplayer;Hracepreference;)V" and cstr(0x6F967D40) == b"(Hplayer;B)V", "签名串")
check(
    "n-dw-refs",
    dword_refs(0x6F1F62A0) == [".text:0x6f1ea280"] and dword_refs(0x6F1F62D0) == [".text:0x6f1ea294"],
    "两体 dword 引用恰各 1＝注册站",
)

# ---------- 成员级锁位对／死码三通道 ----------
lines.append("")
lines.append("== 成员级锁位对 FUN_6f1f27d0 与死码三通道 ==")
dead_targets = [0x6F1F27D0, 0x6F1C8690, 0x6F286FC0]
dead_ok = True
for t in dead_targets:
    e8 = e8_callers(t)
    e9 = e8_callers(t, 0xE9)
    dw = dword_refs(t)
    lines.append("  0x%x E8=%d E9=%d dword=%d" % (t, len(e8), len(e9), len(dw)))
    dead_ok = dead_ok and e8 == [] and e9 == [] and dw == []
check("dead-3ch", dead_ok, "FUN_6f1f27d0／FUN_6f1c8690／FUN_6f286fc0 三通道（E8/E9/4 对齐 dword）零引用")
whole_ok = True
for t in dead_targets + [0x6F1F62D0, 0x6F2491F0]:
    hits = whole_image_ptrs(t)
    n_expected = 0 if t in dead_targets else 1
    whole_ok = whole_ok and len(hits) == n_expected
    lines.append("  全映像 LE32 反扫 0x%x: %d 处 %s" % (t, len(hits), " ".join(hits)))
check("dead-whole-image", whole_ok, "三体全映像（全节·非对齐）指针出现 0 次；对照 native 注册立即数／slot30 虚表槽各恰 1")

# ---------- slot30／slot15／世界启动／apply ----------
lines.append("")
lines.append("== 玩家对象 +0x25c 其余写站 ==")
pw_vt = 0x6F9716F4
col, sig, td, nm = rtti(pw_vt)
check("pw-vt-rtti", nm == b".?AVCPlayerWar3@@", "CPlayerWar3 vtable 0x6f9716f4 RTTI %r" % nm)
check("pw-vt-s15", u32(pw_vt + 0x3C) == 0x6F249400 and dword_refs(0x6F249400) == [".rdata:0x6f971730"], "slot15=FUN_6f249400（唯一引用＝虚表槽）")
check("pw-vt-s30", u32(pw_vt + 0x78) == 0x6F2491F0 and dword_refs(0x6F2491F0) == [".rdata:0x6f97176c"], "slot30=FUN_6f2491f0（唯一引用＝虚表槽）")
check(
    "s15-stream",
    0x6F2496CD + 5 + struct.unpack("<i", read_bytes(0x6F2496CE, 4))[0] == 0x6F04D4F0,
    "slot15 逐字段 call FUN_6f04d4f0（流读）后回填",
)
check("ws-caller", e8_callers(0x6F1CC390) == [0x6F1C813B], "世界启动体唯一 E8 caller 0x6f1c813b")
check("a-caller", e8_callers(0x6F282510) == [0x6F280B67], "apply FUN_6f282510 唯一 E8 caller 0x6f280b67")

# ---------- +0x25c 全域写站普查 ----------
lines.append("")
lines.append("== +0x25c 全域写站普查（disp32·含变址形·CC 界线性扫对齐） ==")
f25 = fieldscan(0x25C)
w25 = sorted(a for a, t, acc in f25 if acc in ("W", "RW") and aligned(a))
lines.append("对齐写站总数 %d（全 .text）" % len(w25))
band_player = [a for a in w25 if 0x6F1C0000 <= a < 0x6F250000]
band_lobby = [a for a in w25 if 0x6F280000 <= a < 0x6F290000]
lines.append("玩家/会话带 [0x6f1c0000,0x6f2500000): %s" % " ".join(hex(a) for a in band_player))
lines.append("大厅带 [0x6f280000,0x6f290000): %s" % " ".join(hex(a) for a in band_lobby))
check(
    "f25-player-band",
    band_player == [0x6F1C86A2, 0x6F1CC3C6, 0x6F1F27D9, 0x6F1F27E4, 0x6F1F4488, 0x6F1F62BE, 0x6F1F62E5, 0x6F1F62EE, 0x6F238915, 0x6F249217, 0x6F2496DA],
    "玩家带对齐写站恰 11（含他类 SetCineFilterDuration 站 0x6f1f4488）",
)
check(
    "f25-lobby-band",
    band_lobby == [0x6F2826F9, 0x6F285F20, 0x6F286FC6, 0x6F288E97, 0x6F28BC43, 0x6F28F506, 0x6F28F74F],
    "大厅带对齐写站恰 7（玩家域 2＝apply 0x6f2826f9＋死码 0x6f286fc6；余 5＝他类 UI 帧/面板类）",
)
check(
    "cine-native",
    cc_entry(0x6F1F4488) == 0x6F1F4470
    and dword_refs(0x6F1F4470) == [".text:0x6f1eeac4"]
    and cstr(0x6F96EC28) == b"SetCineFilterDuration",
    "0x6f1f4488∈FUN_6f1f4470（native SetCineFilterDuration·注册站 0x6f1eeac4·E-0328 在库·他类 +0x25c）",
)
check("ts-reset", read_bytes(0x6F285F20, 10).hex() == "c7815c020000ffffffff" and read_bytes(0x6F288E97, 10).hex() == "c7865c02000000000000", "他类两站原值 −1／0")

# ---------- UI 门 FUN_6f282960 Race 行 ----------
lines.append("")
lines.append("== UI 门 FUN_6f282960 Race 行 ==")
ujt = struct.unpack("<5I", read_bytes(0x6F282A98, 20))
check("u-jt", ujt == (0x6F282A27, 0x6F282A4B, 0x6F282A63, 0x6F282A67, 0x6F282A74), "五控件跳表 0x6f282a98（Race=下标 1→0x6f282a4b）")
check("u-cf-src", 0x6F2829C4 + 5 + struct.unpack("<i", read_bytes(0x6F2829C5, 4))[0] == 0x6F282AE0, "ebx←call FUN_6f282ae0（站 0x6f2829c4·自定义势力旗）")
check("u-gate-rel", 0x6F282A51 + 2 + 0x39 == 0x6F282A8C and 0x6F282A55 + 2 + 0x35 == 0x6F282A8C, "两 je 同落返 0 出口 0x6f282a8c")

# ---------- CPlayerSlot +0x188 带内写站 ----------
lines.append("")
lines.append("== CPlayerSlot +0x188 带内写站普查 [0x6f288000,0x6f2a0000) ==")
f188 = fieldscan(0x188)
w188 = sorted(a for a, t, acc in f188 if acc in ("W", "RW") and aligned(a) and 0x6F288000 <= a < 0x6F2A0000)
lines.append("带内对齐写站: %s" % " ".join(hex(a) for a in w188))
check(
    "f188-band",
    w188 == [0x6F288F4E, 0x6F289116, 0x6F28C6D6, 0x6F28FEB1, 0x6F29CD26],
    "带内对齐写站恰 5",
)
check("p188-ctor-rtti", rtti(0x6F979B94)[3] == b".?AVCPlayerSlot@@" and read_bytes(0x6F288F14, 6).hex() == "c706949b976f", "ctor FUN_6f288f00 站 0x6f288f14 装 vftable 0x6f979b94=.?AVCPlayerSlot@@")
check("p188-ts-ctor", read_bytes(0x6F2890B4, 6).hex() == "c706749e976f" and rtti(0x6F979E74)[3] == b".?AVCTeamSetup@@", "0x6f289116∈CTeamSetup ctor FUN_6f2890a0（站 0x6f2890b4 装 vftable 0x6f979e74）")
check("p188-ts-caller", e8_callers(0x6F28C6D0) == [0x6F2BD0C4] and cc_entry(0x6F2BD0C4) == 0x6F2BCD60, "FUN_6f28c6d0 唯一 caller∈屏 11 装载体 FUN_6f2bcd60")
check("p188-sel-c14", rtti(0x6F9792AC)[3] == b".?AVCOptionsMenu@@" and read_bytes(0x6F288E32, 6).hex() == "c706ac92976f", "0x6f288e97∈COptionsMenu ctor FUN_6f288df0（站 0x6f288e32 装 vftable 0x6f9792ac）")
check(
    "p188-0x28feb1",
    cc_entry(0x6F28FEB1) == 0x6F28FCF0
    and read_bytes(0x6F28FEA1, 5).hex() == "e8fa67e1ff"
    and 0x6F28FEA1 + 5 + struct.unpack("<i", read_bytes(0x6F28FEA2, 4))[0] == 0x6F0A66A0,
    "0x6f28feb1∈FUN_6f28fcf0：值←call FUN_6f0a66a0（站 0x6f28fea1）结果＝UI 帧域非 race",
)

# ---------- common.j 常量语料 ----------
lines.append("")
lines.append("== 语料：Scripts\\common.j（四档链首命中） ==")
commonj = None
for mpq in ("War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"):
    ar = MPQ.Arch(mpq, 0, os.path.join(CORPUS, mpq))
    data, err = ar.read_file(b"Scripts\\common.j")
    if data:
        commonj = (mpq, data)
        break
check("commonj-found", commonj is not None, "链 %s 命中" % (commonj[0] if commonj else "无"))
if commonj:
    mpq_name, data = commonj
    text = data.decode("latin-1")
    consts = dict((m.group(1), int(m.group(2))) for m in re.finditer(r"RACE_PREF_(\w+)\s*=\s*ConvertRacePref\((\d+)\)", text))
    lines.append("源 %s sha256 %s (%d B CRLF)" % (mpq_name, hashlib.sha256(data).hexdigest(), len(data)))
    lines.append("RACE_PREF 常量: %s" % " ".join("%s=%d" % (k, consts[k]) for k in sorted(consts, key=lambda k: consts[k])))
    check(
        "commonj-const",
        consts.get("USER_SELECTABLE") == 64 and consts.get("RANDOM") == 32 and consts.get("DEMON") == 16,
        "RACE_PREF_USER_SELECTABLE=64／RANDOM=32／DEMON=16",
    )

# ---------- w3i 样本玩家 race 字段 ----------
lines.append("")
lines.append("== 语料：w3i 玩家 race 字段（引擎转录 parse_w3i） ==")
SAMPLES = [
    ("custom-DotA683d", None, None),
    ("tft-melee-4p-LostTemple", "War3x.mpq", "(4)LostTemple.w3x"),
    ("tft-melee-8p-Battleground", "war3.mpq", "(8)Battleground.w3m"),
]
tmp = tempfile.mkdtemp(prefix="prefs_lockbit_ev_")
w3i_ok = True
for disp, mpq, inner in SAMPLES:
    arc = W3I.open_map(disp, mpq, inner, tmp)
    w3i = arc.read_file(b"war3map.w3i")[0]
    d = W3I.parse_w3i(w3i, 3)
    races = [p["c"] for p in d["players"]]
    flags = d["flags"]
    lines.append(
        "%s ver=%d flags=0x%x(bit6 0x40=%d bit5 0x20=%d) players=%d race c=%s bit6 置位数=%d"
        % (disp, d["version"], flags, (flags >> 6) & 1, (flags >> 5) & 1, len(races), races, sum(1 for r in races if r & 0x40))
    )
    w3i_ok = w3i_ok and len(races) == d["player_count"]
check("w3i-samples", w3i_ok, "三样本玩家表解析一致")

# ---------- 面② 屏 5 装载体四容器类属 ----------
lines.append("")
lines.append("== 面② 屏 5 装载体 FUN_6f2bfcd0 四容器类属 ==")
CONTAINERS = [
    ("+0x2e0", "MapListBox", 0x6F97BAD4, 0x6FB6916C, 0x6F2A4000, 0x6F2A404F, 0x6F288BC0, 0x6F288C00, 0x6F9785FC, b".?AVCMapList@@", 0x660, 0x6F97FBB0, b"CMapList.h"),
    ("+0x2e4", "TeamSetup", 0x6F97BA50, 0x6FB69124, 0x6F2A4520, 0x6F2A4576, 0x6F2890A0, 0x6F2890B4, 0x6F979E74, b".?AVCTeamSetup@@", 0x194, 0x6F982F28, b"CTeamSetup.h"),
    ("+0x2ec", "MapInfoPane", 0x6F97BAE0, 0x6FB6919C, 0x6F2A2740, 0x6F2A278F, 0x6F2A8090, 0x6F2A80A2, 0x6F97FD84, b".?AVCMapInfoPane@@", 0x3F4, 0x6F97FE90, b"CMapInfoPane.h"),
    ("+0x2f8", "AdvancedOptionsPane", 0x6F97BAEC, 0x6FB691B4, 0x6F2A4380, 0x6F2A43CF, 0x6F2A5EA0, 0x6F2A5EB2, 0x6F97CCA0, b".?AVCAdvancedOptionsPane@@", 0x1A0, 0x6F97CDB0, b"CAdvancedOptionsPane.h"),
]
for field, key, nva, rec, fac, ctor_site, ctor, vstore, vft, rname, asize, tag, hdr in CONTAINERS:
    check("f5-key-%s" % key, cstr(nva).decode("ascii") == key, "名键 0x%x=%r" % (nva, key))
    check(
        "f5-rec-%s" % key,
        u32(rec) == nva and u32(rec + 4) == fac and u32(rec + 8) == 0xFFFFFFFF,
        "注册表记录 0x%x={名,工厂 0x%x,−1}" % (rec, fac),
    )
    check("f5-rec-unique-%s" % key, [r for r in dword_refs(nva) if r.startswith(".data:") and u32(int(r.split(":")[1], 16) + 8) == 0xFFFFFFFF] == [".data:0x%x" % rec], ".data 记录唯一")
    check("f5-factory-ctor-%s" % key, ctor_site + 5 + struct.unpack("<i", read_bytes(ctor_site + 1, 4))[0] == ctor, "工厂 0x%x 站 0x%x→ctor 0x%x" % (fac, ctor_site, ctor))
    check("f5-vstore-%s" % key, read_bytes(vstore, 6) == b"\xc7\x06" + struct.pack("<I", vft), "ctor 站 0x%x mov [esi],0x%x" % (vstore, vft))
    col, sig, td, nm = rtti(vft)
    check("f5-rtti-%s" % key, nm == rname and sig == 0, "vftable 0x%x RTTI %r（COL 0x%x TD 0x%x）" % (vft, nm, col, td))
    fbody = read_bytes(fac, 0x60)
    alloc_calls = [fac + i for i in range(len(fbody) - 5) if fbody[i] == 0xE8 and fac + i + 5 + struct.unpack_from("<i", fbody, i + 1)[0] == 0x6F120628]
    check(
        "f5-alloc-%s" % key,
        b"\x68" + struct.pack("<I", asize) in fbody and b"\x68" + struct.pack("<I", tag) in fbody and len(alloc_calls) == 1,
        "工厂 alloc(0x%x) 标签 0x%x 站 0x%x" % (asize, tag, alloc_calls[0] if alloc_calls else 0),
    )
    check("f5-srctag-%s" % key, cstr(tag, 120).endswith(b"\\war3\\source\\glue\\" + hdr), "alloc 标签串尾 %r（源文件路径第三佐证）" % cstr(tag, 120)[-28:])
    lines.append("  %s %s → %r" % (field, key, nm.decode("ascii")))
check("f5-ps-key", cstr(0x6F979F80) == b"PlayerSlot" and u32(0x6FB69130) == 0x6F979F80 and u32(0x6FB69134) == 0x6F2A3AE0, "'PlayerSlot' 同形注册表记录 0x6fb69130")
check("f5-ps-ctor", 0x6F2A3B39 + 5 + struct.unpack("<i", read_bytes(0x6F2A3B3A, 4))[0] == 0x6F288F00, "工厂 0x6f2a3ae0→ctor FUN_6f288f00（CPlayerSlot）")
check("f5-ps-srctag", cstr(0x6F982ED8, 120).endswith(b"\\war3\\source\\glue\\CPlayerSlot.h"), "工厂 alloc 标签串尾 %r" % cstr(0x6F982ED8, 120)[-28:])

# ---------- 汇总 ----------
lines.append("")
lines.append("PASS %d FAIL %d" % (ok, bad))
text = "\n".join(lines) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("sha256 " + digest + "\n" + text)
    print("WROTE", SUMMARY)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
    sys.exit(1 if bad else 0)
elif "--check" in sys.argv:
    with open(SUMMARY, "rb") as f:
        old = f.read().decode("utf-8")
    want = "sha256 " + digest
    okc = old.split("\n")[0] == want
    print("CHECK", "PASS" if okc else "FAIL", want)
    sys.exit(0 if okc else 1)
else:
    print(text)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
