#!/usr/bin/env python3
# probe_e0271n_frontgate5_ev.py -- MENU-FRONTGATE5-EV（menu 台账 R535＝R534 节沿留移交①兑现；2026-12-20）
#   0x6f5eae80 相邻体 97B own-body 逐句（R534 边界注记件升格）＋caller 宿主 0x6f8a4b00 归容
#   ＋0x6f5f3110 引用域通道谱（E8/E9/dw 零＋imm32 函数指针恰 2）＋姊妹体 0x6f5ea240 join＋'Adro' getter 复钉
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/frontgate3-ev-r533/{recon5→facts5.json→gen_probe5} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271n-frontgate5-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "a_pin": ["0x6f5eae80", "0x6f5eaee1", 97, 31, "3fd094f119a646e5b4eccc72325044dbf52f8a52a3c980de1c15b17caee167ed", [], [["0x6f8a4b46", "0x6f8a4b00"]], [], []],
    "a_seq": [["0x6f5eae80", "55", "push ebp"], ["0x6f5eae81", "8bec", "mov ebp, esp"], ["0x6f5eae83", "83ec3c", "sub esp, 0x3c"], ["0x6f5eae86", "33c0", "xor eax, eax"], ["0x6f5eae88", "894dc8", "mov dword ptr [ebp - 0x38], ecx"], ["0x6f5eae8b", "8945f8", "mov dword ptr [ebp - 8], eax"], ["0x6f5eae8e", "8945f4", "mov dword ptr [ebp - 0xc], eax"], ["0x6f5eae91", "f30f7e45f4", "movq xmm0, qword ptr [ebp - 0xc]"], ["0x6f5eae96", "8945c4", "mov dword ptr [ebp - 0x3c], eax"], ["0x6f5eae99", "8945d4", "mov dword ptr [ebp - 0x2c], eax"], ["0x6f5eae9c", "8945e0", "mov dword ptr [ebp - 0x20], eax"], ["0x6f5eae9f", "8945e4", "mov dword ptr [ebp - 0x1c], eax"], ["0x6f5eaea2", "8945ec", "mov dword ptr [ebp - 0x14], eax"], ["0x6f5eaea5", "a17894b56f", "mov eax, dword ptr [0x6fb59478]"], ["0x6f5eaeaa", "8945f0", "mov dword ptr [ebp - 0x10], eax"], ["0x6f5eaead", "8d45c4", "lea eax, [ebp - 0x3c]"], ["0x6f5eaeb0", "6a01", "push 1"], ["0x6f5eaeb2", "50", "push eax"], ["0x6f5eaeb3", "660fd645cc", "movq qword ptr [ebp - 0x34], xmm0"], ["0x6f5eaeb8", "660fd645d8", "movq qword ptr [ebp - 0x28], xmm0"], ["0x6f5eaebd", "c745e850000d00", "mov dword ptr [ebp - 0x18], 0xd0050"], ["0x6f5eaec4", "e8c704f9ff", "call 0x6f57b390"], ["0x6f5eaec9", "ba10315f6f", "mov edx, 0x6f5f3110"], ["0x6f5eaece", "8bc8", "mov ecx, eax"], ["0x6f5eaed0", "e85b43a4ff", "call 0x6f02f230"], ["0x6f5eaed5", "33c0", "xor eax, eax"], ["0x6f5eaed7", "3945ec", "cmp dword ptr [ebp - 0x14], eax"], ["0x6f5eaeda", "0f95c0", "setne al"], ["0x6f5eaedd", "8be5", "mov esp, ebp"], ["0x6f5eaedf", "5d", "pop ebp"], ["0x6f5eaee0", "c3", "ret "]],
    "pre": [["0x6f5eae7d", "c20400", "ret 4"], ["0x6f5eae80", "55", "push ebp"], ["0x6f5eae81", "8bec", "mov ebp, esp"]],
    "host4b00": ["0x6f8a4b00", "0x6f8a4c6b", 363, 125, "a1a79eaf22a081fd775b01de106d94b4d58f56909b31315c9feb24f71af5fa70"],
    "hctx": [["0x6f8a4b40", "e55d", "in eax, 0x5d"], ["0x6f8a4b42", "c3", "ret "], ["0x6f8a4b43", "8b4e68", "mov ecx, dword ptr [esi + 0x68]"], ["0x6f8a4b46", "e83563d4ff", "call 0x6f5eae80"], ["0x6f8a4b4b", "85c0", "test eax, eax"], ["0x6f8a4b4d", "8b466c", "mov eax, dword ptr [esi + 0x6c]"], ["0x6f8a4b50", "7407", "je 0x6f8a4b59"], ["0x6f8a4b52", "0d00020000", "or eax, 0x200"]],
    "g_pin": ["0x6f5f3110", "0x6f5f3293", 387, 134, "b5a83f3ec20867017eb04a59a12b6bb757c3375fc1a847d363e8a41eb64af62d", [], [], [], ["0x6f5ea32a", "0x6f5eaeca"]],
    "actx": [["0x6f5ea320", "0000", "add byte ptr [eax], al"], ["0x6f5ea322", "0000", "add byte ptr [eax], al"], ["0x6f5ea324", "e86710f9ff", "call 0x6f57b390"], ["0x6f5ea329", "ba10315f6f", "mov edx, 0x6f5f3110"], ["0x6f5ea32e", "8bc8", "mov ecx, eax"], ["0x6f5ea330", "e8fb4ea4ff", "call 0x6f02f230"], ["0x6f5ea335", "837dd000", "cmp dword ptr [ebp - 0x30], 0"], ["0x6f5ea339", "0f8484000000", "je 0x6f5ea3c3"]],
    "adro": ["0x6f57b390", "0x6f57b396", 6, 2, "36e756ab57ed8d22eb2d1364f2980685ceeed544481cb88bc182cf5ea12936b3", [["0x6f57b390", "b86f726441", "mov eax, 0x4164726f"], ["0x6f57b395", "c3", "ret "]]],
}

