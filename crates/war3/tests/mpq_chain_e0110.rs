//! E-0110 证据检查：Storm 档案链生命周期写侧产品化（E-0098 主契约落 Rust）。
//!
//! 期望值来源：docs/evidence/e0098.md + evidence/summaries/e0098-storm-chain-life.txt
//! （断言 102/102）+ docs/evidence/e0044.md（0x20af0 插入段/266 入口段/293 全量/
//! Game.dll 开档参数普查/覆盖方向）+ docs/evidence/e0007.md（文件密钥公式）。
//! 真档对合：挂载读 == `Archive::read_file`（E-0006/E-0043 产品面）字节级一致。
//! 语料缺失=红不跳过；合成用例按登记字节事实直接构造（lookup 批 G 同口径）。

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use war3::mpq::chain::{
    ArchiveChain, ArchiveRec, BlockSlot, OpenedFile, HANDLE_INVALID, HEADER_BUF_CAP,
    LAST_ERROR_INVALID_PARAM, MOUNT_BUF_CAP, NESTED_BUF_CAP,
};
use war3::mpq::lookup::{
    LAST_ERROR_BLOCK_REJECTED, LAST_ERROR_FILE_NOT_FOUND, LOCAL_CHECK_RELATIVE, QUERY_FLAG_STREAM,
};
use war3::mpq::{Archive, BlockEntry, FLAG_FIX_KEY};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);
const WAR3X_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/War3x.mpq"
);
const WAR3PATCH_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/War3Patch.mpq"
);

const TOC: &[u8] = b"UI\\FrameDef\\FrameDef.toc";
const WAR3SKINS: &[u8] = b"UI\\war3skins.txt";

fn corpus() -> PathBuf {
    let p = PathBuf::from(CORPUS);
    assert!(p.exists(), "缺基准语料目录 {CORPUS}");
    p
}

/// 0x1f850 相对路本地检查要求 gamedir 以分隔符结尾（resolve_local 直拼）。
fn gamedir() -> PathBuf {
    corpus().join("")
}

// ---------------------------------------------------------------------------
// 0x221e0 开关计数器 + 0x22220 模式 setter
// ---------------------------------------------------------------------------

/// 0x221e0：arg2==0 → +1（sete@0x221fb → lea eax,[eax*2-1]@0x221fe → add@0x22205），
/// 否则 −1；恒返 1（ret 0x8）。
#[test]
fn switch_counter_plus_minus_one() {
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("war3.mpq 开档失败");
    assert!(ch.switch_counter(0, 0), "0x221e0 恒返 1");
    assert_eq!(ch.archives[0].switch_counter, 1, "arg2==0 → +1");
    assert!(ch.switch_counter(0, 1));
    assert_eq!(ch.archives[0].switch_counter, 0, "arg2!=0 → −1");
    // 0x1f850 jg 语义：正计数 → skip（E-0093 Node::skip 的写方）。
    assert!(ch.switch_counter(0, 0));
    let views = ch.node_views();
    assert!(views[0].skip, "+0x258 有符号 >0 → 0x1f8c8 jg 跳过");
}

/// 0x22220：`[0x1504c44c]=arg1`（0x22226），ret 0x4 恒 1。
#[test]
fn mode_setter_writes_global() {
    let mut ch = ArchiveChain::new();
    assert!(ch.set_mode_global(3));
    assert_eq!(ch.mode_global, 3);
}

// ---------------------------------------------------------------------------
// 0x20af0 降序插入（E-0044 插入段 0x20d7a..0x20deb：jle 停、等键新前旧后）
// ---------------------------------------------------------------------------

#[test]
fn chain_insert_descending_and_equal_keys() {
    let mut ch = ArchiveChain::new();
    // 合成建档（+0/+4 链域清零=0x22c07/0x22c0d 形）只测链序，不涉卷。
    for (name, key) in [("a", 8i32), ("b", 1), ("c", 0), ("d", 1)] {
        let id = ch.archives.len();
        ch.archives.push(ArchiveRec::new_zeroed(
            name.as_bytes().to_vec(),
            key,
            PathBuf::new(),
        ));
        assert!(ch.chain_insert(id), "0x20af0 恒返 1");
    }
    // 等键 d(1) 插在 b(1) 之前（新前旧后）；键值降序=查找优先序（E-0044 覆盖方向②⑤）。
    let order: Vec<i32> = ch.order.iter().map(|&i| ch.archives[i].key).collect();
    assert_eq!(order, [8, 1, 1, 0], "降序 + 等键新前旧后");
}

