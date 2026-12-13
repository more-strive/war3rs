#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev28_static.py — WSIM-EV28 对局线精化面续取证窗 R307 静态探针

断言机械取自：
  - 本窗 1 job raw（evidence/raw/out-20261213074726-ev41-a-getterscore-5rlc.json，7 调用：
    open_binary invalid_request（会话已开＝非阻塞）＋6 正结论零 isError）
  - 在库 raw join（ev24-a-bigband：FUN_6f29d8c0 全形伪码 3280B 十状态 SetText 面）
  - 零桥 PE 直读＋capstone 线性读（Game.dll：GetPlayerScore selector 25 出口全映射/
    兄弟 getter 族全形/关系谓词三兄弟/选择快照 seed 候选源/FUN_6f3123e0 容器全形）
  - 语料抽取（War3Patch.mpq scripts\\common.j 166690B：playerscore 25 常量名）
  - 目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

用法：
  python -I evidence/parsers/probe_wsim_ev28_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev28_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev28_static.py --check    # 对摘要核哈希
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import capstone

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_41A = "out-20261213074726-ev41-a-getterscore-5rlc.json"
RAW_24A = "out-20261213012858-ev24-a-bigband-mffz.json"
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev28-20261213.txt")
INST = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")

# sel → 出口块首 CALL 目标（25 出口全映射，capstone 线性读逐块第一 call）
SEL_TARGETS = [
    0x6F24D6A0, 0x6F24D690, 0x6F24D570, 0x6F24D560, 0x6F24D590,
    0x6F248E70, 0x6F248E80, 0x6F248BA0, 0x6F249340, 0x6F24A520,
    0x6F248760, 0x6F248760, 0x6F248740, 0x6F248720, 0x6F2487B0,
    0x6F2487A0, 0x6F24A440, 0x6F24A480, 0x6F24A460, 0x6F24A4B0,
    0x6F24A4A0, 0x6F24D680, 0x6F248BB0, 0x6F24C0D0, 0x6F24D5B0,
]
# sel → common.j playerscore 常量名（scripts\\common.j 25 行原文）
SEL_NAMES = [
    "UNITS_TRAINED", "UNITS_KILLED", "STRUCT_BUILT", "STRUCT_RAZED", "TECH_PERCENT",
    "FOOD_MAXPROD", "FOOD_MAXUSED", "HEROES_KILLED", "ITEMS_GAINED", "MERCS_HIRED",
    "GOLD_MINED_TOTAL", "GOLD_MINED_UPKEEP", "GOLD_LOST_UPKEEP", "GOLD_LOST_TAX",
    "GOLD_GIVEN", "GOLD_RECEIVED", "LUMBER_TOTAL", "LUMBER_LOST_UPKEEP",
    "LUMBER_LOST_TAX", "LUMBER_GIVEN", "LUMBER_RECEIVED", "UNIT_TOTAL",
    "HERO_TOTAL", "RESOURCE_TOTAL", "TOTAL",
]
# +0x2d0 委托五件 → 固定尾跳目标（非虚表槽读）
DELEGATE_MAP = {
    0x6F24D560: 0x6F22D2C0, 0x6F24D570: 0x6F22D260, 0x6F24D680: 0x6F22D750,
    0x6F24D690: 0x6F22D7C0, 0x6F24D6A0: 0x6F22D7F0,
}
# 链读族 → CPlayerWar3 句柄对槽偏移
CHAIN_OFFS = {
    0x6F248720: 0x170, 0x6F248740: 0x150, 0x6F248760: 0x130, 0x6F2487A0: 0x190,
    0x6F2487B0: 0x1B0, 0x6F24A440: 0x140, 0x6F24A460: 0x180, 0x6F24A480: 0x160,
    0x6F24A4A0: 0x1A0, 0x6F24A4B0: 0x1C0,
}
# 零桥字节钉（机械生成；键名=站名）
PIN_BYTES = {
    'P_GATE': '83f81973f15633f683f8180f',
    'P_RET0': '33c05f8be55dc3',
    'P_EPI': '8bc65e5f8be55dc3',
    'P_DISP': 'ff2485583f1e6f',
    'P_LGA': '81780c6c67612b0f94c1',
    'P_S20': '837a2000',
    'P_SEED': '837de8000f4575e0',
    'P_F651584': '3b7e5874568b168bce',
    'P_F65158E': 'ff92ec000000',
    'P_F6515A5': 'f7465c00000002',
    'P_F6515D4': '5f5e33c05b8be55dc20400',
    'P_F6515DF': '5f5eb8010000005b8be55dc20400',
    'P_F3123F3': '8b45085669f00403000003f183be0003000000746b8d8d',
    'P_F312455': 'c786fc02000000000000c7860003000000000000c7860403000000000000',
    'P_F272370': '8b81a4010000c3',
    'P_F272380': '8b81e0010000c3',
    'P_X10': '8d04bf03c0',
    'P_BB0JE': '397d0874798d',
    'P_BB0TAIL': '8bc68b4df464',
    'P_039860': '8b510c8b4908e8e5daffff8b4078c3',
    'P_23DE10': '83793800568d7138750d6a006a006a00',
    'P_1C3200': '83791c00568d711c75146a006a006a008bcee869e1ffff8b0ee802550a008b065ec3',
    'P_052F30': '568b318bc6c1e81725ff00000083f87f',
    'P_22D610': '558bec83ec08538bd98b4d0ce83ffe47008945fc85c07512',
    'P_D560': '8b89d0020000e955fdfdffcc',
    'P_D570': '8b89d0020000e9e5fcfdffcc',
    'P_D680': '8b89d0020000e9c500feffcc',
    'P_D690': '8b89d0020000e92501feffcc',
    'P_D6A0': '8b89d0020000e94501feffcc',
    'P_T2D2C0': '8b411033d285c07e188b49088d642400f6403004740303502c8b44080485c07fef8b',
    'P_T2D7C0': '8b411033d285c07e188b49088d642400f6403008740303502c8b44080485c07fef8b',
    'P_T2D7F0': '8b411033d285c07e188b49088d642400f6403008740303501c8b44080485c07fef8b',
    'P_C720': '81c170010000e83511dfff8b',
    'P_C740': '81c150010000e81511dfff8b',
    'P_C760': '81c130010000e8f510dfff8b',
    'P_C7A0': '81c190010000e9b510dfffcc',
    'P_C7B0': '81c1b0010000e9a510dfffcc',
    'P_A440': '81c140010000e815f4deff8b',
    'P_A460': '81c180010000e8f5f3deff8b',
    'P_A480': '81c160010000e8d5f3deff8b',
    'P_A4A0': '81c1a0010000e9b5f3deffcc',
    'P_A4B0': '81c1c0010000e9a5f3deffcc',
    'P_MAGIC': 'b8cdccccccf7e1c1ea03',
    'P_C0D0': '56578bf9e887c6ffff8bcf8bf0e85ee3ffff5f03c65ec3',
    'P_D5B0': '558bec5657ff75088bf9e8f1b5ffff8bcf8bf0e808ebffff8bcf03f0e8af0000005f03c65e5dc2',
    'P_BB0HEAD': '558bec6aff68f8868c6f64a100000000',
    'P_CCF30': '558becff7508e8f563ffff8bc8e8ce0e07008d8898000000e813c9e6ff8b4d0cba01000000d3e223c2f7d81bc0f7d85dc2',
    'P_CCFD0_LEA': '8d4878',
    'P_CCF30_LEA': '8d8898',
    'P_BF7E0_LEA': '8d8898',
    'P_CCF70': '558bec568bf18b4d0c8b01ff90ec00000050ff75088bcee8',
    'P_590': '558becffb1600200008b89d0020000ff7508e86900feff8b',
    'P_SEL0': '8bcfe8d49806008bf05e5f8be55dc3',
    'P_SEL4': '8d45fc8bcf50e8849706008bc8e81df1e6ff8bf05e5f8be55dc3',
    'P_SEL10': '8bcfe8f34806008bcf8bf0e8ca48060003f08bc65e5f8be55dc3',
    'P_SEL22': '6a018bcfe8824c06008bf05e5f8be55dc3',
    'P_SEL24': '6a018bcfe8629606008bf08bc65e5f8be55dc3',
    'P_3122C0HEAD': '558bec81ec10020000a174a7b66f33c5',
    'P_950D90': '68900d956f68900d956f',
    'P_S294': 'c745d801000000',
}
# 钉字节 → 站址
PIN_ADDRS = {
    'P_GATE': 0x6F1E3DAD, 'P_RET0': 0x6F1E3DA3, 'P_EPI': 0x6F1E3F50, 'P_DISP': 0x6F1E3DBE,
    'P_LGA': 0x6F373C7F, 'P_S20': 0x6F373C94, 'P_SEED': 0x6F373EB6,
    'P_F651584': 0x6F651584, 'P_F65158E': 0x6F65158E, 'P_F6515A5': 0x6F6515A5,
    'P_F6515D4': 0x6F6515D4, 'P_F6515DF': 0x6F6515DF,
    'P_F3123F3': 0x6F3123F3, 'P_F312455': 0x6F312455,
    'P_F272370': 0x6F272370, 'P_F272380': 0x6F272380,
    'P_X10': 0x6F248DBC, 'P_BB0JE': 0x6F248BDF, 'P_BB0TAIL': 0x6F248E5A,
    'P_039860': 0x6F039860, 'P_23DE10': 0x6F23DE10, 'P_1C3200': 0x6F1C3200,
    'P_052F30': 0x6F052F30, 'P_22D610': 0x6F22D610,
    'P_D560': 0x6F24D560, 'P_D570': 0x6F24D570, 'P_D680': 0x6F24D680,
    'P_D690': 0x6F24D690, 'P_D6A0': 0x6F24D6A0,
    'P_T2D2C0': 0x6F22D2C0, 'P_T2D7C0': 0x6F22D7C0, 'P_T2D7F0': 0x6F22D7F0,
    'P_C720': 0x6F248720, 'P_C740': 0x6F248740, 'P_C760': 0x6F248760,
    'P_C7A0': 0x6F2487A0, 'P_C7B0': 0x6F2487B0,
    'P_A440': 0x6F24A440, 'P_A460': 0x6F24A460, 'P_A480': 0x6F24A480,
    'P_A4A0': 0x6F24A4A0, 'P_A4B0': 0x6F24A4B0,
    'P_MAGIC': 0x6F24872D,
    'P_C0D0': 0x6F24C0D0, 'P_D5B0': 0x6F24D5B0, 'P_BB0HEAD': 0x6F248BB0,
    'P_CCF30': 0x6F1CCF30, 'P_CCFD0_LEA': 0x6F1CCFE2, 'P_CCF30_LEA': 0x6F1CCF42,
    'P_BF7E0_LEA': 0x6F1BF7F2, 'P_CCF70': 0x6F1CCF70, 'P_590': 0x6F24D590,
    'P_SEL0': 0x6F1E3DC5, 'P_SEL4': 0x6F1E3E01, 'P_SEL10': 0x6F1E3E66,
    'P_SEL22': 0x6F1E3F25, 'P_SEL24': 0x6F1E3F45,
    'P_3122C0HEAD': 0x6F3122C0, 'P_950D90': 0x6F31242D, 'P_S294': 0x6F373CE3,
}
# ev24 raw FUN_6f29d8c0 伪码计数值（十状态 SetText 面 join）
EV29D8C0_COUNTS = {
    "FUN_6f0aa130": 29, "FUN_6f090b00": 32,
    "in_ECX + 0x254": 14, "in_ECX + 600": 11, "in_ECX + 0x25c": 7,
    "in_ECX + 0x260": 4, "in_ECX + 0x264": 4, "in_ECX + 0x26c": 4,
    "+ 0xd0))()": 21, "+ 0xd4))()": 23,
    "+ 0x294) = param_1": 1, "FUN_6f2ecb90": 1, "FUN_6f29d700": 3,
}

