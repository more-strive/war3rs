# -*- coding: utf-8 -*-
"""Q8B-EV5 静态取证探针：E-0319 增补（Q8B-EV4，R179）沿留八组零桥定谳（BNet 动态 tag 他机项维持登记除外）。

用法：
  python -I evidence/parsers/probe_e0319q8e_ev5_static.py          # 打印并自检（FAIL=0 才可 --write）
  python -I evidence/parsers/probe_e0319q8e_ev5_static.py --write  # 落盘摘要（LF）
  python -I evidence/parsers/probe_e0319q8e_ev5_static.py --check  # 校验盘面摘要字节一致

面（对局线 Q8B-EV5 纯取证窗 2026-12-08；零 REA job、零 crates/、零 War3.exe 启动/attach、零运行期探针）：
  G1 SaveComplete 另一 caller 勘误定谳：0x6f30f0c8 为伪锚（mov ebx,[edi+0x2cc] 内部 +3 字节），
     真实体为 FUN_6f30f040（215B/72 条，双数组全员完成聚合→FUN_6f30b460），附 FUN_6f30c230 查表体、
     两 E8 调用者（FUN_6f251800/FUN_6f310380）与 0x6f986ac4=CNetEventSaveComplete vtable 勘误钉。
  G2 容器类 vt 0x6f96ffbc（TSHashTable<CampaignDataReg, HASHKEY_STRIPACKED>）与姊妹类 vt 0x6f96ffd0
     （CGameCacheManager）RTTI 身份；slot2=FUN_6f2082a0（scalar deleting dtor）与 slot1=FUN_6f21b860
     （NewNode：0x48B CampaignDataReg 分配＋FUN_6f1ff520 内嵌 MissionDataReg 表＋桶头插）。
  G3 FUN_6f21c100/FUN_6f221180/FUN_6f206b10 深体逐句定谳（含 FUN_6f219b90 首建 4 桶、FUN_6f21fca0
     链长>13 自动倍增重哈希、FUN_6f21c880 特化、FUN_6f2f20e0 版本读体 [store+0x238]、五子表装载）。
  G4 record 载荷字段 +0x1c/+0x44 语义（CampaignDataReg+0x1c=TSHashTable<MissionDataReg>、+0x44=
     mission_count 由 FUN_6f214ff0 递增；MissionDataReg 0xf8B 五张独立 GameCache<T>Reg 子表同步补闭
     E-0319 未决⑧）与 FUN_6f1fbe80 新格式装载体（270B，与写侧 FUN_6f1fd040 198B 镜像对合）。
  G5 FUN_6f156550（目录存在）与 FUN_6f156850（非目录文件存在）对偶 32B/13 条＋共同底体 FUN_6f156c60
     → KERNEL32.dll!GetFileAttributesA（IAT 0x6f94e194），印证 E-0316 并记 E-0219 勘误候选。
  G6 路径规范化链五体：FUN_6f1e77e0（bit3 CustomSaves 门）、FUN_6f1c2ec0（DAT_6fbe4240 覆盖路径源，
     写方 FUN_6f1cb4e0）、FUN_6f154050（Storm!#572 裸文件名）、FUN_6f1fb720（Storm!#506 原地剥扩展）、
     FUN_6f2a2070（Save 三分支，与 E-0320 ① 对合）＋Storm/KERNEL32 IAT 桩表核验。
  G7 FUN_6f3023c0 终 vt 0x6f986848 类身份＝Net::CTurnsSyncStore → CDataStoreCache<1460>（0x6f973210）
     → CDataStore（0x6f95211c）完整 RTTI 继承链＋11 虚槽对照＋两覆写槽 FUN_6f306cd0/FUN_6f311ee0。
  G8 初始化/清理原语三体：[0x6f973210]=FUN_6f2522a0（+0x18/0x5b4 内联缓存初始化）、[0x6f973214]=
     FUN_6f2521a0（非内联堆释放＋清 buf/cap）、[0x6f952120]=FUN_6f04de90（cap!=0 释放＋全清三字段）。

输出确定性（capstone 线性解码、同字节同输出）；真实函数起点按 CC 填充界与已知入口核验，不盲信
img.anchor_vas 启发。
"""
import bisect
import hashlib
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
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0319q8e-ev5-static.txt")
EV4_SUMMARY = os.path.join("evidence", "summaries", "e0319q8d-ev4-static.txt")
EV4_SHA256 = "f6500c300c07c52bb4055ef8977b74468976c509862f0d8cb6a809a10f3acab6"
EV2_SUMMARY = os.path.join("evidence", "summaries", "e0319q8b-ev2-static.txt")
EV2_SHA256 = "0dd3b7c4b8a1b160ff40a3008b1702609347f005a7e3f5878b0c0735dff27801"

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    emit(f"[{'PASS' if cond else 'FAIL'}] {name}" + (f"  {detail}" if detail else ""))


img = C.Img(GAME)


def read_u32(va):
    off = img.va2off(va)
    if off is None or off + 4 > len(img.data):
        return None
    return struct.unpack_from("<I", img.data, off)[0]


def read_cstr(va, cap=160):
    off = img.va2off(va)
    if off is None:
        return None
    out = bytearray()
    for i in range(cap):
        if off + i >= len(img.data):
            break
        b = img.data[off + i]
        if b == 0:
            break
        out.append(b)
    return bytes(out).decode("latin1")


def parse_iat():
    e_lfanew = struct.unpack_from("<I", img.data, 0x3C)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", img.data, coff + 2)[0]
    opt_off = coff + 20
    magic = struct.unpack_from("<H", img.data, opt_off)[0]
    dd_off = opt_off + (0x60 if magic == 0x10B else 0x70)
    imp_rva, _ = struct.unpack_from("<II", img.data, dd_off + 8)
    image_base = struct.unpack_from("<I", img.data, opt_off + 0x1C)[0]
    so = opt_off + struct.unpack_from("<H", img.data, coff + 16)[0]
    secs = []
    for i in range(nsec):
        b = so + i * 40
        vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", img.data, b + 8)
        secs.append((vaddr, vsize, raddr, rsize))

    def r2o(rva):
        for vaddr, vsize, raddr, rsize in secs:
            if vaddr <= rva < vaddr + max(vsize, rsize):
                return raddr + (rva - vaddr)
        return None

    iat = {}
    d = r2o(imp_rva)
    while True:
        oft, _ts, _fc, namerva, firstthunk = struct.unpack_from("<5I", img.data, d)
        if namerva == 0 and firstthunk == 0:
            break
        dll = img.data[r2o(namerva) : r2o(namerva) + 64].split(b"\x00")[0].decode("latin1")
        t = r2o(oft or firstthunk)
        k = 0
        while True:
            v = struct.unpack_from("<I", img.data, t + k * 4)[0]
            if v == 0:
                break
            if v & 0x80000000:
                nm = f"Ordinal_{v & 0xFFFF}"
            else:
                nm = img.data[r2o(v) + 2 : r2o(v) + 130].split(b"\x00")[0].decode("latin1")
            iat[image_base + firstthunk + k * 4] = (dll, nm)
            k += 1
        d += 20
    return iat


