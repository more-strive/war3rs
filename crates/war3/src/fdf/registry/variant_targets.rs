//! E-0173 GLUE 变体注册消费模型（装载点→注册器→派生表 7 条 GetOrAdd）。
//!
//! 含锚常量带与模型层（TypeNameEntry/VariantNode/VariantRegistry 等，自根层迁入）。
use crate::frametype::FrameTypes;

// ---- 事实①（读方/装载点，boot 期） ----
/// 装载链头 `FUN_6f0280e0`（Engine.cpp 装载带；静态 callers 空=boot 间接入口）。
pub const BOOT_CALLER: u32 = 0x6f02_80e0;
/// 派生表唯一读方指令位 `0x6f028260`（`mov ecx,0x6f9517e8`；xrefs 全库唯一）。
pub const BOOT_TABLE_OPERAND_SITE: u32 = 0x6f02_8260;
/// 装载点记录数（`mov edx,7`）。
pub const BOOT_RECORD_COUNT: usize = 7;
/// 静态派生表基址（`mov ecx,0x6f9517e8`；即 E-0030 七行表）。
pub const STATIC_DERIVED_TABLE: u32 = 0x6f95_17e8;

// ---- 事实②（注册器双胎/两运行时表/节点布局） ----
/// 活注册器 `FUN_6f066bb0`（唯一 caller=FUN_6f0280e0；boot 一次）。
pub const REGISTRAR_LIVE: u32 = 0x6f06_6bb0;
/// 死胎注册器 `FUN_6f066ac0`（callers 空；与活体唯一差异=record[2] 存 +0x20）。
pub const REGISTRAR_DEAD: u32 = 0x6f06_6ac0;
/// 主表 33 型幂等注册 `FUN_6f07a930`（注册器体首调+每装载会话头；不走派生表，
/// E-0019 复读定案）。
pub const MAIN_TABLE_REGISTRAR: u32 = 0x6f07_a930;
/// 类型名表 `DAT_6fbb9094`（33+7=40 条；派生条目指基型工厂）。
pub const TYPE_NAME_TABLE: usize = 0x6fbb_9094;
/// 运行时派生表 TSHashTable 对象 `0x6fbb8994`（GetOrAdd 目标；
/// =注册表对象 0x6fbb8984+0x10 成员，E-0062 事实⑤两口径同指）。
pub const RUNTIME_DERIVED_TABLE: usize = 0x6fbb_8994;
/// 其桶/掩码全局（对象 +0x1c/+0x24 即 DAT_6fbb89b0/DAT_6fbb89b8）。
pub const RUNTIME_DERIVED_BUCKETS: usize = 0x6fbb_89b0;
pub const RUNTIME_DERIVED_MASK: usize = 0x6fbb_89b8;
/// 运行时派生表节点偏移：+0x18 基名哈希（FUN_6f078cc0(基名)）。
pub const NODE_OFF_BASE_HASH: usize = 0x18;
/// +0x1c 派生工厂（record[2]，活通道=双胎唯一差异行）。
pub const NODE_OFF_DERIVED_FACTORY: usize = 0x1c;
/// +0x24=record[3]（活档恒 0）。
pub const NODE_OFF_RECORD3: usize = 0x24;
/// +0x20 死胎通道（仅 FUN_6f066ac0 写；活注册器恒不写）。
pub const NODE_OFF_DEAD_CHANNEL: usize = 0x20;
/// 重复告警串@0x6f9569d8（查重走运行时派生表）。
pub const WARN_DUPLICATE_HANDLER: &str = "Warning, handler for frame type \"%s\" already exists!";
/// 空表错串@0x6f9569b8（触发条件未逐句取证，仅锚串）。
pub const ERR_NO_HANDLERS: &str = "Error, no handlers provided!";

