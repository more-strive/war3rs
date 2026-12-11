//! CFrame 槽14 事件派发机械·树走查触发调度链/注册池/层队列/出入队/激活去激活/调度器
//! （E-0333 HUD-EV7 G1/HUD-EV8 H1/H2；2026-12-11 自 `frame_slot14.rs` 外移；
//! `SIMPLE_FRAME_SLOT26_VTS` 单表整段随迁不拆）。

// ─────────────────────────
// 树走查触发链语境（H2＝HUD-EV8 ②定谳承载；e0333i 摘要 §2 站钉）
// ─────────────────────────

/// 触发槽体 FUN_6f0ba100（52 条；序言 `56 8b f1`＝push esi;mov esi,ecx 形
/// ——55 8b ec 回扫盲区；零 E8＋.rdata dword 引用 52 站＝52 张虚表共享的
/// vt 派发槽体）。
pub const TRIGGER_SLOT_BODY_VA: u32 = 0x6f0b_a100;
/// 触发槽体序言字节／条数／共享虚表数。
pub const TRIGGER_SLOT_PROLOGUE: [u8; 3] = [0x56, 0x8b, 0xf1];
pub const TRIGGER_SLOT_INSTR: usize = 52;
pub const TRIGGER_SLOT_SHARED_VTS: usize = 52;
/// 触发槽体门：〔+0x90〕旗门站（cmp [esi+0x90],0）／〔+0x94〕门槽。
pub const TRIGGER_SLOT_GATE90_SITE: u32 = 0x6f0b_a104;
pub const TRIGGER_SLOT_GATE90_OFF: usize = 0x90;
pub const TRIGGER_SLOT_GATE94_OFF: usize = 0x94;
/// 4 位层循环掩码槽〔esi+0x8c〕站（rol edi 逐位）。
pub const TRIGGER_SLOT_LAYERS_OFF: usize = 0x8c;
pub const TRIGGER_SLOT_LAYERS_SITE: u32 = 0x6f0b_a132;
/// 层循环体站（call 0x6f0b8580；实参 ecx=〔esi+0x68〕, esi, bit, −1）与体。
pub const TRIGGER_SLOT_LAYER_CALL_SITE: u32 = 0x6f0b_a141;
pub const TRIGGER_SLOT_LAYER_BODY_VA: u32 = 0x6f0b_8580;
/// 登记体（[`TREE_WALK_HOST_VA`]＝FUN_6f0b8470）唯一调用站（∈触发槽体；
/// 实参 ecx=〔parent+0x68〕子对象管理器, parent, 〔parent+0x84〕）。
pub const REGISTRY_BODY_CALL_SITE: u32 = 0x6f0b_a158;
/// 触发槽体尾槽站（call [eax+0x2c]＝vt slot11）。
pub const TRIGGER_SLOT_TAIL_SITE: u32 = 0x6f0b_a161;
pub const TRIGGER_SLOT_TAIL_VT_OFF: usize = 0x2c;
/// 0x6f0ba0f0 thunk：〔ecx+0x90〕=1（站 0x6f0ba0f0）→尾跳 [eax+0x68]＝
/// slot26（站 0x6f0ba0fc）。**K21 翻面**（e0333k S3.43）＝实测 **15 字节**
/// （[`SET_GATE90_THUNK_BYTES`]）＋1 字节 CC 填充——EV8②「13 字节」读法
/// 修正（勘误已由 EV10 定谳，本档随窗翻面）。
pub const SET_GATE90_THUNK_VA: u32 = 0x6f0b_a0f0;
pub const SET_GATE90_THUNK_TAIL_SITE: u32 = 0x6f0b_a0fc;
pub const SET_GATE90_SLOT26_VT_OFF: usize = 0x68;
/// thunk 全 15 字节（S3.43 字节钉 `c78190000000010000008b01ff6068`）＋
/// 尾随 1 CC（体长勘误 K21 已定谳）。
pub const SET_GATE90_THUNK_BYTES: [u8; 15] = [
    0xc7, 0x81, 0x90, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8b, 0x01, 0xff, 0x60, 0x68,
];
/// 登记体门〔ebx+0x94〕≠0→FUN_6f0b8980（站 0x6f0b847e）与支体。
pub const REGISTRY_GATE94_SITE: u32 = 0x6f0b_847e;
pub const REGISTRY_BRANCH_BODY_VA: u32 = 0x6f0b_8980;
/// 登记体池节点链头插（池 0x6f04d150 tag −2、模板 0x6fb7cd20；节点域
/// [this+0x18c+12·idx]、idx=〔parent+0x84〕；站 0x6f0b84a4）。
pub const REGISTRY_POOL_VA: u32 = 0x6f04_d150;
pub const REGISTRY_POOL_TEMPLATE_VA: u32 = 0x6fb7_cd20;
pub const REGISTRY_POOL_NODE_OFF: usize = 0x18c;
pub const REGISTRY_POOL_IDX_OFF: usize = 0x84;
pub const REGISTRY_POOL_LEA_SITE: u32 = 0x6f0b_84a4;
/// parent 失效旗五连基（[parent+0x204+20·idx..+0x214]=1）站。
pub const REGISTRY_INVALIDATE_BASE: usize = 0x204;
pub const REGISTRY_INVALIDATE_SITE: u32 = 0x6f0b_8525;
/// 树走查门〔parent+0x168〕≠0（站 0x6f0b855c）／FUN_6f0b7fd0 实参装配站
/// （lea ecx,[esi+0x8d4]＝事件区、edx=parent；站 0x6f0b8565）。
pub const WALK_GATE_SITE: u32 = 0x6f0b_855c;
pub const WALK_ARG_SITE: u32 = 0x6f0b_8565;
/// 触发域定谳注记（EV8 ②）。
pub const TRIGGER_DOMAIN_NOTE: &str =
    "树走查触发域＝帧更新槽（FUN_6f0ba100 vt 派发槽体、52 类共享）而非事件泵 FUN_6f09b490";

