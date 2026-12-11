//! blight 写方域核·BLIGHT-W4（R173 增补（BLIGHT-EV4）契约消费 C-B15..C-B23；
//! 2026-12-11 自 `blight_core.rs` 外移）。

use super::*;

// ===== BLIGHT-W4（R173 增补（BLIGHT-EV4）契约消费 C-B15..C-B23，2026-12-08） =====
//
// 主证：docs/evidence/e0278.md 增补（BLIGHT-EV4，R173，提交 7b97df4c）＋
// evidence/summaries/blight-ev4-static.txt（77,858 B，sha256 f2a206c4…ff400，
// 23/23 PASS；S0/GV/D/A/J/B/C/E/H/F/I 节按锚行复读）＋
// evidence/parsers/probe_e0278_blight_ev4_static.py。查库命中即引＝e0259
// §189/§224/§235／e0298 §326/§582／e0250 T(n)＋位表／e0211 增补Z＋Z1（行 481/
// 728：+aga 根通配／+w3a 父=+aga 根注册 0x6f021c8f）／e0239 事实5/6＋未决①②／
// e0308（FindAbility）／E-0017/E-0115（池原语）／e0257／e0328——零重复取证。
// 注记类（C-B15/20/21/22）落常量组更新与注记不造行为；机制类（C-B16/17/18/
// 19/23）按证据落码；深体 callee＝依赖接口/显式输入沿留（FUN_6f46bca0 工厂/
// FUN_6f037350 句柄解析/FUN_6f17a710 哈希/FUN_6f102450·6f03a760·6f03a170 q 侧/
// FUN_6f0f2f00·0x6f0f2f20·0x6f0f2f30 包装 callee/FUN_6f0307e0 处理器/
// FUN_6f044150 迭代/FUN_6f039860 观察格/FUN_6f1c3330 槽解析/FUN_6f7203e0 T 原语）。

// ---- C-B15：GEN-VT 边界定谳（生成器 vt 恰 3 槽＝EV3「slot3..19」归属勘误候选） ----

/// 生成器 vt slot1＝destroy 槽 `FUN_6f472b80`（体=[0x6f472b80,0x6f472ba7) 17 条
/// ret 4：push 0→[实例 vt+4] dispose 虚调→[`FN_GENERATOR_ALLOC_6F472D80`] 分配器
/// →lea ecx,[eax+4]→FUN_6f04d1f0 池归还〔E-0017 池归还原语/E-0115 freelist
/// 入栈非析构〕）。
pub const FN_GENERATOR_DESTROY_6F472B80: u32 = 0x6f47_2b80;
/// 生成器 vt slot2＝池管理槽 `FUN_6f472a90`（体=[0x6f472a90,0x6f472aa7) 7 条：
/// push 1/−2/0x6fb9276c→[`FN_GENERATOR_ALLOC_6F472D80`]→FUN_6f04d0f0 池原语
/// 〔tag 0x6fb9276c〕）＝EV2 G dump「尾槽」存储址 0x6f9adca0
/// （[`EFFECT_VT_LEGACY_DUMP_BASE`]）处值。
pub const FN_GENERATOR_POOL_MGMT_6F472A90: u32 = 0x6f47_2a90;
/// 分配器/回收桥 `FUN_6f472d80`（生成器 slot1/slot2 共用 callee；体沿留）。
pub const FN_GENERATOR_ALLOC_6F472D80: u32 = 0x6f47_2d80;
/// 生成器 COL 场址 0x6f9adc94（RTTI 锚='.?AV?$InstanceGenerator@VCEffectBlight@@@@'
/// ＝e0239「vt 3 槽」封界；dword 复读 0x6f9adc90..0x6f9ade40 双侧封界）。
pub const GENERATOR_COL_FIELD: u32 = 0x6f9a_dc94;
/// 生成器 COL 场值 0x6fa906c8。
pub const GENERATOR_COL_VALUE: u32 = 0x6fa9_06c8;
/// CEffectBlight COL 场址 0x6f9adca4（[`EFFECT_VT_BASE`] 0x6f9adca8 前一 dword
/// ＝COL 封界——EV4 dword 复读定谳）。
pub const EFFECT_COL_FIELD: u32 = 0x6f9a_dca4;
/// CEffectBlight COL 场值 0x6fa90670。
pub const EFFECT_COL_VALUE: u32 = 0x6fa9_0670;
/// CEffectBlight 类记录锚址 0x6f9add20（vt .text 指针连续段止于 +0x78＝首个非
/// .text dword 处值 0x66664543＝'EFf.' 数据；+0x78 非槽——FUN_6f472d70 getter
/// 以该锚位为类记录取出形，EV2 ④ 沿守）。
pub const EFFECT_CLASS_RECORD_ADDR: u32 = 0x6f9a_dd20;

