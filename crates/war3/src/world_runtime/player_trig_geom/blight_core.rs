//! blight 地形写方域核（E-0278 增补（JGAP-EV）§Q5 消费，2026-12-07 JGAP-Q6-W）。
//!
//! **证据契约**：
//! ① 定位：`SetBlightLoc` 写方核 `FUN_6f472160`（SetBlight 同体）、blight tile
//!    核 `FUN_6f473180` 调用站、荒地刷写原语 `0x6f473a70`（E-0327 U3 两写方核
//!    共驱）的站级转录与记录面。
//! ② 证据锚：`evidence/summaries/jgap-ev-static.txt` §Q5（786..839 行）＋
//!    `docs/evidence/e0278.md` 增补（JGAP-EV）＋`docs/evidence/e0327.md` §4
//!    C8.1/U3＋`evidence/summaries/e0328-supp1-static-asm.txt`（三体前段＋
//!    SetBlight 本体）；JGAP-Q6-W 消费窗零桥 capstone 补录（0x6f1f3f80 全 32 条、
//!    FUN_6f472160 尾段至 ret 0xc、0x6f473a70 全 69 条、0x6f1f4030 全 35 条、
//!    FUN_6f472530 至 ret 8、FUN_6f472320 尾）——读数入 e0278.md 消费注记。
//! ③ 机械转录：坐标/半径对齐走 `geom_region::align_blight_coord` 单源
//!    （±64/128 软浮点形）＋本档 `align_blight_radius`（恒 +64 形，无符号门）；
//!    掩码=`1u16<<(slot&31)` 16 位移位 movzx；刷写原语=负→0＋上界钳
//!    （cmovb 无符号）＋flag 分支行循环；全软浮点走 `math::softfloat`。
//! ④ 显式沿留：tile 核体未逐（内部 7 刷写站＝依赖接口登记）；行填两 callee
//!    `FUN_6f2332d0`/`FUN_6f2334f0` 体未逐（行站记录承载）；`0x6f1ce680` 网格
//!    对象原点/缩放未取（格量化沿既有 U-M12 口径）；布防事件 `0x4fb0000`/
//!    回调 `FUN_6f472880`＝记录承载不点火；`0x6fbb81e0`（tile 核前段第二
//!    软乘常量）值未取。

use crate::math::softfloat::{soft_add, soft_div, soft_f32_to_i32, soft_fmod, soft_mul, soft_sub};
use crate::world_runtime::camera_fog::fog_map::bresenham_circle_spans;
use crate::world_runtime::player_trig_geom::geom_region::{
    align_blight_coord, BLIGHT_HALF_STEP, BLIGHT_STEP,
};
use crate::world_runtime::softfloat::int_to_f32;

pub mod ev6_contracts;
pub use ev6_contracts::*;

/// `SetBlightLoc` 写方核入口 `FUN_6f472160`（SetBlight 0x6f1f3f20 共体）。
pub const FN_BLIGHT_LOC_CORE: u32 = 0x6f47_2160;
/// blight tile 核入口 `FUN_6f473180`（唯一 E8 调用者=0x6f472288∈FUN_6f472160，
/// jgap-ev-static §Q5 站位对合）。
pub const FN_BLIGHT_TILE_CORE: u32 = 0x6f47_3180;
/// 荒地刷写原语 `0x6f473a70`（E-0327 U3：SetBlightLoc/SetBlightRect 两写方核
/// 共驱＋tile 核体内自驱）。
pub const FN_BLIGHT_BRUSH: u32 = 0x6f47_3a70;
/// 刷写调用面（jgap §Q5＋本窗补录归属勘正：0x6f4724ca∈`FUN_6f472320`
/// SetBlightPoint 核——摘要原记「∈FUN_6f472160」为归属失准；0x6f472765∈
/// `FUN_6f472530` SetBlightRect 核）。
pub const FN_BLIGHT_POINT_CORE: u32 = 0x6f47_2320;
pub const FN_BLIGHT_RECT_CORE: u32 = 0x6f47_2530;
/// tile 核刷写站表（jgap-ev-static §Q5 直录；R160 勘正：体内恰 6 站＝esi==2
/// 五站＋单格一站，第 7 站 0x6f473a5a∉FUN_6f473180∈FUN_6f473a10——粗区间
/// 归并勘误已归档，数组保留 7 站值＝原直录面）。
pub const TILE_CORE_BRUSH_SITES: [u32; 7] = [
    0x6f47_3355,
    0x6f47_336e,
    0x6f47_3382,
    0x6f47_339e,
    0x6f47_33b3,
    0x6f47_3983,
    0x6f47_3a5a,
];
/// 布防事件 ID `0x4fb0000`（loc/rect/point 三核共用）。
pub const BLIGHT_EVENT_4FB0000: u32 = 0x04fb_0000;
/// 布防回调 `FUN_6f472880`（消费域＝事件系统，沿留）。
pub const FN_BLIGHT_EVENT_CALLBACK: u32 = 0x6f47_2880;
/// 移除路 stat 写 tag 对（`FUN_6f02f230` edx 实参；FUN_6f472160/FUN_6f472320
/// 两核同形直录）。
pub const BLIGHT_REMOVE_STAT_TAGS: [u32; 2] = [0x6f47_2bd0, 0x6f47_2bf0];
/// 置位行填原语（0x6f473a70 flag≠0 支行循环体）。
pub const FN_BRUSH_ROW_FILL_SET: u32 = 0x6f23_32d0;
/// 清位行填原语（flag==0 支行循环体）。
pub const FN_BRUSH_ROW_FILL_CLEAR: u32 = 0x6f23_34f0;

/// `[player+0x30]` slot byte → 玩家掩码（本体 0x6f1f3f95..0x6f1f3fa1 直录：
/// `mov edx,1; shl dx,cl; movzx esi,dx`——16 位移位 count 掩 &31，slot≥16 全
/// 位移出＝0；slot<16 常规位；**C-B23 EV4 复钉站=[`BIT15_WRITE_SLOT_SITE`]/
/// [`BIT15_WRITE_SHL_SITE`]/[`BIT15_WRITE_MOVZX_SITE`]＝bits0..15=玩家
/// 0..15 定谳承载**）。
#[inline]
pub fn blight_slot_mask(slot: i32) -> u32 {
    let k = (slot as u32) & 31;
    if k >= 16 {
        0
    } else {
        u32::from(1u16 << k)
    }
}

/// blight 半径 128 对齐（FUN_6f472160 第三软算 0x6f472225..0x6f472258 直录）：
/// **恒 `+64`**（无中心符号门——与 `align_blight_coord` 的 ±64 门分立），
/// `t = soft_add(v, 64.0); soft_sub(t, soft_fmod(t, 128.0))`。向量：0→0.0f、
/// 1→0.0f、128→128.0f、256→256.0f（位型）。
#[inline]
pub fn align_blight_radius(v: f32) -> f32 {
    let t = soft_add(v, BLIGHT_HALF_STEP);
    let rem = soft_fmod(t, BLIGHT_STEP);
    soft_sub(t, rem)
}

/// `0x6f473a70` 荒地刷写原语站级转录记录（JGAP-Q6-W 补录全 69 条；`ret 0x18`
/// ＝6 栈参）。行填两 callee 体未逐＝行站实参记录承载。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlightBrushCall {
    /// `[ebp+8]` 分支旗（true=置位行填 `FUN_6f2332d0`／false=清位
    /// `FUN_6f2334f0`；0x6f473ab3 `cmp [ebp+8],0; je` 直录）。
    pub add: bool,
    /// `[ebp+0xc]` 行填值（三核调用面=玩家掩码 `1<<slot`）。
    pub value: u32,
    /// 入参四角 `(x0,y0,x1,y1)`（格界，未钳原值）。
    pub cells_in: [i32; 4],
    /// 钳后四角（负→0〔test+cmovs〕；上界 `[this+0x60]-1`/`[this+0x6c]-1`
    /// 〔cmp+cmovb 无符号〕）。
    pub cells_clamped: [i32; 4],
    /// 网格宽高界 `(W, H)`（this 槽 `[+0x60]`/`[+0x6c]`——宿主显式供给）。
    pub grid_wh: (i32, i32),
    /// 行填原语 VA（true=`0x6f2332d0`／false=`0x6f2334f0`）。
    pub row_fill_fn: u32,
    /// 逐行站实参 `(row, x0, x1)`（行序 y0..=y1 含端〔inc/cmp/jbe 回环直录〕；
    /// 空＝y0>y1 跳过〔cmp/ja 无符号〕或零宽）。
    pub row_calls: Vec<(i32, i32, i32)>,
}

/// `0x6f473a70` 全体转录（JGAP-Q6-W 补录 3）：负→0；钳 `[0,W-1]×[0,H-1]`；
/// `flag≠0→FUN_6f2332d0`／`==0→FUN_6f2334f0` 行循环 `y0..=y1`（y0>y1 零行）。
/// `grid_wh`＝宿主供给的网格界（引擎 this 槽字段读形）。
pub fn blight_brush_6f473a70(
    grid_wh: (i32, i32),
    add: bool,
    value: u32,
    cells: [i32; 4],
) -> BlightBrushCall {
    let clamp_axis = |v: i32, bound: i32| -> i32 {
        let v = if v < 0 { 0 } else { v }; // test+cmovs
        if (bound as u32) < (v as u32) {
            bound // cmp+cmovb（无符号比较小者胜）
        } else {
            v
        }
    };
    let (w_m1, h_m1) = (grid_wh.0.wrapping_sub(1), grid_wh.1.wrapping_sub(1));
    let clamped = [
        clamp_axis(cells[0], w_m1),
        clamp_axis(cells[1], h_m1),
        clamp_axis(cells[2], w_m1),
        clamp_axis(cells[3], h_m1),
    ];
    let (x0, y0, x1, y1) = (clamped[0], clamped[1], clamped[2], clamped[3]);
    let mut row_calls = Vec::new();
    // cmp esi,edi; ja skip → y0>y1（无符号）零行；否则 do-while y0..=y1。
    if (y0 as u32) <= (y1 as u32) {
        let mut row = y0;
        loop {
            row_calls.push((row, x0, x1));
            if row == y1 {
                break;
            }
            row += 1;
        }
    }
    BlightBrushCall {
        add,
        value,
        cells_in: cells,
        cells_clamped: clamped,
        grid_wh,
        row_fill_fn: if add {
            FN_BRUSH_ROW_FILL_SET
        } else {
            FN_BRUSH_ROW_FILL_CLEAR
        },
        row_calls,
    }
}

/// tile 核调用站记录（FUN_6f472288 推参序直录：ecx=grid、栈 add/mask/
/// &{ax,ay,0}/&r'；体未逐＝依赖接口沿留，内部 7 刷写站见
/// [`TILE_CORE_BRUSH_SITES`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlightTileCoreCall {
    pub add: bool,
    pub player_mask: u32,
    /// 对齐中心（`&{ax,ay,0}` 三元前两域；tile 核 [ebp+0x10]→[esi]/[esi+4] 读形）。
    pub center_aligned: [f32; 2],
    /// 对齐半径（`&r'`；tile 核 [ebp+0x14] 域读形）。
    pub radius_aligned: f32,
}

/// `FUN_6f472160` SetBlightLoc 写方核站级转录记录（e0278 面⑦＋JGAP-Q6-W
/// 补录 1/2；SetBlight 0x6f1f3f20 共体——同一核，产品 SetBlight 臂格效果同
/// 口径已落 E-0328 域）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlightLocWriteRecord {
    /// `[player+0x30]` slot byte → 掩码（[`blight_slot_mask`] 形）。
    pub player_mask: u32,
    /// 域钳后中心（0x6f02f150→核 ECX 对）。
    pub center_in: [f32; 2],
    /// 两轴 128 对齐中心（`align_blight_coord` 单源）。
    pub center_aligned: [f32; 2],
    /// radius 实参（edx 直通；本体 0x6f1f3fc1 `mov edx,[ebp+0x10]`）。
    pub radius_in: f32,
    /// 恒 +64 形 128 对齐半径（[`align_blight_radius`]）。
    pub radius_aligned: f32,
    /// add 分支旗（本体 `[ebp+0x14]`；native 签名 `(Hplayer;Hlocation;RB)V`
    /// 第四参）。
    pub add: bool,
    /// tile 核调用站（FUN_6f472288；**add 两支共达**——分支在核返回后
    /// `test esi,esi`）。
    pub tile_core: BlightTileCoreCall,
    /// add≠0：布防（0x6f02f3c0 七推形：esi、callback、0、0、0x4fb0000、0、
    /// &r'；ecx=&ax、edx=&ay）＝true；add==0：false。
    pub event_armed: bool,
    /// add==0：移除路 stat 写 tag 对（FUN_6f3f7f90 walk→FUN_6f02f230(0x6f472bd0)
    /// →FUN_6f472d60→FUN_6f02f230(0x6f472bf0)）；add≠0：None。
    pub remove_stat_tags: Option<[u32; 2]>,
}

/// `FUN_6f472160` 写方核转录（ecx=&点、edx=radius、栈 add/mask/0；JGAP-Q6-W
/// 补录 2 全 138 条站级）。纯函数——格效果与日志落库由臂侧编排
/// （apply_blight_cells 单源）。
pub fn blight_loc_write_6f472160(
    slot: i32,
    center_in: [f32; 2],
    radius_in: f32,
    add: bool,
) -> BlightLocWriteRecord {
    let mask = blight_slot_mask(slot);
    let ax = align_blight_coord(center_in[0]);
    let ay = align_blight_coord(center_in[1]);
    let r = align_blight_radius(radius_in);
    BlightLocWriteRecord {
        player_mask: mask,
        center_in,
        center_aligned: [ax, ay],
        radius_in,
        radius_aligned: r,
        add,
        tile_core: BlightTileCoreCall {
            add,
            player_mask: mask,
            center_aligned: [ax, ay],
            radius_aligned: r,
        },
        event_armed: add,
        remove_stat_tags: if add {
            None
        } else {
            Some(BLIGHT_REMOVE_STAT_TAGS)
        },
    }
}

// ===== BLIGHT-W2（R160 增补（BLIGHT-EV2）契约消费 C-B1..C-B7，2026-12-07） =====
//
// 主证：docs/evidence/e0278.md 增补（BLIGHT-EV2，R160）＋
// evidence/summaries/blight-ev2-static.txt（S0/A/B+B2/C/D/E/F/G/L/N 节）。
// 沿留（显式不猜）：FUN_6f231ea0 行窗表生成式逐项／0x6f41 两站深体／效果注册表
// 派发站（FXENV 域）／FUN_6f473a10 死码候选裁决／esi≥3 支 ±384 世界重建逐项／
// bit15 业务名／FUN_6f472930 [+0x40] 清理路径 0x6fb59398 阈语义／GridGeom 字段
// 值域（origin/invScale 运行期值）。

/// C-B3：`0x6f1ce680` 格网坐标变换核（体=[0x6f1ce680,0x6f1ce718) 61 条 ret 0x10；
/// E8 调用者 28 站＝雾带/blight 三核/地形带/natives 共享原语）。
pub const FN_GRID_XFORM_6F1CE680: u32 = 0x6f1c_e680;
/// C-B1/C-B8：`FUN_6f231ea0` 行窗表生成器（ecx=r/edx=&out{3 dword}；8B/行
/// {dx0,dx1}）。**C-B8 生成式定谳（EV3 ①）＝FUN_6f231e40 缓存槽（DAT_6fbe47a8
/// 容量/DAT_6fbe47ac 基址，miss→FUN_6f2331d0 Bresenham 1/8 圆弧）→镜像 2R+1
/// 行＋中心 Span[r]={−r,+r} 半宽内插（e0323 K-2④＋e0259 §127）**——产品消费
/// =单源 `camera_fog::fog_map::bresenham_circle_spans`＋[`row_window_table`]
/// （引擎缓存/重建体沿留）。
pub const FN_ROW_WINDOW_TABLE_6F231EA0: u32 = 0x6f23_1ea0;
/// tile 核 `FUN_6f473180` 内行窗表释放站（FUN_6f1205ce(表,0x6fb8302c,−2,0)）。
pub const TILE_CORE_ROW_TABLE_TAG: u32 = 0x6fb8_302c;
/// `FUN_6f473a10`＝世界两点刷写辅助体（体=[0x6f473a10,0x6f473a67) 38 条
/// ret 0xc：两点→0x6f1ce680×2→0x6f473a70(flag,value,x0,y0,x1,y1)）。
/// **C-B11 死码定谳（EV3 ④）＝四通道完备性全零**（E8 直调 0／E9 尾跳 0／
/// .text imm32 0／全文件 imm32 0〔.data/.rdata 全节含〕；完备性论据=直接
/// 转移仅 E8/E9 rel32 两形、绝对编码 push/mov/C7/jmp [imm]/数据指针/跳表
/// 基址全以 imm32 字面量字节形态在镜像＝全文件扫覆盖）；**零消费面不落码
/// 只注记**；callee 0x6f473a70 活（E8 9 站＝SetBlightPoint/SetBlightRect/
/// tile 核 6 站＋死码体内 0x6f473a5a）；残余=运行期改写面不在静态域（固有界）；
/// **C-B22 EV4 L7 四通道复验全零沿守**）。
pub const FN_TWO_POINT_BRUSH_6F473A10: u32 = 0x6f47_3a10;
/// **C-B22 死码定谳（EV4 L7 自 EV3「登记不消费」升格）**：`FUN_6f473080`
/// 四通道（E8/E9/.text imm/全文件 imm）全零＋死码两候选 vt 带 dump 零出现
/// ＝无虚调入口；体=[0x6f473080,0x6f4730a5) 19 条 ret 4 复钉＝[实例 vt+4]
/// dispose＋FUN_6f04d1f0 池归还形（callee 库引 E-0017 池归还原语/E-0115
/// freelist 入栈非析构）。零消费零转录。
pub const FN_GENERATOR_DISPOSE_CANDIDATE_6F473080: u32 = 0x6f47_3080;
/// 单格支公共尾站 0x6f4739ee（世界矩形重建＋0x6f0304f0(dl=0x20) 寻路位写）。
pub const TILE_CORE_SINGLE_TAIL_SITE: u32 = 0x6f47_39ee;

/// C-B7：寻路位写原语 `0x6f0304f0`（dl=0x20；产品单源=geom_region
/// `apply_blight_pathing_bit`——4×4 通行子格高字节位写）。
pub const FN_PATH_BIT_WRITE_6F0304F0: u32 = 0x6f03_04f0;
/// C-B7：寻路位读原语 `FUN_6f030e80`（17 条；位参 (bit<<24|bit) 打包→
/// `FUN_6f030d70` 查询核）。
pub const FN_PATH_BIT_READ_6F030E80: u32 = 0x6f03_0e80;
/// C-B7：`IsPointBlighted 0x6f1e8250 "(RR)B"` 薄包装（9 条；native 表
/// 1299 行在库对合——产品臂 misc_ui_flow world_aux blight_at 同口径）。
pub const FN_IS_POINT_BLIGHTED: u32 = 0x6f1e_8250;
/// `FUN_6f030e80` 16 站中 0x20 位读者恰 4 站（N12：IsPointBlighted＋0x6f41
/// 建造域两站＋0x6f6a 单位域）。
pub const PATH_BIT_0X20_READERS: [u32; 4] = [0x6f1e_825d, 0x6f41_cb16, 0x6f41_da8e, 0x6f6a_39d4];
/// 0x6f41 建造域两消费站（深体沿留＝建筑窗接口）。
pub const BUILD_DOMAIN_CONSUME_SITES: [u32; 2] = [0x6f41_cb16, 0x6f41_da8e];
/// 站 0x6f41cb16 含入体（FUN_6f41cac0＝腐地需求监视体；C-B9 深体已转录——
/// 见 [`build_blight_monitor_6f41cac0`]）。
pub const FN_BUILD_CONSUME_HOST_1: u32 = 0x6f41_cac0;

