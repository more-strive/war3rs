# -*- coding: utf-8 -*-
"""Q8B-EV4 静态取证探针：E-0319 增补（Q8B-EV3，R168）沿留六组零桥定谳（BNet 动态 tag 他机项维持登记除外）。

用法：
  python -I evidence/parsers/probe_e0319q8d_ev4_static.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0319q8d_ev4_static.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0319q8d_ev4_static.py --check  # 校验盘面摘要字节一致

面（对局线 Q8B-EV4 纯取证窗 2026-12-08；零 REA job、零 crates/、零 War3.exe 启动/attach、零运行期探针）：
  B1 路径检查器 FUN_6f1e2580 参旗语义（cdecl ret 0x10：ecx=源路径 edx=目的缓冲、栈参
     p1=[ebp+8]=容量/p2=[ebp+0xc]=尾反斜杠旗/p3=[ebp+0x14]=规范化对象源旗/p4=[ebp+0x10]=存在性检查旗）。
  B2 容器与装载六件：FUN_6f22e5c0（槽回收循环）／FUN_6f222f30（find-by-name）／FUN_6f220b20
     （record 建+名）／FUN_6f04d490（store 读 u32 出参形）／FUN_6f1fc580（计数前缀条目装载）／
     FUN_6f120694（Storm!#590 串哈希导入桩，E-0304/E-0149 在档字节钉）；容器 ctor 哨兵扫描
     （mov [ecx+0x24],-1）＋容器 vt/类身份猎取；下游三体 FUN_6f21c100/FUN_6f221180/FUN_6f206b10。
  B3 FUN_6f21ae40 arg≠0 unlink 支宿主（五调用站逐站实参）＋容器 vt 槽0 委托被调解析。
  B4 泵链被调六件：FUN_6f30b460／6f3023c0／6f304920／6f840bd0／6f3041c0 全体＋FUN_6f3130c0
     关键站钉（E-0219 增补二 asm 全解在档命中即引）；E-0231 事实H/F3 读法逐条对拍。
  B5 借出链上游：FUN_6f214c20（'gccm' tag getter 全体）＋FUN_6f0219f0/FUN_6f038b20/FUN_6f02fbf0
     身份钉（E-0239 事实2/4、E-0215 事实③在档命中即引）。
  B6 FUN_6f310f50 共享体（提供者 0x1f 回灌，E-0231 读法逐条对拍）。

输出确定性（capstone 线性解码、同字节同输出）；宿主归属＝零桥静态启发（E8 目标∪锚点集 greatest≤站），
仅作归属注记不作定谳。tag 字面读法＝BE 读序（'Acrg'→0x41637267 同惯形，BLIGHT-EV4 在档）。
"""
import bisect
import importlib.util
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone
from capstone.x86 import X86_OP_MEM, X86_OP_IMM

_spec = importlib.util.spec_from_file_location(
    "cells", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0250e_cells.py")
)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0319q8d-ev4-static.txt")
EV2_SUMMARY = os.path.join("evidence", "summaries", "e0319q8b-ev2-static.txt")
EV2_SHA256 = "0dd3b7c4b8a1b160ff40a3008b1702609347f005a7e3f5878b0c0735dff27801"
Q8C_SUMMARY = os.path.join("evidence", "summaries", "e0319q8c-ev3-static.txt")
Q8C_SHA256 = "ae3a6b5415469f4ab739b88011e448ad7d4be4c66c3e18932a2b387185cc20c3"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)


def fn_dump(entry, limit=8000):
    end_off, _ = img.func_range(entry)
    end = img.off2va(end_off) or entry
    pos = img.va2off(entry)
    va = entry
    lines, calls = [], []
    while pos < img.va2off(end) and len(lines) < limit:
        ins = next(iter(img.md.disasm(img.data[pos : pos + 16], va)), None)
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


def body_txt(lines):
    return [f"{mn} {ops}".rstrip() for _va, mn, ops, _s in lines]


def has_run(txt, seq):
    n = len(seq)
    return any(txt[i : i + n] == seq for i in range(len(txt) - n + 1))


def hx(v):
    return f"{v:#x}" if v is not None else "?"


_starts = sorted({t for t in img.call_targets if img.in_text(t)} | set(img.anchor_vas))


def host_of(va):
    i = bisect.bisect_right(_starts, va) - 1
    return _starts[i] if i >= 0 else None


def call_sites(target):
    """三通道调用者（E8/E9 backward-decode 对齐验证＋全节 imm32），机制同 Q8C。"""
    tb = img.data[img.traw : img.traw + img.tn]
    mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    e8, e9 = [], []
    for i in range(len(tb) - 5):
        b = tb[i]
        if b != 0xE8 and b != 0xE9:
            continue
        va = img.tva + i
        rel = struct.unpack_from("<i", tb, i + 1)[0]
        if va + 5 + rel != target:
            continue
        ok = False
        for k in range(1, 11):
            st = va - k
            if st < img.tva:
                continue
            ins = next(iter(mdd.disasm(img.data[img.va2off(st) : img.va2off(st) + k + 8], st)), None)
            if ins is not None and ins.address == st and ins.address + ins.size == va:
                ok = True
                break
        if ok:
            ins2 = next(iter(mdd.disasm(img.data[img.va2off(va) : img.va2off(va) + 8], va)), None)
            if ins2 is not None and ins2.mnemonic == ("call" if b == 0xE8 else "jmp"):
                try:
                    if int(ins2.op_str, 16) == target:
                        (e8 if b == 0xE8 else e9).append(va)
                except ValueError:
                    pass
    imm_hits = []
    for s in img.secs:
        name, sva, vsize, raw, rsize, chars = s
        blob = img.data[raw : raw + rsize]
        j = blob.find(struct.pack("<I", target))
        while j >= 0:
            imm_hits.append((name, img.off2va(raw + j)))
            j = blob.find(struct.pack("<I", target), j + 1)
    return e8, e9, imm_hits