/// C-B15：CEffectBlight vt（[`EFFECT_VT_BASE`] 0x6f9adca8）30 槽值全表（GV 节
/// 「.text 指针连续段止于首个非 .text dword」枚举直录；slot N=基址+4N，
/// +0x00..+0x77）。**勘误候选注记（EV4 GV 节；旧证原文不改随本窗登记）**：
/// EV3 摘要「生成器 vt slot3..19」表实为本表区（生成器 vt 0x6f9adc98
/// [`GENERATOR_VT`] 恰 3 槽封界）；EV3「生成器 vt slot11=FUN_6f472d90」值
/// 所在址 0x6f9adcc4=本 vt+0x1c〔slot7 'Xbli' tag getter〕＝归属勘误候选。
pub const EFFECT_VT_SLOTS: [u32; 30] = [
    0x6f02_18c0, // slot0  (+0x00)
    0x6f47_2080, // slot1  (+0x04)
    0x6f05_6af0, // slot2  (+0x08)
    0x6f47_3050, // slot3  (+0x0c)＝消息门（五锚①）
    0x6f05_62e0, // slot4  (+0x10)＝销毁事件广播转发体（C-B31 EV6：拆 [evt+8]→[vt+0x14]）
    0x6f05_6300, // slot5  (+0x14)
    0x6f03_8eb0, // slot6  (+0x18)
    0x6f47_2d90, // slot7  (+0x1c)＝'Xbli' tag getter（五锚②；勘误候选字节基）
    0x6f47_2b50, // slot8  (+0x20)
    0x6f47_2110, // slot9  (+0x24)
    0x6f47_2140, // slot10 (+0x28)
    0x6f03_8bb0, // slot11 (+0x2c)
    0x6f03_8ba0, // slot12 (+0x30)
    0x6f47_2bb0, // slot13 (+0x34)＝C-B31 EV6：call 0x6f038610→jmp 0x6f0434f0(&esi+0x24) 撤周期钟（+0x24 vt 0x6f95254c=CAgentTimer，勘正 EV2 L491）
    0x6f47_30d0, // slot14 (+0x38)
    0x6f47_2f00, // slot15 (+0x3c)
    0x6f02_1bc0, // slot16 (+0x40)
    0x6f47_2a20, // slot17 (+0x44)＝ref 走查体（五锚③）
    0x6f47_3110, // slot18 (+0x48)＝七字段写体（五锚④；save 域 BLIGHT_VT_BASE 锚）
    0x6f47_2f40, // slot19 (+0x4c)＝读对偶（五锚⑤）
    0x6f03_9300, // slot20 (+0x50)
    0x6f03_8da0, // slot21 (+0x54)
    0x6f47_2d70, // slot22 (+0x58)＝类记录 getter 锚体
    0x6f03_85d0, // slot23 (+0x5c)
    0x6f02_1a90, // slot24 (+0x60)
    0x6f02_19d0, // slot25 (+0x64)
    0x6f02_1760, // slot26 (+0x68)
    0x6f02_1740, // slot27 (+0x6c)
    0x6f02_17e0, // slot28 (+0x70)
    0x6f02_17c0, // slot29 (+0x74)
];

// ---- C-B16：[unit+0x5c] bit4＝'Acrg' 携带旗（C-B35 EV6 正名定谳＝IS_IN_CARGO / CAbilityCargo） ----

/// 能力键三常量之监视体臂键 `'Babr'`（0x42616272 BE；getter
/// [`FN_ABILITY_KEY_BUILD_A_6F3F8360`]）。**C-B29/C-B35 闭合定谳**：引擎类
/// `.?AVCBuffAuraBlightRegen@@`（父 `'BAUR'`，见 [`BLIGHT_ABILITY_ENGINE_IDENTITIES`]）；
/// 数据面＝不死族荒芜光环 buff（`AbilityBuffData.slk` Y104＋`AbilityData.slk` Y181
/// 雕像光环 `'Aabr'` `BuffID1='Babr'`＋Undead 两 TXT）。
pub const ABILITY_KEY_BABR: u32 = 0x4261_6272;
/// 同步体臂键 `'Ablr'`（0x41626c72 BE；getter [`FN_ABILITY_KEY_BUILD_B_6F3F7FB0`]）。
/// **C-B35 EV6 闭合定谳**：纯引擎内建类 `.?AVCAbilityBlightRegen@@`（荒地回血能力，父 `'abil'`；
/// 全 MPQ 521/534 解码文本/表格精确与不区分大小写均 0 命中）。
pub const ABILITY_KEY_ABLR: u32 = 0x4162_6c72;
/// 清位体臂键＝bit4 业务键 `'Acrg'`（0x41637267 BE；getter
/// [`FN_ABILITY_KEY_ACRG_6F57B380`]）——**C-B35 EV6 闭合定谳**：纯引擎内建类
/// `.?AVCAbilityCargo@@`（载具内货物标记能力，父 `'abil'`；`[unit+0x5c] bit4` 正名
/// [`UNIT_FLAG_IS_IN_CARGO`]；全 MPQ 521/534 精确 0 命中，异形仅 3 档 `'ACrg'` 火焰雨）。
pub const ABILITY_KEY_ACRG: u32 = 0x4163_7267;
/// 'Acrg' 键 getter `FUN_6f57b380`（体=mov eax,0x41637267;ret 2 条；E8 10 站，
/// 含清位体臂 0x6f46e57b）。
pub const FN_ABILITY_KEY_ACRG_6F57B380: u32 = 0x6f57_b380;
/// bit4 置位体 `FUN_6f4718c0`（体=[0x6f4718c0,0x6f471931) 42 条 ret 4）。
pub const FN_CARRY_FLAG_SET_6F4718C0: u32 = 0x6f47_18c0;
/// bit4 清位体 `FUN_6f46e570`（体=[0x6f46e570,0x6f46e596) 16 条 push esi 形
/// 无 55 8B EC 序言＝pack 区入口前 4B int3；census find_entry 曾归并前体
/// FUN_6f46e440（体止 0x6f46e55d ret 8→CC 填充）＝true_host 前扫 CC 界修正，
/// EV3 ③ 无序言桩同款坑再现）。
pub const FN_CARRY_FLAG_CLEAR_6F46E570: u32 = 0x6f46_e570;
/// 置位体 bit4 `or dword [esi+0x5c],0x10` 站 0x6f4718c7。
pub const CARRY_SET_SITE: u32 = 0x6f47_18c7;
/// 清位体 bit4 `and dword [esi+0x5c],0xffffffef` 站 0x6f46e590。
pub const CARRY_CLEAR_SITE: u32 = 0x6f46_e590;
/// 置位体专用工厂 `FUN_6f46bca0`（E8 唯一调用者=置位体站
/// [`CARRY_FACTORY_SITE`]；深体沿留＝依赖接口）。
pub const FN_CARRY_FACTORY_6F46BCA0: u32 = 0x6f46_bca0;
/// 工厂调用站 0x6f4718cb。
pub const CARRY_FACTORY_SITE: u32 = 0x6f47_18cb;
/// 置位体 E8 调用者恰 2 站。
pub const CARRY_SET_CALLERS: [u32; 2] = [0x6f4f_a5eb, 0x6f58_24d9];
/// 清位体 E8 调用者恰 6 站。
pub const CARRY_CLEAR_CALLERS: [u32; 6] = [
    0x6f4e_2a01,
    0x6f57_0033,
    0x6f57_dc6a,
    0x6f57_de68,
    0x6f5c_8c7e,
    0x6f67_800e,
];
/// 两建体 bit4 gate 站恰 2（`test byte [reg+0x5c],0x10`＝disp8 形
/// F6 46 5C 10；EV4 census 实测形——disp32 单扫会漏＝坑族 1）＝C-B9
/// [`UNIT_FLAG_GATE_0X10`] 消费站（FUN_6f41cac0/FUN_6f41da10 各 1）。
pub const CARRY_GATE_SITES: [u32; 2] = [0x6f41_cb1f, 0x6f41_da97];
/// 普查总站数 40（disp8＋disp32 两形；imm 0x10/0xEF/0xFFFFFFEF；寄存器中转
/// 形与跨函数位传递不在普查形内＝固有界登记）。
pub const CARRY_CENSUS_TOTAL: usize = 40;
/// 普查测形（test/cmp）38 站；置形（or/mov 0x10）恰 1＝置位体；清形（and
/// 0xFFFFFFEF）恰 1＝清位体（写站恰一对定谳）。
pub const CARRY_CENSUS_TEST: usize = 38;
/// 置位体 arg≠0 支句柄解析 `FUN_6f037350`（ecx=[ctx+0xc]/edx=[ctx+0x10]；体
/// 沿留＝依赖接口；FUN_6f46dd80 订单队列走查同原语）。
pub const FN_HANDLE_RESOLVE_6F037350: u32 = 0x6f03_7350;
/// 置位体 arg≠0 支上下文 tag 门值 `'+agl'`（0x2b61676c；cmp [eax+0xc] cmove 形
/// 站 0x6f4718fd）＝Agile 上下文（e0211 增补Z 同门域）。
pub const CARRY_CTX_TAG_AGL: u32 = 0x2b61_676c;

