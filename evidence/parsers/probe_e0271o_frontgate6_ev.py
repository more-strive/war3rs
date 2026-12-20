#!/usr/bin/env python3
# probe_e0271o_frontgate6_ev.py -- MENU-FRONTGATE6-EV（menu 台账 R536＝R535 节沿留移交①兑现；2026-12-20）
#   0x6f8a4b00 宿主 363B/125 own-body 逐句（双尾出口合流·AI 域门链体）＋callers 两站归容
#   ＋0x6f8a4580＝e0278:1611 既档 extent join＋bit29 主环谓词＝carry19 S-BIT29 同位族 join
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/frontgate3-ev-r533/{recon6→facts6.json→gen_probe6} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271o-frontgate6-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "b_pin": ["0x6f8a4b00", "0x6f8a4c6b", 363, 125, "a1a79eaf22a081fd775b01de106d94b4d58f56909b31315c9feb24f71af5fa70", "jmp 0x6f8a4c3d", [], [["0x6f8a4720", "0x6f8a4580"], ["0x6f8aa6f5", "0x6f8aa520"]], [], [], [["0x6f8a4b46", "0x6f5eae80"], ["0x6f8a4b75", "0x6f044150"], ["0x6f8a4b7e", "0x6f597800"], ["0x6f8a4b95", "0x6f038ae0"], ["0x6f8a4bd1", "0x6f044150"], ["0x6f8a4bdc", "0x6f6675d0"], ["0x6f8a4bee", "0x6f02fbf0"], ["0x6f8a4c28", "0x6f038ae0"]], [["0x6f8a4be7", "edx + 0x1c"], ["0x6f8a4c12", "eax"], ["0x6f8a4c4f", "edx"]], ["+0x1c", "+0x200", "+0x24", "+0x28", "+0x5c", "+0x68", "+0x6c", "+0xac", "+0xbc", "-0x10", "-0xc", "0x6fb6a774"]],
    "b_seq": [["0x6f8a4b00", "55", "push ebp"], ["0x6f8a4b01", "8bec", "mov ebp, esp"], ["0x6f8a4b03", "6aff", "push -1"], ["0x6f8a4b05", "68c81e946f", "push 0x6f941ec8"], ["0x6f8a4b0a", "64a100000000", "mov eax, dword ptr fs:[0]"], ["0x6f8a4b10", "50", "push eax"], ["0x6f8a4b11", "51", "push ecx"], ["0x6f8a4b12", "56", "push esi"], ["0x6f8a4b13", "57", "push edi"], ["0x6f8a4b14", "a174a7b66f", "mov eax, dword ptr [0x6fb6a774]"], ["0x6f8a4b19", "33c5", "xor eax, ebp"], ["0x6f8a4b1b", "50", "push eax"], ["0x6f8a4b1c", "8d45f4", "lea eax, [ebp - 0xc]"], ["0x6f8a4b1f", "64a300000000", "mov dword ptr fs:[0], eax"], ["0x6f8a4b25", "8bf1", "mov esi, ecx"], ["0x6f8a4b27", "83bebc00000000", "cmp dword ptr [esi + 0xbc], 0"], ["0x6f8a4b2e", "7513", "jne 0x6f8a4b43"], ["0x6f8a4b30", "33c0", "xor eax, eax"], ["0x6f8a4b32", "8b4df4", "mov ecx, dword ptr [ebp - 0xc]"], ["0x6f8a4b35", "64890d00000000", "mov dword ptr fs:[0], ecx"], ["0x6f8a4b3c", "59", "pop ecx"], ["0x6f8a4b3d", "5f", "pop edi"], ["0x6f8a4b3e", "5e", "pop esi"], ["0x6f8a4b3f", "8be5", "mov esp, ebp"], ["0x6f8a4b41", "5d", "pop ebp"], ["0x6f8a4b42", "c3", "ret "], ["0x6f8a4b43", "8b4e68", "mov ecx, dword ptr [esi + 0x68]"], ["0x6f8a4b46", "e83563d4ff", "call 0x6f5eae80"], ["0x6f8a4b4b", "85c0", "test eax, eax"], ["0x6f8a4b4d", "8b466c", "mov eax, dword ptr [esi + 0x6c]"], ["0x6f8a4b50", "7407", "je 0x6f8a4b59"], ["0x6f8a4b52", "0d00020000", "or eax, 0x200"], ["0x6f8a4b57", "eb05", "jmp 0x6f8a4b5e"], ["0x6f8a4b59", "25fffdffff", "and eax, 0xfffffdff"], ["0x6f8a4b5e", "8d8eac000000", "lea ecx, [esi + 0xac]"], ["0x6f8a4b64", "89466c", "mov dword ptr [esi + 0x6c], eax"], ["0x6f8a4b67", "8b4104", "mov eax, dword ptr [ecx + 4]"], ["0x6f8a4b6a", "2301", "and eax, dword ptr [ecx]"], ["0x6f8a4b6c", "83f8ff", "cmp eax, -1"], ["0x6f8a4b6f", "7504", "jne 0x6f8a4b75"], ["0x6f8a4b71", "33c0", "xor eax, eax"], ["0x6f8a4b73", "eb05", "jmp 0x6f8a4b7a"], ["0x6f8a4b75", "e8d6f579ff", "call 0x6f044150"], ["0x6f8a4b7a", "50", "push eax"], ["0x6f8a4b7b", "8d4df0", "lea ecx, [ebp - 0x10]"], ["0x6f8a4b7e", "e87d2ccfff", "call 0x6f597800"], ["0x6f8a4b83", "8b4df0", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f8a4b86", "c745fc00000000", "mov dword ptr [ebp - 4], 0"], ["0x6f8a4b8d", "85c9", "test ecx, ecx"], ["0x6f8a4b8f", "0f84a3000000", "je 0x6f8a4c38"], ["0x6f8a4b95", "e8463f79ff", "call 0x6f038ae0"], ["0x6f8a4b9a", "85c0", "test eax, eax"], ["0x6f8a4b9c", "0f8493000000", "je 0x6f8a4c35"], ["0x6f8a4ba2", "f7405c00000020", "test dword ptr [eax + 0x5c], 0x20000000"], ["0x6f8a4ba9", "0f84b5000000", "je 0x6f8a4c64"], ["0x6f8a4baf", "83b80002000000", "cmp dword ptr [eax + 0x200], 0"], ["0x6f8a4bb6", "0f8fa8000000", "jg 0x6f8a4c64"], ["0x6f8a4bbc", "8b4df0", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f8a4bbf", "8b4128", "mov eax, dword ptr [ecx + 0x28]"], ["0x6f8a4bc2", "234124", "and eax, dword ptr [ecx + 0x24]"], ["0x6f8a4bc5", "83f8ff", "cmp eax, -1"], ["0x6f8a4bc8", "7504", "jne 0x6f8a4bce"], ["0x6f8a4bca", "33ff", "xor edi, edi"], ["0x6f8a4bcc", "eb33", "jmp 0x6f8a4c01"], ["0x6f8a4bce", "8d4924", "lea ecx, [ecx + 0x24]"], ["0x6f8a4bd1", "e87af579ff", "call 0x6f044150"], ["0x6f8a4bd6", "8bf8", "mov edi, eax"], ["0x6f8a4bd8", "85ff", "test edi, edi"], ["0x6f8a4bda", "7422", "je 0x6f8a4bfe"], ["0x6f8a4bdc", "e8ef29dcff", "call 0x6f6675d0"], ["0x6f8a4be1", "8b17", "mov edx, dword ptr [edi]"], ["0x6f8a4be3", "8bcf", "mov ecx, edi"], ["0x6f8a4be5", "8bf0", "mov esi, eax"], ["0x6f8a4be7", "ff521c", "call dword ptr [edx + 0x1c]"], ["0x6f8a4bea", "8bd6", "mov edx, esi"], ["0x6f8a4bec", "8bc8", "mov ecx, eax"], ["0x6f8a4bee", "e8fdaf78ff", "call 0x6f02fbf0"], ["0x6f8a4bf3", "85c0", "test eax, eax"], ["0x6f8a4bf5", "7407", "je 0x6f8a4bfe"], ["0x6f8a4bf7", "8b4df0", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f8a4bfa", "8bf7", "mov esi, edi"], ["0x6f8a4bfc", "eb05", "jmp 0x6f8a4c03"], ["0x6f8a4bfe", "8b4df0", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f8a4c01", "33f6", "xor esi, esi"], ["0x6f8a4c03", "3bce", "cmp ecx, esi"], ["0x6f8a4c05", "741d", "je 0x6f8a4c24"], ["0x6f8a4c07", "85c9", "test ecx, ecx"], ["0x6f8a4c09", "7409", "je 0x6f8a4c14"], ["0x6f8a4c0b", "ff4904", "dec dword ptr [ecx + 4]"], ["0x6f8a4c0e", "7504", "jne 0x6f8a4c14"], ["0x6f8a4c10", "8b01", "mov eax, dword ptr [ecx]"], ["0x6f8a4c12", "ff10", "call dword ptr [eax]"], ["0x6f8a4c14", "85f6", "test esi, esi"], ["0x6f8a4c16", "7407", "je 0x6f8a4c1f"], ["0x6f8a4c18", "85ff", "test edi, edi"], ["0x6f8a4c1a", "7403", "je 0x6f8a4c1f"], ["0x6f8a4c1c", "ff4704", "inc dword ptr [edi + 4]"], ["0x6f8a4c1f", "8bce", "mov ecx, esi"], ["0x6f8a4c21", "894df0", "mov dword ptr [ebp - 0x10], ecx"], ["0x6f8a4c24", "85c9", "test ecx, ecx"], ["0x6f8a4c26", "7410", "je 0x6f8a4c38"], ["0x6f8a4c28", "e8b33e79ff", "call 0x6f038ae0"], ["0x6f8a4c2d", "85c0", "test eax, eax"], ["0x6f8a4c2f", "0f856dffffff", "jne 0x6f8a4ba2"], ["0x6f8a4c35", "8b4df0", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f8a4c38", "be01000000", "mov esi, 1"], ["0x6f8a4c3d", "c745fcffffffff", "mov dword ptr [ebp - 4], 0xffffffff"], ["0x6f8a4c44", "85c9", "test ecx, ecx"], ["0x6f8a4c46", "7409", "je 0x6f8a4c51"], ["0x6f8a4c48", "ff4904", "dec dword ptr [ecx + 4]"], ["0x6f8a4c4b", "7504", "jne 0x6f8a4c51"], ["0x6f8a4c4d", "8b11", "mov edx, dword ptr [ecx]"], ["0x6f8a4c4f", "ff12", "call dword ptr [edx]"], ["0x6f8a4c51", "8bc6", "mov eax, esi"], ["0x6f8a4c53", "8b4df4", "mov ecx, dword ptr [ebp - 0xc]"], ["0x6f8a4c56", "64890d00000000", "mov dword ptr fs:[0], ecx"], ["0x6f8a4c5d", "59", "pop ecx"], ["0x6f8a4c5e", "5f", "pop edi"], ["0x6f8a4c5f", "5e", "pop esi"], ["0x6f8a4c60", "8be5", "mov esp, ebp"], ["0x6f8a4c62", "5d", "pop ebp"], ["0x6f8a4c63", "c3", "ret "], ["0x6f8a4c64", "8b4df0", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f8a4c67", "33f6", "xor esi, esi"], ["0x6f8a4c69", "ebd2", "jmp 0x6f8a4c3d"]],
    "ctx1": [["0x6f8a4716", "57", "push edi"], ["0x6f8a4717", "8bcb", "mov ecx, ebx"], ["0x6f8a4719", "e842520000", "call 0x6f8a9960"], ["0x6f8a471e", "8bcb", "mov ecx, ebx"], ["0x6f8a4720", "e8db030000", "call 0x6f8a4b00"], ["0x6f8a4725", "85c0", "test eax, eax"], ["0x6f8a4727", "8b436c", "mov eax, dword ptr [ebx + 0x6c]"], ["0x6f8a472a", "7407", "je 0x6f8a4733"]],
    "ctx2": [["0x6f8aa6eb", "53", "push ebx"], ["0x6f8aa6ec", "8bcf", "mov ecx, edi"], ["0x6f8aa6ee", "e86df2ffff", "call 0x6f8a9960"], ["0x6f8aa6f3", "8bcf", "mov ecx, edi"], ["0x6f8aa6f5", "e806a4ffff", "call 0x6f8a4b00"], ["0x6f8aa6fa", "85c0", "test eax, eax"], ["0x6f8aa6fc", "8b476c", "mov eax, dword ptr [edi + 0x6c]"], ["0x6f8aa6ff", "7411", "je 0x6f8aa712"]],
    "h_pins": [["0x6f8a4580", "0x6f8a4796", 534, 176, "a8a4eaa1051b863349f20a3c804a5af7c4c08613e8315735cc70f5ff9150df05", [], ["0x6f898389", "0x6f899ce6", "0x6f89c401", "0x6f89edb7", "0x6f8a1d4b", "0x6f8aa863", "0x6f8aa950", "0x6f8aaa30"]], ["0x6f8aa520", "0x6f8aa723", 515, 176, "40b5aa8039b45281cbb98231156b40f009efbccd13eb1597f2121773f694d3da", [], ["0x6f893876", "0x6f894c13", "0x6f898381", "0x6f899cd6", "0x6f89c761", "0x6f89e13b", "0x6f8a0919", "0x6f8a180f", "0x6f8a1d43", "0x6f8a1d59", "0x6f8a45d7", "0x6f8aa85a", "0x6f8aa947", "0x6f8aaa27", "0x6f8ac811"]]],
}

