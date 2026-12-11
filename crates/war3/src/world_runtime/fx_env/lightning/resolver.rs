//! 闪电管理器·16 宿主→八族 RTTI 全表（RESOLVER_HOST_FAMILIES）与共享谓词站
//! （E13z/E13ac 消费面；2026-12-11 自 `lightning.rs` 外移）。

use super::*;

/// 安装父类族行（EV6 §C 八族 RTTI 全定名：`.rdata` dword 反扫十六站恰八对相邻双槽
/// body@vt+0x9c／NULL@vt+0xa0，回走 vtable 基→COL→TD 得族名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolverHostFamily {
    /// 族 RTTI 名。
    pub rtti: &'static str,
    /// body 安装壳（也是父类 vt+0x9c 槽体）。
    pub body_shell: u32,
    /// NULL 安装壳（父类 vt+0xa0 槽体）。
    pub null_shell: u32,
    /// body 槽址（vt+0x9c）。
    pub body_slot: u32,
    /// NULL 槽址（vt+0xa0）。
    pub null_slot: u32,
    /// COL 地址。
    pub col: u32,
}

/// 八族族表（全为弹道/特效闪电族＝CMissile 族域 E-0250 行715 在档；槽偏移
/// +0x9c/+0xa0 八表全对合＝共享基类安装/撤销槽对）。
pub const RESOLVER_HOST_FAMILIES: [ResolverHostFamily; 8] = [
    ResolverHostFamily {
        rtti: "CEffectChainLightning",
        body_shell: 0x6f4cb_340,
        null_shell: 0x6f4d_2880,
        body_slot: 0x6f9c_9264,
        null_slot: 0x6f9c_9268,
        col: 0x6fa9_80b4,
    },
    ResolverHostFamily {
        rtti: "CMissileSpiritLink",
        body_shell: 0x6f503_c30,
        null_shell: 0x6f508_e20,
        body_slot: 0x6f9e_3428,
        null_slot: 0x6f9e_342c,
        col: 0x6faa_04e4,
    },
    ResolverHostFamily {
        rtti: "CMissileDrain",
        body_shell: 0x6f5d_6ac0,
        null_shell: 0x6f5d_c220,
        body_slot: 0x6fa2_03c4,
        null_slot: 0x6fa2_03c8,
        col: 0x6fab_4d50,
    },
    ResolverHostFamily {
        rtti: "CMissileForkedLightning",
        body_shell: 0x6f5d_6ae0,
        null_shell: 0x6f5d_c240,
        body_slot: 0x6fa3_0ef4,
        null_slot: 0x6fa3_0ef8,
        col: 0x6fab_a108,
    },
    ResolverHostFamily {
        rtti: "CMissileLightningAttack",
        body_shell: 0x6f629_a90,
        null_shell: 0x6f62f_510,
        body_slot: 0x6fa3_c0d0,
        null_slot: 0x6fa3_c0d4,
        col: 0x6fab_da24,
    },
    ResolverHostFamily {
        rtti: "CMissileManaBurn",
        body_shell: 0x6f629_ab0,
        null_shell: 0x6f62f_530,
        body_slot: 0x6fa3_f16c,
        null_slot: 0x6fa3_f170,
        col: 0x6fab_e844,
    },
    ResolverHostFamily {
        rtti: "CMissileManaFlare",
        body_shell: 0x6f629_ad0,
        null_shell: 0x6f62f_550,
        body_slot: 0x6fa3_f254,
        null_slot: 0x6fa3_f258,
        col: 0x6fab_e948,
    },
    ResolverHostFamily {
        rtti: "CRopeBase",
        body_shell: 0x6f6b_8460,
        null_shell: 0x6f6b_9a50,
        body_slot: 0x6fa5_0a48,
        null_slot: 0x6fa5_0a4c,
        col: 0x6fac_a490,
    },
];
/// 安装协议（EV6 §C 壳视角＋**E13ad/EV7 §1.3 安装体定谳**）：宿主壳 `mov ecx,[this+off]`
/// →`cmp −1` 缺省门→`call FUN_6f76f5a0`；安装体实参协议＝**(ecx=记录索引, edx=回调体/
/// NULL, 栈=父对象 this)**（栈参机械推导：push 序 [父this]→[edx]→[ecx]→callee 视角
/// [ebp+8]=最后 push 的 ecx＝记录索引、[ebp+0xc]=edx＝回调、[ebp+0x10]=父 this＝ctx，
/// 与 [`FN_ASSEMBLE_INDEXED`] `mov esi,[ebp+0x10]` 转录对合）；off∈{0x78,0xb4,0xa0}＝
/// 父对象目标句柄域；壳零 E8 caller＝**壳本身是父类 vt 槽体**（不是调用面）；
/// 装配体写 {+0x88=ctx,+0x84=callback} 双域。
pub const PANEL_INSTALL_OFFSETS: [u32; 3] = [0x78, 0xb4, 0xa0];
/// 八表 body 槽共享前驱 `0x6f6b2b50`（**E13ad/EV7 §A slot38 语义定谳＝按记录 id 的
/// 索引色衰减/夹取更新体**，93B 实体 [0x6f6b2b50,0x6f6b2bad)＝八族 vt+0x98 slot38）；
/// EV6 §G1「体未转录/撤销基座推定」销案。载体形态＝纯 vtable 槽体（E8/E9 直接调用
/// **零站**；dword 引用恰 9 站全 .rdata＝CRope@@ 基表 0x6f9b618c+0x98＋八族主表 +0x98，
/// 见 [`SHARED_PRED_DWORD_REFS`]；逐站见 [`SHARED_PRED_STATIONS`]）。
pub const FN_INSTALL_SLOT_SHARED_PRED: u32 = 0x6f6b_2b50;

