//! 对局流程·存读档 I/O 门/存档缓存与重载 kernel 走查/gamecache 域（E-0319 增补 Q8 等；
//! 2026-12-11 自 `flow_save.rs` 外移）。

/// 磁盘 I/O 族共享门 `FUN_6f1da950`（E-0319 增补 JGAP-EV Q8；E-0319 未决⑤定性勘正＝
/// 本体是**门**非存/读档体）。10 条全体转录：`call FUN_6f30e910; test; jne→L`→
/// `call FUN_6f30e9a0; test; jne→L`→`mov eax,1; ret`；`L: xor eax,eax; ret`——
/// 两门任一非零返 `false`（不可写盘），双零返 `true`（可写盘）。
///
/// 输入＝两门返回值非零（E-0319 增补 Q8B-EV2 §②③ 极性列填真）：
/// `single_player_gate`＝`FUN_6f30e910()`＝[`crate::camstate::state_tag_alive`]——
/// `[CNetSession+0x2288]` tag ∈ {NONE `0x4e4f4e45`, POOL `0x4c4f4f50`}（或会话空）→ 0、
/// **BNET `0x424e4554` 等其余 → 1**（tag 值域三常量见 [`NET_SESSION_TAG_DOMAIN`]，
/// 以 dword 值为准；R150 prose `'LOOP'` 串装饰读法作废）；
/// `replay_active_gate`＝`FUN_6f30e9a0()`＝[`net_session_in_game_latch`]——
/// `[session+0x610]==1`（值域 {0,1}＝对局会话在局门；R150「录像门」标签收窄——
/// 录像回放∈会话内、单机对局同在局，E-0278 面①同体全局门）。产品经会话宿主窄输入
/// 承载（[`crate::script_runtime::tick_exec::TickExecCore`] 的 `multiplayer`/`replay`，
/// M2-W 单一真相，输入建模不变）。
#[inline]
pub fn disk_io_gate(single_player_gate: bool, replay_active_gate: bool) -> bool {
    !(single_player_gate || replay_active_gate)
}

/// `FUN_6f1da950` 门 E8 调用者七站（jgap-ev-static §Q8 门共享面行；E-0319 增补
/// Q8B-EV2 §① 六站门序逐字节定谳）：站址落在（native 入口, 次一 native 入口）区间内
/// （`evidence/summaries/e0211-natives.txt` Game.dll 行块）＝磁盘 I/O 族逐名共享；
/// 第 4 列＝门站偏移（+0x17..+0x1e 近入口，Reload +0x7）。
///
/// **六站一律「门→路径检查 `FUN_6f1e2580`」序（盘门居首）**；逐站体内序（A5 listing）：
/// CopySaveGame＝门→事件窗（FUN_6f1e5d90+`add eax,0x80200` 双比较 0x80303/0x80300）→
/// 计数门 `[host+0x3e8]<0x10`（jge 拒）→**inc+写回（0x6f1dba49-4a）→串解析
/// FUN_6f1fba20×2→路径检查×2（0x6f1dba75/0x6f1dbaa8）——路径失败也已计数**（gate-reject
/// 不计数不变）；SaveGame＝门→串解析 FUN_6f0516f0（resolved null/空串双站 0x6f1f36fd/
/// 0x6f1f3701）→危险串预检 [`SAVE_GAME_DANGER_LITERALS`]（FUN_6f81915a×2）→重入锁
/// `[host+0x3e4]`→置锁 1→路径检查（0x6f1f374f，置锁后；其拒集＝预检集→预检过则恒过
/// ＝引擎死支沿注）；LoadGame＝门→raw null 站（0x6f1f0657）→串解析→路径检查；
/// SaveGameExists＝门→串解析→路径检查（**返回值弃置** 0x6f1f380e-14 直落 FUN_6f156850
/// ——该名拒面语义归 FUN_6f156850 深体，E-0328「拒 ../:」归位待复核＝勘误候选登记）；
/// Remove/Rename＝门→串解析(×2)→路径检查(×2)。R150 prose「+0x11b／盘门居末」双重勘误
/// （+0x11b 系 −0x6f1db8f0 错基，实际入口 0x6f1db9f0）。
/// `SaveGameCache` 0x6f1f3790 **不在列**——其体不经本门（解析 null→静默；写档核
/// FUN_6f2293b0 头站自带门链 FUN_6f30e9a0/FUN_6f30e910——见 [`CACHE_KERNEL_GATE_CHAIN`]）。
/// `(native 名, native 入口, 门站址, 门站偏移)`。
pub const DISK_IO_GATE_SITES: [(&str, u32, u32, u32); 7] = [
    ("CopySaveGame", 0x6f1d_b9f0, 0x6f1d_ba0b, 0x1b),
    ("LoadGame", 0x6f1f_0630, 0x6f1f_064e, 0x1e),
    ("ReloadGameCachesFromDisk", 0x6f1f_2c40, 0x6f1f_2c47, 0x7),
    ("RemoveSaveDirectory", 0x6f1f_2e10, 0x6f1f_2e27, 0x17),
    ("RenameSaveDirectory", 0x6f1f_3010, 0x6f1f_302b, 0x1b),
    ("SaveGame", 0x6f1f_36d0, 0x6f1f_36e7, 0x17),
    ("SaveGameExists", 0x6f1f_37c0, 0x6f1f_37d7, 0x17),
];

