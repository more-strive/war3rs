# -*- coding: utf-8 -*-
"""E-0279c 静态钉模块·公共定位助手（AUDIO-EV3 纯取证窗 2026-12-09；主探针 probe_e0279c_audio_ev3.py 调用）。

全部为零桥 capstone 真字节读数（Game.dll e04d1716…，哈希门在主探针）：
  find()      断言辅助：在反汇编 dump 行里按 (地址[, 助记符][, 操作数子串]) 定位（操作数双侧归一：抹尺寸前缀/空格）
  pins()      一组钉全过才返回 True
  e8/e9 扫描   指令对齐的 call/jmp rel32 站
  abrefs()    绝对地址全 .text 引用普查：dword 模式直扫（上界）→ int3 头＋线性解码定界指令 → 访问类
  body()      自入口线性解码到 ret 后 int3 填充
  direct_callees()  体内 E8 直调＋E9 尾跳目标集
"""
import struct

import capstone
import capstone.x86 as X

_NORM = None


def _norm_re():
    global _NORM
    if _NORM is None:
        import re
        _NORM = re.compile(r"(dword|byte|word|ptr|\s+)")
    return _NORM


def norm(s):
    return _norm_re().sub("", s)


def dis(img, va, count, maxbytes=None):
    return [(i.address, i.mnemonic, i.op_str, i.bytes.hex()) for i in img.dis(va, count, (maxbytes or count * 15))]


def find(d, addr, mnem=None, opsub=None):
    for a, m, o, _hx in d:
        if a != addr:
            continue
        if mnem is not None and m != mnem:
            continue
        if opsub is not None and norm(opsub) not in norm(o):
            continue
        return True
    return False


def pins(img, entry, rows, span=4000):
    """rows=[(地址, 助记符, 操作数子串或 None)]：自 entry 线性反汇编 span 字节逐钉。"""
    d = dis(img, entry, 3000, span)
    return all(find(d, a, m, o) for a, m, o in rows)


def e8_sites(img, target):
    return img.find_calls(target)


def e9_sites(img, target):
    d = img.data
    _, tv, _, tra, trs = img.text
    out = []
    i = d.find(b"\xe9", tra, tra + trs)
    while i >= 0:
        a = tv + (i - tra)
        rel = struct.unpack_from("<i", d, i + 1)[0]
        if (a + 5 + rel) & 0xFFFFFFFF == target:
            ins = img.dis(a, 1)
            if ins and ins[0].mnemonic == "jmp" and ins[0].size == 5:
                out.append(a)
        i = d.find(b"\xe9", i + 1, tra + trs)
    return out


def heads_before(img, va, limit=0x3000):
    """站前各「≥2 个 int3 之后的首字节」（由近及远）。"""
    d = img.data
    _, tv, _, tra, trs = img.text
    o = img.off(va)
    out = []
    i = o - 1
    stop = max(tra, o - limit)
    while i > stop:
        if d[i] == 0xCC:
            j = i
            while j - 1 > stop and d[j - 1] == 0xCC:
                j -= 1
            if i - j + 1 >= 2:
                out.append(tv + (i + 1 - tra))
            i = j - 1
        else:
            i -= 1
    return out


def decode_from(img, entry, site):
    data = img.code(entry, min(0x8000, img.text[1] + img.text[4] - entry))
    for ins in img.md.disasm(data, entry):
        if ins.address > site:
            return None
        if ins.address <= site < ins.address + ins.size:
            return ins
    return None


def locate(img, site):
    hs = heads_before(img, site)
    for h in hs:
        if h % 16 == 0:
            ins = decode_from(img, h, site)
            if ins is not None:
                return h, ins
    for h in hs:
        ins = decode_from(img, h, site)
        if ins is not None:
            return h, ins
    return None, None


def abrefs(img, va, span=0):
    """绝对地址引用普查。返回 [(地址, 模式出现处, 指令地址, 助记符, 操作数, 访问类, 宿主头)]。"""
    d = img.data
    _, tv, _, tra, trs = img.text
    out = []
    for v in range(va - span, va + span + 1):
        pat = struct.pack("<I", v)
        i = d.find(pat, tra, tra + trs)
        while i >= 0:
            site = tv + (i - tra)
            h, ins = locate(img, site)
            acc = "?"
            text = ""
            if ins is not None:
                text = ins.op_str
                m = ins.mnemonic
                ops = ins.operands
                if m in ("cmp", "test", "push") or m.startswith("j") or m.startswith("set") or m.startswith("cmov") or m.startswith("fld"):
                    acc = "R"
                elif ops and ops[0].type == X.X86_OP_MEM and ops[0].mem.disp & 0xFFFFFFFF == v:
                    acc = "W"
                else:
                    acc = "R"
            out.append((v, site, ins.address if ins else None, ins.mnemonic if ins else "?", text, acc, h))
            i = d.find(pat, i + 1, tra + trs)
    return out


def data_dword_refs(img, va):
    """非 .text/.reloc 节内 dword==va 的出现 [(节, 地址)]。"""
    pat = struct.pack("<I", va)
    out = []
    for name, v, vs, ra, rs in img.secs:
        if name in (".text", ".reloc"):
            continue
        seg = img.data[ra:ra + rs]
        i = seg.find(pat)
        while i >= 0:
            out.append((name, v + i))
            i = seg.find(pat, i + 1)
    return out


def body(img, va, maxb=0x1800):
    out = []
    after_ret = 0
    for ins in img.dis(va, 6000, maxb):
        out.append(ins)
        if ins.mnemonic.startswith("ret"):
            after_ret = 1
            continue
        if after_ret:
            if ins.mnemonic == "int3":
                break
            after_ret = 0
    return out


def direct_callees(img, va):
    calls, jmps = set(), set()
    for ins in body(img, va):
        if ins.op_str.startswith("0x"):
            t = int(ins.op_str, 16)
            if ins.mnemonic == "call" and ins.size == 5:
                calls.add(t)
            elif ins.mnemonic == "jmp" and ins.size == 5:
                jmps.add(t)
    return sorted(calls), sorted(jmps)


def section_backing(img, va):
    """返回 (节名, 节内偏移, 原始大小, 是否文件背书)。"""
    for name, v, vs, ra, rs in img.secs:
        if v <= va < v + max(vs, rs):
            return name, va - v, rs, (va - v) < rs
    return None, 0, 0, False
