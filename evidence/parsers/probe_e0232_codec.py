# E-0232 面B 消费刀零桥探针——解码器体级钉定与记录解码值锚。
#
# 输入事实（桥 raw e0232b/c/d 四 job 伪码+汇编级，本探针只消费零桥本地读）：
#   FUN_6f314ec0 解码门（size>8 ∧ (size-8)%0x40==0；块序 &7==0 走 IDEA、
#   摘要差减索引 (63-i)%20、&0xf==0 摘要吸收、尾 8B={校验 dword,0,len}）；
#   FUN_6f315320 init（srand(0x4fa7) 0x70 rand 低字节材料、密钥 0x40 环形复制
#   〔NUL 跳回 0〕、SHA1LE 摘要 XOR 混合、三槽密钥编排、ctx 吸收 rnd[0x30..0x70)）；
#   FUN_6f3155d0=SHA-1 压缩变体（W 字 LE 装载无 bswap、rol5/rol30=SAR 形算术移位）；
#   FUN_6f315b30/9e0/8e0/cd0=IDEA 密钥编排/逆编排/轮函数/mod 65537 乘；
#   FUN_6f315c60（逆元）**桥 raw 未铺体**——本探针零桥字节钉定（见 ①节）。
# 运行：python -I probe_e0232_codec.py（双跑 sha256 一致为过；输出纯 ASCII）。
import hashlib
import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from parse_e0033_imports import Pe  # noqa: E402
from probe_e0232_recordsrc import Mpq  # noqa: E402

MASK = 0xFFFFFFFF
CORPUS = HERE.resolve().parents[1] / "testdata" / "WarcraftIIIFrozenThrone"
OUT = HERE.parent / "summaries" / "e0232-codec.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES: list[str] = []
PASS = 0


def check(cond, msg):
    global PASS
    if not cond:
        raise SystemExit("FAIL: " + msg)
    PASS += 1


def sec(t):
    LINES.append("")
    LINES.append(t)


def rand_stream(seed):
    h = seed
    while True:
        h = (h * 0x343FD + 0x269EC3) & MASK
        yield (h >> 16) & 0x7FFF


def gate_key(seed=0x150B):
    out = bytearray()
    g = rand_stream(seed)
    while len(out) < 0x13:
        b = next(g) & 0xFF
        if b:
            out.append(b)
    out.append(0)
    return bytes(out)


# ---------------------------------------------------------------------------
# ① FUN_6f315c60 零桥钉定（9e0 的逆元被调；桥 raw 无体——按 rand 体同款字节级钉定）
# ---------------------------------------------------------------------------

C60_RVA = 0x315C60
C60_SPAN = 0x70  # 至 0x6f315cd0（cd0 入口）前的整窗：体 + cc 尾垫
C60_BYTES = (
    "83 f9 01 77 03 8b c1 c3 33 d2 b8 01 00 01 00 f7 f1 53 8b da 56 8b f0 83 fb 01 "
    "75 0c 8b c2 2b c6 5e 25 ff ff 00 00 5b c3 57 bf 01 00 00 00 8b ff 8b c1 33 d2 "
    "f7 f3 0f af c6 8b ca 03 f8 83 f9 01 74 1f 8b c3 33 d2 f7 f1 0f af c7 8b da 03 "
    "f0 83 fb 01 75 dc 8b c2 5f 2b c6 5e 25 ff ff 00 00 5b c3 8b c7 5f 5e 5b c3 "
    "cc cc cc cc cc cc cc cc cc"
)


