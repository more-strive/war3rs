0x6f184c00: push ebp
0x6f184c01: mov ebp, esp
0x6f184c03: mov eax, dword ptr [ebp + 8]
0x6f184c06: movss xmm0, dword ptr [ecx + 0x1c]
0x6f184c0b: movss xmm1, dword ptr [eax]
0x6f184c0f: ucomiss xmm0, xmm1
0x6f184c12: lahf 
0x6f184c13: test ah, 0x44
0x6f184c16: jnp 0x6f184c21
0x6f184c18: or byte ptr [ecx + 0xd], 8
0x6f184c1c: movss dword ptr [ecx + 0x1c], xmm1
0x6f184c21: pop ebp
0x6f184c22: ret 4
-- 线性反汇编 13 条，入口 0x6f184c00
