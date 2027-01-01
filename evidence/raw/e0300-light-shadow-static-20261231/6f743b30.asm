0x6f743b30: push ebp
0x6f743b31: mov ebp, esp
0x6f743b33: sub esp, 0x10
0x6f743b36: push ebx
0x6f743b37: push esi
0x6f743b38: push edi
0x6f743b39: mov edi, dword ptr [ebp + 0x18]
0x6f743b3c: xor ebx, ebx
0x6f743b3e: mov dword ptr [ebp - 4], edx
0x6f743b41: mov dword ptr [ebp - 0xc], ecx
0x6f743b44: mov esi, dword ptr [edi + 0xc]
0x6f743b47: mov eax, esi
0x6f743b49: mov edx, dword ptr [edi + 4]
0x6f743b4c: and eax, 0xfffffff8
0x6f743b4f: and edx, 0xfffffff8
0x6f743b52: sub eax, edx
0x6f743b54: mov dword ptr [ebp - 8], edx
0x6f743b57: mov dword ptr [ebp + 0x18], edx
0x6f743b5a: cdq 
0x6f743b5b: and edx, 7
0x6f743b5e: add edx, eax
0x6f743b60: sar edx, 3
0x6f743b63: test cl, 7
0x6f743b66: jne 0x6f743be0
0x6f743b68: test byte ptr [ebp - 4], 7
0x6f743b6c: jne 0x6f743be0
0x6f743b6e: test byte ptr [ebp + 8], 7
0x6f743b72: jne 0x6f743be0
0x6f743b74: test byte ptr [ebp + 0xc], 7
0x6f743b78: jne 0x6f743be0
0x6f743b7a: test byte ptr [ebp + 0x10], 7
0x6f743b7e: jne 0x6f743be0
0x6f743b80: test byte ptr [ebp + 0x14], 7
0x6f743b84: jne 0x6f743be0
0x6f743b86: test edx, edx
0x6f743b88: jle 0x6f743be0
0x6f743b8a: mov eax, dword ptr [ebp - 8]
0x6f743b8d: sub esi, dword ptr [edi + 4]
0x6f743b90: lea eax, [eax + edx*8]
0x6f743b93: cmp eax, esi
0x6f743b95: jg 0x6f743be0
0x6f743b97: mov ecx, dword ptr [edi + 8]
0x6f743b9a: dec edx
0x6f743b9b: sub ecx, dword ptr [edi]
0x6f743b9d: mov dword ptr [ebp - 0x10], edx
0x6f743ba0: mov dword ptr [ebp - 8], ecx
0x6f743ba3: mov esi, dword ptr [ebp + 8]
0x6f743ba6: mov edx, dword ptr [ebp - 0xc]
0x6f743ba9: mov edi, dword ptr [ebp + 0x10]
0x6f743bac: add esi, dword ptr [ebp + 0x18]
0x6f743baf: add edx, dword ptr [ebp + 0x18]
0x6f743bb2: add edi, dword ptr [ebp + 0x18]
0x6f743bb5: mov ebx, dword ptr [ebp - 8]
0x6f743bb8: mov eax, dword ptr [ebp - 0x10]
0x6f743bbb: movq mm0, qword ptr [esi + eax*8]
0x6f743bbf: movq mm1, qword ptr [edx + eax*8]
0x6f743bc3: paddusb mm0, mm1
0x6f743bc6: movq qword ptr [edi + eax*8], mm0
0x6f743bca: dec eax
0x6f743bcb: jge 0x6f743bbb
0x6f743bcd: add esi, dword ptr [ebp + 0xc]
0x6f743bd0: add edx, dword ptr [ebp - 4]
0x6f743bd3: add edi, dword ptr [ebp + 0x14]
0x6f743bd6: dec ebx
0x6f743bd7: jne 0x6f743bb8
0x6f743bd9: emms 
0x6f743bdb: mov ebx, 1
0x6f743be0: pop edi
0x6f743be1: pop esi
0x6f743be2: mov eax, ebx
0x6f743be4: pop ebx
0x6f743be5: mov esp, ebp
0x6f743be7: pop ebp
0x6f743be8: ret 0x14
-- 线性反汇编 74 条，入口 0x6f743b30
