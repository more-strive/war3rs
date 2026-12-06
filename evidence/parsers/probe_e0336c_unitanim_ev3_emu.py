#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0336c_unitanim_ev3_emu.py — E-0336 增补（UANIM-EV3）·真字节执行对拍探针 v1（2026-12-06 UANIM-EV3 取证窗）

对象：testdata\\WarcraftIIIFrozenThrone\\Game.dll（sha256 逐跑断言）。零 REA job、零 War3.exe、零 crates/ 触碰。
三节真字节（uc_emu32，Game.dll 单镜像）：
  K  K4 读法定谳：FUN_6f183a30（精灵序列初始化体）第三参公式＝(入口精灵旗&0x4000000)∨(记录旗&0x800)→8:0，
     且入口清精灵旗 0x4000000、记录旗 &= ~0xac0——钩 FUN_6f12fa70 捕 (ecx, edx, 第三参)。
  D  死亡转移体 FUN_6f65ab50 条件树执行矩阵：三向量投递 id 序（普通/0x10 支/flesh+0x1fc==0x20 链）。
  R  复生体 FUN_6f6a6050 两路执行：arg1=0/1 × FUN_6f6a4f70 桩值 → 捕获 (槽, tag, flag, mode) 序。
替身（旁路）：FUN_6f134be0/FUN_6f1330d0（旗 0x10 保存恢复）、FUN_6f1a2f40（选序→返回 4）、FUN_6f12f500、
  FUN_6f03ed90、FUN_6f633860、FUN_6f6a6740、FUN_6f233bc0、FUN_6f655ee0、FUN_6f470ca0、FUN_6f1e7af0、
  FUN_6f6607d0、FUN_6f631570、FUN_6f03b720、FUN_6f669ca0；精灵/单位 vt 私有副本槽 +0x20/+0x2c/+0xb8/+0x8c/
  +0x90/+0x124/+0x14c/+0xf4/+0x148/+0x130。
