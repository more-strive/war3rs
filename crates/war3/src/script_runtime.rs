//! JASS 最小脚本运行闭环（`script_runtime`，E-0211 消费刀·2026-11-13；
//! 执行链班增补·2026-11-14）。
//!
//! **完成度层面显式区分（防误读）**：
//! - **静态注册完成**（`crate::jass`，E-0211 刀6/14）：1291 名 `NATIVE_TABLE`
//!   + 查询原语——注册表**契约**，非可执行体。
//! - **运行期执行完成（本模块，最小面）**：war3map.j 源码读取 + 最小机械扫描
//!   + native 查询三态 + 调用分派 + 会话单次调用入口。唯一**体级**可执行实现
//!   = `GetHandleId`（E-0211 面2 定案：`0x6f1e27a0 → FUN_6f1e6ec0 = return
//!   param_1`——handle id=对象指针本身，1.27 语义零转换）；其余已注册 native
//!   一律结构化 [`UnsupportedReason`]，未注册名 [`CallError::UnknownNative`]。
//! - **指令流执行链（2026-11-14 增补J3，[`boot`]/[`stream_vm`]）**：编译产物
//!   =4 字节指令字流（面2 旧「非字节码 VM」定性就此**勘正**——旧判据=错误串
//!   带+PDB 直名非内环证据；发射器/展平器/装载遍/解释器四层内环证据见
//!   `crate::jass::stream`）；boot 契约=脚本名解析（FUN_6f76e2d0）→三文件
//!   编译单元（FUN_6f1ef8b0/6f1efac0）→run-by-name（FUN_6f7f2940，
//!   "config"〔装载核期，含 `<init>` 先行〕/"main"〔世界启动期〕两站）；
//!   [`stream_vm`] 只实现臂级证据闭合的 opcode。
//!
//! **明确不实现（证据未到，不伪造完整 VM）**：JASS 源→指令流的编译
//! （代码生成逐节点体未取证=J3-②；LR 表族 J①② 为解锁前置）；装载/装槽/
//! 调用/循环 opcode 族与帧栈模型（J3-①⑥）；触发器生命周期（未决④）；
//! AI natives 运行期真分发（未决⑥）。
//!
//! 扫描为 **token 级机械统计**（与 E-0197 测试侧 common.j 声明扫描同级口径），
//! 非编译器语义分析；引擎编译器错误面（E-0211 面2 44 串带+增补J1 错误指针
//! 表 0x6fb68ae8×49 行全表，契约在 [`crate::jass::compiler`]）中本模块消费的
//! 语义面三条：码 0x2f "unregistered native function on line %d"（编译器查
//! 注册表的直接证据——[`ScanIssue::UnregisteredNative`] 与
//! [`CallError::UnknownNative`] 同锚）、码 0x24/0x25 调用点参数类/个数检查
//! （[`CallError::KindMismatch`]/[`CallError::ArityMismatch`] 同锚，见
//! [`CallError::compile_code`]）。
//!
//! 会话接点：[`ScriptRuntime::from_map_script_bytes`]（字节级——供
//! `game_session` 侧〔P2 纵向窗2 已声明 war3map.j 只读字节+VM Pending〕
//! 一行接入）；[`ScriptRuntime::from_map`]（`MapArchive` 便捷入口）。

use std::collections::BTreeMap;

use crate::jass::{self, NativeEntry};
use crate::mapload::MapArchive;

