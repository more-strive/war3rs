//! 闪电条带·E13ab slot5 尾段 [0x6f87ada8,0x6f87af3f) 转录（SPLAT-STRIP-EV6 §E；
//! E13ai 407B 端点定谳；2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13ab slot5 尾段 [0x6f87ada8,0x6f87af3f) 转录（SPLAT-STRIP-EV6 §E；EV3 第 61 轮
//    缺席登记面「0x6f87ada8 以远」闭合＝站表面**不接线登记**，顶点数学面由
//    E13f/E13i 承载；折叠点/法线载体 [esp+0x30..0x44] 上游装配链未逐指令＝沿留） ──

/// 尾段窗起 `0x6f87ada8`（EV3 §D sqrt 语境窗 [acb1,ada8) 之后＝首行消费段起点：
/// xmm0/xmm1/xmm2（法线分量）×w→逐分量 `add` 首行加项 [eax]/[eax+4]/[eax+8]）。
/// **E13ai/EV7 §F 长度记法定谳＝端点差 407B**（[`STRIP_TAIL_LEN_BYTES`]＝0xaf3f−
/// 0xada8＝0x197）：capstone 线性反汇编 **90 条指令**（[`STRIP_TAIL_INSN_COUNT`]）
/// 逐条字节数累加恰等于端点差，首条起于窗口首、末条 `8b7760`（[`ST_TAIL_EXIT_LOAD_60`]
/// 0x6f87af3c，3B）恰止于窗尾——零 int3 填充、零空洞、零跨界；EV6 §E 记法「245B」
/// **不成立**（0xADA8+245=0x6f87ae9d 与 0xAF3F−245=0x6f87ae4a 均落在指令中段＝非
/// 站界，窗内亦无 245B 对齐子段）——W6 登记的「记法勘正候选」由 EV7 二次机械校验
/// **定谳**。0x6f87af3f 的 `push 0x6fbf174c` 是下一段（叶体调用段）首站，不计入本段。
pub const STRIP_TAIL_BEGIN: u32 = 0x6f87_ada8;
/// 尾段窗止 `0x6f87af3f`（＝出口装载 `push 0x6fbf174c` 站；其后 af44/af8f 叶体调用
/// 段∈[`LEAF_CALL_WIRING`]）。
pub const STRIP_TAIL_END: u32 = 0x6f87_af3f;
/// 尾段端点差 407B（0x197；E13ai/EV7 §F 定谳＝90 指令全覆盖零空洞）。
pub const STRIP_TAIL_LEN_BYTES: u32 = 407;
/// 尾段指令计数（EV7 §F 三次独立校验）。
pub const STRIP_TAIL_INSN_COUNT: u32 = 90;
/// ×0.5f 常量装载站 `0x6f87ae08`（[f30f1015880d956f] movss xmm2,[0x6f950d88]＝
/// [`ADDR_F32_0_5`]；第二行 −=法线×w×0.5 配常量）。
pub const ST_TAIL_HALF_CONST_LOAD: u32 = 0x6f87_ae08;
/// ±支双 12B 顶点写四站（EV7 §6.1 pin；±支语义＝pos±normal×w×0.5）。
pub const ST_TAIL_PLUS_MOVQ: u32 = 0x6f87_aeaa;
pub const ST_TAIL_PLUS_MOV: u32 = 0x6f87_aeba;
pub const ST_TAIL_MINUS_MOVQ: u32 = 0x6f87_af04;
pub const ST_TAIL_MINUS_MOV: u32 = 0x6f87_af13;
/// 循环门 jb 站 `0x6f87af2f`（[0f825ffdffff] rel32 −0x2a1→[`ST_TAIL_LOOP_BACK_TARGET`]）。
pub const ST_TAIL_LOOP_GATE: u32 = 0x6f87_af2f;
/// 出口装载站 `0x6f87af3c`（[8b7760] `mov esi,[edi+0x60]`＝顶点阵；对偶
/// edx=[edi+0x54] 生成点基∈[`TAIL_STATION_ROLES`] [9]）。
pub const ST_TAIL_EXIT_LOAD_60: u32 = 0x6f87_af3c;
/// 段循环回边目标 `0x6f87ac94`（回边站 [`ST_TAIL_LOOP_BACK_GATE`] `jb` 目标）。
pub const ST_TAIL_LOOP_BACK_TARGET: u32 = 0x6f87_ac94;
/// 迭代游标步长 `+0x18`＝24B＝2 顶点（站 [`ST_TAIL_CURSOR_ADVANCE`] `8344241018`）。
pub const TAIL_CURSOR_STRIDE: u32 = 0x18;

