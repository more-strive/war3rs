# probe_e0297_logo_framepath.py -- E-0297 增补注记六·帧树域复核：主菜单 Logo 可见绘制路径「真实字节执行」定谳
#   （v1，2026-11-27 L1 取证窗；零桥 capstone 结构断言＋uc_emu32 执行台；只读盘面文件；不启动/不 attach 任何进程）
#   动因：现行说法（E-0295 开发解锁判定 4／E-0297 事实⑩）＝Logo 帧矩形静态退化、帧树路径不可见。本件在执行台上用
#   **真实构造体＋真实失效环＋真实槽 9 绘制链**重走 CSpriteFrame 路径：
#     Q1 +0x108 门＝布局子对象（frame+0xb4）+0x54 有效标志（非命中区对象指针）：FUN_6f0a22b0 `add ecx,0xb4` ×
#        FUN_6f0bd460 `[ecx+0x54]`；置位方＝FUN_6f0bd920（提交写 1）←FUN_6f0a2730（＝FUN_6f0a1600 钳屏结果），清零方＝
#        FUN_6f0bd7e0（尺度变化）。
#     Q2 尺寸：CSpriteFrame 次表 0x6f95a994 槽 6/7＝FUN_6f0a3320/6f0a3260（scale×因子为 0/NaN → 回退内容包围盒
#        FUN_6f185880→FUN_6f1392d0→CModelData+8/+0x14＝MODL min/max）；FDF 无 Width/Height ⇒ 因子 0 ⇒ 自动定尺寸。
#     Q3 落位：槽 9 视口＝槽 46 矩形（仅 flags2 bit0 帧有效；FDF 帧构造后 flags2=0 ⇒ 继承祖先屏矩形）；槽 11 实参矩形＝
#        ctx.R2（祖先裁剪矩形）；正交支 FUN_6f0a27a0 原点对＝**本帧**布局矩形左下角 (c1,c0)+裁剪原点 ⇒ 模型原点落在
#        帧矩形左下角、不被本帧矩形裁剪 ⇒ Logo 完整可见。
#   真档读数：生效 MainMenu.fdf／CampaignMenu.fdf 的 Logo SetPoint 声明、WarCraftIIILogo(_exp).mdx 的 MODL 界/GEOS 顶点/UV、
#   贴图 BLP alpha 覆盖（确定性数值统计）。
#   桩面（不涉几何，如实列出）：atexit 包装体 FUN_6f77121f；Storm 分配/重分配/释放导入；memset 导入；CRT sqrt/_except1 导入；
#   OPENGL32 导入（glViewport/glScissor/glDepthRange/glMatrixMode/glLoadMatrixf 实参捕获）；矩形提交事件 FUN_6f0a1f00；
#   CSpriteFrame 槽 12（FUN_6f0a3590→模型带收尾）；内容安装体的精灵侧标志初始化 FUN_6f186fa0（TManaged 置值→模型更新，
#   触及模型动画对象）；精灵序列初始化 FUN_6f183a30（按名选序列，需真实模型动画对象；桩置 [精灵+0x2c]=Stand 序号）；
#   FUN_6f12f0a0（模型矩阵栈压入——截取根基实参）。合成输入：屏帧矩形 {0,0,0.6,0.8}、设备宽高 800×600、模型对象仅含
#   CModelData 界（无动画对象 ⇒ 绘制体内动画态体按无动画支自然空转）。序列选择/动画求值属 E-0302 域，不涉落位几何。
#   确定性：固定输入；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0297_logo_framepath.py <Game.dll> <安装根目录> <输出摘要.txt>
# 依赖：uc_emu32（unicorn 2.1.4）；capstone；probe_e0250e_cells（定界/线性扫）；probe_e0166_bind55（MPQ 生效链读取）。
import contextlib
import hashlib
import importlib.util
import io
import math
import re
import struct
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


uc = _load("uc_emu32")
xr = uc.xr
C = _load("probe_e0250e_cells")
MPQ = _load("probe_e0166_bind55")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
FDF_MAIN = r"UI\FrameDef\Glue\MainMenu.fdf"
FDF_CAMP = r"UI\FrameDef\Glue\CampaignMenu.fdf"
MDX_CANDIDATES = [
    r"UI\Glues\MainMenu\WarCraftIIILogo\WarCraftIIILogo.mdx",
    r"UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx",
]
W_PX, H_PX = 800, 600

# ---- 地址（Game.dll 首选基址）----
VT_SPRITE, VT_SPRITE_L = 0x6F95A8A4, 0x6F95A994          # CSpriteFrame 主表 / 布局次表
VT_FRAME, VT_FRAME_L = 0x6F95A760, 0x6F95A848            # CFrame
VT_SCREEN, VT_SCREEN_L = 0x6F95D2E4, 0x6F95D3CC          # CScreenFrame
VT_DEVICE, VT_UBER = 0x6F95D960, 0x6F9647BC              # CGxDevice(OpenGL) / CSpriteUber_
F_SCREEN_CTOR, F_FRAME_CTOR, F_SPRITE_CTOR = 0x6F0C9BF0, 0x6F0A0B80, 0x6F0A2C20
F_UBER_CTOR = 0x6F180800
F_SETALL, F_SETPOINT, F_INVAL, F_PUMP = 0x6F0BD750, 0x6F0BD8A0, 0x6F0BD630, 0x6F0BD6B0
F_COMMIT_BASE, F_COMMIT, F_CLAMP = 0x6F0BD920, 0x6F0A2730, 0x6F0A1600
F_FIRE = 0x6F0A1F00
F_SLOT9, F_SLOT46, F_SLOT47 = 0x6F099210, 0x6F0A20F0, 0x6F0A1F80
F_MODEL_DRAW, F_MODEL_PREP, F_PICK_CAM, F_ORTHO_FRAME = 0x6F0A3680, 0x6F0A2300, 0x6F0A2780, 0x6F0A27A0
F_ORTHO, F_GLORTHO = 0x6F190000, 0x6F0D30F0
F_W_GET, F_H_GET, F_W_BASE, F_H_BASE = 0x6F0A3320, 0x6F0A3260, 0x6F0BCE40, 0x6F0BCDF0
F_BOUNDS, F_BOUNDS_MD = 0x6F185880, 0x6F1392D0
F_INSTALL, F_INVAL_SLOT = 0x6F0A3A10, 0x6F0A3750
F_UBER_DRAW, F_BASIS_PUSH, F_RECORD_DRAW = 0x6F182300, 0x6F12F0A0, 0x6F0CAA90
F_FRUSTUM, F_CULL, F_COMPOSITE = 0x6F139860, 0x6F139AE0, 0x6F0E3A10
F_SPRITE_SLOT12 = 0x6F0A3590
F_HIDE_SPRITE, F_SHOW_BASE = 0x6F0A3430, 0x6F09A320
G_SCREEN, G_CTX, G_DEVICE, G_SENTINEL = 0x6FBBA11C, 0x6FBB9DCC, 0x6FBC5420, 0x6FBBA120
G_RING_HEAD, G_PLANES = 0x6FB6641C, 0x6FBDA468
INIT = (0x6F002E00, 0x6F002DE0, 0x6F002F70, 0x6F002CA0, 0x6F002F30)  # 环头/FRAMENODE 池/锚池/LAYERNODE 池/哨兵
FRAME_BAND = (0x6F090000, 0x6F0D0000)                    # Frame.cpp/LayoutFrame 帧带
POINT_KIND = {"TOPLEFT": (0, 0), "TOP": (1, 0), "TOPRIGHT": (2, 0), "LEFT": (0, 1), "CENTER": (1, 1), "RIGHT": (2, 1),
              "BOTTOMLEFT": (0, 2), "BOTTOM": (1, 2), "BOTTOMRIGHT": (2, 2)}   # 名→(x 类,y 类)，类序＝引擎跳表序

OUT = []
OK = [0, 0]


def say(line=""):
    OUT.append(line)
    print(line)


def A(cond, msg):
    OK[0 if cond else 1] += 1
    say("  [%s] %s" % ("PASS" if cond else "FAIL", msg))
    return cond


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def fbits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def bits_f(b):
    return struct.unpack("<f", struct.pack("<I", b))[0]


def close(a, b, tol=2e-6):
    return all(math.isclose(p, q, rel_tol=tol, abs_tol=tol) for p, q in zip(a, b)) and len(a) == len(b)


def fmt(v, n=6):
    return "[" + ", ".join(("%." + str(n) + "f") % x for x in v) + "]"


# ================= 语料 =================
def chunks(b):
    assert b[:4] == b"MDLX", "非 MDLX"
    p = 4
    while p + 8 <= len(b):
        tag = b[p:p + 4]
        n = struct.unpack_from("<I", b, p + 4)[0]
        if not tag.isalpha() or p + 8 + n > len(b):
            break
        yield tag.decode("ascii"), p + 8, n
        p += 8 + n