// ---- 事实③（派发体/位域门/装入偏移） ----
/// 派发体 `FUN_6f07a990`（四创建链共用）。
pub const DISPATCH: u32 = 0x6f07_a990;
/// 派发体四调用方：Frame 语句 0x117 链 / BASE 施加·子帧克隆（E-0053 事实⑥）/
/// 第二克隆链 / 施加族。
pub const DISPATCH_CALLERS: [u32; 4] = [0x6f07_c2b0, 0x6f06_e990, 0x6f07_1410, 0x6f07_0bb0];
/// 基型工厂按槽调用体 `FUN_6f078a00`（轮1/轮2 共用建 IFD）。
pub const SLOT_FACTORY_CALL: u32 = 0x6f07_8a00;
/// IFD+0x48 位域门：位 0x2（`TEST AL,0x2`→Glue 通道）。
pub const BIT_GLUE_CHANNEL: u32 = 0x2;
/// 位 0x8000000（`TEST EAX,0x8000000`→+0x12c 通道；位 0x2 未命中才走）。
pub const BIT_ALT_CHANNEL: u32 = 0x0800_0000;
/// 装入偏移：IFD+0x100（Glue 工厂=node+0x1c；运行时建帧工厂换装点）。
pub const IFD_OFF_GLUE_FACTORY: usize = 0x100;
/// IFD+0x12c（=node+0x20；活注册器恒不写→恒 0）。
pub const IFD_OFF_ALT_CHANNEL: usize = 0x12c;
/// +0x12c 通道装入值：node+0x20 死胎通道，活注册器恒不写→恒 0（字节级事实）。
pub const ALT_CHANNEL_VALUE: u32 = 0;
/// 后处理只读的创建体 +0x48 位域（逐型取值表未证=e0173.md 未决①）。
pub const IFD_OFF_TYPE_BITS: usize = 0x48;
/// 全 miss 错误串@0x6f957f74（E-0053 在档互证）。
pub const ERR_UNRECOGNIZED: &str = "(%s//%d) Error, unrecognized frametype \"%s\"!";
/// 「基名不在主表」错误串址（无引号变体；内容未转录，模型不可达——
/// 注册侧形态自校承载）。
pub const ERR_BASE_NOT_IN_MAIN_VA: u32 = 0x6f95_7fa4;

// ---- 事实⑤（类型 id 消费） ----
/// IFD+0x2c 类型 id（属性循环 puVar2[0xb] 读位；派生兜底=基型槽位；
/// 0x430 行面见 `crate::framedef::ATTR_ROW_SIZE`）。
pub const IFD_OFF_TYPE_ID: usize = 0x2c;

/// 类型名表（DAT_6fbb9094）一条：主表直注（FUN_6f07a930）或派生条目
/// （FUN_6f07f6a0——7 派生名也入表但**指向基型工厂**，事实②步2）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeNameEntry {
    /// 主表直注：名→自有静态工厂（槽序=注册序）。
    Main {
        name: String,
        index: usize,
        factory_va: u32,
    },
    /// 派生条目：名→基型工厂（node[7]；非派生工厂）。
    Derived {
        name: String,
        base_index: usize,
        base_factory_va: u32,
    },
}

/// 运行时派生表（TSHashTable 0x6fbb8994）节点模型（事实②步4/5 GetOrAdd 回填）。
///
/// node[0]/node+0x18 原为名字哈希（Ordinal_590 算法未证→以名字精确比对承载）；
/// node+0x20 死胎通道字段不设（活注册器恒不写）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantNode {
    /// node[0] 派生名哈希（以名承载）。
    pub name: String,
    /// node+0x18 基名哈希（FUN_6f078cc0(基名)；以名承载）。
    pub base: String,
    /// node+0x1c=record[2]=派生工厂（Glue/<类>.h，E-0108）。
    pub factory_va: u32,
    /// node+0x24=record[3]（活档恒 0；通道位语义见 e0173.md 对 E-0030 收口注记）。
    pub record3: u32,
}

/// 派发体 FUN_6f07a990 三轮结果模型（事实③）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantDispatch<'a> {
    /// 轮1 主表直接命中：静态工厂建 IFD（类型 id=主表槽位）。
    MainHit { index: usize, factory_va: u32 },
    /// 轮2 派生兜底：**基型**工厂建 IFD（类型 id=基型槽位，事实⑤——属性派发/
    /// INHERITS APPLY 全走基型谱系）；变体工厂在节点 +0x1c，经位域门
    /// [`install_channels`] 装入 IFD+0x100。
    DerivedFallback {
        base_index: usize,
        base_factory_va: u32,
        node: &'a VariantNode,
    },
    /// 轮3 全 miss（错误串 [`variant_targets::ERR_UNRECOGNIZED`]）。
    Unrecognized,
}

