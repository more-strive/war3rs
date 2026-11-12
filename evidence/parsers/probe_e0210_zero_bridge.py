#!/usr/bin/env python
# probe_e0210_zero_bridge.py v2 (2026-11-12, E-0210 面2 单位选择与操作命令域)
# 零桥确定性扫描 Game.dll（PE 直读）v2：
#  A. RTTI TypeDescriptor 77 类（.?AVCNetCommand*）→ COL → vtable
#  B. .text 扫 vtable 写入（C7 /0 全 modrm 形态）→ 构造位点（独立 ctor + 消费体内联构造）
#  C. 每位点窗口解码：+8 命令码 imm32 / +0x14 子码 imm16 / byte 域 / far disp32 / or eax,0xa0000 动态码
#  D. E8 调用方扫描（发送对/打包带/原语族）+ 独立 ctor 带全 dump + DAT_6f950d90
# 运行：python -I probe_e0210_zero_bridge.py <Game.dll路径> <输出摘要路径>
import sys, struct, hashlib, os

def rva2off(sections, rva):
    for name, va, vsz, roff, rsz in sections:
        if va <= rva < va + max(vsz, rsz):
            d = rva - va
            if d < rsz:
                return roff + d
    return None

def off2rva(sections, off):
    for name, va, vsz, roff, rsz in sections:
        if roff <= off < roff + rsz:
            return va + (off - roff)
    return None

def c7_len(modrm, tdata, i):
    """C7 /0 指令长度（mov r/m32, imm32），返回 (reg, imm_off, total, disp8) 或 None"""
    mod = modrm >> 6
    reg = (modrm >> 3) & 7
    rm = modrm & 7
    if reg != 0:
        return None
    if mod == 0:
        if rm == 4:
            return (reg, 3, 7, None)       # C7 04 SIB imm32
        if rm == 5:
            return (reg, 6, 10, None)      # C7 05 disp32 imm32
        return (reg, 2, 6, None)           # C7 00/01/02/03/06/07 imm32
    if mod == 1:
        return (reg, 3, 7, None if rm == 4 else modrm & 7)  # C7 40+dd imm32
    if mod == 2:
        return (reg, 6, 10, None)
    return (reg, 2, 6, None)               # mod==3: C7 C0+r imm32

