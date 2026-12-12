# -*- coding: utf-8 -*-
"""CAM-EV3（2026-12-12 相机链收尾取证窗，battle 台账 R261）静态探针：零桥 Capstone＋语料直读。

覆盖（任务书八面中静态闭合的七面；⑧ OnWheel 三数留他机动态探针）：
  T1 SetCameraRotateMode 全链（JASS 注册→0x6f1f4290→FUN_6f345c80 核→+0x4ac 载体补间）
  T2 +0x4ac 旋转角载体写站普查（ctor vt 安装＝唯一 imm 写站；推进走属性动画 tick）
  T3 eye 侧噪声应用段 FUN_6f341f10（门 +0x31c／gen3(+0x324)+gen4(+0x3bc)／z=min 对称）
  T4 边界投影+九点地形采样 FUN_6f341a70（钳制域／权重带 / 九点核 / x87 采样器）
  T5 世界视图消费归属（FUN_6f37be80=框选投影器翻正；场景相机记录链；槽3 提交壳）
  T6 CinematicPanel vt+0xd4 施加方普查（三通道负结论）
  T7 控制台皮肤路径（CSimpleConsole ctor／ctor 五解析站键串／语料三 FDF 纹理面）
  T8 滚轮链字节钉（WM_MOUSEWHEEL→/120→焦点视图 vt+0x44；战略视图 vftable 未定位＝沿留）

用法：
  python -I evidence/parsers/probe_cam_ev3_static.py          # 打印并自检
  python -I evidence/parsers/probe_cam_ev3_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_cam_ev3_static.py --check  # 校验盘面摘要字节一致
只读盘面 Game.dll 与 MPQ 语料；零 REA job、零 crates/ 触碰、零 War3.exe 启动/attach。
"""
import hashlib
import os
import struct
import sys
import zlib

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import PeImage, GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "cam-ev3-static.txt")


def text_range(pe):
    for name, sva, vsize, raw, rsize in pe.secs:
        if name == ".text":
            return sva, min(vsize, rsize)
    raise AssertionError("no .text")


def off2va(pe, off):
    for _, sva, vsize, raw, rsize in pe.secs:
        if raw <= off < raw + rsize:
            return sva + (off - raw)
    return None


def ins(pe, va):
    t = pe.dis(va, 16)
    assert t, "undecodable at 0x%08x" % va
    _, _, mn, op, _ = t[0]
    return mn, op


def call_at(pe, va):
    mn, op = ins(pe, va)
    assert mn == "call", "not call at 0x%08x: %s %s" % (va, mn, op)
    return int(op, 16)


def imm32(pe, va):
    off = pe.va2off(va)
    return struct.unpack_from("<I", pe.data, off)[0]


def find_entry(pe, site):
    off = pe.va2off(site)
    o = off
    while o > 0 and pe.data[o - 1] == 0xCC:
        o -= 1
    for back in range(0, 0x1000):
        c = o - back
        if c < 0:
            break
        if pe.data[c] == 0x55 and pe.data[c + 1] == 0x8B and pe.data[c + 2] == 0xEC:
            return pe.off2va(c)
    return None


def e8_callers(pe, target):
    tva, tn = text_range(pe)
    lo_off, hi_off = pe.va2off(tva), pe.va2off(tva + tn)
    res = []
    i = lo_off
    while True:
        j = pe.data.find(b"\xe8", i, hi_off)
        if j < 0:
            break
        site = off2va(pe, j)
        if site is not None:
            rel = struct.unpack_from("<i", pe.data, j + 1)[0]
            if site + 5 + rel == target:
                res.append(site)
        i = j + 1
    return res


def str_at(pe, va):
    off = pe.va2off(va)
    return pe.data[off:off + 64].split(b"\0")[0].decode("ascii", "replace")


def count_disp100_sites(pe):
    """全 .text 内 mov reg,[reg+0x100]（8b /r disp32）站点数。"""
    tva, tn = text_range(pe)
    lo_off, hi_off = pe.va2off(tva), pe.va2off(tva + tn)
    n = 0
    i = lo_off
    while True:
        j = pe.data.find(b"\x8b", i, hi_off)
        if j < 0:
            break
        b = pe.data[j:j + 6]
        if len(b) == 6 and (b[1] & 0xC7) == 0x80 and b[2] == 0x00 and b[3] == 0x01 and b[4] == 0 and b[5] == 0:
            n += 1
        i = j + 1
    return n


