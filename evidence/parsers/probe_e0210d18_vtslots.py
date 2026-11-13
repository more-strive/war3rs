#!/usr/bin/env python
# probe_e0210d18_vtslots.py v1 (2026-11-13, E-0210 刀18 发送侧六带逐体归型·零桥静态证据)
# 零桥确定性扫描 Game.dll（PE 直读，与 probe_e0210_zero_bridge.py 同源技术）：
#  A. RTTI TD 77 类 → COL → vtable（复用零桥技术），dump 每类 vt 槽内容
#  B. 表4 六带 67 发送体 → vt 槽落位（体 VA ∈ 类 vt 槽 = pack shim 指向证据）
#  C. 每发送体窗内 E8 调用目标分解（模板原语 vs 家族序列化助手）
#  D. 每发送体全 .text E8 调用方扫描 + 调用点窗解码（码 imm32 0xa0000|xx / vt 写 / or eax,0xa0000）
# 运行：python -I probe_e0210d18_vtslots.py <Game.dll路径> <输出摘要路径>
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
    mod = modrm >> 6
    reg = (modrm >> 3) & 7
    rm = modrm & 7
    if reg != 0:
        return None
    if mod == 0:
        if rm == 4:
            return (reg, 3, 7, None)
        if rm == 5:
            return (reg, 6, 10, None)
        return (reg, 2, 6, None)
    if mod == 1:
        return (reg, 3, 7, None if rm == 4 else modrm & 7)
    if mod == 2:
        return (reg, 6, 10, None)
    return (reg, 2, 6, None)

# 表4 六带 67 发送体（evidence/summaries/e0210-commands.txt 表4 权威清单，逐行转录）
SEND_BODIES = [
    0x6f24d990, 0x6f24db00, 0x6f24dc70, 0x6f24dde0, 0x6f24df50, 0x6f24e0c0,
    0x6f24e230, 0x6f24e3a0, 0x6f24e510, 0x6f24e680, 0x6f24e7f0, 0x6f24e960,
    0x6f24ead0, 0x6f24ec40, 0x6f24edb0, 0x6f24ef10, 0x6f24f080, 0x6f24f1f0,
    0x6f24f360, 0x6f24f4d0, 0x6f24f630, 0x6f24f7a0, 0x6f24f910, 0x6f24fa80,
    0x6f27df60,
    0x6f3490f0, 0x6f349260, 0x6f3493d0, 0x6f349540, 0x6f3496b0,
    0x6f35a6f0, 0x6f35a860, 0x6f35a9d0, 0x6f35ab40, 0x6f35acb0, 0x6f35ae20,
    0x6f35af90, 0x6f35b100, 0x6f35b270, 0x6f35b3e0, 0x6f35b550, 0x6f35b6c0,
    0x6f35b830, 0x6f35b9a0, 0x6f35bb10, 0x6f35bc80, 0x6f35bdf0, 0x6f35bf60,
    0x6f35c0d0,
    0x6f37cf50, 0x6f37d0c0, 0x6f37d230,
    0x6f699950, 0x6f699ac0, 0x6f699c30, 0x6f699da0, 0x6f699f10, 0x6f69a080,
    0x6f69a1f0, 0x6f69a360, 0x6f69a4d0, 0x6f69a640, 0x6f69a7b0, 0x6f69a920,
    0x6f69aa90, 0x6f69ac00, 0x6f69ad70,
]
assert len(SEND_BODIES) == 67

