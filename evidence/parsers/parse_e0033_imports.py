# -*- coding: utf-8 -*-
"""E-0033 前置探测：Game.dll 序号导入 → Storm.dll 导出归属 + 注册表包装定位。

纯本地 PE 解析，无 REA。三段输出：
  [1] Game.dll 导入描述符（含按序号导入的 DLL 与序号集合）
  [2] Storm.dll 导出表（Base=101, 814 项, 54 有名）+ 目标序号族 → RVA/名称
  [3] 注册表归属：Storm.dll 对 ADVAPI32 Reg* 槽的 `FF 15/25 <abs32>` 引用，
      按导出 RVA 排序划分函数区间，落在哪个区间就归哪个序号。

用法：python evidence/parsers/probe_e0033_imports.py
纪律：只读 testdata 基准语料。
"""
import os
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "testdata" / "WarcraftIIIFrozenThrone"
GAME = CORPUS / "Game.dll"

WANT = [421, 422, 423, 424, 425, 426, 501, 502, 503, 575]
REG_PREFIX = "Reg"


class Pe:
    def __init__(self, path):
        self.path = path
        self.data = Path(path).read_bytes()
        d = self.data
        self.e_lfanew = struct.unpack_from("<I", d, 0x3C)[0]
        assert d[self.e_lfanew:self.e_lfanew + 4] == b"PE\0\0", "不是 PE 文件"
        coff = self.e_lfanew + 4
        self.machine, self.nsec = struct.unpack_from("<HH", d, coff)
        opt_size = struct.unpack_from("<H", d, coff + 16)[0]
        self.opt = coff + 20
        self.magic = struct.unpack_from("<H", d, self.opt)[0]
        self.pe32plus = self.magic == 0x20B
        self.image_base = struct.unpack_from("<I", d, self.opt + 28)[0]
        self.dd = self.opt + (112 if self.pe32plus else 96)
        self.sections = []
        sh = self.opt + opt_size
        for i in range(self.nsec):
            o = sh + 40 * i
            name = d[o:o + 8].rstrip(b"\0").decode("latin1")
            vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", d, o + 8)
            self.sections.append((name, vaddr, max(vsize, rsize), raddr, rsize))

    def dir(self, idx):
        return struct.unpack_from("<II", self.data, self.dd + 8 * idx)

    def off(self, rva):
        """RVA → 文件偏移。

        `.data` 的 raw_size 可能远小于 virtual_size（Game.dll：0x5f000 vs
        0xa163c），尾部由加载器零填充、**文件里没有对应字节**。这种情况下
        若照段基址硬算，会读到下一段（`.reloc`）的内容并当成真数据
        （E-0035 踩过）。故此处与 Rust 侧 `Section::offset_of` 保持一致：
        无文件后备即抛错，不做零填充、不跨段取值。
        """
        for name, vaddr, span, raddr, rsize in self.sections:
            if vaddr <= rva < vaddr + span:
                delta = rva - vaddr
                if delta >= rsize:
                    raise ValueError(
                        "RVA 0x%x 落在 %s 的未初始化尾部（delta 0x%x ≥ raw 0x%x）"
                        % (rva, name, delta, rsize))
                return raddr + delta
        raise ValueError("RVA 0x%x 不在任何节内" % rva)

    def u32(self, rva):
        return struct.unpack_from("<I", self.data, self.off(rva))[0]

    def u16(self, rva):
        return struct.unpack_from("<H", self.data, self.off(rva))[0]

    def cstr(self, rva):
        o = self.off(rva)
        e = self.data.index(b"\0", o)
        return self.data[o:e].decode("latin1")

    def imports(self):
        """[(dll, [(kind, key, slot_va)...])]；kind='ord'|'name'。"""
        rva, _ = self.dir(1)
        out = []
        i = 0
        while True:
            desc = rva + 20 * i
            olt, _ts, _fc, name_rva, ft = struct.unpack_from("<IIIII", self.data, self.off(desc))
            if name_rva == 0:
                break
            thunk = olt or ft
            items = []
            j = 0
            while True:
                v = self.u32(thunk + 4 * j)
                if v == 0:
                    break
                slot_va = self.image_base + ft + 4 * j
                if v & 0x80000000:
                    items.append(("ord", v & 0xFFFF, slot_va))
                else:
                    items.append(("name", self.cstr(v + 2), slot_va))
                j += 1
            out.append((self.cstr(name_rva), items))
            i += 1
        return out

    def exports(self):
        rva, size = self.dir(0)
        if rva == 0:
            return None
        base = self.u32(rva + 16)
        nfunc = self.u32(rva + 20)
        nnames = self.u32(rva + 24)
        # 三个地址表字段都是绝对 RVA（不相对导出目录）
        aof = self.u32(rva + 28)
        aon = self.u32(rva + 32)
        aoo = self.u32(rva + 36)
        names = {}
        for i in range(nnames):
            names[base + self.u16(aoo + 2 * i)] = self.cstr(self.u32(aon + 4 * i))
        table = {}
        for i in range(nfunc):
            table[base + i] = (self.u32(aof + 4 * i), names.get(base + i))
        return {"base": base, "nfunc": nfunc, "nnames": nnames,
                "table": table, "rva": rva, "size": size}

    def text_span(self):
        for name, vaddr, span, raddr, rsize in self.sections:
            if name == ".text":
                return vaddr, raddr, rsize
        raise ValueError("无 .text")

    def scan_call_slots(self, slots):
        """在 .text 中扫 FF 15/FF 25 + abs32，返回 [(rva, slot_va, op)]。"""
        vaddr, raddr, rsize = self.text_span()
        blob = self.data[raddr:raddr + rsize]
        hits = []
        for op in (b"\xff\x15", b"\xff\x25"):
            pos = 0
            while True:
                p = blob.find(op, pos)
                if p < 0:
                    break
                pos = p + 1
                if p + 6 > len(blob):
                    break
                tgt = struct.unpack_from("<I", blob, p + 2)[0]
                if tgt in slots:
                    hits.append((vaddr + p, tgt, op.hex()))
        hits.sort()
        return hits


