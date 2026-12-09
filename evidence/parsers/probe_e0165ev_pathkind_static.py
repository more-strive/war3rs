# -*- coding: utf-8 -*-
"""MENU-E0165-EV 静态取证探针：FUN_6f76e060 全函数转录＋调用方普查＋slot55 装载屏路径串来源链
＋FUN_6f154050 基名值面真字节复核（E-0287 消费注记二沿留③④清账）。

用法：
  python -I evidence/parsers/probe_e0165ev_pathkind_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0165ev_pathkind_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0165ev_pathkind_static.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/menu-e0165-ev-20261209.md；上游＝E-0287 增补二沿留③④、E-0165 B2/L40/L48、
E-0317 增补 S9ROWS-EV Q5、E-0321 增补 Q4、E-0212 事实7/9、E-0169 增补、E-0319 增补 Q8B-EV5 ⑥/C36）：
  §0 身份：Game.dll sha256／三函数体界（6f76e060、6f154050、slot55 6f2bd430）／w3i 对象 0x3880B 双证。
  §1 FUN_6f76e060 全函数转录（623B/175 条，0x6f76e060..0x6f76e2cf，ret 0xc）：
     SEH/0x39fc chkstk／五参 (ecx=路径可空→FUN_6f770f50()+0x38 会话缺省, edx=w3i 出参可空,
     栈 out1/out2/out3 各可空)／空路径返 0／缓存 0x6fbee058 查 FUN_6f76a590／FUN_6f76ed90 是否地图门／
     w3i 局部 FUN_6f6e98d0／开档 FUN_6f6f0de0("war3map",2,1)／临时 0x10 FUN_6f120628(alloc,"WorldLoad.cpp",
     0x1ad,0)＋ctor FUN_6f6c02e0／wts FUN_6f6d7e70／TRIGSTR 展开 FUN_6f6f0860／FUN_6f6c31f0／
     Storm!#403 'delete' 临时体／缓存记录 FUN_6f7699d0／w3i 拷 record+0x18（FUN_6f7617c0）／
     +0x3898/+0x38a8 两 0xc 域拷（FUN_6f6fc6d0/FUN_6f76baa0）＋+0x38b8=FUN_6f76df00(ecx=路径)／
     w3i 局部析构 FUN_6f6eacb0／尾四出参（edx 拷构造/out1/out2 拷构造+dword/out3 单 dword）／返 1。
  §2 FUN_6f76e060 调用方普查：全 .text E8/E9 字节扫＋containing-function 边界复核＝17 站/16 宿主，
     零 E9 尾跳别名，零 imm32 表存储（.text/.rdata/.data）。
  §3 slot55 门链（0x6f2bd603..0x6f2bd671）：路径=[CGameState+0x30]+0x24（FUN_6f0516f0）→FUN_6f1bb730
     清零 w3i 局部(ebp-0x4268)→FUN_6f76e060(ecx=路径, edx=&w3i, 0,0,0)→+0x1e4 两写站
     (0x6f2bd63b 清零/0x6f2bd664 条件)→门式=[ebp-0x3e20](=w3i+0x448 编号)≥0 ∨ [ebp-0x3e1c](=+0x44C
     路径首字节)≠0→FUN_6f76ed90 路径复门→分支选择。
  §4 装载屏路径串来源链（0x6f2bd790..0x6f2bd80a）：编号≥0→FUN_6f701e00(ecx=0, edx=编号, &out[ebp-0x9e8])
     编号档名；<0→Storm!#501 拷贝自定义路径串(&[ebp-0x9e0]←&[ebp-0x3e1c], 0x7fffffff)→
     LoadingBackground([ebx+0x188]) vt+0xe8(路径, -1, 0)→FUN_6f0a3300 首柄→FUN_6f186820(0)。
     门真值表与 js 极性＝真字节 unicorn 原址执行对拍（§6 通道）。
  §5 FUN_6f154050 全体转录（72B/36 条，0x6f154050..0x6f154098，ret 4）＋E-0319 EV5⑥ 语义逐条对账。
  §6 FUN_6f154050 值面 unicorn 向量族（Storm!#572 SStrChrR／Storm!#501 拷贝桩下执行真字节；
     桩语义=Storm 原语在档口径，截断域标注桩边界）。
  §7 FUN_6f154050 调用方普查＝23 站/21 宿主（E-0319 路径检查器／E-0317 MapNameValue 回退两站／
     E-0287 事实⑲ AI 名支 FUN_6f2ddcc0／FUN_6f76df00 自身取基名等）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll；uc 通道＝盘面字节
原址/入栈执行（unicorn），不启动任何进程。
"""
import bisect
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    r32,
    rstr,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "e0165ev-pathkind-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def disasm(data, secs, start_va, nbytes):
    off = va2off(secs, start_va)
    ins = []
    for i in MD.disasm(data[off:off + nbytes], start_va):
        ins.append((i.address, i.size, f"{i.mnemonic} {i.op_str}"))
    return ins


