#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313o_splatstrip_ev2_static.py — E-0313 增补（SPLAT-STRIP-EV2）静态取证探针（零桥 capstone＋PE 数据读）

世界渲染线 SPLAT-STRIP-W（w44 第58轮）七项缺席登记面清账（六项定谳范围；查库命中即引不重复取证）：
  §0 目标身份
  §1 ③z 写回站定谳＋①门极性与分支迷宫定谳：条带提交体前段 [0x6f87a9d0, 0x6f87ab97) 全逐指令转录
  §2 ④恒等基区值定谳：装卸 wrapper 三体转录＋0x6fbf16b8..171c（与 0x6fbf177c 区）字节读＋f32 判读
  §3 ⑥回调 resolver 柄壳族静态面：FUN_6f76f5a0/FUN_6f76f580 全体转录＋caller 普查
  §4 ②顶点数学叶体 FUN_6f1aa530/6f1ab2d0 零桥转录（对拍 REA job ev_3a23c002…/ev_cad0beeb… asm 通道）
  §5 ⑤GL 提交面汇合点对合面（负结论 re-pin＋设备带 wrapper 在档形态对合）
用法：
  python -I evidence/parsers/probe_e0313o_splatstrip_ev2_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313o-splatstrip-ev2-static.txt（确定性输出，双跑同哈希）。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313o-splatstrip-ev2-static.txt")

FUN_BODY = 0x6F87A9D0       # 条带提交体（在档 e0313m §2.1）
BODY_HEAD_END = 0x6F87AA49  # 回调空→直达门跳目标（在档 §2.4 je 目标）
MAZE_END = 0x6F87AB97       # 迷宫段尾＝首个直呼站（在档 §2.1）
FUN_3950 = 0x6F0E3950       # 第三恒等站 wrapper（18B）
FUN_3970 = 0x6F0E3970       # 基 A thunk（13B）
FUN_39E0 = 0x6F0E39E0       # 槽 21 wrapper（13B）
RESOLVER = 0x6F76F5A0       # 柄壳族安装体（resolver；getter 站 0x6f76f5a8／装配站 0x6f76f5af 在档）
SISTER = 0x6F76F580         # 姊妹柄壳（getter 站 0x6f76f58c 在档）
FUN_MGR_GET = 0x6F766760    # 闪电管理器 getter（在档）
FUN_INSTALL_I = 0x6F87B200  # 装配体·索引式（在档）
VTX_A = 0x6F1AA530          # 顶点数学叶体 A（158B，REA job ev_5c47e497… 体界）
VTX_B = 0x6F1AB2D0          # 顶点数学叶体 B（150B，REA job ev_541b65dc… 体界）
VTX_A_END = 0x6F1AA5CE      # 在档 e0313n 谱 exclusive 尾
VTX_B_END = 0x6F1AB366
GATE = 0x6FBF16E8           # 全局门旗（在档 §2.6）
IDENT_B = 0x6FBF16B8        # 基 B 区起点（48B）
IDENT_A = 0x6FBF16EC        # 基 A 区起点（48B）
ARG_177C = 0x6FBF177C       # 第三恒等站 edx 实参（E-0295r 行 847）
SQRT_THUNK = 0x6F771F7A     # IAT thunk（在档）


