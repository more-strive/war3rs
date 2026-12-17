# -*- coding: utf-8 -*-
"""BATTLE-DEADTAILS-EV 探针（battle 台账 R447）：R444 沿留④⑤＝GetKillingUnit 链尾两深体体级。

用法：
  python -I evidence/parsers/probe_battle_deadtails_ev.py          # 打印并自检
  python -I evidence/parsers/probe_battle_deadtails_ev.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_battle_deadtails_ev.py --check  # 校验盘面摘要字节一致

面（R444 沿留④「wrap 0x6f2651d0 深体＝按需」＋⑤「0x6f1d0a10 SEH 句柄解析深体＝按需」
本刀闭合＝GetKillingUnit 全链零在档体全闭；查库先行＝两址全库零体级在档＝空洞补证）：
  Q1 wrap `0x6f2651d0` [0x6f2651d0,0x6f265312) 322B/103 条 ret 8（双出口 0x6f265304 主
     ret／0x6f26530f 早退 ret）＝(ecx=ctx C·arg1=对象 P·arg2=V)：
     ①P==0→尾段 xor/ret=**0（null 门返 0 非拒）**；②tag 链 {tag=[P+0xc],id=[P+0x10]}→
     `0x6f037350`（R444 ⑤ 在档门）→'agl+'(0x2b61676c) 门 cmove→[obj+0x20]==0 门→败皆
     返 0；③查重桶（C+0x1c0 基·C+0x1c8 掩码·[edx+8] 计数/链头·[edx] 数组基·命中
     [node+0x18] 反查 C+0x19c 索引表（disp32 -0xbffffc 形）==P→**已注册早退 0x6f265309
     （eax=0x6f265247 装载 idx·语义候选=返既有注册序号·登记观察）**）；④注册主路＝
     C+0x188==0→**新句柄 H=C[+0x198]+0x100000**（[ebp-4]=`0x6f26aca0`(&C+0x194,H) 返回
     结构 S1）／!=0→池复用臂（C+0x18c 池数组·C+0x188 计数尾取·`0x6f0e6830` 链出·C+0x19c
     表位清 [pool-0x100000]*12=0·[ebp-4]=表槽址）；⑤注册记录 N2=`0x6f269320`(&C+0x1a4,
     id,0,0)→**N2[0]=id／N2+0x18=H／N2+0x1c=id**→`0x6f039050`(ecx=P·栈 {0x80267,C})＝
     **句柄注册事件键 0x80267 fire**→`0x6f0380b0`(S1+4·栈 P)→返 eax=**H**·S1[0]++（引用）
     ·S1+8=V（arg2 落 S1）。
  Q2 SEH 解析 `0x6f1d0a10` [0x6f1d0a10,0x6f1d0b46) 310B/112 条 ret（SEH 装设 scope
     0x6f8beb99·cookie 0x6fb6a774）＝(ecx=ctx 槽 5 原值 S)：①S==0→返 0；②session
     0x6fbe4238→`0x6f1c3200`→**`0x6f268380`(SS,S)**→**`0x6f1d4be0`(&local)**→edi=local[0]
     （包装节点）；③edi==0→0→{tag=[edi+0xc],id=[edi+0x10]}→`0x6f037350`→'agl+' 门→
     [obj+0x20]==0 门→败返 0；④obj[+4]++（引用）→esi=edi→**返回 [ebp-0x1c]=事件对象
     节点**（+0xc/+0x10=tag 对·+4=引用计数·GetKillingUnit killer 解析对座 [ecx+0x2c/
     0x30] 即落此节点）＝三支引用卸装（bl&2 local 节点／bl&1 esi／尾段 edi·计数零→
     vtable[0] 析构）。**SEH 体按静态转录惯例（ShowUnit 未决① 同例）零 uc 执行向量**。
  V 执行向量（uc 真字节·wrap 无 SEH 可执行；钩 0x6f26aca0/0x6f269320/0x6f039050/
     0x6f0380b0 替身捕获）：V-A null P→0；V-B 合成 ctx（C+0x188=0·C+0x198=0）＋句柄
     store（R444 V-C 同法）＋obj 'agl+'+0x20=0→**H=0x100000**＋0x80267 fire 站捕获
     (ecx=P)＋N[0]=id+1（注册写后引用 ++）＋N+0x18=H＋N+0x1c=id＋N+8=V；V-C obj
     +0x20=1→0；V-D 池复用臂（C+0x188=1·池尾 0x100007）→H=0x100007＋表清位捕获。
  Q3 查库 join＝E-0263 §5「FUN_6f2651d0(source,1) 源对象句柄注册＝GetTriggerUnit 族底座」
     同座（arg2=V 落 N+8·GetKillingUnit 传 0）；E-0247 死亡链/getting 源槽 3/5/6 同族
     （GetTriggerPlayer 槽 3／GetExpiredTimer 槽 5）；`0x6f037350`＝R444 ⑤ tag 体在档；
     新 callee 面 7 体（0x6f26aca0/0x6f0e6830/0x6f269320/0x6f039050/0x6f0380b0/
     0x6f268380/0x6f1d4be0）＝登记留沿留不逐。

零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach、零运行期探针、零视觉判读；
只读盘面 Game.dll；全量未跑〔多窗口令〕。
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off as _va2off_secs

SUMMARY_REL = os.path.join("evidence", "summaries", "battle-deadtails-ev.txt")
GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")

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


def va2off(va):
    return _va2off_secs(secs, va)


def rd(va):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return struct.unpack_from("<I", data, o)[0]


def rb(va, n):
    o = va2off(va)
    assert o is not None, f"VA {va:#x} not mapped"
    return data[o:o + n]


def disasm_at(va, n):
    return list(md.disasm(rb(va, n), va))


WRAP = 0x6F2651D0
SEHPARSE = 0x6F1D0A10
TAGBODY = 0x6F037350
DEAD_LEAF = 0x6F671FC0

# 首跑标定钉（recon10 机械派生）
BODIES = {
    WRAP: dict(end=0x6F265312, size=322,
               sha="4d67078aa0e507786d526832953e8a0f86473a0f5607a0bdf0bfdb129dc317b9",
               name="wrap 0x6f2651d0"),
    SEHPARSE: dict(end=0x6F1D0B46, size=310,
                   sha="820bcd05e4d1a27cb8969d875fadbb128edbd7e684be7ded453f58964c04af35",
                   name="slot5 SEH parse 0x6f1d0a10"),
}
for e in sorted(BODIES):
    meta = BODIES[e]
    blob = rb(e, meta["size"])
    sha = hashlib.sha256(blob).hexdigest()
    end = e + meta["size"]
    insns = disasm_at(e, meta["size"])
    check(f"Q.extent.{e:x}", sha == meta["sha"],
          f"[{e:#x},{end:#x}) {meta['size']}B/{len(insns)}条 sha={sha[:16]}…")
    emit(f"  {meta['name']}: [{e:#x},{end:#x}) {meta['size']}B/{len(insns)}条 sha={sha[:16]}…")

# ---------- Q1 wrap 形状（操作数机械派生） ----------
wr = disasm_at(WRAP, 322)
wm = {x.address: (x.mnemonic, x.op_str) for x in wr}
check("Q1.null.gate", wm[0x6F2651DC] == ("test", "ebx, ebx") and wm[0x6F2651DE] == ("je", "0x6f265307"),
      "P==0→0x6f265307 尾段")
check("Q1.null.ret", wm[0x6F265307] == ("xor", "eax, eax"), "尾段 xor eax,eax＝null/无效返 0")
check("Q1.tag.chain", wm[0x6F2651E4] == ("mov", "esi, dword ptr [ebx + 0x10]") and
      wm[0x6F2651E9] == ("mov", "ecx, dword ptr [ebx + 0xc]") and
      wm[0x6F2651EC] == ("call", hex(TAGBODY)),
      "{tag=[P+0xc],id=[P+0x10]}→0x6f037350")
check("Q1.agl.gate", wm[0x6F2651FB] == ("cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
      "'agl+' 门")
check("Q1.valid.gate", wm[0x6F26520D] == ("cmp", "dword ptr [ecx + 0x20], 0"),
      "[obj+0x20]==0 有效性门")
check("Q1.dedup.bucket", wm[0x6F265217] == ("mov", "eax, dword ptr [edi + 0x1c8]") and
      wm[0x6F265227] == ("mov", "eax, dword ptr [edi + 0x1c0]"),
      "查重桶＝C+0x1c8 掩码／C+0x1c0 数组基")
check("Q1.dedup.idxtab", wm[0x6F265253] == ("cmp", "dword ptr [ecx + edx*4 - 0xbffffc], ebx"),
      "命中反查 C+0x19c 索引表（disp32 -0xbffffc 形·登记观察）==P")
check("Q1.newhandle", wm[0x6F26526A] == ("mov", "eax, dword ptr [edi + 0x198]") and
      wm[0x6F265276] == ("add", "eax, 0x100000"),
      "新句柄 H=C[+0x198]+0x100000（C+0x188==0 空闲链臂）")
check("Q1.poolarm", wm[0x6F265285] == ("mov", "eax, dword ptr [edi + 0x18c]") and
      wm[0x6F26528D] == ("mov", "esi, dword ptr [eax + ecx*4]"),
      "池复用臂＝C+0x18c 池数组·C+0x188 计数尾取")
check("Q1.node.fill", wm[0x6F2652D3] == ("mov", "dword ptr [eax], esi") and
      wm[0x6F2652D8] == ("mov", "dword ptr [eax + 0x18], esi") and
      wm[0x6F2652DE] == ("mov", "dword ptr [eax + 0x1c], ecx"),
      "N[0]=id／N+0x18=H／N+0x1c=id")
check("Q1.fire80267", wm[0x6F2652CE] == ("push", "0x80267") and wm[0x6F2652E3] == ("call", "0x6f039050"),
      "句柄注册事件键 0x80267 fire（0x6f039050·ecx=P·栈 {0x80267,C}）")
check("Q1.ret.H", wm[0x6F2652F7] == ("mov", "eax, esi") and wm[0x6F265304] == ("ret", "8"),
      "返 eax=H·ret 8")
check("Q1.node.refcnt", wm[0x6F2652F9] == ("inc", "dword ptr [ebx]") and
      wm[0x6F2652FD] == ("mov", "dword ptr [ebx + 8], ecx"),
      "N[0]++（节点引用）·N+8=V（arg2 落节点）")
check("Q1.earlyexit", wm[0x6F265309] == ("pop", "edi") and wm[0x6F26530F] == ("ret", "8"),
      "已注册早退 0x6f265309（eax=idx@0x6f265247·语义候选登记观察）")

# ---------- Q2 SEH 解析形状 ----------
sp = disasm_at(SEHPARSE, 310)
sm = {x.address: (x.mnemonic, x.op_str) for x in sp}
check("Q2.seh.scope", sm[0x6F1D0A15] == ("push", "0x6f8beb99") and
      sm[0x6F1D0A27] == ("mov", "eax, dword ptr [0x6fb6a774]"),
      "SEH 装设 scope 0x6f8beb99／cookie 0x6fb6a774")
check("Q2.null.gate", sm[0x6F1D0A4C] == ("test", "esi, esi") and sm[0x6F1D0A4E] == ("jne", "0x6f1d0a64"),
      "S==0→返 0")
check("Q2.session.chain", sm[0x6F1D0A67] == ("call", "0x6f268380") and
      sm[0x6F1D0A70] == ("call", "0x6f1d4be0"),
      "0x6f268380(SS,S)→0x6f1d4be0(&local) 包装节点")
check("Q2.tag.reparse", sm[0x6F1D0A89] == ("call", hex(TAGBODY)) and
      sm[0x6F1D0A94] == ("cmp", "dword ptr [eax + 0xc], 0x2b61676c"),
      "{tag=[edi+0xc],id=[edi+0x10]}→tag 体→'agl+' 门")
check("Q2.valid.gate", sm[0x6F1D0AA9] == ("cmp", "dword ptr [edx + 0x20], 0"),
      "[obj+0x20]==0 有效性门")
check("Q2.ref.inc", sm[0x6F1D0AAF] == ("inc", "dword ptr [edi + 4]"),
      "obj+4 引用计数 ++")
check("Q2.ret.node", sm[0x6F1D0B31] == ("mov", "eax, dword ptr [ebp - 0x1c]"),
      "返回 [ebp-0x1c]=事件对象节点（killer 对座 +0x2c/+0x30 落此节点）")
check("Q2.ref.teardown", sm[0x6F1D0AF8] == ("call", "dword ptr [eax]") and
      sm[0x6F1D0B16] == ("call", "dword ptr [eax]"),
      "三支引用卸装（计数零→vtable[0] 析构·站 0x6f1d0af8/0x6f1d0b16）")
emit("  SEH 体按静态转录惯例（ShowUnit 未决① 同例）零 uc 执行向量")

# ---------- V 执行向量（uc 真字节·wrap） ----------
emit()
emit("== V 执行向量（uc_emu32·wrap 无 SEH） ==")
from uc_emu32 import Machine

m = Machine(GAME)
fire_calls = []
link_calls = []
s1_node = [0]
rec_node = [0]
linkb_calls = []


def _hook_aca0(mm, argbase):
    s1 = m.alloc(0x40)          # aca0 返回结构 S1（终段 S1[0]++/S1+8=arg2/S1+4 链接）
    s1_node[0] = s1
    link_calls.append(mm.r32(argbase))
    return 4, s1


def _hook_e6830(mm, argbase):
    return 4, 0


def _hook_9320(mm, argbase):
    n = m.alloc(0x40)           # 0x6f269320 返回注册记录 N2 {0=id,+0x18=H,+0x1c=id}
    rec_node[0] = n
    return 16, n


def _hook_9050(mm, argbase):
    fire_calls.append((mm.r32(argbase), mm.r32(argbase + 4)))
    return 8, 0


def _hook_80b0(mm, argbase):
    linkb_calls.append(mm.r32(argbase))
    return 4, 0


m.add_func_hook(0x6F26ACA0, _hook_aca0)
m.add_func_hook(0x6F0E6830, _hook_e6830)
m.add_func_hook(0x6F269320, _hook_9320)
m.add_func_hook(0x6F039050, _hook_9050)
m.add_func_hook(0x6F0380B0, _hook_80b0)

C = m.alloc(0x300)
STORE = m.alloc(0x80)
ARR = m.alloc(0x40 * 8)
OBJ = m.alloc(0x100)
m.w32(C + 0x1C8, 0xFFFFFFFF)  # 查重掩码=-1＝dedup 关闭配置（0x6f26521d je 短路直通注册主路）
m.w32(0x6FBE40A8, STORE)
m.w32(STORE + 0x1C, 0x40)
m.w32(STORE + 0x0C, ARR)

# V-A null P→0
fire_calls.clear()
eax, _ = m.call(WRAP, args=(0, 0), ecx=C, max_insns=1024)
check("V-A.null", eax == 0 and len(fire_calls) == 0, f"→{eax} fire={len(fire_calls)}")

# V-B 有效对象→H=0x100000＋注册节点全字段＋0x80267 fire
P = m.alloc(0x100)
m.w32(P + 0x0C, 0x11)   # tag
m.w32(P + 0x10, 0x22)   # id
m.w32(ARR + 0x11 * 8, 0xFFFFFFFE)
m.w32(ARR + 0x11 * 8 + 4, OBJ)
m.w32(OBJ + 0x18, 0x22)
m.w32(OBJ + 0x20, 0)
m.w32(OBJ + 0x0C, 0x2B61676C)  # 'agl+'（wrap 二级门在 obj+0xc 复验）
fire_calls.clear()
link_calls.clear()
linkb_calls.clear()
s1_node[0] = 0
rec_node[0] = 0
eax, _ = m.call(WRAP, args=(P, 0x77), ecx=C, max_insns=4096)
S1 = s1_node[0]
N2 = rec_node[0]
H_EXPECT = m.r32(C + 0x198) + 0x100000
check("V-B.hit.H", eax == H_EXPECT, f"H={eax:#x}（期望 C[+0x198]+0x100000）")
check("V-B.fire", fire_calls == [(0x80267, C)], f"0x80267 fire 站 {[(hex(a), hex(b)) for a, b in fire_calls]}")
check("V-B.rec.fields", m.r32(N2 + 0x18) == H_EXPECT and m.r32(N2 + 0x1C) == 0x22,
      f"N2+0x18={m.r32(N2 + 0x18):#x}(=H) N2+0x1c={m.r32(N2 + 0x1C):#x}(=id)")
check("V-B.s1.fields", m.r32(S1) == 1 and m.r32(S1 + 8) == 0x77,
      f"S1[0]={m.r32(S1)}(aca0 初值 0+inc) S1+8={m.r32(S1 + 8):#x}(=arg2)")
check("V-B.handles", len(link_calls) == 1 and len(linkb_calls) == 1 and linkb_calls[0] == P,
      f"aca0={len(link_calls)} 80b0={len(linkb_calls)}(arg=P)")

# V-C obj+0x20=1→0
m.w32(OBJ + 0x20, 1)
fire_calls.clear()
eax, _ = m.call(WRAP, args=(P, 0), ecx=C, max_insns=4096)
check("V-C.gate", eax == 0 and len(fire_calls) == 0, f"→{eax} fire={len(fire_calls)}")
m.w32(OBJ + 0x20, 0)

# V-D 池复用臂（C+0x188=1·池尾 0x100007；清位/lea 形无 disp＝基=C+0x19c 直值）
POOL = m.alloc(0x40)
IDXBASE = m.alloc(0x400)
m.w32(C + 0x188, 1)
m.w32(C + 0x18C, POOL)
m.w32(POOL, 0x100007)
m.w32(C + 0x19C, IDXBASE)
m.w32(C + 0x198, 0)
fire_calls.clear()
eax, _ = m.call(WRAP, args=(P, 0), ecx=C, max_insns=4096)
slot_val = m.r32(IDXBASE + (0x100007 - 0x100000) * 12)
check("V-D.pool", eax == 0x100007 and slot_val == 1 and fire_calls == [(0x80267, C)],
      f"H={eax:#x} 表槽终值={slot_val}（清位后 S1[0]++）fire={len(fire_calls)}")
m.w32(C + 0x188, 0)

# ---------- 汇总 ----------
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
emit()
emit(f"TOTAL {len(CHECKS)} checks: {npass} PASS / {nfail} FAIL")
emit(f"Game.dll sha256: {sha_now}")
emit("BATTLE-DEADTAILS-EV（battle 台账 R447）＝R444 沿留④⑤ GetKillingUnit 链尾两深体体级"
     "（wrap 0x6f2651d0 322B 全形＋SEH 解析 0x6f1d0a10 310B 静态转录）＝句柄注册事件键 "
     "0x80267 首钉。零 REA job、零 crates/ 改动、零 War3.exe 启动/attach、零运行期探针。")

out = "\n".join(EMIT_LINES) + "\n"
print(out)

if "--write" in sys.argv:
    if nfail:
        sys.exit(f"REFUSED: {nfail} FAIL")
    os.makedirs(os.path.dirname(SUMMARY_REL), exist_ok=True)
    with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    print(f"SUMMARY WRITTEN {SUMMARY_REL} {len(out.encode('utf-8'))}B")
elif "--check" in sys.argv:
    with open(SUMMARY_REL, "rb") as f:
        disk = f.read()
    same = disk == out.encode("utf-8")
    print(f"CHECK {'SAME' if same else 'MISMATCH'} sha256={hashlib.sha256(disk).hexdigest()}")
    sys.exit(0 if same else 1)
elif nfail:
    sys.exit(f"{nfail} FAIL")
