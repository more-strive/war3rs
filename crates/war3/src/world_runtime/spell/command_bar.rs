//! S7：`CCommandBar` 运行期订单类型哈希表（`GetOrderFlags@0x6f399290` 真体）与旗标
//! 写方链（`RegisterOrder@0x6f3aca90` ← 三外壳 ← 50 注册站）。
//!
//! 证据（`docs/evidence/e0310.md` 增补二 事实一～事实四；`evidence/summaries/
//! e0310-e0309-e0308-e0247-closure.txt` §Q1 的 F / R0–R4 系列）：**无静态初始化表**——
//! 旗标全来自注册站实参，`GetOrderFlags` 只查 `CCommandBar`（`[game+0x3c8]`）内嵌的
//! `OrderTypeReg`（`bar+0x188`）运行期哈希表：
//! - `h = TSHash_Hash4(&orderId)`；`mask=[bar+0x1ac]`，`mask==-1 → 0`；
//!   `bucket=[bar+0x1a4]+(h&mask)*12`，循环节点 `[n]==h && [n+0x14]==orderId → [n+0x18]`，
//!   未命中 `0`；
//! - `RegisterOrder(bar; [a0, orderId, F, a3, a4, a5, a6, a7, a8])`：以 8 字节键
//!   `{a0, orderId}`（`Hash8`）在按钮记录表（`bar+0x160`）查/建记录并写
//!   `[+0xc]=a3 / [+0x10]=F / [+0x14]=a4 / [+0x59c]=a5 / [+0x5a0]=a6 / [+0x5b4]=a8`；
//!   订单类型表**未找到才新建节点并写 F**——同 id 再注册不改旗标（**首次注册者胜**，
//!   真字节 R1h）；侧效 `0x6f3afe10(rec;a7)` → `0x6f332860(a7)`（图标，内体未证 U-S8）；
//! - 三外壳：`Reg5_Static`（`s4`→F，`a3=0xd0142`、`a4=0`、`a7=s3`）、`Reg7_Static`
//!   （`s1`→F，`s2..s7` 直传）、`Game_RegisterIfAbsent`（已有按钮记录则**不注册**）、
//!   `Game_ReRegister`（以现有记录重建，旗标不变、`a7:=x`、`a8:=0`）；`CGameUI`
//!   访问器返 0 时两外壳直接返回、不注册。
//!
//! 哈希模型（真字节 V46/R0a 逐位对拍）：键按小端字节序展开、**截至最后一个非零字节**；
//! `s1=0x7FED7FED`、`s2=0xEEEEEEEE`；逐字节 `b`：
//! `s1=(s1+s2)^(T[b>>4]-T[b&15])`、`s2=s1+3+(s2<<5)+b+s2`，返 `s1`。
//!
//! **显式边界**：`U-S7`（各能力类虚取值器 `vt+0x308..0x350` 的运行期订单 id／旗标）、
//! `U-S9`（仅静态 4 站的运行期输入）、`U-S10`（同 orderId 异 F 的注册先后取决于各能力类
//! `RegisterButtons` 调用序）、`U-S17`（扩容 `newSize` 公式未逐句转录——本模块只保证
//! 「扩容后全量可查」）、`U-S18`（`Game_ReRegister` 记录缺席时原版读空指针，产品取 0）。

use std::collections::BTreeMap;

/// `GetOrderFlags` 只取低 10 位做路由（`F &= 0x3ff`）。
pub const ORDER_FLAG_ROUTE_MASK: u32 = 0x3ff;
/// bit1：点目标（`COrderPoint`/`COrderTarget` 二选一）。
pub const ORDER_FLAG_POINT: u32 = 0x2;
/// bit2：特殊点（与 bit1 同置时走 `COrderTarget` 带点坐标）。
pub const ORDER_FLAG_SPECIAL_POINT: u32 = 0x4;
/// bit3：建筑（点订单以 `owner` 作 slot 且返 0）。
pub const ORDER_FLAG_BUILDING: u32 = 0x8;
/// bit7（`0x80`）：目标订单尾段复检门。
pub const ORDER_FLAG_TAIL_RECHECK: u32 = 0x80;
/// `Reg5_Static` 固定写入的 `a3`（`0xd0142`＝订单 id 空哨兵位）。
pub const REG5_A3: u32 = 0xD01_42;
/// 哈希 16 项表（`0x6f964420`，与 `0x6f964460` 逐字相同）。
pub const HASH_LUT: [u32; 16] = [
    0x98AA_3D0C,
    0xF67B_CA9E,
    0xC46C_A84C,
    0x2AC9_D845,
    0x9A1C_F1DD,
    0x6450_148E,
    0x8516_213D,
    0xC088_2BBF,
    0xF10C_2A9C,
    0x9D7C_F013,
    0xCD84_5F5E,
    0x1D4B_D837,
    0x1055_F69A,
    0xA6A8_7DCD,
    0x312D_8D9E,
    0x645A_1CEC,
];
/// 桶链超过该节点数触发扩容（`GrowCheck@0x6f39e5b0` 判定 `>13`）。
pub const GROW_CHAIN_THRESHOLD: usize = 13;
/// 首建时的桶数（真字节 R1c：首注册后 `mask=3`）。
pub const INITIAL_BUCKETS: usize = 4;