/// AI 脚本域 130 native 分发桥（E-0330 AI1–AI8 消费；2026-12-03 AI2-W；
/// 与主脚本共享同一张 JASS native 表，含 `DebugBreak`）。
pub mod ai_natives;
/// 地图脚本启动契约（名解析/三文件单元/run-by-name；E-0211 增补J3）。
pub mod boot;
/// 游戏缓存／同步存储／哈希表＋存档句柄序列化 122 个已证 native 分发桥（E-0319 H1–H6 消费；
/// `SaveGameCache`／`ReloadGameCachesFromDisk`＝解析 null／共享门不过→`false` 零交界、
/// 过门→交界事件＋具名拒（写/重载核深体沿留；E-0319 增补 JGAP-EV Q8 消费））。
pub mod cache_hashtable_natives;
/// 镜头（37）＋战争迷雾/可见性（24）＝61 名已证 native 分发桥（E-0323 C1–C5 消费；2026-12-03 C2-W）。
pub mod camera_fog_natives;
/// JASS 源→指令流最小编译器（词法/语法/发射；E-0211 增补K/L/M/N/O 消费；
/// 2026-12-28 O-4 由 bin/tests `#[path]` 双编译收编进 lib）。
pub mod compiler;
/// 可破坏物/装饰物/可跟踪物（33）＋声音/音乐（33/37）＋跨族（4）＝74 名已证 native 分发桥（E-0324 D1–D5 消费；2026-12-03 D2-W）。
pub mod doodad_audio_natives;
/// 视觉环境与特效 61 个已证 native 分发桥（E-0313 E1–E6 消费；10 个 Save/Load*Handle 归
/// `cache_hashtable_natives`〔E-0319〕）。
pub mod fx_env_natives;
/// 英雄域 20 个已证 native 分发桥（E-0308 H1–H6 消费；`GetHeroProperName` 保持 Unsupported）。
pub mod hero_natives;
/// JASS 软浮点数学面（Sin/Cos 核位级+E-0269 增补段消费）。
/// 物品域已证 native 分发桥（E-0309 I1–I6＋增补一消费；`PlaceRandomItem`／
/// `ChooseRandomItem*` 显式拒——未取证体不猜）。
pub mod item_natives;
pub mod jass_math;
/// JASS RNG（FUN_6f199400 位级转录+E-0269 表 dump 消费）。
pub mod jass_rng;
/// 非 AI 剩余六族 152/153 native 分发桥（E-0328 M1–M5 消费；2026-12-03 M2-W）。
pub mod misc_ui_flow_natives;
/// 玩家（24）＋触发器/条件/事件（32）＋组/点/矩形/区域（23）＋计时器/时间（8）＝87 名新入桥 native 分发桥（E-0327 P1–P5 消费；2026-12-03 P2-W）。
pub mod player_trig_geom_natives;
/// 任务／排行榜／多面板 75 native 的 JASS 分发桥（E-0311 Q1–Q6 消费）。
pub mod quest_board_natives;
/// 脚本引导链（三文件装载/编译/引导/GameTick 执行链接缝；2026-12-28 O-4
/// 由 bin/game_client 迁入 lib，原 `#[path]` 双编译消费改 lib 正式引用）。
pub mod script_bootstrap;
/// 技能/施法/订单域已证 native 分发桥（E-0310 S1–S6 消费；U-S3 变体显式拒）。
pub mod spell_natives;
/// 指令流最小解释器（臂级证据闭合面；E-0211 增补J3）。
pub mod stream_vm;
/// 地形通行与形变＋Widget 生命与坐标 16 个已证 native 分发桥（E-0314 T1–T5 消费）。
pub mod terrain_widget_natives;
pub mod tick_exec;
/// 事件注册族 21 全表+分发站（E-0211 增补P M②；源侧 walker 不实现）。
pub mod trigger_events;
pub mod trigger_host;
pub mod unit_attrs_natives;
/// VariableEvent 源侧：串数组写监视→订阅匹配→六键比较→二段分发
/// （E-0242 消费刀；写侧接线=`stream_vm` 0x12 臂）。
pub mod variable_events;

/// 地图脚本按名（`war3map.j`；E-0212 事实D 在档性矩阵口径）。
pub const MAP_SCRIPT_NAME: &[u8] = b"war3map.j";

/// 体级实现白名单（唯一=GetHandleId；新增须先有体级证据，见模块 doc）。
pub const SUPPORTED_IMPLS: &[&str] = &["GetHandleId"];

