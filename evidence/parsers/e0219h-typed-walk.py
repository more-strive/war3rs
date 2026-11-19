# e0219h-typed-walk.py v1（2026-11-19 驱动窗 w36 判读刀）
#
# E-0219 增补（判读刀）探针：bac0 typed 分派文法（e0219h2/h3/h4 raw 定谳）
# 对三档 TempReplay 真档全流走查——记录族直方图+装载组数+终局形态。
# 输出确定性（无墙钟/无随机），双跑 stdout 同哈希即判读闭。
#
# 文法（typed 读器全表，见 e0219.md 增补节）：
#   0x10 [dword][byte][cstr<=16][blob<=8][cstr<=32][cstr<=16][cstr<=128][dword x3]
#   0x16 [byte][cstr<=16][blob<=8][dword]
#   0x17 [dword][byte][dword][dword]
#   0x19 [u16 L<=0x80][L bytes]
#   0x1a/0x1b/0x1c [dword]
#   0x1e/0x1f [u16 N][N bytes]（帧路）
#   0x20 [byte][u16 L<=0x100][L bytes]
#   0x21 [byte][byte]
#   0x22 [len u8<=0x60][len bytes]
#   0x23 [dword][blob<=0x60][cnt u8<=0x10][cnt bytes]
#   0x2f [dword][dword]
#   0x30/0x31 =未证止步（元素读器 6f83eaa0/6f83eac0 未取）
#   default（<0x10 或 >0x31）= 消费子码 1B（6f30e9c0 玩家态清理）
# 装载循环：装完一条 0x1f（含尾）退出；EOF 哨兵/截断=止流。
import hashlib
import struct
import sys
import zlib

CORPUS = [
    ("runA-vis2-TempReplay.w3g",
     "310e9c0e1a6682811941f5025609abe88d054a183c6b4fcb3408962123e846a2", 4419),
    ("runA2-TempReplay.w3g",
     "88f823003147bb99e780788a786367143aea69d862f0c34c884396e0d98965a3", 8711),
    ("runA3-TempReplay.w3g",
     "b10b64eb48c111234099290fda0d33847cdf4898940f3d5d64f43fc79453ebac", 8801),
]
CORPUS_DIR = "evidence/experiments/e0230-rt"


def plain(path):
    data = open(path, "rb").read()
    out = []
    off = 0x44
    while off + 8 <= len(data):
        c, u = struct.unpack_from("<HH", data, off)
        blk = data[off + 8:off + 8 + c]
        if c == u:
            out.append(blk[:u])  # 存储态
        else:
            d = zlib.decompressobj(-15)  # zlib 段（CMF/FLG 后 raw deflate）
            out.append(d.decompress(blk[2:]))
        off += 8 + c
    return b"".join(out)


class Store:
    """CDataStore 读侧游标（EOF 哨兵=pos>len）."""

    def __init__(s, b):
        s.b, s.p = b, 0

    def dead(s):
        return s.p > len(s.b)

    def byte(s):
        if s.p >= len(s.b):
            s.p = len(s.b) + 1
            return None
        s.p += 1
        return s.b[s.p - 1]

    def word(s):
        if s.p + 2 > len(s.b):
            s.p = len(s.b) + 1
            return None
        v = struct.unpack_from("<H", s.b, s.p)[0]
        s.p += 2
        return v

    def dword(s):
        if s.p + 4 > len(s.b):
            s.p = len(s.b) + 1
            return None
        v = struct.unpack_from("<I", s.b, s.p)[0]
        s.p += 4
        return v

    def take(s, n):
        if s.p + n > len(s.b):
            s.p = len(s.b) + 1
            return None
        v = s.b[s.p:s.p + n]
        s.p += n
        return v

    def cstr(s, cap):
        # 6f04dcb0：NUL 含消费；cap 内无 NUL=EOF 哨兵
        nul = s.b.find(b"\0", s.p)
        if nul == -1 or nul - s.p >= cap:
            s.p = len(s.b) + 1
            return None
        v = s.b[s.p:nul + 1]
        s.p = nul + 1
        return v

    def blob_u8(s, cap):
        # 6f83d410/6f83d4b0：[len u8][len bytes]，len>cap=EOF 哨兵
        l = s.byte()
        if l is None or l > cap:
            s.p = len(s.b) + 1
            return None
        return s.take(l)

    def blob_u16(s, cap):
        # 6f22f880/6f83d500：[len u16][len bytes]，len>=cap+1=EOF 哨兵
        l = s.word()
        if l is None or l >= cap + 1:
            s.p = len(s.b) + 1
            return None
        return s.take(l)


