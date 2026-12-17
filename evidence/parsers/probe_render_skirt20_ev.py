# -*- coding: utf-8 -*-
"""RENDER-SKIRT20-EV 探针（render worldrender 台账 R176）：R175 沿留①闭合＝
FUN_6f748310 own-body（57B·全局节点链计量求和＝Cliff cache 行值源）＋FUN_6f702560
own-body（101B·mode {0/1/2} 三通道报表输出路由体＝日志/控制台/文件追加）＋caller 谱
14 站六宿主归属。②三包装体深挖＝判不值（R174 D3 SEQ 全形已钉零新面·随本刀销案登记）。

用法：
  python -I evidence/parsers/probe_render_skirt20_ev.py          # 打印并自检
  python -I evidence/parsers/probe_render_skirt20_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_render_skirt20_ev.py --check  # 校验盘面摘要字节一致

面（查库先行＝两体 own-body 分析面全库零在档〔R175 增补四十一＝站级引用〕＝空洞＝本刀
补钉。零 REA job〔零桥 capstone PE 直读〕、零 crates/ 行为改动、零 War3.exe 启动或
attach、零运行期探针、零视觉判读；只读盘面 Game.dll。）

定谳预览：
  ① FUN_6f748310＝[0x6f748310,0x6f748349) 57B·裸 ret @0x6f748348·尾 7 int3→FUN_6f748350
     邻接＝全局节点链计量求和体（首节点 [0x6fbedf68]·步长 [0x6fbedf60] 数组游走段＋链头
     [0x6fbedf64]·[x+4] 链游走段·节点+0x18 传 FUN_6f748350 子计量累加 edi）＝**Cliff
     cache 总计量供给体**（R175 报表行值源）＝caller E8 恰 1＝0x6f731142∈FUN_6f730a70。
  ② FUN_6f702560＝[0x6f702560,0x6f7025c5) 101B·三出口 ret 4·尾 11 cc→FUN_6f7025d0
     （cookie 0x6fb6a774 SEH 形邻接）＝**mode 三通道路由**：0→FUN_6f18ce10(标题,3) 日志
     （e0283/e0257 既档）；1→FUN_6f0520f0(标题,'%s\n') 控制台（e0338/e0004 既档）；
     2→FUN_6f703240(文件名,'a' 0x6f98db20 新钉)→fprintf(IAT [0x6f94e450]='fprintf' 定谳
     ％'%s\n' 0x6fa574e8 e0281 既档·标题)→fclose([0x6f94e440]='fclose' 定谳)＝文件追加
     通道；mode>2 零操作直返。
  ③ caller E8 恰 14 六宿主＝FUN_6f6ee1f0 ×4（456B·134 条·新钉）/FUN_6f702450 ×3（260B
     ·cookie 0x6fb6a774 SEH 形·新钉）/FUN_6f705df0 ×1（225B·74 条·新钉）/0x6f720890 ×1
     （18B 无序言包装体·'CTerrain::DebugFunction currently does nothing' 业务名直读·
     push 0 文件名空→mode 1）/FUN_6f730a70 ×4（R175 既钉复验）/FUN_6f7436d0 ×1（既档
     165B 内站）＝E9/imm32 零；宿主归属＝cc 边界＋序言锚线性可达双通道＋extent 区间包含。
"""
import hashlib
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "render-skirt20-ev.txt")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("S0.Game.sha256", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n]


def ins_map(va, n):
    return {x.address: (x.mnemonic, x.op_str) for x in md.disasm(rb(va, n), va)}


# ---------- D1 FUN_6f748310 own-body ----------
s1 = ins_map(0x6F748310, 0x39)
SEQ1 = [
    (0x6F748310, ("push", "esi")),
    (0x6F748311, ("mov", "esi, dword ptr [0x6fbedf68]")),
    (0x6F748317, ("push", "edi")),
    (0x6F748318, ("xor", "edi, edi")),
    (0x6F74831A, ("test", "esi, esi")),
    (0x6F74831C, ("jle", "0x6f748344")),
    (0x6F74831E, ("push", "ebx")),
    (0x6F74831F, ("mov", "ebx, dword ptr [0x6fbedf60]")),
    (0x6F748325, ("lea", "ecx, [esi + 0x18]")),
    (0x6F748328, ("call", "0x6f748350")),
    (0x6F74832D, ("add", "edi, eax")),
    (0x6F74832F, ("test", "esi, esi")),
    (0x6F748331, ("je", "0x6f748337")),
    (0x6F748333, ("add", "esi, ebx")),
    (0x6F748335, ("jmp", "0x6f74833c")),
    (0x6F748337, ("mov", "esi, 0x6fbedf64")),
    (0x6F74833C, ("mov", "esi, dword ptr [esi + 4]")),
    (0x6F74833F, ("test", "esi, esi")),
    (0x6F748341, ("jg", "0x6f748325")),
    (0x6F748344, ("mov", "eax, edi")),
    (0x6F748348, ("ret", "")),
]
pad1 = rb(0x6F748349, 7) == b"\xcc" * 7 and rb(0x6F748350, 3) == b"\x53\x56\x8b"
sva, vsize, soff, ssize = [s_ for s_ in [(s[0], s[1], s[2], s[3], s[4]) for s in secs] if s_[0] == ".text"][0], None, None, None
sva, vsize, soff, ssize = [s[1:] for s in secs if s[0] == ".text"][0]
raw_text = data[soff:soff + ssize]
e8a = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE8
       and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == 0x6F748310]
