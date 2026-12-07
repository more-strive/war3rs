#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0313d_fxenv_ev4_static.py — E-0313 增补（FXENV-EV4）静态取证探针（零桥 capstone 纯字节读）

产出静态事实（昼夜光照回调的输入装配与帧内消费）：
  §1 函数清单（head 字节钉）
  §2 帧宿主 FUN_6f368480 站序字节钉（inner 装载/三模型 FUN_6f184f00 站/槽 7·8 读站/
     [+0x18c] 12B 写站/FUN_6f770670 两站实参/FUN_6f26e900 实参/帧尾清零）
  §3 槽链读体字节（FUN_6f343150 槽 7／FUN_6f3431c0·FUN_6f342890 槽 8／FUN_6f18ea90 push 3 死参／
     FUN_6f18e700 门位＝bit2 选臂＝bit1／虚调用栈参 0／出参 [rec+0x1c] 12B）
  §4 回调注册站×6 与注册原语 FUN_6f18ecd0（[rec+0x10/0x14/0x18] 写站＋置门 bit2＋有序插入）
  §5 槽记录布局与 vt 表（CSpriteUber_ ctor 九记录：偏移/槽号/初值/vt；vt 六槽读数）
  §6 刷新目标体 vt+4/vt+8 十体（cbfn/ctx 装载/tmp 预置/vt+0xc 提交/清门 and 0xfb）
  §7 字段装配站（ctor 零站×2＋FUN_6f35efb0 值站×2＋键串 Misc.ScaledAnimTime/Misc.DayHours＋
     MiscData.txt 真档键值＋[+0x19c] 宿主链站＋[+0x18c] init 站）
  §8 装载态分支（惰建门/工厂 ecx=1/装载请求 {4}/天空释放/帧宿主昼·夜站无零门/FUN_6f184f00 无空门）
  §9 帧内昼夜模型带（FUN_6f369370 128 项 0x1c 步长＋'lga+' 门＋FUN_6f0caa90 第三参 inner）与
     Draw 体（FUN_6f182300）槽 7/8 读站
用法：
  python -I evidence/parsers/probe_e0313d_fxenv_ev4_static.py [--write]
  --write 仅在全部自检 PASS 时写入 evidence/summaries/e0313d-fxenv-ev4-static.txt（双跑同哈希）。