// ===== 值域（最小承载面） =====

/// JASS 值最小承载（sig 字母族 B/C/H/I/R/S + nothing；E-0211 面1 返回型码
/// 映射同源）。仅承载不做位宽断言：Real 位宽未取证（本刀不消费该类型行为），
/// Handle=u32 锚定 E-0211 面2「handle id=对象指针本身」（32 位进程指针宽）。
#[derive(Debug, Clone, PartialEq)]
pub enum JassValue {
    /// nothing / 未置值（传参语义未取证：不匹配任何参数类，见 [`JassValue::matches`]）。
    Null,
    Boolean(bool),
    Integer(i32),
    Real(f32),
    Str(Box<str>),
    /// 引擎对象指针值（E-0211：GetHandleId=恒等 ⇒ 值域=指针整数值）。
    Handle(u32),
    /// 函数引用（code 型；内层形态未取证，仅承载）。
    Code,
}

impl JassValue {
    /// 与签名参数类的机械对合（Null 不匹配任何类——null 传参语义未取证，不猜）。
    pub fn matches(&self, kind: ParamKind) -> bool {
        matches!(
            (self, kind),
            (JassValue::Boolean(_), ParamKind::Boolean)
                | (JassValue::Integer(_), ParamKind::Integer)
                | (JassValue::Real(_), ParamKind::Real)
                | (JassValue::Str(_), ParamKind::Str)
                | (JassValue::Handle(_), ParamKind::Handle)
                | (JassValue::Code, ParamKind::Code)
        )
    }

    /// 值类名（错误消息用）。
    pub fn kind_name(&self) -> &'static str {
        match self {
            JassValue::Null => "null",
            JassValue::Boolean(_) => "boolean",
            JassValue::Integer(_) => "integer",
            JassValue::Real(_) => "real",
            JassValue::Str(_) => "string",
            JassValue::Handle(_) => "handle",
            JassValue::Code => "code",
        }
    }

    /// 值类→签名返回类投影（Null=无类——未置值不匹配任何返回类；
    /// [`CallError::RetMismatch`] 对合面用）。
    pub fn ret_kind(&self) -> Option<RetKind> {
        match self {
            JassValue::Null => None,
            JassValue::Boolean(_) => Some(RetKind::Boolean),
            JassValue::Integer(_) => Some(RetKind::Integer),
            JassValue::Real(_) => Some(RetKind::Real),
            JassValue::Str(_) => Some(RetKind::Str),
            JassValue::Handle(_) => Some(RetKind::Handle),
            JassValue::Code => Some(RetKind::Code),
        }
    }
}

// ===== 签名机械解析 =====

/// 签名参数类（sig 字母族；H=handle 族完整类型串）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    Boolean,
    Code,
    Handle,
    Integer,
    Real,
    Str,
}

/// 签名返回类（V=nothing）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetKind {
    Nothing,
    Boolean,
    Code,
    Handle,
    Integer,
    Real,
    Str,
}

/// 解析后的签名（参数序+返回类）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigInfo {
    pub params: Vec<ParamKind>,
    pub ret: RetKind,
}

