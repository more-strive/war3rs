# -*- coding: utf-8 -*-
"""
probe_e0331c_menu_ev3_rowtext.py — E-0331 未决③（MENU-EV3 Q2）LAN 房间列表行文本装配（2026-12-06）
FUN_6f2c5c80 逐句：格式串、字段来源、截断/省略处理、与 Q10 statString 解码体（FUN_6f283400）
及 Q11 截断体（FUN_6f2a2540）的调用关系。零桥 capstone 静态钉＋uc_emu32 双真本体（Storm.dll
四序号导入真体执行）。
  R0  目标哈希门＋FUN_6f2c5c80 整函数钉（len 0x149，ret 0xc）
  R1  行装配七站： observers/referees 键选站→FUN_6f090b00 查表(≤0x40)→空回落 ""（cmove）→
      Storm!#578 snprintf(buf2,0x40,"(%u/%u)%s", [this+0xc4],[this+0xbc],名)→Storm!#506
      strlen(buf2)→FUN_6f17fb90(font,&buf2,len,f,&out) 测宽→Storm!#501(行,截断名,0x40)→
      Storm!#503 ×3（" |CFFFED312"／buf2／"|R"）
  R2  截断站：FUN_6f2a2540(src=this+0xc 块首〔局名字符串〕, font, max_w=0.3375−测宽, font_h=f,
      dst, cap=0x40)——max_w 耗尽→fit_chars==0→dst[0]=0 空列（E-0331 Q11 已载）
  R3  两谓词：FUN_6f2c6c20=(adv_flags>>4)&1（GAMELIST_OBSERVERS）、FUN_6f2e0990=(adv_flags>>
      0x16)&1（GAMELIST_REFEREES）——adv_flags=Q10 解码体出参块+0x34；解码源=this+0x48
      （块=this+0xc、块+0x3c=statString，与 Q10 item+0xc+0x3c 记法对合）
  R4  IAT 桩四槽：0x6f94e680=Storm!#501、0x6f94e684=Storm!#503、0x6f94e5c4=Storm!#578、
      0x6f94e750=Storm!#506（Storm 导出序号→VA 0x1503a6c0/ac60/ae30/ab50）
  R5  Storm 真体执行向量（uc_emu32，Storm.dll 镜像）：#578 "(%u/%u)%s" 格式语义；#501/#503
      覆写语义（dst[0] 起前向拷贝＋NUL 收尾＋cap−1 截断）；#506 strlen
用法：
  python -I evidence/parsers/probe_e0331c_menu_ev3_rowtext.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0331c_menu_ev3_rowtext.py --write    # 自检全过才写摘要
  python -I evidence/parsers/probe_e0331c_menu_ev3_rowtext.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
STORM_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0331c-menu-ev3-rowtext.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

STATE = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_pe(path):
    d = open(path, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return d, secs


def va2off(secs, va):
    for _name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit("VA 0x%x 不在任何节内" % va)


def body_bytes(data, secs, va, n):
    return data[va2off(secs, va):va2off(secs, va) + n]


def cstr(data, secs, va, n=64):
    b = body_bytes(data, secs, va, n).split(b"\0", 1)[0]
    return b.decode("ascii", "replace")


def storm_ordinals():
    """Storm.dll 导出序号→入口 VA（#501/#503/#506/#578）。"""
    d = open(STORM_DLL, "rb").read()
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((base + va, vsize, raw, rsize))

    def off(va):
        for sva, vs, raw, rs in secs:
            if sva <= va < sva + min(vs, rs) and raw:
                return raw + (va - sva)
        raise SystemExit("Storm VA 0x%x 越界" % va)
    exp = struct.unpack_from("<I", d, e + 24 + 96)[0]
    eo = off(base + exp)
    ordbase = struct.unpack_from("<I", d, eo + 16)[0]
    afunc = struct.unpack_from("<I", d, eo + 28)[0]
    out = {}
    for o in (501, 503, 506, 578):
        out[o] = base + struct.unpack_from("<I", d, off(base + afunc + 4 * (o - ordbase)))[0]
    return out


