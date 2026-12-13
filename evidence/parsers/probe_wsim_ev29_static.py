#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_wsim_ev29_static.py — WSIM-EV29 对局线沿留续取证窗 R310 静态探针

断言机械取自：
  - 本窗 3 job raw（evidence/raw/out-20261213100900-ev29-a-scorefollow-4ka5.json 22 调用 /
    out-20261213101556-ev29-b-2d0owners-mk6x.json 8 调用 /
    out-20261213101747-ev29-c-2d0init-sjtt.json 5 调用，全零 isError）
  - 在库 raw join（ev41-a：FUN_6f248bb0 伪码两臂汇流面）
  - 零桥 PE 直读＋capstone（字节钉/rel32 解码/+0x2d0 写方普查/RTTI 全链/串 tag）
  - 语料抽取（War3Patch.mpq scripts\\common.j 166690B：ConvertAllianceType 10 常量表）
  - 目标 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a

用法：
  python -I evidence/parsers/probe_wsim_ev29_static.py            # 自检
  python -I evidence/parsers/probe_wsim_ev29_static.py --write    # 落摘要
  python -I evidence/parsers/probe_wsim_ev29_static.py --check    # 对摘要核哈希
"""
import hashlib
import importlib.util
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
RAW_A = "out-20261213100900-ev29-a-scorefollow-4ka5.json"
RAW_B = "out-20261213101556-ev29-b-2d0owners-mk6x.json"
RAW_C = "out-20261213101747-ev29-c-2d0init-sjtt.json"
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "ev29-20261213.txt")
INST = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")

# 零桥字节钉（pins_extract.py 机械生成；键名=站名）
PIN_BYTES = {
    'BB0_DE30': '8d45d050e84352ffff8b45d4',
    'BB0_669D10': '85c97407e80111420003',
    'BB0_TYPEFREE': '8b45d885c00f84730100006a006afe683828b86f50e8',
    'BB0_JMPX10': 'e95f010000',
    'BB0_EARLY0': '33c08b4df464890d00000000595f5e8be55dc2',
    'BB0_RET': 'c20400',
    'BB0_SSEHEAD': '83fe080f829b0000008b89ec',
    'BB0_TAILHEAD': 'c745e800000000c745e4000000003bd6',
    'E5A_FOREIGN': '8bc68b4df464',
    'F3E0_HEAD': '558bec6aff6888698c6f64a100000000',
    'F770_HEAD': '558bec83ec30a174a7b66f33c58945fc',
    'F770_SETPRI': 'ba01000000837d10026a010f94c183c8ff2bc18d',
    'F770_RCSWAP': '8b0b3bce741a85c97409ff490475048b',
    'F770_RET': 'c20c00',
    'DE10_FULL': '83793800568d7138750d6a006a006a008bcee8491900008b065ec3',
    'X669D10_FULL': '8b81f001000085c07501c38b808c000000c3',
    'X667A20_FULL': '8b81f001000085c0740a8d486ce82e1e9dff40c3',
    '6AD460_FULL': '568bf1e8283dfeff568bc8e890c2fdff5ec3',
    '3F8140_FULL': 'b875656e41c3',
    '3F7F00_FULL': 'b86c6c6141c3',
    '691190_HEAD': 'b90d000000e816de9bff',
    '691190_VT': 'b90ce6a46f',
    'C2D0_PUSHSTR': '6a006a3d682c2c976f6a64c787cc0200',
    'C2D0_CALLALLOC': 'e8df7beeff',
    'C2D0_STORE': '8987d0020000',
    'C13A0_VT1': '8d4f04c7074010976f',
    'C13A0_VT2': '8d4f2cc747041810976f',
    'DE30_HEAD': '558bec6aff6859698c6f64a100000000',
    'DE30_AGL': '81780c6c67612b0f94c1',
    'DE30_BYTE33': '8b4730c1e81883c0bf83f819',
    'DE30_SCORE': '69f0a0860100',
    'DE30_X10': '8d348003f6',
    'BB0HEAD_EV28': '558bec6aff68f8868c6f64a100000000',
    'X10_EV28': '8d04bf03c0',
    'CCF30_LEA_EV28': '8d8898',
    'CCFD0_LEA_EV28': '8d4878',
    'BF7E0_LEA_EV28': '8d8898',
}
PIN_ADDRS = {
    'BB0_DE30': 0x6F248BE4, 'BB0_669D10': 0x6F248C06, 'BB0_TYPEFREE': 0x6F248C3E,
    'BB0_JMPX10': 0x6F248C58, 'BB0_EARLY0': 0x6F248C7F, 'BB0_RET': 0x6F248DD1,
    'BB0_SSEHEAD': 0x6F248C9E, 'BB0_TAILHEAD': 0x6F248D42, 'E5A_FOREIGN': 0x6F248E5A,
    'F3E0_HEAD': 0x6F23E390, 'F770_HEAD': 0x6F23F770, 'F770_SETPRI': 0x6F23F7A5,
    'F770_RCSWAP': 0x6F23F7EB, 'F770_RET': 0x6F23F81D, 'DE10_FULL': 0x6F23DE10,
    'X669D10_FULL': 0x6F669D10, 'X667A20_FULL': 0x6F667A20, '6AD460_FULL': 0x6F6AD460,
    '3F8140_FULL': 0x6F3F8140, '3F7F00_FULL': 0x6F3F7F00,
    '691190_HEAD': 0x6F691190, '691190_VT': 0x6F6911B4,
    'C2D0_PUSHSTR': 0x6F238A2F, 'C2D0_CALLALLOC': 0x6F238A44, 'C2D0_STORE': 0x6F238A62,
    'C13A0_VT1': 0x6F2013A4, 'C13A0_VT2': 0x6F2013B2, 'DE30_HEAD': 0x6F23DE30,
    'DE30_AGL': 0x6F23DF39, 'DE30_BYTE33': 0x6F23DF54, 'DE30_SCORE': 0x6F23DF7D,
    'DE30_X10': 0x6F23DF8E,
    'BB0HEAD_EV28': 0x6F248BB0, 'X10_EV28': 0x6F248DBC,
    'CCF30_LEA_EV28': 0x6F1CCF42, 'CCFD0_LEA_EV28': 0x6F1CCFE2, 'BF7E0_LEA_EV28': 0x6F1BF7F2,
}
# RTTI/串常量（零桥 dword/字节读）
RTTI = {
    'COL1_VTSLOT': (0x6F97103C, 0x6FA763BC),   # u32(主vt-4)=COL
    'TD1_PTR': (0x6FA763C8, 0x6FB83F74),       # u32(COL+12)=TD
    'COL2_VTSLOT': (0x6F971014, 0x6FA77ACC),
    'TD2_PTR': (0x6FA77AD8, 0x6FB84948),
}
STRS = {
    'STR_CPP': (0x6F972C2C, b'CPlayerWar3.cpp'),
    'TAG_CAGENTPTR': (0x6FB82838, b'.?AV?$CAgentPtr@VCUnit@@@@'),
    'TAG_HEROEVAL': (0x6FB854E4, b'.?AUHeroEval@@'),
    'TAG_BESTHERO': (0x6FB84D50, b'.?AUBestHeroData@@'),
    'TD_CTECHTREE': (0x6FB83F7C, b'.?AVCTechTree@@'),
    'TD_TALLOC': (0x6FB84950, b'.?AV?$TAllocatorHashTable@UTTechTreeReg@@VHASHKEY_4CC@@$0IA@@@'),
    'STR_UPGDATA': (0x6FA4E60C, b'Units\\UpgradeData'),
}
# +0x2d0 写方普查期望（本窗零桥 capstone 全 .text 线性扫）
C2D0_EXPECT = [(0x6F238A62, 'mov dword ptr [edi + 0x2d0], eax', '8987d0020000'),
               (0x6F70C328, 'mov dword ptr [ebx + 0x2d0], 0', 'c783d002000000000000')]
# common.j alliancetype 10 常量（本窗抽取；slot=域根+0x38+type·0x10 换算基）
ALLIANCE_NAMES = {
    0: 'ALLIANCE_PASSIVE', 1: 'ALLIANCE_HELP_REQUEST', 2: 'ALLIANCE_HELP_RESPONSE',
    3: 'ALLIANCE_SHARED_XP', 4: 'ALLIANCE_SHARED_SPELLS', 5: 'ALLIANCE_SHARED_VISION',
    6: 'ALLIANCE_SHARED_CONTROL', 7: 'ALLIANCE_SHARED_ADVANCED_CONTROL',
    8: 'ALLIANCE_RESCUABLE', 9: 'ALLIANCE_SHARED_VISION_FORCED',
}
SLOT_TYPE = {0x38: 0, 0x78: 4, 0x88: 5, 0x98: 6}  # (off-0x38)/0x10（e0245 GetPlayerAlliance 域根式）

_results = []


def check(name, want, got):
    ok = want == got
    _results.append((name, ok, want if ok else f"want={want} got={got}"))
    return ok


def load_raw(name):
    return json.load(open(os.path.join(ROOT, "evidence", "raw", name), encoding="utf-8"))


def raw_errs(j):
    n, errs = 0, []
    for r in j["results"]:
        n += 1
        res = r.get("result", {})
        if isinstance(res, dict) and res.get("isError"):
            errs.append(r.get("call", {}).get("tool"))
    return n, errs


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


def u32(read, va):
    return struct.unpack("<I", read(va, 4))[0]


def call_target(read, va):
    """e8 rel32 @va → 绝对目标"""
    b = read(va, 5)
    assert b[0] == 0xE8, b.hex()
    rel = struct.unpack("<i", b[1:5])[0]
    return va + 5 + rel


MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
MD.detail = True


def scan_2d0(read, imgbase):
    """全 .text 线性扫 mov [reg+0x2d0], imm/reg32 写站"""
    e = struct.unpack_from("<I", open(DLL, "rb").read(0x400), 0x3C)[0]
    nsec = struct.unpack_from("<H", open(DLL, "rb").read(0x400), e + 6)[0]
    opt = struct.unpack_from("<H", open(DLL, "rb").read(0x400), e + 20)[0]
    data = open(DLL, "rb").read()
    sec0 = e + 24 + opt
    for i in range(nsec):
        off = sec0 + i * 40
        nm = data[off:off + 8].rstrip(b"\x00")
        if nm == b".text":
            vsize, va, rsize, rraw = struct.unpack_from("<IIII", data, off + 8)
            tva, tsize = imgbase + va, min(vsize, rsize)
            tsec = (va, vsize, rraw, rsize)
    def tread(va, n):
        rva = va - imgbase
        sva, vs, rraw, rs = tsec
        if sva <= rva < sva + max(vs, rs):
            o = rraw + (rva - sva)
            return data[o:o + n]
        return b""
    code = tread(tva, tsize)
    hits = []
    pos = 0
    CH = 0x100000
    while pos < tsize:
        span = min(CH, tsize - pos)
        for ins in MD.disasm(code[pos:pos + span], tva + pos):
            if ins.mnemonic != "mov":
                continue
            ops = ins.operands
            if len(ops) == 2 and ops[0].type == capstone.x86.X86_OP_MEM and \
               ops[1].type in (capstone.x86.X86_OP_IMM, capstone.x86.X86_OP_REG):
                m = ops[0].mem
                if m.base != 0 and m.index == 0 and m.disp == 0x2D0:
                    hits.append((ins.address, ins.mnemonic + " " + ins.op_str, ins.bytes.hex()))
        pos += span
    return hits


def commonj_alliance():
    """War3Patch.mpq 覆盖序抽 scripts\\common.j ConvertAllianceType 表（EV28 S13 同通道）"""
    _spec = importlib.util.spec_from_file_location(
        "dmg_commonj", os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                    "parallel-ev-damage-20261116_commonj.py"))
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
            if b"ConvertAllianceType(" in line and b"ALLIANCE_" in line:
                nm = b"ALLIANCE_" + line.split(b"ALLIANCE_")[1].split(b" ")[0]
                val = int(line.split(b"ConvertAllianceType(")[1].split(b")")[0])
                got[val] = nm.rstrip(b"=").strip().decode()
        return mpq, len(data), got
    return None, None, None


def main():
    data, read, imgbase = pe_init()

    # S0 完整性
    for nm, fn in [("S0b ev29-a", RAW_A), ("S0c ev29-b", RAW_B), ("S0d ev29-c", RAW_C)]:
        p = os.path.join(ROOT, "evidence", "raw", fn)
        check(nm + " 存在", True, os.path.isfile(p))
    ja, jb, jc = load_raw(RAW_A), load_raw(RAW_B), load_raw(RAW_C)

    # S1 ev29-a raw 面
    na, errs_a = raw_errs(ja)
    check("S1a ev29-a 调用数", 22, na)
    check("S1b ev29-a 零 isError", [], errs_a)
    r_a = {tuple(r["call"]["args"].items()): norm(r) for r in ja["results"]
           if r["call"]["tool"] == "procedure_info"}

    def info_range(j, proc):
        for r in j["results"]:
            if r["call"]["tool"] == "procedure_info" and \
               r["call"]["args"].get("procedure") == proc:
                nr = norm(r)
                rng = nr["body"]["ranges"]
                return (rng[0]["start"], rng[-1]["end"], nr["length"], len(rng))
        return None

    # S2 FUN_6f248bb0 两臂汇流定谳
    rg = info_range(ja, "FUN_6f248bb0")
    check("S2a 体区间", ("0x6f248bb0", "0x6f248dd3", 548, 1), rg)
    check("S2b arg 分派站", PIN_BYTES['BB0HEAD_EV28'], read(0x6F248BB0, 16).hex())
    check("S2c arg 门", '397d087479', read(0x6F248BDF, 5).hex())
    check("S2d 汇流 jmp@0x6f248c58", PIN_BYTES['BB0_JMPX10'], read(0x6F248C58, 5).hex())
    check("S2e jmp 目标=×10 站", 0x6F248DBC,
          0x6F248C58 + 5 + struct.unpack("<i", bytes.fromhex('5f010000'))[0])
    check("S2f ×10 站（EV28 P_X10 join）", PIN_BYTES['X10_EV28'], read(0x6F248DBC, 5).hex())
    check("S2g 早退 0 站（不过 ×10）", PIN_BYTES['BB0_EARLY0'], read(0x6F248C7F, 19).hex())
    check("S2h 体尾 RET 0x4", PIN_BYTES['BB0_RET'], read(0x6F248DD1, 3).hex())
    check("S2i FUN_6f23de30 调用", 0x6F23DE30, call_target(read, 0x6F248BE8))
    check("S2j FUN_6f669d10 调用（arg!=0 臂 Σ）", 0x6F669D10, call_target(read, 0x6F248C0A))
    check("S2k typed-free tag push", '683828b86f', read(0x6F248C4D, 5).hex())
    check("S2l FUN_6f23e390 惰建调用", 0x6F23E390, call_target(read, 0x6F248C6A))
    check("S2m SSE 主环头（8 列向量化）", PIN_BYTES['BB0_SSEHEAD'], read(0x6F248C9E, 12).hex())
    check("S2n 尾环头（2 列）", PIN_BYTES['BB0_TAILHEAD'], read(0x6F248D42, 16).hex())
    # 勘正：EV28「arg!=0 臂尾直返@0x6f248e5a」站超体界
    e5a = 0x6F248E5A
    check("S2o 0x6f248e5a 字节存（他体字节）", PIN_BYTES['E5A_FOREIGN'], read(e5a, 6).hex())
    check("S2p 0x6f248e5a ≥ 体尾 0x6f248dd3＝站超体界", True, e5a >= 0x6F248DD3)

    # S3 FUN_6f23de30 快照构造体
    check("S3a 体区间", ("0x6f23de30", "0x6f23e184", 853, 1), info_range(ja, "FUN_6f23de30"))
    check("S3b 头钉", PIN_BYTES['DE30_HEAD'], read(0x6F23DE30, 16).hex())
    check("S3c 'agl' 门", PIN_BYTES['DE30_AGL'], read(0x6F23DF39, 10).hex())
    check("S3d byte33 'A'..'Z' 门", PIN_BYTES['DE30_BYTE33'], read(0x6F23DF54, 12).hex())
    check("S3e ×100000 站", PIN_BYTES['DE30_SCORE'], read(0x6F23DF7D, 6).hex())
    check("S3f ×10 站", PIN_BYTES['DE30_X10'], read(0x6F23DF8E, 5).hex())
    for nm, va, tgt in [("S3g lvl 调用", 0x6F23DF76, 0x6F667A20),
                        ("S3h xp 调用", 0x6F23DF83, 0x6F669D10),
                        ("S3i Str 调用", 0x6F23DF93, 0x6F668FF0),
                        ("S3j Int 调用", 0x6F23DF9E, 0x6F6677F0),
                        ("S3k Agi 调用", 0x6F23DFA9, 0x6F666A70)]:
        check(nm, tgt, call_target(read, va))
    check("S3l HeroEval tag push", '68e454b86f', read(0x6F23E12A, 5).hex())
    check("S3m HeroEval tag 串", STRS['TAG_HEROEVAL'][1],
          read(STRS['TAG_HEROEVAL'][0], 20).split(b"\x00")[0])

    # S4 FUN_6f23e390 BestHeroData cache 构建体
    check("S4a 体区间（非连续三段）", ("0x6f23e390", "0x6f23e560", 454, 3),
          info_range(ja, "FUN_6f23e390"))
    check("S4b 头钉", PIN_BYTES['F3E0_HEAD'], read(0x6F23E390, 16).hex())
    check("S4c FUN_6f23de30 调用", 0x6F23DE30, call_target(read, 0x6F23E3C1))
    check("S4d [+0x2e8] 读", '8b86e8020000', read(0x6F23E3C6, 6).hex())
    check("S4e [+0x2ec] 读", '8bb6ec020000', read(0x6F23E403, 6).hex())
    check("S4f 重建比较 lvl 调用", 0x6F667A20, call_target(read, 0x6F23E411))
    check("S4g 重建比较 xp 调用", 0x6F669D10, call_target(read, 0x6F23E428))
    check("S4h 填表 lvl 调用", 0x6F667A20, call_target(read, 0x6F23E4DD))
    check("S4i 填表 xp 调用", 0x6F669D10, call_target(read, 0x6F23E4F0))
    check("S4j BestHeroData tag push+free", '68504db86f' , read(0x6F23E470, 5).hex())
    check("S4k free=FUN_6f1205ce（Storm!#403 join）", 0x6F1205CE, call_target(read, 0x6F23E476))
    check("S4l realloc FUN_6f24b1b0", 0x6F24B1B0, call_target(read, 0x6F23E494))
    check("S4m memset FUN_6f7716ba", 0x6F7716BA, call_target(read, 0x6F23E4AB))
    check("S4n BestHeroData tag 串", STRS['TAG_BESTHERO'][1],
          read(STRS['TAG_BESTHERO'][0], 24).split(b"\x00")[0])

    # S5 XP/level getter 形闭
    check("S5a FUN_6f669d10 18B 全体", PIN_BYTES['X669D10_FULL'], read(0x6F669D10, 18).hex())
    check("S5b FUN_6f667a20 头 20B", PIN_BYTES['X667A20_FULL'], read(0x6F667A20, 20).hex())
    check("S5c FUN_6f667a20 内调 FUN_6f039860", 0x6F039860, call_target(read, 0x6F667A2D))

    # S6 FUN_6f6ad460 浮点键惰取链
    check("S6a 18B shim 全体", PIN_BYTES['6AD460_FULL'], read(0x6F6AD460, 18).hex())
    check("S6b 容器源 FUN_6f691190", 0x6F691190, call_target(read, 0x6F6AD463))
    check("S6c 键查 FUN_6f689700", 0x6F689700, call_target(read, 0x6F6AD46B))
    check("S6d 管理器 id 0xd 头", PIN_BYTES['691190_HEAD'], read(0x6F691190, 10).hex())
    check("S6e Units\\UpgradeData 常量传参", PIN_BYTES['691190_VT'], read(0x6F6911B4, 5).hex())
    check("S6f Units\\UpgradeData 串", STRS['STR_UPGDATA'][1],
          read(STRS['STR_UPGDATA'][0], 18).split(b"\x00")[0])

    # S7 'Aneu'/'Aall' 常量键发生器
    check("S7a FUN_6f3f8140 6B 全体", PIN_BYTES['3F8140_FULL'], read(0x6F3F8140, 6).hex())
    check("S7b FUN_6f3f7f00 6B 全体", PIN_BYTES['3F7F00_FULL'], read(0x6F3F7F00, 6).hex())
    check("S7c imm 'Aneu' BE", 'Aneu',
          struct.pack("<I", 0x416E6575)[::-1].decode())
    check("S7d imm 'Aall' BE", 'Aall',
          struct.pack("<I", 0x41616C6C)[::-1].decode())
    check("S7e 体界 [0x6f3f8140,0x6f3f8145)", ("0x6f3f8140", "0x6f3f8145", 6, 1),
          info_range(ja, "FUN_6f3f8140"))
    check("S7f 体界 [0x6f3f7f00,0x6f3f7f05)", ("0x6f3f7f00", "0x6f3f7f05", 6, 1),
          info_range(ja, "FUN_6f3f7f00"))

    # S8 FUN_6f23de10 / FUN_6f23f770 全形
    check("S8a FUN_6f23de10 27B 全体", PIN_BYTES['DE10_FULL'], read(0x6F23DE10, 27).hex())
    check("S8b 惰建调用 FUN_6f23f770", 0x6F23F770, call_target(read, 0x6F23DE22))
    check("S8c FUN_6f23de10 尾零弹栈 RET", '8b065ec3', read(0x6F23DE27, 4).hex())
    check("S8d FUN_6f23f770 体区间 176B", ("0x6f23f770", "0x6f23f81f", 176, 1),
          info_range(ja, "FUN_6f23f770"))
    check("S8e 头钉（cookie join）", PIN_BYTES['F770_HEAD'], read(0x6F23F770, 16).hex())
    check("S8f priority SETZ 形", PIN_BYTES['F770_SETPRI'], read(0x6F23F7A5, 20).hex())
    check("S8g RC 换持", PIN_BYTES['F770_RCSWAP'], read(0x6F23F7EB, 16).hex())
    check("S8h RET 0xc", PIN_BYTES['F770_RET'], read(0x6F23F81D, 3).hex())

    # S9 +0x2d0 写方普查（全 .text 线性扫）
    hits = scan_2d0(read, imgbase)
    check("S9a 写站恰 2", len(C2D0_EXPECT), len(hits))
    for i, (va, txt, bs) in enumerate(C2D0_EXPECT):
        if i < len(hits):
            check(f"S9b 站{i} 地址", va, hits[i][0])
            check(f"S9c 站{i} 形", (txt, bs), (hits[i][1], hits[i][2]))
    check("S9d CPlayerWar3 串", STRS['STR_CPP'][1],
          read(STRS['STR_CPP'][0], 16).split(b"\x00")[0])
    check("S9e 构造站 push 串", PIN_BYTES['C2D0_PUSHSTR'], read(0x6F238A2F, 16).hex())
    check("S9f Storm!#401 alloc 调用", 0x6F120628, call_target(read, 0x6F238A44))
    check("S9g [edi+0x2d0] 存站", PIN_BYTES['C2D0_STORE'], read(0x6F238A62, 6).hex())
    check("S9h FUN_6f2013a0 主 vt 写", PIN_BYTES['C13A0_VT1'], read(0x6F2013A4, 9).hex())
    check("S9i 次基 vt 写 @+4", PIN_BYTES['C13A0_VT2'], read(0x6F2013B2, 10).hex())
    nc, errs_c = raw_errs(jc)
    check("S9j ev29-c 调用数", 5, nc)
    # FUN_6f120628 info/asm 拒＝FF 25 导入桩非函数体（EV18 thunk 拒绝先例；e0053 事实⑧ Storm!#401 join）
    rej = []
    for r in jc["results"]:
        res = r.get("result", {})
        if isinstance(res, dict) and res.get("isError"):
            rej.append((r["call"]["tool"], r["call"]["args"].get("procedure")))
    check("S9j ev29-c 拒面恰=FUN_6f120628 两调（导入桩）",
          [("procedure_info", "FUN_6f120628"), ("procedure_assembly", "FUN_6f120628")], rej)
    callers = None
    for r in jc["results"]:
        if r["call"]["tool"] == "procedure_callers":
            callers = norm(r)
    got_callers = json.loads(callers) if isinstance(callers, str) else callers
    check("S9k ctor callers 恰 2（e0340 增补四工厂对 join）",
          ["0x6f246760", "0x6f247b90"], got_callers)

    # S10 CTechTree RTTI 全链
    for nm, (va, want) in RTTI.items():
        check(f"S10 {nm}", want, u32(read, va))
    for nm, (va, want) in STRS.items():
        if nm.startswith("TD_"):
            check(f"S10 {nm} 串", want, read(va, len(want) + 8).split(b"\x00")[0])

    # S11 ev29-b resolve 面
    nb, errs_b = raw_errs(jb)
    check("S11a ev29-b 零 isError", [], errs_b)
    res_b = {}
    for r in jb["results"]:
        if r["call"]["tool"] == "resolve_containing_procedure":
            res_b[r["call"]["args"]["address"]] = norm(r)
    r1 = res_b.get("0x6f238a62")
    r1 = json.loads(r1) if isinstance(r1, str) else r1
    check("S11b 0x6f238a62∈FUN_6f2387b0", "FUN_6f2387b0", r1["procedure"]["name"])
    check("S11c 6f2387b0 区间", ("0x6f2387b0", "0x6f238bb0"),
          (r1["procedure"]["body"]["ranges"][0]["start"],
           r1["procedure"]["body"]["ranges"][-1]["end"]))
    r2 = res_b.get("0x6f70c328")
    r2 = json.loads(r2) if isinstance(r2, str) else r2
    check("S11d 0x6f70c328∈FUN_6f70be00（异带同偏移）", "FUN_6f70be00", r2["procedure"]["name"])

    # S12 谓词双槽 EV28 钉 join＋alliancetype 归类
    check("S12a FUN_6f1ccf30→+0x98 LEA", PIN_BYTES['CCF30_LEA_EV28'], read(0x6F1CCF42, 3).hex())
    check("S12b FUN_6f1ccfd0→+0x78 LEA", PIN_BYTES['CCFD0_LEA_EV28'], read(0x6F1CCFE2, 3).hex())
    check("S12c FUN_6f1bf7e0→+0x98 LEA", PIN_BYTES['BF7E0_LEA_EV28'], read(0x6F1BF7F2, 3).hex())
    mpq, size, got = commonj_alliance()
    check("S12d 源=War3Patch.mpq", "War3Patch.mpq", mpq)
    check("S12e common.j 166690B", 166690, size)
    check("S12f ConvertAllianceType 10 常量", ALLIANCE_NAMES, got)
    for off, tp in SLOT_TYPE.items():
        check(f"S12g slot(off={off:#x}) type={tp}", tp, (off - 0x38) // 0x10)
    check("S12h +0x78 槽=SHARED_SPELLS", 'ALLIANCE_SHARED_SPELLS', got[4])
    check("S12i +0x98 槽=SHARED_CONTROL", 'ALLIANCE_SHARED_CONTROL', got[6])
    check("S12j +0x38 槽=PASSIVE（IsUnitAlly e0318 join）", 'ALLIANCE_PASSIVE', got[0])
    check("S12k type5=SHARED_VISION（e0245 {5,9} join）", 'ALLIANCE_SHARED_VISION', got[5])
    check("S12k2 type9=SHARED_VISION_FORCED", 'ALLIANCE_SHARED_VISION_FORCED', got[9])

    # 汇总
    total = len(_results)
    fails = [r for r in _results if not r[1]]
    lines = []
    lines.append("WSIM-EV29 静态探针（R310 对局线沿留续取证窗）——目标 Game.dll sha256=" + DLL_SHA)
    lines.append("")
    lines.append(f"## 汇总：{total - len(fails)}/{total} PASS")
    for nm, ok, detail in _results:
        lines.append(("PASS" if ok else "FAIL") + " " + nm + ("" if ok else " | " + str(detail)))
    lines.append("")
    lines.append("raw 依赖：evidence/raw/{%s,%s,%s}" % (RAW_A, RAW_B, RAW_C))
    lines.append("探针自身 sha256：见 --check。")
    body = "\n".join(lines) + "\n"
    digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    if "--write" in sys.argv:
        open(SUMMARY, "w", encoding="utf-8", newline="\n").write(body)
        print(f"--write 落 {SUMMARY} sha256={digest}")
    else:
        print(f"{total - len(fails)}/{total} PASS sha256(body)={digest}")
    if fails:
        for nm, _, detail in fails:
            print("FAIL:", nm, detail)
        sys.exit(1)
    if "--check" in sys.argv:
        old = open(SUMMARY, encoding="utf-8").read()
        d2 = hashlib.sha256(old.encode("utf-8")).hexdigest()
        print("--check 摘要 sha256=" + d2 + (" 同" if d2 == digest else " 异"))
        if d2 != digest:
            sys.exit(1)


if __name__ == "__main__":
    main()
