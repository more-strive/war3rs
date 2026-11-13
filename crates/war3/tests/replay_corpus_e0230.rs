//! E-0230 原版引擎自录 TempReplay.w3g 三档对拍（记录侧产品面 × 原版语料
//! 首次闭环；纯消费零取证）。
//!
//! 语料（`evidence/experiments/e0230-rt/`，git 管理在仓）：runA-vis2/A2/A3
//! 三档=E-0230 可见窗运行期班 Battleground 图 -loadfile 真跑的原版引擎自录
//! 落盘（runA/A2 对局自然结束结算态采集、A3 强杀采集；世界启动跑）。预期
//! 权威=docs/evidence/e0214.md（容器格式面/记录链五步序）+ e0219.md（外层
//! 帧文法/批次文法/截断批次形态）+ 本刀消费期实测钉值（逐断言注记）。
//!
//! 对拍面：①读侧 `replay::parse` 全链（经终态头重建）对真档块字节全量走通；
//! ②记录侧 Recorder 重建流与真档可对合面（周期帧字节级/读回同形）+形态差
//! 如实断言；③三档间演化（同图不同时长块增长）。差异清单回写 e0214.md 档尾
//! 增补节（0x1b 触发·块界驱动站点未证口径维持，不写猜测对齐）。

mod common;

use std::path::Path;

use common::sha256;
use war3::replay::{
    next_batch, parse, walk_frames, Recorder, HEADER_PREFIX, KIND_TFT, MAGIC_PX3W, VERSION,
};
use war3::save::crc32;

const CORPUS_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/experiments/e0230-rt"
);

/// 三档身份与钉值总表（本刀消费期实测；sha256 锁语料身份）。
struct CorpusRow {
    file: &'static str,
    sha256: &'static str,
    len: usize,
    /// 逐块 (csize, usize)。
    blocks: &'static [(u16, u16)],
    /// 逐块 (entry_crc16, data_crc16)。
    crcs: &'static [(u16, u16)],
    /// 尾部 11B 周期链 (count, first, 链后截尾字节数)。
    tail_chain: (usize, usize, usize),
    /// 链内 `1f|02 00|6d 00` / `…|6e 00` 帧计数。
    tail_6d6e: (usize, usize),
    /// 链首周期 11B（字节锚）。
    chain_first: [u8; 11],
}

