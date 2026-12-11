//! 昼夜与光照域·时间驱动令牌/阈值监视/昼夜过渡事件/光照槽记录与宿主/色表对象/模型槽/
//! 光照域配置与状态（E-0313 Q1 A1–A6；2026-12-11 自 `daynight.rs` 外移）。

use super::*;

/// 推进器令牌（`CGameState+0x70`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeDriverToken {
    pub rate: f32,
    pub refcount: u32,
}

/// 阈值监听器令牌（`+0x74` 回卷 / `+0x78` Dawn / `+0x7c` Dusk）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeThresholdMonitor {
    /// `1`＝上穿（`>= limit`），`0`＝下穿（`<= limit`）。
    pub direction: u32,
    pub limit: f32,
    pub event_key: u32,
}

/// `CGameState::vt+0x0c FUN_6f26b550` 跳表命中臂。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStateDispatchArm {
    Wrap,
    DayNight,
    ArmB3f0,
    ArmDe20,
    ArmB620,
    ArmB540,
    Ret1,
}

/// 昼夜变化事件记录（`FUN_6f266020` 发出的 `0x80264`/`0x80265`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayNightTransitionEvent {
    pub event_key: u32,
    pub is_day: bool,
    pub callback_va: u32,
}

/// 光照回调本体三式（EV4 D：**刷新回调即注册的 cb A/B/C 本体**——EV2 F/EV3 C 已档
/// 三体，「回调体未取证」就此闭）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightSlotCallback {
    /// 回调 A `FUN_6f36ea90`：`out = soft_div(soft_mul([+0x398], T), [+0x39c])`
    /// （4B 写入 `*out`；emu L.A 位型钉）。
    DayBlend,
    /// 回调 B `FUN_6f362650`：槽 8 链读 12B 拷 `out`。
    ColormapSlot,
    /// 回调 C `FUN_6f36ea70`：`[+0x18c]` 12B 直拷 `out`。
    Snapshot18c,
}

/// `FUN_6f18ecd0`/`FUN_6f18e700` 槽记录（EV4 C/D 记录结构定谳：`[inner+0x10]` 槽表项
/// 指向；`+0` vt／`+4/+8` 有序链／`+0xc` 类型字节／`+0xd` 门字节（bit0=入列、bit1=臂选、
/// bit2=刷新门）／`+0x10` cbfn／`+0x14` ctx／`+0x18` 旗(float)／`+0x1c..+0x27` 快照 12B）。
///
/// 模型自身槽 0/1 与全局宿主槽 7/8 **各用自己的记录**（EV4 C：注册站全部落在模型上；
/// 帧宿主/Draw 只读全局宿主槽 7/8）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightSlotRecord {
    /// `[rec+0x0d]` 门字节：bit2＝刷新门（`0x04`）、bit1＝臂选（`0x02`）。
    pub gate: u8,
    /// `[rec+0x1c..0x27]` 12B 快照。
    pub snapshot: [f32; 3],
    /// `[rec+0x10]` 已绑定回调（`None`＝引擎 cbfn 0：刷新分派只清门）。
    pub cbfn: Option<LightSlotCallback>,
    /// `[rec+0x18]` 旗（`movss` 按 float 存＝`FUN_6f18ee20` 有序插入优先级；注册站
    /// 全部传 `0.0`）。
    pub flag: f32,
    /// 刷新体宽度＝12B 型（EV4 D：slot1/3 族 `0x6f96476c` 的 `vt+4` 体 `movq`
    /// 预置/提交 12B）；`false`＝4B 型（slot2/7＝槽 7、slot6/8＝槽 8、slot5 族——
    /// raw 伪码 `local_8 = [rec+0x1c]` 4B 预置；提交宽＝vt+0xc setter 写回宽，
    /// E-0336 事实① `[rec+0x1c]←*edx` 4B（644/7a8 族））。
    pub wide_refresh: bool,
    /// 审计：`FUN_6f18ecd0` 注册次数（含重注册；登记即再武装）。
    pub register_count: u32,
    /// 审计：`FUN_6f18ee20` 有序插入次数（EV4 C 插入条件＝门 bit0 ∨ cbfn≠0
    /// 〔E-0336 Q7 定谳〕；产品注册恒 cbfn≠0＝恒插入）。
    pub ordered_inserts: u32,
    /// `[entry+0x0c]` 字节本值（EV6 D.2 entry 结构读法＝旗；EV4 C 槽记录读法＝类型
    /// 字节〔模型 slot0=6/slot1=3〕——同一偏移双读法未裁决＝表基身份沿留，产品承载
    /// 本值不裁定语义归属）。标旗习语 dword 低字节写站。
    pub entry_flag_0c: u8,
    /// `[entry+0x10]` dword 本值（EV6 D.2 读法＝掩码——标旗习语源操作数
    /// `dword[entry+0xc] |= dword[entry+0x10] | mark`；EV4 C 读法＝cbfn。**同一偏移
    /// 双读法冲突**：产品与 `cbfn` 分立承载、互不合并互不回写，裁决归取证窗）。
    /// 引擎 mask 运行期真值未取证＝显式输入（零态缺省 0＝非引擎值，登记）。
    pub entry_mask_10: u32,
}