// ─────────────────────────
// I1 层队列登记模型（HUD-EV9 ②；e0333j 摘要 §6 站钉）
// ─────────────────────────

/// 层队列登记体（40 条 `ret 0xc`；源串 [`LAYER_QUEUE_SOURCE_VA`]；
/// ＝[`TRIGGER_SLOT_LAYER_BODY_VA`] 同体，站 0x6f0ba141 调用）。
///
/// 签名 `(ecx=parent_top, frame=[ebp+8], layer=[ebp+0xc],
/// sub_layer=[ebp+0x10])`：定位层槽 `slot = ecx + 0x874 + layer*24`
/// （站 [`LAYER_SLOT_SITE`]）→ `sub_layer==-1` 时取 `[frame+0x84]` →
/// 记旧计数 `esi=[slot+0x10]` → Storm!401 分配 8B 节点 `{frame,
/// sub_layer}` 经 [`LAYER_ENQUEUE_VA`] 入队 → 原空（`esi==0`）调
/// [`LAYER_ACTIVATE_VA`](`layer`) 激活该层。
pub const LAYER_QUEUE_BODY_VA: u32 = 0x6f0b_8580;
pub const LAYER_QUEUE_INSTR: usize = 40;
pub const LAYER_QUEUE_RET_BYTES: u32 = 0xc;
/// 分配源串（`CSimpleTop.cpp`；摘要 S6.2 像内读数）。
pub const LAYER_QUEUE_SOURCE_VA: u32 = 0x6f95_c874;
/// 层槽基址偏移（`[top+0x874+layer*24]`）／步距／定位站。
pub const LAYER_SLOT_BASE_OFF: usize = 0x874;
pub const LAYER_SLOT_STRIDE: usize = 24;
pub const LAYER_SLOT_SITE: u32 = 0x6f0b_8596;
/// 层槽内旧计数槽 `[slot+0x10]`。
pub const LAYER_SLOT_COUNT_OFF: usize = 0x10;
/// `sub_layer==-1` ⇒ 转托读数槽 `[frame+0x84]`。
pub const SUB_LAYER_DEFAULT_OFF: usize = 0x84;
/// 入队体（节点链入队）与调用站。
pub const LAYER_ENQUEUE_VA: u32 = 0x6f0b_7670;
pub const LAYER_ENQUEUE_SITE: u32 = 0x6f0b_85cf;
/// 原空激活体（激活该层）与调用站。
pub const LAYER_ACTIVATE_VA: u32 = 0x6f0b_74c0;
pub const LAYER_ACTIVATE_SITE: u32 = 0x6f0b_85dc;
/// 队列节点字节数（Storm!401 分配 8B＝`{frame, sub_layer}`）。
pub const LAYER_NODE_BYTES: usize = 8;

/// 层队列登记结果（[`layer_register`] 产物；站序登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerRegistration {
    /// 层槽偏移（`0x874 + layer*24`）。
    pub slot_offset: usize,
    /// 层槽地址（`top_base + slot_offset`＝引擎 `slot = ecx + 0x874 +
    /// layer*24` 算式产物）。
    pub slot_va: u32,
    /// 入队节点 `{frame, sub_layer}`（8B；`sub_layer==-1` 已转托
    /// `[frame+0x84]` 读数）。
    pub node: (u32, i32),
    /// 原空激活（旧计数 `esi==0` ⇒ [`LAYER_ACTIVATE_VA`](`layer`)）。
    pub layer_activated: bool,
}

/// 层队列登记模型（[`LAYER_QUEUE_BODY_VA`] 逐式；`top_base`＝parent_top
/// 接收者基址、`frame`＝[ebp+8]、`layer`＝[ebp+0xc]、`sub_layer_in`＝
/// [ebp+0x10] 实参读数、`frame_sub_layer_cell`＝`[frame+0x84]` 读数（
/// `sub_layer_in==-1` 时消费——显式输入）、`slot_old_count`＝`[slot+0x10]`
/// 旧计数（显式输入——节点链状态域））。
pub fn layer_register(
    top_base: u32,
    frame: u32,
    layer: u32,
    sub_layer_in: i32,
    frame_sub_layer_cell: u32,
    slot_old_count: u32,
) -> LayerRegistration {
    let sub_layer = if sub_layer_in == -1 {
        frame_sub_layer_cell as i32
    } else {
        sub_layer_in
    };
    LayerRegistration {
        slot_offset: LAYER_SLOT_BASE_OFF + layer as usize * LAYER_SLOT_STRIDE,
        slot_va: top_base + (LAYER_SLOT_BASE_OFF + layer as usize * LAYER_SLOT_STRIDE) as u32,
        node: (frame, sub_layer),
        layer_activated: slot_old_count == 0,
    }
}

