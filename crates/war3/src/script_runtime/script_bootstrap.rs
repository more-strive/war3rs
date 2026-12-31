//! 脚本引导（game_client 实际地图入口的 JASS 执行链接线；2026-11-17 断口消除刀；
//! 2026-12-28 O-4 由 `bin/game_client/script_bootstrap.rs` 迁入 lib，模块路径
//! `crate::script_runtime::script_bootstrap`）。
//!
//! **消除的断口**：本入口此前只做 war3map.j 字节扫描门（`jass_gate_from_source`
//! ——token 级统计，非执行面），执行车道只在 `war3_game` bin 的 `--script` 路径
//! 存在。本模块把既有三文件装载/编译/引导/GameTick 接口（E-0211 增补J3/K；
//! `script_runtime::boot`+`script_runtime::compiler`+`WorldEntryChain::install_
//! script_lane`/`script_boot_config`/`script_run_main`）接到实际地图入口，
//! 并如实暴露脚本失败（缺文件/编译失败/非完成结果=结构化失败或受阻，禁
//! 「正常退出即启动成功」）。
//!
//! **两站两时点（E-0211 J3 §5 时序定谳——不因复用入口而抄错先后序）**：
//! - **config@装载核期**（`FUN_6f1e99f0`，装载核调用点 0x6f1c61fb）：三文件
//!   编译单元→建 Instance→run-by-name("config", run_init=**1**)→`<init>` 链
//!   先行〔各 [`crate::script_runtime::boot::BOOT_OP_LIMIT`]，结果如实收集不设门〕
//!   →config 结果**==1 才算装载核过**（EAX==1 判定）——本模块在 `begin_world`
//!   **之前**执行该站；
//! - **main@世界启动期**（`FUN_6f1ef710`，唯一 caller=`FUN_6f1c7fe0` 世界启动
//!   编排本体——e0063 调用点 0x28505b 在启动体 SetScreen 之后）：run-by-name
//!   ("main", run_init=**0**)，结果==1 判定——本模块在 `begin_world` **之后**
//!   执行该站（引擎序=启动体 FUN_6f1c5bb0 十三段成功尾→FUN_6f1c7fe0）。
//!   main 非完成=**结构化受阻**（不假开局：不开跑站、不进帧循环、退出码非 0）。
//!
//! **三文件来源=生效覆盖序（勘正 war3_game 的单档来源）**：`--script --corpus`
//! 旧路径只开 war3.mpq；生效覆盖序按 E-0044 键值降序=War3Patch(8)>War3xLocal(3)
//! >War3x(1)>war3(0)（E-0130 生效清单实证：`Scripts\common.j` 胜者=War3Patch
//! 166,690B、`Scripts\Blizzard.j` 胜者=War3Patch 451,847B——war3.mpq 的
//! scripts\ 份 113,082/296,643B **被覆盖非生效源**）。地图档=E-0098 嵌套挂载
//! 面（嵌套档覆盖基档版），本 store 置于链首。逐文件先按名直查后 `scripts\`
//! 前缀回落=`boot::load_with_scripts_fallback`（FUN_6f1f0910）原样消费。
//!
//! **边界**：不实现 JASS 编译器/VM/tick_exec/装载遍本体（各归其模块）；本模块
//! 只做链侧接缝+逐阶段审计报告+失败面结构化。编译器直接消费 lib 模块
//! `crate::script_runtime::compiler`（2026-12-28 O-4 收编，不再 `#[path]` 双编译）。
//! GameTick 车道驱动=FrameDriver 帧泵既有面（`WorldTickHost` 定时器域读数=宿主显式供给）。

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::jass::stream::{StreamLoadError, EXIT_COMPLETED};
use crate::loader::installroot::ARCHIVE_OPEN_TABLE;
use crate::mapload::MapArchive;
use crate::mpq::{Archive, CryptTable};
use crate::objdb::EffectChain;
use crate::script_runtime::boot::{
    self, FileStore, RunOutcome, ScriptNameResolution, UnitLoadError,
};
use crate::script_runtime::stream_vm::{VmError, VmExit};
use crate::world_entry::WorldEntryChain;
use crate::world_runtime::ai::drive::{AiCompiledUnit, AiScriptUnitSource, AiUnitFailure};