def pin_c60(pe):
    blob = pe.data[pe.off(C60_RVA): pe.off(C60_RVA) + C60_SPAN]
    check(blob.hex(" ") == C60_BYTES, "c60 字节窗与钉值不符")
    body = blob[: 0x67]
    check(blob[0x67:] == b"\xcc" * 9, "c60 体后应恰 9 字节 cc 填充（=cd0 入口边界）")
    sec("## ① FUN_6f315c60 零桥字节钉定（RVA 0x315c60，窗 0x70B=体 0x67+cc×9）")
    LINES.append("bytes: " + blob.hex(" "))
    LINES.append(
        "线性解码：cmp ecx,1 / ja +3 → 0|1 直返原值；mov eax,0x10001 / div ecx"
        "（模数 65537 硬编码）→ 扩展欧几里得循环（余数到 1 出）；"
        "出值 and eax,0xffff。")
    LINES.append(
        "语义=mod 65537 乘法逆元（0→0、1→1 特例直返；结果取 16 位表示，"
        "65536→0）——与 cd0 乘法（同域 0↔65536 约定）配对构成 9e0 逆密钥编排。")


# ---------------------------------------------------------------------------
# ② 解码器转录（FUN_6f314ec0 家族；体级=桥 raw，此处为独立复算参考实现）
# ---------------------------------------------------------------------------

SHA1_IV = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0]


def sha1_le_compress(h, block):
    w = list(struct.unpack("<16I", block))
    for i in range(16, 80):
        w.append(w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16])
    a, b, c, d, e = h
    for i in range(80):
        if i < 20:
            f = (b & c) | ((~b & MASK) & d)
            k = 0x5A827999
        elif i < 40:
            f = b ^ c ^ d
            k = 0x6ED9EBA1
        elif i < 60:
            f = ((b | c) & d) | (b & c)
            k = 0x8F1BBCDC
        else:
            f = b ^ c ^ d
            k = 0xCA62C1D6
        rot5 = (a << 5) | ((a - 0x100000000) >> 27 if a >= 0x80000000 else a >> 27)
        t = (f + rot5 + e + k + w[i]) & MASK
        e = d
        d = c
        c = (b << 30) | ((b - 0x100000000) >> 2 if b >= 0x80000000 else b >> 2)
        b = a
        a = t
    return [(h[i] + v) & MASK for i, v in enumerate([a, b, c, d, e])]


def idea_mul(x, y):
    a_ = x if x else 65536
    b_ = y if y else 65536
    return (a_ * b_) % 65537 & 0xFFFF


def idea_inv(v):
    if v <= 1:
        return v
    return pow(v, -1, 65537) & 0xFFFF


def idea_ks_ek(key16):
    k = list(struct.unpack("<8H", key16))
    b = 0
    while len(k) < 52:
        for i in range(8):
            if len(k) >= 52:
                break
            hi = k[8 * b + ((i + 1) & 7)]
            lo = k[8 * b + ((i + 2) & 7)]
            k.append(((hi << 9) | (lo >> 7)) & 0xFFFF)
        b += 1
    return k


def idea_ks_dk(ek):
    dk = [0] * 52
    dk[0] = idea_inv(ek[48]); dk[1] = (-ek[49]) & 0xFFFF
    dk[2] = (-ek[50]) & 0xFFFF; dk[3] = idea_inv(ek[51])
    for i in range(7):
        m = 42 - 6 * i
        s = 4 + 6 * i
        dk[m + 5] = ek[s + 1]
        dk[m + 4] = ek[s]
        dk[m + 3] = idea_inv(ek[s + 5])
        dk[m + 2] = (-ek[s + 3]) & 0xFFFF
        dk[m + 1] = (-ek[s + 4]) & 0xFFFF
        dk[m] = idea_inv(ek[s + 2])
    dk[5] = ek[47]
    dk[4] = ek[46]
    dk[48] = idea_inv(ek[0]); dk[49] = (-ek[1]) & 0xFFFF
    dk[50] = (-ek[2]) & 0xFFFF; dk[51] = idea_inv(ek[3])
    return dk