/// C-B5：可破坏物类 tag 常量（`FUN_6f6a4440`＝`mov eax,0x2b773364; ret` 2 条直书）。
pub const DESTRUCT_CLASS_TAG: u32 = 0x2b77_3364;
/// tag 取数体。
pub const FN_DESTRUCT_TAG_GETTER: u32 = 0x6f6a_4440;
/// C-B5：visitor 动作核 `FUN_6f6a63f0`（12 条：`[obj+0x20]&0x100` 门→
/// `call [vt+0x98]` 可破坏物致死槽＋`or [obj+0x20],0x100` 标记→
/// `FUN_6f6a6d60(obj,0)` 死亡状态投递）。
pub const FN_DESTRUCT_KILL_CORE: u32 = 0x6f6a_63f0;
/// 已致死旗（`[obj+0x20]` 位 0x100——回调可重入门）。
pub const DESTRUCT_FLAG_KILLED: u32 = 0x100;
/// 可破坏物致死 vtable 槽（vt+0x98）。
pub const VT_SLOT_DESTRUCT_KILL: u32 = 0x98;
/// 死亡状态投递体 `FUN_6f6a6d60(obj,0)`。
pub const FN_DESTRUCT_DEATH_DISPATCH: u32 = 0x6f6a_6d60;
/// 类 tag 同判原语 `FUN_6f02fbf0`（tag vs getter 值）。
pub const FN_VISITOR_TAG_CMP: u32 = 0x6f02_fbf0;
/// 布防回调 `FUN_6f472880` 的 dword 引用登记站（三核布防形：FUN_6f02f3c0
/// 七推 (&r',0,0x4fb0000,0,0,callback,mask)＋ecx=&ax/edx=&ay）。
pub const VISITOR_CALLBACK_ARM_SITES: [u32; 3] = [0x6f47_2293, 0x6f47_2475, 0x6f47_2773];

/// C-B6：效果消息 ID（vt+0x0c 消息门 `[arg+8]==0xd01c1`）。
pub const EFFECT_MSG_PERIODIC: u32 = 0x0d01c1;
/// CEffectBlight vtable 实基（R160 勘正：0x6f9adca8；0x6f9adca0=前类
/// `InstanceGenerator<CEffectBlight>` 尾槽——G 节 64 槽 dump 以旧基起算，
/// 槽偏移−8=实基偏移；**EV4 dword 复读定谳：本址=CEffectBlight COL 场
/// [`EFFECT_COL_FIELD`] 0x6f9adca4 后沿，30 槽 +0x00..+0x77、+0x78=
/// [`EFFECT_CLASS_RECORD_ADDR`] 封界，30 槽值表=[`EFFECT_VT_SLOTS`]）**。
pub const EFFECT_VT_BASE: u32 = 0x6f9a_dca8;
/// G 节 dump 旧基（InstanceGenerator<CEffectBlight> 尾槽 0x6f472a90）。
pub const EFFECT_VT_LEGACY_DUMP_BASE: u32 = 0x6f9a_dca0;
/// vt+0x0c 消息门体 `FUN_6f473050`（13 条：cmp [arg+8],0xd01c1→je 命中支
/// `push 1; call FUN_6f472930`→mov eax,1; ret 4；miss→xor eax; ret 4）。
pub const FN_EFFECT_MESSAGE_GATE: u32 = 0x6f47_3050;
/// 重布防体 `FUN_6f473b10`（26 条：FUN_6f043700(&[+0x24],0xd01c1,period…) 重布防
/// 〔[+0x48]=period f32，min 门 [0x6fb69c44]〕＋FUN_6f472930(1)；vt 归属沿留——
/// 不在 G 节 64 槽 dump 内，调用链未逐站钉死，不与消息门混并）。
pub const FN_EFFECT_REARM: u32 = 0x6f47_3b10;
/// 步进体 `FUN_6f472930`（**C-B14 计数勘正（EV3 ⑦）＝74 条 ret 4、体末址
/// 0x6f472a0d〔EV2 记 65 条＝计数口径差〕**；E8 调用者 4 站=0x6f405fcb∈
/// FUN_6f405ed0/0x6f472c5d∈FUN_6f472bf0/0x6f473067∈FUN_6f473050/0x6f473b4b∈
/// FUN_6f473b10）。
pub const FN_EFFECT_STEP: u32 = 0x6f47_2930;
/// 移除重驱 walk `FUN_6f472bf0`（56 条：[+0x38]≠0∧[+0x20]&1 门→FUN_6f03e260
/// 区域命中→FUN_6f472930(0)＝blight 移除后重叠效果各自重刷）。
pub const FN_EFFECT_REDISPATCH_WALK: u32 = 0x6f47_2bf0;
/// walk 旗支 `FUN_6f472bd0`（10 条：[+0x20]&0x200 门→FUN_6f405ed0）。
pub const FN_EFFECT_WALK_FLAGS: u32 = 0x6f47_2bd0;
/// 布防核 `FUN_6f02f3c0`（0x4fb0000 半径空间查询——E-0269 域归属）。
pub const FN_SPACE_ENUM_RADIUS: u32 = 0x6f02_f3c0;
/// 效果四CC 键 `'Xbli'`（0x58626c69；getter FUN_6f472d90/FUN_6f472d60 双体
/// 〔R152「旗写」勘误坐实＝fourCC getter〕；在库引用恰 3 站＝getter×2＋
/// 0x6f4730bd）。**C-B10 勘正（EV3 ③）：0x6f4730bd＝注册桩 0x6f4730b0 内
/// `mov ecx,0x58626c69` 站**——EV2「chunk-save tag 站」读法随注册站定谳
/// 退役＝Agile 类注册 boot 带站；EV2「含入=FUN_6f473080」＝find_entry 回溯
/// 归并形（体实止 0x6f4730a4）。
pub const FOURCC_XBLI: u32 = 0x5862_6c69;
/// 工厂单例槽（`InstanceGenerator<CEffectBlight>` [0x6fbe7988]；生成器 vt
/// 0x6f9adc98＝静态初始化站 0x6f00b336 直书）。**C-B10 定谳（EV3 ③⑧）：
/// 注册/派发通道归属 Agile tag 树域（E-0211/E-0239），非 FXENV E-0313**——
/// create 槽 FUN_6f472c80 零 E8 成因＝借出函数 [mgr+0x10] 体静态不可达
/// （0x6fbc5fb0 BSS 单例无文件镜像）＝运行期虚调派发（e0245 §33 借出链
/// 第四互证）。
pub const EFFECT_GENERATOR_SINGLETON: u32 = 0x6fbe_7988;
/// FloatMini 子对象 vt（TIMER-W2 常量互证）。
pub const EFFECT_FLOATMINI_VT: u32 = 0x6f96_fd80;
/// CAgent 基 vt（TIMER-W2 互证）。
pub const EFFECT_CAGENT_BASE_VT: u32 = 0x6f95_254c;
/// 步进体清理支 stat 通知 tag（FUN_6f02f230 edx 实参站 0x6f4729fa）。
pub const EFFECT_STEP_STAT_TAG: u32 = 0x6f47_2ab0;
/// 清理支阈值常量槽（0x6fb59398；**C-B14 值域定谳（EV3 ⑦）＝(float)0.001**
/// u32 0x3a83126f、.data raw 文件镜像 raw=6f12833a；体站 0x6f4729bb movss）。
pub const EFFECT_STEP_CLEANUP_TH: u32 = 0x6fb5_9398;

/// blight/雾 128 格 u16 玩家掩码格网（C-B2 消费：引擎网格对象 `[+0x34]` 缓冲
/// 基的稀疏承载——键=128 格下标、值=u16 cell 位型〔bit15＋玩家位〕；引擎
/// buf 基+log2W 寻址形见 [`row_fill_set`] 档注）。
pub type BlightCellGrid = std::collections::BTreeMap<(i32, i32), u16>;

/// C-B2/C-B3：网格对象显式输入面（引擎 this 槽字段——字段**值域**沿留，
/// 宿主按地形域显式供给；字段偏移＝引擎直录）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridGeom {
    /// `[+0x48]` origin X／`[+0x44]` origin Y（世界原点）。
    pub origin: [f32; 2],
    /// `[+0x70]` X 逆缩放／`[+0x74]` Y 逆缩放。
    pub inv_scale: [f32; 2],
    /// `[+0x60]` W／`[+0x6c]` H（格数）。
    pub wh: (i32, i32),
    /// `[+0x68]` log2(W)（行寻址移位量）。
    pub log2_w: u32,
}

/// C-B3：`0x6f1ce680` 转录（ecx=grid、栈 (x*,y*,out_cx*,out_cy*)）：
/// `cx=int(soft_mul(soft_sub(x,[+0x48]),[+0x70]))`、cy 同构 Y（soft_sub
/// 0x6f0528b0＋soft_mul 0x6f0527e0＋f→i 0x6f052f30）；尾＝无符号钳
/// `[0,W−1]×[0,H−1]`（sar31/not/and 分支无分支形位型：负→0、正超→界）。
#[inline]
pub fn grid_cell_of(geom: &GridGeom, x: f32, y: f32) -> (i32, i32) {
    let cx = soft_f32_to_i32(soft_mul(soft_sub(x, geom.origin[0]), geom.inv_scale[0]));
    let cy = soft_f32_to_i32(soft_mul(soft_sub(y, geom.origin[1]), geom.inv_scale[1]));
    let clamp = |v: i32, bound: i32| -> i32 {
        let m1 = bound.wrapping_sub(1);
        // cmp v,m1; jbe keep（无符号）；else sar31(v);not;and m1。
        if (v as u32) <= (m1 as u32) {
            v
        } else {
            (!v.wrapping_shr(31)) & m1
        }
    };
    (clamp(cx, geom.wh.0), clamp(cy, geom.wh.1))
}

/// C-B2：`FUN_6f2332d0` 置位行填转录（体=[0x6f2332d0,0x6f23335a) 61 条
/// ret 0x10；ecx=grid、栈 row,x0,x1,value）。row≥H（[+0x6c]）jae 退；
/// 行基 `[+0x34]+(row<<[+0x68])×2`（引擎 buf 基+log2W 寻址——产品稀疏 map
/// 位等价承载，寻址形不落内存布局）；x0 负→0（test+cmovs）、x1≥W−1 钳
/// （dec+cmp+cmovge）；**逐 cell `or u16,value`**（引擎 x0 奇偶预处理＋双字
/// `or esi=(value<<16)|value` 合并写＝位等价逐 cell 形转录）。
pub fn row_fill_set(
    grid: &mut BlightCellGrid,
    row: i32,
    x0: i32,
    x1: i32,
    h: i32,
    w: i32,
    value: u16,
) {
    // cmp row,[this+0x6c]; jae 退（无符号形：负 row 转大无符号恒 ≥H）。
    if (row as u32) >= (h as u32) {
        return;
    }
    let x0 = if x0 < 0 { 0 } else { x0 }; // test edi,edi; cmovs edi,0
    let x1m1 = w - 1; // dec eax
    let x1 = if x1 >= x1m1 { x1m1 } else { x1 }; // cmp edx,eax; cmovge edx,eax
    let mut c = x0;
    while c <= x1 {
        let e = grid.entry((c, row)).or_insert(0);
        *e |= value; // or u16 [eax], cx
        c += 1;
    }
}

/// C-B2：`FUN_6f2334f0` 清位行填转录（体=[0x6f2334f0,0x6f23356a) 54 条；
/// 同构钳形）；**逐 cell `and u16,0x8000`**（双字形 `and dword,0x80008000`；
/// 站 [`BIT15_CLEAR_RETAIN_SITE`]）＝保留 bit15、清全部玩家位——置位多玩家
/// 位共存、清除全清（不对称语义）。**C-B23 怪癖登记（EV4 L8）：bit15=玩家 15
/// 位共用（[`GRID_UPLOAD_MASK_BIT15`] 注记）⇒ 玩家 15 腐地不可经清路清除**
/// （清写恒保留 bit15，仅渲染上传侧可见）。
pub fn row_fill_clear(grid: &mut BlightCellGrid, row: i32, x0: i32, x1: i32, h: i32, w: i32) {
    if (row as u32) >= (h as u32) {
        return;
    }
    let x0 = if x0 < 0 { 0 } else { x0 };
    let x1m1 = w - 1;
    let x1 = if x1 >= x1m1 { x1m1 } else { x1 };
    let mut c = x0;
    while c <= x1 {
        if let Some(e) = grid.get_mut(&(c, row)) {
            *e &= 0x8000; // and u16 [eax], 0x8000
            if *e == 0 {
                grid.remove(&(c, row)); // 产品 bit15 恒 0＝空掩码删条目（位等价）
            }
        }
        c += 1;
    }
}

/// C-B1：tile 核三分支枚举（`FUN_6f473180` 全形；esi=int(r'/128)）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileBranch {
    /// esi≤1：单格 2×2（站 0x6f473983——esi=0/1 同支，radius≤0 不空刷）。
    Single,
    /// esi==2：十字盘五矩形（站 0x6f473355/336e/3382/339e/33b3；合计 24 格）。
    Cross,
    /// esi≥3：行窗表逐行双行填（站 0x6f473699/6a7 直调 FUN_6f2332d0；
    /// flag==0 支镜像 0x6f473818/826 直调 FUN_6f2334f0）。
    RowWindow,
}

/// C-B1：esi==2 十字盘五矩形站表（站址，相对 (cx,cy) 格窗偏移 `[dx0,dy0,dx1,dy1]`；
/// blight-ev2-static.txt B 节 6 站 push 序逐站解出）。
pub const TILE_CORE_CROSS_RECTS: [(u32, [i32; 4]); 5] = [
    (0x6f47_3355, [-3, -1, 2, 0]),  // x:[cx−3,cx+2]×y:[cy−1,cy] 横条
    (0x6f47_336e, [-2, -2, 1, -2]), // x:[cx−2,cx+1]×y:[cy−2,cy−2]
    (0x6f47_3382, [-2, 1, 1, 1]),   // x:[cx−2,cx+1]×y:[cy+1,cy+1]
    (0x6f47_339e, [-1, -3, 0, -3]), // x:[cx−1,cx]×y:[cy−3,cy−3]
    (0x6f47_33b3, [-1, 2, 0, 2]),   // x:[cx−1,cx]×y:[cy+2,cy+2]
];
/// 单格支矩形站（0x6f473983；`[dx0,dy0,dx1,dy1]`=x:[cx−1,cx]×y:[cy−1,cy]）。
pub const TILE_CORE_SINGLE_RECT: (u32, [i32; 4]) = (0x6f47_3983, [-1, -1, 0, 0]);
/// esi≥3 双行填直调站（置位对：0x6f473699=FUN_6f2332d0(edi−1,…)/
/// 0x6f4736a7=FUN_6f2332d0(edi,…)；清位镜像 0x6f473818/826→FUN_6f2334f0）。
pub const TILE_CORE_ROWDIRECT_SITES: (u32, u32, u32, u32) =
    (0x6f47_3699, 0x6f47_36a7, 0x6f47_3818, 0x6f47_3826);

/// C-B1：tile 核三分支转录产物。esi≤1/esi==2 支=经刷写原语 `0x6f473a70` 的
/// 矩形站（复用 [`blight_brush_6f473a70`] 单源钳形+行循环展开）；esi≥3 支=
/// 行填原语直调站列表（外层钳 [0,..]/[..,W]，行窗表内容=显式输入）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlightTileCoreOutcome {
    pub branch: TileBranch,
    /// esi≤1/esi==2：经 `0x6f473a70` 的矩形站记录（每矩形一项）。
    pub brush_calls: Vec<BlightBrushCall>,
    /// esi≥3：直调行填站 `(fn_va, row, x0, x1)`（置位=FUN_6f2332d0 0x6f473699/
    /// 6a7 形，清位=FUN_6f2334f0 0x6f473818/826 形）；表内容 None＝空列表
    /// （宿主显式供给；C-B8 [`row_window_table`] 生成式承载）。
    pub row_fill_calls: Vec<(u32, i32, i32, i32)>,
}

/// C-B1：`FUN_6f473180` 三分支转录（ecx=grid、栈 add/mask/&点/&r'）。
/// `cx,cy`=0x6f1ce680 出参（格心）、`esi`=int(aligned_radius/128)（FUN_6f052af0
/// 软除＋FUN_6f052f30 f→i——臂侧 [`tile_core_esi`]）、`mask`=刷写 value
/// （u16 玩家掩码）、`row_window`=FUN_6f231ea0 表内容（C-B8 [`row_window_table`]
/// 生成式承载；None=esi≥3 支不产站）。分支判式=`cmp esi,1; jbe 单格`／
/// `cmp esi,2; je 十字盘`／其余行窗。
pub fn blight_tile_core_fill(
    geom: &GridGeom,
    cx: i32,
    cy: i32,
    esi: i32,
    add: bool,
    mask: u16,
    row_window: Option<&[(i32, i32, i32)]>,
) -> BlightTileCoreOutcome {
    let (w, h) = geom.wh;
    if esi <= 1 {
        let (_site, d) = TILE_CORE_SINGLE_RECT;
        let rect = [cx + d[0], cy + d[1], cx + d[2], cy + d[3]];
        BlightTileCoreOutcome {
            branch: TileBranch::Single,
            brush_calls: vec![blight_brush_6f473a70((w, h), add, u32::from(mask), rect)],
            row_fill_calls: Vec::new(),
        }
    } else if esi == 2 {
        let mut calls = Vec::with_capacity(5);
        for &(site, d) in &TILE_CORE_CROSS_RECTS {
            let rect = [cx + d[0], cy + d[1], cx + d[2], cy + d[3]];
            calls.push(blight_brush_6f473a70((w, h), add, u32::from(mask), rect));
            let _ = site;
        }
        BlightTileCoreOutcome {
            branch: TileBranch::Cross,
            brush_calls: calls,
            row_fill_calls: Vec::new(),
        }
    } else {
        // esi≥3：行窗表逐行双行填。外层钳：x0=[表+ebx]+cx 负→0（cmovs）、
        // x1=[表+ebx+4]+cx ≥W→W（cmovge [this+0x60]——外层钳 W 非 W−1，
        // callee 内层再钳 W−1）；行 edi=cy−r..cy+r 双行 (edi−1,edi) 直调。
        let mut calls = Vec::new();
        if let Some(win) = row_window {
            let (set_fn, set_fn2, clr_fn, clr_fn2) = TILE_CORE_ROWDIRECT_SITES;
            let (f1, f2) = if add {
                (set_fn, set_fn2)
            } else {
                (clr_fn, clr_fn2)
            };
            for &(row, x0off, x1off) in win {
                let x0 = if cx + x0off < 0 { 0 } else { cx + x0off };
                let raw_x1 = cx + x1off;
                let x1 = if raw_x1 >= w { w } else { raw_x1 };
                calls.push((f1, row - 1, x0 - 1, x1));
                calls.push((f2, row, x0 - 1, x1));
            }
        }
        BlightTileCoreOutcome {
            branch: TileBranch::RowWindow,
            brush_calls: Vec::new(),
            row_fill_calls: calls,
        }
    }
}

/// C-B1：`esi=int(aligned_radius/128)`（FUN_6f472160 后段 FUN_6f052af0 软除＋
/// FUN_6f052f30 f→i 直录；软除位型走 [`soft_div`]/[`soft_f32_to_i32`]）。
#[inline]
pub fn tile_core_esi(aligned_radius: f32) -> i32 {
    soft_f32_to_i32(soft_div(aligned_radius, BLIGHT_STEP))
}

/// tile 核三分支产物展开为格集（C-B1 消费面：esi≤1/esi==2 走
/// [`BlightBrushCall::row_calls`] 行站；esi≥3 走直调站 (row,x0..x1) 含端）。
/// 负格/界外格由消费侧 bounds 钳（寻路格网只覆盖地图）。
pub fn tile_core_outcome_cells(outcome: &BlightTileCoreOutcome) -> Vec<(i32, i32)> {
    let mut cells = Vec::new();
    for call in &outcome.brush_calls {
        for (row, x0, x1) in &call.row_calls {
            let mut c = *x0;
            while c <= *x1 {
                cells.push((c, *row));
                c += 1;
            }
        }
    }
    for (_fn_va, row, x0, x1) in &outcome.row_fill_calls {
        let mut c = *x0;
        while c <= *x1 {
            cells.push((c, *row));
            c += 1;
        }
    }
    cells
}

/// C-B5：`0x4fb0000` 可破坏物枚举访客链转录记录（布防形=`FN_SPACE_ENUM_RADIUS`
/// 七推 (&r',0,0x4fb0000,0,0,`FN_BLIGHT_EVENT_CALLBACK`,mask)＋ecx=&ax/edx=&ay
/// ＋**mask≠0 门**；不点火——事件系统沿留，JASS visitor `FUN_6f1df8d0` 同
/// tag 门双消费面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestructVisitorChain {
    /// 布防事件 ID（E-0309 可破坏物分类掩码）。
    pub enum_mask: u32,
    /// 回调（`FUN_6f472880` 62 条：TRefCnt 门形）。
    pub callback: u32,
    /// 类 tag 校验（obj vt+0x1c getter vs [`DESTRUCT_CLASS_TAG`] 经
    /// [`FN_VISITOR_TAG_CMP`] 同判）→inc [obj+4] retain→edx 旗≠0→
    /// [`FN_DESTRUCT_KILL_CORE`]→dec/vt[0] 释放→ret 1。
    pub tag: u32,
    /// 动作核（[`FN_DESTRUCT_KILL_CORE`]：`[obj+0x20]&0x100` 门→`call [vt+0x98]`
    /// ＋`or [obj+0x20],0x100`→[`FN_DESTRUCT_DEATH_DISPATCH`](obj,0)）。
    pub kill_core: u32,
    /// 致死旗（[`DESTRUCT_FLAG_KILLED`]）。
    pub killed_flag: u32,
    /// 致死槽（[`VT_SLOT_DESTRUCT_KILL`]）。
    pub kill_slot: u32,
}

