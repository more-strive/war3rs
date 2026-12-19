# -*- coding: utf-8 -*-
"""probe_e0328_cinegate_ev42.py -- E-0328 R579 取证窗（BATTLE-CINEGATE-EV7 续棒）：
R578 节沿留移交＝主面① FUN_6f376360 语义下游三体＝**FUN_6f379b40 组唤回 SelectControlGroup UI 写方
own-body 543 条全 SEQ（真界 [0x6f379b40,0x6f37a14c) 1548B·六段）**＋**FUN_6f3752c0 UI 域 realize 总分派体
真界三分（首钉）**（主代码 [0x6f3752c0,0x6f3753f1) 308B/126 条＋数据岛 271B＝nop 垫＋kind 切换跳表 3 项
@0x6f3753f4＋字节表 256 项 @0x6f375400＋邻体 **FUN_6f375500＝0x30064 命令卡按钮订单派发体 396B/115 条**
〔e0213 ③ 既档 join〕·walk 381 条含岛＋邻体＝本窗首钉非勘正）＋FUN_6f39c5b0 深面（FUN_6f3986c0 TRef 对解析
＋'lga+' 门→[obj+0x54]·FUN_6f399230 两槽旗值匹配·[0x6fa4a5d8]=0xd0142 GetIssuedOrderId 空订单哨兵〔e0310 join〕）＋
④ FUN_6f0576f0＝TLS 线程键 8 桶 sink 注册表查询定谳（FUN_6f04efb0 取键〔e0213 join〕→0x6fbb8820 锁组
〔E-0121〕/0x6fbb8888 桶链〔E-0129〕→FUN_6f05ade0 节点 +8 值链含 arg 谓词〔Ordinal 0x57 断言〕·e0325
「模态窗查询」/R392「键态查询」双读法并存）＋⑥ FUN_6f157790 其余六站四锁单元消费谱（FUN_6f157ed0/6f157f20
惰建孪生＋FUN_6f1581c0/6f1581f0 计数门孪生＋FUN_6f160390/6f161340 站级）＋⑦ FUN_6f1ccf30＝e0250 增补二十三
「gs×owner 核」既档引用＋复钉＋⑧ FUN_6f3a8c00 桶数组存储重分配逐支（TSExpl TD tag）＋⑨ ev40 摘要「1490B」
笔误勘正落笔（探针/摘要重锁机读·旧哈希成历史快照）。

零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-cinegate-ev42.txt。
用法：python -I probe_e0328_cinegate_ev42.py [--write|--check]
"""
import hashlib
import json
import struct
import subprocess as _sp
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-cinegate-ev42.txt"
SUMMARY_TAG = "E-0328 R579 BATTLE-CINEGATE-EV7 续棒"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

