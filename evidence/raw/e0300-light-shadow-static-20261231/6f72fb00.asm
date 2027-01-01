0x6f72fb00: xor edx, edx
0x6f72fb02: cmp dword ptr [ecx + 0x100], edx
0x6f72fb08: jbe 0x6f72fb2b
0x6f72fb0a: push esi
0x6f72fb0b: xor esi, esi
0x6f72fb0d: lea ecx, [ecx]
0x6f72fb10: mov eax, dword ptr [ecx + 0x104]
0x6f72fb16: lea esi, [esi + 0x94]
0x6f72fb1c: inc edx
0x6f72fb1d: or byte ptr [esi + eax - 0x46], 4
0x6f72fb22: cmp edx, dword ptr [ecx + 0x100]
0x6f72fb28: jb 0x6f72fb10
0x6f72fb2a: pop esi
0x6f72fb2b: ret 
-- 线性反汇编 14 条，入口 0x6f72fb00