/// 编译器模块（lib 内 `crate::script_runtime::compiler`；2026-12-28 O-4 收编，
/// 原 `#[path]` 双编译接入撤销）。
pub use crate::script_runtime::compiler;

use crate::script_runtime::compiler::{compile_unit, CompileError, CompileOptions, SourceFile};

// ===== 生效覆盖序脚本档链（FileStore 实装） =====

/// 一条已生效读面（审计：文件名形态+来源档名+字节数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TracedRead {
    /// 请求名（`common.j` 或回落名 `scripts\common.j`）。
    pub served_name: String,
    /// 来源档（"map"=地图档嵌套挂载面；否则安装根档名）。
    pub source: &'static str,
    pub bytes: usize,
}

/// 生效覆盖序脚本 store：地图档（嵌套挂载面，链首）+安装根四档
/// （查找优先序=键降序 E-0044/E-0130：War3Patch(8)→War3xLocal(3)→War3x(1)
/// →war3(0)）。读面成功路径逐条 trace（审计面）；使用 `Mutex` 满足
/// `AiScriptUnitSource + Send + Sync` 并发约束（E-0330 G12）。
pub struct ChainScriptStore {
    map: Mutex<MapArchive>,
    /// 查找序=优先序（开档序 ARCHIVE_OPEN_TABLE=war3→War3x→War3xLocal→
    /// War3Patch，构造时反转为键降序）。
    game: Vec<(&'static str, Mutex<Archive>)>,
    crypt: CryptTable,
    reads: Mutex<Vec<TracedRead>>,
}

impl fmt::Debug for ChainScriptStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let game_order: Vec<&'static str> = self.game.iter().map(|(tag, _)| *tag).collect();
        let reads_count = self.reads.lock().map(|r| r.len()).unwrap_or(0);
        f.debug_struct("ChainScriptStore")
            .field("game_order", &game_order)
            .field("reads_count", &reads_count)
            .finish()
    }
}

/// store 构造失败（地图档/安装档开档面；字段=诊断面，Debug 输出承载）。
#[derive(Debug)]
#[allow(dead_code)]
pub enum StoreError {
    MapOpen(std::io::Error),
    ArchiveOpen(&'static str, std::io::Error),
}

impl ChainScriptStore {
    /// 开地图档+安装根四档（开档序=ARCHIVE_OPEN_TABLE 表序；查找序=键降序
    /// ——构造即反转，`open_archive_chain` 的插入序键语义 E-0044/E-0130）。
    pub fn open(root: &Path, map_path: &Path) -> Result<Self, StoreError> {
        let map = MapArchive::open(map_path).map_err(StoreError::MapOpen)?;
        let mut game: Vec<(&'static str, Mutex<Archive>)> = Vec::new();
        for (name, _key, _flags) in ARCHIVE_OPEN_TABLE.iter() {
            let path = root.join(name);
            let arch = Archive::open(&path).map_err(|e| StoreError::ArchiveOpen(name, e))?;
            game.push((name, Mutex::new(arch)));
        }
        game.reverse();
        Ok(ChainScriptStore {
            map: Mutex::new(map),
            game,
            crypt: CryptTable::new(),
            reads: Mutex::new(Vec::new()),
        })
    }

    fn record_read(&self, name: &str, source: &'static str, bytes: usize) -> TracedRead {
        let trace = TracedRead {
            served_name: name.to_string(),
            source,
            bytes,
        };
        self.reads
            .lock()
            .expect("ChainScriptStore reads lock")
            .push(trace.clone());
        trace
    }
}

impl FileStore for ChainScriptStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        self.read_with_trace(name).map(|(bytes, _)| bytes)
    }
}