IAT = parse_iat()


def rtti_decode(vt, max_slots=20):
    col = read_u32(vt - 4)
    if col is None or img.va2off(col) is None:
        return None
    sig, off, cd, ptd, pcd = struct.unpack_from("<5I", img.data, img.va2off(col))
    td_name = read_cstr(ptd + 8) if img.va2off(ptd + 8) is not None else "?"
    bases = []
    if img.va2off(pcd) is not None:
        _csig, _attr, nbase, pbca = struct.unpack_from("<4I", img.data, img.va2off(pcd))
        if img.va2off(pbca) is not None and nbase <= 32:
            for k in range(nbase):
                pbd = read_u32(pbca + k * 4)
                if pbd and img.va2off(pbd) is not None:
                    btd = read_u32(pbd)
                    mdisp, _pdisp, _vdisp = struct.unpack_from("<3i", img.data, img.va2off(pbd) + 8)
                    bn = read_cstr(btd + 8) if btd and img.va2off(btd + 8) is not None else "?"
                    bases.append((bn, mdisp))
    slots = []
    for k in range(max_slots):
        s = read_u32(vt + k * 4)
        if s is None or not img.in_text(s):
            break
        slots.append(s)
    return {
        "vt": vt,
        "col": col,
        "off": off,
        "td": ptd,
        "name": td_name,
        "bases": bases,
        "slots": slots,
    }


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


def cc_func_start(va, max_back=0x600):
    off = img.va2off(va)
    for d in range(1, max_back):
        if img.data[off - d] == 0xCC and img.data[off - d - 1] == 0xCC:
            return va - d + 1
    return None


def call_sites(target):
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
        name, _sva, _vsize, raw, rsize, _chars = s
        blob = img.data[raw : raw + rsize]
        j = blob.find(struct.pack("<I", target))
        while j >= 0:
            imm_hits.append((name, img.off2va(raw + j)))
            j = blob.find(struct.pack("<I", target), j + 1)
    return e8, e9, imm_hits


def caller_report(entry, label):
    emit(f"  {label} 调用者三通道（CC 边界真实起址）：")
    e8, e9, imm = call_sites(entry)
    emit(
        f"    E8 直调 {len(e8)} 站："
        + " ".join(f"{v:#x}(cc_start={cc_func_start(v):#x})" if cc_func_start(v) else f"{v:#x}" for v in e8)
    )
    emit(
        f"    E9 尾跳 {len(e9)} 站："
        + " ".join(f"{v:#x}(cc_start={cc_func_start(v):#x})" if cc_func_start(v) else f"{v:#x}" for v in e9)
    )
    per = {}
    for name, _va in imm:
        per[name] = per.get(name, 0) + 1
    emit(
        f"    全节 imm32 {len(imm)} 处（按节 {' '.join(f'{k}:{v}' for k, v in sorted(per.items()))}）："
        + " ".join(f"{va:#x}" for _n, va in imm)
    )
    return e8, e9, imm


# ================= G0 基线钉 =================
emit("== G0 基线钉 ==")
_ev4 = hashlib.sha256(open(EV4_SUMMARY, "rb").read()).hexdigest()
_ev2 = hashlib.sha256(open(EV2_SUMMARY, "rb").read()).hexdigest()
check("G0.Game.dll sha256 机械钉", img.sha256 == GAME_DLL_SHA256, img.sha256)
check("G0.EV4 摘要 sha256 机械钉（盘面==R179 登记值）", _ev4 == EV4_SHA256, _ev4)
check("G0.EV2 摘要 sha256 机械钉（盘面==R155 登记值）", _ev2 == EV2_SHA256, _ev2)

# ================= G1 SaveComplete 另一 caller =================
emit()
emit("== G1 SaveComplete 另一 caller 勘误定谳（0x6f30f0c8 伪锚 → 真体 FUN_6f30f040） ==")
b_c5 = img.data[img.va2off(0x6F30F0C5) : img.va2off(0x6F30F0C5) + 6]
emit(f"  伪锚诊断：0x6f30f0c5 处 6B 指令字节={b_c5.hex(' ')}（mov ebx, dword ptr [edi + 0x2cc]）；"
     f"0x6f30f0c8 恰落其 +3 字节（in anchor_vas={0x6F30F0C8 in img.anchor_vas}, in call_targets={0x6F30F0C8 in img.call_targets}）")
check("G1.伪锚勘误：0x6f30f0c8 落在 0x6f30f0c5（8b 9f cc 02 00 00）指令内部 +3B，真实 CC 起址=0x6f30f040",
      b_c5 == bytes.fromhex("8b 9f cc 02 00 00") and cc_func_start(0x6F30F109) == 0x6F30F040)

L1A, C1A, E1A = dump_print(0x6F30F040, "FUN_6f30f040")
T1A = body_txt(L1A)
check("G1.FUN_6f30f040 215B/72 条 ret 4（fastcall ecx=member_id, edx=ok_flag, [ebp+8]=slot）",
      E1A - 0x6F30F040 == 215 and len(L1A) == 72 and "ret 4" in T1A,
      f"{E1A - 0x6F30F040}B/{len(L1A)} 条")
check("G1.FUN_6f30f040 会话定位（FUN_6f04efb0(0xd)→[+0x10]→[+8]；null 早退）＋待完成门 [slotrec+0x2e0]==0 早退",
      has_run(T1A, ["mov ecx, 0xd", "push esi", "mov esi, edx", "call 0x6f04efb0",
                    "mov eax, dword ptr [eax + 0x10]", "mov ecx, dword ptr [eax + 8]"])
      and "imul eax, dword ptr [ebp + 8], 0x304" in T1A
      and "cmp dword ptr [eax + ecx + 0x2e0], 0" in T1A)
