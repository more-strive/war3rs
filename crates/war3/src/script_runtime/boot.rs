//! 地图脚本启动契约（E-0211 增补J3 消费：装载链→编译单元→run-by-name）。
//!
//! 三件证据闭合面（`evidence/summaries/e0211j-execchain.txt` §2/§5）：
//! 1. **第三脚本名构造** [`resolve_script_name`]＝FUN_6f76e2d0 转录：
//!    `<地图路径剥扩展>.j` 在档优先，否则（地图档已挂载）运行期拼
//!    `"war3map"+".j"`——E-0212 未决⑦ 的机制定谳。
//! 2. **三文件编译单元** [`load_script_unit`]＝FUN_6f1ef8b0/FUN_6f1efac0
//!    转录：{common.j, blizzard.j, 第三名} **全部必须装载成功**（common/
//!    blizzard 由 param_4/5=1 强制门，第三名无条件门）；逐文件先按名直查
//!    后 `scripts\` 前缀回落（FUN_6f1f0910）；哈希链
//!    `rol3(rol3(h1^h2)^0x3f1379e)`→`rol3(h3^acc)`（FUN_6f1efac0 汇编
//!    直证；单缓冲哈希原语 FUN_6f1c0640 由 E-0212 A4 同族推定=
//!    [`crate::mapload::rotate3_file_acc`]，J3-⑦——**值域为产品侧推演，
//!    无引擎运行值对照**）。
//! 3. **run-by-name** [`run_named`]＝FUN_6f7f2940 转录：名查不中→返回码
//!    **5**；`run_init` 置位→先逐 `<init>`（装载遍特判入专用链）各以
//!    **300000** op 预算运行（引擎对 init 结果不设门——如实收集）；再以
//!    调用方预算跑目标函数。`"config"`（装载核期，FUN_6f1e99f0 传
//!    (0,1,1,300000))与 `"main"`（世界启动期，FUN_6f1ef710 传
//!    (0,0,0,300000))两站两时点——不写死顺序，按调用方编排。
//!
//! **明确不实现**：JASS 源→指令流编译（J3-②）——[`CompiledProgram`]
//! 由装配方供给（测试按 FUN_6f7e97c0/96b0 实证的发射序构造）；源码内的
//! `function` 声明面由 [`source_function_names`] 承载（token 级，
//! 与 [`crate::script_runtime::scan_source`] 同口径——声明≠编译登记）。

use crate::jass::stream::{load_stream, LoadedStream, CONFIG_FUNC_NAME, MAIN_FUNC_NAME};
use crate::jass::EXIT_FUNC_NOT_FOUND;
use crate::mapload::rotate3_file_acc;
use crate::script_runtime::stream_vm::StreamVm;

/// 引擎硬编码 op 预算（0x493e0；FUN_6f1e99f0/FUN_6f1ef710/FUN_6f7f1970
/// 三处调用值；`<init>` 逐个同值）。
pub const BOOT_OP_LIMIT: u32 = 300_000;

/// 剥扩展回扫的目录分隔符（FUN_6f76e2d0：遇 `\` 停——路径含目录时仅剥
/// 末段扩展名）。
const DIR_SEP: u8 = b'\\';

/// 第三脚本名解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptNameResolution {
    /// `<地图路径剥扩展>.j` 在档（Storm!288 同形存在判定）。
    Sidecar { name: String },
    /// 地图档已挂载→运行期拼 `war3map.j`（引擎字面零命中的机制面）。
    War3mapFallback { name: String },
}

