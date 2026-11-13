# -*- coding: utf-8 -*-
# probe_e0221_storm_cb_install.py v1 (2026-11-13 P0 限跑班·线二)
# 目标：Storm 回调对（[0x1504c2f4]/[0x1504c2f8]）安装面零桥终判——
#   ①Storm!295=安装导出（stdcall(fn,cookie) 双 store）；287=七参转发体（勘正 E-0181 fact④ 归属）
#   ②Game.dll IAT/thunk/4 调用站 + 两个孤立安装/清除桩 + JASS native PreloadGen 族注册块
#   ③Ordinal_590（行31 哈希函数体）=Storm!590 定位：normalize(toupper+'/'+→'\')+hash 核 0x1503ba80
# 零桥：本地读 Storm.dll（f8f519cf）+Game.dll（e04d1716），无运行期动作。
# 输出：evidence/summaries/e0221-storm-cb-install.txt（无时间戳，双跑同哈希）。
import hashlib, struct, sys, os

STORM = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', 'testdata', 'WarcraftIIIFrozenThrone', 'Storm.dll'))
GAME = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll'))
SHA_STORM = 'f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb'
SHA_GAME = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

def pe(data):
    e = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, e+6)[0]
    optsz = struct.unpack_from('<H', data, e+20)[0]
    ho0 = e+24+optsz
    base = struct.unpack_from('<I', data, e+24+28)[0]
    secs = []
    for i in range(nsec):
        ho = ho0+i*40
        nm = data[ho:ho+8].rstrip(b'\0').decode()
        secs.append((nm, struct.unpack_from('<I', data, ho+12)[0], struct.unpack_from('<I', data, ho+8)[0],
                     struct.unpack_from('<I', data, ho+20)[0], struct.unpack_from('<I', data, ho+16)[0]))
    return base, secs

def rva_off(data, secs, rva):
    for nm, vaddr, vsize, rptr, rsize in secs:
        if vaddr <= rva < vaddr+vsize:
            return rptr+(rva-vaddr)
    return None

def rel32_scan(data, secs, base, targets, secname='.text'):
    out = {}
    for nm, vaddr, vsize, rptr, rsize in secs:
        if nm != secname:
            continue
        blob = data[rptr:rptr+rsize]
        for tgt in targets:
            hits = []
            for j in range(len(blob)-4):
                if blob[j] in (0xe8, 0xe9):
                    rel = struct.unpack_from('<i', blob, j+1)[0]
                    if base+vaddr+j+5+rel == tgt:
                        hits.append((base+vaddr+j, 'call' if blob[j] == 0xe8 else 'jmp'))
            out[tgt] = hits
    return out