check("G1.FUN_6f30f040 成员标记（FUN_6f30c230(&slotrec+0x290, member_id)→命中置 [+0x40]=1, [+0x44]=ok_flag）",
      has_run(T1A, ["push ebx", "lea ecx, [edi + 0x290]", "call 0x6f30c230",
                    "test eax, eax", "je 0x6f30f09a",
                    "mov dword ptr [eax + 0x40], 1", "mov dword ptr [eax + 0x44], esi"]))
check("G1.FUN_6f30f040 双数组全员完成聚合（[+0x2bc/+0x2c0]∪[+0x2cc/+0x2d0]：任一 [+0x40]==0 早退；"
      "任一 [+0x44]==0 置 all_ok=0；全员完成→call FUN_6f30b460(session, slot, all_ok)）",
      "cmp edx, dword ptr [edi + 0x2bc]" in T1A and "mov eax, dword ptr [edi + 0x2c0]" in T1A
      and "mov ebx, dword ptr [edi + 0x2cc]" in T1A and "mov eax, dword ptr [edi + 0x2d0]" in T1A
      and has_run(T1A, ["cmp dword ptr [eax + 0x40], 0", "je 0x6f30f10e",
                        "cmp dword ptr [eax + 0x44], 0", "jne 0x6f30f0a5",
                        "mov dword ptr [ebp - 4], 0"])
      and has_run(T1A, ["mov eax, dword ptr [ebp - 4]", "mov ecx, dword ptr [ebp - 8]",
                        "push eax", "push dword ptr [ebp + 8]", "call 0x6f30b460"]))
e8_f040, e9_f040, imm_f040 = caller_report(0x6F30F040, "FUN_6f30f040")
check("G1.FUN_6f30f040 调用者 E8 恰 2 站（0x6f251809∈FUN_6f251800 包处理器 / 0x6f310411∈FUN_6f310380 PlayerLeave）",
      sorted(e8_f040) == [0x6F251809, 0x6F310411] and not e9_f040
      and cc_func_start(0x6F251809) == 0x6F251800 and cc_func_start(0x6F310411) == 0x6F310380)

L1B, _c1b, E1B = dump_print(0x6F30C230, "FUN_6f30c230（成员表查项体）")
T1B = body_txt(L1B)
check("G1.FUN_6f30c230 54B/23 条 ret 4（bit7==1→掩 0x7f 查 [+0x3c/+0x40]；bit7==0→查 [+0x2c/+0x30]；越界返 0）",
      E1B - 0x6F30C230 == 54 and len(L1B) == 23 and "and al, 0x7f" in T1B
      and "cmp edx, dword ptr [ecx + 0x3c]" in T1B and "cmp edx, dword ptr [ecx + 0x2c]" in T1B)

L1C, _c1c, E1C = dump_print(0x6F251800, "FUN_6f251800（SaveComplete 响应包处理器）")
T1C = body_txt(L1C)
check("G1.FUN_6f251800 20B/6 条（push [ecx+0x10]; mov edx,[ecx+0x18]; mov cl,[ecx+0x15]; call FUN_6f30f040; ret 1）",
      E1C - 0x6F251800 == 20 and len(L1C) == 6 and "call 0x6f30f040" in T1C and "mov eax, 1" in T1C)

r_ev = rtti_decode(0x6F986AC4)
emit(f"  附勘误钉（EV4 B4）：0x6f986ac4 RTTI={r_ev['name']} COL={r_ev['col']:#x} slots={[hex(x) for x in r_ev['slots']]}")
check("G1.附勘误（EV4 B4 0x6f986ac4）：非事件名字符串，实为 .?AVCNetEventSaveComplete@@ vtable（COL=0x6fa82e98）",
      r_ev is not None and r_ev["name"] == ".?AVCNetEventSaveComplete@@" and r_ev["col"] == 0x6FA82E98
      and r_ev["slots"] == [0x6F031FB0, 0x6F3068E0])

# ================= G2 容器类 RTTI＋vt slot2/slot1 =================
emit()
emit("== G2 容器类 RTTI＋FUN_6f2082a0（slot2）/FUN_6f21b860（slot1）体级定谳 ==")
r_cont = rtti_decode(0x6F96FFBC)
r_mgr = rtti_decode(0x6F96FFD0)
r_cdr = rtti_decode(0x6F96FE8C)
r_mdr_tbl = rtti_decode(0x6F96FE78)
emit(f"  vt 0x6f96ffbc RTTI: {r_cont['name']} COL={r_cont['col']:#x} slots={[hex(x) for x in r_cont['slots']]}")
emit(f"  vt 0x6f96ffd0 RTTI: {r_mgr['name']} COL={r_mgr['col']:#x} bases={r_mgr['bases']}")
emit(f"  vt 0x6f96fe8c RTTI: {r_cdr['name']} COL={r_cdr['col']:#x} slots={[hex(x) for x in r_cdr['slots']]}")
emit(f"  vt 0x6f96fe78 RTTI: {r_mdr_tbl['name']} COL={r_mdr_tbl['col']:#x} slots={[hex(x) for x in r_mdr_tbl['slots']]}")
check("G2.容器 vt 0x6f96ffbc=.?AV?$TSHashTable@UCampaignDataReg@@VHASHKEY_STRIPACKED@@@@；"
      "姊妹 vt 0x6f96ffd0=.?AVCGameCacheManager@@（继承 CAgentWar3→CAgent→CObserver→TRefCnt）",
      r_cont["name"] == ".?AV?$TSHashTable@UCampaignDataReg@@VHASHKEY_STRIPACKED@@@@"
      and r_mgr["name"] == ".?AVCGameCacheManager@@"
      and [b[0] for b in r_mgr["bases"]] == [
          ".?AVCGameCacheManager@@", ".?AVCAgentWar3@@", ".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"
      ])
