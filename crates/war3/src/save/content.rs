//! 存档内容层（P2 存档恢复刀面，2026-11-16；纯消费——容器层=既有产品件，
//! 原语/字段锚=E-0210/E-0211/E-0231/E-0160，详见 `.zcode/plans/
//! plan-save-restore-20261116.md`）。
//!
//! 分层边界（**不把内部 Rust 快照当作原版存档格式**）：
//! - 容器层（[`super`]：块流 8B `NetGameStore::ChunkHeader` + zlib 流 + 64 位
//!   字节偏移，E-0067/76/80/81/82/92/119）零重写，[`write_savegame`]/
//!   [`read_savegame`] 只做串接；
//! - 原语层：写读十原语的 LE/IEEE 语义转录（体级 VA 见 [`prim_va`]，
//!   E-0210）；
//! - 面层：[`SavegameContent`] 五面 **wire 模型**——字段本身=引擎偏移
//!   evidenced（触发器六字段序=E-0211 槽 18 体级；Timer 节点/族偏移=E-0231
//!   事实J；会话记录九域=E-0231 事实F/E-0213 面③），**分段帧与各面字段集合
//!   编排=模型层**（原版内容域帧未开档——E-0119 未决⑤，不发明魔数不冒充
//!   .w3z 等价物）；未证语义一律 raw 承载（见 [`SAVEGAME_PENDING`]）。
//!
//! 引擎态⇄wire 面的映射（捕获/恢复）在 [`crate::world_state`]——本文件不
//! import 引擎模型，保持 wire 纯度。

use super::{
    crc32, ChunkHeader, ChunkStream, ReadSession, SaveArchiveRead, SaveReadError, WriteSession,
};

// ---------------------------------------------------------------------------
// 写读原语 VA 锚（E-0210 事实①〔读原语定案〕+ 新事实⑤〔写原语面补全〕；
// E-0229 事实G-1/E-0178 复核同体族）
// ---------------------------------------------------------------------------

/// 内容层写读原语函数地址带（每件锚定 E-0210 在档 VA）。
pub mod prim_va {
    /// 写 byte（`FUN_6f04dfa0`）。
    pub const FN_WRITE_BYTE: u32 = 0x6f04_dfa0;
    /// 写 word（`FUN_6f04e050`）。
    pub const FN_WRITE_WORD: u32 = 0x6f04_e050;
    /// 写 dword（`FUN_6f04e1d0`——触发器槽 18 六字段同体，E-0211）。
    pub const FN_WRITE_DWORD: u32 = 0x6f04_e1d0;
    /// 写 dword 变体（`FUN_6f04e0b0`）。
    pub const FN_WRITE_DWORD_ALT: u32 = 0x6f04_e0b0;
    /// 写 float（`FUN_6f0527d0`，IEEE）。
    pub const FN_WRITE_FLOAT: u32 = 0x6f05_27d0;
    /// 写 C 串含 NUL（`FUN_6f04ea50`）。
    pub const FN_WRITE_CSTRING: u32 = 0x6f04_ea50;
    /// 读 byte（`FUN_6f04d3b0`）。
    pub const FN_READ_BYTE: u32 = 0x6f04_d3b0;
    /// 读 word（`FUN_6f04d420`）。
    pub const FN_READ_WORD: u32 = 0x6f04_d420;
    /// 读 dword（`FUN_6f04d4f0`：`stream_ensure(4)`→copy→pos+4）。
    pub const FN_READ_DWORD: u32 = 0x6f04_d4f0;
    /// 读 u32 出参形（`FUN_6f04d490`，48B/20 条 `ret 4`；E-0210/E-0319 EV4·EV5）。
    pub const FN_READ_U32_OUT: u32 = 0x6f04_d490;
    /// 读限长 C 串（`FUN_6f04dcb0`，如 `0x100`/`0x800`；E-0319 EV4·EV5）。
    pub const FN_READ_CSTRING_BOUNDED: u32 = 0x6f04_dcb0;
    /// 写 u32 值形（`FUN_6f04e110`；`FUN_6f1fd040` 写 `CampaignDataReg+0x44`；E-0319 EV5）。
    pub const FN_WRITE_U32_VAL: u32 = 0x6f04_e110;
    /// 按偏移回填 u32（`FUN_6f04edf0`；`FUN_6f1fd040` 回填计数；E-0319 EV5）。
    pub const FN_PATCH_U32_AT: u32 = 0x6f04_edf0;
    /// store 存档版本号 getter（`FUN_6f2f20e0`，7B/2 条：`mov eax,[ecx+0x238]; ret`；E-0319 EV5）。
    pub const FN_STORE_GET_VERSION: u32 = 0x6f2f_20e0;
    /// 读 float（`FUN_6f0527b0`，32B/18 条经 `FUN_6f04d490` 读 4B 位型写入 `*edx`）。
    pub const FN_READ_FLOAT: u32 = 0x6f05_27b0;
}

/// 内容层错误（读侧；截断面=stream_ensure 语义结构化）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentError {
    /// 流不足（`stream_ensure(n)` 拒绝；E-0210 读 dword 体语义）。
    Truncated {
        /// 需要字节数。
        need: usize,
        /// 缺口处内容偏移。
        at: usize,
    },
    /// cstring 至流尾未见 NUL。
    UnterminatedString {
        /// 起始内容偏移。
        at: usize,
    },
    /// 解码完成后仍有残余字节（严格 EOF——模型帧闭合门）。
    Trailing {
        /// 残余字节数。
        count: usize,
    },
    /// Timer 回调形状 wire 值域外（0/1/2 之外）。
    TimerCallbackKind {
        /// wire 原值。
        got: u32,
    },
    /// 族计数 ≠4（E-0231 事实J 四族）。
    FamilyCount {
        /// wire 原值。
        got: u32,
    },
}

/// 存档读总错（容器层+内容层）。
#[derive(Debug, Clone, PartialEq)]
pub enum SavegameError {
    /// 容器层（块流/zlib）。
    Container(SaveReadError),
    /// 内容层。
    Content(ContentError),
}