def main():
    dll = sys.argv[1]
    outp = sys.argv[2]
    data = open(dll, 'rb').read()
    sha = hashlib.sha256(data).hexdigest()
    TARGET = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
    assert sha == TARGET, f'target sha mismatch: {sha}'
    e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from('<H', data, coff + 6)[0]
    optsize = struct.unpack_from('<H', data, coff + 16)[0]
    opt = coff + 20
    imagebase = struct.unpack_from('<I', data, opt + 28)[0]
    sec0 = opt + optsize
    sections = []
    for i in range(nsec):
        e = sec0 + i * 40
        name = data[e:e+8].rstrip(b'\0').decode('ascii', 'replace')
        vsz, va, rsz, roff = struct.unpack_from('<IIII', data, e + 8)
        sections.append((name, va, vsz, roff, rsz))
    text = [s for s in sections if s[0] == '.text'][0]
    rdata = [s for s in sections if s[0] == '.rdata'][0]
    datasec = [s for s in sections if s[0] == '.data'][0]
    tdata = data[text[3]:text[3]+text[4]]
    rdata_all = data[rdata[3]:rdata[3]+rdata[4]] + data[datasec[3]:datasec[3]+datasec[4]]
    text_va0 = imagebase + text[1]

    lines = []
    lines.append('# E-0210 零桥扫描 v2 ' + os.path.basename(dll) + ' sha256 ' + sha)
    lines.append('# imagebase ' + hex(imagebase) + ' .text ' + hex(text[1]) + '+' + hex(text[4]))

    # A. RTTI TD
    td_list = []
    start = 0
    while True:
        i = rdata_all.find(b'.?AVCNetCommand', start)
        if i < 0:
            break
        j = rdata_all.find(b'@@', i)
        nm = rdata_all[i+4:j].decode('ascii', 'replace')
        if i < rdata[4]:
            foff = rdata[3] + i
        else:
            foff = datasec[3] + (i - rdata[4])
        td_va = imagebase + off2rva(sections, foff) - 8
        td_list.append((td_va, nm))
        start = i + 4
    assert len(td_list) == 77, f'TD {len(td_list)}'
    lines.append('[A] RTTI CNetCommand* TD = 77')
    for td, nm in sorted(td_list):
        lines.append(f'  TD {td:#x}  {nm}')

    col_hits = {}
    for td_va, nm in td_list:
        pat = struct.pack('<I', td_va)
        cols = []
        start = 0
        while True:
            k = data.find(pat, start)
            if k < 0:
                break
            rva = off2rva(sections, k)
            if rva is not None:
                sig, off, cd = struct.unpack_from('<III', data, k - 12)
                if sig == 0 and cd < 0x10000:
                    cols.append(imagebase + rva - 12)
            start = k + 1
        col_hits[nm] = cols
    vt_map = {}
    for nm, cols in col_hits.items():
        vts = []
        for col_va in cols:
            pat = struct.pack('<I', col_va)
            start = 0
            while True:
                k = data.find(pat, start)
                if k < 0:
                    break
                rva = off2rva(sections, k)
                if rva is not None:
                    vts.append(imagebase + rva + 4)
                start = k + 1
        vt_map[nm] = vts
    vt_by_va = {}
    for nm in sorted(vt_map):
        for vt in vt_map[nm]:
            vt_by_va.setdefault(vt, []).append(nm)
    n_vt = sum(1 for v in vt_map.values() if v)
    lines.append(f'[A2] COL 命中类 {len(col_hits)}，有 vtable 的类 {n_vt}/77')

    # B. vt 写入位点（全 C7 /0 形态）
    sites = []   # (site_va, vt, ti)
    i = 0
    n = len(tdata)
    while i + 2 < n:
        if tdata[i] == 0xC7:
            d = c7_len(tdata[i+1], tdata, i)
            if d:
                reg, imoff, total, disp8 = d
                if i + total <= n:
                    vt = struct.unpack_from('<I', tdata, i + imoff)[0]
                    if vt in vt_by_va:
                        sites.append((text_va0 + i, vt, i))
                    i += total
                    continue
        i += 1
    lines.append(f'[B] vt 写入位点 = {len(sites)}')
    for va, vt, ti in sites:
        lines.append(f'  vt写 {va:#x} vt={vt:#x} [{",".join(vt_by_va[vt])}]')

    # C. 位点窗口解码（边界切割：最近 c3 / cc cc 之后；窗内各 disp 取站点前最后一次写）
    lines.append('[C] 窗口域写立即数解码（dword disp8 / far disp32 / word / byte / or eax,0xa0000）')
    for va, vt, ti in sites:
        lo = max(0, ti - 0xB0)
        # 边界：站点前最近的 ret(c3) 或 cc-padding 之后
        bnd = 0
        k = ti - 1
        while k >= lo:
            if tdata[k] == 0xC3:
                bnd = k + 1
                break
            if tdata[k] == 0xCC and k > 0 and tdata[k-1] == 0xCC:
                bnd = k + 1
                break
            k -= 1
        lo = max(lo, bnd)
        hi = min(n, ti + 0x50)
        win = tdata[lo:hi]
        fields = []
        dyn = None
        j = 0
        while j < len(win):
            b = win[j]
            if b == 0xC7 and j + 2 <= len(win):
                d = c7_len(win[j+1], win, j)
                if d:
                    reg, imoff, total, disp8 = d
                    if j + total <= len(win):
                        imm = struct.unpack_from('<I', win, j + imoff)[0]
                        if (win[j+1] >> 6) == 1 and (win[j+1] & 7) != 4:
                            disp = win[j+2]
                            fields.append(('d8', disp, imm, lo + j))
                        elif (win[j+1] >> 6) == 2:
                            disp = struct.unpack_from('<I', win, j + 2)[0]
                            fields.append(('d32', disp, imm, lo + j))
                        j += total
                        continue
            if b == 0x66 and j + 4 <= len(win) and win[j+1] == 0xC7 and (win[j+2] >> 6) == 1 and ((win[j+2] >> 3) & 7) == 0:
                disp = win[j+3]
                imm = struct.unpack_from('<H', win, j + 4)[0]
                fields.append(('w8', disp, imm, lo + j))
                j += 8
                continue
            if b == 0xC6 and j + 3 <= len(win) and (win[j+1] >> 6) == 1 and ((win[j+1] >> 3) & 7) == 0 and (win[j+1] & 7) != 4:
                disp = win[j+2]
                imm = win[j+3]
                fields.append(('byte', disp, imm, lo + j))
                j += 4
                continue
            if b == 0x0D and j + 5 <= len(win):
                imm = struct.unpack_from('<I', win, j + 1)[0]
                if imm == 0x000A0000:
                    fields.append(('or eax', None, imm, lo + j))
                    dyn = lo + j
                j += 5
                continue
            j += 1
        # 各 disp 取站点(ti) 前最后一次写
        last = {}
        for k, d, v, f in fields:
            if f < ti:
                last.setdefault(k, []).append((d, v, f))
        pre = []
        for k in ('or eax', 'd8', 'd32', 'w8', 'byte'):
            for d, v, f in last.get(k, []):
                pre.append((f, k, d, v))
        pre.sort()
        post = [(f, kk, d, v) for f, kk, d, v in [(f, k, d, v) for k, d, v, f in fields] if f >= ti]
        nms = ','.join(vt_by_va[vt])
        fs = '; '.join(f'{kk}[{hex(d) if d is not None else "-"}]={v:#x}@{text_va0+f:#x}' for f, kk, d, v in pre)
        ps = '; '.join(f'{kk}[{hex(d) if d is not None else "-"}]={v:#x}' for f, kk, d, v in post)
        lines.append(f'  {va:#x} vt={vt:#x} [{nms}] PRE: {fs}' + (f' | POST: {ps}' if ps else '') +
                     (f'  <or eax,0xa0000 @{text_va0+dyn:#x}>' if dyn is not None and dyn < ti else ''))

    # D. 独立 ctor 带 dump（0x6f24fb40..0x6f24fe40）
    lines.append('[D1] 独立 ctor 带字节 dump 0x6f24fb40..0x6f24fe40')
    def off(va):
        return rva2off(sections, va - imagebase)
    o0 = off(0x6f24fb40)
    for k in range(0, 0x300, 16):
        lines.append(f'  {0x6f24fb40+k:#x}: ' + data[o0+k:o0+k+16].hex(' '))

    # E. E8 调用方扫描
    lines.append('[D2] E8 调用方扫描')
    def scan_e8(target_va):
        hits = []
        for i in range(len(tdata) - 5):
            if tdata[i] == 0xE8:
                rel = struct.unpack_from('<i', tdata, i+1)[0]
                src = text_va0 + i
                if src + 5 + rel == target_va:
                    hits.append(src)
        return hits
    for fn in (0x6f252400, 0x6f252560, 0x6f24fcf0, 0x6f24fc70, 0x6f24fcc0,
               0x6f24fd30, 0x6f24fd80, 0x6f24fdd0, 0x6f2522a0, 0x6f04dfa0,
               0x6f04e1d0, 0x6f04d3b0, 0x6f30e460, 0x6f313ba0, 0x6f313be0,
               0x6f3137f0, 0x6f313830, 0x6f310b70, 0x6f310c70, 0x6f30f560,
               0x6f30f7f0, 0x6f24d5e0, 0x6f3098d0, 0x6f310c80, 0x6f037350):
        hits = scan_e8(fn)
        lines.append(f'  call {fn:#x}: {len(hits)} 处: ' + ' '.join(hex(h) for h in hits[:48]))

    # F. DAT_6f950d90
    lines.append('[D3] 0x6f950d90 32B: ' + data[off(0x6f950d90):off(0x6f950d90)+32].hex(' '))

    out = '\n'.join(lines)
    open(outp, 'w', encoding='utf-8', newline='\n').write(out)
    print('[written]', outp, len(out), 'chars')
    print(f'[assert] TD 77/77；vt 类 {n_vt}/77；位点 {len(sites)}')
    return 0

if __name__ == '__main__':
    sys.exit(main())
