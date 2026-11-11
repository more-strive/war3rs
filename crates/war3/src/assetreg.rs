//! 渲染资产链静态契约（E-0157）：版本化名注册表 × 双池分配器 × intern/负缓存 ×
//! cinematic 请求对象链。
//!
//! 证据：E-0147（主数据源——宿主安装面/解析器纯查询/双池 33 站点/CTokenizer/
//! 装载深层四体/CStatus RTTI 族/cinematic 消费链；摘要
//! `evidence/summaries/e0147-s3-prep.txt` 49/49）、E-0149（插入五孪生+第二分配器
//! +Ordinal_507=intern+排队带定性+未定义区双孪生；摘要
//! `evidence/summaries/e0149-open-tails.txt` 33/33）、E-0151（glue+0x3f4 安装器/
//! case2 全链/GetOrAdd 核内部/负缓存定案；摘要
//! `evidence/summaries/e0151-line-closeout.txt` 28/28）、E-0152（边角收敛）、
//! E-0156（微项终刀：节点 +0x1c 写方=值串 intern/[Skins] 节内容生产者/插入族
//! 三层+核 callers 全集/队列三站=消费者/bit22=CDataMgr 构造期置位；摘要
//! `evidence/summaries/e0156-final-micro.txt` 19/19）。
//! 跨面锚：E-0134 §③⑤（查询链/勘误）、E-0124 ①（cinematic 触发面）、E-0129
//! （播放核 FUN_6f32da10）、E-0093（Ordinal_289 查询形）、E-0063（切屏主体）、
//! E-0064（case2 事件体）。
//!
//! 只做**静态表与机制常量**：VA/偏移/调用形状/字节锚；运行时行为（注册、装载、
//! 池选择执行、缓存命中）不实现。字节锚在本刀探针中已对 testdata Game.dll
//! 实读核验（e0157.md「字节锚」节），测试复测同值。

// ---------------------------------------------------------------------------
// ① 版本化名注册表（E-0147 §①；E-0134 §⑤ 承接）
// ---------------------------------------------------------------------------

/// 生效宿主指针全局（DAT_6fbe5d88）。全库恰 2 引用：0x6f323b70（==0 门）+
/// 0x6f3392ce（唯一写，见 [`FN_REGISTRY_INSTALLER`]）。
pub const REGISTRY_HOST_PTR_VA: u32 = 0x6fbe_5d88;
/// 宿主指针判空门引用站（FUN_6f323b70 体内；解析器第一门）。
pub const REGISTRY_HOST_GATE_REF: u32 = 0x6f32_3b70;
/// 宿主指针唯一写站（安装器体内 MOV [0x6fbe5d88],ESI；字节锚
/// `89 35 88 5d be 6f`）。
pub const REGISTRY_HOST_WRITE_REF: u32 = 0x6f33_92ce;

/// 注册表宿主安装器 `FUN_6f3392c0`（27B 先验后存）：以新宿主+名调
/// `FUN_6f326230` 查询，命中才 `MOV [0x6fbe5d88],ESI` + 返 1；未命中返 0
/// 不动全局（E-0147 §① 汇编逐行）。
pub const FN_REGISTRY_INSTALLER: u32 = 0x6f33_92c0;
/// 以宿主+名查询（安装器前验；与 [`REGISTRY_HOST_GATE_REF`] 同体门）。
pub const FN_REGISTRY_QUERY_HOSTED: u32 = 0x6f32_6230;

/// 宿主安装三调用点（E-0147 §①）：FUN_6f1cc520（glue 对象 +0x28→+0x260
/// 状态五分支全调）/ FUN_6f2e5ca0（切屏尾段 param_2==0 路径）/ FUN_6f2e6520
/// （切屏主体 in_ECX≠0xc 分支——与 [`crate::glue::cases::FN_SETSCREEN`] 同体，
/// 版本化名 "%s_V%d" 格式化的消费现场）。
pub const REGISTRY_INSTALL_SITES: [u32; 3] = [0x6f1c_c520, 0x6f2e_5ca0, 0x6f2e_6520];