/// C-B5 在库定谳值（R160 ⑤）。
pub const DESTRUCT_VISITOR_CHAIN: DestructVisitorChain = DestructVisitorChain {
    enum_mask: BLIGHT_EVENT_4FB0000,
    callback: FN_BLIGHT_EVENT_CALLBACK,
    tag: DESTRUCT_CLASS_TAG,
    kill_core: FN_DESTRUCT_KILL_CORE,
    killed_flag: DESTRUCT_FLAG_KILLED,
    kill_slot: VT_SLOT_DESTRUCT_KILL,
};

/// C-B6：CEffectBlight 步进转录产物（`FUN_6f472930` 体 65 条 ret 4 直录）：
/// arg≠0→`inc [+0x54]`→`r'=f32([+0x54])×[+0x50]`（FUN_6f053b90 int→f32＋
/// FUN_6f0527e0 soft_mul）→重驱写核 [`FN_BLIGHT_LOC_CORE`]
/// `(ecx=&点(from [+0x5c] 经 FUN_6f03b720), edx=&r', 栈 flag=[+0x38]≠0/setne,
/// mask=u16[+0x58], 0)`＝**blight 扩张动画机制**（每 tick 半径增一步重刷）。
/// [+0x30]≠0 支=清理检查（`|t([+0x40])−r'|<[0x6fb59398]` 或 `t−r'>t` 门→
/// FUN_6f0434f0 消息清＋FUN_6f3f7f90 walk＋[`EFFECT_STEP_STAT_TAG`] stat 通知；
/// 阈值语义沿留）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectStepOutcome {
    /// 步进后 `[+0x54]`（arg==0 时不变——cmp/je 形）。
    pub steps: u32,
    /// `r'` 位型（`f32([+0x54])×[+0x50]` 软乘积）。
    pub radius_step_bits: u32,
    /// flag=[+0x38]≠0（setne al 直录——宿主载入域旗）。
    pub flag: bool,
    /// mask=u16 [+0x58]（movzx——宿主载入玩家掩码）。
    pub mask: u16,
}

/// C-B6：步进体转录（`step`=FUN_6f472930 [ebp+8] 实参——消息门命中支 push 1／
/// 移除重驱 walk push 0；`steps_before`/`mult`/`add_flag`/`mask`=域对象
/// [+0x54]/[+0x50]/[+0x38]/[+0x58] 宿主载入）。
pub fn effect_step_6f472930(
    steps_before: u32,
    mult: f32,
    step: i32,
    add_flag: bool,
    mask: u16,
) -> EffectStepOutcome {
    let steps = if step != 0 {
        steps_before + 1 // inc [esi+0x54]
    } else {
        steps_before
    };
    let r = soft_mul(int_to_f32(steps as i32), mult);
    EffectStepOutcome {
        steps,
        radius_step_bits: r.to_bits(),
        flag: add_flag,
        mask,
    }
}

/// C-B6：周期泵/移除重驱站级记录（不点火——效果注册表派发站 FXENV 域沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectPumpRecord {
    /// vt+0x0c 消息门（实基偏移；G dump 旧基=slot5 +0x14）。
    pub message_slot: u32,
    /// 消息 ID（[arg+8]==[`EFFECT_MSG_PERIODIC`]）。
    pub msg: u32,
    /// 消息门体（[`FN_EFFECT_MESSAGE_GATE`]：命中支 `push 1; call 步进体`、
    /// miss `xor eax,eax; ret 4`）。
    pub gate: u32,
    /// 重布防体（[`FN_EFFECT_REARM`]；vt 归属沿留）。
    pub rearm: u32,
    /// 步进体（[`FN_EFFECT_STEP`]）。
    pub step_fn: u32,
    /// 步进体 E8 调用者 4 站（0x6f405fcb∈FUN_6f405ed0／0x6f472c5d∈
    /// [`FN_EFFECT_REDISPATCH_WALK`]／0x6f473067∈消息门／0x6f473b4b∈重布防体）。
    pub step_call_sites: [u32; 4],
    /// 移除重驱 walk（[+0x38]≠0∧[+0x20]&1 门→FUN_6f03e260 区域命中→步进体(0)）。
    pub redispatch_walk: u32,
    /// walk 旗支（[+0x20]&0x200 门→FUN_6f405ed0）。
    pub walk_flags: u32,
}

/// C-B6 在库定谳值。
pub const EFFECT_PUMP_RECORD: EffectPumpRecord = EffectPumpRecord {
    message_slot: 0x0c,
    msg: EFFECT_MSG_PERIODIC,
    gate: FN_EFFECT_MESSAGE_GATE,
    rearm: FN_EFFECT_REARM,
    step_fn: FN_EFFECT_STEP,
    step_call_sites: [0x6f40_5fcb, 0x6f47_2c5d, 0x6f47_3067, 0x6f47_3b4b],
    redispatch_walk: FN_EFFECT_REDISPATCH_WALK,
    walk_flags: FN_EFFECT_WALK_FLAGS,
};

// ===== BLIGHT-W3（R166 增补（BLIGHT-EV3）契约消费 C-B8..C-B14，2026-12-08） =====
//
// 主证：docs/evidence/e0278.md 增补（BLIGHT-EV3，R166）＋
// evidence/summaries/blight-ev3-static.txt（S0/F/G/A/B/C/D/E 节，sha256
// 1398a65c…）＋probe_e0278_blight_ev3_static.py（17/17）。查库命中即引＝
// e0323 K-2③④＋B3／e0259 §40/§58/§106/§127/§224/§235／e0328 GetWorldBounds／
// e0298 §326/§582／e0211 增补S＋boot 注册形／e0239 §2/§4/§5／e0245 §33／
// e0178 §47／E-0333／E-0308（零重复取证）。C-B11 死码＝零消费不转录（注记见
// [`FN_TWO_POINT_BRUSH_6F473A10`]／[`FN_GENERATOR_DISPOSE_CANDIDATE_6F473080`]）。

// ---- C-B8：行窗表生成链显式输入承载 ----

/// 缓存槽取数体 `FUN_6f231e40`（DAT_6fbe47a8 容量/DAT_6fbe47ac 基址，
/// miss→[`FN_ROW_WINDOW_REBUILD_6F2331D0`] 重建；产品不镜像缓存＝纯
/// memoization，每调生成位等价——缓存/重建体沿留）。
pub const FN_ROW_WINDOW_CACHE_6F231E40: u32 = 0x6f23_1e40;
/// Bresenham 八分弧重建体 `FUN_6f2331d0`（标准 1/8 圆弧 d=3−2R/dE=6/
/// dSE=10−4R；体沿留——生成式经 fog 单源镜像）。
pub const FN_ROW_WINDOW_REBUILD_6F2331D0: u32 = 0x6f23_31d0;
/// 行窗缓存容量槽 DAT_6fbe47a8。
pub const ROW_WINDOW_CACHE_CAPACITY: u32 = 0x6fbe_47a8;
/// 行窗缓存基址槽 DAT_6fbe47ac。
pub const ROW_WINDOW_CACHE_BASE: u32 = 0x6fbe_47ac;
/// Span 数组扩展体 `FUN_6f232c20`（r·2+1 项×8B；tag s___AUSpan___6fb8302c
/// ＝[`TILE_CORE_ROW_TABLE_TAG`] 同 tag 对合）。
pub const FN_SPAN_ARRAY_GROW_6F232C20: u32 = 0x6f23_2c20;
/// tile 核内行窗表调用形站窗（EV2 B 节站级：[ebp-0xa0..0x98] 先零→ecx=r/
/// edx=&[ebp-0xa0]；EV3 体头 24 条含 FUN_6f231e40 钉形复验）。
pub const TILE_CORE_ROW_TABLE_CALL_WINDOW: (u32, u32) = (0x6f47_35e4, 0x6f47_3611);

/// C-B8：blight 行窗表生成（FUN_6f231ea0 消费形转录）：行
/// edi=max(cy−r,0)..min(cy+r,H)、跨度行基 ebx=max(0,r−cy)×8、
/// x0c=max(span0+cx,0)/x1c=min(span1+cx,W)（EV2 B 节已录；row=H 尾行由
/// [`row_fill_set`]/[`row_fill_clear`] 自带 row≥H jae 退守卫）。表内容=单源
/// `camera_fog::fog_map::bresenham_circle_spans`（FUN_6f2331d0+FUN_6f231ea0
/// 严格镜像，e0323 B3.4–B3.6；中心 Span[r]={−r,+r} 半宽内插含）。返回
/// `(row, x0off, x1off)`＝[`blight_tile_core_fill`] `row_window` 实参形。
/// 引擎缓存槽（DAT_6fbe47a8/47ac）＝纯 memoization（沿留）。
pub fn row_window_table(r: i32, cy: i32, h: i32) -> Vec<(i32, i32, i32)> {
    let spans = bresenham_circle_spans(r);
    if spans.is_empty() {
        return Vec::new();
    }
    let r0 = (cy - r).max(0);
    let r1 = (cy + r).min(h);
    let mut rows = Vec::new();
    let mut edi = r0;
    while edi <= r1 {
        let idx = (edi - cy + r) as usize;
        let [dx0, dx1] = spans[idx];
        rows.push((edi, dx0, dx1));
        edi += 1;
    }
    rows
}

// ---- C-B9：0x6f41 两建造消费站深体站级转录 ----

/// 能力侧腐地同步体 `FUN_6f41da10`（体=[0x6f41da10,0x6f41dac5) 78 条 ret；
/// 0x6f41da8e 站宿主＝[`PATH_BIT_0X20_READERS`] 第 3 站）。
pub const FN_BUILD_CONSUME_HOST_2: u32 = 0x6f41_da10;
/// 单位 null 兜底 `FUN_6f038ae0`（监视体 [this+0x30]==0 支；体沿留）。
pub const FN_UNIT_FALLBACK_6F038AE0: u32 = 0x6f03_8ae0;
/// 点解包核 `FUN_6f03b720`（[unit vt+0xb8](&out3) 出参→点；两体共用）。
pub const FN_POINT_UNWRAP_6F03B720: u32 = 0x6f03_b720;
/// 单位位置提供者 vtable 槽（[unit vt+0xb8]；两体同形）。
pub const VT_SLOT_UNIT_POSITION_B8: u32 = 0xb8;
/// 失配前置通知 `FUN_6f66ea60(unit,1)`（**C-B19 定谳＝创建旗查询体**：谓词
/// [`create_flag_query_6f66ea60`]＝bit16∧(arg==0∨bit7清∨bit27置) 站级在档；
/// 返 0＝直接进施加支）。
pub const FN_MISMATCH_NOTIFY_6F66EA60: u32 = 0x6f66_ea60;
/// 失配双门位（[unit+0x5c]：前置通知≠0 后须 0x2000000 置；0x4000000 缺＝
/// 静默跳过——业务名沿留）。
pub const UNIT_MISMATCH_GATES: [u32; 2] = [0x0200_0000, 0x0400_0000];
/// 单位 0x5c 字节门 0x10（**C-B16 机制级定谳＝'Acrg' 携带旗，C-B35 EV6 正名定谳
/// ＝`IS_IN_CARGO`（在载具/装载内标志，见 [`UNIT_FLAG_IS_IN_CARGO`]）**——置位体
/// [`FN_CARRY_FLAG_SET_6F4718C0`] or 0x10／清位体 [`FN_CARRY_FLAG_CLEAR_6F46E570`]
/// and ~0x10 与 `'Acrg'`（`.?AVCAbilityCargo@@`）能力挂/摘配对；消费站
/// [`CARRY_GATE_SITES`]；13 项宿主类虚槽锚见 [`CARGO_AND_BLIGHT_REGEN_HOST_SLOTS`]）。
pub const UNIT_FLAG_GATE_0X10: u32 = 0x10;
/// 腐地需求旗位（[this+0x20] bit7＝0x80；[能力+0x20] bit0x80 同形清面）。
pub const ABILITY_BLIGHT_REQ_BIT: u32 = 0x80;
/// 能力初始化 vtable 槽（[ability vt+0x84]＝同步体缺支建路径；体沿留）。
pub const VT_SLOT_ABILITY_INIT_84: u32 = 0x84;
/// 能力键构造体（监视体 blighted 支=`FUN_6f3f8360(0,0,1,1)`／同步体=
/// `FUN_6f3f7fb0(0,0,1,1)`；体沿留）。
pub const FN_ABILITY_KEY_BUILD_A_6F3F8360: u32 = 0x6f3f_8360;
pub const FN_ABILITY_KEY_BUILD_B_6F3F7FB0: u32 = 0x6f3f_7fb0;
/// FindAbility 同形原语 `FUN_6f46f440`（E-0308 同形；体沿留）。
pub const FN_FIND_ABILITY_6F46F440: u32 = 0x6f46_f440;
/// 能力摘除 `FUN_6f471160`（两体共用；体沿留）。
pub const FN_ABILITY_REMOVE_6F471160: u32 = 0x6f47_1160;
/// 能力建 `FUN_6f3c5870`（同步体缺支；体沿留）。
pub const FN_ABILITY_CREATE_6F3C5870: u32 = 0x6f3c_5870;
/// 单位能力挂通知 `FUN_6f46dd80(unit,能力)`（体沿留）。
pub const FN_ABILITY_ATTACH_6F46DD80: u32 = 0x6f46_dd80;
/// blighted 支单位通知 `FUN_6f67ceb0`（体沿留）。
pub const FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0: u32 = 0x6f67_ceb0;
/// 非 blighted 支单位通知 `FUN_6f67d180`（体沿留）。
pub const FN_UNIT_NOTIFY_PLAIN_6F67D180: u32 = 0x6f67_d180;
/// 监视体 E8 调用者恰 4 站（建造/订单域 0x6f3f/0x6f40/0x6f41＋同步体回入站）。
pub const BUILD_MONITOR_CALL_SITES: [u32; 4] = [0x6f3f_b7c7, 0x6f40_654c, 0x6f41_9072, 0x6f41_daa6];
/// 同步体 E8 调用者恰 1 站（0x6f64 单位域）＝建造/订单域对账站锁定。
pub const BUILD_SYNC_CALL_SITE: u32 = 0x6f64_c9f8;

/// C-B9：监视体 `FUN_6f41cac0` 站级转录产物（86 条 ret；期望/实测/门全显式
/// 输入——深 callee 体＝依赖接口沿留：[`FN_ABILITY_KEY_BUILD_A_6F3F8360`] 键
/// 构造、[`FN_FIND_ABILITY_6F46F440`]、通知族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildBlightMonitorOutcome {
    /// 期望＝[this+0x20] bit7（腐地需求旗）。
    pub expected: bool,
    /// 实测＝FUN_6f030e80(&点,0x20,0)≠0 ∧ [unit+0x5c]&0x10==0（站 0x6f41cb16）。
    pub actual: bool,
    /// expected==actual → 静默 ret（零写面零通知）。
    pub silent: bool,
    /// 失配路径被门拦（前置通知≠0∧0x2000000 置∧0x4000000 缺）＝静默跳过。
    pub gated_out: bool,
    /// blighted 支（actual≠expected∧actual）：键→FindAbility 命中→摘除＋
    /// or bit0x80＋[`FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0`]。
    pub blighted_support: bool,
    /// 非 blighted 支：and ~bit0x80＋[`FN_UNIT_NOTIFY_PLAIN_6F67D180`]。
    pub plain_side: bool,
    /// blighted 支 FindAbility 命中（宿主查询显式输入）→摘除站实达。
    pub ability_removed: bool,
}

/// C-B9：监视体转录（输入＝宿主显式域：`expected`=[this+0x20] bit7、
/// `blighted_raw`=FUN_6f030e80 实测≠0、`unit_flag_0x10`=[unit+0x5c]&0x10、
/// `notify_ok`=FUN_6f66ea60(unit,1)≠0、双门位、`ability_hit`=FUN_6f46f440
/// 键查命中）。分支序＝0x6f41cb1b..0x6f41cb8b 直录。
pub fn build_blight_monitor_6f41cac0(
    expected: bool,
    blighted_raw: bool,
    unit_flag_0x10: bool,
    notify_ok: bool,
    gate_0x2000000: bool,
    gate_0x4000000: bool,
    ability_hit: bool,
) -> BuildBlightMonitorOutcome {
    // 0x6f41cb1b..0x6f41cb2e：ebx=(实测≠0 ∧ 门 0x10 未置)。
    let actual = blighted_raw && !unit_flag_0x10;
    let out =
        |silent: bool, gated_out: bool, blighted: bool, removed: bool| BuildBlightMonitorOutcome {
            expected,
            actual,
            silent,
            gated_out,
            blighted_support: blighted,
            plain_side: !silent && !gated_out && !blighted,
            ability_removed: removed,
        };
    // 0x6f41cb2e：cmp ebx,expected；je 静默 ret。
    if expected == actual {
        return out(true, false, false, false);
    }
    // 0x6f41cb33..0x6f41cb4f：前置通知≠0→0x2000000 置→0x4000000 缺＝静默。
    if notify_ok && gate_0x2000000 && !gate_0x4000000 {
        return out(false, true, false, false);
    }
    // 0x6f41cb51：blighted 支 or bit0x80＋FUN_6f67ceb0／0x6f41cb8b 非 blighted
    // 支 and ~bit0x80＋FUN_6f67d180。
    out(false, false, actual, actual && ability_hit)
}

/// C-B9：同步体 `FUN_6f41da10` 站级转录产物（78 条 ret；FUN_6f3f7fb0 键→
/// FUN_6f46f440 查 `found` 为宿主显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildBlightSyncOutcome {
    /// esi==0（能力实参空）0x6f41dab2 支：found≠0→[`FN_ABILITY_REMOVE_6F471160`]
    /// 摘除；否则零写（ret）。
    NoAbilityArg { removed: bool },
    /// esi≠0∧found==0（缺支）0x6f41da3c 支：[`FN_ABILITY_CREATE_6F3C5870`] 建
    /// →[vt+0x84] 初始化→[`FN_ABILITY_ATTACH_6F46DD80`] 挂通知。
    AbilityCreated { init_slot: u32, attach: u32 },
    /// esi≠0∧found≠0∧实测≠0∧0x10 门通 0x6f41da9d 支：[能力+0x20] bit0x80 清
    /// ＋FUN_6f41cac0(能力) 重入监视（站 0x6f41daa6）。
    ClearedAndMonitored,
    /// esi≠0∧found≠0∧（实测==0∨0x10 门拦）：保持零写。
    Kept,
}

/// C-B9：同步体转录（`ability_arg`=edx 能力非空、`found`=FUN_6f46f440 键查
/// 命中、`blighted_raw`/`unit_flag_0x10` 同监视体形＝0x6f41da8e 站实测）。
pub fn build_blight_sync_6f41da10(
    ability_arg: bool,
    found: bool,
    blighted_raw: bool,
    unit_flag_0x10: bool,
) -> BuildBlightSyncOutcome {
    // 0x6f41da34：test esi,esi；je 0x6f41dab2。
    if !ability_arg {
        return BuildBlightSyncOutcome::NoAbilityArg { removed: found };
    }
    // 0x6f41da38：test edi,edi；jne 0x6f41da5d 双全支。
    if !found {
        return BuildBlightSyncOutcome::AbilityCreated {
            init_slot: VT_SLOT_ABILITY_INIT_84,
            attach: FN_ABILITY_ATTACH_6F46DD80,
        };
    }
    // 0x6f41da93..0x6f41da9b：实测≠0∧0x10 未置→清＋重入监视；否则保持。
    if blighted_raw && !unit_flag_0x10 {
        BuildBlightSyncOutcome::ClearedAndMonitored
    } else {
        BuildBlightSyncOutcome::Kept
    }
}

// ---- C-B10：效果注册/派发通道显式输入（Agile tag 树域定谳） ----

