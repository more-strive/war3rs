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
//! `evidence/summaries/e0156-final-micro.txt` 19/19）、E-0159（请求带生产者
//! 收口：三站=消费者定案/+0x10e 访问全集 lea 五位点/生产者链
//! FUN_6f28b160（CCampaignListBoxData 0x214 堆构·虚槽 0x15c 入队）三源体/
//! case2·case8 读方+FUN_6f2c09e0 进度选择器/GetOrAdd 五核同构；摘要
//! `evidence/summaries/e0159-producer.txt` 100/100——见 §⑥）。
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
/// **E-0160 勘误精化**：宿主实为 CCampaignListBox 列表盒控件、`+0x1F4`=当前
/// 选中节点指针、FUN_6f291d50=选中项 getter——「队列」为 E-0159 旧定性，
/// 现定性「列表盒选择模型」（正名常量见 §⑦ [`SELECTED_NODE_FIELD`]）。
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

// ---------------------------------------------------------------------------
// ⑥ 请求带生产者链（E-0159）：三站消费者定案 + +0x10e 访问全集 + 生产者链
//    FUN_6f28b160 三源体 + 队列窥视/读方 + GetOrAdd 五核同构 + 队列容器
//    RTTI 身份（未决①零桥收口；摘要 `evidence/summaries/e0159-producer.txt`
//    断言 100/100）
// ---------------------------------------------------------------------------

/// 三站消费者 0x6f2c91f0 体内置运行文本的 setter 同体（E-0159 事实①：
/// `FUN_6f0b0450(head+8, 0)`——E-0111 事实③ setter；caller
/// [`CONSUMER_SETTER_CALLER`]）。
pub const FN_RUN_TEXT_SETTER: u32 = 0x6f0b_0450;
/// 0x6f2c91f0 唯一 caller（E-0159 事实①）。
pub const CONSUMER_SETTER_CALLER: u32 = 0x6f2c_fbc0;
/// 0x6f2cdf10/0x6f2cdf80 共用 caller（E-0159 事实①）。
pub const CONSUMER_FAMILY_CALLER: u32 = 0x6f2d_2a80;
/// 0x6f2cdf10 的分发门字段（`(param_1 + 0x10) == 1` 才交 head+8）。
pub const CONSUMER_GATE_FIELD: u32 = 0x10;
/// 0x6f2cdf10 门内接收 head+8 的战役进度族六函数（E-0159 事实①）。
pub const CAMPAIGN_PROGRESS_FAMILY: [u32; 6] = [
    0x6f21_4220,
    0x6f20_fc20,
    0x6f2d_e470,
    0x6f2f_0f60,
    0x6f2d_d2c0,
    0x6f20_d830,
];
/// 弹窗体（0x6f2cdf80：`Ordinal_578(buf, 0x200, fmt, head+8)` 格式化 +
/// `FUN_6f29e8f0(0xe, …)` 弹窗；case2 在档检查失败路同体——E-0151 §②）。
pub const FN_POPUP: u32 = 0x6f29_e8f0;
/// 弹窗种类实参（0x6f2cdf80 体）。
pub const POPUP_KIND_CINEMATIC_MSG: u32 = 0xe;
/// 弹窗格式化缓冲尺寸（0x200）。
pub const POPUP_BUF_SIZE: u32 = 0x200;

/// +0x10e 访问全集（E-0159 事实②，零桥 `.text` 扫描定案）：全库恰 5 个
/// `lea r32, [base+0x10e]` 位点/3 函数——`(位点 VA, lea ModRM 字节, 所在函数)`。
/// `mov` 读形/写形 disp32 双零命中（[`PATH_MOV_READ_SITES`]/
/// [`PATH_MOV_WRITE_SITES`]）：+0x10e 的一切访问经 lea 内部指针，写方只能是
/// 事实③的构造拷贝。
pub const PATH_LEA_SITES: [(u32, u8, u32); 5] = [
    (0x6f28_b1c7, 0x86, FN_TODO_PRODUCER),
    (0x6f28_b1ce, 0x87, FN_TODO_PRODUCER),
    (0x6f2d_18a6, 0x88, 0x6f2d_1770), // case8（FUN_6f2d1770）
    (0x6f2d_62ee, 0x87, FN_REQUEST_EVENT_BODY), // case2
    (0x6f2d_6347, 0x87, FN_REQUEST_EVENT_BODY), // case2
];
/// +0x10e 的 disp32 字节（LE：`0e 01 00 00`）。
pub const PATH_DISP32: [u8; 4] = [0x0e, 0x01, 0x00, 0x00];
/// `mov r32, [base+0x10e]` 读形 disp32 全库命中数（E-0159 事实②/E-0149 复核）。
pub const PATH_MOV_READ_SITES: u32 = 0;
/// `mov [base+0x10e], r32` 写形 disp32 全库命中数（E-0159 事实②/E-0149 复核）。
pub const PATH_MOV_WRITE_SITES: u32 = 0;

/// 待办对象构造+入队体 `FUN_6f28b160`（E-0159 事实③：152B/4 块，
/// `CCampaignListBox.cpp:0x10f`——源串 [`PRODUCER_FILE_STR_VA`]）。
pub const FN_TODO_PRODUCER: u32 = 0x6f28_b160;
/// 待办对象堆分配尺寸（`Ordinal_401(0x214, …, 0x10f, 0)`）。
pub const TODO_NODE_SIZE: u32 = 0x214;
/// 生产体源文件串 VA（活档实测 `D:\BuildServer\3\work-git\warcraft3-repository\
/// War3\Source\Glue/CCampaignListBox.cpp`）。
pub const PRODUCER_FILE_STR_VA: u32 = 0x6f97_90e0;
/// 生产体源行号（Ordinal_401 第三实参）。
pub const PRODUCER_LINE: u32 = 0x10f;
/// Ordinal_401 = 堆分配原语（生产体调用经 import 桩
/// [`FN_IMPORT_ALLOC_THUNK`] 实测解析）。
pub const ORDINAL_HEAP_ALLOC: u32 = 401;
/// Ordinal_501 = 定长串拷贝原语（三段名拷贝经 [`FN_IMPORT_STRCPY_THUNK`]）。
pub const ORDINAL_STR_COPY: u32 = 501;
/// 生产体内 Ordinal_401 调用的 import 桩（`jmp [0x6f94e678]`，字节锚
/// `ff 25 78 e6 94 6f`——零桥直读）。
pub const FN_IMPORT_ALLOC_THUNK: u32 = 0x6f12_0628;
/// 三段名拷贝 Ordinal_501 的 import 桩（`jmp [0x6f94e680]`，字节锚
/// `ff 25 80 e6 94 6f`）。
pub const FN_IMPORT_STRCPY_THUNK: u32 = 0x6f12_0634;
/// 待办对象名1字段（`Ordinal_501(node+0x4c, src+0x4c, 0x61)`）。
pub const TODO_NAME1_FIELD: u32 = 0x4c;
/// 名1容量。
pub const TODO_NAME1_CAP: u32 = 0x61;
/// 待办对象名2字段（`Ordinal_501(node+0xad, src+0xad, 0x61)`）。
pub const TODO_NAME2_FIELD: u32 = 0xad;
/// 名2容量。
pub const TODO_NAME2_CAP: u32 = 0x61;
/// 待办对象路径容量（`Ordinal_501(node+0x10e, src+0x10e, 0x104)`——+0x10e
/// 唯一写方，E-0124 未决①收口）。
pub const TODO_PATH_CAP: u32 = 0x104;
/// 入队虚槽位移（`(*(*(this)+0x15c))(node, 0xffffffff)`——槽 87；-1=引用
/// 转移）。
pub const PRODUCER_ENQUEUE_VT_OFF: u32 = 0x15c;
/// 入队实参的引用转移值（0xffffffff）。
pub const ENQUEUE_REF_TRANSFER: u32 = 0xffff_ffff;
/// 生产尾置位点字段（`this[0x84]=1` 即 `this+0x210` dword 写 1——字节锚
/// `c7 83 10 02 00 00 01 00 00 00`）。
pub const PRODUCER_FLAG_FIELD: u32 = 0x210;

