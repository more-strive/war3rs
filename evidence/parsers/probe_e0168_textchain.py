# -*- coding: utf-8 -*-
"""probe_e0168_textchain.py v1 — E-0168 F-TEXT UI 文本链残项探针（零桥 + 共享桥 raw 断言）。

刀面（e0111 未决静态子集）：
  E1  0x1dd UseString 处理器/消费面（Layer 块 case 分支 + 层字符串数组 + scope 查找语义
      + 装配期消费者 FUN_6f0961f0 逐层遍历）；
  E2  |c 首对 alpha 本层强制 0xff 后是否另有层重放——汇编级核取
      （FUN_6f0d8780 PUSH 0xff / FUN_6f0da870 发射层 [edi+0x2f] 字节覆写 / 11 调用点
      颜色出参全清点：仅发射循环 + FUN_6f0cef10 传活指针，其余全 0）；
  E3  引擎位 1（源旗标位 0x4，八名表无名）语义名 = 顶点终化延迟位
      （FUN_6f0d7e30 尾 TEST [&0x70],1 → FUN_6f0d6650 原点施加 + &0x80 斜体切变钩；
      FUN_6f0cea80 |=1 即终化包装；0x87 带三体 flags=0 直调后立即终化）；
  E4  % 动词逐屏 caller：FUN_6f060bd0 唯一代码 caller=语句派发 + APPLY 虚槽
      vtable 归属（零桥 RTTI）+ 直调 caller 体 + census 逐档 Text/MenuItem 域引用
      × % 动词键交叉（静态引用面）+ 根帧名→24 屏描述符标题映射；
  E5  CTextFrame 创建路径：FUN_6f0a9560 = Ordinal_401(0x240,"CTextFrame.cpp",0x1bc)
      分配 + ctor FUN_6f0a9000；E8 caller 全普查。

方法：
  零桥 A  Game.dll 本地 PE 直读（RTTI COL/TD vtable 归属、.text 立即数/E8 普查、体字节）。
  零桥 B  在库 raw 伪码/汇编标记断言（本刀 e0168a-f + 复用 e85a/e0111ri/rj/rh/e109f）。
  零桥 C  war3.mpq 66 档语料复扫（复用 probe_e0042_uidref.Mpq/strip_block_comments，
          口径同 probe_e0111_text_census v1）。

输出 evidence/summaries/e0168-textchain.txt（确定性：无时间戳、全排序，双跑同 SHA-256）。
运行：python -I evidence/parsers/probe_e0168_textchain.py   （仓库根；语料另需安装根）
"""
import collections
import glob
import hashlib
import json
import os
import re
import struct
import sys

