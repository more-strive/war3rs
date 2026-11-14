# E-0232 面B/面C 零桥探针——闸门记录源定案（font\font.* 混淆存储）+ Storm!279 体。
#
# 依赖：parse_e0033_imports.Pe（PE 导入/导出）、probe_e0180_gamemain_storm.linear/bytes_at
# （Storm 侧线性解码器，E-0048 桩同源）。MPQ 哈希查找类自 probe_e0127_loadsrc.py 逐字内联
# （该文件 import 即全量重跑，无 __main__ 守卫；算法出处=E-0006 转录，注记在此）。
# 运行：python -I probe_e0232_recordsrc.py（双跑 sha256 一致为过）。
# 面B 输入事实（桥 raw out-20261114083902-e0232a-recordsrc-m2al.json 汇编级）：
#   FUN_6f313340 四段读取名=ECX 常量 0x6f987fe4/0x6f987ff4/0x6f988004/0x6f988014；
#   FUN_6f314e50=srand(0x150b)+rand 低字节填 0x14 缓冲（IAT 直调 0x6f94e398/0x6f94e414）；
#   FUN_6f3134d0 = thunk 0x6f12069a(279) 读文件 → FUN_6f313310(6f314ec0 解码+定长) →
#   thunk 0x6f120634(501) 拷出 → 0x6f7716ba 清零 → thunk 0x6f1206a6(280) 卸载；
#   标记比对 = thunk 0x6f12070c(508 strncmp) vs 0x6f988024 "sgubon"。
import hashlib
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import struct  # noqa: E402

from parse_e0033_imports import Pe  # noqa: E402
from probe_e0180_gamemain_storm import bytes_at, linear  # noqa: E402

MASK = 0xFFFFFFFF


class Crypt:  # ← 自 probe_e0127_loadsrc.py 逐字内联（E-0006 算法转录）
    def __init__(self):
        self.table = [0] * 0x500
        v = 0x100001
        for i in range(0x100):
            v = (v * 125 + 3) % 0x2AAAAB
            v2 = (v * 125 + 3) % 0x2AAAAB
            self.table[i + 0x000] = ((v << 16) | (v2 & 0xFFFF)) & MASK
            v3 = (v2 * 125 + 3) % 0x2AAAAB
            v4 = (v3 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x100] = ((v3 << 16) | (v4 & 0xFFFF)) & MASK
            v5 = (v4 * 125 + 3) % 0x2AAAAB
            v6 = (v5 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x200] = ((v5 << 16) | (v6 & 0xFFFF)) & MASK
            v7 = (v6 * 125 + 3) % 0x2AAAAB
            v8 = (v7 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x300] = ((v7 << 16) | (v8 & 0xFFFF)) & MASK
            v9 = (v8 * 125 + 3) % 0x2AAAAB
            v10 = (v9 * 125 + 3) % 0x2AAAAB
            self.table[i + 0x400] = ((v9 << 16) | (v10 & 0xFFFF)) & MASK
            v = v10

    def hash_string(self, s, typ):
        s1, s2 = 0x7FED7FED, 0xEEEEEEEE
        for ch in s:
            if ch == 0:
                break
            c = ch
            if ord("a") <= c <= ord("z"):
                c -= 0x20
            s1 = ((s1 + s2) ^ self.table[typ * 0x100 + c]) & MASK
            s2 = (c + s1 + s2 * 33 + 3) & MASK
        return s1

    def decrypt(self, data, key):
        ch = 0xEEEEEEEE
        for i in range(len(data) >> 2):
            ch = (ch + self.table[0x400 + (key & 0xFF)]) & MASK
            d = struct.unpack_from("<I", data, i * 4)[0]
            d = (d ^ ((ch + key) & MASK)) & MASK
            struct.pack_into("<I", data, i * 4, d)
            ch = (ch * 33 + 3 + d) & MASK
            key = ((key >> 11) | (((~key & MASK) << 21) + 0x11111111) & MASK) & MASK
        return data


