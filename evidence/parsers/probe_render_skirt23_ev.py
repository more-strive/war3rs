# -*- coding: utf-8 -*-
"""RENDER-SKIRT23-EV 探针（render worldrender 线·台账 R176 沿留②）：R176「新宿主」两小体 own-body
全形＝FUN_6f705df0（WEUTimer 计时报表行发射体）＋FUN_6f702450（文件定位〔归档归属〕报表体）＋
WEUTimer 框架族八体 join 铺面（类型标签 '.?AUWEUTimer@@' 直读正名）＋Storm 序号导入定谳（IAT 槽
归属走查）＋三新宿主死码带定谳（十通道穷尽）。

用法：
  python -I evidence/parsers/probe_render_skirt23_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt23_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt23_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝三宿主 own-body 分析面全库零在档〔R176 增补四十二＝体级 extent＋站级 caller 引用〕、
WEUTimer 族体零在档〔仅 E-0002 RTTI 全类表列 '.?AUWEUTimer@@' 名〕＝空洞＝本刀补钉。零 REA job
〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉
判读、零 unicorn/执行台；只读盘面 Game.dll。）

定谳预览：
  ① FUN_6f705df0＝[0x6f705df0,0x6f705ed1) 225B·74 条·cookie SEH 形·ret 4＝WEUTimer 计时报表行
     发射体：(ecx=记录索引〔-1＝全表汇总〕, edx=mode, 栈=标签串)→读全局 WEUTimer 数组〔描述符
     0x6fbedb20·步长 0x10·{+0 累计 ms,+4 起点 tick,+8 运行旗,+0xc 次数}〕→总量 ebx／均值 edx
     〔全表支＝逐条目整除均值之和·单条目支＝总量/次数〕→Storm!578 组 '%s%s%6d ms (avg: %3d)'
     →FUN_6f702560(行, mode, 'WEUTiming.txt')。
  ② FUN_6f702450＝[0x6f702450,0x6f702554) 260B·78 条·双出口裸 ret＝文件定位（归档归属）报表体：
     (ecx=文件名, edx=mode)→'File Location for '%s''→Storm!267 开文件探查→零='    NOT FOUND'
     早退→Storm!264 取所在档（新观察序号）→零='    No Archive'→否则 Storm!275 档名→
     '    Archive: %s'→Storm!253 关闭。
  ③ WEUTimer 框架族八体全形 join（起点/终点/次数 getter/总量 getter/定数扩容/常量 0x17ab/
     释放清零/释放不清零）＝D5 面。
  ④ 死码带定谳＝WEUTimer 生产/消费七体＋文件定位报表体＋FUN_6f6ee1f0 合 9 体 1174B＝通道 0 前置
     填充／1 E8／2 E9／3 push-imm32／4 .rdata+.data 指针／8 全文件六节 literal／10 RVA 形 literal
     逐体全零＋二进制级通道 5 _RDATA／6 LoadConfig／7 导出表／9 TLS 同 R157 配方复验 ⇒ 全静态
     引用零＝死码定谳（静态面）；清理对两体存活＝FUN_6f7026f0（caller E8 恰 1∈清理聚合体
     FUN_6f702650）＋0x6f94c6e0（atexit 登记桩 0x6f017b00）；FUN_6f702560 路由体 14 站中 8 站
     落本带。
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt23-ev.txt")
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
    """体右界＝末条地址＋末条长度（ret 4＝3B·裸 ret＝1B）。"""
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


def literal_sites(value, names=None):
    out = []
    tb = struct.pack("<I", value)
    for s in secs:
        if names is not None and s[0] not in names:
            continue
        buf = data[s[3]:s[3] + min(s[2], s[4])]
        i = 0
        while True:
            j = buf.find(tb, i)
            if j < 0:
                break
            out.append((s[0], s[1] + j))
            i = j + 1
    return out


def disp32_sites(value):
    return [sva + i for i in range(len(raw) - 4)
            if struct.unpack_from("<I", raw, i)[0] == value]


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


def by_name(t):
    slot = thunk_slot(t)
    nm, v = OWNERS[slot]
    return nm, rb(base + v + 2, 64).split(b"\x00")[0]


SEQ_D1_705DF0 = [
    (0x6F705DF0, ('push', 'ebp')),
    (0x6F705DF1, ('mov', 'ebp, esp')),
    (0x6F705DF3, ('sub', 'esp, 0x114')),
    (0x6F705DF9, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F705DFE, ('xor', 'eax, ebp')),
    (0x6F705E00, ('mov', 'dword ptr [ebp - 4], eax')),
    (0x6F705E03, ('push', 'ebx')),
    (0x6F705E04, ('push', 'esi')),
    (0x6F705E05, ('mov', 'dword ptr [ebp - 0x114], edx')),
    (0x6F705E0B, ('xor', 'ebx, ebx')),
    (0x6F705E0D, ('xor', 'edx, edx')),
    (0x6F705E0F, ('mov', 'dword ptr [ebp - 0x10c], edx')),
    (0x6F705E15, ('push', 'edi')),
    (0x6F705E16, ('mov', 'edi, dword ptr [ebp + 8]')),
    (0x6F705E19, ('mov', 'dword ptr [ebp - 0x110], edi')),
    (0x6F705E1F, ('cmp', 'ecx, -1')),
    (0x6F705E22, ('jne', '0x6f705e5f')),
    (0x6F705E24, ('mov', 'esi, dword ptr [0x6fbedb24]')),
    (0x6F705E2A, ('test', 'esi, esi')),
    (0x6F705E2C, ('jle', '0x6f705e79')),
    (0x6F705E2E, ('mov', 'ecx, dword ptr [0x6fbedb28]')),
    (0x6F705E34, ('mov', 'eax, dword ptr [ecx]')),
    (0x6F705E36, ('add', 'ebx, eax')),
    (0x6F705E38, ('mov', 'edi, dword ptr [ecx + 0xc]')),
    (0x6F705E3B, ('test', 'edi, edi')),
    (0x6F705E3D, ('je', '0x6f705e51')),
    (0x6F705E3F, ('xor', 'edx, edx')),
    (0x6F705E41, ('div', 'edi')),
    (0x6F705E43, ('mov', 'edx, dword ptr [ebp - 0x10c]')),
    (0x6F705E49, ('add', 'edx, eax')),
    (0x6F705E4B, ('mov', 'dword ptr [ebp - 0x10c], edx')),
    (0x6F705E51, ('add', 'ecx, 0x10')),
    (0x6F705E54, ('dec', 'esi')),
    (0x6F705E55, ('jne', '0x6f705e34')),
    (0x6F705E57, ('mov', 'edi, dword ptr [ebp - 0x110]')),
    (0x6F705E5D, ('jmp', '0x6f705e79')),
    (0x6F705E5F, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705E64, ('add', 'ecx, ecx')),
    (0x6F705E66, ('mov', 'ebx, dword ptr [eax + ecx*8]')),
    (0x6F705E69, ('mov', 'ecx, dword ptr [eax + ecx*8 + 0xc]')),
    (0x6F705E6D, ('test', 'ecx, ecx')),
    (0x6F705E6F, ('je', '0x6f705e79')),
    (0x6F705E71, ('xor', 'edx, edx')),
    (0x6F705E73, ('mov', 'eax, ebx')),
    (0x6F705E75, ('div', 'ecx')),
    (0x6F705E77, ('mov', 'edx, eax')),
    (0x6F705E79, ('push', 'edx')),
    (0x6F705E7A, ('push', 'ebx')),
    (0x6F705E7B, ('test', 'edi, edi')),
    (0x6F705E7D, ('mov', 'ecx, 0x6f950d90')),
    (0x6F705E82, ('mov', 'eax, 0x6fa572c0')),
    (0x6F705E87, ('cmove', 'eax, ecx')),
    (0x6F705E8A, ('cmovne', 'ecx, edi')),
    (0x6F705E8D, ('push', 'eax')),
    (0x6F705E8E, ('push', 'ecx')),
    (0x6F705E8F, ('push', '0x6fa57534')),
    (0x6F705E94, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F705E9A, ('push', '0x104')),
    (0x6F705E9F, ('push', 'eax')),
    (0x6F705EA0, ('call', '0x6f1205d4')),
    (0x6F705EA5, ('mov', 'edx, dword ptr [ebp - 0x114]')),
    (0x6F705EAB, ('lea', 'ecx, [ebp - 0x108]')),
    (0x6F705EB1, ('add', 'esp, 0x1c')),
    (0x6F705EB4, ('push', '0x6fa5754c')),
    (0x6F705EB9, ('call', '0x6f702560')),
    (0x6F705EBE, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F705EC1, ('pop', 'edi')),
    (0x6F705EC2, ('pop', 'esi')),
    (0x6F705EC3, ('xor', 'ecx, ebp')),
    (0x6F705EC5, ('pop', 'ebx')),
    (0x6F705EC6, ('call', '0x6f771125')),
    (0x6F705ECB, ('mov', 'esp, ebp')),
    (0x6F705ECD, ('pop', 'ebp')),
    (0x6F705ECE, ('ret', '4')),
]

SEQ_D2_702450 = [
    (0x6F702450, ('push', 'ebp')),
    (0x6F702451, ('mov', 'ebp, esp')),
    (0x6F702453, ('sub', 'esp, 0x214')),
    (0x6F702459, ('mov', 'eax, dword ptr [0x6fb6a774]')),
    (0x6F70245E, ('xor', 'eax, ebp')),
    (0x6F702460, ('mov', 'dword ptr [ebp - 4], eax')),
    (0x6F702463, ('push', 'esi')),
    (0x6F702464, ('push', 'edi')),
    (0x6F702465, ('mov', 'esi, ecx')),
    (0x6F702467, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F70246D, ('push', 'esi')),
    (0x6F70246E, ('push', '0x6fa574ec')),
    (0x6F702473, ('push', '0x104')),
    (0x6F702478, ('push', 'eax')),
    (0x6F702479, ('mov', 'edi, edx')),
    (0x6F70247B, ('call', '0x6f1205d4')),
    (0x6F702480, ('add', 'esp, 0x10')),
    (0x6F702483, ('lea', 'ecx, [ebp - 0x108]')),
    (0x6F702489, ('mov', 'edx, edi')),
    (0x6F70248B, ('push', '0')),
    (0x6F70248D, ('call', '0x6f702560')),
    (0x6F702492, ('lea', 'eax, [ebp - 0x210]')),
    (0x6F702498, ('mov', 'dword ptr [ebp - 0x210], 0')),
    (0x6F7024A2, ('push', 'eax')),
    (0x6F7024A3, ('push', 'esi')),
    (0x6F7024A4, ('call', '0x6f120604')),
    (0x6F7024A9, ('mov', 'eax, dword ptr [ebp - 0x210]')),
    (0x6F7024AF, ('test', 'eax, eax')),
    (0x6F7024B1, ('jne', '0x6f7024d0')),
    (0x6F7024B3, ('push', 'eax')),
    (0x6F7024B4, ('mov', 'edx, edi')),
    (0x6F7024B6, ('mov', 'ecx, 0x6fa57504')),
    (0x6F7024BB, ('call', '0x6f702560')),
    (0x6F7024C0, ('pop', 'edi')),
    (0x6F7024C1, ('pop', 'esi')),
    (0x6F7024C2, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F7024C5, ('xor', 'ecx, ebp')),
    (0x6F7024C7, ('call', '0x6f771125')),
    (0x6F7024CC, ('mov', 'esp, ebp')),
    (0x6F7024CE, ('pop', 'ebp')),
    (0x6F7024CF, ('ret', '')),
    (0x6F7024D0, ('lea', 'ecx, [ebp - 0x214]')),
    (0x6F7024D6, ('mov', 'dword ptr [ebp - 0x214], 0')),
    (0x6F7024E0, ('push', 'ecx')),
    (0x6F7024E1, ('push', 'eax')),
    (0x6F7024E2, ('call', '0x6f1205f2')),
    (0x6F7024E7, ('mov', 'eax, dword ptr [ebp - 0x214]')),
    (0x6F7024ED, ('test', 'eax, eax')),
    (0x6F7024EF, ('jne', '0x6f7024f8')),
    (0x6F7024F1, ('mov', 'ecx, 0x6fa57514')),
    (0x6F7024F6, ('jmp', '0x6f702530')),
    (0x6F7024F8, ('push', '0x104')),
    (0x6F7024FD, ('lea', 'ecx, [ebp - 0x20c]')),
    (0x6F702503, ('push', 'ecx')),
    (0x6F702504, ('push', 'eax')),
    (0x6F702505, ('call', '0x6f819190')),
    (0x6F70250A, ('lea', 'eax, [ebp - 0x20c]')),
    (0x6F702510, ('push', 'eax')),
    (0x6F702511, ('push', '0x6fa57524')),
    (0x6F702516, ('lea', 'eax, [ebp - 0x108]')),
    (0x6F70251C, ('push', '0x104')),
    (0x6F702521, ('push', 'eax')),
    (0x6F702522, ('call', '0x6f1205d4')),
    (0x6F702527, ('add', 'esp, 0x10')),
    (0x6F70252A, ('lea', 'ecx, [ebp - 0x108]')),
    (0x6F702530, ('push', '0')),
    (0x6F702532, ('mov', 'edx, edi')),
    (0x6F702534, ('call', '0x6f702560')),
    (0x6F702539, ('push', 'dword ptr [ebp - 0x210]')),
    (0x6F70253F, ('call', '0x6f1205e0')),
    (0x6F702544, ('mov', 'ecx, dword ptr [ebp - 4]')),
    (0x6F702547, ('pop', 'edi')),
    (0x6F702548, ('xor', 'ecx, ebp')),
    (0x6F70254A, ('pop', 'esi')),
    (0x6F70254B, ('call', '0x6f771125')),
    (0x6F702550, ('mov', 'esp, ebp')),
    (0x6F702552, ('pop', 'ebp')),
    (0x6F702553, ('ret', '')),
]

SEQ_D5_START_705D50 = [
    (0x6F705D50, ('push', 'esi')),
    (0x6F705D51, ('mov', 'esi, ecx')),
    (0x6F705D53, ('push', 'edi')),
    (0x6F705D54, ('mov', 'edi, dword ptr [0x6fbedb28]')),
    (0x6F705D5A, ('add', 'esi, esi')),
    (0x6F705D5C, ('cmp', 'dword ptr [edi + esi*8 + 8], 0')),
    (0x6F705D61, ('jne', '0x6f705d82')),
    (0x6F705D63, ('call', '0x6f154d30')),
    (0x6F705D68, ('mov', 'dword ptr [edi + esi*8 + 4], eax')),
    (0x6F705D6C, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705D71, ('mov', 'dword ptr [eax + esi*8 + 8], 1')),
    (0x6F705D79, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705D7E, ('inc', 'dword ptr [eax + esi*8 + 0xc]')),
    (0x6F705D82, ('pop', 'edi')),
    (0x6F705D83, ('pop', 'esi')),
    (0x6F705D84, ('ret', '')),
]

SEQ_D5_STOP_705D90 = [
    (0x6F705D90, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705D95, ('push', 'esi')),
    (0x6F705D96, ('mov', 'esi, ecx')),
    (0x6F705D98, ('add', 'esi, esi')),
    (0x6F705D9A, ('cmp', 'dword ptr [eax + esi*8 + 8], 0')),
    (0x6F705D9F, ('je', '0x6f705dc0')),
    (0x6F705DA1, ('call', '0x6f154d30')),
    (0x6F705DA6, ('mov', 'ecx, dword ptr [0x6fbedb28]')),
    (0x6F705DAC, ('sub', 'eax, dword ptr [ecx + esi*8 + 4]')),
    (0x6F705DB0, ('add', 'dword ptr [ecx + esi*8], eax')),
    (0x6F705DB3, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705DB8, ('mov', 'dword ptr [eax + esi*8 + 8], 0')),
    (0x6F705DC0, ('pop', 'esi')),
    (0x6F705DC1, ('ret', '')),
]

SEQ_D5_CNT_705DD0 = [
    (0x6F705DD0, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705DD5, ('add', 'ecx, ecx')),
    (0x6F705DD7, ('mov', 'eax, dword ptr [eax + ecx*8 + 0xc]')),
    (0x6F705DDB, ('ret', '')),
]

SEQ_D5_TOT_705DE0 = [
    (0x6F705DE0, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F705DE5, ('add', 'ecx, ecx')),
    (0x6F705DE7, ('mov', 'eax, dword ptr [eax + ecx*8]')),
    (0x6F705DEA, ('ret', '')),
]

SEQ_D5_RESIZE_701AF0 = [
    (0x6F701AF0, ('push', 'esi')),
    (0x6F701AF1, ('mov', 'esi, ecx')),
    (0x6F701AF3, ('cmp', 'esi, dword ptr [0x6fbedb24]')),
    (0x6F701AF9, ('jbe', '0x6f701b39')),
    (0x6F701AFB, ('cmp', 'esi, dword ptr [0x6fbedb20]')),
    (0x6F701B01, ('jbe', '0x6f701b39')),
    (0x6F701B03, ('mov', 'ecx, dword ptr [0x6fbedb2c]')),
    (0x6F701B09, ('test', 'ecx, ecx')),
    (0x6F701B0B, ('jne', '0x6f701b1a')),
    (0x6F701B0D, ('push', 'esi')),
    (0x6F701B0E, ('mov', 'ecx, 0x6fbedb20')),
    (0x6F701B13, ('call', '0x6f6ec230')),
    (0x6F701B18, ('mov', 'ecx, eax')),
    (0x6F701B1A, ('xor', 'edx, edx')),
    (0x6F701B1C, ('mov', 'eax, esi')),
    (0x6F701B1E, ('div', 'ecx')),
    (0x6F701B20, ('push', 'edi')),
    (0x6F701B21, ('mov', 'edi, esi')),
    (0x6F701B23, ('test', 'edx, edx')),
    (0x6F701B25, ('je', '0x6f701b2d')),
    (0x6F701B27, ('mov', 'edi, ecx')),
    (0x6F701B29, ('sub', 'edi, edx')),
    (0x6F701B2B, ('add', 'edi, esi')),
    (0x6F701B2D, ('push', 'edi')),
    (0x6F701B2E, ('mov', 'ecx, 0x6fbedb20')),
    (0x6F701B33, ('call', '0x6f6f46c0')),
    (0x6F701B38, ('pop', 'edi')),
    (0x6F701B39, ('mov', 'dword ptr [0x6fbedb24], esi')),
    (0x6F701B3F, ('shl', 'esi, 4')),
    (0x6F701B42, ('push', 'esi')),
    (0x6F701B43, ('push', '0')),
    (0x6F701B45, ('push', 'dword ptr [0x6fbedb28]')),
    (0x6F701B4B, ('call', '0x6f7716ba')),
    (0x6F701B50, ('add', 'esp, 0xc')),
    (0x6F701B53, ('pop', 'esi')),
    (0x6F701B54, ('ret', '')),
]

SEQ_D5_NTIMER_701B60 = [
    (0x6F701B60, ('mov', 'eax, 0x17ab')),
    (0x6F701B65, ('ret', '')),
]

SEQ_D5_FREE_7026F0 = [
    (0x6F7026F0, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F7026F5, ('test', 'eax, eax')),
    (0x6F7026F7, ('je', '0x6f702708')),
    (0x6F7026F9, ('push', '0')),
    (0x6F7026FB, ('push', '-2')),
    (0x6F7026FD, ('push', '0x6fbb3518')),
    (0x6F702702, ('push', 'eax')),
    (0x6F702703, ('call', '0x6f1205ce')),
    (0x6F702708, ('mov', 'dword ptr [0x6fbedb20], 0')),
    (0x6F702712, ('mov', 'dword ptr [0x6fbedb24], 0')),
    (0x6F70271C, ('mov', 'dword ptr [0x6fbedb28], 0')),
    (0x6F702726, ('ret', '')),
]

SEQ_D5_FREE_94C6E0 = [
    (0x6F94C6E0, ('mov', 'eax, dword ptr [0x6fbedb28]')),
    (0x6F94C6E5, ('test', 'eax, eax')),
    (0x6F94C6E7, ('je', '0x6f94c6f8')),
    (0x6F94C6E9, ('push', '0')),
    (0x6F94C6EB, ('push', '-2')),
    (0x6F94C6ED, ('push', '0x6fbb3518')),
    (0x6F94C6F2, ('push', 'eax')),
    (0x6F94C6F3, ('call', '0x6f1205ce')),
    (0x6F94C6F8, ('ret', '')),
]

# ---------- D1 FUN_6f705df0 own-body ----------
ST1 = 0x6F705DF0
ok1 = (SEQ_D1_705DF0[0][0] == ST1 and rb(ST1, 3) == b"\x55\x8b\xec"
       and rb(0x6F705DF9, 5) == b"\xa1\x74\xa7\xb6\x6f"
       and SEQ_D1_705DF0[-1] == (0x6F705ECE, ("ret", "4"))
       and rb(0x6F705ED1, 15) == b"\xcc" * 15 and rb(0x6F705EE0, 2) == b"\x33\xc0")
check("D1.fun6f705df0.extent", ok1,
      "FUN_6f705df0 extent＝[0x6f705df0,0x6f705ed1) " + bc(SEQ_D1_705DF0) + "·55 8b ec 标准序言＋cookie "
      "0x6fb6a774 SEH 形（[ebp-4] 存校·尾 call FUN_6f771125 既档）·ret 4 @0x6f705ece·尾 15 int3→"
      "0x6f705ee0 邻体（33 c0＝xor eax,eax 序言）＝ABI (ecx=记录索引〔-1＝全表汇总〕, edx=mode〔原值透传路由体·存 [ebp-0x114]〕, "
      "栈=[ebp+8] 标签串指针〔可空·存 [ebp-0x110]〕·ret 4＝单栈参)")
ok1b = seq_ok(SEQ_D1_705DF0) and at(SEQ_D1_705DF0, 0x6F705E1F) == ("cmp", "ecx, -1") \
    and at(SEQ_D1_705DF0, 0x6F705E24)[1] == "esi, dword ptr [0x6fbedb24]" \
    and at(SEQ_D1_705DF0, 0x6F705E2E)[1] == "ecx, dword ptr [0x6fbedb28]" \
    and at(SEQ_D1_705DF0, 0x6F705E41) == ("div", "edi") and at(SEQ_D1_705DF0, 0x6F705E51) == ("add", "ecx, 0x10") \
    and at(SEQ_D1_705DF0, 0x6F705E75) == ("div", "ecx") and at(SEQ_D1_705DF0, 0x6F705E87) == ("cmove", "eax, ecx") \
    and at(SEQ_D1_705DF0, 0x6F705E8A) == ("cmovne", "ecx, edi") and at(SEQ_D1_705DF0, 0x6F705E8F)[1] == "0x6fa57534" \
    and at(SEQ_D1_705DF0, 0x6F705EA0) == ("call", "0x6f1205d4") and at(SEQ_D1_705DF0, 0x6F705EB1) == ("add", "esp, 0x1c") \
    and at(SEQ_D1_705DF0, 0x6F705EB4)[1] == "0x6fa5754c" and at(SEQ_D1_705DF0, 0x6F705EB9) == ("call", "0x6f702560")
check("D1.fun6f705df0.seq", ok1b,
      "own-body " + bc(SEQ_D1_705DF0) + " 逐句全形＝**WEUTimer 计时报表行发射体**＝cmp ecx,-1 分派："
      "全表支＝esi=[0x6fbedb24] 计数→jle 跳过→ecx=[0x6fbedb28] 数据基→环 {eax=[ecx] 累计量→ebx+=eax；"
      "edi=[ecx+0xc] 次数→零跳过→xor edx,edx／div edi〔逐条目整除〕→edx=[ebp-0x10c]+eax 回写＝均值"
      "累加}→add ecx,0x10／dec esi 回环→edi=[ebp-0x110] 复位；单条目支＝eax=[0x6fbedb28]→add ecx,ecx→"
      "ebx=[eax+ecx*8] 累计量／ecx=[eax+ecx*8+0xc] 次数→零则 edx=0 否则 xor edx,edx／mov eax,ebx／"
      "div ecx／mov edx,eax 均值→汇合 push edx(均值)／push ebx(总量)／test edi,edi＋mov ecx,0x6f950d90"
      "('')／mov eax,0x6fa572c0(': ')／cmove eax,ecx／cmovne ecx,edi〔标签空＝两 %s 皆空串·非空＝"
      "标签+': '〕→push eax／push ecx／push '%s%s%6d ms (avg: %3d)' 0x6fa57534／lea eax,[ebp-0x108]／"
      "push 0x104／push eax→call Storm!578（thunk 0x6f1205d4·cdecl 调用方清栈）→add esp,0x1c〔7 参〕"
      "→edx=[ebp-0x114]／lea ecx,[ebp-0x108]→push 'WEUTiming.txt' 0x6fa5754c→call FUN_6f702560"
      "（站 0x6f705eb9·R176 既钉路由体 ret 4）→cookie 校验→ret 4")

# ---------- D2 FUN_6f702450 own-body ----------
ST2 = 0x6F702450
RETS2 = [a for a, e in SEQ_D2_702450 if e == ("ret", "")]
ok2 = (SEQ_D2_702450[0][0] == ST2 and rb(ST2, 3) == b"\x55\x8b\xec" and rb(0x6F702459, 5) == b"\xa1\x74\xa7\xb6\x6f"
       and SEQ_D2_702450[-1] == (0x6F702553, ("ret", "")) and RETS2 == [0x6F7024CF, 0x6F702553]
       and rb(0x6F702554, 12) == b"\xcc" * 12 and rb(0x6F702560, 4) == b"\x55\x8b\xec\x56")
check("D2.fun6f702450.extent", ok2,
      "FUN_6f702450 extent＝[0x6f702450,0x6f702554) " + bc(SEQ_D2_702450) + "·55 8b ec 标准序言＋"
      "cookie 0x6fb6a774 SEH 形·双出口裸 ret（0x6f7024cf 早退／0x6f702553 正常）·尾 12 int3→"
      "FUN_6f702560（55 8b ec 56）＝ABI (ecx=文件名串, edx=mode)·零栈参")
ok2b = seq_ok(SEQ_D2_702450) and at(SEQ_D2_702450, 0x6F70246E)[1] == "0x6fa574ec" \
    and at(SEQ_D2_702450, 0x6F70247B) == ("call", "0x6f1205d4") and at(SEQ_D2_702450, 0x6F70248B) == ("push", "0") \
    and at(SEQ_D2_702450, 0x6F7024A4) == ("call", "0x6f120604") and at(SEQ_D2_702450, 0x6F7024B6) == ("mov", "ecx, 0x6fa57504") \
    and at(SEQ_D2_702450, 0x6F7024E2) == ("call", "0x6f1205f2") and at(SEQ_D2_702450, 0x6F7024F1) == ("mov", "ecx, 0x6fa57514") \
    and at(SEQ_D2_702450, 0x6F702505) == ("call", "0x6f819190") and at(SEQ_D2_702450, 0x6F702511)[1] == "0x6fa57524" \
    and at(SEQ_D2_702450, 0x6F702522) == ("call", "0x6f1205d4") and at(SEQ_D2_702450, 0x6F702530) == ("push", "0") \
    and at(SEQ_D2_702450, 0x6F70253F) == ("call", "0x6f1205e0")
check("D2.fun6f702450.seq", ok2b,
      "own-body " + bc(SEQ_D2_702450) + " 逐句全形＝**文件定位（归档归属）报表体**＝esi=ecx 文件名／"
      "edi=edx mode→标题 'File Location for '%s'' 0x6fa574ec 经 Storm!578 入 [ebp-0x108]（0x104）"
      "→add esp,0x10→路由（文件名空）@0x6f70248d→句柄 [ebp-0x210]=0→push &句柄／push 文件名→call "
      "Storm!267（thunk 0x6f120604·开文件探查·调用后零清栈＝被调方清栈）→句柄零→'    NOT FOUND' "
      "0x6fa57504 路由 @0x6f7024bb→早退 ret；非零→档句柄 [ebp-0x214]=0→push &档／push 句柄→call "
      "Storm!264（thunk 0x6f1205f2·取文件所在档·**新观察序号**）→档零→ecx='    No Archive' "
      "0x6fa57514 跳路由；非零→push 0x104／push 名缓冲 [ebp-0x20c]／push 档→call Storm!275"
      "（thunk 0x6f819190＝Ordinal_275 档名查询·e0273/e0277 既档对合）→'    Archive: %s' "
      "0x6fa57524 经 Storm!578 入 [ebp-0x108]→add esp,0x10→路由 @0x6f702534（文件名空）→"
      "push [ebp-0x210] 句柄→call Storm!253（thunk 0x6f1205e0·关文件·e0039/e0046 既档对合）→"
      "cookie 校验→ret")

# ---------- D3 串带直读 ----------
STRS = [
    (0x6FA57534, b"%s%s%6d ms (avg: %3d)"),
    (0x6FA5754C, b"WEUTiming.txt"),
    (0x6FA572C0, b": "),
    (0x6F950D90, b""),
    (0x6FA574EC, b"File Location for '%s'"),
    (0x6FA57504, b"    NOT FOUND"),
    (0x6FA57514, b"    No Archive"),
    (0x6FA57524, b"    Archive: %s"),
    (0x6FBB3518, b".?AUWEUTimer@@"),
]
ok3 = [(a, cstr(a)) for a, _ in STRS] == STRS
check("D3.strings", ok3,
      "串带直读＝'%s%s%6d ms (avg: %3d)' 0x6fa57534／'WEUTiming.txt' 0x6fa5754c／': ' 0x6fa572c0／"
      "空串 0x6f950d90（FUN_6f705df0 四件）＋'File Location for '%s'' 0x6fa574ec／'    NOT FOUND' "
      "0x6fa57504／'    No Archive' 0x6fa57514／'    Archive: %s' 0x6fa57524（FUN_6f702450 四件）＋"
      "类型标签 '.?AUWEUTimer@@' 0x6fbb3518（.data·E-0002 RTTI 全类表既列同串）")

# ---------- D4 Storm 序号导入定谳 ----------
ORDS = [
    (0x6F1205D4, 0x6F94E5C4, b"Storm.dll", 578),
    (0x6F120604, 0x6F94E5A0, b"Storm.dll", 267),
    (0x6F1205F2, 0x6F94E5B0, b"Storm.dll", 264),
    (0x6F819190, 0x6F94E724, b"Storm.dll", 275),
    (0x6F1205E0, 0x6F94E5BC, b"Storm.dll", 253),
    (0x6F1205CE, 0x6F94E5C8, b"Storm.dll", 403),
]
check("D4.storm_ordinals", [(t, s) + storm_ord(t)[:2] for t, s, _, _ in ORDS] == ORDS,
      "Storm.dll 序号导入定谳（导入描述符表走查＋IAT 槽绑定前 lookup 高位旗直读）＝thunk 0x6f1205d4"
      "→[0x6f94e5c4]=Storm!578（有界格式化·e0134/e0334 既档）／0x6f120604→[0x6f94e5a0]=Storm!267"
      "（开文件探查·e0039/e0046 既档）／0x6f1205f2→[0x6f94e5b0]=Storm!264（取文件所在档·**新观察"
      "序号**·全库零在档）／0x6f819190→[0x6f94e724]=Storm!275（档名查询·e0273/e0277 Ordinal_275 "
      "对合）／0x6f1205e0→[0x6f94e5bc]=Storm!253（关文件·e0039/e0046 既档）／0x6f1205ce→"
      "[0x6f94e5c8]=Storm!403（带标签释放·e0039/e0046 既档）")
CLUST = list(range(0x6F1205CE, 0x6F120617, 6))
CLUST_GOT = [storm_ord(t) for t in CLUST]
check("D4.storm_cluster",
      [o for _, o, _ in CLUST_GOT] == [403, 578, 252, 253, 151, 263, 264, 266, 300, 267, 293, 268, 270]
      and all(n == b"Storm.dll" for n, _, _ in CLUST_GOT),
      "thunk 簇 0x6f1205ce..0x6f120616（步 6·13 枚 ff 25）序号表＝"
      + str([o for _, o, _ in CLUST_GOT]) + "（全 Storm.dll 序号导入·机器读表；264＝全库零在档新观察"
      "序号，其余序号的库内称谓按各自 E-ID 引用不在此重证）")
NAMES = [
    (0x6F154D30, 0x6F94E1D8, b"KERNEL32.dll", b"GetTickCount"),
    (0x6F7716BA, 0x6F94E470, b"MSVCR120.dll", b"memset"),
]
check("D4.imports_by_name", [(t, thunk_slot(t)) + by_name(t) for t, _, _, _ in NAMES] == NAMES
      and rb(0x6F771125, 7) == b"\x3b\x0d\x74\xa7\xb6\x6f\x75",
      "按名导入定谳＝thunk 0x6f154d30→[0x6f94e1d8]=KERNEL32.dll!GetTickCount（e0213 R398 既档对合）／"
      "thunk 0x6f7716ba→[0x6f94e470]=MSVCR120.dll!memset／FUN_6f771125＝__security_check_cookie"
      "（cmp ecx,[0x6fb6a774]·E-0169 既档）")

# ---------- D5 WEUTimer 框架族八体 ----------
FAM = [
    ("FUN_6f705d50", SEQ_D5_START_705D50, 11),
    ("FUN_6f705d90", SEQ_D5_STOP_705D90, 14),
    ("FUN_6f705dd0", SEQ_D5_CNT_705DD0, 4),
    ("FUN_6f705de0", SEQ_D5_TOT_705DE0, 5),
    ("FUN_6f701af0", SEQ_D5_RESIZE_701AF0, 11),
    ("FUN_6f701b60", SEQ_D5_NTIMER_701B60, 4),
    ("FUN_6f7026f0", SEQ_D5_FREE_7026F0, 9),
    ("0x6f94c6e0", SEQ_D5_FREE_94C6E0, 7),
]
fam_ok = all(seq_ok(s) and rb(seq_end(s), n) == b"\xcc" * n for _, s, n in FAM)
check("D5.weutimer_family.seq", fam_ok,
      "WEUTimer 框架族八体全形（同带邻接·本刀 join 铺面）＝" + "／".join(
          "%s [0x%x,0x%x) %s" % (nm, s[0][0], seq_end(s), bc(s)) for nm, s, _ in FAM)
      + "＝FUN_6f705d50 **计时起点体**（ecx=索引：[基+idx·0x10+8] 运行旗零→GetTickCount→[+4]=now／"
        "[+8]=1／[+0xc]++·已运行则零操作）／FUN_6f705d90 **计时终点体**（运行旗非零→now−[+4] 累入"
        "[+0]／[+8]=0·未运行则零操作）／FUN_6f705dd0 次数 getter（[+0xc]）／FUN_6f705de0 总量 getter"
        "（[+0]）／FUN_6f701af0 **定数扩容体**（ecx=n：n≤计数→仅写计数；n≤容量→写计数零分配；否则"
        "粒度 [0x6fbedb2c] 零则取 FUN_6f6ec230 缺省→容量上取整 n+(粒度−n%粒度)→FUN_6f6f46c0 预留"
        "→计数=n→memset(数据,0,n·0x10)）／FUN_6f701b60 return 0x17ab（=6059·计时槽总数候选·称谓"
        "候选）／FUN_6f7026f0 **释放清零体**（数据非空→Storm!403(数据,'.?AUWEUTimer@@',-2,0)→容量/"
        "计数/指针三域清零·粒度域不清）／0x6f94c6e0 释放不清零变体（末二体＝清理对·存活·见 D7；"
        "余六体＋FUN_6f705df0＝生产/消费面·死码带）")
s_rs = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(0x6F6F46C0, 0x50), 0x6F6F46C0)}
s_gd = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(0x6F6EC230, 0x30), 0x6F6EC230)}
S1, S2 = SEQ_D5_START_705D50, SEQ_D5_STOP_705D90
alloc_ord, realloc_ord = storm_ord(0x6F120628)[1], storm_ord(0x6F12062E)[1]
rs_ok = (s_rs.get(0x6F6F46CB) == ("push", "0x10") and s_rs.get(0x6F6F46D4) == ("push", "0x6fbb3518")
         and s_rs.get(0x6F6F46D1) == ("shl", "eax, 4") and s_rs.get(0x6F6F46E1) == ("mov", "dword ptr [esi], ebx")
         and s_rs.get(0x6F6F46E8) == ("mov", "dword ptr [esi + 8], eax")
         and s_rs.get(0x6F6F46E3) == ("call", "0x6f12062e") and s_rs.get(0x6F6F46FA) == ("call", "0x6f120628")
         and s_gd.get(0x6F6EC236) == ("cmp", "eax, 0x10") and s_gd.get(0x6F6EC256) == ("ret", "4")
         and at(S1, 0x6F705D54)[1] == "edi, dword ptr [0x6fbedb28]" and at(S1, 0x6F705D5A) == ("add", "esi, esi")
         and at(S1, 0x6F705D5C)[1] == "dword ptr [edi + esi*8 + 8], 0" and at(S1, 0x6F705D63) == ("call", "0x6f154d30")
         and at(S1, 0x6F705D68)[1] == "dword ptr [edi + esi*8 + 4], eax" and at(S1, 0x6F705D71)[1] == "dword ptr [eax + esi*8 + 8], 1"
         and at(S1, 0x6F705D7E) == ("inc", "dword ptr [eax + esi*8 + 0xc]")
         and at(S2, 0x6F705DA1) == ("call", "0x6f154d30") and at(S2, 0x6F705DAC)[1] == "eax, dword ptr [ecx + esi*8 + 4]"
         and at(S2, 0x6F705DB0) == ("add", "dword ptr [ecx + esi*8], eax")
         and at(S2, 0x6F705DB8)[1] == "dword ptr [eax + esi*8 + 8], 0"
         and at(SEQ_D5_RESIZE_701AF0, 0x6F701B3F) == ("shl", "esi, 4")
         and at(SEQ_D1_705DF0, 0x6F705E51) == ("add", "ecx, 0x10"))
check("D5.weutimer_layout", rs_ok and alloc_ord == 401 and realloc_ord == 405,
      "WEUTimer 记录布局定谳＝步长 0x10（add esi,esi 后 esi*8 寻址／add ecx,0x10／shl esi,4／预留体 "
      "push 0x10）·{+0 累计 ms,+4 起点 tick,+8 运行旗,+0xc 命中次数}＝类型标签 '.?AUWEUTimer@@'"
      "（E-0002 RTTI 既列）·全局数组描述符 0x6fbedb20（.data bss 尾·落盘零初始化）{+0 容量,+4 计数,"
      "+8 数据指针,+0xc 粒度}＝容器四域形同 R159 双容器 A 布局 join＝预留变体 FUN_6f6f46c0（[esi]="
      "容量／[esi+8]=新指针·分配形 Storm!%d thunk 0x6f120628〔e0046 既档序号·实参形判读〕／重分配形 "
      "Storm!%d thunk 0x6f12062e〔e0279 既档「按 (旧指针,新字节) 分配不拷旧内容」对合〕·元素尺寸 "
      "0x10·标签实参）＋粒度缺省器 FUN_6f6ec230（cmp eax,0x10 分段·ret 4）＝站级" % (alloc_ord, realloc_ord))
REFS = {
    0x6FBEDB20: [0x6F701AFD, 0x6F701B0F, 0x6F701B2F, 0x6F70270A],
    0x6FBEDB24: [0x6F701AF5, 0x6F701B3B, 0x6F702714, 0x6F705E26],
    0x6FBEDB28: [0x6F701B47, 0x6F7026F1, 0x6F70271E, 0x6F705D56, 0x6F705D6D, 0x6F705D7A,
                 0x6F705D91, 0x6F705DA8, 0x6F705DB4, 0x6F705DD1, 0x6F705DE1, 0x6F705E30,
                 0x6F705E60, 0x6F94C6E1],
    0x6FBEDB2C: [0x6F701B05],
}
BAND = [
    ("FUN_6f6ee1f0", 0x6F6EE1F0, 0x6F6EE3B8),
    ("FUN_6f702450", 0x6F702450, 0x6F702554),
    ("FUN_6f701af0", 0x6F701AF0, 0x6F701B55),
    ("FUN_6f701b60", 0x6F701B60, 0x6F701B66),
    ("FUN_6f705d50", 0x6F705D50, 0x6F705D85),
    ("FUN_6f705d90", 0x6F705D90, 0x6F705DC2),
    ("FUN_6f705dd0", 0x6F705DD0, 0x6F705DDC),
    ("FUN_6f705de0", 0x6F705DE0, 0x6F705DEB),
    ("FUN_6f705df0", 0x6F705DF0, 0x6F705ED1),
]
BAND_SEQ = [SEQ_D2_702450, SEQ_D5_RESIZE_701AF0, SEQ_D5_NTIMER_701B60, SEQ_D5_START_705D50,
            SEQ_D5_STOP_705D90, SEQ_D5_CNT_705DD0, SEQ_D5_TOT_705DE0, SEQ_D1_705DF0]
LIVE = [
    ("FUN_6f7026f0", 0x6F7026F0, 0x6F702727),
    ("0x6f94c6e0", 0x6F94C6E0, 0x6F94C6F9),
]
ext_ok = (all(seq_end(s) == b for (_, _, b), s in zip(BAND[1:], BAND_SEQ))
          and all(seq_end(s) == b for (_, _, b), s in zip(LIVE, [SEQ_D5_FREE_7026F0, SEQ_D5_FREE_94C6E0])))


def in_band(va):
    return [nm for nm, a, b in BAND if a <= va < b]


def in_live(va):
    return [nm for nm, a, b in LIVE if a <= va < b]


got_refs = {f: disp32_sites(f) for f in REFS}
refs_n = sum(len(v) for v in got_refs.values())
refs_band = sum(1 for v in got_refs.values() for x in v if in_band(x))
refs_live = sum(1 for v in got_refs.values() for x in v if in_live(x))
refs_ok = (got_refs == REFS and refs_band + refs_live == refs_n and refs_live == 5
           and all(len(in_band(x)) + len(in_live(x)) == 1 for v in got_refs.values() for x in v))
check("D5.descriptor_refs", refs_ok,
      "描述符 0x6fbedb20 四域 disp32 引用谱（.text 单次多 disp 扫描·站＝disp 字段址）＝容量 ×"
      + str(len(REFS[0x6FBEDB20])) + " " + hl(REFS[0x6FBEDB20]) + "／计数 ×" + str(len(REFS[0x6FBEDB24]))
      + " " + hl(REFS[0x6FBEDB24]) + "／数据指针 ×" + str(len(REFS[0x6FBEDB28])) + "／粒度 ×"
      + str(len(REFS[0x6FBEDB2C])) + " " + hl(REFS[0x6FBEDB2C]) + "＝合 " + str(refs_n)
      + " 站全落 WEUTimer 族内＝死码带 " + str(refs_band) + " 站＋清理对活体 " + str(refs_live)
      + " 站（族外零站＝带外无访问方）")

# ---------- D6 第三宿主 R176 既钉复验 ----------
b6 = body(0x6F6EE1F0, 0x6F6EE3B8)
st6 = [x for x in e8_sites(0x6F702560) if 0x6F6EE1F0 <= x < 0x6F6EE3B8]
ok6 = (len(b6) == 134 and b6[-1] == (0x6F6EE3B5, ("ret", "4")) and b6[0] == (0x6F6EE1F0, ("push", "ebp"))
       and rb(0x6F6EE1E8, 8) == b"\xcc" * 8 and rb(0x6F6EE3B8, 8) == b"\xcc" * 8
       and st6 == [0x6F6EE22D, 0x6F6EE23B, 0x6F6EE2C5, 0x6F6EE2DA])
check("D6.third_host_reverify", ok6,
      "FUN_6f6ee1f0 extent [0x6f6ee1f0,0x6f6ee3b8) 456B·134 条·ret 4 @0x6f6ee3b5·前置 8 int3·"
      "尾 8 int3＝R176 增补四十二 C1 既钉复验一致＋路由站 4 " + hl(st6) + " 复验＝own-body 逐句沿留"
      "（死码带成员·见 D7）")

# ---------- D7 死码带定谳（十通道穷尽） ----------
ch = {}
for _, t, _ in BAND:
    ch[t] = {
        "ch0_pad": rb(t - 2, 2) == b"\xcc\xcc",
        "ch1_e8": e8_sites(t),
        "ch2_e9": e9_sites(t),
        "ch3_push": push_imm_sites(t),
        "ch4_ptr": literal_sites(t, (".rdata", ".data")),
        "ch8_lit": literal_sites(t),
        "ch10_rva": literal_sites(t - base),
    }
per_ok = all(v["ch0_pad"] and v["ch1_e8"] == [] and v["ch2_e9"] == [] and v["ch3_push"] == []
             and v["ch4_ptr"] == [] and v["ch8_lit"] == [] and v["ch10_rva"] == [] for v in ch.values())
band_bytes = sum(b - a for _, a, b in BAND)
check("D7.dead_band.per_function", per_ok and ext_ok and band_bytes == 1174,
      "九体带合计 " + str(band_bytes) + "B＝WEUTimer 生产/消费七体（" + "／".join(
          "%s [0x%x,0x%x)" % (nm, a, b) for nm, a, b in BAND[2:]) + "）＋文件定位报表体 FUN_6f702450＋"
      "FUN_6f6ee1f0＝逐体通道 0 前置填充（入口前≥2 int3＝无顺落）／1 E8 直呼／2 E9 尾跳／"
      "3 push-imm32／4 .rdata+.data 指针／8 全文件六节 literal／10 RVA 形 literal（本刀增补）"
      "＝全零＝带内/清理对各体右界与期望表右界逐一全等")
s_ag = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(0x6F702650, 0x9E), 0x6F702650)}
s_reg = {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(0x6F017B00, 0xC), 0x6F017B00)}
live_ok = (e8_sites(0x6F7026F0) == [0x6F7026D3] and e9_sites(0x6F7026F0) == []
           and push_imm_sites(0x6F7026F0) == [] and literal_sites(0x6F7026F0) == []
           and push_imm_sites(0x6F94C6E0) == [0x6F017B00] and e8_sites(0x6F94C6E0) == []
           and e9_sites(0x6F94C6E0) == []
           and [(s_, a) for s_, a in literal_sites(0x6F94C6E0) if not (s_ == ".text" and a == 0x6F017B01)] == []
           and rb(0x6F702650, 3) == b"\x53\x56\x57" and rb(0x6F70264E, 2) == b"\xcc\xcc"
           and s_ag.get(0x6F7026D3) == ("call", "0x6f7026f0") and s_ag.get(0x6F702653) == ("call", "0x6f707880")
           and s_ag.get(0x6F702658) == ("call", "0x6f7078a0") and s_ag.get(0x6F70265D)[1] == "esi, 0x6fbed4e0"
           and s_ag.get(0x6F70266D) == ("call", "0x6f04f1a0") and s_ag.get(0x6F702672)[1] == "dword ptr [esi], 0"
           and s_ag.get(0x6F70267E) == ("cmp", "esi, 0x6fbed640") and s_ag.get(0x6F7026C2)[0] == "jl"
           and s_ag.get(0x6F7026C4) == ("call", "0x6f709ec0") and s_ag.get(0x6F7026C9) == ("call", "0x6f7073e0")
           and s_ag.get(0x6F7026CE) == ("call", "0x6f7013e0") and s_ag.get(0x6F7026D8) == ("call", "0x6f6fe9d0")
           and s_ag.get(0x6F7026DD)[1] == "dword ptr [0x6fbed448], 0" and s_ag.get(0x6F7026ED) == ("ret", "")
           and rb(0x6F7026EE, 2) == b"\xcc\xcc"
           and s_reg.get(0x6F017B00) == ("push", "0x6f94c6e0") and s_reg.get(0x6F017B05) == ("call", "0x6f77121f")
           and s_reg.get(0x6F017B0B) == ("ret", "")
           and rb(0x6F77121F, 21) == b"\x55\x8b\xec\xff\x75\x08\xe8\x4c\xff\xff\xff\xf7\xd8\x59\x1b\xc0\xf7\xd8\x48\x5d\xc3"
           and e8_sites(0x6F77121F))
atexit_n = len(e8_sites(0x6F77121F))
check("D7.live_cleanup_pair", live_ok,
      "清理对活体（带外对照·不入带）＝FUN_6f7026f0 [0x6f7026f0,0x6f702727) caller E8 恰 1＝0x6f7026d3∈"
      "FUN_6f702650 [0x6f702650,0x6f7026ee)（全局清理聚合体候选：首二连 call 0x6f707880/0x6f7078a0→"
      "全局指针带 0x6fbed4e0..0x6fbed740 逐槽非空即 FUN_6f04f1a0 释放并清零→尾五连 call 0x6f709ec0/"
      "0x6f7073e0/0x6f7013e0/FUN_6f7026f0/FUN_6f6fe9d0→尾门 cmp [0x6fbed448],0·站级）／"
      "0x6f94c6e0 [0x6f94c6e0,0x6f94c6f9) push-imm32 恰 1＝0x6f017b00∈登记桩 "
      "[0x6f017b00,0x6f017b0c)（push 0x6f94c6e0→call 0x6f77121f＝atexit 静链 CRT 体 21B·e0279/e0333"
      " 既档称谓对合·E8 n=" + str(atexit_n) + "→pop ecx→ret）"
      "＝推论：描述符 23 站全族内且唯一分配路 FUN_6f701af0 死码 ⇒ 运行期描述符恒零初始化态"
      "（清理面空操作）")
rd = [s for s in secs if s[0] == "_RDATA"][0]
rbuf = data[rd[3]:rd[3] + min(rd[2], rd[4])]
tlo, thi = sva - base, sva - base + vsize
cfg_hits = sum(1 for off in range(0, len(rbuf) - 8, 8)
               if tlo <= struct.unpack_from("<I", rbuf, off)[0] < thi)
lc = va2off(secs, base + datadir(10)[0])
words = struct.unpack_from("<16I", data, lc)
eo = va2off(secs, base + datadir(0)[0])
_c, _ts, _maj, _min, _nm, _ob, nfuncs, nnames, aof, aon, _aono = struct.unpack_from("<IIHHIIIIIII", data, eo)
frva = struct.unpack_from("<I", data, va2off(secs, base + aof))[0]
fnm = cstr(base + struct.unpack_from("<I", data, va2off(secs, base + aon))[0])
bin_ok = (len(rbuf) == 0x920 and cfg_hits == 0 and words[0] == 0x48 and words[15] == 0x6FB6A774
          and all(w == 0 for w in words[1:15]) and nfuncs == 1 and nnames == 1
          and base + frva == 0x6F0297D0 and fnm == b"GameMain" and datadir(9)[0] == 0)
check("D7.dead_band.binary", bin_ok,
      "二进制级通道（R157 e0288 九通道配方同钉复验·数据目录走查）＝通道 5 _RDATA 0x920B 无 .text "
      "RVA 条目（浮点常量表·非 CFG 表）／6 LoadConfig Size 0x48·[0x3c]=cookie 0x6fb6a774·GuardCF "
      "域缺＝CFG 关闭／7 导出表唯一 GameMain→0x6f0297d0（带内体非导出）／9 TLS 目录 RVA=0 缺位")
check("D7.dead_band.verdict", per_ok and bin_ok and live_ok,
      "十通道穷尽 ⇒ WEUTimer 生产/消费七体＋FUN_6f702450＋FUN_6f6ee1f0（合 9 体 " + str(band_bytes)
      + "B）＝全静态引用零＝**死码定谳（静态面）**＝R176 沿留②三「新宿主」均落本带（own-body 还原"
      "价值降级·调试残留面）＝清理对两体存活不入带＝声明性盲区＝运行期算术合成地址／16 位相对偏移表"
      "不属静态通道")

# ---------- D8 R176 路由体 caller 谱复验 ----------
R176_SITES = [0x6F6EE22D, 0x6F6EE23B, 0x6F6EE2C5, 0x6F6EE2DA, 0x6F70248D, 0x6F7024BB, 0x6F702534,
              0x6F705EB9, 0x6F72089C, 0x6F73116C, 0x6F73117E, 0x6F7311A1, 0x6F7312B3, 0x6F74375E]
INB = [0x6F6EE22D, 0x6F6EE23B, 0x6F6EE2C5, 0x6F6EE2DA, 0x6F70248D, 0x6F7024BB, 0x6F702534, 0x6F705EB9]
e8r = e8_sites(0x6F702560)
inb = [x for x in e8r if in_band(x)]
outb = [x for x in e8r if not in_band(x)]
ok8 = (e8r == R176_SITES and inb == INB
       and at(SEQ_D1_705DF0, 0x6F705EB4) == ("push", "0x6fa5754c")
       and at(SEQ_D1_705DF0, 0x6F705EB9) == ("call", "0x6f702560")
       and at(SEQ_D2_702450, 0x6F70248B) == ("push", "0") and at(SEQ_D2_702450, 0x6F70248D) == ("call", "0x6f702560")
       and at(SEQ_D2_702450, 0x6F7024B3) == ("push", "eax") and at(SEQ_D2_702450, 0x6F7024BB) == ("call", "0x6f702560")
       and at(SEQ_D2_702450, 0x6F702530) == ("push", "0") and at(SEQ_D2_702450, 0x6F702534) == ("call", "0x6f702560"))
check("D8.reverify_r176", ok8,
      "FUN_6f702560 路由体 caller E8 恰 " + str(len(e8r)) + "（R176 增补四十二 C1 复验一致）＝带内 "
      + str(len(inb)) + " 站 " + hl(inb) + "（FUN_6f6ee1f0 ×4／FUN_6f702450 ×3／FUN_6f705df0 ×1）＋带外 "
      + str(len(outb)) + " 站 " + hl(outb) + "（0x6f720890 桩 ×1／FUN_6f730a70 ×4／"
      "FUN_6f7436d0 ×1＝非带宿主对照·可达性不在本刀裁定）＝本刀两体路由站实参对合"
      "（FUN_6f705df0：push 'WEUTiming.txt'→ecx=行缓冲／edx=mode；FUN_6f702450：push 0 文件名空）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  Storm!578＝有界格式化（目的,0x104,fmt,…·cdecl）＝e0134/e0334 既档；Storm!267/253＝开文件探查/关闭＝e0039/e0046 既档")
emit("  Storm!275＝档名查询＝e0273/e0277 Ordinal_275 对合；Storm!403＝带标签释放＝e0039/e0046 既档；Storm!264＝新观察序号")
emit("  '.?AUWEUTimer@@'＝E-0002 RTTI 全类表既列（WEU* 结构族）；'WEUTiming.txt'＝报表文件名串新钉")
emit("  GetTickCount thunk 0x6f154d30＝e0213 R398 既档；容器四域形＝R159 双容器 A 布局 join；九通道配方＝R157 e0288")
emit("  死码带＝WEUTimer 生产/消费七体＋FUN_6f702450＋FUN_6f6ee1f0（合计 " + str(band_bytes) + "B）＝调试残留面·还原价值降级；清理对两体存活")
emit("  沿留＝FUN_6f6ee1f0 own-body 逐句（456B/134 条·死码带·按需）／R176 沿留①（FUN_6f703240/FUN_6f748350 own-body）＝他窗面·本刀零触碰")
emit("  FUN_6f0e3830＝增补九 I1 待桥维持／增补九 I 清单其余项原样")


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
