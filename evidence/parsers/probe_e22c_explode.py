# probe v1  2026-11-10  E-0022 PKWARE explode 解码器转录 + bnserver-WAR3.ini 解码
# 证据链（全部 REA 反编译转录，无算法常识补充）：
#   FUN_15001ae0 入口（out-…e6-explode-8pex）：3 字节头 byte0=字面模式 0/1、
#     byte1=字典指数 4/5/6→dist_mask=0xffff>>(0x10-pow)、byte2 存 +0x14 低位标志位
#   FUN_15001f90 位读取器（out-…e22b-bitreader-vz8i）：LSB-first——
#     bitbuf(+0x14) 右移消费低位，补字节 (b<<8)|buf，avail(+0x18)；单次读 ≤8bit
#   FUN_15002020 快速表构建（e6-explode2）：i 倒序 n-1..0：
#     slot=slot_tbl[i]; while slot<0x100: fast[slot]=i; slot+=1<<len[i]
#   FUN_15002060 字面三层快速表（e6-explode2）：i 倒序 255..0，len=c60[i]，
#     slot=u16LE(d60+2i)：len<9→L1[slot]; slot&0xff==0→long[slot>>8](len-8);
#     slot&0x3f==0→L3[slot>>6](len-6, 0x80 界); else→L2[slot>>4](len-4)
#   FUN_15001d60 读符号（e22a-explode3）：1bit→0=字面(模式0:8bit 裸字节;
#     模式1:L1[buf&0xff]==0xff 时按 0x2eb4/0x2e34(L3,6bit 窗)/0x2d34(L2,4bit 窗)
#     分流后各查表); 1=匹配:dist_sym=L1d[buf&0xff](0x2b34),读 c40 位,
#     c10[dist_sym]≠0 读 extra 位(EOF 例外 dist_sym+extra==0x10e 容忍输入耗尽),
#     base=u16(c20+2*dist_sym), sym=dist_sym+0x100
#   FUN_15001f10 距离（e22a）：main_sym=L1m[buf&0xff](0x2a34),读 b90 位;
#     len==2→dist=main_sym<<2|(buf&3) 读 2 位; else dist=main_sym<<pow|(mask&buf)
#     读 pow 位; 返回 dist+1
#   FUN_15001c60 主循环（e22a）：out_pos=0x1000; sym=读符号; sym<0x100→写字面;
#     0x100..0x304→len=sym-0xfe 逐字节回溯复制; >0x304(0x306=EOF)→终 flush;
#     out_pos>0x1fff→write(输出窗 0x1000)+memcpy 字典环+out_pos-=0x1000
#   输出布局：字典环 ws+0x30(0x1000)、输出窗 ws+0x1030（out_pos 相对 0x30 偏移）
# 表数据源：e6-explode2（b90 64B/bd0 区 128B/c10/c20/c40 区 48B/c60 256B）
#           + e22a-explode3（d60 512B）
# 用法: python -I probe_e22c_explode.py <e6-explode2.json> <e22a.json> <war3.mpq> <输出摘要>
import hashlib
import json
import struct
import sys
import zlib

sys.path.insert(0, __file__.rsplit("\\", 1)[0])
from probe_e0006_decrypt import Crypt


def hex_of(path, idx):
    d = json.load(open(path, encoding="utf-8"))
    nr = json.loads(d["results"][idx]["result"]["content"][0]["text"])["normalized_result"]
    return bytes.fromhex(nr["bytes_hex"])