// ── E13ad 共享前驱体＋安装体全形（SPLAT-STRIP-EV7 §A 摘要钉值机械引用；登记面） ──

/// 共享前驱体逐站行（EV7 §1.1 逐 pin；体尾 0x6f6b2bac `c3`，0x6f6b2bad..af int3 填充）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedPredStation {
    /// 站址。
    pub station: u32,
    /// 字节钉（摘要 §1.1 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站语义。
    pub role: &'static str,
}

/// 共享前驱体（slot38）逐站：取 id→−1 门→settle→取字节量→负差夹零→sister 壳回写。
pub const SHARED_PRED_STATIONS: [SharedPredStation; 11] = [
    SharedPredStation {
        station: 0x6f6b_2b5a,
        bytes: "ff9088000000",
        role: "call [vt+0x88]＝slot34 取记录 id",
    },
    SharedPredStation {
        station: 0x6f6b_2b62,
        bytes: "83ffff",
        role: "cmp edi,-1 缺省门（id 无效直接出）",
    },
    SharedPredStation {
        station: 0x6f6b_2b67,
        bytes: "8d55fc",
        role: "lea edx,[ebp-4]（局部槽出参）",
    },
    SharedPredStation {
        station: 0x6f6b_2b6a,
        bytes: "c745fc00000000",
        role: "mov [ebp-4],0（出参预置）",
    },
    SharedPredStation {
        station: 0x6f6b_2b73,
        bytes: "e868b30b00",
        role: "call FUN_6f76dee0（settle 站，rel32 +0xbb368）",
    },
    SharedPredStation {
        station: 0x6f6b_2b7c,
        bytes: "8b8094000000",
        role: "mov eax,[vt+0x94]＝slot37",
    },
    SharedPredStation {
        station: 0x6f6b_2b82,
        bytes: "ffd0",
        role: "call eax（取字节量）",
    },
    SharedPredStation {
        station: 0x6f6b_2b8b,
        bytes: "2bc8",
        role: "sub ecx,eax（现值字节−slot37 返量）",
    },
    SharedPredStation {
        station: 0x6f6b_2b92,
        bytes: "0f48c8",
        role: "cmovs ecx,eax＝负差夹零",
    },
    SharedPredStation {
        station: 0x6f6b_2b95,
        bytes: "884dff",
        role: "mov [ebp-1],cl（夹取后字节）",
    },
    SharedPredStation {
        station: 0x6f6b_2ba2,
        bytes: "e8d9c90b00",
        role: "call FUN_6f76f580（sister 壳回写，rel32 +0xbc9d9）",
    },
];
/// 共享前驱体 settle 体 `FUN_6f76dee0`（记录取色链；实参 (id, &localslot)）。
pub const FN_SHARED_PRED_SETTLE: u32 = 0x6f76_dee0;
/// 共享前驱体 dword 引用九站全 .rdata（EV7 §1.2：E8/E9 直接调用零站＝纯槽体；
/// 首站＝CRope@@ 基表 0x6f9b618c+0x98，余八站＝八族主表 +0x98）。
pub const SHARED_PRED_DWORD_REFS: [u32; 9] = [
    0x6f9b_6224,
    0x6f9c_9260,
    0x6f9e_3424,
    0x6fa2_03c0,
    0x6fa3_0ef0,
    0x6fa3_c0cc,
    0x6fa3_f168,
    0x6fa3_f250,
    0x6fa5_0a44,
];
/// CRope@@ 基 vtable（共享前驱体 dword 引用首站所指；0x6f9b6224=基表+0x98）。
pub const VT_CROPE_BASE: u32 = 0x6f9b_618c;
/// 安装体 `FUN_6f76f5a0`（24B [0x6f76f5a0,0x6f76f5b8)，ret 4）**全调用形**：
/// `push [ebp+8]`（父 this→第三栈参）→`push edx`（回调体/NULL）→`push ecx`（记录索引）
/// →`call [`[`FN_LIGHTNING_MGR_GETTER`]`]`（TLS 单例管理器 getter）→`mov ecx,eax`→
/// `call [`[`FN_ASSEMBLE_INDEXED`]`]`（索引式装配体）→`ret 4`。
/// **实参协议＝(ecx=记录索引, edx=回调体/NULL, 栈=父对象 this)**（EV7 §1.3 定谳；
/// EV6 §C 壳视角「ecx=目标句柄 [this+off]」为宿主壳层读法，两读法对合＝字段值即
/// 记录索引）。
pub const FN_INSTALL_SLOT_BODY: u32 = 0x6f76_f5a0;
/// 安装体逐站（EV7 §1.3 逐 pin）。
pub const ST_INSTALL_BODY_PUSH_CTX: u32 = 0x6f76_f5a3;
pub const ST_INSTALL_BODY_PUSH_EDX: u32 = 0x6f76_f5a6;
pub const ST_INSTALL_BODY_PUSH_ECX: u32 = 0x6f76_f5a7;
pub const ST_INSTALL_BODY_GETTER_CALL: u32 = 0x6f76_f5a8;
pub const ST_INSTALL_BODY_MOVECX: u32 = 0x6f76_f5ad;
pub const ST_INSTALL_BODY_ASM_CALL: u32 = 0x6f76_f5af;
pub const ST_INSTALL_BODY_RET: u32 = 0x6f76_f5b5;
/// TLS 单例常量体 `FUN_6f770f50`（6B `mov eax,0x6fbee150; ret`）＋单例址。
pub const FN_TLS_SINGLETON_CONST: u32 = 0x6f77_0f50;
pub const ADDR_TLS_MANAGER_SINGLETON: u32 = 0x6fbee_150;
/// 管理器惰建 ctor `FUN_6f879fa0`（逐 dword 清零 [ecx+0x00..+0x2c]＝12 dword；
/// 分配 0x30 站 0x6f120628、'new' 标签 0x6f952094）。
pub const FN_MANAGER_LAZY_CTOR: u32 = 0x6f87_9fa0;
/// 索引式装配体 `FUN_6f87b200`（36B，ret 0xc＝3 栈参）逐站（EV7 §1.5）：
/// `mov esi,[ebp+0x10]`（ctx＝父 this）→`mov eax,[ecx+eax*4]`（索引取记录，基址
/// [ecx+8]→表）→**`mov [eax+0x88],esi`**（回调 ctx）＋**`mov [eax+0x84],edx`**
/// （回调体）→`ret 0xc`。装配体双域句＝{+0x88=ctx,+0x84=callback}（与条带提交体
/// 分派站读域对合＝`render::lightning_strip` `ST_CTX_LOAD`/`ST_CALLBACK_LOAD`）。
pub const ST_ASM200_CTX_LOAD: u32 = 0x6f87_b20d;
/// 索引式 Color setter `FUN_6f87b1e0`（22B，ret 8）写站 `0x6f87b1ef`
/// （`mov [ecx+0x38],eax`＝记录 +0x38 色域写＝[`FN_COLOR_SETTER_INDEXED`] 复核）。
pub const ST_COLOR_SETTER_INDEXED_WRITE: u32 = 0x6f87_b1ef;
/// sister 壳 `FUN_6f76f580` E8 全谱恰 2 站（EV7 §1.6）：0x6f1f5e76（他域）＋
/// **0x6f6b2ba2＝共享前驱体末站**（本域；壳体 [0x6f76f580,0x6f76f59c) 28B）。
pub const SISTER_SHELL_E8_CALLERS: [u32; 2] = [0x6f1f_5e76, 0x6f6b_2ba2];

