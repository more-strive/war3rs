//! 闪电管理器·E13k/E13l 锚键（颜色/噪声/宽度 setter 族/回调体界/RTTI 标签/快路站表；
//! SPLAT-STRIP-EV3 §B/§F 摘要钉值；2026-12-11 自 `lightning.rs` 外移）。

// ── E13k/E13l 引擎锚（SPLAT-STRIP-EV3 §B/§F 摘要钉值机械引用；注记面，产品零建模） ──

/// 条带尾段通道 1 消费站 `0x6f87b057`（`movzx eax,byte [esi+0x3b]`＝A 字节→通道 1，
/// 随后 `C1 E0 18` shl 0x18＝A<<24 位型对合；EV3 §6.1/§F）。
pub const ST_STRIP_COLOR_ALPHA_BYTE: u32 = 0x6f87_b057;
/// 条带尾段通道 2 消费站 `0x6f87b06d`（`mov eax,[esi+0x38]`＝全色 ARGB→通道 2）。
pub const ST_STRIP_COLOR_FULL: u32 = 0x6f87_b06d;
/// 记录级 color getter `FUN_6f87a730`（`*out=[rec+0x38]`）。
pub const FN_COLOR_GETTER_REC: u32 = 0x6f87_a730;
/// 索引级 color getter `FUN_6f87a740`（`[mgr+8][idx]`→[rec+0x38]；GetLightningColor*
/// 共享读核）。
pub const FN_COLOR_GETTER_INDEXED: u32 = 0x6f87_a740;
/// 记录级双 setter `FUN_6f87b1d0`／索引级 `FUN_6f87b1e0`（均**无置脏站**＝置色不
/// 置脏；EV3 §F 域名定谳＝[rec+0x38] LightningColor，记录私有域〔域外零命中〕，
/// ctor 清 0 `0x6f879f04`／SLK 装填 `0x6f87a3c0`／b830 域清 0／c7ef movq 邻读＝
/// 生命周期 10 站收口）。
pub const FN_COLOR_SETTER_REC: u32 = 0x6f87_b1d0;
pub const FN_COLOR_SETTER_INDEXED: u32 = 0x6f87_b1e0;
/// 全局噪声向量容器基 `[0x6fbf16a8]`（12B＝{count@+0x0, cap@+0x4,
/// 数据指针@+0x8}；EV3 §B 容器定谳）。
pub const ADDR_NOISE_CONTAINER: u32 = 0x6fbf_16a8;
/// 容器数据指针槽 `[0x6fbf16b0]`（混合环 buf 读站 `0x6f87b5d0`；atexit 释放器体
/// 读站 `0x6f94dd31`＝三站普查）。
pub const ADDR_NOISE_CONTAINER_BUF: u32 = 0x6fbf_16b0;
/// 惰初始化一次性门 `[0x6fbf16b4]`（bit0；b55f 读/b57a 回写两站普查）。
pub const ADDR_NOISE_LAZY_GATE: u32 = 0x6fbf_16b4;
/// 惰初始化块清容器站 `0x6f87b589`（`mov [0x6fbf16b0],0`——**在一次性支内**＝
/// EV2「每帧体清」读法勘正；惰初始化块 [0x6f87b558, 0x6f87b59b)）。
pub const ST_NOISE_CONTAINER_ZERO: u32 = 0x6f87_b589;
/// atexit 析构登记释放器 `FUN_6f94dd30`（25B：读 [0x6fbf16b0]→非空→Storm 型化释放
/// `FUN_6f1205ce(ptr, TD, −2, 0)`＝E-0328 族对合）。
pub const FN_NOISE_ATEXIT_RELEASER: u32 = 0x6f94_dd30;
/// Storm 型描述符名串地址 `0x6fb7df54`＝`'.?AVC3Vector@NTempest@@'`（释放器实参钉）。
pub const ADDR_TD_C3VECTOR_NAME: u32 = 0x6fb7_df54;
/// 混合环常量：rec 权重 0.75f 源 `[0x6f9654a0]`／buf 权重 0.25f 源 `[0x6f9517a0]`
/// （装载站 b5c1/b5b4；EV3 §B/e0313c §4 对合）。
pub const ADDR_MIX_CONST_REC_075: u32 = 0x6f96_54a0;
pub const ADDR_MIX_CONST_BUF_025: u32 = 0x6f95_17a0;
/// 混合环体界（[0x6f87b5d0, 0x6f87b640)；12B/段步进站 `0x6f87b632 add edx,0xc`；
/// 写回 [rec+0x54] 生成点向量）。
pub const MIX_RING_BEGIN: u32 = 0x6f87_b5d0;
pub const MIX_RING_END: u32 = 0x6f87_b640;

// ── E13m 宽度域 SLK 装填链＋死站登记（SPLAT-STRIP-EV4 §A；注记面，产品零建模） ──