/// 三源体之一：战役列表装载 `0x6f2eac70`（E-0159 事实③：
/// `FUN_6f18afa0("CampaignList")` 计数 + `FUN_6f18b190` 逐键取值〔E-0026/
/// E-0055 profile 读取族〕；名1=节内 "Header" 键、名2=0x6f97bb24 内联串
/// "Name" 键、路径=键值；mode 缺省 [`MODE_BROWSE`]）。
pub const FN_SOURCE_CAMPAIGN_LIST: u32 = 0x6f2e_ac70;
/// CampaignList 节键（profile 节名）。
pub const CAMPAIGNLIST_SECTION: &str = "CampaignList";
/// 名1取值键（节内 "Header" 键）。
pub const CAMPAIGNLIST_NAME1_KEY: &str = "Header";
/// 名2取值键内联串 VA（DAT_6f97bb24——活档实测内联串 "Name"，非指针）。
pub const CAMPAIGNLIST_NAME2_KEY_VA: u32 = 0x6f97_bb24;
/// 名2取值键内容。
pub const CAMPAIGNLIST_NAME2_KEY: &str = "Name";
/// 三源体之二：自定义战役文件 `0x6f2eae90`（param_1 路径，
/// `FUN_6f1bb290`/`FUN_6f76dd60` 装载；记录带步进 0x1cc、位 &1 门、
/// mode=`MODE_CUSTOM_CAMPAIGN`；尾见 `TRefCnt::vftable` 引用计数基类定名）。
pub const FN_SOURCE_CUSTOM_CAMPAIGN: u32 = 0x6f2e_ae90;
/// 自定义战役记录带步进（0x1cc）。
pub const CUSTOM_CAMPAIGN_RECORD_STRIDE: u32 = 0x1cc;
/// 自定义战役记录带字段（偏移, 容量）：名1/名2/路径三段与三源体同型。
pub const CUSTOM_CAMPAIGN_RECORD_FIELDS: [(u32, u32); 3] =
    [(0x04, 0x61), (0x65, 0x61), (0x0c6, 0x104)];
/// 自定义战役记录带门位（位 &1）。
pub const CUSTOM_CAMPAIGN_RECORD_GATE_BIT: u32 = 1;
/// 三源体之三：战役章节 `0x6f2eb500`（"IntroCinematic"/"OpenCinematic" 节恰
/// 3 键=名1/名2/路径，mode=`MODE_CINEMATIC`；尾段 mode4 战役地图分支
/// 〔FUN_6f2b0070 解析〕未决②沿留只锚不展开）。
pub const FN_SOURCE_CAMPAIGN_CHAPTERS: u32 = 0x6f2e_b500;
/// 战役章节节名键对。
pub const CHAPTER_SECTION_KEYS: [&str; 2] = ["IntroCinematic", "OpenCinematic"];
/// mode 枚举（E-0159 事实③/未决④：{0,1,3,4}——语义命名按源体归纳
/// （0=浏览/1=自定义战役/3=cinematic/4=战役地图），运行时验证归 harness）。
pub const MODE_BROWSE: u32 = 0;
pub const MODE_CUSTOM_CAMPAIGN: u32 = 1;
pub const MODE_CINEMATIC: u32 = 3;
pub const MODE_CAMPAIGN_MAP: u32 = 4;

/// 队列窥视取载荷偏移（E-0159 事实④：`container=*(glue+0x1F4)` →
/// `node=*(container+8)`——container 即 CListBoxWar3Node 链节点，+8 载荷；
/// **E-0160 精化**：链节点=**选中**节点，非队头）。
pub const PEEK_PAYLOAD_FIELD: u32 = 0x8;
/// TRefCnt 引用计数字段（node+4：`node[1]++` 借用 / `--==0` 虚析构释放）。
pub const TREFCNT_REFCOUNT_FIELD: u32 = 0x4;
/// TRefCnt 归零虚析构槽（node vtable 槽 0）。
pub const TREFCNT_DTOR_VT_SLOT: u32 = 0;
/// Ordinal_289 = 文件在档检查（case2 体 `Ordinal_289(0, node+0x10e, 1)`；
/// E-0093/E-0147 查询形）。
pub const ORDINAL_FILE_CHECK: u32 = 289;
/// case2 解析门宿主字段（`(glue+0x3e0)`——其 +0xb0 子域 &3 为门，E-0151 对合）。
pub const RESOLVE_GATE_HOST_FIELD: u32 = 0x3e0;
/// 解析门子域偏移。
pub const RESOLVE_GATE_SUBFIELD: u32 = 0xb0;
/// 解析门掩码（`&3 == 0` 才装 [`FN_REQUEST_INSTALLER`]）。
pub const RESOLVE_GATE_MASK: u32 = 3;
/// 进度选择器宿主字段（`glue+0x3f0`——E-0159 事实④）。
pub const PROGRESS_HOST_FIELD: u32 = 0x3f0;
/// 进度选择器子域（`*(glue+0x3f0)+0x1f0` ∈ {0,1,2} → {1,2,3}）。
pub const PROGRESS_SUB_FIELD: u32 = 0x1f0;
/// 已完成旗标全局（DAT_6fbe5388，字节门——`cmp byte [0x6fbe5388],0`）。
pub const COMPLETED_FLAG_VA: u32 = 0x6fbe_5388;
/// 已完成分支目标（E-0159 事实④登记：FUN_6f214890）。
pub const FN_COMPLETED_PROGRESS: u32 = 0x6f21_4890;
/// 进度选择器 callers 全集（恰 4：0x6f2ce650〔=glue::cases::
/// FN_CAMPAIGN_MISSION_LOAD〕/0x6f2d1770〔case8〕/0x6f2e4170/0x6f2ec4e0）。
pub const PROGRESS_TIER_CALLERS: [u32; 4] = [0x6f2c_e650, 0x6f2d_1770, 0x6f2e_4170, 0x6f2e_c4e0];

