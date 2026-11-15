//! 观察者→暂停/恢复站分发体——E-0231 事实L（v..ad 轮）解禁消费（写码刀9）。
//!
//! **解禁链**（四问③ 定谳，raw x/ad）：命令泵 case 1/3 shim→fire 尾
//! `FUN_6f30ada0`→`FUN_6f354240`（CGameUI thiscall）→站体 `FUN_6f30d880`/
//! `FUN_6f30d910`→SetGameState(5/4)。刀7 沿留①「fire 不自动驱动站」红线按
//! 此证据解禁。**af..ai 轮身份定谳**：`FUN_6f30ada0` this=env=record[0]=
//! **CNetObserver**（Ghidra 直名），观察者对=其 +4/+0x10 两枚内嵌
//! **CObserver** 子对象（共享 vftable 0x6f95651c）；路由=槽4 `FUN_6f0562e0`
//! →槽5 多态（基类 `FUN_6f056300`）→**`FUN_6f056340` 桶分发**（键控；回调
//! 注册表=record[0]+0x40 桶）——暂停族 handler=桶内注册（注册全集=新沿留
//! 1′）。本模型收集器挂 MemberB=产品面占位（成员=共享基座非「暂停成员」，
//! af..ai 后此选择语义=占位注记）。
//!
//! **o..r 轮构造图谱对合（2026-11-15 取证班十一）**：CNetObserver::vftable
//! =0x6f987010 恰两引用站——ctor `6f3020b0`（**`[+0x30]=0x40` 桶计数**+`+0x34`
//! 桶数组 eh_vector 64 元）+全构造 `6f302160`（零初始化域 0x134..0x300，零
//! Ghidra caller=间接构造）+dtor `6f303ea0`（64 桶逆序释放+**桶行元素=内嵌
//! CallbackObserver**〔RTTI 串 6fb8c2fc 钉定〕+行 vt 槽1 虚调）。
//!
//! **s..t 轮大统一终稿（2026-11-15 取证班十二）**：CNetData ctor
//! `6f3011e0`=观察者对宿主——**2×CNetObserver 内嵌数组**
//! （eh_vector(this+8,**0x304×2**, ctor=6f302160)——6f302160 零直接
//! caller=迭代器调用）。§8「record+0xc/+0x18」与 af..ai「+4/+0x10」
//! **同一对象两读法**：record+0xc=obs0+4、record+0x18=obs0+0x10（+8
//! 数组基+首 observer 的两 CObserver 子对象）；写方=**构造期 eh_vector
//! 初始化**（非运行期安装站）——中间跳沿留全链终闭。
//!
//! ae 轮补证：中间跳=观察者对→CGameUI 槽3 键域分发器（0..0x20 跳表
//! case 3/0xc/5/4 四臂 FUN_6f353180/31b0/3330/353530 调分发体）+六调用站
//! （PauseGame native 0x6f1f1ad0/Save 臂/四臂）——本模型把该跳折叠为
//! 观察者成员→分发体直连（形状级，接口对翻译跳=沿留 1 维持）。
//!
//! 本模块=分发体 `FUN_6f354240` 的**逐分支纯决策转录**（e0231ad raw 全伪码），
//! 零副作用；执行面（journal+站体调用）=`crate::world_entry` 帧尾路由。分支
//! 语义（伪码直读，两处为摘要 §3 未记、本班定谳）：
//!
//! - **发送者 `0xff`=UI 本地支**（LAB_6f3542b4）：不选记录、不观战判定、
//!   **不调站体**——判定 `judgment = (暂停位 ∧ param_3) ? 1 : 0`，只走
//!   CGameUI 域写面（+0x258/+0x260/小地图/媒体族）。ESC 菜单暂停=命令对
//!   （E-0213 面②）不进 GAME_STATE 状态机的引擎侧根据。
//! - **远程发送者支**：`FUN_6f1c3330(sender)` 选记录→门读 `FUN_6f249330()`
//!   （local_170）→`FUN_6f30df40()`（ae 轮定谳=**观察槽发起者字节**
//!   [slot×0x304+0x2dd]；-1=无发起者在档）：暂停支 `发起者==-1 ∧
//!   FUN_6f30e060()!=0`（速率档门 tier≤2）才放行（judgment=1）；恢复支
//!   `发起者!=-1`、再选该发起者槽记录读第二门 `g`，`g!=0 ∧ local_170==0` 拒。
//!   拒绝支=LAB_6f354662（写面全部不发生）。
//! - **写面**：`[CGameUI+0x258]=judgment`（=事实G AsyncIdle 批处理门字段
//!   的写方）；`param_5!=0 → [+0x260]=暂停位`。
//! - **外层门**（站体段与尾段的前置）：`暂停位≠0 ∨ [CGameUI+0x260]==0`。
//! - **站体**（仅 sender≠0xff 分支）：恢复=`FUN_6f30d910()` 无参；暂停=
//!   `FUN_6f30d880(local_170==0)`（站体 count 实参；who=发送者，thiscall
//!   ECX 折叠注记）。站返 0 → 跳 LAB_6f354662（尾段不执行）。
//! - **尾段形状锚**：`[+0x228]!=0 → FUN_6f3b2760(暂停位)`；param_3 支=
//!   媒体停/恢复族+快照+消息发送（E-0213 面② camstate 域，不在此展开）。
//!
//! 分发体调用方实参（观察者成员→本体的 param_3/param_5）未证（沿留 1）——
//! 调用方显式给值；Save 观察者臂 FUN_6f251820 的在档值 `(1,0xff,1,0,0)`
//! 供参照（本刀不接 Save 臂）。