/// 类注册桩 `0x6f4730b0`（6 条无序言碎片；体=[0x6f4730b0,0x6f4730c7)）＝
/// push 0x6fbe7988→call [`FN_PARENT_TAG_GETTER_6F0219A0`]→mov edx,eax→
/// mov ecx,'Xbli'（站 0x6f4730bd）→call [`FN_AGILE_TAG_REGISTER_6F0308C0`]→ret。
pub const FN_BLIGHT_CLASS_REG_STUB: u32 = 0x6f47_30b0;
/// 父 tag 常量 getter `FUN_6f0219a0`（体=mov eax,0x2b773361;ret 2 条；E8
/// 调用者 56 站泛域）。
pub const FN_PARENT_TAG_GETTER_6F0219A0: u32 = 0x6f02_19a0;
/// 父 tag 常量 0x2b773361（BE='+w3a'；**C-B18 业务名定谳＝JASS/native 对象
/// 全域父 tag**——子 tag 全谱 54 枚=[`W3A_CHILD_TAGS`]、父链=+aga
/// [`W3A_PARENT_TAG_AGA`] 根注册 [`W3A_ROOT_REG_SITE`]（e0211 Z1 库引）；
/// 'w3a' 字面展开无字符串证据＝引擎内部命名登记）。
pub const BLIGHT_PARENT_TAG: u32 = 0x2b77_3361;
/// Agile tag 注册站 `FUN_6f0308c0`（ECX=own tag/EDX=父 tag/栈参=工厂单例＝
/// E-0211 boot 注册形；节点 {+0x70=域对象,+0x78=父tag}＝e0239 §2）。
pub const FN_AGILE_TAG_REGISTER_6F0308C0: u32 = 0x6f03_08c0;
/// 注册桩唯一调用者 0x6f4695ee（E-0333 0x6f469571 起 5 字节步距纯 call 带
/// delta=0x7d=25×5；真派发方=FUN_6f1c9460 域选择子带——勿按线性解码伪宿主
/// 归属）＝类注册 boot 带站。
pub const CLASS_REG_STUB_CALLER: u32 = 0x6f46_95ee;
/// Agile 借出链核 `FUN_6f1012b0`（30 条 ret 4：eax=[`LEND_MANAGER_SLOT`]→
/// call [eax+0x10]（＝[`FN_LEND_RESOLVER_6F02F040`] 装机体）→edi=q→esi(arg2)
/// ≠0→[q vt+0xc]（[`LEND_Q_VT_SLOT3`]）；[ebp+8]≠0→[q vt+0x44]
/// （[`LEND_Q_VT_SLOT17`] 包装体）→ret q；调用方取实例=[q+0x54]
/// （[`LEND_INSTANCE_SLOT`]）＝**C-B20 借出链全链闭合注记**
/// （FUN_6f1012b0→解析器→q→槽17 包装→0x6f0f3470 事件→处理器
/// [`FN_LEND_EVENT_HANDLER_6F0307E0`] kind2→生成器槽0 create）。
pub const FN_LEND_CHAIN_CORE_6F1012B0: u32 = 0x6f10_12b0;
/// 借出管理器 BSS 单例槽 0x6fbc5fb0（无文件镜像——EV3「[mgr+0x10] 体静态
/// 不可达」**C-B20 翻面闭合**：函数体恒在镜像（[`FN_LEND_RESOLVER_6F02F040`]），
/// 唯 BSS 装机值属运行期＝create 槽零 E8 成因维持定谳；E-0211 沿留既档）。
pub const LEND_MANAGER_SLOT: u32 = 0x6fbc_5fb0;
/// 生成器 vt 0x6f9adc98——**C-B15 边界定谳（EV4 GV 节）：恰 3 槽**
/// {slot0=FUN_6f472c80 create（全文件唯一 imm 引用=vt 槽本身＝纯虚调面）／
/// slot1=FUN_6f472b80 destroy（[`FN_GENERATOR_DESTROY_6F472B80`]）／slot2=
/// FUN_6f472a90 池管理（[`FN_GENERATOR_POOL_MGMT_6F472A90`]）}，两侧 COL 场
/// （[`GENERATOR_COL_FIELD`]/[`EFFECT_COL_FIELD`]）封界；**EV3「slot3..19」
/// 表实为 CEffectBlight vt 区＝归属勘误候选**（EV3「slot11=FUN_6f472d90」值
/// 所在址 0x6f9adcc4=[`EFFECT_VT_BASE`]+0x1c slot7；旧证原文不改随
/// [`EFFECT_VT_SLOTS`] 注记登记）；'AUnP' 生成器同 3 槽形（R172 ④）跨域同构。
pub const GENERATOR_VT: u32 = 0x6f9a_dc98;
/// 生成器 vt 3 槽值表（GV 节「生成器 vt 实槽表」直录；机械对拍见套件 w4）。
pub const GENERATOR_VT_SLOTS: [u32; 3] = [0x6f47_2c80, 0x6f47_2b80, 0x6f47_2a90];

/// C-B10：'Xbli' 类注册通道转录记录（EV3 ③——EV2「chunk-save tag 写站」读法
/// 随注册站定谳退役）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlightClassRegistration {
    /// 工厂单例（[`EFFECT_GENERATOR_SINGLETON`]＝注册栈参＝域对象）。
    pub factory: u32,
    /// 父 tag getter（[`FN_PARENT_TAG_GETTER_6F0219A0`]）。
    pub parent_tag_getter: u32,
    /// 父 tag（[`BLIGHT_PARENT_TAG`]）。
    pub parent_tag: u32,
    /// own tag（[`FOURCC_XBLI`]；站 0x6f4730bd∈桩内 mov ecx）。
    pub own_tag: u32,
    /// Agile tag 注册站（[`FN_AGILE_TAG_REGISTER_6F0308C0`]）。
    pub register: u32,
    /// 注册桩（[`FN_BLIGHT_CLASS_REG_STUB`]）。
    pub stub: u32,
    /// 桩唯一调用者（[`CLASS_REG_STUB_CALLER`]＝E-0333 call 带站）。
    pub caller: u32,
}

/// C-B10 在库定谳值。
pub const BLIGHT_CLASS_REGISTRATION: BlightClassRegistration = BlightClassRegistration {
    factory: EFFECT_GENERATOR_SINGLETON,
    parent_tag_getter: FN_PARENT_TAG_GETTER_6F0219A0,
    parent_tag: BLIGHT_PARENT_TAG,
    own_tag: FOURCC_XBLI,
    register: FN_AGILE_TAG_REGISTER_6F0308C0,
    stub: FN_BLIGHT_CLASS_REG_STUB,
    caller: CLASS_REG_STUB_CALLER,
};

// ---- C-B12：esi≥3 支世界重建公式（y-first rect＋origin 对显式输入） ----

/// 四界 getter `FUN_6f76d960`（edx=0 支直通 [`FN_WORLD_BOUNDS_CORE_6F724E60`]
/// ＝e0298 §326；GetWorldBounds 0x6f1e6910 同源＝e0328；CFogOfWarMap
/// +0x44..+0x50 即此 4 dword＝e0259 §40）。
pub const FN_WORLD_BOUNDS_6F76D960: u32 = 0x6f76_d960;
/// 四界 getter 核 `FUN_6f724e60`（体=[0x6f724e60,0x6f724ef3) 51 条 ret 4；
/// **C-B21 同源注记：全体恰 4× call [`FN_ANGLE_TO_WORLD_6F7203E0`]**
/// （角→世界 T(n)=128·(n−256)＝e0250 Agile 矩形与地形管理器原点同源）——
/// 零新代码注记＋T 原语常量登记；四界值＝地图运行期数据＝显式输入域沿守）。
pub const FN_WORLD_BOUNDS_CORE_6F724E60: u32 = 0x6f72_4e60;
/// flag≠0 支每行世界重建站窗（0x6f4736ac..0x6f4737a4）。
pub const WORLD_REBUILD_SITES_ADD: (u32, u32) = (0x6f47_36ac, 0x6f47_37a4);
/// flag==0 镜像支站窗（0x6f47382b..0x6f47391f）。
pub const WORLD_REBUILD_SITES_CLEAR: (u32, u32) = (0x6f47_382b, 0x6f47_391f);
/// 单格支世界重建站窗（0x6f473988..0x6f4739f6——对齐中心 ±128 不加基面）。
pub const WORLD_REBUILD_SITES_SINGLE: (u32, u32) = (0x6f47_3988, 0x6f47_39f6);

/// C-B12：esi≥3 支每行世界矩形重建（EV3 ⑤公式全转录）。`edi`=行、`x0c`/`x1c`
/// =外层钳后格界、`origin`=[origin_x, origin_y]（[`GridGeom::origin`] 形：
/// +0x48/+0x44；**四界值＝地图运行期数据**〔装载期 FUN_6f76e960 站 0x6f76ebcc
/// 填充＝e0298 §582〕＝宿主显式输入）。软链=int→f32（FUN_6f053b90）→×128.0f
/// （FUN_6f0527e0）→+origin（FUN_6f0529d0）。返回 **y-first
/// {y_min,x_min,y_max,x_max}**（0x6f0304f0 站 ecx=&rect 实参序）：
/// y_min=(edi−1)×128+origin_y／x_min=(x0c−1)×128+origin_x／y_max=(edi+1)×128+
/// origin_y／x_max=(x1c+1)×128+origin_x。**±384 不在 esi≥3 支**（384.0f=
/// [ebp-0x50]=3.0f×128.0f 仅 esi==2 十字臂——EV2 已录，勘正面）。
pub fn world_rect_row_6f4736ac(edi: i32, x0c: i32, x1c: i32, origin: [f32; 2]) -> [f32; 4] {
    [
        soft_add(soft_mul(int_to_f32(edi - 1), BLIGHT_STEP), origin[1]),
        soft_add(soft_mul(int_to_f32(x0c - 1), BLIGHT_STEP), origin[0]),
        soft_add(soft_mul(int_to_f32(edi + 1), BLIGHT_STEP), origin[1]),
        soft_add(soft_mul(int_to_f32(x1c + 1), BLIGHT_STEP), origin[0]),
    ]
}

/// C-B12：单格支世界矩形（同构 y-first；对齐中心 ±128 不加基面——
/// [`WORLD_REBUILD_SITES_SINGLE`] 站级）。
pub fn world_rect_single_6f473988(ax: f32, ay: f32) -> [f32; 4] {
    [
        soft_sub(ay, BLIGHT_STEP),
        soft_sub(ax, BLIGHT_STEP),
        soft_add(ay, BLIGHT_STEP),
        soft_add(ax, BLIGHT_STEP),
    ]
}

// ---- C-B13：格网 bit15 位域机制承载（清除 AND 0x8000 保留形已在 C-B2） ----

/// 对账写回体 `FUN_6f233960`（体=[0x6f233960,0x6f233b10) 157 条 ret＝对
/// (+0x30 可见表,+0x34 blight 表) 逐 dword 双 cell 按 [+0x3c] u16 掩码对账
/// 0x8000/0x80000000 位（A 侧掩码命中∧B 侧 0x7fff 位合取、写回 +0x34）＋
/// [+0x24] bit0／[+0x10][+0x14] 门；产品不镜像（引擎内表对账面登记）。
pub const FN_BLIGHT_GRID_RECONCILE_6F233960: u32 = 0x6f23_3960;
/// 地形上传驱动 `FUN_6f233dc0`（14 条：FUN_6f233960 对账→mask=u16([+0x3c])|
/// 0x8000→[`FN_UPLOAD_SINK_6F770710`]([+0x64],[+0x6c],mask)＝**腐地纹理渲染
/// 上传参与位**（业务名候选三证：清除保留∧上传 0x8000∧对账面——e0259 §224）。
pub const FN_TERRAIN_UPLOAD_6F233DC0: u32 = 0x6f23_3dc0;
/// 渲染上传接收核 `FUN_6f770710`（库引 e0259 §224）。**C-B27 归属翻面定谳
/// （EV5 G4）：本体为薄转发壳**（12 条 `ret 0xc`：5 参透传→
/// [`FN_WORLD_FRAME_IMAGE_CTX_6F771060`]→[`FN_BIT15_RENDER_BODY_6F73F140`]），
/// 「6f770710 深体」沿留退役＝深体链既有 e0259 §224 档承载。
pub const FN_UPLOAD_SINK_6F770710: u32 = 0x6f77_0710;
/// 上传掩码恒置位 bit15（u16([+0x3c])|0x8000；站 [`BIT15_UPLOAD_FORCE_SITE`]）。
/// **C-B17 业务名翻面：[+0x3c]=本地玩家白掩码**（[`FN_LOCAL_MASK_INIT_6F233DF0`]
/// 三臂式）；**C-B23 bit15 定谳＝玩家 15 位共用**（写 [`BIT15_WRITE_MOVZX_SITE`]
/// 可达／清 [`BIT15_CLEAR_RETAIN_SITE`] 保留＝玩家 15 腐地不可经清路清除怪
/// 癖／噪点 [`BIT15_NOISE_AVOID_SITE`] 避让／上传强制＝四站复钉；白掩码
/// 0xfff 制下 bit15 仅由上传强制位呈现；渲染消费深体 C-B27 已定谳＝转发壳
/// [`FN_UPLOAD_SINK_6F770710`]→真消费体 [`FN_BIT15_RENDER_BODY_6F73F140`]）。
pub const GRID_UPLOAD_MASK_BIT15: u16 = 0x8000;
/// 噪点/随机纹理带写核 `FUN_6f2322b0`（78 条：4×FUN_6f02f5a0(0,0x20,0,0)
/// and al,0x20 随机→`or word,0x7fff` 站 0x6f232347 确写 [+0x34]＝**同表双
/// 生产者勘正候选**（e0259 §58）——bits0-14 与 blight 玩家位同表共存、
/// bit15 不触；产品格网侧噪点位不建模〔渲染域沿留〕位等价成立）。
pub const FN_NOISE_PRODUCER_6F2322B0: u32 = 0x6f23_22b0;

// ---- C-B14：收敛阈值 0.001f＋扩张动画模型 ----

/// 清理支阈值定谳值（0x6fb59398 文件镜像 u32=0x3a83126f=(float)0.001；
/// .data raw 文件镜像 raw=6f12833a〔小端字节序〕）。
pub const EFFECT_STEP_CLEANUP_THRESHOLD: f32 = 0.001;
/// 步进体末址补录（体=[0x6f472930,0x6f472a0d) 74 条 ret 4；EV2 记 65 条＝
/// 计数口径差——EV3 体末址勘正）。
pub const FN_EFFECT_STEP_BODY_END: u32 = 0x6f47_2a0d;
/// CEffectBlight 扩张动画模型字段语义定谳（EV3 ⑦）：[+0x40] 目标半径／
/// [+0x50] 每步增量／[+0x48] 周期／[+0x54] 步数＝动画模型完整。
pub const EFFECT_FIELD_TARGET_RADIUS: u32 = 0x40;
pub const EFFECT_FIELD_STEP_INCREMENT: u32 = 0x50;
pub const EFFECT_FIELD_PERIOD: u32 = 0x48;
pub const EFFECT_FIELD_STEPS: u32 = 0x54;

/// C-B14：清理支到达谓词（站 0x6f4729bb..0x6f4729e8 直录）：d=r'−[+0x40]
/// （FUN_6f0528b0）取 |d|（and 0x7fffffff）；**0.001>|d| → 收尾**（comiss
/// 0x6fb59398 ja）；否则 **r'>[+0x40] → 收尾**（comiss jbe 反门）＝扩张动画
/// 半径到达/越过目标即收尾。
#[inline]
pub fn effect_step_cleanup_reached(step_radius: f32, target_radius: f32) -> bool {
    let d = soft_sub(step_radius, target_radius);
    let abs_d = f32::from_bits(d.to_bits() & 0x7fff_ffff);
    if EFFECT_STEP_CLEANUP_THRESHOLD > abs_d {
        return true; // comiss xmm0(0.001),|d|; ja 0x6f4729ea
    }
    step_radius > target_radius // comiss xmm0(r'),[+0x40]; jbe skip
}

/// C-B14：FUN_6f472930 全体流站级转录产物（步进＋重驱＋清理支）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectStepFullOutcome {
    /// 步进段（[`effect_step_6f472930`] 单源；steps/inc→r'/flag/mask）。
    pub step: EffectStepOutcome,
    /// [+0x30]≠0 门（清理检查支是否执行——cmp/je 0x6f472a06 直录）。
    pub cleanup_gate: bool,
    /// 门开且到达/越过目标（0.001>|d| ∨ r'>[+0x40]）。
    pub cleanup_reached: bool,
    /// 撤布防站实达（FUN_6f0434f0(&[+0x24])）。
    pub disarm: bool,
    /// stat 通知 tag 走查实达（FUN_6f3f7f90(esi,0)→FUN_6f02f230 edx=
    /// [`EFFECT_STEP_STAT_TAG`]）。
    pub stat_walk: u32,
}

/// C-B14：全体流转录（前五参＝[`effect_step_6f472930`] 形；`target_radius`/
/// `cleanup_gate`＝宿主载入 [+0x40]/[+0x30] 显式输入）。
pub fn effect_step_full_6f472930(
    steps_before: u32,
    mult: f32,
    step: i32,
    add_flag: bool,
    mask: u16,
    target_radius: f32,
    cleanup_gate: bool,
) -> EffectStepFullOutcome {
    let step_out = effect_step_6f472930(steps_before, mult, step, add_flag, mask);
    let reached = cleanup_gate
        && effect_step_cleanup_reached(f32::from_bits(step_out.radius_step_bits), target_radius);
    EffectStepFullOutcome {
        cleanup_gate,
        cleanup_reached: reached,
        disarm: reached,
        stat_walk: if reached { EFFECT_STEP_STAT_TAG } else { 0 },
        step: step_out,
    }
}

// ===== BLIGHT-W4（R173 增补（BLIGHT-EV4）契约消费 C-B15..C-B23，2026-12-08） =====
//
// 主证：docs/evidence/e0278.md 增补（BLIGHT-EV4，R173，提交 7b97df4c）＋
// evidence/summaries/blight-ev4-static.txt（77,858 B，sha256 f2a206c4…ff400，
// 23/23 PASS；S0/GV/D/A/J/B/C/E/H/F/I 节按锚行复读）＋
// evidence/parsers/probe_e0278_blight_ev4_static.py。查库命中即引＝e0259
// §189/§224/§235／e0298 §326/§582／e0250 T(n)＋位表／e0211 增补Z＋Z1（行 481/
// 728：+aga 根通配／+w3a 父=+aga 根注册 0x6f021c8f）／e0239 事实5/6＋未决①②／
// e0308（FindAbility）／E-0017/E-0115（池原语）／e0257／e0328——零重复取证。
// 注记类（C-B15/20/21/22）落常量组更新与注记不造行为；机制类（C-B16/17/18/
// 19/23）按证据落码；深体 callee＝依赖接口/显式输入沿留（FUN_6f46bca0 工厂/
// FUN_6f037350 句柄解析/FUN_6f17a710 哈希/FUN_6f102450·6f03a760·6f03a170 q 侧/
// FUN_6f0f2f00·0x6f0f2f20·0x6f0f2f30 包装 callee/FUN_6f0307e0 处理器/
// FUN_6f044150 迭代/FUN_6f039860 观察格/FUN_6f1c3330 槽解析/FUN_6f7203e0 T 原语）。

// ---- C-B15：GEN-VT 边界定谳（生成器 vt 恰 3 槽＝EV3「slot3..19」归属勘误候选） ----

