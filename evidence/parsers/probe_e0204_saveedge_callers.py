# -*- coding: utf-8 -*-
# probe_e0204_saveedge_callers.py v1 (2026-12-07 P0 启动/资源条目取证窗)
# 目标：E-0204 未决②「偏好写链的实际触发面全集（退出时是否自动保存未测）」的
#   静态半边零桥闭合——Game.dll .text 全量 E8/E9 rel32 + imm32 普查，钉死：
#   ①全量保存入口 FUN_6f029280 与「灌缓存+全量保存」FUN_6f29b260 的调用方全集；
#   ②单 id 写 FUN_6f025550 引用集（复核 E-0032 登记 3 站）；
#   ③关机序列 FUN_6f027660 调用方（复核 E-0176 两站 0x2805c/0x2984a）+体首两调
#     （FUN_6f023e00/FUN_6f023c60——E-0161 摘要在档，本探针汇编级复钉「拆除不保存」）；
#   ④Options OK 体 FUN_6f2982c0→FUN_6f29b260 边（复核 E-0120 事实②）；
#   ⑤应用/装载侧 0x6f023240/0x6f026df0/0x6f38e650/0x6f023310 调用面全景。
# 零桥：本地读 Game.dll（e04d1716…），无运行期动作。
# 输出：evidence/summaries/e0204-saveedge-callers.txt（无时间戳，双跑同哈希）。
import hashlib
import struct
import os
import sys

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')

GAME = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll'))
SHA_GAME = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

# 目标 VA（库内登记，逐条注出处）
TARGETS = [
    (0x6f029280, 'FUN_6f029280 全量保存入口（E-0032）'),
    (0x6f29b260, 'FUN_6f29b260 灌缓存+全量保存（E-0032/E-0120②：Options OK 触发）'),
    (0x6f025550, 'FUN_6f025550 单 id 注册表写（E-0032：引用集=自递归/029280/29b260）'),
    (0x6f023240, 'FUN_6f023240 比较/应用入口（E-0032/E-0127）'),
    (0x6f023310, 'FUN_6f023310 应用分发逐 id（E-0032/E-0127）'),
    (0x6f026df0, 'FUN_6f026df0 批量装载入口（E-0032/E-0127 16 项序）'),
    (0x6f38e650, 'FUN_6f38e650 对局差异重应用（E-0127/E-0192：Options tab case4）'),
    (0x6f027660, 'FUN_6f027660 关机/拆除序列体（E-0161/E-0176：callers=0x2805c/0x2984a）'),
    (0x6f023c60, 'FUN_6f023c60 偏好单例拆除体（E-0161：callers=27660/29280）'),
    (0x6f2982c0, 'FUN_6f2982c0 Options OK 体（E-0120②：写偏好=经 29b260）'),
    (0x6f295c20, 'FUN_6f295c20 Options Cancel 体（E-0120②：重读回滚）'),
]

# 库内已文档化函数范围（VA 起，长度字节；出处见注释），用于把调用站归入宿主。
# 仅收录与判定直接相关的区间；区间外一律如实报「库外区域」不猜。
RANGES = [
    (0x6f027fb0, 0x6f0280d4, 'FUN_6f027fb0 GameMain 门控体（E-0039，292B）'),
    (0x6f027660, 0x6f0276fb, 'FUN_6f027660 关机序列（E-0176，155B）'),
    (0x6f0297d0, 0x6f02986b, 'GameMain（E-0035，42 指令 155B）'),
    (0x6f029470, 0x6f0297d0, '版本闸带（E-0039；0x29470/29930/29960/29ab0 族，上界=GameMain 起）'),
    (0x6f029280, 0x6f029470, '全量保存/写侧带（E-0032：0x29280+0x25550 带内，上界=版本闸起）'),
    (0x6f29b260, 0x6f29be20, 'FUN_6f29b260（E-0032，3006B）'),
    (0x6f2982c0, 0x6f298346, 'FUN_6f2982c0 Options OK（E-0120②，134B）'),
    (0x6f295c20, 0x6f29644d, 'FUN_6f295c20 Options Cancel（E-0120②，2093B）'),
    (0x6f298040, 0x6f2982c0, 'FUN_6f298040 Options 槽11 覆写体（E-0289②，上界=OK 体起）'),
    (0x6f020e20, 0x6f021080, 'FUN_6f020e20 归档闸体（E-0039）'),
]