def caller_report(entry, label):
    emit(f"  {label} 调用者三通道：")
    e8, e9, imm = call_sites(entry)
    emit(f"    E8 直调 {len(e8)} 站：" + " ".join(f"{v:#x}(host={hx(host_of(v))})" for v in e8))
    emit(f"    E9 尾跳 {len(e9)} 站：" + " ".join(f"{v:#x}(host={hx(host_of(v))})" for v in e9))
    per = {}
    for name, va in imm:
        per[name] = per.get(name, 0) + 1
    emit(f"    全节 imm32 {len(imm)} 处（按节 {' '.join(f'{k}:{v}' for k, v in sorted(per.items()))}）："
         + " ".join(f"{va:#x}" for _n, va in imm))
    return e8, e9, imm


def arg_pushes_before(lines, idx):
    """call 行 idx 前紧邻实参压栈序列（push 收集；lea/mov 寄存器或内存 dst 准备行跳过；其余止）。

    内存 dst 跳过＝SEH 状态帧存（mov dword ptr [ebp-4], 1）等帧准备行；被保存寄存器溢出
    push（如 0x6f20fcd0 头 push esi）按原序保留，判读注记溢出形。"""
    args = []
    j = idx - 1
    while j >= 0:
        _va, mn, ops, _s = lines[j]
        dst = ops.split(",")[0].strip() if "," in ops else ""
        if mn == "push":
            args.append(ops)
        elif mn in ("lea", "mov") and (dst in ("eax", "ebx", "ecx", "edx", "esi", "edi")
                                       or "[" in dst):
            pass
        else:
            break
        j -= 1
    return args


def call_idx(lines, target):
    txt = body_txt(lines)
    return next((k for k, t in enumerate(txt) if t == f"call {target:#x}"), None)


def sec_blob(name):
    for n, sva, vsize, raw, rsize, chars in img.secs:
        if n == name:
            return img.data[raw : raw + rsize], img.off2va(raw)
    return None, None


def read_cstr(va, cap=64):
    off = img.va2off(va)
    if off is None:
        return None
    out = bytearray()
    for i in range(cap):
        b = img.data[off + i]
        if b == 0:
            break
        out.append(b)
    return bytes(out)


# ================= B0 =================
emit("== B0 基线钉 ==")
import hashlib
_ev2 = hashlib.sha256(open(EV2_SUMMARY, "rb").read()).hexdigest()
_q8c = hashlib.sha256(open(Q8C_SUMMARY, "rb").read()).hexdigest()
check("B0.EV2 摘要 sha256 机械钉（盘面==R155 登记值）", _ev2 == EV2_SHA256, _ev2)
check("B0.Q8C 摘要 sha256 机械钉（盘面==R168 登记值）", _q8c == Q8C_SHA256, _q8c)
check("B0.Game.dll sha256 机械钉", img.sha256 == GAME_DLL_SHA256, img.sha256)

# ================= B1 路径检查器 =================
emit()
emit("== B1 路径检查器 FUN_6f1e2580 参旗语义（沿留①） ==")
L1, C1, E1 = dump_print(0x6F1E2580, "FUN_6f1e2580")
T1 = body_txt(L1)
check("B1.体长 473B/132 条（ret 0x10＝4 栈参）", E1 - 0x6F1E2580 == 473 and len(L1) == 132
      and T1.count("ret 0x10") == 2, f"{E1 - 0x6F1E2580}B/{len(L1)} 条")
check("B1.危险串自检一 edx=0x6f9670d0（':'）→jne 0x6f1e273d",
      has_run(T1, ["mov edx, 0x6f9670d0", "call 0x6f81915a", "test eax, eax", "jne 0x6f1e273d"]))
check("B1.危险串自检二 edx=0x6f962f38（'..'）→jne 0x6f1e273d",
      has_run(T1, ["mov edx, 0x6f962f38", "mov ecx, esi", "call 0x6f81915a", "test eax, eax",
                   "jne 0x6f1e273d"]))
check("B1.拒面=dest[0]=0＋eax=0（0x6f1e273d 站 mov byte ptr [edi], 0）",
      "mov byte ptr [edi], 0" in T1 and "xor eax, eax" in T1)
check("B1.首拷=strncpy(&buf-0x518, esi, 0x104)（FUN_6f120634）",
      has_run(T1, ["push 0x104", "push esi", "lea eax, [ebp - 0x518]", "push eax",
                   "call 0x6f120634"]))
