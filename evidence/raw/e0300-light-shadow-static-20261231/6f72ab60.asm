0x6f72ab60: push esi
0x6f72ab61: mov esi, dword ptr [ecx + 0xb8]
0x6f72ab67: imul esi, dword ptr [ecx + 0xb4]
0x6f72ab6e: push edi
0x6f72ab6f: lea edi, [ecx + 0x238]
0x6f72ab75: shl esi, 4
0x6f72ab78: cmp esi, dword ptr [edi + 4]
0x6f72ab7b: jbe 0x6f72abae
0x6f72ab7d: cmp esi, dword ptr [edi]
0x6f72ab7f: jbe 0x6f72abae
0x6f72ab81: push ebx
0x6f72ab82: mov ebx, dword ptr [edi + 0xc]
0x6f72ab85: test ebx, ebx
0x6f72ab87: jne 0x6f72ab93
0x6f72ab89: push esi
0x6f72ab8a: mov ecx, edi
0x6f72ab8c: call 0x6f719c70
0x6f72ab91: mov ebx, eax
0x6f72ab93: xor edx, edx
0x6f72ab95: mov eax, esi
0x6f72ab97: div ebx
0x6f72ab99: mov ecx, esi
0x6f72ab9b: test edx, edx
0x6f72ab9d: je 0x6f72aba5
0x6f72ab9f: mov ecx, ebx
0x6f72aba1: sub ecx, edx
0x6f72aba3: add ecx, esi
0x6f72aba5: push ecx
0x6f72aba6: mov ecx, edi
0x6f72aba8: call 0x6f735860
0x6f72abad: pop ebx
0x6f72abae: push esi
0x6f72abaf: mov dword ptr [edi + 4], esi
0x6f72abb2: push 0
0x6f72abb4: push dword ptr [edi + 8]
0x6f72abb7: call 0x6f7716ba
0x6f72abbc: add esp, 0xc
0x6f72abbf: pop edi
0x6f72abc0: pop esi
0x6f72abc1: ret 
-- 线性反汇编 40 条，入口 0x6f72ab60