/// 注册表签名串机械解析。
///
/// 文法=面1 注册器同构（E-0211：`')'` 后字母→返回型）+刀14 尾分号口径
/// （`ret_code` 取 `')'` 后首字母不受尾分号影响）。参数串全扫描规则（由
/// 在档形态归纳，**全表自洽由测试面钉定**——1291 sig 零解析失败）：
/// `';'`=定界跳过；`H`+后续小写串=handle 型完整类型名（单参）；`B/C/I/R/S`
/// 各为单字母基本型一参。覆盖三族在档形态：分号定界（`Htrigger;S`）、
/// 勘正六名基本型连写（`Hhashtable;II`）、基本型+handle 连写无分号
/// （`SHlocation;`——本刀全表自洽扫描发现，AddSpecialEffectLoc）。
/// 形外返回 None。
pub fn parse_sig(sig: &str) -> Option<SigInfo> {
    let b = sig.as_bytes();
    if b.first() != Some(&b'(') {
        return None;
    }
    let close = b.iter().position(|&c| c == b')')?;
    let ret = match *b.get(close + 1)? {
        b'B' => RetKind::Boolean,
        b'C' => RetKind::Code,
        b'H' => RetKind::Handle,
        b'I' => RetKind::Integer,
        b'R' => RetKind::Real,
        b'S' => RetKind::Str,
        b'V' => RetKind::Nothing,
        _ => return None,
    };
    let mut params = Vec::new();
    let mut i = 0usize;
    let ps = &b[1..close];
    while i < ps.len() {
        match ps[i] {
            b';' => i += 1,
            b'H' => {
                params.push(ParamKind::Handle);
                i += 1;
                while i < ps.len() && ps[i].is_ascii_lowercase() {
                    i += 1;
                }
            }
            c @ (b'B' | b'C' | b'I' | b'R' | b'S') => {
                params.push(match c {
                    b'B' => ParamKind::Boolean,
                    b'C' => ParamKind::Code,
                    b'I' => ParamKind::Integer,
                    b'R' => ParamKind::Real,
                    _ => ParamKind::Str,
                });
                i += 1;
            }
            _ => return None, // 形外（全表自洽测试面拦截）
        }
    }
    Some(SigInfo { params, ret })
}

// ===== 最小机械扫描 =====

/// 一条 native/constant native 声明（`native <名> takes …`；token 级提取，
/// takes/returns 子句文法不验——编译器内环未取证，见模块 doc）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeDecl {
    /// 行号（1 基）。
    pub line: usize,
    pub name: String,
    pub constant: bool,
}

/// 扫描问题（两类：机械完整性+注册表对合语义面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanIssue {
    /// `native` 关键字后无名字 token（扫描器机械完整性检查，非文法断言）。
    MalformedNativeDecl { line: usize },
    /// 声明的 native 名不在 1291 注册表——引擎编译器错误语义面
    /// （E-0211 面2 44 串带："unregistered native function on line %d"）。
    UnregisteredNative { line: usize, name: String },
}

/// 一个被引用 native 的计数（token 级：`名(` 前缀命中，含字符串字面量潜在
/// 误计——机械统计，不断言语义正确性）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeRef {
    pub entry: &'static NativeEntry,
    pub calls: u32,
}

/// 扫描报告。
#[derive(Debug, Clone, PartialEq)]
pub struct ScanReport {
    pub source_bytes: usize,
    /// 源码总行数。
    pub lines: usize,
    pub declarations: Vec<NativeDecl>,
    pub issues: Vec<ScanIssue>,
    /// 表内 native 引用计数（名字序）。
    pub native_refs: Vec<NativeRef>,
}

/// 剥离行尾注释（`//`；引号感知——字符串字面量内的 `//` 不剥。词法面机械
/// 规则，非引擎文法断言；[`boot::source_function_names`] 复用）。
pub(crate) fn strip_comment(line: &str) -> &str {
    let b = line.as_bytes();
    let mut in_str = false;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => in_str = !in_str,
            b'/' if !in_str && i + 1 < b.len() && b[i + 1] == b'/' => return &line[..i],
            _ => {}
        }
        i += 1;
    }
    line
}

/// token 是否为「native 名后随 '('」形态；是则返回名字切片。
fn native_call_prefix(token: &str) -> Option<&str> {
    let paren = token.find('(')?;
    let name = &token[..paren];
    if name.is_empty() {
        return None;
    }
    let nb = name.as_bytes();
    if !nb[0].is_ascii_alphabetic() && nb[0] != b'_' {
        return None;
    }
    if !nb.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'_') {
        return None;
    }
    jass::native(name).map(|_| name)
}

