//! 装载会话执行链（E-0338 G2/G3 消费；写码窗 LOADCHAIN-W 2026-12-10）。
//!
//! 证据契约：
//! - **证据锚**：E-0338（`docs/evidence/e0338.md`）G2/G3 节＋E-0229 面2⑥⑦⑧＋
//!   E-0271 事实②＋E-0212 A2；raw `evidence/raw/out-20261210082813-*.json`（键站
//!   扫描＋字节裁决）／`out-20261210081801-*.json`／`out-20261210083903-*.json`。
//!   摘要 `evidence/summaries/e0338-loadchain.txt`（双跑同哈希）。
//! - **执行链全景（静态；E-0338 G3）**：Play（`FUN_6f2da110`）→ 元数据预载
//!   （`FUN_6f2c3160`→装载核 flag=1→`FUN_6f76e060` 查询→`FUN_6f29d270` 逐槽
//!   填充）→ 请求填充（`FUN_6f2d8970`）→ 会话编排（`FUN_6f2856d0` 模式归一）→
//!   mode 0 支装载执行体（`FUN_6f282fc0` 内联）→ 7e 注册启动体（尾面板）→
//!   装载屏激活 → 槽55 每帧进度回调（E-0238 值链）→ 完成尾通知 7e
//!   （`FUN_6f2bd430` 尾段，字节裁决）→ 启动体 `FUN_6f2848d0`（=既有
//!   [`LoadSession::run`] 全链的产品对应）。
//! - **帧泵协作模型**（G3-4 主定谳）：就绪位门 `FUN_6f2b3590` 的 callers＝世界
//!   启动/初始化链 7 站——世界初始化内联周期调泵门＝**单线程增量帧维持**；
//!   跨线程时序静态不可闭（E-0231 未决7 口径）。
//! - **模型边界（UNPROVEN）**：速度分类四值的业务语义名未钉（本模型只承载
//!   0..3 原值）；装载执行体的「装载核调用」在本库委托既有
//!   [`LoadSession`]（分类→存在门→容器链同链）——本模块只建模决策与字段
//!   写记录，不重实现装载核；运行期通知次序显式输入驱动。

use crate::glue::loadingpump::EVENT_KEY_GAME_START;
use crate::glue::session_channel::{
    BNET_MAGIC, CHANNEL_BUCKET_COUNT, KEY_PANEL_CB, KEY_READY_GATE, KEY_SESSION_72, KEY_TWIN_A_REG,
    KEY_TWIN_B_REG,
};

// ─────────────────────────
// G2：GameStart 键 `0x4009007e` 全表 10 站（字节级宿主归属；E-0338 G2 表）
// ─────────────────────────

/// 站点语义（E-0338 G2 裁决列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStartStationKind {
    /// `mov ecx,0x4009007e; call FUN_6f30eda0` 形发送（setup 带 census 形）。
    Send,
    /// 启动体体内自送（`FUN_6f2848d0` 0x6f284908；E-0229 xrefs 对合）。
    InBodySelfSend,
    /// 尾面板注册（`FUN_6f2856d0` 0x6f2859ae：键 7e→启动体/twin 二选一）。
    Register7e,
    /// CLoading 槽55 装载进度回调体完成尾真发送（0x6f2bd9a3 字节裁决：
    /// `mov [ebx+0x1f4],eax; mov ecx,0x4009007e; call FUN_6f30eda0`）。
    Slot55CompletionSend,
    /// 槽3 case1 预算消费=注销（0x6f2d58ba 字节裁决：call≈`FUN_6f30fa20`）。
    Case1Unregister,
    /// 装载会话拆除体 7e 键拆除族（`FUN_6f2ffa20` 未定名＝沿留）。
    Teardown7eFamily,
    /// CNetEventGameStart 网络构造发送（`FUN_6f2f7a40` 伪码直证；
    /// `FUN_6f30ada0` 双接口）。
    NetEventSend,
}

/// 站点行（站址＋宿主＋裁决）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameStartStation {
    pub site: u32,
    pub host: &'static str,
    pub kind: GameStartStationKind,
}