impl From<SaveReadError> for SavegameError {
    fn from(e: SaveReadError) -> Self {
        Self::Container(e)
    }
}

impl From<ContentError> for SavegameError {
    fn from(e: ContentError) -> Self {
        Self::Content(e)
    }
}

// ---------------------------------------------------------------------------
// WireWriter / WireReader（E-0210 原语语义：LE/IEEE/cstring-NUL）
// ---------------------------------------------------------------------------

/// 写侧字节流（原语序=调用方编排；每方法对应一枚 [`prim_va`] 写原语）。
#[derive(Debug, Default)]
pub struct WireWriter {
    buf: Vec<u8>,
}

impl WireWriter {
    pub fn new() -> Self {
        Self::default()
    }

    /// 写 byte（`FUN_6f04dfa0`）。
    pub fn write_byte(&mut self, v: u8) {
        self.buf.push(v);
    }

    /// 写 word LE（`FUN_6f04e050`）。
    pub fn write_word(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    /// 写 dword LE（`FUN_6f04e1d0`）。
    pub fn write_dword(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    /// 写 float LE/IEEE（`FUN_6f0527d0`）。
    pub fn write_float(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    /// 写 C 串含 NUL（`FUN_6f04ea50`——恰好一个终结 NUL；嵌入 NUL 会破坏
    /// 读侧恢复，调用方保证 cstr 语义）。
    pub fn write_cstring(&mut self, s: &[u8]) {
        self.buf.extend_from_slice(s);
        self.buf.push(0);
    }

    /// 已写字节。
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// 产物。
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
}

/// 读侧字节流（`stream_ensure` 截断面结构化；严格 EOF 由 [`WireReader::
/// finish`] 把守）。
#[derive(Debug)]
pub struct WireReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> WireReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn ensure(&self, n: usize) -> Result<(), ContentError> {
        if self.data.len() - self.pos < n {
            Err(ContentError::Truncated {
                need: n,
                at: self.pos,
            })
        } else {
            Ok(())
        }
    }

    /// 读 byte（`FUN_6f04d3b0`）。
    pub fn read_byte(&mut self) -> Result<u8, ContentError> {
        self.ensure(1)?;
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    /// 读 word LE（`FUN_6f04d420`）。
    pub fn read_word(&mut self) -> Result<u16, ContentError> {
        self.ensure(2)?;
        let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    /// 读 dword LE（`FUN_6f04d4f0`：ensure(4)→copy→pos+4）。
    pub fn read_dword(&mut self) -> Result<u32, ContentError> {
        self.ensure(4)?;
        let b: [u8; 4] = self.data[self.pos..self.pos + 4].try_into().unwrap();
        self.pos += 4;
        Ok(u32::from_le_bytes(b))
    }

    /// 读 float LE/IEEE（`FUN_6f0527b0`）。
    pub fn read_float(&mut self) -> Result<f32, ContentError> {
        let bits = self.read_dword()?;
        Ok(f32::from_bits(bits))
    }

    /// 读 cstring（至 NUL；NUL 不入产物）。
    pub fn read_cstring(&mut self) -> Result<Vec<u8>, ContentError> {
        let start = self.pos;
        while self.pos < self.data.len() {
            if self.data[self.pos] == 0 {
                let v = self.data[start..self.pos].to_vec();
                self.pos += 1;
                return Ok(v);
            }
            self.pos += 1;
        }
        Err(ContentError::UnterminatedString { at: start })
    }

    /// 已消费偏移。
    pub fn position(&self) -> usize {
        self.pos
    }

    /// 严格 EOF（残余=[`ContentError::Trailing`]）。
    pub fn finish(&self) -> Result<(), ContentError> {
        let rest = self.data.len() - self.pos;
        if rest == 0 {
            Ok(())
        } else {
            Err(ContentError::Trailing { count: rest })
        }
    }
}

// ---------------------------------------------------------------------------
// 五面 wire 模型（字段=引擎偏移注记；集合编排=模型层，见档头）
// ---------------------------------------------------------------------------

/// 地图会话面（模型层布局；字段=装载核产物 raw）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapSessionFace {
    /// HM3W 容器名（cstring raw；恢复门匹配键之一）。
    pub map_name: Vec<u8>,
    /// w3i 版本（恢复门匹配键之二；装载期版本门 ≤25 已过）。
    pub w3i_version: u32,
    /// HM3W 名后玩家槽计数（E-0229 增补面3②）。
    pub declared_player_slots: u32,
    /// 会话相位暂停镜像（glue judge 口径；模型镜像位）。
    pub session_paused: bool,
}

/// 一条会话玩家记录面（E-0231 事实F 九域 raw；字段=记录偏移注记）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlotRecordFace {
    /// `[记录+0x278]` GAME_STATE。
    pub state_0278: i32,
    /// `[记录+0x27c]` 复位前状态。
    pub prev_state_027c: i32,
    /// `[记录+0x284]` 命令缓冲。
    pub cmd_buffer_0284: i32,
    /// `[记录+0x288]` 加入置 1。
    pub joined_0288: i32,
    /// `[记录+0x28c]` 加入置 1。
    pub flag_028c: i32,
    /// `[记录+0x2dc]` 网槽字节。
    pub net_slot_02dc: u8,
    /// `[记录+0x2dd]` 暂停发起者字节（0xff=无）。
    pub pauser_02dd: u8,
    /// `[记录+0x2e0]` 存档超时预算（ms；非零挡恢复——E-0231 恢复站门）。
    pub save_budget_02e0: i32,
    /// `[记录+0x2e4]` 存档完成后恢复旗。
    pub resume_after_save_02e4: i32,
    /// `[记录+0x13c]` 加入描述符（0x2e dword raw；宽度恢复门校验）。
    pub descriptor_013c: Vec<u32>,
}

/// 时钟面（`crate::worldclock::WorldClock` 域 raw 镜像；字段=[env+偏移]
/// 注记；`local_slot_0610` 别名域归槽面单一源，不入本面）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClockFace {
    /// `[env+0x278]` 会话状态机。
    pub state_0278: i32,
    /// `[env+0x614]` 子状态。
    pub sub_state_0614: i32,
    /// `[env+0x22bc]` 暂停旗标。
    pub paused_22bc: i32,
    /// `[env+0x2248]` 首帧门。
    pub first_frame_2248: i32,
    /// `[env+0x224c]` 上次时间戳。
    pub prev_ts_224c: i32,
    /// `[env+0x2250]` 世界时间预算（ms）。
    pub budget_2250: i32,
    /// `[env+0x22b0]` 速度档浮速。
    pub speed_22b0: f32,
    /// `[env+0x22b4]` 速度分子。
    pub speed_num_22b4: i32,
    /// `[env+0x22b8]` 速度分母。
    pub speed_den_22b8: i32,
    /// `[env+0x2258]` 自适应档位分母。
    pub adaptive_2258: i32,
    /// `[env+0x225c]` 自适应输入 A。
    pub adapt_a_225c: i32,
    /// `[env+0x284]` 本机命令缓冲。
    pub cmd_buffer_0284: i32,
    /// `[env+0x22a8]` 速率档索引。
    pub rate_idx_22a8: i32,
    /// `[env+0x22ac]` 速率档换算。
    pub rate_scale_22ac: f32,
    /// `[env+0x1c70]` 游戏毫秒计数（**继续推进断言锚**）。
    pub game_ms_1c70: i32,
    /// `[env+0x22c0]` 子计数（模 250）。
    pub sub_counter_22c0: u32,
    /// `[env+0x1c6c]` 派发模式标记。
    pub dispatch_mode_1c6c: i32,
    /// `[env+0x2ec]` 自适应空闲域 A。
    pub busy_a_02ec: u32,
    /// `[env+0x2f4]` 自适应空闲域 B。
    pub busy_b_02f4: i32,
    /// `[env+0x13fc/0x139c/0x13c4/0x13bc/0x13b8]` 五计数和输入。
    pub busy_counters: [i32; 5],
}

/// 实体审计面（**引擎实体序列化未证**——E-0229 G-1 `.wgc` 288B 记录族≠
/// 存档面；本面=装载审计摘要承载，恢复侧不回写）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntityAuditFace {
    /// war3map.doo 头在档。
    pub doo_present: bool,
    /// 成功实例化计数（两段门通过）。
    pub placed: u32,
    /// 定义门拒绝计数。
    pub rejected: u32,
    /// 异常台账计数。
    pub anomalies: u32,
}

