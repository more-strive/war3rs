#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""probe_e0257_atk.py — R2 线A 攻击执行域探针（E-0257）。

读 evidence/raw/out-2026111706*r2-atk-*.json（14 份 raw），机械提取本次登记的锚值，
与期望常量逐项对拍；输出自足摘要文本（stdout）。不改写 raw，不做推断补齐。

用法（仓库根）：
    python -I evidence/parsers/probe_e0257_atk.py > evidence/summaries/e0257-atk-contract.txt
双跑 sha256 必须相同（脚本内全部取值为 raw 直读，无时间/随机/路径依赖）。
"""

import glob
import hashlib
import json
import os
import struct
import sys

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW_GLOB = os.path.join(ROOT, "evidence", "raw", "out-2026111706*r2-atk-*.json")

TARGET_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def load(path):
    with open(path, "r", encoding="utf-8") as f:
        return json.load(f)


def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def iter_calls(doc):
    for r in doc.get("results", []):
        payload = r["result"]["content"][0]["text"]
        yield json.loads(payload)


def index_by_addr(calls):
    """read_bytes: {addr: normalized}; 其它: list 原样。"""
    rb = {}
    ops = []
    for o in calls:
        op = o["operation"]
        par = o.get("parameters") or {}
        if op == "read_bytes":
            nr = o["normalized_result"]
            rb[nr["address"].lower()] = nr
        ops.append((op, par, o.get("normalized_result")))
    return rb, ops


def dwords(nr, count):
    b = bytes.fromhex(nr["bytes_hex"])
    return struct.unpack("<%dI" % count, b[: count * 4])


def ascii_at(nr, offset, length):
    b = bytes.fromhex(nr["bytes_hex"])
    return b[offset : offset + length].decode("latin-1")


def find_pseudo(ops, fn, needle):
    for op, par, nr in ops:
        if op != "batch_decompile":
            continue
        for it in nr["items"]:
            if it["procedure"]["address"].lower() == fn.lower():
                return needle in it.get("pseudocode", "")
    return False


def pseudo_of(ops, fn):
    for op, par, nr in ops:
        if op != "batch_decompile":
            continue
        for it in nr["items"]:
            if it["procedure"]["address"].lower() == fn.lower():
                return it.get("pseudocode", "")
    return ""


def asm_of(ops, fn):
    for op, par, nr in ops:
        if op != "procedure_assembly":
            continue
        if (par or {}).get("procedure", "").lower() == fn.lower():
            return nr
    return ""


def vt_slot(rb, vt, off):
    nr = rb[vt.lower()]
    dw = dwords(nr, len(bytes.fromhex(nr["bytes_hex"])) // 4)
    return dw[off // 4]


def main():
    files = sorted(glob.glob(RAW_GLOB))
    out = []
    w = out.append

    w("E-0257 R2 线A 攻击执行域 摘要（探针 probe_e0257_atk.py 生成，双跑同哈希）")
    w("目标 Game.dll sha256=%s" % TARGET_SHA)
    w("")

    w("[〇] raw 账本（%d 份）" % len(files))
    merged = []
    for p in files:
        doc = load(p)
        calls = list(iter_calls(doc))
        merged.extend(calls)
        subjects = set()
        for r in doc.get("results", []):
            o = json.loads(r["result"]["content"][0]["text"])
            subjects.add(o["subject"]["digest"]["sha256"])
        ok = subjects == {TARGET_SHA}
        w("  %-52s sha256=%s calls=%2d subject=%s"
          % (os.path.basename(p), digest(p)[:16], len(calls), "OK" if ok else "MISMATCH"))
    rb, ops = index_by_addr(merged)
    w("")

    checks = []

    def chk(label, actual, expected):
        checks.append((label, actual, expected, actual == expected))

    # ---- ① 攻击订单族：CAbilityAttack RTTI 链 ----
    w("[一] CAbilityAttack RTTI 直证链")
    td_blk = rb["0x6fb927f8"]
    chk("TD pVFTable@0x6fb92804", hex(dwords(td_blk, 6)[3]), "0x6fa5aa9c")
    chk("TD name@0x6fb9280c", ascii_at(td_blk, 0x14, 20).rstrip("\x00"), ".?AVCAbilityAttack@@")
    col = dwords(rb["0x6fa90770"], 5)
    chk("COL signature/offset/cd", (col[0], col[1], col[2]), (0, 0, 0))
    chk("COL pTypeDescriptor", hex(col[3]), "0x6fb92804")
    chk("COL pClassDescriptor(CHD)", hex(col[4]), "0x6fa90784")
    # COL 紧邻其 CHD：0x6fa90784 = {signature, attributes, numBaseClasses, pBaseArray}
    chd = dwords(rb["0x6fa90770"], 10)
    chk("CHD signature@0x6fa90784", chd[5], 0)
    chk("CHD numBaseClasses", chd[7], 9)
    w("  TD=0x6fb92804 COL=0x6fa90770 CHD=0x6fa90784 vtable=0x6f9addbc（vtable[-1] 引用站）")

    # ---- 七槽对照 CAbilityMove(E-0250) ----
    w("")
    w("[二] vtable 槽对照（CAbilityAttack 0x6f9addbc vs E-0250 CAbilityMove 0x6fa34fd8）")
    slots = {
        0x0A0: ("vt+0xa0 取当前订单 id", "0x6f3f68c0", "同 CAbilityMove（同体，恒 0）"),
        0x254: ("vt+0x254 即时点推入", "0x6f41dc90", "覆写（Move=0x6f41dc90 同值基类槽）"),
        0x25C: ("vt+0x25c 点单推入", "0x6f481720", "覆写（Move=0x6f5e2f00）"),
        0x264: ("vt+0x264 立即推入", "0x6f4817a0", "覆写（Move=0x6f5e2f80）"),
        0x268: ("vt+0x268 队空谓词", "0x6f3fc090", "同 CAbilityMove（同体）"),
        0x300: ("vt+0x300 点插队接受集", "0x6f478ce0", "覆写（Move=0x6f5de360）"),
        0x304: ("vt+0x304 立即插队接受集", "0x6f478c60", "覆写（Move=0x6f5de320）"),
    }
    for off, (label, exp, note) in sorted(slots.items()):
        act = hex(vt_slot(rb, "0x6f9addbc", off))
        chk(label, act, exp)
        w("  +0x%03x -> %s  %s" % (off, act, note))
    w("  附加：+0x2b8(当前武器索引)=%s  +0x2f4/0x2f8/0x2fc=%s/%s/%s"
      % (hex(vt_slot(rb, "0x6f9addbc", 0x2B8)), hex(vt_slot(rb, "0x6f9addbc", 0x2F4)),
         hex(vt_slot(rb, "0x6f9addbc", 0x2F8)), hex(vt_slot(rb, "0x6f9addbc", 0x2FC))))

    # ---- ② 攻击时序五通道 ----
    w("")
    w("[三] 攻击时序五通道（每通道={时间字段, 计时器对象 vt}，setter 体逐站）")
    ch = [
        ("A", "0x6f50ccd0", "+0x9c 值 / +0x98 vt"),
        ("B", "0x6f50cf20", "+0xb0 值 / +0xac vt"),
        ("C", "0x6f50d390", "+0xb8 值 / +0xb4 vt"),
        ("D", "0x6f50ceb0", "+0xc0 值 / +0xbc vt"),
        ("E", "0x6f50d1c0", "+0xc8 值 / +0xc4 vt"),
    ]
    for tag, fn, desc in ch:
        body = pseudo_of(ops, fn)
        has_vt0 = "code *" in body
        chk("时序通道%s 体在档+vt[0] 调用" % tag, bool(body) and has_vt0, True)
        w("  %s %s  %s  vtable[0] 调用=%s" % (tag, fn, desc, has_vt0))
    copy = pseudo_of(ops, "0x6f47f380")
    for src, dst in [("puVar5[0xe]", "+ 0x88"), ("puVar5[0xf]", "+ 0x94"),
                     ("puVar5[0x10]", "+ 0xa0"), ("puVar5[0x11]", "+ 0xdc"),
                     ("puVar5[0x12]", "+ 0xe8"), ("puVar5[0x13]", "+ 0xf4"),
                     ("puVar5[0x14]", "+ 0x100")]:
        chk("武器记录拷贝 %s->%s" % (src, dst), (src in copy and dst in copy), True)
    w("  来源域：基类初始化 FUN_6f47f380 逐武器(i=0,1) 从记录 puVar5(stride 0x68B) 拷贝：")
    w("    +0x88<-rec[0xe] / +0x94<-rec[0xf] / +0xa0<-rec[0x10] / +0xdc<-rec[0x11] / +0xe8<-rec[0x12]")
    w("    +0xf4<-rec[0x13] / +0x100<-rec[0x14]；时序域经 rec[0xb..0xd]、rec[0x15..0x17] 的 setter 槽写入")
    chk("时序 setter 槽形 (+0x154/+0x168/+0x18c)",
        all(s in copy for s in ("+ 0x154", "+ 0x168", "+ 0x18c")), True)

    # ---- ③ 伤害掷算 ----
    w("")
    w("[四] 伤害掷算：CAbilityAttack::GetDamageAmount → 掷骰核 → WidgetDamageData")
    gd = asm_of(ops, "0x6f47b230")
    for needle in ("[EDI + ESI*0x4 + 0xac]", "[EDI + ESI*0x4 + 0xa0]",
                   "[EDI + ESI*0x4 + 0x94]", "[EDI + ESI*0x4 + 0x88]",
                   "CALL 0x6f678540", "MOV EDX, 0x2", "[EDI + 0x2b8]"):
        chk("GetDamageAmount asm 含 %s" % needle, needle in gd, True)
    w("  实参序（asm 直证，PUSH 逆序）：param1=this[0x88+i*4] param2=this[0x94+i*4]")
    w("    param3=this[0xac+i*4]+this[0xa0+i*4] param4=&DAT_6fbb81d8(=1.0) EDX=2(掷骰表索引)")
    w("  返回前夹取：结果与 0.0f 比较，取大（负值归零）")
    roll = asm_of(ops, "0x6f678540")
    chk("掷算核门 base<=0 → \"Bogus request to roll 0 dice\"", "0x6fa4cf38" in roll, True)
    chk("掷算核乘臂 CALL 0x6f0527e0", "CALL 0x6f0527e0" in roll, True)
    dice = pseudo_of(ops, "0x6f1ce740")
    chk("掷骰核 ≤16 颗直加臂", "in_EDX < 0x11" in dice, True)
    chk("掷骰核 RNG 核调用", "FUN_6f199400" in dice, True)
    w("  掷骰核 FUN_6f1ce740(ECX=sides, EDX=dice)：dice≤16 → Σ(r32×sides>>32)（各值∈[0,sides)）；")
    w("    dice>16 → 正态近似（(sides-1)*dice 均值/方差 + sqrt 精化）")
    upper = pseudo_of(ops, "0x6f476f80")
    chk("上层构造 WidgetDamageData", "FUN_6f685690" in upper, True)
    chk("上层取伤害值 FUN_6f47b230", "FUN_6f47b230" in upper, True)
    w("  上层站 FUN_6f476f80（CAbilityAttack::Execute 体）：this+0x2b8 暂存武器索引 → 掷算 →")
    w("    FUN_6f685690(amount, 0x10, ctx, flags(0x100 近战/0x180 远程), this[0xe8+i*4]) 构造伤害包")
    chk("Execute 按 this[0xdc+i*4] switch 分派", "in_ECX + 0xdc + (int)param_2 * 4" in upper, True)

    # ---- ④ 护甲减伤 ----
    w("")
    w("[五] 护甲减伤公式（体级+asm 双层）")
    asm = asm_of(ops, "0x6f64fbf0")
    for needle in ("COMISS XMM0, dword ptr [0x6fbb81d4]", "PUSH 0x6fa4ab40",
                   "CALL 0x6f02a4b0", "CALL 0x6f0527e0", "CALL 0x6f0529d0",
                   "CALL 0x6f052af0", "CMP EAX, ECX", "CMOVG EAX, ECX",
                   "[EAX*0x4 + 0x6fbec2f8]"):
        chk("护甲 asm 含 %s" % needle, needle in asm, True)
    w("  正护甲（armor≥0）：out = 1.0 / (1.0 + armor × DefenseArmor)")
    w("    —— FUN_6f02a4b0(\"DefenseArmor\",0) 取常量 → 乘 armor → 加 1.0([0x6fbb81d8]) → 除法")
    w("  负护甲（armor<0）：idx=min(-(int)armor, 0x14)，out = DAT_6fbec2f8[idx]（表查，±20 夹取）")
    bonus = pseudo_of(ops, "0x6f64d7f0")
    groups = ["DamageBonusSpells", "DamageBonusNormal", "DamageBonusPierce", "DamageBonusSiege",
              "DamageBonusMagic", "DamageBonusChaos", "DamageBonusHero"]
    for g in groups:
        chk("护甲表组 %s" % g, g in bonus, True)
    chk("护甲表查询式 index=armor+class*8", "(&DAT_6fbec368)[param_1 + in_EDX * 8]" in bonus, True)
    chk("Ethereal 七项乱序槽带", "_DAT_6fbec350" in bonus and "_DAT_6fbec364" in bonus, True)
    w("  乘法表：7 伤害类型 × 8 护甲类，基址 0x6fbec368，index = armor_idx + attack_class×8")
    w("    组基址 Spells 0x6fbec328 / Normal 0x6fbec348 / Pierce 0x6fbec368 / Siege 0x6fbec388")
    w("           Magic 0x6fbec3a8 / Chaos 0x6fbec3c8 / Hero 0x6fbec3e8（每组 stride 0x20）")
    w("  惰初始化门 DAT_6fb69e6c（非零才重建；BSS 零镜像=运行期值，禁静态读数当常量）")

    # ---- ⑤ 远程弹道 ----
    w("")
    w("[六] 远程弹道（逻辑面；表现面归 E-0235）")
    chk("CMissile TD name", ascii_at(rb["0x6fb92a28"], 0x0C, 15).rstrip("\x00"), ".?AVCMissile@@")
    mc = dwords(rb["0x6fa90e08"], 5)
    chk("CMissile COL TD", hex(mc[3]), "0x6fb92a2c")
    chk("CMissile vtable[0]", hex(vt_slot(rb, "0x6f9b07d0", 0)), "0x6f0218c0")
    ctor = pseudo_of(ops, "0x6f48dd50")
    chk("CMissile 构造写 vftable", "CMissile::vftable" in ctor and "CBullet::vftable" in ctor, True)
    chk("CMissile 子对象 ProjectilePosition", "ProjectilePosition::vftable" in ctor, True)
    w("  构造 FUN_6f48dd50：CBullet 基 → CBullet::vftable → 内嵌 ProjectilePosition/FloatMini×4 →")
    w("    CMissile::vftable；+0x7c/0x80/0x84=0/-1/-1，+0xa0/0xa4=-1，+0xa8=0")
    gen = pseudo_of(ops, "0x6f6ba7b0")
    chk("弹道生成尾调 FUN_6f6ba5b0", "FUN_6f6ba5b0" in gen, True)
    life = pseudo_of(ops, "0x6f6b3550")
    chk("存活计时键 0xd019f", "0xd019f" in life, True)
    chk("存活常量 BulletDeathTime", "BulletDeathTime" in life, True)
    w("  生成 FUN_6f6ba7b0(fourCC 键, 类型 1/2, 0) → FUN_6f6ba5b0(0,1,obj,0,键,类型)")
    w("  存活 FUN_6f6b3550：vt+0x8c(1,0,1) → 常量 BulletDeathTime → 订阅键 0xd019f")
    chk("远程分支落承伤 vt+0x120", "0x120" in upper, True)
    w("  命中落点（Execute caseD_1/武器类型 1|4）：FUN_6f6b7160 前置 → FUN_6f6ba7b0 生成 →")
    w("    FUN_6f6620e0 应用 → vt+0x120(=CUnit::ReceiveDamage 0x6f67dc40)")

    # ---- ⑥ miss / 闪避 ----
    w("")
    w("[七] miss/闪避判定（三源）")
    chk("Evasion TD name", ascii_at(rb["0x6fba53a8"], 0x10, 21).rstrip("\x00"), ".?AVCAbilityEvasion@@")
    ec = dwords(rb["0x6fab6d9c"], 5)
    chk("Evasion COL TD", hex(ec[3]), "0x6fba53b0")
    chk("Evasion vt+0x158 闪避率查询", hex(vt_slot(rb, "0x6fa26b44", 0x158)), "0x6f5bc6a0")
    chk("Evasion vt+0x164 EvadeAttack", hex(vt_slot(rb, "0x6fa26b44", 0x164)), "0x6f5bc620")
    hub = pseudo_of(ops, "0x6f46f3a0")
    chk("闪避总站遍历能力链", "FUN_6f044150" in hub, True)
    chk("闪避总站调 vt+0x158", "+ 0x158" in hub, True)
    chk("闪避总站调 vt+0x164", "+ 0x164" in hub, True)
    w("  总站 FUN_6f46f3a0：能力链遍历(unit+0x1dc&+0x1e0≠-1, FUN_6f044150 迭代)→")
    w("    每能力 vt+0x158 写回闪避率取最大者→对最优能力 vt+0x164(EvadeAttack)≠0 → 返 1")
    ev = pseudo_of(ops, "0x6f5bc620")
    chk("EvadeAttack 等级门 this[0xf]<1", "in_ECX[0xf] < 1" in ev, True)
    chk("EvadeAttack 随机门", "FUN_6f675f70" in ev, True)
    rate = pseudo_of(ops, "0x6f5bc6a0")
    chk("闪避率查询读 this[0x14]", "in_ECX[0x14]" in rate, True)
    missed = pseudo_of(ops, "0x6f6b7160")
    chk("CMissile::Missed 断言串", "::Missed" in missed, True)
    chk("Missed 源1=FUN_6f6b9570(→闪避总站)", "FUN_6f6b9570" in missed, True)
    chk("Missed 源2=FUN_6f6afe30", "FUN_6f6afe30" in missed, True)
    chk("Missed 源3=ChanceToMiss", "ChanceToMiss" in missed, True)
    chk("闪避总站唯一 caller", "FUN_6f46f3a0" in pseudo_of(ops, "0x6f6b9570"), True)
    w("  CMissile::Missed FUN_6f6b7160：源1 FUN_6f6b9570(→总站) → 源2 FUN_6f6afe30(→FUN_6f46ef50)")
    w("    → 源3 常量 ChanceToMiss + 双方位置地形高差比较（FUN_6f76e560 高低地）")
    w("  断言串：CAbilityEvasion.cpp / CMissile.cpp(0x44) —— RTTI 外第二身份锚")

    # ---- 汇总 ----
    w("")
    w("[八] 断言汇总")
    bad = [c for c in checks if not c[3]]
    w("  共 %d 项，通过 %d，失败 %d" % (len(checks), len(checks) - len(bad), len(bad)))
    for label, act, exp, ok in bad:
        w("  FAIL %s actual=%r expected=%r" % (label, act, exp))
    if bad:
        sys.stdout.write("\n".join(out) + "\n")
        return 1
    w("")
    w("  ∎ 全部断言通过（raw 直读 vs 期望常量逐项对拍）")
    sys.stdout.write("\n".join(out) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
