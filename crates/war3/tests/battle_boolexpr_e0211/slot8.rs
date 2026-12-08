//! 槽8 带写契约（E-0211 增补Z-3 C15 消费，2026-12-07）：
//! `war3::world_runtime::boolexpr::slot8_band` 模型对 `evidence/summaries/
//! e0211-boolexpr-ev3-{static,emu}.txt` §G3/§H2 钉值逐项验收。
//!
//! 面：FUN_6f0385c0 无条件恒零（seq 基恒 0）／SLOT8 双站（站 1 模板 [+0xc]=2
//! ＋seq=0、站 2 [+0xc]=1＋seq=1、EAX=2 恒定、out=0 带零写）／REQAPP 记录
//! （blob 0x2c 拷贝＋改写 {+8]=0,+0x1c=arg4,+0x20=4448}，模板 [+0xc] 保留）／
//! REQFLUSH 记录（{4448,0,1,seq,kind,0×4,−1,−1}）／0x2c 步长与字节布局。
//! 模板头两 dword 未钉＝显式输入（登记）；带读侧（q vt 槽10）与 kind 1/2/3
//! 类归属、带条目→存档 wire＝存档/上报域消费窗接口（登记不取）。

use war3::world_runtime::boolexpr::slot8_band::{
    band_write, record_bytes, reqapp_record, reqflush_record, slot8_write, station_blob,
    ReqAppRecord, Slot8Record, RECORD_BYTES, REQFLUSH_KIND_TRIGGER, REQFLUSH_TAG, SEQ_BASE,
    SLOT8_EAX, TEMPLATE_STATION1_KIND_SLOT, TEMPLATE_STATION2_KIND_SLOT,
};

/// H2.zero/G3.zero_body：FUN_6f0385c0＝xor eax,eax;ret 4 无条件恒零 ⇒ seq 基
/// 恒 0（Z-2§7「ctx 无句柄对⇒=0」条件面收窄退役）、SLOT8 返回值恒 2。
#[test]
fn c15_seq_base_unconditional_zero_eax_constant() {
    assert_eq!(SEQ_BASE, 0, "基类槽8 恒零体＝seq 基");
    assert_eq!(SLOT8_EAX, 2, "EAX=seq 基+双站各+1＝恒定");
    assert_eq!(TEMPLATE_STATION1_KIND_SLOT, 2, "站 1 模板 [+0xc]");
    assert_eq!(TEMPLATE_STATION2_KIND_SLOT, 1, "站 2 模板 [+0xc]（仅异点）");
    assert_eq!(RECORD_BYTES, 0x2c, "0x2c 记录步长");
    assert_eq!(REQFLUSH_TAG, 4448, "tag 4448=0x1160");
    assert_eq!(REQFLUSH_KIND_TRIGGER, 1, "SLOT8 站路 kind=1");
}

/// H2.station1/H2.slot8：双站记录序——站 1=REQAPP{模板 [+0xc]=2}+REQFLUSH
/// {seq=0,kind=1}、站 2=REQAPP{模板 [+0xc]=1}+REQFLUSH{seq=1,kind=1}；EAX=2。
#[test]
fn c15_slot8_two_stations_records() {
    let mut band: Vec<Slot8Record> = Vec::new();
    let eax = slot8_write([0x1111_2222, 0x3333_4444], Some(&mut band));
    assert_eq!(eax, SLOT8_EAX, "EAX 恒 2");
    assert_eq!(
        band.len(),
        4,
        "带 0→4（双站各 REQAPP+REQFLUSH——引擎带 2→6）"
    );
    assert_eq!(
        band,
        vec![
            Slot8Record::ReqApp(ReqAppRecord {
                template_head: [0x1111_2222, 0x3333_4444],
                kind_slot: 2,
                arg4: 0
            }),
            reqflush_record(0, REQFLUSH_KIND_TRIGGER),
            Slot8Record::ReqApp(ReqAppRecord {
                template_head: [0x1111_2222, 0x3333_4444],
                kind_slot: 1,
                arg4: 0
            }),
            reqflush_record(1, REQFLUSH_KIND_TRIGGER),
        ],
        "站 1 [+0xc]=2/seq=0、站 2 [+0xc]=1/seq=1（movdqu 两模板仅 +0xc 异）"
    );
    // emu H2.station1 站 1 钉值逐字段。
    let Slot8Record::ReqApp(app) = &band[0] else {
        panic!("记录 0＝REQAPP");
    };
    assert_eq!(app.kind_slot, 2, "模板 [+0xc] 保留（站 1=2）");
    assert_eq!(app.arg4, 0, "[+0x1c]=arg4（SLOT8 站路实参恒 0）");
    let Slot8Record::ReqFlush(flush) = &band[1] else {
        panic!("记录 1＝REQFLUSH");
    };
    assert_eq!(flush.tag, REQFLUSH_TAG);
    assert_eq!(flush.seq, 0);
    assert_eq!(flush.kind, 1);
}