/// 创建体 Width 写站 `0x6f87a3ad`（`movss [eax+0x1c],xmm0`，源＝栈参 [ebp+0x14]；
/// 闪电带 [0x6f879ed0,0x6f87b640) 线性普查 movss 写 [reg+0x1c] 恰 2＝{a3ad,b398}
/// 〔解码 1982 指令无早停〕，无伴随置脏站＝此前已置脏〔A/B/AvgSegLen 写后三脏站
/// a365/a389/a3a0〕）。
pub const ST_WIDTH_WRITE_CREATE: u32 = 0x6f87_a3ad;
/// 创建装填体 Width 装载站 `0x6f87a39b`（`movss xmm0,[ebp+0x14]`；装填段站序
/// AvgSegLen+0x18(a396)→Width+0x1c(a3ad)→color+0x38(a3c0)→NoiseScale+0x3c(a3c9)
/// →TexCoordScale+0x40(a3d9)→Duration+0x44(a3e9)）。
pub const ST_WIDTH_LOAD_CREATE: u32 = 0x6f87_a39b;
/// AddLightningEx 层 `FUN_6f764610`（[0x6f764610,0x6f7646cd)：row 按名查找
/// FUN_6f76a310(ecx=[`ADDR_CLIGHTNING_ROW_TABLE`])／兜底 FUN_6f762860／row+0x54
/// 有效门（无效返 −1）；压栈序 Duration(465f)→TexCoordScale(676)→NoiseScale(681)
/// →Width(693)→AvgSegLen(69e)＋color [row+0x28]@668）。
pub const FN_ADD_LIGHTNING_EX_LAYER: u32 = 0x6f76_4610;
/// 层内 Width 压栈站 `0x6f764693`（`movss ← [row+0x24]`＝SLK 列源；压壳站 0x6f764698；
/// caller 全谱恰 1＝0x6f7646a8 call 创建壳）。
pub const ST_ROW_WIDTH_LOAD: u32 = 0x6f76_4693;
/// CLightningInfo 行注册表 `0x6fbee030`（层内查找 ecx 基；行 13 列装载方
/// FUN_6f766cb0＝Width 第 6 列，e0313 行 72 在档）。
pub const ADDR_CLIGHTNING_ROW_TABLE: u32 = 0x6fbee_030;
/// 创建壳 `FUN_6f76d450`（[0x6f76d450,0x6f76d4cd) 栈参 1:1 平移 ret 0x1c；Width 读站
/// [`ST_SHELL_WIDTH_LOAD`] `[ebp+0xc]`／存站 `0x6f76d47c` `[esp+4]`＝创建体
/// [ebp+0x14]）。
pub const FN_WIDTH_SHELL: u32 = 0x6f76_d450;
/// 壳内 Width 读站 `0x6f76d477`（`movss xmm0,[ebp+0xc]`）。
pub const ST_SHELL_WIDTH_LOAD: u32 = 0x6f76_d477;
/// 记录级 Width setter `FUN_6f87b390`（29B [0x6f87b390,0x6f87b3ad)：`movss
/// [ecx+0x1c],xmm0` ret 4 无置脏；**四通道零引用死站**＝E8/E9 rel32＋0F8x 长条件
/// 跳转补通道＋全六段 dword 绝对引用全零（EV5 §3.1 复证，EV4 三通道负结论维持）；
/// **成因定谳＝未接线 API 残留**（EV5 §3.4：(a) 非内联＝内联需 caller，四通道零
/// 引用且运行期宽度唯一写站＝创建体 [`ST_WIDTH_WRITE_CREATE`]；(b) 非替换＝读站
/// 全为直接域消费无独立读函数（[`WIDTH_READ_STATIONS`]）；(c) 编译器完整产出记录级
/// setter（movss+ret 4 无置脏——对合 AvgSegLen setter FUN_6f87b1b0 自带置脏站
/// 0x6f87b1bd）但布线层（柄壳族 0x6f76f5xx/虚表/native 表）零入口＝选择性接线
/// 残留面；(d) 版本对比单基线不可测＝登记不越证）；家族 wiring 图见
/// [`WIDTH_SETTER_FAMILY_WIRING`]；产品无对应方法＝宽度创建期定死）。
pub const FN_WIDTH_SETTER_DEAD: u32 = 0x6f87_b390;

// ── E13t 死站家族 wiring 图＋宽度域读写面（SPLAT-STRIP-EV5 §3；登记面，产品零建模） ──

/// 死站体内 Width 写指令站 `0x6f87b398`（`f30f1141 1c` movss [ecx+0x1c],xmm0＝
/// [rec+0x1c] 写站恰 2 之第二站；第一站＝创建体 [`ST_WIDTH_WRITE_CREATE`]＝运行期
/// 唯一活写站）。
pub const ST_WIDTH_WRITE_DEAD_BODY: u32 = 0x6f87_b398;
/// 记录域 Width 读站恰 5（EV5 §3.3 全带普查）：0x6f87a312∈创建体回读／ad58/ade0/
/// ae61/aebe∈条带体半宽基消费（EV3 §D 对合）＝无独立 Width getter 体＋JASS native
/// 表零 Width 入口（e0313 行 25）＋SLK Width 列存在（行 72）。
/// **E13ac/EV6 §F 逐站定性**见 [`WIDTH_READ_STATION_ROLES`]（本数组＝其 `station` 列
/// 单源派生，不复制第二份地址）。
pub const WIDTH_READ_STATIONS: [u32; 5] = [
    WIDTH_READ_STATION_ROLES[0].station,
    WIDTH_READ_STATION_ROLES[1].station,
    WIDTH_READ_STATION_ROLES[2].station,
    WIDTH_READ_STATION_ROLES[3].station,
    WIDTH_READ_STATION_ROLES[4].station,
];