/// `TSHash_Hash4`／`TSHash_Hash8` 的公共核（小端字节序，截至最后一个非零字节）。
pub fn ts_hash(bytes: &[u8]) -> u32 {
    let mut s1: u32 = 0x7FED_7FED;
    let mut s2: u32 = 0xEEEE_EEEE;
    for &b in bytes {
        let lut = HASH_LUT[(b >> 4) as usize].wrapping_sub(HASH_LUT[(b & 0x0F) as usize]);
        s1 = s1.wrapping_add(s2) ^ lut;
        s2 = s1
            .wrapping_add(3)
            .wrapping_add(s2 << 5)
            .wrapping_add(b as u32)
            .wrapping_add(s2);
    }
    s1
}

fn trim_trailing_zero(buf: &[u8]) -> &[u8] {
    let end = buf
        .iter()
        .rposition(|b| *b != 0)
        .map(|i| i + 1)
        .unwrap_or(0);
    &buf[..end]
}

/// `TSHash_Hash4@0x6f17a710`（真字节 V46：`0x0→0x7fed7fed`、`0xd0003→0x85accd94`、
/// `0xd002c→0x6d53f358`、`0xd0072→0xc4e4da2b`、`0xd0066→0xf7ddb0f0`）。
pub fn ts_hash4(key: u32) -> u32 {
    ts_hash(trim_trailing_zero(&key.to_le_bytes()))
}

/// `TSHash_Hash8@0x6f17a760`（按钮记录表 8 字节键 `{a0, orderId}`）。
pub fn ts_hash8(a0: u32, order_id: u32) -> u32 {
    let mut buf = [0u8; 8];
    buf[..4].copy_from_slice(&a0.to_le_bytes());
    buf[4..].copy_from_slice(&order_id.to_le_bytes());
    ts_hash(trim_trailing_zero(&buf))
}

/// `OrderTypeReg` 单节点（引擎节点头 `0x1c` 字节＋载荷：`+0x14` id、`+0x18` 旗标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderTypeNode {
    pub hash: u32,
    pub order_id: u32,
    pub flags: u32,
}

/// `OrderTypeReg`（`bar+0x188`）：12 字节桶（`+0` 偏置 4、`+4` next 链、`+8` 首节点）的
/// 运行期哈希表；产品用「每桶一条按插入序头插的链表」等价承载。
#[derive(Debug, Clone)]
pub struct OrderTypeTable {
    buckets: Vec<Vec<OrderTypeNode>>,
    mask: i32,
    grow_calls: u32,
    nodes: usize,
}

impl Default for OrderTypeTable {
    /// 空表：`mask=-1`、桶数组未建（真字节 `R1a/R1b` 初值）。
    fn default() -> Self {
        OrderTypeTable {
            buckets: Vec::new(),
            mask: -1,
            grow_calls: 0,
            nodes: 0,
        }
    }
}

impl OrderTypeTable {
    /// `mask==-1`＝空表（或桶数组未建）。
    pub fn mask(&self) -> i32 {
        self.mask
    }
    pub fn len(&self) -> usize {
        self.nodes
    }
    pub fn is_empty(&self) -> bool {
        self.nodes == 0
    }
    /// 扩容次数（真字节 R1j：90 个 id 连注册共 3 次；本模块只保证「扩容后全量可查」，
    /// 次数随 `U-S17` 的 `newSize` 公式待勘）。
    pub fn grow_calls(&self) -> u32 {
        self.grow_calls
    }

