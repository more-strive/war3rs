# E-0225 零桥字节探针（纯本地读，零 REA、零进程注入）
# 面向：D:/code/GameCode/war3rs/testdata/WarcraftIIIFrozenThrone/Game.dll
# 用途：
#   A. 身份钉定 sha256 == e04d1716...7b09d0c3a
#   B. DAT_6fb66230 内容 dump 与分类（FUN_6f090e30 未中回退静态表，E-0094 事实⑤）
#   C. 0x6f95a4a0 33 项装配分发表对合（E-0188 摘要 27+6 值逐 dword 断言）
#   D. E8 rel32 直调扫描：33 注册表工厂+默认工厂+4 构造体样本+TEXT 包装（E-0168 42 锚）
#      —— 工厂被调语义（面①）：表外直调计数
#   E. 单元串扫描：无包装 7 型候选编译单元（EditBox/Highlight/TextButton/SimpleMessageFrame/...）
#      + 阳性对照 CTextFrame.cpp（E-0168）/IFDFile.cpp（E-0052）/FrameDef.cpp/SetupFrame.cpp（E-0188）
#   F. (v1.1) 0x6f95a4a0 与 DAT_6fb66230 的 39 槽全景 + 空洞断言（[27..32]==0；[38] 包装表==0）
#      + DAT_6fb66230 逐槽标注（E-0052 包装映射嵌入：FrameDef.cpp 行↔包装地址）
# 输出：deterministic 文本（无时间戳），stdout；双跑同 sha256 方可登记。
# 版本：v1.1 (E-0225, 2026-11-13；v1 新增 F 节并把 C 节断言改为 27+空洞+6 分段)

import hashlib
import json
import re
import struct
import sys

GAME = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
EXPECT_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# E-0015 主表 33 型 {名, 工厂}（0x6f956ee8 表序=注册序）
FACTORIES = [
    ("BASE", 0x6F0775A0), ("FRAME", 0x6F077620), ("CONTROL", 0x6F0776A0),
    ("BUTTON", 0x6F077720), ("SPRITE", 0x6F076820), ("MESSAGE", 0x6F077830),
    ("TEXT", 0x6F0777B0), ("BACKDROP", 0x6F0768A0), ("TEXTBUTTON", 0x6F076920),
    ("CHECKBOX", 0x6F0769A0), ("EDITBOX", 0x6F076A20), ("SLIDER", 0x6F076AA0),
    ("SCROLL", 0x6F076B20), ("SCROLLBAR", 0x6F076BA0), ("RADIOGROUP", 0x6F076C20),
    ("LISTBOXITEM", 0x6F076CA0), ("LISTBOX", 0x6F076DA0), ("STATUSBAR", 0x6F076D20),
    ("HIGHLIGHT", 0x6F076E20), ("MODEL", 0x6F076EA0), ("DIALOG", 0x6F076F20),
    ("MENU", 0x6F076FA0), ("POPUPMENU", 0x6F077020), ("CHATDISPLAY", 0x6F0770A0),
    ("TEXTAREA", 0x6F077120), ("LISTBUTTON", 0x6F0771A0), ("SIMPLETOP", 0x6F077220),
    ("SIMPLEFRAME", 0x6F0772A0), ("SIMPLEGRID", 0x6F077320), ("SIMPLEBUTTON", 0x6F0773A0),
    ("SIMPLECHECKBOX", 0x6F077420), ("SIMPLESTATUSBAR", 0x6F0774A0),
    ("SIMPLEMESSAGEFRAME", 0x6F077520),
]
DEFAULT_FACTORY = 0x6F073BC0
MAIN_TABLE_VA = 0x6F956EE8

# E-0052 构造目标样本（面③ 桥 job 的零桥侧对照）
CTOR_SAMPLES = {
    0x6F06F570: "BASE ctor(id 0)",
    0x6F06F750: "FRAME ctor(id 1)",
    0x6F07FE00: "CONTROL/BUTTON ctor(id 2/3)",
    0x6F06FBF0: "SIMPLEFRAME ctor(id 0x1b)",
}

# E-0008c 屏幕描述符表构建函数列（0x6fb69040 表）
SCREEN_BUILDERS = [
    0x6F2A4630, 0x6F2A2ED0, 0x6F2A45B0, 0x6F2A2D50, 0x6F2A3260, 0x6F2A3160,
    0x6F2A28C0, 0x6F2A3E00, 0x6F2A35E0, 0x6F2A3A60, 0x6F2A3C70, 0x6F2A29C0,
    0x6F2A39E0, 0x6F2A3760, 0x6F2A2BD0, 0x6F2A4730, 0x6F2A3BF0, 0x6F2A33E0,
    0x6F2A3660, 0x6F2A4520, 0x6F2A3AE0, 0x6F2A3360, 0x6F2A2840, 0x6F2A4400,
]
SCREEN_TABLE_VA = 0x6FB69040