/// 引导装载面（[`ChainScriptStore`] 的泛化形——测试侧以最小脚本 store 注入
/// 同一入口函数；语义=按名读+在档性+审计 trace）。
pub trait ScriptStore: FileStore {
    /// 在档性（Storm!288 同形：存在判定不读体）。
    fn exists(&self, name: &str) -> bool;
    /// 本轮成功读面 trace 快照（审计面；无 trace 能力=空表）。
    fn reads(&self) -> Vec<TracedRead> {
        Vec::new()
    }
    /// 按名读取并带回实际归档来源 trace（默认回退到 `FileStore::read`）。
    fn read_with_trace(&self, name: &str) -> Option<(Vec<u8>, TracedRead)> {
        let bytes = self.read(name)?;
        let trace = TracedRead {
            served_name: name.to_string(),
            source: "store",
            bytes: bytes.len(),
        };
        Some((bytes, trace))
    }
}

impl ScriptStore for ChainScriptStore {
    fn exists(&self, name: &str) -> bool {
        if self
            .map
            .lock()
            .expect("ChainScriptStore map lock")
            .contains(name.as_bytes())
        {
            return true;
        }
        let nb = name.as_bytes();
        self.game.iter().any(|(_, a)| {
            a.lock()
                .expect("ChainScriptStore archive lock")
                .find(&self.crypt, nb)
                .is_some()
        })
    }

    fn reads(&self) -> Vec<TracedRead> {
        self.reads
            .lock()
            .expect("ChainScriptStore reads lock")
            .clone()
    }

    fn read_with_trace(&self, name: &str) -> Option<(Vec<u8>, TracedRead)> {
        // 地图档先（嵌套挂载覆盖面，E-0098）；后安装档按键降序（E-0044/E-0130）。
        if let Ok(bytes) = self
            .map
            .lock()
            .expect("ChainScriptStore map lock")
            .read(name.as_bytes())
        {
            let trace = self.record_read(name, "map", bytes.len());
            return Some((bytes, trace));
        }
        self.read_install_file(name)
    }
}

impl ChainScriptStore {
    /// Read an installation resource without applying map overrides.
    pub fn read_install_file(&self, name: &str) -> Option<(Vec<u8>, TracedRead)> {
        let nb = name.as_bytes();
        for (tag, a) in &self.game {
            if let Ok(bytes) = a
                .lock()
                .expect("ChainScriptStore archive lock")
                .read_file(&self.crypt, nb)
            {
                let trace = self.record_read(name, tag, bytes.len());
                return Some((bytes, trace));
            }
        }
        None
    }

    /// 地图档域按名读取（E-0337 MENU-E0337-EV2 ②：`war3mapMisc.txt` 覆盖档
    /// 挂载域=地图档（`FUN_6f6d7d60` 挂载体实开文件）；安装四档不参与本读取
    /// ——语料无「覆盖档在安装 MPQ」形态，其引擎可见性面未证＝沿留）。
    pub fn read_map_file(&self, name: &[u8]) -> Option<Vec<u8>> {
        let mut map = self.map.lock().expect("ChainScriptStore map lock");
        map.read(name).ok()
    }
}

// ===== AI 三文件编译单元供给器（E-0330 G12 / Q1.2 + E-0130） =====

/// 一次 AI 三文件编译单元供给的审计记录（请求名、实际来源归档与字节数、编译读数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiUnitAudit {
    pub requested_script: String,
    pub common_j: TracedRead,
    pub common_ai: TracedRead,
    pub script: TracedRead,
    pub words: usize,
    pub symbols: usize,
    pub unsupported: usize,
}

/// 可在供给器所有权移交给 [`WorldEntryChain`] 后继续读取的审计句柄。
#[derive(Debug, Clone, Default)]
pub struct AiUnitAuditLog {
    entries: Arc<Mutex<Vec<AiUnitAudit>>>,
}

impl AiUnitAuditLog {
    /// 读取迄今已成功供给的 AI 三文件单元审计快照。
    pub fn snapshot(&self) -> Vec<AiUnitAudit> {
        self.entries.lock().expect("AiUnitAuditLog lock").clone()
    }

    fn push(&self, entry: AiUnitAudit) {
        self.entries
            .lock()
            .expect("AiUnitAuditLog lock")
            .push(entry);
    }
}

