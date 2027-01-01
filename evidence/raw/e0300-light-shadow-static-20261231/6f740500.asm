0x6f740500: push ebp
0x6f740501: mov ebp, esp
0x6f740503: sub esp, 0xc0
0x6f740509: mov eax, dword ptr [0x6fb6a774]
0x6f74050e: xor eax, ebp
0x6f740510: mov dword ptr [ebp - 4], eax
0x6f740513: push ebx
0x6f740514: mov ebx, ecx
0x6f740516: xor ecx, ecx
0x6f740518: mov dword ptr [ebp - 0x8c], ebx
0x6f74051e: mov dword ptr [ebp - 0x84], ecx
0x6f740524: mov eax, dword ptr [ebx + 0x264]
0x6f74052a: sub eax, dword ptr [ebx + 0x25c]
0x6f740530: mov dword ptr [ebp - 0x80], eax
0x6f740533: cmp dword ptr [ebx + 0x9d0], ecx
0x6f740539: jbe 0x6f740a68
0x6f74053f: push esi
0x6f740540: push edi
0x6f740541: mov eax, dword ptr [ebx + 0x9d4]
0x6f740547: mov eax, dword ptr [eax + ecx*4]
0x6f74054a: mov dword ptr [ebp - 0xac], eax
0x6f740550: test byte ptr [eax + 0x4e], 8
0x6f740554: je 0x6f740a53
0x6f74055a: lea ecx, [ebp - 0x9c]
0x6f740560: xorps xmm0, xmm0
0x6f740563: push ecx
0x6f740564: lea ecx, [ebp - 0xa4]
0x6f74056a: push ecx
0x6f74056b: lea ecx, [ebp - 0x98]
0x6f740571: push ecx
0x6f740572: lea ecx, [ebp - 0xa0]
0x6f740578: push ecx
0x6f740579: push eax
0x6f74057a: mov ecx, ebx
0x6f74057c: movdqu xmmword ptr [ebp - 0xa4], xmm0
0x6f740584: call 0x6f725030
0x6f740589: mov edx, dword ptr [ebp - 0xa4]
0x6f74058f: mov ecx, dword ptr [ebx + 0xb4]
0x6f740595: mov esi, dword ptr [ebx + 0x9c4]
0x6f74059b: lea edi, [edx - 1]
0x6f74059e: test edi, edi
0x6f7405a0: jns 0x6f7405a6
0x6f7405a2: xor edi, edi
0x6f7405a4: jmp 0x6f7405b3
0x6f7405a6: mov eax, dword ptr [ebx + 0xb8]
0x6f7405ac: cmp edi, eax
0x6f7405ae: jl 0x6f7405b3
0x6f7405b0: lea edi, [eax - 1]
0x6f7405b3: mov eax, ecx
0x6f7405b5: imul eax, edi
0x6f7405b8: mov edi, edx
0x6f7405ba: add eax, esi
0x6f7405bc: mov dword ptr [ebp - 0x5c], eax
0x6f7405bf: test edx, edx
0x6f7405c1: jns 0x6f7405c7
0x6f7405c3: xor edi, edi
0x6f7405c5: jmp 0x6f7405d4
0x6f7405c7: mov eax, dword ptr [ebx + 0xb8]
0x6f7405cd: cmp edx, eax
0x6f7405cf: jl 0x6f7405d4
0x6f7405d1: lea edi, [eax - 1]
0x6f7405d4: mov eax, ecx
0x6f7405d6: imul eax, edi
0x6f7405d9: lea edi, [edx + 1]
0x6f7405dc: add eax, esi
0x6f7405de: mov dword ptr [ebp - 0x58], eax
0x6f7405e1: test edi, edi
0x6f7405e3: jns 0x6f7405e9
0x6f7405e5: xor edi, edi
0x6f7405e7: jmp 0x6f7405f6
0x6f7405e9: mov eax, dword ptr [ebx + 0xb8]
0x6f7405ef: cmp edi, eax
0x6f7405f1: jl 0x6f7405f6
0x6f7405f3: lea edi, [eax - 1]
0x6f7405f6: mov eax, ecx
0x6f7405f8: imul eax, edi
0x6f7405fb: lea edi, [edx + 2]
0x6f7405fe: add eax, esi
0x6f740600: mov dword ptr [ebp - 0x54], eax
0x6f740603: test edi, edi
0x6f740605: jns 0x6f74060b
0x6f740607: xor edi, edi
0x6f740609: jmp 0x6f740618
0x6f74060b: mov eax, dword ptr [ebx + 0xb8]
0x6f740611: cmp edi, eax
0x6f740613: jl 0x6f740618
0x6f740615: lea edi, [eax - 1]
0x6f740618: mov eax, ecx
0x6f74061a: imul eax, edi
0x6f74061d: lea edi, [edx + 3]
0x6f740620: add eax, esi
0x6f740622: mov dword ptr [ebp - 0x50], eax
0x6f740625: test edi, edi
0x6f740627: jns 0x6f74062d
0x6f740629: xor edi, edi
0x6f74062b: jmp 0x6f74063a
0x6f74062d: mov eax, dword ptr [ebx + 0xb8]
0x6f740633: cmp edi, eax
0x6f740635: jl 0x6f74063a
0x6f740637: lea edi, [eax - 1]
0x6f74063a: mov eax, ecx
0x6f74063c: imul eax, edi
0x6f74063f: add eax, esi
0x6f740641: add edx, 4
0x6f740644: mov dword ptr [ebp - 0x4c], eax
0x6f740647: jns 0x6f74064d
0x6f740649: xor edx, edx
0x6f74064b: jmp 0x6f74065a
0x6f74064d: mov eax, dword ptr [ebx + 0xb8]
0x6f740653: cmp edx, eax
0x6f740655: jl 0x6f74065a
0x6f740657: lea edx, [eax - 1]
0x6f74065a: mov eax, dword ptr [ebp - 0xa0]
0x6f740660: imul ecx, edx
0x6f740663: add ecx, esi
0x6f740665: mov dword ptr [ebp - 0x48], ecx
0x6f740668: lea ecx, [eax - 1]
0x6f74066b: mov dword ptr [ebp - 0x70], ecx
0x6f74066e: test ecx, ecx
0x6f740670: jns 0x6f740676
0x6f740672: xor ecx, ecx
0x6f740674: jmp 0x6f740683
0x6f740676: mov edx, dword ptr [ebx + 0xb4]
0x6f74067c: cmp ecx, edx
0x6f74067e: jl 0x6f740686
0x6f740680: lea ecx, [edx - 1]
0x6f740683: mov dword ptr [ebp - 0x70], ecx
0x6f740686: mov edi, eax
0x6f740688: mov dword ptr [ebp - 0x68], edi
0x6f74068b: test eax, eax
0x6f74068d: jns 0x6f740693
0x6f74068f: xor edi, edi
0x6f740691: jmp 0x6f7406a0
0x6f740693: mov ecx, dword ptr [ebx + 0xb4]
0x6f740699: cmp eax, ecx
0x6f74069b: jl 0x6f7406a3
0x6f74069d: lea edi, [ecx - 1]
0x6f7406a0: mov dword ptr [ebp - 0x68], edi
0x6f7406a3: lea ecx, [eax + 1]
0x6f7406a6: mov dword ptr [ebp - 0x78], ecx
0x6f7406a9: test ecx, ecx
0x6f7406ab: jns 0x6f7406b1
0x6f7406ad: xor ecx, ecx
0x6f7406af: jmp 0x6f7406be
0x6f7406b1: mov edx, dword ptr [ebx + 0xb4]
0x6f7406b7: cmp ecx, edx
0x6f7406b9: jl 0x6f7406c1
0x6f7406bb: lea ecx, [edx - 1]
0x6f7406be: mov dword ptr [ebp - 0x78], ecx
0x6f7406c1: lea edx, [eax + 2]
0x6f7406c4: mov dword ptr [ebp - 0x74], edx
0x6f7406c7: test edx, edx
0x6f7406c9: jns 0x6f7406cf
0x6f7406cb: xor ecx, ecx
0x6f7406cd: jmp 0x6f7406da
0x6f7406cf: mov ecx, dword ptr [ebx + 0xb4]
0x6f7406d5: cmp edx, ecx
0x6f7406d7: jl 0x6f7406dd
0x6f7406d9: dec ecx
0x6f7406da: mov dword ptr [ebp - 0x74], ecx
0x6f7406dd: lea ecx, [eax + 3]
0x6f7406e0: mov dword ptr [ebp - 0x64], ecx
0x6f7406e3: test ecx, ecx
0x6f7406e5: jns 0x6f7406eb
0x6f7406e7: xor ecx, ecx
0x6f7406e9: jmp 0x6f7406f8
0x6f7406eb: mov edx, dword ptr [ebx + 0xb4]
0x6f7406f1: cmp ecx, edx
0x6f7406f3: jl 0x6f7406fb
0x6f7406f5: lea ecx, [edx - 1]
0x6f7406f8: mov dword ptr [ebp - 0x64], ecx
0x6f7406fb: add eax, 4
0x6f7406fe: mov dword ptr [ebp - 0x6c], eax
0x6f740701: jns 0x6f740707
0x6f740703: xor eax, eax
0x6f740705: jmp 0x6f740714
0x6f740707: mov ecx, dword ptr [ebx + 0xb4]
0x6f74070d: cmp eax, ecx
0x6f74070f: jl 0x6f740717
0x6f740711: lea eax, [ecx - 1]
0x6f740714: mov dword ptr [ebp - 0x6c], eax
0x6f740717: xor ebx, ebx
0x6f740719: mov dword ptr [ebp - 0x60], ebx
0x6f74071c: lea esp, [esp]
0x6f740720: mov esi, dword ptr [ebp + ebx*4 - 0x58]
0x6f740724: mov eax, dword ptr [ebp + ebx*4 - 0x5c]
0x6f740728: mov edx, dword ptr [ebp - 0x70]
0x6f74072b: movzx ebx, byte ptr [esi + edi]
0x6f74072f: movzx edi, byte ptr [eax + edi]
0x6f740733: movzx eax, byte ptr [eax + edx]
0x6f740737: movzx ecx, byte ptr [esi + edx]
0x6f74073b: add ecx, edi
0x6f74073d: add eax, ecx
0x6f74073f: mov ecx, dword ptr [ebp - 0x60]
0x6f740742: add eax, ebx
0x6f740744: cdq 
0x6f740745: and edx, 3
0x6f740748: add eax, edx
0x6f74074a: mov edx, dword ptr [ebp + ecx*4 - 0x5c]
0x6f74074e: sar eax, 2
0x6f740751: mov byte ptr [ebp + ecx - 0x44], al
0x6f740755: mov eax, dword ptr [ebp - 0x78]
0x6f740758: movzx ecx, byte ptr [edx + eax]
0x6f74075c: movzx esi, byte ptr [esi + eax]
0x6f740760: lea eax, [ecx + esi]
0x6f740763: add eax, edi
0x6f740765: mov edi, dword ptr [ebp - 0x60]
0x6f740768: add eax, ebx
0x6f74076a: cdq 
0x6f74076b: and edx, 3
0x6f74076e: add eax, edx
0x6f740770: mov edx, dword ptr [ebp - 0x74]
0x6f740773: sar eax, 2
0x6f740776: mov byte ptr [ebp + edi - 0x3c], al
0x6f74077a: mov eax, dword ptr [ebp + edi*4 - 0x58]
0x6f74077e: movzx ebx, byte ptr [eax + edx]
0x6f740782: mov eax, dword ptr [ebp + edi*4 - 0x5c]
0x6f740786: movzx edi, byte ptr [eax + edx]
0x6f74078a: lea eax, [edi + ebx]
0x6f74078d: add eax, ecx
0x6f74078f: add eax, esi
0x6f740791: mov esi, dword ptr [ebp - 0x64]
0x6f740794: cdq 
0x6f740795: and edx, 3
0x6f740798: add eax, edx
0x6f74079a: mov edx, dword ptr [ebp - 0x60]
0x6f74079d: sar eax, 2
0x6f7407a0: mov ecx, dword ptr [ebp + edx*4 - 0x58]
0x6f7407a4: mov byte ptr [ebp + edx - 0x34], al
0x6f7407a8: movzx eax, byte ptr [esi + ecx]
0x6f7407ac: mov dword ptr [ebp - 0x7c], eax
0x6f7407af: mov eax, edx
0x6f7407b1: mov edx, dword ptr [ebp + eax*4 - 0x5c]
0x6f7407b5: mov eax, dword ptr [ebp - 0x7c]
0x6f7407b8: movzx esi, byte ptr [esi + edx]
0x6f7407bc: add eax, esi
0x6f7407be: add eax, edi
0x6f7407c0: mov edi, dword ptr [ebp - 0x68]
0x6f7407c3: add eax, ebx
0x6f7407c5: mov ebx, dword ptr [ebp - 0x60]
0x6f7407c8: cdq 
0x6f7407c9: and edx, 3
0x6f7407cc: add eax, edx
0x6f7407ce: mov edx, dword ptr [ebp - 0x6c]
0x6f7407d1: sar eax, 2
0x6f7407d4: mov byte ptr [ebp + ebx - 0x2c], al
0x6f7407d8: mov eax, dword ptr [ebp + ebx*4 - 0x5c]
0x6f7407dc: movzx ecx, byte ptr [ecx + edx]
0x6f7407e0: add ecx, esi
0x6f7407e2: movzx eax, byte ptr [eax + edx]
0x6f7407e6: add eax, ecx
0x6f7407e8: add eax, dword ptr [ebp - 0x7c]
0x6f7407eb: cdq 
0x6f7407ec: and edx, 3
0x6f7407ef: add eax, edx
0x6f7407f1: sar eax, 2
0x6f7407f4: mov byte ptr [ebp + ebx - 0x24], al
0x6f7407f8: inc ebx
0x6f7407f9: mov dword ptr [ebp - 0x60], ebx
0x6f7407fc: cmp ebx, 5
0x6f7407ff: jl 0x6f740720
0x6f740805: mov esi, dword ptr [ebp - 0x80]
0x6f740808: mov edx, 0xfffffffe
0x6f74080d: mov ecx, dword ptr [ebp - 0x8c]
0x6f740813: sub edx, esi
0x6f740815: mov eax, dword ptr [ebp - 0xa4]
0x6f74081b: mov dword ptr [ebp - 0xb0], edx
0x6f740821: shl eax, 2
0x6f740824: lea edx, [esi + 1]
0x6f740827: sub eax, dword ptr [ecx + 0x258]
0x6f74082d: lea ebx, [esi + 1]
0x6f740830: mov dword ptr [ebp - 0xb8], edx
0x6f740836: mov edx, 1
0x6f74083b: sub edx, esi
0x6f74083d: imul eax, esi
0x6f740840: mov dword ptr [ebp - 0x74], edx
0x6f740843: mov edx, 2
0x6f740848: sub edx, esi
0x6f74084a: mov dword ptr [ebp - 0xc0], edx
0x6f740850: or edx, 0xffffffff
0x6f740853: sub edx, esi
0x6f740855: sub eax, dword ptr [ecx + 0x25c]
0x6f74085b: add eax, dword ptr [ecx + 0x270]
0x6f740861: mov ecx, dword ptr [ebp - 0xa0]
0x6f740867: mov dword ptr [ebp - 0x7c], edx
0x6f74086a: lea edx, [esi*4]
0x6f740871: mov dword ptr [ebp - 0xb4], edx
0x6f740877: lea eax, [eax + ecx*4]
0x6f74087a: xor ecx, ecx
0x6f74087c: lea ebx, [eax + ebx*2]
0x6f74087f: mov dword ptr [ebp - 0x94], ecx
0x6f740885: lea edx, [eax + 1]
0x6f740888: add ebx, esi
0x6f74088a: mov dword ptr [ebp - 0x88], edx
0x6f740890: mov dword ptr [ebp - 0x90], ebx
0x6f740896: mov dword ptr [ebp - 0x6c], edx
0x6f740899: lea eax, [edx + esi]
0x6f74089c: lea ecx, [ebp + ecx - 0x43]
0x6f7408a0: mov dword ptr [ebp - 0x64], ebx
0x6f7408a3: mov dword ptr [ebp - 0x70], 4
0x6f7408aa: lea ebx, [ebx]
0x6f7408b0: movzx edx, byte ptr [ecx - 1]
0x6f7408b4: movzx ebx, byte ptr [ecx]
0x6f7408b7: movzx edi, byte ptr [ecx + 7]
0x6f7408bb: add ecx, 8
0x6f7408be: mov dword ptr [ebp - 0xbc], ecx
0x6f7408c4: shl edx, 8
0x6f7408c7: shl ebx, 8
0x6f7408ca: movzx ecx, byte ptr [ecx]
0x6f7408cd: sub ebx, edx
0x6f7408cf: shl ecx, 8
0x6f7408d2: shl edi, 8
0x6f7408d5: sub ecx, edi
0x6f7408d7: sar ebx, 2
0x6f7408da: sar ecx, 2
0x6f7408dd: mov esi, edi
0x6f7408df: mov dword ptr [ebp - 0x68], ecx
0x6f7408e2: sub esi, edx
0x6f7408e4: mov ecx, edx
0x6f7408e6: add edi, dword ptr [ebp - 0x68]
0x6f7408e9: sar ecx, 8
0x6f7408ec: mov dword ptr [ebp - 0x78], ebx
0x6f7408ef: mov ebx, dword ptr [ebp - 0x7c]
0x6f7408f2: mov dword ptr [ebp - 0x60], edx
0x6f7408f5: sar esi, 2
0x6f7408f8: add edx, esi
0x6f7408fa: mov byte ptr [ebx + eax], cl
0x6f7408fd: mov ecx, edx
0x6f7408ff: mov ebx, dword ptr [ebp - 0x6c]
0x6f740902: add edx, esi
0x6f740904: sar ecx, 8
0x6f740907: mov byte ptr [ebx], cl
0x6f740909: mov ecx, edx
0x6f74090b: mov ebx, dword ptr [ebp - 0x74]
0x6f74090e: sar ecx, 8
0x6f740911: mov byte ptr [ebx + eax], cl
0x6f740914: lea ecx, [esi + edx]
0x6f740917: mov edx, dword ptr [ebp - 0xc0]
0x6f74091d: mov esi, edi
0x6f74091f: sar ecx, 8
0x6f740922: add edi, dword ptr [ebp - 0x68]
0x6f740925: mov ebx, dword ptr [ebp - 0xb0]
0x6f74092b: mov byte ptr [edx + eax], cl
0x6f74092e: mov edx, dword ptr [ebp - 0x60]
0x6f740931: add edx, dword ptr [ebp - 0x78]
0x6f740934: sub esi, edx
0x6f740936: mov dword ptr [ebp - 0x60], edx
0x6f740939: mov ecx, edx
0x6f74093b: sar esi, 2
0x6f74093e: sar ecx, 8
0x6f740941: add edx, esi
0x6f740943: mov byte ptr [eax - 1], cl
0x6f740946: mov ecx, edx
0x6f740948: sar ecx, 8
0x6f74094b: add edx, esi
0x6f74094d: mov byte ptr [eax], cl
0x6f74094f: mov ecx, edx
0x6f740951: sar ecx, 8
0x6f740954: mov byte ptr [eax + 1], cl
0x6f740957: lea ecx, [esi + edx]
0x6f74095a: mov dword ptr [ebp - 0xa8], edi
0x6f740960: mov edx, dword ptr [ebp - 0x60]
0x6f740963: mov esi, edi
0x6f740965: add edx, dword ptr [ebp - 0x78]
0x6f740968: mov edi, dword ptr [ebp - 0x64]
0x6f74096b: sub esi, edx
0x6f74096d: sar ecx, 8
0x6f740970: mov byte ptr [eax + 2], cl
0x6f740973: mov ecx, edx
0x6f740975: sar ecx, 8
0x6f740978: mov byte ptr [ebx + edi], cl
0x6f74097b: mov ebx, dword ptr [ebp - 0x7c]
0x6f74097e: sar esi, 2
0x6f740981: mov dword ptr [ebp - 0x60], edx
0x6f740984: add edx, esi
0x6f740986: mov ecx, edx
0x6f740988: add edx, esi
0x6f74098a: sar ecx, 8
0x6f74098d: mov byte ptr [ebx + edi], cl
0x6f740990: mov ecx, edx
0x6f740992: mov ebx, dword ptr [ebp - 0xb8]
0x6f740998: sar ecx, 8
0x6f74099b: mov byte ptr [ebx + eax], cl
0x6f74099e: lea eax, [eax + 4]
0x6f7409a1: mov ebx, dword ptr [ebp - 0x68]
0x6f7409a4: lea ecx, [esi + edx]
0x6f7409a7: mov edx, dword ptr [ebp - 0x74]
0x6f7409aa: mov esi, edi
0x6f7409ac: sar ecx, 8
0x6f7409af: add dword ptr [ebp - 0x6c], 4
0x6f7409b3: mov byte ptr [edx + esi], cl
0x6f7409b6: mov edx, dword ptr [ebp - 0x60]
0x6f7409b9: add edx, dword ptr [ebp - 0x78]
0x6f7409bc: sub ebx, edx
0x6f7409be: mov ecx, edx
0x6f7409c0: add ebx, dword ptr [ebp - 0xa8]
0x6f7409c6: sar ecx, 8
0x6f7409c9: mov byte ptr [esi - 2], cl
0x6f7409cc: sar ebx, 2
0x6f7409cf: add edx, ebx
0x6f7409d1: mov ecx, edx
0x6f7409d3: add edx, ebx
0x6f7409d5: sar ecx, 8
0x6f7409d8: mov byte ptr [esi - 1], cl
0x6f7409db: mov ecx, edx
0x6f7409dd: sar ecx, 8
0x6f7409e0: mov byte ptr [esi], cl
0x6f7409e2: lea ecx, [ebx + edx]
0x6f7409e5: sar ecx, 8
0x6f7409e8: mov byte ptr [esi + 1], cl
0x6f7409eb: add esi, 4
0x6f7409ee: dec dword ptr [ebp - 0x70]
0x6f7409f1: mov ecx, dword ptr [ebp - 0xbc]
0x6f7409f7: mov dword ptr [ebp - 0x64], esi
0x6f7409fa: jne 0x6f7408b0
0x6f740a00: mov ecx, dword ptr [ebp - 0x94]
0x6f740a06: mov edx, dword ptr [ebp - 0x88]
0x6f740a0c: inc ecx
0x6f740a0d: mov ebx, dword ptr [ebp - 0x90]
0x6f740a13: add edx, dword ptr [ebp - 0xb4]
0x6f740a19: add ebx, dword ptr [ebp - 0xb4]
0x6f740a1f: mov esi, dword ptr [ebp - 0x80]
0x6f740a22: mov dword ptr [ebp - 0x88], edx
0x6f740a28: mov dword ptr [ebp - 0x90], ebx
0x6f740a2e: mov dword ptr [ebp - 0x94], ecx
0x6f740a34: cmp ecx, 4
0x6f740a37: jl 0x6f740896
0x6f740a3d: mov eax, dword ptr [ebp - 0xac]
0x6f740a43: mov ebx, dword ptr [ebp - 0x8c]
0x6f740a49: mov ecx, dword ptr [ebp - 0x84]
0x6f740a4f: and byte ptr [eax + 0x4e], 0xf7
0x6f740a53: inc ecx
0x6f740a54: mov dword ptr [ebp - 0x84], ecx
0x6f740a5a: cmp ecx, dword ptr [ebx + 0x9d0]
0x6f740a60: jb 0x6f740541
0x6f740a66: pop edi
0x6f740a67: pop esi
0x6f740a68: mov ecx, dword ptr [ebp - 4]
0x6f740a6b: xor ecx, ebp
0x6f740a6d: pop ebx
0x6f740a6e: call 0x6f771125
0x6f740a73: mov esp, ebp
0x6f740a75: pop ebp
0x6f740a76: ret 
-- 线性反汇编 444 条，入口 0x6f740500