e9a = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE9
       and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == 0x6F748310]
imma = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0x68
        and struct.unpack_from("<I", raw_text, i + 1)[0] == 0x6F748310]
ok1 = all(s1.get(a) == e for a, e in SEQ1) and pad1 \
    and e8a == [0x6F731142] and e9a == [] and imma == []
check("D1.fun6f748310", ok1,
      f"FUN_6f748310 extent＝[0x6f748310,0x6f748349) 57B·裸 ret @0x6f748348·尾 7 int3→"
      "FUN_6f748350 邻接（R174 新钉 callee）＝全局节点链计量求和体＝首节点 [0x6fbedf68]"
      "（新钉）/步长 [0x6fbedf60]（新钉）数组游走段＋esi==0 兜底链头 [0x6fbedf64]（新钉）·"
      "[x+4] 链游走段·节点+0x18 传 FUN_6f748350（R174 新钉 callee·子计量）累加 edi→"
      "eax=edi＝**Cliff cache 总计量供给体**（R175 报表行值源）＝caller E8 恰 1＝"
      f"{[hex(x) for x in e8a]}∈FUN_6f730a70（R175 站复验）＝E9/imm32 零")

# ---------- D2 FUN_6f702560 own-body ----------
s2 = ins_map(0x6F702560, 0x65)
SEQ2 = [
    (0x6F702560, ("push", "ebp")),
    (0x6F702561, ("mov", "ebp, esp")),
    (0x6F702563, ("push", "esi")),
    (0x6F702564, ("mov", "esi, ecx")),
    (0x6F702566, ("sub", "edx, 0")),
    (0x6F702569, ("je", "0x6f7025b5")),
    (0x6F70256B, ("dec", "edx")),
    (0x6F70256C, ("je", "0x6f7025a2")),
    (0x6F70256E, ("dec", "edx")),
    (0x6F70256F, ("jne", "0x6f70259d")),
    (0x6F702571, ("mov", "ecx, dword ptr [ebp + 8]")),
    (0x6F702574, ("mov", "edx, 0x6f98db20")),
    (0x6F702579, ("push", "edi")),
    (0x6F70257A, ("call", "0x6f703240")),
    (0x6F70257F, ("mov", "edi, eax")),
    (0x6F702581, ("test", "edi, edi")),
    (0x6F702583, ("je", "0x6f70259c")),
    (0x6F702585, ("push", "esi")),
    (0x6F702586, ("push", "0x6fa574e8")),
    (0x6F70258B, ("push", "edi")),
    (0x6F70258C, ("call", "dword ptr [0x6f94e450]")),
    (0x6F702592, ("push", "edi")),
    (0x6F702593, ("call", "dword ptr [0x6f94e440]")),
    (0x6F702599, ("add", "esp, 0x10")),
    (0x6F70259C, ("pop", "edi")),
    (0x6F70259D, ("pop", "esi")),
    (0x6F70259E, ("pop", "ebp")),
    (0x6F70259F, ("ret", "4")),
    (0x6F7025A2, ("push", "esi")),
    (0x6F7025A3, ("push", "0x6fa574e8")),
    (0x6F7025A8, ("call", "0x6f0520f0")),
    (0x6F7025AD, ("add", "esp, 8")),
    (0x6F7025B2, ("ret", "4")),
    (0x6F7025B5, ("push", "esi")),
    (0x6F7025B6, ("push", "3")),
    (0x6F7025B8, ("call", "0x6f18ce10")),
    (0x6F7025BD, ("add", "esp, 8")),
    (0x6F7025C2, ("ret", "4")),
]
pad2 = rb(0x6F7025C5, 11) == b"\xcc" * 11
iat_ok = True
for slot, want in ((0x6F94E450, b"fprintf"), (0x6F94E440, b"fclose")):
    hn = struct.unpack_from("<I", rb(slot, 4), 0)[0]
    nm = rb(base + hn + 2, 64).split(b"\x00")[0]
    iat_ok = iat_ok and nm == want