/// 全表（E-0338 G2；`search_bytes "7e 00 09 40"` 全 .text 10 站；E-0229⑥
/// census 7e×9 为本表 setup 带 6 行的 mov ecx 形子集）。
pub const GAME_START_KEY_STATIONS: [GameStartStation; 10] = [
    GameStartStation {
        site: 0x6f28_4576,
        host: "FUN_6f284550",
        kind: GameStartStationKind::Send,
    },
    GameStartStation {
        site: 0x6f28_483c,
        host: "FUN_6f2847f0",
        kind: GameStartStationKind::Send,
    },
    GameStartStation {
        site: 0x6f28_490e,
        host: "FUN_6f2848d0",
        kind: GameStartStationKind::InBodySelfSend,
    },
    GameStartStation {
        site: 0x6f28_5011,
        host: "FUN_6f284f90",
        kind: GameStartStationKind::Send,
    },
    GameStartStation {
        site: 0x6f28_508b,
        host: "FUN_6f285080",
        kind: GameStartStationKind::Send,
    },
    GameStartStation {
        site: 0x6f28_59ae,
        host: "FUN_6f2856d0",
        kind: GameStartStationKind::Register7e,
    },
    GameStartStation {
        site: 0x6f2b_d9a3,
        host: "FUN_6f2bd430",
        kind: GameStartStationKind::Slot55CompletionSend,
    },
    GameStartStation {
        site: 0x6f2d_58ba,
        host: "FUN_6f2d58b0",
        kind: GameStartStationKind::Case1Unregister,
    },
    GameStartStation {
        site: 0x6f2d_71ab,
        host: "FUN_6f2d7170",
        kind: GameStartStationKind::Teardown7eFamily,
    },
    GameStartStation {
        site: 0x6f2f_7a73,
        host: "FUN_6f2f7a40",
        kind: GameStartStationKind::NetEventSend,
    },
];

// ─────────────────────────
// G3：会话编排模式归一（FUN_6f2856d0 体级；E-0338 G3-5）
// ─────────────────────────

/// 模式归一（`FUN_6f2856d0` 头段门序；E-0338 G3-5）。
///
/// 体级分支表：`FUN_6f283400()` 门非零才归一；`[setup+0xb4]&0x200→0`／
/// `&0x100→1`／`mode==5→SHA-1 布防序（FUN_6f1cccc0(1,0)+thunk+FUN_6f30f630）
/// 且模式保持 5`（BNET 与否同形）／`BNET 魔数 'TENB'∧mode!=5→mode=4`／
/// 其余保持。返回 `(归一模式, SHA-1 布防序是否执行)`。
pub fn normalize_session_mode(
    gate: bool,
    setup_flags: u32,
    bnet_magic: u32,
    mode: u32,
) -> (u32, bool) {
    if !gate {
        return (mode, false);
    }
    if setup_flags & 0x200 != 0 {
        return (0, false);
    }
    if setup_flags & 0x100 != 0 {
        return (1, false);
    }
    if mode == 5 {
        return (5, true);
    }
    if bnet_magic == BNET_MAGIC {
        return (4, false);
    }
    (mode, false)
}

// ─────────────────────────
// G3：会话装载执行体（FUN_6f282fc0 形；E-0338 G3-2）
// ─────────────────────────

/// 存档局门位（`[ecx+0xa0]&0x200`；与 loadingpump 带门 bit9 同位——
/// `GAME_TYPE_FLAGS_SAVED_GAME` 编译期对合）。
pub const LOAD_EXEC_SAVED_GAME_BIT: u32 = 0x200;
const _: () = assert!(
    LOAD_EXEC_SAVED_GAME_BIT == crate::glue::loadingpump::GAME_TYPE_FLAGS_SAVED_GAME,
    "存档局门位与 loadingpump 带门单一对合锚破坏"
);

/// 速度分类原值（`[ecx+0x34]&0xf000000 → [game+0x46]`；业务语义名 UNPROVEN，
/// 只承载 0..3 原值——E-0338 G3-2/未决7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeedClass(pub u8);

impl SpeedClass {
    /// `FUN_6f282fc0` 尾段分支表：`0x4000000→2`／`0x1000000→0`／
    /// `0x8000000→3`／其余→1。
    pub fn from_packed(packed_flags: u32) -> Self {
        match packed_flags & 0xf000_000 {
            0x400_0000 => SpeedClass(2),
            0x100_0000 => SpeedClass(0),
            0x800_0000 => SpeedClass(3),
            _ => SpeedClass(1),
        }
    }
}

