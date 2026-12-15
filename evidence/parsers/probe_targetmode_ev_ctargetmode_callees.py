#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
TARGETMODE-EV CTargetMode 进场回调沿留五体＋slot3/7/10 逐体探针（battle 台账 R393·纯取证零码）—
零桥 capstone 通道直读 Game.dll 真字节（无 REA job〔桥冷〕；--write 双跑同哈希）。

消费面＝battle 台账 R392 沿留移交 ①②③④⑤⑦（⑥通知 id 语义／⑧bit23/24 旗语义＝运行期他机·本刀不取）：
  ① FUN_6f669690（244B）＝选集元素 [obj+0x1dc] 能力链六门谓词查询→'abil' typed AgentPtr 出参
     （R392「评分核」读法精化：评分在其调用站 vt+0x2bc，本体是查询）
  ② FUN_6f275300（55B）＝选集快照守卫壳（[sel+0x20c]==0→出参清零；否则尾跳 FUN_6f275d90 快照原语）
  ③ FUN_6f399560（31B）＝模式上下文 getter（[this+0x18/0x1c] 句柄对→'lga+'→[obj+0x54]）＋
     R392 调用站位对合（push &[ebp-0x54] 实为 FUN_6f669690 第 3 参）
  ④ FUN_6f388b30（91B）＝'abil' typed AgentPtr 赋值体（is-a 门＋refcount 换持）
     （R392「候选收集原语」读法精化：是 best 槽 typed 赋值，非收集）
  ⑤ FUN_6f356a60（57B）＝CGameUI 消息帧转发体（清 [CGameUI+0x3e4] CSimpleMessageFrame
     "WorldFrameMessage"→slot27 FUN_6f0c2070 记录压入 {文本副本,*arg2,float,arg3}）
  ⑦ slot3＝事件码分发体 13 臂全表（11 臂体界普查）／slot7＝mov eax,1; ret／slot10＝退出回调全形
     （含 FUN_6f38f890／FUN_6f372b90 两 callee）