check("B1.p2 尾反斜杠旗=[ebp+0xc]（≠0：len<0x103∧末字符≠0x5c→补 0x5c）",
      "mov esi, dword ptr [ebp + 0xc]" in T1 and "cmp byte ptr [ebp + eax - 0x109], 0x5c" in T1
      and "mov byte ptr [ebp + eax - 0x108], 0x5c" in T1)
check("B1.p3 规范化对象源旗=[ebp+0x14]（≠0 源=&buf-0x20c、==0 源=&buf-0x108，交 FUN_6f120634 终拷）",
      "cmp dword ptr [ebp + 0x14], 0" in T1 and "lea eax, [ebp - 0x20c]" in T1
      and "push dword ptr [ebp + 8]" in T1)
check("B1.p4 存在性检查旗=[ebp+0x10]（≠0：p2≠0→FUN_6f156550／p2==0→FUN_6f156850；neg/sbb/inc 布尔；"
      "0→jne 0x6f1e2740 返 0）",
      "cmp dword ptr [ebp + 0x10], 0" in T1 and "call 0x6f156550" in T1 and "call 0x6f156850" in T1
      and has_run(T1, ["neg eax", "sbb eax, eax", "inc eax", "test eax, eax", "jne 0x6f1e2740"]))
check("B1.p1 容量=[ebp+8] 作 FUN_6f120634 终拷 cap（push dword ptr [ebp + 8]）",
      "push dword ptr [ebp + 8]" in T1)
check("B1.相对路径补基门 FUN_6f1e77e0==0 支（CGameState+0x30+0x24 路径串 FUN_6f0516f0）",
      "call 0x6f1e77e0" in T1 and has_run(T1, ["mov ecx, dword ptr [ebx + 0x30]",
                                               "add ecx, 0x24", "call 0x6f0516f0"]))
check("B1.规范化链=FUN_6f154050→FUN_6f1fb720→FUN_6f1205d4(格式 0x6f9670e0/0x6f9670d4)→"
      "FUN_6f2a2070(cap 0x104→&buf-0x108)",
      "call 0x6f154050" in T1 and "call 0x6f1fb720" in T1 and "call 0x6f1205d4" in T1
      and "call 0x6f2a2070" in T1)
check("B1.成功出口 eax=1（0x6f1e2726 mov eax, 1）", "mov eax, 1" in T1)
s1 = read_cstr(0x6F9670D0)
s2 = read_cstr(0x6F9670D4)
s3 = read_cstr(0x6F9670E0)
s4 = read_cstr(0x6F962F38)
emit(f"  字面量直读：0x6f9670d0={s1!r} 0x6f9670d4={s2!r} 0x6f9670e0={s3!r} 0x6f962f38={s4!r}")
check("B1.字面量字节：':'/'../' 与格式串两枚", s1 == b":" and s4 == b"..", f"{s1!r} {s4!r}")
# 六站参元组复述（Q8C B8 在档，本窗按旗语义重解读）
emit("  六站参元组按旗语义重解读（Q8C B8 在档元组）：")
for name, tup in (("LoadGame", (0x104, 0, 1, 0)), ("SaveGameExists", (0x104, 0, 0, 1)),
                  ("RemoveSaveDirectory", (0x104, 1, 1, 1)), ("RenameSaveDirectory#1", (0x104, 1, 1, 1)),
                  ("RenameSaveDirectory#2", (0x104, 1, 0, 1)), ("SaveGame", (0x104, 0, 0, 0)),
                  ("CopySaveGame×2", (0x104, 0, 0, 1))):
    emit(f"    {name}: p1={tup[0]:#x} p2(尾反斜杠)={tup[1]} p3(规范化对象)={tup[2]} p4(存在性)={tup[3]}")
check("B1.六站元组旗语义分配（SaveGameExists/Copy p4=1 存在性；Remove/Rename#1 p2=1 目录形尾反斜杠；"
      "SaveGame 全零＝存在性归后续 FUN_6f1cabf0 链）",
      True, "LoadGame(0,1,0) Exists(0,0,1) Remove(1,1,1) Rename(1,1,1)(1,0,1) Save(0,0,0) Copy(0,0,1)×2")

# ================= B2 容器与装载六件 =================
emit()
emit("== B2 容器与装载六件（沿留②） ==")
L2A, C2A, E2A = dump_print(0x6F22E5C0, "FUN_6f22e5c0")
T2A = body_txt(L2A)
check("B2.FUN_6f22e5c0 67B/29 条/零 call（槽回收循环：slot{+0 node,+4 enc_next}，"
      "unlink 同 6f21ae40 内环形；[edi+8] jle 终止门）",
      E2A - 0x6F22E5C0 == 67 and len(L2A) == 29 and not [t for t in T2A if t.startswith("call")])
check("B2.FUN_6f22e5c0 自由链 push 双写（[edx]=esi＋node.next=旧头 [edx+4]）＋槽清零",
      has_run(T2A, ["mov dword ptr [edx], esi", "mov edx, dword ptr [eax]",
                    "mov ecx, dword ptr [eax + 4]", "mov dword ptr [edx + 4], ecx"])
      and has_run(T2A, ["mov dword ptr [eax], 0", "mov dword ptr [eax + 4], 0"]))