impl LightSlotRecord {
    /// 写侧标旗（EV6 §C 装载链尾段 idiom 字节形；体级锚＝b3 raw `FUN_6f0956b0` 尾段
    /// `*(uint*)(edx+0xc) |= *(uint*)(edx+0x10) | 1`、b1 raw `FUN_6f094dd0` 助手本体
    /// `in_ECX+0xc |= in_ECX+0x10 | param_1`、在库 huddyn-f-round4 `FUN_6f2baa70`
    /// 同习语 `| 5` 形）。
    ///
    /// dword 语义（+0xc 起 4 字节）：`v = entry_mask_10 | mark` → `[+0xc] |= v 低 8 位`、
    /// `[+0xd]`（读核门字节）`|= v 第 2 字节`、`[+0xe]/[+0xf] |= 第 3/4 字节`
    /// （**产品未承载 +0xe/+0xf**＝读核门域外登记）。读侧对合＝[`DayNightState::
    /// read_host_slot`] 的 `[entry+0xd] & 0x04` 刷新门（EV4 D）——mask 含 `0x400`
    /// 时标旗即武装刷新门＝「装载/设置施加→标旗→下次槽读触发刷新回调」读写闭环
    /// （EV6 §C 定谳；引擎 mask 运行期真值未取证＝显式输入演示）。
    pub fn mark_entry_flags(&mut self, mark: u32) {
        let v = self.entry_mask_10 | mark;
        self.entry_flag_0c |= (v & 0xff) as u8;
        self.gate |= ((v >> 8) & 0xff) as u8;
    }
}

/// `[obj+0x34]` → 槽取数体 `FUN_6f18e700` 上下文（ecx=inner）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightSlotHost {
    /// `[inner+0x10]` 槽表：表项 4B 记录指针（`None`＝空项）；引擎消费面＝槽 7/8
    /// （帧宿主 FUN_6f368480 读站②③⑦与 Draw 侧 FUN_6f182300），其余槽号消费方
    /// 不在本读数面（登记沿留）。
    pub slot_table: Vec<Option<LightSlotRecord>>,
}

/// `[light+0x19c]` 光照域槽宿主对象（`FUN_6f362650` 链入参＋帧宿主读链宿主；
/// EV4 A：CGameUI ctor 经 `FUN_6f357810→FUN_6f36d530` 挂接，产品承载＝显式输入）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightColormapObject {
    /// `[obj+0x34]`（`FUN_6f343150/6f3431c0` 读出转交 `FUN_6f18ea90→FUN_6f18e700`）。
    pub slot_host: Option<LightSlotHost>,
}