/// 一个 Timer 节点面（字段偏移=E-0231 事实J 体级：[node+4]/[+0x10]/
/// [+0x12]/[+0x14]；period 存储位未证=模型输入；族身份=模型输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerNodeFace {
    /// `[node+4]` 到期时刻（float 比较键）。
    pub due_04: f32,
    /// `[node+0x10]` 旗标（bit0=周期、bit16=0x20000 在队）。
    pub flags_010: u32,
    /// `[node+0x12]` 使能位。
    pub enabled_012: u16,
    /// `[node+0x14]` 序号（堆平键 tiebreak）。
    pub seq_014: u32,
    /// 回调形状（wire 0=族1 分发站/1=族2·3 槽 18/2=族4 直调）。
    pub callback_kind: u32,
    /// 周期（模型输入——引擎 period 存储位未证）。
    pub period: f32,
    /// 分层钟链态承载（TIMER-EV2 ⑥；产品链状态——None=非分层）。
    pub tier: Option<TimerTierFace>,
}

/// 分层钟链态 wire 面（`word[+0x14]`/`word[+0x16]`/`[Ext+0x18]`/旗 bit4）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TimerTierFace {
    /// word[+0x14] 层数基。
    pub base_014: u16,
    /// word[+0x16] 剩余层数。
    pub remaining_016: u16,
    /// `[Extended+0x18]` 档余量。
    pub mod_018: f32,
    /// 旗 bit4 分层臂使能面。
    pub armed_bit4: bool,
}

/// 一个 Timer 族面（[+0x40] 当前时刻/[+0x44] tick 计数；节点序=堆序原样）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimerFamilyFace {
    /// `[族+0x40]` 当前时刻。
    pub now_040: f32,
    /// `[族+0x44]` tick 计数。
    pub tick_count_044: u32,
    /// 堆节点（堆序承载——恢复侧整堆回填，不重排）。
    pub nodes: Vec<TimerNodeFace>,
    /// 差分供给暂态（产品自建观测面——TIMER-EV2 ⑨定谳：引擎无对应结构、
    /// LoadGame 族钟不入序列；产品差分供给包装（TIMER-EV2 ①契约 1）的续跑
    /// 需要它＝弹出基=cand 语义下锁步精确续跑的承载，TIMER-W2 登记面升级）。
    pub last_refresh_048: Option<f32>,
}

/// Timer 域面（四族+自由链计数+fire 总数；E-0231 事实J 布局）。
///
/// [`Default`]＝四空族（族计数门=4 的编码不变量——空 Vec 不可编码）。
#[derive(Debug, Clone, PartialEq)]
pub struct TimerDomainFace {
    /// 四族。
    pub families: Vec<TimerFamilyFace>,
    /// `[+0x3c]` 自由链计数。
    pub free_list_count: u32,
    /// fire 总数（观测面）。
    pub fires: u32,
}

impl Default for TimerDomainFace {
    fn default() -> Self {
        TimerDomainFace {
            families: vec![TimerFamilyFace::default(); 4],
            free_list_count: 0,
            fires: 0,
        }
    }
}

/// 触发器六字段序（E-0211 增补C 槽 18=FUN_6f27bc30 体级：`FUN_6f04e1d0`
/// 写 dword×6，偏移序恰为此——面层唯一体级字段序证据）。
pub const TRIGGER_SAVE_FIELDS: [u32; 6] = [0x20, 0x58, 0x5c, 0x60, 0x74, 0x78];

