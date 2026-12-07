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
/// C-B1：`FUN_6f231ea0` 行窗表生成器（8B/行 {x0off,x1off}；体未逐＝沿留，
/// 表内容=显式输入）。
pub const FN_ROW_WINDOW_TABLE_6F231EA0: u32 = 0x6f23_1ea0;
/// tile 核 `FUN_6f473180` 内行窗表释放站（FUN_6f1205ce(表,0x6fb8302c,−2,0)）。
pub const TILE_CORE_ROW_TABLE_TAG: u32 = 0x6fb8_302c;
/// `FUN_6f473a10`＝世界两点刷写辅助体（体=[0x6f473a10,0x6f473a67) ret 0xc：
/// 两点→0x6f1ce680×2→0x6f473a70(flag,value,x0,y0,x1,y1)；三通道零引用＝
/// 死码/编辑器残面候选，登记面不裁决——jgap §Q5 粗区间归并勘误已归档）。
pub const FN_TWO_POINT_BRUSH_6F473A10: u32 = 0x6f47_3a10;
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
/// 站 0x6f41cb16 含入体（FUN_6f41cac0）。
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
/// 步进体 `FUN_6f472930`（65 条 ret 4；E8 调用者 4 站=0x6f405fcb∈FUN_6f405ed0/
/// 0x6f472c5d∈FUN_6f472bf0/0x6f473067∈FUN_6f473050/0x6f473b4b∈FUN_6f473b10）。
pub const FN_EFFECT_STEP: u32 = 0x6f47_2930;
/// 移除重驱 walk `FUN_6f472bf0`（56 条：[+0x38]≠0∧[+0x20]&1 门→FUN_6f03e260
/// 区域命中→FUN_6f472930(0)＝blight 移除后重叠效果各自重刷）。
pub const FN_EFFECT_REDISPATCH_WALK: u32 = 0x6f47_2bf0;
/// walk 旗支 `FUN_6f472bd0`（10 条：[+0x20]&0x200 门→FUN_6f405ed0）。
pub const FN_EFFECT_WALK_FLAGS: u32 = 0x6f47_2bd0;
/// 布防核 `FUN_6f02f3c0`（0x4fb0000 半径空间查询——E-0269 域归属）。
pub const FN_SPACE_ENUM_RADIUS: u32 = 0x6f02_f3c0;
/// 效果四CC 键 `'Xbli'`（0x58626c69；getter FUN_6f472d90/FUN_6f472d60 双体
/// 〔R152「旗写」勘误坐实＝fourCC getter〕＋chunk-save tag 站 0x6f4730bd；
/// 在库引用恰 3 站）。
pub const FOURCC_XBLI: u32 = 0x5862_6c69;
/// 工厂单例槽（`InstanceGenerator<CEffectBlight>` [0x6fbe7988]；生成器 vt
/// 0x6f9adc98＝静态初始化站 0x6f00b336 直书；create 槽 FUN_6f472c80 零 E8＝
/// 通用效果注册表虚调派发——FXENV E-0313 域沿留）。
pub const EFFECT_GENERATOR_SINGLETON: u32 = 0x6fbe_7988;
/// FloatMini 子对象 vt（TIMER-W2 常量互证）。
pub const EFFECT_FLOATMINI_VT: u32 = 0x6f96_fd80;
/// CAgent 基 vt（TIMER-W2 互证）。
pub const EFFECT_CAGENT_BASE_VT: u32 = 0x6f95_254c;
/// 步进体清理支 stat 通知 tag（FUN_6f02f230 edx 实参站 0x6f4729fa）。
pub const EFFECT_STEP_STAT_TAG: u32 = 0x6f47_2ab0;
/// 清理支阈值常量槽（0x6fb59398；值域沿留——movss comiss ja 门）。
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
    /// （行窗表生成式沿留，不猜）。
    pub row_fill_calls: Vec<(u32, i32, i32, i32)>,
}

/// C-B1：`FUN_6f473180` 三分支转录（ecx=grid、栈 add/mask/&点/&r'）。
/// `cx,cy`=0x6f1ce680 出参（格心）、`esi`=int(aligned_radius/128)（FUN_6f052af0
/// 软除＋FUN_6f052f30 f→i——臂侧 [`tile_core_esi`]）、`mask`=刷写 value
/// （u16 玩家掩码）、`row_window`=FUN_6f231ea0 表内容（沿留：None=esi≥3 支
/// 不产站）。分支判式=`cmp esi,1; jbe 单格`／`cmp esi,2; je 十字盘`／其余行窗。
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
