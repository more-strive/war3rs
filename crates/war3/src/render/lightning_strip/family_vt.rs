//! 闪电条带·E13ag–E13ar 八族主表实测界（42/43 槽）＋24 共享槽＋18 差异槽＋表尾
//! 首 dword＋IG 表句/类型 ID 表/生命周期与镜像/对象域注记（SPLAT-STRIP-EV7/EV8；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13ag 八族主表实测界＋slot38 登记面（SPLAT-STRIP-EV7 §A/§D；摘要 §4 钉值
//    机械引用；**只登记地址，不按类名推断业务语义**；载体域＝弹道/特效闪电族，另见
//    `fx_env::lightning::RESOLVER_HOST_FAMILIES`） ──

/// 八族主表实测界行（EV7 §4.1 活档直读：逐表反向/前向扫描定界；首槽＝slot0 目标，
/// 末槽＝+0xa4/+0xa8 撤消壳）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyVtTableRow {
    /// 族 RTTI 名（COL TD 通道；槽体语义不按类名推断）。
    pub family: &'static str,
    /// 主表基址（首槽 slot0 目标所在）。
    pub base: u32,
    /// 槽数（7 表恰 42／CMissileDrain 43）。
    pub slots: u32,
    /// 末槽偏移（+0xa4＝41 号槽；Drain +0xa8＝42 号槽）。
    pub last_off: u32,
    /// COL 地址（RTTI CompleteObjectLocator）。
    pub col: u32,
}

/// 八族主表实测界（E13ag/EV7 §4.1）：**7 表恰 42 槽（+0x00..+0xA4）；CMissileDrain
/// 43 槽**（+0xa8＝真槽 0x6f5b6340，体内含 0x6f0434f0／0x6f043700 记录填充调用）。
/// **槽数勘正句：42 槽非 52**——E-0250 行715「52 槽族口径」对本族**不成立**
/// （52 槽属 CMissileBounce 0x6f9ebe4c，E-0250 行469 已勘正），本表以实测端点为准。
/// 槽数机械推导＝(末槽偏移÷4)+1：(0xa4/4)+1=42、(0xa8/4)+1=43。
///
/// **〔E13al/EV8 §3〕CRope 基表句**：CRope vftable `0x6f9b618c`（COL 0x6fa92608，
/// 链 CRope→CAgentWar3→CAgent→CObserver→TRefCnt）＝**41 槽**（+0x00..+0xa0）⇒
/// 八族各 42 槽＝CRope 41 槽继承/覆写＋**新增 slot41（+0xa4）＝族启动体**；Drain
/// 另多 slot42（+0xa8）。**〔E13al/EV8 §3.2〕覆写矩阵分解句**：EV7「24 共享＋
/// 18 差异 129 体」细化＝24 共享槽全部＝CRope 基值（纯继承）；18 差异槽 129 体＝
/// **122 个族覆写体（每体恰属一族）＋7 个 CRope 基值体**（s10 SpiritLink/ForkedLightning、
/// s17 s18 s19 SpiritLink/ForkedLightning、s33 SpiritLink、s35 除 ChainLightning 外
/// 七族、s36 除 Drain/CRopeBase 外六族——**多族同址全为继承，多族共用同一覆写体的
/// 组 0 个**）；连同 Drain 新增 s42，覆写/新增族格共 **123**。
pub const FAMILY_VT_TABLE_ROWS: [FamilyVtTableRow; 8] = [
    FamilyVtTableRow {
        family: "CEffectChainLightning",
        base: 0x6f9c_91c8,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fa9_80b4,
    },
    FamilyVtTableRow {
        family: "CMissileSpiritLink",
        base: 0x6f9e_338c,
        slots: 42,
        last_off: 0xa4,
        col: 0x6faa_04e4,
    },
    FamilyVtTableRow {
        family: "CMissileDrain",
        base: 0x6fa2_0328,
        slots: 43,
        last_off: 0xa8,
        col: 0x6fab_4d50,
    },
    FamilyVtTableRow {
        family: "CMissileForkedLightning",
        base: 0x6fa3_0e58,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_a108,
    },
    FamilyVtTableRow {
        family: "CMissileLightningAttack",
        base: 0x6fa3_c034,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_da24,
    },
    FamilyVtTableRow {
        family: "CMissileManaBurn",
        base: 0x6fa3_f0d0,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_e844,
    },
    FamilyVtTableRow {
        family: "CMissileManaFlare",
        base: 0x6fa3_f1b8,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fab_e948,
    },
    FamilyVtTableRow {
        family: "CRopeBase",
        base: 0x6fa5_09ac,
        slots: 42,
        last_off: 0xa4,
        col: 0x6fac_a490,
    },
];