/// 基于 [`ScriptStore`] 的 AI 三文件编译单元供给器（E-0330 G12）。
///
/// 生产入口以 [`ChainScriptStore`] 实例化（地图档链首 E-0098 → 安装根四档键降序
/// `War3Patch(8) > War3xLocal(3) > War3x(1) > war3(0)` E-0044/E-0130）。按
/// `CAiPlayer::StartScript@0x6f8a0b00` 固定序装载并编译
/// `{common.j, common.ai, <请求脚本名>}`，交付 [`AiCompiledUnit`]：
/// - 逐文件先按原名直查，再按 `scripts\<名>` 回落（与 `FUN_6f1f0910` /
///   `boot::load_with_scripts_fallback` 同序）；
/// - 严禁硬编码回退任何默认 `.ai` 文件名；空名返 [`AiUnitFailure::NameUnavailable`]，
///   任一文件不可得、非 UTF-8 或编译失败返 [`AiUnitFailure::Unavailable`]。
#[derive(Debug)]
pub struct StoreAiUnitSource<S: ScriptStore + Send + Sync + fmt::Debug> {
    store: S,
    audits: AiUnitAuditLog,
}

/// 生产路径 AI 供给器类型别名（绑定 [`ChainScriptStore`] E-0130 生效覆盖序）。
pub type ChainAiScriptUnitSource = StoreAiUnitSource<ChainScriptStore>;

impl<S: ScriptStore + Send + Sync + fmt::Debug> StoreAiUnitSource<S> {
    pub fn new(store: S) -> Self {
        StoreAiUnitSource {
            store,
            audits: AiUnitAuditLog::default(),
        }
    }

    /// 取得只读审计句柄（可在移交 `Box<dyn AiScriptUnitSource>` 前保存）。
    pub fn audit_log(&self) -> AiUnitAuditLog {
        self.audits.clone()
    }
}

/// 逐文件先原名直查，后 `scripts\` 前缀回落（与 `boot::load_with_scripts_fallback`
/// 同序，并保留实际命中的来源归档与字节数）。
fn load_ai_file_with_fallback<S: ScriptStore>(
    store: &S,
    name: &str,
) -> Option<(Vec<u8>, TracedRead)> {
    store
        .read_with_trace(name)
        .or_else(|| store.read_with_trace(&format!("scripts\\{name}")))
}

impl<S: ScriptStore + Send + Sync + fmt::Debug> AiScriptUnitSource for StoreAiUnitSource<S> {
    fn ai_script_unit(&self, script: &str) -> Result<AiCompiledUnit, AiUnitFailure> {
        if script.is_empty() {
            return Err(AiUnitFailure::NameUnavailable);
        }
        // E-0330 Q1.2（CAiPlayer::StartScript@0x6f8a0b00）：
        // 严格按 common.j → common.ai → 请求脚本名三文件序装载。
        let (common_j_bytes, common_j_trace) = load_ai_file_with_fallback(&self.store, "common.j")
            .ok_or_else(|| {
                AiUnitFailure::Unavailable("common.j 不可得（含 scripts\\ 回落）".to_string())
            })?;
        let (common_ai_bytes, common_ai_trace) =
            load_ai_file_with_fallback(&self.store, "common.ai").ok_or_else(|| {
                AiUnitFailure::Unavailable("common.ai 不可得（含 scripts\\ 回落）".to_string())
            })?;
        let (script_bytes, script_trace) = load_ai_file_with_fallback(&self.store, script)
            .ok_or_else(|| {
                AiUnitFailure::Unavailable(format!(
                    "AI 脚本 {script:?} 不可得（含 scripts\\ 回落）"
                ))
            })?;

        let to_utf8 = |bytes: Vec<u8>, label: &str| -> Result<String, AiUnitFailure> {
            let len = bytes.len();
            String::from_utf8(bytes)
                .map_err(|_| AiUnitFailure::Unavailable(format!("{label} 非 UTF-8（{len} 字节）")))
        };
        let common_j = to_utf8(common_j_bytes, "common.j")?;
        let common_ai = to_utf8(common_ai_bytes, "common.ai")?;
        let script_text = to_utf8(script_bytes, script)?;

        let opts = CompileOptions {
            is_native: &|n| crate::jass::native(n).is_some(),
        };
        let compiled = compile_unit(
            &[
                SourceFile {
                    name: "common.j",
                    text: &common_j,
                },
                SourceFile {
                    name: "common.ai",
                    text: &common_ai,
                },
                SourceFile {
                    name: script,
                    text: &script_text,
                },
            ],
            &opts,
        )
        .map_err(|e| {
            AiUnitFailure::Unavailable(format!("AI 三文件单元编译失败 ({script}): {e:?}"))
        })?;

        self.audits.push(AiUnitAudit {
            requested_script: script.to_string(),
            common_j: common_j_trace,
            common_ai: common_ai_trace,
            script: script_trace,
            words: compiled.words.len(),
            symbols: compiled.symbol_names.len(),
            unsupported: compiled.unsupported.len(),
        });

        Ok(AiCompiledUnit {
            words: compiled.words,
            symbol_names: compiled.symbol_names,
        })
    }
}