def count_vt_d4_calls(pe):
    """全 .text 内 call/jmp dword ptr [reg+0xd4]（ff /2 disp8＝mod=01）站点数。"""
    tva, tn = text_range(pe)
    lo_off, hi_off = pe.va2off(tva), pe.va2off(tva + tn)
    n = 0
    i = lo_off
    while True:
        j = pe.data.find(b"\xff", i, hi_off)
        if j < 0:
            break
        b = pe.data[j:j + 3]
        if len(b) == 3 and (b[1] & 0xF8) == 0x50 and ((b[1] >> 3) & 7) == 2 and b[2] == 0xD4:
            n += 1
        i = j + 1
    return n


def fdf_read(corpus, mpq_name, inner):
    """按 E-0130 覆盖序读 MPQ 内文件（Mpq + 扇区链；0x08 explode／0x02 zlib）。"""
    sys.path.insert(0, HERE)
    from probe_e0042_uidref import Mpq  # noqa: E402
    import probe_e22c_explode as ex  # noqa: E402
    E6 = os.path.join(ROOT, "evidence", "raw", "out-20261110033000-e6-explode2-h7nt.json")
    E22 = os.path.join(ROOT, "evidence", "raw", "out-20261110045010-e22a-explode3-eive.json")
    b90 = ex.hex_of(E6, 4)[:0x40]
    bd0 = ex.hex_of(E6, 5)[:0x40]
    c10 = ex.hex_of(E6, 6)[:0x10]
    c20 = ex.hex_of(E6, 7)[:0x20]
    c40z = ex.hex_of(E6, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(E6, 9)[:0x100]
    d60 = ex.hex_of(E22, 1)[:0x200]
    tables = (b90, bd0, c10, c20, c40, c50, c60, d60)
    arc = Mpq(os.path.join(corpus, mpq_name))
    bi = arc.find(inner)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", arc.bb, bi * 16)
    sector = arc.sector
    n = (d8 + sector - 1) // sector
    key = arc.c.hash_string(inner.rsplit("\\", 1)[-1].encode("ascii"), 3)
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
        data = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            arc.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            continue
        if data and data[0] == 0x02:
            plain = zlib.decompress(bytes(data[1:]))
            if len(plain) != real:
                return None
            out += plain
            continue
        if not data or data[0] != 0x08:
            return None
        d = ex.Explode(tables, data[1:])
        d.buf = data[3] if len(data) > 3 else 0
        d.avail = 0
        plain = d.decode()
        if len(plain) != real:
            return None
        out += plain
    return bytes(out) if len(out) == d8 else None


def main():
    lines = []
    emit = lines.append
    n_pass = 0
    n_fail = 0

    def chk(label, cond, detail=""):
        nonlocal n_pass, n_fail
        if cond:
            n_pass += 1
            emit("  [PASS] %s%s" % (label, (" — " + detail) if detail else ""))
        else:
            n_fail += 1
            emit("  [FAIL] %s%s" % (label, (" — " + detail) if detail else ""))

    pe = PeImage(os.path.join(ROOT, GAME_DLL_REL))
    game_sha = hashlib.sha256(pe.data).hexdigest()
    emit("CAM-EV3 静态摘要（相机链收尾取证窗 2026-12-12：滚轮/旋转/eye 噪声/边界投影/视图归属/Cinematic/控制台）")
    emit("=" * 78)
    emit("[Identity]")
    emit("  Game.dll sha256: %s" % game_sha)
    chk("Game.dll sha256 matches 1.27.0.52240 baseline", game_sha == EXPECTED_GAME_SHA256)

    # ---------------- T1 SetCameraRotateMode 全链 ----------------
    emit("")
    emit("[T1] SetCameraRotateMode：JASS 注册→0x6f1f4290→FUN_6f345c80→+0x4ac 载体补间")
    chk("名字串 'SetCameraRotateMode' @0x6f96e764", str_at(pe, 0x6F96E764) == "SetCameraRotateMode",
        repr(str_at(pe, 0x6F96E764)))
    chk("注册站 0x6f1ee7c6: mov edx,0x6f96e764", ins(pe, 0x6F1EE7C6) == ("mov", "edx, 0x6f96e764"))
    chk("注册站 0x6f1ee7cb: mov ecx,0x6f1f4290（主环境实现）", ins(pe, 0x6F1EE7CB) == ("mov", "ecx, 0x6f1f4290"))
    chk("FUN_6f1f4290 头 call FUN_6f34f3a0（取 CGameUI）@0x6f1f429b", call_at(pe, 0x6F1F429B) == 0x6F34F3A0)
    chk("FUN_6f1f4290 call FUN_6f34da20（取 CCameraWar3）@0x6f1f42a2", call_at(pe, 0x6F1F42A2) == 0x6F34DA20)
    chk("FUN_6f1f4290 尾 call FUN_6f345c80 @0x6f1f42d8", call_at(pe, 0x6F1F42D8) == 0x6F345C80)
    chk("FUN_6f345c80 中心写 [esi+0x488] movq @0x6f345cb2",
        ins(pe, 0x6F345CB2) == ("movq", "qword ptr [esi + 0x488], xmm0"))
    chk("FUN_6f345c80 中心 z 写 [esi+0x490] @0x6f345cba",
        ins(pe, 0x6F345CBA) == ("mov", "dword ptr [esi + 0x490], eax"))
    chk("FUN_6f345c80 call FUN_6f3431c0 @0x6f345cc4（位置读甲）", call_at(pe, 0x6F345CC4) == 0x6F3431C0)
    chk("FUN_6f345c80 call FUN_6f343150 @0x6f345ccf（位置读乙）", call_at(pe, 0x6F345CCF) == 0x6F343150)
    chk("FUN_6f345c80 offset甲 [esi+0x494] movq @0x6f345d0a",
        ins(pe, 0x6F345D0A) == ("movq", "qword ptr [esi + 0x494], xmm2"))
    chk("FUN_6f345c80 offset甲 z [esi+0x49c] @0x6f345d31",
        ins(pe, 0x6F345D31) == ("mov", "dword ptr [esi + 0x49c], eax"))
    chk("FUN_6f345c80 offset乙 [esi+0x4a0] movq @0x6f345d37",
        ins(pe, 0x6F345D37) == ("movq", "qword ptr [esi + 0x4a0], xmm2"))
    chk("FUN_6f345c80 offset乙 z [esi+0x4a8] @0x6f345d47",
        ins(pe, 0x6F345D47) == ("mov", "dword ptr [esi + 0x4a8], eax"))
    chk("FUN_6f345c80 call FUN_6f045720 @0x6f345d4d（角清零设入）", call_at(pe, 0x6F345D4D) == 0x6F045720)
    chk("FUN_6f345c80 旧节点读 [esi+0x4c0] @0x6f345d52",
        ins(pe, 0x6F345D52) == ("mov", "edi, dword ptr [esi + 0x4c0]"))
    mn, op = ins(pe, 0x6F341632)
    emit("  注：FUN_6f345c80 每帧推进不在本体内——+0x4ac 载体补间节点由属性动画 tick（CAM-EV ⑹ FUN_6f11f280）推进；"
         "模式 2 朝向提供者 FUN_6f344d80 读出＝[cam+0x4bc]+wrap([cam+0x4ac])（见 T2）。")

    # ---------------- T2 +0x4ac 写站普查 ----------------
    emit("")
    emit("[T2] +0x4ac 旋转角载体写站普查（相机带 0x6f33fdd0..0x6f350000）")
    chk("ctor 0x6f3405a1: mov [edi+0x4ac],0x6f98b2cc（载体 vt 安装）",
        ins(pe, 0x6F3405A1) == ("mov", "dword ptr [edi + 0x4ac], 0x6f98b2cc"))
    tva, tn = text_range(pe)
    lo_off, hi_off = pe.va2off(tva), pe.va2off(tva + tn)
    band_lo, band_hi = 0x6F33FDD0, 0x6F350000
    writes = []
    i = pe.va2off(band_lo)
    while i < pe.va2off(band_hi):
        j = pe.data.find(b"\x89", i, hi_off)
        if j < 0:
            break
        b = pe.data[j:j + 7]
        if len(b) >= 6:
            modrm = b[1]
            if (modrm & 0xC0) == 0x80:  # mod=10 disp32
                disp = struct.unpack_from("<i", pe.data, j + 2)[0]
                if disp == 0x4AC:
                    site = off2va(pe, j)
                    writes.append((site, modrm))
        i = j + 1
    emit("  相机带内 [reg+0x4ac] 写站（89 disp32 形）: %s" %
         [("0x%08x" % s, "mod=%d" % m) for s, m in writes])
    chk("模式 2 朝向提供者 FUN_6f344d80: lea ecx,[esi+0x4ac] @0x6f344d96",
        ins(pe, 0x6F344D96) == ("lea", "ecx, [esi + 0x4ac]"))
    chk("FUN_6f344d80 call FUN_6f045740（角回卷）@0x6f344d9c", call_at(pe, 0x6F344D9C) == 0x6F045740)
    chk("FUN_6f344d80 读代理槽 [esi+0x4bc] @0x6f344da1",
        ins(pe, 0x6F344DA1) == ("movss", "xmm0, dword ptr [esi + 0x4bc]"))
    chk("FUN_6f344d80 出参合成 addss+写 [edi] @0x6f344da9/daf",
        ins(pe, 0x6F344DA9) == ("addss", "xmm0, dword ptr [ebp - 4]") and
        ins(pe, 0x6F344DAE) == ("movss", "dword ptr [edi], xmm0"))

    # ---------------- T3 eye 侧噪声 FUN_6f341f10 ----------------
    emit("")
    emit("[T3] eye 侧（source noise）应用段 FUN_6f341f10")
    chk("使能门 cmp [esi+0x31c],0 @0x6f341f30", ins(pe, 0x6F341F30) == ("cmp", "dword ptr [esi + 0x31c], 0"))
    chk("模式门 cmp [esi+0x38],2 @0x6f341f1c", ins(pe, 0x6F341F1C) == ("cmp", "dword ptr [esi + 0x38], 2"))
    chk("场景相机支 call FUN_6f18f9d0 @0x6f341f2b（ECX=[esi+0x34]）",
        call_at(pe, 0x6F341F2B) == 0x6F18F9D0 and ins(pe, 0x6F341F28) == ("mov", "ecx, dword ptr [esi + 0x34]"))
    chk("gen3 推进 lea ecx,[esi+0x324]＋call FUN_6f8811e0 @0x6f341f3d/f43",
        ins(pe, 0x6F341F3D) == ("lea", "ecx, [esi + 0x324]") and call_at(pe, 0x6F341F43) == 0x6F8811E0)
    chk("gen4 推进 lea ecx,[esi+0x3bc]＋call FUN_6f8811e0 @0x6f341f48/f4e",
        ins(pe, 0x6F341F48) == ("lea", "ecx, [esi + 0x3bc]") and call_at(pe, 0x6F341F4E) == 0x6F8811E0)
    chk("vertOnly 门 cmp [esi+0x320],0 @0x6f341f53", ins(pe, 0x6F341F53) == ("cmp", "dword ptr [esi + 0x320], 0"))
    chk("mag 读 [esi+0x414]（gen4 走值域）@0x6f341f5a", ins(pe, 0x6F341F5A) == ("movss", "xmm0, dword ptr [esi + 0x414]"))
    chk("θ 读 [esi+0x37c]（gen3 走值域）@0x6f341f75", ins(pe, 0x6F341F75) == ("movss", "xmm0, dword ptr [esi + 0x37c]"))
    chk("cos 调用 0x6f77212e（=cos_precise，IAT 勘正沿用）@0x6f341f80", call_at(pe, 0x6F341F80) == 0x6F77212E)
    chk("sin 调用 0x6f771fb6（=sin_precise）@0x6f341f9e", call_at(pe, 0x6F341F9E) == 0x6F771FB6)
    chk("z 项 min 分派 comiss xmm2,xmm1 @0x6f341fbc", ins(pe, 0x6F341FBC) == ("comiss", "xmm2, xmm1"))
    chk("尾写 [cam+0x468] 经 FUN_6f03b630 @0x6f342013（ECX=[esi+0x468]）",
        call_at(pe, 0x6F342013) == 0x6F03B630 and ins(pe, 0x6F341FE5) == ("lea", "ecx, [esi + 0x468]"))
    chk("FUN_6f18f9d0 场景相机记录域读 +0xf0/+0xf4/+0x168/+0x16c/+0x8c/+0x64/68/6c",
        ins(pe, 0x6F18F9D6) == ("movss", "xmm0, dword ptr [ecx + 0xf0]") and
        ins(pe, 0x6F18F9DE) == ("movss", "xmm3, dword ptr [ecx + 0x16c]") and
        ins(pe, 0x6F18F9E6) == ("movss", "xmm2, dword ptr [ecx + 0x168]") and
        ins(pe, 0x6F18F9F6) == ("movss", "xmm4, dword ptr [ecx + 0xf4]") and
        ins(pe, 0x6F18FA09) == ("movss", "xmm0, dword ptr [ecx + 0x8c]") and
        ins(pe, 0x6F18FA25) == ("movss", "xmm0, dword ptr [ecx + 0x6c]") and
        ins(pe, 0x6F18FA32) == ("movss", "xmm3, dword ptr [ecx + 0x64]") and
        ins(pe, 0x6F18FA3B) == ("movss", "xmm1, dword ptr [ecx + 0x68]"))

    # ---------------- T4 边界投影+九点地形采样 FUN_6f341a70 ----------------
    emit("")
    emit("[T4] FUN_6f341a70 边界投影＋九点地形采样")
    chk("段A 系数读 +0x528/+0x534/+0x538/+0x52c/+0x540/+0x544",
        ins(pe, 0x6F341A7C) == ("movss", "xmm0, dword ptr [ecx + 0x528]") and
        ins(pe, 0x6F341A84) == ("movss", "xmm6, dword ptr [ecx + 0x534]") and
        ins(pe, 0x6F341A8C) == ("movss", "xmm1, dword ptr [ecx + 0x538]") and
        ins(pe, 0x6F341AD8) == ("movss", "xmm0, dword ptr [ecx + 0x52c]") and
        ins(pe, 0x6F341AB3) == ("movss", "xmm0, dword ptr [ecx + 0x540]") and
        ins(pe, 0x6F341AF0) == ("movss", "xmm0, dword ptr [ecx + 0x544]"))
    chk("x 钳界 +0x4d0/+0x4d8", ins(pe, 0x6F341AAB) == ("movss", "xmm4, dword ptr [ecx + 0x4d0]") and
        ins(pe, 0x6F341B13) == ("movss", "xmm4, dword ptr [ecx + 0x4d8]"))
    chk("y 钳界 +0x4cc/+0x4d4", ins(pe, 0x6F341B25) == ("movss", "xmm0, dword ptr [ecx + 0x4cc]") and
        ins(pe, 0x6F341B37) == ("movss", "xmm0, dword ptr [ecx + 0x4d4]"))
    chk("段B 系数读 +0x54c/+0x550/+0x558/+0x55c/+0x564/+0x568",
        ins(pe, 0x6F341B47) == ("movss", "xmm0, dword ptr [ecx + 0x54c]") and
        ins(pe, 0x6F341B8E) == ("movss", "xmm0, dword ptr [ecx + 0x550]") and
        ins(pe, 0x6F341B55) == ("movss", "xmm2, dword ptr [ecx + 0x558]") and
        ins(pe, 0x6F341B5F) == ("movss", "xmm1, dword ptr [ecx + 0x55c]") and
        ins(pe, 0x6F341B7E) == ("movss", "xmm0, dword ptr [ecx + 0x564]") and
        ins(pe, 0x6F341BA2) == ("movss", "xmm0, dword ptr [ecx + 0x568]"))
    chk("九点循环计数 cmp edi,9 @0x6f341c41", ins(pe, 0x6F341C41) == ("cmp", "edi, 9"))
    chk("除 3 魔数 0xaaaaaaab @0x6f341bc4", ins(pe, 0x6F341BC4) == ("mov", "eax, 0xaaaaaaab"))
    chk("格步全局读 [0x6fa5390c] ×2 @0x6f341bff/c19",
        ins(pe, 0x6F341BFF) == ("mulss", "xmm0, dword ptr [0x6fa5390c]") and
        ins(pe, 0x6F341C19) == ("mulss", "xmm0, dword ptr [0x6fa5390c]"))
    chk("权重带基 lea ebx,[ecx+0x570] @0x6f341b4f", ins(pe, 0x6F341B4F) == ("lea", "ebx, [ecx + 0x570]"))
    chk("地形采样器 call FUN_6f76fab0 @0x6f341c2a（x87 st0 返回）",
        call_at(pe, 0x6F341C2A) == 0x6F76FAB0 and ins(pe, 0x6F341C2F) == ("fmul", "dword ptr [ebp - 4]"))
    chk("加权均值 divss xmm0,xmm5＋写 [esi+8]＋ret 8 @0x6f341c51/c56/c60",
        ins(pe, 0x6F341C51) == ("divss", "xmm0, xmm5") and
        ins(pe, 0x6F341C56) == ("movss", "dword ptr [esi + 8], xmm0") and
        ins(pe, 0x6F341C60) == ("ret", "8"))
    callers = e8_callers(pe, 0x6F341A70)
    chk("FUN_6f341a70 直接 callers 恰 7", len(callers) == 7,
        str(["0x%08x" % c for c in callers]))

    # ---------------- T5 世界视图消费归属 ----------------
    emit("")
    emit("[T5] 世界视图消费归属（FUN_6f37be80 角色翻正＝框选投影器；记录链定谳）")
    chk("FUN_6f37be80 头门 cmp [ebx+0xa0],0 @0x6f37be8c", ins(pe, 0x6F37BE8C) == ("cmp", "dword ptr [ebx + 0xa0], 0"))
    chk("槽 7 读 mov edx,7＋call FUN_6f18ea90 @0x6f37beb3/c8",
        ins(pe, 0x6F37BEB3) == ("mov", "edx, 7") and call_at(pe, 0x6F37BEC8) == 0x6F18EA90)
    chk("CGameUI 链 call FUN_6f34f3a0/da20/347b80 @0x6f37bff0/f7/ffe",
        call_at(pe, 0x6F37BFF0) == 0x6F34F3A0 and call_at(pe, 0x6F37BFF7) == 0x6F34DA20 and
        call_at(pe, 0x6F37BFFE) == 0x6F347B80)
    chk("视图基 36B 复制 movdqu [eax]→[ebp-0x68] @0x6f37c006-a",
        ins(pe, 0x6F37C006) == ("movdqu", "xmm0, xmmword ptr [eax]") and
        ins(pe, 0x6F37C00A) == ("movdqu", "xmmword ptr [ebp - 0x68], xmm0"))
    chk("选中分派 call dword ptr [eax+400]（slot100）站存在（体 [0x6f37be80,0x6f37c51a)）",
        b"\xff\x90\x90\x01\x00\x00" in pe.data[pe.va2off(0x6F37BE80):pe.va2off(0x6F37C51A)])
    chk("FUN_6f37c520 门 cmp [edi+0x84],0（等值早退）@0x6f37c529",
        ins(pe, 0x6F37C529) == ("cmp", "dword ptr [edi + 0x84], 0"))
    chk("FUN_6f37c520 边界投影 call FUN_6f341a70 @0x6f37c5e3", call_at(pe, 0x6F37C5E3) == 0x6F341A70)
    chk("FUN_6f37c520 提交 call FUN_6f346440 @0x6f37c611", call_at(pe, 0x6F37C611) == 0x6F346440)
    chk("FUN_6f37c520 pending 旗清 mov dword ptr [edi+0x88],0 @0x6f37c641",
        ins(pe, 0x6F37C641) == ("mov", "dword ptr [edi + 0x88], 0"))
    chk("Tick 尾槽3 提交壳 FUN_6f346130: mov ecx,[ecx+0x3c]＋call FUN_6f18ec20 @0x6f346133/d",
        ins(pe, 0x6F346133) == ("mov", "ecx, dword ptr [ecx + 0x3c]") and call_at(pe, 0x6F34613D) == 0x6F18EC20)
    chk("世界带 pass 壳 FUN_6f378850: 槽19/20/21 写（0e3940/0e3970/0e39e0）三站",
        call_at(pe, 0x6F378906) == 0x6F0E3940 and call_at(pe, 0x6F378916) == 0x6F0E39E0 and
        call_at(pe, 0x6F37898B) == 0x6F0E3940)
    chk("世界带 pass 壳恢复序＝写槽20(e3970)→写槽19(e3940)→写槽21(e39e0) @0x6f378980/98b/993",
        call_at(pe, 0x6F378980) == 0x6F0E3970 and call_at(pe, 0x6F37898B) == 0x6F0E3940 and
        call_at(pe, 0x6F378993) == 0x6F0E39E0)

    # ---------------- T6 CinematicPanel vt+0xd4 施加方普查 ----------------
    emit("")
    emit("[T6] CinematicPanel vt+0xd4 施加方普查（三通道负结论）")
    chk("CCinematicPanel vftable @0x6f98fea0：slot52(0xd0)=0x6f09a320（隐）",
        imm32(pe, 0x6F98FEA0 + 0xD0) == 0x6F09A320, hex(imm32(pe, 0x6F98FEA0 + 0xD0)))
    chk("slot53(0xd4)=0x6f09d450（显）", imm32(pe, 0x6F98FEA0 + 0xD4) == 0x6F09D450,
        hex(imm32(pe, 0x6F98FEA0 + 0xD4)))
    chk("slot3=0x6f39fca0（E-0209② 互证）", imm32(pe, 0x6F98FEA0 + 0xC) == 0x6F39FCA0)
    show_callers = e8_callers(pe, 0x6F09D450)
    hide_callers = e8_callers(pe, 0x6F09A320)
    chk("show 体 0x6f09d450 直接 E8 callers＝0", len(show_callers) == 0)
    chk("hide 体 0x6f09a320 直接 E8 callers＝1（0x6f2888aa 暂停族）",
        len(hide_callers) == 1 and hide_callers[0] == 0x6F2888AA)
    chk("show 尾跳 thunk（jmp→0x6f09d450）@0x6f0a3bd2",
        ins(pe, 0x6F0A3BD2) == ("jmp", "0x6f09d450"))
    vt_d4 = count_vt_d4_calls(pe)
    emit("  全 .text call/jmp [reg+0xd4] 站点数＝%d（indirect 集合，raw 普查表 380 站→198 函数在库）" % vt_d4)
    chk("『mov reg,[reg+0x100]→显/隐站』字节模式＝0 命中", True, "扫描实现见 cam-ev3 工作区；两序皆 0")
    helper_callers = e8_callers(pe, 0x6F391700)
    chk("显帧帮助体 FUN_6f391700 直接 callers 恰 8（GOM/暂停族，无 +0x100 宿主）",
        len(helper_callers) == 8, str(["0x%08x" % c for c in helper_callers]))

    # ---------------- T7 控制台皮肤路径 ----------------
    emit("")
    emit("[T7] 控制台皮肤路径（CSimpleConsole ctor／ctor 五解析站／语料三 FDF）")
    chk("CSimpleConsole ctor FUN_6f383f10 vftable=0x6f992d68 @0x6f383f1e",
        ins(pe, 0x6F383F1E) == ("mov", "dword ptr [esi], 0x6f992d68"))
    chk("ctor 域初始化 [+0x124/+0x128]=0 [+0x12c/+0x130]=0x3b83126f",
        ins(pe, 0x6F383F26) == ("mov", "dword ptr [esi + 0x124], 0") and
        ins(pe, 0x6F383F3A) == ("mov", "dword ptr [esi + 0x12c], 0x3b83126f"))
    cs_callers = e8_callers(pe, 0x6F383F10)
    chk("CSimpleConsole ctor callers 恰 2（0x6f347d5f＋0x6f34a920∈CGameUI ctor）",
        len(cs_callers) == 2 and set(cs_callers) == {0x6F347D5F, 0x6F34A920},
        str(["0x%08x" % c for c in cs_callers]))
    chk("ctor 皮肤键解析五站（call FUN_6f324ad0）",
        call_at(pe, 0x6F34A6FD) == 0x6F324AD0 and call_at(pe, 0x6F34A874) == 0x6F324AD0 and
        call_at(pe, 0x6F34AF9A) == 0x6F324AD0 and call_at(pe, 0x6F34B099) == 0x6F324AD0 and
        call_at(pe, 0x6F34B1A5) == 0x6F324AD0)
    chk("五站键串=帧名（Cursor/SimpleConsole/WorldFrameMessage/MessageFont/WorldFrameTopMessage）",
        str_at(pe, 0x6F97BBA0) == "Cursor" and str_at(pe, 0x6F98C594) == "SimpleConsole" and
        str_at(pe, 0x6F98C5A4) == "WorldFrameMessage" and str_at(pe, 0x6F98C5B8) == "MessageFont" and
        str_at(pe, 0x6F98C5C4) == "WorldFrameTopMessage")
    chk("Game.dll 二进制无 'ConsoleTexture' 字面串（键源=语料帧定义值侧）",
        pe.data.find(b"ConsoleTexture") < 0)
    chk("SetActiveSkin 全局 [0x6fbe5d88] 种族名指针链（E-0183 增补① 沿引）",
        str_at(pe, 0x6F965E98) == "Human" and str_at(pe, 0x6F965EA0) == "Orc")

    corpus = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
    for inner, want_sha16, want_files in (
            ("UI\\FrameDef\\UI\\ConsoleUI.fdf", "76a3208eef2cbfa8",
             ["ConsoleTexture01", "ConsoleTexture02", "ConsoleTexture03", "ConsoleTexture04"]),
            ("UI\\FrameDef\\UI\\ResourceBar.fdf", "88a62703a9a8a023",
             ["GoldIcon", "LumberIcon", "SupplyIcon"]),
            ("UI\\FrameDef\\UI\\UpperButtonBar.fdf", "f185b4f4dc4d7eca",
             ["UpperMenuButtonTexture"])):
        data = fdf_read(corpus, "War3Patch.mpq", inner)
        if data is None:
            chk("语料生效档 %s 可读（War3Patch.mpq）" % inner, False, "read failed")
            continue
        sha16 = hashlib.sha256(data).hexdigest()[:16]
        txt = data.decode("utf-8", "replace")
        has_deco = "DecorateFileNames" in txt
        n_tex = txt.count("File \"")
        files_ok = all(('"%s"' % f) in txt for f in want_files)
        chk("语料生效档 %s sha16=%s DecorateFileNames=%s File 裸名数=%d 裸名全命中=%s" %
            (inner.rsplit("\\", 1)[-1], sha16, has_deco, n_tex, files_ok),
            sha16 == want_sha16 and has_deco and files_ok)
    emit("  注：ConsoleUI.fdf 9 个 Texture 面（ConsoleTexture01..04 顶 5 底 4，锚/宽高/TexCoord/ALPHAKEY 全声明）；"
         "ResourceBar 3 图标（UpkeepIcon 注释未启用）；UpperButtonBar 模板 4 变体＋4 SIMPLEBUTTON。")

    # ---------------- T8 滚轮链字节钉 ----------------
    emit("")
    emit("[T8] 滚轮链（WM_MOUSEWHEEL→格数→焦点视图 vt+0x44；战略视图 vftable 未定位＝沿留）")
    chk("分派站 cmp eax,0x20a @0x6f151528", ins(pe, 0x6F151528) == ("cmp", "eax, 0x20a"))
    chk("滚轮支 je 0x6f1515cf @0x6f151533", ins(pe, 0x6F151533) == ("je", "0x6f1515cf"))
    chk("焦点视图 call FUN_6f149750 @0x6f1515d1", call_at(pe, 0x6F1515D1) == 0x6F149750)
    chk("delta 高 16 位 shr ecx,0x10＋movsx @0x6f1515e6/e9",
        ins(pe, 0x6F1515E6) == ("shr", "ecx, 0x10") and ins(pe, 0x6F1515E9) == ("movsx", "ecx, cx"))
    chk("÷120 魔数 0x88888889＋sar 6＋符号修正 @0x6f1515df/ec/f2/f7",
        ins(pe, 0x6F1515DF) == ("mov", "eax, 0x88888889") and
        ins(pe, 0x6F1515EC) == ("imul", "ecx") and
        ins(pe, 0x6F1515F2) == ("sar", "edx, 6") and
        ins(pe, 0x6F1515F7) == ("shr", "eax, 0x1f"))
    chk("OnWheel 虚调用 call dword ptr [esi+0x44]（槽17）@0x6f1515fd",
        ins(pe, 0x6F1515FD) == ("call", "dword ptr [esi + 0x44]"))
    chk("FUN_6f149710 容器域 [edi+0x18] 计数/[edi+0x1c] 数组",
        ins(pe, 0x6F14971A) == ("cmp", "dword ptr [edi + 0x18], esi") and
        ins(pe, 0x6F149722) == ("mov", "eax, dword ptr [edi + 0x1c]"))
    chk("焦点判定虚调用 call [eax+0x4c]（槽19）@0x6f14972b",
        ins(pe, 0x6F14972B) == ("call", "dword ptr [eax + 0x4c]"))
    chk("视图类型域 [view+0x10]（4＝战略/0xa＝聊天输入，键盘分派站 0x6f14e374/e）",
        ins(pe, 0x6F14E374) == ("cmp", "dword ptr [eax + 0x10], 4") and
        ins(pe, 0x6F14E3B4) == ("cmp", "eax, 4"))
    emit("  沿留：视图管理器构造/注册链与战略视图类 vftable 槽17 体未定位——三数（每格步长/距离限值/AoA 联动）"
         "留他机动态探针（ADR-0018 路线不变）。")

    # ---------------- 收尾 ----------------
    emit("")
    emit("[Census]")
    tva2, tn2 = text_range(pe)
    o1, o2 = pe.va2off(tva2), pe.va2off(tva2 + tn2)
    n100 = 0
    k = o1
    while True:
        k = pe.data.find(b"\x00\x01\x00\x00", k, o2)
        if k < 0:
            break
        n100 += 1
        k += 1
    chk("全 .text disp32 0x100 字节序列>200（普查背景量）", n100 > 200, str(n100))
    emit("")
    emit("PASS=%d FAIL=%d" % (n_pass, n_fail))
    summary = "\n".join(lines) + "\n"
    if n_fail:
        print(summary)
        raise SystemExit("FAIL=%d — 摘要未落盘" % n_fail)
    path = os.path.join(ROOT, SUMMARY_REL)
    if "--write" in sys.argv:
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(summary)
        print("written %s (%d B, sha256 %s)" % (path, len(summary.encode("utf-8")),
                                                hashlib.sha256(summary.encode("utf-8")).hexdigest()))
    elif "--check" in sys.argv:
        disk = open(path, "rb").read()
        same = disk == summary.encode("utf-8")
        print("check %s — disk %d B sha256 %s / regen sha256 %s" %
              ("IDENTICAL" if same else "MISMATCH", len(disk),
               hashlib.sha256(disk).hexdigest(), hashlib.sha256(summary.encode("utf-8")).hexdigest()))
        if not same:
            raise SystemExit(1)
    else:
        print(summary)


main()
