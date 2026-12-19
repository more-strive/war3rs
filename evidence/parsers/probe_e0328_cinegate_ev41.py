# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev41.py -- E-0328 R578 取证窗（BATTLE-CINEGATE-EV7）：
R577 节沿留移交五件＝主面① FUN_6f376360 汇编级 SEQ 全展开＝**勘正 R577『[0x6f376360,0x6f376cf6) 2454B/746』
＝缝合假界**（真界三分＝主代码 [0x6f376360,0x6f376bef) 2191B/634 条＋数据岛 113B〔nop＋switch 跳表 12 项＋
字节映射表 56 项＋cc 垫〕＝线性解码成 58 条伪指令＋邻体 FUN_6f376c60 150B/54 条＝CSelectMode 路由器
0x40060066 臂·e0213 既档独立函数）＋switch 派发全表（数字键→控制组号）＋callee census 34 靶 70 站＋
虚槽 ABI 精化（slot59 零栈参·push 归 FUN_6f1ccf30 第二栈参）＋本体专有 callee 四件与新见小体 own-body SEQ
＋余面⑤ FUN_6f3998d0/FUN_6f3b02f0 容器族原语 own-body 全 SEQ＋余面④ 0x6fbe349c 锁单元全域消费谱
（六宿主七站·FUN_6f157790 13 站五单元·FUN_6f158e90 函数指针六站·CS 族 IAT 站普查）＋余面③ 引用即闭维持
＋余面② extent 复钉（逐支语义沿留）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev41.txt。
用法：python -I probe_e0328_cinegate_ev41.py [--write|--check]
"""
import hashlib
import json
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev41.txt"
SUMMARY_TAG = "E-0328 R578 BATTLE-CINEGATE-EV7"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

P = json.loads(r'''{"pe":{"base":"0x6f000000","text":["0x6f001000","0x94ce9a"]},"main":{"va":"0x6f376360","end":"0x6f376bef","count":634,"sha":"56915e4983e3250645ef53804cdcc273695c5ca63f3e66be201bca71c2582116","last":["0x6f376bec","ret 4"]},"stitch":{"extent":["0x6f376360","0x6f376cf6"],"count":746,"sha":"70b51a0cd285298c9f501975d30e0c42fd9c736422201510341d3c25a6a02560","island_pseudo":58},"island":{"va":"0x6f376bef","bytes":113,"hex":"90 3f 69 37 6f 10 64 37 6f 19 64 37 6f 22 64 37 6f 2b 64 37 6f 34 64 37 6f 3d 64 37 6f 46 64 37 6f 4f 64 37 6f 58 64 37 6f 61 64 37 6f b5 69 37 6f 00 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 0b 01 02 03 04 05 06 07 08 09 0a cc cc cc cc cc cc cc cc"},"jump_table":["0x6f37693f","0x6f376410","0x6f376419","0x6f376422","0x6f37642b","0x6f376434","0x6f37643d","0x6f376446","0x6f37644f","0x6f376458","0x6f376461","0x6f3769b5"],"byte_table":[0,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,11,1,2,3,4,5,6,7,8,9,10],"byte_table_hist":[[0,1],[1,1],[2,1],[3,1],[4,1],[5,1],[6,1],[7,1],[8,1],[9,1],[10,1],[11,45]],"jcc_targets":[44,6],"segs":[{"name":"S0_prologue_gate_dispatch","va":"0x6f376360","end":"0x6f376468","count":69,"sha16":"ce6db3f6b8576667","seq":["push ebp","mov ebp, esp","push -1","push 0x6f8dc538","mov eax, dword ptr fs:[0]","push eax","sub esp, 0x48","push ebx","push esi","push edi","mov eax, dword ptr [0x6fb6a774]","xor eax, ebp","push eax","lea eax, [ebp - 0xc]","mov dword ptr fs:[0], eax","mov esi, ecx","call 0x6f398520","mov dword ptr [ebp - 0x14], eax","cmp dword ptr [eax + 0x1ac], 0","jne 0x6f3763b1","xor eax, eax","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4","mov ecx, esi","call 0x6f398520","mov ecx, 2","mov edi, dword ptr [eax + 0x24c]","call 0x6f0576f0","mov ecx, 1","mov dword ptr [ebp - 0x24], eax","call 0x6f0576f0","mov ebx, dword ptr [ebp + 8]","mov dword ptr [ebp - 0x18], eax","mov ecx, dword ptr [ebx + 0x10]","cmp ecx, 0x113","jg 0x6f3769b8","cmp ecx, 0x112","jge 0x6f37693f","sub ecx, 2","cmp ecx, 0x37","ja 0x6f3769b8","movzx eax, byte ptr [ecx + 0x6f376c20]","jmp dword ptr [eax*4 + 0x6f376bf0]","mov dword ptr [ebp - 0x10], 9","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 0","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 1","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 2","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 3","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 4","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 5","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 6","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 7","jmp 0x6f376468","mov dword ptr [ebp - 0x10], 8"]},{"name":"S1_arms_public","va":"0x6f376468","end":"0x6f3765c0","count":99,"sha16":"87de9a438b3b71cc","seq":["call 0x6f30e9a0","test eax, eax","jne 0x6f3769b5","mov ecx, dword ptr [0x6fbe4238]","mov dword ptr [ebp - 0x1c], ecx","movzx eax, word ptr [ecx + 0x28]","push eax","call 0x6f1c3330","cmp dword ptr [ebp - 0x18], 0","mov ebx, dword ptr [eax + 0x34]","movzx eax, byte ptr [eax + 0x30]","mov dword ptr [ebp - 0x20], ebx","mov dword ptr [ebp + 8], eax","je 0x6f3765c0","mov dword ptr [ebp - 0x34], 0","mov dword ptr [ebp - 0x30], 0","mov dword ptr [ebp - 0x2c], 0","mov dword ptr [ebp - 0x28], 0","mov dword ptr [ebp - 4], 0","mov dword ptr [ebp - 0x44], 0","mov dword ptr [ebp - 0x40], 0","mov dword ptr [ebp - 0x3c], 0","mov dword ptr [ebp - 0x38], 0","lea eax, [ebp - 0x34]","mov byte ptr [ebp - 4], 1","push eax","mov ecx, ebx","call 0x6f275ed0","cmp dword ptr [ebp - 0x30], 0","jne 0x6f376530","push 0","push 0","mov ecx, ebx","call 0x6f2724c0","neg eax","sbb eax, eax","neg eax","add eax, 5","push eax","mov ecx, dword ptr [ebp - 0x14]","call 0x6f34fc10","lea ecx, [ebp - 0x44]","mov byte ptr [ebp - 4], 0","call 0x6f1bbf60","lea ecx, [ebp - 0x34]","mov dword ptr [ebp - 4], 0xffffffff","call 0x6f1bbf60","jmp 0x6f376bd6","xor ebx, ebx","xor edi, edi","cmp dword ptr [ebp - 0x30], ebx","jbe 0x6f37658a","lea esp, [esp]","mov eax, dword ptr [ebp - 0x2c]","mov esi, dword ptr [eax + edi*4]","test esi, esi","je 0x6f376584","mov ecx, esi","call 0x6f037810","test eax, eax","je 0x6f376584","mov eax, dword ptr [esi]","mov ecx, esi","push dword ptr [ebp + 8]","call dword ptr [eax + 0xec]","mov ecx, dword ptr [ebp - 0x1c]","push eax","call 0x6f1ccf30","test eax, eax","jne 0x6f376574","lea ebx, [eax + 1]","jmp 0x6f376584","push esi","lea ecx, [ebp - 0x44]","call 0x6f24a530","mov ecx, eax","call 0x6f1bde60","inc edi","cmp edi, dword ptr [ebp - 0x30]","jb 0x6f376540","cmp dword ptr [ebp - 0x40], 0","jne 0x6f3765a1","neg ebx","push 0","sbb ebx, ebx","push 0","add ebx, 5","push ebx","jmp 0x6f376508","mov esi, dword ptr [ebp - 0x10]","lea eax, [ebp - 0x44]","mov ecx, dword ptr [ebp - 0x20]","push eax","push esi","call 0x6f2753f0","lea edx, [ebp - 0x44]","mov ecx, esi","call 0x6f69f5f0","jmp 0x6f376510"]},{"name":"S2_ctrl_path","va":"0x6f3765c0","end":"0x6f37689f","count":225,"sha16":"cadfd4d6f4ca8460","seq":["xor ecx, ecx","call 0x6f0576f0","test eax, eax","je 0x6f37689f","mov dword ptr [ebp - 0x44], 0","mov dword ptr [ebp - 0x40], 0","mov dword ptr [ebp - 0x3c], 0","mov dword ptr [ebp - 0x38], 0","mov dword ptr [ebp - 4], 2","mov dword ptr [ebp - 0x54], 0","mov dword ptr [ebp - 0x50], 0","mov dword ptr [ebp - 0x4c], 0","mov dword ptr [ebp - 0x48], 0","mov dword ptr [ebp - 0x34], 0","mov dword ptr [ebp - 0x30], 0","mov dword ptr [ebp - 0x2c], 0","mov dword ptr [ebp - 0x28], 0","lea eax, [ebp - 0x44]","mov byte ptr [ebp - 4], 4","push eax","mov ecx, ebx","call 0x6f275ed0","mov esi, dword ptr [ebp - 0x10]","lea eax, [ebp - 0x54]","push eax","push esi","mov ecx, ebx","call 0x6f272320","cmp dword ptr [ebp - 0x40], 0","jne 0x6f376697","push 0","push 0","mov ecx, ebx","call 0x6f2724c0","neg eax","sbb eax, eax","neg eax","add eax, 5","push eax","mov ecx, dword ptr [ebp - 0x14]","call 0x6f34fc10","lea ecx, [ebp - 0x34]","mov byte ptr [ebp - 4], 3","call 0x6f1bbf60","lea ecx, [ebp - 0x54]","mov byte ptr [ebp - 4], 2","call 0x6f1bbf60","lea ecx, [ebp - 0x44]","mov dword ptr [ebp - 4], 0xffffffff","call 0x6f1bbf60","jmp 0x6f376bd6","mov eax, dword ptr [ebp - 0x50]","xor ecx, ecx","xor ebx, ebx","mov dword ptr [ebp + 8], ecx","mov dword ptr [ebp - 0x24], eax","mov dword ptr [ebp - 0x18], ebx","test eax, eax","je 0x6f37674b","nop","mov eax, dword ptr [ebp - 0x4c]","mov ebx, dword ptr [eax + ebx*4]","test ebx, ebx","je 0x6f376738","mov ecx, ebx","call 0x6f037810","test eax, eax","je 0x6f376738","mov eax, dword ptr [ebx]","mov ecx, ebx","call dword ptr [eax + 0x13c]","test eax, eax","jne 0x6f376738","mov esi, dword ptr [ebp - 0x1c]","mov ecx, ebx","movzx eax, word ptr [esi + 0x28]","push eax","mov eax, dword ptr [ebx]","call dword ptr [eax + 0xec]","push eax","mov ecx, esi","call 0x6f1ccf30","test eax, eax","jne 0x6f3766fb","mov ecx, 1","mov dword ptr [ebp + 8], ecx","jmp 0x6f37673b","xor esi, esi","cmp dword ptr [ebp - 0x30], esi","jbe 0x6f376728","mov eax, dword ptr [ebp - 0x2c]","mov edi, dword ptr [eax + esi*4]","test edi, edi","je 0x6f376723","mov ecx, edi","call 0x6f037810","test eax, eax","je 0x6f376723","cmp edi, ebx","je 0x6f376723","inc esi","cmp esi, dword ptr [ebp - 0x30]","jb 0x6f376702","jmp 0x6f376728","cmp esi, dword ptr [ebp - 0x30]","jb 0x6f376738","push ebx","lea ecx, [ebp - 0x34]","call 0x6f24a530","mov ecx, eax","call 0x6f1bde60","mov ecx, dword ptr [ebp + 8]","mov ebx, dword ptr [ebp - 0x18]","inc ebx","mov dword ptr [ebp - 0x18], ebx","cmp ebx, dword ptr [ebp - 0x24]","jb 0x6f3766b0","xor ebx, ebx","mov dword ptr [ebp - 0x18], ebx","cmp dword ptr [ebp - 0x40], ebx","jbe 0x6f376869","lea esp, [esp]","mov eax, dword ptr [ebp - 0x3c]","mov ebx, dword ptr [eax + ebx*4]","test ebx, ebx","je 0x6f376856","mov edx, dword ptr [ebx + 0x10]","mov ecx, dword ptr [ebx + 0xc]","call 0x6f037350","test eax, eax","je 0x6f376856","xor ecx, ecx","cmp dword ptr [eax + 0xc], 0x2b61676c","sete cl","xor edx, edx","test ecx, ecx","cmovne edx, eax","test edx, edx","je 0x6f376856","cmp dword ptr [edx + 0x20], 0","jne 0x6f376856","test byte ptr [ebx + 0x20], 2","je 0x6f376856","test dword ptr [ebx + 0x280], 0x400","jne 0x6f376856","mov eax, dword ptr [ebx]","mov ecx, ebx","call dword ptr [eax + 0x13c]","test eax, eax","jne 0x6f376856","mov ecx, ebx","call 0x6f635190","test eax, eax","jne 0x6f376856","mov eax, dword ptr [ebx]","mov ecx, ebx","push 4","push 0","call dword ptr [eax + 0x100]","test eax, eax","je 0x6f376856","mov esi, dword ptr [ebp - 0x1c]","mov ecx, ebx","movzx eax, word ptr [esi + 0x28]","push eax","mov eax, dword ptr [ebx]","call dword ptr [eax + 0xec]","push eax","mov ecx, esi","call 0x6f1ccf30","test eax, eax","jne 0x6f376817","mov ecx, 1","mov dword ptr [ebp + 8], ecx","jmp 0x6f376859","xor esi, esi","cmp dword ptr [ebp - 0x30], esi","jbe 0x6f376846","mov edi, edi","mov eax, dword ptr [ebp - 0x2c]","mov edi, dword ptr [eax + esi*4]","test edi, edi","je 0x6f376841","mov ecx, edi","call 0x6f037810","test eax, eax","je 0x6f376841","cmp edi, ebx","je 0x6f376841","inc esi","cmp esi, dword ptr [ebp - 0x30]","jb 0x6f376820","jmp 0x6f376846","cmp esi, dword ptr [ebp - 0x30]","jb 0x6f376856","push ebx","lea ecx, [ebp - 0x34]","call 0x6f24a530","mov ecx, eax","call 0x6f1bde60","mov ecx, dword ptr [ebp + 8]","mov ebx, dword ptr [ebp - 0x18]","inc ebx","mov dword ptr [ebp - 0x18], ebx","cmp ebx, dword ptr [ebp - 0x40]","jb 0x6f376760","cmp dword ptr [ebp - 0x30], 0","jne 0x6f376880","neg ecx","push 0","sbb ecx, ecx","push 0","add ecx, 5","push ecx","jmp 0x6f376663","mov ebx, dword ptr [ebp - 0x10]","lea eax, [ebp - 0x34]","mov ecx, dword ptr [ebp - 0x20]","push eax","push ebx","call 0x6f2753f0","lea edx, [ebp - 0x34]","mov ecx, ebx","call 0x6f69f5f0","jmp 0x6f37666b"]},{"name":"S3_recall_dblclick","va":"0x6f37689f","end":"0x6f37693f","count":46,"sha16":"d684c48972bab7ff","seq":["mov ebx, dword ptr [ebp - 0x10]","mov ecx, edi","push ebx","call 0x6f379b40","test eax, eax","je 0x6f376bd6","call 0x6f154da0","mov eax, dword ptr [ebp - 0x14]","mov ecx, eax","fstp dword ptr [ebp - 0x24]","mov edi, dword ptr [eax + 0x214]","push edi","call 0x6f350bb0","test eax, eax","jne 0x6f3768da","mov ecx, dword ptr [ebp - 0x14]","push 1","push edi","call 0x6f356ac0","mov eax, dword ptr [ebp - 0x14]","mov ecx, dword ptr [eax + 0x3c8]","call 0x6f38f300","movss xmm1, dword ptr [ebp - 0x24]","cmp ebx, dword ptr [esi + 0xc]","jne 0x6f376932","movss xmm0, dword ptr [esi + 0x10]","addss xmm0, dword ptr [0x6f950d88]","comiss xmm0, xmm1","jbe 0x6f376932","mov ecx, dword ptr [ebp - 0x20]","call 0x6f272380","mov edi, eax","test edi, edi","je 0x6f376926","mov ecx, edi","call 0x6f037810","test eax, eax","je 0x6f376926","mov ecx, dword ptr [ebp - 0x14]","push edi","call 0x6f34dae0","mov dword ptr [esi + 0xc], 0xffffffff","jmp 0x6f376bd6","mov dword ptr [esi + 0xc], ebx","movss dword ptr [esi + 0x10], xmm1","jmp 0x6f376bd6"]},{"name":"S4_key112_113","va":"0x6f37693f","end":"0x6f3769b8","count":41,"sha16":"e2fc7c2283d58efb","seq":["mov ecx, 2","call 0x6f0576f0","mov ebx, eax","test ebx, ebx","jne 0x6f376961","mov ecx, 0x112","call 0x6f0576f0","test eax, eax","jne 0x6f376961","xor edi, edi","jmp 0x6f37696a","mov edi, 1","test ebx, ebx","jne 0x6f376978","mov ecx, 0x113","call 0x6f0576f0","test eax, eax","je 0x6f37697d","mov eax, 1","mov ecx, dword ptr [ebp - 0x14]","cmp dword ptr [ecx + 0x1d8], 0","je 0x6f376999","xor eax, eax","test edi, edi","sete al","mov edi, eax","xor eax, eax","test ebx, ebx","sete al","test edi, edi","jne 0x6f3769a5","test eax, eax","jne 0x6f3769a5","xor ecx, ecx","jmp 0x6f3769aa","mov ecx, 1","push eax","mov edx, edi","call 0x6f37a570","mov ebx, dword ptr [ebp + 8]","mov eax, dword ptr [ebp - 0x18]"]},{"name":"S5_default_tail","va":"0x6f3769b8","end":"0x6f376bef","count":154,"sha16":"7a3f700c5c9d3896","seq":["cmp dword ptr [ebp - 0x24], 0","jne 0x6f376bd6","test eax, eax","jne 0x6f376bd6","mov eax, dword ptr [ebx + 0x10]","cmp eax, 0x300","jl 0x6f3769ee","cmp eax, 0x305","jge 0x6f3769ee","mov ecx, dword ptr [ebp - 0x14]","add eax, 0xfffffd00","push eax","call 0x6f34e100","jmp 0x6f376bd6","call 0x6f30e9a0","test eax, eax","jne 0x6f376bd6","mov eax, dword ptr [ebx + 0x10]","cmp eax, 0x307","je 0x6f376bcc","cmp eax, 0x100","je 0x6f376bcc","lea eax, [ebp + 8]","push eax","lea eax, [ebp - 0x20]","push eax","lea eax, [ebp - 0x18]","push eax","lea eax, [ebp - 0x14]","push eax","sub esp, 0x20","mov ecx, esp","mov dword ptr [ebp - 0x24], esp","push ebx","call 0x6f371760","mov ecx, esi","mov dword ptr [ebp - 4], 5","call 0x6f398520","mov ecx, dword ptr [eax + 0x3c8]","mov dword ptr [ebp - 4], 0xffffffff","call 0x6f39c5b0","test eax, eax","je 0x6f376b79","mov eax, dword ptr [ebp - 0x18]","xor edi, edi","cmp eax, dword ptr [0x6fa4a618]","jne 0x6f376a71","call 0x6f2529a0","jmp 0x6f376b4a","cmp eax, dword ptr [0x6fa4a61c]","je 0x6f376b45","cmp eax, dword ptr [0x6fa4a620]","je 0x6f376b45","cmp eax, dword ptr [0x6fa4a624]","je 0x6f376b45","cmp eax, dword ptr [0x6fa4a628]","je 0x6f376b45","cmp eax, dword ptr [0x6fa4a62c]","je 0x6f376b45","cmp eax, dword ptr [0x6fa4a630]","je 0x6f376b45","cmp eax, dword ptr [0x6fa4a634]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a638]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a63c]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a640]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a644]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a648]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a64c]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a650]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a654]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a658]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a65c]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a660]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a664]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a668]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a66c]","je 0x6f376b39","cmp eax, dword ptr [0x6fa4a670]","jne 0x6f376b4a","mov edi, dword ptr [ebp + 8]","mov dword ptr [ebp + 8], 0","jmp 0x6f376b4a","call 0x6f252a10","call 0x6f33b410","push 0","push edi","push dword ptr [ebp + 8]","mov ecx, esi","push dword ptr [ebp - 0x20]","push dword ptr [ebp - 0x18]","push dword ptr [ebp - 0x14]","call 0x6f3752c0","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4","lea eax, [ebp + 8]","push eax","lea eax, [ebp - 0x20]","push eax","lea eax, [ebp - 0x18]","push eax","lea eax, [ebp - 0x14]","push eax","sub esp, 0x20","mov ecx, esp","mov dword ptr [ebp - 0x24], esp","push ebx","call 0x6f371760","mov ecx, esi","mov dword ptr [ebp - 4], 6","call 0x6f398520","mov eax, dword ptr [eax + 0x3c4]","mov ecx, dword ptr [eax + 0x148]","mov dword ptr [ebp - 4], 0xffffffff","call 0x6f39c720","test eax, eax","je 0x6f376bd6","call 0x6f33b410","push 1","push 0","jmp 0x6f376b52","mov ecx, dword ptr [ebp - 0x14]","push 1","call 0x6f34e180","mov eax, 1","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4"]}],"neighbor":{"va":"0x6f376c60","end":"0x6f376cf6","count":54,"sha":"69fb607dc9ef43d590aac882b079e46ea837ad5ea9a674ae74e34cdafb8220d6","seq":["push ebp","mov ebp, esp","call 0x6f398520","mov eax, dword ptr [ebp + 8]","mov eax, dword ptr [eax + 0x10]","cmp eax, 2","je 0x6f376c81","cmp eax, 0x111","jle 0x6f376ced","cmp eax, 0x113","jg 0x6f376ced","push esi","push edi","mov ecx, 2","call 0x6f0576f0","mov edi, eax","test edi, edi","jne 0x6f376ca5","mov ecx, 0x112","call 0x6f0576f0","test eax, eax","jne 0x6f376ca5","xor esi, esi","jmp 0x6f376cae","mov esi, 1","test edi, edi","jne 0x6f376cbc","mov ecx, 0x113","call 0x6f0576f0","test eax, eax","je 0x6f376cc1","mov eax, 1","test esi, esi","jne 0x6f376cde","test eax, eax","jne 0x6f376cde","xor ecx, ecx","mov edx, esi","push eax","call 0x6f37a570","pop edi","pop esi","mov eax, 1","pop ebp","ret 4","mov ecx, 1","mov edx, esi","push eax","call 0x6f37a570","pop edi","pop esi","mov eax, 1","pop ebp","ret 4"],"rets":[["0x6f376cdb","ret 4"],["0x6f376cf3","ret 4"]],"after":"cc cc cc cc","e8_callers":["0x6f3757df"],"dw":[]},"arms":{"1":"mov dword ptr [ebp - 0x10], 9","2":"mov dword ptr [ebp - 0x10], 0","3":"mov dword ptr [ebp - 0x10], 1","4":"mov dword ptr [ebp - 0x10], 2","5":"mov dword ptr [ebp - 0x10], 3","6":"mov dword ptr [ebp - 0x10], 4","7":"mov dword ptr [ebp - 0x10], 5","8":"mov dword ptr [ebp - 0x10], 6","9":"mov dword ptr [ebp - 0x10], 7","10":"mov dword ptr [ebp - 0x10], 8"},"jt_ends":["0x6f37693f","0x6f3769b5"],"keymap":{"0x30":[1,"0x6f376410"],"0x31":[2,"0x6f376419"],"0x32":[3,"0x6f376422"],"0x33":[4,"0x6f37642b"],"0x34":[5,"0x6f376434"],"0x35":[6,"0x6f37643d"],"0x36":[7,"0x6f376446"],"0x37":[8,"0x6f37644f"],"0x38":[9,"0x6f376458"],"0x39":[10,"0x6f376461"]},"dispatch_ins":["sub ecx, 2","cmp ecx, 0x37","ja 0x6f3769b8","movzx eax, byte ptr [ecx + 0x6f376c20]","jmp dword ptr [eax*4 + 0x6f376bf0]","mov dword ptr [ebp - 0x10], 9"],"census":{"targets":34,"e8_sites":64,"calls":{"0x6f398520":["0x6f37638a","0x6f3763b3","0x6f376a3b","0x6f376ba0"],"0x6f0576f0":["0x6f3763c3","0x6f3763d0","0x6f3765c2","0x6f376944","0x6f376954","0x6f37696f"],"0x6f30e9a0":["0x6f376468","0x6f3769ee"],"0x6f1c3330":["0x6f376483"],"0x6f275ed0":["0x6f3764e8","0x6f376634"],"0x6f2724c0":["0x6f3764f9","0x6f376654"],"0x6f34fc10":["0x6f37650b","0x6f376666"],"0x6f1bbf60":["0x6f376517","0x6f376526","0x6f376672","0x6f37667e","0x6f37668d"],"0x6f037810":["0x6f37654c","0x6f3766bc","0x6f37670e","0x6f37682c","0x6f376914"],"0x6f1ccf30":["0x6f376566","0x6f3766e8","0x6f376804"],"0x6f24a530":["0x6f376578","0x6f37672c","0x6f37684a"],"0x6f1bde60":["0x6f37657f","0x6f376733","0x6f376851"],"0x6f2753f0":["0x6f3765ac","0x6f37688b"],"0x6f69f5f0":["0x6f3765b6","0x6f376895"],"0x6f272320":["0x6f376643"],"0x6f037350":["0x6f376774"],"0x6f635190":["0x6f3767d4"],"0x6f379b40":["0x6f3768a5"],"0x6f154da0":["0x6f3768b2"],"0x6f350bb0":["0x6f3768c6"],"0x6f356ac0":["0x6f3768d5"],"0x6f38f300":["0x6f3768e3"],"0x6f272380":["0x6f376907"],"0x6f34dae0":["0x6f376921"],"0x6f37a570":["0x6f3769ad"],"0x6f34e100":["0x6f3769e4"],"0x6f371760":["0x6f376a2d","0x6f376b92"],"0x6f39c5b0":["0x6f376a4d"],"0x6f2529a0":["0x6f376a67"],"0x6f252a10":["0x6f376b45"],"0x6f33b410":["0x6f376b4a","0x6f376bc1"],"0x6f3752c0":["0x6f376b60"],"0x6f39c720":["0x6f376bb8"],"0x6f34e180":["0x6f376bd1"]},"indirect":[["0x6f37655c","dword ptr [eax + 0xec]"],["0x6f3766c9","dword ptr [eax + 0x13c]"],["0x6f3766df","dword ptr [eax + 0xec]"],["0x6f3767c4","dword ptr [eax + 0x13c]"],["0x6f3767e5","dword ptr [eax + 0x100]"],["0x6f3767fb","dword ptr [eax + 0xec]"]],"callers_total":{"0x6f398520":88,"0x6f0576f0":79,"0x6f30e9a0":124,"0x6f1c3330":548,"0x6f275ed0":8,"0x6f2724c0":9,"0x6f34fc10":26,"0x6f1bbf60":39,"0x6f037810":87,"0x6f1ccf30":51,"0x6f24a530":33,"0x6f1bde60":48,"0x6f2753f0":2,"0x6f69f5f0":3,"0x6f272320":2,"0x6f037350":1064,"0x6f635190":47,"0x6f379b40":1,"0x6f154da0":16,"0x6f350bb0":46,"0x6f356ac0":28,"0x6f38f300":6,"0x6f272380":45,"0x6f34dae0":5,"0x6f37a570":9,"0x6f34e100":1,"0x6f371760":2,"0x6f39c5b0":1,"0x6f2529a0":3,"0x6f252a10":3,"0x6f33b410":22,"0x6f3752c0":6,"0x6f39c720":2,"0x6f34e180":1},"private":{"0x6f379b40":["0x6f3768a5"],"0x6f39c5b0":["0x6f376a4d"],"0x6f371760":["0x6f376a2d","0x6f376b92"],"0x6f34e180":["0x6f376bd1"],"0x6f2753f0":["0x6f3765ac","0x6f37688b"]},"body_in_edges":[["0x6f3757c7","0xe8"],["0x6f3a1cf8","0xe8"],["0x6f3a206d","0xe8"]]},"vslot":{"slot59":{"impl":"0x6f668670","seq":["mov eax, dword ptr [ecx + 0x58]","ret"]},"slot79":{"impl":"0x6f671fc0","seq":["mov eax, dword ptr [ecx + 0x5c]","shr eax, 8","and eax, 1","ret"]},"slot64":{"impl":"0x6f6515f0","va":"0x6f6515f0","end":"0x6f6516d3","last_count":["ret 8",85]},"ccf30":{"va":"0x6f1ccf30","end":"0x6f1ccf63","count":17,"seq":["push ebp","mov ebp, esp","push dword ptr [ebp + 8]","call 0x6f1c3330","mov ecx, eax","call 0x6f23de10","lea ecx, [eax + 0x98]","call 0x6f039860","mov ecx, dword ptr [ebp + 0xc]","mov edx, 1","shl edx, cl","and eax, edx","neg eax","sbb eax, eax","neg eax","pop ebp","ret 8"]}},"consts":{"fp":["0000003f",0.5],"order_table":["0xd0020","0xd001a","0xd001b","0xd001c","0xd001d","0xd001e","0xd01f3","0xd003b","0xd003c","0xd003d","0xd003e","0xd003f","0xd0040","0xd0041","0xd0042","0xd0043","0xd0044","0xd0045","0xd0046","0xd01ee","0xd01ef","0xd01f0","0xd01f1"],"seh_cookie":{"seh":"8b542408","cookie_sec":".data"},"cgamestate_sites":["0x6f376475"]},"small":{"0x6f398520":{"va":"0x6f398520","end":"0x6f39852a","count":3,"sha16":"172dc68f7404ba39","seq":["xor edx, edx","lea ecx, [edx + 1]","jmp 0x6f34f3a0"],"note":"CGameUI getter \u5305\u88c5 thunk\uff08FUN_6f34f3a0(1,0)\u00b7\u9009\u62e9\u5e26\u516c\u5171\u52a9\u624b e0335 join\uff09"},"0x6f34e180":{"va":"0x6f34e180","end":"0x6f34e18f","count":5,"sha16":"9aa2170115b90989","seq":["push ebp","mov ebp, esp","mov ecx, dword ptr [ecx + 0x3e0]","pop ebp","jmp 0x6f38faf0"],"note":"CGameUI+0x3e0 \u8f6c\u53d1\u8584\u58f3\u21920x6f38faf0\uff08R577 34e100 \u5b6a\u751f\u00b7\u65b0\u9489\uff09"},"0x6f2753f0":{"va":"0x6f2753f0","end":"0x6f275443","count":38,"sha16":"e1d2d645b1dbf459","seq":["push ebp","mov ebp, esp","mov eax, dword ptr [ebp + 8]","cmp eax, 0xa","jae 0x6f27543f","push ebx","lea eax, [eax + eax*4]","push esi","lea eax, [eax + 0x37]","push edi","lea edi, [ecx + eax*4]","mov eax, dword ptr [edi]","mov ecx, edi","call dword ptr [eax + 0xc]","mov ebx, dword ptr [ebp + 0xc]","xor esi, esi","mov eax, dword ptr [ebx + 4]","mov dword ptr [ebp + 8], eax","test eax, eax","je 0x6f27543c","lea ecx, [ecx]","cmp esi, 0xc","jae 0x6f27543c","mov eax, dword ptr [ebx + 8]","mov ecx, edi","mov edx, dword ptr [edi]","push 1","push 0","push dword ptr [eax + esi*4]","call dword ptr [edx + 4]","inc esi","cmp esi, dword ptr [ebp + 8]","jb 0x6f275420","pop edi","pop esi","pop ebx","pop ebp","ret 8"],"note":"\u63a7\u5236\u7ec4\u5199\u5165\u539f\u8bed\uff08\u7ec4\u53f7<10\u00b7\u6bcf\u7ec4\u4e0a\u9650 12 \u5355\u4f4d\u00b7[player+0x34]+0xDC+n*20\uff09"},"0x6f272320":{"va":"0x6f272320","end":"0x6f272340","count":12,"sha16":"cfe96374b895deb2","seq":["push ebp","mov ebp, esp","mov eax, dword ptr [ebp + 8]","cmp eax, 0xa","jae 0x6f27233c","push dword ptr [ebp + 0xc]","lea eax, [eax + eax*4]","lea eax, [eax + 5]","lea ecx, [ecx + eax*4]","call 0x6f275d90","pop ebp","ret 8"],"note":"\u63a7\u5236\u7ec4\u5feb\u7167\u539f\u8bed\uff08[player+0x34]+0x14+n*20\u2192FUN_6f275d90\uff09"},"0x6f371760":{"va":"0x6f371760","end":"0x6f37179a","count":17,"sha16":"46a5fb8bc36a3ae5","seq":["push ebp","mov ebp, esp","mov edx, dword ptr [ebp + 8]","mov dword ptr [ecx], 0x6f95214c","mov eax, dword ptr [edx + 4]","mov dword ptr [ecx + 4], eax","mov dword ptr [ecx], 0x6f952160","mov eax, dword ptr [edx + 8]","mov dword ptr [ecx + 8], eax","mov eax, dword ptr [edx + 0xc]","mov dword ptr [ecx + 0xc], eax","mov eax, ecx","movdqu xmm0, xmmword ptr [edx + 0x10]","mov dword ptr [ecx], 0x6f956550","movdqu xmmword ptr [ecx + 0x10], xmm0","pop ebp","ret 4"],"note":"32B \u4e8b\u4ef6\u526f\u672c\u6784\u9020\uff08\u4e09 vtable \u5b9a\u578b 0x6f95214c\u21920x6f952160\u21920x6f956550\uff09"},"0x6f39c5b0":{"va":"0x6f39c5b0","end":"0x6f39c71f","count":141,"sha16":"5ff1268b1c136af7","seq":["push ebp","mov ebp, esp","sub esp, 0x20","mov eax, dword ptr [ebp + 0x28]","mov dword ptr [ebp - 0xc], eax","mov eax, dword ptr [ebp + 0x2c]","mov dword ptr [ebp - 0x14], eax","mov eax, dword ptr [ebp + 0x30]","mov dword ptr [ebp - 8], eax","mov eax, dword ptr [ebp + 0x34]","push ebx","mov ebx, dword ptr [ebp + 0x18]","mov dword ptr [ebp - 4], eax","mov eax, dword ptr [ecx + 0x154]","push esi","add eax, 8","push edi","mov dword ptr [ebp - 0x10], eax","xor edi, edi","xor edx, edx","mov esi, eax","mov eax, dword ptr [esi]","mov eax, dword ptr [edi + eax]","test eax, eax","je 0x6f39c60f","cmp dword ptr [eax + 0x94], 0","je 0x6f39c60f","cmp dword ptr [eax + 0x138], 0","je 0x6f39c60f","mov ecx, dword ptr [eax + 0x190]","cmp dword ptr [ecx + 0x5ac], ebx","je 0x6f39c629","inc edx","add esi, 0x10","cmp edx, 3","jb 0x6f39c5e6","add edi, 4","cmp edi, 0x10","jae 0x6f39c714","mov eax, dword ptr [ebp - 0x10]","jmp 0x6f39c5e2","mov esi, ecx","push 0","mov eax, dword ptr [esi + 0x10]","mov ebx, dword ptr [esi + 8]","mov edi, dword ptr [esi + 0xc]","mov dword ptr [ebp - 0x18], eax","mov eax, dword ptr [esi + 0x14]","mov dword ptr [ebp - 0x10], eax","call 0x6f3986c0","push 1","mov ecx, esi","mov dword ptr [ebp - 0x1c], eax","call 0x6f3986c0","mov ecx, dword ptr [0x6fa4a5d8]","mov edx, eax","mov dword ptr [ebp - 0x20], edx","cmp ebx, ecx","je 0x6f39c6e8","cmp edi, ecx","je 0x6f39c6bd","push 1","mov ecx, esi","call 0x6f399230","mov ecx, dword ptr [ebp - 0xc]","cmp eax, 1","mov eax, dword ptr [esi + 4]","mov dword ptr [ecx], eax","mov eax, dword ptr [ebp - 0x14]","mov ecx, dword ptr [ebp - 8]","jne 0x6f39c6a0","mov dword ptr [eax], edi","mov eax, dword ptr [ebp - 0x10]","mov dword ptr [ecx], eax","mov ecx, dword ptr [ebp - 4]","mov eax, dword ptr [ebp - 0x20]","pop edi","pop esi","mov dword ptr [ecx], eax","mov eax, 1","pop ebx","mov esp, ebp","pop ebp","ret 0x30","mov dword ptr [eax], ebx","mov eax, dword ptr [ebp - 0x18]","mov dword ptr [ecx], eax","mov ecx, dword ptr [ebp - 4]","mov eax, dword ptr [ebp - 0x1c]","pop edi","pop esi","mov dword ptr [ecx], eax","mov eax, 1","pop ebx","mov esp, ebp","pop ebp","ret 0x30","mov eax, dword ptr [esi + 4]","mov ecx, dword ptr [ebp - 0xc]","pop edi","pop esi","mov dword ptr [ecx], eax","mov eax, dword ptr [ebp - 0x14]","mov ecx, dword ptr [ebp - 8]","mov dword ptr [eax], ebx","mov eax, dword ptr [ebp - 0x18]","mov dword ptr [ecx], eax","mov ecx, dword ptr [ebp - 4]","mov eax, dword ptr [ebp - 0x1c]","pop ebx","mov dword ptr [ecx], eax","mov eax, 1","mov esp, ebp","pop ebp","ret 0x30","cmp edi, ecx","je 0x6f39c706","mov ecx, dword ptr [ebp - 0xc]","mov eax, dword ptr [esi + 4]","mov dword ptr [ecx], eax","mov eax, dword ptr [ebp - 0x14]","mov ecx, dword ptr [ebp - 8]","mov dword ptr [eax], edi","mov eax, dword ptr [ebp - 0x10]","mov dword ptr [ecx], eax","mov ecx, dword ptr [ebp - 4]","mov dword ptr [ecx], edx","pop edi","pop esi","mov eax, 1","pop ebx","mov esp, ebp","pop ebp","ret 0x30","pop edi","pop esi","xor eax, eax","pop ebx","mov esp, ebp","pop ebp","ret 0x30"],"note":"4\u00d74 \u8868\u547d\u4e2d\u5206\u6d3e\u4f53\uff08[[rec+0x190]+0x5ac]==\u4e8b\u4ef6\u5b50\u7801\u00b7\u51fa\u56db\u53c2 {rec+4,\u8ba2\u5355 id,\u76ee\u6807,\u65d7}\u00b7\u8bed\u4e49\u540d\u5f85\u9489\uff1a\u7ed3\u6784\u7c7b\u6bd4 e0213 0x30064 \u81c2 rec+0x190 \u57df\uff09"},"0x6f1ccf30":{"va":"0x6f1ccf30","end":"0x6f1ccf63","count":17,"sha16":"39edccb781e1451e","seq":["push ebp","mov ebp, esp","push dword ptr [ebp + 8]","call 0x6f1c3330","mov ecx, eax","call 0x6f23de10","lea ecx, [eax + 0x98]","call 0x6f039860","mov ecx, dword ptr [ebp + 0xc]","mov edx, 1","shl edx, cl","and eax, edx","neg eax","sbb eax, eax","neg eax","pop ebp","ret 8"],"note":"\u73a9\u5bb6\u5173\u7cfb\u63a9\u7801\u4f4d\u6d4b\u8bd5\uff08[player+0x98]>>bit)&1\u00b7bit=byte [player+0x30]\u00b7\u63a9\u7801\u5b57\u6bb5\u8bed\u4e49\u540d\u5f85\u9489"},"0x6f2724c0":{"va":"0x6f2724c0","end":"0x6f2724c7","count":2,"sha16":"90cab353dad15ba5","seq":["mov eax, dword ptr [ecx + 0x1e4]","ret"],"note":"\u9009\u96c6\u5bf9\u8c61 +0x1e4 getter"},"0x6f272380":{"va":"0x6f272380","end":"0x6f272387","count":2,"sha16":"a96e2a6f32770961","seq":["mov eax, dword ptr [ecx + 0x1e0]","ret"],"note":"\u9009\u96c6\u5bf9\u8c61 +0x1e0 getter"},"0x6f2725e0":{"va":"0x6f2725e0","end":"0x6f2725f5","count":8,"sha16":"f3b87a16171c8084","seq":["mov ecx, dword ptr [ecx + 0x20c]","test ecx, ecx","jne 0x6f2725ed","xor eax, eax","ret","push 0","call 0x6f272910","ret"],"note":"\u9009\u96c6\u5bf9\u8c61 +0x20c \u53d6\u4e3b\u5355\u4f4d\uff08e0213 join\uff09"},"0x6f38f300":{"va":"0x6f38f300","end":"0x6f38f35d","count":35,"sha16":"974a65f54107d161","seq":["push ebp","mov ebp, esp","push ecx","push ebx","push esi","mov eax, ecx","xor ebx, ebx","push edi","mov dword ptr [ebp - 4], eax","mov edi, edi","xor esi, esi","mov eax, dword ptr [eax + 0x154]","push 1","mov eax, dword ptr [eax + esi + 8]","mov edi, dword ptr [ebx + eax]","mov ecx, edi","call 0x6f0bb4e0","mov eax, dword ptr [edi]","mov ecx, edi","mov dword ptr [edi + 0x90], 0","call dword ptr [eax + 0x64]","mov eax, dword ptr [ebp - 4]","add esi, 0x10","mov dword ptr [edi + 0x190], 0","cmp esi, 0x30","jb 0x6f38f312","add ebx, 4","cmp ebx, 0x10","jb 0x6f38f310","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret"],"note":"[CGameUI+0x3c8] \u547d\u4ee4\u680f\u57df\u4f53\uff08e0333 join\uff09"},"0x6f350bb0":{"va":"0x6f350bb0","end":"0x6f350bc5","count":8,"sha16":"566286843ad1ee1e","seq":["push ebp","mov ebp, esp","mov ecx, dword ptr [ecx + 0x1b4]","xor eax, eax","cmp ecx, dword ptr [ebp + 8]","sete al","pop ebp","ret 4"],"note":"\u6a21\u5f0f\u542f\u7528\u6001\u6821\u9a8c\uff08e0335 join\uff09"},"0x6f154da0":{"va":"0x6f154da0","end":"0x6f154dd6","count":15,"sha16":"aa30fa84ec57ba1d","seq":["push ebp","mov ebp, esp","push ecx","call dword ptr [0x6f94e1d8]","movd xmm0, eax","cvtdq2pd xmm0, xmm0","shr eax, 0x1f","addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]","cvtpd2ps xmm0, xmm0","mulss xmm0, dword ptr [0x6f956678]","movss dword ptr [ebp - 4], xmm0","fld dword ptr [ebp - 4]","mov esp, ebp","pop ebp","ret"],"note":"GetTickCount\u00d70.001f \u5355\u8c03\u79d2\uff08E-0165 join\uff09"},"0x6f1bbf60":{"va":"0x6f1bbf60","end":"0x6f1bbfa2","count":30,"sha16":"eba754cb78cf2116","seq":["push esi","push edi","mov edi, ecx","xor esi, esi","cmp dword ptr [edi + 4], esi","jbe 0x6f1bbf89","jmp 0x6f1bbf70","lea ecx, [ecx]","mov eax, dword ptr [edi + 8]","mov ecx, dword ptr [eax + esi*4]","test ecx, ecx","je 0x6f1bbf83","dec dword ptr [ecx + 4]","jne 0x6f1bbf83","mov eax, dword ptr [ecx]","call dword ptr [eax]","inc esi","cmp esi, dword ptr [edi + 4]","jb 0x6f1bbf70","mov eax, dword ptr [edi + 8]","pop edi","pop esi","test eax, eax","je 0x6f1bbfa1","push 0","push -2","push 0x6fb82838","push eax","call 0x6f1205ce","ret"],"note":"\u5feb\u7167\u91ca\u653e\u539f\u8bed"},"0x6f037810":{"va":"0x6f037810","end":"0x6f03783e","count":16,"sha16":"612d2483f48de825","seq":["mov edx, dword ptr [ecx + 0x10]","mov ecx, dword ptr [ecx + 0xc]","call 0x6f037350","test eax, eax","je 0x6f03783b","xor ecx, ecx","cmp dword ptr [eax + 0xc], 0x2b61676c","cmove ecx, eax","test ecx, ecx","je 0x6f03783b","cmp dword ptr [ecx + 0x20], 0","jne 0x6f03783b","mov eax, 1","ret","xor eax, eax","ret"],"note":"E-0309 IsLiveAgile \u95e8"},"0x6f1c3330":{"va":"0x6f1c3330","end":"0x6f1c333e","count":6,"sha16":"89021ca73042b681","seq":["push ebp","mov ebp, esp","mov eax, dword ptr [ebp + 8]","mov eax, dword ptr [ecx + eax*4 + 0x58]","pop ebp","ret 4"],"note":"CGameState \u6309\u73a9\u5bb6\u69fd\u53d6 CPlayerWar3*"},"0x6f0576f0":{"va":"0x6f0576f0","end":"0x6f057787","count":64,"sha16":"26f51df341f20ec5","seq":["push ebp","mov ebp, esp","sub esp, 8","mov dword ptr [ebp - 4], ecx","xor ecx, ecx","push edi","call 0x6f04efb0","mov edi, eax","test edi, edi","je 0x6f057780","push ebx","mov ebx, edi","and ebx, 7","push esi","push 0","lea esi, [ebx + ebx*2]","lea eax, [esi*4 + 0x6fbb8820]","mov ecx, eax","mov dword ptr [ebp - 8], eax","call 0x6f157840","mov ecx, dword ptr [esi*4 + 0x6fbb8888]","test ecx, ecx","jle 0x6f05773c","nop","cmp dword ptr [ecx + 0xc], edi","je 0x6f05774f","mov ecx, dword ptr [ecx + 8]","test ecx, ecx","jg 0x6f057730","mov ecx, dword ptr [ebp - 8]","push 0","call 0x6f158460","pop esi","pop ebx","xor eax, eax","pop edi","mov esp, ebp","pop ebp","ret","mov edx, dword ptr [ebp - 4]","call 0x6f05ade0","mov esi, eax","cmp ebx, -1","je 0x6f057777","cmp ebx, 8","sbb eax, eax","and ebx, 7","inc eax","push eax","lea eax, [ebx + ebx*2]","lea ecx, [eax*4 + 0x6fbb8820]","call 0x6f158460","mov eax, esi","pop esi","pop ebx","pop edi","mov esp, ebp","pop ebp","ret","xor eax, eax","pop edi","mov esp, ebp","pop ebp","ret"],"note":"\u952e\u6001/\u6a21\u6001\u7a97\u67e5\u8be2\uff08e0325/e0213 join\u00b7\u53c2\u6570\u4e1a\u52a1\u540d\u672a\u8bc1\uff09"},"0x6f37a570":{"va":"0x6f37a570","end":"0x6f37a5e5","count":47,"sha16":"d0fde67370054893","seq":["push ebp","mov ebp, esp","push ecx","mov eax, dword ptr [0x6fbe4238]","push ebx","mov ebx, edx","push esi","mov esi, ecx","test eax, eax","je 0x6f37a5dd","cmp dword ptr [eax + 0x3e0], 0","je 0x6f37a5dd","call 0x6f372b90","test esi, esi","je 0x6f37a5dd","push edi","mov edi, dword ptr [ebp + 8]","test ebx, ebx","jne 0x6f37a5a1","test edi, edi","je 0x6f37a5dc","xor edx, edx","lea ecx, [edx + 1]","call 0x6f34f3a0","mov ecx, dword ptr [eax + 0x3bc]","call 0x6f364c30","xor esi, esi","mov dword ptr [ebp - 4], eax","mov ecx, dword ptr [eax + 4]","mov dword ptr [ebp + 8], ecx","test ecx, ecx","je 0x6f37a5dc","mov ecx, dword ptr [eax + 8]","mov edx, ebx","push edi","mov ecx, dword ptr [ecx + esi*4]","call 0x6f37a400","mov eax, dword ptr [ebp - 4]","inc esi","cmp esi, dword ptr [ebp + 8]","jb 0x6f37a5c5","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4"],"note":"\u95ea\u9009\u5708\u57df\u952e\u6001\u4f53\uff08[CGameUI+0x3bc]\u00b7e0264 join\uff09"},"0x6f2529a0":{"va":"0x6f2529a0","end":"0x6f252a0e","count":28,"sha16":"e957c1b16ec4dc1f","seq":["push ebp","mov ebp, esp","push -1","push 0x6f8c9528","mov eax, dword ptr fs:[0]","push eax","sub esp, 0x18","mov eax, dword ptr [0x6fb6a774]","xor eax, ebp","push eax","lea eax, [ebp - 0xc]","mov dword ptr fs:[0], eax","mov dword ptr [ebp - 0x20], 0","mov dword ptr [ebp - 0x1c], 0xa0066","mov dword ptr [ebp - 0x18], 0","mov dword ptr [ebp - 0x14], 2","mov word ptr [ebp - 0x10], 0x66","mov dword ptr [ebp - 0x24], 0x6f9732d0","xor edx, edx","mov dword ptr [ebp - 4], 0","lea ecx, [ebp - 0x24]","call 0x6f24e680","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","mov esp, ebp","pop ebp","ret"],"note":"\u4e8b\u4ef6\u53d1\u9001\u4f53 0xa0066\uff08e0213 join\uff09"},"0x6f252a10":{"va":"0x6f252a10","end":"0x6f252a7e","count":28,"sha16":"92ebaced2fef5ebf","seq":["push ebp","mov ebp, esp","push -1","push 0x6f8c9558","mov eax, dword ptr fs:[0]","push eax","sub esp, 0x18","mov eax, dword ptr [0x6fb6a774]","xor eax, ebp","push eax","lea eax, [ebp - 0xc]","mov dword ptr fs:[0], eax","mov dword ptr [ebp - 0x20], 0","mov dword ptr [ebp - 0x1c], 0xa0067","mov dword ptr [ebp - 0x18], 0","mov dword ptr [ebp - 0x14], 2","mov word ptr [ebp - 0x10], 0x67","mov dword ptr [ebp - 0x24], 0x6f9732dc","xor edx, edx","mov dword ptr [ebp - 4], 0","lea ecx, [ebp - 0x24]","call 0x6f24e7f0","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","mov esp, ebp","pop ebp","ret"],"note":"\u4e8b\u4ef6\u53d1\u9001\u4f53 0xa0067\uff08e0213 join\uff09"},"0x6f39c720":{"va":"0x6f39c720","end":"0x6f39c7da","count":66,"sha16":"6bd9d941e76650c7","seq":["push ebp","mov ebp, esp","sub esp, 0x10","mov eax, dword ptr [ebp + 0x28]","mov edx, dword ptr [ecx + 0x12c]","mov dword ptr [ebp - 0xc], eax","mov eax, dword ptr [ebp + 0x2c]","mov dword ptr [ebp - 4], eax","mov eax, dword ptr [ebp + 0x30]","mov dword ptr [ebp - 8], eax","mov eax, dword ptr [ebp + 0x34]","mov dword ptr [ebp - 0x10], eax","push ebx","push esi","push edi","test edx, edx","je 0x6f39c79d","lea esi, [edx*8 + 4]","add esi, dword ptr [ecx + 0x130]","mov ecx, dword ptr [esi - 8]","lea esi, [esi - 8]","dec edx","test ecx, ecx","je 0x6f39c799","cmp dword ptr [ecx + 0x94], 0","je 0x6f39c799","cmp dword ptr [ecx + 0x138], 0","je 0x6f39c799","mov eax, dword ptr [ecx + 0x190]","mov ebx, dword ptr [ebp + 0x18]","cmp dword ptr [eax + 0x5ac], ebx","jne 0x6f39c799","mov edi, dword ptr [eax + 8]","cmp edi, dword ptr [0x6fa4a5d8]","je 0x6f39c799","mov ebx, dword ptr [eax + 0x10]","cmp ebx, 0x40","jne 0x6f39c7a8","test edx, edx","jne 0x6f39c758","pop edi","pop esi","xor eax, eax","pop ebx","mov esp, ebp","pop ebp","ret 0x30","mov eax, dword ptr [eax + 4]","mov edx, dword ptr [ebp - 0xc]","push 0","mov dword ptr [edx], eax","mov eax, dword ptr [ebp - 4]","mov dword ptr [eax], edi","mov eax, dword ptr [ebp - 8]","mov dword ptr [eax], ebx","mov ecx, dword ptr [ecx + 0x190]","call 0x6f3986c0","mov ecx, dword ptr [ebp - 0x10]","pop edi","pop esi","pop ebx","mov dword ptr [ecx], eax","mov eax, 1","mov esp, ebp","pop ebp","ret 0x30"],"note":"\u5e27\u57df\u547d\u4e2d\u6d4b\u8bd5\u4f53\uff08[CGameUI+0x3c4]+0x148\u00b7slot3-arms join\uff09"},"0x6f69f5f0":{"va":"0x6f69f5f0","end":"0x6f69f710","count":89,"sha16":"c6701829b061f47f","seq":["push ebp","mov ebp, esp","push -1","push 0x6f92dc08","mov eax, dword ptr fs:[0]","push eax","sub esp, 0x34","push ebx","push esi","push edi","mov eax, dword ptr [0x6fb6a774]","xor eax, ebp","push eax","lea eax, [ebp - 0xc]","mov dword ptr fs:[0], eax","mov edi, edx","mov dword ptr [ebp - 0x18], edi","mov ebx, 0xc","cmp dword ptr [edi + 4], ebx","cmovb ebx, dword ptr [edi + 4]","mov dword ptr [ebp - 0x14], ebx","test ebx, ebx","je 0x6f69f6fe","mov dword ptr [ebp - 0x3c], 0","mov dword ptr [ebp - 0x38], 0xa0017","mov dword ptr [ebp - 0x34], 0","mov dword ptr [ebp - 0x30], 2","mov word ptr [ebp - 0x2c], 0x17","mov dword ptr [ebp - 0x40], 0x6f986dd0","mov dword ptr [ebp - 0x24], 0","mov dword ptr [ebp - 0x20], 0","mov dword ptr [ebp - 0x1c], 0","mov byte ptr [ebp - 0x28], cl","lea ecx, [ebp - 0x24]","push ebx","mov dword ptr [ebp - 4], 0","call 0x6f314730","xor esi, esi","test ebx, ebx","je 0x6f69f6de","xor ebx, ebx","lea ecx, [ecx]","mov eax, dword ptr [edi + 8]","mov edi, dword ptr [eax + esi*4]","test edi, edi","je 0x6f69f6d5","mov edx, dword ptr [edi + 0x10]","mov ecx, dword ptr [edi + 0xc]","call 0x6f037350","test eax, eax","je 0x6f69f6d5","xor ecx, ecx","cmp dword ptr [eax + 0xc], 0x2b61676c","cmove ecx, eax","test ecx, ecx","je 0x6f69f6d5","cmp dword ptr [ecx + 0x20], 0","jne 0x6f69f6d5","mov eax, dword ptr [ebp - 0x1c]","mov ecx, dword ptr [edi + 0xc]","mov dword ptr [ebx + eax], ecx","mov eax, dword ptr [ebp - 0x1c]","mov ecx, dword ptr [edi + 0x10]","mov dword ptr [ebx + eax + 4], ecx","add ebx, 8","mov edi, dword ptr [ebp - 0x18]","inc esi","cmp esi, dword ptr [ebp - 0x14]","jb 0x6f69f690","xor edx, edx","lea ecx, [ebp - 0x40]","call 0x6f699da0","mov eax, dword ptr [ebp - 0x1c]","test eax, eax","je 0x6f69f6fe","push 0","push -2","push 0x6fb8a9f4","push eax","call 0x6f1205ce","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret"],"note":"wire 0x17 UnitDefineControlGroup \u53d1\u9001\u5305\u88c5\uff08\u21920x6f699da0\u00b7e0210 join\uff09"}},"bodies":{"0x6f30e9a0":{"va":"0x6f30e9a0","end":"0x6f30e9bd","count":8,"sha16":"1c01b1bab5e019ab","note":"e0213 29B/8 \u5bf9\u5408\u00b7\u5728\u5c40\u95e8"},"0x6f635190":{"va":"0x6f635190","end":"0x6f6351bb","count":14,"sha16":"bb763a49618d7929","note":"e0213 43B/14 \u5bf9\u5408\u00b7\u975e\u8fdb\u884c\u5c40\u6001\u95e8"},"0x6f24a530":{"va":"0x6f24a530","end":"0x6f24a5c3","count":61,"sha16":"e45f8dc757bc83e9","note":"e0340 147B \u5bf9\u5408\u00b7TRef \u69fd\u53d6"},"0x6f1bde60":{"va":"0x6f1bde60","end":"0x6f1bdeb9","count":43,"sha16":"725cda82a8048ea6","note":"e0340 89B \u5bf9\u5408\u00b7\u5f15\u7528 append"},"0x6f34dae0":{"va":"0x6f34dae0","end":"0x6f34db72","count":51,"sha16":"6c72fdfc61b627c8","note":"e0340 146B \u5bf9\u5408\u00b7\u5bf9\u8c61\u4f4d\u7f6e\u2192\u76f8\u673a\u8ddf\u968f\u4f53"},"0x6f33b410":{"va":"0x6f33b410","end":"0x6f33b41a","count":2,"sha16":"342890d582aaa9ad","note":"thunk\u21920x6f33bc20 \u5217\u70b9\u51fb\u97f3"},"0x6f275ed0":{"va":"0x6f275ed0","end":"0x6f275edf","count":5,"sha16":"2f55d76c75a743b6","note":"thunk\u21920x6f275d90 \u9009\u96c6\u5feb\u7167"},"0x6f34e100":{"va":"0x6f34e100","end":"0x6f34e10f","count":5,"sha16":"7fe150e4538dfbc3","note":"R577 \u65e2\u9489\u00b7CGameUI+0x3dc \u8f6c\u53d1\u8584\u58f3"},"0x6f3756a0":{"va":"0x6f3756a0","end":"0x6f375808","count":150,"sha16":"8dd52e9c27d3aa94","note":"e0213 360B/150 \u5bf9\u5408\u00b7CSelectMode slot3 \u4e8b\u4ef6\u8def\u7531\u5668"}},"callers_contain":[["0x6f3757c7","0x6f3756a0","0x6f375808"],["0x6f3a1cf8","0x6f3a1cb0","0x6f3a1d03"],["0x6f3a206d","0x6f3a1f30","0x6f3a2095"]],"e5":{"0x6f3998d0":{"va":"0x6f3998d0","end":"0x6f399afa","count":208,"sha16":"b8efa192055dd838","seq":["push ebp","mov ebp, esp","sub esp, 0x18","mov eax, ecx","mov dword ptr [ebp - 0x18], 0xdddddddd","mov dword ptr [ebp - 4], eax","lea ecx, [ebp - 0x18]","push ebx","push esi","mov eax, dword ptr [eax + 0x24]","inc eax","mov dword ptr [ebp - 0xc], eax","lea eax, [ebp - 0x14]","mov esi, eax","mov dword ptr [ebp - 0x14], eax","not esi","push edi","mov dword ptr [ebp - 0x10], esi","call 0x6f3b6290","xor edi, edi","mov dword ptr [ebp - 0x10], esi","lea ecx, [ebp - 0x14]","mov ebx, 4","mov dword ptr [ebp - 0x18], ebx","mov dword ptr [ebp - 0x14], ecx","cmp dword ptr [ebp - 0xc], edi","jbe 0x6f399987","xor edx, edx","mov dword ptr [ebp - 8], edx","mov edi, edi","mov eax, dword ptr [ebp - 4]","mov eax, dword ptr [eax + 0x1c]","mov esi, dword ptr [edx + eax + 8]","test esi, esi","jle 0x6f39997b","lea edx, [ebx + esi]","mov ebx, dword ptr [edx]","test ebx, ebx","je 0x6f399963","mov ecx, dword ptr [edx + 4]","test ecx, ecx","jg 0x6f399942","not ecx","jmp 0x6f399949","mov eax, edx","sub eax, dword ptr [ebx + 4]","add ecx, eax","mov dword ptr [ecx], ebx","mov ecx, dword ptr [edx]","mov eax, dword ptr [edx + 4]","mov dword ptr [ecx + 4], eax","mov dword ptr [edx], 0","mov dword ptr [edx + 4], 0","mov ecx, dword ptr [ebp - 0x14]","mov dword ptr [edx], ecx","mov eax, dword ptr [ecx + 4]","mov dword ptr [edx + 4], eax","mov dword ptr [ecx + 4], esi","mov ecx, edx","mov ebx, dword ptr [ebp - 0x18]","mov edx, dword ptr [ebp - 8]","mov dword ptr [ebp - 0x14], ecx","jmp 0x6f399920","inc edi","add edx, 0xc","mov dword ptr [ebp - 8], edx","cmp edi, dword ptr [ebp - 0xc]","jb 0x6f399920","mov ebx, dword ptr [ebp - 4]","mov esi, dword ptr [ebp + 8]","push esi","lea ecx, [ebx + 0x14]","call 0x6f3b02f0","test esi, esi","je 0x6f399a12","xor edx, edx","mov dword ptr [ebp - 8], esi","mov dword ptr [ebp - 0xc], edx","mov eax, esi","mov edi, dword ptr [ebx + 0x1c]","add edi, edx","cmp dword ptr [edi], 4","je 0x6f399a03","lea ebx, [edi + 4]","mov ecx, dword ptr [ebx + 4]","test ecx, ecx","jle 0x6f3999ed","mov eax, dword ptr [edi]","add eax, ecx","mov esi, dword ptr [eax]","test esi, esi","je 0x6f3999b1","mov edx, dword ptr [eax + 4]","test edx, edx","jg 0x6f3999cd","not edx","jmp 0x6f3999d4","mov ecx, eax","sub ecx, dword ptr [esi + 4]","add edx, ecx","mov dword ptr [edx], esi","mov edx, dword ptr [eax]","mov ecx, dword ptr [eax + 4]","mov dword ptr [edx + 4], ecx","mov dword ptr [eax], 0","mov dword ptr [eax + 4], 0","jmp 0x6f3999b1","mov edx, dword ptr [ebp - 0xc]","mov eax, dword ptr [ebp - 8]","mov dword ptr [ebx], ebx","not ebx","mov dword ptr [edi + 8], ebx","mov ebx, dword ptr [ebp - 4]","mov dword ptr [edi], 4","add edx, 0xc","dec eax","mov dword ptr [ebp - 0xc], edx","mov dword ptr [ebp - 8], eax","jne 0x6f3999a4","mov esi, dword ptr [ebp + 8]","lea eax, [esi - 1]","mov dword ptr [ebx + 0x24], eax","jmp 0x6f399a20","lea ebx, [ebx]","mov edx, dword ptr [ebp - 0x10]","test edx, edx","jle 0x6f399ac0","mov eax, dword ptr [edx]","and eax, dword ptr [ebx + 0x24]","lea ecx, [eax + eax*2]","mov eax, dword ptr [ebx + 0x1c]","mov esi, dword ptr [eax + ecx*4]","lea ebx, [eax + ecx*4]","add esi, edx","mov edi, dword ptr [esi]","test edi, edi","je 0x6f399a6d","mov ecx, dword ptr [esi + 4]","test ecx, ecx","jg 0x6f399a4f","not ecx","jmp 0x6f399a56","mov eax, esi","sub eax, dword ptr [edi + 4]","add ecx, eax","mov dword ptr [ecx], edi","mov ecx, dword ptr [esi]","mov eax, dword ptr [esi + 4]","mov dword ptr [ecx + 4], eax","mov dword ptr [esi], 0","mov dword ptr [esi + 4], 0","mov ecx, dword ptr [ebx + 4]","mov dword ptr [esi], ecx","mov eax, dword ptr [ecx + 4]","mov dword ptr [esi + 4], eax","mov dword ptr [ecx + 4], edx","mov dword ptr [ebx + 4], esi","mov ebx, dword ptr [ebp - 4]","jmp 0x6f399a20","test edx, edx","jle 0x6f399ac0","mov esi, dword ptr [ebp - 0x18]","add esi, edx","mov edi, dword ptr [esi]","test edi, edi","je 0x6f399a83","mov ecx, dword ptr [esi + 4]","test ecx, ecx","jg 0x6f399a9d","not ecx","jmp 0x6f399aa4","mov eax, esi","sub eax, dword ptr [edi + 4]","add ecx, eax","mov dword ptr [ecx], edi","mov ecx, dword ptr [esi]","mov eax, dword ptr [esi + 4]","mov dword ptr [ecx + 4], eax","mov dword ptr [esi], 0","mov dword ptr [esi + 4], 0","mov edx, dword ptr [ebp - 0x10]","jmp 0x6f399a83","mov ecx, dword ptr [ebp - 0x14]","pop edi","pop esi","pop ebx","test ecx, ecx","je 0x6f399af4","test edx, edx","jg 0x6f399ae1","not edx","mov dword ptr [edx], ecx","mov eax, dword ptr [ebp - 0x14]","mov ecx, dword ptr [ebp - 0x10]","mov dword ptr [eax + 4], ecx","mov esp, ebp","pop ebp","ret 4","lea eax, [ebp - 0x14]","sub eax, dword ptr [ecx + 4]","add edx, eax","mov dword ptr [edx], ecx","mov eax, dword ptr [ebp - 0x14]","mov ecx, dword ptr [ebp - 0x10]","mov dword ptr [eax + 4], ecx","mov esp, ebp","pop ebp","ret 4"],"note":"\u63a9\u7801\u54c8\u5e0c\u5bb9\u5668\u518d\u6563\u5217\u6269\u5bb9\uff08\u65e7\u6876\u5168\u6458\u94fe\u2192FUN_6f3b02f0 \u6269\u5bb9\u2192\u65b0\u6876\u521d\u59cb\u5316\u2192\u952e&[this+0x24] \u518d\u6563\u5217\uff09","calls":{"0x6f3b6290":["0x6f3998fc"],"0x6f3b02f0":["0x6f399991"]},"callers":["0x6f39e509"],"ins_at":{"0x6f399a15":["mov dword ptr [ebx + 0x24], eax","jmp 0x6f399a20","lea ebx, [ebx]","mov edx, dword ptr [ebp - 0x10]","test edx, edx","jle 0x6f399ac0"],"0x6f399a2d":["and eax, dword ptr [ebx + 0x24]","lea ecx, [eax + eax*2]","mov eax, dword ptr [ebx + 0x1c]","mov esi, dword ptr [eax + ecx*4]","lea ebx, [eax + ecx*4]","add esi, edx"]}},"0x6f3b02f0":{"va":"0x6f3b02f0","end":"0x6f3b03e5","count":97,"sha16":"8addca55b6eeba94","seq":["push ebp","mov ebp, esp","sub esp, 8","push ebx","mov ebx, dword ptr [ebp + 8]","push esi","push edi","mov edi, ecx","mov eax, dword ptr [edi + 4]","cmp ebx, eax","jbe 0x6f3b037d","cmp ebx, dword ptr [edi]","jbe 0x6f3b0332","mov esi, dword ptr [edi + 0xc]","test esi, esi","jne 0x6f3b0318","push ebx","call 0x6f38e420","mov esi, eax","xor edx, edx","mov eax, ebx","div esi","mov ecx, ebx","test edx, edx","je 0x6f3b032a","mov ecx, esi","sub ecx, edx","add ecx, ebx","push ecx","mov ecx, edi","call 0x6f3a8c00","mov eax, dword ptr [edi + 4]","cmp eax, ebx","jae 0x6f3b03d9","lea edx, [eax + eax*2]","mov esi, ebx","shl edx, 2","sub esi, eax","mov ecx, dword ptr [edi + 8]","add ecx, edx","je 0x6f3b036b","lea eax, [ecx + 4]","mov dword ptr [eax], 0","mov dword ptr [eax + 4], 0","mov dword ptr [eax], eax","not eax","mov dword ptr [ecx], 0xdddddddd","mov dword ptr [ecx + 8], eax","add edx, 0xc","dec esi","jne 0x6f3b0347","mov dword ptr [edi + 4], ebx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4","jae 0x6f3b03d9","lea eax, [ebx + ebx*2]","shl eax, 2","mov dword ptr [ebp - 4], eax","mov esi, dword ptr [edi + 8]","add esi, eax","mov ecx, esi","call 0x6f3b6290","mov edx, dword ptr [esi + 4]","test edx, edx","je 0x6f3b03c7","mov ecx, dword ptr [esi + 8]","test ecx, ecx","jg 0x6f3b03a6","not ecx","jmp 0x6f3b03ae","lea eax, [esi + 4]","sub eax, dword ptr [edx + 4]","add ecx, eax","mov dword ptr [ecx], edx","mov ecx, dword ptr [esi + 4]","mov eax, dword ptr [esi + 8]","mov dword ptr [ecx + 4], eax","mov dword ptr [esi + 4], 0","mov dword ptr [esi + 8], 0","mov eax, dword ptr [ebp - 4]","inc ebx","add eax, 0xc","mov dword ptr [ebp - 4], eax","cmp ebx, dword ptr [edi + 4]","jb 0x6f3b0388","mov ebx, dword ptr [ebp + 8]","mov dword ptr [edi + 4], ebx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4"],"note":"\u6876\u69fd\u8ba1\u6570\u8c03\u6574\u539f\u8bed\uff08\u6536\u7f29\u81c2\u9010\u69fd\u6e05\u7406\uff0f\u6269\u5bb9\u81c2\u6309\u7c92\u5ea6\u5bf9\u9f50\u91cd\u5206\u914d\uff0f\u589e\u957f\u81c2\u9010\u69fd\u521d\u59cb\u5316\uff09","calls":{"0x6f38e420":["0x6f3b0311"],"0x6f3a8c00":["0x6f3b032d"],"0x6f3b6290":["0x6f3b038f"]},"callers":["0x6f399991","0x6f39b848"],"ins_at":{"0x6f3b0309":["mov esi, dword ptr [edi + 0xc]","test esi, esi","jne 0x6f3b0318","push ebx","call 0x6f38e420","mov esi, eax"],"0x6f3b031c":["div esi","mov ecx, ebx","test edx, edx","je 0x6f3b032a","mov ecx, esi","sub ecx, edx"]}},"0x6f3b6290":{"va":"0x6f3b6290","end":"0x6f3b62d3","count":29,"sha16":"e298824f41988179","seq":["push esi","push edi","mov edi, ecx","mov edx, dword ptr [edi + 8]","test edx, edx","jle 0x6f3b62d0","mov eax, dword ptr [edi]","add eax, edx","mov esi, dword ptr [eax]","test esi, esi","je 0x6f3b6294","mov edx, dword ptr [eax + 4]","test edx, edx","jg 0x6f3b62b0","not edx","jmp 0x6f3b62b7","mov ecx, eax","sub ecx, dword ptr [esi + 4]","add edx, ecx","mov dword ptr [edx], esi","mov edx, dword ptr [eax]","mov ecx, dword ptr [eax + 4]","mov dword ptr [edx + 4], ecx","mov dword ptr [eax], 0","mov dword ptr [eax + 4], 0","jmp 0x6f3b6294","pop edi","pop esi","ret"],"note":"\u6876\u94fe\u8282\u70b9\u9010\u4e2a\u6458\u9664\u6e05\u96f6\u539f\u8bed","calls":{},"callers":["0x6f37e2a4","0x6f385743","0x6f38599c","0x6f385de8","0x6f386113","0x6f389b17","0x6f38ee9e","0x6f3998fc","0x6f39b85d","0x6f39be57","0x6f3a8c25","0x6f3a8ce7","0x6f3b038f","0x6f947dbe"],"ins_at":{}},"0x6f38e420":{"va":"0x6f38e420","end":"0x6f38e459","count":21,"sha16":"aa7b38e313beb429","seq":["push ebp","mov ebp, esp","mov eax, dword ptr [ebp + 8]","cmp eax, 0x15","jae 0x6f38e449","lea ecx, [eax - 1]","and ecx, eax","je 0x6f38e43b","mov eax, ecx","lea ecx, [eax - 1]","and ecx, eax","jne 0x6f38e432","mov ecx, 1","cmp eax, ecx","cmovb eax, ecx","pop ebp","ret 4","mov dword ptr [ecx + 0xc], 0x15","mov eax, 0x15","pop ebp","ret 4"],"note":"\u6269\u5bb9\u7c92\u5ea6\u9009\u53d6\uff08\u4e0b\u53d6 2 \u7684\u5e42\u00b7\u5c01\u9876 0x15 \u5e76\u5199\u56de [this+0xc]\uff09","calls":{},"callers":["0x6f3ad7d1","0x6f3b0311"],"ins_at":{}}},"lock":{"refs349c":[".text:0x6f1595c1",".text:0x6f15969f",".text:0x6f159735",".text:0x6f159b05",".text:0x6f159cfb",".text:0x6f159d9f",".text:0x6f159df3"],"refs34a0":[".text:0x6f15965d",".text:0x6f159715",".text:0x6f159801",".text:0x6f159c41",".text:0x6f159d4d",".text:0x6f159db8",".text:0x6f159e04"],"hosts":[{"va":"0x6f1595c0","end":"0x6f159668","count":49,"sha16":"d78a751fe21ab8db","leave":[["0x6f159661","call dword ptr [0x6f94e284]"]],"unit_sites":[["0x6f1595c0","mov ecx, 0x6fbe349c"]],"note":"OsCall \u961f\u5217\u9879\u6e05\u7406\u4f53\uff1aCloseHandle\uff0bdelete \u91ca\u653e"},{"va":"0x6f159670","end":"0x6f15972f","count":61,"sha16":"de7b2fc8d799f96e","leave":[["0x6f159719","call dword ptr [0x6f94e284]"]],"unit_sites":[["0x6f15969e","mov ecx, 0x6fbe349c"]],"note":"OsCall \u6302\u63a5\u5bf9\u8c61 dtor\uff1aR577 \u65e2\u9489\u00b7cdf0 \u8c03\u7528"},{"va":"0x6f159730","end":"0x6f15980f","count":69,"sha16":"bb293fd6e0c7de8a","leave":[["0x6f159805","call dword ptr [0x6f94e284]"]],"unit_sites":[["0x6f159734","mov ecx, 0x6fbe349c"]],"note":"calldump.log \u7ebf\u7a0b\u6302\u8d77\u8f6c\u50a8\u4f53\uff1afopen/fprintf/SuspendThread\u00b7\u96f6 E8"},{"va":"0x6f159b00","end":"0x6f159c55","count":110,"sha16":"a7e80d2c9175372d","leave":[["0x6f159c4b","call dword ptr [0x6f94e284]"]],"unit_sites":[["0x6f159b04","mov ecx, 0x6fbe349c"]],"note":"\u7ebf\u7a0b\u767b\u8bb0\u4f53\uff1aGetCurrentThread/DuplicateHandle\u00b7OsCall.cpp \u65ad\u8a00\u4e32\u00b7\u683c\u5f0f\u4e32 %s [%u]"},{"va":"0x6f159c60","end":"0x6f159dc5","count":106,"sha16":"54a6186bec0da3b7","leave":[["0x6f159d57","call dword ptr [0x6f94e284]"],["0x6f159dbc","call dword ptr [0x6f94e284]"]],"unit_sites":[["0x6f159cfa","mov ecx, 0x6fbe349c"],["0x6f159d9e","mov ecx, 0x6fbe349c"]],"note":"OsCall \u8c03\u5ea6\u961f\u5217\u88c5\u5165\u4f53\uff1a\u4e24\u6bb5\u4e34\u754c\u533a\u00b7eh ctor \u8fed\u4ee3\u5668 0x6f771ab4\u00b7OsCall.cpp \u65ad\u8a00\u4e32"},{"va":"0x6f159dd0","end":"0x6f159e11","count":21,"sha16":"85e306da4133c0d6","leave":[["0x6f159e08","call dword ptr [0x6f94e284]"]],"unit_sites":[["0x6f159df2","mov ecx, 0x6fbe349c"]],"note":"OsCall \u961f\u5217\u5f39\u51fa\u4f53\uff1a\u8ba1\u6570 [0x6fbe34bc] \u95e8"}],"strs":[["0x6f15963c","delete"],["0x6f159708","delete"],["0x6f159740","calldump.log"],["0x6f159772","14:40:27"],["0x6f159777","Feb 11 2016"],["0x6f159b71","delete"],["0x6f159b83","W32\\OsCall.cpp"],["0x6f159bdf","%s [%u]"],["0x6f159c90","W32\\OsCall.cpp"]],"f157790_sites":[["0x6f157ed5","0x6f157ed0","0x6fbe0c4c"],["0x6f157f25","0x6f157f20","0x6fbe2074"],["0x6f1581c5","0x6f1581c0","0x6fbdac08"],["0x6f1581f5","0x6f1581f0","0x6fbdac08"],["0x6f1595c5","0x6f1595c0","0x6fbe349c"],["0x6f1596a3","0x6f159670","0x6fbe349c"],["0x6f159739","0x6f159730","0x6fbe349c"],["0x6f159b0a","0x6f159b00","0x6fbe349c"],["0x6f159d06","0x6f159c60","0x6fbe349c"],["0x6f159da3","0x6f159c60","0x6fbe349c"],["0x6f159df7","0x6f159dd0","0x6fbe349c"],["0x6f1603a4","0x6f160390","0x6fbe34e8"],["0x6f161386","0x6f161340","0x6fbe34e8"]],"f157790_by_unit":{"0x6fbe0c4c":["0x6f157ed5"],"0x6fbe2074":["0x6f157f25"],"0x6fbdac08":["0x6f1581c5","0x6f1581f5"],"0x6fbe349c":["0x6f1595c5","0x6f1596a3","0x6f159739","0x6f159b0a","0x6f159d06","0x6f159da3","0x6f159df7"],"0x6fbe34e8":["0x6f1603a4","0x6f161386"]},"f158e90_sites":["0x6f158ba7","0x6f158e2a","0x6f158f3a","0x6f1590bb","0x6f1596ba","0x6f159cc0"],"f158e90_refs":[".text:0x6f158ba7",".text:0x6f158e2a",".text:0x6f158f3a",".text:0x6f1590bb",".text:0x6f1596ba",".text:0x6f159cc0"],"iat_counts":{"0x6f94e268":7,"0x6f94e280":67,"0x6f94e284":98,"0x6f94e288":15,"0x6f94e1a0":2},"iat_names":{"0x6f94e268":"KERNEL32.dll!InitializeCriticalSection","0x6f94e280":"KERNEL32.dll!EnterCriticalSection","0x6f94e284":"KERNEL32.dll!LeaveCriticalSection","0x6f94e288":"KERNEL32.dll!DeleteCriticalSection","0x6f94e1a0":"KERNEL32.dll!InterlockedExchange"},"redone":{"0x6f157790":{"va":"0x6f157790","end":"0x6f1577db","count":30,"sha16":"37903561d8a88224"},"0x6f158e90":{"va":"0x6f158e90","end":"0x6f158ec4","count":21,"sha16":"00e054df6742643f"}}},"e4":{"va":"0x6f3aa414","end":"0x6f3aa532","count":87,"sha16":"2b05f5f1998df35f"},"e6":{"va":"0x6f67dc40","end":"0x6f67e21a","count":486,"sha16":"5f5d739221a8eae1","bytes":1498,"strs":[["0x6f67dcb2","MagicImmunesResistDamage"],["0x6f67dcb7","Misc"],["0x6f67e052","EtherealDamageBonusAlly"],["0x6f67e057","Misc"]]},"tokens":[["docs/evidence/e0328.md","\u589e\u8865\u4e94\u5341\u4e8c\uff082026-12-19 R577 BATTLE-CINEGATE-EV6"],["docs/evidence/e0328.md","[0x6f376360,0x6f376cf6) 2454B/746"],["docs/evidence/e0328.md","\u6cbf\u7559\u79fb\u4ea4\uff08R578 \u8d77\u00b7\u6309\u9700\u57df\u7a97\uff09"],["docs/evidence/e0328.md","EvtSched \u5168\u5c40\u9501\u5355\u5143\u6302\u63a5\u5bf9\u8c61 dtor"],["docs/evidence/e0213.md","0x40060064\u2192FUN_6f376360\uff0f0x40060066\u2192FUN_6f376c60"],["docs/evidence/e0213.md","FUN_6f33b410\uff1d\u5217\u70b9\u51fb\u97f3"],["docs/evidence/e0213.md","FUN_6f30e9a0\uff1d\u5728\u5c40\u95e8"],["docs/evidence/e0213.md","FUN_6f037810\uff1dE-0309 IsLiveAgile \u95e8"],["docs/evidence/e0213.md","UI \u57df realize \u603b\u5206\u6d3e\u4f53"],["docs/evidence/e0213.md","FUN_6f635190\uff1d\u975e\u8fdb\u884c\u5c40\u6001\u95e8"],["docs/evidence/e0213.md","\u8ba2\u5355 id==0xd0020\u2192FUN_6f2529a0"],["docs/evidence/e0262.md","\u7ec4\u5206\u914d\uff08DefineControlGroup\uff09UI \u5199\u65b9"],["docs/evidence/e0262.md","\u7ec4\u5524\u56de\uff08SelectControlGroup\uff09UI \u5199\u65b9"],["docs/evidence/e0262.md","18KB \u4f53 dump \u5728\u6863"],["docs/evidence/e0210.md","0x6f699da0\u21920x17 UnitDefineControlGroup"],["docs/evidence/e0336.md","CUnit vt+0x13c\uff1dFUN_6f671fc0"],["docs/evidence/e0340.md","\u5bf9\u8c61\u4f4d\u7f6e\u2192\u76f8\u673a\u8ddf\u968f\u4f53"],["docs/evidence/e0340.md","slot59"],["docs/evidence/e0310.md","HeroSkill"],["docs/evidence/e0335.md","\u9009\u62e9\u5e26\u516c\u5171\u52a9\u624b"],["docs/evidence/e0335.md","\u67e5\u542f\u7528\u6001"],["docs/evidence/e0250.md","FUN_6f1ccf30 \u6821\u9a8c"],["docs/evidence/e0165.md","GetTickCount/1000.0f"],["docs/evidence/e0264.md","FUN_6f668670"],["evidence/summaries/e0067-netstore.txt","6f157790"],["docs/tracks/tr-battle.md","R577\uff082026-12-19\uff09BATTLE-CINEGATE-EV6"],["evidence/summaries/e0328-cinegate-ev40.txt","1490B/486"]]}''')

PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


def eq(name, got, want):
    check(f"{name} = {got!r} (want {want!r})", got == want)


def norm(t):
    return " ".join(t.split())


def seq_check(ins, want, name):
    got = [norm(t) for _, _, t in ins]
    want = [norm(w) for w in want]
    if len(got) != len(want):
        check(f"{name} 条数 {len(got)} (want {len(want)})", False)
        return
    bad = [(i, g, w) for i, (g, w) in enumerate(zip(got, want)) if g != w]
    check(f"{name} 全元组对拍（{len(got)} 条·首错@{bad[0][0] if bad else '无'}）", not bad)


# ── S0 基准哈希门 ──
data = open(GAME, "rb").read()
sha = hashlib.sha256(data).hexdigest()
eq("S0 Game.dll sha256", sha, EXPECT_GAME_SHA)

e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))
eq("S1 image base", hex(base), P["pe"]["base"])
eq("S1 .text 节", [hex(secs[0][1]), hex(secs[0][2])], P["pe"]["text"])


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} 不在节内")


def in_mapped(va):
    try:
        va2off(va)
        return True
    except SystemExit:
        return False


def rd(va, n):
    o = va2off(va)
    return data[o : o + n]


def u32(va):
    return int.from_bytes(rd(va, 4), "little")


tsec = secs[0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def is_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def decode_range(va, end_va):
    """显式界线性解码（本探针所有钉体一律显式 [va,end)，不用运行期 walk 定界）。"""
    off0, off1 = va2off(va), va2off(end_va)
    ins, cur = [], off0
    while cur < off1:
        it = next(md.disasm(data[cur : cur + 16], va + (cur - off0)), None)
        if it is None:
            a, sz, mn, op = va + (cur - off0), 1, "(bad)", data[cur : cur + 1].hex()
        else:
            a, sz, mn, op = it.address, it.size, it.mnemonic, it.op_str
        ins.append((a, sz, f"{mn} {op}".rstrip()))
        cur += sz
    return ins


def lin_walk(va, maxb=16384):
    """与 probe_e0328_cinegate_ev40.py 同形的默认 walk（R577 取 extent 用的那条·仅作缝合复现）。"""
    off0 = va2off(va)
    ins, cur, end_va = [], off0, va
    while cur - off0 < maxb:
        it = next(md.disasm(data[cur : cur + 16], va + (cur - off0)), None)
        if it is None:
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        end_va = it.address + it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 3]
            if nxt[:1] == b"\xcc" or is_prologue(data[cur : cur + 8]):
                break
    return ins, (va, end_va)


# 单遍 E8/E9 索引（全 .text）
E8_IDX = {}
_pos = 0
while True:
    _j = traw.find(b"\xe8", _pos)
    _k = traw.find(b"\xe9", _pos)
    _c = [x for x in (_j, _k) if x >= 0]
    if not _c:
        break
    _i = min(_c)
    _pos = _i + 1
    if _i + 5 > len(traw):
        continue
    _site = tva + _i
    _tgt = (_site + 5 + int.from_bytes(traw[_i + 1 : _i + 5], "little", signed=True)) & 0xFFFFFFFF
    E8_IDX.setdefault(_tgt, []).append((_site, traw[_i]))


def e89_sites(target):
    return [(s, c) for s, c in E8_IDX.get(target, [])]


def e8_callers(target):
    return [s for s, c in e89_sites(target) if c == 0xE8]


def body_sha(va, end_va):
    return hashlib.sha256(rd(va, end_va - va)).hexdigest()


def dwords_refs(va, names=(".rdata", ".data", ".text")):
    pat = struct.pack("<I", va)
    res, start = [], 0
    while True:
        j = data.find(pat, start)
        if j < 0:
            break
        for nm, sva, vs, rawo, rs in secs:
            if rawo <= j < rawo + rs and nm in names:
                res.append(f"{nm}:{hex(sva + (j - rawo))}")
                break
        start = j + 1
    return res


def ff15_sites(iat_va):
    res = []
    for op in (b"\xff\x15", b"\xff\x25"):
        pat = op + struct.pack("<I", iat_va)
        st = 0
        while True:
            j = traw.find(pat, st)
            if j < 0:
                break
            res.append(tva + j)
            st = j + 1
    return sorted(res)


def iat_map():
    dd_rva = int.from_bytes(data[e_lfanew + 24 + 96 + 8 : e_lfanew + 24 + 96 + 12], "little")
    imp_off = va2off(base + dd_rva)
    m, k = {}, 0
    while True:
        ent = data[imp_off + 20 * k : imp_off + 20 * (k + 1)]
        if ent == b"\x00" * 20:
            break
        oft, tsz, fc, name_rva, ftt = (int.from_bytes(ent[j : j + 4], "little") for j in range(0, 20, 4))
        dll_o = va2off(base + name_rva)
        dll = data[dll_o : dll_o + 64].split(b"\x00")[0].decode()
        thunk_va = base + (oft or ftt)
        j = 0
        while True:
            off = va2off(thunk_va + 4 * j)
            tv = int.from_bytes(data[off : off + 4], "little")
            if tv == 0:
                break
            if not tv & 0x80000000:
                nm_o = va2off(base + tv + 2)
                nm = data[nm_o : nm_o + 128].split(b"\x00")[0].decode()
            else:
                nm = f"Ordinal_{tv & 0x7FFFFFFF}"
            m[base + ftt + 4 * j] = f"{dll}!{nm}"
            j += 1
        k += 1
    return m


def read_cstr(va, maxn=60):
    return rd(va, maxn).split(b"\x00")[0].decode("utf-8", errors="replace")


def blob(path):
    b = _sp.run(["git", "cat-file", "blob", "HEAD:" + path], capture_output=True).stdout
    return b.decode("utf-8", errors="replace")


def str_anchors(ins):
    """体内任一 0x???????? 形立即数落 .rdata/.data 且可读成 C 串（len≥3 可打印）的站表（builder 同规则）。"""
    res = []
    for a, s, t in ins:
        for tok in t.replace(",", " ").replace("[", " ").replace("]", " ").split():
            if tok.startswith("0x") and len(tok) == 10:
                v = int(tok, 16)
                if 0x6F94E000 <= v < 0x6FB59000 and in_mapped(v):
                    b = rd(v, 64).split(b"\x00")[0]
                    if len(b) >= 3 and all(0x20 <= c < 0x7F for c in b):
                        res.append([hex(a), b.decode()])
    return res


def ins_at(ins, va):
    """取指定地址起的指令文本（归一空白）。"""
    for i, (a, s, t) in enumerate(ins):
        if a == va:
            return [norm(x[2]) for x in ins[i:i + 6]]
    return None


iat = iat_map()
M = P["main"]

# ══════════════ E1 主面① 真界勘正 ══════════════
_w, _wext = lin_walk(0x6F376360, maxb=0x3000)
eq("E1a R577 缝合假界复现 extent（默认 walk）", [hex(_wext[0]), hex(_wext[1])], P["stitch"]["extent"])
eq("E1a R577 缝合假界复现条数 746", len(_w), P["stitch"]["count"])
eq("E1a R577 span sha（字节恒等·70b51a0c…）", body_sha(_wext[0], _wext[1]), P["stitch"]["sha"])
_main = decode_range(int(M["va"], 16), int(M["end"], 16))
eq("E1b 主代码 extent", [M["va"], M["end"]], [hex(_main[0][0]), hex(_main[-1][0] + _main[-1][1])])
eq("E1b 主代码条数 634", len(_main), M["count"])
eq("E1b 主代码 sha", body_sha(int(M["va"], 16), int(M["end"], 16)), M["sha"])
eq("E1b 主代码末条 ret 4", [hex(_main[-1][0]), _main[-1][2]], M["last"])
eq("E1b 主代码末条后字节 nop 填充", rd(int(M["end"], 16), 1).hex(), "90")
I = P["island"]
eq("E1c 数据岛 [0x6f376bef,0x6f376c60) 字节全等", rd(int(I["va"], 16), I["bytes"]).hex(" "), I["hex"])
eq("E1c 数据岛长度 113", I["bytes"], 113)
_jt = [u32(0x6F376BF0 + 4 * i) for i in range(12)]
eq("E1c switch 跳表 @0x6f376bf0 12 项", [hex(v) for v in _jt], P["jump_table"])
check("E1c 跳表 12 项全落主代码真域内", all(int(M["va"], 16) <= v < int(M["end"], 16) for v in _jt))
_bt = list(rd(0x6F376C20, 0x38))
eq("E1c 字节映射表 @0x6f376c20 56 项", _bt, P["byte_table"])
from collections import Counter as _C
eq("E1c 字节映射表直方图", [list(x) for x in sorted(_C(_bt).items())], P["byte_table_hist"])
_iso = decode_range(int(I["va"], 16), int(I["va"], 16) + I["bytes"])
eq("E1d 数据岛线性解码伪指令条数 58", len(_iso), P["stitch"]["island_pseudo"])
N = P["neighbor"]
_nb = decode_range(int(N["va"], 16), int(N["end"], 16))
eq("E1d 三分条数守恒 634+58+54=746", len(_main) + len(_iso) + len(_nb), P["stitch"]["count"])
eq("E1e 邻体 FUN_6f376c60 extent", [hex(_nb[0][0]), hex(_nb[-1][0] + _nb[-1][1])], [N["va"], N["end"]])
eq("E1e 邻体条数 54", len(_nb), N["count"])
eq("E1e 邻体 sha", body_sha(int(N["va"], 16), int(N["end"], 16)), N["sha"])
eq("E1e 邻体起头标准序言 55 8b ec", rd(0x6F376C60, 3).hex(" "), "55 8b ec")
eq("E1e 邻体两 ret 4", [[hex(a), t] for a, s, t in _nb if t.startswith("ret")], N["rets"])
eq("E1e 邻体后随 cc 垫", rd(int(N["end"], 16), 4).hex(" "), N["after"])
eq("E1e 邻体 E8 caller 恰 1（路由器 0x40060066 臂站）", [hex(x) for x in e8_callers(0x6F376C60)], N["e8_callers"])
eq("E1e 邻体 dword 引用零", dwords_refs(0x6F376C60), N["dw"])


def jtarg(ins):
    tg = set()
    for a, s, t in ins:
        mn, _, op = t.partition(" ")
        if mn.startswith("j") and mn != "jmp" and op.startswith("0x"):
            tg.add(int(op, 16))
    return tg


_tm, _tn = jtarg(_main), jtarg(_nb)
check("E1f 主代码条件跳转目标全落主代码真域内", all(int(M["va"], 16) <= v < int(M["end"], 16) for v in _tm))
check("E1f 邻体条件跳转目标全落邻体内", all(int(N["va"], 16) <= v < int(N["end"], 16) for v in _tn))
check("E1f 两体条件跳转目标集不交叉（真界判定·不跨 ret 4@0x6f376bec）", not (_tm & _tn))
_eq = {"main_jcc_targets": len(_tm), "neighbor_jcc_targets": len(_tn)}
eq("E1f 条件跳转目标集规模 {主,邻}", [_eq["main_jcc_targets"], _eq["neighbor_jcc_targets"]], P["jcc_targets"])

_tot = 0
for _s in P["segs"]:
    _si = decode_range(int(_s["va"], 16), int(_s["end"], 16))
    _tot += len(_si)
    eq(f"E1g 段 {_s['name']} [{_s['va']},{_s['end']}) 条数/sha", [len(_si), body_sha(int(_s["va"], 16), int(_s["end"], 16))[:16]], [_s["count"], _s["sha16"]])
    seq_check(_si, _s["seq"], f"E1g 段 {_s['name']} SEQ")
eq("E1g 六段条数守恒 634", _tot, M["count"])
seq_check(_nb, N["seq"], "E1h 邻体 FUN_6f376c60 SEQ")

_arms = {}
for _k, _v in P["arms"].items():
    _ai = decode_range(_jt[int(_k)], _jt[int(_k)] + 16)
    _arms[_k] = norm(_ai[0][2])
eq("E1i 十组号臂首条（mov [ebp-0x10], 组号）机读", _arms, P["arms"])
eq("E1i 跳表项 0/11 目标（键 2 支／default 臂）", [hex(_jt[0]), hex(_jt[11])], P["jt_ends"])
_kmap = {}
for _key in range(0x30, 0x3A):
    _kmap[hex(_key)] = [_bt[_key - 2], hex(_jt[_bt[_key - 2]])]
eq("E1i 数字键 0x30..0x39 → 字节表值/跳表目标", _kmap, P["keymap"])
check("E1i 键 2 → 表值 0 → 键态支；键 3..0x2f → 表值 11 → default 臂", _bt[0] == 0 and all(_bt[k - 2] == 11 for k in range(3, 0x30)))
eq("E1i 派发三指令站（sub/cmp/ja→movzx 字节表→jmp 跳表）", ins_at(_main, 0x6F3763F6), P["dispatch_ins"])

C = P["census"]
_calls = {}
_ind = []
for a, s, t in _main:
    mn, _, op = t.partition(" ")
    if mn == "call":
        if op.startswith("dword ptr [0x"):
            _calls.setdefault("IAT" + op, []).append(hex(a))
        elif "ptr [" in op:
            _ind.append([hex(a), op])
        else:
            _calls.setdefault(op, []).append(hex(a))
eq("E1j E8 直调靶数 34", len(_calls), C["targets"])
eq("E1j E8 直调站数 64", sum(len(v) for v in _calls.values()), C["e8_sites"])
eq("E1j 体内 E8 站表（靶→站）", _calls, C["calls"])
eq("E1j 间接调用 6 站（vt+0xec×3/0x13c×2/0x100×1）", _ind, C["indirect"])
eq("E1j 全镜像 E8 caller 计数表（34 靶）", {k: len(e8_callers(int(k, 16))) for k in C["calls"]}, C["callers_total"])
eq("E1j 本体 E8/E9 入边三站", [[hex(s), hex(c)] for s, c in e89_sites(0x6F376360)], C["body_in_edges"])
eq("E1j 本体 dword 引用零", dwords_refs(0x6F376360), [])
_pv = {}
for _k, _v in C["private"].items():
    _cs = [hex(x) for x in e8_callers(int(_k, 16))]
    _pv[_k] = _cs
    check(f"E1j 专有 callee {_k} 的 E8 caller 全在本体真域内", all(int(M["va"], 16) <= int(x, 16) < int(M["end"], 16) for x in _cs))
eq("E1j 专有 callee E8 caller 谱", _pv, C["private"])

V = P["vslot"]
_s59 = decode_range(0x6F668670, 0x6F668674)
eq("E1k CUnit 基表 slot59 (vt+0xec) 实现", hex(u32(0x6FA4A704 + 0xEC)), V["slot59"]["impl"])
seq_check(_s59, V["slot59"]["seq"], "E1k slot59 实现 SEQ（mov eax,[ecx+0x58]; ret＝零栈参）")
_s79 = decode_range(0x6F671FC0, 0x6F671FCA)
eq("E1k CUnit 基表 slot79 (vt+0x13c) 实现", hex(u32(0x6FA4A704 + 0x13C)), V["slot79"]["impl"])
seq_check(_s79, V["slot79"]["seq"], "E1k slot79 实现 SEQ（死亡位取值器·R444/e0336 join）")
eq("E1k CUnit 基表 slot64 (vt+0x100) 实现", hex(u32(0x6FA4A704 + 0x100)), V["slot64"]["impl"])
_s64 = decode_range(int(V["slot64"]["va"], 16), int(V["slot64"]["end"], 16))
eq("E1k slot64 实现末条 ret 8（两栈参）", [_s64[-1][2], len(_s64)], V["slot64"]["last_count"])
_c30 = decode_range(int(V["ccf30"]["va"], 16), int(V["ccf30"]["end"], 16))
eq("E1k FUN_6f1ccf30 末条 ret 8（两栈参·push [ebp+8] 归其第二栈参）", _c30[-1][2], "ret 8")
seq_check(_c30, V["ccf30"]["seq"], "E1k FUN_6f1ccf30 SEQ（玩家关系掩码位测试）")

K = P["consts"]
eq("E1l 双击阈值常量 [0x6f950d88]", [rd(0x6F950D88, 4).hex(), struct.unpack("<f", rd(0x6F950D88, 4))[0]], K["fp"])
_ot = [hex(u32(0x6FA4A618 + 4 * i)) for i in range(23)]
eq("E1l 订单 id 常量表 0x6fa4a618..0x6fa4a670（23 项）", _ot, K["order_table"])
_eq2 = {"seh": rd(0x6F8DC538, 4).hex(), "cookie_sec": [n for n, s, v, r, rs in secs if s <= 0x6FB6A774 < s + v][0]}
eq("E1l SEH handler thunk 首字节／cookie 槽所在节", _eq2, K["seh_cookie"])
eq("E1l CGameState 全局 [0x6fbe4238] 体内引用站", [hex(a) for a, s, t in _main if "0x6fbe4238" in t], K["cgamestate_sites"])

for _k, _b in P["small"].items():
    _bi = decode_range(int(_b["va"], 16), int(_b["end"], 16))
    eq(f"E1m 小体 FUN_{_k[2:]} extent/条数/sha", [hex(_bi[0][0]), hex(_bi[-1][0] + _bi[-1][1]), len(_bi), body_sha(int(_b["va"], 16), int(_b["end"], 16))[:16]],
       [_b["va"], _b["end"], _b["count"], _b["sha16"]])
    seq_check(_bi, _b["seq"], f"E1m 小体 FUN_{_k[2:]} SEQ（{_b['note']}）")
for _k, _b in P["bodies"].items():
    _bi = decode_range(int(_b["va"], 16), int(_b["end"], 16))
    eq(f"E1n 既档体 FUN_{_k[2:]} 复钉 extent/条数/sha（{_b['note']}）", [hex(_bi[0][0]), hex(_bi[-1][0] + _bi[-1][1]), len(_bi), body_sha(int(_b["va"], 16), int(_b["end"], 16))[:16]],
       [_b["va"], _b["end"], _b["count"], _b["sha16"]])
for _site, _lo, _hi in P["callers_contain"]:
    check(f"E1n caller 站 {_site} ∈ [{_lo},{_hi})", int(_lo, 16) <= int(_site, 16) < int(_hi, 16))

# ══════════════ E2 余面⑤ 容器族原语 own-body ══════════════
for _k, _b in P["e5"].items():
    _bi = decode_range(int(_b["va"], 16), int(_b["end"], 16))
    eq(f"E2 FUN_{_k[2:]} extent/条数/sha", [hex(_bi[0][0]), hex(_bi[-1][0] + _bi[-1][1]), len(_bi), body_sha(int(_b["va"], 16), int(_b["end"], 16))[:16]],
       [_b["va"], _b["end"], _b["count"], _b["sha16"]])
    seq_check(_bi, _b["seq"], f"E2 FUN_{_k[2:]} SEQ（{_b['note']}）")
    _cl = {}
    for a, s, t in _bi:
        mn, _, op = t.partition(" ")
        if mn == "call" and op.startswith("0x"):
            _cl.setdefault(op, []).append(hex(a))
    eq(f"E2 FUN_{_k[2:]} E8 站表", _cl, _b["calls"])
    eq(f"E2 FUN_{_k[2:]} E8 caller 谱", [hex(x) for x in e8_callers(int(_b["va"], 16))], _b["callers"])
    if "ins_at" in _b:
        for _va, _want in _b["ins_at"].items():
            eq(f"E2 FUN_{_k[2:]} 关键站 {_va}", ins_at(_bi, int(_va, 16)), _want)

# ══════════════ E3 余面④ 0x6fbe349c 锁单元全域消费谱 ══════════════
L = P["lock"]
eq("E3 锁单元 0x6fbe349c 无文件镜像（.data BSS 尾）", in_mapped(0x6FBE349C), False)
eq("E3 CS 指针域 0x6fbe34a0 无文件镜像", in_mapped(0x6FBE34A0), False)
eq("E3 0x6fbe349c dword 引用 7 站", dwords_refs(0x6FBE349C), L["refs349c"])
eq("E3 0x6fbe34a0 dword 引用 7 站", dwords_refs(0x6FBE34A0), L["refs34a0"])
_hs = {}
for _h in L["hosts"]:
    _hi = decode_range(int(_h["va"], 16), int(_h["end"], 16))
    _hs[_h["va"]] = [len(_hi), body_sha(int(_h["va"], 16), int(_h["end"], 16))[:16],
                     [[hex(a), t] for a, s, t in _hi if t.startswith("call dword ptr [0x6f94e284")],
                     [hex(a) for a, s, t in _hi if t.startswith("call dword ptr [0x6f94e280")],
                     [[hex(a), t] for a, s, t in _hi if "0x6fbe349c" in t]]
    eq(f"E3 宿主 FUN_{_h['va'][2:]} 条数/sha/LeaveCS 站/EnterCS 站/锁单元引用站", _hs[_h["va"]], [_h["count"], _h["sha16"], _h["leave"], [], _h["unit_sites"]])
_cs = {}
for _s, _h, _u in L["f157790_sites"]:
    _cs.setdefault(_u, []).append(_s)
eq("E3 FUN_6f157790（惰建锁+EnterCS）E8 站 13→五锁单元", _cs, L["f157790_by_unit"])


def last_mov_ecx_unit(host_va, site):
    """宿主指令流内 call 站之前最近一条 mov ecx, imm32 的立即数（锁单元）；无则 None。"""
    _hi = decode_range(host_va, host_va + 0x400)
    _last = None
    for a, s, t in _hi:
        if a >= site:
            break
        if t.startswith("mov ecx, 0x") and t.count(" ") == 2:
            _last = int(t.rsplit("0x", 1)[1], 16)
    return _last


for _s, _h, _u in L["f157790_sites"]:
    check(f"E3 FUN_6f157790 站 {_s} 之前最近 mov ecx,imm32＝锁单元 {_u}", last_mov_ecx_unit(int(_h, 16), int(_s, 16)) == int(_u, 16))
eq("E3 FUN_6f157790 E8 caller 数 13", len(e8_callers(0x6F157790)), 13)
eq("E3 FUN_6f158e90 E8/E9 入边零（纯函数指针通道）", e89_sites(0x6F158E90), [])
for _s in L["f158e90_sites"]:
    check(f"E3 FUN_6f158e90 函数指针站 {_s} 前为 push imm32（68）", rd(int(_s, 16) - 1, 1) == b"\x68")
eq("E3 FUN_6f158e90 dword 引用站 6（全 .text push 形）", [x for x in dwords_refs(0x6F158E90) if x.startswith(".text:")], L["f158e90_refs"])
_ic = {hex(k): len(ff15_sites(k)) for k in (0x6F94E268, 0x6F94E280, 0x6F94E284, 0x6F94E288, 0x6F94E1A0)}
eq("E3 CS 族 IAT 站普查（ff15/ff25·Init/Enter/Leave/Delete/InterlockedExchange）", _ic, L["iat_counts"])
eq("E3 IAT 名五槽", {hex(k): iat.get(k) for k in (0x6F94E268, 0x6F94E280, 0x6F94E284, 0x6F94E288, 0x6F94E1A0)}, L["iat_names"])
_strs = []
for _h in L["hosts"]:
    _hi = decode_range(int(_h["va"], 16), int(_h["end"], 16))
    for a, s, t in _hi:
        for tok in t.replace(",", " ").replace("[", " ").replace("]", " ").split():
            if tok.startswith("0x") and len(tok) == 10:
                v = int(tok, 16)
                if 0x6F94E000 <= v < 0x6FB59000 and in_mapped(v):
                    b = rd(v, 64).split(b"\x00")[0]
                    if len(b) >= 4 and all(0x20 <= c < 0x7F for c in b):
                        _strs.append([hex(a), b.decode()])
eq("E3 六宿主串锚（OsCall.cpp×2／calldump.log／编译时间戳／线程名格式）", _strs, L["strs"])
for _k, _b in L["redone"].items():
    _bi = decode_range(int(_b["va"], 16), int(_b["end"], 16))
    eq(f"E3 R577 既钉复钉 FUN_{_k[2:]} extent/条数/sha", [hex(_bi[0][0]), hex(_bi[-1][0] + _bi[-1][1]), len(_bi), body_sha(int(_b["va"], 16), int(_b["end"], 16))[:16]],
       [_b["va"], _b["end"], _b["count"], _b["sha16"]])

# ══════════════ E4 余面③ 0x6f3aa414 引用即闭维持 ══════════════
A = P["e4"]
eq("E4 0x6f3aa414 E8/E9 入边零（静态不收敛维持·ev40 E2 既钉复钉）", e89_sites(0x6F3AA414), [])
eq("E4 0x6f3aa414 dword 引用零", dwords_refs(0x6F3AA414), [])
_ai = decode_range(int(A["va"], 16), int(A["end"], 16))
eq("E4 0x6f3aa414 extent/条数/sha 复钉", [hex(_ai[0][0]), hex(_ai[-1][0] + _ai[-1][1]), len(_ai), body_sha(int(A["va"], 16), int(A["end"], 16))[:16]],
   [A["va"], A["end"], A["count"], A["sha16"]])

# ══════════════ E5 余面② FUN_6f67dc40 extent 复钉（逐支语义沿留） ══════════════
D = P["e6"]
_di = decode_range(int(D["va"], 16), int(D["end"], 16))
eq("E5 FUN_6f67dc40 extent/条数/sha 复钉（R577 既钉）", [hex(_di[0][0]), hex(_di[-1][0] + _di[-1][1]), len(_di), body_sha(int(D["va"], 16), int(D["end"], 16))[:16]],
   [D["va"], D["end"], D["count"], D["sha16"]])
eq("E5 FUN_6f67dc40 串锚四站", str_anchors(_di), D["strs"])

# ══════════════ E6 provenance join ══════════════
for _i, (_p, _t) in enumerate(P["tokens"]):
    check(f"E6 provenance {_p.rsplit('/', 1)[-1]} #{_i + 1}", _t in blob(_p))
check("E6 EVIDENCE.md E-0328 行在档", "E-0328" in blob("docs/EVIDENCE.md"))

# ── 摘要 ──
lines = [
    f"{SUMMARY_TAG}（R577 节沿留移交五件）探针摘要",
    f"Game.dll sha256 {sha}",
    f"E1 主面①＝**勘正 R577『[0x6f376360,0x6f376cf6) 2454B/746』＝缝合假界**（默认 walk 复现 extent {P['stitch']['extent']} {P['stitch']['count']} 条 sha {P['stitch']['sha'][:16]}…·span 字节恒等·『2454B』仍成立而『746 条』含 58 条非指令伪解码）＝真界三分＝"
    f"**主代码 [{M['va']},{M['end']}) 2191B/{M['count']} 条 sha {M['sha'][:16]}…末条 ret 4@0x6f376bec 后随 nop 填充**＋数据岛 [0x6f376bef,0x6f376c60) 113B（nop 1＋switch 跳表 @0x6f376bf0 12 项＋字节映射表 @0x6f376c20 56 项＋cc 垫 8＝线性解码 {P['stitch']['island_pseudo']} 条伪指令）＋"
    f"**邻体 FUN_6f376c60 [{N['va']},{N['end']}) 150B/{N['count']} 条 sha {N['sha'][:16]}…＝CSelectMode slot3 路由器 0x40060066 臂（e0213 既档独立函数·E8 caller 恰 1＝0x6f3757df·起头 55 8b ec·两 ret 4）**＝根因＝主代码 ret 4 后随 nop 对齐填充＋switch 数据岛（非 cc 非序言）→默认 walk 续走穿岛入邻体（『ret 后垫』族 nop 变体）＝真界判定＝两体条件跳转目标集不交叉（主 {P['jcc_targets'][0]} 目标 max 0x6f376bd6／邻 {P['jcc_targets'][1]} 目标 min 0x6f376c81）＋Ghidra 伪码 dump（_dump/e0260）亦止于主代码尾＝勘正影响面声明＝R577 站 0x6f3769e4∈主代码真域不变／span sha 不变／R577 沿留①『746 条』口径就此更正＝"
    f"主代码六段 SEQ 全钉 {[(s['name'], s['count']) for s in P['segs']]}＝{M['count']} 条＋邻体 {N['count']} 条",
    f"E1 派发全表＝[evt+0x10] 键域三支（>0x113→default／0x112..0x113→键态支 0x6f37693f／键−2≤0x37→字节表→跳表）＝跳表 12 项 {P['jump_table']}＝字节表 56 项直方图 {P['byte_table_hist']}＝**数字键→控制组号＝0x30('0')→9·0x31('1')→0·0x32('2')→1…0x39('9')→8**（十臂 mov [ebp-0x10],组号 机读）＝键 2→表值 0→键态支；键 3..0x2f（45 键）→表值 11→default 臂 0x6f3769b5",
    f"E1 callee census＝E8 直调 {C['targets']} 靶 {C['e8_sites']} 站＋间接 6 站（vt+0xec×3／vt+0x13c×2／vt+0x100×1）＋IAT 直调零＋本体入边三站 {C['body_in_edges']}＋本体 dword 引用零＝**本体专有 callee 四件**（E8 caller 恰 1 且在本体：组唤回 FUN_6f379b40／4×4 表命中分派体 FUN_6f39c5b0／事件副本构造 FUN_6f371760／CGameUI+0x3e0 转发 FUN_6f34e180）＝**控制组写入原语 FUN_6f2753f0 两站全在本体**＝E8 caller 谱 {C['private']}",
    f"E1 虚槽 ABI 精化＝CUnit 基表 slot59(vt+0xec)＝{V['slot59']['impl']}（mov eax,[ecx+0x58]; ret＝取 [unit+0x58] 所有者槽·**零栈参**）⇒ 体内 push [ebp+8] 实归 FUN_6f1ccf30 第二栈参（ret 8·{V['ccf30']['count']} 条＝**玩家关系掩码位测试** ([player+0x98]>>bit)&1·player=FUN_6f1c3330(CGameState,ownerSlot)·bit=byte [player+0x30]·掩码字段语义名待钉）＝slot64(vt+0x100)＝{V['slot64']['impl']} 末条 ret 8（(unit,0,4) 两栈参）＝slot79(vt+0x13c)＝{V['slot79']['impl']} 死亡位取值器〔R444/e0336 join〕",
    f"E1 常量＝双击阈值 [0x6f950d88]={K['fp'][1]}f（位型 {K['fp'][0]}）＝订单 id 常量表 0x6fa4a618..（23 项连续）{K['order_table'][:7]}…＝CGameState 全局 [0x6fbe4238] 体内引用站 {K['cgamestate_sites']}",
    f"E1 新见/既档小体 own-body＝全 SEQ {[(k[2:], v['count']) for k, v in P['small'].items()]}＝既档 extent 复钉 {[(k[2:], v['count']) for k, v in P['bodies'].items()]}",
    "E2 余面⑤＝" + "＝".join(f"FUN_{k[2:]} [{v['va']},{v['end']}) {v['count']} 条 sha {v['sha16']}…（{v['note']}·E8 站 " + "／".join(t + "←" + "+".join(s) for t, s in v["calls"].items()) + "·callers " + "+".join(v["callers"]) + "）" for k, v in P["e5"].items()),
    f"E3 余面④＝锁单元 0x6fbe349c（无文件镜像）dword 引用 {len(L['refs349c'])} 站＝CS 指针域 0x6fbe34a0 {len(L['refs34a0'])} 站＝消费宿主六体七站（全带内聚 0x6f1595c0..0x6f159e11）" + "；".join(f"FUN_{h['va'][2:]} {h['count']} 条（{h['note']}）" for h in L["hosts"]) +
    f"＝六宿主进入全经 FUN_6f157790 封装（IAT Enter 直呼零）＋离开经 IAT LeaveCS 站 " + "／".join(h["va"][2:] + ":" + "+".join(x[0] for x in h["leave"]) for h in L["hosts"]) +
    f"＝**FUN_6f157790（惰建锁+EnterCS）全域消费谱＝E8 13 站五锁单元** " + "；".join(u + "←" + "+".join(v) for u, v in L["f157790_by_unit"].items()) +
    f"＝**FUN_6f158e90（双链摘链原语）零直调·函数指针站 6（全 push imm32 元素回调实参）** {L['f158e90_sites']}＝CS 族 IAT 站普查 {L['iat_counts']}＝串锚 " + "／".join(a + ":" + s for a, s in L["strs"]) +
    "（**OsCall 模块域锚：R577『EvtSched 全局锁单元』读法＝域归属勘正候选·cdf0 仅调用其挂接对象 dtor**）",
    f"E4 余面③＝0x6f3aa414 三通道零引用复钉（E8/E9/dword）·extent/sha 复钉＝类名/vt 归属静态不收敛维持（R577 既钉引用即闭）",
    f"E5 余面②＝FUN_6f67dc40 [{D['va']},{D['end']}) {D['count']} 条 sha {D['sha16']}… extent 复钉（{D['bytes']}B＝ev40 摘要行『1490B』笔误勘正候选）·串锚 " + "／".join(a + ":" + s for a, s in D["strs"]) + "＝逐支语义沿留",
    f"E6 provenance＝{len(P['tokens'])} 档 HEAD blob token join",
    f"验证＝探针 {PASS} PASS / {FAIL} FAIL（S0/S1＋E1 真界勘正/三分/SEQ/派发表/census/虚槽 ABI/常量/小体＋E2 容器族 SEQ＋E3 锁单元谱＋E4 引用即闭＋E5 extent 复钉＋E6 provenance）＝--write 双跑＋--check 复跑三跑同哈希",
]

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and SUMMARY_TAG.encode("utf-8") not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