/// IFD 位域门装入结果（事实③轮2 后处理；偏移见 [`variant_targets`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelInstall {
    /// 位 0x2 命中：IFD+0x100 ← node+0x1c（派生 Glue 工厂）。
    pub glue_factory: Option<u32>,
    /// 位 0x8000000 命中（且位 0x2 未命中）：IFD+0x12c ← node+0x20（恒
    /// [`variant_targets::ALT_CHANNEL_VALUE`]=0）。
    pub alt_factory: Option<u32>,
}

/// 位域门规则（事实③轮2 后处理，`TEST AL,0x2` 在前、`TEST EAX,0x8000000`
/// 为「否则」分支）：位 0x2 命中→Glue 工厂装 IFD+0x100；否则位 0x8000000
/// 命中→node+0x20（活注册器恒不写→恒 0）装 IFD+0x12c；否则两通道皆不装。
///
/// `ifd_type_bits` = 创建体 +0x48 位域**只读**输入——逐型取值表未证
/// （e0173.md 未决①，E-0051 刀面），本函数只落规则不内置任何型的位值。
pub fn install_channels(ifd_type_bits: u32, node: &VariantNode) -> ChannelInstall {
    if ifd_type_bits & BIT_GLUE_CHANNEL != 0 {
        ChannelInstall {
            glue_factory: Some(node.factory_va),
            alt_factory: None,
        }
    } else if ifd_type_bits & BIT_ALT_CHANNEL != 0 {
        ChannelInstall {
            glue_factory: None,
            alt_factory: Some(ALT_CHANNEL_VALUE),
        }
    } else {
        ChannelInstall {
            glue_factory: None,
            alt_factory: None,
        }
    }
}

/// 变体注册错误（形态自校层；E-0030 `DerivedBaseUnknown` 先例同款——
/// 原版 FUN_6f078c70 基名解析失败面未证，真实档结构性不可达）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantError {
    /// 派生记录基名不在主表内（FUN_6f078c70 依赖面）。
    BaseNotInMain { base: String },
}

impl core::fmt::Display for VariantError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VariantError::BaseNotInMain { base } => {
                write!(f, "派生基名不在主表: {base}")
            }
        }
    }
}

/// 变体注册消费观察事件（boot/装载会话/查重全序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantEvent {
    /// FUN_6f07a930 主表 33 型注册（幂等；boot 注册器首调+每装载会话头各一次）。
    MainTableRegistered,
    /// 派生记录建入（类型名表+运行时派生表 GetOrAdd 双写）。
    VariantAdded { name: String, base: String },
    /// 重复注册告警（[`variant_targets::WARN_DUPLICATE_HANDLER`]；
    /// 现实路径 boot 一次不触发）。
    DuplicateHandlerWarned { name: String },
}

/// E-0173 GLUE 变体注册消费状态：boot 一次装载（事实①②④）后的类型名表 +
/// 运行时派生表模型，及派发体三轮查询（事实③⑤）。纯模型层——不建真帧
/// （IFD 构造带归 E-0051 刀面），不做 IFD+0x100 读取（E-0052 未决②）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantRegistry {
    /// 类型名表 DAT_6fbb9094 模型（33 主 + 7 派生 = 40，建入序）。
    type_names: Vec<TypeNameEntry>,
    /// 运行时派生表 0x6fbb8994 模型（boot 一次 7 节点，表序=静态表序）。
    derived: Vec<VariantNode>,
    /// FUN_6f07a930 调用计数（幂等；boot 首调 1 + 每装载会话头 +1）。
    main_reg_count: usize,
    /// 观察事件全序。
    log: Vec<VariantEvent>,
}