/// 版本化名解析器 `FUN_6f324ad0`（**纯查询零插入**）：CustomSkin 域优先
/// （FUN_6f022250 命中→FUN_6f022160 取值）→ 域门/宿主门 → [`FN_REGISTRY_QUERY`]
/// 查询 → node+0x1c 柄非零即返；二段再查缺省域（E-0147 §①）。
pub const FN_NAME_RESOLVER: u32 = 0x6f32_4ad0;
/// 注册表查询体 `FUN_6f332a80`：ECX=宿主（[`HOST_BUCKET_FIELD`] 桶基/
/// [`HOST_MASK_FIELD`] 掩码），[EBP+8]=名（RET 0x4 三出口），Ordinal_590 哈希经
/// [`HASH_CALL_TARGET`]，Ordinal_509 比对 PUSH 0x7fffffff（E-0147 §① 汇编钉死）。
pub const FN_REGISTRY_QUERY: u32 = 0x6f33_2a80;

/// 宿主对象桶基字段 `+0x1c`（桶项步长 0xc：{+4 hash, +0x18 名, +0x1c 柄}）。
pub const HOST_BUCKET_FIELD: u32 = 0x1c;
/// 宿主对象掩码字段 `+0x24`（GetOrAdd 核掩码门 in_ECX[9] 同偏移）。
pub const HOST_MASK_FIELD: u32 = 0x24;
/// 宿主对象计数字段 `+0x8`（GetOrAdd 核 grow 判据）。
pub const HOST_COUNT_FIELD: u32 = 0x8;
/// 节点 hash 字段（`node+4`）。
pub const NODE_HASH_FIELD: u32 = 0x4;
/// 节点 intern 名字段（`node+0x18`）。
pub const NODE_NAME_FIELD: u32 = 0x18;
/// 节点值字段（`node+0x1c`）。E-0147 原记「资产柄」——**E-0156 ① 终定案 =
/// intern 值串**：`Ordinal_507(值串, "…War3/Source/UI/CSkinManager.cpp", 0x51)`；
/// **值 0 = 负条目**（解析器「+0x1c != 0 才返值」判据，E-0147 §①/E-0151 §④
/// 三向闭环）。
pub const NODE_VALUE_FIELD: u32 = 0x1c;
/// 节点值写入体 `FUN_6f322220`（E-0156 ①）：`Ordinal_590(名)`→核
/// [`GET_OR_ADD_CORES`[0]]→`node+4=hash`→名 intern→`node+0x1c=值串 intern`。
pub const FN_NODE_VALUE_WRITER: u32 = 0x6f32_2220;
/// 桶项步长（GetOrAdd 核虚调实参 `(hash&mask)*0xc`）。
pub const BUCKET_STRIDE: u32 = 0xc;

/// Ordinal_590（字符串哈希）Storm 侧调用目标——全库 301 哈希用户（6f33x 带内 16，
/// E-0149 §①）。
pub const HASH_CALL_TARGET: u32 = 0x6f12_0694;
/// Ordinal_507 = **字符串 intern 原语**（调用形 `(名, 源文件, 行号)`；E-0149 §③
/// 定案——E-0003/E-0006/E-0038「注册表包装族」两说收口）。
pub const ORDINAL_INTERN: u32 = 507;
/// Ordinal_403 = 释放原语（与 intern 成对：旧名≠新名时先释放再 intern）。
pub const ORDINAL_RELEASE: u32 = 403;
/// intern/释放对源路径行号（`Storm\H\stpl.h`）。
pub const STPL_RELEASE_LINE: u32 = 0xad7;
pub const STPL_INTERN_LINE: u32 = 0xad8;

/// CustomSkin 域全局（DAT_6fbe5c6c = `CSkinCustom*` 对象指针，判空门——E-0134 §⑤
/// 「域门」勘误后身份）。
pub const CUSTOMSKIN_PTR_VA: u32 = 0x6fbe_5c6c;
/// CSkinCustom 懒建体 `FUN_6f32f380`（Ordinal_401(0xC, "…UI/CSkinManager.cpp",
/// 0xd7) + CSkinCustom::vftable 写入）。
pub const FN_CUSTOMSKIN_LAZY_INIT: u32 = 0x6f32_f380;
/// CSkinCustom 拆除器 `FUN_6f322010`（vt+8(1) 调用后置 0；caller 0x6f35a110）。
pub const FN_CUSTOMSKIN_TEARDOWN: u32 = 0x6f32_2010;
/// `.?AVCSkinCustom@@` RTTI 串 VA（本地链在档，字节锚）。
pub const CSKINCUSTOM_RTTI_STR_VA: u32 = 0x6fb8_ce14;

