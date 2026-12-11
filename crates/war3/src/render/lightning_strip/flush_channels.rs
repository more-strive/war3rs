//! 闪电条带·E13p 冲刷链登记面（冲刷体/触发站全谱/apply 双后端通道语义/设备域
//! 字段；SPLAT-STRIP-EV4 §D；2026-12-11 自 `lightning_strip.rs` 外移）。

/// 待提交队列冲刷体 `FUN_6f0e54f0`（EV4 §D [0x6f0e54f0, 0x6f0e557e) 142B＝通道缓存
/// 同步逆序排空）：`[dev+0x28]` 通道队列计数空→尾站 [`ST_FLUSH_DRAIN_RESET`] 排空
/// 复位；逆序 i=count−1..0：通道=[dev+0x2c][i]→缓存条目=[dev+0x52c]+ch×0x14（20B/
/// 通道）→**脏位门 [entry+0x10]≠0 ∧ 12B 值≠committed [dev+0x538]+ch×0xc**→
/// [`ST_FLUSH_APPLY_CALL`] `call [vt+0x04]` apply(ch)→无条件 committed←entry 12B
/// （[`ST_FLUSH_COMMIT_WRITEBACK`] movq+mov）＋清脏（[`ST_FLUSH_CLEAR_DIRTY`]）。
pub const FN_PENDING_FLUSH_BODY: u32 = 0x6f0e_54f0;
/// 冲刷体 apply 调用站 `0x6f0e5544`（`ff5004` call [vt+4]；脏∧12B 值≠committed 才调）。
pub const ST_FLUSH_APPLY_CALL: u32 = 0x6f0e_5544;
/// committed 回写站 `0x6f0e5550`（movq＝committed←entry 前 8B，后随 4B mov，无条件）。
pub const ST_FLUSH_COMMIT_WRITEBACK: u32 = 0x6f0e_5550;
/// 清脏站 `0x6f0e5565`（`[entry+0x10]=0`）。
pub const ST_FLUSH_CLEAR_DIRTY: u32 = 0x6f0e_5565;
/// 排空复位尾站 `0x6f0e5572`（`[dev+0x28]=0`）。
pub const ST_FLUSH_DRAIN_RESET: u32 = 0x6f0e_5572;
/// 入队侧等值跳过门站 `0x6f0e6547`（[`FN_CHANNEL_CACHE_SET`] 6530 体：entry[0] 首
/// dword 比对等值跳过）。
pub const ST_CACHE_EQ_SKIP_GATE: u32 = 0x6f0e_6547;
/// 入队核脏位门站 `0x6f0e53f8`（[`FN_DIRTY_PENDING_ENQUEUE`]：已置→跳通道入队）。
pub const ST_ENQUEUE_DIRTY_GATE: u32 = 0x6f0e_53f8;
/// 脏位置 1 站 `0x6f0e544b`。
pub const ST_ENQUEUE_DIRTY_SET: u32 = 0x6f0e_544b;
/// 同深度去重门站 `0x6f0e5458`（`3b4118` cmp eax,[dev+0x18]＝同深度不重复入队；
/// **E13u/EV5 §D 读法勘正**＝EV4「代际门」→同深度去重门（dev+0x18＝深度栈计数，
/// 无代际循环递增；勘正候选归 EV4 归属窗，产品按 EV5 定谳采纳））。
pub const ST_ENQUEUE_DEPTH_DEDUP_GATE: u32 = 0x6f0e_5458;
/// 通道缓存表条目写站 `0x6f0e54bb`（movdqu 16B；**EV5 §D 勘正候选②采纳**＝
/// EV4 §4.2「值队列条目 push」→54bb/54bf 实为**通道缓存表条目写**（movdqu 16B＋
/// dword＝[`ST_ENQUEUE_CACHE_ENTRY_WRITE`]）；勘正候选归 EV4 归属窗，产品按 EV5
/// 定谳采纳）。
pub const ST_ENQUEUE_VALUE_PUSH: u32 = 0x6f0e_54bb;
/// 通道缓存表条目 dword 写站 `0x6f0e54bf`（同上勘正＝通道缓存表域非值队列条目）。
pub const ST_ENQUEUE_CACHE_ENTRY_WRITE: u32 = 0x6f0e_54bf;
/// 值队列条目 +0x10 入队深度写入站 `0x6f0e54c8`（`89430c` mov [ebx+0xc],eax；ebx＝
/// 条目+4 视角，eax=[dev+0x18]@`0x6f0e54c5` `8b4018`＝EV5 §D 站归属定谳，EV4 §D
/// 「54c8 entry 代际←[dev+0x18]」地址正确读法精化）。
pub const ST_ENQUEUE_VALQUEUE_DEPTH_WRITE: u32 = 0x6f0e_54c8;
/// 入队深度读出站 `0x6f0e54c5`（`8b4018` mov eax,[dev+0x18]＝深度栈计数读出）。
pub const ST_ENQUEUE_DEPTH_READ: u32 = 0x6f0e_54c5;
/// 设备域容器布局定谳表（EV4 §4.1 基础上 EV5 §4.4 补域）：**+0x04 值队列**
/// {+0x04 cap,+0x08 count,+0x0c array,+0x10 granularity}（20B 条目 {+0 通道,
/// +4 12B 值,+0x10 入队深度}）；**+0x14 深度栈**{+0x14 cap,+0x18 count,+0x1c array}
/// （4B 条目＝值队列计数标记）；**+0x24 通道队列**{+0x24 cap,+0x28 count,+0x2c
/// array,+0x30 granularity}（4B 条目＝通道号）；**+0x52c 通道缓存表**（20B/通道
/// {12B 值,+0xc 深度,+0x10 脏位}）；**+0x538 committed 表**（12B/通道）。
pub const DEVICE_FIELD_VAL_QUEUE: u32 = 0x04;
pub const DEVICE_FIELD_VAL_QUEUE_GRAIN: u32 = 0x10;
pub const DEVICE_FIELD_DEPTH_CAP: u32 = 0x14;
/// 深度栈计数（**EV5 §D 定谳＝深度栈计数**，渲染态保存栈深度 push++/pop−− 单调
/// 往返；EV4「代际戳」读法勘正候选归 EV4 归属窗，产品按 EV5 定谳采纳）。
pub const DEVICE_FIELD_DEPTH_COUNT: u32 = 0x18;
pub const DEVICE_FIELD_DEPTH_ARRAY: u32 = 0x1c;
pub const DEVICE_FIELD_CH_QUEUE: u32 = 0x24;
pub const DEVICE_FIELD_CH_QUEUE_GRAIN: u32 = 0x30;
pub const DEVICE_FIELD_CACHE_TABLE: u32 = 0x52c;
pub const DEVICE_FIELD_COMMITTED_TABLE: u32 = 0x538;

