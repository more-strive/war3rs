//! 槽55 绑定机制域：FieldDomain 执行器+BindEvent+bind_row/bind_table+CLoading 分段装载+皮肤装载表（E-0070/E-0163/E-0165/E-0166 消费链）。
use super::tables::{
    BindRow, BindTable, ExpandedRow, MAIN_MENU_TABLE, SCORE_SCREEN_TABLE, SINGLE_PLAYER_TABLE,
};
use super::tables_ext::{
    CAMPAIGN_TABLE, CHATROOM_TABLE, CUSTOM_CAMPAIGN_TABLE, LM_CREATE_TABLE, LM_JOIN_TABLE,
    LOAD_SAVED_TABLE, SKIRMISH_TABLE, VIEW_REPLAY_TABLE,
};
use super::tables_options::OPTIONS_TABLE;
use super::targets;
use crate::fdf::cframe::{FrameArena, FrameId};

/// 按 `FUN_6f2bd430` 三段门形状执行 [`LOADING_TABLE`]：逐段绑定、段间门
/// 查（原版语义：查名返 0 写 0 → 门见 0 短路——模型以「字段未绑」承载 0，
/// 门失败后的段不再尝试）。
/// CLoading 槽55 `FUN_6f2bd430` 顺序绑定表（E-0165 §B2 13 对，原序）。
///
/// 纯查族：13 站全为裸查 `FUN_6f09ef40`（名字走 ECX），**零事件注册/零使能
/// 位/零注册通道**——CLoading 无按钮。名↔字段 = Loading.fdf 'Loading' 子树
/// 声明序（e0124 帧树↔E-0165 语料重取逐名一致）；顶层 'LoadingPlayerSlot'
/// 独立帧**不入**本表（玩家槽数组带按名另取，`loading_targets::BAND_CTOR`）。
/// 绑定区间 +0x188..+0x1b8 步 4 恰 13 槽位（含 `+400` 十进制形=+0x190）。
pub const LOADING_TABLE: BindTable = BindTable {
    index: 1,
    class: "CLoading",
    slot55_va: 0x6f2b_d430,
    rows: &[
        BindRow::Fixed {
            name: "LoadingBackground",
            event: None,
            field: Some(0x188),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingBar",
            event: None,
            field: Some(0x18c),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingBarText",
            event: None,
            field: Some(0x190),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingCustomPanel",
            event: None,
            field: Some(0x194),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingTitleText",
            event: None,
            field: Some(0x198),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingSubtitleText",
            event: None,
            field: Some(0x19c),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingText",
            event: None,
            field: Some(0x1a0),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleePanel",
            event: None,
            field: Some(0x1a4),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "MinimapImage",
            event: None,
            field: Some(0x1a8),
            kind: "SPRITE",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleeMapName",
            event: None,
            field: Some(0x1ac),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleeGameTypeLabel",
            event: None,
            field: Some(0x1b0),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleeGameTypeValue",
            event: None,
            field: Some(0x1b4),
            kind: "TEXT",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "LoadingMeleePlayerContainer",
            event: None,
            field: Some(0x1b8),
            kind: "FRAME",
            enable_gate: false,
            column_channel: false,
        },
    ],
};

/// `FUN_6f2bd430` 三段非空门（raw e64a 伪码机械形状）：段1 绑
/// +0x188/+0x18c/+0x190 → 门查全非空才段2（+0x194..+0x1a0）→ 门查才段3
/// （+0x1a4..+0x1b8）；任一门失败即整体短路（尾收 FUN_6f771125 退出）。
/// 段1 通过后段2 前另有 LoadingBar vt+0xe8 版本化名安装与
/// `FUN_6f2e72b0(0)` 装载态门 setter（this+0x168 写方）——段间动作体，
/// 非 CControlSet 面，不落事件流。
pub const LOADING_STAGE_GATES: [&[u32]; 3] = [
    &[0x188, 0x18c, 0x190],
    &[0x194, 0x198, 0x19c, 0x1a0],
    &[0x1a4, 0x1a8, 0x1ac, 0x1b0, 0x1b4, 0x1b8],
];

pub fn bind_loading_staged(domain: &mut FieldDomain, arena: &mut FrameArena) -> Vec<BindEvent> {
    let rows: Vec<ExpandedRow> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    let mut out = Vec::new();
    let mut cursor = 0usize;
    for gate in LOADING_STAGE_GATES {
        for row in &rows[cursor..cursor + gate.len()] {
            out.extend(bind_row(domain, arena, row, false));
        }
        cursor += gate.len();
        if gate.iter().any(|off| domain.get(*off).is_none()) {
            break;
        }
    }
    out
}

/// `+0x1e4` 双分支单条帧虚调（**形状级**：只落帧名/字段/槽位号，不标显/隐
/// ——极性归 E-0177 勘误候选复核窗，见模块头「未证处不实现」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadingVtCall {
    pub name: &'static str,
    pub field: u32,
    pub vt_off: usize,
}

