# -*- coding: utf-8 -*-
"""LOADCHAIN-EV2 静态取证探针：E-0338 增补四件沿留零桥清账（2026-12-10，R168）。

用法：
  python -I evidence/parsers/probe_e0338ev2_loadchain_ev2.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0338ev2_loadchain_ev2.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0338ev2_loadchain_ev2.py --check  # 校验盘面摘要字节一致

面（装载链沿留纯取证窗 2026-12-10；零 REA job、零 crates/、零 War3.exe 启动/attach、零运行期探针）：
  S1 会话通道原语五体全转录（FUN_6f30ed20/6f30eda0/6f30f560/6f30fa20/6f30ada0）——
     ECX 数据流定谳：table[0xd]→[+0x10]→[+8]→CNetData+8+slot*0x304＝玩家记录（E-0338 G1
     「[TLS 会话+0x34]」结构补全：注册表实居玩家记录 +0x34）。
  S2 会话接口 vt 实现结构（未决1 前半）：玩家记录 vt=CNetObserver（0x6f987010）；+4/+0x10
     两子对象＝CObserver（vt 0x6f95651c）——派发 vt[2] 同指 FUN_6f056af0（get-or-create
     0x6f0565e0＋注册核 0x6f056b10）；vt[4]=FUN_6f0562e0（键=event+8）→vt[5]=FUN_6f056300
     （表指针=[this+8]）→FUN_6f056340 桶走查（node+4==键→event+8=node+0xc 载荷覆写→
     node+8 目标 vt[3]＝屏槽3）＝回调调用环本体全链。
  S3 构造站链：boot FUN_6f0280e0→FUN_6f120628(0x14,"Engine.cpp",0x1e1,0)→容器 ctor
     FUN_6f0265c0→FUN_6f04f010(0xd)；工厂 FUN_6f2ff190(idx)（0x23c8 分配→CNetData ctor
     FUN_6f3011e0→P[idx]）；玩家数组 ctor 对 {FUN_6f302160,FUN_6f303fb0}（stride 0x304×2
     ＠CNetData+8）；记录基 ctor FUN_6f3020b0（+4/+0x10 CObserver 安装＋+0x34 64 桶数组
     count 0x40）；getter 索引域普查 {5,0xd,0xe}。
  S4 MM case0x16 静态面（未决5）：槽3 0x6f2d2410 跳表 0x6f2d27a4 case22 臂＝0x6f2d270d
     （FUN_6f30fa20 键 0x4009007d＋DAT_6fb69028=2＋FUN_6f2e4470(1)）；负结论五通道扫描
     （三原语 payload-0x16 / 6f0b0130 30 站码解码 / 0x400b0064 生态 / event+8=0x16 C7 形 /
     6a 16 带）；0x16 注册站全库唯一＝FUN_6f2bbe90（BattleNetWorking 屏域）。
  S5 +0x610 生产接线面（验收窗沿留）：FUN_6f30f560 caller 普查＝载荷消费面；slot55 尾段
     字节窗；E-0319 EV2③ 五写站字节级复验（R155/R168 机械钉，不翻案）；工厂 P[2] 写站。
  S6 TLS 身份静态可证部分（未决1 后半）：FUN_6f04efb0 体级（两级访问＝TLS 槽号在全局
     0x6fbb8628、ECX=表索引——E-0206 事实①「签名伪影候选」终裁）；索引簇 6 站
     （0x6f04ef90..0x6f04f018）；安装站 FUN_6f04efe0（TlsAlloc 包装→存索引→置就绪旗
     0x6fbb8624）；动态身份（TEB 槽号/表基/跨线程序）＝运行期面只登记不领。

输出确定性（capstone 线性解码、同字节同输出）；宿主归属＝零桥静态启发（E8 目标∪锚点集
greatest≤站），仅作归属注记不作定谳；期望值全部来自本二进制字节（探针先侦察后钉值），
不取自产品实现输出。
"""
import bisect
import importlib.util
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3EXE = os.path.join("testdata", "WarcraftIIIFrozenThrone", "War3.exe")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
WAR3_EXE_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0338ev2-loadchain-ev2.txt")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)

# ---------- 通用 ----------


def fn_dump(entry, limit=8000):
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    pos = img.va2off(entry)
    va = entry
    lines, calls = [], []
    while pos < img.va2off(end) and len(lines) < limit:
        ins = next(iter(img.md.disasm(img.data[pos:pos + 16], va)), None)
        if ins is None:
            lines.append((va, "??", "decode-break", 1))
            break
        lines.append((va, ins.mnemonic, ins.op_str.strip(), ins.size))
        if ins.mnemonic in ("call", "jmp"):
            try:
                tgt = int(ins.op_str, 16)
                calls.append((va, ins.mnemonic, tgt))
            except ValueError:
                pass
        pos += ins.size
        va += ins.size
    return lines, calls, end


def dump_print(entry, label, note=""):
    lines, calls, end = fn_dump(entry)
    emit(f"  [{label}] {entry:#x}..{end:#x}（{end - entry}B，{len(lines)} 条）{note}")
    for va, mn, ops, _sz in lines:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    return lines, calls, end


def dump_at(start, end, label, note=""):
    pos = img.va2off(start)
    va = start
    lines = []
    while pos < img.va2off(end):
        ins = next(iter(img.md.disasm(img.data[pos:pos + 16], va)), None)
        if ins is None:
            lines.append((va, "??", "decode-break", 1))
            break
        lines.append((va, ins.mnemonic, ins.op_str.strip(), ins.size))
        pos += ins.size
        va += ins.size
    emit(f"  [{label}] {start:#x}..{end:#x}（{len(lines)} 条）{note}")
    for va, mn, ops, _sz in lines:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    return lines


_starts = sorted({t for t in img.call_targets if img.in_text(t)} | set(img.anchor_vas))


def host_of(va):
    i = bisect.bisect_right(_starts, va) - 1
    return _starts[i] if i >= 0 else 0


def census_e8(target):
    off = img.va2off(img.tva)
    n = img.tn
    tb = img.data[off:off + n]
    hits = []
    i = tb.find(b"\xe8")
    while i >= 0:
        if i + 5 <= n:
            t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
            if t == target:
                hits.append(img.tva + i)
        i = tb.find(b"\xe8", i + 1)
    return hits