/// 共享槽谱行（八表同值；slot 号＝偏移÷4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyVtSharedSlot {
    /// 槽偏移。
    pub off: u32,
    /// slot 序号。
    pub slot: u32,
    /// 八表同值目标体。
    pub target: u32,
}

/// 共享槽谱 24 槽（EV7 §4.2 八表同值；含 +0x98 slot38＝共享前驱体
/// `0x6f6b2b50`〔`fx_env::lightning::FN_INSTALL_SLOT_SHARED_PRED`〕）。
pub const FAMILY_VT_SHARED_SLOTS: [FamilyVtSharedSlot; 24] = [
    FamilyVtSharedSlot {
        off: 0x00,
        slot: 0,
        target: 0x6f02_18c0,
    },
    FamilyVtSharedSlot {
        off: 0x08,
        slot: 2,
        target: 0x6f05_6af0,
    },
    FamilyVtSharedSlot {
        off: 0x10,
        slot: 4,
        target: 0x6f05_62e0,
    },
    FamilyVtSharedSlot {
        off: 0x14,
        slot: 5,
        target: 0x6f05_6300,
    },
    FamilyVtSharedSlot {
        off: 0x18,
        slot: 6,
        target: 0x6f03_8eb0,
    },
    FamilyVtSharedSlot {
        off: 0x20,
        slot: 8,
        target: 0x6f03_85c0,
    },
    FamilyVtSharedSlot {
        off: 0x24,
        slot: 9,
        target: 0x6f02_1750,
    },
    FamilyVtSharedSlot {
        off: 0x2c,
        slot: 11,
        target: 0x6f03_8bb0,
    },
    FamilyVtSharedSlot {
        off: 0x30,
        slot: 12,
        target: 0x6f03_8ba0,
    },
    FamilyVtSharedSlot {
        off: 0x40,
        slot: 16,
        target: 0x6f02_1bc0,
    },
    FamilyVtSharedSlot {
        off: 0x50,
        slot: 20,
        target: 0x6f03_9300,
    },
    FamilyVtSharedSlot {
        off: 0x54,
        slot: 21,
        target: 0x6f03_8da0,
    },
    FamilyVtSharedSlot {
        off: 0x5c,
        slot: 23,
        target: 0x6f03_85d0,
    },
    FamilyVtSharedSlot {
        off: 0x60,
        slot: 24,
        target: 0x6f02_1a90,
    },
    FamilyVtSharedSlot {
        off: 0x64,
        slot: 25,
        target: 0x6f02_19d0,
    },
    FamilyVtSharedSlot {
        off: 0x68,
        slot: 26,
        target: 0x6f02_1760,
    },
    FamilyVtSharedSlot {
        off: 0x6c,
        slot: 27,
        target: 0x6f02_1740,
    },
    FamilyVtSharedSlot {
        off: 0x70,
        slot: 28,
        target: 0x6f02_17e0,
    },
    FamilyVtSharedSlot {
        off: 0x74,
        slot: 29,
        target: 0x6f02_17c0,
    },
    FamilyVtSharedSlot {
        off: 0x78,
        slot: 30,
        target: 0x6f6b_6510,
    },
    FamilyVtSharedSlot {
        off: 0x7c,
        slot: 31,
        target: 0x6f6b_78b0,
    },
    FamilyVtSharedSlot {
        off: 0x80,
        slot: 32,
        target: 0x6f4a_88c0,
    },
    FamilyVtSharedSlot {
        off: 0x94,
        slot: 37,
        target: 0x6f4a_f600,
    },
    FamilyVtSharedSlot {
        off: 0x98,
        slot: 38,
        target: 0x6f6b_2b50,
    },
];