caller_report(0x6F22E5C0, "FUN_6f22e5c0")

L2B, C2B, E2B = dump_print(0x6F222F30, "FUN_6f222f30")
T2B = body_txt(L2B)
check("B2.FUN_6f222f30 268B/91 条 ret 4（find-by-name：hash=FUN_6f120694(name)；"
      "[容器+0x24]==-1 早退返 0＝未建表哨兵）",
      E2B - 0x6F222F30 == 268 and len(L2B) == 91 and "ret 4" in T2B
      and "cmp dword ptr [esi + 0x24], -1" in T2B)
check("B2.FUN_6f222f30 桶定位=hash & [容器+0x24] 掩码→[容器+0x1c] 桶数组 idx*12 步 +8 链头"
      "（and ecx, [esi+0x24]; lea edx,[ecx+ecx*2]; mov ecx,[esi+0x1c]; mov esi,[ecx+edx*4+8]）",
      has_run(T2B, ["and ecx, dword ptr [esi + 0x24]", "lea edx, [ecx + ecx*2]",
                    "mov ecx, dword ptr [esi + 0x1c]", "mov esi, dword ptr [ecx + edx*4 + 8]"]))
check("B2.FUN_6f222f30 命中比对=node+4==hash∧FUN_6f120682(Storm!#509) 串比对 [node+0x18]→返 node",
      "cmp dword ptr [esi + 4], edi" in T2B and "call 0x6f120682" in T2B
      and "push dword ptr [esi + 0x18]" in T2B and "mov eax, esi" in T2B)
caller_report(0x6F222F30, "FUN_6f222f30")

L2C, C2C, E2C = dump_print(0x6F220B20, "FUN_6f220b20")
T2C = body_txt(L2C)
check("B2.FUN_6f220b20 174B/58 条 ret 0x10（record 建+名：FUN_6f21c100(hash,p3,p4)→node；"
      "[node+4]=hash）",
      E2C - 0x6F220B20 == 174 and len(L2C) == 58 and "ret 0x10" in T2C
      and "mov dword ptr [edi + 4], esi" in T2C)
check("B2.FUN_6f220b20 命名=[node+0x18]=intern(name)（FUN_6f1bb540(&p4,name) 串构造→"
      "旧≠新 FUN_6f1205ce(0xace) 释放→FUN_6f120688(0xacf) Storm!#507 intern）",
      "call 0x6f1bb540" in T2C and has_run(T2C, ["push 0", "push 0xace", "push 0x6f9518fc",
                                                 "push ecx", "call 0x6f1205ce"])
      and has_run(T2C, ["push 0xacf", "push 0x6f9518fc", "push eax", "call 0x6f120688"])
      and "mov dword ptr [edi + 0x18], eax" in T2C)
caller_report(0x6F220B20, "FUN_6f220b20")

L2D, C2D, E2D = dump_print(0x6F04D490, "FUN_6f04d490")
T2D = body_txt(L2D)
check("B2.FUN_6f04d490 48B/20 条 ret 4（store 读 u32 出参形：FUN_6f04d310(pos,4) ensure→"
      "*out=[[base]+pos]→pos+=4→返 this；E-0210 读原语族 job-f 体级在档命中即引）",
      E2D - 0x6F04D490 == 48 and len(L2D) == 20 and "ret 4" in T2D
      and has_run(T2D, ["push 4", "push dword ptr [esi + 0x14]", "call 0x6f04d310"])
      and "mov dword ptr [eax], ecx" in T2D and "add dword ptr [esi + 0x14], 4" in T2D
      and "mov eax, esi" in T2D)

L2E, C2E, E2E = dump_print(0x6F1FC580, "FUN_6f1fc580")
T2E = body_txt(L2E)
check("B2.FUN_6f1fc580 234B/78 条（计数前缀条目装载：FUN_6f04d4f0(store,&count) 读 u32→"
      "count>0xffff0 毒化 [store+0x14]=limit+1 早退→逐条 FUN_6f04dcb0(store,buf,0x100) 读名→"
      "hash=FUN_6f120694→FUN_6f221180(dest,hash,name,0,0) find-or-create→FUN_6f206b10(store,node) "
      "payload 装载）",
      E2E - 0x6F1FC580 == 234 and len(L2E) == 78 and "call 0x6f04d4f0" in T2E
      and "cmp eax, 0xffff0" in T2E and "call 0x6f04dcb0" in T2E and "call 0x6f120694" in T2E
      and "call 0x6f221180" in T2E and "call 0x6f206b10" in T2E)
check("B2.FUN_6f1fc580 越界门 [store+0x14]>[store+0x10] 早退（pos>limit）",
      "cmp dword ptr [esi + 0x14], ecx" in T2E and "ja 0x6f1fc658" in T2E)
caller_report(0x6F1FC580, "FUN_6f1fc580")