_results = []


def check(name, want, got):
    ok = want == got
    _results.append((name, ok, want if ok else f"want={want} got={got}"))
    return ok


def load_raw(name):
    return json.load(open(os.path.join(ROOT, "evidence", "raw", name), encoding="utf-8"))


def norm(r):
    nr = r.get("result", {})
    sc = nr.get("structuredContent", {})
    if isinstance(sc, dict) and "normalized_result" in sc:
        nr = sc["normalized_result"]
    else:
        nr = nr.get("normalized_result", nr)
    if isinstance(nr, str):
        try:
            nr = json.loads(nr)
        except Exception:
            pass
    return nr


def pe_init():
    data = open(DLL, "rb").read()
    h = hashlib.sha256(data).hexdigest()
    assert h == DLL_SHA, h
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    opt = struct.unpack_from("<H", data, e + 20)[0]
    imgbase = struct.unpack_from("<I", data, e + 24 + 28)[0]
    sec0 = e + 24 + opt
    secs = []
    for i in range(nsec):
        off = sec0 + i * 40
        vsize, va, rsize, rraw = struct.unpack_from("<IIII", data, off + 8)
        secs.append((va, vsize, rraw, rsize))

    def read(va, n):
        rva = va - imgbase
        for sva, vs, rraw, rs in secs:
            if sva <= rva < sva + max(vs, rs):
                o = rraw + (rva - sva)
                return data[o:o + n]
        return b""

    return data, read, imgbase


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def first_call(read, va, span=30):
    """va 起线性读 span 字节，返回首条 CALL 目标。"""
    b = read(va, span)
    for ins in MD.disasm(b, va):
        if ins.mnemonic == "call":
            return int(ins.op_str, 16)
    return None


