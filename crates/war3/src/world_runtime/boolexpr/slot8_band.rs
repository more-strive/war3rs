//! CTriggerWar3 槽8（vt+0x20 覆写体 `FUN_6f279450`）带写契约模型（E-0211
//! 增补Z-3 C15 消费，2026-12-07；证据＝`evidence/summaries/
//! e0211-boolexpr-ev3-{static,emu}.txt` §G3/§H2 行）。
//!
//! 引擎面：五族基类槽8 缺省＝`FUN_6f0385c0` **无条件恒零体**（`xor eax,eax;
//! ret 4`——CTriggerExecution 0x6f975214／CTriggerCondition 0x6f9752a0／
//! CTriggerAction 0x6f975188／CJassFunc 0x6f966c7c／CAgent 0x6f950bd0 五 vt
//! 同址；G3.vt8/zero_body——Z-2§7「本台 ctx 无句柄对 ⇒ =0」条件面收窄退役）；
//! CTriggerWar3（vt 0x6f975340）唯一覆写＝`FUN_6f279450`：以 `push edi(out)`
//! 直调基类取 seq 基 ⇒ **seq 基恒 0**、双站 seq=0/1、**EAX=2 恒定**（out=0
//! 臂亦然——`test edi/je` 双跳、`FUN_6f043dd0` 零调、esi 仍逐站 +1；H2.slot8）。
//!
//! 带写真体（G3.43dd0）：`FUN_6f043dd0(cell, seq, out, blob, arg4) ret 0x10`
//! ＝out==0 早退返 seq；否则 **REQAPP** `0x6f0f26e0`（blob 0x2c 整体拷贝入带
//! ＋改写 {[rec+8]=0, [rec+0x1c]=arg4, [rec+0x20]=[blob+8]=4448}，模板 [+0xc]
//! 保留）＋**REQFLUSH** `0x6f0f25d0`（0x2c 刷出记录 {tag=4448, +4=0, +8=1,
//! +0xc=seq, +0x10=kind, +0x14..0x20=0×4, +0x24=−1, +0x28=−1}）。带容器＝
//! CAgentBaseAbs 域对象 `[q+0x108]` 起 {+0xC 数据基, +0x14/+0x18 容量,
//! +0x1C 计数}，grow 步长 0x2c（`FUN_6f1a7430` 重分配＋元素构造
//! `FUN_6f0f3660`）。
//!
//! 站路 blob＝44 B＝movdqu 16B 模板（站 1 `[0x6f975400]`／站 2 `[0x6f9753f0]`
//! ——**两模板仅 +0xc 异**：2/1；[+8]=4448）＋16B 零＋12B 尾 {0, −1, −1}。
//! 模板头两 dword（[+0]/[+4]）未钉＝[`slot8_write`] 显式输入（登记不猜）。
//!
//! 族带写臂全表（G3.family，REQFLUSH kind 参数定类）：`0x6f043db0`=kind1 薄
//! 包装／`0x6f044640`=kind2 薄包装／`0x6f044440`（ret 0x18）=REQAPP＋
//! `FUN_6f0f28a0`＋REQFLUSH(kind3)＋`FUN_6f0f2810`(kind3)／`0x6f044680`
//! （ret 0x14）=REQAPP＋REQFLUSH(kind2)＋`FUN_6f0f2810`(kind2)；
//! `FUN_6f0f2810`=0x2c 记录追加（[+0x10 字段]=kind 常量）。kind 1/2/3 的类
//! 归属读侧、带读侧（=q vt 槽10 读流，E-0211 增补Z Z8 在档）与带条目→存档
//! wire 映射＝存档/上报域消费窗接口（登记不取——本模块不建读侧）。
//!
//! 产品面差异登记：引擎带容器为域对象内嵌 Vec 形（0x2c 步长 grow），产品以
//! [`Vec<Slot8Record>`] 承载记录序；cell（t+0x48/t+0x64 两 IntMini）只进
//! `FUN_6f043dd0` 且体未读（Z-2§7 27 条逐句零 ECX 读）＝产品不建 cell 面。

/// 记录步长（0x2c＝44 B；带 grow 步长同值）。
pub const RECORD_BYTES: usize = 0x2c;

/// seq 基（基类槽8 `FUN_6f0385c0` 无条件恒零体）。
pub const SEQ_BASE: i32 = 0;

/// REQAPP 改写字段与 REQFLUSH 头 tag（4448=0x1160；模板 [+8] 同值）。
pub const REQFLUSH_TAG: i32 = 4448;