// ===== 英雄常量供给文本（E-0308 Q2 + E-0337 MENU-E0337-EV2 ②；HEROMISC-W） =====

/// 英雄常量供给文本（装载核期读取、世界启动挂载站安装；2026-12-09
/// HEROMISC-W 消费窗）。
///
/// 基础档=生效安装档 `Units\MiscGame.txt`（E-0308 §4：win=War3Patch.mpq，
/// 英雄 46 项常量真实归属档）；覆盖档=地图档域 `war3mapMisc.txt`
/// （E-0337-EV2 ②：`FUN_6f6d7d60` 挂载体实开文件，挂载失败=空文档形）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroMiscTexts {
    /// 生效安装档文本；`None`=生效链读取失败→缺省常量承载（引擎挂载失败
    /// 空文档形，E-0337-EV2 A.vt-ctor-vtable：域对象即使挂载失败也持空文档）。
    pub base: Option<String>,
    /// 安装档胜出档名（审计面；`None`=未读取）。
    pub base_source: Option<&'static str>,
    /// 安装档非 UTF-8（from_utf8_lossy 解码已落档；键值 ASCII 域机械等价——
    /// 引擎 INI 读体为字节扫描不需 UTF-8，解释面注记）。
    pub base_lossy: bool,
    /// 地图覆盖档文本（地图档域；`None`=缺档/读失败→继承安装档）。
    pub map_override: Option<String>,
    /// 覆盖档非 UTF-8（同上解释面）。
    pub map_override_lossy: bool,
}

/// 装载核期 stage 产物（AI 供给审计、英雄常量和正式本地地图通行数据——供给读取在
/// store 被 [`ChainAiScriptUnitSource`] 接管之前完成）。
#[derive(Debug)]
pub struct BootstrapOutputs {
    pub ai_audits: AiUnitAuditLog,
    pub hero_misc: HeroMiscTexts,
    pub map_pathing_bytes: Option<Vec<u8>>,
}

/// 读英雄常量供给文本（装载核期；store 在 AI 供给器接管前调用）。
/// 基础档=生效链首命中（`EffectChain`，E-0044 键降序 E-0130 同链）；覆盖档=
/// [`ChainScriptStore::read_map_file`] 地图档域。缺档/读失败=结构化缺席
/// （不静默——审计字段如实缺席，入口侧打结构化行）。
pub fn load_hero_misc_texts(store: &ChainScriptStore, root: &Path) -> HeroMiscTexts {
    let decode = |bytes: Vec<u8>, lossy: &mut bool| -> String {
        match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(e) => {
                *lossy = true;
                String::from_utf8_lossy(e.as_bytes()).into_owned()
            }
        }
    };
    let mut base_lossy = false;
    let base = match EffectChain::open(root) {
        Ok(mut chain) => chain.read_effective(b"Units\\MiscGame.txt").map(|hit| {
            let source = crate::objdb::EFFECTIVE_CHAIN[hit.winner];
            let text = decode(hit.bytes, &mut base_lossy);
            (Some(text), Some(source))
        }),
        Err(_) => None,
    };
    let (base, base_source) = base.unwrap_or((None, None));
    let mut map_override_lossy = false;
    let map_override = store
        .read_map_file(b"war3mapMisc.txt")
        .map(|bytes| decode(bytes, &mut map_override_lossy));
    HeroMiscTexts {
        base,
        base_source,
        base_lossy,
        map_override,
        map_override_lossy,
    }
}

