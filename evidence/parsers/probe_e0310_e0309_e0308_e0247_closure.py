#!/usr/bin/env python3
"""probe_e0310_e0309_e0308_e0247_closure.py — B10-EV 四档清剿探针（静态指纹 ＋ uc_emu32 真字节向量；零桥）

覆盖面（2026-12-02 纯取证窗；零 crates/ 行为码、零 REA job、零 War3.exe 启动/attach）：
  静态   1) Game.dll 身份（sha256／PE 头）；
         2) 契约函数指纹：FUNCS 各函数的体长／体 sha256／体末指令（ret n 或尾调用），并逐函数核「体内直达转移
            目标全落在本体内」（转移闭包）；
         3) 契约函数引用的绝对数据格（DATA：文件初值；零初值节记 None）；
         4) FUNCS 全量反汇编入摘要（调用边标契约名／导入名；数据格标值；4 字符立即数标 tag）；
         5) CCommandBar 写方链（GetOrderFlags 的唯一写方 RegisterOrder←外壳←注册站）：50 个注册站的实参机械解码表
            （表 sha256 钉值）、写方链函数的字节级 E8 调用站表、Profile 管理器 46 文件表、Units\\CommandFunc.txt 生效档、
            Storm.dll SMemAlloc/SMemFree/SMemReAlloc 三体（真字节节 Storm 替身的口径来源：flags 位 0x10＝不能就地则 NULL）；
         6) 静态解码表 ↔ 真字节截获的交叉核验：46 个真字节跑到的注册站，站入口实参（orderId／旗标）须与静态解码一致。
  真字节  probe_e0310_e0309_e0308_e0247_closure_emu.run_all()：Q4／Q2a／shop／hero／natives／Q1 六节，每节独立 Machine。

函数体定界（Bin.func_end）：自入口线性反汇编，到 INT3／解码中断／首个「其后无函数内直达转移目标」的 ret 或无条件 jmp
（尾调用）为止；条件跳转目标恒计入函数内，无条件 jmp 目标「不像函数入口」时也计入。像函数入口＝字节级 E8 调用目标集合／
INT3 填充后的锚点／紧跟在 ret(ret n)、INT3 之后。局限：只经间接转移（switch 表）到达的尾段会被切出；本表转移闭包全过。
（注册站 0x6f66d8f3 所在的单位类型初始化大函数 0x6f66c930 体首段即 switch 间接转移，定界失败，故不入 FUNCS——仅由注册站解码表覆盖。）

用法：
  python -I evidence/parsers/probe_e0310_e0309_e0308_e0247_closure.py [--write]
  --write 仅在全部自检 PASS 时写 evidence/summaries/e0310-e0309-e0308-e0247-closure.txt（确定性输出，双跑同哈希）。
"""

import hashlib
import io
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL  # noqa: E402

SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0310-e0309-e0308-e0247-closure.txt")

# PE 身份（ImageBase, TimeDateStamp, SizeOfImage, .text VA, .text 虚拟大小, .text raw 偏移）：机械产自盘面。
PE_IDENTITY = (0x6f000000, 0x56bd0e1c, 0xcd8000, 0x6f001000, 0x94ce9a, 0x00000400)


