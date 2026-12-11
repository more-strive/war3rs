#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313u_splatstrip_ev8_static.py — E-0313 增补（SPLAT-STRIP-EV8）静态取证探针
（零桥 capstone 纯字节读＋活档直读＋REA 共享桥 raw 复读；零 emu、零 War3.exe、零运行期探针、零视觉判读）

世界渲染线 SPLAT-STRIP-EV8（w44 第72轮）纯取证窗·对象域。任务书①②③④＋⑥a/b/c 已由 SPLAT-STRIP-EV7
（第69轮 0b40b0d5）清账＝对账降级零重复取证（§1）；实体取证面＝EV7 §H1（八族 42 槽槽体逐体）＋§H5（表界
完整解读），并带出对象域构造链与 EV7 §H3 零浮点常量收窄：
  §0  目标身份（Game.dll sha256）
  §1  对账定谳锚（EV7 摘要身份＋PASS 行＋「377B」记法句在档）
  §2  八族表界完整解读（COL 锚定类名／表头 InstanceGenerator 三槽表／主表／表尾字符串块＋下一类表）
  §3  CRope 基表 41 槽与八族覆写矩阵
  §4  槽体全表（零桥体界 vs Ghidra 体界双通道对拍＋调用摘要）
  §5  常量类小体钉值（slot7 类型 ID／slot10 数值／slot34 记录索引字段／slot36 周期常量／slot35·37）
  §6  事件分派与生命周期（slot3 分派码／slot13 注销计数／slot41 注册码／slot42／X 结束体）
  §7  镜像对（slot14/15 子对象转发／slot18/19 存档序列化）与转储组成（slot17）
  §8  对象域（IG 三槽表语义／分配器静态实例／构造链／字段初值表）
  §9  零浮点常量 DAT_6fbb81d4/81d8 全操作数普查
  §10 记法裁定（GL slot13 154B／slot5 尾段 407B／4CC 'u3w+'／GL slot3 273B）
  §11 汇总
用法：
  python -I evidence/parsers/probe_e0313u_splatstrip_ev8_static.py [--write|--check]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313u-splatstrip-ev8-static.txt
         （确定性输出，双跑同哈希）。
  --check 复算并比对在档摘要 sha256（CHECK OK / MISMATCH）。