/// REQFLUSH kind（SLOT8 站路＝触发器族 kind1——`FUN_6f043dd0` 第 4 栈参字面 1）。
pub const REQFLUSH_KIND_TRIGGER: i32 = 1;

/// SLOT8 返回值（seq 基 0＋双站各 +1 ⇒ 恒 2；out=0 臂同值）。
pub const SLOT8_EAX: i32 = 2;

/// 站 1 模板 [+0xc]（movdqu `[0x6f975400]`）。
pub const TEMPLATE_STATION1_KIND_SLOT: i32 = 2;

/// 站 2 模板 [+0xc]（movdqu `[0x6f9753f0]`）。
pub const TEMPLATE_STATION2_KIND_SLOT: i32 = 1;

/// REQAPP 记录（blob 0x2c 拷贝＋改写后的结构视图）：`FUN_6f0f26e0` 真体
/// ＝`FUN_6f0f3030(ctx+0x108, (blob,1))` 推 32B blob 头＋`imul edx,esi,0x2c`
/// 0x2c 步长记录追加。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReqAppRecord {
    /// blob [+0]/[+4]（movdqu 模板头两 dword——未钉，显式输入）。
    pub template_head: [i32; 2],
    /// blob [+0xc] 模板保留（站 1=2／站 2=1——两模板唯一异点）。
    pub kind_slot: i32,
    /// 记录 [+0x1c] 改写值（SLOT8 站路实参恒 0——`FUN_6f043dd0` 第 5 栈参）。
    pub arg4: i32,
}

/// REQFLUSH 记录（0x2c 刷出记录结构视图）：`FUN_6f0f25d0` 真体＝栈上 0x2c
/// 记录→`FUN_6f0f3030(ecx=ctx+0x108, (&rec,1))`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReqFlushRecord {
    /// [+0] tag=4448。
    pub tag: i32,
    /// [+0xc] seq（SLOT8 双站＝0/1——seq 基恒 0 逐站 +1）。
    pub seq: i32,
    /// [+0x10] kind（SLOT8 站路恒 [`REQFLUSH_KIND_TRIGGER`]）。
    pub kind: i32,
}

/// 带记录（REQAPP／REQFLUSH 两形——0x2c 步长等长）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot8Record {
    ReqApp(ReqAppRecord),
    ReqFlush(ReqFlushRecord),
}

/// 站路 blob 组装（44 B＝16B 模板＋16B 零＋12B 尾 {0,−1,−1}）：
/// [+0..8]=`template_head`（未钉显式输入）／[+8]=4448／[+0xc]=站 kind 槽
/// （站 1=2／站 2=1）／[+0x10..0x20]=零／[+0x20]=0（REQAPP 改写前的原值）／
/// [+0x24]=[+0x28]=−1。
///
/// `station` 只取 1/2（SLOT8 双站；越界＝契约外面，panic）。
pub fn station_blob(template_head: [i32; 2], station: usize) -> [u8; RECORD_BYTES] {
    let kind_slot = match station {
        1 => TEMPLATE_STATION1_KIND_SLOT,
        2 => TEMPLATE_STATION2_KIND_SLOT,
        s => panic!("station_blob: SLOT8 只有双站，station={s} 在契约外"),
    };
    let mut blob = [0u8; RECORD_BYTES];
    blob[0..4].copy_from_slice(&template_head[0].to_le_bytes());
    blob[4..8].copy_from_slice(&template_head[1].to_le_bytes());
    blob[8..12].copy_from_slice(&REQFLUSH_TAG.to_le_bytes());
    blob[12..16].copy_from_slice(&kind_slot.to_le_bytes());
    // [+0x10..0x20]=16B 零区（含 REQAPP 将改写的 [+0x1c]）；[+0x20]=0；
    // [+0x24]=[+0x28]=−1。
    blob[36..40].copy_from_slice(&(-1i32).to_le_bytes());
    blob[40..44].copy_from_slice(&(-1i32).to_le_bytes());
    blob
}

/// REQAPP 记录构造（blob 拷贝＋改写 {[+8]=0, [+0x1c]=arg4, [+0x20]=[blob+8]}
/// ——[+0xc] 模板保留；tag=4448 读自 blob [+8]）。
pub fn reqapp_record(blob: &[u8; RECORD_BYTES], arg4: i32) -> Slot8Record {
    Slot8Record::ReqApp(ReqAppRecord {
        template_head: [
            i32::from_le_bytes(blob[0..4].try_into().unwrap()),
            i32::from_le_bytes(blob[4..8].try_into().unwrap()),
        ],
        kind_slot: i32::from_le_bytes(blob[12..16].try_into().unwrap()),
        arg4,
    })
}

