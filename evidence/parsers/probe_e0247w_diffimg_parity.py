#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0247w_diffimg_parity.py —— PROBE-E0247-W 差报像逐 dword 机械对拍探针。

本窗＝ERRATA-BATTLE-W（16cedc0a）沿留②闭账：E-0240 §⑤ 登记差报像
（「36B 差报{12B tag 原样,新,0,0,旧,0,0,-1,-1}」，产品实例
FloatDiffReport::dwords() [u32;9]）对满写窗 0x2C 十一 dword 布局逐 dword
机械对拍。数据源全部在档复读（零 REA job、零执行台、零 War3.exe、零 attach、
零视觉判读）：
- 新面 ws16w（R242）：af00/ace0/ade0/d5d0 全量 asm 槽表机械解码＋e2c0 全量
  asm 实参接线站级机械解析（活值路径 e820 推栈序）；
- 旧面 raw K（E-0240 时代 k-deathgate）：FUN_6f10e820 Ghidra 伪码赋值序机械
  解析（丢 ECX 域指针写站＝R217 已登记 0x6f10e859 在档钉）；
- e820 位级：e0313m emu L1 44B 逐位钉＋R217 勘误登记（e0240.md）语义行；
- 接线钉：probe_e0313m_fhres_ev_emu.py harness args=(pold,pnew,0)＋
  uc_emu32.py reversed(args) 推栈约定（args[0]→被调 [ebp+8]）机械 join；