对拍：每节带独立模型逐位比对；断言不过不写摘要；无时间戳，双跑同 sha256。
用法：python -I probe_e0336c_unitanim_ev3_emu.py [--write | --check]
"""
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY = os.path.join(ROOT, "evidence", "summaries", "e0336c-unitanim-ev3-emu.txt")
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import uc_emu32 as uc  # noqa: E402
import probe_e0306b_layer_wordtable_emu as rig  # noqa: E402

from unicorn import x86_const as xr  # noqa: E402

OUT, COUNT = [], [0, 0]

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
F_INIT = 0x6F183A30      # 精灵序列初始化体
F_SETSEQ = 0x6F12FA70    # 模型置序入口（捕 第三参）
F_DEATH = 0x6F65AB50     # 死亡转移体
F_DELIVER = 0x6F6747F0   # 单 id 投递原语（钩捕 id）
F_REVIVE = 0x6F6A6050    # 复生体
F_EXCL = 0x6F6A4F70      # 排除表查询（桩控值）


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


def hx(v):
    return "%08x" % (v & 0xFFFFFFFF)


def s32(v):
    v &= 0xFFFFFFFF
    return v - 0x100000000 if v & 0x80000000 else v


class Bench:
    def __init__(self):
        self.m = uc.Machine(GAME)
        self.m.fs_nop()

    def stub(self):
        return self.r_stub()

    def r_stub(self):
        a = self.m.alloc(4)
        self.m.w32(a, 0xC3)  # 裸 ret
        return a


def fs_nop(self):
    """uc_emu32 Machine 补丁：镜像内 FS 域 NOP（6 字节 64 A1/A3 与 7 字节 64 89 0D 两形）。"""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    text_lo, text_hi = 0x6F001000, 0x6F94D000
    base = self.r32(0) if False else None  # 占位
    # 直接扫已映射 .text：Machine 映射按 PE 节——用 read 范围探测
    seg = self.r(text_lo, min(text_hi - text_lo, 0x400000))
    seg = bytes(seg)
    i = 0
    n = 0
    while True:
        j = seg.find(b"\x64", i)
        if j < 0:
            break
        if seg[j + 1:j + 2] in (b"\xa1", b"\xa3") and seg[j + 2:j + 6] == b"\x00\x00\x00\x00":
            self.w(text_lo + j, b"\x90" * 6)
            n += 1
            i = j + 6
        elif seg[j + 1:j + 2] == b"\x89" and seg[j + 2] & 0xC7 == 0x0D and seg[j + 3:j + 7] == b"\x00\x00\x00\x00":
            self.w(text_lo + j, b"\x90" * 7)
            n += 1
            i = j + 7
        else:
            i = j + 1
    return n


uc.Machine.fs_nop = fs_nop


# ═══════════════ K. K4 读法定谳（FUN_6f183a30 第三参） ═══════════════
def sec_k(B):
    say("K. K4 读法定谳：FUN_6f183a30 置序第三参＝(精灵旗&0x4000000)∨(记录旗&0x800) → 8:0；入口清 0x4000000、记录旗 &=~0xac0")
    m = B.m
    captured = []

    def on_setseq(mm, ab):
        captured.append((mm.r32(ab) if False else None,))
        return (1, 0)
    # FUN_6f12fa70(model, edx=seq, push=第三参)：func hook argbase=[esp]→返回址，[ab+4]=第一栈参
    m.add_func_hook(F_SETSEQ, lambda mm, ab: captured.append((mm.r32(ab), mm.mu.reg_read(xr.UC_X86_REG_EDX), mm.r32(ab))) or (1, 0))
    m.add_func_hook(0x6F134BE0, lambda mm, ab: (0, 0))     # 旗 0x10 保存
    m.add_func_hook(0x6F1330D0, lambda mm, ab: (1, 1))     # 旗 0x10 恢复
    m.add_func_hook(0x6F1A2F40, lambda mm, ab: (0, 4))     # 选序 → 序列 4
    m.add_func_hook(0x6F12F500, lambda mm, ab: (0, 0))     # 随机起步置时刻
    m.add_func_hook(0x6F183970, lambda mm, ab: (1, 0))     # 队尾推进体（防串扰）

    vecs = [
        ("K1", 0x04400000, 0x800, 8, 0x00400000, 0x000),
        ("K2", 0x00400000, 0x100, 0, 0x00400000, 0x100),
        ("K3", 0x00000000, 0x900, 8, 0x00000000, 0x100),
    ]
    for name, spr_flags, rec_flags, want3, want_spr_after, want_rec_after in vecs:
        captured.clear()
        S = m.alloc(0x200)
        vt = m.alloc(0x100)
        m.w32(S, vt)
        m.w32(S + 0x28, spr_flags)
        m.w32(S + 0x34, 1)                 # 环深 1
        m.w32(S + 0x35, 0)                 # 头下标 0
        m.w32(S + 0x36, 0)
        cap = 4
        m.w32(S + 0x3C, cap)
        recs = m.alloc(0x1C * cap)
        m.w32(S + 0x40, recs)
        rec = recs
        m.w32(rec, rec_flags)              # +0 记录旗
        m.w32(rec + 4, 0xB)                # +4 首 id（walk）
        m.w32(rec + 8, cap)
        m.w32(rec + 0xC, 1)                # 候选数
        cands = m.alloc(8)
        m.w32(cands, 4)                    # 候选＝媒体序列 4
        m.w32(rec + 0x10, cands)
        # 精灵 vt +0x20/+0x2c 桩
        st = B.r_stub()
        m.w32(vt + 0x20, st)
        m.w32(vt + 0x2C, st)
        # [sprite+0x20] 模型对象（FUN_6f183a30 读它作 ecx 传 FUN_6f12fa70/FUN_6f134be0/恢复体）
        mo = m.alloc(0x40)
        m.w32(S + 0x20, mo)
        m.call(F_INIT, ecx=S)
        got = captured[0] if captured else None
        ok = (got is not None and got[2] == want3
              and m.r32(S + 0x28) == want_spr_after
              and (m.r32(rec) & 0xFFFFFFFF) == want_rec_after)
        check(ok, "%s 旗(精灵=%08x,记录=%03x) → 第三参=%s（真字节 %s）；精灵旗后=%08x（期望 %08x）；记录旗后=%03x（期望 %03x）"
              % (name, spr_flags, rec_flags, want3,
                 "合" if ok else "不合:%r" % (got,),
                 m.r32(S + 0x28), want_spr_after, m.r32(rec), want_rec_after))


# ═══════════════ D. 死亡转移体条件树 ═══════════════
def sec_d(B):
    say("")
    say("D. FUN_6f65ab50(单位, arg0, arg1) 条件树执行矩阵（守卫 0xc00／arg0==0→FUN_6f655ee0／0xD015A→[+0x1fc]==0x20 链→bit4 支→0x200 支→0xD0154→arg1→0xD0155→arg0==0→FUN_6f6607d0）")
    m = B.m
    ids = []
    side = {"pre": 0, "post": 0, "b8": 0, "en_flash": 0}
    m.add_func_hook(F_DELIVER, lambda mm, ab: ids.append(mm.r32(ab)) or (1, 1))
    m.add_func_hook(0x6F46F040, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F655EE0, lambda mm, ab: side.__setitem__("pre", side["pre"] + 1) or (0, 0))
    m.add_func_hook(0x6F470CA0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F1E7AF0, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F6607D0, lambda mm, ab: side.__setitem__("post", side["post"] + 1) or (0, 0))
    m.add_func_hook(0x6F631570, lambda mm, ab: side.__setitem__("en_flash", side["en_flash"] + 1) or (0, 1))
    m.add_func_hook(0x6F03B720, lambda mm, ab: (0, mm.r32(ab)))

    def mk_unit(flags, bit6, f1fc):
        U = m.alloc(0x400)
        vt = m.alloc(0x400)
        m.w(vt, m.r(0x6FA4A704, 0x400))
        m.w32(U, vt)
        m.w32(U + 0x5C, flags)
        m.w32(U + 0x60, bit6 << 6)
        m.w32(U + 0x1FC, f1fc)
        zb = m.alloc(0x20)
        m.w32(vt + 0xB8, B.r_stub() if False else m.alloc(4))  # 占位（真钩见下）
        h = m.alloc(4)
        m.w32(h, 0xC3)
        # +0xb8 桩：返回合成容器指针
        cont = m.alloc(0x40)
        m.w32(vt + 0xB8, h)
        # func hook 形的虚槽不行——改用「site hook＋改内存」复杂；此处用合成小体：mov eax,cont; ret
        body = m.alloc(16)
        m.w(body, b"\xb8" + struct.pack("<I", cont) + b"\xc3")
        m.w32(vt + 0xB8, body)
        return U, cont

    vecs = [
        ("D1", 0x00000000, 0, 0x00, (0, 1), [0xD015A, 0xD0154, 0xD0155], 1, 1),
        ("D2", 0x00000010, 0, 0x00, (1, 1), [0xD015A, 0xD0154, 0xD0156], 0, 0),
        ("D3", 0x00000200, 0, 0x20, (0, 0), [0xD015A, 0xD0159, 0xD0154], 1, 1),
    ]
    for name, flags, bit6, f1fc, args, want_ids, want_pre, want_post in vecs:
        ids.clear()
        side.update(pre=0, post=0, en_flash=0)
        U, cont = mk_unit(flags, bit6, f1fc)
        m.call(F_DEATH, args=args, ecx=U)
        ok = (ids == want_ids and side["pre"] == want_pre and side["post"] == want_post)
        check(ok, "%s 旗=%08x bit6=%d [+0x1fc]=%02x arg=%r → 投递序=%s（期望 %s）；FUN_6f655ee0×%d FUN_6f6607d0×%d（期望 %d/%d）%s"
              % (name, flags, bit6, f1fc, args,
                 [hex(i) for i in ids], [hex(i) for i in want_ids],
                 side["pre"], side["post"], want_pre, want_post,
                 "" if ok else "（0x1000 链=%d）" % side["en_flash"]))


# ═══════════════ R. 复生体 FUN_6f6a6050 两路 ═══════════════
def sec_r(B):
    say("")
    say("R. FUN_6f6a6050(单位, arg0=&浮点, arg1) 两路执行（arg1≠0→+0x8c(0,0,0)→+0x90(4,0,(排除查询==0))；arg1==0→+0x8c(4,(排除查询==0),1)；门 vt+0x13c）")
    m = B.m
    reqs = []
    excl_val = [1]

    def cap_slot(mm, ab):
        reqs.append((mm.r32(ab), mm.r32(ab + 8), mm.r32(ab + 12)))
        return (1, 0)
    m.add_func_hook(0x6F03ED90, lambda mm, ab: (1, 0))
    m.add_func_hook(0x6F633860, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F6A6740, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F233BC0, lambda mm, ab: (0, 1))
    m.add_func_hook(F_EXCL, lambda mm, ab: (0, excl_val[0]))
    m.add_func_hook(0x6F037350, lambda mm, ab: (0, 0))
    m.add_func_hook(0x6F03ED40, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F04E1D0, lambda mm, ab: (2, 0))
    m.add_func_hook(0x6F0527D0, lambda mm, ab: (2, 0))

    def mk_unit(vt13c):
        obj = m.alloc(0x100)          # [0x6fbe4238] OrderTypeReg 单例替身（体只读 [x+0x34]）
        m.w32(0x6FBE4238, obj)
        m.w32(obj + 0x34, m.alloc(0x20))
        U = m.alloc(0x400)
        vt = m.alloc(0x400)
        m.w(vt, m.r(0x6FA4A704, 0x400))
        m.w32(U, vt)
        body = m.alloc(8)
        m.w(body, b"\xb8" + struct.pack("<I", vt13c) + b"\xc3")
        m.w32(vt + 0x13C, body)
        for off in (0x8C, 0x90, 0x124, 0x14C, 0xF4, 0x148, 0x130):
            hh = m.alloc(6)
            m.w(hh, b"\x89\xe0\xc2" + struct.pack("<H", 8))  # mov eax,esp; ret 8（占位——真钩见下）
        # 虚槽捕截：+0x8c/+0x90 用合成体不行——直接 func hook 到 CUnit 原槽体不可靠；
        # 改「site hook 在合成体地址」→ 不必要：把 vt 槽指向合成体，体=「mov eax,[esp+4]…」太复杂。
        # 简化：+0x8c/+0x90 槽各指向独立合成体，体＝记录三参到 scratch 再 ret 12。
        scratch = m.alloc(0x40)
        code = m.alloc(0x30)
        # mov eax,[esp+12]; mov [scratch+8],eax; mov eax,[esp+8]; mov [scratch+4],eax; mov eax,[esp+4]; mov [scratch],eax; mov eax,0; ret 12
        blob = (b"\x8b\x44\x24\x0c" + b"\xa3" + struct.pack("<I", scratch + 8)
                + b"\x8b\x44\x24\x08" + b"\xa3" + struct.pack("<I", scratch + 4)
                + b"\x8b\x44\x24\x04" + b"\xa3" + struct.pack("<I", scratch)
                + b"\x31\xc0" + b"\xc2" + struct.pack("<H", 12))
        m.w(code, blob)
        code2 = m.alloc(0x30)
        sc2 = m.alloc(0x40)
        m.w(code2, blob.replace(struct.pack("<I", scratch), struct.pack("<I", sc2)))
        m.w32(vt + 0x8C, code)
        m.w32(vt + 0x90, code2)
        m.w32(vt + 0x124, m.alloc(4))
        m.w32(m.r32(vt + 0x124), 0xC3)
        for off in (0x124, 0x14C, 0xF4, 0x148):
            body2 = m.alloc(8)
            m.w(body2, b"\x31\xc0\xc2" + struct.pack("<H", 8))
            m.w32(vt + off, body2)
        body0 = m.alloc(6)
        m.w(body0, b"\x31\xc0\xc3")
        m.w32(vt + 0xF4, body0)
        body3 = m.alloc(8)
        m.w(body3, b"\x31\xc0\xc2" + struct.pack("<H", 12))
        m.w32(vt + 0x148, body3)
        body4 = m.alloc(8)
        m.w(body4, b"\x8b\x44\x24\x04\xa3" + struct.pack("<I", scratch + 12) + b"\x31\xc0\xc2" + struct.pack("<H", 8))
        m.w32(vt + 0x130, body4)
        m.w32(U + 0x70, m.alloc(0x40))
        return U, scratch, sc2

    vecs = [
        ("R1", 1.0, 1, 5, ("8c", [0, 0, 0]), ("90", [4, 0, 0]), "+0x8c(0,0,0)→+0x90(4,0,0)"),
        ("R2", 300.0, 0, 0, ("8c", [4, 1, 1]), None, "+0x8c(4,1,1)"),
    ]
    for name, scale, arg1, v470, want_a, want_b, label in vecs:
        excl_val[0] = v470
        U, scratch, sc2 = mk_unit(1)
        val = m.alloc(4)
        m.wf(val, scale)
        m.call(F_REVIVE, args=(val, arg1), ecx=U)
        slots = {"8c": [m.r32(scratch + i * 4) for i in range(3)],
                 "90": [m.r32(sc2 + i * 4) for i in range(3)]}
        ok = slots[want_a[0]] == want_a[1] and (want_b is None or slots[want_b[0]] == want_b[1])
        check(ok, "%s 缩放入参=%r arg1=%d 排除桩=%d → +0x8c=%r +0x90=%r（期望 %s＝%s）"
              % (name, scale, arg1, v470, slots["8c"], slots["90"],
                 ("%s=%r" % want_a) + ("；%s=%r" % want_b if want_b else ""), label))


def main():
    write = "--write" in sys.argv
    chk = "--check" in sys.argv
    say("probe_e0336c_unitanim_ev3_emu — E-0336 增补（UANIM-EV3）真字节执行对拍")
    say("对象 %s" % GAME)
    g = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    check(g == GAME_SHA, "K0 Game.dll sha256=%s" % g)
    B = Bench()
    say("FS 域 NOP：%d 处（6/7 字节两形）" % getattr(B.m, "_fs_nop_count", -1))
    sec_k(B)
    sec_d(B)
    sec_r(B)
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    if COUNT[1]:
        print("\n".join(OUT))
        raise SystemExit("FAIL %d" % COUNT[1])
    blob = ("\n".join(OUT) + "\n").encode("utf-8")
    if write:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else None
        open(SUMMARY, "wb").write(blob)
        if old == blob:
            print("--write 落盘（与既有摘要逐字节一致）")
        else:
            print("--write 落盘 %d B" % len(blob))
    elif chk:
        old = open(SUMMARY, "rb").read()
        if old != blob:
            raise SystemExit("--check 不一致")
        print("--check 逐字节一致")
    else:
        print("\n".join(OUT))


if __name__ == "__main__":
    main()
