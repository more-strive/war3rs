# -*- coding: utf-8 -*-
"""RENDER-SKIRT23-EV 续棒三探针（render worldrender 线·R179 沿留②）：FUN_6f6feb50 余二站宿主可达性＝
FUN_6f6eeb30（Redo 菜单项文本体）／FUN_6f6eecc0（Undo 菜单项文本体）全形＋CanRedo/CanUndo 谓词与
Redo/Undo 执行体四小体全形＋CUndoable／CUndoableGroup 虚表 RTTI 定名＋十通道可达性＝FUN_6f6feb50
三 caller 全死码。

用法：
  python -I evidence/parsers/probe_render_skirt23c_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt23c_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt23c_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝两宿主与四小体 own-body 全库零在档〔R179 增补四十五 C1 仅站址级「余二站宿主可达性不在本刀
裁定」〕＝空洞＝本刀补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。）

定谳预览：
  ① FUN_6f6eeb30＝[0x6f6eeb30,0x6f6eebc6) 150B/51 条·ret 8＝**Redo 菜单项文本体**：(ecx=undo 列表对象,
     [ebp+8]=目的, [ebp+0xc]=容量)→FUN_6f700320('WESTRING_MENU_REDO')→CanRedo∧下一重做条目类型有名
     →Storm!503 追加 ' '＋类型名。
  ② FUN_6f6eecc0＝[0x6f6eecc0,0x6f6eed55) 149B/51 条·ret 8＝**Undo 菜单项文本体**（同形·
     'WESTRING_MENU_UNDO'·当前游标条目）。
  ③ 谓词 FUN_6f6ec990（CanRedo·28B/13 条）／FUN_6f6ec9b0（CanUndo·27B/12 条）＋执行体 FUN_6f6f4ba0
     （Redo·36B/15 条）／FUN_6f6feb20（Undo·35B/15 条）全形＝印证对象域 {+4 条目数,+8 游标,
     +0x14 条目数组}。
  ④ RTTI：条目基类虚表 0x6fa56cb8＝CUndoable（slot1 Undo／slot2 Redo 缺省返 1·slot4 GetType 缺省返 -1）
     ／0x6fa56cd4＝CUndoableGroup: CUndoable（Undo/Redo 覆写＝逐子条目调用）。
  ⑤ 可达性：两宿主＋四小体逐通道全零；FUN_6f6feb50 三 caller 全落死码体⇒其自身死码（静态面）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt23c-ev.txt")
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


def cstr(va, n=96):
    return rb(va, n).split(b"\x00")[0]


def u32(va):
    return struct.unpack_from("<I", rb(va, 4), 0)[0]


def body(st, en):
    """[st,en) 线性反汇编 → [(addr,(mnem,op))]；越界尾指令剔除。"""
    out = []
    for x in md.disasm(rb(st, en - st), st):
        if x.address + x.size > en:
            break
        out.append((x.address, (x.mnemonic, x.op_str)))
    return out


def seq_end(seq):
    x = next(md.disasm(rb(seq[-1][0], 8), seq[-1][0]))
    return x.address + x.size


def seq_ok(seq):
    return body(seq[0][0], seq_end(seq)) == seq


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


def e8_sites(t):
    return rel_sites(t, 0xE8)


def e9_sites(t):
    return rel_sites(t, 0xE9)


def push_imm_sites(t):
    return [sva + i for i in range(len(raw) - 5) if raw[i] == 0x68
            and struct.unpack_from("<I", raw, i + 1)[0] == t]


def literal_sites(value):
    out = []
    tb = struct.pack("<I", value)
    for s in secs:
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            out.append((s[0], s[1] + j))
            i = j + 1
    return out


def chans(t):
    return {"e8": e8_sites(t), "e9": e9_sites(t), "push": push_imm_sites(t), "lit": literal_sites(t),
            "rva": literal_sites(t - base)}


def zero(c):
    return c["e8"] == [] and c["e9"] == [] and c["push"] == [] and c["lit"] == [] and c["rva"] == []


# 导入表走查：IAT 槽 → (DLL 名, 绑定前 lookup 值)
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
OPT = e_lfanew + 4 + 20


def datadir(i):
    return struct.unpack_from("<II", data, OPT + 0x60 + 8 * i)


OWNERS = {}
_o = va2off(secs, base + datadir(1)[0])
_k = 0
while True:
    _oft, _ts, _fc, _name, _ft = struct.unpack_from("<IIIII", data, _o + 20 * _k)
    if _oft == 0 and _name == 0 and _ft == 0:
        break
    _nm = rb(base + _name, 64).split(b"\x00")[0]
    _j = 0
    while True:
        _v = struct.unpack_from("<I", rb(base + _ft + 4 * _j, 4), 0)[0]
        if _v == 0:
            break
        OWNERS[base + _ft + 4 * _j] = (_nm, _v)
        _j += 1
    _k += 1


def storm_ord(t):
    """ff 25 跳板 → IAT 槽 → (DLL 名, 序号, 槽)；lookup 高位旗 0x80000000＝按序号导入。"""
    x = next(md.disasm(rb(t, 6), t))
    assert x.mnemonic == "jmp" and x.op_str.startswith("dword ptr [") and x.bytes[0] == 0xFF
    slot = int(x.op_str[len("dword ptr ["):-1], 16)
    nm, v = OWNERS[slot]
    return nm, (v & 0x7FFFFFFF) if v & 0x80000000 else None, slot


SEQ_REDO_TEXT = [
    (0x6F6EEB30, ('push', 'ebp')),
    (0x6F6EEB31, ('mov', 'ebp, esp')),
    (0x6F6EEB33, ('sub', 'esp, 0x108')),
    (0x6F6EEB39, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F6EEB3E, ('xor', 'eax, ebp')),
    (0x6F6EEB40, ('mov', 'dword ptr [ebp - 4], eax')),
    (0x6F6EEB43, ('push', 'ebx')),
    (0x6F6EEB44, ('push', 'esi')),
    (0x6F6EEB45, ('mov', 'esi, dword ptr [ebp + 8]')),
    (0x6F6EEB48, ('mov', 'ebx, ecx')),
    (0x6F6EEB4A, ('push', 'edi')),
    (0x6F6EEB4B, ('mov', 'edi, dword ptr [ebp + 0xc]')),
    (0x6F6EEB4E, ('mov', 'edx, esi')),
    (0x6F6EEB50, ('push', '0')),
    (0x6F6EEB52, ('push', 'edi')),
    (0x6F6EEB53, ('mov', 'ecx, 0x6fa58060')),
    (0x6F6EEB58, ('call', '0x6f700320')),
    (0x6F6EEB5D, ('mov', 'ecx, ebx')),
    (0x6F6EEB5F, ('mov', 'byte ptr [ebp - 0x108], 0')),
    (0x6F6EEB66, ('call', '0x6f6ec990')),
    (0x6F6EEB6B, ('test', 'eax, eax')),
    (0x6F6EEB6D, ('je', '0x6f6eebb3')),
    (0x6F6EEB6F, ('mov', 'eax, dword ptr [ebx + 0x14]')),
    (0x6F6EEB72, ('mov', 'ecx, dword ptr [ebx + 8]')),
    (0x6F6EEB75, ('mov', 'ecx, dword ptr [eax + ecx*4 + 4]')),
    (0x6F6EEB79, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6EEB7B, ('call', 'dword ptr [eax + 0x10]')),
    (0x6F6EEB7E, ('push', '0x104')),
    (0x6F6EEB83, ('lea', 'edx, [ebp - 0x108]')),
    (0x6F6EEB89, ('mov', 'ecx, eax')),
    (0x6F6EEB8B, ('call', '0x6f6feb50')),
    (0x6F6EEB90, ('cmp', 'byte ptr [ebp - 0x108], 0')),
    (0x6F6EEB97, ('je', '0x6f6eebb3')),
    (0x6F6EEB99, ('push', 'edi')),
    (0x6F6EEB9A, ('push', '0x6f965c00')),
    (0x6F6EEB9F, ('push', 'esi')),
    (0x6F6EEBA0, ('call', '0x6f12063a')),
    (0x6F6EEBA5, ('push', 'edi')),
    (0x6F6EEBA6, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F6EEBAC, ('push', 'eax')),
    (0x6F6EEBAD, ('push', 'esi')),
    (0x6F6EEBAE, ('call', '0x6f12063a')),
    (0x6F6EEBB3, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F6EEBB6, ('pop', 'edi')),
    (0x6F6EEBB7, ('pop', 'esi')),
    (0x6F6EEBB8, ('xor', 'ecx, ebp')),
    (0x6F6EEBBA, ('pop', 'ebx')),
    (0x6F6EEBBB, ('call', '0x6f771125')),
    (0x6F6EEBC0, ('mov', 'esp, ebp')),
    (0x6F6EEBC2, ('pop', 'ebp')),
    (0x6F6EEBC3, ('ret', '8')),
]

SEQ_UNDO_TEXT = [
    (0x6F6EECC0, ('push', 'ebp')),
    (0x6F6EECC1, ('mov', 'ebp, esp')),
    (0x6F6EECC3, ('sub', 'esp, 0x108')),
    (0x6F6EECC9, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F6EECCE, ('xor', 'eax, ebp')),
    (0x6F6EECD0, ('mov', 'dword ptr [ebp - 4], eax')),
    (0x6F6EECD3, ('push', 'ebx')),
    (0x6F6EECD4, ('push', 'esi')),
    (0x6F6EECD5, ('mov', 'esi, dword ptr [ebp + 8]')),
    (0x6F6EECD8, ('mov', 'ebx, ecx')),
    (0x6F6EECDA, ('push', 'edi')),
    (0x6F6EECDB, ('mov', 'edi, dword ptr [ebp + 0xc]')),
    (0x6F6EECDE, ('mov', 'edx, esi')),
    (0x6F6EECE0, ('push', '0')),
    (0x6F6EECE2, ('push', 'edi')),
    (0x6F6EECE3, ('mov', 'ecx, 0x6fa5804c')),
    (0x6F6EECE8, ('call', '0x6f700320')),
    (0x6F6EECED, ('mov', 'ecx, ebx')),
    (0x6F6EECEF, ('mov', 'byte ptr [ebp - 0x108], 0')),
    (0x6F6EECF6, ('call', '0x6f6ec9b0')),
    (0x6F6EECFB, ('test', 'eax, eax')),
    (0x6F6EECFD, ('je', '0x6f6eed42')),
    (0x6F6EECFF, ('mov', 'eax, dword ptr [ebx + 0x14]')),
    (0x6F6EED02, ('mov', 'ecx, dword ptr [ebx + 8]')),
    (0x6F6EED05, ('mov', 'ecx, dword ptr [eax + ecx*4]')),
    (0x6F6EED08, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6EED0A, ('call', 'dword ptr [eax + 0x10]')),
    (0x6F6EED0D, ('push', '0x104')),
    (0x6F6EED12, ('lea', 'edx, [ebp - 0x108]')),
    (0x6F6EED18, ('mov', 'ecx, eax')),
    (0x6F6EED1A, ('call', '0x6f6feb50')),
    (0x6F6EED1F, ('cmp', 'byte ptr [ebp - 0x108], 0')),
    (0x6F6EED26, ('je', '0x6f6eed42')),
    (0x6F6EED28, ('push', 'edi')),
    (0x6F6EED29, ('push', '0x6f965c00')),
    (0x6F6EED2E, ('push', 'esi')),
    (0x6F6EED2F, ('call', '0x6f12063a')),
    (0x6F6EED34, ('push', 'edi')),
    (0x6F6EED35, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F6EED3B, ('push', 'eax')),
    (0x6F6EED3C, ('push', 'esi')),
    (0x6F6EED3D, ('call', '0x6f12063a')),
    (0x6F6EED42, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F6EED45, ('pop', 'edi')),
    (0x6F6EED46, ('pop', 'esi')),
    (0x6F6EED47, ('xor', 'ecx, ebp')),
    (0x6F6EED49, ('pop', 'ebx')),
    (0x6F6EED4A, ('call', '0x6f771125')),
    (0x6F6EED4F, ('mov', 'esp, ebp')),
    (0x6F6EED51, ('pop', 'ebp')),
    (0x6F6EED52, ('ret', '8')),
]

SEQ_CANREDO = [
    (0x6F6EC990, ('mov', 'eax, dword ptr [ecx + 8]')),
    (0x6F6EC993, ('mov', 'ecx, dword ptr [ecx + 4]')),
    (0x6F6EC996, ('inc', 'eax')),
    (0x6F6EC997, ('test', 'ecx, ecx')),
    (0x6F6EC999, ('je', '0x6f6ec9a9')),
    (0x6F6EC99B, ('test', 'eax, eax')),
    (0x6F6EC99D, ('js', '0x6f6ec9a9')),
    (0x6F6EC99F, ('cmp', 'eax, ecx')),
    (0x6F6EC9A1, ('jge', '0x6f6ec9a9')),
    (0x6F6EC9A3, ('mov', 'eax, 1')),
    (0x6F6EC9A8, ('ret', '')),
    (0x6F6EC9A9, ('xor', 'eax, eax')),
    (0x6F6EC9AB, ('ret', '')),
]

SEQ_CANUNDO = [
    (0x6F6EC9B0, ('mov', 'edx, dword ptr [ecx + 4]')),
    (0x6F6EC9B3, ('test', 'edx, edx')),
    (0x6F6EC9B5, ('je', '0x6f6ec9c8')),
    (0x6F6EC9B7, ('mov', 'eax, dword ptr [ecx + 8]')),
    (0x6F6EC9BA, ('test', 'eax, eax')),
    (0x6F6EC9BC, ('js', '0x6f6ec9c8')),
    (0x6F6EC9BE, ('cmp', 'eax, edx')),
    (0x6F6EC9C0, ('jge', '0x6f6ec9c8')),
    (0x6F6EC9C2, ('mov', 'eax, 1')),
    (0x6F6EC9C7, ('ret', '')),
    (0x6F6EC9C8, ('xor', 'eax, eax')),
    (0x6F6EC9CA, ('ret', '')),
]

SEQ_REDO_EXEC = [
    (0x6F6F4BA0, ('push', 'esi')),
    (0x6F6F4BA1, ('mov', 'esi, ecx')),
    (0x6F6F4BA3, ('call', '0x6f6ec990')),
    (0x6F6F4BA8, ('test', 'eax, eax')),
    (0x6F6F4BAA, ('je', '0x6f6f4bc2')),
    (0x6F6F4BAC, ('mov', 'eax, dword ptr [esi + 0x14]')),
    (0x6F6F4BAF, ('mov', 'edx, dword ptr [esi + 8]')),
    (0x6F6F4BB2, ('mov', 'ecx, dword ptr [eax + edx*4 + 4]')),
    (0x6F6F4BB6, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6F4BB8, ('call', 'dword ptr [eax + 8]')),
    (0x6F6F4BBB, ('test', 'eax, eax')),
    (0x6F6F4BBD, ('je', '0x6f6f4bc2')),
    (0x6F6F4BBF, ('inc', 'dword ptr [esi + 8]')),
    (0x6F6F4BC2, ('pop', 'esi')),
    (0x6F6F4BC3, ('ret', '')),
]

SEQ_UNDO_EXEC = [
    (0x6F6FEB20, ('push', 'esi')),
    (0x6F6FEB21, ('mov', 'esi, ecx')),
    (0x6F6FEB23, ('call', '0x6f6ec9b0')),
    (0x6F6FEB28, ('test', 'eax, eax')),
    (0x6F6FEB2A, ('je', '0x6f6feb41')),
    (0x6F6FEB2C, ('mov', 'eax, dword ptr [esi + 0x14]')),
    (0x6F6FEB2F, ('mov', 'edx, dword ptr [esi + 8]')),
    (0x6F6FEB32, ('mov', 'ecx, dword ptr [eax + edx*4]')),
    (0x6F6FEB35, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6FEB37, ('call', 'dword ptr [eax + 4]')),
    (0x6F6FEB3A, ('test', 'eax, eax')),
    (0x6F6FEB3C, ('je', '0x6f6feb41')),
    (0x6F6FEB3E, ('dec', 'dword ptr [esi + 8]')),
    (0x6F6FEB41, ('pop', 'esi')),
    (0x6F6FEB42, ('ret', '')),
]

# ---------- D1 extents（六体右界＝期望表右界·尾填充与邻体锚） ----------
EXT = [("FUN_6f6eeb30", SEQ_REDO_TEXT, 10, 0x6F6EEBD0, b"\x55\x8b\xec\x81\xec"),
       ("FUN_6f6eecc0", SEQ_UNDO_TEXT, 11, 0x6F6EED60, b"\x55\x8b\xec\x83\xec"),
       ("FUN_6f6ec990", SEQ_CANREDO, 4, 0x6F6EC9B0, b"\x8b\x51\x04"),
       ("FUN_6f6ec9b0", SEQ_CANUNDO, 5, 0x6F6EC9D0, None),
       ("FUN_6f6f4ba0", SEQ_REDO_EXEC, 12, 0x6F6F4BD0, b"\x55\x8b\xec"),
       ("FUN_6f6feb20", SEQ_UNDO_EXEC, 13, 0x6F6FEB50, b"\x55\x8b\xec\xc6")]
ok1 = (all(seq_ok(s) for _, s, _, _, _ in EXT)
       and rb(0x6F6EEB30, 3) == b"\x55\x8b\xec" and rb(0x6F6EEB39, 5) == b"\xa1\x74\xa7\xb6\x6f"
       and rb(0x6F6EECC0, 3) == b"\x55\x8b\xec" and rb(0x6F6EECC9, 5) == b"\xa1\x74\xa7\xb6\x6f"
       and SEQ_REDO_TEXT[-1] == (0x6F6EEBC3, ("ret", "8")) and SEQ_UNDO_TEXT[-1] == (0x6F6EED52, ("ret", "8"))
       and rb(0x6F6EEB2D, 3) == b"\xcc" * 3 and rb(0x6F6EECBA, 6) == b"\xcc" * 6
       and rb(0x6F6EC98C, 4) == b"\xcc" * 4 and rb(0x6F6EC9CB, 5) == b"\xcc" * 5
       and rb(0x6F6F4B92, 14) == b"\xcc" * 14 and rb(0x6F6FEB43, 13) == b"\xcc" * 13
       and all(rb(seq_end(s), n) == b"\xcc" * n for _, s, n, _, _ in EXT)
       and all(nxt is None or rb(addr, len(nxt)) == nxt for _, _, _, addr, nxt in EXT))
check("D1.extents", ok1,
      "六体 extent（右界＝期望表右界·尾后 int3 填充逐一断言）＝" + "／".join(
          "%s [0x%x,0x%x) %s 尾 %d int3" % (nm, s[0][0], seq_end(s), bc(s), n) for nm, s, n, _, _ in EXT)
      + "＝两文本体 `55 8b ec`＋`sub esp,0x108`＋cookie 0x6fb6a774 SEH 形·ret 8＝锚：FUN_6f6eecc0 尾后即"
      " FUN_6f6eed60（E-0300 增补视域矩形体既钉起点）＝走查边界与既档锚吻合＝无并体（六体期望表零 int3 行）")

# ---------- D2 两菜单文本体 ----------
R, U = SEQ_REDO_TEXT, SEQ_UNDO_TEXT
ok2 = (seq_ok(R) and at(R, 0x6F6EEB45)[1] == "esi, dword ptr [ebp + 8]" and at(R, 0x6F6EEB48) == ("mov", "ebx, ecx")
       and at(R, 0x6F6EEB4B)[1] == "edi, dword ptr [ebp + 0xc]"
       and at(R, 0x6F6EEB50) == ("push", "0") and at(R, 0x6F6EEB52) == ("push", "edi")
       and at(R, 0x6F6EEB53) == ("mov", "ecx, 0x6fa58060") and at(R, 0x6F6EEB58) == ("call", "0x6f700320")
       and at(R, 0x6F6EEB66) == ("call", "0x6f6ec990") and at(R, 0x6F6EEB6D)[0] == "je"
       and at(R, 0x6F6EEB72) == ("mov", "ecx, dword ptr [ebx + 8]")
       and at(R, 0x6F6EEB75) == ("mov", "ecx, dword ptr [eax + ecx*4 + 4]")
       and at(R, 0x6F6EEB7B) == ("call", "dword ptr [eax + 0x10]") and at(R, 0x6F6EEB8B) == ("call", "0x6f6feb50")
       and at(R, 0x6F6EEB97)[0] == "je" and at(R, 0x6F6EEB9A)[1] == "0x6f965c00"
       and at(R, 0x6F6EEBA0) == ("call", "0x6f12063a") and at(R, 0x6F6EEBAE) == ("call", "0x6f12063a")
       and seq_ok(U) and at(U, 0x6F6EECE3) == ("mov", "ecx, 0x6fa5804c") and at(U, 0x6F6EECE8) == ("call", "0x6f700320")
       and at(U, 0x6F6EECF6) == ("call", "0x6f6ec9b0")
       and at(U, 0x6F6EED05) == ("mov", "ecx, dword ptr [eax + ecx*4]")
       and at(U, 0x6F6EED0A) == ("call", "dword ptr [eax + 0x10]") and at(U, 0x6F6EED1A) == ("call", "0x6f6feb50")
       and at(U, 0x6F6EED2F) == ("call", "0x6f12063a") and at(U, 0x6F6EED3D) == ("call", "0x6f12063a"))
check("D2.menu_text_pair", ok2,
      "own-body " + bc(SEQ_REDO_TEXT) + "／" + bc(SEQ_UNDO_TEXT) + " 逐句全形＝**Redo/Undo 菜单项文本体一对**"
      "（同形·ABI (ecx=undo 列表对象, [ebp+8]=目的缓冲, [ebp+0xc]=容量)·ret 8）＝FUN_6f700320('WESTRING_MENU_REDO'"
      " 0x6fa58060／'WESTRING_MENU_UNDO' 0x6fa5804c,目的,容量,0) 写入标签→局部名缓冲清零→谓词 FUN_6f6ec990"
      "（CanRedo）／FUN_6f6ec9b0（CanUndo）假则直返→真则取条目 {Redo＝[items[游标+1]]（[eax+ecx*4+4]）／"
      "Undo＝[items[游标]]（[eax+ecx*4]）·items=[this+0x14]·游标=[this+8]}→`call [eax+0x10]`（vt slot4＝GetType）"
      "→FUN_6f6feb50(类型码,名缓冲,0x104)→名空则直返→Storm!503(目的,容量,' ')→Storm!503(目的,容量,名)＝"
      "菜单文本＝「Redo <动作类型名>」／「Undo <动作类型名>」＝站 0x6f6eeb8b／0x6f6eed1a＝R179 增补四十五 C1 所记"
      "「余二站」")

# ---------- D3 串与 callee ----------
ord503 = storm_ord(0x6F12063A)
ok3 = ([(a, cstr(a, 48)) for a in (0x6FA58060, 0x6FA5804C, 0x6F965C00)]
       == [(0x6FA58060, b"WESTRING_MENU_REDO"), (0x6FA5804C, b"WESTRING_MENU_UNDO"), (0x6F965C00, b" ")]
       and ord503 == (b"Storm.dll", 503, 0x6F94E684)
       and cstr(0x6FA57200, 48) == b"WorldEditStrings"
       and at(SEQ_REDO_TEXT, 0x6F6EEBA5) == ("push", "edi") and at(SEQ_REDO_TEXT, 0x6F6EEB9F) == ("push", "esi")
       and at(SEQ_REDO_TEXT, 0x6F6EEBAD) == ("push", "esi"))
check("D3.strings_callees", ok3,
      "串与 callee＝'WESTRING_MENU_REDO' 0x6fa58060／'WESTRING_MENU_UNDO' 0x6fa5804c／' ' 0x6f965c00＝"
      "FUN_6f700320＝键名→WorldEditStrings 读值转串（E-0281 定谳F·R179 增补四十五 C3 既钉）＝thunk 0x6f12063a→"
      "[0x6f94e684]=Storm!503（E-0281 既档序号「拷出参」·本刀实参形 (目的,容量,源) 且目的已含标签＝带容量串接形）"
      "＝FUN_6f6feb50＝类型码→WESTRING_UNDO_* 名跳表体（增补四十五 C 节）")

# ---------- D4 谓词与执行体 ----------
C1, C0, X1, X0 = SEQ_CANREDO, SEQ_CANUNDO, SEQ_REDO_EXEC, SEQ_UNDO_EXEC
ok4 = (seq_ok(C1) and seq_ok(C0) and seq_ok(X1) and seq_ok(X0)
       and at(C1, 0x6F6EC990) == ("mov", "eax, dword ptr [ecx + 8]") and at(C1, 0x6F6EC993) == ("mov", "ecx, dword ptr [ecx + 4]")
       and at(C1, 0x6F6EC996) == ("inc", "eax") and at(C1, 0x6F6EC9A1)[0] == "jge"
       and at(C0, 0x6F6EC9B0) == ("mov", "edx, dword ptr [ecx + 4]") and at(C0, 0x6F6EC9B7) == ("mov", "eax, dword ptr [ecx + 8]")
       and at(C0, 0x6F6EC9C0)[0] == "jge"
       and at(X1, 0x6F6F4BA3) == ("call", "0x6f6ec990") and at(X1, 0x6F6F4BB2) == ("mov", "ecx, dword ptr [eax + edx*4 + 4]")
       and at(X1, 0x6F6F4BB8) == ("call", "dword ptr [eax + 8]") and at(X1, 0x6F6F4BBF) == ("inc", "dword ptr [esi + 8]")
       and at(X0, 0x6F6FEB23) == ("call", "0x6f6ec9b0") and at(X0, 0x6F6FEB32) == ("mov", "ecx, dword ptr [eax + edx*4]")
       and at(X0, 0x6F6FEB37) == ("call", "dword ptr [eax + 4]") and at(X0, 0x6F6FEB3E) == ("dec", "dword ptr [esi + 8]"))
check("D4.predicates_executors", ok4,
      "谓词与执行体全形＝FUN_6f6ec990 " + bc(SEQ_CANREDO) + "＝**CanRedo**（条目数≠0∧0≤[游标]+1<[条目数]）／"
      "FUN_6f6ec9b0 " + bc(SEQ_CANUNDO) + "＝**CanUndo**（条目数≠0∧0≤[游标]<[条目数]）／FUN_6f6f4ba0 "
      + bc(SEQ_REDO_EXEC) + "＝**Redo 执行体**（CanRedo→条目＝items[游标+1]→`call [eax+8]`（vt slot2＝Redo）"
      " 返非零则游标++）／FUN_6f6feb20 " + bc(SEQ_UNDO_EXEC) + "＝**Undo 执行体**（CanUndo→条目＝items[游标]→"
      "`call [eax+4]`（vt slot1＝Undo）返非零则游标--）＝印证 undo 列表对象域 {+4 条目数,+8 游标,+0x14 条目数组}"
      "（增补四十五 B1）＝条目虚槽 slot1 Undo／slot2 Redo／slot4 GetType")

# ---------- D5 RTTI：CUndoable／CUndoableGroup ----------
VT_A, VT_B = 0x6FA56CB8, 0x6FA56CD4
colA, colB = u32(VT_A - 4), u32(VT_B - 4)
_, _, _, tdA, chdA, _ = struct.unpack_from("<IIIIII", rb(colA, 24))
_, _, _, tdB, chdB, _ = struct.unpack_from("<IIIIII", rb(colB, 24))
_, _, nbaseB, arrB = struct.unpack_from("<IIII", rb(chdB, 16))
bcdB1 = u32(arrB + 4)
slotsA = [u32(VT_A + 4 * i) for i in range(6)]
slotsB = [u32(VT_B + 4 * i) for i in range(6)]
sA1 = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(slotsA[1], 6), slotsA[1])}
sB1 = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(slotsB[1], 0x30), slotsB[1])}
sB2 = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(slotsB[2], 0x32), slotsB[2])}
sB4 = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(slotsB[4], 0x2D), slotsB[4])}
vtA_writes = [sva + i for i in range(len(raw) - 4) if struct.unpack_from("<I", raw, i)[0] == VT_A]
ok5 = (cstr(tdA + 8, 64) == b".?AVCUndoable@@" and cstr(tdB + 8, 64) == b".?AVCUndoableGroup@@"
       and nbaseB == 2 and u32(bcdB1) == tdA
       and slotsA == [0x6F6EB570, 0x6F6FEAE0, 0x6F6F4B50, 0x6F6EFDB0, 0x6F6EE480, 0x6F6F16B0]
       and slotsB == [0x6F6EB5A0, 0x6F6FEAF0, 0x6F6F4B60, 0x6F6EFDC0, 0x6F6EE490, 0x6F6F16C0]
       and rb(slotsA[1], 6) == b"\xb8\x01\x00\x00\x00\xc3" and rb(slotsA[2], 6) == b"\xb8\x01\x00\x00\x00\xc3"
       and rb(slotsA[4], 4) == b"\x83\xc8\xff\xc3"
       and sA1.get(slotsA[1]) == ("mov", "eax, 1")
       and any(v == ("call", "dword ptr [eax + 4]") for v in sB1.values())
       and any(v == ("call", "dword ptr [eax + 8]") for v in sB2.values())
       and any(v == ("call", "dword ptr [eax + 0x10]") for v in sB4.values())
       and len(vtA_writes) == 11)
check("D5.rtti", ok5,
      "**RTTI 定名**＝条目基类虚表 0x6fa56cb8＝COL 0x%x→'.?AVCUndoable@@'〔slot0 0x%x／slot1(+4) Undo 缺省"
      " `mov eax,1; ret`／slot2(+8) Redo 缺省 `mov eax,1; ret`／slot3 0x%x／slot4(+0x10) GetType 缺省 `or eax,-1; ret`"
      "（=类型码 -1>0x35→跳表默认臂空返→WESTRING_UNKNOWN 回退·与增补四十五 B/C 自洽）／slot5 0x%x〕＝"
      "0x6fa56cd4＝COL 0x%x→'.?AVCUndoableGroup@@'（基类表含 CUndoable＝派生类）〔slot1 Undo 覆写 0x%x＝对"
      " [this+0xc] 数组 [this+8] 条自尾向首逐条 `call [eax+4]`／slot2 Redo 覆写 0x%x＝自首向尾逐条 `call [eax+8]`／"
      "slot4 GetType 覆写 0x%x＝经子条目 `call [eax+0x10]` 取型（条目选取规则未读·own-body 沿留）〕＝CUndoable 虚表 .text 写入站 n=" % (colA, slotsA[0], slotsA[3], slotsA[5], colB, slotsB[1], slotsB[2], slotsB[4])
      + str(len(vtA_writes)) + "（派生类 ctor 设基虚表＝CUndoable 族对象在带外被构造·其宿主可达性不在本刀裁定）")

# ---------- D6 可达性通道 ----------
HOSTS = [(0x6F6EEB30, 0x6F6EEBC6), (0x6F6EECC0, 0x6F6EED55)]
SMALL = [(0x6F6EC990, 0x6F6EC9AC), (0x6F6EC9B0, 0x6F6EC9CB), (0x6F6F4BA0, 0x6F6F4BC4), (0x6F6FEB20, 0x6F6FEB43)]
R179_REPORT = (0x6F6EE1F0, 0x6F6EE2EF)
DEAD = HOSTS + SMALL + [R179_REPORT]


def all_in(sites):
    return all(any(a <= x < b for a, b in DEAD) for x in sites)


cS = {t: chans(t) for t, _ in SMALL}
cH = {t: chans(t) for t, _ in HOSTS}
cT = chans(0x6F6FEB50)
e8_canredo, e8_canundo = e8_sites(0x6F6EC990), e8_sites(0x6F6EC9B0)
e8_types = e8_sites(0x6F6FEB50)
ok6 = (all(zero(c) for c in cH.values())
       and all(cS[t]["e9"] == [] and cS[t]["push"] == [] and cS[t]["lit"] == [] and cS[t]["rva"] == [] for t, _ in SMALL)
       and e8_canredo == [0x6F6EEB66, 0x6F6F4BA3] and e8_canundo == [0x6F6EECF6, 0x6F6FEB23]
       and all_in(e8_canredo) and all_in(e8_canundo)
       and e8_types == [0x6F6EE269, 0x6F6EEB8B, 0x6F6EED1A] and all_in(e8_types)
       and zero(cT | {"e8": []})
       and rb(0x6F6EEB2D, 2) == b"\xcc\xcc" and rb(0x6F6EECBA, 2) == b"\xcc\xcc"
       and rb(0x6F6EC98C, 2) == b"\xcc\xcc" and rb(0x6F6EC9AC, 2) == b"\xcc\xcc"
       and rb(0x6F6F4B92, 2) == b"\xcc\xcc" and rb(0x6F6FEB1F, 1) == b"\xcc")
check("D6.reachability", ok6,
      "**可达性**（逐体 E8 直呼／E9 尾跳／push-imm32／全文件六节 literal／RVA 形 literal·入口前 int3 填充）＝"
      "两宿主 FUN_6f6eeb30／FUN_6f6eecc0 全零＝执行体 FUN_6f6f4ba0／FUN_6f6feb20 全零＝谓词 FUN_6f6ec990 "
      "E8 恰 2 " + hl(e8_canredo) + "／FUN_6f6ec9b0 E8 恰 2 " + hl(e8_canundo) + "（各一站在本刀文本体·一站在执行体·"
      "全落死码体·其余通道零）＝FUN_6f6feb50 E8 恰 3 " + hl(e8_types) + "（R179 报表体＋本刀两文本体＝全落死码体）"
      "·其余通道零⇒**三 caller 全死码**＝二进制级通道 5 _RDATA／6 LoadConfig／7 导出表／9 TLS 引增补四十三 D2"
      "同钉（Game.dll 哈希门 S0）")

# ---------- D7 裁定 ----------
add_bytes = sum(b - a for a, b in HOSTS + SMALL) + (0x6F6FF040 - 0x6F6FEB50)
ok7 = add_bytes == 1689 and 1173 + add_bytes == 2862
check("D7.verdict", ok6 and ok7,
      "**裁定**＝R179 沿留②闭合：FUN_6f6feb50 余二站宿主＝Redo/Undo 菜单项文本体一对＝十通道穷尽零引用＝"
      "**死码定谳（静态面）**；连带＝CanRedo/CanUndo 谓词与 Redo/Undo 执行体四体＝仅被死码体调用且零引用＝"
      "死码；FUN_6f6feb50（[0x6f6feb50,0x6f6ff040) 1264B＝码 1048B＋跳表 216B）＝三 caller 全死码⇒死码⇒"
      "**死码带自增补四十五十体 1173B 扩为十七体 " + str(1173 + add_bytes) + "B（本刀 +" + str(add_bytes) + "B）**"
      "＝界＝本定谳只限带内各体；CUndoable 族对象在带外被构造（虚表写入站 11）＝整个 Undo 框架不据此判死＝"
      "声明性盲区同增补四十三 D3")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f6feb50 54 臂码表＝增补四十五 C 节；FUN_6f700320＝E-0281 定谳F；Storm!503＝E-0281 既档序号")
emit("  undo 列表对象域 {+4 条目数,+8 游标,+0x14 条目数组}＝增补四十五 B1 经谓词/执行体/文本体三面印证")
emit("  条目类＝CUndoable（基）／CUndoableGroup（派生）＝RTTI 直读；undo 列表对象自身类名沿留（非虚调用·无 RTTI 锚）")
emit("  沿留＝CUndoable 族带外构造站 11 处宿主可达性（按需·非本带）／R179 沿留①③④⑤⑥ 原样（SKIRT22 面·Storm!264·待桥件）")
emit("  本刀新增按需＝vtA slot3/slot5（0x6f6efdb0／0x6f6f16b0）与 CUndoableGroup slot3/slot5 own-body")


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
