//! 闪电条带·E13g 注记升级锚＋E13h 六槽消费序三角角色与保存/装载/卸载站表
//! （SPLAT-STRIP-EV3 §A/§C；2026-12-11 自 `lightning_strip.rs` 外移）。

use super::anchors::{FN_BASE_A_WRAPPER, FN_BASE_B_WRAPPER, FN_THIRD_IDENTITY};
use super::identity::{
    ADDR_IDENT_SRC_END_BASE_A, ADDR_IDENT_SRC_END_BASE_B, ADDR_IDENT_SRC_START,
    ADDR_IDENT_SRC_THIRD,
};
// ── E13g 注记升级锚（EV2 §2/§3；装配谱外成员与柄壳族） ──

/// 记录级 `[rec+0x18]` f32 setter `FUN_6f87b1b0`（24 B；AvgSegLen setter＝域偏移
/// 补钉 +0x18 与 `LightningRecord::avg_seg_len` 在档对合；写站 `0x6f87b1b8`
/// `movss [ecx+0x18],xmm0`＋**自带置脏** `0x6f87b1bd mov [ecx+0x48],1`）。
pub const FN_SETTER_ASL_18: u32 = 0x6f87_b1b0;
/// 记录级 `[rec+0x38]` dword setter `FUN_6f87b1d0`（16 B；**无置脏站**；域业务名
/// 未定谳＝§G5 沿留，产品不建模）。
pub const FN_SETTER_38_REC: u32 = 0x6f87_b1d0;
/// 索引级 `[rec+0x38]` setter `FUN_6f87b1e0`（22 B；`[mgr+8]` 数组按栈参取记录；
/// sister 柄壳 `FUN_6f76f580` callee＝`0x6f76f593`）。
pub const FN_SETTER_38_INDEXED: u32 = 0x6f87_b1e0;
/// resolver 纯转发柄壳 `FUN_6f76f5a0`（24 B；E13e/EV2 §3：`push [ebp+8]` ctx→
/// 第三参＋push edx＋push ecx 透传→getter `FUN_6f766760`→`call FUN_6f87b200`
/// 索引式装配→ret 4＝实参链 (ecx=记录索引, edx=callback, 栈=ctx)）。
pub const FN_RESOLVER_SHELL: u32 = 0x6f76_f5a0;
/// sister 柄壳 `FUN_6f76f580`（28 B；(ecx=索引, [esp+4]=值)→`call FUN_6f87b1e0`
/// 索引级 setter；E8 caller 恰 2 站 0x6f1f5e76/0x6f6b2ba2）。
pub const FN_SISTER_SHELL: u32 = 0x6f76_f580;
/// .data 文件映射尾 VA（E13g §D：rawsz 0x5f000＜vsize 0xa163c ⇒ 基区
/// `[0x6fbf16b8..0x6fbf17dc)` 全在未初始化尾＝BSS 零页，e0300 增补十七先例同类）。
pub const DATA_RAW_TAIL_VA: u32 = 0x6fbb_8000;

// ── E13h 六槽消费序三角角色（SPLAT-STRIP-EV3 §A/§C；SLOT_ROLES＋保存/装载/卸载
//    站表；不接线——绘制段装配消费体＝条带体自身，产品工作阵建模归运行期接线窗） ──

/// 六槽角色（EV3 §A 定谳：恒等源/保存槽/工作阵三角分派）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripSlotRole {
    /// 恒等源：装载基 A/B 的真值源（迷宫恒等填充对它系真值写入）。
    IdentitySource,
    /// 保存槽：状态前段保存设备态、恢复段回载（迷宫恒等填充＝每次提交被保存值
    /// 覆写的死填充）。
    SaveSlot {
        /// 被保存的设备域 ctx 偏移基（基 B=0x16c／基 A=0x13c／矩阵槽带=0x1a4）。
        device_domain: u32,
    },
    /// 工作阵：绘制段写入的顶点变换/纹理平移阵（恒等初值被同段覆写）。
    WorkMatrix {
        /// 装配来源槽地址（slot3←slot2 `0x6fbf171c`；slot5←slot0 `0x6fbf16b8`）。
        source_slot: u32,
    },
}