/// C-B16：bit4 置/清协议在库定谳值（置位体 42 条站级＋清位体 16 条站级＝
/// `'Acrg'` `.?AVCAbilityCargo@@` 能力挂/摘配对协议；**C-B35 EV6 语义名已闭合＝
/// `IS_IN_CARGO` 在载具/装载内标志**，见 [`BLIGHT_ABILITY_ENGINE_IDENTITIES`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarryFlagProtocol {
    /// bit4 业务键（[`ABILITY_KEY_ACRG`]）。
    pub key: u32,
    /// 键 getter（[`FN_ABILITY_KEY_ACRG_6F57B380`]；清位体首 callee）。
    pub key_getter: u32,
    /// 置位体（[`FN_CARRY_FLAG_SET_6F4718C0`]）。
    pub set_body: u32,
    /// or bit0x10 站（[`CARRY_SET_SITE`]）。
    pub set_site: u32,
    /// 专用工厂（[`FN_CARRY_FACTORY_6F46BCA0`]；E8 唯一调用者=置位体）。
    pub factory: u32,
    /// 工厂调用站（[`CARRY_FACTORY_SITE`]）。
    pub factory_site: u32,
    /// 记录初始化 vtable 槽（[记录 vt+0x84]＝C-B9 [`VT_SLOT_ABILITY_INIT_84`]
    /// 同槽族）。
    pub init_slot: u32,
    /// 挂通知体（[`FN_ABILITY_ATTACH_6F46DD80`]）。
    pub attach: u32,
    /// arg≠0 支上下文 tag 门（[`CARRY_CTX_TAG_AGL`]）。
    pub ctx_tag: u32,
    /// 上下文字段对 [ctx+0x14]/[ctx+0x18]。
    pub ctx_slots: [u32; 2],
    /// 记录字段对 [+0x6c]/[+0x70]（arg==0 支双 −1）。
    pub rec_slots: [u32; 2],
    /// 清位体（[`FN_CARRY_FLAG_CLEAR_6F46E570`]）。
    pub clear_body: u32,
    /// and ~bit0x10 站（[`CARRY_CLEAR_SITE`]）。
    pub clear_site: u32,
    /// 清位体摘除核（[`FN_ABILITY_REMOVE_6F471160`]）。
    pub remove: u32,
    /// 两建体 gate 站（[`CARRY_GATE_SITES`]）。
    pub gate_sites: [u32; 2],
}

/// C-B16 在库定谳值。
pub const CARRY_FLAG_PROTOCOL: CarryFlagProtocol = CarryFlagProtocol {
    key: ABILITY_KEY_ACRG,
    key_getter: FN_ABILITY_KEY_ACRG_6F57B380,
    set_body: FN_CARRY_FLAG_SET_6F4718C0,
    set_site: CARRY_SET_SITE,
    factory: FN_CARRY_FACTORY_6F46BCA0,
    factory_site: CARRY_FACTORY_SITE,
    init_slot: VT_SLOT_ABILITY_INIT_84,
    attach: FN_ABILITY_ATTACH_6F46DD80,
    ctx_tag: CARRY_CTX_TAG_AGL,
    ctx_slots: [0x14, 0x18],
    rec_slots: [0x6c, 0x70],
    clear_body: FN_CARRY_FLAG_CLEAR_6F46E570,
    clear_site: CARRY_CLEAR_SITE,
    remove: FN_ABILITY_REMOVE_6F471160,
    gate_sites: CARRY_GATE_SITES,
};

/// C-B16：置位体 arg 支转录（0x6f4718e8..0x6f47192e 直录）：`arg_nonzero`＝
/// [ebp+8]≠0；`resolve_hit`＝FUN_6f037350 句柄解析命中（宿主显式输入）；
/// `ctx_tag_hit`＝[eax+0xc]=='+agl'；命中→记录 {+0x6c,+0x70}=[ctx+0x14,+0x18]，
/// 任一门拦→双 −1（0xffffffff）。消费语义＝bit4 置 ⇒ blight 两建体实测臂计 0
/// （C-B9 `build_blight_monitor_6f41cac0` actual=blighted_raw∧!bit4 同形）。
#[inline]
pub fn carry_flag_set_arg_branch(
    arg_nonzero: bool,
    resolve_hit: bool,
    ctx_tag_hit: bool,
    ctx: [u32; 2],
) -> [u32; 2] {
    if arg_nonzero && resolve_hit && ctx_tag_hit {
        ctx
    } else {
        [0xffff_ffff, 0xffff_ffff]
    }
}

