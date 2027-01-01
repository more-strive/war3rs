0x6f77f1d0: push ebp
0x6f77f1d1: mov ebp, esp
0x6f77f1d3: sub esp, 0xc
0x6f77f1d6: cmp dword ptr [ecx + 4], 0
0x6f77f1da: jne 0x6f77f240
0x6f77f1dc: mov dword ptr [ecx + 0xc], 0
0x6f77f1e3: mov dword ptr [ecx + 0x10], 0xbf800000
0x6f77f1ea: mov dword ptr [ecx + 8], 0
0x6f77f1f1: mov eax, dword ptr [0x6fbee648]
0x6f77f1f6: push esi
0x6f77f1f7: lea esi, [ecx + 8]
0x6f77f1fa: mov ecx, 1
0x6f77f1ff: movdqu xmm0, xmmword ptr [eax]
0x6f77f203: movdqu xmmword ptr [eax + 0x30], xmm0
0x6f77f208: movdqu xmm0, xmmword ptr [eax + 0x10]
0x6f77f20d: movdqu xmmword ptr [eax + 0x40], xmm0
0x6f77f212: movdqu xmm0, xmmword ptr [eax + 0x20]
0x6f77f217: movdqu xmmword ptr [eax + 0x50], xmm0
0x6f77f21c: add dword ptr [0x6fbee648], 0x30
0x6f77f223: call 0x6f780200
0x6f77f228: push dword ptr [0x6fbee648]
0x6f77f22e: mov edx, esi
0x6f77f230: lea ecx, [ebp - 0xc]
0x6f77f233: call 0x6f1aaaf0
0x6f77f238: sub dword ptr [0x6fbee648], 0x30
0x6f77f23f: pop esi
0x6f77f240: mov esp, ebp
0x6f77f242: pop ebp
0x6f77f243: ret 
-- 线性反汇编 29 条，入口 0x6f77f1d0