/// 冲刷触发站（EV4 §4.3 全谱＝E8 恰 2＋E9 恰 2；宿主体界右开端）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlushTriggerStation {
    /// 触发指令站。
    pub station: u32,
    /// 形（"E8" call／"E9" 尾跳 jmp）。
    pub form: &'static str,
    /// 宿主体入口。
    pub host: u32,
    /// 宿主体界右开端。
    pub host_end: u32,
    /// 触发语境。
    pub note: &'static str,
}

/// 冲刷触发站全谱四站（EV4 §4.3；E-0254 勘正候选＝组合链第五件实为尾跳，归归属窗）。
pub const FLUSH_TRIGGER_STATIONS: [FlushTriggerStation; 4] = [
    FlushTriggerStation {
        station: 0x6f0e_aa17,
        form: "E8",
        host: 0x6f0e_a500,
        host_end: 0x6f0e_aa5d,
        note: "设备初始化全量尾（E-0254 事实B 宿主，callers={FUN_6f0e78b0} GetDC/wglMakeCurrent 链）＝初始化后全量 apply",
    },
    FlushTriggerStation {
        station: 0x6f0e_aa50,
        form: "E9",
        host: 0x6f0e_aa30,
        host_end: 0x6f0e_aa55,
        note: "每帧绘制组装末站尾跳 jmp 0x6f0e54f0（ad80 矩阵重合成/ac20/aa60/eb230 后）＝E-0254 组合链第五件精化＝尾跳",
    },
    FlushTriggerStation {
        station: 0x6f0e_f8d1,
        form: "E8",
        host: 0x6f0e_f590,
        host_end: 0x6f0e_f93d,
        note: "D3d 帧体（渲染态前置 FUN_6f0ef3a0(0,7,1)/(0,0x8e,0)/(0,0x1a,1)）＝D3d 帧内冲刷",
    },
    FlushTriggerStation {
        station: 0x6f0e_f930,
        form: "E9",
        host: 0x6f0e_f590,
        host_end: 0x6f0e_f93d,
        note: "同 D3d 体体尾尾跳（同体第二触发站＝调用形与尾跳形并存）",
    },
];

/// 每帧绘制组装尾跳壳 `FUN_6f0eaa30`（37B [aa30,aa55)：四 call 0x6f0ead80/0x6f0eac20/
/// 0x6f0eaa60/0x6f0eb230＋尾跳 [`FLUSH_TRIGGER_STATIONS`] [1]）。
pub const FN_PERFRAME_ASSEMBLY_TAIL: u32 = 0x6f0e_aa30;