class Mpq:  # ← 自 probe_e0127_loadsrc.py 逐字内联
    def __init__(self, path):
        from pathlib import Path as _P
        self.blob = _P(path).read_bytes()
        magic, hs, asz, ver, shift, hpos, bpos, hn, bc = struct.unpack_from(
            "<4sIIHHIIII", self.blob, 0)
        assert magic == b"MPQ\x1a"
        self.asz, self.hn, self.bc = asz, hn, bc
        c = Crypt()
        hb = bytearray(self.blob[hpos:hpos + hn * 16])
        c.decrypt(hb, c.hash_string(b"(hash table)", 3))
        bb = bytearray(self.blob[bpos:bpos + bc * 16])
        c.decrypt(bb, c.hash_string(b"(block table)", 3))
        self.c, self.hb, self.bb = c, hb, bb

    def find(self, name):
        nb = name.encode("ascii")
        n1 = self.c.hash_string(nb, 1)
        n2 = self.c.hash_string(nb, 2)
        idx = self.c.hash_string(nb, 0) & (self.hn - 1)
        start = idx
        while True:
            e1, e2, lp, bi = struct.unpack_from("<4I", self.hb, idx * 16)
            if bi == 0xFFFFFFFF:
                return None
            if e1 == n1 and e2 == n2 and bi != 0xFFFFFFFE:
                off, sz4, sz8, fl = struct.unpack_from("<4I", self.bb, bi * 16)
                return dict(slot=idx, block=bi, off=off, sz4=sz4, sz8=sz8,
                            flags=fl, locale=lp)
            idx = (idx + 1) & (self.hn - 1)
            if idx == start:
                return None

    def raw(self, blk, n):
        return self.blob[blk["off"]:blk["off"] + n]

CORPUS = HERE.resolve().parents[1] / "testdata" / "WarcraftIIIFrozenThrone"
OUT = HERE.parent / "summaries" / "e0232-recordsrc.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

LINES = []
PASS = 0


def check(cond, msg):
    global PASS
    if not cond:
        raise SystemExit(f"FAIL: {msg}")
    PASS += 1