/// 对源码执行最小机械扫描（声明提取+注册表对合+表内 native 引用计数）。
pub fn scan_source(src: &str) -> ScanReport {
    let mut declarations = Vec::new();
    let mut issues = Vec::new();
    let mut ref_counts: BTreeMap<&'static str, u32> = BTreeMap::new();
    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        // 声明提取（行首 constant? native 形态）。
        let mut toks = line.split_whitespace();
        let mut constant = false;
        let mut head = toks.next().unwrap_or_default();
        if head == "constant" {
            constant = true;
            head = toks.next().unwrap_or_default();
        }
        if head == "native" {
            match toks.next() {
                Some(name) => {
                    declarations.push(NativeDecl {
                        line: line_no,
                        name: name.to_string(),
                        constant,
                    });
                    if jass::native(name).is_none() {
                        issues.push(ScanIssue::UnregisteredNative {
                            line: line_no,
                            name: name.to_string(),
                        });
                    }
                }
                None => issues.push(ScanIssue::MalformedNativeDecl { line: line_no }),
            }
        }
        // 表内 native 引用计数（token 级；声明行不重复计数）。键取表内
        // &'static 名（源码切片生命周期不入报告）。
        for tok in line.split_whitespace() {
            if let Some(name) = native_call_prefix(tok) {
                let entry = jass::native(name).expect("前缀命中已判在表");
                *ref_counts.entry(entry.name).or_insert(0) += 1;
            }
        }
    }
    let native_refs = ref_counts
        .into_iter()
        .map(|(name, calls)| NativeRef {
            entry: jass::native(name).expect("计数键必在表"),
            calls,
        })
        .collect();
    ScanReport {
        source_bytes: src.len(),
        lines: src.lines().count(),
        declarations,
        issues,
        native_refs,
    }
}

// ===== 编译器错误码锚（E-0211 增补J1 错误表 0x6fb68ae8×49 行） =====

/// 「native 名不在注册表」的引擎编译错误码（表行[15]：'unregistered
/// native function on line %d'——编译器查注册表语义面的码锚；本模块
/// 扫描声明面 [`ScanIssue::UnregisteredNative`] 与调用面
/// [`CallError::UnknownNative`] 同锚此码）。
pub const ERR_UNREGISTERED_NATIVE: u32 = 0x2f;
/// 调用参数类不符的编译器码锚（表行[22]："invalid argument type '%s'
/// in call on line %d"——编译器调用点参数类检查；本模块
/// [`CallError::KindMismatch`] 机械对合同语义面）。
pub const ERR_INVALID_ARGUMENT_TYPE: u32 = 0x24;
/// 调用参数个数不符的编译器码锚（表行[23]：'invalid number of arguments
/// in call on line %d'；[`CallError::ArityMismatch`] 同语义面）。
pub const ERR_INVALID_ARGUMENT_COUNT: u32 = 0x25;

// ===== native 查询三态 =====

/// 未支持原因（两者均有证据锚，见变体 doc）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsupportedReason {
    /// 仅 AI 块注册：fn 恒空桩 `0x6f70a0c0`（`33 c0 c3`，E-0211 面1——AI 注册
    /// 只做名/签名声明；运行期真分发路径未取证=未决⑥）。
    AiStubFn,
    /// 主带 fn_va 在档（注册站形态证据）但实现体未取证/未转录 Rust
    /// （E-0211 面2 装载链/执行器带=静态契约，非行为实现）。
    BodyNotTranscribed,
}

impl UnsupportedReason {
    pub fn reason(self) -> &'static str {
        match self {
            UnsupportedReason::AiStubFn => "仅 AI 块注册（fn=空桩 0x6f70a0c0）",
            UnsupportedReason::BodyNotTranscribed => "注册 fn 在档，实现体未取证/未转录",
        }
    }
}

