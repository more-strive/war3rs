0x6f72f200: push ebp
0x6f72f201: mov ebp, esp
0x6f72f203: push -1
0x6f72f205: push 0x6f932da8
0x6f72f20a: mov eax, dword ptr fs:[0]
0x6f72f210: push eax
0x6f72f211: sub esp, 0x18
0x6f72f214: push ebx
0x6f72f215: push esi
0x6f72f216: push edi
0x6f72f217: mov eax, dword ptr [0x6fb6a774]
0x6f72f21c: xor eax, ebp
0x6f72f21e: push eax
0x6f72f21f: lea eax, [ebp - 0xc]
0x6f72f222: mov dword ptr fs:[0], eax
0x6f72f228: mov esi, dword ptr [ebp + 0xc]
0x6f72f22b: mov dword ptr [ebp - 0x24], 0
0x6f72f232: mov dword ptr [ebp - 0x20], 0
0x6f72f239: mov dword ptr [ebp - 0x1c], 0
0x6f72f240: mov dword ptr [esi], 0
0x6f72f246: mov dword ptr [esi + 4], 0
0x6f72f24d: mov dword ptr [esi + 8], 0
0x6f72f254: mov dword ptr [esi + 0xc], 0
0x6f72f25b: mov dword ptr [ebp - 0x18], 0
0x6f72f262: mov ecx, dword ptr [ebp + 8]
0x6f72f265: lea eax, [ebp - 0x24]
0x6f72f268: push eax
0x6f72f269: lea eax, [ebp - 0x14]
0x6f72f26c: mov dword ptr [ebp - 4], 0
0x6f72f273: push eax
0x6f72f274: lea edx, [ebp - 0x10]
0x6f72f277: call 0x6f6f0640
0x6f72f27c: test eax, eax
0x6f72f27e: je 0x6f72f314
0x6f72f284: mov eax, dword ptr [ebp - 0x10]
0x6f72f287: mov ebx, dword ptr [ebp - 0x20]
0x6f72f28a: mov dword ptr [esi], eax
0x6f72f28c: mov eax, dword ptr [ebp - 0x14]
0x6f72f28f: mov dword ptr [esi + 4], eax
0x6f72f292: cmp ebx, dword ptr [esi + 0x14]
0x6f72f295: jbe 0x6f72f2cd
0x6f72f297: cmp ebx, dword ptr [esi + 0x10]
0x6f72f29a: jbe 0x6f72f2cd
0x6f72f29c: mov eax, dword ptr [esi + 0x1c]
0x6f72f29f: mov dword ptr [ebp + 0xc], eax
0x6f72f2a2: test eax, eax
0x6f72f2a4: jne 0x6f72f2b2
0x6f72f2a6: push ebx
0x6f72f2a7: lea ecx, [esi + 0x10]
0x6f72f2aa: call 0x6f031430
0x6f72f2af: mov dword ptr [ebp + 0xc], eax
0x6f72f2b2: xor edx, edx
0x6f72f2b4: mov eax, ebx
0x6f72f2b6: div dword ptr [ebp + 0xc]
0x6f72f2b9: mov ecx, ebx
0x6f72f2bb: test edx, edx
0x6f72f2bd: je 0x6f72f2c4
0x6f72f2bf: sub ecx, edx
0x6f72f2c1: add ecx, dword ptr [ebp + 0xc]
0x6f72f2c4: push ecx
0x6f72f2c5: lea ecx, [esi + 0x10]
0x6f72f2c8: call 0x6f0355e0
0x6f72f2cd: mov dword ptr [esi + 0x14], ebx
0x6f72f2d0: xor ebx, ebx
0x6f72f2d2: cmp dword ptr [esi + 4], ebx
0x6f72f2d5: jle 0x6f72f314
0x6f72f2d7: xor edi, edi
0x6f72f2d9: cmp dword ptr [esi], edi
0x6f72f2db: jle 0x6f72f30e
0x6f72f2dd: lea ecx, [ecx]
0x6f72f2e0: mov eax, dword ptr [esi + 4]
0x6f72f2e3: mov ecx, dword ptr [ebp - 0x1c]
0x6f72f2e6: sub eax, ebx
0x6f72f2e8: dec eax
0x6f72f2e9: imul eax, dword ptr [esi]
0x6f72f2ec: add eax, edi
0x6f72f2ee: cmp byte ptr [ecx + eax*4 + 2], 0
0x6f72f2f3: jbe 0x6f72f2fb
0x6f72f2f5: mov dword ptr [esi + 8], edi
0x6f72f2f8: mov dword ptr [esi + 0xc], ebx
0x6f72f2fb: mov dl, 0x80
0x6f72f2fd: cmp dl, byte ptr [ecx + eax*4 + 3]
0x6f72f301: mov ecx, dword ptr [esi + 0x18]
0x6f72f304: sbb dl, dl
0x6f72f306: inc edi
0x6f72f307: mov byte ptr [eax + ecx], dl
0x6f72f30a: cmp edi, dword ptr [esi]
0x6f72f30c: jl 0x6f72f2e0
0x6f72f30e: inc ebx
0x6f72f30f: cmp ebx, dword ptr [esi + 4]
0x6f72f312: jl 0x6f72f2d7
0x6f72f314: mov eax, dword ptr [ebp - 0x1c]
0x6f72f317: test eax, eax
0x6f72f319: je 0x6f72f32a
0x6f72f31b: push 0
0x6f72f31d: push -2
0x6f72f31f: push 0x6fb7dfec
0x6f72f324: push eax
0x6f72f325: call 0x6f1205ce
0x6f72f32a: mov ecx, dword ptr [ebp - 0xc]
0x6f72f32d: mov dword ptr fs:[0], ecx
0x6f72f334: pop ecx
0x6f72f335: pop edi
0x6f72f336: pop esi
0x6f72f337: pop ebx
0x6f72f338: mov esp, ebp
0x6f72f33a: pop ebp
0x6f72f33b: ret 8
-- 线性反汇编 108 条，入口 0x6f72f200
