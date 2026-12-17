# -*- coding: utf-8 -*-
"""RENDER-SKIRT23-EV 续棒二探针（render worldrender 线·R177 沿留①）：FUN_6f6ee1f0 own-body 全形＝
Undo 列表调试打印体＋R176/R177「456B/134 条」extent 二体粘连勘正＋类型码→WESTRING_UNDO_* 名跳表体
（FUN_6f6feb50·54 臂）机械读表＋邻体 0x6f6ee2f0（0x150 字节对象堆复制体·分配标签 CRegion.cpp:0x478）
全形。

用法：
  python -I evidence/parsers/probe_render_skirt23b_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt23b_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt23b_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝FUN_6f6ee1f0 own-body 分析面全库零在档〔R176 增补四十二 C1 与 R177 增补四十三 D1 仅体级
extent＋路由站引用〕；FUN_6f6feb50／0x6f6ee2f0／'Undo List' 串零在档＝空洞＝本刀补钉。零 REA job
〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉
判读、零 unicorn/执行台；只读盘面 Game.dll。）

定谳预览：
  ① 二体粘连勘正＝R176/R177 所钉 [0x6f6ee1f0,0x6f6ee3b8) 456B/134 条实为两函数：FUN_6f6ee1f0
     [0x6f6ee1f0,0x6f6ee2ef) 255B/77 条（裸 ret @0x6f6ee2ee）＋1 int3 填充＋0x6f6ee2f0
     [0x6f6ee2f0,0x6f6ee3b8) 200B/56 条（SEH 帧·ret 4）；并体的「134 条」含该填充 int3。
  ② FUN_6f6ee1f0＝**Undo 列表调试打印体**（thiscall ecx=undo 列表对象 {+4 条目数,+8 撤销游标,
     +0x14 条目指针数组}）：'Undo List (%d items)'→分隔线→逐条目 '%3d: %s%s'（名＝条目 vt slot4
     类型码→FUN_6f6feb50→WESTRING_UNDO_*；空名回退 WESTRING_UNKNOWN；游标条目缀 ' <-- NEXT UNDO'）
     →分隔线；四站路由 mode 0（日志）文件名空。
  ③ FUN_6f6feb50＝类型码 0..0x35 → WESTRING_UNDO_* 名跳表体（54 臂·臂长 19B 同形·默认臂空返）。
  ④ 邻体 0x6f6ee2f0＝0x150 字节对象堆复制体（Storm!401(0x150,'…\\WorldEdit\\CRegion.cpp',0x478,0)
     →ctor FUN_6f6e92b0→成员拷贝→ret 4）；独占 callee 三体。
  ⑤ 通道：两体逐通道全零＝死码带成员（R177 九体 1174B 勘正＝九体 973B＋邻体 200B＝十体 1173B）。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt23b-ev.txt")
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


def body(st, en):
    """[st,en) 线性反汇编 → [(addr,(mnem,op))]；越界尾指令剔除（右界按 size 算术闭合）。"""
    out = []
    for x in md.disasm(rb(st, en - st), st):
        if x.address + x.size > en:
            break
        out.append((x.address, (x.mnemonic, x.op_str)))
    return out


def seq_end(seq):
    """体右界＝末条地址＋末条长度。"""
    x = next(md.disasm(rb(seq[-1][0], 8), seq[-1][0]))
    return x.address + x.size


def seq_ok(seq):
    """全形对拍：[首条地址, 右界) 线性反汇编结果与期望表逐条全等。"""
    return body(seq[0][0], seq_end(seq)) == seq


def bc(seq):
    """<字节数>B/<条数> 条（叙述值由期望表导出）。"""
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


def thunk_slot(t):
    x = next(md.disasm(rb(t, 6), t))
    assert x.mnemonic == "jmp" and x.op_str.startswith("dword ptr [") and x.bytes[0] == 0xFF
    return int(x.op_str[len("dword ptr ["):-1], 16)


def storm_ord(t):
    """ff 25 跳板 → IAT 槽 → (DLL 名, 序号, 槽)；lookup 高位旗 0x80000000＝按序号导入。"""
    slot = thunk_slot(t)
    nm, v = OWNERS[slot]
    return nm, (v & 0x7FFFFFFF) if v & 0x80000000 else None, slot


SEQ_A_6EE1F0 = [
    (0x6F6EE1F0, ('push', 'ebp')),
    (0x6F6EE1F1, ('mov', 'ebp, esp')),
    (0x6F6EE1F3, ('sub', 'esp, 0x20c')),
    (0x6F6EE1F9, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F6EE1FE, ('xor', 'eax, ebp')),
    (0x6F6EE200, ('mov', 'dword ptr [ebp - 4], eax')),
    (0x6F6EE203, ('push', 'esi')),
    (0x6F6EE204, ('push', 'edi')),
    (0x6F6EE205, ('mov', 'edi, ecx')),
    (0x6F6EE207, ('lea', 'eax, [ebp - 0x20c]')),
    (0x6F6EE20D, ('push', 'dword ptr [edi + 4]')),
    (0x6F6EE210, ('push', '0x6fa58074')),
    (0x6F6EE215, ('push', '0x104')),
    (0x6F6EE21A, ('push', 'eax')),
    (0x6F6EE21B, ('call', '0x6f1205d4')),
    (0x6F6EE220, ('add', 'esp, 0x10')),
    (0x6F6EE223, ('lea', 'ecx, [ebp - 0x20c]')),
    (0x6F6EE229, ('xor', 'edx, edx')),
    (0x6F6EE22B, ('push', '0')),
    (0x6F6EE22D, ('call', '0x6f702560')),
    (0x6F6EE232, ('push', '0')),
    (0x6F6EE234, ('xor', 'edx, edx')),
    (0x6F6EE236, ('mov', 'ecx, 0x6fa5808c')),
    (0x6F6EE23B, ('call', '0x6f702560')),
    (0x6F6EE240, ('xor', 'esi, esi')),
    (0x6F6EE242, ('cmp', 'dword ptr [edi + 4], esi')),
    (0x6F6EE245, ('jle', '0x6f6ee2d1')),
    (0x6F6EE24B, ('push', 'ebx')),
    (0x6F6EE24C, ('mov', 'ebx, 0x6f950d90')),
    (0x6F6EE251, ('mov', 'eax, dword ptr [edi + 0x14]')),
    (0x6F6EE254, ('mov', 'ecx, dword ptr [eax + esi*4]')),
    (0x6F6EE257, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F6EE259, ('call', 'dword ptr [eax + 0x10]')),
    (0x6F6EE25C, ('push', '0x104')),
    (0x6F6EE261, ('lea', 'edx, [ebp - 0x108]')),
    (0x6F6EE267, ('mov', 'ecx, eax')),
    (0x6F6EE269, ('call', '0x6f6feb50')),
    (0x6F6EE26E, ('cmp', 'byte ptr [ebp - 0x108], 0')),
    (0x6F6EE275, ('jne', '0x6f6ee28e')),
    (0x6F6EE277, ('push', '0')),
    (0x6F6EE279, ('push', '0x104')),
    (0x6F6EE27E, ('lea', 'edx, [ebp - 0x108]')),
    (0x6F6EE284, ('mov', 'ecx, 0x6fa52180')),
    (0x6F6EE289, ('call', '0x6f700320')),
    (0x6F6EE28E, ('cmp', 'esi, dword ptr [edi + 8]')),
    (0x6F6EE291, ('mov', 'eax, 0x6fa580ac')),
    (0x6F6EE296, ('cmovne', 'eax, ebx')),
    (0x6F6EE299, ('push', 'eax')),
    (0x6F6EE29A, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F6EE2A0, ('push', 'eax')),
    (0x6F6EE2A1, ('push', 'esi')),
    (0x6F6EE2A2, ('push', '0x6fa580bc')),
    (0x6F6EE2A7, ('lea', 'eax, [ebp - 0x20c]')),
    (0x6F6EE2AD, ('push', '0x104')),
    (0x6F6EE2B2, ('push', 'eax')),
    (0x6F6EE2B3, ('call', '0x6f1205d4')),
    (0x6F6EE2B8, ('add', 'esp, 0x18')),
    (0x6F6EE2BB, ('lea', 'ecx, [ebp - 0x20c]')),
    (0x6F6EE2C1, ('xor', 'edx, edx')),
    (0x6F6EE2C3, ('push', '0')),
    (0x6F6EE2C5, ('call', '0x6f702560')),
    (0x6F6EE2CA, ('inc', 'esi')),
    (0x6F6EE2CB, ('cmp', 'esi, dword ptr [edi + 4]')),
    (0x6F6EE2CE, ('jl', '0x6f6ee251')),
    (0x6F6EE2D0, ('pop', 'ebx')),
    (0x6F6EE2D1, ('push', '0')),
    (0x6F6EE2D3, ('xor', 'edx, edx')),
    (0x6F6EE2D5, ('mov', 'ecx, 0x6fa5808c')),
    (0x6F6EE2DA, ('call', '0x6f702560')),
    (0x6F6EE2DF, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F6EE2E2, ('pop', 'edi')),
    (0x6F6EE2E3, ('xor', 'ecx, ebp')),
    (0x6F6EE2E5, ('pop', 'esi')),
    (0x6F6EE2E6, ('call', '0x6f771125')),
    (0x6F6EE2EB, ('mov', 'esp, ebp')),
    (0x6F6EE2ED, ('pop', 'ebp')),
    (0x6F6EE2EE, ('ret', '')),
]

SEQ_B_6EE2F0 = [
    (0x6F6EE2F0, ('push', 'ebp')),
    (0x6F6EE2F1, ('mov', 'ebp, esp')),
    (0x6F6EE2F3, ('push', '-1')),
    (0x6F6EE2F5, ('push', '0x6f9316d1')),
    (0x6F6EE2FA, ('mov', 'eax, dword ptr fs:[0]')),
    (0x6F6EE300, ('push', 'eax')),
    (0x6F6EE301, ('sub', 'esp, 8')),
    (0x6F6EE304, ('push', 'esi')),
    (0x6F6EE305, ('push', 'edi')),
    (0x6F6EE306, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F6EE30B, ('xor', 'eax, ebp')),
    (0x6F6EE30D, ('push', 'eax')),
    (0x6F6EE30E, ('lea', 'eax, [ebp - 0xc]')),
    (0x6F6EE311, ('mov', 'dword ptr fs:[0], eax')),
    (0x6F6EE317, ('mov', 'edi, ecx')),
    (0x6F6EE319, ('push', '0')),
    (0x6F6EE31B, ('push', '0x478')),
    (0x6F6EE320, ('push', '0x6fa57ff8')),
    (0x6F6EE325, ('push', '0x150')),
    (0x6F6EE32A, ('call', '0x6f120628')),
    (0x6F6EE32F, ('mov', 'dword ptr [ebp - 0x10], eax')),
    (0x6F6EE332, ('mov', 'dword ptr [ebp - 0x14], eax')),
    (0x6F6EE335, ('mov', 'dword ptr [ebp - 4], 0')),
    (0x6F6EE33C, ('test', 'eax, eax')),
    (0x6F6EE33E, ('je', '0x6f6ee34b')),
    (0x6F6EE340, ('mov', 'ecx, eax')),
    (0x6F6EE342, ('call', '0x6f6e92b0')),
    (0x6F6EE347, ('mov', 'esi, eax')),
    (0x6F6EE349, ('jmp', '0x6f6ee34d')),
    (0x6F6EE34B, ('xor', 'esi, esi')),
    (0x6F6EE34D, ('movdqu', 'xmm0, xmmword ptr [edi + 0x84]')),
    (0x6F6EE355, ('mov', 'ecx, esi')),
    (0x6F6EE357, ('mov', 'dword ptr [ebp - 4], 0xffffffff')),
    (0x6F6EE35E, ('movdqu', 'xmmword ptr [esi + 0x84], xmm0')),
    (0x6F6EE366, ('mov', 'eax, dword ptr [edi + 0x94]')),
    (0x6F6EE36C, ('mov', 'dword ptr [esi + 0x94], eax')),
    (0x6F6EE372, ('lea', 'eax, [edi + 4]')),
    (0x6F6EE375, ('push', 'eax')),
    (0x6F6EE376, ('call', '0x6f6fd8d0')),
    (0x6F6EE37B, ('push', 'dword ptr [ebp + 8]')),
    (0x6F6EE37E, ('mov', 'eax, dword ptr [edi + 0xac]')),
    (0x6F6EE384, ('mov', 'ecx, esi')),
    (0x6F6EE386, ('mov', 'dword ptr [esi + 0xac], eax')),
    (0x6F6EE38C, ('push', 'dword ptr [edi + 0xdc]')),
    (0x6F6EE392, ('call', '0x6f6fd950')),
    (0x6F6EE397, ('mov', 'eax, dword ptr [edi + 0x14c]')),
    (0x6F6EE39D, ('mov', 'dword ptr [esi + 0x14c], eax')),
    (0x6F6EE3A3, ('mov', 'eax, esi')),
    (0x6F6EE3A5, ('mov', 'ecx, dword ptr [ebp - 0xc]')),
    (0x6F6EE3A8, ('mov', 'dword ptr fs:[0], ecx')),
    (0x6F6EE3AF, ('pop', 'ecx')),
    (0x6F6EE3B0, ('pop', 'edi')),
    (0x6F6EE3B1, ('pop', 'esi')),
    (0x6F6EE3B2, ('mov', 'esp, ebp')),
    (0x6F6EE3B4, ('pop', 'ebp')),
    (0x6F6EE3B5, ('ret', '4')),
]

ARM_KEYS = [
    (0x6FA56678, b'WESTRING_UNDO_TERRAIN_BRUSH'),
    (0x6FA56694, b'WESTRING_UNDO_TERRAIN_FLIP'),
    (0x6FA566B0, b'WESTRING_UNDO_TERRAIN_ROTATE'),
    (0x6FA566D0, b'WESTRING_UNDO_PASTE_TERRAIN'),
    (0x6FA566EC, b'WESTRING_UNDO_ADD_UNIT'),
    (0x6FA56704, b'WESTRING_UNDO_ADD_DOODAD'),
    (0x6FA56720, b'WESTRING_UNDO_ADD_REGION'),
    (0x6FA5673C, b'WESTRING_UNDO_ADD_CAMERA'),
    (0x6FA56758, b'WESTRING_UNDO_DELETE_UNIT'),
    (0x6FA56774, b'WESTRING_UNDO_DELETE_DOODAD'),
    (0x6FA56790, b'WESTRING_UNDO_DELETE_REGION'),
    (0x6FA567AC, b'WESTRING_UNDO_DELETE_CAMERA'),
    (0x6FA567C8, b'WESTRING_UNDO_PASTE_UNIT'),
    (0x6FA567E4, b'WESTRING_UNDO_PASTE_DOODAD'),
    (0x6FA56800, b'WESTRING_UNDO_PASTE_REGION'),
    (0x6FA5681C, b'WESTRING_UNDO_PASTE_CAMERA'),
    (0x6FA56838, b'WESTRING_UNDO_MODIFY_UNIT'),
    (0x6FA56854, b'WESTRING_UNDO_MODIFY_DOODAD'),
    (0x6FA56870, b'WESTRING_UNDO_MODIFY_REGION'),
    (0x6FA5688C, b'WESTRING_UNDO_MODIFY_CAMERA'),
    (0x6FA568A8, b'WESTRING_UNDO_TRANSLATE_UNIT'),
    (0x6FA568C8, b'WESTRING_UNDO_TRANSLATE_DOODAD'),
    (0x6FA568E8, b'WESTRING_UNDO_ROTATE_UNIT'),
    (0x6FA56904, b'WESTRING_UNDO_ROTATE_DOODAD'),
    (0x6FA56920, b'WESTRING_UNDO_SCALE_DOODAD'),
    (0x6FA5693C, b'WESTRING_UNDO_MODIFY_TILESET'),
    (0x6FA5695C, b'WESTRING_UNDO_ADJUSTCLIFFLEVELS'),
    (0x6FA5697C, b'WESTRING_UNDO_REPLACE_CLIFFTYPE'),
    (0x6FA5699C, b'WESTRING_UNDO_REPLACE_TILES'),
    (0x6FA569B8, b'WESTRING_UNDO_REPLACE_DOODADS'),
    (0x6FA569D8, b'WESTRING_UNDO_REPLACE_UNITS'),
    (0x6FA569F4, b'WESTRING_UNDO_ADD_TRIGGER'),
    (0x6FA56A10, b'WESTRING_UNDO_ADD_CATEGORY'),
    (0x6FA56A2C, b'WESTRING_UNDO_ADD_FUNCTION'),
    (0x6FA56A48, b'WESTRING_UNDO_DELETE_TRIGGER'),
    (0x6FA56A68, b'WESTRING_UNDO_DELETE_CATEGORY'),
    (0x6FA56A88, b'WESTRING_UNDO_DELETE_FUNCTION'),
    (0x6FA56AA8, b'WESTRING_UNDO_DELETE_VARIABLE'),
    (0x6FA56AC8, b'WESTRING_UNDO_PASTE_TRIGGER'),
    (0x6FA56AE4, b'WESTRING_UNDO_PASTE_CATEGORY'),
    (0x6FA56B04, b'WESTRING_UNDO_PASTE_FUNCTION'),
    (0x6FA56B24, b'WESTRING_UNDO_MOVE_TRIGGER'),
    (0x6FA56B40, b'WESTRING_UNDO_MOVE_CATEGORY'),
    (0x6FA56B5C, b'WESTRING_UNDO_MOVE_FUNCTION'),
    (0x6FA56B78, b'WESTRING_UNDO_MODIFY_TRIGGER'),
    (0x6FA56B98, b'WESTRING_UNDO_MODIFY_CATEGORY'),
    (0x6FA56BB8, b'WESTRING_UNDO_MODIFY_FUNCTION'),
    (0x6FA56BD8, b'WESTRING_UNDO_MODIFY_VARIABLES'),
    (0x6FA56BF8, b'WESTRING_UNDO_RENAME_VARIABLE'),
    (0x6FA56C18, b'WESTRING_UNDO_CONVERT_TRIGGER'),
    (0x6FA56C38, b'WESTRING_UNDO_VARIABLE_ADD'),
    (0x6FA56C54, b'WESTRING_UNDO_VARIABLE_MODIFY'),
    (0x6FA56C74, b'WESTRING_UNDO_VARIABLE_DELETE'),
    (0x6FA56C94, b'WESTRING_UNDO_VARIABLE_PASTE'),
]

# ---------- D1 二体粘连勘正（R176 增补四十二 C1／R177 增补四十三 D1 的 456B/134 条） ----------
SA, EA = 0x6F6EE1F0, 0x6F6EE2EF
SB, EB = 0x6F6EE2F0, 0x6F6EE3B8
lump = body(SA, EB)
ok1 = (SEQ_A_6EE1F0[0][0] == SA and seq_end(SEQ_A_6EE1F0) == EA and SEQ_B_6EE2F0[0][0] == SB
       and seq_end(SEQ_B_6EE2F0) == EB
       and rb(SA, 3) == b"\x55\x8b\xec" and rb(0x6F6EE1F3, 6) == b"\x81\xec\x0c\x02\x00\x00"
       and rb(0x6F6EE1F9, 5) == b"\xa1\x74\xa7\xb6\x6f"
       and SEQ_A_6EE1F0[-1] == (0x6F6EE2EE, ("ret", "")) and rb(EA, 1) == b"\xcc"
       and rb(SB, 5) == b"\x55\x8b\xec\x6a\xff" and rb(0x6F6EE2F5, 5) == b"\x68\xd1\x16\x93\x6f"
       and SEQ_B_6EE2F0[-1] == (0x6F6EE3B5, ("ret", "4")) and rb(EB, 8) == b"\xcc" * 8
       and rb(0x6F6EE3C0, 4) == b"\x8b\x41\x10\xc3" and rb(0x6F6EE3C4, 2) == b"\xcc\xcc"
       and rb(SA - 8, 8) == b"\xcc" * 8
       and len(lump) == 134 and lump[:77] == SEQ_A_6EE1F0 and lump[77] == (EA, ("int3", ""))
       and lump[78:] == SEQ_B_6EE2F0)
check("D1.split.extent", ok1,
      "**二体粘连勘正**＝R176 增补四十二 C1／R177 增补四十三 D1 所钉「FUN_6f6ee1f0 [0x6f6ee1f0,"
      "0x6f6ee3b8) 456B/134 条·ret 4」实为两函数：FUN_6f6ee1f0＝[0x6f6ee1f0,0x6f6ee2ef) "
      + bc(SEQ_A_6EE1F0) + "·`55 8b ec`＋`sub esp,0x20c`＋cookie 0x6fb6a774 SEH 形·**裸 ret** @0x6f6ee2ee"
      "（零栈参）→填充 **1 int3**（0x6f6ee2ef·16 字节对齐）→0x6f6ee2f0＝[0x6f6ee2f0,0x6f6ee3b8) "
      + bc(SEQ_B_6EE2F0) + "·`55 8b ec 6a ff`（push ebp/mov ebp,esp/push -1＝SEH 帧序言）·ret 4 @0x6f6ee3b5"
      "·尾 8 int3→0x6f6ee3c0（`mov eax,[ecx+0x10]`／ret 4B getter）＝并体线性反汇编 134 行＝77 真指令＋"
      "1 填充 int3＋56 真指令（R176「134 条」含该 int3）＝R176 四路由站 0x6f6ee22d/23b/2c5/2da 全落真身")

# ---------- D2 FUN_6f6ee1f0 own-body ----------
A = SEQ_A_6EE1F0
ok2 = (seq_ok(A) and at(A, 0x6F6EE205)[1] == "edi, ecx" and at(A, 0x6F6EE20D) == ("push", "dword ptr [edi + 4]")
       and at(A, 0x6F6EE210)[1] == "0x6fa58074" and at(A, 0x6F6EE21B) == ("call", "0x6f1205d4")
       and at(A, 0x6F6EE229) == ("xor", "edx, edx") and at(A, 0x6F6EE22B) == ("push", "0")
       and at(A, 0x6F6EE22D) == ("call", "0x6f702560") and at(A, 0x6F6EE236)[1] == "ecx, 0x6fa5808c"
       and at(A, 0x6F6EE23B) == ("call", "0x6f702560")
       and at(A, 0x6F6EE242) == ("cmp", "dword ptr [edi + 4], esi") and at(A, 0x6F6EE245)[0] == "jle"
       and at(A, 0x6F6EE24C) == ("mov", "ebx, 0x6f950d90")
       and at(A, 0x6F6EE251) == ("mov", "eax, dword ptr [edi + 0x14]") and at(A, 0x6F6EE254)[1] == "ecx, dword ptr [eax + esi*4]"
       and at(A, 0x6F6EE257) == ("mov", "eax, dword ptr [ecx]") and at(A, 0x6F6EE259) == ("call", "dword ptr [eax + 0x10]")
       and at(A, 0x6F6EE25C) == ("push", "0x104") and at(A, 0x6F6EE261)[1] == "edx, [ebp - 0x108]"
       and at(A, 0x6F6EE267) == ("mov", "ecx, eax") and at(A, 0x6F6EE269) == ("call", "0x6f6feb50")
       and at(A, 0x6F6EE26E) == ("cmp", "byte ptr [ebp - 0x108], 0")
       and at(A, 0x6F6EE284) == ("mov", "ecx, 0x6fa52180") and at(A, 0x6F6EE289) == ("call", "0x6f700320")
       and at(A, 0x6F6EE28E) == ("cmp", "esi, dword ptr [edi + 8]") and at(A, 0x6F6EE291)[1] == "eax, 0x6fa580ac"
       and at(A, 0x6F6EE296) == ("cmovne", "eax, ebx") and at(A, 0x6F6EE2A2)[1] == "0x6fa580bc"
       and at(A, 0x6F6EE2B3) == ("call", "0x6f1205d4") and at(A, 0x6F6EE2B8) == ("add", "esp, 0x18")
       and at(A, 0x6F6EE2C5) == ("call", "0x6f702560") and at(A, 0x6F6EE2CE)[0] == "jl"
       and at(A, 0x6F6EE2DA) == ("call", "0x6f702560") and at(A, 0x6F6EE2E6) == ("call", "0x6f771125"))
check("D2.fun6f6ee1f0.seq", ok2,
      "own-body " + bc(SEQ_A_6EE1F0) + " 逐句全形＝**Undo 列表调试打印体**＝thiscall (ecx=undo 列表对象"
      "·零栈参·裸 ret)＝edi=ecx→标题 Storm!578(buf,0x104,'Undo List (%d items)' 0x6fa58074,[edi+4] 条目数)"
      "→路由 @0x6f6ee22d（mode 0＝xor edx,edx 日志通道·文件名空 push 0）→分隔线 '------…' 0x6fa5808c 路由"
      " @0x6f6ee23b→esi=0·cmp [edi+4],esi·jle 跳环→push ebx／ebx=''（0x6f950d90）→**条目环** {eax=[edi+0x14]"
      " 条目指针数组→ecx=[eax+esi*4] 条目对象→eax=[ecx] 虚表→**call [eax+0x10]（vt slot4）＝类型码**→push 0x104"
      "／lea edx,[ebp-0x108]／ecx=eax→call FUN_6f6feb50（类型码→WESTRING_UNDO_* 名跳表体·D4）→名空"
      "（buf[0]==0）则 FUN_6f700320('WESTRING_UNKNOWN' 0x6fa52180,buf,0x104,0) 回退→cmp esi,[edi+8] 撤销游标"
      "／eax=' <-- NEXT UNDO' 0x6fa580ac／cmovne eax,ebx（非游标条目缀空串）→Storm!578(buf,0x104,'%3d: %s%s' "
      "0x6fa580bc,esi,名,缀)→add esp,0x18→路由 @0x6f6ee2c5→inc esi／cmp esi,[edi+4]／jl 回环→pop ebx}→"
      "分隔线路由 @0x6f6ee2da→cookie 校验→ret＝**对象域** {+4 条目数,+8 撤销游标,+0x14 条目指针数组"
      "（元素＝带虚表对象·slot4 返回类型码）}")

# ---------- D3 串带直读 ----------
STRS = [
    (0x6FA58074, b"Undo List (%d items)"),
    (0x6FA5808C, b"-----------------------------"),
    (0x6FA580AC, b" <-- NEXT UNDO"),
    (0x6FA580BC, b"%3d: %s%s"),
    (0x6FA52180, b"WESTRING_UNKNOWN"),
    (0x6FA57FF8, b"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/CRegion.cpp"),
]
ok3 = [(a, cstr(a, 160)) for a, _ in STRS] == STRS
check("D3.strings", ok3,
      "串带直读＝'Undo List (%d items)' 0x6fa58074／'-----------------------------' 0x6fa5808c（29 连字符）／"
      "' <-- NEXT UNDO' 0x6fa580ac／'%3d: %s%s' 0x6fa580bc／'WESTRING_UNKNOWN' 0x6fa52180（E-0281 既档键）＋"
      "分配点路径标签 'D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\WorldEdit/CRegion.cpp' "
      "0x6fa57ff8（WorldEdit 源树·WEU 命名域印证）")

# ---------- D4 类型码→名跳表体 FUN_6f6feb50＋键读值 FUN_6f700320 ----------
ARMS = [body(0x6F6FEB66 + 19 * i, 0x6F6FEB66 + 19 * i + 19) for i in range(0x36)]
exp_arms = [[(0x6F6FEB66 + 19 * i, ("push", "0")), (0x6F6FEB66 + 19 * i + 2, ("push", "dword ptr [ebp + 8]")),
             (0x6F6FEB66 + 19 * i + 5, ("mov", "ecx, " + hex(k))), (0x6F6FEB66 + 19 * i + 10, ("call", "0x6f700320")),
             (0x6F6FEB66 + 19 * i + 15, ("pop", "ebp")), (0x6F6FEB66 + 19 * i + 16, ("ret", "4"))]
            for i, (k, _) in enumerate(ARM_KEYS)]
tbl = [struct.unpack_from("<I", rb(0x6F6FEF68 + 4 * i, 4))[0] for i in range(0x36)]
s_j = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(0x6F6FEB50, 0x16), 0x6F6FEB50)}
ok4 = (ARMS == exp_arms and tbl == [a[0][0] for a in ARMS] and len(ARM_KEYS) == 0x36
       and [cstr(k, 80) for k, _ in ARM_KEYS] == [n for _, n in ARM_KEYS]
       and all(n.startswith(b"WESTRING_UNDO_") for _, n in ARM_KEYS)
       and len(set(k for k, _ in ARM_KEYS)) == 0x36
       and s_j.get(0x6F6FEB53) == ("mov", "byte ptr [edx], 0") and s_j.get(0x6F6FEB56) == ("cmp", "ecx, 0x35")
       and s_j.get(0x6F6FEB59) == ("ja", "0x6f6fef64") and s_j.get(0x6F6FEB5F) == ("jmp", "dword ptr [ecx*4 + 0x6f6fef68]")
       and rb(0x6F6FEF64, 4) == b"\x5d\xc2\x04\x00" and rb(0x6F6FF040, 3) == b"\x55\x8b\xec"
       and e8_sites(0x6F6FEB50) == [0x6F6EE269, 0x6F6EEB8B, 0x6F6EED1A]
       and storm_ord(0x6F1205D4)[:2] == (b"Storm.dll", 578))
check("D4.typename_switch", ok4,
      "FUN_6f6feb50＝**Undo 动作类型码→WESTRING_UNDO_* 名跳表体**（ecx=类型码, edx=出参缓冲, 栈=容量·ret 4）"
      "＝`mov byte [edx],0`→`cmp ecx,0x35`／`ja 0x6f6fef64`（默认臂＝pop ebp／ret 4 空返→报表体回退 "
      "WESTRING_UNKNOWN）→`jmp [ecx*4+0x6f6fef68]`（跳表 54×4B [0x6f6fef68,0x6f6ff040)·目标升序＝臂址）＝"
      "54 臂同形 19B（push 0／push [ebp+8]／mov ecx,键／call FUN_6f700320／pop ebp／ret 4）＝码表 "
      + str(len(ARM_KEYS)) + " 项：" + " ".join("%02x=%s" % (i, n[len(b"WESTRING_UNDO_"):].decode()) for i, (_, n) in enumerate(ARM_KEYS))
      + "＝caller E8 恰 3 " + hl(e8_sites(0x6F6FEB50)) + "（0x6f6ee269∈本报表体·余两站宿主可达性不在本刀裁定）")
s_s = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(0x6F700320, 0x60), 0x6F700320)}
ok4b = (s_s.get(0x6F700336) == ("push", "0") and s_s.get(0x6F700338) == ("push", "dword ptr [ebp + 8]")
        and s_s.get(0x6F700342)[1] == "ecx, 0x6fa57200" and s_s.get(0x6F700347) == ("call", "0x6f7020d0")
        and s_s.get(0x6F700360)[1] == "0x6fa57214"
        and [(a, cstr(a, 48)) for a in (0x6FA57200, 0x6FA57214)] == [(0x6FA57200, b"WorldEditStrings"), (0x6FA57214, b"WESTRING_WARNING_MISSINGSTRING")]
        and len(e8_sites(0x6F700320)) > 100)
check("D4.string_lookup", ok4b,
      "FUN_6f700320＝键名→WorldEditStrings 表读值转串（E-0281 定谳F 既档·65 条 ret 8）：头段复验＝push 0／"
      "push [ebp+8]／mov ecx,0x6fa57200／call FUN_6f7020d0（键基 [0x6fa57200]='" + cstr(0x6FA57200, 48).decode()
      + "'·缺串回退 [0x6fa57214]='" + cstr(0x6FA57214, 48).decode() + "'）＝引用不重证")

# ---------- D5 邻体 0x6f6ee2f0 全形 ----------
B = SEQ_B_6EE2F0
ok5 = (seq_ok(B) and at(B, 0x6F6EE2F3) == ("push", "-1") and at(B, 0x6F6EE2F5)[1] == "0x6f9316d1"
       and at(B, 0x6F6EE2FA)[0] == "mov" and at(B, 0x6F6EE301) == ("sub", "esp, 8")
       and at(B, 0x6F6EE317)[1] == "edi, ecx"
       and at(B, 0x6F6EE319) == ("push", "0") and at(B, 0x6F6EE31B) == ("push", "0x478")
       and at(B, 0x6F6EE320)[1] == "0x6fa57ff8" and at(B, 0x6F6EE325) == ("push", "0x150")
       and at(B, 0x6F6EE32A) == ("call", "0x6f120628") and at(B, 0x6F6EE335)[1] == "dword ptr [ebp - 4], 0"
       and at(B, 0x6F6EE342) == ("call", "0x6f6e92b0") and at(B, 0x6F6EE34D)[0] == "movdqu"
       and at(B, 0x6F6EE357)[1] == "dword ptr [ebp - 4], 0xffffffff" and at(B, 0x6F6EE35E)[0] == "movdqu"
       and at(B, 0x6F6EE372)[1] == "eax, [edi + 4]" and at(B, 0x6F6EE376) == ("call", "0x6f6fd8d0")
       and at(B, 0x6F6EE37B) == ("push", "dword ptr [ebp + 8]") and at(B, 0x6F6EE38C) == ("push", "dword ptr [edi + 0xdc]")
       and at(B, 0x6F6EE392) == ("call", "0x6f6fd950") and at(B, 0x6F6EE3A8)[0] == "mov"
       and at(B, 0x6F6EE3A8)[1].startswith("dword ptr fs:[0], ")
       and storm_ord(0x6F120628)[:2] == (b"Storm.dll", 401))
check("D5.neighbor.seq", ok5,
      "邻体 0x6f6ee2f0 own-body " + bc(SEQ_B_6EE2F0) + " 逐句全形＝**0x150 字节对象堆复制体**（thiscall "
      "ecx=源对象·栈=[ebp+8] 附加参·ret 4·返 eax=新对象）＝SEH 帧序言（push -1／push 0x6f9316d1 处理器／"
      "fs:[0] 链接）→edi=ecx→Storm!401(0x150,'…\\WorldEdit\\CRegion.cpp' 0x6fa57ff8,0x478,0)（分配点标签＝"
      "源文件:行 1144·thunk 0x6f120628·E-0039/E-0046 既档序号）→[ebp-0x10]/[ebp-0x14] 存指针／[ebp-4]=0"
      "（构造前态）→非空则 ecx=新块→call FUN_6f6e92b0（ctor）→esi=新对象→movdqu [edi+0x84]→[esi+0x84]"
      "（16B）／[ebp-4]=-1（构造后态）／[esi+0x94]=[edi+0x94]／lea eax,[edi+4]→call FUN_6f6fd8d0（新 this·&源+4）"
      "／[esi+0xac]=[edi+0xac]／push [ebp+8]／push [edi+0xdc]→call FUN_6f6fd950（新 this）／"
      "[esi+0x14c]=[edi+0x14c]→eax=esi→fs:[0] 摘帧→ret 4＝类名候选 CRegion（分配点文件·未证）")

# ---------- D6 通道（两体＋邻体独占 callee 三体） ----------
def chans(t):
    return {"e8": e8_sites(t), "e9": e9_sites(t), "push": push_imm_sites(t), "lit": literal_sites(t),
            "rva": literal_sites(t - base)}


cA, cB = chans(SA), chans(SB)
ok6 = (all(cA[k] == [] and cB[k] == [] for k in cA)
       and e8_sites(0x6F6E92B0) == [0x6F6EE342] and e8_sites(0x6F6FD8D0) == [0x6F6EE376]
       and e8_sites(0x6F6FD950) == [0x6F6EE392] and e9_sites(0x6F6E92B0) == [] and e9_sites(0x6F6FD8D0) == []
       and e9_sites(0x6F6FD950) == [] and literal_sites(0x6F6E92B0) == [] and literal_sites(0x6F6FD8D0) == []
       and literal_sites(0x6F6FD950) == [])
check("D6.channels", ok6,
      "通道（逐体 E8 直呼／E9 尾跳／push-imm32／全文件六节 literal／RVA 形 literal）＝FUN_6f6ee1f0（入口）"
      "与邻体 0x6f6ee2f0（入口·本刀补扫）全零＝R177 增补四十三 D 对 FUN_6f6ee1f0 的裁定维持＋邻体入带＝邻体独占 callee 三体 FUN_6f6e92b0（ctor）／FUN_6f6fd8d0／FUN_6f6fd950"
      "＝各 E8 恰 1 且全落邻体内（0x6f6ee342/0x6f6ee376/0x6f6ee392）·E9／literal 零＝二级死码候选（站级·"
      "own-body 不在本刀）＝前置填充：FUN_6f6ee1f0 前 8 int3／邻体前 1 int3 且前体尾 ret＝均无顺落")

# ---------- D7 死码带勘正 ----------
R177_SITES = [0x6F6EE22D, 0x6F6EE23B, 0x6F6EE2C5, 0x6F6EE2DA, 0x6F70248D, 0x6F7024BB, 0x6F702534,
              0x6F705EB9, 0x6F72089C, 0x6F73116C, 0x6F73117E, 0x6F7311A1, 0x6F7312B3, 0x6F74375E]
e8r = e8_sites(0x6F702560)
ina = [x for x in e8r if SA <= x < EA]
nine = 101 + 6 + 53 + 50 + 12 + 11 + 225 + 260 + (EA - SA)
ok7 = (e8r == R177_SITES and ina == [0x6F6EE22D, 0x6F6EE23B, 0x6F6EE2C5, 0x6F6EE2DA]
       and nine == 973 and nine + (EB - SB) == 1173)
check("D7.band_correction", ok7,
      "**R177 增补四十三 D1 勘正笔**＝死码带「九体 1174B」→ FUN_6f6ee1f0 真身 " + str(EA - SA) + "B（非 456B）"
      "＝九体 " + str(nine) + "B（WEUTimer 生产/消费七体 458B＋FUN_6f702450 260B＋FUN_6f6ee1f0 " + str(EA - SA)
      + "B）＋邻体 0x6f6ee2f0 " + str(EB - SB) + "B 入带＝十体 " + str(nine + EB - SB) + "B（差 1B＝并体所含填充 "
      "int3 不计体）；FUN_6f702560 路由体 caller E8 恰 14（R177 D8 复验一致）＝带内 8 站中 FUN_6f6ee1f0 ×4 "
      + hl(ina) + " 全落勘正后真身＝死码定谳（静态面）维持·面＝WorldEdit 编辑器残留（Undo 系统＋WEUTimer "
      "框架＋文件定位报表）·还原价值降级")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f702560 路由体＝增补四十二 B（R176）＝mode 三通道；FUN_6f700320＝E-0281 定谳F 键名→WorldEditStrings 读值")
emit("  Storm!578／Storm!401＝R177 增补四十三 B3/C2 既档序号；'.?AUWEUTimer@@' 与 WEU 命名域＝WorldEdit 源树印证")
emit("  FUN_6f6feb50 全 54 臂机械读表（码→WESTRING_UNDO_*）＝Undo 动作类型词表；默认臂空返→WESTRING_UNKNOWN 回退")
emit("  R176 增补四十二 C1／R177 增补四十三 D1 的「456B/134 条」＝二体并体·本刀勘正（原笔不改·以本节为准）")
emit("  沿留＝邻体独占 callee 三体 own-body（二级死码候选·按需）／FUN_6f6feb50 余二站宿主可达性（按需）")
emit("  R177 沿留②（R176 沿留①）＝SKIRT22 另窗面·本刀零触碰／③Storm!264 Storm 侧语义／④FUN_6f0e3830＝I1 待桥维持／⑤增补九 I 其余项原样")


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
