# -*- coding: utf-8 -*-
"""RENDER-SKIRT27-EV 探针（render worldrender 线·R184 沿留②＋⑤）：FUN_6f6eebd0 own-body 全形
（操作码→Region_* 装饰名懒解析缓存体·名表 14 项全读·WorldEditArt 键基）＋FUN_6f6ea460/FUN_6f70ee20
own-body（[+8] 数组释放体·EH 尾跳靶双片三重链接）＋vtA slot3/slot5 零返回桩＋Group slot3「全子项
slot3 为零」谓词＋粘连邻体 CRegion operator== functor（零引用孤儿）＋Group slot5 求和聚合体。

用法：
  python -I evidence/parsers/probe_render_skirt27_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt27_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt27_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝七面 own-body 全库零在档〔增补四十六/四十八/五十 槽 token·extent 站级〕＝空洞＝本刀
补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期
探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt27-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def cstr(va, n=64):
    return rb(va, n).split(b"\x00")[0]


def seq_end(seq):
    x = next(md.disasm(rb(seq[-1][0], 8), seq[-1][0]))
    return x.address + x.size


def seq_ok(seq):
    out = []
    st = seq[0][0]
    en = seq_end(seq)
    for x in md.disasm(rb(st, en - st), st):
        if x.address + x.size > en:
            break
        out.append((x.address, (x.mnemonic, x.op_str)))
    return out == seq


def bc(seq):
    return f"{seq_end(seq) - seq[0][0]}B/{len(seq)} 条"


def at(seq, addr):
    return dict(seq).get(addr)


def hl(lst):
    return str([hex(x) for x in lst])


sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw = data[soff:soff + ssize]


def rel_sites(target, op):
    return [sva + i for i in range(len(raw) - 5) if raw[i] == op
            and sva + i + 5 + struct.unpack_from("<i", raw, i + 1)[0] == target]


def chans(t):
    e8 = rel_sites(t, 0xE8)
    e9 = rel_sites(t, 0xE9)
    push = [sva + i for i in range(len(raw) - 5) if raw[i] == 0x68
            and struct.unpack_from("<I", raw, i + 1)[0] == t]
    lit, rva = [], []
    tb, rbv = struct.pack("<I", t), struct.pack("<I", t - base)
    for s in secs:
        if s[0] == ".reloc":
            continue  # 重定位表＝结构化 RVA 列表非引用（增补五十方法坑④）
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            lit.append((s[0], s[1] + j))
            i = j + 1
        i = 0
        while True:
            j = buf.find(rbv, i)
            if j < 0:
                break
            rva.append((s[0], s[1] + j))
            i = j + 1
    return {"e8": e8, "e9": e9, "push": push, "lit": lit, "rva": rva}


# ---- machine-generated SEQ tables (do not hand-edit) ----
SEQ_BD0 = [
    (0x6F6EEBD0, ('push', 'ebp')),
    (0x6F6EEBD1, ('mov', 'ebp, esp')),
    (0x6F6EEBD3, ('sub', 'esp, 0x10c')),
    (0x6F6EEBD9, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F6EEBDE, ('xor', 'eax, ebp')),
    (0x6F6EEBE0, ('mov', 'dword ptr [ebp - 4], eax')),
    (0x6F6EEBE3, ('push', 'esi')),
    (0x6F6EEBE4, ('mov', 'esi, ecx')),
    (0x6F6EEBE6, ('cmp', 'dword ptr [esi*4 + 0x6fbed40c], 0')),
    (0x6F6EEBEE, ('jne', '0x6f6eec3d')),
    (0x6F6EEBF0, ('mov', 'edx, dword ptr [esi*4 + 0x6fa53800]')),
    (0x6F6EEBF7, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F6EEBFD, ('push', '0')),
    (0x6F6EEBFF, ('push', '0x104')),
    (0x6F6EEC04, ('push', 'eax')),
    (0x6F6EEC05, ('mov', 'ecx, 0x6fa56d64')),
    (0x6F6EEC0A, ('call', '0x6f7020d0')),
    (0x6F6EEC0F, ('mov', 'eax, dword ptr [ebp - 0x10c]')),
    (0x6F6EEC15, ('lea', 'edx, [ebp - 0x10c]')),
    (0x6F6EEC1B, ('and', 'eax, 0xffffffcd')),
    (0x6F6EEC1E, ('lea', 'ecx, [ebp - 0x108]')),
    (0x6F6EEC24, ('push', '1')),
    (0x6F6EEC26, ('or', 'eax, 0xd')),
    (0x6F6EEC29, ('push', '0')),
    (0x6F6EEC2B, ('mov', 'dword ptr [ebp - 0x10c], eax')),
    (0x6F6EEC31, ('call', '0x6f6fe6d0')),
    (0x6F6EEC36, ('mov', 'dword ptr [esi*4 + 0x6fbed40c], eax')),
    (0x6F6EEC3D, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F6EEC40, ('mov', 'eax, dword ptr [esi*4 + 0x6fbed40c]')),
    (0x6F6EEC47, ('xor', 'ecx, ebp')),
    (0x6F6EEC49, ('pop', 'esi')),
    (0x6F6EEC4A, ('call', '0x6f771125')),
    (0x6F6EEC4F, ('mov', 'esp, ebp')),
    (0x6F6EEC51, ('pop', 'ebp')),
    (0x6F6EEC52, ('ret', '')),
]
SEQ_A460 = [
    (0x6F6EA460, ('mov', 'eax, dword ptr [ecx + 8]')),
    (0x6F6EA463, ('test', 'eax, eax')),
    (0x6F6EA465, ('je', '0x6f6ea476')),
    (0x6F6EA467, ('push', '0')),
    (0x6F6EA469, ('push', '-2')),
    (0x6F6EA46B, ('push', '0x6fbb348c')),
    (0x6F6EA470, ('push', 'eax')),
    (0x6F6EA471, ('call', '0x6f1205ce')),
    (0x6F6EA476, ('ret', '')),
]
SEQ_EE20 = [
    (0x6F70EE20, ('mov', 'eax, dword ptr [ecx + 8]')),
    (0x6F70EE23, ('test', 'eax, eax')),
    (0x6F70EE25, ('je', '0x6f70ee36')),
    (0x6F70EE27, ('push', '0')),
    (0x6F70EE29, ('push', '-2')),
    (0x6F70EE2B, ('push', '0x6fbb3ba4')),
    (0x6F70EE30, ('push', 'eax')),
    (0x6F70EE31, ('call', '0x6f1205ce')),
    (0x6F70EE36, ('ret', '')),
]
SEQ_Z3 = [
    (0x6F6EFDB0, ('xor', 'eax, eax')),
    (0x6F6EFDB2, ('ret', '')),
]
SEQ_Z5 = [
    (0x6F6F16B0, ('xor', 'eax, eax')),
    (0x6F6F16B2, ('ret', '')),
]
SEQ_G3 = [
    (0x6F6EFDC0, ('push', 'ebx')),
    (0x6F6EFDC1, ('push', 'esi')),
    (0x6F6EFDC2, ('push', 'edi')),
    (0x6F6EFDC3, ('mov', 'edi, ecx')),
    (0x6F6EFDC5, ('xor', 'ebx, ebx')),
    (0x6F6EFDC7, ('xor', 'esi, esi')),
    (0x6F6EFDC9, ('cmp', 'dword ptr [edi + 8], ebx')),
    (0x6F6EFDCC, ('jbe', '0x6f6efdf5')),
    (0x6F6EFDCE, ('mov', 'edi, edi')),
    (0x6F6EFDD0, ('mov', 'eax, dword ptr [edi + 0xc]')),
    (0x6F6EFDD3, ('mov', 'ecx, dword ptr [eax + esi*4]')),
    (0x6F6EFDD6, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6EFDD8, ('call', 'dword ptr [eax + 0xc]')),
    (0x6F6EFDDB, ('test', 'eax, eax')),
    (0x6F6EFDDD, ('je', '0x6f6efdf0')),
    (0x6F6EFDDF, ('inc', 'esi')),
    (0x6F6EFDE0, ('cmp', 'esi, dword ptr [edi + 8]')),
    (0x6F6EFDE3, ('jb', '0x6f6efdd0')),
    (0x6F6EFDE5, ('xor', 'eax, eax')),
    (0x6F6EFDE7, ('test', 'ebx, ebx')),
    (0x6F6EFDE9, ('pop', 'edi')),
    (0x6F6EFDEA, ('pop', 'esi')),
    (0x6F6EFDEB, ('sete', 'al')),
    (0x6F6EFDEE, ('pop', 'ebx')),
    (0x6F6EFDEF, ('ret', '')),
    (0x6F6EFDF0, ('mov', 'ebx, 1')),
    (0x6F6EFDF5, ('xor', 'eax, eax')),
    (0x6F6EFDF7, ('test', 'ebx, ebx')),
    (0x6F6EFDF9, ('pop', 'edi')),
    (0x6F6EFDFA, ('pop', 'esi')),
    (0x6F6EFDFB, ('sete', 'al')),
    (0x6F6EFDFE, ('pop', 'ebx')),
    (0x6F6EFDFF, ('ret', '')),
]
SEQ_OPEQ = [
    (0x6F6EFE00, ('push', 'ebp')),
    (0x6F6EFE01, ('mov', 'ebp, esp')),
    (0x6F6EFE03, ('push', 'esi')),
    (0x6F6EFE04, ('push', 'edi')),
    (0x6F6EFE05, ('mov', 'edi, dword ptr [ebp + 8]')),
    (0x6F6EFE08, ('mov', 'esi, ecx')),
    (0x6F6EFE0A, ('mov', 'eax, dword ptr [edi + 0x84]')),
    (0x6F6EFE10, ('cmp', 'eax, dword ptr [esi + 0x84]')),
    (0x6F6EFE16, ('jne', '0x6f6efe97')),
    (0x6F6EFE18, ('mov', 'eax, dword ptr [edi + 0x88]')),
    (0x6F6EFE1E, ('cmp', 'eax, dword ptr [esi + 0x88]')),
    (0x6F6EFE24, ('jne', '0x6f6efe97')),
    (0x6F6EFE26, ('mov', 'eax, dword ptr [edi + 0x8c]')),
    (0x6F6EFE2C, ('cmp', 'eax, dword ptr [esi + 0x8c]')),
    (0x6F6EFE32, ('jne', '0x6f6efe97')),
    (0x6F6EFE34, ('mov', 'eax, dword ptr [edi + 0x90]')),
    (0x6F6EFE3A, ('cmp', 'eax, dword ptr [esi + 0x90]')),
    (0x6F6EFE40, ('jne', '0x6f6efe97')),
    (0x6F6EFE42, ('push', '0x7fffffff')),
    (0x6F6EFE47, ('lea', 'eax, [esi + 4]')),
    (0x6F6EFE4A, ('push', 'eax')),
    (0x6F6EFE4B, ('lea', 'eax, [edi + 4]')),
    (0x6F6EFE4E, ('push', 'eax')),
    (0x6F6EFE4F, ('call', '0x6f12070c')),
    (0x6F6EFE54, ('test', 'eax, eax')),
    (0x6F6EFE56, ('jne', '0x6f6efe97')),
    (0x6F6EFE58, ('mov', 'eax, dword ptr [edi + 0xdc]')),
    (0x6F6EFE5E, ('cmp', 'eax, dword ptr [esi + 0xdc]')),
    (0x6F6EFE64, ('jne', '0x6f6efe97')),
    (0x6F6EFE66, ('mov', 'eax, dword ptr [edi + 0x14c]')),
    (0x6F6EFE6C, ('cmp', 'eax, dword ptr [esi + 0x14c]')),
    (0x6F6EFE72, ('jne', '0x6f6efe97')),
    (0x6F6EFE74, ('push', '0x7fffffff')),
    (0x6F6EFE79, ('lea', 'eax, [esi + 0xe8]')),
    (0x6F6EFE7F, ('push', 'eax')),
    (0x6F6EFE80, ('lea', 'eax, [edi + 0xe8]')),
    (0x6F6EFE86, ('push', 'eax')),
    (0x6F6EFE87, ('call', '0x6f12070c')),
    (0x6F6EFE8C, ('neg', 'eax')),
    (0x6F6EFE8E, ('pop', 'edi')),
    (0x6F6EFE8F, ('sbb', 'eax, eax')),
    (0x6F6EFE91, ('inc', 'eax')),
    (0x6F6EFE92, ('pop', 'esi')),
    (0x6F6EFE93, ('pop', 'ebp')),
    (0x6F6EFE94, ('ret', '4')),
    (0x6F6EFE97, ('pop', 'edi')),
    (0x6F6EFE98, ('xor', 'eax, eax')),
    (0x6F6EFE9A, ('pop', 'esi')),
    (0x6F6EFE9B, ('pop', 'ebp')),
    (0x6F6EFE9C, ('ret', '4')),
]
SEQ_G5 = [
    (0x6F6F16C0, ('push', 'ebx')),
    (0x6F6F16C1, ('mov', 'ebx, ecx')),
    (0x6F6F16C3, ('push', 'esi')),
    (0x6F6F16C4, ('xor', 'esi, esi')),
    (0x6F6F16C6, ('push', 'edi')),
    (0x6F6F16C7, ('mov', 'eax, dword ptr [ebx + 8]')),
    (0x6F6F16CA, ('lea', 'edi, [eax*4]')),
    (0x6F6F16D1, ('test', 'eax, eax')),
    (0x6F6F16D3, ('je', '0x6f6f16e8')),
    (0x6F6F16D5, ('mov', 'eax, dword ptr [ebx + 0xc]')),
    (0x6F6F16D8, ('mov', 'ecx, dword ptr [eax + esi*4]')),
    (0x6F6F16DB, ('mov', 'edx, dword ptr [ecx]')),
    (0x6F6F16DD, ('call', 'dword ptr [edx + 0x14]')),
    (0x6F6F16E0, ('inc', 'esi')),
    (0x6F6F16E1, ('add', 'edi, eax')),
    (0x6F6F16E3, ('cmp', 'esi, dword ptr [ebx + 8]')),
    (0x6F6F16E6, ('jb', '0x6f6f16d5')),
    (0x6F6F16E8, ('mov', 'eax, edi')),
    (0x6F6F16EA, ('pop', 'edi')),
    (0x6F6F16EB, ('pop', 'esi')),
    (0x6F6F16EC, ('pop', 'ebx')),
    (0x6F6F16ED, ('ret', '')),
]


NAMES = [cstr(u32(0x6FA53800 + 4 * k)) for k in range(14)]
NAMES_EXPECT = [b"Region_Center", b"Region_HorSide", b"Region_VerSide", b"Region_Corner",
                b"Region_HorSide_Sel", b"Region_VerSide_Sel", b"Region_Corner_Sel",
                b"Region_Corner_Resize", b"Region_TwoSide", b"Region_TwoSide_Sel",
                b"Region_TwoCorner", b"Region_TwoCorner_Sel", b"Region_FourCorner",
                b"Region_FourCorner_Sel"]

# ---------- D1 FUN_6f6eebd0 own-body ----------
cBD0 = chans(0x6F6EEBD0)
ok1 = (seq_ok(SEQ_BD0) and len(SEQ_BD0) == 35 and SEQ_BD0[-1] == (0x6F6EEC52, ("ret", ""))
       and at(SEQ_BD0, 0x6F6EEBE6) == ("cmp", "dword ptr [esi*4 + 0x6fbed40c], 0")
       and at(SEQ_BD0, 0x6F6EEBF0) == ("mov", "edx, dword ptr [esi*4 + 0x6fa53800]")
       and at(SEQ_BD0, 0x6F6EEC05) == ("mov", "ecx, 0x6fa56d64")
       and at(SEQ_BD0, 0x6F6EEC0A) == ("call", "0x6f7020d0")
       and at(SEQ_BD0, 0x6F6EEC1B) == ("and", "eax, 0xffffffcd")
       and at(SEQ_BD0, 0x6F6EEC26) == ("or", "eax, 0xd")
       and at(SEQ_BD0, 0x6F6EEC31) == ("call", "0x6f6fe6d0")
       and at(SEQ_BD0, 0x6F6EEC36) == ("mov", "dword ptr [esi*4 + 0x6fbed40c], eax")
       and NAMES == NAMES_EXPECT and cstr(0x6FA56D64) == b"WorldEditArt"
       and cstr(0x6FA57200) == b"WorldEditStrings"
       and rb(0x6F6EEBCE, 2) == b"\xcc\xcc" and rb(0x6F6EEC53, 13) == b"\xcc" * 13
       and rb(0x6F6EEC60, 3) == b"\x55\x8b\xec"
       and cBD0["e8"] == [0x6F6EE722, 0x6F6EE763, 0x6F6EE7B1]
       and cBD0["e9"] == [] and cBD0["push"] == [] and cBD0["lit"] == [] and cBD0["rva"] == []
       and all(0x6F6EE6D0 <= x < 0x6F6EE7C0 for x in cBD0["e8"]))
check("D1.opname_cache", ok1,
      "**FUN_6f6eebd0 own-body 全形＝操作码→Region_* 装饰名懒解析缓存体**＝[0x6f6eebd0,0x6f6eec53) "
      + bc(SEQ_BD0) + "·`55 8b ec sub esp,0x10c`＋cookie 0x6fb6a774 SEH·ret·前 2 int3·尾 13 int3→"
      "0x6f6eec60＝thiscall (ecx=esi＝操作码 0..13)＝①缓存槽查表 `cmp [esi*4+0x6fbed40c],0`（全局缓存"
      "数组 14 项·BSS 域）命中直返②未命中→名表 [esi*4+0x6fa53800] 取 Region_* 名→**FUN_6f7020d0"
      "(0x6fa56d64='WorldEditArt', &buf, 0x104, 0)**（56B/23 条·键基→读值·E-0281 定谳F 同族＝**新串基"
      "域 WorldEditArt＝WorldEditStrings 兄弟**）③返回字标志变换 `and 0xffffffcd; or 0xd`（清 bit1·置 "
      "bit0/2/3）④**FUN_6f6fe6d0(&name,&flag,1,0)**（377B/103 条·E8 恰 34 站全库广域＝解析原语活 callee"
      "·站级）→缓存写回 `[esi*4+0x6fbed40c],eax`＝**名表 14 项全读断言**＝[Region_Center/Region_HorSide/"
      "Region_VerSide/Region_Corner/Region_HorSide_Sel/Region_VerSide_Sel/Region_Corner_Sel/"
      "Region_Corner_Resize/Region_TwoSide/Region_TwoSide_Sel/Region_TwoCorner/Region_TwoCorner_Sel/"
      "Region_FourCorner/Region_FourCorner_Sel]＝**slot0 臂语义正名**＝码 0=Center·1/2=HorSide/VerSide·"
      "3=Corner·4/5/6=选中边角·7=Corner_Resize·8/9=TwoSide(_Sel)·10/11=TwoCorner(_Sel)·12/13=FourCorner("
      "_Sel)＝与增补五十 A1 臂分支（12/13·8/9·10/11·5/2·4/1·7/3/6）逐臂对合＝可达性复验＝E8 恰 3 "
      + hl(cBD0["e8"]) + " 全落 slot0 代码段（增补五十 D2 闭链既钉复钉）＝e9/push/lit/rva 全零＝**死码"
      "（静态面·R26 已裁·own-body 本刀补）**")

# ---------- D2 FUN_6f6ea460＋EH 双片 ----------
cA4 = chans(0x6F6EA460)
ok2 = (seq_ok(SEQ_A460) and len(SEQ_A460) == 9 and SEQ_A460[-1] == (0x6F6EA476, ("ret", ""))
       and at(SEQ_A460, 0x6F6EA460) == ("mov", "eax, dword ptr [ecx + 8]")
       and at(SEQ_A460, 0x6F6EA46B) == ("push", "0x6fbb348c")
       and at(SEQ_A460, 0x6F6EA471) == ("call", "0x6f1205ce")
       and rb(0x6F6EA45E, 2) == b"\xcc\xcc" and rb(0x6F6EA477, 9) == b"\xcc" * 9
       and rb(0x6F6EA480, 3) == b"\x8b\x41\x08"
       and cA4["e8"] == [] and cA4["push"] == [] and cA4["lit"] == [] and cA4["rva"] == []
       and cA4["e9"] == [0x6F93142E, 0x6F931456]
       and rb(0x6F931450, 3) == b"\x8b\x4d\xf0"
       and u32(0x6FB46130) == 0x6F931450
       and u32(0x6F6EAB45 + 1) == 0x6F93145B
       and rb(0x6F6EAB40, 3) == b"\x55\x8b\xec" and rb(0x6F6EAB3E, 2) == b"\xcc\xcc"
       and rb(0x6F6EABC6, 10) == b"\xcc" * 10)
check("D2.a460_eh_dual", ok2,
      "**FUN_6f6ea460 own-body＝[+8] 数组释放体（EH 尾跳靶·双片服务）**＝[0x6f6ea460,0x6f6ea477) "
      + bc(SEQ_A460) + "·前 2 int3·尾 9 int3→0x6f6ea480（8b 41 08 邻体锚）＝mov eax,[ecx+8]→非零则 "
      "Storm!403(0x6f1205ce·增补四十三 D2 既钉) 释放 desc **0x6fbb348c**（＝增补五十 B1 Group dtor 同 "
      "descriptor＝CUndoableGroup 域成员释放）＝**E9 恰 2 " + hl(cA4["e9"]) + "＝EH 子句双片三重链接**＝"
      "①0x6f93142e∈BLOB1（增补五十 C 既钉·H3=FUN_6f6eaa90 [this+4] 成员清理）②0x6f931456∈**新 EH 片段** "
      "[0x6f931450,0x6f931476) 38B/10 条＝`mov ecx,[ebp-0x10]; add ecx,0xc; jmp FUN_6f6ea460`（**[this+0xc]"
      " 成员清理**）＋cookie filter 尾（mov eax,0x6fb46134·jmp 0x6f771234）＝所属体＝**FUN_6f6eab40 "
      "[0x6f6eab40,0x6f6eabc6) 134B/43 条**（`55 8b ec`＋SEH 帧 `push -1; push 0x6f93145b`·裸 ret·尾 "
      "10 int3→0x6f6eabd0＝**H3 邻体姊妹 dtor 形**（增补五十 B1 next 锚 0x6f6eab40 558bec 复验）＝三重"
      "链接＝序言 push 0x6f93145b（filter∈新片）＋.rdata FuncInfo dword u32(0x6fb46130)=0x6f931450＋E9 站"
      "∈片首）＝**own-body 沿留（非本刀七面·站级归容登记）**＝本刀面死码（E9 双站全落死码 EH 域·"
      "FUN_6f6eaa90 死码〔增补五十 B1〕＋FUN_6f6eab40 未裁沿留）")

# ---------- D3 FUN_6f70ee20 ----------
cE20 = chans(0x6F70EE20)
ok3 = (seq_ok(SEQ_EE20) and len(SEQ_EE20) == 9 and SEQ_EE20[-1] == (0x6F70EE36, ("ret", ""))
       and at(SEQ_EE20, 0x6F70EE20) == ("mov", "eax, dword ptr [ecx + 8]")
       and at(SEQ_EE20, 0x6F70EE2B) == ("push", "0x6fbb3ba4")
       and at(SEQ_EE20, 0x6F70EE31) == ("call", "0x6f1205ce")
       and rb(0x6F70EE1E, 2) == b"\xcc\xcc" and rb(0x6F70EE37, 9) == b"\xcc" * 9
       and rb(0x6F70EE40, 3) == b"\x8b\x41\x08"
       and cE20["e8"] == [] and cE20["push"] == [] and cE20["lit"] == [] and cE20["rva"] == []
       and cE20["e9"] == [0x6F9325FE])
check("D3.ee20_twin", ok3,
      "**FUN_6f70ee20 own-body＝[+8] 数组释放体（H8 域孪生）**＝[0x6f70ee20,0x6f70ee37) " + bc(SEQ_EE20)
      + "·同构 FUN_6f6ea460（desc **0x6fbb3ba4**＝增补五十 B1 H8=CVertexUndoableGroup dtor 同 descriptor）"
      "＝前 2 int3·尾 9 int3→0x6f70ee40（8b 41 08 邻体锚）＝E9 恰 1 " + hl(cE20["e9"])
      + "∈BLOB2（增补五十 C 既钉＝H8 [this+4] 成员清理·单站闭链）＝e8/push/lit/rva 全零＝**死码（静态面）**")

# ---------- D4 vtA slot3/slot5 零桩 ----------
cZ3 = chans(0x6F6EFDB0)
cZ5 = chans(0x6F6F16B0)
ok4 = (seq_ok(SEQ_Z3) and SEQ_Z3 == [(0x6F6EFDB0, ("xor", "eax, eax")), (0x6F6EFDB2, ("ret", ""))]
       and seq_ok(SEQ_Z5) and SEQ_Z5 == [(0x6F6F16B0, ("xor", "eax, eax")), (0x6F6F16B2, ("ret", ""))]
       and rb(0x6F6EFDAE, 2) == b"\xcc\xcc" and rb(0x6F6EFDB3, 13) == b"\xcc" * 13
       and rb(0x6F6EFDC0, 3) == b"\x53\x56\x57"
       and rb(0x6F6F16AC, 2) == b"\xcc\xcc" and rb(0x6F6F16B3, 13) == b"\xcc" * 13
       and rb(0x6F6F16C0, 3) == b"\x53\x8b\xd9"
       and cZ3["e8"] == [] and cZ3["e9"] == [] and cZ3["push"] == [] and cZ3["rva"] == []
       and cZ3["lit"] == [(s, a) for s, a in [(".rdata", 0x6FA56CC4), (".rdata", 0x6FA5890C),
                                              (".rdata", 0x6FA58944), (".rdata", 0x6FA58960)]]
       and cZ5["e8"] == [] and cZ5["e9"] == [] and cZ5["push"] == [] and cZ5["rva"] == []
       and cZ5["lit"] == [(".rdata", 0x6FA56CCC)])
check("D4.vtA_zero_stubs", ok4,
      "**vtA slot3/slot5 own-body＝零返回桩**＝FUN_6f6efdb0 [0x6f6efdb0,0x6f6efdb3) 3B/2 条（`xor eax,eax; "
      "ret`·前 2 int3·尾 13 int3→0x6f6efdc0＝Group slot3 邻接）＝**lit 恋 4 站** " + hl([a for _, a in cZ3["lit"]])
      .replace("[", "[").replace("'", "") + "＝vtA slot3（0x6fa56cc4=vtA+0xc）＋**三叶子表共享**（0x6fa5890c="
      "CVertexUndoable+0xc·0x6fa58944=CTextureListUndoable+0xc·0x6fa58960=CCliffDoodadUndoable+0xc＝"
      "E-0134 四表既钉 join·CVertexUndoableGroup slot3=0x6f72d120 覆写不共享）＝**FUN_6f6f16b0 "
      "[0x6f6f16b0,0x6f6f16b3) 3B/2 条**（同形零桩·尾 13 int3→0x6f6f16c0）＝lit 恋 1 站 [0x6fa56ccc=vtA+"
      "0x14 slot5]＝子类 slot5 各自覆写（0x6f731330/0x6f731380/0x6f731390/0x6f7313a0＝E-0134 既钉）＝"
      "**业务名沿留**（缺省零桩·虚调用面不在本刀裁定＝非死码带成员登记）")

# ---------- D5 vtB slot3 谓词＋operator== 粘连邻体 ----------
cG3 = chans(0x6F6EFDC0)
cOP = chans(0x6F6EFE00)
ok5 = (seq_ok(SEQ_G3) and len(SEQ_G3) == 33 and SEQ_G3[-1] == (0x6F6EFDFF, ("ret", ""))
       and at(SEQ_G3, 0x6F6EFDC9) == ("cmp", "dword ptr [edi + 8], ebx")
       and at(SEQ_G3, 0x6F6EFDD8) == ("call", "dword ptr [eax + 0xc]")
       and at(SEQ_G3, 0x6F6EFDEB) == ("sete", "al")
       and rb(0x6F6EFDBD, 2) == b"\xcc\xcc" and rb(0x6F6EFE00, 3) == b"\x55\x8b\xec"
       and seq_ok(SEQ_OPEQ) and SEQ_OPEQ[-1] == (0x6F6EFE9C, ("ret", "4"))
       and at(SEQ_OPEQ, 0x6F6EFE0A) == ("mov", "eax, dword ptr [edi + 0x84]")
       and at(SEQ_OPEQ, 0x6F6EFE4F) == ("call", "0x6f12070c")
       and at(SEQ_OPEQ, 0x6F6EFE58) == ("mov", "eax, dword ptr [edi + 0xdc]")
       and at(SEQ_OPEQ, 0x6F6EFE66) == ("mov", "eax, dword ptr [edi + 0x14c]")
       and at(SEQ_OPEQ, 0x6F6EFE87) == ("call", "0x6f12070c")
       and at(SEQ_OPEQ, 0x6F6EFE8C) == ("neg", "eax")
       and at(SEQ_OPEQ, 0x6F6EFE8F) == ("sbb", "eax, eax")
       and rb(0x6F6EFE9F, 1) == b"\xcc" and rb(0x6F6EFEA0, 3) == b"\x33\xc0\x39"
       and cG3["e8"] == [] and cG3["e9"] == [] and cG3["push"] == [] and cG3["rva"] == []
       and cG3["lit"] == [(".rdata", 0x6FA56CE0)]
       and cOP["e8"] == [] and cOP["e9"] == [] and cOP["push"] == [] and cOP["lit"] == [] and cOP["rva"] == [])
check("D5.vtB_slot3_op_eq", ok5,
      "**vtB slot3 own-body＝全子项谓词＋粘连邻体＝CRegion operator==（并体形态再证）**＝体 A "
      "FUN_6f6efdc0 [0x6f6efdc0,0x6f6efe00) " + bc(SEQ_G3) + "·`53 56 57`（非标序言）·尾 ret @0x6f6efdff"
      "·前 2 int3＝**「全子项 slot3 为零」谓词**（遍历 [edi+8] 项×[edi+0xc] 数组·`call [eax+0xc]`（slot3 "
      "虚调）任一非零→ebx=1 早退→出口 `sete al`（ebx==0→返 1）＝叶子 slot3=零桩时恒真＝Group 层聚合"
      "语义）＝lit 恋 1 站 [.rdata 0x6fa56ce0=vtB+0xc slot3]＝体间零垫粘连＝体 B [0x6f6efe00,0x6f6efe9f) "
      + bc(SEQ_OPEQ) + "·`55 8b ec`·ret 4·尾 1 int3→0x6f6efea0＝**CRegion operator== functor**（参1=[ebp+8] "
      "对 ecx=this：矩形 [+0x84..+0x90] 四 dword 逐域比较→**Storm!508**（0x6f12070c＝本刀新序号观察·"
      "E-0281 序号域）比较 [+4] 名域 0x7fffffff→[+0xdc] 键→[+0x14c]→Storm!508 比较 [+0xe8] 区→neg/sbb/"
      "inc 布尔化 ret 4）＝**十通道穷尽全零＝零引用孤儿**（编译器生成比较器·调用面被内联/消除）＝"
      "**业务名沿留**（体 A＝非死码带成员·vt 活域；体 B＝死码孤儿登记）")

# ---------- D6 vtB slot5 聚合体 ----------
cG5 = chans(0x6F6F16C0)
ok6 = (seq_ok(SEQ_G5) and len(SEQ_G5) == 22 and SEQ_G5[-1] == (0x6F6F16ED, ("ret", ""))
       and at(SEQ_G5, 0x6F6F16C7) == ("mov", "eax, dword ptr [ebx + 8]")
       and at(SEQ_G5, 0x6F6F16DD) == ("call", "dword ptr [edx + 0x14]")
       and at(SEQ_G5, 0x6F6F16E1) == ("add", "edi, eax")
       and rb(0x6F6F16BC, 2) == b"\xcc\xcc" and rb(0x6F6F16EE, 2) == b"\xcc\xcc"
       and rb(0x6F6F16F0, 3) == b"\x53\x8b\xd9"
       and cG5["e8"] == [] and cG5["e9"] == [] and cG5["push"] == [] and cG5["rva"] == []
       and cG5["lit"] == [(".rdata", 0x6FA56CE8)])
check("D6.vtB_slot5_sum", ok6,
      "**vtB slot5 own-body＝子项求和聚合体**＝FUN_6f6f16c0 [0x6f6f16c0,0x6f6f16ee) " + bc(SEQ_G5)
      + "·`53 8b d9`（push ebx; mov ebx,ecx）·前 2 int3·尾 2 int3→0x6f6f16f0（53 8b d9 邻体锚）＝遍历 "
      "[ebx+8] 项×[ebx+0xc] 数组·`call [edx+0x14]`（slot5 虚调）·`add edi, eax` 累加→返 edi＝**「子项 "
      "slot5 返回值之和」聚合**（叶子 slot5=0x6f7313* 覆写族·语义沿留）＝lit 恋 1 站 [.rdata 0x6fa56ce8="
      "vtB+0x14 slot5]＝e8/e9/push/rva 全零＝非死码带成员（vt 活域·虚调用面沿留）")

# ---------- D7 裁定 ----------
band_add = 131 + 23 + 23 + 159
ok7 = band_add == 336 and 5790 + band_add == 6126
check("D7.verdict", ok7 and ok1 and ok2 and ok3 and ok5,
      "**裁定＝R184 沿留②＋⑤闭合**＝本刀七面 own-body 补钉＝死码带并入四面 {FUN_6f6eebd0 131B＋"
      "FUN_6f6ea460 23B＋FUN_6f70ee20 23B＋operator== 体 B 159B}＝**四面 336B**＝**死码带并账＝自 R184 "
      "三十三体 5790B 基＋本刀四面 336B＝三十七体 6126B**＝非带成员三面（vtA slot3/slot5 零桩＋Group "
      "slot3 谓词＋Group slot5 聚合体＝lit 恋各自虚表槽＝vt 活域·CUndoable 族构造锚活链〔增补四十八 D〕"
      "一致·虚调用面沿留）＝**语义增量**＝①slot0 臂语义正名＝Region_* 装饰名 14 项（WorldEditArt 键基＝"
      "新串基域·WorldEditStrings 兄弟）②CUndoableGroup 域成员释放 descriptor 对＝{0x6fbb348c:Group/"
      "0x6fbb3ba4:VertexGroup}＋FUN_6f6ea460/FUN_6f70ee20 双释放体＝EH 尾跳靶双片服务③CRegion 域布局"
      "增量＝[+0x14c]/[+0xe8..]（operator== 比较域）＝声明性盲区同增补四十三 D3")

# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  E-0281 定谳F＝FUN_6f700320 键值读族（WorldEditStrings）；本刀 FUN_6f7020d0＝WorldEditArt 键基同族"
     "（56B/23 条·E8 恰 61 站广域活 callee·站级）；FUN_6f6fe6d0＝377B/103 条解析原语（E8 恰 34 站广域活 "
     "callee·站级）")
emit("  Storm!403（增补四十三 D2）＝FUN_6f6ea460/FUN_6f70ee20 释放；Storm!508＝本刀新序号观察（0x6f12070c·"
     "operator== 比较形参）站级在档·Storm 侧语义沿留")
emit("  E-0134 四表既钉 join＝slot3/slot5 槽值逐站复钉（0x6fa56cc4/0x6fa5890c/0x6fa58944/0x6fa58960/0x6fa56ccc）")
emit("  FUN_6f6eab40 [0x6f6eab40,0x6f6eabc6) 134B/43 条＝H3 邻体姊妹 dtor（SEH push 0x6f93145b·EH 新片 "
     "0x6f931450 三重链接·[this+0xc] 成员＝FUN_6f6ea460 服务）＝own-body 沿留（站级归容登记·非本刀面）")
emit("  沿留＝FUN_6f6ff420 own-body 1396B／FUN_6f6ea070／FUN_6f746910·FUN_6f727fd0＝R184 沿留①③④＝接替窗"
     "面；slot3/slot5 虚调用面·slot5 叶子覆写族 0x6f7313* 语义＝按需；R178 沿留①②＝SKIRT22 后续批；"
     "Storm!264＝Storm 域窗；FUN_6f0e3830＝增补九 I1 待桥维持；增补九 I 其余项原样")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