/// 版本化名格式串 `"%s_V%d"` 的版本号源全局（DAT_6fb592f0；E-0147 §① 切屏主体
/// 消费 + E-0151 §② 战役支判据同址）。
pub const VERSION_SOURCE_VA: u32 = 0x6fb5_92f0;

// ---------------------------------------------------------------------------
// ② 插入端与负缓存（E-0149 §①；E-0151 §③④）
// ---------------------------------------------------------------------------

/// 插入五孪生族（模板实例化，**静态死体**：callers/xrefs 空——E-0151 §④ 双证；
/// 编译器模板体非运行路径）。逐体同构：Ordinal_590(名)→GetOrAdd 核→node+4=hash；
/// 旧名≠新名：Ordinal_403 释放（stpl.h:0xad7）+ Ordinal_507 intern（stpl.h:0xad8）
/// →node+0x18。
pub const INSERT_TWINS: [(u32, u32); 5] = [
    (0x6f33_0b90, 0x6f32_d3d0),
    (0x6f33_0c50, 0x6f32_d470),
    (0x6f33_0d10, 0x6f32_d510),
    (0x6f33_0df0, 0x6f32_d650),
    (0x6f33_0ee0, 0x6f32_d790),
];

/// 插入 wrapper 带（**活**；E-0156 ③ 三层结构第二层）：hash 预算变体
/// （param_1=hash→核、param_2=名 intern）。与 [`INSERT_TWINS`]（静态死体层）、
/// [`GET_OR_ADD_CORES`]（核层）成三层。
pub const INSERT_WRAPPER_BAND: [u32; 5] = [
    0x6f33_0b30,
    0x6f33_0bf0,
    0x6f33_0cb0,
    0x6f33_0d90,
    0x6f33_0e80,
];

/// GetOrAdd 核五体（同构 1021ch 模板孪生；E-0151 §③ 首尾两体钉形）：掩码门
/// `in_ECX[9]（+0x24）==-1` → grow 助手 → find 助手 → **虚调 `(*(code**)(*in_ECX+4))
/// (in_ECX[7] + (hash&mask)*0xc, …)`**（+0x1c 桶数组 + vt+4 槽=桶项工厂/匹配）→
/// found/new 分支。callers 精确全集（E-0156 ③）：d3d0←{[`FN_NODE_VALUE_WRITER`],
/// 330b30, 330b90}、d470←{330bf0, 330c50, [`FN_INPLACE_INSERT`]}、d510←{330cb0,
/// 330d10}、d650←{330d90, 330df0}、d790←{[`FN_SKINS_SECTION_FILL`], 330e80,
/// 330ee0}——粗体三真实用户（非模板 wrapper/孪生）。
///
/// 防混淆注记（E-0149 §①）：核 FUN_6f32d790 ≠ E-0147 装载链体 FUN_6f76d790。
pub const GET_OR_ADD_CORES: [u32; 5] = [
    0x6f32_d3d0,
    0x6f32_d470,
    0x6f32_d510,
    0x6f32_d650,
    0x6f32_d790,
];
/// GetOrAdd 核 grow 助手（首/尾核各一；E-0151 §③）。
pub const CORE_GROW_HELPERS: [(u32, u32); 2] =
    [(0x6f32_d3d0, 0x6f32_9d70), (0x6f32_d790, 0x6f32_a130)];
/// GetOrAdd 核 find 助手（首/尾核各一；E-0151 §③）。
pub const CORE_FIND_HELPERS: [(u32, u32); 2] =
    [(0x6f32_d3d0, 0x6f33_0100), (0x6f32_d790, 0x6f33_06a0)];