/// 差异槽 18 个偏移（EV7 §4.4；八族目标地址见摘要 §4.4 全表，**只登记偏移与
/// 地址谱，不按类名推断业务名**；八族异值全表由探针摘要承载）。
pub const FAMILY_VT_VARYING_SLOT_OFFSETS: [u32; 18] = [
    0x04, 0x0c, 0x1c, 0x28, 0x34, 0x38, 0x3c, 0x44, 0x48, 0x4c, 0x58, 0x84, 0x88, 0x8c, 0x90, 0x9c,
    0xa0, 0xa4,
];

/// 槽 38（+0x98）＝共享前驱体（E13ad/EV7 §4.3）：八表同值 0x6f6b2b50；+0x9c=安装
/// body 壳／+0xa0=NULL 壳（EV6 §C 八族表）；+0xa4=各族撤消副产品体（八表异值）。
pub const FAMILY_VT_SLOT38_SHARED_PRED: u32 = 0x6f6b_2b50;

/// CMissileDrain 43rd 槽目标体（+0xa8 真槽；体内含 0x6f0434f0／0x6f043700 记录填充
/// 调用——其余七族 +0xa8 起是表尾异质数据，见 [`FAMILY_VT_TAIL_FIRST_DWORD`]）。
pub const CM_DRAIN_EXTRA_SLOT_TARGET: u32 = 0x6f5b_6340;

/// 八族表尾首 dword 行（EV7 §4.5：**因族而异，不可统一按「辅表 COL 头」读**；
/// `kind`＝形态分类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyVtTailDword {
    /// 族名。
    pub family: &'static str,
    /// 表尾首 dword 读址（42 槽族 +0xa8／Drain 43 槽 +0xac）。
    pub addr: u32,
    /// 首 dword 值。
    pub value: u32,
    /// 形态分类（COL 头／ASCII 字符串区／其他）。
    pub kind: &'static str,
}

/// 八族表尾首 dword（EV7 §4.5 逐行；addr＝基址+表尾偏移机械推导，value＝摘要
/// §4.5 钉值）：COL 头三族／ASCII 串三族／其他一族／Drain 的表尾在 +0xac（多一槽
/// 后移）。
///
/// **〔E13ak/EV8 §2.3 表尾真身句〕**：EV7「表尾首 dword＝COL 头/ASCII 串/多一槽，
/// 不统一读」由此得完整结构解释——表尾不是「辅表」，是 .rdata 的相邻排布＝
/// 〔可选 C 字符串字面量块（零结尾＋NUL 对齐填充）〕→〔邻类 `InstanceGenerator`
/// 三槽表〕→〔邻类主表〕。逐族：ChainLightning 无串块（尾 IG=CMissileChainLightning
/// ＋主表 50 槽）；SpiritLink 无串块（CBuffSpiritLink＋216 槽）；Drain 无串块
/// （CBuffDrainBonus＋215 槽）；ForkedLightning 串 `"CAbilityForkedLightning"／
/// "CMissileForkedLightning"`（CBuffFrostArmor＋215）；LightningAttack 5 串
/// （CAbilityLocustSwarm＋267）；ManaBurn 3 串含格式串 `"-%d"`（尾 IG=CMissileManaFlare
/// ＋主表 42——与 ManaFlare 表头 IG 表同址互证）；ManaFlare 无串块（CBuffManaFlareAoe
/// ＋215）；CRopeBase `"CRope"／"CRopeBase"`（CDelayedAreaDamage＋30）。其中
/// `"C<族名>"` 串正是该族 slot22 类型名 getter 的返回字面量（[`FAMILY_S7_TYPE_ID`]
/// 邻域语义面）；邻类主表＝邻类范围，只登记不解读。
pub const FAMILY_VT_TAIL_FIRST_DWORD: [FamilyVtTailDword; 8] = [
    FamilyVtTailDword {
        family: "CEffectChainLightning",
        addr: 0x6f9c_9270,
        value: 0x6fa9_8220,
        kind: "COL头 '.?AV?$InstanceGenerator@VCMissileChainLightning@@@@'",
    },
    FamilyVtTailDword {
        family: "CMissileSpiritLink",
        addr: 0x6f9e_3434,
        value: 0x6faa_0650,
        kind: "COL头 '.?AV?$InstanceGenerator@VCBuffSpiritLink@@@@'",
    },
    FamilyVtTailDword {
        family: "CMissileDrain",
        addr: 0x6fa2_03d4,
        value: 0x6fab_4ebc,
        kind: "COL头 '.?AV?$InstanceGenerator@VCBuffDrainBonus@@@@'（+0xac＝43 槽后移）",
    },
    FamilyVtTailDword {
        family: "CMissileForkedLightning",
        addr: 0x6fa3_0f00,
        value: 0x6962_4143,
        kind: "ASCII串数据 'CAbi…'（LE 43 41 62 69）",
    },
    FamilyVtTailDword {
        family: "CMissileLightningAttack",
        addr: 0x6fa3_c0dc,
        value: 0x6962_4143,
        kind: "ASCII串数据 'CAbi…'",
    },
    FamilyVtTailDword {
        family: "CMissileManaBurn",
        addr: 0x6fa3_f178,
        value: 0x6962_4143,
        kind: "ASCII串数据 'CAbi…'",
    },
    FamilyVtTailDword {
        family: "CMissileManaFlare",
        addr: 0x6fa3_f260,
        value: 0x6fab_eb24,
        kind: "COL头 '.?AV?$InstanceGenerator@VCBuffManaFlareAoe@@@@'",
    },
    FamilyVtTailDword {
        family: "CRopeBase",
        addr: 0x6fa5_0a54,
        value: 0x706f_5243,
        kind: "其他 'CRop…'（LE 43 52 6f 70）",
    },
];

