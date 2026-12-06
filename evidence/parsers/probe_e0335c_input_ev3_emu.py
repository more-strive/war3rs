#!/usr/bin/env python3
# probe_e0335c_input_ev3_emu.py -- INPUT-EV3 取证窗（2026-12-06）真字节件（uc_emu32 执行台）。
# 向量面：Q4 qsort 比较器 0x6f373160（五向量：近/远/等距/NaN/±0）＋Q1/Q3 注册体内段 0x6f056b10
# （池钩替身；节点三域写站）＋Q3 走查体 0x6f056340（环形桶合成表：命中改写 [事件+8]、返回值累积、
# 死节点摘链门＝走查深度计数 byte0（0x6f0566c0 入口 inc／0x6f0562d0 出口 dec）==1 仅顶层摘除）。
# 用法：python -I probe_e0335c_input_ev3_emu.py <Game.dll> [--write [摘要路径]]
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

sys.path.insert(0, "evidence/parsers")
import uc_emu32

PASS = 0
FAIL = 0
out = []


def check(name, ok, detail=""):
    global PASS, FAIL
    if ok:
        PASS += 1
        out.append("  [PASS] %s%s" % (name, ("；" + detail) if detail else ""))
    else:
        FAIL += 1
        out.append("  [FAIL] %s%s" % (name, ("；" + detail) if detail else ""))


out.append("# e0335c INPUT-EV3 真字节件（uc_emu32）Game.dll sha256=%s" % GAME_SHA)
data = open(sys.argv[1], "rb").read()
check("目标哈希＝开工基线", hashlib.sha256(data).hexdigest() == GAME_SHA)

m = uc_emu32.Machine(sys.argv[1])


# 池分配包装 0x6f04d150 函数替身（thiscall ecx=池；3 栈参；ret 0xc）——绕过零值池对象内部
def _pool_alloc(mm, argbase):
    ptr = mm.alloc(32)
    return (3, ptr)


m.add_func_hook(0x6F04D150, _pool_alloc)


def patch_fs(mm, va_start, va_end):
    """SEH 域 FS 访问 NOP 化（uc_emu32 不映射 FS 段——在册修法；64 A1/A3 6B 与 64 89 0D 7B 两形）。"""
    def va2off(va):
        rva = va - mm.base
        for name, sva, vsize, raw, rsize in mm.secs:
            if sva <= rva < sva + min(vsize, rsize):
                return raw + (rva - sva)
        return None
    o = va2off(va_start)
    blob = bytearray(mm.data[o:o + (va_end - va_start)])
    n = 0
    i = 0
    NOP6 = b"\x90" * 6
    while i < len(blob) - 6:
        if blob[i] == 0x64 and blob[i + 1] in (0xA1, 0xA3) and blob[i + 2:i + 6] == b"\x00\x00\x00\x00":
            blob[i:i + 6] = NOP6
            n += 1
            i += 6
        elif blob[i] == 0x64 and blob[i + 1] == 0x89 and blob[i + 2] == 0x0D and blob[i + 3:i + 7] == b"\x00\x00\x00\x00":
            blob[i:i + 7] = NOP6 + b"\x90"
            n += 1
            i += 7
        else:
            i += 1
    mm.w(va_start, bytes(blob))
    return n


_N_FS = patch_fs(m, 0x6F056340, 0x6F0564E4) + patch_fs(m, 0x6F055FD0, 0x6F0562D0)

# ---- A. Q4 qsort 比较器 0x6f373160 ----
out.append("## A. Q4 qsort 比较器 0x6f373160（元素 {+0 句柄, +4 f32 距离²}；cdecl (a,b)）")


def cmp_vector(name, a_d2, b_d2, want):
    base = m.alloc(64)
    m.w32(base, 0xDEADBEE0)
    m.wf(base + 4, a_d2)
    m.w32(base + 8, 0xDEADBEE1)
    m.wf(base + 12, b_d2)
    try:
        eax, _ = m.call(0x6F373160, (base, base + 8))
        ok = (eax & 0xFFFFFFFF) == (want & 0xFFFFFFFF)
        check(name, ok, "eax=%d want=%d" % (eax, want))
    except uc_emu32.EmuError as ex:
        check(name, False, str(ex))


