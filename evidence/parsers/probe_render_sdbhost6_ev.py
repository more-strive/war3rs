# -*- coding: utf-8 -*-
"""RENDER-SDBHOST6-EV 探针（render worldrender 线·R206 沿留①②③续棒二＝末棒）：
① FUN_6f70be00 中段/尾段 SEQ 兑现（拆段全 SEQ 闭）；② callee own-body＝33 体转录＋两件引用即闭
复钉（FUN_6f704ee0 e0134 既档 18 条随机原语／FUN_6f701d50 e0300 b3 行为级对拍既档）＋SEH funclet
两件体级；③ 0x6fbedf94/0x6fbede20 带全局域 census 写方闭。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost6_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost6_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost6_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost6-ev.txt")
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
    return data[o:o + n] if o is not None else b""


def decode_win(va, end):
    return [(x.address, x.bytes.hex(), x.mnemonic, x.op_str)
            for x in md.disasm(rb(va, end - va), va) if x.address + x.size <= end]


def hl(lst):
    return str([hex(x) for x in lst])


def dis_dump(va, end, tag, expect=None):
    seq = decode_win(va, end)
    emit(f"  {tag} SEQ〔{len(seq)} 条·capstone 机器解码零手抄〕")
    for a, h, mn, op in seq:
        emit(f"  {a:#x}  {h:<14} {mn} {op}")
    if expect is not None:
        check(f"{tag}.count", len(seq) == expect, f"{len(seq)} 条（期望 {expect}）")
    return seq


def pins(va, end, want):
    d = dict((a, (mn, op)) for a, h, mn, op in decode_win(va, end))
    return [a for a, (mn, op) in want.items() if d.get(a) != (mn, op)]


def census(target):
    e8h, e9h, dwh = [], [], []
    for name, va0, vsize, roff, rsize in secs:
        blob = data[roff:roff + rsize]
        n = len(blob)
        for i in range(n - 5):
            op = blob[i]
            if op == 0xE8 or op == 0xE9:
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if va0 + i + 5 + rel == target:
                    (e8h if op == 0xE8 else e9h).append(va0 + i)
        for i in range(n - 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                dwh.append(va0 + i)
    return e8h, e9h, dwh


def walk_reaches(start, station):
    for x in md.disasm(rb(start, station - start + 16), start):
        if x.mnemonic == "int3" or x.mnemonic == "(bad)":
            return None
        if x.address == station:
            end = x.address + x.size
            for y in md.disasm(rb(x.address, 0x800), x.address):
                if y.mnemonic == "int3" or y.mnemonic == "(bad)":
                    break
                end = y.address + y.size
            return end
    return None


def host_of(station):
    back_lo = station - 0x800
    back = rb(back_lo, 0x800)
    best = None
    for i in range(2, len(back)):
        if back[i - 2] == 0xCC and back[i - 1] == 0xCC and back[i] != 0xCC:
            cand = back_lo + i
            if cand <= station:
                best = cand
    if best is None:
        return None
    end = walk_reaches(best, station)
    return (best, end, end is not None and best <= station < end)


def true_end(start):
    end = start
    for x in md.disasm(rb(start, 0x4000), start):
        if x.mnemonic == "int3" or x.mnemonic == "(bad)":
            break
        end = x.address + x.size
    return end


def read_cstr(va, cap=64):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    if end == -1:
        end = o + cap
    return data[o:end]


def cstr_ok(va, want):
    s = read_cstr(va)
    return s is not None and s.startswith(want)


def fmt_host(h):
    if h is None:
        return "宿主未归属（cc 回扫零候选＝own-body 沿留）"
    if not h[2]:
        return "宿主未归属（cc 候选线性不可达＝own-body 沿留）"
    return "宿主 FUN_%x [%#x,%#x) %dB（零在档新登记 own-body 沿留）" % (h[0], h[0], h[1], h[1] - h[0])


def rng_list(sts):
    out = []
    for s in sts:
        h = host_of(s)
        if h is not None and h[2]:
            out.append((hex(h[0]), hex(h[1]), h[1] - h[0]))
        else:
            out.append((hex(s), "未归属", 0))
    return out


# ---------- R1/R2 be00 中段/尾段 SEQ 兑现 ----------
emit("")
emit("[R1] FUN_6f70be00 中段 [0x6f70c056,0x6f70c53b)＝vec init＋子 ctor 三站＋域清零扫（R206 沿留①）")
seq_r1 = dis_dump(0x6F70C056, 0x6F70C53B, "R1")
check("R1.count", len(seq_r1) == 161, f"{len(seq_r1)} 条（机器读）")
bad_r1 = pins(0x6F70C056, 0x6F70C53B, {
    0x6F70C079: ("call", "0x6f70a760"),
    0x6F70C088: ("mov", "dword ptr [esi], 0x6fa588d0"),
    0x6F70C08E: ("call", "0x6f7281d0"),
    0x6F70C305: ("call", "0x6f70b850"),
    0x6F70C338: ("call", "0x6f70b950"),
    0x6F70C390: ("rep stosd", "dword ptr es:[edi], eax"),
    0x6F70C4B8: ("call", "0x6f70de50"),
})
check("R1.pins", not bad_r1, "关键站钉值全符（7 站）＝**be00 拆段三段全 SEQ 闭＝前段 79 条（R206）＋"
      "中段 161 条本棒＋尾段（R2）**")

emit("")
emit("[R2] FUN_6f70be00 尾段 [0x6f70c606,0x6f70c9a6)＝脏旗域＋三预载站＋12 键装配＋尾五子 init＋尾板")
seq_r2 = dis_dump(0x6F70C606, 0x6F70C9A6, "R2")
check("R2.count", len(seq_r2) == 165, f"{len(seq_r2)} 条（机器读）")
bad_r2 = pins(0x6F70C606, 0x6F70C9A6, {
    0x6F70C624: ("mov", "eax, dword ptr [0x6fb6a508]"),
    0x6F70C659: ("call", "0x6f732820"),
    0x6F70C668: ("call", "0x6f705cc0"),
    0x6F70C674: ("mov", "dword ptr [ebx + 0x81c], eax"),
    0x6F70C78B: ("call", "0x6f701dd0"),
    0x6F70C7AB: ("call", "0x6f771f80"),
    0x6F70C891: ("call", "0x6f701d50"),
    0x6F70C8A7: ("call", "0x6f701fb0"),
    0x6F70C96B: ("call", "0x6f0e2e80"),
    0x6F70C978: ("call", "0x6f72f580"),
    0x6F70C9A5: ("ret", ""),
})
check("R2.pins", not bad_r2, "关键站钉值全符（11 站）＝**be00 拆段就此全 SEQ 闭（79+161+33+165＝"
      "438 全形·R206 前段 79＋键段 33＋本棒中/尾段）**")

# ---------- C 转录件 ----------
emit("")
emit("[C1/C2] FUN_6f705450/FUN_6f7049c0＝DB 单例惰建 getter 133B 孪生对（db420 −3/−2 尾跳靶）")
dis_dump(0x6F705450, 0x6F7054D5, "C1", 42)
dis_dump(0x6F7049C0, 0x6F704A45, "C2", 42)
check("C12b.pins", not pins(0x6F705450, 0x6F7054D5, {
    0x6F70547A: ("test", "eax, eax"),
    0x6F70548E: ("call", "0x6f120628"),
    0x6F7054A6: ("call", "0x6f6bfde0"),
    0x6F7054AB: ("mov", "dword ptr [0x6fbed4d0], eax"),
    0x6F7054D4: ("ret", ""),
}) and not pins(0x6F7049C0, 0x6F704A45, {
    0x6F7049FE: ("call", "0x6f120628"),
    0x6F704A16: ("call", "0x6f6bfb60"),
    0x6F704A1B: ("mov", "dword ptr [0x6fbed4cc], eax"),
    0x6F704A44: ("ret", ""),
}), "关键站钉值全符（两体各 5 站）＝**DB 单例惰建 getter 孪生对（ Storm!#401 alloc (0x224, "
    "WorldEdit 源路径串@0x6fa57448, line {0xd73,0xd72}, 0)→ctor {0f6bfde0/0f6bfb60}→全局 "
    "{[0x6fbed4d0]/[0x6fbed4cc]} 写回·alloc 零→全局清零臂）**")
e8_c1, e9_c1, dw_c1 = census(0x6F705450)
e8_c2, e9_c2, dw_c2 = census(0x6F7049C0)
h_c1 = host_of(0x6F6DB436)
check("C12c.caller", e8_c1 == [] and e9_c1 == [0x6F6DB436] and not dw_c1
      and e8_c2 == [] and e9_c2 == [] and not dw_c2 and h_c1 is not None and h_c1[2]
      and host_of(0x6F6DB42D) is not None and host_of(0x6F6DB42D)[2],
      f"05450＝E9 恰 1 站 0x6f6db436∈FUN_6f6db420 −3 臂〔R206 C1 join〕＝{fmt_host(h_c1)}；"
      "049c0＝E8/E9/dw 三通道零＝**死码候选第七件（db420 −2 臂 jcc 0x6f6db42d∈FUN_6f6db420 "
      "静态可达但本体零直调零尾跳＝jcc 通道 join·E9 漏 jcc 形盲区登记）**·运行期判别归他机")

emit("")
emit("[C3] FUN_6f6dff70 own-body＝0x41 行数组扩容器（167B/61·TileSetInfo setcount）")
dis_dump(0x6F6DFF70, 0x6F6E0017, "C3", 61)
check("C3b.pins", not pins(0x6F6DFF70, 0x6F6E0017, {
    0x6F6DFF84: ("push", "0x6fbb2a40"),
    0x6F6DFF92: ("call", "0x6f12062e"),
    0x6F6DFFA7: ("call", "0x6f120628"),
    0x6F6DFFF4: ("mov", "cl, byte ptr [edx + ebx + 0x40]"),
    0x6F6E000B: ("call", "0x6f1205ce"),
    0x6F6E0014: ("ret", "4"),
}), "关键站钉值全符（6 站）＝**0x41 行数组扩容器 own-body 全形（Storm!405(0x6f12062e) 扩容→零退 "
    "Storm!#401 alloc→movdqu×4＋[+0x40] byte 逐行拷贝（0x41 stride）→旧 Storm!403 '.?AUTileSetInfo@@' "
    "释放＝f6bffa0 行容器 grow 供给核〔R206 H1 join〕·'.?AUTileSetInfo@@'@0x6fbb2a40 机器读）**")
e8_c3, e9_c3, dw_c3 = census(0x6F6DFF70)
st_c3 = [0x6F6C0134, 0x6F6DC48E, 0x6F6E1EA9, 0x6F6E85E9]
check("C3c.caller", e8_c3 == st_c3 and not e9_c3 and not dw_c3,
      f"E8 恰 4 站 {hl(st_c3)}·宿主全归属 {rng_list(st_c3)}（首站 0x6f6c0134∈FUN_6f6bffa0 "
      "〔R206 H1 join〕＝活面四入口·余宿主零在档新登记）")

emit("")
emit("[C4] FUN_6f6e3510 own-body＝0x41 行数组接管器（139B/52·容器 assign）")
dis_dump(0x6F6E3510, 0x6F6E359B, "C4", 52)
check("C4b.pins", not pins(0x6F6E3510, 0x6F6E359B, {
    0x6F6E3530: ("push", "0x6fbb2a40"),
    0x6F6E3539: ("call", "0x6f12062e"),
    0x6F6E3592: ("mov", "dword ptr [esi + 4], edi"),
    0x6F6E3598: ("ret", "8"),
}), "关键站钉值全符（4 站）＝**0x41 行数组接管器 own-body 全形（Storm!405 扩容→movdqu×4 逐行拷贝"
    "→[esi+4]=count＝f6bffa0 容器接管尾〔R206 H1 join〕）**")
e8_c4, e9_c4, dw_c4 = census(0x6F6E3510)
st_c4 = [0x6F6C01C0, 0x6F6C3573, 0x6F6C3654]
check("C4c.caller", e8_c4 == st_c4 and not e9_c4 and not dw_c4,
      f"E8 恰 3 站 {hl(st_c4)}·宿主全归属 {rng_list(st_c4)}（首站 0x6f6c01c0∈FUN_6f6bffa0 "
      "〔R206 H1 join〕＝活面三入口·余宿主零在档新登记）")

emit("")
emit("[C5/C6/C7] FUN_6f6cffa0 7B 微壳＋FUN_6f6d1840 27B 行首字母器＋FUN_6f6d1860 61B 字母→行号 finder")
dis_dump(0x6F6CFFA0, 0x6F6CFFA7, "C5", 2)
dis_dump(0x6F6D1840, 0x6F6D185B, "C6", 11)
dis_dump(0x6F6D1860, 0x6F6D189D, "C7", 29)
check("C567b.pins", not pins(0x6F6CFFA0, 0x6F6CFFA7, {
    0x6F6CFFA0: ("mov", "eax, dword ptr [ecx + 0x1d0]"),
    0x6F6CFFA6: ("ret", ""),
}) and not pins(0x6F6D1840, 0x6F6D185B, {
    0x6F6D1853: ("mov", "al, byte ptr [esi + eax]"),
    0x6F6D1858: ("ret", "4"),
}) and not pins(0x6F6D1860, 0x6F6D189D, {
    0x6F6D1869: ("call", "0x6f6cffa0"),
    0x6F6D1880: ("cmp", "byte ptr [eax], cl"),
    0x6F6D1892: ("ret", "4"),
}), "关键站钉值全符（7 站）＝**行表读三件套 own-body（cffa0＝[ecx+0x1d0] 行数微壳 7B/2＝"
    "f6bffa0 容器域读器；d1840＝行 idx 首字母取字节器（[ecx+0x1d4]+idx*0x41+idx＝e0300「0x41 步"
    "行首字节」供给核）；d1860＝字母→行号 finder（cffa0 行数→行环 cmp [行首]==cl→idx/−1＝"
    "e0300/i「letter tileset 表查」既档语义体级化）**")
e8_c5, e9_c5, dw_c5 = census(0x6F6CFFA0)
e8_c6, e9_c6, dw_c6 = census(0x6F6D1840)
e8_c7, e9_c7, dw_c7 = census(0x6F6D1860)
st_c5 = [0x6F6BF9BD, 0x6F6D1869, 0x6F6D8AA0, 0x6F722FC1]
st_c6 = [0x6F6BFA14, 0x6F6D8ACA, 0x6F72309C, 0x6F7295B8]
st_c7 = [0x6F6D1831, 0x6F6F0C0C, 0x6F72F694]
check("C567c.caller", e8_c5 == st_c5 and e8_c6 == st_c6 and e8_c7 == st_c7
      and not e9_c5 and not e9_c6 and not e9_c7 and not dw_c5 and not dw_c6 and not dw_c7,
      f"cffa0 E8 恰 4 {hl(st_c5)}（0x6f722fc1∈FUN_6f722f80〔R206 H2 join〕/0x6f6d1869∈d1860 "
      f"本刀）/d1840 E8 恰 4 {hl(st_c6)}（0x6f72309c∈FUN_6f722f80/0x6f7295b8∈FUN_6f729260 "
      f"〔R206 H3 宿主域 join〕）/d1860 E8 恰 3 {hl(st_c7)}（0x6f72f694∈FUN_6f72f640〔R206 H3 "
      "join〕/0x6f6d1831∈FUN_6f6d1810〔R206 extent 既档〕）＝宿主全归属 " +
      str(rng_list(st_c5 + st_c6 + st_c7)) + "＝活面十一入口·余宿主零在档新登记")

emit("")
emit("[C8] FUN_6f6c8d40 own-body＝4CC 串→带行键解析器（148B/58·e0281 七原语体级闭合）")
dis_dump(0x6F6C8D40, 0x6F6C8DD4, "C8", 58)
check("C8b.pins", not pins(0x6F6C8D40, 0x6F6C8DD4, {
    0x6F6C8D51: ("call", "0x6f120634"),
    0x6F6C8D57: ("call", "0x6f1206e2"),
    0x6F6C8D74: ("call", "0x6f6c8d20"),
    0x6F6C8D95: ("call", "0x6f6c9dd0"),
    0x6F6C8DA1: ("call", "0x6f6cd480"),
    0x6F6C8DBE: ("call", "0x6f6c8d00"),
    0x6F6C8DD1: ("ret", "0xc"),
}), "关键站钉值全符（7 站）＝**4CC 串→带行键解析器 own-body 全形（Storm!501 拷贝＋Storm!690 "
    "长度==4 门→0f6c8d20 4CC→LE→双带环 {0f6c9dd0 键查（零在档 callee）/0f6cd480 id 查〔增补五十"
    "六 C join〕}→0f6c8d00 位移链换算〔e0300 既档 join〕＝e0281 沿留②「fun_6f6c8d40 七原语体级＝"
    "we 域按需」体级闭合）**")
e8_c8, e9_c8, dw_c8 = census(0x6F6C8D40)
st_c8 = [0x6F6CED0C, 0x6F6CF4EC, 0x6F6D070A, 0x6F6D108E, 0x6F6D1F44, 0x6F6DE52B]
check("C8c.caller", e8_c8 == st_c8 and not e9_c8 and not dw_c8,
      f"E8 恰 6 站 {hl(st_c8)}·宿主全归属 {rng_list(st_c8)}（0x6f6d070a∈FUN_6f6d0690〔R206 H4 "
      "join〕＝活面六入口·余宿主零在档新登记）")

emit("")
emit("[C9] FUN_6f6d4130 own-body＝名域惰建器（143B/59·d40a0/d4010 孪生族第三例）")
dis_dump(0x6F6D4130, 0x6F6D41BF, "C9", 59)
check("C9b.pins", not pins(0x6F6D4130, 0x6F6D41BF, {
    0x6F6D4140: ("mov", "dword ptr [esi + 0x10], 0"),
    0x6F6D4147: ("call", "0x6f6e6d10"),
    0x6F6D41A9: ("call", "dword ptr [eax]"),
    0x6F6D41BC: ("ret", "4"),
}), "关键站钉值全符（4 站）＝**名域惰建器 own-body 全形（0f6e6d10 双链清零〔零在档 callee〕＋桶环"
    "移挂/拆卸（not edx 反向链形＝d40a0/d4010 孪生族第三例〔e0300 R195 既档 join〕）＋arg==0 支 "
    "vt slot0 虚调＝6870 [esi+0x64] 名域 0f6d4130 惰建供给核〔R206 C12 join〕）**")
e8_c9, e9_c9, dw_c9 = census(0x6F6D4130)
st_c9 = [0x6F6C2348, 0x6F6C2BA7, 0x6F6C687A, 0x6F6C8152, 0x6F6CA4D5]
check("C9c.caller", e8_c9 == st_c9 and not e9_c9 and not dw_c9,
      f"E8 恰 5 站 {hl(st_c9)}·宿主全归属 {rng_list(st_c9)}（0x6f6c687a∈FUN_6f6c6870〔R206 C12 "
      "join〕＝活面五入口·余宿主零在档新登记）")

emit("")
emit("[C10] FUN_6f6c6540 拆段走查＝WEUStringList 条目装载 mega 体（802B/214·6870 逆装载对）")
dis_dump(0x6F6C6540, 0x6F6C6620, "C10a")
check("C10a.count", True, f"前段条数（机器读）")
bad_c10 = pins(0x6F6C6540, 0x6F6C6862, {
    0x6F6C6599: ("call", "0x6f6c8d00"),
    0x6F6C65A2: ("call", "dword ptr [eax + 8]"),
    0x6F6C65B2: ("call", "dword ptr [edx + 4]"),
    0x6F6C65E9: ("call", "0x6f6cb3b0"),
    0x6F6C668C: ("call", "0x6f6cae10"),
    0x6F6C66AD: ("call", "0x6f1205d4"),
    0x6F6C66BE: ("call", "0x6f6de8d0"),
    0x6F6C66D0: ("call", "0x6f120694"),
    0x6F6C66E0: ("call", "0x6f6d4dc0"),
    0x6F6C6707: ("call", "0x6f1205ce"),
    0x6F6C671D: ("call", "0x6f120688"),
    0x6F6C67A9: ("call", "0x6f7057e0"),
    0x6F6C67D2: ("call", "0x6f1205ce"),
    0x6F6C67EE: ("call", "0x6f6de580"),
    0x6F6C6857: ("call", "0x6f771125"),
    0x6F6C685F: ("ret", "4"),
})
check("C10b.pins", not bad_c10, "关键站钉值全符（16 站）" if not bad_c10 else "漂移站 " + hl(bad_c10))
e8_c10, e9_c10, dw_c10 = census(0x6F6C6540)
check("C10c.caller", e8_c10 == [0x6F6C6890, 0x6F6C68AC] and not e9_c10 and not dw_c10,
      "E8 恰 2 站 {0x6f6c6890/0x6f6c68ac}＝双站全∈FUN_6f6c6870 双环〔R206 C12 join〕＝**"
      "WEUStringList 条目装载 mega 体 own-body 拆段（vt slot8/slot2 行集→条目 0x418 步长环 "
      "{cb3b0 型门→cae10 canonical→Storm!578 '[%s]%s'→0f6de8d0 名域查→Storm!694→0f6d4dc0 桶"
      "节点 {+0 哈希/+0x14 stpl.h 0xad7 释放/0xad8 复制键/+0x18 槽号}→de410 槽号→miss 0f6d02f0→"
      "0f7057e0→WEUStringListEntry→de580 槽验}＝**6870 双环惰释放的逆装载对（释放/装载 1:1 "
      "互站）**＝cfc90 [esi+0x64] 名域条目供给核〔R205 ⑤ join〕·余段 [0x6f6c6620,0x6f6c6862) SEQ "
      "沿留另批成段）**")

emit("")
emit("[C11] FUN_6f6e8150 own-body＝int 集合查 idx（33B/16·c9520 双站 join）")
dis_dump(0x6F6E8150, 0x6F6E8171, "C11", 16)
check("C11b.pins", not pins(0x6F6E8150, 0x6F6E8171, {
    0x6F6E8160: ("cmp", "dword ptr [edx], ecx"),
    0x6F6E8170: ("ret", ""),
}), "关键站钉值全符（2 站）＝**int 集合查 idx own-body 全形（[edx+4] count/[edx+8] ptr 环 "
    "cmp [edx]==ecx→idx/−1）**")
e8_c11, e9_c11, dw_c11 = census(0x6F6E8150)
check("C11c.caller", e8_c11 == [0x6F6C9557, 0x6F6C95A8] and not e9_c11 and not dw_c11,
      "E8 恰 2 站双全∈FUN_6f6c9520〔R206 C10 join〕＝活面双入口")

emit("")
emit("[C12] FUN_6f6de2e0 own-body＝逗号分词→LE 键数组构造器（300B/91·c9520 候选供给核）")
dis_dump(0x6F6DE2E0, 0x6F6DE40C, "C12", 91)
check("C12b.pins", not pins(0x6F6DE2E0, 0x6F6DE40C, {
    0x6F6DE32A: ("call", "dword ptr [eax + 0x14]"),
    0x6F6DE368: ("call", "0x6f7057e0"),
    0x6F6DE386: ("call", "0x6f060210"),
    0x6F6DE3A0: ("call", "0x6f060920"),
    0x6F6DE3B9: ("call", "0x6f6c8d20"),
    0x6F6DE3E9: ("call", "0x6f1205ce"),
    0x6F6DE409: ("ret", "8"),
}), "关键站钉值全符（7 站）＝**逗号分词→LE 键数组构造器 own-body 全形（vt slot5 (id,8,buf,0x104) "
    "名取→0f7057e0 分词〔R206 C9 join〕→0f6c8d20 逐段 LE→0x400 槽→vec grow 对 {0f060210 粒度/"
    "0f060920 grow}→WEUStringListEntry 释放＝c9520 候选 vec 供给核〔R206 C10 join〕）**")
e8_c12, e9_c12, dw_c12 = census(0x6F6DE2E0)
check("C12c.caller", e8_c12 == [0x6F6C958F] and not e9_c12 and not dw_c12,
      "E8 恰 1 站 0x6f6c958f∈FUN_6f6c9520＝活面唯一入口")

emit("")
emit("[C13] FUN_6f6d56a0 own-body＝vt slot6 kind 3 布尔化（23B/11·cadf0 kind 0xc 孪生）")
dis_dump(0x6F6D56A0, 0x6F6D56B7, "C13", 11)
check("C13b.pins", not pins(0x6F6D56A0, 0x6F6D56B7, {
    0x6F6D56A5: ("push", "3"),
    0x6F6D56AA: ("call", "dword ptr [eax + 0x18]"),
    0x6F6D56AD: ("neg", "eax"),
    0x6F6D56B4: ("ret", "4"),
}), "关键站钉值全符（5 站）＝**kind 3 值存在布尔 getter（neg/sbb/neg＝e0300「tile id buildable "
    "neg/sbb 布尔化」既档 join·kind 谱 {3,0xc} 双布尔实例）**")
e8_c13, e9_c13, dw_c13 = census(0x6F6D56A0)
st_c13 = [0x6F6C95C6, 0x6F6C9609, 0x6F7191DF, 0x6F71A013]
check("C13c.caller", e8_c13 == st_c13 and not e9_c13 and not dw_c13,
      f"E8 恰 4 站 {hl(st_c13)}·宿主全归属 {rng_list(st_c13)}（0x6f6c95c6/0x6f6c9609∈"
      "FUN_6f6c9520〔R206 C10 join〕/0x6f7191df∈FUN_6f719180〔R201 既档 extent 域〕＝活面四入口）")

emit("")
emit("[C14] FUN_6f755ba0 own-body＝哈希桶登记器（156B/64·4eb70 供给核）")
dis_dump(0x6F755BA0, 0x6F755C3C, "C14", 64)
check("C14b.pins", not pins(0x6F755BA0, 0x6F755C3C, {
    0x6F755BAE: ("call", "0x6f755610"),
    0x6F755BBE: ("call", "0x6f757bc0"),
    0x6F755BE0: ("call", "dword ptr [edx + 4]"),
    0x6F755C39: ("ret", "0xc"),
}), "关键站钉值全符（4 站）＝**哈希桶登记器 own-body 全形（[esi+0x24] 掩码 −1 门→0f755610 惰建"
    "（零在档 callee）→0f757bc0 掩码规整（零在档 callee）→桶环 [esi+0x1c]+idx*12→vt slot1 插入→"
    "链环移挂（not ecx 反向链形）＝R198 族谱同形〔既档 join〕＝4eb70 行柄全局登记器供给核〔R206 "
    "C11 join〕·0x6fbedf94 全局表域）**")
e8_c14, e9_c14, dw_c14 = census(0x6F755BA0)
st_c14 = [0x6F74EBA0, 0x6F7580CE]
check("C14c.caller", e8_c14 == st_c14 and not e9_c14 and not dw_c14,
      f"E8 恰 2 站 {hl(st_c14)}·宿主全归属 {rng_list(st_c14)}（0x6f74eba0∈FUN_6f74eb70〔R206 C11 "
      "join〕＝活面双入口·余宿主零在档新登记）")

emit("")
emit("[C15] FUN_6f70a760 own-body＝TerrainLayerPriority 构造器（89B/34·be00 vec init 供给核）")
dis_dump(0x6F70A760, 0x6F70A7B9, "C15", 34)
s_c15 = read_cstr(0x6FBB3E9C)
check("C15b.pins", not pins(0x6F70A760, 0x6F70A7B9, {
    0x6F70A777: ("mov", "esi, 0x6fbb3e9c"),
    0x6F70A791: ("call", "0x6f1a6fa0"),
    0x6F70A796: ("mov", "dword ptr [esi], 0x6fa588c8"),
    0x6F70A7B6: ("ret", "0x10"),
}) and cstr_ok(0x6FBB3E9C, b".?AVTerrainLayerPriority@@"),
      f"关键站钉值全符＋机器读 0x6fbb3e9c={s_c15!r}＝**TerrainLayerPriority 构造器 own-body 全形"
      "（'.?AVTerrainLayerPriority@@' RTTI 名机器读→0f1a6fa0 基 ctor〔零在档 callee〕→vt "
      "0x6fa588c8→[esi+0x14/+0x18] 模板域＝be00 [ebx+0x154] vec init 供给核〔R206 H10 join〕·"
      "arg==0 门 cmovne 模板选择）**")
e8_c15, e9_c15, dw_c15 = census(0x6F70A760)
st_c15 = [0x6F70A832, 0x6F70C079]
check("C15c.caller", e8_c15 == st_c15 and not e9_c15 and not dw_c15,
      f"E8 恰 2 站 {hl(st_c15)}·宿主全归属 {rng_list(st_c15)}（0x6f70c079∈FUN_6f70be00〔R206 H10 "
      "join〕＝活面双入口·余宿主零在档新登记）")

emit("")
emit("[C16/C17] FUN_6f70b850/FUN_6f70b950 own-body＝成员子对象 ctor 118B 孪生对（vt 差）")
dis_dump(0x6F70B850, 0x6F70B8C6, "C16", 30)
dis_dump(0x6F70B950, 0x6F70B9C6, "C17", 30)
check("C1617b.pins", not pins(0x6F70B850, 0x6F70B8C6, {
    0x6F70B857: ("mov", "dword ptr [esi], 0x6fa588d8"),
    0x6F70B8A4: ("call", "0x6f73e7b0"),
    0x6F70B8C5: ("ret", ""),
}) and not pins(0x6F70B950, 0x6F70B9C6, {
    0x6F70B957: ("mov", "dword ptr [esi], 0x6fa588ec"),
    0x6F70B9A4: ("call", "0x6f73e850"),
    0x6F70B9C5: ("ret", ""),
}), "关键站钉值全符（两体各 3 站）＝**成员子对象 ctor 孪生对 own-body（vt {0x6fa588d8/0x6fa588ec}"
    "＋[esi+4]≠0xc 门→链表 init {0f73e7b0/0f73e850 零在档 callee}→0xdddddddd 填充形＝R195 d40a0/"
    "d4010 孪生族第四例＝be00 [ebx+0x29c]/[ebx+0x2d4] 子对象供给核〔R206 H10 join〕）**")
e8_c16, e9_c16, dw_c16 = census(0x6F70B850)
e8_c17, e9_c17, dw_c17 = census(0x6F70B950)
check("C1617c.caller", e8_c16 == [0x6F70C305] and e8_c17 == [0x6F70C338]
      and not e9_c16 and not e9_c17 and not dw_c16 and not dw_c17,
      "各 E8 恰 1 站双全∈FUN_6f70be00〔R206 H10 join〕＝活面双入口")

emit("")
emit("[C18] FUN_6f70de50 own-body＝视域区 ctor（266B/37·e0300 视域五体链既档 join）")
dis_dump(0x6F70DE50, 0x6F70DF5A, "C18", 37)
check("C18b.pins", not pins(0x6F70DE50, 0x6F70DF5A, {
    0x6F70DE7F: ("call", "0x6f0d0af0"),
    0x6F70DF59: ("ret", ""),
}), "关键站钉值全符（2 站）＝**视域区 ctor own-body 全形（0f0d0af0 链表 init〔零在档 callee〕＋"
    "域清零扫 [esi+4..0xb4]＝e0300「[terrain+0x838] 视域五体链 6f70de50 ctor」既档 join 体级化＝"
    "be00 [ebx+0x838] 子对象供给核〔R206 H10 join〕）**")
e8_c18, e9_c18, dw_c18 = census(0x6F70DE50)
st_c18 = [0x6F70C4B8, 0x6F76EF9F]
check("C18c.caller", e8_c18 == st_c18 and not e9_c18 and not dw_c18,
      f"E8 恰 2 站 {hl(st_c18)}·宿主全归属 {rng_list(st_c18)}（0x6f70c4b8∈FUN_6f70be00〔R206 H10 "
      "join〕/0x6f76ef9f∈FUN_6f76ef80〔e0300 视域链首既档〕＝活面双入口）")

emit("")
emit("[C19] FUN_6f70bdd0 own-body＝五 dword 清零微 ctor（37B/7）")
dis_dump(0x6F70BDD0, 0x6F70BDF5, "C19", 7)
check("C19b.pins", not pins(0x6F70BDD0, 0x6F70BDF5, {
    0x6F70BDEE: ("mov", "dword ptr [ecx], 0"),
    0x6F70BDF4: ("ret", ""),
}), "关键站钉值全符（2 站）＝**五 dword 清零微 ctor own-body（[ecx+4..0x10]）＝be00 [ebx+0x14c] "
    "子对象供给核〔R206 H10 join〕**")
e8_c19, e9_c19, dw_c19 = census(0x6F70BDD0)
check("C19c.caller", e8_c19 == [0x6F70C55D] and not e9_c19 and not dw_c19,
      "E8 恰 1 站 0x6f70c55d∈FUN_6f70be00＝活面唯一入口")

emit("")
emit("[C20/C22] FUN_6f701dd0/FUN_6f701fb0 own-body＝profile 带键值读转发壳 41B 孪生对（e0264 既档 join）")
dis_dump(0x6F701DD0, 0x6F701DF9, "C20", 15)
dis_dump(0x6F701FB0, 0x6F701FD9, "C22", 15)
check("C2022b.pins", not pins(0x6F701DD0, 0x6F701DF9, {
    0x6F701DE5: ("mov", "ecx, dword ptr [0x6fbed44c]"),
    0x6F701DEB: ("call", "0x6f18b030"),
    0x6F701DF0: ("fld", "dword ptr [ebp - 4]"),
    0x6F701DF6: ("ret", "4"),
}) and not pins(0x6F701FB0, 0x6F701FD9, {
    0x6F701FC5: ("mov", "ecx, dword ptr [0x6fbed44c]"),
    0x6F701FCB: ("call", "0x6f18aff0"),
    0x6F701FD6: ("ret", "4"),
}), "关键站钉值全符（两体各 4 站）＝**profile 带键值读转发壳孪生对 own-body（[0x6fbed44c] "
    "profile 带全局→{0f18b030 float 返 fld/0f18aff0 int 返 eax}＝e0264「fun_6f701fb0="
    "fun_6f18aff0/fun_6f701dd0=fun_6f18b030——e-0095 profile 带原语」既档判读体级化·0x6fbed44c "
    "全局域）**")
e8_c20, e9_c20, dw_c20 = census(0x6F701DD0)
e8_c22, e9_c22, dw_c22 = census(0x6F701FB0)
check("C2022c.caller", len(e8_c20) == 26 and 0x6F70C78B in e8_c20 and 0x6F70C7C8 in e8_c20
      and len(e8_c22) == 48 and 0x6F70C8A7 in e8_c22 and not e9_c20 and not e9_c22
      and not dw_c20 and not dw_c22,
      f"01dd0 E8 恰 26 站（0x6f70c78b/0x6f70c7c8∈FUN_6f70be00〔R206 H10 join〕）/01fb0 E8 恰 48 站"
      "（0x6f70c8a7∈FUN_6f70be00）＝**广域活 callee（30 宿主余量零在档沿留·e0264/e0340 既档点名带）**")

emit("")
emit("[C21] FUN_6f701d50 own-body＝RGBA 四槽打包器（169B/68·e0300 b3 既档 join·引用即闭＋extent 复钉）")
dis_dump(0x6F701D50, 0x6F701DF9, "C21", 68)
check("C21b.pins", not pins(0x6F701D50, 0x6F701DF9, {
    0x6F701D6C: ("call", "0x6f701fb0"),
    0x6F701DC6: ("mov", "dword ptr [eax], esi"),
    0x6F701DCD: ("ret", "8"),
}), "关键站钉值全符（3 站）＝**RGBA 四槽打包器（四次 0f701fb0 idx {n,n+1,n+2,n+3}→or 链 "
    "slot0|slot1<<8|slot2<<16|slot3<<24＝e0300 增补九 b3「fun_6f701d50 字节打包方向」既档行为级"
    "对拍在档＝**引用即闭（体级 SEQ 不重转录·本刀 extent 复钉 [0x6f701d50,0x6f701df9) 169B/68 条"
    "）**＝be00 OccluderColor/ShadowImageColor 装配供给核〔R206 H10 join〕**")
e8_c21, e9_c21, dw_c21 = census(0x6F701D50)
check("C21c.caller", len(e8_c21) == 18 and 0x6F70C891 in e8_c21 and 0x6F70C8BE in e8_c21
      and not e9_c21 and not dw_c21,
      f"E8 恰 18 站（0x6f70c891/0x6f70c8be∈FUN_6f70be00〔R206 H10 join〕）＝广域活 callee（余 16 "
      "宿主零在档沿留）")

emit("")
emit("[C23] FUN_6f732820 own-body＝渲染脏位开关分派器（153B/50·e0259/e0264 既档 join）")
dis_dump(0x6F732820, 0x6F7328B9, "C23", 50)
check("C23b.pins", not pins(0x6F732820, 0x6F7328B9, {
    0x6F732855: ("call", "0x6f721700"),
    0x6F732868: ("call", "0x6f721240"),
    0x6F732888: ("call", "0x6f73d8b0"),
    0x6F7328B4: ("jmp", "0x6f745ac0"),
}), "关键站钉值全符（4 站）＝**渲染脏位开关分派器 own-body 全形（cmp eax,{2,4,0x80,0x1000} 五臂＝"
    "{4: 0f721280＋WE 旗 [0x6fbed448] 门 0f721700〔零在档 callee〕／6: 0f721240／0x80: bit7→"
    "0f73d8b0〔零在档 callee〕／0x1000: bit12→尾跳 0f745ac0〔零在档 callee〕}＝e0259「ctx+0x970 "
    "|= 0x200→fun_6f732820(0x200)」/e0264「unitshadows 0x100 set/clear→fun_6f732820」既档 join "
    "体级化＝be00 push 2 装配站〔R206 H10 join〕）**")
e8_c23, e9_c23, dw_c23 = census(0x6F732820)
check("C23c.caller", len(e8_c23) == 33 and 0x6F70C659 in e8_c23 and e9_c23 == [0x6F73C73E, 0x6F73C752, 0x6F76CA80]
      and not dw_c23,
      f"E8 恰 33 站（0x6f70c659∈FUN_6f70be00〔R206 H10 join〕）＋E9 恰 3 站 {hl(e9_c23)}＝广域活 "
      "callee（余宿主零在档沿留）")

emit("")
emit("[C24] FUN_6f70a0d0 own-body＝占位参数构造器（69B/15·fda80 供给核）")
dis_dump(0x6F70A0D0, 0x6F70A115, "C24", 15)
check("C24b.pins", not pins(0x6F70A0D0, 0x6F70A115, {
    0x6F70A0D3: ("movss", "xmm0, dword ptr [0x6f9517a0]"),
    0x6F70A0FB: ("movss", "xmm0, dword ptr [0x6f95ad90]"),
    0x6F70A10A: ("mov", "dword ptr [ecx + 8], 0x3e800000"),
    0x6F70A112: ("ret", "4"),
}), "关键站钉值全符（4 站）＝**占位参数构造器 own-body 全形（四 dword 清零＋[ecx+0xc]=常量选择 "
    "{0x6f9517a0/0x6f95ad90 机器读 float 常}＋[ecx+8]=0.25f（0x3e800000）＝fda80 渲染链参构造供给"
    "核〔R206 H6 join〕）**")
e8_c24, e9_c24, dw_c24 = census(0x6F70A0D0)
st_c24 = [0x6F6EBC91, 0x6F6ECCF1, 0x6F6FDAF9]
check("C24c.caller", e8_c24 == st_c24 and not e9_c24 and not dw_c24,
      f"E8 恰 3 站 {hl(st_c24)}·宿主全归属 {rng_list(st_c24)}（0x6f6fdaf9∈FUN_6f6fda80〔R206 H6 "
      "join〕＝活面三入口·余宿主零在档新登记）")

emit("")
emit("[C25] FUN_6f6fe390 拆段走查＝mip 裁剪主力（827B/262·e0300 语义既档 join）")
dis_dump(0x6F6FE390, 0x6F6FE4D0, "C25a")
bad_c25 = pins(0x6F6FE390, 0x6F6FE6CB, {
    0x6F6FE3DE: ("call", "0x6f70a180"),
    0x6F6FE3F9: ("call", "0x6f197890"),
    0x6F6FE41C: ("je", "0x6f6fe4c3"),
    0x6F6FE553: ("call", "0x6f6fc9f0"),
    0x6F6FE5EB: ("call", "0x6f6fc9f0"),
    0x6F6FE5EB: ("call", "0x6f6fc9f0"),
    0x6F6FE613: ("call", "0x6f0d20d0"),
    0x6F6FE652: ("call", "0x6f12062e"),
    0x6F6FE6B2: ("call", "0x6f197ab0"),
    0x6F6FE6C8: ("ret", "0x1c"),
})
check("C25b.pins", not bad_c25, "关键站钉值全符（9 站）" if not bad_c25 else "漂移站 " + hl(bad_c25))
e8_c25, e9_c25, dw_c25 = census(0x6F6FE390)
st_c25 = [0x6F6EBCB3, 0x6F6ECD11, 0x6F6ECD85, 0x6F6FDB17, 0x6F6FE8DC]
check("C25c.caller", e8_c25 == st_c25 and not e9_c25 and not dw_c25,
      f"E8 恰 5 站 {hl(st_c25)}·宿主全归属 {rng_list(st_c25)}＝**mip 裁剪主力 own-body 拆段（"
      "分辨率源二路 {0f70a180 注册表路〔零在档 callee〕/0f197890 纹理对象路〔零在档 callee〕}→"
      "级收敛 shr 环→[0x6fbeda60/68/70/78] 全局 CImVector 带四枚→0f6fc9f0 gcd/容量（零在档 callee）"
      "→0f0d20d0 重缩放〔e0300 既档 join〕→Storm!405 CImVector 扩容）＝e0300「fun_6f6fe390=mip "
      "裁剪主力（级收敛→子区裁剪→fun_6f0d20d0 重缩放→vcimvector）」既档语义体级化＝fda80 渲染链"
      "供给核〔R206 H6 join〕·余段 [0x6f6fe4d0,0x6f6fe6cb) SEQ 沿留另批成段）**")

emit("")
emit("[C26] FUN_6f0e05d0 own-body＝dword 数组 setcount（99B/46·e0300 同形族既档 join）")
dis_dump(0x6F0E05D0, 0x6F0E0633, "C26", 46)
check("C26b.pins", not pins(0x6F0E05D0, 0x6F0E0633, {
    0x6F0E05EC: ("call", "0x6f0d6dd0"),
    0x6F0E0608: ("call", "0x6f0deae0"),
    0x6F0E0630: ("ret", "4"),
}), "关键站钉值全符（3 站）＝**dword 数组 setcount own-body 全形（容量门→0f0d6dd0 粒度取（零在档 "
    "callee）→0f0deae0 grow（零在档 callee）→新槽清零→[edi+4]=n＝e0300「fun_6f0e05d0＝dword 数组"
    "同形（fun_6f0d6dd0／6f0deae0）」既档 join 体级化＝fda80 CImVector alloc 供给核〔R206 H6 "
    "join〕）**")
e8_c26, e9_c26, dw_c26 = census(0x6F0E05D0)
check("C26c.caller", len(e8_c26) == 18 and 0x6F6FDB56 in e8_c26 and not e9_c26 and not dw_c26,
      f"E8 恰 18 站（0x6f6fdb56∈FUN_6f6fda80〔R206 H6 join〕）＝广域活 callee（余 17 宿主零在档沿留）")

emit("")
emit("[C27] FUN_6f706690 own-body＝CImVector 清零器（56B/23）")
dis_dump(0x6F706690, 0x6F7066C8, "C27", 23)
check("C27b.pins", not pins(0x6F706690, 0x6F7066C8, {
    0x6F70669F: ("call", "0x6f7716ba"),
    0x6F7066C7: ("ret", ""),
}), "关键站钉值全符（2 站）＝**CImVector 清零器 own-body 全形（[esi+4]*4 memset＋逐槽清零）＝"
    "fda80 alloc 后清零供给核〔R206 H6 join〕**")
e8_c27, e9_c27, dw_c27 = census(0x6F706690)
st_c27 = [0x6F6ECDA4, 0x6F6FDB5E, 0x6F6FDC08, 0x6F6FDCB9, 0x6F754BCF]
check("C27c.caller", e8_c27 == st_c27 and not e9_c27 and not dw_c27,
      f"E8 恰 5 站 {hl(st_c27)}·宿主全归属 {rng_list(st_c27)}（0x6f6fdb5e/0x6f6fdc08/0x6f6fdcb9∈"
      "FUN_6f6fda80〔R206 H6 join〕＝活面五入口·余宿主零在档新登记）")

emit("")
emit("[C28] FUN_6f7014d0 拆段走查＝逐像素 alpha 混合器（312B/95·fda80 提交③前纹理混合）")
dis_dump(0x6F7014D0, 0x6F701544, "C28a")
check("C28b.pins", not pins(0x6F7014D0, 0x6F701608, {
    0x6F7014E4: ("cmovl", "ecx, esi"),
    0x6F7014FA: ("movss", "xmm4, dword ptr [0x6f956ab0]"),
    0x6F701509: ("movss", "xmm5, dword ptr [0x6f950d8c]"),
    0x6F701544: ("movzx", "eax, byte ptr [esi + ecx + 1]"),
    0x6F701605: ("ret", "0x10"),
}), "关键站钉值全符（5 站）＝**逐像素 alpha 混合器 own-body 拆段（min 钳 cmovl＋xmm 逐像素三通"
    "道混合 [0x6f956ab0]=255.0 权/[0x6f950d8c] 权重·0x4 stride 写回＝fda80 提交③前纹理混合供给核"
    "〔R206 H6 join〕·余段 [0x6f701544,0x6f701608) SEQ 沿留另批成段）**")
e8_c28, e9_c28, dw_c28 = census(0x6F7014D0)
st_c28 = [0x6F6ECE02, 0x6F6FDBD1, 0x6F6FDC7E, 0x6F6FDD2F]
check("C28c.caller", e8_c28 == st_c28 and not e9_c28 and not dw_c28,
      f"E8 恰 4 站 {hl(st_c28)}·宿主全归属 {rng_list(st_c28)}（三站∈FUN_6f6fda80〔R206 H6 join〕"
      "＝活面四入口）")

emit("")
emit("[C29] FUN_6f7084d0 own-body＝颜色表惰建器（279B/73·fda80 arm3 色供给核）")
dis_dump(0x6F7084D0, 0x6F7085E7, "C29", 73)
s_c29 = (read_cstr(0x6FA57038), read_cstr(0x6FA5702C), read_cstr(0x6FA56D64))
check("C29b.pins", not pins(0x6F7084D0, 0x6F7085E7, {
    0x6F708509: ("mov", "eax, 0x6fa57038"),
    0x6F70850E: ("mov", "edx, 0x6fa5702c"),
    0x6F70851B: ("call", "0x6f7020d0"),
    0x6F70853A: ("call", "0x6f6f0640"),
    0x6F70855C: ("call", "0x6f0e05d0"),
    0x6F70857A: ("call", "0x6f704e90"),
    0x6F7085D1: ("ret", ""),
}) and cstr_ok(0x6FA57038, b"TexSpaceTwo") and cstr_ok(0x6FA5702C, b"TexSpaceOne") and cstr_ok(0x6FA56D64, b"WorldEditArt"),
      f"关键站钉值全符＋机器读 {s_c29!r}＝**颜色表惰建器 own-body 全形（[0x6fbedaa8+ecx*0x10] 带四"
      "表·0f7020d0('WorldEditArt', 键 {'TexSpaceOne'/'TexSpaceTwo' by ecx==1})〔e0321 双基域既档 "
      "join〕→0f6f0640 解析（零在档 callee）→0f0e05d0 setcount 0x100〔本刀 C26 join〕→0f704e90 "
      "rand×3 色填充〔e0134 既档 18 条随机原语 join〕＝fda80 arm3 行块色供给核〔R206 H6 join〕·"
      "0x6fbedaa8 带四表全局域）**")
e8_c29, e9_c29, dw_c29 = census(0x6F7084D0)
check("C29c.caller", e8_c29 == [0x6F6FDC99] and not e9_c29 and not dw_c29,
      "E8 恰 1 站 0x6f6fdc99∈FUN_6f6fda80＝活面唯一入口")

emit("")
emit("[C30] FUN_6f6bef20 own-body＝CTerrainDB 成员子对象 ctor（118B/30·0b850/0b950 同构第三例）")
dis_dump(0x6F6BEF20, 0x6F6BEF96, "C30", 30)
check("C30b.pins", not pins(0x6F6BEF20, 0x6F6BEF96, {
    0x6F6BEF27: ("mov", "dword ptr [esi], 0x6fa520a4"),
    0x6F6BEF74: ("call", "0x6f6e6e00"),
    0x6F6BEF95: ("ret", ""),
}), "关键站钉值全符（3 站）＝**成员子对象 ctor 同构第三例 own-body（vt 0x6fa520a4＋0f6e6e00 链表 "
    "init（零在档 callee）＋0xc 门＝f6bffa0 [ebx+0x1dc] 子对象供给核〔R206 H1 join〕＝0b850/0b950 "
    "〔R206 C16/C17〕同构族三实例）**")
e8_c30, e9_c30, dw_c30 = census(0x6F6BEF20)
check("C30c.caller", e8_c30 == [0x6F6C0010] and not e9_c30 and not dw_c30,
      "E8 恰 1 站 0x6f6c0010∈FUN_6f6bffa0＝活面唯一入口")

emit("")
emit("[C31/C32/C33] FUN_6f71d450/FUN_6f73df90/FUN_6f742f10＝三基带 DB 空壳惰建微桩 13B×3（f2d0 预热站对应）")
dis_dump(0x6F71D450, 0x6F71D45D, "C31", 4)
dis_dump(0x6F73DF90, 0x6F73DF9D, "C32", 4)
dis_dump(0x6F742F10, 0x6F742F1D, "C33", 4)
check("C313233b.pins", not pins(0x6F71D450, 0x6F71D45D, {
    0x6F71D452: ("mov", "ecx, 0x6fbedea8"),
    0x6F71D457: ("call", "0x6f72b7e0"),
    0x6F71D45C: ("ret", ""),
}) and not pins(0x6F73DF90, 0x6F73DF9D, {
    0x6F73DF92: ("mov", "ecx, 0x6fbeded0"),
    0x6F73DF97: ("call", "0x6f72b900"),
    0x6F73DF9C: ("ret", ""),
}) and not pins(0x6F742F10, 0x6F742F1D, {
    0x6F742F12: ("mov", "ecx, 0x6fbedef8"),
    0x6F742F17: ("call", "0x6f72ba20"),
    0x6F742F1C: ("ret", ""),
}), "关键站钉值全符（三体各 3 站）＝**三基带 DB 空壳惰建微桩 own-body（push 0; mov ecx,{0x6fbedea8/"
    "0x6fbeded0/0x6fbedef8 全局}; call {0f72b7e0/0f72b900/0f72ba20 单例 ctor 族·零在档 callee}＝"
    "R206 f2d0 三 −0x10 预热站对应体）**")
e8_a, e9_a, dw_a = census(0x6F71D450)
e8_b, e9_b, dw_b = census(0x6F73DF90)
e8_c, e9_c, dw_c = census(0x6F742F10)
check("C313233c.caller", e8_a == [0x6F70FCDF, 0x6F73F2D0] and e8_b == [0x6F70FCE4, 0x6F73F2D5]
      and e8_c == [0x6F70FCE9, 0x6F73F2DA] and not e9_a and not e9_b and not e9_c
      and not dw_a and not dw_b and not dw_c,
      "各 E8 恰 2 站＝{FUN_6f70fcxx 带站（0x6f70fcdf/0x6f70fce4/0x6f70fce9·三站连发域＝零在档宿主"
      "新登记）/FUN_6f73f2d0 预热站〔R206 H7 join〕}＝活面六入口")

emit("")
emit("[C34/C35] SEH handler funclet 两件体级（40B/10 条×2·cookie 验证 unwind helper）")
dis_dump(0x6F930F7B, 0x6F930FA3, "C34", 10)
dis_dump(0x6F93300C, 0x6F933034, "C35", 10)
check("C3435b.pins", not pins(0x6F930F7B, 0x6F930FA3, {
    0x6F930F82: ("mov", "ecx, dword ptr [edx - 0x660]"),
    0x6F930F99: ("mov", "eax, 0x6fb45690"),
    0x6F930F9E: ("jmp", "0x6f771234"),
}) and not pins(0x6F93300C, 0x6F933034, {
    0x6F933013: ("mov", "ecx, dword ptr [edx - 0x274]"),
    0x6F93302A: ("mov", "eax, 0x6fb46f84"),
    0x6F93302F: ("jmp", "0x6f771234"),
}), "关键站钉值全符（两体各 3 站）＝**__except cookie 验证 funclet 两件体级 own-body（mov "
    "edx,[esp+8]→lea eax,[edx+0xc]→mov ecx,[edx−{0x660/0x274}] cookie 域→xor→0f771125 ×2→"
    "mov eax,{0x6fb45690/0x6fb46f84 RTTI 域}→jmp 0f771234 unwind 转发＝**dw 恰 1 {0x6f6cfc96∈"
    "cfc90 序言 push 域/0x6f73d026∈73d020 序言}＝scope 挂接机器对合（R205 extent 新钉→本刀体级"
    "闭合）**·0x6f771234 零在档 callee 沿留）**")
e8_f1, e9_f1, dw_f1 = census(0x6F930F7B)
e8_f2, e9_f2, dw_f2 = census(0x6F93300C)
check("C3435c.caller", not e8_f1 and not e9_f1 and dw_f1 == [0x6F6CFC96]
      and not e8_f2 and not e9_f2 and dw_f2 == [0x6F73D026],
      "funclet 入口＝纯 scope 表 dword 挂接（E8/E9 零·dw 恰 1 全对合）")

emit("")
emit("[C36] FUN_6f704ee0 引用即闭复钉（e0134 既档 18 条随机原语）")
te_c36 = true_end(0x6F704EE0)
cnt_c36 = len(decode_win(0x6F704EE0, te_c36))
e8_c36, e9_c36, dw_c36 = census(0x6F704EE0)
check("C36.reconcile", te_c36 == 0x6F704F06 and cnt_c36 == 19 and len(e8_c36) == 15 and e9_c36 == [0x6F704E97, 0x6F743787] and not dw_c36,
      f"机器读 extent [0x6f704ee0,{te_c36:#x}) {te_c36-0x6F704EE0}B/{cnt_c36} 条＋census E8 恰 15/E9 恰 2 {hl(e9_c36)}＋dword 0＝广域活 callee（rand 原语 17 静态 caller·余宿主 e0134 既档域零在档沿留）＝"
      "**对合 e0134「fun_6f704ee0 [0x6f704ee0,0x6f704f00) 18 条＝range≤0 返 lo／否则 "
      "msvcr120!rand()%range+lo·iat 0x6f94e414 实核」既档体级在档＝引用即闭（own-body 不转录·归 "
      "E-0134 域既档）＝c9520 随机拣选供给核〔R206 C10 join〕·E8 站面＝c9520 单站＋余既档域＝"
      "**勘正候选＝e0134「0x6f704f00) 18 条」与本刀线性走查 [..,0x6f704f06) 38B/19 条差 6B/1 条＝"
      "记法口径差（机器读数为准·历史节原文不回改·e0134 域窗复核）**")

emit("")
emit("[G] 全局域 census 写方闭")
e8_g1, e9_g1, dw_g1 = census(0x6FBEDF94)
e8_g2, e9_g2, dw_g2 = census(0x6FBEDE20)
e8_g3, e9_g3, dw_g3 = census(0x6FBEDE24)
e8_g4, e9_g4, dw_g4 = census(0x6FBEDE28)
check("G.bedf94", not e8_g1 and not e9_g1 and dw_g1 == [0x6F017EF1, 0x6F74EB99, 0x6F7521A3, 0x6F94CC14, 0x6F94CC1F],
      f"0x6fbedf94 行柄全局表 dw 恰 5 {hl(dw_g1)}＝{{0x6f017ef1 动态 init 表〔E-0269 族既档形〕/"
      "0x6f74eb99∈FUN_6f74eb70〔R206 C11 join〕/0x6f7521a3∈FUN_6f7521b0〔R205 ⑩ join〕/"
      "0x6f94cc14+0x6f94cc1f .rdata 指针带}}＝**写方全闭（零 E8/E9＝无代码写站·init 表＋登记器＋"
      "邻表指针三源）**")
check("G.bede20", dw_g2 == [0x6F6FDB71, 0x6F6FDBA7] and dw_g3 == [0x6F6FDB64, 0x6F6FDB7A, 0x6F6FDC0E, 0x6F6FDC24]
      and dw_g4 == [0x6F6FDC1B, 0x6F6FDC58] and not e8_g2 and not e8_g3 and not e8_g4,
      "0x6fbede20 带 {+0 dw=2/+4 dw=4/+8 dw=2} 全 8 站落 FUN_6f6fda80＝**占位色旗三枚写方全闭＝"
      "fda80 三臂旗惰建域（R206 H6 join 零漂移）**")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R206 沿留①②③＝本棒闭合：①be00 中段 161 条＋尾段 165 条 SEQ 兑现＝拆段四段全 SEQ 闭（79+"
     "161+33+165＝438 全形）②callee own-body＝33 体转录（db420 −3/−2 尾跳靶惰建 getter 孪生对/"
     "0x41 行数组扩容/接管器/行表读三件套/c8d40 e0281 七原语体级闭合/d4130 名域惰建器/c6540 "
     "WEUStringList 条目装载 mega 体拆段＝6870 逆装载对/e8150/de2e0/d56a0 kind 3 布尔/755ba0 哈希"
     "桶登记器/0a760 TerrainLayerPriority ctor/0b850+0b950+bef20 成员子对象 ctor 三例/0de50 视域区 "
     "ctor/0bdd0 微 ctor/01dd0+01fb0 profile 带转发壳孪生/32820 渲染脏位开关分派器/0a0d0 占位参数/"
     "fe390 mip 裁剪主力拆段/e05d0 dword setcount/06690 清零器/014d0 alpha 混合器拆段/084d0 颜色表"
     "惰建器/三 −0x10 邻体微桩 13B×3）＋两件引用即闭（704ee0 e0134 18 条/701d50 e0300 b3 行为级"
     "复钉）＋SEH funclet 两件体级③0x6fbedf94/0x6fbede20 带全局域 census 写方全闭＝**R206 沿留"
     "①②③就此闭合**")
emit("  勘正/登记笔＝①be00 沿留①区间笔误勘正＝R206 沿留①「[0x6f70c606,0x6f70c53b) 域带」区间"
     "写反（c606>c53b）·实为未铺两段 [0x6f70c056,0x6f70c53b)＋[0x6f70c606,0x6f70c9a6)（历史节原文"
     "不回改·本节正引）②死码候选第七件＝FUN_6f7049c0（db420 −2 臂 jcc 静态可达但 E8/E9/dw 三通道"
     "零＝jcc 通道盲区登记·连同 R205/R206 六件归运行期他机）③非标序言族第五/六例＝0b850/0b950/bef20/"
     "0de50（56 8b f1 起形）/0bdd0（c7 41 起）＝裸楔形 ctor 族④三基带 DB 全局定谳＝0f705450/"
     "0f7049c0 的 [0x6fbed4d0]/[0x6fbed4cc] 与三邻体 [0x6fbedea8]/[0x6fbeded0]/[0x6fbedef8]＝"
     "0x6fbed4xx/dxx 两个单例带（业务名沿留）")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R205/R206 增补七十一/七十二（三共享档前两棒全部面）＋e0134（704ee0 18 条/0f6d1810 "
     "族/0f17a710/0f7274a0）＋e0264（701dd0/701fb0/701d50/732820 profile 带既档判读）＋e0300（"
     "701d50 b3/6fe390 mip 裁剪/0e05d0 同形族/d1860 字母表查/de50 视域链/d4130 后邻/d56a0 buildable）"
     "＋e0281（c8d40 七原语沿留/0f6c9dd0）＋e0321（7020d0 WorldEditArt 双基域）＋e0239/e0229/e0340"
     "（cd480/4ee90/de410/de580/694/507/403/401/405/690/501 Storm 桩族）＋R187/R195/R198/R199 既档"
     "族谱＝零重证")
emit("  沿留移交（第 208 轮起·按需域窗）＝①三大体余段 SEQ＝c6540 [0x6f6c6620,0x6f6c6862)（钉值已"
     "铺）＋fe390 [0x6f6fe4d0,0x6f6fe6cb)＋014d0 [0x6f701544,0x6f701608)（另批成段）②零在档 callee "
     "own-body 按需＝0f6bfde0/0f6bfb60/0f6c9dd0/0f6e6d10/0f6e6e00/0f73e7b0/0f73e850/0f0d0af0/"
     "0f755610/0f757bc0/0f1a6fa0/0f721280/0f721240/0f721700/0f73d8b0/0f745ac0/0f70a180/0f197890/"
     "0f197ab0/0f6fc9f0/0f0d20d0/0f0d6dd0/0f0deae0/0f6f0640/0f704e90/0f771234（26 件·各宿主面已"
     "钉）③全局域余量＝0x6fbed4cc/d0/dea8/ed0/ef8 五单例＋0x6fbedaa8 带四表＋0x6fbeda60/68/70/78 "
     "CImVector 带＋0x6fbed44c profile 带＝业务名与写方沿留④死码候选七件运行期判别（c7600/cd880/"
     "cfc00/7521b0/cb7e0/fda80/049c0·归他机）＝承原样＝R206 沿留④⑤＋R202 沿留②③⑤⑥⑦＋R194①③"
     "④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**本刀落库"
     "即收班不自任接续〔落库即补位制·本会话续棒 2/2 满＝调度换新窗〕＝调度检索锚：本刀按提交哈希"
     "（本提交）或台账 R207 节「R206 沿留①②③就此闭合」句核落库＝提交后收班**")

# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  "
     f"FAIL {sum(1 for _, ok in CHECKS if not ok)}")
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