/// 宽度域读站行（EV6 §F 五站逐站定性；`bytes`＝e0313s 摘要 §6 pin 原值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidthReadStationRole {
    /// 读站。
    pub station: u32,
    /// 字节钉（摘要 §6 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站定性（EV6 §F 逐站语义）。
    pub role: &'static str,
}

/// 宽度域读站五站定性＝**quad 两行 × ±支四枚半宽消费全谱**＋创建期缺省门：
/// a312＝缺省宽度门读／ad58＝首行半宽基／ade0＝第二行负向半宽／ae61＝+支顶点／
/// aebe＝−支顶点（读侧；写出侧站表＝`render::lightning_strip::TAIL_STATION_ROLES`）。
pub const WIDTH_READ_STATION_ROLES: [WidthReadStationRole; 5] = [
    WidthReadStationRole {
        station: 0x6f87_a312,
        bytes: "8b461c",
        role: "创建体 FUN_6f87a1f0＝**缺省宽度门读**：mov eax,[esi+0x1c]→test（0x6f87a318）→jne（0x6f87a31a）→0 走缺省支 0x6f87a31c（push edi; lea ecx,[esi+0x10]…＝按记录几何自算缺省宽）≠0 用预置宽（SLK 写站 a3ad 在后）＝SLK 宽度缺省语义字节级定谳",
    },
    WidthReadStationRole {
        station: 0x6f87_ad58,
        bytes: "f30f10471c",
        role: "条带体 sqrt 归一化段（EV3 §D 窗 [acb1,ada8) 内）＝**首行半宽基**：退化支/正常支汇合点 movss xmm0,[edi+0x1c]→xmm1/2/3（法线分量）×w→首行三轴加项（ada8..addb 消费）",
    },
    WidthReadStationRole {
        station: 0x6f87_ade0,
        bytes: "f30f10471c",
        role: "**第二顶点行负向半宽**：法线×w→[esp+0xc]/[esp+0x1c]/xmm4 三处减项→×0.5f→写 [eax+ecx+0xc/0x10/0x14]",
    },
    WidthReadStationRole {
        station: 0x6f87_ae61,
        bytes: "f30f10471c",
        role: "**+支顶点**：折叠点+法线×w→×0.5f→12B 顶点写 [vc+edx−0xc..0)（movq 站 aeaa／z 站 aeba）",
    },
    WidthReadStationRole {
        station: 0x6f87_aebe,
        bytes: "f30f10471c",
        role: "**−支顶点**：折叠点−法线×w→×0.5f→12B 顶点写 [vc+edx..+0xc)（movq 站 af04／z 站 af13）",
    },
];
/// 缺省宽度门三站字节钉（[`WIDTH_READ_STATION_ROLES`] 行 1）：test 0x6f87a318／
/// jne 0x6f87a31a／缺省自算支 0x6f87a31c。
pub const ST_WIDTH_DEFAULT_GATE_TEST: u32 = 0x6f87_a318;
pub const ST_WIDTH_DEFAULT_GATE_JNE: u32 = 0x6f87_a31a;
pub const ST_WIDTH_DEFAULT_BRANCH: u32 = 0x6f87_a31c;

/// setter/getter 家族 wiring 行（EV5 §3.2：[0x6f87b130,0x6f87b3ad) 邻域逐函数
/// E8/dword 双通道普查）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidthSetterFamilyRow {
    /// 家族函数入口。
    pub addr: u32,
    /// true＝活体（E8 恰 1）；false＝死体（E8 零＋dword 零）。
    pub alive: bool,
    /// 活体唯一 E8 caller 站（死体＝0）。
    pub caller: u32,
    /// 业务注记。
    pub note: &'static str,
}