def owner_of(export_rvas, rva):
    """导出 RVA 排序后，rva 落在 [exp, next_exp) 区间即归该导出。"""
    best = None
    for o, r in export_rvas:
        if r <= rva:
            best = (o, r)
        else:
            break
    return best


def main():
    print("### [1] Game.dll 导入")
    game = Pe(GAME)
    print("machine=0x%04x image_base=0x%08x sections=%d"
          % (game.machine, game.image_base, game.nsec))
    imps = game.imports()
    print("导入描述符数:", len(imps))
    owner = {}
    named_by_key = {}
    for dll, items in imps:
        ords = [k for kind, k, _ in items if kind == "ord"]
        nms = [k for kind, k, _ in items if kind == "name"]
        print("  %-16s 序号 %3d  名称 %3d" % (dll, len(ords), len(nms)))
        for o in ords:
            owner.setdefault(o, []).append(dll)
        named_by_key[dll] = nms
    for dll in ("ADVAPI32.dll", "Storm.dll", "KERNEL32.dll"):
        if dll in named_by_key:
            print("  [%s 名称导入] %s" % (dll, named_by_key[dll]))

    print()
    print("### [2] 目标序号族归属 + Storm 导出")
    for o in WANT:
        print("  序号 %-4d → %s" % (o, owner.get(o, ["未按序号导入"])))
    storm = Pe(CORPUS / "Storm.dll")
    ex = storm.exports()
    print("  Storm.dll image_base=0x%08x Base=%d NumberOfFunctions=%d NumberOfNames=%d"
          % (storm.image_base, ex["base"], ex["nfunc"], ex["nnames"]))
    for o in WANT:
        frva, nm = ex["table"][o]
        print("    序号 %-4d rva=0x%06x va=0x%08x name=%s"
              % (o, frva, frva + storm.image_base, nm or "<仅序号>"))
    unnamed = sum(1 for v in ex["table"].values() if v[1] is None)
    print("  导出总计 %d，有名 %d，仅序号 %d，序号区间 %d..%d"
          % (len(ex["table"]), ex["nnames"], unnamed,
             min(ex["table"]), max(ex["table"])))

    print()
    print("### [3] Storm.dll 注册表包装定位")
    reg_slots = {}
    for dll, items in storm.imports():
        if dll.upper() != "ADVAPI32.DLL":
            continue
        for kind, k, slot in items:
            if kind == "name" and k.startswith(REG_PREFIX):
                reg_slots[slot] = k
    print("  ADVAPI32 Reg* 槽位 %d 个: %s" % (len(reg_slots), sorted(reg_slots.values())))
    hits = storm.scan_call_slots(set(reg_slots))
    print("  .text 中命中 FF15/FF25 引用 %d 处" % len(hits))
    export_rvas = sorted(((o, v[0]) for o, v in ex["table"].items()), key=lambda t: t[1])
    # 用导出区间归属；同时报最近的下一个导出作为区间上界
    greg = {}
    for rva, slot, op in hits:
        own = owner_of(export_rvas, rva)
        if own is None:
            continue
        greg.setdefault(own[0], []).append((rva, reg_slots[slot], op))
    print("  触碰注册表的导出序号 %d 个:" % len(greg))
    for o in sorted(greg):
        frva, nm = ex["table"][o]
        fns = sorted(set(x[1] for x in greg[o]))
        print("    序号 %-4d rva=0x%06x %-10s → %s"
              % (o, frva, (nm or "<仅序号>")[:10], fns))
    print()
    print("  目标序号族命中情况:")
    for o in WANT:
        fns = sorted(set(x[1] for x in greg.get(o, [])))
        print("    序号 %-4d → %s" % (o, fns or "本区间未直接引用 Reg*"))

    write_summaries(ex, greg, hits, export_rvas)