/// 六查询变体族（**纯查询**：Ordinal_509 0x7fffffff 桶走查，无 stpl.h/无插入；
/// 返回形 int/uint* 差异；E-0149 §①）。
pub const QUERY_VARIANTS: [u32; 6] = [
    0x6f33_2b00,
    0x6f33_2b80,
    0x6f33_2c00,
    0x6f33_2c80,
    0x6f33_2d00,
    0x6f33_2d80,
];
/// 就地 GetOrAdd 样例 `FUN_6f335520`：查询（FUN_6f332b80）miss→插入（FUN_6f32d470
/// +intern）。**唯一 caller = [`FN_PLAY_CORE`] 装载失败路径**（E-0151 §④）。
pub const FN_INPLACE_INSERT: u32 = 0x6f33_5520;
/// 播放核 `FUN_6f32da10`（E-0129 锚）：门（master sounds DAT_6fb694a4&8 +
/// FUN_6f3262e0 系统 + FUN_6f31fb60 flags 0x40000/0x20000/1 + 0x50 浮点）→
/// [`FN_LOAD_ATTEMPT`] 装载尝试；**失败路径才调 [`FN_INPLACE_INSERT`]**（intern 名、
/// 柄留 0）+FUN_6f33dea0 退；成功路径句柄落**音效对象+0x70**（非节点）。
pub const FN_PLAY_CORE: u32 = 0x6f32_da10;
/// 装载尝试体（播放核内；返回 0=失败触发负缓存 intern）。
pub const FN_LOAD_ATTEMPT: u32 = 0x6f14_4e30;
/// 成功路径句柄落点偏移（音效对象 `+0x70`，非节点 +0x1c）。
pub const SOUND_OBJ_HANDLE_FIELD: u32 = 0x70;

/// **注册表语义终定案（E-0156 ①）= 名→intern 值串映射**：内容来源 = war3skins
/// `[Skins]` 节键集；值 0 = 负条目（E-0149 失败路径 intern 名留 0 与 E-0151 解析器
/// `+0x1c != 0` 判据同一定义的两侧）。
///
/// [Skins] 节内容生产者 `FUN_6f32a2b0`（E-0156 ②）：`FUN_6f18b1d0(0)` 文件系统
/// 全局（E-0026）→ `FUN_6f18afa0("Skins")` 节存在性 → `FUN_6f18afb0("Skins", buf,
/// 0x100, i)` 逐键枚举循环 → Ordinal_590 + 核插入。
pub const FN_SKINS_SECTION_FILL: u32 = 0x6f32_a2b0;

// ---------------------------------------------------------------------------
// ③ 双池分配器（E-0147 §②；E-0149 §②）
// ---------------------------------------------------------------------------

/// 第一分配器 `FUN_6f1850d0`（33 站点）：30 站点 `MOV ECX,1`（B9 01000000）+
/// 0x6f2bf63f（ECX=EBX=1）+ **0x6f185f52 唯一条件双态站**（AND ECX,0x400000——
/// AND 实址 [`POOL_CONDITIONAL_AND_VA`]，站点 VA 为其后 CALL e8）+ 0x6f6a0dad
/// （ECX=[EBX+0x20] 寄存器形）。
///
/// 勘误注记（E-0147 §②，对 E-0134 §③）：槽58 调用点 0x6f0a38cd 实参 =
/// `MOV ECX,1` 立即数（this 经 8B D9→EBX）——「恒走 HSPRITEUBER」结论不变。
pub const FN_POOL_ALLOCATOR_PRIMARY: u32 = 0x6f18_50d0;
/// 第一分配器站点总数（27 caller，六函数双呼）。
pub const PRIMARY_ALLOC_SITES: u32 = 33;
/// 唯一条件双态站（CALL e8 站点；其前 [`POOL_CONDITIONAL_AND_VA`] 处 AND 定池）。
pub const PRIMARY_CONDITIONAL_SITE: u32 = 0x6f18_5f52;
/// AND ECX,0x400000 实址（字节锚 `81 E1 00 00 40 00`；E-0147 站点标注 0x6f185f52
/// 的精化——同指令组）。
pub const POOL_CONDITIONAL_AND_VA: u32 = 0x6f18_5f46;
/// 寄存器形站点（ECX=[EBX+0x20]）。
pub const PRIMARY_REGISTER_SITE: u32 = 0x6f6a_0dad;

/// 第二分配器 `FUN_6f185250`（HSPRITEMINI 真实入口）：`(this+0x28 &
/// 0x400000)==0` → HSPRITEMINI；置位 → HSPRITEUBER（E-0149 §②）。
pub const FN_POOL_ALLOCATOR_SECOND: u32 = 0x6f18_5250;
/// 池选择谓词位（宿主对象 `+0x28` bit22）。置位方收口（E-0156 ⑤）=
/// **CDataMgr 构造期**：`81 49 28 00 00 40 00`（OR [ecx+0x28], 0x400000）全库
/// 唯一命中 0x6f180b33，落 [`FN_CDATAMGR_CTOR`] 体内 `in_ECX[10]` 初始化段。
pub const POOL_SELECT_BIT: u32 = 0x4000_00;
/// 池选择谓词字段（宿主对象 `+0x28`）。
pub const POOL_SELECT_FIELD: u32 = 0x28;

