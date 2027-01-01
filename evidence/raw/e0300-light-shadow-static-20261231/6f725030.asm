0x6f725030: push ebp
0x6f725031: mov ebp, esp
0x6f725033: mov edx, dword ptr [ebp + 8]
0x6f725036: push esi
0x6f725037: mov esi, dword ptr [ebp + 0xc]
0x6f72503a: push edi
0x6f72503b: mov eax, dword ptr [edx + 0x30]
0x6f72503e: mov edi, ecx
0x6f725040: mov ecx, dword ptr [ebp + 0x18]
0x6f725043: shl eax, 2
0x6f725046: mov dword ptr [esi], eax
0x6f725048: mov eax, dword ptr [edx + 0x34]
0x6f72504b: mov edx, dword ptr [ebp + 0x14]
0x6f72504e: shl eax, 2
0x6f725051: mov dword ptr [edx], eax
0x6f725053: mov eax, dword ptr [esi]
0x6f725055: mov esi, dword ptr [ebp + 0x10]
0x6f725058: add eax, 4
0x6f72505b: mov dword ptr [esi], eax
0x6f72505d: mov eax, dword ptr [edx]
0x6f72505f: add eax, 4
0x6f725062: mov dword ptr [ecx], eax
0x6f725064: mov eax, dword ptr [edi + 0xb4]
0x6f72506a: cmp dword ptr [esi], eax
0x6f72506c: jle 0x6f725070
0x6f72506e: mov dword ptr [esi], eax
0x6f725070: mov eax, dword ptr [edi + 0xb8]
0x6f725076: pop edi
0x6f725077: pop esi
0x6f725078: cmp dword ptr [ecx], eax
0x6f72507a: jle 0x6f72507e
0x6f72507c: mov dword ptr [ecx], eax
0x6f72507e: pop ebp
0x6f72507f: ret 0x14
-- 线性反汇编 34 条，入口 0x6f725030