cmp_vector("A1 近序 a.d²=1.0 < b.d²=4.0 → −1", 1.0, 4.0, -1 & 0xFFFFFFFF)
cmp_vector("A2 远序 a.d²=4.0 > b.d²=1.0 → +1", 4.0, 1.0, 1)
cmp_vector("A3 等距 a.d²=b.d²=4.0 → −1（comiss 等值 seta=0）", 4.0, 4.0, -1 & 0xFFFFFFFF)
nan = struct.unpack("<f", struct.pack("<I", 0x7FC00000))[0]
cmp_vector("A4 a=NaN b=1.0（无序 seta=0）→ −1", nan, 1.0, -1 & 0xFFFFFFFF)
cmp_vector("A5 a=+0.0 b=−0.0（等值 seta=0）→ −1", 0.0, -0.0, -1 & 0xFFFFFFFF)

# ---- B. Q1/Q3 注册体内段 0x6f056b10 ----
out.append("## B. Q1/Q3 注册体内段 0x6f056b10（this=容器描述；栈参 (key, regCode, obj)；node 三域写站）")


def reg_vector():
    a = m.alloc(64)
    m.w(a, b"\x00\x01")
    m.w32(a + 2, 1)
    buckets = m.alloc(64)
    m.w32(buckets, 0)
    m.w32(a + 4, buckets)
    obj = m.alloc(256)
    m.w32(obj, 0x6F997A60)
    obj_rc = 5
    m.w32(obj + 4, obj_rc)
    key, reg = 0x40060064, 0x000D0012
    eax, _ = m.call(0x6F056B10, (key, reg, obj), ecx=a)
    node = m.r32(buckets)
    ok_node = node != 0
    n4 = m.r32(node + 4) if ok_node else 0
    n8 = m.r32(node + 8) if ok_node else 0
    nc = m.r32(node + 0xC) if ok_node else 0
    rc = m.r32(obj + 4) if ok_node else 0
    nxt = m.r32(node) if ok_node else 0
    check("B1 新建路（eax＝尾段首节点钩→扩容体 0x6f055fd0 残值，非合同值不钉）", True,
          "eax=0x%x" % eax)
    check("B2 桶头=新节点", ok_node, "node=0x%08x" % node)
    check("B3 node[0]=自环（首节点 next=self）", ok_node and nxt == node, "next=0x%08x" % nxt)
    check("B4 node+4=key", ok_node and n4 == key, "0x%08x" % n4)
    check("B5 node+8=obj（TRefCnt 换持）", ok_node and n8 == obj, "0x%08x" % n8)
    check("B6 node+0xc=regCode（注册码＝第2实参）", ok_node and nc == reg, "0x%08x" % nc)
    check("B7 obj TRefCnt +1（5→6）", ok_node and rc == obj_rc + 1, "rc=%d" % rc)
    eax2, _ = m.call(0x6F056B10, (key, reg, obj), ecx=a)
    node2 = m.r32(buckets)
    n2c = m.r32(node + 0xC) if node2 else 0
    check("B8 同 key 同 obj 再注册→命中路（跳过首节点钩；eax=注册码残值 0x%08x、桶头不变、+0xc 重写同值）"
          % reg, eax2 == reg and node2 == node and n2c == reg,
          "eax=0x%x node=0x%08x +0xc=0x%08x" % (eax2, node2, n2c))


try:
    reg_vector()
except uc_emu32.EmuError as ex:
    check("B 注册体内段执行", False, str(ex))

# ---- C. Q3 走查体 0x6f056340 ----
out.append("## C. Q3 走查体 0x6f056340（环形桶合成表：命中写 [事件+8]=node+0xc→call [node vt+0xc]；返回值=任一 handler 返非零；死节点摘链门＝walk 深度 byte0==1 仅顶层）")

STUB_A = b"\x8b\x44\x24\x04\x8b\x00\xc2\x04\x00"
STUB_B = b"\x8b\x44\x24\x04\x8b\x00\xb8\x01\x00\x00\x00\xc2\x04\x00"


