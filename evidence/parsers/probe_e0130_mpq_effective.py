# probe_e0130_mpq_effective.py v2 — E-0130 生效文件集**交叉核验**探针（独立第二实现，零桥）
#
# 分工定版（v2 起生效）：
#   清单主产出 = crates/war3/tests/mpq_effective_e0130.rs stdout（产品面 read_file 抽取，
#   与真实消费路径同一代码）→ evidence/summaries/e0130-mpq-effective.txt。
#   本探针 = 独立第二实现交叉核验：probe_e0006 Crypt + E-0006/E-0007/E-0043 语义镜像，
#   逐名重算「胜出档 + 内容 SHA-256」与主清单逐行对合（沿 E-0042 双实现互证到清单级的先例）。
#   0x08 explode：产品面（mpq::explode，E-0025 Rust 转录）解码；本探针不整档展开
#   （纯 Python 位级解码约 90MB 不可承受），按 E-0025 Python 转录（probe_e22c_explode.Explode）
#   抽样深验 3 例（bnserver-WAR3.ini 锚 + 2 个最小档）。
#   多法链式（0x41=0x40|0x01 / 0x81=0x80|0x01，WAV 族）：产品面显式报错（E-0043 三个
#   未转录槽），本探针同分类；E-0043「多法 0 例」系**首扇区普查**口径，全量抽取见
#   主清单错误分布（新语料事实，登记于 docs/evidence/e0130.md）。
#
# 用法: python -I probe_e0130_mpq_effective.py [语料目录] [主清单] [输出报告]
# 输出确定性（无时间戳、全表排序）；连续两次运行同 sha256。

import hashlib
import os
import struct
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0006_decrypt import Crypt  # E-0006 转录：crypt 表/HashString/Decrypt

MASK = 0xFFFFFFFF
FREE = 0xFFFFFFFF
DELETED = 0xFFFFFFFE

CHAIN = [
    ("War3Patch.mpq", 8),
    ("War3xLocal.mpq", 3),
    ("War3x.mpq", 1),
    ("war3.mpq", 0),
]
TEEN = [("tx.mpq", 0x13), ("t.mpq", 0x12)]

FLAG_IMPLODE = 0x100
FLAG_COMPRESS = 0x200
FLAG_ENCRYPTED = 0x1_0000
FLAG_FIX_KEY = 0x2_0000
FLAG_SINGLE_UNIT = 0x100_0000
FLAG_EXISTS = 0x8000_0000

E6_RAW = "out-20261110033000-e6-explode2-h7nt.json"   # E-0025 表区（b90/bd0/c10/c20/c40/c50/c60）
E22_RAW = "out-20261110045010-e22a-explode3-eive.json"  # E-0025 表区（d60）


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def base_name(name):
    p = name
    i = p.rfind(b":")
    if i >= 0:
        p = p[i + 1:]
    i = p.rfind(b"\\")
    if i >= 0:
        p = p[i + 1:]
    return p


def display(name_bytes):
    try:
        return name_bytes.decode("utf-8")
    except UnicodeDecodeError:
        return name_bytes.decode("latin-1")