use crate::netcmd::{CommandDispatch, NetCommandObserver};

/// 分发体与链锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 暂停/恢复宿主分发体 `FUN_6f354240`（CGameUI thiscall；本模块主体）。
    pub const FN_DISPATCH_BODY: u32 = 0x6f354240;
    /// 发送者/观战者槽记录选择 `FUN_6f1c3330`（E-0109 记录→命令域同体）。
    pub const FN_SELECT_RECORD: u32 = 0x6f1c3330;
    /// 门读数 `FUN_6f249330`（选记录后；[env+0x2a8] 域）。
    pub const FN_GATE_2A8: u32 = 0x6f249330;
    /// 观战判定 A `FUN_6f30df40`（返回槽字节；-1=无；体未开=沿留 8）。
    pub const FN_SPECTATOR_A: u32 = 0x6f30df40;
    /// 观战判定 B `FUN_6f30e060`（暂停支要求非零；体未开=沿留 8）。
    pub const FN_SPECTATOR_B: u32 = 0x6f30e060;
    /// 小地图暂停标记 `FUN_6f36c240`（暂停/恢复两支共调）。
    pub const FN_MINIMAP_MARK: u32 = 0x6f36c240;
    /// 小地图复位 `FUN_6f362120`+`FUN_6f36d230(0,0,0)`（恢复支）。
    pub const FN_MINIMAP_RESUME_A: u32 = 0x6f362120;
    pub const FN_MINIMAP_RESUME_B: u32 = 0x6f36d230;
    /// 尾体 `FUN_6f3b2760(暂停位)`（[+0x228] 门）。
    pub const FN_TAIL_BODY: u32 = 0x6f3b2760;
    /// CGameUI vtable `0x6f98c3ec`（RTTI COL→TD 定名，v..ad 轮）。
    pub const CGAMEUI_VTABLE: u32 = 0x6f98c3ec;
    /// CGameUI vt 槽3=按键域分发器 `FUN_6f3519c0`（速度对 case 10/0xb 语境）。
    pub const FN_KEY_DISPATCHER: u32 = 0x6f3519c0;
    /// Save 观察者臂 `FUN_6f251820`（0xa0006→存档暂停站+UI 本地回退+计时域
    /// 发射——刀10 消费，见 [`save_arm_plan`]）。
    pub const FN_SAVE_OBSERVER_ARM: u32 = 0x6f251820;
    /// 可存档门 `FUN_6f30e090`（ae 定谳：[slot+0x2e0]==0 ∧ tag∈{POOL,NONE}
    /// ∨ 发起者 [+0x3c]==0；体成分部分在模型域外=读数供给）。
    pub const FN_SAVE_GATE: u32 = 0x6f30e090;
    /// game 单例指针 `DAT_6fbe4238`（worldstart 游戏对象安置锚同体）。
    pub const DAT_GAME_SINGLETON: u32 = 0x6fbe4238;
    /// game+0x1c 惰建 getter `FUN_6f1c3200`（worldstart 同体）。
    pub const FN_GAME_001C_LAZY: u32 = 0x6f1c3200;
    /// Save 臂发射体 `FUN_6f266b00`（ae 定谳：[game+0x3e8]=0+
    /// `FUN_6f266e10(0x80303,0)`=FUN_6f266ae0(0x80300) 同族计时域 GameEvent
    /// 发射对；**实参=cmd+0x18**〔e0231ad 伪码直读〕）。
    pub const FN_SAVE_EMITTER: u32 = 0x6f266b00;
    /// 计时域 GameEvent 发射原语 `FUN_6f266e10`（0x80303=Save 面）。
    pub const FN_GAME_EVENT_EMIT: u32 = 0x6f266e10;
    /// 在局门 `FUN_6f30e9a0`（[env+0x610]==1）。
    pub const FN_IN_GAME_MODE: u32 = 0x6f30e9a0;
    /// 会话门 0x104 面 `FUN_6f2a2070`（在局门==0 支）+尾体 `FUN_6f1cabf0`。
    pub const FN_SESSION_GATE_104: u32 = 0x6f2a2070;
    pub const FN_SESSION_GATE_TAIL: u32 = 0x6f1cabf0;
    /// 发送者簿记对：`FUN_6f30e200`+`FUN_6f30f8a0([cmd+0x10])`。
    pub const FN_SENDER_BOOKKEEP_A: u32 = 0x6f30e200;
    pub const FN_SENDER_BOOKKEEP_B: u32 = 0x6f30f8a0;
    /// Save 臂尾体 `FUN_6f24e510`。
    pub const FN_SAVE_ARM_TAIL: u32 = 0x6f24e510;
}

