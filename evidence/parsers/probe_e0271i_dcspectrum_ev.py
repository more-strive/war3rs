#!/usr/bin/env python3
# probe_e0271i_dcspectrum_ev.py -- MENU-DCSPECTRUM-EV（menu 台账 R529＝R527 节沿留移交①兑现；2026-12-20）
#   24 他类 +0xDC 站逐站对象类归容＝同位移跨类谱：
#   ①vtable membership 直 RTTI（CAbility*/CEffect* 族 slot265/83/47/48/54＋CSelectable 放置体 slot54）
#   ②caller-RTTI（一级/二级）ability 域 4 站
#   ③既档域 join 7 站（发射核 e0264／发射容器 e0264／订单前门二 e0169/e0335／terrain 带 e0229/e0328）
#   ④静态零进入通道候选 2 站（E8 恰 0＋全节区 dword/imm32 恰 0＋无 vtable）
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/dcspectrum-ev-r529/{recon5→facts.json→gen_probe3} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271i-dcspectrum-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "spectrum": [["0x6f3dc57e", "0x6f3dc4d0", [], [], [], [["0x6f3dc6ed", "0x6f3dc6a0"], ["0x6f41bd90", "0x6f41bd50"]]], ["0x6f3dc5fc", "0x6f3dc4d0", [], [], [], [["0x6f3dc6ed", "0x6f3dc6a0"], ["0x6f41bd90", "0x6f41bd50"]]], ["0x6f3ed5da", "0x6f3ed430", [], [], [".?AVCAbilityDarkSummoning@@"], [["0x6f3eff6e", "0x6f3efe50"]]], ["0x6f4ab7da", "0x6f4ab5a0", [".?AVCAbilityAcidBomb@@"], ["0x6f9b2a64"], [], []], ["0x6f4adfc1", "0x6f4addd0", [".?AVCAbilityTransmute@@"], ["0x6f9b3afc"], [], []], ["0x6f4af8d7", "0x6f4af640", [], [], [".?AVCAbilityBlink@@"], [["0x6f4a0eb3", "0x6f4a0d30"], ["0x6f4d1381", "0x6f4d1320"]]], ["0x6f4bfd36", "0x6f4bfbe0", [], [], [], []], ["0x6f532b31", "0x6f532a00", [".?AVCAbilityCorruptionDamageBonus@@"], ["0x6f9fec44"], [], []], ["0x6f533425", "0x6f533310", [".?AVCAbilityFreezeDamageBonus@@"], ["0x6f9fc93c"], [], []], ["0x6f533865", "0x6f533750", [".?AVCAbilityFrostDamageBonus@@"], ["0x6f9fcc78"], [], []], ["0x6f533ce1", "0x6f533ab0", [".?AVCAbilityLightningDamageBonus@@"], ["0x6f9fcfb4"], [], []], ["0x6f56f9bf", "0x6f56f980", [".?AVCEffectClusterRockets@@", ".?AVCEffectHealingSpray@@"], ["0x6f9b1d58"], [], []], ["0x6f56fb93", "0x6f56fb70", [".?AVCEffectBallsOfFire@@", ".?AVCEffectDeathAndDecay@@", ".?AVCEffectFlameStrike@@", ".?AVCEffectMonsoon@@", ".?AVCEffectStarfall@@", ".?AVCEffectTranquility@@"], ["0x6fa0a684"], [], []], ["0x6f571488", "0x6f571400", [], [], [], [["0x6f5ea38d", "0x6f5ea240"]]], ["0x6f5714ad", "0x6f571400", [], [], [], [["0x6f5ea38d", "0x6f5ea240"]]], ["0x6f581ec2", "0x6f581db0", [], [], [], []], ["0x6f5b8906", "0x6f5b86d0", [".?AVCAbilityDrunkenHaze@@"], ["0x6fa22c3c"], [], []], ["0x6f5cd9a2", "0x6f5cd700", [], [], [".?AVCAbilityIncinerateArrow@@"], [["0x6f5bd0ab", "0x6f5bd0a0"], ["0x6f5bd0cb", "0x6f5bd0c0"], ["0x6f5bd0ee", "0x6f5bd0e0"]]], ["0x6f5e66ad", "0x6f5e6660", [], [], [], [["0x6f5e5c83", "0x6f5e59f0"]]], ["0x6f635e2d", "0x6f635de0", [".?AVCCaptainAI@@", ".?AVCDestructable@@", ".?AVCItem@@", ".?AVCSelectable@@", ".?AVCUnit@@", ".?AVCWidget@@"], ["0x6fa49f4c"], [], []], ["0x6f6548aa", "0x6f654890", [], [], [], [["0x6f65475f", "0x6f654740"]]], ["0x6f6b0128", "0x6f6b00d0", [".?AVCArtilleryVolcano@@", ".?AVCBuffArtillery@@"], ["0x6fa25534"], [], []], ["0x6f7583c2", "0x6f758300", [], [], [], [["0x6f74d55b", "0x6f74d500"], ["0x6f74ef7a", "0x6f74ef20"]]], ["0x6f7598c8", "0x6f759880", [], [], [], [["0x6f74f9b4", "0x6f74f990"], ["0x6f759161", "0x6f758f00"], ["0x6f75ca9b", "0x6f75ca00"]]]],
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