// ===== 装载核期：三文件单元→编译→车道→config =====

/// 引导失败（装载核期；全显式无部分状态——单元/编译门本身无部分状态，车道
/// 安装失败=装载遍结构化透出）。
#[derive(Debug)]
pub enum BootstrapFailure {
    /// 第三脚本名解析失败（FUN_6f76e2d0 三门全过不去=装载核止于此站）。
    NameResolution,
    /// 三文件单元装载失败（common/blizzard/第三名三强制门，FUN_6f1efac0）。
    UnitLoad(UnitLoadError),
    /// 语料非 UTF-8（编译器输入面——不 lossy 改字节，如实失败）。
    NotUtf8 { file: &'static str, bytes: usize },
    /// 三文件编译失败（词法/语法面）。
    Compile(CompileError),
    /// 车道装载遍失败（symref 解析结构化透出）。
    LaneInstall(StreamLoadError),
    /// 车道缺席（内部序违规——install 后 config 必在场；防御面）。
    LaneMissing,
    /// config 非完成（装载核失败面：引擎 EAX==1 判定不过；init 结果如实附）。
    ConfigNonCompletion { init: InitSummary, detail: String },
}

/// 三文件单元编译装载产物（装载核期第一段）。
pub struct LoadedUnit {
    /// 第三脚本名（sidecar 或 war3map.j 回落）。
    pub third_name: String,
    /// 解析形态（审计）。
    pub resolve_mode: &'static str,
    /// 哈希链（公式汇编直证；值=产品侧推演无引擎运行对照，J3-⑦）。
    pub chain_hash: u32,
    /// 生效读面 trace（common.j/blizzard.j/第三名依请求序）。
    pub sources: Vec<TracedRead>,
    /// 编译产物（字流+symref 侧表+记录性 notes）。
    pub compiled: compiler::CompileOutput,
}

/// init 链摘要（引擎对 init 结果不设门——如实收集；计数审计面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitSummary {
    pub ran: usize,
    pub completed: usize,
    /// 各 init 退出码（依 InitFuncAddr 链序；Err 项=结构性失败占位 u32::MAX）。
    pub codes: Vec<u32>,
}

impl InitSummary {
    fn collect(results: &[Result<VmExit, VmError>]) -> Self {
        let codes = results
            .iter()
            .map(|r| r.as_ref().map(|e| e.code).unwrap_or(u32::MAX))
            .collect();
        InitSummary {
            ran: results.len(),
            completed: results
                .iter()
                .filter(|r| matches!(r, Ok(e) if e.code == EXIT_COMPLETED))
                .count(),
            codes,
        }
    }
}

/// config 引导完成报告（装载核期终态）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigReport {
    pub init: InitSummary,
    /// config 退出码（==1=装载核过）。
    pub exit_code: u32,
    pub return_value: Option<i32>,
    pub dispatched: u32,
}

