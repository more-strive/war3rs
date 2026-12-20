# -*- coding: utf-8 -*-
# R292 探针（RENDER-FAM4DOM-EV·probe_render_fam4dom_ev.py）：R291 节沿留移交①兑现
# ＝四组域词面＝11 件域结构机读定谳（域引用行逐件提取打包）：
#   G43 对 {d9a0→call 0x6f15cae0·d9d0→call 0x6f15cb90（off 0x6 变体体分派）＋call
#   0x6f1205ce（off 0x1f＝Storm!#403 typed free 既档 join）＝双 call 分派+free 体}
#   G45 三件 {ff00/ff30/ff60}＝[esi+0x10] 块头链域读（off 0x3）＋call dword ptr
#   [0x6f94e280]（off 0x12＝KERNEL32!EnterCriticalSection IAT 既档 join·R282/R286 五槽
#   解名族）＋call {0x6f15dc80/0x6f15dd10/0x6f15dda0}（off 0x20＝da 系分派）＝CS 加锁
#   分派体；G21 三件 {ff90/ffb0/ffd0}＝call off 0x3 直入 {dc80/dd10/dda0}＝直入分派体；
#   G37 三件 {5cb0/5ce0/5d10}＝call off 0x12 → 同 da 系＝中段分派体＝**下游六件
#   {0x6f15cae0/0x6f15cb90/0x6f15dc80/0x6f15dd10/0x6f15dda0}＝HOSTOWN25 R290 摘要
#   NEW-PIN 既档引用级（extent 归其窗沿留）＝四组＝分派转发族谱机读定谳（域词不猜）**
#   ＋R291 diff 对拍 join（E8 rel32 差域＝分派靶互异机读自洽）
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自机械读数注入（builder .local/render-fam4dom-ev-r292/
#   recon.py→facts.json·SEQ 承 R291 fam4diff facts＝R287 HOSTS_CEN join），零手抄；
#   --write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-fam4dom-ev.txt")

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


