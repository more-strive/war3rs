#!/usr/bin/env python3
# probe_e0271j_frontgate_ev.py -- MENU-FRONTGATE-EV（menu 台账 R531＝R530 节沿留移交②兑现；2026-12-20）
#   ①共享体多 RTTI 装填机制＝vtable 表邻接布局（4 体 membership 全谱＋slot 机器核验 11 标注）
#   ②0x6f571400 e0264 增补十六(e) 既档 join 复核＋唯一 caller FUN_6f5ea240 返回码消费域
#   ③订单门两前门 e0335 INPUT-EV4 ⑤ 既档 join 复核
#   ④SetScreen(1) 载入流两站宿主（FUN_6f2848d0 full SEQ·R527 钉 join＋FUN_6f284f90 R595 join）
# 零桥 capstone 只读取证；不启动/不 attach/零运行期探针/零视觉判读。
# PIN 值全部由 builder .local/frontgate-ev-r531/{recon1→facts.json→gen_probe1} 机械注入零手抄。
import argparse
import hashlib
import struct
import sys
from pathlib import Path

import capstone
from capstone.x86 import X86_OP_MEM

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME = Path(__file__).resolve().parents[2] / "testdata" / "WarcraftIIIFrozenThrone" / "Game.dll"
SUMMARY = Path(__file__).resolve().parents[2] / "evidence" / "summaries" / "e0271j-frontgate-ev.txt"

