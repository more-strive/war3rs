0x6f77a370: push ebp
0x6f77a371: mov ebp, esp
0x6f77a373: push esi
0x6f77a374: push dword ptr [ebp + 8]
0x6f77a377: mov esi, ecx
0x6f77a379: mov eax, edx
0x6f77a37b: shl eax, 4
0x6f77a37e: imul ecx, edx, 0x8c
0x6f77a384: add eax, dword ptr [esi + 8]
0x6f77a387: or dword ptr [esi + 0x54], 0x20
0x6f77a38b: push eax
0x6f77a38c: mov eax, dword ptr [esi + 0x44]
0x6f77a38f: add ecx, dword ptr [eax + 0x18]
0x6f77a392: push ecx
0x6f77a393: mov ecx, esi
0x6f77a395: call 0x6f77ba30
0x6f77a39a: pop esi
0x6f77a39b: pop ebp
0x6f77a39c: ret 4
-- 线性反汇编 19 条，入口 0x6f77a370