def idea_apply(src8, sk):
    w = list(struct.unpack("<4H", src8))
    ki = 0
    for _ in range(8):
        t1 = idea_mul(w[0], sk[ki])
        w[1] = (w[1] + sk[ki + 1]) & 0xFFFF
        w[2] = (w[2] + sk[ki + 2]) & 0xFFFF
        t2 = idea_mul(w[3], sk[ki + 3])
        a_ = (w[2] ^ t1) & 0xFFFF
        e_ = idea_mul(a_, sk[ki + 4])
        b_ = ((t2 ^ w[1]) + e_) & 0xFFFF
        f_ = idea_mul(b_, sk[ki + 5])
        e_ = (e_ + f_) & 0xFFFF
        w0, w3 = t1 ^ f_, t2 ^ e_
        w2, w1 = e_ ^ w[1], f_ ^ w[2]
        w = [w0, w1, w2, w3]
        ki += 6
    return struct.pack(
        "<4H",
        idea_mul(w[0], sk[48]),
        (w[2] + sk[49]) & 0xFFFF,
        (w[1] + sk[50]) & 0xFFFF,
        idea_mul(w[3], sk[51]),
    )


class Codec:
    """FUN_6f315320 init（ctx 0 槽）。"""

    def __init__(self, key):
        g = rand_stream(0x4FA7)
        rnd = bytearray(next(g) & 0xFF for _ in range(0x70))
        ring = bytearray(0x40)
        ki = 0
        for j in range(0x40):
            if key[ki] == 0:
                ki = 0
            ring[j] = key[ki]
            ki += 1
        h = sha1_le_compress(SHA1_IV, bytes(ring))
        digest20 = struct.pack("<5I", *h)
        for i in range(0x70):
            rnd[i] ^= digest20[i % 20]
        self.subkeys = idea_ks_dk(idea_ks_ek(bytes(rnd[0:16])))
        self.h = sha1_le_compress(SHA1_IV, bytes(rnd[0x30:0x70]))

    def digest20(self):
        return struct.pack("<5I", *self.h)


def decode_record(buf, key):
    size = len(buf)
    if size <= 8 or (size - 8) % 0x40:
        raise SystemExit("FAIL: 尺寸门 size=%d" % size)
    c = Codec(key)
    payload = size - 8
    off = 0
    blk = 0
    rem = payload
    while rem:
        block = bytearray(buf[off: off + 0x40])
        s20 = c.digest20()
        if blk % 8 == 0:
            working = bytearray()
            for j in range(0, 0x40, 8):
                working += idea_apply(bytes(block[j: j + 8]), c.subkeys)
        else:
            working = bytearray(block)
        for i in range(0x40):
            block[i] = (working[i] - s20[(63 - i) % 20]) & 0xFF
        if blk % 16 == 0:
            c.h = sha1_le_compress(c.h, bytes(block))
        buf[off: off + 0x40] = block
        off += 0x40
        rem -= 0x40
        blk += 1
    tail = buf[off: off + 8]
    check(tail[4] == 0, "尾 byte4 != 0")
    check(struct.unpack("<I", tail[0:4])[0] == c.h[0], "尾校验 dword != 摘要 h0")
    return payload - 0x40 + tail[5]


# ---------------------------------------------------------------------------
# ③ 语料矩阵解码（值锚）
# ---------------------------------------------------------------------------


def stored(mpq, name):
    r = mpq.find(name)
    off, sz4, sz8, fl = struct.unpack_from("<4I", mpq.bb, r["block"] * 16)
    check(fl == 0x80000000, "基档记录应为明文 0x80000000")
    return mpq.blob[off: off + sz8]


def patch_body(mpq, name):
    """War3Patch 记录：标准扇区偏移表（表[0]=8、表[1]=sz4）+ 单扇区数据。

    扇区长==实长 → 明文原样；否则 [标记 0x02][zlib 流]（mpq::read_file 同口径）。
    """
    r = mpq.find(name)
    off, sz4, sz8, fl = struct.unpack_from("<4I", mpq.bb, r["block"] * 16)
    check(fl == 0x80000200, "Patch 记录应为压缩 flag")
    raw = mpq.blob[off: off + sz4]
    tbl = struct.unpack_from("<2I", raw, 0)
    check(tbl[0] == 8 and tbl[1] == sz4, "扇区偏移表形态")
    data = raw[tbl[0]: tbl[1]]
    if len(data) == sz8:
        return data, "plain"
    check(data[0] == 0x02, "压缩扇区标记 0x02")
    return zlib.decompress(data[1:]), "zlib"


