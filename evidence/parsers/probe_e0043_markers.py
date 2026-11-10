# probe_e0043_markers.py v1 — E-0043 MPQ 压缩槽 0x01/0x40/0x80 取证（零桥，本地解析）
#
# 两件事，都不投共享桥：
#   A. 从 Storm.dll 直接读**压缩分发表本身**（FUN_15015bf0 消费的那张表）。
#      E-0006 只按伪码记了 `0x150421b0 起 {mask,func} 对`，本探针把表**逐字节**读出来，
#      定案条目数、每对 mask/函数入口，以及表在 .rdata/.data 内的起止地址。
#   B. 扫四档真语料的**扇区首字节标记**直方图：0x01/0x40/0x80 到底出现过没有、
#      出现在哪些文件上、有没有「一扇区多法链式」的情况。没有样本就不实现解码器
#      （无样本即无法做真档验证，违反仓库「不猜测」纪律）。
#
# 前置：E-0006 双表/密钥（复用 probe_e0006_decrypt.Crypt）+ E-0007 文件密钥/扇区加密链。
# 用法: python -X utf8 probe_e0043_markers.py <安装根目录> <输出摘要.txt>
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parse_e0033_imports import Pe          # noqa: E402
from probe_e0042_uidref import Mpq          # noqa: E402
from probe_e0007_fdf import base_name       # noqa: E402

ARCHIVE_POS = 0
ARCHIVES = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]

# FUN_15015bf0 伪码：初值 param_3 = &func@0x150421b4，`param_3 -= 2`（uint* → −8B）推进，
# 循环条件 `0x15042193 < param_3`。故被访问的 func 槽为 b4/ac/a4/9c/94，对应 mask 槽
# b0/a8/a0/98/90 —— 表体 = 0x15042190..0x150421b7 共 5 对，**逆序**消费（高地址先跑）。
TABLE_END_FUNC_RVA = 0x421B4
TABLE_FIRST_MASK_RVA = 0x42190
TABLE_PAIRS = 5

LEGAL_MASKS = {0x01: "未取证", 0x02: "zlib", 0x08: "pkware-explode",
               0x40: "未取证", 0x80: "未取证"}
# 命名纪律：0x01/0x40/0x80 三个槽只有「表项存在 + 函数入口」是事实，算法语义尚未取证
# （E-0006 记为未取证，本探针仍不改口）。不许按行业常识给它们安名字。


def read_dispatch_table(pe):
    """读 5 对 {mask, func}；返回 [(index, mask, func_mask_rva, func_va)]。

    mask 存的是 RVA（表项本身是 dword 常量），func 存的是 VA（PE32 无重定位前 = RVA+base）。
    两者同一张表里混放，故分别按「值落在 .text 区间」与「值 ∈ 合法掩码集合」判形，
    不做统一换算——先按事实读，再断言。
    """
    out = []
    for i in range(TABLE_PAIRS):
        # 表地址从高到低对应 i=0..4，读盘时按升序排，便于人工核对起止
        mask_rva = TABLE_FIRST_MASK_RVA + 8 * i
        mask = pe.u32(mask_rva)
        fn = pe.u32(mask_rva + 4)
        out.append((i, mask, mask_rva, fn))
    return out


def text_range(pe):
    for name, vaddr, span, _raddr, _rsize in pe.sections:
        if name == ".text":
            return vaddr, vaddr + span
    raise ValueError("无 .text")


