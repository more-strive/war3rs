# -*- coding: utf-8 -*-
# probe_e0220_italic_writer.py v2 (2026-11-13 P0 限跑班·线二)
# 目标：Game.dll .text 全量解码「+0x70 位移（disp8/disp32）× 组操作/移动指令」写站，
#   列出对 +0x70 的全部 imm 形 AND/OR/XOR/MOV 修改器，专查 0x80。
# 背景：E-0215④ 斜体 0x80 写方单点沿留。库内已证：
#   FUN_6f0da630 +0x70 = param_10 整字写（值域经 FUN_6f17e9c0 = {1,2,4,8,0x10,0x200,0x400,0x800,0x1000}，无 0x80）
#   FUN_6f0cea80 +0x70 |= 1（即时刻终化包装，伪码在库）
# v2 修正 v1 modrm 解码错误（v1 误把 modrm 位置当 disp 检查，导致零命中伪象）。
# 零桥：直接读本地 Game.dll（sha256 必须等于 EVIDENCE 基准），无运行期动作。
# 输出：evidence/summaries/e0220-italic-writer.txt（无时间戳，双跑同哈希）。
import hashlib, struct, sys, os

DLL = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll'))
SHA_EXPECT = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
REG = {0: 'eax', 1: 'ecx', 2: 'edx', 3: 'ebx', 5: 'ebp', 6: 'esi', 7: 'edi'}
GROUP1 = {0: 'add', 1: 'or', 2: 'adc', 3: 'sbb', 4: 'and', 5: 'xor', 6: 'cmp', 7: 'cmp'}

def load():
    data = open(DLL, 'rb').read()
    sha = hashlib.sha256(data).hexdigest()
    assert sha == SHA_EXPECT, 'Game.dll hash mismatch: %s' % sha
    e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, e_lfanew+6)[0]
    opt_size = struct.unpack_from('<H', data, e_lfanew+20)[0]
    opt = e_lfanew + 24
    image_base = struct.unpack_from('<I', data, opt+28)[0]
    secs = []
    for i in range(nsec):
        off = opt + opt_size + i*40
        name = data[off:off+8].rstrip(b'\0').decode('ascii', 'replace')
        vsize, va, rsize, rda = struct.unpack_from('<IIII', data, off+8)
        chars = struct.unpack_from('<I', data, off+36)[0]
        secs.append((name, va, vsize, rda, rsize, chars))
    return data, image_base, secs, sha

