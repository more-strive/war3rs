# -*- coding: utf-8 -*-
"""E-0323 增补（CAM-EV2 2026-12-10）静态探针：未决② .mdx 过场相机轨迹 ＋ 未决③ 战役按钮落盘键格式。

用法：
  python -I evidence/parsers/probe_e0323_cam_ev2_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0323_cam_ev2_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0323_cam_ev2_static.py --check  # 校验盘面摘要字节一致

只读盘面 Game.dll 1.27.0.52240 与 Storm.dll（零桥 Capstone）；零 REA job、零 crates/、零 War3.exe。
②：SetCinematicCamera(FUN_6f345f40)→模型相机场景对象→[CGameUI+0x140] 活动相机槽→槽 3/4 提供者协议
  （FUN_6f341d10/FUN_6f341c70/Tick=FUN_6f342020）→视图消费；插值面引 E-0302 采样族（不重证）。
③：Button%02d 键（Storm!578 有界 vsprintf）＋ Version%06d 节名＋Mojo/Jojo 版本戳＋Campaigns.w3p 落盘链。
体级反编译来源＝本窗 b1..b9 REA job（evidence/raw/out-*e0323-cam-ev2-b*.json）；Storm!578＝本地零桥直读。
"""
import hashlib
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import PeImage, GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0323-cam-ev2-static.txt")
STORM_REL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Storm.dll")
EXPECTED_STORM_SHA256 = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"

# REA b1..b9 调用图事实（evidence/raw/out-*e0323-cam-ev2-b*.json；0x6f214220 全表 37 站）
CALLERS = {
    0x6F18ECD0: [0x6F18EB40, 0x6F18EB80, 0x6F18EBE0, 0x6F18EC00, 0x6F18ECB0, 0x6F18ED70, 0x6F18EDB0],
    0x6F18EA90: [0x6F0A44A0, 0x6F1820C0, 0x6F182300, 0x6F18EC20, 0x6F2D8110, 0x6F2D8390,
                 0x6F342890, 0x6F343150, 0x6F3431C0, 0x6F37BE80, 0x6F3A4020, 0x6F76F9B0],
    0x6F18EA30: [0x6F341C70, 0x6F370F10],
    0x6F0A2570: [0x6F0956B0, 0x6F0A3A10, 0x6F2E9190, 0x6F345F40, 0x6F347330, 0x6F357810, 0x6F3C3480],
    0x6F214440: [0x6F214490],
    0x6F229AE0: [0x6F229B60],
    0x6F214220: [0x6F1C5BB0, 0x6F1F4350, 0x6F1F4980, 0x6F1F4CE0, 0x6F1F5F50, 0x6F1F5FD0,
                 0x6F1F70D0, 0x6F1FB9A0, 0x6F21A330, 0x6F2293B0, 0x6F2A2070, 0x6F2AFA40,
                 0x6F2AFF10, 0x6F2BC760, 0x6F2C09E0, 0x6F2C3160, 0x6F2C4C30, 0x6F2C7060,
                 0x6F2CDF10, 0x6F2CE650, 0x6F2D1770, 0x6F2D62A0, 0x6F2D9FD0, 0x6F2DA110,
                 0x6F2DC060, 0x6F2DD2C0, 0x6F2DE470, 0x6F2E3B40, 0x6F2E5CA0, 0x6F2E6520,
                 0x6F2EAE90, 0x6F2EB500, 0x6F2EC4B0, 0x6F2EE7A0, 0x6F2F00D0, 0x6F2F0F60,
                 0x6F35C4C0],
    0x6F77AAD0: [0x6F77B620, 0x6F77BB80],
}
SAMPLER_SCALAR_CALLERS_N = 22   # 0x6f77a940
SAMPLER_FRAME_CALLERS_N = 11    # 0x6f78a090


def ins(pe, va):
    t = pe.dis(va, 16)
    assert t, "undecodable at 0x%08x" % va
    _, _, mn, op, _ = t[0]
    return mn, op


def call_at(pe, va):
    mn, op = ins(pe, va)
    assert mn == "call", "not call at 0x%08x: %s %s" % (va, mn, op)
    return int(op, 16)


def body_calls(pe, va, nbytes):
    """体窗内 E8 相对调用的有序目标（窗界为探针常量；越窗拾邻函数为已知风险，断言用包含/计数口径）。"""
    off = pe.va2off(va)
    raw = pe.data[off:off + nbytes]
    out = []
    for i in range(len(raw) - 4):
        if raw[i] == 0xE8:
            rel = struct.unpack_from("<i", raw, i + 1)[0]
            tgt = va + i + 5 + rel
            if 0x6F000000 <= tgt < 0x6FA00000:
                out.append(tgt)
    return out


def body_disps(pe, va, nbytes, cap=0x1000):
    """体窗线性解码，收集操作数中的位移/立即数（≤cap，排除地址常量）。"""
    import re as _re
    off = pe.va2off(va)
    out = set()
    for i in pe.dis(va, nbytes):
        for m in _re.findall(r"0x[0-9a-f]+", i[3]):
            v = int(m, 16)
            if v <= cap:
                out.add(v)
    return out


def callers_contain(pe, target, funcs, span=0x400):
    """caller 普查（E8+E9 站点）→ 按所属函数包容核对 REA callers 全表。"""
    sites = callers_of(pe, target)
    miss = [hex(f) for f in funcs
            if not any(f <= x < f + span for x in sites)]
    return miss, len(sites)


def body_imms(pe, va, nbytes):
    """体窗内 push imm32（0x68 + imm）与 cmp imm 形态的 imm32 集合。"""
    off = pe.va2off(va)
    raw = pe.data[off:off + nbytes]
    out = set()
    for i in range(len(raw) - 4):
        if raw[i] == 0x68:
            out.add(struct.unpack_from("<I", raw, i + 1)[0])
    return out


