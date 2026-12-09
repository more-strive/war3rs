# probe_e0039_cmdline_472.py v1 — PLAT-EV1 启动链窗零桥探针（E-0039 增补；纯静态，零 War3.exe、零 REA 桥）
#
# 目标（任务书① FUN_6f0475a0 设备查询族残面定谳；MENU-E0337-EV2 R141 残余①移交件）：
#   A. Storm!472 本体全解（Storm.dll RVA 0x11e70；E-0039 摘要旧解码 5 条断于未覆盖 opcode 0x1b）
#      + 共享走查助手 RVA 0x11e90 全解 + Storm!474（RVA 0x11ee0）复解对拍 E-0180 记录（自检锚）。
#   B. Game.dll 全 .text 调用面普查：0x6f0475a0/0x6f0475b0/0x6f0475d0，
#      两路独立扫描（capstone 线性扫 × 原始 E8 字节扫）集合必须全等（负结论双通道）。
#   C. 逐站 ECX 开关下标分类（数值立即数/xor 清零/寄存器派生）+ 返回消费首三指令；
#      与 E-0039/E-0142 在档 11 站对账（普查不得出在档外新站，出新站即自检红）。
#   D. 选项表 0x6f952b30（9×16B）复读对拍 E-0039 钉值。
#   E. W2-③ 开档原语 0 支钉定（e0308 W2 沿留④机制面）：
#      FUN_6f1899f0 flag==0 支 FUN_6f048c10 调用站 ECX/EDX/栈参 asm；
#      FUN_6f048c10 未命中支 Storm!279 实参形（name,&data,&len,extra,flags）；
#      FUN_6f049800 关闭配对（403/280 双支）；thunk→Storm 序号导入表解析。
#      对拍在库伪码：raw out-20261110123028-e52a-basefam-xlru.json [1]（FUN_6f048c10/6f049800/6f1897f0）、
#      raw out-20261110061121-e26b-src2-qexh.json [1]（FUN_6f1899f0；其 local 命名与 asm 帧不符处按 asm 为准）。
#
# 依据：E-0039（族本体+九项名表+门控体/闸消费）、E-0142（FUN_6f027e20 五站 asm）、E-0139（设备域对账：
#       「0x6f0475a0=Storm!472 包装」记法）、E-0180（Storm!474 体记录）、E-0055 §4（FileCache 打开体）、
#       E-0026（装载域双分支）、E-0232 事实⑪（Storm!279 全链检索契约）。
# 用法: python -I probe_e0039_cmdline_472.py
# 输出确定性（无时间戳；双跑同 sha256）。capstone 5.0.7。

import hashlib
import struct
import sys

from capstone import Cs, CS_ARCH_X86, CS_MODE_32
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_OP_REG

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"
GAME = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
STORM = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Storm.dll"

WRAP_INT = 0x6F0475A0  # Storm!472 一行包装（取整数/布尔开关）
WRAP_STR = 0x6F0475B0  # Storm!474 一行包装（取字符串值）
WRAP_REG = 0x6F0475D0  # Storm!476+479 注册+解析
OPT_TABLE_VA = 0x6F952B30

# 在档 11 站（E-0039 摘要+e0142-backend-tail.txt 逐指令；普查对账基准）
KNOWN_INT_NUM = {0x6F02949C: 3, 0x6F027E62: 8, 0x6F027E95: 2, 0x6F027ED7: 0}
KNOWN_INT_SYM = {0x6F027E4F: "lea ecx, [esi + 6]", 0x6F027EC5: "mov ecx, edi"}
KNOWN_STR_NUM = {0x6F027DFC: 5, 0x6F020E5A: 4, 0x6F0294A8: 5}
KNOWN_STR_SYM = {0x6F027DD9: "lea ecx, [esi + 5]"}
KNOWN_REG = [0x6F028013]

SWITCH_NAMES = ["d3d", "opengl", "swtnl", "classic", "datadir", "loadfile", "gametype", "fullscreen", "window"]