// ---------------------------------------------------------------------------
// 266 基准开档（真档 war3.mpq；字段写序 E-0098 §2）
// ---------------------------------------------------------------------------

#[test]
fn open_base_266_field_write_order() {
    let mut ch = ArchiveChain::new();
    // 入口门：空名 → 0x57（E-0044 入口段 0x22864）。
    assert_eq!(
        ch.open_archive(b"", 0, 0).unwrap_err().last_error,
        LAST_ERROR_INVALID_PARAM
    );
    let id = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0b0110)
        .expect("war3.mpq 开档失败");
    let rec = &ch.archives[id];
    assert_eq!(rec.key, 0, "+0x118=arg2（插入序键）");
    assert!(rec.flag_bit1, "+0x110=(flags>>1)&1 @0x22a01");
    assert!(rec.flag_bit2, "+0x114=(flags>>2)&1 @0x22a1d");
    assert_eq!(rec.archive_pos, 0, "+0x130=0 @0x22a36");
    assert_eq!(
        rec.file_size, 451_831_950,
        "+0x134=GetFileSize @0x22a4e（war3.mpq 实测大小）"
    );
    assert_eq!(rec.header_buf_cap, HEADER_BUF_CAP, "+0x138=0x1050 @0x22a30");
    assert_eq!(rec.switch_counter, 0, "+0x258=0 @0x22a57");
    assert_eq!(ch.order, [id], "0x20af0 入链（0x22a61）");
    assert_ne!(
        rec.os_handle, HANDLE_INVALID,
        "CreateFileA 句柄（模型替身）"
    );
    // 卷读面互证（E-0006）：FrameDef.toc 可抽取。
    let toc = ch.archives[id]
        .volume
        .as_mut()
        .unwrap()
        .read_file(&ch.crypt, TOC)
        .expect("FrameDef.toc 抽取失败");
    assert!(!toc.is_empty());
}

// ---------------------------------------------------------------------------
// 268 三出口（真档挂载 + 本地盘 + miss）
// ---------------------------------------------------------------------------

/// MPQ 命中挂载：字段写序逐点 + 密钥公式（E-0007 同源）+ 父卷 +0x148 inc + 回调对。
#[test]
fn open_file_268_mpq_mount_write_order() {
    let mut ch = ArchiveChain::new();
    let vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    // 回调对（0x23041-0x23052）：出口合流 LeaveCS 后 ebx!=0（成功）才调。
    let fired = Rc::new(Cell::new(0u32));
    let sink = fired.clone();
    ch.callback = Some(Box::new(move |name, _cookie| {
        assert!(name.starts_with(b"UI\\"));
        sink.set(sink.get() + 1);
    }));
    let opened = ch.open_file(TOC, 0, &gamedir()).expect("268 挂载失败");
    let OpenedFile::ArchiveHit {
        stream_handle: None,
        filerec: Some(fid),
    } = opened
    else {
        panic!("268 应走 MPQ 挂载出口，得 {opened:?}");
    };
    assert_eq!(fired.get(), 1, "成功路径回调恰一次（0x23052）");
    let f = &ch.files[fid];
    let vol_rec = &ch.archives[vol];
    let a = vol_rec.volume.as_ref().unwrap();
    let (_, bi) = a.find(&ch.crypt, TOC).expect("TOC 探查失败");
    let block = a.block_table[bi as usize];
    // basename 密钥（0x22ed6/0x22ee6 strrchr + HashString(basename,3) + 0x20000 门控）。
    let base = war3::mpq::base_name(TOC);
    let expect_key = if block.flags & FLAG_FIX_KEY != 0 {
        block
            .offset
            .wrapping_sub(vol_rec.archive_pos)
            .wrapping_add(ch.crypt.hash_string(base, 3))
            ^ block.real_size
    } else {
        ch.crypt.hash_string(base, 3)
    };
    assert_eq!(f.file_key, expect_key, "+0x11c 文件密钥（E-0007 同源）");
    // 扇区数 (real−1+sector)/sector @0x22f46。
    let sector = a.sector_size();
    assert_eq!(
        f.sector_count,
        block.real_size.wrapping_sub(1).wrapping_add(sector) / sector
    );
    // 扇区表 0xff00 门控：偏移项 4*(n+1) @0x22f48。
    let tbl = f
        .sector_table
        .as_ref()
        .expect("TOC 为 0x200 族，必有扇区表");
    assert_eq!(tbl.len(), f.sector_count as usize + 1, "+0x12c 表长 n+1 项");
    assert!(
        tbl.windows(2).all(|w| w[0] <= w[1]),
        "偏移项单调（读切片一致性由字节级对合用例背书）"
    );
    assert_eq!(f.os_handle, HANDLE_INVALID, "+0x110=-1 @0x22fd2");
    assert_eq!(f.refcount, 1, "+0x144=1 @0x22ff5");
    assert_eq!(f.buf_cap, MOUNT_BUF_CAP, "+0x138=0x1000 @0x22fed");
    assert_eq!(
        f.stream_state, 1,
        "+0x150=1 @0x2301a（流式标签非指针，E-0048 未决①）"
    );
    assert!(
        !f.stream_gate,
        "+0x14c：ext18=0 → 0（0x22fff/0x23007/0x2300e 门控）"
    );
    assert_eq!(f.volume, Some(vol), "+0x114=父卷 @0x22f9f");
    let slot = f.block.as_ref().unwrap();
    assert_eq!(
        slot.index, bi,
        "+0x118=父 block 表项 @0x22fdc（E-0044 未决②）"
    );
    assert_eq!(slot.entry, block, "block 表项字节一致");
    assert_eq!(vol_rec.mount_refs, 1, "inc [父卷+0x148] @0x23024");
}

