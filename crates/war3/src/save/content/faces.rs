//! 存档内容层·写读字节流原语、五面 wire 模型与 blight/触发器存档面
//! （2026-12-11 自 `content.rs` 外移）。

use super::*;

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
