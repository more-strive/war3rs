0x6f77efe0: push ebp
0x6f77efe1: mov ebp, esp
0x6f77efe3: sub esp, 0x18
0x6f77efe6: push ebx
0x6f77efe7: push esi
0x6f77efe8: push edi
0x6f77efe9: lea eax, [ebp - 0xc]
0x6f77efec: mov dword ptr [ebp - 0xc], 0
0x6f77eff3: push eax
0x6f77eff4: lea eax, [ebp - 0x18]
0x6f77eff7: mov dword ptr [ebp - 8], 0
0x6f77effe: push eax
0x6f77efff: mov eax, dword ptr [ebp + 8]
0x6f77f002: mov edi, edx
0x6f77f004: add eax, 0x40
0x6f77f007: mov dword ptr [ebp - 4], 0
0x6f77f00e: mov ebx, ecx
0x6f77f010: mov dword ptr [ebp - 0x18], 0
0x6f77f017: push eax
0x6f77f018: push ebx
0x6f77f019: lea ecx, [edi + 0x118]
0x6f77f01f: mov dword ptr [ebp - 0x14], 0
0x6f77f026: mov dword ptr [ebp - 0x10], 0
0x6f77f02d: call 0x6f77a9e0
0x6f77f032: mov esi, dword ptr [ebp + 0xc]
0x6f77f035: movss xmm1, dword ptr [0x6f950d8c]
0x6f77f03d: movss xmm3, dword ptr [0x6f956ab0]
0x6f77f045: movss xmm4, dword ptr [0x6f961898]
0x6f77f04d: test eax, eax
0x6f77f04f: je 0x6f77f0df
0x6f77f055: movss xmm2, dword ptr [ebp - 4]
0x6f77f05a: xorps xmm0, xmm0
0x6f77f05d: comiss xmm0, xmm2
0x6f77f060: jbe 0x6f77f067
0x6f77f062: movaps xmm2, xmm0
0x6f77f065: jmp 0x6f77f06f
0x6f77f067: comiss xmm2, xmm1
0x6f77f06a: jbe 0x6f77f06f
0x6f77f06c: movaps xmm2, xmm1
0x6f77f06f: mulss xmm2, xmm3
0x6f77f073: addss xmm2, xmm4
0x6f77f077: movss dword ptr [ebp + 0xc], xmm2
0x6f77f07c: mov eax, dword ptr [ebp + 0xc]
0x6f77f07f: movss xmm2, dword ptr [ebp - 8]
0x6f77f084: shr eax, 0xe
0x6f77f087: comiss xmm0, xmm2
0x6f77f08a: mov byte ptr [esi + 0x1a], al
0x6f77f08d: jbe 0x6f77f094
0x6f77f08f: movaps xmm2, xmm0
0x6f77f092: jmp 0x6f77f09c
0x6f77f094: comiss xmm2, xmm1
0x6f77f097: jbe 0x6f77f09c
0x6f77f099: movaps xmm2, xmm1
0x6f77f09c: mulss xmm2, xmm3
0x6f77f0a0: addss xmm2, xmm4
0x6f77f0a4: movss dword ptr [ebp + 0xc], xmm2
0x6f77f0a9: mov eax, dword ptr [ebp + 0xc]
0x6f77f0ac: movss xmm2, dword ptr [ebp - 0xc]
0x6f77f0b1: shr eax, 0xe
0x6f77f0b4: comiss xmm0, xmm2
0x6f77f0b7: mov byte ptr [esi + 0x19], al
0x6f77f0ba: jbe 0x6f77f0c1
0x6f77f0bc: movaps xmm2, xmm0
0x6f77f0bf: jmp 0x6f77f0c9
0x6f77f0c1: comiss xmm2, xmm1
0x6f77f0c4: jbe 0x6f77f0c9
0x6f77f0c6: movaps xmm2, xmm1
0x6f77f0c9: mulss xmm2, xmm3
0x6f77f0cd: addss xmm2, xmm4
0x6f77f0d1: movss dword ptr [ebp + 0xc], xmm2
0x6f77f0d6: mov eax, dword ptr [ebp + 0xc]
0x6f77f0d9: shr eax, 0xe
0x6f77f0dc: mov byte ptr [esi + 0x18], al
0x6f77f0df: lea eax, [ebp - 0xc]
0x6f77f0e2: mov dword ptr [ebp - 0x18], 0
0x6f77f0e9: push eax
0x6f77f0ea: lea eax, [ebp - 0x18]
0x6f77f0ed: mov dword ptr [ebp - 0x14], 0
0x6f77f0f4: push eax
0x6f77f0f5: mov eax, dword ptr [ebp + 8]
0x6f77f0f8: lea ecx, [edi + 0x150]
0x6f77f0fe: add eax, 0x64
0x6f77f101: mov dword ptr [ebp - 0x10], 0
0x6f77f108: push eax
0x6f77f109: push ebx
0x6f77f10a: call 0x6f77a9e0
0x6f77f10f: test eax, eax
0x6f77f111: je 0x6f77f1b9
0x6f77f117: movss xmm2, dword ptr [ebp - 4]
0x6f77f11c: xorps xmm0, xmm0
0x6f77f11f: comiss xmm0, xmm2
0x6f77f122: movss xmm1, dword ptr [0x6f950d8c]
0x6f77f12a: jbe 0x6f77f131
0x6f77f12c: movaps xmm2, xmm0
0x6f77f12f: jmp 0x6f77f139
0x6f77f131: comiss xmm2, xmm1
0x6f77f134: jbe 0x6f77f139
0x6f77f136: movaps xmm2, xmm1
0x6f77f139: movss xmm3, dword ptr [0x6f956ab0]
0x6f77f141: movss xmm4, dword ptr [0x6f961898]
0x6f77f149: mulss xmm2, xmm3
0x6f77f14d: addss xmm2, xmm4
0x6f77f151: movss dword ptr [ebp + 8], xmm2
0x6f77f156: mov eax, dword ptr [ebp + 8]
0x6f77f159: movss xmm2, dword ptr [ebp - 8]
0x6f77f15e: shr eax, 0xe
0x6f77f161: comiss xmm0, xmm2
0x6f77f164: mov byte ptr [esi + 0x16], al
0x6f77f167: jbe 0x6f77f16e
0x6f77f169: movaps xmm2, xmm0
0x6f77f16c: jmp 0x6f77f176
0x6f77f16e: comiss xmm2, xmm1
0x6f77f171: jbe 0x6f77f176
0x6f77f173: movaps xmm2, xmm1
0x6f77f176: mulss xmm2, xmm3
0x6f77f17a: addss xmm2, xmm4
0x6f77f17e: movss dword ptr [ebp + 8], xmm2
0x6f77f183: mov eax, dword ptr [ebp + 8]
0x6f77f186: movss xmm2, dword ptr [ebp - 0xc]
0x6f77f18b: shr eax, 0xe
0x6f77f18e: comiss xmm0, xmm2
0x6f77f191: mov byte ptr [esi + 0x15], al
0x6f77f194: ja 0x6f77f1a3
0x6f77f196: comiss xmm2, xmm1
0x6f77f199: jbe 0x6f77f1a0
0x6f77f19b: movaps xmm0, xmm1
0x6f77f19e: jmp 0x6f77f1a3
0x6f77f1a0: movaps xmm0, xmm2
0x6f77f1a3: mulss xmm0, xmm3
0x6f77f1a7: addss xmm0, xmm4
0x6f77f1ab: movss dword ptr [ebp + 8], xmm0
0x6f77f1b0: mov eax, dword ptr [ebp + 8]
0x6f77f1b3: shr eax, 0xe
0x6f77f1b6: mov byte ptr [esi + 0x14], al
0x6f77f1b9: pop edi
0x6f77f1ba: pop esi
0x6f77f1bb: pop ebx
0x6f77f1bc: mov esp, ebp
0x6f77f1be: pop ebp
0x6f77f1bf: ret 8
-- 线性反汇编 140 条，入口 0x6f77efe0