/// native 查询三态。
#[derive(Debug, Clone, PartialEq)]
pub enum NativeStatus {
    /// 体级实现白名单内（[`SUPPORTED_IMPLS`]；唯一=GetHandleId）。
    Supported { entry: &'static NativeEntry },
    Unsupported {
        entry: &'static NativeEntry,
        reason: UnsupportedReason,
    },
    /// 不在 1291 注册表（引擎编译器对应 "unregistered native" 面）。
    Unknown { name: String },
}

/// 按名查询（静态注册表+白名单对合；无需运行时状态）。
pub fn native_status(name: &str) -> NativeStatus {
    match jass::native(name) {
        None => NativeStatus::Unknown {
            name: name.to_string(),
        },
        Some(entry) => {
            if SUPPORTED_IMPLS.contains(&entry.name) {
                NativeStatus::Supported { entry }
            } else if entry.ai_only {
                NativeStatus::Unsupported {
                    entry,
                    reason: UnsupportedReason::AiStubFn,
                }
            } else {
                NativeStatus::Unsupported {
                    entry,
                    reason: UnsupportedReason::BodyNotTranscribed,
                }
            }
        }
    }
}

// ===== 调用分派 =====

/// 调用错误（全部显式；无静默回退）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// 未注册名。
    UnknownNative(String),
    /// 注册表 sig 解析失败（防御面：全表自洽不变量破坏时显式失败，
    /// 正常不可达——测试面钉定 1291/1291）。
    SigUnparsed(&'static NativeEntry),
    /// 参数个数不符（按 sig 机械对合）。
    ArityMismatch {
        name: &'static str,
        expected: usize,
        got: usize,
    },
    /// 参数类不符（Null 不匹配任何类——null 传参语义未取证）。
    KindMismatch {
        name: &'static str,
        index: usize,
        expected: ParamKind,
        got: &'static str,
    },
    /// 实现产出值的返回类与注册 sig 返回类不符（**防御面**：注册器把
    /// 返回型码存入分发表节点 +0x24 即为此类对合的引擎侧锚——正常不可
    /// 达，白名单 [`SUPPORTED_IMPLS`] 全员测试面钉定不变量）。
    RetMismatch {
        name: &'static str,
        expected: RetKind,
    },
}

impl CallError {
    /// 关联引擎编译错误码（E-0211 增补J1 错误表码锚——编译器调用点检查
    /// 与本模块机械对合同语义面；防御面 [`CallError::SigUnparsed`] 与
    /// [`CallError::RetMismatch`] 无引擎对应返 None）。
    pub fn compile_code(&self) -> Option<u32> {
        match self {
            CallError::UnknownNative(_) => Some(ERR_UNREGISTERED_NATIVE),
            CallError::SigUnparsed(_) => None,
            CallError::ArityMismatch { .. } => Some(ERR_INVALID_ARGUMENT_COUNT),
            CallError::KindMismatch { .. } => Some(ERR_INVALID_ARGUMENT_TYPE),
            CallError::RetMismatch { .. } => None,
        }
    }
}

/// 调用结果：返回值或结构化未支持。
#[derive(Debug, Clone, PartialEq)]
pub enum CallOutcome {
    Returned(JassValue),
    Unsupported {
        entry: &'static NativeEntry,
        reason: UnsupportedReason,
    },
}

/// 调用一个 native：先按 sig 机械对合参数（个数+逐参类），再按白名单分派。
///
/// 顺序=参数对合先于白名单判定（参数面是签名契约机械检查，与实现无关）。
pub fn call_native(name: &str, args: &[JassValue]) -> Result<CallOutcome, CallError> {
    let Some(entry) = jass::native(name) else {
        return Err(CallError::UnknownNative(name.to_string()));
    };
    let sig = parse_sig(entry.sig).ok_or(CallError::SigUnparsed(entry))?;
    if args.len() != sig.params.len() {
        return Err(CallError::ArityMismatch {
            name: entry.name,
            expected: sig.params.len(),
            got: args.len(),
        });
    }
    for (i, (kind, val)) in sig.params.iter().zip(args.iter()).enumerate() {
        if !val.matches(*kind) {
            return Err(CallError::KindMismatch {
                name: entry.name,
                index: i,
                expected: *kind,
                got: val.kind_name(),
            });
        }
    }
    let outcome = match entry.name {
        // E-0211 面2 定案：FUN_6f1e6ec0 = return param_1（恒等，零转换）。
        // 恒等映射对任意 32 位值成立——不依赖 null handle 语义。
        "GetHandleId" => {
            let JassValue::Handle(h) = args[0] else {
                unreachable!("参数类已对合 Handle");
            };
            Ok(CallOutcome::Returned(JassValue::Integer(h as i32)))
        }
        _ => Ok(CallOutcome::Unsupported {
            entry,
            reason: if entry.ai_only {
                UnsupportedReason::AiStubFn
            } else {
                UnsupportedReason::BodyNotTranscribed
            },
        }),
    }?;
    // 返回类对合（防御面：实现产出值类必须匹配注册 sig 返回类；引擎侧
    // 锚=注册器返回型码入分发表节点 +0x24。白名单扩名时此对合零改生效）。
    if let CallOutcome::Returned(v) = &outcome {
        if v.ret_kind() != Some(sig.ret) {
            return Err(CallError::RetMismatch {
                name: entry.name,
                expected: sig.ret,
            });
        }
    }
    Ok(outcome)
}

// ===== 脚本运行时与会话入口 =====

/// 地图脚本源形态（读取即分类，无部分状态）。
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptSource {
    /// 读取+扫描成功。
    Scanned(ScanReport),
    /// 按名开档失败（引擎 `Ordinal_279` 返 0 同形；条目存在≠可读取——
    /// `MapArchive::contains` 文档口径。语料形态：DotA 未命中，E-0212 事实D）。
    Absent,
    /// 非 UTF-8（JASS 源编码面未取证；不 lossy 改字节——如实失败）。
    NotUtf8 { bytes: usize },
}

/// GetHandleId 恒等实现的单次受控探测（会话记录面：唯一体级实现的真实调用
/// 痕迹；探测值 0——恒等映射对任意值成立，不依赖 null 语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbeCall {
    pub native: &'static str,
    pub arg: u32,
    pub returned: i32,
}

