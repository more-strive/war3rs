# probe_e0333n_hud_present_ev2.py -- HUD-PRESENT-EV2（battle R339，2026-12-14）
# 纯静态零桥 PE/字节钉 + MPQ FDF 覆盖链直读探针（对合 REA ev60-a/b/c/d 四 raw 90 调用）
# 用法: python -I evidence/parsers/probe_e0333n_hud_present_ev2.py [--write | --check]
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL_PATH = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
CORPUS_DIR = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")
OUT_PATH = os.path.join(REPO, "evidence", "summaries", "e0333n-hud-present-ev2.txt")
DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq
import probe_e22c_explode as ex

data = open(DLL_PATH, "rb").read()
actual_sha = hashlib.sha256(data).hexdigest()

# Parse PE sections
pe_off = struct.unpack_from("<I", data, 0x3C)[0]
n_sec = struct.unpack_from("<H", data, pe_off + 6)[0]
opt_sz = struct.unpack_from("<H", data, pe_off + 20)[0]
img_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
sec_tbl = pe_off + 24 + opt_sz
SECS = []
for i in range(n_sec):
    s = sec_tbl + i * 40
    nm = data[s : s + 8].rstrip(b"\x00").decode("ascii", "replace")
    vsz, vaddr, rsz, rptr = struct.unpack_from("<4I", data, s + 8)
    SECS.append((nm, img_base + vaddr, vsz, rptr, rsz))


def va2off(va):
    for nm, sva, vsz, rptr, rsz in SECS:
        if sva <= va < sva + min(vsz, rsz):
            return rptr + (va - sva)
    return None


def rbytes(va, n):
    o = va2off(va)
    return None if o is None else data[o : o + n]