/// 家族 wiring 图 13 行（EV5 §3.2）：活体三件＝b1e0（索引式 Color setter 核←sister
/// 壳 FUN_6f76f580）／b200（索引式回调装配体←resolver 壳 FUN_6f76f5a0）／b310
/// （157B←创建体站 0x6f87a3f4）；死体十件（b130/b180/b1b0〔AvgSegLen setter〕/
/// b1d0〔记录级 Color setter〕/b230/b250/b290/b2b0/b2d0/b390）全部 E8 零＋dword
/// 零＝整块未接线＝**系统性残留面**（布线层只接索引式两件＋创建体一件；b390 非孤立
/// 死站＝同块残留）。
pub const WIDTH_SETTER_FAMILY_WIRING: [WidthSetterFamilyRow; 13] = [
    WidthSetterFamilyRow {
        addr: 0x6f87_b130,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b180,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b1b0,
        alive: false,
        caller: 0,
        note: "死体＝AvgSegLen setter（自带置脏站 0x6f87b1bd；E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b1d0,
        alive: false,
        caller: 0,
        note: "死体＝记录级 Color setter（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b1e0,
        alive: true,
        caller: 0x6f76_f593,
        note: "活体＝索引式 Color setter 核←sister 壳 FUN_6f76f580（SetLightningColor 族）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b200,
        alive: true,
        caller: 0x6f76_f5af,
        note: "活体＝索引式回调装配体←resolver 壳 FUN_6f76f5a0",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b230,
        alive: false,
        caller: 0,
        note: "死体＝记录级装配体（E8=0 dword=0；E13b 已录 0 E8 直呼＝表/虚候选）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b250,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b290,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b2b0,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b2d0,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b310,
        alive: true,
        caller: 0x6f87_a3f4,
        note: "活体＝157B←创建体站 0x6f87a3f4",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b390,
        alive: false,
        caller: 0,
        note: "死体＝Width setter 本体（[FN_WIDTH_SETTER_DEAD]；四通道零）",
    },
];

// ── E13v 回调 esi 目标实现体＋resolver 16 宿主域（SPLAT-STRIP-EV5 §5/§6；登记面，
//    产品 transform＝显式 resolver 注入口径非引擎复刻不变） ──

/// 回调体 1（主目标）`0x6f6b7310`（对象挂接端点供给回调族；取点虚调用 vt+0x7c@
/// 0x6f6b7376 `ff527c`；取点读源 [`FN_CB_ENDPOINT_HELPER_A`]@0x6f6b738e）。
pub const FN_STRIP_CALLBACK_MAIN: u32 = 0x6f6b_7310;
/// 回调体 2 `0x6f6246f0`（同构；取点虚调用 vt+0xb8@0x6f62475d `ff90b8000000`；
/// 取点读源 A@0x6f62473f／B [`FN_CB_ENDPOINT_HELPER_B`]@0x6f624765）。
pub const FN_STRIP_CALLBACK_B: u32 = 0x6f624_6f0;
/// 回调体 3 `0x6f624870`（同构；取点虚调用 vt+0xb8@0x6f6248ba＋+0xe4 域@
/// 0x6f6248e8 `8b80e4000000`）。
pub const FN_STRIP_CALLBACK_C: u32 = 0x6f624_870;
/// 句柄→记录解析体 `FUN_6f044150`（三体同构：ctx 句柄对 [ctx+0x24]∧[0x28]／
/// [0x30]∧[0x34]（−1=缺省）→解析→对象虚调用取点）。
pub const FN_CB_HANDLE_RESOLVE: u32 = 0x6f04_4150;
/// 取点读源助手 A `FUN_6f66edb0`（体1@0x6f6b738e／体2@0x6f62473f 路径）。
pub const FN_CB_ENDPOINT_HELPER_A: u32 = 0x6f66_edb0;
/// 取点读源助手 B `FUN_6f03b720`（体2@0x6f624765／体3@0x6f6248c2 路径）。
pub const FN_CB_ENDPOINT_HELPER_B: u32 = 0x6f03_b720;
/// 回调目标 NULL 哨兵（resolver 站 `xor edx,edx`＝无变换直通；出参预置记录现值
/// 原样写回）。
pub const STRIP_CALLBACK_TARGET_NULL: u32 = 0;

// ── E13y 回调属主类 RTTI 三件（SPLAT-STRIP-EV6 §B；EV5 §G2 销案＝登记面，产品
//    transform 仍＝显式 resolver 注入口径非引擎复刻不变） ──

/// 回调体全长界行（EV6 §2.1：`ret 4`＋int3 界钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripCallbackBodyBound {
    /// 体入口。
    pub begin: u32,
    /// 体界（ret 后 int3 起点）。
    pub end: u32,
    /// 体字节数。
    pub len: u32,
    /// 体语义（EV6 §B 定谳句）。
    pub role: &'static str,
}