/// 装载执行输入（请求对象具名域投影；`FUN_6f2d8970` 9 参族中本链消费的
/// 具名域——其余 7 参 UNPROVEN 不猜，raw 字段族表在 glue::cases 不复制）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadExecInput {
    /// `+0xa0` game_type_flags（存档局门位）。
    pub game_type_flags: u32,
    /// `+0x54` 路径缓冲（装载核名参；常规图支）。
    pub name: String,
    /// `+0x34` 打包旗标（速度分类源＋会话旗折叠源）。
    pub packed_flags: u32,
    /// `+0x9c`（`[game+0x48]` 写源）。
    pub field_9c: u32,
    /// `+0x31`（`FUN_6f212450` 实参字节）。
    pub field_31: u8,
    /// `+0x3c`（装载核第三参）。
    pub field_3c: u32,
    /// `+0x40`（装载核第四参缓冲）。
    pub field_40: u32,
}

/// 字段写记录（`FUN_6f282fc0` 成功支的游戏/会话域写；headless 投影）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLoadWrites {
    /// 路径安装（`FUN_6f051310(ecx)`＝请求对象自身）。
    pub map_path_installed: bool,
    /// `[game+0x48]` ← 请求 `+0x9c`。
    pub game_0x48: u32,
    /// `[game+0x30+8] |= 请求 +0x34`（旗折叠；源非零才写）。
    pub session_flags_fold: u32,
    /// `FUN_6f212450(请求 +0x31)` 实参。
    pub func_212450_arg: u8,
    /// `[game+0x46]` 速度分类。
    pub speed_class: SpeedClass,
}

/// 装载执行结果（存档局支不调装载核——E-0338 G3-2 门序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionLoadExec {
    /// 常规图支：装载核同步调用（本库委托 [`LoadSession`] 全链）＋字段写。
    RegularMap(SessionLoadWrites),
    /// 存档局支：不调装载核（setup 域映射——`FUN_6f2821f0` 门/setup+0x348..
    /// 名装/`[game+0x48]=[setup+0x3e4]`/`FUN_6f212450(setup+0x379)`）。
    SavedGame,
}

/// 纯核（`FUN_6f282fc0` 门序＋成功支字段写记录；装载核调用本身委托
/// [`LoadSession`]，本核只产出决策记录）。
pub fn session_load_exec(req: &LoadExecInput) -> SessionLoadExec {
    if req.game_type_flags & LOAD_EXEC_SAVED_GAME_BIT != 0 {
        return SessionLoadExec::SavedGame;
    }
    SessionLoadExec::RegularMap(SessionLoadWrites {
        map_path_installed: true,
        game_0x48: req.field_9c,
        session_flags_fold: req.packed_flags,
        func_212450_arg: req.field_31,
        speed_class: SpeedClass::from_packed(req.packed_flags),
    })
}

// ─────────────────────────
// G2：槽55 完成尾（FUN_6f2bd430 尾段；E-0338 G2 字节裁决）
// ─────────────────────────

/// 完成尾步（`FUN_6f2bd430` 尾段序；0x6f2bd99c 起 20B 字节裁决＋伪码 160–186 行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot55TailStep {
    /// `DAT_6fbe5378=0`／`DAT_6fbe537c=0`（拆除清零对）。
    ClearSessionGlobals,
    /// `FUN_6f2c0920(0)`。
    Call6f2c0920,
    /// `vt+0xd0` 帧显隐（E-0177 极性锚）。
    VtD0FrameShow,
    /// `DAT_6fbe5380=this`。
    StoreSessionHost,
    /// `FUN_6f30f560()`＝`[会话+0x10]→[+8]→+0x610` 间接域读（载荷值源）。
    Read610Payload,
    /// `[this+0x1f4] ← 载荷`（E-0238⑦ 对合）。
    Store1f4,
    /// `mov ecx,0x4009007e; call FUN_6f30eda0`＝通知 GameStart（键,载荷）。
    NotifyGameStart,
}