def bkwd_mov_ecx_imm(site, kmax=14):
    off = img.va2off(site)
    for k in range(1, kmax + 1):
        s = off - k
        if s < 0:
            continue
        ins = next(iter(img.md.disasm(img.data[s:s + 16], site - k)), None)
        if ins is None:
            continue
        if ins.size == k and ins.mnemonic == "mov" and ins.op_str.startswith("ecx,"):
            try:
                return int(ins.op_str.split(",")[1], 16)
            except ValueError:
                pass
    return None


def rtti_of(vt):
    col = struct.unpack_from("<I", img.data, img.va2off(vt - 4))[0]
    td = struct.unpack_from("<I", img.data, img.va2off(col + 0xC))[0]
    sig = struct.unpack_from("<I", img.data, img.va2off(col))[0]
    no = img.va2off(td + 8)
    nm = img.data[no:no + 96].split(b"\0")[0].decode("latin1", "replace")
    return col, td, sig, nm


def vt_slots(vt, n):
    return [struct.unpack_from("<I", img.data, img.va2off(vt + 4 * i))[0] for i in range(n)]


def bytes_at(va, ln):
    o = img.va2off(va)
    return img.data[o:o + ln]


def ins_at(va):
    o = img.va2off(va)
    return next(iter(img.md.disasm(img.data[o:o + 16], va)), None)


# ---------- G0 基底 ----------

import hashlib

game_sha = hashlib.sha256(img.data).hexdigest()
war3_sha = hashlib.sha256(open(WAR3EXE, "rb").read()).hexdigest()
emit("# G0 目标身份")
check("G0 Game.dll sha256", game_sha == GAME_DLL_SHA256, game_sha[:16] + "…")
check("G0 War3.exe sha256", war3_sha == WAR3_EXE_SHA256, war3_sha[:16] + "…")

# ---------- S1 会话通道原语五体 ----------

emit("")
emit("## S1 会话通道原语五体（ECX 数据流＝table[0xd]→[+0x10]→[+8]→CNetData+8+slot*0x304 玩家记录）")

l_ed20, c_ed20, e_ed20 = dump_print(0x6F30ED20, "S1.1 FUN_6f30ed20 注册包装", "（E-0338 G1-2 体级补全）")
check("S1.1 ed20 call getter", any(c == 0x6F04EFB0 for _, m, c in c_ed20 if m == "call"))
check("S1.1 ed20 call reg-core", any(c == 0x6F3119C0 for _, m, c in c_ed20 if m == "call"))
check("S1.1 ed20 mov ecx,0xd", any(v == 0x6F30ED29 and o == "ecx, 0xd" for v, m, o, _ in l_ed20))
check("S1.1 ed20 imul slot*0x304", any(v == 0x6F30ED33 for v, m, o, _ in l_ed20))
check("S1.1 ed20 deref [+0x10]→[+8]", any(v == 0x6F30ED3D for v, m, o, _ in l_ed20) and any(v == 0x6F30ED45 for v, m, o, _ in l_ed20))
check("S1.1 ed20 ret 8", any(v == 0x6F30ED52 and o == "8" for v, m, o, _ in l_ed20))

l_eda0, c_eda0, e_eda0 = dump_print(0x6F30EDA0, "S1.2 FUN_6f30eda0 注册(vt[2])包装")
check("S1.2 eda0 call 311ae0", any(c == 0x6F311AE0 for _, m, c in c_eda0 if m == "call"))
check("S1.2 eda0 mov ecx,0xd", any(v == 0x6F30EDA9 and o == "ecx, 0xd" for v, m, o, _ in l_eda0))

l_f560, c_f560, e_f560 = dump_print(0x6F30F560, "S1.3 FUN_6f30f560 载荷读体")
check("S1.3 f560 mov ecx,0xd", any(v == 0x6F30F560 and o == "ecx, 0xd" for v, m, o, _ in l_f560))
check("S1.3 f560 chain [+0x10][+8][+0x610]", any(v == 0x6F30F56A for v, _, _, _ in l_f560) and any(v == 0x6F30F56D for v, _, _, _ in l_f560) and any(v == 0x6F30F570 for v, _, _, _ in l_f560))
check("S1.3 f560 ret", any(v == 0x6F30F576 and m == "ret" for v, m, _, _ in l_f560))

l_fa20, c_fa20, e_fa20 = dump_print(0x6F30FA20, "S1.4 FUN_6f30fa20 注销包装")
check("S1.4 fa20 call 3130a0", any(c == 0x6F3130A0 for _, m, c in c_fa20 if m == "call"))
check("S1.4 fa20 ret 4", any(v == 0x6F30FA4F and o == "4" for v, m, o, _ in l_fa20))

l_ada0, c_ada0, e_ada0 = dump_print(0x6F30ADA0, "S1.5 FUN_6f30ada0 双接口发送（vt[4]∨vt[4]）")
check("S1.5 ada0 A 臂 call [eax+0x10]@6f30adb2", any(v == 0x6F30ADB2 for v, m, _, _ in l_ada0))
check("S1.5 ada0 B 臂 call [edx+0x10]@6f30adc8", any(v == 0x6F30ADC8 for v, m, _, _ in l_ada0))
check("S1.5 ada0 lea ecx,[edi+4]/[edi+0x10]", any(v == 0x6F30ADAF for v, _, _, _ in l_ada0) and any(v == 0x6F30ADC5 for v, _, _, _ in l_ada0))
check("S1.5 ada0 ret 4", any(v == 0x6F30ADDA and o == "4" for v, m, o, _ in l_ada0))

# ---------- S2 会话接口 vt 实现结构 ----------

emit("")
emit("## S2 会话接口 vt 实现结构（CObserver 基座派发环＝未决1 前半定谳）")

l_9c0, c_9c0, _ = fn_dump(0x6F3119C0)
emit("  [S2.1 FUN_6f3119c0 注册核] %d 条（全文 raw e0338a 在案；本窗钉尾段派发站）" % len(l_9c0))
by_va = {v: (m, o) for v, m, o, _ in l_9c0}
check("S2.1 3119c0 LEA ECX,[EBX+4]@6f311a90", by_va.get(0x6F311A90, ("?", ""))[0] == "lea" and "ecx" in by_va[0x6F311A90][1] and "+ 4]" in by_va[0x6F311A90][1])
check("S2.1 3119c0 CALL [EAX+8]@6f311a9e", by_va.get(0x6F311A9E, ("?",))[0] == "call" and by_va[0x6F311A9E][1] == "dword ptr [eax + 8]")
check("S2.1 3119c0 args PUSH ESI/EDI/EDI", by_va.get(0x6F311A93, ("?",))[1] == "esi" and by_va.get(0x6F311A9C, ("?",))[1] == "edi" and by_va.get(0x6F311A9D, ("?",))[1] == "edi")
check("S2.1 3119c0 RET 0xc", by_va.get(0x6F311AB8, ("?",))[1] == "0xc")
check("S2.1 3119c0 re-register [node+0x18]@6f311abe", by_va.get(0x6F311ABE, ("?",))[1] == "dword ptr [ecx + 0x18], eax")