class Explode:
    """FUN_15001ae0 族转录。data=压缩数据，literal_pow 从头字节读。"""

    def __init__(self, tables, data):
        (b90, bd0, c10, c20, c40, c50, c60, d60) = tables
        self.data = data
        self.pos = 0
        self.buf = 0
        self.avail = 0
        if len(data) < 5:
            raise ValueError("short input")
        self.lit_mode = data[0]
        pow_ = data[1]
        if not (3 < pow_ < 7):
            raise ValueError("dict pow %d" % pow_)
        if self.lit_mode not in (0, 1):
            raise ValueError("lit mode %d" % self.lit_mode)
        self.pow = pow_
        self.dist_mask = 0xFFFF >> (0x10 - pow_)
        self.pos = 3  # byte2 为标志位（FUN_15001d60 用 bitbuf&1 之前已消费）
        # 主码 64 符号（FUN_15002020 倒序）
        self.main_len = b90[:0x40]
        self.main_fast = self._fast64(self.main_len, bd0[:0x40])
        # 距离码 16 符号
        self.dist_len = c40[:0x10]
        self.dist_fast = self._fast64(self.dist_len, c50[:0x10])
        # 字面三层（模式 1）
        self.lit_len = c60[:0x100]
        self.L1 = [0] * 0x100
        self.L2 = [0] * 0x100
        self.L3 = [0] * 0x80
        self.LL = [0] * 0x100  # 0x2eb4 长码
        if self.lit_mode == 1:
            self._lit_tables(d60)
        # 长码 extra（c10/c20）
        self.len_extra = c10[:0x10]
        self.len_base = struct.unpack("<16H", c20[:0x20])

    @staticmethod
    def _fast64(lens, slots):
        fast = [0] * 0x100
        for i in range(len(lens) - 1, -1, -1):  # FUN_15002020 倒序
            ln = lens[i]
            slot = slots[i]
            if ln:
                while slot < 0x100:
                    fast[slot] = i
                    slot += 1 << ln
        return fast

    def _lit_tables(self, d60):
        lens = bytearray(self.lit_len)
        for i in range(0xFF, -1, -1):  # FUN_15002060 倒序
            ln = lens[i]
            slot = struct.unpack_from("<H", d60, 2 * i)[0]
            if ln < 9:
                s = slot
                while s < 0x100:
                    self.L1[s] = i
                    s += 1 << ln
            elif (slot & 0xFF) == 0:
                lens[i] = ln - 8
                s = slot >> 8
                while s < 0x100:
                    self.LL[s] = i
                    s += 1 << (ln - 8)
            else:
                self.L1[slot & 0xFF] = 0xFF
                if (slot & 0x3F) == 0:
                    lens[i] = ln - 6
                    s = slot >> 6
                    while s < 0x80:
                        self.L3[s] = i
                        s += 1 << (ln - 6)
                else:
                    lens[i] = ln - 4
                    s = slot >> 4
                    while s < 0x100:
                        self.L2[s] = i
                        s += 1 << (ln - 4)
        self.lit_len_eff = lens

    def getbits(self, n):
        """FUN_15001f90：LSB-first。返回 (ok, value)。"""
        if n <= self.avail:
            self.avail -= n
            v = self.buf & ((1 << n) - 1)
            self.buf >>= n
            return True, v
        self.buf >>= self.avail
        if self.pos >= len(self.data):
            return False, 0
        b = self.data[self.pos]
        self.pos += 1
        self.buf = (b << 8) | self.buf
        self.buf >>= (n - self.avail) & 0x1F
        self.avail = self.avail - n + 8
        return True, self.buf & ((1 << n) - 1)

    def read_lit(self):
        """模式 1 字面（FUN_15001d60：全部窗取值→消费）。"""
        v = self.buf & 0xFF
        if v == 0:
            ok, _ = self.getbits(8)
            if not ok:
                return None
            sym = self.LL[self.buf & 0xFF]
        else:
            sym = self.L1[v]
            if sym == 0xFF:
                if (self.buf & 0x3F) == 0:
                    ok, _ = self.getbits(6)
                    if not ok:
                        return None
                    sym = self.L3[self.buf & 0x7F]
                else:
                    ok, _ = self.getbits(4)
                    if not ok:
                        return None
                    sym = self.L2[self.buf & 0xFF]
        ok, _ = self.getbits(self.lit_len_eff[sym])
        if not ok:
            return None
        return sym

    def read_sym(self):
        """FUN_15001d60。判别位=读前窗 bitbuf&1。返回 0x306=EOF。"""
        t = self.buf & 1
        ok, _ = self.getbits(1)
        if not ok:
            return 0x306
        if t == 0:
            if self.lit_mode == 0:
                lit = self.buf & 0xFF  # 窗取值
                ok, _ = self.getbits(8)
                return lit if ok else 0x306
            sym = self.read_lit()
            return 0x306 if sym is None else sym
        ds = self.dist_fast[self.buf & 0xFF]  # 窗查
        ok, _ = self.getbits(self.dist_len[ds])
        if not ok:
            return 0x306
        nb = self.len_extra[ds]  # c10：extra 位数
        if nb:
            extra = self.buf & ((1 << nb) - 1)  # 窗取 extra
            ok, _ = self.getbits(nb)
            if not ok and ds + extra != 0x10E:
                return 0x306
            sym = self.len_base[ds] + extra  # c20：基础值
        else:
            sym = ds  # 无 extra 直通
        return sym + 0x100

    def read_dist(self, length):
        """FUN_15001f10：窗查 main_fast、窗取低位后消费。"""
        ms = self.main_fast[self.buf & 0xFF]
        ok, _ = self.getbits(self.main_len[ms])
        if not ok:
            return 0
        if length == 2:
            lo = self.buf & 3
            ok, _ = self.getbits(2)
            return (ms << 2 | lo) + 1 if ok else 0
        lo = self.buf & self.dist_mask
        ok, _ = self.getbits(self.pow)
        return ((ms << self.pow) | lo) + 1 if ok else 0

    def decode(self):
        """FUN_15001c60 主循环。"""
        dictwin = bytearray(0x1000)  # ws+0x30
        window = bytearray(0x2000)   # 输出实际写区（相对 0x30 的 out_pos）
        out_pos = 0x1000
        out = bytearray()
        while True:
            sym = self.read_sym()
            if sym is None or sym > 0x304:
                # 终 flush：输出窗 [0x1000, out_pos) 相对 0x30
                out += window[0x1000:out_pos]
                return bytes(out)
            if sym < 0x100:
                window[out_pos] = sym
                out_pos += 1
            else:
                length = sym - 0xFE
                dist = self.read_dist(length)
                if dist == 0:
                    out += window[0x1000:out_pos]
                    return bytes(out)
                src = out_pos - dist
                for _ in range(length):
                    window[out_pos] = window[src]
                    out_pos += 1
                    src += 1
            if out_pos > 0x1FFF:
                out += window[0x1000:0x2000]
                dictwin = window[0x1000:0x2000]  # memcpy(0x30 ← 0x1030)
                window[0:0x1000] = dictwin
                out_pos -= 0x1000


