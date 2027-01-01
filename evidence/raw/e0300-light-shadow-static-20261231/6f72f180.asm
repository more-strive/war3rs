0x6f72f180: push ebp
0x6f72f181: mov ebp, esp
0x6f72f183: push ebx
0x6f72f184: push esi
0x6f72f185: mov esi, ecx
0x6f72f187: mov edx, 0x6f965e58
0x6f72f18c: mov ecx, dword ptr [ebp + 8]
0x6f72f18f: push 0
0x6f72f191: push esi
0x6f72f192: push 0x6f743bf0
0x6f72f197: call 0x6f702d60
0x6f72f19c: mov ecx, dword ptr [esi + 0x820]
0x6f72f1a2: mov ebx, eax
0x6f72f1a4: test ecx, ecx
0x6f72f1a6: je 0x6f72f1b2
0x6f72f1a8: push ecx
0x6f72f1a9: mov dword ptr [esp], 0
0x6f72f1b0: call ecx
0x6f72f1b2: push dword ptr [ebp + 8]
0x6f72f1b5: mov ecx, esi
0x6f72f1b7: call 0x6f72f340
0x6f72f1bc: mov ecx, esi
0x6f72f1be: call 0x6f72abd0
0x6f72f1c3: mov dword ptr [esi + 0x938], 0
0x6f72f1cd: mov eax, ebx
0x6f72f1cf: pop esi
0x6f72f1d0: pop ebx
0x6f72f1d1: pop ebp
0x6f72f1d2: ret 4
-- 线性反汇编 29 条，入口 0x6f72f180