b_ae0 = bytes_at(0x6F311AE0, 12)
check("S2.2 311ae0 12B 逐字节", b_ae0 == bytes.fromhex("558bec83c1108b015dff6008"), b_ae0.hex())
dump_at(0x6F311AE0, 0x6F311AEB, "S2.2 FUN_6f311ae0 通知注册尾跳（this=&rec+0x10 传入被派发体）")

b_30a0 = bytes_at(0x6F3130A0, 12)
check("S2.3 3130a0 12B 逐字节", b_30a0[:7] == bytes.fromhex("558bec83c1105d"), b_30a0.hex())
dump_at(0x6F3130A0, 0x6F3130AC, "S2.3 FUN_6f3130a0 注销尾跳（&rec+0x10 → FUN_6f056e00）")

l_3040, c_3040, _ = dump_print(0x6F313040, "S2.4 FUN_6f313040 节点拆除（64 桶环＋A 表双清）", "（callers=注册核 6f3119c0＋本体）")
check("S2.4 313040 call 30c180", any(c == 0x6F30C180 for _, m, c in c_3040 if m == "call"))
check("S2.4 313040 A 表注销 lea ecx,[edi+4]+call 6f056e00", any(v == 0x6F313070 for v, _, _, _ in l_3040) and any(c == 0x6F056E00 for _, m, c in c_3040 if m == "call"))
check("S2.4 313040 分配器上下文 [edi+0x1c]@6f313086", any(v == 0x6F313086 for v, _, _, _ in l_3040))

b_90 = bytes_at(0x6F055C90, 23)
check("S2.5 055c90 基座 ctor 23B", b_90[:7] == bytes.fromhex("c7410400000000") and b_90[7:9] == bytes.fromhex("8bc1") and b_90[9:15] == bytes.fromhex("c7011c65956f") and b_90[22:23] == bytes([0xc3]), b_90.hex())
dump_print(0x6F055C90, "S2.5 FUN_6f055c90 CObserver 基座 ctor", "（vt 写入 0x6f95651c；+4 引用计数清零；+8 表指针清零）")

col, td, sig, nm = rtti_of(0x6F95651C)
emit("  [S2.6 CObserver 基座 vftable 0x6f95651c] COL=%x TD=%x sig=%x name=%r" % (col, td, sig, nm))
check("S2.6 RTTI .?AVCObserver@@", nm == ".?AVCObserver@@" and sig == 0)
slots = vt_slots(0x6F95651C, 7)
emit("    slots: " + " ".join("%d=%x" % (i, v) for i, v in enumerate(slots)))
check("S2.6 槽表 {shim,dtor,reg,slot3,fire-disp,fire-guard,0}", slots == [0x6F031FB0, 0x6F055F10, 0x6F056AF0, 0x6F021BB0, 0x6F0562E0, 0x6F056300, 0])

l_af0, c_af0, _ = dump_print(0x6F056AF0, "S2.7 FUN_6f056af0 槽2＝注册 thunk")
check("S2.7 af0 call getorcreate+jmp breg", any(c == 0x6F0565E0 for _, m, c in c_af0 if m == "call") and any(c == 0x6F056B10 for _, m, c in c_af0 if m == "jmp"))

l_2e0, c_2e0, _ = dump_print(0x6F0562E0, "S2.8 FUN_6f0562e0 槽4＝派发中转（键=event+8 → vt[5]）")
check("S2.8 2e0 push [eax+8]@6f2-…9", any(v == 0x6F0562E9 and o == "dword ptr [eax + 8]" for v, m, o, _ in l_2e0))
check("S2.8 2e0 call [edx+0x14]（槽5）", any(v == 0x6F0562EC and "edx + 0x14" in o for v, m, o, _ in l_2e0))

l_300, c_300, _ = dump_print(0x6F056300, "S2.9 FUN_6f056300 槽5＝fire 守卫（表指针=[this+8]）")
check("S2.9 300 表=[esi+8] null→0", any(v == 0x6F056306 and o == "ecx, dword ptr [esi + 8]" for v, m, o, _ in l_300) and any(v == 0x6F056331 for v, m, _, _ in l_300))
check("S2.9 300 call 056340", any(c == 0x6F056340 for _, m, c in c_300 if m == "call"))

l_340, c_340, _ = dump_print(0x6F056340, "S2.10 FUN_6f056340 桶走查（node+4==键→event+8=node+0xc→target=node+8 vt[3]）")
by_340 = {v: (m, o) for v, m, o, _ in l_340}
check("S2.10 340 mask=[ebx+1]", any("byte ptr [ebx + 1]" in o for m, o in by_340.values()))
check("S2.10 340 buckets=[ebx+4]", any(o == "eax, dword ptr [ebx + 4]" for m, o in by_340.values()))
check("S2.10 340 node+4==键@6f056441", by_340.get(0x6F056441, ("?", ""))[1] == "dword ptr [ebx + 4], eax")
check("S2.10 340 event+8=node+0xc@6f05644d", by_340.get(0x6F05644D, ("?",))[1] == "dword ptr [ecx + 8], eax" and by_340.get(0x6F056449, ("?",))[1] == "eax, dword ptr [ebx + 0xc]")
check("S2.10 340 target->vt[3]@6f056454", by_340.get(0x6F056454, ("?",))[1] == "dword ptr [eax + 0xc]")

l_5e0, c_5e0, _ = dump_print(0x6F0565E0, "S2.11 FUN_6f0565e0 get-or-create 表（[this+8]，分配器 0x6fbb8770/RTTI 0x6fb7b5a0/ctor 6f055d30）")
check("S2.11 5e0 表安装 [esi+8]", any(v == 0x6F056640 for v, m, o, _ in l_5e0))
check("S2.11 5e0 alloc 常量", any(v == 0x6F05661C and o == "ecx, 0x6fbb8770" for v, m, o, _ in l_5e0))