impl VariantRegistry {
    /// boot 期一次性装载（事实①④）：FUN_6f0280e0@0x6f028260 →
    /// FUN_6f066bb0(静态派生表, 7)。注册器体序（事实②）：首调
    /// FUN_6f07a930（主表 33 幂等注册）→ 逐派生记录
    /// {基型工厂解析 → 类型名表建节点 → 查重 → GetOrAdd → 节点回填}。
    /// 派生表 boot 一次；后续装载会话只 [`Self::reload_main`]（事实④）。
    pub fn boot(ft: &FrameTypes<'_>) -> Result<Self, VariantError> {
        let mut reg = Self {
            type_names: Vec::new(),
            derived: Vec::new(),
            main_reg_count: 0,
            log: Vec::new(),
        };
        // 注册器体首调 FUN_6f07a930：走静态主表 33 槽（表序=注册序），
        // 名→自有工厂入类型名表。
        for t in ft.types() {
            reg.type_names.push(TypeNameEntry::Main {
                name: t.name.to_string(),
                index: t.index,
                factory_va: t.factory_va,
            });
        }
        reg.main_reg_count += 1;
        reg.log.push(VariantEvent::MainTableRegistered);
        // 逐记录（0x10 步长 {派生名,基名,工厂,0}，表序=注册序）。
        for d in ft.derived() {
            reg.register_derived_record(d.name, d.base, d.factory_va, d.flags)?;
        }
        Ok(reg)
    }

    /// 装载会话头的主表幂等重建模型（事实④：FUN_6f066590 caller=FUN_6f090b70，
    /// 头调 FUN_6f07a930 先于逐文件 FUN_6f066980；幂等=重建结果与在档一致）。
    /// **派生表不重走**（事实④：只在 FUN_6f0280e0 一次）。
    pub fn reload_main(&mut self) {
        self.main_reg_count += 1;
        self.log.push(VariantEvent::MainTableRegistered);
    }

    /// 注册器逐记录处理模型（事实②步1-5）。
    ///
    /// 查重命中（运行时派生表同名）→ 告警且**不动既有节点**（告警后的处置
    /// 未证，模型取不动作；现实路径 boot 一次不触发）。基名不在主表→
    /// 形态自校拒绝（[`VariantError::BaseNotInMain`]）。
    pub fn register_derived_record(
        &mut self,
        name: &str,
        base: &str,
        factory_va: u32,
        record3: u32,
    ) -> Result<(), VariantError> {
        // 步1 FUN_6f078c70(基名)：主表 33 槽比对取基型工厂。
        let Some((base_index, base_factory_va)) = self.main_entry(base) else {
            return Err(VariantError::BaseNotInMain {
                base: base.to_string(),
            });
        };
        // 步3 查重走运行时派生表（node[0]==派生名）。
        if self.derived.iter().any(|n| n.name == name) {
            self.log.push(VariantEvent::DuplicateHandlerWarned {
                name: name.to_string(),
            });
            return Ok(());
        }
        // 步4/5 GetOrAdd + 节点回填（node+0x18=基名哈希、+0x1c=record[2]、
        // +0x24=record[3]）；步2 类型名表建节点（指向基型工厂）。
        self.derived.push(VariantNode {
            name: name.to_string(),
            base: base.to_string(),
            factory_va,
            record3,
        });
        self.type_names.push(TypeNameEntry::Derived {
            name: name.to_string(),
            base_index,
            base_factory_va,
        });
        self.log.push(VariantEvent::VariantAdded {
            name: name.to_string(),
            base: base.to_string(),
        });
        Ok(())
    }