/// MINI 池（HSPRITEMINI，`TAllocatedHandleObjectLeaf<CSpriteMini_,256>`）：
/// 池构造 `FUN_6f180770`（全库恰 3 引用：0x6f180173 桩 / 0x6f185171 第一分配器
/// ECX==0 支 / 0x6f1852e6 第二分配器内）、纯构造桩 `FUN_6f180170`（18B）、
/// 名串消费 FUN_6f04d150(0,"HSPRITEMINI")、容量 256。
pub const MINI_POOL_CTOR: u32 = 0x6f18_0770;
pub const MINI_POOL_STUB: u32 = 0x6f18_0170;
pub const MINI_POOL_CAPACITY: u32 = 256;
/// MINI 池构造体三引用站（E-0149 §② ctor 三引用面）。
pub const MINI_POOL_CTOR_REFS: [u32; 3] = [0x6f18_0173, 0x6f18_5171, 0x6f18_52e6];
/// UBER 支构造调用 `FUN_6f180800` = **CDataMgr 构造器**（989B，`*in_ECX=
/// CDataMgr::vftable`；E-0156 ⑤ 终定案——E-0134 §③/E-0149 §②「HSPRITEUBER
/// 池构造」称谓勘误精化）：`+0x28`（in_ECX[10]）构造期置位
/// [`POOL_SELECT_BIT`]（字节锚 0x6f180b33）。
pub const FN_CDATAMGR_CTOR: u32 = 0x6f18_0800;
/// UBER 池容量（`CSpriteUber_`，128；第二分配器置位支选择）。
pub const UBER_POOL_CAPACITY: u32 = 128;

// ---------------------------------------------------------------------------
// ④ cinematic 请求对象链（E-0147 §⑥；E-0149 §④；E-0151 §①②）
// ---------------------------------------------------------------------------

/// glue 单例 cinematic 请求对象指针字段（`glue+0x3f4`；写方唯一 =
/// [`FN_REQUEST_INSTALLER`]）。全库真字段写站六处见 [`REQUEST_FIELD_WRITE_SITES`]，
/// 余五宿主证非 glue（E-0151 §①）。
pub const GLUE_REQUEST_FIELD: u32 = 0x3f4;
/// 请求对象 mode 字段（`req+0x48`；case2/case8 消费门）。
pub const REQUEST_MODE_FIELD: u32 = 0x48;
/// 请求对象模型路径缓冲字段（`req+0x10e`；零直写站——运行期指针加法路径，
/// 生产者=**待办对象构造器沿留**：E-0156 ④ 定性队列三站=消费者、待办对象=
/// `+8` 字符串载荷/`+0x48` mode/`+0x10e` path 多用途待办事件）。
pub const REQUEST_PATH_FIELD: u32 = 0x10e;
/// 队列三站消费者（E-0156 ④）：FUN_6f2c91f0（peek + `(char)(req+8)` 门→
/// FUN_6f0b0450(req+8,0)）/ FUN_6f2cdf10（`(param_1+0x10)==1` 门→req+8 战役
/// 进度族 6f214220/6f20fc20/6f20d830 + 6f2ec6b0）/ FUN_6f2cdf80（Ordinal_578
/// 构串 + 弹窗 0x200 + FUN_6f29e8f0(0xe,..)）。
pub const QUEUE_CONSUMERS: [u32; 3] = [0x6f2c_91f0, 0x6f2c_df10, 0x6f2c_df80];
/// 请求对象队列字段（屏宿对象 `this+0x1f4`；窥视门 ==0→返 0，元素 +8 +
/// 引用计数 obj[1]+=1）。
pub const QUEUE_FIELD: u32 = 0x1f4;