/// +0x14c 门控极性（0x22fff `cmp [block+0x18],0` → 0x23007 `cmovne eax,[0x1505771c]`
/// → 0x2300e）：ext18=0 恒 0；ext18!=0 取全局值。
#[test]
fn open_file_268_stream_gate_polarity() {
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    ch.stream_global = true;
    let opened = ch.open_file(TOC, 0, &gamedir()).expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(f1), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    assert!(!ch.files[f1].stream_gate, "ext18=0 → 门关（即使全局=1）");
    // ext18!=0：cmovne 取 [0x1505771c]（装配层给值——写方未决）。
    let opened = ch
        .open_file_with_block_ext(TOC, 0, &gamedir(), 1)
        .expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(f2), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    assert!(ch.files[f2].stream_gate, "ext18!=0 ∧ 全局=1 → 门开");
    ch.stream_global = false;
    let opened = ch
        .open_file_with_block_ext(TOC, 0, &gamedir(), 1)
        .expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(f3), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    assert!(!ch.files[f3].stream_gate, "ext18!=0 ∧ 全局=0 → 门关");
}

/// 本地盘出口（ret 2 系）：非流式 → FILEREC（+0x8/+0x10c/+0x110=柄/+0x144=1/
/// +0x14c=0）；流式（bit2）→ 句柄直出；miss → SetLastError(2)。
#[test]
fn open_file_268_local_disk_and_miss() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    let _vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    // 本地盘门（0x1f850 bit0 相对路）：探针文件临时落语料目录。
    let tmp = corpus().join("_e0110_local_probe.txt");
    std::fs::write(&tmp, b"probe").expect("写探针文件失败");
    let name = b"_e0110_local_probe.txt".to_vec();
    let opened = ch.open_file(&name, LOCAL_CHECK_RELATIVE, &dir);
    let OpenedFile::LocalDisk {
        stream_handle: None,
        filerec: Some(fid),
    } = opened.expect("本地盘命中失败")
    else {
        panic!("非流式本地盘应产 FILEREC");
    };
    let _ = std::fs::remove_file(&tmp);
    let f = &ch.files[fid];
    // +0x8 = 规范化路径（0x1f850 本地盘出参直拼；只断含探针名，绝对前缀属运行期）。
    assert!(
        f.path
            .as_deref()
            .is_some_and(|p| p.ends_with(name.as_slice())),
        "+0x8 应为含探针名的规范化路径，得 {:?}",
        f.path
    );
    assert!(f.path_helper.is_some(), "+0x10c=0x3a810 助手 @0x22e35");
    assert_ne!(f.os_handle, HANDLE_INVALID, "+0x110=实柄");
    assert_eq!(f.refcount, 1, "+0x144=1 @0x22e51");
    assert!(!f.stream_gate, "+0x14c=0 @0x22e5b");
    // 流式（flags bit2=0x4）→ 句柄直出。
    std::fs::write(&tmp, b"probe").expect("重写探针文件失败");
    let opened = ch.open_file(&name, LOCAL_CHECK_RELATIVE | QUERY_FLAG_STREAM, &dir);
    let _ = std::fs::remove_file(&tmp);
    let OpenedFile::LocalDisk {
        stream_handle: Some(_),
        filerec: None,
    } = opened.expect("流式本地盘失败")
    else {
        panic!("流式本地盘应句柄直出");
    };
    // miss：链尽 SetLastError(2)。
    let err = ch
        .open_file(b"no\\such\\file.qmp", LOCAL_CHECK_RELATIVE, &dir)
        .unwrap_err();
    assert_eq!(err.last_error, LAST_ERROR_FILE_NOT_FOUND);
}

