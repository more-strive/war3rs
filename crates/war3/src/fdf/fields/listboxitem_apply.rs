//! fdf::fields::listboxitem_apply —— LISTBOXITEM 属性体 apply[15] 两色支＋
//! apply[23] 色通道供给侧＋`FUN_6f0e2ac0` 谓词体（E-0334 增补「MENU-EV3：
//! Q6 小件四项」X2/X3/X4；2026-12-06 M-MISC-W2 消费窗落码——全静态字节钉级，
//! probe_e0334c_menu_ev3_misc.py 25/25 双跑同哈希）。
//!
//! **不接调用方**：apply 表 idx 是 FDF 解析域运行期值（分派器
//! `FUN_6f095a50` 索引 `[obj+0x2c]`→`[idx*4+0x6f95a4a0]`；`+0x2c` 无 imm 写
//! 站，§X3.idxtbl），apply[15]/apply[23] 的运行期进入点未取证——本模块只落
//! 纯核与锚，消费注记登记。语料菜单两色恒 0 的既有承载不变
//! （[`crate::render::frameui::listbox_highlight_e0334b`]）。
//!
//! **装配序显式输入（不自拟）**：apply[15] 两支「通道→字节位」的 shl 映射未
//! 钉到指令级（探针 §X2 只钉四通道**读取序**＋`shl 8 累或`链形）——映射做
//! 成显式输入 [`ColourShiftMap`]；MENU/EditBox 族既有记录形
//! `A<<24|R<<16|G<<8|B`（E-0334 事实④末条）与 TEXT 族 `R<<24|G<<16|B<<8|A`
//! （E-0275④）两种先例并存、apply[15]（LISTBOXITEM 体）归属未取证。

// ─────────────────────────
// apply[15]（FUN_6f093ef0）§X2
// ─────────────────────────

/// apply[15] 属性体（FUN_6f093ef0，len 0x115，sha256 `436e6d94…df567`；基
/// apply=FUN_6f092fd0、尾 ret 0xc）。
pub const FN_APPLY15: u32 = 0x6f09_3ef0;
/// apply[15] 全文件唯一 dword 落点表（全局唯一 apply 表；idx=15）。
pub const APPLY_TABLE: u32 = 0x6f95_a4a0;
/// apply[15] 在表内 0 基槽（0x6f95a4dc＝表+15*4；e0334 增补 C11 既有面复钉）。
pub const APPLY15_TABLE_SLOT: usize = 15;
/// 打包乘数（`0x6f956ab0`＝f32 255.0；§X2.scale）。
pub const APPLY15_SCALE_255_VA: u32 = 0x6f95_6ab0;
/// `+0x240` 支门站（`test byte [esi+0x21c],1`＝bit0；§X2.gate240）。
pub const APPLY15_GATE240_STATION: u32 = 0x6f09_3f07;
/// `+0x244` 支门站（`test byte [esi+0x21c],2`＝bit1；§X2.gate244）。
pub const APPLY15_GATE244_STATION: u32 = 0x6f09_3f8b;
/// `+0x240` 支写站（`mov [edi+0x240],…` 族；站 0x6f093f75）。
pub const APPLY15_WRITE240_STATION: u32 = 0x6f09_3f75;
/// `+0x244` 支写站（`mov [edi+0x244],eax`；§X2.chan244 站 0x6f093ff1）。
pub const APPLY15_WRITE244_STATION: u32 = 0x6f09_3ff1;
/// 两支尾脏站（`mov eax,[edi];call [vt+0x108]`；§X2.dirty 0x6f093f7d/0x6f093ff9）。
pub const APPLY15_DIRTY_STATIONS: [u32; 2] = [0x6f09_3f7d, 0x6f09_3ff9];
/// `+0x240` 支四通道读取序（def+0x1fc/+0x200/+0x204/+0x208；既有记录形复钉）。
pub const APPLY15_CHANNELS_240: [u32; 4] = [0x1fc, 0x200, 0x204, 0x208];
/// `+0x244` 支四通道读取序（def+0x20c/+0x210/+0x214/+0x218——§X2.chan244
/// 四条 movss 读取指令地址序 0x6f093f94/fa4/fba/fd2）。
pub const APPLY15_CHANNELS_244: [u32; 4] = [0x20c, 0x210, 0x214, 0x218];
/// 两支旗标门 dword（def+0x21c；`test byte` 位 0/1 两支独立判）。
pub const APPLY15_GATE_FLAG_OFF: u32 = 0x21c;