/// 完成尾全序（7 步；E-0338 G2）。`FUN_6f30f560` 载荷值源＝+0x610 域显式
/// 输入（产品侧会话柄＝世界相位建立后可得——生产接线沿留）。
pub const SLOT55_COMPLETION_TAIL: [Slot55TailStep; 7] = [
    Slot55TailStep::ClearSessionGlobals,
    Slot55TailStep::Call6f2c0920,
    Slot55TailStep::VtD0FrameShow,
    Slot55TailStep::StoreSessionHost,
    Slot55TailStep::Read610Payload,
    Slot55TailStep::Store1f4,
    Slot55TailStep::NotifyGameStart,
];

// ─────────────────────────
// G3：Play 时元数据预载（FUN_6f2c3160 形；E-0338 G3-3）
// ─────────────────────────

/// 元数据记录步长（`FUN_6f76e060` 出参记录表步长 **0x6c**；填充读 `record+8`）。
pub const METADATA_RECORD_STRIDE: u32 = 0x6c;
/// 填充记录头偏移（`FUN_6f29d270(slot, record+8+i*0x6c)`）。
pub const METADATA_FILL_HEAD_OFF: u32 = 8;
/// 标签分配族（`Ordinal_403` 释放站串；E-0338 G3-3 伪码）。
pub const TAG_FORCE_DATA: &str = ".AUWEForceData";
pub const TAG_PLAYER_DATA: &str = ".AUWEPlayerData";

/// 元数据预载记录（Play→`FUN_6f2c3160`：装载核 flag=1 轻通过＋查询＋逐槽
/// 填充＝CLoadingPlayerSlot 数据源；E-0064 游标族消费）。
///
/// 出参域归属（E-0287 增补 E 事实㉒ RTTI 双标签字节定谳）：`count` 读自
/// out2[1]、记录表=out2[2]＝**AUWEForceData 表**（行名串源）；out1[2]=
/// AUWEPlayerData 表（本链不消费，归属定谳沿注）。RTTI 标签 VA 见
/// [`RTTI_TAG_FORCE_DATA_VA`]／[`RTTI_TAG_PLAYER_DATA_VA`]。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayMetadataPreload {
    /// 装载核轻通过实参（`(path, 1, 0xffffffff, 0)`——flag=1 元数据形）。
    pub load_core_args: (String, u32, u32, u32),
    /// `FUN_6f76e060` 查询出参：记录数＋记录表基（headless 投影为逐记录
    /// 偏移表 `rec+8+i*0x6c`）。
    pub record_count: u32,
    /// 逐槽填充行（`(槽序, 记录偏移)`）。
    pub slot_fills: Vec<(u32, u32)>,
}

/// 纯核：查询出参→逐槽填充行表（`count` 行、步长 0x6c、头偏移 8）。
pub fn metadata_preload(path: &str, record_count: u32) -> PlayMetadataPreload {
    let slot_fills = (0..record_count)
        .map(|i| (i, METADATA_FILL_HEAD_OFF + i * METADATA_RECORD_STRIDE))
        .collect();
    PlayMetadataPreload {
        load_core_args: (path.to_string(), 1, 0xffff_ffff, 0),
        record_count,
        slot_fills,
    }
}

// ─────────────────────────
// G3-EV20：行名串链（FUN_6f29d270 SetText 分派壳；E-0287 增补 E 事实⑳；
// 写码窗 PREFS-BAND-W 2026-12-12）
// ─────────────────────────

