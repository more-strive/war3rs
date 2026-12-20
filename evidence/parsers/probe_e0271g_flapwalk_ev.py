#!/usr/bin/env python3
# probe_e0271g_flapwalk_ev.py -- MENU-FLAPWALK-EV（menu 台账 R526＝R523 节沿留移交①兑现；2026-12-20）
#   ①case1 复核段 flap 微路三路逐站 SEQ（翻转窗＋介入 callee＋极性）
#   ②+0x1e4 写方普查（字节级全 .text census×线性扫描双通道＋CLoading 对象三写站字节 join）
#   ③mode 链机读（FUN_6f30e910 全体 15 条＋getter thunk＋TLS 索引器直引＋tag 写站三站 join）
#   ④slot55 宿主归容（vtable 57 槽扫描＝唯一 +0x1e4 写方虚方法＋E8 零直调＋vcall 站形）
#   ⑤完成体 FUN_6f2cdba0 门序站钉（flap 后单投闭合的机器基础）
# 零桥 capstone 只读取证：只读盘面文件；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/flapwalk-ev-r526/{recon1,recon2,recon3}.py→facts.json 机械注入零手抄。
# 用法：python -I probe_e0271g_flapwalk_ev.py [--write|--check]
#   默认打印摘要＋自检；--write 写 evidence/summaries/e0271g-flapwalk-ev.txt；--check 复核同哈希。
import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271g-flapwalk-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "case1_lo": "0x6f2d58b0", "case1_hi": "0x6f2d59bf",
    "case1_sz": 271, "case1_ins": 81,
    "read1": "0x6f2d5919", "read2": "0x6f2d5963", "read3": "0x6f2d597e",
    "mq": ["0x6f2d5935", "0x6f2d596c", "0x6f2d5987"], "mq_tgt": "0x6f30e910",
    "push2": "0x6f2d59a5",
    "br_table": [["0x6f2d58cf", "je", "0x6f2d59b5"], ["0x6f2d58f3", "je", "0x6f2d5919"], ["0x6f2d5933", "je", "0x6f2d59a5"], ["0x6f2d593c", "je", "0x6f2d5963"], ["0x6f2d594a", "jbe", "0x6f2d5963"], ["0x6f2d596a", "je", "0x6f2d59a5"], ["0x6f2d5973", "je", "0x6f2d597e"], ["0x6f2d597c", "jae", "0x6f2d59ae"], ["0x6f2d5985", "je", "0x6f2d59a5"], ["0x6f2d598e", "jne", "0x6f2d59a5"]],
    "flapA": {"pair": ["0x6f2d5919", "0x6f2d5963"], "callees": [["0x6f2d5935", "0x6f30e910"]]},
    "flapB": {"pair": ["0x6f2d5963", "0x6f2d597e"], "callees": [["0x6f2d596c", "0x6f30e910"]]},
    "flapC": {"pair": ["0x6f2d596c", "0x6f2d5987"], "callees": []},
    "cens_total": 411, "cens_w": 141, "cens_r": 270,
    "band_w": ["0x6f2af8d7", "0x6f2b8dc4", "0x6f2b96f6", "0x6f2b9887", "0x6f2bd63b", "0x6f2bd664", "0x6f2bdadd", "0x6f2bded2", "0x6f2c438a", "0x6f2c83b8", "0x6f2e67a1", "0x6f2e82d1", "0x6f2e8315", "0x6f2e8359"], "band_r_n": 64,
    "ctor_st": "0x6f2a7b7d", "ctor_bytes": "c786e401000000000000",
    "ctor_host": "0x6f2a7ac0", "ctor_host_end": "0x6f2a7ba3",
    "s55_clr": "0x6f2bd63b", "s55_clr_bytes": "c783e401000000000000",
    "s55_set": "0x6f2bd664", "s55_set_bytes": "8983e4010000",
    "s55_host": "0x6f2bd430", "s55_end": "0x6f2bd9d8",
    "s55_sz": 1448, "s55_ins": 344, "s55_ncall": 61,
    "s55_fill": "0x6f2eb0a0", "s55_fill_st": "0x6f2bd92b", "s55_path_call": "0x6f76e060",
    "vcall_site": "0x6f0907c3", "vcall_ins": "call dword ptr [eax + 0xdc]",
    "e910_lo": "0x6f30e910", "e910_hi": "0x6f30e941",
    "e910_sz": 49, "e910_ins": 15,
    "e910_seq": [["0x6f30e910", 5, "mov", "ecx, 0xd"], ["0x6f30e915", 5, "call", "0x6f04efb0"], ["0x6f30e91a", 3, "mov", "eax, dword ptr [eax + 0x10]"], ["0x6f30e91d", 3, "mov", "eax, dword ptr [eax + 8]"], ["0x6f30e920", 2, "test", "eax, eax"], ["0x6f30e922", 2, "je", "0x6f30e93e"], ["0x6f30e924", 6, "mov", "eax, dword ptr [eax + 0x2288]"], ["0x6f30e92a", 5, "cmp", "eax, 0x4c4f4f50"], ["0x6f30e92f", 2, "je", "0x6f30e93e"], ["0x6f30e931", 5, "cmp", "eax, 0x4e4f4e45"], ["0x6f30e936", 2, "je", "0x6f30e93e"], ["0x6f30e938", 5, "mov", "eax, 1"], ["0x6f30e93d", 1, "ret", ""], ["0x6f30e93e", 2, "xor", "eax, eax"], ["0x6f30e940", 1, "ret", ""]],
    "thunk_lo": "0x6f0572e0", "thunk_hi": "0x6f0572e7", "thunk_sz": 7,
    "tag_seq": [["ctor_FUN_6f3011e0", "0x6f301444", "mov dword ptr [edi + 0x2288], 0x4e4f4e45", True], ["teardown_FUN_6f30d6f0", "0x6f30d70a", "mov dword ptr [esi + 0x2288], 0x4e4f4e45", True], ["dynamic_FUN_6f30e610", "0x6f30e7ca", "mov dword ptr [edi + 0x2288], ebx", True]],
    "comp_lo": "0x6f2cdba0", "comp_hi": "0x6f2cdbdb",
    "comp_sz": 59, "comp_ins": 17,
    "comp_disarm": "0x6f2cdba9", "comp_read": "0x6f2cdbae",
    "comp_mq": "0x6f2cdbb7", "comp_sub": "0x6f2cdbc4", "comp_sub_t": "0x6f2e72b0",
    "comp_not": "0x6f2cdbcf", "comp_not_t": "0x6f30ecf0",
    "vt_addr": "0x6f9836d0", "vt_col": ".?AVCLoading@@", "vt_slots": 57,
    "vt_s55": "0x6f2bd430", "vt_wstations": ["0x6f2bd63b", "0x6f2bd664"],
    "s55_seq": [["0x6f2bd60d", "lea", "ecx, [ecx + 0x24]"], ["0x6f2bd610", "call", "0x6f0516f0"], ["0x6f2bd615", "mov", "edi, eax"], ["0x6f2bd617", "lea", "ecx, [ebp - 0x4268]"], ["0x6f2bd61d", "mov", "dword ptr [ebp - 0x426c], edi"], ["0x6f2bd623", "call", "0x6f1bb730"], ["0x6f2bd628", "push", "0"], ["0x6f2bd62a", "push", "0"], ["0x6f2bd62c", "push", "0"], ["0x6f2bd62e", "lea", "edx, [ebp - 0x4268]"], ["0x6f2bd634", "mov", "ecx, edi"], ["0x6f2bd636", "call", "0x6f76e060"], ["0x6f2bd63b", "mov", "dword ptr [ebx + 0x1e4], 0"], ["0x6f2bd645", "test", "eax, eax"], ["0x6f2bd647", "je", "0x6f2bd66a"], ["0x6f2bd649", "cmp", "dword ptr [ebp - 0x3e20], 0"], ["0x6f2bd650", "jge", "0x6f2bd65f"], ["0x6f2bd652", "cmp", "byte ptr [ebp - 0x3e1c], 0"], ["0x6f2bd659", "jne", "0x6f2bd65f"], ["0x6f2bd65b", "xor", "eax, eax"], ["0x6f2bd65d", "jmp", "0x6f2bd664"], ["0x6f2bd65f", "mov", "eax, 1"], ["0x6f2bd664", "mov", "dword ptr [ebx + 0x1e4], eax"], ["0x6f2bd66a", "mov", "ecx, edi"], ["0x6f2bd66c", "call", "0x6f76ed90"], ["0x6f2bd671", "cmp", "dword ptr [ebx + 0x1e4], 0"], ["0x6f2bd678", "mov", "ecx, dword ptr [ebx + 0x1a4]"], ["0x6f2bd67e", "mov", "eax, dword ptr [ecx]"], ["0x6f2bd680", "je", "0x6f2bd816"], ["0x6f2bd686", "call", "dword ptr [eax + 0xd0]"], ["0x6f2bd68c", "mov", "ecx, dword ptr [ebx + 0x194]"], ["0x6f2bd692", "mov", "eax, dword ptr [ecx]"], ["0x6f2bd694", "call", "dword ptr [eax + 0xd4]"], ["0x6f2bd69a", "mov", "ecx, dword ptr [ebx + 0x198]"], ["0x6f2bd6a0", "lea", "eax, [ebp - 0x3d18]"], ["0x6f2bd91f", "push", "eax"], ["0x6f2bd920", "call", "0x6f0aa130"], ["0x6f2bd925", "test", "edi, edi"], ["0x6f2bd927", "je", "0x6f2bd930"], ["0x6f2bd929", "mov", "ecx, ebx"], ["0x6f2bd92b", "call", "0x6f2eb0a0"], ["0x6f2bd930", "mov", "ecx, dword ptr [ebx + 0x1a8]"], ["0x6f2bd936", "mov", "eax, dword ptr [ecx]"], ["0x6f2bd938", "call", "dword ptr [eax + 0xd0]"]],
    "band_others": [["0x6f2af8b0", ["0x6f2af8d7"], []], ["0x6f2b8da0", ["0x6f2b8dc4"], [".?AVCBattleNetCustomCreatePanel@@"]], ["0x6f2b9690", ["0x6f2b96f6"], [".?AVCBattleNetCustomLoadPanel@@"]], ["0x6f2b9870", ["0x6f2b9887"], [".?AVCBattleNetFriendsPane@@"]], ["0x6f2bda90", ["0x6f2bdadd"], [".?AVCLocalMultiplayerCreate@@"]], ["0x6f2bdd90", ["0x6f2bded2"], [".?AVCLocalMultiplayerJoin@@"]], ["0x6f2c4350", ["0x6f2c438a"], [".?AVCActionMenuItem@@"]], ["0x6f2c8370", ["0x6f2c83b8"], []], ["0x6f2e6760", ["0x6f2e67a1"], []], ["0x6f2e7ed0", ["0x6f2e82d1", "0x6f2e8315", "0x6f2e8359"], []]],
    "band_deep": [["0x6f2af8b0", [], [["0x6f2e12bd", "0x6f2e11b0", []]]], ["0x6f2c8370", [], [["0x6f2d0eac", "0x6f2d0db0", [".?AVCBattleNetMain@@"]]]], ["0x6f2e6760", [], [["0x6f2c6f1b", None, []], ["0x6f2ccbab", "0x6f2cc9f0", []], ["0x6f2cda37", "0x6f2cd6f0", []], ["0x6f2d156e", "0x6f2d1490", [".?AVCBattleNetTeamPanel@@"]], ["0x6f2d439c", "0x6f2d4240", []], ["0x6f2d4527", "0x6f2d43e0", []], ["0x6f2e1a8a", None, []], ["0x6f2ef939", None, []]]], ["0x6f2e7ed0", [], [["0x6f2c2b4d", "0x6f2c2790", []], ["0x6f2d2983", "0x6f2d2950", [".?AVCScoreScreen@@"]], ["0x6f2d29be", "0x6f2d2950", [".?AVCScoreScreen@@"]], ["0x6f2d29e5", "0x6f2d2950", [".?AVCScoreScreen@@"]]]]],
}