def main():
    img = PeImage(GAME)
    checks = []
    lines = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    def note(s):
        lines.append(s)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    def u32(va):
        return struct.unpack_from("<I", rd(va, 4))[0]

    def pin(va, expect, note_):
        va = int(va, 16) if isinstance(va, str) else va
        b = rd(va, len(expect) // 2).hex()
        note("  [pin] 0x%08x = %s  # %s" % (va, b, note_))
        chk("pin.%08x" % va, b == expect, "%s != %s" % (b, expect))

    def dis_to(va, maxb, stop_at):
        off = img.va2off(va)
        out = []
        for ins in img.md.disasm(img.data[off:off + maxb], va):
            out.append((ins.address, ins.size, ins.mnemonic, ins.op_str))
            if ins.address + ins.size > stop_at:
                break
        return out

    def body_bounds(fn):
        v = fn
        end = None
        for k in range(0x8000):
            w = v + k
            if img.data[img.va2off(w)] == 0xCC and img.data[img.va2off(w + 1)] == 0xCC:
                end = w
                break
        return end

    def rel_call(va):
        assert rd(va, 1) == b"\xe8", "not E8 @0x%08x" % va
        return (va + 5 + struct.unpack_from("<i", rd(va + 1, 4))[0]) & 0xFFFFFFFF

    def parse_imports():
        e = struct.unpack_from("<I", img.data, 0x3C)[0]
        opt = e + 24
        dd = opt + 0x60
        imp_rva = struct.unpack_from("<I", img.data, dd + 8)[0]
        res = {}
        i = 0
        while True:
            base = img.va2off(img.base + imp_rva) + 20 * i
            oft, ts, fc, nva, fva = struct.unpack_from("<IIIII", img.data, base)
            if oft == 0 and nva == 0:
                break
            dll = img.cstr(img.base + nva, 64)
            entries = []
            walk = oft if oft else fva
            k = 0
            while True:
                th = u32(img.base + walk + 4 * k)
                if th == 0:
                    break
                if th & 0x80000000:
                    entries.append(("#%d" % (th & 0x7FFFFFFF), img.base + fva + 4 * k))
                else:
                    entries.append((img.cstr(img.base + th + 2, 64), img.base + fva + 4 * k))
                k += 1
            res[dll] = entries
            i += 1
        return res

    def dump(name, lo, hi):
        note("  %s [0x%08x, 0x%08x) 全转录：" % (name, lo, hi))
        for a, sz, m, o in dis_to(lo, hi - lo + 8, hi):
            note("    0x%08x  %s %s" % (a, m, o))

    # ============================== §0 ==============================
    note("== §0 目标身份 ==")
    chk("game_sha256", img.sha256 == EXPECTED_GAME_SHA256, img.sha256)
    note("  Game.dll sha256 = %s %s" % (img.sha256, "OK" if img.sha256 == EXPECTED_GAME_SHA256 else "MISMATCH"))
    imports = parse_imports()
    iat_by_va = {}
    for dll, ents in imports.items():
        for nm, va in ents:
            iat_by_va[va] = "%s!%s" % (dll, nm)
    note("  导入 DLL %d 个（OPENGL32 对拍锚＝E-0011）" % len(imports))

    # ============================== §1 前段转录：③z 写回＋①迷宫 ==============================
    note("")
    note("== §1 条带提交体前段 [0x6f87a9d0, 0x6f87ab97) 全逐指令转录（③z 写回站＋①门极性/分支迷宫） ==")
    note("  1.1 体头＋回调分派段 [0x6f87a9d0, 0x6f87aa49)（在档 C4 八结构站对合域）：")
    for a, sz, m, o in dis_to(FUN_BODY, BODY_HEAD_END - FUN_BODY + 8, BODY_HEAD_END):
        note("    0x%08x  %s %s" % (a, m, o))
    note("  1.2 门迷宫段 [0x6f87aa49, 0x6f87ab97)（七读站之间分支结构＝本窗转录域）：")
    maze = dis_to(BODY_HEAD_END, MAZE_END - BODY_HEAD_END + 8, MAZE_END)
    for a, sz, m, o in maze:
        note("    0x%08x  %s %s" % (a, m, o))
    # 1.3 写站普查：全体前段内存为目的的 [edi+X] 站（edi=记录基，在档 ctor/装配体域）
    note("  1.3 记录基 [edi+X] 写站普查（体前段；z 写回定谳）：")
    allpre = dis_to(FUN_BODY, MAZE_END - FUN_BODY + 8, MAZE_END)
    wr = []
    for a, sz, m, o in allpre:
        if m in ("mov", "movq") and (o.startswith("dword ptr [edi") or o.startswith("qword ptr [edi")):
            wr.append((a, m, o))
    for a, m, o in wr:
        note("    0x%08x %s %s" % (a, m, o))
    wr_offs = []
    for a, m, o in wr:
        head = o.split("]")[0]
        if "+ " in head:
            wr_offs.append(int(head.split("+ ")[1].strip(), 0))
        else:
            wr_offs.append(0)
    chk("wr.callback.x", (0x6F87AA29, "movq") in [(w[0], w[1]) for w in wr],
        "0x6f87aa29 movq [edi],xmm0（start.x,y 写回，在档 §2.4）")
    chk("wr.callback.xy", (0x6F87AA3A, "movq") in [(w[0], w[1]) for w in wr],
        "0x6f87aa3a movq [edi+0xc],xmm0（end.x,y 写回，在档 §2.4）")
    chk("wr.dirty", 0x6F87AA42 in [w[0] for w in wr], "0x6f87aa42 mov dword [edi+0x48],1（脏位，在档）")
    chk("wr.z.stations", wr_offs.count(8) == 1 and wr_offs.count(0x14) == 1,
        "z 写回站恰两条：0x6f87aa33 mov [edi+8],eax（start.z）＋0x6f87aa3f mov [edi+0x14],eax（end.z）"
        "＝e0313m §2.4 结构钉漏登两条＝勘正候选（SPLAT-STRIP-W『z 不动』建模系依据两 movq 钉不完整转录）")
    chk("wr.exclusive", sorted(set(wr_offs)) == [0, 8, 0xC, 0x14, 0x48],
        "写站偏移集恰 {0x0(start.xy),0x8(start.z),0xC(end.xy),0x14(end.z),0x48(脏位)}＝前段写面完备枚举")
    chk("wr.z.src", rd(0x6F87AA25, 4) == bytes.fromhex("8b442444") and rd(0x6F87AA36, 4) == bytes.fromhex("8b442438"),
        "z 源＝出参缓冲槽：eax=[esp+0x44]（start.z 出参）／eax=[esp+0x38]（end.z 出参）"
        "＝分派前装填站 0x6f87a9fc mov [esp+0x44],[edi+8]／0x6f87aa03 mov [esp+0x38],[edi+0x14] 对偶")
    chk("wr.buf.edx", rd(0x6F87A9EE, 4) == bytes.fromhex("8d54243c"),
        "edx=&[esp+0x3c]＝start 出参缓冲（3 浮点 x,y@3c..44＋z@44）；栈参=&[esp+0x30]＝end 出参缓冲"
        "（在档 C4『edx/栈=端点出参缓冲』结构对合＋本窗 z 槽位补全）")
    # 1.4 门极性：迷宫结构机械定谳（六 test/jne 块＋值站分类）
    note("  1.4 门旗值站分类（e0313m §2.6『七读站』读法勘正：读站恰 1＋回写站 6）：")
    maze_txt = [(a, m, o) for a, sz, m, o in maze]
    gate_read = [a for a, m, o in maze_txt if m == "mov" and o == "eax, dword ptr [0x6fbf16e8]"]
    gate_write = [a for a, m, o in maze_txt if m == "mov" and o == "dword ptr [0x6fbf16e8], eax"]
    note("    读站（mov eax,[gate]）＝%s" % ", ".join("0x%08x" % a for a in gate_read))
    note("    回写站（mov [gate],eax＝a3 形）＝%s" % ", ".join("0x%08x" % a for a in gate_write))
    chk("gate.read.one", gate_read == [0x6F87AA49], "门旗读站恰 1＝0x6f87aa49（段头；a1 形）")
    chk("gate.write.six", gate_write == [0x6F87AA63, 0x6F87AA99, 0x6F87AACF, 0x6F87AB05, 0x6F87AB3B, 0x6F87AB71],
        "回写站恰 6＝六填充块各一（e0313m §2.6 值站表 aa64/aa9a/aad0/ab06/ab3c/ab72＝a3 disp 起点对合）")
    note("  1.5 六门位块结构（test al,N; jne→跳过＝位1已填；位0→movups×3 填 48B＋or 置位回写）：")
    tests = [(a, o) for a, m, o in maze_txt if m == "test" and o.startswith("al,")]
    jnes = [(a, o) for a, m, o in maze_txt if m == "jne"]
    ors = [(a, o) for a, m, o in maze_txt if m == "or" and o.startswith("eax,")]
    ups = [(a, o) for a, m, o in maze_txt if m == "movups"]
    for a, o in tests:
        note("    0x%08x test %s" % (a, o))
    for a, o in jnes:
        note("    0x%08x jne %s" % (a, o))
    note("    or 站＝%s" % "; ".join("0x%08x %s" % (a, o) for a, o in ors))
    note("    movups 站（16B 槽写）＝%s" % "; ".join("0x%08x %s" % (a, o) for a, o in ups))
    chk("gate.bits.six", [o.split(", ")[1] for _, o in tests] == ["1", "2", "4", "8", "0x10", "0x20"],
        "六门位＝bit0..bit5（位图语义：e0313m/FHRES-EV §B『bit0＝门位』读法勘正候选＝六槽已填位图）")
    chk("gate.polarity", len(jnes) == 6 and jnes[0][1] == "0x6f87aa84",
        "极性＝test al,N; jne＝位 1（已填）→跳过填充块；位 0→填充＋or 置位回写（惰性一次性填充器）")
    chk("gate.fill.pattern", len(ups) == 18 and len(ors) == 6,
        "每块 movups×3（16B 行0/1/2＝48B 矩阵）＋or 置位＝18 movups／6 or")
    slot_heads = [int(o.split("[0x")[1].split("]")[0], 16) for _, o in ups]
    chk("gate.slots.layout", slot_heads[0::3] == [0x6FBF16B8, 0x6FBF16EC, 0x6FBF171C, 0x6FBF174C, 0x6FBF177C, 0x6FBF17AC],
        "六槽首行写址＝16b8/16ec/171c/174c/177c/17ac（步长 0x34/0x30 交替＝门旗 4B 嵌在槽0/槽1 之间）"
        "＝ARG_177C（第五槽）即第三恒等站 edx 实参区")
    note("  1.6 常量源 [0x6f95ac20]（16B，.rdata；e0295 事实⑭在档 {1,0,0,0} 对合）：")
    cst = rd(0x6F95AC20, 16)
    note("    [pin] 0x6f95ac20 = %s" % cst.hex())
    note("    f32 判读＝%r" % (list(struct.unpack("<4f", cst)),))
    chk("gate.const.identity", cst == struct.pack("<4f", 1.0, 0.0, 0.0, 0.0),
        "常量源＝{1.0,0.0,0.0,0.0}（e0295 事实⑭在档对合）＝六槽各填恒等 3×4 行主 12 f32"
        "（1,0,0,0, 0,1,0,0, 0,0,1,0）＝④恒等基区值定谳闭合（BSS 零页首用惰性填充）")
    chk("gate.no.clear", not any(m == "and" and o.startswith("eax,") for _, m, o in maze_txt),
        "段内无 and 清位站＝门位只置不清（填充一次后永跳）")

    # ============================== §2 恒等基区值定谳 ==============================
    note("")
    note("== §2 ④恒等基区值定谳（物理形态＋引用闭包＋写方普查＋装卸 wrapper 三体） ==")
    dsec = [s for s in img.secs if s[0] == ".data"][0]
    dname, dva, dvsize, draw, drsize = dsec
    dfile_end = dva + min(dvsize, drsize)
    dvirt_end = dva + dvsize
    note("  2.1 物理形态：.data va=0x%08x vsize=0x%x rawoff=0x%x rawsz=0x%x ⇒ 文件映射尾=0x%08x、"
         "虚区尾=0x%08x" % (dva, dvsize, draw, drsize, dfile_end, dvirt_end))
    in_bss = dva <= IDENT_B and IDENT_B + 0x64 <= dvirt_end and IDENT_B + 0x64 > dfile_end
    chk("ident.bss.tail", in_bss,
        "0x6fbf16b8..0x6fbf171c（100B：基B 48＋门旗 4＋基A 48）全在 .data 未初始化尾"
        "（>文件映射尾 0x%08x）＝BSS 型零页，PE 文件零初始字节" % dfile_end)
    chk("ident.bss.177c", dva <= ARG_177C and ARG_177C < dvirt_end and ARG_177C >= dfile_end,
        "0x6fbf177c（第三恒等站 edx 实参区）同在未初始化尾")
    note("  2.2 全镜像值出现站复核（字节级 dword；五地址全谱）：")
    allhits = {}
    for val, lab in ((IDENT_B, "IDENT_B_16B8"), (IDENT_A, "IDENT_A_16EC"), (0x6FBF171C, "IDENT_2_171C"),
                     (ARG_177C, "ARG_177C"), (GATE, "GATE_16E8")):
        pat = struct.pack("<I", val)
        hits = []
        for name2, sva, vsize, raw, rsize in img.secs:
            blob = img.data[raw:raw + min(vsize, rsize)]
            i = 0
            while True:
                j = blob.find(pat, i)
                if j < 0:
                    break
                hits.append((name2, sva + j))
                i = j + 1
        allhits[val] = hits
        note("    %s 0x%08x：%s" % (lab, val, " ".join("%s@0x%08x" % h for h in hits) or "0 站"))
        chk("ident.refs.%08x" % val, all(h == ".text" and FUN_BODY <= a < 0x6F87B100 for h, a in hits)
            and 0 < len(hits) <= 7,
            "值出现站全在条带体 [0x6f87a9d0, 0x6f87b100)＝条带体私有引用闭包（e0313m §2.6 对合）")
    chk("ident.arg177c.stations", allhits[ARG_177C] == [(".text", 0x6F87AB37), (".text", 0x6F87ABA7), (".text", 0x6F87B0E9)],
        "0x6fbf177c 恰 3 站（0x6f87ab37∈迷宫段＝本窗新录；e0313m §2.6 未列该地址站表＝谱补全）")
    note("  2.3 区内写方普查（C7 05 绝对立即写形态；值区间 [0x6fbf16b0, 0x6fbf17b0)）：")
    _, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]
    c7hits = []
    for i in range(len(td) - 10):
        if td[i] == 0xC7 and td[i + 1] == 0x05:
            dst = struct.unpack_from("<I", td, i + 2)[0]
            if 0x6FBF16B0 <= dst < 0x6FBF17B0:
                imm = struct.unpack_from("<I", td, i + 6)[0]
                c7hits.append((tva + i, dst, imm))
    for s, d2, m2 in c7hits:
        note("    0x%08x: mov dword [0x%08x], 0x%08x (f32=%r)" % (s, d2, m2, struct.unpack("<f", struct.pack("<I", m2))[0]))
    chk("ident.writer.c7zero", c7hits == [(0x6F87B589, 0x6FBF16B0, 0)],
        "恰 1 站且在区外：0x6f87b589∈每帧体 FUN_6f87b3b0 清 [0x6fbf16b0]=0（区外邻槽）＝区内 C7 05 写站零命中，"
        "基区写方若存在为计算形态（reg 基/复制）＝站级静态不可观测")
    note("  2.4 装卸 wrapper 三体转录（edx/ecx 实参语义）：")
    dump("FUN_6f0e3950（第三恒等站 wrapper）", FUN_3950, 0x6F0E3962)
    dump("FUN_6f0e3970（基 A thunk）", FUN_3970, 0x6F0E397D)
    dump("FUN_6f0e39e0（槽 21 wrapper）", FUN_39E0, 0x6F0E39ED)

    # ============================== §3 resolver 柄壳族 ==============================
    note("")
    note("== §3 ⑥回调 resolver 柄壳族静态面 ==")
    r_end = body_bounds(RESOLVER)
    s_end = body_bounds(SISTER)
    chk("resolver.bounds", r_end == 0x6F76F5B8,
        "FUN_6f76f5a0 体界=[0x6f76f5a0, 0x6f76f5b8)=24B（双 CC 边界 0x6f76f5b8）")
    note("  3.1 FUN_6f76f5a0 全体转录（体界 [0x6f76f5a0, 0x6f76f5b8)=24B）：")
    for a, sz, m, o in dis_to(RESOLVER, r_end - RESOLVER + 8, r_end):
        note("    0x%08x  %s %s" % (a, m, o))
    chk("sister.bounds", s_end == 0x6F76F59C,
        "FUN_6f76f580 体界=[0x6f76f580, 0x6f76f59c)=28B（双 CC 边界 0x6f76f59c）")
    note("  3.2 FUN_6f76f580 全体转录（体界 [0x6f76f580, 0x6f76f59c)=28B）：")
    for a, sz, m, o in dis_to(SISTER, s_end - SISTER + 8, s_end):
        note("    0x%08x  %s %s" % (a, m, o))
    note("  3.2b sister callee FUN_6f87b1e0＋0x6f87b1b0 槽全谱（条带族 setter 域谱）：")
    note("    FUN_6f87b1b0 [0x6f87b1b0, 0x6f87b1c8) 24B 全转录：")
    for a, sz, m, o in dis_to(0x6F87B1B0, 0x20, 0x6F87B1C8):
        note("      0x%08x  %s %s" % (a, m, o))
    note("    FUN_6f87b1d0 [0x6f87b1d0, 0x6f87b1e0) 16B 全转录（在档谱外新成员）：")
    for a, sz, m, o in dis_to(0x6F87B1D0, 0x14, 0x6F87B1E0):
        note("      0x%08x  %s %s" % (a, m, o))
    b_end = body_bounds(0x6F87B1E0)
    note("    FUN_6f87b1e0 [0x6f87b1e0, 0x%08x)=%dB 全转录（在档谱外新成员）：" % (b_end, b_end - 0x6F87B1E0))
    for a, sz, m, o in dis_to(0x6F87B1E0, b_end - 0x6F87B1E0 + 8, b_end):
        note("      0x%08x  %s %s" % (a, m, o))
    txt_b1b0 = " ".join("%s %s" % (m, o) for _, _, m, o in dis_to(0x6F87B1B0, 0x18, 0x6F87B1C8))
    chk("setter.b1b0.domain18", ("movss dword ptr [ecx + 0x18], xmm0" in txt_b1b0)
        and "mov dword ptr [ecx + 0x48], 1" in txt_b1b0,
        "FUN_6f87b1b0＝[rec+0x18] 浮点 setter＋置脏 [rec+0x48]=1（在档 EV3 A『AvgSegLen setter』域偏移补钉＝+0x18）")
    txt_b1d0 = " ".join("%s %s" % (m, o) for _, _, m, o in dis_to(0x6F87B1D0, 0x10, 0x6F87B1E0))
    chk("setter.b1d0.domain38", "mov dword ptr [ecx + 0x38], eax" in txt_b1d0,
        "FUN_6f87b1d0＝[rec+0x38] dword 记录级 setter（无置脏站）＝在档谱外新成员")
    txt_b1e0 = " ".join("%s %s" % (m, o) for _, _, m, o in dis_to(0x6F87B1E0, 0x16, b_end))
    chk("setter.b1e0.idx38", ("mov dword ptr [ecx + 0x38], eax" in txt_b1e0)
        and ("mov ecx, dword ptr [ecx + eax*4]" in txt_b1e0),
        "FUN_6f87b1e0＝[rec+0x38] 索引级 setter（[mgr+8] 数组按 [ebp+8] 取记录；sister 锁存序＝"
        "push ecx 先（索引槽）、push 占位槽写值后）＝域 +0x38 双 setter 谱（记录级 b1d0＋索引级 b1e0）")
    note("  3.3 两体 E8 caller 全 .text 普查（resolver 产品消费方定位面）：")
    _, tva, tvsz, traw, trsz = img.secs[0]
    td = img.data[traw:traw + trsz]

    def rel_sites(target):
        out = []
        n = len(td) - 5
        for i in range(n):
            if td[i] == 0xE8:
                r = struct.unpack_from("<i", td, i + 1)[0]
                if (tva + i + 5 + r) & 0xFFFFFFFF == target:
                    out.append(tva + i)
        return out

    def host_of(station):
        v = station - 1
        while v > tva:
            if img.data[img.va2off(v)] == 0xCC:
                return v + 1
            v -= 1
        return None

    caller_counts = {}
    for fn, lab in ((RESOLVER, "resolver"), (SISTER, "sister")):
        sites = rel_sites(fn)
        caller_counts[fn] = len(sites)
        note("    FUN_%08x %s: %s" % (fn, lab, ", ".join("0x%08x∈0x%08x" % (s, host_of(s)) for s in sites) or "0 站"))
    chk("resolver.callers.16", caller_counts[RESOLVER] == 16,
        "resolver E8 caller 全谱＝16 站（0x6f4cb/0x6f4d2/0x6f503/0x6f508/0x6f5d6/0x6f5dc/0x6f629/0x62f5/"
        "0x6b84/0x6b9a 十域 16 宿主＝安装方产品消费面；业务名沿留不越证）")
    chk("sister.callers.2", caller_counts[SISTER] == 2, "sister E8 caller 恰 2 站（0x6f1f5e76/0x6f6b2ba2）")
    note("  3.4 形态定谳：")
    chk("resolver.shape", rd(RESOLVER, 6) == bytes.fromhex("558becff7508"),
        "resolver＝纯转发柄壳：push [ebp+8]（栈参→第三实参）＋push edx＋push ecx（透传）→getter→"
        "ecx=mgr→call FUN_6f87b200(索引式装配)→ret 4")
    chk("resolver.relay", rd(0x6F76F5A6, 2) == bytes.fromhex("52") or rd(0x6F76F5A6, 1) == b"\x52",
        "实参链＝(ecx=记录索引, edx=callback, 栈=ctx)→FUN_6f87b200(this=mgr, arg1, arg2, arg3)（在档 §2.5b 签名对合）")
    chk("sister.shape", rd(0x6F76F593, 1) == b"\xe8" and rel_call(0x6F76F593) == 0x6F87B1E0,
        "sister＝(ecx, 栈参经 [edx]=栈槽 转址)→getter→ecx=mgr→call FUN_6f87b1e0(mgr, &栈值)→ret 4＝按指针装填形")

    # ============================== §4 顶点数学叶体 ==============================
    note("")
    note("== §4 ②顶点数学叶体零桥转录（对拍 REA job asm 通道 ev_3a23c002…/ev_cad0beeb…） ==")
    for fn, end, lab in ((VTX_A, VTX_A_END, "FUN_6f1aa530"), (VTX_B, VTX_B_END, "FUN_6f1ab2d0")):
        blob = rd(fn, end - fn)
        e8 = 0
        iatish = 0
        for i in range(len(blob) - 5):
            if blob[i] == 0xE8:
                e8 += 1
            if blob[i] == 0xFF and blob[i + 1] == 0x25:
                iatish += 1
        note("  %s [0x%08x, 0x%08x) %dB：E8 站=%d ff25 站=%d（在档谱 callees=0/IAT=- 对合）"
             % (lab, fn, end, end - fn, e8, iatish))
        chk("vtx.%08x.nocall" % fn, e8 == 0 and iatish == 0, "体内零直接 call 零 IAT 间接")
        cc_end = body_bounds(fn)
        chk("vtx.%08x.bounds" % fn, cc_end == end,
            "体界与在档谱对合（双 CC 边界 0x%08x＝exclusive 尾）" % cc_end)
        note("  全转录：")
        for a, sz, m, o in dis_to(fn, end - fn + 8, end):
            note("    0x%08x  %s %s" % (a, m, o))
    # 结构钉（对拍 asm 通道读数）
    pin("6f1aa530", "558bec8b4508", "push ebp; mov ebp,esp; mov eax,[ebp+8]（栈参=矩阵）")
    pin("6f1ab2d0", "558bec8b4508", "push ebp; mov ebp,esp; mov eax,[ebp+8]（栈参=向量）")
    chk("vtx.a.ret4", rd(0x6F1AA5CB, 3) == bytes.fromhex("c20400"), "0x6f1aa5cb ret 4（一栈参）")
    chk("vtx.b.ret4", rd(0x6F1AB363, 3) == bytes.fromhex("c20400"), "0x6f1ab363 ret 4（一栈参）")
    chk("vtx.a.reteax", rd(0x6F1AA5C3, 2) == bytes.fromhex("8bc1"), "0x6f1aa5c3 mov eax,ecx（返回 out 指针）")
    mat_offs_a = ("0x24", "0x28", "0x2c")
    txta = " ".join("%s %s" % (m, o) for _, _, m, o in dis_to(VTX_A, 0xA0, VTX_A_END))
    for off in mat_offs_a:
        chk("vtx.a.translation.%s" % off, ("[eax + %s]" % off) in txta,
            "叶体 A 消费矩阵平移列槽 [m+%s]（3x4 完整消费＝在档公式 m[9+i] 平移项）" % off)
    txtb = " ".join("%s %s" % (m, o) for _, _, m, o in dis_to(VTX_B, 0x98, VTX_B_END))
    for off, st in (("[ecx + 0x24]", "0x6f1ab304"), ("[ecx + 0x28]", "0x6f1ab333"), ("[ecx + 0x2c]", "0x6f1ab35d")):
        chk("vtx.b.wb.%s" % st, ("%s, xmm1" % off) in txtb.replace("dword ptr ", ""),
            "写回站 0x%s movss %s, xmm1＝平移列累加（在档『平移列+=M·v』对合）" % (st[2:], off))
    note("  数学语义判读（asm/伪码双通道对拍；在档引用面＝e0265 公式／e0235 平移列／e0304 事实⑪）：")
    note("    FUN_6f1aa530(out=ECX, v=EDX, m=[esp+4])：out[i] = Σ_j m[j*3+i]·v[j] + m[9+i]，i=0..2；返回 EAX=out。")
    note("      ＝3×4 列主序矩阵×点（第四列 m[9..11] 为平移），与 e0265 在档公式 out[i]=m[i]x+m[i+3]y+m[i+6]z+m[i+9] 逐项一致。")
    note("    FUN_6f1ab2d0(M=ECX, v=[esp+4])：M[9+i] += Σ_j M[j*3+i]·v[j]，i=0..2。＝平移列累加＝T(v)·M 复合的平移增量式")
    note("      （e0235『平移列+=M·v』／e0302『M←T(−P)·M 内联同体』在档读法对合）。两体纯标量 SSE（movss/mulss/addss），")
    note("      无分支无循环无外部内存；callees 空表（REA job ev_21908145…/ev_94272fb4… 双证）。")

    # ============================== §5 GL 汇合点对合 ==============================
    note("")
    note("== §5 ⑤GL 提交面汇合点对合面（负结论 re-pin＋设备带 wrapper 在档形态对合） ==")
    note("  5.1 条带体唯一导入触点复核（在档 §2.3）：")
    chk("gl.sqrtthunk", rd(SQRT_THUNK, 6) == bytes.fromhex("ff2524e4946f"),
        "0x6f771f7a＝IAT thunk jmp [0x6f94e424]＝%s" % iat_by_va.get(0x6F94E424, "?"))
    gl_names = [nm for dll, ents in imports.items()
                if dll.lower().replace(".dll", "") == "opengl32" for nm, _ in ents]
    note("    OPENGL32 导入 %d 项（E-0011 对拍锚）；条带体直呼闭包 GL 零命中（e0313n §2.3 在档带界维持）" % len(gl_names))
    chk("gl.import.count", len(gl_names) == 50, "OPENGL32 导入恰 50 项（E-0011）")
    note("  5.2 设备带汇合点（E-0254 行 166 在档对合）：恒等基装卸五站目标＝设备带基 A/B 槽写站：")
    note("    基 B＝设备 ctx+0x16c（槽 21 体 FUN_6f0e7230 12 dword 直拷；wrapper FUN_6f0e39e0＝vt+0x54 派发）；")
    note("    基 A＝设备 ctx+0x13c（槽 20 体 FUN_6f0e71a0；FUN_6f0e3970＝基 A thunk）；")
    note("    尾置 ctx+0xbe0=1 脏旗→FUN_6f0ead80 每帧重合成→FUN_6f0f0f30 GL_MODELVIEW＝GL 提交汇合点（在档事实B）。")
    note("    条带体恒等装卸＝向设备带基区写恒等阵（本窗 §2 值定谳），GL 面本身归设备带＝负结论带界维持（不越证）。")

    # ---------- 汇总 ----------
    npass = sum(1 for _, ok2, _ in checks if ok2)
    note("")
    note("== 汇总 ==")
    note("PASS %d/%d" % (npass, len(checks)))
    for n2, ok2, d2 in checks:
        if not ok2:
            note("[FAIL] %s %s" % (n2, d2))
    head = "E-0313 增补（SPLAT-STRIP-EV2）静态探针 evidence/parsers/probe_e0313o_splatstrip_ev2_static.py\n"
    head += "探针 sha256 %s\n目标 Game.dll sha256 %s\n" % (
        hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest(), img.sha256)
    head += "REA job 读数 spool/out-20261210123147-vtxleaf-pvpk.json（ev_3a23c002…asm A／ev_cad0beeb…asm B／"
    head += "ev_5c47e497…info A／ev_541b65dc…info B／ev_21908145…callees A／ev_94272fb4…callees B）\n\n"
    out = head + "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        if npass != len(checks):
            print("SELF-CHECK FAILED (%d/%d) — 不写入" % (npass, len(checks)))
            for n2, ok2, d2 in checks:
                if not ok2:
                    print("  [FAIL] %s %s" % (n2, d2))
            sys.exit(1)
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(out)
        print("WROTE %s (%d B) PASS %d/%d" % (SUMMARY_OUT, len(out.encode("utf-8")), npass, len(checks)))
    else:
        print(out)
        print("PASS %d/%d" % (npass, len(checks)))


if __name__ == "__main__":
    main()