/// 六槽消费序角色表（槽序 bit0..bit5 ↔ 槽 0..5；槽地址＝[`GATE_FILL_BLOCKS`]
/// `slot_addr` 对合）。EV3 §A 定谳：174c/17ac「非迷宫域零读站」＝EV2 §2.2 普查名单
/// 漏两址勘正——两槽在迷宫域零站成立，但绘制段各有写站与实参站（消费体＝条带体自身）。
pub const SLOT_ROLES: [StripSlotRole; 6] = [
    // slot0 `0x6fbf16b8`：恒等源（abb2/abb7→vt+0x54 装载基 B；abbc/abc1→vt+0x50 装载基 A）
    StripSlotRole::IdentitySource,
    // slot1 `0x6fbf16ec`：设备基 B（ctx+0x16c）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x16c,
    },
    // slot2 `0x6fbf171c`：设备基 A（ctx+0x13c）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x13c,
    },
    // slot3 `0x6fbf174c`：顶点变换工作阵（←slot2；`0x6f87abdd push`＝FUN_6f1aa530 栈参 m）
    StripSlotRole::WorkMatrix {
        source_slot: 0x6fbf_171c,
    },
    // slot4 `0x6fbf177c`：设备矩阵槽带 idx0（ctx+0x1a4+idx·0x40B）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x1a4,
    },
    // slot5 `0x6fbf17ac`：纹理平移阵工作槽（←slot0 拷贝＋FUN_6f1ab2d0→vt+0x5c 卸载）
    StripSlotRole::WorkMatrix {
        source_slot: 0x6fbf_16b8,
    },
];

/// slot3 `0x6fbf174c` 全镜像值站恰 6（EV3 §1 普查：ab01 迷宫 movups 写＋abd9 绘制段
/// movdqu 行 0 写＋abde/ac9c/af40/af4a push imm 实参站）。
pub const SLOT3_ADDR: u32 = 0x6fbf_174c;
pub const SLOT3_CENSUS_STATIONS: [u32; 6] = [
    0x6f87_ab01,
    0x6f87_abd9,
    0x6f87_abde,
    0x6f87_ac9c,
    0x6f87_af40,
    0x6f87_af4a,
];
/// slot4 `0x6fbf177c` 全镜像值站恰 3（ab37 迷宫写＋aba7 保存装填＋b0e9 恢复装填；
/// EV2 §2.2 ARG_177C 在档对合）。
pub const SLOT4_ADDR: u32 = 0x6fbf_177c;
pub const SLOT4_CENSUS_STATIONS: [u32; 3] = [0x6f87_ab37, 0x6f87_aba7, 0x6f87_b0e9];
/// slot5 `0x6fbf17ac` 全镜像值站恰 4（ab6d 迷宫写＋aff0 装填＋b017 movdqu 写＋
/// b047 卸载装填）。
pub const SLOT5_ADDR: u32 = 0x6fbf_17ac;
pub const SLOT5_CENSUS_STATIONS: [u32; 4] = [0x6f87_ab6d, 0x6f87_aff0, 0x6f87_b017, 0x6f87_b047];

/// 保存/装载/卸载站 op 命名（EV3 §3 站表十站；`load_station`＝mov imm32 指令起点，
/// `call_station`＝[`STRIP_BODY_STATIONS`] seq 对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotStateOp {
    /// mov imm32 起点（槽指针装填指令地址）。
    pub load_station: u32,
    /// call 站（wrapper/直呼 callee 调用点）。
    pub call_station: u32,
    /// callee。
    pub callee: u32,
    /// 操作槽地址。
    pub slot_addr: u32,
    /// op 语义（EV3 §3 站表原句）。
    pub op: &'static str,
}

/// 站间 mov 十站命名表（EV3 §C：前段五站＋slot5 装配两站＋恢复三站；b008＝b007
/// `mov ecx,0x6fbf16b8` 的 imm 起点＝恒等源站〔属 abb2 站；EV2 已按地址归类、EV3 补
/// op 语义〕）。前段 mov imm32 站恰 5＝互斥完备（[`FRONT_SEGMENT_STATIONS`]）。
pub const SLOT_STATE_OPS: [SlotStateOp; 10] = [
    SlotStateOp {
        load_station: 0x6f87_ab92,
        call_station: 0x6f87_ab97,
        callee: 0x6f0e_3ad0,
        slot_addr: ADDR_IDENT_SRC_END_BASE_B,
        op: "设备基 B 保存→slot1（直呼 FUN_6f0e73c0，ctx+0x16c）",
    },
    SlotStateOp {
        load_station: 0x6f87_ab9c,
        call_station: 0x6f87_aba1,
        callee: 0x6f0e_3a00,
        slot_addr: ADDR_IDENT_SRC_END_BASE_A,
        op: "设备基 A 保存→slot2（直呼 FUN_6f0e7340，ctx+0x13c）",
    },
    SlotStateOp {
        load_station: 0x6f87_aba6,
        call_station: 0x6f87_abad,
        callee: 0x6f0e_39f0,
        slot_addr: ADDR_IDENT_SRC_THIRD,
        op: "矩阵槽带 0 保存→slot4（直呼 FUN_6f0e7260，ctx+0x1a4）",
    },
    SlotStateOp {
        load_station: 0x6f87_abb2,
        call_station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_START,
        op: "恒等装载→设备基 B（vt+0x54）",
    },
    SlotStateOp {
        load_station: 0x6f87_abbc,
        call_station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_START,
        op: "恒等装载→设备基 A（vt+0x50）",
    },
    SlotStateOp {
        load_station: 0x6f87_afef,
        call_station: 0x6f87_b041,
        callee: 0x6f1a_b2d0,
        slot_addr: SLOT5_ADDR,
        op: "平移列累加（纹理平移阵）＝translate_column_accum 装配（slot5）",
    },
    SlotStateOp {
        load_station: 0x6f87_b046,
        call_station: 0x6f87_b04d,
        callee: FN_THIRD_IDENTITY,
        slot_addr: SLOT5_ADDR,
        op: "vt+0x5c 槽带装载（slot5 卸载）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0d4,
        call_station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_END_BASE_B,
        op: "基 B 恢复（vt+0x54，←slot1）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0de,
        call_station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_END_BASE_A,
        op: "基 A 恢复（vt+0x50，←slot2）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0e8,
        call_station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
        slot_addr: ADDR_IDENT_SRC_THIRD,
        op: "vt+0x5c 槽带 0 恢复（←slot4）",
    },
];