// ---------------------------------------------------------------------------
// 293：0x1ff00 拒收 / 嵌套 ARCHIVEREC 写序 / 本地盘重开 / mode 派生
// ---------------------------------------------------------------------------

/// 拒收：真档 TOC（压缩族）经 293 → 268 挂载 → `[block+0xc]&0x1ff00` 非零 →
/// 0x21610 关 + SetLastError(0x3ee) @0x22cf4-0x22cf9。
#[test]
fn reopen_293_rejects_compressed_nested() {
    let mut ch = ArchiveChain::new();
    let _vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let (_, bi) = ch.archives[0]
        .volume
        .as_ref()
        .unwrap()
        .find(&ch.crypt, TOC)
        .expect("TOC 探查失败");
    assert_ne!(
        ch.archives[0].volume.as_ref().unwrap().block_table[bi as usize].flags & 0x1_ff00,
        0,
        "TOC 为压缩族（前置条件）"
    );
    let err = ch.reopen_archive(TOC, 0x12, 0, &gamedir()).unwrap_err();
    assert_eq!(
        err.last_error, LAST_ERROR_BLOCK_REJECTED,
        "0x1ff00 非零 → 0x3ee"
    );
    assert_eq!(
        ch.files[0].refcount, 0,
        "0x21610 关旧节点：+0x144 dec @0x21660"
    );
}

/// 嵌套 ARCHIVEREC 写序（0x22bdb..0x22ceb）：合成存储族 block 直接构造
/// （lookup 批 G 同口径的合成法——真档压缩族过不了 0x1ff00 门）。
#[test]
fn nested_archive_from_mount_write_order() {
    let mut ch = ArchiveChain::new();
    let vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    // 造挂载 FILEREC（真档 TOC），再把 block 换成合成存储族（0x80000000）。
    let opened = ch.open_file(TOC, 0, &gamedir()).expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    ch.files[fid].block = Some(BlockSlot {
        index: 0,
        entry: BlockEntry {
            offset: 0x10_0000,
            disk_size: 0x2_0000,
            real_size: 0x2_0000,
            flags: 0x8000_0000,
        },
        ext18: 0,
    });
    let key = 0x12i32;
    let flags = 0b0100u32; // arg3 bit2 → +0x114
    let nid = ch.nested_archive_from_mount(fid, TOC, key, flags);
    let rec = &ch.archives[nid];
    assert_eq!(rec.key, key, "+0x118=arg2 @0x22c75");
    assert_eq!(
        rec.os_handle, ch.archives[vol].os_handle,
        "+0x10c=[卷+0x10c] 共享父卷句柄 @0x22c3f"
    );
    assert_eq!(
        rec.flag_bit1, ch.archives[vol].flag_bit1,
        "+0x110=[卷+0x110] 继承 @0x22c53"
    );
    assert!(rec.flag_bit2, "+0x114=(arg3>>2)&1 @0x22c6c");
    assert_eq!(rec.archive_pos, 0x10_0000, "+0x130=[block+0] @0x22caf");
    assert_eq!(
        rec.file_size,
        0x2_0000u32.wrapping_add(0x10_0000),
        "+0x134=[block+8]+[block+0] @0x22cc0"
    );
    assert_eq!(rec.header_buf_cap, NESTED_BUF_CAP, "+0x138=0x20 @0x22ca1");
    assert_eq!(rec.mount_refs, 1, "+0x148=1 @0x22c7b");
    assert_eq!(rec.parent_file, Some(fid), "+0x14c=父 FILEREC @0x22c85");
    assert_eq!(rec.switch_counter, 0, "+0x258=0 @0x22c62");
    assert!(rec.volume.is_none(), "嵌套表解析=运行期行为，本刀不实现");
    assert_eq!(rec.path, TOC.to_vec(), "+0x8=#501(name)");
    assert_eq!(ch.order.first(), Some(&nid), "0x20af0 入链（键 0x12 最高）");
}