/// 通道→字节位装配序（**显式输入枚举**——探针与摘要都未钉到指令级，不自拟；
/// 每通道 0/8/16/24 的一个排列）。
///
/// 登记消费注记：既有两族先例＝MENU/EditBox `A<<24|R<<16|G<<8|B`、TEXT
/// `R<<24|G<<16|B<<8|A`；apply[15]（LISTBOXITEM 体）归属未取证——齐备即接。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColourShiftMap {
    /// 通道 0（读取序第 1 通道）的 shl 位数。
    pub shift0: u32,
    /// 通道 1 的 shl 位数。
    pub shift1: u32,
    /// 通道 2 的 shl 位数。
    pub shift2: u32,
    /// 通道 3 的 shl 位数。
    pub shift3: u32,
}

/// 逐位打包链（§X2.chan244 钉形：`×255.0f`→`cvttss2si` i32→`movzx byte` u8
/// 钳→`shl` 累或）。
///
/// - 乘 [`APPLY15_SCALE_255`] 后 C 强转截断（`cvttss2si`；负值/越域行为同
///   C int 截断面——Rust `as i32` 饱和与 C 截断仅越界分歧，本面按值域
///   0.0..=1.0 输入承载）；
/// - `movzx byte`＝取低 8 位钳；
/// - `shl` 位＝显式输入 [`ColourShiftMap`]，逐通道累或。
pub const APPLY15_SCALE_255: f32 = 255.0;

fn pack_channel(v: f32, shift: u32) -> u32 {
    (((v * APPLY15_SCALE_255) as i32) as u32 & 0xff) << shift
}

/// apply[15] 打包（四通道按读取序＋显式装配序映射）。
pub fn apply15_pack(channels: &[f32; 4], map: &ColourShiftMap) -> u32 {
    pack_channel(channels[0], map.shift0)
        | pack_channel(channels[1], map.shift1)
        | pack_channel(channels[2], map.shift2)
        | pack_channel(channels[3], map.shift3)
}

/// apply[15] 一轮纯核（两支门各自独立判——`def+0x21c` bit0→`+0x240` 支、
/// bit1→`+0x244` 支；两支可同开）：各自走打包链写项字段＋脏站记录。
///
/// `item240`/`item244`＝项 `+0x240`/`+0x244` 两色字段的显式输入承载；返回
/// （240 支是否执行、244 支是否执行）与脏站计数（每执行支各一）。
pub fn apply15_colours(
    gate_bits: u8,
    channels_240: &[f32; 4],
    channels_244: &[f32; 4],
    map: &ColourShiftMap,
    item240: &mut Option<u32>,
    item244: &mut Option<u32>,
) -> (bool, bool, u32) {
    let mut dirty = 0u32;
    let run240 = gate_bits & 1 != 0;
    let run244 = gate_bits & 2 != 0;
    if run240 {
        *item240 = Some(apply15_pack(channels_240, map));
        dirty += 1; // 站 0x6f093f7d＝call [vt+0x108]
    }
    if run244 {
        *item244 = Some(apply15_pack(channels_244, map));
        dirty += 1; // 站 0x6f093ff9＝call [vt+0x108]
    }
    (run240, run244, dirty)
}

// ─────────────────────────
// apply[23]（FUN_6f0947a0）§X3
// ─────────────────────────