    /// `GetOrderFlags@0x6f399290` 的查表核：`mask==-1 → 0`；命中返 `[n+0x18]`，否则 0。
    pub fn get(&self, order_id: u32) -> u32 {
        if self.mask < 0 || self.buckets.is_empty() {
            return 0;
        }
        let h = ts_hash4(order_id);
        let idx = (h & self.mask as u32) as usize;
        let Some(chain) = self.buckets.get(idx) else {
            return 0;
        };
        chain
            .iter()
            .find(|n| n.hash == h && n.order_id == order_id)
            .map(|n| n.flags)
            .unwrap_or(0)
    }

    /// 写方：**未找到才新建**（首次注册者胜）；返回是否新建节点。
    pub fn register(&mut self, order_id: u32, flags: u32) -> bool {
        let h = ts_hash4(order_id);
        if self.mask < 0 || self.buckets.is_empty() {
            self.buckets = vec![Vec::new(); INITIAL_BUCKETS];
            self.mask = (INITIAL_BUCKETS - 1) as i32;
        }
        let idx = (h & self.mask as u32) as usize;
        if self.buckets[idx]
            .iter()
            .any(|n| n.hash == h && n.order_id == order_id)
        {
            return false;
        }
        self.buckets[idx].insert(
            0,
            OrderTypeNode {
                hash: h,
                order_id,
                flags,
            },
        );
        self.nodes += 1;
        self.grow_if_needed();
        true
    }

    /// 桶链 >13 节点 → 桶数翻倍并全量重挂（`U-S17`：`newSize` 公式未逐句转录）。
    fn grow_if_needed(&mut self) {
        let need = self.buckets.iter().any(|c| c.len() > GROW_CHAIN_THRESHOLD);
        if !need {
            return;
        }
        let mut all: Vec<OrderTypeNode> = self.buckets.iter().flatten().copied().collect();
        let new_len = self.buckets.len() * 2;
        self.buckets = vec![Vec::new(); new_len];
        self.mask = (new_len - 1) as i32;
        let mask = self.mask as u32;
        // 重挂保持原插入序（真字节：摘全节点后按 `hash & 新 mask` 重挂）。
        for node in all.drain(..) {
            let idx = (node.hash & mask) as usize;
            self.buckets[idx].insert(0, node);
        }
        self.grow_calls += 1;
        self.grow_if_needed();
    }
}

/// 按钮记录（`CCommandBar` 按钮记录表节点 `rec=node+0x1c`；引擎另有 UI 描述槽 `+0/+4`
/// 与本模块无关，`-1` 哨兵位不承载业务）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ButtonRecord {
    /// `[rec+4]` 动作族／归属键（与 orderId 共同构成 8 字节查表键）。
    pub a0: u32,
    /// `[rec+8]` 订单 id。
    pub order_id: u32,
    /// `[rec+0x10]` 订单旗标 `F`。
    pub flags: u32,
    /// `[rec+0xc]`（`Reg5`＝`0xd0142`、`Reg7`＝`s2`）。
    pub a3: u32,
    /// `[rec+0x14]`（`Reg5`＝0、`Reg7`＝`s3`）。
    pub a4: u32,
    /// `[rec+0x59c]`（`s1`／`s4`）。
    pub a5: u32,
    /// `[rec+0x5a0]`（`s2`／`s5`）。
    pub a6: u32,
    /// `[rec+0x5b4]`（`s5`／`s7`）。
    pub a8: u32,
    /// `a7`：图标路径串登记值（侧效 `0x6f3afe10`／`0x6f332860` 的入参；内体未证 U-S8）。
    pub art: u32,
}

/// `RegisterOrder` 的 9 实参（`ret 0x24`，恒返 0）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegisterArgs {
    pub a0: u32,
    pub order_id: u32,
    pub flags: u32,
    pub a3: u32,
    pub a4: u32,
    pub a5: u32,
    pub a6: u32,
    pub a7: u32,
    pub a8: u32,
}

/// `CCommandBar`（`[game+0x3c8]`）：按钮记录表（`+0x160`）＋订单类型表（`+0x188`）。
#[derive(Debug, Clone, Default)]
pub struct CommandBar {
    buttons: BTreeMap<(u32, u32), ButtonRecord>,
    order_types: OrderTypeTable,
    /// 图标侧效登记序（`0x6f3afe10(rec;a7)`→`0x6f332860(a7)`；内体未证 U-S8）。
    art_log: Vec<u32>,
}

