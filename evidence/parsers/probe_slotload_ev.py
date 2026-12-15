# probe_slotload_ev.py v1 — SLOT-LOAD-EV 槽对象域装载写方取证窗（menu 台账 R403·零桥零 REA job 零 War3.exe 零视觉判读）
# 任务面（menu 台账 R402 沿留移交①–⑤）：
#   ①CGameWar3 槽对象域装载写方（+0x264/+0x278/+0x25c/+0x29c 逐域写站普查＋CPlayerWar3 初始化体 caller 闭环）
#   ②GS+0x28 byte 位0/位1 写站（REBUILD 位源 getter／FUN_6f1c60a0 w3i 0x40/0x20 移位中继／FUN_6f281ec0 word 写站）
#   ③[CGameWar3+0x54] 计数装载站（ctor 唯一写站＋16/24 界注：0x54 零 0x18 写站＋CNetGlueGameSetup ctor 24×0xc 合域）
#   ④Open 槽行显示域（FUN_6f29cfe0 零专属色写＋槽型映射 FUN_6f28d390＋五控件显隐门）
#   ⑤会话请求链（FUN_6f2833f0=尾跳 thunk→0x6f842600 验证体 +0x9c∈[1,16] 门＋FUN_6f283320/6f283540 caller 全谱）
# 输出确定性：固定 Game.dll/固定算法/固定格式；--write/--check 双跑同 sha256。
# 用法: python -I probe_slotload_ev.py [--write|--check]
import hashlib
import importlib.util
import os
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_IMM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "cells", Path(__file__).resolve().parent / "probe_e0250e_cells.py"
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

SUMMARY = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "slotload-ev.txt"
)
DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"

img = C.Img(DLL)
traw = img.data[img.va2off(img.tva) : img.va2off(img.tva) + 9752576]
TVA = img.tva


def read_bytes(va, n):
    off = img.va2off(va)
    return img.data[off : off + n]


def container(site):
    """站址向前回溯最近 55 8B EC 序言（同 zero_disasm_func --site 回溯规则）。"""
    off = img.va2off(site) - img.va2off(TVA)
    i = off
    while i >= 0:
        if traw[i : i + 3] == b"\x55\x8b\xec":
            return TVA + i
        i -= 1
    return None


def e8_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE8:
            rel = struct.unpack_from("<i", traw, i + 1)[0]
            va = TVA + i
            if va + 5 + rel == target:
                out.append(va)
    return out


def e9_callers(target):
    out = []
    for i in range(len(traw) - 5):
        if traw[i] == 0xE9:
            rel = struct.unpack_from("<i", traw, i + 1)[0]
            va = TVA + i
            if va + 5 + rel == target:
                out.append(va)
    return out


def dword_refs(target):
    """全节 4 对齐 dword 绝对引用（vtable 槽位普查通道）。"""
    out = []
    for name, sva, vsize, raw, rsize, ch in img.secs:
        sz = min(vsize, rsize)
        blob = img.data[raw : raw + sz]
        for i in range(0, len(blob) - 4, 4):
            if struct.unpack_from("<I", blob, i)[0] == target:
                out.append((name, sva + i))
    return out


def disasm_fn(start, end):
    off = img.va2off(start)
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    md.detail = True
    out = []
    for ins in md.disasm(img.data[off : off + (end - start)], start):
        out.append(ins)
    return out


lines = []
ok = 0
bad = 0


def check(name, cond, detail=""):
    global ok, bad
    if cond:
        ok += 1
        lines.append("PASS %s %s" % (name, detail))
    else:
        bad += 1
        lines.append("FAIL %s %s" % (name, detail))