/// 触发器面六字段语义注记（与 [`TRIGGER_SAVE_FIELDS`] 同序；[5] 语义未证
/// =raw 承载）。
pub const TRIGGER_FIELD_NOTES: [&str; 6] = [
    "+0x20 使能旗标（==0 各门放行）",
    "+0x58 求值计数（fire 体 ++）",
    "+0x5c 执行计数（TEST 后 ++）",
    "+0x60 待决/等待计数（特例键 0x80274 递减）",
    "+0x74 末次求值结果累加器",
    "+0x78 raw（语义未证——E-0211 沿留，承载不应用）",
];

// ---------------------------------------------------------------------------
// blight 域存档面（E-0278 增补（JGAP-EV）§Q5 FUN_6f473110 体级，2026-12-07
// JGAP-Q6-W 消费窗；R160 增补（BLIGHT-EV2）枚举序定谳＝写/读全同序＋ref
// 走查捕获源序；活效果对象产品捕获面未建模，不入五面模型帧）
// ---------------------------------------------------------------------------

/// blight 域序列化写体入口（`FUN_6f473110`，jgap-ev-static.txt §Q5 全 26 条；
/// `0x6f473160`=体中段标号非入口——尾段=+0x58 写+ret 4）。
pub const FN_BLIGHT_SAVE_WRITE: u32 = 0x6f47_3110;
/// blight 域对象（CEffectBlight）vtable 实基（**R160 勘正**：`0x6f9adca8`——
/// COL 0x6f9adca4→TD '.?AVCEffectBlight@@' RTTI 锚；旧基 `0x6f9adca0`=
/// 前类 `InstanceGenerator<CEffectBlight>` 尾槽（BLIGHT_VT_LEGACY_DUMP_BASE），
/// 64 槽 dump 以旧基起算、槽偏移−8=实基偏移；写体实挂 vt+0x48=`0x6f9adcf0`
/// ＝+0x50 槽位自证数值不变）。
pub const BLIGHT_VT_BASE: u32 = 0x6f9a_dca8;
/// G 节 64 槽 dump 旧基（`InstanceGenerator<CEffectBlight>` 尾槽 0x6f472a90；
/// jgap §Q5「vt 基 0x6f9adca0+0x50=槽20」基址偏 8 勘误已归档）。
pub const BLIGHT_VT_LEGACY_DUMP_BASE: u32 = 0x6f9a_dca0;
/// 序列化读对偶体（`FUN_6f472f40`，vt+0x4c＝实基；R160：65 条，**序全同**
/// ＝FUN_6f04d4f0 dword×4（+0x20/+0x38/+0x54/+0x58 直写）＋FUN_6f0527b0
/// f32×3（经 +0x3c/+0x44/+0x4c FloatMini vt[0] setter 写入——镜像
/// +0x40/+0x48/+0x50 同步）＝**写/读序一致＝枚举序定谳**）。
pub const FN_BLIGHT_SAVE_READ: u32 = 0x6f47_2f40;
/// ref 走查体（`FUN_6f472a20`，vt+0x44＝实基；FUN_6f039810 dword 走查原语
/// ＋FUN_6f03ac00 FloatMini 走查原语＋FUN_6f1a7bf0 注册核）＝**捕获源枚举序**。
pub const FN_BLIGHT_REF_WALK: u32 = 0x6f47_2a20;
/// ref 走查序（域对象偏移序＝捕获源枚举序；含 FloatMini 三子对象
/// +0x3c/+0x44/+0x4c——序列化环不经过它们、走 f32 镜像 +0x40/+0x48/+0x50）。
pub const BLIGHT_REF_WALK_ORDER: [u32; 7] = [0x20, 0x38, 0x3c, 0x44, 0x4c, 0x54, 0x58];

/// blight 域七字段序（E-0278 增补（JGAP-EV）§Q5 体级直录；R160 读对偶序
/// 全同＝枚举序定谳）：`(域对象偏移, 是否 f32)`，序＝`FUN_6f04e1d0`（dword
/// 写原语，E-0210 同体）{+0x20,+0x38}→`FUN_6f0527d0`（f32 写原语）{+0x40,
/// +0x48,+0x50}→`FUN_6f04e1d0` {+0x54,+0x58}——存档序列化域第二体级字段
/// 序证据（第一=触发器六字段）。语义（R160 ctor/写读体定谳）：+0x20 门域
/// dword、+0x38 add 旗、+0x40/+0x48/+0x50 f32 镜像三元（FloatMini 子对象
/// +0x3c/+0x44/+0x4c 的镜像；+0x48 兼周期 f32）、+0x54 步数 dword（周期泵
/// inc 写面）、+0x58 u16 玩家掩码。
pub const BLIGHT_SAVE_FIELDS: [(u32, bool); 7] = [
    (0x20, false),
    (0x38, false),
    (0x40, true),
    (0x48, true),
    (0x50, true),
    (0x54, false),
    (0x58, false),
];

/// 一个 blight 域存档面（七字段序=[`BLIGHT_SAVE_FIELDS`]；字段=raw 位型。
/// R160：写/读序全同＝枚举序定谳；捕获源序=[`BLIGHT_REF_WALK_ORDER`]；
/// 活效果对象产品捕获面未建模＝不入 [`SavegameContent`] 模型帧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlightDomainSaveFace {
    /// 七字段 raw 位型（序=[`BLIGHT_SAVE_FIELDS`]；f32 域按位型直写）。
    pub fields: [u32; 7],
}

/// `FUN_6f473110` blight 域序列化写体站级转录（jgap-ev-static.txt §Q5 直录）：
/// ecx=域对象(this)、[ebp+8]=流写器、`ret 4`；dword 域写站形
/// `push [edi+off]→call`（ecx=写器）、f32 域写站形
/// `mov eax,[edi+off]→mov [ebp+8],eax→lea edx,[ebp+8]→call`（值经栈槽、
/// edx=&槽）；序=[`BLIGHT_SAVE_FIELDS`]。
pub fn blight_domain_save_write(w: &mut WireWriter, face: &BlightDomainSaveFace) {
    for (&(off, is_float), &raw) in BLIGHT_SAVE_FIELDS.iter().zip(face.fields.iter()) {
        let _ = off; // 偏移注记（语义=R160 定谳见 BLIGHT_SAVE_FIELDS 档注）
        if is_float {
            w.write_float(f32::from_bits(raw)); // FUN_6f0527d0（IEEE LE）
        } else {
            w.write_dword(raw); // FUN_6f04e1d0
        }
    }
}