/// 三体全长体界（[`FN_STRIP_CALLBACK_MAIN`] 565B／[`FN_STRIP_CALLBACK_B`] 378B／
/// [`FN_STRIP_CALLBACK_C`] 343B）。
pub const STRIP_CALLBACK_BODY_BOUNDS: [StripCallbackBodyBound; 3] = [
    StripCallbackBodyBound {
        begin: 0x6f6b_7310,
        end: 0x6f6b_7545,
        len: 565,
        role: "body1＝主目标（两 handle 对→双端点 CUnit 链→ctx vt+0x7c 多态端点计算派发；bit0 [ctx+0x20] 支走 FUN_6f66edb0 快路）",
    },
    StripCallbackBodyBound {
        begin: 0x6f624_6f0,
        end: 0x6f624_86a,
        len: 378,
        role: "body2＝插值快路优先变体（校验过→快路 12B 拷贝；未过/未挂→CUnit 链）",
    },
    StripCallbackBodyBound {
        begin: 0x6f624_870,
        end: 0x6f624_9c7,
        len: 343,
        role: "body3＝无校验直走变体（test esi/edi→CUnit 链）",
    },
];
/// 句柄→agent→**CUnit 指针取链**站 `0x6f044164`（`8b4054` mov eax,[eax+0x54]∈
/// [`FN_CB_HANDLE_RESOLVE`] 27B 体；前序 `FUN_6f037350`(id=[ctx],type=[ctx+4]) 双表解析
/// ＋`cmp [eax+0x20],0` 释放门）⇒回调取点对象链＝ctx 句柄对→agent→CUnit。
pub const ST_CB_AGENT_TO_UNIT: u32 = 0x6f04_4164;
/// 单位有效性门 `FUN_6f667a80`（87B [0x6f667a80,0x6f667ad7)）：edi==0→0／双表解析／
/// `cmp [eax+0xc],'lga+'` 类标签门／`cmp [ecx+0x20],0` 门／`call [edi vt+0x1c]`（unit
/// slot7）→`FUN_6f667470`（`mov eax,0x2b773375; ret`＝**'u3w+'** 型签〔E13aj/EV7 §G
/// 记法勘正＝4CC，非 'u3sw+' 五字符〕）比对／
/// `test [edi+0x5c],0x100` cmovne 0→**返 edi＝CUnit**（[unit+0x5c]&0x100 旗门＝E-0250
/// 行37 0xd0004 门同域）。
pub const FN_CB_UNIT_VALIDITY_GATE: u32 = 0x6f66_7a80;
/// 类标签 dword：`'lga+'`＝0x2b61676c（[`FN_CB_UNIT_VALIDITY_GATE`] 比对站 0x6f667a98）／
/// `'aga+'`＝0x2b616761（CAgentBaseAbs 第二标签）。
pub const TAG_CLASS_AGENT_BASE: u32 = 0x2b61_676c;
pub const TAG_CLASS_AGENT_BASE_ALT: u32 = 0x2b61_6761;
/// 型签 4CC **'u3w+'**＝0x2b773375（unit slot7 getter 恒返；全 .text 恰三站＝
/// {0x6f667470/0x66adb0 双 getter＋0x6f67693d}）。
/// **E13aj/EV7 §G 记法勘正**：EV6 §B 记法 `'u3sw+'`（五字符）＝**笔误（多插 s）**——
/// 全文件 `'u3w+'` 字节串恰 3 处、`'u3sw+'` **零处**；imm32 机械解码
/// 0x2b773375→LE `75 33 77 2b`＝`b"u3w+"`（4 字节，第 3 字符 `w` 无 `s`）；
/// 与 `'lga+'`(0x2b61676c)/`'aga+'`(0x2b616761) 同族 4CC 记法一致。
/// CUnit 槽7 型签的类名字义不在此推断（E-0250 在档口径不变）。
pub const TAG_UNIT_TYPE_SIGNATURE: u32 = 0x2b77_3375;
/// 型签 4CC LE 字节序（`TAG_UNIT_TYPE_SIGNATURE.to_le_bytes()`）＝`b"u3w+"`。
pub const TAG_UNIT_TYPE_SIGNATURE_BYTES: [u8; 4] = [0x75, 0x33, 0x77, 0x2b];
/// 同族 4CC LE 字节序：`'lga+'`／`'aga+'`（机械换字对拍锚）。
pub const TAG_CLASS_AGENT_BASE_BYTES: [u8; 4] = [0x6c, 0x67, 0x61, 0x2b];
pub const TAG_CLASS_AGENT_BASE_ALT_BYTES: [u8; 4] = [0x61, 0x67, 0x61, 0x2b];
/// 型签 imm32 全文件三站（EV7 §7.1 双通道普查：`'u3w+'` 3 处全 .text／`'u3sw+'` 0 处；
/// 同族普查计数＝`'lga+'` 881 站／`'aga+'` 19 站）。
pub const U3W4_IMM_STATIONS: [u32; 3] = [0x6f66_7471, 0x6f66_adb1, 0x6f67_693d];
/// 型签 getter 双件（`mov eax,0x2b773375; ret`）：0x6f667470（有效性门内比对）／
/// 0x6f66adb0（CUnit vt+0x1c＝slot7 目标体）。
pub const FN_UNIT_TYPE_SIGNATURE_GETTER: u32 = 0x6f66_7470;
pub const ST_UNIT_FLAG_GATE: u32 = 0x6f66_7ac0;

/// 取点接口类 RTTI＝**CUnit**（`.?AVCUnit@@`）：vftable／COL／TD 三锚（E-0240 在档
/// 互证零重证；E-0256 单位体）。
pub const RTTI_CUNIT_VFTABLE: u32 = 0x6fa4_a704;
pub const RTTI_CUNIT_COL: u32 = 0x6fac_2c58;
pub const RTTI_CUNIT_TD: u32 = 0x6fba_dc1c;