def r0(data, secs):
    p("\n§R0 目标与整函数钉")
    sha = hashlib.sha256(data).hexdigest()
    chk("R0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    b = body_bytes(data, secs, 0x6F2C5C80, 0x149)
    sha_b = hashlib.sha256(b).hexdigest()
    chk("R0.body", sha_b == "598774a22ceadda2dd73fcb3305d8a71629ad1ec4035bc966c3dee2c552689ff"
        and b[-3:] == bytes.fromhex("c20c00"),
        "FUN_6f2c5c80 0x6f2c5c80 len=0x149 sha256=%s（尾 ret 0xc）" % sha_b)


def r1(data, secs):
    p("\n§R1 行装配七站")
    txt = {a: t for a, _sz, _hx, t in _disasm(data, secs, 0x6F2C5C80, 0x149)}
    # 站1 键选：FUN_6f2c6c20≠0→GAMELIST_OBSERVERS；否则 FUN_6f2e0990≠0→GAMELIST_REFEREES
    chk("R1.key_obs", txt.get(0x6F2C5CBD) == "mov ecx, 0x6f984fbc"
        and cstr(data, secs, 0x6F984FBC) == "GAMELIST_OBSERVERS",
        "0x6f2c5cbd＝mov ecx,0x6f984fbc；字面量='GAMELIST_OBSERVERS'")
    chk("R1.key_ref", txt.get(0x6F2C5CCF) == "mov ecx, 0x6f984fd0"
        and cstr(data, secs, 0x6F984FD0) == "GAMELIST_REFEREES",
        "0x6f2c5ccf＝mov ecx,0x6f984fd0；字面量='GAMELIST_REFEREES'")
    # 站2 查表：FUN_6f090b00（E-0333 增补 A/B 双表查）(ecx=键, edx=出buf, 栈cap=0x40)
    chk("R1.lookup", txt.get(0x6F2C5CD9) == "call 0x6f090b00"
        and txt.get(0x6F2C5CD4) == "push 0x40"
        and txt.get(0x6F2C5CD6) == "lea edx, [ebp - 0x44]",
        "0x6f2c5cd9＝call FUN_6f090b00（ecx=键、edx=buf@ebp-0x44、cap=0x40）")
    # 站3 空回落：查得空串→cmove 到 0x6f950d90（""）
    got = body_bytes(data, secs, 0x6F2C5CE5, 8).hex()
    chk("R1.fallback", got == "b9900d956f0f44c1" and cstr(data, secs, 0x6F950D90) == "",
        "0x6f2c5ce5＝mov ecx,0x6f950d90;cmove eax,ecx（查得空→回落''；got %s）" % got)
    # 站4 格式化：Storm!#578 snprintf(buf2@ebp-0x84,0x40,"(%u/%u)%s",[esi+0xc4],[esi+0xbc],名)
    chk("R1.fmt", cstr(data, secs, 0x6F984FE4) == "(%u/%u)%s"
        and body_bytes(data, secs, 0x6F2C5D00, 5) == bytes.fromhex("68e44f986f"),
        "格式串 0x6f984fe4='(%u/%u)%s'（0x6f2c5d00 push 站）")
    chk("R1.fmt_args", txt.get(0x6F2C5CFA) == "push dword ptr [esi + 0xc4]"
        and txt.get(0x6F2C5CEE) == "push dword ptr [esi + 0xbc]",
        "实参序（cdecl 右→左）＝0x40,buf2,fmt,[esi+0xc4],[esi+0xbc],名——"
        "首 %u←[this+0xc4]（块+0xb8）、次 %u←[this+0xbc]（块+0xb0，Q10 对合 slots_total 位）")
    chk("R1.snprintf", txt.get(0x6F2C5D08) == "call 0x6f1205d4",
        "0x6f2c5d08＝call 0x6f1205d4＝jmp [0x6f94e5c4]＝Storm!#578（有界格式化）")
    # 站5 strlen＋测宽：eax=Storm!#506 strlen(buf2)→FUN_6f17fb90(ecx=font,edx=&buf2,[esp]=len,f,&out)
    chk("R1.strlen", txt.get(0x6F2C5D33) == "call 0x6f1206e2",
        "0x6f2c5d33＝call 0x6f1206e2＝jmp [0x6f94e750]＝Storm!#506（strlen，仅首参有效）")
    chk("R1.measure", txt.get(0x6F2C5D41) == "call 0x6f17fb90"
        and txt.get(0x6F2C5D3F) == "mov ecx, ebx",
        "0x6f2c5d41＝call FUN_6f17fb90（ecx=font=[ebp+0xc]、edx=&buf2、栈:len,f,[ebp+0x10],"
        "out=&[ebp-0xc8]）——测宽写 [ebp-0xc8]")
    # 站6 截断：FUN_6f2a2540(src=lea ecx,[esi+0xc], edx=font, max_w=0.3375−[ebp-0xc8], font_h=f, dst,0x40)
    chk("R1.const", body_bytes(data, secs, 0x6F986398, 4).hex() == "cdccac3e",
        "常数 0x6f986398＝f32 0.3375（bytes cdccac3e）")
    chk("R1.trunc", txt.get(0x6F2C5D77) == "call 0x6f2a2540"
        and txt.get(0x6F2C5D57) == "lea ecx, [esi + 0xc]"
        and txt.get(0x6F2C5D62) == "movss xmm0, dword ptr [0x6f986398]"
        and txt.get(0x6F2C5D6A) == "subss xmm0, dword ptr [ebp - 0xc8]",
        "0x6f2c5d77＝call FUN_6f2a2540（src=this+0xc 块首局名、font、max_w=0.3375−测宽、"
        "font_h=[ebp+0x10]、dst=ebp-0xc4、cap=0x40）")
    # 站7 四列填装（Storm!#501 覆写一站＋Storm!#503 追加三站）——
    # 行文本＝局名(截断) ＋ " |CFFFED312" ＋ "(cur/max)标签" ＋ "|R"（cap 0x40）
    chk("R1.col501", txt.get(0x6F2C5D86) == "call 0x6f120634"
        and txt.get(0x6F2C5D7C) == "push 0x40",
        "0x6f2c5d86＝call 0x6f120634＝Storm!#501（行,截断名@ebp-0xc4,0x40）＝覆写起点")
    for va, lit, tag in ((0x6F2C5D93, 0x6F984FF0, "色彩头"), (0x6F2C5DA2, None, "buf2"),
                         (0x6F2C5DAF, 0x6F97A41C, "色彩尾")):
        ok = txt.get(va) == "call 0x6f12063a"
        note = "0x%08x＝call 0x6f12063a＝Storm!#503＝有界追加（行,%s,0x40）" % (
            va, ("0x%08x" % lit) if lit else "&buf2")
        if lit is not None:
            ok = ok and ("push 0x%x" % lit) in txt.get(va - 6, "")
        chk("R1.col503_%s" % tag, ok, note)
    chk("R1.color_strings", cstr(data, secs, 0x6F984FF0) == " |CFFFED312"
        and cstr(data, secs, 0x6F97A41C) == "|R",
        "字面量：0x6f984ff0=' |CFFFED312'、0x6f97a41c='|R'——观察者/裁判尾注金色码包裹")


def _disasm(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = False
    out = []
    for ins in md.disasm(data[off:off + nbytes], start_va):
        out.append((ins.address, ins.size, ins.bytes.hex(),
                    "%s %s" % (ins.mnemonic, ins.op_str)))
        if ins.mnemonic == "ret":
            break
    return out


def r2(data, secs):
    p("\n§R3 两谓词（观察者/裁判位）")
    b1 = body_bytes(data, secs, 0x6F2C6C20, 0x62)
    b2 = body_bytes(data, secs, 0x6F2E0990, 0x62)
    chk("R3.obs_src", b1[0x13:0x16] == bytes.fromhex("8d510c"),
        "FUN_6f2c6c20 0x6f2c6c33＝lea edx,[ecx+0xc]（解码源=块=this+0xc；statString 在块+0x3c"
        "＝this+0x48，Q10 item+0xc+0x3c 对合）→call FUN_6f283400(ecx=&out,edx=块)")
    chk("R3.obs_bit", b1[0x3E:0x44] == bytes.fromhex("c1e80483e001") and b1[-1] == 0xC3,
        "FUN_6f2c6c20 0x6f2c6c5e＝shr eax,4;and eax,1——返回 adv_flags bit4"
        "（GAMELIST_OBSERVERS）；解码失败 xor eax,eax；尾 ret")
    chk("R3.ref_bit", b2[0x3E:0x44] == bytes.fromhex("c1e81683e001") and b2[-1] == 0xC3,
        "FUN_6f2e0990 0x6f2e09ce＝shr eax,0x16;and eax,1——返回 adv_flags bit0x16"
        "（GAMELIST_REFEREES）；解码失败 xor eax,eax；尾 ret")


def r4(data, secs):
    p("\n§R4 IAT 桩与 Storm 序号")
    ordva = storm_ordinals()
    for slot, o, va in ((0x6F94E680, 501, 0x6F120634), (0x6F94E684, 503, 0x6F12063A),
                        (0x6F94E5C4, 578, 0x6F1205D4), (0x6F94E750, 506, 0x6F1206E2)):
        got = body_bytes(data, secs, va, 6)
        want = bytes.fromhex("ff25") + struct.pack("<I", slot)
        chk("R4.storm%d" % o, got == want and ordva[o] != 0,
            "0x%08x＝jmp [0x%08x]＝Storm.dll!#%d→真体 0x%08x" % (va, slot, o, ordva[o]))


def r5():
    p("\n§R5 Storm 真体执行向量（Storm.dll 镜像）")
    ordva = storm_ordinals()
    m = UC.Machine(STORM_DLL)

    # Storm!#578 的格式化引擎 0x1503a3f0 委托 MSVCR120!_vsnprintf（真字节调用站 0x1503a423）。
    # 该 CRT 导入按台先例（install_msvcr_math 同型）给最小 Python 实现——被验对象是 Storm
    # 包装体的参转发与有界收尾；%u/%s/%% 展开语义属 CRT 公有行为（格式串字节已 R1 钉）。
    def _vsnprintf_impl(mm, argbase):
        buf = mm.r32(argbase)
        count = mm.r32(argbase + 4)
        fmt_a = mm.r32(argbase + 8)
        va = mm.r32(argbase + 12)
        fmt = mm.r(fmt_a, 96).split(b"\0", 1)[0].decode("ascii", "replace")
        out = bytearray()
        vi = 0
        i = 0
        while i < len(fmt) and len(out) < max(count - 1, 0):
            c = fmt[i]
            if c == "%" and i + 1 < len(fmt):
                n = fmt[i + 1]
                if n == "u":
                    out += str(mm.r32(va + vi * 4) & 0xFFFFFFFF).encode()
                    vi += 1
                    i += 2
                    continue
                if n == "s":
                    pa = mm.r32(va + vi * 4)
                    out += mm.r(pa, 256).split(b"\0", 1)[0]
                    vi += 1
                    i += 2
                    continue
                if n == "%":
                    out += b"%"
                    i += 2
                    continue
            out += c.encode("ascii", "replace")
            i += 1
        if count > 0:
            mm.w(buf, bytes(out[:count - 1]) + b"\0")
        return 4, len(out)

    m.set_import(("MSVCR120.dll", "_vsnprintf"), _vsnprintf_impl)

    def wstr(addr, s, n):
        blob = s.encode("ascii") + b"\0"
        m.w(addr, blob + b"\0" * (n - len(blob)))

    # T1 #578 snprintf(buf,0x40,"(%u/%u)%s",3,8,"OBSERVERS")
    buf = m.alloc(0x40)
    wstr(buf, "X" * 0x3F, 0x40)
    fmt = m.alloc(0x10)
    wstr(fmt, "(%u/%u)%s", 0x10)
    lab = m.alloc(0x10)
    wstr(lab, "OBSERVERS", 0x10)
    eax, _esp = m.call(ordva[578], args=(buf, 0x40, fmt, 3, 8, lab))
    got = m.r(buf, 0x40).split(b"\0", 1)[0]
    chk("R5.snprintf", got == b"(3/8)OBSERVERS",
        "Storm!#578(buf,0x40,\"(%%u/%%u)%%s\",3,8,\"OBSERVERS\")→%r（eax=0x%x）" % (got, eax))
    # T2 #501 覆写语义：dst 预填 'A'*0x40（无 NUL）；src="BC"；cap=8
    dst = m.alloc(0x40)
    m.w(dst, b"A" * 0x40)
    src = m.alloc(8)
    wstr(src, "BC", 8)
    eax, _esp = m.call(ordva[501], args=(dst, src, 8))
    got = m.r(dst, 8)
    chk("R5.501_overwrite", got[:3] == b"BC\0" and got[3:] == b"AAAAA" and eax == 2,
        "Storm!#501(dst,src,8) dst预填'AAA…'→%r——dst[0] 起覆写＋NUL 收尾，尾部原字节保留"
        "；返回拷贝长度 2（eax=0x%x）" % (got, eax))
    # T2b #501 cap 截断：src 10 字符、cap=4 → "012\0"
    dst2 = m.alloc(0x40)
    m.w(dst2, b"A" * 0x40)
    src2 = m.alloc(0x20)
    wstr(src2, "0123456789", 0x20)
    eax, _esp = m.call(ordva[501], args=(dst2, src2, 4))
    got2 = m.r(dst2, 6)
    chk("R5.501_cap", got2[:4] == b"012\0" and got2[4:] == b"AA" and eax == 3,
        "Storm!#501(dst,src,4) src=10字符→%r——cap−1 字符＋NUL@dst[3]；返回 3（eax=0x%x）"
        % (got2, eax))
    # T3 #503 追加语义：dst 有 NUL 串 → 在串尾接续
    dst3 = m.alloc(0x40)
    m.w(dst3, b"Hello\0" + b"A" * 0x3A)
    eax, _esp = m.call(ordva[503], args=(dst3, src, 8))
    got3 = m.r(dst3, 8)
    chk("R5.503_cat", got3[:8] == b"HelloBC\0" and eax == 7,
        "Storm!#503(dst,src,8) dst='Hello'→%r——dst 的 NUL 处接续 src；返回新长度 7"
        "（eax=0x%x）" % (got3, eax))
    dst4 = m.alloc(0x40)
    m.w(dst4, b"\0" + b"A" * 0x3F)
    eax, _esp = m.call(ordva[503], args=(dst4, src, 8))
    got4 = m.r(dst4, 8)
    chk("R5.503_cat_empty", got4[:3] == b"BC\0" and got4[7] == 0 and eax == 2,
        "Storm!#503(dst,src,8) dst空→%r——追加＋cap−1 守卫 NUL@dst[7]；返回 2（eax=0x%x）"
        % (got4, eax))
    dst5 = m.alloc(0x40)
    m.w(dst5, b"A" * 0x40)
    eax, _esp = m.call(ordva[503], args=(dst5, src, 8))
    got5 = m.r(dst5, 8)
    chk("R5.503_cat_nonul", got5 == b"A" * 7 + b"\0" and m.r(src, 3) == b"BC\0" and eax == 7,
        "Storm!#503(dst,src,8) dst 无 NUL→%r——串尾扫描越出 cap ⇒ 不拷贝、仅守卫 NUL@dst[7]"
        "，src 不动；返回 cap−1（eax=0x%x）" % (got5, eax))
    # T4 #506 strlen
    s5 = m.alloc(8)
    wstr(s5, "abcd", 8)
    eax, _esp = m.call(ordva[506], args=(s5,))
    chk("R5.506_strlen", eax == 4, "Storm!#506(\"abcd\")→%d＝strlen" % eax)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    data, secs = load_pe(GAME_DLL)
    p("# E-0331 未决③（MENU-EV3 Q2）LAN 房间列表行文本装配探针")
    p("# 零桥 capstone 静态钉＋uc_emu32 Storm.dll 四序号真体执行")
    r0(data, secs)
    r1(data, secs)
    r2(data, secs)
    r4(data, secs)
    r5()
    text = "\n".join([*BUF, "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])])
    print(text, end="")
    if args.write:
        if STATE["fail"]:
            print("\n-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("\n-- 摘要已写 %s" % SUMMARY_OUT)
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("\n-- --check 不一致（在档 %d 字节 vs 本次 %d 字节）" % (len(want), len(got)),
                  file=sys.stderr)
            return 1
        print("\n-- --check 逐字节一致")
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