/// GetOrAdd 五核的 rehash 桩成对表（E-0159 事实⑤：五体规范化哈希一致
/// `e98a7b6694b5db86`，仅 rehash 桩与桶项分配器成对替换——`(核, rehash 桩)`）。
/// 首尾对与 [`CORE_GROW_HELPERS`]（E-0151「grow 助手」）逐址一致——同物
/// 异名，E-0159 正名=rehash 桩（惰性扩容）。
pub const CORE_REHASH_STUBS: [(u32, u32); 5] = [
    (0x6f32_d3d0, 0x6f32_9d70),
    (0x6f32_d470, 0x6f32_9e30),
    (0x6f32_d510, 0x6f32_9fb0),
    (0x6f32_d650, 0x6f32_a070),
    (0x6f32_d790, 0x6f32_a130),
];
/// GetOrAdd 五核的桶项分配器成对表（`(核, 桶项分配器)`；首尾对与
/// [`CORE_FIND_HELPERS`]（E-0151「find 助手」）逐址一致——E-0159 正名）。
pub const CORE_BUCKET_ALLOCATORS: [(u32, u32); 5] = [
    (0x6f32_d3d0, 0x6f33_0100),
    (0x6f32_d470, 0x6f33_0220),
    (0x6f32_d510, 0x6f33_0460),
    (0x6f32_d650, 0x6f33_0580),
    (0x6f32_d790, 0x6f33_06a0),
];
/// 核掩码未初始化哨兵（`this[9] == -1` 先走 rehash 桩=惰性扩容）。
pub const CORE_UNINIT_MASK: u32 = u32::MAX;
/// 桶项插入回调虚槽位移（`(this.vt + 4)(bucket_item, key, value)`）。
pub const CORE_INSERT_CB_VT_OFF: u32 = 0x4;
/// 新项 LRU 双向链头插的链头字段（`this+8`——与 [`HOST_COUNT_FIELD`]
/// （E-0151「计数 grow 判据」读法）同域双口径并录：E-0159 事实⑤读作 LRU
/// 链头；~负值哨兵=空链标记〔与 E-0143 失效环互反哨兵同族〕，孰是未仲裁）。
pub const CORE_LRU_HEAD_FIELD: u32 = 0x8;

// ---------------------------------------------------------------------------
// ⑥f 未决①零桥收口：队列容器 RTTI 身份链（E-0159 未决①「glue+0x1F4 所指
// 容器类身份」——本刀零桥直读 testdata Game.dll 定名，循 e0143 未决②先例；
// 全部 VA 为活档直读冻结值，tests/assetreg_e0159.rs 逐项断言）
// ---------------------------------------------------------------------------

/// 队列宿主=**CCampaignListBox** 主虚表（vftable-4 RTTI 链：
/// 0x6f978f34 → COL [`CCAMPAIGNLISTBOX_COL_VA`] (sig 0/offset 0) → TD
/// [`CCAMPAIGNLISTBOX_TD_VA`] → `.?AVCCampaignListBox@@`）。
pub const CCAMPAIGNLISTBOX_VTABLE_VA: u32 = 0x6f97_8f38;
/// CCampaignListBox 主 COL。
pub const CCAMPAIGNLISTBOX_COL_VA: u32 = 0x6fa7_f8e4;
/// CCampaignListBox TypeDescriptor。
pub const CCAMPAIGNLISTBOX_TD_VA: u32 = 0x6fb8_97a8;
/// `.?AVCCampaignListBox@@` RTTI 串 VA。
pub const CCAMPAIGNLISTBOX_RTTI_STR_VA: u32 = 0x6fb8_97b0;
/// CCampaignListBox 主基类链（RTTI CHD 基类数组 9 项中 mdisp=0 的 8 项，
/// `{TD VA, 修饰名}`；CObserver=E-0101 观察者派发基类、CControl/CFrame=
/// E-0108 控件族同族互证）。
pub const CCAMPAIGNLISTBOX_PRIMARY_BASES: [(u32, &str); 8] = [
    (0x6fb8_97a8, ".?AVCCampaignListBox@@"),
    (0x6fb8_938c, ".?AVCListBoxWar3@@"),
    (0x6fb7_d14c, ".?AVCControl@@"),
    (0x6fb7_d054, ".?AVCSpriteFrame@@"),
    (0x6fb7_cf98, ".?AVCFrame@@"),
    (0x6fb7_cbe0, ".?AVCLayer@@"),
    (0x6fb7_9eb4, ".?AVCObserver@@"),
    (0x6fb7_9e28, ".?AVTRefCnt@@"),
];
/// 第 9 基类=**CLayoutFrame**（mdisp=0xB4 副基——`{TD, 位移, COL, 副虚表}`。
/// 副虚表 0x6f9790b8 表尾定位器 COL 0x6fa7f94c 的完整对象名**仍=
/// CCampaignListBox**（次级基子对象 vtable 语义），offset=0xB4 与本位移
/// 对合；CLayoutFrame 本名见基类数组第 9 项 TD）。
pub const CLAYOUTFRAME_SECONDARY_BASE: (u32, u32, u32, u32) =
    (0x6fb7_cfb0, 0xb4, 0x6fa7_f94c, 0x6f97_90b8);
/// 入队薄转发体（主虚表槽 87 @ +0x15c：`push [ebp+0xc]; mov eax,[ecx];
/// push 0; push [ebp+8]; call [eax+0x158]; ret 8`——转发至真插入体）。
pub const ENQUEUE_FORWARD_VA: u32 = 0x6f28_be60;
/// 真插入/移除体（主虚表槽 86 @ +0x158；链节点分配/头插/TRefCnt 载荷协议；
/// **逐句语义未证不实现**——仅身份与协议锚）。
pub const ENQUEUE_INSERT_VA: u32 = 0x6f28_be80;
/// 真插入体虚槽位移（0x158=槽 86）。
pub const ENQUEUE_INSERT_VT_OFF: u32 = 0x158;
/// 链节点分配标签=RTTI 名内联串 `.?AUCListBoxWar3Node@@`（真插入体两处
/// `push 0x6fb8918c` 传给 Ordinal_401 作标签——队列容器节点身份直锚）。
pub const CLISTBOXWAR3NODE_TAG_STR_VA: u32 = 0x6fb8_918c;
/// 链节点分配标签内容。
pub const CLISTBOXWAR3NODE_TAG: &str = ".?AUCListBoxWar3Node@@";
/// 链节点尺寸（`Ordinal_401(0x10, <标签>, -2, 8)` 两处；零初始化
/// {+0,+4,+8,+0xc}）。
pub const LINK_NODE_SIZE: u32 = 0x10;
/// 链节点载荷字段（+8=CCampaignListBoxData*，与窥视体 `*(container+8)`
/// 同一取数位）。
pub const LINK_PAYLOAD_FIELD: u32 = 0x8;
/// 侵入式链头锚（真插入体 `lea edx,[edi+0x1E8]` 兜底与摘链回写）。
pub const LIST_HEAD_FIELD: u32 = 0x1e8;
/// 链计数字段（真插入体 `mov ebx,[edi+0x1EC]` 边界比较）。
/// **E-0160 勘误**：该指令装载的是**链游走锚/尾指针**（+0x1ec，索引插入
/// 分支的走链起点）；计数域实为 **+0x1f0**（`*(ECX+0x1f0)++` 自增与
/// `<=param_3` 界判双证，E-0160 事实①插入体伪码）——正名常量见 §⑦
/// [`LIST_COUNT_INCREMENT_FIELD`]/[`LIST_WALK_ANCHOR_FIELD`]。
pub const LIST_COUNT_FIELD: u32 = 0x1ec;
/// 链节点分配调用站（Ordinal_401 import 桩直呼）。
pub const LINK_ALLOC_CALL_SITES: [u32; 2] = [0x6f28_beeb, 0x6f28_bf80];
/// 链节点标签入栈站（两处 `68 8c 91 b8 6f`）。
pub const LINK_TAG_PUSH_SITES: [u32; 2] = [0x6f28_bee4, 0x6f28_bf79];
/// 待办对象类 **CCampaignListBoxData** vtable（生产体立即数 `c7 07 dc 8d
/// 97 6f` 写入；vftable-4 → COL [`CCAMPAIGNLISTBOXDATA_COL_VA`] → TD →
/// `.?AVCCampaignListBoxData@@`）。
pub const CCAMPAIGNLISTBOXDATA_VTABLE_VA: u32 = 0x6f97_8ddc;
/// CCampaignListBoxData COL。
pub const CCAMPAIGNLISTBOXDATA_COL_VA: u32 = 0x6fa7_f818;
/// CCampaignListBoxData TypeDescriptor。
pub const CCAMPAIGNLISTBOXDATA_TD_VA: u32 = 0x6fb8_9760;
/// `.?AVCCampaignListBoxData@@` RTTI 串 VA。
pub const CCAMPAIGNLISTBOXDATA_RTTI_STR_VA: u32 = 0x6fb8_9768;
/// CCampaignListBoxData 基类链（RTTI 全 3 项，全 mdisp=0——中间基
/// CListBoxDataWar3 与根基 TRefCnt 双层，后者=0x6f2eae90 尾段
/// `TRefCnt::vftable` 定名的 RTTI 侧直证）。
pub const CCAMPAIGNLISTBOXDATA_BASES: [(u32, &str); 3] = [
    (0x6fb8_9760, ".?AVCCampaignListBoxData@@"),
    (0x6fb8_936c, ".?AVCListBoxDataWar3@@"),
    (0x6fb7_9e28, ".?AVTRefCnt@@"),
];
/// TRefCnt TypeDescriptor（根基）。
pub const TREFCNT_TD_VA: u32 = 0x6fb7_9e28;
/// `.?AVTRefCnt@@` RTTI 串 VA。
pub const TREFCNT_RTTI_STR_VA: u32 = 0x6fb7_9e30;

