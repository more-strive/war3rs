# -*- coding: utf-8 -*-
"""BLIGHT-EV6 真字节执行台探针（uc_emu32 / Game.dll 1.27a）：
  E1 (G3): 执行 0x6f017d60（写 [0x6fbede8c]=-98304.0f）＋FUN_6f7203e0 n=0..511 全域 512 点对拍 128*(n-256)。
  E2 (G2): 执行 FUN_6f02f0e0（kind1 实例回收臂）三情景（refs 1→0 触 dtor／refs 2→1 留存／[q+0x54]==0 早退），
           真字节跑 FUN_6f038510/FUN_6f056240/FUN_6f038110/FUN_6f03aa50 并核实静态 CAgentDestroyEvent 写值与九步序。
  E3 (G1): 执行 FUN_6f0f2f00（零早退／非零+0x108→FUN_6f0f2e50）＋FUN_6f0f2e50（case 5 写 [sub+0x48]＋越界 kind=6 跳过）。

用法：
  python -I evidence/parsers/probe_e0278_blight_ev6_emu.py          # 自检
  python -I evidence/parsers/probe_e0278_blight_ev6_emu.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0278_blight_ev6_emu.py --check  # 校验盘面摘要字节一致

零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

from probe_e0324_doodad_audio_static import GAME_DLL_SHA256
from uc_emu32 import Machine, xr

SUMMARY_REL = os.path.join("evidence", "summaries", "blight-ev6-emu.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


def run():
    sha = hashlib.sha256(open(GAME, "rb").read()).hexdigest()
    emit("== BLIGHT-EV6 真字节执行台对拍（uc_emu32；Game.dll 1.27a）==")
    emit(f"Game.dll sha256 = {sha}")
    check("S0.Game.dll sha256", sha == GAME_DLL_SHA256)

    # ---- E1: G3 0x6f017d60 -> [0x6fbede8c] & FUN_6f7203e0 n=0..511 ----
    emit("-- E1 (G3) 写站 thunk 0x6f017d60＋T 原语 FUN_6f7203e0 全域 n=0..511 真字节对拍 --")
    m1 = Machine(GAME)
    m1.call(0x6F017D60)
    c_bits = m1.r32(0x6FBEDE8C)
    c_f = struct.unpack("<f", struct.pack("<I", c_bits))[0]
    emit(f"  0x6f017d60 执行后 [0x6fbede8c] = 0x{c_bits:08x} ({c_f})")
    check("E1.a 0x6f017d60 写入 [0x6fbede8c] == 0xc7c00000 (-98304.0f)", c_bits == 0xC7C00000)

    out_buf = m1.alloc(16)
    mismatches = []
    anchors = {}
    for n in range(512):
        eax, _ = m1.call(0x6F7203E0, ecx=out_buf, edx=n)
        got = m1.r32(out_buf)
        want = struct.unpack("<I", struct.pack("<f", float(128 * (n - 256))))[0]
        if got != want or eax != out_buf:
            mismatches.append((n, hex(got), hex(want), hex(eax)))
        if n in (0, 1, 128, 255, 256, 257, 384, 511):
            anchors[n] = (hex(got), struct.unpack("<f", struct.pack("<I", got))[0])
    emit(f"  FUN_6f7203e0 n=0..511：失配={len(mismatches)} 锚点={anchors}")
    check("E1.b FUN_6f7203e0 n=0..511 全部 512 点与 128*(n-256) 0 ULP 逐位相等", len(mismatches) == 0)

    # ---- E2: G2 FUN_6f02f0e0 kind1 回收臂三情景真字节运行 ----
    emit("-- E2 (G2) FUN_6f02f0e0 kind1 回收臂九步链真字节对拍（三情景） --")
    m2 = Machine(GAME)
    trace = []
    st_dtor = m2.alloc(16)
    st_slot4 = m2.alloc(16)
    st_slot13 = m2.alloc(16)
    m2.w(st_dtor, b"\xc3")
    m2.w(st_slot4, b"\xc2\x04\x00")
    m2.w(st_slot13, b"\xc3")
    vt = m2.alloc(0x40)
    m2.w32(vt + 0x00, st_dtor)
    m2.w32(vt + 0x10, st_slot4)
    m2.w32(vt + 0x34, st_slot13)

    q_obj = m2.alloc(0x80)
    inst = m2.alloc(0x80)
    req_pair = m2.alloc(16)
    m2.w32(req_pair + 0, 0x11)
    m2.w32(req_pair + 4, 0x2B61676C)

    def hk_resolve(m, ab):
        ecx = m.mu.reg_read(xr.UC_X86_REG_ECX)
        edx = m.mu.reg_read(xr.UC_X86_REG_EDX)
        trace.append(("resolve", ecx, edx))
        return 0, q_obj

    def hk_slot4(m, ab):
        ecx = m.mu.reg_read(xr.UC_X86_REG_ECX)
        arg0 = m.r32(ab)
        trace.append(("vt_slot4", ecx, arg0, m.r32(0x6FB5973C), m.r32(0x6FB59744)))
        return 1, 0

    def hk_slot13(m, ab):
        trace.append(("vt_slot13", m.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0

    def hk_dtor(m, ab):
        trace.append(("vt_dtor", m.mu.reg_read(xr.UC_X86_REG_ECX)))
        return 0, 0

    m2.add_func_hook(0x6F037350, hk_resolve)
    m2.add_func_hook(st_slot4, hk_slot4)
    m2.add_func_hook(st_slot13, hk_slot13)
    m2.add_func_hook(st_dtor, hk_dtor)

    # Case A: refs=1 -> dec to 0 -> triggers vt_dtor, clears [inst+0xc/+0x10]=-1, clears [q+0x54]=0
    trace.clear()
    m2.w32(inst + 0x00, vt)
    m2.w32(inst + 0x04, 1)
    m2.w32(inst + 0x08, 0)
    m2.w32(inst + 0x0C, 0xAAAA)
    m2.w32(inst + 0x10, 0xBBBB)
    m2.w32(inst + 0x1C, 0)
    m2.w32(q_obj + 0x54, inst)
    m2.call(0x6F02F0E0, ecx=req_pair)
    a_refs, a_c, a_10, a_q54 = m2.r32(inst + 4), m2.r32(inst + 0xC), m2.r32(inst + 0x10), m2.r32(q_obj + 0x54)
    emit(f"  CaseA(refs=1): trace={trace} refs={a_refs} [+0xc]=0x{a_c:x} [+0x10]=0x{a_10:x} [q+0x54]=0x{a_q54:x}")
    check("E2.a refs=1→0 序＝resolve→vt+0x10(&0x6fb59734, id=0x40190064, inst)→vt+0x34→unmount(-1,-1)→dtor→[q+0x54]=0",
          trace == [
              ("resolve", 0x11, 0x2B61676C),
              ("vt_slot4", inst, 0x6FB59734, 0x40190064, inst),
              ("vt_slot13", inst),
              ("vt_dtor", inst),
          ] and a_refs == 0 and a_c == 0xFFFFFFFF and a_10 == 0xFFFFFFFF and a_q54 == 0)

    # Case B: refs=2 -> dec to 1 -> skips vt_dtor, still unmounts and clears [q+0x54]=0
    trace.clear()
    m2.w32(inst + 0x04, 2)
    m2.w32(inst + 0x0C, 0x1234)
    m2.w32(inst + 0x10, 0x5678)
    m2.w32(q_obj + 0x54, inst)
    m2.call(0x6F02F0E0, ecx=req_pair)
    b_refs, b_c, b_10, b_q54 = m2.r32(inst + 4), m2.r32(inst + 0xC), m2.r32(inst + 0x10), m2.r32(q_obj + 0x54)
    emit(f"  CaseB(refs=2): trace={trace} refs={b_refs} [+0xc]=0x{b_c:x} [+0x10]=0x{b_10:x} [q+0x54]=0x{b_q54:x}")
    check("E2.b refs=2→1 跳过 vt_dtor、仍卸挂接 (-1,-1) 并清 [q+0x54]=0",
          trace == [
              ("resolve", 0x11, 0x2B61676C),
              ("vt_slot4", inst, 0x6FB59734, 0x40190064, inst),
              ("vt_slot13", inst),
          ] and b_refs == 1 and b_c == 0xFFFFFFFF and b_10 == 0xFFFFFFFF and b_q54 == 0)

    # Case C: [q+0x54]==0 -> early return after resolve
    trace.clear()
    m2.w32(q_obj + 0x54, 0)
    m2.call(0x6F02F0E0, ecx=req_pair)
    emit(f"  CaseC([q+0x54]==0): trace={trace}")
    check("E2.c [q+0x54]==0 早退零副作用", trace == [("resolve", 0x11, 0x2B61676C)])

    # ---- E3: G1 FUN_6f0f2f00 -> FUN_6f0f2e50 -> case5 FUN_6f0f2880 真字节运行 ----
    emit("-- E3 (G1) FUN_6f0f2f00 派发壳→FUN_6f0f2e50 六路遍历→case5 写 [sub+0x48]＋越界 kind=6 跳过 --")
    m3 = Machine(GAME)
    agent = m3.alloc(0x100)
    sub0 = m3.alloc(0x80)
    sub1 = m3.alloc(0x80)
    ptr_arr = m3.alloc(16)
    m3.w32(ptr_arr + 0, sub0)
    m3.w32(ptr_arr + 4, sub1)
    m3.w32(agent + 0x64, ptr_arr)
    m3.w32(agent + 0x74, 2)

    def_obj = m3.alloc(0x140)
    entries = m3.alloc(3 * 0x2C)
    m3.w32(entries + 0 * 0x2C + 0x08, 5)
    m3.w32(entries + 0 * 0x2C + 0x0C, 1)
    m3.w32(entries + 0 * 0x2C + 0x10, 0x13572468)
    m3.w32(entries + 1 * 0x2C + 0x08, 6)
    m3.w32(entries + 1 * 0x2C + 0x0C, 0)
    m3.w32(entries + 1 * 0x2C + 0x10, 0xDEADBEEF)
    m3.w32(entries + 2 * 0x2C + 0x08, 5)
    m3.w32(entries + 2 * 0x2C + 0x0C, 5)
    m3.w32(entries + 2 * 0x2C + 0x10, 0xCAFEBABE)
    m3.w32(def_obj + 0x108 + 0x0C, entries)
    m3.w32(def_obj + 0x108 + 0x1C, 3)

    m3.call(0x6F0F2F00, args=(0, 0), ecx=agent)
    v_zero = m3.r32(sub1 + 0x48)
    m3.call(0x6F0F2F00, args=(def_obj, 0), ecx=agent)
    v_sub0 = m3.r32(sub0 + 0x48)
    v_sub1 = m3.r32(sub1 + 0x48)
    emit(f"  arg0=0 后 sub1[+0x48]=0x{v_zero:x}；arg0=def 后 sub0[+0x48]=0x{v_sub0:x} sub1[+0x48]=0x{v_sub1:x}")
    check("E3.a FUN_6f0f2f00(0) 早退零写；FUN_6f0f2f00(def)→+0x108→0x6f0f2e50 仅 entry0(case5) 写 sub1[+0x48]=0x13572468（kind=6 与 idx=5 均安全跳过）",
          v_zero == 0 and v_sub0 == 0 and v_sub1 == 0x13572468)

    emit(f"\n-- 断言 {len(CHECKS)} 项：PASS={sum(1 for _, ok in CHECKS if ok)} FAIL={sum(1 for _, ok in CHECKS if not ok)} --")
    return 0 if all(ok for _, ok in CHECKS) else 1


if __name__ == "__main__":
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    os.chdir(root)
    rc = run()
    text = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        assert rc == 0, f"FAIL>0，拒绝落盘（rc={rc}）"
        out = os.path.join(root, SUMMARY_REL)
        with open(out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)
        print(f"written: {out} ({len(text.encode('utf-8'))} B) sha256={hashlib.sha256(text.encode('utf-8')).hexdigest()}")
    elif "--check" in sys.argv:
        out = os.path.join(root, SUMMARY_REL)
        disk = open(out, "r", encoding="utf-8", newline="\n").read()
        same = disk == text
        print(f"check: {'SAME' if same else 'MISMATCH'} ({len(disk.encode('utf-8'))} B) sha256={hashlib.sha256(disk.encode('utf-8')).hexdigest()}")
        sys.exit(0 if same else 2)
    else:
        print(f"dry-run rc={rc} checks={len(CHECKS)} pass={sum(1 for _, ok in CHECKS if ok)} fail={sum(1 for _, ok in CHECKS if not ok)}")
        for n, ok in CHECKS:
            if not ok:
                print("  FAIL:", n)
    sys.exit(rc)