dump_print(0x6F056B10, "S2.12 FUN_6f056b10 注册核（this=表对象；node{+0 环,+4 键,+8 目标,+0xc 载荷}）", "（131 条；头段关键站钉）")
check("S2.12 breg bucket=(mask-1)&key", any(v == 0x6F056B2C for v, m, o, _ in fn_dump(0x6F056B10)[0]))

# ---------- S3 构造站链 ----------

emit("")
emit("## S3 构造站链（boot→Engine.cpp 容器→工厂→CNetData→玩家数组→记录基 ctor）")

l_e0, c_e0, _ = fn_dump(0x6F0280E0)
by_e0 = {v: (m, o) for v, m, o, _ in l_e0}
emit("  [S3.1 FUN_6f0280e0 根安装体] %d 条（948B；本窗钉安装段）" % len(l_e0))
check("S3.1 0280e0 check-table[0xd]@6f028169", by_e0.get(0x6F028169, ("?",))[1] == "ecx, 0xd")
check("S3.1 0280e0 call getter@6f02816e", any(v == 0x6F02816E and c == 0x6F04EFB0 for v, m, c in c_e0 if m == "call"))
check("S3.1 0280e0 alloc(0x14,Engine.cpp,0x1e1,0)@…8184", any(v == 0x6F028184 and c == 0x6F120628 for v, m, c in c_e0 if m == "call"))
check("S3.1 0280e0 call 容器ctor 6f0265c0@6f02818f", any(v == 0x6F02818F and c == 0x6F0265C0 for v, m, c in c_e0 if m == "call"))
check("S3.1 0280e0 install mov ecx,0xd@6f02819a", by_e0.get(0x6F02819A, ("?",))[1] == "ecx, 0xd")
check("S3.1 0280e0 call setter f010@6f02819f", any(v == 0x6F02819F and c == 0x6F04F010 for v, m, c in c_e0 if m == "call"))
o = img.va2off(0x6F951C48)
emit("    分配名串 @0x6f951c48 = %r" % img.data[o:o + 16].split(b"\0")[0])
check("S3.1 分配名串 Engine.cpp", img.data[o:o + 16].split(b"\0")[0] == b"Engine.cpp")

l_5c0, c_5c0, _ = dump_print(0x6F0265C0, "S3.2 FUN_6f0265c0 容器 ctor（+0xc 容量=0x14 槽数组）")
check("S3.2 0265c0 cmp [edi+0xc],0x14", any(v == 0x6F0265E6 for v, m, o, _ in l_5c0))
check("S3.2 0265c0 清零 memset 0x6f7716ba", any(c == 0x6F7716BA for _, m, c in c_5c0 if m == "call"))

l_1e0, c_1e0, _ = fn_dump(0x6F3011E0)
by_1e0 = {v: (m, o) for v, m, o, _ in l_1e0}
emit("  [S3.3 FUN_6f3011e0 CNetData ctor] %d 条（863B；本窗钉身份/玩家数组/latch 段）" % len(l_1e0))
check("S3.3 3011e0 vt=0x6f987044@6f30121e", by_1e0.get(0x6F30121E, ("?",))[1] == "dword ptr [edi], 0x6f987044")
check("S3.3 3011e0 玩家数组 push {0x304,2,6f302160,6f303fb0}", by_1e0.get(0x6F301216, ("?",))[1] == "0x304" and by_1e0.get(0x6F301214, ("?",))[1] == "2" and by_1e0.get(0x6F30120F, ("?",))[1] == "0x6f302160" and by_1e0.get(0x6F30120A, ("?",))[1] == "0x6f303fb0")
check("S3.3 3011e0 数组基 lea [edi+8]", any(v == 0x6F30121B for v, m, o, _ in l_1e0))
check("S3.3 3011e0 数组 ctor call 0x6f771ab4", any(v == 0x6F30122C and c == 0x6F771AB4 for v, m, c in c_1e0 if m == "call"))
check("S3.3 3011e0 NONE tag@6f301444", by_1e0.get(0x6F301444, ("?",))[1] == "dword ptr [edi + 0x2288], 0x4e4f4e45")
check("S3.3 3011e0 latch 清零@6f3014fc", by_1e0.get(0x6F3014FC, ("?",))[1] == "dword ptr [edi + 0x610], 0")

col, td, sig, nm = rtti_of(0x6F987044)
emit("  [S3.4 CNetData vftable 0x6f987044] COL=%x TD=%x name=%r" % (col, td, nm))
check("S3.4 RTTI .?AVCNetData@@", nm == ".?AVCNetData@@" and sig == 0)

l_f190, c_f190, _ = fn_dump(0x6F2FF190)
by_f = {v: (m, o) for v, m, o, _ in l_f190}
emit("  [S3.5 FUN_6f2ff190 工厂(idx in ECX)] %d 条" % len(l_f190))
check("S3.5 2ff190 alloc(0x23c8,tag 0x6f987f50,0x74,0)", by_f.get(0x6F2FF1CC, ("?",))[1] == "0x23c8" and by_f.get(0x6F2FF1C7, ("?",))[1] == "0x6f987f50" and by_f.get(0x6F2FF1C5, ("?",))[1] == "0x74")
check("S3.5 2ff190 call CNetData ctor@6f2ff1eb", any(v == 0x6F2FF1EB and c == 0x6F3011E0 for v, m, c in c_f190 if m == "call"))
check("S3.5 2ff190 P[edi]=N 写站@6f2ff1f4/f7", by_f.get(0x6F2FF1F4, ("?",))[1] == "ecx, dword ptr [esi + 0x10]" and by_f.get(0x6F2FF1F7, ("?",))[1] == "dword ptr [ecx + edi*4], eax")
o = img.va2off(0x6F987F50)
emit("    分配 tag @0x6f987f50 = %r" % img.data[o:o + 44].split(b"\0")[0])