// ---------------------------------------------------------------------------
// ⑥s 语义模型（E-0159 事实④⑤登记语义的确定性纯函数转写；运行期时序不在
// 证据范围，模型只承诺静态语义）
// ---------------------------------------------------------------------------

/// case2 事件体读方动作（E-0159 事实④：mode==6 空退 / mode==1 在档检查→
/// 失败弹窗 0x200 / 成功 `FUN_6f2b0070(path)` 解析→门
/// `((glue+0x3e0)+0xb0)&3==0`→`FUN_6f2b4c60` 安装）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case2Action {
    /// mode==6 空退。
    SkipMode6,
    /// 在档检查失败 → 弹窗 0x200。
    PopupMissingFile,
    /// 解析成功但门 `&3 != 0` → 不安装。
    ResolveBlockedByGate,
    /// 过门 → `FUN_6f2b4c60(node)` 安装。
    Install,
}

/// case2 读方语义模型。`mode` 为请求对象 +0x48 域；`file_exists` =
/// `Ordinal_289(0, path, 1)` 在档检查结果；`resolve_gate_low_bits` =
/// `*((glue+0x3e0)+0xb0)` 的低位（&3 判据）。mode 0/3/4 在 case2 体无
/// 登记分支 → `None`。
pub fn case2_read(mode: u32, file_exists: bool, resolve_gate_low_bits: u32) -> Option<Case2Action> {
    match mode {
        6 => Some(Case2Action::SkipMode6),
        1 => Some(if !file_exists {
            Case2Action::PopupMissingFile
        } else if resolve_gate_low_bits & RESOLVE_GATE_MASK != 0 {
            Case2Action::ResolveBlockedByGate
        } else {
            Case2Action::Install
        }),
        _ => None,
    }
}

/// case8 事件体读方动作（E-0159 事实④：mode1=`FUN_6f2afa40(obj+0x10e, sel)`
/// 战役目录〔E-0147 同体〕/mode3=三助手 `FUN_6f2a2010(0x104)/6f2a1ec0(0x104)/
/// 6f2a2130`/mode4=`FUN_6f2ec4e0(obj+0x10e)`〔E-0134 CModelCinematic 面〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case8Action {
    /// mode1 → 战役目录。
    CampaignCatalog,
    /// mode3 → cinematic 预备三助手。
    CinematicPrepare,
    /// mode4 → cinematic 播放。
    CinematicPlay,
}

/// case8 读方语义模型。mode ∉ {1,3,4} → `None`（无登记分支）。
pub fn case8_read(mode: u32) -> Option<Case8Action> {
    match mode {
        1 => Some(Case8Action::CampaignCatalog),
        3 => Some(Case8Action::CinematicPrepare),
        4 => Some(Case8Action::CinematicPlay),
        _ => None,
    }
}

/// 进度选择器映射（E-0159 事实④：`*(glue+0x3f0)+0x1f0` ∈ {0,1,2} →
/// {1,2,3}——活档字节链 `sub eax,0 / jz·dec·jz·dec·jnz / lea esi,[eax+3]`
/// 与 {v→v+1} 等价）。域外输入 → `None`（登记域恰 {0,1,2}）。
pub fn progress_tier(sub_field: u32) -> Option<u32> {
    match sub_field {
        0 => Some(1),
        1 => Some(2),
        2 => Some(3),
        _ => None,
    }
}

/// TRefCnt 借用协议语义模型（E-0159 事实④：窥视体 `node[1]++` 借用、
/// `--==0` 虚析构释放〔vt 槽 0〕；真插入体 0x6f28be80 载荷侧
/// `ff 43 04`/`ff 49 04 75 04 8b 01 ff 10` 逐字节同形）。计数从 0 起
/// （生产体 `c7 47 04 00 00 00 00`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TRefCntBorrow {
    refcount: u32,
    dtor_calls: u32,
}

impl TRefCntBorrow {
    /// 新待办对象（+4 引用计数=0）。
    pub fn new() -> Self {
        Self {
            refcount: 0,
            dtor_calls: 0,
        }
    }

    /// 借用（`++`），返回借后计数。
    pub fn borrow(&mut self) -> u32 {
        self.refcount = self.refcount.wrapping_add(1);
        self.refcount
    }

    /// 释放（`--`）：结果恰为 0 时触发虚析构（返回 true）；从 0 再减按 x86
    /// 回绕≠0 不触发（忠实编译形判据）。
    pub fn release(&mut self) -> bool {
        self.refcount = self.refcount.wrapping_sub(1);
        if self.refcount == 0 {
            self.dtor_calls += 1;
            true
        } else {
            false
        }
    }

    /// 当前计数。
    pub fn refcount(&self) -> u32 {
        self.refcount
    }

    /// 虚析构触发次数。
    pub fn dtor_calls(&self) -> u32 {
        self.dtor_calls
    }
}

/// GetOrAdd 核语义模型（E-0159 事实⑤：五核同构语义的确定性转写）。
///
/// 登记语义：掩码未初始化（`this[9]==-1`）先走 rehash 桩（惰性扩容）→
/// `bucket = hash & this[9]` 掩码寻桶 → 0xc 桶项（`(this.vt+4)` 插入回调
/// 建模为桶项入桶）→ 命中返已有（登记语义不惊动 LRU）→ 新项 LRU 双向链
/// **头插**（`this+8` 链头，~负值哨兵=空链标记，与 E-0143 失效环互反哨兵
/// 同族）。**容量策略未证**（仅「惰性扩容」事实在档）——扩容桶数由构造
/// 参数给定，不作产品断言。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetOrAddModel {
    mask: u32,
    buckets: Vec<Vec<(u32, u32)>>,
    /// LRU 双向链头插序（头在前；空 = 哨兵空链）。
    lru: Vec<u32>,
    rehash_bucket_count: usize,
}