/// 行名分派壳 `FUN_6f29d270`（体 [0x6f29d270,0x6f29d29a) 42B；menu-ev20a
/// procedure_info/assembly 钉值）。
///
/// **读法勘正（增补 E 事实⑳）**：本壳与 9B 槽记录无关（e0287 消费注记三
/// 未决 4／消费注记二未决 5 的「0x6c 步长→9B 槽记录」前置读法作废）——
/// 9B 记录域＝`FUN_6f282b40`（`glue::netglue` 重建链段）。
pub const FN_ROW_NAME_DISPATCH: u32 = 0x6f29_d270;
/// 接收者行名带计数域（CTeamSetup 容器实例 +0x17c；asm `MOV EAX,[ECX+0x17c]`；
/// 接收者勘正＝E-0287 增补 F 事实㉔）。
pub const ROW_NAME_COUNT_OFF: u32 = 0x17c;
/// 接收者行名带表域（CTeamSetup 容器实例 +0x180；asm `MOV ECX,[ECX+0x180]`；
/// 同事实㉔）。
pub const ROW_NAME_TABLE_OFF: u32 = 0x180;
/// 行名带条目步长（asm `EDX*0x8`）。
pub const ROW_NAME_ENTRY_STRIDE: u32 = 8;
/// 条目内文本帧对象槽（asm `[ECX+EDX*8+0x4]`→SetText thiscall 接收者）。
pub const ROW_NAME_FRAME_IN_ENTRY: u32 = 4;
/// 唯一生产站（Play 面 `FUN_6f2c3160` 逐槽循环体内；callers 恰 1 宿主＝
/// menu-ev20a procedure_callers `["0x6f2c3160"]`，站字节裁决＝增补 E 事实⑳）。
pub const ROW_NAME_PLAY_STATION: u32 = 0x6f2c_3399;
/// Play 面循环体字节区间（C7 钉值 loop 0x6f2c3380..0x6f2c33a4；`INC ESI/
/// ADD EDI,0x6c/CMP ESI,EBX/JC` 循环闭）。
pub const ROW_NAME_PLAY_LOOP: (u32, u32) = (0x6f2c_3380, 0x6f2c_33a5);
/// TeamSetup pane→CTeamSetup 容器实例持域（asm `MOV ECX,[EAX+0x2e4]`，
/// EAX=[EBP-0x39a8]＝0x6f2c3194 prologue 存 this＝非出参域写；C7 对合）。
/// **接收者勘正（E-0287 增补 F 事实㉔）**：`[pane+0x2e4]`＝CTeamSetup 容器
/// 实例（工厂产物——屏 5 装载体 `FUN_6f2bfcd0` 经工厂 `FUN_6f0909c0` 建立，
/// 事实㉓），非 GS 单例（GS ctor `FUN_6f27ed60` 对象界 0xb4，无此域）；
/// R200 常量原名 `PANE_GS_PTR_OFF`「GS 单例」属误名，PREFS-SEMNAME-W 勘正
/// 落码（值与 asm 事实不变）。
pub const PANE_TEAM_SETUP_PTR_OFF: u32 = 0x2e4;
/// `FUN_6f76e060` 出参域归属 RTTI 标签（增补 E 事实㉒ 双标签释放字节裁决）：
/// `'.?AUWEForceData@@'` 于 out2 域／`'.?AUWEPlayerData@@'` 于 out1 域——
/// **out1[2]=PlayerData 表／out2[2]=ForceData 表**（行名串=ForceData 记录）。
pub const RTTI_TAG_FORCE_DATA_VA: u32 = 0x6fb8_9068;
/// out1 域 RTTI 标签 VA（`68 4c 90 b8 6f`）。
pub const RTTI_TAG_PLAYER_DATA_VA: u32 = 0x6fb8_904c;
/// 9B 槽带记录链 Play 站（`FUN_6f282b40(GS,0,1,0)`＝0 槽复位＋fire；C4 三站
/// 全谱之三，另两站见 [`crate::glue::netglue::SLOT_SETUP_REBUILD_STATIONS`]）。
pub const SLOT_SETUP_PLAY_STATION: u32 = 0x6f2c_32be;

/// CTeamSetup 行名带（`FUN_6f29d270` 接收者域投影：+0x17c 计数／+0x180 8B
/// 步长表，条目 +4=CTextFrame）。**表构造方已定谳**（E-0287 增补 F 事实㉓：
/// `FUN_6f2998f0` 唯一生产站，按 GS 9B 带 rec+4 team 分组建帧，8B 条目双写
/// {+0=行号,+4=CTextFrame*}）——本投影只承载已建立面，表条目以帧柄
/// （`None`=空位）显式输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSetupRowNameBand {
    /// `[CTeamSetup+0x17c]` 行计数（增补 F 事实㉔ 接收者勘正）。
    pub count: u32,
    /// `[CTeamSetup+0x180]` 表条目 +4 帧柄带（长度==count 为建模完整态）。
    pub frames: Vec<Option<u32>>,
    /// 分派记录（`(index, text)` 站序 headless 投影＝SetText 实参序）。
    pub dispatched: Vec<(u32, String)>,
}