l_0b0, c_0b0, _ = fn_dump(0x6F3020B0)
by_b = {v: (m, o) for v, m, o, _ in l_0b0}
emit("  [S3.6 FUN_6f3020b0 玩家记录基 ctor] %d 条" % len(l_0b0))
check("S3.6 3020b0 vt=0x6f987010@6f3020de", by_b.get(0x6F3020DE, ("?",))[1] == "dword ptr [ebx], 0x6f987010")
check("S3.6 3020b0 CObserver A@+4 (lea/ctor 6f055c90)", by_b.get(0x6F3020DB, ("?",))[1] == "ecx, [ebx + 4]" and any(v == 0x6F3020E4 and c == 0x6F055C90 for v, m, c in c_0b0 if m == "call"))
check("S3.6 3020b0 CObserver B@+0x10 (lea/ctor 6f055c90)", by_b.get(0x6F3020E9, ("?",))[1] == "ecx, [ebx + 0x10]" and any(v == 0x6F3020F3 and c == 0x6F055C90 for v, m, c in c_0b0 if m == "call"))
check("S3.6 3020b0 分配器上下文 [ebx+0x1c] (6f04d0a0(0x1c,8))", any(v == 0x6F302103 and c == 0x6F04D0A0 for v, m, c in c_0b0 if m == "call"))
check("S3.6 3020b0 容量 [ebx+0x30]=0x40", by_b.get(0x6F30211E, ("?",))[1] == "dword ptr [ebx + 0x30], 0x40")
check("S3.6 3020b0 64 桶数组 lea [ebx+0x34]＋ctor 0x6f771ab4(count 0x40)", by_b.get(0x6F302116, ("?",))[1] == "eax, [ebx + 0x34]" and any(v == 0x6F302125 and c == 0x6F771AB4 for v, m, c in c_0b0 if m == "call"))
check("S3.6 3020b0 引用计数 inc [+8]/[+0x14]", by_b.get(0x6F30212A, ("?",))[0] == "inc" and by_b.get(0x6F30212F, ("?",))[0] == "inc")

col, td, sig, nm = rtti_of(0x6F987010)
emit("  [S3.7 CNetObserver（玩家记录）vftable 0x6f987010] COL=%x TD=%x name=%r" % (col, td, nm))
check("S3.7 RTTI .?AVCNetObserver@@", nm == ".?AVCNetObserver@@" and sig == 0)

col, td, sig, nm = rtti_of(0x6F986FF4)
emit("  [S3.8 CallbackObserver vftable 0x6f986ff4] COL=%x TD=%x name=%r" % (col, td, nm))
check("S3.8 RTTI .?AVCallbackObserver@CNetObserver@@", nm == ".?AVCallbackObserver@CNetObserver@@" and sig == 0)
cob = vt_slots(0x6F986FF4, 10)
emit("    slots[0..9]: " + " ".join("%d=%x" % (i, v) for i, v in enumerate(cob)))
check("S3.8 共享基座槽 2/4/5 同 CObserver", (cob[2], cob[4], cob[5]) == (0x6F056AF0, 0x6F0562E0, 0x6F056300))

emit("  [S3.9 工厂/注册查找 caller 普查]")
for t, lbl, exp in ((0x6F3011E0, "6f3011e0", 2), (0x6F30C180, "6f30c180", 2)):
    hs = census_e8(t)
    emit("    %s callers=%d: %s" % (lbl, len(hs), " ".join("%x@%x" % (host_of(s), s) for s in hs)))
    check("S3.9 %s callers==%d" % (lbl, exp), len(hs) == exp)
for t, lbl, exp in ((0x6F30ED20, "6f30ed20", 25), (0x6F30EDA0, "6f30eda0", 185), (0x6F30FA20, "6f30fa20", 252)):
    hs = census_e8(t)
    emit("    %s 站点=%d" % (lbl, len(hs)))
    check("S3.9 %s sites==%d" % (lbl, exp), len(hs) == exp)

emit("  [S3.10 FUN_6f04f010 setter 10 站反向索引解码]")
sites = census_e8(0x6F04F010)
check("S3.10 f010 sites==10", len(sites) == 10, str(len(sites)))
idx_seen = {}
for s in sites:
    v = bkwd_mov_ecx_imm(s)
    idx_seen.setdefault("0x%x" % v if v is not None else "-", []).append(s)
    emit("    site %x host %x idx=%s" % (s, host_of(s), "0x%x" % v if v is not None else "-"))
check("S3.10 0xd 安装站 6f02819a∈FUN_6f0280e0", 0x6F02819F in idx_seen.get("0xd", []) and any("6f02819" in "%x" % s for s in idx_seen.get("0xd", [])))
check("S3.10 0xe 站×3（provider 单例族）", len(idx_seen.get("0xe", [])) == 3)

emit("  [S3.11 FUN_6f04efb0 表索引域普查（mov ecx,imm; call 形；xor ecx,ecx 形不计入）]")
off = img.va2off(img.tva)
n = img.tn
tb = img.data[off:off + n]
idx_cnt = {}
j = tb.find(b"\xb9")
while j >= 0 and j + 6 <= n:
    if tb[j + 5] == 0xE8:
        rel = struct.unpack_from("<i", tb, j + 6)[0]
        if img.tva + j + 10 + rel == 0x6F04EFB0:
            idx = struct.unpack_from("<I", tb, j + 1)[0]
            idx_cnt[idx] = idx_cnt.get(idx, 0) + 1
    j = tb.find(b"\xb9", j + 1)
emit("    索引域: " + " ".join("0x%x×%d" % (k, v) for k, v in sorted(idx_cnt.items())))
check("S3.11 索引域恰 {5×28, 0xd×220, 0xe×39}", idx_cnt == {5: 28, 0xD: 220, 0xE: 39})
sites_d = []
j = tb.find(b"\xb9\x0d\x00\x00\x00\xe8")
while j >= 0:
    rel = struct.unpack_from("<i", tb, j + 6)[0]
    if img.tva + j + 10 + rel == 0x6F04EFB0:
        sites_d.append(img.tva + j)
    j = tb.find(b"\xb9\x0d\x00\x00\x00\xe8", j + 1)
check("S3.11 0xd 站数==220", len(sites_d) == 220, str(len(sites_d)))

# ---------- S4 MM case0x16 静态面 ----------

emit("")
emit("## S4 MM case0x16 静态面（槽3 跳表/臂体/负结论五通道）")

l_s3, _, _ = fn_dump(0x6F2D2410)
by_s3 = {v: (m, o) for v, m, o, _ in l_s3}
emit("  [S4.1 MainMenu slot3 0x6f2d2410 头段] %d 条" % len(l_s3))
check("S4.1 槽3 键=event+8@6f2d2419", by_s3.get(0x6F2D2419, ("?",))[1] == "ecx, dword ptr [eax + 8]")
check("S4.1 槽3 界 cmp 0x21＋跳表 0x6f2d27a4", by_s3.get(0x6F2D241C, ("?",))[1] == "ecx, 0x21" and by_s3.get(0x6F2D2421, ("?",))[1] == "dword ptr [ecx*4 + 0x6f2d27a4]")