/// resolver 16 宿主域表（EV5 §6.1；E8 caller 全 0＝安装面非调用面；域锚＝
/// [`RESOLVER_HOST_DAMAGE_DOMAIN`] 内 3×push [`ADDR_WIDGET_DAMAGE_DATA_NAME`]；
/// **EV6 §C 归类定谳**＝16 宿主全落八族＝弹道/特效闪电族全表，EV5「域归类登记不越证」
/// 销案）。
///
/// **〔E13al/EV8 §6.3 s39/s40 宿主归属句〕**：EV6「回调目标 16 站 edx 源表
/// {0x6f6b7310×6／NULL×8／0x6f6246f0／0x6f624870}」的宿主就此闭合＝**八族×
/// （s39 安装回调体＋s40 卸装回调体）**——16 行 host 地址与 EV8 §6.3 逐行对合
/// （0x6f4cb340=s39 E·ChainLightning／0x6f4d2880=s40 同族／…／0x6f6b9a50=s40
/// CRopeBase）；s39 全形＝`[this+记录索引字段]≠−1 → push this；edx=族回调体；
/// ecx=记录索引；call FUN_6f76f5a0`（edx 源 0x6f6b7310×6 族／0x6f6246f0=
/// LightningAttack／0x6f624870=ManaFlare）；s40 同形 `push 0; xor edx,edx`＝NULL×8；
/// 实参协议 (ecx=记录索引, edx=回调体/NULL, 栈=父 this) 与 EV7 §A 安装体三参协议
/// 逐字对合。行内 `note` 的「含宿主」界＝s39/s40 所在的上层函数（EV5 机械面维持）；
/// 16 站安装站址＝[`STRIP_CALLBACK_TARGET_STATIONS`] 对应行（mov/xor 后继站）。
pub const RESOLVER_HOST_TABLE: [ResolverHostRow; 16] = [
    ResolverHostRow {
        host: 0x6f4cb_340,
        station: 0x6f4cb_350,
        note: "22B 小壳；串锚=[]",
        family: "CEffectChainLightning",
    },
    ResolverHostRow {
        host: 0x6f4d_2880,
        station: 0x6f4d_288c,
        note: "含宿主 0x6f4d2740..864 292B；串锚=[]",
        family: "CEffectChainLightning",
    },
    ResolverHostRow {
        host: 0x6f503_c30,
        station: 0x6f503_c40,
        note: "22B 小壳；串锚=[]",
        family: "CMissileSpiritLink",
    },
    ResolverHostRow {
        host: 0x6f508_e20,
        station: 0x6f508_e2c,
        note: "含宿主 0x6f508540..b7d 1597B；串锚=[]",
        family: "CMissileSpiritLink",
    },
    ResolverHostRow {
        host: 0x6f5d_6ac0,
        station: 0x6f5d_6ad3,
        note: "25B 小壳；串锚=[]",
        family: "CMissileDrain",
    },
    ResolverHostRow {
        host: 0x6f5d_6ae0,
        station: 0x6f5d_6af0,
        note: "22B 小壳；串锚=[]",
        family: "CMissileForkedLightning",
    },
    ResolverHostRow {
        host: 0x6f5d_c220,
        station: 0x6f5d_c22f,
        note: "含宿主 0x6f5dc110..1e5 213B；串锚=[]",
        family: "CMissileDrain",
    },
    ResolverHostRow {
        host: 0x6f5d_c240,
        station: 0x6f5d_c24c,
        note: "同域双安装宿主（含宿主同 0x6f5dc110..1e5）；串锚=[]",
        family: "CMissileForkedLightning",
    },
    ResolverHostRow {
        host: 0x6f629_a90,
        station: 0x6f629_aa0,
        note: "含宿主 0x6f628c40..ce3 163B；串锚=[]",
        family: "CMissileLightningAttack",
    },
    ResolverHostRow {
        host: 0x6f629_ab0,
        station: 0x6f629_ac0,
        note: "同域三连安装宿主之一；串锚=[]",
        family: "CMissileManaBurn",
    },
    ResolverHostRow {
        host: 0x6f629_ad0,
        station: 0x6f629_ae3,
        note: "同域三连安装宿主之一；串锚=[]",
        family: "CMissileManaFlare",
    },
    ResolverHostRow {
        host: 0x6f62f_510,
        station: 0x6f62f_51c,
        note: "三小壳之一 18B；串锚=[]",
        family: "CMissileLightningAttack",
    },
    ResolverHostRow {
        host: 0x6f62f_530,
        station: 0x6f62f_53c,
        note: "三小壳之一 18B；串锚=[]",
        family: "CMissileManaBurn",
    },
    ResolverHostRow {
        host: 0x6f62f_550,
        station: 0x6f62f_55f,
        note: "三小壳之一 18B；串锚=[]",
        family: "CMissileManaFlare",
    },
    ResolverHostRow {
        host: 0x6f6b_8460,
        station: 0x6f6b_8470,
        note: "widget 伤害数据域（含宿主 [RESOLVER_HOST_DAMAGE_DOMAIN] 183B＝3×push 0x6fbb1e7c）",
        family: "CRopeBase",
    },
    ResolverHostRow {
        host: 0x6f6b_9a50,
        station: 0x6f6b_9a5c,
        note: "含宿主 0x6f6b9940..a62 290B；串锚=[]",
        family: "CRopeBase",
    },
];
/// `.?AUWidgetDamageData@@` 型名串 `0x6fbb1e7c`（活档直读＝resolver 宿主域锚）。
pub const ADDR_WIDGET_DAMAGE_DATA_NAME: u32 = 0x6fbb_1e7c;
/// widget 伤害数据域含宿主 `0x6f6b81c0`（[0x6f6b81c0..277) 183B；内含安装宿主
/// [`RESOLVER_HOST_TABLE`] 0x6f6b8460 行）。
pub const RESOLVER_HOST_DAMAGE_DOMAIN: u32 = 0x6f6b_81c0;