/// 生成器 vt slot1＝destroy 槽 `FUN_6f472b80`（体=[0x6f472b80,0x6f472ba7) 17 条
/// ret 4：push 0→[实例 vt+4] dispose 虚调→[`FN_GENERATOR_ALLOC_6F472D80`] 分配器
/// →lea ecx,[eax+4]→FUN_6f04d1f0 池归还〔E-0017 池归还原语/E-0115 freelist
/// 入栈非析构〕）。
pub const FN_GENERATOR_DESTROY_6F472B80: u32 = 0x6f47_2b80;
/// 生成器 vt slot2＝池管理槽 `FUN_6f472a90`（体=[0x6f472a90,0x6f472aa7) 7 条：
/// push 1/−2/0x6fb9276c→[`FN_GENERATOR_ALLOC_6F472D80`]→FUN_6f04d0f0 池原语
/// 〔tag 0x6fb9276c〕）＝EV2 G dump「尾槽」存储址 0x6f9adca0
/// （[`EFFECT_VT_LEGACY_DUMP_BASE`]）处值。
pub const FN_GENERATOR_POOL_MGMT_6F472A90: u32 = 0x6f47_2a90;
/// 分配器/回收桥 `FUN_6f472d80`（生成器 slot1/slot2 共用 callee；体沿留）。
pub const FN_GENERATOR_ALLOC_6F472D80: u32 = 0x6f47_2d80;
/// 生成器 COL 场址 0x6f9adc94（RTTI 锚='.?AV?$InstanceGenerator@VCEffectBlight@@@@'
/// ＝e0239「vt 3 槽」封界；dword 复读 0x6f9adc90..0x6f9ade40 双侧封界）。
pub const GENERATOR_COL_FIELD: u32 = 0x6f9a_dc94;
/// 生成器 COL 场值 0x6fa906c8。
pub const GENERATOR_COL_VALUE: u32 = 0x6fa9_06c8;
/// CEffectBlight COL 场址 0x6f9adca4（[`EFFECT_VT_BASE`] 0x6f9adca8 前一 dword
/// ＝COL 封界——EV4 dword 复读定谳）。
pub const EFFECT_COL_FIELD: u32 = 0x6f9a_dca4;
/// CEffectBlight COL 场值 0x6fa90670。
pub const EFFECT_COL_VALUE: u32 = 0x6fa9_0670;
/// CEffectBlight 类记录锚址 0x6f9add20（vt .text 指针连续段止于 +0x78＝首个非
/// .text dword 处值 0x66664543＝'EFf.' 数据；+0x78 非槽——FUN_6f472d70 getter
/// 以该锚位为类记录取出形，EV2 ④ 沿守）。
pub const EFFECT_CLASS_RECORD_ADDR: u32 = 0x6f9a_dd20;

/// C-B15：CEffectBlight vt（[`EFFECT_VT_BASE`] 0x6f9adca8）30 槽值全表（GV 节
/// 「.text 指针连续段止于首个非 .text dword」枚举直录；slot N=基址+4N，
/// +0x00..+0x77）。**勘误候选注记（EV4 GV 节；旧证原文不改随本窗登记）**：
/// EV3 摘要「生成器 vt slot3..19」表实为本表区（生成器 vt 0x6f9adc98
/// [`GENERATOR_VT`] 恰 3 槽封界）；EV3「生成器 vt slot11=FUN_6f472d90」值
/// 所在址 0x6f9adcc4=本 vt+0x1c〔slot7 'Xbli' tag getter〕＝归属勘误候选。
pub const EFFECT_VT_SLOTS: [u32; 30] = [
    0x6f02_18c0, // slot0  (+0x00)
    0x6f47_2080, // slot1  (+0x04)
    0x6f05_6af0, // slot2  (+0x08)
    0x6f47_3050, // slot3  (+0x0c)＝消息门（五锚①）
    0x6f05_62e0, // slot4  (+0x10)＝销毁事件广播转发体（C-B31 EV6：拆 [evt+8]→[vt+0x14]）
    0x6f05_6300, // slot5  (+0x14)
    0x6f03_8eb0, // slot6  (+0x18)
    0x6f47_2d90, // slot7  (+0x1c)＝'Xbli' tag getter（五锚②；勘误候选字节基）
    0x6f47_2b50, // slot8  (+0x20)
    0x6f47_2110, // slot9  (+0x24)
    0x6f47_2140, // slot10 (+0x28)
    0x6f03_8bb0, // slot11 (+0x2c)
    0x6f03_8ba0, // slot12 (+0x30)
    0x6f47_2bb0, // slot13 (+0x34)＝C-B31 EV6：call 0x6f038610→jmp 0x6f0434f0(&esi+0x24) 撤周期钟（+0x24 vt 0x6f95254c=CAgentTimer，勘正 EV2 L491）
    0x6f47_30d0, // slot14 (+0x38)
    0x6f47_2f00, // slot15 (+0x3c)
    0x6f02_1bc0, // slot16 (+0x40)
    0x6f47_2a20, // slot17 (+0x44)＝ref 走查体（五锚③）
    0x6f47_3110, // slot18 (+0x48)＝七字段写体（五锚④；save 域 BLIGHT_VT_BASE 锚）
    0x6f47_2f40, // slot19 (+0x4c)＝读对偶（五锚⑤）
    0x6f03_9300, // slot20 (+0x50)
    0x6f03_8da0, // slot21 (+0x54)
    0x6f47_2d70, // slot22 (+0x58)＝类记录 getter 锚体
    0x6f03_85d0, // slot23 (+0x5c)
    0x6f02_1a90, // slot24 (+0x60)
    0x6f02_19d0, // slot25 (+0x64)
    0x6f02_1760, // slot26 (+0x68)
    0x6f02_1740, // slot27 (+0x6c)
    0x6f02_17e0, // slot28 (+0x70)
    0x6f02_17c0, // slot29 (+0x74)
];

// ---- C-B16：[unit+0x5c] bit4＝'Acrg' 携带旗（C-B35 EV6 正名定谳＝IS_IN_CARGO / CAbilityCargo） ----

/// 能力键三常量之监视体臂键 `'Babr'`（0x42616272 BE；getter
/// [`FN_ABILITY_KEY_BUILD_A_6F3F8360`]）。**C-B29/C-B35 闭合定谳**：引擎类
/// `.?AVCBuffAuraBlightRegen@@`（父 `'BAUR'`，见 [`BLIGHT_ABILITY_ENGINE_IDENTITIES`]）；
/// 数据面＝不死族荒芜光环 buff（`AbilityBuffData.slk` Y104＋`AbilityData.slk` Y181
/// 雕像光环 `'Aabr'` `BuffID1='Babr'`＋Undead 两 TXT）。
pub const ABILITY_KEY_BABR: u32 = 0x4261_6272;
/// 同步体臂键 `'Ablr'`（0x41626c72 BE；getter [`FN_ABILITY_KEY_BUILD_B_6F3F7FB0`]）。
/// **C-B35 EV6 闭合定谳**：纯引擎内建类 `.?AVCAbilityBlightRegen@@`（荒地回血能力，父 `'abil'`；
/// 全 MPQ 521/534 解码文本/表格精确与不区分大小写均 0 命中）。
pub const ABILITY_KEY_ABLR: u32 = 0x4162_6c72;
/// 清位体臂键＝bit4 业务键 `'Acrg'`（0x41637267 BE；getter
/// [`FN_ABILITY_KEY_ACRG_6F57B380`]）——**C-B35 EV6 闭合定谳**：纯引擎内建类
/// `.?AVCAbilityCargo@@`（载具内货物标记能力，父 `'abil'`；`[unit+0x5c] bit4` 正名
/// [`UNIT_FLAG_IS_IN_CARGO`]；全 MPQ 521/534 精确 0 命中，异形仅 3 档 `'ACrg'` 火焰雨）。
pub const ABILITY_KEY_ACRG: u32 = 0x4163_7267;
/// 'Acrg' 键 getter `FUN_6f57b380`（体=mov eax,0x41637267;ret 2 条；E8 10 站，
/// 含清位体臂 0x6f46e57b）。
pub const FN_ABILITY_KEY_ACRG_6F57B380: u32 = 0x6f57_b380;
/// bit4 置位体 `FUN_6f4718c0`（体=[0x6f4718c0,0x6f471931) 42 条 ret 4）。
pub const FN_CARRY_FLAG_SET_6F4718C0: u32 = 0x6f47_18c0;
/// bit4 清位体 `FUN_6f46e570`（体=[0x6f46e570,0x6f46e596) 16 条 push esi 形
/// 无 55 8B EC 序言＝pack 区入口前 4B int3；census find_entry 曾归并前体
/// FUN_6f46e440（体止 0x6f46e55d ret 8→CC 填充）＝true_host 前扫 CC 界修正，
/// EV3 ③ 无序言桩同款坑再现）。
pub const FN_CARRY_FLAG_CLEAR_6F46E570: u32 = 0x6f46_e570;
/// 置位体 bit4 `or dword [esi+0x5c],0x10` 站 0x6f4718c7。
pub const CARRY_SET_SITE: u32 = 0x6f47_18c7;
/// 清位体 bit4 `and dword [esi+0x5c],0xffffffef` 站 0x6f46e590。
pub const CARRY_CLEAR_SITE: u32 = 0x6f46_e590;
/// 置位体专用工厂 `FUN_6f46bca0`（E8 唯一调用者=置位体站
/// [`CARRY_FACTORY_SITE`]；深体沿留＝依赖接口）。
pub const FN_CARRY_FACTORY_6F46BCA0: u32 = 0x6f46_bca0;
/// 工厂调用站 0x6f4718cb。
pub const CARRY_FACTORY_SITE: u32 = 0x6f47_18cb;
/// 置位体 E8 调用者恰 2 站。
pub const CARRY_SET_CALLERS: [u32; 2] = [0x6f4f_a5eb, 0x6f58_24d9];
/// 清位体 E8 调用者恰 6 站。
pub const CARRY_CLEAR_CALLERS: [u32; 6] = [
    0x6f4e_2a01,
    0x6f57_0033,
    0x6f57_dc6a,
    0x6f57_de68,
    0x6f5c_8c7e,
    0x6f67_800e,
];
/// 两建体 bit4 gate 站恰 2（`test byte [reg+0x5c],0x10`＝disp8 形
/// F6 46 5C 10；EV4 census 实测形——disp32 单扫会漏＝坑族 1）＝C-B9
/// [`UNIT_FLAG_GATE_0X10`] 消费站（FUN_6f41cac0/FUN_6f41da10 各 1）。
pub const CARRY_GATE_SITES: [u32; 2] = [0x6f41_cb1f, 0x6f41_da97];
/// 普查总站数 40（disp8＋disp32 两形；imm 0x10/0xEF/0xFFFFFFEF；寄存器中转
/// 形与跨函数位传递不在普查形内＝固有界登记）。
pub const CARRY_CENSUS_TOTAL: usize = 40;
/// 普查测形（test/cmp）38 站；置形（or/mov 0x10）恰 1＝置位体；清形（and
/// 0xFFFFFFEF）恰 1＝清位体（写站恰一对定谳）。
pub const CARRY_CENSUS_TEST: usize = 38;
/// 置位体 arg≠0 支句柄解析 `FUN_6f037350`（ecx=[ctx+0xc]/edx=[ctx+0x10]；体
/// 沿留＝依赖接口；FUN_6f46dd80 订单队列走查同原语）。
pub const FN_HANDLE_RESOLVE_6F037350: u32 = 0x6f03_7350;
/// 置位体 arg≠0 支上下文 tag 门值 `'+agl'`（0x2b61676c；cmp [eax+0xc] cmove 形
/// 站 0x6f4718fd）＝Agile 上下文（e0211 增补Z 同门域）。
pub const CARRY_CTX_TAG_AGL: u32 = 0x2b61_676c;

/// C-B16：bit4 置/清协议在库定谳值（置位体 42 条站级＋清位体 16 条站级＝
/// `'Acrg'` `.?AVCAbilityCargo@@` 能力挂/摘配对协议；**C-B35 EV6 语义名已闭合＝
/// `IS_IN_CARGO` 在载具/装载内标志**，见 [`BLIGHT_ABILITY_ENGINE_IDENTITIES`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarryFlagProtocol {
    /// bit4 业务键（[`ABILITY_KEY_ACRG`]）。
    pub key: u32,
    /// 键 getter（[`FN_ABILITY_KEY_ACRG_6F57B380`]；清位体首 callee）。
    pub key_getter: u32,
    /// 置位体（[`FN_CARRY_FLAG_SET_6F4718C0`]）。
    pub set_body: u32,
    /// or bit0x10 站（[`CARRY_SET_SITE`]）。
    pub set_site: u32,
    /// 专用工厂（[`FN_CARRY_FACTORY_6F46BCA0`]；E8 唯一调用者=置位体）。
    pub factory: u32,
    /// 工厂调用站（[`CARRY_FACTORY_SITE`]）。
    pub factory_site: u32,
    /// 记录初始化 vtable 槽（[记录 vt+0x84]＝C-B9 [`VT_SLOT_ABILITY_INIT_84`]
    /// 同槽族）。
    pub init_slot: u32,
    /// 挂通知体（[`FN_ABILITY_ATTACH_6F46DD80`]）。
    pub attach: u32,
    /// arg≠0 支上下文 tag 门（[`CARRY_CTX_TAG_AGL`]）。
    pub ctx_tag: u32,
    /// 上下文字段对 [ctx+0x14]/[ctx+0x18]。
    pub ctx_slots: [u32; 2],
    /// 记录字段对 [+0x6c]/[+0x70]（arg==0 支双 −1）。
    pub rec_slots: [u32; 2],
    /// 清位体（[`FN_CARRY_FLAG_CLEAR_6F46E570`]）。
    pub clear_body: u32,
    /// and ~bit0x10 站（[`CARRY_CLEAR_SITE`]）。
    pub clear_site: u32,
    /// 清位体摘除核（[`FN_ABILITY_REMOVE_6F471160`]）。
    pub remove: u32,
    /// 两建体 gate 站（[`CARRY_GATE_SITES`]）。
    pub gate_sites: [u32; 2],
}

/// C-B16 在库定谳值。
pub const CARRY_FLAG_PROTOCOL: CarryFlagProtocol = CarryFlagProtocol {
    key: ABILITY_KEY_ACRG,
    key_getter: FN_ABILITY_KEY_ACRG_6F57B380,
    set_body: FN_CARRY_FLAG_SET_6F4718C0,
    set_site: CARRY_SET_SITE,
    factory: FN_CARRY_FACTORY_6F46BCA0,
    factory_site: CARRY_FACTORY_SITE,
    init_slot: VT_SLOT_ABILITY_INIT_84,
    attach: FN_ABILITY_ATTACH_6F46DD80,
    ctx_tag: CARRY_CTX_TAG_AGL,
    ctx_slots: [0x14, 0x18],
    rec_slots: [0x6c, 0x70],
    clear_body: FN_CARRY_FLAG_CLEAR_6F46E570,
    clear_site: CARRY_CLEAR_SITE,
    remove: FN_ABILITY_REMOVE_6F471160,
    gate_sites: CARRY_GATE_SITES,
};

/// C-B16：置位体 arg 支转录（0x6f4718e8..0x6f47192e 直录）：`arg_nonzero`＝
/// [ebp+8]≠0；`resolve_hit`＝FUN_6f037350 句柄解析命中（宿主显式输入）；
/// `ctx_tag_hit`＝[eax+0xc]=='+agl'；命中→记录 {+0x6c,+0x70}=[ctx+0x14,+0x18]，
/// 任一门拦→双 −1（0xffffffff）。消费语义＝bit4 置 ⇒ blight 两建体实测臂计 0
/// （C-B9 `build_blight_monitor_6f41cac0` actual=blighted_raw∧!bit4 同形）。
#[inline]
pub fn carry_flag_set_arg_branch(
    arg_nonzero: bool,
    resolve_hit: bool,
    ctx_tag_hit: bool,
    ctx: [u32; 2],
) -> [u32; 2] {
    if arg_nonzero && resolve_hit && ctx_tag_hit {
        ctx
    } else {
        [0xffff_ffff, 0xffff_ffff]
    }
}

// ---- C-B17：[+0x3c] 本地玩家白掩码三臂（FUN_6f233df0 站级转录；C-B13 登记面翻面） ----

/// 初始掩码体 `FUN_6f233df0`（体=[0x6f233df0,0x6f233e8f) 54 条 ret；E 节站级）
/// ＝blight/雾格网对象 [+0x3c] 白掩码初始化（C-B13 [`FN_TERRAIN_UPLOAD_6F233DC0`]
/// 上传掩码与 [`FN_BLIGHT_GRID_RECONCILE_6F233960`] 对账掩码同源）。
pub const FN_LOCAL_MASK_INIT_6F233DF0: u32 = 0x6f23_3df0;
/// 观察格查询体 `FUN_6f039860`（观察支 ecx=[player+0xf0] 调用站
/// [`MASK_OBSERVER_SITE`]；体沿留＝依赖接口；e0211 E-0177 库引族）。
pub const FN_OBSERVER_QUERY_6F039860: u32 = 0x6f03_9860;
/// 玩家槽解析 `FUN_6f1c3330`（首站 0x6f233e09＝ecx=[0x6fbe4238]（
/// [`CGAMESTATE_SLOT`]）+0x28 槽 byte 栈参；联盟累计循环站 0x6f233e6e；体沿留）。
pub const FN_PLAYER_SLOT_RESOLVE_6F1C3330: u32 = 0x6f1c_3330;
/// CGameState 单例槽 0x6fbe4238（+0x28=本机槽 byte）。
pub const CGAMESTATE_SLOT: u32 = 0x6fbe_4238;
/// 状态位站 0x6f233e0e（`test byte [ebx+0x24],1`——置位=全开臂）。
pub const MASK_STATUS_SITE: u32 = 0x6f23_3e0e;
/// 全开臂站 0x6f233e16（`mov eax,0xffff`＝u16 −1 全开；**编码=0xffff 非
/// 0xffffffff**＝u16 字段宽断言坑族 4）。
pub const MASK_FULL_SITE: u32 = 0x6f23_3e16;
/// 观察门站 0x6f233e23（`call FUN_6f039860`）。
pub const MASK_OBSERVER_SITE: u32 = 0x6f23_3e23;
/// 12 玩家域臂站 0x6f233e2c（`mov eax,0xfff`＝bits0..11＝12 玩家位）。
pub const MASK_12P_SITE: u32 = 0x6f23_3e2c;
/// 单人臂站 0x6f233e3b（`mov cl,[esi+0x30]; mov eax,1; shl ax,cl`——16 位
/// 目标：slot≥16 位移出=0）。
pub const MASK_SLOT_SITE: u32 = 0x6f23_3e3b;
/// 白掩码域常量：0xffff（−1 全开）。
pub const WHITE_MASK_ALL_OPEN: u16 = 0xffff;
/// 白掩码域常量：0xfff（12 玩家位 0..11）。
pub const WHITE_MASK_12_PLAYERS: u16 = 0x0fff;

/// C-B17：FUN_6f233df0 [+0x3c] 三臂转录（E 节体序直录；业务名定谳＝本地玩家
/// 白掩码——e0259 §189/§224/§235 链：上传 mask=u16(+0x3c)|0x8000、对账按
/// +0x3c 位传播）：状态位（byte[+0x24] bit0）置 → `0xffff` 全开；否则观察
/// 格查询（FUN_6f039860(player+0xf0)）≠0 → `0xfff`；否则单人
/// `u16(1<<(player[+0x30]&31))`（shl ax,cl 16 位目标：slot≥16 位移出=0）。
#[inline]
pub fn white_mask_6f233df0(status_bit_set: bool, observer_nonzero: bool, slot: i32) -> u16 {
    if status_bit_set {
        WHITE_MASK_ALL_OPEN
    } else if observer_nonzero {
        WHITE_MASK_12_PLAYERS
    } else {
        let k = (slot as u32) & 31;
        if k >= 16 {
            0
        } else {
            1u16 << k
        }
    }
}

/// C-B17：[+0x3e]/[+0x40] 联盟面转录（站 0x6f233e42..0x6f233e86 直录）：
/// `[+0x3e]`=u16 [player+0x2e0]（本机玩家联盟掩码）；`[+0x40]`=0 后逐位 OR
/// 累计——联盟掩码位 i 置 → FUN_6f1c3330(i) 解析玩家 i →
/// `[+0x40]|=u16 [player_i+0x2e0]`。`peer_alliance`=玩家 i 的 +0x2e0 值
/// （宿主显式输入）。返回 `(alliance_mask, accumulated)`。
pub fn white_mask_alliance_fields(
    alliance_mask: u16,
    peer_alliance: impl Fn(i32) -> u16,
) -> (u16, u16) {
    let mut acc: u16 = 0;
    let mut i = 0i32;
    let mut m = alliance_mask;
    while m != 0 {
        if m & 1 != 0 {
            acc |= peer_alliance(i);
        }
        m >>= 1;
        i += 1;
    }
    (alliance_mask, acc)
}

// ---- C-B18：'+w3a'＝JASS/native 对象全域父 tag（54 子 tag 全谱登记） ----