P = json.loads(r'''{"pe":{"base":"0x6f000000","text":["0x6f001000","0x94ce9a"]},"recall":{"va":"0x6f379b40","end":"0x6f37a14c","count":543,"sha":"4992b47e4d93fc783bee81b535a1b47a1ea5d13a9672a806fbdd28c97255af21","segs":[{"name":"S0_gate","va":"0x6f379b40","end":"0x6f379b9d","count":34,"sha16":"ff065581459a71c5","seq":["push ebp","mov ebp, esp","push -1","push 0x6f8dc6e1","mov eax, dword ptr fs:[0]","push eax","sub esp, 0x64","push ebx","push esi","push edi","mov eax, dword ptr [0x6fb6a774]","xor eax, ebp","push eax","lea eax, [ebp - 0xc]","mov dword ptr fs:[0], eax","mov dword ptr [ebp - 0x2c], ecx","xor edx, edx","lea ecx, [edx + 1]","call 0x6f34f3a0","cmp dword ptr [eax + 0x2a0], 0","jne 0x6f379b94","xor eax, eax","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4","call 0x6f30e9a0","test eax, eax","jne 0x6f379b7e"]},{"name":"S1_setup","va":"0x6f379b9d","end":"0x6f379c23","count":43,"sha16":"65b8ba52887e7fb8","seq":["mov edi, dword ptr [ebp + 8]","cmp edi, 0xa","ja 0x6f379b7e","mov dword ptr [ebp - 0x68], eax","mov dword ptr [ebp - 0x64], eax","mov dword ptr [ebp - 0x60], eax","mov dword ptr [ebp - 0x5c], eax","mov ecx, dword ptr [0x6fbe4238]","mov dword ptr [ebp - 4], eax","mov dword ptr [ebp - 0x24], ecx","movzx eax, word ptr [ecx + 0x28]","push eax","call 0x6f1c3330","mov ebx, dword ptr [eax + 0x34]","mov ecx, ebx","movzx eax, byte ptr [eax + 0x30]","mov dword ptr [ebp - 0x18], ebx","mov dword ptr [ebp - 0x14], eax","call 0x6f272610","xor ecx, ecx","mov esi, eax","call 0x6f0576f0","mov dword ptr [ebp - 0x38], eax","test eax, eax","je 0x6f379bf7","mov eax, 0xc","sub eax, esi","mov dword ptr [ebp - 0x1c], eax","jmp 0x6f379bfe","mov dword ptr [ebp - 0x1c], 0xc","call 0x6f677e90","mov ecx, ebx","call 0x6f272380","mov dword ptr [ebp - 0x20], eax","mov ecx, ebx","lea eax, [ebp - 0x68]","push eax","push edi","call 0x6f272340","mov eax, dword ptr [ebp - 0x64]","xor ebx, ebx","xor edi, edi","mov dword ptr [ebp - 0x34], eax"]},{"name":"S2_scan_loop","va":"0x6f379c23","end":"0x6f379d84","count":115,"sha16":"34ce93681010e271","seq":["mov dword ptr [ebp - 0x48], 0","mov dword ptr [ebp - 0x44], ebx","mov dword ptr [ebp - 0x40], edi","mov dword ptr [ebp - 0x3c], ebx","xor ecx, ecx","xor edx, edx","mov dword ptr [ebp - 0x30], ecx","mov dword ptr [ebp - 0x58], ecx","mov dword ptr [ebp - 0x54], edx","mov dword ptr [ebp - 0x50], ecx","mov dword ptr [ebp - 0x4c], ecx","xor esi, esi","mov byte ptr [ebp - 4], 2","mov dword ptr [ebp - 0x28], esi","test eax, eax","je 0x6f37a076","jmp 0x6f379c60","lea esp, [esp]","mov eax, dword ptr [ebp - 0x1c]","test eax, eax","je 0x6f379d84","mov eax, dword ptr [ebp - 0x60]","mov esi, dword ptr [eax + esi*4]","test esi, esi","je 0x6f379d71","mov edx, dword ptr [esi + 0x10]","mov ecx, dword ptr [esi + 0xc]","call 0x6f037350","test eax, eax","je 0x6f379d6e","xor ecx, ecx","cmp dword ptr [eax + 0xc], 0x2b61676c","sete cl","xor edx, edx","test ecx, ecx","cmovne edx, eax","test edx, edx","je 0x6f379d6e","cmp dword ptr [edx + 0x20], 0","jne 0x6f379d6e","mov edi, dword ptr [esi + 0x5c]","mov ecx, esi","mov ebx, dword ptr [esi + 0x60]","mov eax, dword ptr [esi]","shr edi, 4","shr ebx, 5","and edi, 1","and ebx, 1","call dword ptr [eax + 0x13c]","test eax, eax","jne 0x6f379d57","test byte ptr [esi + 0x20], 1","je 0x6f379ce3","test edi, edi","jne 0x6f379ce3","test ebx, ebx","je 0x6f379d57","mov eax, dword ptr [esi]","mov ecx, esi","push dword ptr [ebp - 0x14]","call dword ptr [eax + 0xec]","mov ecx, dword ptr [ebp - 0x24]","push eax","call 0x6f1ccf30","test eax, eax","je 0x6f379d57","test edi, edi","je 0x6f379d45","mov ecx, esi","call 0x6f46ffc0","mov esi, eax","test esi, esi","je 0x6f379d6e","mov ecx, esi","call 0x6f037810","mov edx, dword ptr [ebp - 0x54]","test eax, eax","je 0x6f379d71","xor ecx, ecx","test edx, edx","je 0x6f379d2f","mov eax, dword ptr [ebp - 0x50]","cmp dword ptr [eax + ecx*4], esi","je 0x6f379d2f","inc ecx","cmp ecx, edx","jb 0x6f379d25","cmp ecx, edx","jne 0x6f379d71","push esi","lea ecx, [ebp - 0x58]","call 0x6f24a530","mov ecx, eax","call 0x6f1bde60","jmp 0x6f379d6e","push esi","lea ecx, [ebp - 0x48]","call 0x6f24a530","mov ecx, eax","call 0x6f1bde60","jmp 0x6f379d6e","mov ecx, dword ptr [ebp - 0x18]","push 1","push 0","push dword ptr [ebp - 0x14]","push esi","call 0x6f274c60","mov dword ptr [ebp - 0x30], 1","mov edx, dword ptr [ebp - 0x54]","mov esi, dword ptr [ebp - 0x28]","inc esi","mov dword ptr [ebp - 0x28], esi","cmp esi, dword ptr [ebp - 0x34]","jb 0x6f379c60","mov eax, dword ptr [ebp - 0x1c]"]},{"name":"S3_collect_apply","va":"0x6f379d84","end":"0x6f379e9c","count":102,"sha16":"6975f1607ae2d913","seq":["test edx, edx","je 0x6f379e9c","mov edx, dword ptr [ebp - 0x50]","mov eax, dword ptr [ebp - 0x54]","mov dword ptr [ebp + 8], edx","mov dword ptr [ebp - 0x28], eax","jmp 0x6f379da0","lea ebx, [ebx]","mov ecx, dword ptr [ebp - 0x44]","lea esi, [ecx + 1]","cmp esi, dword ptr [ebp - 0x48]","jbe 0x6f379dff","mov ecx, dword ptr [ebp - 0x3c]","test ecx, ecx","jne 0x6f379de2","mov ecx, esi","cmp esi, 0x40","jae 0x6f379dd6","lea eax, [esi - 1]","and eax, esi","je 0x6f379dc9","mov ecx, eax","lea eax, [ecx - 1]","and eax, ecx","jne 0x6f379dc0","cmp ecx, 1","mov eax, 1","cmovb ecx, eax","jmp 0x6f379de2","mov dword ptr [ebp - 0x3c], 0x40","mov ecx, 0x40","xor edx, edx","mov eax, esi","div ecx","test edx, edx","je 0x6f379df0","sub ecx, edx","add esi, ecx","push esi","lea ecx, [ebp - 0x48]","call 0x6f1c8d30","mov ecx, dword ptr [ebp - 0x44]","mov edx, dword ptr [ebp + 8]","mov eax, dword ptr [ebp - 0x40]","lea ebx, [eax + ecx*4]","inc ecx","mov dword ptr [ebp - 0x44], ecx","test ebx, ebx","je 0x6f379e15","mov dword ptr [ebx], 0","jmp 0x6f379e17","xor ebx, ebx","mov edi, dword ptr [edx]","mov byte ptr [ebp - 4], 2","test edi, edi","je 0x6f379e40","call 0x6f667470","mov edx, dword ptr [edi]","mov ecx, edi","mov esi, eax","call dword ptr [edx + 0x1c]","mov edx, esi","mov ecx, eax","call 0x6f02fbf0","test eax, eax","je 0x6f379e40","mov esi, edi","jmp 0x6f379e42","xor esi, esi","mov ecx, dword ptr [ebx]","cmp ecx, esi","je 0x6f379e62","test ecx, ecx","je 0x6f379e55","dec dword ptr [ecx + 4]","jne 0x6f379e55","mov eax, dword ptr [ecx]","call dword ptr [eax]","test esi, esi","je 0x6f379e60","test edi, edi","je 0x6f379e60","inc dword ptr [edi + 4]","mov dword ptr [ebx], esi","mov edx, dword ptr [ebp + 8]","add edx, 4","dec dword ptr [ebp - 0x28]","mov dword ptr [ebp + 8], edx","jne 0x6f379da0","mov ecx, dword ptr [ebp - 0x2c]","lea eax, [ebp - 0x48]","push 0","push 0","push 0","push 1","push 0","push eax","call 0x6f379120","mov edi, dword ptr [ebp - 0x40]","mov ebx, dword ptr [ebp - 0x44]","mov dword ptr [ebp + 8], 1","jmp 0x6f37a07d"]},{"name":"S4_snapshot","va":"0x6f379e9c","end":"0x6f379f92","count":86,"sha16":"25415df41a358c27","seq":["mov ebx, dword ptr [ebp - 0x44]","test ebx, ebx","je 0x6f37a073","push 0","mov ecx, dword ptr [ebp - 0x2c]","push 0","push 1","push 1","push eax","push dword ptr [ebp - 0x38]","lea eax, [ebp - 0xd]","mov byte ptr [ebp - 0xd], 3","push eax","lea eax, [ebp - 0x48]","push eax","mov eax, dword ptr [ebp - 0x24]","movzx eax, word ptr [eax + 0x28]","push eax","call 0x6f373c00","mov cl, byte ptr [ebp - 0xd]","mov esi, dword ptr [ebp - 0x14]","cmp cl, 1","je 0x6f379ee8","mov ecx, dword ptr [ebp - 0x18]","push 0","push esi","call 0x6f271ab0","mov cl, byte ptr [ebp - 0xd]","mov ebx, dword ptr [ebp - 0x44]","mov edi, dword ptr [ebp - 0x40]","test ebx, ebx","je 0x6f37a076","mov eax, dword ptr [edi]","mov dword ptr [ebp - 0x38], eax","cmp cl, 3","jne 0x6f379f92","cmp ebx, 1","jne 0x6f379f56","mov ecx, dword ptr [ebp - 0x20]","cmp ecx, eax","jne 0x6f379f56","call 0x6f037810","test eax, eax","je 0x6f379f56","mov ecx, dword ptr [ebp - 0x20]","mov eax, dword ptr [ecx]","call dword ptr [eax + 0x1b0]","test eax, eax","je 0x6f379f56","mov ecx, dword ptr [ebp - 0x20]","test byte ptr [ecx + 0x20], bl","jne 0x6f379f56","test byte ptr [ecx + 0x5c], 0x10","jne 0x6f379f56","test byte ptr [ecx + 0x60], 0x20","jne 0x6f379f56","mov eax, dword ptr [ecx]","push esi","call dword ptr [eax + 0xec]","mov ecx, dword ptr [ebp - 0x24]","push eax","call 0x6f1ccf30","test eax, eax","je 0x6f379f56","mov esi, ebx","jmp 0x6f379f58","xor esi, esi","mov ebx, 1","lea ecx, [ecx]","test esi, esi","jne 0x6f379f7c","xor edx, edx","mov ecx, ebx","call 0x6f34f3a0","mov ecx, dword ptr [eax + 0x3c8]","call 0x6f3a7730","test eax, eax","jne 0x6f379f60","mov ecx, dword ptr [ebp - 0x18]","xor eax, eax","test esi, esi","cmovne eax, dword ptr [ebp - 0x38]","push eax","push dword ptr [ebp - 0x14]","call 0x6f271ab0","jmp 0x6f379faf"]},{"name":"S5_apply_tail","va":"0x6f379f92","end":"0x6f37a14c","count":163,"sha16":"ec14b18966654e7b","seq":["mov ebx, 1","xor edx, edx","mov ecx, ebx","call 0x6f34f3a0","mov ecx, dword ptr [eax + 0x3c8]","call 0x6f3a7730","test eax, eax","jne 0x6f379f97","mov ebx, dword ptr [ebp - 0x44]","mov ecx, edi","push 0x6f37a7d0","push 4","mov edx, ebx","call 0x6f78bfc0","xor esi, esi","test ebx, ebx","je 0x6f379fe6","mov eax, dword ptr [edi + esi*4]","test eax, eax","je 0x6f379fe1","mov ecx, dword ptr [ebp - 0x18]","push 1","push 1","push 0","push dword ptr [ebp - 0x14]","push eax","call 0x6f26ff80","inc esi","cmp esi, ebx","jb 0x6f379fc8","mov ecx, dword ptr [ebp - 0x18]","call 0x6f272380","mov esi, eax","test esi, esi","je 0x6f37a034","mov edx, dword ptr [esi + 0x10]","mov ecx, dword ptr [esi + 0xc]","call 0x6f037350","test eax, eax","je 0x6f37a034","xor ecx, ecx","cmp dword ptr [eax + 0xc], 0x2b61676c","sete cl","xor edx, edx","test ecx, ecx","cmovne edx, eax","test edx, edx","je 0x6f37a034","cmp dword ptr [edx + 0x20], 0","jne 0x6f37a034","mov eax, dword ptr [esi]","mov ecx, esi","push -1","push 0","push 0","push 1","push 1","call dword ptr [eax + 0x194]","mov esi, dword ptr [ebp - 0x18]","mov ecx, esi","call 0x6f2758f0","mov ecx, dword ptr [ebp - 0x30]","test ecx, ecx","jne 0x6f37a05a","mov ecx, dword ptr [ebp + 8]","xor edx, edx","cmp byte ptr [ebp - 0xd], 1","sete dl","call 0x6f69f8d0","push 1","jmp 0x6f37a05c","push 0","mov ecx, esi","call 0x6f2735e0","xor ecx, ecx","call 0x6f3599f0","mov dword ptr [ebp + 8], 1","jmp 0x6f37a07d","mov edi, dword ptr [ebp - 0x40]","mov dword ptr [ebp + 8], 0","mov eax, dword ptr [ebp - 0x54]","xor esi, esi","mov byte ptr [ebp - 4], 1","test eax, eax","je 0x6f37a0ab","mov ebx, dword ptr [ebp - 0x50]","lea ecx, [ecx]","mov ecx, dword ptr [ebx + esi*4]","test ecx, ecx","je 0x6f37a0a3","dec dword ptr [ecx + 4]","jne 0x6f37a0a3","mov eax, dword ptr [ecx]","call dword ptr [eax]","mov eax, dword ptr [ebp - 0x54]","inc esi","cmp esi, eax","jb 0x6f37a090","mov ebx, dword ptr [ebp - 0x44]","mov eax, dword ptr [ebp - 0x50]","test eax, eax","je 0x6f37a0c1","push 0","push -2","push 0x6fb82838","push eax","call 0x6f1205ce","xor esi, esi","mov byte ptr [ebp - 4], 0","test ebx, ebx","je 0x6f37a0e5","jmp 0x6f37a0d0","lea ecx, [ecx]","mov ecx, dword ptr [edi + esi*4]","test ecx, ecx","je 0x6f37a0e0","dec dword ptr [ecx + 4]","jne 0x6f37a0e0","mov eax, dword ptr [ecx]","call dword ptr [eax]","inc esi","cmp esi, ebx","jb 0x6f37a0d0","test edi, edi","je 0x6f37a0f8","push 0","push -2","push 0x6fb82838","push edi","call 0x6f1205ce","xor esi, esi","mov dword ptr [ebp - 4], 0xffffffff","cmp dword ptr [ebp - 0x64], esi","jbe 0x6f37a11f","mov eax, dword ptr [ebp - 0x60]","mov ecx, dword ptr [eax + esi*4]","test ecx, ecx","je 0x6f37a119","dec dword ptr [ecx + 4]","jne 0x6f37a119","mov eax, dword ptr [ecx]","call dword ptr [eax]","inc esi","cmp esi, dword ptr [ebp - 0x64]","jb 0x6f37a106","mov ecx, dword ptr [ebp - 0x60]","test ecx, ecx","je 0x6f37a135","push 0","push -2","push 0x6fb82838","push ecx","call 0x6f1205ce","mov eax, dword ptr [ebp + 8]","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4"]}],"census":{"targets":29,"sites":41,"calls":{"0x6f34f3a0":["0x6f379b70","0x6f379f68","0x6f379f9b"],"0x6f30e9a0":["0x6f379b94"],"0x6f1c3330":["0x6f379bc2"],"0x6f272610":["0x6f379bd6"],"0x6f0576f0":["0x6f379bdf"],"0x6f677e90":["0x6f379bfe"],"0x6f272380":["0x6f379c05","0x6f379fe9"],"0x6f272340":["0x6f379c14"],"0x6f037350":["0x6f379c7f","0x6f379ffa"],"0x6f1ccf30":["0x6f379cf4","0x6f379f49"],"0x6f46ffc0":["0x6f379d03"],"0x6f037810":["0x6f379d10","0x6f379f10"],"0x6f24a530":["0x6f379d37","0x6f379d49"],"0x6f1bde60":["0x6f379d3e","0x6f379d50"],"0x6f274c60":["0x6f379d62"],"0x6f1c8d30":["0x6f379df4"],"0x6f667470":["0x6f379e21"],"0x6f02fbf0":["0x6f379e33"],"0x6f379120":["0x6f379e85"],"0x6f373c00":["0x6f379eca"],"0x6f271ab0":["0x6f379ee0","0x6f379f8b"],"0x6f3a7730":["0x6f379f73","0x6f379fa6"],"0x6f78bfc0":["0x6f379fbd"],"0x6f26ff80":["0x6f379fdc"],"0x6f2758f0":["0x6f37a039"],"0x6f69f8d0":["0x6f37a051"],"0x6f2735e0":["0x6f37a05e"],"0x6f3599f0":["0x6f37a065"],"0x6f1205ce":["0x6f37a0bc","0x6f37a0f3","0x6f37a130"]},"indirect":[["0x6f379cc7","dword ptr [eax + 0x13c]"],["0x6f379cea","dword ptr [eax + 0xec]"],["0x6f379e2c","dword ptr [edx + 0x1c]"],["0x6f379e53","dword ptr [eax]"],["0x6f379f1e","dword ptr [eax + 0x1b0]"],["0x6f379f3f","dword ptr [eax + 0xec]"],["0x6f37a02e","dword ptr [eax + 0x194]"],["0x6f37a09e","dword ptr [eax]"],["0x6f37a0de","dword ptr [eax]"],["0x6f37a117","dword ptr [eax]"]],"callers_total":{"0x6f34f3a0":479,"0x6f30e9a0":124,"0x6f1c3330":548,"0x6f272610":33,"0x6f0576f0":79,"0x6f677e90":8,"0x6f272380":45,"0x6f272340":1,"0x6f037350":1064,"0x6f1ccf30":51,"0x6f46ffc0":17,"0x6f037810":87,"0x6f24a530":33,"0x6f1bde60":48,"0x6f274c60":13,"0x6f1c8d30":19,"0x6f667470":273,"0x6f02fbf0":4602,"0x6f379120":7,"0x6f373c00":5,"0x6f271ab0":11,"0x6f3a7730":20,"0x6f78bfc0":29,"0x6f26ff80":18,"0x6f2758f0":4,"0x6f69f8d0":1,"0x6f2735e0":56,"0x6f3599f0":36,"0x6f1205ce":9058},"e8_callers":["0x6f3768a5"],"e9":[],"dw":[]},"key_callers":{"0x6f272340":1,"0x6f69f8d0":1,"0x6f677e90":8,"0x6f274c60":13,"0x6f46ffc0":17,"0x6f26ff80":18,"0x6f271ab0":11,"0x6f379120":7,"0x6f373c00":5,"0x6f2758f0":4,"0x6f2735e0":56,"0x6f3599f0":36,"0x6f78bfc0":29,"0x6f272610":33,"0x6f1c8d30":19,"0x6f667470":273,"0x6f02fbf0":4602,"0x6f037350":1064,"0x6f037810":87,"0x6f0576f0":79,"0x6f1205ce":9058,"0x6f1bde60":48,"0x6f1c3330":548,"0x6f1ccf30":51,"0x6f24a530":33,"0x6f272380":45,"0x6f30e9a0":124,"0x6f34f3a0":479,"0x6f3a7730":20},"gates":{"group_ja_site":"0x6f379ba3","group_ja":"ja 0x6f379b7e","budget_site":"0x6f379beb","budget_true":["mov eax, 0xc","sub eax, esi"],"budget_else":["mov dword ptr [ebp - 0x1c], 0xc"],"selcnt_call":"0x6f272610","q0_call":"0x6f379bdf","snap34_call":"0x6f379c14","apply120_call":"0x6f379e85","snap3c00_call":"0x6f379eca","wire_call":"0x6f37a051","realize_call":"0x6f37a05e","refresh_call":"0x6f37a065","slot101_call":"0x6f37a02e","tag":"0x6fb82838","tag_td":".?AV?$CAgentPtr@VCUnit@@@@"}},"dispatch":{"main":{"va":"0x6f3752c0","end":"0x6f3753f1","count":126,"sha16":"17fdaeeac255cea6","seq":["push ebp","mov ebp, esp","push ecx","push esi","mov esi, ecx","mov ecx, dword ptr [0x6fbe4238]","movzx eax, word ptr [ecx + 0x28]","push eax","call 0x6f1c3330","mov ecx, dword ptr [eax + 0x34]","call 0x6f272380","test eax, eax","jne 0x6f3752ec","xor eax, eax","pop esi","mov esp, ebp","pop ebp","ret 0x18","mov ecx, eax","call 0x6f651530","test eax, eax","je 0x6f3752e3","push ebx","push edi","mov ecx, esi","call 0x6f392c10","mov ecx, dword ptr [ebp + 0x10]","mov ebx, ecx","mov edx, dword ptr [ebp + 0x1c]","and ebx, 0x3ff","mov edi, dword ptr [ebp + 0x14]","or edx, eax","mov eax, dword ptr [ebp + 0xc]","mov dword ptr [ebp + 0x1c], edx","mov dword ptr [ebp - 4], 0","test bl, 1","je 0x6f375344","push edx","push edi","push ecx","push eax","push dword ptr [ebp + 8]","mov ecx, esi","call 0x6f375ea0","mov dword ptr [ebp - 4], eax","cmp eax, 1","je 0x6f375367","mov eax, dword ptr [ebp + 0xc]","mov ecx, dword ptr [ebp + 0x10]","mov edx, dword ptr [ebp + 0x1c]","test ebx, 0x280","je 0x6f37535f","push edx","push dword ptr [ebp + 0x18]","push edi","push ecx","push eax","push dword ptr [ebp + 8]","mov ecx, esi","call 0x6f376020","jmp 0x6f375362","mov eax, dword ptr [ebp - 4]","cmp eax, 1","jne 0x6f375375","pop edi","pop ebx","mov eax, 1","pop esi","mov esp, ebp","pop ebp","ret 0x18","test bl, 0x18","je 0x6f375393","mov eax, dword ptr [ebp + 0x10]","mov ecx, esi","push edi","push eax","mov eax, dword ptr [ebp + 0xc]","push eax","call 0x6f375100","pop edi","pop ebx","pop esi","mov esp, ebp","pop ebp","ret 0x18","add ebx, -2","cmp ebx, 0xfe","ja 0x6f3753e6","movzx eax, byte ptr [ebx + 0x6f375400]","jmp dword ptr [eax*4 + 0x6f3753f4]","push dword ptr [ebp + 0x18]","mov eax, dword ptr [ebp + 0x10]","mov ecx, esi","push edi","push eax","mov eax, dword ptr [ebp + 0xc]","push eax","push dword ptr [ebp + 8]","call 0x6f377a50","pop edi","pop ebx","pop esi","mov esp, ebp","pop ebp","ret 0x18","push dword ptr [ebp + 0x1c]","mov eax, dword ptr [ebp + 0xc]","mov ecx, esi","push edi","push eax","push dword ptr [ebp + 8]","call 0x6f377960","pop edi","pop ebx","pop esi","mov esp, ebp","pop ebp","ret 0x18","pop edi","pop ebx","xor eax, eax","pop esi","mov esp, ebp","pop ebp","ret 0x18"],"last":"ret 0x18"},"island":{"va":"0x6f3753f1","end":"0x6f375500","bytes":271,"pseudo":140,"jump_table":["0x6f3753ac","0x6f3753cb","0x6f3753e6"],"byte_table":[0,2,0,2,0,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,1,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,0,204],"hist":[[0,4],[1,1],[2,250],[204,1]],"kindmap":{"0":[2,4,6,256],"1":[32],"2":[3,5,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255],"204":[257]}},"neighbor":{"va":"0x6f375500","end":"0x6f37568c","count":115,"sha16":"de146a821564da94","seq":["push ebp","mov ebp, esp","sub esp, 8","mov dword ptr [ebp - 8], ecx","call 0x6f30e9a0","test eax, eax","je 0x6f37551a","xor eax, eax","mov esp, ebp","pop ebp","ret 4","mov eax, dword ptr [ebp + 8]","push esi","mov esi, dword ptr [eax + 0xc]","test esi, esi","je 0x6f375683","mov ecx, dword ptr [esi + 0x190]","test ecx, ecx","je 0x6f375683","push dword ptr [eax + 0x10]","call 0x6f399230","cmp eax, -1","je 0x6f375683","mov ecx, dword ptr [esi + 0x190]","push edi","push eax","mov edx, dword ptr [ecx + 4]","mov esi, dword ptr [ecx + eax*4 + 8]","mov dword ptr [ebp - 4], edx","mov edx, dword ptr [ecx + eax*4 + 0x10]","mov dword ptr [ebp + 8], edx","call 0x6f3986c0","mov edi, eax","cmp esi, dword ptr [0x6fa4a5d8]","jne 0x6f37557a","pop edi","xor eax, eax","pop esi","mov esp, ebp","pop ebp","ret 4","push ebx","call 0x6f33b410","xor ebx, ebx","cmp esi, dword ptr [0x6fa4a618]","jne 0x6f375594","call 0x6f2529a0","jmp 0x6f375667","cmp esi, dword ptr [0x6fa4a61c]","je 0x6f375662","cmp esi, dword ptr [0x6fa4a620]","je 0x6f375662","cmp esi, dword ptr [0x6fa4a624]","je 0x6f375662","cmp esi, dword ptr [0x6fa4a628]","je 0x6f375662","cmp esi, dword ptr [0x6fa4a62c]","je 0x6f375662","cmp esi, dword ptr [0x6fa4a630]","je 0x6f375662","cmp esi, dword ptr [0x6fa4a634]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a638]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a63c]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a640]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a644]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a648]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a64c]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a650]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a654]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a658]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a65c]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a660]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a664]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a668]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a66c]","je 0x6f37565c","cmp esi, dword ptr [0x6fa4a670]","jne 0x6f375667","mov ebx, edi","xor edi, edi","jmp 0x6f375667","call 0x6f252a10","mov ecx, dword ptr [ebp - 8]","push 0","push ebx","push edi","push dword ptr [ebp + 8]","push esi","push dword ptr [ebp - 4]","call 0x6f3752c0","pop ebx","pop edi","pop esi","mov esp, ebp","pop ebp","ret 4","xor eax, eax","pop esi","mov esp, ebp","pop ebp","ret 4"]},"walk":{"extent":["0x6f3752c0","0x6f37568c"],"count":381,"sha16":"7e1fab5add262d2f"},"caller3752":["0x6f375675","0x6f3762e0","0x6f376b60","0x6f377d34","0x6f39f4c7","0x6f3c2c44"],"caller3755":["0x6f375700"],"dw3755":[],"jt_targets":{"0":"0x6f3753ac","1":"0x6f3753cb","2":"0x6f3753e6"}},"deep":{"f3986c0":{"va":"0x6f3986c0","end":"0x6f3986ef","count":17,"sha16":"50f311632f9c0090","seq":["push ebp","mov ebp, esp","mov eax, ecx","mov ecx, dword ptr [ebp + 8]","mov edx, dword ptr [eax + ecx*4 + 0x20]","mov ecx, dword ptr [eax + ecx*4 + 0x18]","call 0x6f037350","test eax, eax","je 0x6f3986e9","cmp dword ptr [eax + 0xc], 0x2b61676c","jne 0x6f3986e9","mov eax, dword ptr [eax + 0x54]","pop ebp","ret 4","xor eax, eax","pop ebp","ret 4"]},"f399230":{"va":"0x6f399230","end":"0x6f399284","count":37,"sha16":"7709bbb2af29ca0b","seq":["push ebp","mov ebp, esp","push esi","mov esi, dword ptr [ebp + 8]","xor edx, edx","add ecx, 0x10","lea esp, [esp]","cmp esi, 1","jne 0x6f39925d","mov eax, dword ptr [ecx]","test eax, eax","je 0x6f399273","test al, 0x40","jne 0x6f399273","test eax, 0x2000","jne 0x6f399273","mov eax, edx","pop esi","pop ebp","ret 4","cmp esi, 4","jne 0x6f399273","mov eax, dword ptr [ecx]","test eax, eax","je 0x6f399273","test al, 0x40","jne 0x6f399273","test eax, 0x2000","jne 0x6f399256","inc edx","add ecx, 4","cmp edx, 2","jb 0x6f399240","or eax, 0xffffffff","pop esi","pop ebp","ret 4"]},"c3986c0":["0x6f375561","0x6f3761f4","0x6f3986b2","0x6f39c63f","0x6f39c64b","0x6f39c7c2","0x6f39f41a","0x6f3c2bc6"],"e93986c0":["0x6f37449a"],"c399230":["0x6f37553a","0x6f3761cd","0x6f38cc28","0x6f38cc44","0x6f39c66b"],"e9399230":["0x6f37453a"],"sentinel_site":"0x6fa4a5d8","sentinel":"0xd0142","next_const":"0xd0194","sites_in_c5b0":{"0x6f3986c0":["0x6f39c63f","0x6f39c64b"],"0x6f399230":["0x6f39c66b"]}},"sink":{"f0576f0":{"va":"0x6f0576f0","end":"0x6f057787","count":64,"sha16":"26f51df341f20ec5","seq":["push ebp","mov ebp, esp","sub esp, 8","mov dword ptr [ebp - 4], ecx","xor ecx, ecx","push edi","call 0x6f04efb0","mov edi, eax","test edi, edi","je 0x6f057780","push ebx","mov ebx, edi","and ebx, 7","push esi","push 0","lea esi, [ebx + ebx*2]","lea eax, [esi*4 + 0x6fbb8820]","mov ecx, eax","mov dword ptr [ebp - 8], eax","call 0x6f157840","mov ecx, dword ptr [esi*4 + 0x6fbb8888]","test ecx, ecx","jle 0x6f05773c","nop","cmp dword ptr [ecx + 0xc], edi","je 0x6f05774f","mov ecx, dword ptr [ecx + 8]","test ecx, ecx","jg 0x6f057730","mov ecx, dword ptr [ebp - 8]","push 0","call 0x6f158460","pop esi","pop ebx","xor eax, eax","pop edi","mov esp, ebp","pop ebp","ret","mov edx, dword ptr [ebp - 4]","call 0x6f05ade0","mov esi, eax","cmp ebx, -1","je 0x6f057777","cmp ebx, 8","sbb eax, eax","and ebx, 7","inc eax","push eax","lea eax, [ebx + ebx*2]","lea ecx, [eax*4 + 0x6fbb8820]","call 0x6f158460","mov eax, esi","pop esi","pop ebx","pop edi","mov esp, ebp","pop ebp","ret","xor eax, eax","pop edi","mov esp, ebp","pop ebp","ret"]},"f05ade0":{"va":"0x6f05ade0","end":"0x6f05ae51","count":51,"sha16":"bb0b117434bca082","seq":["push ebp","mov ebp, esp","push ecx","push esi","mov esi, ecx","push edi","mov edi, edx","test esi, esi","jne 0x6f05adfd","push 0x57","call 0x6f120622","pop edi","xor eax, eax","pop esi","mov esp, ebp","pop ebp","ret","lea eax, [esi + 0x10]","push ebx","mov ecx, eax","mov dword ptr [ebp - 4], eax","xor ebx, ebx","call 0x6f1577e0","mov ecx, dword ptr [esi + 0x1d0]","test ecx, ecx","jle 0x6f05ae40","cmp dword ptr [ecx + 8], edi","je 0x6f05ae3b","mov eax, dword ptr [esi + 0x1c8]","mov ecx, dword ptr [eax + ecx + 4]","test ecx, ecx","jg 0x6f05ae17","mov ecx, dword ptr [ebp - 4]","call 0x6f158440","mov eax, ebx","pop ebx","pop edi","pop esi","mov esp, ebp","pop ebp","ret","mov ebx, 1","mov ecx, dword ptr [ebp - 4]","call 0x6f158440","mov eax, ebx","pop ebx","pop edi","pop esi","mov esp, ebp","pop ebp","ret"]},"lock_enter":{"va":"0x6f157840","end":"0x6f15784f","count":6,"sha16":"06b7745affd9a5fa","seq":["push ebp","mov ebp, esp","mov edx, dword ptr [ebp + 8]","call 0x6f158610","pop ebp","ret 4"]},"lock_leave":{"va":"0x6f158460","end":"0x6f15846f","count":6,"sha16":"4ba370b8e6217908","seq":["push ebp","mov ebp, esp","mov edx, dword ptr [ebp + 8]","call 0x6f1586d0","pop ebp","ret 4"]},"c0576f0":79,"e9_0576f0":["0x6f09a995","0x6f09a9a5","0x6f09aa32"],"c05ade0":["0x6f057752"],"c_lock_enter":252,"c_lock_leave":414,"lock_array":"0x6fbb8820","bucket_heads":"0x6fbb8888","bss_8820_mapped":false,"bss_8888_mapped":false,"ordinal57":"push 0x57","inner_lock_enter":"0x6f1577e0","inner_lock_leave":"0x6f158440","ade0_count_off":"0x1d0","ade0_table_off":"0x1c8","elem_val_off":"0x8","elem_next_off":"0x4","tlsgetter":"0x6f04efb0","tls_site":"0x6f0576fc"},"six":{"hosts":[{"va":"0x6f157ed0","end":"0x6f157f1c","count":19,"sha16":"fb2ed6a027b135fc","seq":["mov ecx, 0x6fbe0c4c","call 0x6f157790","test eax, eax","je 0x6f157f1b","push 0x1400","push 0","push 0x6fbe0c70","call 0x6f7716ba","add esp, 0xc","mov ecx, 1","mov eax, 0x14","lea esp, [esp]","inc ecx","mov dword ptr [eax + 0x6fbe0c78], ecx","add eax, 0x14","cmp eax, 0x13ec","jb 0x6f157f00","mov dword ptr [0x6fbe2070], 1","ret"],"unit":"0x6fbe0c4c","e8_callers":["0x6f157470","0x6f157563","0x6f157680","0x6f1576bf","0x6f158370","0x6f1587f0","0x6f15882e"],"seq_site":["0x6f157ed5"]},{"va":"0x6f157f20","end":"0x6f157f6c","count":19,"sha16":"f2749887ba6180af","seq":["mov ecx, 0x6fbe2074","call 0x6f157790","test eax, eax","je 0x6f157f6b","push 0x1400","push 0","push 0x6fbe2098","call 0x6f7716ba","add esp, 0xc","mov ecx, 1","mov eax, 0x14","lea esp, [esp]","inc ecx","mov dword ptr [eax + 0x6fbe20a0], ecx","add eax, 0x14","cmp eax, 0x13ec","jb 0x6f157f50","mov dword ptr [0x6fbe3498], 1","ret"],"unit":"0x6fbe2074","e8_callers":["0x6f1574b0","0x6f1575f3","0x6f157690","0x6f157712","0x6f1583d0","0x6f158864","0x6f1588ee"],"seq_site":["0x6f157f25"]},{"va":"0x6f1581c0","end":"0x6f1581e4","count":8,"sha16":"8f852eaef19de438","seq":["mov ecx, 0x6fbdac08","call 0x6f157790","dec dword ptr [0x6fbdac28]","jne 0x6f1581d7","call 0x6f157cd0","push dword ptr [0x6fbdac0c]","call dword ptr [0x6f94e284]","ret"],"unit":"0x6fbdac08","e8_callers":[],"seq_site":["0x6f1581c5"]},{"va":"0x6f1581f0","end":"0x6f15821d","count":12,"sha16":"8f05b5678d8073b3","seq":["mov ecx, 0x6fbdac08","call 0x6f157790","mov eax, dword ptr [0x6fbdac28]","mov ecx, eax","inc eax","mov dword ptr [0x6fbdac28], eax","test ecx, ecx","jne 0x6f158210","call 0x6f1580a0","push dword ptr [0x6fbdac0c]","call dword ptr [0x6f94e284]","ret"],"unit":"0x6fbdac08","e8_callers":["0x6f157103"],"seq_site":["0x6f1581f5"]},{"va":"0x6f160390","end":"0x6f160480","count":62,"sha16":"b65624562977951f","seq":["push ebp","mov ebp, esp","push ecx","mov dword ptr [ebp - 4], ecx","lea ecx, [ebp - 4]","call 0x6f161210","mov ecx, 0x6fbe34e8","call 0x6f157790","cmp dword ptr [0x6fbe3520], 0","je 0x6f160470","mov eax, dword ptr [ebp - 4]","test al, 2","je 0x6f1603d3","dec dword ptr [0x6fbe3510]","jne 0x6f1603d3","mov ecx, dword ptr [0x6fbe3520]","call 0x6f1667c0","mov eax, dword ptr [ebp - 4]","test al, 4","je 0x6f1603dd","dec dword ptr [0x6fbe351c]","test al, 0x20","je 0x6f1603f7","dec dword ptr [0x6fbe3518]","jne 0x6f1603f7","mov ecx, dword ptr [0x6fbe3520]","call 0x6f161b10","mov eax, dword ptr [ebp - 4]","test al, 0x10","je 0x6f160411","dec dword ptr [0x6fbe3514]","jne 0x6f160411","mov ecx, dword ptr [0x6fbe3520]","call 0x6f167ff0","mov eax, dword ptr [ebp - 4]","test al, 1","je 0x6f16042b","dec dword ptr [0x6fbe350c]","jne 0x6f16042b","mov ecx, dword ptr [0x6fbe3520]","call 0x6f163120","mov eax, dword ptr [ebp - 4]","test al, 8","je 0x6f160470","dec dword ptr [0x6fbe3508]","jne 0x6f160470","mov ecx, dword ptr [0x6fbe3520]","call 0x6f15de40","mov ecx, dword ptr [0x6fbe3520]","call 0x6f1600b0","mov eax, dword ptr [0x6fbe34dc]","mov dword ptr [0x6fbe3520], 0","test eax, eax","je 0x6f160470","push eax","call 0x6f1206ac","mov dword ptr [0x6fbe34dc], 0","push dword ptr [0x6fbe34ec]","call dword ptr [0x6f94e284]","mov esp, ebp","pop ebp","ret"],"unit":"0x6fbe34e8","e8_callers":["0x6f161568"],"seq_site":["0x6f1603a4"]},{"va":"0x6f161340","end":"0x6f161597","count":163,"sha16":"34c87a1eb89943b2","seq":["push ebp","mov ebp, esp","push -1","push 0x6f8ba8a7","mov eax, dword ptr fs:[0]","push eax","sub esp, 0xac","mov eax, dword ptr [0x6fb6a774]","xor eax, ebp","mov dword ptr [ebp - 0x10], eax","push ebx","push esi","push edi","push eax","lea eax, [ebp - 0xc]","mov dword ptr fs:[0], eax","mov dword ptr [ebp - 0xa8], edx","mov ebx, ecx","lea ecx, [ebp - 0xa8]","call 0x6f161210","mov ecx, 0x6fbe34e8","call 0x6f157790","mov edx, dword ptr [ebp - 0xa8]","xor esi, esi","mov edi, 1","test dl, 8","je 0x6f16149c","mov eax, dword ptr [0x6fbe3508]","lea esi, [edi + 7]","mov ecx, eax","inc eax","mov dword ptr [0x6fbe3508], eax","test ecx, ecx","jne 0x6f16149c","lea eax, [ebp - 0xb0]","mov dword ptr [0x6fbe34dc], ecx","push eax","call dword ptr [0x6f94e1e0]","mov dword ptr [0x6fbe34e0], eax","test eax, eax","je 0x6f161400","mov edx, dword ptr [ebp - 0xac]","mov ecx, dword ptr [ebp - 0xb0]","call 0x6f77167f","movss xmm1, dword ptr [0x6f95668c]","cvtsd2ss xmm0, xmm0","divss xmm1, xmm0","movss dword ptr [0x6fbe34e4], xmm1","jmp 0x6f16140a","mov dword ptr [0x6fbe34e4], 0","lea eax, [ebp - 0xa4]","mov dword ptr [ebp - 0xa4], 0x94","push eax","call dword ptr [0x6f94e1fc]","test eax, eax","je 0x6f161434","cmp dword ptr [ebp - 0xa0], 5","mov dword ptr [0x6fbe3534], edi","jb 0x6f16143e","mov dword ptr [0x6fbe3534], 0","push 0","push 0x778","push 0x6f9636dc","push 0x634","call 0x6f120628","mov dword ptr [ebp - 0xb8], eax","mov dword ptr [ebp - 0xb4], eax","mov dword ptr [ebp - 4], 0","test eax, eax","je 0x6f161474","mov ecx, eax","call 0x6f15b330","jmp 0x6f161476","xor eax, eax","mov dword ptr [0x6fbe3520], eax","mov ecx, dword ptr [0x6fbe3520]","push ebx","mov dword ptr [ebp - 4], 0xffffffff","call 0x6f15dec0","test eax, eax","je 0x6f161564","mov edx, dword ptr [ebp - 0xa8]","test dl, 1","je 0x6f1614cf","mov eax, dword ptr [0x6fbe350c]","or esi, 1","mov ecx, eax","inc eax","mov dword ptr [0x6fbe350c], eax","test ecx, ecx","jne 0x6f1614cf","mov ecx, dword ptr [0x6fbe3520]","push ebx","call 0x6f163220","test eax, eax","je 0x6f161564","mov edx, dword ptr [ebp - 0xa8]","test dl, 0x10","je 0x6f1614fe","mov eax, dword ptr [0x6fbe3514]","or esi, 0x10","mov ecx, eax","inc eax","mov dword ptr [0x6fbe3514], eax","test ecx, ecx","jne 0x6f1614fe","mov ecx, dword ptr [0x6fbe3520]","push ebx","call 0x6f1680d0","test eax, eax","je 0x6f161564","mov edx, dword ptr [ebp - 0xa8]","test dl, 0x20","je 0x6f16152d","mov eax, dword ptr [0x6fbe3518]","or esi, 0x20","mov ecx, eax","inc eax","mov dword ptr [0x6fbe3518], eax","test ecx, ecx","jne 0x6f16152d","mov ecx, dword ptr [0x6fbe3520]","push ebx","call 0x6f161b70","test eax, eax","je 0x6f161564","mov edx, dword ptr [ebp - 0xa8]","test dl, 4","je 0x6f16153b","or esi, 4","inc dword ptr [0x6fbe351c]","test dl, 2","je 0x6f16156d","mov eax, dword ptr [0x6fbe3510]","or esi, 2","mov ecx, eax","inc eax","mov dword ptr [0x6fbe3510], eax","test ecx, ecx","jne 0x6f16156d","mov ecx, dword ptr [0x6fbe3520]","push ebx","call 0x6f1668d0","test eax, eax","jne 0x6f16156d","mov ecx, esi","xor edi, edi","call 0x6f160390","push dword ptr [0x6fbe34ec]","call dword ptr [0x6f94e284]","mov eax, edi","mov ecx, dword ptr [ebp - 0xc]","mov dword ptr fs:[0], ecx","pop ecx","pop edi","pop esi","pop ebx","mov ecx, dword ptr [ebp - 0x10]","xor ecx, ebp","call 0x6f771125","mov esp, ebp","pop ebp","ret"],"unit":"0x6fbe34e8","e8_callers":[],"seq_site":["0x6f161386"]}],"units":["0x6fbe0c4c","0x6fbe2074","0x6fbdac08","0x6fbe34e8"],"f157790_sites":{"0x6fbe0c4c":["0x6f157ed5"],"0x6fbe2074":["0x6f157f25"],"0x6fbdac08":["0x6f1581c5","0x6f1581f5"],"0x6fbe34e8":["0x6f1603a4","0x6f161386"],"0x6fbe349c":["0x6f1595c5","0x6f1596a3","0x6f159739","0x6f159b0a","0x6f159d06","0x6f159da3","0x6f159df7"]},"init_consts":{"h0":{"memset_dst":"0x6fbe0c70","memset_len":"0x1400","loop_base":"0x6fbe0c78","stride":"0x14","loop_end":"0x13ec","flag":"0x6fbe2070"},"h1":{"memset_dst":"0x6fbe2098","memset_len":"0x1400","loop_base":"0x6fbe20a0","stride":"0x14","loop_end":"0x13ec","flag":"0x6fbe3498"},"h2_cnt":"0x6fbdac28","h2_cs":"0x6fbdac0c","memset_iat":"0x6f7716ba"}},"mask":{"f1ccf30":{"va":"0x6f1ccf30","end":"0x6f1ccf63","count":17,"sha16":"39edccb781e1451e","seq":["push ebp","mov ebp, esp","push dword ptr [ebp + 8]","call 0x6f1c3330","mov ecx, eax","call 0x6f23de10","lea ecx, [eax + 0x98]","call 0x6f039860","mov ecx, dword ptr [ebp + 0xc]","mov edx, 1","shl edx, cl","and eax, edx","neg eax","sbb eax, eax","neg eax","pop ebp","ret 8"]},"call_23de10_site":"0x6f1ccf3d","call_039860_site":"0x6f1ccf48","lea_off":"lea ecx, [eax + 0x98]","ret":"ret 8","c1ccf30":51},"realloc":{"f3a8c00":{"va":"0x6f3a8c00","end":"0x6f3a8d3f","count":117,"sha16":"58fd8ee61002bbe6","seq":["push ebp","mov ebp, esp","push ecx","push ebx","mov ebx, ecx","push esi","mov esi, dword ptr [ebp + 8]","push edi","mov edi, esi","mov ecx, dword ptr [ebx + 8]","mov dword ptr [ebp - 4], ecx","cmp esi, dword ptr [ebx + 4]","jae 0x6f3a8c68","lea esi, [esi + esi*2]","lea esi, [esi + 1]","lea esi, [ecx + esi*4]","lea ecx, [esi - 4]","call 0x6f3b6290","mov edx, dword ptr [esi]","test edx, edx","je 0x6f3a8c59","mov ecx, dword ptr [esi + 4]","test ecx, ecx","jg 0x6f3a8c3b","not ecx","jmp 0x6f3a8c42","mov eax, esi","sub eax, dword ptr [edx + 4]","add ecx, eax","mov dword ptr [ecx], edx","mov ecx, dword ptr [esi]","mov eax, dword ptr [esi + 4]","mov dword ptr [ecx + 4], eax","mov dword ptr [esi], 0","mov dword ptr [esi + 4], 0","inc edi","add esi, 0xc","cmp edi, dword ptr [ebx + 4]","jb 0x6f3a8c22","mov esi, dword ptr [ebp + 8]","mov ecx, dword ptr [ebp - 4]","push 0x10","push -2","lea edi, [esi + esi*2]","mov dword ptr [ebx], esi","push 0x6fb8dfdc","shl edi, 2","push edi","push ecx","call 0x6f12062e","mov dword ptr [ebx + 8], eax","test eax, eax","jne 0x6f3a8d36","push eax","push -2","push 0x6fb8dfdc","push edi","call 0x6f120628","mov ecx, dword ptr [ebp - 4]","mov dword ptr [ebx + 8], eax","test ecx, ecx","je 0x6f3a8d36","mov edi, dword ptr [ebx + 4]","cmp esi, edi","cmovb edi, esi","test edi, edi","je 0x6f3a8d27","mov eax, 0xfffffffc","lea esi, [ecx + 4]","sub eax, ecx","mov dword ptr [ebp + 8], eax","lea edx, [eax + esi]","add edx, dword ptr [ebx + 8]","je 0x6f3a8ce4","lea ecx, [edx + 4]","mov dword ptr [ecx], 0","mov dword ptr [ecx + 4], 0","mov eax, dword ptr [esi - 4]","mov dword ptr [ecx], ecx","not ecx","mov dword ptr [edx], eax","mov dword ptr [edx + 8], ecx","lea ecx, [esi - 4]","call 0x6f3b6290","mov edx, dword ptr [esi]","test edx, edx","je 0x6f3a8d1b","mov ecx, dword ptr [esi + 4]","test ecx, ecx","jg 0x6f3a8cfd","not ecx","jmp 0x6f3a8d04","mov eax, esi","sub eax, dword ptr [edx + 4]","add ecx, eax","mov dword ptr [ecx], edx","mov ecx, dword ptr [esi]","mov eax, dword ptr [esi + 4]","mov dword ptr [ecx + 4], eax","mov dword ptr [esi], 0","mov dword ptr [esi + 4], 0","mov eax, dword ptr [ebp + 8]","add esi, 0xc","dec edi","jne 0x6f3a8cc0","mov ecx, dword ptr [ebp - 4]","push 0","push -2","push 0x6fb8dfdc","push ecx","call 0x6f1205ce","pop edi","pop esi","pop ebx","mov esp, ebp","pop ebp","ret 4"]},"calls":{"0x6f12062e":["0x6f3a8c7b"],"0x6f120628":["0x6f3a8c94"],"0x6f1205ce":["0x6f3a8d31"],"0x6f3b6290":["0x6f3a8c25","0x6f3a8ce7"]},"callers":["0x6f3ad7e9","0x6f3b032d"],"tag":"0x6fb8dfdc","tag_td":".?AV?$TSExplicitList@UBu"},"ev40":{"probe_sha":"22a375e2c270d21d1a85452ff98ce7830bdc95e4b9a9bdd97d5649da71d50d60","summary_sha":"d01355538abb5d3b3b6a3ddf1deb6254185abb2f5d4c7a2fbbcb285cb36176ff","probe_bytes":187084,"summary_bytes":6804,"has_1498":2,"has_1490":0,"old_probe_sha":"ba2f1e0d7983dc3bfa0cd16b59fbfece392804d0600f20fca1373155a531ef6f","old_summary_sha":"a8cb2a0418deeca2ff2b45a9d02e0649ddc4443fc6ff3003faeb7f3b3b8f92a3"},"ev41_summary_has_1490_ref":true,"tokens":[["docs/evidence/e0328.md","## \u589e\u8865\u4e94\u5341\u4e09\uff082026-12-20 R578 BATTLE-CINEGATE-EV7"],["docs/evidence/e0328.md","\u6cbf\u7559\u79fb\u4ea4\uff08R579 \u8d77\u00b7\u6309\u9700\u57df\u7a97\uff09"],["docs/evidence/e0328.md","\u9501\u5355\u5143\u60f0\u5efa+\u8fdb\u5165"],["docs/evidence/e0328.md","E-0129 DAT_6fbb8888 sink \u6876\u65e2\u6863"],["docs/evidence/e0213.md","0x30064\u2192FUN_6f375500"],["docs/evidence/e0213.md","\u547d\u4ee4\u5361\u6309\u94ae\u8ba2\u5355\u6d3e\u53d1"],["docs/evidence/e0213.md","byte \u8868 @0x6f375400"],["docs/evidence/e0213.md","UI \u57df realize \u603b\u5206\u6d3e\u4f53"],["docs/evidence/e0213.md","FUN_6f3986c0(rec,0)"],["docs/evidence/e0262.md","\u7ec4\u5524\u56de\uff08SelectControlGroup\uff09UI \u5199\u65b9"],["docs/evidence/e0262.md","\u7ec4\u53f7>10 \u62d2"],["docs/evidence/e0335.md","\u9884\u7b97 0xc"],["docs/evidence/e0250.md","gs\u00d7owner \u6838"],["docs/evidence/e0310.md","\u7a7a\u8ba2\u5355\u8fd4\u54e8\u5175"],["docs/evidence/e0313.md","0x6fbb8820 \u9501\u7ec4/0x6fbb8888 \u6876\u94fe"],["docs/evidence/e0325.md","\u6a21\u6001\u7a97\u67e5\u8be2"],["docs/evidence/e0341.md","\u4e92\u65a5 lock"],["docs/evidence/e0340.md","stat \u8bfb\u6838"],["docs/evidence/e0245.md","\u53d6\u6001\u4ee3\u7406"],["evidence/summaries/e0067-netstore.txt","6f157790"],["docs/tracks/tr-battle.md","R578\uff082026-12-20\uff09BATTLE-CINEGATE-EV7"],["evidence/summaries/e0328-cinegate-ev41.txt","\u52d8\u6b63 R577\u300e[0x6f376360"],["evidence/parsers/_dump/e0260/0x6f379b40.c","FUN_6f379b40"],["evidence/summaries/slot3-arms-ev-bodies-20261215.txt","0x30064\u21920x6f39f3e0"]]}''')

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
tva, toff, trsize = tsec[1], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

