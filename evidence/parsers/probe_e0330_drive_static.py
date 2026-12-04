# -*- coding: utf-8 -*-
"""
probe_e0330_drive_static.py — E-0330 增补二（AIDRIVE-EV）纯零桥静态探针：
闭合 AI-DRIVE-W（R82）登记的驱动路径证据空洞 G1–G11 与余量 G10：
  - S0: 二进制身份（War3.exe / Game.dll SHA-256 与 .text 区间）
  - S1 (G1): CAiThread::Run@0x6f890960 返回码分叉（2/3/他）与无槽释放静态负证
  - S2 (G2): CAiThread::ScheduleTimer@0x6f892360 → CAgentTimer::Start@0x6f0437e0 →
             StartCore@0x6f0430d0（Timer Family 1 + 120s 分块 + 0.0001f 下界）→
             OnExpire@0x6f043b70 → CAiThread::OnTimer@0x6f8924a0 (vt+0x0c)
  - S3 (G3): 0x6f8a1ac0 → jmp 0x6f8953d0（CAiPlayer 延迟订单链表 +0x2dc；与线程无关）
  - S4 (G4/G11): 全 .text + 非 .text 节双通道扫描 [0x6fbf1854] 写站与 Q2.3 勘误核实
  - S5 (G5): CAiPlayer::StartThread@0x6f89dc10 6 槽门、VM 派生 0x6f7e2f40/0x6f7eccb0、
             CAiThread::Init@0x6f891030 同步直调 Run
  - S6 (G6): FUN_6f7e2fa0 → FUN_6f7f2b40 五参结构、无 <init>、续跑条件与退栈清理
  - S7 (G7): Sleep@0x6f894ff0 → 0x6f8a1400 → 0x6f7e3b90 / FloatStat::Set、解释器 0x15
             臂（+0x34→3 / +0x3c→4 / +0x20 先推进）与续跑体 FUN_6f7f1970
  - S8 (G8): FUN_6f7e2f60 四参（p2=run_init / p3=resume_if_pc）与 FUN_6f7f2940
  - S9 (G9): CAiPlayer::EvalHeroSkill@0x6f89db40 → CAiThread::EvalHeroSkill@0x6f892030
             与外层调用方 0x6f88e230（临时 VM 创建/销毁、cur_hero 置清序）
  - S10 (G10): 124 名 AI 专属 native 的 [0x6fbf1854]==0 空上下文全表静态三分

用法：
  python -I evidence/parsers/probe_e0330_drive_static.py            # 输出到 stdout
  python -I evidence/parsers/probe_e0330_drive_static.py --write    # 自检全过写摘要，有败即拒写
  python -I evidence/parsers/probe_e0330_drive_static.py --check    # 与在档摘要逐字节对拍
"""
import argparse
import hashlib
import io
import os
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import capstone  # noqa: E402
from zero_disasm_cs import sections, va2off  # noqa: E402

WAR3_EXE = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
GAME_DLL = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_OUT = os.path.join(REPO, "evidence", "summaries", "e0330-drive-static.txt")

EXPECTED_WAR3_SHA256 = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
EXPECTED_GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

G_CUR_AI_THREAD = 0x6FBF1854
TRUE_AI_REG = 0x6F892DC0
JASS_REGISTER_NATIVE = 0x6F7E3710


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while True:
            b = f.read(1 << 20)
            if not b:
                break
            h.update(b)
    return h.hexdigest()


class PE:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.base, self.secs = sections(self.data)
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        tsec = [s for s in self.secs if s[0] == ".text"][0]
        self.tva, self.traw, self.tsz = tsec[1], tsec[3], tsec[4]
        self.tbytes = self.data[self.traw : self.traw + self.tsz]

    def off(self, va):
        return va2off(self.secs, va)

    def r32(self, va):
        return struct.unpack_from("<I", self.data, self.off(va))[0]

    def rf(self, va):
        return struct.unpack_from("<f", self.data, self.off(va))[0]

    def cstr(self, va, n=128):
        o = self.off(va)
        return self.data[o : o + n].split(b"\0", 1)[0].decode("ascii", "replace")

    def dis(self, va, maxbytes=0x400, stop_cc=True):
        o = self.off(va)
        chunk = self.data[o : o + maxbytes]
        out = []
        for ins in self.md.disasm(chunk, va):
            out.append(ins)
            if stop_cc and ins.mnemonic in ("ret", "jmp") and not ins.op_str.startswith("dword"):
                nxt = (ins.address + ins.size) - va
                if nxt < len(chunk) and chunk[nxt] == 0xCC:
                    break
        return out

    def find_e8_e9(self, target_va):
        hits = []
        for op, kind in ((0xE8, "call"), (0xE9, "jmp")):
            pos = 0
            while True:
                idx = self.tbytes.find(bytes([op]), pos)
                if idx < 0 or idx + 5 > len(self.tbytes):
                    break
                rel = struct.unpack_from("<i", self.tbytes, idx + 1)[0]
                sva = self.tva + idx
                if (sva + 5 + rel) & 0xFFFFFFFF == target_va:
                    hits.append((sva, kind))
                pos = idx + 1
        hits.sort()
        return hits

    def find_imm32_all_sections(self, val):
        pat = struct.pack("<I", val)
        out = []
        for name, sva, _vsz, raw, rsz in self.secs:
            sb = self.data[raw : raw + rsz]
            p = 0
            while True:
                i = sb.find(pat, p)
                if i < 0:
                    break
                out.append((name, sva + i))
                p = i + 1
        return out

    def find_fn_start(self, va):
        off = va - self.tva
        start = max(0, off - 0x2000)
        i = off
        while i > start:
            if self.tbytes[i - 1] == 0xCC and self.tbytes[i] != 0xCC:
                chunk = self.tbytes[i : off + 16]
                for ins in self.md.disasm(chunk, self.tva + i):
                    if ins.address <= va < ins.address + ins.size:
                        return self.tva + i
                    if ins.address > va:
                        break
            i -= 1
        return None