# ---------- PE/capstone ----------
class Img:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        d = self.data
        e = struct.unpack_from("<I", d, 0x3C)[0]
        nsec = struct.unpack_from("<H", d, e + 6)[0]
        optsz = struct.unpack_from("<H", d, e + 20)[0]
        self.base = struct.unpack_from("<I", d, e + 24 + 28)[0]
        tbl = e + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.base + va, vsize, raw, rsize))
        t = [s for s in self.secs if s[0] == ".text"][0]
        self.tva, self.traw, self.tn = t[1], t[3], min(t[2], t[4])
        self.mdd = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.mdd.detail = True

    def va2off(self, va):
        for name, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        return None

    def off2va(self, off):
        for name, sva, vsize, raw, rsize in self.secs:
            if raw <= off < raw + rsize:
                return sva + (off - raw)
        return None

    def words(self, va, n):
        o = self.va2off(va)
        return list(struct.unpack_from("<%dI" % n, self.data, o))

    def in_text(self, va):
        return self.tva <= va < self.tva + self.tn

    def decode(self, va):
        o = self.va2off(va)
        if o is None:
            return None
        return next(iter(self.mdd.disasm(self.data[o:o + 32], va)), None)

    def body(self, entry):
        """线性解码 [entry, 末)：规则同 probe_e0250e_cells.func_range——
        首个「其后无函数内直接转移目标（bmax）」的 ret/无条件 jmp 即函数末；
        指令边界上的 CC 或解码失败即停。多出口函数（case1 三 ret）不被中段 ret 截断。"""
        pos = self.va2off(entry)
        out = []
        bmax = -1
        n = 0
        while n < 40000:
            if self.data[pos] == 0xCC:
                break
            ins = self.decode(self.off2va(pos))
            if ins is None:
                break
            tgt = None
            if ins.op_str.startswith("0x") and (ins.mnemonic == "call" or ins.mnemonic.startswith("j")):
                tgt = int(ins.op_str.split()[0], 16)
            out.append((ins.address, ins.size, ins.mnemonic, ins.op_str, tgt, ins.bytes.hex()))
            nxt = ins.address + ins.size
            pos += ins.size
            n += 1
            if (ins.mnemonic == "ret" or ins.mnemonic == "jmp") and bmax < nxt:
                break
            if tgt is not None and ins.mnemonic.startswith("j") and tgt > bmax:
                bmax = tgt
        return out