/// H2.slot8 out=0 臂：EAX=2、带零写（FUN_6f043dd0 零调——test edi/je 双跳）。
#[test]
fn c15_out_none_zero_writes_eax_still_two() {
    let eax = slot8_write([0, 0], None);
    assert_eq!(eax, 2, "out=0 臂 EAX 恒定（esi 仍逐站 +1）");
    // band_write 早退形：out=None 返 seq 原值（0x6f043dd9）。
    assert_eq!(band_write(7, None, &station_blob([0, 0], 1), 0), 7);
}

/// H2.station1 REQAPP 字节布局（0x2c 拷贝＋改写）：
/// [+0..8]=模板头／[+8]=0（改写清零）／[+0xc]=模板 kind 槽保留／
/// [+0x10..0x1c]=零／[+0x1c]=arg4／[+0x20]=4448（=[blob+8] 改写）／
/// [+0x24]=[+0x28]=−1。
#[test]
fn c15_reqapp_record_byte_layout() {
    let blob = station_blob([-5, 0x7fff_ffff], 1);
    let rec = reqapp_record(&blob, 0);
    let b = record_bytes(&rec);
    assert_eq!(b.len(), RECORD_BYTES);
    let dword = |i: usize| i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
    assert_eq!(dword(0), -5, "[+0]=模板头 dword0（未钉显式输入）");
    assert_eq!(dword(1), 0x7fff_ffff, "[+4]=模板头 dword1");
    assert_eq!(dword(2), 0, "[+8]=REQAPP 改写清零（blob 原值 4448）");
    assert_eq!(dword(3), 2, "[+0xc]=模板 kind 槽保留");
    assert_eq!(dword(4), 0, "[+0x10]=零区");
    assert_eq!(dword(6), 0, "[+0x18]=零区");
    assert_eq!(dword(7), 0, "[+0x1c]=arg4");
    assert_eq!(dword(8), 4448, "[+0x20]=[blob+8]=4448 改写");
    assert_eq!(dword(9), -1, "[+0x24]");
    assert_eq!(dword(10), -1, "[+0x28]");
}

/// G3.reqflush REQFLUSH 字节布局：{4448, 0, 1(kind), seq, kind, 0×4, −1, −1}。
#[test]
fn c15_reqflush_record_byte_layout() {
    let b = record_bytes(&reqflush_record(1, REQFLUSH_KIND_TRIGGER));
    let dword = |i: usize| i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
    assert_eq!(dword(0), 4448, "[+0]=tag");
    assert_eq!(dword(1), 0, "[+4]=0");
    assert_eq!(dword(2), 1, "[+8]=kind 字面（FUN_6f043dd0 第 4 栈参）");
    assert_eq!(dword(3), 1, "[+0xc]=seq");
    assert_eq!(dword(4), 1, "[+0x10]=kind");
    assert_eq!(dword(5), 0, "[+0x14]=0×4 首枚");
    assert_eq!(dword(8), 0, "[+0x20]=0×4 末枚");
    assert_eq!(dword(9), -1, "[+0x24]=−1");
    assert_eq!(dword(10), -1, "[+0x28]=−1");
}

/// 站路 blob 组装（44B＝16B 模板＋16B 零＋12B 尾 {0,−1,−1}；两模板仅 +0xc
/// 异 2/1——movdqu [0x6f975400]/[0x6f9753f0]）。
#[test]
fn c15_station_blob_template_layout() {
    let b1 = station_blob([0, 0], 1);
    let b2 = station_blob([0, 0], 2);
    let dword = |b: &[u8; RECORD_BYTES], i: usize| {
        i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
    };
    assert_eq!(dword(&b1, 2), 4448, "模板 [+8]=4448");
    assert_eq!(dword(&b1, 3), 2, "站 1 模板 [+0xc]=2");
    assert_eq!(dword(&b2, 3), 1, "站 2 模板 [+0xc]=1");
    for i in 4..9 {
        assert_eq!(dword(&b1, i), 0, "[+0x10..0x24]=零区（blob 原值零）");
    }
    assert_eq!(dword(&b1, 9), -1, "blob [+0x24]=−1");
    assert_eq!(dword(&b1, 10), -1, "blob [+0x28]=−1");
    // 两模板仅 +0xc 异（dword 级一字段；LE 低字节承载 2/1、高三字节两模板同 0）。
    let mut diff = Vec::new();
    for i in 0..RECORD_BYTES {
        if b1[i] != b2[i] {
            diff.push(i);
        }
    }
    assert_eq!(
        diff,
        vec![12],
        "两模板仅 [+0xc] 一 dword 异（字节面=低字节）"
    );
}