const ROWS: &[CorpusRow] = &[
    CorpusRow {
        file: "runA-vis2-TempReplay.w3g",
        sha256: "310e9c0e1a6682811941f5025609abe88d054a183c6b4fcb3408962123e846a2",
        len: 4419,
        blocks: &[(4343, 8192)],
        crcs: &[(0x4763, 0xb1f1)],
        tail_chain: (6, 8124, 2),
        tail_6d6e: (3, 3),
        chain_first: [
            0x1f, 0x02, 0x00, 0x6e, 0x00, 0x22, 0x04, 0x3b, 0x66, 0x9c, 0x33,
        ],
    },
    CorpusRow {
        file: "runA2-TempReplay.w3g",
        sha256: "88f823003147bb99e780788a786367143aea69d862f0c34c884396e0d98965a3",
        len: 8711,
        blocks: &[(4294, 8192), (4333, 8192)],
        crcs: &[(0x5de7, 0x3991), (0x87fb, 0x429f)],
        tail_chain: (21, 16150, 3),
        tail_6d6e: (13, 8),
        chain_first: [
            0x1f, 0x02, 0x00, 0x6e, 0x00, 0x22, 0x04, 0x8c, 0x4f, 0x71, 0x5c,
        ],
    },
    CorpusRow {
        file: "runA3-TempReplay.w3g",
        sha256: "b10b64eb48c111234099290fda0d33847cdf4898940f3d5d64f43fc79453ebac",
        len: 8801,
        blocks: &[(4405, 8192), (4312, 8192)],
        crcs: &[(0x9269, 0x1d9b), (0x17cf, 0xcda5)],
        tail_chain: (9, 16283, 2),
        tail_6d6e: (6, 3),
        chain_first: [
            0x1f, 0x02, 0x00, 0x6d, 0x00, 0x22, 0x04, 0x11, 0x5e, 0xf6, 0x03,
        ],
    },
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 读档+身份门（语料在仓 git 管理，缺席即硬失败——与 LastReplay skip 门
/// 不同类：本三档为长期语料非运行期观测遗留物）。
fn corpus(row: &CorpusRow) -> Vec<u8> {
    let path = Path::new(CORPUS_DIR).join(row.file);
    let data = std::fs::read(&path)
        .unwrap_or_else(|e| panic!("缺语料 {}（evidence/experiments/e0230-rt）：{e}", row.file));
    assert_eq!(data.len(), row.len, "{} 文件长漂移", row.file);
    assert_eq!(
        hex(&sha256(&data)),
        row.sha256,
        "{} 身份漂移（新身份须先登记）",
        row.file
    );
    data
}

/// 中间态块走读（E-0230 采集面）：头 0x44B 零预留 → 块段自 0x44 起逐块
/// {8B 目录项 + csize B 数据} 至文件尾（块序=FUN_6f2f2240 读侧门族，头门
/// 不参与）。返回逐块 (csize, usize)；走读游标钉精确尾。
fn temp_block_entries(data: &[u8], row: &CorpusRow) -> Vec<(u16, u16)> {
    let mut off = 0x44usize;
    let mut out = Vec::new();
    while off + 8 <= data.len() {
        let c = u16::from_le_bytes([data[off], data[off + 1]]);
        let u = u16::from_le_bytes([data[off + 2], data[off + 3]]);
        assert!(c != 0 && u != 0 && u >= c, "中间态目录项尺寸门 @{off:#x}");
        assert!(off + 8 + c as usize <= data.len(), "块数据越界 @{off:#x}");
        out.push((c, u));
        off += 8 + c as usize;
    }
    assert_eq!(off, data.len(), "精确尾（无尾随字节）");
    assert_eq!(out.len(), row.blocks.len(), "块数与钉值表一致");
    out
}

/// 终态容器重建：在中间态头区写入头落盘序终值（FUN_6f2f2c40 域族——
/// pos=尾位置/field28=展开量合计/块数/CRC 清零窗），块段原样保留。
///
/// 重建参数注记：magic=PX3W、build=0x17ab|旗标位——LastReplay（唯一实测
/// 终态头）位形；三档头未回写，两域真值未采（运行期 FUN_6f30e2b0() 未采样）。
/// parse 对两域无门，重建值不构成对真档值的断言。
fn rebuild_final_container(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    let mut csum_len = 0usize;
    let mut usum = 0u32;
    let mut n = 0u32;
    let mut off = 0x44usize;
    while off + 8 <= data.len() {
        let c = u16::from_le_bytes([data[off], data[off + 1]]);
        let u = u16::from_le_bytes([data[off + 2], data[off + 3]]);
        csum_len += 8 + c as usize;
        usum += u as u32;
        n += 1;
        off += 8 + c as usize;
    }
    let mut h = [0u8; 0x44];
    h[..0x1c].copy_from_slice(&HEADER_PREFIX);
    fn put(h: &mut [u8; 0x44], o: usize, v: u32) {
        h[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    put(&mut h, 0x1c, KIND_TFT);
    put(&mut h, 0x20, data.len() as u32);
    put(&mut h, 0x24, 1);
    put(&mut h, 0x28, usum);
    put(&mut h, 0x2c, n);
    put(&mut h, 0x30, MAGIC_PX3W);
    put(&mut h, 0x34, VERSION);
    put(&mut h, 0x38, 0x8000_17ab);
    put(&mut h, 0x3c, 0);
    let crc = crc32(&h); // +0x40 清零窗
    put(&mut h, 0x40, crc);
    out[..0x44].copy_from_slice(&h);
    assert_eq!(csum_len + 0x44, data.len());
    out
}

/// 三档中间态形态：头区 0x44B 全零（FUN_6f2f3050 开档头空间预留、头落盘④
/// 在终点带——runA/A2 为对局自然结束结算态采集，头仍零=头回写挂在采集时刻
/// 之后〔进程未退/终点带未走，细粒度时序未证沿留 e0214 阻塞#3〕）+块段
/// 精确尾+严格读侧拒（Prefix 门=中间态非终态容器的读侧证明）。
#[test]
fn corpus_identity_and_intermediate_header() {
    for row in ROWS {
        let data = corpus(row);
        // 头区 0x44B 全零（三档一致）。
        assert!(
            data[..0x44].iter().all(|&b| b == 0),
            "{} 头区非全零——中间态形态漂移",
            row.file
        );
        // 严格读侧对中间态即拒：头前缀门（FUN_6f2f2600 门序第一门）。
        assert_eq!(
            parse(&data),
            Err(war3::replay::W3gError::Prefix),
            "{} 中间态须被严格读侧拒",
            row.file
        );
        // 块走读：块数/csize/usize 与钉值表逐项等值 + 精确尾。
        let entries = temp_block_entries(&data, row);
        assert_eq!(entries, row.blocks.to_vec(), "{} 块目录钉值", row.file);
        assert_eq!(
            data.len(),
            0x44 + row
                .blocks
                .iter()
                .map(|&(c, _)| 8 + c as usize)
                .sum::<usize>(),
            "{} 文件长=0x44+Σ(8+csize)",
            row.file
        );
    }
}

/// 读侧全链（经终态头重建）：头 CRC 清零窗复算+块目录双 crc16 复算（真档
/// 字节）+尺寸门+zlib 流段展开满 usize——`parse` 全门对三档真档块字节
/// 全量走通；逐块 csize/usize/双 crc16 钉值。
#[test]
fn rebuilt_header_full_parse_chain() {
    for row in ROWS {
        let data = corpus(row);
        let rebuilt = rebuild_final_container(&data);
        // 重建=头区替换，块段原样（长度不变、块段逐字节等值）。
        assert_eq!(rebuilt.len(), data.len());
        assert_eq!(&rebuilt[0x44..], &data[0x44..], "块段原样保留");
        let r = parse(&rebuilt).unwrap_or_else(|e| panic!("{} 重建终态解析：{e}", row.file));
        // 头字段（pos/field28/块数=重建算式回读；其余=重建参数回读）。
        assert_eq!(r.header.kind, KIND_TFT);
        assert_eq!(r.header.sub_kind, 1);
        assert_eq!(r.header.data_pos as usize, row.len, "pos=尾位置=原档长");
        assert_eq!(
            r.header.field28 as usize,
            row.blocks.iter().map(|&(_, u)| u as usize).sum::<usize>(),
            "field28=展开量合计"
        );
        assert_eq!(r.header.n_blocks as usize, row.blocks.len());
        assert_eq!(r.header.magic, MAGIC_PX3W, "重建参数回读（非真档值断言）");
        assert_eq!(r.header.version, VERSION);
        assert_eq!(r.header.build, 0x8000_17ab, "重建参数回读（非真档值断言）");
        // 逐块：尺寸/压缩态/双 crc16 钉值/zlib 流头尾/展开满量。
        assert_eq!(r.blocks.len(), row.blocks.len());
        for (i, (&(c, u), &(ecr, dcr))) in row.blocks.iter().zip(row.crcs).enumerate() {
            let b = &r.blocks[i];
            assert_eq!(
                (b.entry.c_size, b.entry.u_size),
                (c, u),
                "{} 块{i} 尺寸",
                row.file
            );
            assert_eq!(b.entry.u_size, 8192, "{} 块{i} 块宽 8192 定值", row.file);
            assert!(!b.entry.is_stored(), "{} 块{i} 压缩态", row.file);
            assert_eq!(
                (b.entry.entry_crc16, b.entry.data_crc16),
                (ecr, dcr),
                "{} 块{i} 双 crc16 钉值（parse 内复算已过）",
                row.file
            );
            assert_eq!(&b.data[..2], &[0x78, 0x01], "{} 块{i} zlib 流头", row.file);
            assert_eq!(
                &b.data[b.data.len() - 4..],
                &[0x00, 0x00, 0xff, 0xff],
                "{} 块{i} 尾=Z_SYNC_FLUSH 空存储块段",
                row.file
            );
            let plain = b
                .plain()
                .unwrap_or_else(|e| panic!("{} 块{i} 展开：{e}", row.file));
            assert_eq!(plain.len(), u as usize, "{} 块{i} 展开满 usize", row.file);
        }
    }
}

/// 记录流面：块=zlib 压缩分段（8192 明文一段）**非记录边界**——记录跨块界
/// 切开延续（runA2：0x1f 帧头切半于 8192；runA3：0x22 记录体切开）；块 0
/// 明文首记录=子码 0x10 游戏信息族（携 "WorldEdit" 串+UTF-8 游戏名，与
/// E-0230 事实③ DAT_6fbe5250 复现同源；0x10 记录体 schema 未证=E-0219
/// 未决③，walk_frames 域外即止）；变长 0x1f 帧（N=0x14）真档锚。
#[test]
fn block0_game_info_and_stream_continuity() {
    let plains: Vec<Vec<u8>> = ROWS
        .iter()
        .map(|row| {
            let data = corpus(row);
            let rebuilt = rebuild_final_container(&data);
            parse(&rebuilt)
                .unwrap()
                .blocks
                .iter()
                .map(|b| b.plain().unwrap())
                .collect::<Vec<_>>()
                .concat()
        })
        .collect();
    // 块 0 首 16B 钉值：0x10 子码 + "WorldEdit\0"（三档同值）。
    let head16 = [
        0x10, 0x01, 0x00, 0x00, 0x00, 0x01, b'W', b'o', b'r', b'l', b'd', b'E', b'd', b'i', b't',
        0x00,
    ];
    for (p, row) in plains.iter().zip(ROWS) {
        assert_eq!(&p[..16], &head16, "{} 块 0 首记录子码 0x10", row.file);
        // walk_frames 从块 0 明文 0 起：首子码非 0x1e/0x1f → 域外即止（不猜）。
        assert!(
            walk_frames(p, 0).is_empty(),
            "{} 块 0=游戏信息块，外层文法域外即止",
            row.file
        );
    }
    // 同图证据：块 0 明文前 64B 三档逐字节互等（同会话参数的记录流起点稳定）。
    assert_eq!(plains[0][..64], plains[1][..64], "runA vs runA2 块 0 前缀");
    assert_eq!(plains[0][..64], plains[2][..64], "runA vs runA3 块 0 前缀");

    // 跨块界连续（runA2）：块 0 末 2B+块 1 首 9B=完整 0x1f 周期帧头切半+载荷
    // +0x22 记录（帧头 `1f 02` 在块 0，`00`+载荷+0x22 记录在块 1）。
    let (p0, p1) = (&plains[1][..8192], &plains[1][8192..]);
    assert_eq!(&p0[8190..], &[0x1f, 0x02], "runA2 块 0 尾=帧头前 2B");
    assert_eq!(
        &p1[..9],
        &[0x00, 0x6d, 0x00, 0x22, 0x04, 0x96, 0x50, 0x9e, 0xbe],
        "runA2 块 1 头=帧头尾 1B+载荷+0x22 记录 6B"
    );
    // 跨块界连续（runA3）：0x22 记录 6B 被块界切为 3B+3B。
    let (p0, p1) = (&plains[2][..8192], &plains[2][8192..]);
    assert_eq!(
        &p0[8189..],
        &[0x22, 0x04, 0xe5],
        "runA3 块 0 尾=0x22 记录前 3B"
    );
    assert_eq!(
        &p1[..3],
        &[0x2b, 0x8a, 0x17],
        "runA3 块 1 头=0x22 记录后 3B"
    );

    // 变长 0x1f 帧真档锚（runA2 流 @8201，块 1 明文 @9）：N=0x14=20B 载荷；
    // 帧尾 8224 处子码 0x22 → walk 域外止。
    let s = &plains[1];
    let frames = walk_frames(s, 8201);
    assert_eq!(frames.len(), 1, "单帧后 0x22 域外止");
    let (h, pay, end) = &frames[0];
    assert_eq!((h.subcode, h.payload_len), (0x1f, Some(0x14)));
    assert_eq!(pay.len, 0x14);
    assert_eq!(*end, 8201 + 3 + 0x14);
    assert_eq!(s[*end], 0x22, "帧尾=0x22 记录（游戏信息族续流）");
    assert_eq!(
        pay.bytes,
        &[
            0x00, 0x00, 0x01, 0x0f, 0x00, 0x10, 0x42, 0x00, 0x61, 0x65, 0x70, 0x68, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff
        ][..],
        "变长帧载荷钉值"
    );
}

/// 尾部 11B 周期链机械计数：周期形 `1f 02 00 (6d|6e) 00 22 04 ??×4`（0x1f
/// 帧 N=2 截断批次载荷+0x22 记录 6B——E-0219 定谳②截断批次形态三档泛化；
/// LastReplay 单点样本的族形态）。链长/6d·6e 分布/链后截尾字节数钉值。
#[test]
fn tail_cycle_chain_counts() {
    fn is_cycle(s: &[u8], p: usize) -> bool {
        p + 11 <= s.len()
            && s[p] == 0x1f
            && s[p + 1] == 0x02
            && s[p + 2] == 0x00
            && (s[p + 3] == 0x6d || s[p + 3] == 0x6e)
            && s[p + 4] == 0x00
            && s[p + 5] == 0x22
            && s[p + 6] == 0x04
    }
    for row in ROWS {
        let data = corpus(row);
        let rebuilt = rebuild_final_container(&data);
        let s: Vec<u8> = parse(&rebuilt)
            .unwrap()
            .blocks
            .iter()
            .map(|b| b.plain().unwrap())
            .collect::<Vec<_>>()
            .concat();
        // 链尾：自尾向前的首个完整周期位；链长=11B 步进倒推。
        let last = (0..=s.len().saturating_sub(11))
            .rev()
            .find(|&p| is_cycle(&s, p))
            .unwrap_or_else(|| panic!("{} 尾部无周期形", row.file));
        let mut first = last;
        while first >= 11 && is_cycle(&s, first - 11) {
            first -= 11;
        }
        let count = (last - first) / 11 + 1;
        let (expect_count, expect_first, expect_trailing) = row.tail_chain;
        assert_eq!(
            (count, first, s.len() - (last + 11)),
            (expect_count, expect_first, expect_trailing),
            "{} 尾部周期链 (链长,链首,链后截尾)",
            row.file
        );
        // 链首周期 11B 字节锚。
        assert_eq!(
            &s[first..first + 11],
            &row.chain_first,
            "{} 链首周期",
            row.file
        );
        // 6d/6e 帧分布（周期内载荷字节直接判）。
        let (mut n6d, mut n6e) = (0, 0);
        for k in 0..count {
            match s[first + k * 11 + 3] {
                0x6d => n6d += 1,
                0x6e => n6e += 1,
                _ => unreachable!("周期形已判"),
            }
        }
        assert_eq!((n6d, n6e), row.tail_6d6e, "{} 6d/6e 帧分布", row.file);
        // 链后截尾=0x1f 帧头前缀（记录中段截断——残量在未落盘的下一块缓冲）。
        assert!(
            s[last + 11..].starts_with(&[0x1f, 0x02]),
            "{} 链后截尾=0x1f 帧头前缀",
            row.file
        );
        // 周期帧走查（产品面）：链首 0x1f 帧单帧读出，载荷=截断批次 2B。
        let frames = walk_frames(&s, first);
        assert_eq!(frames.len(), 1, "单帧后 0x22 域外止");
        let (h, pay, end) = &frames[0];
        assert_eq!(h.subcode, 0x1f);
        assert_eq!(h.payload_len, Some(2));
        assert_eq!(pay.len, 2);
        assert_eq!(*end, first + 5);
        assert!(
            next_batch(pay.bytes, 0).is_none(),
            "{} 2B 载荷=截断批次（批次头 3B 不齐→泵探测跳过，E-0219 定谳②）",
            row.file
        );
    }
}

/// 记录侧对合面（Recorder 产品面 × 真档流）：0x1f 周期帧以 `push_frame`
/// 复刻（载荷=真档截断批次 2B 形态；`push_command_batch` 无法产 2B 截断
/// 批次——那是引擎泵探测窗口形态，产品面不伪造），重建流帧字节与真档
/// 链首帧逐字节同；读回 walk/next_batch 同形。形态差如实断言：产品块
/// 存储态（deflate 泵 UNPROVEN 未实现）vs 真档块压缩态；真档流含 0x10/0x22
/// 等子码记录 vs Recorder 写入门拒（UnprovenFrame——不伪造块 0 游戏信息块
/// 的产品边界与真档实锤对合）。
#[test]
fn recorder_frame_domain_alignment() {
    let data = corpus(&ROWS[1]); // runA2（链最长档）
    let rebuilt = rebuild_final_container(&data);
    let s: Vec<u8> = parse(&rebuilt)
        .unwrap()
        .blocks
        .iter()
        .map(|b| b.plain().unwrap())
        .collect::<Vec<_>>()
        .concat();
    let real = walk_frames(&s, ROWS[1].tail_chain.1);
    assert_eq!(real.len(), 1);
    let (rh, rpay, _) = &real[0];
    assert_eq!(rh.subcode, 0x1f);
    assert_eq!(rpay.len, 2);
    assert!(
        rpay.bytes == [0x6d, 0x00] || rpay.bytes == [0x6e, 0x00],
        "真档周期帧载荷=截断批次形态"
    );

    // Recorder 复刻：同一载荷字节 → 重建帧与真档帧逐段全等。
    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, true)
        .expect("开录（0x1b 触发门）");
    rec.push_frame(0x1f, rpay.bytes).expect("周期帧复刻");
    rec.push_frame(0x1f, rpay.bytes).expect("第二帧（双帧链）");
    rec.seal_block().expect("封块");
    let outcome = rec.finish().expect("收尾（头落盘+落位占位）");
    let r = parse(&outcome.bytes).expect("严格读侧接受重建流");
    // 块目录形态差：产品块存储态 vs 真档块压缩态（如实断言非对齐目标）。
    assert!(
        r.blocks[0].entry.is_stored(),
        "产品面存储态（deflate 泵沿留）"
    );
    let plain = r.blocks[0].plain().unwrap();
    let mine = walk_frames(&plain, 0);
    assert_eq!(mine.len(), 2);
    for (m, _, _) in &mine {
        assert_eq!(m.subcode, rh.subcode);
        assert_eq!(m.payload_len, rh.payload_len);
    }
    assert_eq!(mine[0].1.bytes, rpay.bytes, "帧载荷与真档逐字节同");
    assert_eq!(mine[1].1.bytes, rpay.bytes);
    // 帧字节级：重建流=真档周期帧形 `1f 02 00 6d/6e 00` 两次。
    assert_eq!(
        plain,
        [0x1f, 0x02, 0x00, rpay.bytes[0], rpay.bytes[1]]
            .iter()
            .chain([0x1f, 0x02, 0x00, rpay.bytes[0], rpay.bytes[1]].iter())
            .copied()
            .collect::<Vec<u8>>()
    );
    // 读回批次面与真档同形：2B 载荷=截断批次（next_batch None）。
    assert!(next_batch(mine[0].1.bytes, 0).is_none());
    // 写入门：真档流存在的 0x10/0x22 子码帧=产品面拒（不伪造边界）。
    assert_eq!(
        rec_begin_and_push(0x22),
        Err(war3::replay::RecordError::UnprovenFrame(0x22)),
        "0x22 记录（真档周期链成员）写序未证→拒"
    );
    assert_eq!(
        rec_begin_and_push(0x10),
        Err(war3::replay::RecordError::UnprovenFrame(0x10)),
        "0x10 记录（真档块 0 首记录）写序未证→拒"
    );
}

/// 0x1b 触发门复核（真档开录语义=FUN_6f3098d0 命令字节 0x1b；口径维持
/// 未证面=触发时序未运行期观察，产品面只复刻门形）。
fn rec_begin_and_push(subcode: u8) -> Result<(), war3::replay::RecordError> {
    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, true)?;
    rec.push_frame(subcode, &[0x6d, 0x00])
}

/// 三档间演化（同图不同时长）：块数 1→2→2、明文总量 8192→16384→16384、
/// csize 表演化；块宽恒 8192（记录期块界=明文满块即封——尾块部分量只在
/// 终态容器出现〔LastReplay blk1 3360/8192〕，中间态满块=块界驱动站点
/// 〔e0214 未决①〕的 byte 形态数据点，站点静态未锚维持未决）。
#[test]
fn evolution_across_runs() {
    let specs = [
        (ROWS[0].file, 1usize, 8192usize),
        (ROWS[1].file, 2, 16384),
        (ROWS[2].file, 2, 16384),
    ];
    for (row, (name, n_blocks, plain_total)) in ROWS.iter().zip(specs) {
        assert_eq!(row.file, name);
        assert_eq!(row.blocks.len(), n_blocks, "{name} 块数演化");
        let usum: usize = row.blocks.iter().map(|&(_, u)| u as usize).sum();
        assert_eq!(usum, plain_total, "{name} 明文总量=Σusize");
        // 尾部周期链长度与对局时长同向（6/21/9——runA 短局、A2 录制器拖慢局
        // 流量最大、A3 强杀局）。
        assert!(row.tail_chain.0 > 0);
    }
    // 中间态全部块 usize=8192 满块（无部分量尾块——与 LastReplay 终态对照）。
    assert!(
        ROWS.iter()
            .all(|r| r.blocks.iter().all(|&(_, u)| u == 8192)),
        "中间态块宽恒 8192"
    );
    // csize 演化表（数值登记，无单调断言——压缩量随命令流内容非严格时长单调）。
    let csizes: Vec<Vec<u16>> = ROWS
        .iter()
        .map(|r| r.blocks.iter().map(|&(c, _)| c).collect())
        .collect();
    assert_eq!(csizes, vec![vec![4343], vec![4294, 4333], vec![4405, 4312]]);
}