/// 光照域模型槽（`[light+0x338]` day、`[+0x33c]` night、`[+0x354]` sky）。
///
/// EV4 C/F：每模型＝CSpriteUber_（工厂 `FUN_6f1850d0(ecx=1)`，ctor `FUN_6f180800`
/// 九记录槽表）；注册目标＝**模型自身槽 0/1**（cb A→槽 0、cb B/C→槽 1），ctor
/// 记录初值＝槽 0 门 `1`（bit0 入列）、槽 1 门 `0`（§5 钉）。模型自身槽 0/1 的
/// 读侧触发体（装载完成链）未逐＝U-13（产品无读路径）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightModelSlot {
    pub object_id: u32,
    pub path: String,
    pub load_requests: u32,
    /// 模型自身槽 0 记录（ctor 门初值 `1`；注册 cb A、type 6）。
    pub slot0: LightSlotRecord,
    /// 模型自身槽 1 记录（ctor 门初值 `0`；注册 cb B/C、type 3）。
    pub slot1: LightSlotRecord,
}

impl LightModelSlot {
    /// 新模型 ctor 形（`FUN_6f180800` 九记录槽表的槽 0/1 两记录；快照初值
    /// slot0/1 未钉＝承载零值非证据，§5 仅钉 slot2/7=1.0f、slot6=0xff、slot8=−1）。
    pub(super) fn new_model(object_id: u32, path: &str) -> Self {
        Self {
            object_id,
            path: path.to_string(),
            load_requests: 1,
            slot0: LightSlotRecord {
                gate: 1,
                ..LightSlotRecord::default()
            },
            slot1: LightSlotRecord::default(),
        }
    }
}

/// `FUN_6f0956b0` 模型设置记录（`[this+0x98]` rec；EV6 §C 装载完成链体级，b3 raw
/// 反编译全形转录；旗域＝`rec+0` 字节：bit2=刻度臂、bit0=槽 7 位写臂、bit1=旋转臂）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModelSettingsRecord {
    /// `rec+0` 旗字节（伪码 `**(byte **)(in_ECX+0x98) & 4/1/2` 三臂）。
    pub flags: u8,
    /// `rec+4..+0xc`：槽 7 merge-write 实参 vec3（站 0x6f095705＝edx 7；flags=0
    /// ＝三分量全取）。
    pub slot7_vec: [f32; 3],
    /// `rec+0x10`：旋转角（度）——bit1 臂经 `(deg × 3.1415927) / 180.0`（伪码
    /// 浮点渲染；x87 双舍入 vs SSE f32 链未取证＝产品 f32 链显式口径）。
    pub rotation_degrees: f32,
    /// `rec+0x14..+0x1c`：槽 8 merge-write 实参 vec3（站 0x6f095755＝edx 8）。
    pub slot8_vec: [f32; 3],
    /// `rec+0x20`：else 支第二标量（ed50 依赖接口；伪码序＝先 +0x24 后 +0x20）。
    pub scalar_20: f32,
    /// `rec+0x24`：else 支第一标量。
    pub scalar_24: f32,
    /// `rec+0x28`：刻度标量（bit2 臂 ed50 依赖接口）。
    pub scale_28: f32,
    /// `rec+0x2c`：形态判别（`==1` → 槽 8 merge-write；否则双标量）。
    pub form_2c: i32,
}

/// [`DayNightState::apply_model_settings`] 施加报告（审计面；ed50/fae0/a2570/f1a0
/// 依赖接口只记形不造行为——ed50 刻度/旋转标量臂、fae0/a2570/f1a0 引用计数对＝
/// 引擎内存机制，未逐体＝登记）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModelSettingsApplyReport {
    /// rec 缺（引擎 `[this+0x98]==0` 早退）＝施加体零效果。
    pub rec_absent: bool,
    /// bit2 刻度臂点火（值＝`[rec+0x28]`；ed50 承载面沿留）。
    pub scale_arm: Option<f32>,
    /// bit0 槽 7 位写（merge-write 合并结果；产品宿主槽表承载）。
    pub slot7_merged: Option<[f32; 3]>,
    /// bit1 旋转臂弧度值（`(deg × 3.1415927) / 180.0`；ed50 承载面沿留）。
    pub rotation_radians: Option<f32>,
    /// `form==1` 槽 8 写（merge-write 合并结果）。
    pub slot8_merged: Option<[f32; 3]>,
    /// `form!=1` 双标量（序＝先 +0x24 后 +0x20）。
    pub scalar_arms: Option<(f32, f32)>,
    /// 尾段标旗已落（mark=1；字节效果见 [`LightSlotRecord::mark_entry_flags`]）。
    pub flag_marked: bool,
}