// ---- C-B17：[+0x3c] 本地玩家白掩码三臂（FUN_6f233df0 站级转录；C-B13 登记面翻面） ----

/// 初始掩码体 `FUN_6f233df0`（体=[0x6f233df0,0x6f233e8f) 54 条 ret；E 节站级）
/// ＝blight/雾格网对象 [+0x3c] 白掩码初始化（C-B13 [`FN_TERRAIN_UPLOAD_6F233DC0`]
/// 上传掩码与 [`FN_BLIGHT_GRID_RECONCILE_6F233960`] 对账掩码同源）。
pub const FN_LOCAL_MASK_INIT_6F233DF0: u32 = 0x6f23_3df0;
/// 观察格查询体 `FUN_6f039860`（观察支 ecx=[player+0xf0] 调用站
/// [`MASK_OBSERVER_SITE`]；体沿留＝依赖接口；e0211 E-0177 库引族）。
pub const FN_OBSERVER_QUERY_6F039860: u32 = 0x6f03_9860;
/// 玩家槽解析 `FUN_6f1c3330`（首站 0x6f233e09＝ecx=[0x6fbe4238]（
/// [`CGAMESTATE_SLOT`]）+0x28 槽 byte 栈参；联盟累计循环站 0x6f233e6e；体沿留）。
pub const FN_PLAYER_SLOT_RESOLVE_6F1C3330: u32 = 0x6f1c_3330;
/// CGameState 单例槽 0x6fbe4238（+0x28=本机槽 byte）。
pub const CGAMESTATE_SLOT: u32 = 0x6fbe_4238;
/// 状态位站 0x6f233e0e（`test byte [ebx+0x24],1`——置位=全开臂）。
pub const MASK_STATUS_SITE: u32 = 0x6f23_3e0e;
/// 全开臂站 0x6f233e16（`mov eax,0xffff`＝u16 −1 全开；**编码=0xffff 非
/// 0xffffffff**＝u16 字段宽断言坑族 4）。
pub const MASK_FULL_SITE: u32 = 0x6f23_3e16;
/// 观察门站 0x6f233e23（`call FUN_6f039860`）。
pub const MASK_OBSERVER_SITE: u32 = 0x6f23_3e23;
/// 12 玩家域臂站 0x6f233e2c（`mov eax,0xfff`＝bits0..11＝12 玩家位）。
pub const MASK_12P_SITE: u32 = 0x6f23_3e2c;
/// 单人臂站 0x6f233e3b（`mov cl,[esi+0x30]; mov eax,1; shl ax,cl`——16 位
/// 目标：slot≥16 位移出=0）。
pub const MASK_SLOT_SITE: u32 = 0x6f23_3e3b;
/// 白掩码域常量：0xffff（−1 全开）。
pub const WHITE_MASK_ALL_OPEN: u16 = 0xffff;
/// 白掩码域常量：0xfff（12 玩家位 0..11）。
pub const WHITE_MASK_12_PLAYERS: u16 = 0x0fff;

/// C-B17：FUN_6f233df0 [+0x3c] 三臂转录（E 节体序直录；业务名定谳＝本地玩家
/// 白掩码——e0259 §189/§224/§235 链：上传 mask=u16(+0x3c)|0x8000、对账按
/// +0x3c 位传播）：状态位（byte[+0x24] bit0）置 → `0xffff` 全开；否则观察
/// 格查询（FUN_6f039860(player+0xf0)）≠0 → `0xfff`；否则单人
/// `u16(1<<(player[+0x30]&31))`（shl ax,cl 16 位目标：slot≥16 位移出=0）。
#[inline]
pub fn white_mask_6f233df0(status_bit_set: bool, observer_nonzero: bool, slot: i32) -> u16 {
    if status_bit_set {
        WHITE_MASK_ALL_OPEN
    } else if observer_nonzero {
        WHITE_MASK_12_PLAYERS
    } else {
        let k = (slot as u32) & 31;
        if k >= 16 {
            0
        } else {
            1u16 << k
        }
    }
}

/// C-B17：[+0x3e]/[+0x40] 联盟面转录（站 0x6f233e42..0x6f233e86 直录）：
/// `[+0x3e]`=u16 [player+0x2e0]（本机玩家联盟掩码）；`[+0x40]`=0 后逐位 OR
/// 累计——联盟掩码位 i 置 → FUN_6f1c3330(i) 解析玩家 i →
/// `[+0x40]|=u16 [player_i+0x2e0]`。`peer_alliance`=玩家 i 的 +0x2e0 值
/// （宿主显式输入）。返回 `(alliance_mask, accumulated)`。
pub fn white_mask_alliance_fields(
    alliance_mask: u16,
    peer_alliance: impl Fn(i32) -> u16,
) -> (u16, u16) {
    let mut acc: u16 = 0;
    let mut i = 0i32;
    let mut m = alliance_mask;
    while m != 0 {
        if m & 1 != 0 {
            acc |= peer_alliance(i);
        }
        m >>= 1;
        i += 1;
    }
    (alliance_mask, acc)
}

// ---- C-B18：'+w3a'＝JASS/native 对象全域父 tag（54 子 tag 全谱登记） ----