impl GetOrAddModel {
    /// 未初始化态（`this[9]==-1`）；`rehash_bucket_count` 为首次惰性扩容
    /// 桶数（容量策略未证，调用方给定）。
    pub fn uninit(rehash_bucket_count: usize) -> Self {
        assert!(rehash_bucket_count > 0 && rehash_bucket_count.is_power_of_two());
        Self {
            mask: CORE_UNINIT_MASK,
            buckets: Vec::new(),
            lru: Vec::new(),
            rehash_bucket_count,
        }
    }

    fn rehash(&mut self) {
        self.buckets = vec![Vec::new(); self.rehash_bucket_count];
        self.mask = (self.rehash_bucket_count - 1) as u32;
    }

    /// 掩码寻桶取或插：`(value, true)`=新项（已 LRU 头插），`(value,
    /// false)`=命中返已有（LRU 不动）。
    pub fn get_or_add(&mut self, hash: u32, key: u32, value: u32) -> (u32, bool) {
        if self.mask == CORE_UNINIT_MASK {
            self.rehash();
        }
        let idx = (hash & self.mask) as usize;
        if let Some(&(_, v)) = self.buckets[idx].iter().find(|&&(k, _)| k == key) {
            return (v, false);
        }
        self.buckets[idx].push((key, value));
        self.lru.insert(0, key);
        (value, true)
    }

    /// 当前掩码（-1=未初始化）。
    pub fn mask(&self) -> u32 {
        self.mask
    }

    /// LRU 头插序快照（头在前）。
    pub fn lru_head_order(&self) -> &[u32] {
        &self.lru
    }
}

// ---------------------------------------------------------------------------
// ⑦ 请求带容器与源档收尾（E-0160）：列表盒选择模型正名 + 插入体语义模型
//    + mode4 扩展名分流 + CampaignList 双文件 + case11/章节辅助面。
//    证据：docs/evidence/e0160.md 事实①-⑤（摘要
//    `evidence/summaries/e0160-container.txt` 64/64）。
//    勘误消费：本节正名 §⑥「队列」定性（+0x1F4=选中节点）与 §⑥f 计数字段
//    读法（+0x1ec=游走锚、计数=+0x1f0）。
// ---------------------------------------------------------------------------

/// **+0x1F4 正名**：列表盒当前**选中节点**指针（E-0160 事实②勘误精化——
/// FUN_6f291d50 = 选中项 getter：`node=*(widget+0x1F4)` → item=`node+8`，
/// TRefCnt 借还协议；E-0151/E-0159「队列窥视」为旧定性）。
pub const SELECTED_NODE_FIELD: u32 = QUEUE_FIELD;
/// 链**计数自增域**（E-0160 事实①：插入体 `*(ECX+0x1f0)++` 自增与
/// `*(ECX+0x1f0) <= param_3` 界判双证——§⑥f `LIST_COUNT_FIELD`(0x1ec) 勘误）。
pub const LIST_COUNT_INCREMENT_FIELD: u32 = 0x1f0;
/// 链**游走锚/尾指针域**（E-0160 事实①：索引插入分支走链起点
/// `piVar3=*(ECX+0x1ec)`，沿 +4 前驱链步进）。
pub const LIST_WALK_ANCHOR_FIELD: u32 = 0x1ec;
/// 选中区间上界域（E-0160 事实①：`-1<param_3<=*(ECX+0x1f8)` 且
/// `*(ECX+0x1fc)==0` → 置 `+0x1fc=1`）。
pub const SEL_RANGE_FIELD: u32 = 0x1f8;
/// 选中已置位旗标域（`+0x1fc`）。
pub const SEL_SET_FLAG_FIELD: u32 = 0x1fc;
/// 追加界旗标域（E-0160 事实①：`param_3 <= FUN_6f291b10()` 时置 `+0x21c=1`）。
pub const APPEND_BOUND_FIELD: u32 = 0x21c;
/// 可视范围查询体（插入体调用的界函数）。
pub const VISIBLE_RANGE_FN: u32 = 0x6f29_1b10;
/// 首项自动选中=**槽32 广播体**（E-0160 事实①：计数==1 且父链可见位对
/// `FUN_6f0be360(2)!=0` 时触发；FUN_6f29b880=E-0094 槽32 体，互证闭合）。
pub const AUTO_SELECT_FN: u32 = 0x6f29_b880;
/// 父链可见位对 walker（`FUN_6f0be360(2)`，E-0101/E-0074 同体）。
pub const VISIBILITY_WALK_FN: u32 = 0x6f0b_e360;
/// **CLayoutFrame 副基表**（0x6f9790b8，§⑥f [`CLAYOUTFRAME_SECONDARY_BASE`]
/// 副虚表）槽 86/87 值——基族回退体（E-0160 事实①零桥直读：
/// 0x6f09b8b0/0x6f09b8e0=E-0059/E-0094 槽31/32 广播对）。
pub const BASE_VT_SLOT86_87: [u32; 2] = [0x6f09_b8b0, 0x6f09_b8e0];

/// mode4 分流双后缀（E-0160 事实③+未决①零桥定案：`Ordinal_506` 尾长 +
/// `Ordinal_509` 忽略大小写尾比对；`"mdl"`@0x6f982ed0、`"mdx"`@0x6f982ed4）。
pub const MODEL_SUFFIXES: [(&str, u32); 2] = [("mdl", 0x6f98_2ed0), ("mdx", 0x6f98_2ed4)];
/// Mission 节名格式（E-0160 事实③：`Ordinal_578(buf,0x104,"Mission%d",idx)`
/// 逐节循环，idx 自 0）。
pub const MISSION_SECTION_FMT: &str = "Mission%d";
/// Mission 节键位（{名1=键0, 名2=键1, 路径=键2, 完成态=键3=atoi}）。
pub const MISSION_KEYS: [(&str, u8); 4] =
    [("名1", 0), ("名2", 1), ("路径", 2), ("完成态(atoi)", 3)];
/// Mission 行进度门体（`FUN_6f214fc0` 战役进度族）。
pub const MISSION_PROGRESS_GATE_FN: u32 = 0x6f21_4fc0;
/// Mission 行上限（`0x80 < idx+1` 截断）。
pub const MISSION_ROW_CAP: u32 = 0x80;

/// 章节行 mode 分流结果（E-0160 事实③）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionRowMode {
    /// 普通战役条目（无模型后缀）。
    Campaign,
    /// `.mdl`/`.mdx` 后缀命中——模型/片头条目（case8 mode4 消费端=
    /// FUN_6f2ec4e0 CModelCinematic 触发面，E-0134 对合）。
    Model,
}

/// 章节行 mode 分流（E-0160 事实③语义转写：路径以 `"mdl"`/`"mdx"` 结尾
/// （忽略大小写）→ [`MissionRowMode::Model`]，否则 [`MissionRowMode::Campaign`]；
/// 对应 +0x48 mode 值 {1, 4}）。
pub fn mission_row_mode(path: &str) -> MissionRowMode {
    let tail = path.to_ascii_lowercase();
    let hit = MODEL_SUFFIXES.iter().any(|(s, _)| tail.ends_with(s));
    if hit {
        MissionRowMode::Model
    } else {
        MissionRowMode::Campaign
    }
}