/// glue+0x3f4 安装器 `FUN_6f2b4c60`（229B）：`*(this+0x3f4)=param_1` →
/// FUN_6f2ee490 → 离场旗位清 `_DAT_6fb662e8 &= 0xfffffffe` → 播放器踢发对
/// FUN_6f7c0f10/FUN_6f7c0c20(0)（与 [`FN_PLAYER_PATH_FILL`] 播放器体同对）→
/// FUN_6f0a3300/FUN_6f186590(1,0)/FUN_6f7c0480 → 音量对
/// FUN_6f3225f0(`*(this+0x3e4)`/`*(this+0x3f8)`, FUN_6f02a2f0(0), 0, 0)。
/// 唯一 caller = [`FN_REQUEST_EVENT_BODY`]（E-0151 §①）。
pub const FN_REQUEST_INSTALLER: u32 = 0x6f2b_4c60;
/// case2 事件体 `FUN_6f2d62a0`（E-0064 case2 定体；E-0123 Campaign case2 同体）：
/// 队列窥视 [`FN_QUEUE_PEEK`] → vt+0x14c(-1,0) 当前屏音频停 → mode 门
/// （==6 空退 / ==1 在档检查路）→ 解析门 `(*(*(this+0x3e0)+0xb0)&3)==0` →
/// [`FN_ASSET_RESOLVE`] → 战役支（[`VERSION_SOURCE_VA`]==0 ∧ resolved →
/// FUN_6f214220/6f209810/FUN_6f216140）→ 尾 FUN_6f33b500 +
/// FUN_6f2ec4b0(resolved)｜[`FN_REQUEST_INSTALLER`](request)。
pub const FN_REQUEST_EVENT_BODY: u32 = 0x6f2d_62a0;
/// 队列窥视 getter `FUN_6f291d50`。
pub const FN_QUEUE_PEEK: u32 = 0x6f29_1d50;
/// 资产解析门体 `FUN_6f2b0070`（实参=path+0x10e）。
pub const FN_ASSET_RESOLVE: u32 = 0x6f2b_0070;
/// 当前屏音频停虚槽（case2 体 vt+0x14c(-1,0)）。
pub const AUDIO_STOP_VT_SLOT: u32 = 0x14c;

/// case8 消费链 mode 分支（E-0147 §⑥；E-0123 Campaign case8 难度分支 {1,3,4}
/// 同门）：mode1→[`FN_MODE1_CONSUMER`]、mode3→三助手、mode4→[`FN_MODE4_CONSUMER`]。
pub const FN_MODE1_CONSUMER: u32 = 0x6f2a_fa40;
pub const MODE3_HELPERS: [u32; 3] = [0x6f2a_2010, 0x6f2a_1ec0, 0x6f2a_2130];
pub const FN_MODE4_CONSUMER: u32 = 0x6f2e_c4e0;

/// 播放器侧路径填充体 `FUN_6f2d86a0`：param_3&0x200 门（Ordinal_289(0,path,1)
/// 文件在档检查 vs FUN_6f76ed90）、`Ordinal_501(this+0x14, path, 0x104)` 路径
/// 落位、this+0x10=旗标（0x1000000<<n）、参数族 +0x8/0x128/0x12c/0x0/0xc、
/// param_9→this+0x118、this+0x4 非空→FUN_6f7c0f10/FUN_6f7c0c20(0)、尾
/// FUN_6f30eda0/FUN_6f30e610（E-0147 §⑥）。
pub const FN_PLAYER_PATH_FILL: u32 = 0x6f2d_86a0;

/// 进度档推导 getter（DAT_6fbe5388 资料片门；`*(*(this+0x3f0)+0x1f0)`∈{0→1,1→2,
/// 2→3}）。
pub const FN_PROGRESS_TIER: u32 = 0x6f2c_09e0;
/// case8 守卫（`return DAT_6fbe5b58`）。
pub const FN_CASE8_GUARD: u32 = 0x6f33_9cc0;