def sec(t):
    LINES.append("")
    LINES.append(t)


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def main():
    game_p = CORPUS / "Game.dll"
    storm_p = CORPUS / "Storm.dll"
    msvcr_p = CORPUS / "msvcr120.dll"
    check(sha(game_p) == GAME_SHA, "Game.dll 哈希")
    check(sha(storm_p) == STORM_SHA, "Storm.dll 哈希")
    msvcr_sha = sha(msvcr_p)
    LINES.append("# E-0232 面B/面C 记录源与 Storm!279 零桥探针（确定性重生成）")
    LINES.append(f"Game.dll sha256={GAME_SHA}")
    LINES.append(f"Storm.dll sha256={STORM_SHA}")
    LINES.append(f"msvcr120.dll sha256={msvcr_sha}（伴生运行时，首登）")

    game = Pe(str(game_p))
    storm = Pe(str(storm_p))

    # ---- ① 六个 import thunk → Storm 序号 + Game.dll 直调 IAT（srand/rand） ----
    sec("## ① 调用带 thunk/IAT 归属（Game.dll 导入表直读）")
    iat = {}
    for dll, funcs in game.imports():
        for kind, key, slot_va in funcs:
            iat[slot_va] = f"{dll}!{'#' + str(key) if kind == 'ord' else key}"
    thunks = [0x6F1205CE, 0x6F120634, 0x6F12069A, 0x6F1206A6, 0x6F1206DC, 0x6F12070C]
    resolved = {}
    for t in thunks:
        off = game.off(t - game.image_base)
        b6 = game.data[off:off + 6]
        check(b6[:2] == b"\xff\x25", f"thunk {t:#x} 形态 FF25")
        slot = game.image_base + t - 0x6F000000  # 仅助记；真实槽在下行
        slot = struct.unpack_from("<I", b6, 2)[0]
        name = iat.get(slot)
        check(name is not None, f"IAT {slot:#x} 落 Game.dll 导入面")
        resolved[t] = name
        LINES.append(f"thunk {t:#x} -> IAT {slot:#x} = {name}")
    for direct in (0x6F94E398, 0x6F94E414):
        name = iat.get(direct)
        check(name is not None, f"IAT {direct:#x} 落导入面")
        LINES.append(f"IAT 直调 {direct:#x} = {name}")
        resolved[direct] = name
    check(resolved[0x6F12069A].endswith("#279"), "0x6f12069a=Storm!279")
    check(resolved[0x6F1206A6].endswith("#280"), "0x6f1206a6=Storm!280")
    check(resolved[0x6F120634].endswith("#501"), "0x6f120634=Storm!501")
    check(resolved[0x6F1205CE].endswith("#403"), "0x6f1205ce=Storm!403")
    check(resolved[0x6F12070C].endswith("#508"), "0x6f12070c=Storm!508")
    check("srand" in resolved[0x6F94E398], "IAT 0x6f94e398=srand")
    check(resolved[0x6F94E414] == "MSVCR120.dll!rand", "IAT 0x6f94e414=rand")
    LINES.append("（#279/#280/#501/#403/#508 与桥汇编调用站一一对应；#508=E-0058 已解")
    LINES.append(" strncmp 包装、#280=E-0058 已解 unload、#501=串拷贝（E-0033）、#403=释放）")

    # ---- ② 四个名字常量 + 标记串 + 期望/阈值/档名表 ----
    sec("## ② 记录源名字常量与数据表（Game.dll 直读）")
    names = {}
    for va in (0x6F987FE4, 0x6F987FF4, 0x6F988004, 0x6F988014, 0x6F988024):
        s = game.cstr(va - game.image_base)
        names[va] = s
        LINES.append(f"{va:#x}: {s!r}")
    check(names[0x6F987FE4] == "font\\font.gid", "名字1=font\\font.gid")
    check(names[0x6F987FF4] == "font\\font.exp", "名字2=font\\font.exp")
    check(names[0x6F988004] == "font\\font.clh", "名字3=font\\font.clh")
    check(names[0x6F988014] == "font\\font.ccd", "名字4=font\\font.ccd")
    check(names[0x6F988024] == "sgubon", "标记=sgubon")
    exp = [game.u32(0x6FB592D8 - game.image_base + 4 * i) for i in range(6)]
    thr = [game.u32(0x6FB592C8 - game.image_base + 4 * i) for i in range(2)]
    p0 = game.u32(0x6FB592D0 - game.image_base)
    p1 = game.u32(0x6FB592D0 - game.image_base + 4)
    a0 = game.cstr(p0 - game.image_base)
    a1 = game.cstr(p1 - game.image_base)
    LINES.append(f"期望表 0x6fb592d8 = {[hex(v) for v in exp]}")
    LINES.append(f"阈值表 0x6fb592c8 = {thr}")
    LINES.append(f"档名表 0x6fb592d0 = [{a0!r}, {a1!r}]")
    check(exp == [0xE, 0xF, 0x10, 0x12, 0x13, 0x0], "期望表=E-0132 登记值")
    check(thr == [1, 2], "阈值表=[1,2]")
    check(a0 == "War3.mpq" and a1 == "War3X.mpq", "档名表=War3/War3X")

    # ---- ③ msvcr120 rand 体钉定 + srand(0x150b) 密钥流推导 ----
    sec("## ③ msvcr120.dll rand 体钉定与 srand(0x150b) 密钥流")
    msvcr = Pe(str(msvcr_p))
    ex = msvcr.exports()
    by_name = {nm: rv for rv, nm in ex["table"].values() if nm}
    check("rand" in by_name and "srand" in by_name, "msvcr120 导出 srand/rand")
    LINES.append(f"srand RVA={by_name['srand']:#x} rand RVA={by_name['rand']:#x}")
    rand_rva = by_name["rand"]
    body = msvcr.data[msvcr.off(rand_rva):msvcr.off(rand_rva) + 0x20]
    LINES.append(f"rand 体 32B: {body.hex(' ')}")
    check(body.find(bytes.fromhex("fd430300")) >= 0, "rand imul ...,0x343fd")
    check(body.find(bytes.fromhex("81c1c39e2600")) >= 0, "rand add ecx,0x269ec3")
    check(body.find(bytes.fromhex("c1e910")) >= 0, "rand shr ecx,0x10")
    check(body.find(bytes.fromhex("81e1ff7f0000")) >= 0, "rand and ecx,0x7fff")
    LINES.append("rand 体形态：call ptd 获取器 → imul ecx,[ptd+0x14],0x343fd → add ecx,0x269ec3")
    LINES.append("→ mov [ptd+0x14],ecx → shr ecx,0x10 → and ecx,0x7fff → ret eax"
                 "（holdrand=每线程 ptd+0x14；LCG 字节级钉定，非引用公开源）")
    h = 0x150B
    key = []
    while len(key) < 0x13:
        h = (h * 0x343FD + 0x269EC3) & 0xFFFFFFFF
        b = ((h >> 16) & 0x7FFF) & 0xFF
        if b != 0:
            key.append(b)
    key.append(0)
    LINES.append(f"srand(0x150b) 密钥流（FUN_6f314e50 产出 0x14B，含尾 NUL）= "
                 + bytes(key).hex(" "))
    check(len(key) == 0x14, "密钥长 0x14")
    LINES.append("（FUN_6f314e50：AL=0 字节丢弃、填满 0x13 有效字节后 buf[0x13]=0；"
                 "解码器本体 FUN_6f314ec0 未转录，密钥流为解码输入侧定案）")

    # ---- ④ 四 MPQ 在档性 + 块元数据 + 内容头部摘录 ----
    sec("## ④ font\\font.* 四档 MPQ 在档性（E-0006 哈希直查）")
    targets = ["font\\font.gid", "font\\font.exp", "font\\font.clh", "font\\font.ccd"]
    for arc in ("war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"):
        m = Mpq(str(CORPUS / arc))
        for nm in targets:
            blk = m.find(nm)
            if blk is None:
                LINES.append(f"{arc}: {nm} MISS")
                continue
            LINES.append(
                f"{arc}: {nm} slot={blk['slot']} block={blk['block']} "
                f"off={blk['off']:#x} sz4={blk['sz4']} sz8={blk['sz8']} "
                f"flags={blk['flags']:#x} locale={blk['locale']:#x}")
            raw = m.raw(blk, min(blk["sz4"], 0x30))
            LINES.append(f"   头部摘录 {len(raw)}B: {raw.hex(' ')}")
    fdir = CORPUS / "font"
    LINES.append(f"安装根 font\\ 目录存在={fdir.exists()}")

    # ---- ⑤ Storm!279 体（面C，E-0049 未决①） ----
    sec("## ⑤ Storm!279 体零桥解码（面C，E-0049 未决①）")
    sex = storm.exports()
    ent = sex["table"].get(279)
    check(ent is not None, "Storm!279 在导出表")
    rva279 = ent[0]
    stv, sraddr, srsize = storm.text_span()
    sblob = storm.data[sraddr:sraddr + srsize]
    LINES.append(f"Storm!279 RVA={rva279:#x} VA={storm.image_base + rva279:#x}（序号基 {sex['base']}）")
    code = bytes_at(storm, rva279, 0xC0)
    LINES.append(f"体头 0x40B: {code[:0x40].hex(' ')}")
    seq = linear(storm, sblob, stv, rva279, rva279 + 0xA0, 70)
    LINES.append("线性解码（E-0048 共享解码器口径）：")
    for va, m, a in seq:
        LINES.append(f"  {storm.image_base + va:#x}  {m} {a}")
    LINES.append("")
    LINES.append(f"PASS={PASS}")
    LINES.append("（双跑 sha256 一致为验收；本探针只登记事实，语义结论见 e0232.md）")
    OUT.write_text("\n".join(LINES) + "\n", encoding="utf-8", newline="\n")
    print(f"PASS={PASS} -> {OUT}")


if __name__ == "__main__":
    main()