class Bin:
    """Game.dll 字节读取与函数体定界（线性扫描；分支目标前视）。"""

    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        assert d[e:e + 4] == b"PE\0\0", "非 PE"
        self.timestamp = struct.unpack_from("<I", d, e + 8)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        self.size_of_image = struct.unpack_from("<I", d, e + 24 + 56)[0]
        tbl = e + 24 + optsz
        self.secs = []  # (name, va, vsize, raw, rsize)
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            self.secs.append((s[0:8].rstrip(b"\0").decode("ascii"), self.base + struct.unpack_from("<I", s, 12)[0],
                              struct.unpack_from("<I", s, 8)[0], struct.unpack_from("<I", s, 20)[0],
                              struct.unpack_from("<I", s, 16)[0]))
        t = self.sec(".text")
        self.tva, self.traw, self.tn = t[1], t[3], min(t[2], t[4])
        tb = d[self.traw:self.traw + self.tn]
        # INT3 填充后的首个非 CC 字节（字节级锚点；指令内部的 CC 字节会造出少量假锚点）
        self.anchors = {self.tva + m.start() for m in re.finditer(rb"(?<=\xcc)[^\xcc]", tb)}
        if tb[:1] != b"\xcc":
            self.anchors.add(self.tva)
        # 字节级 E8 rel32 解出的直达调用目标（含指令中段的假 E8；仅作「像函数入口」的加分信号）
        self.call_targets = set()
        i = tb.find(b"\xe8")
        while i >= 0:
            if i + 5 <= self.tn:
                self.call_targets.add((self.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]) & 0xFFFFFFFF)
            i = tb.find(b"\xe8", i + 1)
        self.iat = {}
        self._load_imports(e, tbl, nsec)
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self._end = {}

    def sec(self, name):
        for s in self.secs:
            if s[0] == name:
                return s
        return None

    def _load_imports(self, e, tbl, nsec):
        """导入表 → IAT 槽 VA → 'DLL!name'（给经跳板的 call dword ptr [IAT] 标名）。"""
        d = self.data
        opt = e + 24
        magic = struct.unpack_from("<H", d, opt)[0]
        ddir = opt + (96 if magic == 0x10B else 112)
        imp_rva, imp_size = struct.unpack_from("<II", d, ddir + 8)
        if not imp_rva:
            return

        def off(rva):
            for _, va, vs, raw, rs in self.secs:
                if va - self.base <= rva < va - self.base + max(vs, rs):
                    return raw + rva - (va - self.base)
            return None
        p = off(imp_rva)
        if p is None:
            return
        while True:
            ilt, _, _, name_rva, iat_rva = struct.unpack_from("<IIIII", d, p)
            if not (ilt or iat_rva):
                break
            dll = d[off(name_rva):].split(b"\0", 1)[0].decode("ascii", "replace")
            q = off(ilt or iat_rva)
            k = 0
            while q is not None:
                v = struct.unpack_from("<I", d, q + 4 * k)[0]
                if not v:
                    break
                if v & 0x80000000:
                    nm = "#%d" % (v & 0xFFFF)
                else:
                    nm = d[off(v) + 2:].split(b"\0", 1)[0].decode("ascii", "replace")
                self.iat[self.base + iat_rva + 4 * k] = "%s!%s" % (dll, nm)
                k += 1
            p += 20

    def off(self, va):
        for _, sva, vs, raw, rs in self.secs:
            if sva <= va < sva + min(vs, rs):
                return raw + (va - sva)
        return None

    def where(self, va):
        """VA 所在节 (名, 'file'｜'bss')；bss＝节内 VA 落在 raw 数据之后（加载时清零）；不在映像内 → (None, None)。"""
        for name, sva, vs, raw, rs in self.secs:
            if sva <= va < sva + max(vs, rs):
                return name, ("file" if va - sva < rs else "bss")
        return None, None

    def u32(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def f32(self, va):
        return struct.unpack("<f", struct.pack("<I", self.u32(va)))[0]

    def cstr(self, va):
        o = self.off(va)
        return self.data[o:o + 256].split(b"\0", 1)[0].decode("latin1")

    def decode(self, va):
        o = self.off(va)
        if o is None:
            return None
        for ins in self.md.disasm(self.data[o:o + 16], va):
            return ins
        return None

    def direct_target(self, ins):
        """jcc/jmp/call 的直达目标 VA（间接或其他指令→None）。"""
        if (ins.mnemonic == "call" or ins.mnemonic[:1] == "j") and re.fullmatch(r"0x[0-9a-f]+", ins.op_str):
            return int(ins.op_str, 16)
        return None

    def tail_call(self, tgt):
        """无条件 jmp 的目标「像函数入口」：字节级调用目标／锚点／紧跟在 ret(ret n) 或 INT3 之后。"""
        o = self.off(tgt)
        if o is None:
            return True
        return (tgt in self.call_targets or tgt in self.anchors or self.data[o - 1] in (0xCC, 0xC3)
                or self.data[o - 3] == 0xC2)

    def func_end(self, entry):
        """函数体末 VA（不含填充）：自入口线性反汇编，到 INT3／解码中断／首个「其后无函数内直达转移目标」的
        ret 或无条件 jmp（尾调用）为止。函数内直达转移目标＝条件跳转目标恒计＋不像入口的无条件 jmp 目标。"""
        if entry in self._end:
            return self._end[entry]
        pos = self.off(entry)
        limit = min(pos + 0x20000, self.traw + self.tn)
        bmax = -1
        end = None
        while pos < limit:
            if self.data[pos] == 0xCC:
                end = self.off2va(pos)
                break
            got = self.decode(self.off2va(pos))
            if got is None:
                k = min(a for a in self.anchors if a >= self.off2va(pos))
                end = k
                break
            tgt = self.direct_target(got)
            nxt = got.address + got.size
            pos += got.size
            if got.mnemonic == "jmp" and (tgt is None or self.tail_call(tgt)):
                end = nxt
                break
            if tgt is not None and got.mnemonic != "call" and tgt > bmax:
                bmax = tgt
            if got.mnemonic == "ret" and bmax < nxt:
                end = nxt
                break
        if end is None:
            end = self.off2va(limit)
        self._end[entry] = end
        return end

    def off2va(self, off):
        for _, sva, vs, raw, rs in self.secs:
            if raw <= off < raw + rs:
                return sva + (off - raw)
        return None

    def body(self, entry):
        end = self.func_end(entry)
        return self.data[self.off(entry):self.off(end)], end

    def insns(self, entry):
        b, end = self.body(entry)
        pos = self.off(entry)
        out = []
        while pos < self.off(end):
            got = self.decode(self.off2va(pos))
            if got is None:
                break
            out.append(got)
            pos += got.size
        return out, end

    def call_name(self, ins):
        """call/jmp 目标描述：直达地址／经跳板的导入名／间接。"""
        tgt = self.direct_target(ins)
        if tgt is not None:
            t = self.decode(tgt)
            if t is not None and t.mnemonic == "jmp" and t.op_str.startswith("dword ptr [0x"):
                return self.iat.get(int(t.op_str[13:-1], 16), "IAT?"), True
            return "0x%08x" % tgt, False
        if ins.op_str.startswith("dword ptr [0x"):
            return self.iat.get(int(ins.op_str[13:-1], 16), ins.op_str), True
        return ins.op_str, True


# 契约函数表：(入口 VA, 契约名, 体长, 体末 3 字节, 体 sha256)。期望值由盘面字节机械产出，行尾注体末指令。
FUNCS = [
    (0x6f399290, 'GetOrderFlags(CCommandBar)', 100, 'c20400', '11c589175719ab67924685da3a8d4808fa0da8c4af8f9ec6c7077d47c6537a37'),  # 尾 ret 4
    (0x6f34f3a0, 'CGameUI_Accessor', 134, 'e55dc3', '6f50ba845cf34472fe7809db0e126eaa831c5f82bfdd04ff20dbfe4f0e88324b'),  # 尾 ret 
    (0x6f17a710, 'TSHash_Hash', 77, '5e5bc3', '1c0a6e835e5ab1110ec5f347ee18a5c58a6dd8aa1aec933673e96a68cef70b20'),  # 尾 ret 
    (0x6f680540, 'Unit_CanIssueImm', 214, 'c20c00', '3abbb966201f9284d70335cb71dd346211a72c6b45e3d6b3f47dc7f9a740e2f2'),  # 尾 ret 0xc
    (0x6f680620, 'Unit_CanIssuePt', 173, 'c21400', '519f3c276e20e1ae701ac05e4abd0717bf710cb5c13f705d2da892c6012aa0b3'),  # 尾 ret 0x14
    (0x6f6806d0, 'Unit_CanIssueWidgetPt', 176, 'c21800', 'f61aac5c43782b350bec7f01969f823d68135bb1b680249ec14bee7acfca44c2'),  # 尾 ret 0x18
    (0x6f680780, 'Unit_CanIssueWidgetTgt', 173, 'c21400', '98e94826b738a23d32a7a4cbac3d2b25fe4e723ee9027bd740fc6599525a57eb'),  # 尾 ret 0x14
    (0x6f680830, 'Unit_CanIssueTgt', 206, 'c21000', '66baa5751951e95b309c1f5c1a4aa060b838e16c717f30ff1ffd7ae52524eca7'),  # 尾 ret 0x10
    (0x6f1f1930, 'OrderErrorOk', 21, '0000c3', '9cfdcc5dc5e57338f4e75e9a1cd2cdbedff18f13f2c918327543922af6058b04'),  # 尾 ret 
    (0x6f662bf0, 'Unit_SubmitOrder', 197, 'c20c00', 'c047711927928aeec1ada622eb2cb7db63955e2a79802494b85fb893f63937a6'),  # 尾 ret 0xc
    (0x6f673200, 'COrderImm_Ctor', 281, 'c20400', '64fd57c952a801a4a7ff46693e0936a736124015be0a18900a4faef3b10e749b'),  # 尾 ret 4
    (0x6f673990, 'COrderPoint_Ctor', 240, 'c21000', '8c223dfaa46803ef8949f96d5a98010655581a30db0edf72153dc0d75dd944c2'),  # 尾 ret 0x10
    (0x6f67e540, 'COrderWidget_Ctor', 255, 'c21c00', '747e87f00475c228972ae9c34b6b264b349b66c7f64803a7cf0bdfc31f4e9af5'),  # 尾 ret 0x1c
    (0x6f67e640, 'COrderTarget_Ctor', 252, 'c21800', '44289fd202c5c5bd38883b55a0c950d8255c7563ddd2070da737140b36a016e5'),  # 尾 ret 0x18
    (0x6f66c0f0, 'COrderPoint_Init', 146, 'c21800', '33544e1a788375a8cda8b80aead008f11def5dc0ac887a5c750878090bbe5de9'),  # 尾 ret 0x18
    (0x6f66c330, 'COrderTarget_Init', 131, 'c22000', '45ce5b92438a98c861571c286e2d99a1eeccd0f4af8b8ce299ef9cc7ae7f9bcc'),  # 尾 ret 0x20
    (0x6f66c230, 'COrderWidget_Init', 121, 'c22400', '7b7dbb4effc4a962f11c80c7d7d3514b9523672e02c6d0573d8afc5d70841be6'),  # 尾 ret 0x24
    (0x6f1e90d0, 'IssueImm_Core', 69, '005dc3', 'd7668a1df06751e0c50aa25e5f55852a670b7c438ed48a23e44b0f6b600d3d95'),  # 尾 ret 
    (0x6f1e94b0, 'IssuePt_Core', 348, '5b5dc3', '276c8bb5fe7ddbb9a3bd1488aad2855af1f5bbf8d56a116299e9d392d7cc53e5'),  # 尾 ret 
    (0x6f1e9710, 'IssueTgt_Core', 408, 'e55dc3', '28fd3a910e40efc68823d936a07a1a95248d808606f2cf50cc32b16e48a0bf9b'),  # 尾 ret 
    (0x6f1e8fb0, 'IssueBuildOrder', 29, '000000', '7c03cbd25590cb735465f5f3eb847486f1d1f41cfef34b72d286be2838f5866b'),  # 尾 jmp 0x6f1e8fd0
    (0x6f1e8fd0, 'IssueBuildOrderById', 173, 'e55dc3', '06dd49124da18c308e1149cb670c0bde21c6936b9e2a49306f32e1c0fa6f3612'),  # 尾 ret 
    (0x6f651920, 'BuildOrder_Core', 2883, 'c23800', 'cd7a6dd32e12c3ca866a6ec665ecfda2c5c1018c6711b8f19f728f89bfadd707'),  # 尾 ret 0x38
    (0x6f1fae10, 'OrderIdStr_To_Id', 37, 'c15dc3', '2cc63db903be4687a3631233f64c8c909e2bdaf5496f0599160ca2c97c36b216'),  # 尾 ret 
    (0x6f1e9120, 'IssueInstantPointOrder', 29, '000000', '4ecacf005cabfd05bb4ee22f7025fa04bc4473ba7b30d014d0664867b3f70d02'),  # 尾 jmp 0x6f1e9140
    (0x6f1e9140, 'IssueInstantPointOrderById', 134, '5e5dc3', '6e572c787a561f81bc586d24c8204bcc57d1f94c77f72fabb6bd91fb6e7980ff'),  # 尾 ret 
    (0x6f1e91d0, 'IssueInstantTargetOrder', 29, '000000', '7a5a27248daf1cdedf5a2b05178e4c2b01eaa3eb164eabed68c8fa8ecdd07505'),  # 尾 jmp 0x6f1e91f0
    (0x6f1e91f0, 'IssueInstantTargetOrderById', 279, 'e55dc3', 'b09ccd90f30f3223fd44684851705f177da5f4441dc05cead5698c602404db77'),  # 尾 ret 
    (0x6f1e9310, 'IssueNeutralImmediateOrder', 29, '000000', 'ca0bcc55c028bfd3b2233c207176695a7d3582c59c32388e31c7dacb0f034be7'),  # 尾 jmp 0x6f1e9330
    (0x6f1e9330, 'IssueNeutralImmediateOrderById', 59, '5e5dc3', '7f13783891571f26b27508cb8c15531af00c4c7625229ef43269c3762ecc3127'),  # 尾 ret 
    (0x6f1e9370, 'IssueNeutralPointOrder', 29, '000000', '3652be184644e39d3d5c95589e97aef96ae689f9273b4d778f80499c12ad55f9'),  # 尾 jmp 0x6f1e9390
    (0x6f1e9390, 'IssueNeutralPointOrderById', 65, '5e5dc3', '5355c758f9c2a3a5781156a3cc57718c1225e13fbeacb9665e06f5038a57e1d8'),  # 尾 ret 
    (0x6f1e93e0, 'IssueNeutralTargetOrder', 29, '000000', 'bd7a52a0d6b1c6c120214c5babb8eef13e915c21361c5ccae9964d0732695aa6'),  # 尾 jmp 0x6f1e9400
    (0x6f1e9400, 'IssueNeutralTargetOrderById', 80, '5e5dc3', 'bc8d7144dd175bafd5809928e314bae04d216fa2754c720e78a86f101c9145e4'),  # 尾 ret 
    (0x6f1d03d0, 'Player_FromHandle_Gate', 310, 'e55dc3', '448b9fe429e7dc073c9045dbe20291ada2ed9410a44a97bf992fa6838c5a996e'),  # 尾 ret 
    (0x6f1f1900, 'OrderName_To_Id', 39, '5f5ec3', '58ed62608673145e7a24a3423e85f9b6ff54bed7c452dea7cc9014635dfaa556'),  # 尾 ret 
    (0x6f1e6d40, 'GroupImmediateOrder', 29, '000000', '5900051a3b4a213663cdcf48544f61e1ffc3106d90119f559d4dbae0e5d3aab8'),  # 尾 jmp 0x6f1e6d60
    (0x6f1e6d60, 'GroupImmediateOrderById', 31, '005dc3', '51ca4d6440af5756525c89402b5eedebe21fd0edc46535153b24d7df52a1686a'),  # 尾 ret 
    (0x6f1e6d80, 'GroupPointOrder', 29, '000000', '717c20e21174e0e1c56a153c1b8daa54242f5012fb96e60c53c93ed1a98c921b'),  # 尾 jmp 0x6f1e6da0
    (0x6f1e6da0, 'GroupPointOrderById', 37, '005dc3', '1cf78adedb6847d5e0becc42962a5a6aa47aaa8b6742d72d5bd349a2c663a96f'),  # 尾 ret 
    (0x6f1e6dd0, 'GroupPointOrderByIdLoc', 62, 'e55dc3', 'db922b0130661211e5bde6359fddcb0f4ff225385ef08f84dd387d6cab0e6ce1'),  # 尾 ret 
    (0x6f1e6e10, 'GroupPointOrderLoc', 29, 'ffffff', '6d764078a2202981a58ff479de31e8a78c6db9447d034d3bb1a8cbe48f13ba75'),  # 尾 jmp 0x6f1e6dd0
    (0x6f1e6e60, 'GroupTargetOrder', 29, '000000', '863b219f08c810decd1df36f96cb358e112b9b4e6f8de8e55b97f8c9588ea6ee'),  # 尾 jmp 0x6f1e6e80
    (0x6f1e6e80, 'GroupTargetOrderById', 51, '5e5dc3', 'de23f2b9297aadfc485a0fe83b3c1e795a454cf2d48076d0dd042287ea3f8be7'),  # 尾 ret 
    (0x6f21ce60, 'GroupIssueImm_Core', 104, 'c20800', '8a396baaf2f2536a8918c72c3ad3ff1bb4cf7b12670223b28e8fb03446837ea7'),  # 尾 ret 8
    (0x6f21d0a0, 'GroupIssuePt_Core', 347, 'c21000', 'f71a4c066e02db70bcbca7faf2d646b87c2cc18b2408abb66254bbd31a3d96a3'),  # 尾 ret 0x10
    (0x6f21d200, 'GroupIssueTgt_Core', 456, 'c20c00', '45be4a0cfd2541bfe49d771f5b28d8d98c88a934be885575591a4ce79168ce1b'),  # 尾 ret 0xc
    (0x6f2110e0, 'Group_Broadcast', 372, 'c20c00', 'cc8baca9f5072d88c1b84238cde289480766bc28b09c2071e7af6d8c904f9416'),  # 尾 ret 0xc
    (0x6f275d90, 'Group_Snapshot', 310, 'c20400', 'bd17e57b326d9283f48f924e6d5fc6307e483d00457a014333f6f6d2a08bc154'),  # 尾 ret 4
    (0x6f2163f0, 'Group_Cb_Imm_Issue', 85, '5b5dc3', '1d66d021dd91d8066418f6e5e10b8752d70e4950346b2c364c90720b8ade13c0'),  # 尾 ret 
    (0x6f216530, 'Group_Cb_Pt_Issue', 206, '5b5dc3', '3f9b0ed4e772c57e056f69c171488f1594f510a541e4b7080ab4e7950f2f6df1'),  # 尾 ret 
    (0x6f216600, 'Group_Cb_Tgt_Issue', 329, '5b5dc3', 'e54dc9c3260f492e0e114c6159c68d520f4ffcff529c117ab6bc1284cbcf293e'),  # 尾 ret 
    (0x6f2161b0, 'Group_Feedback_Submit', 316, 'e55dc3', 'e3883866b399879eff89ff32bc88ea0babf5fc8adce169dd2c26dedea1041a9a'),  # 尾 ret 
    (0x6f8806a0, 'RandThreshold_Gen', 65, 'c20c00', 'c857639ef4a0cca49317ee6cb6db78ed38d9b98ef59a2781dc9cae6844990620'),  # 尾 ret 0xc
    (0x6f0527e0, 'SoftFloat_Mul', 203, 'c20400', '6a25acc3738ebef14776e129dc491710fb92843947fd30b4f7754ebf8db02cb5'),  # 尾 ret 4
    (0x6f0529d0, 'SoftFloat_Add', 274, 'c20400', 'f970aaef169f28d3d737ba0eb8b94ed25db2e6732a4aff55f6812cbb7f629158'),  # 尾 ret 4
    (0x6f0528b0, 'SoftFloat_Sub', 260, 'c20400', '543f212109ee4c866652f7f27ead489a7da691b7a70d8abd625cb00b0340b432'),  # 尾 ret 4
    (0x6f052b50, 'SoftFloat_CLZ', 29, 'e55dc3', '5394b919c349bb22c6ed4fece17be9b9ab17edda74d8cb8800ccad70e07c71b7'),  # 尾 ret 
    (0x6f222820, 'CItemPool_PlaceRandomItem', 231, 'c20800', '121a1f343d9e2e30ad8960e425b51f2191411d300d9457b17b6962d77bd2d596'),  # 尾 ret 8
    (0x6f639b20, 'Item_ChooseRandomItemCore', 310, 'c20c00', '119b93a694f02076d884aa0b7ebbe5a786dfbc2e98213441e84c2e26fe13d14a'),  # 尾 ret 0xc
    (0x6f675f30, 'RNG_RangeIndex', 43, 'c25ec3', '00f35691d8af2114275a82da31c5df29f1ddae722bd378d1d0561e4bd607a1bc'),  # 尾 ret 
    (0x6f63a040, 'Item_Create', 385, 'c20400', 'e5415d309d5594a0155113e993e4111a4fa7d77244e130e9b0e319b443761228'),  # 尾 ret 4
    (0x6f199400, 'RNG_Next', 178, 'e55dc3', '0bd24ced08b22115f26e09a9d018f4b5aeabf2a456bc2f96ea6a8ea0482b8691'),  # 尾 ret 
    (0x6f3cb100, 'CAbilitySellItem_Ctor', 275, 'e55dc3', 'd92d9e629e1685531947955c0ef6daa29000e53d2bb3108cfb405e7e433e9962'),  # 尾 ret 
    (0x6f3e80e0, 'SellItem_PostSale', 303, 'c20400', '213b9bd11634b7afbc4ee3278448e9c50288bf5b595d8f2f7ac5382e96c48d6d'),  # 尾 ret 4
    (0x6f406410, 'SellItem_OnEvent', 235, 'c20400', 'ba894001c1c2ebe60998f340c9b2caab29448280dd743340e6293437407e265c'),  # 尾 ret 4
    (0x6f3e0820, 'SellItem_SellGate', 399, 'c20c00', '9fcfdb6f511286f8a26f800b7f34afbb4ad26bb0268655a7ea0526e77c72c875'),  # 尾 ret 0xc
    (0x6f3dc780, 'Player_CanAffordItem', 317, 'c20800', '2021ef2bd7ab64df59f3d8bd771cd8f586a6ed6b73de11a1558aece8ad4674b5'),  # 尾 ret 8
    (0x6f3d85a0, 'SellItem_AddItemToStock', 447, 'c20c00', '980d7fcfdbee89a0ebc1f49726f3de99937d072cf9129cf20b87eb15f9469217'),  # 尾 ret 0xc
    (0x6f3df5d0, 'SellItem_PlayerGate', 94, 'c20c00', 'e8ff0c9e0de38d452a6eeac1465dc24eaa4c8e2e17172f0e753003338c8f23ba'),  # 尾 ret 0xc
    (0x6f407cd0, 'Shop_PurchaseCore', 690, 'c20400', '4d0e345730d93ea3f46848d9acec464b9c298a94b4db7e006ff693c528aabcad'),  # 尾 ret 4
    (0x6f46f440, 'Unit_FindAbility', 300, 'c21400', 'fd6b2fca5a9564dc04c3f59a0fd52abd4cde61895c1a947826ec641a1fee3202'),  # 尾 ret 0x14
    (0x6f3f9370, 'SellItem_GetBuyer', 165, 'c21000', 'bfba52fea1525aa58765a76002ccc26c5d917de29c5f759245fc4332a1964c96'),  # 尾 ret 0x10
    (0x6f3dce30, 'Player_IsRegisteredAtShop', 74, 'c20400', 'b6fa520de34296301d32f381d21476c0a6c059ba85df7a6ae1964075c567ef5b'),  # 尾 ret 4
    (0x6f651470, 'Unit_CanAddItem', 149, 'c20c00', '47b4875ef3f57e0f24652baa2e0e3b17f26621276623b19cf76b9f09bbb1061b'),  # 尾 ret 0xc
    (0x6f038ae0, 'Ability_OwnerUnit', 49, '33c0c3', 'b26c7f2be5f850676a80574cb424ac288d4beca54f2298d713f9330887c07311'),  # 尾 ret 
    (0x6f414520, 'SellItem_SetItemTypeSlots', 198, 'c20400', '9d4490ae3de34e2c4a80cf0473a0db4f1adba3e79036baab06aa15c84596afe1'),  # 尾 ret 4
    (0x6f40eaf0, 'SellItem_RemoveItemFromStock', 94, 'c20400', 'f5f2f179c19a9e01b40bd3a2df313a1dfcd32ed9d1606ef781250487aacecb87'),  # 尾 ret 4
    (0x6f3f82d0, 'AbilityId_Asid', 6, '7341c3', '12722fc810af4bb202c0921e0a6c75cd3f2dc41fa1265c4bb73540248d34cde7'),  # 尾 ret 
    (0x6f1e9980, 'native ItemPoolAddItemType', 30, '005dc3', 'ff9e4e85bcbe8809f65a93c98b39006eb8873abd124eeab7b6af1d05744794ad'),  # 尾 ret 
    (0x6f1e99a0, 'native ItemPoolRemoveItemType', 27, '005dc3', '36d4a321ed00da7db51b0c74a741151fd20e93139d1911d06ed5c8e7634e8bf7'),  # 尾 ret 
    (0x6f2098a0, 'CItemPool_AddItemType', 170, 'c20800', 'eb31f421ffa15667dfdaadfc84f218b2e85e4d8ec8dc8e39d7ffc43755eaf0c5'),  # 尾 ret 8
    (0x6f226c60, 'CItemPool_RemoveItemType', 183, 'c20400', '5e05cd31fa845b1dcfe78a7b3c5bb5333ecd0795dc91a513290631c3c48c4e8b'),  # 尾 ret 4
    (0x6f1f1cc0, 'native PlaceRandomItem', 64, '5e5dc3', 'ec9a3bec96164653a308f40c3df8f7d81ccef4619198151e4fd518c03ad8d719'),  # 尾 ret 
    (0x6f1db0c0, 'native ChooseRandomItem', 24, '005dc3', '46dfa7291676ab38dced99cd3c818cb043e4b7a0fb25aeb793653439da1d0433'),  # 尾 ret 
    (0x6f1db0e0, 'native ChooseRandomItemEx', 22, '005dc3', '501d9b8881a795f1d4897a0800646ae1756cc833973c526cb9abdd20571d1edd'),  # 尾 ret 
    (0x6f1cfd90, 'HandleToAgent(pool)', 310, 'e55dc3', '32d53dedb4fe0166791a842928668ab024ffa4d794df428bf34b5c80c54f583a'),  # 尾 ret 
    (0x6f1c3200, 'HandleRegistry_Accessor', 34, '065ec3', '53a47ec3ea1d1712d929026443f17f9111f59bcf51c163b53f828a50b25519ea'),  # 尾 ret 
    (0x6f2651d0, 'HandleRegistry_Create', 322, 'c20800', '4d67078aa0e507786d526832953e8a0f86473a0f5607a0bdf0bfdb129dc317b9'),  # 尾 ret 8
    (0x6f1d9fd0, 'native AddItemToStock', 62, '5e5dc3', '970c54e120db7d0b05ec45d7db802e76a23774ed29c06e0b9f0b554dff906b8f'),  # 尾 ret 
    (0x6f1f5d30, 'native SetItemTypeSlots', 56, '5e5dc3', 'afa007071639970625d07dfc7a7daa16a857fc2cc2929380b9cd57d414c7ada0'),  # 尾 ret 
    (0x6f1d9fb0, 'native AddItemToAllStock', 19, '005dc3', '032ace345426029086ebf0ed14ee64c2d9f6900c7e61619f546714d7f31371d9'),  # 尾 ret 
    (0x6f1f2d30, 'native RemoveItemFromAllStock', 12, 'be2100', '4dd1a507ff2864a91b52348196bdf4d3076290b11477abb898304757969920e1'),  # 尾 jmp 0x6f40eb50
    (0x6f1d1550, 'HandleToAgent(unit)', 310, 'e55dc3', 'b89f93004aadffbe086a9ed3d7fea955e057c3c0a1f5d209a4c22d620d344170'),  # 尾 ret 
    (0x6f3d8770, 'SellItem_AddToAllStock_Core', 93, 'c20400', 'baf899c684f8600602871055cdf4214d2894f1efe94c27b00cae33d284312309'),  # 尾 ret 4
    (0x6f40eb50, 'SellItem_RemoveFromAllStock_Core', 92, 'e55dc3', '63499333f732b89d13ccdf881eec16c132f01f6b0464453c6a2de7ae19f048a2'),  # 尾 ret 
    (0x6f02f230, 'ForEachAbilityInstance', 110, 'c20800', 'db076b3a1389bb9bc513f9381d1407fc85372df712892b6c9af45ec415833698'),  # 尾 ret 8
    (0x6f4122a0, 'AllStock_Callback', 38, '0000c3', 'c0c63e498972ab5878fc32dd8226e998ddab0b6dce388fb8e3d7d674ac7d027e'),  # 尾 ret 
    (0x6f1e28d0, 'GetHeroProperName_Native', 154, 'e55dc3', '72a050a536a0de127ce929c90c3ba63dca2ce7513271076aaf1efbfd708c7c1d'),  # 尾 ret 
    (0x6f668dd0, 'Unit_HeroData_Thunk(+0x1f0)', 15, '27eaff', '86c5e435f701fca1af34d372fa61678dde631b8c03db5e680b762bf4e302a9dd'),  # 尾 jmp 0x6f50b550
    (0x6f50b550, 'HeroProperName_Format', 139, 'c20800', 'd5dcad0d4754de99859ff291d33f17ca68476431ad9475423215a64cb7f72aa1'),  # 尾 ret 8
    (0x6f31f1f0, 'HeroProperName_RomanSuffix', 275, 'c20400', '7502a1d67cd30c0054f3095a5065dea0913a322fa11329d9a95a4914dcc36ac7'),  # 尾 ret 4
    (0x6f325590, 'HeroProperName_Read(typeId,idx)', 52, '6f5fc3', 'e6d450ca476372928144a016f709f5e48fb13fc66db2768bfec69a3d1bcf9ea2'),  # 尾 ret 
    (0x6f26c800, 'HeroProperName_Allocator', 230, 'c20400', 'efe92bf05beb1cb49b67df38cfb46e72d7db81d75967690b84d9932f68159277'),  # 尾 ret 4
    (0x6f67ad90, 'CUnit_AttachEarlyWarn', 163, 'e55dc3', '2d7d693b7ed3e4600fe39e8ca8f36a3c0fac48b7663c12bf9efc62d8af420a0a'),  # 尾 ret 
    (0x6f65c480, 'CUnit_Die_Guard', 212, '420000', '8fc4b173479e27c8504a14f95a0410105f8711c6a933f7de0cf665db7d34b26e'),  # 尾 jmp 0x6f6607d0
    (0x6f4e4420, 'CUnit_BucketHooks', 400, 'c20800', '523a0ecb79577a208dafbbb3e6c7b123f15882f90c5c868ece12c14cec153c22'),  # 尾 ret 8
    (0x6f10e8c0, 'FloatListener_EntersBand', 218, 'c20800', 'bb5128a0c3bd7901483bc30a62fb4525cd60c1ccdba142d72063880e3472fe7d'),  # 尾 ret 8
    (0x6f10dc00, 'FloatListener_OnChange', 172, 'c20400', 'd71afea3db78f3f64cb40687d0f28d0dfe0b65a4104762dc25d6d7093dac7458'),  # 尾 ret 4
    (0x6f5aa9f0, 'CBuffDrain_0p1f_Listener', 275, 'e55dc3', 'cb43d7b13d17cefb0a8e209ae8ce7d3289834fbe266f866afc0270456983b697'),  # 尾 ret 
    (0x6f03aeb0, 'FloatListener_Attach', 121, 'c21800', '24980fcc243a5410ca79e09d50954119bf661c9a044a49fec96ff9cd53a7f559'),  # 尾 ret 0x18
    (0x6f003450, 'FloatConst_0p005_Thunk', 15, '070500', '2e8e462915c4e2dfe210ad722971830905df327f1a6c037cd089d02c73ed841f'),  # 尾 jmp 0x6f053bf0
    (0x6f3aca90, 'CCommandBar_RegisterOrder', 310, 'c22400', '61d17cb8ab61c809fe568e675d6644c453ad6eee8ea9c9b3631ef41646284ff6'),  # 尾 ret 0x24
    (0x6f3552c0, 'Game_RegisterIfAbsent', 66, 'c22400', 'ef03306770311c8808f528426f80cc980679c5b2ffdc9d3bc69cf009a9f2de94'),  # 尾 ret 0x24
    (0x6f355290, 'Game_Register5', 41, 'c21c00', '1b9f48ae1de3bcc5a9f28bd96fa516d9afabe0709690ee4e62958c9fad33080a'),  # 尾 ret 0x1c
    (0x6f359a80, 'Reg5_Static', 52, 'c21400', 'fd77db60b3345746c95ecc4d592e42ebdc53945311912232eaa36ef70785702b'),  # 尾 ret 0x14
    (0x6f359ac0, 'Reg7_Static', 58, 'c21c00', '084a964e0896a4d8804ae671536606aca75011e938fe90f47404088ed458c1a3'),  # 尾 ret 0x1c
    (0x6f34df50, 'Game_ReRegister', 67, 'c20c00', '040fcd1b575740d3b904406deb080d1ec75287e06a8e637e4b989dda0f1ff4f6'),  # 尾 ret 0xc
    (0x6f398950, 'CCommandBar_FindButton', 94, 'c20800', '0291790949b8eb0753c10be2d79b72726dfca0f5dced89590920b57a6001fe31'),  # 尾 ret 8
    (0x6f17a760, 'TSHash_Hash8', 105, 'e55dc3', 'd8efab4324f972cbf7e45cc15f749faca0c317d6b111c4689c215f09e3b2667c'),  # 尾 ret 
    (0x6f37fc80, 'CCommandBar_Ctor', 396, 'c20400', '84b01f6d84bcf78380ca91f52c766a3b55a7c3ec69d976d0cb310add3dea21a0'),  # 尾 ret 4
    (0x6f37e350, 'TSHashTable_Ctor_OrderTypeReg', 118, 'ff5ec3', '36512b28373a2d7166460eeeb0278cf7fda55147f8a1cc1fa3672a4e152f6fc2'),  # 尾 ret 
    (0x6f37e2d0, 'TSHashTable_Ctor_ButtonRec', 118, 'ff5ec3', 'dbdfd89c1c5765fb541a83afa6b32dcbca17a60c5e78ddca0cb69ceb2bca458a'),  # 尾 ret 
    (0x6f39c280, 'TSHashTable_NewNode', 197, 'c20c00', '472407775a3399757955761cb2482286341833ac867797a7b581d7352552a7b0'),  # 尾 ret 0xc
    (0x6f39c3f0, 'TSHashTable_AllocNode_Key8', 156, 'c20c00', 'aa29f35b80b54568ffc4123aa9f593839ff807c8d4e6b768ee45c63a6a1a8436'),  # 尾 ret 0xc
    (0x6f39c490, 'TSHashTable_AllocNode_OrderTypeReg', 156, 'c20c00', 'b08d4f0c863806b96ef9529e971bec808c71d1594b4945211109555e9506979e'),  # 尾 ret 0xc
    (0x6f39b8f0, 'TSHashTable_CreateBuckets', 85, 'e55dc3', 'f37a22938ec17547b491da00b87786a0c0a21694e9038cba4946ca87f93cf4fc'),  # 尾 ret 
    (0x6f39e5b0, 'TSHashTable_GrowCheck', 137, 'c20400', 'b739b808083224257c0b1bceb0e421c6988241f528c2702296ec835364e68509'),  # 尾 ret 4
    (0x6f399d30, 'TSHashTable_GrowRehash', 554, 'c20400', '99d87628fe4cda6c843e6c15f76157d7838b65e10f734e4c2417d8d933bab747'),  # 尾 ret 4
    (0x6f3b04f0, 'TSBucketArray_Resize', 245, 'c20400', '29be0e2c49c09464c790febefbcd1b88cb5891179897e9578a068c9a245225b6'),  # 尾 ret 4
    (0x6f3a8e80, 'TSBucketArray_Realloc', 319, 'c20400', 'ec9237e70d46e54112037c15bcfdd3d119cda9f3ceb7a657360c00a80acbabd5'),  # 尾 ret 4
    (0x6f3b6370, 'TSList_Clear', 67, '5f5ec3', 'e298824f419881795cf0987e574e70811f689862682b3a99a795ffa0e1dd29fa'),  # 尾 ret 
    (0x6f3afe10, 'ButtonRec_SetArt', 48, 'c20400', '822ffef59ba3aefdb7744dfb66023ec468ec374808a7742ecd09a0c654cb2c9c'),  # 尾 ret 4
    (0x6f332860, 'ButtonRec_RegisterDisabledArt', 140, 'e55dc3', '012dbc3ef3d1d4c65b265292d1d21fa95aeeb94e3c104c16e44f65e22f1736ae'),  # 尾 ret 
    (0x6f324cf0, 'Profile_PosPair', 98, 'c20800', 'd40fb77c8982925a43818fc964b0969d76f1e8d170f50c2eb7d20c13cc0ba9d4'),  # 尾 ret 8
    (0x6f3240b0, 'Profile_KeyWithIndex', 99, 'c21000', '9ccb487c8595ec20a811476b325a2aaf15e424e5585352f2dd00097b526cabe0'),  # 尾 ret 0x10
    (0x6f3232c0, 'Profile_Art_Thunk', 10, '000000', '6174f0c9bbe849831166abd0bbadf38d432c48235e9134ec1b29398690b36d92'),  # 尾 jmp 0x6f3232d0
    (0x6f3232d0, 'Profile_Art', 63, '986fc3', '01bcf1dd171a2a964c5631f0e9ac4ff20bb5dd407f5143bf35143756b9c1d94d'),  # 尾 ret 
    (0x6f326b20, 'Profile_ButtonPos', 53, 'c65ec3', '96b184e9dfa5deb4c52279ef74099b239261b84c738726eb51373c882949ffe5'),  # 尾 ret 
    (0x6f326ae0, 'Profile_ButtonArt', 51, '6f5ec3', 'eaae70529355285da619d6936ad8d85a8cf4984a248c91bc5bb602f03d96ff57'),  # 尾 ret 
    (0x6f325e80, 'Profile_ResearchArt', 24, '403cc3', '3a77735689acdcb350c4b6306105f738ed4bc9faa946dc7afb41bf438ce8516f'),  # 尾 ret 
    (0x6f325ea0, 'Profile_ResearchButtonPos', 47, 'c65ec3', '6d6d3a967d89de9c62486040d1e32352f763e5e7c74d94e2eecaec0700b27b56'),  # 尾 ret 
    (0x6f3269e0, 'Profile_UnbuttonPos', 47, 'c65ec3', 'bb27ff1435f6e588ae6b4095b0a29cb8cad4a838539f44861290f58ac567a65b'),  # 尾 ret 
    (0x6f3269b0, 'Profile_UnbuttonArt', 24, '4038c3', '02f019a74ac1d1e706731da34bd6dcd0c84173874c4112bc937129100f5b2415'),  # 尾 ret 
    (0x6f323260, 'Profile_ButtonArtIdx', 51, '6f5ec3', 'bb26d1989d1e8ec4b91acf4b6b715b5d768f8b742679d70038c87456ecf44ec4'),  # 尾 ret 
    (0x6f323310, 'Profile_ButtonPosOf', 47, 'c65ec3', '99dfa8a1d984588da62c4bee4c9d2ba14f48643a48df47154102fb4e31b30981'),  # 尾 ret 
    (0x6f322c30, 'Profile_ClassDef', 127, 'e55dc3', '4da6ab1846c7e7590a27d01f2190a6192064a1e49c176b8bd2678e27a128dba4'),  # 尾 ret 
    (0x6f3fac30, 'Ability_ClassDef', 43, '33c0c3', 'f4eb60f38e411c18248f3f76e000dea4cad779cc43be877cf1ac0dac280d340c'),  # 尾 ret 
    (0x6f333660, 'ProfileMgr_Init', 225, 'e55dc3', 'c52758b07a3f942bd4f550b9196352d2a21e24060cca8a31547d89a9c67809f0'),  # 尾 ret 
    (0x6f326450, 'ProfileMgr_FindRecord', 137, 'c21000', 'e97e17f79a732004f7d9e8a02279829dc495ae7c0f68f19087482d498fa4b427'),  # 尾 ret 0x10
    (0x6f324ad0, 'ProfileRecord_GetString', 146, '5e5bc3', '79eb4ef8387a097c874f6f65c6c17f70a43ef78f1c68fc112b05316c5c9aa72a'),  # 尾 ret 
    (0x6f358580, 'CommandBar_Refresh', 30, '005ec3', '3eb846b19187ac25629721905970afa468e262710390394c405e70016f1c8b45'),  # 尾 ret 
    (0x6f3d92f0, 'SellItem_AddItemToStock2', 447, 'c20c00', '328089661a282a9995da1a8601a23108bf25e1bdf9d71c4c139c7b5965672615'),  # 尾 ret 0xc
    (0x6f3f1420, 'CAbilitySellItem_RegisterButtons', 140, 'c20400', '0cc5fbf20cd1c0dfba41fd7b3c4852ece7286feafe067e5e4a5db363a08676bb'),  # 尾 ret 4
    (0x6f40c9d0, 'CAbilityAcolyteHarvest_RegisterButtons', 117, 'e55dc3', 'd4cd828918ffc8a231b5572260c1644179c962aca0c7da084e651141e725950f'),  # 尾 ret 
    (0x6f40ca50, 'CAbilityAura_RegisterButtons', 455, 'e55dc3', 'e0468296ae05f0118a77d561336193fbf3f8bfc18bb8fca39a0934a2a9b42356'),  # 尾 ret 
    (0x6f40cc40, 'AcolyteHarvest_LoopSites', 63, '5f5ec3', 'e3abdcd6c94d63d7003bc9aea7d3f732e897691db0349a050105416c79ce7286'),  # 尾 ret 
    (0x6f40cc80, 'AcolyteHarvest_CancelSite', 66, 'e55dc3', 'b5bb0edf0fa25f48ae8ccb0909ff9496e5b095be1bc6d755e3cb697a85cff210'),  # 尾 ret 
    (0x6f40ce00, 'CAbilityButton_RegisterButtons', 442, 'e55dc3', 'd5e78012b90cc37f793d203b1773579d0c1f920b4663f1e0d0ec4199abe0b52d'),  # 尾 ret 
    (0x6f40cfc0, 'CAbilityHarvestBase_RegisterButtons', 141, 'e55dc3', 'd02e4b5d8bed6347ce4ec12018e27b6778be6f426de845b1b76c860d603e0c36'),  # 尾 ret 
    (0x6f40d050, 'HarvestBase_ReturnOrders', 135, 'e55dc3', 'b673a69a7083141d80b679cdf01966fe5516ad0f8ab82b04d9dfbf79f859192d'),  # 尾 ret 
    (0x6f40d0e0, 'CAbilityHarvestLumber_RegisterButtons', 355, 'e55dc3', 'ddfc3178c635ac9a7cd31ca7ecf1ce6475cf0176677b587c45ddba6d032e987e'),  # 尾 ret 
    (0x6f40d250, 'CAbilityRally_RegisterButtons', 184, 'e55dc3', 'c143a3bfc973b719c3fac4cdac995e49aba8e36a258bf7f8895603a18593a042'),  # 尾 ret 
    (0x6f40d340, 'HarvestLumber_LoopSites', 64, '5f5ec3', 'cbaae769f5d2daf25553cd7d9ea19d0502f55e02e40b7dc75ef827659e43817c'),  # 尾 ret 
    (0x6f47def0, 'GlobalCmd_RegisterButtons', 237, 'e55dc3', '4a4acf35cd1eb6f65bd07270c4b685fcb25549e4e5ab38dbcd7d207cbc06f1cf'),  # 尾 ret 
    (0x6f4ca1d0, 'CAbilityCouple_RegisterButtons', 98, '5f5ec3', '7d3de53a8a96371ead35ea08976b4c50919df14b701ab6c6de7385b8bb9d9b3c'),  # 尾 ret 
    (0x6f502d90, 'CAbility_SkillSiteA', 155, 'e55dc3', '8b2f52f811877f2fa8c7cd58c1ee16f2ebd53efbc2b6b62375789915ca72d32f'),  # 尾 ret 
    (0x6f502eb0, 'CAbility_SkillSiteB', 155, 'e55dc3', 'a2770f93a9e240ac92f581027e2bf0e8a08ed2aaec5789dd8a81009be2989d74'),  # 尾 ret 
    (0x6f502e40, 'CAbilitySacrifice_RegisterButtons', 111, '5f5ec3', '3d425cb1bf3971f4cc8799c26448b6255d0375fe650da1e88a8ba8a99d35637d'),  # 尾 ret 
    (0x6f502f50, 'CmdCancel_Site0x20', 114, 'e55dc3', '677610c57174cd58b7d00189150bae3cfb4c523baafbb7ff677bd0e3a58f8095'),  # 尾 ret 
    (0x6f50c730, 'Research_RegisterButton', 71, 'c20400', 'bf2b2a24545f1502cf0fbb2e7f823d3d9303a495b9562d8842cf129d898d7cbf'),  # 尾 ret 4
    (0x6f50c780, 'HeroSkill_RegisterButtons', 187, 'e55dc3', '97cd65ae91c448228d9492ac4c63f002305512d0df2f2b99136a0fbd772d5897'),  # 尾 ret 
    (0x6f547450, 'CAbilityBuild_RegisterButtons', 232, 'e55dc3', '778a14264bd7d7c21fa89e7b3a12c988f0ca99234e5ac38d3e9a32254138b7e4'),  # 尾 ret 
    (0x6f547550, 'CAbilityEntangle_RegisterButtons', 203, 'e55dc3', '17af8860a14f4e94e4ede971d7b4d8933d16efbeaa66ec63b78a49bb6bbf9ad5'),  # 尾 ret 
    (0x6f5e0ea0, 'UnitCmds_MoveStopPatrolHold', 185, 'e55dc3', 'b67c88d3019655d640711427fbfc1d3623e8761e1f3e3a8150a8abb9546808b4'),  # 尾 ret 
    (0x6f628b80, 'CAbilityMilitia_RegisterButtons', 181, 'e55dc3', '85d434c71e53ec9aa8ed30259f15c424e2e097fdcce9e488c60cbfc55f2a017f'),  # 尾 ret 
    (0x6f628c40, 'Militia_UnmorphSites', 163, 'e55dc3', 'e005f5d746d7403cf395b0d5a45bc65cc584dbe7bf4429459989262685f11e2a'),  # 尾 ret 
    (0x6f673c30, 'UnitTypeInit2_PurchaseButtonSite', 1181, 'e55dc3', 'db5539b38f7eff06837a78b97ad90ed6fdc92495bbb2e2b5fa6d1e7172621986'),  # 尾 ret 
]

# 契约函数引用的绝对数据格：(VA, 文件 dword；None＝节内 raw 数据之后，加载时清零)。行尾注节／引用函数。
DATA = [
    (0x6f950d8c, 1065353216),  # .rdata file <- UnitTypeInit2_PurchaseButtonSite
    (0x6f950d90, 0),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f951c84, 1634100548),  # .rdata file <- ProfileRecord_GetString
    (0x6f9528ec, 1862475696),  # .rdata file <- FloatListener_Attach
    (0x6f952930, 1634692166),  # .rdata file <- FloatListener_Attach
    (0x6f952fb0, 25637),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f959e08, 76),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f9612c0, 808463920),  # .rdata file <- FloatConst_0p005_Thunk
    (0x6f965c00, 32),  # .rdata file <- HeroProperName_Format
    (0x6f970788, 1862475696),  # .rdata file <- GroupIssuePt_Core, GroupIssueTgt_Core
    (0x6f970838, 1113340484),  # .rdata file <- GroupIssuePt_Core, GroupIssueTgt_Core
    (0x6f986290, 1680175909),  # .rdata file <- ProfileMgr_FindRecord, Profile_KeyWithIndex
    (0x6f988090, 1097100611),  # .rdata file <- GlobalCmd_RegisterButtons
    (0x6f98809c, 1097100611),  # .rdata file <- GlobalCmd_RegisterButtons
    (0x6f988108, 1130655043),  # .rdata file <- AcolyteHarvest_CancelSite, CAbilityBuild_RegisterButtons, CmdCancel_Si
    (0x6f988144, 1214541123),  # .rdata file <- UnitCmds_MoveStopPatrolHold
    (0x6f988150, 1298427203),  # .rdata file <- UnitCmds_MoveStopPatrolHold
    (0x6f988158, 1348758851),  # .rdata file <- UnitCmds_MoveStopPatrolHold
    (0x6f98817c, 1399090499),  # .rdata file <- HeroSkill_RegisterButtons
    (0x6f98818c, 1399090499),  # .rdata file <- GlobalCmd_RegisterButtons, UnitCmds_MoveStopPatrolHold
    (0x6f9881b8, 1953789250),  # .rdata file <- AcolyteHarvest_CancelSite, CAbilityBuild_RegisterButtons, CmdCancel_Si
    (0x6f9881cc, 7366996),  # .rdata file <- UnitTypeInit2_PurchaseButtonSite
    (0x6f9881d0, 1919246933),  # .rdata file <- UnitTypeInit2_PurchaseButtonSite
    (0x6f988260, 1819305298),  # .rdata file <- CAbilityAcolyteHarvest_RegisterButtons, CAbilityAura_RegisterButtons, 
    (0x6f9882dc, 1634100548),  # .rdata file <- HeroProperName_Read(typeId,idx)
    (0x6f98877c, 1872270504),  # .rdata file <- ProfileMgr_Init
    (0x6f988780, 1874237004),  # .rdata file <- ProfileMgr_Init
    (0x6f988db0, 7631425),  # .rdata file <- Profile_Art_Thunk
    (0x6f9894bc, 1865541328),  # .rdata file <- ProfileMgr_Init
    (0x6f989708, 1953723715),  # .rdata file <- ProfileRecord_GetString
    (0x6f98a570, 1113340484),  # .rdata file <- ProfileMgr_Init
    (0x6f98a5f4, 73),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a5f8, 18761),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a5fc, 4802889),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a600, 22089),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a604, 86),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a608, 18774),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a60c, 4802902),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a610, 1229539670),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a618, 22601),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a61c, 88),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a620, 22616),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a624, 5789784),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a628, 19544),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a62c, 22604),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a630, 5789772),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a634, 1482184780),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98a63c, 17240),  # .rdata file <- HeroProperName_RomanSuffix
    (0x6f98ad1c, 1953789282),  # .rdata file <- Profile_ButtonPos, Profile_ButtonPosOf
    (0x6f98ad28, 1953789282),  # .rdata file <- Profile_ButtonArt, Profile_ButtonArtIdx
    (0x6f98af44, 1969385077),  # .rdata file <- Profile_UnbuttonArt
    (0x6f98af50, 1702061426),  # .rdata file <- Profile_ResearchArt
    (0x6f98af9c, 1969385077),  # .rdata file <- Profile_UnbuttonPos
    (0x6f98afa8, 1702061426),  # .rdata file <- Profile_ResearchButtonPos
    (0x6f98b0c4, 1349805383),  # .rdata file <- HeroProperName_Read(typeId,idx)
    (0x6f98b238, 1835888451),  # .rdata file <- ButtonRec_RegisterDisabledArt
    (0x6f98b258, 1229222693),  # .rdata file <- ButtonRec_RegisterDisabledArt
    (0x6f98b7fc, 1886218579),  # .rdata file <- CCommandBar_Ctor
    (0x6f98c4f8, 1835091779),  # .rdata file <- CGameUI_Accessor
    (0x6f990008, 1866055696),  # .rdata file <- TSHashTable_Ctor_ButtonRec
    (0x6f99001c, 1866055792),  # .rdata file <- TSHashTable_Ctor_OrderTypeReg
    (0x6f990030, 1863035392),  # .rdata file <- CCommandBar_Ctor
    (0x6f9900a0, 1113340484),  # .rdata file <- CCommandBar_Ctor
    (0x6f9968f0, 1768046915),  # .rdata file <- CAbilityAcolyteHarvest_RegisterButtons
    (0x6f9985f0, 1768046915),  # .rdata file <- CAbilityAura_RegisterButtons
    (0x6f99e380, 1768046915),  # .rdata file <- CAbilityButton_RegisterButtons
    (0x6f9a2f1c, 1768046915),  # .rdata file <- CAbilityHarvestBase_RegisterButtons
    (0x6f9a9d18, 1768046915),  # .rdata file <- CAbilityRally_RegisterButtons
    (0x6f9ab180, 1862408384),  # .rdata file <- CAbilitySellItem_Ctor
    (0x6f9cfa00, 1768046915),  # .rdata file <- CAbilityCouple_RegisterButtons
    (0x6f9d8550, 1768046915),  # .rdata file <- CAbilitySacrifice_RegisterButtons
    (0x6f9e868c, 543516756),  # .rdata file <- HeroProperName_Format
    (0x6f9ebe28, 1768046915),  # .rdata file <- CAbilityBuild_RegisterButtons
    (0x6f9f8224, 1768046915),  # .rdata file <- CAbilityEntangle_RegisterButtons
    (0x6fa43468, 1768046915),  # .rdata file <- CAbilityMilitia_RegisterButtons, Militia_UnmorphSites
    (0x6fa4a5d8, 852290),  # .rdata file <- CAbilityAura_RegisterButtons, CAbilityButton_RegisterButtons, CAbility
    (0x6fa4ace4, 1818850626),  # .rdata file <- UnitTypeInit2_PurchaseButtonSite
    (0x6fa4acf8, 1818452815),  # .rdata file <- UnitTypeInit2_PurchaseButtonSite
    (0x6fb59398, 981668463),  # .data  file <- SellItem_PostSale, SellItem_SellGate
    (0x6fb593bc, 1036831949),  # .data  file <- CBuffDrain_0p1f_Listener
    (0x6fb593e0, 1053609165),  # .data  file <- CUnit_AttachEarlyWarn
    (0x6fb59468, 878100373),  # .data  file <- BuildOrder_Core, SellItem_AddItemToStock, SellItem_AddItemToStock2, Se
    (0x6fb6a774, 3141592654),  # .data  file <- BuildOrder_Core, ButtonRec_RegisterDisabledArt, CAbilitySellItem_Ctor,
    (0x6fb7b868, 18734),  # .data  file <- Item_ChooseRandomItemCore
    (0x6fb82838, 1447116590),  # .data  file <- Group_Broadcast
    (0x6fb8de40, 1430339374),  # .data  file <- TSHashTable_NewNode
    (0x6fb8e050, 1447116590),  # .data  file <- TSBucketArray_Realloc
    (0x6fbae508, 1430339374),  # .data  file <- BuildOrder_Core
    (0x6fbb81d0, None),  # .data  bss <- RandThreshold_Gen
    (0x6fbb81d4, None),  # .data  bss <- BuildOrder_Core, CBuffDrain_0p1f_Listener, CItemPool_PlaceRandomItem, 
    (0x6fbb81d8, None),  # .data  bss <- BuildOrder_Core, SellItem_AddItemToStock, SellItem_AddItemToStock2, Se
    (0x6fbb81dc, None),  # .data  bss <- BuildOrder_Core
    (0x6fbb81e4, None),  # .data  bss <- BuildOrder_Core
    (0x6fbb8244, None),  # .data  bss <- BuildOrder_Core
    (0x6fbb8254, None),  # .data  bss <- BuildOrder_Core
    (0x6fbb82bc, None),  # .data  bss <- ForEachAbilityInstance
    (0x6fbc5fb0, None),  # .data  bss <- BuildOrder_Core, CItemPool_PlaceRandomItem, HeroProperName_Allocator
    (0x6fbc5fd8, None),  # .data  bss <- FloatConst_0p005_Thunk, FloatListener_EntersBand
    (0x6fbe40a8, None),  # .data  bss <- Group_Broadcast, UnitTypeInit2_PurchaseButtonSite
    (0x6fbe4238, None),  # .data  bss <- BuildOrder_Core, HandleToAgent(pool), HandleToAgent(unit), OrderIdStr_
    (0x6fbe5b64, None),  # .data  bss <- ProfileMgr_Init, Profile_Art, Profile_PosPair
    (0x6fbe5c6c, None),  # .data  bss <- ProfileRecord_GetString
    (0x6fbe613c, None),  # .data  bss <- Profile_ClassDef
    (0x6fbe6158, None),  # .data  bss <- Profile_ClassDef
    (0x6fbe6160, None),  # .data  bss <- Profile_ClassDef
    (0x6fbe6350, None),  # .data  bss <- CGameUI_Accessor
    (0x6fbec23c, None),  # .data  bss <- Item_ChooseRandomItemCore
    (0x6fbec244, None),  # .data  bss <- Item_ChooseRandomItemCore
    (0x6fbec260, None),  # .data  bss <- Item_ChooseRandomItemCore
    (0x6fbec278, None),  # .data  bss <- Unit_CanIssueTgt
    (0x6fbec4bc, None),  # .data  bss <- BuildOrder_Core
    (0x6fbede70, None),  # .data  bss <- BuildOrder_Core
    (0x6fbede80, None),  # .data  bss <- BuildOrder_Core
]