/// `+0x1e4` 双分支帧调用矩阵（E-0165 §B2；raw e64a 伪码 94/95/133 与
/// 137/138 行机械定案，字段归属按 13 绑定表——e0165.md 正文矩阵括号内
/// 字段偏移系笔误，E-0177 勘误候选已按绑定表勘正）。
///
/// - `custom_present=false` 近战路：MeleePanel vt+0xd4 → CustomPanel
///   vt+0xd0 → MinimapImage vt+0xd0（第三调在玩家槽数组带构造之后）。
/// - `custom_present=true` 自定义/战役路：MeleePanel vt+0xd0 →
///   CustomPanel vt+0xd4（无 MinimapImage 调用）。
///
/// 旗标写方=运行期会话/路径缓冲（`loading_targets::CUSTOM_PRESENT_WRITER`），
/// 本函数不写旗标、只按代入值给出调用形状。
pub fn loading_visibility_calls(custom_present: bool) -> &'static [LoadingVtCall] {
    const MELEE: [LoadingVtCall; 3] = [
        LoadingVtCall {
            name: "LoadingMeleePanel",
            field: 0x1a4,
            vt_off: 0xd4,
        },
        LoadingVtCall {
            name: "LoadingCustomPanel",
            field: 0x194,
            vt_off: 0xd0,
        },
        LoadingVtCall {
            name: "MinimapImage",
            field: 0x1a8,
            vt_off: 0xd0,
        },
    ];
    const CUSTOM: [LoadingVtCall; 2] = [
        LoadingVtCall {
            name: "LoadingMeleePanel",
            field: 0x1a4,
            vt_off: 0xd0,
        },
        LoadingVtCall {
            name: "LoadingCustomPanel",
            field: 0x194,
            vt_off: 0xd4,
        },
    ];
    if custom_present {
        &CUSTOM
    } else {
        &MELEE
    }
}

/// 十三屏表集合（E-0166 三屏 + E-0165 CLoading + E-0243 扩屏八页 +
/// E-0289③ 增补 OptionsMenu〔w37 判读收口〕；余屏未对表=沿留不转录）。
pub const BIND_TABLES: [BindTable; 13] = [
    MAIN_MENU_TABLE,
    SINGLE_PLAYER_TABLE,
    OPTIONS_TABLE,
    SCORE_SCREEN_TABLE,
    LOADING_TABLE,
    SKIRMISH_TABLE,
    CUSTOM_CAMPAIGN_TABLE,
    CAMPAIGN_TABLE,
    LM_JOIN_TABLE,
    LM_CREATE_TABLE,
    CHATROOM_TABLE,
    VIEW_REPLAY_TABLE,
    LOAD_SAVED_TABLE,
];

/// 按屏枚举取装载表。
pub fn bind_table_for(index: u8) -> Option<&'static BindTable> {
    BIND_TABLES.iter().find(|t| t.index == index)
}

// ─────────────────────────
// 绑定执行器（字段域 + 事件对）
// ─────────────────────────

/// 字段域（屏对象字段槽；E-0166 写站形承载：`[this+off]=帧`）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FieldDomain {
    fields: Vec<(u32, Option<FrameId>)>,
}

impl FieldDomain {
    pub fn new() -> Self {
        Self::default()
    }

    /// 字段当前帧（`None` = 空槽/未绑）。
    pub fn get(&self, offset: u32) -> Option<FrameId> {
        self.fields
            .iter()
            .find(|(off, _)| off == &offset)
            .and_then(|(_, f)| *f)
    }

    fn slot(&mut self, offset: u32) -> &mut Option<FrameId> {
        if let Some(pos) = self.fields.iter().position(|(off, _)| off == &offset) {
            &mut self.fields[pos].1
        } else {
            self.fields.push((offset, None));
            let last = self.fields.last_mut().expect("刚插入");
            &mut last.1
        }
    }

    /// 已占字段数（装载完整性断言面）。
    pub fn bound_count(&self) -> usize {
        self.fields.iter().filter(|(_, f)| f.is_some()).count()
    }
}

/// 绑定单步效果（E-0166 写站形 + E-0101 注册对）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindEvent {
    /// 字段挂接成功：帧指针引用计数 ++ → 旧值 --/零释放 → [this+off]=帧。
    FieldAttached {
        name: String,
        offset: u32,
        frame: u32,
        previous: Option<u32>,
    },
    /// 旧字段帧计数归零释放。
    OldFieldReleased { frame: u32 },
    /// 查名未命中（裸查/helper 查名返 0；装载序短路的门控形态如实上报）。
    NameMissed { name: String },
    /// 事件注册对（名→事件号→通道；执行方=注册原语 0x6f0bf020/0x6f0ac5f0）。
    EventRegistered {
        name: String,
        event: u32,
        column_channel: bool,
    },
    /// 使能态调用（vt+0x10c(使能)；BattleNet 可用门 `FUN_6f029ab0()==0` 形态）。
    EnableSet { name: String, enabled: bool },
    /// 显示调用（vt+0xd0；SS ReplaySavedButton 形态）。
    Shown { name: String },
}

