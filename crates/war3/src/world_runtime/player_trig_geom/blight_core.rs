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
/// 位移出＝0；slot<16 常规位）。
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
/// tile 核 6 站＋死码体内 0x6f473a5a）；残余=运行期改写面不在静态域（固有界）。
pub const FN_TWO_POINT_BRUSH_6F473A10: u32 = 0x6f47_3a10;
/// 第二死码候选（EV3 ④连带观察：`FUN_6f473080` 19 条体＝dispose 实例+
/// FUN_6f04d1f0 池释放形；引用通道 E8/E9/全文件 imm 同全零＝同判据；
/// 登记不消费）。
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
/// 槽偏移−8=实基偏移）。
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
/// 同构钳形）；**逐 cell `and u16,0x8000`**（双字形 `and dword,0x80008000`）＝
/// 保留 bit15、清全部玩家位——置位多玩家位共存、清除全清（不对称语义）。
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
/// 失配前置通知 `FUN_6f66ea60(unit,1)`（体沿留；返 0＝直接进施加支）。
pub const FN_MISMATCH_NOTIFY_6F66EA60: u32 = 0x6f66_ea60;
/// 失配双门位（[unit+0x5c]：前置通知≠0 后须 0x2000000 置；0x4000000 缺＝
/// 静默跳过——业务名沿留）。
pub const UNIT_MISMATCH_GATES: [u32; 2] = [0x0200_0000, 0x0400_0000];
/// 单位 0x5c 字节门 0x10（实测「blighted 计」双门之一；业务名沿留）。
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
/// 父 tag 常量 0x2b773361（BE='+w3a'；业务名未证＝登记面）。
pub const BLIGHT_PARENT_TAG: u32 = 0x2b77_3361;
/// Agile tag 注册站 `FUN_6f0308c0`（ECX=own tag/EDX=父 tag/栈参=工厂单例＝
/// E-0211 boot 注册形；节点 {+0x70=域对象,+0x78=父tag}＝e0239 §2）。
pub const FN_AGILE_TAG_REGISTER_6F0308C0: u32 = 0x6f03_08c0;
/// 注册桩唯一调用者 0x6f4695ee（E-0333 0x6f469571 起 5 字节步距纯 call 带
/// delta=0x7d=25×5；真派发方=FUN_6f1c9460 域选择子带——勿按线性解码伪宿主
/// 归属）＝类注册 boot 带站。
pub const CLASS_REG_STUB_CALLER: u32 = 0x6f46_95ee;
/// Agile 借出链核 `FUN_6f1012b0`（30 条 ret 4：eax=[`LEND_MANAGER_SLOT`]→
/// call [eax+0x10](edi=调用方前置 edi/edx=0)→edi=借出实例→esi(arg2)≠0→
/// [实例 vt+0xc](ebx)；[ebp+8]≠0→[实例 vt+0x44](ebx)→ret 实例）。
pub const FN_LEND_CHAIN_CORE_6F1012B0: u32 = 0x6f10_12b0;
/// 借出管理器 BSS 单例槽 0x6fbc5fb0（无文件镜像＝借出函数 [mgr+0x10] 体
/// 静态不可达＝create 槽零 E8 成因定谳；E-0211 沿留既档）。
pub const LEND_MANAGER_SLOT: u32 = 0x6fbc_5fb0;
/// 生成器 vt 0x6f9adc98（slot0=FUN_6f472c80 create 槽——全文件唯一 imm 引用
/// =vt 槽本身＝纯虚调面；slot2=FUN_6f472a90〔EV2 G 表尾槽对合〕；slot11=
/// FUN_6f472d90 'Xbli' getter〔借出机制反查 tag 面〕）。
pub const GENERATOR_VT: u32 = 0x6f9a_dc98;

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
/// 四界 getter 核 `FUN_6f724e60`（体=[0x6f724e60,0x6f724ec0)）。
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
/// 渲染上传接收核 `FUN_6f770710`（库引 e0259 §224）。
pub const FN_UPLOAD_SINK_6F770710: u32 = 0x6f77_0710;
/// 上传掩码恒置位 bit15（u16([+0x3c])|0x8000；[+0x3c] 掩码业务名未证＝登记面；
/// bit15 与玩家 15 位同形共用可能＝登记面）。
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