/// `'w3a'` 家族子 tag 全集 54 枚（C 节枚举直录，BE fourCC；56 E8 站中恰 54 站
/// 完整注册桩形 push imm32@st−5→call getter→mov ecx,own→call
/// [`FN_AGILE_TAG_REGISTER_6F0308C0`]）。谱系＝trigger/timer/quest/sound/rect/
/// loc/group/force/player/effect/boolexpr（bExp/hdlr/tcnd）全谱；'w3a' 字面
/// 展开无字符串证据＝引擎内部命名登记。
pub const W3A_CHILD_TAGS: [u32; 54] = [
    0x2b45_7072, // '+Epr'
    0x2b57_7565, // '+Wue'
    0x2b57_7570, // '+Wup'
    0x2b63_7374, // '+cst'
    0x2b64_6c62, // '+dlb'
    0x2b64_6c67, // '+dlg'
    0x2b65_7674, // '+evt'
    0x2b66_7263, // '+frc'
    0x2b67_616d, // '+gam'
    0x2b67_7270, // '+grp'
    0x2b6c_6462, // '+ldb'
    0x2b6c_6f63, // '+loc'
    0x2b6d_6269, // '+mbi'
    0x2b6d_6462, // '+mdb'
    0x2b6f_7264, // '+ord'
    0x2b70_6c79, // '+ply'
    0x2b71_7565, // '+que'
    0x2b71_7569, // '+qui'
    0x2b71_756d, // '+qum'
    0x2b72_6374, // '+rct'
    0x2b73_6e64, // '+snd'
    0x2b74_6163, // '+tac'
    0x2b74_6578, // '+tex'
    0x2b74_6964, // '+tid'
    0x2b74_6d6c, // '+tml'
    0x2b74_6d72, // '+tmr'
    0x2b74_7267, // '+trg'
    0x2b77_3369, // '+w3i'
    0x4149_2d31, // 'AI-1'
    0x4149_2d55, // 'AI-U'
    0x4149_6373, // 'AIcs'
    0x4149_6770, // 'AIgp'
    0x4149_7472, // 'AItr'
    0x4149_7473, // 'AIts'
    0x422d_526f, // 'B-Ro'
    0x434d_736b, // 'CMsk'
    0x4364_6574, // 'Cdet'
    0x4373_6861, // 'Csha'
    0x5845_7263, // 'XErc'
    0x5848_627a, // 'XHbz'
    0x5849_6374, // 'XIct'
    0x584f_6571, // 'XOeq'
    0x584f_7265, // 'XOre'
    0x5862_6c69, // 'Xbli'（＝[`FOURCC_XBLI`]；注册桩 0x6f4730b0 站 0x6f4730b5）
    0x616c_6c79, // 'ally'
    0x6245_7870, // 'bExp'（e0211 Z1：bExp←+w3a thunk 0x6f1f2b40）
    0x6464_6d67, // 'ddmg'
    0x6763_6368, // 'gcch'
    0x6763_636d, // 'gccm'
    0x6768_7468, // 'ghth'
    0x6864_6c72, // 'hdlr'（e0211 Z1：hdlr 注册调用 0x6f1f2bd1）
    0x7363_616c, // 'scal'
    0x7463_6e64, // 'tcnd'
    0x7572_6566, // 'uref'
];
/// 非 注册桩形 E8 站恰 2（0x6f1d301f/0x6f1d779f——站窗直解码 factory/own 缺形）。
pub const W3A_NON_STUB_CALLERS: [u32; 2] = [0x6f1d_301f, 0x6f1d_779f];
/// 父链根注册站 0x6f021c8f（e0211 增补Z 库引：`+w3a` 的父＝`+aga` 根注册）。
pub const W3A_ROOT_REG_SITE: u32 = 0x6f02_1c8f;
/// 父 tag `'+aga'`（0x2b616761 BE；CAgent 族类型域 ID＝e0211 行 481/728 库引
/// ＋e0239「+aga 根通配」）。
pub const W3A_PARENT_TAG_AGA: u32 = 0x2b61_6761;
/// bExp 注册桩 thunk 0x6f1f2b40（e0211 Z1 库引锚；本窗未重证）。
pub const W3A_BEXP_STUB: u32 = 0x6f1f_2b40;
/// hdlr 注册调用站 0x6f1f2bd1（e0211 Z1 库引锚；本窗未重证）。
pub const W3A_HDLR_CALL: u32 = 0x6f1f_2bd1;

// ---- C-B19：通知族站级（C-B9 通知面沿留升格站级定谳） ----

/// 创建旗查询体 `FUN_6f66ea60`（体=[0x6f66ea60,0x6f66ea8d) 17 条 ret 4；
/// C-B9 [`FN_MISMATCH_NOTIFY_6F66EA60`] 同体——业务名定谳＝创建旗查询；
/// e0240「查询体族沿留」面闭合：E8 调用者 144 站＋E9 尾跳 1 站）。
pub const NOTIFY_QUERY_E8_CALLERS: usize = 144;
/// 查询体 E9 尾跳入站 0x6f66e554（唯一）。
pub const NOTIFY_QUERY_E9_TAIL: u32 = 0x6f66_e554;
/// 查询掩码 bit16（`test eax,0x10000` 站 0x6f66ea66）。
pub const NOTIFYQ_MASK_BIT16: u32 = 0x0001_0000;
/// 查询掩码 bit7（0x80；**`test al,al`＋SF 位测＝无 imm 站**——摘要 0x80 站
/// 列空＝编形事实；站 0x6f66ea73 `test al,al; jns`＝bit7 清即放行）。
pub const NOTIFYQ_MASK_BIT7: u32 = 0x80;
/// 查询掩码 bit27（`test eax,0x8000000` 站 0x6f66ea77）。
pub const NOTIFYQ_MASK_BIT27: u32 = 0x0800_0000;
/// bit16 站 0x6f66ea66。
pub const NOTIFYQ_SITE_BIT16: u32 = 0x6f66_ea66;
/// arg 门站 0x6f66ea6d（`cmp [ebp+8],0`——arg==0 直接放行）。
pub const NOTIFYQ_SITE_ARG: u32 = 0x6f66_ea6d;
/// bit27 站 0x6f66ea77。
pub const NOTIFYQ_SITE_BIT27: u32 = 0x6f66_ea77;

/// C-B19①：FUN_6f66ea60 创建旗查询谓词转录（体 17 条直录；e0250「门＝
/// bit16∧(arg==0∨bit7清∨bit27置)」读法复钉）：flags=[ecx+0x5c] 单位旗域、
/// arg=[ebp+8] 实参。bit16 清 → 0；arg==0 → 1；bit7 清 → 1；
/// 否则 bit27 置 → 1、清 → 0。
#[inline]
pub fn create_flag_query_6f66ea60(flags: u32, arg: i32) -> bool {
    if flags & NOTIFYQ_MASK_BIT16 == 0 {
        return false;
    }
    if arg == 0 {
        return true;
    }
    if flags & NOTIFYQ_MASK_BIT7 == 0 {
        return true; // test al,al; jns（bit7 清）
    }
    flags & NOTIFYQ_MASK_BIT27 != 0
}

/// 通知旗位（[unit+0x20] bit0x40；薄对 or/and 面；与
/// [`ATTACH_GATE_BIT`] 同偏移不同对象——ability+0x20 为挂通知门）。
pub const NOTIFY_FLAG_BIT: u32 = 0x40;
/// 共享通知走查体尾锚 0x6f67fc20（薄对各 2 条 `jmp` 同锚＝共享体沿留）。
pub const NOTIFY_SHARED_TAIL: u32 = 0x6f67_fc20;
/// 通知置位薄对（FUN_6f67ceb0=`or dword [ecx+0x20],0x40`）E8 调用者恰 5 站
/// （含同步宿主 kind1/kind3 臂 0x6f64ca19/0x6f64ca36）。
pub const NOTIFY_SET_CALLERS: [u32; 5] = [
    0x6f41_cb7f,
    0x6f64_ca19,
    0x6f64_ca36,
    0x6f67_2d10,
    0x6f67_31a7,
];
/// 通知清位薄对（FUN_6f67d180=`and dword [ecx+0x20],0xffffffbf`）E8 调用者
/// 恰 6 站（含同步宿主 kind 无关臂 0x6f64c9a8）。
pub const NOTIFY_CLEAR_CALLERS: [u32; 6] = [
    0x6f3f_b447,
    0x6f41_96b5,
    0x6f41_cb94,
    0x6f64_c9a8,
    0x6f67_2d07,
    0x6f67_31b0,
];
/// 'Ablr' 能力建体头段：键 getter 调用站 0x6f3c58a7（call
/// [`FN_ABILITY_KEY_BUILD_B_6F3F7FB0`]）。
pub const ABILITY_CREATE_KEY_SITE: u32 = 0x6f3c_58a7;
/// tag 节点解析站 0x6f3c58b0（call FUN_6f0219f0＝e0239 借出链同形）。
pub const ABILITY_CREATE_TAGRES_SITE: u32 = 0x6f3c_58b0;
/// 借出链调用站 0x6f3c58d1（call [`FN_LEND_CHAIN_CORE_6F1012B0`]；edi=[q+0x54]
/// 站 0x6f3c58d6＝[`LEND_INSTANCE_SLOT`] 消费形）。
pub const ABILITY_CREATE_LEND_SITE: u32 = 0x6f3c_58d1;
/// tag 同判站 0x6f3c58e8（call [`FN_VISITOR_TAG_CMP`]）。
pub const ABILITY_CREATE_TAGCMP_SITE: u32 = 0x6f3c_58e8;
/// 能力建体唯一调用者 0x6f41da3c（∈同步体 [`FN_BUILD_CONSUME_HOST_2`] 缺支）。
pub const ABILITY_CREATE_CALLER: u32 = 0x6f41_da3c;
/// 挂通知体早退门站 0x6f46ddaa（`test byte [ability+0x20],0x40`——置位即
/// jne 0x6f46e079 早退；260 条 ret 4；调用者 52 站）。
pub const ATTACH_GATE_SITE: u32 = 0x6f46_ddaa;
/// 挂通知体门位（[ability+0x20] bit0x40）。
pub const ATTACH_GATE_BIT: u32 = 0x40;
/// 挂通知体 kind 虚调槽（[ability vt+0x1e0] 站 0x6f46ddb8；非零续门）。
pub const ATTACH_VT_KIND_SLOT: u32 = 0x1e0;
/// 挂通知体上下文字段对（[ctx+0x14]/[ctx+0x18]→[ability+0x24/+0x28]；
/// '+agl' 门 sete/cmovne 站 0x6f46de1b/0x6f46de29，缺省双 −1 站 0x6f46de3e）。
pub const ATTACH_CTX_SLOTS: [u32; 2] = [0x14, 0x18];
/// 挂通知体记录槽对（[ability+0x24]/[+0x28]）。
pub const ATTACH_REC_SLOTS: [u32; 2] = [0x24, 0x28];
/// 摘除核门站 0x6f471176（`test byte [ability+0x20],8`——置位跳过 or 支；
/// 204 条 ret 4；调用者 211 站）。
pub const REMOVE_GATE_SITE: u32 = 0x6f47_1176;
/// 摘除核门位（[ability+0x20] bit3=0x8）。
pub const REMOVE_GATE_BIT: u32 = 0x8;
/// 摘除核置位站 0x6f47117d（`or dword [ability+0x20],8`）。
pub const REMOVE_OR_SITE: u32 = 0x6f47_117d;
/// 摘除核订单队列槽（[unit+0x1dc]；`and [+0x1dc],[+0x180]`（+4 相对）−1 门→
/// FUN_6f044150 迭代→[队列 vt+0x1a8] 通知＋cmp esi,edi 跳自）。
pub const REMOVE_QUEUE_SLOT: u32 = 0x1dc;
/// 订单队列迭代原语 FUN_6f044150（体沿留）。
pub const FN_QUEUE_ITER_6F044150: u32 = 0x6f04_4150;
/// 队列元素通知虚槽（[vt+0x1a8] 站 0x6f4711a9/0x6f4711cc）。
pub const REMOVE_QUEUE_NOTIFY_SLOT: u32 = 0x1a8;
/// 同步宿主 `FUN_6f64c990`（0x6f64 单位域；E8 调用者恰 2 站
/// [`SYNC_HOST_CALLERS`]）＝EV3 [`BUILD_SYNC_CALL_SITE`] 0x6f64c9f8 宿主面闭合。
pub const SYNC_HOST_6F64C990: u32 = 0x6f64_c990;
/// 同步宿主 E8 调用者恰 2 站。
pub const SYNC_HOST_CALLERS: [u32; 2] = [0x6f65_362b, 0x6f66_ce67];
/// 同步宿主 kind 虚调槽（call [ability vt+0x368] 站 0x6f64c9d2——非零续门）。
pub const SYNC_KIND_VT_SLOT: u32 = 0x368;
/// kind 缺省回退槽（ecx=[esi+0xe0] 站 0x6f64c9dc；门拦→ecx=[ebp−4]）。
pub const SYNC_KIND_FALLBACK_SLOT: u32 = 0xe0;
/// kind 选择器调用站 0x6f64c9e7（call [`FN_KIND_SELECTOR_6F66EF30`]）。
pub const SYNC_KINDSEL_SITE: u32 = 0x6f64_c9e7;
/// kind==2 sete 站 0x6f64c9f5（`cmp esi,2; sete dl`——dl=FUN_6f41da10 第二参）。
pub const SYNC_SETENL_SITE: u32 = 0x6f64_c9f5;
/// 同步体调用站 0x6f64c9f8（＝[`BUILD_SYNC_CALL_SITE`] 复锚；后接 dec/sub esi
/// 三臂：dec je→kind1 臂 0x6f64ca34／sub esi,2 je→kind3 臂 0x6f64ca25／
/// dec jne→非 {1,2,3} 退出 0x6f64ca3b——kind∈{1,2,3} 臂 call
/// [`FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0`]）。
pub const SYNC_CALL_SITE: u32 = 0x6f64_c9f8;
/// kind1 臂站 0x6f64ca34。
pub const SYNC_KIND1_ARM: u32 = 0x6f64_ca34;
/// kind3 臂站 0x6f64ca25。
pub const SYNC_KIND3_ARM: u32 = 0x6f64_ca25;
/// kind 选择器 `FUN_6f66ef30`（体=[0x6f66ef30,0x6f66ef89) 40 条 ret＝哈希表
/// 查：FUN_6f17a710 哈希→[0x6fbec494]（[`KINDSEL_TABLE_CAP`]）−1 门→
/// [0x6fbec48c]（[`KINDSEL_TABLE_BASE`]）桶→节点键 [ecx]/[ecx+0x14] 命中→
/// 返 [ecx+0x78]；miss 返 0——站窗 H 节）。
pub const FN_KIND_SELECTOR_6F66EF30: u32 = 0x6f66_ef30;
/// kind 表容量槽 0x6fbec494。
pub const KINDSEL_TABLE_CAP: u32 = 0x6fbe_c494;
/// kind 表基址槽 0x6fbec48c。
pub const KINDSEL_TABLE_BASE: u32 = 0x6fbe_c48c;
/// kind 值槽（命中节点 [+0x78] 站 0x6f66ef80）。
pub const KINDSEL_VALUE_SLOT: u32 = 0x78;
/// 同步宿主体 call 表前 10（H 节直录——0x6f67ceb0×2/0x6f67d180×1＝通知薄对
/// 三臂面＋0x6f039860×2 观察格＋0x6f46f440 FindAbility）。
pub const SYNC_HOST_CALL_TABLE: [u32; 10] = [
    0x6f1c_3200,
    0x6f67_d180,
    0x6f61_be20,
    0x6f46_f440,
    0x6f66_ef30,
    0x6f41_da10,
    0x6f03_9860,
    0x6f67_ceb0,
    0x6f03_9860,
    0x6f67_ceb0,
];

// ---- C-B20：借出链闭合注记（EV3「借出函数体静态不可达」翻面） ----

/// 借出解析器 `[mgr+0x10]` 装机体 `FUN_6f02f040`（体=[0x6f02f040,0x6f02f0b7)
/// 51 条 ret；H 节站级；e0211 增补Z 全式逐站复钉）——EV3「静态不可达」注记
/// 翻面闭合：函数体恒在镜像（[`LEND_MANAGER_SLOT`] 0x6fbc5fb0 BSS 无文件
/// 镜像＝装机值属运行期；[`LEND_RESOLVER_OVERWRITE_SITE`] AGILE 初始化覆写
/// 装 0x6f02f040＝e0239 未决①闭合）。
pub const FN_LEND_RESOLVER_6F02F040: u32 = 0x6f02_f040;
/// 解析器缺省槽值 0x6f102450（AGILE 初始化前 [mgr+0x10] 值＝十六分支体）。
pub const LEND_RESOLVER_DEFAULT: u32 = 0x6f10_2450;
/// AGILE 初始化覆写站 0x6f031d31（装 [`FN_LEND_RESOLVER_6F02F040`]）。
pub const LEND_RESOLVER_OVERWRITE_SITE: u32 = 0x6f03_1d31;
/// AGILE 表基址槽 0x6fbb82bc（解析器 mgr 站 0x6f02f04e `mov edi,[0x6fbb82bc]`
/// 读形；e0253 CIpse 域）。
pub const AGILE_TABLE_SLOT: u32 = 0x6fbb_82bc;
/// 解析器 mgr 装载站 0x6f02f04e。
pub const LEND_SITE_MGR: u32 = 0x6f02_f04e;
/// 解析器 hash 站 0x6f02f05d（`call FUN_6f17a710`——键=[ebx+4] fourCC 哈希；
/// 体沿留）。
pub const LEND_SITE_HASH: u32 = 0x6f02_f05d;
/// miss 臂站 0x6f02f09a（[`LEND_SITE_MASK`]（[mgr+0x30]）−1 门或桶空→call
/// [`FN_LEND_MISS_FALLBACK_6F102450`]）。
pub const LEND_SITE_MISS: u32 = 0x6f02_f09a;
/// hit 臂站 0x6f02f0ab（桶链 {+4 hash,+0x18 tag} 命中→call
/// [`FN_LEND_HIT_BODY_6F03A760`]→[`FN_LEND_Q_FREE_POP_6F03A170`] 自由链 pop
/// ＝e0211 增补Z 逐站复钉）。
pub const LEND_SITE_HIT: u32 = 0x6f02_f0ab;
/// 解析器掩码槽（[mgr+0x30]，−1=不过滤门；桶 [mgr+0x28]）。
pub const LEND_SITE_MASK: u32 = 0x30;
/// miss 臂 fallback 体 `FUN_6f102450`（体沿留）。
pub const FN_LEND_MISS_FALLBACK_6F102450: u32 = 0x6f10_2450;
/// hit 臂体 `FUN_6f03a760`（体沿留）。
pub const FN_LEND_HIT_BODY_6F03A760: u32 = 0x6f03_a760;
/// 自由链 pop 原语 `FUN_6f03a170`（装 vt [`LEND_Q_VT`]＝e0211 增补Z；体沿留）。
pub const FN_LEND_Q_FREE_POP_6F03A170: u32 = 0x6f03_a170;
/// 借出 q 对象 vt 0x6f95288c（CAgentBaseAbs；19 槽 +0x00..+0x48；+0x4c 起
/// 'CAgentBase.cpp' 类名串封界）。
pub const LEND_Q_VT: u32 = 0x6f95_288c;
/// q vt slot3(+0xc)=0x6f0f2350（q 槽3 形：FUN_6f109f60→FUN_6f0f2f20→
/// [q+0x50] 写＋FUN_6f0f3160）。
pub const LEND_Q_VT_SLOT3: u32 = 0x6f0f_2350;
/// q vt slot17(+0x44)=0x6f0f3350 **包装体**（call 0x6f0f2f20→[q+0x50]／call
/// 0x6f0f2f00→call 0x6f0f2f30→尾 call [`FN_LEND_EVENT_CORE_6F0F3470`]）＝
/// e0239 未决②/e0211:847「q 槽17=FUN_6f0f3470」读法精化＝虚槽宿主＋委托核
/// 两层（非勘误——坑族 5：断言前先解包装体看委托站）。
pub const LEND_Q_VT_SLOT17: u32 = 0x6f0f_3350;
/// 槽17 委托核＝发事件核 `FUN_6f0f3470`（「以 {句柄,标签} 对 kind=2 发事件」；
/// 包装体尾 call 站 [`LEND_WRAPPER_TAIL_SITE`]）。
pub const FN_LEND_EVENT_CORE_6F0F3470: u32 = 0x6f0f_3470;
/// 包装体尾委托站 0x6f0f337a。
pub const LEND_WRAPPER_TAIL_SITE: u32 = 0x6f0f_337a;
/// 借出实例槽（FUN_6f1012b0 返 q；调用方取实例=[q+0x54]——站 0x6f3c58d6
/// （[`ABILITY_CREATE_LEND_SITE`] 后沿）/FUN_6f0307e0 链同槽）。
pub const LEND_INSTANCE_SLOT: u32 = 0x54;
/// 槽17 事件处理器 `FUN_6f0307e0`（kind2：实例=生成器.槽0()→FUN_6f03aa50⇒
/// [q+0x54]→FUN_6f038110 挂接＝e0239 未决②链；体沿留）。
pub const FN_LEND_EVENT_HANDLER_6F0307E0: u32 = 0x6f03_07e0;