IDX = {}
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
    IDX.setdefault((_site + 5 + int.from_bytes(traw[_i + 1 : _i + 5], "little", signed=True)) & 0xFFFFFFFF, []).append((_site, traw[_i]))


def e8_callers(target):
    return [s for s, c in IDX.get(target, []) if c == 0xE8]


def e9_sites(target):
    return [(s, c) for s, c in IDX.get(target, [])]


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


def read_cstr(va, maxn=48):
    return rd(va, maxn).split(b"\x00")[0].decode("utf-8", errors="replace")


def blob(path):
    b = _sp.run(["git", "cat-file", "blob", "HEAD:" + path], capture_output=True).stdout
    return b.decode("utf-8", errors="replace")


def body_by(va, end, pin, label):
    off0, off1 = va2off(va), va2off(end)
    ins, cur = [], off0
    while cur < off1:
        it = next(md.disasm(data[cur : cur + 16], va + (cur - off0)), None)
        if it is None:
            a, sz, mn, op = va + (cur - off0), 1, "(bad)", data[cur : cur + 1].hex()
        else:
            a, sz, mn, op = it.address, it.size, it.mnemonic, it.op_str
        ins.append((a, sz, f"{mn} {op}".rstrip()))
        cur += sz
    eq(f"{label} extent/条数/sha16", [hex(ins[0][0]), hex(ins[-1][0] + ins[-1][1]), len(ins), body_sha(va, end)[:16]],
       [pin["va"], pin["end"], pin["count"], pin["sha16"]])
    seq_check(ins, pin["seq"], label)
    return ins


