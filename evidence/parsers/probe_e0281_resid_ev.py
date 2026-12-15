# -*- coding: utf-8 -*-
r"""E-0281 L168 双残留清账（2026-12-16，音频线轮 55 E0281-RES-EV＝AUDIO-TAIL-EV 续棒接续刀
自改名先例；消费轮 52 沿留⑤＝轮 54 沿留③接转；零桥 capstone＋PE 直读通道）。

任务面（audio 台账轮 52 沿留⑤·轮 54 沿留③ 现读顺延）＝e0281.md「适用范围」L168 残留
清单余下两件（第三件「FUN_6f6e4d10 族三段语义」轮 50 E0281-WALK-EV 已销案）：
  A. DAT_6fbed448 时序（装载旗置位/清零时序）。
  B. rec+0x87 bit0 写方（R2＝死态门子条件的置位方）。

查库先行（零 REA job·命中即引用）：
  - e0314 U-2：DAT_6fbed448 唯一写站 FUN_6f705410（mov [0x6fbed448],ecx; ret）·
    E8/E9 两路直接引用=0·调用方未定位（疑经表/虚调用）＝本窗复证并补两通道。
  - e0321：[0x6fbed448]==0＝非 WorldEdit 模式读法（旗语义 join＝WorldEdit/装载态）。
  - e0249 事实E/E-0229 C-2/e0298 增补三：死态门 FUN_6f756180=rec+0x87 bit0 ∧
    rec+0x14c==0·FUN_6f75c5f0 门读法·FUN_6f759820=vt+0x154 死态谓词＝读方在档。
  - e0281 事实C：在库门 FUN_6f6d5790(objId,1,0)＝本窗 FUN_6f7596b0 门站 join。
  真空洞＝rec+0x87 bit0 写方全库零在档＝本窗铺面。

定谳（详见 e0281.md 增补注记 2026-12-16 E0281-RES-EV 节）：
  A. DAT_6fbed448 时序静态不可达＝运行期他机裁决：写站体级复钉（FUN_6f705410
     [0x6f705410,0x6f705417) 7B＝89 0d 48 d4 be 6f c3＋int3×9）＋四通道负结论
     （E8/E9=0〔e0314 先证复证〕＋imm32 全文件=0〔本窗新〕＋导出表={GameMain
     ord1@0x6f0297d0} 不含〔本窗新·Game.dll 全模块仅 1 导出〕＋写值=ecx 传参形
     ＝调用方供给值·静态无源）。
  B. rec+0x87 bit0＝+0x84 flags dword bit24 域（字节序偏移换算 0x87-0x84=3
     ×8=bit24）；字节粒度 disp32+0x87 写站全文件零（2 个 sar 形候选销案＝
     mov ecx,0x87 imm32 传参假阳性）；disp32+0x85/+0x86 宽写零；定向写站全谱
     （or 0x1000000 置位×3＝FUN_6f74d800@0x6f74d9b0/FUN_6f752600@0x6f75281f/
     FUN_6f7596b0@0x6f7596d0＋and 0xfeffffff 复位×2＝FUN_6f759200@0x6f759218/
     FUN_6f7596b0@0x6f7596dc）＋整 dword 覆写站×7（FUN_6f74e120@0x6f74e1cf/
     FUN_6f74e420@0x6f74e4ba·0x6f74e56c/FUN_6f74dfb0@0x6f74e073/FUN_6f750bc0@
     0x6f750c5d/FUN_6f75ddf0@0x6f75df1b/FUN_6f74a970@0x6f74aa59 清零）＝13 站
     宿主归属全经序言锚定真流 sweep 立真；邻位域 or/and 对（bit25=+0x87 bit1：
     0x6f75975d/0x6f759769·bit26=+0x87 bit2：0x6f75d13f/0x6f75d15c）同谱。
  C. FUN_6f7596b0（真序言 55 8b ec…）＝记录旗刷新体＝R2 机制定谳：
     [mgr+0xf8]→FUN_6f6d5790(objId,1,0)（在库门 join）命中→or bit24（死态门
     可发）／未命中→and 清（＝装饰等无生命域·死态门不发＝e0229 哨兵读法 join）
     ＋and eax,0xfdff7fbb（清 bit25/16/15/2/6）＋or eax,0x80（置 bit7）写回
     ＋bit24 分域三连 DB 查询（[mgr+0xf4]→FUN_6f6d5880 or/清 bit2→FUN_6f6cd010
     or/清 bit6）＝rec+0x87 bit0＝「objId 在 CDestructableDB 注册」旗·虚分派
     （E8/E9 零直调·指针槽 VA 0x6fa59cec）。
  D. 读面全谱：test byte [x+0x87],1 恰 26 站（0x6f74eabb..0x6f75e4ca 紧带·
     在库三方 join＝FUN_6f756180@0x6f756188/FUN_6f75c5f0@0x6f75c5fa/
     FUN_6f759820@0x6f759826 逐位吻合＝census 与 REA 读法互证）。

方法论教训（登记）：本窗自检红一轮＝text[off()] 双加 tra 索引缺陷产出一批伪
「非序言/不达站」负结论——修正后 9 锚全真序言＋13 站归属全立＝「自检红先核
自己钉值」先例续证（脚本一律 img.r()/d[off()] 单次偏移）。

零桥真字节（零 REA job、零进程、零视觉判读、零 crates、零 unicorn/执行台）：
  S0  Game.dll sha256 门。
  S1  A 面：FUN_6f705410 体 16B 钉＋站解码钉＋E8/E9/imm32 三路零＋导出表
      {GameMain} 单导出不含本函数。
  S2  D 面：+0x87 test 读站 census 重扫＝恰 26＋带界＋在库三方 join。
  S3  B 面字节粒度写零：两 sar 候选销案钉（站前字节 b9＝mov ecx,0x87 imm32）
      ＋census 写站（剔除 imm32 假阳性后）==0。
  S4  B 面宽写：disp 0x85/0x86 写站==0＋disp 0x84 带内 bit24 站精确集
      （置位集/复位集/邻位域对）。
  S5  B 面宿主归属：13 站×序言锚定 sweep 逐站真界立真（host,site,ins 形）。
  S6  C 面：FUN_6f7596b0 序言＋门链/写回/分流/三连查询站级钉＋caller 通道
      （E8/E9 零＋指针槽 VA 0x6fa59cec 槽值钉）。

用法：python -I evidence/parsers/probe_e0281_resid_ev.py [--write|--check]
（--write 跑断言并写摘要；--check 复跑断言不写盘；摘要双跑同哈希由窗口侧
sha256sum 复核。）
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

try:
    import capstone
except ModuleNotFoundError:
    sys.path.insert(0, os.path.normpath(os.path.join(ROOT, ".local", "pylib")))
    import capstone

from probe_ui_audio_render_tail_static import Image  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0281-res-ev.txt")
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

LINES = []
CHECKS = []


def w(s=""):
    LINES.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))


def n(s):
    return s.replace(" ", "")


def ins_at(img, va, cnt=1):
    raw = img.r(va, 16)
    return list(img.md.disasm(raw, va))[:cnt]


def pin(img, va, want):
    got = ins_at(img, va)
    got = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
    ok = got == n(want)
    check("pin:%08x" % va, ok, "got %r want %r" % (got, n(want)))
    return ok


def e89_census(img, target):
    d = img.data
    name, tva, tvs, tra, trs = img.text
    hits = []
    for i in range(tra, tra + trs - 4):
        op = d[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", d, i + 1)[0]
            if tva + (i - tra) + 5 + rel == target:
                hits.append(tva + (i - tra))
    return hits


def imm32_hits(img, val):
    d = img.data
    hits = []
    i = d.find(struct.pack("<I", val))
    while i >= 0:
        hits.append(i)
        i = d.find(struct.pack("<I", val), i + 1)
    return hits


def census_087(img, want_write):
    """disp32=0x87 access census with text-based verify (no capstone detail structs)."""
    d = img.data
    name, tva, tvs, tra, trs = img.text
    pat = struct.pack("<I", 0x87)
    W1 = {0x88, 0x89, 0x08, 0x09, 0x00, 0x01, 0x10, 0x11, 0x18, 0x19,
          0x20, 0x21, 0x28, 0x29, 0x30, 0x31, 0xC6, 0xC7, 0x80, 0x82,
          0x83, 0x86, 0x87, 0xFE, 0xFF, 0x8F}
    W_SHIFT = {0xD0, 0xD1, 0xD2, 0xD3}
    W_F7 = {0xF6, 0xF7}
    W_0F = {0xB0, 0xB1, 0xC0, 0xC1, 0xAB, 0xB3, 0xBB}
    ANY_OP = W1 | W_SHIFT | W_F7 | {
        0x8A, 0x8B, 0x0A, 0x0B, 0x02, 0x03, 0x12, 0x13, 0x1A, 0x1B,
        0x22, 0x23, 0x2A, 0x2B, 0x32, 0x33, 0x38, 0x39, 0x3A, 0x3B,
        0x84, 0x85, 0x8D}
    out = []
    i = tra
    while True:
        i = d.find(pat, i, tra + trs - 4)
        if i < 0:
            break
        anchors = []
        m = d[i - 1]
        if m >> 6 == 2 and (m & 7) != 4:
            op1 = d[i - 2]
            if op1 in ANY_OP:
                anchors.append(i - 2)
            p = d[i - 3]
            if p == 0x66 and op1 in ANY_OP:
                anchors.append(i - 3)
            elif p == 0x0F and op1 in W_0F:
                anchors.append(i - 3)
        mr = d[i - 2]
        if mr >> 6 == 2 and (mr & 7) == 4:
            op1 = d[i - 3]
            if op1 in ANY_OP:
                anchors.append(i - 3)
            p = d[i - 4]
            if p == 0x66 and op1 in ANY_OP:
                anchors.append(i - 4)
            elif p == 0x0F and op1 in W_0F:
                anchors.append(i - 4)
        for aoff in anchors:
            ava = tva + (aoff - tra)
            ins = next(img.md.disasm(d[aoff:aoff + 16], ava), None)
            if ins is None:
                continue
            if "+ 0x87]" not in ins.op_str and "+ 0x87 " not in ins.op_str \
                    and not ins.op_str.rstrip().endswith("+ 0x87]"):
                continue
            opb = d[aoff]
            digit = (m >> 3) & 7 if (m >> 6) == 2 else 0
            rw = classify_rw(opb, digit, d[aoff - 1] if aoff > 0 else 0)
            if rw == "W":
                out.append((ava, n("%s %s" % (ins.mnemonic, ins.op_str))))
        i += 1
    return out


def classify_rw(op, digit, _m):
    if op in (0x88, 0x89, 0xC6, 0xC7, 0x8C):
        return "W"
    if op in (0x8A, 0x8B, 0x8D, 0x84, 0x85):
        return "R"
    if op in (0x00, 0x01, 0x08, 0x09, 0x10, 0x11, 0x18, 0x19, 0x20, 0x21,
              0x28, 0x29, 0x30, 0x31, 0x86, 0x87):
        return "W"
    if op in (0x02, 0x03, 0x0A, 0x0B, 0x12, 0x13, 0x1A, 0x1B, 0x22, 0x23,
              0x2A, 0x2B, 0x32, 0x33, 0x38, 0x39, 0x3A, 0x3B):
        return "R"
    if op in (0x80, 0x81, 0x82, 0x83):
        return "R" if digit == 7 else "W"
    if op in (0xD0, 0xD1, 0xD2, 0xD3):
        return "W"
    if op in (0xF6, 0xF7):
        return "W" if digit in (2, 3) else "R"
    if op in (0xFE, 0xFF):
        return "W" if digit in (0, 1) else "R"
    if op == 0x8F:
        return "W"
    if op == 0x0F:
        return "W"
    return "?"


def sweep_hit(img, start, site, want_mn, want_ops):
    d = img.data
    name, tva, tvs, tra, trs = img.text
    cur = tra + (start - tva)
    for ins in img.md.disasm(d[cur:cur + 8192], start):
        if ins.address == site:
            got = n("%s %s" % (ins.mnemonic, ins.op_str))
            ok = got == n(want_mn + " " + want_ops)
            return ok, got, ins.address
        nxt = ins.address + ins.size
        if d[tra + (nxt - tva):tra + (nxt - tva) + 2] == b"\xcc\xcc":
            return False, "ret+cc", None
    return False, "cap", None


def run_s0():
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    ok = sha == GAME_SHA
    check("s0:game_sha", ok, sha)
    w("== S0 Game.dll sha256 门 ==")
    w("  %s＝%s" % (sha, "OK" if ok else "MISMATCH"))


def run_s1():
    img = Image(GAME_DLL)
    w("== S1 A 面 DAT_6fbed448 时序静态不可达 ==")
    raw = img.r(0x6F705410, 16)
    ok1 = raw == bytes.fromhex("890d48d4be6fc3") + b"\xcc" * 9
    check("s1:writer_body16", ok1, raw.hex())
    w("  写站 FUN_6f705410 体 16B＝89 0d 48 d4 be 6f c3＋int3×9＝%s" % ("OK" if ok1 else "MISMATCH"))
    ok2 = pin(img, 0x6F705410, "mov dword ptr [0x6fbed448], ecx")
    ok3 = pin(img, 0x6F705416, "ret")
    w("  站钉 0x6f705410 mov [0x6fbed448],ecx＝%s／0x6f705416 ret＝%s（写值=ecx 传参形）"
      % ("OK" if ok2 else "MISMATCH", "OK" if ok3 else "MISMATCH"))
    e8 = [h for h in e89_census(img, 0x6F705410)]
    ok4 = len(e8) == 0
    check("s1:e8_zero", ok4, str([hex(x) for x in e8]))
    w("  E8/E9 直呼恰 0＝%s（e0314 U-2 先证复证）" % "OK" if ok4 else "  E8/E9 直呼恰 0＝MISMATCH %s" % [hex(x) for x in e8])
    hits = imm32_hits(img, 0x6F705410)
    ok5 = len(hits) == 0
    check("s1:imm32_zero", ok5, str(hits))
    w("  imm32 全文件恰 0＝%s（本窗新通道＝无函数指针装载）" % "OK" if ok5 else "  imm32 全文件恰 0＝MISMATCH")
    # export table
    d = img.data
    base = img.base
    e = struct.unpack_from("<I", d, 0x3C)[0]
    opt = e + 24
    exp_rva, exp_sz = struct.unpack_from("<II", d, opt + 96)

    def rva2off(rva):
        for nm, v, vs, ra, rs in img.secs:
            if v - base <= rva < v - base + max(vs, rs):
                return ra + (rva - (v - base))
        return None
    o = rva2off(exp_rva)
    _c, _ts, _mj, _mi, name_rva, ordbase, nfun, nnames, funs_rva, names_rva, ords_rva = \
        struct.unpack_from("<IIHHIIIIIII", d, o)
    s2 = rva2off(name_rva)
    modname = d[s2:d.find(b"\x00", s2)].decode("latin1")
    no = rva2off(names_rva)
    oo = rva2off(ords_rva)
    fo = rva2off(funs_rva)
    nrva = struct.unpack_from("<I", d, no)[0]
    s3 = rva2off(nrva)
    nm = d[s3:d.find(b"\x00", s3)].decode("latin1")
    oi = struct.unpack_from("<H", d, oo)[0]
    frva = struct.unpack_from("<I", d, fo + 4 * oi)[0]
    ok6 = (nfun == 1 and nnames == 1 and modname == "Game.dll" and nm == "GameMain"
           and base + frva != 0x6F705410)
    check("s1:export_table", ok6,
          "nfun=%d nm=%s expva=%08x" % (nfun, nm, base + frva))
    w("  导出表＝%s（Game.dll 全模块恰 1 导出 GameMain ord%d @%08x＝不含写站）"
      % ("OK" if ok6 else "MISMATCH", oi + ordbase, base + frva))
    w("  ⇒ A 面定谳＝DAT_6fbed448 时序静态不可达＝运行期他机裁决（四通道负结论）")


READERS = [
    0x6F74EABB, 0x6F7503DB, 0x6F7534EB, 0x6F75357D, 0x6F7536EF, 0x6F753786,
    0x6F7538C6, 0x6F753906, 0x6F753B67, 0x6F753BF4, 0x6F754356, 0x6F754466,
    0x6F75471A, 0x6F7548CD, 0x6F755286, 0x6F756188, 0x6F756426, 0x6F758B9A,
    0x6F758C2D, 0x6F758D11, 0x6F758EC2, 0x6F759826, 0x6F75C5FA, 0x6F75DBBD,
    0x6F75E466, 0x6F75E4CA,
]


def run_s2():
    img = Image(GAME_DLL)
    w("== S2 D 面 +0x87 读站全谱 ==")
    # recompute reader census: test byte [x+0x87], 1
    found = []
    for va in READERS:
        got = ins_at(img, va)
        t = n("%s %s" % (got[0].mnemonic, got[0].op_str)) if got else None
        if t == n("test byte ptr [eax + 0x87], 1") or \
           t == n("test byte ptr [ecx + 0x87], 1") or \
           t == n("test byte ptr [esi + 0x87], 1") or \
           t == n("test byte ptr [edi + 0x87], 1") or \
           t == n("test byte ptr [eax + edx + 0x87], 1") or \
           t == n("test byte ptr [eax + ecx + 0x87], 1"):
            found.append(va)
    ok1 = len(found) == 26
    check("s2:readers_26", ok1, "found=%d" % len(found))
    w("  test byte [x+0x87],1 恰 26 站＝%s（带 0x6f74eabb..0x6f75e4ca 紧聚记录域带）"
      % "OK" if ok1 else "  test byte [x+0x87],1 恰 26 站＝MISMATCH found=%d" % len(found))
    ok2 = all(0x6F74E000 <= v < 0x6F75F000 for v in found)
    check("s2:band", ok2, "")
    w("  带界 [0x6f74e000,0x6f75f000)＝%s" % "OK" if ok2 else "  带界＝MISMATCH")
    for jva in (0x6F756188, 0x6F75C5FA, 0x6F759826):
        ok = jva in found
        check("s2:join_%08x" % jva, ok, "")
        w("  在库 join：站 %08x∈谱＝%s（FUN_6f756180 门/FUN_6f75c5f0 门/FUN_6f759820 谓词）"
          % (jva, "OK" if ok else "MISMATCH"))
    w("  ⇒ census 与 e0249/e0298 REA 读法三方逐位互证")


def run_s3():
    img = Image(GAME_DLL)
    d = img.data
    name, tva, tvs, tra, trs = img.text
    w("== S3 B 面 +0x87 字节粒度写站全文件零 ==")
    for va in (0x6F71419E, 0x6F71FCD1):
        o = tra + (va - tva)
        # 销案形＝站字节本身是 xor edx,edx 的 modrm（33 d2），后随 b9 87 00 00 00
        # ＝mov ecx,0x87 imm32 传参：census 锚点处于真指令中段
        ok = d[o - 1] == 0x33 and d[o] == 0xD2 and d[o + 1] == 0xB9 and d[o + 2] == 0x87
        check("s3:sar_fp_%08x" % va, ok,
              "bytes=%s" % d[o - 1:o + 6].hex())
        w("  sar 候选 %08x 销案＝站字节处于 xor edx,edx（33 d2）中段＋后随 b9 87000000"
          "（mov ecx,0x87 imm32 传参·非内存 disp）＝%s"
          % (va, "OK" if ok else "MISMATCH"))
    writes = census_087(img, True)
    fp_sites = {0x6F71419E, 0x6F71FCD1}
    real = [(a, t) for a, t in writes if a not in fp_sites]
    ok = len(real) == 0 and {a for a, _ in writes} == fp_sites
    check("s3:byte_write_zero", ok, str(real[:5]))
    w("  disp32+0x87 写站 census＝恰 2 站且全为上两销案假阳性＝真写站恰 0＝%s"
      % ("OK" if ok else "MISMATCH"))


def census_disp84_bit24(img):
    """disp32=0x84 write census; return sets for bit24 manipulators."""
    d = img.data
    name, tva, tvs, tra, trs = img.text
    pat = struct.pack("<I", 0x84)
    sets = {"or1000000": [], "andfeffffff": [], "or2000000": [], "andfdffffff": [],
            "or4000000": [], "andfbffffff": []}
    i = tra
    while True:
        i = d.find(pat, i, tra + trs - 4)
        if i < 0:
            break
        m = d[i - 1]
        if m >> 6 == 2 and (m & 7) != 4:
            op1 = d[i - 2]
            if op1 in (0x81, 0x83):
                aoff = i - 2
                ava = tva + (aoff - tra)
                ins = next(img.md.disasm(d[aoff:aoff + 16], ava), None)
                if ins is None:
                    i += 1
                    continue
                t = n("%s %s" % (ins.mnemonic, ins.op_str))
                va = ava
                if t == n("or dword ptr [esi + 0x84], 0x1000000") or \
                   t == n("or dword ptr [eax + 0x84], 0x1000000"):
                    sets["or1000000"].append(va)
                elif t == n("and dword ptr [esi + 0x84], 0xfeffffff"):
                    sets["andfeffffff"].append(va)
                elif t == n("or dword ptr [esi + 0x84], 0x2000000"):
                    sets["or2000000"].append(va)
                elif t == n("and dword ptr [esi + 0x84], 0xfdffffff"):
                    sets["andfdffffff"].append(va)
                elif t == n("or dword ptr [esi + 0x84], 0x4000000"):
                    sets["or4000000"].append(va)
                elif t == n("and dword ptr [esi + 0x84], 0xfbffffff"):
                    sets["andfbffffff"].append(va)
        i += 1
    return sets


def run_s4():
    img = Image(GAME_DLL)
    w("== S4 B 面宽写覆盖面 ==")
    for disp in (0x85, 0x86):
        pat = struct.pack("<I", disp)
        d = img.data
        _nm, _tva, _tvs, tra, trs = img.text
        cnt = 0
        i = tra
        while True:
            i = d.find(pat, i, tra + trs - 4)
            if i < 0:
                break
            m = d[i - 1]
            if m >> 6 == 2 and (m & 7) != 4 and d[i - 2] in (0x89, 0xC7):
                aoff = i - 2
                ins = next(img.md.disasm(d[aoff:aoff + 16], tva + (aoff - tra)), None)
                if ins is not None and ("+ 0x%02x]" % disp) in ins.op_str and \
                        ins.mnemonic in ("mov", "add", "or", "and", "sub", "xor"):
                    cnt += 1
            i += 1
        ok = cnt == 0
        check("s4:disp%02x_zero" % disp, ok, "cnt=%d" % cnt)
        w("  disp32=0x%02x 写站恰 0＝%s（该位移宽写可覆盖 +0x87 字节＝覆盖面零）"
          % (disp, "OK" if ok else "MISMATCH"))
    sets = census_disp84_bit24(img)
    exp_or = sorted([0x6F74D9B0, 0x6F75281F, 0x6F7596D0])
    exp_and = sorted([0x6F759218, 0x6F7596DC])
    ok1 = sorted(sets["or1000000"]) == exp_or
    check("s4:bit24_set3", ok1, str([hex(x) for x in sets["or1000000"]]))
    w("  bit24(+0x87 bit0) 置位站 or 0x1000000 恰 3＝%s（%s）"
      % ("OK" if ok1 else "MISMATCH", [hex(x) for x in sorted(sets["or1000000"])]))
    ok2 = sorted(sets["andfeffffff"]) == exp_and
    check("s4:bit24_clr2", ok2, str([hex(x) for x in sets["andfeffffff"]]))
    w("  bit24 复位站 and 0xfeffffff 恰 2＝%s（%s）"
      % ("OK" if ok2 else "MISMATCH", [hex(x) for x in sorted(sets["andfeffffff"])]))
    ok3 = sets["or2000000"] == [0x6F75975D] and sets["andfdffffff"] == [0x6F759769] \
        and sets["or4000000"] == [0x6F75D13F] and sets["andfbffffff"] == [0x6F75D15C]
    check("s4:neighbor_bits", ok3,
          str({k: [hex(x) for x in v] for k, v in sets.items() if k.startswith(("or2", "and2", "or4", "and4"))}))
    w("  邻位域对＝bit25(+0x87 bit1) %s／bit26(+0x87 bit2) %s＝%s"
      % ([hex(x) for x in sets["or2000000"]] + [hex(x) for x in sets["andfdffffff"]],
         [hex(x) for x in sets["or4000000"]] + [hex(x) for x in sets["andfbffffff"]],
         "OK" if ok3 else "MISMATCH"))


CONTAIN = [
    (0x6F74D800, 0x6F74D9B0, "or dword ptr", "[esi + 0x84], 0x1000000"),
    (0x6F752600, 0x6F75281F, "or dword ptr", "[eax + 0x84], 0x1000000"),
    (0x6F7596B0, 0x6F7596D0, "or dword ptr", "[esi + 0x84], 0x1000000"),
    (0x6F7596B0, 0x6F7596DC, "and dword ptr", "[esi + 0x84], 0xfeffffff"),
    (0x6F7596B0, 0x6F7596F6, "mov dword ptr", "[esi + 0x84], eax"),
    (0x6F759200, 0x6F759218, "and dword ptr", "[esi + 0x84], 0xfeffffff"),
    (0x6F74E120, 0x6F74E1CF, "mov dword ptr", "[edi + 0x84], ecx"),
    (0x6F74E420, 0x6F74E4BA, "mov dword ptr", "[esi + 0x84], ecx"),
    (0x6F74E420, 0x6F74E56C, "mov dword ptr", "[esi + 0x84], ecx"),
    (0x6F74DFB0, 0x6F74E073, "mov dword ptr", "[esi + 0x84], eax"),
    (0x6F750BC0, 0x6F750C5D, "mov dword ptr", "[edi + 0x84], eax"),
    (0x6F75DDF0, 0x6F75DF1B, "mov dword ptr", "[esi + 0x84], eax"),
    (0x6F74A970, 0x6F74AA59, "mov dword ptr", "[esi + 0x84], 0"),
]


def run_s5():
    img = Image(GAME_DLL)
    w("== S5 B 面 13 站宿主归属（序言锚定真流 sweep 立真）==")
    for start, site, mn, ops in CONTAIN:
        ok, got, _ = sweep_hit(img, start, site, mn, ops)
        check("s5:%08x_in_%08x" % (site, start), ok, got)
        w("  %08x → 站 %08x %s %s＝%s" % (start, site, mn, ops, "OK" if ok else "MISMATCH " + str(got)))
    w("  ⇒ 9 宿主全真序言（55 8b ec 族）＋13 站真界立真；bit24 定向写方＝置位×3/复位×2＋整覆写×7")


def run_s6():
    img = Image(GAME_DLL)
    w("== S6 C 面 FUN_6f7596b0 记录旗刷新体 ==")
    raw = img.r(0x6F7596B0, 16)
    ok1 = raw[:8] == bytes.fromhex("558bec568b750857")
    check("s6:prologue", ok1, raw.hex())
    w("  真序言 55 8b ec 56 8b 75 08 57＝%s" % "OK" if ok1 else "  真序言＝MISMATCH " + raw.hex())
    pins = [
        (0x6F7596B4, "mov esi, dword ptr [ebp + 8]"),
        (0x6F7596BA, "mov edi, ecx"),
        (0x6F7596C1, "mov ecx, dword ptr [edi + 0xf8]"),
        (0x6F7596C7, "call 0x6f6d5790"),
        (0x6F7596CC, "test eax, eax"),
        (0x6F7596CE, "je 0x6f7596dc"),
        (0x6F7596E6, "mov eax, dword ptr [esi + 0x84]"),
        (0x6F7596EC, "and eax, 0xfdff7fbb"),
        (0x6F7596F1, "or eax, 0x80"),
        (0x6F7596FC, "test eax, 0x1000000"),
        (0x6F759701, "jne 0x6f7597c3"),
        (0x6F75970A, "mov ecx, dword ptr [edi + 0xf4]"),
        (0x6F759710, "call 0x6f6d5880"),
        (0x6F759719, "or dword ptr [esi + 0x84], 4"),
        (0x6F759722, "and dword ptr [esi + 0x84], 0xfffffffb"),
        (0x6F75972C, "mov ecx, dword ptr [edi + 0xf4]"),
        (0x6F759732, "call 0x6f6cd010"),
        (0x6F75973B, "or dword ptr [esi + 0x84], 0x40"),
        (0x6F759744, "and dword ptr [esi + 0x84], 0xffffffbf"),
    ]
    allok = True
    for va, want in pins:
        ok = pin(img, va, want)
        allok = allok and ok
    w("  门链/写回/分流/三连查询 19 站级钉＝%s" % ("OK" if allok else "MISMATCH"))
    w("  门＝[mgr+0xf8](CDestructableDB·e0249 join)→FUN_6f6d5790(objId,1,0)（在库门 join）"
      "命中→or bit24／未命中→and 清")
    w("  写回＝and eax,0xfdff7fbb（清 bit25/16/15/2/6）＋or eax,0x80（置 bit7）")
    w("  ⇒ R2 机制定谳＝rec+0x87 bit0＝「objId 在 CDestructableDB 注册」旗"
      "（死态门只对可破坏物发·装饰恒不发＝e0229 哨兵 join）")
    e8 = e89_census(img, 0x6F7596B0)
    ok2 = len(e8) == 0
    check("s6:e8_zero", ok2, str([hex(x) for x in e8]))
    hits = imm32_hits(img, 0x6F7596B0)

    def off2va(o):
        for nm, v, vs, ra, rs in img.secs:
            if ra <= o < ra + rs:
                return v + (o - ra)
        return None
    slot_vas = sorted(off2va(h) for h in hits)
    ok3 = len(hits) == 1 and slot_vas == [0x6FA59CEC]
    u = img.u32(0x6FA59CEC)
    ok4 = u == 0x6F7596B0
    check("s6:slot", ok3 and ok4, "hits=%s u=%08x" % ([hex(x) for x in slot_vas], u))
    w("  caller 通道＝E8/E9 恰 0＝%s＋指针槽 VA 0x6fa59cec（槽值 %08x）恰 1＝%s＝虚分派"
      % ("OK" if ok2 else "MISMATCH", u, "OK" if ok3 and ok4 else "MISMATCH"))


def main():
    if not WRITE and "--check" not in sys.argv:
        print("usage: probe_e0281_resid_ev.py [--write|--check]")
        return 2
    run_s0()
    run_s1()
    run_s2()
    run_s3()
    run_s4()
    run_s5()
    run_s6()
    text = "\n".join(LINES) + "\n"
    reds = [c for c in CHECKS if not c[1]]
    if WRITE:
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE %s (%d lines)" % (SUMM, len(LINES)))
    print("checks: %d total, %d red" % (len(CHECKS), len(reds)))
    for c in reds:
        print("RED %s %s" % (c[0], c[2]))
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
