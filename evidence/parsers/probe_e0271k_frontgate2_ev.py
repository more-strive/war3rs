#!/usr/bin/env python3
# probe_e0271k_frontgate2_ev.py -- MENU-FRONTGATE2-EV（menu 台账 R532＝R531 节沿留移交①兑现；2026-12-20）
#   ①0x6f591310 新见 callee 体级（R531 面二非零支 callee·本窗首录：extent/full SEQ/callers 4 站 3 宿主/宿主身份快照）
#   ②0x6f771125 __security_check_cookie e0134 L167 既档 join 复核（站级四条＋E8 17320＋2848d0 /GS 序言尾站形）
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/frontgate2-ev-r532/{recon2→facts.json→gen_probe2} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271k-frontgate2-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "n1310": ["0x6f591310", "0x6f591348", 56, 18, "a853c9bf79951c757c6ae2f2263fa9751741d312d87586a08f63ceed50e810ca", [], [["0x6f5e4443", "0x6f5e4330"], ["0x6f5e88d8", "0x6f5e8700"], ["0x6f5e891b", "0x6f5e8700"], ["0x6f5ea3d6", "0x6f5ea240"]]],
    "n1310_seq": [["0x6f591310", "55", "push ebp"], ["0x6f591311", "8bec", "mov ebp, esp"], ["0x6f591313", "56", "push esi"], ["0x6f591314", "8bf1", "mov esi, ecx"], ["0x6f591316", "8b8624010000", "mov eax, dword ptr [esi + 0x124]"], ["0x6f59131c", "8d8e24010000", "lea ecx, [esi + 0x124]"], ["0x6f591322", "6a01", "push 1"], ["0x6f591324", "ff7508", "push dword ptr [ebp + 8]"], ["0x6f591327", "ff10", "call dword ptr [eax]"], ["0x6f591329", "8b862c010000", "mov eax, dword ptr [esi + 0x12c]"], ["0x6f59132f", "8d8e2c010000", "lea ecx, [esi + 0x12c]"], ["0x6f591335", "6a01", "push 1"], ["0x6f591337", "ff750c", "push dword ptr [ebp + 0xc]"], ["0x6f59133a", "ff10", "call dword ptr [eax]"], ["0x6f59133c", "814e2000000800", "or dword ptr [esi + 0x20], 0x80000"], ["0x6f591343", "5e", "pop esi"], ["0x6f591344", "5d", "pop ebp"], ["0x6f591345", "c20800", "ret 8"]],
    "n1310_calls": [],
    "ctx_5ea3d6": [["0x6f5ea3cb", "8b4dfc", "mov ecx, dword ptr [ebp - 4]"], ["0x6f5ea3ce", "8d45f4", "lea eax, [ebp - 0xc]"], ["0x6f5ea3d1", "50", "push eax"], ["0x6f5ea3d2", "8d45f0", "lea eax, [ebp - 0x10]"], ["0x6f5ea3d5", "50", "push eax"], ["0x6f5ea3d6", "e8356ffaff", "call 0x6f591310"], ["0x6f5ea3db", "8b45d0", "mov eax, dword ptr [ebp - 0x30]"]],
    "host_snap": [["0x6f5e4330", "0x6f5e445a", 298, 92, [["0x6fa1365c", 63, ".?AVCAbilityCargoDrop@@"]]], ["0x6f5e8700", "0x6f5e8939", 569, 196, []]],
    "sc_seq4": [["0x6f771125", "3b0d74a7b66f", "cmp ecx, dword ptr [0x6fb6a774]"], ["0x6f77112b", "7502", "jne 0x6f77112f"], ["0x6f77112d", "f3c3", "repz ret "], ["0x6f77112f", "e92f0b0000", "jmp 0x6f771c63"]],
    "sc_e8_n": 17320,
    "sc_fail_ctx": [["0x6f771c63", "55", "push ebp"], ["0x6f771c64", "8bec", "mov ebp, esp"], ["0x6f771c66", "81ec24030000", "sub esp, 0x324"], ["0x6f771c6c", "6a17", "push 0x17"], ["0x6f771c6e", "e845110000", "call 0x6f772db8"]],
    "h8d0_tail": [["0x6f284a9f", "5b", "pop ebx"], ["0x6f284aa0", "8b4dfc", "mov ecx, dword ptr [ebp - 4]"], ["0x6f284aa3", "33cd", "xor ecx, ebp"], ["0x6f284aa5", "e87bc64e00", "call 0x6f771125"], ["0x6f284aaa", "8be5", "mov esp, ebp"], ["0x6f284aac", "5d", "pop ebp"]],
    "h8d0_pro": [["0x6f2848d0", "55", "push ebp"], ["0x6f2848d1", "8bec", "mov ebp, esp"], ["0x6f2848d3", "81ec7c010000", "sub esp, 0x17c"], ["0x6f2848d9", "a174a7b66f", "mov eax, dword ptr [0x6fb6a774]"], ["0x6f2848de", "33c5", "xor eax, ebp"], ["0x6f2848e0", "8945fc", "mov dword ptr [ebp - 4], eax"], ["0x6f2848e3", "53", "push ebx"], ["0x6f2848e4", "56", "push esi"]],
}