/// `'w3a'` 家族子 tag 全集 54 枚（C 节枚举直录，BE fourCC；56 E8 站中恰 54 站
/// 完整注册桩形 push imm32@st−5→call getter→mov ecx,own→call
/// [`FN_AGILE_TAG_REGISTER_6F0308C0`]）。谱系＝trigger/timer/quest/sound/rect/
/// loc/group/force/player/effect/boolexpr（bExp/hdlr/tcnd）全谱；'w3a' 字面
/// 展开无字符串证据＝引擎内部命名登记。
pub const W3A_CHILD_TAGS: [u32; 54] = [
    0x2b45_7072, // '+Epr'
    0x2b57_7565, // '+Wue'
    0x2b57_7570, // '+Wup'
    0x2b63_7374, // '+cst'
    0x2b64_6c62, // '+dlb'
    0x2b64_6c67, // '+dlg'
    0x2b65_7674, // '+evt'
    0x2b66_7263, // '+frc'
    0x2b67_616d, // '+gam'
    0x2b67_7270, // '+grp'
    0x2b6c_6462, // '+ldb'
    0x2b6c_6f63, // '+loc'
    0x2b6d_6269, // '+mbi'
    0x2b6d_6462, // '+mdb'
    0x2b6f_7264, // '+ord'
    0x2b70_6c79, // '+ply'
    0x2b71_7565, // '+que'
    0x2b71_7569, // '+qui'
    0x2b71_756d, // '+qum'
    0x2b72_6374, // '+rct'
    0x2b73_6e64, // '+snd'
    0x2b74_6163, // '+tac'
    0x2b74_6578, // '+tex'
    0x2b74_6964, // '+tid'
    0x2b74_6d6c, // '+tml'
    0x2b74_6d72, // '+tmr'
    0x2b74_7267, // '+trg'
    0x2b77_3369, // '+w3i'
    0x4149_2d31, // 'AI-1'
    0x4149_2d55, // 'AI-U'
    0x4149_6373, // 'AIcs'
    0x4149_6770, // 'AIgp'
    0x4149_7472, // 'AItr'
    0x4149_7473, // 'AIts'
    0x422d_526f, // 'B-Ro'
    0x434d_736b, // 'CMsk'
    0x4364_6574, // 'Cdet'
    0x4373_6861, // 'Csha'
    0x5845_7263, // 'XErc'
    0x5848_627a, // 'XHbz'
    0x5849_6374, // 'XIct'
    0x584f_6571, // 'XOeq'
    0x584f_7265, // 'XOre'
    0x5862_6c69, // 'Xbli'（＝[`FOURCC_XBLI`]；注册桩 0x6f4730b0 站 0x6f4730b5）
    0x616c_6c79, // 'ally'
    0x6245_7870, // 'bExp'（e0211 Z1：bExp←+w3a thunk 0x6f1f2b40）
    0x6464_6d67, // 'ddmg'
    0x6763_6368, // 'gcch'
    0x6763_636d, // 'gccm'
    0x6768_7468, // 'ghth'
    0x6864_6c72, // 'hdlr'（e0211 Z1：hdlr 注册调用 0x6f1f2bd1）
    0x7363_616c, // 'scal'
    0x7463_6e64, // 'tcnd'
    0x7572_6566, // 'uref'
];
/// 非 注册桩形 E8 站恰 2（0x6f1d301f/0x6f1d779f——站窗直解码 factory/own 缺形）。
pub const W3A_NON_STUB_CALLERS: [u32; 2] = [0x6f1d_301f, 0x6f1d_779f];
/// 父链根注册站 0x6f021c8f（e0211 增补Z 库引：`+w3a` 的父＝`+aga` 根注册）。
pub const W3A_ROOT_REG_SITE: u32 = 0x6f02_1c8f;
/// 父 tag `'+aga'`（0x2b616761 BE；CAgent 族类型域 ID＝e0211 行 481/728 库引
/// ＋e0239「+aga 根通配」）。
pub const W3A_PARENT_TAG_AGA: u32 = 0x2b61_6761;
/// bExp 注册桩 thunk 0x6f1f2b40（e0211 Z1 库引锚；本窗未重证）。
pub const W3A_BEXP_STUB: u32 = 0x6f1f_2b40;
/// hdlr 注册调用站 0x6f1f2bd1（e0211 Z1 库引锚；本窗未重证）。
pub const W3A_HDLR_CALL: u32 = 0x6f1f_2bd1;

// ---- C-B19：通知族站级（C-B9 通知面沿留升格站级定谳） ----

/// 创建旗查询体 `FUN_6f66ea60`（体=[0x6f66ea60,0x6f66ea8d) 17 条 ret 4；
/// C-B9 [`FN_MISMATCH_NOTIFY_6F66EA60`] 同体——业务名定谳＝创建旗查询；
/// e0240「查询体族沿留」面闭合：E8 调用者 144 站＋E9 尾跳 1 站）。
pub const NOTIFY_QUERY_E8_CALLERS: usize = 144;
/// 查询体 E9 尾跳入站 0x6f66e554（唯一）。
pub const NOTIFY_QUERY_E9_TAIL: u32 = 0x6f66_e554;
/// 查询掩码 bit16（`test eax,0x10000` 站 0x6f66ea66）。
pub const NOTIFYQ_MASK_BIT16: u32 = 0x0001_0000;
/// 查询掩码 bit7（0x80；**`test al,al`＋SF 位测＝无 imm 站**——摘要 0x80 站
/// 列空＝编形事实；站 0x6f66ea73 `test al,al; jns`＝bit7 清即放行）。
pub const NOTIFYQ_MASK_BIT7: u32 = 0x80;
/// 查询掩码 bit27（`test eax,0x8000000` 站 0x6f66ea77）。
pub const NOTIFYQ_MASK_BIT27: u32 = 0x0800_0000;
/// bit16 站 0x6f66ea66。
pub const NOTIFYQ_SITE_BIT16: u32 = 0x6f66_ea66;
/// arg 门站 0x6f66ea6d（`cmp [ebp+8],0`——arg==0 直接放行）。
pub const NOTIFYQ_SITE_ARG: u32 = 0x6f66_ea6d;
/// bit27 站 0x6f66ea77。
pub const NOTIFYQ_SITE_BIT27: u32 = 0x6f66_ea77;

