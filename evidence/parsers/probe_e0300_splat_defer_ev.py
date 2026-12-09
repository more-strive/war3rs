# -*- coding: utf-8 -*-
# probe_e0300_splat_defer_ev.py -- SPLAT-DEFER-EV（E-0300 增补十九，w44 第51轮，2026-12-09）
# 增补十八 §F6 新沿留可静态项清账四面的真字节执行台＋静态探针。目标：Game.dll
#   sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。
# 面① FUN_6f7438d0（w3e v<11 tile 读体）合成流真装载器五版本档对拍（Part B）；
# 面② FUN_6f368e00（世界帧单位引用数组遍历，[wf+0x330] 第二读者）静态钉＋执行台（Part A）；
# 面③ [terrain+0xf0]（地面 tileset 计数＝rec[8] 低半字节钳制上限）写站双通道普查＋
#     装载链静态半边＋E-0314 U-1 对账（TerrainCellRarity 权重表填充体）（Part C）；
# 面④ byte13（rec+0xd＝word[rec+0xc] 高字节）位语义写站＋缺口腔证（Part D）。
# 台架复用 evidence/parsers/e0300_shev2_rig.py（Scanner/Emu/Loader）＋uc_emu32；
# Part C/D 在 probe_e0300_splat_defer_ev_cd.py；独立模型＝本文件 model_*（手写 asm
# 转录，与执行台互为独立通道）。只读盘面；零 War3.exe 启动/attach；零 REA job；零 crates/。
import hashlib
import struct
import sys
from pathlib import Path

_here = Path(__file__).resolve().parent
if str(_here) not in sys.path:
    sys.path.insert(0, str(_here))
import e0300_shev2_rig as RIG  # noqa: E402
import probe_e0300_splat_defer_ev_cd as CD  # noqa: E402

GAME = RIG.DLL
OUT_SUMMARY = _here.parent / "summaries" / "e0300-splat-defer-ev.txt"

_rows = []


def out(line):
    _rows.append(line)


def A(cond, label, detail=""):
    out("[{}] {}{}".format("PASS" if cond else "FAIL", label, ("；" + detail) if detail else ""))
    return bool(cond)


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def trunc_i(v):
    """x86 cvttss2si（截断向零）。"""
    return int(v) if v >= 0 else -int(-v)


# ---------------- 独立模型（手写 asm 转录；与执行台互为独立通道） ----------------