def has_insn(insns, mnem, op_sub):
    return any(x.mnemonic == mnem and op_sub in x.op_str for x in insns)


def at_insn(insns, va, mnem, op_exact):
    return any(x.address == va and x.mnemonic == mnem and x.op_str == op_exact for x in insns)


def run_probe():
    buf = io.StringIO()
    passed = 0
    failed = 0

    def p(line=""):
        buf.write(line + "\n")

    def chk(tag, cond, detail):
        nonlocal passed, failed
        if cond:
            passed += 1
            p(f"[PASS] {tag}: {detail}")
        else:
            failed += 1
            p(f"[FAIL] {tag}: {detail}")

    p("# E-0330 增补二（AIDRIVE-EV）驱动路径空洞 G1–G11＋G10 零桥静态证据探针")
    w_sha = sha256_file(WAR3_EXE)
    g_sha = sha256_file(GAME_DLL)
    p(f"War3.exe sha256 = {w_sha}")
    p(f"Game.dll sha256 = {g_sha}")
    pe = PE(GAME_DLL)
    chk("S0.1", w_sha == EXPECTED_WAR3_SHA256, "War3.exe SHA-256 匹配基准")
    chk("S0.2", g_sha == EXPECTED_GAME_SHA256, "Game.dll SHA-256 匹配基准")
    chk("S0.3", pe.base == 0x6F000000 and pe.tva == 0x6F001000 and pe.tsz == 9752576,
        f"ImageBase=0x{pe.base:08x}, .text=0x{pe.tva:08x}..0x{pe.tva+pe.tsz:08x} ({pe.tsz} B)")

    # ===== S1 (G1): CAiThread::Run @ 0x6f890960 =====
    p("\n## S1 (G1): CAiThread::Run@0x6f890960 返回码分叉与无销毁/无清槽负证")
    run_ins = pe.dis(0x6F890960, 0x180)
    chk("S1.1", run_ins[0].address == 0x6F890960 and run_ins[-1].address == 0x6F890A70 and run_ins[-1].mnemonic == "ret",
        f"CAiThread::Run 完整体界 0x6f890960..0x{run_ins[-1].address:08x} ({len(run_ins)} 条指令)")
    chk("S1.2", at_insn(run_ins, 0x6F89098A, "mov", "esi, dword ptr [0x6fbf1854]")
        and at_insn(run_ins, 0x6F890993, "mov", "dword ptr [0x6fbf1854], ebx")
        and at_insn(run_ins, 0x6F890A53, "mov", "dword ptr [0x6fbf1854], esi"),
        "Run 真实机器码保存/切换/复原 [0x6fbf1854]（0x6f89098a / 0x6f890993 / 0x6f890a53）")
    chk("S1.3", at_insn(run_ins, 0x6F8909B7, "mov", "eax, dword ptr [eax + 0x29c]")
        and at_insn(run_ins, 0x6F8909E0, "mov", "dword ptr [eax + 0x29c], ecx")
        and at_insn(run_ins, 0x6F890A59, "mov", "dword ptr [eax + 0x29c], ecx"),
        "Run 保存/切换/复原 [CAiPlayer+0x29c]（cur_thread_idx ← [CAiThread+0x40]）")
    chk("S1.4", at_insn(run_ins, 0x6F8909E6, "mov", "edx, dword ptr [ebx + 0x3c]")
        and at_insn(run_ins, 0x6F8909FD, "call", "0x6f7e2fa0")
        and at_insn(run_ins, 0x6F890A0F, "mov", "edx, 0x6f96fbe0")
        and at_insn(run_ins, 0x6F890A14, "call", "0x6f7e2f60")
        and pe.cstr(0x6F96FBE0) == "main",
        "code==0 调 FUN_6f7e2f60('main',0,1,1,0x493e0)；code!=0 调 FUN_6f7e2fa0(code,0,0,0x493e0,0,0)")
    chk("S1.5", at_insn(run_ins, 0x6F890A19, "sub", "eax, 2")
        and at_insn(run_ins, 0x6F890A1C, "je", "0x6f890a2d")
        and at_insn(run_ins, 0x6F890A1E, "dec", "eax")
        and at_insn(run_ins, 0x6F890A1F, "jne", "0x6f890a39")
        and at_insn(run_ins, 0x6F890A21, "mov", "eax, dword ptr [ebx + 0x28]")
        and at_insn(run_ins, 0x6F890A2D, "push", "0x6fbb81d8")
        and at_insn(run_ins, 0x6F890A34, "call", "0x6f892360"),
        "返回码分叉：eax==2→ScheduleTimer(&1.0f@0x6fbb81d8)；eax==3→ScheduleTimer(&[thread+0x28])；其余跳至 0x6f890a39 不重排")
    run_calls = [x.op_str for x in run_ins if x.mnemonic == "call"]
    chk("S1.6", run_calls == ["0x6f044150", "0x6f044150", "0x6f7e2fa0", "0x6f7e2f60", "0x6f892360", "0x6f044150"],
        f"Run 全部直调列表={run_calls}（零销毁/零清槽调用）")
    # Scan AI block 0x6f88b000..0x6f8b0000 for +0x254/+0x258 direct displacement refs
    ai_off = pe.off(0x6F88B000)
    ai_chunk = pe.data[ai_off : ai_off + 0x25000]
    disp254_sites = []
    pos = 0
    pat254 = struct.pack("<I", 0x254)
    while True:
        idx = ai_chunk.find(pat254, pos)
        if idx < 0:
            break
        hva = 0x6F88B000 + idx
        for back in range(1, 7):
            il = list(pe.md.disasm(ai_chunk[idx - back : idx + 10], hva - back))
            if il and il[0].address <= hva < il[0].address + il[0].size and "0x254" in il[0].op_str:
                disp254_sites.append(il[0].address)
                break
        pos = idx + 1
    chk("S1.7", disp254_sites == [0x6F899514, 0x6F89DB4C, 0x6F89DC42, 0x6F89DD60, 0x6F89DD7B],
        f"AI 块 +0x254 全部直接引用={[hex(x) for x in disp254_sites]}（仅存档/EvalHeroSkill/StartThread；无返回码清槽站）")

    # ===== S2 (G2): ScheduleTimer & CAgentTimer → Timer Family 1 → OnTimer =====
    p("\n## S2 (G2): CAiThread::ScheduleTimer@0x6f892360 → CAgentTimer → Timer Family 1 → OnTimer")
    sched_ins = pe.dis(0x6F892360, 0x40)
    chk("S2.1", at_insn(sched_ins, 0x6F892363, "push", "0")
        and at_insn(sched_ins, 0x6F892365, "push", "0")
        and at_insn(sched_ins, 0x6F892367, "push", "ecx")
        and at_insn(sched_ins, 0x6F892368, "push", "0xd01bf")
        and at_insn(sched_ins, 0x6F89236D, "push", "dword ptr [ebp + 8]")
        and at_insn(sched_ins, 0x6F892370, "add", "ecx, 0x44")
        and at_insn(sched_ins, 0x6F892373, "call", "0x6f0437e0")
        and at_insn(sched_ins, 0x6F892379, "ret", "4"),
        "ScheduleTimer(dur_ptr) = CAgentTimer::Start@0x6f0437e0(this+0x44, dur_ptr, 0xd01bf, this, periodic=0, clock=0), ret 4")
    ctor_ins = pe.dis(0x6F88B930, 0x100)
    chk("S2.2", at_insn(ctor_ins, 0x6F88B98E, "mov", "dword ptr [edi], 0x6fa6a42c")
        and at_insn(ctor_ins, 0x6F88B994, "mov", "dword ptr [edi + 0x24], 0x6f96fd80")
        and at_insn(ctor_ins, 0x6F88B9F7, "mov", "dword ptr [edi + 0x44], 0x6f952aa0"),
        "CAiThread::ctor@0x6f88b930 装三张虚表：CAiThread=0x6fa6a42c、FloatStat(+0x24)=0x6f96fd80、CAgentTimer(+0x44)=0x6f952aa0")
    chk("S2.3", pe.r32(0x6F952AA0 + 0x08) == 0x6F0430D0
        and pe.r32(0x6F952AA0 + 0x0C) == 0x6F043B70
        and pe.r32(0x6FA6A42C + 0x0C) == 0x6F8924A0
        and pe.r32(0x6F96FD80) == 0x6F2298F0,
        "虚槽闭环：CAgentTimer vt+8=0x6f0430d0(StartCore)、vt+0xc=0x6f043b70(OnExpire)；CAiThread vt+0xc=0x6f8924a0(OnTimer)；FloatStat vt+0=0x6f2298f0")
    tstart_ins = pe.dis(0x6F0437E0, 0x100)
    tcore_ins = pe.dis(0x6F0430D0, 0x1C0)
    texp_ins = pe.dis(0x6F043B70, 0x1E0)
    crt120_ins = pe.dis(0x6F002120, 0x20)
    chk("S2.4", has_insn(tstart_ins, "call", "dword ptr [eax + 8]")
        and at_insn(tcore_ins, 0x6F043107, "mov", "eax, dword ptr [esi + 0x40]")
        and at_insn(tcore_ins, 0x6F043102, "mov", "eax, dword ptr [esi + 0x44]")
        and at_insn(crt120_ins, 0x6F002120, "mov", "edx, 0x78")
        and at_insn(crt120_ins, 0x6F002125, "mov", "ecx, 0x6fbb8324")
        and pe.r32(0x6FB59394) == 0x38D1B717,
        "StartCore clock==0→Timer Family 1([mgr+0x40])；120s 分块 [0x6fbb8324](CRT 0x6f002120=0x78)；下界 [0x6fb59394]=0x38d1b717(0.0001f)")
    chk("S2.5", at_insn(texp_ins, 0x6F043C20, "mov", "dword ptr [0x6fb59828], eax")
        and at_insn(texp_ins, 0x6F043C25, "mov", "dword ptr [0x6fb59830], edi")
        and at_insn(texp_ins, 0x6F043CD0, "push", "0x6fb59820")
        and at_insn(texp_ins, 0x6F043CD5, "call", "dword ptr [eax + 0xc]"),
        "OnExpire@0x6f043b70 填事件体 0x6fb59820(+8=id,+0x10=timer) 并直调目标 [target+0]->vt+0xc (=CAiThread::OnTimer)")

    # ===== S3 (G3): 0x6f8a1ac0 -> 0x6f8953d0 =====
    p("\n## S3 (G3): 0x6f8a1ac0 → 0x6f8953d0 为 CAiPlayer 延迟订单队列，与 CAiThread 无关")
    thunk_ins = pe.dis(0x6F8A1AC0, 0x10)
    c_1ac0 = pe.find_e8_e9(0x6F8A1AC0)
    c_53d0 = pe.find_e8_e9(0x6F8953D0)
    p53d0_ins = pe.dis(0x6F8953D0, 0x260)
    chk("S3.1", len(thunk_ins) >= 1 and thunk_ins[0].mnemonic == "jmp" and thunk_ins[0].op_str == "0x6f8953d0"
        and c_1ac0 == [(0x6F89DFF3, "call")] and c_53d0 == [(0x6F8A1AC0, "jmp")],
        f"0x6f8a1ac0 == jmp 0x6f8953d0；唯一调用站 0x6f89dff3 (CAiPlayer::OnEvent case 0xd01bf)")
    chk("S3.2", at_insn(p53d0_ins, 0x6F8953F8, "mov", "eax, dword ptr [ecx + 0x2dc]")
        and has_insn(p53d0_ins, "call", "0x6f6526a0")
        and has_insn(p53d0_ins, "call", "0x6f67e640")
        and has_insn(p53d0_ins, "call", "0x6f662bf0")
        and not any(k in f"{x.mnemonic} {x.op_str}" for x in p53d0_ins
                    for k in ("0x6f8924a0", "0x6f890960", "0x6fbf1854", "0x254")),
        "0x6f8953d0 遍历 [CAiPlayer+0x2dc] 延迟单位指令队列（0x6f6526a0/0x6f67e640/0x6f662bf0），零引用 CAiThread/OnTimer/Run/+0x254")
    p39d0_ins = pe.dis(0x6F893C2A, 0x40, stop_cc=False)
    chk("S3.3", at_insn(p39d0_ins, 0x6F893C34, "lea", "ecx, [ebx + 0x6c]")
        and at_insn(p39d0_ins, 0x6F893C41, "push", "0xd01bf")
        and at_insn(p39d0_ins, 0x6F893C46, "push", "0x6fb59398")
        and at_insn(p39d0_ins, 0x6F893C4E, "call", "0x6f043700")
        and pe.r32(0x6FB59398) == 0x3A83126F,
        "CAiPlayer 自身 0xd01bf 定时器在 0x6f8939d0@0x6f893c41 挂 [CAiPlayer+0x6c]（0.001f@0x6fb59398，0x6f043700），独立于线程定时器")

    # ===== S4 (G4 & G11): Two-channel exhaustive [0x6fbf1854] write-site closure =====
    p("\n## S4 (G4/G11): [0x6fbf1854] 全镜像双通道扫描与 e0330.md Q2.3 勘误核实")
    all_sec_hits = pe.find_imm32_all_sections(G_CUR_AI_THREAD)
    text_hits = [va for sec, va in all_sec_hits if sec == ".text"]
    non_text_hits = [(sec, va) for sec, va in all_sec_hits if sec != ".text"]
    writes, reads, others = [], [], []
    for hva in text_hits:
        fn_va = pe.find_fn_start(hva)
        ins_found = None
        if fn_va is not None:
            o = fn_va - pe.tva
            for ins in pe.md.disasm(pe.tbytes[o : (hva - pe.tva) + 32], fn_va):
                if ins.address <= hva < ins.address + ins.size:
                    ins_found = ins
                    break
                if ins.address > hva:
                    break
        if ins_found is None:
            for back in range(1, 8):
                o = (hva - back) - pe.tva
                il = list(pe.md.disasm(pe.tbytes[o : o + 16], hva - back))
                if il and il[0].address + il[0].size >= hva + 4 and f"0x{G_CUR_AI_THREAD:x}" in il[0].op_str:
                    ins_found = il[0]
                    break
        assert ins_found is not None
        parts = [x.strip() for x in ins_found.op_str.split(",")]
        if ins_found.mnemonic in ("mov", "xchg", "add", "sub", "or", "and", "xor", "inc", "dec") and f"[0x{G_CUR_AI_THREAD:x}]" in parts[0]:
            writes.append((ins_found.address, fn_va, f"{ins_found.mnemonic} {ins_found.op_str}"))
        elif f"[0x{G_CUR_AI_THREAD:x}]" in ins_found.op_str:
            reads.append((ins_found.address, fn_va))
        else:
            others.append((ins_found.address, fn_va, f"{ins_found.mnemonic} {ins_found.op_str}"))
    want_writes = [
        (0x6F88C18D, 0x6F88C180),
        (0x6F88C4C2, 0x6F88C4C0),
        (0x6F890993, 0x6F890960),
        (0x6F890A53, 0x6F890960),
        (0x6F892063, 0x6F892030),
        (0x6F8920DD, 0x6F892030),
    ]
    chk("S4.1", len(text_hits) == 123 and [(w[0], w[1]) for w in writes] == want_writes and len(reads) == 117 and len(others) == 0,
        f"通道一（全 .text 4B+Capstone）：123 处引用 = 6 写站（{[hex(w[0])+'@'+hex(w[1]) for w in writes]}）+ 117 读站 + 0 取址/他引")
    c_c180 = pe.find_e8_e9(0x6F88C180)
    c_c4c0 = pe.find_e8_e9(0x6F88C4C0)
    chk("S4.2", non_text_hits == [] and c_c180 == [] and c_c4c0 == [(0x6F940BC3, "jmp"), (0x6F940D33, "jmp")],
        f"通道二（全非 .text 节指针=0 + RAII 助手调用站：ctor=0 内联，dtor 0x6f88c4c0 仅两处 SEH 展开 0x6f940bc3/0x6f940d33）")
    # Also check adjacent BSS slots 0x6fbf183c ('AIgp') and 0x6fbf1868 ('AI-1') are disjoint
    chk("S4.3", at_insn(pe.dis(0x6F892D40, 0x10), 0x6F892D40, "push", "0x6fbf183c")
        and at_insn(pe.dis(0x6F89E900, 0x10), 0x6F89E900, "push", "0x6fbf1868")
        and len(pe.find_imm32_all_sections(0x6FBF1850)) == 0,
        "相邻 BSS 界隔离：0x6fbf1850 零引用，0x6fbf183c='AIgp' RTTI、0x6fbf1868='AI-1' RTTI，0x6fbf1854 为独立全局指针（G11：Q2.3 陈述为真，伪码系死存储优化省略）")

    # ===== S5 (G5): StartThread & CAiThread::Init =====
    p("\n## S5 (G5): CAiPlayer::StartThread@0x6f89dc10、VM 派生与 CAiThread::Init 同步首跑")
    st_ins = pe.dis(0x6F89DC10, 0x200)
    init_ins = pe.dis(0x6F891030, 0xA0)
    clone_ins = pe.dis(0x6F7ECCB0, 0x180)
    run_callers = pe.find_e8_e9(0x6F890960)
    chk("S5.1", at_insn(st_ins, 0x6F89DC61, "cmp", "ebx, 6")
        and at_insn(st_ins, 0x6F89DC66, "jmp", "0x6f89ddb6")
        and at_insn(st_ins, 0x6F89DD91, "call", "0x6f7e2f40")
        and at_insn(st_ins, 0x6F89DD9B, "call", "0x6f891030")
        and at_insn(st_ins, 0x6F89DDD1, "ret", "4"),
        "StartThread(code)：ebx==6 直跳 0x6f89ddb6 尾返回（零分配/零调用/零副作用）；空槽则派生 VM 0x6f7e2f40 并调 0x6f891030")
    chk("S5.2", at_insn(init_ins, 0x6F89103C, "mov", "dword ptr [esi + 0x40], eax")
        and at_insn(init_ins, 0x6F891084, "mov", "dword ptr [esi + 0x38], eax")
        and at_insn(init_ins, 0x6F89108A, "mov", "dword ptr [esi + 0x3c], eax")
        and at_insn(init_ins, 0x6F891091, "push", "0x6fbb81d4")
        and at_insn(init_ins, 0x6F8910A1, "call", "0x6f1c96b0")
        and at_insn(init_ins, 0x6F8910A8, "call", "0x6f890960")
        and at_insn(init_ins, 0x6F8910AF, "ret", "0x10"),
        "CAiThread::Init@0x6f891030 写槽号/player/vm/code、清 [+0x28]=0.0f、装句柄回调 0x6f1c96b0，末尾同步直调 Run@0x6f890960")
    chk("S5.3", run_callers == [(0x6F8910A8, "call"), (0x6F8924F9, "call")],
        f"CAiThread::Run 全 .text 唯二调用站={[hex(a) for a, _ in run_callers]}（Init 同步首跑 + OnTimer 定时续跑）")
    chk("S5.4", at_insn(clone_ins, 0x6F7ECCE4, "push", "0x28a8")
        and at_insn(clone_ins, 0x6F7ECCFF, "push", "0")
        and at_insn(clone_ins, 0x6F7ECD09, "call", "0x6f7dab50")
        and at_insn(clone_ins, 0x6F7ECD1A, "mov", "dword ptr [ecx + 0x285c], eax")
        and at_insn(clone_ins, 0x6F7ECDE8, "inc", "dword ptr [esi + 0x1c]"),
        "0x6f7eccb0 派生 0x28a8B 子 JassInstance（独立 pc/槽/帧栈，共享父 +0x2858 代码/+0x285c 全局表/+0x2880..+0x28a4，父 +0x1c++）")

    # ===== S6 (G6): FUN_6f7e2fa0 -> FUN_6f7f2b40 =====
    p("\n## S6 (G6): FUN_6f7e2fa0 五参含义、无 <init> 与续跑条件")
    f2fa0_ins = pe.dis(0x6F7E2FA0, 0x50)
    f2b40_ins = pe.dis(0x6F7F2B40, 0x360)
    chk("S6.1", at_insn(f2fa0_ins, 0x6F7E2FA7, "call", "0x6f7e0400")
        and at_insn(f2fa0_ins, 0x6F7E2FB1, "call", "0x6f7eda50")
        and at_insn(f2fa0_ins, 0x6F7E2FC8, "call", "0x6f7f2b40")
        and at_insn(f2fa0_ins, 0x6F7E2FD0, "ret", "0x14"),
        "FUN_6f7e2fa0(ecx=vm_id, edx=code, p1..p5)：解 inst/entry_pc 后转发 FUN_6f7f2b40(entry_pc, p1..p5), ret 0x14")
    chk("S6.2", at_insn(f2b40_ins, 0x6F7F2B8E, "mov", "eax, dword ptr [edi + 0x20]")
        and at_insn(f2b40_ins, 0x6F7F2B95, "cmp", "dword ptr [ebp + 0x1c], 0")
        and at_insn(f2b40_ins, 0x6F7F2B9B, "push", "dword ptr [ebp + 0x18]")
        and at_insn(f2b40_ins, 0x6F7F2B9E, "push", "dword ptr [ebp + 0x14]")
        and at_insn(f2b40_ins, 0x6F7F2BA1, "push", "dword ptr [ebp + 0x10]")
        and at_insn(f2b40_ins, 0x6F7F2C3C, "mov", "esi, dword ptr [ebp + 0xc]")
        and at_insn(f2b40_ins, 0x6F7F2D83, "mov", "dword ptr [edx + 0xb8], 1"),
        "FUN_6f7f2b40 五参：p1=实参数组(+0xc), p2=out_ret(+0x10), p3=op_limit(+0x14), p4=未用(+0x18), p5=force_fresh(+0x1c)；续跑条件=[inst+0x20]!=0 && p5==0")
    chk("S6.3", not any("0x2880" in x.op_str for x in f2b40_ins)
        and at_insn(f2b40_ins, 0x6F7F2DED, "cmp", "ebx, 3")
        and at_insn(f2b40_ins, 0x6F7F2DF2, "cmp", "ebx, 4")
        and at_insn(f2b40_ins, 0x6F7F2DF7, "cmp", "ebx, 2")
        and at_insn(f2b40_ins, 0x6F7F2DFC, "mov", "dword ptr [edi + 0x20], eax"),
        "FUN_6f7f2b40 零引用 +0x2880（永不跑 <init>）；ret∈{2,3,4} 保 [inst+0x20] 与双帧，其余恢复 [inst+0x20] 并弹双帧")

    # ===== S7 (G7): Sleep native, 0x6f8a1400, 0x6f7e3b90, 0x15 arm, FUN_6f7f1970 =====
    p("\n## S7 (G7): Sleep 挂起链、解释器 0x15 臂与续跑体 FUN_6f7f1970")
    slp_wrap = pe.dis(0x6F894FF0, 0x50)
    slp_work = pe.dis(0x6F8A1400, 0x70)
    f3b90 = pe.dis(0x6F7E3B90, 0x50)
    f1970 = pe.dis(0x6F7F1970, 0x20)
    interp = pe.dis(0x6F7F1A20, 0xEE0, stop_cc=False)
    chk("S7.1", at_insn(slp_wrap, 0x6F894FF3, "mov", "eax, dword ptr [0x6fbf1854]")
        and at_insn(slp_wrap, 0x6F894FF8, "test", "eax, eax")
        and at_insn(slp_wrap, 0x6F895021, "call", "0x6f8a1400"),
        "Sleep@0x6f894ff0 先判 [0x6fbf1854]!=0（空则早退），解 CAiPlayer 后调 0x6f8a1400")
    chk("S7.2", at_insn(slp_work, 0x6F8A1406, "xor", "edx, edx")
        and at_insn(slp_work, 0x6F8A1408, "mov", "ecx, 0x6fbb81d4")
        and at_insn(slp_work, 0x6F8A140D, "call", "0x6f7e3b90")
        and at_insn(slp_work, 0x6F8A1412, "mov", "eax, dword ptr [esi + 0x29c]")
        and at_insn(slp_work, 0x6F8A141B, "lea", "eax, [eax + 0x95]")
        and at_insn(slp_work, 0x6F8A144B, "lea", "ecx, [eax + 0x24]")
        and at_insn(slp_work, 0x6F8A1450, "call", "dword ptr [eax]"),
        "0x6f8a1400 先调 0x6f7e3b90(&0.0f, 0) 置挂起帧，再按 [ai+0x29c] 取线程调 FloatStat::Set(thread+0x24, dur_ptr, 1) 写 [thread+0x28]")
    chk("S7.3", at_insn(f3b90, 0x6F7E3B97, "mov", "ecx, 5")
        and at_insn(f3b90, 0x6F7E3BAB, "mov", "dword ptr [esi + 0x34], 1")
        and at_insn(f3b90, 0x6F7E3BB5, "mov", "dword ptr [esi + 0x38], ebx")
        and at_insn(f3b90, 0x6F7E3BB8, "mov", "dword ptr [esi + 0x40], eax"),
        "0x6f7e3b90 写 TLS 槽 5 栈顶 JassInstance 三字段：+0x34=1, +0x38=waitObj(0), +0x40=*durPtr(0.0f)")
    chk("S7.4", pe.r32(0x6F7F2890 + (0x15 - 2) * 4) == 0x6F7F2058
        and at_insn(interp, 0x6F7F1A63, "mov", "dword ptr [ebx + 0x34], 0")
        and at_insn(interp, 0x6F7F1A71, "mov", "dword ptr [ebx + 0x3c], 0")
        and at_insn(interp, 0x6F7F1A94, "mov", "dword ptr [ebx + 0x20], eax")
        and at_insn(interp, 0x6F7F2087, "cmp", "dword ptr [ebx + 0x34], 0")
        and at_insn(interp, 0x6F7F208B, "jne", "0x6f7f2827")
        and at_insn(interp, 0x6F7F2091, "cmp", "dword ptr [ebx + 0x3c], 0")
        and at_insn(interp, 0x6F7F20A0, "mov", "eax, 4")
        and at_insn(interp, 0x6F7F282C, "mov", "eax, 3"),
        "解释器 0x6f7f1a20：入口清 +0x34/+0x38/+0x3c；取指先推 +0x20+=8；0x15 臂 native 后检 +0x34!=0→返 3、+0x3c!=0→返 4，保留下一条 pc")
    chk("S7.5", at_insn(f1970, 0x6F7F1972, "push", "0x493e0")
        and at_insn(f1970, 0x6F7F1979, "push", "dword ptr [ecx + 0x20]")
        and at_insn(f1970, 0x6F7F197C, "call", "0x6f7f1a20")
        and not any("[ebp + 0x14]" in x.op_str for x in interp),
        "FUN_6f7f1970 硬编码 op_limit=0x493e0(300000) 从 [inst+0x20] 续跑 0x6f7f1a20；且 0x6f7f1a20 零引用第 4 参 [ebp+0x14]")

    # ===== S8 (G8): FUN_6f7e2f60 & FUN_6f7f2940 =====
    p("\n## S8 (G8): FUN_6f7e2f60 第 2 参=run_init 与有 pc 时续跑优先")
    f2f60 = pe.dis(0x6F7E2F60, 0x50)
    f2940 = pe.dis(0x6F7F2940, 0x220)
    chk("S8.1", at_insn(f2f60, 0x6F7E2F6B, "cmp", "dword ptr [ebp + 0x10], 0")
        and at_insn(f2f60, 0x6F7E2F71, "cmp", "dword ptr [eax + 0x20], 0")
        and at_insn(f2f60, 0x6F7E2F79, "call", "0x6f7f1970")
        and at_insn(f2f60, 0x6F7E2F8A, "push", "dword ptr [ebp + 0xc]")
        and at_insn(f2f60, 0x6F7E2F91, "call", "0x6f7f2940")
        and at_insn(f2f60, 0x6F7E2F98, "ret", "0x10"),
        "FUN_6f7e2f60(p1=out_ret, p2=run_init, p3=resume_if_pc, p4=op_limit)：p3!=0 && [inst+0x20]!=0 优先走 FUN_6f7f1970")
    chk("S8.2", at_insn(f2940, 0x6F7F295F, "mov", "eax, 5")
        and at_insn(f2940, 0x6F7F296B, "cmp", "dword ptr [ebp + 0x10], 0")
        and at_insn(f2940, 0x6F7F2977, "mov", "eax, dword ptr [edi + 0x2880]")
        and at_insn(f2940, 0x6F7F2A19, "push", "0x493e0")
        and at_insn(f2940, 0x6F7F2A2A, "call", "0x6f7f1a20")
        and at_insn(f2940, 0x6F7F2B27, "call", "0x6f7f1a20"),
        "FUN_6f7f2940 确认第 2 栈参(ebp+0x10)=run_init（非 0 遍历 +0x2880 跑各 <init>，预算各 300000；名失配返 5）")

    # ===== S9 (G9): EvalHeroSkill =====
    p("\n## S9 (G9): CAiPlayer::EvalHeroSkill@0x6f89db40 → CAiThread::EvalHeroSkill@0x6f892030")
    eh_p = pe.dis(0x6F89DB40, 0x50)
    eh_t = pe.dis(0x6F892030, 0x100)
    eh_outer = pe.dis(0x6F88E230, 0xA0)
    chk("S9.1", pe.find_e8_e9(0x6F89DB40) == [(0x6F88E297, "call")]
        and pe.find_e8_e9(0x6F892030) == [(0x6F89DB6F, "call")]
        and has_insn(eh_outer, "call", "0x6f50bd70"),
        "调用链唯一定点：0x6f88e230（英雄未用技能点循环→0x6f50bd70 学技）→ 0x6f89db40 → 0x6f892030")
    chk("S9.2", at_insn(eh_p, 0x6F89DB4C, "lea", "ecx, [esi + 0x254]")
        and at_insn(eh_p, 0x6F89DB62, "mov", "ecx, dword ptr [esi + 0x40]")
        and at_insn(eh_p, 0x6F89DB6F, "call", "0x6f892030")
        and at_insn(eh_p, 0x6F89DB79, "xor", "eax, eax"),
        "CAiPlayer::EvalHeroSkill 查 threads[0](+0x254) 与 [+0x40] hero_levels_code，任一空返 0")
    chk("S9.3", at_insn(eh_t, 0x6F892063, "mov", "dword ptr [0x6fbf1854], edi")
        and at_insn(eh_t, 0x6F89208D, "call", "0x6f8a0db0")
        and at_insn(eh_t, 0x6F892095, "call", "0x6f7e2f40")
        and at_insn(eh_t, 0x6F8920B0, "call", "0x6f7e2fa0")
        and at_insn(eh_t, 0x6F8920B7, "call", "0x6f7e3900")
        and at_insn(eh_t, 0x6F8920D1, "push", "0")
        and at_insn(eh_t, 0x6F8920D5, "call", "0x6f8a0db0")
        and at_insn(eh_t, 0x6F8920DD, "mov", "dword ptr [0x6fbf1854], esi")
        and at_insn(eh_t, 0x6F8920F4, "ret", "8"),
        "CAiThread::EvalHeroSkill 严格序：切[0x6fbf1854]→SetCurrentHero(hero)→派生临时 VM(0x6f7e2f40)→FUN_6f7e2fa0(&ret,300000)→销临时 VM(0x6f7e3900)→SetCurrentHero(0)→复原[0x6fbf1854]→返 ret")

    # ===== S10 (G10): All 124 AI-only natives null-context classification =====
    p("\n## S10 (G10): 124 名 AI 专属 native 空上下文 [0x6fbf1854]==0 静态全分类")
    reg_ins = pe.dis(TRUE_AI_REG, 0xA00, stop_cc=False)
    natives = []
    last_push, last_edx, last_ecx = [], None, None
    for ins in reg_ins:
        if ins.mnemonic == "push" and ins.op_str.startswith("0x"):
            last_push.append(int(ins.op_str, 16))
        elif ins.mnemonic == "mov" and ins.op_str.startswith("edx, 0x"):
            last_edx = int(ins.op_str.split(",")[1].strip(), 16)
        elif ins.mnemonic == "mov" and ins.op_str.startswith("ecx, 0x"):
            last_ecx = int(ins.op_str.split(",")[1].strip(), 16)
        elif ins.mnemonic == "call" and ins.op_str == f"0x{JASS_REGISTER_NATIVE:x}":
            natives.append((pe.cstr(last_edx), pe.cstr(last_push[-1]), last_ecx))
            last_push.clear()
        elif ins.mnemonic == "ret":
            break
    non_ctx, guarded_void, guarded_zero, unguarded_direct, unguarded_wrap = [], [], [], [], []
    for name, sig, va in natives:
        body = pe.dis(va, 0x100)[:40]
        r_idx, reg = None, None
        for i, ins in enumerate(body):
            if "0x6fbf1854" in ins.op_str and ins.mnemonic == "mov":
                r_idx, reg = i, ins.op_str.split(",")[0].strip()
                break
        if r_idx is None:
            if any(x.mnemonic == "call" and x.op_str == "0x6f8908e0" for x in body):
                unguarded_wrap.append((name, sig, va))
            else:
                non_ctx.append((name, sig, va))
        else:
            nxt = body[r_idx + 1 : r_idx + 3]
            if any((x.mnemonic == "test" and x.op_str == f"{reg}, {reg}")
                   or (x.mnemonic == "cmp" and x.op_str == f"{reg}, 0") for x in nxt):
                if sig.endswith(")V"):
                    guarded_void.append((name, sig, va))
                else:
                    guarded_zero.append((name, sig, va))
            else:
                unguarded_direct.append((name, sig, va))
    total_cat = len(non_ctx) + len(guarded_void) + len(guarded_zero) + len(unguarded_direct) + len(unguarded_wrap)
    chk("S10.1", len(natives) == 124 and total_cat == 124
        and len(non_ctx) == 15 and len(guarded_void) == 20 and len(guarded_zero) == 7
        and len(unguarded_direct) == 80 and len(unguarded_wrap) == 2,
        f"124 名全分类：无关上下文={len(non_ctx)}、空守卫 void={len(guarded_void)}、空守卫返 0={len(guarded_zero)}、无守卫直解引用={len(unguarded_direct)}＋包装={len(unguarded_wrap)}（共 82）")
    # Fingerprint sorted classification
    cls_lines = []
    for tag, lst in [
        ("NON_CTX", non_ctx),
        ("GUARD_VOID", guarded_void),
        ("GUARD_ZERO", guarded_zero),
        ("UNGUARD_DIRECT", unguarded_direct),
        ("UNGUARD_WRAP", unguarded_wrap),
    ]:
        for name, sig, va in sorted(lst):
            cls_lines.append(f"{tag}|{name}|0x{va:08x}|{sig}")
    cls_sha1 = hashlib.sha1("\n".join(cls_lines).encode("utf-8")).hexdigest()
    p(f"SHA1(G10_NULLCTX_CLASS_124) = {cls_sha1}")
    p(f"  NON_CTX(15): {[n for n, _, _ in sorted(non_ctx)]}")
    p(f"  GUARD_VOID(20): {[n for n, _, _ in sorted(guarded_void)]}")
    p(f"  GUARD_ZERO(7): {[n for n, _, _ in sorted(guarded_zero)]}")
    p(f"  UNGUARD_WRAP(2): {[n for n, _, _ in sorted(unguarded_wrap)]}")
    p(f"  UNGUARD_DIRECT(80): {[n for n, _, _ in sorted(unguarded_direct)]}")

    p(f"\n# SUMMARY: PASS={passed} / FAIL={failed}")
    return buf.getvalue(), passed, failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true", help="Write summary only if FAIL==0")
    ap.add_argument("--check", action="store_true", help="Verify summary matches on-disk file byte-for-byte")
    args = ap.parse_args()

    out, passed, failed = run_probe()
    out_bytes = out.encode("utf-8")
    digest = hashlib.sha256(out_bytes).hexdigest()

    if args.write:
        if failed != 0:
            sys.stderr.write(f"[REFUSE --write] self-test failed: PASS={passed}, FAIL={failed}\n")
            sys.stdout.write(out)
            sys.exit(1)
        os.makedirs(os.path.dirname(SUMMARY_OUT), exist_ok=True)
        with open(SUMMARY_OUT, "wb") as f:
            f.write(out_bytes)
        print(f"[WROTE] {SUMMARY_OUT} ({len(out_bytes)} B, PASS={passed}/FAIL={failed}, sha256={digest})")
    elif args.check:
        if failed != 0:
            sys.stderr.write(f"[FAIL --check] self-test failed: PASS={passed}, FAIL={failed}\n")
            sys.exit(1)
        disk = open(SUMMARY_OUT, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        if disk != out_bytes:
            sys.stderr.write(f"[MISMATCH --check] disk={disk_sha} fresh={digest}\n")
            sys.exit(2)
        print(f"[CHECK PASS] {SUMMARY_OUT} ({len(out_bytes)} B, PASS={passed}/FAIL={failed}, sha256={digest})")
    else:
        sys.stdout.write(out)
        if failed != 0:
            sys.exit(1)


if __name__ == "__main__":
    main()