ARCHIVE = {
    "r535_body": "0x6f5eae80",       # R535 面（本窗前身刀）＝本体温门 callee
    "e0278_4580": "0x6f8a4580",      # e0278:1611 既档 own-body（534B/176·sha 0be081c0…）
    "gate_3110": "0x6f5f3110",       # carry19 S-BIT29 GATE 体（位29 同位族）
    "gs_cookie": "0x6fb6a774",
    "uref_family": "e0278:1613 'uref' tag getter 族（b8 imm32 c3 6B 形·0x10 步进）",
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
            hits.append([hex(start), (va - start) // 4, rtti_at(img, start)])
            i = blob.find(target, i + 1)
    return hits


def fn_full(img, lo, cap=40000):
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
    return [[a, b, t] for a, b, t in seq]


def seq_sha(rows):
    return hashlib.sha256("\n".join("%s|%s|%s" % tuple(r) for r in rows).encode("utf-8")).hexdigest()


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


def e9_callers(img, target):
    tb = img.data[img.traw:img.traw + img.tn]
    out = []
    i = tb.find(b"\xe9")
    while i >= 0:
        if i + 5 <= img.tn:
            t = img.tva + i + 5 + struct.unpack_from("<i", tb, i + 1)[0]
            if t == target:
                out.append(img.tva + i)
        i = tb.find(b"\xe9", i + 1)
    return out


def data_dword_refs(img, target, cap=64):
    out = []
    tb = struct.pack("<I", target)
    for sname, sva, vsize, raw, rsize in img.secs:
        if sname in (".text", ".idata") or rsize == 0:
            continue
        blob = img.data[raw:raw + rsize]
        i = blob.find(tb)
        while i >= 0 and len(out) < cap:
            out.append([sname, hex(sva + i)])
            i = blob.find(tb, i + 1)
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
        if po is None:
            return None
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


JCC = {"ja", "jae", "jb", "jbe", "je", "jg", "jge", "jl", "jle", "jmp", "jne",
       "jno", "jnp", "jns", "jo", "jp", "js"}


def walk_analyze(img, rows):
    lo_i = int(rows[0][0], 16)
    hi_i = int(rows[-1][0], 16) + len(bytes.fromhex(rows[-1][1]))
    jcc = []
    calls = []
    iats = []
    disps = set()
    for a, b, t in rows:
        mn = t.split(" ")[0]
        if mn in JCC:
            tgt = t.split(" ")[1]
            jcc.append([a, tgt, lo_i <= int(tgt, 16) < hi_i])
        if t.startswith("call 0x"):
            calls.append([a, t.split(" ")[1]])
        if t.startswith("call dword ptr ["):
            token = t[len("call dword ptr ["):].rstrip("]")
            iats.append([a, token if token.startswith("0x") else token])
        k = t.find("[")
        while k >= 0:
            k2 = t.find("]", k)
            if k2 < 0:
                break
            inner = t[k + 1:k2].replace(" ", "")
            parts = inner.split("+")
            neg = False
            if len(parts) == 1 and "-" in inner:
                parts = inner.split("-")
                neg = True
            for pp in parts[1:]:
                if pp.startswith("0x"):
                    disps.add(("-" if neg else "+") + pp)
            if len(parts) == 1 and parts[0].startswith("0x"):
                disps.add(parts[0])
            k = t.find("[", k2)
    return jcc, calls, iats, sorted(disps)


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

    Bp = PIN["b_pin"]
    brows = fn_full(img, 0x6F8A4B00)
    bhi = hex(int(brows[-1][0], 16) + len(bytes.fromhex(brows[-1][1])))
    ck("G1.b4b00.extent",
       [brows[0][0], bhi, int(bhi, 16) - int(brows[0][0], 16), len(brows), seq_sha(brows), brows[-1][2].split(",")[0]] == Bp[:6],
       "[%s,%s) %dB/%d·尾 jmp 0x6f8a4c3d＝双尾出口合流第二块（extent 连续干净非越界）"
       % (brows[0][0], bhi, int(bhi, 16) - int(brows[0][0], 16), len(brows)))
    ck("G1.b4b00.seq", brows == PIN["b_seq"], "SEQ %d 条 vs PIN" % len(brows))
    mem = vtable_membership(img, 0x6F8A4B00)
    c8 = e8_callers(img, 0x6F8A4B00)
    hosts = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in c8]
    e9n = [hex(v) for v in e9_callers(img, 0x6F8A4B00)]
    dwn = data_dword_refs(img, 0x6F8A4B00)
    ck("G1.b4b00.channel",
       mem == Bp[6] == [] and hosts == Bp[7] == [["0x6f8a4720", ARCHIVE["e0278_4580"]], ["0x6f8aa6f5", "0x6f8aa520"]]
       and e9n == Bp[8] == [] and dwn == Bp[9] == [],
       "membership 0＝非虚·E8 恰 2 站 {0x6f8a4720∈0x6f8a4580（e0278:1611 既档 own-body join）/0x6f8aa6f5∈0x6f8aa520（515B/176 姊妹·域窗沿留）}＋E9 0＋dw 0＝唯一直调通道")
    bjcc, bcalls, biats, bdisps = walk_analyze(img, brows)
    ck("G1.b4b00.jcc", bjcc == [j for j in [] ] or all(j[2] for j in bjcc) and len(bjcc) == 24,
       "jcc/jmp 恰 %d 条全体内" % len(bjcc))
    C.pop(); L.pop()
    ck("G1.b4b00.jcc", all(j[2] for j in bjcc) and len(bjcc) == 24, "jcc/jmp 恰 %d 条全体内" % len(bjcc))
    ck("G1.b4b00.calls", bcalls == Bp[10],
       "直调恰 %d {0x6f5eae80＝R535 面本体温门/0x6f044150 rec 解析×2/0x6f597800（e0278:1645 既档）/0x6f038ae0 现位读×2/0x6f6675d0（既档）/0x6f02fbf0 谓词（e0310:603 查库只引用）}" % len(bcalls))
    ck("G1.b4b00.iats", biats == Bp[11],
       "虚调形恰 3 {[edx+0x1c] slot7/[eax] vt[0] 释放/[edx] vt[0] 释放（e0017 域）}")
    ck("G1.b4b00.disps", bdisps == Bp[12] and ARCHIVE["gs_cookie"] in bdisps,
       "成员位移面 {+0x1c,+0x24,+0x28,+0x5c,+0x68,+0x6c,+0xac,+0xbc,+0x200}＋全局 0x6fb6a774（/GS cookie）")
    texts = [t for _, _, t in brows]
    ck("G1.b4b00.pro",
       "push 0x6f941ec8" in texts and "mov eax, dword ptr [0x6fb6a774]" in texts
       and "cmp dword ptr [esi + 0xbc], 0" in texts
       and "mov dword ptr fs:[0], ecx" in texts,
       "SEH 帧（push -1/handler 0x6f941ec8＝e0278:1616 沿留清单同件/fs:[0]）＋/GS cookie＝门① [+0xbc]==0→xor eax,eax 早退 bare ret 路（机读）")
    fw = [t for _, _, t in brows if t in ("or eax, 0x200", "and eax, 0xfffffdff", "mov dword ptr [esi + 0x6c], eax")]
    ck("G1.b4b00.flagwrite",
       fw == ["or eax, 0x200", "and eax, 0xfffffdff", "mov dword ptr [esi + 0x6c], eax"],
       "门② 0x6f5eae80(ecx=[esi+0x68]) 关联查询→test→[esi+0x6c] or 0x200／and 0xfffffdff 位9 置清对偶→写回 [esi+0x6c]（R535 面 callee join）")
    bit = [t for _, _, t in brows if t in ("test dword ptr [eax + 0x5c], 0x20000000", "cmp dword ptr [eax + 0x200], 0")]
    ck("G1.b4b00.bit29",
       bit == ["test dword ptr [eax + 0x5c], 0x20000000", "cmp dword ptr [eax + 0x200], 0"],
       "主环谓词＝bit29 test [+0x5c]＋cmp [+0x200] 计数门＝carry19 S-BIT29 GATE 体（0x6f5f3110）同位字段族 join（败路→第二尾块 esi=0）")
    swap = [t for _, _, t in brows if t in ("dec dword ptr [ecx + 4]", "inc dword ptr [edi + 4]", "call dword ptr [eax]", "mov eax, dword ptr [ecx + 0x28]", "and eax, dword ptr [ecx + 0x24]")]
    ck("G1.b4b00.swap",
       swap == ["mov eax, dword ptr [ecx + 0x28]", "and eax, dword ptr [ecx + 0x24]", "dec dword ptr [ecx + 4]", "call dword ptr [eax]", "inc dword ptr [edi + 4]", "dec dword ptr [ecx + 4]"],
       "[+0x28]&[+0x24] 双掩码对→0x6f044150→0x6675d0→vt slot7→0x6f02fbf0 谓词（ead90 同构对）→引用计数换绑核 dec 旧/inc 新/vt[0] 释放（e0017 域）＝while 环回边 0x6f8a4c2f jne 0x6f8a4ba2")
    ctx1 = seq_at(img, 0x6F8A4716, 8)
    ctx2 = seq_at(img, 0x6F8AA6EB, 8)
    ck("G2.ctx.pair", ctx1 == PIN["ctx1"] and ctx2 == PIN["ctx2"],
       "两 caller 站窗同构＝call 0x6f8a9960(ecx)→mov ecx,·→call 0x6f8a4b00→test eax→mov eax,[·+0x6c]→je/or 0x200（消费形机读）")
    hp = PIN["h_pins"]
    hrows1 = fn_full(img, 0x6F8A4580)
    hh1 = hex(int(hrows1[-1][0], 16) + len(bytes.fromhex(hrows1[-1][1])))
    hrows2 = fn_full(img, 0x6F8AA520)
    hh2 = hex(int(hrows2[-1][0], 16) + len(bytes.fromhex(hrows2[-1][1])))
    got = [[hex(0x6F8A4580), hh1, int(hh1, 16) - 0x6F8A4580, len(hrows1), seq_sha(hrows1),
            vtable_membership(img, 0x6F8A4580), [hex(v) for v in e8_callers(img, 0x6F8A4580)]],
           [hex(0x6F8AA520), hh2, int(hh2, 16) - 0x6F8AA520, len(hrows2), seq_sha(hrows2),
            vtable_membership(img, 0x6F8AA520), [hex(v) for v in e8_callers(img, 0x6F8AA520)]]]
    ck("G3.hosts", got == hp,
       "宿主快照 0x6f8a4580＝%dB/%d（e0278:1611 既档 extent join·own-body 全转录在档）／0x6f8aa520＝%dB/%d（域窗沿留）"
       % (int(hh1, 16) - 0x6F8A4580, len(hrows1), int(hh2, 16) - 0x6F8AA520, len(hrows2)))

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FRONTGATE6-EV（menu 台账 R536＝R535 节沿留移交①兑现）宿主 own-body：")
    L.insert(1, "0x6f8a4b00 363B/125 双尾出口门链体（E8 恰 2∈0x6f8a4580 既档/0x6f8aa520）·零桥只读。")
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
