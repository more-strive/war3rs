0x6f73fe30: push ebp
0x6f73fe31: mov ebp, esp
0x6f73fe33: sub esp, 0x4c
0x6f73fe36: push ebx
0x6f73fe37: push esi
0x6f73fe38: mov esi, ecx
0x6f73fe3a: mov dword ptr [ebp - 0x24], 0
0x6f73fe41: mov dword ptr [ebp - 0x20], 0
0x6f73fe48: lea ebx, [esi + 0x248]
0x6f73fe4e: push edi
0x6f73fe4f: mov dword ptr [ebp - 0xc], esi
0x6f73fe52: mov eax, dword ptr [esi + 0xb8]
0x6f73fe58: shl eax, 2
0x6f73fe5b: mov dword ptr [ebp - 0x2c], eax
0x6f73fe5e: mov eax, dword ptr [esi + 0xb4]
0x6f73fe64: shl eax, 2
0x6f73fe67: mov dword ptr [ebp - 0x28], eax
0x6f73fe6a: xor eax, eax
0x6f73fe6c: movdqu xmm0, xmmword ptr [ebp - 0x2c]
0x6f73fe71: mov dword ptr [ebp - 0x14], eax
0x6f73fe74: movdqu xmmword ptr [ebx], xmm0
0x6f73fe78: movdqu xmmword ptr [esi + 0x258], xmm0
0x6f73fe80: cmp dword ptr [esi + 0x9d0], eax
0x6f73fe86: jbe 0x6f73ffbc
0x6f73fe8c: lea esp, [esp]
0x6f73fe90: lea ecx, [eax*4]
0x6f73fe97: xorps xmm0, xmm0
0x6f73fe9a: lea eax, [ebp - 0x24]
0x6f73fe9d: mov dword ptr [ebp - 0x10], ecx
0x6f73fea0: push eax
0x6f73fea1: lea eax, [ebp - 0x2c]
0x6f73fea4: push eax
0x6f73fea5: lea eax, [ebp - 0x20]
0x6f73fea8: push eax
0x6f73fea9: lea eax, [ebp - 0x28]
0x6f73feac: push eax
0x6f73fead: mov eax, dword ptr [esi + 0x9d4]
0x6f73feb3: movdqu xmmword ptr [ebp - 0x2c], xmm0
0x6f73feb8: push dword ptr [ecx + eax]
0x6f73febb: mov ecx, esi
0x6f73febd: call 0x6f725030
0x6f73fec2: mov eax, dword ptr [ebp - 0x2c]
0x6f73fec5: shl eax, 2
0x6f73fec8: mov dword ptr [ebp - 4], eax
0x6f73fecb: mov eax, dword ptr [ebp - 0x28]
0x6f73fece: shl eax, 2
0x6f73fed1: mov dword ptr [ebp - 8], eax
0x6f73fed4: mov eax, dword ptr [ebp - 0x24]
0x6f73fed7: lea edx, [eax*4]
0x6f73fede: mov eax, dword ptr [ebp - 0x20]
0x6f73fee1: mov edi, edx
0x6f73fee3: mov dword ptr [ebp - 0x1c], edx
0x6f73fee6: lea ecx, [eax*4]
0x6f73feed: mov eax, dword ptr [esi + 0x264]
0x6f73fef3: cmp eax, ecx
0x6f73fef5: mov dword ptr [ebp - 0x18], ecx
0x6f73fef8: mov ebx, ecx
0x6f73fefa: mov ecx, dword ptr [ebp - 4]
0x6f73fefd: cmovg ebx, eax
0x6f73ff00: mov eax, dword ptr [esi + 0x260]
0x6f73ff06: cmp eax, edx
0x6f73ff08: mov dword ptr [ebp - 0x30], ebx
0x6f73ff0b: mov edx, dword ptr [ebp - 8]
0x6f73ff0e: cmovg edi, eax
0x6f73ff11: mov eax, dword ptr [esi + 0x25c]
0x6f73ff17: cmp eax, edx
0x6f73ff19: mov dword ptr [ebp - 0x34], edi
0x6f73ff1c: cmovl edx, eax
0x6f73ff1f: mov eax, dword ptr [esi + 0x258]
0x6f73ff25: mov esi, dword ptr [ebp - 0xc]
0x6f73ff28: cmp eax, ecx
0x6f73ff2a: mov dword ptr [ebp - 0x38], edx
0x6f73ff2d: cmovl ecx, eax
0x6f73ff30: mov dword ptr [ebp - 0x3c], ecx
0x6f73ff33: movdqu xmm0, xmmword ptr [ebp - 0x3c]
0x6f73ff38: mov ecx, dword ptr [ebp - 0x10]
0x6f73ff3b: lea ebx, [esi + 0x248]
0x6f73ff41: movdqu xmmword ptr [esi + 0x258], xmm0
0x6f73ff49: mov eax, dword ptr [esi + 0x9d4]
0x6f73ff4f: mov eax, dword ptr [ecx + eax]
0x6f73ff52: mov al, byte ptr [eax + 0x4e]
0x6f73ff55: test al, 0xc
0x6f73ff57: je 0x6f73ffa9
0x6f73ff59: mov ecx, dword ptr [ebp - 0x18]
0x6f73ff5c: cmp dword ptr [ebx + 0xc], ecx
0x6f73ff5f: mov edx, dword ptr [ebp - 0x1c]
0x6f73ff62: cmovg ecx, dword ptr [ebx + 0xc]
0x6f73ff66: cmp dword ptr [ebx + 8], edx
0x6f73ff69: mov edi, dword ptr [ebp - 8]
0x6f73ff6c: cmovg edx, dword ptr [ebx + 8]
0x6f73ff70: cmp dword ptr [ebx + 4], edi
0x6f73ff73: mov esi, dword ptr [ebp - 4]
0x6f73ff76: cmovl edi, dword ptr [ebx + 4]
0x6f73ff7a: cmp dword ptr [ebx], esi
0x6f73ff7c: mov dword ptr [ebp - 0x40], ecx
0x6f73ff7f: cmovl esi, dword ptr [ebx]
0x6f73ff82: mov ecx, dword ptr [ebp - 0x10]
0x6f73ff85: mov eax, esi
0x6f73ff87: mov esi, dword ptr [ebp - 0xc]
0x6f73ff8a: mov dword ptr [ebp - 0x4c], eax
0x6f73ff8d: mov dword ptr [ebp - 0x48], edi
0x6f73ff90: mov dword ptr [ebp - 0x44], edx
0x6f73ff93: movdqu xmm0, xmmword ptr [ebp - 0x4c]
0x6f73ff98: movdqu xmmword ptr [ebx], xmm0
0x6f73ff9c: mov eax, dword ptr [esi + 0x9d4]
0x6f73ffa2: mov eax, dword ptr [ecx + eax]
0x6f73ffa5: and byte ptr [eax + 0x4e], 0xfb
0x6f73ffa9: mov eax, dword ptr [ebp - 0x14]
0x6f73ffac: inc eax
0x6f73ffad: mov dword ptr [ebp - 0x14], eax
0x6f73ffb0: cmp eax, dword ptr [esi + 0x9d0]
0x6f73ffb6: jb 0x6f73fe90
0x6f73ffbc: mov eax, dword ptr [esi + 0x264]
0x6f73ffc2: mov edi, dword ptr [esi + 0x260]
0x6f73ffc8: sub eax, dword ptr [esi + 0x25c]
0x6f73ffce: sub edi, dword ptr [esi + 0x258]
0x6f73ffd4: test eax, eax
0x6f73ffd6: jle 0x6f74009e
0x6f73ffdc: test edi, edi
0x6f73ffde: jle 0x6f74009e
0x6f73ffe4: imul edi, eax
0x6f73ffe7: lea ecx, [esi + 0x268]
0x6f73ffed: cmp edi, dword ptr [ecx + 4]
0x6f73fff0: jbe 0x6f740031
0x6f73fff2: cmp edi, dword ptr [ecx]
0x6f73fff4: jbe 0x6f740031
0x6f73fff6: mov eax, dword ptr [ecx + 0xc]
0x6f73fff9: mov dword ptr [ebp - 4], eax
0x6f73fffc: test eax, eax
0x6f73fffe: jne 0x6f74000f
0x6f740000: push edi
0x6f740001: call 0x6f031430
0x6f740006: mov dword ptr [ebp - 4], eax
0x6f740009: lea ecx, [esi + 0x268]
0x6f74000f: xor edx, edx
0x6f740011: mov eax, edi
0x6f740013: div dword ptr [ebp - 4]
0x6f740016: test edx, edx
0x6f740018: je 0x6f740023
0x6f74001a: mov eax, dword ptr [ebp - 4]
0x6f74001d: sub eax, edx
0x6f74001f: add eax, edi
0x6f740021: jmp 0x6f740025
0x6f740023: mov eax, edi
0x6f740025: push eax
0x6f740026: call 0x6f0355e0
0x6f74002b: lea ecx, [esi + 0x268]
0x6f740031: mov dword ptr [ecx + 4], edi
0x6f740034: lea ecx, [esi + 0x278]
0x6f74003a: cmp edi, dword ptr [ecx + 4]
0x6f74003d: jbe 0x6f74007e
0x6f74003f: cmp edi, dword ptr [ecx]
0x6f740041: jbe 0x6f74007e
0x6f740043: mov eax, dword ptr [ecx + 0xc]
0x6f740046: mov dword ptr [ebp - 4], eax
0x6f740049: test eax, eax
0x6f74004b: jne 0x6f74005c
0x6f74004d: push edi
0x6f74004e: call 0x6f031430
0x6f740053: mov dword ptr [ebp - 4], eax
0x6f740056: lea ecx, [esi + 0x278]
0x6f74005c: xor edx, edx
0x6f74005e: mov eax, edi
0x6f740060: div dword ptr [ebp - 4]
0x6f740063: test edx, edx
0x6f740065: je 0x6f740070
0x6f740067: mov eax, dword ptr [ebp - 4]
0x6f74006a: sub eax, edx
0x6f74006c: add eax, edi
0x6f74006e: jmp 0x6f740072
0x6f740070: mov eax, edi
0x6f740072: push eax
0x6f740073: call 0x6f0355e0
0x6f740078: lea ecx, [esi + 0x278]
0x6f74007e: mov dword ptr [ecx + 4], edi
0x6f740081: mov ecx, esi
0x6f740083: call 0x6f740500
0x6f740088: mov ecx, esi
0x6f74008a: call 0x6f71e670
0x6f74008f: mov ecx, esi
0x6f740091: call 0x6f715ae0
0x6f740096: push ebx
0x6f740097: mov ecx, esi
0x6f740099: call 0x6f742500
0x6f74009e: pop edi
0x6f74009f: pop esi
0x6f7400a0: pop ebx
0x6f7400a1: mov esp, ebp
0x6f7400a3: pop ebp
0x6f7400a4: ret 
-- 线性反汇编 190 条，入口 0x6f73fe30