def tag_of(v):
    """4 字节全可打印 → tag 文本（'Aenu' 等），否则 None。"""
    b = struct.pack("<I", v & 0xFFFFFFFF)
    return b.decode("ascii") if all(0x20 <= c < 0x7F for c in b) else None


# 真字节节未执行到的注册站（所在函数不在本件执行面内）：商店上架 SellItem_AddItemToStock 0x6f3d85a0／0x6f3d92f0、
# 单位类型初始化 0x6f66c930／0x6f673c30——仅静态解码，无真字节截获。
REG_SITES_STATIC_ONLY = (0x6f3d863c, 0x6f3d938c, 0x6f66d8f3, 0x6f673fb8)


# ================= 注册站实参机械解码（CCommandBar 写方链；R 系列静态面） =================
# 外壳：Reg5_Static@0x6f359a80(a0=ecx, orderId=edx; [s1..s5])／Reg7_Static@0x6f359ac0(a0, orderId; [s1..s7])。
# 站＝.text 内字节级 E8 rel32 直达二者的调用指令。解码：候选入口＝{E8 调用目标 ∪ 55 8B EC 序言 ∪ INT3 后锚点} 中 ≤ 站的最近者，
# 逐个尝试「自入口线性解码到站」；自入口顺序模拟（寄存器符号值＋栈槽模型），到站时栈顶恰 5／7 槽。
# 「栈段自足」核验：站所在栈段（上一条控制转移／弹栈调用／栈指针复位之后）内压栈数恰＝实参数、无弹栈调用、ecx/edx 段内定值
# ⇒ 实参全由段内指令决定（与来路无关）。符号式里的 vt+0xNNN(reg)＝经对象虚表槽取值（能力类各异的运行期值）。
REG5_STATIC, REG7_STATIC = 0x6f359a80, 0x6f359ac0
REG_BOT = "?"
REG_REGS = ("eax", "ebx", "ecx", "edx", "esi", "edi")
REG_NAMES = {0x6f324cf0: "ProfPair", 0x6f3232c0: "Art", 0x6f326b20: "ButtonPosPair", 0x6f326ae0: "StrArt",
             0x6f326760: "Tip", 0x6f3264e0: "Ubertip", 0x6f3269e0: "Name0", 0x6f3269b0: "Name1", 0x6f325e80: "Find0",
             0x6f325ea0: "PairOf", 0x6f323260: "ArtX", 0x6f322c30: "ClassDef", 0x6f668890: "UnitAbil", 0x6f358580: "UiRefresh",
             0x6f6aa8e0: "Sub6f6aa8e0", 0x6f325fc0: "Sub6f325fc0", 0x6f40d380: "Base0x6f40d380"}