// ─────────────────────────
// I1 CSimpleFrame 52 类 slot26 统一登记面（HUD-EV9 ②；e0333j 摘要 §5）
// ─────────────────────────

/// slot26 统一登记面条目（`(slot_va, vt, rtti)`；摘要 §5 清单逐项）。
///
/// 52/52 全 RTTI 命名（`CSimpleFrame` 体系：Simple 族／InfoPanel 族／
/// CommandBar／ResourceBar 等）且统一位于 `slot26`（`+0x68`）＝
/// [`TRIGGER_SLOT_SHARED_VTS`] 共享槽体 [`TRIGGER_SLOT_BODY_VA`] 的派发
/// 面；邻体 [`SET_GATE90_THUNK_VA`]（`[ecx+0x90]=1`→尾跳 slot26）自跳
/// slot26 严丝合缝。
pub const SIMPLE_FRAME_SLOT26_VTS: [(u32, u32, &str); 52] = [
    (0x6f95c90c, 0x6f95c8a4, ".?AVCSimpleFrame@@"),
    (0x6f95c990, 0x6f95c928, ".?AVCSimpleGrid@@"),
    (0x6f95ca0c, 0x6f95c9a4, ".?AVCSimpleButton@@"),
    (0x6f95ca98, 0x6f95ca30, ".?AVCSimpleCheckbox@@"),
    (0x6f95cb24, 0x6f95cabc, ".?AVCSimpleStatusBar@@"),
    (0x6f95cfa0, 0x6f95cf38, ".?AVCSimpleMessageFrame@@"),
    (0x6f9899a4, 0x6f98993c, ".?AVCSimpleFadeTimer@@"),
    (0x6f98b14c, 0x6f98b0e4, ".?AVCProgressIndicator@@"),
    (0x6f98efcc, 0x6f98ef64, ".?AVCUpperButtonBar@@"),
    (0x6f98f1b0, 0x6f98f148, ".?AVCBuffIndicator@@"),
    (0x6f98f250, 0x6f98f1e8, ".?AVCBuffBar@@"),
    (0x6f98f34c, 0x6f98f2e4, ".?AVCToolTipWar3@@"),
    (0x6f98f3cc, 0x6f98f364, ".?AVCUberToolTipWar3@@"),
    (0x6f98f4a0, 0x6f98f438, ".?AVCBuildTimeIndicator@@"),
    (0x6f98f594, 0x6f98f52c, ".?AVCStatBar@@"),
    (0x6f98f618, 0x6f98f5b0, ".?AVCShrinkingButton@@"),
    (0x6f98f690, 0x6f98f628, ".?AVCTrainableButton@@"),
    (0x6f98f710, 0x6f98f6a8, ".?AVCCommandButton@@"),
    (0x6f98f788, 0x6f98f720, ".?AVCCargoButton@@"),
    (0x6f98f7f8, 0x6f98f790, ".?AVCCargoGrid@@"),
    (0x6f990098, 0x6f990030, ".?AVCCommandBar@@"),
    (0x6f990eac, 0x6f990e44, ".?AVCHeroBarButton@@"),
    (0x6f990f40, 0x6f990ed8, ".?AVCHeroBar@@"),
    (0x6f991078, 0x6f991010, ".?AVCHeroLevelBar@@"),
    (0x6f991158, 0x6f9910f0, ".?AVCInfoPanel@@"),
    (0x6f9911d4, 0x6f99116c, ".?AVCInfoPanelBuildingDetail@@"),
    (0x6f991254, 0x6f9911ec, ".?AVCIconCover@@"),
    (0x6f9912c4, 0x6f99125c, ".?AVCInfoPanelIcon@@"),
    (0x6f991334, 0x6f9912cc, ".?AVCInfoPanelIconDamage@@"),
    (0x6f9913a8, 0x6f991340, ".?AVCInfoPanelIconArmor@@"),
    (0x6f99141c, 0x6f9913b4, ".?AVCInfoPanelIconRank@@"),
    (0x6f991490, 0x6f991428, ".?AVCInfoPanelIconFood@@"),
    (0x6f991504, 0x6f99149c, ".?AVCInfoPanelIconGold@@"),
    (0x6f991578, 0x6f991510, ".?AVCInfoPanelIconHero@@"),
    (0x6f9915ec, 0x6f991584, ".?AVCInfoPanelIconAlly@@"),
    (0x6f991660, 0x6f9915f8, ".?AVCInfoPanelUnitDetail@@"),
    (0x6f9916e0, 0x6f991678, ".?AVCInfoPanelCargoDetail@@"),
    (0x6f991760, 0x6f9916f8, ".?AVCInfoPanelItemDetail@@"),
    (0x6f9917e0, 0x6f991778, ".?AVCInfoPanelDestructableDetail@@"),
    (0x6f991860, 0x6f9917f8, ".?AVCInfoPanelGroupButton@@"),
    (0x6f9918d0, 0x6f991868, ".?AVCInfoPanelGroup@@"),
    (0x6f991968, 0x6f991900, ".?AVCInventoryBar@@"),
    (0x6f9919e4, 0x6f99197c, ".?AVCInfoBar@@"),
    (0x6f992cc8, 0x6f992c60, ".?AVCPeonBar@@"),
    (0x6f992dd0, 0x6f992d68, ".?AVCSimpleConsole@@"),
    (0x6f992fd0, 0x6f992f68, ".?AVCOccupGrid@@"),
    (0x6f993040, 0x6f992fd8, ".?AVCOccupUI@@"),
    (0x6f993b24, 0x6f993abc, ".?AVCReplayButton@@"),
    (0x6f993b9c, 0x6f993b34, ".?AVCReplayPanel@@"),
    (0x6f993e30, 0x6f993dc8, ".?AVCResourceCover@@"),
    (0x6f993ebc, 0x6f993e54, ".?AVCResourceBar@@"),
    (0x6f994a08, 0x6f9949a0, ".?AVCUnitTip@@"),
];

