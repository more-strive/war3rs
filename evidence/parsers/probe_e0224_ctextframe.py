# probe_e0224_ctextframe.py v1 — E-0224 CTextFrame 渲染参数化面（线B取证刀·纯转录探针）
# 任务（主菜单视觉闭合班·线B子窗，零 src）：
#   Q1 FUN_6f0da870 中段：字形 quad UV/颜色装配规则 + 全局分辨率缩放
#   Q2 TEXT 帧→字体参数映射：定义侧字段域→APPLY→运行侧 CTextFrame 字段域→CGxFont 装载链
#   Q3 行高/行进：FUN_6f0d0310 体 + 行进带 this+0x6c/+0x1c 写读带
#   Q4 断点偏好：FUN_6f0d8e40 断行优先规则
# 输入 raw（新增 3 份，subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a）：
#   out-20261113044528-e0224a-ctextframe-params-7vev.json   (31 体 + xrefs 6f17f870/6f051310)
#   out-20261113045249-e0224b-fontslot-writers-tj2a.json    (14 体 + 归体 ×4 + xrefs 6f09cea0)
#   out-20261113045502-e0224c-fontreg-callers-52yz.json     (4 体 + callees 6f099ac0)
# 复用在库 raw（只读消费，不重投）：
#   e217a(glyphtail: da870/d8e40/17f6e0/d7e30/db5c0/db920)、e0168f(measure: d8e40/cef10/cf130/cf4f0/cf810)、
#   e0111rd(aa2d0)、e109c(textset: aa130)、e0111rk(a9620)、e0111rf(17e9c0/cece0)、e0111rg(da630)、
#   e0111rh(d7e30)、e0111ri(d6e10)、e0111re(17f6e0/17f660)、e85a(6f074590/6f075cb0/6f0727e0)、
#   e85b(属性 setter 族/6f081920/6f081900/6f0819d0)、e0168d(6f0a9560)
# 用法: python -I probe_e0224_ctextframe.py <输出摘要.txt>
# 摘要确定性生成（无时间戳），双跑同哈希。敏感字面量一律 ord 构造（E-0150 换位污染纪律）。

import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW = os.path.normpath(os.path.join(HERE, "..", "raw"))

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

NEW_RAW = [
    "out-20261113044528-e0224a-ctextframe-params-7vev.json",
    "out-20261113045249-e0224b-fontslot-writers-tj2a.json",
    "out-20261113045502-e0224c-fontreg-callers-52yz.json",
]
REUSE_RAW = [
    "out-20261112130353-e217a-glyphtail-73wd.json",
    "out-20261112020119-e0168f-measure-90wu.json",
    "out-20261111084825-e0111rd-rendermod-textrender-ghgw.json",
    "out-20261111074045-e109c-textset-8r5i.json",
    "out-20261111085555-e0111rk-rendermod-fontflags-9994.json",
    "out-20261111085006-e0111rf-rendermod-layoutcore-kuum.json",
    "out-20261111085036-e0111rg-rendermod-engine-vllv.json",
    "out-20261111085054-e0111rh-rendermod-loop-i2v8.json",
    "out-20261111085127-e0111ri-rendermod-charloop-kunx.json",
    "out-20261111084939-e0111re-rendermod-fontdraw-rhft.json",
    "out-20261111014729-e85a-attr-callee1-ugih.json",
    "out-20261111014738-e85b-attr-callee2-aim1.json",
    "out-20261110142152-e82b-attr83-pxg4.json",
    "out-20261112015649-e0168d-followup-jnup.json",
    "out-20261111031720-e96b-fontreg-me0l.json",
    "out-20261111094634-e128a-fontglyph-xrefs-pu52.json",
    "out-20261112130814-e217b-glyph-prims-3a2n.json",
]


def collect_bodies(obj, out):
    if isinstance(obj, dict):
        ps = obj.get("pseudocode")
        if isinstance(ps, str):
            out.append((str(obj.get("address", "")), ps))
        for v in obj.values():
            collect_bodies(v, out)
    elif isinstance(obj, list):
        for v in obj:
            collect_bodies(v, out)


def load_raw(name):
    p = os.path.join(RAW, name)
    with open(p, "rb") as f:
        blob = f.read()
    data = json.loads(blob.decode("utf-8", errors="replace"))
    subjects = []

    def walk_sub(o):
        if isinstance(o, dict):
            sd = o.get("subject")
            if isinstance(sd, dict):
                d = sd.get("digest", {})
                if isinstance(d, dict) and "sha256" in d:
                    subjects.append((sd.get("name"), d["sha256"]))
            for v in o.values():
                walk_sub(v)
        elif isinstance(o, list):
            for v in o:
                walk_sub(v)

    walk_sub(data)
    flat = []
    collect_bodies(data, flat)
    merged = {}
    for a, ps in flat:
        if a not in merged or len(merged[a]) < len(ps):
            merged[a] = ps
    return {
        "sha256": hashlib.sha256(blob).hexdigest(),
        "subjects": subjects,
        "bodies": merged,
    }


def ord_s(s):
    return "".join(chr(c) for c in s.encode("utf-8"))


A = []  # (编号, 描述, ok)


def chk(no, desc, cond):
    A.append((no, desc, bool(cond)))


def has(body, *needles):
    return all(n in body for n in needles)