REG_POPS = {}


def reg_ret_pops(bn, va, depth=0):
    """直达目标函数的首个 ret（线性解码到 INT3／解码失败；尾 jmp 跟随）：(弹出 dword 数, 原操作数)。"""
    if va in REG_POPS:
        return REG_POPS[va]
    off = bn.off(va)
    res = (0, "?")
    if off is not None and 0 <= depth < 4:
        pos = off
        for _ in range(6000):
            got = bn.decode(bn.off2va(pos))
            if got is None or got.mnemonic == "int3":
                res = (0, "none")
                break
            if got.mnemonic == "ret":
                ops = got.op_str.strip()
                res = ((int(ops, 16) // 4) if ops else 0, ops or "0")
                break
            if got.mnemonic == "jmp" and bn.direct_target(got) is not None:
                res = reg_ret_pops(bn, bn.direct_target(got), depth + 1)
                break
            pos += got.size
    REG_POPS[va] = res
    return res


def reg_linear(bn, entry, site, limit=0x8000):
    off = bn.off(entry)
    out = []
    pos = off
    while pos < off + limit:
        got = bn.decode(bn.off2va(pos))
        if got is None or got.mnemonic == "int3":
            return None
        out.append(got)
        if got.address >= site:
            return out
        if got.mnemonic == "ret":
            # ret 之后紧接真函数入口（E8 目标／序言）＝函数边界，未到站
            nxt = got.address + got.size
            if nxt in bn.call_targets or reg_is_prologue(bn, nxt):
                return None
        pos += got.size
    return None


def reg_fourcc(v):
    b = struct.pack("<I", v & 0xFFFFFFFF)
    return b.decode("ascii") if all(0x20 <= c < 0x7F for c in b) else None


def reg_imm_text(bn, v):
    """立即数呈现：0x 值＋（四字符 tag）＋（.rdata 串／.data 格值）。"""
    s = "0x%08x" % v
    tg = reg_fourcc(v)
    if tg and not (0x6f900000 <= v < 0x6fc00000):
        s += " '%s'" % tg
    if 0x6f900000 <= v < 0x6fb00000 and bn.where(v)[1] == "file":
        try:
            st = bn.cstr(v)
        except Exception:  # noqa: BLE001
            st = None
        if st and st.isprintable() and len(st) >= 2 and all(ord(c) < 0x7f for c in st):
            s += " %r" % st[:28]
        else:
            w = bn.u32(v)
            s += " [格=0x%08x%s]" % (w, (" '%s'" % reg_fourcc(w)) if reg_fourcc(w) else "")
    return s


def reg_sx(bn, s, regs):
    """操作数 → 符号表达式。"""
    if s in REG_REGS:
        return regs.get(s, REG_BOT)
    mm = re.match(r"^(?:dword ptr |word ptr |byte ptr )?\[([^\]]+)\]$", s)
    if mm:
        inner = mm.group(1)
        base, _, disp = inner.partition(" + ")
        b = regs.get(base.strip(), base.strip()) if base.strip() in REG_REGS else base.strip()
        d = disp.strip()
        if base.strip() == "ebp":
            dnum = int(d, 16) if d else 0
            return "arg(+0x%x)" % dnum if dnum >= 8 else "local(-0x%x)" % (-((dnum - 0x100000000) & 0xffffffff) if dnum else 0)
        return "[%s%s]" % (b, ("+" + d) if d else "")
    if re.match(r"^-?0x[0-9a-f]+$", s):
        return reg_imm_text(bn, int(s, 16) & 0xFFFFFFFF)
    return s


def reg_simulate(bn, ins_list, site):
    regs = {"ecx": "this"}
    stack = []
    for ins in ins_list:
        m, ops = ins.mnemonic, ins.op_str
        parts = [p.strip() for p in ops.split(", ")] if ops else []
        if ins.address == site:
            return regs, stack
        if m == "push":
            stack.append(reg_sx(bn, parts[0], regs))
        elif m == "pop":
            if stack and parts[0] in REG_REGS:
                regs[parts[0]] = stack.pop()
            elif stack:
                stack.pop()
        elif m == "call":
            tgt = bn.direct_target(ins)
            if tgt in (REG5_STATIC, REG7_STATIC):
                del stack[len(stack) - (5 if tgt == REG5_STATIC else 7):]
                regs["eax"] = regs["ecx"] = regs["edx"] = REG_BOT
                continue
            if tgt is not None and bn.off(tgt) is not None and bn.tva <= tgt < bn.tva + bn.tn:
                pops, _tail = reg_ret_pops(bn, tgt)
                args = stack[len(stack) - pops:] if pops else []
                del stack[len(stack) - pops:]
                regs["eax"] = "%s(%s)" % (REG_NAMES.get(tgt, "sub_%08x" % tgt), ",".join(args))
            else:
                mm = re.match(r"^(?:dword ptr )?\[(\w+) \+ (0x[0-9a-f]+)\]$", parts[0]) if parts else None
                if mm:
                    regs["eax"] = "vt+%s(%s)" % (mm.group(2), regs.get(mm.group(1), REG_BOT))
                else:
                    regs["eax"] = "ind(%s)" % (parts[0] if parts else "")
            regs["ecx"] = regs["edx"] = REG_BOT
        elif m in ("mov", "movzx", "movsx", "lea") and len(parts) == 2:
            dst, src = parts
            if dst in REG_REGS:
                regs[dst] = ("&" if m == "lea" else "") + reg_sx(bn, src, regs)
        elif m == "xchg" and len(parts) == 2 and parts[0] in REG_REGS and parts[1] in REG_REGS:
            regs[parts[0]], regs[parts[1]] = regs.get(parts[1], REG_BOT), regs.get(parts[0], REG_BOT)
        elif m == "xor" and len(parts) == 2 and parts[0] == parts[1] and parts[0] in REG_REGS:
            regs[parts[0]] = "0"
        elif parts and parts[0] in REG_REGS and m in ("inc", "dec", "neg", "not"):
            regs[parts[0]] = "%s(%s)" % (m, regs.get(parts[0], REG_BOT))
        elif len(parts) == 2 and parts[0] in REG_REGS and m in (
                "add", "sub", "and", "or", "shl", "shr", "sar", "imul", "cmovnz", "cmove", "cmovb", "cmovbe", "cmova",
                "cmovae", "adc", "sbb", "ror", "rol"):
            regs[parts[0]] = "%s(%s,%s)" % (m, regs.get(parts[0], REG_BOT), reg_sx(bn, parts[1], regs))
        elif m == "ret":
            stack = []
            regs["eax"] = regs["ecx"] = regs["edx"] = REG_BOT
    return regs, stack


def reg_is_prologue(bn, va):
    o = bn.off(va)
    return o is not None and bn.data[o:o + 3] == b"\x55\x8b\xec"


def reg_entry_candidates(bn, site):
    """候选解码起点：优先真函数入口（E8 调用目标／55 8B EC 序言），其后才退到「ret 后锚点」。"""
    off = bn.off(site)
    cands = set()
    lo = max(0, off - 0x2000)
    i = bn.data.rfind(b"\x55\x8b\xec", lo, off + 1)
    while i >= lo:
        cands.add(bn.off2va(i))
        i = bn.data.rfind(b"\x55\x8b\xec", lo, i)
    for c in bn.call_targets:
        if site - 0x2000 <= c <= site and bn.off(c) is not None:
            cands.add(c)
    for c in bn.anchors:
        if site - 0x2000 <= c <= site:
            cands.add(c)
    return sorted((c for c in cands if c <= site), reverse=True)


def reg_block_facts(bn, ins_list, site):
    """站所在「栈段」内：压栈次数、弹栈实参的直达调用次数、ecx/edx 是否段内定值。"""
    k = max(i for i, ins in enumerate(ins_list) if ins.address <= site)
    j = k - 1
    while j >= 0:
        m = ins_list[j].mnemonic
        if m == "ret" or m[:1] == "j" or m == "leave" or (m == "mov" and ins_list[j].op_str.replace(" ", "") == "esp,ebp") \
                or (m == "add" and ins_list[j].op_str.startswith("esp, ")):
            break
        tgt = bn.direct_target(ins_list[j])
        if m == "call" and tgt is not None and bn.off(tgt) is not None and bn.tva <= tgt < bn.tva + bn.tn \
                and reg_ret_pops(bn, tgt)[0]:
            break
        j -= 1
    pushes, pops_calls, ecx_def, edx_def = 0, 0, False, False
    start = j + 1
    saved = 0                       # 入口处连续的保存寄存器压栈（无帧指针函数的 push esi/edi 等），不计入实参压栈
    while saved < len(ins_list) and ins_list[saved].mnemonic == "push":
        saved += 1
    if start < saved:
        pushes -= saved - start
    for ins in ins_list[start:k]:
        m, ops = ins.mnemonic, ins.op_str
        parts = [p.strip() for p in ops.split(", ")] if ops else []
        if m == "push":
            pushes += 1
        elif m == "call":
            tgt = bn.direct_target(ins)
            if tgt is not None and bn.off(tgt) is not None and bn.tva <= tgt < bn.tva + bn.tn and reg_ret_pops(bn, tgt)[0]:
                pops_calls += 1
        elif len(parts) == 2 and parts[0] in REG_REGS and m in ("mov", "movzx", "movsx", "lea", "pop", "xor"):
            if parts[0] == "ecx":
                ecx_def = True
            if parts[0] == "edx":
                edx_def = True
    return pushes, pops_calls, ecx_def, edx_def


def reg_decode_site(bn, site, kind):
    """解码起点三档：①55 8B EC 序言（近者优先）②E8 调用目标③ret/INT3 后锚点；取首个「线性解码到站且栈槽够用」者。"""
    cands = reg_entry_candidates(bn, site)
    need = 5 if kind == REG5_STATIC else 7
    for strict in (1, 2, 3):
        for c in cands:
            if strict == 1 and not reg_is_prologue(bn, c):
                continue
            if strict == 2 and c not in bn.call_targets:
                continue
            ins_list = reg_linear(bn, c, site)
            if ins_list is None:
                continue
            regs, stack = reg_simulate(bn, ins_list, site)
            if len(stack) >= need:
                how = ("E8目标" if c in bn.call_targets else "") + ("序言" if reg_is_prologue(bn, c) else "")
                if not how:
                    how = "ret/INT3后锚点"
                pu, pc, cd, dd = reg_block_facts(bn, ins_list, site)
                return dict(site=site, kind=kind, entry=c, how=how, a0=regs.get("ecx", REG_BOT), a1=regs.get("edx", REG_BOT),
                            slots=list(reversed(stack[-need:])), extra=len(stack) - need,
                            inblock=bool(pu == need and pc == 0 and cd and dd), blk=(pu, pc, cd, dd))
    return dict(site=site, kind=kind, entry=None, how="?", a0=None, a1=None, slots=None, extra=0, inblock=False, blk=None)


def reg_scan_sites(bn):
    """字节级 E8 rel32 扫描：直达 Reg5_Static／Reg7_Static 的调用站 [(站 VA, 目标)]。"""
    t = bn.sec(".text")
    tb = bn.data[t[3]:t[3] + t[4]]
    sites = []
    for m in re.finditer(b"\xe8", tb):
        i = m.start()
        if i + 5 > len(tb):
            continue
        tg = (t[1] + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]) & 0xFFFFFFFF
        if tg in (REG5_STATIC, REG7_STATIC):
            sites.append((t[1] + i, tg))
    return sites


def reg_rows(bn):
    REG_POPS.clear()
    return [reg_decode_site(bn, s, tg) for s, tg in reg_scan_sites(bn)]


def reg_row_text(bn, r):
    sl = r["slots"] or []
    return "0x%08x %s fn=0x%08x(%s) blk=%s | a0=%s a1=%s | %s" % (
        r["site"], "REG5" if r["kind"] == REG5_STATIC else "REG7", r["entry"] or 0, r["how"], r["blk"],
        r["a0"], r["a1"], " ".join("s%d=%s" % (i + 1, v) for i, v in enumerate(sl)))


def reg_int(sym):
    """符号式恰为 8 位十六进制立即数 → 整数，否则 None。"""
    return int(sym, 16) if isinstance(sym, str) and re.match(r"^0x[0-9a-f]{8}$", sym) else None


def reg_callers(bn, targets):
    """.text 字节级 E8 rel32 → 目标∈targets 的调用站表 {目标: [站…]}。"""
    t = bn.sec(".text")
    tb = bn.data[t[3]:t[3] + t[4]]
    out = {tg: [] for tg in targets}
    for m in re.finditer(b"\xe8", tb):
        i = m.start()
        if i + 5 > len(tb):
            continue
        tg = (t[1] + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]) & 0xFFFFFFFF
        if tg in out:
            out[tg].append(t[1] + i)
    return out


