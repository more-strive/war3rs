0x6f13a510: push ebp
0x6f13a511: mov ebp, esp
0x6f13a513: sub esp, 0x6c
0x6f13a516: lea eax, [ecx + 0x64]
0x6f13a519: lea ecx, [ebp - 0xc]
0x6f13a51c: push esi
0x6f13a51d: push edi
0x6f13a51e: mov edi, dword ptr [ebp + 8]
0x6f13a521: mov esi, edx
0x6f13a523: push eax
0x6f13a524: lea edx, [edi + 0x10c]
0x6f13a52a: call 0x6f1aa530
0x6f13a52f: sub esp, 0xc
0x6f13a532: mov ecx, esp
0x6f13a534: movq xmm0, qword ptr [eax]
0x6f13a538: mov eax, dword ptr [eax + 8]
0x6f13a53b: movq qword ptr [ecx], xmm0
0x6f13a53f: mov dword ptr [ecx + 8], eax
0x6f13a542: mov ecx, 8
0x6f13a547: call 0x6f0cc650
0x6f13a54c: mov ecx, dword ptr [esi + 8]
0x6f13a54f: call 0x6f139060
0x6f13a554: cmp dword ptr [edi + 0x104], 0
0x6f13a55b: jne 0x6f13a5bd
0x6f13a55d: test eax, eax
0x6f13a55f: je 0x6f13a59b
0x6f13a561: movdqu xmm0, xmmword ptr [eax]
0x6f13a565: movdqu xmmword ptr [ebp - 0x3c], xmm0
0x6f13a56a: movdqu xmm0, xmmword ptr [eax + 0x10]
0x6f13a56f: movdqu xmmword ptr [ebp - 0x2c], xmm0
0x6f13a574: movdqu xmm0, xmmword ptr [eax + 0x20]
0x6f13a579: lea eax, [ebp - 0x3c]
0x6f13a57c: mov ecx, eax
0x6f13a57e: movdqu xmmword ptr [ebp - 0x1c], xmm0
0x6f13a583: call 0x6f0e39e0
0x6f13a588: mov ecx, dword ptr [edi + 0x104]
0x6f13a58e: call 0x6f0e38e0
0x6f13a593: pop edi
0x6f13a594: pop esi
0x6f13a595: mov esp, ebp
0x6f13a597: pop ebp
0x6f13a598: ret 4
0x6f13a59b: lea ecx, [ebp - 0x6c]
0x6f13a59e: call 0x6f0a3d80
0x6f13a5a3: mov ecx, eax
0x6f13a5a5: call 0x6f0e39e0
0x6f13a5aa: mov ecx, dword ptr [edi + 0x104]
0x6f13a5b0: call 0x6f0e38e0
0x6f13a5b5: pop edi
0x6f13a5b6: pop esi
0x6f13a5b7: mov esp, ebp
0x6f13a5b9: pop ebp
0x6f13a5ba: ret 4
0x6f13a5bd: mov ecx, dword ptr [edi + 0xf0]
0x6f13a5c3: mov edx, eax
0x6f13a5c5: call 0x6f0e3920
0x6f13a5ca: mov ecx, dword ptr [edi + 0x104]
0x6f13a5d0: call 0x6f0e38e0
0x6f13a5d5: pop edi
0x6f13a5d6: pop esi
0x6f13a5d7: mov esp, ebp
0x6f13a5d9: pop ebp
0x6f13a5da: ret 4
-- 线性反汇编 63 条，入口 0x6f13a510