/// Mission 行 mode 值（[`MISSION_KEYS`] 路径键分流 → +0x48 mode 字段值）。
pub fn mission_row_mode_value(path: &str) -> u32 {
    match mission_row_mode(path) {
        MissionRowMode::Campaign => 1,
        MissionRowMode::Model => 4,
    }
}

// ---------------------------------------------------------------------------
// ⑦b CampaignList 双文件 + case11/章节辅助面（E-0160 事实④⑤）
// ---------------------------------------------------------------------------

/// 读侧装载链（E-0160 事实④：CCampaignMenu 构造 `FUN_6f2a74f0`——
/// PROFILE 构造 `FUN_6f18ae80`（E-0026）→ `screen+0x408`（[0x102]）存档 →
/// `Ordinal_578(buf,0x104,"%s_V%d","CampaignFile",DAT_6fb592f0)` **版本化名**
/// → `FUN_6f324ad0` 解析（E-0134/E-0156 版本化名族）→ `FUN_6f18b1d0(0)` 装载）。
pub const CAMPAIGN_MENU_CTOR_FN: u32 = 0x6f2a_74f0;
/// 读侧档名格式（版本化名，MPQ 资产档；版本实值=运行期 DAT_6fb592f0 未证）。
pub const CAMPAIGN_FILE_FMT: &str = "CampaignFile_V%d";
/// 读侧 PROFILE 存放域（CCampaignMenu `screen+0x408`）。
pub const CAMPAIGN_PROFILE_FIELD: u32 = 0x408;
/// PROFILE 构造体（E-0026 同名体）。
pub const PROFILE_CTOR_FN: u32 = 0x6f18_ae80;
/// 版本化名解析体（E-0134 §②/E-0156 同族）。
pub const ASSET_NAME_PARSE_FN: u32 = 0x6f32_4ad0;
/// 装载域选择体（E-0026：param 0=内部句柄族/非 0=Storm 281/280）。
pub const PROFILE_LOAD_DOMAIN_FN: u32 = 0x6f18_b1d0;
/// 装载域选择体 callers 总数（E-0160 事实⑤：恰 18，含 ctor 0x6f2a74f0、
/// [Skins] 枚举 0x6f32a2b0=E-0156、glue-data 查询 0x6f30e540=E-0149）。
pub const PROFILE_LOAD_CALLER_COUNT: usize = 18;
/// 写侧体（E-0160 事实④：`FUN_6f20db00`）。
pub const CAMPAIGNS_W3P_WRITER_FN: u32 = 0x6f20_db00;
/// 写侧存档目录搜索格式（`"%sSave\Profile%d"` 空位搜索）。
pub const SAVE_PROFILE_DIR_FMT: &str = "%sSave\\Profile%d";
/// 写侧档名格式（`"Profile%d"`）。
pub const SAVE_PROFILE_NAME_FMT: &str = "Profile%d";
/// 写侧战役进度档落名格式（**`"%s\Campaigns.w3p"`**）。
pub const CAMPAIGNS_W3P_FMT: &str = "%s\\Campaigns.w3p";
/// 落名格式串 VA（0x6f9701a8；全库唯一代码引用=0x6f20dc1e∈写侧体）。
pub const CAMPAIGNS_W3P_FMT_VA: u32 = 0x6f97_01a8;
/// 落名格式串唯一引用站。
pub const CAMPAIGNS_W3P_REF_SITE: u32 = 0x6f20_dc1e;
/// 写侧空位搜索上限（`iVar4 < 100000`）。
pub const SAVE_PROFILE_SLOT_CAP: u32 = 100_000;
/// 写侧进度对象分配尺寸（`Ordinal_401(0x488,…)`）。
pub const CAMPAIGN_PROGRESS_OBJ_SIZE: u32 = 0x488;

/// case 0x11 分支（E-0160 事实⑤：`FUN_6f2b4b50(*(screen+0x3d8))` 三支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case11Branch {
    /// `-3`：自定义战役（`FUN_6f2eae90(&DAT_6fbe5388)`）。
    CustomCampaign,
    /// `-2`：CampaignList 列表装载（`FUN_6f2eac70`）+刷新。
    ListFill,
    /// `-1`：空退。
    NoOp,
    /// `>=0`：章节选择（`FUN_6f2b0110(idx)`→`FUN_6f2eb500(path)`）。
    Chapter(u32),
}

/// case 0x11 分流（E-0160 事实⑤语义转写；入参=screen+0x3d8 当前值）。
pub fn case11_branch(param: i32) -> Case11Branch {
    match param {
        -3 => Case11Branch::CustomCampaign,
        -2 => Case11Branch::ListFill,
        -1 => Case11Branch::NoOp,
        n if n >= 0 => Case11Branch::Chapter(n as u32),
        _ => Case11Branch::NoOp,
    }
}

/// 章节解析体（`FUN_6f2b0110`：CampaignList 计数+跳空+取第 n 非空键值）。
/// "CampaignFile" 串 VA（0x6f97011c——ctor 版本化名基名）。
pub const CAMPAIGN_FILE_STR_VA: u32 = 0x6f97_011c;
/// "Mission%d" 串 VA（0x6f97bc10——0x6f2eb500 尾段节名格式）。
pub const MISSION_FMT_VA: u32 = 0x6f97_bc10;
/// "Profile%d" 串 VA（0x6f97018f——写侧档名）。
pub const SAVE_PROFILE_NAME_FMT_VA: u32 = 0x6f97_018f;
pub const CHAPTER_PATH_FN: u32 = 0x6f2b_0110;
/// 章节号反查体（`FUN_6f2b0070`：case2 消费端，逐项 `Ordinal_509` 忽略
/// 大小写比对路径→序号）。
pub const CHAPTER_INDEX_FN: u32 = 0x6f2b_0070;
/// 列表装载后刷新体（`FUN_6f2e25e0`：子件槽 0x140/0x144/300 +
/// FUN_6f0bd7c0/6f0bd630 装配重排队族，E-0140 同域）。
pub const LIST_REFRESH_FN: u32 = 0x6f2e_25e0;

// ---------------------------------------------------------------------------
// ⑦c 插入体语义模型（E-0160 事实①：§⑥f 留「未证不实现」段由该事实补证；
//    只转写判定核，分配失败回退与运行期时序不在证据范围）
// ---------------------------------------------------------------------------

/// 插入位置判定（E-0160 事实①：`param_3<0 或 >=计数` → 尾部追加，
/// 否则按索引走链插入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertPosition {
    /// 尾部追加（头哨兵侧）。
    Append,
    /// 按索引插入（游走锚 `+0x1ec` 起步进）。
    AtIndex(u32),
}

/// 插入位置判定（入参：当前计数、请求索引）。
pub fn insert_position(count: u32, index: i32) -> InsertPosition {
    if index < 0 || count <= index as u32 {
        InsertPosition::Append
    } else {
        InsertPosition::AtIndex(index as u32)
    }
}

/// 首项自动选中触发判定（E-0160 事实①：插入后计数==1 且父链可见位对
/// 非零 → 触发 FUN_6f29b880 广播选中）。
pub fn auto_select_fires(count_after_insert: u32, parent_visible: bool) -> bool {
    count_after_insert == 1 && parent_visible
}

/// 选中区间旗标置位判定（E-0160 事实①：`+0x1fc==0` 且
/// `-1<index<=*(+0x1f8)` → 置位）。
pub fn selection_flag_sets(sel_set: bool, index: i32, range_hi: u32) -> bool {
    !sel_set && index >= 0 && index as u32 <= range_hi
}