/// 装载核期引导（解析→单元→编译；车道安装+config 由调用方经
/// [`install_and_boot_config`] 在 `begin_world` 前执行——两段拆分供审计行
/// 逐站输出与测试面注入）。
pub fn load_and_compile_unit(
    store: &dyn ScriptStore,
    map_path: &str,
    archive_mounted: bool,
) -> Result<LoadedUnit, BootstrapFailure> {
    // 1. 第三脚本名（FUN_6f76e2d0 转录：sidecar 在档优先→war3map.j 回落）。
    let resolution = boot::resolve_script_name(map_path, &|n| store.exists(n), archive_mounted)
        .ok_or(BootstrapFailure::NameResolution)?;
    let (third_name, resolve_mode) = match resolution {
        ScriptNameResolution::Sidecar { name } => (name, "sidecar"),
        ScriptNameResolution::War3mapFallback { name } => (name, "war3map-fallback"),
    };
    // 2. 三文件单元（装载序 common→blizzard→第三；哈希链 FUN_6f1efac0）。
    let unit = boot::load_script_unit(store, &third_name).map_err(BootstrapFailure::UnitLoad)?;
    let sources = store.reads();
    // 3. UTF-8（编译器输入面；非 UTF-8 如实失败不 lossy）。
    let text = |b: &[u8], file: &'static str| -> Result<String, BootstrapFailure> {
        std::str::from_utf8(b)
            .map(str::to_string)
            .map_err(|_| BootstrapFailure::NotUtf8 {
                file,
                bytes: b.len(),
            })
    };
    let common = text(&unit.common_j, "common.j")?;
    let blizzard = text(&unit.blizzard_j, "blizzard.j")?;
    let third = text(&unit.third, "third")?;
    // 4. 编译（三源串行拼接进同一 token 流——FUN_6f7facc0 三源喂入形）。
    let opts = CompileOptions {
        is_native: &|n| crate::jass::native(n).is_some(),
    };
    let compiled = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &common,
            },
            SourceFile {
                name: "blizzard.j",
                text: &blizzard,
            },
            SourceFile {
                name: third_name.as_str(),
                text: &third,
            },
        ],
        &opts,
    )
    .map_err(BootstrapFailure::Compile)?;
    Ok(LoadedUnit {
        third_name,
        resolve_mode,
        chain_hash: unit.chain_hash,
        sources,
        compiled,
    })
}

/// 车道安装+config 引导（装载核期；调用方时点=**`begin_world` 之前**——
/// E-0211 J3：FUN_6f1e99f0 在装载核调用点 0x6f1c61fb，先于世界启动编排）。
///
/// `run_init=true`（引擎形：`<init>` 链先行各 [`boot::BOOT_OP_LIMIT`]，结果
/// 如实收集不设门）；config 结果 `==1` 才算过（引擎 EAX==1 判定——非 1=
/// [`BootstrapFailure::ConfigNonCompletion`]，装载核失败面）。
/// 若链上已通过 [`WorldEntryChain::set_ai_script_source`] 登记 AI 供给器，
/// 重装车道时将由链级生命周期自动沿用。
#[allow(dead_code)]
pub fn install_and_boot_config(
    chain: &mut WorldEntryChain,
    unit: LoadedUnit,
) -> Result<ConfigReport, BootstrapFailure> {
    install_and_boot_config_inner(chain, unit, None)
}

/// 车道安装＋AI 三文件供给器装配＋config 引导（装载核期；E-0211 J3 + E-0330 G12）。
///
/// 先完成脚本车道装载遍校验，再在 `config`／`main` 运行前通过
/// [`WorldEntryChain::set_ai_script_source`] 安装 AI 供给器（同步绑定当前执行域
/// `ai_drive`，并在后续重装车道时由链级生命周期自动沿用）；车道装载失败时不写入供给器。
pub fn install_and_boot_config_with_ai(
    chain: &mut WorldEntryChain,
    unit: LoadedUnit,
    ai_source: Box<dyn AiScriptUnitSource + Send + Sync>,
) -> Result<ConfigReport, BootstrapFailure> {
    install_and_boot_config_inner(chain, unit, Some(ai_source))
}

fn install_and_boot_config_inner(
    chain: &mut WorldEntryChain,
    unit: LoadedUnit,
    ai_source: Option<Box<dyn AiScriptUnitSource + Send + Sync>>,
) -> Result<ConfigReport, BootstrapFailure> {
    chain
        .install_script_lane(unit.compiled.words, unit.compiled.symbol_names)
        .map_err(BootstrapFailure::LaneInstall)?;
    if let Some(source) = ai_source {
        chain.set_ai_script_source(source);
    }
    let outcome = chain
        .script_boot_config()
        .ok_or(BootstrapFailure::LaneMissing)?;
    finish_config(outcome)
}

