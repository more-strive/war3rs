0x6f7400f0: push ebp
0x6f7400f1: mov ebp, esp
0x6f7400f3: sub esp, 0x74
0x6f7400f6: mov eax, dword ptr [0x6fb6a774]
0x6f7400fb: xor eax, ebp
0x6f7400fd: mov dword ptr [ebp - 4], eax
0x6f740100: movdqa xmm0, xmmword ptr [0x6fa59570]
0x6f740108: mov eax, ecx
0x6f74010a: push ebx
0x6f74010b: lea ebx, [eax + 0x9cc]
0x6f740111: mov dword ptr [ebp - 0x44], eax
0x6f740114: mov dword ptr [ebx + 4], 0
0x6f74011b: mov ecx, dword ptr [eax + 0x110]
0x6f740121: mov dword ptr [ebp - 0x48], ebx
0x6f740124: mov dword ptr [ebp - 0x38], ecx
0x6f740127: push esi
0x6f740128: push edi
0x6f740129: movdqu xmmword ptr [ebp - 0x58], xmm0
0x6f74012e: test ecx, ecx
0x6f740130: je 0x6f740181
0x6f740132: mov ebx, dword ptr [eax + 0x114]
0x6f740138: mov eax, dword ptr [ebx]
0x6f74013a: lea ebx, [ebx + 4]
0x6f74013d: mov edi, dword ptr [eax + 0x30]
0x6f740140: mov esi, edi
0x6f740142: cmp dword ptr [ebp - 0x4c], edi
0x6f740145: mov edx, dword ptr [eax + 0x34]
0x6f740148: mov ecx, edx
0x6f74014a: cmovg esi, dword ptr [ebp - 0x4c]
0x6f74014e: cmp dword ptr [ebp - 0x50], edx
0x6f740151: mov dword ptr [ebp - 0x68], esi
0x6f740154: cmovg ecx, dword ptr [ebp - 0x50]
0x6f740158: cmp dword ptr [ebp - 0x54], edi
0x6f74015b: mov dword ptr [ebp - 0x6c], ecx
0x6f74015e: cmovl edi, dword ptr [ebp - 0x54]
0x6f740162: cmp dword ptr [ebp - 0x58], edx
0x6f740165: mov dword ptr [ebp - 0x70], edi
0x6f740168: cmovl edx, dword ptr [ebp - 0x58]
0x6f74016c: dec dword ptr [ebp - 0x38]
0x6f74016f: mov dword ptr [ebp - 0x74], edx
0x6f740172: movdqu xmm0, xmmword ptr [ebp - 0x74]
0x6f740177: movdqu xmmword ptr [ebp - 0x58], xmm0
0x6f74017c: jne 0x6f740138
0x6f74017e: mov eax, dword ptr [ebp - 0x44]
0x6f740181: mov ebx, dword ptr [eax + 0xb4]
0x6f740187: mov edi, dword ptr [ebp - 0x58]
0x6f74018a: mov ecx, dword ptr [ebp - 0x4c]
0x6f74018d: dec edi
0x6f74018e: mov esi, dword ptr [ebp - 0x54]
0x6f740191: inc ecx
0x6f740192: mov edx, dword ptr [ebp - 0x50]
0x6f740195: dec esi
0x6f740196: shr ebx, 2
0x6f740199: inc edx
0x6f74019a: mov dword ptr [ebp - 0x38], ebx
0x6f74019d: mov ebx, dword ptr [eax + 0xb8]
0x6f7401a3: mov eax, dword ptr [ebp - 0x38]
0x6f7401a6: shr ebx, 2
0x6f7401a9: dec ebx
0x6f7401aa: mov dword ptr [ebp - 0x3c], edi
0x6f7401ad: lea edi, [eax - 1]
0x6f7401b0: cmp ecx, edi
0x6f7401b2: cmovl edi, ecx
0x6f7401b5: cmp edx, ebx
0x6f7401b7: mov dword ptr [ebp - 0x5c], edi
0x6f7401ba: mov edi, dword ptr [ebp - 0x3c]
0x6f7401bd: cmovl ebx, edx
0x6f7401c0: xor ecx, ecx
0x6f7401c2: mov dword ptr [ebp - 0x40], ebx
0x6f7401c5: test esi, esi
0x6f7401c7: mov edx, ebx
0x6f7401c9: mov ebx, dword ptr [ebp - 0x48]
0x6f7401cc: cmovg ecx, esi
0x6f7401cf: mov dword ptr [ebp - 0x60], ecx
0x6f7401d2: xor ecx, ecx
0x6f7401d4: test edi, edi
0x6f7401d6: cmovg ecx, edi
0x6f7401d9: cmp ecx, edx
0x6f7401db: jg 0x6f7402cc
0x6f7401e1: mov esi, dword ptr [ebp - 0x60]
0x6f7401e4: sub edx, ecx
0x6f7401e6: imul eax, eax, 0x94
0x6f7401ec: mov dword ptr [ebp - 0x48], eax
0x6f7401ef: mov eax, ecx
0x6f7401f1: imul eax, dword ptr [ebp - 0x38]
0x6f7401f5: mov ecx, dword ptr [ebp - 0x5c]
0x6f7401f8: mov edi, dword ptr [ebp - 0x48]
0x6f7401fb: add eax, esi
0x6f7401fd: imul eax, eax, 0x94
0x6f740203: inc edx
0x6f740204: mov dword ptr [ebp - 0x40], edx
0x6f740207: mov dword ptr [ebp - 0x3c], eax
0x6f74020a: lea ebx, [ebx]
0x6f740210: cmp esi, ecx
0x6f740212: jg 0x6f7402bd
0x6f740218: sub ecx, esi
0x6f74021a: mov edx, eax
0x6f74021c: inc ecx
0x6f74021d: mov dword ptr [ebp - 0x38], edx
0x6f740220: mov dword ptr [ebp - 0x64], ecx
0x6f740223: mov eax, dword ptr [ebp - 0x44]
0x6f740226: mov esi, dword ptr [ebx + 4]
0x6f740229: inc esi
0x6f74022a: mov edi, dword ptr [eax + 0x104]
0x6f740230: add edi, edx
0x6f740232: cmp esi, dword ptr [ebx]
0x6f740234: jbe 0x6f740288
0x6f740236: mov ecx, dword ptr [ebx + 0xc]
0x6f740239: test ecx, ecx
0x6f74023b: jne 0x6f740272
0x6f74023d: mov ecx, esi
0x6f74023f: cmp esi, 0x40
0x6f740242: jae 0x6f740266
0x6f740244: lea eax, [esi - 1]
0x6f740247: and eax, esi
0x6f740249: je 0x6f740259
0x6f74024b: jmp 0x6f740250
0x6f74024d: lea ecx, [ecx]
0x6f740250: mov ecx, eax
0x6f740252: lea eax, [ecx - 1]
0x6f740255: and eax, ecx
0x6f740257: jne 0x6f740250
0x6f740259: cmp ecx, 1
0x6f74025c: mov eax, 1
0x6f740261: cmovb ecx, eax
0x6f740264: jmp 0x6f740272
0x6f740266: mov dword ptr [ebx + 0xc], 0x40
0x6f74026d: mov ecx, 0x40
0x6f740272: xor edx, edx
0x6f740274: mov eax, esi
0x6f740276: div ecx
0x6f740278: test edx, edx
0x6f74027a: je 0x6f740280
0x6f74027c: sub ecx, edx
0x6f74027e: add esi, ecx
0x6f740280: push esi
0x6f740281: mov ecx, ebx
0x6f740283: call 0x6f733af0
0x6f740288: mov ecx, dword ptr [ebx + 4]
0x6f74028b: mov eax, dword ptr [ebx + 8]
0x6f74028e: lea edx, [eax + ecx*4]
0x6f740291: lea eax, [ecx + 1]
0x6f740294: mov dword ptr [ebx + 4], eax
0x6f740297: mov dword ptr [edx], edi
0x6f740299: mov edx, dword ptr [ebp - 0x38]
0x6f74029c: add edx, 0x94
0x6f7402a2: dec dword ptr [ebp - 0x64]
0x6f7402a5: mov dword ptr [ebp - 0x38], edx
0x6f7402a8: jne 0x6f740223
0x6f7402ae: mov edx, dword ptr [ebp - 0x40]
0x6f7402b1: mov eax, dword ptr [ebp - 0x3c]
0x6f7402b4: mov esi, dword ptr [ebp - 0x60]
0x6f7402b7: mov ecx, dword ptr [ebp - 0x5c]
0x6f7402ba: mov edi, dword ptr [ebp - 0x48]
0x6f7402bd: add eax, edi
0x6f7402bf: dec edx
0x6f7402c0: mov dword ptr [ebp - 0x3c], eax
0x6f7402c3: mov dword ptr [ebp - 0x40], edx
0x6f7402c6: jne 0x6f740210
0x6f7402cc: mov edi, dword ptr [ebp - 0x44]
0x6f7402cf: mov eax, dword ptr [edi + 0x99c]
0x6f7402d5: test eax, eax
0x6f7402d7: je 0x6f7402df
0x6f7402d9: movzx eax, word ptr [eax + 0x3c]
0x6f7402dd: jmp 0x6f7402e1
0x6f7402df: xor eax, eax
0x6f7402e1: xor ecx, ecx
0x6f7402e3: mov dword ptr [ebp - 0x38], eax
0x6f7402e6: mov dword ptr [ebp - 0x48], ecx
0x6f7402e9: cmp dword ptr [edi + 0x9d0], ecx
0x6f7402ef: jbe 0x6f7404eb
0x6f7402f5: jmp 0x6f740300
0x6f7402f7: lea esp, [esp]
0x6f7402fe: mov edi, edi
0x6f740300: mov eax, dword ptr [edi + 0x9d4]
0x6f740306: mov eax, dword ptr [eax + ecx*4]
0x6f740309: mov dword ptr [ebp - 0x60], eax
0x6f74030c: test byte ptr [eax + 0x4c], 8
0x6f740310: je 0x6f7404db
0x6f740316: lea ecx, [ebp - 0x50]
0x6f740319: xorps xmm0, xmm0
0x6f74031c: push ecx
0x6f74031d: lea ecx, [ebp - 0x58]
0x6f740320: push ecx
0x6f740321: lea ecx, [ebp - 0x4c]
0x6f740324: push ecx
0x6f740325: lea ecx, [ebp - 0x54]
0x6f740328: push ecx
0x6f740329: push eax
0x6f74032a: mov ecx, edi
0x6f74032c: movdqu xmmword ptr [ebp - 0x58], xmm0
0x6f740331: call 0x6f725030
0x6f740336: mov ebx, dword ptr [edi + 0xb4]
0x6f74033c: mov esi, dword ptr [ebp - 0x58]
0x6f74033f: imul ebx, esi
0x6f740342: mov dword ptr [ebp - 0x40], esi
0x6f740345: add ebx, dword ptr [edi + 0x9b4]
0x6f74034b: cmp dword ptr [edi + 0x99c], 0
0x6f740352: je 0x6f74047d
0x6f740358: mov ecx, edi
0x6f74035a: call 0x6f742ac0
0x6f74035f: test eax, eax
0x6f740361: je 0x6f74047d
0x6f740367: cmp esi, dword ptr [ebp - 0x50]
0x6f74036a: jge 0x6f7404cc
0x6f740370: mov eax, dword ptr [ebp - 0x4c]
0x6f740373: mov ecx, dword ptr [ebp - 0x54]
0x6f740376: mov edi, ecx
0x6f740378: cmp ecx, eax
0x6f74037a: jge 0x6f740465
0x6f740380: mov eax, dword ptr [ebp - 0x44]
0x6f740383: mov edx, edi
0x6f740385: movdqa xmm0, xmmword ptr [0x6f966180]
0x6f74038d: movdqu xmmword ptr [ebp - 0x34], xmm0
0x6f740392: mov ecx, dword ptr [eax + 0x99c]
0x6f740398: movdqa xmm0, xmmword ptr [0x6f966170]
0x6f7403a0: movdqu xmmword ptr [ebp - 0x24], xmm0
0x6f7403a5: mov eax, dword ptr [ecx + 0x60]
0x6f7403a8: dec eax
0x6f7403a9: movdqa xmm0, xmmword ptr [0x6f966160]
0x6f7403b1: cmp eax, edi
0x6f7403b3: movdqu xmmword ptr [ebp - 0x14], xmm0
0x6f7403b8: cmovb edx, eax
0x6f7403bb: mov eax, dword ptr [ecx + 0x6c]
0x6f7403be: mov ecx, dword ptr [ecx + 0x68]
0x6f7403c1: dec eax
0x6f7403c2: cmp eax, dword ptr [ebp - 0x40]
0x6f7403c5: cmovb esi, eax
0x6f7403c8: xor eax, eax
0x6f7403ca: test esi, esi
0x6f7403cc: cmovs esi, eax
0x6f7403cf: shl esi, cl
0x6f7403d1: test edx, edx
0x6f7403d3: mov ecx, dword ptr [ebp - 0x44]
0x6f7403d6: cmovs edx, eax
0x6f7403d9: add esi, edx
0x6f7403db: lea edx, [ebp - 0x34]
0x6f7403de: mov eax, dword ptr [ecx + 0x99c]
0x6f7403e4: mov ecx, dword ptr [eax + 0x14]
0x6f7403e7: mov eax, dword ptr [eax + 0x10]
0x6f7403ea: lea eax, [eax + ecx*2]
0x6f7403ed: mov ecx, 0xf000
0x6f7403f2: lea eax, [eax + eax*2]
0x6f7403f5: lea edx, [edx + eax*4]
0x6f7403f8: lea eax, [esi + esi]
0x6f7403fb: mov dword ptr [ebp - 0x5c], edx
0x6f7403fe: mov dword ptr [ebp - 0x3c], eax
0x6f740401: mov eax, dword ptr [ebp - 0x44]
0x6f740404: mov edx, dword ptr [ebp - 0x3c]
0x6f740407: mov esi, dword ptr [eax + 0x99c]
0x6f74040d: mov eax, dword ptr [esi + 0x30]
0x6f740410: or cx, word ptr [eax + edx]
0x6f740414: mov edx, dword ptr [ebp - 0x38]
0x6f740417: movzx eax, dx
0x6f74041a: mov edx, dword ptr [ebp - 0x5c]
0x6f74041d: test ax, cx
0x6f740420: je 0x6f740426
0x6f740422: mov eax, dword ptr [edx]
0x6f740424: jmp 0x6f74044a
0x6f740426: mov eax, dword ptr [esi + 0x2c]
0x6f740429: mov ecx, dword ptr [ebp - 0x3c]
0x6f74042c: mov esi, dword ptr [ebp - 0x38]
0x6f74042f: movzx ecx, word ptr [eax + ecx]
0x6f740433: and ecx, 0xfff
0x6f740439: movzx eax, si
0x6f74043c: not ecx
0x6f74043e: test eax, ecx
0x6f740440: je 0x6f740447
0x6f740442: mov eax, dword ptr [edx + 4]
0x6f740445: jmp 0x6f74044a
0x6f740447: mov eax, dword ptr [edx + 8]
0x6f74044a: mov al, byte ptr [eax + 0x6fb6a6a8]
0x6f740450: mov esi, dword ptr [ebp - 0x40]
0x6f740453: mov byte ptr [edi + ebx], al
0x6f740456: inc edi
0x6f740457: mov eax, dword ptr [ebp - 0x4c]
0x6f74045a: cmp edi, eax
0x6f74045c: jl 0x6f740380
0x6f740462: mov ecx, dword ptr [ebp - 0x54]
0x6f740465: mov edi, dword ptr [ebp - 0x44]
0x6f740468: inc esi
0x6f740469: mov dword ptr [ebp - 0x40], esi
0x6f74046c: add ebx, dword ptr [edi + 0xb4]
0x6f740472: cmp esi, dword ptr [ebp - 0x50]
0x6f740475: jl 0x6f740376
0x6f74047b: jmp 0x6f7404cc
0x6f74047d: mov eax, dword ptr [ebp - 0x50]
0x6f740480: cmp esi, eax
0x6f740482: jge 0x6f7404cc
0x6f740484: mov ecx, dword ptr [ebp - 0x4c]
0x6f740487: sub eax, esi
0x6f740489: mov edx, dword ptr [ebp - 0x54]
0x6f74048c: mov dword ptr [ebp - 0x3c], eax
0x6f74048f: nop 
0x6f740490: cmp edx, ecx
0x6f740492: jge 0x6f7404c0
0x6f740494: movzx eax, byte ptr [0x6fb6a6ac]
0x6f74049b: lea edi, [edx + ebx]
0x6f74049e: sub ecx, edx
0x6f7404a0: imul eax, eax, 0x1010101
0x6f7404a6: mov esi, ecx
0x6f7404a8: mov edx, dword ptr [ebp - 0x54]
0x6f7404ab: shr ecx, 2
0x6f7404ae: rep stosd dword ptr es:[edi], eax
0x6f7404b0: mov ecx, esi
0x6f7404b2: and ecx, 3
0x6f7404b5: rep stosb byte ptr es:[edi], al
0x6f7404b7: mov eax, dword ptr [ebp - 0x3c]
0x6f7404ba: mov edi, dword ptr [ebp - 0x44]
0x6f7404bd: mov ecx, dword ptr [ebp - 0x4c]
0x6f7404c0: add ebx, dword ptr [edi + 0xb4]
0x6f7404c6: dec eax
0x6f7404c7: mov dword ptr [ebp - 0x3c], eax
0x6f7404ca: jne 0x6f740490
0x6f7404cc: mov eax, dword ptr [ebp - 0x60]
0x6f7404cf: mov ecx, 0xfff7
0x6f7404d4: and word ptr [eax + 0x4c], cx
0x6f7404d8: mov ecx, dword ptr [ebp - 0x48]
0x6f7404db: inc ecx
0x6f7404dc: mov dword ptr [ebp - 0x48], ecx
0x6f7404df: cmp ecx, dword ptr [edi + 0x9d0]
0x6f7404e5: jb 0x6f740300
0x6f7404eb: mov ecx, dword ptr [ebp - 4]
0x6f7404ee: pop edi
0x6f7404ef: pop esi
0x6f7404f0: xor ecx, ebp
0x6f7404f2: pop ebx
0x6f7404f3: call 0x6f771125
0x6f7404f8: mov esp, ebp
0x6f7404fa: pop ebp
0x6f7404fb: ret 
-- 线性反汇编 331 条，入口 0x6f7400f0