/// C-B19①：FUN_6f66ea60 创建旗查询谓词转录（体 17 条直录；e0250「门＝
/// bit16∧(arg==0∨bit7清∨bit27置)」读法复钉）：flags=[ecx+0x5c] 单位旗域、
/// arg=[ebp+8] 实参。bit16 清 → 0；arg==0 → 1；bit7 清 → 1；
/// 否则 bit27 置 → 1、清 → 0。
#[inline]
pub fn create_flag_query_6f66ea60(flags: u32, arg: i32) -> bool {
    if flags & NOTIFYQ_MASK_BIT16 == 0 {
        return false;
    }
    if arg == 0 {
        return true;
    }
    if flags & NOTIFYQ_MASK_BIT7 == 0 {
        return true; // test al,al; jns（bit7 清）
    }
    flags & NOTIFYQ_MASK_BIT27 != 0
}

/// 通知旗位（[unit+0x20] bit0x40；薄对 or/and 面；与
/// [`ATTACH_GATE_BIT`] 同偏移不同对象——ability+0x20 为挂通知门）。
pub const NOTIFY_FLAG_BIT: u32 = 0x40;
/// 共享通知走查体尾锚 0x6f67fc20（薄对各 2 条 `jmp` 同锚＝共享体沿留）。
pub const NOTIFY_SHARED_TAIL: u32 = 0x6f67_fc20;
/// 通知置位薄对（FUN_6f67ceb0=`or dword [ecx+0x20],0x40`）E8 调用者恰 5 站
/// （含同步宿主 kind1/kind3 臂 0x6f64ca19/0x6f64ca36）。
pub const NOTIFY_SET_CALLERS: [u32; 5] = [
    0x6f41_cb7f,
    0x6f64_ca19,
    0x6f64_ca36,
    0x6f67_2d10,
    0x6f67_31a7,
];
/// 通知清位薄对（FUN_6f67d180=`and dword [ecx+0x20],0xffffffbf`）E8 调用者
/// 恰 6 站（含同步宿主 kind 无关臂 0x6f64c9a8）。
pub const NOTIFY_CLEAR_CALLERS: [u32; 6] = [
    0x6f3f_b447,
    0x6f41_96b5,
    0x6f41_cb94,
    0x6f64_c9a8,
    0x6f67_2d07,
    0x6f67_31b0,
];
/// 'Ablr' 能力建体头段：键 getter 调用站 0x6f3c58a7（call
/// [`FN_ABILITY_KEY_BUILD_B_6F3F7FB0`]）。
pub const ABILITY_CREATE_KEY_SITE: u32 = 0x6f3c_58a7;
/// tag 节点解析站 0x6f3c58b0（call FUN_6f0219f0＝e0239 借出链同形）。
pub const ABILITY_CREATE_TAGRES_SITE: u32 = 0x6f3c_58b0;
/// 借出链调用站 0x6f3c58d1（call [`FN_LEND_CHAIN_CORE_6F1012B0`]；edi=[q+0x54]
/// 站 0x6f3c58d6＝[`LEND_INSTANCE_SLOT`] 消费形）。
pub const ABILITY_CREATE_LEND_SITE: u32 = 0x6f3c_58d1;
/// tag 同判站 0x6f3c58e8（call [`FN_VISITOR_TAG_CMP`]）。
pub const ABILITY_CREATE_TAGCMP_SITE: u32 = 0x6f3c_58e8;
/// 能力建体唯一调用者 0x6f41da3c（∈同步体 [`FN_BUILD_CONSUME_HOST_2`] 缺支）。
pub const ABILITY_CREATE_CALLER: u32 = 0x6f41_da3c;
/// 挂通知体早退门站 0x6f46ddaa（`test byte [ability+0x20],0x40`——置位即
/// jne 0x6f46e079 早退；260 条 ret 4；调用者 52 站）。
pub const ATTACH_GATE_SITE: u32 = 0x6f46_ddaa;
/// 挂通知体门位（[ability+0x20] bit0x40）。
pub const ATTACH_GATE_BIT: u32 = 0x40;
/// 挂通知体 kind 虚调槽（[ability vt+0x1e0] 站 0x6f46ddb8；非零续门）。
pub const ATTACH_VT_KIND_SLOT: u32 = 0x1e0;
/// 挂通知体上下文字段对（[ctx+0x14]/[ctx+0x18]→[ability+0x24/+0x28]；
/// '+agl' 门 sete/cmovne 站 0x6f46de1b/0x6f46de29，缺省双 −1 站 0x6f46de3e）。
pub const ATTACH_CTX_SLOTS: [u32; 2] = [0x14, 0x18];
/// 挂通知体记录槽对（[ability+0x24]/[+0x28]）。
pub const ATTACH_REC_SLOTS: [u32; 2] = [0x24, 0x28];
/// 摘除核门站 0x6f471176（`test byte [ability+0x20],8`——置位跳过 or 支；
/// 204 条 ret 4；调用者 211 站）。
pub const REMOVE_GATE_SITE: u32 = 0x6f47_1176;
/// 摘除核门位（[ability+0x20] bit3=0x8）。
pub const REMOVE_GATE_BIT: u32 = 0x8;
/// 摘除核置位站 0x6f47117d（`or dword [ability+0x20],8`）。
pub const REMOVE_OR_SITE: u32 = 0x6f47_117d;
/// 摘除核订单队列槽（[unit+0x1dc]；`and [+0x1dc],[+0x180]`（+4 相对）−1 门→
/// FUN_6f044150 迭代→[队列 vt+0x1a8] 通知＋cmp esi,edi 跳自）。
pub const REMOVE_QUEUE_SLOT: u32 = 0x1dc;
/// 订单队列迭代原语 FUN_6f044150（体沿留）。
pub const FN_QUEUE_ITER_6F044150: u32 = 0x6f04_4150;
/// 队列元素通知虚槽（[vt+0x1a8] 站 0x6f4711a9/0x6f4711cc）。
pub const REMOVE_QUEUE_NOTIFY_SLOT: u32 = 0x1a8;
/// 同步宿主 `FUN_6f64c990`（0x6f64 单位域；E8 调用者恰 2 站
/// [`SYNC_HOST_CALLERS`]）＝EV3 [`BUILD_SYNC_CALL_SITE`] 0x6f64c9f8 宿主面闭合。
pub const SYNC_HOST_6F64C990: u32 = 0x6f64_c990;
/// 同步宿主 E8 调用者恰 2 站。
pub const SYNC_HOST_CALLERS: [u32; 2] = [0x6f65_362b, 0x6f66_ce67];
/// 同步宿主 kind 虚调槽（call [ability vt+0x368] 站 0x6f64c9d2——非零续门）。
pub const SYNC_KIND_VT_SLOT: u32 = 0x368;
/// kind 缺省回退槽（ecx=[esi+0xe0] 站 0x6f64c9dc；门拦→ecx=[ebp−4]）。
pub const SYNC_KIND_FALLBACK_SLOT: u32 = 0xe0;
/// kind 选择器调用站 0x6f64c9e7（call [`FN_KIND_SELECTOR_6F66EF30`]）。
pub const SYNC_KINDSEL_SITE: u32 = 0x6f64_c9e7;
/// kind==2 sete 站 0x6f64c9f5（`cmp esi,2; sete dl`——dl=FUN_6f41da10 第二参）。
pub const SYNC_SETENL_SITE: u32 = 0x6f64_c9f5;
/// 同步体调用站 0x6f64c9f8（＝[`BUILD_SYNC_CALL_SITE`] 复锚；后接 dec/sub esi
/// 三臂：dec je→kind1 臂 0x6f64ca34／sub esi,2 je→kind3 臂 0x6f64ca25／
/// dec jne→非 {1,2,3} 退出 0x6f64ca3b——kind∈{1,2,3} 臂 call
/// [`FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0`]）。
pub const SYNC_CALL_SITE: u32 = 0x6f64_c9f8;
/// kind1 臂站 0x6f64ca34。
pub const SYNC_KIND1_ARM: u32 = 0x6f64_ca34;
/// kind3 臂站 0x6f64ca25。
pub const SYNC_KIND3_ARM: u32 = 0x6f64_ca25;
/// kind 选择器 `FUN_6f66ef30`（体=[0x6f66ef30,0x6f66ef89) 40 条 ret＝哈希表
/// 查：FUN_6f17a710 哈希→[0x6fbec494]（[`KINDSEL_TABLE_CAP`]）−1 门→
/// [0x6fbec48c]（[`KINDSEL_TABLE_BASE`]）桶→节点键 [ecx]/[ecx+0x14] 命中→
/// 返 [ecx+0x78]；miss 返 0——站窗 H 节）。
pub const FN_KIND_SELECTOR_6F66EF30: u32 = 0x6f66_ef30;
/// kind 表容量槽 0x6fbec494。
pub const KINDSEL_TABLE_CAP: u32 = 0x6fbe_c494;
/// kind 表基址槽 0x6fbec48c。
pub const KINDSEL_TABLE_BASE: u32 = 0x6fbe_c48c;
/// kind 值槽（命中节点 [+0x78] 站 0x6f66ef80）。
pub const KINDSEL_VALUE_SLOT: u32 = 0x78;
/// 同步宿主体 call 表前 10（H 节直录——0x6f67ceb0×2/0x6f67d180×1＝通知薄对
/// 三臂面＋0x6f039860×2 观察格＋0x6f46f440 FindAbility）。
pub const SYNC_HOST_CALL_TABLE: [u32; 10] = [
    0x6f1c_3200,
    0x6f67_d180,
    0x6f61_be20,
    0x6f46_f440,
    0x6f66_ef30,
    0x6f41_da10,
    0x6f03_9860,
    0x6f67_ceb0,
    0x6f03_9860,
    0x6f67_ceb0,
];

