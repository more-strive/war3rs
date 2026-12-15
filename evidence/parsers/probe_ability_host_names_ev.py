# -*- coding: utf-8 -*-
"""ABILITY-HOST-NAMES-EV 探针：0x6f56b6f0/0x6f573b10 两体业务名定谳（menu 台账 R408 沿留④）。

用法：
  python -I evidence/parsers/probe_ability_host_names_ev.py          # 打印并自检
  python -I evidence/parsers/probe_ability_host_names_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_ability_host_names_ev.py --check  # 校验盘面摘要字节一致

面（任务记录 .zcode/plans/ability-host-names-ev-20261216.md；menu 台账 R408 沿留④·R413/R414 照录）：
  Q1 0x6f56b6f0 真入口勘正＝0x6f56b690（0x6f56b6f0 为体内分支目标）＋extent [0x6f56b690,0x6f56b7c3)。
  Q2 RTTI 安装＝0x6f56b690 ∈ vtable 0x6fa02a10 slot47（vt+0xbc）·COL .?AVCMissileThunderBolt@@
     ＝业务名「CMissileThunderBolt slot47」。
  Q3 slot47 体级站钉（owner 句柄解析/单位有效性门/Spell Shield/终局 slot42/目标句柄解析/过滤器/
     'BPSE' 四CC 常量＋GetOrAdd/0x6f3cdc00 就地构造/能力 slot216/替身构造＋slot214＋0x6f46e090）。
  Q4 0x6f573b10（＋壳 0x6f573c10）业务名＝fn 0x6f56a7f0 的逐目标枚举回调（0x6f661060 注册站）；
     fn 0x6f56a7f0＝四能力类 vt slot269（vt+0x434）共用（E-0310「自身 AOE 扫圆/范围伤害」在库 join）。
  Q5 回调体站钉（slot71/194/0x6f654740/0x6f3f7410/0x6f038ae0/slot267/0x6f685690/slot72/门/slot59/
     record 存取/slot69/slot268/[0x6fbb81d4] 缺省）。
  Q6 工厂簇正面证据（0x6f573c40→CAbilityBuildQueue/0x6f573cd0→CAbilityCargo/0x6f573d60 三工厂
     ＋基构造体 0x6f3cb090/0x6f3cac90/0x6f555200）＋R408 被调集误归翻正（12 体 E8 站全在体外）。
  Q7 勘正钉：0x6f573c02＝CC 垫起点（壳真起点 0x6f573c10 15B）；壳 .text imm 引用站 0x6f56a868；
     门输入寄存器＝ecx（体首 push edi; mov edi,ecx）。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach；只读盘面 Game.dll。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

from probe_e0324_doodad_audio_static import (
    GAME_DLL_SHA256,
    load_pe,
    va2off as _va2off_secs,
)

SUMMARY_REL = os.path.join("evidence", "summaries", "ability-host-names-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = False

data, base, secs = load_pe(GAME)
sha_now = hashlib.sha256(data).hexdigest()
check("Game.dll sha256 基准", sha_now == GAME_DLL_SHA256, sha_now[:16] + "…")


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    return struct.unpack_from("<I", data, va2off(va))[0]


def rb(va, n):
    o = va2off(va)
    return data[o:o + n]


tsec = [(sva, raw, min(v, r)) for name, sva, v, raw, r in secs if name == ".text"][0]
sva, raw, sz = tsec
c = data[raw:raw + sz]


def disasm(entry, maxb):
    off = va2off(entry)
    return list(md.disasm(data[off:off + maxb], entry))


def e8_sites(target):
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE8 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def e9_sites(target):
    return [sva + i for i in range(len(c) - 5)
            if c[i] == 0xE9 and
            (sva + i + 5 + struct.unpack_from("<i", c, i + 1)[0]) & 0xFFFFFFFF == target]


def all_refs(val):
    hits = []
    for name, sva2, v, raw2, r in secs:
        if name not in (".text", ".rdata", ".data"):
            continue
        seg = data[raw2:raw2 + min(v, r)]
        idx = 0
        while True:
            j = seg.find(struct.pack("<I", val), idx)
            if j < 0:
                break
            hits.append((name, sva2 + j))
            idx = j + 1
    return hits


def rtti_name(vft):
    if va2off(vft - 4) is None:
        return None
    prev = rd(vft - 4)
    if va2off(prev) is None:
        return None
    sig, _o, _cd, ptd, _pcd = struct.unpack_from("<5I", data, va2off(prev))
    if sig != 0 or va2off(ptd + 8) is None:
        return None
    o = va2off(ptd + 8)
    nm = data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return nm if nm.startswith(".?A") else None


def transcribe(lo, hi):
    for x in disasm(lo, hi - lo):
        emit(f"  0x{x.address:x}  {x.bytes.hex():<20} {x.mnemonic} {x.op_str}")


emit("=" * 72)
emit("ABILITY-HOST-NAMES-EV 摘要（menu 台账 R408 沿留④·0x6f56b6f0/0x6f573b10 两体业务名）")
emit("零桥 capstone 通道·零 REA job·只读 Game.dll·sha256 " + sha_now)
emit("=" * 72)

# ---------------------------------------------------------------- Q1 真入口勘正
emit("")
emit("## Q1 0x6f56b6f0 真入口勘正＝0x6f56b690（R408 起点仍为体内分支目标）")

check("Q1.cc-before-entry", rb(0x6f56b68e, 2) == b"\xcc\xcc", rb(0x6f56b68e, 2).hex())
check("Q1.prologue-0x6f56b690", rb(0x6f56b690, 10) == bytes.fromhex("558bec83ec2853578bd9"),
      rb(0x6f56b690, 10).hex() + " = push ebp; mov ebp,esp; sub esp,0x28; push ebx; push edi; mov ebx,ecx")
check("Q1.branch-target-0x6f56b6f0", rb(0x6f56b6ee, 4) == bytes.fromhex("33c0eb05"),
      rb(0x6f56b6ee, 4).hex() + " = xor eax,eax; jmp 0x6f56b6f7（0x6f56b6f0 非入口）")
tail = disasm(0x6f56b7c2, 1)
check("Q1.extent-end", len(tail) == 1 and tail[0].bytes == b"\xc3" and rb(0x6f56b7c3, 1) == b"\xcc",
      "ret@0x6f56b7c2＋CC@0x6f56b7c3 → extent [0x6f56b690,0x6f56b7c3) 307B")
check("Q1.r408-start-unreferenced",
      e8_sites(0x6f56b6f0) == [] and e9_sites(0x6f56b6f0) == [] and all_refs(0x6f56b6f0) == [],
      "E8=0 E9=0 全节 dword ref=0（0x6f56b6f0 自身无独立引用）")

# ---------------------------------------------------------------- Q2 RTTI 安装
emit("")
emit("## Q2 RTTI 安装＝CMissileThunderBolt vt 0x6fa02a10 slot47（vt+0xbc）")

refs_b690 = all_refs(0x6f56b690)
check("Q2.entry-rdata-ref", refs_b690 == [(".rdata", 0x6fa02acc)],
      str([(n, hex(a)) for n, a in refs_b690]))
check("Q2.slot-value", rd(0x6fa02acc) == 0x6f56b690, f"rd(0x6fa02acc)=0x{rd(0x6fa02acc):x}")
slot = (0x6fa02acc - 0x6fa02a10) // 4
check("Q2.slot-index", slot == 47 and (0x6fa02acc - 0x6fa02a10) == 0xBC,
      f"vt+0xbc → slot{slot}")
nm = rtti_name(0x6fa02a10)
check("Q2.col-name", nm == ".?AVCMissileThunderBolt@@", nm)
emit("业务名①：0x6f56b690＝CMissileThunderBolt vt 0x6fa02a10 slot47（vt+0xbc）")
emit("（CMissileThunderBolt/CMissileThunderBoltTwo 两 COL 在 e0002 RTTI 全类表在册；")
emit(" E-0310 AHtb/ANfb 行＝CAbilityThunderBolt/FireBolt 发射的单体追踪弹道宿主类族。）")

# ---------------------------------------------------------------- Q3 slot47 体级站钉
emit("")
emit("## Q3 slot47 体级站钉（extent [0x6f56b690,0x6f56b7c3) 307B）")

PINS_BODY = [
    (0x6f56b69a, "e801941400", "call 0x6f6b4aa0（[this+0xa0/+0xa4] 句柄对解析→0x6f044150 尾跳）"),
    (0x6f56b6a1, "e8dac30f00", "call 0x6f667a80 单位有效性门（ecx=解析值→edi=owner 单位）"),
    (0x6f56b6c1, "e8da2bf0ff", "call 0x6f46e2a0（Spell Shield 拦截·E-0310 L405 join）"),
    (0x6f56b6ce, "ff90a8000000", "call [eax+0xa8]（this slot42＝E-0250 延迟对象终局槽同型）"),
    (0x6f56b6dc, "e86f6d1400", "call 0x6f6b2450"),
    (0x6f56b6f2, "e8598aadff", "call 0x6f044150 handle-pair-resolve（[this+0x2c/+0x30]）"),
    (0x6f56b6f9, "e882c30f00", "call 0x6f667a80（ecx=解析值→[ebp-4]=单位）"),
    (0x6f56b74f, "e8bc67faff", "call 0x6f511f10（'BPSE' 四CC常量返回体）"),
    (0x6f56b757, "e8e43cf0ff", "call 0x6f46f440（库称 GetOrAdd/Unit_FindAbility·ecx=edi）"),
    (0x6f56b768, "e89324e6ff", "call 0x6f3cdc00（就地构造·[ebp-0x28]）"),
    (0x6f56b785, "ff9060030000", "call [eax+0x360]（能力 slot216）"),
    (0x6f56b792, "e87982f1ff", "call 0x6f483a10（替身构造·能力空支）"),
    (0x6f56b7ae, "ff9258030000", "call [edx+0x358]（slot214）"),
    (0x6f56b7b7, "e8d428f0ff", "call 0x6f46e090"),
]
for site, hexes, note in PINS_BODY:
    check(f"Q3.{site:x}", rb(site, len(hexes) // 2) == bytes.fromhex(hexes), note)

filters = [
    (0x6f56b703, "0f84b4000000", "je 0x6f56b7bd（门败退）"),
    (0x6f56b70b, "0f84ac000000", "test edi,edi je（owner 空）"),
    (0x6f56b711, "f7475c00010000", "test [edi+0x5c],0x100（隐藏旗）"),
    (0x6f56b71e, "f6472008", "test byte [edi+0x20],8"),
    (0x6f56b72c, "ff9014010000", "call [eax+0x114]（edi slot69）＋test al,8"),
    (0x6f56b73e, "ff901c010000", "call [eax+0x11c]（edi slot71）"),
]
for site, hexes, note in filters:
    check(f"Q3.filter-{site:x}", rb(site, len(hexes) // 2) == bytes.fromhex(hexes), note)

check("Q3.0x511f10-cc", rb(0x6f511f10, 6) == bytes.fromhex("b845535042c3"),
      "mov eax,0x42505345; ret（'BPSE' MSB-first；内存字节 45 53 50 42）")
check("Q3.0x511f20-cc", rb(0x6f511f20, 6) == bytes.fromhex("b852414242c3"),
      "同带常量体 0x42424152")
check("Q3.0x511f30-cc", rb(0x6f511f30, 6) == bytes.fromhex("b876727042c3"),
      "同带常量体 0x42707276")

# ---------------------------------------------------------------- Q3b 协作原语体钉
emit("")
emit("## Q3b 协作原语体钉")

check("Q3b.0x6f6b4aa0",
      rb(0x6f6b4aa0, 27) == bytes.fromhex("8b81a400000081c1a0000000230183f8ff750333c0c3e995f698ff"),
      rb(0x6f6b4aa0, 27).hex() + " = [+0xa0/+0xa4] & -1 → 0；非 -1 尾跳 0x6f044150")
check("Q3b.0x6f6b4ac0-sibling",
      rb(0x6f6b4ac0, 27) == bytes.fromhex("8b819c00000081c198000000230183f8ff750333c0c3e975f698ff"),
      rb(0x6f6b4ac0, 27).hex() + " = 同形兄弟（+0x98/+0x9c）")
check("Q3b.gate-input-ecx", rb(0x6f667a80, 7) == bytes.fromhex("578bf985ff744c"),
      rb(0x6f667a80, 7).hex() + " = push edi; mov edi,ecx; test edi,edi; je（输入寄存器＝ecx）")

# ---------------------------------------------------------------- Q4 壳与回调注册
emit("")
emit("## Q4 0x6f573b10＝0x6f56a7f0（AOE 扫圆）的逐目标枚举回调")

check("Q4.body-prologue", rb(0x6f573b10, 9) == bytes.fromhex("558bec83ec30535657"),
      rb(0x6f573b10, 9).hex())
ret8 = disasm(0x6f573bff, 3)
check("Q4.body-extent-end", len(ret8) == 1 and ret8[0].bytes == b"\xc2\x08\x00",
      "ret 8@0x6f573bff → extent [0x6f573b10,0x6f573c02) 242B")
check("Q4.cc-pad", rb(0x6f573c02, 14) == b"\xcc" * 14,
      "0x6f573c02..0x6f573c0f＝14B CC 垫（R408 记『0x6f573c02 微壳』＝垫起点误作壳起点）")
check("Q4.shell-bytes", rb(0x6f573c10, 15) == bytes.fromhex("52518b0ae8f7feffffb801000000c3"),
      rb(0x6f573c10, 15).hex() + " = push edx; push ecx; mov ecx,[edx]; call 0x6f573b10; mov eax,1; ret（15B）")
check("Q4.shell-ref-site", rb(0x6f56a868, 5) == bytes.fromhex("68103c576f"),
      "push 0x6f573c10@0x6f56a868（fn 0x6f56a7f0 内＝0x6f661060 第 1 栈参）")
check("Q4.enumerator-call", rb(0x6f56a86d, 5) == bytes.fromhex("e8ee670f00"),
      "call 0x6f661060@0x6f56a86d（E-0250 L471『SEH 通用对象枚举查询』join）")
check("Q4.enumerator-cleanup", rb(0x6f56a872, 3) == bytes.fromhex("83c42c"),
      "add esp,0x2c＝11 栈参")
check("Q4.fn56a7f0-prologue", rb(0x6f56a7f0, 7) == bytes.fromhex("558bec83ec4853"),
      rb(0x6f56a7f0, 11).hex() + " push ebp; mov ebp,esp; sub esp,0x48; push ebx; push esi")
check("Q4.fn56a7f0-extent-end", rb(0x6f56a89b, 3) == bytes.fromhex("c20c00") and rb(0x6f56a89e, 1) == b"\xcc",
      "ret 0xc@0x6f56a89b＋CC → extent [0x6f56a7f0,0x6f56a89e) 174B")
check("Q4.record-memset",
      rb(0x6f56a825, 2) == bytes.fromhex("6a44") and rb(0x6f56a827, 3) == bytes.fromhex("8d45b8")
      and rb(0x6f56a82a, 2) == bytes.fromhex("6a00") and rb(0x6f56a82c, 1) == b"\x50"
      and rb(0x6f56a82d, 5) == bytes.fromhex("e8886e2000"),
      "push 0x44/lea eax,&[ebp-0x48]/push 0/push eax→call 0x6f7716ba memset（record 0x44B＝17 dword）")
check("Q4.record-0-ability", rb(0x6f56a83d, 3) == bytes.fromhex("8975b8"),
      "mov [ebp-0x48],esi（record[0]＝ability＝回调 this）")
check("Q4.flags-shaping",
      rb(0x6f56a838, 5) == bytes.fromhex("25ff0fffff") and rb(0x6f56a840, 5) == bytes.fromhex("0d00000100"),
      "[esi+0x4c]&0xffff0fff→|0x10000→[ebp+0x10]!=0 再 |0x8000")
check("Q4.shell-e8-caller", e8_sites(0x6f573b10) == [0x6f573c14],
      str([hex(s) for s in e8_sites(0x6f573b10)]))
check("Q4.shell-refs", all_refs(0x6f573c10) == [(".text", 0x6f56a869)],
      str([(n, hex(a)) for n, a in all_refs(0x6f573c10)]) + "（R408『壳零 ref』翻正）")

# ---------------------------------------------------------------- Q5 回调体站钉
emit("")
emit("## Q5 回调体 0x6f573b10 站钉（this=ability·edi=枚举单位·[ebp+0xc]=record）")

PINS_CB = [
    (0x6f573b22, "ff901c010000", "call [eax+0x11c]（edi slot71 过滤）"),
    (0x6f573b31, "ff9008030000", "call [eax+0x308]（esi slot194＝订单名 getter 族·CAbilityCargoDrop 先例）"),
    (0x6f573b3a, "e8010c0e00", "call 0x6f654740"),
    (0x6f573b51, "e8ba38e8ff", "call 0x6f3f7410（this=esi·[esi+0x50]→[ebp-8] 规格取值）"),
    (0x6f573b7d, "e85e4facff", "call 0x6f038ae0（host-fallback·库称谓）"),
    (0x6f573b94, "ff902c040000", "call [eax+0x42c]（esi slot267）"),
    (0x6f573ba1, "e8ea1a1100", "call 0x6f685690（E-0240 WidgetDamageData 单一构造源 join）"),
    (0x6f573bb6, "ff9020010000", "call [eax+0x120]（edi slot72）"),
    (0x6f573bbe, "e8bd3e0f00", "call 0x6f667a80（门→ebx=单位）"),
    (0x6f573bcd, "ff92ec000000", "call [edx+0xec]（unit slot59＝record 下标）"),
    (0x6f573bd6, "895c8104", "mov [ecx+eax*4+4],ebx（record[下标+1]=单位）"),
    (0x6f573bde, "ff9014010000", "call [eax+0x114]（unit slot69·al&8 过滤）"),
    (0x6f573bf3, "ff9030040000", "call [eax+0x430]（esi slot268＝E-0310 vt+0x430 挂 Buff 槽 join）"),
    (0x6f573b5e, "a1d481bb6f", "mov eax,[0x6fbb81d4]（规格缺省常量支）"),
]
for site, hexes, note in PINS_CB:
    check(f"Q5.{site:x}", rb(site, len(hexes) // 2) == bytes.fromhex(hexes), note)

# ---------------------------------------------------------------- Q6 slot269 安装
emit("")
emit("## Q6 fn 0x6f56a7f0＝四能力类 vt slot269（vt+0x434）共用（E-0310 在库 join）")

SLOTS269 = [
    (0x6fa0390c, 0x6fa03d40, ".?AVCAbilityFrostNova@@"),
    (0x6fa040c8, 0x6fa044fc, ".?AVCAbilityThunderClap@@"),
    (0x6fa04514, 0x6fa04948, ".?AVCAbilityStomp@@"),
    (0x6fa04cd0, 0x6fa05104, ".?AVCAbilityCreepThunderClap@@"),
]
for vft, ref, expect in SLOTS269:
    ok = rd(ref) == 0x6f56a7f0 and (ref - vft) == 0x434 and rtti_name(vft) == expect
    check(f"Q6.vt0x{vft:x}", ok,
          f"ref 0x{ref:x}→0x{rd(ref):x}·vt+0x{ref - vft:x} slot{(ref - vft) // 4}·COL={rtti_name(vft)}")
check("Q6.zero-e8-caller", e8_sites(0x6f56a7f0) == [], "纯虚槽面（E-0310 经 vt+0x424/0x428 语义间接调用）")

# ---------------------------------------------------------------- Q7 工厂簇
emit("")
emit("## Q7 邻域工厂簇（R408 被调集误归的正面归属）")

check("Q7.factory-c40-vtstore", rb(0x6f573c96, 6) == bytes.fromhex("c706689d9a6f"),
      "mov [esi],0x6f9a9d68@0x6f573c96")
check("Q7.factory-c40-col", rtti_name(0x6f9a9d68) == ".?AVCAbilityBuildQueue@@", rtti_name(0x6f9a9d68))
check("Q7.factory-c40-basector", rb(0x6f573c91, 5) == bytes.fromhex("e8fa73e5ff"), "call 0x6f3cb090（基构造）")
check("Q7.factory-cd0-vtstore", rb(0x6f573d26, 6) == bytes.fromhex("c7063433a16f"),
      "mov [esi],0x6fa13334@0x6f573d26")
check("Q7.factory-cd0-col", rtti_name(0x6fa13334) == ".?AVCAbilityCargo@@", rtti_name(0x6fa13334))
check("Q7.factory-cd0-basector", rb(0x6f573d21, 5) == bytes.fromhex("e86a6fe5ff"), "call 0x6f3cac90（基构造）")
check("Q7.factory-d60-third", rb(0x6f573db1, 5) == bytes.fromhex("e84a14feff"), "call 0x6f555200（第三族基构造）")

MISATTR = [0x6f3cac90, 0x6f3cb090, 0x6f3cc380, 0x6f3cc960, 0x6f3cca20, 0x6f3ccd30,
           0x6f48a960, 0x6f48ae60, 0x6f48c9d0, 0x6f48cbe0, 0x6f48cde0, 0x6f04d150]
LO, HI = 0x6f573b10, 0x6f573c1f
mis = {hex(t): [hex(s) for s in e8_sites(t) if LO <= s <= HI] for t in MISATTR}
check("Q7.no-misattr-callee-in-body", all(v == [] for v in mis.values()),
      "R408 所列 12 体 E8 站全在 [0x6f573b10,0x6f573c1f) 之外＝被调集误归翻正")
REALC = [0x6f654740, 0x6f3f7410, 0x6f038ae0, 0x6f685690, 0x6f667a80]
sites_in = {hex(t): [hex(s) for s in e8_sites(t) if LO <= s < 0x6f573c02] for t in REALC}
check("Q7.real-callee-set", all(v != [] for v in sites_in.values()),
      "本体真 E8 被调集＝" + str(sites_in))

# ---------------------------------------------------------------- 转录
emit("")
emit("## T1 slot47 全转录 [0x6f56b690,0x6f56b7c3)")
transcribe(0x6f56b690, 0x6f56b7c3)

emit("")
emit("## T2 回调体＋垫＋壳全转录 [0x6f573b10,0x6f573c1f)")
transcribe(0x6f573b10, 0x6f573c1f)

emit("")
emit("## T3 fn 0x6f56a7f0（AOE 扫圆）全转录 [0x6f56a7f0,0x6f56a89e)")
transcribe(0x6f56a7f0, 0x6f56a89e)

emit("")
emit("## T4 0x6f46f440 头/尾（观测·不钉）")
transcribe(0x6f46f440, 0x6f46f4a0)

# ---------------------------------------------------------------- 结论块
emit("")
emit("=" * 72)
emit("## 结论")
emit("①0x6f56b6f0 真入口＝0x6f56b690＝CMissileThunderBolt vt 0x6fa02a10 slot47（vt+0xbc）")
emit("  ＝弹体命中/终局处理（owner[+0xa0] 解析→门→Spell Shield[+0xac/+0xb0]→拦截即 slot42 终局；")
emit("  目标[+0x2c/+0x30] 解析→门→owner 过滤→'BPSE' GetOrAdd→0x6f3cdc00 就地构造→能力 slot216/")
emit("  替身 0x6f483a10→slot214→0x6f46e090）。E-0310 AHtb/ANfb 弹道宿主类族。")
emit("②0x6f573b10（壳 0x6f573c10）＝0x6f56a7f0 的逐目标枚举回调（0x6f661060 注册）；")
emit("  0x6f56a7f0＝CAbility{FrostNova,ThunderClap,Stomp,CreepThunderClap} vt slot269（vt+0x434）")
emit("  共用＝E-0310『自身 AOE 扫圆/范围伤害』；回调逐目标：slot194 订单名→0x6f654740 过滤→")
emit("  0x6f3f7410/[esi+0x50] 或 [0x6fbb81d4] 缺省→slot267→0x6f685690 伤害数据→unit slot72→")
emit("  门→slot59 下标→record[下标+1]→slot69→slot268（vt+0x430 挂 Buff）。")
emit("③勘正候选（登记不翻原文）：R408③ 0x6f56b6f0 起点仍非（真入口 0x6f56b690·虚槽安装）；")
emit("  R408③『0x6f573c02 微壳 29B 零 ref』→壳＝0x6f573c10 15B 且有 .text imm 站 0x6f56a868；")
emit("  R408③ 0x6f573b10 本体被调集误归（12 体属邻域工厂簇）；E-0313 门『edi 输入』→ecx。")
emit("=" * 72)

fail = sum(1 for _, ok in CHECKS if not ok)
emit("")
emit(f"TOTAL {len(CHECKS)} checks, FAIL={fail}")

summary = "\n".join(EMIT_LINES) + "\n"

if "--write" in sys.argv:
    if fail:
        print(f"REFUSED --write: {fail} FAIL")
        sys.exit(1)
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "wb") as f:
        f.write(summary.encode("utf-8"))
    print(f"WROTE {SUMMARY_REL} sha256={hashlib.sha256(summary.encode()).hexdigest()}")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read().decode("utf-8")
    same = disk == summary
    print(f"CHECK {'MATCH' if same else 'MISMATCH'} sha256={hashlib.sha256(summary.encode()).hexdigest()}")
    sys.exit(0 if same else 1)
else:
    print(summary)
    sys.exit(0 if fail == 0 else 1)
