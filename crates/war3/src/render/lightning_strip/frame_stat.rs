//! 闪电条带·E13x [dev+0x5c] 累计值读方链（滚动快照窗/帧调度/索引 getter/FPS
//! 格式化链；SPLAT-STRIP-EV6 §A；2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13x [dev+0x5c] 累计值读方链（SPLAT-STRIP-EV6 §A；零 REA job＝字节级定谳；
//    设备带帧统计/调度/索引 getter 面＝**登记面，产品不建模**＝EV6 §G7） ──

/// 第二累加写站 `0x6f0e5bff`（`01465c` add [esi+0x5c],eax∈`FUN_6f0e5bf0`；全设备带
/// [0x6f0e2db0,0x6f0f2000) disp-0x5c 写站数恰 2＝{0x6f0e5bc6 基体, 本站}）。
pub const ST_BASE_BODY_SECOND_ACC_ADD: u32 = 0x6f0e_5bff;
/// 第二累加体 `FUN_6f0e5bf0`（36B [0x6f0e5bf0,0x6f0e5c14)＝**slot31（vt+0x7c）基表
/// 目标**，[`VT_CGXDEVICE_BASE`]+0x7c 活档直读）：`add [dev+0x5c],a1`→call
/// [`FN_TICK_NORM_HELPER`]→`add [dev+0x60],ret`→`inc [dev+0x64]`→`ret 0x14`（5 栈参）；
/// E8 caller 恰 2＝双后端绘制提交体内（0x6f0eed1c D3d／0x6f0f192d GL）。
pub const FN_DRAW_SUBMIT_SECOND_ACC: u32 = 0x6f0e_5bf0;
/// 计数换算 helper `FUN_6f0e5b70`（39B [0x6f0e5b70,0x6f0e5b97)）＝`a2/tbl1[a1]−tbl2[a1]`
/// ＝tick→归一单位换算（除数表项 ==1 跳除）；E8 全谱 5 站＝{0x6f0e5ba9, 0x6f0e5c02,
/// 0x6f0ee9b9, 0x6f0eea16, 0x6f0eee6a}＝双后端绘制提交体内成对调用。
pub const FN_TICK_NORM_HELPER: u32 = 0x6f0e_5b70;
/// 除数表 `[0x6fb665e8]` 静态初值 {1,2,1,3}（项 ==1 跳过除法）。
pub const ADDR_TICK_DIVISOR_TABLE: u32 = 0x6fb6_65e8;
pub const TICK_DIVISOR_TABLE: [u32; 4] = [1, 2, 1, 3];
/// 基表 `[0x6fb66600]` 静态初值 {0,0,1,0}（helper 减法项）。
pub const ADDR_TICK_BASE_TABLE: u32 = 0x6fb6_6600;
pub const TICK_BASE_TABLE: [u32; 4] = [0, 0, 1, 0];
/// slot27（vt+0x6c）存值器 `FUN_6f0e5bd0`（19B）＝`[dev+0x74]=a1; [dev+0x78]=a2`
/// （原始 tick 对）；E8 恰 2 站（0x6f0eec63／0x6f0f18e6）。
pub const FN_TICK_PAIR_STORE: u32 = 0x6f0e_5bd0;
/// slot28（vt+0x70）增量累加体 `FUN_6f0e5ba0`（22B [0x6f0e5ba0,0x6f0e5bb6)）＝
/// `push [dev+0x78]; push [dev+0x74]; call helper; add [dev+0x60]; inc [dev+0x64]`；
/// E8 恰 2 站（0x6f0ee9f4／0x6f0f1753）＝「存 tick 对→算增量累加→计数」成对。
pub const FN_TICK_DELTA_ACCUM: u32 = 0x6f0e_5ba0;
/// 存值器 tick 对双域 `[dev+0x74]`／`[dev+0x78]`。
pub const DEVICE_FIELD_TICK_PAIR_A: u32 = 0x74;
pub const DEVICE_FIELD_TICK_PAIR_B: u32 = 0x78;
/// 帧统计滚动体 `FUN_6f0e5b40`（42B [0x6f0e5b40,0x6f0e5b6a)；E-0174「帧统计滚动体」在档名）
/// ＝8×`[dev+0x54+i*4]→[dev+0x34+i*4]` 拷贝＋源清零＋`[dev+0x58]←[dev+0x38]`（帧计数
/// 跨滚动保持，故索引 1 去重门跨帧有效）；唯一 caller＝[`ST_FRAME_STAT_ROLL_CALL`]。
pub const FN_FRAME_STAT_ROLL: u32 = 0x6f0e_5b40;
pub const ST_FRAME_STAT_ROLL_CALL: u32 = 0x6f0e_66da;

