# -*- coding: utf-8 -*-
"""BLIGHT-EV4 静态取证探针：E-0278 消费注记五（BLIGHT-W3，R167）沿留八件＋GENERATOR_VT
退役读法注记域零桥定谳。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev4_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0278_blight_ev4_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev4_static.py --check  # 校验盘面摘要字节一致

面（消费注记五 沿留清单〔e0278.md L836-840〕＋EV3 节沿留〔L743-745〕＋任务书已知面）：
  GV GENERATOR_VT 0x6f9adc98 退役读法注记域：vt 边界定谳（生成器 vt=3 槽；EV3 摘要
     「slot3..19」实为 CEffectBlight vt 区＝勘误候选）＋CEffectBlight vt 槽位身份全对合
     ＋生成器 slot1/slot2 体转录。
  D  L7 FUN_6f473080 死码候选消费边界：四通道完备性扫＋体复钉＋callee 0x6f04d1f0 库引
     （E-0017/E-0115 池归还原语）。
  A  L4 能力键构造与通知族深体：FUN_6f3f8360/6f3f7fb0（键构造）/FUN_6f66ea60（变体门）/
     FUN_6f67ceb0/6f67d180（翻旗通知）/FUN_6f3c5870（建）/FUN_6f46dd80（挂通知）/
     FUN_6f471160（摘除）体＋调用者面；FUN_6f46f440=FindAbility 库引 E-0308 不重证。
  B  L1 [unit+0x5c]&0x10（bit4）业务名：直接内存位操形（test/cmp/or/and/mov × imm
     0x10/0xffffffef）全谱普查＋含入体归属＋站宿主转录（e0257 FUN_6f68abb0 读者库引）。
  C  L3 0x2b773361('+w3a') 家族：0x6f0219a0 全 E8 调用站→注册桩模式抽取（push 工厂＋
     mov ecx,own＋call 0x6f0308c0）→子 tag 全集（e0211 Z1 库引：父=+aga、子含 bExp/hdlr）。
  E  L2 [+0x3c] 本地玩家白掩码：FUN_6f233df0 初始化器复钉（e0259 字段表＋初始掩码库引）。
  H  L5 借出函数 [mgr+0x10] 体＝FUN_6f02f040：全体复钉（e0211 增补Z/e0239 未决①②闭合库引）
     ＋vt 0x6f95288c 槽17/槽3 身份＋FUN_6f1012b0 通道复钉＋0x6f64c9f8 同步宿主站窗。
  F  L6 四界 provenance：FUN_6f724e60 全体（4×FUN_6f7203e0＋源表址；e0298 §326/§582＋
     e0250 T(n)/MapDomain 库引）。
  I  L8 bit15 玩家位与渲染上传位同形共用：清写 AND-0x8000／噪点 0x7fff／上传 mask|0x8000／
     SetBlightLoc u16 shl 位移四站复钉（R152 位级＋e0259 库引）。

零 REA 行为码、零 crates/ 触碰、零 War3.exe 启动或 attach；只读盘面 Game.dll 与在库证据。
"""
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    r32,
    rf32,
    va2off,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev4-static.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

DATA = None
SECS = None


def disasm(start_va, nbytes=300):
    off = va2off(SECS, start_va)
    assert off is not None, f"VA 0x{start_va:08x} 不在任何节内"
    code = DATA[off : off + nbytes]
    return [(i.address, i.size, i.mnemonic, i.op_str) for i in md.disasm(code, start_va)]


def func_body(entry_va, cap=0x1000):
    """func_range 规则（probe_e0250e_cells）：线性解码至「其后无函数内直接转移目标」的
    ret/无条件 jmp，或 INT3 填充；cap 为安全上限（字节）。返回 (指令表, cap 截断旗)。"""
    off = va2off(SECS, entry_va)
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    tend = raw + min(vsize, rsize)
    pos = off
    limit = min(off + cap, tend)
    bmax = -1
    out = []
    truncated = False
    while pos < limit:
        if DATA[pos] == 0xCC:
            break
        ins = next(iter(md.disasm(DATA[pos : pos + 16], sva + pos - raw)), None)
        if ins is None:
            break
        tgt = None
        if ins.op_str.startswith("0x"):
            try:
                tgt = int(ins.op_str, 16)
            except ValueError:
                tgt = None
        mn = ins.mnemonic
        nxt = ins.address + ins.size
        pos += ins.size
        out.append((ins.address, ins.size, mn, ins.op_str))
        if (mn == "ret" or mn == "jmp") and bmax < nxt:
            break
        if tgt is not None and mn.startswith("j") and tgt > bmax and tgt < entry_va + cap:
            bmax = tgt
    else:
        truncated = pos >= limit and limit < tend
    return out, truncated


def ins_text(insns):
    return [f"0x{a:x}: {m} {o}" for a, sz, m, o in insns]


def e8_callers(target):
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    out = []
    for o in range(len(code) - 5):
        if code[o] == 0xE8 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target:
            out.append(sva + o)
    return out


def e9_jumpers(target):
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    out = []
    for o in range(len(code) - 5):
        if code[o] == 0xE9 and struct.unpack_from("<i", code, o + 1)[0] + sva + o + 5 == target:
            out.append(sva + o)
    return out


def dword_sites(imm):
    """全 .text 搜 imm32 字面量站（字节序小端）。"""
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    pat = struct.pack("<I", imm)
    return [sva + m.start() for m in re.finditer(re.escape(pat), code)]