impl TeamSetupRowNameBand {
    /// `FUN_6f29d270(index, text)` 逐句：`count!=0 ∧ index<count`（asm
    /// `TEST EAX,EAX; JZ`＋`CMP EDX,EAX; JNC`——**无符号比较**，index=
    /// 0xFFFFFFFF 不回绕放行）→`entry=table+index*8+4`→
    /// `SetText(entry, text)`（[`crate::glue::builders::TEXTFRAME_SET_TEXT`]
    /// ＝E-0166 在档单源 join）。返回是否分派（门拒＝false 静默，原版体
    /// 门拒支不写任何域）。
    pub fn set_row_text(&mut self, index: u32, text: &str) -> bool {
        if self.count == 0 || index >= self.count {
            return false;
        }
        let frame = self.frames.get(index as usize).copied().flatten();
        let _ = frame; // SetText thiscall 接收者（条目 +4）；帧写站面归 cframe 域
        self.dispatched.push((index, text.to_string()));
        true
    }
}

/// 行名串链纯核（Play 面 0x6f2c3380..0x6f2c33a4 循环逐句转录）：`count`＝
/// `FUN_6f76e060` 出参 out2[1]、表＝out2[2]（AUWEForceData 表 0x6c 步长，见
/// [`METADATA_RECORD_STRIDE`]）→逐站 `FUN_6f29d270(i, rec_i+8)`。
///
/// `texts[i]`＝第 i 条 ForceData 记录 +8 串（读面产物显式输入；偏移族＝
/// [`metadata_preload`] 的 [`PlayMetadataPreload::slot_fills`] 同单源）。
/// 返回逐行分派序（门拒行不计——原版体门拒静默）。
pub fn row_name_chain(band: &mut TeamSetupRowNameBand, texts: &[String]) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        let i = i as u32;
        if band.set_row_text(i, text) {
            out.push((i, text.clone()));
        }
    }
    out
}

// ─────────────────────────
// 通道注册面（会话编排尾面板；E-0229⑥⑦＋E-0338 G3-5 对合）
// ─────────────────────────

/// 尾面板注册序（`FUN_6f2856d0` 尾段；键族=census 钉值）：键 79（twinA）→
/// 键 7a（twin）→ 键 7e（启动体/twin 二选一）＋就绪门自注册（键 81，
/// `FUN_6f2847f0`，E-0231 事实B）与 cb-B/C（键 78，`FUN_6f283430`）。
pub fn register_session_panel(
    channel: &mut crate::glue::session_channel::SessionChannel,
    start_body: u32,
) {
    channel.register(KEY_TWIN_A_REG, 0x6f28_51a0, 0);
    channel.register(KEY_TWIN_B_REG, 0x6f28_5400, 0);
    channel.register(KEY_TWIN_A_REG, 0x6f28_5370, 0);
    channel.register(EVENT_KEY_GAME_START, start_body, 0);
    channel.register(KEY_READY_GATE, 0x6f28_47f0, 0);
    channel.register(KEY_PANEL_CB, 0x6f28_4730, 0);
    let _ = KEY_SESSION_72;
}

/// 通道常量编译期对合（桶数域与键域一致性）。
const _: () = assert!(CHANNEL_BUCKET_COUNT == 64);

#[cfg(test)]
mod tests {
    use super::*;

    /// G2：10 站表钉值（站址/宿主/裁决逐行＝E-0338 G2 表）。
    #[test]
    fn game_start_station_table_pins() {
        assert_eq!(GAME_START_KEY_STATIONS.len(), 10);
        let s = &GAME_START_KEY_STATIONS;
        assert_eq!((s[0].site, s[0].host), (0x6f28_4576, "FUN_6f284550"));
        assert_eq!((s[1].site, s[1].host), (0x6f28_483c, "FUN_6f2847f0"));
        assert_eq!(s[2].kind, GameStartStationKind::InBodySelfSend);
        assert_eq!((s[3].site, s[3].host), (0x6f28_5011, "FUN_6f284f90"));
        assert_eq!((s[4].site, s[4].host), (0x6f28_508b, "FUN_6f285080"));
        assert_eq!(s[5].kind, GameStartStationKind::Register7e);
        assert_eq!(s[6].site, 0x6f2b_d9a3);
        assert_eq!(s[6].kind, GameStartStationKind::Slot55CompletionSend);
        assert_eq!(s[7].site, 0x6f2d_58ba);
        assert_eq!(s[7].kind, GameStartStationKind::Case1Unregister);
        assert_eq!(s[8].site, 0x6f2d_71ab);
        assert_eq!(s[8].kind, GameStartStationKind::Teardown7eFamily);
        assert_eq!(s[9].site, 0x6f2f_7a73);
        assert_eq!(s[9].kind, GameStartStationKind::NetEventSend);
    }

