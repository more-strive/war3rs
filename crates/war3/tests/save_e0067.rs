//! E-0067/E-0076 证据检查：存档线虚表静态面 × Game.dll 活档互证。
//!
//! 三张虚表冻结转录（CSaveGame 30 槽 / CDataStoreChunked 主表 15 槽 + 回收器
//! 6 槽）逐址对活档；四层类链衔接锚（槽 0-3、7-10 逐址相同，E-0076 §1）；
//! 主表「CDAt」串界（E-0067 §2）；非代码条目槽 16/20/25（0x48 等距，E-0076）；
//! 具名槽（会话对 11/12、写编排 thunk 13、回退 14、GameSetup 15）按登记值锚。
//! 语料缺失/失配=红（诚实失败）。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::save::{
    CHUNKED_MAIN_TERMINATOR, CHUNKED_MAIN_VTABLE, CHUNKED_MAIN_VTABLE_VA, CHUNKED_RECYCLER_VTABLE,
    CHUNKED_RECYCLER_VTABLE_VA, CHUNKHEADER_RECYCLER_VTABLE, CHUNKHEADER_RECYCLER_VTABLE_VA,
    CSAVEGAME_VTABLE_VA, FN_WRITE_THUNK, NETGAMESTORE_VTABLE_VA, SAVEGAME_VTABLE,
    SLOT_CHUNK_READWRITE, SLOT_CHUNK_SEEK, SLOT_CURSOR_ROLLBACK, SLOT_DTORS, SLOT_GAMESETUP_REG,
    SLOT_NON_CODE, SLOT_SESSION_OPEN_DEFLATE, SLOT_SESSION_OPEN_INFLATE, SLOT_WRITE_EXEC,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 读档 + 基线断言 + 解析 + 回调（摘要不符=红：地址/取值前提失效）。
fn with_pe(f: impl FnOnce(&PeImage<'_>)) {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        sha256(&data),
        hex(GAME_DLL_SHA256),
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    let pe = PeImage::parse(&data).expect("PE 解析");
    f(&pe);
}

fn hex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

fn read_vtable(pe: &PeImage<'_>, va: u32, n: usize) -> Vec<u32> {
    let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
    (0..n)
        .map(|i| pe.read_u32(rva(va + 4 * i as u32)).expect("读虚表槽"))
        .collect()
}

#[test]
fn savegame_vtable_30_slots_live() {
    with_pe(|pe| {
        let live = read_vtable(pe, CSAVEGAME_VTABLE_VA, 30);
        for (i, (&l, &s)) in live.iter().zip(SAVEGAME_VTABLE.iter()).enumerate() {
            assert_eq!(l, s, "CSaveGame 虚表槽 {i} 与冻结转录不符");
        }
    });
}

#[test]
fn chunked_two_vtables_live() {
    with_pe(|pe| {
        let rec = read_vtable(pe, CHUNKED_RECYCLER_VTABLE_VA, 6);
        for (i, (&l, &s)) in rec.iter().zip(CHUNKED_RECYCLER_VTABLE.iter()).enumerate() {
            assert_eq!(l, s, "回收器表槽 {i} 与冻结转录不符");
        }
        let main = read_vtable(pe, CHUNKED_MAIN_VTABLE_VA, 15);
        for (i, (&l, &s)) in main.iter().zip(CHUNKED_MAIN_VTABLE.iter()).enumerate() {
            assert_eq!(l, s, "分块主表槽 {i} 与冻结转录不符");
        }
        // E-0067 §2：主表 15 槽后是 "CDAt" 串界（0x74614443）。
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        let term = pe
            .read_u32(rva(CHUNKED_MAIN_VTABLE_VA + 15 * 4))
            .expect("读串界");
        assert_eq!(term, CHUNKED_MAIN_TERMINATOR, "主表串界应为 \"CDAt\"");
        // 相邻叠放：回收器表 6 槽紧接主表基址（E-0067 §2）。
        assert_eq!(
            CHUNKED_RECYCLER_VTABLE_VA + 6 * 4,
            CHUNKED_MAIN_VTABLE_VA,
            "两表应相邻叠放"
        );
    });
}

#[test]
fn inheritance_chain_slot_identity() {
    // E-0076 §1：槽 0-3 与分块主表逐址相同（四层继承链零覆写）。
    for &i in &SLOT_DTORS {
        assert_eq!(
            SAVEGAME_VTABLE[i], CHUNKED_MAIN_VTABLE[i],
            "槽 {i} 应与分块主表同址（继承衔接）"
        );
    }
    // E-0076 §1：槽 7-10 同址（小件族）。
    for i in 7..=10 {
        assert_eq!(
            SAVEGAME_VTABLE[i], CHUNKED_MAIN_VTABLE[i],
            "槽 {i} 应与分块主表同址（小件族）"
        );
    }
    // 本刀活档另见槽 6 同址（0x6f0344b0）；E-0076 登记面为 0-3/7-10，
    // 此处以冻结档可复核事实记录，不扩大登记结论。
    assert_eq!(SAVEGAME_VTABLE[6], CHUNKED_MAIN_VTABLE[6]);
    // 具名槽语义锚（E-0067 §3 / E-0076 §2）。
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_CHUNK_SEEK], 0x6f78b7a0,
        "槽2=分块 Seek"
    );
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_CHUNK_READWRITE], 0x6f78b8c0,
        "槽3=双块滑动窗口读写核"
    );
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_SESSION_OPEN_DEFLATE], 0x6f2f1db0,
        "槽11=会话①开启（deflate）"
    );
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_SESSION_OPEN_INFLATE], 0x6f2f33c0,
        "槽12=会话②开启（inflate）"
    );
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_WRITE_EXEC], FN_WRITE_THUNK,
        "槽13=写编排 thunk"
    );
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_CURSOR_ROLLBACK], 0x6f2f2060,
        "槽14=位游标回退三对回拷"
    );
    assert_eq!(
        SAVEGAME_VTABLE[SLOT_GAMESETUP_REG], 0x6f22fb40,
        "槽15=联机 GameSetup 注册族"
    );
}

