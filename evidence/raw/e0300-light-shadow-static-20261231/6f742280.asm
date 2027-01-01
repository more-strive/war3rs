0x6f742280: push ebp
0x6f742281: mov ebp, esp
0x6f742283: sub esp, 0x2c
0x6f742286: mov eax, dword ptr [ebp + 8]
0x6f742289: push ebx
0x6f74228a: push esi
0x6f74228b: push edi
0x6f74228c: movdqu xmm0, xmmword ptr [eax]
0x6f742290: mov ebx, ecx
0x6f742292: mov dword ptr [ebp - 4], ebx
0x6f742295: movd eax, xmm0
0x6f742299: movdqu xmmword ptr [ebp - 0x2c], xmm0
0x6f74229e: mov esi, dword ptr [ebp - 0x20]
0x6f7422a1: mov edi, dword ptr [ebp - 0x28]
0x6f7422a4: dec eax
0x6f7422a5: mov edx, dword ptr [ebx + 0xb4]
0x6f7422ab: inc esi
0x6f7422ac: mov dword ptr [ebp + 8], eax
0x6f7422af: mov eax, dword ptr [ebp - 0x24]
0x6f7422b2: inc eax
0x6f7422b3: mov dword ptr [ebp - 8], eax
0x6f7422b6: lea ecx, [edx*4]
0x6f7422bd: xor eax, eax
0x6f7422bf: mov dword ptr [ebp - 0x10], ecx
0x6f7422c2: dec edi
0x6f7422c3: mov dword ptr [ebp - 0x1c], eax
0x6f7422c6: cmovs edi, eax
0x6f7422c9: mov eax, dword ptr [ebp + 8]
0x6f7422cc: test eax, eax
0x6f7422ce: mov dword ptr [ebp - 0x18], edi
0x6f7422d1: cmovs eax, dword ptr [ebp - 0x1c]
0x6f7422d5: cmp esi, edx
0x6f7422d7: mov dword ptr [ebp + 8], eax
0x6f7422da: mov eax, dword ptr [ebx + 0xb8]
0x6f7422e0: cmovg esi, edx
0x6f7422e3: mov edx, dword ptr [ebp - 8]
0x6f7422e6: lea ebx, [edi*4 + 3]
0x6f7422ed: cmp edx, eax
0x6f7422ef: mov dword ptr [ebp - 0x14], esi
0x6f7422f2: cmovg edx, eax
0x6f7422f5: lea esi, [esi*4 - 3]
0x6f7422fc: mov eax, dword ptr [ebp + 8]
0x6f7422ff: mov dword ptr [ebp - 8], edx
0x6f742302: lea edi, [edx*4 - 3]
0x6f742309: lea eax, [eax*4 + 3]
0x6f742310: cmp eax, edi
0x6f742312: jge 0x6f74233e
0x6f742314: mov edx, eax
0x6f742316: imul edx, ecx
0x6f742319: mov ecx, dword ptr [ebp - 4]
0x6f74231c: add edx, dword ptr [ecx + 0x240]
0x6f742322: sub edi, eax
0x6f742324: mov ecx, dword ptr [ebp - 0x10]
0x6f742327: mov eax, ebx
0x6f742329: cmp ebx, esi
0x6f74232b: jge 0x6f742339
0x6f74232d: lea ecx, [ecx]
0x6f742330: and byte ptr [edx + eax], 0xef
0x6f742334: inc eax
0x6f742335: cmp eax, esi
0x6f742337: jl 0x6f742330
0x6f742339: add edx, ecx
0x6f74233b: dec edi
0x6f74233c: jne 0x6f742327
0x6f74233e: mov edx, dword ptr [ebp + 8]
0x6f742341: mov esi, dword ptr [ebp - 8]
0x6f742344: mov dword ptr [ebp - 0xc], edx
0x6f742347: cmp edx, esi
0x6f742349: jge 0x6f742422
0x6f74234f: mov eax, dword ptr [ebp - 0x14]
0x6f742352: mov ecx, dword ptr [ebp - 0x18]
0x6f742355: mov edi, ecx
0x6f742357: mov dword ptr [ebp - 0x1c], edi
0x6f74235a: cmp ecx, eax
0x6f74235c: jge 0x6f742416
0x6f742362: mov ebx, dword ptr [ebp - 4]
0x6f742365: mov eax, dword ptr [ebx + 0xb4]
0x6f74236b: inc eax
0x6f74236c: imul eax, edx
0x6f74236f: add eax, edi
0x6f742371: lea ecx, [eax*8]
0x6f742378: sub ecx, eax
0x6f74237a: mov eax, dword ptr [ebx + 0xe4]
0x6f742380: test byte ptr [eax + ecx*4 + 0xc], 0xc0
0x6f742385: je 0x6f742401
0x6f742387: mov eax, dword ptr [ebp + 8]
0x6f74238a: lea ecx, [edx*4]
0x6f742391: lea ebx, [edi*4]
0x6f742398: mov edx, 4
0x6f74239d: mov esi, edx
0x6f74239f: cmp dword ptr [ebp - 0xc], eax
0x6f7423a2: je 0x6f7423a8
0x6f7423a4: dec ecx
0x6f7423a5: lea esi, [edx + 1]
0x6f7423a8: cmp edi, dword ptr [ebp - 0x18]
0x6f7423ab: je 0x6f7423b3
0x6f7423ad: dec ebx
0x6f7423ae: mov edx, 5
0x6f7423b3: mov eax, dword ptr [ebp - 8]
0x6f7423b6: dec eax
0x6f7423b7: cmp dword ptr [ebp - 0xc], eax
0x6f7423ba: je 0x6f7423bd
0x6f7423bc: inc esi
0x6f7423bd: mov eax, dword ptr [ebp - 0x14]
0x6f7423c0: dec eax
0x6f7423c1: cmp edi, eax
0x6f7423c3: je 0x6f7423c6
0x6f7423c5: inc edx
0x6f7423c6: imul ecx, dword ptr [ebp - 0x10]
0x6f7423ca: mov eax, dword ptr [ebp - 4]
0x6f7423cd: add ecx, dword ptr [eax + 0x240]
0x6f7423d3: add ecx, ebx
0x6f7423d5: test esi, esi
0x6f7423d7: jle 0x6f7423fc
0x6f7423d9: mov edi, dword ptr [ebp - 0x10]
0x6f7423dc: lea esp, [esp]
0x6f7423e0: xor eax, eax
0x6f7423e2: test edx, edx
0x6f7423e4: jle 0x6f7423ef
0x6f7423e6: or byte ptr [ecx + eax], 0x10
0x6f7423ea: inc eax
0x6f7423eb: cmp eax, edx
0x6f7423ed: jl 0x6f7423e6
0x6f7423ef: add ecx, edi
0x6f7423f1: dec esi
0x6f7423f2: jne 0x6f7423e0
0x6f7423f4: mov edi, dword ptr [ebp - 0x1c]
0x6f7423f7: mov ebx, dword ptr [ebp - 4]
0x6f7423fa: jmp 0x6f7423fe
0x6f7423fc: mov ebx, eax
0x6f7423fe: mov edx, dword ptr [ebp - 0xc]
0x6f742401: mov eax, dword ptr [ebp - 0x14]
0x6f742404: inc edi
0x6f742405: mov dword ptr [ebp - 0x1c], edi
0x6f742408: cmp edi, eax
0x6f74240a: jl 0x6f742365
0x6f742410: mov ecx, dword ptr [ebp - 0x18]
0x6f742413: mov esi, dword ptr [ebp - 8]
0x6f742416: inc edx
0x6f742417: mov dword ptr [ebp - 0xc], edx
0x6f74241a: cmp edx, esi
0x6f74241c: jl 0x6f742355
0x6f742422: pop edi
0x6f742423: pop esi
0x6f742424: pop ebx
0x6f742425: mov esp, ebp
0x6f742427: pop ebp
0x6f742428: ret 4
-- 线性反汇编 148 条，入口 0x6f742280