def main():
    pool = {}
    raw_meta = {}
    for name in NEW_RAW + REUSE_RAW:
        r = load_raw(name)
        raw_meta[name] = r
        for a, ps in r["bodies"].items():
            if a not in pool or len(pool[a]) < len(ps):
                pool[a] = ps

    B = lambda a: pool.get(a, "")

    # ---- 门禁：subject 逐份钉 Game.dll 哈希（新增 3 份） ----
    for i, name in enumerate(NEW_RAW, 1):
        subs = raw_meta[name]["subjects"]
        chk("G%d" % i, "%s subject 全部钉 Game.dll e04d1716（%d 份）" % (name[:24], len(subs)),
            len(subs) > 0 and all(s == GAME_SHA for _, s in subs))

    # ---- raw 体清单断言 ----
    seta = set(raw_meta[NEW_RAW[0]]["bodies"].keys())
    need_a = {"0x6f0d0310", "0x6f0da530", "0x6f0d0430", "0x6f092fd0", "0x6f0a9000", "0x6f0a92b0",
              "0x6f0a93e0", "0x6f0a9fc0", "0x6f0a9700", "0x6f0999d0", "0x6f0999b0", "0x6f0cf000",
              "0x6f0d0380", "0x6f17f2d0", "0x6f17eee0", "0x6f17fe40", "0x6f0e1200", "0x6f0ddeb0",
              "0x6f0e1bb0", "0x6f0e0380", "0x6f0d96a0", "0x6f0dd4f0", "0x6f0df830", "0x6f0deae0",
              "0x6f0dea40", "0x6f0d6dd0", "0x6f0dec10", "0x6f0db0c0", "0x6f0d9180", "0x6f0d8d80",
              "0x6f0cee40"}
    chk("A1", "e0224a 31 体地址集逐一对合", seta == need_a)
    setb = set(raw_meta[NEW_RAW[1]]["bodies"].keys())
    need_b = {"0x6f09cea0", "0x6f17fb40", "0x6f175f00", "0x6f175f10", "0x6f0a9e70", "0x6f0d73a0",
              "0x6f092c50", "0x6f0a9390", "0x6f0a9f70", "0x6f0a9fe0", "0x6f0aa2b0", "0x6f0aa210",
              "0x6f0aa280", "0x6f0aa240"}
    chk("A2", "e0224b 14 体地址集逐一对合", setb == need_b)
    setc = set(raw_meta[NEW_RAW[2]]["bodies"].keys())
    chk("A3", "e0224c 4 体=6f099ac0/6f0c0b40/6f175da0/6f2e50d0",
        setc == {"0x6f099ac0", "0x6f0c0b40", "0x6f175da0", "0x6f2e50d0"})

    # ============ Q3 行高/行进 ============
    d0310 = B("0x6f0d0310")
    chk("Q3-1", "FUN_6f0d0310 形状：ECX 非零恒等分支 + DAT_6fbbd358 缩放 + 0.5 半元舍入",
        has(d0310, "in_ECX != 0", "DAT_6fbbd358", "FUN_6f0d0430", "0.5"))
    d0380 = B("0x6f0d0380")
    chk("Q3-2", "FUN_6f0d0380 同构 X 轴（DAT_6fbbd354）",
        has(d0380, "in_ECX != 0", "DAT_6fbbd354", "FUN_6f0d0430", "0.5"))
    d0430 = B("0x6f0d0430")
    chk("Q3-3", "FUN_6f0d0430 = 符号 ±1.0 原语", has(d0430, "-1.0", "1.0") and len(d0430) < 220)
    da630 = B("0x6f0da630")
    chk("Q3-4", "FUN_6f0da630 写站：+0x6c←param_9 / +0x1c←max(+0x18,2.0/scale) / +0x18←param_1|FUN_6f0cf000",
        has(da630, "+ 0x6c) = param_9", "+ 0x1c) = fVar2", "2.0 / (float)", "+ 0x18) = param_1",
        "FUN_6f0cf000"))
    chk("Q3-5", "FUN_6f0da630 装配其余：+0x70 旗标 / +0x68 对齐 / +0x44 字体 / +0x88 参数12 / GxuFontUtil 0x5bf/0x5c1",
        has(da630, "+ 0x70) = param_10", "+ 0x68) = param_8", "+ 0x44) = param_5",
            "+ 0x88) = param_12", "GxuFontUtil.cpp", "0x5bf", "0x5c1"))
    d7e30 = B("0x6f0d7e30")
    chk("Q3-6", "FUN_6f0d7e30 首行基线 y=FUN_6f0d0310(+0x1c 取负 XOR 0x80000000)",
        has(d7e30, "in_ECX + 0x1c) ^ 0x80000000", "FUN_6f0d0310"))
    chk("Q3-7", "FUN_6f0d7e30 行进 = FUN_6f0d0310(+0x6c + +0x1c)",
        has(d7e30, "in_ECX + 0x6c) + *(float *)(in_ECX + 0x1c)"))
    chk("Q3-8", "FUN_6f0d7e30 对齐消费 +0x68：2→FUN_6f0d0380(-宽) / 1→宽×0.5",
        has(d7e30, "in_ECX + 0x68) == 2", "in_ECX + 0x68) == 1", "FUN_6f0d0380", "0.5"))
    chk("Q3-9", "FUN_6f0d7e30 断行/发射带：FUN_6f0d6e10(+0x1c,+0x3c,…,+0x70,+0x88)+FUN_6f0da870",
        has(d7e30, "FUN_6f0d6e10", "in_ECX + 0x3c", "in_ECX + 0x70", "in_ECX + 0x88", "FUN_6f0da870"))
    chk("Q3-10", "FUN_6f0d7e30 尾链：FUN_6f0db0c0/FUN_6f0d9180 + 门 +0x70&1→FUN_6f0d6650 + 引擎位 2 单行即止",
        has(d7e30, "FUN_6f0db0c0", "FUN_6f0d9180", "& 1) != 0", "FUN_6f0d6650", "& 2) != 0"))
    db0c0 = B("0x6f0db0c0")
    chk("Q3-11", "FUN_6f0db0c0 总高 = (行-1)×+0x6c + 行×+0x1c → +0x84；+0x74/+0x78 归一锚",
        has(db0c0, "in_ECX + 0x6c)", "in_ECX + 0x1c)", "+ 0x84) = local_8",
            "+ 0x74) =", "+ 0x78) ="))
    cf000 = B("0x6f0cf000")
    chk("Q3-12", "FUN_6f0cf000 = (int)CGxFont+0x1b0 / DAT_6fbbd358（引擎位4 FIXEDSIZE 高度源）",
        has(cf000, "+ 0x1b0)", "DAT_6fbbd358"))
    e1200 = B("0x6f0e1200")
    chk("Q3-13", "FUN_6f0e1200 face 度量：+0x46/+0x48/+0x44 直读 + +0x1b0←+0xa4 + +0x1c4 比例 + OUTLINE +0xa8-2",
        has(e1200, "short *)(iVar3 + 0x46)", "short *)(iVar3 + 0x48)", "ushort *)(iVar3 + 0x44",
            "+ 0x1b0) = *(undefined4 *)(in_ECX + 0xa4)", "+ 0x1c4) =",
            "in_ECX + 0xa8) = uVar2 - 2"))
    da530 = B("0x6f0da530")
    keyfmt = "DAT_6f95193c"
    chk("Q3-14", "FUN_6f0da530 创建链：键 sprintf DAT_6f95193c→+0xac / +0x1bc 请求高 / +0x1c0 钳 2.0/scale / +0xa4 钳 ≤0x20 / face FUN_6f0e1bd0→FUN_6f0e1200",
        has(da530, "+ 0xac,0x104", keyfmt, "+ 0x1bc) = param_3", "+ 0x1c0) = param_3",
            "+ 0xa4) = iVar1", "0x21", "FUN_6f0e1bd0", "FUN_6f0e1200"))

    # ============ Q2 字段域映射 ============
    a9000 = B("0x6f0a9000")
    chk("Q2-1", "CTextFrame 构造：双 vftable +0x00/+0xb4、+0x1f0←Ordinal_401(8B 旗标块)、三色 −1、+0x200=0xff000000、±1/64 影偏、+0x218=0、+0x224=1",
        has(a9000, "CTextFrame::vftable", "in_ECX[0x2d] = CTextFrame::vftable",
            "Ordinal_401(8,\"CTextFrame.cpp\",0x137", "in_ECX[0x7d] = 0xffffffff",
            "in_ECX[0x7e] = 0xffffffff", "in_ECX[0x7f] = 0xffffffff",
            "in_ECX[0x80] = 0xff000000", "in_ECX[0x84] = 0x3c75c28f", "in_ECX[0x85] = 0xbc75c28f",
            "in_ECX[0x86] = 0", "in_ECX[0x89] = 1"))
    chk("Q2-2", "池尺寸 0x240 断言（CTextFrame.cpp:0x1bc，FUN_6f0a9560 在库体）",
        has(B("0x6f0a9560"), "Ordinal_401(0x240,\"CTextFrame.cpp\",0x1bc"))
    a93e0 = B("0x6f0a93e0")
    chk("Q2-3", "FUN_6f0a93e0 旗标 OR：*(this+0x1f0) 块 {flags,mask} + 脏位组 +0x224/22c/230/23c + delta→FUN_6f0a9e70",
        has(a93e0, "in_ECX + 0x1f0)", "puVar1[1]", "+ 0x224) = 1", "+ 0x22c) = 1",
            "+ 0x230) = 1", "+ 0x23c) = 1", "FUN_6f0a9e70"))
    a9e70 = B("0x6f0a9e70")
    chk("Q2-4", "FUN_6f0a9e70 PASSWORDFIELD(0x100) delta → '*' 掩码串重建（FUN_6f0a9490(0x100)/FUN_6f0a9440，CTextFrame.cpp:0x2d7）",
        has(a9e70, "& 0x100) != 0", "in_ECX + 0x1ec)", "in_ECX + 0x1e8)", "FUN_6f0a9490(0x100)",
            "FUN_6f0a9440", "0x2d7"))
    a9f70 = B("0x6f0a9f70")
    chk("Q2-5", "FUN_6f0a9f70 字符间距写站 = 运行侧 +0x218（float）", has(a9f70, "+ 0x218) = param_1"))
    cea0 = B("0x6f09cea0")
    chk("Q2-6", "FUN_6f09cea0 字号写站 = 运行侧 +0x34（in_ECX[0xd]）+ vt+0x80 通知",
        has(cea0, "in_ECX[0xd]", "+ 0x80))(param_1)"))
    aa210 = B("0x6f0aa210"); aa280 = B("0x6f0aa280"); aa240 = B("0x6f0aa240")
    chk("Q2-7", "三色写站：+0x1f4 正常 / +0x1f8 高亮 / +0x1fc 禁用(+FUN_6f0a93e0(0x80))",
        has(aa210, "in_ECX + 500) =", "+ 0x23c) = 1"))
    chk("Q2-8", "高亮/禁用色写站对合", has(aa280, "+ 0x1f8) = *param_1", "FUN_6f0be300(1)"))
    chk("Q2-9", "禁用色写站 + 旗标 0x80 注入", has(aa240, "+ 0x1fc) = *param_1", "FUN_6f0a93e0(0x80)"))
    a9390 = B("0x6f0a9390")
    chk("Q2-10", "影色写站：+0x200 ARGB + +0x210/+0x214 影偏 + FUN_6f0a93e0(4)",
        has(a9390, "+ 0x200) = param_1", "+ 0x210) = *param_2", "+ 0x214) = param_2[1]",
            "FUN_6f0a93e0(4)"))
    a9fe0 = B("0x6f0a9fe0")
    chk("Q2-11", "影偏写站：+0x208/+0x20c（整数对）", has(a9fe0, "+ 0x208) = param_1", "+ 0x20c) = param_2"))
    aa2b0 = B("0x6f0aa2b0"); a9fc0 = B("0x6f0a9fc0")
    chk("Q2-12", "对齐写站：+0x21c（FUN_6f0aa2b0）/ +0x220（FUN_6f0a9fc0）+ +0x224 置脏",
        has(aa2b0, "+ 0x21c) = param_1", "+ 0x224) = 1"))
    chk("Q2-13", "对齐写站 +0x220 对合", has(a9fc0, "+ 0x220) = param_1", "+ 0x224) = 1"))
    a9620 = B("0x6f0a9620")
    chk("Q2-14", "FUN_6f0a9620 旗标合成：+0x224 缓存门/+0x228 缓存/+0x21c→8|0x10|0x20/+0x220→1|2|4/+0x1f0 解引用位移",
        has(a9620, "+ 0x224) == 0", "+ 0x228)", "in_ECX + 0x21c)", "in_ECX + 0x220)",
            "**(uint **)(in_ECX + 0x1f0)"))
    e9c0 = B("0x6f17e9c0")
    chk("Q2-15", "FUN_6f17e9c0 引擎位重映射全表（0x100→1/0x200→4/0x400→8/0x800→0x10/0x40→2/0x1000→0x200/0x2000→0x400/0x4000→0x800/0x8000→0x1000）",
        all(("& 0x%x" % src) in e9c0 for src in (0x100, 0x200, 0x400, 0x800, 0x40, 0x1000, 0x2000, 0x4000, 0x8000)))
    apply1 = B("0x6f092fd0")
    chk("Q2-16", "APPLY FUN_6f092fd0 序：SetText(+0x1e8→解析)→旗标(+0x1ec→FUN_6f0a93e0)→字号(+0x194→FUN_6f09cea0)",
        has(apply1, "FUN_6f096ac0", "FUN_6f0aa130", "in_ECX + 0x1ec) != 0", "FUN_6f0a93e0",
            "in_ECX + 0x194)", "FUN_6f09cea0", "in_ECX + 0x1f0) != 0.0", "FUN_6f0a9f70"))
    chk("Q2-17", "APPLY 定义侧掩码 +0x190 位面（0x90 影色/8 影偏/0x20 JustH/0x40 JustV/2|4|0x100 三色）",
        has(apply1, "& 0x90) != 0", "& 8) != 0", "& 0x20) != 0", "& 0x40) != 0", "& 2) != 0",
            "& 4) != 0", "& 0x100) != 0", "& 1) != 0"))
    def_seters = {
        "0x6f0820e0": ["+ 0x1e8", "TextFrameHandlers.cpp", "0x259", "0x25a"],
        "0x6f082000": ["in_ECX + 400) = *(uint *)(in_ECX + 400) | 1", "+ 0x194) = param_1"],
        "0x6f081fb0": ["| 2", "+ 0x198)", "+ 0x19c)", "+ 0x1a0)", "+ 0x1a4)"],
        "0x6f082040": ["| 0x20", "in_ECX + 500) = param_1"],
        "0x6f082140": ["| 0x40", "+ 0x1f8) = param_1"],
        "0x6f081c30": ["param_2 + 0x1ec) = uVar1"],
        "0x6f075cb0": ["FUN_6f051310", "+ 0x50) | 4", "+ 0x8c) = param_2", "+ 0x94) = param_3"],
        "0x6f08e260": ["font name needed!", "param_2 + 0x14c) = (float)fVar4"],
        "0x6f08e400": ["param_2 + 0x154) ="],
    }
    for addr, needles in def_seters.items():
        chk("Q2-18/%s" % addr[2:], "定义侧写站 %s 字段域" % addr, has(B(addr), *needles))
    c90 = B("0x6f081c90")
    chk("Q2-19", "FUN_6f081c90 token 分派：0x16d FontHeight→FUN_6f082000 / 0x17c CharSpacing→def+0x1f0 float",
        has(c90, "0x16d", "FUN_6f082000", "0x17c", "param_2 + 0x1f0) = (float)fVar1"))
    aa2d0 = B("0x6f0aa2d0")
    chk("Q2-20", "槽66 FUN_6f0aa2d0 消费：+0x1ec 显示串门/+0x204 旧柄 FUN_6f0a9490(0x100) 密码门/三色选色/+0xac alpha/+0x218 间距入参/FUN_6f17f6e0→+0x204",
        has(aa2d0, "+ 0x1ec) != 0", "+ 0x204) != 0", "FUN_6f04f1a0", "FUN_6f0a9490(0x80)",
            "FUN_6f0a9700", "FUN_6f0be360(1)", "+ 0x1fc)", "+ 0x1f8)", "+ 0xac)",
            "+ 0x218)", "FUN_6f0a9620", "FUN_6f0999d0", "FUN_6f0999b0", "FUN_6f17f6e0",
            "+ 0x204) = uVar3", "+ 0x23c) = 0"))
    aa130 = B("0x6f0aa130")
    chk("Q2-21", "SetText FUN_6f0aa130 运行侧三写 +0x1e4/+0x1e8/+0x1ec + 脏位 22c/230/224/23c + FUN_6f0bd630(1)",
        has(aa130, "+ 0x1e8)", "+ 0x1e4)", "+ 0x1ec) = uVar3", "+ 0x22c) = 1", "+ 0x230) = 1",
            "+ 0x224) = 1", "+ 0x23c) = 1", "FUN_6f0bd630(1)"))
    reg = B("0x6f17f870")
    fmt_needle = ord_s("%s-%d-%f")
    chk("Q2-22", "FUN_6f17f870 注册体：键 fmt %s-%d-%f（ord-needle）/FUN_6f17f2d0 查/FUN_6f17eee0 插/FUN_6f0cebd0 建/FUN_6f17fe40 释放/钳 ≤1.0",
        has(reg, fmt_needle, "FUN_6f17f2d0", "FUN_6f17eee0", "FUN_6f0cebd0", "FUN_6f17fe40", "1.0 <= local_120"))
    f2d0 = B("0x6f17f2d0")
    chk("Q2-23", "FUN_6f17f2d0 注册表查找：Ordinal_590 哈希 + Ordinal_508 串比 + 桶步 +0xc",
        has(f2d0, "Ordinal_590", "Ordinal_508", "+ 0x1c)", "+ 0x24)"))
    c99ac0 = B("0x6f099ac0")
    chk("Q2-24", "FUN_6f099ac0 = FUN_6f17f870 薄包装", has(c99ac0, "FUN_6f17f870(param_1);") and len(c99ac0) < 120)
    c0b40 = B("0x6f0c0b40")
    chk("Q2-25", "FUN_6f0c0b40（SimpleRender 字体设置）：+0x90 高 × +0x60 缩放→FUN_6f17f870→+0x8c 柄；旧柄 FUN_6f04f1a0 释放",
        has(c0b40, "+ 0x90) = param_2", "+ 0x60) * *(float *)(in_ECX + 0x90)", "+ 0x8c) = iVar1",
            "FUN_6f04f1a0", "FUN_6f0bf960"))
    d75a0 = B("0x6f175da0")
    chk("Q2-26", "FUN_6f175da0 默认字体表初始化：DAT_6fbe3b74 柄表 × DAT_6f96439c 高度表→FUN_6f17f870",
        has(d75a0, "DAT_6fbe3b74", "DAT_6f96439c", "FUN_6f78a310", "FUN_6f17f870"))
    e50d0 = B("0x6f2e50d0")
    chk("Q2-27", "FUN_6f2e50d0 屏带字体：FUN_6f17f870(0x3c23d70a=0.01f)→DAT_6fbe55a0",
        has(e50d0, "0x3c23d70a", "DAT_6fbe55a0", "FUN_6f324ad0", "Ordinal_509"))
    f00 = B("0x6f175f00"); f10 = B("0x6f175f10")
    chk("Q2-28", "默认高/宽回退表：FUN_6f175f00→DAT_6fbe3b74[idx] / FUN_6f175f10→DAT_6f96439c+idx*4",
        has(f00, "DAT_6fbe3b74") and has(f10, "DAT_6f96439c"))
    d9d0 = B("0x6f0999d0"); d9b0 = B("0x6f0999b0")
    chk("Q2-29", "槽66 帧高解析 FUN_6f0999d0：+0x34>0 直取 / +0x30→FUN_6f17fb40 / +0x20 父链 / FUN_6f175f10 回退",
        has(d9d0, "+ 0x34)", "+ 0x30)", "FUN_6f17fb40", "+ 0x20)", "FUN_6f175f10"))
    chk("Q2-30", "槽66 帧宽/柄解析 FUN_6f0999b0：+0x30 直取 / +0x20 父链 / FUN_6f175f00 回退",
        has(d9b0, "+ 0x30)", "+ 0x20)", "FUN_6f175f00"))
    fb40 = B("0x6f17fb40")
    chk("Q2-31", "FUN_6f17fb40 = FUN_6f0cf000()+FUN_6f78a2d0(0,v)（字体像素高/全局缩放）",
        has(fb40, "FUN_6f0cf000", "FUN_6f78a2d0"))

    # ============ Q1 发射体中段 ============
    da870 = B("0x6f0da870")
    chk("Q1-1", "缩放常量：字体 +0x1b0/+0xa4 经 ctx+0x44 读 + fVar22=FUN_6f0d0310/像素高 + fVar3=ctx+0x88 间距",
        has(da870, "+ 0x44) + 0x1b0)", "+ 0x44) + 0xa4)", "FUN_6f0d0310", "+ 0x88)"))
    chk("Q1-2", "FIXEDCOLOR（引擎位8）门：预填每顶点色 = ctx+0x2c 基色（FUN_6f0deae0 容量+FUN_6f0d6dd0 2^n）",
        has(da870, "& 8", "FUN_6f0deae0", "FUN_6f0d6dd0", "+ 0x2c)"))
    chk("Q1-3", "|c 染色：基色 alpha（ctx+0x2f）覆写进局部色（FIXEDCOLOR 门内跳过）",
        has(da870, "+ 0x2f)", "CONCAT13"))
    chk("Q1-4", "|r 复位：*param_3 ← ctx+0x2c 基色", has(da870, "*(uint *)(iVar15 + 0x2c)"))
    chk("Q1-5", "kerning 对：引擎位0x10 门 → FUN_6f0d7870（NONPROPORTIONAL）/ FUN_6f0d76d0（比例）",
        has(da870, "& 0x10) == 0", "FUN_6f0d76d0", "FUN_6f0d7870"))
    chk("Q1-6", "x 推进 = (kern + 间距项)×fVar22 + 非斜体半元舍入（FUN_6f0d0430×0.5）",
        has(da870, "fVar22", "FUN_6f0d0430", "0.5"))
    chk("Q1-7", "顶点池 12B/顶点 ×4（FUN_6f0d3560）+ 色数组 4B×4 + 页数组（FUN_6f0dea40）",
        has(da870, "FUN_6f0d3560", "FUN_6f0dea40", "* 0xc)", "* 4)"))
    chk("Q1-8", "UV 装配：GLYPHBITMAPDATA {+0x48,+0x4c,+0x50,+0x54} 四值→四角（FUN_6f0e0380 索引确保后）",
        has(da870, "FUN_6f0e0380", "+ 0x50)", "+ 0x48)", "+ 0x4c)", "+ 0x54)",
            "+ 0xc + iVar14 * 8)"))
    chk("Q1-9", "斜体引擎位0x80 门：顶点终化分派（非斜体角偏置 DAT_6fbbd38c/390/394/398）",
        has(da870, "& 0x80) == 0", "DAT_6fbbd38c", "_DAT_6fbbd390", "DAT_6fbbd394", "DAT_6fbbd398"))
    chk("Q1-10", "设备带一次性全局 FUN_6f0e2da0（DAT_6fbbd388 门）", has(da870, "DAT_6fbbd388", "FUN_6f0e2da0"))
    chk("Q1-11", "字形缓存槽 FUN_6f0dd110（+0x3c 非空门）+ 页计数 local_28[]", has(da870, "FUN_6f0dd110", "+ 0x3c)"))
    chk("Q1-12", "修饰解析 FUN_6f0d8780 双禁用参（& 0x800/& 0x1000）", has(da870, "& 0x800", "& 0x1000"))
    chk("Q1-13", "字形右承载 +0x40×fVar22 加到四角 x", has(da870, "+ 0x40)", "fVar22"))
    d9180 = B("0x6f0d9180")
    chk("Q1-14", "索引化尾 FUN_6f0d9180：count/4 四边形 × 6 索引（DAT_6fb665b4/b8/bc 模板 + i×4）",
        has(d9180, ">> 2", "* 6", "DAT_6fb665b4", "DAT_6fb665b8", "DAT_6fb665bc", "+ 0x4c)",
            "+ 0x50)"))
    d6650 = B("0x6f0d6650")
    chk("Q1-15", "斜体尾处理 FUN_6f0d6650（引擎位1，E-0128 既档）在库复核", "& 0x80" in d6650)
    d76d0 = B("0x6f0d76d0")
    chk("Q1-16", "FUN_6f0d76d0 缓存键 (size<<16|char) + +0x1c4 缩放 + ceil + 命中 [6]&2→[7]",
        has(d76d0, "<< 0x10 |", "+ 0x1c4)", "ceil", "[6] & 2", "[7]"))
    d7870 = B("0x6f0d7870")
    chk("Q1-17", "FUN_6f0d7870 等宽对表：char1<<16|char2 双桶 {+0x38,+0x40} + 回退 face 步进折半",
        has(d7870, "<< 0x10 |", "+ 0x38)", "+ 0x40)", "FUN_6f0ddeb0"))
    ddeb0 = B("0x6f0ddeb0")
    chk("Q1-18", "FUN_6f0ddeb0 缓存探查：+0x24 掩码哨兵 +0xffffffff / 桶 +0x1c / 键 *node 与 node[5]",
        has(ddeb0, "+ 0x24) == 0xffffffff", "+ 0x1c)", "[5] == *param_2"))
    e1bb0 = B("0x6f0e1bb0")
    chk("Q1-19", "FUN_6f0e1bb0 = CGxFont+0x24 getter（FT face 柄）", has(e1bb0, "+ 0x24)") and len(e1bb0) < 140)

    # ============ Q4 断点偏好 ============
    d8e40 = B("0x6f0d8e40")
    chk("Q4-1", "FUN_6f0d8e40 逐码点：FUN_6f0d8780 返 2（行断）立即返回＝硬断优先",
        has(d8e40, "FUN_6f0d8780", "iVar5 == 2"))
    chk("Q4-2", "空白站：字面空格 0x20 置 bVar3 + iswspace 逐码点 + 首个非空白前站记录（local_18/local_20）",
        has(d8e40, "iswspace", "0x20", "bVar3"))
    chk("Q4-3", "回退裁剪门 param_1 & 0x40（NOWRAP 引擎位 2→0x40 复合域）+ FUN_6f0501a0 前瞻吞尾空白",
        has(d8e40, "& 0x40) == 0", "FUN_6f0501a0", "iswspace"))
    chk("Q4-4", "末站扫尾：Ordinal_506+FUN_6f0d8780 返 2 再进一并吞行断", has(d8e40, "Ordinal_506"))
    d8d80 = B("0x6f0d8d80")
    chk("Q4-5", "FUN_6f0d8d80 尾随空白裁剪（iswspace 站计数→裁剪位）", has(d8d80, "iswspace", "FUN_6f0501a0"))
    d6e10 = B("0x6f0d6e10")
    chk("Q4-6", "FUN_6f0d6e10 编排：FUN_6f0db5c0 测宽→等宽门→FUN_6f0d8e40 断点→FUN_6f0d8d80 裁→FUN_6f0db920 复测",
        has(d6e10, "FUN_6f0db5c0", "FUN_6f0d8e40", "FUN_6f0d8d80", "FUN_6f0db920"))
    db5c0 = B("0x6f0db5c0")
    chk("Q4-7", "FUN_6f0db5c0 测宽：分母 CGxFont+0xa4、X 缩放 DAT_6fbbd354 除（斜体 0x80 门免）、CJK DAT_6fbbd35c 分支 +0x34",
        has(db5c0, "+ 0xa4)", "DAT_6fbbd354", "& 0x80", "DAT_6fbbd35c", "+ 0x34)"))
    chk("Q4-8", "FUN_6f0db5c0 无宽度即整段（param_1==0→FUN_6f0cf000）/ FIRST 逐字累计超宽即止",
        has(db5c0, "FUN_6f0cf000", "FUN_6f0d8780"))

    # ============ xref/归体 ============
    import re
    data_a = json.loads(open(os.path.join(RAW, NEW_RAW[0]), "rb").read().decode("utf-8", errors="replace"))
    xref_lists = []
    for r in data_a.get("results", []):
        if r.get("call", {}).get("tool") == "xrefs":
            sc = r["result"].get("structuredContent", {})
            nr = sc.get("normalized_result")
            if isinstance(nr, list):
                xref_lists.append(nr)
    chk("X1", "xrefs 0x6f17f870 = 恰 4 站 {0x6f099ae7,0x6f0c0bdb,0x6f175dd2,0x6f2e5114}",
        any(sorted(x) == sorted(["0x6f099ae7", "0x6f0c0bdb", "0x6f175dd2", "0x6f2e5114"]) for x in xref_lists))
    data_b = json.loads(open(os.path.join(RAW, NEW_RAW[1]), "rb").read().decode("utf-8", errors="replace"))
    resb = []
    resolves = {}
    xref_cea0 = None
    for r in data_b.get("results", []):
        tool = r.get("call", {}).get("tool")
        sc = r["result"].get("structuredContent", {})
        nr = sc.get("normalized_result")
        if tool == "resolve_containing_procedure":
            proc = nr.get("procedure", {})
            resolves[nr.get("query_address")] = (proc.get("address"), proc.get("name"), proc.get("found"))
        elif tool == "xrefs":
            xref_cea0 = nr
    chk("X2", "归体四站：099ae7→6f099ac0 / c0bdb→6f0c0b40 / 175dd2→6f175da0 / 2e5114→6f2e50d0",
        resolves.get("0x6f099ae7", ("", "", False))[0] == "0x6f099ac0"
        and resolves.get("0x6f0c0bdb", ("", "", False))[0] == "0x6f0c0b40"
        and resolves.get("0x6f175dd2", ("", "", False))[0] == "0x6f175da0"
        and resolves.get("0x6f2e5114", ("", "", False))[0] == "0x6f2e50d0")
    chk("X3", "xrefs 0x6f09cea0 = 11 站（apply 带 0x6f093296 + 消费带 0x6f0aa9d7/0x6f0b0xxx×6/0x6f0b3062/0x6f0b3777/0x6f0b5065）",
        xref_cea0 == ["0x6f093296", "0x6f0aa9d7", "0x6f0b051b", "0x6f0b0535", "0x6f0b054f",
                      "0x6f0b0569", "0x6f0b0583", "0x6f0b05a6", "0x6f0b3062", "0x6f0b3777", "0x6f0b5065"])
    data_c = json.loads(open(os.path.join(RAW, NEW_RAW[2]), "rb").read().decode("utf-8", errors="replace"))
    chk("X4", "0x6f051310 全档引用普查 523 站（e0224a raw xref）",
        len(xref_lists) >= 2 and isinstance(xref_lists[1], list) and len(xref_lists[1]) == 523)

    # ---- 摘要 ----
    L = []
    L.append("# E-0224 CTextFrame 渲染参数化面 摘要（线B取证刀·纯转录，确定性生成）")
    L.append("# identity: Game.dll sha256=%s" % GAME_SHA)
    L.append("# jobs: evidence/jobs/job-e0224a-ctextframe-params.json / job-e0224b-fontslot-writers.json / job-e0224c-fontreg-callers.json")
    for name in NEW_RAW:
        L.append("# raw(+): %s sha256=%s" % (name, raw_meta[name]["sha256"]))
    for name in REUSE_RAW:
        L.append("# raw(reuse): %s sha256=%s" % (name, raw_meta[name]["sha256"]))
    L.append("# 本摘要逐条均可在上列 raw 的 pseudocode 字面复核；未决不落码。")
    L.append("")
    L.append("== 断言（%d/%d PASS）==" % (sum(1 for _, _, ok in A if ok), len(A)))
    for no, desc, ok in A:
        L.append("[%s] %s %s" % ("PASS" if ok else "FAIL", no, desc))
    L.append("")

    L.append("== Q1 发射体 FUN_6f0da870 中段定谳 ==")
    L.append("""1. 顶点组织：每字形 4 顶点 ×12B（C3Vector 池 FUN_6f0d3560/Ordinal_405 重分配）+ 每角 4B 色（当前色 dword）+
   非 FIXEDCOLOR 页旗标数组（FUN_6f0deae0=VCImVector/FUN_6f0dea40=C2Vector，RTTI 串在 raw）。
2. 页预分配：发射前先全程 FUN_6f0d8780 扫一遍字符串，FUN_6f0dd110() 取缓存槽（node+0x3c 非空才计），
   按页计数 local_28[page] 后逐页 FUN_6f0d3560/FUN_6f0dea40/(非FIXEDCOLOR)FUN_6f0deae0 容量确保。
3. 颜色装配：维护当前色 dword（初值 = d7e30 传入 ctx+0x2c 基色）；|c → 新 ARGB，其 alpha 字节恒取基色
   ctx+0x2f（FIXEDCOLOR 引擎位 8 门内不改）；|r → 复位 ctx+0x2c；每字形把当前色写 4 份进色数组。
   FIXEDCOLOR（引擎位 8）路径在发射前把基色预填全部页色数组（每节点 +0x30 数组 ←ctx+0x2c）。
4. UV 装配：每字形 FUN_6f0e0380（索引数组确保）后，从 GLYPHBITMAPDATA 节点读 {+0x50,+0x48,+0x4c,+0x54}
   四个值，两两成对写入 4 角 UV 槽（+i*8 步进）——即 atlas 子矩形四分量，UV 无逐角独立值。
5. x 推进：advance×全局缩放 fVar22 = FUN_6f0d0310 出值 / 字体+0x1b0（=像素高，FUN_6f0e1200 写 +0x1b0←+0xa4）；
   kerning：引擎位 0x10（NONPROPORTIONAL）走 FUN_6f0d7870 对表（char1<<16|char2，双桶 {+0x38,+0x40}，
   miss 回退 face 步进折半），否则 FUN_6f0d76d0（键 (size<<16)|char，命中 [6]&2→[7]，miss 算后 ceil 入缓存，
   步进 = 原始宽 + +0x1c4×值，原始宽 CJK(DAT_6fbbd35c) 分支用 node+0x34、否则 node+0x28 取整+钳 node[10]）；
   字符间距项 = (int)((字体+0xa4 + 舍入项) × ctx+0x88) × 单位（ctx+0x88 = 运行侧 +0x218 字符间距 float，
   FUN_6f0a9f70 写）；非斜体（引擎位 0x80 门）对 x 推进做 ±0.5 半元舍入（FUN_6f0d0430=符号 ±1.0）。
   另有字形 +0x40 值 ×fVar22 加到四角 x（右承载修正）。
6. y 与角偏置：设备带一次性查询 FUN_6f0e2da0（DAT_6fbbd388 门）取四角偏置与 -0.5 基準
   （DAT_6fbbd38c/390/394/398：设备带 +4==0 时为 -0.5，否则 0.0）；非斜体路径把四角 x/y 终化到
   绝对坐标（成对写 {+0x24,+0}, {+0x18,+0xc} 两 x 边 与 y 边含 FUN_6f0d0310 出值（行高缩放））；
   斜体（&0x80）路径跳过角偏置（顶点保留原始几何，尾处理 FUN_6f0d6650 z 切变在引擎位 1 尾段）。
7. 索引化尾 FUN_6f0d9180：每 run 每页 count>>2 个四边形 ×6 索引，索引模板 DAT_6fb665b4/b8/bc
   （3 dword 高低半字 + i×4 步进）＝标准两三角 quad 索引形；+0x4c/+0x48 容量确保（2^n 对齐）。
8. 全局分辨率缩放：DAT_6fbbd358=Y 轴/DAT_6fbbd354=X 轴（FUN_6f0d0310/FUN_6f0d0380 同构体），
   ctx 存在时恒等（布局已在设备像素）；字体像素高 = FUN_6f0e1200: round(+0x1c0) 钳 ≤0x20，
   OUTLINE 位（+0x1b8&1）时 +0xa8=+0xa4-2。""")
    L.append("")

    L.append("== Q2 TEXT 帧→字体参数映射定谳 ==")
    L.append("""双对象模型（本刀新定谳）：FDF 属性处理器写「定义侧记录」（TextFrameHandlers.cpp 域），
APPLY FUN_6f092fd0（走查器 FUN_6f095a50 派发，E-0111 增补既档）把定义侧字段经运行侧 setter 写进
CTextFrame 运行对象（CTextFrame.cpp 域，0x240B，池 FUN_6f0a9560）。两侧 +0x1ec/+0x1f0 语义不同源，
E-0111 事实③「偏移同源互证」应读作结构镜像，非同一对象。

定义侧字段域（属性处理器写站，E-0083 表 type 6）：
  FontHeight 0x16d → FUN_6f082000: +0x190|=1, +0x194=float
  FontColor 0x16c/FontHighlightColor 0x16e/FontDisabledColor 0x16f → FUN_6f081fb0/6f082020/6f081fd0:
      +0x190 位 2/4/0x100，RGBA float 对 +0x198..1a4 / +0x1a8..1b4 / +0x1b8..1c4
  FontShadowColor 0x173 → FUN_6f082090: +0x1c8..1d4（+0x1d8 对）；FontShadowOffset 0x174 → FUN_6f081e90: +0x1e0,+0x1e4
  FontCharSpacing 0x17c → FUN_6f081c90: +0x1f0=float（无掩码位）
  FontFlags 0x17b → FUN_6f081c30: FUN_6f081920（8 名表 0x6f959c98 strtok/strcmp）→ +0x1ec=dword
  FontJustificationH 0x170 → FUN_6f081d30→FUN_6f082040: +0x190|=0x20, +0x1f4
  FontJustificationV 0x171 → FUN_6f081de0→FUN_6f082140: +0x190|=0x40, +0x1f8
  Text 0x1d8 → FUN_6f081f50→FUN_6f0820e0: +0x1e8=intern（断言 TextFrameHandlers.cpp:0x259/0x25a）
  FrameFont 0x17d（FRAME 型）→ FUN_6f074590→FUN_6f075cb0: FUN_6f051310(名)+def+0x50|=4+def+0x8c=高+def+0x94=OUTLINE 旗
  Font 0x16b（type 32 SIMPLEMESSAGEFRAME）→ FUN_6f08e260: FUN_6f051310(名)+def+0x14c=高；影色 0x173→FUN_6f08e400: +0x154=ARGB 包

APPLY FUN_6f092fd0 序（ECX=定义侧，param_2=运行侧经隐式 ECX 交 setter）：
  基座 FUN_6f092c50 → 影色(+0x90 门)→FUN_6f0a9390 → 字距(+0x1f0!=0)→FUN_6f0a9f70
  → Text(+0x1e8→FUN_6f096ac0 域解析→FUN_6f0aa130 SetText) → FontFlags(+0x1ec→FUN_6f0a93e0)
  → 影偏(+8 门→FUN_6f0a9fe0) → JustH(+0x20 门→FUN_6f0a9fc0) → JustV(+0x40 门→FUN_6f0aa2b0)
  → 高亮色(+4 门→FUN_6f0aa280) → 禁用色(+0x100 门→FUN_6f0aa240) → 字号(+1 门→FUN_6f09cea0)

运行侧 CTextFrame 字段域（构造 FUN_6f0a9000 + setter 全集）：
  +0x00 主 vtable 0x6f95b050；+0xb4 次 vtable（双写）
  +0x34 字号 float（FUN_6f09cea0：变值才写 + vt+0x80 通知；APPLY 从定义侧 +0x194 来）
  +0x1e4 长 / +0x1e8 intern / +0x1ec 显示指针（SetText FUN_6f0aa130 三写+脏位 22c/230/224/23c+FUN_6f0bd630(1)）
  +0x1f0 →8B 旗标块 {flags,mask}（Ordinal_401(8,"CTextFrame.cpp",0x137)；FUN_6f0a93e0 |= 入参|块[1]，delta→FUN_6f0a9e70）
  +0x1f4/+0x1f8/+0x1fc 三态色（构造 −1；FUN_6f0aa210/6f0aa280/6f0aa240）
  +0x200 影色（构造 0xff000000；FUN_6f0a9390 同步 +0x210/+0x214 影偏 float 对，构造 ±0.015625=±1/64）
  +0x204 结果/柄槽（构造 0；槽66 写返回值）；+0x208/+0x20c 影偏整数对（FUN_6f0a9fe0）
  +0x218 字符间距 float（构造 0；FUN_6f0a9f70——非字体指针）
  +0x21c JustV / +0x220 JustH（FUN_6f0aa2b0/FUN_6f0a9fc0；+0x224 旗标缓存置脏）
  +0x224 旗标缓存脏位（构造 1）/ +0x228 缓存值（FUN_6f0a9620：脏则由 +0x21c(→8|0x10|0x20)+0x220(→1|2|4)
      +块 flags（1→0x40,4→0x100,8→0x200,0x10→0x400,0x20→0x800,0x400→0x1000,0x800→0x2000,0x1000→0x4000,0x2000→0x8000）
      合成后缓存）
  槽66 FUN_6f0aa2d0：+0x1ec 门→次面取矩形→选色（+0x1fc/+0x1f8 双路）→+0xac alpha 合并→
      FUN_6f0a9620 旗标→FUN_6f0999d0/6f0999b0 帧高/柄→FUN_6f17f6e0→+0x204；密码掩码 FUN_6f0a9490(0x100)→FUN_6f0a9440；
      灰化 FUN_6f0a9700（亮度 = R×0x1c+G×0x97+B×0x4d >>8 灰）

旗标位链（E-0111 既档+本刀全表）：FDF FontFlags → FUN_6f0a9620 复合（对齐 nibble + 旗标×0x40 平移）
  → FUN_6f17e9c0 引擎位（0x40→2 NOWRAP 单行、0x800→0x10 NONPROPORTIONAL 等宽、0x4000→0x800 禁色、
  0x8000→0x1000 禁行断、0x100→1/0x200→4/0x400→8；引擎位 4 在 FUN_6f0da630 决定行高源：
  位 0 → 帧高（槽66 FUN_6f0999d0 链），位 4 → FUN_6f0cf000()=CGxFont+0x1b0/DAT_6fbbd358 面像素高）
  PASSWORDFIELD(0x100) 不进位链：FUN_6f0a9e70 在旗标 delta 含 0x100 时按 +0x1e4 容量重建 '*' 掩码串。

CGxFont 装载链（E-0096/E-0128/E-0150 既档+本刀补体）：
  FUN_6f17f870(name;height)：键 sprintf("%s-%d-%f",name,高,缩放≤1.0)→FUN_6f17f2d0 查（Ordinal_590 哈希+Ordinal_508 串比）
  →miss FUN_6f17eee0 插（节点 {+8 哈希,+0x1c intern 名} stpl）→FUN_6f0cebd0(缩放,旗) 建 CGxFont
  →FUN_6f0da530：键入 +0xac、+0x1bc 请求高、+0x1c0=max(高,2.0/scale)、+0xa4=min(round(+0x1c0),0x20)、
    +0x1b8=旗、face=FUN_6f0e1bd0（+0xa0）→FUN_6f0e1200：+0xa8=+0xa4(OUTLINE 位时 −2)、
    +0x1b0←+0xa4、+0x1b4 哈希、+0x1c4=FT 比例（y_ppem/unitsPerEm 面，+0x46/+0x48/+0x44 直读 FT_Face）
  注册表 4 写入侧（xref 全量恰 4）：FUN_6f099ac0（薄包装）/FUN_6f0c0b40（SimpleRender：+0x60 缩放×+0x90 高→+0x8c 柄）/
  FUN_6f175da0（默认字体表 DAT_6fbe3b74 × 高度表 DAT_6f96439c）/FUN_6f2e50d0（屏带 0.01 高→DAT_6fbe55a0）""")
    L.append("")

    L.append("== Q3 行高/行进定谳 ==")
    L.append("""1. FUN_6f0d0310(x)（Y 轴）/FUN_6f0d0380(x)（X 轴）同构：this(ECX) 非零 → 恒等返回 x；
   零 → x×DAT_6fbbd358(354) 后 FUN_6f0d0430(±1.0 符号)×0.5 半元舍入取整——即「无上下文时按全局
   分辨率缩放并取整，有上下文时恒等」的双模原语。布局带（d7e30/d6e10/da870）内 this=ctx 恒非零→恒等。
2. 行高源：ctx+0x18 = FUN_6f0da630 param_1（＝FUN_6f17f6e0 param_3＝槽66 FUN_6f0999d0 链：
   帧+0x34 字号>0 直取 → 帧+0x30 字体柄→FUN_6f17fb40=CGxFont+0x1b0/DAT_6fbbd358 → +0x20 父链递归
   → DAT_6f96439c 默认高表）；引擎位 4（FIXEDSIZE）改取 FUN_6f0cf000()=CGxFont+0x1b0/DAT_6fbbd358。
   ctx+0x1c（行高）= max(ctx+0x18, 2.0/DAT_6fbbd358)（FUN_6f0da630 写）。
3. 行进：FUN_6f0d7e30 逐行 y -= FUN_6f0d0310(ctx+0x6c + ctx+0x1c)（恒等→行进 = ctx+0x6c + ctx+0x1c）；
   ctx+0x6c = FUN_6f0da630 param_9 ＝ FUN_6f17f6e0 → FUN_6f0cece0 第 5 参 ＝ 槽66 路径恒 0（行距 0）。
   首行基线 y = FUN_6f0d0310(取负 ctx+0x1c) = −行高。
4. 总高：FUN_6f0db0c0 = (行−1)×ctx+0x6c + 行×ctx+0x1c → ctx+0x84；x/y 归一锚 ctx+0x74/+0x78
   （FUN_6f0e3ab0 设备尺寸出参，对齐 ctx+0x68: 2→右 +0x3c、1→中 ×0.5）。
5. 写读带闭合：+0x1c 写=FUN_6f0da630（装配），读=d7e30 首行/行进、d9180 无、db0c0 总高；
   +0x6c 写=FUN_6f0da630 param_9（槽66 恒 0），读=d7e30 行进、db0c0 总高。
   E-0217 未决④/P1 线二沿留「line_advance 显式入参」的取证前置自此闭合。""")
    L.append("")

    L.append("== Q4 断点偏好定谳 ==")
    L.append("""FUN_6f0d6e10 编排：FUN_6f0db5c0 测宽（返回吞字节数）→等宽分支（全串恰容→0 断点）→
FUN_6f0d8e40(旗, 出参) 断点 + FUN_6f0d8d80 尾随空白裁 + FUN_6f0db920 复测。

FUN_6f0d8e40 规则（无断点表，逐码点扫描）：
1. 硬断优先：FUN_6f0d8780 返 2（\\n\\r|n|N）→ 立即以当前位置返回（行断字节不含）。
2. 软断站：字面空格（code==0x20）置 saw-space；逐码点 iswspace（UTF-8 FUN_6f0501a0 宽字面）；
   「非空白→空白」迁移站记录（站偏移 local_18，站字节序 local_20）——即最后一个词首站。
3. 贪心首超后回退：FUN_6f0db5c0 逐字累计宽度先超 param 宽→FUN_6f0d8e40 优先返回最后词首站
   （回退裁剪门 param_1 & 0x40（复合旗标 NOWRAP 域）置位时不回退=当前站硬切）。
4. 站后空白吞除：FUN_6f0501a0 前瞻连续 iswspace 一次跳过；串尾站特殊：扫到尾仍空白→整段返回；
   尾站扫尾 Ordinal_506+FUN_6f0d8780 返 2 时把行断字节并入吞除。
5. FUN_6f0d8d80：对断点前缀再数尾随空白站（返回裁剪后字节序/长度）。
6. 测宽 FUN_6f0db5c0：逐码点 FUN_6f0d8780 解析（色/复位/行断跳过不计宽），advance=缓存查
   （FUN_6f0dd110→GLYPHBITMAPDATA +0x28 取整/CJK +0x34）+ kerning 同 Q1；累计×(像素高比) 后
   ceil 总宽 ÷ DAT_6fbbd354（斜体 &0x80 免除）出参；param 宽 0 → FUN_6f0cf000() 默认。
现实现（raster.rs layout_line 贪心首超不回退）与原版差异＝原版有「最后词首站回退+站后空白吞除」，
与 E-0111 markup_walk「贪心首超」记载的产品化决策相容但需知原版多两级。""")
    L.append("")

    L.append("== 未决 ==")
    L.append("""a) 槽66→FUN_6f17f6e0→FUN_6f0cece0→FUN_6f0da630 隐式 ECX 链（字体对象进 ctx+0x44）的装载指令
   未逐指令核取（Ghidra usercall 隐参）；ctx+0x44 读 +0xa4/+0x1b0 为 CGxFont 字段已证，装载点推断级。
b) 运行侧 +0x30（字体柄）写入方未取证（候选=vt+0x80 通知链/FUN_6f09cea0 通知面）；FUN_6f0999d0
   「+0x30→FUN_6f17fb40」分支的 ECX 供给未逐指令核。
c) FUN_6f0a9620 的 slot66 调用实参面（Ghidra 渲染 uVar3 进 ECX 与 +0x224 缓存门字段域矛盾；
   按 FUN_6f0a9000/FUN_6f0a93e0 字段域判定 this=CTextFrame，uVar3 判 Ghidra usercall 渲染伪影——
   汇编级核取未做）。
d) FUN_6f0e1200 中 FUN_6f0d0430 调用返回值在伪码中被丢弃（x87 栈伪影），实际落点字段未定。
e) FUN_6f7712e0（0x6f7712e0）一处体两用形态（e1200 哈希建 / d7e30 行数查）未开示。
f) 运行期面（字形缓存命中/顶点池增长/COM 排序）不触及；kerning FUN_6f0d8370/FUN_6f7c1xxx FreeType
   包装带内部（E-0150 未决②沿）。""")
    L.append("")
    L.append("# end")

    txt = "\n".join(L) + "\n"
    outp = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
        os.path.normpath(os.path.join(HERE, "..", "summaries")), "e0224-ctextframe-params.txt")
    with open(outp, "w", encoding="utf-8", newline="\n") as f:
        f.write(txt)
    h = hashlib.sha256(txt.encode("utf-8")).hexdigest()
    npass = sum(1 for _, _, ok in A if ok)
    print("asserts: %d/%d PASS" % (npass, len(A)))
    print("summary: %s" % outp)
    print("summary sha256: %s" % h)
    if npass != len(A):
        for no, desc, ok in A:
            if not ok:
                print("FAIL: %s %s" % (no, desc))
        sys.exit(1)


if __name__ == "__main__":
    main()