    /// 派发体 FUN_6f07a990 纯模型（事实③三轮；ECX=查询名哈希→以名承载）。
    ///
    /// 轮1 主表直接命中 → 轮2 派生兜底（基型工厂建 IFD、类型 id=基型，
    /// 事实⑤）→ 轮3 全 miss=unrecognized。「基名不在主表」子分支
    /// （0x6f957fa4）结构性不可达：注册侧形态自校保证（E-0030 先例）。
    pub fn dispatch(&self, name: &str) -> VariantDispatch<'_> {
        // 轮1：主表 33 槽走查（静态名哈希比对 ∧ 运行时在档）→
        // FUN_6f078a00(idx) 按槽调静态工厂建 IFD。
        if let Some((index, factory_va)) = self.main_entry(name) {
            return VariantDispatch::MainHit { index, factory_va };
        }
        // 轮2：运行时派生表桶走查 node[0]==查询 → 基名（node+0x18）二轮主表
        // 走查 → FUN_6f078a00(基型 idx)：基型工厂建 IFD，类型 id=基型。
        if let Some(node) = self.derived.iter().find(|n| n.name == name) {
            let (base_index, base_factory_va) = self
                .main_entry(&node.base)
                .expect("基名必落主表（注册侧形态自校保证）");
            return VariantDispatch::DerivedFallback {
                base_index,
                base_factory_va,
                node,
            };
        }
        // 轮3：全 miss（0x6f957f74 串）。
        VariantDispatch::Unrecognized
    }

    /// 类型名表（33 主 + 7 派生 = 40，建入序）。
    pub fn type_names(&self) -> &[TypeNameEntry] {
        &self.type_names
    }

    /// 运行时派生表节点（boot 一次 7 条，表序=静态表序）。
    pub fn derived(&self) -> &[VariantNode] {
        &self.derived
    }

    /// 派生名查节点（运行时派生表纯查；未命中 `None`）。
    pub fn find_derived(&self, name: &str) -> Option<&VariantNode> {
        self.derived.iter().find(|n| n.name == name)
    }

    /// FUN_6f07a930 调用计数（幂等观测面）。
    pub fn main_reg_count(&self) -> usize {
        self.main_reg_count
    }

    /// 观察事件全序。
    pub fn log(&self) -> &[VariantEvent] {
        &self.log
    }

    /// 主表条目查（名→（槽位, 静态工厂））；轮1/轮2 二轮走查共用。
    fn main_entry(&self, name: &str) -> Option<(usize, u32)> {
        self.type_names.iter().find_map(|e| match e {
            TypeNameEntry::Main {
                name: n,
                index,
                factory_va,
            } if n == name => Some((*index, *factory_va)),
            _ => None,
        })
    }
}