def show(tag, content, ret):
    d = bytes(content[:ret])
    LINES.append(
        "%-16s ret=%-3d sha256=%s %r"
        % (tag, ret, hashlib.sha256(bytes(content)).hexdigest()[:16], d)
    )


def main() -> None:
    game = CORPUS / "Game.dll"
    gsha = hashlib.sha256(game.read_bytes()).hexdigest()
    check(gsha == GAME_SHA, "Game.dll 身份门")
    pin_c60(Pe(str(game)))

    sec("## ② 密钥流（复算=探针 e0232-recordsrc ③ 同值）")
    gk = gate_key(0x150B)
    LINES.append("srand(0x150b) 密钥: " + gk.hex(" "))
    check(
        gk.hex()
        == "de882a14db23e38fb3fb7ba422eb341822157a00",
        "密钥流与 recordsrc 探针钉值不符",
    )

    war3 = Mpq(str(CORPUS / "war3.mpq"))
    war3x = Mpq(str(CORPUS / "War3x.mpq"))
    patch = Mpq(str(CORPUS / "War3Patch.mpq"))
    for arc, m in (("war3.mpq", war3), ("War3x.mpq", war3x), ("War3Patch.mpq", patch)):
        s = hashlib.sha256(Path(CORPUS / arc).read_bytes()).hexdigest()
        LINES.append("%-14s sha256=%s" % (arc, s))

    bs = chr(92)
    gid_c = stored(war3, "font" + bs + "font.gid")
    exp_c = stored(war3x, "font" + bs + "font.exp")
    clh_c = stored(war3, "font" + bs + "font.clh")
    ccd_c = stored(war3, "font" + bs + "font.ccd")
    ccdx_c = stored(war3x, "font" + bs + "font.ccd")

    sec("## ③ 基档解码（尾校验 oracle 全过=内建正确性门）")
    out = {}
    for tag, content, key in (
        ("war3 gid", gid_c, gk),
        ("war3x exp", exp_c, gk),
        ("war3 clh", clh_c, gk),
    ):
        buf = bytearray(content)
        ret = decode_record(buf, key)
        out[tag.split()[1]] = bytes(buf)
        show(tag, buf, ret)
    # ccd 密钥=同档首条记录解码物（war3 族=gid、War3x 族=exp；事实⑧两组模型同构）
    for tag, content, key in (
        ("war3 ccd", ccd_c, out["gid"]),
        ("war3x ccd", ccdx_c, out["exp"]),
    ):
        buf = bytearray(content)
        ret = decode_record(buf, key)
        out[tag.split()[1] + "x" if tag.startswith("war3x") else "ccd"] = bytes(buf)
        show(tag, buf, ret)

    sec("## ④ War3Patch 层（扇区偏移表读法+内容对合）")
    cells = {}
    for nm in ("gid", "exp", "clh", "ccd"):
        body, mode = patch_body(patch, "font" + bs + "font." + nm)
        cells[nm] = body
        LINES.append("patch %-4s %-5s len=%d" % (nm, mode, len(body)))
    check(cells["gid"] == gid_c, "patch gid 内容 != 基档")
    check(cells["exp"] == exp_c, "patch exp 内容 != 基档")
    check(cells["clh"] == clh_c, "patch clh 内容 != 基档")
    check(cells["ccd"] == ccdx_c, "patch ccd 内容 != War3x（TFT 族）")
    sec("## ⑤ Patch 解码（密钥同基档族）")
    for nm, key in (("gid", gk), ("exp", gk), ("clh", gk), ("ccd", out["exp"])):
        buf = bytearray(cells[nm])
        ret = decode_record(buf, key)
        show("patch " + nm, buf, ret)

    sec("")
    LINES.append("PASS=%d" % PASS)
    LINES.append(
        "（双跑 sha256 一致为验收；解码器体级=桥 raw e0232b/c/d + c60 零桥钉定；"
        "本探针只登记事实与值锚，语义结论见 e0232.md）"
    )
    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8")
    print("PASS=%d -> %s" % (PASS, OUT))


if __name__ == "__main__":
    main()