/// 按名解析第三脚本（FUN_6f76e2d0 转录）。
///
/// 剥扩展=自尾回扫遇 `.` 截断、遇 `\` 止；拼 `.j` 后查在档；失败且
/// `archive_mounted`→`war3map.j`；再失败→None（装载核即止于此站）。
pub fn resolve_script_name(
    map_path: &str,
    exists: &dyn Fn(&str) -> bool,
    archive_mounted: bool,
) -> Option<ScriptNameResolution> {
    let bytes = map_path.as_bytes();
    let mut cut = None;
    for (i, &c) in bytes.iter().enumerate().rev() {
        if c == b'.' {
            cut = Some(i);
            break;
        }
        if c == DIR_SEP {
            break;
        }
    }
    let base = match cut {
        Some(i) => &map_path[..i],
        None => map_path,
    };
    let sidecar = format!("{base}.j");
    if exists(&sidecar) {
        return Some(ScriptNameResolution::Sidecar { name: sidecar });
    }
    if archive_mounted {
        // "war3map" + ".j"（FUN_6f22f710 剥扩展附加原语的产品面直书）。
        return Some(ScriptNameResolution::War3mapFallback {
            name: "war3map.j".to_string(),
        });
    }
    None
}

/// 按名装载：先按名直查，后 `scripts\` 前缀回落（FUN_6f1f0910 转录）。
pub fn load_with_scripts_fallback(store: &dyn FileStore, name: &str) -> Option<Vec<u8>> {
    store
        .read(name)
        .or_else(|| store.read(&format!("scripts\\{name}")))
}

/// 装载面（产品抽象：地图档+游戏档链的按名读；在档性口径=可读取，
/// [`crate::mapload::MapArchive::contains`] 文档同源）。
pub trait FileStore {
    fn read(&self, name: &str) -> Option<Vec<u8>>;
}

/// 单元装载失败（FUN_6f1efac0 三门转录：无部分状态）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitLoadError {
    /// common.j 缺失（param_4=1 强制门）。
    CommonMissing,
    /// blizzard.j 缺失（param_5=1 强制门）。
    BlizzardMissing,
    /// 第三脚本缺失（无条件门）。
    ThirdMissing { name: String },
}

/// 装载完成的三文件编译单元。
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptUnit {
    pub common_j: Vec<u8>,
    pub blizzard_j: Vec<u8>,
    pub third_name: String,
    pub third: Vec<u8>,
    /// 哈希链（公式汇编直证；值=产品推演，无引擎运行值对照）。
    pub chain_hash: u32,
}

const SCRIPT_CHECKSUM_WORD: u32 = 0x03f1_379e;

impl ScriptUnit {
    /// E-0212 A4: script-inclusive map checksums used by the game descriptor.
    pub fn map_descriptor_checksums(
        self,
        read_map_file: impl FnMut(&[u8]) -> Option<Vec<u8>>,
    ) -> crate::mapload::MapChecksums {
        let mut prefix = self.common_j;
        prefix.extend_from_slice(&self.blizzard_j);
        prefix.extend_from_slice(&SCRIPT_CHECKSUM_WORD.to_le_bytes());
        prefix.extend_from_slice(&self.third);
        crate::mapload::checksums_with_prefix(self.chain_hash, prefix, read_map_file)
    }
}

fn rol3(x: u32) -> u32 {
    x.rotate_left(3)
}

/// 装载三文件单元并计算哈希链（FUN_6f1ef8b0→FUN_6f1efac0 转录）。
pub fn load_script_unit(
    store: &dyn FileStore,
    third_name: &str,
) -> Result<ScriptUnit, UnitLoadError> {
    // 装载序=引擎序：common.j → blizzard.j → 第三名。
    let common_j =
        load_with_scripts_fallback(store, "common.j").ok_or(UnitLoadError::CommonMissing)?;
    let blizzard_j =
        load_with_scripts_fallback(store, "blizzard.j").ok_or(UnitLoadError::BlizzardMissing)?;
    let third = load_with_scripts_fallback(store, third_name).ok_or_else(|| {
        UnitLoadError::ThirdMissing {
            name: third_name.to_string(),
        }
    })?;
    let chain_hash = {
        let h1 = rotate3_file_acc(&common_j);
        let h2 = rotate3_file_acc(&blizzard_j);
        let acc = rol3(rol3(h1 ^ h2) ^ SCRIPT_CHECKSUM_WORD);
        rol3(rotate3_file_acc(&third) ^ acc)
    };
    Ok(ScriptUnit {
        common_j,
        blizzard_j,
        third_name: third_name.to_string(),
        third,
        chain_hash,
    })
}

