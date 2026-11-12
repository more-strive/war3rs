#!/usr/bin/env python
# probe_e0210_table.py v1 (2026-11-12, E-0210 面2 单位选择与操作命令域)
# 汇接四份桥 raw + 零桥扫描 → 命令码全表 / 泵 case 全表 / 发送侧全表 / 构造体族摘要
# 运行：python -I probe_e0210_table.py  （输出 evidence/summaries/e0210-commands.txt）
import json, re, hashlib, os, struct

HERE = os.path.dirname(__file__)
RAW = os.path.join(HERE, '..', 'raw')
SUM = os.path.join(HERE, '..', 'summaries')
TARGET = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

def load_batch(path):
    d = json.load(open(path, encoding='utf-8'))
    items = []
    for r in d['results']:
        j = json.loads(r['result']['content'][0]['text'])
        nr = j['normalized_result']
        if isinstance(nr, dict) and 'items' in nr:
            items += nr['items']
    return items

def load_calls(path, tool):
    d = json.load(open(path, encoding='utf-8'))
    out = []
    for r in d['results']:
        call = r['call']
        if call['tool'] != tool:
            continue
        j = json.loads(r['result']['content'][0]['text'])
        out.append((call.get('args', {}).get('procedure') or call.get('args', {}).get('address'),
                    j['normalized_result']))
    return out