BASE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = os.path.join(BASE, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
INSTALL = os.path.join(BASE, "testdata", "WarcraftIIIFrozenThrone")
SUMMARY = os.path.join(BASE, "evidence", "summaries", "e0168-textchain.txt")
RAW = os.path.join(BASE, "evidence", "raw")
PARSER_DIR = os.path.join(BASE, "evidence", "parsers")

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 本刀 7 raw（spool 原名不改）与整文件 sha256 前 12
NEW_RAWS = {
    "out-20261112015102-e0168a-usestring-87o7.json": "0cab16caac85",
    "out-20261112015109-e0168b-alphaasm-llze.json": "b05c2af066ae",
    "out-20261112015114-e0168c-callers-d3rk.json": "9522ccaf7198",
    "out-20261112015649-e0168d-followup-jnup.json": "29f19430d76e",
    "out-20261112015933-e0168e-flagsrc-xet3.json": "e1522c4e5b07",
    "out-20261112020119-e0168f-measure-90wu.json": "e0fea7d5e6e2",
    "out-20261112020756-e0168g-walker-ekvl.json": "c2670e695560",
}

# APPLY 分发表（本刀定名：非类 vtable，帧类型索引函数表）
APPLY_TABLE = 0x6F95A4A0
APPLY_TABLE_LEN = 27
APPLY_SLOTS = {6: 0x6F092FD0, 10: 0x6F0937D0, 21: 0x6F0945A0}
WALKER_VA = 0x6F095A50

TEXT_START = 0x6F001000
TEXT_OFF = 0x400
TEXT_SIZE = 0x94CE9A

# 24 屏描述符标题（E-0008c 屏幕描述符表 @0x6fb69040，零桥复读断言）
SCREEN_TITLES = [
    "Title", "Loading", "MainMenuFrame", "OptionsMenu", "SinglePlayerMenu",
    "Skirmish", "CustomCampaignMenu", "CampaignMenu", "LocalMultiplayerJoin",
    "LocalMultiplayerCreate", "LocalMultiplayerLoad", "GameChatroom",
    "ScoreScreenFrame", "ViewReplayScreen", "LoadSavedGameScreen",
    "BattleNetMainFrame", "BattleNetChatroom", "QuickReplayDialog",
    "QuickReplayConfirmDialog", "TeamSetup", "PlayerSlot", "TeamColorMenu",
    "LoadingPlayerSlot", "MinimapImage",
]

RE_HEAD_NAME = re.compile(
    r'^\s*(Frame|String|Texture|StringList)\b\s*"([^"]*)"?'
    r'(?:\s+"([^"]*)")?(?:\s+INHERITS(\s+WITHCHILDREN)?\s+"([^"]*)")?')
RE_ATTR = re.compile(r'^\s*([A-Za-z][A-Za-z0-9_]*)\s+"([^"]*)"')
RE_ENTRY = re.compile(r'^\s*([A-Za-z_][A-Za-z0-9_]*)\s+"([^"]*)"\s*,?\s*$')
RE_PCT = re.compile(r'%.')
DOMAIN_FILES = ['UI\\FrameDef\\DateStrings.fdf', 'UI\\FrameDef\\GlobalStrings.fdf',
                'UI\\FrameDef\\NetworkStrings.fdf']


def sha12(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]


def check(L, assertions, name, cond, detail=""):
    assertions.append((name, bool(cond), detail))
    return bool(cond)


def va2off(b, va):
    pe = struct.unpack_from("<I", b, 0x3C)[0]
    opt = pe + 24
    imagebase = struct.unpack_from("<I", b, opt + 28)[0]
    nsec = struct.unpack_from("<H", b, pe + 6)[0]
    optsize = struct.unpack_from("<H", b, pe + 20)[0]
    rva = va - imagebase
    for i in range(nsec):
        o = opt + optsize + i * 40
        vs, v, rs, ra = struct.unpack_from("<IIII", b, o + 8)
        if v <= rva < v + vs:
            return ra + (rva - v)
    return None


def rd(b, va, n=4):
    o = va2off(b, va)
    return struct.unpack_from("<I" if n == 4 else "<%dB" % n, b, o)[0] if n == 4 else b[o:o + n]


def rdcstr(b, va, cap=96):
    o = va2off(b, va)
    return b[o:o + cap].split(b"\0")[0].decode("ascii", "replace")


def e8_callers(b, target):
    res = []
    i = TEXT_OFF
    end = TEXT_OFF + TEXT_SIZE
    while True:
        j = b.find(b"\xe8", i, end)
        if j < 0:
            break
        rel = struct.unpack_from("<i", b, j + 1)[0]
        va = TEXT_START + (j - TEXT_OFF) + 5
        if va + rel == target:
            res.append(va - 5)
        i = j + 1
    return res


def imm_sites(b, imm):
    tb = struct.pack("<I", imm)
    res = []
    i = TEXT_OFF
    end = TEXT_OFF + TEXT_SIZE
    while True:
        j = b.find(tb, i, end)
        if j < 0:
            break
        res.append(TEXT_START + (j - TEXT_OFF))
        i = j + 1
    return res


CMP_REG = {
    0xF8: "eax", 0xF9: "ecx", 0xFA: "edx", 0xFB: "ebx",
    0xFE: "esi", 0xFF: "edi",
}


def cmp_form(b, imm_site):
    """返回 (kind, bytes_used_before) 若 imm_site 处的 imm32 属于 cmp 指令。"""
    o = va2off(b, imm_site)
    if o >= 2 and b[o - 2] == 0x81 and CMP_REG.get(b[o - 1]):
        return "cmp %s,imm32" % CMP_REG[b[o - 1]], 2
    if o >= 1 and b[o - 1] == 0x3D:
        return "cmp eax,imm32(3d)", 1
    if o >= 3 and b[o - 3] == 0x81 and (b[o - 2] & 0x38) == 0x38 and (b[o - 2] & 0xC0) != 0xC0:
        return "cmp [r/m],imm32(81 /7 m)", 3
    if o >= 3 and b[o - 3] == 0x81 and (b[o - 2] & 0x38) == 0x38 and (b[o - 2] & 0xC0) == 0xC0:
        # 11 形已在 CMP_REG 覆盖（F8-FF）
        return None, 0
    return None, 0


def fstart(b, va):
    o = va2off(b, va)
    for k in range(0, 0x3000):
        s = o - k
        if b[s:s + 3] == b"\x55\x8b\xec":
            return va - k
        if b[s:s + 5] == b"\x8b\xff\x55\x8b\xec":
            return va - k
    return 0


def vtable_owner(b, slot_va):
    """从槽址回走代码指针区到表头，读 vt[-1]=COL → TD → 类名。"""
    va = slot_va
    for _ in range(4096):
        prev = va - 4
        v = rd(b, prev)
        if not (TEXT_START <= v < TEXT_START + TEXT_SIZE):
            break
        va = prev
    col = rd(b, va - 4)
    colo = va2off(b, col)
    sig = struct.unpack_from("<I", b, colo)[0]
    td = struct.unpack_from("<I", b, colo + 0xC)[0]
    tdo = va2off(b, td)
    namep = struct.unpack_from("<I", b, tdo + 8)[0]
    name = rdcstr(b, namep)
    return {"vt": va, "col": col, "sig": sig, "td": td, "name": name,
            "slot_index": (slot_va - va) // 4}


def raw_results(fname):
    d = json.load(open(os.path.join(RAW, fname), encoding="utf-8"))
    out = []
    for r in d["results"]:
        sc = (r.get("result") or {}).get("structuredContent") or {}
        out.append((r.get("call", {}), sc))
    return out


def pc_of(fname, addr):
    for c, sc in raw_results(fname):
        if c.get("tool") == "batch_decompile":
            for it in (sc.get("normalized_result") or {}).get("items", []):
                if it.get("address") == addr:
                    return it.get("pseudocode") or ""
    return ""


def asm_of(fname, addr):
    for c, sc in raw_results(fname):
        if c.get("tool") == "procedure_assembly" and c.get("args", {}).get("procedure") == addr:
            nr = sc.get("normalized_result")
            return nr if isinstance(nr, str) else ""
    return ""


def xrefs_of(fname, addr):
    for c, sc in raw_results(fname):
        if c.get("tool") == "xrefs" and c.get("args", {}).get("address") == addr:
            nr = sc.get("normalized_result")
            return nr if isinstance(nr, list) else []
    return None


def all_subjects_pinned(fnames):
    bad = []
    for f in fnames:
        for c, sc in raw_results(f):
            subj = sc.get("subject") or {}
            if subj.get("digest", {}).get("sha256") != GAME_SHA256:
                bad.append(f)
    return bad


def main():
    A = []          # (id, ok, detail) 断言
    L = []          # 摘要行
    b = open(GAME, "rb").read()
    check(L, A, "G00", hashlib.sha256(b).hexdigest() == GAME_SHA256, "Game.dll sha256")

    # ---------------- raw 存在性 + subject 钉定 ----------------
    raws = sorted(glob.glob(os.path.join(RAW, "out-*-e0168*.json")))
    fnames = [os.path.basename(p) for p in raws]
    check(L, A, "G01", len(fnames) == 7, "e0168 raws == 7, got %d" % len(fnames))
    bad = all_subjects_pinned(fnames)
    check(L, A, "G02", not bad, "all subjects pinned Game.dll e04d1716 (%d bad)" % len(bad))
    for f in fnames:
        L.append("  raw %s sha12=%s" % (f, sha12(os.path.join(RAW, f))))

    # ---------------- E2：|c alpha 汇编级 ----------------
    F_B = "out-20261112015109-e0168b-alphaasm-llze.json"
    asm8780 = asm_of(F_B, "0x6f0d8780")
    asmA870 = asm_of(F_B, "0x6f0da870")
    asm7E30 = asm_of(F_B, "0x6f0d7e30")
    asmB5C0 = asm_of(F_B, "0x6f0db5c0")
    asmB920 = asm_of(F_B, "0x6f0db920")
    for nm, s in (("asm8780", asm8780), ("asmA870", asmA870), ("asm7E30", asm7E30),
                  ("asmB5C0", asmB5C0), ("asmB920", asmB920)):
        check(L, A, "E2-asm-%s" % nm, bool(s), "len=%d" % len(s))
    # 解析器 |c 分支：PUSH 0xff 紧邻 CALL 0x6f029c80，且 AA 字节（栈 [EBP-0x14]）不参与传参
    lines = asm8780.split("\n")
    idx_call = [i for i, l in enumerate(lines) if "CALL 0x6f029c80" in l]
    check(L, A, "E2-01", len(idx_call) == 1, "packer call sites=%d" % len(idx_call))
    if idx_call:
        i = idx_call[0]
        ctx = "\n".join(lines[max(0, i - 12):i + 4])
        check(L, A, "E2-02", "PUSH 0xff" in ctx, "imm 0xff as packer arg1")
        pushes = [l for l in lines[max(0, i - 12):i] if "PUSH" in l]
        # 传参为 0xff + [EBP-0x11]/[EBP-0x12]/[EBP-0x13]；[EBP-0x14]（AA）零出现
        check(L, A, "E2-03", "- 0x14]" not in ctx and "-0x14]" not in ctx,
              "AA stack slot [EBP-0x14] absent from args")
        check(L, A, "E2-04", "- 0x11]" in ctx or "-0x11]" in ctx, "BB slot [EBP-0x11] in args")
    # 发射层：|c 存色前 alpha 字节被 [edi+0x2f] 覆写
    linesA = asmA870.split("\n")
    ctx2f = [i for i, l in enumerate(linesA) if "0x2f]" in l]
    check(L, A, "E2-05", len(ctx2f) == 1, "[+0x2f] sites=%d" % len(ctx2f))
    if ctx2f:
        i = ctx2f[0]
        ctx = "\n".join(linesA[i - 2:i + 6])
        check(L, A, "E2-06",
              "MOV AL, byte ptr [EDI + 0x2f]" in ctx and "MOV byte ptr [EBP + -0x2d], AL" in ctx,
              "alpha byte overwritten from ctx+0x2f")
        check(L, A, "E2-07", "CMP dword ptr [EBP + -0x64], 0x0" in "\n".join(linesA[i - 4:i]),
              "FIXEDCOLOR gate (flags&8) before overwrite")
    # 发射循环 |r 复位：全量基色 dword [edi+0x2c]
    check(L, A, "E2-08", "MOV EAX, dword ptr [EDI + 0x2c]" in asmA870,
              "|r reset loads full base color incl alpha")
    # 11 调用点颜色出参清点：发射循环活指针、计数/测宽/断行/首探全 0
    null_sites = []
    for proc, asm in (("6f0da870", asmA870), ("6f0d7e30", asm7E30),
                      ("6f0db5c0", asmB5C0), ("6f0db920", asmB920)):
        ls = asm.split("\n")
        for i, l in enumerate(ls):
            if "CALL 0x6f0d8780" in l:
                pre = ls[max(0, i - 14):i]
                if any("PUSH 0x0" == x.split(": ", 1)[-1].strip() for x in pre):
                    null_sites.append((proc, l.split(":")[0].strip()))
    check(L, A, "E2-09", len(null_sites) == 4,
              "null color-out call sites in asm==4, got %s" % null_sites)
    # 发射循环活出参：LEA EAX,[EBP-0x30]; PUSH EAX（两处 PUSH EAX，其一为颜色）
    check(L, A, "E2-10", "MOV dword ptr [EBP + -0x30], 0x0" in asmA870,
              "emit-loop color local zero-init per token")
    # 测宽族（cf 带 + 断行调整）伪码：颜色出参 0（e0168f）
    F_F = "out-20261112020119-e0168f-measure-90wu.json"
    for addr in ("0x6f0cf130", "0x6f0cf4f0", "0x6f0cf810", "0x6f0d8e40"):
        pc = pc_of(F_F, addr)
        calls = re.findall(r"FUN_6f0d8780\(([^)]*)\)", pc)
        check(L, A, "E2-11-%s" % addr[2:],
              calls and all(c.strip().startswith("0,") for c in calls),
              "color-out args: %s" % calls)
    # FUN_6f0cef10 = |c 末色探针（活出参，返回末个未闭合 |c 色——alpha 恒 0xff 同源）
    pc = pc_of(F_F, "0x6f0cef10")
    check(L, A, "E2-12", "FUN_6f0d8780(&local_c,0,0" in pc.replace(" ", "")[:2000] or
              "FUN_6f0d8780(&local_c,0,0,local_14,in_EDX)" in pc,
              "FUN_6f0cef10 live color-out probe")
    check(L, A, "E2-13", "*param_1 = uVar2" in pc and "local_8 = 1" in pc,
              "returns trailing |c color")
    e8_cef10 = e8_callers(b, 0x6f0cef10)
    L.append("  FUN_6f0cef10 (|c 末色探针) E8 callers (%d): %s"
             % (len(e8_cef10), " ".join(hex(x) for x in e8_cef10)))
    check(L, A, "E2-14", 0 < len(e8_cef10) <= 8,
              "|c probe callers small set (%d)" % len(e8_cef10))

    # ---------------- E3：引擎位 1 ----------------
    tail = "\n".join(asm7E30.split("\n")[-40:])
    check(L, A, "E3-01", "TEST byte ptr [EDI + 0x70], 0x1" in asm7E30,
              "engine bit1 gate test")
    i = [k for k, l in enumerate(asm7E30.split("\n")) if "TEST byte ptr [EDI + 0x70], 0x1" in l]
    if i:
        after = "\n".join(asm7E30.split("\n")[i[0]:i[0] + 6])
        check(L, A, "E3-02", "CALL 0x6f0d6650" in after, "finalize tail call gated")
    check(L, A, "E3-03", "TEST byte ptr [EDI + 0x70], 0x2" in asm7E30 or
              "byte ptr [EDI + 0x70], 0x2" in asm7E30, "NOWRAP(&2) single-line gate present")
    F_E = "out-20261112015933-e0168e-flagsrc-xet3.json"
    pc = pc_of(F_E, "0x6f0cea80")
    check(L, A, "E3-04",
              "(in_ECX + 0x70) = *(uint *)(in_ECX + 0x70) | 1" in pc.replace("\r", "")
              and "FUN_6f0d6650" in pc,
              "FUN_6f0cea80: flags|=1 + immediate finalize")
    # 0x87 带三体：flags=0 直调 FUN_6f0cece0 后立即 FUN_6f0cea80 终化
    for addr in ("0x6f876b00", "0x6f876c70", "0x6f878010"):
        pcx = pc_of(F_E, addr)
        calls = re.findall(r"FUN_6f0cece0\(([^;]{0,200})", pcx)
        ok = any(re.search(r",2,0,0,", c) for c in calls) and "FUN_6f0cea80" in pcx
        check(L, A, "E3-05-%s" % addr[2:], ok, "flags=0 layout + immediate finalize")
    # xrefs：FUN_6f0d6650 恰两 caller
    xr = xrefs_of(F_B, "0x6f0d6650")
    check(L, A, "E3-06", xr == ["0x6f0cea99", "0x6f0d8081"], "finalize callers=%s" % xr)
    # 零桥 E8 复核
    e8_6650 = e8_callers(b, 0x6f0d6650)
    check(L, A, "E3-07", e8_6650 == [0x6f0cea99, 0x6f0d8081], "E8 census ==%s" % [hex(x) for x in e8_6650])
    # FUN_6f0d6650 体（e128a 在库复用）斜体钩 &0x80
    e128 = os.path.join(RAW, "out-20261111094634-e128a-fontglyph-xrefs-pu52.json")
    pc6650 = pc_of(os.path.basename(e128), "0x6f0d6650")
    check(L, A, "E3-08", "& 0x80) == 0" in pc6650 and "fVar10 = -1.0" in pc6650,
              "italic shear hook &0x80 z=-1.0 (E-0128 body reused)")
    # 旗标重映射输出集无 0x80（FUN_6f17e9c0 伪码复读，e0111rf 在库）
    e11rf = "out-20261111085006-e0111rf-rendermod-layoutcore-kuum.json"
    pcremap = pc_of(e11rf, "0x6f17e9c0")
    outs = set(re.findall(r"\| 0x([0-9a-fA-F]+)", pcremap)) | set(
        re.findall(r"= \(uint\)\(\(in_ECX & 0x([0-9a-fA-F]+)\) != 0\)", pcremap))
    check(L, A, "E3-09", "80" not in outs,
              "remap output set %s has no 0x80" % sorted(outs))
    check(L, A, "E3-10", "uVar1 = (uint)((in_ECX & 0x100) != 0)" in pcremap,
              "0x100(input=FontFlags 0x4) -> engine 1 (boolean cast)")

    # ---------------- E1：0x1dd UseString ----------------
    e85a = "out-20261111014729-e85a-attr-callee1-ugih.json"
    pcl = pc_of(e85a, "0x6f07c640")
    check(L, A, "E1-01", "case 0x1dd" in pcl and "string %s not defined in scope" in pcl,
              "Layer block 0x1dd case + error text")
    check(L, A, "E1-02", "FUN_6f078ea0()" in pcl and "FUN_6f071e20" in pcl,
              "0x1dd -> scope lookup 8ea0 -> push 71e20")
    F_A = "out-20261112015102-e0168a-usestring-87o7.json"
    pcs = {a: pc_of(F_A, a) for a in
           ("0x6f075c60", "0x6f074540", "0x6f078ea0", "0x6f078ff0",
            "0x6f071e20", "0x6f071f10", "0x6f07e000")}
    check(L, A, "E1-03", all(pcs.values()), "e0168a bodies all ok")
    check(L, A, "E1-04", "+ 0xd8 + *(int *)(in_ECX + 0x74) * 0x10" in pcs["0x6f071e20"],
              "string push -> per-layer array +0xd8+layer*0x10")
    check(L, A, "E1-05", "+ 0x88 + *(int *)(in_ECX + 0x74) * 0x10" in pcs["0x6f071f10"],
              "texture push -> per-layer array +0x88+layer*0x10")
    check(L, A, "E1-06", "*(undefined4 *)(in_ECX + 0x74) = param_1" in pcs["0x6f075c60"],
              "FUN_6f075c60 = current-layer setter (+0x74)")
    check(L, A, "E1-07", '%s%c%s' in pcs["0x6f078ea0"] and "0x2f" in pcs["0x6f078ea0"],
              "scope lookup builds 'scope/name' composite")
    check(L, A, "E1-08", "DAT_6fbb8a38" in pcs["0x6f078ea0"] and "DAT_6fbb8a10" in pcs["0x6f078ff0"],
              "string/texture scope registries distinct")
    check(L, A, "E1-09", "'/'" in pcs["0x6f078ea0"] or "*in_ECX == '/'" in pcs["0x6f078ea0"],
              "absolute '/' path branch")
    # String 语句（0x11a）自动入层组（同槽 71e20 第二推点）
    check(L, A, "E1-10", "FUN_6f07b770()" in pcs["0x6f074540"] and "FUN_6f071e20" in pcs["0x6f074540"],
              "String stmt -> BLOCK_FONT body -> auto push")
    xr = xrefs_of(F_A, "0x6f071e20")
    check(L, A, "E1-11", xr == ["0x6f07455e", "0x6f07c80f"],
              "string push callers == String-stmt(0x6f074540)+Layer-0x1dd(0x6f07c640): %s" % xr)
    xr = xrefs_of(F_A, "0x6f078ea0")
    check(L, A, "E1-12", xr == ["0x6f07b984", "0x6f07c803", "0x6f07e099"],
              "string scope lookup users == FONT-INHERITS/Layer-0x1dd/ITEM_TEX: %s" % xr)
    xr = xrefs_of(F_A, "0x6f075c60")
    check(L, A, "E1-13", xr == ["0x6f07c709"], "layer setter unique caller = Layer block")
    # 装配消费者 FUN_6f0961f0：逐层 5×(texture@+0x8c count / string@+0xdc count)
    F_D = "out-20261112015649-e0168d-followup-jnup.json"
    pcc = pc_of(F_D, "0x6f0961f0")
    check(L, A, "E1-14", "in_ECX + 0x90" in pcc and "(iVar9 + -4)" in pcc and "(iVar9 + 0x4c)" in pcc,
              "layer consumer walks +0x8c/+0xdc counts, stride 0x10")
    check(L, A, "E1-15", "FUN_6f095df0" in pcc and "FUN_6f096610" in pcc,
              "per-layer string apply=FUN_6f095df0 / texture=FUN_6f096610")
    check(L, A, "E1-16", "< 5" in pcc, "five layers")
    # UseString 语料零现（census 复核见 E4 节）+ 0x1dd 立即数 cmp 普查
    for imm in (0x1dd, 0x1dc):
        cmps = []
        raws = imm_sites(b, imm)
        for s in raws:
            kind, _ = cmp_form(b, s)
            if kind:
                cmps.append((s, kind))
        L.append("  imm 0x%x: raw dword hits=%d, cmp-immediate dispatch=%s（Layer 块 "
                 "switch 为 Ghidra 重建的 sub/跳表形，无 cmp 立即数；0x1dd 语义必经 "
                 "FUN_6f078ea0 串域查找，其 caller 全集恰 3（E1-12）→ Layer 块 case 为唯一 "
                 "0x1dd 语句消费体）" % (imm, len(raws),
                 ["%s(%s)" % (hex(s), k) for s, k in cmps] or "无"))

    # ---------------- E4：APPLY 分发表归属 + FUN_6f060bd0 caller ----------------
    F_C = "out-20261112015114-e0168c-callers-d3rk.json"
    F_G = "out-20261112020756-e0168g-walker-ekvl.json"
    # 0x6f95a4a0 = 帧类型索引 APPLY 分发表（27 项纯代码指针，非 RTTI vtable：
    # 表前为 ".FrameDef"+浮点常量，无 COL；e0111「vtable 槽区」表述按本刀修正）
    entries = []
    va = APPLY_TABLE
    while len(entries) < APPLY_TABLE_LEN:
        v = rd(b, va)
        if not (TEXT_START <= v < TEXT_START + TEXT_SIZE):
            break
        entries.append(v)
        va += 4
    check(L, A, "E4-vt-00", len(entries) == APPLY_TABLE_LEN,
              "apply table entries == 27, got %d" % len(entries))
    for idx, exp in APPLY_SLOTS.items():
        check(L, A, "E4-vt-%d" % idx, entries[idx] == exp,
              "table[%d]==0x%08x got 0x%08x" % (idx, exp, entries[idx] if idx < len(entries) else 0))
    # 表前无 COL（修正 e0111「vtable 槽」读法）
    pre = rd(b, APPLY_TABLE - 4)
    check(L, A, "E4-vt-28", not (0x6F001000 <= pre < TEXT_START + TEXT_SIZE) and pre != 0,
              "table-1 dword non-CODE non-NULL (float const, no RTTI COL)")
    # 分发走查器 FUN_6f095a50：mov eax,[esi+0x2c]; mov eax,[eax*4+0x6f95a4a0]; call eax
    o = va2off(b, 0x6f095a60)
    walkbytes = b[o:o + 10]
    check(L, A, "E4-vt-29",
              walkbytes[:3] == bytes.fromhex("8b462c") and
              walkbytes[3:6] == bytes.fromhex("8b0485") and
              struct.unpack_from("<I", walkbytes, 6)[0] == APPLY_TABLE,
              "walker index bytes @0x6f095a60: %s" % walkbytes.hex())
    pcw = pc_of(F_G, "0x6f095a50")
    check(L, A, "E4-vt-30", "PTR_LAB_6f95a4a0" in pcw and "(in_ECX + 0x2c)" in pcw
              and "(*pcVar1)(" in pcw, "walker pseudocode marks")
    xr = xrefs_of(F_G, "0x6f095a50")
    check(L, A, "E4-vt-31", xr and len(xr) == 22, "walker callers == 22, got %d" % len(xr or []))
    xr = xrefs_of(F_C, "0x6f060bd0")
    check(L, A, "E4-01", xr == ["0x6f067d40", "0x6f956694"],
              "FUN_6f060bd0 refs == 1 code(0x6f067d40 派发)+1 data(0x6f956694 语句表): %s" % xr)
    e8_bd0 = e8_callers(b, 0x6f060bd0)
    check(L, A, "E4-02", e8_bd0 == [],
              "E8 census: no direct callers (registered handler, dispatched via TS hash)")
    # 0x6f067d40 = 注册写点（E-0061：mov [eax+0x18],ecx，处理器指针入 TS 哈希节点）
    o = va2off(b, 0x6f067d37)
    reg = b[o:o + 15]
    check(L, A, "E4-02b",
              reg[:6] == bytes.fromhex("8b8e9466956f") and
              reg[9:12] == bytes.fromhex("894818"),
              "registration bytes @0x6f067d37: %s (mov ecx,[esi+0x6f956694]; mov [eax+0x18],ecx)"
              % reg.hex())
    # 直调 caller 体断言
    check(L, A, "E4-03", pc_of(F_D, "0x6f094a80").count("FUN_6f095df0") == 3,
              "FUN_6f094a80 three-state text fields -> 3x FUN_6f095df0")
    check(L, A, "E4-04", "FUN_6f092fd0" in pc_of(F_D, "0x6f093ef0") and "0x21c" in pc_of(F_D, "0x6f093ef0"),
              "FUN_6f093ef0 = color-variant apply (092fd0 + 0x21c gates)")
    # e109f 在库复用：xref 集合复读
    e109f = "out-20261111074543-e109f-applyxref-b7ki.json"
    for addr, exp in (("0x6f092fd0", ["0x6f093f02", "0x6f95a4b8"]),
                      ("0x6f0937d0", ["0x6f95a4c8"]),
                      ("0x6f0945a0", ["0x6f95a4f4"]),
                      ("0x6f095df0", ["0x6f094b06", "0x6f094b21", "0x6f094b3c", "0x6f0962a8"])):
        xr = xrefs_of(e109f, addr)
        check(L, A, "E4-05-%s" % addr[2:], xr == exp, "xrefs==%s got %s" % (exp, xr))

    # ---------------- E5：CTextFrame 创建路径 ----------------
    pcc = pc_of(F_D, "0x6f0a9560")
    check(L, A, "E5-01", 'Ordinal_401(0x240,"CTextFrame.cpp",0x1bc,0' in pcc.replace(" ", "").replace("'", '"')
              or '0x240,"CTextFrame.cpp",0x1bc' in pcc,
              "FUN_6f0a9560 = Ordinal_401(0x240,'CTextFrame.cpp',0x1bc)")
    check(L, A, "E5-02", "FUN_6f0a9000" in pcc, "wrapper calls ctor FUN_6f0a9000")
    e8_9560 = e8_callers(b, 0x6f0a9560)
    L.append("  FUN_6f0a9560 E8 callers (%d): %s"
             % (len(e8_9560), " ".join(hex(x) for x in e8_9560)))
    check(L, A, "E5-03", len(e8_9560) >= 30, "creation surface wide (>=30 sites)")
    e8_9000 = e8_callers(b, 0x6f0a9000)
    check(L, A, "E5-04", e8_9000 == [0x6f0a95b9, 0x6f0ac8a2, 0x6f289170],
              "ctor direct callers == wrapper/CListBoxItem/6f289140-band: %s" % [hex(x) for x in e8_9000])
    # 体字节：0x240 与 0x1bc 立即数
    o = va2off(b, 0x6f0a9560)
    body = b[o:o + 0x59]
    check(L, A, "E5-05", struct.pack("<I", 0x240) in body and struct.pack("<H", 0x1bc) in body,
              "0x240/0x1bc immediates in body bytes")

    # ---------------- E4 语料面：66 档复扫（复用 census 口径） ----------------
    sys.path.insert(0, PARSER_DIR)
    from probe_e0042_uidref import Mpq, strip_block_comments, TEMPLATE_DOCS  # noqa: E402
    from probe_e0111_text_census import line_braces, RE_HEAD_NAME as CENSUS_HEAD, RE_STMT  # noqa: E402
    m = Mpq(os.path.join(INSTALL, "war3.mpq"))
    toc_names = m.read("UI\\FrameDef\\FrameDef.toc").decode("ascii").split()
    doc_names = list(toc_names) + list(TEMPLATE_DOCS)
    per_file_tm = collections.Counter()      # file -> Text/MenuItem UPPER refs
    per_file_tm_all = collections.Counter()  # file -> Text/MenuItem 全部
    domain = {}
    root_frames = collections.defaultdict(set)
    attr_refs = collections.defaultdict(list)  # key -> [(file,line)]
    sl_files = set()
    for name in sorted(doc_names):
        clean = strip_block_comments(m.read(name).decode("utf-8", "replace"))
        stack = []
        depth = 0
        for i, line in enumerate(clean.splitlines()):
            if not line.strip():
                continue
            opens, closes = line_braces(line)
            db = depth
            depth = depth + opens - closes
            while stack and db <= stack[-1][1]:
                stack.pop()
            head = CENSUS_HEAD.match(line)
            if head:
                kind = head.group(1)
                nm = head.group(3) if kind == "Frame" and head.group(3) else head.group(2)
                if kind == "Frame" and db == 0:
                    root_frames[name].add(nm)
                stack.append((kind, db))
                continue
            sm = RE_STMT.match(line)
            if sm and sm.group(1) == "StringList":
                sl_files.add(name)
                stack.append(("SL", db))
                continue
            if stack and stack[-1][0] == "SL":
                em = RE_ENTRY.match(line)
                if em:
                    domain.setdefault(em.group(1), em.group(2))
                continue
            am = RE_ATTR.match(line)
            if am and stack:
                attr, val = am.group(1), am.group(2)
                if attr in ("Text", "MenuItem"):
                    per_file_tm_all[name] += 1
                    if re.fullmatch(r"[A-Z][A-Z0-9_]*", val):
                        per_file_tm[name] += 1
                        attr_refs[val].append((name, i + 1))
    pct_keys = sorted(k for k, v in domain.items() if re.search(r"%[sdu]", v))
    pct_static_refs = {k: v for k, v in attr_refs.items() if k in pct_keys}
    check(L, A, "C-01", len(domain) == 860, "domain keys == 860, got %d" % len(domain))
    # census 口径：含 %s/%d/%u 的域值 61 键（census「值 63 个」=另含 '% '/'%：' 异态 2 值）
    check(L, A, "C-02", len(pct_keys) == 61, "%% verb keys(s/d/u) == 61, got %d" % len(pct_keys))
    check(L, A, "C-03", sorted(pct_static_refs) == ["ALLY_RESOURCES"],
              "%% verb keys statically referenced by Text/MenuItem == {ALLY_RESOURCES"
              "} (SimpleInfoPanel.fdf:374 Text), got %s" % sorted(pct_static_refs))
    check(L, A, "C-04", sum(per_file_tm.values()) == 532,
              "Text/MenuItem UPPER refs total == 532 (e0111 A09), got %d" % sum(per_file_tm.values()))
    check(L, A, "C-05", sorted(sl_files) == sorted(
        x.replace("/", "\\") for x in DOMAIN_FILES),
              "StringList files == 3 domain docs, got %s" % sorted(sl_files))
    screen_of_file = {}
    for name in sorted(doc_names):
        for t in SCREEN_TITLES:
            if t in root_frames[name]:
                screen_of_file.setdefault(name, []).append(t)
    n_screens = len({t for v in screen_of_file.values() for t in v})
    check(L, A, "C-06", n_screens >= 17, "root-frame title hits >=17 screens, got %d" % n_screens)
    # 逐档表（E4 静态归属数据）：文件 / Text+MenuItem UPPER 域引用数 / StringList 条目 / 屏归属
    L.append("")
    L.append("== E4 逐档表：文件 | Text/MenuItem UPPER 域引用 | 屏（根帧名↔24 屏描述符标题） ==")
    for name in sorted(doc_names):
        short = name.replace("UI\\FrameDef\\", "")
        scr = ",".join(screen_of_file.get(name, [])) or "-"
        L.append("  %-34s %3d  %s" % (short, per_file_tm[name], scr))
    # % 动词键动词分布
    kinds = collections.Counter()
    for k in pct_keys:
        for mo in re.finditer(r"%[sdu]", domain[k]):
            kinds[mo.group(0)] += 1
    L.append("  %% 动词键 %d 个（动词出现 %d 次，分布 %s）——静态 Text/MenuItem 引用恰 1 键："
             % (len(pct_keys), sum(kinds.values()), dict(sorted(kinds.items()))))
    for k in sorted(pct_static_refs):
        for f, ln in pct_static_refs[k]:
            L.append("    %s <- %s:%d" % (k, f.replace("UI\\FrameDef\\", ""), ln))

    # ---------------- 摘要 ----------------
    P = len(A)
    K = sum(1 for _, ok, _ in A if ok)
    alllines = ["断言: %d/%d PASS" % (K, P), ""]
    for name, ok, detail in A:
        alllines.append("  [%s] %s %s" % ("PASS" if ok else "FAIL", name, detail))
    alllines.append("")
    alllines.extend(L)
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("# E-0168 F-TEXT UI 文本链残项（Game.dll e04d1716…；零桥+共享桥 7 job 51 调用）\n")
        f.write("\n".join(alllines))
        f.write("\n")
    print("assertions %d/%d PASS" % (K, P))
    print("summary -> %s" % SUMMARY)
    print("sha256 %s" % hashlib.sha256(open(SUMMARY, "rb").read()).hexdigest())
    return 0 if K == P else 1


if __name__ == "__main__":
    sys.exit(main())