def read_mpq_file(mpq, name):
    """E-0006/7 解密链按名抽取（与 probe_e19c 相同）。"""
    f = open(mpq, "rb")
    f.seek(0)
    hdr = f.read(0x20)
    _, _, _, _, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", hdr)
    sector = 0x200 << shift
    c = Crypt()
    f.seek(hpos)
    hb = bytearray(f.read(hs * 16))
    c.decrypt(hb, c.hash_string(b"(hash table)", 3))
    f.seek(bpos)
    bb = bytearray(f.read(bc * 16))
    c.decrypt(bb, c.hash_string(b"(block table)", 3))

    def find(nb):
        n0, n1, n2 = (c.hash_string(nb, t) for t in (0, 1, 2))
        idx = n0 & (hs - 1)
        start = idx
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                return bi
            idx = (idx + 1) & (hs - 1)
            if idx == start:
                return None

    bi = find(name.encode("ascii"))
    if bi is None:
        return None, "MISSING"
    off, d4, d8, fl = struct.unpack_from("<4I", bb, bi * 16)
    n = (d8 + sector - 1) // sector
    key = c.hash_string(name.rsplit("\\", 1)[-1].encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    f.seek(off)
    raw = bytearray(f.read(d4))
    tr = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        c.decrypt(tr, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tr)
    data = bytearray()
    for k in range(n):
        if table[k + 1] <= table[k]:
            return None, "EMPTY_SECTOR%d" % k
        chunk = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            chunk = bytearray(chunk)
            c.decrypt(chunk, (key + k) & 0xFFFFFFFF)
        real = sector
        if k == n - 1 and (d8 & (sector - 1)):
            real = d8 & (sector - 1)
        if len(chunk) == real:
            data += chunk
            continue
        if chunk[0] == 0x02:
            data += zlib.decompress(chunk[1:])
        elif chunk[0] == 0x08:
            return (chunk[1:], d8)  # explode 压缩载荷
        else:
            return None, "MARKER_%#x" % chunk[0]
    return bytes(data), d8


def main():
    e6, e22, mpq, dst = sys.argv[1:5]
    b90 = hex_of(e6, 4)[:0x40]
    bd0 = hex_of(e6, 5)[:0x40]
    c10 = hex_of(e6, 6)[:0x10]
    c20 = hex_of(e6, 7)[:0x20]
    c40z = hex_of(e6, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = hex_of(e6, 9)[:0x100]
    d60 = hex_of(e22, 1)[:0x200]
    tables = (b90, bd0, c10, c20, c40, c50, c60, d60)

    h = hashlib.sha256(open(mpq, "rb").read()).hexdigest()
    out = ["E-0022 explode 解码验证（probe_e22c_explode.py v1）",
           "war3.mpq sha256: %s" % h, ""]
    r = read_mpq_file(mpq, "BattleNet\\bnserver-WAR3.ini")
    if r[0] is None:
        out.append("bnserver 抽取失败: %s" % r[1])
    else:
        payload, real_len = r
        out.append("bnserver-WAR3.ini: explode 载荷 %dB（实长 %dB）" % (len(payload), real_len))
        try:
            plain = Explode(tables, payload).decode()
            ok = len(plain) == real_len
            out.append("解码: %dB 长度校验 %s；sha256 %s" % (
                len(plain), "PASS" if ok else "FAIL", hashlib.sha256(plain).hexdigest()))
            lines = plain.decode("utf-8", "replace").splitlines()
            out.append("行数 %d；前 30 行：" % len(lines))
            for ln in lines[:30]:
                out.append("| %s" % ln)
            sects = [l.strip()[1:-1] for l in lines if l.strip().startswith("[")]
            keys = set()
            for l in lines:
                if "=" in l and not l.strip().startswith("["):
                    keys.add(l.split("=", 1)[0].strip().upper())
            out.append("节样本: %s" % sects[:12])
            out.append("键集: %s" % sorted(keys))
            out.append("交叉: VER=%s ZONE=%s ENU=%s 数字节名=%s" % (
                "VER" in keys, "ZONE" in keys, "ENU" in keys,
                any(s.isdigit() for s in sects)))
        except Exception as e:
            out.append("解码异常: %r" % e)
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("written %s" % dst)


if __name__ == "__main__":
    main()