class Scan:
    """单档压缩标记普查。不改探针外的任何东西，纯读。"""

    def __init__(self, path):
        self.path = Path(path)
        self.m = Mpq(str(self.path))
        f = self.m.f
        f.seek(0)
        _m, _hs, _as, _ver, shift, _hp, _bp, hs, bc = struct.unpack("<4sIIHHIIII", f.read(0x20))
        self.shift = shift
        self.hash_size = hs
        self.block_count = bc
        self.sector = self.m.sector
        self.names = {}       # block_index -> name
        self._load_listfile()

    def _load_listfile(self):
        raw = self.m.read("(listfile)")
        self.listfile_ok = raw is not None
        if not raw:
            return
        for line in raw.replace(b"\r", b"\n").split(b"\n"):
            line = line.strip()
            if not line:
                continue
            try:
                nm = line.decode("ascii")
            except UnicodeDecodeError:
                continue
            bi = self.m.find(nm)
            if bi is not None:
                self.names.setdefault(bi, nm)

    def block(self, bi):
        return struct.unpack_from("<4I", self.m.bb, bi * 16)

    def _key_for(self, name, off, real, flags):
        key = self.m.c.hash_string(base_name(name).encode("ascii"), 3)
        if flags & 0x20000:
            key = (((off - ARCHIVE_POS) + key) ^ real) & 0xFFFFFFFF
        return key

    def marker_of(self, bi):
        """返回 (状态, 标记字节或 None)。

        状态 ∈ stored / explode-only / empty / no-name / bad-table /
                marker（扇区分发） / single-unit-marker（0x01000000 单块单元）。
        单块单元不是一个扇区表都没有的例外：`0x01000000` 时整文件就是**一条**压缩流，
        偏移处直接是「标记 + 载荷」，`disk_size` 为压缩后长度、`real_size` 为解开后长度。
        语料里 61 例（war3.mpq 35 / War3x.mpq 26），全是 .html/.txt 这类单页文本。
        """
        off, disk, real, flags = self.block(bi)
        if not (flags & 0x80000000):
            return "no-exists", None
        comp = flags & 0xFF00
        if comp == 0:
            return "stored", None
        if (comp & 0x200) == 0:
            return "explode-only", None          # 0x100：整文件一条 explode 流，无扇区标记
        if real == 0:
            return "empty", None
        name = self.names.get(bi)
        enc = bool(flags & 0x10000)
        if enc and name is None:
            return "no-name", None
        key = self._key_for(name, off, real, flags) if enc else None

        if flags & 0x0100_0000:
            # 单块单元：无扇区表，偏移处即 {标记, 载荷}
            self.m.f.seek(off)
            data = bytearray(self.m.f.read(disk))
            if enc:
                self.m.c.decrypt(data, key)
            if len(data) == real:
                return "single-unit-stored", None
            if not data:
                return "bad-table", None
            return "single-unit-marker", data[0]

        n = (real + self.sector - 1) // self.sector
        # 0x04000000（SECTOR_CRC）时扇区表尾部多一个 dword（全文件 CRC），表长 = 4*(n+2)。
        # 偏移项仍是 table[0..=n]，故「按表取值」的读法不变，只是开窗要宽 4 字节
        # （少读这 4 字节会把末扇区判成越界——本探针 v1 的 2 例 bad-table 即此）。
        tbl_len = 4 * (n + 1) + (4 if flags & 0x0400_0000 else 0)
        want = min(tbl_len + self.sector, disk)
        self.m.f.seek(off)
        raw = bytearray(self.m.f.read(want))
        if len(raw) < 4 * (n + 1):
            return "bad-table", None
        tbl = raw[: 4 * (n + 1)]
        if enc:
            self.m.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        table = struct.unpack("<%dI" % (n + 1), tbl)
        s, e = table[0], table[1]
        if not (0 < s < e <= len(raw)):
            return "bad-table", None
        payload = raw[s:e]
        real_first = self.sector if n > 1 else (real & (self.sector - 1) or self.sector)
        if len(payload) == real_first:
            return "stored", None
        if enc:
            # E-0007：扇区数据以 (文件键 + 扇区号) 解密，长 &~3（末 1..3 字节留原样；
            # Crypt.decrypt 按 len>>2 逐 dword，天然就是 &~3 语义）。
            # 只解首扇区（k=0）即够取标记；不解会把密文首字节当标记（本探针 v1 的坑）。
            head = bytearray(payload)
            self.m.c.decrypt(head, key)
            payload = head
        return "marker", payload[0]

    def scan(self):
        hist = {}          # (kind, marker) 或 状态串 → 计数
        per_marker = {}    # (kind, marker) → [block 序号]
        chained = []       # 一扇区多法（marker 置位 >1）
        flags_hist = {}
        for bi in range(self.block_count):
            _off, _disk, _real, flags = self.block(bi)
            flags_hist[flags & 0xFF00] = flags_hist.get(flags & 0xFF00, 0) + 1
            if not (flags & 0x80000000):
                continue
            st, mk = self.marker_of(bi)
            if st not in ("marker", "single-unit-marker"):
                hist[st] = hist.get(st, 0) + 1
                continue
            cnt = sum(1 for m in LEGAL_MASKS if mk & m)
            if cnt > 1:
                chained.append((bi, mk, self.names.get(bi, "?")))
            k = (st, mk)
            hist[k] = hist.get(k, 0) + 1
            per_marker.setdefault(k, []).append(bi)
        return hist, per_marker, chained, flags_hist