// ─────────────────────────
// E-0225 FDF 工厂机制面（纯消费追加段）
// ─────────────────────────
//
// 证据：docs/evidence/e0225.md（七面定谳）；raw=evidence/raw/out-20261113052*-
// e0225{a,b,c,d}-*.json 四 job 23 调用；摘要=evidence/summaries/e0225-factory-face.txt
// （自足）；探针=parsers/probe_e0225_factory_face.py v1.1（双跑同 sha256，断言全
// PASS）。目标 Game.dll sha256 e04d1716…7b09d0c3a。本段只落静态机制模型
// （活档锚+纯查询函数+守卫状态机），不实现任何运行时行为——IFD/def 建树、
// 装配递归、槽55 初始化归后续刀面，不在本段宣称。
//
// 事实①（工厂被调语义）：33 注册工厂+默认厂 0x6f073bc0 全 .text E8 rel32 扫描
//   零直调；每厂全库恰 1 处 dword 数据引用=主表 0x6f956ee8 本身槽位；唯一被调
//   通道=FUN_6f078a00 按槽读 PTR_FUN_6f956eec[idx*2] 间接调用（通道模型在
//   frametype.rs 追加段）。构造体=FRAMEHASHNODE 家族链式构造（vtable 逐级换装）；
//   直调计数锚：BASE 构造 0x6f06f570 恰 5 / FRAME 0x6f06f750 恰 8 / SIMPLEFRAME
//   0x6f06fbf0 恰 5 / CONTROL·BUTTON 共用 0x6f07fe00 恰 15——全落工厂带与父构造链内。
// 事实②（IFD→包装桥接）：FRAME 构造 `in_ECX[0x40]=0`＝def+0x100 清零
//   （COMPLEXFRAMEHASHNODE 0x104 恰含 +0x100；BASE 0x50 不含——位 0x2 门=字段
//   存在性守卫）。装入通道：a) GLUE 变体换装（E-0173 [`install_channels`]）；
//   b) 空槽惰性 FUN_6f090750→FUN_6f090e30（raw 体在库）：具名模板 FUN_6f092050
//   命中→*out=节点+0x1c、返节点+0x18；未中→`*(&DAT_6fb66230+id*4)`。读方唯一
//   FUN_6f090750，callers 恰四：SetScreen 门 0x6f0909c0（E-0059）/MENU 装配
//   FUN_6f094510（def+0x12c/+0x130 两子件通道，建成后 FUN_6f0ac110/0ac160）/批量
//   走查 FUN_6f0957b0（+0x44 子链 def+0x48&2 门；caller=FRAME 装配 0x6f092a90）/
//   同带走查 FUN_6f095cb0。建成后 FUN_6f095a50 装配走查（0x6f95a4a0[obj+0x2c]
//   分发）→槽55(+0xdc) FDF 初始化，失败槽54(+0xd8)(1) 卸载。E-0052 未决②
//   （桥接链）就此收口。
// 事实③（+0x48 位掩码初始化）：规则=每构造先调父构造（param_1 同槽位 id 透传）
//   再 `def+0x48(=in_ECX[0x12]) |= 字面量`；BASE 构造 0x6f06f570 存
//   +0x2c(=in_ECX[0xb])=param_1 且 |=1。33 型全表见 [`TYPE_CTOR_ROWS`]（raw 伪码
//   字面逐行溯源）。结构性发现：SIMPLE 族根=BASE 不经 FRAME（位 1 恒缺、位
//   0x8000000=SIMPLEFRAME 谱系）；BACKDROP 派自 MODEL；SCROLLBAR 派自 SLIDER；
//   LISTBOXITEM 派自 TEXT；TEXTBUTTON 额外置 BUTTON 位(8)；BUTTON 与 CONTROL
//   共用构造无 own 位（写入字面 4=CONTROL 位）。E-0027 相容检查
//   `(目标+0x48)&(1<<((目标+0x2c)&0x1f))` 两字段同源闭合（[`compat_gate`]）。
//   E-0173 未决①（位 0x2/0x8000000 逐型取值表）就此全表闭合：位 0x2=FRAME 谱系
//   （含 +0x100 字段的型），位 0x8000000=SIMPLE 谱系（+0x12c 通道型）。
// 事实④（按型默认包装表）：DAT_6fb66230 39 槽（[`WRAPPER_TABLE_VALUES`]）——
//   [0]/[2]/[38]=0＝BASE/CONTROL/SIMPLEMESSAGEFRAME 真无默认包装；[27..32]=0×6=
//   注册槽 id 空间与运行时 id 空间的洞（SIMPLE 族经运行时 id 33..38 命中 [33..37]
//   五值——表几何强推断，写入点未定位=e0225 未决③）；其余 30 槽有值。E-0052
//   未决③「无包装 8 型」修正为 3 型（勘误候选按档注记，不改原档结论文字）。
// 事实⑤（兜底表填充方）：0x6fbb9050=TSHashTable<FRAMETYPETAGS,HASHKEY_NONE> 空表
//   （构造 FUN_6f077a90 raw 体：桶 in_ECX[7]=0、掩码 in_ECX[9]=0xffffffff），全库
//   xrefs 恰五址（CRT 桩×2/析构带×2/EH×1）零业务引用；读侧 FUN_6f0785b0 含
//   `MOV EAX,[0x6fbb9074]; CMP EAX,-1; JZ` 短路序（本段测试活字节钉死）——掩码恒
//   -1 ⇒ 兜底分支静态永不命中。E-0066 未决①定案（无静态填充方，预留 API 面）。
// 事实⑥（数组 2/3/4 语义）：FUN_6f078700=重复属性守卫（[`AttrRowCopy`]）——
//   this=FUN_6f07c2b0 第 4 参 0x101 dword 行栈副本（0x6f078678 `MOV ECX,[EBP+0x14]`
//   指令级，E-0085 未决③闭合）。副本布局：[0]=count/[1..0x40]=token/[0x41..0x80]
//   =valC（数组2）/[0x81..0xc0]=valB（数组3）/[0xc1..0x100]=seen（数组4）。定案：
//   valB（行+0x208、条目+0xc）=块内可重复旗标；数组4（行+0x308 建表器恒 0 写入）
//   =运行时已出现位图；valC（数组2）无消费方恒 0=死列。命中重复且 valB=0 →
//   返 0 → FUN_6f07fa10 duplicate 错误面（E-0085 在档）。
// 事实⑦（bit==32 别名）：SIMPLEMESSAGEFRAME（槽 32）构造无 own 位可置（链仅
//   BASE|SIMPLEFRAME）；建表器过滤 `test mask,1<<(bit&31)` 使 bit==32 → 1<<0，而
//   全体构造链根 BASE 恒置位 0 ⇒ 六条 bit==32 静态条目（token 0x1a5/0x16b/0x1d9/
//   0x173/0x174/0x170）=全类型通用属性（SIMPLEMESSAGEFRAME 经同一别名命中自身）。
//   位 3（TEXTBUTTON |=8）/位 26（SIMPLETOP |=0x4000000）均可达。
//
// **勘误候选注记（按档，不改他档结论文字）**——本刀消费面直接涉及三条，以
//   常量+测试断言承载，归属窗复核后落原档：
//   ①E-0052 未决③/摘要二「无包装 8 型」→ **3 型**（BASE/CONTROL/SIMPLEMESSAGEFRAME；
//     带内包装族 29 体=25+4 缺口行两跳板两直体）——事实④；
//   ②E-0069 未决②「valB 疑块内语句位」→ **块内可重复旗标**——事实⑥；
//   ③E-0066 未决③/E-0069 事实④/E-0073「缺 3/26=守卫尾派发槽」→ **读法作废**
//     （位 3/26 可达，缺项=设计/语料缺席）——事实⑦。
//   另三条以锚承载：E-0188 装配表两段=同一索引空间续段（[27..32] 恒空、六值在
//   +0x84，xrefs 0x6f95a524 空）；E-0075 vftable 实锚=TSHashTable<FRAMETYPETAGS,
//   HASHKEY_NONE>；E-0085 栈副本消费方=FUN_6f078700。
// **新发现注记（本窗消费中发现，归归属窗复核）**：e0225 摘要 33 型掩码全表的
//   六行十六进制转写与 raw 伪码 OR 字面合成值不符——BACKDROP（槽 7）摘要 0x83
//   漏链上 MODEL 位 0x80000（raw：父构造=MODEL ctor |=0x80000 → 合成 0x80083，
//   摘要自身链记号 [MO,F,B] 已含 MO 却未计入）；SIMPLE 族五行（槽 27/28/29/30/
//   31）摘要 0x80000001/0x90000001/0xA0000001/0xE0000001/0x18000001 vs raw 合成
//   0x08000001/0x18000001/0x28000001/0x68000001/0x88000001，且摘要值与同档事实⑦
//   「SIMPLESTATUSBAR 已占 1<<31」自相矛盾——本段以 raw 字面为准（事实可追溯
//   原始输入）；摘要「MENU 装配=装配表[21]」与探针/活档 0 基槽读（0x6f094510
//   落槽 20、FRAME 装配 0x6f092a90 落槽 1 同口径）不符——按活档取槽 20。
//
// **未决沿留（不实现，不猜回退）**：①FUN_6f078a00 间接调用的寄存器实参形态
//   （ECX=ESI 来源）沿 E-0173；②DAT_6fb66230[16]/[17] 与注册槽 16/17（LISTBOX/
//   STATUSBAR）交叉=与 E-0052 行序倒挂同象，语义未证（表字节为准）；③SIMPLE 族
//   运行时 id 33..38 写入点未定位（[`runtime_id_of_registration`]=表几何强推断）；
//   ④SIMPLEMESSAGEFRAME 运行时创建路径未闭（表槽 0+CSimpleMessageFrame.cpp 单元
//   方法〔FUN_6f0c1e10/FUN_6f0c2070/FUN_6f0c2e80×2，+0x12c 守卫形〕非分配包装）；
//   ⑤FRAMETYPETAGS 预留面外部注册不可静态证；⑥valC 死列如出现非零使用再启；
//   ⑦BUTTON 行自槽位相容门=假（掩码 0x17 缺 own 位 3——E-0027 公式逐行事实），
//   以 BUTTON 型 def 为 INHERITS 目标的原版后果（conflicting types 面上语料分布）
//   不在本刀静态范围，沿留。