R = P["recall"]

# ══════════════ E1 主面① FUN_6f379b40 组唤回体 ══════════════
_ins = []
for _s in R["segs"]:
    _si = body_by(int(_s["va"], 16), int(_s["end"], 16), _s, f"E1 组唤回段 {_s['name']}")
    _ins.extend(_si)
eq("E1 组唤回六段条数守恒 543", len(_ins), R["count"])
eq("E1 组唤回 span sha", body_sha(int(R["va"], 16), int(R["end"], 16)), R["sha"])
eq("E1 组唤回末条 ret 4（末条起点 0x6f37a149·span 右界 0x6f37a14c）", [_ins[-1][2], hex(_ins[-1][0] + _ins[-1][1])], ["ret 4", R["end"]])
C = R["census"]
_calls, _ind = {}, []
for a, s, t in _ins:
    mn, _, op = t.partition(" ")
    if mn == "call":
        if "ptr [" in op:
            _ind.append([hex(a), op])
        else:
            _calls.setdefault(op, []).append(hex(a))
eq("E1 E8 靶/站", [len(_calls), sum(len(v) for v in _calls.values())], [C["targets"], C["sites"]])
eq("E1 E8 站表", _calls, C["calls"])
eq("E1 间接调用 10 站", _ind, C["indirect"])
eq("E1 全镜像 caller 计数表", {k: len(e8_callers(int(k, 16))) for k in C["calls"]}, C["callers_total"])
eq("E1 本体 E8 caller 恰 1（R578 站 0x6f3768a5 join）", [hex(x) for x in e8_callers(int(R["va"], 16))], C["e8_callers"])
eq("E1 E9 零·dword 零", [[hex(x) for x, c in e9_sites(int(R["va"], 16)) if c == 0xE9], dwords_refs(int(R["va"], 16))], [[], []])
eq("E1 关键 callee 全镜像 caller 计数（机读 vs recon 独立表）", {k: len(e8_callers(int(k, 16))) for k in R["key_callers"]}, R["key_callers"])
G = R["gates"]
eq("E1 组号上界门（unsigned ja·0..10 十一组）", [norm(_ins[36][2]), hex(_ins[36][0])], [G["group_ja"], G["group_ja_site"]])
_eq = {"s1": _ins[59][2] + " | " + _ins[60][2], "else": _ins[63][2]}
eq("E1 预算公式（q(0) 真→12−FUN_6f272610(sel)）", [_eq["s1"].split(" | ")[0], _eq["s1"].split(" | ")[1]], G["budget_true"])
eq("E1 预算 else 臂", _eq["else"], G["budget_else"][0])
_eq2 = {"snap": _calls.get("0x6f272340"), "wire": _calls.get("0x6f69f8d0"), "realize": _calls.get("0x6f2735e0"),
        "refresh": _calls.get("0x6f3599f0"), "slot101": [x for x in _ind if x[0] == "0x6f37a02e"], "apply": _calls.get("0x6f379120"),
        "snap9": _calls.get("0x6f373c00")}