/// 快照窗槽行（EV6 §1.5：滚动体源窗 `[dev+0x54+i*4]`→快照窗 `[dev+0x34+i*4]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStatSnapshotSlot {
    /// 快照窗偏移（索引 getter 索引＝(offset−0x34)/4）。
    pub offset: u32,
    /// 槽语义（EV6 §1.5 快照窗映射原句）。
    pub role: &'static str,
}

/// 快照窗八槽映射（[`FN_FRAME_STAT_GETTER`]＝`mov eax,[ecx+eax*4+0x34]; ret 4`，
/// 索引 0..7 逐槽）。
pub const FRAME_STAT_SNAPSHOT_WINDOW: [FrameStatSnapshotSlot; 8] = [
    FrameStatSnapshotSlot {
        offset: 0x34,
        role: "帧时刻 A",
    },
    FrameStatSnapshotSlot {
        offset: 0x38,
        role: "帧计数（滚动体 [+0x58]←[+0x38] 跨滚动保持）",
    },
    FrameStatSnapshotSlot {
        offset: 0x3c,
        role: "绘制提交量（[dev+0x5c] 滚出）＝索引 2、零业务读方（负结论）",
    },
    FrameStatSnapshotSlot {
        offset: 0x40,
        role: "增量累计（[dev+0x60]）",
    },
    FrameStatSnapshotSlot {
        offset: 0x44,
        role: "调用次数（[dev+0x64]）",
    },
    FrameStatSnapshotSlot {
        offset: 0x48,
        role: "几何量（帧调度体 ×1.3f 后 [dev+0x68]，站 0x6f0e6659）",
    },
    FrameStatSnapshotSlot {
        offset: 0x4c,
        role: "时间增量（[dev+0x6c] 滚出）",
    },
    FrameStatSnapshotSlot {
        offset: 0x50,
        role: "世纪秒钟（trunc(t×100+0.005) 滚出）＝索引 7 消费方 FPS 链",
    },
];
/// 索引 2＝快照窗 `+0x3c`（绘制提交量）：**全 .text 零业务读方**（getter E8 全谱恰 3 站
/// 且索引谱 {1,7,7}；设备带 disp-0x5c 恰两累加站；滚动体每帧清零活窗）⇒[dev+0x5c]
/// 累计值生命周期＝单帧、引擎内部累计但无静态消费者（EV6 §1.11 负结论）。
pub const FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT: u8 = 2;
/// 帧调度体 `FUN_6f0e65a0`（328B [0x6f0e65a0,0x6f0e66e8)；基表 slot17，E-0106 在档）
/// 头段新转录站七枚（[`FRAME_SCHEDULER_STATIONS`]）＋滚动体收尾
/// [`ST_FRAME_STAT_ROLL_CALL`]。
pub const FN_FRAME_SCHEDULER_BODY: u32 = 0x6f0e_65a0;
/// 帧调度体头段站（EV6 §1.6 逐站字节钉 ff4658/894654/894670/c7466800000000/
/// 014668/8b4668/894668）。
pub const ST_FRAME_SCHED_FRAME_COUNT_INC: u32 = 0x6f0e_65a9;
pub const ST_FRAME_SCHED_TIME_TRUNC: u32 = 0x6f0e_65d3;
pub const ST_FRAME_SCHED_CENTISEC: u32 = 0x6f0e_65e9;
pub const ST_FRAME_SCHED_GEOM_RESET: u32 = 0x6f0e_65ec;
pub const ST_FRAME_SCHED_GEOM_ACC: u32 = 0x6f0e_6622;
pub const ST_FRAME_SCHED_GEOM_READBACK: u32 = 0x6f0e_6629;
pub const ST_FRAME_SCHED_GEOM_WRITEBACK: u32 = 0x6f0e_6659;
/// 时间查询体 `FUN_6f0e6da0`（128 项环 [0x6fb66650] 8B 项／环头 [0x6fb66648]／0x7f 掩码
/// ／差值累加器 [0x6fb66a50/0x6fb66a54/0x6fb66a60]；帧调度体头段调用）。
pub const FN_FRAME_TIME_QUERY: u32 = 0x6f0e_6da0;
pub const ADDR_FRAME_TIME_RING_HEAD: u32 = 0x6fb6_6648;
pub const ADDR_FRAME_TIME_RING_ITEMS: u32 = 0x6fb6_6650;
/// 几何量系数 `1.3f`@`[0x6f95d804]`（(double)(unsigned) 修正表→×1.3f→trunc 回写）与
/// 世纪秒圆整加项 `0.005f`@`[0x6f95be18]`（`t×100.0f+0.005f`）。
pub const ADDR_F32_1_3: u32 = 0x6f95_d804;
pub const ADDR_F32_0_005: u32 = 0x6f95_be18;
/// 索引 getter `FUN_6f0e5b30`（14B [0x6f0e5b30,0x6f0e5b3e)）＝
/// `mov eax,[ecx+eax*4+0x34]; ret 4`（快照窗索引 0..7）。
pub const FN_FRAME_STAT_GETTER: u32 = 0x6f0e_5b30;
/// 公开 thunk `FUN_6f0e3510`（13B，单例带）＝`push ecx; mov ecx,[0x6fbc5420]; call
/// 5b30; ret`（[`ADDR_DEVICE_SINGLETON`]）；call 站 [`ST_GETTER_THUNK_CALL`]。
pub const FN_FRAME_STAT_GETTER_THUNK: u32 = 0x6f0e_3510;
pub const ST_GETTER_THUNK_CALL: u32 = 0x6f0e_3517;