// ── E13an 生命周期闭环／E13ao 镜像对／E13ap 对象域（SPLAT-STRIP-EV8 §6/§7/§8；
//    登记面注记，产品不建模族对象——消费面＝句级转录，值以摘要 §6–§8 为准） ──

/// **〔E13an/EV8 §6 回调族生命周期注记（启动→注册→分派→取消→结束站序句）〕**
/// 五句＝族对象生命周期闭环全链（登记面不建模；事件码/地址钉值见摘要 §6）。
pub const FAMILY_LIFECYCLE_NOTES: [&str; 5] = [
    "**启动 s41（八族新增槽，153–490B）**：公共骨架＝基启动 s30→建闪电记录臂（FUN_6f3ec510／FUN_6f3ec470／FUN_6f3ec710→FUN_6f76d4b0〔AddLightningEx 层 FUN_6f764610，EV4 在档〕）返回索引写记录索引字段→≠−1 则 this->s39() 装回调→FUN_6f043700 注册族码（0xd01d2＝结算时刻、0xd01d3＝结束时刻；参数形随族，Drain 按两浮点参是否 0.0f 决定注册或立即执行）",
    "**基启动 s30＝FUN_6f6b6510 279B**：[this+0x20]=0→解析两对象句柄对（FUN_6f037350＋'lga+' 门→obj+0x14/+0x18）写 +0x24/+0x28 与 +0x30/+0x34→拷参 +0x3c/+0x40→三个 FloatMini（+0x44/+0x4c/+0x54）赋值→+0x5c/+0x60→旗 +0x20|=1（次参非零）→this->s36(首参)（周期覆写）→`0.0f < 首参` 则 FUN_6f043700(首参, 0xd01a3, this, 1, 0) 注册周期事件 0xd01a3",
    "**分派 s3（fire 经 node 虚调槽3）**：`0xd01d2→this->s33()`（结算）；`0xd01d3→X() 后 this->s23()`；其余→CRope 基处理 FUN_6f6b7830（其内 0xd01a3→s38＝[`FN_INSTALL_SLOT_SHARED_PRED`] 周期更新）——族分派码 ChainLightning/ManaBurn/CRopeBase {0xd01d2,0xd01d3}／SpiritLink/LightningAttack {0xd01d3}／ForkedLightning {0xd01a0,0xd01d3}／ManaFlare {0xd01a4,0xd01d2,0xd01d3}／Drain 为 switch（基码 0xd01a4、界 0x2f、字节索引表 0x6f5d2828、跳转表 0x6f5d2814 五目标全体内，含 0xd01c3→s42）",
    "**取消 s13**＝CRope 基取消 FUN_6f6b34e0（FUN_6f038610＋对 [+0x64] 定时器注销 FUN_6f0434f0〔E-0213〕）→注销×N→尾跳/call 族结束体 X——注销计数＝注册数对偶（SpiritLink/ForkedLightning/LightningAttack 各 1；ChainLightning/CRopeBase/ManaBurn 各 2；Drain 3；ManaFlare 2）；s42（Drain 第 43 槽 0x6f5b6340 59B）＝重订阅体：注销→以 [this+0xd0] 为周期注册 0xd01c3",
    "**结束 X（八族各一，34–43B 全同构）**：`[this+记录索引字段]≠−1 → this->s40() → FUN_6f76f000(ecx=记录索引)〔取管理器→FUN_6f87a930 移除闪电记录〕→ [this+记录索引字段]=−1`——s15 卸离末站同站语义复位 −1",
];

