//! E-0259 战争迷雾核心消费验收（消费刀 2026-11-17；纯消费零新取证）。
//!
//! oracle 全部源自 E-0259 raw 钉值（job e/f/g/h/b 反编译+汇编+.rdata 字节），
//! **非实现表达式回抄**：
//! - 判定表：.rdata `0x6f966160/170/180` 原始 dword（[2,4,2,1]/[4,1,4,2]/
//!   [4,4,4,4]）× asm 0x6f1c3020..5f 三段 movdqa **降序**填栈（栈基←@180、
//!   +0x10←@170、+0x20←@160）→ 实现序 12 dword；行选=mask+2*fog；
//!   分支 b0=`vis&pm`、b1=`pm&~black`（压栈序 playerMask/black/vis 与
//!   asm 0x6f1c3041/3054/307c..87 寄存器分配核对）。
//! - 布局：FUN_6f232eb0 第 5 步补齐宽 do-while（宽≤2→2/1；否则最小 2 幂）
//!   + 第 7 步三表初值（黑掩 0xffff/可见 0）。
//! - 写核：FUN_6f1f5110（u8 截断+mode 三臂）、FUN_6f1f5180（半开区间+混合
//!   钳制族：x0/y0 有符下钳、x1/y1 仅无符上钳）、FUN_6f233420 族（含端+
//!   奇数补格/u32 对界/偶数尾格）、FUN_6f1f4dd0（r==0/1/2 分派+四臂序）。
//! - 开关门：FUN_6f231d00（v==0 memset 可见表）/FUN_6f231d90（v==0∧clear
//!   memset 黑掩表；native 0x6f1e0ba0 固定 clear=0）。
//! 红线：零 r≥3 形状断言（半宽表未证）、零单位视野/共享视野/渲染断言、
//! 零世界坐标缩放断放（缩放域未证）。

use war3::world_runtime::fog::{
    fog_va, FogOfWarMap, FogState, RadiusSpanUnproven, FOG_OF_WAR_FOGGED, FOG_OF_WAR_MASKED,
    FOG_OF_WAR_VISIBLE,
};

/// 全开双开关 8×8 图（pw=8/shift=3）。
fn map8() -> FogOfWarMap {
    FogOfWarMap::new(8, 8, true, true)
}

#[test]
fn judgment_table_impl_order_from_rdata_bytes() {
    // .rdata 原始 dword（线性地址序）：@6f966160=[2,4,2,1]、@..170=[4,1,4,2]、
    // @..180=[4,4,4,4]；movdqa 降序填栈（栈基←@180、+0x10←@170、+0x20←@160）
    // → 栈线性=[4,4,4,4, 4,1,4,2, 2,4,2,1]，连续三元组=行 0..3 的 (b0,b1,b2)。
    let rdata_160: [i32; 4] = [2, 4, 2, 1];
    let rdata_170: [i32; 4] = [4, 1, 4, 2];
    let rdata_180: [i32; 4] = [4, 4, 4, 4];
    let mut stack: Vec<i32> = Vec::new();
    stack.extend_from_slice(&rdata_180); // [ebp-0x34] 表基
    stack.extend_from_slice(&rdata_170); // [ebp-0x24]
    stack.extend_from_slice(&rdata_160); // [ebp-0x14]
    let rows: Vec<[i32; 3]> = stack.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    // 独立重推导（勘正②的按字节复核）。
    assert_eq!(
        rows,
        vec![[4, 4, 4], [4, 4, 1], [4, 2, 2], [4, 2, 1]],
        "行序=mask+2*fog 的 (b0,b1,b2)"
    );
    // 开局自证（e0259.md）：黑掩 0xffff+可见 0+双开 → b1/b2 皆命中 →
    // 全图 MASKED。
    let m = map8();
    for (col, row) in [(0, 0), (3, 5), (7, 7)] {
        assert_eq!(m.state_at(col, row, 1), FogState::Masked, "({col},{row})");
    }
}