/// REQFLUSH 记录构造（{tag=4448, +4=0, +8=1, +0xc=seq, +0x10=kind,
/// +0x14..0x20=0×4, +0x24=−1, +0x28=−1}；[+8]=1＝`FUN_6f043dd0` 第 4 栈参
/// 字面——SLOT8 站路钉值；族 kind2/3 薄包装的 [+8] 面未钉＝登记）。
pub fn reqflush_record(seq: i32, kind: i32) -> Slot8Record {
    Slot8Record::ReqFlush(ReqFlushRecord {
        tag: REQFLUSH_TAG,
        seq,
        kind,
    })
}

/// 记录→0x2c 字节形（对账面——两形各自的布局钉值逐字节复核）。
pub fn record_bytes(rec: &Slot8Record) -> [u8; RECORD_BYTES] {
    let mut b = [0u8; RECORD_BYTES];
    match rec {
        Slot8Record::ReqApp(r) => {
            b[0..4].copy_from_slice(&r.template_head[0].to_le_bytes());
            b[4..8].copy_from_slice(&r.template_head[1].to_le_bytes());
            // [+8]=0（REQAPP 改写清零——blob 原值 4448 覆写）。
            b[12..16].copy_from_slice(&r.kind_slot.to_le_bytes());
            // [+0x10..0x1c]=零区。
            b[28..32].copy_from_slice(&r.arg4.to_le_bytes());
            b[32..36].copy_from_slice(&REQFLUSH_TAG.to_le_bytes());
            b[36..40].copy_from_slice(&(-1i32).to_le_bytes());
            b[40..44].copy_from_slice(&(-1i32).to_le_bytes());
        }
        Slot8Record::ReqFlush(r) => {
            b[0..4].copy_from_slice(&r.tag.to_le_bytes());
            // [+4]=0。
            b[8..12].copy_from_slice(&1i32.to_le_bytes());
            b[12..16].copy_from_slice(&r.seq.to_le_bytes());
            b[16..20].copy_from_slice(&r.kind.to_le_bytes());
            // [+0x14..0x24]=0×4。
            b[36..40].copy_from_slice(&(-1i32).to_le_bytes());
            b[40..44].copy_from_slice(&(-1i32).to_le_bytes());
        }
    }
    b
}

/// 带写（`FUN_6f043dd0` 契约形）：`out=None`（引擎 out==0）⇒ 早退返 seq、
/// 带零写；否则 REQAPP(blob,arg4)＋REQFLUSH(seq,kind=1) 两条 0x2c 记录入带、
/// 返 seq（本包）。cell（触发器 t+0x48/t+0x64 IntMini）只进引擎 `FUN_6f043dd0`
/// 且体未读＝产品不建。
pub fn band_write(
    seq: i32,
    out: Option<&mut Vec<Slot8Record>>,
    blob: &[u8; RECORD_BYTES],
    arg4: i32,
) -> i32 {
    let Some(band) = out else {
        return seq;
    };
    band.push(reqapp_record(blob, arg4));
    band.push(reqflush_record(seq, REQFLUSH_KIND_TRIGGER));
    seq
}

/// CTriggerWar3 槽8（`FUN_6f279450` 契约形）：seq 基＝基类槽8
/// [`SEQ_BASE`]（`FUN_6f0385c0` 无条件恒零）→双站（站 1/2）各
/// [`band_write`]（REQAPP＋REQFLUSH(kind1)，seq 逐站 +1）→返回
/// [`SLOT8_EAX`]（恒 2；out=None 臂带零写仍返 2——`test edi/je` 双跳形）。
///
/// `template_head`＝站路 movdqu 模板头两 dword（`[0x6f975400]`/`[0x6f9753f0]`
/// 头 8 字节未钉＝显式输入，登记）。
pub fn slot8_write(template_head: [i32; 2], out: Option<&mut Vec<Slot8Record>>) -> i32 {
    let mut seq = SEQ_BASE;
    let mut out = out;
    for station in 1..=2 {
        let blob = station_blob(template_head, station);
        band_write(seq, out.as_deref_mut(), &blob, 0);
        seq += 1;
    }
    SLOT8_EAX
}