/// SaveGame 危险串预检字面量（`FUN_6f81915a(path, lit)` ×2 实参直读；E-0319 增补
/// Q8B-EV2 A5：`0x6f962f38 = b'..\x00\x00'`／`0x6f9670d0 = b':\x00\x00\x00'`；
/// 命中（返非零）即置锁前拒——E-0328「拒 ../: 经 0x6f1e2580」并叙勘正＝危险串属
/// 预检 FUN_6f81915a 非路径检查器）。`(字面量, 串 VA)`。
pub const SAVE_GAME_DANGER_LITERALS: [(&str, u32); 2] = [("..", 0x6f962_f38), (":", 0x6f967_0d0)];

// ===== C18：`[CNetSession+0x2288]` tag 域全谱（E-0319 增补 Q8B-EV2 §②，.text
// disp32=0x2288 全扫描 13 站）=====

/// BNet tag `0x424e4554`（BE 读 "BNET"；EV2 新录——比较域站 FUN_6f30d990 0x6f30d9a4，
/// E-0213/E-0231 均未录）。NONE/POOL 正身＝[`crate::camstate::STATE_TAG_NONE`]/
/// [`crate::camstate::STATE_TAG_POOL`]（const join 单源不复制）。
pub const NET_SESSION_TAG_BNET: u32 = 0x424e_4554;

/// tag 三常量表（值域定谳；imm 写站恰双站＝ctor FUN_6f3011e0 0x6f301444／teardown
/// FUN_6f30d6f0 0x6f30d70a（伴 `[+0x228c]=0`）、动态写恰一站＝FUN_6f30e610 信息装配
/// BNet 带 0x6f30e7ca；串装饰读序两形并存（POOL=LE "POOL"／BNET·NONE=BE 读）**以
/// dword 值为准**——E-0213 增补#2 NONE 勘误收口＝0x4e4f4e45 非 0x454e4f4e）。
pub const NET_SESSION_TAG_DOMAIN: [(&str, u32); 3] = [
    ("NONE", crate::camstate::STATE_TAG_NONE),
    ("POOL", crate::camstate::STATE_TAG_POOL),
    ("BNET", NET_SESSION_TAG_BNET),
];