def pe_sections(data):
    e = struct.unpack_from('<I', data, 0x3c)[0]
    nsec = struct.unpack_from('<H', data, e + 6)[0]
    optsz = struct.unpack_from('<H', data, e + 20)[0]
    ho0 = e + 24 + optsz
    base = struct.unpack_from('<I', data, e + 24 + 28)[0]
    secs = []
    for i in range(nsec):
        ho = ho0 + i * 40
        nm = data[ho:ho + 8].rstrip(b'\0').decode()
        secs.append((nm, struct.unpack_from('<I', data, ho + 12)[0], struct.unpack_from('<I', data, ho + 8)[0],
                     struct.unpack_from('<I', data, ho + 20)[0], struct.unpack_from('<I', data, ho + 16)[0]))
    return base, secs


def host_of(va):
    for lo, hi, label in RANGES:
        if lo <= va < hi:
            return label
    return None


def find_all(hay, needle):
    out = []
    i = hay.find(needle)
    while i >= 0:
        out.append(i)
        i = hay.find(needle, i + 1)
    return out


def main():
    game = open(GAME, 'rb').read()
    sh = hashlib.sha256(game).hexdigest()
    assert sh == SHA_GAME, sh
    base, secs = pe_sections(game)
    text = None
    for nm, vaddr, vsize, rptr, rsize in secs:
        if nm == '.text':
            text = (vaddr, vsize, data_bytes(game, rptr, rsize))
    assert text is not None
    tvaddr, tvsize, tblob = text

    out = []
    out.append('# E-0204 增补：偏好持久化调用边零桥普查（save-edge callers）')
    out.append('subject: Game.dll sha256=%s image_base=0x%08x .text rva=0x%x size=0x%x' % (sh, base, tvaddr, tvsize))
    out.append('')

    # ① E8/E9 rel32 调用站全集（单趟收集，再按目标分类）
    sites = []  # (site_va, kind, target_va)
    for opcode, kind in ((b'\xe8', 'call'), (b'\xe9', 'jmp')):
        pos = find_all(tblob, opcode)
        for j in pos:
            if j + 5 > len(tblob):
                continue
            rel = struct.unpack_from('<i', tblob, j + 1)[0]
            tgt = base + tvaddr + j + 5 + rel
            sites.append((base + tvaddr + j, kind, tgt))
    tset = {t for t, _ in TARGETS}
    hits = {t: [] for t in tset}
    for va, kind, tgt in sites:
        if tgt in tset:
            hits[tgt].append((va, kind))

    # ② imm32 绝对引用（push/mov 函数指针形；仅报 .text 内站）
    imm_hits = {t: [] for t in tset}
    for t in tset:
        pat = struct.pack('<I', t)
        for j in find_all(tblob, pat):
            imm_hits[t].append(base + tvaddr + j)

    out.append('## ① 调用边全景（E8/E9 rel32，.text 全量单趟）')
    for t, label in TARGETS:
        rows = hits[t]
        out.append('- 0x%08x %s：call/jmp 站 %d 处' % (t, label, len(rows)))
        for va, kind in sorted(rows):
            host = host_of(va)
            out.append('    - 0x%08x %s 宿主=%s' % (va, kind, host if host else '库外区域（未文档化，报 VA）'))
        ims = imm_hits[t]
        out.append('    - imm32 引用 %d 处：%s' % (
            len(ims), ' '.join('0x%08x' % v for v in sorted(ims)) if ims else '（无）'))
    out.append('')

    # ③ 关机序列体首两调（汇编级复钉「拆除不保存」）
    lo, hi, _ = RANGES[1]
    body = tblob[lo - base - tvaddr: hi - base - tvaddr]
    calls_in_shutdown = []
    for j in range(len(body) - 4):
        if body[j] == 0xe8:
            rel = struct.unpack_from('<i', body, j + 1)[0]
            calls_in_shutdown.append((lo + j, base + tvaddr + (lo - base - tvaddr) + j + 5 + rel))
    out.append('## ③ FUN_6f027660 关机序列体内直接调用（155B 逐条）')
    for site, tgt in calls_in_shutdown:
        tag = {0x6f023e00: 'FUN_6f023e00 单例 ensure', 0x6f023c60: 'FUN_6f023c60 偏好拆除',
               0x6f029280: 'FUN_6f029280 全量保存', 0x6f29b260: 'FUN_6f29b260 灌缓存+保存'}.get(tgt)
        out.append('    - 0x%08x -> 0x%08x%s' % (site, tgt, (' ' + tag) if tag else ''))
    has_save_call = any(t in (0x6f029280, 0x6f29b260, 0x6f025550) for _, t in calls_in_shutdown)
    out.append('    - 判定：关机序列体%s 全量保存/单写调用（首两调=ensure+拆除）' % ('含' if has_save_call else '不含'))
    out.append('')

    # ③b 0x2779f（全量保存唯一调用站）的宿主函数定界：CC 填充带 + 序言 + 体内出边
    SITE = 0x6f02779f
    off_site = SITE - base - tvaddr
    win_lo = max(0, off_site - 0x400)
    back = tblob[win_lo:off_site]
    start_off = None
    pad_len = 0
    for k in range(len(back) - 1, 0, -1):
        if back[k] == 0xcc and back[k - 1] == 0xcc:
            start_off = win_lo + k + 1
            pad_len = 2
            break
    start_va = base + tvaddr + start_off if start_off is not None else None
    out.append('## ③b 0x6f02779f 宿主函数定界（CC 填充带机械定界）')
    if start_va is None:
        out.append('    - 0x400 回扫窗内无 >=2 字节 CC 填充带：宿主起点未定（报 VA 不猜）')
    else:
        fwd = tblob[off_site:off_site + 0x400]
        end_off = None
        for k in range(1, len(fwd) - 1):
            if fwd[k] == 0xcc and fwd[k + 1] == 0xcc:
                end_off = off_site + k
                break
        end_va = base + tvaddr + end_off if end_off is not None else None
        pro = tblob[start_off:start_off + 16]
        out.append('    - 函数起点=0x%08x（前导 CC 填充 %d 字节）序言 16B=%s'
                   % (start_va, pad_len, pro.hex(' ')))
        out.append('    - 体内范围估计=0x%08x..0x%08x（下一 CC 带界）%s'
                   % (start_va, end_va, '' if end_va else '（0x400 前向窗内未遇填充带）'))
        body2 = tblob[start_off: (end_off if end_off is not None else off_site + 0x400)]
        body_start_va = start_va
        inner = []
        for j in range(len(body2) - 4):
            if body2[j] in (0xe8, 0xe9):
                rel = struct.unpack_from('<i', body2, j + 1)[0]
                inner.append((body_start_va + j, 'call' if body2[j] == 0xe8 else 'jmp',
                              body_start_va + j + 5 + rel))
        tag2 = dict((t, lab.split('（')[0]) for t, lab in TARGETS)
        tag2.update({0x6f0277c0: 'FUN_6f0277c0 致命退出（E-0039/E-0139）',
                     0x6f02b490: 'FUN_6f02b490 OK 事件置位（E-0039）',
                     0x6f023e00: 'FUN_6f023e00 单例 ensure',
                     0x6f023c60: 'FUN_6f023c60 偏好拆除'})
        out.append('    - 体内直接出边（E8/E9）：%d 处' % len(inner))
        for site, kind, tgt in inner:
            t2 = tag2.get(tgt)
            out.append('        - 0x%08x %s -> 0x%08x%s' % (site, kind, tgt, (' ' + t2) if t2 else ''))
        # 尾块控制流字节（0x27755..0x277ab 原样呈现，jcc 判定归读档人/消费窗，不猜）
        seg_lo, seg_hi = 0x6f027755, 0x6f0277ab
        seg = tblob[seg_lo - base - tvaddr: seg_hi - base - tvaddr]
        out.append('    - 尾块字节（0x%08x..0x%08x，原样呈现）:' % (seg_lo, seg_hi))
        for k in range(0, len(seg), 16):
            chunk = seg[k:k + 16]
            out.append('        %08x: %s' % (seg_lo + k, chunk.hex(' ')))
        # jcc 站位机械标记（E8/E9 之外的 74/75/0F8x 短跳/近跳操作码仅标位，不判目标语义）
        marks = []
        for k, b in enumerate(seg):
            if b in (0x74, 0x75, 0x72, 0x73, 0x76, 0x77):
                marks.append((seg_lo + k, 'jcc 短跳 %02x' % b))
            if b == 0x0f and k + 1 < len(seg) and 0x80 <= seg[k + 1] <= 0x8f:
                marks.append((seg_lo + k, 'jcc 近跳 0f %02x' % seg[k + 1]))
        out.append('    - 尾块 jcc 站位：%s' %
                   (['0x%08x %s' % m for m in marks] if marks else '（无）'))
        out.append('    - 尾块读法（汇编直读）：mov ecx,0xd → call FUN_6f04efb0(per-thread 全局访问器 idx 0xd) →'
                   ' test esi,esi je 0x2778b（空则跳过删除带）→ [esi+0x10]!=0 时'
                   ' Ordinal_xxx(eax,0x6fb7a128,-2,0) + Ordinal_xxx(esi,0x6f950b70,-1,0) 两步 debug-delete'
                   ' → 汇合 0x2778b 后四连调用无条件执行（0x6f04f010/0x6f04f080/0x6f09ef10/FUN_6f029280）→'
                   ' return 1；全量保存在宿主函数体内无分支守卫。')
        out.append('    - 宿主函数身份：FUN_6f027700=boot 注册的 EvtSched 超时上下文 handler'
                   '（主运行段 0x57210(1,0x6f027700,0x6f0280e0,1,3) 布防，E-0039 交叉锚/E-0180⑤；'
                   '机制读法=E-0206 残洞②收口「超时上下文安装+状态机 0=armed」；'
                   'E-0228 运行期观测=菜单空闲态 key=1 恒 state 0 armed 未分发，'
                   '与 E-0204 裸启 HKCU 零写入互证=本 handler 及其尾部全量保存在已观测窗口未执行；'
                   '分发条件（超时到期 vs 显式键查询）=沿留运行期面）。')
    out.append('')

    # ④ 断言（库内已登记锚，全部机械复核）
    checks = []
    def ck(name, cond):
        checks.append((name, bool(cond)))

    s0 = hits[0x6f029280]
    ck('A1 全量保存 0x6f029280 调用站恰 1 处=0x6f02779f（E8/E9 全量普查实测）',
       [(va, k) for va, k in s0] == [(0x6f02779f, 'call')])
    ck('A2 关机序列 FUN_6f027660 调用方恰两站 {0x2805c,0x2984a}（E-0176 复钉）',
       sorted(va for va, _ in hits[0x6f027660]) == [0x6f02805c, 0x6f02984a])
    ck('A3 关机序列体（155B）不含任何保存/写侧调用（029280/29b260/25550 零站）', not has_save_call)
    ck('A4 拆除体 FUN_6f023c60 调用方={0x27665 关机体内 call, 0x2928e 保存体内 jmp}（E-0161 复钉）',
       sorted(hits[0x6f023c60]) == [(0x6f027665, 'call'), (0x6f02928e, 'jmp')])
    okc = [va for va, _ in hits[0x6f29b260] if 0x6f2982c0 <= va < 0x6f298346]
    ck('A5 Options OK 体（0x2982c0..0x298346）内含 FUN_6f29b260 调用站（E-0120② 复钉）',
       okc == [0x6f2982d9])
    w3 = sorted(va for va, _ in hits[0x6f025550])
    ck('A6 单写 0x6f025550 站全集={0x25593 自递归, 0x29289 保存体, 0x29b620 灌缓存体}（E-0032 引用集复核）',
       w3 == [0x6f025593, 0x6f029289, 0x6f29b620])
    ck('A7 GameMain/GameMain 门控体/版本闸带内零保存调用（门控失败与成功尾均不持久化）',
       not any((0x6f027fb0 <= va < 0x6f0280d4) or (0x6f0297d0 <= va < 0x6f02986b)
               or (0x6f029470 <= va < 0x6f0297d0)
               for va, _ in hits[0x6f029280] + hits[0x6f29b260] + hits[0x6f025550]))
    ck('A8 FUN_6f29b260 保存机制=直调单写 FUN_6f025550（0x29b620），非直调全量保存 0x6f029280',
       any(va == 0x6f29b620 for va, _ in hits[0x6f025550]) and len(s0) == 1)

    out.append('## ⑤ 断言')
    npass = 0
    for name, ok in checks:
        out.append('  [%s] %s' % ('PASS' if ok else 'FAIL', name))
        npass += 1 if ok else 0
    out.append('  断言 %d/%d' % (npass, len(checks)))
    out.append('')
    out.append('## ⑥ 口径')
    out.append('- 直接调用边=E8/E9 rel32 全量单趟；imm32 仅报 .text 内绝对引用（函数指针/表槽候选，不判可达）。')
    out.append('- 虚表/数据表槽位引用不在 E8 面；imm32 站如实列出供消费窗判定。')
    out.append('- 宿主归类只使用库内已登记函数范围；区间外站如实报 VA，不猜宿主。')
    txt = '\n'.join(out) + '\n'
    sys.stdout.write(txt)
    dst = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', 'summaries', 'e0204-saveedge-callers.txt'))
    with open(dst, 'w', encoding='utf-8', newline='\n') as f:
        f.write(txt)
    print('written:', dst)


def data_bytes(data, rptr, rsize):
    return data[rptr:rptr + rsize]


if __name__ == '__main__':
    main()