def model_tile_old(ver, blob):
    """FUN_6f7438d0 模型：ver∈[3,11)；blob＝该 tile 的流字节（长度＝步长）。
    返回 dict(rec0, rec1, byte8, byte9, byte10, word12)。rec1=None 表示未写（保持模板）。"""
    o = 0

    def u8():
        nonlocal o
        v = blob[o]
        o += 1
        return v

    def u16():
        nonlocal o
        v = struct.unpack_from("<H", blob, o)[0]
        o += 2
        return v

    def u32():
        nonlocal o
        v = struct.unpack_from("<I", blob, o)[0]
        o += 4
        return v

    def f32rd():
        nonlocal o
        v = struct.unpack_from("<f", blob, o)[0]
        o += 4
        return v

    r = dict(rec0=0x80402000, rec1=None, byte8=0xEF, byte9=0x00, byte10=0xF0, word12=0x0000)
    if ver < 10:
        fb = u32() & 0xFF          # 6f04d460：flag dword（低字节参与 nibble xor）
        b9src = u32() & 0xFF       # 6f04d490：byte9 混入 dword（低字节）
    else:
        fb = u8()                  # 6f04d3b0
        b9src = u8()               # 6f04d3b0
    r["byte8"] = 0xEF ^ ((0xEF ^ fb) & 0xF)
    r["byte9"] = 0x00 ^ ((0x00 ^ b9src) & 0x1F)
    if ver < 8:
        fa, fbb, fc = f32rd(), f32rd(), f32rd()
        e1 = trunc_i(f32(f32(fa + f32(32768.0)) * f32(0.0078125)))
        e2 = trunc_i(f32(f32(fbb + f32(32768.0)) * f32(0.0078125)))
        e3 = trunc_i(f32(f32(fc + f32(2048.0)) * f32(4.0)))
        r["rec0"] = (((e1 << 9) | e2) << 14) | e3
    else:
        r["rec0"] = u32()          # 6f04d490 直写 rec[0]
        s16 = struct.unpack("<h", struct.pack("<H", u16()))[0]
        r["rec1"] = ((s16 << 18) & 0xFFFFFFFF)
    b_lo, b_hi, b9hi = u8(), u8(), u8()
    r["byte10"] = ((b_hi << 4) | (b_lo & 0xF)) & 0xFF
    r["byte9"] = (r["byte9"] & 0x1F) | ((b9hi << 5) & 0xFF)
    if ver >= 4:
        if ver < 10:
            r["word12"] = u32() & 0xFFFF      # 6f04d490 读 4B、取低 word 写 rec[0xc]
        else:
            r["word12"] = u16()               # 6f04d420 直读 word
    if 5 <= ver < 8:
        fv = f32rd()
        ev = trunc_i(f32(f32(fv + f32(2048.0)) * f32(4.0)))
        base = (r["rec1"] if r["rec1"] is not None else 0x80000000) & 0x3FFFF
        r["rec1"] = ((ev << 18) & 0xFFFFFFFF) | base
    assert o == len(blob), "tile 步长模型与构造不一致（ver=%d 消费 %d/%d）" % (ver, o, len(blob))
    return r


def old_step(ver):
    """FUN_6f7438d0 逐版本流步长（消费序字节数）。"""
    s = 0
    s += 4 if ver < 10 else 1      # flag
    s += 4 if ver < 10 else 1      # byte9 混入源
    s += 12 if ver < 8 else 6      # rec[0]：3×f32 或 u32+u16
    s += 3                          # byte10 lo/hi + byte9 高位
    if ver >= 4:
        s += 2 if ver == 10 else 4  # word rec[0xc]：v[4,10) 读 4B 取低 word；v10 读 2B
    if 5 <= ver < 8:
        s += 4                      # 行号 f32
    return s


def make_w3e_old(ver, n_ts, w, h, tiles, letter=b"L", flag=0):
    """合成 w3e 整段（v<11）：返回 (整段字节, width 字段偏移)。tiles＝每 tile 的流字节。"""
    b = bytearray(b"W3E!")
    b += struct.pack("<I", ver)
    if ver >= 6:
        b += letter + struct.pack("<I", flag)
    b += struct.pack("<I", n_ts)
    for i in range(n_ts):
        b += b"T%02d!" % i
    if ver >= 7:
        b += struct.pack("<I", 1) + b"C00!"
    w_off = len(b)
    b += struct.pack("<I", w) + struct.pack("<I", h)
    for t in tiles:
        b += t
    return bytes(b), w_off


def make_tile_old(ver, nib, word12=0, rec0=0x11223344, s16=0x7FFF, line_f=6.0,
                  fa=100.0, fb_=200.0, fc=512.0, b10lo=0x3, b10hi=0x7, b9hi=0x2):
    """按步长构造一个 v<11 tile 流片段。"""
    b = bytearray()
    if ver < 10:
        b += struct.pack("<I", 0xA0 | nib)      # flag dword（低字节低 4 位＝nib）
        b += struct.pack("<I", 0x5A)            # byte9 混入源
    else:
        b += bytes([0x10 | nib])                # flag byte（低 4 位＝nib）
        b += bytes([0x5A])                      # byte9 混入源
    if ver < 8:
        b += struct.pack("<fff", fa, fb_, fc)
    else:
        b += struct.pack("<I", rec0)
        b += struct.pack("<H", s16 & 0xFFFF)
    b += bytes([b10lo, b10hi, b9hi])
    if ver >= 4:
        if ver < 10:
            b += struct.pack("<I", ((0x1111 << 16) | (word12 & 0xFFFF)) & 0xFFFFFFFF)  # 4B 槽：低 word=word12（高 word 不被消费）
        else:
            b += struct.pack("<H", word12 & 0xFFFF)
    if 5 <= ver < 8:
        b += struct.pack("<f", line_f)
    return bytes(b)


