#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0237 取证：0x01 Huffman / 0x40·0x80 ADPCM 体级转录 + 多法链执行序 + 全量语料验证。

动机（2026-11-16 P0 资源装载窗）：E-0182 只把 0x01/0x40/0x80 钉到「入口 RVA + 表内容」，
未转录算法体，产品侧三槽一律显式报错；E-0182 增补又查出 E-0130 的 2863 名
MULTI_METHOD_CHAIN（≈253MB，全 .wav）就是这三族**现成语料**。本探针回答三问：

  a) 0x01 = Storm 自适应 Huffman（Faller-Gallager-Knuth 变体）的体级转录是否可解真档；
  b) 0x40/0x80 = Storm 自有 ADPCM 的体级转录是否可解真档；
  c) 多法链（0x41/0x81）的执行序 = 表 0x15042190 **逆序**逐级应用（Huffman 先、ADPCM 后）。

转录口径：
  * Huffman 语义以 StormLib huff.cpp（同算法族）为对照，逐条对齐 Storm.dll 体：
    BuildTree 只按分布表插入**权重非零**字节叶，再无条件在最轻端追加 EOF(0x100)/NYT(0x101)；
    非 sparse（type≠0）重复符号**不**更新权重、NYT 新叶更新两次；sparse 每次更新。
    链表按权重**降序**（头=根），等权插入取「等于组的最后一个」——此即与错版原型
    （等权插最前，解 519B 即误撞 EOF）的唯一差量。
  * ADPCM 以 Storm.dll FUN_15015820 体为准：头 {0x00, 位移} + 每通道 16-bit 预测值；
    **步长索引初值 0x2c=44 不入流**；控制字节 0x80=索引−1+复制样本、0x81=索引+8（钳 0x58）
    +同通道续读、其余=bit0..5 权加 `step>>k`、bit6 符号。
  * 链序：分发表逐项在 0x15bf0 中**逆序**消费（0x08→0x02→0x01→0x80→0x40）。

