#!/usr/bin/env python3
# probe_e0271h_s55retrig_ev.py -- MENU-S55RETRIG-EV（menu 台账 R527＝R526 节沿留移交②兑现；2026-12-20）
#   槽55（CLoading slot55 0x6f2bd430）重执行触发谱取证：
#   ①[reg+0xDC] 虚分派站全 .text 普查（call/jmp 形机器穷尽＝CLoading 语境唯一站 0x6f0907c3）
#   ②e0169「次要虚调站 0x6f0604c0」勘误核（ff 55 dc＝call [ebp-0x24] 负 disp8 字节巧合）
#   ③FUN_6f0603b0 展开（326B/113·唯一 caller∈0x6f05f710 'Engine %x' 真宿主既档＝从谱中摘出）
#   ④FUN_6f090750 callers 复验（5 站 4 宿主＝E-0225「恰四」host 级 join＋094510 两站本窗补钉）
#   ⑤SetScreen FUN_6f2e6520 E8 恰 20（E-0063 join）＋SetScreen(1) 两站宿主 extent（载入流·R595 join）
#   ⑥descriptor[1]→薄壳 0x6f2a2ed0（Ordinal_401 0x1f8/0x9a）→0x6f2a7ac0 链闭合（e0013 join）
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/s55retrig-ev-r527/{recon4→facts.json→gen_probe2} 机械注入零手抄。
# 用法：python -I probe_e0271h_s55retrig_ev.py [--write|--check]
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
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271h-s55retrig-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "dc_stations": [["0x6f0907c3", "call dword ptr [eax + 0xdc]", "0x6f090750"], ["0x6f3dc57e", "call dword ptr [eax + 0xdc]", "0x6f3dc4d0"], ["0x6f3dc5fc", "call dword ptr [eax + 0xdc]", "0x6f3dc4d0"], ["0x6f3ed5da", "call dword ptr [eax + 0xdc]", "0x6f3ed430"], ["0x6f4ab7da", "call dword ptr [ebx + 0xdc]", "0x6f4ab5a0"], ["0x6f4adfc1", "call dword ptr [ebx + 0xdc]", "0x6f4addd0"], ["0x6f4af8d7", "call dword ptr [eax + 0xdc]", "0x6f4af640"], ["0x6f4bfd36", "call dword ptr [ebx + 0xdc]", "0x6f4bfbe0"], ["0x6f532b31", "call dword ptr [ebx + 0xdc]", "0x6f532a00"], ["0x6f533425", "call dword ptr [ebx + 0xdc]", "0x6f533310"], ["0x6f533865", "call dword ptr [ebx + 0xdc]", "0x6f533750"], ["0x6f533ce1", "call dword ptr [ebx + 0xdc]", "0x6f533ab0"], ["0x6f56f9bf", "call dword ptr [eax + 0xdc]", "0x6f56f980"], ["0x6f56fb93", "call dword ptr [eax + 0xdc]", "0x6f56fb70"], ["0x6f571488", "call dword ptr [eax + 0xdc]", "0x6f571400"], ["0x6f5714ad", "call dword ptr [eax + 0xdc]", "0x6f571400"], ["0x6f581ec2", "call dword ptr [edi + 0xdc]", "0x6f581db0"], ["0x6f5b8906", "call dword ptr [edi + 0xdc]", "0x6f5b86d0"], ["0x6f5cd9a2", "call dword ptr [edi + 0xdc]", "0x6f5cd700"], ["0x6f5e66ad", "call dword ptr [eax + 0xdc]", "0x6f5e6660"], ["0x6f635e2d", "call dword ptr [eax + 0xdc]", "0x6f635de0"], ["0x6f6548aa", "call dword ptr [eax + 0xdc]", "0x6f654890"], ["0x6f6b0128", "call dword ptr [eax + 0xdc]", "0x6f6b00d0"], ["0x6f7583c2", "call dword ptr [eax + 0xdc]", "0x6f758300"], ["0x6f7598c8", "call dword ptr [eax + 0xdc]", "0x6f759880"]], "dc_n": 25,
    "f603_lo": "0x6f0603b0", "f603_hi": "0x6f0604f6",
    "f603_sz": 326, "f603_ins": 113, "f603_caller": [{"host": "0x6f05f710", "site": "0x6f05f833"}],
    "f907_lo": "0x6f090750", "f907_hi": "0x6f0907ef", "f907_ins": 64,
    "f907_ind": [["0x6f0907c3", "dword ptr [eax + 0xdc]"], ["0x6f0907d3", "dword ptr [eax + 0xd8]"]], "f907_callers": [{"host": "0x6f0909c0", "site": "0x6f090a27"}, {"host": "0x6f094510", "site": "0x6f094561"}, {"host": "0x6f094510", "site": "0x6f094586"}, {"host": "0x6f0957b0", "site": "0x6f0957e1"}, {"host": "0x6f095cb0", "site": "0x6f095d4d"}],
    "ss_n": 20, "ss_sites": ["0x6f029715", "0x6f1c2baf", "0x6f284a1b", "0x6f285050", "0x6f29698b", "0x6f2aeda7", "0x6f2d0ff4", "0x6f2d1a85", "0x6f2d1e25", "0x6f2d208d", "0x6f2d220e", "0x6f2d23a1", "0x6f2d25ca", "0x6f2d2aab", "0x6f2d3009", "0x6f2d30d1", "0x6f2d3185", "0x6f2e27f9", "0x6f2e41b1", "0x6f391f85"],
    "lh_8d0_hi": "0x6f284b01", "lh_8d0_sz": 561, "lh_8d0_ins": 157,
    "lh_f90_hi": "0x6f28507d", "lh_f90_sz": 237, "lh_f90_ins": 77,
    "d1_title_va": "0x6f97c1e8", "d1_title": "Loading",
    "d1_builder": "0x6f2a2ed0", "d1_audio": 1,
    "ct_e8": 1, "ct_dw": [],
}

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