# ---------------- Part A：面② FUN_6f368e00 ----------------

FN_368E00 = 0x6F368E00
FN_67FA20 = 0x6F67FA20
CU_VT = 0x6FA4A704          # CUnit 主虚表（RTTI COL 0x6fac2c58，offset 0）


def find_stub_rets(S, n):
    """在 .text 找 n 个孤立 ret（INT3 填充间的单字节 C3）作替身哨兵（已映射，可 site-hook）。"""
    img = S.img
    seg = S.data[img.traw:img.traw + img.tn]
    out = []
    i = 0
    while len(out) < n:
        i = seg.find(b"\xcc\xc3\xcc", i)
        if i < 0:
            break
        out.append(img.tva + i + 1)
        i += 1
    return out


def part_a(S, Emu):
    out("== A 面② FUN_6f368e00：世界帧单位引用数组遍历（[wf+0x330] 第二读者） ==")
    import unicorn.x86_const as uc
    txt = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(FN_368E00)}
    ok = A(len(txt) == 19, "A1 FUN_6f368e00 线性反汇编 19 条（INT3 前全函数）", "实得 %d 条" % len(txt))
    for a, t in {
        0x6F368E00: "push ebx",
        0x6F368E07: "mov ebx, dword ptr [edi + 0x644]",
        0x6F368E11: "mov eax, dword ptr [edi + 0x648]",
        0x6F368E17: "mov ecx, dword ptr [eax + esi*4]",
        0x6F368E1A: "mov eax, dword ptr [ecx]",
        0x6F368E1C: "call dword ptr [eax + 0x104]",
        0x6F368E2A: "ret",
    }.items():
        ok &= A(txt.get(a) == t, "A1 钉 %s = %r" % (hex(a), t), "实得 %r" % txt.get(a))
    e8 = S.e8e9_sites(FN_368E00)
    rel = S.refs_rel32(FN_368E00)
    ab = S.refs_abs(FN_368E00)
    ok &= A([(tag, a) for tag, a in e8] == [("E8", 0x6F3688CA)],
            "A2 直达调用站恰 1＝0x6f3688ca（FUN_6f368480 站⑮）", "实得 %s" % [(tag, hex(a)) for tag, a in e8])
    ok &= A(len(rel) == 1 and rel[0][1] == 0x6F3688CB, "A2 任意位 rel32 恰 1（同站 rel32 域）")
    ok &= A(len(ab) == 0, "A2 全镜像绝对 dword 引用 0（无虚表/指针表挂载）")
    ok &= A(S.u32(CU_VT + 0x104) == FN_67FA20, "A3 CUnit 主虚表 0x6fa4a704+0x104 = FUN_6f67fa20")
    chd = 0x6FAC2C6C
    bca = S.u32(chd + 0xC)
    ok &= A(S.u32(chd + 4) == 0, "A3 CUnit CHD 6fac2c6c 基类数组空（n=0）⇒ 全镜像唯一目标体",
            "CHD n=%d" % S.u32(chd + 4))
    stub65, stubf0 = find_stub_rets(S, 2)
    ok &= A(len(find_stub_rets(S, 2)) == 2, "A3 替身哨兵：孤立 ret 两枚（%s/%s）" % (hex(stub65), hex(stubf0)))
    e = Emu(GAME)
    wf = e.alloc(0x1000)
    hook = {"calls": []}

    def on_call65(mm):
        ecx = mm.mu.reg_read(uc.UC_X86_REG_ECX)
        edx = mm.mu.reg_read(uc.UC_X86_REG_EDX)
        hook["calls"].append((ecx, edx))
        mm.mu.reg_write(uc.UC_X86_REG_EAX, 0)

    e.m.add_site_hook(stub65, on_call65)

    def mk_elem(vtbl):
        p = e.alloc(8)
        e.w32(p, vtbl)
        return p

    def run(cnt, data):
        e.w32(wf + 0x640, max(cnt, 1))
        e.w32(wf + 0x644, cnt)
        e.w32(wf + 0x648, data)
        hook["calls"] = []
        eax, _ = e.call(FN_368E00, ecx=wf, edx=0x12345678)
        return eax, list(hook["calls"])

    vt = e.alloc(0x110)
    e.w(vt, b"\xc3" * 0x110)
    e.w32(vt + 0x104, stub65)
    arr = e.alloc(16)
    el1 = mk_elem(vt)
    el2 = mk_elem(vt)
    e.w32(arr, el1, el2)
    eax, calls = run(0, arr)
    ok &= A(calls == [], "A4 空容器（cnt=0）：槽 65 零调用（返回值不写 eax，调用方不读）")
    eax, calls = run(2, arr)
    ok &= A(calls == [(el1, 0x12345678), (el2, 0x12345678)],
            "A4 cnt=2：依序两调、ecx=元素、edx=调用方值透传",
            "calls=%s el1=%s el2=%s" % ([(hex(a), hex(b)) for a, b in calls], hex(el1), hex(el2)))
    e.w32(arr, el1, el2, el2, el2)
    eax, calls = run(3, arr)
    ok &= A(len(calls) == 3 and calls[2] == (el2, 0x12345678),
            "A4 cnt=3＜容量：只走 cnt 个（数组尾不读）")
    seen = {"f0": 0}

    def on_f0(mm):
        seen["f0"] += 1
        mm.mu.reg_write(uc.UC_X86_REG_EAX, 0)
    e.m.add_site_hook(stubf0, on_f0)
    vt2 = e.alloc(0x110)
    e.w(vt2, b"\xc3" * 0x110)
    e.w32(vt2 + 0xF0, stubf0)
    u = mk_elem(vt2)
    eax, _ = e.call(FN_67FA20, ecx=u)
    ok &= A(eax == 0 and seen["f0"] == 1, "A5 真 FUN_6f67fa20：可见性替身 0 ⇒ 早退 eax=0、vt+0xf0 恰 1 调",
            "f0=%d" % seen["f0"])
    return ok