/// 已装载指令流+装载遍产物（**全借用**：所有权件归装配方〔测试 `assemble`/
/// 运行时 `ScriptLane`〕持有，程序件零克隆按帧装配——tick_exec 接线泵刀）。
/// `symbol_names`＝编译器 symref 侧表（增补K——
/// [`crate::script_runtime::stream_vm::StreamVm`] 运行期名解析供给面；
/// 手工装配可不供，变量/native 族将落结构化解析失败）。
pub struct CompiledProgram<'a> {
    pub words: &'a [u32],
    pub loaded: &'a LoadedStream,
    pub symbol_names: &'a [String],
}

/// run-by-name 结果（FUN_6f7f2940 转录）。
#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    /// 名不在编译登记表（引擎返回码 5）。
    FuncNotFound { name: String },
    /// init 逐个运行（结果收集不设门=引擎形）后运行目标函数。
    Ran {
        init_results: Vec<
            Result<
                crate::script_runtime::stream_vm::VmExit,
                crate::script_runtime::stream_vm::VmError,
            >,
        >,
        result: Result<
            crate::script_runtime::stream_vm::VmExit,
            crate::script_runtime::stream_vm::VmError,
        >,
    },
}

impl RunOutcome {
    /// 未找到时对账引擎返回码。
    pub fn engine_exit_code(&self) -> Option<u32> {
        match self {
            RunOutcome::FuncNotFound { .. } => Some(EXIT_FUNC_NOT_FOUND),
            RunOutcome::Ran { .. } => None,
        }
    }
}

/// 按名运行（FUN_6f7f2940 转录；锚 [`FN_RUN_BY_NAME`]）。
///
/// `run_init`＝引擎 run_init 旗标（FUN_6f1e99f0 跑 "config" 时置位）；
/// init 各以 [`BOOT_OP_LIMIT`] 运行，目标函数以 `op_limit` 运行。
/// 无会话形态（全局表/native 桥悬空——变量/native 族将落结构化失败）。
pub fn run_named(
    program: &CompiledProgram<'_>,
    name: &str,
    run_init: bool,
    op_limit: u32,
) -> RunOutcome {
    let mut session = crate::script_runtime::stream_vm::VmSession::new();
    run_named_in(program, name, run_init, op_limit, &mut session)
}

/// 会话形态按名运行（增补K：全局表+native 桥跨函数共享——Instance +0x285c
/// 同位；`<init>`/config/main 依序共享一会话）。
pub fn run_named_in(
    program: &CompiledProgram<'_>,
    name: &str,
    run_init: bool,
    op_limit: u32,
    session: &mut crate::script_runtime::stream_vm::VmSession<'_>,
) -> RunOutcome {
    run_named_with_state(program, name, run_init, op_limit, session, None).0
}