class Arch:
    """单档视图：双表 + 严格/宽限探查（E-0093 语义）+ 产品 read_file 镜像抽取。"""

    def __init__(self, label, key, path):
        self.label = label
        self.key = key
        self.path = path
        self.sha256 = sha256_file(path)
        self.f = open(path, "rb")
        head = self.f.read(0x20)
        (self.magic, _, self.asize, self.ver, self.shift,
         self.hpos, self.bpos, self.hash_size, self.block_count) = struct.unpack("<4sIIHHIIII", head)
        assert self.magic == b"MPQ\x1a", label
        self.crypt = Crypt()
        self.f.seek(self.hpos)
        hb = bytearray(self.f.read(self.hash_size * 16))
        self.crypt.decrypt(hb, self.crypt.hash_string(b"(hash table)", 3))
        self.hash = [struct.unpack_from("<4I", hb, i * 16) for i in range(self.hash_size)]
        self.f.seek(self.bpos)
        bb = bytearray(self.f.read(self.block_count * 16))
        self.crypt.decrypt(bb, self.crypt.hash_string(b"(block table)", 3))
        self.blocks = [struct.unpack_from("<4I", bb, i * 16) for i in range(self.block_count)]
        self.sector = 0x200 << (self.shift & 0x1F)

    def probe(self, name, qword):
        """E-0093 FUN_15020940 逐支镜像：严格立即 Exact，宽限后写覆盖。"""
        n1 = self.crypt.hash_string(name, 1)
        n2 = self.crypt.hash_string(name, 2)
        ql, qp = qword & 0xFFFF, (qword >> 16) & 0xFF
        mask = self.hash_size - 1
        idx = self.crypt.hash_string(name, 0) & mask
        start = idx
        cand = None
        while True:
            e1, e2, lp, bi = self.hash[idx]
            if bi == FREE:
                return cand
            if bi != DELETED and e1 == n1 and e2 == n2:
                if lp == qword:
                    return ("exact", idx, lp, bi)
                el, ep = lp & 0xFFFF, (lp >> 16) & 0xFF
                if (el == 0 or el == ql) and (ep == 0 or ep == qp):
                    cand = ("grace", idx, lp, bi)
            idx = (idx + 1) & mask
            if idx == start:
                return cand

    def find_neutral(self, name):
        """locale 中性口径（E-0042 presence() 同法）。"""
        n1 = self.crypt.hash_string(name, 1)
        n2 = self.crypt.hash_string(name, 2)
        mask = self.hash_size - 1
        idx = self.crypt.hash_string(name, 0) & mask
        start = idx
        while True:
            e1, e2, lp, bi = self.hash[idx]
            if bi == FREE:
                return None
            if e1 == n1 and e2 == n2 and bi != DELETED:
                return (idx, lp, bi)
            idx = (idx + 1) & mask
            if idx == start:
                return None

    def read_file(self, name):
        """产品 Archive::read_file 镜像（E-0006/0007/0043）。

        返回 (bytes, None) 或 (None, class)；class:
          MISSING/NO_EXISTS_BIT/SECTOR_TABLE_BOUNDS/LEN_MISMATCH/ZLIB_ERROR/
          MULTI_METHOD_CHAIN({marker})/SINGLE_UNSUPPORTED({marker})/IMPLODE_0x100
        explode（0x08 单法）按 v2 分工不展开，返回 (None, "EXPLODE_DELEGATED")。
        """
        hit = self.find_neutral(name)
        if hit is None:
            return None, "MISSING"
        _, _, bi = hit
        off, disk, real, fl = self.blocks[bi]
        if not fl & FLAG_EXISTS:
            return None, "NO_EXISTS_BIT"
        if fl & FLAG_IMPLODE and not fl & FLAG_COMPRESS:
            return None, "IMPLODE_0x100"
        if fl & FLAG_COMPRESS == 0:
            self.f.seek(off)
            return self.f.read(real), None
        key = self.crypt.hash_string(base_name(name), 3)
        if fl & FLAG_FIX_KEY:
            key = ((off + key) & MASK) ^ real
        if fl & FLAG_SINGLE_UNIT:
            self.f.seek(off)
            data = bytearray(self.f.read(disk))
            if fl & FLAG_ENCRYPTED:
                self.crypt.decrypt(data, key)
            if len(data) == real:
                return bytes(data), None
            return self.dispatch(data, real)
        if real == 0:
            return b"", None
        if not fl & FLAG_COMPRESS:
            return None, "IMPLODE_0x100"
        n = (real + self.sector - 1) // self.sector
        self.f.seek(off)
        raw = bytearray(self.f.read(disk))
        tbl_region = raw[:4 * (n + 1)]
        if fl & FLAG_ENCRYPTED:
            self.crypt.decrypt(tbl_region, (key - 1) & MASK)
        table = struct.unpack("<%dI" % (n + 1), tbl_region)
        out = bytearray()
        for k in range(n):
            start, end = table[k], table[k + 1]
            if end <= start or end > len(raw):
                return None, "SECTOR_TABLE_BOUNDS"
            data = bytearray(raw[start:end])
            if fl & FLAG_ENCRYPTED:
                self.crypt.decrypt(data, (key + k) & MASK)
            want = self.sector
            if k == n - 1:
                tail = real & (self.sector - 1)
                if tail:
                    want = tail
            if len(data) == want:
                out += data
                continue
            more, err = self.dispatch(data, want)
            if err:
                return None, err
            out += more
        if len(out) != real:
            return None, "LEN_MISMATCH"
        return bytes(out), None

    def dispatch(self, data, want):
        """标记字节分发：0x02 zlib；0x08 explode 委托产品面（v2 分工）；
        多法链式/单法 0x01/0x40/0x80 显式分类（E-0043 分发表，不猜）。"""
        if not data:
            return None, "EMPTY_SECTOR"
        m = data[0]
        if m == 0x02:
            try:
                o = zlib.decompress(bytes(data[1:]))
            except zlib.error as e:
                return None, "ZLIB_ERROR"
            if len(o) != want:
                return None, "LEN_MISMATCH"
            return o, None
        if m == 0x08:
            return None, "EXPLODE_DELEGATED"
        legal = m & 0x34 == 0 and m != 0
        if legal and bin(m).count("1") > 1:
            return None, "MULTI_METHOD_CHAIN(%#x)" % m
        if legal and m in (0x01, 0x40, 0x80):
            return None, "SINGLE_UNSUPPORTED(%#x)" % m
        return None, "ILLEGAL_MARKER(%#x)" % m

    def close(self):
        self.f.close()