# ---------------- Part B：面① FUN_6f7438d0 五版本档 ----------------

FN_7438D0 = 0x6F7438D0


def part_b(S, Loader):
    out("== B 面① FUN_6f7438d0：w3e v<11 tile 读体（合成流真装载器五版本档） ==")
    txt = {a: ("%s %s" % (m, o)).rstrip() for a, m, o in S.insns(FN_7438D0)}
    ok = A(len(txt) == 143, "B1 FUN_6f7438d0 线性反汇编 143 条（INT3 前全函数）", "实得 %d" % len(txt))
    for a, t in {
        0x6F7438E0: "cmp esi, 0xa",
        0x6F743902: "xor byte ptr [edi + 8], al",
        0x6F743935: "and al, 0x1f",
        0x6F743939: "xor byte ptr [edi + 9], al",
        0x6F7439D7: "mov dword ptr [edi], esi",
        0x6F743A10: "mov byte ptr [edi + 0xa], cl",
        0x6F743A1F: "mov byte ptr [edi + 9], cl",
        0x6F743A46: "mov word ptr [edi + 0xc], ax",
        0x6F743A85: "mov dword ptr [edi + 4], eax",
        0x6F743A8E: "ret 4",
    }.items():
        ok &= A(txt.get(a) == t, "B1 钉 %s = %r" % (hex(a), t), "实得 %r" % txt.get(a))
    for ver in (3, 4, 5, 7, 8, 10):
        ok &= A(old_step(ver) in (23, 27, 31, 21, 13), "B2 步长模型 ver=%d = %dB" % (ver, old_step(ver)))
    loader = Loader(GAME)
    versions = (3, 5, 8, 10)
    for ver in versions:
        w, h, n_ts = 2, 2, 6
        tiles, models = [], []
        for i in range(w * h):
            t = make_tile_old(ver, i % 16, word12=(0x0001 if ver == 10 else 0x2040),
                              s16=0x1234, line_f=5.0 + i)
            tiles.append(t)
            models.append(model_tile_old(ver, t))
        blob, w_off = make_w3e_old(ver, n_ts, w, h, tiles)
        res = loader.load(blob, w_off, ver, n_ts)
        tag = "v%d" % ver
        ok &= A(res["eax"] == 1 and res["pos"] == res["body"], "B3 %s：装载器 eax=1、流恰读完" % tag,
                "pos=%d body=%d" % (res["pos"], res["body"]))
        ok &= A(res["n"] == w * h and res["base"] != 0, "B3 %s：角记录数 w×h" % tag)
        ok &= A(res["W"] == w - 1 and res["H"] == h - 1, "B3 %s：[+0xb4/+0xb8]=w-1/h-1" % tag)
        f0v = struct.unpack("<I", loader.e.m.r(res["terrain"] + 0xF0, 4))[0]
        ok &= A(f0v == n_ts, "B4 %s：装载后 [terrain+0xf0] == n_ts（%d）" % (tag, n_ts), "实得 %d" % f0v)
        recs = res["final"]
        mism = []
        for i in range(w * h):
            rec = recs[i * 28:(i + 1) * 28]
            mo = models[i]
            got0, got1 = struct.unpack_from("<II", rec, 0)
            b8, b9, b10 = rec[8], rec[9], rec[10]
            w12 = struct.unpack_from("<H", rec, 0xC)[0]
            if w12 != mo["word12"]:
                mism.append((i, "w12", "%04x!=%04x" % (w12, mo["word12"])))
            if rec[13] != ((mo["word12"] >> 8) & 0xFF if ver >= 4 else 0):
                mism.append((i, "byte13", "%02x" % rec[13]))
            if got0 != mo["rec0"]:
                mism.append((i, "rec0", "%08x!=%08x" % (got0, mo["rec0"])))
            base1 = (mo["rec1"] if mo["rec1"] is not None else 0x80000000) & 0xFFFC0000
            exp1 = base1 | i  # 主循环低 18 位打线性 idx
            if got1 != exp1:
                mism.append((i, "rec1", "%08x!=%08x" % (got1, exp1)))
            enib = mo["byte8"] & 0xF
            if enib >= n_ts:
                enib = 0
            eb8 = (mo["byte8"] & 0xF0) | enib
            if b8 != eb8:
                mism.append((i, "byte8", "%02x!=%02x" % (b8, eb8)))
            if b9 != mo["byte9"]:
                mism.append((i, "byte9", "%02x!=%02x" % (b9, mo["byte9"])))
            if b10 != mo["byte10"]:
                mism.append((i, "byte10", "%02x!=%02x" % (b10, mo["byte10"])))
            if rec[11] != 0:
                mism.append((i, "byte11", "%02x" % rec[11]))
            if rec[14:16] != b"\x00\x00":
                mism.append((i, "byte14/15", rec[14:16].hex()))
            if rec[24:28] != struct.pack("<f", 1.0):
                mism.append((i, "rec24", rec[24:28].hex()))
        ok &= A(mism == [], "B5 %s：28B 记录逐字段 == 独立模型（含钳制/idx 打包）" % tag,
                "不符 %s" % mism[:6])
    # 钳制全谱：n_ts=6、nibble 0..15
    for ver in versions:
        tiles = [make_tile_old(ver, nib) for nib in range(16)]
        blob, w_off = make_w3e_old(ver, 6, 16, 1, tiles)
        res = loader.load(blob, w_off, ver, 6)
        ok &= A(res["eax"] == 1, "B6 %s：nibble 全谱装载 eax=1" % ("v%d" % ver))
        recs = res["final"]
        bad = []
        for i in range(16):
            b8 = recs[i * 28 + 8]
            nib = i % 16
            want = 0xE0 | (nib if nib < 6 else 0)
            if b8 != want:
                bad.append((i, "%02x!=%02x" % (b8, want)))
        ok &= A(bad == [], "B6 %s：rec[8]=0xE0|(nib<6?nib:0)——[+0xf0]=6 钳制全谱" % ("v%d" % ver),
                "不符 %s" % bad[:8])
    # v10 word12 直读专项（含位 0）
    tiles = [make_tile_old(10, 1, word12=v) for v in (0x0000, 0x0001, 0xFFFF, 0x8040)]
    blob, w_off = make_w3e_old(10, 6, 4, 1, tiles)
    res = loader.load(blob, w_off, 10, 6)
    recs = res["final"]
    got = [struct.unpack_from("<H", recs, i * 28 + 0xC)[0] for i in range(4)]
    ok &= A(res["eax"] == 1 and got == [0x0000, 0x0001, 0xFFFF, 0x8040],
            "B7 v10：rec[0xc] word＝流直读原值（位 0 可为 1；v11 五位或恒 0 对照）",
            "实得 %s" % [hex(x) for x in got])
    # v11 对照档（真式模型复算一条既有样本）
    from e0300_shev2_models import model_record
    rec = model_record(0, 1, -8192.0, -8192.0, (0x2000, 0x6000, 0x84, 0xC9, 0x16), 6, True)
    w12 = struct.unpack_from("<I", rec, 0xC)[0]
    ok &= A(rec[8] == 0xE4 and w12 == 0xC0 and rec[9] == 0xC9 and rec[10] == 0x16,
            "B8 v11 对照（BootyBay tile0 样本，E-0212 走查锚）：真式 rec[8]=0xE4、rec[0xc]=0xC0〔water bit14→0x80｜flag bit7→0x40〕、b9=0xC9、b10=0x16",
            "实得 %02x/%08x/%02x/%02x" % (rec[8], w12, rec[9], rec[10]))
    return ok