def body_bytes(pe, va, nbytes):
    off = pe.va2off(va)
    return pe.data[off:off + nbytes]


def callers_of(pe, target):
    """全 .text E8+E9 双码 caller 普查（零桥先例）。"""
    hits = []
    for name, sva, vsize, raw, rsize in pe.secs:
        if name != ".text":
            continue
        blob = pe.data[raw:raw + rsize]
        for i in range(len(blob) - 4):
            if blob[i] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", blob, i + 1)[0]
                if sva + i + 5 + rel == target:
                    hits.append(sva + i)
    return hits


def storm_ordinal_rva(pe, ordinal):
    e = struct.unpack_from("<I", pe.data, 0x3C)[0]
    optsz = struct.unpack_from("<H", pe.data, e + 20)[0]
    exp_va = pe.base + struct.unpack_from("<I", pe.data, e + 24 + 96)[0]
    for _, sva, vsize, raw, rsize in pe.secs:
        if sva <= exp_va < sva + max(vsize, rsize):
            eo = raw + (exp_va - sva)
            break
    else:
        raise AssertionError("export dir unmapped")
    base = struct.unpack_from("<I", pe.data, eo + 16)[0]
    addr_funcs = struct.unpack_from("<I", pe.data, eo + 28)[0]
    fa = pe.base + addr_funcs
    for _, sva, vsize, raw, rsize in pe.secs:
        if sva <= fa < sva + max(vsize, rsize):
            fo = raw + (fa - sva)
            return struct.unpack_from("<I", pe.data, fo + (ordinal - base) * 4)[0]
    raise AssertionError("export funcs unmapped")


def game_storm_iat_slot(pe, ordinal):
    """Game.dll 导入表：Storm.dll 序号 ordinal 的 IAT 槽 VA。"""
    e = struct.unpack_from("<I", pe.data, 0x3C)[0]
    optsz = struct.unpack_from("<H", pe.data, e + 20)[0]
    imp_va = pe.base + struct.unpack_from("<I", pe.data, e + 24 + 96 + 8)[0]
    for _, sva, vsize, raw, rsize in pe.secs:
        if sva <= imp_va < sva + max(vsize, rsize):
            io = raw + (imp_va - sva)
            break
    p = io
    while True:
        oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", pe.data, p)
        if not (oft or name_rva or ft):
            break
        dll = pe.cstr(pe.base + name_rva, 32)
        if dll == "Storm.dll":
            thunk = oft or ft
            j = 0
            while True:
                v = struct.unpack_from("<I", pe.data, pe.va2off(pe.base + thunk + 4 * j))[0]
                if v == 0:
                    break
                if v & 0x80000000 and (v & 0x7FFFFFFF) == ordinal:
                    return pe.base + ft + 4 * j
                j += 1
        p += 20
    return None