// ── E13ak IG 表句＋WSIM 槽号换算句／E13am 类型 ID 表＋记录索引与周期常量句
//    （SPLAT-STRIP-EV8 §2.2/§2.3/§5；登记面不接线） ──

/// **〔E13ak/EV8 §2.2 表头 IG 表句〕**：八族主表基址−0x10 处紧邻一张
/// `InstanceGenerator<F>` 三槽表（COL＝`.?AV?$InstanceGenerator@V<族名>@@@@`），
/// 三槽占 `[igv, igv+0xc)`，其后即主表 COL 指针位；八族 IG 类名逐族断言全对
/// （摘要 §2.2）。逐族表头 IG 表基址＝主表 base−0x10：0x6f9c91b8／0x6f9e337c／
/// 0x6fa20318／0x6fa30e48／0x6fa3c024／0x6fa3f0c0／0x6fa3f1a8／0x6fa5099c
/// （机械推导式＝[`FAMILY_VT_TABLE_ROWS`] base−0x10，八行全数成立）。
/// **〔E13ak/EV8 §2.3 WSIM 槽号换算句〕**：`e0231-wsimsub-ev-static` 普查行以
/// IG 三槽表基址记 `vft=`，其 s17/s18/s19（+0x44/+0x48/+0x4c）实读落在本档主表
/// +0x34/+0x38/+0x3c＝slot13/14/15（**槽号偏 +4**）；八行机械核对成立（e0231 已自注
/// 「generator 小表跨界读」，两档以本换算互指）。
///
/// **〔E13am/EV8 §5.1 s7 类型 ID 表〕**（`mov eax,imm; ret` 6B；字串按 LE/BE 并列
/// 登记，不解释类名字义〔E-0250 口径〕）：八族＋CRope 基类共 9 行；参照同槽同类＝
/// CAgent `'aga+'`（E-0178）/CUnit `'u3w+'`（EV7）。
/// **〔E13am/EV8 §5.3 s34 记录索引字段偏移句〕**：getter 体 `mov eax,[ecx+disp]; ret`
/// 字段偏移因族而异——六族 +0x78、**Drain +0xb4、ManaFlare +0xa0**（勘正 EV7 §A
/// 「s34 取记录 id」的统一偏移读法）；CRope 基值 0x6f49f070＝`or eax,-1; ret` 恒返 −1。
/// **〔E13am/EV8 §5.4 s36 周期覆写句〕**：出参写 DAT_6fb593bc（0x3dcccccd＝0.1f）
/// 六族／Drain 写 DAT_6fbb81d4（0.0f，[`CB_FASTPATH_UNPROVEN_NOTES`] 同址只读定谳）／
/// CRopeBase 0x6f6b3630 39B 按 [this+0x20] bit1 二选一。**〔E13au/EV9 §C s36 业务名
/// 定谳〕＝「0xd01a3 周期事件间隔供给体」**：0.1f 写形六类指令普查 0 站＝编译期常量
/// （SLK 语料非载体〔E13av〕）；s30 基启动尾段注册闭环＝`call [vt+0x90]`
/// （s36(&param_1) 出参＝启动参数块首 dword）→comiss 0.0f 门→注册 this＝[+0x64]
/// CAgentTimer 子对象（FUN_6f043700 首参＝周期块址，E-0213 先例同形）；0xd01a3 全
/// .text 恰 2 站＝注册 0x6f6b6611／基分派 0x6f6b7839→s38 闭环；Drain 0.0f＝不注册
/// 周期事件（周期更新走 s42 以 [this+0xd0] 重订阅 0xd01c3 独立周期源）；CRopeBase
/// bit1＝「缺省周期衰减启用旗」。
/// **〔E13as/EV9 §A s35 业务名定谳〕＝「关联对象型签校验谓词」**：期望值＝
/// CAbilityChainLightning 类型 ID 0x414f636c（LE 'lcOA'）；期望值函数 0x6f4b8930／
/// 虚表体 0x6f4bbaf0 双钉（后者唯一 .rdata dword 引用 0x6f9c8d90→表基 0x6f9c8d74→
/// COL 0x6fa97f98→TD `.?AVCAbilityChainLightning@@`；slot7 偏移 +0x1c 与 s35 体
/// 虚调槽 `call [edx+0x1c]` 对合）；句柄对 [+0xa4]/[+0xa8] 解析对象 s7≠
/// CAbilityChainLightning ID 则真，其余七族＝CRope 基值恒 0。s37 衰减步长＝
/// s35()≠0?12:25（0xfffffff3+0x19 机械形，§5.6）＝**关联对象非 CAbilityChainLightning
/// 型时步长 12，否则 25**。
/// **〔E13at/EV9 §B s10 负结论定谳〕**：s10＝CAgent 系槽10 恒值 getter 族，N 谱
/// {ChainLightning 14/SpiritLink 10〔继承 CRope 基〕/Drain 14/ForkedLightning 10
/// 〔继承 CRope 基〕/LightningAttack 11/ManaBurn 14/ManaFlare 15/CRopeBase 11}；值域
/// 谱 {0（CAgent 基）,10（CRope 基）,11,14,15}；读方三通道全负（[reg+0x28] 全 .text
/// 47 站零命中生命周期 53 体＋47 站逐站甄别＝slot9 转发壳丢返回值与 CStatBar/
/// CHeroLevelBar/CUnitTip UI 条族＋八体零外部 E8/E9＋返回值静态零消费）＝**业务名
/// 静态不可证，不落猜测名**沿留运行期面（EV9 §I.5 对拍观察）。
/// **〔E13av/EV9 §D SLK 语料对照负结论；登记面注记产品不建模〕**：三字段（s10 N 谱／
/// s36 周期 0.1f／s35 期望值 4CC）编译期常量、SLK 非载体（UnitBalance 60 列/
/// UpgradeData 33 列/全库 63 SLK 列名零命中；'lcOA'/'msAA' 单元格零命中；列名扫描
/// 方法＝E-0340EV3 Balance 'type' 列 join 配方借注〔18 相异值普查×12 词位表
/// 10-11/12 命中＝五槽承载自定义 type 词 fourCC 匹配面〕，借注仅指认零落码）。
/// **〔E13aw/EV10 §A s35 A 组 5 站消费面定谳＝TRef 型签门获取形〕**：五站
/// （0x6f421540/0x6f435acf/0x6f44b21f/0x6f459d4a/0x6f4c6e72）字节级同构窗＝
/// `call FUN_6f4b8930→mov edx,[obj]; mov ecx,obj→mov esi/edi,eax→call [edx+0x1c]
/// （slot7）→mov edx,esi/edi; mov ecx,eax→call FUN_6f02fbf0`＝**期望值消费站＝
/// FUN_6f02fbf0 的 edx 实参**（期望值 'lcOA' 0x414f636c）、ecx＝slot7 虚调返回
/// （对象实际类型 ID）；窗内 cmp/test 读站 0＝消费站唯一为 edx 实参装载；**EV9
/// 「伪码未显式消费」＝Ghidra 寄存器实参原型未解析伪影销案（EV9 §E.2）**；语义
/// 对合＝E-0231 FUN_6f0380b0／E-0278 DialogCreate／E-0292 同形底座。五宿主归属
/// （COL 锚通道）：0x6f4c6e10＝CAbilityChainLightning 虚表 slot271（0x6f9c91b0）
/// ＝CAbilityHealingWave 虚表 slot271（0x6fa33644）＝基类共享虚方法未覆写形；
/// 0x6f4214d0 唯一 caller＝FUN_6f454eb0（0x6f45 能力域自由体）；三助手
/// 0x6f435a90/0x6f44b210/0x6f459cf0＝静态全通道零引用（E8/E9/imm32/.rdata/.data/
/// Ghidra callers 六通道）＝运行期触达未决死码候选不裁。域归属＝CAbility 域
/// （rope.s35 校验关联对象∈ChainLightning 型＋能力域以 'lcOA' 门把 rope 装为关联
/// 对象＝双向同一型签门底座）；**产品不建模（登记面）**——battle 线 CAbility 域
/// 消费面归其域窗（'whOA' 类身份已定谳＝CAbilityHealingWave，getter 0x6f5c9260
/// 虚表 slot7）。
/// **〔E13ax/EV10 §E s35 体长记法裁定（EV8 归属窗）〕**：s35 体 0x6f4bf040 实测＝
/// 20 条指令／54B＝[0x6f4bf040, 0x6f4bf076)，ret `c3` 单字节 @0x6f4bf075（EV9 §A
/// 实测一致）；EV8「57B 22条」＝过扫粘连记法（跨体 +3B/+2 条计入）＝**裁定 54B/20
/// 条为准，EV8 原句不动（勘误体例）**；产品侧零 s35 体长锚（grep 实证）＝无写码窗
/// 改动候选。
/// **〔E13ay/EV10 §C EV8 §H3 抽核定谳登记面〕**：operand-hit 复现 3586/416（EV8 §9
/// 值读+比较基+取址总量对合）；直压站（push imm32==&DAT）983→修正参槽（仅 push
/// 计数）＝105 对/631 站（窗未解 352 站）；抽核高频 24 被调方伪码＝目标参写通 0 体
/// （23 零写＋FUN_6f6773f0 param_1＝`*param_1 == DAT_6fbb81d4` 门保护早退体，尾段
/// 引用释放块对常量站不可达）＝覆盖 462/631（73%）；签名对合锚＝FUN_6f043700
/// param_1×37（E-0213 首参＝周期块址）/FUN_6f6b1660 param_2×4（EV8 §C
/// ForkedLightning 缩放系数）/FUN_6f0528b0 param_1×89（读原语）；**余量＝长尾
/// callee＋352 窗未解站沿留归后续取证窗或运行期对拍（抽核集零写通已定谳）**。
/// **〔EV11 §A §H3 长尾 callee 精化清账＝写通核 37 体零命中〕**：长尾口径＝EV10 抽核
/// 集外 (callee,param) 对 76 对/169 站中 ≥2 站 callee **37 体覆盖 142 站/49 对**（最高频
/// FUN_6f043700 param1×37 站＝E-0213 注册体）；写通核 regex 三形（`\*param_N\s*=`／
/// `\*\(param_N[^)]*\)\s*=`／`param_N\[[^\]]*\]\s*=`）带 `(?!=)` 负向断言＝逐体逐对
/// 零命中；在档 0x6f6b1660 param_2 写通 0（EV8 §C 缩放系数实参形互证）。**记法精化＝
/// EV10 G5.4 regex `\s*=` 吞 `==` 比较读形误报勘正候选本窗定谳**（EV10 regex 无
/// `(?!=)`＝比较读形误报为写形；EV10 24 体结果不受影响＝其唯一命中 FUN_6f6773f0 已
/// gate-protected 特判消化）；**门族扩员（FUN_6f6773f0 同族）**＝0x6f64bfb0
/// （`*param_1 == DAT_6fbb81d4`→FUN_6f66e050+return 门保护早退体）/0x6f209f40
/// （`*param_6 == DAT_6fbb81d4` 分支门比较读形）两枚＝非写通；覆盖推进 462（EV10
/// 抽核）＋142（本窗长尾 ≥2 站 37 体）＝**604/631 站（95%）**，余量 **27 站＝27 个
/// 1 站对沿留**（单站对逐个取证成本＞收益；运行期对拍可一并覆盖）。
/// **〔EV11 §B 352 窗未解直压站全量分类闭合〕**：间呼 343＝32 形全 `call [reg(±disp)]`
/// 虚派发谱（`[eax]`×124/`[eax+0x18]`×43/`[eax+0x124]`×41/`[eax+0xec]`×40/
/// `[edx+0x124]`×17/`[eax+0xa0]`×12/`[edx+0x358]`×12/`[edx+0x18]`×9 等＝被调方静态
/// 未知本质不闭合形谱登记，零 CRope 域站＝EV10 §D 负结论维持）＋jmp 前向 8（6 唯一
/// 目标）＋jmp 回边 1＝**尾跳 9 站 resolve 同体对合**（8 前向站与 6 跳转目标逐对容器
/// 相等＋回边站 0x6f10cdd4→0x6f10cd83 同容器 0x6f10cce0；6 目标 head 全非 prologue＝
/// 体内中段站互证）＝本体内分支/回边站非跨体消费，352 站无未定语义站残留。
/// **〔EV11 §C 0x6f7c–0x7d·0x81 域类身份细裁＝CEventTimerEvent〕**：五体
/// 0x6f7c7010/0x6f7d1740/0x6f7d7780/0x6f7d7960/0x6f7d7af0＝**CEventTimerEvent 类虚表
/// 成员**（vtable 基 0x6fa5d8e0；rdata 锚 0x6fa5def8/0x6fa62b50/0x6fa6335c/0x6fa6337c/
/// 0x6fa633bc＝slot390/5276/5791/5799/5815；COL/TD join＝vtable−4→COL sig=0→TD+8
/// `.?AVCEventTimerEvent@@` 零桥定谳）＝s10 两步派发站宿主域；三松散站
/// 0x6f7c7437/0x6f7d4d17 同字节副本（`8b 46 28 85 c0 74 08 8b d7 8b ce 5f 5e ff e0`＝
/// `mov eax,[esi+0x28]; test eax,eax; je +8; …; jmp eax` 尾跳派发形）＋0x6f816cd6
/// 同族前缀变体＝Ghidra not_in_procedure 函数边界盲区登记。**域后续消费归事件域窗＝
/// 产品不建模（登记面）**。
/// **〔EV12 §A §H3 长尾余量 27 个 1 站对逐体写通核＝0＝覆盖 631/631（100%）静态全闭〕**：
/// singles 推导＝EV11 G4.4 余量口径现读复现（105 对−JOB24 对 462 站−长尾 ≥2 站 49 对
/// 142 站/37 体＝**27 个 1 站对/27 站**；callee∉JOB24 且∉≥2 站集）；27 体伪码全在档（在档
/// 复用 7＋本窗 job batch_decompile 20＋resolve 20 站全自容器＝真函数入口）；写通核
/// regex 三形带 `(?!=)` 负向断言逐对零命中（27/27；11 体配对槽零引用＝unused arg 平凡
/// 零写通、16 体有引用全为读形比较/装载/转发）；覆盖推进 462（EV10 抽核 24 体）＋142
/// （EV11 长尾 37 体）＋27（本窗 1 站对 27 体）＝**631/631 站（100%）＝§H3 直压站面
/// 静态全闭**（EV11「95%＋27 个 1 站对沿留」余量句销案；残余＝运行期对拍面 §I.5 归他机）。
/// **〔EV12 §B 广义站台实参交叉核＝DAT 指针参零写通（配对槽漂移封死）〕**：逐站窗口
/// 实参表解码（capstone，DAT push 起至首 call）＝27 站 callee 全对合＋dat_param＝配对槽
/// 27/27 全等（修正参槽公式 npush+1 站级验证＝EV10 G5.2 配对面独立复核）；体内全参
/// 写形扫描＝真写通（写向 DAT 指针参）0；写形命中仅 5 体 6 处全为 param_1 写向调用方
/// 局部缓冲（站台实参形态 reg=eax＝`lea eax,[ebp±x]` 装载后 push＝出参缓冲收常量值
/// 非常量写回＝**值传播**；0x6f03baf0/0x6f47ae90/0x6f4f77c0×2/0x6f546f20/0x6f66a080；
/// 样例站台窗 `push 0x6fbb81d8→param_2 | lea eax,[ebp-4]; push eax→param_1 | call`）；
/// 0x6f11ff20 param_5/param_6 `= DAT_6fbb81d4` 同值传播类（param_5/6＝窗外先行栈参＝
/// 调用方缓冲出参；配对槽 param_3＝&DAT 零写通）；读形用法面＝0x6f11c570
/// `DAT_6fbb81d4 < *pfVar1` 比较＋局部装载×2／0x6f11ff20 `DAT < *param_2`／0x6f5126f0
/// `DAT < *param_2`＋两站 `(&DAT_6fbb81d4,1)` 虚调转传／0x6f514580 `DAT < *param_3`×2／
/// 0x6f52f120 `*param_9 != DAT` 比较＋`FUN_6f685690(&DAT_6fbb81d4,…)` 转传＝常量在
/// 1 站对体内全为比较/装载/转传读形；**转递面沿留登记**＝0x6f66a080 param_2 转递
/// FUN_6f67f7e0（体不在档；EV10/EV11 单层口径同界，转递面归域窗按需）。
/// **〔EV12 §C 门族第三枚＝0x6f6053c0 分支门比较读形（EV11 G4.5 门族扩员续）〕**：
/// `if (*param_3 == DAT_6fbb81d4)` 两分支派发＝真支 FUN_6f61bc20()／假支
/// FUN_6f61bc30(0,0,1,1)→两支汇合 FUN_6f46f440(uVar1,0,0,1,1)→非空 vt+0x358() 早退／
/// 空 FUN_6f5f3be0()/FUN_6f5f3ca0() vt+0x324()→尾 vt+0x354()＋FUN_6f46e090＝分支门
/// 比较读形（比较参 param_3 即配对槽＝门参与站参同参；同 0x6f209f40 形）；门族累计
/// ＝FUN_6f6773f0（param_1）／0x6f64bfb0（param_1）／0x6f209f40（param_6）／
/// **0x6f6053c0（param_3，本窗）**四枚。
/// **登记面不接线**＝产品不建模族对象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyS7TypeIdRow {
    /// 族名（CRope＝基类行）。
    pub family: &'static str,
    /// s7 getter 体地址（`mov eax,imm32; ret` 6B）。
    pub body: u32,
    /// 返回 imm32（4CC；LE/BE 字串并列见摘要 §5.1）。
    pub imm: u32,
}