    /// G3-5：模式归一分支表（`FUN_6f2856d0` 门序）。
    #[test]
    fn normalize_session_mode_branches() {
        // 门关：原样。
        assert_eq!(normalize_session_mode(false, 0, 0, 3), (3, false));
        // &0x200→0／&0x100→1。
        assert_eq!(normalize_session_mode(true, 0x200, 0, 3), (0, false));
        assert_eq!(normalize_session_mode(true, 0x100, 0, 3), (1, false));
        // mode==5→SHA-1 布防序＋保持（BNET 与否同形）。
        assert_eq!(normalize_session_mode(true, 0, BNET_MAGIC, 5), (5, true));
        assert_eq!(normalize_session_mode(true, 0, 0, 5), (5, true));
        // BNET∧mode!=5→4；非 BNET 保持。
        assert_eq!(normalize_session_mode(true, 0, BNET_MAGIC, 3), (4, false));
        assert_eq!(normalize_session_mode(true, 0, 0, 3), (3, false));
    }

    /// G3-2：速度分类四值（`FUN_6f282fc0` 尾段表）＋存档局门位。
    #[test]
    fn speed_class_and_saved_gate() {
        assert_eq!(SpeedClass::from_packed(0x400_0000), SpeedClass(2));
        assert_eq!(SpeedClass::from_packed(0x100_0000), SpeedClass(0));
        assert_eq!(SpeedClass::from_packed(0x800_0000), SpeedClass(3));
        assert_eq!(SpeedClass::from_packed(0x000_0000), SpeedClass(1));
        assert_eq!(SpeedClass::from_packed(0x200_0000), SpeedClass(1));
        let req = LoadExecInput {
            game_type_flags: 0x200,
            name: String::new(),
            packed_flags: 0,
            field_9c: 0,
            field_31: 0,
            field_3c: 0,
            field_40: 0,
        };
        assert_eq!(session_load_exec(&req), SessionLoadExec::SavedGame);
    }

    /// G3-2：常规图支字段写记录（成功支投影）。
    #[test]
    fn session_load_exec_regular_writes() {
        let req = LoadExecInput {
            game_type_flags: 0,
            name: "Maps\\Foo.w3x".into(),
            packed_flags: 0x400_0000 | 0x40,
            field_9c: 0x77,
            field_31: 3,
            field_3c: 1,
            field_40: 2,
        };
        match session_load_exec(&req) {
            SessionLoadExec::RegularMap(w) => {
                assert!(w.map_path_installed);
                assert_eq!(w.game_0x48, 0x77);
                assert_eq!(w.session_flags_fold, req.packed_flags);
                assert_eq!(w.func_212450_arg, 3);
                assert_eq!(w.speed_class, SpeedClass(2));
            }
            _ => panic!("常规图支"),
        }
    }

    /// G2：槽55 完成尾 7 步序。
    #[test]
    fn slot55_tail_order() {
        assert_eq!(SLOT55_COMPLETION_TAIL.len(), 7);
        assert_eq!(
            SLOT55_COMPLETION_TAIL[0],
            Slot55TailStep::ClearSessionGlobals
        );
        assert_eq!(SLOT55_COMPLETION_TAIL[4], Slot55TailStep::Read610Payload);
        assert_eq!(SLOT55_COMPLETION_TAIL[6], Slot55TailStep::NotifyGameStart);
    }

    /// G3-3：元数据预载（步长 0x6c／头偏移 8／轻通过实参）。
    #[test]
    fn metadata_preload_fills() {
        let p = metadata_preload("Maps\\Bar.w3x", 3);
        assert_eq!(
            p.load_core_args,
            ("Maps\\Bar.w3x".into(), 1, 0xffff_ffff, 0)
        );
        assert_eq!(p.slot_fills, vec![(0, 8), (1, 8 + 0x6c), (2, 8 + 2 * 0x6c)]);
        assert_eq!(METADATA_RECORD_STRIDE, 0x6c);
        assert_eq!(TAG_FORCE_DATA, ".AUWEForceData");
        assert_eq!(TAG_PLAYER_DATA, ".AUWEPlayerData");
    }