/// 本地盘重开路径：268 本地命中（+0x110=实柄）→ 0x21610 关旧 → 0x1f030 →
/// 266 重开（名/键/flags 直传）。
#[test]
fn reopen_293_reopens_local_disk_file() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    let _vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    // mode 派生需全局 bit0（本地盘门）——[0x1504c44c] 由 0x22220 setter 写。
    ch.set_mode_global(1);
    let tmp = corpus().join("_e0110_reopen.mpq");
    std::fs::write(&tmp, b"MPQ\x1a").expect("写临时档失败");
    let name = b"_e0110_reopen.mpq".to_vec();
    let r = ch.reopen_archive(&name, 5, 0b0110, &dir);
    let _ = std::fs::remove_file(&tmp);
    // 临时文件无 v1 头体：266 开卷失败（bit0=0 不走 0xf 门；SetLastError 未登记）。
    assert!(r.is_err(), "非 MPQ 临时文件应开档失败");
    assert_eq!(
        ch.files[0].refcount, 0,
        "0x21610 关旧 @0x22b72（dec@0x21660）"
    );
}

/// 293 mode 派生三则（0x22b03/0x22b19/0x22b2c）。
#[test]
fn reopen_293_mode_derivation() {
    let mut ch = ArchiveChain::new();
    ch.set_mode_global(0);
    assert_eq!(ch.derive_reopen_mode(), 1, "链空∧全局0 → |1 @0x22b2c");
    ch.set_mode_global(2);
    assert_eq!(ch.derive_reopen_mode(), 2, "bit1 → |2 @0x22b19");
    ch.set_mode_global(1);
    assert_eq!(ch.derive_reopen_mode(), 1, "bit0 → |1 @0x22b03");
    ch.set_mode_global(3);
    assert_eq!(ch.derive_reopen_mode(), 3, "bit0|bit1 → 3");
    // 链非空后不再补 |1。
    let _ = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    ch.set_mode_global(0);
    assert_eq!(ch.derive_reopen_mode(), 0, "链非空∧全局0 → 不补 |1");
}

// ---------------------------------------------------------------------------
// 0x23070 别名开档
// ---------------------------------------------------------------------------

#[test]
fn alias_0x23070_write_order() {
    let mut ch = ArchiveChain::new();
    let src = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let aid = ch
        .alias_archive(src, b"patch:war3.mpq", 0x30)
        .expect("别名开档失败");
    let rec = &ch.archives[aid];
    assert_eq!(rec.path, ch.archives[src].path, "+0x8=#501(源路径)");
    assert_eq!(
        rec.os_handle, ch.archives[src].os_handle,
        "+0x10c=[源+0x10c] 共享 @0x23127"
    );
    assert_eq!(rec.key, 0x30, "+0x118=arg3 @0x23138");
    assert_eq!(rec.source_archive, Some(src), "+0x150=源档指针 @0x23145");
    assert_eq!(
        rec.self_name.as_deref(),
        Some(b"patch:war3.mpq".as_slice()),
        "+0x154 自身名 @0x2313e-0x23155"
    );
    assert_eq!(rec.mount_refs, 1, "+0x148=1 @0x2315a");
    assert_eq!(ch.archives[src].mount_refs, 1, "inc [源+0x148] @0x23164");
    assert_eq!(rec.switch_counter, 0, "+0x258=0 @0x2314b");
    // 源档非法号 → 0x57（a1 NULL 即断言 0x57）。
    assert_eq!(
        ch.alias_archive(usize::MAX, b"x", 0)
            .unwrap_err()
            .last_error,
        LAST_ERROR_INVALID_PARAM
    );
    // 0x1f850 视图：别名节点的 volume 间接 + 前缀串（E-0093 未决①②写方闭合）。
    let views = ch.node_views();
    assert!(views[0].prefix.is_some(), "别名节点 +0x154 → 前缀拼源");
    assert!(views[0].volume.is_some(), "别名节点 +0x150 → 源档卷间接");
}

// ---------------------------------------------------------------------------
// 0x21610 关闭 / 0x205c0 广播
// ---------------------------------------------------------------------------