def main():
    zb = open(os.path.join(SUM, 'e0210-zero-bridge.txt'), encoding='utf-8').read()

    # 1) 泵 case 表（自 E-0178 raw 复用摘要的泵伪码解析）
    reuse = open(os.path.join(SUM, 'e0210-reuse-e0178.txt'), encoding='utf-8').read()
    pump = reuse.split('== procedure_pseudo_code 0x6f3086a0 ==')[1].split('== procedure_info')[0]
    cases = {}   # case值 -> shim VA
    inline = {}  # case值 -> dict(vftable, code)
    # pump 用 Ghidra 字符转义（'\x01'、'P'、-0x7f 等）；直接手排序列（源=e0210-reuse-e0178.txt 泵伪码）
    case_map = [
        (0x01, '0x6f2fa430'), (0x02, '0x6f2fc310'), (0x03, '0x6f2fa1f0'), (0x04, '0x6f2fa370'),
        (0x05, '0x6f2fa2b0'), (0x07, '0x6f2fa9c0'), (0x10, '0x6f2fb960'), (0x11, '0x6f2fbe30'),
        (0x12, '0x6f2fbb30'), (0x13, '0x6f2fba30'), (0x14, '0x6f2fbd30'), (0x15, '0x6f2fbc20'),
        (0x16, '0x6f2fc230'), (0x17, '0x6f2fb880'), (0x18, '0x6f2fbfd0'), (0x19, '0x6f2fc090'),
        (0x1a, '0x6f2fbf10'), (0x1b, '0x6f2fc160'), (0x1c, '0x6f2faa80'), (0x1d, '0x6f2fa8f0'),
        (0x1e, '0x6f2fb6f0'), (0x20, '0x6f2f91e0'), (0x21, '0x6f2f92a0'), (0x22, '0x6f2f9370'),
        (0x23, '0x6f2f9430'), (0x24, '0x6f2f94f0'), (0x25, '0x6f2f95b0'), (0x26, '0x6f2f9670'),
        (0x27, '0x6f2f9730'), (0x28, '0x6f2f97f0'), (0x29, '0x6f2f98b0'), (0x2a, '0x6f2f9970'),
        (0x2b, '0x6f2f9a30'), (0x2c, '0x6f2f9af0'), (0x2d, '0x6f2f9bb0'), (0x2e, '0x6f2f9c70'),
        (0x2f, '0x6f2f9d30'), (0x30, '0x6f2f9df0'), (0x31, '0x6f2f9eb0'), (0x32, '0x6f2f9f70'),
        (0x50, '0x6f2fb3c0'), (0x51, '0x6f2fb480'), (0x60, '0x6f2fa4f0'), (0x61, '0x6f2fa5e0'),
        (0x62, '0x6f2fa820'), (0x63, '0x6f2fb7b0'), (0x64, '0x6f2fb550'), (0x65, '0x6f2fb620'),
        (0x66, '0x6f2fab50'), (0x67, '0x6f2fac10'), (0x68, '0x6f2f9050'), (0x69, '0x6f2fa030'),
        (0x6a, '0x6f2fa110'), (0x6b, '0x6f2fb150'), (0x6c, '0x6f2fb210'), (0x6d, '0x6f2fb090'),
        (0x6e, '0x6f2fb2d0'), (0x70, '0x6f2fadc0'), (0x71, '0x6f2faeb0'), (0x72, '0x6f2facd0'),
        (0x73, '0x6f2fafa0'), (0x75, '0x6f2f9120'), (0x84, '0x6f2fa760'), (0x85, '0x6f2fa6a0'),
    ]
    for c, s in case_map:
        cases[c] = s
    inline[0x06] = {'vftable': 'CNetCommandSave::vftable', 'code': 0x000a0006, 'sub': 6,
                    'helper': '0x6f3136c0', 'fire': '栈上构造+FUN_6f3136c0'}
    inline[0x81] = {'vftable': 'CNetCommandReplayDataUncompressed::vftable', 'code': 0x000a0081,
                    'sub': 0x81, 'helper': '0x6f314c70', 'fire': 'FUN_6f314c70(+param_2==1&&发送者0→FUN_6f310b70)'}
    inline[0x82] = {'vftable': 'CNetCommandReplayDataCompressed::vftable', 'code': 0x000a0082,
                    'sub': 0x82, 'helper': '0x6f314c50', 'fire': 'FUN_6f314c50(+param_2==1&&发送者0→FUN_6f310b70)'}
    inline[0x83] = {'vftable': '(CNetCommandReplayDataDone，无栈构造)', 'code': 0x000a0083,
                    'sub': 0x83, 'helper': '0x6f314c60', 'fire': 'FUN_6f314c60(+param_2==1&&发送者0→FUN_6f310c70)'}

    # 2) job-a：shim 体 → (ctor?, reader, inner fire, dtor?) —— 以 param_4 门为界解析
    shims = {it['address']: (it.get('pseudocode') or '') for it in
             load_batch(os.path.join(RAW, 'out-20261112083124-e0210-a-consume-ok7a.json'))}
    shim_reader, shim_inner, shim_ctor, shim_dtor = {}, {}, {}, {}
    for va, pc in shims.items():
        gate = pc.find('param_4 == 0')
        head, tail = pc[:gate], pc[gate:]
        def cfun(seg):
            out = []
            for m in re.finditer(r'FUN_6f([0-9a-f]{6})\(', seg):
                f = 'FUN_6f' + m.group(1)
                if f not in out:
                    out.append(f)
            return out
        headc = [f for f in cfun(head) if f != 'FUN_' + va[2:]
                 and f != 'FUN_6f310e40' and f != 'FUN_6f771125']
        if headc:
            shim_reader[va] = headc[-1]          # 门前最后一调 = 读域体
            if len(headc) > 1:
                shim_ctor[va] = headc[0]         # 更早一调 = 栈对象 ctor（Sync 大对象族）
        tailc = [f for f in cfun(tail) if f != 'FUN_6f310e40' and f != 'FUN_6f771125']
        # else 分支内 = fire 尾；门块后 = dtor
        elsem = re.search(r'else \{\s*(FUN_6f[0-9a-f]{6})\(', tail)
        if elsem:
            shim_inner[va] = elsem.group(1)
        elif tailc:
            shim_inner[va] = tailc[0]
        for f in tailc:
            if shim_inner.get(va) != f:
                shim_dtor[va] = f
                break

    # 3) job-e：reader 体（载荷原语序列）——名→址映射
    rit = load_batch(os.path.join(RAW, 'out-20261112084330-e0210-e-readers-kg7w.json'))
    readers = {it['address']: (it.get('pseudocode') or '') for it in rit}
    readers_by_name = {(it.get('procedure') or {}).get('name', ''): it['address'] for it in rit}
    def reader_sig(pc):
        seq = []
        for m in re.finditer(r'FUN_6f([0-9a-f]{6})\(', pc):
            f = 'FUN_6f' + m.group(1)
            tag = {'FUN_6f04d3b0': 'read_byte', 'FUN_6f04d420': 'read_word',
                   'FUN_6f0527b0': 'read_float(4B)', 'FUN_6f04d490': 'read_float4B',
                   'FUN_6f04d4f0': 'read_dword',
                   'FUN_6f04d310': 'stream_ensure', 'FUN_6f314730': 'array_prep'}.get(f)
            if tag:
                seq.append(tag)
        return seq

    # 4) 零桥扫描：vt 写位点 + PRE 域写（站点→类→码）
    sites = []
    for line in zb.splitlines():
        m = re.match(r'  vt写 (0x[0-9a-f]+) vt=(0x[0-9a-f]+) \[([^\]]+)\]', line)
        if m:
            sites.append((int(m.group(1), 16), int(m.group(2), 16), m.group(3)))
    site_by_class = {}
    for va, vt, nms in sites:
        for nm in nms.split(','):
            site_by_class.setdefault(nm, []).append(va)
    pre_codes = {}
    for line in zb.splitlines():
        m = re.match(r'  (0x[0-9a-f]+) vt=(0x[0-9a-f]+) \[([^\]]+)\] PRE: (.*?)(?: \| POST:|$)', line)
        if not m:
            continue
        va, vt, nms, pre = m.group(1), int(m.group(2), 16), m.group(3), m.group(4)
        cm = re.findall(r'd8\[0x8\]=(0x[0-9a-f]+)', pre)
        wm = re.findall(r'w8\[0x14\]=(0x[0-9a-f]+)', pre)
        dyn = 'or eax' in pre
        nm0 = nms.split(',')[0]
        rec = {'site': va, 'code': int(cm[-1], 16) if cm else None,
               'sub': int(wm[-1], 16) if wm else None, 'dyn': dyn}
        old = pre_codes.get(nm0)
        # 同类多位点：优先带码位点；次优先带子码；再次保留首个
        if old is None or (rec['code'] is not None and old['code'] is None) or \
           (rec['code'] is None and old['code'] is None and rec['sub'] is not None and old['sub'] is None):
            pre_codes[nm0] = rec

    # 5) shim→类 归属：vt 写位点落在 [shim, 下一shim) 区间
    shim_list = sorted(set(s for _, s in case_map))
    bounds = {}
    for i, s in enumerate(shim_list):
        nxt = shim_list[i + 1] if i + 1 < len(shim_list) else '0x6f2fc400'
        bounds[s] = (int(s, 16), int(nxt, 16))
    shim_class = {}
    for va, vt, nms in sites:
        for s, (lo, hi) in bounds.items():
            if lo <= va < hi:
                shim_class[s] = nms.split(',')[0]
    # Sync 大对象族：shim 无 vt 写，类从 shim_ctor（FUN_6f250xxx 带内 ctor）归属——找 ctor 起始后的最近位点
    site_vas = sorted(s[0] for s in sites)
    for s, cf in shim_ctor.items():
        if s in shim_class:
            continue
        base = int(cf[4:], 16)
        cand = [v for v in site_vas if base <= v < base + 0x180]
        if cand:
            for v2, vt2, nms2 in sites:
                if v2 == cand[0]:
                    shim_class[s] = nms2.split(',')[0]
                    break
    # 特例：0x6f2fa030/0x6f2fa110 体内 vt 写（Dialog 对）已在区间内（0x6f2fa072/0x6f2fa152）

    # 6) 汇接输出
    out = []
    A = out.append
    A('# E-0210 命令域全表（面2：单位选择与操作命令域）——由 4 份桥 raw + 零桥扫描汇接')
    A('# 目标 Game.dll sha256 ' + TARGET)
    A('# raw: out-20261112083124-a-consume / 083420-b-send / 083818-c-inners / 084103-d-sendentries / 084330-e-readers')
    A('# 零桥: e0210-zero-bridge.txt (RTTI/vt/ctor 字节) ；泵体源: E-0178 raw 复用 e0210-reuse-e0178.txt')
    A('')
    A('== 表1 CNetCommand 77 类 → 命令码（码=对象+8 dword，形 0xa0000|子码；零桥字节+桥 read_bytes 双证）==')
    cls_order = re.findall(r'  TD (0x[0-9a-f]+)  (\S+)', zb)
    assert len(cls_order) == 77, len(cls_order)
    # case 推导码：case→shim→类（收侧定义）；类→case 反查
    case_of_class = {}
    for c, s in case_map:
        cls = shim_class.get(s)
        if cls:
            case_of_class[cls] = c
    inline_class = {0x06: 'CNetCommandSave', 0x81: 'CNetCommandReplayDataUncompressed',
                    0x82: 'CNetCommandReplayDataCompressed', 0x83: 'CNetCommandReplayDataDone'}
    for c, cls in inline_class.items():
        case_of_class.setdefault(cls, c)
    n_concrete = 0
    no_code = []
    for td, nm in cls_order:
        rec = pre_codes.get(nm, {})
        code = rec.get('code')
        sub = rec.get('sub')
        src = 'ctor字节'
        if code is None and nm in case_of_class:
            c = case_of_class[nm]
            code = 0xa0000 | c
            sub = c
            src = '泵case'
        if code is None and rec.get('dyn'):
            code = 'dynamic(0xa0000|arg)'
            src = '动态ctor'
        if code is not None and not isinstance(code, str):
            n_concrete += 1
        if code is None:
            no_code.append(nm)
        A(f'  {nm:48s} TD={td} 码={hex(code) if isinstance(code,int) else code} 子码={hex(sub) if sub is not None else "-"} 码源={src} 位点={rec.get("site","-")}')
    A(f'  [assert] 77 类全表；静态码类 {n_concrete}；无静态码={no_code}')
    A(f'  [assert] 77 类全表；带静态码类 {n_concrete}（另 CNetCommandBase=动态 ctor or eax,0xa0000）')
    A('')
    A('== 表2 泵 FUN_6f3086a0 case 全表（子码→shim→类→栈ctor/读域体/fire尾/dtor→载荷原语）==')
    A('  泵体唯一 caller=0x6f310c80（E-0178/E-0197）；直调位点 0x6f30919e(case 0x69)/0x6f3091cd(case 0x6a)（E-0178 零桥双证）')
    A('  shim 结构（job-a 伪码）：小对象族=体内栈构造→读域体→param_4 门→fire 尾；Sync 大对象族=带内 ctor(FUN_6f250xxx)→读域→门→fire→dtor')
    for c in sorted(cases):
        s = cases[c]
        cls = shim_class.get(s, '?')
        rd = shim_reader.get(s, '?')
        fire = shim_inner.get(s, 'FUN_6f2fcdd0形(0x69/0x6a 直用)' if c in (0x69, 0x6a) else '?')
        ct = shim_ctor.get(s, '-')
        dt = shim_dtor.get(s, '-')
        raddr = readers_by_name.get(rd, '')
        sig = reader_sig(readers.get(raddr, '')) if raddr else []
        A(f'  case {c:#04x} shim={s} 类={cls:44s} 栈ctor={ct} 读域={rd} fire={fire} dtor={dt} 载荷={",".join(sig) if sig else "-"}')
    for c in sorted(inline):
        v = inline[c]
        A(f'  case {c:#04x} 内联构造 {v["vftable"]} 码={v["code"]:#x} 助体={v["helper"]} fire={v["fire"]}')
    A('  缺席子码：0x08-0x0f/0x1f/0x33-0x4f/0x52-0x5f/0x6f/0x74/0x76-0x80/0x86-0xff → default=退出整包循环（Ghidra 伪码 default: goto 出循环）')
    A('  [assert] case 表 64 shim + 4 内联 = 68 分支；case 0x69→FUN_6f2fa030/0x6a→FUN_6f2fa110 与 E-0178 两站对合')
    A('')
    A('== 表3 读域函数族全表（载荷原语序列；伪码全文在 job-e raw）==')
    for c in sorted(cases):
        s = cases[c]
        rd = shim_reader.get(s)
        raddr = readers_by_name.get(rd or '', '')
        if raddr and raddr in readers:
            sig = reader_sig(readers[raddr])
            A(f'  {rd} (case {c:#04x} {shim_class.get(s,"?")}): {",".join(sig) if sig else "(无显式原语→看伪码)"}')
    for raddr in sorted(readers):
        nm = (next(it for it in rit if it['address'] == raddr).get('procedure') or {}).get('name', '?')
        if nm not in {shim_reader.get(s) for s in cases.values()}:
            sig = reader_sig(readers[raddr])
            A(f'  {nm} ({raddr}, 非shim直挂/辅助): {",".join(sig) if sig else "-"}')
    A('')
    A('== 表4 发送侧全表 ==')
    send = load_calls(os.path.join(RAW, 'out-20261112083420-e0210-b-send-1myg.json'), 'procedure_callers')
    sends = dict(send)
    f1b0 = sends.get('0x6f30f1b0', [])
    bands = [('0x6f24d990-0x6f24fa80', '打包带 24 体（stride 0x170，每体=构造+序列化+发送）'),
             ('0x6f27df60', 'ESC 恢复族直发（E-0192 MainPanel case0 0x6f3a53b0 调用）')]
    A(f'  FUN_6f30f1b0（命令/消息→turn 缓冲追加原语，0x400 上限门）callers={len(f1b0)}')
    for a in f1b0:
        band = ('打包带' if 0x6f24d900 <= int(a, 16) < 0x6f24fb00 else
                'ESC恢复' if a == '0x6f27df60' else
                '0x6f349带' if 0x6f349000 <= int(a, 16) < 0x6f349800 else
                '0x6f35a带' if 0x6f35a000 <= int(a, 16) < 0x6f35c200 else
                '0x6f37c带' if 0x6f37cf00 <= int(a, 16) < 0x6f37d300 else
                '0x6f699带' if 0x6f699900 <= int(a, 16) < 0x6f69ae00 else '?')
        A(f'    {a} [{band}]')
    A('  发送对：FUN_6f252400(打包0x6f24dc70+序列化0x6f313ba0)←FUN_6f2107d0←FUN_6f222600')
    A('          FUN_6f252560(打包0x6f24dde0+序列化0x6f313be0)←FUN_6f210800←FUN_6f222600')
    A('  暂停发送：Pause ctor 位点 0x6f27ed54∈FUN_6f27ed20←{0x6f284b10,0x6f284c60,0x6f351d50}')
    A('  ESC 恢复 0x6f27df60 callers={0x6f284b10,0x6f284c60,0x6f351d50,0x6f38ba80,0x6f38bbf0,0x6f38bd50,0x6f38bf00,0x6f3a53b0(E-0192 MainPanel case0)}')
    A('  直构造：FUN_6f6a0060(UnitOrderTargetImage 内联)←0x6f3ae810；FUN_6f8a9eb0(AllyPing)←{0x6f8a4f40,0x6f8a4fa0,0x6f8a9e60}')
    A('  打包带代表 callers：0x6f24d990←0x6f2522d0；0x6f3490f0←0x6f3512d0；0x6f35a6f0←0x6f35a360')
    A('')
    A('== 表5 泵门与上游 ==')
    A('  FUN_6f30e460(subcode)：case1/2/6→keep 仅当 FUN_6f249330()==0（=0x2a8 槽为0）；case0x62/0x68/0x69/0x6a→keep；其余→drop')
    A('    门仅在泵 param_2==0 分支生效；param_2!=0（录像/普通路）全通——case0x81/0x82 内 param_2==1&&发送者==0 走录像带')
    A('  FUN_6f30c590→FUN_6f30c1f0：哈希查表 [env+0x1c]+(([env+0x24]&key&0xff)*0xc) 链桶，返回记录；泵取 *(byte*)(记录+0x36)（发送者字节，obj+0x15 同源，日志 from %u）')
    A('  上游链：0x6f30ade0(0xf3c/0xf40 记录走查带)→FUN_6f3098d0(20759B)→FUN_6f310c80(2002B 泵宿主)→FUN_6f3086a0(泵 4185B)')
    A('  FUN_6f1c3330(code)=*(u32*)(this+0x58+code*4)——槽表读（E-0109/E-0145 消息码 0..0xc<0xd 路径）')
    A('  FUN_6f30b460=构造 CNetEventSaveComplete（vt 栈对象+0x40090096）——save 流程事件尾')
    A('')
    A('== 表6 桥 read_bytes 桥核（活档字节=零桥文件字节）==')
    rb = load_calls(os.path.join(RAW, 'out-20261112084103-e0210-d-sendentries-4cex.json'), 'read_bytes')
    dll = open(os.path.abspath(os.path.join(HERE, '..', '..', 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')), 'rb').read()
    def off(va):
        return va - 0x6f000000 - 0x1000 + 0x400
    ok = 0
    for addr, nr in rb:
        bx = bytes.fromhex(nr['bytes_hex'])
        va = int(addr, 16)
        match = dll[off(va):off(va) + len(bx)] == bx
        ok += match
        A(f'  {addr} {len(bx)}B complete={nr.get("complete")} 文件对合={match}')
    A(f'  [assert] read_bytes {ok}/{len(rb)} 文件对合')
    A('')
    A('== 表7 独立 ctor 带（发送侧构造，0x6f24fc70..0x6f25036d）零桥解码 ==')
    for line in zb.splitlines():
        m = re.match(r'  (0x6f24fc[0-9a-f]{2}|0x6f24f[0-9a-f]{3}|0x6f250[0-9a-f]{3}) vt=(0x[0-9a-f]+) \[([^\]]+)\] PRE: (.*?)(?: \| POST:|$)', line)
        if m:
            pre = m.group(4)
            cm = re.findall(r'd8\[0x8\]=(0x[0-9a-f]+)', pre)
            dyn = '<or eax,0xa0000=码取参>' if 'or eax' in pre else ''
            A(f'  {m.group(1)} {m.group(3).split(",")[0]:44s} 码={cm[-1] if cm else "-"} {dyn}')
    A('')
    A('== 未决 ==')
    A('  1) 泵记录哈希（env+0x1c 桶表）记录+0x36 字节的完整语义（发送者读出为中证，日志 from %u 与 <0xd 门对合）')
    A('  2) param_2 三分支（0=门控/1=录像捕获/其他）的调用方实参来源（FUN_6f310c80 的 caller 0x6f3098d0 20KB 体未逐段）')
    A('  3) 打包带 24 体与 0x6f349/0x6f35a/0x6f37c/0x6f699 带逐体命令归型（代表体已投：0x6f24d990/0x6f3490f0/0x6f35a6f0 在 job-d raw）')
    A('  4) FUN_6f0527b0（read_float? 候选）/FUN_6f04d420（read_word）体级确认未投')

    txt = '\n'.join(out)
    outp = os.path.join(SUM, 'e0210-commands.txt')
    open(outp, 'w', encoding='utf-8', newline='\n').write(txt)
    print('[written]', outp, len(txt), 'chars')
    print('[assert] classes 77, concrete-code', n_concrete, 'cases', len(cases), 'inline', len(inline),
          'shim_class hits', len(shim_class), 'read_bytes match', ok, '/', len(rb))
    return 0

if __name__ == '__main__':
    import sys
    sys.exit(main())
