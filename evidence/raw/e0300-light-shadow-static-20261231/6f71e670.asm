0x6f71e670: push ebp
0x6f71e671: mov ebp, esp
0x6f71e673: sub esp, 0x34
0x6f71e676: push ebx
0x6f71e677: push esi
0x6f71e678: push edi
0x6f71e679: mov edi, ecx
0x6f71e67b: movdqu xmm0, xmmword ptr [edi + 0x248]
0x6f71e683: mov eax, dword ptr [edi + 0x25c]
0x6f71e689: movdqu xmmword ptr [ebp - 0x34], xmm0
0x6f71e68e: mov esi, dword ptr [ebp - 0x28]
0x6f71e691: mov edx, dword ptr [ebp - 0x34]
0x6f71e694: sub esi, eax
0x6f71e696: mov ebx, dword ptr [ebp - 0x2c]
0x6f71e699: psrldq xmm0, 4
0x6f71e69e: movd ecx, xmm0
0x6f71e6a2: mov dword ptr [ebp - 0x28], esi
0x6f71e6a5: sub ecx, eax
0x6f71e6a7: mov eax, dword ptr [edi + 0x258]
0x6f71e6ad: sub edx, eax
0x6f71e6af: mov dword ptr [ebp - 0xc], ecx
0x6f71e6b2: sub ebx, eax
0x6f71e6b4: mov dword ptr [ebp - 0x30], ecx
0x6f71e6b7: mov eax, esi
0x6f71e6b9: mov dword ptr [ebp - 0x34], edx
0x6f71e6bc: sub eax, ecx
0x6f71e6be: mov dword ptr [ebp - 0x2c], ebx
0x6f71e6c1: mov dword ptr [ebp - 0x20], eax
0x6f71e6c4: test eax, eax
0x6f71e6c6: jle 0x6f71e7c0
0x6f71e6cc: mov eax, ebx
0x6f71e6ce: sub eax, edx
0x6f71e6d0: mov dword ptr [ebp - 8], eax
0x6f71e6d3: test eax, eax
0x6f71e6d5: jle 0x6f71e7c0
0x6f71e6db: mov eax, dword ptr [edi + 0xb4]
0x6f71e6e1: mov ecx, dword ptr [edi + 0x264]
0x6f71e6e7: sub ecx, dword ptr [edi + 0x25c]
0x6f71e6ed: mov esi, dword ptr [edi + 0x248]
0x6f71e6f3: mov ebx, dword ptr [edi + 0x270]
0x6f71e6f9: shl eax, 2
0x6f71e6fc: mov dword ptr [ebp - 0x14], eax
0x6f71e6ff: mov eax, ecx
0x6f71e701: imul eax, edx
0x6f71e704: mov edx, dword ptr [ebp - 0x14]
0x6f71e707: imul esi, edx
0x6f71e70a: mov dword ptr [ebp - 0x10], ecx
0x6f71e70d: add ebx, eax
0x6f71e70f: mov dword ptr [ebp - 0x1c], ebx
0x6f71e712: add esi, dword ptr [edi + 0x240]
0x6f71e718: add esi, dword ptr [edi + 0x25c]
0x6f71e71e: mov edi, dword ptr [edi + 0x280]
0x6f71e724: add edi, eax
0x6f71e726: mov dword ptr [ebp - 0x18], esi
0x6f71e729: lea eax, [ebp - 0x34]
0x6f71e72c: mov dword ptr [ebp - 4], edi
0x6f71e72f: push eax
0x6f71e730: push ecx
0x6f71e731: push edi
0x6f71e732: push edx
0x6f71e733: mov edx, ecx
0x6f71e735: mov ecx, ebx
0x6f71e737: push esi
0x6f71e738: call 0x6f743b30
0x6f71e73d: test eax, eax
0x6f71e73f: jne 0x6f71e7c0
0x6f71e745: mov eax, dword ptr [ebp - 0x2c]
0x6f71e748: cmp dword ptr [ebp - 0x34], eax
0x6f71e74b: jge 0x6f71e7c0
0x6f71e74d: mov eax, dword ptr [ebp - 8]
0x6f71e750: mov ecx, dword ptr [ebp - 0xc]
0x6f71e753: mov edx, dword ptr [ebp - 0x10]
0x6f71e756: cmp ecx, dword ptr [ebp - 0x28]
0x6f71e759: jge 0x6f71e7aa
0x6f71e75b: lea eax, [ebx + ecx]
0x6f71e75e: mov edi, esi
0x6f71e760: mov ecx, dword ptr [ebp - 4]
0x6f71e763: sub edi, ebx
0x6f71e765: mov esi, dword ptr [ebp - 0x20]
0x6f71e768: sub ecx, ebx
0x6f71e76a: mov dword ptr [ebp - 0x24], ecx
0x6f71e76d: lea ecx, [ecx]
0x6f71e770: movzx ecx, byte ptr [eax]
0x6f71e773: lea eax, [eax + 1]
0x6f71e776: movzx ebx, byte ptr [edi + eax - 1]
0x6f71e77b: add ebx, ecx
0x6f71e77d: mov edx, ebx
0x6f71e77f: and edx, 0x100
0x6f71e785: mov ecx, edx
0x6f71e787: shr ecx, 8
0x6f71e78a: sub dl, cl
0x6f71e78c: mov ecx, dword ptr [ebp - 0x24]
0x6f71e78f: or dl, bl
0x6f71e791: mov byte ptr [ecx + eax - 1], dl
0x6f71e795: dec esi
0x6f71e796: jne 0x6f71e770
0x6f71e798: mov ebx, dword ptr [ebp - 0x1c]
0x6f71e79b: mov esi, dword ptr [ebp - 0x18]
0x6f71e79e: mov edi, dword ptr [ebp - 4]
0x6f71e7a1: mov eax, dword ptr [ebp - 8]
0x6f71e7a4: mov ecx, dword ptr [ebp - 0xc]
0x6f71e7a7: mov edx, dword ptr [ebp - 0x10]
0x6f71e7aa: add esi, dword ptr [ebp - 0x14]
0x6f71e7ad: add ebx, edx
0x6f71e7af: add edi, edx
0x6f71e7b1: mov dword ptr [ebp - 0x18], esi
0x6f71e7b4: dec eax
0x6f71e7b5: mov dword ptr [ebp - 0x1c], ebx
0x6f71e7b8: mov dword ptr [ebp - 4], edi
0x6f71e7bb: mov dword ptr [ebp - 8], eax
0x6f71e7be: jne 0x6f71e756
0x6f71e7c0: pop edi
0x6f71e7c1: pop esi
0x6f71e7c2: pop ebx
0x6f71e7c3: mov esp, ebp
0x6f71e7c5: pop ebp
0x6f71e7c6: ret 
-- 线性反汇编 117 条，入口 0x6f71e670