#[test]
fn close_and_broadcast_semantics() {
    let mut ch = ArchiveChain::new();
    let vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let opened = ch.open_file(TOC, 0, &gamedir()).expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    // +0x24 写点未证——装配层显式给值（E-0098 未决）。
    ch.files[fid].owner = vol;
    ch.broadcast_close(vol, 1); // 0x205c0：owner==目标档 → [node+0x1c]=flag
    assert_eq!(ch.files[fid].broadcast_flag, 1, "0x205e5 写点");
    ch.broadcast_close(vol + 1, 2);
    assert_eq!(ch.files[fid].broadcast_flag, 1, "非属主不受影响");
    // 0x21610：dec 至 0（析构态）；哨兵/非法号静默（0x21623 NULL 兜底形）。
    assert!(ch.close_file(fid), "0x21610 返真");
    assert_eq!(ch.files[fid].refcount, 0, "+0x144 dec @0x21660");
    assert!(!ch.close_file(usize::MAX), "非法号静默");
}

// ---------------------------------------------------------------------------
// FILEREC 读（0x20110）：真档字节级对合 + 流式状态机
// ---------------------------------------------------------------------------

#[test]
fn filerec_read_matches_archive_read_file() {
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let mut direct = Archive::open(Path::new(WAR3_MPQ)).expect("直开失败");
    for name in [TOC, WAR3SKINS] {
        let opened = ch.open_file(name, 0, &gamedir()).expect("挂载失败");
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = opened
        else {
            panic!("挂载出口")
        };
        let expect = direct.read_file(&ch.crypt, name).expect("read_file 失败");
        let mut buf = vec![0u8; expect.len()];
        let got = ch.read_file_rec(fid, 0, &mut buf).expect("FILEREC 读失败");
        assert_eq!(got, expect.len(), "{name:?} 全读长度对合");
        assert_eq!(
            buf, expect,
            "{name:?} 字节级对合（0x20110 vs E-0006 产品面）"
        );
        // 偏移窗口：中段 4096B 与直读切片一致。
        let off = expect.len() / 3;
        let win = 4096.min(expect.len() - off);
        let mut wbuf = vec![0u8; win];
        let got = ch
            .read_file_rec(fid, off as u64, &mut wbuf)
            .expect("偏移读失败");
        assert_eq!(got, win);
        assert_eq!(&wbuf, &expect[off..off + win], "{name:?} 偏移窗口对合");
        // 读钳制：offset 越界 → 0。
        assert_eq!(
            ch.read_file_rec(fid, expect.len() as u64 + 1, &mut [])
                .unwrap(),
            0
        );
    }
}