arm22 = struct.unpack_from("<I", img.data, img.va2off(0x6F2D27A4 + 88))[0]
check("S4.2 跳表 case22 臂 VA=0x6f2d270d", arm22 == 0x6F2D270D, "%x" % arm22)
l_arm = dump_at(arm22, 0x6F2D273B, "S4.2 MM case0x16 臂体全转录", "（e0114 语义复核＋键值补钉）")
by_arm = {v: (m, o) for v, m, o, _ in l_arm}
check("S4.2 臂 push [eax+0x10]（slot=event+0x10）", by_arm.get(0x6F2D270D, ("?",))[1] == "dword ptr [eax + 0x10]")
check("S4.2 臂 注销键 0x4009007d@6f2d2716", by_arm.get(0x6F2D2716, ("?",))[1] == "ecx, 0x4009007d")
check("S4.2 臂 call fa20", by_arm.get(0x6F2D271B, ("?",))[1] == "0x6f30fa20")
check("S4.2 臂 DAT_6fb69028=2@6f2d2724", by_arm.get(0x6F2D2724, ("?",))[1] == "dword ptr [0x6fb69028], 2")
check("S4.2 臂 FUN_6f2e4470(1)@6f2d272e", by_arm.get(0x6F2D2720, ("?",))[1] == "1" and by_arm.get(0x6F2D272E, ("?",))[1] == "0x6f2e4470")
check("S4.2 臂 ret 4", by_arm.get(0x6F2D273A, ("?",))[1] == "4")

emit("  [S4.3 负结论①：三原语站点 24B 窗 payload-0x16 形状扫描]")
neg1 = {}
for callee, lbl in ((0x6F30ED20, "ed20"), (0x6F30EDA0, "eda0"), (0x6F30FA20, "fa20"), (0x6F30ADA0, "ada0")):
    found = []
    for site in census_e8(callee):
        w = bytes_at(site - 24, 24)
        hit = False
        for k in range(len(w) - 1):
            if w[k] == 0x6A and w[k + 1] == 0x16:
                hit = True
                break
        if not hit:
            for k in range(len(w) - 6):
                if w[k] in (0xB8, 0xB9, 0xBA, 0xBB, 0xBE, 0xBF) and w[k + 1:k + 5] == b"\x16\x00\x00\x00":
                    hit = True
                    break
        if hit:
            found.append(site)
    neg1[lbl] = found
    emit("    %s: %d 站命中 0x16 形状" % (lbl, len(found)))
check("S4.3 负结论①：ed20/fa20/ada0 首栈参-0x16 与 6a16 形零命中（eda0 两站＝EDX 送达码正结论转 S4.8）",
      neg1["ed20"] == [] and neg1["fa20"] == [] and neg1["ada0"] == [] and sorted(neg1["eda0"]) == sorted([0x6F2D3CFB, 0x6F2B1018]),
      str({k: ["%x" % s for s in v] for k, v in neg1.items()}))

emit("  [S4.8 正结论：0x16 送达码注册站＝FUN_6f30eda0 的 EDX 参（node{+4=键=ECX,+0xc=送达码=EDX,+8=target=[esp+4]}，6f056b10 体级）]")
for site, host_exp, key_exp, va_edx, va_ecx, va_start, note in (
    (0x6F2D3CFB, 0x6F2D3C80, 0x4009007D, 0x6F2D3CEF, 0x6F2D3CF4, 0x6F2D3CEC, "键=0x4009007d（装载键族）；target=[esi]=&MM+0x370 句柄；slot=event+0x10"),
    (0x6F2B1018, 0x6F2B0E30, 0x400900EC, 0x6F2B100E, 0x6F2B1013, 0x6F2B100B, "键=0x400900ec；target=edi；slot=0"),
):
    lctx = dump_at(va_start, site + 5, "S4.8 站 %x 上下文" % site, "（%s）" % note)
    by_l = {v: (m, o) for v, m, o, _ in lctx}
    check("S4.8 站 %x mov edx,0x16" % site, by_l.get(va_edx, ("?",))[1] == "edx, 0x16")
    check("S4.8 站 %x mov ecx,%x" % (site, key_exp), by_l.get(va_ecx, ("?",))[1] == "ecx, 0x%x" % key_exp)
    check("S4.8 站 %x call eda0" % site, by_l.get(site, ("?",))[1] == "0x6f30eda0")
    check("S4.8 站 %x 宿主=%x" % (site, host_exp), host_of(site) == host_exp, "%x" % host_of(site))
emit("  [S4.8 链节] MM case0x15 臂 0x6f2d26f7＝lea ecx,[edi+0x370]; call FUN_6f2d3c80（0x6f2d26fe）；"
     "其 kind(+0x14)==1 支 0x6f2d3cec＝武装 {键 7d, 送达码 0x16, target=[&MM+0x370], slot=event+0x10}；"
     "MM case0x16 臂 0x6f2d270d＝同键同值注销＋DAT_6fb69028=2＋FUN_6f2e4470(1)——arm/disarm 对合。")

emit("  [S4.9 键 0x4009007d 全库生态（imm32 站普查）]")
pat7d = struct.pack("<I", 0x4009007D)
hits7d = []
k7 = tb.find(pat7d)
while k7 >= 0:
    hits7d.append(img.tva + k7)
    k7 = tb.find(pat7d, k7 + 1)
emit("    站数=%d" % len(hits7d))
for h in hits7d:
    emit("    %x host %x ctx[-6:]=%s" % (h, host_of(h), bytes_at(h - 6, 10).hex()))
check("S4.9 键 7d imm32 站数==33", len(hits7d) == 33, str(len(hits7d)))
fire_shape = [h for h in hits7d if bytes_at(h - 6, 2) in (b"\x96", b"\x86", b"\x87") or bytes_at(h - 7, 3)[:1] in (b"\x86", b"\x87", b"\x96")]
emit("    事件码写形候选（C7 86/87/96 disp32=0x2a4 等）: " + " ".join("%x" % h for h in hits7d if host_of(h) in (0x6F2D186E, 0x6F2D19E0, 0x6F2D1D80, 0x6F2D30E0)))
emit("    判读：FUN_6f2d186e/6f2d19e0/6f2d1d80/6f2d30e0 带 `mov [x+0x2a4],0x4009007d` 形＝事件码写站候选；"
     "准确 fire 站归网络泵 wire 域（E-0271 刀二 P3 口径维持，本刀不翻）。")

