#!/usr/bin/env python3
# probe_e0271m_frontgate4_ev.py -- MENU-FRONTGATE4-EV（menu 台账 R534＝R533 节沿留移交①兑现；2026-12-20）
#   三件零在档 callee own-body：0x6f5ead90（240B/SEH 帧＋GS·引用计数守卫查询体）/0x6f5e9e50（100B/vt+0xb8→0x6f03c3b0 布点搜索）/0x6f3f1200（169B/双形分派＋发射对）
#   ＋caller census（E8 站全 R533 既钉 join）＋0x6fbeb6a8 常量域谱（.text imm 恰 2）
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/frontgate3-ev-r533/{recon4→facts4.json→gen_probe4} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271m-frontgate4-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "a_pin": ["0x6f5ead90", "0x6f5eae80", 240, 87, "53b5eba4e3f04c055e0083016ca8ca4f18be246dfc001be6f54190c71f79fbdb", [], [["0x6f5e43aa", "0x6f5e4330"]], [], [], [["0x6f5eadd7", "0x6f044150"], ["0x6f5eadea", "0x6f667360"], ["0x6f5eadfc", "0x6f02fbf0"], ["0x6f5eae42", "0x6f03e260"]], [["0x6f5eadf5", "edx + 0x1c"], ["0x6f5eae68", "edx"]], ["+0x164", "+0x19c", "+0x1a0", "+0x1c", "+0x24", "+0x48", "+0x50", "-0x10", "-0x14", "-0x18", "-0x1c", "-0x20", "-0xc", "0x6fb6a774"]],
    "a_seq": [["0x6f5ead90", "55", "push ebp"], ["0x6f5ead91", "8bec", "mov ebp, esp"], ["0x6f5ead93", "6aff", "push -1"], ["0x6f5ead95", "68c0cc916f", "push 0x6f91ccc0"], ["0x6f5ead9a", "64a100000000", "mov eax, dword ptr fs:[0]"], ["0x6f5eada0", "50", "push eax"], ["0x6f5eada1", "83ec14", "sub esp, 0x14"], ["0x6f5eada4", "53", "push ebx"], ["0x6f5eada5", "56", "push esi"], ["0x6f5eada6", "57", "push edi"], ["0x6f5eada7", "a174a7b66f", "mov eax, dword ptr [0x6fb6a774]"], ["0x6f5eadac", "33c5", "xor eax, ebp"], ["0x6f5eadae", "50", "push eax"], ["0x6f5eadaf", "8d45f4", "lea eax, [ebp - 0xc]"], ["0x6f5eadb2", "64a300000000", "mov dword ptr fs:[0], eax"], ["0x6f5eadb8", "8955e0", "mov dword ptr [ebp - 0x20], edx"], ["0x6f5eadbb", "8bf9", "mov edi, ecx"], ["0x6f5eadbd", "897df0", "mov dword ptr [ebp - 0x10], edi"], ["0x6f5eadc0", "8b87a0010000", "mov eax, dword ptr [edi + 0x1a0]"], ["0x6f5eadc6", "8d8f9c010000", "lea ecx, [edi + 0x19c]"], ["0x6f5eadcc", "2301", "and eax, dword ptr [ecx]"], ["0x6f5eadce", "83f8ff", "cmp eax, -1"], ["0x6f5eadd1", "7504", "jne 0x6f5eadd7"], ["0x6f5eadd3", "33db", "xor ebx, ebx"], ["0x6f5eadd5", "eb07", "jmp 0x6f5eadde"], ["0x6f5eadd7", "e87493a5ff", "call 0x6f044150"], ["0x6f5eaddc", "8bd8", "mov ebx, eax"], ["0x6f5eadde", "33f6", "xor esi, esi"], ["0x6f5eade0", "8975ec", "mov dword ptr [ebp - 0x14], esi"], ["0x6f5eade3", "8975fc", "mov dword ptr [ebp - 4], esi"], ["0x6f5eade6", "85db", "test ebx, ebx"], ["0x6f5eade8", "7426", "je 0x6f5eae10"], ["0x6f5eadea", "e871c50700", "call 0x6f667360"], ["0x6f5eadef", "8b13", "mov edx, dword ptr [ebx]"], ["0x6f5eadf1", "8bcb", "mov ecx, ebx"], ["0x6f5eadf3", "8bf8", "mov edi, eax"], ["0x6f5eadf5", "ff521c", "call dword ptr [edx + 0x1c]"], ["0x6f5eadf8", "8bd7", "mov edx, edi"], ["0x6f5eadfa", "8bc8", "mov ecx, eax"], ["0x6f5eadfc", "e8ef4da4ff", "call 0x6f02fbf0"], ["0x6f5eae01", "8b7df0", "mov edi, dword ptr [ebp - 0x10]"], ["0x6f5eae04", "85c0", "test eax, eax"], ["0x6f5eae06", "7408", "je 0x6f5eae10"], ["0x6f5eae08", "ff4304", "inc dword ptr [ebx + 4]"], ["0x6f5eae0b", "8bf3", "mov esi, ebx"], ["0x6f5eae0d", "8975ec", "mov dword ptr [ebp - 0x14], esi"], ["0x6f5eae10", "c745fc01000000", "mov dword ptr [ebp - 4], 1"], ["0x6f5eae17", "85f6", "test esi, esi"], ["0x6f5eae19", "7437", "je 0x6f5eae52"], ["0x6f5eae1b", "8b4624", "mov eax, dword ptr [esi + 0x24]"], ["0x6f5eae1e", "3b4508", "cmp eax, dword ptr [ebp + 8]"], ["0x6f5eae21", "752f", "jne 0x6f5eae52"], ["0x6f5eae23", "8b4648", "mov eax, dword ptr [esi + 0x48]"], ["0x6f5eae26", "8d8f64010000", "lea ecx, [edi + 0x164]"], ["0x6f5eae2c", "8945e4", "mov dword ptr [ebp - 0x1c], eax"], ["0x6f5eae2f", "8b4650", "mov eax, dword ptr [esi + 0x50]"], ["0x6f5eae32", "8945e8", "mov dword ptr [ebp - 0x18], eax"], ["0x6f5eae35", "8d45e8", "lea eax, [ebp - 0x18]"], ["0x6f5eae38", "6a01", "push 1"], ["0x6f5eae3a", "50", "push eax"], ["0x6f5eae3b", "8d45e4", "lea eax, [ebp - 0x1c]"], ["0x6f5eae3e", "50", "push eax"], ["0x6f5eae3f", "ff75e0", "push dword ptr [ebp - 0x20]"], ["0x6f5eae42", "e81934a5ff", "call 0x6f03e260"], ["0x6f5eae47", "85c0", "test eax, eax"], ["0x6f5eae49", "7407", "je 0x6f5eae52"], ["0x6f5eae4b", "bf01000000", "mov edi, 1"], ["0x6f5eae50", "eb02", "jmp 0x6f5eae54"], ["0x6f5eae52", "33ff", "xor edi, edi"], ["0x6f5eae54", "c745fcffffffff", "mov dword ptr [ebp - 4], 0xffffffff"], ["0x6f5eae5b", "85f6", "test esi, esi"], ["0x6f5eae5d", "740b", "je 0x6f5eae6a"], ["0x6f5eae5f", "ff4e04", "dec dword ptr [esi + 4]"], ["0x6f5eae62", "7506", "jne 0x6f5eae6a"], ["0x6f5eae64", "8b16", "mov edx, dword ptr [esi]"], ["0x6f5eae66", "8bce", "mov ecx, esi"], ["0x6f5eae68", "ff12", "call dword ptr [edx]"], ["0x6f5eae6a", "8bc7", "mov eax, edi"], ["0x6f5eae6c", "8b4df4", "mov ecx, dword ptr [ebp - 0xc]"], ["0x6f5eae6f", "64890d00000000", "mov dword ptr fs:[0], ecx"], ["0x6f5eae76", "59", "pop ecx"], ["0x6f5eae77", "5f", "pop edi"], ["0x6f5eae78", "5e", "pop esi"], ["0x6f5eae79", "5b", "pop ebx"], ["0x6f5eae7a", "8be5", "mov esp, ebp"], ["0x6f5eae7c", "5d", "pop ebp"], ["0x6f5eae7d", "c20400", "ret 4"]],
    "b_pin": ["0x6f5e9e50", "0x6f5e9eb4", 100, 40, "9a7071b11aaa7998ed239c5ce6532d966ef43b9d045b31cd91fb8e0e048d7078", [], [["0x6f5e4434", "0x6f5e4330"]], [], [], [["0x6f5e9e73", "0x6f03b720"], ["0x6f5e9ea7", "0x6f03c3b0"]], [["0x6f5e9e5e", "eax + 0xb8"]], ["+0x34", "+0xb8", "-0x10", "-0x14", "-0x18", "-0x1c", "-0x20", "-0xc"]],
    "b_seq": [["0x6f5e9e50", "55", "push ebp"], ["0x6f5e9e51", "8bec", "mov ebp, esp"], ["0x6f5e9e53", "83ec20", "sub esp, 0x20"], ["0x6f5e9e56", "56", "push esi"], ["0x6f5e9e57", "8bf1", "mov esi, ecx"], ["0x6f5e9e59", "57", "push edi"], ["0x6f5e9e5a", "8bfa", "mov edi, edx"], ["0x6f5e9e5c", "8b06", "mov eax, dword ptr [esi]"], ["0x6f5e9e5e", "ff90b8000000", "call dword ptr [eax + 0xb8]"], ["0x6f5e9e64", "8b4e34", "mov ecx, dword ptr [esi + 0x34]"], ["0x6f5e9e67", "894dfc", "mov dword ptr [ebp - 4], ecx"], ["0x6f5e9e6a", "8d4dec", "lea ecx, [ebp - 0x14]"], ["0x6f5e9e6d", "51", "push ecx"], ["0x6f5e9e6e", "8bc8", "mov ecx, eax"], ["0x6f5e9e70", "8945f8", "mov dword ptr [ebp - 8], eax"], ["0x6f5e9e73", "e8a818a5ff", "call 0x6f03b720"], ["0x6f5e9e78", "8b45ec", "mov eax, dword ptr [ebp - 0x14]"], ["0x6f5e9e7b", "8d55e0", "lea edx, [ebp - 0x20]"], ["0x6f5e9e7e", "6a00", "push 0"], ["0x6f5e9e80", "ff7508", "push dword ptr [ebp + 8]"], ["0x6f5e9e83", "8945e0", "mov dword ptr [ebp - 0x20], eax"], ["0x6f5e9e86", "8bcf", "mov ecx, edi"], ["0x6f5e9e88", "8b45f0", "mov eax, dword ptr [ebp - 0x10]"], ["0x6f5e9e8b", "8945e4", "mov dword ptr [ebp - 0x1c], eax"], ["0x6f5e9e8e", "8b45f4", "mov eax, dword ptr [ebp - 0xc]"], ["0x6f5e9e91", "6a01", "push 1"], ["0x6f5e9e93", "8945e8", "mov dword ptr [ebp - 0x18], eax"], ["0x6f5e9e96", "8d45fc", "lea eax, [ebp - 4]"], ["0x6f5e9e99", "50", "push eax"], ["0x6f5e9e9a", "6a01", "push 1"], ["0x6f5e9e9c", "8d45f8", "lea eax, [ebp - 8]"], ["0x6f5e9e9f", "50", "push eax"], ["0x6f5e9ea0", "6800020000", "push 0x200"], ["0x6f5e9ea5", "6a00", "push 0"], ["0x6f5e9ea7", "e80425a5ff", "call 0x6f03c3b0"], ["0x6f5e9eac", "5f", "pop edi"], ["0x6f5e9ead", "5e", "pop esi"], ["0x6f5e9eae", "8be5", "mov esp, ebp"], ["0x6f5e9eb0", "5d", "pop ebp"], ["0x6f5e9eb1", "c20400", "ret 4"]],
    "d_pin": ["0x6f3f1200", "0x6f3f12a9", 169, 66, "55aaa5c373b80141cc169ab941285dc32fb932ee9deba185513f7ad0732275cb", [], [["0x6f591032", "0x6f590fd0"], ["0x6f5e88eb", "0x6f5e8700"]], [], [], [["0x6f3f120f", "0x6f038ae0"], ["0x6f3f125e", "0x6f67e640"], ["0x6f3f1289", "0x6f66b060"], ["0x6f3f129d", "0x6f662bf0"]], [["0x6f3f121a", "edx + 0x314"], ["0x6f3f1228", "eax + 0x368"], ["0x6f3f1230", "eax + 0x348"], ["0x6f3f1249", "eax + 0xa0"], ["0x6f3f1254", "eax + 0xec"], ["0x6f3f1269", "edx + 0x34c"], ["0x6f3f127a", "edx + 0x34c"]], ["+0x10", "+0x14", "+0x30", "+0x314", "+0x348", "+0x34c", "+0x368", "+0xa0", "+0xc", "+0xec"]],
    "d_seq": [["0x6f3f1200", "55", "push ebp"], ["0x6f3f1201", "8bec", "mov ebp, esp"], ["0x6f3f1203", "53", "push ebx"], ["0x6f3f1204", "56", "push esi"], ["0x6f3f1205", "8bf1", "mov esi, ecx"], ["0x6f3f1207", "57", "push edi"], ["0x6f3f1208", "8b7e30", "mov edi, dword ptr [esi + 0x30]"], ["0x6f3f120b", "85ff", "test edi, edi"], ["0x6f3f120d", "7507", "jne 0x6f3f1216"], ["0x6f3f120f", "e8cc78c4ff", "call 0x6f038ae0"], ["0x6f3f1214", "8bf8", "mov edi, eax"], ["0x6f3f1216", "8b16", "mov edx, dword ptr [esi]"], ["0x6f3f1218", "8bce", "mov ecx, esi"], ["0x6f3f121a", "ff9214030000", "call dword ptr [edx + 0x314]"], ["0x6f3f1220", "85c0", "test eax, eax"], ["0x6f3f1222", "8bce", "mov ecx, esi"], ["0x6f3f1224", "8b06", "mov eax, dword ptr [esi]"], ["0x6f3f1226", "7408", "je 0x6f3f1230"], ["0x6f3f1228", "ff9068030000", "call dword ptr [eax + 0x368]"], ["0x6f3f122e", "eb06", "jmp 0x6f3f1236"], ["0x6f3f1230", "ff9048030000", "call dword ptr [eax + 0x348]"], ["0x6f3f1236", "6a00", "push 0"], ["0x6f3f1238", "6a00", "push 0"], ["0x6f3f123a", "ff7510", "push dword ptr [ebp + 0x10]"], ["0x6f3f123d", "8bd8", "mov ebx, eax"], ["0x6f3f123f", "8bce", "mov ecx, esi"], ["0x6f3f1241", "ff750c", "push dword ptr [ebp + 0xc]"], ["0x6f3f1244", "8b06", "mov eax, dword ptr [esi]"], ["0x6f3f1246", "ff7508", "push dword ptr [ebp + 8]"], ["0x6f3f1249", "ff90a0000000", "call dword ptr [eax + 0xa0]"], ["0x6f3f124f", "50", "push eax"], ["0x6f3f1250", "8b07", "mov eax, dword ptr [edi]"], ["0x6f3f1252", "8bcf", "mov ecx, edi"], ["0x6f3f1254", "ff90ec000000", "call dword ptr [eax + 0xec]"], ["0x6f3f125a", "8bd0", "mov edx, eax"], ["0x6f3f125c", "8bcb", "mov ecx, ebx"], ["0x6f3f125e", "e8ddd32800", "call 0x6f67e640"], ["0x6f3f1263", "8b16", "mov edx, dword ptr [esi]"], ["0x6f3f1265", "8bce", "mov ecx, esi"], ["0x6f3f1267", "8bd8", "mov ebx, eax"], ["0x6f3f1269", "ff924c030000", "call dword ptr [edx + 0x34c]"], ["0x6f3f126f", "a900000002", "test eax, 0x2000000"], ["0x6f3f1274", "741f", "je 0x6f3f1295"], ["0x6f3f1276", "8b16", "mov edx, dword ptr [esi]"], ["0x6f3f1278", "8bce", "mov ecx, esi"], ["0x6f3f127a", "ff924c030000", "call dword ptr [edx + 0x34c]"], ["0x6f3f1280", "2500080000", "and eax, 0x800"], ["0x6f3f1285", "8bcf", "mov ecx, edi"], ["0x6f3f1287", "50", "push eax"], ["0x6f3f1288", "53", "push ebx"], ["0x6f3f1289", "e8d29d2700", "call 0x6f66b060"], ["0x6f3f128e", "5f", "pop edi"], ["0x6f3f128f", "5e", "pop esi"], ["0x6f3f1290", "5b", "pop ebx"], ["0x6f3f1291", "5d", "pop ebp"], ["0x6f3f1292", "c21000", "ret 0x10"], ["0x6f3f1295", "6a01", "push 1"], ["0x6f3f1297", "ff7514", "push dword ptr [ebp + 0x14]"], ["0x6f3f129a", "8bcf", "mov ecx, edi"], ["0x6f3f129c", "53", "push ebx"], ["0x6f3f129d", "e84e192700", "call 0x6f662bf0"], ["0x6f3f12a2", "5f", "pop edi"], ["0x6f3f12a3", "5e", "pop esi"], ["0x6f3f12a4", "5b", "pop ebx"], ["0x6f3f12a5", "5d", "pop ebp"], ["0x6f3f12a6", "c21000", "ret 0x10"]],
    "ctx_ad": [["0x6f5e438e", "f6432001", "test byte ptr [ebx + 0x20], 1"], ["0x6f5e4392", "0f84b7000000", "je 0x6f5e444f"], ["0x6f5e4398", "8b03", "mov eax, dword ptr [ebx]"], ["0x6f5e439a", "8bcb", "mov ecx, ebx"], ["0x6f5e439c", "ff9008030000", "call dword ptr [eax + 0x308]"], ["0x6f5e43a2", "50", "push eax"], ["0x6f5e43a3", "baa8b6be6f", "mov edx, 0x6fbeb6a8"], ["0x6f5e43a8", "8bce", "mov ecx, esi"], ["0x6f5e43aa", "e8e1690000", "call 0x6f5ead90"], ["0x6f5e43af", "85c0", "test eax, eax"], ["0x6f5e43b1", "0f8598000000", "jne 0x6f5e444f"], ["0x6f5e43b7", "6a01", "push 1"], ["0x6f5e43b9", "6a01", "push 1"], ["0x6f5e43bb", "50", "push eax"]],
    "ctx_e9": [["0x6f5e4401", "e8aab61800", "call 0x6f76fab0"], ["0x6f5e4406", "8b4d08", "mov ecx, dword ptr [ebp + 8]"], ["0x6f5e4409", "8d55e0", "lea edx, [ebp - 0x20]"], ["0x6f5e440c", "d95df8", "fstp dword ptr [ebp - 8]"], ["0x6f5e440f", "8b45f8", "mov eax, dword ptr [ebp - 8]"], ["0x6f5e4412", "8945e8", "mov dword ptr [ebp - 0x18], eax"], ["0x6f5e4415", "8d45ec", "lea eax, [ebp - 0x14]"], ["0x6f5e4418", "50", "push eax"], ["0x6f5e4419", "897de0", "mov dword ptr [ebp - 0x20], edi"], ["0x6f5e441c", "8975e4", "mov dword ptr [ebp - 0x1c], esi"], ["0x6f5e441f", "c745f400000000", "mov dword ptr [ebp - 0xc], 0"], ["0x6f5e4426", "c745f000000000", "mov dword ptr [ebp - 0x10], 0"], ["0x6f5e442d", "c745ec00000000", "mov dword ptr [ebp - 0x14], 0"]],
    "ctx_12": [["0x6f5e88d8", "e8338afaff", "call 0x6f591310"], ["0x6f5e88dd", "6a01", "push 1"], ["0x6f5e88df", "8d45d8", "lea eax, [ebp - 0x28]"], ["0x6f5e88e2", "8bce", "mov ecx, esi"], ["0x6f5e88e4", "50", "push eax"], ["0x6f5e88e5", "8d45d4", "lea eax, [ebp - 0x2c]"], ["0x6f5e88e8", "50", "push eax"], ["0x6f5e88e9", "6a00", "push 0"], ["0x6f5e88eb", "e81089e0ff", "call 0x6f3f1200"]],
    "bound2": [["0x6f5eae80", "55", "push ebp"], ["0x6f5eae81", "8bec", "mov ebp, esp"], ["0x6f5eae83", "83ec3c", "sub esp, 0x3c"], ["0x6f5eae86", "33c0", "xor eax, eax"], ["0x6f5eae88", "894dc8", "mov dword ptr [ebp - 0x38], ecx"]],
}