// ---- C-B20：借出链闭合注记（EV3「借出函数体静态不可达」翻面） ----

/// 借出解析器 `[mgr+0x10]` 装机体 `FUN_6f02f040`（体=[0x6f02f040,0x6f02f0b7)
/// 51 条 ret；H 节站级；e0211 增补Z 全式逐站复钉）——EV3「静态不可达」注记
/// 翻面闭合：函数体恒在镜像（[`LEND_MANAGER_SLOT`] 0x6fbc5fb0 BSS 无文件
/// 镜像＝装机值属运行期；[`LEND_RESOLVER_OVERWRITE_SITE`] AGILE 初始化覆写
/// 装 0x6f02f040＝e0239 未决①闭合）。
pub const FN_LEND_RESOLVER_6F02F040: u32 = 0x6f02_f040;
/// 解析器缺省槽值 0x6f102450（AGILE 初始化前 [mgr+0x10] 值＝十六分支体）。
pub const LEND_RESOLVER_DEFAULT: u32 = 0x6f10_2450;
/// AGILE 初始化覆写站 0x6f031d31（装 [`FN_LEND_RESOLVER_6F02F040`]）。
pub const LEND_RESOLVER_OVERWRITE_SITE: u32 = 0x6f03_1d31;
/// AGILE 表基址槽 0x6fbb82bc（解析器 mgr 站 0x6f02f04e `mov edi,[0x6fbb82bc]`
/// 读形；e0253 CIpse 域）。
pub const AGILE_TABLE_SLOT: u32 = 0x6fbb_82bc;
/// 解析器 mgr 装载站 0x6f02f04e。
pub const LEND_SITE_MGR: u32 = 0x6f02_f04e;
/// 解析器 hash 站 0x6f02f05d（`call FUN_6f17a710`——键=[ebx+4] fourCC 哈希；
/// 体沿留）。
pub const LEND_SITE_HASH: u32 = 0x6f02_f05d;
/// miss 臂站 0x6f02f09a（[`LEND_SITE_MASK`]（[mgr+0x30]）−1 门或桶空→call
/// [`FN_LEND_MISS_FALLBACK_6F102450`]）。
pub const LEND_SITE_MISS: u32 = 0x6f02_f09a;
/// hit 臂站 0x6f02f0ab（桶链 {+4 hash,+0x18 tag} 命中→call
/// [`FN_LEND_HIT_BODY_6F03A760`]→[`FN_LEND_Q_FREE_POP_6F03A170`] 自由链 pop
/// ＝e0211 增补Z 逐站复钉）。
pub const LEND_SITE_HIT: u32 = 0x6f02_f0ab;
/// 解析器掩码槽（[mgr+0x30]，−1=不过滤门；桶 [mgr+0x28]）。
pub const LEND_SITE_MASK: u32 = 0x30;
/// miss 臂 fallback 体 `FUN_6f102450`（体沿留）。
pub const FN_LEND_MISS_FALLBACK_6F102450: u32 = 0x6f10_2450;
/// hit 臂体 `FUN_6f03a760`（体沿留）。
pub const FN_LEND_HIT_BODY_6F03A760: u32 = 0x6f03_a760;
/// 自由链 pop 原语 `FUN_6f03a170`（装 vt [`LEND_Q_VT`]＝e0211 增补Z；体沿留）。
pub const FN_LEND_Q_FREE_POP_6F03A170: u32 = 0x6f03_a170;
/// 借出 q 对象 vt 0x6f95288c（CAgentBaseAbs；19 槽 +0x00..+0x48；+0x4c 起
/// 'CAgentBase.cpp' 类名串封界）。
pub const LEND_Q_VT: u32 = 0x6f95_288c;
/// q vt slot3(+0xc)=0x6f0f2350（q 槽3 形：FUN_6f109f60→FUN_6f0f2f20→
/// [q+0x50] 写＋FUN_6f0f3160）。
pub const LEND_Q_VT_SLOT3: u32 = 0x6f0f_2350;
/// q vt slot17(+0x44)=0x6f0f3350 **包装体**（call 0x6f0f2f20→[q+0x50]／call
/// 0x6f0f2f00→call 0x6f0f2f30→尾 call [`FN_LEND_EVENT_CORE_6F0F3470`]）＝
/// e0239 未决②/e0211:847「q 槽17=FUN_6f0f3470」读法精化＝虚槽宿主＋委托核
/// 两层（非勘误——坑族 5：断言前先解包装体看委托站）。
pub const LEND_Q_VT_SLOT17: u32 = 0x6f0f_3350;
/// 槽17 委托核＝发事件核 `FUN_6f0f3470`（「以 {句柄,标签} 对 kind=2 发事件」；
/// 包装体尾 call 站 [`LEND_WRAPPER_TAIL_SITE`]）。
pub const FN_LEND_EVENT_CORE_6F0F3470: u32 = 0x6f0f_3470;
/// 包装体尾委托站 0x6f0f337a。
pub const LEND_WRAPPER_TAIL_SITE: u32 = 0x6f0f_337a;
/// 借出实例槽（FUN_6f1012b0 返 q；调用方取实例=[q+0x54]——站 0x6f3c58d6
/// （[`ABILITY_CREATE_LEND_SITE`] 后沿）/FUN_6f0307e0 链同槽）。
pub const LEND_INSTANCE_SLOT: u32 = 0x54;
/// 槽17 事件处理器 `FUN_6f0307e0`（kind2：实例=生成器.槽0()→FUN_6f03aa50⇒
/// [q+0x54]→FUN_6f038110 挂接＝e0239 未决②链；体沿留）。
pub const FN_LEND_EVENT_HANDLER_6F0307E0: u32 = 0x6f03_07e0;