#[test]
fn judgment_cell_bits_drive_three_branches() {
    let mut m = map8();
    // b0 路径：mode4 清黑掩+置可见 → Visible。
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0001, 2, 2);
    assert_eq!(m.state_at(2, 2, 0x0001), FogState::Visible);
    // b1 路径：mode2 清两表（已探索、无当前视野）→ Fogged。
    m.write_cell(FOG_OF_WAR_FOGGED, 0x0001, 3, 2);
    assert_eq!(m.state_at(3, 2, 0x0001), FogState::Fogged);
    // b2 路径：未写格 → Masked。
    assert_eq!(m.state_at(4, 2, 0x0001), FogState::Masked);
    // mode1（黑掩）对已探索格恢复黑掩位：b1 失效 → Masked。
    m.write_cell(FOG_OF_WAR_MASKED, 0x0001, 3, 2);
    assert_eq!(m.state_at(3, 2, 0x0001), FogState::Masked);
    // 非法 mode（FUN_6f1f5110 dispatch 外）零动作。
    m.write_cell(3, 0x0001, 4, 2);
    assert_eq!(m.state_at(4, 2, 0x0001), FogState::Masked);
}

#[test]
fn judgment_flag_rows_downgrade_upgrade() {
    // row1（mask=1,fog=0）=[4,4,1]：迷雾升可见、黑掩保持。
    let mut m = FogOfWarMap::new(8, 8, true, false);
    m.write_cell(FOG_OF_WAR_FOGGED, 0x0001, 0, 0);
    assert_eq!(
        m.state_at(0, 0, 0x0001),
        FogState::Visible,
        "关雾：迷雾→可见"
    );
    assert_eq!(m.state_at(1, 0, 0x0001), FogState::Masked, "关雾：黑掩保持");
    // row2（mask=0,fog=1）=[4,2,2]：黑掩降迷雾。
    let m = FogOfWarMap::new(8, 8, false, true);
    assert_eq!(
        m.state_at(0, 0, 0x0001),
        FogState::Fogged,
        "关掩码：黑掩→迷雾"
    );
    // row0（双关）=[4,4,4]：全可见。
    let m = FogOfWarMap::new(8, 8, false, false);
    assert_eq!(m.state_at(5, 5, 0x0001), FogState::Visible, "双关：全可见");
}

#[test]
fn query_native_cores_compare_constants() {
    // FUN_6f1e7980/8ec0/7e70：判定结果 ==2/==4/==1。
    let mut m = map8();
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0002, 1, 1);
    m.write_cell(FOG_OF_WAR_FOGGED, 0x0002, 2, 1);
    let pm = FogOfWarMap::single_bit_mask(1);
    assert_eq!(pm, 0x0002);
    assert!(m.is_visible_to_player(1, 1, pm));
    assert!(!m.is_fogged_to_player(1, 1, pm));
    assert!(!m.is_masked_to_player(1, 1, pm));
    assert!(m.is_fogged_to_player(2, 1, pm));
    assert!(m.is_masked_to_player(3, 1, pm));
    // 判定值=JASS FogState 枚举原值。
    assert_eq!(FogState::Masked.raw(), 1);
    assert_eq!(FogState::Fogged.raw(), 2);
    assert_eq!(FogState::Visible.raw(), 4);
    assert_eq!(FOG_OF_WAR_MASKED, 1);
    assert_eq!(FOG_OF_WAR_FOGGED, 2);
    assert_eq!(FOG_OF_WAR_VISIBLE, 4);
}