/// 暂停命令子码（E-0210 命令码表单一源=netcmd；此处=分发体路由过滤面）。
pub const SUBCODE_PAUSE: u8 = 0x01;
/// 恢复命令子码。
pub const SUBCODE_UNPAUSE: u8 = 0x02;
/// Save 命令子码（E-0210 表：CNetCommandSave 0xa0006；与 0x01/0x02 同属
/// WhenIdle 惰门族——泵 admit 面 {0x01,0x02,0x06}）。
pub const SUBCODE_SAVE: u8 = 0x06;
/// 发送者 `0xff`=UI 本地支（不调站——引擎分支转录；=netcmd::SENDER_UNSET
/// 同值异义：分发体按 param_2 语义消费）。
pub const SENDER_LOCAL_UI: u8 = 0xff;

/// 分发体读数（体未开=沿留 8：观战判定族+门读数；经
/// [`crate::tick_runtime::WorldTickHost`] 显式供给，本模块不判读数来源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchReadings {
    /// `FUN_6f249330()`（选**发送者**记录后）→ 伪码 local_170。
    pub gate_2a8_sender: i32,
    /// `FUN_6f249330()`（选**发起者**槽记录后——恢复支第二门）。
    pub gate_2a8_pauser: i32,
    /// `FUN_6f30df40()`（发起者字节；-1=无）。
    pub pauser_02dd: i8,
    /// `FUN_6f30e060()`（暂停支要求非零）。
    pub rate_tier_gate: bool,
    /// `[CGameUI+0x260]` 当前值（外层门恢复侧）。
    pub cgameui_0260: i32,
    /// `[CGameUI+0x3bc]!=0`（小地图对象在场）。
    pub minimap_present: bool,
    /// `[CGameUI+0x228]!=0`（尾体门）。
    pub tail_228: bool,
}