- 登记面：life.rs dwords() 数组机械解析＋主摘要 §⑤ 文面枚举 token 钉。
零重证面＝EV9/R243 已定谳的满写窗 0x2C 十一 dword 布局（本探针以在档 asm
复读槽表为其对拍支撑，不另立新结论）；勘误裁定材料＝e0240.md 勘误登记
（2026-12-10 FHSTRIP-EV R215/R217）＋e0247.md 勘误注记一（R243）。
用法：probe_e0247w_diffimg_parity.py [--write]；--check 复算
evidence/summaries/e0247w-diffimg-parity.txt 的 sha256 与本探针输出一致
（LF 纯文本，双跑同哈希）。
"""
import io
import sys
import json
import re
import hashlib
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / "evidence" / "raw"
SUM = ROOT / "evidence" / "summaries" / "e0247w-diffimg-parity.txt"

GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_W = "out-20261211224622-ws16w-ev9d-asm-face-i7tz.json"          # R242 EV9d
F_K = "out-20261116142108-parallel-ev-damage-20261116_k-deathgate-lor3.json"  # E-0240 班K
F_EMU_SUM = "evidence/summaries/e0313m-fhres-ev-emu.txt"          # R215 emu L1
F_EMU_PY = "evidence/parsers/probe_e0313m_fhres_ev_emu.py"        # harness 接线
F_UC_PY = "evidence/parsers/uc_emu32.py"                          # 推栈约定
F_MASTER = "evidence/summaries/parallel-ev-damage-20261116_master.txt"  # §⑤ 文面
F_LIFE = "crates/war3/src/world_runtime/receive_damage/life.rs"   # 登记面实例
F_E0240 = "docs/evidence/e0240.md"
F_E0247 = "docs/evidence/e0247.md"
F_EV9SUM = "evidence/summaries/e0231-ev9-static.txt"

PASS = 0
FAIL = 0
LINES = []


def emit(msg):
    LINES.append(msg)


def check(name, ok, detail=""):
    global PASS, FAIL
    if ok:
        PASS += 1
        emit("[PASS] %s%s" % (name, (" — " + detail) if detail else ""))
    else:
        FAIL += 1
        emit("[FAIL] %s%s" % (name, (" — " + detail) if detail else ""))


def load_raw(name):
    return json.loads((RAW / name).read_text(encoding="utf-8"))


def read(rel):
    return (ROOT / rel).read_text(encoding="utf-8", errors="replace")


def file_sha(rel_or_name, raw=False):
    p = (RAW / rel_or_name) if raw else (ROOT / rel_or_name)
    return hashlib.sha256(p.read_bytes()).hexdigest()


def le4(dword):
    """0x5e72656c → 'ler^'（小端字节序机械转写，零手抄）。"""
    return bytes([(dword >> s) & 0xFF for s in (0, 8, 16, 24)]).decode("ascii")


def asm_map(text):
    """'0xADDR: MNEM ops' 行 → {addr: text}（保序）。"""
    out = {}
    for l in text.splitlines():
        l = l.strip()
        if not l or ": " not in l:
            continue
        a, t = l.split(": ", 1)
        if re.fullmatch(r"0x[0-9a-f]+", a):
            out[a] = t.strip()
    return out


W_RE = re.compile(r"^MOV dword ptr \[EBP \+ (-0x[0-9a-f]+)\], (.+)$")
Q_RE = re.compile(r"^MOVDQU xmmword ptr \[EBP \+ (-0x[0-9a-f]+)\], (XMM\d+)$")
X_RE = re.compile(r"^XORPS (XMM\d+), \1$")
L_RE = re.compile(r"^MOV EAX, dword ptr \[EBP \+ (0x8|0xc|0x10)\]$")
LEA_RE = re.compile(r"^LEA (E..), \[EBP \+ -0x30\]$")
PARAM = {"0x8": "param_1", "0xc": "param_2", "0x10": "param_3"}
BASE = -0x30


def report_slots(amap):
    """满写窗 [EBP-0x30..EBP-0x8] 11 dword 槽表机械提取。

    返回 (slots, meta)：slots[i] = (类别, 值/名, 站址)；meta 含基址 LEA、
    cookie 站、异常写站清单。类别＝('imm', dword)／('reg', reg 名)／
    ('param', 'param_N')／('zero', 'XMMn@MOVDQU')。
    """
    slots = {}
    extras = []
    eax_src = None
    xmm_zero = set()
    base = None
    cookie = None
    for a, t in amap.items():
        m = L_RE.match(t)
        if m:
            eax_src = PARAM[m.group(1)]
            continue
        m = X_RE.match(t)
        if m:
            xmm_zero.add(m.group(1))
            continue
        m = W_RE.match(t)
        if m:
            disp = int(m.group(1), 16)
            src = m.group(2)
            if disp == -0x4:
                cookie = (a, t)
                continue
            if BASE <= disp <= -0x8 and (disp - BASE) % 4 == 0:
                i = (disp - BASE) // 4
                if src == "EAX":
                    slots[i] = (("param", eax_src), a)
                elif re.fullmatch(r"E[A-Z]{2}", src):
                    slots[i] = (("reg", src), a)
                elif src.startswith("0x"):
                    slots[i] = (("imm", int(src, 16)), a)
                else:
                    slots[i] = (("reg", src), a)
                continue
            extras.append((a, t))
            continue
        m = Q_RE.match(t)
        if m:
            disp = int(m.group(1), 16)
            x = m.group(2)
            if BASE <= disp <= -0x8 and (disp - BASE) % 4 == 0 and x in xmm_zero:
                i0 = (disp - BASE) // 4
                for k in range(4):
                    slots[i0 + k] = (("zero", "%s@MOVDQU" % x), a)
                continue
            extras.append((a, t))
            continue
        m = LEA_RE.match(t)
        if m:
            base = (a, t)
    return slots, {"base": base, "cookie": cookie, "extras": extras}


def cls_vec(slots, names):
    """槽表 → 语义类向量（11）：imm tag→('tag',v)；imm 0/−1→('const',v)；
    reg ECX→('sem','THIS')；param→('sem','P1/P2/P3')；zero→('const',0)。"""
    vec = []
    for i in range(11):
        (k, v), a = slots[i]
        if k == "imm":
            if v in (0, 0xFFFFFFFF):
                vec.append(("const", v))
            else:
                vec.append(("tag", v))
        elif k == "zero":
            vec.append(("const", 0))
        elif k == "reg":
            vec.append(("sem", names.get(v, v)))
        else:
            vec.append(("sem", names.get(v, v)))
    return vec


def eq_slot(x, y):
    if x[0] != y[0]:
        return False
    return x[1] == y[1]


def cmp_vec(img, canon):
    """像向量 vs 基准向量（基准 11 槽）：逐槽 =/≠，像缺槽单列。"""
    rows = []
    ne = 0
    for i in range(len(img)):
        ok = eq_slot(img[i], canon[i])
        ne += 0 if ok else 1
        rows.append((i, img[i], canon[i], ok))
    missing = list(range(len(img), 11))
    return rows, ne, missing


def fmt_slot(s):
    k, v = s
    if k == "tag":
        return "%s/0x%x" % (le4(v), v)
    if k == "const":
        return "−1" if v == 0xFFFFFFFF else str(v)
    return str(v)


def main():
    jw = load_raw(F_W)
    jk = load_raw(F_K)

    # ============ §0 身份与钉值 ============
    for tag, f in (("ws16w", F_W), ("rawK", F_K)):
        d = json.loads((RAW / f).read_text(encoding="utf-8"))
        subs = {r["result"]["structuredContent"]["subject"]["digest"]["sha256"]
                for r in d["results"]}
        check("S0 %s subject 唯一且=Game.dll" % tag, subs == {GAME_DLL_SHA}, f)
    emit("")
    emit("## 输入钉值（sha256，信息行）")
    for tag, f in (("ws16w", F_W), ("rawK", F_K)):
        emit("PIN %s %s %s" % (tag, file_sha(f, raw=True), f))
    for tag, rel in (("emu_sum", F_EMU_SUM), ("emu_py", F_EMU_PY),
                     ("uc_py", F_UC_PY), ("master", F_MASTER), ("life.rs", F_LIFE)):
        emit("PIN %s %s %s" % (tag, file_sha(rel), rel))

    # ============ §S2 ws16w 四体槽表（先建，供 S1 join） ============
    emit("")
    emit("## S2 ws16w 满写窗槽表（af00/ace0/ade0/d5d0 机械解码）")
    arms_n = {"ECX": "THIS", "param_1": "P1", "param_2": "P2", "param_3": "P3"}
    tables = {}
    body_def = [("af00", 6, "0x6f10af00", arms_n), ("ace0", 7, "0x6f10ace0", arms_n),
                ("ade0", 8, "0x6f10ade0", arms_n), ("d5d0", 3, "0x6f10d5d0", arms_n)]
    for nm, idx, entry, names in body_def:
        amap = asm_map(json.loads(jw["results"][idx]["result"]["content"][0]["text"])
                       ["normalized_result"])
        slots, meta = report_slots(amap)
        tables[nm] = (amap, slots, meta)
        ok_n = len(slots) == 11
        check("S2 %s 满写窗 11 槽全覆盖" % nm, ok_n,
              str(sorted(slots)) if not ok_n else "")
        check("S2 %s 基址 LEA [EBP-0x30] 站" % nm, meta["base"] is not None,
              str(meta["base"]))
        check("S2 %s cookie [EBP-0x4] 站在窗外" % nm, meta["cookie"] is not None
              and not meta["extras"], str(meta["extras"]))
        emit("SLOT %s " % nm + " | ".join(
            "+%x=%s@%s" % (i * 4, fmt_slot(slots[i][0]), slots[i][1])
            for i in range(11)))
    # d5d0 专项
    amap5, slots5, meta5 = tables["d5d0"]
    check("S2 d5d0 值变化门 CMP arg1,[ECX+0x78] 站 0x6f10d5e6（arg1=写前值⇒旧）",
          amap5.get("0x6f10d5e6") == "CMP EAX, dword ptr [ECX + 0x78]"
          and amap5.get("0x6f10d5e0") == "MOV EAX, dword ptr [EBP + 0x8]")
    check("S2 d5d0 报头 orp^/glf`/clf` 三站",
          slots5[0][0] == ("imm", 0x5E70726F) and slots5[1][0] == ("imm", 0x60666C67)
          and slots5[2][0] == ("imm", 0x60666C63))
    check("S2 d5d0 报+0xc=ECX(this)/+0x10=EAX(arg1 旧) 站对 0x6f10d603/06",
          slots5[3][0] == ("reg", "ECX") and slots5[3][1] == "0x6f10d603"
          and slots5[4] == (("param", "param_1"), "0x6f10d606"))
    check("S2 d5d0 尾 −1 双站（+0x24@d610／+0x28@d609）＋MOVDQU 零 ×4 站 0x6f10d617",
          slots5[9][1] == "0x6f10d610" and slots5[10][1] == "0x6f10d609"
          and slots5[5][1] == "0x6f10d617" and slots5[8][1] == "0x6f10d617")
    check("S2 d5d0 直投 vt+0x20 0x6f10d628／走查 CALL 6f10d800 0x6f10d63f",
          amap5.get("0x6f10d628") == "CALL dword ptr [EAX + 0x20]"
          and amap5.get("0x6f10d63f") == "CALL 0x6f10d800")
    # 臂专项
    tgt_pin = {"ace0": ("0x6f10acfc", "MOV ECX, dword ptr [ECX + 0x30]",
                        "0x6f10ad43", "0x6f10ad53"),
               "ade0": ("0x6f10adfc", "MOV ECX, dword ptr [ECX + 0x40]",
                        "0x6f10ae43", "0x6f10ae53")}
    for nm, bit in (("af00", None), ("ace0", 0), ("ade0", 1)):
        amap, slots, meta = tables[nm]
        check("S2 %s 报头 ler^² 双站（0x5e72656c×2）" % nm,
              slots[0][0] == ("imm", 0x5E72656C) and slots[1][0] == ("imm", 0x5E72656C))
        check("S2 %s 报+8=P1(EAX←[ebp+8])／+0x14=P2(EAX←[ebp+0xc])" % nm,
              slots[2][0] == ("param", "param_1")
              and slots[5][0] == ("param", "param_2"))
        if bit is None:
            check("S2 %s 报+0xc/+0x10 双零（自投无归属/位）站 0x6f10af30/37" % nm,
                  slots[3] == (("imm", 0), "0x6f10af30")
                  and slots[4] == (("imm", 0), "0x6f10af37"))
        else:
            ta, tt, call_a, ret_a = tgt_pin[nm]
            check("S2 %s 报+0xc=ECX(this)／+0x10=%d（位）" % (nm, bit),
                  slots[3][0] == ("reg", "ECX") and slots[4][0] == ("imm", bit))
            check("S2 %s 臂目标站 %s=%s＋直投 vt+0x20 %s＋RET 0xc %s"
                  % (nm, ta, tt, call_a, ret_a),
                  amap.get(ta) == tt
                  and amap.get(call_a) == "CALL dword ptr [EAX + 0x20]"
                  and amap.get(ret_a) == "RET 0xc")
            check("S2 %s 报+0x18=P3(EAX←[ebp+0x10])" % nm,
                  slots[6][0] == ("param", "param_3"))
        check("S2 %s 尾 −1 双站（+0x24/+0x28）" % nm,
              slots[9][0] == ("imm", 0xFFFFFFFF)
              and slots[10][0] == ("imm", 0xFFFFFFFF))

    # ============ §S1 e2c0 活值接线（站级） ============
    emit("")
    emit("## S1 e2c0→e820 活值路径实参接线（ws16w item4 站级）＋e820 位级（emu L1）")
    amap2 = asm_map(json.loads(jw["results"][4]["result"]["content"][0]["text"])
                    ["normalized_result"])
    s1 = [("0x6f10e2c6", "MOV EDI, ECX", "this=EDI"),
          ("0x6f10e2cd", "MOV EAX, dword ptr [EDI + 0x78]", "旧值读"),
          ("0x6f10e2d8", "MOV dword ptr [EBP + -0x4], EAX", "旧值存 [EBP-0x4]"),
          ("0x6f10e2d0", "LEA ESI, [EDI + 0x78]", "ESI=&域值槽"),
          ("0x6f10e30c", "MOV dword ptr [ESI], EAX", "域值槽=钳后新值"),
          ("0x6f10e30a", "MOV ECX, EDI", "e820 ECX=域对象"),
          ("0x6f10e30e", "LEA EAX, [EBP + -0x4]", "EAX=&旧值槽"),
          ("0x6f10e311", "PUSH 0x0", "第3参 监听者=0"),
          ("0x6f10e313", "PUSH EAX", "第2参 &旧值槽"),
          ("0x6f10e314", "PUSH ESI", "第1参 &域值槽(新)"),
          ("0x6f10e315", "CALL 0x6f10e820", "差报发布")]
    for a, t, why in s1:
        check("S1 e2c0 %s=%s（%s）" % (a, t, why), amap2.get(a) == t,
              str(amap2.get(a)))
    live_arg1 = "NEW"   # 推栈序：最后推=第1参=&域值槽，且域值槽已写钳后新值
    live_arg2 = "OLD"
    emit("JOIN e2c0 推栈序 {0x0,&旧槽,&新域} ⇒ e820 [ebp+8]=&新值域／"
         "[ebp+0xc]=&旧值槽／[ebp+0x10]=0（活值路径）")
    # e820 位级载荷
    emu_txt = read(F_EMU_SUM)
    m = re.search(r"载荷 44B 逐位=([0-9a-f]+)", emu_txt)
    check("S1 emu L1 44B 载荷行在档", m is not None)
    payload = bytes.fromhex(m.group(1))
    check("S1 emu 载荷 44B/11 dword", len(payload) == 44 and len(payload) // 4 == 11)
    pw = [int.from_bytes(payload[i * 4:i * 4 + 4], "little") for i in range(11)]
    check("S1 emu 报头 orp^/ler`/dlr` 逐位",
          pw[0] == 0x5E70726F and pw[1] == 0x6072656C and pw[2] == 0x60726C64
          and le4(pw[0]) == "orp^" and le4(pw[1]) == "ler`" and le4(pw[2]) == "dlr`")
    check("S1 emu 域指针@+0xc／尾 −1×2／中段 0×3",
          pw[3] == 0x100003F0 and pw[9] == 0xFFFFFFFF and pw[10] == 0xFFFFFFFF
          and pw[6] == 0 and pw[7] == 0 and pw[8] == 0)
    # R217 旧/新 hex → 槽位机械定位
    e240 = read(F_E0240)
    mr = re.search(r"emu L1 旧=(0x[0-9A-Fa-f]+)[=＝]1\.5f、新=(0x[0-9A-Fa-f]+)[=＝]2\.5f", e240)
    ok_r = mr is not None and int(mr.group(1), 16) in pw and int(mr.group(2), 16) in pw
    pos_old = pw.index(int(mr.group(1), 16)) if ok_r else -1
    pos_new = pw.index(int(mr.group(2), 16)) if ok_r else -1
    check("S1 R217 行 旧/新 hex 在载荷中定位＝槽4/槽5（harness 接线序）",
          ok_r and pos_old == 4 and pos_new == 5,
          "old@%d new@%d" % (pos_old, pos_new))
    # harness 接线钉
    emu_py = read(F_EMU_PY)
    uc_py = read(F_UC_PY)
    check("S1 harness args=(pold,pnew,0)（[ebp+8]=&旧 1.5f）在档",
          "rig.call(FUN_DIFFPUB, args=(pold, pnew, 0), ecx=domain)" in emu_py
          and "rig.m.wf(pold, 1.5)" in emu_py and "rig.m.wf(pnew, 2.5)" in emu_py)
    check("S1 uc_emu32 reversed(args) 推栈约定（args[0]→[ebp+8]）在档",
          "for v in reversed(args):" in uc_py)
    emit("JOIN harness args=(pold,pnew,0)＋载荷 old@槽4/new@槽5 ⇒ e820 存储行为"
         "＝*第1参→+0x10／*第2参→+0x14（接线无关）；活值路径两参对调 ⇒ "
         "活满写窗语义＝新@+0x10／旧@+0x14（与 R217 勘误行旧/新命名相反）")

    # ============ §S1b rawK e820 伪码赋值序 ============
    nk = json.loads(jk["results"][0]["result"]["content"][0]["text"])["normalized_result"]
    it820 = next((it for it in nk["items"] if it["address"] == "0x6f10e820"), None)
    check("S1b rawK e820 体在档", it820 is not None)
    pc = it820["pseudocode"]
    raw_assigns = re.findall(r"^\s*(local_[0-9a-f]+) = (.+?);", pc, re.M)
    cookie_as = [a for a in raw_assigns if a[0] == "local_8"]
    assigns = [a for a in raw_assigns if a[0] != "local_8"]
    check("S1b 伪码 cookie 赋值恰一站（local_8＝DAT_6fb6a774 ^ 栈锚）",
          len(cookie_as) == 1 and "DAT_6fb6a774" in cookie_as[0][1])
    expect = [("local_34", "0x5e70726f"), ("local_30", "0x6072656c"),
              ("local_2c", "0x60726c64"), ("local_24", "*param_1"),
              ("local_1c", "0"), ("local_18", "0"), ("local_20", "*param_2"),
              ("local_14", "0"), ("local_c", "0xffffffff"),
              ("local_10", "0xffffffff")]
    check("S1b e820 伪码赋值序十站逐条", assigns == expect, str(assigns))
    decls = set(re.findall(r"^\s*(local_[0-9a-f]+);", pc, re.M))
    check("S1b 伪码 local_28（标签槽+0xc）无声明＝写站缺席（R217 ①域指针槽缺失）",
          "local_28" not in decls and "local_28" not in dict(assigns))
    check("S1b 伪码 cookie DAT_6fb6a774＋直投 vt+0x20(&local_34)＋走查 d800(&local_34)",
          "DAT_6fb6a774" in pc and "(*param_3 + 0x20))(&local_34)" in pc
          and "FUN_6f10d800(&local_34)" in pc)
    emit("JOIN 伪码赋值呈现序 {tags,新,0,0,旧,0,−1,−1}＝§⑤ 文面枚举来源"
         "（R217 ②槽位漂移伪影机械复现）；标签槽基址 local_34 系 Ghidra 标签漂移，"
         "真基址 EBP-0x30（R217 已登记）")

    # ============ §S3 登记面机械解析 ============
    emit("")
    emit("## S3 登记面（E-0240 §⑤ 9 dword 像）机械解析")
    life = read(F_LIFE)
    tagm = re.search(r"pub const TAG: \[u32; 3\] = \[([^\]]+)\]", life)
    tagv = [int(x.strip().replace("_", ""), 16) for x in tagm.group(1).split(",")]
    check("S3 life.rs TAG 常量三元＝emu 报头逐位", tagv == pw[0:3], str(tagv))
    dwm = re.search(r"pub fn dwords\(&self\) -> \[u32; 9\] \{(.*?)\n    \}", life, re.S)
    body = dwm.group(1)
    toks = [t.strip() for t in body[body.index("[") + 1:body.rindex("]")].split(",")
            if t.strip()]
    IMG9 = []
    for t in toks:
        if t == "Self::TAG[0]":
            IMG9.append(("tag", tagv[0]))
        elif t == "Self::TAG[1]":
            IMG9.append(("tag", tagv[1]))
        elif t == "Self::TAG[2]":
            IMG9.append(("tag", tagv[2]))
        elif t == "self.new.to_bits()":
            IMG9.append(("sem", "NEW"))
        elif t == "self.old.to_bits()":
            IMG9.append(("sem", "OLD"))
        elif t == "0":
            IMG9.append(("const", 0))
        elif t == "0xffff_ffff":
            IMG9.append(("const", 0xFFFFFFFF))
        else:
            IMG9.append(("unk", t))
    check("S3 life.rs dwords() 恰 9 项且类别序 {T0,T1,T2,NEW,0,0,OLD,−1,−1}",
          len(IMG9) == 9 and "unk" not in [c for c, _ in IMG9]
          and IMG9[3] == ("sem", "NEW") and IMG9[6] == ("sem", "OLD")
          and IMG9[7] == ("const", 0xFFFFFFFF) and IMG9[8] == ("const", 0xFFFFFFFF),
          str(IMG9))
    master = read(F_MASTER)
    lines = master.splitlines()
    li = next((i for i, l in enumerate(lines) if "36B 差报{12B tag 原样" in l), -1)
    check("S3 主摘要 §⑤ 枚举句在档（行 %d）" % (li + 1), li >= 0)
    enum_items = [s.strip() for s in lines[li].split("{")[1].split("}")[0].split(",")]
    check("S3 §⑤ 枚举串恰 9 项（首项「12B tag 原样」＝tag×3）⇒ 槽计 3+8＝11 "
          "≠「36B」标签（9 dword）＝登记自相矛盾机械成立",
          len(enum_items) == 9 and enum_items[0] == "12B tag 原样"
          and "36B" in lines[li], "items=%d" % len(enum_items))
    IMG11 = [("tag", tagv[0]), ("tag", tagv[1]), ("tag", tagv[2])]
    for s in enum_items[1:]:
        IMG11.append({"新": ("sem", "NEW"), "旧": ("sem", "OLD"),
                      "0": ("const", 0), "-1": ("const", 0xFFFFFFFF)}[s])
    check("S3 §⑤ 文面线性化 11 槽 {T0,T1,T2,NEW,0,0,OLD,0,0,−1,−1}",
          len(IMG11) == 11 and IMG11[3] == ("sem", "NEW")
          and IMG11[6] == ("sem", "OLD") and IMG11[9] == ("const", 0xFFFFFFFF),
          str(IMG11[3:]))
    check("S3 e0240.md 事实面「36B 差报分发」原句在档（登记面锚）",
          "36B 差报分发" in e240)

    # ============ §S4 逐 dword 对拍 ============
    emit("")
    emit("## S4 逐 dword 对拍（像 vs 基准；tag 槽按位值、语义槽按类别）")
    vec5 = cls_vec(slots5, {"ECX": "THIS", "param_1": "OLD"})   # d5d0 arg1=旧（门证）
    vecA = {nm: cls_vec(tables[nm][1], arms_n) for nm in ("af00", "ace0", "ade0")}
    CANON_H = [("tag", pw[0]), ("tag", pw[1]), ("tag", pw[2]),
               ("sem", "PTR"), ("sem", "OLD"), ("sem", "NEW"),
               ("const", 0), ("const", 0), ("const", 0),
               ("const", 0xFFFFFFFF), ("const", 0xFFFFFFFF)]
    CANON_L = list(CANON_H)
    CANON_L[4], CANON_L[5] = ("sem", live_arg1), ("sem", live_arg2)
    check("S4 e820 双基准构造：harness 形（R217 行）old@+0x10/new@+0x14；"
          "活值形（e2c0 join）new@+0x10/old@+0x14",
          CANON_H[4] == ("sem", "OLD") and CANON_L[4] == ("sem", "NEW"))
    for nm, canon in (("harness(R217形)", CANON_H), ("活值(e2c0 join 形)", CANON_L)):
        rows, ne, miss = cmp_vec(IMG9, canon)
        for i, x, y, ok in rows:
            emit("T1[%s] +%s 像=%s 基准=%s %s" % (nm.split("(")[0], hex(i * 4),
                                                  fmt_slot(x), fmt_slot(y),
                                                  "=" if ok else "≠"))
        check("S4 T1 像9 vs e820-%s：tag 前缀 3/3 全等＋6 槽差＋尾 2 槽像缺" % nm,
              ne == 6 and miss == [9, 10]
              and all(eq_slot(IMG9[i], canon[i]) for i in (0, 1, 2)))
    rows, ne, miss = cmp_vec(IMG11, CANON_H)
    check("S4 T2 像11text vs e820-harness：7/11 槽全等（tags+0×2+−1×2）＋4 槽差"
          "（+0xc/+0x10/+0x14/+0x18）", ne == 4 and not miss
          and all(eq_slot(IMG11[i], CANON_H[i]) for i in (0, 1, 2, 7, 8, 9, 10)))
    rows, ne5, miss = cmp_vec(IMG9, vec5)
    emit("T3 像9 vs d5d0：" + "；".join(
        "+%s %s vs %s %s" % (hex(i * 4), fmt_slot(x), fmt_slot(y),
                             "=" if ok else "≠")
        for i, x, y, ok in rows))
    check("S4 T3 像9 vs d5d0 恰 2/9 槽全等（+0 或p^／+0x14 零）", ne5 == 7
          and eq_slot(IMG9[0], vec5[0]) and eq_slot(IMG9[5], vec5[5])
          and not eq_slot(IMG9[1], vec5[1]))
    eqc = {}
    for nm in ("af00", "ace0", "ade0"):
        rows, ne, miss = cmp_vec(IMG9, vecA[nm])
        eqc[nm] = sum(1 for _, _, _, ok in rows if ok)
        emit("T4 像9 vs %s：%d/9 槽全等（" % (nm, eqc[nm]) + "，".join(
            "+%s=%s" % (hex(i * 4), fmt_slot(y)) for i, x, y, ok in rows if ok)
            + "）")
    check("S4 T4 像9 vs 臂族全等数 af00=1/ace0=1/ade0=0（异面挂接直投族）",
          eqc["af00"] == 1 and eqc["ace0"] == 1 and eqc["ade0"] == 0)
    # T5 跨面共形
    for nm in ("af00", "ace0", "ade0", "d5d0"):
        v = vecA[nm] if nm != "d5d0" else vec5
        check("S4 T5 %s 与 e820 共形：0x2C/11 槽＋尾 −1@+0x24/+0x28＋+0x1c/+0x20=0"
              % nm, len(v) == 11 and v[9] == ("const", 0xFFFFFFFF)
              and v[10] == ("const", 0xFFFFFFFF) and v[7] == ("const", 0)
              and v[8] == ("const", 0))
    check("S4 T5 e820/d5d0 +0 同值 orp^ 而 +4/+8 异值（ler`/dlr` vs glf`/clf`）",
          pw[0] == 0x5E70726F == slots5[0][0][1]
          and slots5[1][0][1] != pw[1] and slots5[2][0][1] != pw[2])
    check("S4 T5 臂族 +0/+4='ler^'² ≠ e820 +0/+4（orp^/ler`）",
          vecA["af00"][0] == ("tag", 0x5E72656C) and 0x5E72656C != pw[0]
          and 0x5E72656C != pw[1])

    # ============ §S5 勘误对合与裁定材料 ============
    emit("")
    emit("## S5 勘误对合与裁定材料（命中即引，零重证）")
    for tok in ("44B（11 dword）", "0x6f10e859", "域指针", "旧/新槽位漂移",
                "消费面以 44B 为准"):
        check("S5 e0240.md 勘误登记（R217）token「%s」" % tok, tok in e240)
    e247 = read(F_E0247)
    for tok in ("满写窗＝**0x2C（+0..+0x28 共 11 dword）**", "报 +0xc=this 指针",
                "1/0 位＝报 +0x10", "E-0240 §⑤ 登记 9 dword 像保留为登记面"):
        check("S5 e0247.md 勘误注记一（R243）token「%s」" % tok, tok in e247)
    ev9 = read(F_EV9SUM)
    check("S5 ev9 摘要 G3 行（'ler^'×2 域 join）在档", "ler^" in ev9)
    check("S5 e0313.md L317 活链句「FUN_6f10e820(域,&基,0)」在档（&基=第2栈参侧证）",
          "FUN_6f10e820(域,&基,0)" in read("docs/evidence/e0313.md"))

    # ============ 汇总 ============
    emit("")
    emit("## 对拍定谳")
    emit("1. 「36B/9 dword」量纲＝登记转录标签，与自身枚举（11 项）矛盾；机械载体"
         "＝0x2C/44B/11 dword（R217 已勘误；本探针四体＋emu 逐位复读确认，零矛盾）。")
    emit("2. 像9（life.rs dwords()）vs e820 满写窗＝形变：tag 前缀 3/3 全等＋值域 4 槽"
         "漂移（new@+0xc→真 +0x10、old@+0x18→真 +0x14、域指针槽缺失）＋尾 −1 对位移"
         " −8B（+0x1c/+0x20→真 +0x24/+0x28）＋长度 36B→44B。")
    emit("3. R217 勘误行「*[ebp+8] 旧值 bits、*[ebp+0xc] 新值 bits」＝emu harness 接线序"
         "（args=(pold,pnew,0)）相对读法；活值路径 e2c0 站级推栈序交付 (新,旧) ⇒ "
         "活满写窗语义＝新@+0x10／旧@+0x14（勘误候选，归 E-0240 勘误登记二）。"
         "槽位布局事实（域指针@+0xc／双值槽 +0x10/+0x14／0×3／−1×2）不受影响。")
    emit("4. 像9 vs d5d0＝异构整数孪生（无新值槽、旧@+0x10、+0xc=this；恰 2/9 槽巧合全等）；"
         "vs 臂族（af00/ace0/ade0）＝异面（挂接直投族 tag 块 8B 'ler^'²＋归属/位槽；"
         "值参语义未命名＝沿留）。0x2C 窗＝三形一载体（同尾 −1 对、同 +0x1c/+0x20 零、"
         "同 +0xc 指针类槽），非单一布局。")
    emit("5. §⑤ 登记面勘误已在档（R217＋R243 勘误注记一）；本窗对拍闭 ERRATA-BATTLE-W "
         "沿留②；life.rs/tests 消化归其域窗（本窗仅 tests 注释两行，life.rs 零触碰）。")
    emit("")
    emit("TOTAL pass=%d fail=%d" % (PASS, FAIL))
    return FAIL


if __name__ == "__main__":
    code = main()
    out = "\n".join(LINES) + "\n"
    if "--write" in sys.argv:
        SUM.write_bytes(out.encode("utf-8"))
        h = hashlib.sha256(SUM.read_bytes()).hexdigest()
        print("WROTE %s sha256=%s" % (SUM, h))
    elif "--check" in sys.argv:
        disk = SUM.read_bytes()
        h_disk = hashlib.sha256(disk).hexdigest()
        h_calc = hashlib.sha256(out.encode("utf-8")).hexdigest()
        ok = (disk.decode("utf-8") == out) and h_disk == h_calc
        print("CHECK %s sha256=%s %s" % (SUM, h_disk,
                                         "OK" if ok else "MISMATCH"))
        sys.exit(0 if ok else 1)
    else:
        print(out, end="")
    sys.exit(1 if code else 0)