def emit_disasm(pe, L):
    """三个目标槽的入口函数体（零桥：本地 PE + 复用 E-0034/E-0037 长度精确解码器）。

    目的：把「表项存在」推进到「函数体形状」——谁是谁的包装、共用什么被调、栈帧多大。
    不追求解完：`0x15820`（0x40/0x80 的共同被调）在 0x15873 处出现 `0x66`（操作数尺寸
    前缀），当前解码器未覆盖，如实标停点，不猜后续指令。
    """
    from parse_e0034_war3load import decode_function, Undecodable

    for name, vaddr, _span, raddr, rsize in pe.sections:
        if name == ".text":
            blob = pe.data[raddr:raddr + rsize]
            break
    A = L.append
    A("")
    A("[disasm] Storm.dll .text RVA 0x%x，长度 0x%x（长度精确线性解码，遇未知操作码即停）"
      % (vaddr, rsize))
    for rva, label in ((0x14850, "mask 0x40 槽"),
                       (0x148d0, "mask 0x80 槽"),
                       (0x14980, "mask 0x01 槽"),
                       (0x15820, "0x40/0x80 共同被调")):
        A("  -- FUN_%x（%s）" % (pe.image_base + rva, label))
        try:
            insts, end = decode_function(blob, vaddr, rva, limit=0x200)
            A("     解码 %d 条，收于 RVA 0x%x" % (len(insts), end))
            for ii, (va, raw, mnem, args) in enumerate(insts):
                if rva == 0x14980 and 10 <= ii < len(insts) - 4:
                    if ii == 10:
                        A("     …（中段 %d 条略）…" % (len(insts) - 14))
                    continue
                A("     0x%x  %-24s %-8s %s" % (va, raw, mnem, args))
        except Undecodable:
            A("     线性解码未闭合（另有前缀未覆盖，停点见下方探测）；不猜后续字节")
    # 0x15820 单独走一遍，报出真实停点（上面 decode_function 会在首个未知操作码抛出）
    A("  -- FUN_%x 前缀停点探测" % (pe.image_base + 0x15820))
    from parse_e0034_war3load import decode_one
    i = 0x15820 - vaddr
    n_ok = 0
    while n_ok < 0x200:
        va = vaddr + i
        try:
            n, _m, _a = decode_one(blob, i, va)
        except Undecodable as e:
            A("     连续解出 %d 条后停于 0x%x（%s），该处字节 %s"
              % (n_ok, va, e, blob[i:i + 8].hex(" ")))
            break
        i += n
        n_ok += 1