ARCHIVE = {
    # e0134 L167 既档：FUN_6f771125=__security_check_cookie（cmp ecx,[0x6fb6a774]·jne 0x6f771c63·repz ret·E8 端 17320）
    "sec_cookie_va": "0x6fb6a774",
    "sec_e8_n": 17320,
    "sec_fail_va": "0x6f771c63",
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


def rtti_at(img, vft):
    if img.va2off(vft - 4) is None:
        return None
    prev = img.words(vft - 4, 1)[0]
    if img.va2off(prev) is None:
        return None
    sig, off, cd, ptd, pcd = img.words(prev, 5)
    if sig != 0 or img.va2off(ptd) is None:
        return None
    o = img.va2off(ptd + 8)
    name = img.data[o:o + 300].split(b"\0", 1)[0].decode("ascii", "replace")
    return name if name.startswith(".?A") else None


def vtable_membership(img, fn, cap=64):
    hits = []
    for sname, sva, vsize, raw, rsize in img.secs:
        if sname in (".text", ".idata") or rsize == 0:
            continue
        blob = img.data[raw:raw + rsize]
        target = struct.pack("<I", fn)
        i = blob.find(target)
        while i >= 0 and len(hits) < cap:
            va = sva + i
            start = va
            n = 0
            while n < 600:
                if img.va2off(start - 4) is None:
                    break
                pv = img.words(start - 4, 1)[0]
                if not img.in_text(pv):
                    break
                start -= 4
                n += 1
            hits.append({"vft": hex(start), "slot": (va - start) // 4,
                         "name": rtti_at(img, start), "site": hex(va)})
            i = blob.find(target, i + 1)
    return hits


def fn_extent(img, lo, cap=40000):
    off = img.va2off(lo)
    seq = []
    p = off
    va = lo
    n = 0
    while n < cap:
        if img.data[p] == 0xCC:
            break
        ins = next(iter(img.mdd.disasm(img.data[p:p + 24], va)), None)
        if ins is None:
            break
        seq.append((hex(ins.address), img.data[p:p + ins.size].hex(),
                    "%s %s" % (ins.mnemonic, ins.op_str)))
        p += ins.size
        va += ins.size
        n += 1
        if img.data[p] == 0xCC:
            break
    body = "\n".join("%s|%s|%s" % t for t in seq)
    return {"lo": hex(lo), "hi": hex(lo + (p - off)), "sz": p - off, "ins": len(seq),
            "first": seq[0][1] if seq else None, "last": seq[-1][2] if seq else None,
            "seq_sha": hashlib.sha256(body.encode("utf-8")).hexdigest()}


def seq_sha(seq):
    body = "\n".join("%s|%s|%s" % tuple(t) for t in seq)
    return hashlib.sha256(body.encode("utf-8")).hexdigest()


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
            ii = next(iter(img.mdd.disasm(img.data[p:p + 24], img.off2va(p))), None)
            if ii is None:
                break
            if ii.address <= va < ii.address + ii.size:
                return sv
            p += ii.size
            n += 1
        i = img.data.rfind(b"\x55\x8b\xec", lo, i)
    j = off - 1
    while j > img.traw and img.data[j] != 0xCC:
        j -= 1
    wall = j + 1
    pos = wall
    n = 0
    while n < 40000 and pos < off + 32:
        po = img.va2off(pos)
        ii = next(iter(img.mdd.disasm(img.data[po:po + 24], pos)), None)
        if ii is None:
            return None
        if ii.address <= va < ii.address + ii.size:
            return img.off2va(wall)
        pos += ii.size
        n += 1
    return None


def seq_at(img, lo, n):
    out = []
    p = img.va2off(lo)
    va = lo
    while len(out) < n and img.data[p] != 0xCC:
        ins = next(iter(img.mdd.disasm(img.data[p:p + 24], va)), None)
        if ins is None:
            break
        out.append([hex(ins.address), img.data[p:p + ins.size].hex(),
                    "%s %s" % (ins.mnemonic, ins.op_str)])
        p += ins.size
        va += ins.size
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    img = Img(GAME)
    L = []
    C = []

    def ck(name, ok, detail=""):
        C.append((name, bool(ok), detail))
        L.append("[%s] %s%s" % ("PASS" if ok else "FAIL", name, ("  " + detail) if detail else ""))

    ck("S0.sha256", img.sha256 == PIN["sha256"], img.sha256)

    # ① 0x6f591310 体级（本窗首录）
    nx = fn_extent(img, 0x6F591310)
    ck("G1.n1310.extent", [nx["lo"], nx["hi"], nx["sz"], nx["ins"], nx["seq_sha"]] == PIN["n1310"][:5] and nx["last"] == "ret 8",
       "[%s,%s) %dB/%d·尾 ret 8（本窗首录）" % (nx["lo"], nx["hi"], nx["sz"], nx["ins"]))
    full = seq_at(img, 0x6F591310, 18)
    ck("G1.n1310.seq", full == PIN["n1310_seq"], "full SEQ %d 条 vs PIN（head %s）" % (len(full), nx["first"]))
    ck("G1.n1310.novtab", vtable_membership(img, 0x6F591310) == [] and PIN["n1310"][5] == [],
       "membership 0＝非虚槽体")
    callers = e8_callers(img, 0x6F591310)
    hrows = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in callers]
    ck("G1.n1310.callers4", hrows == PIN["n1310"][6],
       "E8 恰 4 站 3 宿主 {0x6f5e4330/0x6f5e8700×2/0x6f5ea240＝R531 面二消费宿主 join}")
    ck("G1.n1310.vt0pair", [t for a, b, t in full].count("call dword ptr [eax]") == 2
       and "or dword ptr [esi + 0x20], 0x80000" in [t for a, b, t in full],
       "双子对象 {+0x124/+0x12c} vt[0] 双参调×2＋or [esi+0x20],0x80000 旗写")
    ctx = seq_at(img, 0x6F5EA3CB, 7)
    ck("G1.ctx.5ea3d6", ctx == PIN["ctx_5ea3d6"], "R531 面二非零支站窗 join（ecx=[ebp-4]·push 出参对×2）")
    hosts = []
    for hv in (0x6F5E4330, 0x6F5E8700):
        hx = fn_extent(img, hv)
        hm = vtable_membership(img, hv)
        hosts.append([hx["lo"], hx["hi"], hx["sz"], hx["ins"],
                      [[m["vft"], m["slot"], m["name"]] for m in hm]])
    ck("G1.hosts.snap", hosts == PIN["host_snap"],
       "0x6f5e4330＝CAbilityCargoDrop vt slot63 槽体 298B/92／0x6f5e8700＝非虚 569B/196（身份快照·体级沿留）")

    # ② 0x6f771125 __security_check_cookie 既档 join 复核
    sc4 = seq_at(img, 0x6F771125, 4)
    ck("G2.secchk.stations", sc4 == PIN["sc_seq4"],
       "cmp ecx,[0x6fb6a774]→jne 0x6f77112f→repz ret→jmp 0x6f771c63＝e0134 L167 既档站级 join（机读精确形＝jne 短跳 0x6f77112f 中转 jmp）")
    sce8 = len(e8_callers(img, 0x6F771125))
    ck("G2.secchk.e8", sce8 == int(PIN["sc_e8_n"]) == ARCHIVE["sec_e8_n"],
       "E8 调用端恰 %d＝e0134 既档计数逐位 join" % sce8)
    scf = seq_at(img, 0x6F771C63, 5)
    ck("G2.scfail.ctx", scf == PIN["sc_fail_ctx"],
       "失败处理体 0x6f771c63 头 5 条（push ebp/sub esp,0x324/push 0x17/call 0x6f772db8）")
    h8t = seq_at(img, 0x6F284A9F, 6)
    ck("G2.h8d0.tail", h8t == PIN["h8d0_tail"],
       "2848d0 尾站 /GS 形 mov ecx,[ebp-4]→xor ecx,ebp→call 0x6f771125")
    h8p = seq_at(img, 0x6F2848D0, 8)
    ck("G2.h8d0.prologue", h8p == PIN["h8d0_pro"],
       "序言 cookie 三连（mov eax,[0x6fb6a774]→xor eax,ebp→mov [ebp-4],eax）＝R531 disps 集 0x6fb6a774 站源 join")
    ck("G2.cookie.va", ARCHIVE["sec_cookie_va"] == "0x6fb6a774", "cookie 全局＝e0134 既档值")

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FRONTGATE2-EV（menu 台账 R532＝R531 节沿留移交①兑现）新见 callee 体级两件：")
    L.insert(1, "0x6f591310 首录（56B/18·双子对象 vt[0] 对＋0x80000 旗）＋0x6f771125 __security_check_cookie 既档 join（零桥只读）。")
    L.insert(2, "")
    L.append("checks: %d  pass: %d  fail: %d" % (len(C), n_pass, n_fail))
    L.append("ALL PASS" if n_fail == 0 else "FAIL %d" % n_fail)
    text = "\n".join(L) + "\n"

    if args.write:
        SUMMARY.write_text(text, encoding="utf-8", newline="\n")
        print("written %s (%d B)" % (SUMMARY, SUMMARY.stat().st_size))
        print("summary sha256 %s" % hashlib.sha256(SUMMARY.read_bytes()).hexdigest())
    elif args.check:
        old = SUMMARY.read_text(encoding="utf-8")
        print("check: %s" % ("IDENTICAL" if old == text else "DIFF"))
        if old != text:
            sys.exit(1)
    else:
        print(text)
    sys.exit(0 if n_fail == 0 else 2)


if __name__ == "__main__":
    main()
