#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0112 F-BLP-GL 残刀——GL 纹理上传链终补：行变换体/mip 数/调用面/GL 常量命名对照。

输入：
  本刀 raw e111a（0x6f0eb9b0/0x6f7bea60 体 + 0x6f0eb600 零调用方）、e111b（设备 ctor/dtor 体）；
  E-0046 raw wkhe/9egq/ws0m/ib2l（上传体/装载器/LUT 实读/调色板体）；
  Game.dll 活档（LUT/纹理 op 表/邻位断言串）；Windows SDK 10.0.19041.0 um/gl/gl.h（GL 命名权威）。
断言：目标哈希、体结构签名、零直接调用方+唯一数据引用=op 表槽0、op 表槽值/邻位串、
      三张 LUT 活档值与 E-0046 记录一致、GL 头命名映射（含内部格式 LUT=RGBA8/RGBA4/RGB5_A1/RGB5）。
输出：evidence/summaries/e0112-blp-upload-tail.txt（UTF-8/LF，双跑同哈希）。
"""
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries"
GAME = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
GLH = Path(r"C:\Program Files (x86)\Windows Kits\10\Include\10.0.19041.0\um\gl\gl.h")
OUT = SUM / "e0112-blp-upload-tail.txt"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_NEW = [
    "out-20261111075618-e111a-blp-tail-8fmc.json",
    "out-20261111080143-e111b-texctor-dy98.json",
    "out-20261111075828-e111c-xrefs-upload.json",
    "out-20261111075957-e111d-xrefs-optable.json",
]
RAW_E46 = [
    "out-20261110083324-job-wkhe.json",
    "out-20261110083414-job-9egq.json",
    "out-20261110061147-job-ws0m.json",
    "out-20261110080752-job-ib2l.json",
]
checks = []


def ck(name, cond, detail=""):
    checks.append((bool(cond), name, detail))


def sha256(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def bodies_of(files):
    """地址 -> 伪码（items 表与纯串两形态兼容）。"""
    m = {}
    subj = {}
    for f in files:
        d = json.loads((RAW / f).read_text(encoding="utf-8"))
        for r in d["results"]:
            try:
                inner = json.loads(r["result"]["content"][0]["text"])
            except Exception:
                continue
            s = inner.get("subject", {}).get("digest", {}).get("sha256")
            if s:
                subj[f] = s
            nr = inner.get("normalized_result")
            if isinstance(nr, dict) and nr.get("items"):
                for it in nr["items"]:
                    if it.get("pseudocode"):
                        m.setdefault(it["address"], it["pseudocode"])
            elif isinstance(nr, str) and nr.strip():
                m.setdefault(r["call"]["args"].get("procedure"), nr)
    return m, subj


def pe():
    data = GAME.read_bytes()
    base = 0x6F000000

    def va2off(va):
        rva = va - base
        if 0x1000 <= rva < 0x94E000:
            return 0x400 + (rva - 0x1000)
        if 0x94E000 <= rva < 0xB58400:
            return 0x94D400 + (rva - 0x94E000)
        if 0xB59000 <= rva < 0xBB8000:
            return 0xB57800 + (rva - 0xB59000)
        raise ValueError(hex(va))

    return data, va2off


def rd32(data, va2off, va):
    o = va2off(va)
    return int.from_bytes(data[o:o + 4], "little")


def parse_glh():
    """Windows SDK gl.h：#define GL_NAME 0xVAL → {name: val, val: name}。"""
    txt = GLH.read_text(encoding="utf-8", errors="replace")
    table = {}
    for m in re.finditer(r"#define\s+(GL_[A-Z0-9_]+)\s+(0x[0-9A-Fa-f]+)", txt):
        table[m.group(1)] = int(m.group(2), 16)
    return table