eq("E1 专用原语站（FUN_6f272340 caller 恰 1 全镜像/FUN_6f69f8d0 caller 恰 1 全镜像）",
   [_eq2["snap"], _eq2["wire"]], [["0x6f379c14"], ["0x6f37a051"]])
eq("E1 应用/快照/Realize/刷新站＋slot101 间接调用（vt+0x194）", [_eq2["apply"], _eq2["snap9"], _eq2["realize"], _eq2["refresh"], _eq2["slot101"]],
   [[G["apply120_call"]], [G["snap3c00_call"]], [G["realize_call"]], [G["refresh_call"]], [[G["slot101_call"], "dword ptr [eax + 0x194]"]]])
eq("E1 三数组释放 tag＝TD 串", [G["tag"], read_cstr(int(G["tag"], 16), 24)], [G["tag"], G["tag_td"][:24]])

# ══════════════ E2 FUN_6f3752c0 真界三分（首钉）＋ FUN_6f375500 邻体 ══════════════
D = P["dispatch"]
_m = body_by(int(D["main"]["va"], 16), int(D["main"]["end"], 16), D["main"], "E2 总分派体主代码")
eq("E2 主代码末条 ret 0x18（6 栈参·e0213 ⑥-b join）", _m[-1][2], D["main"]["last"])
_w = []
_off = va2off(int(D["walk"]["extent"][0], 16))
_e = va2off(int(D["walk"]["extent"][1], 16))
_v = int(D["walk"]["extent"][0], 16)
_cur = _off
while _cur < _e:
    _it = next(md.disasm(data[_cur : _cur + 16], _v + (_cur - _off)), None)
    _w.append(norm(f"{_it.mnemonic} {_it.op_str}".rstrip()))
    _cur += _it.size
    _v2 = _it.address + _it.size