#[test]
fn player_mask_bits_and_f000_sentinel() {
    let mut m = map8();
    // 多玩家位：mode4 掩码 0b0011 双槽生效，第三槽仍黑掩。
    m.write_rect(FOG_OF_WAR_VISIBLE, 0b0011, 0, 0, 1, 1);
    assert_eq!(m.state_at(0, 0, 0x0001), FogState::Visible);
    assert_eq!(m.state_at(0, 0, 0x0002), FogState::Visible);
    assert_eq!(m.state_at(0, 0, 0x0004), FogState::Masked);
    // 联盟掩码（player+0x2e0 域宿主供给形）：并集查询。
    assert_eq!(m.state_at(0, 0, 0x0007), FogState::Visible);
    // 可见位 |0xf000 哨兵（e0259.md 勘误③语境）：槽 12 位恒 b0——原版行为。
    assert_eq!(
        m.state_at(5, 5, 0x1000),
        FogState::Visible,
        "f000 哨兵命中 b0"
    );
    // single_bit_mask：short 截断（FUN_6f2321d0 返回 short；槽 16..31→0）。
    assert_eq!(FogOfWarMap::single_bit_mask(0), 0x0001);
    assert_eq!(FogOfWarMap::single_bit_mask(15), 0x8000);
    assert_eq!(FogOfWarMap::single_bit_mask(16), 0x0000);
    assert_eq!(FogOfWarMap::single_bit_mask(31), 0x0000);
    // 掩码 0：三分支皆不命中 → b2。
    assert_eq!(m.state_at(5, 5, 0), FogState::Masked);
}

#[test]
fn layout_padded_width_do_while_loop() {
    // FUN_6f232eb0 第 5 步：宽≤2 → (2,1)；否则 ≥宽 最小 2 幂。
    for (w, pw, sh) in [
        (1, 2, 1),
        (2, 2, 1),
        (3, 4, 2),
        (4, 4, 2),
        (5, 8, 3),
        (8, 8, 3),
        (9, 16, 4),
        (64, 64, 6),
        (65, 128, 7),
    ] {
        let m = FogOfWarMap::new(w, 4, true, true);
        assert_eq!((m.padded_width(), m.shift_log2()), (pw, sh), "width={w}");
        assert_eq!((m.width(), m.height()), (w, 4));
    }
}

#[test]
fn rect_kernel_half_open_and_clamp_family() {
    let mut m = FogOfWarMap::new(5, 4, true, true); // pw=8/shift=3
    m.write_rect(FOG_OF_WAR_VISIBLE, 0x0001, 0, 0, 3, 1);
    for col in 0..3 {
        assert_eq!(m.state_at(col, 0, 1), FogState::Visible, "col={col}");
    }
    // 半开：x1=3 不写、y1=1 不写（无行渗漏=stride 纪律）。
    assert_eq!(m.state_at(3, 0, 1), FogState::Masked);
    assert_eq!(m.state_at(0, 1, 1), FogState::Masked);
    // x1/y1 仅无符上钳：负远角 → 钳到上界（非空段）→ [0,7)×[0,7)。
    let mut m = FogOfWarMap::new(8, 8, true, true);
    m.write_rect(FOG_OF_WAR_VISIBLE, 0x0001, -1, -1, -5, -5);
    assert_eq!(m.state_at(0, 0, 1), FogState::Visible);
    assert_eq!(m.state_at(6, 6, 1), FogState::Visible);
    assert_eq!(m.state_at(7, 0, 1), FogState::Masked, "x1 钳 7 半开不含");
    assert_eq!(m.state_at(0, 7, 1), FogState::Masked, "y1 钳 7 半开不含");
    // 倒置区间（x0≥x1）：零写入。
    let mut m = map8();
    m.write_rect(FOG_OF_WAR_VISIBLE, 0x0001, 5, 5, 2, 6);
    assert_eq!(m.state_at(5, 5, 1), FogState::Masked);
    // x0 无符上钳后 x0==x1：零写入。
    let mut m = map8();
    m.write_rect(FOG_OF_WAR_VISIBLE, 0x0001, 99, 0, 100, 1);
    assert_eq!(m.state_at(7, 0, 1), FogState::Masked);
}