/// slot26 虚槽偏移（52 表统一；＝[`SET_GATE90_SLOT26_VT_OFF`] 同槽）。
pub const SLOT26_VT_OFF: usize = SET_GATE90_SLOT26_VT_OFF;

// ─────────────────────────
// EV10 §A 层队列容器（C-EV10-1；e0333k 摘要 §1＋emu E1）
// ─────────────────────────

/// CSimpleTop ctor（86 条 ret 0xc，sha16 `5d2672b2c49b4f25`；尾站四层槽 eh
/// 向量构造）。
pub const CSIMPLE_TOP_CTOR_VA: u32 = 0x6f0b_6a00;
/// CSimpleTop dtor（双虚表写站 0x6f95c768/0x6f95c850 皆 `.?AVCSimpleTop@@`＋
/// eh 析构迭代器 FUN_6f771b16）。
pub const CSIMPLE_TOP_DTOR_VA: u32 = 0x6f0b_6d30;
/// 层槽 ctor（8 条：六 dword 清零＋返 this＝六域布局机械源）。
pub const LAYER_SLOT_CTOR_VA: u32 = 0x6f0b_6900;
/// 层槽 dtor（15 条；数据指针经 Storm!403 释放，池名 [`LAYER_POOL_NAME_VA`]）。
pub const LAYER_SLOT_DTOR_VA: u32 = 0x6f0b_6ba0;
/// eh 向量构造迭代器（站 0x6f0b6b1a；实参 dtor=[`LAYER_SLOT_DTOR_VA`]／
/// ctor=[`LAYER_SLOT_CTOR_VA`]／count=4／size=0x18／first=top+0x874）。
pub const EH_VECTOR_CTOR_ITER_VA: u32 = 0x6f77_1ab4;
/// eh 向量析构迭代器（dtor 对偶）。
pub const EH_VECTOR_DTOR_ITER_VA: u32 = 0x6f77_1b16;
/// 全局当前 top 槽（ctor 站 0x6f0b6b1f 写 `[0x6fbba0d0]=this`）。
pub const GLOBAL_TOP_SLOT_VA: u32 = 0x6fbb_a0d0;
/// ctor 清捕获帧站（0x6f0b6b2b `[top+0x16c]=0`；捕获帧槽＝[`HIT_FRAME_OFF`]
/// 同槽 0x16c）。
pub const TOP_CTOR_CLEAR_CAPTURED_SITE: u32 = 0x6f0b_6b2b;
/// ctor 清拖拽帧站（0x6f0b6b37 `[top+0x170]=0`）。
pub const TOP_CTOR_CLEAR_DRAG_SITE: u32 = 0x6f0b_6b37;
/// ctor 置层 4 汇总旗站（0x6f0b6b48 `[top+0x870]=1`）。
pub const TOP_CTOR_SET_SUMMARY_SITE: u32 = 0x6f0b_6b48;
/// 拖拽帧槽 `[top+0x170]`。
pub const DRAG_FRAME_OFF: usize = 0x170;
/// 层 4 汇总旗槽 `[top+0x870]`。
pub const SUMMARY_FLAG_OFF: usize = 0x870;
/// 层数组池名（0x6fb7d550=`.PAVFRAMEPRIORITY@@`；邻域 0x6fb7cd20=
/// SIMPLEFRAMENODE／0x6fb7d530=RENDERBATCHENTRY）。
pub const LAYER_POOL_NAME_VA: u32 = 0x6fb7_d550;

/// 层槽 24B 六域布局（`域名 → 槽内偏移`；S1.14 槽 ctor 六 dword 清零）。
pub const LAYER_SLOT_DOMAINS: [(&str, usize); 6] = [
    ("块容量", 0x00),
    ("提交", 0x04),
    ("数据指针", 0x08),
    ("粒度", 0x0c),
    ("计数", 0x10),
    ("预留", 0x14),
];
/// 层槽字节数（ctor 实参 size=0x18；层步＝[`LAYER_SLOT_STRIDE`] 同值）。
pub const LAYER_SLOT_BYTES: usize = 24;