THUNKS = {
    0x6F12069A: ("Storm!279", 279),
    0x6F1206A6: ("Storm!280", 280),
    0x6F819142: ("Storm!281", 281),
    0x6F120628: ("Storm!401", 401),
    0x6F1205CE: ("Storm!403", 403),
    0x6F1206E8: ("Storm!472", 472),
    0x6F1206EE: ("Storm!474", 474),
    0x6F1206FA: ("Storm!476", 476),
    0x6F1206F4: ("Storm!479", 479),
    0x6F120634: ("Storm!501", 501),
    0x6F1206E2: ("Storm!506", 506),
}


class Pe:
    def __init__(self, path):
        self.path = path
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        e = struct.unpack_from("<I", self.data, 0x3C)[0]
        coff = e + 4
        self.nsec = struct.unpack_from("<H", self.data, coff + 2)[0]
        optsize = struct.unpack_from("<H", self.data, coff + 16)[0]
        self.opt = coff + 20
        self.image_base = struct.unpack_from("<I", self.data, self.opt + 28)[0]
        sec = self.opt + optsize
        self.sections = []
        for i in range(self.nsec):
            off = sec + i * 40
            name = self.data[off:off + 8].rstrip(b"\0").decode("latin-1")
            vsize, va, rsize, rptr = struct.unpack_from("<IIII", self.data, off + 8)
            self.sections.append((name, va, max(vsize, rsize), rptr, rsize))

    def rva_off(self, rva):
        for name, va, size, rptr, rsize in self.sections:
            if va <= rva < va + size and rva - va < rsize:
                return rptr + (rva - va)
        return None

    def text(self):
        for t in self.sections:
            if t[0] == ".text":
                return t
        raise KeyError(".text")

    def cstr_va(self, va):
        off = self.rva_off(va - self.image_base)
        end = self.data.index(b"\0", off)
        return self.data[off:end].decode("latin-1")

    def storm_iat(self):
        """导入表 → {IAT 槽 VA: Storm 序号}（Storm.dll 按序号导入）。"""
        imp_rva = struct.unpack_from("<I", self.data, self.opt + 96 + 8)[0]
        off = self.rva_off(imp_rva)
        result = {}
        while True:
            _oft, _ts, _fc, name_rva, fthunk = struct.unpack_from("<IIIII", self.data, off)
            if name_rva == 0:
                break
            dll = self.cstr_va(self.image_base + name_rva)
            if "storm" in dll.lower():
                i = 0
                while True:
                    val = struct.unpack_from("<I", self.data, self.rva_off(fthunk) + i * 4)[0]
                    if val == 0:
                        break
                    if val & 0x80000000:
                        result[self.image_base + fthunk + i * 4] = val & 0xFFFF
                    i += 1
            off += 20
        return result


md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True
md.skipdata = True


def decode(pe, rva, n):
    off = pe.rva_off(rva)
    return list(md.disasm(pe.data[off:off + n], pe.image_base + rva))


def asm_lines(insns, iat=None):
    out = []
    for ins in insns:
        if ins.id == 0:
            out.append("%08x  .byte (skipdata)" % ins.address)
            continue
        tag = ""
        if ins.mnemonic == "call":
            if ins.operands and ins.operands[0].type == X86_OP_IMM:
                tag = " -> %#x" % ins.operands[0].imm
            elif ins.operands and ins.operands[0].type == X86_OP_MEM:
                s = ins.operands[0].mem.disp & 0xFFFFFFFF
                if iat and s in iat:
                    tag = " -> IAT Storm!%d @%#x" % (iat[s], s)
        out.append("%08x  %-8s %-30s%s" % (ins.address, ins.mnemonic, ins.op_str, tag))
    return out


def find_ecx_setup(insns, idx, reg="ecx", back=12):
    """从 call 站往前找最后一条首操作数=reg 的写指令，返回 (值或符号形, 指令文本)。"""
    for j in range(idx - 1, max(-1, idx - 1 - back), -1):
        ins = insns[j]
        if ins.id == 0 or not ins.operands:
            continue
        op0 = ins.operands[0]
        if op0.type != X86_OP_REG or ins.reg_name(op0.reg) != reg:
            continue
        if ins.mnemonic == "xor" and len(ins.operands) == 2 and ins.operands[1].type == X86_OP_REG \
                and ins.reg_name(ins.operands[1].reg) == reg:
            return 0, "%s %s" % (ins.mnemonic, ins.op_str)
        if ins.mnemonic == "mov" and ins.operands[1].type == X86_OP_IMM:
            return ins.operands[1].imm, "%s %s" % (ins.mnemonic, ins.op_str)
        return None, "%s %s" % (ins.mnemonic, ins.op_str)
    return None, "(未找到 %s 装载)" % reg


