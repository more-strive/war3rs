# -*- coding: utf-8 -*-
"""UI/Audio/Render 尾项静态探针（2026-12-03，纯取证窗）。

覆盖三问（零桥 PE32 + Capstone 真字节，不启动任何进程）：
  Q1 TR-WIN E-0169：四类别键 0x40090067/68/0x400e0064/65 注册站/触发源/派发消费链；
     粘滞字写方带（E-0198④ 复核为 FDF setup-apply 6f0932b0 站）。
  Q2 TR-AUDIO E-0279：FUN_6f33bc20 全部 E8 调用站→标签权威表（含 b500/b4f0/b330
     包装与动态标签构建体）；SoundInfo 主指针数组遍历体（7 槽环）与 .slk 扩展名拼接体；
     死亡音链（6f653150→…→6f33def0，标签由调用方参数承载）。
  Q3 TR-RENDER E-0234/E-0291：glDepthMask 全部 IAT 引用站；ea4d0 变更门；容器状态位
     3 的应用路（eaa60→eb3c0→ea4d0）；eb230 混合趟提交体不含深度写；6f13ac00 纯纹理
     通道装载体（无设备调用）——黑顶机制裁决素材。

用法：python -I evidence/parsers/probe_ui_audio_render_tail_static.py [--summary]
退出码 0=全过；摘要写 evidence/summaries/ui-audio-render-tail-static.txt（--summary）。
双跑同哈希：摘要无时间戳/无环境值。
"""
import hashlib
import os
import struct
import sys

try:
    import capstone
except ModuleNotFoundError:
    here = os.path.dirname(os.path.abspath(__file__))
    sys.path.insert(0, os.path.normpath(os.path.join(here, "..", "..", ".local", "pylib")))
    import capstone

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
DLL = os.path.normpath(os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))
SUMM = os.path.normpath(os.path.join(HERE, "..", "summaries", "ui-audio-render-tail-static.txt"))

CHECKS = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("FAIL: %s %s" % (name, detail))