// ---- C-B21：四界同源注记（零新代码；T 原语常量登记） ----

/// 角→世界换算原语 `FUN_6f7203e0`（T(n)=128·(n−256)＝e0250 Agile 矩形与地形
/// 管理器原点同源；体沿留）——[`FN_WORLD_BOUNDS_CORE_6F724E60`] 全体恰 4×
/// call 本体（F 节；[ecx+0xe4]/[ecx+0xe0] 源表 idx/shr 0x17·0xe/and 0x1ff
/// 位场→倒序 16B 矩形装配 [out+0x00..+0x0c]）＝四界 provenance 同源注记
/// （e0298 §326 分派器 edx==0／§582 装载序站 0x6f76ebcc）；产品
/// motion_mapdomain MapDomainRect 同源承载（R38/R43 在库）维持。
pub const FN_ANGLE_TO_WORLD_6F7203E0: u32 = 0x6f72_03e0;

// ---- C-B23：bit15＝玩家 15 位共用定谳（四站复钉＋R152 位级库引） ----

/// 写通路站三件（SetBlightLoc 包装 0x6f1f3f80＝[`blight_slot_mask`] 形复钉）：
/// slot byte 站 0x6f1f3f92（`mov cl,[eax+0x30]`）。
pub const BIT15_WRITE_SLOT_SITE: u32 = 0x6f1f_3f92;
/// 写通路 shl 站 0x6f1f3f9a（`shl dx,cl`——16 位目标 slot≥16 位移出=0）。
pub const BIT15_WRITE_SHL_SITE: u32 = 0x6f1f_3f9a;
/// 写通路 movzx 站 0x6f1f3fa1（`movzx esi,dx`）＝bits0..15=玩家 0..15
/// （bit15=玩家 15 位可达）。
pub const BIT15_WRITE_MOVZX_SITE: u32 = 0x6f1f_3fa1;
/// 清写保留站 0x6f233528（FUN_6f2334f0 `mov ecx,0x8000`＋`and word`——bit15
/// 恒保留＝**玩家 15 腐地不可经清路清除怪癖**）。
pub const BIT15_CLEAR_RETAIN_SITE: u32 = 0x6f23_3528;
/// 噪点避让站 0x6f232347（FUN_6f2322b0 `or word,0x7fff`——bits0..14 显式
/// 避开 bit15）。
pub const BIT15_NOISE_AVOID_SITE: u32 = 0x6f23_2347;
/// 上传强制站 0x6f233dcb（FUN_6f233dc0 mask=u16([+0x3c])|0x8000＝渲染参与位
/// 恒含；e0259 §224 库引）。
pub const BIT15_UPLOAD_FORCE_SITE: u32 = 0x6f23_3dcb;

// ===== BLIGHT-W5（R180 增补（BLIGHT-EV5）契约消费 C-B24..C-B29，2026-12-08） =====
//
// 主证：docs/evidence/e0278.md 增补（BLIGHT-EV5，R180，提交 92f154f8）＋
// evidence/summaries/blight-ev5-static.txt（41,722 B，27/27 PASS；G1/G2/G3/G4/P
// 节按锚行复读）＋evidence/summaries/blight-ev5-slk.txt（11,668 B，8/8 PASS）＋
// evidence/parsers/probe_e0278_blight_ev5_static.py／probe_e0278_blight_ev5_slk.py。
// 查库命中即引＝e0257 增补七（FUN_6f17a710 体级＋LUT 0x6f964420）／e0250
// L471/L678/L660（walker／T 位构造）／e0213 L95＋e0165 L41（FUN_6f1c3330）／
// e0209 L438＋e0211 L380（FUN_6f039860／FUN_6f037350 语义级）／e0211 L1294
// （C16）／e0239 L65/L66/L82＋事实2（[注册节点+0x70] 生成器）／e0215（is-derived）／
// e0259 §224（bit15 下游链）／e0313＋e0264（FUN_6f771060 世界帧 image ctx）
// ——零重复取证、零新 E-ID。
// 段内性质：C-B24/25/26/27/28 为站级登记＋纯函数对拍面；**共用句柄层
// （game_hud::portrait::handle_pool::resolve）与 JASS 分派层下游继续由其归属窗
// 维护**，本段只登记站形并对拍，不复制单源；C-B29 为数据面身份登记（负结论
// 带界保留）。

// ---- C-B24：'Acrg' 键借出工厂 FUN_6f46bca0 站级全链（G1 定谳） ----

/// 工厂体界（体=[0x6f46bca0,0x6f46bd64) 68 条、末 `pop ebp; ret`）——常量值
/// 同 [`FN_CARRY_FACTORY_6F46BCA0`]（C-B16 登记面），本段补体级站表。
pub const ACRG_FACTORY_BODY: (u32, u32) = (0x6f46_bca0, 0x6f46_bd64);
/// 工厂体条数（G1.a）。
pub const ACRG_FACTORY_INSNS: usize = 68;
/// 工厂 E8 调用者恰 1 站＝bit4 置位体站 [`CARRY_FACTORY_SITE`]（G1.b；E9 零）。
pub const ACRG_FACTORY_E8_CALLERS: [u32; 1] = [0x6f47_18cb];

/// C-B24：'Acrg' 键借出工厂全链站表（G1 判读＋体序直录）。链＝SEH 帧→键
/// getter→注册节点解析→`[节点+0x70]` 生成器对象→生成器槽域→借出→`[q+0x54]`
/// 实例→实例 vt slot7 tag getter→is-derived('Acrg')→引用计数 inc/dec 对→
/// 返实例／0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcrgFactoryChain {
    /// 体界（[`ACRG_FACTORY_BODY`]）。
    pub body: (u32, u32),
    /// 体条数（[`ACRG_FACTORY_INSNS`]）。
    pub insns: usize,
    /// 键 getter（[`FN_ABILITY_KEY_ACRG_6F57B380`]；体内两站复用）。
    pub key_getter: u32,
    /// 键 getter 两站（0x6f46bcd7 键臂／0x6f46bce6 tag 校验臂前置）。
    pub key_getter_sites: [u32; 2],
    /// 注册节点解析 `FUN_6f0219f0`（站 0x6f46bcde＝e0239 借出链同形）。
    pub node_resolve: u32,
    /// 节点解析站。
    pub node_resolve_site: u32,
    /// 生成器对象槽 `[节点+0x70]`（push 站 0x6f46bce3＝e0239 事实2 锚字节复钉）。
    pub generator_slot: u32,
    /// 生成器对象 push 站。
    pub generator_push_site: u32,
    /// 生成器槽域体 `FUN_6f038b20`（e0264 在档名）＋调用站。
    pub generator_domain: u32,
    pub generator_domain_site: u32,
    /// 借出核 `FUN_6f1012b0`（[`FN_LEND_CHAIN_CORE_6F1012B0`]）＋调用站。
    pub borrow_core: u32,
    pub borrow_site: u32,
    /// 借出 edx 实参（`lea edx,[esi+1]` esi=0 → 1）。
    pub borrow_edx: u32,
    /// 借出栈参对（`push 1` 站 0x6f46bcf5＋局部 −1 站 0x6f46bcfa）。
    pub borrow_stack: [i32; 2],
    /// 实例槽 `[q+0x54]`（[`LEND_INSTANCE_SLOT`]）＋读站。
    pub instance_slot: u32,
    pub instance_read_site: u32,
    /// 实例 tag 虚槽（vt slot7＝[edx+0x1c]）＋虚调站。
    pub tag_getter_slot: u32,
    pub tag_getter_site: u32,
    /// is-derived 校验体 `FUN_6f02fbf0`（e0215 在档）＋调用站。
    pub is_derived: u32,
    pub is_derived_site: u32,
    /// 引用计数槽（[实例+4]）＋inc／dec 站。
    pub refs_slot: u32,
    pub refs_inc_site: u32,
    pub refs_dec_site: u32,
}

/// C-B24 工厂链定谳值（G1 全录逐站）。
pub const ACRG_FACTORY_CHAIN: AcrgFactoryChain = AcrgFactoryChain {
    body: ACRG_FACTORY_BODY,
    insns: ACRG_FACTORY_INSNS,
    key_getter: FN_ABILITY_KEY_ACRG_6F57B380,
    key_getter_sites: [0x6f46_bcd7, 0x6f46_bce6],
    node_resolve: 0x6f02_19f0,
    node_resolve_site: 0x6f46_bcde,
    generator_slot: 0x70,
    generator_push_site: 0x6f46_bce3,
    generator_domain: 0x6f03_8b20,
    generator_domain_site: 0x6f46_bcf0,
    borrow_core: FN_LEND_CHAIN_CORE_6F1012B0,
    borrow_site: 0x6f46_bd04,
    borrow_edx: 1,
    borrow_stack: [1, -1],
    instance_slot: LEND_INSTANCE_SLOT,
    instance_read_site: 0x6f46_bd09,
    tag_getter_slot: 0x1c,
    tag_getter_site: 0x6f46_bd1b,
    is_derived: 0x6f02_fbf0,
    is_derived_site: 0x6f46_bd22,
    refs_slot: 4,
    refs_inc_site: 0x6f46_bd2b,
    refs_dec_site: 0x6f46_bd3b,
};

/// C-B24：工厂返值面（`mov eax,esi` 站 0x6f46bd46）。tag 校验失败或借出无
/// 实例 ⇒ `instance=0`（esi 保持 0）；通过 ⇒ 返实例（引用计数 inc/dec 对后净
/// 不变；`refs_before==0` 时 dec 归零走 vt slot0 析构＝`destroyed`，指针仍按
/// `mov eax,esi` 返回）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcrgFactoryOutcome {
    /// 返回值（0＝无实例／tag 不符）。
    pub instance: u32,
    /// is-derived('Acrg') 结论（实例 vt slot7 tag 与 [`ABILITY_KEY_ACRG`] 比对）。
    pub tag_ok: bool,
    /// 引用计数 inc→dec 对之后的值（＝宿主输入值）。
    pub refs_after: i32,
    /// dec 归零触发 vt slot0 析构（站 0x6f46bd40/0x6f46bd44）。
    pub destroyed: bool,
}

/// C-B24：工厂实例判定与引用计数对转录（站 0x6f46bd09..0x6f46bd46）：
/// 实例 0 ⇒ 全空返；tag≠'Acrg' ⇒ 返 0（不触计数）；通过 ⇒ inc 后 dec（净不
/// 变），归零即析构。`instance_tag`/`refs_before`＝宿主显式输入。
pub fn acrg_factory_instance_6f46bca0(
    instance: u32,
    instance_tag: u32,
    refs_before: i32,
) -> AcrgFactoryOutcome {
    if instance == 0 {
        return AcrgFactoryOutcome {
            instance: 0,
            tag_ok: false,
            refs_after: refs_before,
            destroyed: false,
        };
    }
    if instance_tag != ABILITY_KEY_ACRG {
        return AcrgFactoryOutcome {
            instance: 0,
            tag_ok: false,
            refs_after: refs_before,
            destroyed: false,
        };
    }
    let refs_after = refs_before.saturating_add(1).saturating_sub(1);
    AcrgFactoryOutcome {
        instance,
        tag_ok: true,
        refs_after,
        destroyed: refs_after == 0,
    }
}

// ---- C-B25：句柄表查找体 FUN_6f037350（G2 体级；对拍面非新模型） ----

/// 句柄表单例 `[0x6fbe40a8]`（全库最热句柄原语；G2.b E8=1064／E9=8）。
pub const HANDLE_TABLE_SINGLETON: u32 = 0x6fbe_40a8;
/// 主表槽对：表基 `[+0xc]`／容量 `[+0x1c]`（bit31=0 臂）。
pub const HANDLE_MAIN_TABLE_SLOT: u32 = 0xc;
pub const HANDLE_MAIN_CAP_SLOT: u32 = 0x1c;
/// 修订表槽对：表基 `[+0x2c]`／容量 `[+0x3c]`（bit31=1 臂，索引 and 0x7fffffff）。
pub const HANDLE_REV_TABLE_SLOT: u32 = 0x2c;
pub const HANDLE_REV_CAP_SLOT: u32 = 0x3c;
/// 条目步距（`[表+idx*8]`＝槽值，`[表+idx*8+4]`＝对象）。
pub const HANDLE_ENTRY_STRIDE: u32 = 8;
/// 条目对象槽（`+4`）。
pub const HANDLE_ENTRY_OBJECT_SLOT: u32 = 4;
/// 槽值哨兵 −2（站 0x6f03736c／0x6f037388 两族 `cmp [..],-2`：**等值才进入
/// 命中路径**，≠ ⇒ `xor eax,eax` 直返；两路 je/jne 极性相反而结论同向）。
pub const HANDLE_DELETED_SENTINEL: i32 = -2;
/// 条目 tag 槽 `[对象+0x18]`（两尾 `cmp [ecx+0x18],ebx; cmove eax,ecx`）。
pub const HANDLE_TAG_SLOT: u32 = 0x18;
/// 句柄 bit31（`shr edi,0x1f; test edi,edi; jne` 选表位）。
pub const HANDLE_BIT31_MASK: u32 = 0x8000_0000;
/// 修订表索引掩码（`and ecx,0x7fffffff` 站 0x6f037395／0x6f03737a）。
pub const HANDLE_REV_INDEX_MASK: u32 = 0x7fff_ffff;
/// 体界（体=[0x6f037350,0x6f0373be) 47 条、末 `cmove eax,ecx; ret`）。
///
/// WS18/R232 全形对合（e0231.md 增补 WS18，2026-12-11 WSIM-W3 现值核对）：
/// 双表 {+0xc,+0x1c}/{+0x2c,+0x3c}＋负句柄 bit31 清后索引＋stride8 {哨兵,对象}
/// ＋哨兵 −2/越界返 0＋门 `[obj+0x18]==EDX`——与本节 C-B25 转录**逐项一致
/// 零改动**；'lga+' 解析链六体登记面=`player_trig_geom::geom_region::
/// LgaResolveChainStations`（本表=体级转录单源，彼表=链路登记面，const join
/// 测试锁 battle_wsimsub_e0231 I 节）。
pub const HANDLE_RESOLVE_BODY: (u32, u32) = (0x6f03_7350, 0x6f03_73be);
/// 体条数（G2.a）。
pub const HANDLE_RESOLVE_INSNS: usize = 47;
/// E8 调用站数 1064（G2.b 全库最热原语；E9 尾跳 8 站）。
pub const HANDLE_RESOLVE_E8_CALLERS: usize = 1064;
/// E9 尾跳站数。
pub const HANDLE_RESOLVE_E9_TAILS: usize = 8;
/// 命中双尾 cmove 站（主表 0x6f0373ba／修订表 0x6f0373a7）。
pub const HANDLE_HIT_TAIL_SITES: [u32; 2] = [0x6f03_73a7, 0x6f03_73ba];

// ---- C-B26：槽17 参数面与包装调用顺序精化（G3／P.j） ----

/// q `+agl` 槽 getter `FUN_6f0f2f20`（体 2 条＝`mov eax,[ecx+0xc]; ret`；
/// E8 恰 2 站＝q slot3 体 0x6f0f2361＋槽17 包装 0x6f0f3359）。
pub const FN_SLOT17_TAG_AGL_GETTER_6F0F2F20: u32 = 0x6f0f_2f20;
/// q `+aga` 槽 getter `FUN_6f0f2f30`（体 2 条＝`mov eax,[ecx+0x10]; ret`；
/// E8 恰 1 站＝槽17 包装 0x6f0f3372）。
pub const FN_SLOT17_TAG_AGA_GETTER_6F0F2F30: u32 = 0x6f0f_2f30;
/// 事件表派发壳 `FUN_6f0f2f00`（体 11 条 ret 8：首栈参非零→`add eax,0x108`
/// →尾跳 [`FN_SLOT17_EVENT_WALK_6F0F2E50`]；零→`ret 8` 直回。E8 恰 1 站
/// 0x6f0f336a）。
pub const FN_SLOT17_DISPATCH_6F0F2F00: u32 = 0x6f0f_2f00;
/// 事件表遍历体 `FUN_6f0f2e50`（前字节 0xCC 规范入口；全体 60 条＝59 指令＋尾 nop：
/// `cmp [ebx+0x1c],0; jbe` 门→条目 `[ebx+0xc]+edi`（stride `0x2c`）、`[eax+8]` kind→
/// `cmp 5; ja`→`jmp [ecx*4+0x6f0f2ee8]` 六路跳表；**C-B30 EV6 已闭合六臂＋下层 7 子体
/// ＋版本过滤孪生体 `FUN_6f0f3220`**，见 [`ev6_contracts::event_walk_6f0f2e50`]）。
pub const FN_SLOT17_EVENT_WALK_6F0F2E50: u32 = 0x6f0f_2e50;
/// 包装参数对象 tag 槽对（`[param+0xc]`＝'+agl'／`[param+0x10]`＝'+aga'；
/// 同 [`Q_INIT_TAGS`] 初装对＝参数对象与 q 同族 tag 域）。
pub const SLOT17_PARAM_TAG_SLOTS: [u32; 2] = [0xc, 0x10];
/// 包装体 q 记录槽 `[q+0x50]`（存 `[param+0xc]` 读值）。
pub const SLOT17_Q_STORE_SLOT: u32 = 0x50;
/// 派发壳实参偏移 `+0x108`（`add eax,0x108` 站 0x6f0f2f0a）。
pub const SLOT17_DISPATCH_ARG_OFFSET: u32 = 0x108;
/// 事件跳表基址 `0x6f0f2ee8`＋跳表站 0x6f0f2e75＋臂数 6。
pub const SLOT17_EVENT_JUMP_BASE: u32 = 0x6f0f_2ee8;
pub const SLOT17_EVENT_JUMP_SITE: u32 = 0x6f0f_2e75;
pub const SLOT17_EVENT_ARMS: usize = 6;
/// 包装体四站（体序：`call 2f20`→`[q+0x50]`→`call 2f00`→`call 2f30`→尾委托）。
pub const SLOT17_CALL_SITES: [u32; 4] = [0x6f0f_3359, 0x6f0f_336a, 0x6f0f_3372, 0x6f0f_337a];

/// C-B26：槽17 包装体 `FUN_6f0f3350`（[`LEND_Q_VT_SLOT17`]；体 21 条 ret 4）
/// 调用序转录：`agl=[param+0xc]`→`[q+0x50]=agl`→非零发派发壳（栈参 (实例,0)）
/// →`aga=[param+0x10]`→尾委托 [`FN_LEND_EVENT_CORE_6F0F3470`](q, aga)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot17WrapperCall {
    /// `[param+0xc]`（'+agl' 槽 getter 读值）。
    pub agl: u32,
    /// `[q+0x50]` 存值（＝`agl`）。
    pub stored: u32,
    /// 非零支派发壳栈参对 `(实例, 0)`（实例＝`[q+0x50]`）；零支＝不发。
    pub dispatch: Option<[u32; 2]>,
    /// `[param+0x10]`（'+aga' 槽 getter 读值）。
    pub aga: u32,
    /// 尾委托栈参（push `[param+0x10]`；ecx＝q 本体）。
    pub tail_arg: u32,
}

/// C-B26：包装体调用序转录（站 0x6f0f3359..0x6f0f3381 逐站）。`agl`/`aga`
/// ＝包装参数对象两 tag 槽显式输入。
pub fn slot17_wrapper_6f0f3350(agl: u32, aga: u32) -> Slot17WrapperCall {
    Slot17WrapperCall {
        agl,
        stored: agl,
        dispatch: if agl != 0 { Some([agl, 0]) } else { None },
        aga,
        tail_arg: aga,
    }
}

/// C-B26：派发壳 `FUN_6f0f2f00` 尾跳壳转录：首栈参 0 ⇒ `ret 8` 直回（`None`）；
/// 非零 ⇒ `+0x108` 后尾跳事件表遍历体（回值＝遍历体入口对象，跳表臂深体沿留）。
pub fn slot17_dispatch_6f0f2f00(instance: u32) -> Option<u32> {
    if instance == 0 {
        None
    } else {
        Some(instance.wrapping_add(SLOT17_DISPATCH_ARG_OFFSET))
    }
}

// ---- C-B27：bit15 渲染消费转发壳定谳（G4 归属翻面；零新行为代码） ----