check("G2.节点 vt 0x6f96fe8c=.?AUCampaignDataReg@@（slot0=0x6f2092f0）；内嵌子表 vt 0x6f96fe78="
      ".?AV?$TSHashTable@UMissionDataReg@@VHASHKEY_STRIPACKED@@@@",
      r_cdr["name"] == ".?AUCampaignDataReg@@" and r_cdr["slots"] == [0x6F2092F0]
      and r_mdr_tbl["name"] == ".?AV?$TSHashTable@UMissionDataReg@@VHASHKEY_STRIPACKED@@@@"
      and r_mdr_tbl["slots"] == [0x6F21B5A0, 0x6F21BD80, 0x6F2083C0, 0x6F20FE50])

L2A, _c2a, E2A = dump_print(0x6F2082A0, "FUN_6f2082a0（vt slot2 scalar deleting dtor）")
T2A = body_txt(L2A)
s_del = read_cstr(0x6F950B70)
check("G2.FUN_6f2082a0 43B/18 条 ret 4（call FUN_6f2038c0→bit0&nonnull→Storm!#403(this,'delete',-1,0)→返 this）",
      E2A - 0x6F2082A0 == 43 and len(L2A) == 18 and "call 0x6f2038c0" in T2A
      and "test byte ptr [ebp + 8], 1" in T2A and "call 0x6f1205ce" in T2A and s_del == "delete",
      f"str={s_del!r}")

L2B, _c2b, E2B = dump_print(0x6F21B860, "FUN_6f21b860（vt slot1 NewNode）")
T2B = body_txt(L2B)
s_cdr = read_cstr(0x6FB834B4)
check("G2.FUN_6f21b860 221B/81 条 ret 0xc（Storm!#401 分配 extra+0x48 标志 |8，tag='.?AUCampaignDataReg@@'）",
      E2B - 0x6F21B860 == 221 and len(L2B) == 81 and "or eax, 8" in T2B and "add eax, 0x48" in T2B
      and "push 0x6fb834b4" in T2B and "call 0x6f120628" in T2B and s_cdr == ".?AUCampaignDataReg@@",
      f"tag={s_cdr!r}")
check("G2.FUN_6f21b860 节点初始化（vt=0x6f96fe8c；清 +8..+0x18；FUN_6f1ff520(&node+0x1c)；[node+0x44]=0；桶头插）",
      "mov dword ptr [esi], 0x6f96fe8c" in T2B and "lea ecx, [esi + 0x1c]" in T2B
      and "call 0x6f1ff520" in T2B and "mov dword ptr [esi + 0x44], 0" in T2B)

L2C, _c2c, E2C = dump_print(0x6F1FF520, "FUN_6f1ff520（内嵌 TSHashTable<MissionDataReg> ctor）")
T2C = body_txt(L2C)
check("G2.FUN_6f1ff520 118B/30 条（vt=0x6f96fe78；链偏移 +4=0x10；空链哨兵 not(&+8)；mask +0x24=-1）",
      E2C - 0x6F1FF520 == 118 and len(L2C) == 30 and "mov dword ptr [esi], 0x6f96fe78" in T2C
      and "mov dword ptr [esi + 4], 0x10" in T2C and "mov dword ptr [esi + 0x24], 0xffffffff" in T2C)

# ================= G3 深体逐句：FUN_6f21c100 / FUN_6f221180 / FUN_6f206b10 =================
emit()
emit("== G3 FUN_6f21c100 / FUN_6f221180 / FUN_6f206b10 深体逐句与关键子体定谳 ==")
emit("  （三体完整 asm 已在 EV4 B2 摘要落档，本窗逐句核对语义并补 dump 其核心子体）")
L3A, _c3a, E3A = fn_dump(0x6F21C100)
T3A = body_txt(L3A)
check("G3.FUN_6f21c100 156B/64 条 ret 0xc（mask==-1→FUN_6f219b90 首建 4 桶；FUN_6f21fca0 扩容检→"
      "重掩码→vt+4 NewNode→挂表级全节点双链 [+8]）",
      E3A - 0x6F21C100 == 156 and len(L3A) == 64 and "cmp dword ptr [esi + 0x24], -1" in T3A
      and "call 0x6f219b90" in T3A and "call 0x6f21fca0" in T3A and "call dword ptr [edx + 4]" in T3A
      and "mov dword ptr [esi + 8], edx" in T3A)

L3A1, _c3a1, E3A1 = dump_print(0x6F219B90, "FUN_6f219b90（首建 4 桶初始化）")
T3A1 = body_txt(L3A1)
check("G3.FUN_6f219b90 85B/36 条（mask=3、FUN_6f22a2f0(+0x14,4) 建 4 桶 stride 0xc、每桶链偏移 8＋not 哨兵）",
      E3A1 - 0x6F219B90 == 85 and len(L3A1) == 36 and "push 4" in T3A1
      and "mov dword ptr [esi + 0x24], 3" in T3A1 and "call 0x6f22a2f0" in T3A1
      and "mov dword ptr [esi], 8" in T3A1 and "add ebx, 0xc" in T3A1)

L3A2, _c3a2, E3A2 = dump_print(0x6F21FCA0, "FUN_6f21fca0（自动倍增重哈希门）")
T3A2 = body_txt(L3A2)
check("G3.FUN_6f21fca0 137B/53 条 ret 4（mask>=0x1fff 止扩；压力 [+0x10] 衰减 3 钳 0；"
      "桶遍历计数 >0xd 触发 FUN_6f216bb0(mask*2+2) 重哈希返 1）",
      E3A2 - 0x6F21FCA0 == 137 and len(L3A2) == 53 and "cmp edi, 0x1fff" in T3A2
      and "add eax, -3" in T3A2 and "cmp dword ptr [edx + 0x10], 0xd" in T3A2
      and "lea eax, [edi*2 + 2]" in T3A2 and "call 0x6f216bb0" in T3A2)

L3B, _c3b, E3B = fn_dump(0x6F221180)
T3B = body_txt(L3B)
L3B1, _c3b1, E3B1 = dump_print(0x6F21C880, "FUN_6f21c880（MissionDataReg 版 InternalNew）")
T3B1 = body_txt(L3B1)
check("G3.FUN_6f221180 174B/58 条 ret 0x10（与 FUN_6f220b20 同构：FUN_6f21c880→[+4]=hash→"
      "FUN_6f1bb540→旧≠新 Storm!#403(0xace)+Storm!#507(0xacf) intern [+0x18]→Storm!#403(0xac8)）",
      E3B - 0x6F221180 == 174 and len(L3B) == 58 and "call 0x6f21c880" in T3B
      and "mov dword ptr [edi + 4], esi" in T3B and "call 0x6f120688" in T3B
      and E3B1 - 0x6F21C880 == 156 and "call 0x6f21a010" in T3B1 and "call 0x6f220360" in T3B1)

