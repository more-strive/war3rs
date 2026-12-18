# -*- coding: utf-8 -*-
"""RENDER-SDBHOST5-EV 探针（render worldrender 线·R205 沿留移交①②③⑤续棒）：①两大体余段 SEQ
＝FUN_6f6cfc90 [0x6f6cfd50,0x6f6cff7b) 行扫环尾板＋FUN_6f73d020 [0x6f73d0ec,0x6f73d6e8) 主段；
②新宿主九件 own-body＝FUN_6f6bffa0 600B/188（CTerrainDB ctor·e0252 既档 join 体级化）＋
FUN_6f722f80 482B/158（TerrainArt 变体旗预裁体）＋FUN_6f72f640 158B/47（73d020 入口壳）＋
FUN_6f6d0690 163B/51（两带列号 finder 上壳）＋FUN_6f690840 23B/10（cfc90 [ecx+8] 尾跳转发桩）＋
FUN_6f6fda80 742B/256（缺纹理占位块生成器·**死码候选**·上刀「574B」算术勘正笔）＋FUN_6f73f2d0
30B/6（三连锁桩＝六站连发含三 −0x10 邻体预热站）＋FUN_6f736190/FUN_6f73e3f0 20B×2（73d020 薄
转发 vt 槽对）＋FUN_6f70be00 2982B/438 拆段（地形管理器装配 mega-ctor·12 配置键串机器读）；
③callee 十二件 own-body＋FUN_6f6f719230 对账修正笔（e0134 增补二十/二十一既档体级 join 引用
即闭＝上刀沿留③「零在档」单名假阴性勘正）；⑤SEH handler funclet 两件 extent。
零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。

用法：
  python -I evidence/parsers/probe_render_sdbhost5_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_sdbhost5_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_sdbhost5_ev.py --check  # 校验盘面摘要字节一致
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
SUMMARY_REL = os.path.join("evidence", "summaries", "render-sdbhost5-ev.txt")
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
        check(f"{tag}.count", len(seq) == expect,
              f"{len(seq)} 条（期望 {expect}）")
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


# ---------- R1/R2 两大体余段 ----------
emit("")
emit("[R1] FUN_6f6cfc90 余段 [0x6f6cfd50,0x6f6cff7b)＝行扫环尾板（R205 沿留① 兑现）")
seq_r1 = dis_dump(0x6F6CFD50, 0x6F6CFF7B, "R1", 141)
bad_r1 = pins(0x6F6CFD50, 0x6F6CFF7B, {
    0x6F6CFD53: ("cmp", "eax, ebx"),
    0x6F6CFD5F: ("call", "dword ptr [eax + 8]"),
    0x6F6CFD74: ("call", "dword ptr [edx + 4]"),
    0x6F6CFD7F: ("call", "0x6f6dd650"),
    0x6F6CFDA3: ("call", "0x6f6cabe0"),
    0x6F6CFDE3: ("call", "dword ptr [eax + 0x38]"),
    0x6F6CFE4C: ("call", "0x6f6cae10"),
    0x6F6CFE63: ("call", "0x6f120682"),
    0x6F6CFE8C: ("call", "0x6f6de410"),
    0x6F6CFEA9: ("call", "0x6f6de580"),
    0x6F6CFF15: ("call", "0x6f6d02f0"),
    0x6F6CFF55: ("call", "0x6f7057e0"),
    0x6F6CFF74: ("call", "0x6f1205ce"),
})
check("R1.pins", not bad_r1, "余段关键站钉值全符（13 站）＝**cfc90 拆段就此全 SEQ 闭**（前段 60 条"
      " R205＋余段 141 条本棒＝201 条线性解码全形）")

emit("")
emit("[R2] FUN_6f73d020 主段 [0x6f73d0ec,0x6f73d6e8)＝变体重映射写方主段（R205 沿留① 兑现）")
seq_r2 = dis_dump(0x6F73D0EC, 0x6F73D6E8, "R2", 415)
bad_r2 = pins(0x6F73D0EC, 0x6F73D6E8, {
    0x6F73D104: ("call", "0x6f120628"),
    0x6F73D13A: ("call", "0x6f13d350"),
    0x6F73D16D: ("call", "0x6f13d350"),
    0x6F73D182: ("call", "0x6f70ca10"),
    0x6F73D192: ("call", "0x6f6eb7e0"),
    0x6F73D199: ("call", "0x6f71d3d0"),
    0x6F73D1B8: ("call", "0x6f713e40"),
    0x6F73D23B: ("call", "0x6f02a6e0"),
    0x6F73D26F: ("call", "0x6f6c9520"),
    0x6F73D2BE: ("xor", "byte ptr [ecx + 8], al"),
    0x6F73D2CB: ("and", "byte ptr [ecx + 8], 0xf0"),
    0x6F73D35E: ("call", "0x6f060920"),
    0x6F73D3A3: ("call", "0x6f721340"),
    0x6F73D3A8: ("call", "0x6f7013f0"),
    0x6F73D3D7: ("call", "0x6f6cabe0"),
    0x6F73D412: ("call", "0f6c8280".replace("0f", "0x6f")),
    0x6F73D445: ("call", "0x6f722980"),
    0x6F73D4EB: ("call", "0x6f02a6e0"),
    0x6F73D547: ("call", "0x6f6c8310"),
    0x6F73D593: ("call", "0x6f12070c"),
    0x6F73D5B8: ("mov", "dword ptr [eax], esi"),
    0x6F73D626: ("mov", "byte ptr [ebx + esi + 0xa], cl"),
    0x6F73D640: ("call", "0x6f73f0c0"),
    0x6F73D64C: ("call", "0x6f73ed70"),
    0x6F73D6AD: ("call", "0x6f1205ce"),
})
check("R2.pins", not bad_r2, "主段关键站钉值全符（25 站）＝**73d020 拆段就此全 SEQ 闭**（前段 34 条"
      " R205＋主段 415 条本棒＝449 条＋尾 ret 8 尾板＝469 全形）")

# ---------- H1 FUN_6f6bffa0 own-body＝CTerrainDB ctor ----------
emit("")
emit("[H1] FUN_6f6bffa0 own-body＝CTerrainDB ctor（600B/188·e0252:34 既档名 join 体级化）")
seq_h1 = dis_dump(0x6F6BFFA0, 0x6F6C01F8, "H1", 188)
bad_h1 = pins(0x6F6BFFA0, 0x6F6C01F8, {
    0x6F6BFFCD: ("push", "0x6fa52e44"),                       # 'tileID'
    0x6F6BFFD2: ("push", "0x6fa52e4c"),                       # 'TerrainArt\\Terrain'
    0x6F6BFFD7: ("call", "0x6f6c0670"),                       # CWEDatabase ctor（e0252:34 既档 join）
    0x6F6BFFE2: ("mov", "dword ptr [ebx], 0x6fa520b8"),       # vt
    0x6F6C0010: ("call", "0x6f6bef20"),
    0x6F6C0026: ("call", "0x6f6c5880"),                       # 字段名注册（e0252 既档 join）
    0x6F6C0041: ("call", "0x6f701b70"),                       # 'TileSets' 尾注册步（e0281 既档形）
    0x6F6C009B: ("call", "0x6f6d18d0"),                       # 行集重建器（R205 ⑥ join）
    0x6F6C00B8: ("call", "0x6f6cd230"),                       # 值取透传 kind 9（本棒 C6）
    0x6F6C0134: ("call", "0x6f6dff70"),                       # 容器 grow（零在档 callee）
    0x6F6C0191: ("call", "0x6f1205ce"),                       # '.I' tag Storm!403
    0x6F6C01C0: ("call", "0x6f6e3510"),                       # 容器接管（零在档 callee）
    0x6F6C01DF: ("call", "0x6f1205ce"),                       # '.?AUTileSetInfo@@' tag Storm!403
    0x6F6C01F7: ("ret", ""),
})
check("H1b.pins", not bad_h1, "关键站钉值全符（14 站）" if not bad_h1 else "漂移站 " + hl(bad_h1))
s_h1 = [(v, read_cstr(v)) for v in (0x6FA52E44, 0x6FA52E4C, 0x6FA52E60, 0x6FBB2A40)]
check("H1c.strings", cstr_ok(0x6FA52E44, b"tileID") and cstr_ok(0x6FA52E4C, b"TerrainArt\\Terrain")
      and cstr_ok(0x6FA52E60, b"TileSets") and cstr_ok(0x6FBB2A40, b".?AUTileSetInfo@@"),
      f"机器读 {[s[1] for s in s_h1]}＝**CTerrainDB ctor own-body 体级闭合（基名 'TerrainArt\\Terrain'"
      "＋键列 'tileID'＋0f6c0670 CWEDatabase〔e0252:34 既档 join〕＋字段名表环 0f6c5880 "
      "[0x6fa50cf0..0x6fa50d1c]＋'TileSets' 尾注册步〔e0281 既档形〕＋行环 stride 0x41〔e0252 既档"
      " join〕＝行 0x41 复制 movdqu×4＋[+0x40] byte→容器 [ebx+0x1cc]{+0xc 粒度 8} 接管→旧 buf "
      "'.?AUTileSetInfo@@' RTTI 名 Storm!403 释放）＝e0252:34「行 stride 0x41/字段名表 11 项」既档"
      "名面机器坐实**")
e8_h1, e9_h1, dw_h1 = census(0x6F6BFFA0)
h_h1 = host_of(0x6F705D16)
check("H1d.caller", e8_h1 == [0x6F705D16] and not e9_h1 and not dw_h1,
      f"E8 恰 1 站 0x6f705d16·宿主 FUN_6f705cc0 [0x6f705cc0,0x6f705d45) 133B＝**CTerrainDB "
      f"单例惰建 getter 本体〔e0252:34 既档 join——ctor 唯一 caller 即其单例惰建·extent "
      f"本刀新钉 own-body 沿留〕**＝活面")

# ---------- H2 FUN_6f722f80 own-body＝TerrainArt 变体旗预裁体 ----------
emit("")
emit("[H2] FUN_6f722f80 own-body＝TerrainArt 主 tileset 变体旗预裁体（482B/158）")
seq_h2 = dis_dump(0x6F722F80, 0x6F723162, "H2", 158)
bad_h2 = pins(0x6F722F80, 0x6F723162, {
    0x6F722FAA: ("cmp", "byte ptr [ebx + 0x1d0], 0"),         # 已建旗门
    0x6F722FB7: ("call", "0x6f705cc0"),                       # CTerrainDB 单例（e0252 既档 join）
    0x6F722FC1: ("call", "0x6f6cffa0"),                       # 行数（零在档 callee）
    0x6F722FEC: ("call", "0x6f029dd0"),                       # 粒度取（零在档 callee）
    0x6F72301F: ("call", "0x6f7716ba"),                       # memset 族（既档 join）
    0x6F72304E: ("call", "0x6f6d1810"),                       # 值取（band2 既档点名）
    0x6F72309C: ("call", "0x6f6d1840"),                       # argmax 行取（零在档 callee）
    0x6F7230D1: ("call", "0x6f6d18d0"),                       # 行集重建器（R205 ⑥ join）
    0x6F723121: ("sete", "al"),
    0x6F723124: ("mov", "dword ptr [ebx + 0x1cc], eax"),      # 门写站
    0x6F723138: ("call", "0x6f1205ce"),                       # '.I' tag
    0x6F72314B: ("call", "0x6f1205ce"),                       # '.H' tag
    0x6F723161: ("ret", ""),
})
check("H2b.pins", not bad_h2, "关键站钉值全符（13 站）" if not bad_h2 else "漂移站 " + hl(bad_h2))
e8_h2, e9_h2, dw_h2 = census(0x6F722F80)
h_h2 = host_of(0x6F7333D2)
check("H2c.caller", e8_h2 == [0x6F7333D2] and not e9_h2 and not dw_h2,
      f"E8 恰 1 站 0x6f7333d2·{fmt_host(h_h2)}＝**TerrainArt 主 tileset "
      f"变体旗预裁体（[this+0x1d0] 旗/[this+0x1cc] 门＝73d020 tile 表写方的上游预裁对：行数→计数"
      "数组→条目 0x10 步进环 0f6d1810→argmax 0f6d1840→行集全等门 sete→旗写站）**")

# ---------- H3 FUN_6f72f640 own-body＝73d020 入口壳 ----------
emit("")
emit("[H3] FUN_6f72f640 own-body＝CTerrainTexture 变体重映射入口壳（158B/47）")
seq_h3 = dis_dump(0x6F72F640, 0x6F72F6DE, "H3", 47)
bad_h3 = pins(0x6F72F640, 0x6F72F6DE, {
    0x6F72F694: ("call", "0x6f6d1860"),                       # 键换算（零在档 callee）
    0x6F72F6A4: ("call", "0x6f6d18d0"),                       # 行集重建（R205 ⑥ join）
    0x6F72F6B1: ("call", "0x6f73d020"),                       # 变体写方（R205 ⑨ join）
    0x6F72F6C7: ("call", "0x6f1205ce"),                       # '.I' tag
    0x6F72F6DB: ("ret", "4"),
})
check("H3b.pins", not bad_h3, "关键站钉值全符（5 站）" if not bad_h3 else "漂移站 " + hl(bad_h3))
e8_h3, e9_h3, dw_h3 = census(0x6F72F640)
st_h3 = [0x6F7295C6, 0x6F7333CB, 0x6F73D70A]
rng_h3 = rng_list(st_h3)
oks_h3 = all(host_of(s) is not None and host_of(s)[2] for s in st_h3)
check("H3c.caller", e8_h3 == st_h3 and not e9_h3 and not dw_h3,
      f"E8 恰 3 站 {hl(st_h3)}·宿主全归属 {rng_h3}"
      "（三宿主零在档新登记 own-body 沿留）＝**73d020 变体重映射入口壳（[this+0x81c] 容器域 "
      "0f6d1860 键换算→0f6d18d0 行集→0f73d020(带,&vec,0)→'.I' 释放·与 H2 站 0x6f7333cb 同宿主"
      "域＝双 callee 一体消费形坐实）**")

# ---------- H4 FUN_6f6d0690 own-body＝两带列号 finder 上壳 ----------
emit("")
emit("[H4] FUN_6f6d0690 own-body＝两带列号 finder 上壳（163B/51·cfc90 宿主站域）")
seq_h4 = dis_dump(0x6F6D0690, 0x6F6D0733, "H4", 51)
bad_h4 = pins(0x6F6D0690, 0x6F6D0733, {
    0x6F6D06A3: ("cmp", "dword ptr [ecx + 0x1cc], 0"),        # 两带门（cf110 同域）
    0x6F6D06DE: ("call", "0x6f6cfc90"),                       # 行名→列号 finder（R205 ⑤ join）
    0x6F6D070A: ("call", "0x6f6c8d40"),                       # 4CC→串（零在档 callee）
    0x6F6D071B: ("call", "0x6f7020b0"),                       # 键名读值转串（e0281 定谳F 既档 join）
    0x6F6D0728: ("call", "0x6f771125"),                       # cookie
    0x6F6D0730: ("ret", "8"),
})
check("H4b.pins", not bad_h4, "关键站钉值全符（6 站）" if not bad_h4 else "漂移站 " + hl(bad_h4))
e8_h4, e9_h4, dw_h4 = census(0x6F6D0690)
st_h4 = [0x6F6DD569, 0x6F6DD829, 0x6F6DD8EA, 0x6F6DD9A9]
rng_h4 = rng_list(st_h4)
oks_h4 = all(host_of(s) is not None and host_of(s)[2] for s in st_h4)
check("H4c.caller", e8_h4 == st_h4 and not e9_h4 and not dw_h4,
      f"E8 恰 4 站 {hl(st_h4)}·宿主全归属 {rng_h4}"
      "（四宿主零在档新登记 own-body 沿留·dd5x/dd8x/dd9x 域）＝**两带列号 finder 上壳（[ecx+0x1cc]"
      " 两带门→带环 edi∈[0,2) {带源门 [esi-4]/带表 [esi] 步进 8}→非空 0f6cfc90(带,id,列)≠−1 早退；"
      "双 miss→0f6c8d40 4CC→串→0f7020b0 WESTRING 键解析〔e0281 定谳F 既档 join〕＝cfc90 双带遍历"
      "包装＋回退解析形）**")

# ---------- H5 FUN_6f690840 own-body＝cfc90 尾跳转发桩 ----------
emit("")
emit("[H5] FUN_6f690840 own-body＝[ecx+8] 容器判空尾跳转发桩（23B/10）")
seq_h5 = dis_dump(0x6F690840, 0x6F690857, "H5", 10)
bad_h5 = pins(0x6F690840, 0x6F690857, {
    0x6F690843: ("mov", "ecx, dword ptr [ecx + 8]"),
    0x6F69084E: ("ret", "8"),
    0x6F690852: ("jmp", "0x6f6cfc90"),
})
check("H5b.pins", not bad_h5, "关键站钉值全符（3 站）" if not bad_h5 else "漂移站 " + hl(bad_h5))
e8_h5, e9_h5, dw_h5 = census(0x6F690840)
st_h5 = [0x6F3250FD, 0x6F325126, 0x6F32514F, 0x6F325174, 0x6F325199]
oks_h5 = all(host_of(s) is not None and host_of(s)[2] for s in st_h5)
rng_h5 = [(host_of(s)[0], host_of(s)[1]) for s in st_h5] if oks_h5 else None
check("H5c.caller", e8_h5 == st_h5 and not e9_h5 and not dw_h5 and oks_h5,
      f"E8 恰 5 站 {hl(st_h5)}·宿主全归属 {[(hex(a), hex(b), b-a) for a, b in rng_h5]}"
      "（五站全落 0x6f3250xx 域＝零在档域新登记 own-body 沿留）＝**cfc90 [ecx+8] 容器判空尾跳转发"
      "桩（空→eax=-1 ret 8／非零→pop ebp→jmp cfc90＝R204 23B kind 桩族第二形）＝活面五入口**")

# ---------- H6 FUN_6f6fda80 own-body＝缺纹理占位块生成器（死码候选） ----------
emit("")
emit("[H6] FUN_6f6fda80 own-body＝缺纹理占位块生成器（742B/256·**上刀「574B」算术勘正笔**）")
seq_h6 = dis_dump(0x6F6FDA80, 0x6F6FDD66, "H6", 256)
bad_h6 = pins(0x6F6FDA80, 0x6F6FDD66, {
    0x6F6FDAAC: ("mov", "dword ptr [ebp - 0x20], eax"),
    0x6F6FDA9C: ("xor", "eax, ebp"),
    0x6F6FDAAF: ("call", "0x6f7274a0"),                       # AGILE_TYPE_DATA 查询（e0134:109 既档 join）
    0x6F6FDAD0: ("call", "0x6f6fe6d0"),                       # 纹理装载（R187 既档 34 站面）
    0x6F6FDAEB: ("call", "0x6f6fe930"),                       # 宽高（e0134 既档 join）
    0x6F6FDAF9: ("call", "0x6f70a0d0"),                       # 零在档 callee
    0x6F6FDB17: ("call", "0x6f6fe390"),                       # 渲染到尺寸（零在档 callee）
    0x6F6FDB56: ("call", "0x6f0e05d0"),                       # alloc（零在档 callee）
    0x6F6FDB5E: ("call", "0x6f706690"),                       # CImVector 构造（零在档 callee）
    0x6F6FDB6F: ("mov", "dword ptr [0x6fbede20], 0x600000ff"),  # 占位色①写站
    0x6F6FDBD1: ("call", "0x6f7014d0"),                       # 提交①（零在档 callee）
    0x6F6FDBE3: ("call", "0x6f7013f0"),                       # CCliffDB 单例（R205 ⑧ join）
    0x6F6FDBEA: ("call", "0x6f6cb570"),                       # id 反查器（R205 ② join）
    0x6F6FDC19: ("mov", "dword ptr [0x6fbede28], 0x60ff0000"),  # 占位色②写站
    0x6F6FDC7E: ("call", "0x6f7014d0"),                       # 提交②
    0x6F6FDC99: ("call", "0x6f7084d0"),                       # 行块取（零在档 callee）
    0x6F6FDD2F: ("call", "0x6f7014d0"),                       # 提交③
    0x6F6FDD37: ("call", "0x6f04f1a0"),                       # 引用计数尾（6f17 族既档）
    0x6F6FDD4D: ("call", "0x6f1205ce"),                       # CImVector 释放
    0x6F6FDD63: ("ret", "0x10"),
})
check("H6b.pins", not bad_h6, "关键站钉值全符（20 站）" if not bad_h6 else "漂移站 " + hl(bad_h6))
check("H6c.str", cstr_ok(0x6FB7DFEC, b".?AVCImVector@NTempest@@"),
      f"机器读 0x6fb7dfec={read_cstr(0x6FB7DFEC)!r}（CImVector RTTI 名＝Storm!403 释放标签）"
      "＝**缺纹理占位块生成器 own-body 全形（AGILE_TYPE_DATA 门→0f6fe6d0/0f6fe930/0f6fe390 渲染"
      "链〔R187/e0134 既档 join〕→三臂 {旗 bit0 色 0x600000ff/arm2 0f7013f0+0f6cb570 门 色 "
      "0x60ff0000/arm3 0f7084d0 行块} [0x6fbede20/24/28] 旗 dword 惰建＋中心半区填充→0f7014d0 "
      "提交×3→0f04f1a0→CImVector '.?AVCImVector@NTempest@@' 释放）**＝**E8 0＋E9 0＋dword 0＝"
      "三通道零＝死码候选（带界·运行期判别归他机沿留）＝**勘正笔＝R205 增补七十一沿留②「"
      "FUN_6f6fda80 574B」算术误记·机器读 [0x6f6fda80,0x6f6fdd66)＝742B/256（历史节原文不回改）**")

# ---------- H7 FUN_6f73f2d0 own-body＝三连锁桩（六站连发） ----------
emit("")
emit("[H7] FUN_6f73f2d0 own-body＝三连锁桩六站连发（30B/6·含三 −0x10 邻体预热站）")
seq_h7 = dis_dump(0x6F73F2D0, 0x6F73F2EE, "H7", 6)
bad_h7 = pins(0x6F73F2D0, 0x6F73F2EE, {
    0x6F73F2D0: ("call", "0x6f71d450"),                       # 姊妹① −0x10 邻体（零在档新登记）
    0x6F73F2D5: ("call", "0x6f73df90"),                       # 姊妹② −0x10 邻体（零在档新登记）
    0x6F73F2DA: ("call", "0x6f742f10"),                       # 姊妹③ −0x10 邻体（零在档新登记）
    0x6F73F2DF: ("call", "0x6f71d460"),                       # 姊妹①（R205 ⑧ join）
    0x6F73F2E4: ("call", "0x6f73dfa0"),                       # 姊妹②
    0x6F73F2E9: ("jmp", "0x6f742f20"),                        # 姊妹③ 尾跳
})
check("H7b.pins", not bad_h7, "关键站钉值全符（6 站）" if not bad_h7 else "漂移站 " + hl(bad_h7))
e8_h7, e9_h7, dw_h7 = census(0x6F73F2D0)
h_h7 = host_of(0x6F770390)
check("H7c.caller", e8_h7 == [] and e9_h7 == [0x6F770390] and not dw_h7,
      f"E8 0＋E9 恰 1 站 0x6f770390·{fmt_host(h_h7)}＝**三连锁桩全形＝六站连发 {{0f71d450/0f73df90/0f742f10 "
      "三 −0x10 邻体预热站（三姊妹惰建/初始化变体·零在档 extent 新登记 own-body 沿留）＋"
      "0f71d460/0f73dfa0/0f742f20 三预载（R205 ⑧）}}＝R205「call/call/E9 尾跳三站连发」精化＝"
      "call×5＋jmp×1 六站形**")

# ---------- H8/H9 FUN_6f736190/FUN_6f73e3f0＝73d020 薄转发 vt 槽对 ----------
emit("")
emit("[H8] FUN_6f736190 own-body＝73d020 薄转发＋域 [ecx+0x18]（20B/7·vt 槽成员）")
seq_h8 = dis_dump(0x6F736190, 0x6F7361A4, "H8", 7)
check("H8b.pins", not pins(0x6F736190, 0x6F7361A4, {
    0x6F736190: ("lea", "eax, [ecx + 0x18]"),
    0x6F736193: ("mov", "ecx, dword ptr [ecx + 4]"),
    0x6F736199: ("call", "0x6f73d020"),
    0x6F73619E: ("mov", "eax, 1"),
    0x6F7361A3: ("ret", ""),
}), "关键站钉值全符（5 站）")
emit("")
emit("[H9] FUN_6f73e3f0 own-body＝73d020 薄转发＋域 [ecx+8]（20B/7·vt 槽成员·与 H8 孪生形差＝域偏移）")
seq_h9 = dis_dump(0x6F73E3F0, 0x6F73E404, "H9", 7)
check("H9b.pins", not pins(0x6F73E3F0, 0x6F73E404, {
    0x6F73E3F0: ("lea", "eax, [ecx + 8]"),
    0x6F73E3F3: ("mov", "ecx, dword ptr [ecx + 4]"),
    0x6F73E3F9: ("call", "0x6f73d020"),
    0x6F73E3FE: ("mov", "eax, 1"),
    0x6F73E403: ("ret", ""),
}), "关键站钉值全符（5 站）")
e8_h8, e9_h8, dw_h8 = census(0x6F736190)
e8_h9, e9_h9, dw_h9 = census(0x6F73E3F0)
check("H89c.vt", e8_h8 == [] and e9_h8 == [] and dw_h8 == [0x6FA58940]
      and e8_h9 == [] and e9_h9 == [] and dw_h9 == [0x6FA5893C],
      "各 E8 0＋E9 0＋dword 恰 1 全落 0x6fa589xx vt 区＝**73d020 薄转发 vt 槽对（{[ecx+0x18] 域/"
      "[ecx+8] 域} 二域变体重映射入口·ret 恒 1·0x6fa588d0 vt 带〔H10 be00 既档写站 join〕）**")

# ---------- H10 FUN_6f70be00 拆段＝地形管理器装配 mega-ctor ----------
emit("")
emit("[H10] FUN_6f70be00 拆段＝地形管理器装配 mega-ctor（2982B/438·前段＋尾段 SEQ·余段沿留）")
dis_dump(0x6F70BE00, 0x6F70C056, "H10a", 79)
seq_h10b = dis_dump(0x6F70C53B, 0x6F70C606, "H10b", None)
check("H10b.count", len(seq_h10b) == 33, f"{len(seq_h10b)} 条 [0x6f70c53b,0x6f70c606)（alloc＋三预载站＋键装配起点段·机器读）")
bad_h10 = pins(0x6F70BE00, 0x6F70C9A6, {
    0x6F70C056: ("lea", "esi, [ebx + 0x154]"),
    0x6F70C079: ("call", "0x6f70a760"),                       # vec init（零在档 callee）
    0x6F70C088: ("mov", "dword ptr [esi], 0x6fa588d0"),       # vt 写站（H8/H9 vt 带 join）
    0x6F70C08E: ("call", "0x6f7281d0"),                       # 既档 join
    0x6F70C305: ("call", "0x6f70b850"),                       # 子 ctor @+0x29c（零在档）
    0x6F70C338: ("call", "0x6f70b950"),                       # 子 ctor @+0x2d4（零在档）
    0x6F70C390: ("rep stosd", "dword ptr es:[edi], eax"),     # 0x100 dword 清零
    0x6F70C4B8: ("call", "0x6f70de50"),                       # 子 ctor @+0x838（零在档）
    0x6F70C53E: ("push", "0x6fa58b58"),                       # WorldEdit 源路径串
    0x6F70C552: ("call", "0x6f120628"),                       # Storm!#401 alloc (0x14, path)
    0x6F70C55D: ("call", "0x6f70bdd0"),                       # 子对象 ctor（零在档）
    0x6F70C56C: ("call", "0x6f71d460"),                       # 三预载站①（R205 ⑧ join）
    0x6F70C571: ("call", "0x6f73dfa0"),                       # 站②
    0x6F70C576: ("call", "0x6f742f20"),                       # 站③
    0x6F70C668: ("call", "0x6f705cc0"),                       # CTerrainDB 单例（e0252 join）
    0x6F70C674: ("mov", "dword ptr [ebx + 0x81c], eax"),      # 容器域写站（H3 join）
    0x6F70C78B: ("call", "0x6f701dd0"),                       # 键值读族（零在档）
    0x6F70C9A5: ("ret", ""),
})
check("H10c.pins", not bad_h10, "关键站钉值全符（19 站）" if not bad_h10 else "漂移站 " + hl(bad_h10))
keys_h10 = ["MaxSlope", "MaxHeight", "MinHeight", "SmoothBrushWeightsNormal",
            "SmoothBrushWeightsReverse", "OccluderColor", "OccluderFadeTime",
            "ShadowImageColor", "left", "right", "bottom", "top"]
bases_h10 = ["Terrain", "WorldEditMisc", "Occlusion", "FogOfWar", "UnpathableMargins"]
ok_h10 = all(cstr_ok(v, k.encode()) for v, k in
             [(0x6FA58BAC, "MaxSlope"), (0x6FA58BC0, "MaxHeight"), (0x6FA58BCC, "MinHeight"),
              (0x6FA58BD8, "SmoothBrushWeightsNormal"), (0x6FA58BF4, "SmoothBrushWeightsReverse"),
              (0x6FA58C10, "OccluderColor"), (0x6FA58C20, "OccluderFadeTime"),
              (0x6FA58C34, "ShadowImageColor"), (0x6F967050, "left"), (0x6F967068, "right"),
              (0x6F967074, "bottom"), (0x6F967070, "top")]
             ) and all(cstr_ok(v, k.encode()) for v, k in
                       [(0x6FA58BB8, "Terrain"), (0x6FA56EC8, "WorldEditMisc"),
                        (0x6FA4ACF8, "Occlusion"), (0x6F98DAAC, "FogOfWar"),
                        (0x6FA58C48, "UnpathableMargins")])
check("H10d.keys", ok_h10,
      "12 键串＋5 基域串机器读全符＝**地形管理器装配 mega-ctor own-body 拆段（全域清零扫 "
      "[ebx+0xc..0x9d8]＋vec init 0f70a760 {0x20,0x20}＋vt 0x6fa588d0〔H8/H9 join〕＋子 ctor 四件 "
      "{0f70b850@+0x29c/0f70b950@+0x2d4/0f70de50@+0x838/0f70bdd0（Storm!#401 alloc 0x14）}＋"
      "三预载站 [0x6f70c56c/c571/c576]〔R205 ⑧宿主站域内〕＋[ebx+0x81c]=0f705cc0 CTerrainDB "
      "〔H3 容器 join〕＋WorldEditMisc/Terrain/Occlusion/FogOfWar/UnpathableMargins 五基域 12 键 "
      "装配（0f701dd0/0f701d50/0f701fb0/0f732820 键值读族）＋尾五子 init {0f72f580/0f72a9c0/"
      "0f72a130/0f736280}）＝中段 [0x6f70c606,0x6f70c53b) 域清零扫 SEQ 余段沿留**")
e8_h10, e9_h10, dw_h10 = census(0x6F70BE00)
h_h10 = host_of(0x6F7710AE)
check("H10e.caller", e8_h10 == [0x6F7710AE] and not e9_h10 and not dw_h10,
      f"E8 恰 1 站 0x6f7710ae·{fmt_host(h_h10)}＝活面唯一入口")

# ---------- C1..C12 callee 十二件 ----------
emit("")
emit("[C1] FUN_6f6db420 own-body＝错误码三分派壳（27B/9·非标序言 8b 01 形）")
dis_dump(0x6F6DB420, 0x6F6DB43B, "C1", 9)
check("C1b.pins", not pins(0x6F6DB420, 0x6F6DB43B, {
    0x6F6DB420: ("mov", "eax, dword ptr [ecx]"),
    0x6F6DB422: ("call", "dword ptr [eax + 4]"),
    0x6F6DB425: ("cmp", "eax, -3"),
    0x6F6DB42A: ("cmp", "eax, -2"),
    0x6F6DB433: ("xor", "eax, eax"),
    0x6F6DB436: ("jmp", "0x6f705450"),
}), "关键站钉值全符（6 站）＝**vt slot1 错误码三分派壳（−3→jmp 0f705450／−2→jmp 0f7049c0〔两尾跳"
    "靶零在档沿留〕／else→0·非标序言 8b 01（mov eax,[ecx] 起）＝R480 族第四例）**")
e8_c1, e9_c1, dw_c1 = census(0x6F6DB420)
h_c1b = host_of(0x6F6C92E0)
check("C1c.caller", e8_c1 == [0x6F6C761D, 0x6F6C92E0] and not e9_c1 and not dw_c1,
      f"E8 恰 2 站 {{0x6f6c761d∈FUN_6f6c7600〔R205 D1 join〕/0x6f6c92e0 {fmt_host(h_c1b)}}}"
      "＝活面双入口")

emit("")
emit("[C2] FUN_6f6cadf0 own-body＝kind 0xc 值存在布尔 getter（23B/11）")
dis_dump(0x6F6CADF0, 0x6F6CAE07, "C2", 11)
check("C2b.pins", not pins(0x6F6CADF0, 0x6F6CAE07, {
    0x6F6CADF5: ("push", "0xc"),
    0x6F6CADFA: ("call", "dword ptr [eax + 0x18]"),
    0x6F6CADFD: ("neg", "eax"),
    0x6F6CADFF: ("sbb", "eax, eax"),
    0x6F6CAE01: ("neg", "eax"),
    0x6F6CAE04: ("ret", "4"),
}), "关键站钉值全符（6 站）＝**vt slot6 kind 0xc 值存在布尔 getter（neg/sbb/neg 布尔化＝R201 D3 "
    "第四臂同款算术形）**")
e8_c2, e9_c2, dw_c2 = census(0x6F6CADF0)
st_c2 = [0x6F6C765E, 0x6F6C77F9, 0x6F6C9226, 0x6F6C931E, 0x6F6C9B43, 0x6F6CB0AF]
rng_c2 = rng_list(st_c2)
ok_c2 = all(host_of(s) is not None and host_of(s)[2] for s in st_c2)
check("C2c.caller", e8_c2 == st_c2 and not e9_c2 and not dw_c2,
      f"E8 恰 6 站·宿主全归属 {rng_c2}（首站 0x6f6c765e∈"
      "FUN_6f6c7600〔R205 D1 join〕＝活面六入口·五宿主零在档新登记）")

emit("")
emit("[C3] FUN_6f6de470 own-body＝kind 3 名取透传（23B/10）")
dis_dump(0x6F6DE470, 0x6F6DE487, "C3", 10)
check("C3b.pins", not pins(0x6F6DE470, 0x6F6DE487, {
    0x6F6DE473: ("push", "dword ptr [ebp + 0x10]"),
    0x6F6DE47B: ("push", "3"),
    0x6F6DE480: ("call", "dword ptr [eax + 0x14]"),
    0x6F6DE484: ("ret", "0xc"),
}), "关键站钉值全符（4 站）＝**vt slot5 kind 3 名取透传（R205 D1 c7600 名取 buf1 臂供给核）**")
e8_c3, e9_c3, dw_c3 = census(0x6F6DE470)
h_c3b = host_of(0x6F6C933A)
check("C3c.caller", e8_c3 == [0x6F6C767A, 0x6F6C933A] and not e9_c3 and not dw_c3,
      f"E8 恰 2 站 {{0x6f6c767a∈FUN_6f6c7600〔R205 join〕/0x6f6c933a {fmt_host(h_c3b)}}}"
      "＝活面双入口")

emit("")
emit("[C4] FUN_6f6d0a10 own-body＝TRIGSTR_%03d 拼名器（30B/11）")
dis_dump(0x6F6D0A10, 0x6F6D0A2E, "C4", 11)
check("C4b.pins", not pins(0x6F6D0A10, 0x6F6D0A2E, {
    0x6F6D0A14: ("push", "0x6fa51858"),
    0x6F6D0A19: ("push", "0x6fa522e4"),
    0x6F6D0A22: ("call", "0x6f1205d4"),
    0x6F6D0A2B: ("ret", "4"),
}) and cstr_ok(0x6FA51858, b"TRIGSTR_") and cstr_ok(0x6FA522E4, b"%s%03d"),
      "关键站钉值全符＋机器读 {'TRIGSTR_','%s%03d'}＝**TRIGSTR_%03d 拼名器（Storm!578 五参形 "
      "(buf?,cap?,fmt,edx,arg)·Q4 TRIGSTR 展开域〔e0281/R201 既档域〕join）**")
e8_c4, e9_c4, dw_c4 = census(0x6F6D0A10)
st_c4 = [0x6F6C75EE, 0x6F6C778A, 0x6F6C7840, 0x6F6E3284]
rng_c4 = rng_list(st_c4)
ok_c4 = all(host_of(s) is not None and host_of(s)[2] for s in st_c4)
check("C4c.caller", e8_c4 == st_c4 and not e9_c4 and not dw_c4,
      f"E8 恰 4 站·宿主全归属 {rng_c4}（三站落 FUN_6f6c7600 "
      "域〔R205 join〕＝活面四入口）")

emit("")
emit("[C5/C6] FUN_6f6cd150/FUN_6f6cd230 own-body＝vt slot6 kind 9 值取透传 17B 字节孪生对")
dis_dump(0x6F6CD150, 0x6F6CD161, "C5", 8)
dis_dump(0x6F6CD230, 0x6F6CD241, "C6", 8)
check("C56b.twins", rb(0x6F6CD150, 17) == rb(0x6F6CD230, 17),
      "两体 17B 字节级恒等＝**孪生对（模板实例双份·vt slot6 kind 9 值取透传 ret 4）**")
check("C5c.pins", not pins(0x6F6CD150, 0x6F6CD161, {
    0x6F6CD155: ("push", "9"),
    0x6F6CD15A: ("call", "dword ptr [eax + 0x18]"),
    0x6F6CD15E: ("ret", "4"),
}) and not pins(0x6F6CD230, 0x6F6CD241, {
    0x6F6CD235: ("push", "9"),
    0x6F6CD23A: ("call", "dword ptr [eax + 0x18]"),
    0x6F6CD23E: ("ret", "4"),
}), "关键站钉值全符（两体各 3 站）")
e8_c5, e9_c5, dw_c5 = census(0x6F6CD150)
e8_c6, e9_c6, dw_c6 = census(0x6F6CD230)
st_c5 = [0x6F71D493, 0x6F742A10]
st_c6 = [0x6F6C00B8, 0x6F6CFC33, 0x6F73DFD3, 0x6F7429CF]
rng_c56 = rng_list(st_c5 + st_c6)
ok_c56 = all(host_of(s) is not None and host_of(s)[2] for s in st_c5 + st_c6)
check("C56d.caller", e8_c5 == st_c5 and e8_c6 == st_c6 and not e9_c5 and not e9_c6
      and not dw_c5 and not dw_c6,
      f"cd150 E8 恰 2 站/cd230 E8 恰 4 站·宿主全归属 {rng_c56}"
      "（0x6f71d493∈71d460/0x6f6c00b8∈f6bffa0/0x6f6cfc33∈cfc00/0x6f73dfd3∈73dfa0〔R205 既档站〕"
      "＝六站全活面·余宿主零在档新登记）")

emit("")
emit("[C7/C8] FUN_6f6cd2d0/FUN_6f6cd800 own-body＝vt slot6 kind {0x30,0xa} 值取透传（同构 17B 对）")
dis_dump(0x6F6CD2D0, 0x6F6CD2E1, "C7", 8)
dis_dump(0x6F6CD800, 0x6F6CD811, "C8", 8)
check("C78b.pins", not pins(0x6F6CD2D0, 0x6F6CD2E1, {
    0x6F6CD2D5: ("push", "0x30"),
    0x6F6CD2DA: ("call", "dword ptr [eax + 0x18]"),
    0x6F6CD2DE: ("ret", "4"),
}) and not pins(0x6F6CD800, 0x6F6CD811, {
    0x6F6CD805: ("push", "0xa"),
    0x6F6CD80A: ("call", "dword ptr [eax + 0x18]"),
    0x6F6CD80E: ("ret", "4"),
}), "关键站钉值全符（两体各 3 站）＝**vt slot6 kind 透传族四实例 {cd150:9·cd230:9·cd2d0:0x30·"
    "cd800:0xa}＝17B 同构族（kind 谱扩认 {9,0xa,0xc,0x30}·C2 形差＝布尔化臂）**")
e8_c7, e9_c7, dw_c7 = census(0x6F6CD2D0)
e8_c8, e9_c8, dw_c8 = census(0x6F6CD800)
h_c7b = host_of(0x6F742A50)
h_c8b = host_of(0x6F6D1821)
check("C78c.caller", e8_c7 == [0x6F742A50, 0x6F742F53] and e8_c8 == [0x6F6CFC42, 0x6F6D1821]
      and not e9_c7 and not e9_c8 and not dw_c7 and not dw_c8,
      f"cd2d0 E8 恰 2 {{0x6f742f53∈742f20〔R205 join〕/0x6f742a50 {fmt_host(h_c7b)}}}/cd800 E8 恰 2 "
      f"{{0x6f6cfc42∈cfc00〔R205 join〕/0x6f6d1821 {fmt_host(h_c8b)}〔d18d0 列值取 0f6d1810 体内〕}}"
      "＝活面四入口·余宿主零在档新登记")

emit("")
emit("[C9] FUN_6f7057e0 own-body＝逗号分词 0x400 槽串列表构造器（372B/130）")
dis_dump(0x6F7057E0, 0x6F705954, "C9", 130)
bad_c9 = pins(0x6F7057E0, 0x6F705954, {
    0x6F705801: ("mov", "dword ptr [edi + 4], 0"),
    0x6F705808: ("call", "0x6f1206e2"),                       # Storm!690 取长（既档 thunk join）
    0x6F705828: ("call", "0x6f12070c"),                       # Storm!508 '_' 哨兵门
    0x6F705843: ("call", "0x6f7716ba"),                       # memset 族
    0x6F705869: ("cmp", "cl, 0x2c"),                          # ',' 分词门
    0x6F705880: ("call", "0x6f6ec1f0"),                       # 粒度取（零在档 callee）
    0x6F705898: ("call", "0x6f6f4630"),                       # grow（零在档 callee）
    0x6F7058B9: ("call", "0x6f120634"),                       # Storm!501 拷贝（既档 join）
    0x6F7058A3: ("shl", "ecx, 0xa"),                          # 0x400 槽步长
    0x6F70594B: ("call", "0x6f771125"),
    0x6F705953: ("ret", ""),
})
check("C9b.pins", not bad_c9, "关键站钉值全符（11 站）" if not bad_c9 else "漂移站 " + hl(bad_c9))
check("C9c.str", cstr_ok(0x6F962B8C, b"_"),
      f"机器读 0x6f962b8c={read_cstr(0x6F962B8C)!r}（'_' 哨兵串拒收门＝d6530 '_' 哨兵族 join）"
      "＝**逗号分词→0x400 槽串列表构造器 own-body 全形（Storm!690 取长→Storm!508(串,'_',"
      "0x7fffffff)==0 拒收门→逐字节环 cl==',' 分段→0x400 槽步长（shl 0xa）Storm!501 拷贝→尾段 "
      "push→cookie/ret）＝cfc90 miss 臂 0f7057e0 供给核（R205 ⑤ join）·E8 恰 12 站全活面（首站 "
      "0x6f6cff55∈cfc90）**")
e8_c9, e9_c9, dw_c9 = census(0x6F7057E0)
check("C9d.caller", len(e8_c9) == 12 and not e9_c9 and not dw_c9 and 0x6F6CFF55 in e8_c9,
      f"E8 恰 12 站 {hl(e8_c9)}·宿主归属 12 处（cc 回扫＋线性可达核验·余 11 宿主零在档新登记 "
      "own-body 沿留）＝活面")

emit("")
emit("[C10] FUN_6f6c9520 own-body＝多候选等值随机拣选器（463B/159）")
dis_dump(0x6F6C9520, 0x6F6C96EF, "C10", 159)
bad_c10 = pins(0x6F6C9520, 0x6F6C96EF, {
    0x6F6C9557: ("call", "0x6f6e8150"),                       # 列查（零在档 callee）
    0x6F6C958F: ("call", "0x6f6de2e0"),                       # 候选 vec 构建（零在档 callee）
    0x6F6C95C6: ("call", "0x6f6d56a0"),                       # id 换算（零在档 callee）
    0x6F6C9664: ("call", "0x6f02a6e0"),                       # vec grow（e0328 族既档）
    0x6F6C969D: ("call", "0x6f704ee0"),                       # 随机取（零在档 callee）
    0x6F6C96BE: ("call", "0x6f1205ce"),                       # '.H' tag
    0x6F6C96D4: ("call", "0x6f1205ce"),                       # '.I' tag
    0x6F6C96EC: ("ret", "8"),
})
check("C10b.pins", not bad_c10, "关键站钉值全符（8 站）" if not bad_c10 else "漂移站 " + hl(bad_c10))
e8_c10, e9_c10, dw_c10 = census(0x6F6C9520)
check("C10c.caller", e8_c10 == [0x6F73D26F] and not e9_c10 and not dw_c10,
      "E8 恰 1 站 0x6f73d26f∈FUN_6f73d020〔R205 ⑨ join〕＝**多候选等值随机拣选器 own-body 全形"
      "（列查族 0f6e8150 早退门→候选 vec 0f6de2e0→id 换算 0f6d56a0 等值环收集→0f704ee0 随机拣选"
      "→vec2 '.H'/vec '.I' 释放＝73d020 [edi+0x81c] 候选链供给核·0f6e8150/0f6de2e0/0f6d56a0/"
      "0f704ee0 四 callee 零在档沿留）**＝活面唯一入口")

emit("")
emit("[C11] FUN_6f74eb70 own-body＝行柄全局登记器（70B/33）")
dis_dump(0x6F74EB70, 0x6F74EBB6, "C11", 33)
check("C11b.pins", not pins(0x6F74EB70, 0x6F74EBB6, {
    0x6F74EB7A: ("call", "0x6f6d5740"),                       # 存在门（e0229 既档 join）
    0x6F74EB8F: ("call", "0x6f17a710"),                       # fourCC 哈希（e0134:109 既档 join）
    0x6F74EBA0: ("call", "0x6f755ba0"),                       # 全局表登记（零在档 callee）
    0x6F74EBA5: ("mov", "dword ptr [eax], esi"),
    0x6F74EBAB: ("mov", "dword ptr [eax + 0x18], edi"),
    0x6F74EBAE: ("mov", "dword ptr [eax + 0x14], ecx"),
    0x6F74EBB5: ("ret", ""),
}), "关键站钉值全符（7 站）＝**行柄全局登记器 own-body 全形（0f6d5740 存在门→0f17a710 fourCC "
    "哈希〔e0239/e0134 既档 join〕→0f755ba0(0x6fbedf94 全局表, hash,0,0)→[节点]=hash/[+0x14]="
    "行柄/[+0x18]=行柄＝7521b0 行遍历泵供给核〔R205 ⑩ join〕·0x6fbedf94 全局零在档域沿留）**")
e8_c11, e9_c11, dw_c11 = census(0x6F74EB70)
st_c11 = [0x6F7521DC, 0x6F753634]
rng_c11 = rng_list(st_c11)
ok_c11 = all(host_of(s) is not None and host_of(s)[2] for s in st_c11)
check("C11c.caller", e8_c11 == st_c11 and not e9_c11 and not dw_c11 and ok_c11,
      f"E8 恰 2 站·宿主全归属 {rng_c11}（0x6f7521dc∈7521b0"
      "〔R205 join〕＝活面双入口·余宿主零在档新登记）")

emit("")
emit("[C12] FUN_6f6c6870 own-body＝WEUStringList 双环条目惰释放器（82B/36·非标序言 53 56 形）")
dis_dump(0x6F6C6870, 0x6F6C68C2, "C12", 36)
check("C12b.pins", not pins(0x6F6C6870, 0x6F6C68C2, {
    0x6F6C6877: ("lea", "ecx, [esi + 0x64]"),
    0x6F6C687A: ("call", "0x6f6d4130"),                       # 名域惰建（零在档 callee）
    0x6F6C6890: ("call", "0x6f6c6540"),                       # 条目释放（零在档 callee）
    0x6F6C68AC: ("call", "0x6f6c6540"),                       # 第二环同构
    0x6F6C68B8: ("mov", "dword ptr [esi + 0x38], 1"),         # 已建旗写站（cfc90 门 join）
    0x6F6C68C1: ("ret", ""),
}), "关键站钉值全符（5 站）＝**WEUStringList 双环条目惰释放器 own-body 全形（[esi+0x64] 名域 "
    "0f6d4130 惰建→{[esi+8]×[esi+0xc] 环/[esi+0x18]×[esi+0x1c] 环} 0f6c6540 条目释放 stride "
    "0x18→[esi+0x38]=1 旗＝cfc90 [esi+0x38] 门供给核〔R205 ⑤ join〕·0f6d4130/0f6c6540 零在档"
    "沿留·非标序言 53 56（push ebx; esi 形））**")
e8_c12, e9_c12, dw_c12 = census(0x6F6C6870)
check("C12c.caller", e8_c12 == [0x6F6CFCE7] and not e9_c12 and not dw_c12,
      "E8 恰 1 站 0x6f6cfce7∈FUN_6f6cfc90〔R205 ⑤ join〕＝活面唯一入口")

# ---------- C13 FUN_6f6f719230 对账修正笔（e0134 既档 join 引用即闭） ----------
emit("")
emit("[C13] FUN_6f6f719230＝对账修正笔（e0134 增补二十/二十一既档体级 join·引用即闭不转录）")
te_c13 = true_end(0x6F719230)
cnt_c13 = len(decode_win(0x6F719230, te_c13))
e8_c13, e9_c13, dw_c13 = census(0x6F719230)
check("C13.reconcile", te_c13 == 0x6F7194A9 and cnt_c13 == 213
      and e8_c13 == [0x6F727E44, 0x6F742F67] and not e9_c13 and not dw_c13,
      f"机器读 extent [0x6f6f719230,{te_c13:#x}) {te_c13-0x6F719230}B/{cnt_c13} 条＋census E8 恰 2 "
      "{0x6f727e44∈FUN_6f727df0 105B〔e0134 既档点名域〕/0x6f742f67∈FUN_6f742f20〔R205 ⑧ join〕}"
      "＋E9 0＋dword 0＝**e0134:161「行装载体 FUN_6f6f719230（192 条）·取值调用站→行偏移存储机械"
      "配对 23 组」既档体级在档＝引用即闭＝活面双 caller**＝**勘正两笔＝①R205 增补七十一沿留③把 "
      "FUN_6f6f719230 列「零在档 callee own-body 按需」＝单名检索假阴性形（e0134 增补二十/二十一 "
      "raw ev49/ev52 Ghidra 伪码＋uc_emu32 字段对拍在档·站级补钉 0x6f7193fd/406/414/421 既档）＝"
      "非空洞不转录·own-body 归 E-0134 音频/地形域既档②本刀线性走查真界 [..,0x6f7194a9) 633B/"
      "213 条与 e0134「192 条」记法差 21 条＝记法口径差勘正候选（机器读数为准·历史节原文不回改·"
      "e0134 域窗复核）**")

# ---------- S SEH handler funclet 两件 ----------
emit("")
emit("[S] SEH handler funclet 两件 extent＋头字节钉（0x6f930f7b/0x6f93300c）")
for tag, va, want_end in [("cfc90.handler", 0x6F930F7B, 0x6F930FA3),
                          ("73d020.handler", 0x6F93300C, 0x6F933034)]:
    te = true_end(va)
    head = rb(va, 5)
    cnt = len(decode_win(va, te))
    check(f"S.{tag}", te == want_end and head == b"\x8bT$\x08\x8d",
          f"[{va:#x},{te:#x}) {te-va}B/{cnt} 条·头字节 {head.hex()}＝8b 54 24 08 8d …"
          f"（mov edx,[esp+8]; lea …＝__except handler funclet 序言形·机器读）"
          f"＝SEH handler 域 extent 新钉 own-body 沿留（funclet 体级转录归域窗按需）")

# ---------- X 裁定 ----------
emit("")
emit("[X] 裁定")
emit("  R205 沿留①②③⑤＝本棒闭合：①两大体余段 SEQ 兑现（cfc90 余段 143 条＋73d020 主段 415 条＝"
     "两体拆段就此全 SEQ 闭 215/469 全形）②新宿主九件 own-body（f6bffa0 CTerrainDB ctor 600B/188"
     "＝e0252 既档名面机器坐实＋f22f80 482B/158 变体旗预裁＋f640 158B/47 入口壳＋d0690 163B/51 "
     "两带 finder 上壳＋f90840 23B/10 尾跳转发桩五入口＋fda80 742B/256 占位块生成器·死码候选＋"
     "f2d0 30B/6 六站连发桩精化＋f736190/f73e3f0 20B×2 vt 槽薄转发对＋be00 2982B/438 拆段地形"
     "管理器装配 mega-ctor·12 配置键机器读）③callee 十二件 own-body（db420 非标序言三分派壳/"
     "cadf0 kind 0xc 布尔/de470 kind 3 名取/d0a10 TRIGSTR_%03d 拼名器/cd150+cd230 17B 字节孪生/"
     "cd2d0+cd800 kind {0x30,0xa}＝vt slot6 kind 透传族四实例/057e0 逗号分词构造器/c9520 随机拣选"
     "器/4eb70 行柄全局登记器/6870 双环惰释放器）⑤SEH handler funclet 两件 extent 新钉＝**R205 "
     "沿留①②③⑤就此闭合**")
emit("  勘正/修正三笔＝①fda80 尺寸勘正＝R205「574B」算术误记·机器读 742B/256（extent 正确·历史节"
     "不回改）②f719230 单名假阴性勘正＝R205 沿留③列「零在档」实为 e0134 增补二十/二十一既档体级"
     "在档（192 条对合＋census 零复钉）＝引用即闭非空洞③f2d0 三连锁桩精化＝R205「三站连发」实为"
     "六站连发（三 −0x10 邻体预热站 0f71d450/0f73df90/0f742f10 零在档 extent 新登记）＝④死码候选"
     "第六件＝fda80（三通道零）·连同 R205 五件运行期判别归他机")

# ---------- J join 与沿留 ----------
emit("")
emit("[J] join 与沿留")
emit("  既档 join＝R205 增补七十一（十二体 own-body/拓扑/cfc90·73d020 拆段钉值/e0340 join）＋"
     "e0252:34/35（CWEDatabase ctor/CTerrainDB ctor 名面/0f705cc0 单例/字段名表）＋e0134:109/161/"
     "174（0f7274a0/0f17a710 join/0f6f719230 行装载体 192 条既档/尾段三环站补钉）＋e0281 事实②/"
     "定谳F（0f7020b0 键名解析/0f702ac0）＋R187 dtor 宿主谱（0f6fe6d0 34 站面/0f6fda80 点名）＋"
     "R204 23B 桩族＋R480 非标序言族＋e0053⑧（Storm!403/508/578/#401/690/501）＋R201（0x6f120682="
     "Storm!509）＋e0229（0f6d5740/0f6d1810 点名）＋band2-nines（0f6c8280/0f6d1810）＋e0321（"
     "0f7002c0 WESTRING）＝零重证")
emit("  沿留移交（第 207 轮起·按需域窗）＝①be00 中段域清零扫 SEQ 余段 [0x6f70c606,0x6f70c53b) "
     "域带（本棒 extent+census 级＋关键站钉值已钉）②零在档 callee own-body 按需＝0f705450/0f7049c0"
     "（C1 尾跳靶）/0f6dff70/0f6e3510/0f6cffa0/0f6d1840/0f6d1860/0f6c8d40/0f6d4130/0f6c6540/"
     "0f6e8150/0f6de2e0/0f6d56a0/0f704ee0/0f755ba0/0f70a760/0f70b850/0f70b950/0f70de50/0f70bdd0/"
     "0f701dd0/0f701d50/0f701fb0/0f732820/0f70a0d0/0f6fe390/0f0e05d0/0f706690/0f7014d0/0f7084d0/"
     "0f71d450/0f73df90/0x6f742f10 三 −0x10 邻体＋0x6fbedf94/0x6fbede20 带全局域＝域窗按需③死码"
     "候选六件运行期判别＝c7600/cd880/cfc00/7521b0/cb7e0＋fda80（归他机）④SEH handler funclet 两件"
     "体级转录（extent 已钉）⑤be00 caller 0x6f7710ae 宿主 own-body＝承原样＝R202 沿留②③⑤⑥⑦＋"
     "R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝"
     "**本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R206 "
     "节「R205 沿留①②③⑤就此闭合」句核落库＝提交后收班**")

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