# 发送体模板已知原语（job-d 代表体伪码转录）：体窗内非原语 E8=家族序列化助手候选
TEMPLATE_PRIMS = {
    0x6f2522a0,  # CDataStore 构造
    0x6f2521a0,  # DataStore flush
    0x6f04dfa0,  # write byte（子码字节）
    0x6f04de90,  # DataStore 清理
    0x6f30f1b0,  # 发送原语
    0x6f771125,  # SEH/cookie 尾
}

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
    text_va0 = imagebase + text[1]
    text_va1 = text_va0 + text[4]

    def in_text(va):
        return text_va0 <= va < text_va1

    lines = []
    lines.append('# E-0210 刀18 发送带零桥扫描 ' + os.path.basename(dll) + ' sha256 ' + sha)
    lines.append('# imagebase ' + hex(imagebase) + ' .text ' + hex(text[1]) + '+' + hex(text[4]))
    lines.append('# 技术=probe_e0210_zero_bridge.py 同源（RTTI TD→COL→vt）；证据面=vt 槽指向/E8 分解/调用点构造窗')

    # A. RTTI TD → COL → vt（零桥同源）
    td_list = []
    rdata_all = data[rdata[3]:rdata[3]+rdata[4]] + data[datasec[3]:datasec[3]+datasec[4]]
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

    # A-dump. 每类 vt 槽内容（首槽起，非 .text 停）
    vt_slots = {}   # nm -> [(slot_idx, fn_va)]
    slot_owner = {} # fn_va -> [(nm, vt, slot_idx)]
    for nm in sorted(vt_map):
        for vt in sorted(vt_map[nm]):
            fo = rva2off(sections, vt - imagebase)
            if fo is None:
                continue
            slots = []
            for idx in range(32):
                v = struct.unpack_from('<I', data, fo + idx * 4)[0]
                if not in_text(v):
                    break
                slots.append((idx, v))
                slot_owner.setdefault(v, []).append((nm, vt, idx))
            vt_slots.setdefault(nm, []).append((vt, slots))
    lines.append(f'[A] TD 77/77；vt 槽 dump：')
    for nm in sorted(vt_slots):
        for vt, slots in vt_slots[nm]:
            ss = ' '.join(f'{i}:{v:#x}' for i, v in slots)
            lines.append(f'  {nm} vt={vt:#x} slots[{len(slots)}]= {ss}')

    # B. 67 发送体 → vt 槽落位
    body_set = set(SEND_BODIES)
    lines.append('[B] 67 发送体 vt 槽落位（体 VA ∈ 类 vt 槽 = pack shim 指向证据）')
    n_vt_hit = 0
    for b in SEND_BODIES:
        owners = slot_owner.get(b, [])
        if owners:
            n_vt_hit += 1
        os_ = '; '.join(f'{nm}@vt{vt:#x}槽{i}' for nm, vt, i in owners) if owners else '（无 vt 槽落位）'
        lines.append(f'  体 {b:#x}: {os_}')
    lines.append(f'[B2] vt 落位体数 = {n_vt_hit}/67')

    # C. 每体窗内 E8 分解（窗=[体, 体+0x170)；末体到 ret 边界）
    lines.append('[C] 每发送体窗内 E8 调用目标分解（非模板原语 = 家族序列化助手候选）')
    serializers = {}   # body -> serializer va
    sorted_bodies = sorted(SEND_BODIES)
    for bi, b in enumerate(sorted_bodies):
        fo = rva2off(sections, b - imagebase)
        # 窗界：下一体起点或 0x170
        nxt = sorted_bodies[bi + 1] if bi + 1 < len(sorted_bodies) else b + 0x170
        wlen = min(0x170, nxt - b)
        # ret 边界收缩：窗内最近一次连续 cc 对前切
        win = data[fo:fo+wlen]
        calls = []
        j = 0
        while j + 5 <= len(win):
            if win[j] == 0xE8:
                rel = struct.unpack_from('<i', win, j+1)[0]
                tgt = b + j + 5 + rel
                calls.append((b + j, tgt))
            j += 1
        unk = [(s, t) for s, t in calls if t not in TEMPLATE_PRIMS]
        ser = None
        # 序列化助手=窗中部唯一非模板 E8（模板中 FUN_6f313xxx/6f314xxx 族首个）
        for s, t in unk:
            if 0x6f300000 <= t < 0x6f330000:
                ser = t
                break
        if ser is not None:
            serializers[b] = ser
        cs = ' '.join(f'{s:#x}->{t:#x}' for s, t in calls)
        lines.append(f'  体 {b:#x}: E8[{len(calls)}] {cs}' + (f'  <序列化助手={ser:#x}>' if ser else '  <无中部序列化E8>'))
    lines.append(f'[C2] 序列化助手解析体数 = {len(serializers)}/67')
    ser_vals = sorted(set(serializers.values()))
    lines.append(f'[C3] 去重序列化助手 {len(ser_vals)} 个: ' + ' '.join(hex(v) for v in ser_vals))
    lines.append('[C4] 序列化助手 vt 槽落位（助手 VA ∈ 类 vt 槽?）')
    ser_vt_hit = 0
    for v in ser_vals:
        owners = slot_owner.get(v, [])
        if owners:
            ser_vt_hit += 1
        os_ = '; '.join(f'{nm}@vt{vt:#x}槽{i}' for nm, vt, i in owners) if owners else '（无 vt 槽落位）'
        lines.append(f'  助手 {v:#x}: {os_}')
    lines.append(f'[C5] 助手 vt 落位数 = {ser_vt_hit}/{len(ser_vals)}')

    # D. 每体全 .text E8 调用方扫描 + 调用点所在调用方体界定 + 体域构造解码
    lines.append('[D] 发送体 E8 调用方：调用点回退最近 ret/cc对=调用方体起点；体起点..调用点窗内收集 vt 写（归类）+码 imm32(0xa0000|xx, disp8=8)+or eax,0xa0000')
    def scan_e8(target_va):
        hits = []
        for i in range(len(tdata) - 5):
            if tdata[i] == 0xE8:
                rel = struct.unpack_from('<i', tdata, i+1)[0]
                src = text_va0 + i
                if src + 5 + rel == target_va:
                    hits.append(src)
        return hits

    def scan_e9(target_va):
        """E9 jmp rel32（尾调边）"""
        hits = []
        for i in range(len(tdata) - 5):
            if tdata[i] == 0xE9:
                rel = struct.unpack_from('<i', tdata, i+1)[0]
                src = text_va0 + i
                if src + 5 + rel == target_va:
                    hits.append(src)
        return hits

    def callers_all(va):
        return scan_e8(va) + scan_e9(va)

    vt_by_va = {}
    for nm in sorted(vt_map):
        for vt in vt_map[nm]:
            vt_by_va.setdefault(vt, []).append(nm)

    def decode_window(win, base_va):
        found = []
        j = 0
        while j < len(win):
            c = win[j]
            if c == 0xC7 and j + 2 <= len(win):
                d = c7_len(win[j+1], win, j)
                if d:
                    reg, imoff, total, disp8 = d
                    if j + total <= len(win):
                        imm = struct.unpack_from('<I', win, j + imoff)[0]
                        if (imm & 0xffff0000) == 0x000a0000 and (imm & 0xffff) != 0:
                            found.append((base_va + j + imoff, f'码imm32=0x{imm:08x}'))
                        if imm in vt_by_va:
                            found.append((base_va + j + imoff, f'vt写={",".join(vt_by_va[imm])}'))
                        j += total
                        continue
            if c == 0x68 and j + 5 <= len(win):
                # push imm32（thiscall 栈参：vftable 首参构造形态）
                imm = struct.unpack_from('<I', win, j + 1)[0]
                if imm in vt_by_va:
                    found.append((base_va + j, f'vt推栈={",".join(vt_by_va[imm])}'))
                j += 5
                continue
            if c == 0x66 and j + 8 <= len(win) and win[j+1] == 0xC7 and (win[j+2] >> 6) == 1 and ((win[j+2] >> 3) & 7) == 0 and (win[j+2] & 7) != 4:
                # 66 C7 /0 disp8, imm16：栈对象子码域写（+0x14）
                disp = win[j+3]
                imm = struct.unpack_from('<H', win, j + 4)[0]
                if imm <= 0xff:
                    found.append((base_va + j, f'子码imm16[{disp:#x}]=0x{imm:02x}'))
                j += 8
                continue
            if c == 0x0D and j + 5 <= len(win):
                imm = struct.unpack_from('<I', win, j + 1)[0]
                if imm == 0x000A0000:
                    found.append((base_va + j, 'or eax,0xa0000(动态)'))
                j += 5
                continue
            j += 1
        return found

    for b in SEND_BODIES:
        hits = scan_e8(b)
        det = []
        for h in hits:
            hi = h - text_va0
            # 回退最近 ret(c3) 或连续 cc 对：调用方体起点（最多 0x2000）
            lo = 0
            k = hi - 1
            while k >= 0 and k >= hi - 0x2000:
                if tdata[k] == 0xC3:
                    lo = k + 1
                    break
                if tdata[k] == 0xCC and k > 0 and tdata[k-1] == 0xCC:
                    lo = k + 1
                    break
                k -= 1
            body_va = text_va0 + lo
            found = decode_window(tdata[lo:hi], text_va0 + lo)
            fs = ' '.join(f'{f}@{va:#x}' for va, f in found) if found else '调用方域无构造写'
            det.append(f'{h:#x}(体起{body_va:#x}: {fs})')
        lines.append(f'  体 {b:#x}: callers[{len(hits)}] ' + ('; '.join(det) if det else '（无直接 E8 调用方）'))

    # D2. 数据段/.rdata 函数指针表扫描：体 VA 作为裸 dword 出现位置（间接引用证据）
    lines.append('[D2] 体 VA 裸 dword 数据引用（.data/.rdata 函数指针表；含间接调用面）')
    rdata_span = data[rdata[3]:rdata[3]+rdata[4]]
    ddata_span = data[datasec[3]:datasec[3]+datasec[4]]
    for b in SEND_BODIES:
        pat = struct.pack('<I', b)
        hits = []
        start = 0
        while True:
            k = rdata_span.find(pat, start)
            if k < 0:
                break
            hits.append(('.rdata', imagebase + rdata[1] + k))
            start = k + 1
        start = 0
        while True:
            k = ddata_span.find(pat, start)
            if k < 0:
                break
            hits.append(('.data', imagebase + datasec[1] + k))
            start = k + 1
        hs = ' '.join(f'{s}@{va:#x}' for s, va in hits) if hits else '（无数据引用）'
        lines.append(f'  体 {b:#x}: {hs}')

    # D3. 二级调用方走查：一级调用方体无构造时，上溯其 E8 调用方+构造窗（≤3 层）
    lines.append('[D3] 二级调用方走查（一级无构造的调用方体 → 其 E8 调用方+体域构造解码；只列带构造或带上游的层）')
    def body_start(site_idx):
        k = site_idx - 1
        while k >= 0 and k >= site_idx - 0x2000:
            if tdata[k] == 0xC3:
                return k + 1
            if tdata[k] == 0xCC and k > 0 and tdata[k-1] == 0xCC:
                return k + 1
            k -= 1
        return 0
    def callers_of(va):
        return scan_e8(va)
    def construction_in(lo, hi):
        return decode_window(tdata[lo:hi], text_va0 + lo)
    walked = set()
    for b in SEND_BODIES:
        for h in scan_e8(b):
            hi = h - text_va0
            lo = body_start(hi)
            found = construction_in(lo, hi)
            if found:
                continue
            cb = text_va0 + lo
            if cb in walked:
                continue
            walked.add(cb)
            ups = []
            for h2 in callers_of(cb)[:6]:
                hi2 = h2 - text_va0
                lo2 = body_start(hi2)
                f2 = construction_in(lo2, hi2)
                ups.append(f'{h2:#x}(体起{text_va0+lo2:#x}: ' +
                           (' '.join(f'{f}@{va:#x}' for va, f in f2) if f2 else '无构造') + ')')
            lines.append(f'  调用方 {cb:#x} (体 {b:#x} 上游): ' + ('; '.join(ups) if ups else '（无 E8 调用方）'))

    # D4. 逆向 BFS 构造归型：体→上游调用方体（≤4 层），逐体域检测构造证据
    #     （vt 写=类 / 码 imm32 disp8=8 / or eax 动态 / E8→已知家族 ctor 入口）
    lines.append('[D4] 逆向 BFS 构造归型（每体上游 4 层；证据=vt写→类 / 码imm32 / E8→家族ctor入口）')
    # vt 写位点全扫（C7 /0 全 modrm 形态；零桥同源）
    sites = []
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
    # ctor 入口表：vt 写位点边界回退→ctor 入口（仅发送侧两带：0x6f24f000..0x6f251000 独立带 + 0x6f300000..0x6f301000 动态带）
    ctor_of_entry = {}
    site_cls = {}
    for va, vt, ti in sites:
        for nm in vt_by_va.get(vt, []):
            site_cls[va] = nm
    for site_va, nm in site_cls.items():
        ti = site_va - text_va0
        if not (0x6f24f000 <= site_va < 0x6f251000 or 0x6f300000 <= site_va < 0x6f301000):
            continue
        k = ti - 1
        while k >= 0 and ti - k < 0x100:
            if tdata[k] == 0xC3:
                break
            if tdata[k] == 0xCC and k > 0 and tdata[k-1] == 0xCC:
                break
            k -= 1
        entry = text_va0 + k + 1
        if entry not in ctor_of_entry:
            ctor_of_entry[entry] = nm
    lines.append(f'  [D4.0] 发送侧 ctor 入口表 {len(ctor_of_entry)} 项: ' +
                 ' '.join(f'{e:#x}={n}' for e, n in sorted(ctor_of_entry.items())))

    def body_end(si):
        k = si
        while k < len(tdata) - 1 and k < si + 0x2000:
            if tdata[k] == 0xCC and tdata[k+1] == 0xCC:
                return k
            k += 1
        return min(si + 0x800, len(tdata))

    def con_evidence(lo, hi):
        """体域构造证据：[(site, 类/码/动态)]"""
        out = []
        j = lo
        while j < hi:
            c = tdata[j]
            if c == 0xE8 and j + 5 <= hi:
                rel = struct.unpack_from('<i', tdata, j+1)[0]
                tgt = text_va0 + j + 5 + rel
                if tgt in ctor_of_entry:
                    out.append((text_va0 + j, f'ctor调={ctor_of_entry[tgt]}'))
                j += 5
                continue
            j += 1
        for va, f in decode_window(tdata[lo:hi], text_va0 + lo):
            out.append((va, f))
        return sorted(out)

    for b in SEND_BODIES:
        hits = callers_all(b)
        visited = set()
        frontier = []
        for h in hits:
            hi = h - text_va0
            frontier.append((text_va0 + body_start(hi), hi, 1, f'体{b:#x}'))
        found_at = None
        while frontier and len(visited) < 256:
            node, call_hi, depth, via = frontier.pop(0)
            if node in visited or depth > 4:
                continue
            visited.add(node)
            si = node - text_va0
            ev = con_evidence(si, call_hi)  # 严格窗：体起..调用点（构造先于调用）
            if ev:
                found_at = (node, depth, via, ev)
                break
            for h2 in callers_all(node)[:8]:
                si2 = h2 - text_va0
                frontier.append((text_va0 + body_start(si2), si2, depth + 1, f'{node:#x}'))
        if found_at:
            node, depth, via, ev = found_at
            es = ' '.join(f'{f}@{va:#x}' for va, f in ev)
            lines.append(f'  体 {b:#x}: 构造证据 @{node:#x}(深{depth}, 经{via}): {es}')
        else:
            lines.append(f'  体 {b:#x}: 上游{len(visited)}体（≤4层）无构造证据')

    out = '\n'.join(lines)
    open(outp, 'w', encoding='utf-8', newline='\n').write(out)
    print('[written]', outp, len(out), 'chars')
    print(f'[assert] TD 77/77；发送体 67；vt 落位 {n_vt_hit}/67；序列化助手 {len(serializers)}/67（去重 {len(ser_vals)}）')
    return 0

if __name__ == '__main__':
    sys.exit(main())