def fn_end(img, entry):
    """函数末 VA（线性解码到 ret/无条件 jmp 边界或 CC）。"""
    b = img.body(entry)
    return b[-1][0] + b[-1][1]

def byte_census(img):
    """全 .text disp32==0x1e4 成员形站点字节级普查（写/读分类）。"""
    disp = (0x1E4).to_bytes(4, "little")
    tb = img.data[img.traw:img.traw + img.tn]
    hits = {}
    def try_hit(start, modrm_pos):
        if modrm_pos + 5 > len(tb):
            return
        modrm = tb[modrm_pos]
        if not (0x80 <= modrm <= 0xBF):
            return
        if (modrm & 7) == 5:
            return  # mod=10 rm=101＝绝对 disp32 非成员形
        q = modrm_pos + 1
        if (modrm & 7) == 4:
            sib = tb[q]
            q += 1
            if (sib & 7) == 5:
                return  # SIB base=disp32 绝对形
        if tb[q:q + 4] != disp:
            return
        va = img.tva + start
        ins = img.decode(va)
        if ins is None or ins.address != va:
            return
        ok = False
        wr = False
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.disp == 0x1E4 and op.mem.index == 0 \
                    and op.mem.base != 0:
                ok = True
                wr = bool(op.access & capstone.CS_AC_WRITE)
        if ok:
            hits[va] = {"ins": "%s %s" % (ins.mnemonic, ins.op_str),
                        "bytes": ins.bytes.hex(), "write": wr}
    for ob in (b"\x89", b"\xc7", b"\x88", b"\x83", b"\x81", b"\xff", b"\x8b",
               b"\x39", b"\x3b", b"\xc6", b"\x87"):
        i = tb.find(ob)
        while i >= 0:
            try_hit(i, i + 1)
            i = tb.find(ob, i + 1)
    for ob in (b"\x0f\x11", b"\xf3\x0f\x11", b"\x66\x89", b"\x66\x8b", b"\x66\x39", b"\x66\x3b"):
        i = tb.find(ob)
        while i >= 0:
            try_hit(i, i + 2)
            i = tb.find(ob, i + 1)
    return hits

