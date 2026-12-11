//! 闪电条带·提交骨架 journal 与入口（管理器壳逆序遍历＋回调分派＋门序＋25 站
//! trace；E13b/E13d/E13e 消费；2026-12-11 自 `lightning_strip.rs` 外移）。

use super::anchors::STRIP_BODY_STATIONS;
use super::gate::GATE_FILL_BLOCKS;
use super::identity::{
    fill_slot_identity, IdentityArgForm, IdentityBasisOp, StripIdentityBasis, IDENTITY_BASIS_OPS,
};
use crate::world_runtime::fx_env::lightning::LightningRecord;
// ── 提交骨架 journal 与入口 ──

/// 变换后端点对（E13e §B 分派协议：**两 3D 端点全 6 浮点含 z**）。
///
/// 引擎出参预置：调用前两端点全值已装入出参缓冲（装填站 0x6f87a9f2 movq start.xy／
/// `ST_Z_BUFFER_LOAD_START` start.z／0x6f87aa11 movq end.xy／`ST_Z_BUFFER_LOAD_END`
/// end.z）⇒ 产品以记录现值预置 [`StripEndpointPair`] 后交 resolver。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripEndpointPair {
    /// 出参 edx=&[esp+0x3c]：start 全 3 浮点（x,y@0x3c..0x44＋z@0x44；
    /// 写回 `0x6f87aa29 movq [edi]`＋`0x6f87aa33 mov [edi+8]`）。
    pub start: [f32; 3],
    /// 出参栈参=&[esp+0x30]：end 全 3 浮点（x,y@0x30..0x38＋z@0x38；
    /// 写回 `0x6f87aa3a movq [edi+0xc]`＋`0x6f87aa3f mov [edi+0x14]`）。
    pub end: [f32; 3],
}

impl Default for StripEndpointPair {
    fn default() -> Self {
        Self {
            start: [0.0; 3],
            end: [0.0; 3],
        }
    }
}

/// 条带端点变换 resolver（显式注入口径，**非引擎复刻**）。
///
/// 引擎回调＝`[rec+0x84]` 函数指针＋`[rec+0x88]` ctx，分派站 `0x6f87aa1d call esi`
/// （ecx=ctx，edx/栈=两端点出参缓冲；**resolver 契约＝就地变换全 6 浮点含 z**，
/// E13e §B）；回调体外部安装（柄壳族 `FUN_6f76f5a0` 经 `FUN_6f87b200` 装配）且实现体
/// 体未 dump（EV2 §E 越证面沿留）＝业务未定谳 ⇒ 产品以本 resolver 承载「token/ctx
/// →变换后 3D 端点对」的解析，由调用方显式注入。token 置位而 resolver 不产值＝
/// [`LightningStripEvent::CallbackDispatchAbsentBody`] 登记缺席。
pub type StripEndpointResolver<'r> = dyn FnMut(u32, u32, &mut StripEndpointPair) + 'r;

/// 条带提交 journal 事件（站址/钉值机械引用）。
#[derive(Debug, Clone, PartialEq)]
pub enum LightningStripEvent {
    /// 旗表 0 跳过（壳站 `0x6f87b114 cmp [eax+esi*4],0; je`；＝记录 `active=false`）。
    RecordSkipped { index: usize },
    /// 逐记录提交体入口。
    RecordBegin { index: usize },
    /// 回调空→跳过分派直达门（`0x6f87a9e9 je 0x6f87aa49`）。
    CallbackSkip { index: usize },
    /// 回调分派＋产品 resolver 命中：变换后 x,y 写回两 movq 面＋脏位回置。
    CallbackDispatch { index: usize, token: u32, ctx: u32 },
    /// token 置位而产品无变换体＝引擎回调体未 dump＝缺席登记（不写回、不清脏）。
    CallbackDispatchAbsentBody { index: usize, token: u32, ctx: u32 },
    /// 门旗读站（`0x6f87aa49 mov eax,[0x6fbf16e8]`；每记录体调用各读一次＝全镜像
    /// 值站唯一读站，EV2 §1.4）。
    GateRead { value: u32 },
    /// 门位填充（E13e §A：位 0 未填→movups×3 填 48B＋or 置位回写；块静态结构见
    /// [`GATE_FILL_BLOCKS`]；每块一次、填后永跳）。
    GateFill {
        /// 槽序（bit0..bit5 ↔ 槽 0..5）。
        slot: usize,
        /// 门旗位。
        bit: u32,
        /// 槽首行写址（48B）。
        slot_addr: u32,
    },
    /// 有序直呼站 trace（迷宫后完整直呼路径＝摘要 §2.1 全 25 站）。
    StationCall { seq: u8, station: u32, callee: u32 },
    /// 恒等基装卸站（带钉源地址；取代该 seq 的普通站事件）。
    IdentityBasis {
        seq: u8,
        station: u32,
        callee: u32,
        src: u32,
        arg_form: IdentityArgForm,
    },
    /// 逐记录提交体出口。
    RecordEnd { index: usize },
}