L3C, _c3c, E3C = fn_dump(0x6F206B10)
T3C = body_txt(L3C)
L3C1, _c3c1, E3C1 = dump_print(0x6F2F20E0, "FUN_6f2f20e0（store 版本号 getter）")
T3C1 = body_txt(L3C1)
check("G3.FUN_6f2f20e0 7B/2 条（mov eax, [ecx+0x238]; ret＝store 存档版本号）",
      E3C1 - 0x6F2F20E0 == 7 and T3C1 == ["mov eax, dword ptr [ecx + 0x238]", "ret"])
check("G3.FUN_6f206b10 157B/50 条（读 4 计数 +0x44/+0x70/+0x9c/+0xc8→版本>=0x1778 读 +0xf4→"
      "装 4 子表 6f1fc080/6f1fc170/6f1fbf90/6f1fc390→版本>=0x1778 装第 5 子表 6f1fc260）",
      E3C - 0x6F206B10 == 157 and len(L3C) == 50
      and T3C.count("call 0x6f2f20e0") == 2 and T3C.count("cmp eax, 0x1778") == 2
      and all(f"call {a:#x}" in T3C for a in (0x6F1FC080, 0x6F1FC170, 0x6F1FBF90, 0x6F1FC390, 0x6F1FC260)))

# ================= G4 record 载荷 +0x1c/+0x44 与 FUN_6f1fbe80 新格式装载体 =================
emit()
emit("== G4 record 载荷 +0x1c/+0x44 语义与 FUN_6f1fbe80 新格式装载体（同步补闭未决⑧） ==")
L4A, _c4a, E4A = dump_print(0x6F214FF0, "FUN_6f214ff0（Mission 查找/建＝CampaignDataReg+0x44 递增值源）")
T4A = body_txt(L4A)
check("G4.CampaignDataReg+0x44=mission_count（FUN_6f214ff0 新建 Mission 时 inc [esi+0x44]；"
      "写档 FUN_6f1fd040 写出；新/旧读档 FUN_6f1fbe80/FUN_6f206980 读入）",
      E4A - 0x6F214FF0 == 59 and "inc dword ptr [esi + 0x44]" in T4A and "lea ecx, [esi + 0x1c]" in T4A
      and "call 0x6f221180" in T4A)

r_mdr = rtti_decode(0x6F96FE70)
emit(f"  MissionDataReg vt 0x6f96fe70 RTTI={r_mdr['name']} COL={r_mdr['col']:#x}")
L4B, _c4b, E4B = dump_print(0x6F201E80, "FUN_6f201e80（MissionDataReg 0xf8B ctor，五型子表分立实证）")
T4B = body_txt(L4B)
subtable_specs = [
    ("+0x1c/+0x44", 0x6F1FF320, 0x6F96FE0C, ".?AV?$TSHashTable@UGameCacheIntegerReg@@VHASHKEY_STRIPACKED@@@@", 0x6F1FC080),
    ("+0x48/+0x70", 0x6F1FF3A0, 0x6F96FE20, ".?AV?$TSHashTable@UGameCacheRealReg@@VHASHKEY_STRIPACKED@@@@", 0x6F1FC170),
    ("+0x74/+0x9c", 0x6F1FF2A0, 0x6F96FE34, ".?AV?$TSHashTable@UGameCacheBooleanReg@@VHASHKEY_STRIPACKED@@@@", 0x6F1FBF90),
    ("+0xa0/+0xc8", 0x6F1FF4A0, 0x6F96FE48, ".?AV?$TSHashTable@UGameCacheUnitReg@@VHASHKEY_STRIPACKED@@@@", 0x6F1FC390),
    ("+0xcc/+0xf4", 0x6F1FF420, 0x6F96FE5C, ".?AV?$TSHashTable@UGameCacheStringReg@@VHASHKEY_STRIPACKED@@@@", 0x6F1FC260),
]
all_sub_ok = True
for offs, ctor_va, exp_vt, exp_name, loader_va in subtable_specs:
    rr = rtti_decode(exp_vt)
    ls_c, _, _ = fn_dump(ctor_va)
    has_vt = f"mov dword ptr [esi], {exp_vt:#x}" in body_txt(ls_c)
    ok_one = rr is not None and rr["name"] == exp_name and has_vt and f"call {ctor_va:#x}" in T4B
    all_sub_ok = all_sub_ok and ok_one
    emit(f"    {offs}: ctor={ctor_va:#x} vt={exp_vt:#x} ({rr['name']}) loader={loader_va:#x}")
check("G4.MissionDataReg 0xf8B 五型子表 RTTI 全闭（Int/Real/Bool/Unit + >=0x1778 String；补闭 E-0319 未决⑧）",
      r_mdr["name"] == ".?AUMissionDataReg@@" and E4B - 0x6F201E80 == 138 and all_sub_ok)

L4C, _c4c, E4C = dump_print(0x6F1FBE80, "FUN_6f1fbe80（新格式装载体）")
T4C = body_txt(L4C)
check("G4.FUN_6f1fbe80 270B/86 条（FUN_6f04d4f0 读计数→越界门→count>0xffff0 毒化 [store+0x14]=limit+1→"
      "16位循环 movzx eax,bx→读名0x100→Storm!#590→FUN_6f220b20→读+0x44→FUN_6f1fc580 装+0x1c）",
      E4C - 0x6F1FBE80 == 270 and len(L4C) == 86 and "call 0x6f04d4f0" in T4C
      and "cmp eax, 0xffff0" in T4C and "movzx eax, bx" in T4C and "call 0x6f04dcb0" in T4C
      and "call 0x6f120694" in T4C and "call 0x6f220b20" in T4C and "lea ecx, [edi + 0x44]" in T4C
      and "call 0x6f04d490" in T4C and "lea edx, [edi + 0x1c]" in T4C and "call 0x6f1fc580" in T4C)