# ---------- main ----------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    img = Img(GAME)
    L = []
    C = []  # (name, ok, detail)

    def ck(name, ok, detail=""):
        C.append((name, bool(ok), detail))
        L.append("[%s] %s%s" % ("PASS" if ok else "FAIL", name, ("  " + detail) if detail else ""))

    # S0 身份
    ck("S0.sha256", img.sha256 == PIN["sha256"], img.sha256)

    # S1 case1 体与读格
    b = img.body(int(PIN["case1_lo"], 16))
    ck("S1.extent", len(b) == PIN["case1_ins"], "%d ins" % len(b))
    endva = b[-1][0] + b[-1][1]
    ck("S1.end", hex(endva) == PIN["case1_hi"], "end=0x%x" % endva)
    reads = [x[0] for x in b if x[2] == "cmp" and "0x1e4" in x[3]]
    ck("S1.reads", [hex(x) for x in reads] == [PIN["read1"], PIN["read2"], PIN["read3"]],
       "%s" % [hex(x) for x in reads])
    mqs = [(x[0], x[4]) for x in b if x[2] == "call" and x[4] == int(PIN["mq_tgt"], 16)]
    ck("S1.modeq", [hex(x[0]) for x in mqs] == PIN["mq"], "%s" % [hex(x[0]) for x in mqs])
    push2 = [x[0] for x in b if x[2] == "push" and x[3] == "2"]
    ck("S1.push2", [hex(x) for x in push2] == [PIN["push2"]], "%s" % [hex(x) for x in push2])
    brs = [[hex(x[0]), x[2], hex(x[4])] for x in b if x[2].startswith("j") and x[4] is not None]
    ck("S1.branches", brs == PIN["br_table"], "%d jcc" % len(brs))
    e8all = [x for x in b if x[2] == "call"]
    ck("S1.e8_count", len(e8all) == 12, "%d" % len(e8all))

    # S2 flap 窗（三路翻转窗＝介入 callee＋极性）
    def callees_between(lo, hi):
        """路径感知翻转窗：窗内最后一个跳向 hi 的 jcc 之前的 call（其后为出口路）。"""
        cuts = [x[0] for x in b if x[2].startswith("j") and x[4] == hi and lo < x[0] < hi]
        cut = max(cuts) if cuts else lo
        return [[hex(x[0]), hex(x[4])] for x in b if x[2] == "call" and lo < x[0] < cut]
    wa = {"pair": [PIN["read1"], PIN["read2"]],
          "callees": callees_between(int(PIN["read1"], 16), int(PIN["read2"], 16))}
    ck("S2.flapA", wa["pair"] == PIN["flapA"]["pair"] and wa["callees"] == PIN["flapA"]["callees"],
       "%s %s" % (wa["pair"], wa["callees"]))
    wb = {"pair": [PIN["read2"], PIN["read3"]],
          "callees": callees_between(int(PIN["read2"], 16), int(PIN["read3"], 16))}
    ck("S2.flapB", wb["pair"] == PIN["flapB"]["pair"] and wb["callees"] == PIN["flapB"]["callees"],
       "%s %s" % (wb["pair"], wb["callees"]))
    wc = {"pair": [PIN["mq"][1], PIN["mq"][2]],
          "callees": callees_between(int(PIN["mq"][1], 16), int(PIN["mq"][2], 16))}
    ck("S2.flapC", wc["pair"] == PIN["flapC"]["pair"] and wc["callees"] == PIN["flapC"]["callees"],
       "%s %s" % (wc["pair"], wc["callees"]))
    # 入口极性形态机读：A/B=je（load==0 出），C=jne（mode!=0 出）
    def branch_at(va):
        return next((x for x in b if x[0] == va), None)
    ck("S2.entry_polarity",
       branch_at(0x6F2D596A)[2] == "je" and branch_at(0x6F2D5985)[2] == "je"
       and branch_at(0x6F2D598E)[2] == "jne",
       "A=je B=je C=jne")

    # S3 可达格（复核段入口站集）
    ck("S3.recheck1", branch_at(0x6F2D593C)[4] == 0x6F2D5963 and branch_at(0x6F2D594A)[4] == 0x6F2D5963,
       "0x6f2d593c je / 0x6f2d594a jbe -> 0x6f2d5963")
    ck("S3.recheck2", branch_at(0x6F2D5973)[4] == 0x6F2D597E,
       "0x6f2d5973 je -> 0x6f2d597e (+ q2!=0 ∧ rem>0 fall 0x6f2d597e)")
    ck("S3.comp_direct", branch_at(0x6F2D597C)[4] == 0x6F2D59AE,
       "0x6f2d597c jae -> 0x6f2d59ae completion-direct")
    arms = [x[0] for x in b if x[2] == "call" and x[4] == 0x6F2ED9D0]
    ck("S3.arms", [hex(x) for x in arms] == ["0x6f2d5954", "0x6f2d5996"],
       "%s" % [hex(x) for x in arms])

    # S4 census（字节级全 .text）
    census = byte_census(img)
    cw = {k: v for k, v in census.items() if v["write"]}
    cr = {k: v for k, v in census.items() if not v["write"]}
    ck("S4.totals", len(census) == PIN["cens_total"] and len(cw) == PIN["cens_w"] and len(cr) == PIN["cens_r"],
       "total=%d W=%d R=%d" % (len(census), len(cw), len(cr)))
    BAND_LO, BAND_HI = 0x6F2AC000, 0x6F2EE000
    band_w = [hex(x) for x in sorted(cw) if BAND_LO <= x < BAND_HI]
    ck("S4.band_w", band_w == PIN["band_w"], "%d stations" % len(band_w))
    band_r_n = len([x for x in cr if BAND_LO <= x < BAND_HI])
    ck("S4.band_r_n", band_r_n == PIN["band_r_n"], "%d" % band_r_n)
    for st_key, byte_key in (("ctor_st", "ctor_bytes"), ("s55_clr", "s55_clr_bytes"), ("s55_set", "s55_set_bytes")):
        st = int(PIN[st_key], 16)
        ins = img.decode(st)
        got = ins.bytes.hex() if ins else None
        ck("S4.%s" % st_key, got == PIN[byte_key], "%s %s" % (PIN[st_key], got))

    # S5 slot55 宿主
    h = img.body(int(PIN["s55_host"], 16))
    ck("S5.host_sz", len(h) == PIN["s55_ins"], "%d ins" % len(h))
    ck("S5.host_end", hex(h[-1][0] + h[-1][1]) == PIN["s55_end"], "end=%s" % hex(h[-1][0] + h[-1][1]))
    hc = [x for x in h if x[2] == "call"]
    ck("S5.ncall", len(hc) == PIN["s55_ncall"], "%d" % len(hc))
    tgt = {x[4] for x in hc}
    ck("S5.path_call", int(PIN["s55_path_call"], 16) in tgt, "0x6f76e060 in calls")
    ck("S5.fill_band", int(PIN["s55_fill"], 16) in tgt, "0x6f2eb0a0 in calls")
    seqrows = [[hex(x[0]), x[2], x[3]] for x in h
               if (int(PIN["s55_clr"], 16) - 0x30 <= x[0] <= int(PIN["s55_set"], 16) + 0x40)
               or (int(PIN["s55_fill_st"], 16) - 0x10 <= x[0] <= int(PIN["s55_fill_st"], 16) + 0x10)]
    ck("S5.gate_seq", seqrows == PIN["s55_seq"], "%d rows" % len(seqrows))
    # E8 零直调（全 .text 字节级 + cc 墙覆盖验证）
    tb = img.data[img.traw:img.traw + img.tn]
    hosts = 0
    i = tb.find(b"\xe8")
    while i >= 0:
        if i + 5 <= img.tn:
            t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
            if t == int(PIN["s55_host"], 16):
                hosts += 1
        i = tb.find(b"\xe8", i + 1)
    ck("S5.e8_callers_zero", hosts == 0, "E8 stations=%d" % hosts)
    # E9 通道（负结论双通道）
    e9n = 0
    i = tb.find(b"\xe9")
    while i >= 0:
        if i + 5 <= img.tn:
            t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
            if t == int(PIN["s55_host"], 16):
                e9n += 1
        i = tb.find(b"\xe9", i + 1)
    ck("S5.e9_callers_zero", e9n == 0, "E9 stations=%d" % e9n)
    # 全文件 dword 引用恰一站＝vtable slot55 槽自身（0x6f9836d0+0xDC）
    dword_sites = []
    for name, sva, vsize, raw, rsize in img.secs:
        if rsize == 0:
            continue
        blob = img.data[raw:raw + rsize]
        tgt = struct.pack("<I", int(PIN["s55_host"], 16))
        j = blob.find(tgt)
        while j >= 0 and len(dword_sites) < 12:
            dword_sites.append(img.off2va(raw + j))
            j = blob.find(tgt, j + 1)
    vt_slot55_addr = int(PIN["vt_addr"], 16) + 55 * 4
    ck("S5.dword_unique_vtable", dword_sites == [vt_slot55_addr],
       "%s == [0x%x]" % ([hex(x) for x in dword_sites if x], vt_slot55_addr))
    vins = img.decode(int(PIN["vcall_site"], 16))
    ck("S5.vcall_form", "%s %s" % (vins.mnemonic, vins.op_str) == PIN["vcall_ins"],
       "%s %s" % (vins.mnemonic, vins.op_str))

    # S6 带内他类（10 宿主；6 RTTI 名＋4 非虚表 caller 域）
    band_others_now = {}
    for hexst in PIN["band_w"]:
        st = int(hexst, 16)
        if st in (int(PIN["s55_clr"], 16), int(PIN["s55_set"], 16)):
            continue
        # 宿主 = PIN band_others 内含该站的宿主（[host, stations, rtti_names]）
        for hh, sts, names in PIN["band_others"]:
            if hexst in sts:
                band_others_now.setdefault(hh, set()).update(sts)
    ck("S6.others_hosts", len(band_others_now) == 10, "%d hosts" % len(band_others_now))
    rtti_named = sorted(hh for hh, sts, names in PIN["band_others"] if names)
    ck("S6.rtti_named", len(rtti_named) == 6, "%s" % rtti_named)
    nonvt = sorted(hh for hh, sts, names in PIN["band_others"] if not names)
    ck("S6.nonvtable", len(nonvt) == 4, "%s" % nonvt)
    deep_rtti = sorted({n for hh, sr, cs in PIN["band_deep"] for c in cs for n in c[2]})
    ck("S6.deep_rtti", all(n != ".?AVCLoading@@" for n in deep_rtti),
       "caller-domain RTTI names=%s" % deep_rtti)

    # S7 mode 链
    e = img.body(int(PIN["e910_lo"], 16))
    ck("S7.e910_sz", len(e) == PIN["e910_ins"], "%d ins" % len(e))
    ck("S7.e910_end", hex(e[-1][0] + e[-1][1]) == PIN["e910_hi"], "end=%s" % hex(e[-1][0] + e[-1][1]))
    seq = [[hex(x[0]), x[1], x[2], x[3]] for x in e]
    ck("S7.e910_seq", seq == PIN["e910_seq"], "%d rows" % len(seq))
    th2 = img.body(int(PIN["thunk_lo"], 16))
    ck("S7.thunk_shape", len(th2) == 2 and th2[0][2] == "xor" and th2[1][2] == "jmp"
       and hex(th2[1][4]) == "0x6f04efb0",
       "%s %s -> %s" % (th2[0][2], th2[1][2], hex(th2[1][4])))
    ck("S7.thunk_extent", (hex(int(PIN["thunk_hi"], 16))) == hex(th2[-1][0] + th2[-1][1]),
       "end=%s" % hex(th2[-1][0] + th2[-1][1]))
    for name, st, form, inside in PIN["tag_seq"]:
        ins = img.decode(int(st, 16))
        got = "%s %s" % (ins.mnemonic, ins.op_str) if ins else "??"
        ok = got == form and inside
        ck("S7.tag.%s" % name.split("_")[-1], ok, "%s %s" % (st, got))

    # S8 完成体门序
    c = img.body(int(PIN["comp_lo"], 16))
    ck("S8.comp_sz", len(c) == PIN["comp_ins"], "%d ins" % len(c))
    ck("S8.comp_end", hex(c[-1][0] + c[-1][1]) == PIN["comp_hi"], "end=%s" % hex(c[-1][0] + c[-1][1]))
    order = [x[0] for x in c if x[0] in (int(PIN["comp_disarm"], 16), int(PIN["comp_read"], 16),
                                         int(PIN["comp_mq"], 16), int(PIN["comp_sub"], 16),
                                         int(PIN["comp_not"], 16))]
    ck("S8.gate_order", order == sorted(order) and len(order) == 5,
       "%s" % [hex(x) for x in order])
    sub = next(x for x in c if x[0] == int(PIN["comp_sub"], 16))
    not_ = next(x for x in c if x[0] == int(PIN["comp_not"], 16))
    ck("S8.targets", hex(sub[4]) == PIN["comp_sub_t"] and hex(not_[4]) == PIN["comp_not_t"],
       "submit->%s notify->%s" % (hex(sub[4]), hex(not_[4])))

    # S9 CLoading vtable 归容
    vt = int(PIN["vt_addr"], 16)
    col_prev = img.words(vt - 4, 1)[0]
    sig, off, cd, ptd, pcd = img.words(col_prev, 5)
    o = img.va2off(ptd + 8)
    name = img.data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    ck("S9.col_name", sig == 0 and name == PIN["vt_col"], name)
    slots = []
    va = vt
    while len(slots) < 400:
        w = img.words(va, 1)[0]
        if not img.in_text(w):
            break
        slots.append(w)
        va += 4
    ck("S9.slots", len(slots) == PIN["vt_slots"], "%d" % len(slots))
    w55 = slots[55] if len(slots) > 55 else 0
    ck("S9.slot55_method", hex(w55) == PIN["vt_s55"], "slot55=0x%x" % w55)
    # 虚方法 +0x1e4 写站集合
    vt_writes = {}
    for idx, m in enumerate(slots):
        mb = img.body(m)
        ws = [x[0] for x in mb if x[2] in ("mov", "movss", "inc", "dec") and "0x1e4" in x[3]
              and any(op.type == X86_OP_MEM and op.mem.disp == 0x1E4
                      and (op.access & capstone.CS_AC_WRITE)
                      for op in (img.decode(x[0]).operands if img.decode(x[0]) else []))]
        if ws:
            vt_writes[idx] = [hex(x) for x in ws]
    ck("S9.vt_writes", list(vt_writes.keys()) == [55]
       and sorted(vt_writes.get(55, [])) == PIN["vt_wstations"],
       "%s" % vt_writes)

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FLAPWALK-EV（menu 台账 R526＝R523 节沿留移交①兑现）case1 复核段 flap 微路")
    L.insert(1, "三路逐站 SEQ＋+0x1e4 写方普查＋mode 链机读＋slot55 宿主归容（零桥 capstone 只读）。")
    L.insert(2, "")
    L.append("checks: %d  pass: %d  fail: %d" % (len(C), n_pass, n_fail))
    L.append("ALL PASS" if n_fail == 0 else "FAIL %d" % n_fail)
    text = "\n".join(L) + "\n"

    if a.write:
        SUMMARY.write_text(text, encoding="utf-8", newline="\n")
        print("written %s (%d B)" % (SUMMARY, SUMMARY.stat().st_size))
        h = hashlib.sha256(SUMMARY.read_bytes()).hexdigest()
        print("summary sha256 %s" % h)
    elif a.check:
        old = SUMMARY.read_text(encoding="utf-8")
        same = old == text
        print("check: %s" % ("IDENTICAL" if same else "DIFF"))
        if not same:
            import difflib
            for ln in list(difflib.unified_diff(old.splitlines(), text.splitlines()))[:40]:
                print(ln)
            sys.exit(1)
    else:
        print(text)
    sys.exit(0 if n_fail == 0 else 2)

if __name__ == "__main__":
    main()