输出确定性（无时间戳）：evidence/summaries/e0237-chain-decode.txt
"""

import hashlib
import struct
import sys
import zlib
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe_e0130_mpq_effective as e0130  # noqa: E402

REPO = Path(__file__).resolve().parents[2]
CORPUS = REPO / "testdata/WarcraftIIIFrozenThrone"
STORM = CORPUS / "Storm.dll"
CHAIN = [("War3Patch.mpq", 8), ("War3xLocal.mpq", 3), ("War3x.mpq", 1), ("war3.mpq", 0)]
SUMMARY_IN = REPO / "evidence/summaries/e0130-mpq-effective.txt"
SUMMARY_OUT = REPO / "evidence/summaries/e0237-chain-decode.txt"

EOF_SYM = 0x100
NYT_SYM = 0x101
# 分发表 @0x15042190 的**逆序**（0x15bf0 逆序消费）
REVERSE_TABLE = (0x08, 0x02, 0x01, 0x80, 0x40)
INITIAL_STEP_INDEX = 0x2C
MAX_STEP_INDEX = 0x58


def _load_storm_tables():
    from parse_e0033_imports import Pe  # 与 E-0182 探针同一零桥读机械

    pe = Pe(str(STORM))
    base = pe.image_base

    def raw(va, n):
        off = pe.off(va - base)
        return pe.data[off:off + n]

    dist = [raw(0x150421B8 + i * 0x102, 0x100) for i in range(9)]
    delta = struct.unpack("<32i", raw(0x15042AD0, 128))
    step = struct.unpack("<89i", raw(0x15042B50, 89 * 4))
    return dist, delta, step


DIST, DELTA, STEP = _load_storm_tables()


class Node:
    """Huffman 树节点（链表 + 树双链，1:1 对应 Storm 体）。"""

    __slots__ = ("val", "wt", "prev", "nxt", "par", "lo")

    def __init__(self):
        self.val = 0
        self.wt = 0
        self.prev = None
        self.nxt = None
        self.par = None
        self.lo = None


class Huffman:
    def __init__(self, dtype):
        self.head = Node()
        self.head.nxt = self.head
        self.head.prev = self.head
        self.by = {}
        self.sparse = dtype == 0
        self.build(dtype & 0x0F)

    @staticmethod
    def _unlink(it):
        if it.nxt is not None:
            it.prev.nxt = it.nxt
            it.nxt.prev = it.prev
            it.nxt = None
            it.prev = None

    @staticmethod
    def _link_after(a, b):
        b.nxt = a.nxt
        b.prev = a.nxt.prev
        a.nxt.prev = b
        a.nxt = b

    def _create(self, val, wt, tail):
        it = Node()
        self._link_after(self.head.prev if tail else self.head, it)
        it.val = val
        it.wt = wt
        return it

    def _find_ge(self, it, wt):
        while it is not self.head:
            if it.wt >= wt:
                return it
            it = it.prev
        return self.head

    def _fixup(self, it, maxw):
        """按权重归位：插到「权重 ≥ 自身」的**最后一个**之后（等权取末位）。"""
        if it.wt < maxw:
            hi = self._find_ge(self.head.prev, it.wt)
            self._unlink(it)
            self._link_after(hi, it)
            return maxw
        return it.wt

    def build(self, dtype):
        tab = DIST[dtype]
        maxw = 0
        for i in range(0x100):
            if tab[i]:
                it = self._create(i, tab[i], False)
                self.by[i] = it
                maxw = self._fixup(it, maxw)
        self.by[EOF_SYM] = self._create(EOF_SYM, 1, True)
        self.by[NYT_SYM] = self._create(NYT_SYM, 1, True)
        clo = self.head.prev
        while clo is not self.head:
            chi = clo.prev
            if chi is self.head:
                break
            p = self._create(0, chi.wt + clo.wt, False)
            clo.par = p
            chi.par = p
            p.lo = clo
            maxw = self._fixup(p, maxw)
            clo = chi.prev

    def inc_weights(self, it):
        while it is not None:
            it.wt += 1
            hi = self._find_ge(it.prev, it.wt)
            chi = hi.nxt
            if chi is not it:
                self._unlink(chi)
                self._link_after(it, chi)
                self._unlink(it)
                self._link_after(hi, it)
                clo = chi.par.lo
                par = it.par
                if par.lo is it:
                    par.lo = chi
                if clo is chi:
                    chi.par.lo = it
                p2 = it.par
                it.par = chi.par
                chi.par = p2
            it = it.par

    def insert_new_branch(self, v1, v2):
        last = self.head.prev
        chi = self._create(v1, last.wt, True)
        chi.par = last
        self.by[v1] = chi
        clo = self._create(v2, 0, True)
        clo.par = last
        last.lo = clo
        self.by[v2] = clo
        self.inc_weights(clo)

    def decode(self, payload, want):
        st = BitStream(payload)
        dtype = st.get8()
        if dtype is None:
            return None, "HUFF_EMPTY"
        self.__init__(dtype & 0x0F)
        out = bytearray()
        while True:
            it = self.head.nxt
            while it.lo is not None:
                bit = st.bit()
                if bit is None:
                    return None, "HUFF_TRUNCATED"
                it = it.lo.prev if bit else it.lo
            v = it.val
            if v == EOF_SYM:
                return bytes(out), None
            if v == NYT_SYM:
                b = st.get8()
                if b is None:
                    return None, "HUFF_TRUNCATED"
                self.insert_new_branch(self.head.prev.val, b)
                if not self.sparse:
                    self.inc_weights(self.by[b])
                out.append(b)
                if self.sparse:
                    self.inc_weights(self.by[b])
            else:
                if v > 0xFF:
                    return None, "HUFF_BAD_SYMBOL"
                out.append(v)
                if self.sparse:
                    self.inc_weights(self.by[v])
            if len(out) >= want:
                return bytes(out), None


class BitStream:
    __slots__ = ("buf", "acc", "bits", "pos")

    def __init__(self, data):
        self.buf = data
        self.acc = 0
        self.bits = 0
        self.pos = 0

    def get8(self):
        if self.bits < 8:
            if self.pos >= len(self.buf):
                return None
            self.acc |= self.buf[self.pos] << self.bits
            self.pos += 1
            self.bits += 8
        v = self.acc & 0xFF
        self.acc >>= 8
        self.bits -= 8
        return v

    def bit(self):
        if self.bits == 0:
            if self.pos >= len(self.buf):
                return None
            self.acc = self.buf[self.pos]
            self.pos += 1
            self.bits = 8
        b = self.acc & 1
        self.acc >>= 1
        self.bits -= 1
        return b


def adpcm_decode(data, want, channels, stats=None):
    """FUN_15015820 转录（0x40→1 通道 / 0x80→2 通道），返回 (bytes, err)。

    控制字节按 Storm.dll 体二分（`test bl,bl / jns`）：bit7=0 → 采样支；
    bit7=1 → 特码支（码 = v&0x7f：0=索引−1+复制样本、1=索引+8、2=索引−8、3..=空转）。
    StormLib 只认 0x80/0x81 字面值、其余当采样，两条口径在真档等效（见档事实②勘正）。
    """
    if len(data) < 2:
        return None, "ADPCM_TRUNCATED_HEADER"
    bitshift = data[1]
    if bitshift > 4:
        return None, "ADPCM_BAD_SHIFT"
    pos = 2
    pred = [0] * channels
    idx = [INITIAL_STEP_INDEX] * channels
    out = bytearray()
    for ch in range(channels):
        if pos + 2 > len(data):
            return None, "ADPCM_TRUNCATED_HEADER"
        pred[ch] = struct.unpack_from("<h", data, pos)[0]
        pos += 2
        out += struct.pack("<h", pred[ch])
    cur = channels - 1
    while pos < len(data):
        v = data[pos]
        pos += 1
        cur = (cur + 1) % channels
        if v & 0x80 == 0:
            if stats is not None:
                stats["sample"] += 1
            step = STEP[idx[cur]]
            diff = step >> bitshift
            for k in range(6):
                if v & (1 << k):
                    diff += step >> k
            if v & 0x40:
                pred[cur] = max(pred[cur] - diff, -0x8000)
            else:
                pred[cur] = min(pred[cur] + diff, 0x7FFF)
            out += struct.pack("<h", pred[cur])
            idx[cur] = max(0, min(MAX_STEP_INDEX, idx[cur] + DELTA[v & 0x1F]))
        else:
            code = v & 0x7F
            if stats is not None:
                stats["code_%d" % code if code < 3 else "code_ge3"] += 1
            if code == 0:
                if idx[cur]:
                    idx[cur] -= 1
                out += struct.pack("<h", pred[cur])
            elif code == 1:
                idx[cur] = min(idx[cur] + 8, MAX_STEP_INDEX)
                cur = (cur + 1) % channels
            elif code == 2:
                idx[cur] = max(idx[cur] - 8, 0)
                cur = (cur + 1) % channels
            # code 3..0x7f：空转（0x1591f）
        if len(out) >= want:
            break
    return bytes(out), None


def decode_sector(marker, payload, want, stats=None):
    """按分发表逆序逐级应用。返回 (bytes|None, err, 中间长度列表, huffman 产出首两字节)。"""
    cur = payload
    stages = []
    huff_head = None
    if marker & 0x34:
        return None, "ILLEGAL_BITS", stages, huff_head
    for bit in REVERSE_TABLE:
        if not marker & bit:
            continue
        if bit == 0x08:
            return None, "EXPLODE_DELEGATED", stages, huff_head
        if bit == 0x02:
            cur = zlib.decompress(cur)
            stages.append(("zlib", len(cur)))
        elif bit == 0x01:
            out, err = Huffman(0).decode(cur, want)
            if err:
                return None, err, stages, huff_head
            if len(out) >= 2:
                huff_head = (out[0], out[1])
            cur = out
            stages.append(("huff", len(cur)))
        elif bit in (0x40, 0x80):
            out, err = adpcm_decode(cur, want, 1 if bit == 0x40 else 2, stats)
            if err:
                return None, err, stages, huff_head
            cur = out
            stages.append(("adpcm%d" % (1 if bit == 0x40 else 2), len(cur)))
    return cur, None, stages, huff_head


class Arch(e0130.Arch):
    """复用 E-0130 读机械，补逐扇区 (payload, want) 入口（与产品 read_file 同序）。"""

    def sector_blobs(self, name):
        hit = self.find_neutral(name)
        if hit is None:
            return None, "MISSING"
        _, _, bi = hit
        off, disk, real, fl = self.blocks[bi]
        if not fl & e0130.FLAG_EXISTS or fl & e0130.FLAG_COMPRESS == 0 or real == 0:
            return None, "NOT_COMPRESSED"
        key = self.crypt.hash_string(e0130.base_name(name), 3)
        if fl & e0130.FLAG_FIX_KEY:
            key = ((off + key) & 0xFFFFFFFF) ^ real
        if fl & e0130.FLAG_SINGLE_UNIT:
            self.f.seek(off)
            d = bytearray(self.f.read(disk))
            return [(bytes(d), real)], None
        n = (real + self.sector - 1) // self.sector
        self.f.seek(off)
        raw = bytearray(self.f.read(disk))
        tbl = raw[: 4 * (n + 1)]
        if fl & e0130.FLAG_ENCRYPTED:
            self.crypt.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
        table = e0130.struct.unpack("<%dI" % (n + 1), tbl)
        blobs = []
        for k in range(n):
            s, e = table[k], table[k + 1]
            if e <= s or e > len(raw):
                return None, "SECTOR_TABLE_BOUNDS"
            d = bytearray(raw[s:e])
            if fl & e0130.FLAG_ENCRYPTED:
                self.crypt.decrypt(d, (key + k) & 0xFFFFFFFF)
            want = self.sector
            if k == n - 1:
                tail = real & (self.sector - 1)
                if tail:
                    want = tail
            blobs.append((bytes(d), want))
        return blobs, None


def chain_rows():
    rows = []
    with open(SUMMARY_IN, encoding="utf-8") as f:
        for line in f:
            p = line.rstrip("\n").split("|")
            if len(p) >= 6 and "ERR:MULTI_METHOD_CHAIN" in p[5]:
                rows.append((p[0], p[1], int(p[4])))
    return rows


def main():
    archs = {n: Arch(n, 0, str(CORPUS / n)) for n, _ in CHAIN}
    rows = chain_rows()
    if len(sys.argv) > 1:  # 冒烟用：只跑前 N 名（正式跑不带参数）
        rows = rows[: int(sys.argv[1])]
    by_chain = defaultdict(lambda: {"names": 0, "ok": 0, "bytes": 0})
    fails = []
    marker_hist = Counter()
    stages_hist = Counter()
    # 断言计数
    a_total_len = a_huff_hdr = a_stored_resid = a_no_bit04 = 0
    a_checked = a_sectors = adpcm_sectors = a_sector_len_ok = 0
    resid_stored = resid_all = 0
    adpcm_only = []
    digests = []
    declared = 0
    stat = Counter()
    # 全量内容聚合（名单行序 = 档分组序，产品侧同序累加即可逐位对拍）：CRC32 链式。
    agg = 0
    for idx, (name, an, sz) in enumerate(rows):
        if idx % 200 == 0:
            print("…%d/%d" % (idx, len(rows)), file=sys.stderr, flush=True)
        declared += sz
        blobs, err = archs[an].sector_blobs(name.encode("latin1"))
        if err:
            fails.append((name, an, err, ""))
            continue
        combo = []
        out = bytearray()
        bad = None
        for k, (pay, want) in enumerate(blobs):
            a_sectors += 1
            if len(pay) == want:  # stored：标记字节不参与判定
                out += pay
                combo.append("stored")
                a_sector_len_ok += 1
                if pay and pay[0] & 0x34:
                    resid_all += 1
                    resid_stored += 1
                continue
            marker = pay[0]
            combo.append("%#04x" % marker)
            if marker & 0x34:
                resid_all += 1
            if marker & 0x04:
                a_no_bit04 += 1
            if marker == 0x40:  # 纯 ADPCM 扇区（无 0x01）：逐条登记形态
                adpcm_only.append((name, an, k, len(pay), want, pay[1:7].hex()))
            more, e2, stages, huff_head = decode_sector(marker, pay[1:], want, stat)
            if e2:
                bad = "%s@%s" % (e2, "%#04x" % marker)
                break
            if len(more) != want:
                bad = "SHORT %d/%d@%s" % (len(more), want, "%#04x" % marker)
                break
            out += more
            marker_hist[marker] += 1
            stages_hist[tuple(s[0] for s in stages)] += 1
            if marker & 0xC0:
                adpcm_sectors += 1
                a_checked += 1
                # 0x40/0x80 扇区的 Huffman 产出应是 ADPCM 流：首两字节 {0x00, 位移 0..4}
                if huff_head is not None and huff_head[0] == 0x00 and huff_head[1] <= 4:
                    a_huff_hdr += 1
            a_sector_len_ok += 1
        key = "+".join(sorted(set(combo)))
        by_chain[key]["names"] += 1
        if bad:
            fails.append((name, an, bad, key))
            continue
        if len(out) != sz:
            fails.append((name, an, "TOTAL %d/%d" % (len(out), sz), key))
            continue
        by_chain[key]["ok"] += 1
        by_chain[key]["bytes"] += sz
        a_total_len += 1
        agg = zlib.crc32(out, agg)
        digests.append((name, hashlib.sha256(out).hexdigest()[:16], sz))

    lines = []
    lines.append("# E-0237 附件：0x01/0x40/0x80 体级转录 + 多法链执行序 + 全量语料验证")
    lines.append("# probe_e0237_chain_decode.py；名单源 e0130-mpq-effective.txt（MULTI_METHOD_CHAIN）")
    lines.append("# Huffman 分布表/ADPCM 双表按 Storm.dll 0x150421b8/0x15042ad0/0x15042b50 直读"
                 "（sha256 f8f519cf…，与 E-0182 探针同档同法）")
    lines.append("# 名单行 %d；扇区总数 %d" % (len(rows), a_sectors))
    lines.append("")
    lines.append("## 逐链型结果（扇区标记并集 → 名数/通过/字节）")
    for key in sorted(by_chain, key=lambda k: (-by_chain[k]["names"], k)):
        v = by_chain[key]
        lines.append("  %-22s names=%-5d ok=%-5d bytes=%d" % (key, v["names"], v["ok"], v["bytes"]))
    lines.append("")
    lines.append("## 覆盖面")
    lines.append("  名单登记字节: %d" % declared)
    lines.append("  已解出字节: %d（%d/%d 名）" % (
        sum(v["bytes"] for v in by_chain.values()), a_total_len, len(rows)))
    lines.append("")
    lines.append("## 出现过的压缩扇区标记（不含 stored 扇区）")
    for m, c in sorted(marker_hist.items()):
        lines.append("  %#04x -> %d" % (m, c))
    lines.append("")
    lines.append("## 方法链形态（逆序应用序列）")
    for s, c in sorted(stages_hist.items(), key=lambda kv: (-kv[1], kv[0])):
        lines.append("  %-24s -> %d" % ("→".join(s), c))
    lines.append("")
    lines.append("## ADPCM 控制字节普查（全量扇区，按 Storm.dll 体二分）")
    for k in ("sample", "code_0", "code_1", "code_2", "code_ge3"):
        lines.append("  %-10s -> %d" % (k, stat[k]))
    lines.append("")
    lines.append("## 断言")
    lines.append("  A1 每名总长 == real_size: %d/%d" % (a_total_len, len(rows)))
    lines.append("  A2 每扇区解出长度 == expect: %d/%d" % (a_sector_len_ok, a_sectors))
    lines.append("  A3 huff→adpcm 扇区的 Huffman 产出首两字节 (00,<=4): %d/%d" % (a_huff_hdr, adpcm_sectors))
    lines.append("  A4 残留位扇区全部 stored（标记不参与判定）: %d/%d" % (resid_stored, resid_all))
    lines.append("  A5 标记出现 0x04 位（0xCB 外）: %d" % a_no_bit04)
    lines.append("  A6 特码只用 0x80/0x81（码 2 与码 ≥3 全语料计数 == 0）: %d / %d"
                 % (stat["code_2"], stat["code_ge3"]))
    lines.append("  A7 全量内容聚合 CRC32（通过项按名单行序链式累加）: %#010x" % agg)
    lines.append("")
    lines.append("## 纯 ADPCM（0x40 无 0x01）扇区：%d 例" % len(adpcm_only))
    lines.append("  # 文件名 | 档 | 扇区 | 盘上长 | expect | 载荷首 6 字节")
    for name, an, k, ln, want, head in adpcm_only:
        lines.append("  %-56s %-12s %3d %5d %5d %s" % (name, an, k, ln, want, head))
    lines.append("")
    lines.append("## 失败明细（%d）" % len(fails))
    for name, an, why, key in fails[:40]:
        lines.append("  %-58s %-14s %-28s %s" % (name, an, why, key))
    if len(fails) > 40:
        lines.append("  …余 %d 名略" % (len(fails) - 40))
    lines.append("")
    lines.append("## 抽样 PCM sha256[:16]（前 8 名，解码等价性锚）")
    for name, dig, sz in digests[:8]:
        lines.append("  %-58s %s %d" % (name, dig, sz))
    text = "\n".join(lines) + "\n"
    SUMMARY_OUT.write_text(text, encoding="utf-8", newline="\n")
    print(text)
    print("写入", SUMMARY_OUT, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