/// CUnit vt 槽谱行（EV6 §2.6 活档直读七槽；业务名逐槽 E-0250 行 37/45/312/840 对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitVtSlotRow {
    /// vt 槽偏移。
    pub slot: u32,
    /// 槽目标体。
    pub target: u32,
    /// 槽语义。
    pub role: &'static str,
}

/// CUnit vftable [`RTTI_CUNIT_VFTABLE`] 槽谱（回调族消费四槽：vt+0xb8 位置提供者＝
/// 端点供给核心槽、vt+0xe4 速度、vt+0x118 混合、vt+0x1c 型签）。
pub const CUNIT_VT_SLOT_SPECTRUM: [UnitVtSlotRow; 7] = [
    UnitVtSlotRow {
        slot: 0x1c,
        target: 0x6f66_adb0,
        role: "slot7＝'u3w+' 型签 getter（[TAG_UNIT_TYPE_SIGNATURE]；E13aj 4CC 记法勘正）",
    },
    UnitVtSlotRow {
        slot: 0x7c,
        target: 0x6f6a_0f60,
        role: "slot31（域体；回调族不消费）",
    },
    UnitVtSlotRow {
        slot: 0xa0,
        target: 0x6f67_a8c0,
        role: "slot40＝取当前 id（E-0250 行37 对合）",
    },
    UnitVtSlotRow {
        slot: 0xa8,
        target: 0x6f47_1940,
        role: "slot42＝终局槽域（E-0250 终局槽同区）",
    },
    UnitVtSlotRow {
        slot: 0xb8,
        target: 0x6f66_8da0,
        role: "slot46＝**位置提供者**（`lea eax,[ecx+0x164]`＝内联成员提供者；E-0250 行840 逐字对合/E-0253 互证）",
    },
    UnitVtSlotRow {
        slot: 0xe4,
        target: 0x6f65_0050,
        role: "slot57＝速度 getter（x87 出参；E-0250 行312 同槽）",
    },
    UnitVtSlotRow {
        slot: 0x118,
        target: 0x6f66_b120,
        role: "slot70＝混合（E-0250 行312 同槽）",
    },
];
/// 位置提供者体 `0x6f668da0`（`lea eax,[ecx+0x164]; ret`＝CUnit 内联成员提供者；
/// [`CUNIT_VT_SLOT_SPECTRUM`] slot 0xb8 行）＋其 out 结构 vt+0x1c 链（插值快路径）。
pub const FN_UNIT_POSITION_PROVIDER: u32 = 0x6f66_8da0;
pub const UNIT_POSITION_MEMBER_OFF: u32 = 0x164;
/// 中间解析类 RTTI＝**CAgentBaseAbs**（`.?AVCAgentBaseAbs@@`）：vftable／COL 两锚＋
/// 池标签串 [`ADDR_CA_AGENT_BASE_RTTI_NAME`]（＝同名 RTTI 串，池 FUN_6f04d150 标签）。
pub const RTTI_CAGENTBASEABS_VFTABLE: u32 = 0x6f95_288c;
pub const RTTI_CAGENTBASEABS_COL: u32 = 0x6fa6_c50c;
pub const ADDR_CA_AGENT_BASE_RTTI_NAME: u32 = 0x6fb7_a624;
/// 构造站三钉：vftable 写 0x6f03a1cb（`mov [ebx],0x6f95288c`）／双标签写
/// 0x6f03a1e7（`[+0xc]='lga+'`）／0x6f03a1ee（`[+0x10]='aga+'`）；第二构造通道
/// `0x6f03a383`（`mov [ecx+0xc],'lga+'`）＋`[+4]=id`／`[+8]=arg2`／`[+0x54]`＝CUnit
/// 指针域（写方族沿留）。
pub const ST_CA_TOR_VFTABLE_WRITE: u32 = 0x6f03_a1cb;
pub const ST_CA_TOR_TAG_AGENT: u32 = 0x6f03_a1e7;
pub const ST_CA_TOR_TAG_AGENT_ALT: u32 = 0x6f03_a1ee;
pub const ST_CA_TOR2_TAG_WRITE: u32 = 0x6f03_a383;
/// `+0x54` 字段定性（**E13ae/EV7 §B**）：**引用计数对象指针（不是裸句柄）**——
/// setter [`FN_CA_UNIT_PTR_SETTER`] 对非零实参先 `inc [eax+4]`（TRefCnt 引用计数递增）
/// 再写 `[ecx+0x54]`；零则直存 0。写入口＝**vt+0x30 slot12 thunk**（[`FN_CA_SLOT12_THUNK_JMP`]
/// E9 尾跳→[`FN_CA_SLOT12_THUNK_BODY`] 21B）；唯一读方＝**vt+0x20 slot8 标签白名单
/// 转发器** [`FN_CA_SLOT8_FORWARDER`]（150B，13 键比较树命中→读 +0x54→`call [vt+0x18]`
/// 槽6 转发＝E-0267 §4 在档面复核）。**跨类勿统一**：`+0x54` 是泛型偏移——同偏移异类
/// `FUN_6f046410`／`FUN_6f046430`＝另一位域的 bit1 低位旗 setter（or/and 2），属另一类族，
/// 不可按 +0x54 统一语义。槽6 接收方类名（E-0267 记 CTriggerRegion）＝跨档归属沿留
/// （EV7 §H2，不重证）。
pub const CA_FIELD_UNIT_PTR: u32 = 0x54;
// E13ae 引用计数指针 setter 族逐站（SPLAT-STRIP-EV7 §2 摘要钉值机械引用）。
/// +0x54 setter `FUN_6f03aa50`（24B [0x6f03aa50,0x6f03aa68)）：test a1→非零走
/// `inc [eax+4]` 引用计数递增→写 `[ecx+0x54]`；零则直存 0→`ret 4`。
pub const FN_CA_UNIT_PTR_SETTER: u32 = 0x6f03_aa50;
/// `test eax,eax` 站 `0x6f03aa56`（[85c0]）。
pub const ST_CA_UNIT_PTR_TEST: u32 = 0x6f03_aa56;
/// 引用计数递增站 `0x6f03aa61`（[ff4004] `inc [eax+4]`＝TRefCnt +1）。
pub const ST_CA_UNIT_PTR_INC_REFCNT: u32 = 0x6f03_aa61;
/// 零直存站 `0x6f03aa5a`（[894154] `mov [ecx+0x54],eax`＝eax=0 支）。
pub const ST_CA_UNIT_PTR_ZERO_WRITE: u32 = 0x6f03_aa5a;
/// 非零写站 `0x6f03aa64`（[894154] 同码＝inc 后写）。
pub const ST_CA_UNIT_PTR_SET: u32 = 0x6f03_aa64;
/// 基构造清零站 `0x6f039d91`（`c7465400000000` `mov [esi+0x54],0`∈基构造 FUN_6f039d40）。
pub const ST_CA_CTOR_ZERO_54: u32 = 0x6f03_9d91;
/// 基构造 `FUN_6f039d40`（CAgentBaseAbs 构造域；CRlAgent 基 vftable 0x6f952834）。
pub const FN_CA_BASE_CTOR: u32 = 0x6f03_9d40;
/// 基 CRlAgent vftable（EV7 §2.1 活档直读；CAgentBaseAbs 6 层继承链首层）。
pub const VT_CRLAGENT_BASE: u32 = 0x6f95_2834;
/// vt+0x30（slot12）槽位＝写入口。槽值 `0x6f03a8b0`＝E9 尾跳 trampoline
/// （[e9dbfaffff]→0x6f03a390）。
pub const CA_SLOT12_OFFSET: u32 = 0x30;
pub const FN_CA_SLOT12_THUNK_JMP: u32 = 0x6f03_a8b0;
/// 槽12 thunk 体 `FUN_6f03a390`（21B）：`mov ecx,[esi+0x10]`（标签域）→
/// `call FUN_6f02f1e0`（经 TLS 管理器 +0x70 对象 vt 首槽解析）→push eax→
/// `call FUN_6f03aa50`（setter）→ret。
pub const FN_CA_SLOT12_THUNK_BODY: u32 = 0x6f03_a390;
/// 标签域读站 `0x6f03a393`（[8b4e10]）。
pub const ST_CA_SLOT12_TAG_READ: u32 = 0x6f03_a393;
/// 解析调用站 `0x6f03a396`（[e8454effff] rel32 −0xb1bb→FUN_6f02f1e0）。
pub const ST_CA_SLOT12_LOOKUP: u32 = 0x6f03_a396;
/// setter 调用站 `0x6f03a39e`（[e8ad060000] rel32 +0x6ad→FUN_6f03aa50）。
pub const ST_CA_SLOT12_SETTER_CALL: u32 = 0x6f03_a39e;
/// vt+0x20（slot8）槽位＝唯一读方。转发器体 `FUN_6f03a3b0`（150B）。
pub const CA_SLOT8_OFFSET: u32 = 0x20;
pub const FN_CA_SLOT8_FORWARDER: u32 = 0x6f03_a3b0;
/// 记录键读站 `0x6f03a3b7`（[8b5608] `mov edx,[esi+8]`）。
pub const ST_CA_F8_KEY_READ: u32 = 0x6f03_a3b7;
/// +0x54 读站 `0x6f03a433`（[8b4954] `mov ecx,[ecx+0x54]`）。
pub const ST_CA_F8_PTR_READ: u32 = 0x6f03_a433;
/// 槽6 转发站 `0x6f03a43e`（[ff5018] `call [eax+0x18]`＝vt+0x18 slot6）。
pub const ST_CA_F8_FORWARD_CALL: u32 = 0x6f03_a43e;
/// 槽6 转发槽偏移（vt+0x18；E-0267 §4 槽6 路由体 0x6f042c20 在档）。
pub const CA_SLOT6_FORWARD_OFFSET: u32 = 0x18;
/// +0x54 写方 E8 全谱恰 4 站（EV7 §2.6）：三站同族引用计数指针写站（写各自对象
/// +0x54）＋[`ST_CA_SLOT12_SETTER_CALL`]（本域槽12 thunk）。
pub const CA_UNIT_PTR_E8_WRITERS: [u32; 4] = [0x6f02_f02c, 0x6f02_f142, 0x6f03_081e, 0x6f03_a39e];
/// 同偏移异类隔离登记（防误并）：`FUN_6f046410` 直式／`FUN_6f046430` 经双表解析式
/// ＝`or [x+0x54],2`／`and [x+0x54],~2` bit1 低位旗 setter，属另一类族——泛型偏移
/// 不可跨类统一语义。
pub const FN_FLAG54_OR2_DIRECT: u32 = 0x6f04_6410;
pub const FN_FLAG54_OR2_TABLE: u32 = 0x6f04_6430;
pub const ST_FLAG54_OR: u32 = 0x6f04_6419;
pub const ST_FLAG54_AND: u32 = 0x6f04_6421;
pub const ST_FLAG54_OR2_TABLED: u32 = 0x6f04_6446;
pub const ST_FLAG54_AND2_TABLED: u32 = 0x6f04_644e;
/// body1 端点派发槽（`mov edx,[edi]; call [edx+0x7c]`(ecx=ctx, 栈 src/&start/dst/&end)
/// ＝ctx 多态端点计算派发站 0x6f6b7376）与插值快路体 [`FN_CB_ENDPOINT_HELPER_A`]
/// （200B，单位插值渲染位置快路：全局时查→[0x6fbb81d4/0x6fbb81d8]→[unit vt+0xb8]
/// 位置提供者→[provider vt+0x1c]→变换链→12B 出参）。
pub const CB_CTX_ENDPOINT_DISPATCH_SLOT: u32 = 0x7c;
pub const ST_CB_CTX_ENDPOINT_DISPATCH: u32 = 0x6f6b_7376;