def main():
    storm = open(STORM, 'rb').read()
    game = open(GAME, 'rb').read()
    sh_s = hashlib.sha256(storm).hexdigest()
    sh_g = hashlib.sha256(game).hexdigest()
    assert sh_s == SHA_STORM, sh_s
    assert sh_g == SHA_GAME, sh_g
    out = []
    out.append('# e0221 Storm 回调对安装面 + Ordinal_590 定位（零桥）')
    out.append('subject: Storm.dll sha256=%s / Game.dll sha256=%s' % (sh_s, sh_g))
    sbase, ssecs = pe(storm)
    gbase, gsecs = pe(game)
    out.append('storm image_base=0x%08x, game image_base=0x%08x' % (sbase, gbase))
    out.append('')

    # ① Storm 导出表核对
    o = rva_off(storm, ssecs, struct.unpack_from('<I', storm, (struct.unpack_from('<I', storm, 0x3c)[0])+24+96)[0])
    exp_rva, exp_sz = struct.unpack_from('<II', storm, (struct.unpack_from('<I', storm, 0x3c)[0])+24+96)
    eo = rva_off(storm, ssecs, exp_rva)
    base_ord = struct.unpack_from('<I', storm, eo+16)[0]
    aord = struct.unpack_from('<I', storm, eo+20)[0]
    afun = struct.unpack_from('<I', storm, eo+28)[0]
    afun_f = rva_off(storm, ssecs, afun)
    ord_rvas = {}
    for i in range(struct.unpack_from('<I', storm, eo+20)[0]):
        rva = struct.unpack_from('<I', storm, afun_f+i*4)[0]
        if rva:
            ord_rvas[base_ord+i] = sbase+rva
    out.append('## ① Storm 导出：295=0x%08x  287=0x%08x' % (ord_rvas[295], ord_rvas[287]))
    assert ord_rvas[295] == 0x15023690 and ord_rvas[287] == 0x15023670
    out.append('  断言 295→0x15023690 / 287→0x15023670：PASS')
    io = rva_off(storm, ssecs, 0x23690)
    out.append('  295 体字节（0x15023690..a8）: %s' % ' '.join('%02x' % b for b in storm[io:io+0x18]))
    out.append('  解码：push ebp/mov ebp,esp/mov eax,[ebp+8]→[0x1504c2f4]/mov eax,[ebp+0xc]→[0x1504c2f8]/pop ebp/ret 8（stdcall(fn,cookie) 双 store）')
    io7 = rva_off(storm, ssecs, 0x23670)
    out.append('  287 体头（0x15023670..8d）: %s' % ' '.join('%02x' % b for b in storm[io7:io7+0x1d]))
    out.append('  解码：7 参数全 push→call 0x15023260→ret 0x18（SFile 带；非安装器——勘正 E-0181 fact④「0x23697=0x23670 带=消费站」读法）')

    rel = rel32_scan(storm, ssecs, sbase, [0x15023540, 0x15023640, 0x15023670, 0x15023690, 0x15023260])
    out.append('')
    out.append('## ② Storm .text 内部 rel32 caller 普查')
    for t, hits in rel.items():
        out.append('  0x%08x: %s' % (t, ' '.join('0x%08x(%s)' % h for h in hits) if hits else '零内部 rel32（=纯导出面/仅 0x23260 被转发）'))

    # ③ Game.dll IAT/thunk/调用站
    io = rva_off(game, gsecs, struct.unpack_from('<I', game, (struct.unpack_from('<I', game, 0x3c)[0])+24+96+8)[0])
    imp_rva = struct.unpack_from('<I', game, (struct.unpack_from('<I', game, 0x3c)[0])+24+96+8)[0]
    io = rva_off(game, gsecs, imp_rva)
    found = []
    while True:
        oft, tds, fc, nameRVA, fthunk = struct.unpack_from('<IIIII', game, io)
        if nameRVA == 0 and oft == 0:
            break
        no = rva_off(game, gsecs, nameRVA)
        dll = game[no:game.index(b'\0', no)].decode('ascii', 'replace')
        if dll == 'Storm.dll':
            ifo = rva_off(game, gsecs, oft if oft else fthunk)
            k = 0
            while True:
                v = struct.unpack_from('<I', game, ifo+k*4)[0]
                if v == 0:
                    break
                if v & 0x80000000 and (v & 0xffff) == 295:
                    found.append((gbase+fthunk+k*4, k))
                k += 1
        io += 20
    out.append('')
    out.append('## ③ Game.dll Storm!295 IAT 槽: %s' % ' '.join('0x%08x(idx %d)' % f for f in found))
    assert len(found) == 1
    iat = found[0][0]
    # thunk = jmp [iat]
    blob_g = None
    for nm, vaddr, vsize, rptr, rsize in gsecs:
        if nm == '.text':
            blob_g = game[rptr:rptr+rsize]
            tva, tvs = vaddr, vsize
    tn = struct.pack('<I', iat)
    thunks = []
    j = blob_g.find(tn)
    while j >= 0:
        if blob_g[j-2:j] == b'\xff\x25':
            thunks.append(gbase+tva+j-2)
        j = blob_g.find(tn, j+1)
    out.append('  jmp [IAT] thunk: %s' % ' '.join('0x%08x' % t for t in thunks))
    callers = []
    for t in thunks:
        for j in range(len(blob_g)-4):
            if blob_g[j] == 0xe8:
                rel = struct.unpack_from('<i', blob_g, j+1)[0]
                if gbase+tva+j+5+rel == t:
                    callers.append(gbase+tva+j)
    out.append('  call 站（4）: %s' % ' '.join('0x%08x' % c for c in callers))
    assert len(callers) == 4

    # ④ 孤立桩/安装站字节 + native 注册块
    def goff(va):
        return rva_off(game, gsecs, va-gbase)
    out.append('')
    out.append('## ④ Game.dll 安装/清除站字节')
    for va, n, label in [(0x6f1f20d0, 0x16, 'handler 桩（被 295 安装的 fn）'),
                         (0x6f1f20f0, 0x11, '清除桩（295(0,0)）'),
                         (0x6f1f2140, 0x20, '安装桩（295(fn=0x6f1f20d0,0)）')]:
        o2 = goff(va)
        out.append('  %s 0x%08x: %s' % (label, va, ' '.join('%02x' % b for b in game[o2:o2+n])))
    o2 = goff(0x6f1ef530)
    out.append('  native 注册块 0x6f1ef530..: %s' % ' '.join('%02x' % b for b in game[o2:o2+0x40]))
    out.append('  解码：push "()"（0x6f96940c）/mov edx,0x6f96fb9c "PreloadGenStart"/mov ecx,0x6f1f2140/call 0x6f7e3710；')
    out.append('        push "()"（0x6f96940c）/mov edx,0x6f96fbac "PreloadGenClear"/mov ecx,0x6f1f20f0/call 0x6f7e3710；')
    out.append('        push "(S)V"（0x6f9678d8）/mov edx,0x6f96fbbc "PreloadGenEnd"/mov ecx,0x6f1f2110/call 0x6f7e3710（E-0211 worker 形态）')

    # ⑤ 全库引用普查（rel32+imm32）
    out.append('')
    out.append('## ⑤ 六目标全库引用普查（rel32 E8/E9 + imm32 含非对齐 push/mov）')
    targets = [0x6f1f20f0, 0x6f1f2140, 0x6f200d30, 0x6f205050, 0x6f209df0, 0x6f1f20d0]
    for tgt in targets:
        rels = []
        imms = []
        for j in range(len(blob_g)-4):
            if blob_g[j] in (0xe8, 0xe9):
                rel = struct.unpack_from('<i', blob_g, j+1)[0]
                if gbase+tva+j+5+rel == tgt:
                    rels.append(gbase+tva+j)
        tn2 = struct.pack('<I', tgt)
        j = blob_g.find(tn2)
        while j >= 0:
            pre = blob_g[j-1]
            if pre == 0x68:
                imms.append((gbase+tva+j-1, 'push imm'))
            elif pre in (0xb8, 0xb9, 0xba, 0xbb, 0xbe, 0xbf):
                imms.append((gbase+tva+j-1, 'mov reg imm'))
            j = blob_g.find(tn2, j+1)
        out.append('  0x%08x: rel32=%s imm32=%s' % (tgt,
            ' '.join('0x%08x' % r for r in rels) if rels else '零',
            ' '.join('0x%08x(%s)' % i2 for i2 in imms) if imms else '零'))

    # ⑥ Ordinal_590 = Storm!590
    out.append('')
    out.append('## ⑥ Ordinal_590 = Storm!590 @0x%08x（行31 哈希函数体定位）' % ord_rvas[590])
    assert ord_rvas[590] == 0x1503aad0
    o2 = rva_off(storm, ssecs, 0x1503aad0-sbase)
    out.append('  体首 0x40: %s' % ' '.join('%02x' % b for b in storm[o2:o2+0x40]))
    out.append('  解码：stdcall(str)；sub esp 0x404；逐字节拷入 0x400 栈缓冲：a-z→大写（sub 0x20）、\'/\'(0x2f)→\'\\\'(0x5c cmove)、idx≥0x3ff 停；NUL 收尾')
    o2 = rva_off(storm, ssecs, 0x1503ab2e-sbase)
    out.append('  尾 0x1503ab2e..: %s' % ' '.join('%02x' % b for b in storm[o2:o2+0x21]))
    out.append('  解码：call 0x1503ba80（哈希核，ECX=缓冲）/security cookie/ret 4')
    o2 = rva_off(storm, ssecs, 0x1503ba80-sbase)
    out.append('  哈希核 0x1503ba80 首 0x40: %s' % ' '.join('%02x' % b for b in storm[o2:o2+0x40]))
    out.append('  解码：state init mov esi,0x9e3779b9（金比例；Jenkins 族混合器）；len≥12 主路=12B 块三 u32 组合（0xaaaaaaab/12 计数）、<12 慢路字节尾；位精确转录沿留')
    out.append('  Game.dll 侧：FUN_6f07a930（33 型主表走查）=Ordinal_590(名)→hash→DAT_6fbb9094/0x9c TSHashTable 桶环仅比 hash dword（*node==uVar2）——类型名查找=哈希级折叠（大写化+斜杠归一），无字符串比对站（E-0220 raw e220b）')

    txt = '\n'.join(out) + '\n'
    dst = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', 'summaries', 'e0221-storm-cb-install.txt'))
    with open(dst, 'w', encoding='utf-8', newline='\n') as f:
        f.write(txt)
    print(txt)
    print('SUMMARY_SHA256=' + hashlib.sha256(txt.encode('utf-8')).hexdigest())

if __name__ == '__main__':
    main()