/// 站体调用（仅 sender≠0xff 分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationCall {
    /// `FUN_6f30d880(local_170==0)`（暂停站；who=发送者由执行面承载）。
    Pause {
        /// 站体 count 实参（=门读数 local_170==0）。
        count: bool,
    },
    /// `FUN_6f30d910()`（恢复站）。
    Unpause,
}

/// 小地图写面形状（[+0x3bc] 对象在场时）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimapAction {
    /// 无（对象缺席或外层门未过）。
    None,
    /// 暂停：`FUN_6f36c240`+[对象+0x1c4]=1。
    PauseMark,
    /// 恢复：`FUN_6f362120`+`FUN_6f36c240`+[对象+0x1c0]=0+`FUN_6f36d230(0,0,0)`。
    ResumeReset,
}

/// 分发体决策计划（无副作用；执行=调用方）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchPlan {
    /// 判定支是否放行（false=LAB_6f354662：写面全部不发生）。
    pub proceed: bool,
    /// `[CGameUI+0x258]` 判定写值（proceed=false 时无意义）。
    pub judgment_0258: i32,
    /// `param_5!=0` 时的 `[CGameUI+0x260]` 写值。
    pub write_0260: Option<i32>,
    /// 外层门（站体段+尾段前置）：`暂停 ∨ [0x260]==0`。
    pub outer_gate: bool,
    /// 小地图写面。
    pub minimap: MinimapAction,
    /// 站体调用（None=本地 UI 支/外层门未过）。
    pub station: Option<StationCall>,
    /// 尾体 `FUN_6f3b2760(暂停位)` 调用形状。
    pub tail_body: bool,
}

fn rejected() -> DispatchPlan {
    // LAB_6f354662：判定段内拒绝=零写面（0x258/0x260 均不发生）。
    DispatchPlan {
        proceed: false,
        judgment_0258: 0,
        write_0260: None,
        outer_gate: false,
        minimap: MinimapAction::None,
        station: None,
        tail_body: false,
    }
}

/// 分发体逐分支决策（FUN_6f354240 伪码直译；`apply_ui`=param_3、
/// `write_0260`=param_5——调用方实参未证〔沿留 1〕显式给值）。
pub fn dispatch_plan(
    pause: bool,
    sender: u8,
    apply_ui: bool,
    write_0260: bool,
    r: &DispatchReadings,
) -> DispatchPlan {
    // ── 判定段（uVar4=judgment / local_170）──────────────────────────
    let (judgment, local_170) = if sender == SENDER_LOCAL_UI {
        // LAB_6f3542b4（本地 UI 支）：(暂停位==0 ∨ param_3==0)→0 否则 1。
        if pause && apply_ui {
            (1, 0)
        } else {
            (0, 0)
        }
    } else {
        // 远程支：选发送者记录→门读（local_170）→观战判定。
        let local_170 = r.gate_2a8_sender;
        let pauser = r.pauser_02dd;
        if pause {
            // 暂停：发起者≠-1 ∨ 速率档门关 → 拒。
            if pauser != -1 || !r.rate_tier_gate {
                return rejected();
            }
            (1, local_170)
        } else {
            // 恢复：发起者==-1 → 拒；再选发起者槽记录读第二门。
            if pauser == -1 {
                return rejected();
            }
            let g = r.gate_2a8_pauser;
            if g != 0 && local_170 == 0 {
                return rejected();
            }
            (0, local_170)
        }
    };
    let mut plan = DispatchPlan {
        proceed: true,
        judgment_0258: judgment,
        write_0260: if write_0260 {
            Some(i32::from(pause))
        } else {
            None
        },
        outer_gate: pause || r.cgameui_0260 == 0,
        minimap: MinimapAction::None,
        station: None,
        tail_body: false,
    };
    // ── 写面+站体段（外层门内）──────────────────────────────────────
    if plan.outer_gate {
        plan.minimap = if r.minimap_present {
            if pause {
                MinimapAction::PauseMark
            } else {
                MinimapAction::ResumeReset
            }
        } else {
            MinimapAction::None
        };
        plan.station = if sender != SENDER_LOCAL_UI {
            Some(if pause {
                StationCall::Pause {
                    count: local_170 == 0,
                }
            } else {
                StationCall::Unpause
            })
        } else {
            None
        };
        plan.tail_body = r.tail_228;
    }
    plan
}