eq("E2 walk 假域（岛＋邻体吞并）381 条", [len(_w), _v2 - _v], [D["walk"]["count"], int(D["walk"]["extent"][1], 16) - _v])
eq("E2 跳表 3 项", [hex(u32(0x6F3753F4 + 4 * i)) for i in range(3)], D["island"]["jump_table"])
eq("E2 字节表 256 项", list(rd(0x6F375400, 0x100)), D["island"]["byte_table"])
from collections import Counter as _C
eq("E2 字节表直方图", [list(x) for x in sorted(_C(rd(0x6F375400, 0x100)).items())], D["island"]["hist"])
_km = {}
_bt = rd(0x6F375400, 0x100)
for _k in range(2, 0x102):
    _km.setdefault(_bt[_k - 2], []).append(_k)
eq("E2 kind→表值映射（e0213 ⑥-b 读法机读对拍）", {str(k): v for k, v in sorted(_km.items())}, D["island"]["kindmap"])
eq("E2 跳表三靶", D["jt_targets"], {"0": hex(0x6F3753AC), "1": hex(0x6F3753CB), "2": hex(0x6F3753E6)})
_n = body_by(int(D["neighbor"]["va"], 16), int(D["neighbor"]["end"], 16), D["neighbor"], "E2 邻体 FUN_6f375500（0x30064 命令卡订单派发臂）")
eq("E2 FUN_6f375500 E8 caller 谱", [hex(x) for x in e8_callers(int(D["neighbor"]["va"], 16))], D["caller3755"])
eq("E2 FUN_6f375500 dword 引用", dwords_refs(int(D["neighbor"]["va"], 16)), D["dw3755"])
eq("E2 FUN_6f3752c0 caller 六容器（e0213 ⑥-b join）", [hex(x) for x in e8_callers(int(D["main"]["va"], 16))], D["caller3752"])
_d01 = {"sentinel": hex(u32(0x6FA4A5D8)), "site": "0x6f375568"}
eq("E2 邻体内 0xd0142 哨兵比较站", _d01["sentinel"], "0xd0142")