def read_record(s):
    """读一条记录；返回 (subcode, 起偏移, 消费字节数或 'TRUNC')。"""
    start = s.p
    sc = s.byte()
    if sc is None:
        return None
    if sc == 0x10:
        s.dword(); s.byte(); s.cstr(16); s.blob_u8(8)
        s.cstr(32); s.cstr(16); s.cstr(128)
        s.dword(); s.dword(); s.dword()
    elif sc == 0x16:
        s.byte(); s.cstr(16); s.blob_u8(8); s.dword()
    elif sc == 0x17:
        s.dword(); s.byte(); s.dword(); s.dword()
    elif sc == 0x19:
        s.blob_u16(0x80)
    elif sc in (0x1A, 0x1B, 0x1C):
        s.dword()
    elif sc in (0x1E, 0x1F):
        n = s.word()
        if n is None or s.take(n) is None:
            return (sc, start, "TRUNC")
    elif sc == 0x20:
        s.byte(); s.blob_u16(0x100)
    elif sc == 0x21:
        s.byte(); s.byte()
    elif sc == 0x22:
        s.blob_u8(0x60)
    elif sc == 0x23:
        s.dword(); s.blob_u8(0x60)
        cnt = s.byte()
        if cnt is None or cnt > 0x10 or s.take(cnt) is None:
            s.p = len(s.b) + 1
    elif sc == 0x2F:
        s.dword(); s.dword()
    elif sc in (0x30, 0x31):
        return (sc, start, "UNPROVEN")  # 元素读器未取——不猜
    else:
        return (sc, start, 1)  # default：仅消费子码字节
    return (sc, start, s.p - start if not s.dead() else "DEAD")


def load_group(s):
    """一次 bac0：装记录直至（含）一条 0x1f；返回 (记录表, 止流?)."""
    recs = []
    while not s.dead():
        r = read_record(s)
        if r is None:
            return recs, False
        recs.append(r)
        if r[2] == "TRUNC":
            return recs, True
        if r[2] == "UNPROVEN":
            return recs, True
        if r[0] == 0x1F:
            return recs, False
    return recs, False


def main():
    lines = []
    for name, sha, length in CORPUS:
        data = open("%s/%s" % (CORPUS_DIR, name), "rb").read()
        assert len(data) == length, name
        assert hashlib.sha256(data).hexdigest() == sha, name
        pl = plain("%s/%s" % (CORPUS_DIR, name))
        s = Store(pl)
        hist = {}
        groups = 0
        total = 0
        truncated = False
        unproven = None
        while not s.dead():
            recs, stopped = load_group(s)
            groups += 1
            for (sc, _, sz) in recs:
                hist[sc] = hist.get(sc, 0) + 1
                total += 1
                if sz == "TRUNC":
                    truncated = True
                if sz == "UNPROVEN":
                    unproven = sc
            if stopped and (unproven is not None):
                break
        hist_s = " ".join("%02x:%d" % (k, hist[k]) for k in sorted(hist))
        lines.append("%s len=%d groups=%d records=%d end=%d trunc=%s unproven=%s {%s}"
                     % (name, len(pl), groups, total, s.p, truncated, unproven, hist_s))
    print("\n".join(lines))


if __name__ == "__main__":
    main()
