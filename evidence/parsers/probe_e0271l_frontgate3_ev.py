#!/usr/bin/env python3
# probe_e0271l_frontgate3_ev.py -- MENU-FRONTGATE3-EV（menu 台账 R533＝R532 节沿留移交①兑现；2026-12-20）
#   面一 0x6f5e4330 CAbilityCargoDrop vt slot63 槽体 own-body 逐句（298B/92·RTTI 机读·纯 vtable 分派）
#   面二 0x6f5e8700 非虚 569B/196 own-body 逐句（唯一 E8 caller＝slot3 gate 0xd01c3 宿主 0x6f587430）
#   ＋宿主 0x6f587430 slot3 OnEvent 快照（gate [evt+8]==0xd01c3＝e0264:558 join 复钉）
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/frontgate3-ev-r533/{recon3→facts.json→recon3b→gen_probe3} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271l-frontgate3-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "a_pin": ["0x6f5e4330", "0x6f5e445a", 298, 92, "31884a93b20460c13ba6654b2653abe2e17a17cca59eb279856b7a7551ff4cc9", [["0x6fa1365c", 63, ".?AVCAbilityCargoDrop@@"]], [], [], [[".rdata", "0x6fa13758"]], [["0x6f5e4374", "0x6f038ae0"], ["0x6f5e4381", "0x6f66e870"], ["0x6f5e43aa", "0x6f5ead90"], ["0x6f5e43bd", "0x6f57b3b0"], ["0x6f5e43c5", "0x6f46f440"], ["0x6f5e4401", "0x6f76fab0"], ["0x6f5e4434", "0x6f5e9e50"], ["0x6f5e4443", "0x6f591310"], ["0x6f5e444a", "0x6f590fd0"]], [["0x6f5e439c", "eax + 0x308", None]], ["+0x10", "+0x100", "+0x20", "+0x30", "+0x308", "+0x74", "+0xf8", "-0x10", "-0x14", "-0x18", "-0x1c", "-0x20", "-0xc", "0x6fbb81d4"]],
    "a_seq": [["0x6f5e4330", "55", "push ebp"], ["0x6f5e4331", "8bec", "mov ebp, esp"], ["0x6f5e4333", "83ec20", "sub esp, 0x20"], ["0x6f5e4336", "53", "push ebx"], ["0x6f5e4337", "8bd9", "mov ebx, ecx"], ["0x6f5e4339", "f6432002", "test byte ptr [ebx + 0x20], 2"], ["0x6f5e433d", "0f840e010000", "je 0x6f5e4451"], ["0x6f5e4343", "8b4508", "mov eax, dword ptr [ebp + 8]"], ["0x6f5e4346", "57", "push edi"], ["0x6f5e4347", "8b38", "mov edi, dword ptr [eax]"], ["0x6f5e4349", "85ff", "test edi, edi"], ["0x6f5e434b", "0f84ff000000", "je 0x6f5e4450"], ["0x6f5e4351", "8b4010", "mov eax, dword ptr [eax + 0x10]"], ["0x6f5e4354", "f30f1005d481bb6f", "movss xmm0, dword ptr [0x6fbb81d4]"], ["0x6f5e435c", "894508", "mov dword ptr [ebp + 8], eax"], ["0x6f5e435f", "0f2f4508", "comiss xmm0, dword ptr [ebp + 8]"], ["0x6f5e4363", "0f83e7000000", "jae 0x6f5e4450"], ["0x6f5e4369", "56", "push esi"], ["0x6f5e436a", "8b7330", "mov esi, dword ptr [ebx + 0x30]"], ["0x6f5e436d", "897508", "mov dword ptr [ebp + 8], esi"], ["0x6f5e4370", "85f6", "test esi, esi"], ["0x6f5e4372", "750a", "jne 0x6f5e437e"], ["0x6f5e4374", "e86747a5ff", "call 0x6f038ae0"], ["0x6f5e4379", "8bf0", "mov esi, eax"], ["0x6f5e437b", "894508", "mov dword ptr [ebp + 8], eax"], ["0x6f5e437e", "57", "push edi"], ["0x6f5e437f", "8bce", "mov ecx, esi"], ["0x6f5e4381", "e8eaa40800", "call 0x6f66e870"], ["0x6f5e4386", "85c0", "test eax, eax"], ["0x6f5e4388", "0f85c1000000", "jne 0x6f5e444f"], ["0x6f5e438e", "f6432001", "test byte ptr [ebx + 0x20], 1"], ["0x6f5e4392", "0f84b7000000", "je 0x6f5e444f"], ["0x6f5e4398", "8b03", "mov eax, dword ptr [ebx]"], ["0x6f5e439a", "8bcb", "mov ecx, ebx"], ["0x6f5e439c", "ff9008030000", "call dword ptr [eax + 0x308]"], ["0x6f5e43a2", "50", "push eax"], ["0x6f5e43a3", "baa8b6be6f", "mov edx, 0x6fbeb6a8"], ["0x6f5e43a8", "8bce", "mov ecx, esi"], ["0x6f5e43aa", "e8e1690000", "call 0x6f5ead90"], ["0x6f5e43af", "85c0", "test eax, eax"], ["0x6f5e43b1", "0f8598000000", "jne 0x6f5e444f"], ["0x6f5e43b7", "6a01", "push 1"], ["0x6f5e43b9", "6a01", "push 1"], ["0x6f5e43bb", "50", "push eax"], ["0x6f5e43bc", "50", "push eax"], ["0x6f5e43bd", "e8ee6ff9ff", "call 0x6f57b3b0"], ["0x6f5e43c2", "50", "push eax"], ["0x6f5e43c3", "8bce", "mov ecx, esi"], ["0x6f5e43c5", "e876b0e8ff", "call 0x6f46f440"], ["0x6f5e43ca", "83787400", "cmp dword ptr [eax + 0x74], 0"], ["0x6f5e43ce", "747f", "je 0x6f5e444f"], ["0x6f5e43d0", "8bb300010000", "mov esi, dword ptr [ebx + 0x100]"], ["0x6f5e43d6", "33d2", "xor edx, edx"], ["0x6f5e43d8", "8bbbf8000000", "mov edi, dword ptr [ebx + 0xf8]"], ["0x6f5e43de", "83c9ff", "or ecx, 0xffffffff"], ["0x6f5e43e1", "6a00", "push 0"], ["0x6f5e43e3", "83ec08", "sub esp, 8"], ["0x6f5e43e6", "8975fc", "mov dword ptr [ebp - 4], esi"], ["0x6f5e43e9", "f30f1045fc", "movss xmm0, dword ptr [ebp - 4]"], ["0x6f5e43ee", "897df8", "mov dword ptr [ebp - 8], edi"], ["0x6f5e43f1", "f30f11442404", "movss dword ptr [esp + 4], xmm0"], ["0x6f5e43f7", "f30f1045f8", "movss xmm0, dword ptr [ebp - 8]"], ["0x6f5e43fc", "f30f110424", "movss dword ptr [esp], xmm0"], ["0x6f5e4401", "e8aab61800", "call 0x6f76fab0"], ["0x6f5e4406", "8b4d08", "mov ecx, dword ptr [ebp + 8]"], ["0x6f5e4409", "8d55e0", "lea edx, [ebp - 0x20]"], ["0x6f5e440c", "d95df8", "fstp dword ptr [ebp - 8]"], ["0x6f5e440f", "8b45f8", "mov eax, dword ptr [ebp - 8]"], ["0x6f5e4412", "8945e8", "mov dword ptr [ebp - 0x18], eax"], ["0x6f5e4415", "8d45ec", "lea eax, [ebp - 0x14]"], ["0x6f5e4418", "50", "push eax"], ["0x6f5e4419", "897de0", "mov dword ptr [ebp - 0x20], edi"], ["0x6f5e441c", "8975e4", "mov dword ptr [ebp - 0x1c], esi"], ["0x6f5e441f", "c745f400000000", "mov dword ptr [ebp - 0xc], 0"], ["0x6f5e4426", "c745f000000000", "mov dword ptr [ebp - 0x10], 0"], ["0x6f5e442d", "c745ec00000000", "mov dword ptr [ebp - 0x14], 0"], ["0x6f5e4434", "e8175a0000", "call 0x6f5e9e50"], ["0x6f5e4439", "8d45f0", "lea eax, [ebp - 0x10]"], ["0x6f5e443c", "8bcb", "mov ecx, ebx"], ["0x6f5e443e", "50", "push eax"], ["0x6f5e443f", "8d45ec", "lea eax, [ebp - 0x14]"], ["0x6f5e4442", "50", "push eax"], ["0x6f5e4443", "e8c8cefaff", "call 0x6f591310"], ["0x6f5e4448", "8bcb", "mov ecx, ebx"], ["0x6f5e444a", "e881cbfaff", "call 0x6f590fd0"], ["0x6f5e444f", "5e", "pop esi"], ["0x6f5e4450", "5f", "pop edi"], ["0x6f5e4451", "33c0", "xor eax, eax"], ["0x6f5e4453", "5b", "pop ebx"], ["0x6f5e4454", "8be5", "mov esp, ebp"], ["0x6f5e4456", "5d", "pop ebp"], ["0x6f5e4457", "c20400", "ret 4"]],
    "a_jcc": [["0x6f5e433d", "0x6f5e4451", True], ["0x6f5e434b", "0x6f5e4450", True], ["0x6f5e4363", "0x6f5e4450", True], ["0x6f5e4372", "0x6f5e437e", True], ["0x6f5e4388", "0x6f5e444f", True], ["0x6f5e4392", "0x6f5e444f", True], ["0x6f5e43b1", "0x6f5e444f", True], ["0x6f5e43ce", "0x6f5e444f", True]],
    "a_tail": [["0x6f5e444f", "5e", "pop esi"], ["0x6f5e4450", "5f", "pop edi"], ["0x6f5e4451", "33c0", "xor eax, eax"], ["0x6f5e4453", "5b", "pop ebx"], ["0x6f5e4454", "8be5", "mov esp, ebp"], ["0x6f5e4456", "5d", "pop ebp"], ["0x6f5e4457", "c20400", "ret 4"]],
    "b_pin": ["0x6f5e8700", "0x6f5e8939", 569, 196, "6db94ce43a98fe6544cd2517f78bb707828e21250d775680d61378c910124931", [], [["0x6f587448", "0x6f587430"]], [], [], [["0x6f5e8718", "0x6f038ae0"], ["0x6f5e8735", "0x6f1c3330"], ["0x6f5e874e", "0x6f044150"], ["0x6f5e875f", "0x6f89e780"], ["0x6f5e876e", "0x6f89b3c0"], ["0x6f5e8780", "0x6f8a7200"], ["0x6f5e87a0", "0x6f03b720"], ["0x6f5e87e1", "0x6f57b3b0"], ["0x6f5e87e9", "0x6f46f440"], ["0x6f5e87fa", "0x6f5924c0"], ["0x6f5e8810", "0x6f5705a0"], ["0x6f5e8825", "0x6f57af40"], ["0x6f5e8832", "0x6f6698f0"], ["0x6f5e8850", "0x6f044150"], ["0x6f5e8885", "0x6f03b720"], ["0x6f5e88a1", "0x6f668680"], ["0x6f5e88c1", "0x6f03c310"], ["0x6f5e88d8", "0x6f591310"], ["0x6f5e88eb", "0x6f3f1200"], ["0x6f5e8900", "0x6f03b720"], ["0x6f5e891b", "0x6f591310"], ["0x6f5e892d", "0x6f0434f0"]], [["0x6f5e872c", "edx + 0xec", None], ["0x6f5e8798", "edx + 0xb8", None], ["0x6f5e87c3", "esi + 0x310", None], ["0x6f5e87cc", "esi + 0x300", None], ["0x6f5e88f8", "eax + 0xb8", None]], ["+0x164", "+0x168", "+0x2d4", "+0x30", "+0x300", "+0x310", "+0x34", "+0x6c", "+0xb8", "+0xec", "-0x10", "-0x14", "-0x18", "-0x1c", "-0x20", "-0x24", "-0x28", "-0x2c", "-0x30", "-0x34", "-0x38", "-0xc", "0x6fbe4238"]],
    "b_seq": [["0x6f5e8700", "55", "push ebp"], ["0x6f5e8701", "8bec", "mov ebp, esp"], ["0x6f5e8703", "83ec38", "sub esp, 0x38"], ["0x6f5e8706", "53", "push ebx"], ["0x6f5e8707", "56", "push esi"], ["0x6f5e8708", "57", "push edi"], ["0x6f5e8709", "8bf9", "mov edi, ecx"], ["0x6f5e870b", "897de8", "mov dword ptr [ebp - 0x18], edi"], ["0x6f5e870e", "8b5f30", "mov ebx, dword ptr [edi + 0x30]"], ["0x6f5e8711", "895df4", "mov dword ptr [ebp - 0xc], ebx"], ["0x6f5e8714", "85db", "test ebx, ebx"], ["0x6f5e8716", "750a", "jne 0x6f5e8722"], ["0x6f5e8718", "e8c303a5ff", "call 0x6f038ae0"], ["0x6f5e871d", "8bd8", "mov ebx, eax"], ["0x6f5e871f", "8945f4", "mov dword ptr [ebp - 0xc], eax"], ["0x6f5e8722", "8b13", "mov edx, dword ptr [ebx]"], ["0x6f5e8724", "8bcb", "mov ecx, ebx"], ["0x6f5e8726", "8b353842be6f", "mov esi, dword ptr [0x6fbe4238]"], ["0x6f5e872c", "ff92ec000000", "call dword ptr [edx + 0xec]"], ["0x6f5e8732", "50", "push eax"], ["0x6f5e8733", "8bce", "mov ecx, esi"], ["0x6f5e8735", "e8f6abbdff", "call 0x6f1c3330"], ["0x6f5e873a", "8d88d4020000", "lea ecx, [eax + 0x2d4]"], ["0x6f5e8740", "8b4104", "mov eax, dword ptr [ecx + 4]"], ["0x6f5e8743", "2301", "and eax, dword ptr [ecx]"], ["0x6f5e8745", "83f8ff", "cmp eax, -1"], ["0x6f5e8748", "0f84e4010000", "je 0x6f5e8932"], ["0x6f5e874e", "e8fdb9a5ff", "call 0x6f044150"], ["0x6f5e8753", "8bf0", "mov esi, eax"], ["0x6f5e8755", "85f6", "test esi, esi"], ["0x6f5e8757", "0f84d5010000", "je 0x6f5e8932"], ["0x6f5e875d", "8bce", "mov ecx, esi"], ["0x6f5e875f", "e81c602b00", "call 0x6f89e780"], ["0x6f5e8764", "85c0", "test eax, eax"], ["0x6f5e8766", "0f84c6010000", "je 0x6f5e8932"], ["0x6f5e876c", "8bce", "mov ecx, esi"], ["0x6f5e876e", "e84d2c2b00", "call 0x6f89b3c0"], ["0x6f5e8773", "8945f8", "mov dword ptr [ebp - 8], eax"], ["0x6f5e8776", "85c0", "test eax, eax"], ["0x6f5e8778", "0f84b4010000", "je 0x6f5e8932"], ["0x6f5e877e", "8bc8", "mov ecx, eax"], ["0x6f5e8780", "e87bea2b00", "call 0x6f8a7200"], ["0x6f5e8785", "8945ec", "mov dword ptr [ebp - 0x14], eax"], ["0x6f5e8788", "85c0", "test eax, eax"], ["0x6f5e878a", "0f84a2010000", "je 0x6f5e8932"], ["0x6f5e8790", "8b13", "mov edx, dword ptr [ebx]"], ["0x6f5e8792", "8d45c8", "lea eax, [ebp - 0x38]"], ["0x6f5e8795", "50", "push eax"], ["0x6f5e8796", "8bcb", "mov ecx, ebx"], ["0x6f5e8798", "ff92b8000000", "call dword ptr [edx + 0xb8]"], ["0x6f5e879e", "8bc8", "mov ecx, eax"], ["0x6f5e87a0", "e87b2fa5ff", "call 0x6f03b720"], ["0x6f5e87a5", "8b45c8", "mov eax, dword ptr [ebp - 0x38]"], ["0x6f5e87a8", "8bcf", "mov ecx, edi"], ["0x6f5e87aa", "8b37", "mov esi, dword ptr [edi]"], ["0x6f5e87ac", "8945d4", "mov dword ptr [ebp - 0x2c], eax"], ["0x6f5e87af", "8b45cc", "mov eax, dword ptr [ebp - 0x34]"], ["0x6f5e87b2", "8945d8", "mov dword ptr [ebp - 0x28], eax"], ["0x6f5e87b5", "8b45d0", "mov eax, dword ptr [ebp - 0x30]"], ["0x6f5e87b8", "8945dc", "mov dword ptr [ebp - 0x24], eax"], ["0x6f5e87bb", "8d45d8", "lea eax, [ebp - 0x28]"], ["0x6f5e87be", "50", "push eax"], ["0x6f5e87bf", "8d45d4", "lea eax, [ebp - 0x2c]"], ["0x6f5e87c2", "50", "push eax"], ["0x6f5e87c3", "ff9610030000", "call dword ptr [esi + 0x310]"], ["0x6f5e87c9", "50", "push eax"], ["0x6f5e87ca", "8bcf", "mov ecx, edi"], ["0x6f5e87cc", "ff9600030000", "call dword ptr [esi + 0x300]"], ["0x6f5e87d2", "85c0", "test eax, eax"], ["0x6f5e87d4", "0f8558010000", "jne 0x6f5e8932"], ["0x6f5e87da", "6a01", "push 1"], ["0x6f5e87dc", "6a01", "push 1"], ["0x6f5e87de", "50", "push eax"], ["0x6f5e87df", "6a01", "push 1"], ["0x6f5e87e1", "e8ca2bf9ff", "call 0x6f57b3b0"], ["0x6f5e87e6", "50", "push eax"], ["0x6f5e87e7", "8bcb", "mov ecx, ebx"], ["0x6f5e87e9", "e8526ce8ff", "call 0x6f46f440"], ["0x6f5e87ee", "8bd8", "mov ebx, eax"], ["0x6f5e87f0", "85db", "test ebx, ebx"], ["0x6f5e87f2", "0f842f010000", "je 0x6f5e8927"], ["0x6f5e87f8", "8bcb", "mov ecx, ebx"], ["0x6f5e87fa", "e8c19cfaff", "call 0x6f5924c0"], ["0x6f5e87ff", "85c0", "test eax, eax"], ["0x6f5e8801", "0f8420010000", "je 0x6f5e8927"], ["0x6f5e8807", "8bcb", "mov ecx, ebx"], ["0x6f5e8809", "c745fc00000000", "mov dword ptr [ebp - 4], 0"], ["0x6f5e8810", "e88b7df8ff", "call 0x6f5705a0"], ["0x6f5e8815", "33f6", "xor esi, esi"], ["0x6f5e8817", "8945f0", "mov dword ptr [ebp - 0x10], eax"], ["0x6f5e881a", "85c0", "test eax, eax"], ["0x6f5e881c", "0f8410010000", "je 0x6f5e8932"], ["0x6f5e8822", "56", "push esi"], ["0x6f5e8823", "8bcb", "mov ecx, ebx"], ["0x6f5e8825", "e81627f9ff", "call 0x6f57af40"], ["0x6f5e882a", "8bf8", "mov edi, eax"], ["0x6f5e882c", "85ff", "test edi, edi"], ["0x6f5e882e", "7435", "je 0x6f5e8865"], ["0x6f5e8830", "8bcf", "mov ecx, edi"], ["0x6f5e8832", "e8b9100800", "call 0x6f6698f0"], ["0x6f5e8837", "85c0", "test eax, eax"], ["0x6f5e8839", "0f84f3000000", "je 0x6f5e8932"], ["0x6f5e883f", "8d4830", "lea ecx, [eax + 0x30]"], ["0x6f5e8842", "8b4104", "mov eax, dword ptr [ecx + 4]"], ["0x6f5e8845", "2301", "and eax, dword ptr [ecx]"], ["0x6f5e8847", "83f8ff", "cmp eax, -1"], ["0x6f5e884a", "7504", "jne 0x6f5e8850"], ["0x6f5e884c", "33c0", "xor eax, eax"], ["0x6f5e884e", "eb05", "jmp 0x6f5e8855"], ["0x6f5e8850", "e8fbb8a5ff", "call 0x6f044150"], ["0x6f5e8855", "3b45f8", "cmp eax, dword ptr [ebp - 8]"], ["0x6f5e8858", "0f85d4000000", "jne 0x6f5e8932"], ["0x6f5e885e", "8bc7", "mov eax, edi"], ["0x6f5e8860", "8945fc", "mov dword ptr [ebp - 4], eax"], ["0x6f5e8863", "eb03", "jmp 0x6f5e8868"], ["0x6f5e8865", "8b45fc", "mov eax, dword ptr [ebp - 4]"], ["0x6f5e8868", "46", "inc esi"], ["0x6f5e8869", "3b75f0", "cmp esi, dword ptr [ebp - 0x10]"], ["0x6f5e886c", "72b4", "jb 0x6f5e8822"], ["0x6f5e886e", "85c0", "test eax, eax"], ["0x6f5e8870", "0f84bc000000", "je 0x6f5e8932"], ["0x6f5e8876", "8b5dec", "mov ebx, dword ptr [ebp - 0x14]"], ["0x6f5e8879", "8d45c8", "lea eax, [ebp - 0x38]"], ["0x6f5e887c", "50", "push eax"], ["0x6f5e887d", "8dbb64010000", "lea edi, [ebx + 0x164]"], ["0x6f5e8883", "8bcf", "mov ecx, edi"], ["0x6f5e8885", "e8962ea5ff", "call 0x6f03b720"], ["0x6f5e888a", "8b45f8", "mov eax, dword ptr [ebp - 8]"], ["0x6f5e888d", "8b7334", "mov esi, dword ptr [ebx + 0x34]"], ["0x6f5e8890", "8b486c", "mov ecx, dword ptr [eax + 0x6c]"], ["0x6f5e8893", "81e100800000", "and ecx, 0x8000"], ["0x6f5e8899", "f7d9", "neg ecx"], ["0x6f5e889b", "1bc9", "sbb ecx, ecx"], ["0x6f5e889d", "83e11f", "and ecx, 0x1f"], ["0x6f5e88a0", "41", "inc ecx"], ["0x6f5e88a1", "e8dafd0700", "call 0x6f668680"], ["0x6f5e88a6", "8b4df4", "mov ecx, dword ptr [ebp - 0xc]"], ["0x6f5e88a9", "50", "push eax"], ["0x6f5e88aa", "6a01", "push 1"], ["0x6f5e88ac", "6a00", "push 0"], ["0x6f5e88ae", "6a00", "push 0"], ["0x6f5e88b0", "56", "push esi"], ["0x6f5e88b1", "57", "push edi"], ["0x6f5e88b2", "6888130000", "push 0x1388"], ["0x6f5e88b7", "8d45c8", "lea eax, [ebp - 0x38]"], ["0x6f5e88ba", "81c164010000", "add ecx, 0x164"], ["0x6f5e88c0", "50", "push eax"], ["0x6f5e88c1", "e84a3aa5ff", "call 0x6f03c310"], ["0x6f5e88c6", "83f8ff", "cmp eax, -1"], ["0x6f5e88c9", "7467", "je 0x6f5e8932"], ["0x6f5e88cb", "8b75e8", "mov esi, dword ptr [ebp - 0x18]"], ["0x6f5e88ce", "8d45d8", "lea eax, [ebp - 0x28]"], ["0x6f5e88d1", "50", "push eax"], ["0x6f5e88d2", "8d45d4", "lea eax, [ebp - 0x2c]"], ["0x6f5e88d5", "8bce", "mov ecx, esi"], ["0x6f5e88d7", "50", "push eax"], ["0x6f5e88d8", "e8338afaff", "call 0x6f591310"], ["0x6f5e88dd", "6a01", "push 1"], ["0x6f5e88df", "8d45d8", "lea eax, [ebp - 0x28]"], ["0x6f5e88e2", "8bce", "mov ecx, esi"], ["0x6f5e88e4", "50", "push eax"], ["0x6f5e88e5", "8d45d4", "lea eax, [ebp - 0x2c]"], ["0x6f5e88e8", "50", "push eax"], ["0x6f5e88e9", "6a00", "push 0"], ["0x6f5e88eb", "e81089e0ff", "call 0x6f3f1200"], ["0x6f5e88f0", "8d45c8", "lea eax, [ebp - 0x38]"], ["0x6f5e88f3", "8bcb", "mov ecx, ebx"], ["0x6f5e88f5", "50", "push eax"], ["0x6f5e88f6", "8b03", "mov eax, dword ptr [ebx]"], ["0x6f5e88f8", "ff90b8000000", "call dword ptr [eax + 0xb8]"], ["0x6f5e88fe", "8bc8", "mov ecx, eax"], ["0x6f5e8900", "e81b2ea5ff", "call 0x6f03b720"], ["0x6f5e8905", "8b45c8", "mov eax, dword ptr [ebp - 0x38]"], ["0x6f5e8908", "8bce", "mov ecx, esi"], ["0x6f5e890a", "8945e0", "mov dword ptr [ebp - 0x20], eax"], ["0x6f5e890d", "8b45cc", "mov eax, dword ptr [ebp - 0x34]"], ["0x6f5e8910", "8945e4", "mov dword ptr [ebp - 0x1c], eax"], ["0x6f5e8913", "8d45e4", "lea eax, [ebp - 0x1c]"], ["0x6f5e8916", "50", "push eax"], ["0x6f5e8917", "8d45e0", "lea eax, [ebp - 0x20]"], ["0x6f5e891a", "50", "push eax"], ["0x6f5e891b", "e8f089faff", "call 0x6f591310"], ["0x6f5e8920", "5f", "pop edi"], ["0x6f5e8921", "5e", "pop esi"], ["0x6f5e8922", "5b", "pop ebx"], ["0x6f5e8923", "8be5", "mov esp, ebp"], ["0x6f5e8925", "5d", "pop ebp"], ["0x6f5e8926", "c3", "ret "], ["0x6f5e8927", "8d8f68010000", "lea ecx, [edi + 0x168]"], ["0x6f5e892d", "e8beaba5ff", "call 0x6f0434f0"], ["0x6f5e8932", "5f", "pop edi"], ["0x6f5e8933", "5e", "pop esi"], ["0x6f5e8934", "5b", "pop ebx"], ["0x6f5e8935", "8be5", "mov esp, ebp"], ["0x6f5e8937", "5d", "pop ebp"], ["0x6f5e8938", "c3", "ret "]],
    "b_jcc": [["0x6f5e8716", "0x6f5e8722", True], ["0x6f5e8748", "0x6f5e8932", True], ["0x6f5e8757", "0x6f5e8932", True], ["0x6f5e8766", "0x6f5e8932", True], ["0x6f5e8778", "0x6f5e8932", True], ["0x6f5e878a", "0x6f5e8932", True], ["0x6f5e87d4", "0x6f5e8932", True], ["0x6f5e87f2", "0x6f5e8927", True], ["0x6f5e8801", "0x6f5e8927", True], ["0x6f5e881c", "0x6f5e8932", True], ["0x6f5e882e", "0x6f5e8865", True], ["0x6f5e8839", "0x6f5e8932", True], ["0x6f5e884a", "0x6f5e8850", True], ["0x6f5e884e", "0x6f5e8855", True], ["0x6f5e8858", "0x6f5e8932", True], ["0x6f5e8863", "0x6f5e8868", True], ["0x6f5e886c", "0x6f5e8822", True], ["0x6f5e8870", "0x6f5e8932", True], ["0x6f5e88c9", "0x6f5e8932", True]],
    "b_exits": [["0x6f5e8927", "8d8f68010000", "lea ecx, [edi + 0x168]"], ["0x6f5e892d", "e8beaba5ff", "call 0x6f0434f0"], ["0x6f5e8932", "5f", "pop edi"], ["0x6f5e8933", "5e", "pop esi"], ["0x6f5e8934", "5b", "pop ebx"], ["0x6f5e8935", "8be5", "mov esp, ebp"], ["0x6f5e8937", "5d", "pop ebp"], ["0x6f5e8938", "c3", "ret "]],
    "h_pin": ["0x6f587430", "0x6f587456", 38, 12, "ac9577fbce6ac1c903df4fdbdb7843e3029817a7706d91dd41cb6b592a5376c9", [["0x6fa1365c", 3, ".?AVCAbilityCargoDrop@@"]]],
    "h_seq": [["0x6f587430", "55", "push ebp"], ["0x6f587431", "8bec", "mov ebp, esp"], ["0x6f587433", "8b4508", "mov eax, dword ptr [ebp + 8]"], ["0x6f587436", "817808c3010d00", "cmp dword ptr [eax + 8], 0xd01c3"], ["0x6f58743d", "7409", "je 0x6f587448"], ["0x6f58743f", "894508", "mov dword ptr [ebp + 8], eax"], ["0x6f587442", "5d", "pop ebp"], ["0x6f587443", "e9580ee8ff", "jmp 0x6f4082a0"], ["0x6f587448", "e8b3120600", "call 0x6f5e8700"], ["0x6f58744d", "b801000000", "mov eax, 1"], ["0x6f587452", "5d", "pop ebp"], ["0x6f587453", "c20400", "ret 4"]],
    "ctx1": [["0x6f5e88ce", "8d45d8", "lea eax, [ebp - 0x28]"], ["0x6f5e88d1", "50", "push eax"], ["0x6f5e88d2", "8d45d4", "lea eax, [ebp - 0x2c]"], ["0x6f5e88d5", "8bce", "mov ecx, esi"], ["0x6f5e88d7", "50", "push eax"], ["0x6f5e88d8", "e8338afaff", "call 0x6f591310"]],
    "ctx2": [["0x6f5e890d", "8b45cc", "mov eax, dword ptr [ebp - 0x34]"], ["0x6f5e8910", "8945e4", "mov dword ptr [ebp - 0x1c], eax"], ["0x6f5e8913", "8d45e4", "lea eax, [ebp - 0x1c]"], ["0x6f5e8916", "50", "push eax"], ["0x6f5e8917", "8d45e0", "lea eax, [ebp - 0x20]"], ["0x6f5e891a", "50", "push eax"], ["0x6f5e891b", "e8f089faff", "call 0x6f591310"]],
}