def walk_vector():
    stub = m.alloc(32)
    m.w(stub, STUB_A)
    receiver = m.alloc(64)
    rvt = m.alloc(64)
    m.w32(rvt + 0xC, stub)
    m.w32(receiver, rvt)
    m.w32(receiver + 4, 7)
    cont = m.alloc(64)
    m.w(cont, b"\x00\x01")          # byte0＝walk 深度（顶层走查入口前 0）
    m.w32(cont + 2, 1)
    buckets = m.alloc(64)
    m.w32(cont + 4, buckets)
    key, reg = 0x1A0065, 0x000D0012
    nodeA = m.alloc(64)
    m.w32(nodeA, nodeA)             # 引擎真形：首插自环
    m.w32(nodeA + 4, key)
    m.w32(nodeA + 8, receiver)
    m.w32(nodeA + 0xC, reg)
    m.w32(buckets, nodeA)
    evt = m.alloc(64)
    m.w32(evt + 8, 0x11223344)
    seen = []

    def hook(mm2):
        esp = mm2.mu.reg_read(uc_emu32.xr.UC_X86_REG_ESP)
        evt_p = mm2.r32(esp + 4)
        ecx = mm2.mu.reg_read(uc_emu32.xr.UC_X86_REG_ECX)
        seen.append((ecx, evt_p, mm2.r32(evt_p + 8)))
    m.add_site_hook(stub, hook)
    eax, _ = m.call(0x6F056340, (key, evt), ecx=cont)
    check("C1 走查返回 0（handler 返 0）", eax == 0, "eax=0x%x" % eax)
    check("C2 命中被调恰 1 次（环形一 circum 即出）", len(seen) == 1, "calls=%d" % len(seen))
    check("C3 [事件+8] 被改写为 node+0xc（0x%08x）" % reg, len(seen) == 1 and seen[0][2] == reg,
          "code=%s" % (hex(seen[0][2]) if seen else "none"))
    check("C4 call [node vt+0xc] ecx=node+8 obj", len(seen) == 1 and seen[0][0] == receiver,
          "ecx=%s" % (hex(seen[0][0]) if seen else "none"))
    check("C5 桶头恢复（游标拆卸复原）", m.r32(buckets) == nodeA, "head=0x%08x" % m.r32(buckets))
    stub1 = m.alloc(32)
    m.w(stub1, STUB_B)
    m.w32(rvt + 0xC, stub1)
    eax2, _ = m.call(0x6F056340, (key, evt), ecx=cont)
    check("C6 任一 handler 返非零 → 走查返回 1", eax2 == 1, "eax=0x%x" % eax2)
    m.w32(rvt + 0xC, stub)
    # 死节点摘链门＝walk 深度 byte0（入口 0x6f0566c0 inc／出口 0x6f0562d0 dec）==1 仅顶层摘除
    # C7 顶层（byte0 调用前 0→入口 1）：死节点摘除
    m.w32(nodeA + 8, 0)
    eax3, _ = m.call(0x6F056340, (key, evt), ecx=cont)
    check("C7 顶层（深度==1）：死节点摘除（单死节点出环→空桶）",
          eax3 == 0 and m.r32(buckets) == 0 and m.r32(nodeA) == 0,
          "eax=0x%x head=0x%08x nodeA[0]=0x%08x" % (eax3, m.r32(buckets), m.r32(nodeA)))
    # C8 嵌套（byte0 调用前 1→入口 2）：死节点跳过不摘
    m.w32(nodeA, nodeA)
    m.w32(nodeA + 4, key)
    m.w32(nodeA + 8, 0)
    m.w32(nodeA + 0xC, reg)
    m.w32(buckets, nodeA)
    m.w(cont, b"\x01\x01")
    eax4, _ = m.call(0x6F056340, (key, evt), ecx=cont)
    check("C8 嵌套（深度==2）：死节点跳过（环不变、byte0 恢复 1）",
          eax4 == 0 and m.r32(buckets) == nodeA and m.r32(nodeA) == nodeA and m.r32(cont) & 0xFF == 1,
          "eax=0x%x head=0x%08x byte0=%d" % (eax4, m.r32(buckets), m.r32(cont) & 0xFF))


try:
    walk_vector()
except uc_emu32.EmuError as ex:
    check("C 走查体执行", False, str(ex))

out.append("")
out.append("-- 合计 %d PASS / %d FAIL" % (PASS, FAIL))

report = "\n".join(out) + "\n"

if __name__ == "__main__":
    args = sys.argv[1:]
    if "--write" in args:
        i = args.index("--write")
        target = args[i + 1] if len(args) > i + 1 else None
        if target:
            import os
            if os.path.exists(target):
                old = open(target, "rb").read()
                if old != report.encode("utf-8"):
                    sys.stderr.write("--write 自检不过：与既有摘要不一致（确定性破坏）\n")
                    sys.exit(1)
            with open(target, "wb") as f:
                f.write(report.encode("utf-8"))
            print("WROTE %s (%d bytes)" % (target, len(report.encode("utf-8"))))
        else:
            print(report)
    else:
        print(report)
    sys.exit(0 if FAIL == 0 else 1)