/// `FUN_6f472f40` 序列化读体站级转录（R160：65 条；**序=[`BLIGHT_SAVE_FIELDS`]
/// 与写体全同**）：dword×4（FUN_6f04d4f0）+0x20/+0x38/+0x54/+0x58 直写；
/// f32×3（FUN_6f0527b0）经 +0x3c/+0x44/+0x4c FloatMini vt[0] setter 写入
/// （镜像 +0x40/+0x48/+0x50 同步——产品 face 位型等价直写）。字段语义
/// 见 [`BLIGHT_SAVE_FIELDS`] 档注。
pub fn blight_domain_save_read(
    face: &mut BlightDomainSaveFace,
    w: &mut WireReader<'_>,
) -> Result<(), ContentError> {
    for (slot, &(off, is_float)) in BLIGHT_SAVE_FIELDS.iter().enumerate() {
        let _ = off; // 偏移注记（语义=R160 定谳见 BLIGHT_SAVE_FIELDS 档注）
        let _ = is_float; // 读体原语形：dword=FUN_6f04d4f0／f32=FUN_6f0527b0
        face.fields[slot] = w.read_dword()?;
    }
    Ok(())
}

/// 一条触发器存档面（六字段序=[`TRIGGER_SAVE_FIELDS`]；句柄=身份标签，
/// 模型层——原版写方枚举序未证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerSaveFace {
    /// 触发器句柄（身份标签；恢复侧按句柄匹配）。
    pub handle: i32,
    /// 六字段（raw dword；序=[`TRIGGER_SAVE_FIELDS`]）。
    pub fields: [u32; 6],
}

/// 存档内容五面（wire 纯模型；编排序=encode 固定序：map→clock→slots→
/// entities→timers→triggers——模型帧，见档头）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SavegameContent {
    /// 地图会话面。
    pub map: MapSessionFace,
    /// 时钟面。
    pub clock: ClockFace,
    /// 会话玩家记录面（含槽计数/本机槽头域）。
    pub slots: Vec<SlotRecordFace>,
    /// 本机槽 `[env+0x610]`（别名域单一源=槽面头）。
    pub local_slot_0610: i32,
    /// 实体审计面。
    pub entities: EntityAuditFace,
    /// Timer 域面。
    pub timers: TimerDomainFace,
    /// 触发器面。
    pub triggers: Vec<TriggerSaveFace>,
}

/// 存档线 Pending 清单（未证不实现不冒充；逐条锚证据未决号）。
pub const SAVEGAME_PENDING: &[&str] = &[
    ".w3z 档名/目录命名未证（语料缺——E-0119 未决④/E-0206）；已证路径族=\
     Save\\Profile%d 空位搜索+Campaigns.w3p（E-0160 事实④）",
    "期望输出长=调用方供给（槽 12 param_2 avail_out 语义）；档内自描述长度\
     域未证——E-0119 未决⑤",
    "内容分段帧（section 计数/次序）=模型层；原版内容域帧未开档（E-0119 未\
     决⑤：档级头/魔数未证，不发明）",
    "块头双校验被哈希域未证（E-0092 未决②）——写侧承载 crc32(载荷) 双槽",
    "压缩泵本体未实现（E-0081 公开源码域转写归后续刀）——写侧=RFC1950 \
     stored 块（zlib 合法 level 0 输出）；读侧走真解码器",
    "载荷 >0xFFFF 读侧不可自档恢复（E-0119 未决③：kind=载荷长低 16 位）\
     ——写侧按 ≤0xFFFF 分块",
    "引擎实体序列化面未证（E-0229 G-1 .wgc 288B 记录族≠存档面）——实体面\
     =装载审计摘要承载，恢复侧不回写",
    "玩家 gold/lumber 等资源域未证——玩家状态面=会话记录九域 raw",
    "JASS Instance 逐名存/恢复面=形状级（E-0211 FUN_6f7f0690 只锚不展开）\
     ——脚本全局/串堆不入档，恢复后脚本域=重新装载产物",
    "触发器写方枚举序/档内身份编码未证——句柄=模型身份标签；未注册触发器\
     不入捕获面",
    "blight 域面（E-0278 增补 JGAP-EV §Q5 七字段序；R160 增补（BLIGHT-EV2）\
     写/读序全同＝枚举序定谳＋ref 走查捕获源序）序列化环已闭（写/读转录在库\
     blight_domain_save_write/read）——活效果对象产品捕获面未建模，未入五面\
     模型帧",
];

// ---------------------------------------------------------------------------
// encode / decode（模型帧固定序；严格 EOF）
// ---------------------------------------------------------------------------