L4D, _c4d, E4D = dump_print(0x6F1FD040, "FUN_6f1fd040（新格式写侧镜像）")
T4D = body_txt(L4D)
check("G4.FUN_6f1fd040 198B/63 条（占 4B 计数→上限 0xffff0→逐项写名/+0x44/FUN_6f1fd540(+0x1c)→"
      "FUN_6f04edf0 回填计数，与 FUN_6f1fbe80 严格镜像）",
      E4D - 0x6F1FD040 == 198 and len(L4D) == 63 and "call 0x6f04e1d0" in T4D
      and "cmp ebx, 0xffff0" in T4D and "push dword ptr [edi + 0x44]" in T4D
      and "call 0x6f04e110" in T4D and "call 0x6f1fd540" in T4D and "call 0x6f04edf0" in T4D)

# 五子表装载关键指纹钉（避免冗余长 dump，完整记录体长/核心读原语）
emit("  五子表装载关键体指纹（MissionDataReg 逐型读体）：")
for lbl, va, exp_len, must_calls in (
    ("Int", 0x6F1FC080, 236, [0x6F220D10, 0x6F04D4F0]),
    ("Real", 0x6F1FC170, 235, [0x6F220DF0, 0x6F0527B0]),
    ("Bool", 0x6F1FBF90, 236, [0x6F220C30, 0x6F04D4F0]),
    ("Unit", 0x6F1FC390, 284, [0x6F220FB0, 0x6F04D4F0, 0x6F1FCC80, 0x6F206D10]),
    ("String(>=0x1778)", 0x6F1FC260, 296, [0x6F220ED0, 0x6F04DCB0, 0x6F051310]),
):
    ls_x, _, e_x = fn_dump(va)
    tx = body_txt(ls_x)
    emit(f"    {lbl} {va:#x}..{e_x:#x}（{e_x - va}B，{len(ls_x)} 条）calls={[hex(a) for a in must_calls]}")
    check(f"G4.{lbl} 子表装载体 {va:#x}（{exp_len}B，含 0xffff0 毒化门＋目标原语）",
          e_x - va == exp_len and "cmp eax, 0xffff0" in tx
          and all(f"call {a:#x}" in tx for a in must_calls))

L4E, _c4e, E4E = dump_print(0x6F0527B0, "FUN_6f0527b0（Real 4B 读包装）")
check("G4.FUN_6f0527b0 32B/18 条（调 FUN_6f04d490 读 4B 位型写入 *edx）",
      E4E - 0x6F0527B0 == 32 and "call 0x6f04d490" in body_txt(L4E))

# ================= G5 存在性查询对偶深体 =================
emit()
emit("== G5 存在性查询对偶深体 FUN_6f156550 / FUN_6f156850 + FUN_6f156c60 ==")
L5A, _c5a, E5A = dump_print(0x6F156550, "FUN_6f156550（目录存在性，p2!=0 支）")
T5A = body_txt(L5A)
L5B, _c5b, E5B = dump_print(0x6F156850, "FUN_6f156850（非目录文件存在性，p2==0 支）")
T5B = body_txt(L5B)
L5C, _c5c, E5C = dump_print(0x6F156C60, "FUN_6f156c60（共同底体 GetFileAttributesA 包装）")
T5C = body_txt(L5C)
gfa = IAT.get(0x6F94E194)
emit(f"  IAT 0x6f94e194 = {gfa}")
check("G5.FUN_6f156550 32B/13 条（目录存在：null/空→0；FUN_6f156c60==-1→0；test al,0x10; je→0；返 1）",
      E5A - 0x6F156550 == 32 and len(L5A) == 13
      and has_run(T5A, ["call 0x6f156c60", "cmp eax, -1", "je 0x6f15656d",
                        "test al, 0x10", "je 0x6f15656d", "mov eax, 1"]))
check("G5.FUN_6f156850 32B/13 条（非目录文件存在：同构仅 test al,0x10; jne→0；印证 E-0316，E-0219 记勘误候选）",
      E5B - 0x6F156850 == 32 and len(L5B) == 13
      and has_run(T5B, ["call 0x6f156c60", "cmp eax, -1", "je 0x6f15686d",
                        "test al, 0x10", "jne 0x6f15686d", "mov eax, 1"]))
check("G5.FUN_6f156c60 22B/9 条（ecx==0→Storm!#465(0x57) 返 0；非空→KERNEL32.dll!GetFileAttributesA）",
      E5C - 0x6F156C60 == 22 and len(L5C) == 9 and "push 0x57" in T5C and "call 0x6f120622" in T5C
      and "call dword ptr [0x6f94e194]" in T5C and gfa == ("KERNEL32.dll", "GetFileAttributesA"))

# ================= G6 路径规范化链五体 =================
emit()
emit("== G6 路径规范化链五体定谳（FUN_6f1e77e0/6f1c2ec0/6f2a2070/6f154050/6f1fb720） ==")
L6A, _c6a, E6A = dump_print(0x6F1E77E0, "FUN_6f1e77e0（CustomSaves 补基门：bit3 检测）")
T6A = body_txt(L6A)
check("G6.FUN_6f1e77e0 27B/10 条（[0x6fbe4238]==0→0；[[+0x30]+0x34]&8→bit3==0 返 0 进 CustomSaves 补基）",
      E6A - 0x6F1E77E0 == 27 and len(L6A) == 10
      and has_run(T6A, ["mov eax, dword ptr [0x6fbe4238]", "test eax, eax", "je 0x6f1e77f8",
                        "mov eax, dword ptr [eax + 0x30]", "test byte ptr [eax + 0x34], 8",
                        "jbe 0x6f1e77f8", "mov eax, 1"]))

L6B, _c6b, E6B = dump_print(0x6F1C2EC0, "FUN_6f1c2ec0（覆盖地图路径源 DAT_6fbe4240 getter）")
T6B = body_txt(L6B)
L6B2, _c6b2, E6B2 = dump_print(0x6F1CB4E0, "FUN_6f1cb4e0（DAT_6fbe4240 唯一写方）")
T6B2 = body_txt(L6B2)
check("G6.FUN_6f1c2ec0 17B/5 条（DAT_6fbe4240 首字节==0 经 cmove 返 0，非空返 0x6fbe4240）",
      E6B - 0x6F1C2EC0 == 17 and T6B == [
          "xor ecx, ecx", "mov eax, 0x6fbe4240", "cmp byte ptr [0x6fbe4240], cl", "cmove eax, ecx", "ret"
      ])
