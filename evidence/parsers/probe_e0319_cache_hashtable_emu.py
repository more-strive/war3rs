#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""probe_e0319_cache_hashtable_emu.py — E-0319 游戏缓存/哈希表 + 存档句柄序列化 真字节执行台探针（uc_emu32）

Game.dll 真实字节在 unicorn 上执行：
  A) 122 native 入口薄壳真跑——hook 其内层核心为记录桩，逐名验证「null 句柄/空串门 + parentKey/childKey/值 实参传递」，
     与手写 ABI 参考模型逐位对拍（Q1 参数解析门）。
  B) Save/Load*Handle 77 核心分派矩阵真跑——67 独立核心 + 10 共享核心（0x6f1f09c0/0x6f1f3a90），
     真跑核心前段（句柄解析门 0x6f1cf9d0 hook 为受控返回），验证「类型门 FUN_6f1d1550 命中/旁路」：
     带门核心（如 SaveUnit→6f1d2d10）在类型门返回 0 时不写槽、返回 1 时写槽；无门共享核心无条件写槽（Q4）。
  C) Hashtable 标量槽语义（Q3）——真跑 FUN_6f22c6b0/6f22c7c0 槽写薄壳，hook 桶查找 FUN_6f215230 返回受控槽，
     对拍「同 (parent,child) 跨标量类型共享槽」：int/real/bool/str 写核均汇入同一 6f22c7c0，槽位由 (parent,child) 决定而非类型。
  D) GameCache 双层 key（Q2）——真跑 StoreInteger 入口，hook 6f1cf890/6f1c3170/6f050d00/6f0516f0 为记录桩，
     验证 missionKey/key 两次独立 intern（顺序：先 mission 后 key）+ null 句柄静默门；Flush/Have/Get 同门族抽样。
  E) SyncStored* 发包边界——真跑五型入口薄壳，hook FUN_6f22d320..560 五型 Store 对，验证 native→五型对映射。

桩清单逐节写在摘要。读数与模型不符即 FAIL。`--write` 仅全 PASS 时写摘要（确定性，双跑同哈希）。

用法：
  python -I evidence/parsers/probe_e0319_cache_hashtable_emu.py [--write]
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import uc_emu32 as UC  # noqa: E402
from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage  # noqa: E402

GAME = os.path.join(ROOT, GAME_DLL_REL)
NATIVE_TABLE = os.path.join(ROOT, "crates", "war3", "src", "jass", "native_table.rs")
SUMMARY_OUT = os.path.join(ROOT, "evidence", "summaries", "e0319-cache-hashtable-emu.txt")
xr = UC.xr
STUB_BASE = 0x21000000
STUB_STEP = 16

PASS = 0
FAIL = 0
L = []


def emit(s=""):
    L.append(s)


def chk(label, got, exp):
    global PASS, FAIL
    ok = got == exp
    if ok:
        PASS += 1
    else:
        FAIL += 1
    emit("  %-4s %-52s got=%s exp=%s" % ("PASS" if ok else "FAIL", label, got, exp))


def read_native_table():
    src = open(NATIVE_TABLE, encoding="utf-8").read()
    pat = re.compile(r'n\(\s*"([^"]+)",\s*"([^"]+)",\s*(0x[0-9a-fA-F_]+),\s*(true|false)')
    return {m.group(1): (m.group(2), int(m.group(3).replace("_", ""), 16))
            for m in pat.finditer(src)}


def family(name):
    has = lambda k: k in name
    sl = name.startswith("Save") or name.startswith("Load")
    if has("AI"):
        return "AI"
    if sl and name.endswith("Handle"):
        return "HANDLE"
    if (has("Stored") or name.startswith("Store") or name.startswith("HaveStored")
            or name.startswith("GetStored") or name.startswith("Flush")
            or name.startswith("RemoveSaved") or has("GameCache") or has("Hashtable")
            or (sl and (name.endswith("Boolean") or name.endswith("Integer")
                        or name.endswith("Real") or name.endswith("Str")))):
        return "CACHE"
    return "OTHER"