/// apply[23] 属性体（FUN_6f0947a0，len 0x97，sha256 `0efc328f…d9bfb`）。
pub const FN_APPLY23: u32 = 0x6f09_47a0;
/// apply[23] 表内 0 基槽（表 0x6f95a4fc＝表+23*4）。
pub const APPLY23_TABLE_SLOT: usize = 23;
/// apply[23] 基 apply（FUN_6f092c50＝同表 idx2；§X3.a23_base）。
pub const FN_APPLY23_BASE: u32 = 0x6f09_2c50;
/// 分派器（FUN_6f095a50＝装配走查器 ASSEMBLY_WALKER 同体，见
/// `crate::fdf::registry::factory_targets`；门 `[this+0x38]==0`、站
/// 0x6f095a60 `mov eax,[esi+0x2c]`→0x6f095a63 `mov eax,[eax*4+0x6f95a4a0]`）。
pub const FN_APPLY_DISPATCHER: u32 = 0x6f09_5a50;
/// 分派器索引站（`mov eax,[esi+0x2c]`）。
pub const APPLY_DISPATCH_IDX_STATION: u32 = 0x6f09_5a60;
/// 分派器取表站（`mov eax,[eax*4+0x6f95a4a0]`）。
pub const APPLY_DISPATCH_TBL_STATION: u32 = 0x6f09_5a63;
/// apply[23] 两子对象字段（this+0x1a8/+0x1ac 门→FUN_6f095a50 透传，
/// 载荷 def+0x204/+0x208；§X3.a23_base）。
pub const APPLY23_SUB_OBJECTS: [u32; 2] = [0x1a8, 0x1ac];
/// apply[23] 两写站门字段（this+0x1b8；bit1/bit2）。
pub const APPLY23_GATE_FLAG_OFF: u32 = 0x1b8;
/// 写站 1（`[arg+0x214]=[this+0x1b0]`；门 +0x1b8 bit1；站 0x6f094809）。
pub const APPLY23_WRITE1_STATION: u32 = 0x6f09_4809;
/// 写站 2（`[arg+0x20c]=[this+0x1b4]`；门 bit2；站 0x6f094825）。
pub const APPLY23_WRITE2_STATION: u32 = 0x6f09_4825;
/// 两写站 def 落点（+0x214/+0x20c——**apply[15] 打包源的动态供给侧**）。
pub const APPLY23_DEF_TARGETS: [u32; 2] = [0x214, 0x20c];
/// 两写站后的 FUN_6f0b4df0 站（各一）。
pub const FN_APPLY23_MARK: u32 = 0x6f0b_4df0;

/// apply[23] 体序纯核（§X3.a23/a23_writes）：基 apply 先行→两子对象透传
/// （载荷 def+0x204/+0x208）→门 bit1 写 `[def+0x214]`→门 bit2 写
/// `[def+0x20c]`（各随 FUN_6f0b4df0 一站）。
///
/// 返回（子对象透传列表、写站记录列表）。
pub fn apply23_colour_channels(
    sub_objects: [bool; 2],
    gate_bits: u8,
    src_1b0: u32,
    src_1b4: u32,
) -> (Vec<u32>, Vec<(u32, u32, u32)>) {
    // 基 apply FUN_6f092c50 先行（体序第一站；载荷面不在本核）。
    let _ = FN_APPLY23_BASE;
    let mut forwarded = Vec::new();
    for (i, on) in sub_objects.iter().enumerate() {
        if *on {
            // 载荷 def+0x204/+0x208（两子对象各一）。
            forwarded.push(APPLY23_SUB_OBJECTS[i]);
        }
    }
    let mut writes = Vec::new();
    if gate_bits & 2 != 0 {
        writes.push((APPLY23_WRITE1_STATION, 0x214, src_1b0));
    }
    if gate_bits & 4 != 0 {
        writes.push((APPLY23_WRITE2_STATION, 0x20c, src_1b4));
    }
    let _ = FN_APPLY23_MARK; // 每写站随一站（记录形）
    (forwarded, writes)
}

// ─────────────────────────
// FUN_6f0e2ac0 谓词体 §X4
// ─────────────────────────

/// 谓词体（FUN_6f0e2ac0，len 0x49，sha256 `0302933c…135fc`）＝**谓词体**非
/// 换算算术体（C12 相邻体 `FUN_6f0e2b10` 未动）。
pub const FN_PREDICATE_6F0E2AC0: u32 = 0x6f0e_2ac0;

