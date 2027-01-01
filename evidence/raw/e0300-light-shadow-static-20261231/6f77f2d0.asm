0x6f77f2d0: push ebp
0x6f77f2d1: mov ebp, esp
0x6f77f2d3: sub esp, 0x1c
0x6f77f2d6: push ebx
0x6f77f2d7: push esi
0x6f77f2d8: push edi
0x6f77f2d9: mov edi, edx
0x6f77f2db: mov edx, ecx
0x6f77f2dd: mov dword ptr [ebp - 8], edx
0x6f77f2e0: mov eax, dword ptr [edx + 0x48]
0x6f77f2e3: mov esi, dword ptr [edi + 0xac]
0x6f77f2e9: mov eax, dword ptr [eax + 0x14]
0x6f77f2ec: mov eax, dword ptr [eax + 8]
0x6f77f2ef: mov ebx, dword ptr [eax + esi*4]
0x6f77f2f2: test ebx, ebx
0x6f77f2f4: je 0x6f77f3b4
0x6f77f2fa: mov eax, dword ptr [edx]
0x6f77f2fc: mov ecx, dword ptr [edi + 0xa8]
0x6f77f302: mov eax, dword ptr [eax + 0x18]
0x6f77f305: mov eax, dword ptr [eax + ecx*4]
0x6f77f308: mov ecx, ebx
0x6f77f30a: mov dword ptr [ebp - 4], eax
0x6f77f30d: call 0x6f0cc630
0x6f77f312: mov ecx, dword ptr [ebp - 4]
0x6f77f315: mov esi, eax
0x6f77f317: lea eax, [ebp - 0xc]
0x6f77f31a: mov dword ptr [ebp - 0xc], 0x3f800000
0x6f77f321: push eax
0x6f77f322: lea eax, [ebp - 0x10]
0x6f77f325: mov dword ptr [ebp - 0x10], 0x3f800000
0x6f77f32c: push eax
0x6f77f32d: add ecx, 0x58
0x6f77f330: push ecx
0x6f77f331: push dword ptr [ebp - 8]
0x6f77f334: lea ecx, [edi + 0xc4]
0x6f77f33a: call 0x6f77d350
0x6f77f33f: test eax, eax
0x6f77f341: jne 0x6f77f34b
0x6f77f343: cmp dword ptr [edi + 0xc8], eax
0x6f77f349: jne 0x6f77f362
0x6f77f34b: movss xmm0, dword ptr [ebp - 0xc]
0x6f77f350: xor eax, eax
0x6f77f352: comiss xmm0, dword ptr [0x6f950d84]
0x6f77f359: seta al
0x6f77f35c: mov dword ptr [esi], eax
0x6f77f35e: test eax, eax
0x6f77f360: je 0x6f77f3ad
0x6f77f362: mov ecx, dword ptr [ebp - 8]
0x6f77f365: mov edx, edi
0x6f77f367: push esi
0x6f77f368: push dword ptr [ebp - 4]
0x6f77f36b: call 0x6f77efe0
0x6f77f370: mov ecx, dword ptr [ebp - 8]
0x6f77f373: mov edx, edi
0x6f77f375: push esi
0x6f77f376: push dword ptr [ebp - 4]
0x6f77f379: call 0x6f77f250
0x6f77f37e: mov ecx, esi
0x6f77f380: call 0x6f77f1d0
0x6f77f385: cmp dword ptr [esi + 4], 0
0x6f77f389: je 0x6f77f3ad
0x6f77f38b: mov eax, dword ptr [ebp + 8]
0x6f77f38e: lea edx, [esi + 8]
0x6f77f391: lea ecx, [ebp - 0x1c]
0x6f77f394: movq xmm0, qword ptr [eax]
0x6f77f398: movq qword ptr [edx], xmm0
0x6f77f39c: mov eax, dword ptr [eax + 8]
0x6f77f39f: mov dword ptr [edx + 8], eax
0x6f77f3a2: push dword ptr [0x6fbee648]
0x6f77f3a8: call 0x6f1aaaf0
0x6f77f3ad: mov ecx, ebx
0x6f77f3af: call 0x6f0cc9b0
0x6f77f3b4: pop edi
0x6f77f3b5: pop esi
0x6f77f3b6: pop ebx
0x6f77f3b7: mov esp, ebp
0x6f77f3b9: pop ebp
-- 线性反汇编 77 条，入口 0x6f77f2d0