/// `+0x3f4` 真字段写站六处（disp32 写形 89 /r；modrm 字节逐站字节锚——
/// E-0149 §④ 位移扫描 + 本刀实读复测）。宿主归属（E-0151 §①）：
/// 0x6f2b4c6f=安装器（**唯一 glue 写**）；余五站非 glue——0x6f346372（float
/// 视口 setter，+0x3f4=param×0.8 浮点族）/0x6f34a804/0x6f804a7d（0x6f80xxxx 带
/// char 门 +0x1aa/+0x3ec）/0x6f804aa1/0x6f807120（同带 7591ch）。
pub const REQUEST_FIELD_WRITE_SITES: [(u32, u8); 6] = [
    (0x6f2b_4c6f, 0x87),
    (0x6f34_6372, 0x81),
    (0x6f34_a804, 0x87),
    (0x6f80_4a7d, 0x8e),
    (0x6f80_4aa1, 0x86),
    (0x6f80_7120, 0x83),
];
/// `+0x3f4` 写站的 disp32（LE 字节 `f4 03 00 00`）。
pub const REQUEST_FIELD_DISP32: [u8; 4] = [0xf4, 0x03, 0x00, 0x00];

/// 未定义区双孪生（E-0149 §⑤ 零桥闭合；46B 字节级同构，diff 恰
/// [`TWIN_DIFF_OFFSETS`] 三处 call 位移字节）：`cmp [ecx+0x10],0; jnz 尾;
/// push esi; esi=[ecx+0x14]; xor edx,edx; push 0; push [ecx+0x1c];
/// cl=[ecx+0x18]; call FUN_6f30e020; edx=esi; cl=al; call FUN_6f2831b0;
/// pop esi; mov eax,1; ret`。
pub const UNDEFINED_TWINS: [u32; 2] = [0x6f28_5370, 0x6f28_5400];
/// 双孪生 diff 字节偏移（实测复测同值）。
pub const TWIN_DIFF_OFFSETS: [usize; 3] = [0x15, 0x1e, 0x1f];
/// 定义孪生 sink 对（门 FUN_6f30e890 → FUN_6f285d70/6f285e20(*(param_1+0x18))）。
pub const DEFINED_SINK_TWINS: [u32; 2] = [0x6f28_53a0, 0x6f28_53d0];
/// glue-data 查询 dispatcher `FUN_6f30e020`（FUN_6f04efb0→*(链+0x10)+8 门→
/// FUN_6f30c590(ecx)；else 返 0xff 哨兵|高 24 位）。
pub const FN_GLUE_DATA_QUERY: u32 = 0x6f30_e020;
/// 入口包装两体（cinematic 消费链；静态 callers 在未定义区
/// 0x6f28538d/0x6f28541d 直呼）：FUN_6f2831b0（DAT_6fbe4238 门+状态机族）、
/// FUN_6f2847f0（就绪门开篇族）。
pub const ENTRY_WRAPPERS: [u32; 2] = [0x6f28_31b0, 0x6f28_47f0];

// ---------------------------------------------------------------------------
// ⑤ CStatus RTTI 族 + CTokenizer + 装载深层四体（E-0147 §③④⑤）
// ---------------------------------------------------------------------------

/// `.?AVCStatus@@` RTTI 串 VA。
pub const CSTATUS_RTTI_STR_VA: u32 = 0x6fb7_a1b8;
/// CStatus Type Descriptor（TD；+8=名字串 → [`CSTATUS_RTTI_STR_VA`]）。
pub const CSTATUS_TD_VA: u32 = 0x6fb7_a1b0;
/// CStatus Complete Object Locator。
pub const CSTATUS_COL_VA: u32 = 0x6fa6_b3fc;
/// CStatus vtable（六槽全录；活档直读=字节锚）。
pub const CSTATUS_VTABLE_VA: u32 = 0x6f95_1944;
pub const CSTATUS_VTABLE_SLOTS: [u32; 6] = [
    0x6f02_6ce0,
    0x6f02_77b0,
    0x6f04_f4c0,
    0x6f04_f400,
    0x6f04_fa30,
    0x6f04_f920,
];
/// `.?AUSTATUSENTRY@CStatus@@`（嵌套 STATUSENTRY 结构）串 VA。
pub const STATUSENTRY_RTTI_STR_VA: u32 = 0x6fb7_b42c;
/// `.?AVCStatusBar@@`（帧控件族同名区辨析）串 VA。
pub const CSTATUSBAR_RTTI_STR_VA: u32 = 0x6fb7_d188;
/// `MDLHANDLERTYPE<P6IHABUMDLDATA@@JPBDPAVCStatus@@@Z>` 双模板串 VA（模型处理器
/// 签名收 `CStatus*` 参——tokenizer MDL 分派路 ↔ CStatus 渲染态接线实证）。
pub const MDLHANDLER_TEMPLATE_STR_VAS: [u32; 2] = [0x6fbb_6c60, 0x6fbb_6ca8];
/// 双模板串全文（实测：HA**BU**MDLDATA 与 HA**AU**MDLDATA 两形，`?$` 模板语法）。
pub const MDLHANDLER_TEMPLATE_STRINGS: [&str; 2] = [
    ".?AU?$MDLHANDLERTYPE@P6IHABUMDLDATA@@JPBDPAVCStatus@@@Z@@",
    ".?AU?$MDLHANDLERTYPE@P6IHAAUMDLDATA@@JPBDPAVCStatus@@@Z@@",
];