/// 粒度缺省体（21 条，sha16 `c952debb0f6edf11`；S1.44）。
pub const LAYER_GRANULARITY_BODY_VA: u32 = 0x6f0b_70e0;
/// 粒度封顶值（n≥0x40 → 0x40 并写回槽粒度域）。
pub const LAYER_GRANULARITY_CAP: u32 = 0x40;
/// 扩容预留步（站 0x6f0b768a `add edi,8`）。
pub const RESERVE_EXPAND_STEP: u32 = 8;
/// 缩容步（[`LAYER_REMOVE_BODY_VA`] 内 −8＝对称扩容；S3.35）。
pub const RESERVE_SHRINK_STEP: u32 = 8;
/// 重分配体（52 条，sha16 `9499ce47374c156f`；Storm!405 重分配→失败兜底
/// 401＋拷贝＋403；站 0x6f0b76bd）。
pub const LAYER_REALLOC_BODY_VA: u32 = 0x6f0b_8280;
/// 入队排序键读站（0x6f0b767c `mov ebx,[ebx+4]`＝节点 +4 优先级）。
pub const ENQUEUE_KEY_SITE: u32 = 0x6f0b_767c;
/// 入队有序比较站（0x6f0b76d6 `cmp ebx,[eax+4]`）。
pub const ENQUEUE_CMP_SITE: u32 = 0x6f0b_76d6;
/// 严格大于定位站（0x6f0b76d9 `ja`＝无序比较：新键>现存键即定位其前、
/// 相等不定位＝登记序稳定——层内**降序**；emu E1.2 40 序列 1751 步定谳，
/// 手推「升序」被推翻）。
pub const ENQUEUE_JA_SITE: u32 = 0x6f0b_76d9;

/// 向下取 2 的幂（[`LAYER_GRANULARITY_BODY_VA`] 否则臂；最小 1）。
/// n==0 → 0（emu E1.1 80 点未覆盖边＝显式，不产值）。
pub fn granularity_floor_pow2(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    1 << (31 - n.leading_zeros())
}

/// 块容量圆整（`roundup(reserve, gran)`）。
pub fn round_up(value: u32, gran: u32) -> u32 {
    if gran == 0 {
        return value;
    }
    value.div_ceil(gran) * gran
}

/// 有状态层槽（六域镜像；`data`＝数据指针域宿主侧镜像，8B 节点
/// `{+0 frame, +4 优先级}` 存储序＝遍历序）。
///
/// 界内细化沿留显式：`committed` 域在粒度非 8 整除预留带与缩容抖动窗的
/// 更新边＝emu E1 未钉（E1.3 末态钉 (72,72,新块,8,66,72) 恒成立）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerSlotState {
    /// +0 块容量。
    pub block_capacity: u32,
    /// +4 提交（当前已分配元素数）。
    pub committed: u32,
    /// +0xc 粒度（域零 ⇒ 缺省体可调并写回）。
    pub granularity: u32,
    /// +0x10 计数。
    pub count: u32,
    /// +0x14 预留。
    pub reserved: u32,
    /// +8 数据指针域宿主镜像（节点存储序）。
    pub data: Vec<(u32, i32)>,
    /// 重分配事件计数（[`LAYER_REALLOC_BODY_VA`] 换数据块次数）。
    pub reallocs: usize,
}

impl LayerSlotState {
    /// 入队（[`LAYER_ENQUEUE_VA`] 逐式）：`count==committed` 时扩容带
    /// （预留 +8 → 粒度域零则缺省体算并写回 → 块容量 roundup → 越块容量
    /// 才重分配＝E1.3 64→72 越块容量 64→圆整 72 恰一次换块）→ 无序降序
    /// 稳定插入（比较按 32 位无序 `ja`＝[`ENQUEUE_JA_SITE`]，节点键＝
    /// 登记体已解析值）→ 计数自增。
    pub fn enqueue(&mut self, frame: u32, priority: i32) {
        if self.count == self.committed {
            self.reserved += RESERVE_EXPAND_STEP;
            if self.granularity == 0 {
                self.granularity = granularity_default(self.reserved);
            }
            let needed = round_up(self.reserved, self.granularity);
            if needed > self.block_capacity {
                self.block_capacity = needed;
                self.reallocs += 1; // FUN_6f0b8280 换数据块
            }
            self.committed = needed.min(self.block_capacity);
        }
        let key = priority as u32;
        let mut pos = 0usize;
        while pos < self.data.len() && !(key > self.data[pos].1 as u32) {
            pos += 1;
        }
        self.data.insert(pos, (frame, priority));
        self.count += 1;
    }

    /// 按下标移除（[`LAYER_REMOVE_BODY_VA`] 逐式）：下移环（`Vec::remove`
    /// 同序）＋计数自减＋预留 −8（对称扩容）＋缩容重分配（roundup<
    /// committed 才换块；缩容抖动窗＝emu 未钉边显式沿留）。
    pub fn remove_at(&mut self, idx: usize) -> (u32, i32) {
        let node = self.data.remove(idx);
        self.count = self.count.saturating_sub(1);
        if self.reserved >= RESERVE_SHRINK_STEP {
            self.reserved -= RESERVE_SHRINK_STEP;
        }
        if self.granularity != 0 {
            let needed = round_up(self.reserved, self.granularity);
            if needed < self.committed {
                self.block_capacity = needed;
                self.committed = needed;
                self.reallocs += 1;
            }
        }
        node
    }