def pe_exports(data):
    """PE 导出表 → {序号: VA}（仅地址表）。"""
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    opt = e + 24
    magic = struct.unpack_from("<H", data, opt)[0]
    base = struct.unpack_from("<I", data, opt + 28)[0]
    exp_rva = struct.unpack_from("<I", data, opt + (96 if magic == 0x10B else 112))[0]
    secs = []
    for i in range(nsec):
        s = data[opt + optsz + 40 * i: opt + optsz + 40 * (i + 1)]
        secs.append((struct.unpack_from("<I", s, 12)[0], struct.unpack_from("<I", s, 8)[0],
                     struct.unpack_from("<I", s, 20)[0], struct.unpack_from("<I", s, 16)[0]))

    def off(rva):
        for va, vsz, raw, rsz in secs:
            if va <= rva < va + max(vsz, rsz):
                return rva - va + raw
        return None

    eo = off(exp_rva)
    nfun = struct.unpack_from("<I", data, eo + 20)[0]
    ord_base = struct.unpack_from("<I", data, eo + 16)[0]
    afun = struct.unpack_from("<I", data, eo + 28)[0]
    return {i + ord_base: base + rva for i, rva in enumerate(struct.unpack_from("<%dI" % nfun, data, off(afun)))}


def dis_range(bn, start, end):
    """[start, end) 线性反汇编到行表；解码须恰落在 end。"""
    out = []
    pos = bn.off(start)
    while pos < bn.off(end):
        ins = bn.decode(bn.off2va(pos))
        assert ins is not None, "解码失败 0x%08x" % bn.off2va(pos)
        out.append("0x%08x: %-6s %s" % (ins.address, ins.mnemonic, ins.op_str))
        pos += ins.size
    assert pos == bn.off(end), "区间尾未对齐 0x%08x" % bn.off2va(pos)
    return out


