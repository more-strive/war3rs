# -*- coding: utf-8 -*-
# probe_e0300_splat_defer_ev_cd.py -- SPLAT-DEFER-EV Part C/D（被 probe_e0300_splat_defer_ev.py 导入）
# Part C：面③ [terrain+0xf0] 写站双通道普查＋装载链静态半边＋E-0314 U-1 对账（TerrainCellRarity）
# Part D：面④ byte13（rec+0xd）位语义写站＋缺口腔证
# 只读盘面；语料经 probe_e0130_mpq_effective.Arch 只读读取，不落盘入仓。
import hashlib
import importlib.util
import re
import struct
import sys
from collections import Counter
from pathlib import Path

_here = Path(__file__).resolve().parent
if str(_here) not in sys.path:
    sys.path.insert(0, str(_here))


def _mpq_module():
    spec = importlib.util.spec_from_file_location(
        "mpqe", _here / "probe_e0130_mpq_effective.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


BS = chr(92)
CORPUS = _here.parents[1] / "testdata" / "WarcraftIIIFrozenThrone"

# 面③ 写站与装载链锚
F0_SITES = {
    0x6F70BF6C: ("mov dword ptr [ebx + 0xf0], 0", 0x6F70BE00),   # CTerrain ctor 清 0
    0x6F713FE9: ("mov dword ptr [edi + 4], eax", 0x6F713FA0),    # 经 +0xec 头写计数（无效 id 附加）
    0x6F713F0A: ("mov dword ptr [edi + 4], eax", 0x6F713E90),    # 经 +0xec 头写计数（有效 id 附加）
    0x6F71D432: ("mov dword ptr [esi + 0xf0], 0", 0x6F71D3D0),   # 表拆除清 0
    0x6F76BB26: ("mov dword ptr [ecx + 0xf0], eax", 0x6F76BB20),  # setter（全镜像零引用）
    0x6F76F263: ("mov dword ptr [eax + 0xf0], esi", 0x6F76F250),  # 异对象：[0x6fbee15c] 0x150B 单例
    0x6F74AB29: ("mov dword ptr [esi + 0xf0], 0", 0x6F74A970),   # 异对象：CWorldObjects ctor（RTTI .?AVCWorldObjects@@）
}
# 面④ byte13 位写站（word [rec+0xc]）
B13_SITES = {
    0x6F714FD9: ("or word ptr [ebx + 0xc], ax", 0x6F714E20, 0x8000),   # 笔刷去重位 bit7（置）
    0x6F715081: ("and word ptr [eax + ecx*4 + 0xc], bx", 0x6F714E20, 0x7FFF),  # 笔刷矩形收尾清
    0x6F71A062: ("or word ptr [esi + 0xc], ax", 0x6F719FA0, 0x0100),   # 可建造位 bit0（置）
    0x6F71A06B: ("or word ptr [esi + 0xc], ax", 0x6F719FA0, 0x0200),   # 可建判定缓存位 bit1（置）
    0x6F71A07D: ("and word ptr [esi + 0xc], ax", 0x6F719FA0, 0xFEFF),  # 可建造位 bit0（清）
    0x6F71A086: ("or word ptr [esi + 0xc], ax", 0x6F719FA0, 0x0200),   # 可建判定缓存位 bit1（置，不可建分支）
    0x6F72D38A: ("or word ptr [ebx + 0xc], ax", 0x6F72D1D0, 0x0400),   # cliff 判定缓存值 bit2（置）
    0x6F72D393: ("or word ptr [ebx + 0xc], ax", 0x6F72D1D0, 0x0800),   # cliff 判定缓存有效位 bit3（置）
    0x6F72D3A6: ("and word ptr [ebx + 0xc], ax", 0x6F72D1D0, 0xFBFF),  # cliff 缓存值 bit2（清）
    0x6F72D3AF: ("or word ptr [ebx + 0xc], ax", 0x6F72D1D0, 0x0800),   # cliff 缓存有效位 bit3（置）
}

TERRAIN_SLK_COUNTS = {
    "A": 8, "B": 8, "C": 7, "D": 8, "F": 6, "G": 8, "I": 9, "J": 9, "K": 8,
    "L": 6, "N": 7, "O": 8, "Q": 8, "V": 8, "W": 6, "X": 9, "Y": 9, "Z": 9,
}
CELL_RARITY = {16: 85, 17: 85, 0: 85, 4: 85, 8: 85, 12: 85,
               1: 10, 5: 10, 9: 10, 13: 10, 2: 4, 6: 4, 10: 4, 14: 4,
               3: 1, 7: 1, 11: 1, 15: 1}


def part_c(S, RIG, out, A):
    out("== C 面③ [terrain+0xf0]：写站双通道普查＋装载链静态半边＋E-0314 U-1 对账 ==")
    ok = True
    txt = {}
    for site, (want, host) in F0_SITES.items():
        t = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(host)}
        got = t.get(site)
        txt[site] = got
        ok &= A(got == want, "C1 钉 %s = %r（宿主 %s）" % (hex(site), want, hex(host)), "实得 %r" % got)
    # 通道一：地形带 disp==0xF0 指令级普查
    rows = S.disp_hits(0x6F700000, 0x6F780000, 0xF0)
    mov_rows = [(a, t, h) for a, t, h in rows if t.startswith("mov")]
    writes = [(a, t, h) for a, t, h in mov_rows
              if re.match(r"^mov (dword|qword|word|byte) ptr \[.*\],", t)]
    ok &= A(len(mov_rows) == 21, "C2 通道一：地形带 disp==0xF0 的 mov 恰 21 处（读 16＋写 5）",
            "mov=%d 全部=%d" % (len(mov_rows), len(rows)))
    ok &= A(len(writes) == 5 and set(a for a, _t, _h in writes) ==
            {0x6F70BF6C, 0x6F71D432, 0x6F76BB26, 0x6F76F263, 0x6F74AB29},
            "C2 通道一：写形恰 5＝CTerrain 面 4（ctor/表拆/setter/异对象单例）＋CWorldObjects ctor 异对象",
            "实得 %s" % [hex(a) for a, _t, _h in writes])
    ok &= A(S.e8e9_sites(0x6F76BB20) == [] and len(S.refs_rel32(0x6F76BB20)) == 0 and len(S.refs_abs(0x6F76BB20)) == 0,
            "C2 setter FUN_6f76bb20 全镜像零引用（三形）——静态不可达")
    tb10 = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(0x6F76BB10)}
    ok &= A(tb10.get(0x6F76BB16) == "mov dword ptr [ecx + 0x820], eax" and
            tb10.get(0x6F76BB26) == "mov dword ptr [ecx + 0xf0], eax",
            "C2 FUN_6f76bb10＝[ecx+0x820]（回调槽 setter）与 [ecx+0xf0]（tileset 数 setter）孪生形；后者全镜像零引用")
    # 通道二：裸字节 disp32==0xF0（不依赖线性反汇编起点）
    img = S.img
    d = S.data
    tva, traw, tn = img.tva, img.traw, min(img.text[2], img.text[4])
    pat = struct.pack("<I", 0xF0)
    hits, i = [], traw
    while True:
        i = d.find(pat, i, traw + tn)
        if i < 0:
            break
        hits.append(tva + (i - traw))
        i += 1
    decoded = []
    undec = 0
    for va in hits:
        o = img.va2off(va)
        got = None
        for modrm_off, sib in ((o - 1, False), (o - 2, True)):
            modrm = d[modrm_off]
            mod, rm = modrm >> 6, modrm & 7
            if mod != 2 or (sib and rm != 4) or ((not sib) and rm == 4):
                continue
            st = modrm_off - 1
            if d[st] in (0x66, 0x67):
                st -= 1
            try:
                ins = next(img.mdd.disasm(d[st:st + 16], img.off2va(st)))
            except StopIteration:
                continue
            if ins.address != img.off2va(st) or not ins.operands:
                continue
            op0 = ins.operands[0]
            if op0.type == 3 and op0.mem.disp == 0xF0:
                got = ins
                break
        if got is None:
            undec += 1
            continue
        if got.mnemonic == "mov" and "0xf0]" in got.op_str.split(",")[0]:
            decoded.append(got.address)
    band = [a for a in decoded if 0x6F700000 <= a < 0x6F780000]
    ok &= A(len(hits) == 1444, "C3 通道二：.text 裸 disp32==0xF0 共 1444 处", "实得 %d" % len(hits))
    ok &= A(set(band) == set(a for a, _t, _h in writes),
            "C3 通道二：地形带 write-form 与通道一写站同集（互独立通道零出入）", "band=%s" % [hex(a) for a in band])
    # 装载链：+0xec 头与两个计数写站（经 edi 基址 disp4，位移普查盲区）
    ok &= A(len(S.disp_hits(0x6F700000, 0x6F780000, 0xEC, ("lea",))) == 1,
            "C4 地形带 disp==0xEC lea 恰 1＝0x6f713fac（FUN_6f713fa0 取表头）")
    t13fa0 = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(0x6F713FA0)}
    ok &= A(t13fa0.get(0x6F713FAC) == "lea edi, [ecx + 0xec]" and
            t13fa0.get(0x6F713FE9) == "mov dword ptr [edi + 4], eax",
            "C4 FUN_6f713fa0：计数经 [ecx+0xec]+4 间接写（disp 0xF0 普查盲区的机理）")
    # 头装载循环 FUN_6f733230
    t30 = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(0x6F733230)}
    for a, t in {
        0x6F7332C8: "cmp dword ptr [ebp + 0x10], 0",      # flag==0 → 整循环跳过
        0x6F7332D2: "cmp dword ptr [esi + 0x1cc], 0",     # 显式 tileset 旗
        0x6F7332E5: "call 0x6f7274a0",                    # tile id → DB 行
        0x6F7332DF: "mov ecx, dword ptr [ebp - 0x218]",   # id 装入 ecx（6f7274a0 参数）
        0x6F733309: "call 0x6f713fa0",                    # 无效 id → 空条目附加
        0x6F733395: "call 0x6f713e40",                    # 有效 id → 纹理条目附加
    }.items():
        ok &= A(t30.get(a) == t, "C5 头装载循环钉 %s = %r" % (hex(a), t), "实得 %r" % t30.get(a))
    t20 = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(0x6F73D020)}
    for a, t in {
        0x6F73D199: "call 0x6f71d3d0",                    # 重建前拆表
        0x6F73D1B8: "call 0x6f713e40",                    # 逐 id 登记
        0x6F73D2C3: "cmp eax, dword ptr [edi + 0xf0]",    # 角点重映射钳制（nibble>=n_ts 清零）
        0x6F73D2CB: "and byte ptr [ecx + 8], 0xf0",
        0x6F73D29B: "mov al, bl",
    }.items():
        ok &= A(t20.get(a) == t, "C6 FUN_6f73d020 尾角点重映射环钉 %s = %r" % (hex(a), t), "实得 %r" % t20.get(a))
    # U-1 对账：mgr+0xa0 权重表填充体（ctor 唯一站 0x6f70c978）
    t870 = {i.address: ("%s %s" % (i.mnemonic, i.op_str)).rstrip()
            for i in S.img.iter_func(0x6F70C870, 400, False)}
    ok &= A(t870.get(0x6F70C978) == "call 0x6f72f580",
            "C7 CTerrain ctor 0x6f70c978 恰调 FUN_6f72f580（mgr+0xa0 权重表唯一填充站）",
            "实得 %r" % t870.get(0x6F70C978))
    t80 = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(0x6F72F580)}
    for a, t in {
        0x6F72F593: "cmp dword ptr [ebx + 0xa4], 0x12",
        0x6F72F5D9: "mov dword ptr [esi + 4], 0x12",      # 表容量/计数恒 18
        0x6F72F5E3: "push 0x6f986298",                    # "%02d"
        0x6F72F5F3: "mov eax, dword ptr [ebx + 0xa8]",
        0x6F72F606: "mov dword ptr [ecx + eax], edi",     # 条目 value=id（0..17）
        0x6F72F61E: "mov dword ptr [esi + 4], eax",       # 条目 weight=查表值
        0x6F72F611: "mov ecx, 0x6fa592cc",                # 节名 "TerrainCellRarity"
    }.items():
        ok &= A(t80.get(a) == t, "C8 FUN_6f72f580 钉 %s = %r" % (hex(a), t), "实得 %r" % t80.get(a))
    # 语料：Terrain.slk 字母计数 + TerrainCellRarity 18 值（生效档＝覆盖序首中）
    M = _mpq_module()
    def rd(arc, name):
        return M.Arch(arc, 0, str(CORPUS / arc)).read_file(name.encode())[0]
    slk = None
    src_arc = None
    for arc in ("War3Patch.mpq", "War3X.mpq", "War3.mpq"):
        d = rd(arc, "TerrainArt" + BS + "Terrain.slk")
        if d is not None:
            slk, src_arc = d, arc
            break
    ok &= A(slk is not None, "C9 TerrainArt%sterrain.slk 在档（首中 %s，%dB sha256 %s）" % (
        BS, src_arc, len(slk) if slk else 0,
        hashlib.sha256(slk).hexdigest()[:16] if slk else "-"))
    grid = _parse_slk(slk)
    ys = sorted(set(y for _x, y in grid))
    rows = [(grid.get((1, y)) or "") for y in ys[1:]]
    cnt = Counter(r[0] for r in rows if r)
    ok &= A(len(rows) == 177, "C9 Terrain.slk 数据行 177（E-0252 既档数）", "实得 %d" % len(rows))
    bad = {L: cnt.get(L, 0) for L in TERRAIN_SLK_COUNTS if cnt.get(L, 0) != TERRAIN_SLK_COUNTS[L]}
    ok &= A(bad == {}, "C9 字母计数 18 谱 == 引擎非自定义路径预期计数", "不符 %s" % bad)
    ok &= A(cnt.get("L") == 6 and cnt.get("I") == 9 and cnt.get("W") == 6,
            "C9 'L'=6/'I'=9/'W'=6（BootyBay/LostTemple/GnollWood 头 n_ts 6/9/6 对合）")
    wed = rd("War3Patch.mpq", "UI" + BS + "WorldEditData.txt")
    txt_wed = wed.decode("utf-8", "replace")
    m = re.search(r"(?ms)^\[TerrainCellRarity\][^\r\n]*\r?\n(.*?)(?=^\[|\Z)", txt_wed)
    vals = {}
    if m:
        for line in m.group(1).splitlines():
            line = line.split("//")[0].strip()
            if "=" in line:
                k, v = line.split("=", 1)
                if k.strip().isdigit() and v.strip().isdigit():
                    vals[int(k.strip())] = int(v.strip())
    ok &= A(wed is not None and len(wed) == 48061 and
            hashlib.sha256(wed).hexdigest() == "0c29dcfc58d02c2a227d3549e8da06ddd7ee046c70138c5782ba17daec9a93a4",
            "C10 生效 UI%sWorldEditData.txt＝War3Patch.mpq exact（48061B sha256 0c29dcfc…9a93a4）" % BS)
    ok &= A(vals == CELL_RARITY, "C10 [TerrainCellRarity] 18 键值 == E-0314 U-1 权重表运行期内容",
            "不符 %s" % {k: (vals.get(k), CELL_RARITY[k]) for k in set(vals) | set(CELL_RARITY)
                         if vals.get(k) != CELL_RARITY[k]})
    ok &= A(sum(CELL_RARITY.values()) == 570 and sorted(CELL_RARITY) == list(range(18)),
            "C10 权重和 570（注释「normalized by their sum」＝装载前原始值；引擎运行期再按 Σ 归一）＋键域 0..17")
    return ok