#[test]
fn cell_kernel_u8_truncation_and_spill() {
    let mut m = FogOfWarMap::new(5, 4, true, true); // pw=8/shift=3/cells=32
                                                    // x=8（=pw）→ 索引 8 = 次行首格：u8 截断+补齐 stride 的越行别名（原版保留）。
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0001, 8, 0);
    assert_eq!(m.state_at(0, 1, 1), FogState::Visible, "spill 别名到 (0,1)");
    assert_eq!(m.state_at(0, 0, 1), FogState::Masked);
    // x=258 → 低 8 位 2 → 落 (0,2)。
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0001, 258, 0);
    assert_eq!(m.state_at(2, 0, 1), FogState::Visible);
    // 越出整表（原版堆松弛带）→ 丢弃、无 panic。
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0001, 200, 0);
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0001, 0, 200);
    assert_eq!(m.state_at(4, 3, 1), FogState::Masked);
}

#[test]
fn row_kernel_inclusive_and_literal_tail() {
    let mut m = map8();
    // 含端 [start,end]：奇起点补格+对界成对+偶终点尾格 → 1..5 全写。
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 2, 1, 5);
    for col in 1..=5 {
        assert_eq!(m.state_at(col, 2, 1), FogState::Visible, "col={col}");
    }
    assert_eq!(m.state_at(0, 2, 1), FogState::Masked);
    assert_eq!(m.state_at(6, 2, 1), FogState::Masked);
    // 单格（奇）：奇数补格命中、无对界无尾。
    let mut m = map8();
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 3, 5, 5);
    assert_eq!(m.state_at(5, 3, 1), FogState::Visible);
    assert_eq!(m.state_at(4, 3, 1), FogState::Masked);
    // 单格（偶）：偶数终点尾格命中。
    let mut m = map8();
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 3, 4, 4);
    assert_eq!(m.state_at(4, 3, 1), FogState::Visible);
    assert_eq!(m.state_at(5, 3, 1), FogState::Masked);
    // 空段退化位形（end<start 且 end 偶）：奇补格 start + 尾格落对界推进位
    // ——体级转录（FUN_6f233420 计数形），不按惯例修空。
    let mut m = map8();
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 3, 5, 2);
    assert_eq!(m.state_at(5, 3, 1), FogState::Visible, "奇补格");
    assert_eq!(m.state_at(6, 3, 1), FogState::Visible, "偶尾格落推进位");
    assert_eq!(m.state_at(4, 3, 1), FogState::Masked);
    // 负 end（奇）：仅有符上钳不回升——奇补格后无对界无尾。
    let mut m = map8();
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 0, 3, -3);
    assert_eq!(m.state_at(3, 0, 1), FogState::Visible);
    assert_eq!(m.state_at(4, 0, 1), FogState::Masked);
    // end 上钳 ≤w-1。
    let mut m = map8();
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 0, 2, 99);
    for col in 2..=7 {
        assert_eq!(m.state_at(col, 0, 1), FogState::Visible, "col={col}");
    }
    // 行门=无符 row<height：row 8（含负 row）零写入。
    let mut m = map8();
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, 8, 0, 7);
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0001, -1, 0, 7);
    assert_eq!(
        m.state_at(0, 0, 1),
        FogState::Masked,
        "row 门拒（无符比较负→巨值）"
    );
}

#[test]
fn circle_radius_dispatch_r0_r1_r2() {
    // r=1：矩形(col-1,row-1,col+1,row+1) 半开 → 2×2 块（e0259.md「3×3」页旁
    // 注按体级读 2×2；勘正候选归 e0259 窗）。
    let mut m = map8();
    m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 4, 4, 1)
        .unwrap();
    for (col, row) in [(3, 3), (4, 3), (3, 4), (4, 4)] {
        assert_eq!(m.state_at(col, row, 1), FogState::Visible, "({col},{row})");
    }
    assert_eq!(m.state_at(5, 4, 1), FogState::Masked);
    assert_eq!(m.state_at(2, 2, 1), FogState::Masked);
    // r=2：2×2 块 + 四臂 (col±2,row)/(col,row±2)（经单格核）。
    let mut m = map8();
    m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 4, 4, 2)
        .unwrap();
    for (col, row) in [
        (3, 3),
        (4, 3),
        (3, 4),
        (4, 4),
        (2, 4),
        (6, 4),
        (4, 2),
        (4, 6),
    ] {
        assert_eq!(m.state_at(col, row, 1), FogState::Visible, "({col},{row})");
    }
    assert_eq!(m.state_at(5, 3, 1), FogState::Masked, "r=2 对角缺口");
    // r=0：整链跳过。
    let mut m = map8();
    m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 4, 4, 0)
        .unwrap();
    assert_eq!(m.state_at(4, 4, 1), FogState::Masked);
}