fn probe_call() -> ProbeCall {
    match call_native("GetHandleId", &[JassValue::Handle(0)]) {
        Ok(CallOutcome::Returned(JassValue::Integer(v))) => ProbeCall {
            native: "GetHandleId",
            arg: 0,
            returned: v,
        },
        _ => unreachable!("GetHandleId 恒等实现仅此一分支（体级证据 return param_1）"),
    }
}

/// 扫描摘要（会话可记录结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanSummary {
    pub source_bytes: usize,
    pub lines: usize,
    pub native_declarations: usize,
    pub unregistered_declarations: usize,
    /// 表内 native 引用总次数（token 级）。
    pub native_call_refs: u32,
    pub distinct_natives_referenced: usize,
    /// 引用中落 Unsupported（两种 reason 合计）的次数。
    pub unsupported_call_refs: u32,
    /// 引用中落 Supported 白名单的次数。
    pub supported_call_refs: u32,
    pub probe: ProbeCall,
}

fn summarize(report: &ScanReport) -> ScanSummary {
    let mut unsupported = 0u32;
    let mut supported = 0u32;
    let mut total = 0u32;
    for r in &report.native_refs {
        total += r.calls;
        match native_status(r.entry.name) {
            NativeStatus::Supported { .. } => supported += r.calls,
            NativeStatus::Unsupported { .. } => unsupported += r.calls,
            NativeStatus::Unknown { .. } => unreachable!("引用计数仅收表内名"),
        }
    }
    ScanSummary {
        source_bytes: report.source_bytes,
        lines: report.lines,
        native_declarations: report.declarations.len(),
        unregistered_declarations: report
            .issues
            .iter()
            .filter(|i| matches!(i, ScanIssue::UnregisteredNative { .. }))
            .count(),
        native_call_refs: total,
        distinct_natives_referenced: report.native_refs.len(),
        unsupported_call_refs: unsupported,
        supported_call_refs: supported,
        probe: probe_call(),
    }
}