def containing_fn(img, va, window=0x8000):
    off = img.va2off(va)
    lo = max(img.traw, off - window)
    i = img.data.rfind(b"\x55\x8b\xec", lo, off)
    while i >= lo:
        sv = img.off2va(i)
        p = img.va2off(sv)
        n = 0
        while n < 20000 and p < off + 32:
            if img.data[p] == 0xCC:
                break
            ii = img.decode(img.off2va(p))
            if ii is None:
                break
            if ii.address <= va < ii.address + ii.size:
                return sv
            p += ii.size
            n += 1
        i = img.data.rfind(b"\x55\x8b\xec", lo, i)
    # 非标序言：cc 墙回溯线性覆盖（recon4 同版）
    j = off - 1
    while j > img.traw and img.data[j] != 0xCC:
        j -= 1
    wall = j + 1
    pos = wall
    n = 0
    while n < 40000 and pos < off + 32:
        ii = img.decode(img.off2va(pos))
        if ii is None:
            return None
        if ii.address <= va < ii.address + ii.size:
            return img.off2va(wall)
        pos += ii.size
        n += 1
    return None

def e8_callers(img, target):
    tb = img.data[img.traw:img.traw + img.tn]
    out = []
    i = tb.find(b"\xe8")
    while i >= 0:
        if i + 5 <= img.tn:
            t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
            if t == target:
                out.append(img.tva + i)
        i = tb.find(b"\xe8", i + 1)
    return out

