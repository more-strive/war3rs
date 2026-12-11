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