GEOS_ELEM = {b"VRTX": 12, b"NRMS": 12, b"PTYP": 4, b"PCNT": 4, b"PVTX": 2, b"GNDX": 4, b"MTGC": 4, b"MATS": 4, b"UVAS": 0, b"UVBS": 8}


def parse_geos(b, off, n):
    """GEOS→geoset 列表（MDX v800，本语料实测布局）：geoset=[inclusiveSize] + 子块 [tag][n][n×elem]（VRTX…MATS）
    + extent{3×u32, 半径, min, max, 1×u32} + UVAS/UVBS 子块。"""
    out = []
    p, end = off, off + n
    while p + 4 <= end:
        inc = struct.unpack_from("<I", b, p)[0]
        if inc < 8 or p + inc > end:
            break
        g = {}
        q, hi = p + 4, p + inc

        def tags():
            nonlocal q
            while q + 8 <= hi and b[q:q + 4] in GEOS_ELEM:
                tag, cnt = b[q:q + 4], struct.unpack_from("<I", b, q + 4)[0]
                q += 8
                if tag == b"VRTX":
                    g["v"] = list(struct.unpack_from("<%df" % (cnt * 3), b, q))
                elif tag == b"UVBS":
                    g["uv"] = list(struct.unpack_from("<%df" % (cnt * 2), b, q))
                q += cnt * GEOS_ELEM[tag]
        tags()
        if q + 44 <= hi and b[q:q + 4] not in GEOS_ELEM:
            g["extent_head"] = struct.unpack_from("<3I", b, q)
            g["extent"] = struct.unpack_from("<7f", b, q + 12)      # 半径 + min + max
            q += 44
            if q + 4 <= hi and b[q:q + 4] not in GEOS_ELEM:
                g["extent_tail"] = struct.unpack_from("<I", b, q)
                q += 4
        tags()
        g["tail"] = hi - q
        out.append(g)
        p += inc
    return out