定界规则：函数体界沿在库 probe_e0250e_cells.Img.func_range（零桥），并以 REA procedure_info 的 Ghidra
体范围逐体对拍（Ghidra range.end 为含端＝起始＋total−1）。
"""
import hashlib
import json
import os
import re
import struct
import sys

import capstone as _cs
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL  # noqa: E402
from probe_e0250e_cells import Img  # noqa: E402  在库定界规则单源

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313u-splatstrip-ev8-static.txt")

# ── REA 共享桥 raw（job a–h 体级反编译＋体界；job i＝GL slot3/slot13 体界第三方确认） ──
RAW_PINS = {
    "out-20261211120142-e0313u-splatstrip-ev8-a-5wnu.json":
        "48da72d5f0217967ec8d892f349252bc7297b5d1aec8de3223bed8e68aa5d2b3",
    "out-20261211120149-e0313u-splatstrip-ev8-b-ug6s.json":
        "79207b2b7b7282de104d243d8204b7061c75be39f20808094426433ae21d55e3",
    "out-20261211120150-e0313u-splatstrip-ev8-c-cuda.json":
        "a725eb2c953e83dac39eacc2c6d8dafb0e2ad8c76b306d4b255c56d13cfda015",
    "out-20261211120151-e0313u-splatstrip-ev8-d-hxux.json":
        "46c86cc8725a10c1d8b9702b4861ce843a79dd061801fceef55388f483e4064e",
    "out-20261211120152-e0313u-splatstrip-ev8-e-6d78.json":
        "94be5d32f14c5b1326a56b94ebf5aedf36ead3cbd5dd0bd25879ddec548f6bf1",
    "out-20261211120649-e0313u-splatstrip-ev8-f-9f1u.json":
        "d05dce5edf580e96a38b70d2066e2809e30a568e66cf72756e394b03e67c7fc0",
    "out-20261211120650-e0313u-splatstrip-ev8-g-6ia6.json":
        "aabe5d2c6d70678b2afad74b81f52a6c6de9905e4e24916eff21e7c22399e852",
    "out-20261211120942-e0313u-splatstrip-ev8-h-jqnu.json":
        "3d91ee52c3bfb4cee9db029de4567995528cc6b14948e0e58d5055931a6ff6d0",
    "out-20261211121839-e0313u-splatstrip-ev8-i-40m2.json":
        "0a8f4d9227324c505d7f40811dd1cb0425331be6671f8690ccbceb72f957885a",
    "out-20261211123027-e0313u-splatstrip-ev8-j-yvyx.json":
        "a74febeef08cf554ee40ad6be8963567f8915f82ea0b24a339f000a0806cc008",
}
EV7_SUMMARY = ("e0313t-splatstrip-ev7-static.txt",
               "14e13b117317afa740eae8d2ad7d12c4c5cb9677c481d6f36e48acc40f0a55bb")
WSIM_SUMMARY = "e0231-wsimsub-ev-static.txt"

# ── 八族主表（COL 锚定基址＝主表首槽）与差异槽偏移 ─────────────────────────
HOSTS = [
    ("CEffectChainLightning", 0x6F9C91C8),
    ("CMissileSpiritLink", 0x6F9E338C),
    ("CMissileDrain", 0x6FA20328),
    ("CMissileForkedLightning", 0x6FA30E58),
    ("CMissileLightningAttack", 0x6FA3C034),
    ("CMissileManaBurn", 0x6FA3F0D0),
    ("CMissileManaFlare", 0x6FA3F1B8),
    ("CRopeBase", 0x6FA509AC),
]
HOST_BY_NAME = dict(HOSTS)
VARY_OFFS = [0x04, 0x0C, 0x1C, 0x28, 0x34, 0x38, 0x3C, 0x44, 0x48, 0x4C, 0x58,
             0x84, 0x88, 0x8C, 0x90, 0x9C, 0xA0, 0xA4]
MAIN_SLOTS = {"CMissileDrain": 43}
CROPE_VT = 0x6F9B618C                      # .?AVCRope@@ 基表（八族的直接基类）
IG_HEAD_DELTA = 0x10                       # 主表基址 − 表头 InstanceGenerator 三槽表基址

# ── 库内锚（只引不重证） ───────────────────────────────────────────────
FN_ALLOC = 0x6F04D150      # CDataAllocator::Allocate（E-0017/E-0055）
FN_FREE = 0x6F04D1F0       # 归还池（E-0017）
FN_FREE_ALL = 0x6F04D0F0   # 整池释放（E-0226）
FN_REGISTER = 0x6F043700   # 注册（E-0213）
FN_UNREGISTER = 0x6F0434F0  # 注销（E-0213）
FN_WRITE_DWORD = 0x6F04E1D0  # 写 dword（E-0210）
FN_READ_DWORD = 0x6F04D4F0   # 读 dword（E-0210）
FN_DUMP_INT = 0x6F039810   # IntMini 走查原语（E-0269/E-0278）
FN_DUMP_FLOAT = 0x6F03AC00  # FloatMini 走查原语（E-0278）
FN_DUMP_REF = 0x6F043FF0   # RefMini 转储器（本窗 raw f：串 "[RefMini]"/"    t[%u] b[%u]"）
FN_RESOLVE_HANDLE = 0x6F044150  # 句柄对→对象（E-0250/E-0253 在档）
FN_DUAL_RESOLVE = 0x6F037350    # 双表解析器（E-0248/E-0250G/WSIM R232）
FN_STORE_VERSION = 0x6F2F20E0   # store 存档版本号（E-0319）
FN_INSTALL = 0x6F76F5A0    # 安装体（EV2 §E／EV7 §A）
FN_CROPE_CTOR = 0x6F48E4F0
FN_LIGHTNING_REMOVE = 0x6F76F000  # 取管理器→FUN_6f87a930（X 结束体所调）
FN_BASE_SLOT10 = 0x6F0384F0  # CAgent slot10 空体 return 0（E-0178 §H2）
VT_AGENT_TIMER = 0x6F95254C  # .?AVCAgentTimer@@（E-0231/E-0278/E-0310）
TAG_AGENT_BASE = 0x2B61676C  # 'lga+'（CAgentBaseAbs 族类型标签，E-0197 等）
DAT_ZERO_A = 0x6FBB81D4
DAT_ZERO_B = 0x6FBB81D8
DAT_PERIOD = 0x6FB593BC    # slot36 周期常量源

# ── 记法裁定对象 ──────────────────────────────────────────────────────
GL_SLOT13 = (0x6F0E7440, 0x6F0E74DA)      # [440,74da) 154B（EV6 §D／EV7 §E）
GL_SLOT3_BEGIN = 0x6F0E74E0
GL_SLOT3_END_TRUE = 0x6F0E75F1            # 本窗定谳（含端 range.end 0x6f0e75f0＋1）
STRIP_TAIL = (0x6F87ADA8, 0x6F87AF3F)     # 407B（EV7 §F）
TAG_UNIT_DWORD = 0x2B773375               # 4CC 'u3w+'（EV7 §G）


# ══════════════════════ 零桥原语 ══════════════════════
FAMILY_CTOR = {  # (形, ctor, 创建包装体, 分配器静态实例)
    "CEffectChainLightning": ("A", 0x6F48D740, None, 0x6FBE82FC),
    "CMissileSpiritLink": ("B", 0x6F48E4F0, 0x6F4F6F10, 0x6FBE8F0C),
    "CMissileDrain": ("A", 0x6F59DCE0, None, 0x6FBEAB44),
    "CMissileForkedLightning": ("B", 0x6F48E4F0, 0x6F5C4D30, 0x6FBEB3B8),
    "CMissileLightningAttack": ("A", 0x6F5FBCA0, None, 0x6FBEB9F0),
    "CMissileManaBurn": ("A", 0x6F5FBD40, None, 0x6FBEBB74),
    "CMissileManaFlare": ("A", 0x6F5FBE40, None, 0x6FBEBB8C),
    "CRopeBase": ("A", 0x6F6AE660, None, 0x6FBED2D4),
}

def u32(img, va):
    return img.words(va, 1)[0]


def cstr(img, va, maxlen=160):
    off = img.va2off(va)
    if off is None:
        return None
    raw = img.data[off: off + maxlen]
    z = raw.find(b"\0")
    if z < 0:
        return None
    return raw[:z]


def parse_col(img, col):
    """MSVC x86 RTTI 完整对象定位器：本二进制 pSelf 恒 0（非自身 VA）。"""
    if col is None or img.va2off(col) is None:
        return None
    sig, off, cd, ptd, pcd, pself = img.words(col, 6)
    if sig != 0 or pself not in (0, col) or img.va2off(ptd + 8) is None:
        return None
    nm = cstr(img, ptd + 8, 200)
    if nm is None or not nm.startswith(b".?A"):
        return None
    return dict(col=col, offset=off, cd=cd, td=ptd, chd=pcd, name=nm.decode("ascii", "replace"))


def vft_class(img, vft):
    r = parse_col(img, u32(img, vft - 4))
    return r["name"] if r else None


def class_chain(img, vft):
    """CHD→基类数组→BCD：[(类名, numContainedBases, mdisp, pdisp, vdisp, attributes, pClassDescriptor 可映射)]。
    BCD＝{TD,ncb,mdisp,pdisp,vdisp,attr[,pClassDescriptor]}（attr&0x40 时第 7 dword）。"""
    r = parse_col(img, u32(img, vft - 4))
    if not r:
        return None
    chd = r["chd"]
    arr = u32(img, chd + 0x0C)
    nb = u32(img, chd + 0x08)
    out = []
    for i in range(min(nb, 32)):
        bcd = u32(img, arr + 4 * i)
        td, ncb, mdisp, pdisp, vdisp, attr = img.words(bcd, 6)
        pchd = (attr & 0x40) != 0 and img.va2off(u32(img, bcd + 0x18)) is not None
        out.append((cstr(img, td + 8, 120).decode("ascii", "replace"), ncb, mdisp, pdisp, vdisp, attr, pchd))
    return out


def code_table_len(img, vft, limit=400):
    n = 0
    while n < limit:
        w = u32(img, vft + 4 * n)
        if not img.in_text(w) or (w & 1):
            break
        n += 1
    return n


def is_col_va(img, va):
    return parse_col(img, va) is not None


def tail_walk(img, tail):
    """主表末槽之后：C 字符串字面量块（含 NUL 对齐填充）与 COL 锚定 vftable 交替，收满两张表即止。"""
    out = dict(strings=[], pad=0, vfts=[], stop=None, end=None)
    cur = tail
    for _ in range(256):
        off = img.va2off(cur)
        if (cur & 3) == 0 and is_col_va(img, u32(img, cur)):
            col = u32(img, cur)
            vft = cur + 4
            n = code_table_len(img, vft)
            out["vfts"].append(dict(col=col, name=vft_class(img, vft), vft=vft, n=n,
                                    slots=[u32(img, vft + 4 * i) for i in range(min(n, 3))]))
            cur = vft + 4 * n
            if len(out["vfts"]) >= 2:
                out["stop"] = "two-vfts"
                break
            continue
        if off is not None and 0x20 <= img.data[off] < 0x7F:
            s = cstr(img, cur, 256)
            if s is None or not all(0x20 <= b < 0x7F for b in s):
                out["stop"] = "bad-string@%#x" % cur
                break
            out["strings"].append((cur, s.decode("ascii")))
            cur += len(s) + 1
            while (cur & 3) and img.data[img.va2off(cur)] == 0:
                cur += 1
                out["pad"] += 1
            continue
        out["stop"] = "other@%#x" % cur
        break
    out["end"] = cur
    return out


def body_insns(img, va):
    """零桥函数体：func_range 体界内的指令（detail）。"""
    end = img.off2va(img.func_range(va)[0])
    out = []
    for g in img.iter_func(va, 20000):
        if g.address >= end:
            break
        out.append(g)
    return end - va, out


def direct_target(ins):
    if ins.mnemonic in ("call", "jmp") and re.fullmatch(r"0x[0-9a-f]+", ins.op_str):
        return int(ins.op_str, 16)
    return None


def thunk_final(img, t, depth=3):
    """E9 尾跳链解析：返回 (最终目标, 跳数)。"""
    hops = 0
    while hops < depth:
        off = img.va2off(t)
        if off is None or img.data[off] != 0xE9:
            break
        t = t + 5 + struct.unpack_from("<i", img.data, off + 1)[0]
        hops += 1
    return t, hops


def call_seq(img, insns):
    """有序调用摘要：'call/jmp 目标[→尾跳终点]'／间接形／导入名。"""
    out = []
    for g in insns:
        if g.mnemonic not in ("call", "jmp"):
            continue
        t = direct_target(g)
        if t is not None:
            fin, hops = thunk_final(img, t)
            out.append("%s %#x%s" % (g.mnemonic, t, ("→%#x" % fin) if hops else ""))
        else:
            out.append("%s %s" % (g.mnemonic, img.call_target(g)))
    return out


def vcall_slots(insns):
    """间接虚调用 `call [reg+disp]` 的槽偏移序列（disp÷4＝槽号）。"""
    out = []
    for g in insns:
        if g.mnemonic == "call" and g.op_str.startswith("dword ptr ["):
            for op in g.operands:
                if op.type == X86_OP_MEM and op.mem.base != 0 and op.mem.index == 0 and op.mem.disp > 0:
                    out.append(op.mem.disp)
    return out


def imm_hits(insns, lo, hi):
    """指令操作数里落在 [lo,hi) 的立即数（事件码普查）。"""
    out = []
    for g in insns:
        for op in g.operands:
            if op.type == X86_OP_IMM and lo <= (op.imm & 0xFFFFFFFF) < hi:
                out.append((op.imm & 0xFFFFFFFF, g.address, g.mnemonic))
    return out


def n_calls_to(insns, target):
    return sum(1 for g in insns if g.mnemonic == "call" and direct_target(g) == target)


def field_init_kind(img, v):
    cls = vft_class(img, v) if img.va2off(v) is not None else None
    if cls and cls.startswith(".?AV"):
        return "vftable:" + cls
    if v == 0xFFFFFFFF:
        return "sentinel-1"
    if v == 0:
        return "zero"
    if v == DAT_ZERO_A:
        return "floatzero(%#x)" % DAT_ZERO_A
    return "const:%#x" % v


def field_init_table(img, insns, base_reg_name=None):
    """构造体字段初值表 → [(disp, 值, 类别)]：`mov dword ptr [reg+disp], imm32`（立即数直写）与
    `mov REG,[abs]`→`mov [reg+disp], REG`（经寄存器的全局装载写，类别前缀 mem:）；排除栈基址。
    类别＝vftable:<类名>／sentinel-1／zero／floatzero／const。写目标按操作数位置判定。"""
    out, loaded = [], {}
    for g in insns:
        if g.mnemonic != "mov" or len(g.operands) != 2:
            continue
        d, s = g.operands
        if d.type == X86_OP_REG and s.type == X86_OP_MEM and s.mem.base == 0 and s.mem.index == 0 and s.size == 4:
            loaded[d.reg] = s.mem.disp & 0xFFFFFFFF
            continue
        if d.type != X86_OP_MEM or d.mem.index != 0 or d.size != 4 or d.mem.base == 0 or d.mem.segment != 0:
            continue
        if img.md.reg_name(d.mem.base) in ("ebp", "esp"):
            continue
        disp = d.mem.disp & 0xFFFFFFFF
        if s.type == X86_OP_IMM:
            v = s.imm & 0xFFFFFFFF
            out.append((disp, v, field_init_kind(img, v)))
        elif s.type == X86_OP_REG and s.reg in loaded:
            v = loaded[s.reg]
            out.append((disp, v, "mem:" + field_init_kind(img, v)))
    return out


def operand_hits(ins, target):
    """指令内以绝对地址引用 target 的操作数（imm32 或无基址 disp32）。"""
    return [op for op in ins.operands
            if (op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == target)
            or (op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and (op.mem.disp & 0xFFFFFFFF) == target)]


READ_ONLY_OP0 = ("cmp", "test", "ucomi", "comi", "bt", "fld", "fcom", "fucom", "fild", "fbld",
                 "prefetch", "push", "call", "jmp", "lea", "nop", "sahf", "ver", "bound")


def is_mem_write(ins, op_index):
    """内存操作数是否为写目标：按操作数位置与指令类判定，不取 capstone 访问标志
    （capstone 5 对 fstp/movq 的目的操作数误报只读——本窗实测）。首操作数为内存且指令类
    不属只读族即写；非首操作数的内存操作数仅在 RMW 指令（xchg/cmpxchg 等）视为写。"""
    if ins.mnemonic.split(".")[0] in READ_ONLY_OP0 or ins.mnemonic.startswith("l") and ins.mnemonic[:3] in ("lea", "lds", "les", "lss", "lfs", "lgs"):
        return False
    if op_index == 0:
        return ins.operands[0].type == X86_OP_MEM
    return ins.mnemonic.split(".")[0] in ("xchg", "cmpxchg", "cmpxchg8b", "xadd")


def decode_at(img, va):
    off = img.va2off(va)
    if off is None:
        return None
    for ins in img.mdd.disasm(img.data[off: off + 16], va):
        return ins
    return None


def xref_census(img, refs, target):
    """Ghidra xrefs（引用站地址平表）逐站解码分类：value_read／compare／addr_of／write
    ＋传播引用站（引用挂在间址读/传址指令上，非操作数形）细分。"""
    k = dict(value_read=0, compare=0, addr_of=0, write=0, other=0,
             prop_read=0, prop_push=0, prop_spill=0, prop_write=0, prop_other=0)
    for va in refs:
        ins = decode_at(img, va)
        if ins is None:
            k["other"] += 1
            continue
        hit = operand_hits(ins, target)
        if hit:
            idx = [i for i, op in enumerate(ins.operands) if op in hit]
            if any(op.type == X86_OP_MEM and is_mem_write(ins, i) for i, op in enumerate(ins.operands) if op in hit):
                k["write"] += 1
            elif any(x in ins.mnemonic for x in ("cmp", "test", "ucom", "comis", "fcom", "ftst")):
                k["compare"] += 1
            elif ins.mnemonic in ("push", "lea", "call", "jmp") or hit[0].type == X86_OP_IMM:
                k["addr_of"] += 1
            elif any(op.type == X86_OP_MEM for op in hit):
                k["value_read"] += 1
            else:
                k["other"] += 1
            continue
        mem = [op for op in ins.operands if op.type == X86_OP_MEM and op.mem.base != 0 and op.mem.index == 0 and op.mem.disp == 0]
        if mem and is_mem_write(ins, 0):
            k["prop_write"] += 1
        elif mem:
            k["prop_read"] += 1
        elif ins.mnemonic == "push":
            k["prop_push"] += 1
        elif ins.mnemonic == "mov" and ins.operands[0].type == X86_OP_MEM and img.md.reg_name(ins.operands[0].mem.base) in ("ebp", "esp"):
            k["prop_spill"] += 1
        else:
            k["prop_other"] += 1
    return k


def byte_write_bound(img, target):
    """字节级直接写指令型普查（第二通道）：target 的 LE 字节在 .text 的命中数，以及以绝对地址为
    目的操作数的显式写/RMW 指令型字节模式计数（mov[abs],imm／mov[abs],eax／mov[abs],r／
    movss[abs]／rmw imm 组 81·83／inc·dec·ff 组／x87 存储组 fst·fstp·fist）。回溯任意对齐的解码会把
    movss 读误读成 adc [abs]（f3 0f 10 05 → 10 05），故不取「任意解码写界」。"""
    pat = struct.pack("<I", target)
    data = img.data
    n, i = 0, data.find(pat, img.traw)
    while i >= 0:
        if img.traw <= i < img.traw + img.tn:
            n += 1
        i = data.find(pat, i + 1)
    rm = (0x05, 0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D)
    forms = dict(mov_abs_imm=data.count(b"\xc7\x05" + pat), mov_abs_eax=data.count(b"\xa3" + pat),
                 mov_abs_reg=sum(data.count(bytes([0x89, m]) + pat) for m in (0x0D, 0x15, 0x1D, 0x25, 0x2D, 0x35, 0x3D)),
                 movss_abs=data.count(b"\xf3\x0f\x11\x0d" + pat) + data.count(b"\xf3\x0f\x11\x05" + pat),
                 rmw_imm=sum(data.count(bytes([op, m]) + pat) for op in (0x81, 0x83) for m in rm),
                 incdec_ff=sum(data.count(bytes([0xFF, m]) + pat) for m in rm),
                 x87_store=data.count(b"\xd9\x15" + pat) + data.count(b"\xd9\x1d" + pat)
                 + data.count(b"\xdf\x15" + pat) + data.count(b"\xdf\x1d" + pat) + data.count(b"\xdd\x0d" + pat))
    return dict(hits=n, write_forms=sum(forms.values()), **forms)


def reg_forward_write_scan(img, refs, target):
    """前向数据流排查：`mov REG, offset target` 之后、REG 被重写/被 call 破坏/函数结束前，
    是否出现以 REG 为基址的写操作数（按操作数位置判定写）。返回 (mov 站数, 回写站列表)。"""
    sites, flagged = 0, []
    for va in refs:
        ins = decode_at(img, va)
        if ins is None or ins.mnemonic != "mov" or len(ins.operands) != 2 or ins.operands[0].type != X86_OP_REG:
            continue
        src = ins.operands[1]
        if src.type != X86_OP_IMM or (src.imm & 0xFFFFFFFF) != target:
            continue
        sites += 1
        reg = ins.operands[0].reg
        p = img.va2off(va) + ins.size
        for _ in range(400):
            i2 = decode_at(img, img.off2va(p))
            if i2 is None:
                break
            for oi, op in enumerate(i2.operands):
                if op.type == X86_OP_MEM and op.mem.base == reg and op.mem.index == 0 and is_mem_write(i2, oi):
                    flagged.append((va, i2.address))
            if i2.mnemonic in ("ret", "jmp"):
                break
            if i2.mnemonic not in ("cmp", "test", "push") and i2.operands and i2.operands[0].type == X86_OP_REG \
                    and i2.operands[0].reg == reg:
                break
            if i2.mnemonic == "call" and img.md.reg_name(reg) in ("eax", "ecx", "edx"):
                break
            p += i2.size
    return sites, flagged


def linear_coverage(img, begin, limit=0x400):
    """自 begin 线性反汇编到函数末（分支目标延展规则；ret/jmp 后无函数内目标即止）：
    (end, 指令数)。"""
    off = img.va2off(begin)
    code = img.data[off: off + limit]
    max_br = begin
    n = 0
    last = begin
    for ins in img.md.disasm(code, begin):
        n += 1
        last = ins.address + ins.size
        t = int(ins.op_str, 16) if ins.mnemonic[0] == "j" and re.fullmatch(r"0x[0-9a-f]+", ins.op_str) else None
        if t is not None and begin <= t < begin + limit and t > max_br:
            max_br = t
        nxt = last - begin
        if ins.mnemonic in ("ret", "jmp") and last > max_br:
            break
    return last, n


# ══════════════════════ REA raw 复读 ══════════════════════
CALL_RE = re.compile(r"(Ordinal_\d+|FUN_[0-9a-f]{8}|\(\*\s*\(code\s*\*\)\s*\(\*\s*\w+\s*\+\s*0x[0-9a-f]+\)\)|"
                     r"\(\*\s*\(code\s*\*\)\s*\*\*?\s*\w+\)|\(\*code \*\)\[_A-Za-z0-9]+ \+ 0x[0-9a-f]+\])")


def load_raw():
    dec, pinfo, xref = {}, {}, {}
    for fn, sha in sorted(RAW_PINS.items()):
        p = os.path.join(ROOT, "evidence", "raw", fn)
        data = open(p, "rb").read()
        if hashlib.sha256(data).hexdigest() != sha:
            continue
        d = json.loads(data.decode("utf-8"))
        for r in d["results"]:
            call = r["call"]
            try:
                j = json.loads(r["result"]["content"][0]["text"])
            except Exception:
                continue
            nr = j.get("normalized_result")
            if call["tool"] == "batch_decompile":
                for it in (nr or {}).get("items", []):
                    dec[int(it["address"], 16)] = it
            elif call["tool"] == "xrefs" and isinstance(nr, list):
                xref[int(call["args"]["address"], 16)] = [int(a, 16) for a in nr]
            elif call["tool"] == "procedure_info" and isinstance(nr, dict) and nr.get("entrypoint"):
                ranges = [(int(x["start"], 16), int(x["end"], 16)) for x in (nr.get("body") or {}).get("ranges") or []]
                pinfo[int(call["args"]["procedure"], 16)] = dict(
                    entry=int(nr["entrypoint"], 16), ranges=ranges, total=(nr.get("body") or {}).get("total_bytes"),
                    thunk=bool((nr.get("classification") or {}).get("thunk")))
    return dec, pinfo, xref


def pseudo_calls(pseudocode):
    out = []
    for m in CALL_RE.finditer(pseudocode or ""):
        v = re.sub(r"\s+", "", m.group(1))
        if not out or out[-1] != v:
            out.append(v)
    return out[1:] if out else out   # 首项＝函数自身签名名


def strings_in(pseudocode):
    return sorted(set(re.findall(r'"[^"\n]{1,60}"', pseudocode or "")))


def gh_body(pinfo, va):
    """Ghidra 体范围（含端→开区间）：(start, end_exclusive, nranges)。"""
    p = pinfo.get(va)
    if not p or not p["ranges"]:
        return None
    return min(a for a, _ in p["ranges"]), max(b for _, b in p["ranges"]) + 1, len(p["ranges"])


def build(img, dec, pinfo, xref):
    lines, checks = [], []

    def note(s=""):
        lines.append(s)

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))
        return bool(cond)

    # ══ §0 身份 ══
    note("=" * 72)
    note("E-0313 增补（SPLAT-STRIP-EV8）静态取证摘要 — 世界渲染线 w44 第72轮")
    note("探针 probe_e0313u_splatstrip_ev8_static.py（零桥 capstone＋活档直读＋REA 共享桥 raw 复读）")
    note("=" * 72)
    ok = img.sha256 == EXPECTED_GAME_SHA256
    chk("f0.game_sha256", ok, img.sha256)
    note("")
    note("§0 目标身份")
    note(f"    Game.dll sha256 = {img.sha256}")
    note(f"    expected        = {EXPECTED_GAME_SHA256}  {'OK' if ok else 'MISMATCH'}")
    nraw_ok = sum(1 for fn, sha in RAW_PINS.items()
                  if hashlib.sha256(open(os.path.join(ROOT, "evidence", "raw", fn), "rb").read()).hexdigest() == sha)
    chk("f0.raw_pins", nraw_ok == len(RAW_PINS), f"{nraw_ok}/{len(RAW_PINS)}")
    note(f"    REA raw {len(RAW_PINS)} 件 sha256 全对合（job a–h＝体级反编译＋Ghidra 体界；job i＝GL slot3/slot13/D3d slot3 体界；")
    note("      job j＝零浮点常量 xrefs＋快路站字节）")
    note(f"    反编译条目 {len(dec)}／procedure_info {len(pinfo)}")

    # ══ §1 对账定谳锚 ══
    note("")
    note("§1 对账定谳锚（任务书①②③④＋⑥a/b/c＝EV7 已清账，零重复取证）")
    ev7 = open(os.path.join(ROOT, "evidence", "summaries", EV7_SUMMARY[0]), "rb").read()
    sha7 = hashlib.sha256(ev7).hexdigest()
    chk("f1.ev7_summary_sha", sha7 == EV7_SUMMARY[1], sha7)
    t7 = ev7.decode("utf-8")
    chk("f1.ev7_pass_line", "PASS 211/211" in t7, "")
    chk("f1.ev7_377B_literal", t7.count("377B") == 3, str(t7.count("377B")))
    chk("f1.ev7_endpoints_literal", "0x6f0e74e0..0x6f0e75f0" in t7, "")
    note(f"    EV7 摘要 {EV7_SUMMARY[0]} sha256={sha7[:16]}…{sha7[-6:]}（PASS 211/211）＝在档身份锚")
    note("    ①FUN_6f6b2b50＋②FUN_6f76f5a0（EV7 §A）／③CAgentBaseAbs+0x54（§B）／④FUN_6f66edb0（§C）")
    note("    ／⑥a slot13 154B（§E）／⑥b slot5 尾段 407B（§F）／⑥c 4CC 'u3w+'（§G）＝EV7 七节 A–G 全清，")
    note("    W7（e60efc39）落码、W8（b556794b）对账——本窗按任务书「已被清账的项降级登记」条款零重复取证。")
    note(f"    EV7 摘要内「377B」字面量出现 {t7.count('377B')} 处（§5.3 标题、体形句与汇总⑥）＝本窗 §10 裁定对象。")

    # ══ §2 八族表界完整解读 ══
    note("")
    note("§2 八族表界完整解读（COL 锚定主表基址／表头 InstanceGenerator 三槽表／表尾）")
    note("  §2.1 RTTI 结构口径（本窗定谳，机械可复核）")
    note("    COL＝{sig=0, offset, cdOffset, pTypeDescriptor, pClassDescriptor, pSelf}；本二进制 pSelf 恒 0（非自身 VA）。")
    note("    CHD＝{sig, attributes, numBaseClasses, pBaseClassArray(指针)}；BCD＝{TD, numContainedBases, mdisp, pdisp, vdisp,")
    note("    attributes}（6 dword；attributes&0x40 时第 7 dword＝pClassDescriptor）。单一非虚继承链上 BCD 形＝")
    note("    {mdisp=0, pdisp=−1, vdisp=0, attributes=0x40, pClassDescriptor 可映射}（逐族逐基断言）。")
    sig_col = parse_col(img, u32(img, HOSTS[0][1] - 4))
    chk("f2.col_pself_zero", sig_col is not None and u32(img, sig_col["col"] + 0x14) == 0, "")
    fam = {}
    for name, base in HOSTS:
        n = code_table_len(img, base)
        cls = vft_class(img, base)
        igv = base - IG_HEAD_DELTA
        igcls = vft_class(img, igv)
        ign = code_table_len(img, igv)
        chain = class_chain(img, base)
        tw = tail_walk(img, base + 4 * n)
        fam[name] = dict(base=base, n=n, cls=cls, col=u32(img, base - 4), igv=igv, igcls=igcls, ign=ign,
                         igslots=[u32(img, igv + 4 * i) for i in range(ign)], chain=chain, tail=tw,
                         slots=[u32(img, base + 4 * i) for i in range(n)])
        chk(f"f2.{name}.class", cls == ".?AV" + name + "@@", str(cls))
        chk(f"f2.{name}.slots", n == MAIN_SLOTS.get(name, 42), str(n))
        chk(f"f2.{name}.ig_class", igcls == ".?AV?$InstanceGenerator@V" + name + "@@@@", str(igcls))
        chk(f"f2.{name}.ig_slots3", ign == 3, str(ign))
        chk(f"f2.{name}.ig_adjacent", igv + 4 * ign == base - 4, "IG 末槽止于主表 COL 指针")
        names = [c[0] for c in chain] if chain else []
        want = [".?AV" + name + "@@", ".?AVCRope@@", ".?AVCAgentWar3@@", ".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"]
        chk(f"f2.{name}.chain", names == want, str(names))
        if chain:
            chk(f"f2.{name}.ncb_desc", [c[1] for c in chain] == list(range(len(chain) - 1, -1, -1)), str([c[1] for c in chain]))
            chk(f"f2.{name}.mdisp_zero", all(c[2] == 0 for c in chain), str([c[2] for c in chain]))
            chk(f"f2.{name}.bcd_form", all(c[3] == 0xFFFFFFFF and c[4] == 0 and c[5] == 0x40 and c[6] for c in chain),
                str([(hex(c[3]), c[4], hex(c[5]), c[6]) for c in chain]))
        chk(f"f2.{name}.tail_two_vfts", len(tw["vfts"]) == 2 and tw["stop"] == "two-vfts", str(tw["stop"]))
    note("  §2.2 逐族结构（主表＝COL 指针后首槽起；表头 IG 表＝主表基址−0x10 的三槽表）")
    for name, base in HOSTS:
        f = fam[name]
        tw = f["tail"]
        note(f"    {name}: COL={f['col']:#x} 主表={f['base']:#x} 槽数={f['n']}（+0x00..+{4*(f['n']-1):#x}）")
        note(f"      继承链 {' → '.join(c[0] for c in f['chain'])}（numContainedBases {f['chain'][0][1]}..0，mdisp 全 0）")
        note(f"      表头 IG 表 {f['igv']:#x}〔COL {u32(img, f['igv'] - 4):#x}＝{f['igcls']}〕槽 → " +
             " / ".join("%#x" % s for s in f["igslots"]) + f"；三槽占 [{f['igv']:#x},{f['igv'] + 12:#x})，其后即主表 COL 指针位 {f['base'] - 4:#x}")
        strs = "／".join("%#x \"%s\"" % (a, s) for a, s in tw["strings"]) or "（无）"
        note(f"      表尾自 {f['base'] + 4 * f['n']:#x}：字符串块 {strs}（NUL 对齐填充 {tw['pad']} B）")
        for v in tw["vfts"]:
            extra = "" if v["n"] <= 3 else "（连续码指针计数）"
            note(f"        vftable COL={v['col']:#x} {v['name']} 基址={v['vft']:#x} 槽数={v['n']}{extra} 首槽={v['slots'][0]:#x}")
    note("  §2.3 表尾形态分类与「ASCII 字符串区」真身")
    EXPECT_TAIL = {
        "CEffectChainLightning": ([], [(".?AV?$InstanceGenerator@VCMissileChainLightning@@@@", 3), (".?AVCMissileChainLightning@@", 50)]),
        "CMissileSpiritLink": ([], [(".?AV?$InstanceGenerator@VCBuffSpiritLink@@@@", 3), (".?AVCBuffSpiritLink@@", 216)]),
        "CMissileDrain": ([], [(".?AV?$InstanceGenerator@VCBuffDrainBonus@@@@", 3), (".?AVCBuffDrainBonus@@", 215)]),
        "CMissileForkedLightning": (["CAbilityForkedLightning", "CMissileForkedLightning"],
                                    [(".?AV?$InstanceGenerator@VCBuffFrostArmor@@@@", 3), (".?AVCBuffFrostArmor@@", 215)]),
        "CMissileLightningAttack": (["CAbilityLightningAttack", "CMissileLightningAttack", "CBuffLightningShieldAoe",
                                     "CBuffLightningShield", "CAbilityLightningShield"],
                                    [(".?AV?$InstanceGenerator@VCAbilityLocustSwarm@@@@", 3), (".?AVCAbilityLocustSwarm@@", 267)]),
        "CMissileManaBurn": (["CAbilityManaBurn", "CMissileManaBurn", "-%d"],
                             [(".?AV?$InstanceGenerator@VCMissileManaFlare@@@@", 3), (".?AVCMissileManaFlare@@", 42)]),
        "CMissileManaFlare": ([], [(".?AV?$InstanceGenerator@VCBuffManaFlareAoe@@@@", 3), (".?AVCBuffManaFlareAoe@@", 215)]),
        "CRopeBase": (["CRope", "CRopeBase"], [(".?AV?$InstanceGenerator@VCDelayedAreaDamage@@@@", 3), (".?AVCDelayedAreaDamage@@", 30)]),
    }
    for name, _ in HOSTS:
        tw = fam[name]["tail"]
        got = ([s for _, s in tw["strings"]], [(v["name"], v["n"]) for v in tw["vfts"]])
        chk(f"f2.{name}.tail_shape", got == EXPECT_TAIL[name], str(got))
    note("    ⇒ 表尾不是「辅表」，是 .rdata 的相邻排布：〔可选 C 字符串字面量块〕→〔下一类的 InstanceGenerator 三槽表〕")
    note("      →〔下一类主表〕。八族表尾 IG 表均恰 3 槽；下一类主表的连续码指针计数见上（邻类，非本族范围，只登记不解读）。")
    note("      字符串块＝零结尾 ASCII 字面量＋NUL 对齐填充（4 族有：Forked 2 串／LightningAttack 5 串／ManaBurn 3 串含格式串")
    note("      \"-%d\"／CRopeBase 2 串）；其中 \"C<族名>\" 串正是该族 slot22 类型名 getter 的返回字面量（§5.5）。")
    n_cls_lit = sum(1 for name, _ in HOSTS for a, s in fam[name]["tail"]["strings"] if s == name)
    chk("f2.tail_classname_literals", n_cls_lit == 4, str(n_cls_lit))   # Forked／LightningAttack／ManaBurn／CRopeBase
    # 跨档槽号换算注记：WSIM-EV 普查行以 IG 表基址为 vft，+0x44/+0x48/+0x4c 落到主表 +0x34/+0x38/+0x3c
    wsim = open(os.path.join(ROOT, "evidence", "summaries", WSIM_SUMMARY), "rb").read().decode("utf-8", "replace")
    skew_rows = 0
    for name, _ in HOSTS:
        igv = fam[name]["igv"]
        pat = re.compile(r"\?AV\?\$InstanceGenerator@V%s@@@@\s+vft=%#x s17\(\+44\)=0x%x" % (re.escape(name), igv, u32(img, fam[name]["base"] + 0x34)))
        if pat.search(wsim):
            skew_rows += 1
    chk("f2.wsim_census_skew_rows", skew_rows == 8, str(skew_rows))
    chk("f2.wsim_skew_is_0x10", all(u32(img, fam[n]["igv"] + 0x44) == u32(img, fam[n]["base"] + 0x34) for n, _ in HOSTS), "")
    note("    ⇒ 跨档槽号换算注记：e0231-wsimsub-ev-static 普查行以 InstanceGenerator 三槽表基址记 vft，")
    note("      其 s17/s18/s19（+0x44/+0x48/+0x4c）实读落在本档主表 +0x34/+0x38/+0x3c＝slot13/14/15（槽号偏 +4）；")
    note(f"      机械核对 {skew_rows} 行（八族全数）成立；e0231 已自注「generator 小表跨界读」，两档以本换算互指。")

    # ══ §3 CRope 基表与覆写矩阵 ══
    note("")
    note("§3 CRope 基表与八族覆写矩阵")
    cn = code_table_len(img, CROPE_VT)
    ccls = vft_class(img, CROPE_VT)
    cchain = class_chain(img, CROPE_VT)
    chk("f3.crope_class", ccls == ".?AVCRope@@", str(ccls))
    chk("f3.crope_slots", cn == 41, str(cn))
    chk("f3.crope_chain", [c[0] for c in cchain] == [".?AVCRope@@", ".?AVCAgentWar3@@", ".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"],
        str([c[0] for c in cchain]))
    crope = [u32(img, CROPE_VT + 4 * i) for i in range(cn)]
    note(f"    CRope vftable {CROPE_VT:#x}（COL {u32(img, CROPE_VT - 4):#x}）＝{ccls}，{cn} 槽（+0x00..+{4*(cn-1):#x}）")
    note("      链 " + " → ".join(c[0] for c in cchain))
    note("    ⇒ 八族各 42 槽＝CRope 41 槽＋新增 slot41（+0xa4）；CMissileDrain 另多 slot42（+0xa8）。")
    for i, v in enumerate(crope):
        note(f"      s{i:<2d} +{4*i:#04x} {v:#x}")
    note("  §3.1 覆写矩阵（逐槽：族值 vs CRope 基值）")
    matrix = {}
    for i in range(43):
        row = {}
        for name, _ in HOSTS:
            s = fam[name]["slots"]
            row[name] = None if i >= len(s) else ("base" if i < cn and s[i] == crope[i] else "ovr")
        matrix[i] = row
    n_ovr = {name: sum(1 for i in range(43) if matrix[i][name] == "ovr") for name, _ in HOSTS}
    n_base = {name: sum(1 for i in range(43) if matrix[i][name] == "base") for name, _ in HOSTS}
    for i in range(43):
        basev = crope[i] if i < cn else None
        groups = {}
        for name, _ in HOSTS:
            key = "CRope基值" if matrix[i][name] == "base" else (
                "%#x" % fam[name]["slots"][i] if matrix[i][name] == "ovr" else "—")
            groups.setdefault(key, []).append(name.replace("CMissile", "").replace("CEffect", "E·"))
        gs = "；".join(f"{k}:{'/'.join(v)}" for k, v in groups.items())
        tag = "（新增槽）" if i == cn else ""
        note(f"      s{i:<2d} +{4*i:#04x} 基值={'—' if basev is None else '%#x' % basev}{tag} ⇒ {gs}")
    for name, _ in HOSTS:
        note(f"      {name}: 继承 CRope 基值 {n_base[name]} 槽／覆写或新增 {n_ovr[name]} 槽")
    note("  §3.2 「18 差异槽」按继承/覆写分解")
    var_names = []
    for off in range(0x00, 0xA8, 4):
        vals = {fam[n]["slots"][off // 4] for n, _ in HOSTS}
        if len(vals) > 1:
            var_names.append(off)
    chk("f3.varying_offsets", var_names == VARY_OFFS, str([hex(x) for x in var_names]))
    base_shared = 0
    for off in VARY_OFFS:
        i = off // 4
        inh = [n for n, _ in HOSTS if matrix[i][n] == "base"]
        note(f"      +{off:#04x} s{i}: " + (f"继承 CRope 基值 {crope[i]:#x}＝{'/'.join(inh)}" if inh else "八族全覆写") +
             f"；覆写体 {len({fam[n]['slots'][i] for n, _ in HOSTS if matrix[i][n] == 'ovr'})} 个")
        base_shared += len(inh)
    ovr_cells = sum(1 for o in VARY_OFFS for n, _ in HOSTS if matrix[o // 4][n] == "ovr")
    same_override_groups = sum(
        1 for o in VARY_OFFS
        for b in {fam[n]["slots"][o // 4] for n, _ in HOSTS if matrix[o // 4][n] == "ovr"}
        if sum(1 for n, _ in HOSTS if matrix[o // 4][n] == "ovr" and fam[n]["slots"][o // 4] == b) > 1)
    ovr_bodies = len({fam[n]["slots"][o // 4] for o in VARY_OFFS for n, _ in HOSTS if matrix[o // 4][n] == "ovr"})
    inh_bodies = len({crope[o // 4] for o in VARY_OFFS if any(matrix[o // 4][n] == "base" for n, _ in HOSTS)})
    chk("f3.decomposition", base_shared == 22 and same_override_groups == 0 and inh_bodies == 7
        and ovr_bodies == 122 and ovr_cells == 122, f"inh_cells={base_shared} groups={same_override_groups} "
        f"inh_bodies={inh_bodies} ovr_bodies={ovr_bodies} ovr_cells={ovr_cells}")
    note(f"    ⇒ 差异槽内「继承 CRope 基值」的族格 {base_shared} 个（SpiritLink／ForkedLightning 在 s10/17/18/19、SpiritLink 在 s33、")
    note("      七族在 s35、六族在 s36 的同址＝继承 CRope 基值）；多族共用同一覆写体的组 "
         f"{same_override_groups} 个 ⇒ EV7「18 差异槽 129 体」＝{ovr_bodies} 个族覆写体（每体恰属一族）")
    note(f"      ＋{inh_bodies} 个 CRope 基值体；连同 Drain 新增 s42，八族覆写/新增族格共 {ovr_cells + 1}。")
    all_shared_bodies = sorted({fam[n]["slots"][i] for n, _ in HOSTS for i in range(42)} - {fam[n]["slots"][o // 4] for n, _ in HOSTS for o in VARY_OFFS})
    note(f"    ⇒ 全八族同值的槽 {42 - len(VARY_OFFS)} 个（EV7「24 共享槽」），其中 = CRope 基值者 "
         f"{sum(1 for i in range(cn) if all(matrix[i][n] == 'base' for n, _ in HOSTS))} 槽；共享体地址 {len(all_shared_bodies)} 个")
    chk("f3.shared_bodies", len(all_shared_bodies) == 24, str(len(all_shared_bodies)))
    # ══ §4 槽体全表 ══
    note("")
    note("§4 槽体全表（零桥体界 vs Ghidra 体界双通道对拍＋调用摘要）")
    ab = lambda nm: nm.replace("CMissile", "M·").replace("CEffect", "E·")  # noqa: E731
    slot_bodies = {}
    for name, _ in HOSTS:
        for i, v in enumerate(fam[name]["slots"]):
            slot_bodies.setdefault(v, []).append(f"{ab(name)}[+{4 * i:#x}]")
    ig_bodies = {}
    for name, _ in HOSTS:
        for i, v in enumerate(fam[name]["igslots"]):
            ig_bodies.setdefault(v, []).append(f"表头IG·{ab(name)}.s{i}")
        v0 = fam[name]["tail"]["vfts"][0]
        if v0["name"].startswith(".?AV?$InstanceGenerator@"):
            for i, v in enumerate(v0["slots"]):
                ig_bodies.setdefault(v, []).append(f"表尾IG·{ab(name)}.s{i}")
    class ZR(dict):
        """零桥函数体缓存：未在反编译目标集内的地址（如 CRope 基槽体）按需读取。"""

        def __missing__(self, a):
            if img.in_text(a):
                self[a] = body_insns(img, a)
                return self[a]
            raise KeyError(a)

    zr = ZR()
    for a in sorted(set(slot_bodies) | set(ig_bodies) | set(pinfo)):
        if img.in_text(a):
            zr[a] = body_insns(img, a)
    eq, tot, multi = 0, 0, []
    for a, (sz, ins) in sorted(zr.items()):
        if a in pinfo:
            tot += 1
            gb = gh_body(pinfo, a)
            if gb and gb[2] == 1:
                eq += 1 if (gb[0] == a and gb[1] == a + sz and pinfo[a]["total"] == sz) else 0
            else:
                multi.append((a, sz, gb, pinfo[a]["total"]))
    MULTI_BODIES = (0x6F0390D0, 0x6F056AF0)   # E-0178 域基类体：Ghidra 记为多段体
    chk("f4.gh_vs_zero_bridge_single_range", eq + len(multi) == tot and tuple(sorted(m[0] for m in multi)) == MULTI_BODIES,
        f"{eq}+{len(multi)}/{tot} {[(hex(m[0]), m[1], m[2] and m[2][1] - m[2][0], m[3]) for m in multi]}")
    dec_bad = [a for a in dec if (dec.get(a) or {}).get("status") != "ok"]
    in_lib_bodies = (0x6F038EB0, 0x6F6B2B50)  # s6（E-0178 §H2 在档）／s38（EV7 §A 已转录）＝不重证
    slot_unc = [a for a in slot_bodies if (dec.get(a) or {}).get("status") != "ok"]
    chk("f4.decompile_status", not dec_bad and len(dec) == 266 and tuple(sorted(slot_unc)) == in_lib_bodies,
        f"dec_bad={dec_bad} slot_unc={[hex(a) for a in slot_unc]} n={len(dec)}")
    note(f"    双通道体界：REA procedure_info {tot} 体中单段体 {eq} 个与零桥 func_range 逐体相等（起点/长度全等）；")
    note(f"      Ghidra 多段体 {len(multi)} 例＝" + "、".join(
        f"{m[0]:#x}（零桥 {m[1]}B／Ghidra {m[2][2] if m[2] else '?'} 段 total {m[3]}B）" for m in multi)
        + "＝E-0178 域基类体（job h 助手），非本族槽体。")
    note(f"    反编译 status=ok {len(dec)}/{len(dec)}；槽体地址 {len(slot_bodies)} 个中 {len(slot_bodies) - len(slot_unc)} 个本窗反编译，")
    note("      余 2 个在库不重证：s6 FUN_6f038eb0（E-0178 §H2 JASS 方法分发器）／s38 FUN_6f6b2b50（EV7 §A 已转录 93B）。")
    note("    Ghidra range.end 为含端（＝起始＋total−1）：当开区间用即少 1——见 §10.4。")

    SLOT_SEM = {
        0: "析构链（E-0178 §H2 s0）",
        1: "标量删除析构（E-0178 §H2 s1 形；族覆写＝CRope 链析构族→CObserver 析构 FUN_6f055de0→flag&1 则 Ordinal_403）",
        2: "观察者桶注册/注销（E-0178 §H2 s2，CObserver 系通用）",
        3: "事件处理体（被 fire 经 node 虚调槽3 调用，E-0178 §H2 s5；CRope 基体 0x6f6b7830＝0xd01a3→slot38；族分派码 §6.1）",
        4: "事件转发壳（E-0178 §H2 s4）",
        5: "fire 公共入口（E-0178 §H2 s5）",
        6: "JASS 方法分发器（E-0178 §H2 s6）",
        7: "类型 ID getter（E-0178 §H2 s7：CAgent 返 'aga+'；CRope／族覆写返回各自 4CC，§5.1）",
        8: "空体（E-0178 §H2 s8）",
        9: "转发壳（CRope 覆写 0x6f021750→CAgent s9 体 0x6f0384d0〔→虚调槽10〕）",
        10: "数值 getter＝基体 FUN_6f0384f0（恒 0）＋族常量 N（§5.2；业务名未证）",
        11: "空体（E-0178 §H2 s11）",
        12: "空体（E-0178 §H2 s12）",
        13: "取消体：CRope 基取消 FUN_6f6b34e0（CAgent s13 体＋对 [+0x64] 定时器对象注销 FUN_6f0434f0〔E-0213〕）→注销×N→族结束体 X（§6.2）",
        14: "挂接体：CRope 基挂接 FUN_6f6b87e0（FUN_6f0390d0＋订阅 0xd0000..0xd03ff 共 1024 码〔经 s20，实参 0x400〕＋[this+0x64] 子对象 vt+0x20）＋族内嵌子对象 vt+0x20（§7.1）",
        15: "卸离体：CRope 基卸离 FUN_6f6b6bf0（FUN_6f038c60＋注销同码域〔经 s21〕＋条件 [this+0x64] 子对象 vt+0x24）＋族 vt+0x24 并复位记录索引字段（§7.1）",
        16: "空体（E-0178 §H2 s16）",
        17: "调试转储体：CRope 基转储 FUN_6f4a3a30（IntMini／RefMini／FloatMini 走查序列）＋族扩展（§7.3）",
        18: "存档序列化写出：CRope 基写出 FUN_6f4d00c0→族追加字段＋存档版本门字段（§7.2）",
        19: "存档序列化读入：CRope 基读入 FUN_6f4c4b80→族追加字段＋存档版本门字段（§7.2）",
        20: "注册/注销带（E-0178 §H2 s20）",
        21: "观察者链遍历广播（E-0178 §H2 s21）",
        22: "类型名 getter（E-0178 §H2 s22 自证；CRope／族覆写返回各自类名字面量，§5.5）",
        23: "JASS 状态查询/重建（E-0178 §H2 s23）",
        24: "[this+0x20] setter（本窗 job h）",
        25: "恒返 −1",
        26: "CAgentFieldMini 数组步进释放（Ordinal_403 携 RTTI 名）",
        27: "返回 第二参＋1",
        28: "CAgentFieldMini 释放（Ordinal_403 携 RTTI 名）",
        29: "空体 ret 0x10",
        30: "CRope 基启动体 FUN_6f6b6510（§6.4）",
        31: "空体 ret 0x10",
        32: "恒返 1",
        33: "结算体：CRope 基实现 FUN_6f6b1660（伤害结算，§6.6）；SpiritLink 继承 CRope 空体，CRopeBase 覆写为空体 0x6f6b2b40，其余六族覆写为族结算体",
        34: "记录索引字段 getter（CRope 基值恒返 −1；族字段偏移 §5.3）",
        35: "关联对象型签校验谓词（CRope 基值恒 0；ChainLightning 覆写，§5.6）",
        36: "周期覆写体（出参浮点常量；CRope 基值 0.1f，§5.4）",
        37: "衰减步长 getter＝s35()≠0 ? 0xc : 0x19（12／25）",
        38: "事件 0xd01a3 处理体＝EV7 共享前驱体 FUN_6f6b2b50（周期更新：记录索引→FUN_6f76dee0→减 s37 步长夹零→FUN_6f76f580 回写）",
        39: "安装回调体：记录索引字段≠−1 → FUN_6f76f5a0(edx=this)（CRope 基值空体）",
        40: "卸装回调体：记录索引字段≠−1 → FUN_6f76f5a0(edx=0)（CRope 基值空体）",
        41: "族启动体（八族新增槽：调基启动 s30→建闪电记录→装回调 s39→注册族事件码，§6.4）",
        42: "CMissileDrain 专有：重订阅体（注销后以 [this+0xd0] 为周期再注册 0xd01c3）",
    }

    def row(a, tags):
        sz, ins = zr[a]
        term = (ins[-1].mnemonic + ((" " + ins[-1].op_str) if ins[-1].op_str else "")) if ins else "?"
        cs = call_seq(img, ins)
        note(f"      {a:#x} {sz:>4}B {len(ins):>3}条 {term:<9} {'/'.join(tags)}")
        if cs:
            note(f"          {' | '.join(cs)[:230]}")

    note("  §4.1 42 槽语义总表（定名依据＝体内调用目标×库内在档角色，或 E-0178 §H2 同槽基类定名；未证者标「业务名未证」）")
    for i in range(43):
        vals = {fam[n]["slots"][i] for n, _ in HOSTS if i < len(fam[n]["slots"])}
        if i in SLOT_SEM:
            note(f"      s{i:<2d} +{4*i:#04x}  {SLOT_SEM[i]}")
    note("  §4.2 共享槽体（八族同值；CRope 基值＝直接继承）")
    for i in range(cn):
        vals = {fam[n]["slots"][i] for n, _ in HOSTS}
        if len(vals) == 1 and i not in (38,):
            a = vals.pop()
            note(f"      s{i:<2d} +{4*i:#04x}")
            row(a, [f"CRope基值" if a == crope[i] else "同值覆写"])
    note("      s38 +0x98")
    row(fam["CRopeBase"]["slots"][38], ["CRope基值（EV7 §A 已转录 93B）"])
    note("  §4.3 差异槽体（逐族；关系＝继承 CRope 基值／覆写）")
    for off in VARY_OFFS:
        i = off // 4
        note(f"      s{i} +{off:#04x}")
        for a, tags in sorted(slot_bodies.items()):
            tg = [t for t in tags if t.endswith(f"[+{off:#x}]")]
            if tg:
                row(a, tg + ["继承" if i < cn and a == crope[i] else "覆写"])
    note("      s42 +0xa8（CMissileDrain 第 43 槽）")
    row(fam["CMissileDrain"]["slots"][42], ["CMissileDrain"])

    # ══ §5 常量类小体钉值 ══
    note("")
    note("§5 常量类小体钉值")
    slot = lambda n, i: fam[n]["slots"][i]  # noqa: E731
    # 5.1 slot7
    note("  §5.1 s7 类型 ID getter（体＝`mov eax, imm32; ret` 6B；字串按 LE 字节序与 BE 字节序并列，不解释）")
    SLOT7 = {"CEffectChainLightning": 0x584F636C, "CMissileSpiritLink": 0x4D73706C, "CMissileDrain": 0x4D4E6472,
             "CMissileForkedLightning": 0x4D4E666C, "CMissileLightningAttack": 0x4D6C6974, "CMissileManaBurn": 0x4D456D62,
             "CMissileManaFlare": 0x4D6D666C, "CRopeBase": 0x4D4E6664}
    CROPE_TAG = 0x422D526F

    def imm_ret(a):
        sz, ins = zr[a]
        if sz == 6 and len(ins) == 2 and ins[0].mnemonic == "mov" and ins[1].mnemonic == "ret" and ins[0].operands[1].type == X86_OP_IMM:
            return ins[0].operands[1].imm & 0xFFFFFFFF
        return None

    def le_be(v):
        b = struct.pack("<I", v)
        return b.decode("ascii", "replace"), b[::-1].decode("ascii", "replace")
    for name, _ in HOSTS:
        v = imm_ret(slot(name, 7))
        le, be = le_be(v) if v is not None else ("?", "?")
        chk(f"f5.slot7.{name}", v == SLOT7[name], hex(v or 0))
        note(f"      {name:<26} {slot(name, 7):#x} imm={v:#010x} LE「{le}」 BE「{be}」")
    v = imm_ret(crope[7])
    le, be = le_be(v)
    chk("f5.slot7.CRope", v == CROPE_TAG, hex(v))
    note(f"      {'CRope（基类）':<24} {crope[7]:#x} imm={v:#010x} LE「{le}」 BE「{be}」")
    note("      参照：CAgent s7 返 0x2b616761（'aga+'，E-0178 §H2）；CUnit s7 返 'u3w+'（EV7 §G）——同槽同为类型 ID。")
    # 5.2 slot10
    note("  §5.2 s10 数值 getter（体＝`push [ebp+8]; call FUN_6f0384f0; add eax, N; ret 4` 18B）")
    SLOT10 = {"CEffectChainLightning": 0x0E, "CMissileSpiritLink": 0x0A, "CMissileDrain": 0x0E, "CMissileForkedLightning": 0x0A,
              "CMissileLightningAttack": 0x0B, "CMissileManaBurn": 0x0E, "CMissileManaFlare": 0x0F, "CRopeBase": 0x0B}
    for name, _ in HOSTS:
        sz, ins = zr[slot(name, 10)]
        nn = ins[4].operands[1].imm if len(ins) >= 6 and ins[4].mnemonic == "add" else None
        chk(f"f5.slot10.{name}", sz == 18 and len(ins) == 7 and n_calls_to(ins, FN_BASE_SLOT10) == 1 and nn == SLOT10[name]
            and ins[-1].op_str == "4", f"{sz} {len(ins)} {nn}")
        note(f"      {name:<26} {slot(name, 10):#x} N={nn}（{'继承 CRope' if slot(name, 10) == crope[10] else '覆写'}）")
    # 5.3 slot34
    note("  §5.3 s34 记录索引字段 getter（体＝`mov eax, [ecx+disp]; ret`；EV7 §A「s34 取记录 id」的字段偏移因族而异）")
    SLOT34 = {n: 0x78 for n, _ in HOSTS}
    SLOT34["CMissileDrain"] = 0xB4
    SLOT34["CMissileManaFlare"] = 0xA0
    for name, _ in HOSTS:
        sz, ins = zr[slot(name, 34)]
        d = ins[0].operands[1].mem.disp if ins and ins[0].mnemonic == "mov" and ins[0].operands[1].type == X86_OP_MEM else None
        chk(f"f5.slot34.{name}", sz in (4, 7) and d == SLOT34[name], f"{sz} {d}")
        note(f"      {name:<26} {slot(name, 34):#x} 字段=[this+{d:#x}]")
    sz, ins = zr[crope[34]]
    chk("f5.slot34.CRope_ret_minus1", sz == 4 and ins[0].mnemonic == "or" and ins[0].op_str == "eax, 0xffffffff", ins[0].op_str)
    note(f"      {'CRope（基类）':<24} {crope[34]:#x} `or eax,-1; ret`（恒返 −1）")
    # 5.4 slot36
    note("  §5.4 s36 周期覆写体（出参＝启动体首参槽；CRope 基值写 DAT_6fb593bc＝0.1f）")
    off_p = img.va2off(DAT_PERIOD)
    f_period = struct.unpack_from("<f", img.data, off_p)[0]
    chk("f5.period_const", abs(f_period - 0.1) < 1e-7 and img.words(DAT_PERIOD, 1)[0] == 0x3DCCCCCD, repr(f_period))
    note(f"    DAT_6fb593bc（.data 原始数据内）＝{img.words(DAT_PERIOD, 1)[0]:#010x}＝{f_period!r}f；DAT_6fbb81d4＝0.0f（§9）")
    SLOT36 = {n: [DAT_PERIOD] for n, _ in HOSTS}
    SLOT36["CMissileDrain"] = [DAT_ZERO_A]
    SLOT36["CRopeBase"] = [DAT_PERIOD, DAT_ZERO_A]
    for name, _ in HOSTS:
        sz, ins = zr[slot(name, 36)]
        refs = []
        for g in ins:
            for op in g.operands:
                if op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0:
                    refs.append(op.mem.disp & 0xFFFFFFFF)
        flag = any(g.mnemonic == "test" and g.op_str == "byte ptr [ecx + 0x20], 2" for g in ins)
        chk(f"f5.slot36.{name}", refs == SLOT36[name] and flag == (name == "CRopeBase"), f"{sz} {[hex(x) for x in refs]} flag={flag}")
        note(f"      {name:<26} {slot(name, 36):#x} {sz}B 常量源={[hex(x) for x in refs]}"
             + ("（[this+0x20] bit1 选 0.1f，否则 0.0f）" if flag else ""))
    # 5.5 slot22
    note("  §5.5 s22 类型名 getter（体＝`mov eax, offset 串; ret` 6B）")
    for name, _ in HOSTS:
        v = imm_ret(slot(name, 22))
        s = cstr(img, v, 80) if v else None
        td = parse_col(img, u32(img, fam[name]["base"] - 4))["td"]
        inside_rtti = td + 0x0C <= v < td + 0x0C + len(cstr(img, td + 8, 80))
        in_tail = any(a == v for a, _ in fam[name]["tail"]["strings"])
        chk(f"f5.slot22.{name}", s is not None and s.decode() == name, repr(s))
        loc = "RTTI 名串内嵌（TD+0xc，.?AV 前缀之后）" if inside_rtti else ("本族表尾字符串块" if in_tail else ".rdata 字面量")
        note(f"      {name:<26} {slot(name, 22):#x} → {v:#x} \"{s.decode()}\"（{loc}）")
    v = imm_ret(crope[22])
    chk("f5.slot22.CRope", cstr(img, v, 16) == b"CRope", repr(cstr(img, v, 16)))
    note(f"      {'CRope（基类）':<24} {crope[22]:#x} → {v:#x} \"CRope\"")
    # 5.6 slot35/37
    note("  §5.6 s35 型签校验谓词与 s37 衰减步长")
    a = slot("CEffectChainLightning", 35)
    sz, ins = zr[a]
    note(f"      ChainLightning s35 {a:#x} {sz}B：句柄对 [this+0xa4]&[this+0xa8]≠−1 → FUN_6f044150 解析对象 →")
    note("        其 s7（vt+0x1c）≠ FUN_6f4b8930 期望值 则真；其余七族＝CRope 基值 0x6f4bf080 `xor eax,eax; ret` 恒 0")
    v_exp = imm_ret(0x6F4B8930)
    le, be = le_be(v_exp)
    chk("f5.slot35_expected_tag", v_exp == 0x414F636C, hex(v_exp))
    chk("f5.slot35_chain_shape", sz == 57 and n_calls_to(ins, FN_RESOLVE_HANDLE) == 1 and n_calls_to(ins, 0x6F4B8930) == 1
        and any(g.mnemonic == "call" and g.op_str == "dword ptr [edx + 0x1c]" for g in ins), "")
    note(f"      期望值 FUN_6f4b8930＝`mov eax,{v_exp:#x}; ret` LE「{le}」 BE「{be}」")
    chk("f5.slot35_seven_inherit", all(slot(n, 35) == crope[35] for n, _ in HOSTS if n != "CEffectChainLightning"), "")
    sz37, ins37 = zr[crope[37]]
    chk("f5.slot37_shape", sz37 == 19 and n_calls_to(ins37, 0) == 0 and any(g.mnemonic == "call" and g.op_str == "dword ptr [eax + 0x8c]" for g in ins37)
        and any(g.mnemonic == "and" and g.op_str == "eax, 0xfffffff3" for g in ins37)
        and any(g.mnemonic == "add" and g.op_str == "eax, 0x19" for g in ins37), ins37[0].op_str)
    note(f"      s37 {crope[37]:#x} {sz37}B：`call [eax+0x8c]`（s35）→ 非 0 则 eax=0xfffffff3 → `add eax, 0x19` ⇒ s35≠0 ? 0xc(12) : 0x19(25)")
    # ══ §6 事件分派与生命周期 ══
    note("")
    note("§6 事件分派与生命周期（s3 分派／s13 取消／s41 启动／s42 重订阅／X 结束体）")
    codes = lambda a: sorted(set(int(x, 16) for x in re.findall(r"0x(d0[0-9a-f]{3})", (dec.get(a) or {}).get("pseudocode", ""))))  # noqa: E731
    SLOT3_CODES = {
        "CEffectChainLightning": [0xD01D2, 0xD01D3], "CMissileSpiritLink": [0xD01D3],
        "CMissileDrain": [0xD01A4, 0xD01C3, 0xD01D2, 0xD01D3], "CMissileForkedLightning": [0xD01A0, 0xD01D3],
        "CMissileLightningAttack": [0xD01D3], "CMissileManaBurn": [0xD01D2, 0xD01D3],
        "CMissileManaFlare": [0xD01A4, 0xD01D2, 0xD01D3], "CRopeBase": [0xD01D2, 0xD01D3]}
    SLOT41_CODES = {
        "CEffectChainLightning": [0xD01D2, 0xD01D3], "CMissileSpiritLink": [0xD01D3],
        "CMissileDrain": [0xD01D2, 0xD01D3], "CMissileForkedLightning": [0xD01D3],
        "CMissileLightningAttack": [0xD01D3], "CMissileManaBurn": [0xD01D2, 0xD01D3],
        "CMissileManaFlare": [0xD01D2, 0xD01D3], "CRopeBase": [0xD01D2, 0xD01D3]}
    note("  §6.1 s3 事件处理体：分派码（反编译字面量）／虚调用槽序／直接被调方")
    for name, _ in HOSTS:
        a = slot(name, 3)
        sz, ins = zr[a]
        cs = call_seq(img, ins)
        direct = [direct_target(g) for g in ins if g.mnemonic in ("call", "jmp")]
        d = [x for x in direct if x and x != 0x6F6B7830]
        chk(f"f6.slot3.codes.{name}", codes(a) == SLOT3_CODES[name], str([hex(c) for c in codes(a)]))
        chk(f"f6.slot3.base_handler.{name}", 0x6F6B7830 in direct and 0x5C in vcall_slots(ins), "")
        note(f"      {name:<26} {a:#x} {sz}B 码={[hex(c) for c in codes(a)]} 虚调={[hex(x) for x in vcall_slots(ins)]}"
             f" 族被调={[hex(x) for x in dict.fromkeys(d)]}")
    note("      形：`code==0xd01d2 → this->s33()`；`code==0xd01d3 → X() 后 this->s23()`；其余 → CRope 基处理 FUN_6f6b7830")
    note("      （其内 `code==0xd01a3 → this->s38()`，返 1；否则返 0）。Drain 为 switch：基码 0xd01a4、界 0x2f、字节索引表 0x6f5d2828、")
    note("      跳转表 0x6f5d2814（0xd01a4→FUN_6f5dbf40／0xd01c3→s42／0xd01d2→s33／0xd01d3→X＋s23）。")
    szd, insd = zr[slot("CMissileDrain", 3)]
    jt = img.words(0x6F5D2814, 5)
    chk("f6.drain_switch_table", len(set(jt)) == 5 and all(0x6F5D2790 <= t < 0x6F5D2790 + szd for t in jt)
        and any(g.mnemonic == "jmp" and g.op_str == "dword ptr [eax*4 + 0x6f5d2814]" for g in insd), str([hex(t) for t in jt]))
    note(f"      Drain 跳转表 5 目标 {[hex(t) for t in jt]}（全落体内）")
    # 6.2 s13 & X
    note("  §6.2 s13 取消体与族结束体 X（X＝s3 与 s13 共有的族特定被调方）")
    XS = {}
    for name, _ in HOSTS:
        a13, a3 = slot(name, 13), slot(name, 3)
        s13, i13 = zr[a13]
        s3, i3 = zr[a3]
        d13 = {direct_target(g) for g in i13 if direct_target(g)}
        d3 = {direct_target(g) for g in i3 if direct_target(g)}
        x = sorted(d13 & d3 - {0x6F6B7830})
        nu = n_calls_to(i13, FN_UNREGISTER)
        XS[name] = x[0] if len(x) == 1 else None
        chk(f"f6.slot13.{name}", len(x) == 1 and n_calls_to(i13, 0x6F6B34E0) == 1 and 0x6F6B34E0 in d13, f"x={[hex(v) for v in x]}")
        term = i13[-1].mnemonic
        tail = ("尾跳 X" if x and i13[-1].mnemonic == "jmp" and direct_target(i13[-1]) == x[0] else "call X 后续族特定收尾")
        note(f"      {name:<26} s13 {a13:#x} {s13}B：基取消 FUN_6f6b34e0 → 注销 FUN_6f0434f0×{nu} → {tail} X={x[0]:#x}" if x else
             f"      {name:<26} s13 {a13:#x} {s13}B X?")
    note("      s13 注销计数＝事件注册数的对偶（SpiritLink／ForkedLightning／LightningAttack 各 1；ChainLightning／CRopeBase／")
    note("      ManaBurn 各 2；Drain 3＋FUN_6f044150／FUN_6f6356a0；ForkedLightning 1＋FUN_6f044150／FUN_6f635580；")
    note("      ManaFlare 2＋FUN_6f044150／FUN_6f6356a0）。")
    X_BODY = {"CEffectChainLightning": 0x6F4CB6A0, "CMissileSpiritLink": 0x6F503E90, "CMissileDrain": 0x6F5D6B10,
              "CMissileForkedLightning": 0x6F5D6B40, "CMissileLightningAttack": 0x6F629E40, "CMissileManaBurn": 0x6F629E70,
              "CMissileManaFlare": 0x6F629EA0, "CRopeBase": 0x6F6B8480}
    for name, _ in HOSTS:
        a = XS[name]
        sz, ins = zr[a]
        fld = "+ %#x]" % SLOT34[name]
        pos = dict(
            guard=next((k for k, g in enumerate(ins) if g.mnemonic == "cmp" and fld in g.op_str and g.op_str.endswith("-1")), -1),
            unbind=next((k for k, g in enumerate(ins) if g.mnemonic == "call" and g.op_str == "dword ptr [eax + 0xa0]"), -1),
            remove=next((k for k, g in enumerate(ins) if g.mnemonic == "call" and direct_target(g) == FN_LIGHTNING_REMOVE), -1),
            reset=next((k for k, g in enumerate(ins) if g.mnemonic == "mov" and fld in g.op_str and g.op_str.endswith("0xffffffff")), -1))
        ordered = 0 <= pos["guard"] < pos["unbind"] < pos["remove"] < pos["reset"] and ins[-1].mnemonic == "ret"
        chk(f"f6.X.{name}", XS[name] == X_BODY[name] and ordered, str(pos))
        note(f"      X {name:<26} {a:#x} {sz}B {len(ins)}条：`[this+{SLOT34[name]:#x}]≠−1 → this->s40() → FUN_6f76f000(ecx=记录索引) → [this+{SLOT34[name]:#x}]=−1`")
    note("      ⇒ X＝结束体：卸装回调（s40）→移除闪电记录（FUN_6f76f000＝取管理器→FUN_6f87a930）→记录索引复位 −1。")
    # 6.3 s39/s40
    note("  §6.3 s39 安装回调体／s40 卸装回调体（八族全形；edx 源表＝EV6「16 站 edx 源表」的宿主归属）")
    SLOT39_CB = {"CEffectChainLightning": 0x6F6B7310, "CMissileSpiritLink": 0x6F6B7310, "CMissileDrain": 0x6F6B7310,
                 "CMissileForkedLightning": 0x6F6B7310, "CMissileLightningAttack": 0x6F6246F0, "CMissileManaBurn": 0x6F6B7310,
                 "CMissileManaFlare": 0x6F624870, "CRopeBase": 0x6F6B7310}
    fldtxt = lambda n: "[ecx + %#x]" % SLOT34[n]  # noqa: E731
    for name, _ in HOSTS:
        s39, i39 = zr[slot(name, 39)]
        s40, i40 = zr[slot(name, 40)]
        cb = next((op.imm & 0xFFFFFFFF for g in i39 for op in g.operands if g.mnemonic == "mov" and op.type == X86_OP_IMM), None)
        ok39 = (f"mov eax, dword ptr {fldtxt(name)}" == f"{i39[0].mnemonic} {i39[0].op_str}"
                and n_calls_to(i39, FN_INSTALL) == 1 and any(g.mnemonic == "push" and g.op_str == "ecx" for g in i39)
                and any(g.mnemonic == "mov" and g.op_str == "ecx, eax" for g in i39) and cb == SLOT39_CB[name] and s39 in (22, 25))
        ok40 = (f"mov ecx, dword ptr {fldtxt(name)}" == f"{i40[0].mnemonic} {i40[0].op_str}"
                and n_calls_to(i40, FN_INSTALL) == 1 and any(g.mnemonic == "xor" and g.op_str == "edx, edx" for g in i40)
                and any(g.mnemonic == "push" and g.op_str == "0" for g in i40) and s40 in (18, 21))
        chk(f"f6.install.{name}", ok39 and ok40, f"cb={cb and hex(cb)} s39={s39} s40={s40}")
        note(f"      {name:<26} s39 {slot(name, 39):#x} {s39}B：`{fldtxt(name)}≠−1 → push this；edx={cb:#x}；ecx=记录索引；call FUN_6f76f5a0`")
        note(f"      {'':<26} s40 {slot(name, 40):#x} {s40}B：`{fldtxt(name)}≠−1 → push 0；xor edx,edx；ecx=记录索引；call FUN_6f76f5a0`")
    note("      ⇒ EV6「回调目标 16 站 edx 源表 {0x6f6b7310×6／NULL×8／0x6f6246f0／0x6f624870}」的宿主＝八族 ×（s39 族回调体，s40 NULL）；")
    note("        实参协议 (ecx=记录索引, edx=回调体/NULL, 栈=父 this) 与 EV7 §A 安装体三参协议逐字对合。")
    # 6.4 s41
    note("  §6.4 s41 族启动体（参数形随族；公共骨架＝基启动→建闪电记录→装回调→注册族事件码）")
    CREATE_ARMS = {"CEffectChainLightning": 0x6F3EC510, "CMissileSpiritLink": 0x6F3EC510, "CMissileDrain": 0x6F3EC470,
                   "CMissileForkedLightning": 0x6F3EC710, "CMissileLightningAttack": 0x6F3EC470, "CMissileManaBurn": 0x6F3EC510,
                   "CMissileManaFlare": 0x6F3EC470, "CRopeBase": 0x6F3EC510}
    for name, _ in HOSTS:
        a = slot(name, 41)
        sz, ins = zr[a]
        direct = {direct_target(g) for g in ins if direct_target(g)}
        nreg = n_calls_to(ins, FN_REGISTER)
        idx_store = any(op.type == X86_OP_MEM and op.mem.index == 0 and op.mem.disp == SLOT34[name] and is_mem_write(g, oi)
                        for g in ins for oi, op in enumerate(g.operands))
        stack_args = int(ins[-1].op_str, 16) if ins[-1].mnemonic == "ret" and ins[-1].op_str else 0
        chk(f"f6.slot41.{name}", codes(a) == SLOT41_CODES[name] and nreg >= 1 and 0x9C in vcall_slots(ins)
            and CREATE_ARMS[name] in direct and nreg >= len(SLOT41_CODES[name]) and idx_store
            and (n_calls_to(ins, 0x6F6B6510) >= 1 or 0x78 in vcall_slots(ins)),
            f"reg={nreg} idx_store={idx_store}")
        note(f"      {name:<26} {a:#x} {sz}B 栈参 {stack_args}B 码={[hex(c) for c in codes(a)]} 注册站={nreg} 虚调={[hex(x) for x in vcall_slots(ins)]}"
             f" 建记录臂={CREATE_ARMS[name]:#x}")
    b0, b1 = zr[0x6F6B6510]
    zero_refs = sum(1 for g in b1 for op in g.operands if op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0
                    and (op.mem.disp & 0xFFFFFFFF) == DAT_ZERO_A)
    chk("f6.base_start", n_calls_to(b1, FN_REGISTER) == 1 and zero_refs >= 1 and 0x90 in vcall_slots(b1)
        and any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0xD01A3 for g in b1 for op in g.operands), "")
    chk("f6.base_handler", codes(0x6F6B7830) == [0xD01A3] and 0x98 in vcall_slots(zr[0x6F6B7830][1]), "")
    note(f"      基启动 FUN_6f6b6510 {b0}B：[this+0x20]=0→解析两对象句柄对（FUN_6f037350＋'lga+' 门→obj+0x14/+0x18）写 +0x24/+0x28 与")
    note("        +0x30/+0x34→拷参 +0x3c/+0x40→三个 FloatMini（+0x44/+0x4c/+0x54）赋值→+0x5c/+0x60→旗 +0x20|=1（次参非零）")
    note("        →this->s36(首参)（周期覆写）→`0.0f < 首参` 则 FUN_6f043700(首参,0xd01a3,this,1,0) 注册周期事件 0xd01a3")
    note("      ⇒ 族启动：基启动→建闪电记录臂（FUN_6f3ec510／…c470／…c710→FUN_6f76d4b0〔AddLightningEx 层 FUN_6f764610，EV4〕）")
    note("        返回索引写记录索引字段→≠−1 则 this->s39() 装回调→FUN_6f043700 注册族码（0xd01d2＝结算时刻、0xd01d3＝结束时刻）。")
    # 6.5 s42 & s33
    a = slot("CMissileDrain", 42)
    sz, ins = zr[a]
    chk("f6.slot42", sz == 59 and n_calls_to(ins, FN_UNREGISTER) == 1 and n_calls_to(ins, FN_REGISTER) == 1
        and codes(a) == [0xD01C3] and any("+ 0xd0]" in g.op_str for g in ins), "")
    note(f"  §6.5 s42（Drain 第 43 槽）{a:#x} {sz}B：注销→以 [this+0xd0] 为周期注册 0xd01c3（重订阅体）")
    b33, i33 = zr[0x6F6B1660]
    pc33 = pseudo_calls((dec.get(0x6F6B1660) or {}).get("pseudocode"))
    chk("f6.base_settle", 0x120 in vcall_slots(i33) and 0x128 in vcall_slots(i33) and n_calls_to(i33, FN_RESOLVE_HANDLE) >= 2
        and n_calls_to(i33, 0x6F685690) == 1, f"{b33}")
    note(f"  §6.6 s33 结算体：CRope 基实现 FUN_6f6b1660 {b33}B（出参 float*）＝解析源/目标对象（句柄对→FUN_6f044150）→无目标则")
    note("        出参写 0.0f→目标 vt+0x11c 门→组伤害包 FUN_6f685690（E-0240/E-0257 在档＝WidgetDamageData 构造源）→目标 vt+0x120")
    note("        施加／vt+0x128（实参取负）路；族覆写体规模见 §4.3 s33 行（ChainLightning 445B／Drain 515B／ManaBurn 604B／…）。")
    note("        注：ForkedLightning 族体以 &DAT_6fbb81d8（0.0f 常量，§9）作缩放系数实参调基实现。")

    # ══ §7 镜像对与转储/序列化组成 ══
    note("")
    note("§7 镜像对（s14/15 子对象转发、s18/19 存档序列化）与转储组成（s17）")

    def sub_objs(ins, vdisp):
        """`mov R,[reg+D]` … `call [R+vdisp]` 的 D 列表。"""
        out = []
        for k, g in enumerate(ins):
            if g.mnemonic not in ("call", "jmp") or not g.op_str.startswith("dword ptr ["):
                continue
            for op in g.operands:
                if op.type == X86_OP_MEM and op.mem.disp == vdisp and op.mem.index == 0:
                    reg = op.mem.base
                    for h in reversed(ins[max(0, k - 4):k]):
                        if h.mnemonic == "mov" and len(h.operands) == 2 and h.operands[0].type == 1 and h.operands[0].reg == reg \
                                and h.operands[1].type == X86_OP_MEM and h.operands[1].mem.index == 0:
                            out.append(h.operands[1].mem.disp & 0xFFFFFFFF)
                            break
        return out

    note("  §7.1 s14 挂接／s15 卸离镜像")
    a14, i14 = zr[0x6F6B87E0]
    a15, i15 = zr[0x6F6B6BF0]
    chk("f7.base_attach", n_calls_to(i14, 0x6F0390D0) == 1 and vcall_slots(i14) == [0x50, 0x20] and sub_objs(i14, 0x20) == [0x64]
        and any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0xD0000 for g in i14 for op in g.operands)
        and any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0xD0400 for g in i14 for op in g.operands)
        and any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0x400 for g in i14 for op in g.operands), "")
    chk("f7.base_detach", n_calls_to(i15, 0x6F038C60) == 1 and vcall_slots(i15) == [0x54, 0x24] and sub_objs(i15, 0x24) == [0x64]
        and any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0xD0000 for g in i15 for op in g.operands)
        and any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0xD0400 for g in i15 for op in g.operands), "")
    note(f"      基挂接 FUN_6f6b87e0 {a14}B：FUN_6f0390d0 → 循环 0xd0000..<0xd0400（1024 码）`this->s20(p, code, 0x400)` → `[this+0x64]->vt+0x20`")
    note(f"      基卸离 FUN_6f6b6bf0 {a15}B：FUN_6f038c60 → 同码域 `this->s21(p, code, 0x400)` → `FUN_6f2f20e0()>0x177f` 时 `[this+0x64]->vt+0x24`")
    note("      （FUN_6f2f20e0＝store 存档版本号〔E-0319〕）。")
    SUB14 = {n: [0x7C, 0x90] for n, _ in HOSTS}
    SUB14["CMissileSpiritLink"] = [0x7C]
    SUB14["CMissileForkedLightning"] = [0x7C]
    SUB14["CMissileLightningAttack"] = [0x7C]
    SUB14["CMissileManaBurn"] = [0x84, 0x98]
    SUB14["CMissileManaFlare"] = [0x78, 0x8C]
    SUB14["CMissileDrain"] = [0x78, 0x8C, 0xA0]
    for name, _ in HOSTS:
        s14, j14 = zr[slot(name, 14)]
        s15, j15 = zr[slot(name, 15)]
        o14, o15 = sub_objs(j14, 0x20), sub_objs(j15, 0x24)
        rst = [g for g in j15 if g.mnemonic == "mov" and "0xffffffff" in g.op_str and "dword ptr [" in g.op_str]
        rst_off = rst[-1].operands[0].mem.disp if rst else None
        chk(f"f7.{name}.mirror", n_calls_to(j14, 0x6F6B87E0) == 1 and n_calls_to(j15, 0x6F6B6BF0) == 1
            and o14 == SUB14[name] and o15 == SUB14[name] and rst_off == SLOT34[name],
            f"o14={[hex(x) for x in o14]} o15={[hex(x) for x in o15]} rst={rst_off}")
        note(f"      {name:<26} s14 {slot(name, 14):#x} {s14}B 子对象 {['+%#x' % x for x in o14]} vt+0x20 ｜ s15 {slot(name, 15):#x} {s15}B"
             f" 子对象 {['+%#x' % x for x in o15]} vt+0x24 → [this+{rst_off:#x}]=−1")
    note("      ⇒ 内嵌子对象布局（s14/15 转发目标，步长 0x14）：CRope 层 +0x64 一枚；族层 ChainLightning／CRopeBase +0x7c、+0x90 两枚，")
    note("        ManaBurn +0x84、+0x98，ManaFlare +0x78、+0x8c，Drain +0x78、+0x8c、+0xa0 三枚，SpiritLink／ForkedLightning／LightningAttack")
    note("        仅 +0x7c 一枚（构造体 vftable 写站见 §8.3）；s15 末站把 s34 的记录索引字段（§5.3）复位 −1——与 X 结束体同站语义。")
    # 7.2 s18/19
    note("  §7.2 s18 存档写出／s19 读入（写读原语对偶：FUN_6f04e1d0↔FUN_6f04d4f0〔E-0210〕、FUN_6f04e170↔FUN_6f04d4c0、FUN_6f0527d0↔FUN_6f0527b0）")
    def track_this(ins, want):
        """this 相对字段偏移集（小型数据流：入口 ecx=this，跟踪寄存器拷贝与 [ebp+D] 栈槽别名）。
        返回 dict(direct=…, lea=…, arith=…)：lea＝取址目标；arith＝`add/sub REG, imm` 指针算术目标；
        want='read'＝源操作数读出（s18，无条件字段）；want='write'＝写目标（s19，mov/movq 存储与
        8 字节存储展开）。写目标按操作数位置判定（capstone 5 对 movq 目的操作数误报只读）。"""
        this_regs = {"ecx"}
        slot_alias = set()
        res = dict(direct=set(), lea=set(), arith=set())
        for g in ins:
            ops = g.operands
            if g.mnemonic == "mov" and len(ops) == 2 and ops[1].type == X86_OP_MEM \
                    and img.md.reg_name(ops[1].mem.base) == "ebp" and ops[1].mem.disp in slot_alias and ops[0].type == X86_OP_REG:
                this_regs.add(img.md.reg_name(ops[0].reg))
                continue
            if g.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_MEM and ops[1].type == X86_OP_REG \
                    and img.md.reg_name(ops[0].mem.base) == "ebp" and img.md.reg_name(ops[1].reg) in this_regs:
                slot_alias.add(ops[0].mem.disp)
                continue
            if g.mnemonic == "mov" and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_REG \
                    and img.md.reg_name(ops[1].reg) in this_regs:
                this_regs.add(img.md.reg_name(ops[0].reg))
                continue
            for oi, op in enumerate(ops):
                if op.type != X86_OP_MEM or op.mem.index != 0 or not (0x20 <= op.mem.disp < 0x200):
                    continue
                if img.md.reg_name(op.mem.base) not in this_regs:
                    continue
                if g.mnemonic == "lea":
                    res["lea"].add(op.mem.disp)
                elif want == "read":
                    if not is_mem_write(g, oi):
                        res["direct"].add(op.mem.disp)
                elif is_mem_write(g, oi):
                    res["direct"].update([op.mem.disp, op.mem.disp + 4] if op.size == 8 else [op.mem.disp])
            if g.mnemonic in ("add", "sub") and len(ops) == 2 and ops[0].type == X86_OP_REG and ops[1].type == X86_OP_IMM \
                    and img.md.reg_name(ops[0].reg) in this_regs:
                delta = ops[1].imm if g.mnemonic == "add" else -ops[1].imm
                if 0x20 <= (delta & 0xFFFFFFFF) < 0x200 and want == "write":
                    res["arith"].add(delta & 0xFFFFFFFF)
                this_regs.discard(img.md.reg_name(ops[0].reg))
            if g.mnemonic == "call":
                this_regs -= {"eax", "ecx", "edx"}
            elif ops and ops[0].type == X86_OP_REG and g.mnemonic.split(".")[0] not in ("cmp", "test", "push"):
                this_regs.discard(img.md.reg_name(ops[0].reg))
        return res
    FM_SITES = {n: [d for d, v, k in field_init_table(img, zr[(FAMILY_CTOR[n][2] if FAMILY_CTOR[n][0] == "B" else FAMILY_CTOR[n][1])][1])
                    if k.endswith("FloatMini@@")] + [0x44, 0x4C, 0x54] for n, _ in HOSTS}
    SER18 = {
        "CEffectChainLightning": ([0xA4, 0xA8, 0xAC, 0xB0, 0xB4, 0xB8], [0xBC, 0xC0]),
        "CMissileSpiritLink": ([0x20, 0x24, 0x28, 0x2C, 0x30, 0x34, 0x38, 0x3C, 0x40, 0x48, 0x50, 0x58, 0x5C, 0x60], []),
        "CMissileDrain": ([0xB8, 0xBC, 0xC0, 0xC4, 0xC8, 0xD0], []),
        "CMissileForkedLightning": ([0x20, 0x24, 0x28, 0x2C, 0x30, 0x34, 0x38, 0x3C, 0x40, 0x48, 0x50, 0x58, 0x5C, 0x60], []),
        "CMissileLightningAttack": ([0x90, 0x94, 0x98], []),
        "CMissileManaBurn": ([0xAC, 0xB0, 0xB4, 0xBC], [0x7C, 0x80]),
        "CMissileManaFlare": ([0xA4, 0xA8, 0xAC, 0xB0, 0xB4, 0xB8, 0xC0], []),
        "CRopeBase": ([0xA4, 0xA8, 0xAC], []),
    }
    hx = lambda xs: [hex(x) for x in sorted(xs)]  # noqa: E731
    note("      字段集记法：无条件字段（s18 源读出〔`push [this+D]`／`mov REG,[this+D]`〕↔ s19 写目标〔`mov/movq [this+D]`，8 字节展开〕）；")
    note("      版本门字段（s18 `lea` 取址 ↔ s19 `lea`／`add·sub` 指针算术取址）；FloatMini 在 s18 读出值域（对象址+4）、s19 以对象址")
    note("      调 `vt[0]` 赋值——归一按构造体 FloatMini vftable 写站（§8.3）。下表逐族断言两集全等。")
    for name, _ in HOSTS:
        p18, p19 = slot(name, 18), slot(name, 19)
        s18, i18 = zr[p18]
        s19, i19 = zr[p19]
        w = (n_calls_to(i18, FN_WRITE_DWORD), n_calls_to(i18, 0x6F04E170), n_calls_to(i18, 0x6F0527D0))
        r = (n_calls_to(i19, FN_READ_DWORD), n_calls_to(i19, 0x6F04D4C0), n_calls_to(i19, 0x6F0527B0))
        t18, t19 = track_this(i18, "read"), track_this(i19, "write")
        u19 = t19["direct"] | {d + 4 for d in t19["lea"] if d in FM_SITES[name]}
        g19 = (t19["lea"] - set(FM_SITES[name])) | t19["arith"]
        gate18 = any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 6000 for g in i18 for op in g.operands)
        gate19 = any(op.type == X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 6000 for g in i19 for op in g.operands)
        chk(f"f7.{name}.ser_mirror", sorted(t18["direct"]) == SER18[name][0] and sorted(t18["lea"]) == SER18[name][1]
            and sorted(u19) == SER18[name][0] and sorted(g19) == SER18[name][1] and w[0] >= 1 and r[0] >= 1
            and gate18 == gate19 == bool(SER18[name][1])
            and (n_calls_to(i18, 0x6F4D00C0) >= 1 or p18 == 0x6F4D00C0),
            f"18u={hx(t18['direct'])} 18g={hx(t18['lea'])} 19u={hx(t19['direct'])} 19lea={hx(t19['lea'])} 19arith={hx(t19['arith'])}")
        note(f"      {name:<26} s18 {p18:#x} {s18}B 无条件字段 {hx(t18['direct'])}"
             + (f"／门字段 {hx(t18['lea'])}" if t18["lea"] else "")
             + f"（写 dword {w[0]}／写 4B {w[1]}／写 float {w[2]}）")
        note(f"      {'':<26} s19 {p19:#x} {s19}B 写目标 {hx(t19['direct'])}"
             + (f"／FloatMini 对象址 {hx(d for d in t19['lea'] if d in FM_SITES[name])}" if t19["lea"] & set(FM_SITES[name]) else "")
             + (f"／门字段 {hx(g19)}" if g19 else "")
             + f"（读 dword {r[0]}／读 4B {r[1]}／读 float {r[2]}）")
    note("      版本门形：`DAT_6fbe4374＝{版本 6000, −1, 字段指针}`（分配携 \"…/CSaveGame.h\" 行 0x9d），写出侧 `6000 <= FUN_6f2f20e0()`")
    note("      才写字段；读入侧对称。SpiritLink／ForkedLightning 的 s18/s19＝CRope 基体本身（继承，字段集为 CRope 层 14 域）；")
    note("      s19 存储目标里的 FloatMini 对象址（+0x44/+0x4c/+0x54）对应 s18 读出的值域（+0x48/+0x50/+0x58）。")
    # 7.3 s17
    note("  §7.3 s17 调试转储组成（I＝IntMini FUN_6f039810／R＝RefMini FUN_6f043ff0／F＝FloatMini FUN_6f03ac00／B＝CRope 基转储）")
    def dump_seq(ins):
        out = []
        for g in ins:
            t = direct_target(g)
            if g.mnemonic != "call" or t is None:
                continue
            out.append({FN_DUMP_INT: "I", FN_DUMP_REF: "R", FN_DUMP_FLOAT: "F", 0x6F4A3A30: "B"}.get(t, "?"))
        return "".join(out)
    b17 = dump_seq(zr[0x6F4A3A30][1])
    chk("f7.base_dump_seq", b17 == "IRRIIFFFII", b17)
    note(f"      CRope 基转储 FUN_6f4a3a30 {zr[0x6F4A3A30][0]}B：{b17}")
    for name, _ in HOSTS:
        q = dump_seq(zr[slot(name, 17)][1])
        note(f"      {name:<26} s17 {slot(name, 17):#x} {zr[slot(name, 17)][0]}B：{q}")
    note("      FUN_6f043ff0（RefMini 转储器，本窗 raw f）：FUN_6f1a7bf0(p,\"[RefMini]\")；FUN_6f1a7bf0(p,\"    t[%u] b[%u]\",this[0],this[1])。")
    # ══ §8 对象域 ══
    note("")
    note("§8 对象域（InstanceGenerator 三槽表语义／分配器静态实例／构造链／字段初值表）")
    note("  §8.1 InstanceGenerator<F> 三槽表（表头 8＋表尾 8 计 16 行；ManaBurn 表尾 IG 表与 ManaFlare 表头 IG 表同址，实 15 张）")

    def getter_imm(a):
        return imm_ret(a)

    def ig_shape(slots):
        out = []
        for i, a in enumerate(slots):
            sz, ins = zr[a]
            out.append((a, sz, len(ins), call_seq(img, ins), ins))
        return out
    ig_tables = []
    for name, _ in HOSTS:
        ig_tables.append(("表头", name, fam[name]["igv"], fam[name]["igslots"]))
        v0 = fam[name]["tail"]["vfts"][0]
        if v0["name"].startswith(".?AV?$InstanceGenerator@"):
            ig_tables.append(("表尾", v0["name"][len(".?AV?$InstanceGenerator@V"):].split("@")[0], v0["vft"], v0["slots"]))
    shape_ok = 0
    for side, cname, vft, slots in ig_tables:
        sh = ig_shape(slots)
        s0, s1, s2 = sh
        # slot0: [getter][alloc][ctor]（A）或 [getter][wrapper]（B）
        c0 = [direct_target(g) for g in s0[4] if g.mnemonic == "call" and direct_target(g)]
        kind = "A" if FN_ALLOC in c0 else ("B" if len(c0) == 2 else "?")
        # slot1: 虚调 vt+4(flag 0) → getter → 归还池
        ok1 = 4 in vcall_slots(s1[4]) and n_calls_to(s1[4], FN_FREE) == 1 and len(c0) >= 1 and any(
            direct_target(g) == c0[0] for g in s1[4])
        ok2 = n_calls_to(s2[4], FN_FREE_ALL) == 1 and any(direct_target(g) == c0[0] for g in s2[4]) \
            and any(op.type == X86_OP_IMM and 0x6F000000 <= (op.imm & 0xFFFFFFFF) < 0x6FD00000 and img.va2off(op.imm & 0xFFFFFFFF) is not None
                    and (cstr(img, op.imm & 0xFFFFFFFF, 96) or b"").startswith(b".?AV") for g in s2[4] for op in g.operands)
        ok0 = kind in ("A", "B") and getter_imm(c0[0]) is not None
        shape_ok += 1 if (ok0 and ok1 and ok2) else 0
        note(f"      {side}IG {cname:<24} 表={vft:#x} s0={s0[0]:#x}({s0[1]}B,{kind}) s1={s1[0]:#x}({s1[1]}B) s2={s2[0]:#x}({s2[1]}B)")
    chk("f8.ig_shapes", shape_ok == len(ig_tables) == 16, f"{shape_ok}/{len(ig_tables)}")
    note("      三槽语义（16 行形一致）：s0＝创建实例〔取分配器→按 RTTI 名分配（FUN_6f04d150，CDataAllocator::Allocate")
    note("        E-0017/E-0055）→构造〕；s1＝销毁实例〔`vt[1](0)` 析构→FUN_6f04d1f0 归还池 E-0017〕；")
    note("        s2＝清空池〔携类 RTTI 名调 FUN_6f04d0f0 整池释放 E-0226〕。")
    note("  §8.2 八族构造链（自表头 IG s0 机械提取）")
    ctor_site = {}
    for name, _ in HOSTS:
        s0a = fam[name]["igslots"][0]
        sz, ins = zr[s0a]
        c0 = [direct_target(g) for g in ins if g.mnemonic == "call" and direct_target(g)]
        inst = getter_imm(c0[0])
        kind, ctor, wrap = FAMILY_CTOR[name][:3]
        if kind == "A":
            got_ctor = c0[-1]
        else:
            w = c0[1]
            wins = zr[w][1]
            got_ctor = None
            for k, g in enumerate(wins):
                if g.mnemonic == "call" and direct_target(g) == FN_ALLOC:
                    for h in wins[k:]:
                        if h.mnemonic == "call" and direct_target(h) not in (FN_ALLOC,):
                            got_ctor = direct_target(h)
                            break
                    break
            ctor_site[name] = field_init_table(img, wins)
        chk(f"f8.ctor.{name}", c0[1] == (FN_ALLOC if kind == "A" else wrap) and got_ctor == ctor and inst == FAMILY_CTOR[name][3]
            and sz == (104 if kind == "A" else 16), f"{[hex(x) for x in c0]} ctor={got_ctor and hex(got_ctor)} inst={inst and hex(inst)}")
        base_calls = n_calls_to(zr[ctor][1], FN_CROPE_CTOR)
        note(f"      {name:<26} IG.s0 {s0a:#x} 形{kind}：取值体 {c0[0]:#x}→分配器静态实例 {inst:#x}"
             + (f" → FUN_6f04d150 分配 → ctor {ctor:#x}；ctor 内调 CRope 构造 FUN_6f48e4f0×{base_calls}" if kind == "A"
                else f" → 创建包装体 {wrap:#x}〔分配→ctor {ctor:#x}＝CRope 构造体本身→内联字段初始化〕"))
    note("      A 形（6 族）＝SEH 框〔取值体→`push −2; push 类 RTTI 名; push 0; lea ecx,[eax+4]; call FUN_6f04d150`→`test esi,esi; mov ecx,esi; call ctor`〕；")
    note("      B 形（SpiritLink／ForkedLightning）＝16B 短体〔`push 0; call 取值体; lea ecx,[eax+4]; call 创建包装体`→`ret`〕，")
    note("      包装体内分配携类 RTTI 名并 `ret 4`；其 ctor 调用即 CRope 构造体 FUN_6f48e4f0（族层无独立构造体调用，字段初始化内联于包装体）。")
    note("  §8.3 字段初值表（立即数直写 `mov [reg+disp], imm32` 与经寄存器的全局装载写逐站；vftable 类名经 COL 解析；排除栈基址）")
    note(f"      CRope 构造体 FUN_6f48e4f0 [0x6f48e4f0,0x{FN_CROPE_CTOR + zr[FN_CROPE_CTOR][0]:x}) {zr[FN_CROPE_CTOR][0]}B：")
    for d, v, k in field_init_table(img, zr[FN_CROPE_CTOR][1]):
        note(f"          +{d:#05x} = {k} ({v:#x})")
    for name, _ in HOSTS:
        kind, ctor, wrap = FAMILY_CTOR[name][:3]
        if kind == "A":
            site, sz, tab = ctor, zr[ctor][0], field_init_table(img, zr[ctor][1])
        else:
            site, sz, tab = wrap, zr[wrap][0], ctor_site[name]
        vf = [(d, k) for d, v, k in tab if k.startswith("vftable:")]
        timers = [d for d, k in vf if k.endswith("CAgentTimer@@")]
        chk(f"f8.fields.{name}", any(k == "vftable:.?AV" + name + "@@" for d, v, k in tab), str(vf))
        note(f"      {name} {'ctor' if kind == 'A' else '创建包装体'} {site:#x} {sz}B：vftable 写站 " +
             "，".join(f"+{d:#x}={k[8:].replace('.?AV', '').replace('@@', '')}" for d, k in vf) +
             "；CAgentTimer 子对象 " + "，".join("+%#x" % d for d in timers))
        note("          " + "；".join(f"+{d:#x}={k}" for d, v, k in tab if not k.startswith("vftable")))
    note("      ⇒ 对象布局（构造期可证部分）：+0x00 vftable；+0x0c/+0x10 与 +0x24/+0x28、+0x30/+0x34＝−1 哨兵句柄域（后者两对即启动体解析")
    note("        所写的对象句柄对，§6.4）；+0x44/+0x4c/+0x54＝三个 FloatMini（值域 +0x48/+0x50/+0x58 初值 DAT_6fbb81d4＝0.0f）；")
    note("        +0x64＝CAgentTimer；族层内嵌对象随族而异（ChainLightning／CRopeBase CAgentTimer +0x7c、+0x90；ManaBurn +0x84、+0x98")
    note("        与 FloatMini +0xb8；ManaFlare +0x78、+0x8c 与 FloatMini +0xbc；Drain +0x78、+0x8c、+0xa0 与 FloatMini +0xcc；")
    note("        SpiritLink／ForkedLightning／LightningAttack 仅 +0x7c）——与 §7.1 的 s14/15 转发目标逐族对合；")
    note("        记录索引字段（§5.3）不在任何构造体初始化站内（写方＝启动体 s41，§6.4 已断言）。")

    # ══ §9 零浮点常量 ══
    note("")
    note("§9 零浮点常量 DAT_6fbb81d4／DAT_6fbb81d8（EV7 §H3「运行期初值与写方」收窄）")
    dsec = img.sec(".data")
    raw_end = dsec[1] + min(dsec[2], dsec[4])
    chk("f9.beyond_raw", raw_end == 0x6FBB8000 and img.va2off(DAT_ZERO_A) is None and img.va2off(DAT_ZERO_B) is None
        and DAT_ZERO_A >= raw_end and DAT_ZERO_B >= raw_end, hex(raw_end))
    note(f"    .data 虚拟大小 {dsec[2]:#x} > 原始 {dsec[4]:#x}：原始数据覆盖 VA [0x{dsec[1]:x}, {raw_end:#x})；两址 {DAT_ZERO_A:#x}／{DAT_ZERO_B:#x}")
    note("      落在其后 ⇒ 按 PE 节语义装载时零填充，静态初值＝0x00000000（float 0.0f）——静态可证，非运行期未知量。")
    CENSUS = {DAT_ZERO_A: dict(value_read=2063, compare=562, addr_of=961, write=0, other=0,
                               prop_read=41, prop_push=25, prop_spill=1, prop_write=0, prop_other=0),
              DAT_ZERO_B: dict(value_read=144, compare=27, addr_of=245, write=0, other=0,
                               prop_read=21, prop_push=5, prop_spill=0, prop_write=0, prop_other=0)}
    BYTE = {DAT_ZERO_A: 3611, DAT_ZERO_B: 418}
    SCAN = {DAT_ZERO_A: 142, DAT_ZERO_B: 58}
    for tgt in (DAT_ZERO_A, DAT_ZERO_B):
        refs = xref.get(tgt, [])
        k = xref_census(img, refs, tgt)
        b = byte_write_bound(img, tgt)
        ns, flagged = reg_forward_write_scan(img, refs, tgt)
        chk(f"f9.census.{tgt:#x}", k == CENSUS[tgt] and sum(k.values()) == len(refs), f"{k} n={len(refs)}")
        chk(f"f9.byte_bound.{tgt:#x}", b["hits"] == BYTE[tgt] and b["write_forms"] == 0
            and b["mov_abs_imm"] == 0 and b["mov_abs_eax"] == 0 and b["mov_abs_reg"] == 0 and b["movss_abs"] == 0
            and b["rmw_imm"] == 0 and b["incdec_ff"] == 0, str(b))
        chk(f"f9.reg_forward.{tgt:#x}", ns == SCAN[tgt] and not flagged, f"sites={ns} flagged={flagged[:4]}")
        note(f"    {tgt:#x}：Ghidra xrefs {len(refs)} 站 ⇒ 值读 {k['value_read']}／比较基 {k['compare']}／取址 {k['addr_of']}／"
             f"其他 {k['other']}／**写 {k['write']}**；传播引用站（引用挂在间址读/传址指令上）{sum(v for kk, v in k.items() if kk.startswith('prop_'))}"
             f"＝间址读 {k['prop_read']}／地址压栈 {k['prop_push']}／地址存栈 {k['prop_spill']}／**间址写 {k['prop_write']}**／其他 {k['prop_other']}")
        note(f"      字节级（第二通道）：LE 字节在 .text 命中 {b['hits']} 处；以该址为目标操作数的直接写/RMW 指令型全零"
             f"（mov[abs],imm {b['mov_abs_imm']}／mov[abs],eax {b['mov_abs_eax']}／mov[abs],r {b['mov_abs_reg']}／movss[abs] {b['movss_abs']}"
             f"／81·83 RMW 组 {b['rmw_imm']}／ff inc·dec 组 {b['incdec_ff']}）")
        note(f"      前向数据流：`mov REG, offset` {ns} 站，REG 被重写／被 call 破坏／函数结束前经 REG 回写 0 站")
    note("    ⇒ 两址在全 .text 只读：作 `comiss/ucomiss xmm0,[addr]` 比较基、`mov/movss` 值装载、`push offset` 作 float* 实参；")
    note("      直接写 0（Ghidra 引用全操作数＋字节级直接写指令型双通道）、经寄存器回写 0。用法三类：CRope 构造 FloatMini 初值（+0x48/+0x50/+0x58）、")
    note("      s36 周期常量（Drain／CRopeBase 分支）、基启动比较基 `0.0f < 首参` 与 FUN_6f6b1660 出参缺省值。")
    note("      余项（沿留）：取址传参（压栈/作 this）后的被调方是否回写未逐 callee 核；按比较基/初值用法读作常量 0.0f。")
    uses_fast = [g.address for g in zr[0x6F66EDB0][1] for op in g.operands
                 if op.type == X86_OP_MEM and op.mem.base == 0 and op.mem.index == 0 and (op.mem.disp & 0xFFFFFFFF) in (DAT_ZERO_A, DAT_ZERO_B)]
    chk("f9.fastpath_value_reads", uses_fast == [0x6F66EDC4, 0x6F66EDD1], str([hex(x) for x in uses_fast]))
    note(f"      EV7 快路 FUN_6f66edb0：0x6f66edc4 `mov eax,[0x6fbb81d4]`→存 [ebp-0x24]（0x6f66edcb）/[ebp-0x20]（0x6f66edce）；"
         "0x6f66edd1 `mov eax,[0x6fbb81d8]`→存 [ebp-0x1c]（0x6f66edd6）＝本地零向量 (0.0f,0.0f,0.0f)。")

    # ══ §10 记法裁定 ══
    note("")
    note("§10 记法裁定（归属窗裁决；摘要与详情档旧句不改字节，以本节为准）")
    end13, n13 = linear_coverage(img, GL_SLOT13[0])
    g13 = pinfo.get(GL_SLOT13[0], {}).get("total")
    chk("f10.slot13_154B", end13 == GL_SLOT13[1] == GL_SLOT13[0] + 154 and img.data[img.va2off(end13): img.va2off(end13) + 6] == b"\xcc" * 6
        and g13 == 154, f"end={end13:#x} n={n13} gh={g13}")
    note(f"  §10.1 GL slot13：体 [0x6f0e7440,{end13:#x})＝154B／{n13} 条指令，后随 int3×6；Ghidra total_bytes={g13}（job i）三方一致。")
    note("        裁定＝154B（EV5 记法「157B」不成立；EV6 §D／EV7 §E 定谳维持）。")
    nt, endt = 0, STRIP_TAIL[0]
    off_t = img.va2off(STRIP_TAIL[0])
    for ins in img.md.disasm(img.data[off_t: off_t + (STRIP_TAIL[1] - STRIP_TAIL[0]) + 16], STRIP_TAIL[0]):
        if ins.address >= STRIP_TAIL[1]:
            break
        nt += 1
        endt = ins.address + ins.size
    chk("f10.strip_tail_407B", endt == STRIP_TAIL[1] and endt - STRIP_TAIL[0] == 407 and nt == 90, f"end={endt:#x} n={nt}")
    note(f"  §10.2 slot5 尾段：窗 [0x6f87ada8,{endt:#x}) 线性覆盖 {endt - STRIP_TAIL[0]}B／{nt} 条＝端点差 407B（EV7 §F 定谳维持；EV6「245B」不成立）。")
    pat = struct.pack("<I", TAG_UNIT_DWORD)
    ntag = img.data.count(pat)
    nsw = img.data.count(b"u3sw+")
    chk("f10.4cc_u3w", ntag == 3 and nsw == 0 and pat == b"u3w+", f"{ntag} {nsw}")
    note(f"  §10.3 型签：imm32 {TAG_UNIT_DWORD:#010x}→LE `{pat.decode()}`（4 字节 4CC）全文件 {ntag} 处；五字节串 'u3sw+' 全文件 {nsw} 处（EV7 §G 定谳维持：五字符记法＝笔误）。")
    end3, n3 = linear_coverage(img, GL_SLOT3_BEGIN)
    p3 = pinfo.get(GL_SLOT3_BEGIN)
    gh3 = gh_body(pinfo, GL_SLOT3_BEGIN)
    pads3 = 0
    while img.data[img.va2off(end3) + pads3] == 0xCC:
        pads3 += 1
    rets3 = ["%#x:%s %s" % (g.address, g.mnemonic, g.op_str) for g in body_insns(img, GL_SLOT3_BEGIN)[1] if g.mnemonic == "ret"]
    chk("f10.glslot3_273B", end3 == GL_SLOT3_END_TRUE and end3 - GL_SLOT3_BEGIN == 273 and n3 == 68 and p3["total"] == 273
        and gh3[:2] == (GL_SLOT3_BEGIN, GL_SLOT3_END_TRUE) and p3["ranges"][0][1] == 0x6F0E75F0
        and rets3 == ["0x6f0e75d5:ret 0x14", "0x6f0e75ee:ret 0x14"],
        f"end={end3:#x} size={end3 - GL_SLOT3_BEGIN} n={n3} gh={p3['total']} {rets3}")
    note(f"  §10.4 GL vt slot3 体 [0x6f0e74e0,{end3:#x})＝{end3 - GL_SLOT3_BEGIN}B（0x{end3 - GL_SLOT3_BEGIN:x}）／{n3} 条指令；")
    note(f"        ret 站 {rets3}（末站 3B 止于 {end3:#x}），后随 int3×{pads3}；Ghidra range [0x6f0e74e0, 0x6f0e75f0]（含端）total_bytes={p3['total']}。")
    note("        裁定＝273B：①摘要 §5.3「377B」系探针 note() 手写字面量（探针从未机械计算该长度，无依据）；")
    note("        ②EV7 详情档 §E 端点记法「[0x6f0e74e0, 0x6f0e75f0)」及「端点差 0x110＝272B」差 1——把 Ghidra 含端 range.end 当开区间；")
    note("        ③W7 产品常量 GL_SLOT3_BODY_BEGIN/END 与 W8 审计句沿用 272B ⇒ 勘正候选（归写码窗：END 0x6f0e75f0→0x6f0e75f1，长度 272→273）。")
    d3 = gh_body(pinfo, 0x6F0EBF70)
    note(f"        参照：D3d slot3 体 0x6f0ebf70 Ghidra total_bytes={p3 and pinfo.get(0x6F0EBF70, {}).get('total')}（含端 range.end {d3[1] - 1:#x}）。")
    note("        同源先例：slot13 的「157B」同类（Ghidra 含端 0x6f0e74d9 → 端点 0x6f0e74da＝154B）。")

    # ══ 汇总 ══
    note("")
    note("== 汇总 ==")
    note("  对账：任务书①②③④＋⑥a/b/c＝EV7（第69轮）已清，零重复取证；实体面＝EV7 §H1＋§H5。")
    note("  表界：八族主表 COL 锚定 42 槽（Drain 43）；表头紧邻 InstanceGenerator<F> 三槽表（基址差 0x10）；表尾＝可选字符串块")
    note("        ＋邻类 IG 三槽表＋邻类主表；跨档槽号换算＝WSIM 普查行槽号 −4。")
    note("  基表：CRope 0x6f9b618c 41 槽；八族＝41 槽继承/覆写＋新增 s41 启动体；18 差异槽 129 体＝122 族覆写体＋7 CRope 基值体（多族同址全为继承）。")
    note("  槽体：八族 42 槽全表闭合（共享 24＋差异 129＋Drain s42）；零桥体界＝Ghidra 体界全等；42 槽语义总表见 §4.1。")
    note("  生命周期：s41 启动（基启动→建闪电记录→装回调 s39→注册 0xd01d2/0xd01d3）／s3 分派／s13 取消／X 结束／s15 卸离；")
    note("        周期事件 0xd01a3→s38（EV7 共享前驱体＝周期更新）。")
    note("  对象域：IG 三槽＝创建/销毁/清空池；八族 ctor 与分配器静态实例表；CRope 构造体字段初值表；FloatMini/CAgentTimer 内嵌。")
    note("  零浮点：DAT_6fbb81d4/81d8 装载初值 0（PE 零填充），全 .text 只读（直接写 0）。")
    note("  记法：slot13 154B／slot5 尾段 407B／4CC 'u3w+' 维持；GL slot3＝273B（377B 与 272B 均不成立，归写码窗勘正）。")
    note("")
    npass = sum(1 for _, okk, _ in checks if okk)
    nfail = len(checks) - npass
    note(f"PASS {npass}/{npass + nfail}")
    return "\n".join(lines) + "\n", checks


def main():
    do_write = "--write" in sys.argv
    do_check = "--check" in sys.argv
    img = Img(GAME)
    dec, pinfo, xref = load_raw()
    text, checks = build(img, dec, pinfo, xref)
    for name, okk, detail in checks:
        if not okk:
            sys.stderr.write("FAIL %s: %s\n" % (name, detail))
    npass = sum(1 for _, okk, _ in checks if okk)
    nfail = len(checks) - npass
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    if do_write:
        if nfail:
            sys.stderr.write("存在 FAIL，拒绝写入摘要\n")
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written:", SUMMARY_OUT, len(text.encode("utf-8")), "B sha256", sha)
    if do_check:
        cur = open(SUMMARY_OUT, "rb").read()
        cur_sha = hashlib.sha256(cur).hexdigest()
        same = cur == text.encode("utf-8") and b"\r" not in cur
        print("CHECK %s sha256 %s%s" % ("OK" if same else "MISMATCH", cur_sha, "" if same else " (regenerated " + sha + ")"))
        if not same:
            return 2
    print(f"PASS {npass}/{npass + nfail}")
    return 0 if nfail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