impl CommandBar {
    /// `GetOrderFlags@0x6f399290(orderId)`（`ecx=bar`）。
    pub fn get_order_flags(&self, order_id: u32) -> u32 {
        self.order_types.get(order_id)
    }
    /// `CCommandBar_FindButton@0x6f398950(bar; {a0, orderId})`（`Hash8` 于 `bar+0x160`）。
    pub fn find_button(&self, a0: u32, order_id: u32) -> Option<&ButtonRecord> {
        self.buttons.get(&(a0, order_id))
    }
    pub fn button_count(&self) -> usize {
        self.buttons.len()
    }
    /// 订单类型表读面（扩容读数／节点数）。
    pub fn order_types(&self) -> &OrderTypeTable {
        &self.order_types
    }
    pub fn art_log(&self) -> &[u32] {
        &self.art_log
    }

    /// `RegisterOrder@0x6f3aca90`：建/覆写按钮记录，订单类型表未找到才写旗标（首次胜）。
    pub fn register_order(&mut self, args: RegisterArgs) -> u32 {
        let rec = ButtonRecord {
            a0: args.a0,
            order_id: args.order_id,
            flags: args.flags,
            a3: args.a3,
            a4: args.a4,
            a5: args.a5,
            a6: args.a6,
            a8: args.a8,
            art: args.a7,
        };
        self.buttons.insert((args.a0, args.order_id), rec);
        self.order_types.register(args.order_id, args.flags);
        self.art_log.push(args.a7);
        0
    }
}

/// `Game_RegisterIfAbsent@0x6f3552c0`：已有按钮记录则返现有记录、**不调 `RegisterOrder`**。
pub fn game_register_if_absent(bar: &mut CommandBar, args: RegisterArgs) -> u32 {
    if bar.find_button(args.a0, args.order_id).is_some() {
        return 0;
    }
    bar.register_order(args)
}

/// `Reg5_Static@0x6f359a80(a0=ecx, orderId=edx; [s1..s5]) ret 0x14`：
/// `s4`→F、`a3=0xd0142`、`a4=0`、`a7=s3`、`a8=s5`；`CGameUI` 空（`None`）时不注册。
pub fn reg5_static(
    bar: Option<&mut CommandBar>,
    a0: u32,
    order_id: u32,
    s1: u32,
    s2: u32,
    s3: u32,
    s4: u32,
    s5: u32,
) -> u32 {
    let Some(bar) = bar else { return 0 };
    game_register_if_absent(
        bar,
        RegisterArgs {
            a0,
            order_id,
            flags: s4,
            a3: REG5_A3,
            a4: 0,
            a5: s1,
            a6: s2,
            a7: s3,
            a8: s5,
        },
    )
}

/// `Reg7_Static@0x6f359ac0(a0, orderId; [s1..s7]) ret 0x1c`：`s1`→F、`s2..s7` 直传。
pub fn reg7_static(
    bar: Option<&mut CommandBar>,
    a0: u32,
    order_id: u32,
    s1: u32,
    s2: u32,
    s3: u32,
    s4: u32,
    s5: u32,
    s6: u32,
    s7: u32,
) -> u32 {
    let Some(bar) = bar else { return 0 };
    game_register_if_absent(
        bar,
        RegisterArgs {
            a0,
            order_id,
            flags: s1,
            a3: s2,
            a4: s3,
            a5: s4,
            a6: s5,
            a7: s6,
            a8: s7,
        },
    )
}

/// `Game_ReRegister@0x6f34df50(ecx=game; [a0, orderId, x]) ret 0xc`：以现有记录重建——
/// 旗标不变、`a7:=x`、`a8:=0`。记录缺席时原版读空指针（未定义），产品取 0 字段（`U-S18`）。
pub fn game_re_register(bar: &mut CommandBar, a0: u32, order_id: u32, x: u32) -> u32 {
    let (flags, a3, a4, a5, a6) = match bar.find_button(a0, order_id) {
        Some(r) => (r.flags, r.a3, r.a4, r.a5, r.a6),
        None => (0, 0, 0, 0, 0),
    };
    bar.register_order(RegisterArgs {
        a0,
        order_id,
        flags,
        a3,
        a4,
        a5,
        a6,
        a7: x,
        a8: 0,
    })
}