/// 世界帧 image ctx getter `FUN_6f771060`（e0313/e0264 锚在档）＝转发壳第一
/// callee（站 0x6f77071e）。
pub const FN_WORLD_FRAME_IMAGE_CTX_6F771060: u32 = 0x6f77_1060;
/// bit15 **真消费体** `FUN_6f73f140`（e0259 §224 在下游链：四角表逐格／
/// ctx+0xe4 迭代器 (v>>2)&1 比对／差异 FUN_6f73d910 0x200·0x100 门）＝转发壳
/// 第二 callee（站 0x6f770725）。
pub const FN_BIT15_RENDER_BODY_6F73F140: u32 = 0x6f73_f140;
/// 转发壳唯一 E8 调用站 0x6f233de1（∈FUN_6f233dc0 上传体内＝
/// [`FN_TERRAIN_UPLOAD_6F233DC0`]；e0259 §224 链 ✓）。
pub const BIT15_RENDER_CALLER_SITE: u32 = 0x6f233_de1;
/// 壳体界（体=[0x6f770710,0x6f77072e) 12 条、`ret 0xc`）。
pub const BIT15_RENDER_FORWARD_BODY: (u32, u32) = (0x6f77_0710, 0x6f77_072e);
/// 壳体条数（G4.a）。
pub const BIT15_RENDER_FORWARD_INSNS: usize = 12;
/// 壳透传栈参个数（`ret 0xc`＝3 栈参；连同 ecx/edx 共 5 参透传）。
pub const BIT15_RENDER_STACK_ARGS: usize = 3;
/// 壳内两站（`call 0x6f771060`／`call 0x6f73f140`）。
pub const BIT15_RENDER_FORWARD_SITES: [u32; 2] = [0x6f77_071e, 0x6f77_0725];

// ---- C-B28：P 九件复钉（站级）＋三则勘误候选登记 ----

/// 4CC 哈希体 `FUN_6f17a710`（[`HASH_4CC_BODY`] 31 条；e0257 增补七体级）。
/// **产品位级实现单源＝`world_runtime::attack_tail_slots::hash_4cc`**，本段
/// 只登记种子／LUT 站，不复制算法。
pub const FN_HASH_4CC_6F17A710: u32 = 0x6f17_a710;
/// 哈希体界（体=[0x6f17a710,0x6f17a75d) 31 条）。
pub const HASH_4CC_BODY: (u32, u32) = (0x6f17_a710, 0x6f17_a75d);
/// 哈希体条数。
pub const HASH_4CC_INSNS: usize = 31;
/// 双种子（`mov esi,0x7fed7fed` 站 0x6f17a714／`mov edi,0xeeeeeeee` 站 0x6f17a71a）。
pub const HASH_4CC_SEED_A: u32 = 0x7fed_7fed;
pub const HASH_4CC_SEED_B: u32 = 0xeeee_eeee;
/// 16 项 LUT 址 `0x6f964420`（两读站：hi `[ecx*4+..]` 0x6f17a735／lo
/// `[eax*4+..]` 0x6f17a73c）。
pub const HASH_4CC_LUT_ADDR: u32 = 0x6f96_4420;
pub const HASH_4CC_LUT_SITES: [u32; 2] = [0x6f17_a735, 0x6f17_a73c];

/// 槽记录访问器 `FUN_6f1c3330`（体=[0x6f1c3330,0x6f1c333e) 6 条＝
/// `mov eax,[ecx+idx*4+0x58]; ret 4`；0x6f1c333e..0x3f 为 `CC CC` 填充；后继独立体
/// `0x6f1c3340`＝`[ecx+8]+idx*4` 访问器 7 条，E8 恰 5 站）。**C-B33 EV6 澄清注记
/// （撤回 EV5 归并形误判＋`e0165 L41` 实勘误候选，零新行为代码）**：
/// `switch(*(槽+0x25c)&0xffffffbf)` 实属调用方 `FUN_6f2bd430`（`CLoading::slot55`，
/// 站窗 `0x6f2bd89f..0x6f2bd8ec`，跳表 `0x6f2bd9d8` 8 项装五种族串
/// `"Human"`/`"Orc"`/`"NightElf"`/`"Undead"`/`"Default"` 喂
/// `FUN_6f324ad0("LoadingMeleeBackground", race)`）——`e0165 L41` 的「+」记述的是
/// `FUN_6f2bd430` 内先后顺序，从未将 switch 归入本体；同时登记 **`e0165 L41` 实勘误候选**
/// （旧证原文不动）：`case{1,2,4,8}` 并非「全空块」，实为 fastcall `edx` 装五种族前缀串
/// （Ghidra 伪码丢弃隐式 `edx` 传参所致）；锚点见 [`ev6_contracts::FN_LOADING_SLOT55_6F2BD430`]。
pub const FN_SLOT_RECORD_ACCESSOR_6F1C3330: u32 = 0x6f1c_3330;
/// 访问器槽基址 `+0x58`／步距 4。
pub const SLOT_RECORD_BASE: u32 = 0x58;
pub const SLOT_RECORD_STRIDE: u32 = 4;
/// 真体末址（int3 填充起点）。
pub const SLOT_RECORD_BODY_END: u32 = 0x6f1c_333e;
/// 后继独立体 `0x6f1c3340`（`[ecx+8]+idx*4` 访问器）。
pub const SLOT_RECORD_SUCCESSOR: u32 = 0x6f1c_3340;

/// 构造实参位形：`or edx,0x11e00`（站 0x6f7203e4）→`shl edx,0xe`（站
/// 0x6f7203ea）→软加核 `FUN_6f0529d0`（站 0x6f7203fb）配常量 cell
/// `0x6fbede8c`——**C-B32 EV6 已闭合清零沿留**：`[0x6fbede8c] = -98304.0f`
/// (`0xC7C00000`，写站 thunk `0x6f017d60`／`_initterm` `[0x6f95086c]`，库引
/// `e0250 L660`)，`FUN_6f0529d0` 对齐单源 `crate::math::softfloat::soft_add`
/// （库引 `e0231` ⑧/⑥），纯函数 [`ev6_contracts::angle_to_world_6f7203e0`] 全域
/// `n=0..511` 512/512 点 0 ULP 等于 `128*(n-256)`。
pub const ANGLE_WORLD_OR_IMM: u32 = 0x11e00;
pub const ANGLE_WORLD_SHIFT: u32 = 0xe;
pub const ANGLE_WORLD_CONST_CELL: u32 = 0x6fbe_de8c;
/// 软加核 `FUN_6f0529d0`（体 108 条，T 原语站调用；**C-B32 EV6 闭合清零沿留**＝库引
/// `e0231` TIMER-EV2 ⑧＋TIMER-EV4 ⑥，产品单源 `crate::math::softfloat::soft_add`）。
pub const FN_SOFT_ADD_CORE_6F0529D0: u32 = 0x6f05_29d0;
/// T 原语体界（体=[0x6f7203e0,0x6f720407) 16 条）＋条数。
pub const ANGLE_WORLD_BODY: (u32, u32) = (0x6f72_03e0, 0x6f72_0407);
pub const ANGLE_WORLD_INSNS: usize = 16;

/// 借出缺省槽十六分支体 `FUN_6f102450`（[`FN_LEND_MISS_FALLBACK_6F102450`]；
/// 体=[0x6f102450,0x6f10266f) 211 条；e0239 raw-f 全表字节级复钉）＝
/// **键对→callee VA 机械转移表**（本段只登记转移面，下游 callee 体属各自
/// 归属窗）。
pub const IPSE_BODY: (u32, u32) = (0x6f10_2450, 0x6f10_266f);
/// 体条数。
pub const IPSE_INSNS: usize = 211;
/// 缺省臂 `xor eax,eax` 站 0x6f102668（未中返 0）。
pub const IPSE_DEFAULT_SITE: u32 = 0x6f10_2668;
/// 十六分支键对→callee 全表（G P.h 机械提取；键＝小端 4CC 原文，如 'fda^'
/// ＝0x5e616466）。
pub const IPSE_BRANCH_TABLE: [(u32, u32, u32); 16] = [
    (0x5e61_6466, 0x5e61_6466, 0x6f0f_b7a0), // 'fda^'/'fda^'
    (0x5e61_676e, 0x5e61_676e, 0x6f0f_b770), // 'nga^'/'nga^'
    (0x5e70_726f, 0x6072_656c, 0x6f0f_b6b0), // 'orp^'/'ler`'
    (0x5e6d_6f64, 0x6072_636d, 0x6f0f_b620), // 'dom^'/'mcr`'
    (0x5e6d_6f64, 0x6072_706d, 0x6f0f_b650), // 'dom^'/'mpr`'
    (0x5e6c_6973, 0x6072_746c, 0x6f0f_b680), // 'sil^'/'ltr`'
    (0x5e70_726f, 0x6070_6f73, 0x6f0f_b590), // 'orp^'/'sop`'
    (0x5e6d_6f64, 0x6070_766d, 0x6f0f_b560), // 'dom^'/'mvp`'
    (0x5e6c_6973, 0x6070_696c, 0x6f0f_b530), // 'sil^'/'lip`'
    (0x5e70_726f, 0x6070_6268, 0x6f0f_b5c0), // 'orp^'/'hbp`'
    (0x5e70_726f, 0x6070_6375, 0x6f0f_b5f0), // 'orp^'/'ucp`'
    (0x5e70_726f, 0x6066_6c67, 0x6f0f_b4a0), // 'orp^'/'glf`'
    (0x5e6d_6f64, 0x6066_706d, 0x6f0f_b470), // 'dom^'/'mpf`'
    (0x5e6c_6973, 0x6066_636c, 0x6f0f_b440), // 'sil^'/'lcf`'
    (0x5e70_726f, 0x606c_6e6b, 0x6f0f_b4d0), // 'orp^'/'knl`'
    (0x5e6c_6973, 0x606c_6b6c, 0x6f0f_b500), // 'sil^'/'lkl`'
];

/// C-B28：十六分支转移面机械查表（键对→callee VA；不执行、不建模 callee，
/// 缺省臂返 `None`）。
pub fn ipse_target_6f102450(key0: u32, key1: u32) -> Option<u32> {
    IPSE_BRANCH_TABLE
        .iter()
        .find(|(a, b, _)| *a == key0 && *b == key1)
        .map(|(_, _, target)| *target)
}

/// q 自由链分配体 `FUN_6f03a170`（[`FN_LEND_Q_FREE_POP_6F03A170`]；体
/// =[0x6f03a170,0x6f03a20f) 54 条 ret 8）＝自由链 `[容器+0x14]` 头 pop（站
/// 0x6f03a1d3/0x6f03a1d5）／空则 `FUN_6f04d150(-2,0x6fb7a624)`＋
/// `FUN_6f039d40`＋vt＝[`LEND_Q_VT`]（站 0x6f03a1cb）。
pub const Q_ALLOC_BODY: (u32, u32) = (0x6f03_a170, 0x6f03_a20f);
/// 体条数。
pub const Q_ALLOC_INSNS: usize = 54;
/// 自由链头槽 `[容器+0x14]`。
pub const Q_FREE_CHAIN_SLOT: u32 = 0x14;
/// 容器计数槽 `[+0x18]`（`inc` 站 0x6f03a1d8）／在用槽 `[+0x1c]`（站 0x6f03a1f8）。
pub const Q_COUNT_SLOT: u32 = 0x18;
pub const Q_LIVE_SLOT: u32 = 0x1c;
/// 新 q 初装 {`+4`/`+8`＝栈参，`+0xc`＝'+agl'，`+0x10`＝'+aga'}（站
/// 0x6f03a1e7/0x6f03a1ee）＝**槽17 包装参数 tag 对同域**（[`SLOT17_PARAM_TAG_SLOTS`]）。
pub const Q_INIT_TAGS: [(u32, u32); 2] = [(0xc, CARRY_CTX_TAG_AGL), (0x10, W3A_PARENT_TAG_AGA)];
/// q 域分配体关键站四件（空链分配／vt 写／链头 pop／双 inc）。
pub const Q_ALLOC_SITES: [u32; 4] = [0x6f03_a1a9, 0x6f03_a1cb, 0x6f03_a1d3, 0x6f03_a1d8];

/// hit/tag 写站 `FUN_6f03a760`（[`FN_LEND_HIT_BODY_6F03A760`]；体 16 条）：
/// `FUN_6f039a60(&out,edx,栈参)`（站 0x6f03a76d）→`[q+0x10]=[请求对象+4]`
/// tag 写（站 0x6f03a779）。
pub const Q_HIT_INSNS: usize = 16;
/// tag 写站槽 `[q+0x10]`。
pub const Q_HIT_TAG_SLOT: u32 = 0x10;
/// 解析调用站／tag 写站。
pub const Q_HIT_CALL_SITE: u32 = 0x6f03_a76d;
pub const Q_HIT_TAG_WRITE_SITE: u32 = 0x6f03_a779;
/// tag 写值来源槽 `[请求对象+4]`。
pub const Q_HIT_SOURCE_SLOT: u32 = 4;

/// 槽17 事件处理器 `FUN_6f0307e0`（[`FN_LEND_EVENT_HANDLER_6F0307E0`]；体 41 条
/// ret 4）三支臂序（`dec ecx; je` 链首支 kind1）：kind1→[`FN_KIND1_RECYCLE_6F02F0E0`]
/// （站 0x6f030831）、kind2→创建臂（站 0x6f030804；vt slot0@0x6f030817＋
/// `FUN_6f03aa50`@0x6f03081e＋[`FN_MOUNT_CORE_6F038110`]@0x6f030826）、
/// kind3→尾跳挂接（站 0x6f0307ff）。**勘误候选 K1**：e0211 L895「kind 1 尾跳
/// 0x6f0307ff」实为 kind3 臂（旧证原文不改，随本段登记）。
pub const SLOT17_EVENT_KIND_ARMS: [(u32, u32); 3] =
    [(1, 0x6f03_0831), (2, 0x6f03_0804), (3, 0x6f03_07ff)];
/// kind1 回收臂 `FUN_6f02f0e0`（体 38 条：解析→`[obj+0x54]` 实例→静态
/// `CAgentDestroyEvent` `0x6fb59734` 广播→vt slot13→清双观察表→卸挂接→dec [实例+4]
/// 零则析构→清 `[q+0x54]=0`＝**C-B31 EV6 九步拆除链全闭**，见
/// [`ev6_contracts::kind1_recycle_6f02f0e0`]）。
pub const FN_KIND1_RECYCLE_6F02F0E0: u32 = 0x6f02_f0e0;
/// kind1 臂哨兵值 `0x40190064`（写站 0x6f02f0f9）。
pub const KIND1_SENTINEL_VALUE: u32 = 0x4019_0064;
/// 哨兵写站。
pub const KIND1_SENTINEL_SITE: u32 = 0x6f02_f0f9;
/// 哨兵双槽（`[0x6f5973c]`＝值／`[0x6fb59744]`＝实例）。
pub const KIND1_SENTINEL_SLOTS: [u32; 2] = [0x6fb5_973c, 0x6fb5_9744];
/// 卸挂接站 `FUN_6f038110(实例, 0)`（0x6f02f12e）。
pub const KIND1_DISARM_SITE: u32 = 0x6f02_f12e;
/// 挂接/卸挂接核 `FUN_6f038110`（kind2 创建臂与 kind1 回收臂共用）。
pub const FN_MOUNT_CORE_6F038110: u32 = 0x6f03_8110;
/// 实例写站 `FUN_6f03aa50`（[q+0x54] 实例写＋非零 inc [实例+4]；站 0x6f03081e）。
pub const FN_Q_INSTANCE_WRITE_6F03AA50: u32 = 0x6f03_aa50;

// ---- C-B29：键三件数据面身份（SLK/TXT 8/8 PASS；C-B35 EV6 全 MPQ 521/534 扩扫＋引擎侧 RTTI 全闭） ----

/// 名面检索过滤器（路径含 ability|buff|worldeditstrings 的 .slk/.txt）＝EV5 负结论
/// 检索范围定义（C6/C5 带界；**C-B35 EV6 已扩扫四 MPQ 全文本/表格 521/534 件闭合**，
/// 见 [`ev6_contracts::FULL_MPQ_TEXT_SCAN_TOTAL`] 与 [`ev6_contracts::BLIGHT_ABILITY_ENGINE_IDENTITIES`]）。
pub const ABILITY_KEY_SCAN_FILTER: &str = "ability|buff|worldeditstrings";
/// 覆盖序四 MPQ 下 effective 生效成员 23 件（SLK 探针 C1 全解码零 err；顺序＝
/// 生效读取序直录）＝**'Ablr'/'Acrg' 零命中的检索界**。
pub const ABILITY_KEY_SCAN_MEMBERS: [&str; 23] = [
    "UI\\MacWorldEditStrings.txt",
    "UI\\SoundInfo\\AbilitySounds.slk",
    "UI\\WorldEditStrings.txt",
    "Units\\AbilityBuffData.slk",
    "Units\\AbilityBuffMetaData.slk",
    "Units\\AbilityData.slk",
    "Units\\AbilityMetaData.slk",
    "Units\\CampaignAbilityFunc.txt",
    "Units\\CampaignAbilityStrings.txt",
    "Units\\CommonAbilityFunc.txt",
    "Units\\CommonAbilityStrings.txt",
    "Units\\HumanAbilityFunc.txt",
    "Units\\HumanAbilityStrings.txt",
    "Units\\ItemAbilityFunc.txt",
    "Units\\ItemAbilityStrings.txt",
    "Units\\NeutralAbilityFunc.txt",
    "Units\\NeutralAbilityStrings.txt",
    "Units\\NightElfAbilityFunc.txt",
    "Units\\NightElfAbilityStrings.txt",
    "Units\\OrcAbilityFunc.txt",
    "Units\\OrcAbilityStrings.txt",
    "Units\\UndeadAbilityFunc.txt",
    "Units\\UndeadAbilityStrings.txt",
];

/// `'Babr'` 数据面定谳：`Units\AbilityBuffData.slk` row Y104（alias=code=Babr、
/// comments=`AuraBlightRegen`〔SLK 原文尾随填充空格至 24 字节〕、sort=unit、
/// race=undead）＋`Units\UndeadAbilityFunc.txt` [Babr]＋`UndeadAbilityStrings.txt`
/// [Babr]＝**不死族荒芜光环 buff**（EV4「引擎内建标记键＝非数据驱动串」读法
/// 精化：引擎侧零 ASCII 属实，数据面在档＝4CC 常量引数据键，非引擎私键）。
pub const BABR_BUFF_ROW: u32 = 104;
/// row 字段（X1/X2/X3/X7/X8）。
pub const BABR_ALIAS: &str = "Babr";
pub const BABR_CODE: &str = "Babr";
pub const BABR_COMMENTS: &str = "AuraBlightRegen";
pub const BABR_SORT: &str = "unit";
pub const BABR_RACE: &str = "undead";
/// [Babr] 功能档字段（UndeadAbilityFunc.txt）。
pub const BABR_SPELLDETAIL: &str = "2";
pub const BABR_BUFF_ART: &str = "ReplaceableTextures\\CommandButtons\\BTNRegenerationAura.blp";
pub const BABR_TARGET_ART: &str =
    "Abilities\\Spells\\Other\\GeneralAuraTarget\\GeneralAuraTarget.mdl";
pub const BABR_TARGET_ATTACH: &str = "origin";
/// [Babr] 文本档字段（UndeadAbilityStrings.txt；UTF-8 原文）。
pub const BABR_BUFF_TIP: &str = "荒芜光环";
pub const BABR_BUFF_UBERTIP: &str = "该单位处在荒芜光环的作用之下，因此其生命值恢复速度加快了。";

/// `'ACrg'` 大小写变体语境注记（0x41437267 ≠ 引擎键 [`ABILITY_KEY_ACRG`]
/// 0x41637267）：`Units\AbilityData.slk` row Y446（alias=ACrg、code=ANrf、
/// comments=`Rain of Fire (creep,greater)`、sort=unit、race=creeps）＋
/// Neutral 两 TXT [ACrg]——**两者不得混同**。
pub const ABILITY_KEY_ACRG_VARIANT: u32 = 0x4143_7267;
/// 变体行号（AbilityData.slk Y446）。
pub const ACRG_VARIANT_ROW: u32 = 446;
pub const ACRG_VARIANT_ALIAS: &str = "ACrg";
pub const ACRG_VARIANT_CODE: &str = "ANrf";
pub const ACRG_VARIANT_COMMENTS: &str = "Rain of Fire (creep,greater)";
pub const ACRG_VARIANT_RACE: &str = "creeps";
/// 变体文本档 Name/Tip（NeutralAbilityStrings.txt）。
pub const ACRG_VARIANT_NAME: &str = "火焰雨";
pub const ACRG_VARIANT_TIP: &str = "火焰雨(|cffffcc00F|r)";