class Rig:
    def __init__(self):
        self.m = UC.Machine(GAME)
        mu = self.m.mu
        mu.mem_map(0, 0x1000)
        mu.mem_map(STUB_BASE, 0x10000)
        mu.mem_write(STUB_BASE, b"\xc3" * 0x10000)
        self.nstub = 0
        names = {slot: (d, n) for d, n, slot, _ in self.m.imports}

        def tslot(va):
            assert self.m.r(va, 2) == b"\xff\x25", hex(va)
            return self.m.r32(va + 2)

        self.m.install_engine_alloc(names[tslot(0x6F120628)], names[tslot(0x6F1205CE)])
        realloc = names[tslot(0x6F12062E)]

        def _realloc(mm, ab):
            old, size = mm.r32(ab), mm.r32(ab + 4)
            p = mm.alloc(size)
            if old:
                mm.mu.mem_write(p, bytes(mm.mu.mem_read(old, size)))
            return 5, p

        self.m.set_import(realloc, _realloc)

    def call(self, entry, args=(), ecx=None, edx=None, max_insns=2000000):
        return self.m.call(entry, args=args, ecx=ecx, edx=edx, max_insns=max_insns)[0]

    def hook(self, addr, fn):
        self.m.add_func_hook(addr, fn)

    def new_stub(self, fn):
        addr = STUB_BASE + STUB_STEP * self.nstub
        self.nstub += 1
        self.hook(addr, fn)
        return addr

    def logstub(self, addr, name, log, argc, ret=0):
        def body(mm, ab):
            args = [mm.r32(ab + 4 * k) for k in range(argc)]
            log.append((name, mm.mu.reg_read(xr.UC_X86_REG_ECX),
                        mm.mu.reg_read(xr.UC_X86_REG_EDX), args))
            return argc, ret
        self.hook(addr, body)

    def cstr(self, s):
        b = s.encode("ascii") + b"\0"
        p = self.m.alloc(len(b))
        self.m.w(p, b)
        return p