def main():
    out = []
    A = out.append
    A("PLAT-EV1 ① Storm!472/命令行包装族零桥探针（probe_e0039_cmdline_472.py v1；E-0039 增补；零桥纯静态）")
    A("")
    game = Pe(GAME)
    storm = Pe(STORM)
    checks = []

    def ck(name, cond, detail=""):
        checks.append((name, bool(cond)))
        A("[自检] %s = %s%s" % (name, "PASS" if cond else "FAIL", ("；" + detail) if detail else ""))

    A("== 0. 身份 ==")
    ck("game.sha256", game.sha256 == GAME_SHA, game.sha256)
    ck("storm.sha256", storm.sha256 == STORM_SHA, storm.sha256)
    A("Game.dll base=%08x  Storm.dll base=%08x" % (game.image_base, storm.image_base))
    iat = game.storm_iat()
    A("")

    A("== A. Storm!472 本体 + 走查助手 + Storm!474 ==")
    # A1 Storm!472（窗口恰为一函数：0x11e70..0x11e90，助手起点封界）
    body = decode(storm, 0x11E70, 0x20)
    A("Storm!472（RVA 0x11e70，stdcall ret 4，实参=[ebp+8]=开关 index）逐指令：")
    for line in asm_lines(body):
        A("  " + line)
    core472 = [b for b in body if b.mnemonic != "int3"]
    ck("A1.472 体=9 条（剔 int3 填充）且尾 ret 4", len(core472) == 9 and core472[-1].mnemonic == "ret" and core472[-1].op_str == "4")
    ck("A1.472 前四条形态", body[0].mnemonic == "push" and body[1].op_str == "ebp, esp"
       and body[2].op_str == "dword ptr [ebp + 8]"
       and body[3].mnemonic == "call" and body[3].operands[0].imm == storm.image_base + 0x11E90)
    ck("A1.472 尾三连 neg/sbb/neg=布尔归一",
       [b.mnemonic for b in body[4:7]] == ["neg", "sbb", "neg"]
       and body[4].op_str == "eax" and body[5].op_str == "eax, eax" and body[6].op_str == "eax")
    # A2 共享走查助手
    helper = decode(storm, 0x11E90, 0x11EE0 - 0x11E90)
    A("助手 RVA 0x11e90（stdcall ret 4，实参=[ebp+8]=index）逐指令：")
    for line in asm_lines(helper):
        A("  " + line)
    texts = ["%s %s" % (i.mnemonic, i.op_str) for i in helper]
    addr = {i.address: i for i in helper}
    ck("A2.助手双链头 0x15049440/0x15049434",
       "mov esi, 0x15049434" in texts and "mov eax, 0x15049440" in texts)
    ck("A2.助手头取首节点 [head+8] 与节点走查 [node+4 next]",
       "mov eax, dword ptr [eax + 8]" in texts and "mov eax, dword ptr [eax + 4]" in texts)
    ck("A2.助手 index 匹配站 node+0xc", any("cmp" == i.mnemonic and i.op_str == "dword ptr [eax + 0xc], ecx" for i in helper))
    ck("A2.助手命中支返 node+0x3c（0x15011eca）",
       0x15011ECA in addr and addr[0x15011ECA].mnemonic == "mov"
       and addr[0x15011ECA].op_str == "eax, dword ptr [eax + 0x3c]"
       and addr[0x15011ECF].mnemonic == "ret" and addr[0x15011ECF].op_str == "4")
    # A3 Storm!474 复解对拍 E-0180
    f474 = decode(storm, 0x11EE0, 0x11F70 - 0x11EE0)
    A("Storm!474（RVA 0x11ee0，stdcall ret 0xc，实参=[ebp+8]=index/[+0xc]=buf/[+0x10]=cap）逐指令：")
    for line in asm_lines(f474):
        A("  " + line)
    t474 = ["%s %s" % (i.mnemonic, i.op_str) for i in f474]
    calls474 = [i.operands[0].imm for i in f474 if i.id and i.mnemonic == "call" and i.operands
                and i.operands[0].type == X86_OP_IMM]
    ck("A3.474 内联同形走查（自持副本、不调助手）",
       "mov eax, 0x15049440" in t474 and storm.image_base + 0x11E90 not in calls474)
    ck("A3.474 值拷出 strcpy@0x1503a6c0", storm.image_base + 0x3A6C0 in calls474)
    ck("A3.474 入口 cap 断言 0x57", "push 0x57" in t474 and storm.image_base + 0x1D770 in calls474)
    ck("A3.474 命中支返 1 / miss 返 0",
       t474.count("mov eax, 1") == 1 and t474.count("xor eax, eax") >= 1)
    A("")

    A("== B. Game.dll 全 .text 调用面普查（双通道） ==")
    tname, tva, tsize, trptr, trsize = game.text()
    base = game.image_base + tva
    blob = game.data[trptr:trptr + trsize]
    wraps = {WRAP_INT: "Storm!472 布尔包装", WRAP_STR: "Storm!474 串值包装", WRAP_REG: "Storm!476+479 注册+解析"}
    c1 = {t: [] for t in wraps}
    for ins in md.disasm(blob, base):
        if ins.id and ins.mnemonic == "call" and ins.operands and ins.operands[0].type == X86_OP_IMM:
            t = ins.operands[0].imm
            if t in wraps:
                c1[t].append(ins.address)
    c2 = {t: [] for t in wraps}
    for i in range(len(blob) - 5):
        if blob[i] == 0xE8:
            t = (base + i + 5 + struct.unpack_from("<i", blob, i + 1)[0]) & 0xFFFFFFFF
            if t in wraps:
                c2[t].append(base + i)
    census = {}
    for t in sorted(wraps):
        a = sorted(c1[t])
        b = sorted(c2[t])
        census[t] = a
        A("目标 %08x（%s）：capstone 线性扫=%d 站；原始 E8 扫=%d 站；两通道全等=%s"
          % (t, wraps[t], len(a), len(b), a == b))
        for x in a:
            A("  站 %08x" % x)
        ck("B.%08x 双通道全等" % t, a == b)
    ck("B.在档 11 站全命中（零新站）",
       sorted(census[WRAP_INT] + census[WRAP_STR] + census[WRAP_REG])
       == sorted(set(KNOWN_INT_NUM) | set(KNOWN_INT_SYM) | set(KNOWN_STR_NUM) | set(KNOWN_STR_SYM) | set(KNOWN_REG)))
    A("")

    A("== C. 逐站 ECX 开关下标 + 返回消费首三指令 ==")
    def site_report(target, site):
        off = game.rva_off(site - game.image_base)
        insns = list(md.disasm(game.data[off - 96:off + 40], site - 96))
        idx = next(k for k, ins in enumerate(insns) if ins.address == site)
        val, text = find_ecx_setup(insns, idx)
        nxt = insns[idx + 1:idx + 4]
        nxt_s = "; ".join("%s %s" % (i.mnemonic, i.op_str) for i in nxt if i.id)
        A("站 %08x -> %08x：ECX 装载=[%s]（值=%s）；消费首三=[%s]"
          % (site, target, text, ("数值 %d" % val) if isinstance(val, int) else ("符号形" if val is None else "数值 %d" % val), nxt_s))
        return val, text, nxt_s
    for site, expect in sorted(KNOWN_INT_NUM.items()):
        val, text, _ = site_report(WRAP_INT, site)
        ck("C.int %08x ECX=%d" % (site, expect), val == expect, text)
    for site, expect in sorted(KNOWN_INT_SYM.items()):
        val, text, _ = site_report(WRAP_INT, site)
        ck("C.int %08x 符号形「%s」" % (site, expect), val is None and text == expect, "")
    for site, expect in sorted(KNOWN_STR_NUM.items()):
        val, text, _ = site_report(WRAP_STR, site)
        ck("C.str %08x ECX=%d" % (site, expect), val == expect, text)
    for site, expect in sorted(KNOWN_STR_SYM.items()):
        val, text, _ = site_report(WRAP_STR, site)
        ck("C.str %08x 符号形「%s」" % (site, expect), val is None and text == expect, "")
    for site in KNOWN_REG:
        site_report(WRAP_REG, site)
    A("逐站消费注（在档互证）：0x27e4f/0x27e62/0x27e95/0x27ec5/0x27ed7 五站=E-0142 FUN_6f027e20 渲染闸选择器"
      "（TEST EAX,EAX 布尔消费序在档）；0x2949c=版本闸 -classic→EBX；0x20e5a=归档闸 -datadir→Storm!270；"
      "0x27dd9/0x27dfc=语言/回放段 -gametype/-loadfile；0x294a8=版本闸 -loadfile→.w3g 嗅探；0x28013=门控体主运行段注册站。")
    A("")

    A("== D. 选项表 0x6f952b30 复读 ==")
    rows = []
    for i in range(9):
        raw = game.data[game.rva_off(OPT_TABLE_VA - game.image_base) + i * 16:
                        game.rva_off(OPT_TABLE_VA - game.image_base) + i * 16 + 16]
        flags, index = struct.unpack_from("<II", raw, 0)
        nameva = struct.unpack_from("<I", raw, 8)[0]
        rows.append((flags, index, game.cstr_va(nameva)))
        A("  [%d] flags=%08x index=%d name='%s'" % (i, flags, index, game.cstr_va(nameva)))
    ck("D.九项名序", [r[2] for r in rows] == SWITCH_NAMES, "")
    ck("D.带值 flags=0x20000 恰 index 4/5/6",
       [r[2] for r in rows if r[0] & 0x20000] == ["datadir", "loadfile", "gametype"], "")
    A("")

    A("== E. W2-③ 开档原语 0 支钉定（e0308 W2 沿留④机制面） ==")
    for thunk, (label, ordinal) in sorted(THUNKS.items()):
        off = game.rva_off(thunk - game.image_base)
        b = game.data[off:off + 6]
        ok = b[0] == 0xFF and b[1] == 0x25
        slot = struct.unpack_from("<I", b, 2)[0] if ok else 0
        ck("E.thunk %08x=%s" % (thunk, label), ok and iat.get(slot) == ordinal,
           "jmp [%08x]" % slot if ok else "非 jmp [imm]")
    # E1 FUN_6f1899f0（ECX=doc, EDX=path, 栈参 flag）
    f = decode(game, 0x6F1899F0 - game.image_base, 0x6F189B40 - 0x6F1899F0)
    A("FUN_6f1899f0 关键站（体全文见在库 raw e26b[1] 伪码；asm 帧与 Ghidra local 命名出入处按本 asm 为准）：")
    addr = {i.address: i for i in f if i.id}
    A("  0x6f189a06..15  push 0x104/push edx/push &buf(ebp-0x108)/call 0x6f120634=Storm!501(dst,src,cap)")
    A("  0x6f189a3c..43  _ismbcspace=[0x6f94e3dc] IAT 尾空白倒扫")
    A("  0x6f189a84..9b  flag≠0 支 Storm!281(0,&buf,&data(ebp-0x10c),&len(ebp-0x110),1,1,0) 经 thunk 0x6f819142")
    A("  0x6f189aa2..b1  flag==0 支 push 1(mode)/push &len(ebp-0x110)/lea edx,[ebp-0x10c](数据出参)/lea ecx,[ebp-0x108](名)→call FUN_6f048c10")
    A("  0x6f189ad4..e2  成功尾 FUN_6f1897f0(ECX=doc, EDX=[ebp-0x10c] 数据, push [ebp-0x110] 长度)")
    A("  0x6f189afa..b05 flag==0 关闭 FUN_6f049800(ECX=[ebp-0x10c] 数据, EDX=1)")
    ck("E1.6f1899f0 flag==0 支 ECX=buf@ebp-0x108", addr.get(0x6F189AAB) is not None
       and addr[0x6F189AAB].op_str == "ecx, [ebp - 0x108]")
    ck("E1.6f1899f0 flag==0 支 EDX=&data@ebp-0x10c", addr.get(0x6F189AA5) is not None
       and addr[0x6F189AA5].op_str == "edx, [ebp - 0x10c]")
    ck("E1.6f1899f0 栈参（&len@ebp-0x110, mode=1）", addr.get(0x6F189AA2) is not None
       and addr[0x6F189AA2].op_str == "1"
       and addr.get(0x6F189A66) is not None and addr[0x6F189A66].op_str == "eax, [ebp - 0x110]"
       and addr.get(0x6F189AA4) is not None and addr[0x6F189AA4].op_str == "eax")
    ck("E1.6f1899f0 call FUN_6f048c10@0x6f189ab1",
       addr.get(0x6F189AB1) is not None and addr[0x6F189AB1].operands[0].imm == 0x6F048C10)
    ck("E1.6f1899f0 flag≠0 支 thunk 0x6f819142=Storm!281",
       addr.get(0x6F189A9B) is not None and addr[0x6F189A9B].operands[0].imm == 0x6F819142)
    ck("E1.成功尾 FUN_6f1897f0 站@0x6f189ae2（EDX=数据/push 长度）",
       addr.get(0x6F189AD4) is not None and addr[0x6F189AD4].op_str == "dword ptr [ebp - 0x110]"
       and addr.get(0x6F189ADA) is not None and addr[0x6F189ADA].op_str == "edx, dword ptr [ebp - 0x10c]"
       and addr[0x6F189AE2].operands[0].imm == 0x6F1897F0)
    ck("E1.关闭站 FUN_6f049800@0x6f189b05（ECX=数据/EDX=1）",
       addr.get(0x6F189AFA) is not None and addr[0x6F189AFA].op_str == "ecx, dword ptr [ebp - 0x10c]"
       and addr.get(0x6F189B00) is not None and addr[0x6F189B00].op_str == "edx, 1"
       and addr[0x6F189B05].operands[0].imm == 0x6F049800)
    # E2 FUN_6f048c10（ECX=名, EDX=&数据出参, 栈 [&长度出参, mode]）
    f = decode(game, 0x6F048C10 - game.image_base, 0x6F048D40 - 0x6F048C10)
    A("FUN_6f048c10 关键站（体全文见在库 raw e52a[1] 伪码）：")
    A("  0x6f048c31   EnterCriticalSection(0x6fbb8434) 经 FUN_6f1577e0")
    A("  0x6f048c3c   缓存单例 ECX=0x6fbb8474 → FUN_6f04c1d0(名) 查找")
    A("  0x6f048c55   未命中∨缓存禁用（cmp [0x6fbb8430],eax）→ 0x6f048d13 回落支")
    A("  0x6f048d13..1a  回落支 push 0(flags)/push 1(extra)/push &len(edi=[ebp+8])/push &data(esi=EDX)/push 名(ebx=ECX)"
      "→ call 0x6f12069a=Storm!279")
    A("  0x6f048d22   LeaveCriticalSection(0x6fbb8434) 经 FUN_6f158440；ret 8")
    addr = {i.address: i for i in f if i.id}
    ck("E2.缓存单例 0x6fbb8474", any(i.mnemonic == "mov" and i.op_str == "ecx, 0x6fbb8474" for i in f if i.id))
    ck("E2.临界区 0x6fbb8434 进/出",
       any(i.op_str == "ecx, 0x6fbb8434" for i in f if i.id))
    ck("E2.缓存禁用门 [0x6fbb8430]", any(i.op_str == "dword ptr [0x6fbb8430], eax" for i in f if i.id))
    ck("E2.Storm!279 回落站@0x6f048d1a（实参 名,&data,&len,1,0）",
       addr.get(0x6F048D13) is not None and addr[0x6F048D13].op_str == "0"
       and addr[0x6F048D15].op_str == "1"
       and addr[0x6F048D17].op_str == "edi"
       and addr[0x6F048D18].op_str == "esi"
       and addr[0x6F048D19].op_str == "ebx"
       and addr[0x6F048D1A].operands[0].imm == 0x6F12069A)
    ck("E2.ret 8", addr.get(0x6F048D35) is not None and addr[0x6F048D35].op_str == "8")
    # E3 FUN_6f049800
    f = decode(game, 0x6F049800 - game.image_base, 0x40)
    A("FUN_6f049800 关键站（体全文见在库 raw e52a[1] 伪码；asm 补钉实参形）：")
    A("  cmp [0x6fbb8430],0 / test edx,edx → 双门后：403 支=Storm!403(ECX=数据, \"FileCache.cpp\", 0x2aa, EDX)"
      " 经 0x6f1205ce；280 支=Storm!280(ECX=数据) 经 0x6f1206a6")
    addr = {i.address: i for i in f if i.id}
    ck("E3.双门与两支",
       any(i.op_str == "dword ptr [0x6fbb8430], 0" for i in f if i.id)
       and addr.get(0x6F049819) is not None and addr[0x6F049819].operands[0].imm == 0x6F1205CE
       and addr.get(0x6F049825) is not None and addr[0x6F049825].operands[0].imm == 0x6F1206A6)
    ck("E3.释放注 FileCache.cpp@0x6f952d00", game.cstr_va(0x6F952D00) == "FileCache.cpp")
    A("")

    A("== F. 机制链结论（登记面，非新事实） ==")
    A("Storm!472(index)=布尔存在查询（助手返 node+0x3c 值串指针，非零→1，否则 0）；九项开关全部经此二包装消费：")
    A("  index 0=d3d/1=opengl/2=swtnl/7=fullscreen/8=window → FUN_6f027e20 渲染闸选择器（E-0142 在档）；")
    A("  index 3=classic → 版本闸 0x29470（E-0039 在档）；index 4=datadir → 归档闸 0x20e20→Storm!270；")
    A("  index 5=loadfile → 版本闸 .w3g 嗅探＋语言/回放段 0x27dd0；index 6=gametype → 语言/回放段 strtol。")
    A("全镜像调用面恰 11 站、零在档外新站（B 双通道）；「设备查询族查询 0/1/2/7/8」标签勘正=命令行开关号查询，")
    A("查询号=Storm!476 注册表 0x6f952b30 物理序，非设备能力查询。")
    A("W2-③ 0 支机制链（装配 E-0337-EV2 ②/FUN_6f6d7d60→FUN_6f18b1d0(doc,path,0)）：")
    A("  FUN_6f1899f0(ECX=doc,EDX=path,flag=0) → Storm!501 拷名+尾空白裁剪 → FUN_6f048c10(ECX=名,EDX=&data,&len,1)")
    A("  → FileCache(0x6fbb8474) 命中=缓存拷贝/借用；未命中∨缓存禁用([0x6fbb8430]==0) → Storm!279(名,&data,&len,1,0)")
    A("  = archive=NULL 全链检索（E-0232 事实⑪）按 E-0003/E-0044 覆盖序可达安装档 → 成功 FUN_6f1897f0 解析 PROFILE")
    A("  → 关闭 Storm!280(数据)（缓存禁用∧数据空时 Storm!403(\"FileCache.cpp\",0x2aa) 释放支）。")
    A("")

    bad = [n for n, ok in checks if not ok]
    A("== 自检汇总 ==")
    A("checks=%d pass=%d fail=%d" % (len(checks), len(checks) - len(bad), len(bad)))
    if bad:
        A("FAIL: " + ", ".join(bad))
        sys.stdout.write("\n".join(out) + "\n")
        sys.stdout.write("SUMMARY_SHA256=FAIL\n")
        return 1
    text = "\n".join(out) + "\n"
    sys.stdout.buffer.write(text.encode("utf-8"))
    sys.stdout.buffer.write(b"SUMMARY_SHA256=" + hashlib.sha256(text.encode("utf-8")).hexdigest().encode("ascii") + b"\n")
    return 0


if __name__ == "__main__":
    sys.stdout = __import__("io").TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace", newline="\n")
    sys.exit(main())