# ══════════════ E3 FUN_6f39c5b0 深面 ══════════════
DP = P["deep"]
body_by(int(DP["f3986c0"]["va"], 16), int(DP["f3986c0"]["end"], 16), DP["f3986c0"], "E3 FUN_6f3986c0（TRef 对解析＋'lga+' 门→[obj+0x54]）")
body_by(int(DP["f399230"]["va"], 16), int(DP["f399230"]["end"], 16), DP["f399230"], "E3 FUN_6f399230（两槽旗值 1/4 匹配）")
eq("E3 FUN_6f3986c0 caller 谱", [hex(x) for x in e8_callers(0x6F3986C0)], DP["c3986c0"])
eq("E3 FUN_6f3986c0 E9（函数指针通道）", [hex(x) for x, c in e9_sites(0x6F3986C0) if c == 0xE9], DP["e93986c0"])
eq("E3 FUN_6f399230 caller 谱", [hex(x) for x in e8_callers(0x6F399230)], DP["c399230"])
eq("E3 空订单哨兵常量（GetIssuedOrderId·e0310 join）", [DP["sentinel_site"], hex(u32(0x6FA4A5D8)), hex(u32(0x6FA4A5DC))], [DP["sentinel_site"], DP["sentinel"], DP["next_const"]])
eq("E3 FUN_6f39c5b0 内站表", {"0x6f3986c0": [hex(x) for x in e8_callers(0x6F3986C0) if 0x6F39C5B0 <= x < 0x6F39C71F],
                              "0x6f399230": [hex(x) for x in e8_callers(0x6F399230) if 0x6F39C5B0 <= x < 0x6F39C71F]}, DP["sites_in_c5b0"])

# ══════════════ E4 ④ sink 链谓词 ══════════════
S = P["sink"]
body_by(int(S["f0576f0"]["va"], 16), int(S["f0576f0"]["end"], 16), S["f0576f0"], "E4 FUN_6f0576f0（TLS 键 8 桶 sink 查询）")
body_by(int(S["f05ade0"]["va"], 16), int(S["f05ade0"]["end"], 16), S["f05ade0"], "E4 FUN_6f05ade0（sink 节点 +8 值链谓词）")
body_by(int(S["lock_enter"]["va"], 16), int(S["lock_enter"]["end"], 16), S["lock_enter"], "E4 锁封装 FUN_6f157840（→FUN_6f158610）")
body_by(int(S["lock_leave"]["va"], 16), int(S["lock_leave"]["end"], 16), S["lock_leave"], "E4 锁封装 FUN_6f158460（→FUN_6f1586d0）")
eq("E4 FUN_6f0576f0 E8 caller 数", len(e8_callers(0x6F0576F0)), S["c0576f0"])
eq("E4 FUN_6f05ade0 caller 恰 1（=FUN_6f0576f0）", [hex(x) for x in e8_callers(0x6F05ADE0)], S["c05ade0"])
eq("E4 锁封装 caller 数（recon 独立读数）", [len(e8_callers(0x6F157840)), len(e8_callers(0x6F158460))], [S["c_lock_enter"], S["c_lock_leave"]])
eq("E4 桶带双址 BSS（va2off 拒读机证）", [in_mapped(0x6FBB8820), in_mapped(0x6FBB8888)], [S["bss_8820_mapped"], S["bss_8888_mapped"]])
eq("E4 桶带常量＋TLS 取键体/站", [S["lock_array"], S["bucket_heads"], S["tlsgetter"], S["tls_site"]], ["0x6fbb8820", "0x6fbb8888", "0x6f04efb0", "0x6f0576fc"])
eq("E4 FUN_6f05ade0 Ordinal 0x57 断言（e0313 join）＋内外锁", [S["ordinal57"], S["inner_lock_enter"], S["inner_lock_leave"]],
   ["push 0x57", hex(0x6F1577E0), hex(0x6F158440)])

# ══════════════ E5 ⑥ 六宿主 ══════════════
SX = P["six"]
eq("E5 四锁单元 BSS 拒读", [in_mapped(int(u, 16)) for u in SX["units"]], [False, False, False, False])
eq("E5 FUN_6f157790 13 站按单元聚合（R578 七站复钉＋新五站）", SX["f157790_sites"],
   {"0x6fbe0c4c": ["0x6f157ed5"], "0x6fbe2074": ["0x6f157f25"], "0x6fbdac08": ["0x6f1581c5", "0x6f1581f5"],
    "0x6fbe34e8": ["0x6f1603a4", "0x6f161386"], "0x6fbe349c": ["0x6f1595c5", "0x6f1596a3", "0x6f159739", "0x6f159b0a", "0x6f159d06", "0x6f159da3", "0x6f159df7"]})
for _h in SX["hosts"]:
    body_by(int(_h["va"], 16), int(_h["end"], 16), _h, f"E5 宿主 FUN_{_h['va'][2:]}")
    eq(f"E5 宿主 FUN_{_h['va'][2:]} E8 caller 谱", [hex(x) for x in e8_callers(int(_h["va"], 16))], _h["e8_callers"])
    eq(f"E5 宿主 FUN_{_h['va'][2:]} 内 FUN_6f157790 站", [hex(x) for x in e8_callers(0x6F157790) if int(_h["va"], 16) <= x < int(_h["end"], 16)], _h["seq_site"])
eq("E5 惰建常量对（0x1400/0x14/0x13ec/旗）", SX["init_consts"],
   {"h0": {"memset_dst": "0x6fbe0c70", "memset_len": "0x1400", "loop_base": "0x6fbe0c78", "stride": "0x14", "loop_end": "0x13ec", "flag": "0x6fbe2070"},
    "h1": {"memset_dst": "0x6fbe2098", "memset_len": "0x1400", "loop_base": "0x6fbe20a0", "stride": "0x14", "loop_end": "0x13ec", "flag": "0x6fbe3498"},
    "h2_cnt": "0x6fbdac28", "h2_cs": "0x6fbdac0c", "memset_iat": "0x6f7716ba"})

# ══════════════ E6 ⑦ FUN_6f1ccf30 ══════════════
M = P["mask"]
body_by(int(M["f1ccf30"]["va"], 16), int(M["f1ccf30"]["end"], 16), M["f1ccf30"], "E6 FUN_6f1ccf30（gs×owner 核·e0250 增补二十三 join）")
eq("E6 链站/位移/E9 caller 数", [M["call_23de10_site"], M["call_039860_site"], M["lea_off"], M["ret"], len(e8_callers(0x6F1CCF30))],
   ["0x6f1ccf3d", "0x6f1ccf48", "lea ecx, [eax + 0x98]", "ret 8", 51])

# ══════════════ E7 ⑧ FUN_6f3a8c00 ══════════════
Z = P["realloc"]
body_by(int(Z["f3a8c00"]["va"], 16), int(Z["f3a8c00"]["end"], 16), Z["f3a8c00"], "E7 FUN_6f3a8c00（TSExpl 桶数组存储重分配）")
_cl = {}
_si = []
_va = int(Z["f3a8c00"]["va"], 16)
while _va < int(Z["f3a8c00"]["end"], 16):
    _it = next(md.disasm(data[va2off(_va) : va2off(_va) + 16], _va), None)
    _si.append((_it.address, _it.size, f"{_it.mnemonic} {_it.op_str}".rstrip()))
    _va += _it.size
for a, s, t in _si:
    mn, _, op = t.partition(" ")
    if mn == "call" and op.startswith("0x"):
        _cl.setdefault(op, []).append(hex(a))
eq("E7 callee 站表（6f12062e/6f120628/6f1205ce/6f3b6290）", _cl, Z["calls"])
eq("E7 caller 谱", [hex(x) for x in e8_callers(0x6F3A8C00)], Z["callers"])
eq("E7 分配 tag＝TD 串（TSExpl 模板类）", [Z["tag"], read_cstr(int(Z["tag"], 16), 16)], [Z["tag"], Z["tag_td"][:16]])

# ══════════════ E8 ⑨ ev40 重锁机读 ══════════════
V4 = P["ev40"]
_pb = open("evidence/parsers/probe_e0328_cinegate_ev40.py", "rb").read()
_sb = open("evidence/summaries/e0328-cinegate-ev40.txt", "rb").read()
eq("E8 ev40 探针现 sha256（重锁后）", hashlib.sha256(_pb).hexdigest(), V4["probe_sha"])
eq("E8 ev40 摘要现 sha256（重锁后）", hashlib.sha256(_sb).hexdigest(), V4["summary_sha"])
eq("E8 ev40 字节数不变（仅 token 替换）", [len(_pb), len(_sb)], [V4["probe_bytes"], V4["summary_bytes"]])
eq("E8 ev40 含 1498B×2·零 1490B", [_pb.count(b"1498B") + _sb.count(b"1498B"), _pb.count(b"1490B") + _sb.count(b"1490B")], [V4["has_1498"], V4["has_1490"]])
check("E8 旧哈希仅存于 e0328 历史节文字（历史节不回改机证）", V4["old_summary_sha"] in blob("docs/evidence/e0328.md") and V4["old_probe_sha"] in blob("docs/evidence/e0328.md"))
check("E8 ev41 摘要勘正引用（『1490B』字面）在档", P["ev41_summary_has_1490_ref"])

# ══════════════ E9 provenance join ══════════════
for _i, (_p, _t) in enumerate(P["tokens"]):
    check(f"E9 provenance {_p.rsplit('/', 1)[-1]} #{_i + 1}", _t in blob(_p))
check("E9 EVIDENCE.md E-0328 行在档", "E-0328" in blob("docs/EVIDENCE.md"))