/// 回调带主成员 `FUN_6f133f00`（双惰性全局对：DAT_6fbc6b8c 位 1|2 分别初始化
/// 6fbc6b80/84/88 与 6fbc6b90/94/98 + FUN_6f77121f atexit）。
pub const FN_CALLBACK_BAND_MAIN: u32 = 0x6f13_3f00;
/// .mrf 特判装载体 `FUN_6f133ce0`（SEH 体；`Ordinal_578(buf,0x104,
/// "Doodads\Cinematic\ArthasIllidanFight\ArthasCape%s.mrf",…)`+Ordinal_279——
/// ArthasIllidanFight 战役场景披风特判）。
pub const FN_ARTHAS_CAPE_LOAD: u32 = 0x6f13_3ce0;
/// ArthasCape 特判格式串。
pub const ARTHAS_CAPE_FORMAT: &str = "Doodads\\Cinematic\\ArthasIllidanFight\\ArthasCape%s.mrf";
/// STATUSENTRY 计时体 `FUN_6f133c60`（`(in_EDX+signfix)/1000.0 + *(p+0x24)` 与
/// `(val+signfix) * *(p+0x10)` 取小回写 p+0x24——duration×scale vs elapsed ms）。
pub const FN_STATUS_TIMER: u32 = 0x6f13_3c60;
/// SPN 取数面 `FUN_6f12a3c0`（缺省对象 PTR_vftable_6fb66e34+FUN_6f128270 查找
/// +(+0x18 门)+FUN_6f12a5c0）。
pub const FN_SPN_FETCH: u32 = 0x6f12_a3c0;

/// CTokenizer 构造器 `FUN_6f18d180`（`*in_ECX=vftable; FUN_6f18d0a0();
/// in_ECX[1]=0; in_ECX[2]=0`——+8/+0xc 清零）；唯一 caller=FUN_6f18e390（槽58
/// HTOKENIZER 0x34B 分配链）。槽58 体内 `*(obj+8)=Ordinal_507()` 为**构造后覆写**
/// （挂接侧钉死）。
pub const FN_TOKENIZER_CTOR: u32 = 0x6f18_d180;
/// `.?AVCTokenizer@@` RTTI 串 VA。
pub const CTOKENIZER_RTTI_STR_VA: u32 = 0x6fb8_1d4c;

/// 装载器深层四体（E-0147 §④）：
/// 几何四点累加 `FUN_6f87c410`（唯一 caller 0x6f7646d0=SPL/FPT 装载）；
/// UBR 容量门 `FUN_6f73cfb0`（callers {0x6f76db60, 0x6f76f800}）；
/// UBR 判定续 `FUN_6f76d790`（三步链 FUN_6f771060→FUN_6f7276d0→FUN_6f713ca0；
/// caller 0x6f764ac0；**与 GetOrAdd 核 FUN_6f32d790 无关**）；
/// 回调表安装真体 `FUN_6f132ff0`（(this+0x94 & 0x10) 门、容量 (this+0xa8≤
/// *param_6)→FUN_6f136870(n+1) 扩容、0x24B/项追加；caller=FUN_6f1851b0 唯一；
/// 拆卸器 FUN_6f1851d0 三体闭环）。
pub const FN_LOADER_GEOMETRY_ACCUM: u32 = 0x6f87_c410;
pub const FN_LOADER_UBR_CAPACITY: u32 = 0x6f73_cfb0;
pub const FN_LOADER_UBR_CHAIN: u32 = 0x6f76_d790;
pub const FN_CALLBACK_TABLE_APPEND: u32 = 0x6f13_2ff0;
/// 回调表项步长（0x24B/项）。
pub const CALLBACK_TABLE_ENTRY_SIZE: u32 = 0x24;