/// **〔E13ao/EV8 §7 镜像对与转储注记（登记面，产品不建模）〕**四句＝s14/15 内嵌
/// 子对象布局＋s17 转储组成＋s18/19 序列化镜像＋版本门形。
pub const FAMILY_MIRROR_NOTES: [&str; 4] = [
    "**s14 挂接／s15 卸离镜像**：CRope 基挂接 FUN_6f6b87e0 62B（FUN_6f0390d0→循环订阅 0xd0000..<0xd0400 共 1024 码〔经 s20，实参 0x400〕→[this+0x64] 子对象 vt+0x20）；基卸离 FUN_6f6b6bf0 76B（FUN_6f038c60→s21 同码域注销→FUN_6f2f20e0()>0x177f 时 [this+0x64] 子对象 vt+0x24）；族层追加转发内嵌子对象（同 vdisp）：ChainLightning/CRopeBase +0x7c、+0x90；ManaBurn +0x84、+0x98；ManaFlare +0x78、+0x8c；Drain +0x78、+0x8c、+0xa0；SpiritLink/ForkedLightning/LightningAttack 仅 +0x7c；s15 末站把 s34 记录索引字段复位 −1",
    "**s17 调试转储组成**：CRope 基转储 FUN_6f4a3a30 106B 序列 `IRRIIFFFII`（I=IntMini FUN_6f039810／R=RefMini FUN_6f043ff0〔串 \"[RefMini]\"／\"    t[%u] b[%u]\"〕／F=FloatMini FUN_6f03ac00）；族覆写在基转储前后插桩（ChainLightning BRRII／Drain BRIIF／LightningAttack·CRopeBase BR／ManaBurn BRFII／ManaFlare BRIIIF；SpiritLink/ForkedLightning 继承基体）",
    "**s18 写出／s19 读入存档序列化镜像**（逐族字段集机械全等）：无条件字段（s18 源读出↔s19 写目标，8 字节存储展开）＋版本门字段（s18 lea 取址↔s19 lea/add·sub 取址）双集全等；FloatMini 在 s18 读出值域（对象址+4）、s19 以对象址调 `vt[0]` 赋值；SpiritLink/ForkedLightning 的 s18/s19＝CRope 基体本身（14 域）；ChainLightning 门字段 +0xbc/+0xc0；ManaBurn 门字段 +0x7c/+0x80",
    "**版本门形**：`DAT_6fbe4374＝{版本 6000, −1, 字段指针}`（分配携 \"…/CSaveGame.h\" 行 0x9d），`6000<=FUN_6f2f20e0()`（store 存档版本号〔E-0319〕）才写/读",
];