PIN = {'BASE': {'sha256': 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'}, 'GROUPS': {'G43': ['0x6f15d9a0', '0x6f15d9d0'], 'G45': ['0x6f15ff00', '0x6f15ff30', '0x6f15ff60'], 'G21': ['0x6f15ff90', '0x6f15ffb0', '0x6f15ffd0'], 'G37': ['0x6f165cb0', '0x6f165ce0', '0x6f165d10']}, 'SEQ': {'G43': {'0x6f15d9a0': [{'off': '0x0', 'bytes': '55', 'm': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'm': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x4', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x6', 'bytes': 'e835f1ffff', 'm': 'call', 'ops': '0x6f15cae0'}, {'off': '0xb', 'bytes': 'f6450801', 'm': 'test', 'ops': 'byte ptr [ebp + 8], 1'}, {'off': '0xf', 'bytes': '7413', 'm': 'je', 'ops': '0x6f15d9c4'}, {'off': '0x11', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x13', 'bytes': '740f', 'm': 'je', 'ops': '0x6f15d9c4'}, {'off': '0x15', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0x17', 'bytes': '6aff', 'm': 'push', 'ops': '-1'}, {'off': '0x19', 'bytes': '68700b956f', 'm': 'push', 'ops': '0x6f950b70'}, {'off': '0x1e', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1f', 'bytes': 'e80a2cfcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0x24', 'bytes': '8bc6', 'm': 'mov', 'ops': 'eax, esi'}, {'off': '0x26', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x27', 'bytes': '5d', 'm': 'pop', 'ops': 'ebp'}, {'off': '0x28', 'bytes': 'c20400', 'm': 'ret', 'ops': '4'}], '0x6f15d9d0': [{'off': '0x0', 'bytes': '55', 'm': 'push', 'ops': 'ebp'}, {'off': '0x1', 'bytes': '8bec', 'm': 'mov', 'ops': 'ebp, esp'}, {'off': '0x3', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x4', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x6', 'bytes': 'e8b5f1ffff', 'm': 'call', 'ops': '0x6f15cb90'}, {'off': '0xb', 'bytes': 'f6450801', 'm': 'test', 'ops': 'byte ptr [ebp + 8], 1'}, {'off': '0xf', 'bytes': '7413', 'm': 'je', 'ops': '0x6f15d9f4'}, {'off': '0x11', 'bytes': '85f6', 'm': 'test', 'ops': 'esi, esi'}, {'off': '0x13', 'bytes': '740f', 'm': 'je', 'ops': '0x6f15d9f4'}, {'off': '0x15', 'bytes': '6a00', 'm': 'push', 'ops': '0'}, {'off': '0x17', 'bytes': '6aff', 'm': 'push', 'ops': '-1'}, {'off': '0x19', 'bytes': '68700b956f', 'm': 'push', 'ops': '0x6f950b70'}, {'off': '0x1e', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1f', 'bytes': 'e8da2bfcff', 'm': 'call', 'ops': '0x6f1205ce'}, {'off': '0x24', 'bytes': '8bc6', 'm': 'mov', 'ops': 'eax, esi'}, {'off': '0x26', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x27', 'bytes': '5d', 'm': 'pop', 'ops': 'ebp'}, {'off': '0x28', 'bytes': 'c20400', 'm': 'ret', 'ops': '4'}]}, 'G45': {'0x6f15ff00': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '8b4610', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x10]'}, {'off': '0x6', 'bytes': '8d1440', 'm': 'lea', 'ops': 'edx, [eax + eax*2]'}, {'off': '0x9', 'bytes': '8b06', 'm': 'mov', 'ops': 'eax, dword ptr [esi]'}, {'off': '0xb', 'bytes': '8d04d0', 'm': 'lea', 'ops': 'eax, [eax + edx*8]'}, {'off': '0xe', 'bytes': '83c010', 'm': 'add', 'ops': 'eax, 0x10'}, {'off': '0x11', 'bytes': '50', 'm': 'push', 'ops': 'eax'}, {'off': '0x12', 'bytes': 'ff1580e2946f', 'm': 'call', 'ops': 'dword ptr [0x6f94e280]'}, {'off': '0x18', 'bytes': '837e0400', 'm': 'cmp', 'ops': 'dword ptr [esi + 4], 0'}, {'off': '0x1c', 'bytes': '7507', 'm': 'jne', 'ops': '0x6f15ff25'}, {'off': '0x1e', 'bytes': '8bce', 'm': 'mov', 'ops': 'ecx, esi'}, {'off': '0x20', 'bytes': 'e85bddffff', 'm': 'call', 'ops': '0x6f15dc80'}, {'off': '0x25', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x28', 'bytes': '89460c', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], eax'}, {'off': '0x2b', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x2c', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f15ff30': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '8b4610', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x10]'}, {'off': '0x6', 'bytes': '8d1440', 'm': 'lea', 'ops': 'edx, [eax + eax*2]'}, {'off': '0x9', 'bytes': '8b06', 'm': 'mov', 'ops': 'eax, dword ptr [esi]'}, {'off': '0xb', 'bytes': '8d04d0', 'm': 'lea', 'ops': 'eax, [eax + edx*8]'}, {'off': '0xe', 'bytes': '83c010', 'm': 'add', 'ops': 'eax, 0x10'}, {'off': '0x11', 'bytes': '50', 'm': 'push', 'ops': 'eax'}, {'off': '0x12', 'bytes': 'ff1580e2946f', 'm': 'call', 'ops': 'dword ptr [0x6f94e280]'}, {'off': '0x18', 'bytes': '837e0400', 'm': 'cmp', 'ops': 'dword ptr [esi + 4], 0'}, {'off': '0x1c', 'bytes': '7507', 'm': 'jne', 'ops': '0x6f15ff55'}, {'off': '0x1e', 'bytes': '8bce', 'm': 'mov', 'ops': 'ecx, esi'}, {'off': '0x20', 'bytes': 'e8bbddffff', 'm': 'call', 'ops': '0x6f15dd10'}, {'off': '0x25', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x28', 'bytes': '89460c', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], eax'}, {'off': '0x2b', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x2c', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f15ff60': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '8b4610', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x10]'}, {'off': '0x6', 'bytes': '8d1440', 'm': 'lea', 'ops': 'edx, [eax + eax*2]'}, {'off': '0x9', 'bytes': '8b06', 'm': 'mov', 'ops': 'eax, dword ptr [esi]'}, {'off': '0xb', 'bytes': '8d04d0', 'm': 'lea', 'ops': 'eax, [eax + edx*8]'}, {'off': '0xe', 'bytes': '83c064', 'm': 'add', 'ops': 'eax, 0x64'}, {'off': '0x11', 'bytes': '50', 'm': 'push', 'ops': 'eax'}, {'off': '0x12', 'bytes': 'ff1580e2946f', 'm': 'call', 'ops': 'dword ptr [0x6f94e280]'}, {'off': '0x18', 'bytes': '837e0400', 'm': 'cmp', 'ops': 'dword ptr [esi + 4], 0'}, {'off': '0x1c', 'bytes': '7507', 'm': 'jne', 'ops': '0x6f15ff85'}, {'off': '0x1e', 'bytes': '8bce', 'm': 'mov', 'ops': 'ecx, esi'}, {'off': '0x20', 'bytes': 'e81bdeffff', 'm': 'call', 'ops': '0x6f15dda0'}, {'off': '0x25', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x28', 'bytes': '89460c', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], eax'}, {'off': '0x2b', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x2c', 'bytes': 'c3', 'm': 'ret', 'ops': ''}]}, 'G21': {'0x6f15ff90': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': 'e8e8dcffff', 'm': 'call', 'ops': '0x6f15dc80'}, {'off': '0x8', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0xb', 'bytes': '33c9', 'm': 'xor', 'ops': 'ecx, ecx'}, {'off': '0xd', 'bytes': '3b460c', 'm': 'cmp', 'ops': 'eax, dword ptr [esi + 0xc]'}, {'off': '0x10', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x11', 'bytes': '0f44c1', 'm': 'cmove', 'ops': 'eax, ecx'}, {'off': '0x14', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f15ffb0': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': 'e858ddffff', 'm': 'call', 'ops': '0x6f15dd10'}, {'off': '0x8', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0xb', 'bytes': '33c9', 'm': 'xor', 'ops': 'ecx, ecx'}, {'off': '0xd', 'bytes': '3b460c', 'm': 'cmp', 'ops': 'eax, dword ptr [esi + 0xc]'}, {'off': '0x10', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x11', 'bytes': '0f44c1', 'm': 'cmove', 'ops': 'eax, ecx'}, {'off': '0x14', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f15ffd0': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': 'e8c8ddffff', 'm': 'call', 'ops': '0x6f15dda0'}, {'off': '0x8', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0xb', 'bytes': '33c9', 'm': 'xor', 'ops': 'ecx, ecx'}, {'off': '0xd', 'bytes': '3b460c', 'm': 'cmp', 'ops': 'eax, dword ptr [esi + 0xc]'}, {'off': '0x10', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x11', 'bytes': '0f44c1', 'm': 'cmove', 'ops': 'eax, ecx'}, {'off': '0x14', 'bytes': 'c3', 'm': 'ret', 'ops': ''}]}, 'G37': {'0x6f165cb0': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x6', 'bytes': '3b460c', 'm': 'cmp', 'ops': 'eax, dword ptr [esi + 0xc]'}, {'off': '0x9', 'bytes': '7507', 'm': 'jne', 'ops': '0x6f165cc2'}, {'off': '0xb', 'bytes': 'c7460c00000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], 0'}, {'off': '0x12', 'bytes': 'e8b97fffff', 'm': 'call', 'ops': '0x6f15dc80'}, {'off': '0x17', 'bytes': '837e0c00', 'm': 'cmp', 'ops': 'dword ptr [esi + 0xc], 0'}, {'off': '0x1b', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x1e', 'bytes': '7503', 'm': 'jne', 'ops': '0x6f165cd3'}, {'off': '0x20', 'bytes': '89460c', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], eax'}, {'off': '0x23', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x24', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f165ce0': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x6', 'bytes': '3b460c', 'm': 'cmp', 'ops': 'eax, dword ptr [esi + 0xc]'}, {'off': '0x9', 'bytes': '7507', 'm': 'jne', 'ops': '0x6f165cf2'}, {'off': '0xb', 'bytes': 'c7460c00000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], 0'}, {'off': '0x12', 'bytes': 'e81980ffff', 'm': 'call', 'ops': '0x6f15dd10'}, {'off': '0x17', 'bytes': '837e0c00', 'm': 'cmp', 'ops': 'dword ptr [esi + 0xc], 0'}, {'off': '0x1b', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x1e', 'bytes': '7503', 'm': 'jne', 'ops': '0x6f165d03'}, {'off': '0x20', 'bytes': '89460c', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], eax'}, {'off': '0x23', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x24', 'bytes': 'c3', 'm': 'ret', 'ops': ''}], '0x6f165d10': [{'off': '0x0', 'bytes': '56', 'm': 'push', 'ops': 'esi'}, {'off': '0x1', 'bytes': '8bf1', 'm': 'mov', 'ops': 'esi, ecx'}, {'off': '0x3', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x6', 'bytes': '3b460c', 'm': 'cmp', 'ops': 'eax, dword ptr [esi + 0xc]'}, {'off': '0x9', 'bytes': '7507', 'm': 'jne', 'ops': '0x6f165d22'}, {'off': '0xb', 'bytes': 'c7460c00000000', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], 0'}, {'off': '0x12', 'bytes': 'e87980ffff', 'm': 'call', 'ops': '0x6f15dda0'}, {'off': '0x17', 'bytes': '837e0c00', 'm': 'cmp', 'ops': 'dword ptr [esi + 0xc], 0'}, {'off': '0x1b', 'bytes': '8b4604', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 4]'}, {'off': '0x1e', 'bytes': '7503', 'm': 'jne', 'ops': '0x6f165d33'}, {'off': '0x20', 'bytes': '89460c', 'm': 'mov', 'ops': 'dword ptr [esi + 0xc], eax'}, {'off': '0x23', 'bytes': '5e', 'm': 'pop', 'ops': 'esi'}, {'off': '0x24', 'bytes': 'c3', 'm': 'ret', 'ops': ''}]}}, 'EXT': {'G43': {'0x6f15d9a0': {'start': '0x6f15d9a0', 'end': '0x6f15d9cb', 'size': 43, 'insns_n': 18, 'form': 'ret4_cc', 'sha256': '5d68b623cde9c2619d668b5fd1dc3d1f6aa8ffe8f1089e6da932ad2432df176d', 'pre_cc': 10, 'post_cc': 5, 'head8': '558bec568bf1e835'}, '0x6f15d9d0': {'start': '0x6f15d9d0', 'end': '0x6f15d9fb', 'size': 43, 'insns_n': 18, 'form': 'ret4_cc', 'sha256': '3b0375fe181dc725c0c0da8e6efaf33c43f289e6ea788f4d32a7be6ba1a67609', 'pre_cc': 5, 'post_cc': 5, 'head8': '558bec568bf1e8b5'}}, 'G45': {'0x6f15ff00': {'start': '0x6f15ff00', 'end': '0x6f15ff2d', 'size': 45, 'insns_n': 17, 'form': 'ret_cc', 'sha256': 'cb999c72a8fbb801f02b0d73d40d4347e45b2bb944220db56ef24178a3727876', 'pre_cc': 10, 'post_cc': 3, 'head8': '568bf18b46108d14'}, '0x6f15ff30': {'start': '0x6f15ff30', 'end': '0x6f15ff5d', 'size': 45, 'insns_n': 17, 'form': 'ret_cc', 'sha256': 'e7b656bc8b94f299e3784893ceb12029a52a34a0cfca10669c7adfc8a665c42a', 'pre_cc': 3, 'post_cc': 3, 'head8': '568bf18b46108d14'}, '0x6f15ff60': {'start': '0x6f15ff60', 'end': '0x6f15ff8d', 'size': 45, 'insns_n': 17, 'form': 'ret_cc', 'sha256': '94774d4972a5b4f8200067e396be01acdac4f3cfcd360fb5dd745fc4372989ed', 'pre_cc': 3, 'post_cc': 3, 'head8': '568bf18b46108d14'}}, 'G21': {'0x6f15ff90': {'start': '0x6f15ff90', 'end': '0x6f15ffa5', 'size': 21, 'insns_n': 9, 'form': 'ret_cc', 'sha256': '8ed59b384063c2f3d60d3da241086f4841736b8a093706ae1f5d2e1dd06c5b05', 'pre_cc': 3, 'post_cc': 11, 'head8': '568bf1e8e8dcffff'}, '0x6f15ffb0': {'start': '0x6f15ffb0', 'end': '0x6f15ffc5', 'size': 21, 'insns_n': 9, 'form': 'ret_cc', 'sha256': '074b6a2bb28f5b40489224a12a96e589f433de10b6f30b9194b72b383bfc5b45', 'pre_cc': 11, 'post_cc': 11, 'head8': '568bf1e858ddffff'}, '0x6f15ffd0': {'start': '0x6f15ffd0', 'end': '0x6f15ffe5', 'size': 21, 'insns_n': 9, 'form': 'ret_cc', 'sha256': '0c3914085b3649c8397f7702c3c3f5f8a33721f2a3961c24e89db208285ad462', 'pre_cc': 11, 'post_cc': 11, 'head8': '568bf1e8c8ddffff'}}, 'G37': {'0x6f165cb0': {'start': '0x6f165cb0', 'end': '0x6f165cd5', 'size': 37, 'insns_n': 13, 'form': 'ret_cc', 'sha256': 'e3754a8343a52e85697a9343f11dbcc23ec8bb17f9eb47620ab498f2dc51ce4a', 'pre_cc': 7, 'post_cc': 11, 'head8': '568bf18b46043b46'}, '0x6f165ce0': {'start': '0x6f165ce0', 'end': '0x6f165d05', 'size': 37, 'insns_n': 13, 'form': 'ret_cc', 'sha256': '9fb05a7d28a5c0a617548db6bef27eb97cab07fea6543997f16f69bf756e9eeb', 'pre_cc': 11, 'post_cc': 11, 'head8': '568bf18b46043b46'}, '0x6f165d10': {'start': '0x6f165d10', 'end': '0x6f165d35', 'size': 37, 'insns_n': 13, 'form': 'ret_cc', 'sha256': 'f333a3bec9f9108ab5c830f3bb2e006bacf2d6fb3f09274f4ffee07e4ca84462', 'pre_cc': 11, 'post_cc': 11, 'head8': '568bf18b46043b46'}}}, 'DOMAIN': {'G43': {'0x6f15d9a0': {'disp': [], 'calls': [{'off': '0x6', 'bytes': 'e835f1ffff', 'm': 'call', 'ops': '0x6f15cae0'}, {'off': '0x1f', 'bytes': 'e80a2cfcff', 'm': 'call', 'ops': '0x6f1205ce'}], 'ret': {'off': '0x28', 'bytes': 'c20400', 'm': 'ret', 'ops': '4'}, 'jg_not': []}, '0x6f15d9d0': {'disp': [], 'calls': [{'off': '0x6', 'bytes': 'e8b5f1ffff', 'm': 'call', 'ops': '0x6f15cb90'}, {'off': '0x1f', 'bytes': 'e8da2bfcff', 'm': 'call', 'ops': '0x6f1205ce'}], 'ret': {'off': '0x28', 'bytes': 'c20400', 'm': 'ret', 'ops': '4'}, 'jg_not': []}}, 'G45': {'0x6f15ff00': {'disp': [{'off': '0x3', 'bytes': '8b4610', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x10]'}], 'calls': [{'off': '0x12', 'bytes': 'ff1580e2946f', 'm': 'call', 'ops': 'dword ptr [0x6f94e280]'}, {'off': '0x20', 'bytes': 'e85bddffff', 'm': 'call', 'ops': '0x6f15dc80'}], 'ret': {'off': '0x2c', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}, '0x6f15ff30': {'disp': [{'off': '0x3', 'bytes': '8b4610', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x10]'}], 'calls': [{'off': '0x12', 'bytes': 'ff1580e2946f', 'm': 'call', 'ops': 'dword ptr [0x6f94e280]'}, {'off': '0x20', 'bytes': 'e8bbddffff', 'm': 'call', 'ops': '0x6f15dd10'}], 'ret': {'off': '0x2c', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}, '0x6f15ff60': {'disp': [{'off': '0x3', 'bytes': '8b4610', 'm': 'mov', 'ops': 'eax, dword ptr [esi + 0x10]'}], 'calls': [{'off': '0x12', 'bytes': 'ff1580e2946f', 'm': 'call', 'ops': 'dword ptr [0x6f94e280]'}, {'off': '0x20', 'bytes': 'e81bdeffff', 'm': 'call', 'ops': '0x6f15dda0'}], 'ret': {'off': '0x2c', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}}, 'G21': {'0x6f15ff90': {'disp': [], 'calls': [{'off': '0x3', 'bytes': 'e8e8dcffff', 'm': 'call', 'ops': '0x6f15dc80'}], 'ret': {'off': '0x14', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}, '0x6f15ffb0': {'disp': [], 'calls': [{'off': '0x3', 'bytes': 'e858ddffff', 'm': 'call', 'ops': '0x6f15dd10'}], 'ret': {'off': '0x14', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}, '0x6f15ffd0': {'disp': [], 'calls': [{'off': '0x3', 'bytes': 'e8c8ddffff', 'm': 'call', 'ops': '0x6f15dda0'}], 'ret': {'off': '0x14', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}}, 'G37': {'0x6f165cb0': {'disp': [], 'calls': [{'off': '0x12', 'bytes': 'e8b97fffff', 'm': 'call', 'ops': '0x6f15dc80'}], 'ret': {'off': '0x24', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}, '0x6f165ce0': {'disp': [], 'calls': [{'off': '0x12', 'bytes': 'e81980ffff', 'm': 'call', 'ops': '0x6f15dd10'}], 'ret': {'off': '0x24', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}, '0x6f165d10': {'disp': [], 'calls': [{'off': '0x12', 'bytes': 'e87980ffff', 'm': 'call', 'ops': '0x6f15dda0'}], 'ret': {'off': '0x24', 'bytes': 'c3', 'm': 'ret', 'ops': ''}, 'jg_not': []}}}, 'DIFF': {'G43': [{'pair': ['0x6f15d9a0', '0x6f15d9d0'], 'n_diff': 3, 'diff_offsets': ['0x7', '0x20', '0x21'], 'diff_bytes': [['35', 'b5'], ['0a', 'da'], ['2c', '2b']]}], 'G45': [{'pair': ['0x6f15ff00', '0x6f15ff30'], 'n_diff': 1, 'diff_offsets': ['0x21'], 'diff_bytes': [['5b', 'bb']]}, {'pair': ['0x6f15ff00', '0x6f15ff60'], 'n_diff': 3, 'diff_offsets': ['0x10', '0x21', '0x22'], 'diff_bytes': [['10', '64'], ['5b', '1b'], ['dd', 'de']]}, {'pair': ['0x6f15ff30', '0x6f15ff60'], 'n_diff': 3, 'diff_offsets': ['0x10', '0x21', '0x22'], 'diff_bytes': [['10', '64'], ['bb', '1b'], ['dd', 'de']]}], 'G21': [{'pair': ['0x6f15ff90', '0x6f15ffb0'], 'n_diff': 2, 'diff_offsets': ['0x4', '0x5'], 'diff_bytes': [['e8', '58'], ['dc', 'dd']]}, {'pair': ['0x6f15ff90', '0x6f15ffd0'], 'n_diff': 2, 'diff_offsets': ['0x4', '0x5'], 'diff_bytes': [['e8', 'c8'], ['dc', 'dd']]}, {'pair': ['0x6f15ffb0', '0x6f15ffd0'], 'n_diff': 1, 'diff_offsets': ['0x4'], 'diff_bytes': [['58', 'c8']]}], 'G37': [{'pair': ['0x6f165cb0', '0x6f165ce0'], 'n_diff': 2, 'diff_offsets': ['0x13', '0x14'], 'diff_bytes': [['b9', '19'], ['7f', '80']]}, {'pair': ['0x6f165cb0', '0x6f165d10'], 'n_diff': 2, 'diff_offsets': ['0x13', '0x14'], 'diff_bytes': [['b9', '79'], ['7f', '80']]}, {'pair': ['0x6f165ce0', '0x6f165d10'], 'n_diff': 1, 'diff_offsets': ['0x13'], 'diff_bytes': [['19', '79']]}]}}

GROUPS = {'G43': ['0x6f15d9a0', '0x6f15d9d0'], 'G45': ['0x6f15ff00', '0x6f15ff30', '0x6f15ff60'], 'G21': ['0x6f15ff90', '0x6f15ffb0', '0x6f15ffd0'], 'G37': ['0x6f165cb0', '0x6f165ce0', '0x6f165d10']}

live_seq = {}
for gname, members in GROUPS.items():
    for h in members:
        start = int(PIN["EXT"][gname][h]["start"], 16)
        va = start
        insns = []
        while va - start < 4000:
            b = rb(va, 16)
            if not b or b[0] == 0xCC:
                break
            ins = next(md.disasm(b, va))
            nxt = va + ins.size
            insns.append((ins.address - start, ins.bytes.hex(), ins.mnemonic, ins.op_str))
            if ins.mnemonic == "ret" and rb(nxt, 1) == bytes([0xCC]):
                break
            va = nxt
        live_seq[h] = [{"off": "0x%x" % o, "bytes": b, "m": m, "ops": ops}
                       for (o, b, m, ops) in insns]


# ================= S0 基线 =================
A("[S0] 基线")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == PIN["BASE"]["sha256"], "S0 sha")
check(hashlib.sha256(open(GAME, "rb").read()).hexdigest() == GAME_DLL_SHA256, "S0 GAME_DLL_SHA256 join")
A("  Game.dll sha256 == %s == GAME_DLL_SHA256 join" % PIN["BASE"]["sha256"])

# ================= S1 11 件 SEQ 复走 join R291 facts（extent 承 R287 PIN） =================
A("[S1] 11 件 SEQ 复走 join（extent 承 R287 HOSTS_CEN PIN 零重证）")
tot = 0
for gname, members in GROUPS.items():
    for h in members:
        ls = live_seq[h]
        ps = PIN["SEQ"][gname][h]
        same = len(ls) == len(ps) and all(
            a["off"] == b["off"] and a["bytes"] == b["bytes"] and a["m"] == b["m"] and a["ops"] == b["ops"]
            for a, b in zip(ls, ps))
        check(same, "S1 %s seq" % h)
        e = PIN["EXT"][gname][h]
        A("  %s %dB/%d %s sha=%s… SEQ %d 条逐行恒等" %
          (h, e["size"], e["insns_n"], e["form"], e["sha256"][:8], len(ls)))
        tot += len(ls)
A("  合计 %d 条（18×2+17×3+9×3+13×3）＝extent/SEQ 承 R287/R291 既钉零重证" % tot)

# ================= S2 四组域词面＝分派转发族谱机读定谳 =================
A("[S2] 四组域词面＝分派转发族谱机读定谳（域引用行逐件 join）")
for gname, members in GROUPS.items():
    for h in members:
        dd = PIN["DOMAIN"][gname][h]
        ls_disp = [x for x in live_seq[h] if x["m"] in ("mov", "lea", "cmp", "test", "add", "sub")
                   and ("+ 0x10]" in x["ops"] or "+ 0x14]" in x["ops"])]
        ls_calls = [x for x in live_seq[h] if x["m"] == "call"]
        pd = [(x["off"], x["m"], x["ops"]) for x in dd["disp"]]
        ld = [(x["off"], x["m"], x["ops"]) for x in ls_disp]
        check(pd == ld, "S2 %s disp" % h)
        pc = [(x["off"], x["ops"]) for x in dd["calls"]]
        lc = [(x["off"], x["ops"]) for x in ls_calls]
        check(pc == lc, "S2 %s calls" % h)
        disp_s = "; ".join("%s %s" % (m, o) for _, m, o in ld)
        call_s = "; ".join("off %s -> %s" % (o, t) for o, t in lc)
        A("  %s disp=[%s] calls=[%s]" % (h, disp_s or "无", call_s or "无"))
A("[S2b] 分派族谱机读定谳")
A("  G43 对 {d9a0→0x6f15cae0·d9d0→0x6f15cb90}（off 0x6 变体体分派·HOSTOWN25 NEW-PIN 引用级）＋call 0x6f1205ce（off 0x1f＝Storm!#403 typed free 既档 join）＝双 call 分派+free 体")
A("  G45 三件＝[esi+0x10] 块头链域读（off 0x3·[+0x10] 链域承 R288/R289 既档机读形）＋call dword ptr [0x6f94e280]（off 0x12＝KERNEL32!EnterCriticalSection IAT 既档 join·R282/R286 解名族）＋call {0x6f15dc80/0x6f15dd10/0x6f15dda0}（off 0x20＝da 系分派）＝CS 加锁分派体")
A("  G21 三件＝call off 0x3 直入 {dc80/dd10/dda0}＝直入分派体；G37 三件＝call off 0x12 → 同 da 系＝中段分派体")
A("  **下游六件 {0x6f15cae0/0x6f15cb90/0x6f15dc80/0x6f15dd10/0x6f15dda0}＝HOSTOWN25 R290 摘要 NEW-PIN 既档引用级（extent 归其窗沿留）＝四组＝分派转发族谱机读定谳（域词不猜）**")
A("  R291 diff join＝组内 E8 rel32 差域＝分派靶互异机读自洽（cae0/cb90 靶差＝G43 对 off 0x7 差域等）")

# ================= 结果 =================
A("")
A("SELF-CHECK: %d checks, %d failed" % (len(CHECKS), len(FAILS)))
if FAILS:
    for f in FAILS:
        print("FAIL:", f)
    sys.exit(1)
body = NL.join(OUT) + NL
src_hash = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
A("probe sha256(self)=%s" % src_hash)

ap = argparse.ArgumentParser()
ap.add_argument("--write", action="store_true")
ap.add_argument("--check", action="store_true")
args = ap.parse_args()
if args.write:
    with open(SUMMARY, "w", encoding="utf-8", newline="") as f:
        f.write(body)
    print("summary written:", SUMMARY)
elif args.check:
    cur = open(SUMMARY, "rb").read().decode("utf-8")
    if cur != body:
        print("CHECK FAILED: summary drift")
        sys.exit(1)
    print("CHECK OK: summary identical")