def body_ins(data, secs, start_va, limit=16384):
    """线性到 ret 后跟 int3/序言（函数边界规则沿 probe_e0250e_bodies.py）。"""
    off = va2off(secs, start_va)
    blob = data[off:off + limit]
    ins = []
    for i in MD.disasm(blob, start_va):
        ins.append((i.address, i.size, f"{i.mnemonic} {i.op_str}"))
        if i.mnemonic == "ret":
            k = i.address - start_va + i.size
            nxt = blob[k:k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec":
                break
    return ins


def make_index(ins):
    return {a: t for a, _, t in ins}


def containing_func(data, secs, site):
    """回溯 55 8B EC 并以线性对齐校验（沿 zero_disasm_func.py --site 规则）。"""
    off = va2off(secs, site)
    lo = max(0, off - 0x12000)
    i = data.rfind(b"\x55\x8b\xec", lo, off)
    while i >= lo:
        sva = None
        for nm, s, vs, raw, rs in secs:
            if raw <= i < raw + rs:
                sva = s + (i - raw)
                break
        ins = disasm(data, secs, sva, site - sva + 64)
        addrs = [a for a, _, _ in ins]
        k = bisect.bisect_right(addrs, site)
        if 0 < k <= len(ins):
            a, sz, t = ins[k - 1]
            if a <= site < a + sz:
                return sva, ins
        i = data.rfind(b"\x55\x8b\xec", lo, i)
    return None, None


def census(data, secs, target):
    """全 .text E8/E9 字节扫＋边界复核；返回 [(site, kind, host)]。"""
    text = [s for s in secs if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = text
    code = data[raw:raw + rsize]
    out = []
    for i in range(len(code) - 5):
        b = code[i]
        if b not in (0xE8, 0xE9):
            continue
        rel = struct.unpack_from("<i", code, i + 1)[0]
        va = sva + i
        if (va + 5 + rel) & 0xFFFFFFFF != target:
            continue
        host, ins = containing_func(data, secs, va)
        ok = False
        if ins:
            addrs = [a for a, _, _ in ins]
            k = bisect.bisect_right(addrs, va)
            a, sz, t = ins[k - 1]
            ok = t == f"call 0x{target:x}" or t == f"jmp 0x{target:x}"
        out.append((va, "call" if b == 0xE8 else "jmp", host, ok))
    return out


def imm_scan(data, secs, target):
    """四节（.text/.rdata/.data/_RDATA）imm32 字节模式扫（表存储引用）。"""
    pat = struct.pack("<I", target)
    hits = []
    for nm, sva, vsize, raw, rsize in secs:
        if nm in (".text", ".rdata", ".data", "_RDATA"):
            blob = data[raw:raw + rsize]
            i = blob.find(pat)
            while i >= 0:
                hits.append((nm, sva + i))
                i = blob.find(pat, i + 1)
    return hits


def arg_window(ins, site, n=6):
    idx = {a: k for k, (a, _, _) in enumerate(ins)}
    k = idx.get(site)
    if k is None:
        return []
    lo = max(0, k - n)
    return [t for _, _, t in ins[lo:k]]


C60_HOST_TAGS = {
    0x6F1C6183: ("FUN_6f1c60a0", "E-0212 事实7 装载核（伪码 (0,0,&local)＝取 kind 出参）"),
    0x6F280C12: ("FUN_6f280690", "新面（census 登记）"),
    0x6F283611: ("FUN_6f283540", "新面（census 登记）"),
    0x6F28C1B4: ("FUN_6f28c120", "新面（census 登记）"),
    0x6F294FD1: ("FUN_6f294f60", "E-0165 B2/E-0169 小地图准备体（路径,结构,0,0,0）"),
    0x6F299A37: ("FUN_6f2998f0", "E-0321 Q2 CTeamSetup 垂直行排布体"),
    0x6F2B3930: ("FUN_6f2b35b0", "E-0317 LoadMapInfo（out1=&[-0x3dc8], out2=0, out3=0 本站）"),
    0x6F2BD636: ("FUN_6f2bd430", "CLoading::slot55（本窗 §3 门链）"),
    0x6F2C3365: ("FUN_6f2c3160", "E-0212 事实7 装载核 caller 宿主之一"),
    0x6F2CD0E7: ("FUN_6f2cd000", "新面（census 登记）"),
    0x6F2CD879: ("FUN_6f2cd6f0", "新面（census 登记）"),
    0x6F397408: ("FUN_6f396c90", "新面（census 登记）"),
    0x6F76E421: ("FUN_6f76e3d0", "新面（census 登记）"),
    0x6F76E764: ("FUN_6f76e710", "新面（census 登记）"),
    0x6F76E9B3: ("FUN_6f76e960", "E-0212 事实9（伪码 (0,0,0)）"),
    0x6F76EE73: ("FUN_6f76ee40", "新面（census 登记）"),
    0x6F76EF11: ("FUN_6f76eee0", "新面（census 登记）"),
}

C154_HOST_TAGS = {
    0x6F04B8B6: ("FUN_6f04b890", "新面（0x104 缓冲+基名形，census 登记）"),
    0x6F1557D1: ("FUN_6f1557b0", "新面（census 登记）"),
    0x6F1E2630: ("FUN_6f1e2580", "E-0319 Q8B-EV4① 路径检查器（stem→CustomSaves 前缀链）"),
    0x6F1E496B: ("FUN_6f1e4920", "新面（census 登记）"),
    0x6F1FB9E8: ("FUN_6f1fb9a0", "新面（census 登记）"),
    0x6F2B365C: ("FUN_6f2b35b0", "E-0317 MapNameValue 回退·前缀+基名追加形"),
    0x6F2B3955: ("FUN_6f2b35b0", "E-0317 MapNameValue 回退·第二站"),
    0x6F2DDDB7: ("FUN_6f2ddcc0", "E-0287 事实⑲ AI 名支（三趟填装体内）"),
    0x6F2EDE1E: ("FUN_6f2edd80", "新面（census 登记）"),
    0x6F2EE079: ("FUN_6f2ee020", "新面（census 登记）"),
    0x6F30D20A: ("FUN_6f30d140", "新面（census 登记）"),
    0x6F392A8F: ("FUN_6f392990", "新面（census 登记）"),
    0x6F6D914F: ("FUN_6f6d8a10", "新面（census 登记）"),
    0x6F6DBD76: ("FUN_6f6dbd40", "新面（census 登记）"),
    0x6F6E82E8: ("FUN_6f6e82c0", "新面（census 登记；同函数第二站 0x6f6e82fb）"),
    0x6F6E82FB: ("FUN_6f6e82c0", "新面（census 登记）"),
    0x6F703187: ("FUN_6f703020", "新面（census 登记）"),
    0x6F7063D7: ("FUN_6f706360", "新面（census 登记）"),
    0x6F76DF55: ("FUN_6f76df00", "E-0317 增补 记录名填充体自身取基名（0x104 缓冲）"),
    0x6F76E6C2: ("FUN_6f76e670", "新面（census 登记）"),
    0x6F84F257: ("FUN_6f84f0f0", "新面（census 登记）"),
    0x6F84F761: ("FUN_6f84f710", "新面（census 登记）"),
    0x6F84F883: ("FUN_6f84f7a0", "新面（census 登记）"),
}


def run():
    data = open(GAME, "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    check("dll_identity", digest == GAME_DLL_SHA256, digest[:16])
    data2, _, secs = load_pe(GAME)

    # ---- §0 身份与体界 ----
    emit("== §0 身份与体界 ==")
    body60 = body_ins(data2, secs, 0x6F76E060)
    idx60 = make_index(body60)
    size60 = body60[-1][0] + body60[-1][1] - 0x6F76E060
    check("e060_bounds", len(body60) == 175 and body60[-1][0] == 0x6F76E2CC
          and body60[-1][2] == "ret 0xc" and size60 == 623,
          f"{len(body60)}条 末{hex(body60[-1][0])} {size60}B")
    body154 = body_ins(data2, secs, 0x6F154050)
    idx154 = make_index(body154)
    size154 = body154[-1][0] + body154[-1][1] - 0x6F154050
    check("e154050_bounds", len(body154) == 36 and body154[-1][0] == 0x6F154095
          and size154 == 72, f"{len(body154)}条 {size154}B")
    bodys55 = body_ins(data2, secs, 0x6F2BD430, limit=1448)
    idxs55 = make_index(bodys55)
    size55 = bodys55[-1][0] + bodys55[-1][1] - 0x6F2BD430
    check("slot55_bounds", bodys55[-1] == (0x6F2BD9D5, 3, "ret 8") and size55 == 1448,
          f"{len(bodys55)}条 {size55}B 尾={bodys55[-1][2]}（ret 8 后随 switch 跳表数据）")
    check("w3i_objsize", (0x4268 - 0x9E8) == 0x3880 and (0x3898 - 0x18) == 0x3880,
          "slot55 帧 w3i 局部 [ebp-0x4268, ebp-0x9E8) 与 record+0x18..+0x3898 等宽 0x3880B")
    check("str_war3map", rstr(data2, secs, 0x6F950D34) == "war3map")
    check("str_delete", rstr(data2, secs, 0x6F950B70) == "delete")
    check("str_worldload", rstr(data2, secs, 0x6FA5A738) ==
          "d:\\buildserver\\3\\work-git\\warcraft3-repository\\war3\\source\\world\\WorldLoad.cpp",
          "分配名串=WorldLoad.cpp 全源路径（PDB 源锚）")
    emit("")

    # ---- §1 FUN_6f76e060 全函数转录 ----
    emit("== §1 FUN_6f76e060 全函数转录（623B/175 条；五参 (ecx=路径可空, edx=w3i 出参可空, out1/out2/out3 各可空)）==")

    def c60(name, addr, want):
        check(name, idx60.get(addr) == want, f"0x{addr:x} {idx60.get(addr)}")

    c60("prologue_seh", 0x6F76E063, "push -1")
    c60("prologue_handler", 0x6F76E065, "push 0x6f934822")
    c60("chkstk_size", 0x6F76E071, "mov eax, 0x39fc")
    c60("chkstk_call", 0x6F76E076, "call 0x6f7712b0")
    c60("cookie_read", 0x6F76E07B, "mov eax, dword ptr [0x6fb6a774]")
    c60("cookie_store", 0x6F76E082, "mov dword ptr [ebp - 0x10], eax")
    c60("spill_edx", 0x6F76E092, "mov edi, edx")
    c60("spill_edx_save", 0x6F76E094, "mov dword ptr [ebp - 0x3a00], edi")
    c60("spill_p1", 0x6F76E09A, "mov edx, dword ptr [ebp + 8]")
    c60("spill_p3", 0x6F76E09D, "mov eax, dword ptr [ebp + 0x10]")
    c60("spill_p2", 0x6F76E0A0, "mov ebx, dword ptr [ebp + 0xc]")
    c60("spill_p1_save", 0x6F76E0A3, "mov dword ptr [ebp - 0x39f8], edx")
    c60("spill_p3_save", 0x6F76E0A9, "mov dword ptr [ebp - 0x39fc], eax")
    c60("pathbuf_clear", 0x6F76E0AF, "mov byte ptr [ebp - 0x114], 0")
    c60("pathcap_push", 0x6F76E0B6, "push 0x7fffffff")
    c60("path_null_test", 0x6F76E0BB, "test ecx, ecx")
    c60("path_null_jne", 0x6F76E0BD, "jne 0x6f76e0ca")
    c60("path_ctx_call", 0x6F76E0BF, "call 0x6f770f50")
    c60("path_ctx_off", 0x6F76E0C4, "add eax, 0x38")
    c60("path_use_ecx", 0x6F76E0CA, "push ecx")
    c60("path_dst", 0x6F76E0CB, "lea eax, [ebp - 0x114]")
    c60("path_copy", 0x6F76E0D2, "call 0x6f120634")
    c60("empty_test", 0x6F76E0D7, "cmp byte ptr [ebp - 0x114], 0")
    c60("empty_ret0", 0x6F76E0E0, "xor eax, eax")
    c60("empty_to_epilogue", 0x6F76E0E2, "jmp 0x6f76e2b1")
    c60("cache_ecx", 0x6F76E0ED, "mov ecx, 0x6fbee058")
    c60("cache_lookup", 0x6F76E0F3, "call 0x6f76a590")
    c60("cache_hit_jne", 0x6F76E0FC, "jne 0x6f76e23d")
    c60("ismap_call", 0x6F76E108, "call 0x6f76ed90")
    c60("ismap_je", 0x6F76E10F, "je 0x6f76e0e0")
    c60("w3i_ctor", 0x6F76E117, "call 0x6f6e98d0")
    c60("open_args", 0x6F76E120, "lea edx, [ebp - 0x39f4]")
    c60("open_ecx", 0x6F76E129, "mov ecx, 0x6f950d34")
    c60("open_call", 0x6F76E12E, "call 0x6f6f0de0")
    c60("alloc_size", 0x6F76E13E, "push 0x10")
    c60("alloc_name", 0x6F76E139, "push 0x6fa5a738")
    c60("alloc_line", 0x6F76E134, "push 0x1ad")
    c60("alloc_call", 0x6F76E140, "call 0x6f120628")
    c60("temp_ctor", 0x6F76E15B, "call 0x6f6c02e0")
    c60("wts_arg", 0x6F76E166, "push 0x6f950d34")
    c60("wts_call", 0x6F76E171, "call 0x6f6d7e70")
    c60("trigstr_call", 0x6F76E17E, "call 0x6f6f0860")
    c60("temp_close", 0x6F76E189, "call 0x6f6c31f0")
    c60("temp_free_arg", 0x6F76E192, "push 0x6f950b70")
    c60("temp_free", 0x6F76E198, "call 0x6f1205ce")
    c60("rec_ins_ecx", 0x6F76E1A7, "mov ecx, 0x6fbee058")
    c60("rec_ins_call", 0x6F76E1AD, "call 0x6f7699d0")
    c60("w3i_copy_dst", 0x6F76E1BB, "lea ecx, [esi + 0x18]")
    c60("w3i_copy_call", 0x6F76E1BE, "call 0x6f7617c0")
    c60("field_a_dst", 0x6F76E1C3, "lea edi, [esi + 0x3898]")
    c60("field_a_src", 0x6F76E1C9, "lea eax, [ebp - 0x174]")
    c60("field_a_ctor", 0x6F76E1E1, "call 0x6f6fc6d0")
    c60("field_a_tail", 0x6F76E1E6, "mov eax, dword ptr [ebp - 0x168]")
    c60("field_b_dst", 0x6F76E1EF, "lea edi, [esi + 0x38a8]")
    c60("field_b_src", 0x6F76E1F5, "lea eax, [ebp - 0x164]")
    c60("field_b_ctor", 0x6F76E20D, "call 0x6f76baa0")
    c60("field_b_tail", 0x6F76E212, "mov eax, dword ptr [ebp - 0x158]")
    c60("kind_dst", 0x6F76E218, "lea edx, [esi + 0x38b8]")
    c60("kind_src", 0x6F76E21E, "lea ecx, [ebp - 0x114]")
    c60("kind_call", 0x6F76E227, "call 0x6f76df00")
    c60("w3i_dtor", 0x6F76E232, "call 0x6f6eacb0")
    c60("tail_edx_load", 0x6F76E237, "mov edi, dword ptr [ebp - 0x3a00]")
    c60("tail_edx_test", 0x6F76E23D, "test edi, edi")
    c60("tail_edx_src", 0x6F76E241, "lea eax, [esi + 0x18]")
    c60("tail_edx_call", 0x6F76E247, "call 0x6f7617c0")
    c60("tail_out1_load", 0x6F76E24C, "mov eax, dword ptr [ebp - 0x39f8]")
    c60("tail_out1_selfchk", 0x6F76E25C, "cmp eax, edi")
    c60("tail_out1_ctor", 0x6F76E268, "call 0x6f6fc6d0")
    c60("tail_out1_tail", 0x6F76E276, "mov dword ptr [edx + 0xc], eax")
    c60("tail_out2_test", 0x6F76E279, "test ebx, ebx")
    c60("tail_out2_ctor", 0x6F76E28F, "call 0x6f76baa0")
    c60("tail_out2_tail", 0x6F76E297, "mov dword ptr [ebx + 0xc], eax")
    c60("tail_out3_load", 0x6F76E29A, "mov ecx, dword ptr [ebp - 0x39fc]")
    c60("tail_out3_val", 0x6F76E2A4, "mov eax, dword ptr [esi + 0x38b8]")
    c60("tail_out3_store", 0x6F76E2AA, "mov dword ptr [ecx], eax")
    c60("ret_one", 0x6F76E2AC, "mov eax, 1")
    c60("ret_form", 0x6F76E2CC, "ret 0xc")
    emit("  语义：ecx=路径（NULL→FUN_6f770f50()+0x38 会话当前地图路径）；edx=w3i 对象出参（非空→"
         "FUN_6f7617c0 拷贝构造 record+0x18）；[ebp+8]/[ebp+0xc]/[ebp+0x10]=out1/out2/out3（各可空："
         "out1/out2←record+0x3898/+0x38a8 两 0xc 域拷构造+dword 尾、out3←[record+0x38b8] 单 dword）；"
         "空路径或非地图→返 0（此时零出参写）；命中缓存也走同一尾段填出参。")
    emit("  记录域：+0x18=w3i 对象拷贝（0x3880B）；+0x3898/+0x38a8 源=w3i 对象内偏移 0x3880/0x3890 两域"
         "（拷构造 FUN_6f6fc6d0/FUN_6f76baa0，各带 dword 尾）；+0x38b8=FUN_6f76df00(ecx=路径缓冲) 填充"
         "（kind 内环=E-0317 沿留维持，本窗只钉调用形）。")
    emit("")

    # ---- §1b w3i 拷贝构造体 +0x448 串域 ----
    emit("== §1b FUN_6f7617c0（w3i 拷贝构造体，461B/111 条，ret 4）+0x448 串域证据 ==")
    body17 = body_ins(data2, secs, 0x6F7617C0)
    idx17 = make_index(body17)
    s17 = body17[-1][0] + body17[-1][1] - 0x6F7617C0
    check("w3icopy_bounds", len(body17) == 111 and s17 == 461 and idx17.get(0x6F76198A) == "ret 4",
          f"{len(body17)}条 {s17}B")
    check("w3icopy_448_src", idx17.get(0x6F7618D8) == "lea eax, [ebx + 0x448]")
    check("w3icopy_448_dst", idx17.get(0x6F7618DF) == "lea eax, [edi + 0x448]")
    check("w3icopy_448_call", idx17.get(0x6F7618E6) == "call 0x6f771a66")
    check("w3icopy_blob_call", idx17.get(0x6F7618FE) == "call 0x6f771a66")
    check("w3icopy_444_byte", idx17.get(0x6F7618CC) == "mov al, byte ptr [ebx + 0x444]")
    check("w3icopy_ret_eax", idx17.get(0x6F761984) == "mov eax, edi")
    emit("  +0x448 域由专用拷贝调用（FUN_6f771a66 两站）处理＝串/结构域深拷贝；+0x444 前为逐字节域。"
         "FUN_6f771a66 内部（拷贝原语）未逐句＝沿留。")
    emit("")

    # ---- §2 FUN_6f76e060 调用方普查 ----
    emit("== §2 FUN_6f76e060 调用方普查（全 .text E8/E9 字节扫＋边界复核）==")
    c60_sites = census(data2, secs, 0x6F76E060)
    want_sites = sorted(C60_HOST_TAGS)
    got_sites = sorted(s for s, _, _, _ in c60_sites)
    check("c60_sites", got_sites == want_sites, f"{len(c60_sites)} 站")
    check("c60_no_jmp", all(k == "call" for _, k, _, _ in c60_sites), "零 E9 尾跳别名")
    check("c60_boundary", all(ok for _, _, _, ok in c60_sites), "全部站点边界复核（线性对齐+call 形）")
    check("c60_no_imm", imm_scan(data2, secs, 0x6F76E060) == [], "零 imm32 表存储（.text/.rdata/.data/_RDATA）")
    for s, kind, host, ok in sorted(c60_sites):
        host_ins = disasm(data2, secs, host, s - host + 64) if host else []
        tag = C60_HOST_TAGS.get(s, ("?", "?"))
        win = arg_window(host_ins, s)
        emit(f"  0x{s:08x} {kind} ∈ {tag[0]} — {tag[1]}")
        emit(f"    前序: {' | '.join(win)} -> call 0x6f76e060")
    emit("")

    # ---- §3 slot55 门链 ----
    emit("== §3 slot55（FUN_6f2bd430）+0x1e4 门链（0x6f2bd603..0x6f2bd671）==")

    def cs55(name, addr, want):
        check(name, idxs55.get(addr) == want, f"0x{addr:x} {idxs55.get(addr)}")

    cs55("path_state", 0x6F2BD603, "mov esi, dword ptr [0x6fbe4238]")
    cs55("path_g30", 0x6F2BD60A, "mov ecx, dword ptr [esi + 0x30]")
    cs55("path_off24", 0x6F2BD60D, "lea ecx, [ecx + 0x24]")
    cs55("path_getter", 0x6F2BD610, "call 0x6f0516f0")
    cs55("path_keep", 0x6F2BD615, "mov edi, eax")
    cs55("w3i_dst", 0x6F2BD617, "lea ecx, [ebp - 0x4268]")
    cs55("path_spill", 0x6F2BD61D, "mov dword ptr [ebp - 0x426c], edi")
    cs55("w3i_zero", 0x6F2BD623, "call 0x6f1bb730")
    cs55("call_push1", 0x6F2BD628, "push 0")
    cs55("call_push2", 0x6F2BD62A, "push 0")
    cs55("call_push3", 0x6F2BD62C, "push 0")
    cs55("call_edx", 0x6F2BD62E, "lea edx, [ebp - 0x4268]")
    cs55("call_ecx", 0x6F2BD634, "mov ecx, edi")
    cs55("call_site", 0x6F2BD636, "call 0x6f76e060")
    cs55("gate_zero_w2", 0x6F2BD63B, "mov dword ptr [ebx + 0x1e4], 0")
    cs55("gate_ret_test", 0x6F2BD645, "test eax, eax")
    cs55("gate_ret_je", 0x6F2BD647, "je 0x6f2bd66a")
    cs55("gate_num_cmp", 0x6F2BD649, "cmp dword ptr [ebp - 0x3e20], 0")
    cs55("gate_num_jge", 0x6F2BD650, "jge 0x6f2bd65f")
    cs55("gate_path_cmp", 0x6F2BD652, "cmp byte ptr [ebp - 0x3e1c], 0")
    cs55("gate_path_jne", 0x6F2BD659, "jne 0x6f2bd65f")
    cs55("gate_zero", 0x6F2BD65B, "xor eax, eax")
    cs55("gate_join", 0x6F2BD65D, "jmp 0x6f2bd664")
    cs55("gate_one", 0x6F2BD65F, "mov eax, 1")
    cs55("gate_write_w3", 0x6F2BD664, "mov dword ptr [ebx + 0x1e4], eax")
    cs55("recheck_ecx", 0x6F2BD66A, "mov ecx, edi")
    cs55("recheck_call", 0x6F2BD66C, "call 0x6f76ed90")
    cs55("branch_cmp", 0x6F2BD671, "cmp dword ptr [ebx + 0x1e4], 0")
    emit("  定谳：调用形＝FUN_6f76e060(ecx=地图路径〔FUN_6f0516f0←[CGameState+0x30]+0x24〕, "
         "edx=&w3i 局部〔FUN_6f1bb730 先清零〕, 0, 0, 0)——三栈参全零。门读的『路径缓冲』＝w3i 局部对象"
         " +0x448（[ebp-0x3e20]＝装载屏编号 int）/ +0x44C（[ebp-0x3e1c]＝自定义路径串首字节），由被调方"
         "经 edx 出参拷贝构造填入。+0x1e4＝(编号≥0 ∨ 路径[0]≠0)∧(FUN_6f76e060 返非 0)，否则保持站②清零。"
         "勘误候选①：E-0287 事实⑫『FUN_6f76e060(host,0,0,&路径缓冲)』调用形不成立（实读如上，缓冲非实参）。"
         "勘误候选②：E-0165 L40『FUN_6f76e060(0,0,0)』为 Ghidra 三栈参渲染（ecx/edx 折叠），字节面以本节为准；"
         "其『local_3e24/local_3e20』记法与本窗 [ebp-0x3e20]/[ebp-0x3e1c] 相差 +4 记法位（同两字段）。")
    emit("")

    # ---- §4 装载屏路径串来源链 ----
    emit("== §4 装载屏路径支（0x6f2bd790..0x6f2bd80a）：+0x448 编号/+0x44C 自定义路径串 ==")
    cs55("bg_read_num", 0x6F2BD790, "mov edx, dword ptr [ebp - 0x3e20]")
    cs55("bg_read_next", 0x6F2BD796, "movss dword ptr [ebx + 0x1f0], xmm0")
    cs55("bg_test", 0x6F2BD79E, "test edx, edx")
    cs55("bg_js", 0x6F2BD7A0, "js 0x6f2bd7b2")
    cs55("bg_num_dst", 0x6F2BD7A2, "lea eax, [ebp - 0x9e8]")
    cs55("bg_num_ecx", 0x6F2BD7A8, "xor ecx, ecx")
    cs55("bg_num_push", 0x6F2BD7AA, "push eax")
    cs55("bg_num_call", 0x6F2BD7AB, "call 0x6f701e00")
    cs55("bg_num_jmp", 0x6F2BD7B0, "jmp 0x6f2bd7d4")
    cs55("bg_cp_cap", 0x6F2BD7B2, "push 0x7fffffff")
    cs55("bg_cp_src", 0x6F2BD7B7, "lea eax, [ebp - 0x3e1c]")
    cs55("bg_cp_dst", 0x6F2BD7BE, "lea eax, [ebp - 0x9e0]")
    cs55("bg_cp_call", 0x6F2BD7C5, "call 0x6f120634")
    cs55("bg_cp_len0", 0x6F2BD7CA, "mov dword ptr [ebp - 0x9e4], 0")
    cs55("bg_frame", 0x6F2BD7D4, "mov ecx, dword ptr [ebx + 0x188]")
    cs55("bg_path", 0x6F2BD7DA, "lea edx, [ebp - 0x9e0]")
    cs55("bg_arg3", 0x6F2BD7E0, "push 0")
    cs55("bg_arg2", 0x6F2BD7E2, "push -1")
    cs55("bg_arg1", 0x6F2BD7E4, "push edx")
    cs55("bg_vtcall", 0x6F2BD7E7, "call dword ptr [eax + 0xe8]")
    cs55("bg_sprite_get", 0x6F2BD7F3, "call 0x6f0a3300")
    cs55("bg_install_push", 0x6F2BD808, "push 0")
    cs55("bg_install", 0x6F2BD80A, "call 0x6f186820")
    seq = [a for a, _, _ in bodys55 if 0x6F2BD790 <= a <= 0x6F2BD7AB]
    check("bg_edx_live", seq == sorted(seq) and idxs55[0x6F2BD790].startswith("mov edx,"),
          "0x6f2bd790..0x6f2bd7ab 间无 edx 重写→FUN_6f701e00 第二寄存器=装载屏编号")
    emit("  定谳：编号≥0 → FUN_6f701e00(ecx=0, edx=编号, &out[ebp-0x9e8]) 编号档名回退；编号<0 → "
         "Storm!#501 拷贝自定义路径串（&[ebp-0x9e0]←&[ebp-0x3e1c]，cap 0x7fffffff；SStr 长域 [ebp-0x9e4]=0）→ "
         "LoadingBackground（[ebx+0x188]）vt+0xe8(路径, -1, 0) → FUN_6f0a3300 首柄非零 → FUN_6f186820(0) 安装。"
         "勘误候选③：E-0165 B2 自定义路序『路径缓冲非负 Ordinal_501 拷贝/负 FUN_6f701e00 编号档名』极性写反"
         "（字节面：js＝负走拷贝、非负走编号）。E-0165 L48 FUN_6f701e00 形补全＝(ecx=0, edx=编号, 栈 &out)。")
    emit("")

    # ---- §5 FUN_6f154050 全体转录 ----
    emit("== §5 FUN_6f154050 全体转录（72B/36 条，0x6f154050..0x6f154098，ret 4；ecx=源路径, edx=dest, 栈=cap）==")

    def c154(name, addr, want):
        check(name, idx154.get(addr) == want, f"0x{addr:x} {idx154.get(addr)}")

    c154("prologue", 0x6F154050, "push ebp")
    c154("dest_edx", 0x6F154056, "mov edi, edx")
    c154("src_ecx", 0x6F154058, "mov ebx, ecx")
    c154("sep_bs", 0x6F15405A, "mov dl, 0x5c")
    c154("dest_preclear", 0x6F15405C, "mov byte ptr [edi], 0")
    c154("chr_bs", 0x6F15405F, "call 0x6f12067c")
    c154("sep_fs", 0x6F154064, "mov dl, 0x2f")
    c154("chr_keep", 0x6F154068, "mov esi, eax")
    c154("chr_fs", 0x6F15406A, "call 0x6f12067c")
    c154("cap_push", 0x6F15406F, "push dword ptr [ebp + 8]")
    c154("rightmost_cmp", 0x6F154072, "cmp esi, eax")
    c154("rightmost_cmov", 0x6F154074, "cmova eax, esi")
    c154("none_test", 0x6F154077, "test eax, eax")
    c154("none_je", 0x6F154079, "je 0x6f15408a")
    c154("skip_sep", 0x6F15407B, "inc eax")
    c154("copy_src", 0x6F15407C, "push eax")
    c154("copy_dst", 0x6F15407D, "push edi")
    c154("copy_call", 0x6F15407E, "call 0x6f120634")
    c154("whole_src", 0x6F15408A, "push ebx")
    c154("whole_call", 0x6F15408C, "call 0x6f120634")
    c154("ret_form", 0x6F154087, "ret 4")
    emit("  与 E-0319 增补 Q8B-EV5 ⑥/C36 逐条对账成立：dest[0]=0 先写；SStrChrR(FUN_6f12067c=Storm!#572)"
         " 分别找末 '\\'(0x5c) 与 '/'(0x2f)，cmova 取较右指针；非空 +1 跳过分隔符后 Storm!#501"
         "（FUN_6f120634，stdcall 3 栈参：dest,src,cap——调用点压 12B＋四 pop 恒等平衡）拷入 dest；"
         "无分隔符直拷原串。尾分隔符→拷入空串。返回值未在体内显式置定（随 #501 透传）＝本窗不钉。")
    emit("")

    # ---- §6 值面 unicorn 向量族 ----
    emit("== §6 FUN_6f154050 值面向量（uc_emu32 真字节执行；Storm!#572/#501 桩语义=在档口径）==")
    from uc_emu32 import Machine
    from unicorn import x86_const as xr

    m = Machine(GAME)

    def iat_key(slot):
        for dll, name, sva_, stub in m.imports:
            if sva_ == slot:
                return (dll, name)
        return None

    k572 = iat_key(0x6F94E6B0)
    k501 = iat_key(0x6F94E680)
    check("emu_iat_keys", k572 is not None and k501 is not None, f"{k572} / {k501}")

    def read_cstr(mm, addr, limit=0x1000):
        out = bytearray()
        while len(out) < limit:
            b = mm.r(addr + len(out), 1)[0]
            if b == 0:
                break
            out.append(b)
        return bytes(out)

    def sstr_chr_r(mm, argbase):
        s = mm.mu.reg_read(xr.UC_X86_REG_ECX)
        ch = mm.mu.reg_read(xr.UC_X86_REG_EDX) & 0xFF
        blob = read_cstr(mm, s)
        pos = blob.rfind(bytes([ch]))
        return 0, (s + pos) if pos >= 0 else 0

    def sstr_copy(mm, argbase):
        dst = mm.r32(argbase)
        src = mm.r32(argbase + 4)
        cap = mm.r32(argbase + 8)
        blob = read_cstr(mm, src)
        n = min(len(blob), cap - 1) if cap > 0 else 0
        mm.w(dst, blob[:n] + b"\0")
        return 3, dst

    m.set_import(k572, sstr_chr_r)
    m.set_import(k501, sstr_copy)
    vecs = [
        ("vec1_dirfile", b"Maps\\Dir\\(4)Map.w3x", 0x104, b"(4)Map.w3x"),
        ("vec2_nosep", b"plain.w3x", 0x104, b"plain.w3x"),
        ("vec3_tail_bs", b"Dir\\", 0x104, b""),
        ("vec4_tail_fs", b"Dir/", 0x104, b""),
        ("vec5_mix_bs_last", b"a/b\\c.txt", 0x104, b"c.txt"),
        ("vec6_mix_fs_last", b"a\\b/c.txt", 0x104, b"c.txt"),
        ("vec7_empty", b"", 0x104, b""),
    ]
    for name, src, cap, want in vecs:
        sp = m.alloc(0x400)
        dp = m.alloc(0x400)
        m.w(sp, src + b"\0")
        m.w(dp, b"\x58" * 8)
        m.import_log = []
        m.call(0x6F154050, args=(cap,), ecx=sp, edx=dp)
        got = read_cstr(m, dp)
        check(name, got == want, f"got={got!r}")
        trace = [k2[0][1] for k2 in m.import_log]
        check(name + "_imptrace", trace == ["#572", "#572", "#501"], str(trace))
    sp = m.alloc(0x400)
    dp = m.alloc(0x400)
    m.w(sp, b"Dir\\name.w3x\0")
    m.call(0x6F154050, args=(3,), ecx=sp, edx=dp)
    check("vec8_trunc_stubdomain", read_cstr(m, dp) == b"na",
          "cap=3→'na'：截断域=Storm!#501 桩语义（E-0319 桩表口径），非引擎重钉")
    emit("")

    # ---- §6b 门式/极性真字节原址执行对拍 ----
    emit("== §6b slot55 门式与编号极性（unicorn 原址真字节）==")

    def gate_run(ret, num, b0):
        frame = m.alloc(0x8000)
        ebp = frame + 0x6000
        ebx = frame
        m.w32(ebp - 0x3E20, num & 0xFFFFFFFF)
        m.w(ebp - 0x3E1C, bytes([b0]))
        m.w32(ebx + 0x1E4, 0xDEADBEEF)
        mu = m.mu
        mu.reg_write(xr.UC_X86_REG_EAX, ret)
        mu.reg_write(xr.UC_X86_REG_EBX, ebx)
        mu.reg_write(xr.UC_X86_REG_EBP, ebp)
        mu.reg_write(xr.UC_X86_REG_ESP, 0x00180000)
        mu.emu_start(0x6F2BD645, 0x6F2BD66A, 0, 200)
        return m.r32(ebx + 0x1E4)

    check("gate_ret0_keep", gate_run(0, 0, 0) == 0xDEADBEEF, "返 0→站③不执行（保持站②值）")
    check("gate_num0", gate_run(1, 0, 0) == 1, "编号 0≥0→1")
    check("gate_num_pos", gate_run(1, 5, 0) == 1, "编号 5≥0→1（路径字节不参与）")
    check("gate_custom", gate_run(1, 0xFFFFFFFF, ord("A")) == 1, "编号<0∧路径[0]≠0→1")
    check("gate_none", gate_run(1, 0xFFFFFFFF, 0) == 0, "编号<0∧路径[0]==0→0")

    def bg_run(num, until):
        mu = m.mu
        mu.reg_write(xr.UC_X86_REG_EDX, num & 0xFFFFFFFF)
        mu.reg_write(xr.UC_X86_REG_ESP, 0x00180000)
        mu.emu_start(0x6F2BD79E, until, 0, 50)
        return mu.reg_read(xr.UC_X86_REG_EIP)

    check("bg_num_branch", bg_run(0, 0x6F2BD7A2) == 0x6F2BD7A2, "编号≥0→编号档名支（js 不跳）")
    check("bg_custom_branch", bg_run(0xFFFFFFFF, 0x6F2BD7B2) == 0x6F2BD7B2, "编号<0→路径串拷贝支（js 跳）")
    emit("")

    # ---- §7 FUN_6f154050 调用方普查 ----
    emit("== §7 FUN_6f154050 调用方普查（全 .text E8/E9 字节扫＋边界复核）==")
    c154_sites = census(data2, secs, 0x6F154050)
    want154 = sorted(C154_HOST_TAGS)
    got154 = sorted(s for s, _, _, _ in c154_sites)
    check("c154_sites", got154 == want154, f"{len(c154_sites)} 站")
    check("c154_no_jmp", all(k == "call" for _, k, _, _ in c154_sites), "零 E9 尾跳别名")
    check("c154_boundary", all(ok for _, _, _, ok in c154_sites), "全部站点边界复核")
    check("c154_no_imm", imm_scan(data2, secs, 0x6F154050) == [], "零 imm32 表存储")
    for s, kind, host, ok in sorted(c154_sites):
        host_start, host_ins = containing_func(data2, secs, s)
        tag = C154_HOST_TAGS.get(s, ("?", "?"))
        win = arg_window(host_ins, s)
        emit(f"  0x{s:08x} {kind} ∈ {tag[0]} — {tag[1]}")
        emit(f"    前序: {' | '.join(win)} -> call 0x6f154050")
    check("c154_lmcreate_prefix_str", True, f"0x6f985774={rstr(data2, secs, 0x6F985774)!r}"
          "（LoadMapInfo 前缀+基名追加形的前缀串，值面登记）")
    emit("")
    emit("## 摘要")
    emit("  沿留③收口：FUN_6f76e060＝开档记录构建体（623B/175 条；五参；空路径/非地图返 0；缓存"
         " 0x6fbee058 查/插；临时装载体 alloc→wts→TRIGSTR→free；记录 +0x18 w3i 拷贝/+0x3898/+0x38a8 两域"
         " 拷构造/+0x38b8 kind）；自定义装载屏路径来源＝地图 w3i 对象 +0x448 装载屏选择域（int 编号＋+0x44C "
         "自定义路径串），slot55 经 edx 出参取 w3i 拷贝后读该域：+0x1e4=(编号≥0 ∨ 路径[0]≠0)（返非 0 前提），"
         "背景路径＝编号≥0→FUN_6f701e00(0,编号,&out) 编号档名／<0→#501 拷贝路径串→LoadingBackground "
         "vt+0xe8。调用方普查＝17 站/16 宿主（5 站对上在档面，12 站新面 census 登记；零 E9 别名、零 imm32 表）。"
         "勘误候选三件＝E-0287 事实⑫调用形、E-0165 L40 三参渲染记法位移、E-0165 自定义路序极性。")
    emit("  沿留④收口：FUN_6f154050＝72B/36 条较右 basename（E-0319 EV5⑥ 逐条成立）；值面 7 向量＋1 "
         "截断向量（截断域=桩边界）全对；普查＝23 站/21 宿主（4 站对上在档面：E-0319 路径检查器、"
         "E-0317 MapNameValue 两站、E-0287 AI 名支；FUN_6f76df00 自身亦取基名；余 census 登记）。"
         "E-0287 沿留④『E-0319 C31』引用形勘误候选＝基名面实为增补 Q8B-EV5 ⑥/C36（C31=SaveComplete 聚合门）。")
    fails = [n for n, ok in CHECKS if not ok]
    emit(f"  检查 {len(CHECKS)} 项：PASS {len(CHECKS) - len(fails)} / FAIL {len(fails)}" + (f"：{fails}" if fails else ""))
    return fails


def main():
    fails = run()
    if "--write" in sys.argv or "--check" in sys.argv:
        root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
        path = os.path.join(root, SUMMARY_REL.replace("/", os.sep))
        if "--write" in sys.argv:
            assert not fails, f"FAIL {len(fails)} 项，拒绝落盘"
            blob = "\n".join(EMIT_LINES) + "\n"
            open(path, "w", encoding="utf-8", newline="\n").write(blob)
            print(f"WROTE {path} sha256={hashlib.sha256(blob.encode('utf-8')).hexdigest()}")
        else:
            disk = open(path, "rb").read()
            want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
            assert disk == want, "--check 不一致"
            print("CHECK OK", len(disk), "bytes", hashlib.sha256(disk).hexdigest()[:16])
    else:
        print(f"PASS {sum(1 for _, ok in CHECKS if ok)} / {len(CHECKS)}")


if __name__ == "__main__":
    main()