PIN = {
    "sha256": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    "shared": {"0x6f56f980": [[["0x6f9b1d58", 47, "0x6f9b1e14", ".?AVCEffectClusterRockets@@"], ["0x6f9b25fc", 47, "0x6f9b26b8", ".?AVCEffectHealingSpray@@"]], {"0x6f9b1d58": 57, "0x6f9b25fc": 57}, ["0x8a4"]], "0x6f56fb70": [[["0x6fa0a684", 48, "0x6fa0a744", ".?AVCEffectTranquility@@"], ["0x6fa0ae80", 48, "0x6fa0af40", ".?AVCEffectStarfall@@"], ["0x6fa0b680", 48, "0x6fa0b740", ".?AVCEffectMonsoon@@"], ["0x6fa13ee0", 48, "0x6fa13fa0", ".?AVCEffectDeathAndDecay@@"], ["0x6fa1434c", 48, "0x6fa1440c", ".?AVCEffectFlameStrike@@"], ["0x6fa16620", 48, "0x6fa166e0", ".?AVCEffectBallsOfFire@@"]], {"0x6fa0a684": 56, "0x6fa0ae80": 57, "0x6fa0b680": 57, "0x6fa13ee0": 56, "0x6fa1434c": 57, "0x6fa16620": 58}, ["0x7fc", "0x800", "0x8860", "0x46c", "0x22d4"]], "0x6f6b00d0": [[["0x6fa25534", 54, "0x6fa2560c", ".?AVCBuffArtillery@@"], ["0x6fa2e52c", 54, "0x6fa2e604", ".?AVCArtilleryVolcano@@"]], {"0x6fa25534": 57, "0x6fa2e52c": 58}, ["0x8ff8"]], "0x6f635de0": [[["0x6fa49f4c", 54, "0x6fa4a024", ".?AVCWidget@@"], ["0x6fa4a118", 54, "0x6fa4a1f0", ".?AVCSelectable@@"], ["0x6fa4a2ec", 54, "0x6fa4a3c4", ".?AVCItem@@"], ["0x6fa4a704", 54, "0x6fa4a7dc", ".?AVCUnit@@"], ["0x6fa4ffbc", 54, "0x6fa50094", ".?AVCDestructable@@"], ["0x6fa6a834", 54, "0x6fa6a90c", ".?AVCCaptainAI@@"]], {"0x6fa49f4c": 96, "0x6fa4a118": 107, "0x6fa4a2ec": 110, "0x6fa4a704": 118, "0x6fa4ffbc": 109, "0x6fa6a834": 96}, ["0x1cc", "0x1d4", "0x418", "0x58b8", "0x1a878"]]},
    "slot_tags": {"0x6f56f980": 47, "0x6f56fb70": 48, "0x6f6b00d0": 54, "0x6f635de0": 54, "0x6f4ab5a0": 265, "0x6f4addd0": 265, "0x6f5b86d0": 265, "0x6f532a00": 83, "0x6f533310": 83, "0x6f533750": 83, "0x6f533ab0": 83},
    "emit_container": ["0x6f571400", "0x6f5714db", 219, 96, "64c676a70dd0239d72e8043257d8c3f108d9e9d1159fbac309baaa11e047aba3", [["0x6f5ea38d", "0x6f5ea240"]]],
    "caller_host": ["0x6f5ea240", "0x6f5ea3e4", 420, 135, "ef576dc3fcea0e46c00fe311b0e77bcb082e980bfdc7f215b40c0c23997f1f40", [], [["0x6f5dde88", "0x6f5ddda0"], ["0x6f5e66e2", "0x6f5e6660"], ["0x6f8a89fa", "0x6f8a8910"], ["0x6f8ab9d7", "0x6f8aad10"], ["0x6f8ad901", "0x6f8ad6e0"]]],
    "station_ctx": [["0x6f5ea38a", "8bce", "mov ecx, esi"], ["0x6f5ea38c", "57", "push edi"], ["0x6f5ea38d", "e86e70f8ff", "call 0x6f571400"], ["0x6f5ea392", "5e", "pop esi"], ["0x6f5ea393", "85c0", "test eax, eax"], ["0x6f5ea395", "7534", "jne 0x6f5ea3cb"], ["0x6f5ea397", "f30f104304", "movss xmm0, dword ptr [ebx + 4]"], ["0x6f5ea39c", "83ec10", "sub esp, 0x10"], ["0x6f5ea39f", "0f5ac0", "cvtps2pd xmm0, xmm0"], ["0x6f5ea3a2", "f20f11442408", "movsd qword ptr [esp + 8], xmm0"], ["0x6f5ea3a8", "f30f1003", "movss xmm0, dword ptr [ebx]"]],
    "jne_target_ctx": [["0x6f5ea3cb", "8b4dfc", "mov ecx, dword ptr [ebp - 4]"], ["0x6f5ea3ce", "8d45f4", "lea eax, [ebp - 0xc]"], ["0x6f5ea3d1", "50", "push eax"], ["0x6f5ea3d2", "8d45f0", "lea eax, [ebp - 0x10]"], ["0x6f5ea3d5", "50", "push eax"], ["0x6f5ea3d6", "e8356ffaff", "call 0x6f591310"], ["0x6f5ea3db", "8b45d0", "mov eax, dword ptr [ebp - 0x30]"]],
    "door1": ["0x6f6547c0", "0x6f654886", 198, 70, "7ffe0efd8613cad142c20eec3e56a8128b3357fa8c75260c9c86ad21d8bd0a2b"],
    "door2": ["0x6f654890", "0x6f654914", 132, 52, "24cab714725768ec237885cb3123f2e494ddad21080ab49217560ff72ec09ac2", [["0x6f65475f", "0x6f654740"]]],
    "h8d0_meta": ["0x6f2848d0", "0x6f284b01", 561, 157],
    "h8d0_seq": [["0x6f2848d0", "55", "push ebp"], ["0x6f2848d1", "8bec", "mov ebp, esp"], ["0x6f2848d3", "81ec7c010000", "sub esp, 0x17c"], ["0x6f2848d9", "a174a7b66f", "mov eax, dword ptr [0x6fb6a774]"], ["0x6f2848de", "33c5", "xor eax, ebp"], ["0x6f2848e0", "8945fc", "mov dword ptr [ebp - 4], eax"], ["0x6f2848e3", "53", "push ebx"], ["0x6f2848e4", "56", "push esi"], ["0x6f2848e5", "8bf1", "mov esi, ecx"], ["0x6f2848e7", "57", "push edi"], ["0x6f2848e8", "89b588feffff", "mov dword ptr [ebp - 0x178], esi"], ["0x6f2848ee", "e88dcdffff", "call 0x6f281680"], ["0x6f2848f3", "ff7610", "push dword ptr [esi + 0x10]"], ["0x6f2848f6", "ba4053286f", "mov edx, 0x6f285340"], ["0x6f2848fb", "b979000940", "mov ecx, 0x40090079"], ["0x6f284900", "e89bb00800", "call 0x6f30f9a0"], ["0x6f284905", "ff7610", "push dword ptr [esi + 0x10]"], ["0x6f284908", "bad048286f", "mov edx, 0x6f2848d0"], ["0x6f28490d", "b97e000940", "mov ecx, 0x4009007e"], ["0x6f284912", "e889b00800", "call 0x6f30f9a0"], ["0x6f284917", "8b5610", "mov edx, dword ptr [esi + 0x10]"], ["0x6f28491a", "8d8d8cfeffff", "lea ecx, [ebp - 0x174]"], ["0x6f284920", "c6858cfeffff00", "mov byte ptr [ebp - 0x174], 0"], ["0x6f284927", "c685acfeffff00", "mov byte ptr [ebp - 0x154], 0"], ["0x6f28492e", "c685bcfeffff00", "mov byte ptr [ebp - 0x144], 0"], ["0x6f284935", "e836910800", "call 0x6f30da70"], ["0x6f28493a", "8d958cfeffff", "lea edx, [ebp - 0x174]"], ["0x6f284940", "c68544ffffff00", "mov byte ptr [ebp - 0xbc], 0"], ["0x6f284947", "8d8d44ffffff", "lea ecx, [ebp - 0xbc]"], ["0x6f28494d", "c68564ffffff00", "mov byte ptr [ebp - 0x9c], 0"], ["0x6f284954", "c6459800", "mov byte ptr [ebp - 0x68], 0"], ["0x6f284958", "c645ce00", "mov byte ptr [ebp - 0x32], 0"], ["0x6f28495c", "e89feaffff", "call 0x6f283400"], ["0x6f284961", "e88ad8ffff", "call 0x6f2821f0"], ["0x6f284966", "8bd8", "mov ebx, eax"], ["0x6f284968", "85db", "test ebx, ebx"], ["0x6f28496a", "0f847e010000", "je 0x6f284aee"], ["0x6f284970", "a13842be6f", "mov eax, dword ptr [0x6fbe4238]"], ["0x6f284975", "8bcb", "mov ecx, ebx"], ["0x6f284977", "898584feffff", "mov dword ptr [ebp - 0x17c], eax"], ["0x6f28497d", "e82e19f4ff", "call 0x6f1c62b0"], ["0x6f284982", "8bf8", "mov edi, eax"], ["0x6f284984", "85ff", "test edi, edi"], ["0x6f284986", "0f8428010000", "je 0x6f284ab4"], ["0x6f28498c", "803f00", "cmp byte ptr [edi], 0"], ["0x6f28498f", "0f841f010000", "je 0x6f284ab4"], ["0x6f284995", "6a01", "push 1"], ["0x6f284997", "57", "push edi"], ["0x6f284998", "6a00", "push 0"], ["0x6f28499a", "e83dbde9ff", "call 0x6f1206dc"], ["0x6f28499f", "85c0", "test eax, eax"], ["0x6f2849a1", "0f840d010000", "je 0x6f284ab4"], ["0x6f2849a7", "8bb334040000", "mov esi, dword ptr [ebx + 0x434]"], ["0x6f2849ad", "8bcb", "mov ecx, ebx"], ["0x6f2849af", "e82cd70600", "call 0x6f2f20e0"], ["0x6f2849b4", "50", "push eax"], ["0x6f2849b5", "6a00", "push 0"], ["0x6f2849b7", "8bd6", "mov edx, esi"], ["0x6f2849b9", "8bcf", "mov ecx, edi"], ["0x6f2849bb", "e83097f4ff", "call 0x6f1ce0f0"], ["0x6f2849c0", "85c0", "test eax, eax"], ["0x6f2849c2", "0f84e6000000", "je 0x6f284aae"], ["0x6f2849c8", "f30f6f8338040000", "movdqu xmm0, xmmword ptr [ebx + 0x438]"], ["0x6f2849d0", "8b8348040000", "mov eax, dword ptr [ebx + 0x448]"], ["0x6f2849d6", "8bcb", "mov ecx, ebx"], ["0x6f2849d8", "8945f8", "mov dword ptr [ebp - 8], eax"], ["0x6f2849db", "f30f7f45e8", "movdqu xmmword ptr [ebp - 0x18], xmm0"], ["0x6f2849e0", "e8fbd60600", "call 0x6f2f20e0"], ["0x6f2849e5", "50", "push eax"], ["0x6f2849e6", "6a00", "push 0"], ["0x6f2849e8", "8d55e8", "lea edx, [ebp - 0x18]"], ["0x6f2849eb", "8bcf", "mov ecx, edi"], ["0x6f2849ed", "e87e97f4ff", "call 0x6f1ce170"], ["0x6f2849f2", "85c0", "test eax, eax"], ["0x6f2849f4", "0f84b4000000", "je 0x6f284aae"], ["0x6f2849fa", "8b8d84feffff", "mov ecx, dword ptr [ebp - 0x17c]"], ["0x6f284a00", "57", "push edi"], ["0x6f284a01", "8b4930", "mov ecx, dword ptr [ecx + 0x30]"], ["0x6f284a04", "83c124", "add ecx, 0x24"], ["0x6f284a07", "e804c9dcff", "call 0x6f051310"], ["0x6f284a0c", "33d2", "xor edx, edx"], ["0x6f284a0e", "8d4a04", "lea ecx, [edx + 4]"], ["0x6f284a11", "e87a4d0600", "call 0x6f2e9790"], ["0x6f284a16", "33d2", "xor edx, edx"], ["0x6f284a18", "8d4a01", "lea ecx, [edx + 1]"], ["0x6f284a1b", "e8001b0600", "call 0x6f2e6520"], ["0x6f284a20", "8b8578ffffff", "mov eax, dword ptr [ebp - 0x88]"], ["0x6f284a26", "8d5598", "lea edx, [ebp - 0x68]"], ["0x6f284a29", "2500000800", "and eax, 0x80000"], ["0x6f284a2e", "8bcb", "mov ecx, ebx"], ["0x6f284a30", "50", "push eax"], ["0x6f284a31", "e87a11f4ff", "call 0x6f1c5bb0"], ["0x6f284a36", "85c0", "test eax, eax"], ["0x6f284a38", "7538", "jne 0x6f284a72"], ["0x6f284a3a", "e871ccffff", "call 0x6f2816b0"], ["0x6f284a3f", "6a00", "push 0"], ["0x6f284a41", "e8dabe0300", "call 0x6f2c0920"], ["0x6f284a46", "8bc8", "mov ecx, eax"], ["0x6f284a48", "e8d355e4ff", "call 0x6f0ca020"], ["0x6f284a4d", "8bc8", "mov ecx, eax"], ["0x6f284a4f", "8b10", "mov edx, dword ptr [eax]"], ["0x6f284a51", "ff92d4000000", "call dword ptr [edx + 0xd4]"], ["0x6f284a57", "e894c60300", "call 0x6f2c10f0"], ["0x6f284a5c", "85c0", "test eax, eax"], ["0x6f284a5e", "7407", "je 0x6f284a67"], ["0x6f284a60", "8bc8", "mov ecx, eax"], ["0x6f284a62", "e8d99c0600", "call 0x6f2ee740"], ["0x6f284a67", "8b8588feffff", "mov eax, dword ptr [ebp - 0x178]"], ["0x6f284a6d", "ff7010", "push dword ptr [eax + 0x10]"], ["0x6f284a70", "eb72", "jmp 0x6f284ae4"], ["0x6f284a72", "8bcb", "mov ecx, ebx"], ["0x6f284a74", "e8c7b8ffff", "call 0x6f280340"], ["0x6f284a79", "e832ccffff", "call 0x6f2816b0"], ["0x6f284a7e", "8b8588feffff", "mov eax, dword ptr [ebp - 0x178]"], ["0x6f284a84", "ba604c286f", "mov edx, 0x6f284c60"], ["0x6f284a89", "b97f000940", "mov ecx, 0x4009007f"], ["0x6f284a8e", "ff7010", "push dword ptr [eax + 0x10]"], ["0x6f284a91", "6a00", "push 0"], ["0x6f284a93", "e888a20800", "call 0x6f30ed20"], ["0x6f284a98", "5f", "pop edi"], ["0x6f284a99", "5e", "pop esi"], ["0x6f284a9a", "b801000000", "mov eax, 1"], ["0x6f284a9f", "5b", "pop ebx"], ["0x6f284aa0", "8b4dfc", "mov ecx, dword ptr [ebp - 4]"], ["0x6f284aa3", "33cd", "xor ecx, ebp"], ["0x6f284aa5", "e87bc64e00", "call 0x6f771125"], ["0x6f284aaa", "8be5", "mov esp, ebp"], ["0x6f284aac", "5d", "pop ebp"], ["0x6f284aad", "c3", "ret "], ["0x6f284aae", "8bb588feffff", "mov esi, dword ptr [ebp - 0x178]"], ["0x6f284ab4", "e8f7cbffff", "call 0x6f2816b0"], ["0x6f284ab9", "6a00", "push 0"], ["0x6f284abb", "e860be0300", "call 0x6f2c0920"], ["0x6f284ac0", "8bc8", "mov ecx, eax"], ["0x6f284ac2", "e85955e4ff", "call 0x6f0ca020"], ["0x6f284ac7", "8bc8", "mov ecx, eax"], ["0x6f284ac9", "8b10", "mov edx, dword ptr [eax]"], ["0x6f284acb", "ff92d4000000", "call dword ptr [edx + 0xd4]"], ["0x6f284ad1", "e81ac60300", "call 0x6f2c10f0"], ["0x6f284ad6", "85c0", "test eax, eax"], ["0x6f284ad8", "7407", "je 0x6f284ae1"], ["0x6f284ada", "8bc8", "mov ecx, eax"], ["0x6f284adc", "e85f9c0600", "call 0x6f2ee740"], ["0x6f284ae1", "ff7610", "push dword ptr [esi + 0x10]"], ["0x6f284ae4", "33d2", "xor edx, edx"], ["0x6f284ae6", "8d4a07", "lea ecx, [edx + 7]"], ["0x6f284ae9", "e8d29e0800", "call 0x6f30e9c0"], ["0x6f284aee", "8b4dfc", "mov ecx, dword ptr [ebp - 4]"], ["0x6f284af1", "33c0", "xor eax, eax"], ["0x6f284af3", "5f", "pop edi"], ["0x6f284af4", "5e", "pop esi"], ["0x6f284af5", "33cd", "xor ecx, ebp"], ["0x6f284af7", "5b", "pop ebx"], ["0x6f284af8", "e828c64e00", "call 0x6f771125"], ["0x6f284afd", "8be5", "mov esp, ebp"], ["0x6f284aff", "5d", "pop ebp"], ["0x6f284b00", "c3", "ret "]],
    "h8d0_calls": [["0x6f2848ee", "call 0x6f281680"], ["0x6f284900", "call 0x6f30f9a0"], ["0x6f284912", "call 0x6f30f9a0"], ["0x6f284935", "call 0x6f30da70"], ["0x6f28495c", "call 0x6f283400"], ["0x6f284961", "call 0x6f2821f0"], ["0x6f28497d", "call 0x6f1c62b0"], ["0x6f28499a", "call 0x6f1206dc"], ["0x6f2849af", "call 0x6f2f20e0"], ["0x6f2849bb", "call 0x6f1ce0f0"], ["0x6f2849e0", "call 0x6f2f20e0"], ["0x6f2849ed", "call 0x6f1ce170"], ["0x6f284a07", "call 0x6f051310"], ["0x6f284a11", "call 0x6f2e9790"], ["0x6f284a1b", "call 0x6f2e6520"], ["0x6f284a31", "call 0x6f1c5bb0"], ["0x6f284a3a", "call 0x6f2816b0"], ["0x6f284a41", "call 0x6f2c0920"], ["0x6f284a48", "call 0x6f0ca020"], ["0x6f284a57", "call 0x6f2c10f0"], ["0x6f284a62", "call 0x6f2ee740"], ["0x6f284a74", "call 0x6f280340"], ["0x6f284a79", "call 0x6f2816b0"], ["0x6f284a93", "call 0x6f30ed20"], ["0x6f284aa5", "call 0x6f771125"], ["0x6f284ab4", "call 0x6f2816b0"], ["0x6f284abb", "call 0x6f2c0920"], ["0x6f284ac2", "call 0x6f0ca020"], ["0x6f284ad1", "call 0x6f2c10f0"], ["0x6f284adc", "call 0x6f2ee740"], ["0x6f284ae9", "call 0x6f30e9c0"], ["0x6f284af8", "call 0x6f771125"]],
    "h8d0_setscreen": [["0x6f284a18", "8d4a01", "lea ecx, [edx + 1]"], ["0x6f284a1b", "e8001b0600", "call 0x6f2e6520"]],
    "h8d0_disps": ["0x1", "0x10", "0x30", "0x4", "0x434", "0x438", "0x448", "0x6fb6a774", "0x6fbe4238", "0x7", "0xd4", "0xfffffe84", "0xfffffe88", "0xfffffe8c", "0xfffffeac", "0xfffffebc", "0xffffff44", "0xffffff64", "0xffffff78", "0xffffff98", "0xffffffce", "0xffffffe8", "0xfffffff8", "0xfffffffc"],
    "hf90": ["0x6f284f90", "0x6f28507d", 237, 77],
    "setscreen_e8_n": 20,
}

