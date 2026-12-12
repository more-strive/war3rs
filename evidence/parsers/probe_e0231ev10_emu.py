#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0231ev10_emu.py —— WSIM-EV10（对局台账 R243）任务④执行台机械对拍探针。

任务④＝WS29（R242）沿留「FUN_6f0528b0 四操作数调用形（e9e0 站 0x6f10ea55 双栈推）操作数序
候选——机械对拍前不定谳」的位级清账：
  A 组：软减 FUN_6f0528b0／软除 FUN_6f052af0 原语直调（双栈推形＝e9e0 同形）——
        定「arg1=后推位（调用时刻栈顶）」「ret 0x4 只清 1 参」「返 &dst」与
        E-0267 在档 ABI（ecx=&dst,edx=&a,栈=&b）单推形一致性。
  B 组：e9e0 尾链真字节切片 0x6f10ea45..0x6f10ea64（ws16w raw asm 钉值）——
        两次 PUSH＋CALL sub＋CALL div 全真字节执行，5 向量位级对拍链式公式
        *out = (v − clamp) / rate（clamp 值由 EAX 预置注入）。
权威输入＝盘面 Game.dll（sha256 e04d1716…0c3a，只读）＋共享模拟台 uc_emu32.py
（evidence/parsers 在仓共享件）。零进程启动、零 attach、零视觉判读；
指令语义全部由 unicorn 提供，本探针不含自写指令解释。
用法：python -I probe_e0231ev10_emu.py；输出末行「=== 汇计：PASS=n FAIL=0」。
"""
import io
import struct
import sys
from pathlib import Path

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))   # 在仓共享模拟台
from uc_emu32 import Machine, STACK_TOP                     # noqa: E402
from unicorn import x86_const as xr                         # noqa: E402
import unicorn                                              # noqa: E402

DLL = ROOT / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
GAME_DLL_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

OK = [0, 0]


def check(cond, msg):
    OK[0 if cond else 1] += 1
    print("  [%s] %s" % ("PASS" if cond else "FAIL", msg))


def f32bits(x):
    return struct.unpack("<I", struct.pack("<f", x))[0]


def main():
    import hashlib
    sha = hashlib.sha256(DLL.read_bytes()).hexdigest()
    check(sha == GAME_DLL_SHA, "Game.dll sha256=…%s/%s" % (sha[:8], sha[-4:]))

    m = Machine(str(DLL))

    print("=== A. 原语直调（双栈推形：m.call args C 序＝args[0] 落 [esp+4]＝后推位）")
    # A1: FUN_6f0528b0 —— arg1=后推参（pb2），残栈位=先推参（pb1）
    dst = m.alloc(16); m.w32(dst, 0xDEADBEEF)
    pa = m.alloc(16); m.wf(pa, 7.0)          # minuend *EDX
    pb1 = m.alloc(16); m.wf(pb1, 2.0)        # 先推（残栈位）
    pb2 = m.alloc(16); m.wf(pb2, 3.0)        # 后推（arg1 位）
    base_esp = STACK_TOP - 0x100
    eax, esp = m.call(0x6F0528B0, args=(pb2, pb1), ecx=dst, edx=pa)
    r = m.rf(dst)
    check(r == 4.0, "A1 sub *dst=%.6g（期望 7.0−3.0=4.0＝arg1=后推参；若读残栈=5.0）" % r)
    check(eax == dst, "A1 返回 EAX=&dst（0x%08x）" % eax)
    check(esp == base_esp - 4 and m.r32(esp) == pb1,
          "A1 ret 0x4 只清 1 参（esp=base−4 残先推参在顶）")

    # A1b: 单栈推形（E-0267 在档 ABI 复核）
    m.w32(dst, 0xDEADBEEF)
    eax, esp = m.call(0x6F0528B0, args=(pb2,), ecx=dst, edx=pa)
    check(m.rf(dst) == 4.0 and esp == base_esp,
          "A1b 单推形 *dst=4.0＝E-0267 在档 ABI 一致、esp 复位")

    # A2: FUN_6f052af0 除法（双推形：arg1=后推位=分母）
    dst2 = m.alloc(16); m.w32(dst2, 0xDEADBEEF)
    pnum = m.alloc(16); m.wf(pnum, 8.0)
    pjunk = m.alloc(16); m.wf(pjunk, 13.0)
    pden = m.alloc(16); m.wf(pden, 2.0)
    eax, esp = m.call(0x6F052AF0, args=(pden, pjunk), ecx=dst2, edx=pnum)
    r2 = m.rf(dst2)
    check(r2 == 4.0, "A2 div *dst=%.6g（期望 8.0/2.0=4.0＝EDX 分子/arg1 分母；反序=0.25、残栈=0.615）" % r2)
    check(eax == dst2 and esp == base_esp - 4 and m.r32(esp) == pjunk,
          "A2 返回 &dst＋ret 0x4 只清 1 参（残先推参在顶）")

    # A2b: 相等快路（E-0254「除 af0〔相等→1.0f 快路〕」在档复核）
    m.wf(pnum, 5.5); m.wf(pden, 5.5); m.w32(dst2, 0xDEADBEEF)
    m.call(0x6F052AF0, args=(pden, pjunk), ecx=dst2, edx=pnum)
    check(m.rf(dst2) == 1.0, "A2b 分子==分母 → 1.0f 快路（E-0254 在档对合）")

    print("=== B. e9e0 尾链真字节切片 0x6f10ea45..0x6f10ea64（两次 PUSH＋CALL sub＋CALL div 全真字节）")
    VECT = [
        # (v, C, R)                    期望 sub=v−C    期望 div=(v−C)/R
        (7.0, 3.0, 2.0),               # 4.0 / 2.0
        (5.5, 9.25, 0.5),              # -3.75 / -7.5（符号分辨 sub 序）
        (1.0, 1.0, 3.0),               # 0.0 / 0.0
        (6.0, 4.0, 2.0),               # 2.0 / 1.0（div 相等快路）
        (1234.5, 1000.25, 0.25),       # 234.25 / 937.0
    ]
    for (v, C, R) in VECT:
        prov = m.alloc(64)
        m.wf(prov + 0x78, 0.0)      # base（切片不触）
        m.wf(prov + 0x7c, R)        # rate → div 分母残栈参
        m.wf(prov + 0x80, 0.0)      # lower
        m.wf(prov + 0x84, 0.0)      # upper
        pv = m.alloc(16); m.wf(pv, v)
        frame = STACK_TOP - 0x8000
        mu = m.mu
        mu.reg_write(xr.UC_X86_REG_EBP, frame)
        mu.reg_write(xr.UC_X86_REG_ESP, frame - 0x40)
        mu.reg_write(xr.UC_X86_REG_EAX, f32bits(C))   # 切片前站 clamp 结果（[ESI] 读出值）
        mu.reg_write(xr.UC_X86_REG_EBX, pv)           # param_2 原值指针
        mu.reg_write(xr.UC_X86_REG_EDI, prov)
        mu.reg_write(xr.UC_X86_REG_ESI, 0)
        mu.reg_write(xr.UC_X86_REG_MXCSR, 0x1F80)
        m.pending_error = None
        h = mu.hook_add(unicorn.UC_HOOK_CODE,
                        lambda mu_, addr, size, ud: mu_.emu_stop(),
                        begin=0x6F10EA64, end=0x6F10EA64)
        err = None
        try:
            mu.emu_start(0x6F10EA45, 0, 0, 100000)
        except unicorn.UcError as ex:
            err = str(ex)
        mu.hook_del(h)
        if err is None and m.pending_error is not None:
            err = str(m.pending_error)
        if err is not None:
            check(False, "B(v=%g,C=%g,R=%g) 异常 %s" % (v, C, R, err))
            continue
        sub = m.rf(frame - 0x10)
        div = m.rf(frame - 0x14)
        check(sub == v - C, "B(v=%g,C=%g,R=%g) sub=[EBP-0x10]=%.6g（期望 %.6g＝*EDX−栈顶＝v−clamp）"
              % (v, C, R, sub, v - C))
        check(div == (v - C) / R, "B(v=%g,C=%g,R=%g) div=[EBP-0x14]=%.6g（期望 %.6g＝(v−clamp)/rate 残栈链接）"
              % (v, C, R, div, (v - C) / R))

    print("=== C. FUN_6f041a60 关注掩码合成体真字节直跑（选择支方向机械验证）")
    # 手推式：mask = (0x10000<<(b[+0x3f]>>4&7)) | ((高nib==1)<<低nib)
    #        | (bit26[+0x34]?0x10000000:0x20000000)
    #        | (bit25[+0x34]?0x4000000:0x8000000)
    #        | (bit7[+0x3f]?0x1000000:0x2000000)
    def synth(b3f, d34):
        hi = (b3f >> 4) & 7
        lo = b3f & 0xF
        m = 0x10000 << hi
        if ((0x10000 << hi) >> 17) & 1:
            m |= 1 << lo
        m |= 0x10000000 if (d34 >> 26) & 1 else 0x20000000
        m |= 0x4000000 if (d34 >> 25) & 1 else 0x8000000
        m |= 0x1000000 if (b3f >> 7) & 1 else 0x2000000
        return m

    VECT2 = [
        (0x00, 0x00000000, 0x2A010000),  # 全零：三支全走 0 支（bit29/bit27/bit25）＋键域 0x10000
        (0x35, 0x00000000, 0x2A080000),  # 高 nib=3（bit17 项=0）键域 0x80000
        (0x14, 0x00000000, 0x2A020010),  # 高 nib=1→bit17 项=1<<4；键域 0x20000
        (0x80, 0x06000000, 0x15010000),  # bit26/25=1→0x10000000/0x4000000；bit7=1→0x1000000
        (0x91, 0x06000000, 0x15020002),  # 高 nib=1＋低 nib=1＋bit7=1
    ]
    for (b3f, d34, want) in VECT2:
        req = m.alloc(64)
        m.w32(req, 0)
        m.mu.mem_write(req + 0x3F, bytes([b3f]))
        m.w32(req + 0x34, d34)
        eax, _ = m.call(0x6F041A60, args=(), ecx=req)
        check(eax == want, "C(req+3f=%02x,+34=%08x) EAX=0x%08x（手推式期望 0x%08x）"
              % (b3f, d34, eax, synth(b3f, d34) if eax == want else want))

    print("=== 汇计：PASS=%d FAIL=%d" % (OK[0], OK[1]))
    sys.exit(0 if OK[1] == 0 else 1)


if __name__ == "__main__":
    main()