/// getter caller 行（EV6 §1.8：E8 全谱恰 3 站＋索引谱 {1,7,7}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStatGetterCaller {
    /// E8 调用站。
    pub station: u32,
    /// 索引实参（`mov ecx,imm` 站址在 station−5 区，逐站字节钉 b901000000 等）。
    pub index: u8,
    /// 消费方业务名。
    pub note: &'static str,
}

/// E8 全谱恰 3 caller（索引谱 {1,7,7}）：索引 1＝帧计数**巡检节流器**（[0x6fbda4cc]
/// 上帧比对同帧去重→[0x6fbda4c8] 累加→≥0x3a98(15000) 门→FUN_6f0e2df0 单例→vt+0x38
/// slot14 恢复门→FUN_6f0e2e90 重启路径，E-0056 在档真身）；索引 7＝**FPS 显示格式化链**
/// 两站（世纪秒÷100.0f）。
pub const FRAME_STAT_GETTER_CALLERS: [FrameStatGetterCaller; 3] = [
    FrameStatGetterCaller {
        station: 0x6f13_9001,
        index: 1,
        note: "索引 1＝帧计数（FUN_6f138ff0：同帧去重门 0x6f139006＋累加＋15000 巡检门 0x6f139023→重启链）",
    },
    FrameStatGetterCaller {
        station: 0x6f34_24b9,
        index: 7,
        note: "索引 7＝世纪秒钟→(double) 修正表→÷100.0f→sqrt 链（CRT thunk 0x6f771f7a）",
    },
    FrameStatGetterCaller {
        station: 0x6f3b_0c0d,
        index: 7,
        note: "索引 7＝世纪秒钟→÷100.0f→FUN_6f1205d4 格式化（容量 0x40）→[obj+0x148] 文本＝FPS 显示",
    },
];
/// 巡检节流器域锚（索引 1 消费方）：上帧帧计数 `[0x6fbda4cc]`／累加 `[0x6fbda4c8]`／
/// 门阈值 0x3a98＝15000（0x6f139023）／同帧去重比对站 0x6f139006。
pub const ADDR_PATROL_LAST_FRAME_COUNT: u32 = 0x6fbd_a4cc;
pub const ADDR_PATROL_FRAME_COUNT_ACC: u32 = 0x6fbd_a4c8;
pub const ST_PATROL_FRAME_DEDUP_CMP: u32 = 0x6f13_9006;
pub const ST_PATROL_GATE_15000: u32 = 0x6f13_9023;
pub const PATROL_GATE_THRESHOLD: u32 = 0x3a98;
/// 世纪秒÷100.0f 除数常量 `[0x6f9517b8]`（索引 7 两站共同前序）。
pub const ADDR_F32_100_0: u32 = 0x6f95_17b8;
/// FPS 文本格式化体 `FUN_6f1205d4`（容量 0x40；结果写入 `[obj+0x148]`）。
pub const FN_FPS_FORMAT: u32 = 0x6f12_05d4;
pub const FPS_FORMAT_CAPACITY: u32 = 0x40;
pub const FPS_TEXT_FIELD_OFF: u32 = 0x148;
/// 格式串 `" FPS: %-4.1f"`@`[0x6f994008]`（同簇 `"mem (MB): %5.2f/"`@`[0x6f994018]`）。
pub const ADDR_FPS_FORMAT_STRING: u32 = 0x6f99_4008;
pub const ADDR_MEM_FORMAT_STRING: u32 = 0x6f99_4018;
/// FPS 节流门 `[0x6fbe6e4c]`：写站 0x6f3b0c02（10s＝0x2710）／250ms（0xfa）分支
/// 0x6f3b0c32。
pub const ADDR_FPS_THROTTLE_GATE: u32 = 0x6fbe_6e4c;
pub const ST_FPS_THROTTLE_WRITE: u32 = 0x6f3b_0c02;
pub const ST_FPS_THROTTLE_BRANCH_250MS: u32 = 0x6f3b_0c32;
pub const FPS_THROTTLE_LONG_MS: u32 = 0x2710;
pub const FPS_THROTTLE_SHORT_MS: u32 = 0xfa;