/// `FUN_6f30d990` BNet tag 卫门值取体（`cmp [x+0x2288],0x424e4554; jne→0;
/// mov eax,[x+0x228c]; ret`）：tag==BNET 返 `[+0x228c]` 信息值，否则 0。
/// FUN_6f30cd70（11 条）＝FUN_6f30e910（49B，[`crate::camstate::state_tag_alive`]
/// 语义）同构孪生（thiscall 直读版，无 FUN_6f04efb0 会话进入；同 POOL/NONE 对→0/1）；
/// FUN_6f30e2d0＝纯 getter（`mov eax,[x+0x2288]; ret`）。
pub fn net_session_tag_bnet_info(tag: u32, info_0x228c: u32) -> u32 {
    if tag == NET_SESSION_TAG_BNET {
        info_0x228c
    } else {
        0
    }
}

// ===== C19：`[CNetSession+0x610]` 值域 {0,1} 双投影（E-0319 增补 Q8B-EV2 §③，
// .text disp32=0x610 全扫描 58 站＝会话带 28＋带外 30 他域异物）=====

/// 会话带 imm 写方全谱 {0×5, 1×1}（ctor FUN_6f3011e0 0x6f3014fc／walk 前置态机
/// FUN_6f3098d0 0x6f309b3c·0x6f309bca／**GameCreate/Join latch 1 站 0x6f309c07**／
/// 会话复位 FUN_6f311f50 0x6f312194；会话带零 `[reg]` 动态写站；寄存器算址写站未扫
/// ＝负结论限 direct disp32 域）⇒ 值域定谳 `{0,1}`：0=无会话（ctor 初装/复位/前置）、
/// 1=对局会话 latch。槽读法（时钟泵 `imul [x+0x610],0x304` 槽索引 0x6f30ff3a/
/// 0x6f311045、发送门 FUN_6f30f1b0 入站槽==`[+0x610]` 等）与布尔读法＝同值域两投影。
pub const NET_SESSION_LATCH_DOMAIN: [u32; 2] = [0, 1];

/// `FUN_6f30e9a0` 布尔投影（`cmp [x+0x610],1; sete al`，29B/8 条全录）＝
/// **对局会话在局门**（原「录像门」标签收窄——录像回放∈会话内、单机对局同在局；
/// 磁盘 I/O 族门语义不变）。同体消费：FUN_6f30e320 `cmp [x+0x610],0`→流逝 1.0 形
/// （E-0313 契约字节对合）。
#[inline]
pub fn net_session_in_game_latch(latch_0x610: u32) -> bool {
    latch_0x610 == 1
}

// ===== C20：写档核/重载核/两真体站级转录（E-0319 增补 Q8B-EV2 §④⑤）。
// 以证据闭合度为界：门链/名串/帧构站与版本门落码；容器压缩/AsyncFile/磁盘写入
// ＝E-0214/E-0092 映射域边界沿留（不落码不冒充）。=====

/// CAgent 基 tag `'lga+'`（`0x2b61676c`；E-0319 §4 校验器阶梯 36 份同值——
/// FUN_6f1cf890 解析梯同常量再证＝未决① 4CC 归属旁证）。
pub const CAGENT_TAG_LGA_PLUS: u32 = 0x2b61_676c;

/// 写档核/重载核共享门链五站（两核同构段：写档核 0x6f2293e2..0x6f229423／重载核
/// 0x6f21a360..0x6f21a3d8）。`pass_when`＝该站返回值语义（`false`＝`==0` 通过——
/// 前两门已闭合＝会话窄输入承载；`true`＝`!=0` 通过——后三站体未入档＝决策链
/// 显式输入，沿留）。
pub const CACHE_KERNEL_GATE_CHAIN: [(&str, u32, bool); 5] = [
    ("FUN_6f30e9a0", 0x6f30_e9a0, false),
    ("FUN_6f30e910", 0x6f30_e910, false),
    ("FUN_6f214220", 0x6f21_4220, true),
    ("FUN_6f209810", 0x6f20_9810, true),
    ("FUN_6f215550", 0x6f21_5550, true),
];