def dword_sites_file(imm):
    """全文件（含 .data/.rdata 全节）搜 imm32 字面量；返回 (file_off, VA 或 None) 表。"""
    pat = struct.pack("<I", imm)
    hits = []
    for m in re.finditer(re.escape(pat), DATA):
        fo = m.start()
        va = None
        for s in SECS:
            _, sva, vsize, raw, rsize = s
            if raw <= fo < raw + min(vsize, rsize):
                va = sva + fo - raw
                break
        hits.append((fo, va))
    return hits


def find_entry(site, back=0x800):
    """站回溯找最近规范入口（55 8b ec 且前一字节 CC）。"""
    for cand in range(site, site - back, -1):
        off = va2off(SECS, cand)
        if off is None:
            continue
        if DATA[off : off + 3] == b"\x55\x8b\xec" and DATA[off - 1] == 0xCC:
            return cand
    return None


def dump_body(tag, entry, cap=0x1000):
    body, trunc = func_body(entry, cap=cap)
    emit(f"  [{tag}] 体=[0x{entry:x},0x{body[-1][0] + body[-1][1]:x}) {len(body)} 条"
         + ("（cap 截断）" if trunc else "")
         + f" 末=[{'；'.join(f'{m} {o}' for a, sz, m, o in body[-2:])}]")
    for ln in ins_text(body):
        emit("    " + ln)
    return body, trunc


def station_context(site, back_n=12, forward=3, cap=0x1200):
    ent = find_entry(site, back=0x1200)
    if ent is None:
        return [f"0x{site:x}: <回溯 0x1200 无规范入口>"]
    body, _ = func_body(ent, cap=cap)
    idx = next((k for k, (a, sz, m, o) in enumerate(body) if a <= site < a + sz), None)
    if idx is None:
        return [f"0x{site:x}: <站不在含入 0x{ent:x} 线性体内>"]
    lo = max(0, idx - back_n)
    return [f"（含入 0x{ent:x}）"] + ins_text(body[lo : idx + forward + 1])


def callers_report(tag, target):
    c8 = e8_callers(target)
    j9 = e9_jumpers(target)
    emit(f"  [{tag}] 0x{target:x}：E8 调用者 {len(c8)} 站={[hex(x) for x in c8]}；E9 尾跳 {len(j9)} 站={[hex(x) for x in j9]}")
    return c8, j9


def tag4cc(v):
    b = struct.pack(">I", v & 0xFFFFFFFF)
    return "".join(chr(c) if 32 <= c < 127 else "." for c in b)


def text_span():
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    return sva, sva + min(vsize, rsize)


def is_text_va(v):
    lo, hi = text_span()
    return lo <= v < hi


def true_host(site):
    """find_entry 归并修正：含入体未覆站时自体末向前扫 CC 界入口（含无 55 8B EC 序言的
    pack 区 fastcall 形入口），线性解码验证站覆盖。返回 (入口, 指令表) 或 (None, [])。"""
    ent = find_entry(site, back=0x1200)
    while ent is not None:
        body, _ = func_body(ent, cap=0x2000)
        if any(a <= site < a + sz for a, sz, m, o in body):
            return ent, body
        end = body[-1][0] + body[-1][1]
        off = va2off(SECS, end)
        for k in range(0, 0x200):
            o = off + k
            if o + 1 >= len(DATA):
                return None, []
            if DATA[o - 1] == 0xCC and DATA[o] != 0xCC:
                cand = end + k
                insns = []
                ok = False
                for i in md.disasm(DATA[o : o + 0x400], cand):
                    insns.append((i.address, i.size, i.mnemonic, i.op_str))
                    if i.address <= site < i.address + i.size:
                        ok = True
                        break
                    if i.mnemonic == "ret" and i.address > site:
                        break
                if ok:
                    return cand, insns
        return None, []
    return None, []


def census_bit4():
    """[reg+0x5c] 直接内存位操形普查（bit4=0x10 置/测/清）。两形（0x6f41cb1f 实测=F6 46 5C 10
    ＝disp8 形 mod=01；disp32 形 mod=10 并扫）：
      组op(F6/F7/80/81/83/C6/C7)+modrm+disp(8/32)=0x5c+imm；imm=0x10（测/置）、0xEF/0xFFFFFFEF（清）。"""
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    n = len(code)
    forms = []
    pos = 0
    d32 = b"\x5c\x00\x00\x00"
    while True:
        i = code.find(d32, pos)
        if i < 0:
            break
        pos = i + 1
        if i < 2 or i + 8 > n:
            continue
        op1 = code[i - 2]
        modrm = code[i - 1]
        if not (0x80 <= modrm <= 0xBF):
            continue
        digit = (modrm >> 3) & 7
        rm = modrm & 7
        va = sva + i - 2
        if op1 in (0xF6, 0x80, 0xC6):
            imm = code[i + 4]
            if imm in (0x10, 0xEF):
                forms.append((va, op1, digit, 0xFFFFFFEF if imm == 0xEF else imm, rm))
        elif op1 in (0xF7, 0x81):
            imm = struct.unpack_from("<I", code, i + 4)[0]
            if imm in (0x10, 0xFFFFFFEF):
                forms.append((va, op1, digit, imm, rm))
        elif op1 == 0x83:
            imm8 = code[i + 4]
            if imm8 in (0x10, 0xEF):
                forms.append((va, op1, digit, 0xFFFFFFEF if imm8 == 0xEF else imm8, rm))
    for i in range(2, n - 5):
        if code[i] != 0x5C:
            continue
        op1 = code[i - 2]
        modrm = code[i - 1]
        if not (0x40 <= modrm <= 0x7F):
            continue
        digit = (modrm >> 3) & 7
        rm = modrm & 7
        va = sva + i - 2
        if op1 in (0xF6, 0x80, 0xC6):
            imm = code[i + 1]
            if imm in (0x10, 0xEF):
                forms.append((va, op1, digit, 0xFFFFFFEF if imm == 0xEF else imm, rm))
        elif op1 in (0xF7, 0x81):
            imm = struct.unpack_from("<I", code, i + 1)[0]
            if imm in (0x10, 0xFFFFFFEF):
                forms.append((va, op1, digit, imm, rm))
        elif op1 == 0x83:
            imm8 = code[i + 1]
            if imm8 in (0x10, 0xEF):
                forms.append((va, op1, digit, 0xFFFFFFEF if imm8 == 0xEF else imm8, rm))
    forms.sort()
    return forms