/// `FUN_6f0e2ac0` 四步短路序纯核（§X4.mgr/keysel/exist/pred）：
///
/// 1. 管理器门 [`mgr()`]==0→返 0；
/// 2. 键选择 `arg==0→0xa8`、`arg≠0→0xaa`（`cmovne`）；
/// 3. [`exists(key)`]≠0（键已在场）→返 0；
/// 4. [`tail(0)`]≠0→布尔 1（`neg/sbb/inc` 形），否则 0。
pub fn predicate_6f0e2ac0(
    arg: u32,
    mgr: &dyn Fn() -> u32,
    exists: &dyn Fn(u32) -> u32,
    tail: &dyn Fn(u32) -> u32,
) -> u32 {
    if mgr() == 0 {
        return 0;
    }
    let key = if arg == 0 { 0xa8 } else { 0xaa };
    if exists(key) != 0 {
        return 0;
    }
    u32::from(tail(0) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 打包链逐位（f32→i32→u8 钳→shl 累或）与装配序枚举承载。
    #[test]
    fn pack_chain_and_shift_map() {
        let map_a = ColourShiftMap {
            shift0: 24,
            shift1: 16,
            shift2: 8,
            shift3: 0,
        };
        let map_b = ColourShiftMap {
            shift0: 0,
            shift1: 8,
            shift2: 16,
            shift3: 24,
        };
        // 非对称通道样本：四量化值互异（255/127/63/191）⇒ 两映射结果互异可区分；
        // 原样本 [1.0,0.0,0.0,1.0] 只有通道 0/3 两枚 255，镜像映射同得
        // 0xFF0000FF＝不可区分（旧 map_b 期望 0x0000ffff 与输入不自洽）。
        // 逐位推导（§X2 钉形：×255.0f→cvttss2si 截断→u8 钳→shl 累或）：
        // 1.0→0xFF、0.5→127.5→0x7F、0.25→63.75→0x3F、0.75→191.25→0xBF。
        let chans = [1.0, 0.5, 0.25, 0.75];
        assert_eq!(
            apply15_pack(&chans, &map_a),
            0xff7f_3fbf, // 255<<24 | 127<<16 | 63<<8 | 191
            "map_a 形（枚举承载≠断言原版）"
        );
        assert_eq!(
            apply15_pack(&chans, &map_b),
            0xbf3f_7fff, // 255 | 127<<8 | 63<<16 | 191<<24
            "map_b 形（枚举承载≠断言原版）"
        );
        // u8 钳：1.2×255=306→(int)306→&0xff=50。
        let v = pack_channel(1.2, 0);
        assert_eq!(v, 50);
        // 0.99×255=252.45→252。
        assert_eq!(pack_channel(0.99, 8), 252 << 8);
    }

    /// apply[15] 两支门独立判＋脏站计数。
    #[test]
    fn apply15_gates_independent() {
        let map = ColourShiftMap {
            shift0: 24,
            shift1: 16,
            shift2: 8,
            shift3: 0,
        };
        let c240 = [0.0; 4];
        let c244 = [1.0; 4];
        let mut i240 = None;
        let mut i244 = None;
        let (r240, r244, dirty) = apply15_colours(0, &c240, &c244, &map, &mut i240, &mut i244);
        assert!(!r240 && !r244 && dirty == 0 && i240.is_none() && i244.is_none());
        let (r240, r244, dirty) = apply15_colours(1, &c240, &c244, &map, &mut i240, &mut i244);
        assert!(r240 && !r244 && dirty == 1 && i240 == Some(0));
        let (r240, r244, dirty) = apply15_colours(3, &c240, &c244, &map, &mut i240, &mut i244);
        assert!(r240 && r244 && dirty == 2 && i244 == Some(0xffff_ffff));
        let _ = (r240, r244, dirty);
    }

    /// apply[23] 体序：基 apply 先行→子对象透传→两写站门。
    #[test]
    fn apply23_body_order() {
        let (fwd, writes) = apply23_colour_channels([true, false], 2, 0x11, 0x22);
        assert_eq!(fwd, vec![0x1a8], "仅 +0x1a8 子对象透传（载荷 def+0x204）");
        assert_eq!(
            writes,
            vec![(APPLY23_WRITE1_STATION, 0x214, 0x11)],
            "bit1→[def+0x214]=[this+0x1b0]"
        );
        let (fwd, writes) = apply23_colour_channels([true, true], 6, 0x11, 0x22);
        assert_eq!(fwd, vec![0x1a8, 0x1ac]);
        // gate=6＝bit1+bit2 同置：两写站都执行（§X3.a23_writes 两门各自独立），
        // 体序＝站址序（0x6f094809 < 0x6f094825）。
        assert_eq!(
            writes,
            vec![
                (APPLY23_WRITE1_STATION, 0x214, 0x11),
                (APPLY23_WRITE2_STATION, 0x20c, 0x22),
            ],
            "双门：bit1→[def+0x214]=[this+0x1b0] 先行，bit2→[def+0x20c]=[this+0x1b4] 随后"
        );
        let (_, writes) = apply23_colour_channels([false, false], 0, 0, 0);
        assert!(writes.is_empty());
    }

    /// 谓词四步短路序（闭包注入三体；键选择＝§X4.keysel：arg≠0→0xaa、
    /// arg==0→0xa8——键在场闭包匹配实际所选键，传入键值逐次钉）。
    #[test]
    fn predicate_short_circuit() {
        let calls_cell = std::cell::RefCell::new(Vec::<&'static str>::new());
        let keys_cell = std::cell::RefCell::new(Vec::<u32>::new());
        let mgr = || {
            calls_cell.borrow_mut().push("mgr");
            1u32
        };
        // 键在场闭包：匹配实际所选键——非零入参实选 0xaa（旧用例只认 0xa8，
        // 与 arg=1 的实选键不匹配＝断言与键选择不自洽，按 §X4.keysel 修正）。
        let exists_aa = |k: u32| {
            calls_cell.borrow_mut().push("exists");
            keys_cell.borrow_mut().push(k);
            u32::from(k == 0xaa) // 键 0xaa 已在场
        };
        let tail = |v: u32| {
            calls_cell.borrow_mut().push("tail");
            7u32 + v
        };
        assert_eq!(
            predicate_6f0e2ac0(1, &mgr, &exists_aa, &tail),
            0,
            "键在场即假"
        );
        assert_eq!(*calls_cell.borrow(), vec!["mgr", "exists"]);
        assert_eq!(&*keys_cell.borrow(), &[0xaa], "arg=1 ⇒ 键 0xaa");
        // 键不存在 → 走尾调用（tail(0)=0→布尔 0；tail(0)+1≠0→布尔 1）。
        let exists_absent = |k: u32| {
            calls_cell.borrow_mut().push("exists");
            keys_cell.borrow_mut().push(k);
            0u32
        };
        let tail0 = |v: u32| {
            calls_cell.borrow_mut().push("tail");
            v // 0→布尔 0
        };
        assert_eq!(predicate_6f0e2ac0(1, &mgr, &exists_absent, &tail0), 0);
        let tail1 = |v: u32| {
            calls_cell.borrow_mut().push("tail");
            1u32 + v
        };
        assert_eq!(
            predicate_6f0e2ac0(0, &mgr, &exists_absent, &tail1),
            1,
            "≠0⇒1"
        );
        assert_eq!(
            *calls_cell.borrow(),
            vec!["mgr", "exists", "mgr", "exists", "tail", "mgr", "exists", "tail"]
        );
        // 键值全序列钉：arg=1→0xaa、arg=0→0xa8（两向键选择，§X4.keysel）。
        assert_eq!(&*keys_cell.borrow(), &[0xaa, 0xaa, 0xa8]);
        // 管理器门 0→返 0 且不进键选择。
        let mgr0 = || 0u32;
        let absent = |_: u32| panic!("short-circuit failed");
        let t = |_: u32| panic!("short-circuit failed");
        assert_eq!(predicate_6f0e2ac0(1, &mgr0, &absent, &t), 0);
    }
}