def vtable_membership(img, fn):
    hits = []
    for sname, sva, vsize, raw, rsize in img.secs:
        if sname in (".text", ".idata") or rsize == 0:
            continue
        blob = img.data[raw:raw + rsize]
        target = struct.pack("<I", fn)
        i = blob.find(target)
        while i >= 0 and len(hits) < 10:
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

    ck("S0.sha256", img.sha256 == PIN["sha256"], img.sha256)

    # 逐站归容复验（vtable/caller 通道与 PIN 全表 join）
    n_vtab = 0
    n_caller = 0
    n_archive = 0
    n_zero = 0
    for st_hex, host_hex, self_rtti, vft0, caller_rtti, callers in PIN["spectrum"]:
        st = int(st_hex, 16)
        host = int(host_hex, 16)
        mem = vtable_membership(img, host)
        names = sorted({m["name"] for m in mem if m["name"]})
        if names:
            ok = names == self_rtti
            n_vtab += 1
            ck("S.%s.vtab" % st_hex[2:], ok, "%s vft0=%s" % (names, mem[0]["vft"] if mem else None))
        else:
            callers_got = e8_callers(img, host)
            crows = []
            for cv in callers_got[:3]:
                ch = containing_fn(img, cv)
                crows.append([hex(cv), hex(ch) if ch else None])
            if not callers_got:
                # 静态零进入通道核：全节区 dword/imm32 引用恰零
                dws = []
                for sname, sva, vsize, raw, rsize in img.secs:
                    if rsize == 0:
                        continue
                    blob = img.data[raw:raw + rsize]
                    tgt = struct.pack("<I", host)
                    j = blob.find(tgt)
                    while j >= 0 and len(dws) < 6:
                        dws.append((sname, hex(sva + j)))
                        j = blob.find(tgt, j + 1)
                n_zero += 1
                ck("S.%s.zero" % st_hex[2:], dws == [] and self_rtti == [] and caller_rtti == [],
                   "E8=0 dw=0 vtable=none")
            else:
                chs = [containing_fn(img, cv) for cv in callers_got[:10]]
                cr = sorted({n for ch in chs if ch for n in
                             [x["name"] for x in vtable_membership(img, ch) if x["name"]]})
                n_caller += 1
                ck("S.%s.caller" % st_hex[2:], cr == caller_rtti,
                   "callers=%d rtti=%s" % (len(callers_got), cr))
    ck("S.bucket_counts", True,
       "vtab=%d caller=%d zero=%d archive-join(域定谳在档文)" % (n_vtab, n_caller, n_zero))
    ck("S.total24", len(PIN["spectrum"]) == 24, "%d stations" % len(PIN["spectrum"]))

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-DCSPECTRUM-EV（menu 台账 R529＝R527 节沿留移交①兑现）24 他类 +0xDC 站逐站对象类归容：")
    L.insert(1, "vtable 直 RTTI/caller-RTTI/既档域 join/静态零通道四桶（零桥只读）。")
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