/// 写档核/重载核共享门链输入（前两门＝C19/C18 会话窄输入投影；后三门＝体未入档的
/// 宿主显式输入，`None`＝未注入沿留——决策链在该站登记未解析，不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheKernelGateInputs {
    /// `FUN_6f30e9a0()==1`（在局，站 0x6f2293e2/0x6f21a360）→ abort。
    pub in_game: bool,
    /// `FUN_6f30e910()==1`（非单机，站 0x6f2293ef/0x6f21a36d）→ abort。
    pub not_single: bool,
    /// `FUN_6f214220()==0` → abort（体未入档）。
    pub gate_214220_zero: Option<bool>,
    /// `FUN_6f209810()==0` → abort（体未入档）。
    pub gate_209810_zero: Option<bool>,
    /// `FUN_6f215550()==0` → abort（体未入档）。
    pub gate_215550_zero: Option<bool>,
    /// `FUN_6f0516f0([cache+0x24])` cache 名串解析非 null（写档核站 0x6f229439
    /// test/je；重载核 0x6f21a43e）。
    pub cache_name_resolved: bool,
}

/// 写档核 `FUN_6f2293b0`（382B/103 条，0x6f2293b0..0x6f22952e；SEH 帧 `sub esp,0x454`）
/// 站级决策结果（abort 形＝`xor eax,eax` 返 0，站 0x6f229510；**栈参 gamecache 句柄
/// `[ebp+8]` 零站未读＝效验 token 语义**——SaveGameCache 0x6f1f3790 尾跳 0x6f1f37af
/// jmp 形＝其触发站，E-0214 未决②闭半）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheWriteKernelOutcome {
    /// 门链 abort（站返回值＝abort 形；站名＋VA）。
    GateAbort(&'static str, u32),
    /// 深体门显式输入未注入（沿留——不猜，站名＋VA）。
    GateUnresolved(&'static str, u32),
    /// cache 名串 null（`FUN_6f0516f0` 站 0x6f229431/0x6f229437 test/je）。
    NameStringNull,
    /// `[ctx+0x64] cmp 0x400; jae`（站 0x6f229496/0x6f22949b）跳写体——store 已构
    /// （FUN_6f2f1980(0x800,1)）、头未写。
    IndexOobSkip {
        /// `[ctx+0x64]` 索引。
        index_0x64: u32,
    },
    /// `cmp [ebp-0x44c],0x800000; ja`（站 0x6f2294c2/0x6f2294cc；伪码 <0x800001 的
    /// 字节等价形）跳写体。
    PayloadTooLargeSkip {
        /// 写体字节读数。
        payload_bytes: u32,
    },
    /// 过全链：路径拼（FUN_6f120634/6f12063a×2，分隔 `[0x6fa6acc0]`）→store 构→
    /// FUN_6f04e110(idx)+FUN_6f1fd040(store,ctx+0x3c)+FUN_6f78b3e0→写体
    /// FUN_6f2f2a50(store, 路径, FUN_6f30e2b0(), 0x1b, 0x17ab)（FUN_6f30e2b0 消费站
    /// 0x6f2294d5 E-0214 对合）→头写 FUN_6f2f2bd0→dtor FUN_6f2f1c20（容器压缩/
    /// AsyncFile 盘面映射域＝E-0092/E-0214 沿留）。
    Commit,
}

/// 写档核站级决策链转录（门链序＝[`CACHE_KERNEL_GATE_CHAIN`]→名串→0x400 门→
/// 0x800000 门→Commit 站集）。
pub fn save_cache_write_kernel_walk(
    gates: &CacheKernelGateInputs,
    ctx_index_0x64: u32,
    payload_bytes_0x44c: u32,
) -> CacheWriteKernelOutcome {
    if gates.in_game {
        return CacheWriteKernelOutcome::GateAbort("FUN_6f30e9a0", 0x6f30_e9a0);
    }
    if gates.not_single {
        return CacheWriteKernelOutcome::GateAbort("FUN_6f30e910", 0x6f30_e910);
    }
    for (name, va, zero) in [
        ("FUN_6f214220", 0x6f21_4220, gates.gate_214220_zero),
        ("FUN_6f209810", 0x6f20_9810, gates.gate_209810_zero),
        ("FUN_6f215550", 0x6f21_5550, gates.gate_215550_zero),
    ] {
        match zero {
            None => return CacheWriteKernelOutcome::GateUnresolved(name, va),
            Some(true) => return CacheWriteKernelOutcome::GateAbort(name, va),
            Some(false) => {}
        }
    }
    if !gates.cache_name_resolved {
        return CacheWriteKernelOutcome::NameStringNull;
    }
    if ctx_index_0x64 >= 0x400 {
        return CacheWriteKernelOutcome::IndexOobSkip {
            index_0x64: ctx_index_0x64,
        };
    }
    if payload_bytes_0x44c > 0x800_000 {
        return CacheWriteKernelOutcome::PayloadTooLargeSkip {
            payload_bytes: payload_bytes_0x44c,
        };
    }
    CacheWriteKernelOutcome::Commit
}

/// 重载核 `FUN_6f21a330`（583B/155 条，0x6f21a330..0x6f21a577；`ret 4`）专有站输入
/// （门链共享 [`CacheKernelGateInputs`]；路径拼＝RCString(vt 0x6f952f7c)：esi
/// （FUN_6f209810 出参）==0→`"Save\WorldEdit\"` 0x6f970750／else 分隔 0x6fa6acc0，
/// ＋`"Campaigns.w3v"` 0x6f9670ec＋ctx+0x24）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReloadKernelSourceInputs {
    /// OR 链第一支：源档存在查询 `FUN_6f156850(path)≠0`（站 0x6f21a447/0x6f21a44f）。
    pub campaign_entry_exists: bool,
    /// OR 链第三支：`FUN_6f2293b0(ctx)≠0`（写档核重写支，站 0x6f21a459/0x6f21a45e）。
    pub write_kernel_ok: bool,
    /// 栈参 `param_1`（≠0 臂＝FUN_6f21ae40(0)+`[ctx+0x64]=0` 复位，站 0x6f21a4b6/
    /// 0x6f21a4c0；ReloadGameCachesFromDisk 薄转发 FUN_6f226c50 传 1、惰建零参臂传 0）。
    pub param_1: u32,
    /// OR 链后头读 `FUN_6f2f2830`（站 0x6f21a47c/0x6f21a481）。
    pub header_read_ok: bool,
    /// store(0x800,1) 开读 `FUN_6f2f2530`（站 0x6f21a4a9/0x6f21a4ae）。
    pub store_open_ok: bool,
}