/// 内容编码（写原语序固定；[`prim_va`] 语义）。
pub fn encode_savegame(c: &SavegameContent) -> Vec<u8> {
    let mut w = WireWriter::new();
    // map 面。
    w.write_cstring(&c.map.map_name);
    w.write_dword(c.map.w3i_version);
    w.write_dword(c.map.declared_player_slots);
    w.write_byte(u8::from(c.map.session_paused));
    // clock 面（dword 域经 dword 原语、float 域经 float 原语）。
    let k = &c.clock;
    w.write_dword(k.state_0278 as u32);
    w.write_dword(k.sub_state_0614 as u32);
    w.write_dword(k.paused_22bc as u32);
    w.write_dword(k.first_frame_2248 as u32);
    w.write_dword(k.prev_ts_224c as u32);
    w.write_dword(k.budget_2250 as u32);
    w.write_float(k.speed_22b0);
    w.write_dword(k.speed_num_22b4 as u32);
    w.write_dword(k.speed_den_22b8 as u32);
    w.write_dword(k.adaptive_2258 as u32);
    w.write_dword(k.adapt_a_225c as u32);
    w.write_dword(k.cmd_buffer_0284 as u32);
    w.write_dword(k.rate_idx_22a8 as u32);
    w.write_float(k.rate_scale_22ac);
    w.write_dword(k.game_ms_1c70 as u32);
    w.write_dword(k.sub_counter_22c0);
    w.write_dword(k.dispatch_mode_1c6c as u32);
    w.write_dword(k.busy_a_02ec);
    w.write_dword(k.busy_b_02f4 as u32);
    for &b in &k.busy_counters {
        w.write_dword(b as u32);
    }
    // slots 面（头=槽计数+本机槽别名域单一源）。
    w.write_dword(c.slots.len() as u32);
    w.write_dword(c.local_slot_0610 as u32);
    for s in &c.slots {
        w.write_dword(s.state_0278 as u32);
        w.write_dword(s.prev_state_027c as u32);
        w.write_dword(s.cmd_buffer_0284 as u32);
        w.write_dword(s.joined_0288 as u32);
        w.write_dword(s.flag_028c as u32);
        w.write_byte(s.net_slot_02dc);
        w.write_byte(s.pauser_02dd);
        w.write_dword(s.save_budget_02e0 as u32);
        w.write_dword(s.resume_after_save_02e4 as u32);
        w.write_dword(s.descriptor_013c.len() as u32);
        for &d in &s.descriptor_013c {
            w.write_dword(d);
        }
    }
    // entities 面（审计摘要）。
    w.write_byte(u8::from(c.entities.doo_present));
    w.write_dword(c.entities.placed);
    w.write_dword(c.entities.rejected);
    w.write_dword(c.entities.anomalies);
    // timers 面（族计数门=4——E-0231 事实J）。
    w.write_dword(c.timers.families.len() as u32);
    for f in &c.timers.families {
        w.write_float(f.now_040);
        w.write_dword(f.tick_count_044);
        // 差分供给暂态（产品自建观测面——byte 存在旗+float）。
        w.write_byte(u8::from(f.last_refresh_048.is_some()));
        if let Some(v) = f.last_refresh_048 {
            w.write_float(v);
        }
        w.write_dword(f.nodes.len() as u32);
        for n in &f.nodes {
            w.write_float(n.due_04);
            w.write_dword(n.flags_010);
            w.write_word(n.enabled_012);
            w.write_dword(n.seq_014);
            w.write_dword(n.callback_kind);
            w.write_float(n.period);
            // 分层钟链态（byte 旗+word×2+float——TIMER-EV2 ⑥产品链状态）。
            w.write_byte(u8::from(n.tier.is_some()));
            if let Some(t) = n.tier {
                w.write_word(t.base_014);
                w.write_word(t.remaining_016);
                w.write_float(t.mod_018);
                w.write_byte(u8::from(t.armed_bit4));
            }
        }
    }
    w.write_dword(c.timers.free_list_count);
    w.write_dword(c.timers.fires);
    // triggers 面（六字段序=TRIGGER_SAVE_FIELDS）。
    w.write_dword(c.triggers.len() as u32);
    for t in &c.triggers {
        w.write_dword(t.handle as u32);
        for &f in &t.fields {
            w.write_dword(f);
        }
    }
    w.into_bytes()
}

