0x6f742470: push ebp
0x6f742471: mov ebp, esp
0x6f742473: sub esp, 0x10
0x6f742476: mov eax, dword ptr [ecx + 0xb4]
0x6f74247c: mov dword ptr [ebp - 4], eax
0x6f74247f: mov eax, dword ptr [ecx + 0xb8]
0x6f742485: mov dword ptr [ebp - 8], eax
0x6f742488: lea eax, [ebp - 0x10]
0x6f74248b: push eax
0x6f74248c: mov dword ptr [ebp - 0xc], 0
0x6f742493: mov dword ptr [ebp - 0x10], 0
0x6f74249a: call 0x6f742280
0x6f74249f: mov esp, ebp
0x6f7424a1: pop ebp
0x6f7424a2: ret 
-- 线性反汇编 15 条，入口 0x6f742470