// ===== Save 观察者臂（FUN_6f251820，E-0231 事实L+e0231ad raw 全伪码） =====

/// Save 臂读数（体成分在模型域外的经 WorldTickHost 显式供给；公式在档的
/// 见 [`va::FN_SAVE_GATE`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveArmReadings {
    /// `FUN_6f30e090()` 可存档门（默认 false=臂不动作）。
    pub save_gate: bool,
    /// `DAT_6fbe4238!=0` game 单例在（=worldstart 安置锚）。
    pub game_present: bool,
    /// `FUN_6f1c3200()!=0` game+0x1c 惰建在。
    pub game_001c_present: bool,
    /// `FUN_6f30e9a0()` 在局门（[env+0x610]==1；==0 → 0x104 面走）。
    pub in_game_mode: bool,
    /// `FUN_6f1c3330(sender)!=0` 发送者槽记录选择成功。
    pub sender_record_ok: bool,
    /// `FUN_6f249330()` 门读（==0 → 簿记对走）。
    pub gate_2a8_sender: i32,
}

/// Save 臂决策计划（无副作用；`save_pause_ret`=存档暂停站返回值
/// 〔was_paused 1/0，不可暂停亦 0——站拒绝与首暂停同返 0，回退门按
/// 伪码直译不细分〕，`cgameui_present`=FUN_6f34f3a0 门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveArmPlan {
    /// 可存档门放行（false=臂整体不动作）。
    pub proceed: bool,
    /// 站返 0 ∧ CGameUI 在场 → 分发体 (1,0xff,1,0,0) UI 本地暂停回退
    /// （0xff 分支：judgment=1、**不调站**——只走 CGameUI 域写面形状）。
    pub fallback_ui_pause: bool,
    /// game ∧ game+0x1c → 发射体 `FUN_6f266b00(cmd+0x18)`（[game+0x3e8]=0
    /// +GameEvent 0x80303——消费方未建模=形状锚）。
    pub timer_emission: bool,
    /// 在局门==0 → `FUN_6f2a2070(0x104)`+`FUN_6f1cabf0` 形状。
    pub session_gate_104: bool,
    /// 选记录成功 ∧ 门==0 → `FUN_6f30e200`+`FUN_6f30f8a0([cmd+0x10])` 形状。
    pub sender_bookkeeping: bool,
    /// game 在 → 尾体 `FUN_6f24e510` 形状。
    pub tail: bool,
}

/// Save 臂逐段决策（FUN_6f251820 伪码直译）。
pub fn save_arm_plan(
    r: &SaveArmReadings,
    save_pause_ret: i32,
    cgameui_present: bool,
) -> SaveArmPlan {
    if !r.save_gate {
        return SaveArmPlan {
            proceed: false,
            fallback_ui_pause: false,
            timer_emission: false,
            session_gate_104: false,
            sender_bookkeeping: false,
            tail: false,
        };
    }
    SaveArmPlan {
        proceed: true,
        fallback_ui_pause: save_pause_ret == 0 && cgameui_present,
        timer_emission: r.game_present && r.game_001c_present,
        session_gate_104: !r.in_game_mode,
        sender_bookkeeping: r.sender_record_ok && r.gate_2a8_sender == 0,
        tail: r.game_present,
    }
}

/// 观察者成员收集器（挂 [`crate::netcmd`] 泵观察者对=FUN_6f30ada0 产品面
/// 同步 fire）：泵步内只收集暂停族命令，站体施加=world_entry 帧尾路由
/// （借用约束的一帧内偏移注记，见 world_entry 模块头）。
///
/// handled 位恒 false（`FUN_6f30ada0` 返回成员「或」——本成员不拦截；
/// 成员位形未证=沿留 1，产品面选 MemberB〔this+0x10〕注记）。
#[derive(Debug, Default)]
pub struct PauseFamilyPending {
    /// （子码, 发送者）序列（fire 序）。
    pub commands: Vec<(u8, u8)>,
}