/// 内容解码（严格 EOF；族计数门；wire→面）。
pub fn decode_savegame(data: &[u8]) -> Result<SavegameContent, ContentError> {
    let mut r = WireReader::new(data);
    // map 面。
    let map_name = r.read_cstring()?;
    let w3i_version = r.read_dword()?;
    let declared_player_slots = r.read_dword()?;
    let session_paused = r.read_byte()? != 0;
    // clock 面。
    let dword = |r: &mut WireReader| -> Result<i32, ContentError> { Ok(r.read_dword()? as i32) };
    let state_0278 = dword(&mut r)?;
    let sub_state_0614 = dword(&mut r)?;
    let paused_22bc = dword(&mut r)?;
    let first_frame_2248 = dword(&mut r)?;
    let prev_ts_224c = dword(&mut r)?;
    let budget_2250 = dword(&mut r)?;
    let speed_22b0 = r.read_float()?;
    let speed_num_22b4 = dword(&mut r)?;
    let speed_den_22b8 = dword(&mut r)?;
    let adaptive_2258 = dword(&mut r)?;
    let adapt_a_225c = dword(&mut r)?;
    let cmd_buffer_0284 = dword(&mut r)?;
    let rate_idx_22a8 = dword(&mut r)?;
    let rate_scale_22ac = r.read_float()?;
    let game_ms_1c70 = dword(&mut r)?;
    let sub_counter_22c0 = r.read_dword()?;
    let dispatch_mode_1c6c = dword(&mut r)?;
    let busy_a_02ec = r.read_dword()?;
    let busy_b_02f4 = dword(&mut r)?;
    let mut busy_counters = [0i32; 5];
    for b in &mut busy_counters {
        *b = dword(&mut r)?;
    }
    // slots 面。
    let slot_count = r.read_dword()? as usize;
    let local_slot_0610 = dword(&mut r)?;
    let mut slots = Vec::with_capacity(slot_count);
    for _ in 0..slot_count {
        let state_0278 = dword(&mut r)?;
        let prev_state_027c = dword(&mut r)?;
        let cmd_buffer_0284 = dword(&mut r)?;
        let joined_0288 = dword(&mut r)?;
        let flag_028c = dword(&mut r)?;
        let net_slot_02dc = r.read_byte()?;
        let pauser_02dd = r.read_byte()?;
        let save_budget_02e0 = dword(&mut r)?;
        let resume_after_save_02e4 = dword(&mut r)?;
        let desc_len = r.read_dword()? as usize;
        let mut descriptor_013c = Vec::with_capacity(desc_len);
        for _ in 0..desc_len {
            descriptor_013c.push(r.read_dword()?);
        }
        slots.push(SlotRecordFace {
            state_0278,
            prev_state_027c,
            cmd_buffer_0284,
            joined_0288,
            flag_028c,
            net_slot_02dc,
            pauser_02dd,
            save_budget_02e0,
            resume_after_save_02e4,
            descriptor_013c,
        });
    }
    // entities 面。
    let doo_present = r.read_byte()? != 0;
    let placed = r.read_dword()?;
    let rejected = r.read_dword()?;
    let anomalies = r.read_dword()?;
    // timers 面。
    let family_count = r.read_dword()?;
    if family_count != 4 {
        return Err(ContentError::FamilyCount { got: family_count });
    }
    let mut families = Vec::with_capacity(4);
    for _ in 0..4 {
        let now_040 = r.read_float()?;
        let tick_count_044 = r.read_dword()?;
        // 差分供给暂态（byte 存在旗+float）。
        let last_refresh_048 = if r.read_byte()? != 0 {
            Some(r.read_float()?)
        } else {
            None
        };
        let node_count = r.read_dword()? as usize;
        let mut nodes = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            let due_04 = r.read_float()?;
            let flags_010 = r.read_dword()?;
            let enabled_012 = r.read_word()?;
            let seq_014 = r.read_dword()?;
            let callback_kind = r.read_dword()?;
            if callback_kind > 2 {
                return Err(ContentError::TimerCallbackKind { got: callback_kind });
            }
            let period = r.read_float()?;
            // 分层钟链态（byte 旗+word×2+float）。
            let tier = if r.read_byte()? != 0 {
                Some(TimerTierFace {
                    base_014: r.read_word()?,
                    remaining_016: r.read_word()?,
                    mod_018: r.read_float()?,
                    armed_bit4: r.read_byte()? != 0,
                })
            } else {
                None
            };
            nodes.push(TimerNodeFace {
                due_04,
                flags_010,
                enabled_012,
                seq_014,
                callback_kind,
                period,
                tier,
            });
        }
        families.push(TimerFamilyFace {
            now_040,
            tick_count_044,
            nodes,
            last_refresh_048,
        });
    }
    let free_list_count = r.read_dword()?;
    let fires = r.read_dword()?;
    // triggers 面。
    let trigger_count = r.read_dword()? as usize;
    let mut triggers = Vec::with_capacity(trigger_count);
    for _ in 0..trigger_count {
        let handle = r.read_dword()? as i32;
        let mut fields = [0u32; 6];
        for f in &mut fields {
            *f = r.read_dword()?;
        }
        triggers.push(TriggerSaveFace { handle, fields });
    }
    r.finish()?;
    Ok(SavegameContent {
        map: MapSessionFace {
            map_name,
            w3i_version,
            declared_player_slots,
            session_paused,
        },
        clock: ClockFace {
            state_0278,
            sub_state_0614,
            paused_22bc,
            first_frame_2248,
            prev_ts_224c,
            budget_2250,
            speed_22b0,
            speed_num_22b4,
            speed_den_22b8,
            adaptive_2258,
            adapt_a_225c,
            cmd_buffer_0284,
            rate_idx_22a8,
            rate_scale_22ac,
            game_ms_1c70,
            sub_counter_22c0,
            dispatch_mode_1c6c,
            busy_a_02ec,
            busy_b_02f4,
            busy_counters,
        },
        slots,
        local_slot_0610,
        entities: EntityAuditFace {
            doo_present,
            placed,
            rejected,
            anomalies,
        },
        timers: TimerDomainFace {
            families,
            free_list_count,
            fires,
        },
        triggers,
    })
}

// ---------------------------------------------------------------------------
// 压缩泵替身：RFC1950 stored 流（E-0081 边界——codec 本体转写归后续刀）
// ---------------------------------------------------------------------------

/// RFC1950 adler32（模 65521 两和；与 `mpq::inflate` 私有实现经回环互证——
/// 读侧真解码器=oracle）。
pub fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// zlib level 0（stored）流编码：2B 头（CM=8/CINFO=7、FLEVEL=0、FCHECK 合法）
/// + RFC1951 BTYPE=00 分片块（≤65535B/块，final 位置尾）+ adler32 BE 尾。
///
/// **压缩泵替身**：deflate codec 本体未实现（E-0081 公开源码域）；stored 块
/// =zlib 1.1.4 合法输出位形（level 0），原版读会话（inflateInit2_ wbits≤15）
/// 可展开——回环经真解码器验证。
pub fn zlib_store_stream(data: &[u8], block_size: usize) -> Vec<u8> {
    let block_size = block_size.clamp(1, 65535);
    let mut z = Vec::with_capacity(data.len() + data.len() / block_size * 5 + 11);
    z.extend_from_slice(&[0x78, 0x01]); // 0x7801 % 31 == 0（FCHECK 合法）
    let mut chunks = data.chunks(block_size).peekable();
    if data.is_empty() {
        // 空载荷=单个 final 空 stored 块（LEN=0）。
        z.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    }
    while let Some(chunk) = chunks.next() {
        let final_bit = if chunks.peek().is_some() { 0u8 } else { 1u8 };
        let len = chunk.len() as u16;
        z.push(final_bit); // BFINAL/BTYPE=00
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(chunk);
    }
    z.extend_from_slice(&adler32(data).to_be_bytes());
    z
}

// ---------------------------------------------------------------------------
// 存档档级串接（容器层复用）
// ---------------------------------------------------------------------------

/// 写侧分块上限（E-0119 未决③：kind=载荷长低 16 位——载荷 >0xFFFF 读侧
/// 不可自档恢复；写侧按 ≤0xFFFF 分块）。
pub const CHUNK_MAX_PAYLOAD: usize = 0xFFFF;

/// 内容→存档档（encode → stored zlib 流 → [`WriteSession`] 分块写；块头
/// 校验对承载 crc32(载荷)——被哈希域未证 E-0092 未决②，读侧不校验）。
///
/// 版本门：会话开启实参族=[`super::DEFLATE_OPEN_PARAMS`]（zlib "1.1.4"
/// 版本门，`Z_VERSION_ERROR=-6`）——[`WriteSession::open`] 契约单一源。
pub fn write_savegame(content: &SavegameContent) -> WriteSession {
    let wire = encode_savegame(content);
    let z = zlib_store_stream(&wire, 4096);
    let mut session = WriteSession::open();
    for chunk in z.chunks(CHUNK_MAX_PAYLOAD) {
        let crc = crc32(chunk);
        session
            .write_chunk(chunk, [crc, crc])
            .expect("新开写会话门恒开——块写不失败（模型不变量）");
    }
    session
}