/// 尾段站行（EV6 §E 逐站字节钉＋语义；`bytes`＝摘要 §5 pin 原值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TailStationRole {
    /// 站址。
    pub station: u32,
    /// 字节钉（摘要 §5 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站语义（EV6 §E 转录句）。
    pub role: &'static str,
}

/// 尾段十二站（首行消费段→第二顶点行→±支双顶点写→游标→循环门→出口装载）：
/// 每迭代两 12B 顶点（[vc+edx−0xc, vc+edx+0xc)，vc＝`[edi+0x60]` 顶点阵）＝quad 两行
/// ×±支四枚半宽消费全谱的写出侧（读侧五站见 `fx_env::lightning`
/// `WIDTH_READ_STATION_ROLES`）。
pub const TAIL_STATION_ROLES: [TailStationRole; 12] = [
    TailStationRole {
        station: 0x6f87_ade0,
        bytes: "f30f10471c",
        role: "第二顶点行宽度读 movss xmm0,[edi+0x1c]→法线分量×w→[esp+0xc]/[esp+0x1c]/xmm4 减项→×0.5f→逐分量写 [eax+ecx+0xc/0x10/0x14]（站 ae2c/ae3e/ae51）",
    },
    TailStationRole {
        station: 0x6f87_ae61,
        bytes: "f30f10471c",
        role: "+支顶点宽度读→xmm4=[esp+0x30]+n·w 三轴→×0.5f→unpcklps（站 0x6f87aea7）",
    },
    TailStationRole {
        station: 0x6f87_aeaa,
        bytes: "660fd66411f4",
        role: "+支 12B 顶点写 movq [ecx+edx−0xc]（x,y 打包）",
    },
    TailStationRole {
        station: 0x6f87_aeba,
        bytes: "894411fc",
        role: "+支顶点 z 写 mov [ecx+edx−4]",
    },
    TailStationRole {
        station: 0x6f87_aebe,
        bytes: "f30f10471c",
        role: "−支顶点宽度读→[esp+0x30/34/38] 减项→×0.5f",
    },
    TailStationRole {
        station: 0x6f87_aed2,
        bytes: "8344241018",
        role: "游标推进 add [esp+0x10],0x18（每迭代 24B＝2 顶点）",
    },
    TailStationRole {
        station: 0x6f87_af04,
        bytes: "660fd61411",
        role: "−支 12B 顶点写 movq [ecx+edx]（x,y 打包）",
    },
    TailStationRole {
        station: 0x6f87_af13,
        bytes: "89441108",
        role: "−支顶点 z 写 mov [ecx+edx+8]",
    },
    TailStationRole {
        station: 0x6f87_af2f,
        bytes: "0f825ffdffff",
        role: "段循环门 cmp esi,[esp+0x2c]→jb 0x6f87ac94（回边站）",
    },
    TailStationRole {
        station: 0x6f87_af35,
        bytes: "8b5754",
        role: "出口装载 edx=[edi+0x54]（生成点基）",
    },
    TailStationRole {
        station: 0x6f87_af3c,
        bytes: "8b7760",
        role: "出口装载 esi=[edi+0x60]（顶点阵）",
    },
    TailStationRole {
        station: 0x6f87_af3f,
        bytes: "684c17bf6f",
        role: "叶体 M 实参 push 0x6fbf174c（＝slot3，[LEAF_M_PUSH_STATIONS] 第 3 站）",
    },
];
/// 折叠点游标拷贝段 `af17..af27`（`[esp+0x30..0x44]→[esp+0x3c..0x48]`＝下一迭代起点
/// 推进）与首行暂存换位站（adb3/adc7/add8 movaps 法线分量换位）。
pub const ST_TAIL_FOLD_CURSOR_COPY: u32 = 0x6f87_af17;
pub const ST_TAIL_FOLD_CURSOR_COPY_END: u32 = 0x6f87_af27;
