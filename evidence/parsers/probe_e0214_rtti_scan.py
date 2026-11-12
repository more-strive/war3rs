# probe_e0214_rtti_scan.py v1 (2026-11-12, E-0214 录像 .w3g 链取证窗·零桥)
# 零桥 RTTI 扫描：TD 名 → TD 基址 → COL 引用 → vtable → 构造点(vtable 写入) → 命令码立即数。
# 输入: testdata/WarcraftIIIFrozenThrone/Game.dll (sha256 必须等于 BASE_SHA)。
# 输出: 确定性文本摘要（stdout），双跑同哈希。
# 方法（x86 MSVC RTTI，E-0031/E-0199 先例）:
#   TypeDescriptor = {vfptr(4), spare(4), name...} —— 名字串 VA-0x8 = TD 基址；
#   CompleteObjectLocator(x86) = {sig, offset, cdOffset, pTypeDescriptor VA(+0xC), pClassDescriptor(+0x10)}；
#   vtable[-1]（基址-4）= COL VA；构造点 = .text 内 `C7 01 <vt VA>`（mov dword[ecx], imm32），
#   其后 96B 内找 `C7 41 08 imm32`（mov dword[ecx+8], imm）= CNetCommand 命令码（E-0178 形态）。
import hashlib, struct, re

BASE_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
PATH = "testdata/WarcraftIIIFrozenThrone/Game.dll"

NAMES = [
    ".?AVNetGameStore@@",
    ".?AVNetGameLoadFile@@",
    ".?AVNetGameLoadStore@@",
    ".?AVNetGameLoadSource@@",
    ".?AVCNetCommandReplayBase@@",
    ".?AVCNetCommandReplayDataCompressed@@",
    ".?AVCNetCommandReplayDataUncompressed@@",
    ".?AVCNetCommandReplayDataDone@@",
    ".?AVCNetCommandReplayViewSpeedDecrement@@",
    ".?AVCNetCommandReplayViewSpeedIncrement@@",
    ".?AVCNetCommandBase@@",
    ".?AVCDataStore@@",
]

class PE:
    def __init__(self, data):
        self.data = data
        pe_off = struct.unpack_from("<I", data, 0x3C)[0]
        assert data[pe_off:pe_off+4] == b"PE\0\0", "not PE"
        opt_off = pe_off + 24
        self.image_base = struct.unpack_from("<I", data, opt_off + 28)[0]
        num_sec = struct.unpack_from("<H", data, pe_off + 6)[0]
        opt_size = struct.unpack_from("<H", data, pe_off + 20)[0]
        sec_off = opt_off + opt_size
        self.sections = []
        for i in range(num_sec):
            b = sec_off + i * 40
            nm = data[b:b+8].rstrip(b"\0").decode()
            vsize, va, rsize, rva = struct.unpack_from("<IIII", data, b+8)
            self.sections.append((nm, self.image_base + va, vsize, rva, rsize))
    def off2va(self, off):
        for nm, sva, vsize, rva, rsize in self.sections:
            if rva <= off < rva + rsize:
                return sva + (off - rva)
        return None
    def va2off(self, va):
        for nm, sva, vsize, rva, rsize in self.sections:
            if sva <= va < sva + vsize:
                o = va - sva + rva
                if o + 1 <= len(self.data) and (o - rva) < rsize:
                    return o
        return None
    def sec(self, name):
        for s in self.sections:
            if s[0] == name:
                return s
        return None

def main():
    data = open(PATH, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == BASE_SHA, "target hash mismatch: " + sha
    pe = PE(data)
    print("target", PATH, sha, "imagebase=0x%08x" % pe.image_base)
    for nm, sva, vsize, rva, rsize in pe.sections:
        print("section %s VA=0x%08x VSize=0x%x RawOff=0x%x RawSize=0x%x" % (nm, sva, vsize, rva, rsize))
    text = pe.sec(".text")
    text_blob = data[text[3]:text[3]+text[4]]

    def find_all(needle):
        hits, pos = [], 0
        while True:
            i = data.find(needle, pos)
            if i < 0:
                return hits
            hits.append(i)
            pos = i + 1

    for name in NAMES:
        i = data.find(name.encode())
        if i < 0:
            print("TD %s: NOT FOUND" % name)
            continue
        name_va = pe.off2va(i)
        td_va = name_va - 8
        vf_off = pe.va2off(td_va)
        vfptr = struct.unpack_from("<I", data, vf_off)[0]
        print("TD %s name@0x%08x base=0x%08x vfptr=0x%08x" % (name, name_va, td_va, vfptr))
        for h in find_all(struct.pack("<I", td_va)):
            col_off = h - 0xC
            if col_off < 0:
                continue
            sig, offs, cd, ptd, pcd = struct.unpack_from("<IIIII", data, col_off)
            if ptd != td_va or sig not in (0, 1):
                continue
            col_va = pe.off2va(col_off)
            if col_va is None:
                continue
            print("  COL 0x%08x sig=%d off=%#x cd=%#x pcd=0x%08x" % (col_va, sig, offs, cd, pcd))
            for h2 in find_all(struct.pack("<I", col_va)):
                vt_va = pe.off2va(h2 + 4)
                if vt_va is None:
                    continue
                slots = []
                for k in range(12):
                    so = pe.va2off(vt_va + 4 * k)
                    if so is None:
                        break
                    slots.append("0x%08x" % struct.unpack_from("<I", data, so)[0])
                print("    vtable 0x%08x slots[%d]: %s" % (vt_va, len(slots), ", ".join(slots)))
                for j in find_all(b"\xc7\x01" + struct.pack("<I", vt_va)):
                    if not (text[3] <= j < text[3] + text[4]):
                        continue
                    site_va = pe.off2va(j)
                    cmd = None
                    if site_va:
                        code = data[j:j+96]
                        m = re.search(rb"\xc7\x41\x08(....)", code, re.S)
                        if m:
                            cmd = struct.unpack("<I", m.group(1))[0]
                    print("      ctor site 0x%08x cmdcode=%s" % (site_va, ("0x%08x" % cmd) if cmd is not None else "none"))
    print("scan complete")

main()