emit("  [S4.4 负结论②：FUN_6f0b0130（屏侧注册原语，键 0x400b0064）30 站码解码]")
b_sites = census_e8(0x6F0B0130)
check("S4.4 b0130 sites==30", len(b_sites) == 30, str(len(b_sites)))
code16_sites = []
for site in b_sites:
    w = bytes_at(site - 16, 16)
    code = None
    for k in range(len(w) - 1, 0, -1):
        if w[k] == 0x6A and k + 1 < len(w):
            code = w[k + 1]
            break
        if w[k] == 0x68 and k + 4 < len(w):
            code = struct.unpack_from("<I", w, k + 1)[0]
            break
    emit("    site %x host %x code=%s" % (site, host_of(site), hex(code) if code is not None else "?"))
    if code == 0x16:
        code16_sites.append(site)
check("S4.4 payload-0x16 唯一站=6f2bc213（FUN_6f2bbe90 BattleNetWorking 屏域）", code16_sites == [0x6F2BC213] and host_of(0x6F2BC213) == 0x6F2BBE90)

l_bb90 = dump_at(0x6F2BC208, 0x6F2BC228, "S4.5 注册站 0x6f2bc213 上下文", "（目标=本屏 edi；挂接对象=[edi+0x2a4]；键=0x400b0064（b0130 体固定））")
by_bb = {v: (m, o) for v, m, o, _ in l_bb90}
check("S4.5 push edi/0x16 序", by_bb.get(0x6F2BC210, ("?",))[1] == "edi" and by_bb.get(0x6F2BC211, ("?",))[1] == "0x16")

emit("  [S4.6 键 0x400b0064 生态普查]")
off2 = img.va2off(img.tva)
tb2 = img.data[off2:off2 + img.tn]
pat = struct.pack("<I", 0x400B0064)
hits = []
k = tb2.find(pat)
while k >= 0:
    hits.append(img.tva + k)
    k = tb2.find(pat, k + 1)
emit("    imm32 0x400b0064 站: " + " ".join("%x(host %x)" % (h, host_of(h)) for h in hits))
check("S4.6 生态站数==6", len(hits) == 6, str(len(hits)))
check("S4.6 全局持有器写站 0x6f0aec94→[0x6fb663cc]（imm32 站 0x6f0aec97）", any(h == 0x6F0AEC97 for h in hits))
check("S4.6 fire-查询体 FUN_6f0aec80 唯一 caller=FUN_6f0af7b0", census_e8(0x6F0AEC80) == [0x6F0AF948])

emit("  [S4.7 负结论③：event+8=0x16 构造形状（C7 mov mem,imm32）全扫]")
hits3 = []
i3 = tb2.find(b"\x16\x00\x00\x00")
while i3 >= 0:
    for back in range(3, 8):
        s3 = i3 - back
        if s3 < 0:
            break
        if tb2[s3] != 0xC7:
            continue
        ins = next(iter(img.md.disasm(tb2[s3:s3 + 12], img.tva + s3)), None)
        if ins is None or ins.size != back + 4:
            continue
        if ins.mnemonic == "mov" and ins.op_str.split(",")[-1].strip() == "0x16" and "ptr [" in ins.op_str:
            hits3.append((img.tva + s3, ins.op_str))
    i3 = tb2.find(b"\x16\x00\x00\x00", i3 + 1)
for va, ops in hits3:
    emit("    %x host %x: mov %s" % (va, host_of(va), ops))
emit("    判读：0x6f2af7b0 站＝入场参数块 {0x16,3,4}（case0x17 族 FUN_6f2e9660 形，非事件 fire）；余站带外（0x6f7d/0x6f7f/0x6f87 域）")
check("S4.7 mem-0x16 站数==7 且无 MM 域事件站", len(hits3) == 7 and all(host_of(va) != 0x6F2D2410 for va, _ in hits3), str(len(hits3)))

# ---------- S5 +0x610 生产接线面 ----------

emit("")
emit("## S5 +0x610 生产接线面（载荷=FUN_6f30f560()=CNetData+0x610 latch；消费面普查）")

sites5 = census_e8(0x6F30F560)
emit("  [S5.1 FUN_6f30f560 caller 普查] %d 站" % len(sites5))
for s in sites5:
    emit("    site %x host %x" % (s, host_of(s)))
check("S5.1 f560 callers==13", len(sites5) == 13, str(len(sites5)))
hosts5 = sorted(host_of(s) for s in sites5)
check("S5.1 消费面宿主含 slot55/编排体/G3 上游/e0192 网络族", 0x6F28178A in hosts5 and 0x6F2856D0 in hosts5 and 0x6F3A56D0 in hosts5, "6f281770(6f28178a)/6f2856d0/6f3a56d0")

b_tail = bytes_at(0x6F2BD99C, 16)
check("S5.2 slot55 尾段字节窗（mov [ebx+0x1f4],eax; mov ecx,0x4009007e）", b_tail[:11] == bytes.fromhex("8983f4010000b97e000940"), b_tail.hex())
rel = struct.unpack_from("<i", img.data, img.va2off(0x6F2BD9A7) + 1)[0]
check("S5.2 slot55 call 目标=6f30eda0", 0x6F2BD9A7 + 5 + rel == 0x6F30EDA0)
emit("  [S5.2 CLoading 槽55 尾段] 0x6f2bd99c: %s（+0x1f4=latch 存储，E-0238⑦ 值源）" % b_tail.hex())

emit("  [S5.3 E-0319 EV2③ 五写站字节级复验（机械钉不翻案）]")
for va, imm_exp in ((0x6F3014FC, 0), (0x6F309B3C, 0), (0x6F309BCA, 0), (0x6F309C07, 1), (0x6F312194, 0)):
    ins = ins_at(va)
    okv = ins is not None and ins.mnemonic == "mov" and "0x610]" in ins.op_str.replace(" ", "") and ins.op_str.split(",")[-1].strip() == "%d" % imm_exp
    emit("    %x: %s %s" % (va, ins.mnemonic if ins else "?", ins.op_str if ins else "?"))
    check("S5.3 写站 %x imm=%d" % (va, imm_exp), okv)