#[test]
fn non_code_slots_and_spacing() {
    // E-0076 §1/未决②：槽 16/20/25 非代码条目，0x48 等距（疑 COL/二级表穿插）。
    let vals: Vec<u32> = SLOT_NON_CODE.iter().map(|&i| SAVEGAME_VTABLE[i]).collect();
    assert_eq!(vals, [0x6fa75168, 0x6fa751b0, 0x6fa751f8]);
    assert_eq!(vals[1] - vals[0], 0x48, "等距 0x48");
    assert_eq!(vals[2] - vals[1], 0x48, "等距 0x48");
}

#[test]
fn netgamestore_rtti_anchors_live() {
    // E-0092 §4 RTTI 正名收口：
    // 1) TInstanceRecycler<NetGameStore::ChunkHeader> 5 槽表（0x6f9863f8）；
    // 2) NetGameStore 主表（0x6f986410）槽 13 与 CSaveGame 表共享写 thunk，
    //    零直接代码调用方（仅两表数据引用）。
    with_pe(|pe| {
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        for (i, &expect) in CHUNKHEADER_RECYCLER_VTABLE.iter().enumerate() {
            let got = pe
                .read_u32(rva(CHUNKHEADER_RECYCLER_VTABLE_VA + 4 * i as u32))
                .expect("读 ChunkHeader 回收器表槽");
            assert_eq!(got, expect, "ChunkHeader 回收器表槽 {i}（E-0092 §4）");
        }
        let ng13 = pe
            .read_u32(rva(NETGAMESTORE_VTABLE_VA + 4 * 13))
            .expect("读 NetGameStore 表槽 13");
        assert_eq!(
            ng13, FN_WRITE_THUNK,
            "NetGameStore 表槽 13 应与 CSaveGame 共享写 thunk（E-0092 §4）"
        );
        assert_eq!(SAVEGAME_VTABLE[SLOT_WRITE_EXEC], ng13);
    });
}