check("G6.FUN_6f1cb4e0 28B/9 条（null 清 DAT_6fbe4240[0]=0，非空 Storm!#501 拷入 cap 0x104）",
      E6B2 - 0x6F1CB4E0 == 28 and "mov byte ptr [0x6fbe4240], cl" in T6B2
      and "push 0x104" in T6B2 and "push 0x6fbe4240" in T6B2 and "call 0x6f120634" in T6B2)

L6C, _c6c, E6C = dump_print(0x6F2A2070, "FUN_6f2a2070（Save 根目录三分支，E-0320 ① 字节对合）")
T6C = body_txt(L6C)
s_mp = read_cstr(0x6F97B6DC)
s_pr = read_cstr(0x6F97B6F0)
s_we = read_cstr(0x6F97B6FC)
s_cs = read_cstr(0x6F9670D4)
s_fmt = read_cstr(0x6F9670E0)
emit(f"  路径格式串直读：0x6f97b6dc={s_mp!r} 0x6f97b6f0={s_pr!r} 0x6f97b6fc={s_we!r} "
     f"0x6f9670d4={s_cs!r} 0x6f9670e0={s_fmt!r}")
check("G6.FUN_6f2a2070 156B/56 条 ret 4（①FUN_6f30e910!=0→Save\\Multiplayer\\%s；"
      "②活跃档案→FUN_6f2154e0(0x104)→Save\\%s\\%s；③否则→Save\\WorldEdit\\%s）",
      E6C - 0x6F2A2070 == 156 and len(L6C) == 56 and "call 0x6f30e910" in T6C
      and "call 0x6f214220" in T6C and "call 0x6f209810" in T6C and "call 0x6f2154e0" in T6C
      and s_mp == "Save\\Multiplayer\\%s" and s_pr == "Save\\%s\\%s" and s_we == "Save\\WorldEdit\\%s"
      and s_cs == "CustomSaves" and s_fmt == "%s\\%s\\%s")

L6D, _c6d, E6D = dump_print(0x6F154050, "FUN_6f154050（裸文件名 basename，E-0317 对合）")
T6D = body_txt(L6D)
check("G6.FUN_6f154050 72B/36 条 ret 4（Storm!#572 SStrChrR 找末 '\\'(0x5c) 与 '/'(0x2f)→cmova 取较右→"
      "非空 +1 跳过分隔符后 Storm!#501 拷贝，无分隔符直拷）",
      E6D - 0x6F154050 == 72 and len(L6D) == 36 and "mov dl, 0x5c" in T6D and "mov dl, 0x2f" in T6D
      and T6D.count("call 0x6f12067c") == 2 and "cmova eax, esi" in T6D and "inc eax" in T6D
      and T6D.count("call 0x6f120634") == 2)

L6E, _c6e, E6E = dump_print(0x6F1FB720, "FUN_6f1fb720（原地剥离扩展名）")
T6E = body_txt(L6E)
check("G6.FUN_6f1fb720 40B/19 条（Storm!#506 SStrLen 倒扫：遇 '.'(0x2e) 写 0 退；先遇 '\\'(0x5c) 或到头不动）",
      E6E - 0x6F1FB720 == 40 and len(L6E) == 19 and "call 0x6f1206e2" in T6E
      and "cmp cl, 0x2e" in T6E and "cmp cl, 0x5c" in T6E and "mov byte ptr [eax + esi], 0" in T6E)

# Storm IAT 桩核验表（本窗消费之全部 Storm 序号）
storm_expect = {
    0x6F1205CE: ("Storm.dll", "Ordinal_403"),
    0x6F1205D4: ("Storm.dll", "Ordinal_578"),
    0x6F120622: ("Storm.dll", "Ordinal_465"),
    0x6F120628: ("Storm.dll", "Ordinal_401"),
    0x6F120634: ("Storm.dll", "Ordinal_501"),
    0x6F12063A: ("Storm.dll", "Ordinal_503"),
    0x6F12067C: ("Storm.dll", "Ordinal_572"),
    0x6F120682: ("Storm.dll", "Ordinal_509"),
    0x6F120688: ("Storm.dll", "Ordinal_507"),
    0x6F120694: ("Storm.dll", "Ordinal_590"),
    0x6F1206E2: ("Storm.dll", "Ordinal_506"),
}
emit("  Storm 导入桩核验（PE IAT 直解）：")
st_ok = True
for tva, exp in sorted(storm_expect.items()):
    off = img.va2off(tva)
    iat_va = struct.unpack_from("<I", img.data, off + 2)[0]
    got = IAT.get(iat_va)
    ok_one = img.data[off : off + 2] == b"\xff\x25" and got == exp
    st_ok = st_ok and ok_one
    emit(f"    {tva:#x} -> jmp [{iat_va:#x}] = {got}")
check("G6.Storm 11 枚导入桩 IAT 全对合（#401/#403/#465/#501/#503/#506/#507/#509/#572/#578/#590）", st_ok)

# ================= G7 CTurnsSyncStore RTTI 身份与 11 虚槽 =================
emit()
emit("== G7 FUN_6f3023c0 终 vt 0x6f986848 类身份与三级继承链定谳 ==")
r_tss = rtti_decode(0x6F986848)
r_dsc = rtti_decode(0x6F973210)
r_ds = rtti_decode(0x6F95211C)
for r in (r_tss, r_dsc, r_ds):
    emit(f"  vt={r['vt']:#x} COL={r['col']:#x} TD={r['td']:#x} name={r['name']}")
    emit(f"    bases={r['bases']}")
    emit(f"    slots({len(r['slots'])})={[hex(x) for x in r['slots']]}")
diff_slots = [(i, hex(r_dsc["slots"][i]), hex(r_tss["slots"][i]))
              for i in range(11) if r_dsc["slots"][i] != r_tss["slots"][i]]