def _parse_slk(b):
    """最小 SLK 读取（沿 e0252-probe-terrain-tex.parse_slk）：C;X<c>;Y<r>;K"v"。"""
    grid = {}
    last_y = 0
    for line in b.decode("latin1").splitlines():
        if not line.startswith("C;"):
            continue
        x = y = None
        val = None
        for tok in line.split(";")[1:]:
            if tok.startswith("X"):
                x = int(tok[1:])
            elif tok.startswith("Y"):
                y = int(tok[1:])
            elif tok.startswith("K"):
                k = tok[1:]
                if k.startswith('"'):
                    val = k.strip('"')
                elif k and k != "0" and not k.startswith("#"):
                    val = k
        if y is not None:
            last_y = y
        if x is not None:
            grid[(x, last_y)] = val
    return grid


def part_d(S, RIG, out, A):
    out("== D 面④ byte13（rec+0xd＝word[rec+0xc] 高字节）位语义＋缺口腔证 ==")
    ok = True
    for site, (want, host, imm) in B13_SITES.items():
        t = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(host)}
        got = t.get(site)
        ok &= A(got == want, "D1 钉 %s = %r（宿主 %s，位 0x%04x）" % (hex(site), want, hex(host), imm),
                "实得 %r" % got)
    # 缺口腔证：byte13 bit4/5/6（0x1000/0x2000/0x4000）零写站
    # 通道一：地形带 word [reg+0xc] 的 or/and 全体
    rows_c = S.disp_hits(0x6F700000, 0x6F780000, 0xC, ("or", "and"))
    word_rows = [(a, t, h) for a, t, h in rows_c if t.startswith(("or word ptr", "and word ptr"))]
    table_sites = set(B13_SITES)
    ok &= A(table_sites <= set(a for a, _t, _h in word_rows),
            "D2 通道一：byte13 十写站全部在 word [reg+0xc] or/and 全集中",
            "全集 %d 处：%s" % (len(word_rows), [(hex(a), t) for a, t, _h in word_rows]))
    imms = set()
    for _a, t, _h in word_rows:
        m = re.search(r"(0x[0-9a-f]+)$", t)
        if m:
            imms.add(int(m.group(1), 16))
    ok &= A(imms != set() and imms <= {0x02, 0x04, 0x08, 0x10, 0x40},
            "D2 通道一：立即数形 or/and 全部落 byte12 位域（0x02..0x40）——byte13 位无一立即数形写站",
            "立即数集=%s" % sorted(hex(x) for x in imms))
    ok &= A(all(h in (0x6F714E20, 0x6F719FA0, 0x6F72D1D0, 0x6F733490, 0x6F743820)
                for a, t, h in word_rows if a in table_sites),
            "D2 byte13 站宿主全部 ∈ 角记录带五体（装载器主循环/两读体/可建判定/cliff 判定/笔刷）")
    # 通道二：模板/读体清点 byte13 可能写法（byte 槽 [reg+0xd] 位移写站）
    rows_d = S.disp_hits(0x6F700000, 0x6F780000, 0xD, ("mov", "or", "and", "xor"))
    byte13_rows = [(a, t, h) for a, t, h in rows_d
                   if re.match(r"^(mov|or|and|xor) (dword|word|byte) ptr \[(?!ebp)", t)]
    ok &= A(byte13_rows == [], "D3 通道二：地形带非栈帧 [reg+0xd] 位移写站 0（byte13 无独立字节写站；[ebp+0xd] 栈槽两处不计）",
            "实得 %s" % [(hex(a), t) for a, t, _h in byte13_rows])
    # 位图声明（转录句，非断言）
    out("D4 位图：bit0=0x100 可建造位（FUN_6f719fa0：tile buildable＋邻格复核 6f72e430/6f72e320）")
    out("D4 位图：bit1=0x200 可建造判定缓存有效（写读同体 0x6f719fd0..0x6f719fe2；装载旗==0 才写）")
    out("D4 位图：bit2=0x400 cliff 角型判定缓存值（FUN_6f72d1d0＝四邻格 cliff 层 min/max→本格==max，E-0300 既档对合）")
    out("D4 位图：bit3=0x800 cliff 判定缓存有效（同体；E-0300 行 2322 bit10/bit11 读法＝本表 bit2/bit3）")
    out("D4 位图：bit4..6=0x1000/0x2000/0x4000 零写站（通道一 word+0xc 全集 26 站：立即数形全落 byte12 位域、寄存器形宿主除角记录五体十站外均属他结构带）")
    out("D4 位图：word+0xc 全集中宿主 0x6f720470/0x6f7204c0/0x6f729260/0x6f72f980/0x6f73d9f0/0x6f73f350 不属角记录带（他结构 word+0xc 字段，不归 byte13 面）")
    out("D4 位图：bit7=0x8000 笔刷去重位（FUN_6f714e20 编辑器笔刷带：刷前测/处理后置/矩形收尾 0x7fff 全清）")
    out("D4 对账：E-0314 Q1 rec+0xc 旗域（bit0 边界/bit2 过渡脏/0x40 NOTH）全落 byte12——与 byte13 位图互补不冲突")
    out("D4 对账：E-0298 无 rec+0xc 高字节旗域条目（全文检索零命中）——本面补齐该缺口")
    out("D4 对账：byte12 位域两版不同源——v11＝五位或恒 0（增补十八 §D）；v10＝流 word 直读（B7）")
    return ok