ARCHIVE = {
    # 既档 join（只读引用·零重证）
    "col_cargo": "0x6fa1365c",        # e0169:277 CAbilityCargoDrop COL＝ctor 主 vtable 写站
    "col_n": 267,                     # occup-order-ev-cargo.txt L11 n=267 slots
    "host_gate": "0xd01c3",           # e0264:558 CAbilityCargoDrop slot3 gate [evt+8]==0xd01c3
    "slot3_disp": "0xc",              # occup-order-cargo vt+0xc=0x6f587430（slot3）
    "simple_spell_slot3": "0x6f4082a0",  # e0264:558 尾跳 CAbilitySimpleSpell 分派
    "defval_global": "0x6fbb81d4",    # e0169:270 缺省值全局（DataA 取值体缺省支）
    "storm_singleton": "0x6fbe4238",  # e0132:23 DAT_6fbe4238 Storm 单例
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
    body = "\n".join("%s|%s|%s" % t for t in seq)
    return seq, {"lo": hex(lo), "hi": hex(lo + (p - off)), "sz": p - off, "ins": len(seq),
                 "first": seq[0][1] if seq else None, "last": seq[-1][2] if seq else None,
                 "seq_sha": hashlib.sha256(body.encode("utf-8")).hexdigest()}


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
            out.append({"sec": sname, "va": hex(sva + i)})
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


JCC = {"ja", "jae", "jb", "jbe", "je", "jg", "jge", "jl", "jle", "jmp", "jne",
       "jno", "jnp", "jns", "jo", "jp", "js"}


def walk_analyze(img, seq):
    lo_i = int(seq[0][0], 16)
    hi_i = lo_i + sum(len(bytes.fromhex(b)) for _, b, _ in seq)
    jcc = []
    calls = []
    iats = []
    disps = set()
    for a, b, t in seq:
        mn = t.split(" ")[0]
        if mn in JCC:
            tgt = t.split(" ")[1]
            jcc.append([a, tgt, lo_i <= int(tgt, 16) < hi_i])
        if t.startswith("call 0x"):
            calls.append([a, t.split(" ")[1]])
        if t.startswith("call dword ptr ["):
            token = t[len("call dword ptr ["):].rstrip("]")
            iats.append([a, token if token.startswith("0x") else token, None])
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


def seq_rows(img, lo, n):
    seq, _ = fn_full(img, lo, cap=200000)
    return [[a, b, t] for a, b, t in seq[:n]]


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

    # ---- 面一 0x6f5e4330 CAbilityCargoDrop vt slot63 槽体 own-body ----
    A = PIN["a_pin"]
    aseq, ax = fn_full(img, 0x6F5E4330)
    arows = [[a, b, t] for a, b, t in aseq]
    ck("G1.n4330.extent",
       [ax["lo"], ax["hi"], ax["sz"], ax["ins"], ax["seq_sha"]] == A[:5] and ax["last"].strip() == "ret 4",
       "[%s,%s) %dB/%d·尾 ret 4（R532 身份快照逐位 join）" % (ax["lo"], ax["hi"], ax["sz"], ax["ins"]))
    ck("G1.n4330.seq", arows == PIN["a_seq"], "full SEQ %d 条 vs PIN（head %s）" % (len(arows), ax["first"]))
    vtab = vtable_membership(img, 0x6F5E4330)
    vrows = [[m["vft"], m["slot"], m["name"]] for m in vtab]
    ck("G1.n4330.vtab", vrows == A[5] and vrows == [["0x6fa1365c", 63, ".?AVCAbilityCargoDrop@@"]]
       and ARCHIVE["col_cargo"] == vrows[0][0],
       "membership 恰 1 {COL 0x6fa1365c·slot 63·RTTI .?AVCAbilityCargoDrop@@}＝e0169:277 COL join／occup-order-cargo n=%d join" % ARCHIVE["col_n"])
    e8n = e8_callers(img, 0x6F5E4330)
    e9n = e9_callers(img, 0x6F5E4330)
    dwn = data_dword_refs(img, 0x6F5E4330)
    dwrows = [[d["sec"], d["va"]] for d in dwn]
    ck("G1.n4330.channel",
       e8n == [] and [hex(v) for v in e9n] == A[7] == [] and dwrows == A[8],
       "E8 0＋E9 0＋非 .text/.idata dword 恰 %d 站 %s＝纯 vtable 分派（恰 vt 槽自身 0x6fa13758=0x6fa1365c+0xFC）"
       % (len(dwrows), dwrows))
    ajcc, acalls, aiats, adisps = walk_analyze(img, arows)
    ck("G1.n4330.jcc", ajcc == PIN["a_jcc"] and all(j[2] for j in ajcc),
       "jcc/jmp 恰 %d 条全体内" % len(ajcc))
    ck("G1.n4330.calls", acalls == A[9] and PIN["a_seq"] is not None,
       "直调恰 %d 目标 {0x6f038ae0/0x6f66e870/0x6f5ead90/0x6f57b3b0/0x6f46f440/0x6f76fab0/0x6f5e9e50/0x6f591310/0x6f590fd0}·0x6f591310 站 0x6f5e4443 join R532" % len(acalls))
    ck("G1.n4330.iat", aiats == A[10] and ["0x6f5e439c", "eax + 0x308"] == aiats[0][:2],
       "虚调形恰 1＝call dword ptr [eax+0x308]（slot194 订单名 getter 族·e0169:261 join）")
    ck("G1.n4330.disps", adisps == A[11] and ARCHIVE["defval_global"] in adisps,
       "成员位移面 {+0x10,+0x20,+0x30,+0x74,+0xf8,+0x100,+0x308}＋全局 0x6fbb81d4（缺省值全局·e0169:270 join）")
    atail = [r for r in arows if int(r[0], 16) >= 0x6F5E444F]
    ck("G1.n4330.tail", atail == PIN["a_tail"],
       "全出口合流 0x6f5e4451 xor eax,eax＝恒返 0·尾 ret 4（机读）")

    # ---- 面二 0x6f5e8700 非虚 own-body ----
    Bp = PIN["b_pin"]
    bseq, bx = fn_full(img, 0x6F5E8700)
    brows = [[a, b, t] for a, b, t in bseq]
    ck("G2.n8700.extent",
       [bx["lo"], bx["hi"], bx["sz"], bx["ins"], bx["seq_sha"]] == Bp[:5] and bx["last"].strip() == "ret",
       "[%s,%s) %dB/%d·尾 bare ret（R532 身份快照逐位 join）" % (bx["lo"], bx["hi"], bx["sz"], bx["ins"]))
    ck("G2.n8700.seq", brows == PIN["b_seq"], "full SEQ %d 条 vs PIN（head %s）" % (len(brows), bx["first"]))
    bvtab = [[m["vft"], m["slot"], m["name"]] for m in vtable_membership(img, 0x6F5E8700)]
    ck("G2.n8700.novtab", bvtab == Bp[5] == [], "membership 0＝非虚槽体")
    be8 = e8_callers(img, 0x6F5E8700)
    be9 = [hex(v) for v in e9_callers(img, 0x6F5E8700)]
    bdw = [[d["sec"], d["va"]] for d in data_dword_refs(img, 0x6F5E8700)]
    bh = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in be8]
    ck("G2.n8700.channel",
       bh == Bp[6] and be9 == Bp[7] == [] and bdw == Bp[8] == [],
       "E8 恰 1 站 0x6f587448∈0x6f587430（CAbilityCargoDrop slot3 OnEvent·e0264:558 join）＋E9 0＋dw 0＝唯一直调通道")
    bjcc, bcalls, biats, bdisps = walk_analyze(img, brows)
    ck("G2.n8700.jcc", bjcc == PIN["b_jcc"] and all(j[2] for j in bjcc),
       "jcc/jmp 恰 %d 条全体内" % len(bjcc))
    pair = [s for s, t in bcalls if t == "0x6f591310"]
    ck("G2.n8700.calls", bcalls == Bp[9] and pair == ["0x6f5e88d8", "0x6f5e891b"],
       "直调恰 %d 目标·0x6f591310 双站 {0x6f5e88d8,0x6f5e891b} join R532" % len(bcalls))
    ck("G2.n8700.iat", biats == Bp[10],
       "vtable 形恰 5 {[edx+0xec],[edx+0xb8],[esi+0x310],[esi+0x300],[eax+0xb8]}（vt+0xb8→0x6f03b720 位置惯用对 join e0264:627）")
    ck("G2.n8700.disps", bdisps == Bp[11] and ARCHIVE["storm_singleton"] in bdisps,
       "成员位移面 {+0x30,+0x34,+0x6c,+0xb8,+0xec,+0x164,+0x168,+0x2d4,+0x300,+0x310}＋全局 0x6fbe4238（Storm 单例·e0132:23 join）")
    bexits = [r for r in brows if int(r[0], 16) >= 0x6F5E8927]
    ck("G2.n8700.exits", bexits == PIN["b_exits"],
       "双出口合流 {0x6f5e8920 主尾／0x6f5e8927 查询空臂→0x6f0434f0([+0x168])→0x6f5e8932}·bare ret（机读）")
    ctx1 = [r for r in brows if 0x6F5E88CE <= int(r[0], 16) <= 0x6F5E88DC]
    ctx2 = [r for r in brows if 0x6F5E890D <= int(r[0], 16) <= 0x6F5E891B]
    ck("G2.ctx.88d8", ctx1 == PIN["ctx1"],
       "0x6f591310 站①实参面 push &[ebp-0x28]→push &[ebp-0x2c]（位置三元组拷贝对 out 参）")
    ck("G2.ctx.891b", ctx2 == PIN["ctx2"],
       "0x6f591310 站②实参面 push &[ebp-0x1c]→push &[ebp-0x20]（第二份三元组 out 参·尾 ret 前）")

    # ---- 宿主 0x6f587430 CAbilityCargoDrop slot3 OnEvent（gate 复钉） ----
    Hp = PIN["h_pin"]
    hseq, hx = fn_full(img, 0x6F587430)
    hrows = [[a, b, t] for a, b, t in hseq]
    hvtab = [[m["vft"], m["slot"], m["name"]] for m in vtable_membership(img, 0x6F587430)]
    ck("G3.host.587430",
       [hx["lo"], hx["hi"], hx["sz"], hx["ins"], hx["seq_sha"]] == Hp[:5]
       and hrows == PIN["h_seq"]
       and hvtab == Hp[5] == [["0x6fa1365c", 3, ".?AVCAbilityCargoDrop@@"]],
       "extent [%s,%s) %dB/%d·slot3 membership {0x6fa1365c·slot 3}（occup-order-cargo vt+0xc join）"
       % (hx["lo"], hx["hi"], hx["sz"], hx["ins"]))
    gate = [t for _, _, t in hrows if t.startswith("cmp dword ptr [eax + 8]")]
    ck("G3.host.gate",
       gate == ["cmp dword ptr [eax + 8], %s" % ARCHIVE["host_gate"]]
       and "call 0x6f5e8700" in [t for _, _, t in hrows]
       and "jmp 0x6f4082a0" in [t for _, _, t in hrows]
       and ARCHIVE["simple_spell_slot3"] == "0x6f4082a0",
       "gate [evt+8]==0xd01c3→call 0x6f5e8700→mov eax,1→ret 4／else 尾跳 0x6f4082a0＝e0264:558 既档 join 逐位复钉（CAbilitySimpleSpell slot3）")

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FRONTGATE3-EV（menu 台账 R533＝R532 节沿留移交①兑现）两体 own-body 逐句：")
    L.insert(1, "0x6f5e4330 CAbilityCargoDrop vt slot63（298B/92·纯 vtable 分派）＋0x6f5e8700 非虚（569B/196·唯一 caller＝slot3 gate）·零桥只读。")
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