    /// 按 frame 线性查首匹配下标（出队体 0x6f0b8ab2 比较站语义；未登记 ⇒
    /// None＝零副作用）。
    pub fn index_of_frame(&self, frame: u32) -> Option<usize> {
        self.data.iter().position(|n| n.0 == frame)
    }
}

/// 粒度缺省算式（[`LAYER_GRANULARITY_BODY_VA`] 逐式；粒度域零才被调，
/// 算得值写回域——E1.3 末态粒度 8<0x40 仍在域＝两臂皆写回的机械证据）。
pub fn granularity_default(reserve: u32) -> u32 {
    if reserve >= LAYER_GRANULARITY_CAP {
        LAYER_GRANULARITY_CAP
    } else {
        granularity_floor_pow2(reserve)
    }
}

// ─────────────────────────
// EV10 §A/§C CSimpleTop 状态镜像与出队全链（C-EV10-2 前半；emu E2）
// ─────────────────────────

/// 出队体（60 条 ret 8，sha16 `37ef589ca53cc57a`；S3.19）。
pub const LAYER_DEQUEUE_VA: u32 = 0x6f0b_8a80;
/// 按下标移除体（57 条，sha16 `465aa72b33d47ec1`；下移环＋计数自减＋预留
/// −8＋重分配；E8 站恰 1＝出队体）。
pub const LAYER_REMOVE_BODY_VA: u32 = 0x6f0b_86a0;
/// 出队取旧计数站（0x6f0b8a8e `[ecx+eax*8+0x884]`＝层步 24 的计数域）。
pub const DEQUEUE_COUNT_SITE: u32 = 0x6f0b_8a8e;
/// 出队取层数据指针站（0x6f0b8aa3 `[edx+0x87c]`）。
pub const DEQUEUE_DATA_SITE: u32 = 0x6f0b_8aa3;
/// 出队线性查首匹配比较站（0x6f0b8ab2 `cmp [ebx],ecx`＝node.frame）。
pub const DEQUEUE_FIND_SITE: u32 = 0x6f0b_8ab2;
/// 出队移除调用站（0x6f0b8ace；接收者＝层槽 lea ecx,[edx+0x874]）。
pub const DEQUEUE_REMOVE_SITE: u32 = 0x6f0b_8ace;
/// 节点释放名串（0x6f950b70=`delete`）与 Storm!403 释放站（0x6f0b8add）。
pub const DEALLOC_NAME_VA: u32 = 0x6f95_0b70;
pub const DEALLOC_SITE: u32 = 0x6f0b_8add;
/// 出队捕获帧判读站（0x6f0b8ae8 `cmp ecx,[ebx+0x16c]`）。
pub const DEQUEUE_CAPTURED_CMP_SITE: u32 = 0x6f0b_8ae8;
/// 出队捕获帧 slot24 通知站（0x6f0b8af2 `[eax+0x60]`）。
pub const DEQUEUE_CAPTURED_NOTIFY_SITE: u32 = 0x6f0b_8af2;
/// 出队清捕获帧站（0x6f0b8af5）。
pub const DEQUEUE_CAPTURED_CLEAR_SITE: u32 = 0x6f0b_8af5;
/// 出队末节点判站（0x6f0b8aff 下标<旧计数／0x6f0b8b03 旧计数==1）。
pub const DEQUEUE_LAST_CHECK_SITE: u32 = 0x6f0b_8aff;
pub const DEQUEUE_LAST_COUNT_SITE: u32 = 0x6f0b_8b03;
/// 出队末节点注销层站（0x6f0b8b0d `call FUN_6f0b73b0`）。
pub const DEQUEUE_DEACTIVATE_SITE: u32 = 0x6f0b_8b0d;

/// CSimpleTop 状态镜像（层槽×4＋捕获帧／拖拽帧／汇总旗＋布防登记）。
///
/// 捕获/拖拽/汇总三域偏移＝[`HIT_FRAME_OFF`]/[`DRAG_FRAME_OFF`]/
/// [`SUMMARY_FLAG_OFF`]；`armed`＝布防原语登记序（`(调度 id, 回调体 VA)`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimpleTopState {
    pub layers: [LayerSlotState; 4],
    pub captured_frame: Option<u32>,
    pub drag_frame: Option<u32>,
    pub summary_flag: bool,
    pub armed: Vec<(u32, u32)>,
    /// 注销登记（`(调度 id, 回调体 VA)`；E3.7/E3.8 形）。
    pub disarmed: Vec<(u32, u32)>,
}

/// 出队可观察面（E2.3–E2.6 断言域）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DequeueOutcome {
    /// 首匹配命中并移除。
    pub removed: bool,
    /// 节点 Storm!403 释放（'delete'）。
    pub node_freed: bool,
    /// 被删帧==捕获帧 ⇒ 其 slot24 通知恰 1（E2.4）。
    pub captured_notified: Option<u32>,
    /// 捕获帧槽清零。
    pub captured_cleared: bool,
    /// 删后旧计数==1 ⇒ 注销层（[`LAYER_DEACTIVATE_VA`]）恰 1（E2.5）。
    pub layer_deactivated: Option<u32>,
}