def ru32(va):
    b = rbytes(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<I", b, 0)[0]


def rf32(va):
    b = rbytes(va, 4)
    return None if b is None or len(b) < 4 else struct.unpack_from("<f", b, 0)[0]


def rcstr(va, maxl=160):
    o = va2off(va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + maxl)
    if end < 0:
        end = o + maxl
    return data[o:end].decode("ascii", "replace")


def rtti_name(vt_va):
    col = ru32(vt_va - 4)
    if not col or va2off(col) is None:
        return None
    td = ru32(col + 12)
    if not td or va2off(td) is None:
        return None
    return rcstr(td + 8)


def scan_e8_in(lo, hi, target=None):
    o0 = va2off(lo)
    o1 = va2off(hi)
    chunk = data[o0:o1]
    res = []
    for i in range(len(chunk) - 5):
        if chunk[i] == 0xE8:
            rel = struct.unpack_from("<i", chunk, i + 1)[0]
            dst = (lo + i + 5 + rel) & 0xFFFFFFFF
            if target is None or dst == target:
                res.append((lo + i, dst))
    return res


def scan_e8_all(target):
    res = []
    for nm, sva, vsz, rptr, rsz in SECS:
        if nm != ".text":
            continue
        chunk = data[rptr : rptr + rsz]
        for i in range(len(chunk) - 5):
            if chunk[i] == 0xE8:
                rel = struct.unpack_from("<i", chunk, i + 1)[0]
                if ((sva + i + 5 + rel) & 0xFFFFFFFF) == target:
                    res.append(sva + i)
    return res


def scan_dword_in(lo, hi, val):
    o0 = va2off(lo)
    o1 = va2off(hi)
    chunk = data[o0:o1]
    needle = struct.pack("<I", val)
    res = []
    pos = 0
    while True:
        idx = chunk.find(needle, pos)
        if idx < 0:
            break
        res.append(lo + idx)
        pos = idx + 1
    return res


def scan_dword_text(val):
    res = []
    needle = struct.pack("<I", val)
    for nm, sva, vsz, rptr, rsz in SECS:
        if nm != ".text":
            continue
        chunk = data[rptr : rptr + rsz]
        pos = 0
        while True:
            idx = chunk.find(needle, pos)
            if idx < 0:
                break
            res.append(sva + idx)
            pos = idx + 1
    return res


# MPQ explode reader (reusing E-0025/E-0040 tables)
def load_explode_tables():
    rawdir = os.path.join(REPO, "evidence", "raw")
    e6 = os.path.join(rawdir, "out-20261110033000-e6-explode2-h7nt.json")
    e22 = os.path.join(rawdir, "out-20261110045010-e22a-explode3-eive.json")
    return (
        ex.hex_of(e6, 4)[:0x40],
        ex.hex_of(e6, 5)[:0x40],
        ex.hex_of(e6, 6)[:0x10],
        ex.hex_of(e6, 7)[:0x20],
        ex.hex_of(e6, 8)[:0x10],
        ex.hex_of(e6, 8)[0x10:0x20],
        ex.hex_of(e6, 9)[:0x100],
        ex.hex_of(e22, 1)[:0x200],
    )


def base_name(name):
    p = name
    for sep in (":", "\\"):
        i = p.rfind(sep)
        if i >= 0:
            p = p[i + 1 :]
    return p


def read_mpq_entry(arc, name, tables):
    d = arc.read(name)
    if d is not None:
        return d
    bi = arc.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", arc.bb, bi * 16)
    sector = arc.sector
    n = (d8 + sector - 1) // sector
    key = arc.c.hash_string(base_name(name).encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    arc.f.seek(off)
    raw = bytearray(arc.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        arc.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    out = bytearray()
    for k in range(n):
        chunk = bytes(raw[table[k] : table[k + 1]])
        if fl & 0x10000:
            chunk = bytearray(chunk)
            arc.c.decrypt(chunk, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(chunk) == real:
            out += chunk
            continue
        if not chunk or chunk[0] != 0x08:
            return None
        dec = ex.Explode(tables, chunk[1:])
        dec.buf = chunk[3] if len(chunk) > 3 else 0
        dec.avail = 0
        plain = dec.decode()
        if len(plain) != real:
            return None
        out += plain
    return bytes(out) if len(out) == d8 else None


LINES = []
PASS = 0
FAIL = 0


def log(s=""):
    LINES.append(s)


def chk(cond, tag, msg):
    global PASS, FAIL
    if cond:
        PASS += 1
        LINES.append(f"[PASS] {tag} {msg}")
    else:
        FAIL += 1
        LINES.append(f"[FAIL] {tag} {msg}")


# ===== 0. Baseline =====
chk(actual_sha == DLL_SHA256, "0a", f"Game.dll sha256 = {actual_sha[:8]}…{actual_sha[-4:]}")
chk(sum(1 for s in SECS if s[0] == ".text") == 1, "0b", "PE .text 节恰 1")

# ===== A. Face A: CMinimap leftover + errata =====
log("\n=== A. 面 A 小地图绘制管线沿留（e0333 HUD-EV12） ===")
# A1: 0x6f387dfb inside FUN_6f387dd0 (~CMinimap), RTTI Ping string
chk(0x6f387dd0 <= 0x6f387dfb < 0x6f388053, "A1a", "0x6f387dfb 落于 FUN_6f387dd0 (~CMinimap 636B 析构体)")
chk(rbytes(0x6f387dfb, 6) == b"\xc7\x06" + struct.pack("<I", 0x6f99244c), "A1b", "0x6f387dfb 字节形 = C7 06 <0x6f99244c>")
ping_str = rcstr(0x6fb8df0c)
chk(ping_str == ".?AUPing@@", "A1c", f"0x6fb8df0c RTTI 串 = {ping_str}")
ping_refs_in_dtor = scan_dword_in(0x6f387dd0, 0x6f388053, 0x6fb8df0c)
chk(len(ping_refs_in_dtor) == 2, "A1d", f"~CMinimap 内 Ordinal_403 释放 .?AUPing@@ 恰 2 站 = {[hex(x) for x in ping_refs_in_dtor]}")

# A2: Subresource loaders + 7 texture keys
ext_tbl = rbytes(0x6fa53854, 10)
chk(ext_tbl == b".tga\x00.blp\x00", "A2a", f"扩展名试探表 DAT_6fa53854 10B = {ext_tbl!r}（先 .tga 后 .blp）")
chk(len(scan_e8_in(0x6f6fe6d0, 0x6f6fe849, 0x6f197450)) == 1, "A2b", "FUN_6f6fe6d0 调 FUN_6f197450（GPU 纹理句柄加载）")
chk(len(scan_e8_in(0x6f6fea00, 0x6f6feacc, 0x6f1978c0)) == 1, "A2c", "FUN_6f6fea00 调 FUN_6f1978c0（CPU 原始像素缓冲+宽高）")
sub_keys = [
    (0x6f992b6c, "MinimapHeroTexture", "+0x408"),
    (0x6f951d9c, "war3mapMap.tga", "+0x17c"),
    (0x6f992b80, "MinimapResourceTexture", "+0x180"),
    (0x6f992b98, "MinimapEntangledResourceTexture", "+0x184"),
    (0x6f992bb8, "MinimapHauntedResourceTexture", "+0x188"),
    (0x6f992bd8, "MinimapNeutralTexture", "+0x18c"),
    (0x6f992bf0, "MinimapCopTexture", "+0x190"),
]
for va, expect, slot in sub_keys:
    s = rcstr(va)
    refs = scan_dword_in(0x6f39a680, 0x6f39b7be, va)
    chk(s == expect and len(refs) >= 1, f"A2k-{slot}", f"{slot} 键串 0x{va:08x}={s!r} 在重建体引用 {[hex(x) for x in refs]}")

# A3: Second texture +0x580 (FUN_6f1974f0 HTEXTURE) & +0x5b4/+0x198 (FUN_6f0ca900 0x1cB)
chk(len(scan_e8_in(0x6f39a680, 0x6f39b7be, 0x6f1974f0)) == 1, "A3a", "重建体调 FUN_6f1974f0 建 +0x580 第二纹理（CTexTexture/HTEXTURE）")
chk(len(scan_e8_in(0x6f39a680, 0x6f39b7be, 0x6f0ca900)) == 2, "A3b", "重建体 2×调 FUN_6f0ca900 建 +0x5b4/+0x198 0x1cB 节点")
chk(len(scan_e8_in(0x6f3913b0, 0x6f391520, 0x6f197ab0)) == 6, "A3c", "FUN_6f3913b0 6×调 FUN_6f197ab0 释放六 CPU 像素槽 +0x17c..+0x190")
chk(len(scan_e8_in(0x6f3913b0, 0x6f391520, 0x6f04f1a0)) == 3, "A3d", "FUN_6f3913b0 3×调 FUN_6f04f1a0 释放三 GPU 纹理槽 +0x1cc/+0x408/+0x580")

# A4: Errata on HUD-EV11 A5 (0x6f0e38a0 calls 0x6f0e3890 at 0x6f0e38be, NOT 0x6f0e3882/6f0e3880)
e8_38a0 = scan_e8_in(0x6f0e38a0, 0x6f0e38c9)
chk(e8_38a0 == [(0x6f0e38be, 0x6f0e3890)], "A4a", f"勘正 HUD-EV11 A5：FUN_6f0e38a0 唯一 E8 = 0x6f0e38be→0x6f0e3890（非 0x6f0e38b1→0x6f0e3882）")
chk(rbytes(0x6f0e3890, 14)[:4] == b"\x52\x51\x8b\x0d" and rbytes(0x6f0e3890, 14)[-1:] == b"\xc3", "A4b", "FUN_6f0e3890 14B 标脏转调体与 E-0234/E-0300 在库逐字节对合")
chk(rbytes(0x6f0e3880, 7) == b"\x33\x00\x00\x5d\xc2\x04\x00", "A4c", "0x6f0e3880 实为 FUN_6f0e3870 内点（ret 4 尾段），非独立函数")

# A5: Press/Drag u,v fill sites in FUN_6f3a2e10 / FUN_6f3a2fa0
chk(ru32(0x6f99244c + 0x38) == 0x6f3a2e10, "A5a", "CMinimap vt[14](+0x38) 按下臂 = 0x6f3a2e10")
chk(ru32(0x6f99244c + 0x3c) == 0x6f3a30d0, "A5b", "CMinimap vt[15](+0x3c) 释放臂 = 0x6f3a30d0")
chk(ru32(0x6f99244c + 0x40) == 0x6f3a2fa0, "A5c", "CMinimap vt[16](+0x40) 拖拽臂 = 0x6f3a2fa0")
chk(scan_e8_in(0x6f3a2e10, 0x6f3a2f91, 0x6f383100) == [(0x6f3a2f18, 0x6f383100)], "A5d", "FUN_6f3a2e10 唯一 ClickEvent ctor 站 = 0x6f3a2f18")
for disp in (0x72c, 0x730, 0x738, 0x73c, 0x744, 0x748):
    chk(len(scan_dword_in(0x6f3a2e10, 0x6f3a2f91, disp)) >= 1, f"A5m-{hex(disp)}", f"FUN_6f3a2e10 读矩阵槽 M(+0x72c) 偏移 {hex(disp)}")
chk(len(scan_dword_in(0x6f3a2fa0, 0x6f3a30cf, 0x10065)) >= 1, "A5e", "FUN_6f3a2fa0 拖拽臂内联填事件码 0x10065")

# ===== B. Face B: CCommandButton leftover =====
log("\n=== B. 面 B 命令卡按钮呈现链沿留（e0335 增补二） ===")
# B1: vt+0x2dc = Cooldown remaining time
chk(ru32(0x6f9957ec + 0x2dc) == 0x6f3f71d0, "B1a", "CAbility::vt+0x2dc = 0x6f3f71d0 (基类默认返回 0.0f)")
chk(ru32(0x6f997dbc + 0x2dc) == 0x6f3f72b0, "B1b", "CAbilitySpell::vt+0x2dc = 0x6f3f72b0 (覆写：查 [+0x20]&0x200&&!&0x400→[+0xd0]->vt+0x18 冷却余时)")
chk(ru32(0x6f9addbc + 0x2dc) == 0x6f3f71d0, "B1c", "CAbilityAttack::vt+0x2dc 继承 0x6f3f71d0")
chk(ru32(0x6fa34fd8 + 0x2dc) == 0x6f3f71d0, "B1d", "CAbilityMove::vt+0x2dc 继承 0x6f3f71d0")
chk(len(scan_dword_in(0x6f3f71d0, 0x6f3f71e2, 0x6fbb81d4)) == 1, "B1e", "FUN_6f3f71d0 写 DAT_6fbb81d4 (0.0f)")
_bss_sec = None
for _nm, _sva, _vsz, _rptr, _rsz in SECS:
    if _sva <= 0x6fbb81d4 < _sva + _vsz:
        _bss_sec = (_nm, 0x6fbb81d4 >= _sva + _rsz)
chk(_bss_sec is not None and _bss_sec[1], "B1f", f"DAT_6fbb81d4 位于 {_bss_sec[0] if _bss_sec else '?'} 节无文件映像区（BSS 运行期零填充 = 0.0f）")
chk(len(scan_dword_in(0x6f3f72b0, 0x6f3f72ec, 0x200)) >= 1 and len(scan_dword_in(0x6f3f72b0, 0x6f3f72ec, 0x400)) >= 1, "B1g", "FUN_6f3f72b0 含 0x200/0x400 冷却激活旗测试")

# B2: CCommandButton vt[0..11] slot names + errata on vt[0]
cb_slots = [ru32(0x6f98f6a8 + i * 4) for i in range(13)]
expect_cb = [
    0x6f332030, 0x6f0bd240, 0x6f38a240, 0x6f0bd920,
    0x6f0bce10, 0x6f0b9fa0, 0x6f0bce40, 0x6f0bcdf0,
    0x6f0b9740, 0x6f0b9650, 0x6f0ba1a0, 0x6f0b9b40,
    0x6f3a2c90,
]
chk(cb_slots == expect_cb, "B2a", "CCommandButton vt[0..12] 13 槽逐 dword 对合")
chk(len(scan_e8_in(0x6f332030, 0x6f3320d1, 0x6f0b99c0)) == 1, "B2b", "勘正 HUD-EV11 B1：vt[0]=FUN_6f332030 调基 OnRect(0x6f0b99c0) 并按 2% 内缩存 +0x168/+0x178（非 Record 绑定入口）")
chk(len(scan_e8_in(0x6f38a240, 0x6f38a260, 0x6f3868e0)) == 1, "B2c", "vt[2]=FUN_6f38a240 为标量删除析构（调 FUN_6f3868e0）")

# B3: 4 helpers
chk(rbytes(0x6f3a7cb0, 10) is not None and len(scan_dword_in(0x6f3a7cb0, 0x6f3a7d0d, 0xffffffff)) == 0, "B3a", "FUN_6f3a7cb0 (93B) TSHashTable 8B 键查核体（含 -1 短符号比较 cmp [ecx+0x24],-1）")
chk(rbytes(0x6f3a7cb0, 12) == b"\x55\x8b\xec\x8b\xd1\x8b\x42\x24\x83\xf8\xff\x75", "B3b", "FUN_6f3a7cb0 头段 = 8B D1 8B 42 24 83 F8 FF (cmp eax,[edx+0x24],-1 短符号形)")

# B4: CCommandButton ctor + cooldown overlay + subframes + icon loader
chk(rbytes(0x6f37fe4c, 6) == b"\xc7\x06" + struct.pack("<I", 0x6f98f6a8), "B4a", "CCommandButton ctor FUN_6f37fe10 写 vt 0x6f98f6a8 @0x6f37fe4c")
chk(len(scan_dword_in(0x6f37fe10, 0x6f37ff20, 0x3d1ba5e3)) == 2, "B4b", "CCommandButton ctor 默认宽高 0x3d1ba5e3 (~0.038f) ×2")
chk(len(scan_dword_in(0x6f37fe10, 0x6f37ff20, 0x6d8)) == 1, "B4c", "CCommandButton ctor 分配 0x6d8B CCommandButtonData")
chk(len(scan_e8_in(0x6f3b5810, 0x6f3b5950, 0x6f3901d0)) == 1, "B4d", "冷却驱动 FUN_6f3b5810 懒调 FUN_6f3901d0 构冷却子帧")
chk(len(scan_dword_in(0x6f3b5810, 0x6f3b5950, 0x6f38fdd0)) == 1, "B4e", "FUN_6f3b5810 注册冷却进度回调 0x6f38fdd0")
chk(len(scan_e8_in(0x6f38fdd0, 0x6f38fe10, 0x6f398b30)) == 1 and len(scan_e8_in(0x6f38fdd0, 0x6f38fe10, 0x6f39a4c0)) == 1, "B4f", "冷却回调 FUN_6f38fdd0 调 FUN_6f398b30 读进度，归零调 FUN_6f39a4c0 隐藏")
chk(rcstr(0x6f990194) == "CommandButtonCooldown" and len(scan_dword_in(0x6f3901d0, 0x6f390306, 0x6f990194)) == 1, "B4g", "FUN_6f3901d0 载入模型键 'CommandButtonCooldown'")
chk(rcstr(0x6f990144) == "CommandButtonActiveHighlight" and len(scan_dword_in(0x6f38ffe0, 0x6f390098, 0x6f990144)) == 1, "B4h", "FUN_6f38ffe0 懒构 '+0x1b0' 高亮贴图 'CommandButtonActiveHighlight'")
chk(rcstr(0x6f9901ac) == "CommandButtonAutocast" and len(scan_dword_in(0x6f3900a0, 0x6f3901c8, 0x6f9901ac)) == 1, "B4i", "FUN_6f3900a0 懒构 '+0x1a8/+0x1ac' 自动施法模型 'CommandButtonAutocast'")
chk(rcstr(0x6f990164) == "CommandButtonNumberOverlay" and rcstr(0x6f990180) == "CommandButtonNumber", "B4j", "FUN_6f390420 懒构 '+0x194' 充能角标 'CommandButtonNumberOverlay'/'CommandButtonNumber'")
chk(rcstr(0x6f98b238) == "CommandButtonDisabledArtPath" and rcstr(0x6f98b258) == "%sDIS%s" and rcstr(0x6f98b228) == "DefaultButton", "B4k", "图标装载器 FUN_6f336dd0 键串完整（正常槽 0x15 + DIS 禁用槽 0x16 + DefaultButton 兜底）")
chk(len(scan_dword_in(0x6f336dd0, 0x6f336ef0, 0x6f98b238)) == 1 and len(scan_dword_in(0x6f336dd0, 0x6f336ef0, 0x6f98b258)) == 1, "B4l", "FUN_6f336dd0 体内直引 CommandButtonDisabledArtPath 与 %sDIS%s")

# B5: CSimpleGlueFrame vt+0x64/vt+0x68
chk(rtti_name(0x6f95ce64) == ".?AVCSimpleGlueFrame@@", "B5a", "CCommandButton[+0x1a0] 类 = .?AVCSimpleGlueFrame@@ (vt 0x6f95ce64)")
chk(ru32(0x6f95ce64 + 0x64) == 0x6f0c1870, "B5b", "CSimpleGlueFrame::vt+0x64 (slot25) = FUN_6f0c1870 (Hide → [+0x124]->vt+0xd0)")
chk(ru32(0x6f95ce64 + 0x68) == 0x6f0c1a00, "B5c", "CSimpleGlueFrame::vt+0x68 (slot26) = FUN_6f0c1a00 (Show → [+0x124]->vt+0xd4)")

# ===== C. Face C: UpperButtonBar + CSimpleButton + MPQ FDF =====
log("\n=== C. 面 C UpperButtonBar 状态贴图/文案写方/FDF 语料（e0209 增补二） ===")
# C1: Errata on e0209 C1 ([4]=6f0bce10 NOT 6f38a240; [2]=6f38b700; [9]=6f398340)
chk(ru32(0x6f98ef64 + 2 * 4) == 0x6f38b700, "C1a", "CUpperButtonBar 主表[2] = 0x6f38b700 (标量删除析构)")
chk(ru32(0x6f98ef64 + 3 * 4) == 0x6f0bd920, "C1b", "CUpperButtonBar 主表[3] = 0x6f0bd920 (矩形提交)")
chk(ru32(0x6f98ef64 + 4 * 4) == 0x6f0bce10, "C1c", "勘正 HUD-EV11 C1：主表[4] = 0x6f0bce10 (矩形 getter，非 0x6f38a240；0x6f38a240 属 CCommandButton[2])")
chk(ru32(0x6f98ef64 + 9 * 4) == 0x6f398340, "C1d", "CUpperButtonBar 主表[9] = 0x6f398340 (四子按钮装配 + KEY_CHAT/KEY_LOG 文案写方)")

# C2: FUN_6f398340 4 button names + KEY_CHAT/KEY_LOG
ub_strs = [
    (0x6f994c20, "UpperButtonBarMenuButton"),
    (0x6f994c3c, "UpperButtonBarAlliesButton"),
    (0x6f994c58, "UpperButtonBarQuestsButton"),
    (0x6f994c74, "UpperButtonBarChatButton"),
    (0x6f994c90, "KEY_CHAT"),
    (0x6f994c9c, "CHAT"),
    (0x6f994ca4, "KEY_LOG"),
    (0x6f994cac, "LOG"),
]
for va, expect in ub_strs:
    s = rcstr(va)
    refs = scan_dword_in(0x6f398340, 0x6f3984d6, va)
    chk(s == expect and len(refs) == 1, f"C2s-{expect}", f"FUN_6f398340 串 0x{va:08x}={s!r} 站 {[hex(x) for x in refs]}")
chk(len(scan_e8_in(0x6f398340, 0x6f3984d6, 0x6f0bb810)) == 4, "C2a", "FUN_6f398340 4×调 FUN_6f0bb810 绑定点击路由 0..3")
chk(len(scan_e8_in(0x6f398340, 0x6f3984d6, 0x6f0bb830)) == 4, "C2b", "FUN_6f398340 4×调 FUN_6f0bb830 绑定悬停路由 (4,5)")
chk(len(scan_e8_in(0x6f398340, 0x6f3984d6, 0x6f0bb4e0)) == 1, "C2c", "FUN_6f398340 初始禁用 Quests 按钮 (FUN_6f0bb4e0(0))")
chk(len(scan_e8_in(0x6f398340, 0x6f3984d6, 0x6f0bbc10)) == 2 and len(scan_e8_in(0x6f398340, 0x6f3984d6, 0x6f0bb9f0)) == 2 and len(scan_e8_in(0x6f398340, 0x6f3984d6, 0x6f0bb950)) == 1, "C2d", "FUN_6f398340 调 FUN_6f0bbc10/6f0bb9f0/6f0bb950 写 Normal/Highlight/Disabled 文案")

# C3: CSimpleButton state texture switching chain
chk(rtti_name(0x6f95c9a4) == ".?AVCSimpleButton@@", "C3a", "CSimpleButton vt 0x6f95c9a4 RTTI 闭环")
chk(ru32(0x6f95c9a4 + 20 * 4) == 0x6f0bb6c0 and ru32(0x6f95c9a4 + 21 * 4) == 0x6f0bb760, "C3b", "CSimpleButton vt[20/21] = 按下(0x6f0bb6c0)/释放(0x6f0bb760)")
chk(ru32(0x6f95c9a4 + 23 * 4) == 0x6f0bb5e0 and ru32(0x6f95c9a4 + 24 * 4) == 0x6f0bb650, "C3c", "CSimpleButton vt[23/24] = Hover 进入(0x6f0bb5e0)/离开(0x6f0bb650)")
chk(ru32(0x6f95c9a4 + 27 * 4) == 0x6f0bb560 and ru32(0x6f95c9a4 + 28 * 4) == 0x6f0bb860, "C3d", "CSimpleButton vt[27/28] = 触发点击事件(0x6f0bb560)/状态切换 SetState(0x6f0bb860)")
chk(len(scan_dword_in(0x6f0bb2a0, 0x6f0bb3a6, 0x3a83126f)) == 1 and len(scan_dword_in(0x6f0bb2a0, 0x6f0bb3a6, 0xba83126f)) == 1, "C3e", "CSimpleButton ctor 默认按下文案偏移 ±0.001f (0x3a83126f / 0xba83126f)")
chk(len(scan_dword_in(0x6f0bb860, 0x6f0bb900, 0x158)) >= 1 and len(scan_e8_in(0x6f0bb860, 0x6f0bb900, 0x6f0bbc40)) == 1, "C3f", "SetState FUN_6f0bb860 查三态贴图表 [+0x158 + state*4] 切 [+0x164] 并调 FUN_6f0bbc40 刷新文本态")

# C4: 7 helpers in CGameUI FUN_6f356ac0
chk(len(scan_e8_in(0x6f391780, 0x6f391808, 0x6f0b9570)) == 1, "C4a", "FUN_6f391780 (136B) 发 CControlTrackEvent 离焦通知")
chk(len(scan_e8_in(0x6f392060, 0x6f392180, 0x6f09cca0)) == 2, "C4b", "FUN_6f392060 (CChatEditBar 显隐) 双向调 FUN_6f09cca0")
chk(len(scan_e8_in(0x6f342ef0, 0x6f342f10, 0x6f343c00)) == 1, "C4c", "FUN_6f342ef0 查 [+0x24]!=0 调 FUN_6f343c00(0,0)")
chk(len(scan_e8_in(0x6f346a60, 0x6f346ae0, 0x6f346ae0)) == 10, "C4d", "FUN_6f346a60 调 10 次 FUN_6f346ae0(0..9) 清 10 路相机补间通道")
chk(len(scan_e8_in(0x6f356e50, 0x6f356f20, 0x6f356ac0)) == 1, "C4e", "FUN_6f356e50 (模态栈 pop) 弹栈后回调 FUN_6f356ac0(top, 0)")

# C5: MPQ direct read of UpperButtonBar.fdf & GlobalStrings.fdf
tables = load_explode_tables()
chain = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
fdf_src = None
fdf_bytes = None
for mpq_name in chain:
    arc = Mpq(os.path.join(CORPUS_DIR, mpq_name))
    b = read_mpq_entry(arc, r"UI\FrameDef\UI\UpperButtonBar.fdf", tables)
    arc.f.close()
    if b is not None:
        fdf_src = mpq_name
        fdf_bytes = b
        break
fdf_sha = hashlib.sha256(fdf_bytes).hexdigest() if fdf_bytes else ""
fdf_txt = fdf_bytes.decode("utf-8", errors="replace") if fdf_bytes else ""
chk(fdf_src == "War3Patch.mpq" and len(fdf_bytes) == 2916 and fdf_sha == "f185b4f4dc4d7eca1a732451c6fd85ced15fcfb32dd6bb700ad43adc765d3e1c", "C5a", f"MPQ 覆盖链 UpperButtonBar.fdf 生效={fdf_src} 2916B sha256={fdf_sha[:16]}…")
for kw in [
    "TexCoord 0.0, 0.6640625, 0.0, 0.171875,",
    "TexCoord 0.0, 0.6640625, 0.25, 0.421875,",
    "TexCoord 0.0, 0.6640625, 0.5, 0.671875,",
    "TexCoord 0.0, 0.6640625, 0.75, 0.921875,",
    'AlphaMode "ADD",',
    "ButtonPushedTextOffset 0.001 -0.001,",
    'NormalText "UpperButtonBarButtonTextTemplate" "KEY_QUESTS",',
    'NormalText "UpperButtonBarButtonTextTemplate" "KEY_MENU",',
    'NormalText "UpperButtonBarButtonTextTemplate" "KEY_ALLIES",',
    'NormalText "UpperButtonBarButtonTextTemplate" "KEY_CHAT",',
]:
    chk(kw in fdf_txt, "C5fdf", f"UpperButtonBar.fdf 含 {kw}")

gs_src = None
gs_bytes = None
for mpq_name in chain:
    arc = Mpq(os.path.join(CORPUS_DIR, mpq_name))
    b = read_mpq_entry(arc, r"UI\FrameDef\GlobalStrings.fdf", tables)
    arc.f.close()
    if b is not None:
        gs_src = mpq_name
        gs_bytes = b
        break
gs_sha = hashlib.sha256(gs_bytes).hexdigest() if gs_bytes else ""
gs_txt = gs_bytes.decode("utf-8", errors="replace") if gs_bytes else ""
chk(gs_src == "War3Patch.mpq" and len(gs_bytes) == 69972 and gs_sha == "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7", "C5g", f"GlobalStrings.fdf 生效={gs_src} 69972B sha256={gs_sha[:16]}…")
for k in ["KEY_QUESTS", "KEY_MENU", "KEY_ALLIES", "KEY_CHAT", "KEY_LOG"]:
    chk(k in gs_txt, f"C5gs-{k}", f"GlobalStrings.fdf 含键 {k}")

# ===== D. Face D: CStatBar world healthbar + RallyIndicator + COccupUI =====
log("\n=== D. 面 D 世界血条 CStatBar 定谳＋RallyIndicator 勘正＋COccupUI（e0264 增补七） ===")
# D1: CStatBar vt 0x6f98f52c
chk(rtti_name(0x6f98f52c) == ".?AVCStatBar@@", "D1a", "CStatBar vt 0x6f98f52c RTTI 闭环")
chk(ru32(0x6f98f52c + 2 * 4) == 0x6f38b310, "D1b", "CStatBar vt[2] = 0x6f38b310 (dtor)")
chk(ru32(0x6f98f52c + 13 * 4) == 0x6f3a49c0, "D1c", "CStatBar vt[13](+0x34) = 0x6f3a49c0 (每帧轮询更新体)")
chk(ru32(0x6f98f52c + 27 * 4) == 0x6f0bc2e0 and ru32(0x6f98f52c + 28 * 4) == 0x6f0bc080, "D1d", "CStatBar 继承 CSimpleStatusBar vt[27]=SetMinMaxValue / vt[28]=GetRatio")
chk(ru32(0x6f98f52c + 29 * 4) == 0x6f3bd490 and ru32(0x6f98f52c + 30 * 4) == 0x6f3be9a0 and ru32(0x6f98f52c + 31 * 4) == 0x6f3b06a0, "D1e", "CStatBar 扩展三槽 vt[29]=0x6f3bd490 / vt[30]=0x6f3be9a0 / vt[31]=0x6f3b06a0")

# D2: CStatBar ctor + 8 callers + world healthbar creation in FUN_6f374e60
chk(len(scan_e8_in(0x6f383f60, 0x6f384344, 0x6f0bbfa0)) == 1, "D2a", "CStatBar ctor FUN_6f383f60 调基构 CSimpleStatusBar::ctor (0x6f0bbfa0)")
chk(len(scan_dword_in(0x6f383f60, 0x6f384344, 0x6f98e328)) == 1, "D2b", "CStatBar ctor 查帧名指针表 0x6f98e328[type] (SimpleHpBarConsole/SimpleManaBarConsole 等 6 项)")
chk(len(scan_e8_in(0x6f383f60, 0x6f384344, 0x6f0bc130)) == 1, "D2c", "CStatBar ctor 调 FUN_6f0bc130(tex, 2) 挂填充纹理")
chk(len(scan_dword_in(0x6f383f60, 0x6f384344, 0x3e800000)) == 1, "D2d", "CStatBar ctor 设刷新周期 [+0x150]=0.25f (0x3e800000)")
statbar_callers = scan_e8_all(0x6f383f60)
chk(len(statbar_callers) == 8 and 0x6f374f2f in statbar_callers, "D2e", f"CStatBar ctor E8 callers 恰 8（含 0x6f374f2f∈FUN_6f374e60 世界头顶血条）= {[hex(x) for x in statbar_callers]}")
chk(len(scan_dword_in(0x6f374e60, 0x6f375150, 0x158)) >= 1 and len(scan_dword_in(0x6f374e60, 0x6f375150, 0x6f98da8c)) >= 1, "D2f", "FUN_6f374e60 (CPreselectUI.cpp:0xdd) 分配 0x158B CStatBar(type=5) 并按 0.0005f 缩放宽")

# D3: Per-frame update & 3-segment HP color formula
chk(len(scan_e8_in(0x6f3a49c0, 0x6f3a4a10, 0x6f0bc0c0)) == 1 and len(scan_dword_in(0x6f3a49c0, 0x6f3a4a10, 0x3e800000)) == 1, "D3a", "CStatBar::slot13 FUN_6f3a49c0 每帧调 FUN_6f0bc0c0 + 0.25s 倒计时归零调 vt+0x78")
chk(len(scan_e8_in(0x6f3bd490, 0x6f3bd694, 0x6f398ff0)) == 1 and len(scan_e8_in(0x6f3bd490, 0x6f3bd694, 0x6f399060)) == 1 and len(scan_e8_in(0x6f3bd490, 0x6f3bd694, 0x6f0bfa30)) == 1, "D3b", "CStatBar::slot29 FUN_6f3bd490 读生命比(6f398ff0)/法力比(6f399060) + 三段着色写 FUN_6f0bfa30 + 调 vt+0x6c SetMinMaxValue")
chk(len(scan_e8_in(0x6f3be9a0, 0x6f3beb72, 0x6f398ff0)) == 1 and len(scan_e8_in(0x6f3be9a0, 0x6f3beb72, 0x6f0bfa30)) == 1, "D3c", "CStatBar::slot30 FUN_6f3be9a0 单位支转 vt+0x74、非单位(建筑/可破坏物)支直算三段色并调 vt+0x6c")
chk(len(scan_e8_in(0x6f3a4540, 0x6f3a45a0, 0x6f0bc0c0)) == 1 and len(scan_e8_in(0x6f332270, 0x6f3322d0, 0x6f0bc0c0)) == 1, "D3d", "同族 0.25s 轮询体 FUN_6f3a4540 / FUN_6f332270 均调 FUN_6f0bc0c0 + vt+0x6c")

# D4: Errata on HUD-EV11 D3 ([+0x3b4/+0x3b8] = RallyIndicator, [+0x594/+0x598] = WaypointIndicator)
chk(rcstr(0x6fb8d7e0) == ".?AURallyIndicator@@", "D4a", "勘正 HUD-EV11 D3：0x6fb8d7e0 RTTI = '.?AURallyIndicator@@'（[+0x3b4/+0x3b8] 0x18B 步长数组＝集结点指示器，非血条/选圈）")
chk(rcstr(0x6fb8d800) == ".?AUWaypointIndicator@@", "D4b", "0x6fb8d800 RTTI = '.?AUWaypointIndicator@@'（[+0x594/+0x598] 0x1cB 步长数组＝路径点指示器）")
chk(len(scan_dword_in(0x6f360560, 0x6f3605d6, 0x6fb8d7e0)) == 1 and len(scan_dword_in(0x6f360560, 0x6f3605d6, 0x6fb8d800)) == 1, "D4c", "CWorldFrameWar3 析构带同时用两 RTTI 串释两数组（0x6f360568 / 0x6f3605c7）")

# D5: COccupUI 4 helpers + 3 pool callers + FUN_6f0bc130
chk(rtti_name(0x6f992fd8) == ".?AVCOccupUI@@" and len(scan_dword_in(0x6f383240, 0x6f3833b0, 0x6f992fd8)) == 1, "D5a", "FUN_6f383240 为 COccupUI ctor (写 vt 0x6f992fd8)")
chk(rcstr(0x6fb8dfb0) == ".?AV?$TRefCntPtr@VCConstructUI@@@@" and len(scan_dword_in(0x6f3a8990, 0x6f3a8b50, 0x6fb8dfb0)) >= 2, "D5b", "FUN_6f3a8990 为 TRefCntPtr<CConstructUI> 扩容体")
chk(rcstr(0x6fb8df40) == ".PAVCOccupUI@@" and len(scan_dword_in(0x6f3a85d0, 0x6f3a8660, 0x6fb8df40)) >= 2, "D5c", "FUN_6f3a85d0 为 COccupUI* 扩容体")
chk(len(scan_e8_in(0x6f3ad9e0, 0x6f3ada90, 0x6f3b1630)) == 1 and len(scan_e8_in(0x6f3b1d80, 0x6f3b1e20, 0x6f3b1630)) == 1 and len(scan_e8_in(0x6f3b37f0, 0x6f3b39a0, 0x6f3b1630)) == 1, "D5d", "池增容三 caller = FUN_6f3ad9e0(清理置 0) / FUN_6f3b1d80(占用数高亮) / FUN_6f3b37f0(绑定单位并扩容)")
chk(ru32(0x6fb69bb0) == 0xFFFFF010, "D5e", "FUN_6f3b1d80 占用格高亮色 DAT_6fb69bb0 = 0xFFFFF010 (亮黄 ARGB)")
chk(len(scan_e8_in(0x6f0bc130, 0x6f0bc220, 0x6f0bc220)) == 1 and len(scan_e8_in(0x6f0bc130, 0x6f0bc220, 0x6f0c11e0)) == 2, "D5f", "FUN_6f0bc130(tex, param_2) 懒建 0xe8B CSimpleTexture 并把 param_2 原样透传给 FUN_6f0bc220(tex, param_2)")

log(f"\n合计 {PASS + FAIL} 断言：{PASS} PASS / {FAIL} FAIL")
out_text = "\n".join(LINES) + "\n"

mode = sys.argv[1] if len(sys.argv) > 1 else "--write"
if mode == "--write":
    os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
    with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    h = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"WROTE {OUT_PATH} ({len(out_text.encode('utf-8'))} B) sha256={h}  PASS={PASS} FAIL={FAIL}")
    sys.exit(0 if FAIL == 0 else 1)
elif mode == "--check":
    disk = open(OUT_PATH, "rb").read()
    cur = out_text.encode("utf-8")
    if disk == cur and FAIL == 0:
        print(f"CHECK OK sha256={hashlib.sha256(cur).hexdigest()}  PASS={PASS} FAIL={FAIL}")
        sys.exit(0)
    else:
        print(f"CHECK FAIL match={disk == cur} PASS={PASS} FAIL={FAIL}")
        sys.exit(1)