    /// 尾面板注册序落通道（键族钉值＋启动体载荷）。
    #[test]
    fn session_panel_registers() {
        let mut ch = crate::glue::session_channel::SessionChannel::new();
        register_session_panel(&mut ch, 0x6f28_48d0);
        let hit = ch.notify(EVENT_KEY_GAME_START, 0);
        assert_eq!(hit, vec![0x6f28_48d0], "键 7e→启动体载荷");
        assert_eq!(ch.notify(KEY_READY_GATE, 0), vec![0x6f28_47f0]);
    }

    /// G3-EV20：行名分派壳钉值（42B 体界/域偏移/步长/条目内槽/唯一生产站/
    /// 循环区间/pane→CTeamSetup 持域/RTTI 双标签/9B Play 站；E-0287 增补 E 事实⑳㉒）。
    #[test]
    fn row_name_dispatch_pins() {
        assert_eq!(FN_ROW_NAME_DISPATCH, 0x6f29_d270);
        assert_eq!((ROW_NAME_COUNT_OFF, ROW_NAME_TABLE_OFF), (0x17c, 0x180));
        assert_eq!((ROW_NAME_ENTRY_STRIDE, ROW_NAME_FRAME_IN_ENTRY), (8, 4));
        assert_eq!(ROW_NAME_PLAY_STATION, 0x6f2c_3399);
        assert_eq!(ROW_NAME_PLAY_LOOP, (0x6f2c_3380, 0x6f2c_33a5));
        assert_eq!(PANE_TEAM_SETUP_PTR_OFF, 0x2e4);
        assert_eq!(
            (RTTI_TAG_FORCE_DATA_VA, RTTI_TAG_PLAYER_DATA_VA),
            (0x6fb8_9068, 0x6fb8_904c)
        );
        assert_eq!(SLOT_SETUP_PLAY_STATION, 0x6f2c_32be);
        assert_eq!(
            crate::glue::builders::TEXTFRAME_SET_TEXT,
            0x6f0a_a130,
            "SetText 单源 join（E-0166 在档）"
        );
    }

    /// G3-EV20：分派壳门序（count==0 拒／无符号越界拒〔0xFFFFFFFF 不回绕〕/
    /// 在界分派序＝SetText 站序投影）。
    #[test]
    fn row_name_dispatch_gate() {
        let mut band = TeamSetupRowNameBand {
            count: 0,
            frames: vec![Some(0x11), Some(0x22)],
            dispatched: Vec::new(),
        };
        assert!(!band.set_row_text(0, "a"), "count==0 门拒（TEST/JZ）");
        band.count = 2;
        assert!(
            !band.set_row_text(2, "x"),
            "index==count 越界拒（JNC 无符号）"
        );
        assert!(!band.set_row_text(u32::MAX, "x"), "无符号比较不回绕放行");
        assert!(band.dispatched.is_empty(), "门拒支零写（原版体静默）");
        assert!(band.set_row_text(0, "A"));
        assert!(band.set_row_text(1, "B"));
        assert_eq!(
            band.dispatched,
            vec![(0, "A".to_string()), (1, "B".to_string())],
            "分派序＝SetText 站序"
        );
    }

    /// G3-EV20：行名串链 join（slot_fills 偏移单源＋逐行分派序）。
    #[test]
    fn row_name_chain_joins_preload() {
        let p = metadata_preload("Maps\\C.w3x", 3);
        let mut band = TeamSetupRowNameBand {
            count: 3,
            frames: vec![Some(1), Some(2), None],
            dispatched: Vec::new(),
        };
        let texts = [" forces".to_string(), " f2".to_string(), " f3".to_string()];
        let out = row_name_chain(&mut band, &texts);
        assert_eq!(out.len(), 3);
        assert_eq!(out[2], (2, " f3".to_string()));
        // 偏移单源：第 i 行文本源＝记录 +8+i*0x6c（slot_fills 同式）。
        for (i, (idx, _)) in out.iter().enumerate() {
            assert_eq!(*idx as usize, i);
            assert_eq!(
                p.slot_fills[i].1,
                METADATA_FILL_HEAD_OFF + i as u32 * METADATA_RECORD_STRIDE
            );
        }
    }
}