class Image:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        n = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        opt = e + 24
        self.base = struct.unpack_from("<I", d, opt + 28)[0]
        self.imp_rva = struct.unpack_from("<I", d, opt + 96 + 8)[0]
        tbl = opt + optsz
        self.secs = []
        for i in range(n):
            s = d[tbl + 40 * i: tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii")
            vs, va, rs, ra = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vs, ra, rs))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.detail = True
        self.text = [s for s in self.secs if s[0] == ".text"][0]

    def off(self, va):
        for name, v, vs, ra, rs in self.secs:
            if v <= va < v + max(vs, rs):
                o = ra + (va - v)
                if 0 <= o < len(self.data):
                    return o
        return None

    def code(self, va, n=15):
        o = self.off(va)
        if o is None:
            return b""
        _, tv, _, tra, trs = self.text
        if not (tv <= va < tv + trs):
            return b""
        return self.data[o:o + n]

    def u32(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def r(self, va, n):
        o = self.off(va)
        return self.data[o:o + n]

    def cstr(self, va, n=96):
        o = self.off(va)
        if o is None:
            return None
        b = self.data[o:o + n]
        z = b.find(b"\0")
        if z < 0:
            return b.decode("latin1")
        return b[:z].decode("latin1")

    def is_text(self, va):
        _, tv, _, _, trs = self.text
        return tv <= va < tv + trs

    def dis(self, va, count=1, maxbytes=None):
        if maxbytes is None:
            maxbytes = count * 15
        out = []
        for ins in self.md.disasm(self.code(va, maxbytes), va, count=count):
            out.append(ins)
        return out

    def insn_at(self, site):
        return self.dis(site, 1)

    def find_calls(self, target):
        """指令对齐的 E8 rel32 调用站（Capstone 复核 size=5 且操作数精确等于 target）。"""
        d = self.data
        _, tv, _, tra, trs = self.text
        out = []
        i = d.find(b"\xe8", tra, tra + trs)
        while i >= 0:
            va = tv + (i - tra)
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if (va + 5 + rel) & 0xFFFFFFFF == target:
                ins = self.dis(va, 1)
                if ins and ins[0].mnemonic == "call" and ins[0].size == 5 and \
                        ins[0].op_str and ins[0].op_str.startswith("0x") and \
                        int(ins[0].op_str, 16) == target:
                    out.append(va)
            i = d.find(b"\xe8", i + 1, tra + trs)
        return out

    def imm_refs(self, target):
        """全文（.text）立即数引用站：对每个 imm32 出现，向前回溯 16 字节找到包含它的对齐指令。"""
        d = self.data
        _, tv, _, tra, trs = self.text
        pat = struct.pack("<I", target)
        out = []
        j = d.find(pat, tra, tra + trs)
        while j >= 0:
            imm_va = tv + (j - tra)
            hit = None
            for st in range(max(tra, j - 16), j + 1):
                ins = self.dis(tv + (st - tra), 1, 20)
                if not ins:
                    continue
                ins = ins[0]
                if ins.address <= imm_va < ins.address + ins.size and \
                        any(op.type == capstone.x86.X86_OP_IMM and (op.imm & 0xFFFFFFFF) == target
                            for op in ins.operands):
                    hit = (ins.address, "%s %s" % (ins.mnemonic, ins.op_str))
                    break
            if hit:
                out.append(hit)
            j = d.find(pat, j + 4, tra + trs)
        return out

    def host_entry(self, site, limit=0x2000):
        """向后回溯 55 8B EC 序言（Capstone 复核该地址起可解码且包含 site）。"""
        d = self.data
        site_off = self.off(site)
        for j in range(site_off - 2, max(0, site_off - limit), -1):
            va = None
            for name, v, vs, ra, rs in self.secs:
                if ra <= j < ra + rs:
                    va = v + (j - ra)
                    break
            if va is None:
                continue
            if self.data[j:j + 3] != b"\x55\x8b\xec":
                continue
            ins = self.dis(va, 2)
            if ins and ins[0].mnemonic == "push" and ins[0].op_str == "ebp" and \
                    len(ins) > 1 and ins[1].mnemonic == "mov" and ins[1].op_str == "ebp, esp":
                return va
        return None

    def ecx_imm_before(self, entry, site):
        """从函数入口线性反汇编到 site，返回最后一次写 ECX 立即数的 (addr, imm, kind)。"""
        d = self.data
        off = self.off(entry)
        end = self.off(site)
        if off is None or end is None or end <= off:
            return None
        last = None
        for ins in self.md.disasm(d[off:end + 1], entry):
            ops = ins.operands
            if ops and ops[0].type == capstone.x86.X86_OP_REG and ops[0].reg == capstone.x86.X86_REG_ECX:
                if ins.mnemonic in ("mov", "lea") and len(ops) > 1:
                    if ops[1].type == capstone.x86.X86_OP_IMM:
                        last = (ins.address, ops[1].imm & 0xFFFFFFFF, ins.mnemonic)
                    else:
                        last = None
        return last


def pe_imports(img):
    d = img.data
    p = img.imp_rva
    out = {}
    while True:
        # imp_rva 是 RVA；off 接 VA
        o = img.off(img.base + p)
        if o is None:
            break
        oft, tds, fwd, nm_rva, ft = struct.unpack_from("<IIIII", d, o)
        if not (oft or nm_rva or ft):
            break
        dll = img.cstr(img.base + nm_rva)
        q = oft if oft else ft
        k = 0
        while True:
            oq = img.off(img.base + q)
            if oq is None:
                break
            t = struct.unpack_from("<I", d, oq)[0]
            if t == 0:
                break
            if not t & 0x80000000:
                out[img.base + ft + 4 * k] = (dll, img.cstr(img.base + t + 2))
            q += 4
            k += 1
        p += 20
    return out


def main():
    img = Image(DLL)
    check("dll:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])

    # ---------- Q2：点击音调用站 → 标签 ----------
    BC20 = 0x6F33BC20
    B500 = 0x6F33B500
    B4F0 = 0x6F33B4F0
    B330 = 0x6F33B330
    sites = img.find_calls(BC20)
    check("q2:bc20-E8-sites-34", len(sites) == 34, str(len(sites)))
    check("q2:bc20-first", sites and sites[0] == 0x6F29601B, hex(sites[0]) if sites else "-")
    check("q2:bc20-last", sites and sites[-1] == 0x6F67362A, hex(sites[-1]) if sites else "-")

    table = []
    dynamic = []
    for site in sites:
        host = img.host_entry(site)
        lab = img.ecx_imm_before(host, site) if host else None
        if lab and img.cstr(lab[1]) and all(32 <= ord(c) < 127 for c in img.cstr(lab[1])):
            table.append((site, host, lab[1], img.cstr(lab[1]), lab[2]))
        else:
            dynamic.append((site, host, lab))
    check("q2:static-labels-30", len(table) == 30, str(len(table)))
    check("q2:dynamic-sites-4", [s for s, _, _ in dynamic] ==
          [0x6F34FD0C, 0x6F35A0D9, 0x6F3C401A, 0x6F3C420F],
          ",".join(hex(s) for s, _, _ in dynamic))
    label_pairs = sorted((lab, site) for site, _, _, lab, _ in table)
    expected = sorted(
        [("InterfaceClick", s) for s in (0x6F29601B, 0x6F29656B, 0x6F29681F)] +
        [("GameFound", s) for s in (0x6F2C783B, 0x6F2C7A7E)] +
        [("ClanInvitation", 0x6F2C9FCA), ("ClanInvitation", 0x6F2CAB0A),
         ("ScoreScreenTabClick", 0x6F2D2979), ("ArrangedTeamInvitation", 0x6F2DCF16),
         ("ChatroomTimerTick", 0x6F2DD4E2), ("NewTournament", 0x6F2ECB1E),
         ("UpkeepLevel", 0x6F34E378), ("QuestLogModified", 0x6F34F241),
         ("InGameChatWhat", 0x6F35164B), ("SubGroupSelectionChange", 0x6F357E57),
         ("UpkeepLevel", 0x6F35818F),
         ("WayPoint", 0x6F36DFF1), ("WayPoint", 0x6F36E13C), ("WayPoint", 0x6F36E2B5),
         ("WayPoint", 0x6F36E63D), ("WayPoint", 0x6F36E898),
         ("SubGroupSelectionChange", 0x6F375E1F),
         ("PauseGame", 0x6F38BB13), ("PauseGame", 0x6F38BCA0), ("PauseGame", 0x6F38BE42),
         ("MapPing", 0x6F3934DE), ("RallyPointPlace", 0x6F409B7D),
         ("ItemGet", 0x6F524A3E), ("ItemGet", 0x6F54E599),
         ("AutoCastButtonClick", 0x6F67362A)],
        key=lambda t: (str(t[0]), t[1]))
    # 两处 InterfaceClick/GameFound 用 VA 断言，其余为文本
    got = []
    for lab, site in label_pairs:
        got.append((lab, site))
    check("q2:label-table-pairs", got == sorted(expected, key=lambda t: (str(t[0]), t[1])),
          "%d pairs" % len(got))

    # 包装体：b500/b4f0 = 固定标签 jmp bc20
    check("q2:b500-wrapper", img.r(0x6F33B500, 6) == b"\xb9\xf0\x9c\x98\x6f" + b"\xe9",
          img.r(0x6F33B500, 6).hex())
    j = img.dis(0x6F33B505, 1)
    check("q2:b500-jmp-bc20", j and j[0].mnemonic == "jmp" and int(j[0].op_str, 16) == BC20,
          j[0].op_str if j else "-")
    check("q2:b500-label-glue", img.cstr(0x6F989CF0) == "GlueScreenClick", img.cstr(0x6F989CF0))
    check("q2:b4f0-wrapper", img.r(0x6F33B4F0, 5) == b"\xb9\xe0\x9c\x98\x6f", img.r(0x6F33B4F0, 5).hex())
    check("q2:b4f0-label-error", img.cstr(0x6F989CE0) == "InterfaceError", img.cstr(0x6F989CE0))
    check("q2:b500-callers-68", len(img.find_calls(B500)) == 68, str(len(img.find_calls(B500))))
    check("q2:b4f0-callers-3", img.find_calls(B4F0) == [0x6F34FCF8, 0x6F3C3DA5, 0x6F3C40D5],
          ",".join(hex(x) for x in img.find_calls(B4F0)))

    # 动态标签构建体：PlaceBuilding + 种族后缀
    check("q2:place-base", img.cstr(0x6F9956CC) == "PlaceBuilding", img.cstr(0x6F9956CC))
    for va, s in ((0x6F965E98, "Human"), (0x6F965EA0, "Orc"), (0x6F965EB0, "Undead"),
                  (0x6F965EA4, "NightElf"), (0x6F965EB8, "Demon")):
        check("q2:race-suffix-%s" % s, img.cstr(va) == s, img.cstr(va))
    b = img.dis(0x6F3255D0, 22)
    check("q2:builder-switch-edx-4", any(i.mnemonic == "cmp" and "edx, 4" in i.op_str for i in b))
    check("q2:builder-tail-324ad0", any(i.mnemonic == "jmp" and int(i.op_str, 16) == 0x6F324AD0
                                        for i in b if i.op_str.startswith("0x")))
    for site in (0x6F3C401A, 0x6F3C420F):
        host = 0x6F3C3C90 if site == 0x6F3C401A else 0x6F3C4040
        win = img.dis(host, 400)
        imm_at = None
        call_at = None
        for i in win:
            if i.address >= site:
                break
            if any(op.type == capstone.x86.X86_OP_IMM and (op.imm & 0xFFFFFFFF) == 0x6F9956CC
                   for op in i.operands):
                imm_at = i.address
            if imm_at and i.mnemonic == "call" and i.op_str == "0x6f3255d0":
                call_at = i.address
        check("q2:dynamic-placebuilding-%x" % site, imm_at is not None and call_at is not None)

    # ConstructingBuilding（种族后缀同构）
    check("q2:constructing-str", img.cstr(0x6F989D00) == "ConstructingBuilding", img.cstr(0x6F989D00))
    check("q2:b330-callers-3", len(img.find_calls(B330)) == 3, str(len(img.find_calls(B330))))
    win = img.dis(0x6F33B373, 5)
    check("q2:b330-label-site", any(i.mnemonic == "mov" and i.op_str == "ecx, 0x6f989d00" for i in win) and
          any(i.mnemonic == "call" and int(i.op_str, 16) == 0x6F3255D0 for i in win if i.op_str.startswith("0x")))

    # 命令反馈标签（switch 选择，无命中走 stop）
    for s in ("NoFoodSound", "NoGoldSound", "NoLumberSound", "NoManaSound",
              "InventoryFullSound", "CantPlaceSound", "OffBlightUndead", "CantRootNightElf"):
        pa = 0x6F98D678
        found = None
        for k in range(0, 0x80, 4):
            if img.cstr(pa + k) == s:
                found = pa + k
                break
        check("q2:cmd-feedback-%s" % s, found is not None)

    # SoundInfo 主指针数组 + 7 槽遍历体
    header = [struct.unpack_from("<i", img.data, img.off(0x6F988680 + 4 * k))[0] for k in range(6)]
    check("q2:soundinfo-header", header == [1, 3, -1, 2, -1, 0], str(header))
    slots = [img.u32(0x6F988698 + 4 * k) for k in range(50, 57)]
    paths = [img.cstr(p) for p in slots]
    check("q2:soundinfo-7-paths", paths == [
        "UI\\SoundInfo\\UnitAckSounds", "UI\\SoundInfo\\UnitCombatSounds",
        "UI\\SoundInfo\\UISounds", "UI\\SoundInfo\\DialogSounds",
        "UI\\SoundInfo\\AmbienceSounds", "UI\\SoundInfo\\AnimSounds",
        "UI\\SoundInfo\\AbilitySounds"], str(paths))
    check("q2:soundinfo-unitack-slot50", img.u32(0x6F988760) == 0x6F9893E8 and
          img.cstr(0x6F9893E8) == "UI\\SoundInfo\\UnitAckSounds", hex(img.u32(0x6F988760)))
    body = img.dis(0x6F32FB7C, 12)
    check("q2:soundinfo-loop", any(i.op_str == "ecx, dword ptr [esi + 0x6f988760]" for i in body) and
          any(i.op_str == "esi, 0x1c" for i in body) and
          any(i.mnemonic == "call" and int(i.op_str, 16) == 0x6F32F820 for i in body if i.op_str.startswith("0x")))
    check("q2:soundinfo-loader-entry", img.r(0x6F32FB20, 3) == b"\x56\x57\x8b", img.r(0x6F32FB20, 3).hex())
    check("q2:soundinfo-loader-callers", img.find_calls(0x6F32F820) == [0x6F32F430, 0x6F32FB8F],
          ",".join(hex(x) for x in img.find_calls(0x6F32F820)))

    # .slk/.db 扩展名拼接体
    check("q2:ext-slk-literal", img.cstr(0x6F9645AC) == ".slk", img.cstr(0x6F9645AC))
    check("q2:ext-db-literal", img.cstr(0x6F9645B4) == ".db", img.cstr(0x6F9645B4))
    b = img.dis(0x6F17C020, 70)
    check("q2:concat-default-slk", any(i.mnemonic == "mov" and i.op_str == "ecx, 0x6f9645ac" for i in b) and
          any(i.mnemonic == "cmovne" and i.op_str == "ecx, edx" for i in b) and
          any(i.mnemonic == "mov" and i.op_str == "edx, 0x6f9645b4" for i in b))
    check("q2:concat-sprintf2", sum(1 for i in b if i.mnemonic == "call" and i.op_str == "0x6f120634") == 2)
    check("q2:concat-open-db", any(i.mnemonic == "call" and i.op_str == "0x6f048c10" for i in b))
    check("q2:concat-hdatabase", img.cstr(0x6F9644CC) == "HDATABASE", img.cstr(0x6F9644CC))

    # 死亡音链（标签由调用方参数承载，不经 SoundInfo 表）
    d1 = img.dis(0x6F653150, 14)
    check("q2:death-chain-653150", any(i.mnemonic == "call" and i.op_str == "0x6f6a0b10" for i in d1))
    d2 = img.dis(0x6F6A0B10, 60)
    check("q2:death-chain-b0b10→35a2f0",
          all(any(i.mnemonic == "call" and i.op_str == "0x" + t for i in d2)
              for t in ("6f187220", "6f35a2f0", "6f6a7730", "6f6a7760", "6f6a7700", "6f33def0")))
    check("q2:death-chain-tail-33def0", any(i.mnemonic == "call" and i.op_str == "0x6f33def0" for i in d2) and
          any(i.mnemonic == "mov" and i.op_str == "edx, dword ptr [ebp + 8]" for i in d2))

    # ---------- Q1：域四原语 + 四类别键 ----------
    A = img.dis(0x6F0BE2D0, 15)
    check("q1:setA-or-merge", sum(1 for i in A if i.mnemonic == "or") == 2 and
          any(i.op_str == "dword ptr [ecx + 0x1d4], edx" for i in A if i.mnemonic == "mov") and
          any(i.mnemonic == "xor" and i.op_str == "edx, eax" for i in A) and
          any(i.mnemonic == "jmp" and i.op_str == "dword ptr [eax + 0xf0]" for i in A))
    B = img.dis(0x6F0BE300, 15)
    check("q1:setB-or-merge", sum(1 for i in B if i.mnemonic == "or") == 2 and
          any(i.op_str == "dword ptr [ecx + 0x1cc], edx" for i in B if i.mnemonic == "mov") and
          any(i.mnemonic == "xor" and i.op_str == "edx, eax" for i in B) and
          any(i.mnemonic == "jmp" and i.op_str == "dword ptr [eax + 0xf4]" for i in B))
    CA = img.dis(0x6F0BF2F0, 16)
    check("q1:clearA-not-and-or", any(i.mnemonic == "not" for i in CA) and
          any(i.mnemonic == "and" and i.op_str == "edx, eax" for i in CA) and
          any(i.op_str == "dword ptr [ecx + 0x1d4], edx" for i in CA if i.mnemonic == "mov") and
          any(i.mnemonic == "jmp" and i.op_str == "dword ptr [eax + 0xf0]" for i in CA))
    CB = img.dis(0x6F0BF320, 16)
    check("q1:clearB-not-and-or", any(i.mnemonic == "not" for i in CB) and
          any(i.mnemonic == "and" and i.op_str == "edx, eax" for i in CB) and
          any(i.op_str == "dword ptr [ecx + 0x1cc], edx" for i in CB if i.mnemonic == "mov") and
          any(i.mnemonic == "jmp" and i.op_str == "dword ptr [eax + 0xf4]" for i in CB))
    for f, off_ in ((0x6F0BE360, "0x1d4"), (0x6F0BE380, "0x1cc")):
        body = img.dis(f, 10)
        check("q1:pred-%x" % f, any(i.mnemonic == "mov" and off_ in i.op_str for i in body) and
              any(i.mnemonic == "cmp" and i.op_str == "edx, dword ptr [ebp + 8]" for i in body) and
              any(i.mnemonic == "sete" for i in body))

    key_sites = {
        0x40090067: [0x6F0AAF60, 0x6F0AB26D, 0x6F0BE418, 0x6F0BF083, 0x6F0BF092, 0x6F0BF09C,
                     0x6F0BF416, 0x6F2F76C0],
        0x40090068: [0x6F0BDF59, 0x6F0BE4F1, 0x6F0BE505, 0x6F0BF1E6, 0x6F0BF1F3, 0x6F0BF496,
                     0x6F2C0267, 0x6F2C02D8, 0x6F2F7500],
        0x400E0064: [0x6F0AC959, 0x6F0ACC02, 0x6F0ACC27, 0x6F0ACCA6, 0x6F0ACCB3, 0x6F0AD2D6,
                     0x6F0AD97E, 0x6F0B3010, 0x6F0B339A],
        0x400E0065: [0x6F0AC939, 0x6F0ACB89, 0x6F0ACBB0, 0x6F0ACC66, 0x6F0ACC73, 0x6F0AD2EB],
    }
    for key, want in key_sites.items():
        got = img.imm_refs(key)
        check("q1:key-%08x-refs" % key, [a for a, _ in got] == want,
              ",".join(hex(a) for a, _ in got))
    check("q1:generic-key-b0068", [a for a, _ in img.imm_refs(0x400B0068)] == [0x6F0AE837, 0x6F0AF353],
          ",".join(hex(a) for a, _ in img.imm_refs(0x400B0068)))

    F = img.dis(0x6F0BF060, 37)
    check("q1:obs67-attach-order", sum(1 for i in F if i.mnemonic == "push" and i.op_str == "8") >= 1 and
          any(i.mnemonic == "call" and i.op_str == "0x6f0be300" for i in F) and
          any(i.mnemonic == "call" and i.op_str == "dword ptr [eax + 8]" for i in F))
    check("q1:obs67-detach-query-clear", any(i.op_str == "0x6f056e00" for i in F if i.mnemonic == "call") and
          any(i.op_str == "0x6f0566d0" for i in F if i.mnemonic == "call") and
          any(i.op_str == "0x6f0bf320" for i in F if i.mnemonic == "call"))
    check("q1:obs67-callers", img.find_calls(0x6F0BF060) == [0x6F0AAF65, 0x6F0AE83E],
          ",".join(hex(x) for x in img.find_calls(0x6F0BF060)))

    H = img.dis(0x6F0BE4F0, 15)
    check("q1:obs68-fire", any(i.op_str == "0x6f0566d0" for i in H if i.mnemonic == "call") and
          any("0x6fb664c4]" in i.op_str for i in H) and
          any(i.mnemonic == "push" and i.op_str == "0x6fb664bc" for i in H) and
          any(i.mnemonic == "call" and i.op_str == "dword ptr [eax + 0x10]" for i in H))
    check("q1:obs68-caller", img.find_calls(0x6F0BE4F0) == [0x6F0BEFFB],
          ",".join(hex(x) for x in img.find_calls(0x6F0BE4F0)))
    chk = img.dis(0x6F0BEFD0, 25)
    check("q1:obs68-trigger-focus", any("0x6fbb9d98]" in i.op_str for i in chk) and
          any(i.op_str == "0x6f0be360" for i in chk if i.mnemonic == "call") and
          any(i.op_str == "0x6f09cca0" for i in chk if i.mnemonic == "call"))
    check("q1:obs68-register-body", img.dis(0x6F0BF1E6, 1)[0].op_str == "0x40090068" and
          img.dis(0x6F0BF1EB, 1)[0].op_str == "dword ptr [eax + 8]")
    rc = img.dis(0x6F0AB260, 12)
    check("q1:obs67-receiver", any(i.mnemonic == "cmp" and i.op_str == "eax, 0x40090067" for i in rc) and
          any("0xb0]" in i.op_str for i in rc))

    # 粘滞字写方（E-0198④ 复核）：6f0932b0 站带
    sticky = img.dis(0x6F0935D0, 40)
    addrs = [i.address for i in sticky if "0x1d8" in i.op_str and i.mnemonic == "mov" and
             i.op_str.startswith("dword ptr [ebx + 0x1d8], 1")]
    check("q1:sticky-1d8-sites-4", [a for a in addrs] == [0x6F093610, 0x6F09362C, 0x6F09364B, 0x6F09366A],
          ",".join(hex(a) for a in addrs))
    check("q1:fdf-setup-entry", img.r(0x6F0932B0, 3) == b"\x55\x8b\xec", img.r(0x6F0932B0, 3).hex())

    # ---------- Q3：黑顶/深度写 ----------
    iats = pe_imports(img)
    check("q3:iat-depthmask", iats.get(0x6F94E544) == ("OPENGL32.dll", "glDepthMask"),
          str(iats.get(0x6F94E544)))
    check("q3:iat-blendfunc", iats.get(0x6F94E538) == ("OPENGL32.dll", "glBlendFunc"),
          str(iats.get(0x6F94E538)))
    check("q3:iat-enable-disable", iats.get(0x6F94E548) == ("OPENGL32.dll", "glDisable") and
          iats.get(0x6F94E554) == ("OPENGL32.dll", "glEnable"))

    refs = []
    j = img.data.find(struct.pack("<I", 0x6F94E544), img.text[3], img.text[3] + img.text[4])
    while j >= 0:
        va = img.text[1] + (j - img.text[3])
        pre = img.data[j - 2:j]
        refs.append((va, pre.hex()))
        j = img.data.find(struct.pack("<I", 0x6F94E544), j + 4, img.text[3] + img.text[4])
    check("q3:depthmask-refs-3", [a for a, _ in refs] == [0x6F0EA4E8, 0x6F0EA954, 0x6F7729D6],
          ",".join(hex(a) for a, _ in refs))
    check("q3:depthmask-refs-shape", [p for _, p in refs] == ["ff15", "ff15", "ff25"],
          str([p for _, p in refs]))

    D = img.dis(0x6F0EA4D0, 19)
    check("q3:ea4d0-change-gate", any(i.mnemonic == "cmp" and i.op_str == "edi, esi" for i in D) and
          any(i.mnemonic == "je" for i in D) and
          any(i.op_str == "dword ptr [0x6f94e544]" for i in D if i.mnemonic == "call") and
          any(i.op_str == "dword ptr [ebx + 0x574], edi" for i in D if i.mnemonic == "mov"))

    check("q3:ea4d0-callers-5", img.find_calls(0x6F0EA4D0) ==
          [0x6F0EAB7E, 0x6F0F0AA5, 0x6F0F0B8E, 0x6F0F0C19, 0x6F0F0CA6],
          ",".join(hex(x) for x in img.find_calls(0x6F0EA4D0)))

    E = img.dis(0x6F0EAA60, 130)
    check("q3:eaa60-bit3-route", any(i.mnemonic == "push" and i.op_str == "3" for i in E) and
          sum(1 for i in E if i.mnemonic == "call" and i.op_str == "0x6f0eb3c0") == 6 and
          any(i.op_str == "0x6f0ea4d0" for i in E if i.mnemonic == "call"))

    X = img.dis(0x6F0EB3C0, 26)
    check("q3:eb3c0-two-evals+changed", sum(1 for i in X if i.mnemonic == "call" and i.op_str == "0x6f0ea2a0") == 2 and
          any(i.mnemonic == "setne" for i in X) and any(i.mnemonic == "ret" and i.op_str == "0x10" for i in X))

    Y = img.dis(0x6F0EB230, 102)
    check("q3:eb230-no-depthmask", not any("0x6f94e544" in i.op_str for i in Y))
    check("q3:eb230-blend-code", any(i.op_str == "dword ptr [edi + 0x14], 0" for i in Y if i.mnemonic == "cmp") and
          any(i.op_str == "dword ptr [eax*4 + 0x6fb66c48]" for i in Y) and
          any(i.op_str == "dword ptr [0x6f94e538]" for i in Y if i.mnemonic == "call"))

    S = img.dis(0x6F0E3480, 12)
    check("q3:setstatebit-wrapper", any(i.op_str == "dword ptr [eax + 0x94]" for i in S if i.mnemonic == "call"))
    check("q3:setstatebit-callers-2", img.find_calls(0x6F0E3480) == [0x6F378928, 0x6F378970],
          ",".join(hex(x) for x in img.find_calls(0x6F0E3480)))
    w1 = img.dis(0x6F378922, 4)
    check("q3:setstatebit-arg1-zero", any(i.mnemonic == "xor" and i.op_str == "edx, edx" for i in w1))
    w2 = img.dis(0x6F37896C, 3)
    check("q3:setstatebit-arg2-getter", any(i.mnemonic == "mov" and i.op_str == "edx, esi" for i in w2) and
          any(i.mnemonic == "call" and i.op_str == "0x6f0e3470" for i in img.dis(0x6F37891B, 4)))
    pat = b"\xc7\x86\x88\x03\x00\x00\x7f\x00\x00\x00"
    check("q3:state-init-7f", img.r(0x6F0E43D7, 10) == pat, img.r(0x6F0E43D7, 10).hex())

    A5 = img.dis(0x6F13AC00, 60)
    tl = [i for i in A5 if i.mnemonic == "call" and i.op_str.startswith("0x")]
    check("q3:ac00-callees", [int(i.op_str, 16) for i in tl] ==
          [0x6F137C80, 0x6F137CC0, 0x6F137CC0, 0x6F137CC0, 0x6F137CC0],
          ",".join(hex(int(i.op_str, 16)) for i in tl))
    check("q3:ac00-no-gl", not any("0x6f94e" in i.op_str for i in A5))
    check("q3:ac00-callers-3", img.find_calls(0x6F13AC00) == [0x6F13A2EF, 0x6F13A421, 0x6F13A737],
          ",".join(hex(x) for x in img.find_calls(0x6F13AC00)))

    passed = sum(1 for _, ok, _ in CHECKS if ok)
    print("PASS %d/%d" % (passed, len(CHECKS)))
    print("")
    print("Q2 标签表（site/host/label）：")
    for site, host, lab_va, lab, kind in sorted(table):
        print("  0x%08x  0x%08x  %-34s %s" % (site, host or 0, lab, kind))
    print("动态站：")
    for site, host, lab in dynamic:
        print("  0x%08x  0x%08x  %s" % (site, host or 0, lab))
    if "--summary" in sys.argv:
        write_summary(passed, table, dynamic)
    return 0 if passed == len(CHECKS) else 1


def write_summary(passed, table, dynamic):
    lines = [
        "UI/Audio/Render 尾项静态探针摘要（断言 %d/%d PASS）" % (passed, len(CHECKS)),
        "目标：Game.dll sha256 %s（零桥 PE32+Capstone，不启动进程）" % DIGEST,
        "",
        "## Q1 TR-WIN E-0169 增补",
        "四原语真字节：setA 6f0be2d0 / clearA 6f0bf2f0（+0x1d4 当前/+0x1d8 粘滞，vt+0xf0）；",
        "setB 6f0be300 / clearB 6f0bf320（+0x1cc/+0x1d0，vt+0xf4）；set=(cur|sticky|p)，clear=(~p&cur)|sticky；",
        "变值经 old^new 增量下发 vt[60]/vt[61]。谓词 6f0be360(A)/6f0be380(B) = ((cur&p)==p)。",
        "粘滞字写方：FUN_6f0932b0（FDF setup-apply）区带 +0x1d8=1 四站 0x6f093610/62c/64b/66a；",
        ": +0x1cc←[edi+0x12c]、+0x1d0←[edi+0x130]、+0x1d4←xmm0、+0x1c8←[edi+0x128]（0x6f0935ec 带，计数/域样式拷贝）。",
        "类别键 0x40090067：注册/注销对 FUN_6f0bf060（挂接=setB(8)+vt+8(key,p0,p1)；摘尽=6f056e00→查 6f0566d0→clearB(8)），",
        "  callers 0x6f0aaf65 / 0x6f0ae83e（后者传 0x400b0068 → 通用件）；接收 0x6f0ab260（event+8==0x67 且 [this+0xb0]&3==0 且 event+0xc==[this+0x1e8]）。",
        "类别键 0x40090068：fire 体 FUN_6f0be4f0（查 0x68→全局 0x6fb664c4 落键→vt+0x10 fire 事件对象 0x6fb664bc）；",
        "  触发 FUN_6f0befd0（焦点 delta&1 + 全局焦点 0x6fbb9d98==this + 谓词 A(1) 假 → 6f09cca0 + fire + vt+0x108）；",
        "  注册/注销 FUN_6f0bf1d0；事件类 ctor 0x6f0bdf5c（vtable 0x6f95cd6c，+8=键）；栈事件 0x6f2f7500（vtable 0x6f9868a8）。",
        "类别键 0x400e0064/65：CListBox InsertItem 双注册（0x6f0ad2d6/2eb）+ CMenu AddItem 0x64（0x6f0b3010）；",
        "  事件类 ctor 0x6f0ac959/939（+8 键）；分发器 0x6f0ad940（域A bit0 门 + event+8 键 switch）；接收 0x6f0b339a cmp +8,0x64。",
        "  0x400b0068 两站：0x6f0ae837（通用件第二键实例）/ 0x6f0af353（复用点）。",
        "",
        "## Q2 TR-AUDIO E-0279 增补（点击音标签权威表）",
        "FUN_6f33bc20 直接 E8 调用站 34（指令对齐扫描）：30 站静态标签 + 4 站动态（0x6f34fd0c 命令反馈 switch /",
        "0x6f35a0d9 调用方参数 ecx=ebx / 0x6f3c401a+0x6f3c420f \"PlaceBuilding\"+种族后缀构建体 6f3255d0）。",
        "包装体：FUN_6f33b500 = bc20(\"GlueScreenClick\")（68 直接 E8 调用站）；FUN_6f33b4f0 = bc20(\"InterfaceError\")（3 站）；",
        "FUN_6f33b330 = \"ConstructingBuilding\"+种族后缀（3 站）。bc20 门：全局 0x6fb694a4 bit3=master sounds disabled。",
        "命令反馈动态标签：NoFoodSound/NoGoldSound/NoLumberSound/NoManaSound/InventoryFullSound/CantPlaceSound/OffBlightUndead/CantRootNightElf（无命中→stop 6f33b4f0）。",
        "SoundInfo 主指针数组 0x6f988698：表头 {1,3,-1,2,-1,0}；槽 50..56 = 7 个 UI\\SoundInfo\\*.slk 路径",
        "（UnitAckSounds@槽50=0x6f988760，勘正 E-0279「索引 56」）；遍历体 = FUN_6f32fb20 环 [esi+0x6f988760], esi<0x1c → FUN_6f32f820(path,this,1)。",
        ".slk 拼接体 = FUN_6f17c020：edx=0 选 \".slk\"@0x6f9645ac、非零选 \".db\"@0x6f9645b4，经 0x6f120634 两段拼接后 0x6f048c10 开库",
        "（勘正 E-0279「.slk 字面串零命中」——字面在 .rdata 0x6f9645ac）。",
        "死亡音：6f653150→6f6a0b10(arg1=标签,arg2)→6f187220→6f35a2f0→6f6a7730→6f6a7760→6f6a7700→6f33def0；标签由调用方参数承载，不经 SoundInfo 表。",
        "",
        "## Q3 TR-RENDER E-0234/E-0291 增补（黑顶机制裁决）",
        "glDepthMask IAT 引用恰 3 站：0x6f0ea4e8（FUN_6f0ea4d0 变更门内）、0x6f0ea954（FUN_6f0ea500 帧尾直发）、0x6f7729d6（FF25 thunk）。",
        "FUN_6f0ea4d0：仅当 [this+0x574]≠新值才 call glDepthMask 并回写；返回旧值（保存/恢复语义）。",
        "深度写开关唯一状态路：eaa60 逐位（0..5）用 eb3c0(new,old,newBlock,oldBlock,bit,&out) 求变值，bit3 轮",
        "out=((1<<3)&~newBlock[0]&stateWord)!=0 → ea4d0(out)。块 d0 为强制关位掩码；state bit3 初值 1（ctor +0x388=0x7f，0x6f0e43d7 站）。",
        "SetStateBit 包装 6f0e3480 调设备 vt+0x94（arg1=ecx, arg2=edx）；仅两 caller：0x6f378928（edx=0）与 0x6f378970（edx=FUN_6f0e3470 返回状态值）",
        "→ 静态无 bit3 单点关闭站；深度写状态只由 state word 位3 与块 d0 掩码合成。",
        "混合趟应用体 FUN_6f0eb230：只发 glDisable/glEnable(0xbe2/0xbc0)、glBlendFunc、glAlphaFunc、纹理阶段；全 102 条无 glDepthMask。",
        "FUN_6f13ac00：仅调 6f137c80(取层数 1/2)+6f137cc0(逐单元装载)，无任何设备/GL 调用——纯纹理通道装载器（E-0291 未决① 裁决）。",
        "GL 槽 +0x34(6f0f0a90)/+0x40(6f0f0bf0) 的 ea4d0 调用=临时强制 1 后恢复旧值（save/restore），不产生混合趟关深度写。",
        "可落码契约：混合开启只用块 blend code（+0x14，0=关混合）；深度测试/深度写保持 state bit3=1、块 d0 bit3 清零；",
        "任何『混合趟关闭深度写』的重建实现均无字节证据（E-0301 黑顶因果矩阵须另行取菜单块 d0 实样才能改写）。",
        "",
        "## 未决沿留",
        "菜单趟记录块 d0 实样未采样（是否有任何原版趟把 bit3 置入 d0）——黑顶因果唯一残余；",
        "0x6f0f0a90/0x6f0f0bf0 的「保存-恢复」外层调用方（渲染器绘制状态机）未展开；",
        "6f33bc20 标签表未含控件类名（仅宿主/标签/事件条件），控件类归属需 FDF/类 ctor 对合另刀；",
        "4 动态站中 0x6f35a0d9 的标签实参来源（其调用者回填）未回溯。",
        "",
    ]
    idx = next(i for i, l in enumerate(lines) if l.startswith("命令反馈动态标签"))
    tbl = ["", "标签表（30 静态站；site / 宿主 / 标签）："]
    for site, host, lab_va, lab, kind in sorted(table):
        tbl.append("  0x%08x  0x%08x  %s" % (site, host or 0, lab))
    tbl += ["动态 4 站（site / 宿主）："]
    tbl += ["  0x%08x  0x%08x" % (s, h or 0) for s, h, _ in sorted(dynamic)]
    lines[idx + 1:idx + 1] = tbl
    text = "\n".join(lines)
    open(SUMM, "w", encoding="utf-8", newline="\n").write(text)
    print("summary sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    sys.exit(main())