/// `FUN_6f02a4b0` 装配结果（EV4 B：`[CGameUI+0x398]/[+0x39c]` 两槽）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightDomainConfig {
    /// `[+0x398]`＝`config("Misc","ScaledAnimTime")`。
    pub scaled_anim_time: f32,
    /// `[+0x39c]`＝`config("Misc","DayHours")`。
    pub day_hours: f32,
}

impl LightDomainConfig {
    /// `FUN_6f35efb0` 装配站转录（EV4 B；值站 0x6f35f624/0x6f35f644，ctor 零站
    /// 0x6f34a274/0x6f34a27e）：按 `FUN_6f02a4b0(ecx=&out, edx=节名, 栈=(键, 默认))`
    /// 参序查 `[Misc]` 两键，**缺节/缺键＝出参默认 `0`（push 0 钉）恒返回不报错不猜**。
    /// 真档（`Units\MiscData.txt`，War3Patch.mpq，sha256 `430bbacf…`）＝`60`/`24`。
    ///
    /// 解析语义＝`[Misc]` 节内 `键 = 值` 行（引擎 INI 键值查表等价面）；值经 f32
    /// 解析，解析失败行同缺键（出参默认）。
    pub fn from_miscdata(text: &str) -> Self {
        let mut out = Self::default();
        let mut in_misc = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_misc = line[1..line.len() - 1].eq_ignore_ascii_case(LIGHT_CONFIG_SECTION);
                continue;
            }
            if !in_misc {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val_s = v.split("//").next().unwrap_or("").trim();
            let Ok(val) = val_s.parse::<f32>() else {
                continue;
            };
            if key.eq_ignore_ascii_case(LIGHT_CONFIG_KEY_SCALED_ANIM_TIME) {
                out.scaled_anim_time = val;
            } else if key.eq_ignore_ascii_case(LIGHT_CONFIG_KEY_DAY_HOURS) {
                out.day_hours = val;
            }
        }
        out
    }

    /// 装载缺失面（无文本输入＝查表缺节）：两键出参默认 `0`（同缺键语义）。
    pub fn missing() -> Self {
        Self::default()
    }
}

/// 光照域状态（EV4 A 勘误候选：字段归属＝CGameUI 直挂读式——`[CGameUI+0x338/0x33c/
/// 0x354/0x35c/0x398/0x39c/0x19c/0x18c]` 全在 CGameUI 本体上；产品独立建模＝承载等价）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightDomainState {
    pub next_object_id: u32,
    pub day_slot: Option<LightModelSlot>,
    pub night_slot: Option<LightModelSlot>,
    pub sky_slot: Option<LightModelSlot>,
    pub sky_rc_path: Option<String>,
    pub sky_releases: u32,
    /// `[CGameUI+0x398]`＝`config("Misc","ScaledAnimTime")`（ctor 零站＝开局 `0.0`；
    /// 装配站 `FUN_6f35efb0` 值站覆盖；真档 60.0）。
    pub blend_mul_398: f32,
    /// `[CGameUI+0x39c]`＝`config("Misc","DayHours")`（同上；真档 24.0）。
    pub blend_div_39c: f32,
    /// `[CGameUI+0x19c]` 槽宿主对象（EV4 A：ctor 挂接；产品承载＝显式输入）。
    pub colormap_obj_19c: Option<LightColormapObject>,
    /// `[CGameUI+0x18c]` 12B 快照（EV4 B/E：帧宿主每主支帧槽 7 二读直写；init 0.0f）。
    pub snapshot_18c: [f32; 3],
    /// 审计：刷新门（bit2/0x04）置位的槽读分派总次数（含 cbfn 空的仅清门分派）。
    pub slot_refresh_dispatches: u32,
    /// 审计：最近一次刷新分派臂（`Some(4/8)`＝bit1 清/置选 `vt+4`/`vt+8`）。
    pub last_slot_refresh_arm: Option<u32>,
    /// 审计：刷新分派槽号轨迹（环界 256，尾插；帧序断言＝EV4 E ②③ 读序 7→8）。
    pub slot_refresh_log: Vec<usize>,
}