/// 执行一条展开行（查名→字段挂接→事件注册→使能/显示形状）。
///
/// `battle_net_usable` 为 `FUN_6f029ab0()==0` 的代入值（业务名未决②沿留）。
pub fn bind_row(
    domain: &mut FieldDomain,
    arena: &mut FrameArena,
    row: &ExpandedRow,
    battle_net_usable: bool,
) -> Vec<BindEvent> {
    bind_row_scoped(
        domain,
        arena,
        row,
        battle_net_usable,
        crate::fdf::cframe::targets::COARSE_KEY_SLOT55,
    )
}

/// 同 [`bind_row`]，查名带外层粗键（E-0163① 两级名字表：粗键→名→帧）。
///
/// 非零粗键消费面＝屏 22 行初始化站（`FUN_6f2bda00` 查名第二寄存器=行玩家 id，
/// E-0287D 事实⑥）；无作用域形等价于旧形（粗键
/// [`crate::fdf::cframe::targets::COARSE_KEY_SLOT55`]）。
pub fn bind_row_scoped(
    domain: &mut FieldDomain,
    arena: &mut FrameArena,
    row: &ExpandedRow,
    battle_net_usable: bool,
    coarse: u32,
) -> Vec<BindEvent> {
    let mut out = Vec::new();
    let Some(frame) = arena.find_child_scoped(coarse, &row.name) else {
        out.push(BindEvent::NameMissed {
            name: row.name.clone(),
        });
        return out;
    };
    if let Some(offset) = row.field {
        let previous = domain.get(offset);
        arena.ref_inc(frame);
        if let Some(old) = previous {
            if arena.ref_dec(old) {
                out.push(BindEvent::OldFieldReleased { frame: old.0 });
            }
        }
        let _ = domain.slot(offset).insert(frame);
        out.push(BindEvent::FieldAttached {
            name: row.name.clone(),
            offset,
            frame: frame.0,
            previous: previous.map(|f| f.0),
        });
    }
    if let Some(event) = row.event {
        out.push(BindEvent::EventRegistered {
            name: row.name.clone(),
            event,
            column_channel: row.column_channel,
        });
    }
    if row.enable_gate {
        let enabled = battle_net_usable;
        out.push(BindEvent::EnableSet {
            name: row.name.clone(),
            enabled,
        });
    }
    out
}

/// 执行一张装载表（表序逐行；E-0166 三屏原序）。
pub fn bind_table(
    domain: &mut FieldDomain,
    arena: &mut FrameArena,
    table: &BindTable,
    battle_net_usable: bool,
) -> Vec<BindEvent> {
    let mut out = Vec::new();
    for row in table.rows {
        for expanded in row.expand() {
            out.extend(bind_row(domain, arena, &expanded, battle_net_usable));
        }
    }
    out
}

// ─────────────────────────
// Hilighted/Disabled 装载表 + intern 注册表（E-0163 ③）
// ─────────────────────────

/// 皮肤装载表静态内容（@0x6f95cbc0 活档 2 条 +NULL 终止；E-0163 ③）。
pub const SKIN_TABLE: [(&str, u32); 2] = [
    ("Hilighted", targets::SKIN_VALUE_HILIGHTED),
    ("Disabled", targets::SKIN_VALUE_DISABLED),
];

/// 槽63 do-while 装载模型（FUN_6f0bf210：i*8 步进、终止查名指针==0）。
/// 返回 (名, 值) 装载序（= [`SKIN_TABLE`] 原序）。
pub fn load_skin_table() -> Vec<(&'static str, u32)> {
    SKIN_TABLE.to_vec()
}

/// 0x18 带 intern 注册表模型（FUN_6f18e490 语义：node[0]=键、node[5]=名、
/// node[6]=值；node[5] 变更时释放旧柄 intern 新串——模型以节点替换承载）。
#[derive(Debug, Default, PartialEq)]
pub struct SkinRegistry {
    nodes: Vec<(String, u32)>,
    /// 释放旧柄记录（Ordinal_403 释放形状）。
    pub released: Vec<String>,
}

impl SkinRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// intern 登记形状（Ordinal_590 取键→GetOrAdd→node[6]=值；同名替换
    /// 记旧名释放）。原键 = Ordinal_590(name)（算法未证）→模型以精确名比对。
    pub fn intern(&mut self, name: &str, value: u32) {
        if let Some(node) = self.nodes.iter_mut().find(|(n, _)| n == name) {
            if node.1 != value {
                self.released.push(node.0.clone());
                node.1 = value;
            }
        } else {
            self.nodes.push((name.to_string(), value));
        }
    }

    /// 装载整表（槽63 do-while 顺序）。
    pub fn load(&mut self) {
        for (name, value) in load_skin_table() {
            self.intern(name, value);
        }
    }

    pub fn value_of(&self, name: &str) -> Option<u32> {
        self.nodes.iter().find(|(n, _)| n == name).map(|&(_, v)| v)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