# E-0188 摘要：0x6f95a4a0 前 27 项 + 0x6f95a524 六项（27+6=33）
ASM_TABLE_VA = 0x6F95A4A0
ASM_TABLE_EXPECT = [
    0x6F092A80, 0x6F092A90, 0x6F092C50, 0x6F092E60, 0x6F092E70, 0x6F092F70,
    0x6F092FD0, 0x6F0932B0, 0x6F093690, 0x6F093730, 0x6F0937D0, 0x6F093A60,
    0x6F093C10, 0x6F093CA0, 0x6F093E40, 0x6F093EF0, 0x6F094010, 0x6F094110,
    0x6F094210, 0x6F0943D0, 0x6F094510, 0x6F0945A0, 0x6F0946D0, 0x6F0947A0,
    0x6F094840, 0x6F094920, 0x6F094960,
    0x6F0949B0, 0x6F094A00, 0x6F094A80, 0x6F094B50, 0x6F094BA0, 0x6F094BE0,
]

# E-0168 事实⑤：TEXT 运行时包装 FUN_6f0a9560（CTextFrame.cpp:0x1bc 0x240B）E8 调用点 42
TEXT_WRAPPER = 0x6F0A9560
TEXT_WRAPPER_EXPECT_E8 = 42

DAT_6FB66230_VA = 0x6FB66230

# E-0052 摘要二：FrameDef.cpp 25 分配包装 {地址: (行, 构造目标)}
WRAPPERS_E0052 = {
    0x6F08E670: (48, "CButtonFrame"), 0x6F08E700: (51, "CBackdropFrame"),
    0x6F08E7A0: (57, "CCheckBox"), 0x6F08E8C0: (63, "CSlider"),
    0x6F08E950: (66, "CScrollFrame"), 0x6F08E9E0: (69, "CScrollBar"),
    0x6F08EA70: (72, "CRadioGroup"), 0x6F08EB00: (75, "CListBoxItem"),
    0x6F08EB90: (78, "CListBox"), 0x6F08EC20: (81, "CStatusBar"),
    0x6F08ECB0: (84, "CSpriteFrame"), 0x6F08ED40: (87, "CMessageFrame"),
    0x6F08EDE0: (93, "CModelFrame"), 0x6F08EF00: (99, "CDialog"),
    0x6F08EF90: (102, "CMenu"), 0x6F08F020: (105, "CPopupMenu"),
    0x6F08F0B0: (108, "CChatDisplay"), 0x6F08F140: (111, "CTextArea"),
    0x6F08F1D0: (114, "CListButton"), 0x6F08F260: (117, "CSimpleTop"),
    0x6F08F2F0: (121, "CSimpleFrame"), 0x6F08F370: (124, "CSimpleGrid"),
    0x6F08F3F0: (127, "CSimpleButton"), 0x6F08F470: (130, "CSimpleCheckbox"),
    0x6F08F4F0: (133, "CSimpleStatusBar"),
}
# E-0168 事实⑤：TEXT 运行时包装（CTextFrame.cpp）；E-0225 job B：TEXTBUTTON 跳板目标
KNOWN_EXTRA_WRAPPERS = {
    0x6F0A9560: "CTextFrame.cpp wrapper(E-0168)",
    0x6F0B2230: "CTextButtonFrame.cpp wrapper(E-0225b)",
}

# 阳性/探索串
STRING_POSITIVE = [b"CTextFrame.cpp", b"IFDFile.cpp", b"FrameDef.cpp", b"SetupFrame.cpp",
                   b"GlueTextButton", b"GlueEditBox"]