def call_target_at(read, va, span=8):
    """va 恰为 CALL 站：读指令并返回目标。"""
    b = read(va, span)
    for ins in MD.disasm(b, va):
        if ins.mnemonic == "call":
            return int(ins.op_str, 16)
    return None


def commonj_player_score():
    """War3Patch.mpq 覆盖序抽 scripts\\common.j，返回 (source, size, {sel: NAME})。
    复用 parallel-ev-damage-20261116_commonj.py 的开档/双表解密/read_file（E-0093 镜像，
    ev-p2-deathsource_commonj.py 同法）。"""
    import importlib.util
    _here = os.path.dirname(os.path.abspath(__file__))
    _spec = importlib.util.spec_from_file_location(
        "dmg_commonj", os.path.join(_here, "parallel-ev-damage-20261116_commonj.py"))
    _dmg = importlib.util.module_from_spec(_spec)
    _spec.loader.exec_module(_dmg)
    chain, find, read_file = _dmg.CHAIN, _dmg.find, _dmg.read_file
    target = b"scripts\\common.j"
    for mpq in chain:
        p = os.path.join(INST, mpq)
        if not os.path.isfile(p):
            continue
        f = open(p, "rb")
        head = f.read(0x20)
        magic, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", head)
        assert magic == b"MPQ\x1a", p
        c = _dmg.Crypt()
        f.seek(hpos)
        hb = bytearray(f.read(hs * 16))
        c.decrypt(hb, c.hash_string(b"(hash table)", 3))
        hh = [struct.unpack_from("<4I", hb, i * 16) for i in range(hs)]
        f.seek(bpos)
        bb = bytearray(f.read(bc * 16))
        c.decrypt(bb, c.hash_string(b"(block table)", 3))
        bl = [struct.unpack_from("<4I", bb, i * 16) for i in range(bc)]
        arch = {"f": f, "crypt": c, "hash": hh, "blocks": bl, "hash_size": hs,
                "sector": 0x200 << (shift & 0x1F)}
        bi = find(arch, target)
        if bi is None:
            continue
        data = read_file(arch, bi, target)
        if not data:
            continue
        got = {}
        for line in data.split(b"\n"):
            if b"ConvertPlayerScore(" in line and b"PLAYER_SCORE_" in line:
                nm = line.split(b"PLAYER_SCORE_")[1].split(b" ")[0].decode()
                val = int(line.split(b"ConvertPlayerScore(")[1].split(b")")[0])
                got[val] = nm
        return mpq, len(data), got
    return None, None, None