def parse_mdx(b):
    d = {"chunks": []}
    for tag, off, n in chunks(b):
        d["chunks"].append((tag, n))
        if tag == "MODL":
            d["name"] = b[off:off + 80].split(b"\0")[0].decode("latin-1")
            d["min"] = struct.unpack_from("<3f", b, off + 344)
            d["min_bits"] = struct.unpack_from("<3I", b, off + 344)
            d["max"] = struct.unpack_from("<3f", b, off + 356)
            d["max_bits"] = struct.unpack_from("<3I", b, off + 356)
            d["extent"] = struct.unpack_from("<f", b, off + 340)[0]
        elif tag == "GEOS":
            d["geos"] = parse_geos(b, off, n)
        elif tag == "SEQS":
            d["seqs"] = [b[off + 132 * i:off + 132 * i + 80].split(b"\0")[0].decode("latin-1") for i in range(n // 132)]
        elif tag == "TEXS":
            d["tex"] = [(struct.unpack_from("<I", b, off + 268 * i)[0],
                         b[off + 268 * i + 4:off + 268 * i + 264].split(b"\0")[0].decode("latin-1")) for i in range(n // 268)]
        elif tag == "MTLS":
            d["mtls"] = [struct.unpack_from("<II", b, off + 228 * i) for i in range(n // 228)]
    return d


def fdf_logo_decl(data):
    txt = re.sub(r"//[^\n]*", "", data.decode("latin-1"))
    m = re.search(r'Frame\s+"SPRITE"\s+"WarCraftIIILogo"\s*\{([^{}]*)\}', txt)
    assert m, "FDF 无 SPRITE WarCraftIIILogo 帧"
    body = m.group(1)
    sp = re.search(r'SetPoint\s+(\w+)\s*,\s*"([^"]+)"\s*,\s*(\w+)\s*,\s*(-?[0-9.]+)f?\s*,\s*(-?[0-9.]+)f?', body)
    assert sp, "Logo 帧无 SetPoint"
    par = re.search(r'Frame\s+"FRAME"\s+"%s"(?:\s+INHERITS\s+(?:WITHCHILDREN\s+)?"?\w+"?)?\s*\{([^{}]*)' % sp.group(2), txt)      # 只取体首段（至首个子帧 `{` 前）
    bg = re.search(r'BackgroundArt\s+"([^"]+)"', body)
    w = re.search(r'\bWidth\s+(-?[0-9.]+)', body)
    h = re.search(r'\bHeight\s+(-?[0-9.]+)', body)
    return {"my": sp.group(1), "rel": sp.group(2), "to": sp.group(3), "x": float(sp.group(4)), "y": float(sp.group(5)),
            "parent_all_points": bool(par) and "SetAllPoints" in par.group(1),
            "background_art": bg.group(1) if bg else None,
            "width": float(w.group(1)) if w else None, "height": float(h.group(1)) if h else None}


def blp_alpha(data):
    """BLP1 调色板型：返回 (宽,高,alpha 平面) 或 None（仅确定性统计用）。"""
    magic, typ, enc, w, h = struct.unpack_from("<4sIIII", data, 0)
    if magic != b"BLP1" or typ != 1 or enc not in (8,):
        return None
    offs = struct.unpack_from("<16I", data, 0x1C)[0]
    return w, h, data[offs + w * h:offs + 2 * w * h]


# ================= 结构断言 =================
def ins(img, va):
    g = img.decode(va)
    return "%s %s" % (g.mnemonic, g.op_str)


def sweep_or_sites(img):
    """通道 B：全 .text 自锚点线性反汇编，取 `or dword ptr [reg+disp], imm|reg`（disp∈{0xc,0x10}，基址非栈寄存器）。
    返回 {(va, disp): ('imm', 值) | ('reg', 寄存器名)}。"""
    pat = re.compile(r"^dword ptr \[(e[a-z]{2}) \+ 0x(c|10)\], (0x[0-9a-f]+|[0-9]+|e[a-z]{2})$")
    out = {}
    hi_off = img.traw + img.tn
    starts = sorted(img.anchors)
    k, pos = 0, starts[0]
    while pos < hi_off:
        img.sweep(pos, hi_off)
        st = img.sweeps[pos]
        for va, size, mn, _ in st["ins"]:
            if mn != "or":
                continue
            g = img.decode(va, 16)
            if g is None or g.size != size:
                continue
            m = pat.match(g.op_str)
            if m:
                src = m.group(3)
                out[(va, int(m.group(2), 16))] = ("reg", src) if src.startswith("e") else ("imm", int(src, 0))
        if not st["failed"]:
            break
        while k < len(starts) and starts[k] <= st["pos"]:
            k += 1
        if k >= len(starts):
            break
        pos = starts[k]
    return out


def pattern_or_sites(img):
    """通道 A：字节型编码扫描（83/81 /1 与 09 /r，disp8/disp32），命中点须为「≥2 个前序锚点线性扫一致认定的指令起点」。
    与通道 B 的发现方式独立（编码模式 vs 助记符过滤）。"""
    text = img.data[img.traw:img.traw + img.tn]
    rms = (0, 1, 2, 3, 6, 7)                                 # eax ecx edx ebx esi edi（排除 esp/ebp）
    found = {}
    pat = re.compile(r"^dword ptr \[(e[a-z]{2}) \+ 0x(c|10)\], (0x[0-9a-f]+|[0-9]+|e[a-z]{2})$")

    def take(off):
        if off in found or not genuine(img, off):
            return
        g = img.decode(img.off2va(off))
        m = pat.match(g.op_str) if g.mnemonic == "or" else None
        if m:
            src = m.group(3)
            found[off] = (img.off2va(off), int(m.group(2), 16), ("reg", src) if src.startswith("e") else ("imm", int(src, 0)))
        else:
            found[off] = None

    def grab(blob):
        i = text.find(blob)
        while i >= 0:
            take(img.traw + i)
            i = text.find(blob, i + 1)

    disp = ((0xC, bytes([0x0C]), bytes([0x0C, 0, 0, 0])), (0x10, bytes([0x10]), bytes([0x10, 0, 0, 0])))
    for rm in rms:
        for op, base in ((0x83, 0x48), (0x81, 0x88)):       # or r/m32, imm8/imm32（/1；mod=01 disp8 / mod=10 disp32）
            for _, d8, d32 in disp:
                grab(bytes([op, base | rm]) + d8)
                grab(bytes([op, (base | rm) + 0x40]) + d32)
        for reg in range(8):                                # or r/m32, r32（09 /r）
            for _, d8, d32 in disp:
                grab(bytes([0x09, 0x40 | (reg << 3) | rm]) + d8)
                grab(bytes([0x09, 0x80 | (reg << 3) | rm]) + d32)
    return {v[:2]: v[2] for v in found.values() if v}


def genuine(img, off):
    """站 off 为真实指令起点：≥2 个前序锚点的线性扫一致把它解成指令起点（字节型命中的采信判据）。"""
    hva = img.off2va(off)
    n = 0
    for aoff in img.prev_anchors(off, 16):
        starts, failed = img.sweep(aoff, off + 1)
        if not failed and hva in starts:
            n += 1
    return n >= 2


def entry_of(img, off):
    """站 off 所属函数入口（文件偏移）：自前序锚点（由近及远，至多 24 个）线性反汇编可达该站的最近者。"""
    hva = img.off2va(off)
    for aoff in img.prev_anchors(off, 24):
        for g in img.iter_func(img.off2va(aoff), maxins=60000, detail=False):
            if g.address == hva:
                return aoff
            if g.address > hva:
                break
    return None


def reg_chain(img, ent, va, reg):
    """自函数入口（文件偏移 ent）线性扫到站点 va，寄存器 reg 的「线性定值链」：mov/lea/pop/xor-xor 重置链，
    位/算术运算追加链（启发式：线性序、不分 CFG；仅用于给寄存器型 or 写站定源类）。"""
    chain = ["?"]
    for g in img.iter_func(img.off2va(ent), maxins=60000, detail=False):
        ops = g.op_str.split(", ")
        if ops and ops[0] == reg:
            if g.mnemonic in ("mov", "lea", "movzx", "movsx", "pop") or (g.mnemonic == "xor" and len(ops) == 2 and ops[1] == reg):
                chain = ["%s %s" % (g.mnemonic, g.op_str)]
            elif g.mnemonic in ("or", "and", "add", "sub"):
                chain = chain + ["%s %s" % (g.mnemonic, g.op_str)]
        if g.address == va:
            break
    return chain


def in_band(va, band=FRAME_BAND):
    return band[0] <= va < band[1]


def callers(img, target):
    """直调站（E8/E9 字节级，须为指令 call/jmp）。"""
    out = []
    tb = img.data[img.traw:img.traw + img.tn]
    for op in (0xE8, 0xE9):
        i = tb.find(bytes([op]))
        while i >= 0:
            if i + 5 <= img.tn:
                tgt = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
                if tgt == target:
                    g = img.decode(img.tva + i)
                    if g is not None and g.mnemonic in ("call", "jmp"):
                        out.append(img.tva + i)
            i = tb.find(bytes([op]), i + 1)
    return sorted(out)


def dwords(img, target):
    """非 .text 节内等于 target 的 dword（vtable/表引用）。"""
    out = []
    for name, va, vs, raw, rs, _ in img.secs:
        if name == ".text":
            continue
        blob = img.data[raw:raw + min(vs, rs)]
        pat = struct.pack("<I", target)
        i = blob.find(pat)
        while i >= 0:
            out.append("%s:0x%08x" % (name, va + i))
            i = blob.find(pat, i + 1)
    return out


def structure(img):
    say("-- S 结构断言（零桥 capstone；盘面字节）--")
    w = img.words
    A(w(VT_SPRITE + 0x24, 1)[0] == 0x6F099210 and w(VT_SPRITE + 0x2C, 1)[0] == F_MODEL_DRAW
      and w(VT_SPRITE + 0xB8, 1)[0] == F_SLOT46 and w(VT_SPRITE + 0xBC, 1)[0] == F_SLOT47,
      "S1 CSpriteFrame 主表 0x6f95a8a4：槽9=FUN_6f099210 槽11=FUN_6f0a3680 槽46=FUN_6f0a20f0 槽47=FUN_6f0a1f80")
    A(w(VT_SPRITE_L + 0x18, 2) == [F_W_GET, F_H_GET] and w(VT_FRAME_L + 0x18, 2) == [F_W_BASE, F_H_BASE]
      and w(VT_SCREEN_L + 0x18, 2) == [F_W_BASE, F_H_BASE],
      "S2 次表槽6/7：CSpriteFrame=FUN_6f0a3320/6f0a3260（内容界回退）；CFrame/CScreenFrame=FUN_6f0bce40/6f0bcdf0（scale×因子）")
    A(w(VT_SPRITE + 0xD0, 2) == [F_HIDE_SPRITE, 0x6F0A3BA0] and w(VT_SCREEN + 0xD0, 2) == [F_SHOW_BASE, 0x6F09D450],
      "S3 vt+0xd0：CSpriteFrame=FUN_6f0a3430（→FUN_6f185450(rec,0)+FUN_6f09a320 置 flags1 bit0＝隐）；vt+0xd4=FUN_6f0a3ba0（显）")
    A(w(VT_SPRITE + 0xE4, 2) == [F_INVAL_SLOT, 0x6F0A38C0] and ins(img, 0x6F0A3752) == "add ecx, 0xb4"
      and ins(img, 0x6F0A3758) == "call 0x6f0bd630" and ins(img, 0x6F0A3B28) == "call dword ptr [edx + 0xe4]",
      "S4 槽57=FUN_6f0a3750（add ecx,0xb4 → FUN_6f0bd630 入环）；内容安装 FUN_6f0a3a10 尾 call [vt+0xe4]（0x6f0a3b28）")
    A(ins(img, 0x6F0A22CA) == "add ecx, 0xb4" and ins(img, 0x6F0BD463) == "cmp dword ptr [ecx + 0x54], 0"
      and ins(img, 0x6F0A2306) == "cmp dword ptr [esi + 0x108], 0",
      "S5 +0x108 门：FUN_6f0a22b0 `add ecx,0xb4`→FUN_6f0bd460 `[ecx+0x54]`；FUN_6f0a2300 `[esi+0x108]`（＝布局+0x54）")
    A(ins(img, 0x6F0BD92D) == "mov dword ptr [edi + 0x54], 1" and ins(img, 0x6F0A274D) == "mov dword ptr [esi + 0x54], eax"
      and ins(img, 0x6F0BD817) == "mov dword ptr [ecx + 0x54], eax" and ins(img, 0x6F0A2736) == "test byte ptr [esi - 0xa8], 0x40",
      "S6 +0x54 写方：FUN_6f0bd920 置 1；FUN_6f0a2730←FUN_6f0a1600（flags2 bit6=0 支）；FUN_6f0bd7e0 清 0（eax=0）")
    A(ins(img, 0x6F0A166A) == "ja 0x6f0a166f" and ins(img, 0x6F0A166C) == "movaps xmm1, xmm0"
      and ins(img, 0x6F0A1679) == "comiss xmm0, xmm2" and ins(img, 0x6F0A168B) == "comiss xmm3, xmm0"
      and ins(img, 0x6F0A169B) == "comiss xmm0, xmm4" and ins(img, 0x6F0A16BC) == "movdqu xmmword ptr [esi], xmm0"
      and ins(img, 0x6F0A16C5) == "comiss xmm0, dword ptr [esi]" and ins(img, 0x6F0A16C8) == "jbe 0x6f0a16e2",
      "S7 FUN_6f0a1600：四分量与屏矩形逐对取交后就地写回 [esi]，c2>c0 ∧ c3>c1 才返回 1")
    A(ins(img, 0x6F0A20F9) == "mov eax, dword ptr [esi + 0xc]" and ins(img, 0x6F0A20FE) == "and ecx, 1"
      and ins(img, 0x6F0A2101) == "test al, 8" and ins(img, 0x6F0A2244) == "xor eax, eax"
      and ins(img, 0x6F0A1F86) == "mov eax, dword ptr [esi + 0xc]" and ins(img, 0x6F0A1F8B) == "and ecx, 1"
      and ins(img, 0x6F0A1F8E) == "test al, 8" and ins(img, 0x6F0A2002) == "xor eax, eax",
      "S8 槽46/FUN_6f0a20f0 与槽47/FUN_6f0a1f80 均以 flags2(frame+0xc) bit0 为门：bit0=0 且 bit3=0 → 直接返 0（矩形无效）")
    A(ins(img, 0x6F0C9C6F) == "or dword ptr [ebx + 0x10], 1" and ins(img, 0x6F0C9C75) == "or dword ptr [ebx + 0xc], 1"
      and ins(img, 0x6F0A3C8C) == "or dword ptr [esi + 0x10], 8" and ins(img, 0x6F0A3C90) == "or dword ptr [esi + 0xc], 8",
      "S9 CScreenFrame 构造体置 flags3|=1/flags2|=1；CScrollFrame 构造体置 flags3|=8/flags2|=8")
    A(ins(img, 0x6F0971AB) == "or ecx, 6" and ins(img, 0x6F0971B1) == "add ecx, ecx" and ins(img, 0x6F0971AE) == "and eax, 0xffffffcc"
      and ins(img, 0x6F097087) == "mov dword ptr [esi + 0xc], 0" and ins(img, 0x6F09708E) == "mov dword ptr [esi + 0x10], 0",
      "S10 CLayer 构造体：flags2/flags3 清 0；flags1=(旧&~0x33)|0x0c（bit2/3 缺省置位＝槽9 门缺省通过）")
    A(ins(img, 0x6F09D374) == "or eax, dword ptr [esi + 0x10]" and ins(img, 0x6F09D377) == "mov dword ptr [esi + 0xc], eax",
      "S11 挂父体 FUN_6f09d2b0：flags2=(flags2&~0x40)|flags3（bit0 只能经 flags3 进入 flags2）")
    A(ins(img, 0x6F0A27A6) == "cmp dword ptr [ecx + 0x108], 0" and ins(img, 0x6F0A27AF) == "movss xmm0, dword ptr [ecx + 0xfc]"
      and ins(img, 0x6F0A27BA) == "addss xmm0, dword ptr [0x6fbb9dfc]" and ins(img, 0x6F0A27C8) == "movss xmm0, dword ptr [ecx + 0xf8]"
      and ins(img, 0x6F0A27D0) == "addss xmm0, dword ptr [0x6fbb9e00]" and ins(img, 0x6F0A27E5) == "add ecx, 0x12c"
      and ins(img, 0x6F0A27F0) == "call 0x6f190000",
      "S12 正交支 FUN_6f0a27a0：门 +0x108；原点对=(布局 c1+clipX, c0+clipY)；this=frame+0x12c（槽9 传入矩形副本）")
    A(all(ins(img, va) == txt for va, txt in (
          (0x6F190039, "movss dword ptr [ebp - 0x18], xmm2"), (0x6F190048, "movss dword ptr [ebp - 0x14], xmm3"),
          (0x6F19003E, "xorps xmm2, xmmword ptr [0x6f95a590]"), (0x6F19004D, "xorps xmm3, xmmword ptr [0x6f95a590]"),
          (0x6F190054, "addss xmm0, xmm1"), (0x6F19005D, "addss xmm2, dword ptr [ebp - 8]"),
          (0x6F19006A, "addss xmm0, dword ptr [ebp - 0xc]"), (0x6F190062, "movss dword ptr [ebp - 0x20], xmm0"),
          (0x6F190074, "movss dword ptr [ebp - 0x24], xmm2"), (0x6F190079, "movss dword ptr [ebp - 0x28], xmm0"),
          (0x6F19007E, "movss dword ptr [ebp - 0x1c], xmm3"), (0x6F190083, "call 0x6f0d0af0"),
          (0x6F190096, "mov dword ptr [esp + 0x14], 0x43fa0000"), (0x6F19009E, "mov dword ptr [esp + 0x10], 0xc3fa0000"),
          (0x6F190088, "movss xmm0, dword ptr [ebp - 0x24]"), (0x6F1900A6, "movss dword ptr [esp + 0xc], xmm0"),
          (0x6F1900AC, "movss xmm0, dword ptr [ebp - 0x20]"), (0x6F1900B1, "movss dword ptr [esp + 8], xmm0"),
          (0x6F1900B7, "movss xmm0, dword ptr [ebp - 0x1c]"), (0x6F1900BC, "movss dword ptr [esp + 4], xmm0"),
          (0x6F1900C2, "movss xmm0, dword ptr [ebp - 0x28]"), (0x6F1900C7, "movss dword ptr [esp], xmm0"),
          (0x6F1900CC, "call 0x6f0d30f0"), (0x6F1900F0, "call 0x6f1add40"), (0x6F1900FB, "call 0x6f0e3940"),
          (0x6F19012F, "movss xmm0, dword ptr [esi]"), (0x6F190133, "subss xmm0, dword ptr [ebp - 0x14]"),
          (0x6F190138, "movss dword ptr [ebp - 0xc], xmm0"), (0x6F19013D, "movss xmm0, dword ptr [esi + 4]"),
          (0x6F190142, "subss xmm0, dword ptr [ebp - 0x18]"), (0x6F190147, "movss dword ptr [ebp - 8], xmm0"),
          (0x6F190111, "mov dword ptr [ebp - 4], 0"), (0x6F19014C, "call 0x6f1ab2d0"),
          (0x6F190154, "call 0x6f0e3970"))),
      "S13 FUN_6f190000：mX=(c3+c1)/2、mY=(c2+c0)/2；栈参 [c3−mX, c1−mX, c0−mY, c2−mY, −500, +500]→FUN_6f0d30f0；"
      "FUN_6f1add40→槽19 装载；视图基恒等经 FUN_6f1ab2d0(EDX[0]−mX, EDX[1]−mY, 0)→槽20 装载")
    A(all(ins(img, va) == txt for va, txt in (
          (0x6F0D30F3, "movss xmm3, dword ptr [ebp + 8]"), (0x6F0D30F8, "movss xmm2, dword ptr [ebp + 0xc]"),
          (0x6F0D3105, "subss xmm2, xmm3"), (0x6F0D3109, "addss xmm3, dword ptr [ebp + 0xc]"),
          (0x6F0D3127, "divss xmm0, xmm2"), (0x6F0D3163, "divss xmm3, xmm2"),
          (0x6F0D316C, "xorps xmm3, xmm4"), (0x6F0D316F, "movss dword ptr [ecx], xmm0"),
          (0x6F0D3173, "movss dword ptr [ecx + 0x30], xmm3"))),
      "S14 FUN_6f0d30f0：m[0]=2/(a1−a0)、m[12]=−(a0+a1)/(a1−a0)……＝glOrtho 同型（左=a0、右=a1、下=a2、上=a3、近=a4、远=a5）")
    A(ins(img, 0x6F09925C) == "call dword ptr [eax + 0xb8]" and ins(img, 0x6F099272) == "call dword ptr [edx + 0xbc]"
      and ins(img, 0x6F099292) == "test cl, 4" and ins(img, 0x6F099295) == "je 0x6f0995f3"
      and ins(img, 0x6F09929B) == "test cl, 8" and ins(img, 0x6F09929E) == "je 0x6f0995f3",
      "S15 槽9：槽46→A、槽47→B；flags1 bit2∧bit3 门（构造缺省 0x0c 通过）")
    A(ins(img, 0x6F0993AE) == "movss xmm0, dword ptr [0x6fbb9e2c]" and ins(img, 0x6F0993B6) == "movss dword ptr [esp + 8], xmm0"
      and ins(img, 0x6F0993BC) == "movss xmm0, dword ptr [0x6fbb9e30]" and ins(img, 0x6F0993C4) == "movss dword ptr [esp + 4], xmm0",
      "S16 槽9 视口调用 FUN_6f0e3980(g0,g2,g1,g3,…)＝(左,右,下,上) 归一化（FUN_6f78a1d0：÷0.8/÷0.6）")
    A(ins(img, 0x6F099433) == "push eax" and ins(img, 0x6F099437) == "movss dword ptr [esp + 4], xmm0"
      and ins(img, 0x6F099441) == "movss dword ptr [esp], xmm0" and ins(img, 0x6F099446) == "call dword ptr [edx + 0x2c]",
      "S17 槽9→槽11 实参=(ctx.R2.c0, ctx.R2.c1, &ctx.R2)（ctx.R2＝最近一个 B 有效祖先的矩形）")
    A(ins(img, 0x6F0A2324) == "movss dword ptr [esi + 0x13c], xmm0" and ins(img, 0x6F0A2330) == "movdqu xmmword ptr [esi + 0x12c], xmm0",
      "S18 FUN_6f0a2300：槽11 传入矩形→frame+0x12c 副本（正交盒尺寸取自此，原点取自本帧布局 c1/c0）")
    A(w(0x6FB66530, 1) == [0x7F800000] and ins(img, 0x6F002F38) == "movss dword ptr [0x6fbba120], xmm0",
      "S19 求值哨兵 DAT_6fbba120＝+inf（静态初始化桩 0x6f002f30 ← [0x6fb66530]=0x7f800000）")
    A(w(0x6F95CB90, 3) == [0, 3, 6] and w(0x6F95CB9C, 3) == [0, 1, 2] and w(0x6F95CBA8, 3) == [2, 5, 8]
      and w(0x6F95CBB4, 3) == [6, 7, 8] and w(0x6F95CB78, 3) == [1, 4, 7] and w(0x6F95CB84, 3) == [3, 4, 5],
      "S20 锚位模板：左={0,3,6} 上={0,1,2} 右={2,5,8} 下={6,7,8} 中列={1,4,7} 中行={3,4,5}（E-0143/E-0222 同值）")
    xt, yt = w(0x6F0CA7A0, 3), w(0x6F0CA8A0, 3)
    A(xt == [0x6F0CA749, 0x6F0CA759, 0x6F0CA782] and yt == [0x6F0CA849, 0x6F0CA859, 0x6F0CA882]
      and ins(img, 0x6F0CA749) == "fld dword ptr [esi + 0xc]" and ins(img, 0x6F0CA74C) == "fmul dword ptr [ebp + 8]"
      and ins(img, 0x6F0CA750) == "fadd dword ptr [ebp - 0xc]" and ins(img, 0x6F0CA789) == "fadd dword ptr [ebp - 4]"
      and ins(img, 0x6F0CA84C) == "fmul dword ptr [ebp + 8]" and ins(img, 0x6F0CA850) == "fadd dword ptr [ebp - 8]"
      and ins(img, 0x6F0CA889) == "fadd dword ptr [ebp - 0x10]",
      "S21 锚点求值：x 类0=offX×s+c1、类2=offX×s+c3；y 类0=offY×s+c2、类2=offY×s+c0（偏移原号相加，无翻转）")
    xb = bytes(img.data[img.va2off(0x6F0CA7AC):img.va2off(0x6F0CA7AC) + 9])
    yb = bytes(img.data[img.va2off(0x6F0CA8AC):img.va2off(0x6F0CA8AC) + 9])
    slots = {}
    for name, (cx, cy) in sorted(POINT_KIND.items()):
        ids = [i for i in range(9) if xb[i] == cx and yb[i] == cy]
        slots[name] = ids[0] if len(ids) == 1 else None
    A(all(v is not None for v in slots.values()) and slots["TOPLEFT"] == 0 and slots["TOPRIGHT"] == 2
      and slots["BOTTOMRIGHT"] == 8 and slots["BOTTOMLEFT"] == 6,
      "S22 FDF 锚名→槽 id（按引擎 x/y 类表反查）：TOPLEFT=0 TOP=1 TOPRIGHT=2 LEFT=3 CENTER=4 RIGHT=5 "
      "BOTTOMLEFT=6 BOTTOM=7 BOTTOMRIGHT=8（与 E-0097 槽序 TL/T/TR/L/C/R/BL/B/BR 一致）")
    return slots


def neg_conclusion(img):
    say("-- N 负结论双通道：flags2(+0xc)/flags3(+0x10) 的 bit0/bit3 置位站 --")
    sb = sweep_or_sites(img)
    sa = pattern_or_sites(img)
    kind = dict(sb)
    kind.update(sa)
    cand = sorted(set(sa) | set(sb))
    truth = sorted(k for k in cand if genuine(img, img.va2off(k[0])))
    band = FRAME_BAND
    sa_b = sorted(k for k in sa if in_band(k[0]))
    sb_b = sorted(k for k in sb if in_band(k[0]))
    truth = sorted(k for k in set(sa_b) | set(sb_b)
                   if genuine(img, img.va2off(k[0])) and entry_of(img, img.va2off(k[0])) is not None)
    say("  全 .text：通道 A（字节型编码扫）候选=%d，通道 B（自锚点线性反汇编）站点=%d（带外两通道在数据区/跳转表区各有线性解码假象，"
        "不作全镜像一致性断言）" % (len(sa), len(sb)))
    say("  帧带 [0x6f090000,0x6f0d0000)：通道 A 站点=%d，通道 B 站点=%d，并集=%d，采信（≥2 锚点线性扫一致＋自函数入口线性可达）=%d" % (
        len(sa_b), len(sb_b), len(set(sa_b) | set(sb_b)), len(truth)))
    A(set(sa_b) == set(sb_b) == set(truth),
      "N1 帧带内两通道站点集合一致且全部采信（%d 站）＝编码模式与助记符过滤互相零漏、无数据区假阳性" % len(truth))
    imm = sorted((va, d, kind[(va, d)][1]) for (va, d) in truth if kind[(va, d)][0] == "imm" and kind[(va, d)][1] in (1, 8))
    say("  帧带内立即数置位站（imm∈{1,8}）：" + " ".join("0x%08x/+0x%x|%d" % t for t in imm))
    A([(t[0], t[1], t[2]) for t in imm if in_band(t[0])] == [
        (0x6F0A3C8C, 0x10, 8), (0x6F0A3C90, 0xC, 8), (0x6F0C9C6F, 0x10, 1), (0x6F0C9C75, 0xC, 1)],
      "N2 帧带内立即数置位站恰 4 处＝CScrollFrame 构造（|8）＋CScreenFrame 构造（|1）；帧带内无其它 `or […+0xc/+0x10], 1|8` 站")
    regb = sorted((va, d, kind[(va, d)][1]) for (va, d) in truth if kind[(va, d)][0] == "reg" and in_band(va))
    dead = {0x6F0A3CE0, 0x6F094DD0, 0x6F09C820, 0x6F09D3C0}
    nonframe = {0x6F0BD576: "FRAMENODE.mask（基址 edx＝依赖表节点，非帧对象）"}
    rows, bad, bit09 = [], [], []
    for va, d, reg in regb:
        ent_off = entry_of(img, img.va2off(va))
        ent = img.off2va(ent_off) if ent_off is not None else 0
        chain = reg_chain(img, ent_off, va, reg) if ent_off is not None else ["?"]
        bits = 0
        for step in chain[1:]:
            m = re.match(r"^(or|add) %s, (0x[0-9a-f]+|[0-9]+)$" % reg, step)
            if m:
                bits |= int(m.group(2), 0)
        rows.append((ent, va, d, reg, chain, bits))
        if bits & 0x9:
            bit09.append((va, bits & 0x9))
        first = chain[0]
        const = ("+ 0x10]" in first) or re.search(r", (0x[0-9a-f]+|[0-9]+)$", first) is not None or first.startswith("xor ")
        if not (const or ent in dead or va in nonframe):
            bad.append((ent, va, chain))
    for ent, va, d, reg, chain, bits in rows:
        say("    fn=0x%08x 0x%08x or [+0x%x], %s  ← %s%s%s" % (
            ent, va, d, reg, " → ".join(chain), ("（或入常量位 0x%x）" % bits) if bits else "",
            "（死码）" if ent in dead else ("（%s）" % nonframe[va]) if va in nonframe else ""))
    A(not bad, "N3 帧带内寄存器型 or 写站 %d 处：定值链首元∈{flags3(+0x10) 装载, 常量, xor 自零} 或整函数属死码或非帧对象；不合规=%d" % (
        len(rows), len(bad)))
    A(bit09 == [(0x6F095798, 0x1)],
      "N4 帧带内经寄存器或入 bit0/bit3 的写站恰 1 处＝0x6f095798（FUN_6f0956b0 相机附着体：`or eax,1`→`or [ebx+0xc],eax`）；bit3 无寄存器型写站")
    A(ins(img, 0x6F0956B6) == "cmp dword ptr [edi + 0x98], 0" and ins(img, 0x6F0956BD) == "je 0x6f0957ab"
      and ins(img, 0x6F095790) == "mov eax, dword ptr [ebx + 0x10]" and ins(img, 0x6F095795) == "or eax, 1"
      and ins(img, 0x6F095798) == "or dword ptr [ebx + 0xc], eax" and ins(img, 0x6F09579C) == "call 0x6f0a2570"
      and callers(img, 0x6F0956B0) == [0x6F092AD4],
      "N5 相机附着体 FUN_6f0956b0(精灵,帧)：门 [精灵+0x98]≠0（精灵相机定义块；写方唯 FUN_6f184970 虚调，置位条件沿 E-0295⑥ CAMS 门口径未重证）"
      " 才置帧 flags2|=flags3|1 并 FUN_6f0a2570（→+0x140）；"
      "直调站唯 0x6f092ad4")
    for fn in sorted(dead):
        A(callers(img, fn) == [] and dwords(img, fn) == [],
          "N6 0x%08x 无直调站、无数据节 dword 引用（死码：flags2|=(flags3|arg) / flags2|=arg / flags2=(flags2&~arg)|flags3 / flags2=arg）" % fn)
    say("  说明：`mov dword ptr [reg+0xc], imm` 帧带内非零立即数仅 0x15（容量上取整体族 FUN_6f098610/650、0x6f09ea40/ea80、0x6f0902f0），非帧旗标域")


# ================= 执行台 =================
class Rig:
    def __init__(self, dll):
        self.m = m = uc.Machine(dll)
        mu = m.mu
        mu.mem_map(0x50000, 0x1000)
        m.w32(0x50000, 0xFFFFFFFF)                          # TEB：SEH 链尾
        gdt = 0x3000
        mu.mem_map(gdt, 0x1000)
        mu.reg_write(xr.UC_X86_REG_GDTR, (0, gdt, 0x1000, 0))

        def entry(base, access):
            b, l = base, 0xFFFFF
            return struct.pack("<Q", (l & 0xFFFF) | ((b & 0xFFFF) << 16) | (((b >> 16) & 0xFF) << 32)
                               | (access << 40) | (((l >> 16) & 0xF) << 48) | (0x4 << 52) | (((b >> 24) & 0xFF) << 56))
        m.w(gdt + 8, entry(0, 0x9B))
        m.w(gdt + 16, entry(0, 0x93))
        m.w(gdt + 24, entry(0x50000, 0x93))
        mu.reg_write(xr.UC_X86_REG_CS, 0x08)
        for r in (xr.UC_X86_REG_DS, xr.UC_X86_REG_SS, xr.UC_X86_REG_ES, xr.UC_X86_REG_GS):
            mu.reg_write(r, 0x10)
        mu.reg_write(xr.UC_X86_REG_FS, 0x18)
        self.keys = {slot: (d, n) for d, n, slot, _ in m.imports}
        m.gl, m.basis = [], []                             # OPENGL32 导入实参日志 / FUN_6f12f0a0 根基截取

        def thunk(va):
            assert m.r(va, 2) == b"\xff\x25", "0x%08x 非导入转跳" % va
            return m.r32(va + 2)
        alloc_key, free_key = self.keys[thunk(0x6F120628)], self.keys[thunk(0x6F1205CE)]
        m.install_engine_alloc(alloc_key, free_key)
        m.set_import(self.keys[thunk(0x6F12062E)], self._realloc)
        m.set_import(self.keys[thunk(0x6F7716BA)], self._memset)

        def gl_impl(nm, n):
            def impl(mm, ab):                            # OPENGL32 导入＝stdcall（被调方清栈：调用站无 add esp）
                mm.gl.append((nm, mm.r32(ab, n)))
                return n, 0
            return impl
        m.set_import(("OPENGL32.dll", "glViewport"), gl_impl("glViewport", 4))
        m.set_import(("OPENGL32.dll", "glScissor"), gl_impl("glScissor", 4))
        m.set_import(("OPENGL32.dll", "glMatrixMode"), gl_impl("glMatrixMode", 1))
        m.set_import(("OPENGL32.dll", "glLoadMatrixf"), gl_impl("glLoadMatrixf", 1))

        def depth(mm, ab):
            mm.gl.append(("glDepthRange", list(struct.unpack("<2d", mm.r(ab, 16)))))
            return 4, 0
        m.set_import(("OPENGL32.dll", "glDepthRange"), depth)
        m.set_import(("MSVCR120.dll", "_except1"), lambda mm, ab: (0, 0))   # CRT 浮点「非精确」异常处理（屏蔽态直返）
        m.add_func_hook(F_FIRE, lambda mm, ab: (1, 0))                     # 矩形提交事件发射（事件系统不在本件范围）
        m.add_func_hook(F_SPRITE_SLOT12, lambda mm, ab: (0, 0))
        m.install_msvcr_math()                             # 视锥平面归一化用 _libm_sse2_sqrt_precise（Python math.sqrt）
        m.add_func_hook(0x6F186FA0, lambda mm, ab: (1, 0))   # 内容安装体的精灵侧标志初始化（TManaged 置值→模型更新，需真实模型动画对象）

        def seq_init(mm, ab):                              # FUN_6f183a30：精灵序列初始化（按名选序列，需真实模型动画对象）
            mm.w(mm.mu.reg_read(xr.UC_X86_REG_ECX) + 0x2C, struct.pack("<H", mm.seq_stand))
            return 0, 0
        m.seq_stand = 0
        m.add_func_hook(0x6F183A30, seq_init)

        def basis(mm, ab):
            mm.basis.append({"basis": mm.rf(mm.mu.reg_read(xr.UC_X86_REG_EDX), 12), "scale": mm.rf(ab),
                             "P": mm.rf(mm.dev + 0xFC, 16), "A": mm.rf(mm.dev + 0x13C, 12),
                             "planes": mm.rf(G_PLANES, 24), "gl": list(mm.gl)})
            return 3, 0
        m.add_func_hook(F_BASIS_PUSH, basis)
        m.add_func_hook(0x6F77121F, lambda mm, ab: (0, 0))   # atexit 包装体（静态初始化桩尾注册）
        for ent in INIT:
            m.call(ent)
        self.dev = m.alloc(0x1000)
        m.dev = self.dev
        m.w32(self.dev, VT_DEVICE)
        m.wf(self.dev + 0xBEC, float(H_PX), float(W_PX))
        m.w32(G_DEVICE, self.dev)                             # [0x6fbc5420]＝设备对象指针（FUN_6f0e3940/3970/3980 所读）

    @staticmethod
    def _realloc(mm, ab):
        old, size = mm.r32(ab), mm.r32(ab + 4)
        new = mm.alloc(size)
        if old:
            mm.w(new, mm.r(old, size))
        return 5, new

    @staticmethod
    def _memset(mm, ab):
        dst, val, n = mm.r32(ab), mm.r32(ab + 4), mm.r32(ab + 8)
        mm.w(dst, bytes([val & 0xFF]) * n)
        return 0, dst


def build_scene(rig, decl, md, slot_of):
    m = rig.m
    m.gl, m.basis = [], []
    screen = m.alloc(0x400)
    m.call(F_SCREEN_CTOR, ecx=screen)
    rect = m.alloc(16)
    m.wf(rect, 0.0, 0.0, 0.6, 0.8)
    m.call(F_COMMIT_BASE, args=(rect,), ecx=screen + 0xB4)
    m.w32(G_SCREEN, screen)
    m.w32(0x6FBB9D88, screen)                               # FUN_6f09be30 每帧回调所读「当前屏」全局（同指针）
    parent = m.alloc(0x200)
    m.call(F_FRAME_CTOR, args=(screen, 0, 0), ecx=parent)
    assert decl["parent_all_points"]
    m.call(F_SETALL, args=(screen + 0xB4, 1), ecx=parent + 0xB4)
    logo = m.alloc(0x200)
    m.call(F_SPRITE_CTOR, args=(parent, 0, 0), ecx=logo)
    m.call(F_SETPOINT, args=(slot_of[decl["my"]], parent + 0xB4, slot_of[decl["to"]], fbits(f32(decl["x"])), fbits(f32(decl["y"])), 1),
           ecx=logo + 0xB4)
    m.call(F_PUMP)
    pre = {"rect": m.rf(logo + 0xF8, 4), "valid": m.r32(logo + 0x108)}
    sprite = m.alloc(0x400)
    m.call(F_UBER_CTOR, ecx=sprite)
    uber = (m.r32(sprite), m.r32(m.r32(sprite) + 0x44), m.rf(sprite + 0x108, 9), m.rf(sprite + 0xC0, 3), m.rf(sprite + 0xE8))
    model, mdta = m.alloc(0x200), m.alloc(0x80)
    m.w32(sprite + 0x20, model)
    m.w32(model + 0x9C, mdta)
    m.w32(mdta + 8, *md["min_bits"])
    m.w32(mdta + 0x14, *md["max_bits"])
    m.w32(mdta + 0x20, *(fbits(f32(f32(bits_f(mx) + bits_f(mn)) * 0.5)) for mn, mx in zip(md["min_bits"], md["max_bits"])))
    m.w32(mdta + 0x2C, fbits(md["extent"]))
    m.call(F_INSTALL, args=(sprite, 0, 0xFFFFFFFF), ecx=logo)   # 真实内容安装（尾调槽57 入环）
    m.call(F_PUMP)
    post = {"rect": m.rf(logo + 0xF8, 4), "valid": m.r32(logo + 0x108)}
    fl_before = m.r32(logo + 0xC)
    m.call(0x6F0956B0, ecx=sprite, edx=logo)                # 真实相机附着体：[sprite+0x98]==0 ⇒ 即时返回
    post["cam_flags2_unchanged"] = (m.r32(logo + 0xC) == fl_before) and m.r32(sprite + 0x98) == 0
    m.w(G_CTX, b"\0" * 0x40)
    m.call(m.r32(m.r32(screen) + 0x24), args=(G_CTX,), ecx=screen)
    return {"screen": screen, "parent": parent, "logo": logo, "sprite": sprite, "model": model, "pre": pre, "post": post,
            "gl": list(m.gl), "basis": list(m.basis), "uber": uber}


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    dll, inst = argv[0], argv[1]
    say("probe_e0297_logo_framepath v1（零桥 capstone 结构断言＋uc_emu32 真实字节执行；只读盘面文件；不启动/不 attach 任何进程）")
    sha = hashlib.sha256(Path(dll).read_bytes()).hexdigest()
    say("Game.dll sha256 " + sha)
    if not A(sha == GAME_SHA, "目标二进制哈希核对＝%s" % GAME_SHA):
        return 1
    img = C.Img(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(uc.Machine(dll))
    for line in buf.getvalue().splitlines()[1:]:
        say(line)
    A(ok, "E0 uc_emu32 标定自检（与Logo无关的独立函数对拍：调用约定/映射/整数/浮点/x87 通路）")
    slot_of = structure(img)
    neg_conclusion(img)
    # ---- 语料 ----
    say("-- C 语料（MPQ 生效链 War3Patch>War3xLocal>War3x>war3；原始字段位型）--")
    tables = MPQ.explode_tables()
    decls = {}
    for name in (FDF_MAIN, FDF_CAMP):
        arch, data = MPQ.read_effective(inst, name, tables)
        say("  %s ← %s %dB sha256 %s" % (name, arch, len(data), hashlib.sha256(data).hexdigest()))
        d = fdf_logo_decl(data)
        decls[name] = d
        say("    Logo 帧：SetPoint %s,\"%s\",%s,%s,%s；父帧 SetAllPoints=%s；Width/Height=%s/%s；BackgroundArt=%s" % (
            d["my"], d["rel"], d["to"], d["x"], d["y"], d["parent_all_points"], d["width"], d["height"], d["background_art"]))
    models = []
    for name in MDX_CANDIDATES:
        try:
            arch, data = MPQ.read_effective(inst, name, tables)
        except Exception as ex:                              # 缺档如实记录
            say("  %s 读取失败：%s" % (name, ex))
            continue
        md = parse_mdx(data)
        md["name"], md["arch"], md["sha"] = name, arch, hashlib.sha256(data).hexdigest()
        models.append(md)
        say("  %s ← %s %dB sha256 %s" % (name, arch, len(data), md["sha"]))
        say("    chunks=%s" % " ".join("%s[%d]" % c for c in md["chunks"]))
        say("    MODL min=%s (位型 %s)  max=%s (位型 %s)  extent=%r" % (
            fmt(md["min"]), " ".join("%08x" % b for b in md["min_bits"]), fmt(md["max"]),
            " ".join("%08x" % b for b in md["max_bits"]), md["extent"]))
        for i, g in enumerate(md["geos"]):
            vs = [g["v"][3 * k:3 * k + 3] for k in range(len(g["v"]) // 3)]
            uvs = [g["uv"][2 * k:2 * k + 2] for k in range(len(g["uv"]) // 2)]
            say("    GEOS[%d] 顶点 %d：%s" % (i, len(vs), " ".join("(%s)" % ",".join("%.5f" % c for c in v) for v in vs)))
            say("    GEOS[%d] UV   %d：%s  extent 头=%s (半径,min,max)=%s 尾余=%dB" % (
                i, len(uvs), " ".join("(%s)" % ",".join("%g" % c for c in u) for u in uvs),
                [hex(x) for x in g.get("extent_head", [])], fmt(g["extent"]) if "extent" in g else "-", g.get("tail")))
        say("    SEQS=%s  MTLS=%s  TEXS=%s" % (md.get("seqs"), md.get("mtls"), md.get("tex")))
    A(len(models) >= 1, "C1 至少一份 Logo 模型可读")
    if models:
        md0 = models[0]
        A(all(m["min_bits"] == md0["min_bits"] and m["max_bits"] == md0["max_bits"] for m in models),
          "C2 两份候选模型 MODL 界位型一致 ⇒ 几何结论与「MainMenuLogo_V%d 版本化名→文件」解析结果无关")
        minx, maxx = bits_f(md0["min_bits"][0]), bits_f(md0["max_bits"][0])
        miny, maxy = bits_f(md0["min_bits"][1]), bits_f(md0["max_bits"][1])
        uv_ok = []
        for g in md0["geos"]:
            for k in range(len(g["v"]) // 3):
                vx, vy, u, v = g["v"][3 * k], g["v"][3 * k + 1], g["uv"][2 * k], g["uv"][2 * k + 1]
                uv_ok.append(abs(u - (vx - minx) / (maxx - minx)) < 1e-4 and abs(v - (maxy - vy) / (maxy - miny)) < 1e-4)
        A(uv_ok and all(uv_ok), "C3 语料 UV↔顶点为轴对齐仿射：u=(x−min.x)/(max.x−min.x)、v=(max.y−y)/(max.y−min.y)（v=0 在模型上沿；%d 顶点全合）" % len(uv_ok))
        for m_ in models:
            if not m_.get("tex"):
                continue
            tname = m_["tex"][0][1]
            try:
                arch, data = MPQ.read_effective(inst, tname, tables)
                blp = blp_alpha(data)
            except Exception as ex:                          # 读档/解压失败如实记录
                say("    贴图 %s 读取失败：%s" % (tname, ex))
                continue
            if not blp:
                say("    贴图 %s ← %s：非 BLP1 调色板+alpha 型（%dB sha256 %s），本件不解" % (tname, arch, len(data), hashlib.sha256(data).hexdigest()))
                continue
            w_, h_, alpha = blp
            m_["alpha_cov"] = []
            say("    贴图 %s ← %s %dB sha256 %s：BLP1 调色板型 %dx%d alpha 平面 sha256 %s" % (
                tname, arch, len(data), hashlib.sha256(data).hexdigest(), w_, h_, hashlib.sha256(alpha).hexdigest()))
            for thr in (8, 128):
                xs = [i % w_ for i, a in enumerate(alpha) if a > thr]
                ys = [i // w_ for i, a in enumerate(alpha) if a > thr]
                cov = ((min(xs) / w_, (max(xs) + 1) / w_, min(ys) / h_, (max(ys) + 1) / h_), sum(1 for a in alpha if a > thr)) if xs else (None, 0)
                m_["alpha_cov"].append((thr, cov))
                say("    alpha>%d 纹素 %d/%d；覆盖框(u0,u1,v0,v1)=%s" % (
                    thr, cov[1], w_ * h_, "(%.4f,%.4f,%.4f,%.4f)" % cov[0] if cov[0] else "空"))
        # ---- E 执行台读数 ----
        say("-- E 执行台（真实构造体→真实失效环→真实槽 9 绘制链；设备表 0x6f95d960＋OPENGL32 导入实参捕获）--")
        wmod = f32(bits_f(md0["max_bits"][0]) - bits_f(md0["min_bits"][0]))
        hmod = f32(bits_f(md0["max_bits"][1]) - bits_f(md0["min_bits"][1]))
        KX, KY = bits_f(img.words(0x6F97B49C, 1)[0]), bits_f(img.words(0x6F97B498, 1)[0])   # FUN_6f78a1d0 除数 0.8f/0.6f

        def trunc(x):
            return int(x)                                   # FUN_6f7712e0＝向零截断

        for name, label in ((FDF_MAIN, "主菜单"), (FDF_CAMP, "战役屏")):
            rig = Rig(dll)
            rig.m.seq_stand = md0["seqs"].index("Stand")
            m = rig.m
            sc = build_scene(rig, decls[name], md0, slot_of)
            decl = decls[name]
            scr, par, lg = sc["screen"], sc["parent"], sc["logo"]
            c0, c1, c2, c3 = sc["post"]["rect"]
            say("  [%s] 构造后 flags2/flags3：屏=%d/%d 父=%d/%d Logo=%d/%d；flags1 Logo=0x%x" % (
                label, m.r32(scr + 0xC), m.r32(scr + 0x10), m.r32(par + 0xC), m.r32(par + 0x10),
                m.r32(lg + 0xC), m.r32(lg + 0x10), m.r32(lg + 0xB0)))
            say("  [%s] 内容安装前：Logo 矩形=%s valid(+0x108)=%d" % (label, fmt(sc["pre"]["rect"]), sc["pre"]["valid"]))
            say("  [%s] 内容安装后：Logo 矩形 {c0 下,c1 左,c2 上,c3 右}=%s valid(+0x108)=%d" % (
                label, fmt(sc["post"]["rect"]), sc["post"]["valid"]))
            top = f32(0.6 + decl["y"])
            if decl["my"] == "TOPLEFT":
                e1, e3, e0 = f32(decl["x"]), f32(f32(decl["x"]) + wmod), f32(top - hmod)
            else:
                e3, e1, e0 = f32(0.8 + decl["x"]), f32(f32(0.8 + decl["x"]) - wmod), f32(top - hmod)
            exp_rect = [max(e0, 0.0), max(e1, 0.0), min(top, 0.6), min(e3, 0.8)]
            A(close(sc["post"]["rect"], exp_rect, 2e-6),
              "E1[%s] 提交矩形＝独立式对拍（W=max.x−min.x=%r H=%r；锚 y=0.6+%s=%r；上沿钳屏）⇒ %s" % (
                  label, wmod, hmod, decl["y"], top, fmt(exp_rect)))
            A(sc["pre"]["valid"] == 0 and sc["post"]["valid"] == 1,
              "E2[%s] 内容安装前矩形无效（零尺寸于锚点、提交门要求正面积）；安装后（槽57 入环再求值）有效" % label)
            A(sc["post"]["cam_flags2_unchanged"] and m.r32(lg + 0xC) == 0,
              "E2b[%s] 相机附着体 FUN_6f0956b0(真实体)对 Logo 帧即时返回（合成精灵+0x98=0＝无相机定义块）：帧 flags2 保持 0＝不走「收窄到本帧矩形」支" % label)
            A(len(sc["basis"]) == 1, "E3[%s] FUN_6f12f0a0（模型矩阵栈压入）被调 %d 次＝包围球过视锥剔除门后进入绘制" % (
                label, len(sc["basis"])))
            if not sc["basis"]:
                continue
            b = sc["basis"][0]
            A(sc["uber"][0] == VT_UBER and sc["uber"][1] == 0x6F183520 and close(sc["uber"][2], [1, 0, 0, 0, 1, 0, 0, 0, 1])
              and sc["uber"][3] == [0.0, 0.0, 0.0] and sc["uber"][4] == 1.0,
              "E3b[%s] CSpriteUber_（真实构造体）：主表=0x6f9647bc（vt+0x44=FUN_6f183520 取 [精灵+0xe8]）；位姿缺省＝3×3 恒等(+0x108)/位置零(+0xc0)/缩放 1.0(+0xe8)" % label)
            b = sc["basis"][0]
            A(close(b["basis"], [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]) and b["scale"] == 1.0,
              "E4[%s] 根基（FUN_6f182300 传入 FUN_6f12f0a0）＝恒等×scale 1.0，平移 (0,0,0)（CSpriteUber_ 构造缺省位姿）" % label)
            P = b["P"]
            is_ortho = (close(P[0:2] + P[4:6], [2.5, 0, 0, 10.0 / 3.0], 1e-6) and close([P[10], P[15]], [-0.002, 1.0], 1e-6)
                        and all(abs(P[i]) < 1e-9 for i in range(16) if i not in (0, 5, 10, 15)))
            A(is_ortho and close(b["A"], [1, 0, 0, 0, 1, 0, 0, 0, 1, c1 - 0.4, c0 - 0.3, 0], 1e-6),
              "E5[%s] 设备现场：投影＝glOrtho(−0.4,0.4,−0.3,0.3,−500,500)·z 翻转；视图基 A＝恒等旋转＋平移 (c1−0.4, c0−0.3, 0)=%s" % (
                  label, fmt([c1 - 0.4, c0 - 0.3, 0])))
            say("  [%s] OPENGL32 导入实参序列（到 Logo 根基压入止）：%s" % (label, " ".join(
                "%s(%s)" % (g[0], ",".join("%g" % x for x in g[1])) for g in b["gl"])))
            gl_ok = [g for g in b["gl"] if g[0] in ("glViewport", "glScissor", "glDepthRange")] == [
                ("glViewport", [0, 0, W_PX, H_PX]), ("glDepthRange", [0.0, 1.0]), ("glScissor", [0, 0, W_PX, H_PX])]
            A(gl_ok, "E6[%s] 到 Logo 绘制时止 OPENGL32 导入实参：glViewport(0,0,%d,%d)/glScissor 同矩形/glDepthRange(0,1) 各 1 次"
              "＝全屏（Logo 帧与其父帧均未收窄视口）" % (label, W_PX, H_PX))
            comp = m.alloc(64)
            m.call(F_COMPOSITE, ecx=comp)
            Cm = m.rf(comp, 16)
            A16 = b["A"][0:3] + [0] + b["A"][3:6] + [0] + b["A"][6:9] + [0] + b["A"][9:12] + [1]
            expC = [sum(A16[4 * r + k] * P[4 * k + c] for k in range(4)) for r in range(4) for c in range(4)]
            A(close(Cm, expC, 1e-5), "E7[%s] 设备现场复合（真实 FUN_6f0e3a10：视图基×投影）与独立式对拍：%s" % (label, fmt(Cm)))
            vx, vy, vw, vh = [g[1] for g in b["gl"] if g[0] == "glViewport"][-1]
            B, px, ndcs = b["basis"], [], []
            for g in md0["geos"]:
                for k in range(len(g["v"]) // 3):
                    v = g["v"][3 * k:3 * k + 3]
                    wv = [v[0] * B[0] + v[1] * B[3] + v[2] * B[6] + B[9], v[0] * B[1] + v[1] * B[4] + v[2] * B[7] + B[10],
                          v[0] * B[2] + v[1] * B[5] + v[2] * B[8] + B[11]]
                    clip = [wv[0] * Cm[r] + wv[1] * Cm[4 + r] + wv[2] * Cm[8 + r] + Cm[12 + r] for r in range(4)]
                    ndcs.append((clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]))
                    px.append((vx + (clip[0] / clip[3] + 1) / 2 * vw, vy + (clip[1] / clip[3] + 1) / 2 * vh))
            say("  [%s] GEOS 顶点落屏（%d×%d 视口像素，x 自左、y 自下）：x∈[%.2f, %.2f] y∈[%.2f, %.2f]；距顶 y∈[%.2f, %.2f]" % (
                label, W_PX, H_PX, min(p[0] for p in px), max(p[0] for p in px), min(p[1] for p in px),
                max(p[1] for p in px), H_PX - max(p[1] for p in px), H_PX - min(p[1] for p in px)))
            for m_ in models:
                for thr, cov in m_.get("alpha_cov", []):
                    if not cov[0]:
                        continue
                    u0, u1, v0, v1 = cov[0]
                    ax0, ax1 = minx + u0 * (maxx - minx), minx + u1 * (maxx - minx)
                    ay0, ay1 = maxy - v1 * (maxy - miny), maxy - v0 * (maxy - miny)
                    say("  [%s] 贴图 %s（%s 所引）alpha>%d 覆盖落屏（贴图行 0↔v=0 口径）：x∈[%.2f, %.2f] 距顶 y∈[%.2f, %.2f]" % (
                        label, m_["tex"][0][1], m_["arch"], thr, (c1 + ax0) / KX * W_PX, (c1 + ax1) / KX * W_PX,
                        H_PX - (c0 + ay1) / KY * H_PX, H_PX - (c0 + ay0) / KY * H_PX))
            exp_px = sorted((f32(c1 + g["v"][3 * k]) / KX * W_PX, f32(c0 + g["v"][3 * k + 1]) / KY * H_PX)
                            for g in md0["geos"] for k in range(len(g["v"]) // 3))
            got_px = sorted(px)
            A(close([x for t in got_px for x in t], [x for t in exp_px for x in t], 1e-5),
              "E8[%s] 顶点在 UI 域落位＝(c1+v.x, c0+v.y)（＝帧矩形左下角平移；像素＝UI 值÷0.8/÷0.6×宽高）对拍" % label)
            A(all(-1 <= n[0] <= 1 and -1 <= n[1] <= 1 for n in ndcs),
              "E9[%s] 全部顶点 NDC ∈[−1,1]＝Logo 完整在视口内、无顶点被裁；NDC x∈[%.4f,%.4f] y∈[%.4f,%.4f]" % (
                  label, min(n[0] for n in ndcs), max(n[0] for n in ndcs), min(n[1] for n in ndcs), max(n[1] for n in ndcs)))
            mb = m.alloc(48)
            m.wf(mb, *B)
            cull = m.call(F_CULL, args=(0,), ecx=sc["model"], edx=mb)[0]
            A(cull == 1, "E10[%s] 包围球剔除门 FUN_6f139ae0（真实体；平面表 0x6fbda468＋同一根基）＝%d（1＝可见）" % (label, cull))
            say("  [%s] 视锥平面表 0x6fbda468（帧局部域：原点=本帧布局矩形左下角；6×(a,b,c,d)，FUN_6f0d2830 复合行差提取）：%s" % (
                label, fmt(b["planes"])))

        # ---- X 对照：Logo 帧 flags2 bit0 置位（＝槽46/47 返回本帧矩形）会怎样 ----
        rig = Rig(dll)
        rig.m.seq_stand = md0["seqs"].index("Stand")
        m = rig.m
        sc = build_scene(rig, decls[FDF_MAIN], md0, slot_of)
        lg = sc["logo"]
        c0, c1, c2, c3 = sc["post"]["rect"]
        m.w32(lg + 0xC, m.r32(lg + 0xC) | 1)                 # 与 CScreenFrame 构造体同一写法 `or [reg+0xc], 1`
        m.gl, m.basis = [], []
        m.w(G_CTX, b"\0" * 0x40)
        m.call(m.r32(m.r32(sc["screen"]) + 0x24), args=(G_CTX,), ecx=sc["screen"])
        vps = [g[1] for g in m.gl if g[0] == "glViewport"]
        x0, y0 = trunc(f32(W_PX * f32(c1 / KX))), trunc(f32(H_PX * f32(c0 / KY)))
        x1, y1 = trunc(f32(W_PX * f32(c3 / KX))), trunc(f32(H_PX * f32(c2 / KY)))
        inside = [g["v"][3 * k] >= 0 and g["v"][3 * k + 1] >= 0 for g in md0["geos"] for k in range(len(g["v"]) // 3)]
        A(len(vps) == 3 and vps[1] == [x0, y0, x1 - x0, y1 - y0] and vps[2] == [0, 0, W_PX, H_PX],
          "X1 对照（Logo 帧 flags2 bit0 强制置位后重走槽 9）：glViewport 序列=%s ⇒ 本帧内容期间收窄为矩形像素 [%d,%d,%d,%d]"
          "（退出时恢复全屏），仅 %d/%d 顶点落在矩形内（原版 FDF 帧不走此支）" % (
              vps, x0, y0, x1 - x0, y1 - y0, sum(inside), len(inside)))
        if m.basis:
            b2 = m.basis[0]
            say("  对照读数：投影对角 %s；视图平移 %s（原点＝矩形左边、竖向居中于钳后矩形）" % (
                fmt([b2["P"][0], b2["P"][5]]), fmt(b2["A"][9:12])))
    say("-- 结论 --")
    say("OK %d/%d" % (OK[0], OK[0] + OK[1]))
    if len(argv) >= 3:
        Path(argv[2]).write_text("\n".join(OUT) + "\n", encoding="utf-8", newline="\n")
    return 0 if OK[1] == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