// ---------------------------------------------------------------------------
// ⑧ 版本化名注册表运行期对象模型（E-0157 认领刀：宿主/桶/节点形状对齐 §①
//    静态契约 + 负缓存语义（E-0151 §④/E-0156 ①）+ CustomSkin 域门
//    （E-0147 §①）+ 双池分配对象模型（E-0147 §②/E-0149 §②）+ 内容安装点
//    三站语义（E-0147 §①）+ GetOrAdd 语义复用 §⑥。
//    契约粒度 = 在档登记面：节点 intern 名/值串以 String 承载（原版存
//    Ordinal_507 intern 柄，E-0149 §③）；哈希由注入函数给定（Ordinal_590
//    算法未证——E-0149 仅登记调用目标 [`HASH_CALL_TARGET`]，模型语义与
//    具体哈希函数无关）。运行期时序（注册执行/装载执行）不在证据范围。
// ---------------------------------------------------------------------------

/// 节点查询结果（解析器判据 `node+0x1c != 0 才返值`，E-0147 §①/E-0151 §④）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeQuery<'a> {
    /// 命中且值非零 → 返 intern 值串。
    Hit(&'a str),
    /// 命中负条目（`+0x1c == 0`）——查询按 miss 处理。
    Negative,
    /// 未命中。
    Miss,
}

/// 注册表节点（桶内载荷；E-0147 §① 布局 {+4 hash, +0x18 名, +0x1c 值串}）。
///
/// `value = None` 即原版值 intern 柄 0 = **负条目**（E-0156 ① 终定案）；
/// 负条目唯一插入方 = 播放核装载失败路径 [`FN_INPLACE_INSERT`]（E-0151 §④）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryNode {
    /// `node+4`（Ordinal_590(名) 产物；算法未证，模型按注入值承载）。
    pub hash: u32,
    /// `node+0x18` intern 名。
    pub name: String,
    /// `node+0x1c` intern 值串；`None` = 负条目（柄 0）。
    pub value: Option<String>,
}

/// GetOrAdd 核命中形态（E-0159 事实⑤：命中返已有〔LRU 不动〕/ 新项头插）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeInsert {
    /// 命中返已有。
    Existing,
    /// 新项（LRU 双向链头插，[`CORE_LRU_HEAD_FIELD`] 链头）。
    Fresh,
}

/// 版本化名注册表宿主运行期对象模型（E-0147 §①：+0x8 计数 / +0x1c 桶基 /
/// +0x24 掩码 / +0x28 池谓词；GetOrAdd 核语义 = E-0159 事实⑤）。
///
/// 桶项步长 [`BUCKET_STRIDE`]（0xc）；掩码未初始化哨兵
/// [`CORE_UNINIT_MASK`]（-1 → 先走 rehash 桩 = 惰性扩容）；LRU 头插/
/// 命中返已有与 §⑥ [`GetOrAddModel`] 同语义（本模型承载具名节点形状）。
/// **容量策略未证**（E-0159 事实⑤同注）：扩容桶数由构造给定，不作断言。
#[derive(Debug, Clone)]
pub struct RegistryHost {
    /// `+0x24` 掩码（`-1` = 未初始化）。
    mask: u32,
    /// `+0x1c` 桶基（每桶 Vec = 0xc 桶项链的模型承载）。
    buckets: Vec<Vec<RegistryNode>>,
    /// `+0x8` 计数（grow 判据域）。
    count: u32,
    /// `+0x28` 池谓词字（bit22 = [`POOL_SELECT_BIT`]，构造期由
    /// [`FN_CDATAMGR_CTOR`] 置位，E-0156 ⑤）。
    pool_flags: u32,
    /// LRU 头插序（`this+8` 链头域语义，[`CORE_LRU_HEAD_FIELD`]；~负值
    /// 哨兵=空链）。
    lru: Vec<String>,
    /// 惰性扩容桶数（容量策略未证，构造给定）。
    rehash_bucket_count: usize,
}

impl RegistryHost {
    /// 未初始化态（`+0x24 == -1`；池谓词字清零——bit22 由 CDataMgr
    /// 构造期置位，模型侧由 [`RegistryHost::construct_cdatamgr`] 表达）。
    pub fn uninit(rehash_bucket_count: usize) -> Self {
        assert!(rehash_bucket_count > 0 && rehash_bucket_count.is_power_of_two());
        Self {
            mask: CORE_UNINIT_MASK,
            buckets: Vec::new(),
            count: 0,
            pool_flags: 0,
            lru: Vec::new(),
            rehash_bucket_count,
        }
    }

    /// CDataMgr 构造期（E-0156 ⑤：`OR [ecx+0x28],0x400000` 全库唯一
    /// 0x6f180b33）——bit22 置位 + 掩码仍待惰性扩容。
    pub fn construct_cdatamgr(&mut self) {
        self.pool_flags |= POOL_SELECT_BIT;
    }

    /// `+0x28` 池谓词字。
    pub const fn pool_flags(&self) -> u32 {
        self.pool_flags
    }

    /// `+0x8` 计数。
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// `+0x24` 掩码（`-1` = 未初始化）。
    pub const fn mask(&self) -> u32 {
        self.mask
    }

    /// LRU 头插序快照（头在前；空 = 哨兵空链）。
    pub fn lru_head_order(&self) -> &[String] {
        &self.lru
    }

    fn rehash(&mut self) {
        self.buckets = vec![Vec::new(); self.rehash_bucket_count];
        self.mask = (self.rehash_bucket_count - 1) as u32;
    }

    /// GetOrAdd 核语义（E-0159 事实⑤）：掩码未初始化 → rehash；
    /// `bucket = hash & mask` 寻桶；命中返已有（不动 LRU、不覆值）；
    /// 新项头插（值随插入落 `+0x1c`）+ `+0x8` 计数随插入生长。
    pub fn get_or_add(&mut self, hash: u32, name: &str, value: Option<String>) -> NodeInsert {
        if self.mask == CORE_UNINIT_MASK {
            self.rehash();
        }
        let idx = (hash & self.mask) as usize;
        if self.buckets[idx].iter().any(|n| n.name == name) {
            return NodeInsert::Existing;
        }
        self.buckets[idx].push(RegistryNode {
            hash,
            name: name.to_string(),
            value,
        });
        self.count += 1;
        self.lru.insert(0, name.to_string());
        NodeInsert::Fresh
    }

    /// 节点值写入体契约（[`FN_NODE_VALUE_WRITER`] 0x6f322220 = CSkinManager
    /// .cpp:0x51，E-0156 ①）：`Ordinal_590(名)` → 核 → `node+4=hash` → 名
    /// intern → `node+0x1c=值串 intern`。已有节点同名时按写入体语义覆值
    /// （intern 成对：旧值≠新值先释放再 intern，[`ORDINAL_RELEASE`]/
    /// [`ORDINAL_INTERN`]）。
    pub fn write_value(&mut self, hash: u32, name: &str, value: Option<String>) {
        if self.mask == CORE_UNINIT_MASK {
            self.rehash();
        }
        let idx = (hash & self.mask) as usize;
        if let Some(node) = self.buckets[idx].iter_mut().find(|n| n.name == name) {
            node.hash = hash;
            node.value = value;
            return;
        }
        self.buckets[idx].push(RegistryNode {
            hash,
            name: name.to_string(),
            value,
        });
        self.count += 1;
        self.lru.insert(0, name.to_string());
    }