/// 重载核站级决策结果（`[ebp-0x46c]`＝头读出参版本；失败臂均 esi=0 → eax=0）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReloadKernelOutcome {
    /// 门链 abort（同 [`CacheWriteKernelOutcome::GateAbort`]）。
    GateAbort(&'static str, u32),
    /// 深体门显式输入未注入（沿留）。
    GateUnresolved(&'static str, u32),
    /// OR 链全零（entry 不存在 ∧ param_1==0 ∧ 写档核失败；站 0x6f21a485）。
    SourceMissing,
    /// 头读 `FUN_6f2f2830==0`（站 0x6f21a483→0x6f21a485）。
    HeaderReadFail,
    /// store 开读 `FUN_6f2f2530==0`（站 0x6f21a4b0→0x6f21a530）。
    StoreOpenFail,
    /// `[ebp-0x46c] < 0x1182` 旧格式支（站 0x6f21a4c7/0x6f21a4d1 jae 反向）：
    /// FUN_6f214680("Campaigns.w3v",1)→FUN_6f206980→FUN_6f2293b0 重写→esi=1。
    LegacyFormatRewritten {
        /// 头读出参版本。
        saved_version: u32,
    },
    /// `≥ 0x1182` 新格式支（站 0x6f21a4d1 jae→0x6f21a500）：FUN_6f04d490 出参→
    /// `[ctx+0x64]`←版本→FUN_6f1fbe80→esi=1。
    CurrentFormatIngested {
        /// 头读出参版本。
        saved_version: u32,
    },
}

/// 重载核站级决策链转录（门链→OR 链→头读→store 开读→param_1 臂→0x1182 版本门；
/// `param_1≠0` 臂在 store 开读成功后、版本门前执行＝站序沿注）。
pub fn reload_game_caches_kernel_walk(
    gates: &CacheKernelGateInputs,
    source: &ReloadKernelSourceInputs,
    saved_version_0x46c: u32,
) -> ReloadKernelOutcome {
    if gates.in_game {
        return ReloadKernelOutcome::GateAbort("FUN_6f30e9a0", 0x6f30_e9a0);
    }
    if gates.not_single {
        return ReloadKernelOutcome::GateAbort("FUN_6f30e910", 0x6f30_e910);
    }
    for (name, va, zero) in [
        ("FUN_6f214220", 0x6f21_4220, gates.gate_214220_zero),
        ("FUN_6f209810", 0x6f20_9810, gates.gate_209810_zero),
        ("FUN_6f215550", 0x6f21_5550, gates.gate_215550_zero),
    ] {
        match zero {
            None => return ReloadKernelOutcome::GateUnresolved(name, va),
            Some(true) => return ReloadKernelOutcome::GateAbort(name, va),
            Some(false) => {}
        }
    }
    if !source.campaign_entry_exists && source.param_1 == 0 && !source.write_kernel_ok {
        return ReloadKernelOutcome::SourceMissing;
    }
    if !source.header_read_ok {
        return ReloadKernelOutcome::HeaderReadFail;
    }
    if !source.store_open_ok {
        return ReloadKernelOutcome::StoreOpenFail;
    }
    if saved_version_0x46c < 0x1182 {
        ReloadKernelOutcome::LegacyFormatRewritten {
            saved_version: saved_version_0x46c,
        }
    } else {
        ReloadKernelOutcome::CurrentFormatIngested {
            saved_version: saved_version_0x46c,
        }
    }
}

/// `FUN_6f1c3170`（42B/15 条）gamecache 上下文惰建臂：`cmp [host+0x400],0`→零则
/// `FUN_6f1c12d0(0,0,0;ctxslot)` 惰建＋**建后即 `push 0; call FUN_6f21a330`**（重载核
/// 零参臂＝param_1=0 跳过 FUN_6f21ae40/`[ctx+0x64]` 复位臂）→返 `[host+0x400]`
/// （E-0319 §2「惰性建」读法补全；全消费方＝InitGameCache/Store*/SaveGameCache/
/// ReloadGameCachesFromDisk 链在档）。`lazy_create`＝FUN_6f1c12d0 惰建体（未入档
/// 沿留）的宿主供给面；返 `(槽值, 惰建发生, 建后零参重载核运行)`。零参臂读盘面
/// （Campaigns.w3v）＝E-0092 映射域沿留。
pub fn gamecache_ctx_ensure(slot_400: u32, lazy_create: impl FnOnce() -> u32) -> (u32, bool, bool) {
    if slot_400 == 0 {
        (lazy_create(), true, true)
    } else {
        (slot_400, false, false)
    }
}

/// `FUN_6f1cf890`（310B/112 条）gamecache 句柄解析梯布尔投影：null→0（`false`，
/// `test esi,esi` 零返形）→会话进入 FUN_6f1c3200(`[0x6fbe4238]`)→句柄表链
/// （FUN_6f268380/FUN_6f1d3d20/FUN_6f037350）→**'lga+' tag 门**（`cmp [x+0xc],
/// 0x2b61676c; sete cl; cmovne`）∧**存活门**（`[x+0x20]==0` 为活）→返对象（`true`）
/// ＋`inc [rec+4]` 引用计数（站 0x6f1cf92f）→TRefCnt 尾三释放＝栈面沿注不建模；
/// 任一门败→0。E-0319 §4 校验器阶梯同款全形。
pub fn gamecache_resolve_ladder(null_handle: bool, tag_0xc: u32, alive_0x20_zero: bool) -> bool {
    !null_handle && tag_0xc == CAGENT_TAG_LGA_PLUS && alive_0x20_zero
}