ARCHIVE = {
    "carry9_site": "0x6f8a4b46",      # battle carry9 探针 L161 callee 站级既档 join
    "r531_a240": "0x6f5ea240",        # R531 面②既档体（420B/135·callers 恰 5）
    "adro_tag": "0x4164726f",         # 'Adro' 4CC（e0264:624 裸 ret 形 join）
    "gate_body": "0x6f5f3110",        # battle carry19 S-BIT29 GATE 体（体级在档）
    "flt_max_global": "0x6fb59478",   # e0250:319 ＝0x7f7fffff
    "order_id": "0xd0050",            # 0xd0xxxx 订单 id 族（HOTKEYTRIG R603 族邻接·本站语义沿留）
    "assoc_prim": "0x6f02f230",       # tag↔回调关联原语（e0246/e0259 形态级在档）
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

    # ---- 0x6f5eae80 own-body（R534 边界注记件升格） ----
    Ap = PIN["a_pin"]
    arows = fn_full(img, 0x6F5EAE80)
    ahi = hex(int(arows[-1][0], 16) + len(bytes.fromhex(arows[-1][1])))
    ck("G1.ae80.extent",
       [arows[0][0], ahi, int(ahi, 16) - int(arows[0][0], 16), len(arows), seq_sha(arows)] == Ap[:5]
       and arows[-1][2].strip() == "ret",
       "[%s,%s) %dB/%d·尾 bare ret（R534 边界注记件升格 own-body）"
       % (arows[0][0], ahi, int(ahi, 16) - int(arows[0][0], 16), len(arows)))
    ck("G1.ae80.seq", arows == PIN["a_seq"], "SEQ %d 条 vs PIN" % len(arows))
    pre = seq_at(img, 0x6F5EAE7D, 3)
    ck("G1.ae80.boundary", pre == PIN["pre"],
       "打包区边界复钉＝0x6f5eae7d ret 4（0x6f5ead90 own-body 尾）→0x6f5eae80 序言·无 cc 墙")
    mem = vtable_membership(img, 0x6F5EAE80)
    c8 = e8_callers(img, 0x6F5EAE80)
    hosts = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in c8]
    e9n = [hex(v) for v in e9_callers(img, 0x6F5EAE80)]
    dwn = data_dword_refs(img, 0x6F5EAE80)
    ck("G1.ae80.channel",
       mem == Ap[5] == [] and hosts == Ap[6] == [["0x6f8a4b46", "0x6f8a4b00"]]
       and e9n == Ap[7] == [] and dwn == Ap[8] == [],
       "membership 0＝非虚·E8 恰 1 站 0x6f8a4b46∈0x6f8a4b00（carry9 L161 站级 join·宿主归容）＋E9 0＋dw 0＝唯一直调通道")
    texts = [t for _, _, t in arows]
    zero_eax = [t for t in texts if t in ("mov dword ptr [ebp - 0x3c], eax", "mov dword ptr [ebp - 0x2c], eax",
                                          "mov dword ptr [ebp - 0x20], eax", "mov dword ptr [ebp - 0x1c], eax",
                                          "mov dword ptr [ebp - 0x14], eax", "mov dword ptr [ebp - 8], eax",
                                          "mov dword ptr [ebp - 0xc], eax")]
    ck("G1.ae80.init",
       len(zero_eax) == 7
       and "mov dword ptr [ebp - 0x10], eax" in texts
       and "mov eax, dword ptr [0x6fb59478]" in texts
       and "mov dword ptr [ebp - 0x18], 0xd0050" in texts
       and texts.count("movq qword ptr [ebp - 0x34], xmm0") == 1
       and "mov dword ptr [ebp - 0x38], ecx" in texts,
       "出参结构零域构造形 {[ebp-0x3c..-0x14]=0＋movq 零对 [-0x34]/[-0x28]＋[ebp-0x18]=0xd0050（订单 id 族·语义沿留）＋[ebp-0x10]=FLT_MAX（0x6fb59478·e0250:319）＋[ebp-0x38]=ecx this 保存}")
    chain = [t for _, _, t in arows if t in ("call 0x6f57b390", "mov edx, 0x6f5f3110", "mov ecx, eax", "call 0x6f02f230")]
    ck("G1.ae80.callchain",
       chain == ["call 0x6f57b390", "mov edx, 0x6f5f3110", "mov ecx, eax", "call 0x6f02f230"],
       "0x6f57b390()＝'Adro' tag→0x6f02f230(ecx=tag, edx=0x6f5f3110 回调指针, 栈 {1,&[ebp-0x3c] out 结构})＝tag↔回调关联原语形（e0246/e0259 形态级在档）")
    ck("G1.ae80.ret",
       "cmp dword ptr [ebp - 0x14], eax" in texts and "setne al" in texts
       and "mov esp, ebp" in texts and arows[-1][2].strip() == "ret",
       "返 [ebp-0x14]!=0 布尔（out 结构 [ebp-0x14] 域＝0x6f02f230 出参写回形机读照录）·bare ret")

    # ---- caller 宿主 0x6f8a4b00（carry9 join·体级沿留 battle 域窗） ----
    Hp = PIN["host4b00"]
    hrows = fn_full(img, 0x6F8A4B00)
    hhi = hex(int(hrows[-1][0], 16) + len(bytes.fromhex(hrows[-1][1])))
    ck("G2.host.4b00",
       [hex(0x6F8A4B00), hhi, int(hhi, 16) - 0x6F8A4B00, len(hrows), seq_sha(hrows)] == Hp,
       "宿主 0x6f8a4b00＝[0x6f8a4b00,%s) %dB/%d（身份快照·体级沿留 battle 域窗）"
       % (hhi, int(hhi, 16) - 0x6F8A4B00, len(hrows)))
    hctx = seq_at(img, 0x6F8A4B40, 8)
    ck("G2.host.ctx", hctx == PIN["hctx"],
       "callee 站窗＝mov ecx,[esi+0x68]→call 0x6f5eae80→test eax→mov eax,[esi+0x6c]→je/or eax,0x200＝消费形机读")

    # ---- 0x6f5f3110 引用域通道谱（carry19 体级在档·本窗补通道定谳） ----
    Gp = PIN["g_pin"]
    grows = fn_full(img, 0x6F5F3110)
    ghi = hex(int(grows[-1][0], 16) + len(bytes.fromhex(grows[-1][1])))
    gc8 = e8_callers(img, 0x6F5F3110)
    gc9 = [hex(v) for v in e9_callers(img, 0x6F5F3110)]
    gdw = data_dword_refs(img, 0x6F5F3110)
    tb = img.data[img.traw:img.traw + img.tn]
    needle = struct.pack("<I", 0x6F5F3110)
    gimm = []
    i = tb.find(needle)
    while i >= 0:
        gimm.append(hex(img.tva + i))
        i = tb.find(needle, i + 1)
    ck("G3.gate.3110",
       [hex(0x6F5F3110), ghi, int(ghi, 16) - 0x6F5F3110, len(grows), seq_sha(grows)] == Gp[:5]
       and [hex(v) for v in gc8] == Gp[5] == [] and gc9 == Gp[6] == []
       and gdw == Gp[7] == [] and gimm == Gp[8] == ["0x6f5ea32a", "0x6f5eaeca"],
       "0x6f5f3110＝[0x6f5f3110,%s) %dB/%d（carry19 S-BIT29 GATE 体·体级在档）＝通道谱 E8 0＋E9 0＋dw 0＋.text imm32 恰 2 {0x6f5ea32a, 0x6f5eaeca}＝纯函数指针通道（carry19 面补强读法机读照录）"
       % (ghi, int(ghi, 16) - 0x6F5F3110, len(grows)))

    # ---- 姊妹引用 0x6f5ea32a∈0x6f5ea240（R531 既档） ----
    a240 = containing_fn(img, 0x6F5EA32A)
    actx = seq_at(img, 0x6F5EA320, 8)
    ck("G4.sister.a240",
       a240 == int(ARCHIVE["r531_a240"], 16) and actx == PIN["actx"],
       "0x6f5ea32a∈0x6f5ea240＝R531 面②既档体（420B/135 extent join）＝姊妹体同形（call 0x6f57b390→mov edx,0x6f5f3110→call 0x6f02f230 三度实坐）")

    # ---- 'Adro' getter 复钉 ----
    AD = PIN["adro"]
    adrows = fn_full(img, 0x6F57B390)
    adhi = hex(int(adrows[-1][0], 16) + len(bytes.fromhex(adrows[-1][1])))
    ck("G5.adro.getter",
       [hex(0x6F57B390), adhi, int(adhi, 16) - 0x6F57B390, len(adrows), seq_sha(adrows)] == AD[:5]
       and [t.strip() for _, _, t in adrows] == ["mov eax, 0x4164726f", "ret"]
       and ARCHIVE["adro_tag"] == "0x4164726f",
       "0x6f57b390＝6B/2 mov eax,0x4164726f('Adro'); ret＝e0264:624 裸 ret 形逐位 join（6B 常量 getter 族·e0328:1081 同族 join）")

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FRONTGATE5-EV（menu 台账 R535＝R534 节沿留移交①兑现）相邻体 own-body：")
    L.insert(1, "0x6f5eae80 97B/31·'Adro'+回调关联查询体（E8 恰 1∈0x6f8a4b00）＋0x6f5f3110 纯函数指针通道谱·零桥只读。")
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