// ---- C-B21：四界同源注记（零新代码；T 原语常量登记） ----

/// 角→世界换算原语 `FUN_6f7203e0`（T(n)=128·(n−256)＝e0250 Agile 矩形与地形
/// 管理器原点同源；体沿留）——[`FN_WORLD_BOUNDS_CORE_6F724E60`] 全体恰 4×
/// call 本体（F 节；[ecx+0xe4]/[ecx+0xe0] 源表 idx/shr 0x17·0xe/and 0x1ff
/// 位场→倒序 16B 矩形装配 [out+0x00..+0x0c]）＝四界 provenance 同源注记
/// （e0298 §326 分派器 edx==0／§582 装载序站 0x6f76ebcc）；产品
/// motion_mapdomain MapDomainRect 同源承载（R38/R43 在库）维持。
pub const FN_ANGLE_TO_WORLD_6F7203E0: u32 = 0x6f72_03e0;

// ---- C-B23：bit15＝玩家 15 位共用定谳（四站复钉＋R152 位级库引） ----

/// 写通路站三件（SetBlightLoc 包装 0x6f1f3f80＝[`blight_slot_mask`] 形复钉）：
/// slot byte 站 0x6f1f3f92（`mov cl,[eax+0x30]`）。
pub const BIT15_WRITE_SLOT_SITE: u32 = 0x6f1f_3f92;
/// 写通路 shl 站 0x6f1f3f9a（`shl dx,cl`——16 位目标 slot≥16 位移出=0）。
pub const BIT15_WRITE_SHL_SITE: u32 = 0x6f1f_3f9a;
/// 写通路 movzx 站 0x6f1f3fa1（`movzx esi,dx`）＝bits0..15=玩家 0..15
/// （bit15=玩家 15 位可达）。
pub const BIT15_WRITE_MOVZX_SITE: u32 = 0x6f1f_3fa1;
/// 清写保留站 0x6f233528（FUN_6f2334f0 `mov ecx,0x8000`＋`and word`——bit15
/// 恒保留＝**玩家 15 腐地不可经清路清除怪癖**）。
pub const BIT15_CLEAR_RETAIN_SITE: u32 = 0x6f23_3528;
/// 噪点避让站 0x6f232347（FUN_6f2322b0 `or word,0x7fff`——bits0..14 显式
/// 避开 bit15）。
pub const BIT15_NOISE_AVOID_SITE: u32 = 0x6f23_2347;
/// 上传强制站 0x6f233dcb（FUN_6f233dc0 mask=u16([+0x3c])|0x8000＝渲染参与位
/// 恒含；e0259 §224 库引）。
pub const BIT15_UPLOAD_FORCE_SITE: u32 = 0x6f23_3dcb;
