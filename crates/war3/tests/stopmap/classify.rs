//! 三类归类侧表（停点表「归类」列的唯一来源）。
//!
//! 键＝（规则, 名, 地址锚）三元组逐字匹配（锚空串＝通配该规则的任意锚）；侧表
//! 未收的行落 `待归类`（照实显示、不假归类）。三类＝任务书口径：
//! - `已有证据可落码`：证据在库且契约闭合，只差写码窗；
//! - `证据空洞`：需取证（备注列地址锚／缺哪一段体）；
//! - `产品侧未接线`：证据在库、消费体也在库，缺的是把消费体接进调用方。
//!
//! 行的内容＝读库读码所得（证据指针逐条指到已登记 E-ID 的节；文件行号＝读码基线
//! `ec92a2b0`），不是本窗新取证；被消费刀推进后对应停点消失时，该行随之不再命中
//! （侧表留着不碍事，下一次盘点再清）。

use super::select::StopRow;

pub const EVIDENCED: &str = "已有证据可落码";
pub const GAP: &str = "证据空洞";
pub const UNWIRED: &str = "产品侧未接线";
pub const UNCLASSIFIED: &str = "待归类";

#[derive(Clone, Debug)]
pub struct Classification {
    pub class: &'static str,
    /// 证据指针（E-ID＋节／锚）。
    pub evidence: String,
    /// 备注（缺哪一段体／接哪个调用方）。
    pub note: String,
}

/// （规则, 名, 地址锚〔空串＝通配〕, 类, 证据指针, 备注）。
pub type Entry = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

pub fn lookup(row: &StopRow) -> Option<Classification> {
    TABLE
        .iter()
        .find(|(rule, name, anchor, ..)| {
            *rule == row.rule && *name == row.name && (anchor.is_empty() || *anchor == row.anchor)
        })
        .map(|(_, _, _, class, evidence, note)| Classification {
            class,
            evidence: (*evidence).to_string(),
            note: (*note).to_string(),
        })
}

/// 侧表（按首现帧序；每条证据指针都指向已登记 E-ID 的具体节）。
pub const TABLE: &[Entry] = &[
    // ── AI 线（任务书点名停点；HEAD 实测＝一因一果两行，同在 boot:main） ──
    (
        "D-NOTE",
        "AiScriptUnitSource",
        "",
        UNWIRED,
        "E-0330 Q1.2（`CAiPlayer::StartScript@0x6f8a0b00`：经 `FUN_6f89d6f0` 按名读档链取 {common.j, common.ai, 脚本}→编译→建独立 VM→`StartThread(0)`；失败面细节未取证＝产品结构化记录）；E-0130（生效覆盖序：地图档链首＋安装根键降序——三文件单元供给序）",
        "供给面 trait `AiScriptUnitSource` 与消费体 `AiThreadDrive::drive` 已在库（`cd3edf96`：`world_runtime/ai/drive.rs:74`／`:212`，注记落点 `:252`），缺宿主实现——`set_source`（`drive.rs:172`）全库零生产调用方（只有 `battle_ai_drive_*` 测试装），B8 正式入口（`WorldEntryChain` 脚本车道）未供给，故驱动在 `script_runtime/tick_exec.rs:5274`（宿主 run 尾）／`:5334`（帧泵尾）取到待首跑线程后判「线程不执行」。落码面＝入口面属主按 E-0130 生效序供给已编译单元（对局台账 R82 G12）；非证据空洞",
    ),
    (
        "A-UNDRIVEN",
        "StartMeleeAI",
        "",
        UNWIRED,
        "E-0330 Q1.2（`CAiPlayer::StartScript@0x6f8a0b00`）＋Q2.3（`CAiThread::Run@0x6f890960` op_limit 300,000／`OnTimer@0x6f8924a0`／定时器 `0xd01bf`）；E-0278 面⑥（StartMeleeAI 初分）",
        "同帧 `D-NOTE ScriptSourceUnavailable{slot}` 为因、本行为果：桥臂 `script_runtime/ai_natives/entry.rs:54` 登记启动请求（脚本名实参已留存）→`world_runtime/ai/mod.rs:270 start_ai_script`（VM 代号自 1 起）→`player.rs:539 start_script` 置位并 `:550` 挂线程 0（code 0＝main）；其后因单元供给面缺席，逐帧采样至帧末 `runs=0`／`ops_used=0`（`991deb55` 基线上则是驱动整体缺席——R82 之前，参照读数见任务记录）。供给接上后预计顺次出现 `D-NOTE` 的 `CodeRunPending`／返回码处置类显式 Pending，各自在 R82 登记为证据空洞（AIDRIVE-EV 取证窗在途，闭合后以其 `e0330.md` 增补为准）：G1 `Run` 返回码分叉零真字节向量、G2 `CAiThread::ScheduleTimer@0x6f892360` 体、G3 `0x6f8a1ac0` 投递目标、G6 `FUN_6f7e2fa0` 五参、G7 VM 挂起返 3 与续跑体 `FUN_6f7f1970`（地址在档，本窗零 REA job）",
    ),
];