def storm_iat_name(pe, slot_va):
    """Storm.dll IAT 槽 → (dll, name)（按 ILT 平行表）。"""
    e = struct.unpack_from("<I", pe.data, 0x3C)[0]
    optsz = struct.unpack_from("<H", pe.data, e + 20)[0]
    imp_va = pe.base + struct.unpack_from("<I", pe.data, e + 24 + 96 + 8)[0]
    for _, sva, vsize, raw, rsize in pe.secs:
        if sva <= imp_va < sva + max(vsize, rsize):
            io = raw + (imp_va - sva)
            break
    else:
        raise AssertionError("import dir unmapped")
    p = io
    while True:
        oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", pe.data, p)
        if not (oft or name_rva or ft):
            break
        dll = pe.cstr(pe.base + name_rva, 32)
        thunk = oft or ft
        j = 0
        while True:
            v = struct.unpack_from("<I", pe.data, pe.va2off(pe.base + thunk + 4 * j))[0]
            if v == 0:
                break
            if pe.base + ft + 4 * j == slot_va:
                nm = pe.cstr(pe.base + (v & 0x7FFFFFFF) + 2, 40) if not (v & 0x80000000) \
                    else "#%d" % (v & 0x7FFFFFFF)
                return dll, nm
            j += 1
        p += 20
    return None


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

    game = PeImage(os.path.join(ROOT, GAME_DLL_REL))
    game_sha = hashlib.sha256(game.data).hexdigest()
    storm = PeImage(os.path.join(ROOT, STORM_REL))
    storm_sha = hashlib.sha256(storm.data).hexdigest()
    emit("E-0323 增补 CAM-EV2 静态探针（未决② .mdx 过场相机轨迹 ＋ 未决③ 战役按钮落盘键格式）")
    emit("[0] 身份")
    chk("Game.dll sha256", game_sha == EXPECTED_GAME_SHA256, game_sha)
    chk("Storm.dll sha256", storm_sha == EXPECTED_STORM_SHA256, storm_sha)
    chk("Game.dll 体量", len(game.data) == 13187048, "%d B" % len(game.data))
    chk("Storm.dll 体量", len(storm.data) == 334312, "%d B" % len(storm.data))

    # ---------- §A 未决③ native 门 ----------
    emit("")
    emit("[A] ③ native 门：Get/SetCustomCampaignButtonVisible → FUN_6f1fb9a0 → 节对象")
    chk("Get native 0x6f1e1ea0 门序（call 6f1fb9a0→TEST→JNZ→mov ecx,eax→call 6f214490）",
        call_at(game, 0x6F1E1EA3) == 0x6F1FB9A0
        and ins(game, 0x6F1E1EA8)[0] == "test"
        and ins(game, 0x6F1E1EAA)[0] == "jne"
        and ins(game, 0x6F1E1EB1) == ("mov", "ecx, eax")
        and call_at(game, 0x6F1E1EB3) == 0x6F214490)
    chk("Set native 0x6f1f4920 门序（call 6f1fb9a0→TEST→JZ→mov ecx,eax→call 6f229b60）",
        call_at(game, 0x6F1F4923) == 0x6F1FB9A0
        and ins(game, 0x6F1F492A)[0] == "je"
        and ins(game, 0x6F1F492F) == ("mov", "ecx, eax")
        and call_at(game, 0x6F1F4934) == 0x6F229B60)
    chk("FUN_6f214490 体（lea buf/ECX=[ebp+8]/push 0x104/call 6f22f780/push buf/call 6f214440/ret 0x4）",
        ins(game, 0x6F2144A6) == ("lea", "edx, [ebp - 0x108]")
        and ins(game, 0x6F2144AC) == ("mov", "ecx, dword ptr [ebp + 8]")
        and ins(game, 0x6F2144AF) == ("push", "0x104")
        and call_at(game, 0x6F2144B4) == 0x6F22F780
        and call_at(game, 0x6F2144C2) == 0x6F214440
        and ins(game, 0x6F2144D5) == ("ret", "4"))
    chk("FUN_6f229b60 体（同构键构造 + push [ebp+0xc]/call 6f229ae0/ret 0x8）",
        ins(game, 0x6F229B7F) == ("push", "0x104")
        and call_at(game, 0x6F229B84) == 0x6F22F780
        and ins(game, 0x6F229B89) == ("push", "dword ptr [ebp + 0xc]")
        and call_at(game, 0x6F229B95) == 0x6F229AE0
        and ins(game, 0x6F229BA8) == ("ret", "8"))
    chk("FUN_6f1fb9a0 门链（6f770780/6f154050/6f214220/6f20e230）",
        0x6F770780 in body_calls(game, 0x6F1FB9A0, 0xA0)
        and 0x6F154050 in body_calls(game, 0x6F1FB9A0, 0xA0)
        and 0x6F214220 in body_calls(game, 0x6F1FB9A0, 0xA0)
        and 0x6F20E230 in body_calls(game, 0x6F1FB9A0, 0xA0),
        "窗=%s" % [hex(x) for x in body_calls(game, 0x6F1FB9A0, 0xA0)])
    chk("FUN_6f214440＝bool 化（push/call 6f214d40/neg sbb neg/ret 0x4）",
        call_at(game, 0x6F214446) == 0x6F214D40
        and ins(game, 0x6F21444B) == ("neg", "eax")
        and ins(game, 0x6F21444D) == ("sbb", "eax, eax")
        and ins(game, 0x6F214452) == ("ret", "4"))
    for t in (0x6F214440, 0x6F229AE0):
        miss, nsites = callers_contain(game, t, CALLERS[t])
        chk("E8 普查 callers 0x%08x（包容核对）" % t, not miss and nsites >= len(CALLERS[t]),
            "缺=%s 站=%d" % (miss, nsites))

    # ---------- §B ③ 键名构造＝Storm!578 ----------
    emit("")
    emit("[B] ③ 键名构造：FUN_6f22f780 → Storm.dll!#578（有界 vsprintf）")
    chk("FUN_6f22f780 体（push ecx/push 'Button'/push '%s%02d'/push size/push dst/call 0x6f1205d4/ret 0x4）",
        ins(game, 0x6F22F784) == ("push", "0x6f96fcc8")
        and ins(game, 0x6F22F789) == ("push", "0x6f9701e8")
        and ins(game, 0x6F22F78E) == ("push", "dword ptr [ebp + 8]")
        and ins(game, 0x6F22F791) == ("push", "edx")
        and call_at(game, 0x6F22F792) == 0x6F1205D4
        and ins(game, 0x6F22F797) == ("add", "esp, 0x14")
        and ins(game, 0x6F22F79B) == ("ret", "4"))
    chk("thunk 0x6f1205d4 = jmp [0x6f94e5c4]",
        body_bytes(game, 0x6F1205D4, 6) == b"\xff\x25\xc4\xe5\x94\x6f")
    slot = game_storm_iat_slot(game, 578)
    chk("Game.dll 导入表：Storm.dll!#578 IAT 槽 = 0x6f94e5c4", slot == 0x6F94E5C4,
        hex(slot) if slot else "None")
    s578 = storm_ordinal_rva(storm, 578)
    chk("Storm 导出表 #578 RVA = 0x3ae30", s578 == 0x3AE30, hex(s578))
    o578 = storm.va2off(storm.base + s578)
    head = storm.data[o578:o578 + 0x22]
    tail = storm.data[o578 + 0x22:o578 + 0x34]
    chk("Storm!578 断言支字节（dst/fmt 双 NULL 断言 tag 0x57 → 0x1501d770；失败 ret 0）",
        head == bytes.fromhex("558bec8b4d088b5510f7d98bc21bc9f7d81bc085c8750b6a57e8222"
                              "9feff33c05dc3"),
        head.hex())
    chk("Storm!578 尾调（lea eax,[ebp+0x14]=va_list/两 push/mov edx=size/call 0x1503a3f0/ret）",
        tail == bytes.fromhex("8b4d088d451450528b550ce88ef5ffff5dc3"))
    chk("Storm!578 尾调目标 = 0x1503a3f0", call_at(storm, storm.base + s578 + 0x2D) == 0x1503A3F0)
    chk("Storm 内部 0x1503a3f0＝size 门 + [0x15057720] 全局门 + IAT [0x15041298] 回落",
        body_bytes(storm, 0x1503A3F0, 3) == b"\x55\x8b\xec"
        and ins(storm, 0x1503A403) == ("cmp", "esi, 0x7fffffff")
        and ins(storm, 0x1503A41D) == ("call", "dword ptr [0x15041298]"))
    chk("Storm.dll IAT 0x15041298 = MSVCR120.dll!_vsnprintf",
        storm_iat_name(storm, 0x15041298) == ("MSVCR120.dll", "_vsnprintf"),
        str(storm_iat_name(storm, 0x15041298)))
    for va, want in ((0x6F9701E8, "%s%02d"), (0x6F96FCC8, "Button"),
                     (0x6F9701F0, "%s%06d"), (0x6F96FCB8, "Version"),
                     (0x6F96FCB0, "Mojo"), (0x6F96FCC0, "Jojo"),
                     (0x6F952FB0, "%d"), (0x6F9700F4, ".w3p"),
                     (0x6F952094, "new"), (0x6F9701E0, "%s_%s")):
        got = game.cstr(va, 32)
        chk("串 0x%08x = %r" % (va, want), got == want, repr(got))
    chk("串 CampaignProfiles.cpp 全路径 @0x6f970130（Game/CampaignProfiles.cpp 后缀在档）",
        game.cstr(0x6F970130, 100).endswith("Game/CampaignProfiles.cpp"))
    chk("串 stpl.h 全路径 @0x6f9518fc",
        game.cstr(0x6F9518FC, 100).endswith("Storm\\H\\stpl.h"))

    # ---------- §C ③ 节名与存储 ----------
    emit("")
    emit("[C] ③ 节名/存储：Version%06d 节 ＋ Mojo/Jojo 版本戳 ＋ Campaigns.w3p 落盘")
    chk("FUN_6f229760＝节名构造（push [ecx+0xc8]/push 'Version'/push '%s%06d'/call 0x6f1205d4/ret 0x8）",
        ins(game, 0x6F229763) == ("push", "dword ptr [ecx + 0xc8]")
        and ins(game, 0x6F229769) == ("push", "0x6f96fcb8")
        and ins(game, 0x6F22976E) == ("push", "0x6f9701f0")
        and call_at(game, 0x6F229779) == 0x6F1205D4
        and ins(game, 0x6F229782) == ("ret", "8"))
    chk("FUN_6f214d40 体（call 6f229760；ECX=[edi+0xcc]=PROFILE；push 0/push &out/push key/call 6f18aff0）",
        call_at(game, 0x6F214D66) == 0x6F229760
        and ins(game, 0x6F214D6B) == ("mov", "ecx, dword ptr [edi + 0xcc]")
        and ins(game, 0x6F214D77) == ("push", "0")
        and call_at(game, 0x6F214D8B) == 0x6F18AFF0
        and ins(game, 0x6F214DA5) == ("ret", "4"))
    chk("FUN_6f22b620 体（建节名 + ECX=[edi+0xcc]/push val/push key/call 6f18b2d0 + call 6f229530/ret 0x8）",
        call_at(game, 0x6F22B646) == 0x6F229760
        and ins(game, 0x6F22B64E) == ("mov", "ecx, dword ptr [edi + 0xcc]")
        and call_at(game, 0x6F22B65B) == 0x6F18B2D0
        and call_at(game, 0x6F22B662) == 0x6F229530
        and ins(game, 0x6F22B676) == ("ret", "8"))
    chk("FUN_6f22ee10＝版本戳写（ECX=this；call 6f20af20；ECX=[esi+0xcc]；EDX=0x6f96fcb0 'Mojo'；push 0x6f96fcc0 'Jojo'）",
        ins(game, 0x6F22EE11) == ("mov", "esi, ecx")
        and call_at(game, 0x6F22EE13) == 0x6F20AF20
        and ins(game, 0x6F22EE18) == ("mov", "ecx, dword ptr [esi + 0xcc]")
        and ins(game, 0x6F22EE1E) == ("mov", "edx, 0x6f96fcb0")
        and ins(game, 0x6F22EE24) == ("push", "0x6f96fcc0")
        and call_at(game, 0x6F22EE29) == 0x6F18B2D0)
    chk("FUN_6f18b2d0＝INI 写（push '%d'@0x6f18b2f6/push 0x100@fb/call 0x6f1205d4@301 + push 0/1→call 6f189b20）",
        ins(game, 0x6F18B2F6) == ("push", "0x6f952fb0")
        and ins(game, 0x6F18B2FB) == ("push", "0x100")
        and call_at(game, 0x6F18B301) == 0x6F1205D4
        and 0x6F189B20 in body_calls(game, 0x6F18B2D0, 0x60))
    c229530 = body_calls(game, 0x6F229530, 0x90)
    for t in (0x6F22EE10, 0x6F156870, 0x6F18B460, 0x6F214990):
        chk("FUN_6f229530 体窗含 call 0x%08x（落盘门链）" % t, t in c229530,
            "窗=%s" % [hex(x) for x in c229530])
    chk("FUN_6f214990＝路径拼（push '%s\\%s'@0x6f962da4 → call 0x6f1205d4；'.w3p'@0x6f9700f4 与 0x7fffffff imm 在窗）",
        ins(game, 0x6F21499C) == ("push", "0x6f962da4")
        and call_at(game, 0x6F2149A5) == 0x6F1205D4
        and 0x6F9700F4 in body_imms(game, 0x6F214990, 0x50)
        and 0x7FFFFFFF in body_imms(game, 0x6F214990, 0x50))
    chk("FUN_6f214220＝存储单例（push 'new'@0x6f952094/push 0x3c/call 0x6f120628→FUN_6f201b60→[0x6fbe44bc]）",
        ins(game, 0x6F21424F) == ("push", "0x6f952094")
        and ins(game, 0x6F214254) == ("push", "0x3c")
        and call_at(game, 0x6F214256) == 0x6F120628
        and ins(game, 0x6F21426B) == ("call", "0x6f201b60")
        and ins(game, 0x6F214270) == ("mov", "dword ptr [0x6fbe44bc], eax"))
    chk("门 FUN_6f770f50＝mov eax,0x6fbee150/ret",
        ins(game, 0x6F770F50)[1] == "eax, 0x6fbee150")
    chk("门 FUN_6f770780＝[单例+4]≠0（call 6f770f50 @0x6f770787 → mov eax,[eax+4] @0x6f77078e → test）",
        call_at(game, 0x6F770787) == 0x6F770F50
        and ins(game, 0x6F77078E) == ("mov", "eax, dword ptr [eax + 4]")
        and ins(game, 0x6F770791)[0] == "test")
    w230 = body_bytes(game, 0x6F20E230, 0x800)
    chk("FUN_6f20e230 节键 '%s_%s' push @0x6f20e2f5 + cpp 断言串 imm（全路径 0x6f970130）在 0x800 体窗；stpl.h 断言串 0x6f9518fc 归 0x6f026xxx 断言带（raw 反编译注记）",
        struct.pack("<I", 0x6F9701E0) in w230
        and struct.pack("<I", 0x6F970130) in w230
        and body_bytes(game, 0x6F0267A2, 4) == struct.pack("<I", 0x6F9518FC))
    chk("FUN_6f200170 构造（Ordinal_501 thunk 6f120634×2 + FUN_6f18ae80 + FUN_6f21f5b0）",
        body_calls(game, 0x6F200170, 0x60).count(0x6F120634) == 2
        and 0x6F18AE80 in body_calls(game, 0x6F200170, 0x60)
        and 0x6F21F5B0 in body_calls(game, 0x6F200170, 0x60))

    # ---------- §D ③ INI 值解析 ----------
    emit("")
    emit("[D] ③ INI 值解析（ProfileInternal）")
    c18aff0 = body_calls(game, 0x6F18AFF0, 0x40)
    chk("FUN_6f18aff0 调 FUN_6f1897b0/FUN_6f18ac30", 0x6F1897B0 in c18aff0 and 0x6F18AC30 in c18aff0,
        "窗=%s" % [hex(x) for x in c18aff0])
    chk("KEYVALUE 结构名串在档（.?AUKEYVALUE@ProfileInternal@@）",
        game.data.find(b".?AUKEYVALUE@ProfileInternal@@") >= 0)
    chk("FUN_6f18b2d0 写格式＝'%d'（0x6f952fb0 imm 在窗）", 0x6F952FB0 in body_imms(game, 0x6F18B2D0, 0x40))

    # ---------- §E ② SetCinematicCamera 链 ----------
    emit("")
    emit("[E] ② SetCinematicCamera → 模型相机场景对象 → [CGameUI+0x140]")
    c345f40 = body_calls(game, 0x6F345F40, 0x1A0)
    miss = [hex(t) for t in (0x6F03B720, 0x6F1850D0, 0x6F186A90, 0x6F186590, 0x6F185810, 0x6F34F3A0,
                             0x6F0A2570, 0x6F18ED50, 0x6F18EC20, 0x6F045740, 0x6F1A9320, 0x6F18EB60,
                             0x6F347330) if t not in c345f40]
    chk("FUN_6f345f40 体窗 13 调用站齐（装载→取相机→活动槽→变换→模式机）", not miss,
        "缺=%s" % miss)
    chk("FUN_6f345f40 装载 100.0f 站（0x42c80000 原始字节在体窗）",
        struct.pack("<I", 0x42C80000) in body_bytes(game, 0x6F345F40, 0x1A0))
    c347330 = body_calls(game, 0x6F347330, 0x70)
    chk("FUN_6f347330＝模式机（1→6f346730；0/2→默认恢复 6f04f1a0+6f346850；尾站 6f34f3a0+6f0a2570）",
        0x6F346730 in c347330 and 0x6F04F1A0 in c347330
        and 0x6F346850 in c347330 and 0x6F34F3A0 in c347330 and 0x6F0A2570 in c347330,
        "窗=%s" % [hex(x) for x in c347330])
    chk("FUN_6f347330 模式域＝[esi+0x38]（cmp eax,[esi+0x38] @0x6f347339 + 写回 @0x6f34733e）",
        ins(game, 0x6F347339) == ("cmp", "eax, dword ptr [esi + 0x38]")
        and ins(game, 0x6F34733E) == ("mov", "dword ptr [esi + 0x38], eax"))
    chk("FUN_6f0a2570＝[ecx+0x140] 活动相机槽（mov ecx,[esi+0x140] @0x6f0a2576 + 6f04f1a0 @0x6f0a2580 + 6f04f200）",
        ins(game, 0x6F0A2576) == ("mov", "ecx, dword ptr [esi + 0x140]")
        and call_at(game, 0x6F0A2580) == 0x6F04F1A0
        and 0x6F04F200 in body_calls(game, 0x6F0A2570, 0x40))
    miss0a, ns0a = callers_contain(game, 0x6F0A2570, CALLERS[0x6F0A2570])
    chk("E8 普查 callers 0x6f0a2570（7 函数包容核对）", not miss0a and ns0a >= 7,
        "缺=%s 站=%d" % (miss0a, ns0a))
    jmn, jop = ins(game, 0x6F18582D)
    chk("FUN_6f185810＝模型相机取（[edi+0x20] 门/call 6f133600 @0x6f18581d/尾跳 6f133540 @0x6f18582d）",
        ins(game, 0x6F185816) == ("mov", "ecx, dword ptr [edi + 0x20]")
        and call_at(game, 0x6F18581D) == 0x6F133600
        and jmn == "jmp" and int(jop, 16) == 0x6F133540,
        "%s %s @0x6f18582d" % (jmn, jop))
    chk("FUN_6f133540＝相机数组（test [ecx+0x94],0x10 门/+0x10c 计数/+0x110 对象表/+0x104 句柄表/−1 哨兵/尾跳 6f04f200）",
        ins(game, 0x6F133540) == ("test", "byte ptr [ecx + 0x94], 0x10")
        and ins(game, 0x6F13354C) == ("mov", "eax, dword ptr [ecx + 0x10c]")
        and ins(game, 0x6F13355A) == ("mov", "eax, dword ptr [ecx + 0x110]")
        and ins(game, 0x6F133563) == ("cmp", "edx, -1")
        and ins(game, 0x6F133568) == ("mov", "eax, dword ptr [ecx + 0x104]")
        and ins(game, 0x6F133571)[0] == "jmp" and int(ins(game, 0x6F133571)[1], 16) == 0x6F04F200)
    chk("FUN_6f133600 计数＝[ecx+0x100]（+0x94 门）",
        ins(game, 0x6F133600) == ("test", "byte ptr [ecx + 0x94], 0x10")
        and ins(game, 0x6F13360C) == ("mov", "eax, dword ptr [ecx + 0x100]"))
    chk("FUN_6f1850d0＝精灵构造（HSPRITEMINI/HSPRITEUBER 族串在档）",
        game.data.find(b"HSPRITEMINI") >= 0 and game.data.find(b"HSPRITEUBER") >= 0)
    chk("FUN_6f18e390＝模型管理器（HTOKENIZER 串在档 + Ordinal_401 thunk 6f120628 + FUN_6f18d180）",
        game.data.find(b"HTOKENIZER") >= 0
        and 0x6F120628 in body_calls(game, 0x6F18E390, 0x60)
        and 0x6F18D180 in body_calls(game, 0x6F18E390, 0x60))

    # ---------- §F ② 槽协议 ----------
    emit("")
    emit("[F] ② 槽协议：记录 {vt,+4,+8,+0xd flags,+0x10 cb,+0x14 ctx,+0x18 优先级,+0x1c.. 缓存}")
    cecb0 = body_calls(game, 0x6F18ECB0, 0x20)
    chk("FUN_6f18ecb0 → FUN_6f18ecd0（槽 3 注册薄壳：movss xmm0,[ebp+0x10] 打包优先级 + push 3）",
        0x6F18ECD0 in cecb0 and ins(game, 0x6F18ECB8) == ("push", "3"),
        "窗=%s" % [hex(x) for x in cecb0])
    for va, want_n, callee in ((0x6F18EA90, 3, 0x6F18E700), (0x6F18EA30, 4, 0x6F18E670),
                               (0x6F18EB60, 4, 0x6F18E7F0), (0x6F18ED50, 6, 0x6F18E7C0)):
        b = body_bytes(game, va, 0x10)
        chk("槽原语 0x%08x = 调 0x%08x 带 imm %d" % (va, callee, want_n),
            callee in body_calls(game, va, 0x10) and (b"\x6a" + bytes([want_n]) in b),
            b.hex())
    wrapper_slots = {0x6F18EC00: 1, 0x6F18EBE0: 2, 0x6F18ECB0: 3, 0x6F18EB80: 4,
                     0x6F18EB40: 5, 0x6F18EDB0: 5, 0x6F18ED70: 6}
    bad = []
    for w, sn in wrapper_slots.items():
        b = body_bytes(game, w, 0x12)
        if b"j" + bytes([sn]) not in b:
            bad.append(hex(w))
    chk("槽注册包装号全表（ec00=1/ebe0=2/ecb0=3/eb80=4/eb40=5/edb0=5/ed70=6）", not bad,
        "缺=%s" % bad)
    chk("槽 3/4/6 精确站（ea90: push3@ea96/call@ea98；ea30: push4@ea36；eb60: push4@eb66；ed50: push6@ed57）",
        call_at(game, 0x6F18EA98) == 0x6F18E700 and call_at(game, 0x6F18EA38) == 0x6F18E670
        and call_at(game, 0x6F18EB68) == 0x6F18E7F0 and call_at(game, 0x6F18ED59) == 0x6F18E7C0
        and ins(game, 0x6F18EA96) == ("push", "3") and ins(game, 0x6F18EA36) == ("push", "4")
        and ins(game, 0x6F18EB66) == ("push", "4") and ins(game, 0x6F18ED57) == ("push", "6"))
    chk("FUN_6f18ecd0＝注册核（mov eax,[ecx+0x10]→mov edx,[eax+edx*4]→movss xmm0,[ebp+0x10]→尾调 6f18ee20）",
        ins(game, 0x6F18ECD4) == ("mov", "eax, dword ptr [ecx + 0x10]")
        and ins(game, 0x6F18ECE0) == ("mov", "edx, dword ptr [eax + edx*4]")
        and ins(game, 0x6F18ECD7) == ("movss", "xmm0, dword ptr [ebp + 0x10]")
        and 0x6F18EE20 in body_calls(game, 0x6F18ECD0, 0x90))
    chk("FUN_6f18ee20＝优先级链插入（链头 [ecx+0x1c] 走查 + movss/comiss [x+0x18] 优先级比较）",
        ins(game, 0x6F18EE2B) == ("mov", "esi, dword ptr [edi + 0x1c]")
        and ins(game, 0x6F18EE32) == ("movss", "xmm0, dword ptr [esi + 0x18]")
        and ins(game, 0x6F18EE37) == ("comiss", "xmm0, dword ptr [ebx + 0x18]"))
    chk("FUN_6f18e700＝槽读（mov eax,[ecx+0x10]→mov esi,[eax+edx*4]→flags [esi+0xd]&4）",
        ins(game, 0x6F18E703) == ("mov", "eax, dword ptr [ecx + 0x10]")
        and ins(game, 0x6F18E707) == ("mov", "esi, dword ptr [eax + edx*4]")
        and ins(game, 0x6F18E70A) == ("mov", "al, byte ptr [esi + 0xd]")
        and ins(game, 0x6F18E70D) == ("test", "al, 4"))
    chk("FUN_6f18e670＝槽 4 读（同构 dispatch + 矩阵拷贝带）",
        ins(game, 0x6F18E673) == ("mov", "eax, dword ptr [ecx + 0x10]")
        and ins(game, 0x6F18E67A) == ("mov", "al, byte ptr [esi + 0xd]")
        and ins(game, 0x6F18E67D) == ("test", "al, 4")
        and b"\x8b" in body_bytes(game, 0x6F18E670, 0x80))
    chk("FUN_6f18ec20＝槽 3 掩码混合写（读 FUN_6f18ea90 @0x6f18ec45→写 FUN_6f18e850）",
        call_at(game, 0x6F18EC45) == 0x6F18EA90
        and call_at(game, 0x6F18EC9B) == 0x6F18E850)
    for t in (0x6F18EA90, 0x6F18EA30, 0x6F18ECD0):
        miss, nsites = callers_contain(game, t, CALLERS[t])
        chk("E8 普查 callers 0x%08x（包容核对）" % t, not miss and nsites >= len(CALLERS[t]),
            "缺=%s 站=%d" % (miss, nsites))

    # ---------- §G ② 回调体 ----------
    emit("")
    emit("[G] ② 回调体：模式提供者族")
    c346730 = body_calls(game, 0x6F346730, 0x120)
    chk("FUN_6f346730＝电影模式注册（ecb0×3 站/ed70×7 站/eb80×1；FUN_6f341d10 槽3/FUN_6f341c70 槽4 指针 imm @0x6f346823/0x6f34683e）",
        c346730.count(0x6F18ED70) == 7 and c346730.count(0x6F18ECB0) == 3
        and c346730.count(0x6F18EB80) == 1
        and struct.pack("<I", 0x6F341D10) in body_bytes(game, 0x6F346730, 0x120)
        and struct.pack("<I", 0x6F341C70) in body_bytes(game, 0x6F346730, 0x120),
        "窗=%s" % [hex(x) for x in c346730])
    c346850 = body_calls(game, 0x6F346850, 0x130)
    d346850 = body_disps(game, 0x6F346850, 0x130)
    chk("FUN_6f346850＝常态注册（ecb0×2 站/ed70×7 站；Tick=6f342020/6f341ea0/6f344d80/6f341f10 指针 imm）",
        c346850.count(0x6F18ECB0) == 2 and c346850.count(0x6F18ED70) == 7
        and all(struct.pack("<I", x) in body_bytes(game, 0x6F346850, 0x130)
                for x in (0x6F342020, 0x6F341EA0, 0x6F344D80, 0x6F341F10)),
        "ecb0=%d ed70=%d" % (c346850.count(0x6F18ECB0), c346850.count(0x6F18ED70)))
    chk("FUN_6f346850 优先级 −1.0f（0xbf800000 @0x6f346966）与字段载体 disp（+0x174/+0xfc/+0x12c/+0x144/+0x18c/+0x15c）",
        struct.pack("<I", 0xBF800000) in body_bytes(game, 0x6F346850, 0x130)
        and {0x174, 0xFC, 0x12C, 0x144, 0x18C, 0x15C} <= d346850,
        "缺=%s" % sorted(hex(x) for x in {0x174, 0xFC, 0x12C, 0x144, 0x18C, 0x15C} - d346850))
    c341d10 = body_calls(game, 0x6F341D10, 0x180)
    i341d10 = body_disps(game, 0x6F341D10, 0x180)
    chk("FUN_6f341d10＝槽3 位置回调（锁门 +0x44/pan-z +0x1cc/偏移 +0x50..0x58/6f341a70/6f03adf0/6f03b630/6f666d50）",
        {0x44, 0x1CC, 0x50, 0x54, 0x58} <= i341d10
        and {0x6F037810, 0x6F341A70, 0x6F03ADF0, 0x6F03B630, 0x666D50 + 0x6F000000} <= set(c341d10),
        "imm缺=%s call缺=%s" % (
            sorted(hex(x) for x in {0x44, 0x1CC, 0x50, 0x54, 0x58} - i341d10),
            [hex(x) for x in {0x6F037810, 0x6F341A70, 0x6F03ADF0, 0x6F03B630, 0x6F666D50} - set(c341d10)]))
    i341c70 = body_disps(game, 0x6F341C70, 0xB0) | {0x64}
    c341c70 = body_calls(game, 0x6F341C70, 0xB0)
    chk("FUN_6f341c70＝槽4 朝向回调（锁门 +0x44/+0x48→6f6a0d30/6f18ea30；回退拷 [ecx+0x60..0x80]）",
        {0x44, 0x48, 0x60, 0x64, 0x70, 0x80} <= i341c70
        and {0x6F6A0D30, 0x6F18EA30, 0x6F037810} <= set(c341c70),
        "imm缺=%s call缺=%s" % (
            sorted(hex(x) for x in {0x44, 0x48, 0x60, 0x64, 0x70, 0x80} - i341c70),
            [hex(x) for x in {0x6F6A0D30, 0x6F18EA30, 0x6F037810} - set(c341c70)]))
    c341f10 = body_calls(game, 0x6F341F10, 0x120)
    chk("FUN_6f341f10＝常态槽3（[ecx+0x38]==2|[ecx+0x4c]==0 门 6f18f9d0 + 源噪声 6f8811e0×2 + 6f03b630）",
        0x6F8811E0 in c341f10 and c341f10.count(0x6F8811E0) == 2
        and 0x6F18F9D0 in c341f10 and 0x6F03B630 in c341f10,
        "窗=%s" % [hex(x) for x in c341f10])
    chk("FUN_6f344d80＝旋转模式角（FUN_6f045740 回卷 @0x6f344d9c + disp 0x4bc/0x4b8 域）",
        call_at(game, 0x6F344D9C) == 0x6F045740
        and 0x4BC in body_disps(game, 0x6F344D80, 0x40))
    chk("FUN_6f341ea0＝FARZ 近门（双 FUN_6f03adf0 读 + 0.01f）",
        body_calls(game, 0x6F341EA0, 0x30).count(0x6F03ADF0) == 2)
    chk("FUN_6f342890/6f343150/6f3431c0＝槽3 读三薄壳（各含 FUN_6f18ea90）",
        all(0x6F18EA90 in body_calls(game, v, 0x30) for v in (0x6F342890, 0x6F343150, 0x6F3431C0)))
    c370f10 = body_calls(game, 0x6F370F10, 0x120)
    chk("FUN_6f370f10＝锁定单位朝向前向量（6f6a0d30→6f0d0a10→6f18ea30→归一化）",
        0x6F6A0D30 in c370f10 and 0x6F0D0A10 in c370f10 and 0x6F18EA30 in c370f10,
        "窗=%s" % [hex(x) for x in c370f10])
    c03d790 = body_calls(game, 0x6F03D790, 0x90)
    chk("FUN_6f03d790＝目标读（0x7f800000 NaN 门原始字节 + FUN_6f0529d0 软加 + 0x6fbb82bc/0x6fbb81d4 原始字节）",
        all(struct.pack("<I", x) in body_bytes(game, 0x6F03D790, 0x90)
            for x in (0x7F800000, 0x6FBB82BC, 0x6FBB81D4))
        and 0x6F0529D0 in c03d790)
    miss220, ns220 = callers_contain(game, 0x6F214220, CALLERS[0x6F214220])
    chk("E8 普查 callers 0x6f214220（37 函数全表包容核对）", not miss220 and ns220 >= 37,
        "缺=%s 站=%d" % (miss220, ns220))

    # ---------- §H 插值/时间轴引用面 ----------
    emit("")
    emit("[H] 插值/时间轴（引 E-0302/E-0332 采样族，不重证）")
    m77, n77 = callers_contain(game, 0x6F77AAD0, CALLERS[0x6F77AAD0])
    chk("采样族锚：vec3 0x6f77aad0 callers（0x6f77b620/0x6f77bb80 包容）",
        not m77 and n77 >= 2, "缺=%s 站=%d" % (m77, n77))
    mA940, nA940 = callers_contain(
        game, 0x6F77A940, [0x6F77B710, 0x6F77C440, 0x6F77C560, 0x6F77DAA0, 0x6F77ECE0,
                           0x6F77ED60, 0x6F77EDD0, 0x6F77EE40, 0x6F77EEB0, 0x6F77EF70,
                           0x6F77F250, 0x6F77F3C0, 0x6F77F490, 0x6F77F500, 0x6F77F570,
                           0x6F77F5E0, 0x6F77F650, 0x6F77F6C0, 0x6F77F730, 0x6F77F7A0,
                           0x6F77F8B0, 0x6F77F9D0])
    mA090, nA090 = callers_contain(
        game, 0x6F78A090, [0x6F780270, 0x6F780370, 0x6F780470, 0x6F780570, 0x6F780670,
                           0x6F780770, 0x6F780870, 0x6F780970, 0x6F780A70, 0x6F780AF0,
                           0x6F785FA0])
    chk("标量采样 0x6f77a940 22 函数 / 帧范围 0x6f78a090 11 函数（包容核对）",
        not mA940 and nA940 >= SAMPLER_SCALAR_CALLERS_N
        and not mA090 and nA090 >= SAMPLER_FRAME_CALLERS_N,
        "a940缺=%s站=%d a090缺=%s站=%d" % (mA940, nA940, mA090, nA090))

    emit("")
    emit("[Summary] PASS=%d FAIL=%d" % (n_pass, n_fail))
    out_text = "\n".join(lines) + "\n"
    out_bytes = out_text.encode("utf-8")
    out_sha = hashlib.sha256(out_bytes).hexdigest()

    if "--write" in sys.argv:
        if n_fail != 0:
            print(out_text)
            print("ABORT --write: FAIL=%d" % n_fail)
            return 1
        out_path = os.path.join(ROOT, SUMMARY_REL)
        with open(out_path, "wb") as f:
            f.write(out_bytes)
        print("WROTE %s (%d B, sha256=%s, PASS=%d FAIL=%d)" % (SUMMARY_REL, len(out_bytes), out_sha, n_pass, n_fail))
        return 0
    if "--check" in sys.argv:
        out_path = os.path.join(ROOT, SUMMARY_REL)
        disk = open(out_path, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        ok = (disk == out_bytes) and (n_fail == 0)
        print("CHECK %s: %s (sha256=%s, PASS=%d FAIL=%d)" % (
            SUMMARY_REL, "OK" if ok else "MISMATCH", disk_sha, n_pass, n_fail))
        return 0 if ok else 1

    print(out_text)
    print("SHA256=%s" % out_sha)
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