#[test]
fn circle_edge_clamp_and_arm_drop() {
    // 中心钳制臂（FUN_6f1ce680 末段）：越界中心 → (7,7)；矩形臂半开到边界。
    let mut m = map8();
    m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 99, 99, 1)
        .unwrap();
    assert_eq!(m.state_at(6, 6, 1), FogState::Visible);
    assert_eq!(m.state_at(7, 7, 1), FogState::Masked, "x1/y1 钳 7 半开不含");
    // 角落 r=2：负臂经单格核 u8 截断 → 越表丢弃；正臂保留。
    let mut m = map8();
    m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 0, 0, 2)
        .unwrap();
    for (col, row) in [(0, 0), (2, 0), (0, 2)] {
        assert_eq!(m.state_at(col, row, 1), FogState::Visible, "({col},{row})");
    }
    assert_eq!(
        m.state_at(1, 1, 1),
        FogState::Masked,
        "r=2 角落 2×2 仅 (0,0)"
    );
    assert_eq!(m.state_at(7, 7, 1), FogState::Masked, "负臂丢弃全局无扰动");
}

#[test]
fn circle_radius_ge3_structured_reject() {
    let mut m = map8();
    // r≥3：span 半宽表建造体 FUN_6f2331d0 不在库——结构化拒绝，不猜形状。
    assert_eq!(
        m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 4, 4, 3),
        Err(RadiusSpanUnproven { radius: 3 })
    );
    // 原版 else 臂收一切 ≠0/1/2（含负数）——拒绝面同域。
    assert_eq!(
        m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0001, 4, 4, -1),
        Err(RadiusSpanUnproven { radius: -1 })
    );
    // 拒绝=零状态变更。
    assert_eq!(m.state_at(4, 4, 1), FogState::Masked);
    assert_eq!(fog_va::SPAN_HALFWIDTH_BUILDER_MISSING, 0x6f23_31d0);
}

#[test]
fn toggle_fog_enable_memsets_visible_table() {
    let mut m = map8();
    m.write_cell(FOG_OF_WAR_VISIBLE, 0x0001, 2, 2);
    assert!(m.is_visible_to_player(2, 2, 1));
    // FUN_6f231d00(v=0)：memset 可见表（(高<<shift)*2=整表）+落旗。
    m.set_fog_enabled(false);
    assert!(!m.fog_enabled());
    // 重开（v≠0 无 memset）：黑掩已被 mode4 清位 → 已探索 → Fogged
    // （若无 memset 则应保持 Visible——差分证明整表清零）。
    m.set_fog_enabled(true);
    assert_eq!(m.state_at(2, 2, 1), FogState::Fogged);
}

#[test]
fn toggle_fog_mask_enable_clear_gate() {
    // native 路径（0x6f1e0ba0 固定 clear=0）：关掩码不清黑掩表。
    let mut m = map8();
    m.set_fog_mask_enabled(false, false);
    assert!(!m.fog_mask_enabled());
    m.set_fog_mask_enabled(true, false);
    assert_eq!(m.state_at(0, 0, 1), FogState::Masked, "黑掩表未清");
    // 内部路径（clear≠0）：关掩码时 memset 黑掩表。
    let mut m = map8();
    m.set_fog_mask_enabled(false, true);
    m.set_fog_mask_enabled(true, false);
    assert_eq!(m.state_at(0, 0, 1), FogState::Fogged, "黑掩表已清→已探索");
}