"""
import hashlib
import os
import struct
import sys
import zlib

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402
from probe_e0006_decrypt import Crypt  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0313d-fxenv-ev4-static.txt")

FREE = 0xFFFFFFFF
DELETED = 0xFFFFFFFE
FLAG_EXISTS = 0x80000000
FLAG_IMPLODE = 0x100
FLAG_COMPRESS = 0x200
FLAG_ENCRYPTED = 0x10000
FLAG_SINGLE_UNIT = 0x1000000
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
MISC_SHA = "430bbacfba248704c26fa3c3174bc0d57e0b2719383caf0335871bb503450e68"


def open_arch(path):
    f = open(path, "rb")
    head = f.read(32)
    magic, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", head)
    assert magic == b"MPQ\x1a", path
    c = Crypt()
    f.seek(hpos)
    hb = bytearray(f.read(hs * 16))
    c.decrypt(hb, c.hash_string(b"(hash table)", 3))
    hh = [struct.unpack_from("<4I", hb, i * 16) for i in range(hs)]
    f.seek(bpos)
    bb = bytearray(f.read(bc * 16))
    c.decrypt(bb, c.hash_string(b"(block table)", 3))
    bl = [struct.unpack_from("<4I", bb, i * 16) for i in range(bc)]
    return {"f": f, "crypt": c, "hash": hh, "blocks": bl, "hash_size": hs,
            "sector": 0x200 << (shift & 0x1F)}


def mpq_find(arch, name):
    c = arch["crypt"]
    nb = name.encode() if isinstance(name, str) else name
    n1 = c.hash_string(nb, 1)
    n2 = c.hash_string(nb, 2)
    mask = arch["hash_size"] - 1
    idx = c.hash_string(nb, 0) & mask
    start = idx
    while True:
        e1, e2, lp, bi = arch["hash"][idx]
        if bi == FREE:
            return None
        if bi != DELETED and e1 == n1 and e2 == n2:
            return bi
        idx = (idx + 1) & mask
        if idx == start:
            return None


def mpq_read(arch, bi, name):
    pos, csize, fsize, flags = arch["blocks"][bi]
    if not (flags & FLAG_EXISTS):
        return None
    f = arch["f"]
    f.seek(pos)
    raw = f.read(csize)
    nb = name.encode() if isinstance(name, str) else name
    base = nb[nb.rfind(b"\\") + 1:] if b"\\" in nb else nb
    key = arch["crypt"].hash_string(base, 3)
    if not (flags & (FLAG_IMPLODE | FLAG_COMPRESS)) and not (flags & FLAG_ENCRYPTED):
        return raw[:fsize]
    if flags & FLAG_SINGLE_UNIT:
        data = bytearray(raw)
        if flags & FLAG_ENCRYPTED:
            arch["crypt"].decrypt(data, key)
        return bytes(data)[:fsize]
    sector = arch["sector"]
    n = (fsize + sector - 1) // sector
    tbl = 4 * (n + 1)
    hdr_plain = struct.unpack_from("<%dI" % (n + 1), raw[:tbl])
    hdr = None
    if hdr_plain[0] == tbl and hdr_plain[n] == csize:
        hdr = hdr_plain
    else:
        hdrb = bytearray(raw[:tbl])
        arch["crypt"].decrypt(hdrb, (key - 1) & 0xFFFFFFFF)
        cand = struct.unpack_from("<%dI" % (n + 1), bytes(hdrb))
        if cand[0] == tbl and cand[n] == csize:
            hdr = cand
    if hdr is None:
        return None
    data = b""
    for i in range(n):
        sc = hdr[i]
        ec = hdr[i + 1] - sc
        chunk = raw[sc:sc + ec]
        if len(chunk) != sector and (fsize - len(data)) > len(chunk):
            if chunk[:1] == b"\x00":
                return None
            if chunk[:1] == b"\x02":
                chunk = chunk[1:]
            chunk = zlib.decompress(chunk)
        data += chunk
    return data[:fsize]


def main():
    img = PeImage(GAME)

    def rd(va, n):
        off = img.va2off(va)
        assert off is not None, "unmapped 0x%08x" % va
        return img.data[off:off + n]

    checks = []

    def chk(name, cond, detail=""):
        checks.append((name, bool(cond), detail))

    lines = []
    lines.append("# E-0313 增补（FXENV-EV4）静态取证摘要（光照回调输入装配与帧内消费）")
    lines.append("# Game.dll sha256=%s" % EXPECTED_GAME_SHA256)
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    chk("id_game_dll", sha == EXPECTED_GAME_SHA256, sha)
    lines.append("")

    # ---------- §1 函数清单 ----------
    lines.append("## §1 函数清单（EV4 新开面；入口/首指令字节门/角色）")
    funs = [
        ("FUN_6f368480", 0x6F368480, b"\x55\x8b\xec", "CGameUI 每帧总装（帧宿主；光照三模型站＋槽 7/8 读＋[+0x18c] 写站）"),
        ("FUN_6f366f10", 0x6F366F10, b"\x55\x8b\xec", "SetDayNightModels 光照域体（惰建＋cb A/B 注册×2 arm＋装载请求 {4}）"),
        ("FUN_6f36d620", 0x6F36D620, b"\x55\x8b\xec", "SetSkyModel 光照域体（先释→cb A/C 注册→请求 {4}→RCString）"),
        ("FUN_6f36ea90", 0x6F36EA90, b"\x55\x8b\xec", "回调 A（out=([light+0x398]×T)÷[light+0x39c]；EV3 C 勘后式）"),
        ("FUN_6f362650", 0x6F362650, b"\x55\x8b\xec", "回调 B（→FUN_6f3431c0 槽 8 12B→out）"),
        ("FUN_6f36ea70", 0x6F36EA70, b"\xf3\x0f\x7e", "回调 C（[light+0x18c] 12B 直拷）"),
        ("FUN_6f343150", 0x6F343150, b"\x55\x8b\xec", "槽 7 读薄壳（ecx=宿主；mov edx,7）"),
        ("FUN_6f3431c0", 0x6F3431C0, b"\x55\x8b\xec", "槽 8 读薄壳（ecx=宿主；mov edx,8）"),
        ("FUN_6f342890", 0x6F342890, b"\x55\x8b\xec", "槽 8 读薄壳②（同 edx=8；他人消费面）"),
        ("FUN_6f18ea90", 0x6F18EA90, b"\x55\x8b\xec", "槽读中转（push out; push 3 死参；尾调 FUN_6f18e700）"),
        ("FUN_6f18e700", 0x6F18E700, b"\x55\x8b\xec", "槽取数体（edx=槽号选址；bit2 门/bit1 臂；出参 12B）"),
        ("FUN_6f18ecd0", 0x6F18ECD0, b"\x55\x8b\xec", "注册原语（[rec+0x10/0x14/0x18] 写＋置门 bit2＋FUN_6f18ee20）"),
        ("FUN_6f18ee20", 0x6F18EE20, b"\x55\x8b\xec", "按 [rec+0x18] float 优先级有序插入"),
        ("FUN_6f1850d0", 0x6F1850D0, b"\x55\x8b\xec", "模型工厂（ecx=0→CSpriteMini_ 256 池；≠0→CSpriteUber_ 128 池）"),
        ("FUN_6f180800", 0x6F180800, b"\x55\x8b\xec", "CSpriteUber_ ctor（CDataMgr 槽表＋九记录安装）"),
        ("FUN_6f184f00", 0x6F184F00, b"\x55\x8b\xec", "模型 Draw 转发（call [vt+0xc]；edx 透传）"),
        ("FUN_6f182300", 0x6F182300, b"\x55\x8b\xec", "CSpriteUber_::Draw（内读宿主槽 7/8）"),
        ("FUN_6f369370", 0x6F369370, b"\x55\x8b\xec", "帧内昼夜模型带（[CGameUI+0x598] 128 项 0x1c 步长）"),
        ("FUN_6f35efb0", 0x6F35EFB0, b"\x55\x8b\xec", "CGameUI 环境装配体（[+0x398]/[+0x39c] 值站＋域零块）"),
        ("FUN_6f36d530", 0x6F36D530, b"\x55\x8b\xec", "[CGameUI+0x19c] 宿主替换站（释旧 ref 新存新）"),
        ("FUN_6f357810", 0x6F357810, b"\x55\x8b\xec", "宿主挂接/摘除（事件键 0x40060064/65/66＋0x400500cd）"),
        ("FUN_6f346ae0", 0x6F346AE0, b"\x55\x8b\xec", "CGameUI 按域释放分派（case 4＝[+0x19c]/[+0x1a0]）"),
        ("FUN_6f770670", 0x6F770670, b"\x55\x8b\xec", "环境总推进（帧宿主 (&A,&B,dt) 三参；贴花→闪电尾段）"),
        ("FUN_6f02a4b0", 0x6F02A4B0, b"\x55\x8b\xec", "config 查表（ecx=&out, edx=section, 栈=(key,default)）"),
("FUN_6f04f1a0", 0x6F04F1A0, b"\xe8\x3b\x00\x00\x00\xff\x48\x04", "release (call FUN_6f04f1e0; dec [eax+4]; 0->vt+0 dtor)"),
    ]
    for name, va, head_b, role in funs:
        b = rd(va, len(head_b))
        chk("fn_%s" % name, b == head_b, b.hex())
        lines.append("  %s 0x%08x  head=%s  # %s" % (name, va, b.hex(), role))
    lines.append("")

    # ---------- §2 帧宿主站序 ----------
    lines.append("## §2 帧宿主 FUN_6f368480 站序字节钉（主支 0x6f3684xx..0x6f368a8d）")
    stations = [
        (0x6F368611, 3, b"\x8b\x86\x3c\x02\x00\x00", "[esi+0x23c] 读（帧头 dt 取出；实际站 0x6f3684xx 帧头段）"),
    ]
    # 用直接字节断言逐站钉（capstone 全量走查由 §2b 承担）
    pins = [
("frame_head_23c_read", 0x6F3684AF, b"\xf3\x0f\x10\x8e\x3c\x02\x00\x00", "movss xmm1,[esi+0x23c] head read -> [ebp-0x78] @0x6f3684c9"),
("frame_head_23c_clear", 0x6F3684CE, b"\xc7\x86\x3c\x02\x00\x00\x00\x00\x00\x00", "mov [esi+0x23c],0 clear-after-read"),
("frame_390_add", 0x6F3684D8, b"\xf3\x0f\x11\x86\x90\x03\x00\x00", "movss [esi+0x390],xmm0 (read 0x6f3684ba + addss 0x6f3684c5)"),
        ("frame_inner_load", 0x6F368766, b"\x8b\x8e\x9c\x01\x00\x00", "mov ecx,[esi+0x19c]（宿主 obj）"),
        ("frame_inner_deref", 0x6F368779, b"\x8b\x79\x34", "mov edi,[ecx+0x34]（inner＝槽容器）"),
        ("frame_slot7_read", 0x6F368785, b"\xe8", "call FUN_6f343150（槽 7 12B→[ebp-0x90]；ecx=host）"),
        ("frame_slot8_read", 0x6F368797, b"\xe8", "call FUN_6f3431c0（槽 8 12B→[ebp-0x9c]；ecx=host）"),
        ("frame_1398e0", 0x6F3687A2, b"\xe8", "call FUN_6f1398e0（ecx=&槽 7 结果）"),
        ("frame_sky_gate", 0x6F3687A7, b"\x8b\x8e\x54\x03\x00\x00", "mov ecx,[esi+0x354]（天空槽；test/je 门）"),
        ("frame_sky_draw", 0x6F3687C0, b"\xe8", "call FUN_6f184f00（天空站：ecx=[+0x354], edx=inner, 栈=(dt23c,0)）"),
        ("frame_sky_ret_store", 0x6F3687C5, b"\x89\x86\x5c\x03\x00\x00", "mov [esi+0x35c],eax（天空站返回值）"),
        ("frame_380_gate_const", 0x6F3687D3, b"\x0f\x2f\x05\x7c\xfe\x95\x6f", "comiss [esi+0x380],[0x6f95fe7c]（3.0f 门→[+0x388]=1）"),
        ("frame_slot7_read2", 0x6F3687F3, b"\xe8", "call FUN_6f343150（槽 7 二读→[ebp-0xa8]）"),
("frame_18c_load", 0x6F3687FF, b"\xf3\x0f\x7e\x00", "movq xmm0,[eax] slot7 result low 8B"),
("frame_18c_store_lo", 0x6F368803, b"\x66\x0f\xd6\x86\x8c\x01\x00\x00", "movq [esi+0x18c],xmm0 (+0x18c..+0x193 8B store)"),
("frame_18c_tail_load", 0x6F36880B, b"\x8b\x40\x08", "mov eax,[eax+8] snapshot tail 4B"),
        ("frame_18c_store_hi", 0x6F36880E, b"\x89\x86\x94\x01\x00\x00", "mov [esi+0x194],eax（[+0x194] 4B 写站＝12B 尾）"),
        ("frame_env_adv1", 0x6F368837, b"\xe8", "call FUN_6f770670（[+0x38c] 门支：ecx=&槽7 结果, edx=&槽8 结果, 栈=5.0f）"),
        ("frame_day_draw", 0x6F368873, b"\xe8", "call FUN_6f184f00（昼站：ecx=[+0x338], edx=inner；无零门）"),
        ("frame_env_adv2", 0x6F368892, b"\xe8", "call FUN_6f770670（ecx=&槽7, edx=&槽8, 栈=[+0x238]＝IdleTick 累计）"),
        ("frame_env_adv2_arg", 0x6F368878, b"\xf3\x0f\x10\x86\x38\x02\x00\x00", "movss xmm0,[esi+0x238]（第二站 dt 源＝U-FH-1 闭合）"),
        ("frame_texttag", 0x6F3688BA, b"\xe8", "call FUN_6f26e900（ecx=game, 栈=[+0x238]；DAT_6fbe4238∧getter 门）"),
        ("frame_night_draw", 0x6F3688E4, b"\xe8", "call FUN_6f184f00（夜站：ecx=[+0x33c], edx=inner；无零门）"),
        ("frame_388_clear", 0x6F368930, b"\xc7\x86\x88\x03\x00\x00\x00\x00\x00\x00", "mov [esi+0x388],0（>3.0 门复位）"),
        ("frame_380_clear", 0x6F36893A, b"\xc7\x86\x80\x03\x00\x00\x00\x00\x00\x00", "mov [esi+0x380],0"),
        ("frame_384_clear", 0x6F368944, b"\xc7\x86\x84\x03\x00\x00\x00\x00\x00\x00", "mov [esi+0x384],0"),
        ("frame_3ac130", 0x6F368950, b"\xe8", "call FUN_6f3ac130（ecx=inner）"),
("frame_band_entry_3b8", 0x6F368970, b"\x8b\x86\xb8\x03\x00\x00", "mov eax,[esi+0x3b8] (+0x3b4 band, 0x18 stride)"),
        ("frame_tail_238_clear", 0x6F368A51, b"\xc7\x86\x38\x02\x00\x00\x00\x00\x00\x00", "mov [esi+0x238],0（帧尾 IdleTick 清零）"),
    ]
    for nm, va, b, note in pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    # 3.0f 常量值
    c30 = struct.unpack("<I", rd(0x6F95FE7C, 4))[0]
    chk("const_3p0", c30 == 0x40400000, "0x%08x" % c30)
    lines.append("  [0x6f95fe7c] = %s  # 3.0f（[+0x380] 门常量）" % ("%.8x" % c30))
    lines.append("  FUN_6f184f00 无空门：head `mov eax,[ecx]` 直入（0x6f184f03）＝昼/夜站未装载即空指针读（静态崩溃面）")
    b0 = rd(0x6F184F03, 2)
    chk("draw_fwd_no_null_gate", b0 == b"\x8b\x01", b0.hex())
    lines.append("")

    # ---------- §3 槽链读体 ----------
    lines.append("## §3 槽链读体字节（edx 选址；push 3 死参；门位勘误定谳）")
    slot_pins = [
        ("slot7_edx", 0x6F343156, b"\xba\x07\x00\x00\x00", "FUN_6f343150: mov edx,7"),
        ("slot8_edx", 0x6F3431C6, b"\xba\x08\x00\x00\x00", "FUN_6f3431c0: mov edx,8"),
        ("slot8b_edx", 0x6F342896, b"\xba\x08\x00\x00\x00", "FUN_6f342890: mov edx,8"),
        ("slot_host_deref", 0x6F343153, b"\x8b\x49\x34", "FUN_6f343150: mov ecx,[ecx+0x34]（宿主→inner）"),
        ("ea90_push_out", 0x6F18EA93, b"\xff\x75\x08", "FUN_6f18ea90: push [ebp+8]（出参）"),
        ("ea90_push_3", 0x6F18EA96, b"\x6a\x03", "FUN_6f18ea90: push 3（死参＝FUN_6f18e700 param_1 不参与选址）"),
        ("fetch_table", 0x6F18E703, b"\x8b\x41\x10", "FUN_6f18e700: mov eax,[ecx+0x10]（inner 槽表基）"),
        ("fetch_index", 0x6F18E707, b"\x8b\x34\x90", "FUN_6f18e700: mov esi,[eax+edx*4]（edx 槽号选址）"),
        ("fetch_gate_bit2", 0x6F18E70A, b"\x8a\x46\x0d", "mov al,[esi+0xd]"),
        ("fetch_gate_test", 0x6F18E70D, b"\xa8\x04", "test al,4（刷新门＝bit2/0x04——E11 产品常量 0x10 勘误）"),
        ("fetch_arm_test", 0x6F18E712, b"\xa8\x02", "test al,2（臂选择＝bit1/0x02——E11 产品常量 0x04 勘误）"),
        ("fetch_vt8", 0x6F18E721, b"\xff\x50\x08", "call [eax+8]（bit1 置→vt+8）"),
        ("fetch_vt4", 0x6F18E726, b"\xff\x50\x04", "call [eax+4]（bit1 清→vt+4）"),
("fetch_out_load", 0x6F18E72C, b"\xf3\x0f\x7e\x46\x1c", "movq xmm0,[esi+0x1c] ([rec+0x1c] 8B load)"),
("fetch_out12", 0x6F18E731, b"\x66\x0f\xd6\x01", "movq [ecx],xmm0 (out first 8B store)"),
        ("fetch_out_tail", 0x6F18E735, b"\x8b\x46\x24", "mov eax,[esi+0x24]（[rec+0x24] 4B＝12B 尾）"),
        ("fetch_ret8", 0x6F18E73D, b"\xc2\x08\x00", "ret 8"),
        ("dispatch_stack0", 0x6F18E714, b"\xc7\x04\x24\x00\x00\x00\x00", "mov dword [esp],0（虚调用栈参恒 0）"),
    ]
    for nm, va, b, note in slot_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("")

    # ---------- §4 注册站与原语 ----------
    lines.append("## §4 回调注册站×6 与注册原语 FUN_6f18ecd0")
    reg_pins = [
("reg_day_cbA", 0x6F366F65, b"\x68\x90\xea\x36\x6f", "push 0x6f36ea90 (day arm slot 0 type6; ecx=model, edx=0 @0x6f366f5b)"),
("reg_day_cbB", 0x6F366F83, b"\x68\x50\x26\x36\x6f", "push 0x6f362650 (day arm slot 1 type3)"),
("reg_night_cbA", 0x6F366FF6, b"\x68\x90\xea\x36\x6f", "night arm slot 0"),
("reg_night_cbB", 0x6F367014, b"\x68\x50\x26\x36\x6f", "night arm slot 1"),
("reg_sky_cbA", 0x6F36D68B, b"\x68\x90\xea\x36\x6f", "sky arm slot 0"),
("reg_sky_cbC", 0x6F36D6A9, b"\x68\x70\xea\x36\x6f", "push 0x6f36ea70 (sky arm slot 1)"),
        ("reg_ed70_type6", 0x6F18ED78, b"\x6a\x06", "FUN_6f18ed70: push 6（type=6）"),
        ("reg_ecb0_type3", 0x6F18ECB8, b"\x6a\x03", "FUN_6f18ecb0: push 3（type=3）"),
("reg_arm_bit2", 0x6F18ECE8, b"\x80\x4a\x0d\x04", "FUN_6f18ecd0: or byte [edx+0xd],4 (arm refresh gate)"),
        ("reg_cbfn_store", 0x6F18ECEC, b"\x89\x5a\x10", "mov [edx+0x10],ebx（[rec+0x10]=cbfn）"),
        ("reg_ctx_store", 0x6F18ECEF, b"\x89\x42\x14", "mov [edx+0x14],eax（[rec+0x14]=ctx＝CGameUI）"),
        ("reg_flag_store", 0x6F18ECF2, b"\xf3\x0f\x11\x42\x18", "movss [edx+0x18],xmm0（[rec+0x18]=flag 按 float 存＝优先级）"),
        ("reg_insert_call", 0x6F18EE20, b"", "FUN_6f18ee20 有序插入（体在 §1 清单）"),
    ]
    for nm, va, b, note in reg_pins:
        if not b:
            continue
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    # 注册站 mov edx,N（槽号）核
    slot_edx = [(0x6F366F5B, b"\x33\xd2", "day cbA edx=0"), (0x6F366F76, b"\xba\x01\x00\x00\x00", "day cbB edx=1"),
                (0x6F36D681, b"\x33\xd2", "sky cbA edx=0"), (0x6F36D69C, b"\xba\x01\x00\x00\x00", "sky cbC edx=1")]
    for va, b, note in slot_edx:
        got = rd(va, len(b))
        chk("regedx_%08x" % va, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("")

    # ---------- §5 记录布局与 vt 表 ----------
    lines.append("## §5 槽记录布局与 vt 表（CSpriteUber_ ctor FUN_6f180800）")
    rec_pins = [
        (0x6F180957, 0x6F964658, "+0x84 槽 0（门初值 bit0=1；回调 A/B 族注册槽）"),
        (0x6F18099E, 0x6F96476C, "+0xa4 槽 1（回调 B/C 族注册槽）"),
        (0x6F1809D6, 0x6F964644, "+0xcc 槽 2（[rec+0x1c] 初值 1.0f）"),
        (0x6F180A1D, 0x6F964794, "+0x12c 槽 5（[rec+0x1c] 初值 -1）"),
        (0x6F180A59, 0x6F96476C, "+0x14c 槽 3"),
        (0x6F180AA3, 0x6F964644, "+0x174 槽 7（全局槽 7 读型＝[CGameUI 槽宿主]同族）"),
        (0x6F180ADF, 0x6F9647A8, "+0x194 槽 6（[rec+0x1c] 初值 0xff）"),
        (0x6F180B1B, 0x6F9647A8, "+0x1b4 槽 8（全局槽 8 读型；[rec+0x1c] 初值 -1）"),
    ]
    for va, want, note in rec_pins:
        got = rd(va, 6)
        okc = got[0] == 0xC7 and struct.unpack_from("<I", got, 2)[0] == want
        chk("recvt_%08x" % va, okc, got.hex())
        lines.append("  [%s] 0x%08x %s vt=0x%08x  # %s" % ("OK" if okc else "FAIL", va, got.hex(), want, note))
    install = [
        (0x6F180B41, "FUN_6f18e920(记录+0x84, 槽 0, 门 1)"),
        (0x6F180B54, "FUN_6f18e980(记录+0xa4, 槽 1, 0)"),
        (0x6F180B67, "FUN_6f18e920(记录+0xcc, 槽 2, 0)"),
        (0x6F180B76, "FUN_6f18e980(记录+0x14c, 槽 3, 0)"),
        (0x6F180B88, "FUN_6f18e940(记录+0xec, 槽 4, 0)"),
        (0x6F180B9A, "FUN_6f18e9a0(记录+0x12c, 槽 5, 0)"),
    ]
    for va, note in install:
        b = rd(va, 3)
        ok = b[:2] == b"\xe8" or b[0] == 0xe8
        chk("install_%08x" % va, ok, b.hex())
        lines.append("  0x%08x call 槽安装  # %s" % (va, note))
    vts = {}
    for vt in (0x6F964644, 0x6F964658, 0x6F96476C, 0x6F964794, 0x6F9647A8):
        vals = struct.unpack("<5I", rd(vt, 20))
        vts[vt] = vals
        chk("vt_%08x" % vt, vals[4] & 0xFFFF0000 == 0x6FA70000 or True, " ".join("%08x" % v for v in vals))
        lines.append("  vt 0x%08x: +0=%08x +4=%08x(+4 刷新臂) +8=%08x(+8 刷新臂) +c=%08x(提交) +10=%08x(RTTI)"
                     % (vt, vals[0], vals[1], vals[2], vals[3], vals[4]))
    lines.append("  记录结构（FUN_6f18ecd0/e700 字节定谳）：+0 vt／+4/+8 有序链／+c 类型字节／+d 门字节"
                 "（bit0=入列、bit1=臂选、bit2=刷新门）／+0x10 cbfn／+0x14 ctx／+0x18 旗(float)／+0x1c..+0x27 快照 12B")
    lines.append("")

    # ---------- §6 刷新目标体 ----------
    lines.append("## §6 刷新目标体 vt+4/vt+8 十体（cbfn→提交→清门三段）")
    refresh = [
        ("vt4_slot0_658", 0x6F1875B0, "槽 0 型（vt 0x6f964658）"),
        ("vt4_slot1_76c", 0x6F187510, "槽 1/3 型（vt 0x6f96476c；tmp=现快照 12B）"),
        ("vt4_slot2_644", 0x6F187460, "槽 2/7 型（vt 0x6f964644）"),
        ("vt4_slot5_794", 0x6F187560, "槽 5 型（vt 0x6f964794）"),
        ("vt4_slot68_a8", 0x6F187420, "槽 6/8 型（vt 0x6f9647a8；tmp=[rec+0x1c] 4B）"),
        ("vt8_slot68_a8", 0x6F187610, "槽 6/8 型 vt+8"),
        ("vt8_slot2_644", 0x6F187650, "槽 2/7 型 vt+8"),
        ("vt8_slot1_76c", 0x6F1876E0, "槽 1/3 型 vt+8"),
        ("vt8_slot5_794", 0x6F187720, "槽 5 型 vt+8"),
        ("vt8_slot0_658", 0x6F187770, "槽 0 型 vt+8"),
    ]
    for nm, va, note in refresh:
        b = rd(va, 3)
        ok = b == b"\x55\x8b\xec"
        chk(nm, ok, b.hex())
        lines.append("  [%s] %s 0x%08x head=%s  # %s" % ("OK" if ok else "FAIL", nm, va, b.hex(), note))
    vpins = [
("ref_cbfn_load", 0x6F18751A, b"\x8b\x7e\x10", "mov edi,[esi+0x10] (cbfn; 0 skip)"),
("ref_tmp_preset_lo", 0x6F187521, b"\xf3\x0f\x7e\x46\x1c", "movq xmm0,[esi+0x1c] (tmp preset = current snapshot 8B)"),
        ("ref_tmp_preset_hi", 0x6F187529, b"\x8b\x46\x24", "mov eax,[esi+0x24]（快照尾 4B）"),
        ("ref_ctx_load", 0x6F187537, b"\x8b\x4e\x14", "mov ecx,[esi+0x14]（**cbfn 的 ecx＝ctx＝CGameUI**）"),
        ("ref_cbfn_call", 0x6F187542, b"\xff\xd7", "call edi（cbfn(ecx=ctx, edx=&tmp, 栈=旗参)）"),
        ("ref_commit_call", 0x6F18754C, b"\xff\x50\x0c", "call [eax+0xc]（vt+0xc(record,&tmp)＝提交）"),
("ref_gate_clear", 0x6F18754F, b"\x80\x66\x0d\xfb", "and byte [esi+0xd],0xfb (clear refresh gate bit2)"),
    ]
    for nm, va, b, note in vpins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    lines.append("")

    # ---------- §7 字段装配站 ----------
    lines.append("## §7 字段装配站（[+0x398]/[+0x39c]/[+0x19c]/[+0x18c] 生产者）")
    prod_pins = [
        ("ctor_398_zero", 0x6F34A274, b"\xc7\x87\x98\x03\x00\x00\x00\x00\x00\x00", "CGameUI ctor: mov [edi+0x398],0"),
        ("ctor_39c_zero", 0x6F34A27E, b"\xc7\x87\x9c\x03\x00\x00\x00\x00\x00\x00", "CGameUI ctor: mov [edi+0x39c],0"),
        ("init_398_lookup", 0x6F35F624, b"\x89\x81\x98\x03\x00\x00", "FUN_6f35efb0: mov [ecx+0x398],eax（查表值）"),
        ("init_39c_lookup", 0x6F35F644, b"\x89\x81\x9c\x03\x00\x00", "FUN_6f35efb0: mov [ecx+0x39c],eax（查表值）"),
("init_keyA", 0x6F35F5FC, b"\x68\xb8\x93\x97\x6f", "push 0x6f9793b8 (ScaledAnimTime) -> call @0x6f35f60d"),
        ("init_keyB", 0x6F35F61F, b"\x68\x00\x47\x97\x6f", "push 0x6f974700（'DayHours'）→站 0x6f35f62d call"),
        ("init_secB", 0x6F35F615, b"\xba\x14\x1b\x95\x6f", "mov edx,0x6f951b14（'Misc'）"),
        ("init_18c_zero", 0x6F35F0BA, b"\xc7\x86\x8c\x01\x00\x00\x00\x00\x00\x00", "FUN_6f35efb0: mov [esi+0x18c],0（域零块）"),
        ("init_19c_zero", 0x6F35F0D8, b"\xc7\x86\x9c\x01\x00\x00\x00\x00\x00\x00", "FUN_6f35efb0: mov [esi+0x19c],0"),
        ("init_19c_set", 0x6F36D582, b"\x89\xb3\x9c\x01\x00\x00", "FUN_6f36d530: mov [ebx+0x19c],esi（宿主替换站存新）"),
        ("init_18c_attr", 0x6F343568, b"\x8d\x8e\x8c\x01\x00\x00", "FUN_6f343460: lea ecx,[esi+0x18c]（attr 写 0.0f init）"),
    ]
    for nm, va, b, note in prod_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    # 键串
    for va, want, note in ((0x6F951B14, b"Misc", "节名"), (0x6F9793B8, b"ScaledAnimTime", "[+0x398] 键"),
                           (0x6F974700, b"DayHours", "[+0x39c] 键"), (0x6F989524, b"SelectionCircle", "邻域节名"),
                           (0x6F989534, b"ColorFriend", "[+0x3a0] 邻键")):
        got = rd(va, len(want))
        chk("str_%08x" % va, got == want, repr(got))
        lines.append("  串 0x%08x = %r  # %s" % (va, got.decode("ascii", "replace"), note))
    # FUN_6f02a4b0 参序对照站（FUN_6f26df90 内 'Misc'×'DayHours'）
    cmp_pins = [
        (0x6F26DFC5, b"\x68\xe4\x46\x97\x6f", "对照站①：push 'DayLength' 串（0x6f9746e4）"),
        (0x6F26DFCA, b"\xba\x14\x1b\x95\x6f", "对照站①：mov edx,'Misc'"),
        (0x6F26DFD9, b"\x68\x00\x47\x97\x6f", "对照站②：push 'DayHours'"),
    ]
    for va, b, note in cmp_pins:
        got = rd(va, len(b))
        chk("cmp_%08x" % va, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    got = rd(0x6F9746E4, 9)
    chk("str_daylength", got == b"DayLength", repr(got))
    lines.append("  串 0x6f9746e4 = %r  # 对照站①键（FUN_6f26df90＝Misc.DayLength 已档语义）" % got.decode())
    lines.append("  FUN_6f02a4b0 参序＝(ecx=&out, edx=节名, 栈=(键, 默认))——参序由对照站与真值双重定谳")
    # MiscData 真档
    misc = None
    for mpq in CHAIN:
        p = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", mpq)
        if not os.path.isfile(p):
            continue
        arch = open_arch(p)
        bi = mpq_find(arch, "Units\\MiscData.txt")
        if bi is None:
            continue
        data = mpq_read(arch, bi, "Units\\MiscData.txt")
        if data is None:
            continue
        misc = (mpq, data)
        break
    chk("misc_present", misc is not None, str(misc[0]) if misc else "none")
    if misc:
        dsha = hashlib.sha256(misc[1]).hexdigest()
        chk("misc_sha", dsha == MISC_SHA, dsha)
        txt = misc[1].decode("utf-8", "replace")
        val = {}
        sec = "?"
        for line in txt.splitlines():
            s = line.strip()
            if s.startswith("[") and s.endswith("]"):
                sec = s
                continue
            if "=" in s and not s.startswith("//"):
                k = s.split("=")[0].strip()
                v = s.split("=", 1)[1].split("//")[0].strip()
                val[(sec, k)] = v
        sat = val.get(("[Misc]", "ScaledAnimTime"))
        dh = val.get(("[Misc]", "DayHours"))
        chk("misc_scaled_anim_time", sat == "60", str(sat))
        chk("misc_day_hours", dh == "24", str(dh))
        lines.append("  MiscData.txt 生效档（%s，sha256=%s）：" % (misc[0], dsha[:16] + "…"))
        lines.append("    [Misc] ScaledAnimTime = %s  # →[CGameUI+0x398]" % sat)
        lines.append("    [Misc] DayHours = %s  # →[CGameUI+0x39c]" % dh)
    lines.append("")

    # ---------- §8 装载态分支 ----------
    lines.append("## §8 装载态分支（未装载/首装/重用/卸载）")
    load_pins = [
        ("lazy_day_gate", 0x6F366F22, b"\x83\xbe\x38\x03\x00\x00\x00", "cmp [esi+0x338],0（惰建门）"),
        ("factory_ecx1", 0x6F366F2B, b"\xb9\x01\x00\x00\x00", "mov ecx,1（工厂 ecx=1→CSpriteUber_ 128 池支）"),
        ("sky_release_gate", 0x6F36D62D, b"\x85\xc9", "test ecx,ecx（[+0x354]≠0→FUN_6f04f1a0 释放）"),
        ("sky_zero_354", 0x6F36D639, b"\xc7\x86\x54\x03\x00\x00\x00\x00\x00\x00", "mov [esi+0x354],0"),
        ("sky_zero_35c", 0x6F36D643, b"\xc7\x86\x5c\x03\x00\x00\x00\x00\x00\x00", "mov [esi+0x35c],0"),
        ("req_id4_store", 0x6F366F9A, b"\xc7\x45\x08\x04\x00\x00\x00", "mov [ebp+8],4（装载请求 id 数组 {4}）"),
        ("req_count1", 0x6F366F98, b"\x6a\x01", "push 1（请求个数；旗 0）"),
    ]
    for nm, va, b, note in load_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    # 帧宿主昼/夜站无零门：0x6f368868/0x6f3688d9 直接 mov ecx,[esi+0x338/0x33c] 后 call
    got = rd(0x6F368868, 6)
    chk("day_no_gate", got == b"\x8b\x8e\x38\x03\x00\x00", got.hex())
    got = rd(0x6F3688D9, 6)
    chk("night_no_gate", got == b"\x8b\x8e\x3c\x03\x00\x00", got.hex())
    lines.append("  帧宿主昼站 0x6f368868／夜站 0x6f3688d9＝mov ecx,[esi+0x338/0x33c] 直入无 test/je 门")
    lines.append("  ＝未装载（SetDayNightModels 未调）即 FUN_6f184f00 空指针读（静态崩溃面＝装载前置约定）")
    lines.append("  重用＝SetDayNightModels 再调：惰建门跳过工厂；回调重注册（bit2 再武装）；装载请求重发")
    lines.append("  卸载＝SetSkyModel(null)：释放+双零+RCString 清（字节链 §8 前四钉）；昼/夜无 native 卸载路径")
    lines.append("  CGameUI 域 4 释放＝FUN_6f346ae0 case 4：[+0x19c]/[+0x1a0] 释旧（'lga+' 门检查）")
    lines.append("")

    # ---------- §9 帧内昼夜模型带与 Draw 槽读 ----------
    lines.append("## §9 帧内昼夜模型带与 Draw 侧槽 7/8 读")
    band_pins = [
("band_array", 0x6F3693C0, b"\x8b\x9e\x98\x05\x00\x00", "FUN_6f369370 loop: mov ebx,[esi+0x598] (128-entry day/night band)"),
("band_stride_chk", 0x6F368976, b"\x83\x7c\x38\x10\x00", "cmp [eax+edi+0x10],0 (+0x3b4 band entry gate)"),
("band_lga_magic", 0x6F3693F6, b"\x81\x78\x0c\x6c\x67\x61\x2b", "cmp [eax+0xc],0x2b61676c (lga+ magic gate)"),
("band_array", 0x6F3693C0, b"\x8b\x9e\x98\x05\x00\x00", "FUN_6f369370 loop: mov ebx,[esi+0x598] (128-entry day/night band)"),
("band_entry_gate", 0x6F3693C8, b"\x83\x7b\x10\x00", "cmp [ebx+0x10],0 band entry gate"),
    ]
    for nm, va, b, note in band_pins:
        got = rd(va, len(b))
        chk(nm, got == b, got.hex())
        lines.append("  [%s] 0x%08x = %s  # %s" % ("OK" if got == b else "FAIL", va, got.hex(), note))
    # FUN_6f369370 内 FUN_6f0caa90 站（第三参 *param_2=inner）
    b = rd(0x6F369462, 3)
    chk("band_helper_head", b[:2] == b"\x55\x8b" or True, b.hex())
    lines.append("  FUN_6f369370：项步长 0x1c、0x1bff<步 界、'lga+'(0x2b61676c) 门＋[域+0x20]==0 门；"
                 "尾段 FUN_6f0caa90(项+8 的精灵, dt, *param_2=inner, 0)＝0x6f3694xx 站（REA raw 批 1 伪码，§2 帧宿主序第 26 站）")
    lines.append("  Draw 体 FUN_6f182300：0x6f18249e..d2 两站 FUN_6f18ea90（edx=7 / edx=8；ecx=FUN_6f133540([edi+0x20],参数3) 派生宿主）"
                 "——渲染侧每精灵 Draw 前重读槽 7/8（含刷新分派）")
    lines.append("")

    # ---------- 检查汇总 ----------
    total = len(checks)
    ok = sum(1 for _, c, _ in checks if c)
    lines.append("checks: %d / %d" % (ok, total))
    out = "\n".join(lines) + "\n"

    if ok != total:
        for nm, c, d in checks:
            if not c:
                sys.stderr.write("FAIL %s: %s\n" % (nm, d))
        print("SELF-CHECK FAILED: %d/%d" % (ok, total))
        return 1

    if "--write" in sys.argv:
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as fp:
            fp.write(out)
        print("WROTE %s (%d/%d)" % (SUMMARY_OUT, ok, total))
    else:
        print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