/// 会话形态按名运行 ＋ 续跑/取保存位置（E-0330 增补二 §3.4–§3.6 消费：
/// `FUN_6f7e2f60` 的 `p3=resume_if_pc` 与 `FUN_6f7e2fa0` 的 `p5=force_fresh`
/// 两条入口的产品面）。
///
/// - `resume = Some(state)`：**续跑优先**——跳过 `<init>` 链、自保存 pc 起算，
///   op 预算固定 [`BOOT_OP_LIMIT`]（引擎硬编码 300,000，`R04` 实测：续跑时
///   传入的 12345 被忽略）。名查仍先行（`R03`：名查不中返 5 且零调用）。
/// - `resume = None`：`run_init` 控制 `<init>` 链（逐个 [`BOOT_OP_LIMIT`]）。
///
/// 第二返回值＝目标函数运行后的保存位置，**仅当返回码 ∈{2,3,4}** 时给出
/// （`FUN_6f7e2fa0` 实测：这三种码保 pc 与双帧，其余复原旧 pc 并弹帧）。
pub fn run_named_with_state(
    program: &CompiledProgram<'_>,
    name: &str,
    run_init: bool,
    op_limit: u32,
    session: &mut crate::script_runtime::stream_vm::VmSession<'_>,
    resume: Option<&crate::script_runtime::stream_vm::VmResumeState>,
) -> (
    RunOutcome,
    Option<crate::script_runtime::stream_vm::VmResumeState>,
) {
    let Some(target) = program
        .loaded
        .funcs
        .iter()
        .find(|f| f.name.as_deref() == Some(name))
    else {
        return (
            RunOutcome::FuncNotFound {
                name: name.to_string(),
            },
            None,
        );
    };
    let mut init_results = Vec::new();
    // 续跑优先：`[inst+0x20]!=0` 时不跑 `<init>`（`R01/R04` 对位）。
    if run_init && resume.is_none() {
        for &idx in &program.loaded.init_funcs {
            let f = &program.loaded.funcs[idx];
            let mut vm = StreamVm::new(program.words, program.loaded, f.entry_word)
                .with_symbols(&program.symbol_names)
                .with_session(session);
            init_results.push(vm.run(BOOT_OP_LIMIT));
        }
    }
    let mut vm = StreamVm::new(program.words, program.loaded, target.entry_word)
        .with_symbols(&program.symbol_names)
        .with_session(session);
    if let Some(state) = resume {
        vm.restore_state(state);
    }
    let limit = if resume.is_some() {
        BOOT_OP_LIMIT
    } else {
        op_limit
    };
    let result = vm.run(limit);
    let state = match &result {
        Ok(e)
            if matches!(
                e.code,
                crate::jass::EXIT_OP_LIMIT
                    | crate::jass::EXIT_SUSPEND
                    | crate::jass::EXIT_SYNC_WAIT
            ) =>
        {
            Some(vm.save_state())
        }
        _ => None,
    };
    (
        RunOutcome::Ran {
            init_results,
            result,
        },
        state,
    )
}

/// 源码内 `function <名>` 声明（token 级提取；与 `scan_source` 同口径——
/// 行首 `constant`? `function` 关键字+名 token；声明≠编译登记）。
pub fn source_function_names(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (idx, raw) in src.lines().enumerate() {
        let line = crate::script_runtime::strip_comment(raw).trim();
        let mut toks = line.split_whitespace();
        let mut head = toks.next();
        if head == Some("constant") {
            head = toks.next();
        }
        if head == Some("function") {
            if let Some(name) = toks.next() {
                out.push((idx + 1, name.to_string()));
            }
        }
    }
    out
}

/// 便捷查询：源码是否声明 config/main（boot 报告面；不替代编译登记）。
pub fn declares_boot_functions(src: &str) -> (bool, bool) {
    let names = source_function_names(src);
    (
        names.iter().any(|(_, n)| n == CONFIG_FUNC_NAME),
        names.iter().any(|(_, n)| n == MAIN_FUNC_NAME),
    )
}

/// 从字流装载（薄透传 [`load_stream`]；符号解析=装配方供给）——返回**所有权**
/// 装载遍产物；程序件（[`CompiledProgram`] 全借用形）由调用方与 words/symref
/// 侧表组装（symref 侧表供 VM 运行期名解析——增补K；编译器模块为同域 lib 模块
/// `crate::script_runtime::compiler`）。
pub fn load_product(
    words: &[u32],
    symbols: &crate::jass::stream::SymbolResolver<'_>,
) -> Result<crate::jass::stream::LoadedStream, crate::jass::stream::StreamLoadError> {
    load_stream(words, symbols)
}