/// 流式顺序读状态机（+0x14c 门控全放行时）：offset==0 → `0x7de0(&+0x148,1)`
/// +清累计+状态 2；顺序推进累计；跳读 → 状态 1；门关 → 状态写全静默。
#[test]
fn filerec_stream_state_machine() {
    let mut ch = ArchiveChain::new();
    ch.stream_global = true;
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let opened = ch
        .open_file_with_block_ext(TOC, 0, &gamedir(), 1)
        .expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    assert!(ch.files[fid].stream_gate, "ext18!=0 ∧ 全局=1 → 门开");
    let mut b = [0u8; 0x100];
    assert_eq!(ch.read_file_rec(fid, 0, &mut b).unwrap(), 0x100);
    assert_eq!(ch.files[fid].stream_state, 2, "offset==0 → 状态 2 @0x20163");
    assert_eq!(
        ch.files[fid].stream_accum, 0x100,
        "状态 2 完成累计 @0x20221 族"
    );
    assert!(
        ch.list_helper_calls.contains(&(0x148, 1)),
        "0x7de0(&+0x148,1) 调用事实（体未解=显式边界）"
    );
    // 顺序续读：累计推进。
    assert_eq!(ch.read_file_rec(fid, 0x100, &mut b).unwrap(), 0x100);
    assert_eq!(ch.files[fid].stream_state, 2);
    assert_eq!(ch.files[fid].stream_accum, 0x200);
    // 跳读：[+0x154]!=offset → 状态 1 @0x201a5 族（档内非顺序位，越过读钳制）。
    let real = ch.files[fid].block.as_ref().unwrap().entry.real_size as u64;
    assert!(real >= 0x300, "TOC 实长前置条件（real={real}）");
    let jump = real / 4;
    assert_ne!(jump, 0x200, "跳读偏移须异于累计值");
    assert_eq!(ch.read_file_rec(fid, jump, &mut b).unwrap(), 0x100);
    assert_eq!(ch.files[fid].stream_state, 1, "非顺序 → 状态 1");
    assert_eq!(ch.files[fid].stream_accum, 0x200, "状态 1 不累计");
    // 门关：状态写全静默（保持挂载写值 1）。
    let mut ch2 = ArchiveChain::new();
    ch2.stream_global = true;
    ch2.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let opened = ch2.open_file(TOC, 0, &gamedir()).expect("挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(f2), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    assert!(!ch2.files[f2].stream_gate, "ext18=0 → 门关");
    assert_eq!(ch2.read_file_rec(f2, 0, &mut b).unwrap(), 0x100);
    assert_eq!(ch2.files[f2].stream_state, 1, "门关：+0x150 保持挂载值 1");
    assert!(ch2.list_helper_calls.is_empty(), "门关：0x7de0 不达");
}

// ---------------------------------------------------------------------------
// 链装配 × 0x1f850 × 覆盖序（E-0044 Game.dll 开档普查 idx 0/1/8 + 覆盖方向④）
// ---------------------------------------------------------------------------

/// war3(0) → War3x(1) → War3Patch(8) 装配：查找按降序，patch 优先命中；
/// +0x258 开关排除生效；挂载读落 patch 卷。
#[test]
fn chain_assembly_lookup_override_order() {
    let mut ch = ArchiveChain::new();
    let w3 = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("war3.mpq 开档失败");
    let w3x = ch
        .open_archive(WAR3X_MPQ.as_bytes(), 1, 0)
        .expect("War3x.mpq 开档失败");
    let patch = ch
        .open_archive(WAR3PATCH_MPQ.as_bytes(), 8, 0)
        .expect("War3Patch.mpq 开档失败");
    assert_eq!(ch.order, [patch, w3x, w3], "降序链序（E-0044 覆盖方向④）");
    // 链视图查档：war3skins.txt 多档在档 → 命中 patch（键 8 最先）。
    let views = ch.node_views();
    let outcome = war3::mpq::lookup::lookup(
        &views,
        None,
        WAR3SKINS,
        0,
        war3::mpq::lookup::LocaleKey::NEUTRAL,
        &corpus().to_string_lossy(),
        &ch.crypt,
    );
    let war3::mpq::lookup::Outcome::Archive { node, .. } = outcome else {
        panic!("链查应命中，得 {outcome:?}")
    };
    assert_eq!(ch.order[node], patch, "patch 优先命中（覆盖序）");
    // +0x258 开关排除：patch 节点 +1 → jg 跳过 → 次优命中。
    assert!(ch.switch_counter(patch, 0));
    let views = ch.node_views();
    let outcome = war3::mpq::lookup::lookup(
        &views,
        None,
        WAR3SKINS,
        0,
        war3::mpq::lookup::LocaleKey::NEUTRAL,
        &corpus().to_string_lossy(),
        &ch.crypt,
    );
    let war3::mpq::lookup::Outcome::Archive { node, .. } = outcome else {
        panic!("排除后应命中次优，得 {outcome:?}")
    };
    assert_ne!(ch.order[node], patch, "正计数节点被 0x1f8c8 jg 跳过");
    assert!(
        ch.order[node] == w3x || ch.order[node] == w3,
        "次优=War3x 或 war3"
    );
    // 挂载读经链命中卷：patch 版 war3skins.txt == patch 档直读（覆盖语义到读面）。
    // 撤销排除（0x221e0 arg2!=0 → −1 复 0），挂载读回落 patch 卷。
    assert!(ch.switch_counter(patch, 1));
    let views = ch.node_views();
    assert!(!views[0].skip, "计数复 0 → 不再跳过");
    let opened = ch.open_file(WAR3SKINS, 0, &gamedir()).expect("链挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = opened
    else {
        panic!("挂载出口")
    };
    let mut patch_arch = Archive::open(Path::new(WAR3PATCH_MPQ)).expect("patch 直开失败");
    let expect = patch_arch
        .read_file(&ch.crypt, WAR3SKINS)
        .expect("patch 直读失败");
    let mut buf = vec![0u8; expect.len()];
    let got = ch.read_file_rec(fid, 0, &mut buf).expect("FILEREC 读失败");
    assert_eq!(got, expect.len());
    assert_eq!(buf, expect, "链命中卷=patch");
}
