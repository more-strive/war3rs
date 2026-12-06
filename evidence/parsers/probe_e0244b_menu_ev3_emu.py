# -*- coding: utf-8 -*-
"""
probe_e0244b_menu_ev3_emu.py — E-0244 事实③ 勘误裁决（MENU-EV3 Q1）uc_emu32 真字节向量（2026-12-06）
让 unicorn 执行盘面 Game.dll 六个链位体真指令流（S 段静态钉值的行为面仲裁）：三全局
（捕获 0x6fbb9d80／接管者 0x6fbb9d8c／活动控件 0x6fbb9d90）八种非零组合＋全零组合逐体
（六体 × 九组合＝54 向量）＋ c9 副派门／c8 激活门专项向量（6 条）。被派目标经合成
对象→合成虚表→哨兵地址 func hook 记录（对象×槽×栈参）。
  E0  模拟台标定（uc_emu32.selftest）＋哨兵台架（三对象三虚表九槽哨兵）
  E1  四纯 helper（ca/cb/cc/cd）九组合：80 非零直取＞90＞8c；全零零派发返 1
  E2  c8 体 FUN_6f09bb60 九组合＋位形：接管激活支（90==0∧[p+0x18]≠0∧8c≠0→[8c vt+0x1c](1)）
      先于派发；派发目标链仍 80＞90＞8c；全零零派发
  E3  c9 体 FUN_6f09bcc0 九组合＋[事件+0x18] 门向量：主派链 80＞90＞8c→[vt+0x3c]；
      副派仅 [事件+0x18]==0 才走：[9d90 vt+0x94]（活控件本体）→[9d90]=0 清站→
      链2（80 else 8c，无 90 项）→[胜者 vt+0x98]
裁决语义（与静态探针互证）：六体生效序一律 捕获＞活动控件＞接管者（80＞90＞8c）；
E-0244 事实③ 原文「80→8c→90」不成立（嵌套 if 误读）。
用法：
  python -I evidence/parsers/probe_e0244b_menu_ev3_emu.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0244b_menu_ev3_emu.py --write    # 自检全过才写摘要，有败即拒写
  python -I evidence/parsers/probe_e0244b_menu_ev3_emu.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import contextlib
import hashlib
import io
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from unicorn import x86_const as xr  # noqa: E402

GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0244b-menu-ev3-emu.txt")
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

STATE = {"pass": 0, "fail": 0}
BUF = []

# 三全局（捕获/接管者/活动控件）
G_CAPTURE = 0x6FBB9D80
G_TAKEOVER = 0x6FBB9D8C
G_ACTIVE = 0x6FBB9D90
# 六链位体（入口, 标签, 主派 vt slot）
BODIES = [
    (0x6F09BB60, "FUN_6f09bb60_c8", 0x38),
    (0x6F09BCC0, "FUN_6f09bcc0_c9", 0x3C),
    (0x6F09BC10, "FUN_6f09bc10_ca", 0x40),
    (0x6F09BC80, "FUN_6f09bc80_cb", 0x44),
    (0x6F09BBD0, "FUN_6f09bbd0_cc", 0x48),
    (0x6F09BD40, "FUN_6f09bd40_cd", 0x4C),
]
SLOTS = [0x1C, 0x38, 0x3C, 0x40, 0x44, 0x48, 0x4C, 0x94, 0x98]
ARGC = {0x1C: 1, 0x38: 1, 0x3C: 1, 0x40: 1, 0x44: 1, 0x48: 1, 0x4C: 1, 0x94: 0, 0x98: 0}

SENT_PAGE = UC.HEAP_BASE + UC.HEAP_SIZE  # 哨兵代码页紧邻合成堆之后


def p(s=""):
    BUF.append(s)


def chk(name, cond, note=""):
    STATE["pass" if cond else "fail"] += 1
    p("  [%s] %s%s" % ("PASS" if cond else "FAIL", name, ("：%s" % note) if note else ""))


class Rig:
    """哨兵台架：三合成对象→三合成虚表→九槽哨兵地址；hook 记录派发 (对象, 槽, 栈参)。"""

    def __init__(self, m):
        self.m = m
        self.log = []
        m.mu.mem_map(SENT_PAGE, 0x1000)
        for i in range(3):  # 0=捕获 1=接管者 2=活动控件
            m.w(SENT_PAGE + 0x100 * i, b"\xc3" * 0x100)
        self.obj = {}
        self.vt = {}
        self.name = {}
        for i, tag in ((0, "CAP"), (1, "TAKE"), (2, "ACT")):
            vt = m.alloc(0x100)
            obj = m.alloc(0x10)
            m.w32(obj, vt)
            self.obj[tag] = obj
            self.vt[tag] = vt
            for slot in SLOTS:
                sent = SENT_PAGE + 0x100 * i + slot
                m.w32(vt + slot, sent)
                self.name[sent] = (tag, slot)
                m.add_func_hook(sent, self._make(slot))

    def _make(self, slot):
        argc = ARGC[slot]

        def fn(mm, argbase):
            sent = mm.mu.reg_read(xr.UC_X86_REG_EIP)
            tag = self.name[sent][0]
            args = [mm.r32(argbase + 4 * i) for i in range(argc)]
            self.log.append((tag, slot, args))
            return argc, 1
        return fn

    def reset(self):
        self.log = []


def build_rig(m):
    rig = Rig(m)
    return rig


def sel3(c, a, t):
    """三级链纯模型：捕获非零直取；否则活动控件非零；否则接管者；全零 None。"""
    return c or a or t


def run_body(m, rig, entry, combo, bits_new, held=0):
    """combo=(cap,act,take) 用对象地址或 0；bits_new=事件+0x18；held=事件+0x14。返回记录。"""
    cap, act, take = combo
    m.w32(G_CAPTURE, rig.obj["CAP"] if cap else 0)
    m.w32(G_TAKEOVER, rig.obj["TAKE"] if take else 0)
    m.w32(G_ACTIVE, rig.obj["ACT"] if act else 0)
    evt = m.alloc(0x40)
    fields = [0x5A5A0000 + i for i in range(16)]
    fields[5] = held        # +0x14
    fields[6] = bits_new    # +0x18
    m.w32(evt, *fields)
    rig.reset()
    eax, _esp = m.call(entry, args=(evt,))
    return eax, list(rig.log), fields, evt


def calls_pretty(rig, m):
    out = []
    for tag, slot, args in rig.log:
        out.append((tag, "0x%02x" % slot, ["0x%08x" % a for a in args]))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()

    p("# E-0244 事实③ 勘误裁决（MENU-EV3 Q1）uc_emu32 真字节向量")
    sha = hashlib.sha256(open(GAME_DLL, "rb").read()).hexdigest()
    chk("E0.sha", sha == EXPECTED_GAME_SHA256, "Game.dll sha256 与在档一致")
    m = UC.Machine(GAME_DLL)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = UC.selftest(m)
    chk("E0.selftest", ok, "uc_emu32 标定自检：%s" % buf.getvalue().strip().split("\n")[-1])
    rig = build_rig(m)
    p("  台架：三对象@%s 三虚表@%s 九槽哨兵@0x%08x..（每对象一页偏移）" %
      (",".join("0x%08x" % rig.obj[t] for t in ("CAP", "TAKE", "ACT")),
       ",".join("0x%08x" % rig.vt[t] for t in ("CAP", "TAKE", "ACT")), SENT_PAGE))

    combos = [("C", "A", "T"), ("C", "A", 0), ("C", 0, "T"), ("C", 0, 0),
              (0, "A", "T"), (0, "A", 0), (0, 0, "T"), (0, 0, 0)]
    selmap = {"C": "CAP", "A": "ACT", "T": "TAKE", 0: None}

    p("\n§E1 四纯 helper（ca/cb/cc/cd）九组合")
    for entry, tag, slot in BODIES[2:]:
        all_ok = True
        rows = []
        for combo in combos + [(0, 0, 0)]:
            eax, calls, _f, _e = run_body(m, rig, entry, combo, bits_new=1)
            want_sel = selmap[sel3(*combo)]
            want = [(want_sel, slot, 1)] if want_sel else []
            got = [(t, s, len(a)) for t, s, a in calls]
            ok = eax == 1 and got == want
            all_ok = all_ok and ok
            rows.append("%s%s→%s" % ("".join(str(x) for x in combo) or "000",
                                     "" if want_sel else "(零派发)",
                                     "%s vt+0x%x" % (want_sel, slot) if want_sel else "[]"))
        # 栈参＝事件指针本体核（C 组合：push 的应是被调事件缓冲指针）
        eax, calls, fields, evt = run_body(m, rig, entry, ("C", 0, 0), bits_new=1)
        arg_ok = len(calls) == 1 and calls[0][2] == [evt]
        chk("E1.%s.grid" % tag, all_ok and arg_ok,
            "九组合＋全零全合（生效序 C＞A＞T；%s）；栈参=事件指针 0x%08x 实证" %
            ("；".join(rows), evt))

    p("\n§E2 c8 体 FUN_6f09bb60（激活支＋派发链）九组合")
    entry = 0x6F09BB60
    all_ok = True
    for combo in combos:
        # 派发门＝[p+0x18] & ~[p+0x14] == 0（新按⊆已按才派发）⇒ held=1/bits=1 过门；
        # 激活门另有 [p+0x18]≠0 项 ⇒ bits 取 1。
        eax, calls, _f, _e = run_body(m, rig, entry, combo, bits_new=1, held=1)
        c, a, t = combo
        want = []
        if not a and t:                       # 激活支：A==0 ∧ 新按≠0 ∧ T≠0
            want.append(("TAKE", 0x1C, 1))    # push 1
        w = selmap[sel3(*combo)]
        if w:
            want.append((w, 0x38, 1))
        got = [(x[0], x[1], len(x[2])) for x in calls]
        act_args_ok = (not calls or calls[0][1] != "0x1c" or calls[0][2] == [1])
        all_ok = all_ok and eax == 1 and got == want and act_args_ok
        chk("E2.c8.%s" % "".join(str(x) for x in combo), eax == 1 and got == want and act_args_ok,
            "C=%s A=%s T=%s →%s" % (bool(c), bool(a), bool(t),
                                    "；".join("%s vt+%s(n=%d)" % g for g in got) or "零派发"))
    eax, calls, fields, evt = run_body(m, rig, entry, (0, 0, "T"), bits_new=0, held=1)
    chk("E2.c8.bits0", eax == 1 and [(x[0], x[1]) for x in calls] == [("TAKE", 0x38)],
        "[事件+0x18]==0 →激活支不触发（无 vt+0x1c），直派接管者 vt+0x38——激活门含新按位实证")
    eax, calls, _f, _e = run_body(m, rig, entry, ("C", "A", "T"), bits_new=0, held=1)
    chk("E2.c8.bits0_cap", eax == 1 and [(x[0], x[1]) for x in calls] == [("CAP", 0x38)],
        "A≠0 时即使 C=0 也无激活支（A 非零短路边）＋捕获直取")

    p("\n§E3 c9 体 FUN_6f09bcc0（主派＋副派门＋清站）九组合与门向量")
    entry = 0x6F09BCC0
    for combo in combos:
        eax, calls, _f, _e = run_body(m, rig, entry, combo, bits_new=1)
        c, a, t = combo
        w = selmap[sel3(*combo)]
        want = [(w, 0x3C, 1)] if w else []
        got = [(x[0], x[1], len(x[2])) for x in calls]
        act_after = m.r32(G_ACTIVE)
        chk("E3.c9.%s" % "".join(str(x) for x in combo), eax == 1 and got == want and act_after == (rig.obj["ACT"] if a else 0),
            "bits=1 →副派整段跳过（含清站）；主派=%s；[9d90] 保持 0x%08x" %
            ("%s vt+0x3c" % w if w else "无", act_after))
    # 副派门向量（[事件+0x18]==0）
    eax, calls, _f, _e = run_body(m, rig, entry, ("C", "A", "T"), bits_new=0)
    got = [(x[0], x[1]) for x in calls]
    chk("E3.c9.sec_CAT", eax == 1 and got == [("CAP", 0x3C), ("ACT", 0x94), ("CAP", 0x98)]
        and m.r32(G_ACTIVE) == 0,
        "副派链＝[9d90 vt+0x94]（活控件本体，零栈参）→[9d90]=0→链2（80 else 8c）胜者 vt+0x98"
        "＝捕获；[9d90] 清零实证（got %s）" % "→".join("%s vt+%s" % g for g in got))
    eax, calls, _f, _e = run_body(m, rig, entry, (0, "A", "T"), bits_new=0)
    got = [(x[0], x[1]) for x in calls]
    chk("E3.c9.sec_0AT", eax == 1 and got == [("ACT", 0x3C), ("ACT", 0x94), ("TAKE", 0x98)]
        and m.r32(G_ACTIVE) == 0,
        "关键位形：主派/副派1＝活动控件；清站后链2 无 90 项 →副派2＝接管者——90 只在主链生效"
        "（got %s）" % "→".join("%s vt+%s" % g for g in got))
    eax, calls, _f, _e = run_body(m, rig, entry, (0, "A", 0), bits_new=0)
    got = [(x[0], x[1]) for x in calls]
    chk("E3.c9.sec_0A0", eax == 1 and got == [("ACT", 0x3C), ("ACT", 0x94)]
        and m.r32(G_ACTIVE) == 0,
        "链2 两零 →副派2 缺席（无接管者）；清站仍执行（got %s）" %
        "→".join("%s vt+%s" % g for g in got))
    eax, calls, _f, _e = run_body(m, rig, entry, ("C", 0, "T"), bits_new=0)
    got = [(x[0], x[1]) for x in calls]
    chk("E3.c9.sec_C0T", eax == 1 and got == [("CAP", 0x3C)] and m.r32(G_ACTIVE) == 0,
        "A==0 →副派整段（含清站）不执行；[9d90] 本为零（got %s）" %
        "→".join("%s vt+%s" % g for g in got))
    eax, calls, _f, _e = run_body(m, rig, entry, (0, 0, 0), bits_new=0)
    chk("E3.c9.allzero", eax == 1 and not calls,
        "三全局全零 →零派发返 1")

    p("\n§E4 ca 体事件镜像核（bc10 写 0x6fb6630c..0x6fb66338 12 dword）")
    eax, calls, fields, evt = run_body(m, rig, 0x6F09BC10, ("C", 0, 0), bits_new=1)
    mirror = m.r32(0x6FB6630C, 12)
    chk("E4.ca_mirror", eax == 1 and mirror == fields[1:13],
        "镜像全等：12 dword [p+4..p+0x30]→[0x6fb6630c..0x6fb66338]（%s…）" %
        ",".join("%08x" % v for v in mirror[:3]))

    text = "\n".join([*BUF, "-- 自检 %d/%d PASS" % (STATE["pass"], STATE["pass"] + STATE["fail"])])
    print(text, end="")
    if args.write:
        if STATE["fail"]:
            print("\n-- 有败，拒写摘要", file=sys.stderr)
            return 1
        with open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("\n-- 摘要已写 %s" % SUMMARY_OUT)
    if args.check:
        want = open(SUMMARY_OUT, "rb").read()
        got = text.encode("utf-8")
        if want != got:
            print("\n-- --check 不一致（在档 %d 字节 vs 本次 %d 字节）" % (len(want), len(got)),
                  file=sys.stderr)
            return 1
        print("\n-- --check 逐字节一致")
    return 0 if STATE["fail"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