STRING_EXPLORE_RE = re.compile(
    rb"[A-Za-z0-9_/.\\-]*(?:EditBox|Highlight|TextButton|SimpleMessageFrame|ControlFrame|HighlightFrame)[A-Za-z0-9_/.\\-]*")


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="strict")
    out = []
    w = out.append
    data = open(GAME, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    w("# E-0225 零桥探针 probe_e0225_factory_face.py v1")
    w("# 目标: Game.dll")
    w("sha256=" + sha)
    assert sha == EXPECT_SHA, "身份不符: " + sha
    w("assert sha256==e04d1716...7b09d0c3a: PASS")

    # PE 解析
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    machine, nsec = struct.unpack_from("<HH", data, e_lfanew + 4)[0:2]
    opt = e_lfanew + 24
    magic = struct.unpack_from("<H", data, opt)[0]
    # PE32+: ImageBase@opt+24；PE32: ImageBase@opt+28
    imgbase = struct.unpack_from("<Q" if magic == 0x20B else "<I", data, opt + (24 if magic == 0x20B else 28))[0]
    secs = []
    so = opt + struct.unpack_from("<H", data, e_lfanew + 20)[0]
    for i in range(nsec):
        o = so + i * 40
        name = data[o:o + 8].rstrip(b"\0").decode("ascii", "replace")
        vsz, va, rsz, rptr = struct.unpack_from("<IIII", data, o + 8)
        secs.append((name, va, vsz, rptr, rsz))
    w("image_base=0x%x machine=0x%x sections=%d" % (imgbase, machine, nsec))
    for s in secs:
        w("  sec %-8s VA=0x%08x VSZ=0x%x RAW=0x%x RSZ=0x%x" % s)

    def va2off(va):
        rva = va - imgbase
        for name, sva, vsz, rptr, rsz in secs:
            if sva <= rva < sva + max(vsz, rsz):
                if rva - sva >= rsz:
                    return None
                return rptr + (rva - sva)
        return None

    def rd_dwords(va, n):
        off = va2off(va)
        return list(struct.unpack_from("<%dI" % n, data, off))

    text = next(s for s in secs if s[0] == ".text")

    def in_text(va):
        return text[1] + imgbase <= va < text[1] + imgbase + text[2]

    # --- C. 0x6f95a4a0 39 槽全景（v1.1：27 实+6 空+6 实分段断言，勘误 E-0188「两表相接」措辞）
    w("")
    w("## C. 装配分发表 0x6f95a4a0 39 槽全景（E-0188 27+6 逐值对合 + 空洞 [27..32]）")
    got = rd_dwords(ASM_TABLE_VA, 39)
    ok = got[0:27] == ASM_TABLE_EXPECT[0:27] and got[27:33] == [0] * 6 and got[33:39] == ASM_TABLE_EXPECT[27:33]
    w("assert [0..26]==E-0188 前 27 值 且 [27..32]==0×6 且 [33..38]==E-0188 六值表: " + ("PASS" if ok else "FAIL"))
    for i, v in enumerate(got):
        w("  [%2d] 0x%08x %s" % (i, v, "" if v else "(HOLE)"))
    w("注: [33..38] 位于 0x6f95a524（=0x6f95a4a0+0x84），xrefs(0x6f95a524) 全库空（E-0225a）→ 非独立表，")
    w("     属同一索引空间续段；索引值 33..38 超出注册槽 0..32 → 装配走查器分派的 this+0x2c 另有 id 空间（见摘要）")
    w("  [39] 后邻: 0x%08x (=float 3.14159274…), [40..43]='SetupFrame.cpp'" % rd_dwords(ASM_TABLE_VA + 39 * 4, 1)[0])

    # --- 主表字节复核（33×8B {名指针,工厂}）
    w("")
    w("## 主表 0x6f956ee8 字节复核（E-0015）")
    mt_ok = True
    for i, (nm, fva) in enumerate(FACTORIES):
        namptr, fval = rd_dwords(MAIN_TABLE_VA + i * 8, 2)
        noff = va2off(namptr)
        s = data[noff:data.index(b"\0", noff)].decode("ascii", "replace") if noff else "?"
        if fval != fva or s != nm:
            mt_ok = False
            w("  [%d] MISMATCH %s/0x%x got %s/0x%x" % (i, nm, fva, s, fval))
    w("assert 33 行 {名,工厂} 与 E-0015 全等: " + ("PASS" if mt_ok else "FAIL"))

    # --- E8 rel32 扫描
    w("")
    w("## D. E8 rel32 直调扫描（.text 全段）")
    targets = {fva: nm for nm, fva in FACTORIES}
    targets[DEFAULT_FACTORY] = "DEFAULT_FACTORY"
    for cv, cn in CTOR_SAMPLES.items():
        targets[cv] = cn
    targets[TEXT_WRAPPER] = "TEXT_wrapper_CTextFrame.cpp"
    hits = {}
    toff = text[3]
    tend = toff + text[4]
    i = toff
    while True:
        j = data.find(b"\xE8", i, tend)
        if j < 0:
            break
        rel = struct.unpack_from("<i", data, j + 1)[0]
        site_va = imgbase + text[1] + (j - toff)
        tgt = site_va + 5 + rel
        if tgt in targets:
            hits.setdefault(tgt, []).append(site_va)
        i = j + 1
    w("| 目标 | 名 | E8 直调数 | 调用点 VA |")
    w("|---|---|---|---|")
    for tv in sorted(targets):
        nm = targets[tv]
        sites = hits.get(tv, [])
        w("| 0x%08x | %s | %d | %s |" % (tv, nm, len(sites), ",".join("0x%x" % s for s in sites[:8]) + ("..." if len(sites) > 8 else "")))
    tw = len(hits.get(TEXT_WRAPPER, []))
    w("assert TEXT 包装 FUN_6f0a9560 E8 调用点==%d (E-0168): %s" % (TEXT_WRAPPER_EXPECT_E8, "PASS" if tw == TEXT_WRAPPER_EXPECT_E8 else "FAIL(got %d)" % tw))
    zero_direct = [targets[tv] for tv in sorted(targets) if tv in [f for _, f in FACTORIES] and not hits.get(tv)]
    w("33 注册表工厂零直调计数=%d/33" % len(zero_direct))
    if zero_direct and len(zero_direct) != 33:
        w("  有直调工厂: " + ", ".join(zero_direct))

    # 数据引用复核：工厂地址作为 dword 出现在主表（表调用唯一通道）
    w("")
    w("## 工厂地址数据引用（主表通道复核）")
    blob = data
    ref_ok = True
    for nm, fva in FACTORIES:
        patt = struct.pack("<I", fva)
        cnt = 0
        k = 0
        while True:
            k = blob.find(patt, k)
            if k < 0:
                break
            cnt += 1
            k += 1
        if cnt == 0:
            ref_ok = False
            w("  %s(0x%x) 无 dword 引用!" % (nm, fva))
    w("assert 33 工厂各至少 1 处 dword 引用（主表）: " + ("PASS" if ref_ok else "FAIL"))

    # --- B. DAT_6fb66230 39 槽全景逐槽标注（v1.1：E-0052 包装映射嵌入）
    w("")
    w("## B. DAT_6fb66230（FUN_6f090e30 未中回退静态表=按型默认包装表）39 槽标注")
    factory_set = {f for _, f in FACTORIES}
    vals = rd_dwords(DAT_6FB66230_VA, 39)
    labeled = []
    for i, v in enumerate(vals):
        if v == 0:
            tag = "NULL(无默认包装)"
        elif v in WRAPPERS_E0052:
            tag = "FrameDef.cpp 行%d %s" % WRAPPERS_E0052[v]
        elif v in KNOWN_EXTRA_WRAPPERS:
            tag = KNOWN_EXTRA_WRAPPERS[v]
        elif v in factory_set:
            tag = "FACTORY!"
        elif in_text(v):
            tag = ".text 其他"
        else:
            tag = "非代码"
        labeled.append((i, v, tag))
    for i, v, tag in labeled:
        tn = FACTORIES[i][0] if i < 33 else ("SIMPLE 族运行时 id %d" % i)
        w("  [%2d] 0x%08x %-46s 槽名=%s" % (i, v, tag, tn))
    w("assert [0]==0 且 [2]==0 且 [27..32]==0×6 且 [38]==0（四空洞）: " + ("PASS" if vals[0] == 0 and vals[2] == 0 and vals[27:33] == [0] * 6 and vals[38] == 0 else "FAIL"))
    in52 = [v for _, v, t in labeled if "FrameDef.cpp" in t]
    w("E-0052 25 包装中命中本表=%d/25（其余在 0x6f0a/0x6f0b 单元或跳板后体）" % len(in52))
    w("注: 槽位 16/17 值=行81 CStatusBar/行78 CListBox（与注册槽 16=LISTBOX/17=STATUSBAR 交叉——")
    w("     与 E-0052 事实① 注册序<->源码行序 LISTBOX/STATUSBAR 倒挂同象；槽<->包装按表字节为准）")

    # --- E. 串扫描
    w("")
    w("## E. 单元串扫描")
    for p in STRING_POSITIVE:
        c = data.count(p)
        w("阳性对照 %-20s 出现 %d 次" % (p.decode(), c))
    found = {}
    for m in STRING_EXPLORE_RE.finditer(data):
        s = m.group(0)
        if len(s) > 200:
            continue
        off = m.start()
        va = None
        for name, sva, vsz, rptr, rsz in secs:
            if rptr <= off < rptr + rsz:
                va = imgbase + sva + (off - rptr)
                break
        found.setdefault(s, []).append(va)
    w("探索串命中（EditBox|Highlight|TextButton|SimpleMessageFrame|ControlFrame 族）:")
    for s in sorted(found, key=lambda x: (len(x), x)):
        w("  %-60s ×%d @ %s" % (s.decode("ascii", "replace"), len(found[s]), ",".join("0x%x" % v for v in found[s][:6]) + ("..." if len(found[s]) > 6 else "")))

    print("\n".join(out))


if __name__ == "__main__":
    main()