emit(f"  CTurnsSyncStore 相对 CDataStoreCache<1460> 覆写槽={diff_slots}")
check("G7.终 vt 0x6f986848=.?AVCTurnsSyncStore@Net@@（三级单继承 → CDataStoreCache<1460> 0x6f973210 → "
      "CDataStore 0x6f95211c；$0FLE=0x5b4=1460）",
      r_tss["name"] == ".?AVCTurnsSyncStore@Net@@"
      and r_dsc["name"] == ".?AV?$CDataStoreCache@$0FLE@@@"
      and r_ds["name"] == ".?AVCDataStore@@"
      and [b[0] for b in r_tss["bases"]] == [
          ".?AVCTurnsSyncStore@Net@@", ".?AV?$CDataStoreCache@$0FLE@@@", ".?AVCDataStore@@"
      ]
      and len(r_tss["slots"]) == 11 and len(r_dsc["slots"]) == 11 and len(r_ds["slots"]) == 11)
check("G7.CTurnsSyncStore 仅覆写 2 槽：slot4=FUN_6f306cd0（scalar deleting dtor）/slot7=FUN_6f311ee0（Reset）；"
      "slot9(vt+0x24)=FUN_6f04dc30（与 EV4 FUN_6f840bd0 实测槽对合）",
      diff_slots == [(4, "0x6f2508c0", "0x6f306cd0"), (7, "0x6f036280", "0x6f311ee0")]
      and r_tss["slots"][9] == 0x6F04DC30 and r_ds["slots"][9] == 0x6F04DC30)

L7A, _c7a, E7A = dump_print(0x6F306CD0, "FUN_6f306cd0（CTurnsSyncStore slot4 scalar deleting dtor）")
T7A = body_txt(L7A)
L7B, _c7b, E7B = dump_print(0x6F311EE0, "FUN_6f311ee0（CTurnsSyncStore slot7 Reset）")
T7B = body_txt(L7B)
check("G7.FUN_6f306cd0 156B（两段 vt 析构 0x6f973210→0x6f95211c ＋ bit0 delete 释放）",
      E7A - 0x6F306CD0 == 156 and "mov dword ptr [esi], 0x6f973210" in T7A
      and "call dword ptr [0x6f973214]" in T7A and "mov dword ptr [esi], 0x6f95211c" in T7A
      and "call dword ptr [0x6f952120]" in T7A and "test byte ptr [ebp + 8], 1" in T7A)
check("G7.FUN_6f311ee0 77B/26 条（清 +4/+0xc→+8>0 调 vt+0xc→+0x10=0/+0x14=-1→尾跳 FUN_6f8409a0 写 5B 头占位）",
      E7B - 0x6F311EE0 == 77 and len(L7B) == 26 and "call dword ptr [edx + 0xc]" in T7B
      and "mov dword ptr [esi + 0x10], 0" in T7B and "mov dword ptr [esi + 0x14], 0xffffffff" in T7B
      and "jmp 0x6f8409a0" in T7B)

# ================= G8 初始化与清理原语三体 =================
emit()
emit("== G8 [0x6f973210] slot0 与 [0x6f973214]/[0x6f952120] 清理原语三体定谳 ==")
t_init = read_u32(0x6F973210)
t_d1 = read_u32(0x6F973214)
t_d2 = read_u32(0x6F952120)
s_cdsh = read_cstr(0x6F952C38)
emit(f"  槽表解析：[0x6f973210]={t_init:#x}  [0x6f973214]={t_d1:#x}  [0x6f952120]={t_d2:#x}")
emit(f"  源码路径串 0x6f952c38 = {s_cdsh!r}")
check("G8.三槽表项解析：[0x6f973210]=0x6f2522a0 / [0x6f973214]=0x6f2521a0 / [0x6f952120]=0x6f04de90",
      (t_init, t_d1, t_d2) == (0x6F2522A0, 0x6F2521A0, 0x6F04DE90)
      and s_cdsh.endswith("CDataStore.h"))

L8A, _c8a, E8A = dump_print(0x6F2522A0, "FUN_6f2522a0（CDataStoreCache<1460>::InternalInitialize）")
T8A = body_txt(L8A)
check("G8.FUN_6f2522a0 24B/9 条 ret 0xc（*out_buf=this+0x18 内联缓存首址；*out_cap=0x5b4=1460）",
      E8A - 0x6F2522A0 == 24 and len(L8A) == 9
      and T8A == [
          "push ebp", "mov ebp, esp", "mov eax, dword ptr [ebp + 8]", "add ecx, 0x18",
          "mov dword ptr [eax], ecx", "mov eax, dword ptr [ebp + 0x10]",
          "mov dword ptr [eax], 0x5b4", "pop ebp", "ret 0xc",
      ])

L8B, _c8b, E8B = dump_print(0x6F2521A0, "FUN_6f2521a0（CDataStoreCache<1460>::InternalDestroy）")
T8B = body_txt(L8B)
check("G8.FUN_6f2521a0 58B/21 条 ret 0xc（*p_buf!=this+0x18 ∧ *p_buf!=0 → Storm!#403(CDataStore.h:0x10a)；"
      "置 *p_buf=0, *p_cap=0；不写 *p_pos）",
      E8B - 0x6F2521A0 == 58 and len(L8B) == 21 and "lea eax, [ecx + 0x18]" in T8B
      and "cmp edx, eax" in T8B and "push 0x10a" in T8B and "push 0x6f952c38" in T8B
      and "call 0x6f1205ce" in T8B and "mov dword ptr [esi], 0" in T8B and "mov dword ptr [eax], 0" in T8B
      and not any("[ebp + 0xc]" in t for t in T8B))

L8C, _c8c, E8C = dump_print(0x6F04DE90, "FUN_6f04de90（CDataStore::InternalDestroy）")
T8C = body_txt(L8C)
check("G8.FUN_6f04de90 67B/24 条 ret 0xc（*p_cap!=0 ∧ *p_buf!=0 → Storm!#403(CDataStore.h:0x10a)；"
      "全清 *p_buf=0, *p_pos=0, *p_cap=0；与两段析构无二次释放设计闭环）",
      E8C - 0x6F04DE90 == 67 and len(L8C) == 24 and "cmp dword ptr [esi], 0" in T8C
      and "push 0x10a" in T8C and "push 0x6f952c38" in T8C and "call 0x6f1205ce" in T8C
      and "mov eax, dword ptr [ebp + 0xc]" in T8C and "mov dword ptr [edi], 0" in T8C
      and "mov dword ptr [eax], 0" in T8C and "mov dword ptr [esi], 0" in T8C)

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