def main():
    S = RIG.Scanner(GAME)
    out("SPLAT-DEFER-EV 探针（E-0300 增补十九，w44 第51轮，2026-12-09）")
    out("Game.dll sha256=%s" % RIG.GAME_SHA)
    ok = True
    ok &= part_a(S, RIG.Emu)
    ok &= part_b(S, RIG.Loader)
    ok &= CD.part_c(S, RIG, out, A)
    ok &= CD.part_d(S, RIG, out, A)
    fails = [r for r in _rows if r.startswith("[FAIL]")]
    passes = len(_rows) - len(fails)
    out("== 汇总 ==")
    out("PASS=%d FAIL=%d" % (passes, len(fails)))
    text = "\n".join(_rows) + "\n"
    argv = sys.argv[1:]
    if "--write" in argv:
        i = argv.index("--write")
        target = Path(argv[i + 1]) if i + 1 < len(argv) and not argv[i + 1].startswith("--") else OUT_SUMMARY
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(text.encode("utf-8"))
        print("written %s (%dB sha256=%s)" % (target, len(text.encode("utf-8")),
                                              hashlib.sha256(text.encode("utf-8")).hexdigest()))
        return 0 if not fails else 1
    if "--check" in argv:
        i = argv.index("--check")
        want = argv[i + 1]
        same = Path(want).read_bytes() == text.encode("utf-8")
        print("CHECK %s (逐字节%s)" % ("OK" if same else "MISMATCH", "同" if same else "异"))
        return 0 if (same and not fails) else 1
    print(text)
    print("stdout sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.exit(main())
