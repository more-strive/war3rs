# E-0211 增补K 探针：scanner DFA 四表+关键字桶（J②）与 LR 表族（J①）零桥 dump+解码
# v1（2026-11-14，执行链班·编译器刀）。用法：python -I probe_e0211k_tables.py <Game.dll>
# 证据锚（e0211i 增补A raw + e0211k 本刀）：
#   DFA 四件套 base=0x6fb6e010/check=0x6fb6d6b0/next=0x6fb6ce38/default=0x6fb6df28
#   （FUN_6f7faff0：i=base[s]+ch；0x872<i 或 check[i]!=(char)s → s=default[s] 重试同字符；
#    死态 0xe7；终态回扫取首个带桶态桶项低 9 位=类码→switch(类码)→token 码）
#   桶界单数组 0x6fb6ca98（s 桶=[bnd[s],bnd[s+1])）、桶项 0x6fb6c678 {len<<9|类码}（实测全 len=0）
#   LR：行基 DAT_6fb6bf20[<0x9c]、行内容 DAT_6fb6bc08、态→规则映射 0x6fb6ba48[<0x36]、
#       二级行 DAT_6fb6bab8、规则右长 0x6fb6c4b0、goto 行基 0x6fb6c2e8、goto 行 0x6fb6c058
# 双跑同哈希纪律：本脚本确定性输出（排序遍历），两跑 diff 须为空。
import struct
import sys


def load_pe(path):
    data = open(path, 'rb').read()
    e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, e_lfanew + 6)[0]
    opt_size = struct.unpack_from('<H', data, e_lfanew + 20)[0]
    imagebase = struct.unpack_from('<I', data, e_lfanew + 24 + 28)[0]
    secs = []
    off = e_lfanew + 24 + opt_size
    for _ in range(nsec):
        name = data[off:off + 8].rstrip(b'\0').decode()
        vsize, va, rsize, roff = struct.unpack_from('<IIII', data, off + 8)
        secs.append((name, va, vsize, roff, rsize))
        off += 40
    return data, imagebase, secs