/// 已证真实旗标站（`F` 取事实四终值）。注册序按真字节 R4a 的先后，且守两条本件执行序约束：
/// `0xd0007` 取 `0x04000020`（Build 站先于 `0x20` 站）、`0xd0032` 取 `4`（Acolyte 站先于
/// HarvestBase 的 `0x8004`）。同 id 异 F 的**类间**先后仍取决各能力类 `RegisterButtons`
/// 调用序（`U-S10`），本表只钉本件实测值。
pub const KNOWN_FLAG_SITES: [(u32, u32); 33] = [
    (0xD000_F, 0x0002_8006), // attack（事实四 `0x28006`）
    (0xD001_0, 0x0100_0002), // attackground
    (0xD000_4, 0x1),         // stop
    (0xD001_1, 0x0002_8006), // attackonce（事实四 `0x28006`）
    (0xD001_2, 0x6),         // move
    (0xD001_6, 0x6),         // patrol
    (0xD001_9, 0x1),         // holdposition
    (0xD000_C, 0x0400_8006), // setrally
    (0xD000_8, 0x1),         // CmdCancel（0x6f40cc80）
    (0xD000_7, 0x0400_0020), // Build 的 CmdCancel（先于 0x20 站）
    (0xD002_0, 0x20),        // CmdSelectSkill
    (0xD003_2, 0x4),         // harvest（Acolyte 站先于 HarvestBase 0x8004）
    (0xD003_5, 0x1),         // autoharvestgold
    (0xD003_6, 0x1),         // autoharvestlumber
    (0xD003_1, 0x1),         // resumeharvesting
    (0xD003_4, 0x1),         // returnresources
    (0xD00B_3, 0x0800_0004), // entangle
    (0xD00B_4, 0x0800_0004), // entangleinstant
    (0xD021_9, 0x0800_0001), // autoentangle
    (0xD021_A, 0x0800_0001), // autoentangleinstant
    (0xD01E_E, 0x0010_0200),
    (0xD01E_F, 0x0010_0200),
    (0xD01F_0, 0x0010_0200),
    (0xD01F_1, 0x0010_0200),
    (0xD003_B, 0x0010_0200),
    (0xD003_C, 0x0010_0200),
    (0xD003_D, 0x0010_0200),
    (0xD003_E, 0x0010_0200),
    (0xD003_F, 0x0010_0200),
    (0xD004_0, 0x0010_0200),
    (0xD004_1, 0x0010_0200),
    (0xD004_2, 0x0010_0200),
    (0xD004_3, 0x0010_0200),
];

