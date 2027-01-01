0x6f713920: push ebp
0x6f713921: mov ebp, esp
0x6f713923: sub esp, 0x40
0x6f713926: push ebx
0x6f713927: mov ebx, dword ptr [ebp + 8]
0x6f71392a: mov dword ptr [ebp - 0x18], ecx
0x6f71392d: mov eax, dword ptr [ebx]
0x6f71392f: test eax, eax
0x6f713931: je 0x6f713b18
0x6f713937: push edi
0x6f713938: mov edi, dword ptr [ebx + 4]
0x6f71393b: test edi, edi
0x6f71393d: je 0x6f713b17
0x6f713943: movss xmm2, dword ptr [ecx + 0xc8]
0x6f71394b: mov eax, dword ptr [ebp + 0xc]
0x6f71394e: push esi
0x6f71394f: mov esi, dword ptr [ecx + 0xb4]
0x6f713955: shl esi, 2
0x6f713958: movss xmm1, dword ptr [eax]
0x6f71395c: subss xmm1, xmm2
0x6f713960: mov edx, dword ptr [ecx + 0xb8]
0x6f713966: shl edx, 2
0x6f713969: movd xmm0, esi
0x6f71396d: cvtdq2ps xmm0, xmm0
0x6f713970: mov dword ptr [ebp - 8], esi
0x6f713973: mov dword ptr [ebp - 4], edx
0x6f713976: mulss xmm1, xmm0
0x6f71397a: movss xmm0, dword ptr [ecx + 0xd0]
0x6f713982: subss xmm0, xmm2
0x6f713986: movss xmm2, dword ptr [eax + 4]
0x6f71398b: mov eax, dword ptr [ebx]
0x6f71398d: divss xmm1, xmm0
0x6f713991: movd xmm0, edx
0x6f713995: cvttss2si esi, xmm1
0x6f713999: movss xmm1, dword ptr [ecx + 0xc4]
0x6f7139a1: cvtdq2ps xmm0, xmm0
0x6f7139a4: sub esi, dword ptr [ebx + 8]
0x6f7139a7: add eax, esi
0x6f7139a9: subss xmm2, xmm1
0x6f7139ad: mulss xmm2, xmm0
0x6f7139b1: movss xmm0, dword ptr [ecx + 0xcc]
0x6f7139b9: subss xmm0, xmm1
0x6f7139bd: divss xmm2, xmm0
0x6f7139c1: cvttss2si edx, xmm2
0x6f7139c5: sub edx, dword ptr [ebx + 0xc]
0x6f7139c8: lea ecx, [edi + edx]
0x6f7139cb: mov edi, dword ptr [ebp - 8]
0x6f7139ce: cmp eax, edi
0x6f7139d0: cmovl edi, eax
0x6f7139d3: mov eax, dword ptr [ebp - 4]
0x6f7139d6: cmp ecx, eax
0x6f7139d8: mov dword ptr [ebp - 0x10], edi
0x6f7139db: cmovl eax, ecx
0x6f7139de: xor edi, edi
0x6f7139e0: test esi, esi
0x6f7139e2: mov dword ptr [ebp - 4], eax
0x6f7139e5: mov dword ptr [ebp - 0x28], eax
0x6f7139e8: cmovg edi, esi
0x6f7139eb: mov eax, dword ptr [ebp - 0x10]
0x6f7139ee: xor ecx, ecx
0x6f7139f0: mov dword ptr [ebp - 0x2c], edi
0x6f7139f3: test edx, edx
0x6f7139f5: mov dword ptr [ebp - 0x24], eax
0x6f7139f8: mov dword ptr [ebp - 0x14], edi
0x6f7139fb: cmovg ecx, edx
0x6f7139fe: dec edx
0x6f7139ff: mov dword ptr [ebp - 0x30], ecx
0x6f713a02: mov ecx, dword ptr [ebx + 4]
0x6f713a05: sub ecx, dword ptr [ebp - 0x30]
0x6f713a08: add edx, ecx
0x6f713a0a: imul edx, dword ptr [ebx]
0x6f713a0d: movdqu xmm0, xmmword ptr [ebp - 0x30]
0x6f713a12: movdqu xmmword ptr [ebp - 0x40], xmm0
0x6f713a17: sub edx, esi
0x6f713a19: mov esi, dword ptr [ebp - 0x30]
0x6f713a1c: imul esi, dword ptr [ebp - 8]
0x6f713a20: cmp dword ptr [ebp + 0x10], 0
0x6f713a24: mov dword ptr [ebp + 0xc], edx
0x6f713a27: setne cl
0x6f713a2a: mov dword ptr [ebp - 0xc], esi
0x6f713a2d: lea ecx, [ecx*2 - 1]
0x6f713a34: mov dword ptr [ebp - 0x1c], ecx
0x6f713a37: mov ecx, dword ptr [ebp + 0x10]
0x6f713a3a: neg ecx
0x6f713a3c: sbb cl, cl
0x6f713a3e: mov dword ptr [ebp + 0x10], ecx
0x6f713a41: mov ecx, dword ptr [ebp - 4]
0x6f713a44: cmp dword ptr [ebp - 0x30], ecx
0x6f713a47: jge 0x6f713b0a
0x6f713a4d: sub ecx, dword ptr [ebp - 0x30]
0x6f713a50: mov dword ptr [ebp - 4], ecx
0x6f713a53: mov dword ptr [ebp - 0x20], 0xf0
0x6f713a5a: lea ebx, [ebx]
0x6f713a60: cmp dword ptr [ebp - 0x14], eax
0x6f713a63: jge 0x6f713af2
0x6f713a69: lea esp, [esp]
0x6f713a70: mov eax, dword ptr [ebx + 0x18]
0x6f713a73: lea ecx, [edi + edx]
0x6f713a76: cmp byte ptr [ecx + eax], 0
0x6f713a7a: je 0x6f713ae4
0x6f713a7c: mov eax, dword ptr [ebp - 0x18]
0x6f713a7f: mov esi, dword ptr [eax + 0x240]
0x6f713a85: mov eax, dword ptr [ebp + 0x10]
0x6f713a88: add esi, edi
0x6f713a8a: add esi, dword ptr [ebp - 0xc]
0x6f713a8d: movsx eax, al
0x6f713a90: mov dl, byte ptr [esi]
0x6f713a92: shr dl, 1
0x6f713a94: and dl, 7
0x6f713a97: movzx ecx, dl
0x6f713a9a: cmp ecx, eax
0x6f713a9c: je 0x6f713ae1
0x6f713a9e: add dl, byte ptr [ebp - 0x1c]
0x6f713aa1: cmp dl, 7
0x6f713aa4: ja 0x6f713ae1
0x6f713aa6: add dl, dl
0x6f713aa8: xor ecx, ecx
0x6f713aaa: xor dl, byte ptr [esi]
0x6f713aac: and dl, 0xe
0x6f713aaf: xor byte ptr [esi], dl
0x6f713ab1: mov dl, byte ptr [esi]
0x6f713ab3: mov bl, dl
0x6f713ab5: mov al, dl
0x6f713ab7: shr bl, 1
0x6f713ab9: and al, 1
0x6f713abb: and bl, 7
0x6f713abe: add bl, al
0x6f713ac0: je 0x6f713ad5
0x6f713ac2: movzx ecx, bl
0x6f713ac5: add ecx, 2
0x6f713ac8: shl ecx, 5
0x6f713acb: cmp ecx, 0xf0
0x6f713ad1: cmova ecx, dword ptr [ebp - 0x20]
0x6f713ad5: mov ebx, dword ptr [ebp + 8]
0x6f713ad8: xor dl, cl
0x6f713ada: and dl, 0x1f
0x6f713add: xor dl, cl
0x6f713adf: mov byte ptr [esi], dl
0x6f713ae1: mov edx, dword ptr [ebp + 0xc]
0x6f713ae4: mov eax, dword ptr [ebp - 0x10]
0x6f713ae7: inc edi
0x6f713ae8: cmp edi, eax
0x6f713aea: jl 0x6f713a70
0x6f713aec: mov esi, dword ptr [ebp - 0xc]
0x6f713aef: mov ecx, dword ptr [ebp - 4]
0x6f713af2: sub edx, dword ptr [ebx]
0x6f713af4: add esi, dword ptr [ebp - 8]
0x6f713af7: dec ecx
0x6f713af8: mov edi, dword ptr [ebp - 0x14]
0x6f713afb: mov dword ptr [ebp + 0xc], edx
0x6f713afe: mov dword ptr [ebp - 0xc], esi
0x6f713b01: mov dword ptr [ebp - 4], ecx
0x6f713b04: jne 0x6f713a60
0x6f713b0a: mov ecx, dword ptr [ebp - 0x18]
0x6f713b0d: lea eax, [ebp - 0x40]
0x6f713b10: push eax
0x6f713b11: call 0x6f72fa40
0x6f713b16: pop esi
0x6f713b17: pop edi
0x6f713b18: pop ebx
0x6f713b19: mov esp, ebp
0x6f713b1b: pop ebp
0x6f713b1c: ret 0xc
-- 线性反汇编 163 条，入口 0x6f713920
