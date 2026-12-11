//! blight 写方域核·BLIGHT-W5（R180 增补（BLIGHT-EV5）契约消费 C-B24..C-B29；
//! 2026-12-11 自 `blight_core.rs` 外移）。

use super::*;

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