strs_ok = rb(0x6F98DB20, 2) == b"a\x00" and rb(0x6FA574E8, 4) == b"%s\n\x00"
ok2 = all(s2.get(a) == e for a, e in SEQ2) and pad2 and iat_ok and strs_ok
check("D2.fun6f702560", ok2,
      "FUN_6f702560 extent＝[0x6f702560,0x6f7025c5) 101B·三出口 ret 4（0x6f70259f/0x6f7025b2/"
      "0x6f7025c2）·尾 11 cc→FUN_6f7025d0（cookie 0x6fb6a774 SEH 形邻接）＝esi=ecx 标题串"
      "＋**mode 三通道路由**（edx 分派 sub/dec/dec）＝mode 0→FUN_6f18ce10(标题,3) 日志通道"
      "（e0283/e0257 既档＝引用不重证）／mode 1→FUN_6f0520f0(标题,'%s\\n') 控制台通道"
      "（e0338/e0004 既档＝引用不重证）／mode 2→ecx=[ebp+8] 文件名栈参→edx=0x6f98db20（'a'"
      " 追加模式串·新钉）→call FUN_6f703240（**新钉 callee·fopen 包装·站级**）→edi=FILE*→"
      "fprintf（IAT [0x6f94e450]='fprintf' Hint/Name 定谳）('%s\\n' 0x6fa574e8〔e0281 既档〕"
      ",标题)→fclose（IAT [0x6f94e440]='fclose' 定谳·e0122b raw 既档）＝文件追加通道／"
      "mode>2 零操作直返＝**报表输出三通道路由体**（FUN_6f730a70 报表站与 FUN_6f7436d0 "
      "指标站共用·站级 ABI＝(ecx=标题, edx=mode, 栈=[ebp+8] 文件名)）")

# ---------- D3 caller 谱 14 站六宿主 ----------
e8b = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE8
       and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == 0x6F702560]
e9b = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0xE9
       and sva + i + 5 + struct.unpack_from("<i", raw_text, i + 1)[0] == 0x6F702560]
immb = [sva + i for i in range(len(raw_text) - 5) if raw_text[i] == 0x68
        and struct.unpack_from("<I", raw_text, i + 1)[0] == 0x6F702560]
HOSTS = [
    (0x6F6EE22D, 0x6F6EE1F0, 0x6F6EE3B8),
    (0x6F6EE23B, 0x6F6EE1F0, 0x6F6EE3B8),
    (0x6F6EE2C5, 0x6F6EE1F0, 0x6F6EE3B8),
    (0x6F6EE2DA, 0x6F6EE1F0, 0x6F6EE3B8),
    (0x6F70248D, 0x6F702450, 0x6F702554),
    (0x6F7024BB, 0x6F702450, 0x6F702554),
    (0x6F702534, 0x6F702450, 0x6F702554),
    (0x6F705EB9, 0x6F705DF0, 0x6F705ED1),
    (0x6F72089C, 0x6F720890, 0x6F7208A2),
    (0x6F74375E, 0x6F7436D0, 0x6F743775),
]
R175_STATIONS = [0x6F73116C, 0x6F73117E, 0x6F7311A1, 0x6F7312B3]
A70 = (0x6F730A70, 0x6F7312D1)
hosts_ok = all(h <= site < h_end for site, h, h_end in HOSTS) \
    and all(A70[0] <= x < A70[1] for x in R175_STATIONS)
wrap_ok = rb(0x6F720890, 2) == b"\x6a\x00" and rb(0x6F720897, 5) == b"\xb9\x28\x8b\xa5\x6f"
name_ok = rb(0x6FA58B28, 47).startswith(b"CTerrain::DebugFunction currently does nothing")
ok3 = e8b == sorted(HOSTS[0][0:1] * 0 or [0x6F6EE22D, 0x6F6EE23B, 0x6F6EE2C5, 0x6F6EE2DA,
                   0x6F70248D, 0x6F7024BB, 0x6F702534, 0x6F705EB9, 0x6F72089C,
                   0x6F73116C, 0x6F73117E, 0x6F7311A1, 0x6F7312B3, 0x6F74375E]) \
    and e9b == [] and immb == [] and hosts_ok and wrap_ok and name_ok