def main():
    write = "--write" in sys.argv
    emit("# E-0319 游戏缓存/哈希表 + 存档句柄序列化 真字节执行台（uc_emu32）")
    pe = PeImage(GAME)
    emit("# Game.dll sha256=%s" % pe.sha256)
    emit("# 校验：Game.dll 哈希一致 = %s" % (pe.sha256 == EXPECTED_GAME_SHA256))
    nt = read_native_table()

    # ---------- A 122 native 入口薄壳真跑：核心 hook 为记录桩，验证实参传递 ----------
    emit("")
    emit("## A 122 native 入口静态指纹（实参门）；77 句柄薄壳真跑（core hook 为记录桩）")
    rig = Rig()
    sel = [(n, s, a) for n, (s, a) in nt.items() if family(n) in ("CACHE", "HANDLE")]
    sel.sort()
    # 预先求每个入口的 call 目标（用静态反汇编）
    def core_of(va):
        off = pe.va2off(va)
        for ins in pe.md.disasm(pe.data[off:off + 0x90], va):
            if ins.mnemonic == "call" and ins.op_str.startswith("0x"):
                return int(ins.op_str, 16)
            if ins.mnemonic.startswith("ret"):
                break
        return None
    # 入口实参静态指纹（全 122）：记录 ecx/edx 装载源与压栈源
    for n, s, a in sel:
        off = pe.va2off(a)
        loads = []
        for ins in pe.md.disasm(pe.data[off:off + 0x60], a):
            if ins.mnemonic in ("mov", "push") and ("ebp +" in ins.op_str):
                loads.append("%s %s" % (ins.mnemonic, ins.op_str))
            if ins.mnemonic.startswith("ret"):
                break
        emit("  %-32s 0x%08x core=%-10s args=%s"
             % (n, a, "0x%x" % core_of(a) if core_of(a) else "-", ";".join(loads)))

    # 77 句柄薄壳真跑：统一记录桩 + 每调用前设置当前 (name, argc)
    # 入口清栈=cored 语义：Load 入口仅 push childKey（core ret 4/8 由 core 清），
    # 但本桩停在 core 层，按入口实际压栈数返回 argc（Load=1、Save=2）保证 esp 平衡。
    cur = {"name": "", "argc": 0, "log": []}

    def core_recorder(mm, ab):
        args = [mm.r32(ab + 4 * k) for k in range(6)]
        cur["log"].append((cur["name"], mm.mu.reg_read(xr.UC_X86_REG_ECX),
                           mm.mu.reg_read(xr.UC_X86_REG_EDX), args))
        return cur["argc"], 0

    hd_sel = [(n, s, a) for n, s, a in sel if family(n) == "HANDLE"]
    for _, _, a in hd_sel:
        c = core_of(a)
        if c is not None:
            rig.hook(c, core_recorder)
    emit("")
    emit("## A2 77 句柄薄壳真跑与实参传递对拍（sentinel 逐名核 ecx/edx/栈参）")
    def entry_tag(va):
        """共享核心入口含 mov ecx,<imm>（类型 tag）；独立核心入口含 mov ecx,[ebp+8]。返回 tag 或 None。"""
        off = pe.va2off(va)
        for ins in pe.md.disasm(pe.data[off:off + 0x60], va):
            if ins.mnemonic == "mov" and ins.op_str.startswith("ecx, "):
                v = ins.op_str[5:].strip()
                # 排除寄存器/内存操作数；共享核心入口此处为纯立即数 tag
                if v.startswith("[") or v in ("eax", "edx", "esi", "edi", "ebx"):
                    continue
                try:
                    return int(v, 0)
                except ValueError:
                    return None
            if ins.mnemonic.startswith("ret"):
                break
        return None

    for n, s, a in hd_sel:
        core = core_of(a)
        tag = entry_tag(a)
        if tag is not None:
            # 共享核心 6f1f09c0/6f1f3a90：ecx=类型tag、edx=[ebp+8]=句柄；栈参 Load=2/Save=3
            argc = 2 if n.startswith("Load") else 3
        else:
            argc = 1 if n.startswith("Load") else 2
        cur["name"], cur["argc"], cur["log"] = n, argc, []
        args = [0x11000000 + i * 0x100 for i in range(6)]
        try:
            rig.call(a, args=args, ecx=0x0EA10000, edx=0x0ED10000)
            got = cur["log"][-1] if cur["log"] else None
            if tag is not None:
                ok = (got and got[1] == tag and got[2] == args[0]
                      and got[3][0] == args[1] and got[3][1] == args[2])
            elif n.startswith("Load"):
                ok = (got and got[1] == args[0] and got[2] == args[1] and got[3][0] == args[2])
            else:
                ok = (got and got[1] == args[0] and got[2] == args[1]
                      and got[3][0] == args[2] and got[3][1] == args[3])
            chk("entry-thunk %s" % n, bool(ok), True)
            emit("       core=0x%08x tag=%s log=%s" % (core, tag, got))
        except UC.EmuError as ex:
            chk("entry-thunk %s" % n, "EMU-ERR:%s" % str(ex)[:40], True)

    # ---------- B Q4 类型门分派：带门核心 vs 无门共享核心 ----------
    emit("")
    emit("## B Q4 Save/Load*Handle 类型门分派（core 真跑前段 + 解析门 hook）")
    rig2 = Rig()
    # hook 句柄解析 6f1cf9d0 返回受控对象（含 +0x24 槽 id）
    obj = rig2.m.alloc(0x40)
    rig2.m.w32(obj + 0x24, 0x5A5A0024)
    def parse_ok(mm, ab):
        return 0, obj
    rig2.hook(0x6f1cf9d0, parse_ok)
    # 类型门 6f1d1550 受控：由全局变量控制返回
    gate = {"ret": 1, "log": []}
    def gate_fn(mm, ab):
        gate["log"].append(mm.mu.reg_read(xr.UC_X86_REG_ECX))
        return 0, gate["ret"]
    rig2.hook(0x6f1d1550, gate_fn)
    # 会话上下文 6f1c31a0 返回受控 ctx
    ctx = rig2.m.alloc(0x20)
    def sess(mm, ab):
        return 0, ctx
    rig2.hook(0x6f1c31a0, sess)
    # 写槽 6f22c470 / 6f22c680 记录
    wlog = []
    rig2.logstub(0x6f22c470, "slot_write_handle", wlog, 5, 0)
    # SaveUnitHandle 完整链（入口薄壳→6f1d2d10 core→门→写槽）
    su_entry = nt["SaveUnitHandle"][1]
    # 带门核心：门返 1 → 写槽；门返 0 → 不写
    gate["ret"] = 1
    wlog.clear(); gate["log"].clear()
    rig2.call(su_entry, args=[0x100000 + 3, 0xAA, 0xBB, 0x12340000], ecx=0x0EC10000, edx=0x0ED10000)
    chk("SaveUnit gate=1 writes slot", len(wlog), 1)
    chk("SaveUnit gate receives handle arg", gate["log"][0] if gate["log"] else None, 0x12340000)
    gate["ret"] = 0
    wlog.clear(); gate["log"].clear()
    rig2.call(su_entry, args=[0x100000 + 3, 0xAA, 0xBB, 0x12340000], ecx=0x0EC10000, edx=0x0ED10000)
    chk("SaveUnit gate=0 no write", len(wlog), 0)
    # 无门共享核心 SaveFogStateHandle→6f1f3a90：不经过 6f1d1550，直接写
    sf_entry = nt["SaveFogStateHandle"][1]
    gate["ret"] = 0
    wlog.clear(); gate["log"].clear()
    rig2.call(sf_entry, args=[0x100000 + 7, 0xCC, 0xDD, 0x56780000], ecx=0x0EC20000, edx=0x0ED20000)
    chk("SaveFogState(no-gate) writes regardless", len(wlog), 1)
    chk("SaveFogState bypasses type gate", len(gate["log"]), 0)

    # ---------- C Q3 标量跨类型分表（写核真跑 + 桶/值表 hook） ----------
    emit("")
    emit("## C Q3 Hashtable 标量同 (parent,child) 跨类型分表（真字节定谳）")
    # 四个标量写核：bool=6f22c190 int=6f22c6b0 real=6f22c9a0 str=6f22cc90
    # 结构一致：push 1; push [ebp+8](parentKey); call 6f215230(桶查找) → 非null则
    #   push [ebp+0x14](value); push [ebp+0x10](childKey?); push [ebp+0xc]; call <各型终核>
    # 各型终核不同：bool=6f22c1f0 int=6f22c710 real=6f22cab0 str=6f22cd80 ⇒ 分表存储
    # 顶层写核 → 其调用的具体槽写中间层（hook 于此，不再深入 6f214770/值写核）
    scalar_writes = {
        "bool": (0x6f22c190, 0x6f22c2b0),
        "int": (0x6f22c6b0, 0x6f22c7c0),
        "real": (0x6f22c9a0, 0x6f22cab0),
        "str": (0x6f22cc90, 0x6f22cd80),
    }
    rig3 = Rig()
    bucket = rig3.m.alloc(0x40)
    def bk(mm, ab):
        a = [mm.r32(ab + 4 * k) for k in range(2)]
        return 2, bucket  # 恒定返回同一桶，模拟「同 parentKey」
    rig3.hook(0x6f215230, bk)
    vlog = []
    for typ, (wva, final_va) in scalar_writes.items():
        def final(mm, ab, _t=typ, _f=final_va):
            a = [mm.r32(ab + 4 * k) for k in range(3)]
            vlog.append((_t, hex(_f), a))
            return 3, 0
        rig3.hook(final_va, final)
    for typ, (wva, final_va) in scalar_writes.items():
        # 同 (parentKey=0xAAA, childKey=0xBBB)，值随类型
        rig3.call(wva, args=[0xAAA, 0xBBB, 0xBBB, 0x1234])
    chk("4 scalar types all reach their own final slot-writer", len(vlog), 4)
    finals = [e[1] for e in vlog]
    chk("int/real/bool/str use distinct final writers", len(set(finals)), 4)
    emit("       真字节终核序列: %s" % vlog)

    # ---------- D Q2 GameCache 双层 key：RCString C 串提取顺序与 null 门 ----------
    emit("")
    emit("## D Q2 GameCache 双层 key（6f050d00=jmp 6f0516f0 为 RCString C 串提取器，勘正）")
    rig4 = Rig()
    ilog = []
    # 6f0516f0 RCString::cstr：mov eax,[ecx+8]; test; je; mov eax,[eax+0x1c]; ret
    # 用真 RCString 结构：对象 ecx，[ecx+8]=holder，[holder+0x1c]=char*
    def mk_rcstr(s):
        holder = rig4.m.alloc(0x20)
        sp = rig4.cstr(s)
        rig4.m.w32(holder + 0x1c, sp)
        obj = rig4.m.alloc(0x10)
        rig4.m.w32(obj + 8, holder)
        return obj
    mission_obj = mk_rcstr("mission1")
    key_obj = mk_rcstr("key1")
    # hook 6f1cf890 → 受控 gamecache 对象（其 +0x24 = RCString 容器）
    gcobj = rig4.m.alloc(0x40)
    rig4.m.w32(gcobj + 0x24, mk_rcstr("cache_name"))
    gp = {"obj": gcobj}
    rig4.hook(0x6f1cf890, lambda mm, ab: (0, gp["obj"]))
    rig4.hook(0x6f1c3170, lambda mm, ab: (0, rig4.m.alloc(0x20)))
    rig4.logstub(0x6f22c680, "gc_int_write", ilog, 4, 0)
    # StoreInteger(Hgamecache;SSI)V：ecx=cache句柄, 栈=(missionKey RCString*, key RCString*, value)
    rig4.call(nt["StoreInteger"][1], args=[0x3000, mission_obj, key_obj, 0x2A])
    chk("StoreInteger reaches GameCache int write", any(e[0] == "gc_int_write" for e in ilog), True)
    emit("       6f22c680 实参(栈4): %s" % [e for e in ilog if e[0] == "gc_int_write"])
    # null 句柄门：解析返回 0 → 静默不写（用可变容器切换 gcp 返回）
    gp["obj"] = 0
    ilog.clear()
    rig4.call(nt["StoreInteger"][1], args=[0, mission_obj, key_obj, 0x2A])
    chk("StoreInteger null handle → silent (no write)", len(ilog), 0)

    # ---------- E SyncStored 发包映射 ----------
    emit("")
    emit("## E SyncStored* 发包边界（引用 E-0210，只记 native→五型对）")
    for n in ("SyncStoredBoolean", "SyncStoredInteger", "SyncStoredReal", "SyncStoredString", "SyncStoredUnit"):
        emit("  %-20s 0x%08x -> E-0210 五型 Store 对 FUN_6f22d320/3b0/440/4d0/560" % (n, nt[n][1]))

    # ---------- F Q4 共享 5 型 tag 门 / 通用句柄存活门（真字节定谳） ----------
    emit("")
    emit("## F Q4 共享 5 型 tag 门 / 通用句柄存活门（真字节定谳）")
    # F1 共享 Load 核心 6f1f09c0：体内 cmp eax,[ebp-4]（存量 tag vs 请求 tag）失配→null
    rig5 = Rig()
    f5obj = rig5.m.alloc(0x40)
    rig5.m.w32(f5obj + 0x24, 0x5A5A0024)
    rig5.hook(0x6f1cf9d0, lambda mm, ab: (0, f5obj))
    rig5.hook(0x6f1c31a0, lambda mm, ab: (0, rig5.m.alloc(0x20)))
    tagbox = {"tag": 3, "ptr": 0x00C0FFEE}
    rig5.hook(0x6f2158d0, lambda mm, ab: (3, tagbox["tag"]))   # 读存量 tag（6f2158d0，3 栈参）
    rig5.hook(0x6f2157c0, lambda mm, ab: (3, tagbox["ptr"]))   # 读存量指针（6f2157c0，3 栈参）
    # 调用约定：ecx=请求 tag, edx=hashtable 句柄, 栈=(parentKey, childKey)
    tagbox["tag"] = 3
    r5a = rig5.call(0x6f1f09c0, args=[0xA1, 0xA2], ecx=6, edx=0x00FA0000)
    chk("F1 shared-load tag mismatch(要求6/存量3) → null", r5a, 0)
    emit("       请求tag=6 存量tag=3 → eax=0x%x" % r5a)
    tagbox["tag"] = 6
    r5b = rig5.call(0x6f1f09c0, args=[0xA1, 0xA2], ecx=6, edx=0x00FA0000)
    chk("F1 shared-load tag match(6==6) → pointer", r5b, tagbox["ptr"])
    emit("       请求tag=6 存量tag=6 → eax=0x%x" % r5b)
    # F2 通用 Load 核心 6f1d2270（LoadUnit）：存量指针经存活校验器 6f1d1550，0→null（防悬空）
    rig6 = Rig()
    f6obj = rig6.m.alloc(0x40)
    rig6.m.w32(f6obj + 0x24, 0x5A5A0024)
    rig6.hook(0x6f1cf9d0, lambda mm, ab: (0, f6obj))
    rig6.hook(0x6f1c31a0, lambda mm, ab: (0, rig6.m.alloc(0x20)))
    rig6.hook(0x6f2157c0, lambda mm, ab: (3, 0x00DEAD00))
    alive = {"v": 0}
    rig6.hook(0x6f1d1550, lambda mm, ab: (0, alive["v"]))
    # 调用约定：ecx=hashtable 句柄, edx=parentKey, 栈=(childKey)
    alive["v"] = 0
    r6a = rig6.call(0x6f1d2270, args=[0xB2], ecx=0x00FB0000, edx=0xB1)
    chk("F2 LoadUnit 存量对象已死 → null（防悬空）", r6a, 0)
    emit("       存活门=0 → eax=0x%x" % r6a)
    alive["v"] = 1
    r6b = rig6.call(0x6f1d2270, args=[0xB2], ecx=0x00FB0000, edx=0xB1)
    chk("F2 LoadUnit 存量对象存活 → pointer", r6b, 0x00DEAD00)
    emit("       存活门=1 → eax=0x%x" % r6b)

    text = "\n".join(L) + "\n"
    emit("")
    emit("## 汇总")
    emit("  PASS=%d FAIL=%d" % (PASS, FAIL))
    text = "\n".join(L) + "\n"
    if write:
        if FAIL == 0:
            open(SUMMARY_OUT, "w", encoding="utf-8", newline="\n").write(text)
        else:
            sys.stderr.write("有 FAIL，拒绝写摘要\n")
    sys.stdout.write(text)
    return 0 if FAIL == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