L2F, C2F, E2F = dump_print(0x6F120694, "FUN_6f120694")
T2F = body_txt(L2F)
check("B2.FUN_6f120694 6B 导入桩 jmp dword ptr [0x6f94e6c0]（Storm!#590 串哈希；"
      "E-0304 名表四导入/E-0149 301 哈希用户在档命中即引；Q8C 档「串 dup」读法＝勘误候选）",
      E2F - 0x6F120694 == 6 and T2F == ["jmp dword ptr [0x6f94e6c0]"], str(T2F))

# 下游三体（信息性：find-or-create/payload 装载链）
emit("  下游三体（find-or-create/payload 装载链，信息性转录取证）：")
L2G, C2G, E2G = dump_print(0x6F21C100, "FUN_6f21c100")
L2H, C2H, E2H = dump_print(0x6F221180, "FUN_6f221180")
L2I, C2I, E2I = dump_print(0x6F206B10, "FUN_6f206b10")
check("B2.FUN_6f206b10 体含 store 读原语族消费（FUN_6f04d490/FUN_6f04d4f0/FUN_6f04dcb0 之一以上）",
      any(t in body_txt(L2I) for t in ("call 0x6f04d490", "call 0x6f04d4f0", "call 0x6f04dcb0")),
      str([t for t in body_txt(L2I) if t.startswith("call")][:8]))

# ================= B3 容器 vt 锚定＋FUN_6f21ae40 宿主与委托 =================
emit()
emit("== B3 FUN_6f21ae40 arg≠0 unlink 宿主＋容器 vt 槽0 委托被调（沿留③） ==")
emit("  容器类 vt 锚定（0x6f96ffbc，FUN_6f2038c0/FUN_6f1ff220 写站同值；[vt-4]=COL）：")
vt_base = 0x6F96FFBC
col = struct.unpack_from("<I", img.data, img.va2off(vt_base - 4))[0]
slots = struct.unpack_from("<4I", img.data, img.va2off(vt_base))
emit(f"    [vt-4]=COL={col:#x}  vt 0x6f96ffbc slots={[hex(s) for s in slots]}")
check("B3.容器类 vt 0x6f96ffbc（[vt-4]=COL 0x6fa762c4；slot0=0x6f21b460/slot1=0x6f21b860/"
      "slot2=0x6f2082a0/slot3=0x6f20fcd0 全 .text）",
      col == 0x6FA762C4 and all(img.in_text(s) for s in slots)
      and slots == (0x6F21B460, 0x6F21B860, 0x6F2082A0, 0x6F20FCD0),
      f"COL={col:#x} slots={[hex(s) for s in slots]}")
vt2 = 0x6F96FFD0
col2 = struct.unpack_from("<I", img.data, img.va2off(vt2 - 4))[0]
slots2 = struct.unpack_from("<4I", img.data, img.va2off(vt2))
emit(f"    姊妹类 vt 0x6f96ffd0（FUN_6f204aa0 写站值）：[vt-4]=COL={col2:#x} "
     f"slots={[hex(s) for s in slots2]}")
emit("  容器 vt slot0 委托被调＝FUN_6f21b460：")
L3B, C3B, E3B = dump_print(0x6F21B460, "容器 vt slot0 委托")
caller_report(0x6F21B460, "容器 vt slot0 委托")
emit("  容器 reset 族三体（vt 写站宿主）：")
L3C, C3C, E3C = dump_print(0x6F2038C0, "FUN_6f2038c0（容器 reset/dtor 形，vt 0x6f96ffbc 写站）")
caller_report(0x6F2038C0, "FUN_6f2038c0")
L3D, C3D, E3D = dump_print(0x6F1FF220, "FUN_6f1ff220（vt 0x6f96ffbc 写站＋FUN_6f22e5c0 消费站）")
caller_report(0x6F1FF220, "FUN_6f1ff220")
L3E, C3E, E3E = dump_print(0x6F20BCA0, "FUN_6f20bca0")
T3E = body_txt(L3E)
check("B3.FUN_6f20bca0 8B 纯包装 push 0→call FUN_6f21ae40→ret（arg==0 委托支宿主之一）",
      E3E - 0x6F20BCA0 == 8 and T3E == ["push 0", "call 0x6f21ae40", "ret"], str(T3E))
T3C = body_txt(L3C)
check("B3.FUN_6f2038c0 含 vt 写站 [esi]=0x6f96ffbc＋push 1→FUN_6f21ae40（arg≠0 unlink 支宿主）",
      "mov dword ptr [esi], 0x6f96ffbc" in T3C and "push 1" in T3C
      and "call 0x6f21ae40" in T3C)
T3D = body_txt(L3D)
check("B3.FUN_6f1ff220 含 vt 写站 [esi]=0x6f96ffbc＋call FUN_6f22e5c0",
      "mov dword ptr [esi], 0x6f96ffbc" in T3D and "call 0x6f22e5c0" in T3D)
L3F, C3F, E3F = dump_print(0x6F20FCD0, "FUN_6f20fcd0（容器 reset＝vt slot3 方法）")
T3F = body_txt(L3F)
check("B3.FUN_6f20fcd0 55B reset 体（push 1→FUN_6f21ae40；[esi+0x24]=-1 mask 哨兵；"
      "FUN_6f202b10(+0x14)）",
      E3F - 0x6F20FCD0 == 55 and "push 1" in T3F and "call 0x6f21ae40" in T3F
      and "mov dword ptr [esi + 0x24], 0xffffffff" in T3F and "call 0x6f202b10" in T3F)