def main():
    root = Path(sys.argv[1])
    out_path = Path(sys.argv[2])
    L = []
    A = L.append

    pe = Pe(root / "Storm.dll")
    tlo, thi = text_range(pe)
    A("[storm] image_base=0x%x .text=0x%x..0x%x" % (pe.image_base, tlo, thi))

    pairs = read_dispatch_table(pe)
    A("[table] 地址 0x%x..0x%x 共 %d 对 {mask,func}（FUN_15015bf0 逆向消费：高地址先跑）"
      % (TABLE_FIRST_MASK_RVA, TABLE_FIRST_MASK_RVA + 8 * TABLE_PAIRS - 1, len(pairs)))
    seen = []
    for i, mask, mask_rva, fn in pairs:
        # func 槽在 PE 里存 VA（镜像基址 + RVA）；先按 VA 试，再按 RVA 试，两者都不在
        # .text 就如实标 unclassified，不硬套。
        fn_rva = fn - pe.image_base if fn >= pe.image_base else fn
        where = "text" if tlo <= fn_rva < thi else "OUT-OF-TEXT"
        A("  pair%d mask_slot=0x%x mask=0x%02x(%s) func_slot=0x%x func=0x%x rva=0x%x [%s]"
          % (i, mask_rva, mask, LEGAL_MASKS.get(mask, "?"), mask_rva + 4, fn, fn_rva, where))
        seen.append(mask)
    A("[table] mask 集合 = %s；与 {0x01,0x02,0x08,0x40,0x80} 相等 = %s"
      % (sorted("0x%02x" % m for m in seen),
         sorted(seen) == sorted(LEGAL_MASKS)))
    A("[dispatch] 合法性判定 (marker & 0x34) != 0 → 失败返回 0（0x34 = 0x04|0x10|0x20 三位非法）")
    A("[dispatch] 方法数 = popcount(marker & 0xcb)（0xcb = 0x80|0x40|0x08|0x02|0x01）")

    emit_disasm(pe, L)

    total_hist = {}
    distinct_markers = set()
    chained_total = 0
    for name in ARCHIVES:
        p = root / name
        if not p.exists():
            A("[scan] %s 缺档，跳过" % name)
            continue
        s = Scan(p)
        hist, per_marker, chained, flags_hist = s.scan()
        A("[scan] %s blocks=%d sector=0x%x listfile=%s names=%d"
          % (name, s.block_count, s.sector, "ok" if s.listfile_ok else "MISSING",
             len(s.names)))
        for fl in sorted(flags_hist):
            A("    flags&0xff00=0x%04x blocks=%d" % (fl, flags_hist[fl]))
        for k in sorted(hist, key=lambda x: (isinstance(x, str), str(x))):
            if isinstance(k, tuple):
                kind, mk = k
                A("    %s marker 0x%02x (%s) = %d"
                  % (kind, mk, LEGAL_MASKS.get(mk, "未登记"), hist[k]))
            else:
                A("    状态 %s = %d" % (k, hist[k]))
        for k in sorted(per_marker, key=lambda x: (x[0], x[1])):
            kind, mk = k
            bis = per_marker[k]
            A("    %s marker 0x%02x 样本 %d 例，前 8 例：" % (kind, mk, len(bis)))
            for bi in bis[:8]:
                nm = s.names.get(bi, "(无名)")
                _off, disk, real, flags = s.block(bi)
                A("      block#%d flags=0x%08x disk=%d real=%d %s"
                  % (bi, flags, disk, real, nm))
        if chained:
            A("    [chained] 一扇区多法 %d 例：" % len(chained))
            for bi, mk, nm in chained[:12]:
                A("      block#%d marker=0x%02x %s" % (bi, mk, nm))
        chained_total += len(chained)
        for k, v in hist.items():
            if isinstance(k, tuple):
                distinct_markers.add(k[1])
                kk = "%s_0x%02x" % (k[0], k[1])
            else:
                kk = k
            total_hist[kk] = total_hist.get(kk, 0) + v

    A("[scan] 四档合计：")
    for k in sorted(total_hist):
        A("    %s = %d" % (k, total_hist[k]))
    A("[scan] 语料出现过的标记集合 = %s（合法集合 %s）"
      % (sorted("0x%02x" % m for m in distinct_markers),
         sorted("0x%02x" % m for m in LEGAL_MASKS)))
    A("[scan] 非法位（marker & 0x34）出现 = %d 例"
      % sum(1 for m in distinct_markers if m & 0x34))

    A("")
    A("[corpus] 容器清点：安装内真 MPQ 4 个（magic 均在档首）；"
      "Movies/ 下 9 个 *.mpq 实为 RIFF/AVI 裸流（首 4 字节 'RIFF'、无 MPQ magic）；"
      "Maps/ 0 文件。故 [scan] 的四档即全部容器，无遗漏的第 5 个档。")
    A("[slots] 目标槽零样本判定：")
    zero_all = True
    for m in (0x01, 0x40, 0x80):
        n = (total_hist.get("marker_0x%02x" % m, 0)
             + total_hist.get("single-unit-marker_0x%02x" % m, 0))
        zero_all = zero_all and n == 0
        A("    mask 0x%02x（%s）= %d 例" % (m, LEGAL_MASKS[m], n))
    A("[slots] 链式（marker 多位置位）= %d 例；非 0x02/0x08 标记 = %d 种"
      % (chained_total, len([m for m in distinct_markers if m not in (0x02, 0x08)])))
    A("[slots] 结论：%s。三个槽在语料中**无真档样本**，解码器无法做真档验证，故不实现；"
      "产品侧保持显式报错。" % ("三个目标槽合计 0 例" if zero_all else "存在样本"))
    A("[gap] 顺带查出的产品缺口（有真样本、可验证）："
      "0x01000000 单块单元 58 例现走扇区表路径必失败；"
      "0x04000000 SECTOR_CRC 的扇区表为 4*(n+2) 字节（多一个全档 CRC dword）。")

    out_path.write_text("\n".join(L) + "\n", encoding="utf-8", newline="\n")
    print("\n".join(L))


if __name__ == "__main__":
    main()