def write_summaries(ex, greg, hits, export_rvas):
    """落盘两份可审计摘要（确定性输出，不含时间戳）。"""
    import hashlib

    out_dir = ROOT / "evidence" / "summaries"
    out_dir.mkdir(parents=True, exist_ok=True)

    game = Pe(GAME)
    storm_path = CORPUS / "Storm.dll"
    storm_bytes = storm_path.read_bytes()
    storm = Pe(storm_path)
    gex = game.exports()

    lines = []
    lines.append("# Game.dll 导入/导出面（E-0033 附件，纯本地 PE 解析）")
    lines.append("# 目标 sha256 %s（%dB）" % (hashlib.sha256(game.data).hexdigest(), len(game.data)))
    lines.append("# image_base=0x%08x 段数=%d 导出目录=%s 导入目录=%s"
                 % (game.image_base, game.nsec, game.dir(0), game.dir(1)))
    lines.append("## 导入描述符（文件顺序）")
    total_ord = total_name = 0
    for dll, items in game.imports():
        ords = [k for kind, k, _ in items if kind == "ord"]
        nms = [k for kind, k, _ in items if kind == "name"]
        total_ord += len(ords)
        total_name += len(nms)
        lines.append("%-16s 序号 %3d  名称 %3d  %s"
                     % (dll, len(ords), len(nms),
                        ("序号(按 IAT 槽序)=" + ",".join(map(str, ords))) if ords else ""))
    lines.append("# 合计描述符 %d，序号导入 %d，名称导入 %d"
                 % (len(game.imports()), total_ord, total_name))
    lines.append("")
    lines.append("## Storm.dll 按序号导入集合（%d 个，升序）"
                 % len([k for d, it in game.imports() if d == "Storm.dll"
                        for kind, k, _ in it if kind == "ord"]))
    sords = sorted(k for d, it in game.imports() if d == "Storm.dll"
                   for kind, k, _ in it if kind == "ord")
    lines.append(",".join(map(str, sords)))
    lines.append("")
    lines.append("## 导出（Base=%d 函数表=%d 具名=%d）" % (gex["base"], gex["nfunc"], gex["nnames"]))
    for o, (rva, nm) in sorted(gex["table"].items()):
        lines.append(" 序号 %-3d rva=0x%06x va=0x%08x name=%s"
                     % (o, rva, rva + game.image_base, nm or "<仅序号>"))
    lines.append("")
    lines.append("## Game.dll 直连 advapi32（注册表另有直连路径）")
    for dll, items in game.imports():
        if dll.upper() == "ADVAPI32.DLL":
            lines.append(", ".join(k for kind, k, _ in items if kind == "name"))
    (out_dir / "e0033-gamedll-imports.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")

    lex = storm.exports()
    slines = []
    slines.append("# Storm.dll 导出序号全表 + 注册表包装归属（E-0033 附件，纯本地 PE 解析，无 REA）")
    slines.append("# 目标 sha256 %s（%dB）arch=i386；image_base=0x%08x"
                  % (hashlib.sha256(storm_bytes).hexdigest(), len(storm_bytes), storm.image_base))
    slines.append("# 导出目录 rva=0x%x size=0x%x；Base=%d NumberOfFunctions=%d NumberOfNames=%d"
                  % (lex["rva"], lex["size"], lex["base"], lex["nfunc"], lex["nnames"]))
    nz = [(o, v) for o, v in lex["table"].items() if v[0] != 0]
    slines.append("# 非空导出 %d / 函数表 %d；序号区间 %d..%d；具名 %d"
                  % (len(nz), lex["nfunc"], min(lex["table"]), max(lex["table"]), lex["nnames"]))
    slines.append("# 说明：序号导入（IAT thunk 高位 0x80000000）只需 ordinal 落在本表非空项内。")
    slines.append("")
    slines.append("## 全量：序号 → 入口 VA（仅非空项，升序）")
    for o, (rva, nm) in sorted(nz):
        slines.append("%-4d 0x%08x %s" % (o, rva + storm.image_base, nm or ""))
    slines.append("")
    slines.append("## 对 ADVAPI32 Reg* 的直接引用归属（FF15/FF25 字节扫描 → 导出区间）")
    slines.append("# 命中 %d 处；口径：字节模式，非反汇编，区间近似。" % len(hits))
    for o in sorted(greg):
        rva, nm = lex["table"][o]
        fns = sorted(set(x[1] for x in greg[o]))
        slines.append("序号 %-4d 0x%08x %s → %s"
                      % (o, rva + storm.image_base, nm or "<仅序号>", ", ".join(fns)))
    slines.append("")
    slines.append("## 目标序号族（E-0032 未决项）结构事实")
    slines.append("# 421-426：函数体内 call 目标落在导出 304 的区间（0x359c0..0x36170，Reg* 总入口）")
    slines.append("#   与导出 465 区间内 —— 结构上属「304 之上的高层包装」，具体走哪个内部函数未逐参证；")
    slines.append("#   421 的调用点形状见 E-0017（键,值名,0x80,…,&size）。区间归属同为字节启发式。")
    slines.append("# 501/502/503/575：函数体内无 IAT 槽引用、无字符串常量引用（纯计算/拷贝形）。")
    target = os.path.join(str(out_dir), "e0033-storm-ordinals.txt")
    (out_dir / "e0033-storm-ordinals.txt").write_text("\n".join(slines) + "\n", encoding="utf-8")
    print()
    print("已写: %s" % (out_dir / "e0033-gamedll-imports.txt"))
    print("已写: %s" % target)


if __name__ == "__main__":
    sys.exit(main())