/// apply 站通道语义行（EV4 §4.4；值源＝缓存条目 [0x52c+ch×0x14]；GL 体 493B
/// [0x6f0ea310,0x6f0ea4fd)／D3d 体 349B [0x6f0ef170,0x6f0ef2cd)；ARGB 解包＝
/// a=byte3/r=byte2/g=byte1/b=byte0 ×(1/255)；条带尾段通道 1（[rec+0x3b] A<<24 打包）
/// /通道 2（[rec+0x38] 全色）施加面对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplyChannelSemantics {
    /// 设备通道号。
    pub channel: u8,
    /// GL 后端施加语义（apply 行 gl 体 0x6f0ea310）。
    pub gl: &'static str,
    /// D3d 后端施加语义（apply 行 d3d 体 0x6f0ef170）。
    pub d3d: &'static str,
    /// 对合注记。
    pub note: &'static str,
}

/// apply 站双后端通道语义表（EV4 §4.4；ch1+ch2 D3d 合并单次材质＝SetMaterial 单次
/// 提交）。
pub const APPLY_CHANNEL_SEMANTICS: [ApplyChannelSemantics; 5] = [
    ApplyChannelSemantics {
        channel: 0,
        gl: "glPolygonOffset(f×−16.0,−1.0f)＋glEnable/glDisable(0x8037 GL_POLYGON_OFFSET_FILL)",
        d3d: "FUN_6f0ef3a0(0,0xc3,trunc(值))＝D3DRS_SLOPESCALEDEPTHBIAS",
        note: "GL×−16 与 D3d depth bias 对应域",
    },
    ApplyChannelSemantics {
        channel: 1,
        gl: "glMaterialfv(0x408 GL_FRONT,0x1602 GL_AMBIENT_AND_DIFFUSE,ARGB÷255)",
        d3d: "ch1+ch2 合并单次材质：0x44B 材质体（D3DMATERIAL9 尺寸 68B）FUN_6f0f01e0(0x3b808081)×2＝ARGB÷255 装填→vt+0xc4([dev+0x584],&mat)＝SetMaterial→清缓存 +0x24/+0x38 双槽",
        note: "条带尾段通道 1＝[rec+0x3b] alpha<<24 打包施加面",
    },
    ApplyChannelSemantics {
        channel: 2,
        gl: "glMaterialfv(0x408 GL_FRONT,0x1600 GL_EMISSION,ARGB÷255)",
        d3d: "同 ch1 合并单次材质（SetMaterial 单次提交）",
        note: "条带尾段通道 2＝[rec+0x38] 全色 ARGB 施加面",
    },
    ApplyChannelSemantics {
        channel: 3,
        gl: "glEnable/glDisable(0xba1 GL_TEXTURE_2D)",
        d3d: "FUN_6f0ef3a0(0,0x8f,布尔)＝状态 0x8f 布尔",
        note: "纹理使能布尔通道",
    },
    ApplyChannelSemantics {
        channel: 4,
        gl: "—（GL 面无此通道）",
        d3d: "门 [dev+0x5a4]&0x1000000→FUN_6f0ef3a0(1,0,钳<2 后+1 浮化)＝纹理级状态",
        note: "D3d 独有纹理级通道",
    },
];
/// GL apply 体关键站域头（EV4 §4.4 [pin 域]）：0x6f0ea330 ch0 glPolygonOffset call
/// 域／0x6f0ea343 0x8037 imm 域／0x6f0ea390 ch1 glMaterialfv call 域／0x6f0ea3b9
/// 0x1600/0x1602 imm 域。
pub const ST_APPLY_CH0_GL: u32 = 0x6f0e_a330;
pub const ST_APPLY_CH0_EN_GATE: u32 = 0x6f0e_a343;
pub const ST_APPLY_CH1_GL: u32 = 0x6f0e_a390;
pub const ST_APPLY_MAT_IMM_DOMAIN: u32 = 0x6f0e_a3b9;
/// D3d apply 派发助手 `FUN_6f0ef3a0(target,state,value)`／材质装填 `FUN_6f0f01e0`。
pub const FN_APPLY_D3D_STATE_HELPER: u32 = 0x6f0e_f3a0;
pub const FN_APPLY_D3D_MAT_FILL: u32 = 0x6f0f_01e0;
/// slot 0x98 UV 区设备域三偏移（EV4 §3.4）：镜像 [dev+0x38c..0x3a3]／快照比对
/// [dev+0x508..0x51f]／变更旗 [dev+0x520]；slot 0x64 写域 [dev+0x228]（D3d 绘制提交
/// 纹理级绑定索引消费域）。
pub const DEVICE_FIELD_UV_MIRROR: u32 = 0x38c;
pub const DEVICE_FIELD_UV_SNAPSHOT: u32 = 0x508;
pub const DEVICE_FIELD_UV_CHANGED: u32 = 0x520;
pub const DEVICE_FIELD_TEX_STAGE: u32 = 0x228;