/// 依 [`KNOWN_FLAG_SITES`] 顺序把已证旗标注册进命令栏（首次胜）。
///
/// 只登「立即数旗标」站；`vt+0xNNN` 站（能力类运行期取值）与仅静态 4 站不在本表
/// （`U-S7`/`U-S9`）。`purchase 0xd000b` 只在仅静态站注册，真字节命令栏里未入表
/// （`GetOrderFlags` 返 0），故本表不含。
pub fn install_known_flags(bar: &mut CommandBar) {
    for (order_id, flags) in KNOWN_FLAG_SITES {
        // 走 `Reg7_Static` 形（a0=0）——已证站的 a0 均为 0（Build/循环站除外，其 a0 不参与
        // 订单类型表写入），此处只钉「订单类型表首值」这一可观察量。
        reg7_static(Some(bar), 0, order_id, flags, 0, 0, 0, 0, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash4_and_hash8_parity() {
        // 真字节 V46 五键。
        assert_eq!(ts_hash4(0), 0x7FED_7FED);
        assert_eq!(ts_hash4(0xD0003), 0x85AC_CD94);
        assert_eq!(ts_hash4(0xD002C), 0x6D53_F358);
        assert_eq!(ts_hash4(0xD0072), 0xC4E4_DA2B);
        assert_eq!(ts_hash4(0xD0066), 0xF7DD_B0F0);
        // 8 字节键：高 dword 为 0 时与 Hash4 同值（同一「截至末非零字节」规则）。
        assert_eq!(ts_hash8(0xD0012, 0), ts_hash4(0xD0012));
        // 真字节 R1c：RegisterOrder('move') 的节点哈希。
        assert_eq!(ts_hash4(0xD0012), 0x988B_B146);
        assert_eq!(ts_hash4(0xD0012) & 3, 2, "R1c 首节点落在桶 2");
    }

    #[test]
    fn flags_first_registration_wins_and_growth_keeps_all() {
        let mut bar = CommandBar::default();
        assert_eq!(bar.get_order_flags(0xD000F), 0, "空表（mask -1）→ 0");
        bar.register_order(RegisterArgs {
            a0: 1,
            order_id: 0xD000F,
            flags: 0x28006,
            ..Default::default()
        });
        assert_eq!(bar.get_order_flags(0xD000F), 0x28006);
        // 同 id 异 F 再注册：订单类型表保持首值，按钮记录各自覆写。
        bar.register_order(RegisterArgs {
            a0: 2,
            order_id: 0xD000F,
            flags: 0x9999,
            ..Default::default()
        });
        assert_eq!(bar.get_order_flags(0xD000F), 0x28006, "首次注册者胜");
        assert_eq!(bar.find_button(2, 0xD000F).unwrap().flags, 0x9999);
        assert_eq!(bar.find_button(1, 0xD000F).unwrap().flags, 0x28006);
        // 90 个 id 连注册：扩容后全量可查。
        for i in 0..90u32 {
            let id = 0xD1000 + i;
            bar.register_order(RegisterArgs {
                a0: 0,
                order_id: id,
                flags: 0x100 + i,
                ..Default::default()
            });
        }
        for i in 0..90u32 {
            let id = 0xD1000 + i;
            assert_eq!(bar.get_order_flags(id), 0x100 + i, "扩容后 {id:#x}");
            assert!(bar.find_button(0, id).is_some());
        }
        assert_eq!(bar.button_count(), 92);
        assert!(bar.order_types().grow_calls() >= 1, "应发生扩容");
        assert_eq!(bar.order_types().len(), 91, "1（move/id 首值）+ 90");
    }

    #[test]
    fn shells_and_re_register() {
        let mut bar = CommandBar::default();
        // Reg5：s4→F、a3=0xd0142、a7=s3、a8=s5。
        assert_eq!(
            reg5_static(Some(&mut bar), 0xAAAA, 0xD0013, 1, 2, 3, 4, 5),
            0
        );
        let rec = *bar.find_button(0xAAAA, 0xD0013).unwrap();
        assert_eq!(rec.flags, 4);
        assert_eq!(rec.a3, REG5_A3);
        assert_eq!((rec.a5, rec.a6, rec.a8), (1, 2, 5));
        assert_eq!(rec.art, 3);
        // 二次同键：不重注册，记录与旗标不变。
        let before = *bar.find_button(0xAAAA, 0xD0013).unwrap();
        reg5_static(Some(&mut bar), 0xAAAA, 0xD0013, 9, 9, 9, 9, 9);
        assert_eq!(*bar.find_button(0xAAAA, 0xD0013).unwrap(), before);
        assert_eq!(bar.get_order_flags(0xD0013), 4);
        // Reg7：s1→F；同 orderId 异 a0 → 新按钮记录但旗标保持首值。
        reg7_static(Some(&mut bar), 0xBBBB, 0xD0013, 0x1000, 2, 3, 4, 5, 6, 7);
        assert_eq!(bar.get_order_flags(0xD0013), 4, "同 id 异 a0 不改首值");
        assert!(bar.find_button(0xBBBB, 0xD0013).is_some());
        // ReRegister：旗标不变、a7:=x、a8:=0。
        game_re_register(&mut bar, 0xBBBB, 0xD0013, 0x2222);
        let rec = *bar.find_button(0xBBBB, 0xD0013).unwrap();
        assert_eq!((rec.flags, rec.art, rec.a8), (0x1000, 0x2222, 0));
        assert_eq!(bar.get_order_flags(0xD0013), 4);
        // CGameUI 空 → 不注册。
        assert_eq!(reg5_static(None, 0, 0xD0014, 1, 2, 3, 4, 5), 0);
        assert_eq!(bar.get_order_flags(0xD0014), 0);
    }

    #[test]
    fn known_flag_sites_match_true_bytes() {
        let mut bar = CommandBar::default();
        install_known_flags(&mut bar);
        let cases = [
            (0xD000_F, 0x28006u32),
            (0xD001_0, 0x100_0002),
            (0xD000_4, 1),
            (0xD001_1, 0x28006),
            (0xD001_2, 6),
            (0xD001_6, 6),
            (0xD001_9, 1),
            (0xD000_C, 0x0400_8006),
            (0xD000_8, 1),
            (0xD000_7, 0x0400_0020),
            (0xD002_0, 0x20),
            (0xD003_2, 4),
            (0xD00B_3, 0x0800_0004),
        ];
        for (id, f) in cases {
            assert_eq!(bar.get_order_flags(id), f, "{id:#x}");
        }
        // 未注册 id 与仅静态站（purchase 0xd000b）→ 0。
        assert_eq!(bar.get_order_flags(REG5_A3), 0);
        assert_eq!(bar.get_order_flags(0xD000B), 0);
    }
}