// ── E13af 快路后半段变换链（SPLAT-STRIP-EV7 §3 站序表＋运行期未证四点；登记面，
//    产品 transform＝显式 resolver 注入口径非引擎复刻不变；三变换体数值仅静态转录） ──

/// 快路体 `FUN_6f66edb0`（200B [0x6f66edb0,0x6f66ee78)）**静态已证站序十站**
/// （EV7 §3.1 逐 pin）：time→g1→b8（slot46 位置提供者）→prov（slot7 型签）→
/// xform→bind→attach→软加 z/y/x 三站→12B 出参＝单位插值渲染位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CbFastPathStation {
    /// 站址。
    pub station: u32,
    /// 字节钉（摘要 §3.1 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站语义。
    pub role: &'static str,
}

/// 快路十站序（`time` 调 [`FN_CB_TIMEBASE_BODY`]；`xform`→[`FN_CB_XFORM1_BODY`]／
/// `bind`→[`FN_CB_XFORM2_BODY`]／`attach`→[`FN_CB_ATTACH_BODY`]；三次软加＝
/// [`FN_CB_SOFTADD`] 逐轴 z/y/x）。
pub const CB_FASTPATH_STATIONS: [CbFastPathStation; 10] = [
    CbFastPathStation {
        station: 0x6f66_edbf,
        bytes: "e84cffffff",
        role: "call FUN_6f66ed10（时间/朝向基，rel32 −0xb4）",
    },
    CbFastPathStation {
        station: 0x6f66_edc4,
        bytes: "a1d481bb6f",
        role:
            "装本地向量 [0x6fbb81d4]（三全局捏合之一；初值 0.0f＝PE 零填充·全 .text 只读〔E13aq〕）",
    },
    CbFastPathStation {
        station: 0x6f66_eddb,
        bytes: "ff90b8000000",
        role: "call [ctx vt+0xb8]＝CUnit slot46 位置提供者",
    },
    CbFastPathStation {
        station: 0x6f66_ede9,
        bytes: "ff521c",
        role: "call [provider vt+0x1c]＝slot7 型签",
    },
    CbFastPathStation {
        station: 0x6f66_edf8,
        bytes: "e8f3382100",
        role: "call FUN_6f8826f0（第一变换体，rel32 +0x2138f3）",
    },
    CbFastPathStation {
        station: 0x6f66_ee07,
        bytes: "e82407e7ff",
        role: "call FUN_6f4df530（第二变换体＝矩阵合成，rel32 −0x18f8dc）",
    },
    CbFastPathStation {
        station: 0x6f66_ee27,
        bytes: "e8b4adffff",
        role: "call FUN_6f669be0（附着点体，rel32 −0x524c）",
    },
    CbFastPathStation {
        station: 0x6f66_ee38,
        bytes: "e8933b9eff",
        role: "软加 z（FUN_6f0529d0，rel32 −0x61c46d）",
    },
    CbFastPathStation {
        station: 0x6f66_ee49,
        bytes: "e8823b9eff",
        role: "软加 y",
    },
    CbFastPathStation {
        station: 0x6f66_ee59,
        bytes: "e8723b9eff",
        role: "软加 x",
    },
];