/// 状态前段保存/装载五站 imm32 起点恰 5（EV3 §C 互斥完备断言面：
/// [0x6f87ab92, 0x6f87abc6)＝保存三站＋恒等装载两站）。
pub const FRONT_SEGMENT_STATIONS: [u32; 5] = [
    0x6f87_ab92,
    0x6f87_ab9c,
    0x6f87_aba6,
    0x6f87_abb2,
    0x6f87_abbc,
];

/// slot3 工作阵拷贝链三行（EV3 §1.2：movdqu slot2 三行 `0x6fbf171c/172c/173c`→
/// slot3 `0x6fbf174c/175c/176c`＝保存的基 A 阵复制→条带顶点按保存的基 A 阵变换
/// 〔设备基已先置恒等〕）。
pub const SLOT3_COPY_ROWS: [(u32, u32); 3] = [
    (0x6f87_abc6, 0x6f87_abd5), // 171c→174c 行 0
    (0x6f87_abe2, 0x6f87_abea), // 172c→175c 行 1
    (0x6f87_abf2, 0x6f87_abfa), // 173c→176c 行 2
];
/// `push 0x6fbf174c`（EV3 §1.2 站 0x6f87abdd＝[`matrix_point_xform`] 栈参 m＝顶点
/// 变换矩阵；af3f/af49 循环内同参复用）。
pub const ST_SLOT3_M_PUSH: u32 = 0x6f87_abdd;

/// slot5 纹理平移阵装配链锚（EV3 §1.3 [0x6f87afc7, 0x6f87b052)；除数门真值表已由
/// EV4 §B 定谳＝[`tex_divisor`]，本窗 §2.1 装配段全转录消费）。链序＝除数门
/// （ucomiss [esi+0x40] TexCoordScale vs 0.0f→lahf/test ah,0x44/jp→替换支 1.0f）→
/// 相位 `[esi+0x7c]` ÷除数→slot5←slot0 三行 movdqu（b004/b01b/b031→b013/b029/b039）→
/// v=(&[esp+0x3c]) z/pad 清零→相位取负（xorps −0.0 mask）存 `[esp+0x40]`→
/// [`translate_column_accum`]→vt+0x5c 卸载。
pub const ST_TEX_DIVISOR_UCOMISS: u32 = 0x6f87_afcc;
/// 除数替换支 `movss xmm0,[0x6f950d8c]`（=1.0f）。
pub const ST_TEX_DIVISOR_SUBST_1: u32 = 0x6f87_afd9;
/// 相位装载 `movss xmm1,[esi+0x7c]`。
pub const ST_TEX_PHASE_LOAD: u32 = 0x6f87_afe1;
/// 相位除法 `divss xmm1,xmm0`。
pub const ST_TEX_PHASE_DIV: u32 = 0x6f87_afea;
/// 平移向量 v z 槽清零 `[esp+0x44]=0`。
pub const ST_TEX_V_CLEAR_Z: u32 = 0x6f87_aff4;
/// 平移向量 v pad 清零 `[esp+0x48]=0`。
pub const ST_TEX_V_CLEAR_PAD: u32 = 0x6f87_affc;
/// 相位取负 `xorps xmm1,[0x6f95a590]`（−0.0×4 lane mask）。
pub const ST_TEX_PHASE_NEG: u32 = 0x6f87_b00c;
/// 取负相位存 v.y `movss [esp+0x40],xmm1`。
pub const ST_TEX_PHASE_STORE: u32 = 0x6f87_b023;
/// 平移向量 v 缓冲基 `[esp+0x3c]`＝(变换后 start.x〔EV2 §B 出参缓冲残留〕, −uv 相位, 0)。
pub const TEX_TRANSLATE_V_BUF: u32 = 0x3c;