def main(path):
    data, imagebase, secs = load_pe(path)

    def va2off(va):
        rva = va - imagebase
        for _, sva, vsize, roff, rsize in secs:
            if sva <= rva < sva + max(vsize, rsize):
                return roff + (rva - sva)
        raise ValueError(hex(va))

    def rd(va, n):
        o = va2off(va)
        return data[o:o + n]

    def i16s(va, n):
        return list(struct.unpack_from('<%dh' % n, rd(va, n * 2), 0))

    def u32s(va, n):
        return list(struct.unpack_from('<%dI' % n, rd(va, n * 4), 0))

    out = []
    say = out.append
    # ===== J② scanner DFA（邻接定界：各表以相邻表首为界） =====
    ENT, BND, NXT, CHK = 0x6fb6c678, 0x6fb6ca98, 0x6fb6ce38, 0x6fb6d6b0
    DFL, BASE, BM8 = 0x6fb6df28, 0x6fb6e010, 0x6fb6e3b0
    NS, DEAD = 0xe7, 0xe7  # 死态=0xe7；状态域 0..0xe6（base 表 232 项=0xe8 与位图邻接推定）
    entries = u32s(ENT, (BND - ENT) // 4)
    bounds = u32s(BND, NS + 1)  # 单数组边界：s 桶=[bounds[s],bounds[s+1])，数组恰 0xe8 项止于 next 表首
    assert bounds[NS] == len(entries) - 1, (bounds[NS], len(entries))  # 桶域末=263，数组 264 项（尾 1 项带外）
    nxt = rd(NXT, CHK - NXT)
    check = struct.unpack_from('<%db' % (DFL - CHK), rd(CHK, DFL - CHK), 0)
    dfl = rd(DFL, NS)
    base = u32s(BASE, (BM8 - BASE) // 4)

    assert len(entries) == 264, len(entries)
    assert all(bounds[s + 1] >= bounds[s] for s in range(NS - 1)), '桶界非单调'

    def step(s, ch):
        while True:
            i = base[s] + ch
            if 0 <= i <= 0x872 and check[i] == (s - 0x100 if s >= 0x80 else s):
                return nxt[i]
            s = dfl[s]
            if s == DEAD:
                return None

    def has_bucket(s):
        return 0 <= s < NS and bounds[s] < bounds[s + 1]

    # 反向 BFS：0→各态路径（关键字词文复原）
    from collections import deque
    pred = {}
    seen = {0}
    q = deque([0])
    while q:
        st = q.popleft()
        for ch in range(0x20, 0x7f):
            ns = step(st, ch)
            if ns is None or ns == DEAD or ns in seen:
                continue
            seen.add(ns)
            pred[ns] = (st, ch)
            q.append(ns)

    def word_of(s):
        cs = []
        while s in pred:
            st, ch = pred[s]
            cs.append(chr(ch))
            s = st
        return ''.join(reversed(cs))

    # 类码→token 码（FUN_6f7faff0 尾 switch 全表转录）
    cls_tok = {
        0x00: 0x101, 0x01: 0x105, 0x02: 0x107, 0x03: 0x102, 0x04: 0x106,
        0x05: 0x104, 0x06: 0x103, 0x07: 0x128, 0x08: 0x10f, 0x09: 0x110,
        0x0a: 0x111, 0x0b: 0x112, 0x0c: 0x113, 0x0d: 0x114, 0x0e: 0x115,
        0x0f: 0x116, 0x10: 0x117, 0x11: 0x118, 0x12: 0x119, 0x13: 0x11a,
        0x14: 0x10e, 0x15: 0x11b, 0x16: 0x11c, 0x17: 0x11d, 0x18: 0x11e,
        0x19: 0x11f, 0x1a: 0x120, 0x1b: 0x12f, 0x1c: 0x121, 0x1d: 0x129,
        0x1e: 0x122, 0x1f: 0x123, 0x20: 0x124, 0x21: 0x125, 0x22: 0x126,
        0x23: 0x10d, 0x24: 0x127, 0x25: 0x12a, 0x26: 0x12b, 0x27: 0x12c,
        0x28: 0x12d, 0x32: 0x10b, 0x33: 0x10b, 0x34: 0x10c,
    }
    # 0x29=标识符 intern（FUN_6f7fba00）/0x2a=十进制/0x2b=八进制/0x2c·0x2d=十六进制/
    # 0x2e=real/0x2f=字符字面量/0x30=串字面量/0x31=空白/0x35=裸字符 → 全 0x108 族
    kws = {}
    for s in range(NS):
        if has_bucket(s):
            e0 = entries[bounds[s]] & 0x1ff
            if e0 != 0x29 and e0 != 0x35 and word_of(s):
                kws[word_of(s)] = (e0, s)
    # 词文域=36 关键字+4 多字符运算符+字面量首态形态词（数字/real/hex/串/注释样例）
    keywords = {'and', 'array', 'boolean', 'call', 'code', 'constant', 'debug', 'else',
                'elseif', 'endfunction', 'endglobals', 'endif', 'endloop', 'exitwhen',
                'extends', 'false', 'function', 'globals', 'handle', 'if', 'integer',
                'local', 'loop', 'native', 'not', 'nothing', 'null', 'or', 'real',
                'return', 'returns', 'set', 'string', 'takes', 'then', 'true', 'type'}
    operators = {'==', '!=', '<=', '>='}
    literal_forms = {'1', '10', '0', '00', '$0', '$00', '0X0', '0X00', '.0', '0.',
                     '0.0', '""', "' '", '//', '// '}
    assert keywords <= set(kws), sorted(keywords - set(kws))
    assert operators <= set(kws)
    assert literal_forms <= set(kws), sorted(literal_forms - set(kws))
    say('== J② scanner DFA 关键字/运算符全表（桶项首项类码，全 len=0 实测）==')
    say('  关键字 %d + 多字符运算符 %d + 字面量形态词 %d（词文总计 %d）' % (
        len(keywords), len(operators), len(literal_forms), len(kws)))
    spot = {'function': 0x11b, 'set': 0x124, 'call': 0x110, 'return': 0x122,
            'local': 0x11e, 'native': 0x120, 'nothing': 0x121, 'takes': 0x125,
            'returns': 0x123, 'endfunction': 0x115, '==': 0x12a, 'not': 0x12f}
    for w in sorted(kws):
        cls, s = kws[w]
        tok = cls_tok.get(cls)
        say('  %-14r cls=0x%02x state=0x%02x token=%s' % (w, cls, s, hex(tok) if tok else 'lit/其他'))
        if w in spot:
            assert tok == spot[w], (w, hex(tok))
    # 断言：词法类锚
    assert kws['boolean'][0] == 0x00 and kws['integer'][0] == 0x03
    assert kws['handle'][0] == 0x02 and kws['code'][0] == 0x01
    # 单字符类：字母→0x29 标识符、1-9→0x2a、0→0x2b、空白→0x31、标点→0x35
    for ch, want in ((ord('a'), 0x29), (ord('Z'), 0x29), (ord('5'), 0x2a), (ord('0'), 0x2b),
                     (ord(' '), 0x31), (ord('+'), 0x35), (ord('/'), 0x35)):  # 单 '/'=除号裸字符；'//'=注释 0x32
        ns = step(0, ch)
        assert ns is not None and has_bucket(ns)
        e0 = entries[bounds[ns]] & 0x1ff
        assert e0 == want, (chr(ch), hex(e0))
    # 标识符续链（default 回落）：下划线/数字续链后仍 0x29
    for w in ('setx', 'gg_trg_Melee_Initialization', 'TRIGSTR_003', 'x1'):
        st = 0
        for c in w.encode():
            st = step(st, c)
            assert st is not None, w
        assert entries[bounds[st]] & 0x1ff == 0x29, w
    say('断言组过：36 关键字域/4 运算符/15 形态词/12 token 锚/类型四/单字符七/续链四')

    # ===== J① LR 表族（dump+规则数/RHS 长；行内容格式未全解=沿留） =====
    say('== J① LR 表族 ==')
    MAP, R2, R1, RB = 0x6fb6ba48, 0x6fb6bab8, 0x6fb6bc08, 0x6fb6bf20
    GB, GR, RL = 0x6fb6c2e8, 0x6fb6c058, 0x6fb6c4b0
    mapping = i16s(MAP, 0x36)
    rowbase = i16s(RB, 0x9c)
    NRULE = 0xdc  # 规则域=构造器 switch 案例上界 0xdb+1；与 goto 行基/右长表邻接对合
    gb = i16s(GB, NRULE)
    rl = i16s(RL, NRULE)
    assert len(rowbase) == 0x9c and len(rl) == NRULE
    say('  态→规则映射[<0x36]：负值=二级表偏移 %d 项，非负=默认归约规则 %d 项' % (
        sum(1 for v in mapping if v < 0), sum(1 for v in mapping if v >= 0)))
    say('  规则右部长度表（0x%03x 项）非零前 0x30：' % NRULE)
    say('  ' + ' '.join('%d:%d' % (i, v) for i, v in enumerate(rl[:0x30])))
    say('  行基非负态数=%d 行内容域=%d 短' % (
        sum(1 for v in rowbase if v >= 0), (RB - R1) // 2))
    say('  （行内容 {token,action} 稠密格式与 goto 行 0x%06x 的列语义未全解——'
        'shift 目标=-1-表值 定谳自 state6 行 [91(即 0x5b),-7→态6]；全量重建归后续窗）' % GR)
    print('\n'.join(out))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else
                  r'D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll'))