/// **〔E13ap/EV8 §8 对象域注记（构造链句＋布局句；登记面，产品不建模）〕**四句＝
/// IG 三槽语义＋八族构造链＋CRope 构造体字段初值＋布局对合。
pub const FAMILY_OBJECT_DOMAIN_NOTES: [&str; 4] = [
    "**InstanceGenerator<F> 三槽表语义**（表头 8＋表尾 8 计 16 行，ManaBurn 表尾与 ManaFlare 表头同址实 15 张）：s0 创建实例〔取分配器→按 RTTI 名分配 FUN_6f04d150〔CDataAllocator::Allocate，E-0017/E-0055〕→构造〕；s1 销毁实例〔vt[1](0) 析构→FUN_6f04d1f0 归还池〕；s2 清空池〔携类 RTTI 名调 FUN_6f04d0f0 整池释放〔E-0226〕〕",
    "**八族构造链**：A 形（6 族）＝SEH 框〔取值体（`mov eax,分配器静态实例; ret` 6B）→`push −2; push 类 RTTI 名; push 0; lea ecx,[eax+4]; call FUN_6f04d150`→`test esi,esi; mov ecx,esi; call ctor`〕；B 形（SpiritLink/ForkedLightning）＝16B 短体〔push 0; call 取值体; lea ecx,[eax+4]; call 创建包装体〕，包装体内分配→ctor（＝CRope 构造体 FUN_6f48e4f0）→内联字段初始化；ctor 地址表：ChainLightning 0x6f48d740／SpiritLink·ForkedLightning 0x6f48e4f0／Drain 0x6f59dce0／LightningAttack 0x6f5fbca0／ManaBurn 0x6f5fbd40／ManaFlare 0x6f5fbe40／CRopeBase 0x6f6ae660；分配器静态实例表：0x6fbe82fc/0x6fbe8f0c/0x6fbeab44/0x6fbeb3b8/0x6fbeb9f0/0x6fbebb74/0x6fbebb8c/0x6fbed2d4",
    "**CRope 构造体 FUN_6f48e4f0 283B 字段初值表**：+0x00 CAgent vt→CRope vt；−1 哨兵句柄域 +0x0c/+0x10、+0x24/+0x28、+0x30/+0x34；三枚 FloatMini +0x44/+0x4c/+0x54（vftable 0x6f96fd80，值域 +0x48/+0x50/+0x58 初值＝DAT_6fbb81d4 经寄存器装载＝0.0f）；CAgentTimer +0x64（vftable 0x6f95254c〔E-0231〕）；族层字段（vftable 写站＋初值）逐族见摘要 §8.3，内嵌对象布局与 s14/15 转发目标逐族对合",
    "**记录索引字段不在任何构造体初始化站内**（写方＝启动体 s41；读法＝s34 getter 偏移因族而异，见 `render::lightning_strip` FAMILY_S7_TYPE_ID 邻域记录索引句）",
];

