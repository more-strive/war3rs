# -*- coding: utf-8 -*-
"""UI/Audio/Render 尾项真字节探针（2026-12-03，纯取证窗；uc_emu32 真字节执行）。

与配套静态探针同一批断言面，用 Unicorn 执行 Game.dll 原字节：
  Q1 域四原语（sticky 语义/增量下发/谓词/观察者 0x67/0x68 注册-摘除-触发）；
  Q2 点击音包装体 b500/b4f0 的标签实参、ac00 层装载分支；
  Q3 深度写应用路 eaa60（块 d0 bit3 → glDepthMask(0)）、ea4d0 变更门/旧值返回、
     eb3c0 变值核、ea2a0 有效位公式。

用法：python -I evidence/parsers/probe_ui_audio_render_tail_emu.py [--summary]
退出码 0=全过；摘要写 evidence/summaries/ui-audio-render-tail-emu.txt。
"""
import hashlib
import os
import struct
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
DLL = os.path.normpath(os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll"))
SUMM = os.path.normpath(os.path.join(HERE, "..", "summaries", "ui-audio-render-tail-emu.txt"))

import uc_emu32
from uc_emu32 import Machine, EmuError

CHECKS = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    if not cond:
        print("FAIL: %s %s" % (name, detail))


def sha256(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


class Rig:
    """一台 Machine + 若干 gadget/桩的记录簿。"""

    def __init__(self):
        self.m = Machine(DLL)
        self.log = []
        self.gadget_fns = {}

    def gadget(self, tag, n=0):
        """堆上 `ret` 小体 + 函数钩：记录 (tag, 栈实参)。"""
        m = self.m
        addr = m.alloc(16)
        m.w(addr, b"\xc3")

        def fn(mm, argbase):
            args = mm.r32(argbase, n) if n else []
            self.log.append((tag, args))
            return n, 0
        self.gadget_fns[tag] = (addr, n)
        m.add_func_hook(addr, fn)
        return addr

    def gadget_ecx(self, tag):
        m = self.m
        addr = m.alloc(16)
        m.w(addr, b"\xc3")

        def fn(mm, argbase):
            self.log.append((tag, [mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)]))
            return 0, 0
        m.add_func_hook(addr, fn)
        return addr

    def take(self, tag):
        out = [e for e in self.log if e[0] == tag]
        self.log = [e for e in self.log if e[0] != tag]
        return out


def mk_obj(m, vt_slots):
    """对象 + vtable：vt_slots = {offset: addr}。"""
    vt = m.alloc(0x200)
    for off, addr in vt_slots.items():
        m.w32(vt + off, addr)
    obj = m.alloc(0x200)
    m.w32(obj, vt)
    return obj, vt


def import_recorder(rig, dll, name, argc, store=None):
    def fn(m, argbase):
        args = m.r32(argbase, argc) if argc else []
        if store is not None:
            store.append((name, args))
        return argc, 0
    rig.m.set_import((dll, name), fn)


def main():
    check("dll:sha256", sha256(DLL) == DIGEST, DIGEST[:16])
    rig = Rig()
    m = rig.m

    # ---------- Q1 四原语（A 族 +0x1d4/+0x1d8/vt+0xf0；B 族 +0x1cc/+0x1d0/vt+0xf4） ----------
    gA = rig.gadget("A", 1)
    gB = rig.gadget("B", 1)
    objA, _ = mk_obj(m, {0xF0: gA})
    m.w32(objA + 0x1D4, 0x2)
    m.w32(objA + 0x1D8, 0x1)
    m.call(0x6F0BE2D0, args=(0x4,), ecx=objA)
    check("setA:merge+delta", m.r32(objA + 0x1D4) == 0x7 and rig.take("A") == [("A", [0x5])],
          "cur=%x log=%s" % (m.r32(objA + 0x1D4), rig.take("A")))
    m.call(0x6F0BE2D0, args=(0x1,), ecx=objA)
    check("setA:unchanged-no-notify", rig.take("A") == [])
    m.call(0x6F0BF2F0, args=(0x4,), ecx=objA)
    check("clearA:delta+sticky", m.r32(objA + 0x1D4) == 0x3 and rig.take("A") == [("A", [0x4])],
          "cur=%x" % m.r32(objA + 0x1D4))
    m.call(0x6F0BF2F0, args=(0x8,), ecx=objA)
    check("clearA:sticky-kept", m.r32(objA + 0x1D4) == 0x3 and rig.take("A") == [])

    objB, _ = mk_obj(m, {0xF4: gB})
    m.w32(objB + 0x1CC, 0x10)
    m.w32(objB + 0x1D0, 0x2)
    m.call(0x6F0BE300, args=(0x20,), ecx=objB)
    check("setB:merge+delta", m.r32(objB + 0x1CC) == 0x32 and rig.take("B") == [("B", [0x22])],
          "cur=%x" % m.r32(objB + 0x1CC))
    m.call(0x6F0BF320, args=(0x10,), ecx=objB)
    check("clearB:delta", m.r32(objB + 0x1CC) == 0x22 and rig.take("B") == [("B", [0x10])],
          "cur=%x" % m.r32(objB + 0x1CC))

    m.w32(objA + 0x1D4, 0x6)
    check("predA:true", m.call(0x6F0BE360, args=(0x2,), ecx=objA)[0] == 1)
    check("predA:false", m.call(0x6F0BE360, args=(0x1,), ecx=objA)[0] == 0)
    check("predB:true", m.call(0x6F0BE380, args=(0x20,), ecx=objB)[0] == 1)
    check("predB:false", m.call(0x6F0BE380, args=(0x4,), ecx=objB)[0] == 0)

    # ---------- Q1 观察者 0x67：注册（setB(8)+vt+8）/ 摘尽（query=0 → clearB(8)） ----------
    g8 = rig.gadget("vt8", 3)
    gN = rig.gadget("noop", 1)
    objO, _ = mk_obj(m, {8: g8, 0xF0: gN, 0xF4: gN})
    m.add_func_hook(0x6F056E00, lambda mm, ab: (2, 0))
    qstate = {"ret": 1}

    def query(mm, ab):
        return 1, qstate["ret"]
    m.add_func_hook(0x6F0566D0, query)
    m.call(0x6F0BF060, args=(0x1111, 0x2222, 1), ecx=objO)
    check("obs67:attach-setbit8", m.r32(objO + 0x1CC) == 8, hex(m.r32(objO + 0x1CC)))
    ev = rig.take("vt8")
    check("obs67:attach-key", ev and ev[0][1] == [0x40090067, 0x1111, 0x2222], str(ev))
    qstate["ret"] = 0
    m.call(0x6F0BF060, args=(0x1111, 0x2222, 0), ecx=objO)
    check("obs67:detach-clear8", m.r32(objO + 0x1CC) == 0, hex(m.r32(objO + 0x1CC)))
    check("obs67:detach-no-fire", rig.take("vt8") == [])

    # ---------- Q1 观察者 0x68：FUN_6f0bf1d0 注册 + FUN_6f0be4f0 触发 ----------
    obj8, _ = mk_obj(m, {8: g8, 0x10: rig.gadget("vt10", 1)})
    m.call(0x6F0BF1D0, args=(0xAA, 0xBB, 1), ecx=obj8)
    ev = rig.take("vt8")
    check("obs68:register-key", ev and ev[0][1] == [0x40090068, 0xAA, 0xBB], str(ev))
    check("obs68:event-object-key", m.r32(0x6FB664BC + 8) == 0x40090068, hex(m.r32(0x6FB664BC + 8)))
    qstate["ret"] = 1
    m.call(0x6F0BE4F0, ecx=obj8)
    ev = rig.take("vt10")
    check("obs68:fire-event-arg", ev and ev[0][1] == [0x6FB664BC], str(ev))
    check("obs68:fire-global-tag", m.r32(0x6FB664C4) == 0x40090068, hex(m.r32(0x6FB664C4)))

    # ---------- Q2 点击音包装体标签 ----------
    labels = []

    def bc20_hook(mm, ab):
        ptr = mm.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        s = mm.r(ptr, 64).split(b"\0", 1)[0].decode("latin1")
        labels.append(s)
        return 0, 0
    m.add_func_hook(0x6F33BC20, bc20_hook)
    m.call(0x6F33B500)
    m.call(0x6F33B4F0)
    check("click:wrapper-labels", labels == ["GlueScreenClick", "InterfaceError"], str(labels))

    # ---------- Q2 ac00 层装载分支（n=2 → 两次 7cc0；实参 0/1） ----------
    calls = {"7c80": 0, "7cc0": []}

    def h7c80(mm, ab):
        calls["7c80"] += 1
        return 0, 2

    def h7cc0(mm, ab):
        calls["7cc0"].append(mm.r32(ab))
        return 1, 0
    m.add_func_hook(0x6F137C80, h7c80)
    m.add_func_hook(0x6F137CC0, h7cc0)
    layer = m.alloc(0x100)
    m.call(0x6F13AC00, args=(0,), ecx=layer, edx=layer)
    check("ac00:n2-two-channel-loads", calls["7c80"] == 1 and calls["7cc0"] == [0, 1], str(calls))
    calls["7c80"] = 0
    calls["7cc0"] = []

    def h7c80_1(mm, ab):
        calls["7c80"] += 1
        return 0, 1
    m.func_hooks[0x6F137C80] = h7c80_1
    m.call(0x6F13AC00, args=(0,), ecx=layer, edx=layer)
    check("ac00:n1-single-load", calls["7c80"] == 1 and calls["7cc0"] == [0], str(calls))

    # ---------- Q3 ea2a0 有效位公式 + eb3c0 变值核 ----------
    f = lambda state, block, bit: m.call(0x6F0EA2A0, args=(bit,), ecx=state, edx=block)[0]
    check("ea2a0:on", f(0x7F, 0, 3) == 1)
    check("ea2a0:block-forces-off", f(0x7F, 8, 3) == 0)
    check("ea2a0:state-bit3-off", f(0x77, 0, 3) == 0)
    check("ea2a0:other-bit", f(0x7F, 4, 2) == 0)

    out = m.alloc(4)
    r1 = m.call(0x6F0EB3C0, args=(8, 0, 3, out), ecx=0x7F, edx=0x7F)[0]
    check("eb3c0:changed+new=off", r1 == 1 and m.r32(out) == 0, "ret=%d out=%d" % (r1, m.r32(out)))
    m.w32(out, 0x55)
    r2 = m.call(0x6F0EB3C0, args=(8, 8, 3, out), ecx=0x7F, edx=0x7F)[0]
    check("eb3c0:same", r2 == 0 and m.r32(out) == 0, "ret=%d" % r2)
    r3 = m.call(0x6F0EB3C0, args=(0, 0, 3, out), ecx=0x77, edx=0x7F)[0]
    check("eb3c0:state-to-off", r3 == 1 and m.r32(out) == 0, "ret=%d" % r3)

    # ---------- Q3 ea4d0 变更门/旧值返回/glDepthMask 实参 ----------
    depth_calls = []
    m.set_import(("OPENGL32.dll", "glDepthMask"), lambda mm, ab: (depth_calls.append(mm.r32(ab)), (1, 0))[1])
    dev = m.alloc(0x600)
    m.w32(dev + 0x574, 0xFFFFFFFF)
    prev = m.call(0x6F0EA4D0, args=(0,), ecx=dev)[0]
    check("ea4d0:first-change", prev == 0xFFFFFFFF and depth_calls == [0] and m.r32(dev + 0x574) == 0,
          "prev=%x calls=%s" % (prev, depth_calls))
    prev = m.call(0x6F0EA4D0, args=(0,), ecx=dev)[0]
    check("ea4d0:same-no-gl", prev == 0 and depth_calls == [0], str(depth_calls))
    prev = m.call(0x6F0EA4D0, args=(1,), ecx=dev)[0]
    check("ea4d0:restore", prev == 0 and depth_calls == [0, 1] and m.r32(dev + 0x574) == 1, str(depth_calls))

    # ---------- Q3 eaa60 全链：状态块 d0 bit3 → glDepthMask(0) ----------
    gl = []
    for name, argc in (("glEnable", 1), ("glDisable", 1), ("glDepthFunc", 1),
                       ("glDrawBuffer", 1), ("glDepthMask", 1)):
        import_recorder(rig, "OPENGL32.dll", name, argc, gl)
    dev2 = m.alloc(0x600)
    m.w32(dev2 + 0x388, 0x7F)
    m.w32(dev2 + 0x504, 0x7F)
    m.w32(dev2 + 0x38C, 0)
    m.w32(dev2 + 0x508, 0)
    m.w32(dev2 + 0x574, 1)
    m.call(0x6F0EAA60, ecx=dev2)
    check("eaa60:no-change-no-gl", gl == [], str(gl))
    m.w32(dev2 + 0x38C, 8)
    m.call(0x6F0EAA60, ecx=dev2)
    check("eaa60:block-bit3-off", [n for n, a in gl] == ["glDepthMask"] and gl[0][1] == [0], str(gl))
    check("eaa60:shadow-synced", m.r32(dev2 + 0x508) == 8, hex(m.r32(dev2 + 0x508)))
    gl[:] = []
    m.w32(dev2 + 0x388, 0x77)
    m.w32(dev2 + 0x504, 0x7F)
    m.w32(dev2 + 0x38C, 0)
    m.w32(dev2 + 0x508, 0)
    m.w32(dev2 + 0x574, 1)
    m.call(0x6F0EAA60, ecx=dev2)
    check("eaa60:state-bit3-off", [n for n, a in gl] == ["glDepthMask"] and gl[0][1] == [0], str(gl))
    gl[:] = []
    m.w32(dev2 + 0x388, 0x7F)
    m.call(0x6F0EAA60, ecx=dev2)
    check("eaa60:re-enable", [n for n, a in gl] == ["glDepthMask"] and gl[0][1] == [1], str(gl))

    passed = sum(1 for _, ok, _ in CHECKS if ok)
    print("PASS %d/%d" % (passed, len(CHECKS)))
    if "--summary" in sys.argv:
        write_summary(passed)
    return 0 if passed == len(CHECKS) else 1


def write_summary(passed):
    lines = [
        "UI/Audio/Render 尾项真字节探针摘要（断言 %d/%d PASS）" % (passed, len(CHECKS)),
        "目标：Game.dll sha256 %s（uc_emu32 真字节执行，不启动进程）" % DIGEST,
        "",
        "## Q1 域四原语与观察者（E-0169 增补）",
        "setA(6f0be2d0)：cur=(cur|sticky|p)；仅值变化时以 old^new 增量 jmp vt+0xf0（真跑：2|1|4=7，增量 5；重复置位零通知）。",
        "clearA(6f0bf2f0)：(~p&cur)|sticky（7 清 4 → 3，增量 4；粘滞位保存）。setB/clearB 同构（+0x1cc/+0x1d0，vt+0xf4）。",
        "谓词 6f0be360(A)/6f0be380(B)：((cur&p)==p) 返回 0/1（四例全对）。",
        "观察者 0x40090067：FUN_6f0bf060 注册 = setB(8)+vt+8(key,p0,p1)（真跑键/两实参全对）；摘除 = 6f056e00→查 6f0566d0=0→clearB(8)。",
        "观察者 0x40090068：FUN_6f0bf1d0 注册走 vt+8；FUN_6f0be4f0 先落全局 0x6fb664c4 再 vt+0x10 fire 事件对象 0x6fb664bc（其 +8=键 0x40090068，真跑断言）。",
        "",
        "## Q2 点击音与层装载（E-0279 增补）",
        "包装体真跑：FUN_6f33b500 → bc20(ecx=\"GlueScreenClick\")；FUN_6f33b4f0 → bc20(ecx=\"InterfaceError\")。",
        "FUN_6f13ac00→6f137c80 返回 2 时两次 6f137cc0（实参 0 与 1）；返回 1 时不走成对装载（分支真跑吻合静态）。",
        "",
        "## Q3 深度写机制（E-0234/E-0291 裁决，真跑）",
        "ea2a0(state,block,bit)：有效位 = ((1<<bit)&~block&state)!=0；bit3 被块 d0 bit3 强制关。",
        "eb3c0 变值核：新块 d0=8（旧 0）→ changed=1 且 out=0；同块→changed=0；state 位3 清→changed=1/out=0。",
        "ea4d0：仅 [dev+0x574] 变化时发 glDepthMask 并回写，返回旧值；真跑 0→1→恢复（调用序 0,1）。",
        "eaa60 全链真跑：状态块 [dev+0x38c] d0 bit3=8 → 唯一 GL 调用 glDepthMask(0)，影子块同步；",
        "  state 位3 清（0x77）同样 glDepthMask(0)；恢复 0x7f → glDepthMask(1)；无变化时零 GL 调用。",
        "结论：『混合趟关深度写』无字节证据；深度写只由 state 位3 与状态块 d0 bit3 掩码合成，契约=保持 bit3=1、块 d0 bit3=0。",
        "",
        "## 未决沿留",
        "菜单趟记录块 d0 实样未采样（是否原版某趟置 bit3）——黑顶因果残余仅此；",
        "ea4d0 的两处 save/restore 外层（6f0f0a90/6f0f0bf0 调用方）未展开。",
        "",
    ]
    text = "\n".join(lines)
    open(SUMM, "w", encoding="utf-8", newline="\n").write(text)
    print("summary sha256:", hashlib.sha256(text.encode("utf-8")).hexdigest())


if __name__ == "__main__":
    sys.exit(main())