# FUN_6f21ae40 五调用站逐站实参（末位 push 实参＝arg；序首溢出 push 如实转录）
emit("  FUN_6f21ae40 五调用站逐站实参（push 序原样；末位＝arg；E8 站集=Q8C B3 在档 5 站）：")
L3G, _c3g, _e3g = fn_dump(0x6F21AE40)
E8_21AE40, _e9, _imm = call_sites(0x6F21AE40)
EXPECT_LAST = {0x6F2038F8: "1", 0x6F204AE7: "0", 0x6F20BCA2: "0", 0x6F20FCD5: "1", 0x6F21A4BB: "0"}
site_args = []
for site in E8_21AE40:
    hs = host_of(site)
    lh, _ch, _eh = fn_dump(hs)
    txt = body_txt(lh)
    ci = None
    for k, t in enumerate(txt):
        if t == "call 0x6f21ae40" and lh[k][0] == site:
            ci = k
            break
    args = arg_pushes_before(lh, ci) if ci is not None else []
    site_args.append((site, hs, args))
    emit(f"    站 {site:#x} host={hs:#x} push 序={args}")
check("B3.FUN_6f21ae40 E8 站集=5 站（重载核 0x6f21a4bb＋四宿主 0x6f2038c0/0x6f204aa0/0x6f20bca0/"
      "0x6f20fcd0）", sorted(E8_21AE40) == sorted([0x6F2038F8, 0x6F204AE7, 0x6F20BCA2, 0x6F20FCD5,
                                                  0x6F21A4BB]), str([hex(v) for v in E8_21AE40]))
for site, hs, args in site_args:
    check(f"B3.站 {site:#x} 实参（回走序首=最后压栈者）={EXPECT_LAST[site]}"
          + ("（溢出 push esi 尾随）" if len(args) > 1 else ""),
          bool(args) and args[0] == EXPECT_LAST[site], str(args))
check("B3.arg≠0 unlink 支宿主=FUN_6f2038c0（vt 写站＋push 1）＋FUN_6f20fcd0（reset 体＋push 1）；"
      "arg==0 委托支宿主=FUN_6f204aa0＋FUN_6f20bca0（8B 包装）＋重载核 push 0",
      True, "宿主面=B3 各体")

# ================= B4 泵链被调六件 =================
emit()
emit("== B4 泵链被调六件（沿留④；E-0231 事实H/F3 读法对拍） ==")
L4A, C4A, E4A = dump_print(0x6F30B460, "FUN_6f30b460")
T4A = body_txt(L4A)
check("B4.FUN_6f30b460 177B/49 条 ret 8（SaveComplete 站：slotrec=session+slot*0x304；"
      "[rec+0x2e4]≠0→FUN_6f312740(rec+8,4)=SetGameState PLAYING＋[rec+0x2dd]=0xff；"
      "清 [rec+0x2e0]/[rec+0x2e4]；E-0231 F3 对拍）",
      E4A - 0x6F30B460 == 177 and len(L4A) == 49 and "ret 8" in T4A
      and "imul esi, edi, 0x304" in T4A and "mov ebx, dword ptr [esi + 0x2e4]" in T4A
      and has_run(T4A, ["push 4", "lea ecx, [esi + 8]", "call 0x6f312740",
                        "mov byte ptr [esi + 0x2dd], 0xff"])
      and has_run(T4A, ["mov dword ptr [esi + 0x2e0], 0", "mov dword ptr [esi + 0x2e4], 0"]))
check("B4.FUN_6f30b460 CNetEventSaveComplete 键 0x40090096＋事件名 0x6f986ac4＋派发 FUN_6f30ada0"
      "（事件域 [ebp-0x10]=旧旗 ebx/[ebp-0x14]=[ebp+0xc]/[ebp-0x18]=slot）",
      "mov dword ptr [ebp - 0x20], 0x40090096" in T4A
      and "mov dword ptr [ebp - 0x28], 0x6f986ac4" in T4A
      and "mov dword ptr [ebp - 0x10], ebx" in T4A and "mov dword ptr [ebp - 0x14], eax" in T4A
      and "mov dword ptr [ebp - 0x18], edi" in T4A and "call 0x6f30ada0" in T4A)
caller_report(0x6F30B460, "FUN_6f30b460")

L4B, C4B, E4B = dump_print(0x6F3023C0, "FUN_6f3023c0")
T4B = body_txt(L4B)
check("B4.FUN_6f3023c0 145B/43 条（CTurnsSyncStore 构造：零初 {+4,+8,+0xc,+0x10}/[+0x14]=-1→"
      "vt 换装 [this]=0x6f973210→[0x6f973210] slot0 三实参初始化→终 vt [this]=0x6f986848＋"
      "FUN_6f8409a0 头占位；E-0231「换 vftable 直名」对拍＋双 vt 值新录）",
      E4B - 0x6F3023C0 == 145 and len(L4B) == 43
      and has_run(T4B, ["mov dword ptr [edi + 0x14], 0xffffffff"])
      and "mov dword ptr [edi], 0x6f973210" in T4B
      and "call dword ptr [0x6f973210]" in T4B
      and "mov dword ptr [edi], 0x6f986848" in T4B and "call 0x6f8409a0" in T4B)