def main():
    data, base, secs, sha = load()
    text = [s for s in secs if s[5] & 0x20000000]
    out = []
    out.append('# e0220 italic 0x80 writer scan v2 — Game.dll .text +0x70 写站全解码（GROUP1/C6/C7）')
    out.append('subject: Game.dll sha256=%s' % sha)
    out.append('image_base=0x%08x' % base)
    out.append('')

    def va_of(off):
        for name, va, vsize, rda, rsize, ch in secs:
            if rda <= off < rda + rsize:
                return base + va + (off - rda), name
        return None, None

    stations = []  # (va, sec, text)
    for name, va, vsize, rda, rsize, ch in text:
        blob = data[rda:rda+rsize]
        n = len(blob)
        i = 0
        while i < n-2:
            op = blob[i]
            if op in (0x80, 0x82, 0x83, 0xc6, 0xc7, 0x81, 0xf7, 0xf6):
                m = blob[i+1]
                mod, regf, rm = (m >> 6), (m >> 3) & 7, m & 7
                if mod == 1 and rm != 4 and blob[i+2] == 0x70:
                    disp = 0x70
                    if op in (0x80, 0x82):
                        imm = blob[i+3]
                        mn = GROUP1[regf] if op != 0x82 else GROUP1[regf]
                        stations.append((va_of(rda+i), '%s byte [%s+0x70], 0x%02x' % (mn, REG.get(rm), imm)))
                    elif op == 0x83:
                        imm = blob[i+3]
                        stations.append((va_of(rda+i), '%s dword [%s+0x70], 0x%02x (se)' % (GROUP1[regf], REG.get(rm), imm)))
                    elif op == 0x81:
                        imm = struct.unpack_from('<I', blob, i+3)[0]
                        stations.append((va_of(rda+i), '%s dword [%s+0x70], 0x%08x' % (GROUP1[regf], REG.get(rm), imm)))
                    elif op == 0xc6:
                        imm = blob[i+3]
                        stations.append((va_of(rda+i), 'mov byte [%s+0x70], 0x%02x' % (REG.get(rm), imm)))
                    elif op == 0xc7:
                        imm = struct.unpack_from('<I', blob, i+3)[0]
                        stations.append((va_of(rda+i), 'mov dword [%s+0x70], 0x%08x' % (REG.get(rm), imm)))
                    i += 4
                    continue
                elif mod == 2 and rm != 4:
                    disp = struct.unpack_from('<I', blob, i+3)[0]
                    if disp == 0x70:
                        if op in (0x80, 0x82):
                            stations.append((va_of(rda+i), '%s byte [%s+0x70] (disp32), 0x%02x' % (GROUP1[regf], REG.get(rm), blob[i+7])))
                        elif op == 0xc6:
                            stations.append((va_of(rda+i), 'mov byte [%s+0x70] (disp32), 0x%02x' % (REG.get(rm), blob[i+7])))
                        elif op == 0x83:
                            stations.append((va_of(rda+i), '%s dword [%s+0x70] (disp32), 0x%02x (se)' % (GROUP1[regf], REG.get(rm), blob[i+7])))
                        elif op == 0xc7:
                            stations.append((va_of(rda+i), 'mov dword [%s+0x70] (disp32), 0x%08x' % (REG.get(rm), struct.unpack_from('<I', blob, i+7)[0])))
                        elif op == 0x81:
                            stations.append((va_of(rda+i), '%s dword [%s+0x70] (disp32), 0x%08x' % (GROUP1[regf], REG.get(rm), struct.unpack_from('<I', blob, i+7)[0])))
                    i += 3 + (4 if mod == 2 else 1) + (1 if op in (0x80,0x82,0x83,0xc6) else (4 if op in (0x81,0xc7) else 0))
                    continue
            i += 1

    out.append('## +0x70 全部 imm 形写站：%d 处' % len(stations))
    for (va, sec), t in stations:
        out.append('  VA 0x%08x (%s): %s' % (va, sec, t))

    out.append('')
    out.append('## 0x80 立即数写站子集：')
    sub = [t for (va, sec), t in stations if '0x80' in t.split(', ')[-1].split(' ')[0]]
    for t in sub:
        out.append('  ' + t)
    if not sub:
        out.append('  （零命中）')

    # 哨兵锚：FUN_6f0cea80 应含 |=1 站（库内伪码对账）；FUN_6f0da630 应含整字写（寄存器形，不在此表）
    out.append('')
    out.append('## 哨兵锚对账')
    for (va, sec), t in stations:
        if va == 0x6f0cea8a:
            out.append('  0x6f0cea8a 应为 FUN_6f0cea80 |=1 站: %s' % t)
        if va == 0x6f0d6650 or (va and 0x6f0d6600 <= va <= 0x6f0d6700):
            out.append('  0x6f0d6xxx 站: 0x%08x %s' % (va, t))

    # 扫描 B：寄存器形写（mov r/m32,reg / mov r/m8,reg8 → [reg+0x70]）限字体/渲染两带
    out.append('')
    out.append('## 扫描 B：寄存器形 mov 写站（89/88 /r，mod=1 disp8=0x70）限带 [0x6f0c0000,0x6f0e4000)+[0x6f17e000,0x6f180000)')
    regw = []
    for name, va, vsize, rda, rsize, ch in text:
        lo, hi = va, va + vsize
        blob = data[rda:rda+rsize]
        for i in range(len(blob)-2):
            op = blob[i]
            if op in (0x89, 0x88):
                m = blob[i+1]
                if (m >> 6) == 1 and (m & 7) != 4 and blob[i+2] == 0x70:
                    site = base + va + i
                    if (0x6f0c0000 <= site < 0x6f0e4000) or (0x6f17e000 <= site < 0x6f180000):
                        src = '%s' % (REG.get((m >> 3) & 7) if op == 0x89 else '8b:%s' % REG.get((m >> 3) & 7, '?'))
                        regw.append((site, 'mov%s [%s+0x70], %s' % ('' if op == 0x89 else ' byte', REG.get(m & 7), src)))
    for va, t in regw:
        out.append('  VA 0x%08x: %s' % (va, t))
    out.append('  计 %d 站' % len(regw))

    # 扫描 C：abs32 数据引用（vtable/函数表槽）→ cf310/da630/cea80/d6650/aa2d0
    out.append('')
    out.append('## 扫描 C：abs32 指针槽（.rdata+.data+.text）指向目标函数')
    ptr_targets = [0x6f0cf310, 0x6f0da630, 0x6f0cea80, 0x6f0d6650, 0x6f0aa2d0, 0x6f17f6e0]
    packs = struct.pack('<I', 0)  # placeholder
    for tgt in ptr_targets:
        needle = struct.pack('<I', tgt)
        found = []
        for name, va, vsize, rda, rsize, ch in secs:
            blob = data[rda:rda+rsize]
            start = 0
            while True:
                j = blob.find(needle, start)
                if j < 0:
                    break
                if j % 4 == 0:
                    found.append(base + va + j)
                start = j + 1
        out.append('  0x%08x: %s' % (tgt, ' '.join('0x%08x' % x for x in found) if found else '（零数据槽）'))

    # 扫描 D：rel32（E8 call/E9 jmp）目标普查 → 斜体链六函数
    out.append('')
    out.append('## 扫描 D：rel32 E8/E9 目标普查')
    rel_targets = [0x6f0cf310, 0x6f0da630, 0x6f0cea80, 0x6f0d6650, 0x6f0cece0, 0x6f17f6e0, 0x6f17e9c0]
    for tgt in rel_targets:
        found = []
        for name, va, vsize, rda, rsize, ch in text:
            blob = data[rda:rda+rsize]
            for i in range(len(blob)-4):
                if blob[i] in (0xe8, 0xe9):
                    rel = struct.unpack_from('<i', blob, i+1)[0]
                    if base + va + i + 5 + rel == tgt:
                        found.append((base + va + i, 'call' if blob[i] == 0xe8 else 'jmp'))
        out.append('  0x%08x: %s' % (tgt, ' '.join('0x%08x(%s)' % f for f in found) if found else '（零 rel32 引用）'))

    txt = '\n'.join(out) + '\n'
    sys.stdout.write(txt[:4000])
    dst = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', 'summaries', 'e0220-italic-writer.txt'))
    with open(dst, 'w', encoding='utf-8', newline='\n') as f:
        f.write(txt)
    print('... SUMMARY_SHA256=' + hashlib.sha256(txt.encode('utf-8')).hexdigest())

if __name__ == '__main__':
    main()