/// s7 类型 ID getter 八族 4CC 表（EV8 §5.1 逐行钉值；登记面不接线）。
pub const FAMILY_S7_TYPE_ID: [FamilyS7TypeIdRow; 9] = [
    FamilyS7TypeIdRow {
        family: "CEffectChainLightning",
        body: 0x6f4b_c010,
        imm: 0x584f_636c,
    },
    FamilyS7TypeIdRow {
        family: "CMissileSpiritLink",
        body: 0x6f4f_9f20,
        imm: 0x4d73_706c,
    },
    FamilyS7TypeIdRow {
        family: "CMissileDrain",
        body: 0x6f5c_9700,
        imm: 0x4d4e_6472,
    },
    FamilyS7TypeIdRow {
        family: "CMissileForkedLightning",
        body: 0x6f5c_9740,
        imm: 0x4d4e_666c,
    },
    FamilyS7TypeIdRow {
        family: "CMissileLightningAttack",
        body: 0x6f61_e400,
        imm: 0x4d6c_6974,
    },
    FamilyS7TypeIdRow {
        family: "CMissileManaBurn",
        body: 0x6f61_e410,
        imm: 0x4d45_6d62,
    },
    FamilyS7TypeIdRow {
        family: "CMissileManaFlare",
        body: 0x6f61_e420,
        imm: 0x4d6d_666c,
    },
    FamilyS7TypeIdRow {
        family: "CRopeBase",
        body: 0x6f6b_4bd0,
        imm: 0x4d4e_6664,
    },
    FamilyS7TypeIdRow {
        family: "CRope（基类）",
        body: 0x6f6b_4bc0,
        imm: 0x422d_526f,
    },
];