def dc_scan(img):
    """全 .text call/jmp dword ptr [reg+0xDC]（mod=10 正位移成员形）站普查。"""
    tb = img.data[img.traw:img.traw + img.tn]
    disp = (0xDC).to_bytes(4, "little")
    hits = []
    i = tb.find(b"\xff")
    while i >= 0:
        if i + 6 <= len(tb):
            m = tb[i + 1]
            if (0x90 <= m <= 0x97) or (0xB0 <= m <= 0xB7):
                q = i + 2
                if (m & 7) == 4:
                    q += 1
                if tb[q:q + 4] == disp:
                    va = img.tva + i
                    ins = img.decode(va)
                    if ins is not None and ins.address == va and ins.mnemonic in ("call", "jmp"):
                        ok = False
                        for op in ins.operands:
                            if op.type == X86_OP_MEM and op.mem.disp == 0xDC and op.mem.index == 0 and op.mem.base != 0:
                                ok = True
                        if ok:
                            hits.append(va)
        i = tb.find(b"\xff", i + 1)
    return sorted(hits)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    img = Img(GAME)
    L = []
    C = []

    def ck(name, ok, detail=""):
        C.append((name, bool(ok), detail))
        L.append("[%s] %s%s" % ("PASS" if ok else "FAIL", name, ("  " + detail) if detail else ""))

    # S0 身份
    ck("S0.sha256", img.sha256 == PIN["sha256"], img.sha256)

    # S1 DC 分派站全谱
    got = dc_scan(img)
    ck("S1.dc_n", len(got) == PIN["dc_n"], "%d stations" % len(got))
    rows = []
    for va in got:
        ins = img.decode(va)
        host = containing_fn(img, va)
        rows.append([hex(va), "%s %s" % (ins.mnemonic, ins.op_str), hex(host) if host else None])
    ck("S1.dc_table", rows == PIN["dc_stations"], "%d rows" % len(rows))
    ck("S1.main_station", "0x6f0907c3" in [r[0] for r in rows] and "0x6f090750" in [r[2] for r in rows],
       "0x6f0907c3 in spectrum, host 0x6f090750")

    # S2 e0169 次要站勘误核（ff 55 dc＝call [ebp-0x24]）
    ins = img.decode(0x6F0604C0)
    ck("S2.artifact_bytes", ins.bytes.hex() == "ff55dc" and "%s %s" % (ins.mnemonic, ins.op_str) == "call dword ptr [ebp - 0x24]",
       "%s %s (%s)" % (ins.mnemonic, ins.op_str, ins.bytes.hex()))
    f603dc = [v for v in got if 0x6F0603B0 <= v < 0x6F0604F6]
    ck("S2.f603b0_no_dc", f603dc == [], "%d stations inside f603b0" % len(f603dc))
    ins2 = img.decode(0x6F060479)
    ck("S2.second_indirect", ins2.bytes.hex() == "ffd3" and ins2.mnemonic == "call" and ins2.op_str == "ebx",
       "%s %s (%s)" % (ins2.mnemonic, ins2.op_str, ins2.bytes.hex()))

    # S3 FUN_6f0603b0 展开
    b = img.body(int(PIN["f603_lo"], 16))
    end = b[-1][0] + b[-1][1]
    ck("S3.f603_extent", hex(end) == PIN["f603_hi"] and len(b) == PIN["f603_ins"],
       "[0x%x,0x%x) %d ins" % (int(PIN["f603_lo"], 16), end, len(b)))
    callers = e8_callers(img, int(PIN["f603_lo"], 16))
    crows = []
    for cv in callers:
        ch = containing_fn(img, cv)
        crows.append({"site": hex(cv), "host": hex(ch) if ch else None})
    ck("S3.f603_caller", crows == PIN["f603_caller"], "%s" % crows)

    # S4 FUN_6f090750 复验
    b = img.body(int(PIN["f907_lo"], 16))
    end = b[-1][0] + b[-1][1]
    ck("S4.f907_extent", hex(end) == PIN["f907_hi"] and len(b) == PIN["f907_ins"],
       "[0x%x,0x%x) %d ins" % (int(PIN["f907_lo"], 16), end, len(b)))
    ind = [[hex(x[0]), x[3]] for x in b if x[2] == "call" and "[" in x[3]]
    ck("S4.f907_indirect", ind == PIN["f907_ind"], "%s" % ind)
    callers = e8_callers(img, int(PIN["f907_lo"], 16))
    crows = []
    for cv in callers:
        ch = containing_fn(img, cv)
        crows.append({"site": hex(cv), "host": hex(ch) if ch else None})
    ck("S4.f907_callers", crows == PIN["f907_callers"],
       "%d stations / %d hosts" % (len(crows), len({c["host"] for c in crows})))

    # S5 SetScreen callers＋两站宿主 extent
    callers = e8_callers(img, 0x6F2E6520)
    ck("S5.ss_n", len(callers) == PIN["ss_n"], "%d (archive 20)" % len(callers))
    sites = sorted(hex(x) for x in callers)
    ck("S5.ss_sites", sites == PIN["ss_sites"], "%d sites" % len(sites))
    for lo, hi_key, sz_key, ins_key in ((0x6F2848D0, "lh_8d0_hi", "lh_8d0_sz", "lh_8d0_ins"),
                                        (0x6F284F90, "lh_f90_hi", "lh_f90_sz", "lh_f90_ins")):
        bb = img.body(lo)
        end = bb[-1][0] + bb[-1][1]
        ck("S5.host_%x" % lo, hex(end) == PIN[hi_key] and len(bb) == PIN[ins_key],
           "[0x%x,0x%x) %dB %d ins" % (lo, end, end - lo, len(bb)))

    # S6 描述符表→薄壳→构造包装链
    w = img.words(0x6FB69040 + 12, 3)
    o = img.va2off(w[0])
    title = img.data[o:o + 40].split(b"\0", 1)[0].decode("ascii", "replace")
    ck("S6.desc1", hex(w[0]) == PIN["d1_title_va"] and title == PIN["d1_title"]
       and hex(w[1]) == PIN["d1_builder"] and w[2] == PIN["d1_audio"],
       "title=%r builder=0x%x audio=%d" % (title, w[1], w[2]))
    sb = img.body(int(PIN["d1_builder"], 16))
    pushes = [x[3] for x in sb if x[2] == "push"]
    ck("S6.shell_pushes", "0x1f8" in pushes and "0x9a" in pushes and any("0x6f983680" in p for p in pushes),
       "%s" % [p for p in pushes if p in ("0x1f8", "0x9a") or "6f983680" in p])
    s_calls = [(hex(x[0]), hex(x[4])) for x in sb if x[2] == "call" and x[4]]
    ck("S6.shell_chain", ("0x6f2a2f09", "0x6f120628") in s_calls and ("0x6f2a2f22", "0x6f2a7ac0") in s_calls,
       "%s" % s_calls)
    ct_callers = e8_callers(img, 0x6F2A7AC0)
    ct_ch = [hex(containing_fn(img, cv)) for cv in ct_callers]
    ck("S6.ct_e8_one", len(ct_callers) == PIN["ct_e8"] and ct_ch == ["0x6f2a2ed0"],
       "E8=%d hosts=%s" % (len(ct_callers), ct_ch))
    dws = []
    for name, sva, vsize, raw, rsize in img.secs:
        if rsize == 0:
            continue
        blob = img.data[raw:raw + rsize]
        tgt = struct.pack("<I", 0x6F2A7AC0)
        j = blob.find(tgt)
        while j >= 0 and len(dws) < 8:
            dws.append(img.off2va(raw + j))
            j = blob.find(tgt, j + 1)
    ck("S6.ct_dword_zero", dws == [], "%s" % [hex(x) if x else None for x in dws])

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-S55RETRIG-EV（menu 台账 R527＝R526 节沿留移交②兑现）槽55 重执行触发谱：")
    L.insert(1, "+0xDC 分派站全谱＋e0169 次要站勘误核＋0603b0 展开＋090750 callers＋SetScreen(1) 载入流链（零桥只读）。")
    L.insert(2, "")
    L.append("checks: %d  pass: %d  fail: %d" % (len(C), n_pass, n_fail))
    L.append("ALL PASS" if n_fail == 0 else "FAIL %d" % n_fail)
    text = "\n".join(L) + "\n"

    if a.write:
        SUMMARY.write_text(text, encoding="utf-8", newline="\n")
        print("written %s (%d B)" % (SUMMARY, SUMMARY.stat().st_size))
        print("summary sha256 %s" % hashlib.sha256(SUMMARY.read_bytes()).hexdigest())
    elif a.check:
        old = SUMMARY.read_text(encoding="utf-8")
        print("check: %s" % ("IDENTICAL" if old == text else "DIFF"))
        if old != text:
            sys.exit(1)
    else:
        print(text)
    sys.exit(0 if n_fail == 0 else 2)

if __name__ == "__main__":
    main()
