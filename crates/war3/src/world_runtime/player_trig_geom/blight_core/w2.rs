//! blight 写方域核·BLIGHT-W2（R160 增补（BLIGHT-EV2）契约消费 C-B1..C-B7；
//! 2026-12-11 自 `blight_core.rs` 外移）。

use super::*;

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