/// 会话单次调用的可记录结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionOutcome {
    /// 源码在档且可扫描：摘要+受控探测调用。
    Scanned(ScanSummary),
    /// 无可执行面（Absent / 非 UTF-8——各自如实记录，不吞并）。
    NoScript {
        reason: NoScriptReason,
        bytes: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoScriptReason {
    Absent,
    NotUtf8,
}

/// 会话记录（供 GameSession 侧落日志/断言的最小可记录结果）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    pub outcome: SessionOutcome,
}

/// 最小脚本运行时：持一次读取+扫描结果，供会话单次调用。
///
/// **不是 VM**：不执行任何脚本函数体（编译器内环未取证）；能力面=
/// [`ScriptRuntime::call`]（native 分派透传）+ [`ScriptRuntime::invoke_once`]
/// （汇总+受控探测）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptRuntime {
    source: Option<ScriptSource>,
}

impl ScriptRuntime {
    /// 字节级入口（GameSession 侧接点：会话已持 war3map.j 字节时免重读）。
    pub fn from_map_script_bytes(bytes: &[u8]) -> ScriptSource {
        match std::str::from_utf8(bytes) {
            Ok(src) => ScriptSource::Scanned(scan_source(src)),
            Err(_) => ScriptSource::NotUtf8 { bytes: bytes.len() },
        }
    }

    /// 地图入口：按名开档读取 war3map.j（read 失败=Absent，引擎按名开档
    /// 返 0 同形）。不修改装载主链——只消费已开的 [`MapArchive`]。
    pub fn from_map(map: &mut MapArchive) -> ScriptSource {
        match map.read(MAP_SCRIPT_NAME) {
            Ok(bytes) => Self::from_map_script_bytes(&bytes),
            Err(_) => ScriptSource::Absent,
        }
    }

    /// 采纳一个源形态（空运行时=从未装载）。
    pub fn adopt(source: ScriptSource) -> Self {
        ScriptRuntime {
            source: Some(source),
        }
    }

    /// 从未装载（会话调用得 NoScript·Absent——防误读为「地图无脚本」，
    /// 调用方应先 adopt）。
    pub fn empty() -> Self {
        ScriptRuntime { source: None }
    }

    /// 源形态引用。
    pub fn source(&self) -> Option<&ScriptSource> {
        self.source.as_ref()
    }

    /// 扫描报告（未扫描=None）。
    pub fn scan_report(&self) -> Option<&ScanReport> {
        match &self.source {
            Some(ScriptSource::Scanned(report)) => Some(report),
            _ => None,
        }
    }

    /// native 调用分派（薄透传 [`call_native`]；会话侧调用点）。
    pub fn call(&mut self, name: &str, args: &[JassValue]) -> Result<CallOutcome, CallError> {
        call_native(name, args)
    }

    /// 会话单次调用入口：产出可记录结果（扫描摘要+受控 GetHandleId 探测）。
    ///
    /// 幂等（无副作用状态）；「调用一次」语义由调用方（GameSession）保证。
    pub fn invoke_once(&mut self) -> SessionRecord {
        let outcome = match &self.source {
            None => SessionOutcome::NoScript {
                reason: NoScriptReason::Absent,
                bytes: 0,
            },
            Some(ScriptSource::Scanned(report)) => SessionOutcome::Scanned(summarize(report)),
            Some(ScriptSource::Absent) => SessionOutcome::NoScript {
                reason: NoScriptReason::Absent,
                bytes: 0,
            },
            Some(ScriptSource::NotUtf8 { bytes }) => SessionOutcome::NoScript {
                reason: NoScriptReason::NotUtf8,
                bytes: *bytes,
            },
        };
        SessionRecord { outcome }
    }
}
