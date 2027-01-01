0x6f73fc30: push ebp
0x6f73fc31: mov ebp, esp
0x6f73fc33: sub esp, 0x3c
0x6f73fc36: push ebx
0x6f73fc37: mov ebx, ecx
0x6f73fc39: xor ecx, ecx
0x6f73fc3b: push esi
0x6f73fc3c: mov dword ptr [ebp - 4], ebx
0x6f73fc3f: mov dword ptr [ebp - 0x14], ecx
0x6f73fc42: mov esi, dword ptr [ebx + 0xb4]
0x6f73fc48: mov eax, dword ptr [ebx + 0xb8]
0x6f73fc4e: shr esi, 2
0x6f73fc51: shr eax, 2
0x6f73fc54: mov dword ptr [ebp - 0x2c], esi
0x6f73fc57: dec eax
0x6f73fc58: dec esi
0x6f73fc59: mov dword ptr [ebp - 0x28], eax
0x6f73fc5c: mov dword ptr [ebp - 0x24], esi
0x6f73fc5f: cmp dword ptr [ebx + 0x9d0], ecx
0x6f73fc65: jbe 0x6f73fe22
0x6f73fc6b: lea edx, [ecx + 1]
0x6f73fc6e: push edi
0x6f73fc6f: nop 
0x6f73fc70: mov eax, dword ptr [ebx + 0x9d4]
0x6f73fc76: mov ecx, dword ptr [eax + ecx*4]
0x6f73fc79: mov dword ptr [ebp - 0x20], ecx
0x6f73fc7c: or byte ptr [ecx + 0x4e], 8
0x6f73fc80: movss xmm0, dword ptr [ebx + 0x9a0]
0x6f73fc88: movaps xmm1, xmm0
0x6f73fc8b: subss xmm1, dword ptr [ecx + 0x8c]
0x6f73fc93: movss dword ptr [ecx + 0x8c], xmm0
0x6f73fc9b: mulss xmm1, dword ptr [ebx + 0x9a8]
0x6f73fca3: cvttss2si edi, xmm1
0x6f73fca7: cmp edi, 0xff
0x6f73fcad: jle 0x6f73fcb6
0x6f73fcaf: mov edi, 0xff
0x6f73fcb4: jmp 0x6f73fcbb
0x6f73fcb6: test edi, edi
0x6f73fcb8: cmove edi, edx
0x6f73fcbb: mov eax, edi
0x6f73fcbd: xorps xmm0, xmm0
0x6f73fcc0: neg eax
0x6f73fcc2: mov dword ptr [ebp - 0x18], eax
0x6f73fcc5: lea eax, [ebp - 0x34]
0x6f73fcc8: push eax
0x6f73fcc9: lea eax, [ebp - 0x3c]
0x6f73fccc: push eax
0x6f73fccd: lea eax, [ebp - 0x30]
0x6f73fcd0: push eax
0x6f73fcd1: lea eax, [ebp - 0x38]
0x6f73fcd4: push eax
0x6f73fcd5: push ecx
0x6f73fcd6: mov ecx, ebx
0x6f73fcd8: movdqu xmmword ptr [ebp - 0x3c], xmm0
0x6f73fcdd: call 0x6f725030
0x6f73fce2: mov eax, dword ptr [ebx + 0xb4]
0x6f73fce8: mov edx, dword ptr [ebp - 0x3c]
0x6f73fceb: mov ecx, dword ptr [ebp - 4]
0x6f73fcee: mov ebx, dword ptr [ebx + 0x9b4]
0x6f73fcf4: mov esi, dword ptr [ebp - 0x34]
0x6f73fcf7: imul eax, edx
0x6f73fcfa: mov ecx, dword ptr [ecx + 0x9c4]
0x6f73fd00: add ebx, eax
0x6f73fd02: add ecx, eax
0x6f73fd04: mov dword ptr [ebp - 8], ebx
0x6f73fd07: mov dword ptr [ebp - 0xc], ecx
0x6f73fd0a: cmp edx, esi
0x6f73fd0c: jge 0x6f73fd77
0x6f73fd0e: sub esi, edx
0x6f73fd10: mov dword ptr [ebp - 0x10], esi
0x6f73fd13: mov eax, dword ptr [ebp - 0x38]
0x6f73fd16: cmp eax, dword ptr [ebp - 0x30]
0x6f73fd19: jge 0x6f73fd5e
0x6f73fd1b: mov esi, dword ptr [ebp - 0x30]
0x6f73fd1e: lea edx, [eax + ecx]
0x6f73fd21: mov eax, ebx
0x6f73fd23: sub eax, ecx
0x6f73fd25: sub esi, dword ptr [ebp - 0x38]
0x6f73fd28: mov dword ptr [ebp - 0x1c], eax
0x6f73fd2b: jmp 0x6f73fd30
0x6f73fd2d: lea ecx, [ecx]
0x6f73fd30: mov bl, byte ptr [edx]
0x6f73fd32: movzx ecx, byte ptr [eax + edx]
0x6f73fd36: movzx eax, bl
0x6f73fd39: sub ecx, eax
0x6f73fd3b: cmp ecx, edi
0x6f73fd3d: jle 0x6f73fd43
0x6f73fd3f: mov ecx, edi
0x6f73fd41: jmp 0x6f73fd4a
0x6f73fd43: cmp ecx, dword ptr [ebp - 0x18]
0x6f73fd46: cmovl ecx, dword ptr [ebp - 0x18]
0x6f73fd4a: mov eax, dword ptr [ebp - 0x1c]
0x6f73fd4d: add bl, cl
0x6f73fd4f: mov byte ptr [edx], bl
0x6f73fd51: inc edx
0x6f73fd52: dec esi
0x6f73fd53: jne 0x6f73fd30
0x6f73fd55: mov ecx, dword ptr [ebp - 0xc]
0x6f73fd58: mov ebx, dword ptr [ebp - 8]
0x6f73fd5b: mov esi, dword ptr [ebp - 0x10]
0x6f73fd5e: mov eax, dword ptr [ebp - 4]
0x6f73fd61: mov eax, dword ptr [eax + 0xb4]
0x6f73fd67: add ebx, eax
0x6f73fd69: add ecx, eax
0x6f73fd6b: mov dword ptr [ebp - 8], ebx
0x6f73fd6e: dec esi
0x6f73fd6f: mov dword ptr [ebp - 0xc], ecx
0x6f73fd72: mov dword ptr [ebp - 0x10], esi
0x6f73fd75: jne 0x6f73fd13
0x6f73fd77: mov eax, dword ptr [ebp - 0x20]
0x6f73fd7a: test byte ptr [eax + 0x4e], 8
0x6f73fd7e: je 0x6f73fe06
0x6f73fd84: mov ecx, dword ptr [eax + 0x34]
0x6f73fd87: mov eax, dword ptr [eax + 0x30]
0x6f73fd8a: mov edi, dword ptr [ebp - 0x24]
0x6f73fd8d: lea esi, [ecx - 1]
0x6f73fd90: inc ecx
0x6f73fd91: lea edx, [eax - 1]
0x6f73fd94: inc eax
0x6f73fd95: cmp eax, edi
0x6f73fd97: cmovl edi, eax
0x6f73fd9a: mov dword ptr [ebp - 0x10], edi
0x6f73fd9d: mov edi, dword ptr [ebp - 0x28]
0x6f73fda0: cmp ecx, edi
0x6f73fda2: cmovl edi, ecx
0x6f73fda5: xor ebx, ebx
0x6f73fda7: test edx, edx
0x6f73fda9: cmovg ebx, edx
0x6f73fdac: xor ecx, ecx
0x6f73fdae: test esi, esi
0x6f73fdb0: cmovg ecx, esi
0x6f73fdb3: mov esi, dword ptr [ebp - 0x2c]
0x6f73fdb6: mov eax, ecx
0x6f73fdb8: imul eax, esi
0x6f73fdbb: imul edx, eax, 0x94
0x6f73fdc1: mov eax, dword ptr [ebp - 4]
0x6f73fdc4: add edx, dword ptr [eax + 0x104]
0x6f73fdca: cmp ecx, edi
0x6f73fdcc: jg 0x6f73fe06
0x6f73fdce: sub edi, ecx
0x6f73fdd0: imul esi, esi, 0x94
0x6f73fdd6: mov ecx, dword ptr [ebp - 0x10]
0x6f73fdd9: inc edi
0x6f73fdda: lea ebx, [ebx]
0x6f73fde0: cmp ebx, ecx
0x6f73fde2: jg 0x6f73fe01
0x6f73fde4: imul eax, ebx, 0x94
0x6f73fdea: sub ecx, ebx
0x6f73fdec: add eax, 0x4e
0x6f73fdef: add eax, edx
0x6f73fdf1: inc ecx
0x6f73fdf2: or byte ptr [eax], 8
0x6f73fdf5: lea eax, [eax + 0x94]
0x6f73fdfb: dec ecx
0x6f73fdfc: jne 0x6f73fdf2
0x6f73fdfe: mov ecx, dword ptr [ebp - 0x10]
0x6f73fe01: add edx, esi
0x6f73fe03: dec edi
0x6f73fe04: jne 0x6f73fde0
0x6f73fe06: mov ecx, dword ptr [ebp - 0x14]
0x6f73fe09: mov edx, 1
0x6f73fe0e: mov ebx, dword ptr [ebp - 4]
0x6f73fe11: inc ecx
0x6f73fe12: mov dword ptr [ebp - 0x14], ecx
0x6f73fe15: cmp ecx, dword ptr [ebx + 0x9d0]
0x6f73fe1b: jb 0x6f73fc70
0x6f73fe21: pop edi
0x6f73fe22: pop esi
0x6f73fe23: pop ebx
0x6f73fe24: mov esp, ebp
0x6f73fe26: pop ebp
0x6f73fe27: ret 
-- 线性反汇编 172 条，入口 0x6f73fc30