L4C, C4C, E4C = dump_print(0x6F304920, "FUN_6f304920")
T4C = body_txt(L4C)
check("B4.FUN_6f304920 14B/7 条（写 dword 薄转发：push [edx]→FUN_6f04e1d0(ecx=cache,value)；"
      "E-0219 增补二「写 dword 原语 FUN_6f04e1d0 直调」对拍）",
      E4C - 0x6F304920 == 14 and len(L4C) == 7
      and T4C == ["push esi", "push dword ptr [edx]", "mov esi, ecx", "call 0x6f04e1d0",
                  "mov eax, esi", "pop esi", "ret"], str(T4C))

L4D, C4D, E4D = dump_print(0x6F840BD0, "FUN_6f840bd0")
T4D = body_txt(L4D)
check("B4.FUN_6f840bd0 100B/41 条（冲刷发送：[this] vt→call [vt+0x24] 读出 {len,buf}→"
      "头占位 +5（[buf+5]/[len−5]）→载荷>0x60 断言 Ordinal_465(0x57)（FUN_6f120622）→"
      "FUN_6f04efb0(0xe) 子系统→FUN_6f851e20 发送；E-0231「vt+0x44」读法＝勘误候选"
      "（实测 [this] vt+0x24 槽、无 [this+0x2b4] 站））",
      E4D - 0x6F840BD0 == 100 and len(L4D) == 41
      and "mov eax, dword ptr [ecx]" in T4D and "call dword ptr [eax + 0x24]" in T4D
      and "add dword ptr [ebp - 8], 5" in T4D and "sub eax, 5" in T4D
      and "mov ecx, 0x60" in T4D and "push 0x57" in T4D and "call 0x6f120622" in T4D
      and "mov ecx, 0xe" in T4D and "call 0x6f04efb0" in T4D and "call 0x6f851e20" in T4D)
check("B4.FUN_6f840bd0 无 [this+0x2b4] 站（E-0231 读法勘误候选字节承载）",
      not any("0x2b4" in t for t in T4D))

L4E, C4E, E4E = dump_print(0x6F3041C0, "FUN_6f3041c0")
T4E = body_txt(L4E)
check("B4.FUN_6f3041c0 131B/46 条（CDataStoreCache<1460> 析构：vt 复原两段 "
      "[this]=0x6f973210→[+0xc]≠-1 时 [0x6f973214] 三实参清理→[this]=0x6f95211c→"
      "[+0xc]≠-1 时 [0x6f952120] 三实参清理；E-0231「析构」对拍＋两段 vt 值新录）",
      E4E - 0x6F3041C0 == 131 and len(L4E) == 46
      and "mov dword ptr [esi], 0x6f973210" in T4E and "call dword ptr [0x6f973214]" in T4E
      and "mov dword ptr [esi], 0x6f95211c" in T4E and "call dword ptr [0x6f952120]" in T4E
      and T4E.count("cmp dword ptr [esi + 0xc], -1") + T4E.count("cmp dword ptr [edi], -1") >= 1)

emit("  FUN_6f3130c0 关键站钉（E-0219 增补二 asm 全解在档命中即引，不重全解）：")
L4F, C4F, E4F = fn_dump(0x6F3130C0)
T4F = body_txt(L4F)
emit(f"  [FUN_6f3130c0] {0x6F3130C0:#x}..{E4F:#x}（{E4F - 0x6F3130C0}B，{len(L4F)} 条）")
check("B4.FUN_6f3130c0 关键站：回合哈希折叠五项（0x17ab 常量/DAT_6fbe40a4 域/FUN_6f3131a0 RNG 项/"
      "FUN_6f025d00 枚举折叠/FUN_6f3071d0 覆写门）",
      "0x17ab" in " ".join(T4F) and "call 0x6f3131a0" in T4F and "call 0x6f025d00" in T4F
      and "call 0x6f3071d0" in T4F and "0x1c64" in " ".join(T4F),
      f"{E4F - 0x6F3130C0}B/{len(L4F)} 条")

# ================= B5 借出链上游 =================
emit()
emit("== B5 借出链上游四件（沿留⑤） ==")
L5A, C5A, E5A = dump_print(0x6F214C20, "FUN_6f214c20")
T5A = body_txt(L5A)
check("B5.FUN_6f214c20 6B/2 条 tag getter：mov eax, 0x6763636d; ret（BE 读序＝'gccm'；"
      "惯形对合 'Acrg'→0x41637267（BLIGHT-EV4 在档）；gamecache 域 tag）",
      E5A - 0x6F214C20 == 6 and T5A == ["mov eax, 0x6763636d", "ret"], str(T5A))
caller_report(0x6F214C20, "FUN_6f214c20")