lines.append("== 基准 ==")
sha = img.sha256
lines.append("Game.dll sha256 %s" % sha)
check("base-sha", sha == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a")

# ---------- 面② GS(CNetGlueGameSetup [0x6fbe4fe0])+0x28 位0/位1 写站 ----------
lines.append("")
lines.append("== 面② GS+0x28 写站 ==")
check("f2-rebuild-clr", read_bytes(0x6F282BAE, 4).hex() == "c6472800", "0x6f282bae mov byte[gs+0x28],0")
check("f2-rebuild-or1", read_bytes(0x6F282BBE, 3).hex() == "084728", "0x6f282bbe or byte[gs+0x28],al")
check("f2-rebuild-or2", read_bytes(0x6F282BDA, 3).hex() == "084728", "0x6f282bda or byte[gs+0x28],al")
# bit 源 getter：FUN_6f281be0=&0x100000 / FUN_6f281c00=&0x200000（[0x6fbe4238]->+0x30->+0x38）
check("f2-src-b0", read_bytes(0x6F281BED, 5).hex() == "2500001000", "FUN_6f281be0 and eax,0x100000")
check("f2-src-b1", read_bytes(0x6F281C0D, 5).hex() == "2500002000", "FUN_6f281c00 and eax,0x200000")
# FUN_6f1c60a0 移位中继：[session+0x38] |= ((f&0x20)<<2 | f&0x40)<<14（f=[ebp-0x355c]=w3i out+0x44c 旗）
check(
    "f2-w3i-relay",
    read_bytes(0x6F1C61D3, 0x1C).hex()
    == "8b85a4caffff8bc883e12083e040c1e1020bc8c1e10e8b4630094838",
    "0x6f1c61d3 (f&0x20<<2|f&0x40)<<14 → or [session+0x38]",
)
# FUN_6f281ec0 word 写站：GS+0x28←param+0x10 / GS+0x29←param+0x11
check("f2-ec0-word", read_bytes(0x6F281F3F, 6).hex() == "8a4610884310", "0x6f281f42 mov [gs+0x28],al←param+0x10")
check("f2-ec0-word2", read_bytes(0x6F281F45, 6).hex() == "8a4611884311", "0x6f281f48 mov [gs+0x29],al←param+0x11")
# FUN_6f282510 第三写形（word 局部槽支）
check("f2-apply-word", read_bytes(0x6F2827D1, 4).hex() == "66894328", "0x6f2827d1 mov word[ebx+0x28],ax")
# 读器
check("f2-r-bit0", read_bytes(0x6F282AD0, 8).hex() == "0fb6412883e001c3", "FUN_6f282ad0 movzx[ecx+0x28]&1")
check("f2-r-bit1", read_bytes(0x6F282AE0, 8).hex() == "0fb6412883e002c3", "FUN_6f282ae0 movzx[ecx+0x28]&2")
lines.append(
    "byte28-census note: 全 .text byte disp8=0x28 写站以 probe_e0250e_bodies --fieldscan 口径转录=29 站；"
    "GS 域实写站=REBUILD 三站(0x6f282bae/bbe/bda)+FUN_6f281ec0 word 两站(0x6f281f42/0x6f281f48)"
    "+FUN_6f282510 word 一站(0x6f2827d1)；其余 24 站容器均非三单例域（0x6f2f/0x6f30/0x6f7a/0x6f80/0x6f83/0x6f87 带）"
)
bit0_callers = [hex(x) for x in e8_callers(0x6F282AD0)]
bit1_callers = [hex(x) for x in e8_callers(0x6F282AE0)]
lines.append("FUN_6f282ad0(bit0 读)E8 callers: %s" % " ".join(bit0_callers))
lines.append("FUN_6f282ae0(bit1 读)E8 callers: %s" % " ".join(bit1_callers))
check("f2-readers-live", len(bit0_callers) >= 1 and len(bit1_callers) >= 1, "两位读器均有 caller")

# ---------- 面③ [CGameWar3+0x54] 计数装载站 ----------
lines.append("")
lines.append("== 面③ CGameWar3+0x54/+0x44 计数域 ==")
check("f3-ctor-44", read_bytes(0x6F1BAC42, 7).hex() == "c746440c000000", "0x6f1bac42 mov [cw3+0x44],0xc")
check("f3-ctor-54", read_bytes(0x6F1BAC63, 7).hex() == "c7465410000000", "0x6f1bac63 mov [cw3+0x54],0x10")
check("f3-ctor-48", read_bytes(0x6F1BAC49, 7).hex() == "c7464800000000", "0x6f1bac49 mov [cw3+0x48],0")
check("f3-ctor-4c", read_bytes(0x6F1BAC50, 7).hex() == "c7464c00000000", "0x6f1bac50 mov [cw3+0x4c],0")
check("f3-ctor-50", read_bytes(0x6F1BAC57, 7).hex() == "c746500c000000", "0x6f1bac57 mov [cw3+0x50],0xc")
check("f3-reset-44", read_bytes(0x6F1CA21A, 7).hex() == "c7474400000000", "0x6f1ca21a reset mov [cw3+0x44],0")
check("f3-reset-48", read_bytes(0x6F1CA221, 7).hex() == "c7474800000000", "0x6f1ca221 reset mov [cw3+0x48],0")
check("f3-reset-50", read_bytes(0x6F1CA213, 7).hex() == "c747500c000000", "0x6f1ca213 reset mov [cw3+0x50],0xc")
# 16/24 界注：全 .text 无 mov dword [reg+0x54],0x18 写站；24=CNetGlueGameSetup ctor 24×0xc 填充
imm54_18 = []
for i in range(len(traw) - 8):
    if traw[i] == 0xC7:
        modrm = traw[i + 1]
        if (modrm >> 6) == 1 and ((modrm & 7) not in (4, 5)) and ((modrm & 0x38) >> 3) == 0:
            if traw[i + 2] == 0x54 and struct.unpack_from("<I", traw, i + 3)[0] == 0x18:
                imm54_18.append(TVA + i)
check("f3-no-24-writer", imm54_18 == [], "全 .text mov [reg+0x54],0x18 写站=0")
gs_const = struct.unpack_from("<4I", read_bytes(0x6F975750, 16))[0:4]
check("f3-gs-fill-const", gs_const == (0xC, 0xC, 0xC, 0xC), "0x6f975750 xmm 填充常量={0xc,0xc,0xc,0xc}")
check(
    "f3-gs-fill-span",
    read_bytes(0x6F27EDED, 2).hex() == "f30f" and read_bytes(0x6F27EE04, 2).hex() == "f30f",
    "GS ctor +0x44 起六笔 movdqu（+0x44..+0xA3=24 dword 0xc 合域）",
)
# FUN_6f282d40 容量门字节复核（[CGameWar3+0x44]）
check("f282d40-gate", read_bytes(0x6F282D81, 3).hex() == "3b4344", "FUN_6f282d40 cmp eax,[cw3+0x44]")
# TGS 侧 +0x54 装载站 FUN_6f282330（this=[0x6fbe4fe4] TEAMGAMESETUP）
check("f3-tgs-54", read_bytes(0x6F28233B, 3).hex() == "895f54", "0x6f28233b mov [tgs+0x54],ebx(=栈参)")
tgs_ld = container(0x6F2815B3)
check("f3-tgs-loader", tgs_ld == 0x6F281520, "FUN_6f281520=TGS ctor 装载器（alloc 0x58/ctor 6f27ee20）")
# FUN_6f282fc0 会话宿主流 [CGameWar3+0x48]=req[0x9c]
check("f3-hostflow-48", read_bytes(0x6F283058, 3).hex() == "8b7730" and read_bytes(0x6F28305B, 3).hex() == "894748", "0x6f28305b mov [cw3+0x48],eax=req[0x9c]")

# ---------- 面① 槽对象域装载写方 ----------
lines.append("")
lines.append("== 面① 槽对象域写方 ==")
init4 = e8_callers(0x6F2387B0)
check(
    "f1-init4-callers",
    sorted(init4) == [0x6F2467B1, 0x6F247BD8],
    "FUN_6f2387b0(四域 init +0x25c/+0x264/+0x278/+0x29c)E8 callers=%s"
    % " ".join(hex(x) for x in init4),
)
check(
    "f1-init4-29c",
    read_bytes(0x6F2389BA, 6).hex() == "89879c020000",
    "0x6f2389ba mov [player+0x29c],eax（域内 +0x29c 唯一活写站）",
)
for dead in (0x6F1CD4E0, 0x6F1CD500, 0x6F1C8690, 0x6F286FC0, 0x6F1CC050):
    z = (len(e8_callers(dead)) == 0, len(e9_callers(dead)) == 0, len(dword_refs(dead)) == 0)
    check("f1-dead-%06x" % (dead & 0xFFFFFF), z == (True, True, True), "E8/E9/dword 三通道零引用")
check(
    "f1-live-1cc390",
    e8_callers(0x6F1CC390) == [0x6F1C813B] and container(0x6F1C813B) == 0x6F1C7FE0,
    "FUN_6f1cc390(+0x25c 写)唯一 E8 caller 0x6f1c813b∈FUN_6f1c7fe0",
)
check(
    "f1-loader-body",
    read_bytes(0x6F24D117, 3).hex() == "885930",
    "FUN_6f24d110 mov [ecx+0x30],bl（槽号字节写站）",
)
loader_e8 = e8_callers(0x6F24D110)
lines.append("FUN_6f24d110 E8 callers: %s" % " ".join(hex(x) for x in loader_e8))
check("f1-loader-callers", loader_e8 == [0x6F1CA491, 0x6F1CA4C8], "载入原语恰 2 站（FUN_6f1ca1e0 双段）")
# CPlayerWar3 首 vftable 槽位
vt15 = struct.unpack_from("<I", read_bytes(0x6F971730, 4))[0]
vt30 = struct.unpack_from("<I", read_bytes(0x6F97176C, 4))[0]
check("f1-vt-slot15", vt15 == 0x6F249400, "CPlayerWar3 vftable slot15=FUN_6f249400(三域 setter)")
check("f1-vt-slot30", vt30 == 0x6F2491F0, "CPlayerWar3 vftable slot30=FUN_6f2491f0(race=0x60/team=-1)")
team_map = [hex(x) for x in e8_callers(0x6F1C9BB0)]
check(
    "f1-teammap-callers",
    sorted(team_map) == ["0x6f1c8216", "0x6f2825f2", "0x6f282885"],
    "FUN_6f1c9bb0(+0x278 写)E8 callers=%s" % " ".join(team_map),
)

# ---------- 面④ Open 槽行显示域 ----------
lines.append("")
lines.append("== 面④ Open 槽行显示域 ==")
body = disasm_fn(0x6F29CFE0, 0x6F29D1BA)
color_setters = {0x6F29C260, 0x6F3266A0, 0x6F0A9390}
found = [
    (hex(ins.address), ins.mnemonic, ins.op_str)
    for ins in body
    for op in ins.operands
    if op.type == X86_OP_IMM and op.imm in color_setters
]
check("f4-no-color-write", found == [], "FUN_6f29cfe0 体零色 setter 调用（Open 行无专属色显示）")
hid = [hex(ins.address) for ins in body if ins.op_str.endswith("[eax + 0xd0]")]
show = [hex(ins.address) for ins in body if ins.op_str.endswith("[eax + 0xd4]")]
check("f4-hide-six", len(hid) == 6, "vt+0xd0 HIDE 站=%s（下载值 1+五控件 5）" % ",".join(hid))
check("f4-show-five", len(show) == 5, "vt+0xd4 SHOW 站=%s（下载值条件 1+四控件）" % ",".join(show))
# 槽型映射 FUN_6f28d390：0→0/1→1/2+comp==1→-1/2+ai{0,1,2}→{2,3,4}
check(
    "f4-kindmap",
    read_bytes(0x6F28D393, 0x12).hex() == "8b450883e800744548743948753f837d0c01",
    "FUN_6f28d390 槽型映射头",
)
check("f4-allowedit", read_bytes(0x6F2820B0, 4).hex() == "8b410cc3", "FUN_6f2820b0 mov eax,[gs+0xc]")

# ---------- 面⑤ 会话请求链 ----------
lines.append("")
lines.append("== 面⑤ 会话请求链 ==")
check("f5-thunk", read_bytes(0x6F2833F0, 5).hex() == "e90bf25b00", "FUN_6f2833f0=jmp 0x6f842600")
# 验证体 +0x9c∈[1,16] 门
check(
    "f5-count-gate",
    read_bytes(0x6F842692, 0x11).hex() == "8b879c0000008986b00000004883f80f77",
    "0x6f842692 mov eax,[req+0x9c];[out+0xb0],eax;dec;cmp 0xf;ja fail",
)
check("f5-copy-flags", read_bytes(0x6F8426B0, 2).hex() == "be01", "0x6f8426b0 mov esi,1（过门返 1）")
req540 = [hex(x) for x in e8_callers(0x6F283540)]
check(
    "f5-req540-callers",
    sorted(req540) == ["0x6f2813bb", "0x6f28337f", "0x6f2c3233"],
    "FUN_6f283540 E8 callers=%s" % " ".join(req540),
)
thunk539 = [hex(x) for x in e8_callers(0x6F2833F0)]
lines.append("FUN_6f2833f0(thunk) E8 callers: %s" % " ".join(thunk539))
check(
    "f5-thunk-callers",
    sorted(thunk539)
    == ["0x6f280391", "0x6f283742", "0x6f2857bb", "0x6f285838", "0x6f287120"],
)
c320 = [hex(x) for x in e8_callers(0x6F283320)]
lines.append("FUN_6f283320 E8 callers (%d 站): %s" % (len(c320), " ".join(c320)))
c320_ct = {}
for st in e8_callers(0x6F283320):
    ct = container(st)
    c320_ct.setdefault(ct, []).append(st)
lines.append(
    "FUN_6f283320 caller 容器: %s"
    % " ".join(
        "%s<-%s" % (hex(ct), ",".join(hex(s) for s in sts))
        for ct, sts in sorted(c320_ct.items(), key=lambda kv: kv[0] or 0)
    )
)
check("f5-c320-count", len(c320) == 22, "FUN_6f283320 caller 22 站")
check(
    "f5-apply-caller",
    e8_callers(0x6F282510) == [0x6F280B67],
    "FUN_6f282510 唯一 caller=FUN_6f280690 0x6f280b67",
)
# 单例三体：GS=0x6fbe4fe0（FUN_6f281460 建）/TGS=0x6fbe4fe4（FUN_6f281520 建）/CGameWar3=0x6fbe4238（FUN_6f281330 建）
check(
    "f5-gs-store",
    read_bytes(0x6F2814E4, 6).hex() == "8935e04fbe6f",
    "FUN_6f281460 mov [0x6fbe4fe0],esi（GS=CNetGlueGameSetup 单例站）",
)
check(
    "f5-tgs-store",
    read_bytes(0x6F2815A1, 6).hex() == "8935e44fbe6f",
    "FUN_6f281520 mov [0x6fbe4fe4],esi（TGS 单例站）",
)
check(
    "f5-cw3-store",
    read_bytes(0x6F283002, 6).hex() == "893d3842be6f",
    "FUN_6f282fc0 mov [0x6fbe4238],edi（CGameWar3 单例站）",
)
check(
    "f5-getter",
    read_bytes(0x6F2821E0, 5).hex() == "a1e04fbe6f",
    "FUN_6f2821e0 mov eax,[0x6fbe4fe0]（REBUILD this=GS）",
)

# ---------- 汇总 ----------
lines.append("")
lines.append("PASS %d FAIL %d" % (ok, bad))
text = "\n".join(lines) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if "--write" in sys.argv:
    with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
        f.write("sha256 " + digest + "\n" + text)
    print("WROTE", SUMMARY)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
    sys.exit(1 if bad else 0)
elif "--check" in sys.argv:
    with open(SUMMARY, "rb") as f:
        old = f.read().decode("utf-8")
    want = "sha256 " + digest
    okc = old.split("\n")[0] == want
    print("CHECK", "PASS" if okc else "FAIL", want)
    sys.exit(0 if okc else 1)
else:
    print(text)
    print("sha256", digest)
    print("PASS %d FAIL %d" % (ok, bad))
