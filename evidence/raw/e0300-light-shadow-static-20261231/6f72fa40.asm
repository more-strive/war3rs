0x6f72fa40: push ebp
0x6f72fa41: mov ebp, esp
0x6f72fa43: sub esp, 8
0x6f72fa46: push ebx
0x6f72fa47: push esi
0x6f72fa48: mov esi, dword ptr [ebp + 8]
0x6f72fa4b: push edi
0x6f72fa4c: mov dword ptr [ebp - 4], ecx
0x6f72fa4f: mov eax, dword ptr [esi]
0x6f72fa51: cdq 
0x6f72fa52: and edx, 0xf
0x6f72fa55: add eax, edx
0x6f72fa57: sar eax, 4
0x6f72fa5a: mov dword ptr [ebp + 8], eax
0x6f72fa5d: mov eax, dword ptr [esi + 4]
0x6f72fa60: cdq 
0x6f72fa61: and edx, 0xf
0x6f72fa64: lea edi, [edx + eax]
0x6f72fa67: mov eax, dword ptr [esi + 8]
0x6f72fa6a: add eax, 0xf
0x6f72fa6d: sar edi, 4
0x6f72fa70: cdq 
0x6f72fa71: and edx, 0xf
0x6f72fa74: lea ebx, [edx + eax]
0x6f72fa77: mov eax, dword ptr [esi + 0xc]
0x6f72fa7a: add eax, 0xf
0x6f72fa7d: sar ebx, 4
0x6f72fa80: cdq 
0x6f72fa81: and edx, 0xf
0x6f72fa84: lea esi, [edx + eax]
0x6f72fa87: mov edx, dword ptr [ecx + 0xb4]
0x6f72fa8d: mov ecx, dword ptr [ecx + 0xb8]
0x6f72fa93: shr edx, 2
0x6f72fa96: shr ecx, 2
0x6f72fa99: sar esi, 4
0x6f72fa9c: mov dword ptr [ebp - 8], edx
0x6f72fa9f: cmp dword ptr [ebp + 8], ecx
0x6f72faa2: jge 0x6f72faf7
0x6f72faa4: mov ecx, dword ptr [ebp + 8]
0x6f72faa7: mov eax, ecx
0x6f72faa9: imul eax, edx
0x6f72faac: imul edx, eax, 0x94
0x6f72fab2: mov eax, dword ptr [ebp - 4]
0x6f72fab5: add edx, dword ptr [eax + 0x104]
0x6f72fabb: cmp ecx, ebx
0x6f72fabd: jge 0x6f72faf7
0x6f72fabf: imul eax, dword ptr [ebp - 8], 0x94
0x6f72fac6: sub ebx, ecx
0x6f72fac8: mov dword ptr [ebp + 8], eax
0x6f72facb: jmp 0x6f72fad0
0x6f72facd: lea ecx, [ecx]
0x6f72fad0: cmp edi, esi
0x6f72fad2: jge 0x6f72faf2
0x6f72fad4: imul eax, edi, 0x94
0x6f72fada: mov ecx, esi
0x6f72fadc: add eax, 0x4e
0x6f72fadf: add eax, edx
0x6f72fae1: sub ecx, edi
0x6f72fae3: or byte ptr [eax], 4
0x6f72fae6: lea eax, [eax + 0x94]
0x6f72faec: dec ecx
0x6f72faed: jne 0x6f72fae3
0x6f72faef: mov eax, dword ptr [ebp + 8]
0x6f72faf2: add edx, eax
0x6f72faf4: dec ebx
0x6f72faf5: jne 0x6f72fad0
0x6f72faf7: pop edi
0x6f72faf8: pop esi
0x6f72faf9: pop ebx
0x6f72fafa: mov esp, ebp
0x6f72fafc: pop ebp
0x6f72fafd: ret 4
-- 线性反汇编 72 条，入口 0x6f72fa40
