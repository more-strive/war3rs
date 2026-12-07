# -*- coding: utf-8 -*-
# probe_e0237_blockflag_census.py v1 (2026-12-07 P0 启动/资源条目取证窗)
# 目标（零桥机械普查，回答 P0 取证任务书三问）：
#   ①旧清单 0x100/0x200 读侧分支（E-0182 事实④）的语料覆盖量化——四档全部
#     block 条目按 flags&0xff00 分类（==0x100 整档 explode / >=0x200 标记分发 /
#     ==0 无族位），并给出精确值分布与单块单元交叉表；
#   ②按名查档 ANSI 非 ASCII 边界的语料覆盖——四档 (listfile) 逐行扫描
#     byte>=0x80 的名字（E-0048 hash 折叠=MSVCR toupper 字节级大小写折叠、
#     无斜杠折叠；E-0221 Storm!590 normalize=toupper+斜杠归一）；
#   ③在档锚复核（E-0006 FrameDef.toc flags / E-0093 hash 表 free/实体计数）。
# 复用 probe_e0130_mpq_effective.Arch 读机械（零新解码）。
# 输出：evidence/summaries/e0237-blockflag-census.txt（无时间戳，双跑同哈希）。
import hashlib
import os
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe_e0130_mpq_effective as e0130  # noqa: E402

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')

CORPUS = Path(__file__).resolve().parents[2] / "testdata/WarcraftIIIFrozenThrone"
CHAIN = [("war3.mpq", 0), ("War3x.mpq", 1), ("War3xLocal.mpq", 3), ("War3Patch.mpq", 8)]

FREE = 0xFFFFFFFF
DELETED = 0xFFFFFFFE
FLAG_EXISTS = 0x8000_0000
FLAG_SINGLE_UNIT = 0x100_0000
FLAG_IMPLODE = 0x100
FLAG_COMPRESS = 0x200