fn finish_config(outcome: RunOutcome) -> Result<ConfigReport, BootstrapFailure> {
    match outcome {
        RunOutcome::FuncNotFound { name } => Err(BootstrapFailure::ConfigNonCompletion {
            init: InitSummary {
                ran: 0,
                completed: 0,
                codes: Vec::new(),
            },
            detail: format!("func-not-found {name}"),
        }),
        RunOutcome::Ran {
            init_results,
            result,
        } => {
            let init = InitSummary::collect(&init_results);
            match result {
                Ok(exit) if exit.code == EXIT_COMPLETED => Ok(ConfigReport {
                    init,
                    exit_code: exit.code,
                    return_value: exit.return_value,
                    dispatched: exit.dispatched,
                }),
                Ok(exit) => Err(BootstrapFailure::ConfigNonCompletion {
                    init,
                    detail: format!(
                        "exit code={} ({}{})",
                        exit.code,
                        exit_reason(exit.code),
                        format_ret(exit.return_value)
                    ),
                }),
                Err(e) => Err(BootstrapFailure::ConfigNonCompletion {
                    init,
                    detail: format!("vm {e:?}"),
                }),
            }
        }
    }
}

/// main 站结果（世界启动期）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainOutcome {
    /// 完成（==1；世界启动编排过站）。
    Completed {
        exit_code: u32,
        return_value: Option<i32>,
        dispatched: u32,
    },
    /// 非完成=结构化受阻（不假开局——调用方不得进开跑站/帧循环）。
    Blocked { detail: String },
}

/// main 运行（世界启动期；调用方时点=**`begin_world` 之后**——E-0211 J3：
/// FUN_6f1ef710 唯一 caller=FUN_6f1c7fe0 世界启动编排本体，e0063 调用点
/// 0x28505b 在启动体序）。`run_init=false`（引擎形——不重跑 init 链）。
/// 车道缺席=None。
pub fn run_main_at_world_start(chain: &mut WorldEntryChain) -> Option<MainOutcome> {
    let outcome = chain.script_run_main()?;
    Some(match outcome {
        RunOutcome::FuncNotFound { name } => MainOutcome::Blocked {
            detail: format!("func-not-found {name} (engine return 5)"),
        },
        RunOutcome::Ran { result, .. } => match result {
            Ok(exit) if exit.code == EXIT_COMPLETED => MainOutcome::Completed {
                exit_code: exit.code,
                return_value: exit.return_value,
                dispatched: exit.dispatched,
            },
            Ok(exit) => MainOutcome::Blocked {
                detail: format!(
                    "exit code={} ({}{})",
                    exit.code,
                    exit_reason(exit.code),
                    format_ret(exit.return_value)
                ),
            },
            Err(e) => MainOutcome::Blocked {
                detail: format!("vm {e:?}"),
            },
        },
    })
}

/// 引擎返回码域的已知语义标签（E-0211 J3 §3/§4；非 1 码如实归类——
/// 无证据的码不给名，只报数值）。
fn exit_reason(code: u32) -> &'static str {
    match code {
        // 超限清理（解释器主环 r0<inst+0x44 预算）。
        2 => "op-budget-exhausted",
        // 0x15 调用后 inst+0x34≠0 / inst+0x3c≠0（native 置位让出/等待旗标——
        // 语义推定注记，J3 §4）。
        3 => "yield-flag",
        4 => "wait-flag",
        // 名查不中（FUN_6f7efbb0==0）——run-by-name 层已单列，防御面。
        5 => "func-not-found",
        // 0x0e 未初始化读 / 0x13 未初始化压栈（Booty Bay main 现停点=K⑥
        // NodeNull 语境型未决的 null 字面量实参压栈门）。
        6 => "uninit-slot-gate",
        // 0x23 除数 0 / 0x24 模数外（引擎除零返回面）。
        7 => "division-by-zero",
        _ => "code",
    }
}

fn format_ret(v: Option<i32>) -> String {
    match v {
        Some(v) => format!(" ret={v}"),
        None => String::new(),
    }
}