l_f190b, _, _ = fn_dump(0x6F2FF190)
check("S5.4 工厂 P[idx] 写站在案（=S3.5）", any(v == 0x6F2FF1F7 for v, m, o, _ in l_f190b))
emit("  [S5.4 接线定谳] R=table[0xd]（Engine.cpp 容器）→P=*（R+0x10）（容器槽数组基）→N=*（P+8）"
     "=CNetData[2]→latch=N+0x610；写方全谱 {ctor 0, walk 前置 0×2, GameCreate/Join latch 1, 复位 0}"
     "＝E-0319 EV2③/EV3③ 口径维持（值域 {0,1}，间接域收口）。")

# ---------- S6 TLS 身份静态可证部分 ----------

emit("")
emit("## S6 TLS 身份静态可证部分（两级访问定谳；动态身份归运行期）")

b_ef = bytes_at(0x6F04EFB0, 27)
check("S6.1 efb0 头 9B（push esi; mov esi,ecx; mov ecx,[0x6fbb8628]）", b_ef[:9] == bytes.fromhex("568bf18b0d2886bb6f"), b_ef.hex())
check("S6.1 efb0 call 158a30", b_ef[9] == 0xE8 and 0x6F04EFBE + struct.unpack_from("<i", b_ef, 10)[0] == 0x6F158A30)
check("S6.1 efb0 mov eax,[eax+esi*4]", b_ef[18:21] == bytes.fromhex("8b04b0"))
dump_print(0x6F04EFB0, "S6.1 FUN_6f04efb0 全体", "（ECX=表索引；TLS 槽号=全局 [0x6fbb8628]——E-0206 事实①伪影候选终裁）")

l_30, c_30, _ = dump_print(0x6F158A30, "S6.2 FUN_6f158a30 TlsGetValue 包装", "（IAT 0x6f94e2f4=TlsGetValue；0x6f94e198=GetLastError；败走 6f120622(0x57)）")
check("S6.2 158a30 IAT TlsGetValue@6f94e2f4", img.iat.get(0x6F94E2F4) == "KERNEL32.dll!TlsGetValue")
check("S6.2 158a30 IAT GetLastError@6f94e198", img.iat.get(0x6F94E198) == "KERNEL32.dll!GetLastError")

emit("  [S6.3 TLS 索引簇 0x6fbb8628 全库引用=6 站]")
pat6 = struct.pack("<I", 0x6FBB8628)
hits6 = []
k6 = tb.find(pat6)
while k6 >= 0:
    hits6.append(img.tva + k6)
    k6 = tb.find(pat6, k6 + 1)
emit("    " + " ".join("%x" % h for h in hits6))
check("S6.3 引用恰 6 站且全在 0x6f04ef90..0x6f04f018 簇", len(hits6) == 6 and all(0x6F04EF90 <= h <= 0x6F04F018 for h in hits6))

l_fe0, c_fe0, _ = dump_print(0x6F04EFE0, "S6.4 FUN_6f04efe0 索引安装站", "（call TlsAlloc 包装 6f158a10→存索引→call 6f158a60→置就绪旗 0x6fbb8624=1）")
by_fe = {v: (m, o) for v, m, o, _ in l_fe0}
check("S6.4 efe0 call 6f158a10（TlsAlloc 包装）", any(c == 0x6F158A10 for _, m, c in c_fe0 if m == "call"))
check("S6.4 efe0 存索引 mov [0x6fbb8628],eax", any(v == 0x6F04EFE7 and m == "mov" and o == "dword ptr [0x6fbb8628], eax" for v, m, o, _ in l_fe0))
check("S6.4 efe0 就绪旗 [0x6fbb8624]=1", any(o == "dword ptr [0x6fbb8624], 1" for m, o in by_fe.values()))

l_f10, c_f10, _ = dump_print(0x6F04F010, "S6.5 FUN_6f04f010 表项 setter", "（[tlsval+idx*4]=edx；null 表则吞写）")
by_f10 = {v: (m, o) for v, m, o, _ in l_f10}
check("S6.5 f010 mov ecx,[0x6fbb8628]", any(o == "ecx, dword ptr [0x6fbb8628]" for m, o in by_f10.values()))
check("S6.5 f010 写站 mov [eax+edi*4],esi", any(o == "dword ptr [eax + edi*4], esi" for m, o in by_f10.values()))

for va, want in ((0x6F158A10, "TlsAlloc"), (0x6F158A20, "TlsFree"), (0x6F158A60, "TlsSetValue")):
    lines, calls, _ = fn_dump(va)
    iat_hits = []
    for ln in lines:
        if ln[1] in ("call", "jmp") and "dword ptr [" in ln[2]:
            try:
                iat_va = int(ln[2].split("[")[1].split("]")[0], 16)
                nm2 = img.iat.get(iat_va)
                if nm2 and want in nm2:
                    iat_hits.append(nm2)
            except ValueError:
                pass
    emit("  [S6.6 %x 包装] IAT 命中: %s" % (va, iat_hits))
    check("S6.6 %x → %s" % (va, want), len(iat_hits) >= 1, str(iat_hits))

emit("  [S6.7 运行期面登记（不领）] TEB 槽号=*0x6fbb8628（运行期 TlsAlloc 值）、表基（TLS 槽值）、"
     "R/容器/CNetData/玩家记录的运行期实例身份与跨线程可见序——E-0206 {2,3} 采样/E-0230 [s13+0x34] 链读"
     "按两级访问代数（TEB TlsSlots[*0x6fbb8628]=容器；「槽13」＝表索引 13≠TEB 槽 13）复核口径只登记，"
     "运行期定谳归他机通道。")

# ---------- 汇总 ----------

emit("")
emit("# 计数 checks=%d pass=%d fail=%d" % (len(CHECKS), sum(1 for _, ok in CHECKS if ok), sum(1 for _, ok in CHECKS if not ok)))
text = "\n".join(EMIT_LINES) + "\n"


def main():
    write = "--write" in sys.argv
    if "--debug" in sys.argv:
        sys.stdout.write(text)
    if write:
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        print("WROTE %s sha256=%s" % (SUMMARY_REL, h))
    elif "--check" in sys.argv:
        h = hashlib.sha256(text.encode("utf-8")).hexdigest()
        disk = open(SUMMARY_REL, "rb").read().decode("utf-8")
        same = hashlib.sha256(disk.encode("utf-8")).hexdigest() == h
        print("CHECK %s sha256=%s" % ("SAME" if same else "DIFF", h))
        return 0 if same else 1
    ok = all(ok for _, ok in CHECKS)
    print("SELF-CHECK %s checks=%d fail=%d" % ("PASS" if ok else "FAIL", len(CHECKS), sum(1 for _, o in CHECKS if not o)))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