def explode_deep_verify(corpusev, archs, explode_rows, master_rows):
    """E-0025 Python 转录抽样深验：整文件逐扇区/单元 explode 展开（bnserver 锚 + 最小 2 档），
    内容 SHA-256 与主清单对合。"""
    import probe_e22c_explode as ex

    raw_dir = os.path.join(corpusev, "evidence", "raw")
    e6 = os.path.join(raw_dir, E6_RAW)
    e22 = os.path.join(raw_dir, E22_RAW)
    b90 = ex.hex_of(e6, 4)[:0x40]
    bd0 = ex.hex_of(e6, 5)[:0x40]
    c10 = ex.hex_of(e6, 6)[:0x10]
    c20 = ex.hex_of(e6, 7)[:0x20]
    c40z = ex.hex_of(e6, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(e6, 9)[:0x100]
    d60 = ex.hex_of(e22, 1)[:0x200]
    tables = (b90, bd0, c10, c20, c40, c50, c60, d60)

    def explode_read(arc, sp):
        """read_file 镜像但 0x08 槽走 E-0025 Python Explode（抽样专用）。
        勘误吸收（E-0040 原版证据/产品 617cafc）：初始位缓冲=byte2（payload[2]），
        E-0022/E-0025 时代 buf=0 为修复前行为——bnserver 首字面 '[' 曾被解成 NUL
        （注册 sha e42d9824… 即修复前值；真档修复后值=912c3451…，详见 e0130.md 未决①）。"""

        def new_explode(payload):
            d = ex.Explode(tables, bytes(payload))
            d.buf = payload[2]
            d.avail = 0
            return d

        hit = arc.find_neutral(sp)
        if hit is None:
            return None, "MISSING"
        _, _, bi = hit
        off, disk, real, fl = arc.blocks[bi]
        key = arc.crypt.hash_string(base_name(sp), 3)
        if fl & FLAG_FIX_KEY:
            key = ((off + key) & MASK) ^ real
        out = bytearray()
        if fl & FLAG_SINGLE_UNIT:
            arc.f.seek(off)
            data = bytearray(arc.f.read(disk))
            if fl & FLAG_ENCRYPTED:
                arc.crypt.decrypt(data, key)
            if len(data) == real:
                return bytes(data), None
            if data[0] != 0x08:
                return None, "NOT_EXPLODE"
            plain = new_explode(data[1:]).decode()
            if len(plain) != real:
                return None, "LEN_MISMATCH"
            return plain, None
        n = (real + arc.sector - 1) // arc.sector
        arc.f.seek(off)
        raw = bytearray(arc.f.read(disk))
        tbl = raw[:4 * (n + 1)]
        if fl & FLAG_ENCRYPTED:
            arc.crypt.decrypt(tbl, (key - 1) & MASK)
        table = struct.unpack("<%dI" % (n + 1), tbl)
        for k in range(n):
            sec = bytearray(raw[table[k]:table[k + 1]])
            if fl & FLAG_ENCRYPTED:
                arc.crypt.decrypt(sec, (key + k) & MASK)
            want = arc.sector
            if k == n - 1:
                tail = real & (arc.sector - 1)
                if tail:
                    want = tail
            if len(sec) == want:
                out += sec
                continue
            if sec[0] != 0x08:
                return None, "NOT_EXPLODE"
            plain = new_explode(sec[1:]).decode()
            if len(plain) != want:
                return None, "LEN_MISMATCH"
            out += plain
        if len(out) != real:
            return None, "LEN_MISMATCH"
        return bytes(out), None

    lines = []
    ok = 0
    total = len(explode_rows)
    picks = sorted(explode_rows, key=lambda r: (r[4], r[0]))[:2]
    anchor = [r for r in explode_rows if b"bnserver-war3.ini" in r[0].lower()]
    sample = anchor + picks
    seen = set()
    for low, sp, winner, _size, real in sample:
        if low in seen:
            continue
        seen.add(low)
        arc = next(a for a in archs if a.label == winner)
        try:
            plain, err = explode_read(arc, sp)
            if err is None:
                msha = master_rows[low][5]
                agree = msha == sha256_bytes(plain)
                msg = "  深验 %s[%s]: explode 全档展开 %dB（实长 %d）sha256=%s 与主清单%s" % (
                    display(sp), winner, len(plain), real, sha256_bytes(plain),
                    "一致" if agree else "不一致(%s)" % msha)
                lines.append(msg)
                print(msg)
                if not agree:
                    continue
            else:
                msg = "  深验 %s[%s]: 失败 %s" % (display(sp), winner, err)
                lines.append(msg)
                print(msg)
                continue
        except Exception as e:
            msg = "  深验 %s[%s]: 异常 %r" % (display(sp), winner, e)
            lines.append(msg)
            print(msg)
            continue
        ok += 1
    lines.insert(0, "  抽样 %d/%d 个 explode 名（bnserver 锚 + 最小 2），整档展开与主清单对合：%d 通过" % (
        len(seen), total, ok))
    return lines, ok == len(seen)


def main():
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    corpus = sys.argv[1] if len(sys.argv) > 1 else os.path.join(repo, "testdata", "WarcraftIIIFrozenThrone")
    master = sys.argv[2] if len(sys.argv) > 2 else os.path.join(repo, "evidence", "summaries", "e0130-mpq-effective.txt")
    dst = sys.argv[3] if len(sys.argv) > 3 else os.path.join(repo, "evidence", "summaries", "e0130-mpq-crosscheck.txt")

    out = []
    A = out.append
    A("E-0130 生效文件集交叉核验报告（probe_e0130_mpq_effective.py v2，独立第二实现）")
    A("主清单: %s sha256=%s" % (os.path.basename(master), sha256_file(master)))
    A("")

    # ---- 解析主清单逐文件清单段 ----
    master_lines = open(master, "rb").read().decode("utf-8").splitlines()
    start = None
    for i, ln in enumerate(master_lines):
        if ln.startswith("  ---- 逐文件清单"):
            start = i + 1
            break
    assert start, "主清单缺逐文件清单段"
    master_rows = {}
    master_order_count = 0
    for ln in master_lines[start:]:
        if not ln or ln.startswith("["):
            break
        parts = ln.split("|")
        assert len(parts) == 6, ln
        name, winner, kind, lp, size, sha = parts
        master_rows[name.encode("utf-8", "surrogateescape").lower()] = (
            name, winner, kind, int(lp, 16), int(size), sha)
        master_order_count += 1

    # ---- 独立重算（teen 核查 / 双表 / listfile / union / 胜出与内容）----
    for n, _ in TEEN:
        assert not os.path.exists(os.path.join(corpus, n)), "teen 档出现 %s" % n
    archs = []
    for label, key in CHAIN:
        archs.append(Arch(label, key, os.path.join(corpus, label)))
    union = {}
    for arc in archs:
        data, err = arc.read_file(b"(listfile)")
        assert err is None, "(listfile) %s %s" % (arc.label, err)
        for raw_name in data.split(b"\r\n"):
            if raw_name and raw_name.lower() not in union:
                union[raw_name.lower()] = raw_name
    # 外部名单锚定的档内元数据文件（与 Rust 主产出同一增补，四档按名均在档）
    for extra in (b"(listfile)", b"(attributes)"):
        union.setdefault(extra.lower(), extra)
    A("[独立重算] union=%d（主清单逐文件段 %d 行）" % (len(union), master_order_count))
    assert len(union) == master_order_count, "union 数不一致"

    mismatch = []
    cls_hist = {}
    explode_rows = []
    ok_cnt = 0
    for low in sorted(union):
        sp = union[low]
        mine = None
        for arc in archs:
            hit = arc.probe(sp, 0)
            if hit is None:
                continue
            kind, idx, lp, bi = hit
            real = arc.blocks[bi][2]
            data, err = arc.read_file(sp)
            if err is None:
                mine = (arc.label, kind, lp, len(data), sha256_bytes(data))
                ok_cnt += 1
            else:
                mine = (arc.label, kind, lp, real, "ERR:" + err)
                cls_hist[err.split("(")[0]] = cls_hist.get(err.split("(")[0], 0) + 1
                if err == "EXPLODE_DELEGATED":
                    explode_rows.append((low, sp, arc.label, real, real))
            break
        if mine is None:
            mine = ("-", "-", 0, 0, "ABSENT")
        key = low
        if key not in master_rows:
            mismatch.append("仅独立实现有: %s" % display(sp))
            continue
        m = master_rows[key]
        if m[1] != mine[0] or m[2] != mine[1] or m[3] != mine[2] or m[4] != mine[3]:
            mismatch.append("%s: 主=%s/%s/%#x/%d 独=%s/%s/%#x/%d" % (
                display(sp), m[1], m[2], m[3], m[4], mine[0], mine[1], mine[2], mine[3]))
            continue
        if mine[4].startswith("ERR:") or m[5].startswith("ERR:"):
            if m[5] != mine[4]:
                # 类别对齐（双方报错文案不同源，按语义类对）：
                #   多法链式：主=MULTI_METHOD_CHAIN，独=带标记字节后缀
                #   explode：主=内容哈希（产品面已解码），独=EXPLODE_DELEGATED（委托）
                #   单法未转录：主=NO_DECODER(0x…)，独=SINGLE_UNSUPPORTED(0x…)
                same = (
                    m[5].startswith("ERR:MULTI_METHOD_CHAIN")
                    and mine[4].startswith("ERR:MULTI_METHOD_CHAIN")
                ) or (
                    not m[5].startswith("ERR:") and mine[4] == "ERR:EXPLODE_DELEGATED"
                ) or (
                    m[5].startswith("ERR:NO_DECODER(")
                    and mine[4].startswith("ERR:SINGLE_UNSUPPORTED(")
                )
                if not same:
                    mismatch.append("%s: 主=%s 独=%s" % (display(sp), m[5], mine[4]))
        else:
            if m[5] != mine[4]:
                mismatch.append("SHA 不一致: %s 主=%s 独=%s" % (display(sp), m[5], mine[4]))
    A("[逐行对合] 双实现一致 %d/%d；不一致 %d" % (len(union) - len(mismatch), len(union), len(mismatch)))
    for m in mismatch[:20]:
        A("  " + m)
    assert not mismatch, "交叉核验不一致 %d 处" % len(mismatch)
    ch = " ".join("%s=%d" % kv for kv in sorted(cls_hist.items()))
    A("  独立实现错误分类: %s（EXPLODE_DELEGATED=委托产品面；MULTI_METHOD_CHAIN=产品面同报错）" % (ch or "无"))
    A("  双实现内容 SHA-256 全等（非 explode 名）: %d 个" % (ok_cnt - len(explode_rows)))

    # ---- explode 抽样深验（E-0025 Python 转录）----
    lines, ok = explode_deep_verify(repo, archs, explode_rows, master_rows)
    A("[explode 抽样深验]")
    out.extend(lines)
    assert ok, "explode 深验失败"
    A("")

    # ---- E-0042 presence 重验（同主清单第三段口径）----
    e42_path = os.path.join(repo, "evidence", "summaries", "e0042-uidref.txt")
    pres = []
    in_sec = False
    for ln in open(e42_path, "rb").read().decode("utf-8").splitlines():
        if ln.strip() == "[presence]":
            in_sec = True
            continue
        if in_sec:
            if ln.startswith("["):
                break
            if ln.startswith("#") or not ln.strip():
                continue
            pres.append(ln.split("\t"))
    A("[E-0042 presence 重验]")
    mism = 0
    hist = {}
    for parts in pres:
        state, rec_arc, path = parts[0], parts[1], parts[2]
        present = {}
        var = None
        if path.lower().endswith(".mdl"):
            var = (path[:-4] + ".mdx").encode("ascii")
        for arc in archs:
            if arc.find_neutral(path.encode("ascii")):
                present[arc.label] = "exact"
            elif var and arc.find_neutral(var):
                present[arc.label] = "variant"
        new_state = "missing"
        if present:
            new_state = "exact" if "exact" in present.values() else "variant"
        hist[new_state] = hist.get(new_state, 0) + 1
        okk = new_state == state and (state == "missing" or present.get(rec_arc) == state)
        if not okk:
            mism += 1
    A("  重验 %d 条：exact=%d variant=%d missing=%d；不一致 %d" % (
        len(pres), hist.get("exact", 0), hist.get("variant", 0), hist.get("missing", 0), mism))
    assert len(pres) == 119 and mism == 0, "E-0042 重验失败"
    A("  断言: 119 条逐一吻合 = 通过")
    A("")
    for arc in archs:
        arc.close()

    text = "\n".join(out) + "\n"
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("交叉核验全过；union=%d ok=%d explode=%d multi=%d 输出=%s sha256=%s" % (
        len(union), ok_cnt, len(explode_rows),
        sum(v for k, v in cls_hist.items() if k == "MULTI_METHOD_CHAIN"),
        dst, sha256_bytes(text.encode("utf-8"))))


if __name__ == "__main__":
    main()