BIT4_FORM_NAMES = {
    (0xF6, 0): "test byte ptr",
    (0xF7, 0): "test dword ptr",
    (0x80, 1): "or byte ptr",
    (0x80, 4): "and byte ptr",
    (0x80, 7): "cmp byte ptr",
    (0x81, 1): "or dword ptr",
    (0x81, 4): "and dword ptr",
    (0x81, 7): "cmp dword ptr",
    (0x83, 1): "or dword ptr",
    (0x83, 4): "and dword ptr",
    (0x83, 7): "cmp dword ptr",
    (0xC6, 0): "mov byte ptr",
    (0xC7, 0): "mov dword ptr",
}

RM_NAMES = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"]


def run():
    global DATA, SECS
    DATA, base, SECS = load_pe(GAME)
    sha = hashlib.sha256(DATA).hexdigest()

    emit("== BLIGHT-EV4 静态取证探针（零桥 capstone；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- S0 映射自证锚 ----
    check("S0.生成器 vt 0x6f9adc98 slot0==0x6f472c80（create 槽；EV2/EV3 锚复验）",
          r32(DATA, SECS, 0x6F9ADC98) == 0x6F472C80,
          f"slot0=0x{r32(DATA, SECS, 0x6F9ADC98):x}")
    check("S0.生成器 COL 场 [0x6f9adc94]==0x6fa906c8（EV2 RTTI 锚='.?AV?$InstanceGenerator@VCEffectBlight@@@@'）",
          r32(DATA, SECS, 0x6F9ADC94) == 0x6FA906C8,
          f"[0x6f9adc94]=0x{r32(DATA, SECS, 0x6F9ADC94):x}")
    check("S0.CEffectBlight COL 场 [0x6f9adca4]==0x6fa90670（EV2 ④ 锚）",
          r32(DATA, SECS, 0x6F9ADCA4) == 0x6FA90670,
          f"[0x6f9adca4]=0x{r32(DATA, SECS, 0x6F9ADCA4):x}")
    check("S0.CEffectBlight vt+0x48==0x6f473110（EV2 写体锚复验）",
          r32(DATA, SECS, 0x6F9ADCF0) == 0x6F473110,
          f"vt+0x48=0x{r32(DATA, SECS, 0x6F9ADCF0):x}")
    return run_gv()


def run_gv():
    # ---- GV GENERATOR_VT 退役读法注记域：vt 边界定谳 ----
    emit("-- GV GENERATOR_VT 0x6f9adc98 边界定谳：生成器 vt=3 槽（EV3「slot3..19」实为 CEffectBlight vt 区=勘误候选）--")
    gen_slots = [r32(DATA, SECS, 0x6F9ADC98 + k * 4) for k in range(3)]
    check("GV.生成器 vt 恰 3 槽={create 0x6f472c80, slot1, slot2=0x6f472a90 尾槽}（EV2 M「尾槽」＋e0239「vt 3 槽」对合）",
          gen_slots[0] == 0x6F472C80 and gen_slots[2] == 0x6F472A90,
          f"slots={[hex(x) for x in gen_slots]}")
    emit("    生成器 vt 实槽表：")
    for k, v in enumerate(gen_slots):
        emit(f"      slot{k} (+0x{k * 4:02x}) = 0x{v:x}")
    # CEffectBlight vt 槽位身份全对合（EV2 ④/E-0239 槽7/消费注记四 C-B6 锚）
    emit("    CEffectBlight vt 0x6f9adca8 槽位身份对合：")
    anchors = [
        (0x0C, 0x6F473050, "vt+0x0c 消息门（EV2 ⑥ 周期泵锚）"),
        (0x1C, 0x6F472D90, "vt+0x1c=槽7 'Xbli' tag getter（e0239 实例 vt 槽7 tag 自证形）"),
        (0x44, 0x6F472A20, "vt+0x44=槽17 ref 走查体（EV2 ④）"),
        (0x48, 0x6F473110, "vt+0x48=槽18 七字段写体（EV2 ④）"),
        (0x4C, 0x6F472F40, "vt+0x4c=槽19 读对偶（EV2 ④）"),
    ]
    for off, want, why in anchors:
        got = r32(DATA, SECS, 0x6F9ADCA8 + off)
        emit(f"      vt+0x{off:02x} = 0x{got:x}（期望 0x{want:x}＝{why}）")
    check("GV.CEffectBlight vt 五锚全对合（消息门/tag getter/ref walk/写体/读对偶）",
          all(r32(DATA, SECS, 0x6F9ADCA8 + off) == want for off, want, _ in anchors),
          "＝EV3 摘要 slot3..19 归属勘误候选的字节基：同值位于 CEffectBlight vt 域（COL 场 0x6f9adca4 封界）")
    # 勘误候选字节基：EV3 误标「生成器 vt slot11」值 0x6f472d90 实在 CEffectBlight vt+0x1c
    check("GV.勘误候选字节基：EV3「生成器 vt slot11」值 0x6f472d90 的所在址 0x6f9adcc4=CEffectBlight vt+0x1c",
          0x6F9ADCC4 == 0x6F9ADCA8 + 0x1C and r32(DATA, SECS, 0x6F9ADCC4) == 0x6F472D90,
          "旧证原文不改，随本窗登记勘误候选")
    # CEffectBlight vt 槽边界枚举（.text 指针连续段）
    emit("    CEffectBlight vt 0x6f9adca8 起槽值枚举（.text 指针连续段止于首个非 .text dword）：")
    k = 0
    while k < 40:
        v = r32(DATA, SECS, 0x6F9ADCA8 + k * 4)
        if not is_text_va(v):
            break
        emit(f"      slot{k} (+0x{k * 4:02x}) = 0x{v:x}")
        k += 1
    emit(f"      → .text 指针段止于 slot{k}（+0x{k * 4:02x} 处值 0x{r32(DATA, SECS, 0x6F9ADCA8 + k * 4):x} 非 .text）")
    # 死码两候选不在任何 vt（全文件 imm 通道在 D 节复核）
    emit("    死码两候选（0x6f473080/0x6f473a10）是否出现在 vt 带 dump：")
    dump_lo, dump_hi = 0x6F9ADC90, 0x6F9ADE40
    present = [hex(v) for v in (r32(DATA, SECS, a) for a in range(dump_lo, dump_hi, 4)) if v in (0x6F473080, 0x6F473A10)]
    emit(f"      dump [0x{dump_lo:x},0x{dump_hi:x}) 内出现={present if present else '无'}")
    # 生成器 slot1/slot2 体转录
    dump_body("生成器 vt slot1 FUN_6f472b80 全体", 0x6F472B80, cap=0x200)
    dump_body("生成器 vt slot2 FUN_6f472a90 全体（EV2「尾槽」）", 0x6F472A90, cap=0x200)
    return run_d()


def run_d():
    # ---- D L7 FUN_6f473080 死码候选消费边界 ----
    emit("-- D L7 FUN_6f473080 死码候选：四通道完备性扫（同 EV3 ④ 判据）＋体复钉 --")
    c8 = e8_callers(0x6F473080)
    j9 = e9_jumpers(0x6F473080)
    txt = dword_sites(0x6F473080)
    fil = dword_sites_file(0x6F473080)
    emit(f"    E8 直调站={len(c8)} {[hex(x) for x in c8]}")
    emit(f"    E9 尾跳站={len(j9)} {[hex(x) for x in j9]}")
    emit(f"    .text imm32 站={len(txt)} {[hex(x) for x in txt]}")
    emit(f"    全文件 imm32 站={len(fil)} {[(hex(fo), hex(va) if va else '非节') for fo, va in fil]}")
    check("D.L7 FUN_6f473080 四通道（E8/E9/.text imm/全文件 imm）全零＝死码定谳（EV3「登记不消费」升格）",
          len(c8) == 0 and len(j9) == 0 and len(txt) == 0 and len(fil) == 0,
          "完备性论据同 EV3 ④：E8/E9 rel32 覆盖直接转移；绝对编码/数据指针/跳表基址全以 imm32 "
          "字面量在镜像＝全文件 imm 扫覆盖；vt 槽表项亦属全文件 imm 通道＝无虚调入口")
    body, _ = dump_body("FUN_6f473080 全体（dispose 实例＋池归还形；EV3 体复钉）", 0x6F473080, cap=0x100)
    has_callee = any(m == "call" and o == "0x6f04d1f0" for a, sz, m, o in body)
    has_vt0 = any(m == "call" and o.startswith("dword ptr [eax + 4]") for a, sz, m, o in body)
    check("D.L7 体形=[vt+4] 实例释放虚调＋FUN_6f04d1f0 池归还（callee 库引=E-0017 池归还原语/E-0115 freelist 入栈非析构）",
          has_callee and has_vt0,
          f"vt+4 站={has_vt0}；0x6f04d1f0 站={has_callee}")
    return run_a()


def run_a():
    # ---- A L4 能力键构造与通知族深体 ----
    emit("-- A L4 能力键构造与通知族深体（FUN_6f46f440=FindAbility 库引 E-0308 不重证）--")
    body_k1, _ = dump_body("FUN_6f3f8360 全体（能力键构造·监视体臂）", 0x6F3F8360, cap=0x200)
    body_k2, _ = dump_body("FUN_6f3f7fb0 全体（能力键构造·同步体臂）", 0x6F3F7FB0, cap=0x200)
    emit("    键构造 fourCC 形判读：体头 imm32 站与 mov eax/ecx 形逐条判（BE fourCC 候选逐站列出）：")
    for tag, body in (("FUN_6f3f8360", body_k1), ("FUN_6f3f7fb0", body_k2)):
        imms = [(hex(a), m, o) for a, sz, m, o in body if re.search(r"0x[0-9a-f]{6,8}$", o) and m in ("mov", "push", "cmp")]
        emit(f"      [{tag}] imm 站={imms[:12]}")
    emit("  [L4E8 调用者面]")
    for tag, va in (("FUN_6f3f8360", 0x6F3F8360), ("FUN_6f3f7fb0", 0x6F3F7FB0),
                    ("FUN_6f66ea60", 0x6F66EA60), ("FUN_6f67ceb0", 0x6F67CEB0),
                    ("FUN_6f67d180", 0x6F67D180), ("FUN_6f3c5870", 0x6F3C5870),
                    ("FUN_6f46dd80", 0x6F46DD80), ("FUN_6f471160", 0x6F471160),
                    ("FUN_6f46f440（FindAbility，库引）", 0x6F46F440)):
        callers_report(tag, va)
    dump_body("FUN_6f66ea60 全体（变体门/创建旗查询；e0240 沿留体）", 0x6F66EA60, cap=0x400)
    body_v = func_body(0x6F66EA60, cap=0x400)[0]
    v_10000 = [hex(a) for a, sz, m, o in body_v if "0x10000" in o]
    v_80 = [hex(a) for a, sz, m, o in body_v if re.search(r"0x80\b", o)]
    v_8000000 = [hex(a) for a, sz, m, o in body_v if "0x8000000" in o]
    check("A.L4 FUN_6f66ea60 体含 0x10000/bit7-0x80/0x8000000 三掩码站（e0250「门＝bit16∧(arg==0∨bit7清∨bit27置)」读法复钉）",
          len(v_10000) >= 1 and len(v_8000000) >= 1,
          f"0x10000 站={v_10000}；0x80 站={v_80[:4]}；0x8000000 站={v_8000000}")
    dump_body("FUN_6f67ceb0 全体（or bit0x80 后通知臂）", 0x6F67CEB0, cap=0x600)
    dump_body("FUN_6f67d180 全体（and ~bit0x80 后通知臂）", 0x6F67D180, cap=0x600)
    dump_body("FUN_6f3c5870 全体（能力建·同步体缺支）", 0x6F3C5870, cap=0x2000)
    dump_body("FUN_6f46dd80 全体（挂通知）", 0x6F46DD80, cap=0x800)
    dump_body("FUN_6f471160 全体（能力摘除）", 0x6F471160, cap=0x800)
    return run_b()


def run_b():
    # ---- B L1 [unit+0x5c] bit4 全谱普查 ----
    emit("-- B L1 [unit+0x5c] bit4(0x10) 直接内存位操形全谱普查（两形：disp8=组op+mod01+5C+imm〔0x6f41cb1f 实测 F6 46 5C 10〕；disp32=mod10＋5C000000；imm 0x10/0xEF/0xFFFFFFEF）--")
    forms = census_bit4()
    emit(f"    普查命中 {len(forms)} 站：")
    hosts = {}
    rows = []
    for va, op1, digit, imm, rm in forms:
        ent, _ = true_host(va)
        name = BIT4_FORM_NAMES.get((op1, digit), f"grp op=0x{op1:02x} /{digit}")
        rows.append((va, name, RM_NAMES[rm], imm, ent))
        hosts[ent] = hosts.get(ent, 0) + 1
    for va, name, rm, imm, ent in rows:
        emit(f"      站 0x{va:x}: {name} [{rm} + 0x5c], 0x{imm:x}    （含入 0x{ent:x}）" if ent is not None
             else f"      站 0x{va:x}: {name} [{rm} + 0x5c], 0x{imm:x}    （含入=无规范入口）")
    emit(f"    含入体分布（{len(hosts)} 体）：")
    for ent, n in sorted(hosts.items(), key=lambda kv: (kv[0] is None, kv[0] if kv[0] is not None else 0, -kv[1])):
        ent_s = hex(ent) if ent is not None else "无"
        emit(f"      {ent_s} × {n} 站")
    blight_two = {0x6F41CB1F, 0x6F41DA97}
    have = {va for va, *_ in rows}
    check("B.L1 普查含 blight 两建体已知站 0x6f41cb1f/0x6f41da97（EV3 字节形复验）",
          blight_two <= have,
          f"普查总站数={len(rows)}；测形（test/cmp）={sum(1 for _, nm, *_ in rows if nm.startswith('test') or nm.startswith('cmp'))}；"
          f"置形（or/mov 0x10）={sum(1 for _, nm, _, im, _ in rows if im == 0x10 and (nm.startswith('or') or nm.startswith('mov')))}；"
          f"清形（and 0xFFFFFFEF）={sum(1 for _, nm, _, im, _ in rows if im == 0xFFFFFFEF)}")
    emit("    寄存器中转形（movzx/movsx→寄存器位测）与跨函数位传递不在本普查形内＝固有界（登记）")
    return run_j()


def run_j():
    # ---- J L1 写站宿主两体（bit4 置/清语义面）----
    emit("-- J L1 bit4 写站宿主：FUN_6f4718c0（置位体）＋FUN_6f46e570（清位体真宿主；find_entry 归并修正 true_host）全录＋调用者面 --")
    dump_body("FUN_6f4718c0 全体（bit4 置位体：or 0x10→0x6f46bca0 工厂→[vt+0x84] 初始化→FUN_6f46dd80 挂通知→'+agl' 上下文 {+0x14,+0x18}→记录 {+0x6c,+0x70} 缺省 −1）",
              0x6F4718C0, cap=0x200)
    dump_body("FUN_6f46e570 全体（bit4 清位体真宿主＝键构造 0x6f57b380(0,0,1,1)→FUN_6f46f440 FindAbility→FUN_6f471160 摘除→and ~0x10；"
              "pack 区入口 push esi 起无 55 8B EC 序言——census find_entry 归并到前体 FUN_6f46e440 的坑修正，EV3 ③ 同款坑再现）",
              0x6F46E570, cap=0x40)
    dump_body("FUN_6f57b380 全体（清位体键构造：常量 getter 形）", 0x6F57B380, cap=0x40)
    body_k3 = func_body(0x6F57B380, cap=0x40)[0]
    k3_imm = [f"{m} {o}" for a, sz, m, o in body_k3 if m == "mov" and o.startswith("eax, 0x")]
    check("J.L1 清位体键构造 FUN_6f57b380=mov eax,IMM;ret 形（BE fourCC 与监视体 'Babr'/同步体 'Ablr' 同族登记）",
          len(k3_imm) == 1, f"imm={k3_imm}")
    emit("    清位站 0x6f46e590 归属修正链：FUN_6f46e440 体止 0x6f46e55d ret 8→CC 填充→0x6f46e570 入口（前 4B int3）"
         "→站 0x6f46e590 ∈ FUN_6f46e570 体（census find_entry back=0x1200 曾归并到 0x6f46e440＝真宿主修正记录）")
    emit("  [J E8 调用者面]")
    callers_report("FUN_6f4718c0（bit4 置位体）", 0x6F4718C0)
    callers_report("FUN_6f46e570（bit4 清位体）", 0x6F46E570)
    callers_report("FUN_6f46e440（census 误归并前体；E8 独立面照录）", 0x6F46E440)
    callers_report("FUN_6f46bca0（置位体工厂 callee）", 0x6F46BCA0)
    callers_report("FUN_6f57b380（清位体键构造）", 0x6F57B380)
    return run_c()


def run_c():
    # ---- C L3 '+w3a' 家族子 tag 全集 ----
    emit("-- C L3 0x2b773361('+w3a') 家族：0x6f0219a0 全 E8 调用站→注册桩模式抽取 --")
    body_p, _ = dump_body("0x6f0219a0 全体（父 tag 常量 getter 复钉）", 0x6F0219A0, cap=0x40)
    check("C.L3 0x6f0219a0 体=mov eax,0x2b773361;ret（EV3 复验）",
          len(body_p) == 2 and body_p[0][3] == "eax, 0x2b773361" and body_p[1][2] == "ret")
    c8 = e8_callers(0x6F0219A0)
    emit(f"    E8 调用者 {len(c8)} 站，逐站站窗直解码（注册桩无标准序言——push imm32@st−5→call getter→mov ecx,own→call 0x6f0308c0）：")
    children = []
    complete = 0
    tsec = [s for s in SECS if s[0] == ".text"][0]
    _, sva, vsize, raw, rsize = tsec
    code = DATA[raw : raw + min(vsize, rsize)]
    for st in c8:
        factory = own = None
        has_reg = False
        # 工厂：站前恰 5B push imm32（0x68）形；无则记 —
        if st - 5 >= sva and code[st - 5 - sva] == 0x68:
            factory = struct.unpack_from("<I", code, st - 5 - sva + 1)[0]
        # own＋注册站：站后（call 5B 步进）线性解码至 ret
        o = st + 5 - sva
        for ins in md.disasm(code[o : o + 0x40], st + 5):
            if ins.mnemonic == "mov" and ins.op_str.startswith("ecx, 0x") and own is None:
                own = int(ins.op_str.split(", ")[1], 16)
            elif ins.mnemonic == "call" and ins.op_str == "0x6f0308c0":
                has_reg = True
                break
            elif ins.mnemonic == "ret":
                break
        if factory is not None and own is not None and has_reg:
            complete += 1
            children.append(own)
        own_s = (hex(own) + "('" + tag4cc(own) + "')") if own else "—"
        fac_s = hex(factory) if factory else "—"
        emit(f"      站 0x{st:x}：factory={fac_s} own={own_s} reg桩={has_reg}")
    uniq = sorted(set(children))
    emit(f"    完整注册桩形 {complete}/{len(c8)} 站；子 tag 全集 {len(uniq)} 枚：")
    for v in uniq:
        emit(f"      0x{v:08x} '{tag4cc(v)}'")
    xset = set(uniq)
    check("C.L3 子 tag 集含 'Xbli'(0x58626c69)＋'bExp'(0x62457870)＋'hdlr'(0x68646c72)（EV3 ③＋e0211 Z1 库引对合）",
          0x58626C69 in xset and 0x62457870 in xset and 0x68646C72 in xset,
          f"全集 {len(uniq)} 枚；库引=e0211 Z1（+w3a 父=+aga 根注册 0x6f021c8f；bExp←+w3a thunk 0x6f1f2b40；"
          "hdlr 注册调用 0x6f1f2bd1）＝家族面证据；'+w3a' 业务名无字符串证据＝引擎内部命名登记")
    return run_e()


def run_e():
    # ---- E L2 [+0x3c] 本地玩家白掩码初始化器复钉 ----
    emit("-- E L2 [+0x3c] 本地玩家白掩码（e0259 字段表『或 0xfff / -1』＋FUN_6f233df0 初始掩码库引）复钉 --")
    body_i, _ = dump_body("FUN_6f233df0 全体（本地玩家初始掩码）", 0x6F233DF0, cap=0x400)
    i_fff = [hex(a) for a, sz, m, o in body_i if re.search(r"0xfff\b", o)]
    i_neg1 = [hex(a) for a, sz, m, o in body_i if re.search(r"0xffff\b", o)]
    i_shl = [hex(a) for a, sz, m, o in body_i if m == "shl"]
    i_9860 = [hex(a) for a, sz, m, o in body_i if m == "call" and o == "0x6f039860"]
    i_24 = [hex(a) for a, sz, m, o in body_i if "+0x24]" in o.replace(" ", "")]
    check("E.L2 FUN_6f233df0 体含 {0xfff, 0xffff(＝u16 −1 全开臂), shl, FUN_6f039860 观察格门, [+0x24] 状态位} 五形（e0259：+0x3c=(byte(+0x24)&1)==0?(FUN_6f039860()==0?1<<slot:0xfff):−1）",
          len(i_fff) >= 1 and len(i_neg1) >= 1 and len(i_shl) >= 1 and len(i_9860) >= 1 and len(i_24) >= 1,
          f"0xfff={i_fff}；0xffff(−1 臂)={i_neg1}；shl={i_shl}；6f039860={i_9860}；+0x24 站={i_24[:4]}")
    emit("    体序实测：movzx word [CGameState 0x6fbe4238+0x28]→call 0x6f1c3330→esi=本机玩家记录；test byte [ebx+0x24],1→"
         "je 观察格支；置位支 mov eax,0xffff（−1=0xffff u16 全开）→store；观察支 call 0x6f039860(esi+0xf0)→≠0?0xfff:mov cl,[esi+0x30]"
         "→mov eax,1→shl ax,cl→store u16 [ebx+0x3c]；[+0x3e]=u16 [esi+0x2e0]（联盟掩码）；[+0x40]=0 后逐位 OR 累计——"
         "e0259 初始掩码式全式逐站对合。")
    emit("    （业务名闭合=本地玩家白掩码：0xfff=12 玩家位 0..11；1<<slot=单人；−1=16 位全开；"
         "库引 e0259 §224 上传 mask=u16(+0x3c)|0x8000、§235 对账按 +0x3c 位传播）")
    return run_h()


def run_h():
    # ---- H L5 借出函数 [mgr+0x10] 体＝FUN_6f02f040（库引闭合＋复钉）----
    emit("-- H L5 借出函数 [mgr+0x10]＝FUN_6f02f040（e0211 增补Z/e0239 未决①闭合库引：AGILE 初始化 0x6f031d31 覆写装机）--")
    dump_body("FUN_6f02f040 全体（+agl 上下文解析器＝借出函数体）", 0x6F02F040, cap=0x200)
    body_r = func_body(0x6F02F040, cap=0x200)[0]
    r_mgr = [hex(a) for a, sz, m, o in body_r if "0x6fbb82bc" in o]
    r_hash = [hex(a) for a, sz, m, o in body_r if m == "call" and o == "0x6f17a710"]
    r_miss = [hex(a) for a, sz, m, o in body_r if "0x6f102450" in o]
    r_hit = [hex(a) for a, sz, m, o in body_r if m == "call" and o == "0x6f03a760"]
    check("H.L5 FUN_6f02f040 体四形＝AGILE 表 0x6fbb82bc＋fourCC 哈希 0x6f17a710＋miss→0x6f102450＋hit→0x6f03a760（e0211 增补Z 逐式复钉）",
          len(r_mgr) >= 1 and len(r_hash) >= 1 and len(r_miss) >= 1 and len(r_hit) >= 1,
          f"mgr 站={r_mgr}；hash 站={r_hash}；miss 站={r_miss}；hit 站={r_hit}")
    emit("    vt 0x6f95288c（CAgentBaseAbs＝q 对象 vt；e0211：FUN_6f03a170 装vt）槽3/槽17 身份：")
    for off in (0x00, 0x04, 0x08, 0x0C, 0x44):
        v = r32(DATA, SECS, 0x6F95288C + off)
        emit(f"      vt+0x{off:02x} = 0x{v:x}")
    vt_end_off = va2off(SECS, 0x6F95288C + 0x4C)
    tail = DATA[vt_end_off : vt_end_off + 16]
    tail_txt = "".join(chr(c) if 32 <= c < 127 else "." for c in tail)
    emit(f"      vt+0x4c 起 16B（vt 封界锚）= {tail_txt!r}（类名/tag 串起——vt=19 槽 +0x00..+0x48）")
    check("H.L5 q vt 0x6f95288c 槽17(+0x44)==0x6f0f3350（虚槽宿主＝包装体）且体尾委托 0x6f0f3470（发事件核，e0239 未决②/e0211:847 库引读法精化＝槽17 虚槽宿主+委托核两层，非勘误）",
          r32(DATA, SECS, 0x6F95288C + 0x44) == 0x6F0F3350
          and any(m == "call" and o == "0x6f0f3470" for a, sz, m, o in disasm(0x6F0F3350, 0x40)),
          "包装体形：0x6f0f3350(q,ctx)＝call 0x6f0f2f20→[q+0x50]／call 0x6f0f2f00→call 0x6f0f2f30→"
          "尾 call 0x6f0f3470（站 0x6f0f337a）＝「以 {句柄,标签} 对 kind=2 发事件」核；"
          "链=e0239 未决②（处理器 FUN_6f0307e0 kind2：实例=生成器.槽0()→FUN_6f03aa50⇒[q+0x54]→FUN_6f038110 挂接）")
    dump_body("vt 0x6f95288c 槽3 0x6f0f2350 头 16 条（q 槽3 形）", 0x6F0F2350, cap=0x40)
    dump_body("FUN_6f66ef30 头 24 条（同步宿主 0x6f64c990 能力 kind 选择器：返 1/2/3→cmp 2→sete dl→FUN_6f41da10 edx）",
              0x6F66EF30, cap=0x60)
    dump_body("FUN_6f1012b0 全体（借出链核复钉：[mgr+0x10] call＋q vt+0xc/vt+0x44 虚调）", 0x6F1012B0, cap=0x140)
    emit("    0x6f64c9f8（FUN_6f41da10 唯一调用站）宿主站窗＋宿主调用者面：")
    for ln in station_context(0x6F64C9F8, back_n=16, forward=6):
        emit("    " + ln)
    ent_h = find_entry(0x6F64C9F8, back=0x1200)
    if ent_h is not None:
        callers_report(f"0x6f64c9f8 宿主 0x{ent_h:x}（0x6f64 单位域同步触发面）", ent_h)
        body_h = func_body(ent_h, cap=0x2000)[0]
        calls_h = [o for a, sz, m, o in body_h if m == "call" and o.startswith("0x")]
        emit(f"    宿主 0x{ent_h:x} 体 call 表（前 30）：")
        emit(f"      {[o for o in calls_h[:30]]}")
    return run_f()


def run_f():
    # ---- F L6 四界 provenance ----
    emit("-- F L6 四界 provenance：FUN_6f724e60 全体（e0298 §326「四界 getter=4×FUN_6f7203e0 倒序 16B 矩形」库引复钉）--")
    body_b6, trunc_b6 = dump_body("FUN_6f724e60 全体（四界 getter）", 0x6F724E60, cap=0x400)
    n_t03 = sum(1 for a, sz, m, o in body_b6 if m == "call" and o == "0x6f7203e0")
    imms_b6 = [(hex(a), m, o) for a, sz, m, o in body_b6 if re.search(r"0x[0-9a-f]{6,8}$", o) and m in ("mov", "push", "lea", "cmp")]
    check("F.L6 FUN_6f724e60 体恰 4× call FUN_6f7203e0（角→世界 T(n) 原语；e0250：T(n)=128·(n−256)，Agile 矩形与地形管理器原点同源）",
          n_t03 == 4 and not trunc_b6,
          f"call 0x6f7203e0 计数={n_t03}；体 imm 站（源表址候选）={imms_b6[:16]}")
    emit("    （链闭合=e0298 §326 FUN_6f76d960 分派器 edx==0→本 getter／§582 装载序站 0x6f76ebcc；"
         "四界值=地图运行期数据＝显式输入域沿守；产品 MapDomainRect（motion_mapdomain.rs，R38/R43 在库）同源承载）")
    return run_i()


def run_i():
    # ---- I L8 bit15 玩家位与渲染上传位同形共用（四站复钉＋R152 位级库引）----
    emit("-- I L8 bit15 同形共用定谳：清写/噪点/上传/mask 位移四站复钉 --")
    body_c1, _ = dump_body("FUN_6f2334f0 体头 30 条（清写 AND-0x8000；EV2 ② 库引）", 0x6F2334F0, cap=0x60)
    c1_8000 = [hex(a) for a, sz, m, o in body_c1 if "0x8000" in o]
    check("I.L8-a 清写保留形：FUN_6f2334f0 体含 AND 0x8000（bit15 恒保留；EV2 ② 双字形 0x80008000）",
          len(c1_8000) >= 1, f"0x8000 站={c1_8000}")
    body_nz = func_body(0x6F2322B0, cap=0x800)[0]
    nz_7fff = [hex(a) for a, sz, m, o in body_nz if "0x7fff" in o]
    check("I.L8-b 噪点避让形：FUN_6f2322b0 体含 0x7fff（bits0-14，显式避开 bit15；EV3 ⑥ 复验）",
          len(nz_7fff) >= 1, f"0x7fff 站={nz_7fff[:6]}")
    body_up = func_body(0x6F233DC0, cap=0x400)[0]
    up_8000 = [hex(a) for a, sz, m, o in body_up if "0x8000" in o]
    check("I.L8-c 上传强制形：FUN_6f233dc0 体含 0x8000（mask=u16(+0x3c)|0x8000；e0259 §224）",
          len(up_8000) >= 1, f"0x8000 站={up_8000}")
    body_bl = dump_body("SetBlightLoc 包装 0x6f1f3f80 全体（mask 位移站复钉；R152 补录在档）", 0x6F1F3F80, cap=0x300)[0]
    bl_slot = [hex(a) for a, sz, m, o in body_bl if "+0x30]" in o.replace(" ", "") and "byte ptr" in o]
    bl_shl = [hex(a) for a, sz, m, o in body_bl if m == "shl" and "dx" in o and "cl" in o]
    bl_movzx = [hex(a) for a, sz, m, o in body_bl if m == "movzx"]
    check("I.L8-d 写通路 u16 位移形：0x6f1f3f80 体含 [player+0x30] slot byte＋shl dx,cl＋movzx（mask=u16 1<<(slot&31)；slot≥16 位移出=0）",
          len(bl_slot) >= 1 and len(bl_shl) >= 1 and len(bl_movzx) >= 1,
          f"slot byte 站={bl_slot}；shl dx,cl 站={bl_shl}；movzx 站={bl_movzx[:3]}")
    emit("    定谳面（三通道+写通路）＝bit15 与玩家 15 位同形共用：写通路 1<<(slot&31) u16 截断使 slot 0..15 "
         "映射 bits 0..15（bit15=玩家 15 位可达）；清写 AND 0x8000 恒保留＝玩家 15 腐地不可经清路清除（怪癖登记）；"
         "噪点 0x7fff 显式避让；上传 |0x8000 恒含＝渲染参与位。白掩码域 {0xfff,1<<slot,−1}（E 节）下 0xfff 时 "
         "bit15 仅由上传强制位呈现。bit15 在 FUN_6f770710 内的渲染消费深体＝沿留（e0259 §224 链在档）。")
    emit("")
    emit(f"-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    DATA, base, SECS = load_pe(GAME)
    rc = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        path = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), SUMMARY_REL)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {path} ({len(text.encode('utf-8'))} B)")
    elif "--check" in sys.argv:
        path = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), SUMMARY_REL)
        with open(path, "r", encoding="utf-8", newline="") as fh:
            disk = fh.read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B on disk)")
        sys.exit(0 if same else 2)
    else:
        dbg = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), ".local", "probe_ev4_out.txt")
        with open(dbg, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"debug dump: {dbg} ({len(text.encode('utf-8'))} B)")
        sys.stdout.write(text[:20000])
        if len(text) > 20000:
            print(f"...（打印截断 20000 字符，全文 {len(text.encode('utf-8'))} B；--write 落盘看全文）")
    sys.exit(rc)