    /// 负缓存安装（E-0151 §④：播放核装载失败路径 [`FN_INPLACE_INSERT`]——
    /// intern 名、**柄留 0** = 值 `None`）。**调用方约束**：唯一插入方 =
    /// 播放核失败路径；本模型只承载语义。
    pub fn install_negative(&mut self, hash: u32, name: &str) {
        self.write_value(hash, name, None);
    }

    /// 注册表查询体契约（[`FN_REGISTRY_QUERY`] 纯查询，E-0147 §①）：
    /// 掩码寻桶 → 名比对（Ordinal_509 形）→ `node+0x1c != 0` 判据三分。
    pub fn query(&self, hash: u32, name: &str) -> NodeQuery<'_> {
        if self.mask == CORE_UNINIT_MASK {
            return NodeQuery::Miss;
        }
        let idx = (hash & self.mask) as usize;
        match self.buckets[idx].iter().find(|n| n.name == name) {
            Some(n) => match &n.value {
                Some(v) => NodeQuery::Hit(v),
                None => NodeQuery::Negative,
            },
            None => NodeQuery::Miss,
        }
    }

    /// 解析器二段前的宿主门状态（[`REGISTRY_HOST_GATE_REF`] `==0` 门）。
    pub const fn is_installed(&self) -> bool {
        self.mask != CORE_UNINIT_MASK
    }
}

/// CustomSkin 域门形态（E-0147 §①：域指针 [`CUSTOMSKIN_PTR_VA`] 判空门 +
/// 懒建 [`FN_CUSTOMSKIN_LAZY_INIT`] + 拆除 [`FN_CUSTOMSKIN_TEARDOWN`]）。
///
/// **域查询内部（FUN_6f022250 命中 → FUN_6f022160 取值）体未开**——模型只
/// 承载门序：域对象在场时由调用方给定域查询结果（`DomainHit`），模型负责
/// 「域优先 → 缺省域二段」的顺序与判据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomSkinGate {
    /// 域指针为 0（未懒建）——解析器直走宿主门。
    Closed,
    /// 域对象在场（懒建后）；域查询结果由调用方给定（内部体未开）。
    Open,
}

/// 解析器门序模型（[`FN_NAME_RESOLVER`] 0x6f324ad0，E-0147 §①）：
/// ① CustomSkin 域优先（门 [`CustomSkinGate`]）；② 域未中 → 宿主门 +
/// [`FN_REGISTRY_QUERY`]，`node+0x1c` 非零即返；③ miss → **二段再查缺省域**。
///
/// `customskin_hit`：域门开时的域查询结果（`Some(None)`=域在档但查询 miss、
/// `Some(Some(v))`=域命中、`None`=域门关）。`default_domain`：缺省域查询
/// 结果（二段）。返回值三分同 [`NodeQuery`]（域命中值/负条目/全 miss）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveOutcome {
    /// 值命中（域或缺省域；解析器返值串）。
    Hit(String),
    /// 两段全 miss（含负条目判据）。
    Miss,
}

pub fn resolve_name(
    gate: CustomSkinGate,
    customskin_hit: Option<Option<&str>>,
    registry_hit: NodeQuery<'_>,
    default_domain_hit: NodeQuery<'_>,
) -> ResolveOutcome {
    // ① CustomSkin 域优先。
    if gate == CustomSkinGate::Open {
        if let Some(Some(v)) = customskin_hit {
            return ResolveOutcome::Hit(v.to_string());
        }
    }
    // ② 宿主门 + 注册表查询（+0x1c 非零判据在 [`RegistryHost::query`]）。
    if let NodeQuery::Hit(v) = registry_hit {
        return ResolveOutcome::Hit(v.to_string());
    }
    // ③ 二段缺省域。
    match default_domain_hit {
        NodeQuery::Hit(v) => ResolveOutcome::Hit(v.to_string()),
        _ => ResolveOutcome::Miss,
    }
}

/// 双池分配对象模型（E-0147 §②/E-0149 §②：谓词字段 `+0x28` bit22）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpritePool {
    /// HSPRITEMINI（`TAllocatedHandleObjectLeaf<CSpriteMini_,256>`；
    /// [`MINI_POOL_CAPACITY`]）。
    Mini,
    /// HSPRITEUBER/CSpriteUber_（[`UBER_POOL_CAPACITY`]；bit22 置位支）。
    Uber,
}

/// 池选择谓词求值（第二分配器 [`FN_POOL_ALLOCATOR_SECOND`] 谓词原式：
/// `(this+0x28 & 0x400000)==0` → MINI；置位 → UBER）。
pub fn pool_select(pool_flags: u32) -> SpritePool {
    if pool_flags & POOL_SELECT_BIT == 0 {
        SpritePool::Mini
    } else {
        SpritePool::Uber
    }
}

/// 第一分配器站点分类（[`FN_POOL_ALLOCATOR_PRIMARY`] 33 站点；E-0147 §②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryAllocSite {
    /// `MOV ECX,1` 直呼（30 站点）。
    DirectOne,
    /// 唯一条件双态站（[`PRIMARY_CONDITIONAL_SITE`] CALL e8；其前
    /// [`POOL_CONDITIONAL_AND_VA`] `AND ECX,0x400000` 定池）。
    Conditional,
    /// 寄存器形（[`PRIMARY_REGISTER_SITE`] `ECX=[EBX+0x20]`）。
    Register,
}

/// 站点 VA → 站点分类（登记三站逐址；未登记 VA → `None`）。
pub fn primary_site_kind(va: u32) -> Option<PrimaryAllocSite> {
    match va {
        PRIMARY_CONDITIONAL_SITE => Some(PrimaryAllocSite::Conditional),
        PRIMARY_REGISTER_SITE => Some(PrimaryAllocSite::Register),
        _ => None, // 30× MOV ECX,1 站点不带独立 VA 登记面，按常量计数承载
    }
}

/// 内容安装点三站语义（[`REGISTRY_INSTALL_SITES`]，E-0147 §①）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallSite {
    /// 0x6f1cc520：glue 对象 +0x28→+0x260 状态五分支全调。
    GlueStateBranches,
    /// 0x6f2e5ca0：切屏尾段 param_2==0 路径。
    ScreenSwitchTail,
    /// 0x6f2e6520：切屏主体 in_ECX≠0xc 分支（= [`crate::glue::cases::
    /// FN_SETSCREEN`] 同体；**"%s_V%d" 版本化名格式化消费现场**）。
    ScreenSwitchMain,
}

/// 站点 VA → 安装点（未登记 VA → `None`）。
pub fn install_site(va: u32) -> Option<InstallSite> {
    match va {
        0x6f1c_c520 => Some(InstallSite::GlueStateBranches),
        0x6f2e_5ca0 => Some(InstallSite::ScreenSwitchTail),
        0x6f2e_6520 => Some(InstallSite::ScreenSwitchMain),
        _ => None,
    }
}

impl InstallSite {
    /// 该安装点是否消费 `"%s_V%d"` 版本化名（E-0147 §①：仅切屏主体；
    /// 版本号源 [`VERSION_SOURCE_VA`]，格式化契约见
    /// `crate::glue::versioned_name`）。
    pub const fn consumes_versioned_name(self) -> bool {
        matches!(self, InstallSite::ScreenSwitchMain)
    }
}
