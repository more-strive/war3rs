# mirror_e0296_extractor.py v1 — E-0296 提取器 python 镜像（w31 判读刀）
# 语料键 outA 门值计算与中间值 oracle 源（glue_bngate_e0296 测试锚的推导记录：
# post-bignum/GF/洗牌 4 肢中间值均自本镜像=e0296b raw 表字节直算）。
# （转录逻辑与 glue/bngate.rs 同源：asm 级钉定 FUN_6f0545c0/450/4c0/770/500）
import json
import struct

RAW_GF = r"D:\code\GameCode\war3rs-w31\evidence\raw\out-20261119073408-e0296b-keytables-p1v8.json"
d = json.load(open(RAW_GF, encoding="utf-8"))
res = d["results"][2]["result"]
j = json.loads(res["content"][0]["text"])
nr = j["normalized_result"]
if isinstance(nr, str):
    nr = json.loads(nr)
hx = None
def walk(o):
    global hx
    if isinstance(o, dict):
        if "bytes_hex" in o:
            hx = o["bytes_hex"]
            return
        for v in o.values():
            walk(v)
    elif isinstance(o, list):
        for v in o:
            walk(v)
walk(nr)
GF = bytes.fromhex(hx)
assert len(GF) >= 0x2d0

UP = b"246789BCDEFGHJKMNPRTVWXYZ"
VT = [0xFF] * 256
for i, ch in enumerate(UP):
    VT[ch] = i
    VT[ch + 32] = i

def digitize(key: bytes):
    out = [0] * 52
    pos = 0x21
    for i in range(26):
        p1 = (pos + 0x7B5) % 0x34
        p2 = (p1 + 0x7B5) % 0x34
        pos = p2
        v = VT[key[i]]
        out[p1] = v // 5
        out[p2] = v % 5
    return out

def mul_add(acc, digit):
    carry = digit
    for i in (3, 2, 1, 0):
        v = acc[i] * 5 + carry
        acc[i] = v & 0xFFFFFFFF
        carry = v >> 32

def nib(acc, i):
    return (acc[3 - (i >> 3)] >> ((i & 7) << 2)) & 0xF

def gf_reduce(acc):
    i = 0x1D
    sub = 0x1D0
    while sub >= 0:
        dpos = 3 - (i >> 3)
        sh = (i & 7) << 2
        cur = (acc[dpos] >> sh) & 0xF
        if i < 0x1D:
            j = 0x1D
            while True:
                a = GF[sub + (cur & 0xFF)]
                t = (nib(acc, j) ^ a) & 0xFF
                cur = GF[sub + t]
                j -= 1
                if not (i < j):
                    break
        i -= 1
        j = i
        while j >= 0:
            a = GF[sub + (cur & 0xFF)]
            t = (nib(acc, j) ^ a) & 0xFF
            cur = GF[sub + t]
            j -= 1
        v = GF[sub + (cur & 0xFF)] & 0xF
        acc[dpos] = (acc[dpos] & ~(0xF << sh) & 0xFFFFFFFF) | (v << sh)
        sub -= 0x10

def shuffle(win):
    cp = list(win)
    src = 0
    for dst in range(0x78):
        bit = (cp[3 - (src >> 5)] >> (src & 0x1F)) & 1
        d = 3 - (dst >> 5)
        m = 1 << (dst & 0x1F)
        win[d] = (win[d] & (~m & 0xFFFFFFFF)) | (bit << (dst & 0x1F))
        src += 0xB
        if src >= 0x78:
            src -= 0x78
    return win

def extract(key: bytes):
    digits = digitize(key)
    acc = [0, 0, 0, 0]
    for i in range(51, -1, -1):
        mul_add(acc, digits[i])
    top_pre = acc[0]
    gf_reduce(acc)
    gf_top = acc[0]
    shuffle(acc)
    out_a = acc[0] >> 10
    out_b = ((acc[0] & 0x3FF) << 16) | (acc[1] >> 16)
    return out_a, out_b, top_pre, gf_top, acc

EXP = b"X9K79PWXRK7YDPGTP84K24VGCD"
GID = b"444NJRRBRXVXE9G6TFCFMW68ZK"
for name, key in (("exp(rec2)", EXP), ("gid(rec1)", GID)):
    out_a, out_b, top_pre, gf_top, acc = extract(key)
    print(f"{name}: outA=0x{out_a:04x} ({out_a})  outB=0x{out_b:08x}")
    print(f"   acc 顶肢: 大数后=0x{top_pre:08x} GF 后=0x{gf_top:08x} 洗牌后=0x{acc[0]:08x}")
    print(f"   门判定（outA==0x13）: {out_a == 0x13}")