/// 存档档→内容（[`super::read_save_archive`] → [`decode_savegame`]）。
///
/// `expected_len`=期望内容字节数（**调用方供给**——槽 12 param_2 avail_out
/// 语义；档内自描述长度域未证=E-0119 未决⑤）。
pub fn read_savegame(
    file: &[u8],
    expected_len: usize,
) -> Result<(SaveArchiveRead, SavegameContent), SavegameError> {
    let archive = super::read_save_archive(file, expected_len)?;
    let content = decode_savegame(&archive.inflated)?;
    Ok((archive, content))
}

/// 读会话对象透明透出（槽 12 形态回填校验面）。
pub fn read_session_of(archive: &SaveArchiveRead) -> &ReadSession {
    &archive.session
}

/// RFC1950 stored 块流精确展开长度预扫描（写侧 [`zlib_store_stream`] 形对合；
/// 非存储块（btype!=0）返 `None`＝真 deflate 档不可自扫——显式 None，不猜长度）。
///
/// 单源注记：原为 `glue::sp_meta` 私有件（LMLOAD-SAVEDGAME-W 2026-12-11 迁入
/// 读侧——读档局装载链 [`read_savegame_auto_len`] 与 `LoadSaved` 列表元数据
/// （`sp_meta::extract_w3z_metadata`）同一探测，两消费方共用本件）。
pub fn stored_zlib_uncompressed_len(payload: &[u8]) -> Option<usize> {
    if payload.len() < 6 {
        return None;
    }
    let cmf = payload[0];
    let flg = payload[1];
    if (cmf & 0x0f) != 8 || (((cmf as u16) << 8 | flg as u16) % 31) != 0 || (flg & 0x20) != 0 {
        return None;
    }
    let mut pos = 2usize;
    let mut total = 0usize;
    loop {
        let hdr = *payload.get(pos)?;
        pos += 1;
        let bfinal = (hdr & 1) != 0;
        let btype = (hdr >> 1) & 0x3;
        if btype != 0 {
            return None;
        }
        let len = u16::from_le_bytes(payload.get(pos..pos + 2)?.try_into().ok()?) as usize;
        let nlen = u16::from_le_bytes(payload.get(pos + 2..pos + 4)?.try_into().ok()?);
        if (len as u16) != !nlen {
            return None;
        }
        pos += 4;
        if pos.checked_add(len)? > payload.len() {
            return None;
        }
        pos += len;
        total = total.checked_add(len)?;
        if bfinal {
            break;
        }
    }
    (pos + 4 <= payload.len()).then_some(total)
}

/// 自动探测展开长度并读档（槽 12 param_2 avail_out=调用方供给语义的写侧形
/// 对合承载：档内自描述长度域未证＝E-0119 未决⑤，产品以写侧 stored 形扫描
/// 兜底；真 deflate 档扫描 `None`→`SavegameError::Container(Inflate)` 显式
/// 失败，不猜长度）。调用方＝读档局装载链与 `LoadSaved` 列表元数据两面。
pub fn read_savegame_auto_len(
    file: &[u8],
) -> Result<(SaveArchiveRead, SavegameContent), SavegameError> {
    let mut stream = ChunkStream::new(file);
    let mut payload = Vec::new();
    while let Some((_hdr, chunk)) = stream.next_chunk()? {
        payload.extend_from_slice(chunk);
    }
    let expected_len = stored_zlib_uncompressed_len(&payload).ok_or_else(|| {
        SavegameError::Container(SaveReadError::Inflate(
            "stored-zlib 长度探测失败（非存储块流——真 deflate 档自描述长度域未证，\
             E-0119 未决⑤；调用 read_savegame 显式供长）"
                .into(),
        ))
    })?;
    read_savegame(file, expected_len)
}

/// 首块头（结构检面）。
pub fn first_header_of(archive: &SaveArchiveRead) -> Option<ChunkHeader> {
    archive.blocks.first().copied()
}

// ---------------------------------------------------------------------------
// 存档路径族（E-0160 事实④：FUN_6f20db00 写侧三件）
// ---------------------------------------------------------------------------

/// 存档路径写方（`FUN_6f20db00`：`"%sSave\Profile%d"` 空位搜索 + `"Profile%d"`
/// 档名 + `"%s\Campaigns.w3p"` 落名；E-0160 事实④）。
pub const FN_PROFILE_PATH_WRITER: u32 = 0x6f20_db00;
/// `"%s\\Campaigns.w3p"` 格式串 VA（0x6f9701a8 全库唯一引用即 FUN_6f20db00
/// ——E-0160 事实④）。
pub const CAMPAIGNS_W3P_FMT_VA: u32 = 0x6f97_01a8;
/// Profile 空位搜索上界（E-0160 事实④：<100000）。
pub const PROFILE_SLOT_SEARCH_LIMIT: u32 = 100_000;

/// Profile 目录名（`"%sSave\Profile%d"`——`install_root` 含尾分隔符与否由
/// 调用方定；原版 %s=安装根）。
pub fn profile_dir(install_root: &str, profile: u32) -> String {
    format!("{install_root}Save\\Profile{profile}")
}

/// 档名（`"Profile%d"`）。
pub fn profile_file_stem(profile: u32) -> String {
    format!("Profile{profile}")
}

/// 战役进度文件名（`"%s\\Campaigns.w3p"`——目录内落名）。
pub fn campaigns_w3p(dir: &str) -> String {
    format!("{dir}\\Campaigns.w3p")
}

/// Profile 空位搜索（0..[`PROFILE_SLOT_SEARCH_LIMIT`] 首个不存在位；全占=
/// None）。
pub fn first_free_profile(exists: impl Fn(u32) -> bool) -> Option<u32> {
    (0..PROFILE_SLOT_SEARCH_LIMIT).find(|&n| !exists(n))
}