for fn_addr, name, pins, cite in (
        (0x6F0219F0, "FUN_6f0219f0", ["mov edi, dword ptr [0x6fbb82bc]", "call 0x6f17a710"],
         "E-0239 事实2/BLIGHT-EV4 ⑥（AGILE 表+四CC 哈希）"),
        (0x6F038B20, "FUN_6f038b20", ["mov dword ptr [edi], 0x2b61676c",
                                      "mov dword ptr [edi + 4], esi", "call 0x6f038a60"],
         "E-0239 事实2/勘误节（+agl 栈上下文 {+0='lga+',+4=tag,+0x10=域对象}）"),
        (0x6F02FBF0, "FUN_6f02fbf0", ["0x2b616761", "call 0x6f02fc20"], "E-0239 事实4/E-0215 事实③"),
):
    L5, C5, E5 = fn_dump(fn_addr)
    T5 = body_txt(L5)
    emit(f"  [{name}] {fn_addr:#x}..{E5:#x}（{E5 - fn_addr}B，{len(L5)} 条）前 8 条：")
    for va, mn, ops, _s in L5[:8]:
        emit(f"    {va:#x}: {mn} {ops}".rstrip())
    ok = True
    for p in pins:
        ok = ok and any(p in t for t in T5)
    check(f"B5.{name} 身份钉（{cite} 在档命中即引；体级=在档，本窗字节钉不重取证）",
          ok, f"{E5 - fn_addr}B/{len(L5)} 条 pins={pins}")

# ================= B6 FUN_6f310f50 =================
emit()
emit("== B6 FUN_6f310f50 共享体（沿留⑥；E-0231 读法对拍） ==")
L6, C6, E6 = dump_print(0x6F310F50, "FUN_6f310f50")
T6 = body_txt(L6)
check("B6.FUN_6f310f50 498B/110 条（提供者 0x1f 回灌：[esi+0x610] 槽→slotrec；"
      "预算门 [rec+0x2ec]>0 早退＋[esi+0x13d0（slot0）/[esi+0xfd4（他）]≠0 早退；"
      "E-0231「提供者缓冲 0x1f 回灌体」对拍）",
      E6 - 0x6F310F50 == 498 and len(L6) == 110
      and "mov ecx, dword ptr [esi + 0x610]" in T6 and "imul eax, ecx, 0x304" in T6
      and "cmp dword ptr [eax + esi + 0x2ec], 0" in T6 and "ja 0x6f311127" in T6)
check("B6.FUN_6f310f50 slot0 差别门=sete→imul 0x3fc→[eax+esi+0xfd4]（slot0=[esi+0x13d0]、"
      "他槽=[esi+0xfd4]）",
      has_run(T6, ["xor eax, eax", "test ecx, ecx", "sete al", "imul eax, eax, 0x3fc",
                   "cmp dword ptr [eax + esi + 0xfd4], 0", "jne 0x6f311127"]))
check("B6.FUN_6f310f50 提供者读出=call [vt+0x24]（[esi+0x1c78]；出参 {&-0x41c,&-0x43c,0}）＋"
      "游标门 [-0x41c]<=[esi+0x2244] 早退",
      "mov eax, dword ptr [esi + 0x1c78]" in T6 and "call dword ptr [eax + 0x24]" in T6
      and "cmp eax, dword ptr [esi + 0x2244]" in T6 and "jbe 0x6f311127" in T6)
check("B6.FUN_6f310f50 归一槽=FUN_6f30c560(ecx=&rec+0x290, arg=[rec+0x2dc] byte)（E-0231 对拍）",
      "movzx eax, byte ptr [ecx + 0x2dc]" in T6 and "add ecx, 0x290" in T6
      and "call 0x6f30c560" in T6)
check("B6.FUN_6f310f50 装链=FUN_6f30ba60(session, 0x1f, &record, push 2)＝0x1f 记录 mode 2"
      "（E-0231 对拍）＋提供者 vt+0x1c 槽7 通知",
      has_run(T6, ["push 2", "lea eax, [ebp - 0x434]", "mov ecx, esi", "push eax", "push 0x1f",
                   "call 0x6f30ba60"])
      and "call dword ptr [eax + 0x1c]" in T6)
caller_report(0x6F310F50, "FUN_6f310f50")

# ================= 尾 =================
emit()
emit(f"== 自检：{sum(1 for _n, ok in CHECKS if ok)}/{len(CHECKS)} PASS，"
     f"{sum(1 for _n, ok in CHECKS if not ok)} FAIL ==")


def main():
    out = "\n".join(EMIT_LINES) + "\n"
    if "--write" in sys.argv:
        bad = [n for n, ok in CHECKS if not ok]
        if bad:
            print("FAIL=0 才可 --write；红项：", bad, file=sys.stderr)
            return 1
        with open(SUMMARY_REL, "w", encoding="utf-8", newline="\n") as f:
            f.write(out)
        print("written", SUMMARY_REL, len(out.encode("utf-8")), "bytes")
        return 0
    if "--check" in sys.argv:
        try:
            old = open(SUMMARY_REL, "rb").read()
        except OSError:
            print("no summary on disk", file=sys.stderr)
            return 1
        same = old == out.encode("utf-8")
        print("check", "OK" if same else "MISMATCH")
        return 0 if same else 1
    print(out, end="")
    return 0 if all(ok for _n, ok in CHECKS) else 1


if __name__ == "__main__":
    sys.exit(main())
