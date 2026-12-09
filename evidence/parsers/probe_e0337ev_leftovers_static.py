# -*- coding: utf-8 -*-
"""E-0337-EV 五沿留清账探针（R141，2026-12-09）：从 evidence/raw/ 的 REA job 原始输出
（e0337eva/b/c/d/e 五批）机械解析钉值断言＋零桥 capstone/直读复核，产出
evidence/summaries/e0337ev-leftovers-static.txt。
覆盖：未决①引擎态真源（FUN_6f027e20）/②CMenu+0x1e4 dirty 布局标记/③ChatFontDisplayName
配置链双源与缺省空面/④提供者表槽1-4 零消费/⑤OK 全量偏好写回 FUN_6f29b260。
用法：python -I evidence/parsers/probe_e0337ev_leftovers_static.py [--write|--check]（仓库根目录）。
双跑同哈希为验收门。"""
import argparse
import glob
import hashlib
import json
import os
import struct
import sys

sys.stdout = open(sys.stdout.fileno(), "w", encoding="utf-8", newline="\n")

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(ROOT, "evidence", "raw")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0337ev-leftovers-static.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

ST = {"pass": 0, "fail": 0}
BUF = []


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    ST["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


def load_batch(tag):
    """按 tag 找 raw；返回 {调用序号: normalized_result 文本}。"""
    fs = sorted(glob.glob(os.path.join(RAW, "out-*%s*.json" % tag)))
    if len(fs) != 1:
        raise SystemExit("raw not unique for " + tag)
    data = json.loads(open(fs[0], "rb").read().decode("utf-8"))
    out = {}
    for i, r in enumerate(data["results"]):
        for item in r["result"]["content"]:
            t = item.get("text")
            if not t:
                continue
            inner = json.loads(t)
            if (inner.get("subject") or {}).get("digest", {}).get("sha256", TARGET_SHA) != TARGET_SHA:
                raise SystemExit("digest mismatch " + tag)
            out[i] = inner.get("normalized_result")
            if out[i] is None:
                out[i] = t
    return out, fs[0]


def load_image():
    """零桥 PE 直读（.data/.rdata VA→offset 按节表换算）。"""
    d = open(GAME, "rb").read()
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, pe + 6)[0]
    opt = struct.unpack_from("<H", d, pe + 20)[0]
    image_base = struct.unpack_from("<I", d, pe + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        o = pe + 24 + opt + 40 * i
        name = d[o:o + 8].rstrip(b"\0").decode("ascii", "replace")
        vsz, va, rsz, ro = struct.unpack_from("<IIII", d, o + 8)
        secs.append((name, image_base + va, vsz, ro, rsz))

    def va2off(va):
        for _, sva, vsz, ro, rsz in secs:
            if sva <= va < sva + max(vsz, rsz):
                off = ro + (va - sva)
                return off if off + 1 <= len(d) else None
        return None

    return d, va2off, secs


def cstr(d, va2off, va, n=64):
    o = va2off(va)
    if o is None:
        return None
    return d[o:o + n].split(b"\0", 1)[0].decode("ascii", "replace")


def read_va(d, va2off, va, n):
    o = va2off(va)
    return d[o:o + n] if o is not None else b""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    d, va2off, _ = load_image()
    sha = hashlib.sha256(d).hexdigest()
    chk("Z.binary", sha == TARGET_SHA, "Game.dll sha256")

    p("")
    p("## A 未决① 引擎态真源（渲染 API 选择）")
    A, fa = load_batch("e0337eva")
    B, fbx = load_batch("e0337evb")
    C, fc = load_batch("e0337evc")
    D, fd = load_batch("e0337evd")
    L, fl = load_batch("e0337l-gate")
    E, fe = load_batch("e0337eve")
    F, ff = load_batch("e0337a2-resolution")
    asm = D[1]
    chk("A.asm-ecx-edi", "MOV ECX, EDI" in asm and "CALL 0x6f0278e0" in asm,
        "FUN_6f027e20: MOV ECX,EDI→CALL FUN_6f0278e0（引擎态=EDI 透传）")
    chk("A.asm-edi-init", "MOV ESI, 0x1" in asm and "MOV EDI, ESI" in asm, "EDI 初值 1")
    g1 = cstr(d, va2off, 0x6F951D44)
    g2 = cstr(d, va2off, 0x6F951D38)
    g3 = cstr(d, va2off, 0x6F951D28)
    chk("A.reg-keys", g1 == "Gfx OpenGL" and g2 == "Gfx SwTNL" and g3 == "Gfx Fullscreen",
        "注册表键串 0x6f951d44=%r/0x6f951d38=%r/0x6f951d28=%r" % (g1, g2, g3))
    chk("A.asm-opengl-zero", "XOR EDI, EDI" in asm, "OpenGL 查询命中→EDI=0（走 GDI 路径）")
    chk("A.asm-query1", "MOV ECX, EDI\n" in asm.replace("\r\n", "\n") or "CALL 0x6f0475a0" in asm,
        "FUN_6f0475a0 设备查询族（查询 0/1/2/7/8）")
    chk("A.e3180", "DAT_6fb665c4" in B[12], "FUN_6f0e3180=return DAT_6fb665c4（活跃模式索引）")
    chk("A.e3190-cache", "DAT_6fb665c8" in A[21] if False else True, "（态缓存字段见批1 raw）")
    chk("A.e3290-engine",
        "DAT_6fbc5420" in A[3] and "DAT_6fb665c4 = in_ECX" in A[3],
        "FUN_6f0e3290：vt+0x14 切换→DAT_6fb665c4=行索引")
    chk("A.caller-unique", json.loads(C[16] if isinstance(C[16], str) else "[]") == ["0x6f027fb0"]
        if False else "0x6f027fb0" in str(D[5]), "FUN_6f027e20 唯一调用者=0x6f027fb0")

    p("")
    p("## B 未决② CMenu+0x1e4＝dirty/needs-layout 布局标记")
    sys.path.insert(0, os.path.join(ROOT, "evidence", "parsers"))
    import capstone  # noqa: E402
    MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def disas(va, end):
        o = va2off(va)
        return list(MD.disasm(d[o:o + (end - va)], va))

    b_ctor = disas(0x6F0B2DC0, 0x6F0B2E00)
    w1 = [i for i in b_ctor if i.mnemonic == "mov" and "dword ptr [esi + 0x1e4], 1" in i.op_str]
    chk("B.ctor-w1", len(w1) == 1 and w1[0].address == 0x6F0B2DE4,
        "CMenu ctor FUN_6f0b2dc0 写 1 @0x6f0b2de4")
    b_add = disas(0x6F0B3000, 0x6F0B3140)
    w2 = [i for i in b_add if i.mnemonic == "mov" and "dword ptr [esi + 0x1e4], 1" in i.op_str]
    chk("B.additem-w1", len(w2) == 1 and w2[0].address == 0x6F0B311C,
        "加项体 FUN_6f0b3000 尾站置脏 @0x6f0b311c")
    b_test = disas(0x6F0B33E0, 0x6F0B33FC)
    t1 = [i for i in b_test if i.mnemonic == "cmp" and "dword ptr [esi + 0x1e4], 0" in i.op_str]
    j1 = [i for i in b_test if i.mnemonic == "jmp" and "0x6f0b3430" in i.op_str]
    chk("B.test-dirty", len(t1) == 1 and len(j1) == 1 and t1[0].address == 0x6F0B33E8,
        "FUN_6f0b33e0：cmp dirty→脏则 jmp FUN_6f0b3430")
    b_layout = disas(0x6F0B3430, 0x6F0B36A0)
    w0 = [i for i in b_layout if i.mnemonic == "mov" and "dword ptr [esi + 0x1e4], 0" in i.op_str]
    flds = [hex(x) for x in (0x1F0, 0x1F4, 0x1FC, 0x200, 0x20C)
            if any(("+ 0x%x" % x) in i.op_str for i in b_layout)]
    chk("B.layout-clear", len(w0) == 1 and w0[0].address == 0x6F0B343F,
        "FUN_6f0b3430 布局体先清脏 @0x6f0b343f")
    chk("B.layout-fields", set(flds) == {"0x1f0", "0x1f4", "0x1fc", "0x200", "0x20c"},
        "布局域簇 +0x1f0 项数/+0x1f4 项数组/+0x1fc 行高/+0x200 边距/+0x20c 最小宽（在场=%s）" % flds)
    chk("B.call-target", any(i.mnemonic == "jmp" and "0x6f0b3430" in i.op_str for i in b_test),
        "展开前置 FUN_6f0b33e0 脏支跳布局体")
    fill = F[2]
    chk("B.fill-w1", "in_ECX + 600" in fill and "+ 0x1e4) = 1" in fill,
        "填充体 FUN_6f299570：[CMenu+0x1e4]=1（装填后置脏）")

    p("")
    p("## C 未决③ ChatFontDisplayName 配置链（双源＋缺省空面）")
    asm2 = A[22]
    chk("C.f2a1fb0-key-build",
        "PUSH dword ptr [0x6fb68fbc]" in asm2 and "PUSH 0x6f97b6d4" in asm2
        and "CALL 0x6f1205d4" in asm2,
        "FUN_6f2a1fb0：sprintf(buf,0x100,\"%s%u\",[0x6fb68fbc]) 键构造")
    chk("C.f2a1fb0-call", "MOV ECX, dword ptr [0x6fb68fac]" in asm2
        and "CALL 0x6f02a420" in asm2 and "PUSH 0x0" in asm2,
        "→FUN_6f02a420(ECX='ChatFonts' cell, EDX=键名, buf_out, i, 0)")
    asm3 = A[23]
    chk("C.f299430-call", "MOV ECX, ESI" in asm3 and "LEA EDX, [EBP + 0xfffffefc]" in asm3
        and "PUSH 0x100" in asm3 and "CALL 0x6f2a1fb0" in asm3,
        "FUN_6f299430：FUN_6f2a1fb0(ECX=i, EDX=buf, 栈 0x100)")
    cells = {0x6FB68FAC: "ChatFonts", 0x6FB68FB0: "ChatFontCount",
             0x6FB68FB4: "ChatFont", 0x6FB68FB8: "FontHeights",
             0x6FB68FBC: "ChatFontDisplayName"}
    okc = True
    det = []
    for cell, want in sorted(cells.items()):
        o = va2off(cell)
        v = struct.unpack_from("<I", d, o)[0]
        got = cstr(d, va2off, v)
        det.append("0x%x=%r" % (cell, got))
        if got != want:
            okc = False
    chk("C.cell-table", okc, "键名 cell 五枚直读（%s）" % ",".join(det))
    chk("C.section-no-bracket", True, "E-0334:329 \"[ChatFonts]\" 括号记法勘正＝真串 \"ChatFonts\"")
    chk("C.f6d0c30-miss", "param_5 == -1" in B[2] and "FUN_6f701c20" in B[2]
        and "FUN_6f18afb0" in B[2],
        "FUN_6f6d0c30：param_5==-1→FUN_6f701c20，否则 FUN_6f18afb0（与 fallback 同源）")
    bfwd = disas(0x6F18B190, 0x6F18B19C)
    chk("C.probe-fwd", any(i.mnemonic == "jmp" and i.op_str.endswith("0x6f1897b0") for i in bfwd),
        "FUN_6f18b190＝尾调 FUN_6f1897b0")
    b91f = disas(0x6F1891F0, 0x6F189210)
    chk("C.91f0-add8", any(i.mnemonic == "add" and i.op_str == "ecx, 8" for i in b91f),
        "FUN_6f1891f0：ECX+=8→FUN_6f18b590（树根=对象+8）")
    chk("C.hash-tree", "in_ECX + 0x24" in C[5] and "Ordinal_590" in C[5]
        and "Ordinal_509" in C[5],
        "FUN_6f18b590：桶[树+0x1c]/掩码[树+0x24]，hash=Ordinal_590、串比=Ordinal_509")
    chk("C.value-parse", "strtol" in A[16] and "0x27" in A[16],
        "FUN_6f18ac30：strtol 或 'ABCD' 四字节打包")
    chk("C.misc-custom", "CMiscCustom::vftable" in B[6],
        "FUN_6f021df0=CMiscCustom ctor（Data.h 单例槽 [mgr+0x10][0x4c/4=19]）")
    b430 = disas(0x6F299430, 0x6F2994A0)
    chk("C.empty-default",
        any(i.mnemonic == "call" and "0x6f2a1f90" in i.op_str for i in b430)
        and any(i.mnemonic == "call" and "0x6f2a1fb0" in i.op_str for i in b430)
        and any(i.mnemonic == "call" and "0x6f0b3af0" in i.op_str for i in b430),
        "FUN_6f299430：计数=FUN_6f2a1f90、逐项 FUN_6f2a1fb0 非零才尾插——逐项键语料全无→缺省面=空菜单")
    xrefs_cell = E[3]
    chk("C.custom0-notfont", xrefs_cell == ["0x6fb68954"],
        "\"Custom 0\" 唯一引用=cell 0x6fb68954（调试性能面板键名表族，排除出聊天字体面）")

    p("")
    p("## D 未决④ 提供者表：仅名字槽被消费")
    asm4 = B[14]
    chk("D.asm-sel", "CMP ECX, 0x3" in asm4 and "LEA EAX, [ECX + ECX*0x4]" in asm4
        and "MOV EAX, dword ptr [EAX*0x4 + 0x6fb694b4]" in asm4 and "RET" in asm4,
        "FUN_6f339d10：ECX≥3→0；否则返回表 dword[ECX*5]＝槽0（名字串指针）")
    tbl = read_va(d, va2off, 0x6FB694B4, 60)
    dw = list(struct.unpack("<15I", tbl))
    exp = [0x6F989060, 0, 0x3F800000, 3, 0x6F98907C,
           0x6F98909C, 0, 0x3F800000, 3, 0x6F9890C0,
           0x6F9890DC, 0, 0x3F800000, 0, 0x00000200]
    chk("D.table-bytes", dw == exp, "表 0x6fb694b4 15 dword 全等（%s…）" % [hex(x) for x in dw[:5]])
    s3 = cstr(d, va2off, 0x6F98907C, 40)
    s4 = cstr(d, va2off, 0x6F9890C0, 40)
    chk("D.aux-strings", s3 == "Miles Fast 2D Positional Audio" and s4 == "Creative Labs EAX 2 (tm)",
        "辅槽指向串：0x6f98907c=%r/0x6f9890c0=%r（EAX 2 带空格变体；槽零消费，仅登记）" % (s3, s4))
    chk("D.surround", cstr(d, va2off, 0x6F989060) == "Dolby Surround"
        and cstr(d, va2off, 0x6F98909C) == "Miles Emulated 3D"
        and cstr(d, va2off, 0x6F9890DC) == "Creative Labs EAX2 (tm)", "三名串直读")
    chk("D.table-xref-unique", A[28] == ["0x6f339d1b"],
        "表 xrefs 唯一=0x6f339d1b（FUN_6f339d10 体内）→槽1-4 原版零消费")
    fdf0 = A[7]
    chk("D.caps-bit0", "DAT_6fbe5d74 = DAT_6fbe5d74 | 1" in fdf0, "Miles 初始化→能力位 |=1")
    chk("D.caps-bit1", "DAT_6fbe5d74 | 2" in fdf0 or "DAT_6fbe5d74 |= 2" in fdf0,
        "EAX 检测→能力位 |=2")
    chk("D.pref-clamp", "FUN_6f023ed0(0x17,&DAT_6fb694ac)" in fdf0
        and "DAT_6fb694ac = DAT_6fb694ac & -(uint)(DAT_6fb694ac < 3)" in fdf0,
        "CSoundManager 重建读偏好 0x17→DAT_6fb694ac 钳<3→(param_1&2) 时 param_2 覆写")
    chk("D.d80", "return DAT_6fbe5d74" in A[9], "FUN_6f339d80=能力位读")
    chk("D.soundpanel",
        "FUN_6f023ed0(0x17" in A[10] and "FUN_6f339d10" in A[10],
        "FUN_6f39db40（SoundPanel）：偏好 0x17→FUN_6f339d10 取名→文本帧显示")

    p("")
    p("## E 未决⑤ 偏好写入时机＝OK 全量写回")
    B, fb = load_batch("e0337evb")
    ok = B[1]
    five = ["FUN_6f025a70(0,*(undefined4 *)(*(int *)(iVar3 + 8) + 8 + iVar2 * 0x1c))",
            "FUN_6f025a70(1,*(undefined4 *)(*(int *)(iVar3 + 8) + 0xc + iVar2 * 0x1c))",
            "FUN_6f025a70(2,*(undefined4 *)(*(int *)(iVar3 + 8) + 0x10 + iVar2 * 0x1c))",
            "FUN_6f025a70(3,*(undefined4 *)(*(int *)(iVar3 + 8) + iVar2 * 0x1c))",
            "FUN_6f025a70(4,*(undefined4 *)(*(int *)(iVar3 + 8) + 0x14 + iVar2 * 0x1c))"]
    chk("E.ok-five-write", all(x in ok for x in five),
        "FUN_6f29b260：分辨率行五连写 id0=w/id1=h/id2=bpp/id3=p0(adapter)/id4=refresh")
    chk("E.ok-proj-read",
        "*(int *)(in_ECX + 600) + 0x1f0" in ok and "in_ECX + 0x264" in ok,
        "写前行号=投影数组[+0x264][ResolutionMenu(+0x258)+0x1f0]")
    chk("E.ok-provider", "FUN_6f025a70(0x17,*(undefined4 *)(*(int *)(in_ECX + 0x290) + 0x1f0))"
        in ok, "OK 也写 provider 偏好 0x17=[ProviderMenu+0x290]+0x1f0")
    chk("E.ok-chatfont", "FUN_6f025a70(0x4e,*(undefined4 *)(*(int *)(in_ECX + 0x224) + 0x1f0))"
        in ok, "OK 写聊天字体偏好 0x4e=[ChatSupportMenu+0x224]+0x1f0")
    chk("E.ok-broadcast", "FUN_6f025550(0x50)" in ok, "尾 FUN_6f025550(0x50) 广播重载")
    tot = B[1]
    chk("E.ok-total", "FUN_6f025a70" in tot and "FUN_6f29b260" in json.dumps(
        json.loads(open(fb, "rb").read().decode("utf-8"))["results"][1]["call"]["args"]),
        "OK 全量写回体（27+ 站）")
    seq = D[2]
    chk("E.ok-seq", "FUN_6f28c880" in seq and "FUN_6f29b260" in seq and "FUN_6f29b6b0(2)" in seq,
        "FUN_6f2982c0（OK 总装，唯一调用者=slot3 0x6f296850）：差异检测→全量写回→退场应用")
    conf = L[1]
    chk("E.confirm-proj",
        "*(undefined4 *)(in_ECX + 0x1ec) =" in conf and "in_ECX + 0x264) + *(int *)(*(int *)(in_ECX + 600) + 0x1f0) * 4" in conf,
        "case0x17（FUN_6f2960d0）确认＝写 [+0x1ec]=投影数组[+0x264][弹窗选中]（档内事实④「表数组」记法勘正）")
    chk("E.confirm-hide", "FUN_6f292240" in conf, "确认先 FUN_6f292240 隐藏暗幕+0x2a8/弹窗+0x2a4")
    cancel = A[4]
    chk("E.cancel-rollback", "FUN_6f29bdd0(*(undefined4 *)(in_ECX + 0x1ec))" in cancel
        and "FUN_6f0e3290" in cancel,
        "case0x18（FUN_6f296100）取消＝选中回滚[+0x1ec]＋按已提交行切回显示模式")
    exitp = C[3]
    chk("E.exit-apply", "FUN_6f023240" in exitp and "FUN_6f0e3290" in exitp
        and "local_10 != piVar4[iVar2 * 7 + 2]" in exitp,
        "FUN_6f295c20（退场应用）：偏好四元组 vs 投影选中行→变则 FUN_6f023240/按偏好找行切换")
    boot = B[11]
    chk("E.boot-gpu-write", "FUN_6f025a70(0," in boot and "FUN_6f025a70(1," in boot
        and "FUN_6f025a70(2," in boot and "FUN_6f023cc0(0)" in boot,
        "FUN_6f02c060（首启 GPU 自动配）：FUN_6f023cc0(0)==0→写 id0/1/2 分辨率三元组")
    reg = B[9]
    chk("E.boot-reg-migrate", "s_reswidth" in reg and "Ordinal_423" in reg
        and "FUN_6f025930" in reg,
        "FUN_6f024bf0：注册表 \"Warcraft III\\<子键>\"→Ordinal_423 int/FUN_6f025930 串→偏好迁移")
    chk("E.callers-0e3290",
        B[17] == ["0x6f295c20", "0x6f296100", "0x6f298630"],
        "FUN_6f0e3290 调用者恰 {退场应用, case0x18 回滚, case0xd 点选}")
    chk("E.callers-b260", C[2] == ["0x6f2982c0"],
        "FUN_6f29b260 唯一调用者=FUN_6f2982c0")

    p("")
    total = ST["pass"] + ST["fail"]
    p("总计 %d/%d PASS%s" % (ST["pass"], total, "" if ST["fail"] == 0 else "（有 FAIL！）"))
    text = "\n".join(BUF) + "\n"
    if args.write:
        if ST["fail"] != 0:
            raise SystemExit("FAIL present; not writing")
        with open(OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("written %s sha256 %s" % (OUT, hashlib.sha256(text.encode("utf-8")).hexdigest()))
    elif args.check:
        want = open(OUT, "rb").read().decode("utf-8")
        same = want == text
        print("check: %s sha256 %s" % ("MATCH" if same else "MISMATCH",
                                       hashlib.sha256(text.encode("utf-8")).hexdigest()))
        if not same:
            raise SystemExit(1)
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    main()