# 机械期望（写方链静态面）：gen_extra.py 读盘面字节产出。
REG_SITES_SHA256 = '142b30bb368664a4cd3a21fc9dd9370d73e0675ce4573fc955e988524ae27599'
REG_SITES_COUNT = (50, 38, 12)
# 写方链函数的字节级 E8 调用站（Game.dll .text）：函数入口 → 调用站元组
CHAIN_CALLERS = {
    0x6f3aca90: (0x6f34df89, 0x6f3552f8),  # CCommandBar_RegisterOrder
    0x6f3552c0: (0x6f3552b0, 0x6f359aef),  # Game_RegisterIfAbsent
    0x6f355290: (0x6f359aa9,),  # Game_Register5
    0x6f359a80: (0x6f3d863c, 0x6f3d938c, 0x6f3f1495, 0x6f40ca24, 0x6f40ca39, 0x6f40cb3a, 0x6f40cc0b, 0x6f40cc6e, 0x6f40ccb8, 0x6f40cedd, 0x6f40cfae, 0x6f40d017, 0x6f40d02c, 0x6f40d041, 0x6f40d0b6, 0x6f40d0cb, 0x6f40d188, 0x6f40d1ed, 0x6f40d22e, 0x6f40d2fc, 0x6f40d36f, 0x6f47df2b, 0x6f47df64, 0x6f47df9a, 0x6f47dfd3, 0x6f502f90, 0x6f50c769, 0x6f50c7d8, 0x6f50c80e, 0x6f5474d0, 0x6f547509, 0x6f5e0f3b, 0x6f628bfa, 0x6f628c29, 0x6f628cb0, 0x6f628cd7, 0x6f66d8f3, 0x6f673fb8),  # Reg5_Static
    0x6f359ac0: (0x6f40cae2, 0x6f40cb9d, 0x6f40ce85, 0x6f40cf40, 0x6f4ca22a, 0x6f502e1f, 0x6f502ea7, 0x6f502f3f, 0x6f5475af, 0x6f5475cf, 0x6f5475ef, 0x6f54760f),  # Reg7_Static
    0x6f34df50: (0x6f3588bd,),  # Game_ReRegister
    0x6f398950: (0x6f34ce7f, 0x6f34ce8c, 0x6f34dbc2, 0x6f34dc2f, 0x6f34dc66, 0x6f34dce6, 0x6f34dd50, 0x6f34ddc5, 0x6f34de32, 0x6f34dea1, 0x6f34df06, 0x6f34df62, 0x6f34ed9c, 0x6f3552d2, 0x6f355b93, 0x6f355bf3, 0x6f355c79, 0x6f3579db, 0x6f375ef3, 0x6f37605a, 0x6f3779b3, 0x6f377a87, 0x6f3986a9, 0x6f399309, 0x6f3a10ba, 0x6f3a4b67, 0x6f3a63ab, 0x6f3a6bb4, 0x6f3afa99, 0x6f3afaf9),  # CCommandBar_FindButton
    0x6f399290: (0x6f1e94d6, 0x6f1e973b, 0x6f21cf51, 0x6f21d157, 0x6f21d280),  # GetOrderFlags
    0x6f17a760: (0x6f38d707, 0x6f398975, 0x6f3acaba),  # TSHash_Hash8
    0x6f399d30: (0x6f39e629,),  # TSHashTable_GrowRehash
    0x6f39e5b0: (0x6f39c4ae,),  # TSHashTable_GrowCheck
    0x6f3b04f0: (0x6f399df1, 0x6f39b908),  # TSBucketArray_Resize
    0x6f3a8e80: (0x6f3ad889, 0x6f3b052d),  # TSBucketArray_Realloc
}
CHAIN_HASH4_CALLER_COUNT = 239  # TSHash_Hash4@0x6f17a710 的 E8 调用站总数（通用哈希，仅记数）
PROFILE_TABLE = 0x6f9884b0
PROFILE_FILES = (  # Profile 管理器文件表（46 项串指针；[41]=CommandStrings [44]=CommandFunc [45]=ItemFunc）
    'Units\\CampaignUnitStrings.txt',
    'Units\\HumanUnitStrings.txt',
    'Units\\NeutralUnitStrings.txt',
    'Units\\NightElfUnitStrings.txt',
    'Units\\OrcUnitStrings.txt',
    'Units\\UndeadUnitStrings.txt',
    'Units\\UnitGlobalStrings.txt',
    'Units\\CampaignUnitFunc.txt',
    'Units\\HumanUnitFunc.txt',
    'Units\\NeutralUnitFunc.txt',
    'Units\\NightElfUnitFunc.txt',
    'Units\\OrcUnitFunc.txt',
    'Units\\UndeadUnitFunc.txt',
    'Units\\CampaignAbilityStrings.txt',
    'Units\\CommonAbilityStrings.txt',
    'Units\\HumanAbilityStrings.txt',
    'Units\\NeutralAbilityStrings.txt',
    'Units\\NightElfAbilityStrings.txt',
    'Units\\OrcAbilityStrings.txt',
    'Units\\UndeadAbilityStrings.txt',
    'Units\\ItemAbilityStrings.txt',
    'Units\\CampaignAbilityFunc.txt',
    'Units\\CommonAbilityFunc.txt',
    'Units\\HumanAbilityFunc.txt',
    'Units\\NeutralAbilityFunc.txt',
    'Units\\NightElfAbilityFunc.txt',
    'Units\\OrcAbilityFunc.txt',
    'Units\\UndeadAbilityFunc.txt',
    'Units\\ItemAbilityFunc.txt',
    'Units\\CampaignUpgradeStrings.txt',
    'Units\\HumanUpgradeStrings.txt',
    'Units\\NightElfUpgradeStrings.txt',
    'Units\\OrcUpgradeStrings.txt',
    'Units\\UndeadUpgradeStrings.txt',
    'Units\\NeutralUpgradeStrings.txt',
    'Units\\CampaignUpgradeFunc.txt',
    'Units\\HumanUpgradeFunc.txt',
    'Units\\NightElfUpgradeFunc.txt',
    'Units\\OrcUpgradeFunc.txt',
    'Units\\UndeadUpgradeFunc.txt',
    'Units\\NeutralUpgradeFunc.txt',
    'Units\\CommandStrings.txt',
    'Units\\ItemStrings.txt',
    'Units\\Telemetry.txt',
    'Units\\CommandFunc.txt',
    'Units\\ItemFunc.txt',
)
COMMANDFUNC_PATH = 'Units\\CommandFunc.txt'
COMMANDFUNC_SHA256 = '66c24a00a54ae75786e8df97cbe315aad6fd14b637b693fe6001495098835a82'  # 生效档=war3.mpq（覆盖序首个含此路径者），1161 字节
COMMANDFUNC_SECTIONS = (18, 3)  # (生效节数, 注释掉的节数)
STORM_SHA256 = 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'
STORM_EXPORTS = {401: 0x1502b830, 403: 0x1502be40, 405: 0x1502c8b0}  # 序号 → VA
STORM_BODIES = (  # (名, 入口, 体末+1, 体 sha256)
    ('SMemReAlloc #405', 0x1502c8b0, 0x1502c97e, '7bc5bdb3a789405f7af6eac621320eff9e58c4e81c6c0518b8d93348a537db5a'),
    ('ReAlloc 决策核', 0x1502b560, 0x1502b67f, 'b808b88562b20cf518af050179ad450a4958d055ced32c193fd338335dd1ce66'),
    ('就地扩展判定', 0x1502ae30, 0x1502afd5, '7bdde4cf2f535b435588c06ffc34dc96e2558cec463760830ca4313074431e96'),
)