PINS＝(VA, 字节数, 期望 hex, 标签) 机械导出自 Game.dll 真字节；CALLS/JMPS/ARMS＝E8/E9 rel32 机械解。
零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
"""

import sys
import os
import io
import struct
import hashlib

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')

GAME_DLL = os.path.join('testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
EXPECTED_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
SUMMARY_PATH = os.path.join('evidence', 'summaries', 'targetmode-ev-ctargetmode-callees-20261215.txt')

PASS = 0
FAIL = 0
LINES = []


def say(msg):
    LINES.append(msg)
    print(msg)


def check(cond, msg):
    global PASS, FAIL
    if cond:
        PASS += 1
        say(f'[PASS] {msg}')
    else:
        FAIL += 1
        say(f'[FAIL] {msg}')


def section(title):
    say(f'## {title}')


def load_pe(path):
    data = open(path, 'rb').read()
    pe_off = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, pe_off + 6)[0]
    opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
    img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
    sec_off = pe_off + 24 + opt_sz
    secs = []
    for i in range(nsec):
        o = sec_off + i * 40
        name = data[o:o + 8].rstrip(b'\x00').decode('ascii', 'replace')
        vsz, rva, rsz, raw = struct.unpack_from('<IIII', data, o + 8)
        secs.append((name, img_base + rva, vsz, raw, rsz))
    return data, secs


DATA, SECS = load_pe(GAME_DLL)


def va2off(va):
    for name, sva, vsz, raw, rsz in SECS:
        if sva <= va < sva + max(vsz, rsz):
            return raw + (va - sva)
    return None


def b(va, n):
    o = va2off(va)
    return DATA[o:o + n] if o is not None else b''


def f32_bits(bits):
    return struct.unpack('<f', struct.pack('<I', bits))[0]


def call_target(site):
    """站 VA 处 E8/E9 rel32 机械解目标。"""
    o = va2off(site)
    rel = struct.unpack_from('<i', DATA, o + 1)[0]
    return site + 5 + rel


def sec_by_name(name):
    for s in SECS:
        if s[0] == name:
            return s
    return None


def census_e8e9(target):
    """全 .text（整节 raw 字节）E8/E9 直调普查。"""
    name, sva, vsz, raw, rsz = sec_by_name('.text')
    tb = DATA[raw:raw + rsz]
    hits = []
    for i in range(len(tb) - 5):
        op = tb[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from('<i', tb, i + 1)[0]
            if sva + i + 5 + rel == target:
                hits.append(sva + i)
    return hits


def census_imm32(value):
    """全镜像各节 4 字节 LE 字面普查（返回 [(节名, VA)]）。"""
    needle = struct.pack('<I', value)
    hits = []
    for name, sva, vsz, raw, rsz in SECS:
        blob = DATA[raw:raw + rsz]
        pos = 0
        while True:
            i = blob.find(needle, pos)
            if i < 0:
                break
            hits.append((name, sva + i))
            pos = i + 1
    return hits


PINS = [
    (0x6f669690, 4, '558bec51', '序言 push ebp; mov ebp,esp; push ecx'),
    (0x6f669694, 11, 'a13842be6f81c1dc010000', 'mov eax,[0x6fbe4238]（CGameState 单例·e0257 join）＋add ecx,0x1dc（链头槽 [arg0+0x1dc]）'),
    (0x6f6696a2, 7, '0fb740288945fc', 'movzx eax,word [eax+0x28]（CGameState+0x28 本机玩家 id）→[ebp-4]'),
    (0x6f6696a9, 11, '8b4104230183f8ff7469e8', 'mov eax,[ecx+4]; and eax,[ecx]; cmp eax,-1; je（链节点句柄对双 −1 终止门）'),
    (0x6f6696be, 6, '8b5d0c8b7d08', 'mov ebx,[ebp+0xc]（arg2）; mov edi,[ebp+8]（arg1）'),
    (0x6f6696c4, 10, '8b068bce57ff901c0200', 'mov eax,[esi]; mov ecx,esi; push edi; call [eax+0x21c]（门① vt+0x21c(arg1)≠0）'),
    (0x6f6696d3, 16, '8b068bceff90a00000003bd875238b06', 'call [eax+0xa0]（既有记录匹配目标 getter·E-0250 事实J join）＋cmp ebx,eax（门② ==arg2）'),
    (0x6f6696e5, 12, '6a03ff75fc57ff9064020000', 'push 3; push [ebp-4]; push edi; call [eax+0x264]（门③ 立即推入 (arg1,本机玩家,3)·E-0250 事实J join）'),
    (0x6f6696f5, 15, '3946407f0a39463c7f053946447e39', '门④⑤⑥ 整数三比较 [esi+0x40]<=0 ∧ [esi+0x3c]<=0 ∧ [esi+0x44]<=0（>0 跳过·全<=0 入命中臂·E-0250 事实J join）'),
    (0x6f669704, 16, '8b46288d4e24230183f8ff740be83aaa', 'next 链：mov eax,[esi+0x28]; lea ecx,[esi+0x24]; and eax,[ecx]; cmp eax,-1; je'),
    (0x6f66971c, 6, '8b75108b0e85', '清出参臂 mov esi,[ebp+0x10]（arg3 出参）; mov ecx,[esi]'),
    (0x6f66972e, 18, 'c706000000005f5e5b8be55dc20c00e88ee7', 'mov [esi],0; pop edi; pop esi; pop ebx; mov esp,ebp; pop ebp; ret 0xc'),
    (0x6f66973d, 5, 'e88ee7d8ff', "命中臂 call FUN_6f3f7ed0（返回 'abil' 父 tag）"),
    (0x6f669748, 3, 'ff521c', 'call [edx+0x1c]（vt+0x1c slot7 tag getter）'),
    (0x6f669759, 6, 'f7df1bff8b0b', 'neg edi; sbb edi,edi（is-a 布尔→0/−1 掩码）; mov ecx,[ebx]'),
    (0x6f66975f, 7, '23fe3bcf74cf85', 'and edi,esi; cmp ecx,edi; je（旧==新 短路门）'),
    (0x6f669776, 18, 'ff4604893b5f5e5b8be55dc20c00cccccccc', 'inc [esi+4]; mov [ebx],edi; pop edi; pop esi; pop ebx; mov esp,ebp; pop ebp'),
    (0x6f669781, 3, 'c20c00', 'ret 0xc（命中臂尾）'),
    (0x6f669784, 12, 'cccccccccccccccccccccccc', '体界 0x6f669784 CC 填充 12B'),
    (0x6f3f7ed0, 6, 'b86c696261c3', "FUN_6f3f7ed0 全形 mov eax,0x6162696c('abil'); ret（e0278/e0310/e0335 join）"),
    (0x6f044150, 27, '8b51048b09e8f631ffff85c0740a8378200075048b4054c333c0c3', 'FUN_6f044150 全形 27B（记录解析 0x20 空门＋0x54 缺省取值体·e0340 join）'),
    (0x6f275300, 15, '558bec8b890c02000085c97524568b', '序言＋mov ecx,[ecx+0x20c]; test ecx,ecx'),
    (0x6f275309, 4, '85c97524', 'jne 0x6f275331（[sel+0x20c]≠0 支→尾跳快照）'),
    (0x6f27530d, 6, '568b75088bce', 'push esi; mov esi,[ebp+8]（出参）; mov ecx,esi'),
    (0x6f275318, 22, 'c70600000000c7460400000000c74608000000005e5d', 'call FUN_6f1bbf60 后三零写 {+0,+4,+8}; pop esi; pop ebp; ret 4'),
    (0x6f275332, 5, 'e9590a0000', 'jmp 0x6f275d90（尾跳选集快照原语·e0262 join）'),
    (0x6f275337, 9, 'cccccccccccccccccc', '体界 0x6f275337 CC 填充 9B'),
    (0x6f399560, 31, '8b511c8b4918e8e5ddc9ff85c0740d81780c6c67612b75048b4054c333c0c3', 'FUN_6f399560 全形 31B（e0335:100 CCommandBar 光标读法 join）'),
    (0x6f39957f, 4, 'cc558bec', '体界：int3 单发垫＋下一函数序言 55 8b ec @0x6f399580'),
    (0x6f388b30, 14, '558bec8b45085356578b388bd985', '序言＋mov eax,[ebp+8]; push ebx; push esi; push edi; mov edi,[eax]'),
    (0x6f388b3b, 4, '8bd985ff', 'mov ebx,ecx; test edi,edi'),
    (0x6f388b41, 5, 'e88af30600', "call FUN_6f3f7ed0（'abil' 父 tag）"),
    (0x6f388b46, 13, '8b178bcf8bf0ff521c8bd68bc8', 'mov edx,[edi]; mov ecx,edi; mov esi,eax; call [edx+0x1c]'),
    (0x6f388b53, 11, 'e89870caff85c074048bf7', 'call FUN_6f02fbf0（is-a）; test eax,eax; je'),
    (0x6f388b60, 8, '33f68b0b3bce741a', 'xor esi,esi; mov ecx,[ebx]; cmp ecx,esi'),
    (0x6f388b64, 4, '3bce741a', 'je 0x6f388b82（旧==新 短路门）'),
    (0x6f388b7d, 4, 'ff470489', 'inc [edi+4]'),
    (0x6f388b80, 12, '89335f5e8bc35b5dc20400cc', 'mov [ebx],esi; pop edi; pop esi; mov eax,ebx'),
    (0x6f388b84, 5, '8bc35b5dc2', 'mov eax,ebx; pop ebx; pop ebp'),
    (0x6f388b88, 3, 'c20400', 'ret 4'),
    (0x6f388b8b, 5, 'cccccccccc', '体界 0x6f388b8b CC 填充 5B'),
    (0x6f356a60, 16, '558bec568bf18b8ee403000085c97424', '序言＋push esi; mov esi,ecx; mov ecx,[esi+0x3e4]; test ecx,ecx'),
    (0x6f356a6c, 4, '85c97424', 'je 0x6f356a94（[CGameUI+0x3e4]==0 支→直接 ret）'),
    (0x6f356a70, 5, 'e8cbb8d6ff', 'call FUN_6f0c2340（消息区清空）'),
    (0x6f356a75, 23, '8b8ee40300008d5510f30f10450c6a00518b01f30f1104', 'mov ecx,[esi+0x3e4]; lea edx,[ebp+0x10]; movss xmm0,[ebp+0xc]; push 0; push ecx'),
    (0x6f356a86, 15, '8b01f30f11042452ff7508ff506c5e', 'mov eax,[ecx]; movss [esp],xmm0; push edx; push [ebp+8]; call [eax+0x6c]'),
    (0x6f356a94, 5, '5e5dc20c00', 'pop esi; pop ebp; ret 0xc'),
    (0x6f356a99, 7, 'cccccccccccccc', '体界 0x6f356a99 CC 填充 7B'),
    (0x6f0c2340, 56, '568bf15733ff39be2401000076215333db8b868c0100008bceff740308e8ee000000478d5b0c3bbe2401000072e35b5f8bce5ee908000000', 'FUN_6f0c2340 全形 56B（逐行 [this+0x18c] 数组 0xc 步→FUN_6f0c2450；尾跳 FUN_6f0c2380·e0328 join）'),
    (0x6f0c1ac9, 5, 'e83271ffff', 'CSimpleMessageFrame ctor FUN_6f0c1ac0 基类调用 FUN_6f0b8c00'),
    (0x6f0c1ace, 6, 'c70638cf956f', 'mov [esi],0x6f95cf38（CSimpleMessageFrame vt·e0340 C㉒ join）'),
    (0x6f0c2070, 138, '558bec568bb178010000578db974010000463b3776278b4f0c85c9750a568bcfe8db0100008bc833d28bc6f7f185d274042bca03f1568bcfe8330800008b47048bf0c1e6048d40018947040377087409c7460400000000eb0233f66a6f68a8cf956fff7508e8aee50500f30f10451089068b450c5f8b008946048b4514f30f11460889460c5e5dc21000', 'CSimpleMessageFrame vt slot27＝FUN_6f0c2070 全形 138B（记录压入体）'),
    (0x6f34af58, 5, 'e8636bd7ff', 'CGameUI ctor：call FUN_6f0c1ac0'),
    (0x6f34af61, 6, '8987e4030000', 'CGameUI ctor：mov [edi+0x3e4],eax'),
    (0x6f98c5a4, 20, '576f726c644672616d654d657373616765000000', '帧名串 "WorldFrameMessage"'),
    (0x6f98c5b8, 12, '4d657373616765466f6e7400', '字体键串 "MessageFont"'),
    (0x6f95cfa4, 4, '70200c6f', 'vt 0x6f95cf38 slot27 表值 0x6f0c2070'),
    (0x6f95cfa8, 23, '4353696d706c654d6573736167654672616d652e637070', 'vt 表尾串 "CSimpleMessageFrame.cpp"'),
    (0x6f950d90, 8, '0000000000000000', '静态零对象 0x6f950d90（8B 全零）'),
    (0x6f950d98, 4, 'db0f4940', '0x6f950d90+8 非零（零对象止于 8B）'),
    (0x6f39ca10, 6, 'b801000000c3', 'slot7 全形 mov eax,1; ret'),
    (0x6f39ca16, 10, 'cccccccccccccccccccc', '体界 0x6f39ca16 CC 填充 10B'),
    (0x6f390c40, 20, '558bec515333d28bd956578d4a01e84de7fbff8b', '序言＋xor edx,edx; mov ebx,ecx; push esi; push edi'),
    (0x6f390c4b, 5, '8d4a01e84d', 'lea ecx,[edx+1]'),
    (0x6f390c53, 10, '8bf88bcb8bb7bc030000', 'mov edi,eax（CGameUI）; mov ecx,ebx; mov esi,[edi+0x3bc]（wf）'),
    (0x6f390c62, 13, '536866001a008bcee89161ccff', 'push ebx; push 0x1a0066; mov ecx,esi; call FUN_6f056e00（注销 0x1a0066）'),
    (0x6f390c6f, 13, '536867001a008bcee88461ccff', 'push ebx; push 0x1a0067; mov ecx,esi; call FUN_6f056e00（注销 0x1a0067）'),
    (0x6f390c7c, 9, '6a008bcee8ebcbfdff', 'push 0; mov ecx,esi; call FUN_6f36d870（名字清 NULL）'),
    (0x6f390c85, 23, '8d45fcc745fc000000005051c70424000000008bce6a00', 'FUN_6f36d700 实参构栈 (wf,0,0,&local{0})'),
    (0x6f390ca1, 18, '518bc451c70424000020418bcf68900d956f', '通知实参构栈 push ecx; mov eax,esp; push ecx; mov [esp],0x41200000; mov ecx,edi; push 0x6f950d90'),
    (0x6f390cb3, 11, 'c70012d3feffe8a25dfcff', 'mov [eax],0xfffed312; call FUN_6f356a60'),
    (0x6f390cbe, 9, '6a008bcfe8f942fcff', 'push 0; mov ecx,edi; call FUN_6f354fc0（脏标）'),
    (0x6f390cc7, 8, 'c7433400000000e8', 'mov [ebx+0x34],0（模式槽清 0）'),
    (0x6f390cd3, 7, '5f5e5b8be55dc3', 'pop edi; pop esi; pop ebx; mov esp,ebp'),
    (0x6f390cd9, 1, 'c3', 'ret'),
    (0x6f390cda, 6, 'cccccccccccc', '体界 0x6f390cda CC 填充 6B'),
    (0x6f38f890, 7, '558bec6aff6870', '序言 push ebp; mov ebp,esp; push -1（SEH）'),
    (0x6f38f8ba, 13, '8b73308975ec85f67403ff4604', 'mov ebx,ecx; mov esi,[ebx+0x30]; mov [ebp-0x14],esi; test esi,esi'),
    (0x6f38f8c7, 11, 'c745fc0000000085f60f84', 'mov [ebp-4],0; test esi,esi; jne→inc [esi+4]（局部持有 +1）'),
    (0x6f38f8d6, 12, '8d45f0508d4dece85e1cfeff', 'lea eax,[ebp-0x10]; push eax; lea ecx,[ebp-0x14]; call FUN_6f371540'),
    (0x6f38f8e2, 5, '8b4df08bf9', 'mov ecx,[ebp-0x10]; mov edi,ecx'),
    (0x6f38f909, 21, '8b57108b4f0ce83c7acaff85c0742c33c981780c6c', 'mov edx,[edi+0x10]; mov ecx,[edi+0xc]; call FUN_6f037350; test eax,eax; je'),
    (0x6f38f91a, 27, '81780c6c67612b0f94c133d285c90f45d085d27415837a2000750f', "'lga+' 门 sete/cmovne＋[edx+0x20]==0 活性门"),
    (0x6f38f935, 15, 'f747200010000074148b078bcfeb04', 'test [edi+0x20],0x1000; je; mov eax,[edi]; mov ecx,edi; jmp'),
    (0x6f38f944, 14, '8b068bce6a006a00ff9090010000', '回退支 mov eax,[esi]; mov ecx,esi; push 0; push 0; call [eax+0x190]'),
    (0x6f38f952, 8, 'c645fc0085ff740b', 'mov [ebp-4],0; test edi,edi; je'),
    (0x6f38f95a, 13, 'ff4f0475068b078bcfff108b4b', 'dec [edi+4]; jne; mov eax,[edi]; mov ecx,edi; call [eax]'),
    (0x6f38f965, 22, '8b4b3085c97410ff490475048b01ff10c74330000000', 'mov ecx,[ebx+0x30]; test; je; dec [ecx+4]; jne; mov eax,[ecx]; call [eax]; mov [ebx+0x30],0'),
    (0x6f38f97c, 7, 'c745fcffffffff', 'mov [ebp-4],-1'),
    (0x6f38f9a3, 1, 'c3', 'ret'),
    (0x6f38f9a4, 12, 'cccccccccccccccccccccccc', '体界 0x6f38f9a4 CC 填充 12B'),
    (0x6f371540, 30, '558bec51ff318b4d08c745fc00000000e8ab20e6ff8b45088be55dc20400', 'FUN_6f371540 全形 30B（out=FUN_6f1d3600(&out,*hold)）'),
    (0x6f372b90, 7, '558bec6aff68c0', '序言 push ebp; mov ebp,esp; push -1（SEH）'),
    (0x6f372bb8, 8, '8b1d6065be6f33f6', 'mov ebx,[0x6fbe6560]; xor esi,esi'),
    (0x6f372bbf, 10, 'f68975ec8975fc85db74', 'mov [ebp-0x14],esi; mov [ebp-4],esi; test ebx,ebx; je'),
    (0x6f372bca, 5, 'e8a1482f00', "call FUN_6f667470（返回 'u3w+' CUnit tag·e0257 join）"),
    (0x6f372bcf, 22, '8b138bcb8bf8ff521c8bd78bc8e80fd0cbff85c07408', 'mov edx,[ebx]; mov ecx,ebx; mov edi,eax; call [edx+0x1c]; mov edx,edi; mov ecx,eax; call FUN_6f02fbf0; test eax,eax; je'),
    (0x6f372be1, 13, '85c07408ff43048bf38975ec33', 'inc [ebx+4]; mov esi,ebx; mov [ebp-0x14],esi'),
    (0x6f372bf9, 12, '39155465be6f0f86d4000000', 'cmp [0x6fbe6554],edx; jbe（全局列表计数界）'),
    (0x6f372c05, 6, '8b3da840be6f', 'mov edi,[0x6fbe40a8]（句柄双表）'),
    (0x6f372c10, 11, 'a15865be6f8b149085d20f', 'mov eax,[0x6fbe6558]; mov edx,[eax+edx*4]; test edx,edx'),
    (0x6f372ca6, 10, '81a280020000fffeffff', 'and [edx+0x280],0xfffffeff（清 0x100 位）'),
    (0x6f372cb0, 11, '33c03bd68bca0f94c05050', 'xor eax,eax; cmp edx,esi; mov ecx,edx; sete al'),
    (0x6f372cb9, 12, '5050e8304a2c008b3da840be', 'push eax; push eax; call FUN_6f6376f0'),
    (0x6f372d0a, 15, '6a006afe683828b86f50e8b5d8daff', 'push 0; push -2; push 0x6fb82838; push eax; call FUN_6f1205ce'),
    (0x6f372d19, 10, 'c7055065be6f00000000', 'mov [0x6fbe6550],0'),
    (0x6f372d23, 10, 'c7055465be6f00000000', 'mov [0x6fbe6554],0'),
    (0x6f372d2d, 10, 'c7055865be6f00000000', 'mov [0x6fbe6558],0'),
    (0x6f372d5e, 1, 'c3', 'ret'),
    (0x6f372d6b, 5, 'cccccccccc', '体界 0x6f372d6b CC 填充 5B'),
    (0x6f372d60, 11, '81a180020000fffeffffc3', '邻接单槽清位体 and [ecx+0x280],0xfffffeff; ret @0x6f372d60'),
    (0x6f6376f0, 13, '558bec837d0800568bf1742383', 'FUN_6f6376f0 头 cmp [ebp+8],0（e0223:900 join·闪选可见性派发体）'),
    (0x6f667470, 6, 'b87533772bc3', "FUN_6f667470 全形 mov eax,0x2b773375('u3w+'); ret"),
    (0x6f3a09b0, 14, '558bec8b55088b42083d64001a00', '序言＋mov edx,[ebp+8]; mov eax,[edx+8]; cmp eax,0x1a0064'),
    (0x6f3a09be, 4, '775d7452', 'ja 0x6f3a0a1d; je 0x6f3a0a14'),
    (0x6f3a09c2, 7, '3d65000300772f', 'cmp eax,0x30065; ja 0x6f3a09f8'),
    (0x6f3a09c9, 2, '7424', 'je 0x6f3a09ef（0x30065）'),
    (0x6f3a09cb, 7, '3d640001007414', 'cmp eax,0x10064; je 0x6f3a09e6'),
    (0x6f3a09d2, 12, '3d640003000f858e00000089', 'cmp eax,0x30064; jne 0x6f3a0a6b'),
    (0x6f3a09f8, 6, '2d6400050074', 'sub eax,0x50064; je 0x6f3a0a0b'),
    (0x6f3a09ff, 3, '487569', 'dec eax; jne 0x6f3a0a6b'),
    (0x6f3a0a1d, 7, '3d640006407740', 'cmp eax,0x40060064; ja 0x6f3a0a64'),
    (0x6f3a0a24, 2, '7435', 'je 0x6f3a0a5b（0x40060064）'),
    (0x6f3a0a26, 10, '2d65001a0083f803773b', 'sub eax,0x1a0065; cmp eax,3; ja 0x6f3a0a6b'),
    (0x6f3a0a30, 7, 'ff2485800a3a6f', 'jmp [eax*4+0x6f3a0a80]（跳表 0x1a0065..0x1a0068）'),
    (0x6f3a0a64, 7, '3d660006407409', 'cmp eax,0x40060066; je 0x6f3a0a74'),
    (0x6f3a0a7d, 3, '8d4900', 'lea ecx,[ecx]（表前对齐垫）'),
    (0x6f3a0a80, 16, '370a3a6f490a3a6f520a3a6f400a3a6f', '跳表 4 项'),
    (0x6f3a5e20, 22, '558bec8b450850ff7028ff7030e86e0400005dc20400', '0x1a0064 臂 0x6f3a5e20 全形 22B（壳→FUN_6f3a62a0）'),
    (0x6f3a5e36, 10, 'cccccccccccccccccccc', '体界 0x6f3a5e36 CC 填充 10B'),
    (0x6f38c1d9, 22, '8d45ac8bcf50e87cd3000050ff77108bcbe8a1d42d00', '循一：push &[ebp-0x54]（6f669690 第 3 参先压）→call FUN_6f399560→push eax→push [edi+0x10]→mov ecx,ebx→call FUN_6f669690'),
    (0x6f38c326, 22, '8d45ac508bcfe82fd2000050ff77108bcbe854d32d00', '循二：同形站位'),
    (0x6f38c1f6, 6, '837d9400742a', 'cmp [ebp-0x6c],0（bit24 旗）; je'),
    (0x6f38c1fc, 25, '8b018d9578ffffff52ff90bc020000f30f10000f2f45987611', '评分站 call [eax+0x2bc](&[ebp-0x88])→movss→comiss [ebp-0x68]→jbe'),
    (0x6f38c215, 17, '8d45acf30f114598508d4da0e80ac9ffff', 'best 更新：movss [ebp-0x68],xmm0→push &[ebp-0x54]→lea ecx,[ebp-0x60]→call FUN_6f388b30'),
    (0x6f38c226, 6, '837d8c00751a', 'cmp [ebp-0x74],0（bit23 旗）; jne 0x6f38c246'),
    (0x6f38c246, 12, '8d45ac508d4da0e8dec8ffff', 'bit23 支：push &[ebp-0x54]→lea ecx,[ebp-0x60]→call FUN_6f388b30'),
    (0x6f38c5ca, 47, '6a408d55b0b9fc44996fe82745d0ff518bc4518b8d74ffffffc7042400000000c70012d3feff8d45b050e867a4fcff', '尾段通知：SELECTTARGET→[ebp-0x50] 0x40 缓冲→FUN_6f356a60(&buf,0.0f,0xfffed312)'),
]

CALLS = [
    (0x6f6696b3, 0x6f044150),
    (0x6f669711, 0x6f044150),
    (0x6f66973d, 0x6f3f7ed0),
    (0x6f66974f, 0x6f02fbf0),
    (0x6f275313, 0x6f1bbf60),
    (0x6f399566, 0x6f037350),
    (0x6f388b41, 0x6f3f7ed0),
    (0x6f388b53, 0x6f02fbf0),
    (0x6f356a70, 0x6f0c2340),
    (0x6f0c1ac9, 0x6f0b8c00),
    (0x6f0c2090, 0x6f0c2270),
    (0x6f0c20a8, 0x6f0c28e0),
    (0x6f0c20d5, 0x6f120688),
    (0x6f0c235d, 0x6f0c2450),
    (0x6f34af58, 0x6f0c1ac0),
    (0x6f390c4e, 0x6f34f3a0),
    (0x6f390c5d, 0x6f38f890),
    (0x6f390c6a, 0x6f056e00),
    (0x6f390c77, 0x6f056e00),
    (0x6f390c80, 0x6f36d870),
    (0x6f390c9c, 0x6f36d700),
    (0x6f390cb9, 0x6f356a60),
    (0x6f390cc2, 0x6f354fc0),
    (0x6f390cce, 0x6f372b90),
    (0x6f38f8dd, 0x6f371540),
    (0x6f38f90f, 0x6f037350),
    (0x6f372bca, 0x6f667470),
    (0x6f372bdc, 0x6f02fbf0),
    (0x6f372cbb, 0x6f6376f0),
    (0x6f372d14, 0x6f1205ce),
    (0x6f371550, 0x6f1d3600),
    (0x6f637702, 0x6f374560),
    (0x6f637715, 0x6f374e60),
    (0x6f637726, 0x6f3790d0),
    (0x6f3a5e2d, 0x6f3a62a0),
    (0x6f38c1df, 0x6f399560),
    (0x6f38c1ea, 0x6f669690),
    (0x6f38c32c, 0x6f399560),
    (0x6f38c337, 0x6f669690),
    (0x6f38c221, 0x6f388b30),
    (0x6f38c24d, 0x6f388b30),
    (0x6f38c5d4, 0x6f090b00),
    (0x6f38c5f4, 0x6f356a60),
]

JMPS = [
    (0x6f275332, 0x6f275d90),
    (0x6f0c2373, 0x6f0c2380),
    (0x6f3a09e1, 0x6f39f3e0),
    (0x6f3a09ea, 0x6f3a4af0),
    (0x6f3a09f3, 0x6f3a1aa0),
    (0x6f3a0a06, 0x6f3a1920),
    (0x6f3a0a0f, 0x6f3a5530),
    (0x6f3a0a18, 0x6f3a5e20),
    (0x6f3a0a3b, 0x6f3a0fd0),
    (0x6f3a0a44, 0x6f3a6af0),
    (0x6f3a0a4d, 0x6f3a5e40),
    (0x6f3a0a56, 0x6f3a1620),
    (0x6f3a0a5f, 0x6f3a1f30),
    (0x6f3a0a6f, 0x6f3a0250),
    (0x6f3a0a78, 0x6f3a20a0),
]

ARMS = [
    (0x30064, 0x6f3a09e1, 0x6f39f3e0),
    (0x10064, 0x6f3a09ea, 0x6f3a4af0),
    (0x30065, 0x6f3a09f3, 0x6f3a1aa0),
    (0x400500c9, 0x6f3a0a0f, 0x6f3a5530),
    (0x400500ca, 0x6f3a0a06, 0x6f3a1920),
    (0x1a0064, 0x6f3a0a18, 0x6f3a5e20),
    (0x1a0065, 0x6f3a0a3b, 0x6f3a0fd0),
    (0x1a0066, 0x6f3a0a4d, 0x6f3a5e40),
    (0x1a0067, 0x6f3a0a56, 0x6f3a1620),
    (0x1a0068, 0x6f3a0a44, 0x6f3a6af0),
    (0x40060064, 0x6f3a0a5f, 0x6f3a1f30),
    (0x40060066, 0x6f3a0a78, 0x6f3a20a0),
    (0x0, 0x6f3a0a6f, 0x6f3a0250),
]

BODIES = [
    (0x6f3a0fd0, 0x6f3a161f),
    (0x6f3a1620, 0x6f3a191c),
    (0x6f3a1920, 0x6f3a1a18),
    (0x6f3a1aa0, 0x6f3a1c08),
    (0x6f3a1f30, 0x6f3a2095),
    (0x6f3a20a0, 0x6f3a2157),
    (0x6f3a4af0, 0x6f3a4f97),
    (0x6f3a5530, 0x6f3a5674),
    (0x6f3a5e40, 0x6f3a6297),
    (0x6f39f3e0, 0x6f39f4d5),
    (0x6f3a0250, 0x6f3a02a5),
    (0x6f3a6af0, 0x6f3a71a8),
]
# COL 0x6fa6ffb4 sig=0 ofs=0 cd=0 TD=0x6fb7d8c4 name=b'.?AVCSimpleMessageFrame@@' CHD=0x6fa6ffc8
# VT [0]0x6f0c2530 [1]0x6f0bd240 [2]0x6f0c1fc0 [3]0x6f0bd920 [4]0x6f0bce10 [5]0x6f0b9fa0 [6]0x6f0bce40 [7]0x6f0bcdf0 [8]0x6f0b9740 [9]0x6f0b9650 [10]0x6f0ba1a0 [11]0x6f0b9b40 [12]0x6f0b9ad0 [13]0x6f0c2760 [14]0x6f0b9b50 [15]0x6f0b9950 [16]0x6f0b9a60 [17]0x6f0b9ae0 [18]0x6f0b9af0 [19]0x6f0b9b00 [20]0x6f0b9b10 [21]0x6f0b9b20 [22]0x6f0b9b30 [23]0x6f0b9a70 [24]0x6f0b9aa0 [25]0x6f0b96b0 [26]0x6f0ba100 [27]0x6f0c2070



def main():
    # ===== T0 环境自检 =====
    sha = hashlib.sha256(DATA).hexdigest()
    check(sha == EXPECTED_SHA, f'T0 Game.dll sha256 = {sha[:16]}…{sha[-8:]}')
    tsec = sec_by_name('.text')
    check(tsec is not None and tsec[1] == 0x6f001000 and max(tsec[2], tsec[4]) == 0x94d000,
          f'.text = [0x{tsec[1]:x}, 0x{tsec[1] + max(tsec[2], tsec[4]):x})（全节普查覆盖·R392 探针窗口 0x180000 之后的复核基准）')

    # ===== 结论摘要（摘要自足：消费窗不回读 raw）=====
    section('结论摘要（适用范围＝Game.dll e04d1716…静态字节；CTargetMode vt 0x6f98be80；运行期语义沿留）')
    say('① FUN_6f669690(ecx=选集元素, [ebp+8]=arg1, [ebp+0xc]=arg2, [ebp+0x10]=&out; ret 0xc)：'
        '链＝能力记录句柄对链（头 [arg0+0x1dc]／next [abil+0x24]，双 −1 或 FUN_6f044150 返 0 终止；'
        'FUN_6f044150＝句柄对解引用＋[rec+0x20]==0 活性门→取 [rec+0x54]）；逐节点 CAbility 六门：'
        'vt+0x21c(arg1)≠0 ∧ vt+0xa0()==arg2 ∧ vt+0x264(arg1,本机玩家,3)==0 ∧ [esi+0x40]≤0 ∧ [esi+0x3c]≤0 ∧ [esi+0x44]≤0'
        '（三整数比较 >0 跳过·全 ≤0 才入命中臂）；首个命中→is-a(vt+0x1c(),\'abil\') typed 赋入 *out（旧释放/新 +1），未命中→*out=NULL。')
    say('② FUN_6f275300(this=选集容器, [ebp+8]=&out; ret 4)：[this+0x20c]==0→FUN_6f1bbf60(&out) 释放＋{+0,+4,+8} 三零（空快照）；'
        '否则 pop ebp; jmp FUN_6f275d90（选集快照原语·e0262:142 join）。')
    say('③ FUN_6f399560(this; 无栈参 ret)：edx=[this+0x1c]; ecx=[this+0x18]; call FUN_6f037350→非空∧[eax+0xc]==\'lga+\'→[eax+0x54]；否则 0（e0335:100 逐字节 join）。'
        'R392 站位读法精化：slot9 调用点先 push &[ebp-0x54] 是为随后 FUN_6f669690 预压的 out 槽（6f399560 无栈参），push eax(6f399560 返回) 作其 arg2、push [edi+0x10] 作 arg1。')
    say('④ FUN_6f388b30(this=&dst, [ebp+8]=&src; ret 4)：edi=*src≠0∧is-a(vt+0x1c(),\'abil\')→esi=edi 否则 esi=0；'
        '*dst==esi 短路；旧 refcount−1（归零 vt[0] 释放）；新 +1；*dst=esi；返回 &dst。')
    say('⑤ FUN_6f356a60(this=CGameUI, [ebp+8]=文本对象, [ebp+0xc]=float, [ebp+0x10]=arg2; ret 0xc)：'
        'ecx=[this+0x3e4]（CSimpleMessageFrame·帧名 "WorldFrameMessage"）为 0→直退；否则 FUN_6f0c2340(ecx) 清行→'
        'vt+0x6c(ecx)(文本对象, &arg2, float, 0)；vt slot27=FUN_6f0c2070：[this+0x174] 向量 16B 步追加记录 '
        '{+0 文本副本(FUN_6f120688), +4=*arg2, +8=float, +0xc=arg3}；ret 0x10。')
    say('⑦ slot3(this, [ebp+8]=evt; ret 4)：eax=[evt+8] 事件码 13 臂尾跳（见 TC/TD）；'
        'slot7(this)＝mov eax,1; ret；slot10(this)=退出回调：FUN_6f34f3a0→wf=[CGameUI+0x3bc]→FUN_6f38f890(this)→'
        'FUN_6f056e00(wf,0x1a0066,this)/(wf,0x1a0067,this) 注销对→FUN_6f36d870(wf,0)→FUN_6f36d700(wf,0,0,&zero)→'
        'FUN_6f356a60(CGameUI,0x6f950d90 静态零对象(8B 全零),10.0f,0xfffed312)→FUN_6f354fc0(CGameUI,0)→[this+0x34]=0→FUN_6f372b90()。')
    say('FUN_6f38f890(this; 276B)：esi=[this+0x30]（局部持有 +1）；FUN_6f371540(&hold,&out)→edi=out；'
        'edi≠0∧解引用 [edi+0xc/0x10] 为活 \'lga+\'∧[edi+0x20]&0x1000→[edi]vt+0x190(0,0)，否则回退 [esi]vt+0x190(0,0)；'
        '释放 [this+0x30] 并清 0。')
    say('FUN_6f372b90(; 475B)：esi=[0x6fbe6560] 且 is-a(CUnit)→持有；遍历全局列表 {0x6fbe6550 cap, 0x6fbe6554 count, 0x6fbe6558 array}：'
        '句柄解引用＋\'lga+\'∧[+0x20]==0→[rec+0x280]&=~0x100→FUN_6f6376f0(rec, rec==esi, rec==esi)；'
        '逐元释放→FUN_6f1205ce(array,0x6fb82838,-2,0) typed-free→三全局清 0→释放 esi。')
    say('未决项（沿留）：slot3 十臂体级（10 体 6398B）；[arg0+0x1dc] 链宿主类写方；vt+0x21c 业务名；'
        '+0x3c/+0x40/+0x44 三计数字段名；[mode+0x10]/[mode+0x18..0x1c]/[mode+0x30]/[mode+0x34] 写方；'
        '0xfffed312 语义与 bit23/bit24 旗语义（运行期他机）；e0335:156/e0335:235 勘正候选（CTargetMode slot3 六臂→十三臂·0x400500c9/ca→0x50064/0x50065）。')

    # ===== T1..T9 钉值站（机械导出真字节；按索引分段＝generator 分组顺序）=====
    groups = [
        (21, 'T1 ① FUN_6f669690＝能力链六门谓词查询→\'abil\' typed 出参'),
        (6, 'T2 ② FUN_6f275300＝选集快照守卫壳'),
        (2, 'T3 ③ FUN_6f399560＝模式上下文 getter（e0335:100 销案级引用）'),
        (12, 'T4 ④ FUN_6f388b30＝\'abil\' typed AgentPtr 赋值体'),
        (19, 'T5 ⑤ FUN_6f356a60＝CGameUI 消息帧转发体＋CSimpleMessageFrame slot27'),
        (2, 'T6 ⑦ slot7＝0x6f39ca10 常真谓词'),
        (51, 'T7 ⑦ slot10＝0x6f390c40 退出回调全形＋两 callee'),
        (17, 'T8 ⑦ slot3＝0x6f3a09b0 事件码分发体'),
        (8, 'T9 R392 进场回调体 FUN_6f38c070 内调用站位对合'),
    ]
    start = 0
    for cnt, title in groups:
        section(title)
        for va, n, hx, label in PINS[start:start + cnt]:
            check(b(va, n) == bytes.fromhex(hx), f'{label}（{va:#x}·{n}B＝{hx}）')
        start += cnt
    check(start == len(PINS), f'PINS 分段守恒：{start} == {len(PINS)}')

    # ===== E8 机械解 =====
    section('TA E8 rel32 机械解（五体及其一级 callee 调用站）')
    for site, tgt in CALLS:
        check(b(site, 1) == b'\xe8' and call_target(site) == tgt,
              f'call {site:#x} → {tgt:#x}')

    section('TB E9 rel32 机械解（尾跳站）')
    for site, tgt in JMPS:
        check(b(site, 1) == b'\xe9' and call_target(site) == tgt,
              f'jmp {site:#x} → {tgt:#x}')

    # ===== T8 slot3 十三臂全表 =====
    section('TC slot3 分发体 13 臂全表（事件码→尾跳站→终目标）')
    for code, site, tgt in ARMS:
        nm = '缺省臂' if code == 0 else f'0x{code:x} 臂'
        check(b(site, 1) == b'\xe9' and call_target(site) == tgt, f'{nm} {site:#x} → {tgt:#x}')
    table = struct.unpack('<4I', b(0x6f3a0a80, 16))
    check(list(table) == [0x6f3a0a37, 0x6f3a0a49, 0x6f3a0a52, 0x6f3a0a40],
          f'跳表 0x6f3a0a80 四项＝{[hex(v) for v in table]}（0x1a0065..0x1a0068 序）')
    section('TD 十二臂体体界（序言 55 8b ec＋CC 填充；0x1a0064 臂 22B 壳另列 T8）')
    for s, e in BODIES:
        check(b(s, 3) == bytes.fromhex('558bec') and b(e, 1) == b'\xcc',
              f'臂体 [{s:#x}, {e:#x}) = {e - s}B')

    # ===== TE 类身份与常量 =====
    section('TE 类身份／字符串／常量')
    vt = struct.unpack_from('<12I', DATA, va2off(0x6f98be80))
    check(vt[3] == 0x6f3a09b0 and vt[7] == 0x6f39ca10 and vt[9] == 0x6f38c070 and vt[10] == 0x6f390c40,
          f'CTargetMode vt 0x6f98be80 slot3/7/9/10 表值＝{vt[3]:#x}/{vt[7]:#x}/{vt[9]:#x}/{vt[10]:#x}（R392 join）')
    col = struct.unpack_from('<I', DATA, va2off(0x6f95cf38) - 4)[0]
    ptd = struct.unpack_from('<I', DATA, va2off(col) + 12)[0]   # COL+0xc = pTypeDescriptor
    td_off = va2off(ptd) + 8
    td_name = DATA[td_off:DATA.index(b'\x00', td_off)]
    check(col == 0x6fa6ffb4 and td_name == b'.?AVCSimpleMessageFrame@@',
          f'vt 0x6f95cf38 COL {col:#x}→TD {ptd:#x} {td_name.decode()}（e0340 C㉒ RTTI join）')
    msg_vt = struct.unpack_from('<28I', DATA, va2off(0x6f95cf38))
    check(msg_vt[27] == 0x6f0c2070 and b(0x6f95cfa8, 4) == b'CSim',
          'vt 0x6f95cf38 恰 28 槽（slot27=+0x6c=0x6f0c2070·slot28 起为源文件串）')
    check(b(0x6f98c5a4, 20) == b'WorldFrameMessage\x00\x00\x00' and b(0x6f98c5dc, 24) == b'WorldFrameUnitMessage\x00\x00\x00',
          '帧名串 0x6f98c5a4="WorldFrameMessage"（[CGameUI+0x3e4]）／0x6f98c5dc="WorldFrameUnitMessage"（[CGameUI+0x3e8]）')
    check(b(0x6f34b16c, 6) == bytes.fromhex('8987e8030000'),
          'CGameUI ctor 第二实例写站 mov [edi+0x3e8],eax @0x6f34b16c（同 ctor FUN_6f0c1ac0 族·e0328 ClearTextMessages 面）')
    check(f32_bits(0x41200000) == 10.0 and f32_bits(0x00000000) == 0.0,
          'float 实参位型：0x41200000=10.0f（slot10 等 5 站）／0x00000000=0.0f（slot9 站）')
    check(struct.unpack('<i', struct.pack('<I', 0xfffed312))[0] == -0x12CEE,
          '0xfffed312 有符号读＝−77038（通知 id 字面·语义运行期他机·本刀不取）')
    check(b(0x6f667470, 6) == bytes.fromhex('b87533772bc3') and b(0x6f3f7ed0, 6) == bytes.fromhex('b86c696261c3'),
          "类型 tag 常量体：FUN_6f667470→'u3w+'（CUnit）／FUN_6f3f7ed0→'abil'（CAbility 父 tag）")

    # ===== TF 全 .text E8/E9 普查 =====
    section('TF 全 .text E8/E9 直调普查（调用站清单）')
    census_expect = [
        (0x6f669690, [0x6f38c1ea, 0x6f38c337], 'FUN_6f669690 恰 2 站＝全在 CTargetMode slot9 体'),
        (0x6f275300, [0x6f38c11f], 'FUN_6f275300 恰 1 站＝CTargetMode slot9 体'),
        (0x6f388b30, [0x6f38c221, 0x6f38c24d], 'FUN_6f388b30 恰 2 站＝全在 CTargetMode slot9 体'),
        (0x6f399560, [0x6f34f14d, 0x6f367e1e, 0x6f36eec8, 0x6f38c1df, 0x6f38c32c, 0x6f392939, 0x6f39294c,
                      0x6f39f4b8, 0x6f3a105d, 0x6f3a17f7, 0x6f3a1b72, 0x6f3a1fe5, 0x6f3a4b39, 0x6f3a5fa2,
                      0x6f3a5fbb, 0x6f3a632a, 0x6f3a6b86],
         'FUN_6f399560 恰 17 站＝模式族事件臂共享 getter'),
        (0x6f356a60, [0x6f35073e, 0x6f35075f, 0x6f358a46, 0x6f35a0f9, 0x6f38c5f4, 0x6f390cb9],
         'FUN_6f356a60 恰 6 站（slot9＋slot10＋CGameUI 域 4 站）'),
        (0x6f38f890, [0x6f390c5d, 0x6f3a168a, 0x6f3a1796, 0x6f3a18d9, 0x6f3a5e93, 0x6f3a5f55, 0x6f3a5f7d,
                      0x6f3a605f, 0x6f3a626c],
         'FUN_6f38f890 恰 9 站（slot10＋slot3 的 0x1a0067/0x1a0066 臂×8）'),
        (0x6f372b90, [0x6f368fe5, 0x6f373558, 0x6f37a58c, 0x6f390cce],
         'FUN_6f372b90 恰 4 站（含 FUN_6f37a570 闪选圈尾体 0x6f37a570 内 1 站）'),
        (0x6f3a5e20, [0x6f3a0a18], 'FUN_6f3a5e20 唯一引用＝slot3 分发体 E9 尾跳站 0x6f3a0a18（零 E8 直调）'),
        (0x6f38c070, [], 'R392 主定谳复核：FUN_6f38c070 全 .text E8/E9 零直调维持（R392 探针普查窗口 0x180000 未覆盖 0x6f190000 之后·本探针整节复核）'),
    ]
    for tgt, want, label in census_expect:
        got = census_e8e9(tgt)
        check(sorted(got) == sorted(want), f'{label}（实测 {[hex(x) for x in got]}）')
    for tgt, slot in ((0x6f3a09b0, 3), (0x6f39ca10, 7), (0x6f390c40, 10), (0x6f38c070, 9)):
        e8 = census_e8e9(tgt)
        imm = census_imm32(tgt)
        ok = (len(e8) == 0 and len(imm) == 1 and imm[0] == ('.rdata', 0x6f98be80 + 4 * slot))
        check(ok, f'虚槽面两通道：{tgt:#x} E8/E9 零站＋全镜像 imm32 恰 1＝.rdata 0x{0x6f98be80 + 4 * slot:x}（CTargetMode slot{slot}）')
    for tgt in (0x6f669690, 0x6f275300, 0x6f388b30):
        imm = census_imm32(tgt)
        check(len(imm) == 0, f'{tgt:#x} 全镜像 imm32 零出现（非函数指针安装·仅 E8 直调）')

    section('TG 0xfffed312 字面 .text 普查（附带静态读数·不语义定谳）')
    sites = [va for name, va in census_imm32(0xfffed312) if name == '.text']
    want_sites = [0x6f29366a, 0x6f29376d, 0x6f299bd1, 0x6f34e35a, 0x6f350738, 0x6f35075b, 0x6f354f95, 0x6f35817a,
                  0x6f358a40, 0x6f35a0f5, 0x6f3812d6, 0x6f384bab, 0x6f38c5ec, 0x6f390cb5]
    check(sorted(sites) == sorted(want_sites), f'0xfffed312 .text 恰 {len(sites)} 站＝{[hex(x) for x in sites]}')
    for site, callsite in ((0x6f350738, 0x6f35073e), (0x6f35075b, 0x6f35075f), (0x6f358a40, 0x6f358a46),
                           (0x6f35a0f5, 0x6f35a0f9), (0x6f38c5ec, 0x6f38c5f4), (0x6f390cb5, 0x6f390cb9)):
        check(call_target(callsite) == 0x6f356a60 and callsite - site in (4, 6, 8),
              f'FUN_6f356a60 调用站 {callsite:#x} 前携 0xfffed312 写站 {site:#x}（六站全携·id＝该转发体固定实参）')
    check(call_target(0x6f358185) == 0x6f3574b0 and b(0x6f358178, 6) == bytes.fromhex('c70012d3feff'),
          '同形异体：FUN_6f3574b0 调用站 0x6f358185 前亦携 (10.0f,0xfffed312) 实参对（0x6f358178 写站）')

    say('')
    say(f'## 结果: {PASS} PASS / {FAIL} FAIL')
    return 0 if FAIL == 0 else 1


if __name__ == '__main__':
    rc = main()
    summary = '\n'.join(LINES) + '\n'
    if '--write' in sys.argv:
        os.makedirs(os.path.dirname(SUMMARY_PATH), exist_ok=True)
        with open(SUMMARY_PATH, 'w', encoding='utf-8', newline='\n') as f:
            f.write(summary)
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        print(f'--write summary -> {SUMMARY_PATH} sha256 {h}')
    elif '--check' in sys.argv:
        h = hashlib.sha256(summary.encode('utf-8')).hexdigest()
        if os.path.exists(SUMMARY_PATH):
            with open(SUMMARY_PATH, 'r', encoding='utf-8', newline='') as f:
                old = f.read()
            same = hashlib.sha256(old.encode('utf-8')).hexdigest() == h
            print(f'--check sha256 {h} same={same}')
            if not same:
                rc = 2
        else:
            print(f'--check summary missing ({SUMMARY_PATH})')
            rc = 2
    sys.exit(rc)