check("D3.callers14", ok3,
      "FUN_6f702560 caller E8 恰 14（E9/imm32 零）六宿主全形＝FUN_6f6ee1f0 ×4（0x6f6ee22d/"
      "23b/2c5/2da·[0x6f6ee1f0,0x6f6ee3b8) 456B·134 条·新钉宿主）/FUN_6f702450 ×3（0x6f70248d/"
      "0x6f7024bb/0x6f702534·[0x6f702450,0x6f702554) 260B·cookie 0x6fb6a774 SEH 形·新钉宿主"
      "·0x6f702534 经 0x6f7024cf 合法早退支＝区间包含定谳）/FUN_6f705df0 ×1（0x6f705eb9·"
      "[0x6f705df0,0x6f705ed1) 225B·74 条·新钉宿主）/0x6f720890 ×1（0x6f72089c·[0x6f720890,"
      "0x6f7208a2) 18B·**无序言包装体**（push 0 文件名空→mov edx,1 mode 1→ecx=0x6fa58b28 "
      "'CTerrain::DebugFunction currently does nothing' 业务名直读·新钉）/FUN_6f730a70 ×4"
      "（0x6f73116c/0x6f73117e/0x6f7311a1/0x6f7312b3＝R175 报表站既钉复验）/FUN_6f7436d0 ×1"
      "（0x6f74375e·既档 165B 内站＝指标站复用路由体）＝宿主归属＝cc 边界＋序言锚线性可达双"
      "通道＋extent 区间包含")

# ---------- D4 R175 既钉复验 ----------
blob4 = rb(0x6F730A70, 0x861)
outs4 = []
for x in md.disasm(blob4, 0x6F730A70):
    outs4.append((x.address, x.mnemonic, x.op_str, x.size))
    if x.mnemonic == "ret":
        break
s4 = ins_map(0x6F731142, 8)
ok4 = len(blob4) == 0x861 and len(outs4) == 549 and outs4[-1][0] == 0x6F7312CE \
    and s4.get(0x6F731142) == ("call", "0x6f748310")
check("D4.reverify", ok4,
      "FUN_6f730a70 extent 2145B·549 条·ret 4 @0x6f7312ce（R175 既钉复跑一致）＋中体块尾 "
      "call FUN_6f748310 @0x6f731142（R175 既钉复验＝本刀 D1 caller 对合）")


# ---------- J join ----------
emit("")
emit("[J] join 与沿留")
emit("  FUN_6f18ce10＝e0283/e0257 既档（日志通道·级别 3）＝引用不重证（站级）")
emit("  FUN_6f0520f0＝e0338/e0004-gluemgr 既档（控制台通道）＝引用不重证（站级）")
emit("  '%s\\n' 0x6fa574e8＝e0281 既档；fclose IAT [0x6f94e440]＝e0122b raw 既档")
emit("  fprintf/fclose IAT 名＝Hint/Name RVA 绑定前 dword 直读（0x6f94e450/0x6f94e440）")
emit("  FUN_6f703240（fopen 包装）/FUN_6f748350（0x24 子计量）＝站级已钉·own-body 沿留按需")
emit("  全局三元组 [0x6fbedf60/64/68]＝新钉（FUN_6f748310 节点链）")
emit("  ②三包装体深挖＝判不值＝R174 D3 SEQ 全形已钉零新面（销案登记随本刀）")
emit("  沿留＝FUN_6f703240/FUN_6f748350 own-body＝按需／FUN_6f6ee1f0/FUN_6f702450/")
emit("  FUN_6f705df0 宿主 own-body＝按需／FUN_6f0e3830＝增补九 I1 待桥维持")


# ---------- 汇总 ----------
emit("")
emit(f"TOTAL {len(CHECKS)}  PASS {sum(1 for _, ok in CHECKS if ok)}  FAIL {sum(1 for _, ok in CHECKS if not ok)}")
print("\n".join(EMIT_LINES))
if any(not ok for _, ok in CHECKS):
    sys.stderr.write("SELF-CHECK RED\n")
    sys.exit(1)

if "--write" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    payload = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    with open(path, "wb") as f:
        f.write(payload)
    print(f"summary written: {path} ({len(payload)} bytes)")

if "--check" in sys.argv:
    path = os.path.join(REPO, SUMMARY_REL)
    disk = open(path, "rb").read()
    want = ("\n".join(EMIT_LINES) + "\n").encode("utf-8")
    print("CHECK:", "SAME" if disk == want else "DIFF",
          hashlib.sha256(disk).hexdigest())
    if disk != want:
        sys.exit(2)