def main():
    data, read, imgbase = pe_init()

    # S0 raw/dll 完整性
    for nm, fn in [("S0b ev41-a", RAW_41A), ("S0c ev24-a", RAW_24A)]:
        p = os.path.join(ROOT, "evidence", "raw", fn)
        check(nm + " sha256 可读", True, os.path.isfile(p))
    check("S0d ev24-a sha256", hashlib.sha256(
        open(os.path.join(ROOT, "evidence", "raw", RAW_24A), "rb").read()).hexdigest(),
        "74adb77abc7ad9dbafe0944aa06b7f8474e0053a53a714dad63ce3cde17ef320")

    j41 = load_raw(RAW_41A)
    ok_calls, err_calls, tools = 0, 0, []
    for r in j41["results"]:
        nr = norm(r)
        iserr = bool(nr.get("isError")) if isinstance(nr, dict) else False
        if iserr:
            err_calls += 1
            tools.append(r["call"]["tool"])
        else:
            ok_calls += 1
    check("S0e ev41-a 7 调用=6 正+1 schema 拒(open_binary)", (7, 6, 1, ["open_binary"]),
          (len(j41["results"]), ok_calls, err_calls, tools))

    # S1 selector 头部门流（GetPlayerScore(player, score)）
    check("S1a 门序列 @0x6f1e3dad", PIN_BYTES["P_GATE"],
          read(PIN_ADDRS["P_GATE"], len(PIN_BYTES["P_GATE"]) // 2).hex())
    check("S1b 返0块 @0x6f1e3da3", PIN_BYTES["P_RET0"],
          read(PIN_ADDRS["P_RET0"], len(PIN_BYTES["P_RET0"]) // 2).hex())
    check("S1c 共享尾声 @0x6f1e3f50", PIN_BYTES["P_EPI"],
          read(PIN_ADDRS["P_EPI"], len(PIN_BYTES["P_EPI"]) // 2).hex())
    check("S1d 分派 JMP [EAX*4+0x6f1e3f58] @0x6f1e3dbe", PIN_BYTES["P_DISP"],
          read(PIN_ADDRS["P_DISP"], len(PIN_BYTES["P_DISP"]) // 2).hex())
    jt = list(struct.unpack_from("<25I", read(0x6F1E3F58, 100), 0))
    check("S1e 跳表 25 项", [0x6F1E3DC5, 0x6F1E3DD4, 0x6F1E3DE3, 0x6F1E3DF2, 0x6F1E3E01,
                             0x6F1E3E1B, 0x6F1E3E2A, 0x6F1E3E39, 0x6F1E3E48, 0x6F1E3E57,
                             0x6F1E3E66, 0x6F1E3E80, 0x6F1E3E8F, 0x6F1E3E9E, 0x6F1E3EAD,
                             0x6F1E3EBC, 0x6F1E3ECB, 0x6F1E3EDA, 0x6F1E3EE9, 0x6F1E3EF8,
                             0x6F1E3F07, 0x6F1E3F16, 0x6F1E3F25, 0x6F1E3F36, 0x6F1E3F45], jt)
    # 门语义机械复算：jae -0x0F→0x6f1e3da3（返0）；ja rel32→0x6f1e3f50（共享尾声）
    jae = read(0x6F1E3DB0, 2)[1]
    check("S1f jae 目标=0x6f1e3da3 返0块", 0x6F1E3DA3, (0x6F1E3DB2 + (jae - 256)) & 0xFFFFFFFF)
    jarel = struct.unpack_from("<i", read(0x6F1E3DBA, 4), 0)[0]
    check("S1g ja 目标=0x6f1e3f50 共享尾声", 0x6F1E3F50, 0x6F1E3DBE + jarel)

    # S2 sel→getter 全映射（逐出口块首 CALL 机械提取）
    got_targets = [first_call(read, ex) for ex in jt]
    check("S2a 25 出口首 CALL 目标全表", SEL_TARGETS, got_targets)

    # S3 出口块形（15B 标准/26B 复合/17B push1/19B push1+共享尾）
    for nm in ("P_SEL0", "P_SEL4", "P_SEL10", "P_SEL22", "P_SEL24"):
        check(f"S3 {nm} @ {PIN_ADDRS[nm]:#x}", PIN_BYTES[nm],
              read(PIN_ADDRS[nm], len(PIN_BYTES[nm]) // 2).hex())

    # S4 +0x2d0 委托五件（固定尾跳目标＋列表计数据体）
    DEL_PIN = {0x6F24D560: "P_D560", 0x6F24D570: "P_D570", 0x6F24D680: "P_D680",
               0x6F24D690: "P_D690", 0x6F24D6A0: "P_D6A0"}
    for va, tgt in DELEGATE_MAP.items():
        nm = DEL_PIN[va]
        check(f"S4a {nm} 头", PIN_BYTES[nm], read(va, 12).hex())
        tgt_ok = False
        for ins in MD.disasm(read(va, 12), va):
            if ins.mnemonic == "jmp":
                tgt_ok = int(ins.op_str, 16) == tgt
        check(f"S4b {va:#x} 尾跳目标={tgt:#x}", True, tgt_ok)
    check("S4c 委托目标 0x6f22d2c0（flag&4 Σ+0x2c）", PIN_BYTES["P_T2D2C0"], read(0x6F22D2C0, 34).hex())
    check("S4d 委托目标 0x6f22d7c0（flag&8 Σ+0x2c）", PIN_BYTES["P_T2D7C0"], read(0x6F22D7C0, 34).hex())
    check("S4e 委托目标 0x6f22d7f0（flag&8 Σ+0x1c）", PIN_BYTES["P_T2D7F0"], read(0x6F22D7F0, 34).hex())

    # S5 链读族（ADD ECX,<off>＋FUN_6f039860；/10 魔数 vs raw 直返两形）
    CHAIN_PIN = {0x6F248720: "P_C720", 0x6F248740: "P_C740", 0x6F248760: "P_C760",
                 0x6F2487A0: "P_C7A0", 0x6F2487B0: "P_C7B0", 0x6F24A440: "P_A440",
                 0x6F24A480: "P_A480", 0x6F24A460: "P_A460", 0x6F24A4A0: "P_A4A0",
                 0x6F24A4B0: "P_A4B0"}
    for va, off in CHAIN_OFFS.items():
        nm = CHAIN_PIN[va]
        head = read(va, 12)
        imm = struct.unpack_from("<I", head, 2)[0]
        jmpform = head[6] == 0xE9
        check(f"S5 {nm} 头", PIN_BYTES[nm], head.hex())
        check(f"S5 {nm} 槽偏移", off, imm)
        check(f"S5 {nm} 形", "call" if va in (0x6F248720, 0x6F248740, 0x6F248760,
                                               0x6F24A440, 0x6F24A480, 0x6F24A460) else "jmp",
              "jmp" if jmpform else "call")
    check("S5 ÷10 魔数（0xcccccccd+shr3）@0x6f24872d", PIN_BYTES["P_MAGIC"],
          read(PIN_ADDRS["P_MAGIC"], 10).hex())

    # S6 基元与复合件
    check("S6a FUN_6f039860 句柄对解引读原语", PIN_BYTES["P_039860"],
          read(PIN_ADDRS["P_039860"], 15).hex())
    check("S6b FUN_6f23de10 [player+0x38] 惰建", PIN_BYTES["P_23DE10"],
          read(PIN_ADDRS["P_23DE10"], 16).hex())
    check("S6c FUN_6f1c3200 [+0x1c] 惰建 34B", PIN_BYTES["P_1C3200"],
          read(PIN_ADDRS["P_1C3200"], 34).hex())
    check("S6d FUN_6f1c3200 惰建链目标 6f1c1380", 0x6F1C1380,
          call_target_at(read, 0x6F1C3212))
    check("S6e FUN_6f1c3200 惰建链目标 6f268720", 0x6F268720,
          call_target_at(read, 0x6F1C3219))
    check("S6f FUN_6f052f30 浮点截断头", PIN_BYTES["P_052F30"],
          read(PIN_ADDRS["P_052F30"], 16).hex())
    check("S6g FUN_6f22d610 浮点惰取头", PIN_BYTES["P_22D610"],
          read(PIN_ADDRS["P_22D610"], 24).hex())
    check("S6h FUN_6f24d590 浮点 out 参委托头", PIN_BYTES["P_590"],
          read(PIN_ADDRS["P_590"], 24).hex())
    check("S6i FUN_6f24c0d0 资源总=6f248760+6f24a440", PIN_BYTES["P_C0D0"],
          read(PIN_ADDRS["P_C0D0"], 23).hex())
    check("S6j FUN_6f24d5b0 总分三和", PIN_BYTES["P_D5B0"],
          read(PIN_ADDRS["P_D5B0"], 39).hex())
    check("S6k FUN_6f248bb0 SEH 头", PIN_BYTES["P_BB0HEAD"],
          read(PIN_ADDRS["P_BB0HEAD"], 16).hex())
    check("S6l FUN_6f248bb0 arg==0 门", PIN_BYTES["P_BB0JE"],
          read(PIN_ADDRS["P_BB0JE"], 6).hex())
    check("S6m FUN_6f248bb0 ×10 站（lea×5+add）@0x6f248dbc", PIN_BYTES["P_X10"],
          read(PIN_ADDRS["P_X10"], 5).hex())
    check("S6n FUN_6f248bb0 尾 mov eax,esi", PIN_BYTES["P_BB0TAIL"],
          read(PIN_ADDRS["P_BB0TAIL"], 6).hex())

    # S7 关系谓词三兄弟（lazyobj+0x98/+0x78 槽位选）
    check("S7a FUN_6f1ccf30 全形 49B", PIN_BYTES["P_CCF30"],
          read(PIN_ADDRS["P_CCF30"], 49).hex())
    check("S7b FUN_6f1bf7e0 头 16B（形状孪生；call rel32 各址独立）", "558becff7508e8453b00008bc8e81ee6",
          read(0x6F1BF7E0, 16).hex())
    check("S7b2 FUN_6f1bf7e0 call 目标 {6f1c3330,6f23de10}", (0x6F1C3330, 0x6F23DE10),
          (call_target_at(read, 0x6F1BF7E6), call_target_at(read, 0x6F1BF7ED)))
    check("S7c FUN_6f1ccf30 lea +0x98", PIN_BYTES["P_CCF30_LEA"],
          read(PIN_ADDRS["P_CCF30_LEA"], 3).hex())
    check("S7d FUN_6f1bf7e0 lea +0x98", PIN_BYTES["P_BF7E0_LEA"],
          read(PIN_ADDRS["P_BF7E0_LEA"], 3).hex())
    check("S7e FUN_6f1ccfd0 lea +0x78", PIN_BYTES["P_CCFD0_LEA"],
          read(PIN_ADDRS["P_CCFD0_LEA"], 3).hex())
    check("S7f FUN_6f1ccf70 包装头（vt+0xec→6f1ccf30）", PIN_BYTES["P_CCF70"],
          read(PIN_ADDRS["P_CCF70"], 24).hex())

    # S8 FUN_6f373c00 seed 候选源链（[-0x20]）
    check("S8a 'lga+' 门 @0x6f373c7f", PIN_BYTES["P_LGA"],
          read(PIN_ADDRS["P_LGA"], 10).hex())
    check("S8b [+0x20]==0 门 @0x6f373c94", PIN_BYTES["P_S20"],
          read(PIN_ADDRS["P_S20"], 4).hex())
    check("S8c seed 换 CMOVNE [-0x20] @0x6f373eb6", PIN_BYTES["P_SEED"],
          read(PIN_ADDRS["P_SEED"], 8).hex())
    check("S8d FUN_6f272370 槽 +0x1a4 取", PIN_BYTES["P_F272370"],
          read(PIN_ADDRS["P_F272370"], 7).hex())
    check("S8e FUN_6f272380 槽 +0x1e0 取", PIN_BYTES["P_F272380"],
          read(PIN_ADDRS["P_F272380"], 7).hex())
    check("S8f FUN_6f1c3330 站 @0x6f373c46", 0x6F1C3330, call_target_at(read, 0x6F373C46))
    check("S8g FUN_6f651540 站 @0x6f373cde", 0x6F651540, call_target_at(read, 0x6F373CDE))
    check("S8h [-0x28] 布尔站 @0x6f373ce3", PIN_BYTES["P_S294"],
          read(PIN_ADDRS["P_S294"], 7).hex())

    # S9 FUN_6f651540 门全形
    check("S9a 门流头 @0x6f651584", PIN_BYTES["P_F651584"],
          read(PIN_ADDRS["P_F651584"], 9).hex())
    check("S9b vt+0xec 间接站 @0x6f65158e", PIN_BYTES["P_F65158E"],
          read(PIN_ADDRS["P_F65158E"], 6).hex())
    check("S9c FUN_6f1bf7e0 站 @0x6f651597", 0x6F1BF7E0, call_target_at(read, 0x6F651597))
    check("S9d 0x2000000 旗测 @0x6f6515a5", PIN_BYTES["P_F6515A5"],
          read(PIN_ADDRS["P_F6515A5"], 7).hex())
    check("S9e FUN_6f1ccfd0 站 @0x6f6515cb", 0x6F1CCFD0, call_target_at(read, 0x6F6515CB))
    check("S9f 返0尾 @0x6f6515d4", PIN_BYTES["P_F6515D4"],
          read(PIN_ADDRS["P_F6515D4"], 11).hex())
    check("S9g 返1尾 @0x6f6515df", PIN_BYTES["P_F6515DF"],
          read(PIN_ADDRS["P_F6515DF"], 14).hex())

    # S10 容器 FUN_6f3123e0（0x304 步长槽记录拆卸体；ev41-a resolve 权威）
    res41 = None
    for r in j41["results"]:
        if r["call"]["tool"] == "resolve_containing_procedure":
            res41 = norm(r)
    check("S10a resolve 0x6f312415 found", True, res41.get("found"))
    check("S10b 容器=FUN_6f3123e0", "0x6f3123e0", res41["procedure"]["address"])
    check("S10c 容器体 164B [3123e0,312483)", (164, "0x6f3123e0", "0x6f312483"),
          (res41["procedure"]["body"]["total_bytes"],
           res41["procedure"]["body"]["ranges"][0]["start"],
           res41["procedure"]["body"]["ranges"][0]["end"]))
    check("S10d 0x304 步长＋rec+0x300 门 @0x6f3123f3", PIN_BYTES["P_F3123F3"],
          read(PIN_ADDRS["P_F3123F3"], 23).hex())
    check("S10e FUN_6f30db70 dump 站 @0x6f312415", 0x6F30DB70,
          call_target_at(read, 0x6F312415))
    check("S10f 0x6f950d90 双 push @0x6f31242d", PIN_BYTES["P_950D90"],
          read(PIN_ADDRS["P_950D90"], 10).hex())
    check("S10g rec+0x2fc/0x300/0x304 三清零 @0x6f312455", PIN_BYTES["P_F312455"],
          read(PIN_ADDRS["P_F312455"], 30).hex())
    check("S10h FUN_6f1205ce 站 @0x6f312450", 0x6F1205CE, call_target_at(read, 0x6F312450))

    # S11 姊妹 FUN_6f3122c0（回扫候选被权威纠正为邻座姊妹体）
    check("S11a FUN_6f3122c0 头（this+0x210 缓冲）", PIN_BYTES["P_3122C0HEAD"],
          read(PIN_ADDRS["P_3122C0HEAD"], 16).hex())
    j41_3122c0 = None
    for r in j41["results"]:
        nr = norm(r)
        if r["call"]["tool"] == "procedure_pseudo_code" and \
                r["call"]["args"].get("procedure") == "FUN_6f3122c0":
            pc = nr.get("pseudocode") if isinstance(nr, dict) else nr
            if isinstance(pc, list):
                pc = "\n".join(map(str, pc))
            j41_3122c0 = pc
    check("S11b 姊妹体伪码含 GAME_STATE 门 0x278", True,
          bool(j41_3122c0) and "0x278" in j41_3122c0)
    check("S11c 姊妹体伪码含 this+0xad8 文本域", True,
          bool(j41_3122c0) and "0xad8" in j41_3122c0)

    # S12 ev24 raw join：FUN_6f29d8c0 十状态 SetText 面
    pc29 = None
    info29 = None
    for r in load_raw(RAW_24A)["results"]:
        a = r["call"]["args"]
        proc = str(a.get("procedure", a.get("address", "")))
        if "6f29d8c0" in proc.lower():
            nr = norm(r)
            if r["call"]["tool"] == "procedure_pseudo_code":
                pc29 = nr.get("pseudocode") if isinstance(nr, dict) else nr
                if isinstance(pc29, list):
                    pc29 = "\n".join(map(str, pc29))
            if r["call"]["tool"] == "procedure_info":
                info29 = nr
    check("S12a 伪码在库", True, pc29 is not None)
    check("S12b 体 3280B [0x6f29d8c0,0x6f29e58f)", (3280, "0x6f29d8c0", "0x6f29e58f"),
          (info29["body"]["total_bytes"], info29["body"]["ranges"][0]["start"],
           info29["body"]["ranges"][0]["end"]))
    for key, want in EV29D8C0_COUNTS.items():
        check(f"S12c 计数 {key}", want, pc29.count(key))
    check("S12d case 臂 1..7（无 8）", (1, 1, 0),
          (pc29.count("case 1:"), pc29.count("case 7:"), pc29.count("case 8:")))

    # S13 common.j playerscore 25 常量
    src, size, got = commonj_player_score()
    check("S13a 源=War3Patch.mpq", "War3Patch.mpq", src)
    check("S13b common.j 166690B", 166690, size)
    check("S13c 25 常量名表", SEL_NAMES, [got.get(i) for i in range(25)])

    # 摘要
    npass = sum(1 for _, ok, _ in _results if ok)
    nfail = len(_results) - npass
    raw41_sha = hashlib.sha256(
        open(os.path.join(ROOT, "evidence", "raw", RAW_41A), "rb").read()).hexdigest()
    lines = []
    lines.append(f"probe_wsim_ev28_static.py R307")
    lines.append(f"checks={len(_results)} pass={npass} fail={nfail}")
    lines.append(f"dll_sha256={DLL_SHA}")
    lines.append(f"raw_a={RAW_41A} sha256={raw41_sha}")
    lines.append(f"raw_b={RAW_24A}")
    body = "\n".join(lines) + "\n"
    for name, ok, extra in _results:
        body += (f"{'PASS' if ok else 'FAIL'} {name}\n" if ok
                 else f"FAIL {name} | {extra}\n")
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    body += f"assert_digest_sha256={digest}\n"
    if "--write" in sys.argv:
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(body)
        print(f"written {SUMMARY} checks={len(_results)} pass={npass} fail={nfail}")
    else:
        print(body, end="")
    if "--check" in sys.argv:
        want = open(SUMMARY, "rb").read()
        gotb = body.encode("utf-8")
        same = hashlib.sha256(want).hexdigest() == hashlib.sha256(gotb).hexdigest()
        print("CHECK", "SAME-HASH" if same else "MISMATCH")
        return 0 if same and nfail == 0 else 1
    return 0 if nfail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
