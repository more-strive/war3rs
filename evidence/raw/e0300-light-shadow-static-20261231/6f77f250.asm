0x6f77f250: push ebp
0x6f77f251: mov ebp, esp
0x6f77f253: push ecx
0x6f77f254: push ebx
0x6f77f255: push esi
0x6f77f256: mov esi, dword ptr [ebp + 0xc]
0x6f77f259: lea eax, [ebp - 4]
0x6f77f25c: push edi
0x6f77f25d: add esi, 0x20
0x6f77f260: mov dword ptr [ebp - 4], 0
0x6f77f267: push esi
0x6f77f268: push eax
0x6f77f269: mov eax, dword ptr [ebp + 8]
0x6f77f26c: mov edi, edx
0x6f77f26e: add eax, 0x4c
0x6f77f271: mov ebx, ecx
0x6f77f273: push eax
0x6f77f274: push ebx
0x6f77f275: lea ecx, [edi + 0x134]
0x6f77f27b: call 0x6f77a940
0x6f77f280: xorps xmm0, xmm0
0x6f77f283: comiss xmm0, dword ptr [esi]
0x6f77f286: jbe 0x6f77f28e
0x6f77f288: mov dword ptr [esi], 0
0x6f77f28e: mov esi, dword ptr [ebp + 0xc]
0x6f77f291: lea eax, [ebp - 4]
0x6f77f294: add esi, 0x1c
0x6f77f297: mov dword ptr [ebp - 4], 0
0x6f77f29e: push esi
0x6f77f29f: push eax
0x6f77f2a0: mov eax, dword ptr [ebp + 8]
0x6f77f2a3: lea ecx, [edi + 0x16c]
0x6f77f2a9: add eax, 0x70
0x6f77f2ac: push eax
0x6f77f2ad: push ebx
0x6f77f2ae: call 0x6f77a940
0x6f77f2b3: xorps xmm0, xmm0
0x6f77f2b6: comiss xmm0, dword ptr [esi]
0x6f77f2b9: jbe 0x6f77f2c1
0x6f77f2bb: mov dword ptr [esi], 0
0x6f77f2c1: pop edi
0x6f77f2c2: pop esi
0x6f77f2c3: pop ebx
0x6f77f2c4: mov esp, ebp
0x6f77f2c6: pop ebp
-- 线性反汇编 45 条，入口 0x6f77f250
