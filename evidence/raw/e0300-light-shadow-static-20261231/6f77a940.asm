0x6f77a940: push ebp
0x6f77a941: mov ebp, esp
0x6f77a943: push esi
0x6f77a944: mov esi, ecx
0x6f77a946: cmp dword ptr [esi + 4], 0
0x6f77a94a: jne 0x6f77a953
0x6f77a94c: xor eax, eax
0x6f77a94e: pop esi
0x6f77a94f: pop ebp
0x6f77a950: ret 0x10
0x6f77a953: push ebx
0x6f77a954: mov ebx, dword ptr [ebp + 0xc]
0x6f77a957: push edi
0x6f77a958: mov edi, dword ptr [ebp + 8]
0x6f77a95b: push edi
0x6f77a95c: push ebx
0x6f77a95d: call 0x6f789eb0
0x6f77a962: cmp eax, 1
0x6f77a965: ja 0x6f77a9a4
0x6f77a967: mov ecx, dword ptr [edi]
0x6f77a969: test byte ptr [ecx + 0x54], 1
0x6f77a96d: je 0x6f77a978
0x6f77a96f: pop edi
0x6f77a970: pop ebx
0x6f77a971: xor eax, eax
0x6f77a973: pop esi
0x6f77a974: pop ebp
0x6f77a975: ret 0x10
0x6f77a978: test eax, eax
0x6f77a97a: jne 0x6f77a992
0x6f77a97c: mov eax, dword ptr [ebp + 0x10]
0x6f77a97f: pop edi
0x6f77a980: pop ebx
0x6f77a981: pop esi
0x6f77a982: mov ecx, dword ptr [eax]
0x6f77a984: mov eax, dword ptr [ebp + 0x14]
0x6f77a987: mov dword ptr [eax], ecx
0x6f77a989: mov eax, 1
0x6f77a98e: pop ebp
0x6f77a98f: ret 0x10
0x6f77a992: push dword ptr [ebp + 0x14]
0x6f77a995: mov ecx, esi
0x6f77a997: push ebx
0x6f77a998: call 0x6f77aa80
0x6f77a99d: pop edi
0x6f77a99e: pop ebx
0x6f77a99f: pop esi
0x6f77a9a0: pop ebp
0x6f77a9a1: ret 0x10
0x6f77a9a4: mov eax, dword ptr [edi]
0x6f77a9a6: push dword ptr [ebp + 0x14]
0x6f77a9a9: movzx eax, byte ptr [eax + 0x58]
0x6f77a9ad: imul ecx, eax, 0x8c
0x6f77a9b3: mov eax, dword ptr [edi + 4]
0x6f77a9b6: add ecx, dword ptr [eax + 0x18]
0x6f77a9b9: mov eax, dword ptr [ecx + 4]
0x6f77a9bc: sub eax, dword ptr [ecx]
0x6f77a9be: mov ecx, esi
0x6f77a9c0: push eax
0x6f77a9c1: push ebx
0x6f77a9c2: call 0x6f77a720
0x6f77a9c7: pop edi
0x6f77a9c8: pop ebx
0x6f77a9c9: mov eax, 1
0x6f77a9ce: pop esi
0x6f77a9cf: pop ebp
-- 线性反汇编 66 条，入口 0x6f77a940
