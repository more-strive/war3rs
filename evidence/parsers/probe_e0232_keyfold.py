# -*- coding: utf-8 -*-
"""E-0232 事实⑨折叠链探针（probe_e0232_keyfold.py）v1

输入：evidence/raw/out-20261114090315-e0232b-codec-0oq1.json（四体汇编清单）
+ 本机 Game.dll（两张 .rdata 表零桥直读）。
输出：evidence/summaries/e0232-keyfold.txt（确定性，双跑同哈希）。
断言：四体关键常量在汇编在场/表哈希/结构性质（数字位双射、S 盒行双射、
置换双射、大数恒等）/gid·exp 两真值端到端钉值——失败即非零退出。
控制台打印一律 ASCII（GBK 纪律）。
"""
import hashlib
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw", "out-20261114090315-e0232b-codec-0oq1.json"))
SUMM = os.path.normpath(os.path.join(HERE, "..", "summaries", "e0232-keyfold.txt"))
DLL = os.path.normpath(os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
CHARTABLE_SHA256 = "67adc57cc18be9508c589762f962d82aaf8961e52996a8b7965b894c24b2b329"
SBOX_SHA256 = "538d10873a47425e36d6002996dad2e63eed77b1523b9cc6803d20eb700cc5c0"

GID_KEY = b"444NJRRBRXVXE9G6TFCFMW68ZK"
EXP_KEY = b"X9K79PWXRK7YDPGTP84K24VGCD"
PINNED = {
    "gid": (0x10, 0x000F4273, "7efea30f8c01407fd6f7"),
    "exp": (0x13, 0x000F465B, "153ad2bd614b3455f8cb"),
}
PINNED_DIGITS = {
    "gid": "3003112441103231400021420211400324342134124304310322",
    "exp": "3240311303100304442320011402244303321232441131412220",
}

PASS = []
FAIL = []


def check(name, cond):
    (PASS if cond else FAIL).append(name)


def load_asm():
    d = json.load(open(RAW, encoding="utf-8"))
    bodies = {}
    for r in d["results"]:
        p = r["call"]["args"].get("procedure")
        if p in ("0x6f054450", "0x6f0544c0", "0x6f054770", "0x6f054500"):
            j = json.loads(r["result"]["content"][0]["text"])
            nr = j["normalized_result"]
            if isinstance(nr, str) and len(nr) > len(bodies.get(p, "")):
                bodies[p] = nr
    return bodies


def load_tables():
    raw = open(DLL, "rb").read()
    check("Game.dll sha256", hashlib.sha256(raw).hexdigest() == GAME_DLL_SHA256)
    pe = struct.unpack_from("<I", raw, 0x3C)[0]
    nsec = struct.unpack_from("<H", raw, pe + 6)[0]
    opt = struct.unpack_from("<H", raw, pe + 20)[0]
    secs = []
    for i in range(nsec):
        off = pe + 24 + opt + i * 40
        vsize, va, rsize, roff = struct.unpack_from("<IIII", raw, off + 8)
        secs.append((va, max(vsize, rsize), roff))

    def va2off(va):
        rva = va - 0x6F000000
        for sva, sz, roff in secs:
            if sva <= rva < sva + sz:
                return roff + (rva - sva)
        raise ValueError(hex(va))

    ct = raw[va2off(0x6F9563F0):va2off(0x6F9563F0) + 256]
    sb = raw[va2off(0x6F956210):va2off(0x6F956210) + 480]
    return ct, sb


def fold_digits(ct, s26):
    buf = [0] * 52
    state = 0x21
    for i in range(26):
        p1 = (state + 0x7B5) % 52
        p2 = (p1 + 0x7B5) % 52
        state = p2
        v = ct[s26[i]]
        buf[p1] = v // 5
        buf[p2] = v % 5
    return buf


def mul_add(bn, mul, add):
    carry = add
    for k in (3, 2, 1, 0):
        prod = bn[k] * mul + carry
        bn[k] = prod & 0xFFFFFFFF
        carry = prod >> 32
    return carry


def nib(bn, i):
    return (bn[3 - (i >> 3)] >> ((i & 7) * 4)) & 0xF


def put_nib(bn, i, v):
    w = 3 - (i >> 3)
    sh = (i & 7) * 4
    bn[w] = (bn[w] & ~(0xF << sh)) | ((v & 0xF) << sh)


def sbox_pass(sb, bn):
    for row in range(29, -1, -1):
        s = sb[row * 16:(row + 1) * 16]
        k = row
        v = nib(bn, k)
        if k < 29:
            j = 29
            while True:
                v = s[nib(bn, j) ^ s[v]]
                j -= 1
                if j <= k:
                    break
        j = k - 1
        while j >= 0:
            v = s[nib(bn, j) ^ s[v]]
            j -= 1
        put_nib(bn, k, s[v])


def bit_get(bn, b):
    return (bn[3 - (b >> 5)] >> (b & 31)) & 1


def bit_put(bn, b, val):
    w = 3 - (b >> 5)
    sh = b & 31
    bn[w] = (bn[w] & ~(1 << sh)) | ((val & 1) << sh)


def permute(bn):
    shadow = list(bn)
    src = 0
    for t in range(120):
        bit_put(bn, t, bit_get(shadow, src))
        src += 11
        if src >= 120:
            src -= 120


def fold(sb, ct, s26):
    digits = fold_digits(ct, s26)
    bn = [0, 0, 0, 0]
    for j in range(51, -1, -1):
        mul_add(bn, 5, digits[j])
    sbox_pass(sb, bn)
    permute(bn)
    private = struct.pack("<HII", bn[1] & 0xFFFF, bn[2], bn[3])
    return digits, bn[0] >> 10, ((bn[0] & 0x3FF) << 16) | (bn[1] >> 16), private


def main():
    asm = load_asm()
    ct, sb = load_tables()

    # ---- asm presence anchors ----
    a = asm.get("0x6f054450", "")
    check("450 chain seed 0x21", "0x21" in a)
    check("450 addend 0x7b5", "0x7b5" in a)
    check("450 mod 0x34 (52 cells)", "0x34" in a)
    check("450 char table VA", "0x6f9563f0" in a)
    check("450 signed div 5", "IDIV" in a and "0x5" in a)
    check("450 26 chars loop", "0x1a" in a)

    m = asm.get("0x6f0544c0", "")
    check("4c0 4 words", "0x4" in m)
    check("4c0 ret 0xc (3 stack args)", "RET 0xc" in m)

    s = asm.get("0x6f054770", "")
    check("770 sbox VA", "0x6f956210" in s)
    check("770 row base 0x1d0", "0x1d0" in s)
    check("770 row stride 0x10", "0x10" in s)
    check("770 30 rows (0x1d seed)", "0x1d" in s)
    check("770 nibble mask 0xf", "0xf" in s)

    p = asm.get("0x6f054500", "")
    check("500 MOVDQU snapshot", "MOVDQU" in p)
    check("500 step 0xb", "0xb" in p)
    check("500 domain 0x78", "0x78" in p)
    check("500 cookie xor ebp", "0x6fb6a774" in p)

    # ---- table anchors ----
    check("chartable sha256", hashlib.sha256(ct).hexdigest() == CHARTABLE_SHA256)
    check("sbox sha256", hashlib.sha256(sb).hexdigest() == SBOX_SHA256)
    check("sbox 30 rows all permutations",
          all(sorted(sb[k * 16:(k + 1) * 16]) == list(range(16)) for k in range(30)))
    valid = [v for v in ct if v <= 24]
    check("chartable 44 valid slots (6 digits+19 letters x2)", len(valid) == 44)
    check("chartable invalid all 0xff", all(v == 255 for v in ct if v > 24))

    # ---- digit chain bijection ----
    seen = [False] * 52
    state = 0x21
    for _ in range(26):
        p1 = (state + 0x7B5) % 52
        p2 = (p1 + 0x7B5) % 52
        state = p2
        check_dup = not (seen[p1] or seen[p2])
        if not check_dup:
            break
        seen[p1] = seen[p2] = True
    check("digit positions cover 52 cells bijectively", all(seen))

    # ---- end-to-end pinned ----
    lines = []
    A = lines.append
    for name, key in (("gid", GID_KEY), ("exp", EXP_KEY)):
        digits, prod, pub, priv = fold(sb, ct, key)
        digstr = "".join(str(d) for d in digits)
        ep, epu, epr = PINNED[name]
        check("%s digits pinned" % name, digstr == PINNED_DIGITS[name])
        check("%s digits base-5 domain" % name, all(d <= 4 for d in digits))
        check("%s product pinned" % name, prod == ep)
        check("%s public pinned" % name, pub == epu)
        check("%s private pinned" % name, priv.hex() == epr)
        # bignum identity before sbox/permute
        bn = [0, 0, 0, 0]
        for j in range(51, -1, -1):
            mul_add(bn, 5, digits[j])
        expect = sum(d * 5 ** j for j, d in enumerate(digits))
        got = bn[0] * 2 ** 96 + bn[1] * 2 ** 64 + bn[2] * 2 ** 32 + bn[3]
        check("%s bignum identity" % name, got == expect)
        A("%s: digits=%s" % (name, digstr))
        A("%s: product=0x%08x public=0x%08x private=%s" % (name, prod, pub, priv.hex()))

    # ---- permute bijection ----
    orig = [0x01234567, 0x89ABCDEF, 0xFEDCBA98, 0x76543210]
    bn = list(orig)
    permute(bn)
    back = [0, 0, 0, 0]
    for t in range(120):
        bit_put(back, (11 * t) % 120, bit_get(bn, t))
    check("permute bijection (low 120 bits)",
          back == [orig[0] & 0xFFFFFF, orig[1], orig[2], orig[3]])

    A("")
    A("chain: FUN_6f054450 digits -> 4c0 mul5-add -> 770 sbox -> 500 permute")
    A("driver: product=w0>>10 public=(w0&0x3ff)<<16|w1>>16 private=w1lo16+w2+w3")
    A("tables: chartable sha256=%s" % CHARTABLE_SHA256[:16] + "...")
    A("        sbox      sha256=%s" % SBOX_SHA256[:16] + "...")
    A("consumer: CheckRevision domain (TR-NET dead-code island; not wired)")
    A("")
    A("asserts: PASS %d / FAIL %d" % (len(PASS), len(FAIL)))
    if FAIL:
        A("FAILED:")
        for f in FAIL:
            A("  - %s" % f)
    text_out = "\n".join(lines) + "\n"
    open(SUMM, "w", encoding="utf-8", newline="\n").write(text_out)
    print("PASS %d FAIL %d sha256=%s" % (
        len(PASS), len(FAIL), hashlib.sha256(text_out.encode("utf-8")).hexdigest()))
    return 1 if FAIL else 0


if __name__ == "__main__":
    sys.exit(main())
