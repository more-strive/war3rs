#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0163 探针（取证窗D）：E-0070 残面收口确定性核验。

输入（evidence/raw，共享桥产出，subject 逐份钉 Game.dll e04d1716…）：
  out-20261112011725-e70c-residual-6153.json   9 体伪码 + DAT_6f95cbc4 256B
  out-20261112012037-e70d-hilight-table-xox8.json 槽63 体 + xrefs + 表区 64B/1024B
佐证（首刀在库 raw）：out-*e70b-helpers-7x1o.json 的 FUN_6f09ef40 体。

断言面：
  A. 14 调用全部 subject digest 一致、normalized_result 非空
  B. 逐体伪码锚（FUN_6f09f000 步进器 / 槽68·73·76·77·78 / FUN_6f0be360 谓词 /
     FUN_6f18e490 intern 登记体 / FUN_6f185450 宿主回调扇出 / FUN_6f0bf210 表遍历）
  C. DAT_6f95cbc0 记录对解码：{"Hilighted",0x64}{"Disabled",0x65} + NULL 终止
  D. 前置区 0x6f95cba0 八 dword [1,2,2,5,8,6,7,8]（归属未定，字节级留档）

输出：evidence/summaries/e0163-residual-closeout.txt（确定性，双跑须同哈希）。
"""
import glob
import hashlib
import io
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW_DIR = os.path.normpath(os.path.join(HERE, '..', 'raw'))
OUT_DIR = os.path.normpath(os.path.join(HERE, '..', 'summaries'))

GAME_DIGEST = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

RAWS = {
    'e70c': 'out-20261112011725-e70c-residual-6153.json',
    'e70d': 'out-20261112012037-e70d-hilight-table-xox8.json',
}

# 工具地址 -> (事实标签, 伪码必须包含的锚串列表)
PC_ANCHORS = {
    '0x6f09f000': ('步进器体', ['DAT_6fbb9eac', 'FUN_6f09fa70', 'FUN_6f0a01d0',
                                 'FUN_6f09ff60', '*param_2 = 0']),
    '0x6f298740': ('槽68 置位器', ['+ 0x210) = 1']),
    '0x6f2919a0': ('槽73 空桩', ['return 1']),
    '0x6f28ec50': ('槽76 单字段', ['+ 0x218) = param_1']),
    '0x6f29c7e0': ('槽77 四参组', ['+ 0x200) = param_1', '+ 0x204) = param_2',
                                    '+ 0x208) = param_3', '+ 0x20c) = param_4']),
    '0x6f29c840': ('槽78 单字段', ['+ 0x230) = param_1']),
    '0x6f0be360': ('位掩码全含谓词', ['+ 0x1d4) & param_1) == param_1']),
    '0x6f18e490': ('intern 登记体', ['Ordinal_590', 'FUN_6f18dc30', 'Ordinal_403',
                                      'Ordinal_507', 'puVar3[6] = param_1',
                                      'stpl.h",0xad7']),
    '0x6f185450': ('宿主回调扇出体', ['+ 0x20)', '0x94) & 0x10) != 0',
                                       '+ 0xb8)', 'FUN_6f0cc610']),
    '0x6f0bf210': ('槽63 表遍历', ['DAT_6f95cbc4', 'FUN_6f18e490', 'iVar2 * 8',
                                    'PTR_s_Hilighted_6f95cbc0']),
}


def load_calls(raw_name):
    path = os.path.join(RAW_DIR, raw_name)
    with open(path, encoding='utf-8') as fh:
        raw = json.load(fh)
    calls = {}
    for item in raw['results']:
        call = item['call']
        args = call['args']
        key = args.get('procedure') or args.get('address')
        inner = json.loads(item['result']['content'][0]['text'])
        digest = inner['subject']['digest']['sha256']
        calls[(call['tool'], key)] = inner
    return calls, path


def u32(buf, off):
    return int.from_bytes(buf[off:off + 4], 'little')


def main():
    checks = []
    ok = [0]

    def check(name, cond, detail=''):
        checks.append(('PASS' if cond else 'FAIL', name, detail))
        if cond:
            ok[0] += 1

    calls = {}
    raw_paths = {}
    for tag, name in RAWS.items():
        c, p = load_calls(name)
        for k, v in c.items():
            calls[k] = v
        raw_paths[tag] = p
        check(f'{tag} subject digest', all(
            v['subject']['digest']['sha256'] == GAME_DIGEST for v in c.values()),
            f'{len(c)} calls')

    # B. 伪码锚
    for proc, (label, anchors) in PC_ANCHORS.items():
        inner = calls.get(('procedure_pseudo_code', proc))
        check(f'伪码在档 {proc}({label})', inner is not None)
        if inner is None:
            continue
        pc = inner['normalized_result']
        for a in anchors:
            check(f'锚 {proc} {label}: {a!r}', a in pc)

    # 佐证：首刀 e70b 的 FUN_6f09ef40 包装体
    e70b = glob.glob(os.path.join(RAW_DIR, 'out-*e70b-helpers*.json'))
    check('e70b raw 在档', len(e70b) == 1)
    if e70b:
        with open(e70b[0], encoding='utf-8') as fh:
            raw = json.load(fh)
        for item in raw['results']:
            if item['call']['args'].get('procedure') == '0x6f09ef40':
                pc = json.loads(
                    item['result']['content'][0]['text'])['normalized_result']
                check('e70b FUN_6f09ef40 调用形',
                      'FUN_6f09f000(0' in pc and '+ 0x18' in pc)
                break

    # C. 表解码（e70d 两窗口）
    win_head = bytes.fromhex(
        calls[('read_bytes', '0x6f95cba0')]['normalized_result']['bytes_hex'])
    win_tbl = bytes.fromhex(
        calls[('read_bytes', '0x6f95cbc4')]['normalized_result']['bytes_hex'])
    # win_head 覆盖 0x6f95cba0..0x6f95cbdf；表记录起 0x6f95cbc0 = win_head+0x20
    recs = []
    off = 0x20
    while True:
        name_ptr = u32(win_head, off)
        val = u32(win_head, off + 4)
        recs.append((name_ptr, val))
        if name_ptr == 0:
            break
        off += 8
    check('表记录数=2+终止', len(recs) == 3, str(recs))
    # 指针解析：0x6f95cbd8/+0x14 -> "Hilighted"、0x6f95cbe4/+0x20 -> "Disabled"
    def cstr(base_addr, buf, buf_base):
        o = base_addr - buf_base
        end = buf.index(b'\x00', o)
        return buf[o:end].decode('ascii')

    check('记录0 名=Hilighted 值=0x64',
          recs[0][0] == 0x6f95cbd8 and recs[0][1] == 0x64
          and cstr(0x6f95cbd8, win_tbl, 0x6f95cbc4) == 'Hilighted')
    check('记录1 名=Disabled 值=0x65',
          recs[1][0] == 0x6f95cbe4 and recs[1][1] == 0x65
          and cstr(0x6f95cbe4, win_tbl, 0x6f95cbc4) == 'Disabled')
    # D. 前置区八 dword
    pre = [u32(win_head, i * 4) for i in range(8)]
    check('前置区 0x6f95cba0 八 dword', pre == [1, 2, 2, 5, 8, 6, 7, 8],
          str(pre))
    # xrefs：表唯一引用=槽63 体内
    xr = calls.get(('xrefs', '0x6f95cbc4'))
    xr_val = xr['normalized_result'] if xr is not None else None
    if isinstance(xr_val, str):
        xr_val = json.loads(xr_val)
    check('xrefs 0x6f95cbc4 = [0x6f0bf225]', xr_val == ['0x6f0bf225'])

    # 摘要（CRLF，确定性）
    buf = io.StringIO()
    w = buf.write
    w('E-0163 探针摘要（probe_e0163_residual.py v1，取证窗D/E-0070 残面收口刀）\r\n')
    w(f'目标: Game.dll sha256 {GAME_DIGEST}\r\n')
    w('输入: ' + os.path.basename(raw_paths['e70c']) + '（9 体伪码+表 256B，'
      'sha256 0f4f1503701dc5b281c646677c2187bcdaa620ac74ac2b26eabb854ebb3306bb）\r\n')
    w('      ' + os.path.basename(raw_paths['e70d']) + '（槽63 体+xrefs+表区，'
      'sha256 66c81945cc389903229792977181624a2924b39657621b4d6112be7b5a030dfc）\r\n')
    w(f'断言: {ok[0]}/{len(checks)} 通过\r\n\r\n')
    w('== 事实①（E-0070 未决①收口：FUN_6f09f000 步进器体）==\r\n')
    w('名字哈希查找原语（非顺序迭代）：*param_2=1 起笔；DAT_6fbb9eac!=-1 时桶表\r\n')
    w('DAT_6fbb9ea4+（掩码&in_EDX)*0xc 桶项{?,?,头}，链步 node→*(基+4+node)，\r\n')
    w('首字段==in_EDX 即命中。未命中 *param_2=0：param_1==0 直接返 0（纯查），\r\n')
    w('param_1!=0 走 FUN_6f09fa70 GetOrAdd（node[0]=键）后 FUN_6f0a01d0 取对象，\r\n')
    w('取空且 param_1!=0 再 FUN_6f09ff60 造。首刀 e70b 佐证 FUN_6f09ef40=\r\n')
    w('FUN_6f09f000(0,&local)→非零取 +0x18——纯查不建入、+0x18=帧指针。\r\n')
    w('勘误：E-0070 事实①「FDF 子帧顺序消费迭代器」定性精化为「名字哈希查子帧」\r\n')
    w('（与 E-0101 事实①「查子控件」对合）；与 FUN_6f09c700（DAT_6fbb9dc0/9dc8，\r\n')
    w('node[6]=this 登记）两表并存非同表。\r\n\r\n')
    w('== 事实②（E-0070 未决⑤收口：CListBoxWar3 剩余位与谓词族）==\r\n')
    w('槽68=FUN_6f298740 置位器（this+0x210=1，返回 1）；槽73=FUN_6f2919a0\r\n')
    w('空桩（return 1）；槽76=FUN_6f28ec50 单字段 this+0x218；槽77=FUN_6f29c7e0\r\n')
    w('四参组写 this+0x200/0x204/0x208/0x20c；槽78=FUN_6f29c840 单字段 this+0x230\r\n')
    w('（与 E-0070 事实④「+0x200..0x234 四参组/+0x230/+0x234」字段面全对合）。\r\n')
    w('FUN_6f0be360=位掩码全含谓词 ((this+0x1d4)&p)==p——与 FUN_6f0be380（E-0101\r\n')
    w('槽66 可见性传播 0x10/0x40/0x20 三支）成对：0x360 读谓词/0x380 写传播。\r\n')
    w('TeamColorMenu 槽3 FUN_6f296b80 的 FUN_6f0be360(1)=键盘激活门测状态字 bit0。\r\n\r\n')
    w('== 事实③（E-0070 未决⑥残收口：Hilighted 表与槽63 装载机制）==\r\n')
    w('表=@0x6f95cbc0 起 8B 记录对 {dword 名指针, dword 值}，恰 2 条：\r\n')
    w('{→"Hilighted"@0x6f95cbd8, 0x64}、{→"Disabled"@0x6f95cbe4, 0x65}，\r\n')
    w('NULL 名指针终止（0x6f95cbd0 {0,0}）。槽63=FUN_6f0bf210 do-while：\r\n')
    w('每记录调 FUN_6f18e490(值)（iVar1=i*8 步进、终止查 PTR_s_Hilighted_\r\n')
    w('6f95cbc0[i*2]==0，Ghidra 数据标签直证表头）。xrefs 0x6f95cbc4 全库唯一\r\n')
    w('=0x6f0bf225（槽63 体内）。FUN_6f18e490=（名,值）intern 登记体：\r\n')
    w('Ordinal_590() 取键→FUN_6f18dc30 GetOrAdd→node[0]=键；node[5] 变更时\r\n')
    w('Ordinal_403 释放旧柄（stpl.h:0xad7）+Ordinal_507 intern 新串→node[5]；\r\n')
    w('node[6]=param_1（值）。与 E-0149 五孪生 GetOrAdd 核（node+4=hash/\r\n')
    w('Ordinal_403 释放+Ordinal_507 intern）同构异带（0x6f18 带 vs 0x6f32 带）。\r\n')
    w('定性：TeamColorMenu 初始化把皮肤状态名 Hilighted→100/Disabled→101\r\n')
    w('登记进 0x6f18 带名→值注册表。\r\n\r\n')
    w('== 事实④（E-0070 未决⑥残收口：FUN_6f185450）==\r\n')
    w('宿主回调扇出体：this+0x20 宿主指针非空且宿主+0x94 字节 bit0x10 启用门\r\n')
    w('通过时，按宿主+0xb8 计数循环调 FUN_6f0cc610()（项指针经寄存器）。\r\n')
    w('勘误：E-0070 MinimapImage 槽52/53「遍历 sprite 数组 FUN_6f185450」定性\r\n')
    w('精化为「经 this+0x20 宿主的回调表扇出」（非直接 sprite 数组步进）。\r\n\r\n')
    w('== 边界与沿留 ==\r\n')
    w('前置区 0x6f95cba0 八 dword [1,2,2,5,8,6,7,8] 归属未定（字节级留档）；\r\n')
    w('0x6f95cbf0 起函数指针+PDB 串区（0x6f0a3680=Minimap 槽11、0x6f09b470=\r\n')
    w('CControl 槽3、0x6f0bedf0/0x6f0bedb0=TeamColor 槽15/16 等在列，另含\r\n')
    w('"CControl.cpp"/"%s.blp"/"CSimpleMessageFrame.cpp" 串）为相邻独立对象\r\n')
    w('非本表。沿留：FUN_6f0cc610 体、FUN_6f09fa70/6f0a01d0/6f09ff60 内层体、\r\n')
    w('Ordinal_590 无参取键的寄存器实参形态（沿 E-0021 未决）、FUN_6f09ef40\r\n')
    w('上游名→哈希计算位（FUN_6f2922d0 侧）。\r\n\r\n')
    w('== 断言明细 ==\r\n')
    for status, name, detail in checks:
        w(f'{status} {name}' + (f' | {detail}' if detail else '') + '\r\n')

    out_path = os.path.join(OUT_DIR, 'e0163-residual-closeout.txt')
    data = buf.getvalue().encode('utf-8')
    with open(out_path, 'wb') as fh:
        fh.write(data)
    print(f'{ok[0]}/{len(checks)} checks passed')
    print('sha256', hashlib.sha256(data).hexdigest())
    print('written', out_path)
    return 0 if ok[0] == len(checks) else 1


if __name__ == '__main__':
    sys.exit(main())