/// 出队全链（[`LAYER_DEQUEUE_VA`] 逐式；`layer`∈0..4）：按 frame 线性查
/// 首匹配→[`LAYER_REMOVE_BODY_VA`] 移除→节点释放→被删帧==捕获帧
/// `[top+0x16c]` ⇒ slot24 通知＋清零→删后旧计数==1 ⇒ [`layer_deactivate`]
/// 注销层；未登记帧/空层＝零副作用（E2.6）。
pub fn layer_dequeue(top: &mut SimpleTopState, frame: u32, layer: u8) -> DequeueOutcome {
    let mut out = DequeueOutcome::default();
    let old_count = top.layers[layer as usize].count;
    let idx = match top.layers[layer as usize].index_of_frame(frame) {
        Some(i) => i,
        None => return out, // 未登记帧/空层＝零分配零释放零注销
    };
    let _node = top.layers[layer as usize].remove_at(idx);
    out.removed = true;
    out.node_freed = true;
    if top.captured_frame == Some(frame) {
        out.captured_notified = Some(frame); // slot24（0x6f0b8af2）
        top.captured_frame = None; // 0x6f0b8af5 清零
        out.captured_cleared = true;
    }
    if old_count == 1 {
        // 0x6f0b8b03 旧计数==1 ⇒ 0x6f0b8b0d 注销层。
        layer_deactivate(top, layer as u32);
        out.layer_deactivated = Some(layer as u32);
    }
    out
}

// ─────────────────────────
// EV10 §B 激活＝调度布防与调度 id↔事件键（C-EV10-2 后半；S2＋emu E3）
// ─────────────────────────

/// 激活体条数（91 条，四臂各 ret 4；跳表 [`ACTIVATE_JUMP_TABLE_VA`]；S2.1）。
pub const LAYER_ACTIVATE_FULL_INSTR: usize = 91;
/// 注销体条数（83 条，四臂各 ret 4；跳表 [`DEACTIVATE_JUMP_TABLE_VA`]；S2.2）。
pub const LAYER_DEACTIVATE_INSTR: usize = 83;
/// 激活臂跳表（0x6f0b75f0；层 0..3 臂入口）。
pub const ACTIVATE_JUMP_TABLE_VA: u32 = 0x6f0b_75f0;
pub const ACTIVATE_LAYER_ARMS: [u32; 4] = [0x6f0b_751c, 0x6f0b_7539, 0x6f0b_7586, 0x6f0b_75d3];
/// 注销臂跳表（0x6f0b74b0；对偶）。
pub const DEACTIVATE_JUMP_TABLE_VA: u32 = 0x6f0b_74b0;
pub const DEACTIVATE_LAYER_ARMS: [u32; 4] = [0x6f0b_740c, 0x6f0b_7423, 0x6f0b_745e, 0x6f0b_7499];
/// 布防原语（实参形 `(id, cb, ctx=top, 周期 1.0f)`；S2.13）。
pub const ARM_PRIMITIVE_VA: u32 = 0x6f05_7a90;
/// 对偶注销原语（实参形 `(id, cb, top, −1)`；S2.14）。
pub const DISARM_PRIMITIVE_VA: u32 = 0x6f05_8060;
/// 布防周期位型（1.0f＝`0x3f800000`；E3.1–E3.4 栈参）。
pub const ARM_PERIOD_BITS: u32 = 0x3f80_0000;
/// 层 4 特判站（0x6f0b74c9 `cmp eax,4`）。
pub const ACTIVATE_LAYER4_CMP_SITE: u32 = 0x6f0b_74c9;
/// 层 4 汇总旗判站（0x6f0b74ce `[ebx+0x870]`）／置旗站（0x6f0b74fd）。
pub const ACTIVATE_SUMMARY_FLAG_SITE: u32 = 0x6f0b_74ce;
pub const ACTIVATE_SET_SUMMARY_SITE: u32 = 0x6f0b_74fd;
/// 层 4 环基址站（0x6f0b74df `[ebx+0x884]`＝四槽计数域）／环步站
/// （0x6f0b74f3 `add edi,0x18`）。
pub const ACTIVATE_L4_LOOP_BASE_SITE: u32 = 0x6f0b_74df;
pub const ACTIVATE_L4_LOOP_STEP_SITE: u32 = 0x6f0b_74f3;
/// 注销清汇总旗站（0x6f0b73ed）。
pub const DEACTIVATE_CLEAR_SUMMARY_SITE: u32 = 0x6f0b_73ed;
/// 布防八站表（`(层, 调度 id, 回调体 VA)`；布防站序＝S2.5–S2.12＝
/// emu E3.1–E3.4 观察序：层1＝(8,9,0xa)／层2＝(0xc,0xb,0xe)）。
pub const LAYER_ARM_STATIONS: [(u8, u32, u32); 8] = [
    (0, 0x1, 0x6f0b_79a0),
    (1, 0x8, 0x6f0b_7a50),
    (1, 0x9, 0x6f0b_7bd0),
    (1, 0xa, 0x6f0b_7b10),
    (2, 0xc, 0x6f0b_7fd0),
    (2, 0xb, 0x6f0b_7f40),
    (2, 0xe, 0x6f0b_80d0),
    (3, 0x10, 0x6f0b_8160),
];
/// 布防/对偶注销站址表（`(层, id, cb, 激活布防站, 注销站)`；S2.5–S2.12）。
pub const LAYER_ARM_STATION_SITES: [(u8, u32, u32, u32, u32); 8] = [
    (0, 0x1, 0x6f0b_79a0, 0x6f0b_752f, 0x6f0b_7419),
    (1, 0x8, 0x6f0b_7a50, 0x6f0b_754c, 0x6f0b_7430),
    (1, 0x9, 0x6f0b_7bd0, 0x6f0b_7564, 0x6f0b_7442),
    (1, 0xa, 0x6f0b_7b10, 0x6f0b_757c, 0x6f0b_7454),
    (2, 0xc, 0x6f0b_7fd0, 0x6f0b_7599, 0x6f0b_746b),
    (2, 0xb, 0x6f0b_7f40, 0x6f0b_75b1, 0x6f0b_747d),
    (2, 0xe, 0x6f0b_80d0, 0x6f0b_75c9, 0x6f0b_748f),
    (3, 0x10, 0x6f0b_8160, 0x6f0b_75e6, 0x6f0b_74a6),
];