ARCHIVE = {
    "r533_face1": "0x6f5e4330",   # R533 面一（本窗前身刀）
    "r533_face2": "0x6f5e8700",   # R533 面二
    "adro_body": "0x6f590fd0",    # 'Adro' 域（e0264:624 join）
    "const_b6a8": "0x6fbeb6a8",   # R533 面一 edx 常量＝.data BSS 运行期
    "flt_max_global": "0x6fb59478",  # e0250:319 ＝0x7f7fffff 钉值
    "gs_cookie": "0x6fb6a774",    # e0134 既档 /GS cookie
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

    # ---- 面① 0x6f5ead90 own-body（240B·打包区边界注记） ----
    Ap = PIN["a_pin"]
    allrows = fn_full(img, 0x6F5EAD90)
    arows = [r for r in allrows if int(r[0], 16) < 0x6F5EAE80]
    ahi = hex(int(arows[-1][0], 16) + len(bytes.fromhex(arows[-1][1])))
    ck("G1.ad90.extent",
       [arows[0][0], ahi, int(ahi, 16) - int(arows[0][0], 16), len(arows), seq_sha(arows)] == Ap[:5]
       and arows[-1][2].strip() == "ret 4",
       "[%s,%s) %dB/%d·尾 ret 4＝own-body extent（打包区边界注记＝尾 ret 后无 cc 墙）"
       % (arows[0][0], ahi, int(ahi, 16) - int(arows[0][0], 16), len(arows)))
    ck("G1.ad90.seq", arows == PIN["a_seq"], "SEQ %d 条 vs PIN（head %s）" % (len(arows), arows[0][1]))
    wall = img.data[img.va2off(0x6F5EAE7D):img.va2off(0x6F5EAE7D) + 6]
    b2 = seq_at(img, 0x6F5EAE80, 5)
    ck("G1.ad90.boundary",
       wall.hex() == "c20400558bec" and b2 == PIN["bound2"],
       "0x6f5eae7d ret 4 后无 cc 墙·0x6f5eae80 起相邻体（55 8b ec 83 ec 3c）＝打包区边界机读注记·第二件沿留域窗")
    vtab = vtable_membership(img, 0x6F5EAD90)
    c8 = e8_callers(img, 0x6F5EAD90)
    hosts = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in c8]
    e9n = [hex(v) for v in e9_callers(img, 0x6F5EAD90)]
    dwn = data_dword_refs(img, 0x6F5EAD90)
    ck("G1.ad90.channel",
       [[m["vft"], m["slot"], m["name"]] for m in vtab] == Ap[5] == []
       and hosts == Ap[6] == [["0x6f5e43aa", "0x6f5e4330"]]
       and e9n == Ap[7] == [] and dwn == Ap[8] == [],
       "membership 0＝非虚·E8 恰 1 站 0x6f5e43aa∈0x6f5e4330（R533 面一 join）＋E9 0＋dw 0＝唯一直调通道")
    ajcc, acalls, aiats, adisps = walk_analyze(img, arows)
    ck("G1.ad90.jcc", all(j[2] for j in ajcc) and len(ajcc) == 10,
       "jcc/jmp 恰 %d 条全体内" % len(ajcc))
    ck("G1.ad90.calls", acalls == Ap[9],
       "直调恰 %d {0x6f044150 rec 解析/0x6f667360/0x6f02fbf0（e0310:603 查库只引用）/0x6f03e260（e0264:702(c) 同形）}＝own-body 截断面（0x6f57b390/0x6f02f230 两件属相邻体沿留件）" % len(acalls))
    ck("G1.ad90.disps", adisps == Ap[11] and ARCHIVE["gs_cookie"] in adisps and ARCHIVE["flt_max_global"] not in adisps,
       "成员位移面 {+0x1c,+0x24,+0x48,+0x50,+0x164,+0x19c,+0x1a0}＋全局 0x6fb6a774（/GS cookie·e0134）·SEH 帧（push -1/0x6f91ccc0/fs:[0]）")
    pair = [t for _, _, t in arows if t in ("and eax, dword ptr [ecx]", "cmp eax, -1")]
    ck("G1.ad90.pair", pair == ["and eax, dword ptr [ecx]", "cmp eax, -1"]
       and "mov eax, dword ptr [edi + 0x1a0]" in [t for _, _, t in arows]
       and "lea ecx, [edi + 0x19c]" in [t for _, _, t in arows],
       "[edi+0x1a0]&[edi+0x19c]==−1 空哨兵双掩码对形（e0278:299 [+0x2d4] 同形 join）→空 ebx=0／非空 0x6f044150 解析")
    inc = [t for _, _, t in arows if t in ("inc dword ptr [ebx + 4]", "dec dword ptr [esi + 4]")]
    ck("G1.ad90.refcount", inc == ["inc dword ptr [ebx + 4]", "dec dword ptr [esi + 4]"]
       and "call dword ptr [edx]" in [t for _, _, t in arows],
       "引用计数守卫对 inc [ebx+4]／dec [esi+4]→零→vt[0] 释放（通用引用计数释放成员域·e0017 join）")
    ctx_ad = seq_at(img, 0x6F5E438E, 14)
    ck("G1.ctx.43aa", ctx_ad == PIN["ctx_ad"],
       "caller 站窗 join R533 面一（slot194→push 返值→edx=0x6fbeb6a8→call 0x6f5ead90→test/jne 出）")
    ck("G1.ad90.ret", "mov eax, edi" in [t for _, _, t in arows],
       "返 eax=edi（0x6f03e260 门支 1／否则 0）·ret 4（机读）")

    # ---- 面② 0x6f5e9e50 own-body ----
    Bp = PIN["b_pin"]
    brows = fn_full(img, 0x6F5E9E50)
    bhi = hex(int(brows[-1][0], 16) + len(bytes.fromhex(brows[-1][1])))
    ck("G2.e9e50.extent",
       [brows[0][0], bhi, int(bhi, 16) - int(brows[0][0], 16), len(brows), seq_sha(brows)] == Bp[:5]
       and brows[-1][2].strip() == "ret 4",
       "[%s,%s) %dB/%d·尾 ret 4" % (brows[0][0], bhi, int(bhi, 16) - int(brows[0][0], 16), len(brows)))
    ck("G2.e9e50.seq", brows == PIN["b_seq"], "SEQ %d 条 vs PIN" % len(brows))
    bvtab = [[m["vft"], m["slot"], m["name"]] for m in vtable_membership(img, 0x6F5E9E50)]
    bc8 = e8_callers(img, 0x6F5E9E50)
    bhosts = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in bc8]
    be9 = [hex(v) for v in e9_callers(img, 0x6F5E9E50)]
    bdw = data_dword_refs(img, 0x6F5E9E50)
    ck("G2.e9e50.channel",
       bvtab == Bp[5] == [] and bhosts == Bp[6] == [["0x6f5e4434", "0x6f5e4330"]]
       and be9 == Bp[7] == [] and bdw == Bp[8] == [],
       "membership 0＝非虚·E8 恰 1 站 0x6f5e4434∈0x6f5e4330（R533 面一 join）＋E9 0＋dw 0＝唯一直调通道")
    bjcc, bcalls, biats, bdisps = walk_analyze(img, brows)
    ck("G2.e9e50.calls", bcalls == Bp[9] and biats == Bp[10]
       and ["0x6f5e9e5e", "eax + 0xb8"] == biats[0],
       "直调恰 2 {0x6f03b720/0x6f03c3b0}＋虚调形恰 1 [eax+0xb8]＝vt+0xb8→0x6f03b720 位置惯用对（e0264:627 join）")
    ck("G2.e9e50.jcc", bjcc == [] , "零条件跳转＝直线体（机读）")
    push_seq = [t for a, b, t in brows if 0x6F5E9E7E <= int(a, 16) <= 0x6F5E9EA7 and t.startswith("push")]
    ck("G2.e9e50.c3b0",
       push_seq == ["push 0", "push dword ptr [ebp + 8]", "push 1", "push eax", "push 1", "push eax", "push 0x200", "push 0"]
       and "lea edx, [ebp - 0x20]" in [t for _, _, t in brows]
       and "mov ecx, edi" in [t for _, _, t in brows],
       "0x6f03c3b0 八栈参形 {0,arg1,1,&[ebp-4],1,&provider,0x200,0} 有序 push 机读＋edx=&[ebp-0x20]（out 三元组）＋ecx=edi＝可视锁布点搜索形（e0261:61/28 join·job-e0261-m-placesearch）")
    ck("G2.e9e50.ret", "ret 4" in [t for _, _, t in brows] and "ret 0x10" not in [t for _, _, t in brows],
       "返值＝0x6f03c3b0 返值机读照录·ret 4")

    # ---- 面③ 0x6f3f1200 own-body ----
    Dp = PIN["d_pin"]
    drows = fn_full(img, 0x6F3F1200)
    dhi = hex(int(drows[-1][0], 16) + len(bytes.fromhex(drows[-1][1])))
    ck("G3.1200.extent",
       [drows[0][0], dhi, int(dhi, 16) - int(drows[0][0], 16), len(drows), seq_sha(drows)] == Dp[:5]
       and drows[-1][2].strip() == "ret 0x10",
       "[%s,%s) %dB/%d·尾 ret 0x10（4 栈参）" % (drows[0][0], dhi, int(dhi, 16) - int(drows[0][0], 16), len(drows)))
    ck("G3.1200.seq", drows == PIN["d_seq"], "SEQ %d 条 vs PIN" % len(drows))
    dvtab = [[m["vft"], m["slot"], m["name"]] for m in vtable_membership(img, 0x6F3F1200)]
    dc8 = e8_callers(img, 0x6F3F1200)
    dhosts = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in dc8]
    de9 = [hex(v) for v in e9_callers(img, 0x6F3F1200)]
    ddw = data_dword_refs(img, 0x6F3F1200)
    ck("G3.1200.channel",
       dvtab == Dp[5] == [] and dhosts == Dp[6] == [["0x6f591032", ARCHIVE["adro_body"]], ["0x6f5e88eb", ARCHIVE["r533_face2"]]]
       and de9 == Dp[7] == [] and ddw == Dp[8] == [],
       "membership 0＝非虚·E8 恰 2 站 {0x6f591032∈0x6f590fd0（'Adro' 域·R533 面一尾调对象）/0x6f5e88eb∈0x6f5e8700（R533 面二 join）}＋E9 0＋dw 0")
    djcc, dcalls, diats, ddisps = walk_analyze(img, drows)
    ck("G3.1200.jcc", all(j[2] for j in djcc) and len(djcc) == 4, "jcc 恰 %d 全体内" % len(djcc))
    ck("G3.1200.calls", dcalls == Dp[9] and diats == Dp[10],
       "直调恰 4 {0x6f038ae0 头 fallback/0x6f67e640/0x6f66b060/0x6f662bf0}＋虚调形恰 7 {[edx+0x314],[eax+0x368],[eax+0x348],[eax+0xa0],[eax+0xec],[edx+0x34c]×2}")
    dual = [t for _, _, t in drows if t in ("call dword ptr [edx + 0x314]", "call dword ptr [eax + 0x368]", "call dword ptr [eax + 0x348]")]
    bit = [t for _, _, t in drows if t in ("test eax, 0x2000000", "and eax, 0x800")]
    ck("G3.1200.dualform", dual == ["call dword ptr [edx + 0x314]", "call dword ptr [eax + 0x368]", "call dword ptr [eax + 0x348]"]
       and bit == ["test eax, 0x2000000", "and eax, 0x800"]
       and [t for _, _, t in drows].count("call dword ptr [edx + 0x34c]") == 2,
       "vt+0x314 门→非零 [eax+0x368]／零 [eax+0x348] 双形分派（e0264:702(d) 槽域 join）→vt+0x34c&0x2000000 位门→置位 and 0x800 臂／清零 push 1 臂")
    ck("G3.1200.emitpair",
       "call 0x6f67e640" in [t for _, _, t in drows] and "call 0x6f662bf0" in [t for _, _, t in drows],
       "0x6f67e640→0x6f662bf0 发射对（e0278:131 join·E-0250 命令域）＋0x6f66b060（E-0210 域相邻 e0263:58）＋host vt+0xec owner 槽（e0278:299 join）")
    dctx = seq_at(img, 0x6F5E88D8, 9)
    ck("G3.ctx.88eb", dctx == PIN["ctx_12"],
       "caller 站窗 join R533 面二（0x6f591310 站①→push 1→栈 {0,&[ebp-0x2c],&[ebp-0x28],1}→call 0x6f3f1200·ret 0x10 四栈参）")

    # ---- 常量域 0x6fbeb6a8 ----
    tb = img.data[img.traw:img.traw + img.tn]
    needle = struct.pack("<I", 0x6FBEB6A8)
    imm = []
    i = tb.find(needle)
    while i >= 0:
        imm.append(hex(img.tva + i))
        i = tb.find(needle, i + 1)
    sec_of = None
    for sname, sva, vsize, raw, rsize in img.secs:
        if sva <= 0x6FBEB6A8 < sva + vsize:
            sec_of = sname
            off = raw + (0x6FBEB6A8 - sva)
            init = 0x6FBEB6A8 - sva < rsize
    ck("G4.const.b6a8",
       imm == ["0x6f0139c6", "0x6f5e43a4"] and sec_of == ".data" and not init,
       "0x6fbeb6a8＝.data 未初始化（BSS 运行期）·.text imm32 引用恰 2 {0x6f0139c6, 0x6f5e43a4∈0x6f5e4330（R533 面一 join）}·0x6f0139c6 宿主零桥不可解析＝域窗沿留件")

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FRONTGATE4-EV（menu 台账 R534＝R533 节沿留移交①兑现）零在档 callee 三体 own-body：")
    L.insert(1, "0x6f5ead90 240B·引用计数守卫查询体／0x6f5e9e50 100B·布点搜索转发／0x6f3f1200 169B·双形分派＋发射对·零桥只读。")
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