# ── 摘要 ──
lines = [
    f"{SUMMARY_TAG}（R578 节沿留移交）探针摘要",
    f"Game.dll sha256 {sha}",
    "E1 主面①＝**FUN_6f379b40＝组唤回 SelectControlGroup UI 写方 own-body 543 条全 SEQ**（真界 [0x6f379b40,0x6f37a14c) 1548B sha 4992b47e…·六段 "
    + "／".join(s["name"] + ":" + str(s["count"]) for s in R["segs"]) +
    "·E8 直调 29 靶 41 站＋间接 10 站（vt+0x13c/0xec/0x1c/[]/0x1b0/0x194）＋IAT 零＋dword 零＋E9 零＝**E8 caller 恰 1＝0x6f3768a5（R578 站 join·全镜像恰 1）**）＝门族＝"
    "[CGameUI+0x2a0]==0 返 0〔e0262 join〕→FUN_6f30e9a0 在局门→**组号 unsigned ja >10 拒＝0..10 十一组**〔e0262「组号>10 拒」join·与写入支 0..9 恰差一〕＝供给＝"
    "player=FUN_6f1c3330(CGameState, word[+0x28])→sel=[player+0x34]→**预算＝q(0) 真→12−FUN_6f272610(sel)：12**〔e0335「预算 0xc」join〕→FUN_6f677e90 拖拽态清零〔e0262 join〕→"
    "**FUN_6f272340(sel, 组号, &snap)＝组内 TRef 数组取（全镜像 caller 恰 1＝组唤回专用）**＝主环＝TRef {+0xc,+0x10}→FUN_6f037350→'lga+' 门（cmovne）→[obj+0x20]==0 活性门→"
    "f4=[u+0x5c]>>4&1·f5=[u+0x60]>>5&1→门族 {vt+0x13c()==0·byte[u+0x20]&1·f4/f5 组合}→FUN_6f1ccf30 归属门→**双臂收集（f4 真→FUN_6f46ffc0 子选择臂／f4 假→主收集臂）**→"
    "败臂 FUN_6f274c60(u, race, 0, 1)＋失败旗＝应用＝容器 B 空→返 0；**FUN_6f373c00 选择快照构建（模式字节 3〔e0335 join〕）→FUN_6f271ab0**→单目标保持臂（恰 1∧==旧选∧六重门）→"
    "FUN_6f78bfc0＋FUN_6f26ff80 逐单位环→**首单位 vt+0x194(slot101) 总装虚调〔R399 join〕**→FUN_6f2758f0→**FUN_6f69f8d0 wire 组唤回发送（caller 恰 1 全镜像·e0262 0x18 包装族 join）**→"
    "FUN_6f2735e0 Realize〔e0335 join〕→FUN_6f3599f0 刷新→三容器 TRef dec＋FUN_6f1205ce 释放（tag＝TD " + G["tag_td"][:20] + "…）",
    "E2＝**FUN_6f3752c0＝UI 域 realize 总分派体真界三分（首钉·非勘正）**＝主代码 [0x6f3752c0,0x6f3753f1) 308B/126 条（末条 ret 0x18＝6 栈参〔e0213 ⑥-b join〕）＋数据岛 [0x6f3753f1,0x6f375500) 271B"
    "（lea ecx,[ecx] 垫 3B＋**kind 切换跳表 3 项 @0x6f3753f4 {0x6f3753ac/0x6f3753cb/0x6f3753e6}＋字节表 256 项 @0x6f375400**＝伪指令 " + str(D["island"]["pseudo"]) + " 条）＋"
    "**邻体 FUN_6f375500 [0x6f375500,0x6f37568c) 396B/115 条＝0x30064 命令卡按钮订单派发体**〔e0213 ③ 既档 join·seq 全钉〕＝walk 381 条吞岛＋邻体（本窗 walk 首跑·R578 未钉此 extent＝首钉非勘正）＝"
    "**kind 映射机读对拍 e0213 ⑥-b 读法成立**（表值 0→键 {2,4,6,0x100}→FUN_6f377a50·表值 1→键 {0x20}→FUN_6f377960·表值 2→其余→0x6f3753e6 返 0）＝"
    "FUN_6f3752c0 caller 六容器〔e0213 ⑥-b join〕" + "+".join(D["caller3752"]) + "＝FUN_6f375500 E8 caller 谱 " + "+".join(D["caller3755"]) +
    "＝邻体逐支＝[evt+0xc]→[+0x190]→FUN_6f399230(子码)→槽 idx→FUN_6f3986c0(rec, idx)→订单 id→**esi==[0x6fa4a5d8](0xd0142＝GetIssuedOrderId 空订单哨兵·e0310 join)→返 0**→点击音→"
    "id==[0x6fa4a618](0xd0020)→FUN_6f2529a0／∈{0x6fa4a61c..630}→FUN_6f252a10／∈{0x6fa4a634..670}→edi 清零支→尾 FUN_6f3752c0(this,[rec+4],id,[rec+0x10],0,ctx,FUN_6f399560(this))",
    "E3＝FUN_6f39c5b0 深面＝**FUN_6f3986c0 47B/17 SEQ**（idx=[ebp+8]∈{0,1}→TRef 对 {[rec+0x18+i*4],[rec+0x20+i*4]}→FUN_6f037350→'lga+'(0x2b61676c) 门→[obj+0x54] 取值·败返 0·"
    "E8 caller 8 站谱＋E9 恰 1＝0x6f37449a 函数指针通道）＝**FUN_6f399230 84B/37 SEQ**（ecx=this+0x10 两槽·arg∈{1,4}：elem!=0∧!(al&0x40)∧!(eax&0x2000)→返槽 idx；否则 −1·"
    "E8 caller 5 站谱）＝常量 [0x6fa4a5d8]=**0xd0142 GetIssuedOrderId 空订单哨兵**〔e0310 join〕＋[0x6fa4a5dc]=0xd0194 机读＝FUN_6f39c5b0 内站 {0x6f3986c0×2 站／0x6f399230×1 站}",
    "E4 余面④＝**FUN_6f0576f0＝TLS 线程键 8 桶 sink 注册表查询（定谳）**＝151B/64 SEQ 全钉＝FUN_6f04efb0(ecx=0) 取 TLS 线程键〔e0213「TLS 槽」join〕→键&7→**锁组 0x6fbb8820（8×12B·E-0121 join）/桶链头 0x6fbb8888（E-0129 DAT_6fbb8888 sink 桶既档 join）**（双址 BSS va2off 拒读机证）→"
    "FUN_6f157840 锁进入（15B/6 SEQ→FUN_6f158610·252 callers）→链走查 node+0xc==键→命中 FUN_6f05ade0(node, arg)→FUN_6f158460 解锁（15B/6 SEQ→FUN_6f1586d0·414 callers）＝"
    "**FUN_6f05ade0 113B/51 SEQ＝sink 节点 +8 值链含 arg 谓词**（node 空断言 push 0x57＝Ordinal 0x57〔e0313 join〕→FUN_6f1577e0 进/FUN_6f158440 出→环 {node+0x1d0 计数·node+0x1c8 表基·elem+8==arg·elem+4 next}→返 0/1）＝"
    "**语义定谳＝q(arg)＝当前线程 sink 挂链是否含值 arg**（arg∈{0,1,2,0x112,0x113} 调用站机读在档）＝e0325「模态窗查询」/R392「键态查询」双读法并存·业务名待钉维持＝FUN_6f05ade0 caller 恰 1＝0x6f057752＝FUN_6f0576f0 专用下游＝"
    "同带既档 join＝FUN_6f057790 杀柄原语〔e0328 增补·E-0129〕/FUN_6f0579b0 分发器〔e0206〕",
    "E5 余面⑥＝**FUN_6f157790 其余六站四锁单元消费谱**＝FUN_6f157ed0 76B/19 SEQ＝**0x6fbe0c4c 单元全局表惰建**（FUN_6f157790 进→memset 0x6fbe0c70 0x1400〔FUN_6f7716ba〕→stride 0x14 环 [0x6fbe0c78..0x13ec)→[0x6fbe2070]=1·"
    "E8 caller 7 站）＝FUN_6f157f20 76B/19 SEQ＝**0x6fbe2074 孪生惰建**（0x6fbe2098/0x6fbe20a0/[0x6fbe3498]=1·E8 caller 7 站）＝FUN_6f1581c0 36B/8 SEQ＝**0x6fbdac08 计数弹出**（[0x6fbdac28] dec→0→FUN_6f157cd0→LeaveCS [0x6fbdac0c]·"
    "零 E8＝E9 0x6f1571f5 函数指针通道）＝FUN_6f1581f0 45B/12 SEQ＝**同单元计数装填**（inc→0→FUN_6f1580a0·caller 0x6f157103）＝FUN_6f160390 240B/62＋FUN_6f161340 599B/163（0x6fbe34e8·站级·OsTcp 初始化〔e0067 join〕大体沿留）＝"
    "13 站五单元聚合表机读（R578 0x6fbe349c 七站复钉）",
    "E6 余面⑦＝**FUN_6f1ccf30＝e0250 增补二十三「gs×owner 核」既档引用即闭**（49B 公式已档：FUN_6f039860(FUN_6f23de10(FUN_6f1c3330(a1))+0x98)>>(a2&31)&1）＋本窗 51B/17 SEQ 复钉＝链站机读 {FUN_6f23de10 态代理〔e0245 join〕站 0x6f1ccf3d／FUN_6f039860 stat 读核〔e0340 join〕站 0x6f1ccf48／lea [eax+0x98]}＝"
    "调用方 bit=byte [player+0x30]（R578 ABI 精化既档）＝掩码字段业务名待钉维持",
    "E7 余面⑧＝**FUN_6f3a8c00＝TSExpl 桶数组存储重分配 319B/117 SEQ 全钉**＝收缩臂（arg<[ebx+4]→[arg,已用) 槽 FUN_6f3b6290 摘链清理）→FUN_6f12062e 重分配（tag＝TD " + Z["tag_td"][:20] + "…）→败臂 FUN_6f120628 增配→搬迁环"
    "（新槽初始化 [p+4] 自指/状态回填＋旧链搬移）→尾 FUN_6f1205ce 'delete' 释放旧基〔R569 join〕＝callers {0x6f3ad7e9/0x6f3b032d}＝R578 面⑤存储原语域就此闭合",
    "E8 余面⑨＝**ev40 摘要「1490B」笔误勘正落笔**＝probe_e0328_cinegate_ev40.py L484（唯一错处）1490B→1498B→--write 双跑＋--check 复跑三跑同哈希＝**新探针 sha256 " + V4["probe_sha"] + "（" + str(V4["probe_bytes"]) + "B 同长）/新摘要 sha256 " + V4["summary_sha"] + "（" + str(V4["summary_bytes"]) + "B 同长）**＝"
    "195/195/196 PASS＝旧哈希（探针 ba2f1e0d…/摘要 a8cb2a04…）成历史快照仅存于 e0328 历史节文字（历史节不回改机证断言）＝FUN_6f67dc40 真值 1498B 与 e0328 R577 节/台账 R574 行一致",
    f"E9 provenance＝{len(P['tokens'])} 档 HEAD blob token join",
    f"验证＝探针 {PASS} PASS / {FAIL} FAIL（S0/S1＋E1 组唤回 543 条六段 SEQ/census/门族/预算/专用原语＋E2 总分派体三分/kind 映射对拍/邻体 115 条＋E3 深面两体＋E4 sink 谓词两体/锁封装＋E5 六宿主 SEQ/13 站聚合＋E6 复钉＋E7 逐支＋E8 重锁机读＋E9 provenance）＝--write 双跑＋--check 复跑三跑同哈希",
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
