0x6f72a140: push ebp
0x6f72a141: mov ebp, esp
0x6f72a143: push ecx
0x6f72a144: push ebx
0x6f72a145: push esi
0x6f72a146: push edi
0x6f72a147: mov edi, ecx
0x6f72a149: lea ebx, [edi + 0x9ac]
0x6f72a14f: mov esi, dword ptr [edi + 0xb4]
0x6f72a155: imul esi, dword ptr [edi + 0xb8]
0x6f72a15c: cmp esi, dword ptr [ebx + 4]
0x6f72a15f: jbe 0x6f72a196
0x6f72a161: cmp esi, dword ptr [ebx]
0x6f72a163: jbe 0x6f72a196
0x6f72a165: mov eax, dword ptr [ebx + 0xc]
0x6f72a168: mov dword ptr [ebp - 4], eax
0x6f72a16b: test eax, eax
0x6f72a16d: jne 0x6f72a17a
0x6f72a16f: push esi
0x6f72a170: mov ecx, ebx
0x6f72a172: call 0x6f031430
0x6f72a177: mov dword ptr [ebp - 4], eax
0x6f72a17a: xor edx, edx
0x6f72a17c: mov eax, esi
0x6f72a17e: div dword ptr [ebp - 4]
0x6f72a181: mov ecx, esi
0x6f72a183: test edx, edx
0x6f72a185: je 0x6f72a18e
0x6f72a187: mov ecx, dword ptr [ebp - 4]
0x6f72a18a: sub ecx, edx
0x6f72a18c: add ecx, esi
0x6f72a18e: push ecx
0x6f72a18f: mov ecx, ebx
0x6f72a191: call 0x6f0355e0
0x6f72a196: mov dword ptr [ebx + 4], esi
0x6f72a199: lea ebx, [edi + 0x9bc]
0x6f72a19f: mov esi, dword ptr [edi + 0xb4]
0x6f72a1a5: imul esi, dword ptr [edi + 0xb8]
0x6f72a1ac: cmp esi, dword ptr [ebx + 4]
0x6f72a1af: jbe 0x6f72a1e6
0x6f72a1b1: cmp esi, dword ptr [ebx]
0x6f72a1b3: jbe 0x6f72a1e6
0x6f72a1b5: mov eax, dword ptr [ebx + 0xc]
0x6f72a1b8: mov dword ptr [ebp - 4], eax
0x6f72a1bb: test eax, eax
0x6f72a1bd: jne 0x6f72a1ca
0x6f72a1bf: push esi
0x6f72a1c0: mov ecx, ebx
0x6f72a1c2: call 0x6f031430
0x6f72a1c7: mov dword ptr [ebp - 4], eax
0x6f72a1ca: xor edx, edx
0x6f72a1cc: mov eax, esi
0x6f72a1ce: div dword ptr [ebp - 4]
0x6f72a1d1: mov ecx, esi
0x6f72a1d3: test edx, edx
0x6f72a1d5: je 0x6f72a1de
0x6f72a1d7: mov ecx, dword ptr [ebp - 4]
0x6f72a1da: sub ecx, edx
0x6f72a1dc: add ecx, esi
0x6f72a1de: push ecx
0x6f72a1df: mov ecx, ebx
0x6f72a1e1: call 0x6f0355e0
0x6f72a1e6: mov dword ptr [ebx + 4], esi
0x6f72a1e9: cmp dword ptr [0x6fbed448], 0
0x6f72a1f0: push dword ptr [edi + 0x9c0]
0x6f72a1f6: setne al
0x6f72a1f9: dec al
0x6f72a1fb: movzx esi, al
0x6f72a1fe: push esi
0x6f72a1ff: push dword ptr [edi + 0x9c4]
0x6f72a205: call 0x6f7716ba
0x6f72a20a: push dword ptr [edi + 0x9b0]
0x6f72a210: push esi
0x6f72a211: push dword ptr [edi + 0x9b4]
0x6f72a217: call 0x6f7716ba
0x6f72a21c: add esp, 0x18
0x6f72a21f: pop edi
0x6f72a220: pop esi
0x6f72a221: pop ebx
0x6f72a222: mov esp, ebp
0x6f72a224: pop ebp
0x6f72a225: ret 
-- 线性反汇编 82 条，入口 0x6f72a140