#[test]
fn state_at_clamp_arm_ce680() {
    let m = map8();
    // FUN_6f1ce680 钳制臂：负→0、超界→w-1/h-1（查询前段）。
    assert_eq!(m.state_at(-5, -5, 1), m.state_at(0, 0, 1));
    assert_eq!(m.state_at(999, 999, 1), m.state_at(7, 7, 1));
    // 补齐列（col≥真实宽）不可经查询触达：钳到 4（宽 5 图）。
    let m5 = FogOfWarMap::new(5, 4, true, true);
    assert_eq!(m5.state_at(7, 0, 1), m5.state_at(4, 0, 1));
    assert_eq!(m5.state_at(6, 0, 1), FogState::Masked);
}

#[test]
fn write_then_query_multi_player_flow() {
    // 写后查询综合：矩形 Fogged 清两表 → 双槽降迷雾；单格 Masked 恢复黑掩。
    let mut m = map8();
    m.write_rect(FOG_OF_WAR_FOGGED, 0b0011, 0, 0, 2, 2);
    for pm in [0x0001u16, 0x0002] {
        assert_eq!(m.state_at(1, 1, pm), FogState::Fogged, "pm={pm:#06x}");
    }
    assert_eq!(m.state_at(1, 1, 0x0004), FogState::Masked);
    m.write_cell(FOG_OF_WAR_MASKED, 0x0002, 1, 1);
    assert_eq!(m.state_at(1, 1, 0x0002), FogState::Masked);
    assert_eq!(
        m.state_at(1, 1, 0x0001),
        FogState::Fogged,
        "槽 0 不受槽 1 写影响"
    );
    // 行写核 mode4 与圆域 r=1 叠加（互不冲突位）。
    m.write_row(FOG_OF_WAR_VISIBLE, 0x0004, 5, 1, 3);
    assert_eq!(m.state_at(2, 5, 0x0004), FogState::Visible);
    m.set_fog_state_radius(FOG_OF_WAR_VISIBLE, 0x0008, 5, 5, 1)
        .unwrap();
    assert_eq!(m.state_at(4, 4, 0x0008), FogState::Visible);
    assert_eq!(m.state_at(4, 4, 0x0001), FogState::Masked);
}

#[test]
fn va_anchors_pinned() {
    // 站点锚回归（防漂移；证据面常量不承载行为断言）。
    assert_eq!(fog_va::JUDGMENT_CORE, 0x6f1c_3010);
    assert_eq!(fog_va::JUDGMENT_TABLE_RDATA, 0x6f96_6160);
    assert_eq!(fog_va::QUERY_FOGGED_CORE, 0x6f1e_7980);
    assert_eq!(fog_va::QUERY_VISIBLE_CORE, 0x6f1e_8ec0);
    assert_eq!(fog_va::QUERY_MASKED_CORE, 0x6f1e_7e70);
    assert_eq!(fog_va::INIT_MAIN, 0x6f23_2eb0);
    assert_eq!(fog_va::WRITE_CELL, 0x6f1f_5110);
    assert_eq!(fog_va::WRITE_RECT, 0x6f1f_5180);
    assert_eq!(fog_va::WRITE_ROW_MASKED, 0x6f23_3420);
    assert_eq!(fog_va::WRITE_ROW_FOGGED, 0x6f23_3360);
    assert_eq!(fog_va::WRITE_ROW_VISIBLE, 0x6f23_3570);
    assert_eq!(fog_va::WRITE_CIRCLE, 0x6f1f_4dd0);
    assert_eq!(fog_va::SPAN_TABLE_BUILD, 0x6f23_1ea0);
    assert_eq!(fog_va::SET_FOG_ENABLED, 0x6f23_1d00);
    assert_eq!(fog_va::SET_FOG_MASK_ENABLED, 0x6f23_1d90);
    assert_eq!(fog_va::FOG_ENABLE_HANDLER, 0x6f1e_0b70);
    assert_eq!(fog_va::FOG_MASK_ENABLE_HANDLER, 0x6f1e_0ba0);
    assert_eq!(fog_va::WORLD_TO_GRID, 0x6f1c_e680);
    assert_eq!(fog_va::PLAYER_MASK_OF, 0x6f23_21d0);
}