def main():
    write_mode = "--write" in sys.argv
    dll = os.path.join(ROOT, GAME_DLL_REL)
    lines = []
    checks = []

    def out(s=""):
        lines.append(s)
        print(s)

    def chk(name, ok, det=""):
        checks.append((name, bool(ok), det))

    bn = Bin(dll)
    names = {va: nm for va, nm, _s, _t, _h in FUNCS}
    out("# B10-EV 四档清剿摘要：E-0310 U-S3（订单 20 变体）／E-0309 U-I3·U-I8·U-I9（商店·物品池）／E-0308 U-H1（英雄称谓）／E-0247 K-1（＝E-0314 K-1）")
    out("# 静态＝零桥 capstone 盘面字节直读；真字节＝uc_emu32 执行台跑 Game.dll 真实 x86-32 机器码")
    out("")
    out("## 1. Game.dll 身份")
    out("  sha256: %s（期望 %s）" % (bn.sha256, EXPECTED_GAME_SHA256))
    chk("game_sha256", bn.sha256 == EXPECTED_GAME_SHA256)
    t = bn.sec(".text")
    out("  ImageBase=0x%08x TimeDateStamp=0x%08x SizeOfImage=0x%x" % (bn.base, bn.timestamp, bn.size_of_image))
    out("  节: " + " ".join("%s[va 0x%08x size 0x%x raw 0x%x]" % s[:4] for s in bn.secs))
    chk("pe_identity", (bn.base, bn.timestamp, bn.size_of_image, t[1], t[2], t[3]) == PE_IDENTITY,
        "got=%r" % ((bn.base, bn.timestamp, bn.size_of_image, t[1], t[2], t[3]),))

    # ---------------- 2. 函数指纹 ----------------
    out("")
    out("## 2. 契约函数指纹（%d 个；期望＝机械产自盘面字节；转移闭包＝体内直达转移目标全落本体内）" % len(FUNCS))
    spans = []
    for va, nm, size, tail, sha in FUNCS:
        body, end = bn.body(va)
        ins_list, _ = bn.insns(va)
        bad = [hex(i.address) for i in ins_list[:-1]
               if i.mnemonic[:1] == "j" and not (va <= bn.direct_target(i) < end)]
        last = ins_list[-1] if ins_list else None
        got = (len(body), body[-3:].hex(), hashlib.sha256(body).hexdigest())
        chk("fn_%08x_fingerprint" % va, got == (size, tail, sha) and bn.off(va) + len(body) == bn.off(end),
            "got=%r" % (got,))
        chk("fn_%08x_jump_closure" % va, not bad and last is not None, "越界转移 %r" % (bad,))
        if last is None:
            tl_s = "?"
        elif last.mnemonic == "jmp":
            tl = bn.direct_target(last)
            tl_s = "jmp 0x%08x" % tl if tl is not None else "jmp 间接"
            if tl in names:
                tl_s += " " + names[tl]
        else:
            tl_s = "%s %s" % (last.mnemonic, last.op_str)
        out("  0x%08x %-34s size=%-5d tail=%-8s %-30s sha256=%s" % (va, nm, size, tail, tl_s.strip(), sha))
        spans.append((va, end, nm))
    out("  合计代码字节: %d" % sum(e - s for s, e, _ in spans))

    # ---------------- 3. 数据格 ----------------
    out("")
    out("## 3. 契约函数引用的绝对数据格（%d 个；文件初值）" % len(DATA))
    data_set = dict(DATA)
    for va, exp in DATA:
        sec, kind = bn.where(va)
        w = bn.u32(va) if kind == "file" else None
        chk("data_%08x" % va, w == exp, "got=%r exp=%r" % (w, exp))
        if w is None:
            out("  0x%08x %-6s 零初值（加载清零，运行期写入）" % (va, sec))
        else:
            tg = tag_of(w)
            if bn.off(w) is not None and bn.where(w)[0]:
                desc = "→%s 0x%08x" % (bn.where(w)[0], w)
            elif bn.tva <= w < bn.tva + bn.tn:
                desc = "→.text"
            elif tg:
                desc = "tag %r" % tg
            elif w & 0x7F800000:
                desc = "float %r" % struct.unpack("<f", struct.pack("<I", w))[0]
            else:
                desc = "int %d" % (w if w < 0x80000000 else w - 0x100000000)
            out("  0x%08x %-6s 0x%08x  %s" % (va, sec, w, desc))

    # ---------------- 4. 反汇编 ----------------
    out("")
    out("## 4. 契约函数反汇编（capstone；; → 契约名／导入名，= 数据格值，tag 四字符立即数）")
    tok = re.compile(r"0x[0-9a-f]{7,8}(\]?)")
    for va, end, nm in spans:
        ins_list, _ = bn.insns(va)
        out("")
        out("### 0x%08x %s [0x%08x,0x%08x) %dB" % (va, nm, va, end, end - va))
        for ins in ins_list:
            notes = []
            if ins.mnemonic in ("call", "jmp"):
                tgt, via = bn.call_name(ins)
                tv = int(tgt, 16) if tgt.startswith("0x") and not via else None
                notes.append("→" + (tgt if via or tv not in names else "%s %s" % (tgt, names[tv])))
            for m in tok.finditer(ins.op_str):
                v = int(m.group(0)[: -1] if m.group(1) else m.group(0), 16)
                if v in data_set:
                    notes.append("%s=%s" % (m.group(0)[: -1] if m.group(1) else m.group(0), (
                        "0x%08x" % data_set[v]) if data_set[v] is not None else "零初值"))
                elif not m.group(1) and bn.where(v)[0] is None and tag_of(v):
                    notes.append("tag %r" % tag_of(v))
            out("0x%08x: %-6s %s%s" % (ins.address, ins.mnemonic, ins.op_str, ("   ; " + "  ".join(notes)) if notes else ""))

    # ---------------- 4b. 注册站实参机械解码 ----------------
    out("")
    out("## 4b. CCommandBar 写方链：注册站实参机械解码（Reg5_Static 0x6f359a80／Reg7_Static 0x6f359ac0 的 E8 调用站）")
    out("  外壳（两件均先取 CGameUI 单例，经 Game_RegisterIfAbsent@0x6f3552c0：先 FindButton(bar;{a0,orderId})，已有按钮记录则返现有记录、不调 RegisterOrder）：")
    out("        Reg5_Static(a0=ecx, orderId=edx; [s1..s5]) → Game_Register5 → RegisterOrder(bar; [a0,orderId,F=s4,0xd0142,0,s1,s2,s3,s5])；")
    out("        Reg7_Static(a0, orderId; [s1..s7]) → RegisterOrder(bar; [a0,orderId,s1..s7])（s1=旗标；不经 Game_Register5）。")
    out("  blk=(段内压栈数, 弹栈调用数, ecx段内定值, edx段内定值)；vt+0xNNN(reg)＝经对象虚表槽取值（各能力类不同的运行期值）。")
    rows = reg_rows(bn)
    n5 = sum(1 for r in rows if r["kind"] == REG5_STATIC)
    got_cnt = (len(rows), n5, len(rows) - n5)
    chk("reg_sites_count", got_cnt == REG_SITES_COUNT, "got=%r exp=%r" % (got_cnt, REG_SITES_COUNT))
    texts = [reg_row_text(bn, r) for r in rows]
    sha_rows = hashlib.sha256(("\n".join(texts) + "\n").encode("utf-8")).hexdigest()
    chk("reg_sites_table_sha256", sha_rows == REG_SITES_SHA256, "got=%s exp=%s" % (sha_rows, REG_SITES_SHA256))
    for r, tx in zip(rows, texts):
        chk("reg_site_%08x_decoded" % r["site"], r["entry"] is not None and r["slots"] is not None and r["inblock"], tx)
        out("  " + tx)
    out("  表 sha256: %s（REG5 %d／REG7 %d；全部 50 站「栈段自足」成立）" % (sha_rows, n5, len(rows) - n5))

    # ---------------- 4c. 写方链函数的 E8 调用站 ----------------
    out("")
    out("## 4c. 写方链函数的字节级 E8 调用站（.text 内 E8 rel32 目标＝函数入口；期望＝机械产自盘面字节）")
    callers = reg_callers(bn, list(CHAIN_CALLERS) + [0x6f17a710])
    for fn in sorted(CHAIN_CALLERS):
        exp = CHAIN_CALLERS[fn]
        got = tuple(callers[fn])
        chk("chain_callers_%08x" % fn, got == exp, "got=%r exp=%r" % (got, exp))
        out("  0x%08x %-28s <- %s" % (fn, names.get(fn, ""), " ".join("0x%08x" % a for a in exp)))
    chk("chain_hash4_caller_count", len(callers[0x6f17a710]) == CHAIN_HASH4_CALLER_COUNT,
        "got=%d exp=%d" % (len(callers[0x6f17a710]), CHAIN_HASH4_CALLER_COUNT))
    out("  0x%08x %-28s <- %d 处（通用哈希，仅记数）" % (0x6f17a710, names.get(0x6f17a710, ""), CHAIN_HASH4_CALLER_COUNT))

    # ---------------- 4d. Profile 管理器文件表 ----------------
    out("")
    out("## 4d. Profile 管理器文件表 @0x%08x（%d 项串指针；[41]=CommandStrings [44]=CommandFunc [45]=ItemFunc）" % (
        PROFILE_TABLE, len(PROFILE_FILES)))
    got_files = tuple(bn.cstr(bn.u32(PROFILE_TABLE + 4 * i)) for i in range(len(PROFILE_FILES)))
    chk("profile_files_table", got_files == PROFILE_FILES, "got=%r" % (got_files,))
    for i, nm in enumerate(got_files):
        out("  [%2d] %s" % (i, nm))

    # ---------------- 4e. Units\CommandFunc.txt 生效档 ----------------
    out("")
    out("## 4e. Units\\CommandFunc.txt 生效档（MPQ 覆盖序 War3Patch→War3xLocal→War3x→war3，取首个含该路径者）")
    from probe_e0130_mpq_effective import CHAIN, Arch  # noqa: E402 — E-0130 覆盖序读档器
    from probe_e0308_hero_static import read_mpq_file  # noqa: E402
    eff = None
    for aname, key in CHAIN:
        arch = Arch(aname, key, os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", aname))
        try:
            data = read_mpq_file(arch, COMMANDFUNC_PATH)
        except (AssertionError, RuntimeError):
            data = None
        arch.close()
        if eff is None and data is not None:
            eff = (aname, data)
        out("  %-16s %s" % (aname, "缺" if data is None else "%d B sha256 %s" % (len(data), hashlib.sha256(data).hexdigest())))
    chk("commandfunc_effective_found", eff is not None)
    if eff is not None:
        sha_cf = hashlib.sha256(eff[1]).hexdigest()
        chk("commandfunc_sha256", sha_cf == COMMANDFUNC_SHA256, "got=%s exp=%s" % (sha_cf, COMMANDFUNC_SHA256))
        lines_cf = eff[1].decode("latin-1").splitlines()
        live = [ln.strip() for ln in lines_cf if ln.strip().startswith("[") and ln.strip().endswith("]") and not ln.strip().startswith("//")]
        comm = [ln for ln in lines_cf if ln.strip().startswith("//[")]
        chk("commandfunc_sections", (len(live), len(comm)) == COMMANDFUNC_SECTIONS,
            "got=%r exp=%r" % ((len(live), len(comm)), COMMANDFUNC_SECTIONS))
        sec = None
        table = []
        for ln in lines_cf:
            s = ln.strip()
            if s.startswith("//"):
                continue
            if s.startswith("[") and s.endswith("]"):
                sec = s[1:-1]
                table.append([sec, {}])
            elif "=" in s and sec is not None:
                k, _eq, v = s.partition("=")
                table[-1][1][k.lower()] = v
        out("  生效档=%s  %d B  sha256 %s" % (eff[0], len(eff[1]), sha_cf))
        for nm, kv in table:
            out("  [%s] Art=%s Buttonpos=%s%s" % (nm, kv.get("art", ""), kv.get("buttonpos", ""),
                                                ("  " + " ".join("%s=%s" % (k, v) for k, v in kv.items() if k not in ("art", "buttonpos"))) if len(kv) > 2 else ""))

    # ---------------- 4f. Storm.dll 内存导出（真字节节 Storm 替身的口径来源） ----------------
    out("")
    out("## 4f. Storm.dll 内存导出 SMemAlloc #401／SMemFree #403／SMemReAlloc #405（真字节节 Storm 替身的口径来源）")
    out("  口径（下列三体直读）：SMemAlloc(size,name,line,flags) ret 0x10；SMemFree ret 0x10（成功返 1）；")
    out("        SMemReAlloc(ptr,size,name,line,flags) ret 0x14：收缩＝就地；增大＝仅当后随空闲块够用时就地扩展；")
    out("        flags 位 0x10＝不能就地则返 NULL（调用方自管搬移），否则新块＋拷贝＋释放旧块。")
    storm_path = os.path.join(os.path.dirname(dll), "Storm.dll")
    sdata = open(storm_path, "rb").read()
    sha_storm = hashlib.sha256(sdata).hexdigest()
    chk("storm_sha256", sha_storm == STORM_SHA256, "got=%s exp=%s" % (sha_storm, STORM_SHA256))
    sb = Bin(storm_path)
    exps = pe_exports(sdata)
    out("  Storm.dll sha256 %s" % sha_storm)
    for o in sorted(STORM_EXPORTS):
        chk("storm_export_%d" % o, exps.get(o) == STORM_EXPORTS[o], "got=%r exp=%r" % (exps.get(o), STORM_EXPORTS[o]))
        out("  #%d = 0x%08x" % (o, STORM_EXPORTS[o]))
    for name, a, b, sha_b in STORM_BODIES:
        body = sb.data[sb.off(a):sb.off(b)]
        got = hashlib.sha256(body).hexdigest()
        chk("storm_body_%08x" % a, got == sha_b, "got=%s exp=%s" % (got, sha_b))
        out("  %s [0x%08x,0x%08x) %dB sha256=%s" % (name, a, b, b - a, sha_b))
        for ln in dis_range(sb, a, b):
            out("    " + ln)

    # ---------------- 5. 真字节向量 ----------------
    out("")
    import probe_e0310_e0309_e0308_e0247_closure_emu as EMU  # noqa: E402 — 延迟导入：先出静态面
    buf = io.StringIO()
    real_stdout = sys.stdout
    sys.stdout = buf
    try:
        rep = EMU.run_all()
    finally:
        sys.stdout = real_stdout
    for ln in buf.getvalue().split("\n"):
        out(ln)
    chk("emu_sections_6", len(EMU.SECTIONS) == 6, "sections=%d" % len(EMU.SECTIONS))
    exc = [f for f in rep.failed if ": EXCEPTION" in f]
    chk("emu_no_exception", not exc, exc[:3].__repr__())

    # ---------------- 6. 静态解码表 ↔ 真字节截获交叉核验 ----------------
    out("")
    out("## 6. 注册站：静态解码 ↔ 真字节截获交叉核验")
    out("  真字节侧（sec_q1 R3）在 Reg5_Static／Reg7_Static 入口截站调用的 ecx/edx/栈槽；静态解码给出符号式。")
    out("  凡静态 orderId（a1）与旗标槽解得为立即数的站，须与真字节截获值逐一相等；覆盖面＝真字节跑到的站。")
    cap = getattr(EMU, "SITE_CAPTURE", {})
    by_site = {r["site"]: r for r in rows}
    uncaptured = sorted(set(by_site) - set(cap))
    chk("reg_sites_emu_coverage", sorted(cap) == sorted(set(by_site) - set(REG_SITES_STATIC_ONLY))
        and set(cap) <= set(by_site) and uncaptured == sorted(REG_SITES_STATIC_ONLY),
        "真字节截获 %d 站；未截获 %r" % (len(cap), [hex(s) for s in uncaptured]))
    out("  循环站（同站多轮注册）的静态式取进入循环前的首轮值，故按「静态值 ∈ 真字节截获集」比对。")
    n_calls = n_sites = n_a1 = n_fl = 0
    bad = []
    for site, r in sorted(by_site.items()):
        fidx = 3 if r["kind"] == REG5_STATIC else 0
        a1 = reg_int(r["a1"])
        fl = reg_int(r["slots"][fidx]) if r["slots"] else None
        caps = cap.get(site, [])
        n_calls += len(caps)
        if not caps:
            continue                                     # 仅静态站：无真字节截获，不比对
        n_sites += 1
        for va, a0, edx_, sl in caps:
            if va != r["kind"]:
                bad.append("0x%08x 外壳目标不符" % site)
        if a1 is not None:
            n_a1 += 1
            if a1 not in sorted(set(c[2] for c in caps)):
                bad.append("0x%08x orderId 静态 0x%08x 不在真字节截获集 %s 中" % (site, a1, [hex(c[2]) for c in caps]))
        if fl is not None:
            n_fl += 1
            if fl not in sorted(set(c[3][fidx] for c in caps)):
                bad.append("0x%08x 旗标 静态 0x%08x 不在真字节截获集 %s 中" % (site, fl, [hex(c[3][fidx]) for c in caps]))
    chk("reg_sites_static_vs_emu", not bad and n_sites > 0 and n_a1 >= 20,
        "%d 站／%d 次调用：%d 站 orderId、%d 站旗标为立即数比对；不符 %r" % (n_sites, n_calls, n_a1, n_fl, bad[:5]))
    out("  真字节截获 %d 站共 %d 次调用；orderId 立即数比对 %d 站、旗标立即数比对 %d 站；不符 %d" % (n_sites, n_calls, n_a1, n_fl, len(bad)))
    for b_ in bad:
        out("  " + b_)
    out("  仅静态的 %d 站（所在函数本件未执行：商店上架 0x6f3d85a0/0x6f3d92f0、单位类型初始化 0x6f66c930/0x6f673c30）：%s" % (
        len(REG_SITES_STATIC_ONLY), " ".join("0x%08x" % s for s in REG_SITES_STATIC_ONLY)))

    # ---------------- 汇总 ----------------
    static_failed = [c for c in checks if not c[1]]
    emu_failed = len(rep.failed)
    passed = sum(1 for c in checks if c[1]) + rep.n - len([f for f in rep.failed if ": EXCEPTION" not in f])
    total = len(checks) + rep.n + len(exc)
    out("")
    out("## 自检结果: %d/%d PASS（静态指纹 %d 项＋真字节 %d 项；失败 %d）" % (
        passed, total, len(checks), rep.n + len(exc), len(static_failed) + emu_failed))
    for nm, ok, det in checks:
        if not ok:
            out("  FAIL %s: %s" % (nm, det))
    text = "\n".join(lines) + "\n"
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()
    print("")
    print("probe_e0310_e0309_e0308_e0247_closure: %d/%d PASS, sha256=%s" % (passed, total, sha))
    if static_failed or rep.failed:
        sys.exit(1)
    if write_mode:
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s" % SUMMARY_OUT)


if __name__ == "__main__":
    main()
