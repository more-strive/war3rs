0x6f64c1e0: push ebp
0x6f64c1e1: mov ebp, esp
0x6f64c1e3: sub esp, 0x3c
0x6f64c1e6: push ebx
0x6f64c1e7: mov ebx, dword ptr [ebp + 8]
0x6f64c1ea: push esi
0x6f64c1eb: mov esi, ecx
0x6f64c1ed: test ebx, ebx
0x6f64c1ef: jne 0x6f64c1fe
0x6f64c1f1: cmp dword ptr [esi + 0x25c], -1
0x6f64c1f8: je 0x6f64c410
0x6f64c1fe: push edi
0x6f64c1ff: mov edi, dword ptr [ebp + 0xc]
0x6f64c202: test edi, edi
0x6f64c204: jne 0x6f64c209
0x6f64c206: mov edi, dword ptr [esi + 0x30]
0x6f64c209: lea eax, [ebp - 0xc]
0x6f64c20c: push eax
0x6f64c20d: mov eax, dword ptr [esi]
0x6f64c20f: call dword ptr [eax + 0xb8]
0x6f64c215: mov ecx, eax
0x6f64c217: call 0x6f03b720
0x6f64c21c: mov eax, dword ptr [ebp - 0xc]
0x6f64c21f: mov dword ptr [ebp - 0x18], eax
0x6f64c222: movss xmm0, dword ptr [ebp - 0x18]
0x6f64c227: mov eax, dword ptr [ebp - 8]
0x6f64c22a: mov dword ptr [ebp - 0x14], eax
0x6f64c22d: mov eax, dword ptr [ebp - 4]
0x6f64c230: movss dword ptr [ebp - 0x24], xmm0
0x6f64c235: movss xmm0, dword ptr [ebp - 0x14]
0x6f64c23a: mov dword ptr [ebp - 0x10], eax
0x6f64c23d: movss dword ptr [ebp - 0x20], xmm0
0x6f64c242: movss xmm0, dword ptr [ebp - 0x10]
0x6f64c247: movss dword ptr [ebp - 0x1c], xmm0
0x6f64c24c: test ebx, ebx
0x6f64c24e: jne 0x6f64c2a6
0x6f64c250: cmp dword ptr [esi + 0x25c], -2
0x6f64c257: jne 0x6f64c26b
0x6f64c259: mov ecx, edi
0x6f64c25b: call 0x6f3265c0
0x6f64c260: push ebx
0x6f64c261: lea edx, [ebp - 0x24]
0x6f64c264: mov ecx, eax
0x6f64c266: call 0x6f76d720
0x6f64c26b: mov ecx, dword ptr [esi + 0x25c]
0x6f64c271: test ecx, ecx
0x6f64c273: js 0x6f64c27a
0x6f64c275: call 0x6f76eff0
0x6f64c27a: mov ecx, dword ptr [esi + 0x260]
0x6f64c280: test ecx, ecx
0x6f64c282: js 0x6f64c293
0x6f64c284: call 0x6f76eff0
0x6f64c289: mov dword ptr [esi + 0x260], 0xffffffff
0x6f64c293: pop edi
0x6f64c294: mov dword ptr [esi + 0x25c], 0xffffffff
0x6f64c29e: pop esi
0x6f64c29f: pop ebx
0x6f64c2a0: mov esp, ebp
0x6f64c2a2: pop ebp
0x6f64c2a3: ret 8
0x6f64c2a6: push 1
0x6f64c2a8: mov ecx, esi
0x6f64c2aa: mov dword ptr [ebp + 8], 0
0x6f64c2b1: call 0x6f66ea60
0x6f64c2b6: test eax, eax
0x6f64c2b8: je 0x6f64c2ea
0x6f64c2ba: push 1
0x6f64c2bc: push 1
0x6f64c2be: push 0
0x6f64c2c0: push 0
0x6f64c2c2: mov dword ptr [ebp + 8], 1
0x6f64c2c9: call 0x6f3f82b0
0x6f64c2ce: push eax
0x6f64c2cf: mov ecx, esi
0x6f64c2d1: call 0x6f46f440
0x6f64c2d6: test eax, eax
0x6f64c2d8: je 0x6f64c329
0x6f64c2da: test dword ptr [esi + 0x5c], 0x8000000
0x6f64c2e1: jne 0x6f64c329
0x6f64c2e3: mov dword ptr [ebp + 8], 0
0x6f64c2ea: mov ecx, edi
0x6f64c2ec: call 0x6f326210
0x6f64c2f1: mov ebx, eax
0x6f64c2f3: test ebx, ebx
0x6f64c2f5: je 0x6f64c40f
0x6f64c2fb: cmp byte ptr [ebx], 0
0x6f64c2fe: je 0x6f64c40f
0x6f64c304: cmp dword ptr [ebp + 8], 0
0x6f64c308: je 0x6f64c332
0x6f64c30a: push 1
0x6f64c30c: lea edx, [ebp - 0x24]
0x6f64c30f: mov ecx, ebx
0x6f64c311: call 0x6f76d720
0x6f64c316: pop edi
0x6f64c317: mov dword ptr [esi + 0x25c], 0xfffffffe
0x6f64c321: pop esi
0x6f64c322: pop ebx
0x6f64c323: mov esp, ebp
0x6f64c325: pop ebp
0x6f64c326: ret 8
0x6f64c329: mov ecx, edi
0x6f64c32b: call 0x6f3265c0
0x6f64c330: jmp 0x6f64c2f1
0x6f64c332: mov edx, edi
0x6f64c334: lea ecx, [ebp - 8]
0x6f64c337: call 0x6f339400
0x6f64c33c: mov edx, edi
0x6f64c33e: lea ecx, [ebp - 0x14]
0x6f64c341: movss xmm0, dword ptr [eax]
0x6f64c345: movss dword ptr [ebp - 0x30], xmm0
0x6f64c34a: movss xmm0, dword ptr [eax + 4]
0x6f64c34f: movss dword ptr [ebp - 0x2c], xmm0
0x6f64c354: mov dword ptr [ebp - 0x28], 0
0x6f64c35b: call 0x6f339470
0x6f64c360: lea edx, [ebp - 0x3c]
0x6f64c363: mov ecx, ebx
0x6f64c365: movss xmm0, dword ptr [eax]
0x6f64c369: movss dword ptr [ebp - 0x3c], xmm0
0x6f64c36e: movss xmm0, dword ptr [eax + 4]
0x6f64c373: lea eax, [ebp - 0x24]
0x6f64c376: push eax
0x6f64c377: lea eax, [ebp - 0x30]
0x6f64c37a: movss dword ptr [ebp - 0x38], xmm0
0x6f64c37f: push eax
0x6f64c380: mov dword ptr [ebp - 0x34], 0
0x6f64c387: call 0x6f76d6d0
0x6f64c38c: mov ecx, edi
0x6f64c38e: mov dword ptr [esi + 0x25c], eax
0x6f64c394: call 0x6f339450
0x6f64c399: test eax, eax
0x6f64c39b: je 0x6f64c40f
0x6f64c39d: mov edx, edi
0x6f64c39f: lea ecx, [ebp - 0x14]
0x6f64c3a2: call 0x6f339400
0x6f64c3a7: mov edx, edi
0x6f64c3a9: lea ecx, [ebp - 8]
0x6f64c3ac: movss xmm0, dword ptr [eax]
0x6f64c3b0: movss dword ptr [ebp - 0x3c], xmm0
0x6f64c3b5: movss xmm0, dword ptr [eax + 4]
0x6f64c3ba: movss dword ptr [ebp - 0x38], xmm0
0x6f64c3bf: mov dword ptr [ebp - 0x34], 0
0x6f64c3c6: call 0x6f339470
0x6f64c3cb: lea edx, [ebp - 0x30]
0x6f64c3ce: mov ecx, ebx
0x6f64c3d0: movss xmm0, dword ptr [eax]
0x6f64c3d4: movss dword ptr [ebp - 0x30], xmm0
0x6f64c3d9: movss xmm0, dword ptr [eax + 4]
0x6f64c3de: lea eax, [ebp - 0x24]
0x6f64c3e1: push eax
0x6f64c3e2: lea eax, [ebp - 0x3c]
0x6f64c3e5: movss dword ptr [ebp - 0x2c], xmm0
0x6f64c3ea: push eax
0x6f64c3eb: mov dword ptr [ebp - 0x28], 0
0x6f64c3f2: call 0x6f76d6d0
0x6f64c3f7: mov dword ptr [esi + 0x260], eax
0x6f64c3fd: test eax, eax
0x6f64c3ff: js 0x6f64c40f
0x6f64c401: push 1
0x6f64c403: mov edx, 1
0x6f64c408: mov ecx, eax
0x6f64c40a: call 0x6f76f4e0
0x6f64c40f: pop edi
0x6f64c410: pop esi
0x6f64c411: pop ebx
0x6f64c412: mov esp, ebp
0x6f64c414: pop ebp
0x6f64c415: ret 8
-- 线性反汇编 167 条，入口 0x6f64c1e0