/// 一次 `submit_strips` 的观察报告。
#[derive(Debug, Clone, Default)]
pub struct StripSubmitReport {
    /// 门旗末值（submit 收尾时基区 [`StripIdentityBasis::gate`]；逐记录读值在
    /// journal `GateRead` 事件上）。
    pub gate_value: u32,
    /// 逆序访问的记录下标（壳 `[mgr+4]` 计数逆序 dec 面）。
    pub visited: Vec<usize>,
    /// 旗表 0 跳过的记录下标。
    pub skipped: Vec<usize>,
    /// 本帧 journal（壳→逐记录骨架→25 站 trace）。
    pub journal: Vec<LightningStripEvent>,
}

/// 恒等装卸站查表（seq → 带钉实参）。
fn identity_op_at(seq: usize) -> Option<&'static IdentityBasisOp> {
    IDENTITY_BASIS_OPS.iter().find(|op| op.seq as usize == seq)
}

/// **管理器条带绘制壳 `FUN_6f87b100`**（E13b；与每帧壳 `FUN_6f87b640` 同族布局）：
/// `[mgr+4]` 计数**逆序 dec** 遍历 i=count−1→0；`[mgr+0x28]` 旗表 0 跳过
/// （`0x6f87b114 cmp [eax+esi*4],0; je`＝记录 `active=false`）；`[mgr+8]` 记录数组
/// 逐条 `call 0x6f87a9d0`（站 `0x6f87b120`）。引擎驱动宿主＝wf 走查体 vt 槽 12
/// op0x14 面沿留（本函数零 bin 接线）。
///
/// **每记录提交体骨架 `FUN_6f87a9d0`**（E13b/E13d/E13e/E13f/E13g 消费；只承载已定谳
/// 机制/数据面）：①回调分派段（token≠0→出参预置＋resolver 命中→写回五站
/// {x,y movq×2＋z mov×2＋脏位}；token=0→跳过）；②门旗读站；③六槽惰性恒等填充门序
/// （位 0→填 48B 恒等＋or 置位回写＝「填一次永跳」）；④有序 25 站 trace（恒等装卸
/// 站带钉）。resolver 契约＝变换两 3D 端点全 6 浮点含 z（E13e §B）。
pub fn submit_strips(
    records: &mut [LightningRecord],
    basis: &mut StripIdentityBasis,
    mut resolve: Option<&mut StripEndpointResolver<'_>>,
) -> StripSubmitReport {
    let mut report = StripSubmitReport::default();
    // 壳 FUN_6f87b100：[mgr+4] 计数逆序 dec（count−1→0）
    for i in (0..records.len()).rev() {
        // [mgr+0x28] 旗表 0 跳过（0x6f87b114 je 0x6f87b125）
        if !records[i].active {
            report
                .journal
                .push(LightningStripEvent::RecordSkipped { index: i });
            report.skipped.push(i);
            continue;
        }
        report
            .journal
            .push(LightningStripEvent::RecordBegin { index: i });
        // ①回调分派段（0x6f87a9e1..0x6f87aa42；体内间接 call 恰 1 站 0x6f87aa1d）
        let token = records[i].strip_callback;
        let ctx = records[i].strip_callback_ctx;
        if token == 0 {
            // 0x6f87a9e7 test esi,esi / 0x6f87a9e9 je 0x6f87aa49（跳过分派直达门）
            report
                .journal
                .push(LightningStripEvent::CallbackSkip { index: i });
        } else {
            match resolve.as_deref_mut() {
                Some(resolver) => {
                    // 出参预置（装填站 0x6f87a9f2 movq start.xy／0x6f87a9fc start.z／
                    // 0x6f87aa11 movq end.xy／0x6f87aa03 end.z）：两端点全 6 浮点
                    // 先装入出参缓冲再交回调变换
                    let mut pair = StripEndpointPair {
                        start: records[i].start,
                        end: records[i].end,
                    };
                    resolver(token, ctx, &mut pair);
                    // 写回面＝记录基五站 {0x0,0x8,0xc,0x14,0x48}（EV2 §1.3 完备枚举）：
                    // 两 movq（0x6f87aa29 [rec..+8) / 0x6f87aa3a [rec+0xc..+0x14)）＝
                    // start/end.x,y＋两 mov z 写回（0x6f87aa33 [rec+8]／0x6f87aa3f
                    // [rec+0x14]）＋脏位回置
                    records[i].start[0] = pair.start[0];
                    records[i].start[1] = pair.start[1];
                    records[i].start[2] = pair.start[2];
                    records[i].end[0] = pair.end[0];
                    records[i].end[1] = pair.end[1];
                    records[i].end[2] = pair.end[2];
                    // 0x6f87aa42 mov dword [edi+0x48],1（脏位回置⇒下一帧每帧体重生成）
                    records[i].dirty = true;
                    report.journal.push(LightningStripEvent::CallbackDispatch {
                        index: i,
                        token,
                        ctx,
                    });
                }
                None => {
                    // token 置位而产品无变换体＝引擎回调体未 dump＝缺席登记
                    report
                        .journal
                        .push(LightningStripEvent::CallbackDispatchAbsentBody {
                            index: i,
                            token,
                            ctx,
                        });
                }
            }
        }
        // ②门旗读站（0x6f87aa49 mov eax,[0x6fbf16e8]）＝每记录体调用各读一次
        // （EV2 §1.4：全镜像值站唯一读站）
        let read = basis.gate;
        report
            .journal
            .push(LightningStripEvent::GateRead { value: read });
        // ③六槽惰性恒等填充门序（E13e §A；0x6f87aa4e..0x6f87ab92）：位 1 已填→jne
        // 跳过；位 0→movups×3 填 48B 恒等＋or 置位＋回写门旗（eax 寄存器流＝读值
        // 起步逐块 or 累积、每块回写一次；全段零 and 清位站＝填一次永跳）
        let mut eax = read;
        for block in GATE_FILL_BLOCKS.iter() {
            if eax & block.bit != 0 {
                continue; // test al,N; jne（位 1 已填＝跳过填充块）
            }
            fill_slot_identity(&mut basis.slots[block.slot]);
            eax |= block.bit; // or eax,N（0x6f87aa59 族）
            basis.gate = eax; // mov [0x6fbf16e8],eax（0x6f87aa63 族回写站）
            report.journal.push(LightningStripEvent::GateFill {
                slot: block.slot,
                bit: block.bit,
                slot_addr: block.slot_addr,
            });
        }
        // 迷宫尾站 0x6f87ab92 mov ecx,0x6fbf16ec（恒等源装填）→第一直呼站 seq0
        // ④有序 25 直呼站 trace（摘要 §2.1 完整直呼路径；恒等装卸五站带钉源地址）
        for (seq, st) in STRIP_BODY_STATIONS.iter().enumerate() {
            let seq = seq as u8;
            if let Some(op) = identity_op_at(seq as usize) {
                report.journal.push(LightningStripEvent::IdentityBasis {
                    seq,
                    station: op.station,
                    callee: op.callee,
                    src: op.src,
                    arg_form: op.arg_form,
                });
            } else {
                report.journal.push(LightningStripEvent::StationCall {
                    seq,
                    station: st.station,
                    callee: st.callee,
                });
            }
        }
        report
            .journal
            .push(LightningStripEvent::RecordEnd { index: i });
        report.visited.push(i);
    }
    report.gate_value = basis.gate;
    report
}