# e0264 增补十六(e) 既档 join（手引档面·机械对拍）
ARCHIVE = {
    "emit_container": ("0x6f571400", "0x6f5714db", 219, 96),
    "door1": ("0x6f6547c0", "0x6f654886", 198, 70),
    "door2": ("0x6f654890", "0x6f654914", 132, 52),
    "h8d0": ("0x6f2848d0", "0x6f284b01", 561, 157),
    "hf90": ("0x6f284f90", "0x6f28507d", 237, 77),
    # e0212 L41 叙事 16 名 join
    "h8d0_e0212_names": ["0x6f2821f0", "0x6f1c62b0", "0x6f2f20e0", "0x6f1ce0f0", "0x6f1ce170",
                          "0x6f051310", "0x6f2e9790", "0x6f2e6520", "0x6f1c5bb0", "0x6f2816b0",
                          "0x6f2c0920", "0x6f0ca020", "0x6f2c10f0", "0x6f2ee740", "0x6f280340",
                          "0x6f30ed20"],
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


def vtable_span(img, vft):
    n = 0
    while n < 2000:
        if img.va2off(vft + 4 * n) is None:
            break
        v = img.words(vft + 4 * n, 1)[0]
        if not img.in_text(v):
            break
        n += 1
    return n


def fn_extent(img, lo, cap=40000, full=False):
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
    out = {"lo": hex(lo), "hi": hex(lo + (p - off)), "sz": p - off, "ins": len(seq),
           "first": seq[0][1] if seq else None,
           "seq_sha": hashlib.sha256(body.encode("utf-8")).hexdigest()}
    if full:
        out["seq"] = [[a, b, t] for a, b, t in seq]
    return out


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

    # ① 共享体 membership 全谱＋slot 机器核验（R529 标注 47/48/54/54＋7 单体 265/83）
    for fn, (members, spans, deltas) in PIN["shared"].items():
        mem = vtable_membership(img, int(fn, 16))
        got = [[m["vft"], m["slot"], m["site"], m["name"]] for m in mem]
        slots = sorted({m["slot"] for m in mem})
        names = sorted({m["name"] for m in mem if m["name"]})
        vfts = [int(m["vft"], 16) for m in sorted(mem, key=lambda x: int(x["vft"], 16))]
        dl = [hex(b - a) for a, b in zip(vfts, vfts[1:])]
        sp = {m["vft"]: vtable_span(img, int(m["vft"], 16)) for m in mem}
        ck("F1.%s.members" % fn[2:], got == members and sorted({g[1] for g in got}) == slots,
           "n=%d slots=%s tag=%s" % (len(got), slots, PIN["slot_tags"][fn]))
        ck("F1.%s.layout" % fn[2:], dl == deltas and sp == spans and len(names) == len(got),
           "deltas=%s spans=%s named=%d" % (dl, sorted(sp.values()), len(names)))
    slotchk = {}
    for fn, tag in PIN["slot_tags"].items():
        mem = vtable_membership(img, int(fn, 16))
        slotchk[fn] = sorted({m["slot"] for m in mem})
    ck("F1.slotchk11", all(slotchk[k] == [t] for k, t in PIN["slot_tags"].items()),
       "R529 slot 标注 11/11 机器证实（265/83/47/48/54）")

    # ② 0x6f571400 既档 join＋唯一 caller 消费域
    ec = fn_extent(img, 0x6F571400)
    ck("F2.container.join", (ec["lo"], ec["hi"], ec["sz"], ec["ins"]) == ARCHIVE["emit_container"],
       "[%s,%s) %dB/%d＝e0264 增补十六(e) 逐位 join" % ARCHIVE["emit_container"])
    ck("F2.container.pin", [ec["lo"], ec["hi"], ec["sz"], ec["ins"], ec["seq_sha"]] == PIN["emit_container"][:5],
       "seq_sha %s…" % ec["seq_sha"][:16])
    callers = e8_callers(img, 0x6F571400)
    ch = containing_fn(img, callers[0]) if callers else None
    ck("F2.container.caller1", [[hex(c), hex(ch) if ch else None] for c in callers] == PIN["emit_container"][5],
       "E8 callers 恰 1＝%s" % ([hex(c) for c in callers]))

    chx = fn_extent(img, 0x6F5EA240)
    ck("F2.host.extent", [chx["lo"], chx["hi"], chx["sz"], chx["ins"], chx["seq_sha"]] == PIN["caller_host"][:5],
       "[%s,%s) %dB/%d 零 vtable" % (chx["lo"], chx["hi"], chx["sz"], chx["ins"]))
    mem_ch = vtable_membership(img, 0x6F5EA240)
    ck("F2.host.novtab", mem_ch == [] and PIN["caller_host"][5] == [], "membership 0＝非虚槽体")
    hcallers = e8_callers(img, 0x6F5EA240)
    hrows = [[hex(c), hex(containing_fn(img, c)) if containing_fn(img, c) else None] for c in hcallers]
    ck("F2.host.callers5", len(hcallers) == 5 and hrows == PIN["caller_host"][6],
       "5 站 5 宿主 {0x6f5ddda0/0x6f5e6660(R529 桶二 Move join)/0x6f8a8910/0x6f8aad10/0x6f8ad6e0}")
    ctx = seq_at(img, 0x6F5EA38A, 11)
    ck("F2.station.ctx", ctx == PIN["station_ctx"],
       "call 0x6f571400→test eax,eax→jne 0x6f5ea3cb（返码双支分派）")
    jt = seq_at(img, 0x6F5EA3CB, 7)
    ck("F2.jnetgt.ctx", jt == PIN["jne_target_ctx"],
       "非零支 call 0x6f591310；零返支浮点参数构造（movss/cvtps2pd/movsd）")

    # ③ 两前门既档 join 复核
    d1 = fn_extent(img, 0x6F6547C0)
    ck("F3.door1.join", (d1["lo"], d1["hi"], d1["sz"], d1["ins"]) == ARCHIVE["door1"],
       "[%s,%s) %dB/%d＝e0335 INPUT-EV4 ⑤ join" % ARCHIVE["door1"])
    ck("F3.door1.sha", [d1["lo"], d1["hi"], d1["sz"], d1["ins"], d1["seq_sha"]] == PIN["door1"], "")
    d2 = fn_extent(img, 0x6F654890)
    ck("F3.door2.join", (d2["lo"], d2["hi"], d2["sz"], d2["ins"]) == ARCHIVE["door2"],
       "[%s,%s) %dB/%d＝e0335 INPUT-EV4 ⑤ join" % ARCHIVE["door2"])
    ck("F3.door2.sha", [d2["lo"], d2["hi"], d2["sz"], d2["ins"], d2["seq_sha"]] == PIN["door2"][:5], "")
    d2c = e8_callers(img, 0x6F654890)
    d2h = containing_fn(img, d2c[0]) if d2c else None
    ck("F3.door2.caller", [[hex(c), hex(d2h) if d2h else None] for c in d2c] == PIN["door2"][5],
       "唯一 caller 0x6f65475f∈0x6f654740＝e0169:272 既档 join")

    # ④ SetScreen(1) 载入流两站宿主
    h1 = fn_extent(img, 0x6F2848D0, full=True)
    ck("F4.h8d0.join", (h1["lo"], h1["hi"], h1["sz"], h1["ins"]) == ARCHIVE["h8d0"] == tuple(PIN["h8d0_meta"]),
       "[%s,%s) %dB/%d＝R527 钉值逐位 join" % ARCHIVE["h8d0"])
    ck("F4.h8d0.seq", h1["seq"] == PIN["h8d0_seq"],
       "full SEQ %d 条 vs PIN（head %s）" % (h1["ins"], h1["first"]))
    setpair = seq_at(img, 0x6F284A18, 2)
    ck("F4.h8d0.setscreen", setpair == PIN["h8d0_setscreen"],
       "lea ecx,[edx+1]→call 0x6f2e6520 @0x6f284a1b")
    calls = [[a, t] for a, b, t in h1["seq"] if t.startswith("call 0x")]
    ck("F4.h8d0.calls", calls == PIN["h8d0_calls"], "32 站全录")
    targets = {t.split(" ")[1] for a, t in calls}
    miss = [n for n in ARCHIVE["h8d0_e0212_names"] if n not in targets]
    ck("F4.h8d0.e0212join", miss == [], "e0212 叙事 16/16 名 join（miss=%s）" % miss)
    disps = set()
    for a, b, t in h1["seq"]:
        ins = next(iter(img.mdd.disasm(bytes.fromhex(b), int(a, 16))), None)
        if ins is None:
            continue
        for op in ins.operands:
            if op.type == X86_OP_MEM and op.mem.disp:
                disps.add(hex(op.mem.disp & 0xFFFFFFFF))
    ck("F4.h8d0.disps", sorted(disps) == PIN["h8d0_disps"] and "0x104" not in disps and "0x324" not in disps,
       "0x104/0x324 体内零命中＝语境在被调链既档（e0147/e0177·R527 L270 自注一致）")
    h2 = fn_extent(img, 0x6F284F90)
    ck("F4.hf90.join", (h2["lo"], h2["hi"], h2["sz"], h2["ins"]) == ARCHIVE["hf90"] == tuple(PIN["hf90"]),
       "[%s,%s) %dB/%d＝R595 既档 extent join" % ARCHIVE["hf90"])
    ck("F4.setscreen.e8", len(e8_callers(img, 0x6F2E6520)) == int(PIN["setscreen_e8_n"]) == 20,
       "E8 恰 20＝E-0063 既档 join")

    n_pass = sum(1 for _, ok, _ in C if ok)
    n_fail = sum(1 for _, ok, _ in C if not ok)
    L.append("")
    L.append("target Game.dll sha256 = %s" % img.sha256)
    L.append("")
    L.insert(0, "MENU-FRONTGATE-EV（menu 台账 R531＝R530 节沿留移交②兑现）共享体装填机制/发射容器消费域/两前门/载入流两站宿主：")
    L.insert(1, "vtable 表邻接布局＋slot 机器核验＋既档 join 三面＋0x6f5ea240 返码消费域（零桥只读）。")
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