def main():
    out = []
    out.append('# E-0237/E-0048 增补：block flags &0xff00 语料普查 + (listfile) ANSI 非 ASCII 普查')
    out.append('口径：四档全 block 表逐条（HASH 表条目经 E-0093 探查语义）；flags&0xff00 分类按'
               ' E-0182 事实④ 读侧分支（==0x100 整档 explode / >=0x200 标记分发 / ==0 无族位）。')
    out.append('')

    anchors = []

    grand_ff00 = Counter()
    grand_ff00_blocks = 0
    grand_names = 0
    grand_nonascii = 0
    grand_high = Counter()

    for label, key in CHAIN:
        path = CORPUS / label
        arc = e0130.Arch(label, key, str(path))
        out.append('## %s sha256=%s block_count=%d hash_size=%d sector=0x%x'
                   % (label, arc.sha256, arc.block_count, arc.hash_size, arc.sector))

        # ① hash 表占用复核（E-0093 锚：war3.mpq free 5700 / 实体 10684）
        free = deleted = used = 0
        for e1, e2, lp, bi in arc.hash:
            if bi == FREE:
                free += 1
            elif bi == DELETED:
                deleted += 1
            else:
                used += 1
        out.append('  hash 表：free=%d deleted=%d 实体=%d' % (free, deleted, used))
        if label == 'war3.mpq':
            anchors.append(('war3.mpq hash free==5700（E-0093）', free == 5700))
            anchors.append(('war3.mpq hash 实体==10684（E-0093）', used == 10684))

        # ② block flags 普查
        exists = 0
        ff00 = Counter()
        ff00_su = Counter()      # 单块单元交叉
        ff00_x = Counter()       # 精确 &0xff00 值（>0x200 或族内其他值全录）
        implode_wo_compress = 0
        for off, disk, real, fl in arc.blocks:
            if not fl & FLAG_EXISTS:
                continue
            exists += 1
            fam = fl & 0xff00
            ff00['0x100 整档explode' if fam == 0x100
                 else ('0x200 标记分发' if fam >= 0x200
                       else '0x00 无族位')] += 1
            ff00_x['0x%04x' % fam] += 1
            if fl & FLAG_SINGLE_UNIT:
                ff00_su['0x%04x' % fam] += 1
            if (fl & FLAG_IMPLODE) and not (fl & FLAG_COMPRESS):
                implode_wo_compress += 1
        grand_ff00 += ff00
        grand_ff00_x = getattr(main, '_gx', Counter())
        grand_ff00_x.update(ff00_x)
        main._gx = grand_ff00_x
        grand_ff00_blocks += exists
        out.append('  block 在档条目=%d；flags&0xff00 分布：%s' % (
            exists, ' / '.join('%s=%d' % (k, v) for k, v in sorted(ff00.items()))))
        out.append('    精确族值：%s' % ' '.join('%s=%d' % (k, v) for k, v in sorted(ff00_x.items())))
        su = sum(ff00_su.values())
        out.append('    单块单元(0x01000000)条目=%d（族值分布 %s）'
                   % (su, ' '.join('%s=%d' % (k, v) for k, v in sorted(ff00_su.items())) or '无'))
        out.append('    0x100 位落单（有 explode 无 compress 标记位）条目=%d' % implode_wo_compress)
        if label == 'war3.mpq':
            anchors.append(('war3.mpq FrameDef.toc flags==0x80000200（E-0006 锚）',
                            arc.blocks[7156][3] == 0x80000200))

        # ③ (listfile) ANSI 非 ASCII 普查
        data, err = arc.read_file(b"(listfile)")
        if err is not None:
            out.append('  (listfile)：读取失败（%s）' % err)
        else:
            lsha = hashlib.sha256(data).hexdigest()
            lines = [ln for ln in data.replace(b'\r\n', b'\n').split(b'\n') if ln]
            na = [ln for ln in lines if any(b >= 0x80 for b in ln)]
            upper_changing = sum(1 for ln in lines
                                 if any(0x61 <= b <= 0x7a for b in ln))
            grand_names += len(lines)
            grand_nonascii += len(na)
            out.append('  (listfile)：real=%dB sha256=%s 行=%d；'
                       'byte>=0x80 行=%d；含 a-z（byte-toupper 会改值）行=%d'
                       % (len(data), lsha, len(lines), len(na), upper_changing))
            for ln in na[:8]:
                out.append('    非 ASCII 样例：%r' % ln[:120])
            if not na:
                out.append('    非 ASCII 样例：（无——本档名单全 ASCII）')
        arc.close()
        out.append('')

    out.append('## 四档合计')
    out.append('  block 在档条目合计=%d；flags&0xff00 合计：%s'
               % (grand_ff00_blocks, ' / '.join('%s=%d' % (k, v) for k, v in sorted(grand_ff00.items()))))
    out.append('  精确族值合计：%s' % ' '.join('%s=%d' % (k, v) for k, v in sorted(main._gx.items())))
    out.append('  (listfile) 行合计=%d；byte>=0x80 行合计=%d' % (grand_names, grand_nonascii))
    out.append('')
    out.append('## 断言')
    checks = list(anchors) + [
        ('四档 0x100（整档 explode）block 条目合计==0',
         grand_ff00.get('0x100 整档explode', 0) == 0),
        ('四档 0x200（标记分发）block 条目合计>0（族位在语料覆盖）',
         grand_ff00.get('0x200 标记分发', 0) > 0),
        ('四档 (listfile) 全部可读且行合计>0', grand_names > 0),
        ('语料名单 ANSI 非 ASCII 行合计==0（边界未被语料命中）', grand_nonascii == 0),
    ]
    npass = 0
    for name, ok in checks:
        out.append('  [%s] %s' % ('PASS' if ok else 'FAIL', name))
        npass += 1 if ok else 0
    out.append('  断言 %d/%d' % (npass, len(checks)))
    out.append('')
    out.append('## 口径')
    out.append('- 读机械=probe_e0130_mpq_effective.Arch（E-0006 crypt/E-0093 探查/E-0098 表机械镜像；本探针零新解码）。')
    out.append('- block 分类只用 flags&0xff00（E-0182 事实④ 读侧口径）；0x01000000 单块单元/0x04000000 CRC/0x10000 扇区密钥位不在该族。')
    out.append('- ANSI 非 ASCII 判定=名单原始字节 byte>=0x80；E-0048 已证 MPQ 名匹配折叠=MSVCR toupper 字节级大小写、无斜杠折叠（负证据在档），本普查只回答语料是否命中该边界。')
    txt = '\n'.join(out) + '\n'
    sys.stdout.write(txt)
    dst = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', 'summaries', 'e0237-blockflag-census.txt'))
    with open(dst, 'w', encoding='utf-8', newline='\n') as f:
        f.write(txt)
    print('written:', dst)


if __name__ == '__main__':
    main()