impl NetCommandObserver for PauseFamilyPending {
    fn on_net_command(&mut self, cmd: &CommandDispatch) -> bool {
        // 惰门族 {0x01,0x02,0x06}（E-0210 WhenIdle——Save 臂刀10 并入）。
        if matches!(cmd.subcode, SUBCODE_PAUSE | SUBCODE_UNPAUSE | SUBCODE_SAVE) {
            self.commands.push((cmd.subcode, cmd.sender));
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readings() -> DispatchReadings {
        DispatchReadings {
            gate_2a8_sender: 0,
            gate_2a8_pauser: 0,
            pauser_02dd: -1,
            rate_tier_gate: true,
            cgameui_0260: 0,
            minimap_present: true,
            tail_228: false,
        }
    }

    /// 本地 UI 支（0xff）：不调站；judgment=暂停∧param_3。
    #[test]
    fn local_ui_never_calls_station() {
        let r = readings();
        let p = dispatch_plan(true, SENDER_LOCAL_UI, true, false, &r);
        assert!(p.proceed);
        assert_eq!(p.judgment_0258, 1);
        assert_eq!(p.station, None, "0xff=UI 本地支不进状态机");
        assert_eq!(p.minimap, MinimapAction::PauseMark);
        let p = dispatch_plan(true, SENDER_LOCAL_UI, false, false, &r);
        assert_eq!(p.judgment_0258, 0, "param_3==0 → 判定 0（伪码直译）");
        assert_eq!(p.station, None);
        let p = dispatch_plan(false, SENDER_LOCAL_UI, true, false, &r);
        assert_eq!(p.judgment_0258, 0);
        assert_eq!(p.minimap, MinimapAction::ResumeReset);
    }

    /// 远程暂停支：specA!=-1 或 specB==0 → 拒（写面不发生）；放行=站
    /// Pause{count=local_170==0}。
    #[test]
    fn remote_pause_gates_and_station_arg() {
        let mut r = readings();
        r.pauser_02dd = 3;
        let p = dispatch_plan(true, 0, false, false, &r);
        assert!(!p.proceed, "发起者≠-1 拒");
        r = readings();
        r.rate_tier_gate = false;
        let p = dispatch_plan(true, 0, false, false, &r);
        assert!(!p.proceed, "速率档门关拒");
        r = readings();
        let p = dispatch_plan(true, 2, false, false, &r);
        assert!(p.proceed);
        assert_eq!(p.judgment_0258, 1);
        assert_eq!(p.station, Some(StationCall::Pause { count: true }));
        r.gate_2a8_sender = 5;
        let p = dispatch_plan(true, 2, false, false, &r);
        assert_eq!(p.station, Some(StationCall::Pause { count: false }));
    }

    /// 远程恢复支：发起者==-1 拒；第二门 g!=0∧local_170==0 拒；放行=站 Unpause。
    #[test]
    fn remote_unpause_gates() {
        let mut r = readings();
        r.pauser_02dd = -1;
        assert!(!dispatch_plan(false, 0, false, false, &r).proceed);
        r = readings();
        r.pauser_02dd = 4;
        r.gate_2a8_pauser = 1;
        r.gate_2a8_sender = 0;
        assert!(
            !dispatch_plan(false, 0, false, false, &r).proceed,
            "g!=0∧170==0 拒"
        );
        r.gate_2a8_sender = 2;
        let p = dispatch_plan(false, 0, false, false, &r);
        assert!(p.proceed, "g!=0∧170!=0 放行");
        assert_eq!(p.station, Some(StationCall::Unpause));
        assert_eq!(p.judgment_0258, 0);
    }

    /// 外层门：暂停恒入；恢复仅 [0x260]==0 入；小地图缺席=无动作。
    #[test]
    fn outer_gate_and_minimap_absent() {
        let mut r = readings();
        r.cgameui_0260 = 1;
        r.minimap_present = false;
        let p = dispatch_plan(true, 0, false, false, &r);
        assert!(p.outer_gate && p.station.is_some());
        assert_eq!(p.minimap, MinimapAction::None, "对象缺席");
        r.pauser_02dd = 1;
        let p = dispatch_plan(false, 0, false, false, &r);
        assert!(!p.outer_gate, "恢复且已恢复态 → 站体段不入");
        assert_eq!(p.station, None);
        assert_eq!(p.minimap, MinimapAction::None);
    }

    /// Save 臂真值表（FUN_6f251820 伪码直译）：门关全灭；站返 0∧CGameUI→
    /// UI 回退；game/001c/在局门/簿记门逐段。
    #[test]
    fn save_arm_plan_truth_table() {
        let r = SaveArmReadings {
            save_gate: false,
            game_present: true,
            game_001c_present: true,
            in_game_mode: true,
            sender_record_ok: true,
            gate_2a8_sender: 0,
        };
        let p = save_arm_plan(&r, 0, true);
        assert!(
            !p.proceed && !p.fallback_ui_pause && !p.tail,
            "可存档门关=臂不动作"
        );

        let r = SaveArmReadings {
            save_gate: true,
            game_present: true,
            game_001c_present: true,
            in_game_mode: true,
            sender_record_ok: true,
            gate_2a8_sender: 0,
        };
        // 站返 0（首暂停 was_paused=0）∧ CGameUI 在场 → UI 本地回退。
        let p = save_arm_plan(&r, 0, true);
        assert!(p.proceed);
        assert!(
            p.fallback_ui_pause,
            "ret==0 ∧ CGameUI → (1,0xff,1,0,0) 回退"
        );
        assert!(p.timer_emission && p.tail);
        assert!(!p.session_gate_104, "在局门==1 → 0x104 面不走");
        assert!(p.sender_bookkeeping);
        // 站返 1（原已暂停）→ 无回退。
        let p = save_arm_plan(&r, 1, true);
        assert!(!p.fallback_ui_pause);
        // CGameUI 缺席 → 无回退。
        let p = save_arm_plan(&r, 0, false);
        assert!(!p.fallback_ui_pause);

        // game 缺席/001c 缺席：发射对灭、尾体随 game。
        let mut r2 = r;
        r2.game_001c_present = false;
        let p = save_arm_plan(&r2, 1, false);
        assert!(!p.timer_emission && p.tail);
        r2.game_present = false;
        let p = save_arm_plan(&r2, 1, false);
        assert!(!p.timer_emission && !p.tail);

        // 在局门==0 → 0x104 面；簿记门两成分。
        let mut r3 = r;
        r3.in_game_mode = false;
        let p = save_arm_plan(&r3, 1, false);
        assert!(p.session_gate_104);
        r3.gate_2a8_sender = 3;
        let p = save_arm_plan(&r3, 1, false);
        assert!(!p.sender_bookkeeping, "门!=0 → 簿记不走");
        r3.sender_record_ok = false;
        r3.gate_2a8_sender = 0;
        let p = save_arm_plan(&r3, 1, false);
        assert!(!p.sender_bookkeeping, "选记录失败 → 簿记不走");
    }

    /// 收集器并 0x06（惰门族 {0x01,0x02,0x06}）。
    #[test]
    fn collector_takes_idle_gate_family() {
        let mut c = PauseFamilyPending::default();
        for (sub, sender) in [(0x01u8, 0u8), (0x02, 1), (0x06, 2), (0x07, 3), (0x68, 4)] {
            let _ = NetCommandObserver::on_net_command(
                &mut c,
                &CommandDispatch {
                    subcode: sub,
                    name: "",
                    code: 0,
                    sender,
                    values: Vec::new(),
                },
            );
        }
        assert_eq!(c.commands, vec![(0x01, 0), (0x02, 1), (0x06, 2)]);
    }

    /// param_5 写面与尾体门。
    #[test]
    fn write_0260_and_tail() {
        let mut r = readings();
        r.tail_228 = true;
        let p = dispatch_plan(true, 0, false, true, &r);
        assert_eq!(p.write_0260, Some(1));
        assert!(p.tail_body);
        r.pauser_02dd = 0; // 恢复支要求 发起者≠-1
        let p = dispatch_plan(false, 0, false, true, &r);
        assert_eq!(p.write_0260, Some(0));
    }
}
