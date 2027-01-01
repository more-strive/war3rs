0x6f726500: push ebp
0x6f726501: mov ebp, esp
0x6f726503: mov ecx, dword ptr [ebp + 8]
0x6f726506: mov eax, dword ptr [ebp + 0xc]
0x6f726509: movss xmm0, dword ptr [ecx + 0x38]
0x6f72650e: addss xmm0, dword ptr [0x6fbede94]
0x6f726516: movss dword ptr [eax], xmm0
0x6f72651a: movss xmm0, dword ptr [ecx + 0x3c]
0x6f72651f: addss xmm0, dword ptr [0x6fbede98]
0x6f726527: movss dword ptr [eax + 4], xmm0
0x6f72652c: movss xmm0, dword ptr [ecx + 0x44]
0x6f726531: addss xmm0, dword ptr [ecx + 0x40]
0x6f726536: mulss xmm0, dword ptr [0x6f950d88]
0x6f72653e: movss dword ptr [eax + 8], xmm0
0x6f726543: mov eax, dword ptr [ebp + 0x10]
0x6f726546: mov ecx, dword ptr [ecx + 0x48]
0x6f726549: mov dword ptr [eax], ecx
0x6f72654b: pop ebp
0x6f72654c: ret 0xc
-- 线性反汇编 19 条，入口 0x6f726500