// ── E13q 噪声填充体逐指令锚（SPLAT-STRIP-EV4 §E；注记面，行为零改动） ──

/// 闪电域 BSS RNG 状态体 `0x6fbf16a0`（EV4 §E 新锚：填充体三轴抖动 [`FN_NOISE_RNG_NEXT`]
/// 三调共用 ecx=0x6fbf16a0；＝E12 六槽归属定谳的闪电专用槽同址）。
pub const ADDR_SEGMENT_RNG_SLOT: u32 = 0x6fbf_16a0;
/// RNG 步进体 `FUN_6f199400`（填充体调用普查恰 3＝三轴各一）。
pub const FN_NOISE_RNG_NEXT: u32 = 0x6f19_9400;
/// (double)(unsigned) 修正表 `0x6f9517c0`（双精度二元 {0.0@+0, 2^32@+8}；`shr
/// ecx,0x1f` 逻辑移@0x6f87a4ad＋`addsd [ecx*8+表]`@0x6f87a4b5/0x6f87a60e＝无符号
/// 惯用法；Ghidra 伪码 `[-(i>>31)]` 显示形 vs 字节逻辑移正向索引＝修正表读法以
/// 字节为准〔EV4 §F6 勘正候选〕）。
pub const ADDR_DOUBLE_CORRECTION_TABLE: u32 = 0x6f95_17c0;
/// 2.0f 常量 `[0x6f95ad98]`（段数式 +2.0f 站 0x6f87a485＋抖动对称轴 2.0f−x 双用）。
pub const ADDR_F32_2_0: u32 = 0x6f95_ad98;
/// 容器 resize 体 `FUN_6f0d3620`（填充体调用恰 1＝resize(点数)＝trunc(len/ASL+2)+1；
/// 条带面同族引用＝EV4 §3.4 GL 绘制提交增容门）。
pub const FN_NOISE_RESIZE: u32 = 0x6f0d_3620;
/// 截断助手 `FUN_6f7712e0`（FONT-W2 在档；填充体段数截断站 0x6f87a48d 调用恰 1；
/// inf/NaN 支返 EAX=0＝E9c 病态面在档）。
pub const FN_TRUNC_HELPER: u32 = 0x6f77_12e0;

/// `CLightningInfo`（`vt = 0x6fa5a6ec`）单行记录。
#[derive(Debug, Clone, PartialEq)]
pub struct LightningDataRow {
    pub name: String,
    pub comment: String,
    pub dir: String,
    pub file: String,
    /// `Dir + "\\" + file`（当 `file` 非空；`Dir == ""` 仍拼 `"\\"`）；`file` 缺失则 `None`。
    pub texture_path: Option<String>,
    pub avg_seg_len: f32,
    pub width: f32,
    /// `+0x28` ARGB dword（各列低字节：`A<<24|R<<16|G<<8|B`）。
    pub color: u32,
    pub noise_scale: f32,
    pub tex_coord_scale: f32,
    pub duration: f32,
    /// `+0x54` 有效旗（SLK 命中为 `true`，兜底为 `false`）。
    pub valid: bool,
}