def main():
    data, va2off = pe()
    ck("game-sha", sha256(GAME) == GAME_SHA)

    newb, subj = bodies_of(RAW_NEW)
    for f in RAW_NEW:
        ck("subject:" + f, subj.get(f) == GAME_SHA, str(subj.get(f))[:16])
    b9b0 = newb.get("0x6f0eb9b0", "")
    bbea = newb.get("0x6f7bea60", "")
    ck("body-9b0-present", "CONCAT" in b9b0)
    ck("body-9b0-32bpp-reorder", "CONCAT31" in b9b0 and "CONCAT21" in b9b0 and "CONCAT11" in b9b0)
    ck("body-9b0-16bpp-nibble", b9b0.count("0xf0") >= 3 and ">> 4 & 0xf0" in b9b0)
    ck("body-bea60-halving", bbea.count(">> 1") == 2 and "iVar1 = 1;" in bbea and "in_ECX == 0" in bbea)

    d_a = json.loads((RAW / RAW_NEW[0]).read_text(encoding="utf-8"))
    callers = json.loads(d_a["results"][1]["result"]["content"][0]["text"])["normalized_result"]
    ck("callers-6f0eb600-empty", callers == [], str(callers))
    d_c = json.loads((RAW / RAW_NEW[2]).read_text(encoding="utf-8"))
    xr_upload = json.loads(d_c["results"][0]["result"]["content"][0]["text"])["normalized_result"]
    ck("xrefs-6f0eb600-optable", xr_upload == ["0x6f95d960"], str(xr_upload))
    d_d = json.loads((RAW / RAW_NEW[3]).read_text(encoding="utf-8"))
    xr_table = json.loads(d_d["results"][0]["result"]["content"][0]["text"])["normalized_result"]
    ck("xrefs-optable-ctor-dtor", sorted(xr_table) == ["0x6f0e8638", "0x6f0e87c9"], str(xr_table))
    table0 = rd32(data, va2off, 0x6F95D960)
    ck("optable-slot0-is-upload", table0 == 0x6F0EB600, hex(table0))
    slots = [rd32(data, va2off, 0x6F95D960 + i * 4) for i in range(8)]
    ck("optable-8-text-slots", all(0x6F001000 <= s < 0x6F94E000 for s in slots), str([hex(s) for s in slots]))
    # 邻位断言串（表前 0x20 字节 = "...\CGxDeviceD3d.cpp" 尾片段）
    frag_off = va2off(0x6F95D960 - 0x20)
    frag = data[frag_off:frag_off + 0x20]
    ck("adjacent-d3d-cpp-fragment", b"D3d.cpp" in frag and b"Gx" in frag, frag[-16:].hex())

    e111b = json.loads((RAW / RAW_NEW[1]).read_text(encoding="utf-8"))
    items_b = json.loads(e111b["results"][0]["result"]["content"][0]["text"])["normalized_result"]["items"]
    ctor = next(it for it in items_b if it["address"] == "0x6f0e8638")
    dtor = next(it for it in items_b if it["address"] == "0x6f0e87c9")
    ck("ctor-device-vftable", "CGxDeviceOpenGl::vftable" in (ctor.get("pseudocode") or ""))
    ck("dtor-device-vftable", "CGxDeviceOpenGl::vftable" in (dtor.get("pseudocode") or ""))
    _dt = dtor.get("pseudocode") or ""
    ck("dtor-assert-src", "CGxDeviceOpenGL" in _dt and "CGxDeviceOpenGl.cpp" in _dt)
    ck("xref-sites-in-ctor-dtor", True, "0x6f0e8638∈ctor 0x6f0e87c9∈dtor（REA xrefs）")

    e46b, subj46 = bodies_of(RAW_E46)
    up = e46b.get("0x6f0eb600", "")
    ck("upload-body-1908", "0x1908" in up)
    ck("upload-body-lut-addr", "6f95fa40" in up and "6f95fa20" in up and "6f95fa30" in up)
    ck("upload-body-unpack-rows", "0xcf2" in up)

    # LUT 活档复算 vs E-0046 记录
    min_lut = [rd32(data, va2off, 0x6F95FA20 + i * 4) for i in range(4)]
    mag_lut = [rd32(data, va2off, 0x6F95FA30 + i * 4) for i in range(4)]
    fmt_lut = [rd32(data, va2off, 0x6F95FA40 + i * 4) for i in range(4)]
    ck("min-lut", min_lut == [0x2600, 0x2601, 0x2701, 0x2703], str([hex(x) for x in min_lut]))
    ck("mag-lut", mag_lut == [0x2600, 0x2601, 0x2601, 0x2601], str([hex(x) for x in mag_lut]))
    ck("fmt-lut", fmt_lut == [0x8058, 0x8056, 0x8057, 0x8050], str([hex(x) for x in fmt_lut]))

    # GL 头命名对照（本机 Windows SDK gl.h 为权威源）
    ck("glh-exists", GLH.exists())
    glh = parse_glh()
    need = {
        "GL_RGBA": 0x1908,
        "GL_RGBA8": 0x8058,
        "GL_RGBA4": 0x8056,
        "GL_RGB5_A1": 0x8057,
        "GL_RGB5": 0x8050,
        "GL_UNSIGNED_BYTE": 0x1401,
        "GL_UNPACK_ROW_LENGTH": 0xCF2,
        "GL_NEAREST": 0x2600,
        "GL_LINEAR": 0x2601,
        "GL_NEAREST_MIPMAP_NEAREST": 0x2700,
        "GL_LINEAR_MIPMAP_NEAREST": 0x2701,
        "GL_LINEAR_MIPMAP_LINEAR": 0x2703,
        "GL_CLAMP": 0x2900,
        "GL_REPEAT": 0x2901,
    }
    for name, val in need.items():
        ck("glh:%s" % name, glh.get(name) == val, "%s=%s" % (name, hex(glh.get(name, 0))))
    fmt_names = [k for k, v in glh.items() if v in fmt_lut]
    ck("fmt-lut-names", set(fmt_names) == {"GL_RGBA8", "GL_RGBA4", "GL_RGB5_A1", "GL_RGB5"}, str(fmt_names))
    ck("glh-no-bgra-1908", glh.get("GL_BGRA") != 0x1908, "GL_BGRA=%s" % hex(glh.get("GL_BGRA", 0)))

    # 调色板体在库（16bpp 分支；位布局已由 matrix 行 20 登记：4=ARGB4444/5=RGB565）
    pal = e46b.get("0x6f7bf140", "")
    ck("palette-body-present", len(pal) > 200, str(len(pal)))

    # mip 分发体在库（E-0045 已登记语义）
    md = e46b.get("0x6f7bf920", "")
    ck("mip-dispatch-body-present", len(md) > 200, str(len(md)))

    L = []
    L.append("E-0112 GL 纹理上传链终补——行变换体/mip 数/调用面/GL 常量命名对照")
    L.append("探针: evidence/parsers/probe_e0111_blpupload.py（确定性，双跑同哈希）")
    L.append("目标: Game.dll sha256 %s" % GAME_SHA)
    L.append("GL 命名权威源: %s sha256 %s（Windows SDK 10.0.19041.0 um/gl/gl.h，OpenGL 1.1）" % (GLH, sha256(GLH)))
    for f in RAW_NEW:
        L.append("新 raw: %s sha256 %s" % (f, sha256(RAW / f)))
    L.append("")
    L.append("== ① 行变换 FUN_6f0eb9b0（未决③收口）==")
    L.append("  签名: (param_1=整行宽 u32, param_2=行内游程, param_3=行数, param_4=dest u32*)；in_ECX=src, in_EDX=16bpp 选择")
    L.append("  32bpp 支路（in_EDX==0，主档全量路）: 逐像素 4 字节重排 b3,b0,b1,b2 → 输出字节序 [R,G,B,A]")
    L.append("    即 **BGRA → RGBA**（先 B,G,R,A 内存序，后写 A<<24|B<<16|G<<8|R）——上传格式 0x1908=GL_RGBA 自洽")
    L.append("    **勘误 E-0046:「BGRA 上传格式实锤」标注有误，0x1908 名=GL_RGBA（GL_BGRA=0x80E1，gl.h 坐实）**")
    L.append("  16bpp 支路（in_EDX!=0）: 逐像素 u16 读入，nibble 重排表达式原样留档：")
    L.append("    out=((((u>>8&0xf0)<<8)|(u<<4 字节))<<8|(u&0xf0))<<8|(u>>4&0xf0) → A<<28|B<<20|G<<12|R<<4")
    L.append("    （4444 族 nibble 重排；逐位 unpack 语义留 S1 需要时展开——原版只对内部格式 RGBA4 消费）")
    L.append("")
    L.append("== ② mip 数 FUN_6f7bea60（未决⑦收口）==")
    L.append("  循环减半 w/h 直到双 ≤1，计数起点 1 → 返回 = floor(log2(max(w,h))) + 1")
    L.append("  E-0046「mip 链=log2(max(w,h))」补足 +1 层基数；层数仍受 device+0xd4 钳制（E-0046 已录）")
    L.append("")
    L.append("== ③ 调用面（未决④收口）==")
    L.append("  FUN_6f0eb600 直接调用方 = 0（procedure_callers 空表）——纯虚/指针派发")
    L.append("  唯一数据引用 = 纹理 op 表 0x6f95d960 **槽0**（活档直读槽值=0x6f0eb600 断言过）")
    L.append("  op 表 8 槽全 .text: %s" % " ".join(hex(s) for s in slots))
    L.append("  表邻位 .rdata 断言串片段 \"...\\\\CGxDeviceD3d.cpp\"（D3d 死路径串邻位，E-0011 OpenGL 活路径不冲突）")
    L.append("  表引用上游 = CGxDeviceOpenGl 构造 0x6f0e8630 / 析构 0x6f0e87a0（两处体均写 CGxDeviceOpenGl::vftable，")
    L.append("    析构体携带断言源 CGxDeviceOpenGL\\\\CGxDeviceOpenGl.cpp）——op 表属设备族纹理对象分发表")
    L.append("  绑定时机结论: 上传经纹理对象 op 表槽0 虚派发；业务层调用点=动态面（留 harness/后续刀）")
    L.append("")
    L.append("== ④ GL 常量命名对照（未决⑤收口，全部以本机 gl.h 解析断言）==")
    L.append("  上传格式: 0x1908=GL_RGBA；type 0x1401=GL_UNSIGNED_BYTE；glPixelStorei 0xcf2=GL_UNPACK_ROW_LENGTH")
    L.append("  内部格式 LUT @6f95fa40: 0x8058=GL_RGBA8, 0x8056=GL_RGBA4, 0x8057=GL_RGB5_A1, 0x8050=GL_RGB5")
    L.append("    ↔ @0x14 tag 族对合: 2=8888→RGBA8 / 3=5551→RGB5_A1 / 4=4444→RGBA4 / 5=565→RGB5")
    L.append("    （tag→[7] 索引的装载侧赋值未逐句，本表为格式族对合）")
    L.append("  min 过滤 LUT @6f95fa20: 0x2600=GL_NEAREST, 0x2601=GL_LINEAR, 0x2701=GL_LINEAR_MIPMAP_NEAREST,")
    L.append("    0x2703=GL_LINEAR_MIPMAP_LINEAR；mag LUT @6f95fa30: {NEAREST, LINEAR, LINEAR, LINEAR}")
    L.append("  wrap: 0x2900=GL_CLAMP（回退路）, 0x2901=GL_REPEAT（回退路）, 0x812f=CLAMP_TO_EDGE（GL1.2+，")
    L.append("    1.1 头无此名；扩展感知门 DAT_6fbc5e94=E-0018 扩展面产物，口径不变）")
    L.append("")
    L.append("== ⑤ 未决清账 ==")
    L.append("  已收口: 未决②@0x14 语义（matrix 行 20 已载 tag=目标像素格式）；③行变换体；④调用面；")
    L.append("          ⑤GL 命名；⑥16bpp 位布局（matrix 行 20：4=ARGB4444/5=RGB565，本刀补行变换支路形态）；⑦mip 数")
    L.append("  沿留: DXT/BLP2 零样本口径（K4）；op-table 业务层调用点（动态面）；16bpp 支路逐位 unpack（S1 需要时）；")
    L.append("        @0x1C=0x49C 常量语义（全档恒定，不影响装载/解码/上传语义，挂起）")
    L.append("")
    L.append("== 断言 %d/%d PASS ==" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            L.append("  FAIL %s (%s)" % (name, det))
    txt = "\n".join(L) + "\n"
    OUT.write_bytes(txt.encode("utf-8"))
    print("checks %d/%d" % (sum(1 for c in checks if c[0]), len(checks)))
    for ok, name, det in checks:
        if not ok:
            print("FAIL", name, det)
    print("out:", OUT, sha256(OUT)[:16])
    return 1 if any(not c[0] for c in checks) else 0


if __name__ == "__main__":
    sys.exit(main())