/// 某层布防站清单（布防站序；[`LAYER_ARM_STATIONS`] 过滤）。
pub fn arm_stations_of_layer(layer: u32) -> Vec<(u32, u32)> {
    LAYER_ARM_STATIONS
        .iter()
        .filter(|(l, _, _)| *l as u32 == layer)
        .map(|&(_, id, cb)| (id, cb))
        .collect()
}

/// 激活（[`LAYER_ACTIVATE_VA`]＝FUN_6f0b74c0 逐式）：层<4 ⇒ 布防站序登记；
/// 层 4 汇总臂＝旗已置 ⇒ 零布防（E3.5）、旗清 ⇒ 逐非空层布防＋置旗
/// （E3.6，层 0..3 序各 [`arm_stations_of_layer`]）。
pub fn layer_activate(top: &mut SimpleTopState, layer: u32) -> Vec<(u32, u32)> {
    if layer == 4 {
        if top.summary_flag {
            return Vec::new(); // 汇总旗已置 ⇒ 零布防
        }
        let mut armed = Vec::new();
        for l in 0..4u32 {
            if top.layers[l as usize].count > 0 {
                armed.extend(arm_stations_of_layer(l));
            }
        }
        top.summary_flag = true; // 0x6f0b74fd 置旗
        top.armed.extend(armed.iter().copied());
        return armed;
    }
    let armed = arm_stations_of_layer(layer);
    top.armed.extend(armed.iter().copied());
    armed
}

/// 注销（[`LAYER_DEACTIVATE_VA`]＝FUN_6f0b73b0 对偶逐式）：层<4 ⇒ 站序对偶
/// 注销登记（实参形 −1）；层 4 ⇒ 逐非空层对偶注销＋清旗（E3.7/E3.8）。
pub fn layer_deactivate(top: &mut SimpleTopState, layer: u32) -> Vec<(u32, u32)> {
    if layer == 4 {
        let mut disarmed = Vec::new();
        for l in 0..4u32 {
            if top.layers[l as usize].count > 0 {
                disarmed.extend(arm_stations_of_layer(l));
            }
        }
        top.summary_flag = false; // 0x6f0b73ed 清旗
        top.disarmed.extend(disarmed.iter().copied());
        return disarmed;
    }
    let disarmed = arm_stations_of_layer(layer);
    top.disarmed.extend(disarmed.iter().copied());
    disarmed
}

/// 调度安装器→（事件键，调度 id）全表（十三安装器 0x6f0590c0..0x6f059480
/// 指令级复读＝S2.23；E-0164/E-0170⑤ 键域在档、id 列 EV10 新增）。
pub const SCHEDULER_INSTALLERS: [(u32, u32, u32); 13] = [
    (0x6f05_90c0, 0x4006_0067, 0x1),
    (0x6f05_9110, 0x4006_0068, 0x1b),
    (0x6f05_9160, 0x4006_0064, 0x8),
    (0x6f05_91b0, 0x4006_0065, 0xa),
    (0x6f05_9200, 0x4006_0066, 0x9),
    (0x6f05_9250, 0x4005_00c8, 0xb),
    (0x6f05_92a0, 0x4005_00cc, 0xf),
    (0x6f05_92f0, 0x4005_00ca, 0xc),
    (0x6f05_9340, 0x4005_00cb, 0xd),
    (0x6f05_9390, 0x4005_00c9, 0xe),
    (0x6f05_93e0, 0x4005_00cd, 0x10),
    (0x6f05_9430, 0x4004_0065, 0x2),
    (0x6f05_9480, 0x4004_0064, 0x1c),
];

/// 调度 id→安装键（[`SCHEDULER_INSTALLERS`] 查表；层布防八 id 键全等＝
/// S2.24）。
pub fn scheduler_key_for_id(id: u32) -> Option<u32> {
    SCHEDULER_INSTALLERS
        .iter()
        .find(|(_, _, i)| *i == id)
        .map(|&(_, k, _)| k)
}
