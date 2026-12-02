//! CGlueMgr 运行期屏幕管理器（`glue::screenmgr`，P1 线一刀③）。
//!
//! 证据：E-0090 静态五面（[`builders::BUILDERS`] 24 构建器薄壳全表/
//! [`vtables`] 主/次表 RTTI/[`overrides`]/[`setscreen`] 20 调用点与约定/
//! [`gluemgr`] 57 槽）+ E-0008（SetScreen 状态机：旧屏卸载→新屏构建→当前屏
//! 全局写；NO_SCREEN 哨兵）+ E-0059 事实③（工厂链：就绪门 FUN_6f06aef0
//! `+0x48&2` → 工厂体 FUN_6f090750（`this+0x100` 构建器指针，空则
//! FUN_6f0516f0+FUN_6f090e30 惰性解析）→ 构建器（Ordinal_401 分配+构造包装）
//! → 槽55 初始化 → 失败槽54 卸载）+ E-0121（延迟切屏 write/read 闭环：
//! MainMenu `+0x250`（写=FUN_6f2e4470(N)：守卫 `+0x5d0==0`+注销×4+音频浮点
//! fire；读=case 0x19 `!=1→SetScreen([edi+0x250])`、`==1` Loading 跳过由载入
//! 流自管、`==0xf` Battle.net Gateways 对话框链）/ Options `+0x180`（OK 流写
//! 2；读=case 0x16 `SUSPEND|=1+SetScreen([esi+0x180])`））+ E-0063（SUSPEND
//! 旗标 0x6fb662e8、ECX=屏枚举非 this、EDX 辅助参恒 0 观测=未决②）+
//! E-0016/E-0166（槽55 装载消费 [`crate::fdf::slot55`] 三屏对表）+
//! E-0108/E-0030（GLUE* 类型经派生表兜底落控件族——工厂路由）。
//!
//! 首批四屏构建器：Title(0 纯代码屏)/MainMenuFrame(2)/OptionsMenu(3)/
//! SinglePlayerMenu(4)——MainMenu 槽55 九按钮接线用 E-0166 对表；余 20 屏
//! 显式 [`BuildError::UnimplementedScreen`]（登记沿留，不静默）。
//! **扩屏追加段**（2026-11-13 P1 续班线三，文末）：支持面按已产品化 case 语义
//! 表族扩至 13 屏（E-0123 四屏/E-0125 两屏/E-0126 三屏——[`EXTENDED_BATCH`]）；
//! **装载屏补口**（2026-11-13 P2 纵向一刀·窗 1）：`1=Loading` 此前两清单皆漏，
//! 按 E-0102 屏表 `[1]`（零按钮、零 case）+ E-0193 进度链补入 [`LOADING_BATCH`]；
//! **BN 主屏扩入**（2026-11-14 Glue 扩屏班刀1）：`15=BattleNetMainFrame` 六面
//! 证据闭合（E-0118 26 case 全表+注册对/E-0124 FDF 在档/E-0063 退场路
//! SetScreen 调用点行/E-0008 构建器+音频槽/E-0013/E-0166 未对表注记）补入
//! [`BNET_MAIN_BATCH`]，支持域 **15 屏**；
//! SetScreen 过渡接 [`crate::audio::AudioDirector`]（audio.rs 本体零改动）；
//! 余 9 屏仍显式 UnimplementedScreen（[`UNSUPPORTED_SCREENS`]，与支持域互补
//! 闭合于 [`ALL_SCREENS`]——三表算术由 `tests/screenmgr_closure_e0008.rs` 钉死）。
//! **屏根名建入段**（2026-11-13 P1 续三班线B）：[`GlueMgr::build_screen`] 建屏
//! 时把屏根帧名建入名字注册表（E-0166⑤ 建入端 FUN_6f09fee0 已证锚语义；
//! 此前缺位=bin 装配面补登记承载，库内建入后 bin 重复建入幂等无害）；
//! DirectSwitch 音频序盘点沿留注记见文末追加段头。
//!
//! **未证处不实现**：EDX 辅助参语义（恒 0 观测，未决②）；运行期 GL 呈现
//! （归线二）；24 屏全量构建器；`this+0x100` 构建器装载路径细节（E-0059
//! 未决⑥——模型以槽位字段承载）；OptionsMenu 槽55 字段偏移（E-0166 未对表
//! ——名绑定沿留）；音频实际发声（音频窗消费面，本面只记调用形状）。

use crate::fdf::cframe::{DefNode, FrameArena, FrameId};
use crate::fdf::slot55::{self, FieldDomain};
use crate::glue::{builders, cases, controls, vtables};

// ─────────────────────────
// 活档锚常量
// ─────────────────────────

/// 工厂链/SetScreen 运行期锚（E-0059③/E-0063/E-0008/E-0121）。
// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::glue::screenmgr::* 经 re-export 路径零变） =====
pub mod route;
pub mod screens;

pub use route::*;
pub use screens::*;

pub mod targets;

/// 构建器首批四屏（主菜单链面；扩屏段后本常量仅作首批档标记——支持门见
/// 追加段 [`SUPPORTED_SCREENS`]）。
pub const FIRST_BATCH: [u8; 4] = [0, 2, 3, 4];

// ─────────────────────────
// 屏对象
// ─────────────────────────

/// 一屏运行期对象（CScreenFrame 族）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenObject {
    pub index: u8,
    /// RTTI 定名类名（vtables 表）。
    pub class: &'static str,
    /// 主 vtable（屏类自有表；次表取 embedded disp 0xb4 行）。
    pub vtable_main: u32,
    pub vtable_sub: u32,
    /// 构建器薄壳分配大小（BUILDERS.object_size）。
    pub object_size: u32,
    /// 屏帧（arena 根；FDF 子帧挂其下）。
    pub frame: FrameId,
    /// 卸载位（SetScreen 离场 = slot54 vt+0xd8(1)）。
    pub unloaded: bool,
    /// 延迟切屏字段值（偏移→值；MainMenu +0x250 / Options +0x180）。
    pub delayed: Vec<(u32, u32)>,
    /// 延迟写守卫位（+0x5d0==0 门；true=门开可写）。
    pub delayed_guard_clear: bool,
    /// 槽55 字段域（对表屏：MainMenu/SinglePlayer/ScoreScreen 三屏 E-0166 表）。
    pub field_domain: FieldDomain,
    /// 未对表屏名绑定（OptionsMenu 等：名→帧；字段偏移未证沿留）。
    pub name_bindings: Vec<(String, FrameId)>,
    /// 对话框栈深度（`this+0x4c4`——FUN_6f2b3110 push `++`/MM case0x1a pop
    /// `--` 对偶；E-0271①。通用对话框栈——MM case3 LAN/BN init/延迟写前置/
    /// Realm 模式五 caller 站共用）。
    pub dialog_depth: u32,
    /// 工厂创建的控件族子帧（GLUE* 派生表路由；（帧，契约类名））。
    pub controls: Vec<(FrameId, &'static str)>,
}

impl ScreenObject {
    /// 延迟切屏字段读（case0x19/case0x16 消费形）。
    pub fn delayed_value(&self, field: u32) -> Option<u32> {
        self.delayed
            .iter()
            .find(|(off, _)| off == &field)
            .map(|&(_, v)| v)
    }

    /// 延迟切屏字段写（FUN_6f2e4470 / OK 流 FUN_6f29b6b0(2) 形）。
    pub fn write_delayed(&mut self, field: u32, value: u32) {
        if let Some(slot) = self.delayed.iter_mut().find(|(off, _)| off == &field) {
            slot.1 = value;
        } else {
            self.delayed.push((field, value));
        }
    }
}

// ─────────────────────────
// 屏幕事件（断言面）
// ─────────────────────────

/// 屏幕管理器运行期事件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenEvent {
    /// 就绪门检查（FUN_6f06aef0 输入位）。
    ReadyGate { ready: bool },
    /// 构建器槽空 → 惰性解析（FUN_6f0516f0+FUN_6f090e30）。
    LazyBuilderResolved,
    /// 屏构建完成（构建器→构造→FDF 装载→槽55 初始化）。
    ScreenBuilt {
        index: u8,
        class: &'static str,
        object_size: u32,
        controls: usize,
        slot55_bound: usize,
    },
    /// 控件族子帧创建（GLUE* 派生表兜底路由）。
    ControlSpawned {
        screen: u8,
        frame: u32,
        contract_class: &'static str,
    },
    /// 槽55 装载效果转发（字段挂接/事件对/未命中——[`slot55::BindEvent`] 载体）。
    Slot55Bind {
        screen: u8,
        event: slot55::BindEvent,
    },
    /// 旧屏卸载（slot54 vt+0xd8(1)）。
    ScreenUnloaded { index: u8 },
    /// 当前屏写（全局 DAT_6fbba11c 同工位）。
    CurrentScreenSet { index: u8 },
    /// 当前屏清（NO_SCREEN/构造初值态）。
    CurrentScreenCleared,
    /// 延迟切屏写（FUN_6f2e4470(N) 形：守卫+注销×4+音频 fire 0x17+写字段）。
    DelayedWrite {
        screen: u8,
        field: u32,
        value: u32,
        guard_clear: bool,
    },
    /// 延迟写前置序（FUN_6f2e4470 内序执行形状：守卫门开 → 注销
    /// FUN_6f30fa20(0)×4 → 音频浮点 fire 0x17 → 写字段——E-0121②；
    /// 守卫位在 [`ScreenEvent::DelayedWrite::guard_clear`] 承载，
    /// 本事件只落注销+fire 两步）。
    DelayedPreamble {
        screen: u8,
        unregisters: u32,
        audio_fire_event: u32,
    },
    /// 延迟切屏读消费（case0x19/case0x16 形）。
    DelayedConsumed { screen: u8, value: u32 },
    /// 延迟值==1 → Loading 跳过（载入流自管；E-0121 事实②）。
    DelayedLoadingSkip { screen: u8 },
    /// 延迟值==0xf → Battle.net Gateways 对话框链（沿留：链体不实现）。
    DelayedBnetGateways { screen: u8 },
    /// SUSPEND 旗标置位（`or [0x6fb662e8],1`）。
    SuspendSet,
    /// 全局切屏请求写（DAT_6fb69028；MainMenu case0x16=2）。
    GlobalRequestWritten { value: u32 },
    /// 扩屏段事件（追加段；E-0123/E-0125/E-0126 case 语义屏族——见文末
    /// 「扩屏追加段」与 [`ExtEvent`]）。
    Ext(ExtEvent),
}

/// 构建失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    /// 就绪门未开（+0x48&2==0）。
    NotReady,
    /// 屏不在支持域（[`SUPPORTED_SCREENS`]；24 屏里未扩的 10 屏登记沿留）。
    UnimplementedScreen(u8),
    /// 需要定义树而未提供（FDF 通道屏）。
    FdfRequired(u8),
    /// 字段驱动的 SetScreen 消费点读到**从未写入**的字段（构造初值未证——
    /// SP case 0x1a `SetScreen([esi+0x2c0])` 模式字段先写后读闭环的未写
    /// 分支，结构化承载不猜初值；MainMenu/Options 消费面沿旧约定报
    /// [`BuildError::UnimplementedScreen`] 不动）。
    FieldUnset { screen: u8, field: u32 },
}

/// 一次弹窗请求的运行期载体（失败/确认面；取串站点表
/// [`crate::glue::popupface::FETCH_SITES`] 的执行面——E-0246 消费改写）。
///
/// `buffer_size` **只登记不解释**：`Some(v)` = 站点在档 PUSH imm 缓冲容量
/// （旧「窗型」列勘正——FUN_6f090b00=按名取串原语），`None` = 该站 size
/// 跨分支前置提升未录。`display` = 站点显示链关联（E-0246 事实④）：
/// `DialogChain` 站点才接弹窗 UI（`dialog::face` 运行面——GlueMgr 宿主
/// 方法 `show_war3_dialog`/`close_war3_dialog`）；多数站点=纯文案取值。
/// UI 执行面沿留未决= [`crate::glue::popupface::DISPLAY_UI_RESIDUALS`]
/// 结构化声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupRequest {
    pub screen: u8,
    /// case 号；`None`=非 case 通道（Options 槽11 渲染覆写/Loading 槽55 体）。
    pub case: Option<u32>,
    pub buffer_size: Option<u32>,
    /// 显示链关联（E-0246 事实④：是否真弹窗）。
    pub display: crate::glue::popupface::DisplayLink,
}

// ─────────────────────────
// 序列接续门（E-0306 事实⑯㉒：`CGlueMgr` `+0x19c/+0x1a0/+0x1a4`）
// ─────────────────────────

/// `CGlueMgr` 无屏哨兵枚举号（`0x11`；`FUN_6f2a78c0`/`FUN_6f2e6520`/`FUN_6f2ee6b0`）。
pub const NO_SCREEN_SENTINEL: u8 = 0x11;

/// `CGlueMgr` 动画接续门状态（E-0306 事实⑯㉒：`+0x19c` 接续屏对象、`+0x1a0` 屏号、`+0x1a4` 附加 tag）。
///
/// - 登记：`FUN_6f2e9660` 写 `cont_obj = current_screen_obj`、`screen_id = current`、`tag`；
/// - 门判：`FUN_6f2aebe0` 判 `cont_obj != None && cont_obj == current_screen_obj && screen_id != 0x11 && Some(screen_id) == current`：
///   - 通过：清 `cont_obj = None`、`tag = 0`（`screen_id` 触发支不写，事实⑯），返回 `Some((screen_id, tag))`；
///   - 否：不触发，三字段清为 `{None, 0x11, 0}`；
/// - 复位：`CGlueMgr::ctor`（`6f2a78c0`）、`SetScreen`（`6f2e6520`）、退胶合清屏（`6f2ee6b0`）立即清为 `{None, 0x11, 0}`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceContinuation {
    /// `+0x19c`：登记接续时的活动屏对象代号（与 `GlueMgr::current_screen_obj` 对标）。
    pub cont_obj: Option<u64>,
    /// `+0x1a0`：登记接续时的活动屏号（空＝`0x11`）。
    pub screen_id: u8,
    /// `+0x1a4`：播完后向屏槽 3 投递的 `case == tag`。
    pub tag: u32,
}

impl Default for SequenceContinuation {
    fn default() -> Self {
        Self {
            cont_obj: None,
            screen_id: NO_SCREEN_SENTINEL,
            tag: 0,
        }
    }
}

impl SequenceContinuation {
    /// 复位为 `{0, 0x11, 0}`（`CGlueMgr::ctor`/`SetScreen`/`FUN_6f2ee6b0` 同式）。
    pub fn reset(&mut self) {
        self.cont_obj = None;
        self.screen_id = NO_SCREEN_SENTINEL;
        self.tag = 0;
    }
}

// ─────────────────────────
// GlueMgr 单例模型
// ─────────────────────────

/// CGlueMgr 运行期单例模型（单例身份=工程实例；原版访问器 FUN_6f2c0920）。
#[derive(Debug, Default)]
pub struct GlueMgr {
    /// 就绪位（全局对象 +0x48 & 2；[`targets::READY_BIT`]）。
    pub ready: bool,
    /// 构建器槽（this+0x100；None=空 → 惰性解析）。
    pub builder_slot: Option<u8>,
    /// 当前屏（None=NO_SCREEN 0x11 态；原版 `+0x180`）。
    pub current: Option<u8>,
    /// 当前活动屏对象身份代号（原版 `+0x184`；`SetScreen` 每次建新屏分配单调新值，
    /// 卸旧与退胶合清屏置 `None`——保证切走再回同屏号时旧接续回调无法误通过，E-0306 事实㉒）。
    pub current_screen_obj: Option<u64>,
    /// 下一个分配的屏对象身份代号。
    next_screen_obj: u64,
    /// 序列动画接续门三字段（原版 `+0x19c/+0x1a0/+0x1a4`，E-0306 事实⑯㉒）。
    pub seq_continuation: SequenceContinuation,
    /// SUSPEND 旗标位0。
    pub suspend: bool,
    /// 全局切屏请求（DAT_6fb69028）。
    pub global_request: Option<u32>,
    /// 离场旗标字（`_DAT_6fb662e8` 位面镜像；扩屏段新增——轻退场 `|=1`/
    /// 全清 `|=0xffff`，位0 置位时 [`GlueMgr::suspend`] 同步置 true）。
    pub leave_flag: u32,
    pub screens: [Option<ScreenObject>; 24],
    pub arena: FrameArena,
    /// SS↔TeamColor 面板域（全局 `DAT_6fbe61ec` 同工位；E-0194②——case0xe
    /// 关闭链执行面 [`GlueMgr::route_ss_team_color`] 的状态承载）。
    pub teamcolor: crate::glue::teamcolor::TeamColorPanel,
    /// DialogWar3 弹窗单例宿主域（`DAT_6fbe535c` 同工位；E-0246 事实②×
    /// `dialog::face` 接线——懒建/屏恢复位 [0x5f]/回投门）。
    pub war3_dialog: Option<crate::dialog::face::DialogWar3Face>,
    /// 弹窗 callback 屏（[0x5e] 换装面模型：**显示期钉定**——E-0272 刀二
    /// 销案「callback（=屏对象）vt+0xc=屏槽3 直达」；关闭回投投给该屏，
    /// 非「关闭时当前屏」）。
    pub dialog_callback: Option<u8>,
    /// 屏恢复位（[0x5f]：显示期当前屏被隐藏的记录——关闭时恢复）。
    pub dialog_screen_hidden: bool,
    /// 自定义战役路径缓冲（`DAT_6fbe5388`，cap `0x104`；E-0329②）。
    pub custom_campaign_path: Option<String>,
    /// 自定义战役模式哨兵槽（`[0x6fb69018]`；非空路径置 `-3` / `0xFFFFFFFD`，NULL 不改；E-0329②）。
    pub custom_campaign_sentinel: Option<u32>,
    pub log: Vec<ScreenEvent>,
}

impl GlueMgr {
    pub fn new() -> Self {
        Self::default()
    }

    /// `FUN_6f2e5d40(w3n_path)`：写入 `DAT_6fbe5388`（上限 `0x104-1`）并置 `[0x6fb69018] = -3`；
    /// `path` 为 `None`（NULL）时按原版语义直接早退，保持 `[0x6fb69018]` 原值不变（E-0329② Q2-E1/E2）。
    pub fn set_custom_campaign_path(&mut self, path: Option<&str>) {
        let Some(p) = path else {
            return;
        };
        let max_len = 0x104 - 1;
        let clipped: String = if p.len() > max_len {
            p.chars()
                .scan(0usize, |acc, c| {
                    *acc += c.len_utf8();
                    (*acc <= max_len).then_some(c)
                })
                .collect()
        } else {
            p.to_string()
        };
        self.custom_campaign_path = Some(clipped);
        self.custom_campaign_sentinel = Some(crate::glue::campaign::CUSTOM_CAMPAIGN_SENTINEL);
    }

    /// 清空自定义战役路径缓冲（回到官方战役或离开自定义战役模式时使用）。
    pub fn clear_custom_campaign_path(&mut self) {
        self.custom_campaign_path = None;
    }

    /// 就绪门开启（外部初始化链写入；门体 FUN_6f06aef0 只读判定）。
    pub fn set_ready(&mut self) {
        self.ready = true;
        self.log.push(ScreenEvent::ReadyGate { ready: true });
    }

    fn screen_mut(&mut self, index: u8) -> Option<&mut ScreenObject> {
        self.screens
            .get_mut(index as usize)
            .and_then(|s| s.as_mut())
    }

    /// 屏对象只读访问（运行期消费面）。
    pub fn screen(&self, index: u8) -> Option<&ScreenObject> {
        self.screens.get(index as usize).and_then(|s| s.as_ref())
    }

    /// 屏构建器（工厂链：就绪门→工厂体→构建器→FDF 装载→槽55 初始化；
    /// 失败槽54 卸载以 Err + 显式事件承载，不落半屏）。
    pub fn build_screen(&mut self, index: u8, defs: Option<&DefNode>) -> Result<u32, BuildError> {
        self.log.push(ScreenEvent::ReadyGate { ready: self.ready });
        if !self.ready {
            return Err(BuildError::NotReady);
        }
        let Some(info) = builders::builder(index as usize) else {
            return Err(BuildError::UnimplementedScreen(index));
        };
        // 支持门（扩屏段收缩：首批四屏 + E-0123/E-0125/E-0126 case 语义屏族，
        // 见文末追加段 [`SUPPORTED_SCREENS`]；其余屏仍显式拒绝不静默）。
        if !SUPPORTED_SCREENS.contains(&index) {
            return Err(BuildError::UnimplementedScreen(index));
        }
        if self.builder_slot.is_none() {
            // 工厂体 FUN_6f090750：槽空 → FUN_6f0516f0+FUN_6f090e30 惰性解析
            //（装载路径细节=E-0059 未决⑥，模型以槽位写入承载）。
            self.builder_slot = Some(index);
            self.log.push(ScreenEvent::LazyBuilderResolved);
        }
        // Title 纯代码屏：无 FDF 装载、无槽55 覆写（E-0059/E-0102 事实⑦）；
        // 其余首批屏为 FDF 通道屏。
        let needs_fdf = index != 0;
        if needs_fdf && defs.is_none() {
            return Err(BuildError::FdfRequired(index));
        }
        let sv = vtables::screen_vtable(index as usize)
            .expect("BUILDERS 与 SCREEN_VTABLES 24/24 跨表一致（E-0090①）");
        let vtable_sub = vtables::embedded_for(index)
            .find(|e| e.disp == vtables::DISP_MULTIBASE)
            .map(|e| e.vtable_va)
            .unwrap_or(0);
        // 构造包装：CScreenFrame 族帧（controls 契约 CScreenFrame ctor 同址锚）。
        let frame =
            self.arena
                .frame_new(None, 0, 0, sv.vtable_va, vtable_sub, Some(info.frame_def));
        self.arena.body_mut(frame).flags_10 = 0;
        // 屏根名建入（2026-11-13 P1 续三班线B：屏根名登记缺位修复——视觉班
        // 线D 消费面发现项收口）。E-0166⑤ 建入端 FUN_6f09fee0 已证锚语义：
        // 登记后纯查 FUN_6f09ef40 形可命中（[`FrameArena::find_child`]），
        // FDF SetPoint 锚定屏根名的布局求值（render LayoutSolver
        // `rect_of_name`→find_child）解得出——此前缺位则该族帧求值哨兵落穿
        // =空 quads。建入顺序对齐既有 FDF 装载链形状（cframe::build_from_defs
        // ：根名先建入、子树后挂，同名覆盖=node 原地复用等义承载）。bin 装配
        // 面既有同名补登记步（menu_preview.rs 装配序）在库内已建入后重复建入
        // 幂等无害：同名覆盖=同帧映射不变，仅 arena 日志多一条 NameRegistered
        // （登记面如实）。
        self.arena.register_child_name(info.frame_def, frame);
        let mut screen = ScreenObject {
            index,
            class: sv.class,
            vtable_main: sv.vtable_va,
            vtable_sub,
            object_size: info.object_size,
            frame,
            unloaded: false,
            delayed: Vec::new(),
            delayed_guard_clear: true, // +0x5d0==0 守卫开（构造清零态）
            field_domain: FieldDomain::new(),
            name_bindings: Vec::new(),
            dialog_depth: 0,
            controls: Vec::new(),
        };
        let mut slot55_bound = 0usize;
        if let Some(defs) = defs {
            // FDF 装载：子帧挂屏根（定义树侧挂 + 运行时 SetParent 双工位）。
            let top = self.arena.attach_defs(frame, defs);
            // 全子树收集（GLUE 按钮在 depth3-4 的 Backdrop 之下——E-0166 语料树）。
            let mut all: Vec<FrameId> = top.clone();
            let mut queue = std::collections::VecDeque::from(top);
            while let Some(id) = queue.pop_front() {
                for c in self.arena.children(id) {
                    all.push(c);
                    queue.push_back(c);
                }
            }
            // GLUE* 控件族路由（派生表兜底，E-0030/E-0053⑥/E-0108⑤）+ 名绑定。
            for id in &all {
                let kind = self.arena.body(*id).fdf_kind.clone().unwrap_or_default();
                if let Some(row) = controls::DERIVATION_ROWS.iter().find(|r| r.name == kind) {
                    screen.controls.push((*id, row.name));
                    self.log.push(ScreenEvent::ControlSpawned {
                        screen: index,
                        frame: id.0,
                        contract_class: row.name,
                    });
                }
                if let Some(name) = &self.arena.body(*id).fdf_name {
                    screen.name_bindings.push((name.clone(), *id));
                }
            }
            // 槽55 初始化：对表屏执行 E-0166 装载表；未对表屏（OptionsMenu）
            // 名绑定沿留（事件对接归刀⑤ evtrt 消费 events 表）。
            if let Some(table) = slot55::bind_table_for(index) {
                let events =
                    slot55::bind_table(&mut screen.field_domain, &mut self.arena, table, false);
                slot55_bound = screen.field_domain.bound_count();
                for e in events {
                    self.log.push(ScreenEvent::Slot55Bind {
                        screen: index,
                        event: e,
                    });
                }
            }
        }
        let controls_n = screen.controls.len();
        self.screens[index as usize] = Some(screen);
        self.log.push(ScreenEvent::ScreenBuilt {
            index,
            class: sv.class,
            object_size: info.object_size,
            controls: controls_n,
            slot55_bound,
        });
        Ok(frame.0)
    }

    /// SetScreen（FUN_6f2e6520 逐句模型：E-0008 状态机 × E-0273 事实③ 收口，
    /// raw `out-20261111030014-e94b-event-pool-j9ox.json` 全文复读）。
    ///
    /// `aux` 为 EDX 辅助参（**恒 0 观测**=E-0063 未决②，不消费）；同屏重入
    /// =体首守卫 `(EDX!=0)||(mgr[0x60]!=目标)` 不过 ⇒ **整体跳过**（零事件
    /// 零副作用）。屏必须已由 [`GlueMgr::build_screen`] 构建——原版工厂链
    /// 内建装载（FUN_6f0909c0(0,0,0)），模型以显式两步承载；**失败序按
    /// 原版**：旧屏卸载先行、`+0x180` 落 0x11 哨兵、错误面后 return（音频
    /// 槽不到达）。
    pub fn set_screen(&mut self, target: u8, aux: u32) -> Result<(), BuildError> {
        let _ = aux; // EDX 辅助参语义未决②（观测恒 0——强制门旁路无观测调用方）
        self.switch_to(target)
    }

    /// SetScreen 主体（守卫已过；`aux==0` 语义——全部内调方按观测恒 0 承载）。
    ///
    /// 逐句序（FUN_6f2e6520；`piVar1[int*]` 索引×4=字节偏移）：
    /// ① 离场旗 `_DAT_6fb662e8|=1`（位0=suspend 同步）；
    /// ② 旧屏对象在场：`+0x19C=0/+0x1A4=0/+0x1A0=0x11`→旧屏 vt+0xd8(1)→
    ///    `+0x184=0`→`+0x180=0x11`（无屏哨兵）；
    /// ③ mgr vt+0x18(1) 通知（槽6；语义未证=调用形状）；
    /// ④ 目标≠0xc → FUN_6f3392c0()+FUN_6f2c2720()（语义未证=调用形状）；
    /// ⑤ `+0x180=目标`→工厂链 FUN_6f0909c0(0,0,0)：失败=framedef 报错串+
    ///    FUN_6f18cb00+`+0x180=0x11`→Err（**旧屏卸载已先行**，哨兵态如实）；
    /// ⑥ 成功=`+0x184=对象`（模型=屏在场门已过）+当前屏写。
    /// 音频槽/ROC 特殊/尾调用（⑦⑧⑨）在 [`GlueMgr::set_screen_with_audio`]
    /// （E-0273 事实③证序：工厂成功后单段目标屏槽处理）。
    fn switch_to(&mut self, target: u8) -> Result<(), BuildError> {
        // 体首守卫：同屏非强制（EDX==0 观测域）⇒ 整段跳过。
        if self.current == Some(target) {
            return Ok(());
        }
        // ① 离场旗 |=1（守卫通过即写——原版序第二句）。
        self.leave_flag |= 1;
        if self.leave_flag & 1 != 0 {
            self.suspend = true;
        }
        self.log
            .push(ScreenEvent::Ext(ExtEvent::SetScreenLeaveFlag));
        // ② 旧屏对象在场（mgr+0x184≠0）：三域清→卸载→对象清→枚举哨兵。
        if self.current.is_some() {
            self.seq_continuation.reset();
            self.current_screen_obj = None;
            self.log
                .push(ScreenEvent::Ext(ExtEvent::OrchestrationFieldsCleared));
            if let Some(cur) = self.current.take() {
                if let Some(s) = self.screen_mut(cur) {
                    s.unloaded = true; // 旧屏 vt+0xd8(1) 槽54 卸载
                }
                self.log.push(ScreenEvent::ScreenUnloaded { index: cur });
            }
            // mgr+0x184=0 → mgr+0x180=0x11（当前屏清=无屏哨兵）。
            self.log.push(ScreenEvent::CurrentScreenCleared);
        }
        // ③ mgr 基类通知（vt+0x18(1)——CGlueMgr 槽6，语义未证=调用形状）。
        self.log.push(ScreenEvent::Ext(ExtEvent::MgrBaseNotified));
        // ④ 非 ScoreScreen 特殊分支（0xc 跳过；两体语义未证=调用形状）。
        if target != 0xc {
            self.log
                .push(ScreenEvent::Ext(ExtEvent::NonScoreSpecialBranch { target }));
        }
        // ⑤ mgr+0x180=目标 → 工厂链（模型两步：屏在场门=工厂成败代理）。
        if self.screen(target).is_none() {
            // 失败面：`"Error, framedef for \"%s\" not found!"`（描述符标题串）
            // + FUN_6f18cb00 + mgr+0x180=0x11 → return（哨兵态保持）。
            self.log
                .push(ScreenEvent::Ext(ExtEvent::ScreenFactoryFailed { target }));
            self.log.push(ScreenEvent::CurrentScreenCleared);
            return Err(BuildError::UnimplementedScreen(target));
        }
        // ⑥ +0x184=对象 + 当前屏写。
        self.next_screen_obj = self.next_screen_obj.wrapping_add(1).max(1);
        self.current_screen_obj = Some(self.next_screen_obj);
        self.current = Some(target);
        self.log
            .push(ScreenEvent::CurrentScreenSet { index: target });
        Ok(())
    }

    /// 退胶合清屏（E-0306 事实㉒ `FUN_6f2ee6b0`：清 `{+0x180,+0x184,+0x19c,+0x1a0,+0x1a4}`）。
    pub fn clear_glue_screen(&mut self) {
        self.current = None;
        self.current_screen_obj = None;
        self.seq_continuation.reset();
        self.log.push(ScreenEvent::CurrentScreenCleared);
    }

    /// 登记角层序列接续（E-0306 事实⑯㉒ `FUN_6f2e9660`：`+0x19c=cont/+0x1a0=[+0x180]/+0x1a4=tag`）。
    ///
    /// 当前无活动屏对象时返回 `None` 不登记。
    pub fn arm_sequence_continuation(&mut self, tag: u32) -> Option<u64> {
        let obj = self.current_screen_obj?;
        let screen_id = self.current.unwrap_or(NO_SCREEN_SENTINEL);
        self.seq_continuation = SequenceContinuation {
            cont_obj: Some(obj),
            screen_id,
            tag,
        };
        Some(obj)
    }

    /// 执行接续回调门判（E-0306 事实⑯㉒ `FUN_6f2aebe0`）：
    /// 门＝`[+0x19c] != 0 ∧ == [+0x184] ∧ [+0x1a0] != 0x11 ∧ == [+0x180]`。
    /// 通过则清 `cont_obj/tag`（`screen_id` 触发支不写）并返回 `Some((screen_id, tag))`；
    /// 否则不触发并将三字段全清为 `{None, 0x11, 0}`。
    pub fn fire_sequence_continuation(&mut self) -> Option<(u8, u32)> {
        let cont = self.seq_continuation;
        let pass = cont.cont_obj.is_some()
            && cont.cont_obj == self.current_screen_obj
            && cont.screen_id != NO_SCREEN_SENTINEL
            && self.current == Some(cont.screen_id);
        if pass {
            self.seq_continuation.cont_obj = None;
            self.seq_continuation.tag = 0;
            Some((cont.screen_id, cont.tag))
        } else {
            self.seq_continuation.reset();
            None
        }
    }

    /// SetScreen 到已构建屏（无辅助参形；E-0063 调用点 `xor edx,edx` 形）。
    pub fn switch_screen(&mut self, target: u8) -> Result<(), BuildError> {
        self.switch_to(target)
    }

    /// SUSPEND 旗标置位（MainMenu case0x10/0x14、Options case0x10/0x14 习语）。
    pub fn set_suspend(&mut self) {
        self.suspend = true;
        self.log.push(ScreenEvent::SuspendSet);
    }

    /// 全局切屏请求写（DAT_6fb69028；MainMenu case0x16=2 开始游戏装载路）。
    pub fn write_global_request(&mut self, value: u32) {
        self.global_request = Some(value);
        self.log.push(ScreenEvent::GlobalRequestWritten { value });
    }

    /// MainMenu 延迟切屏写（FUN_6f2e4470(N) 形：守卫 `+0x5d0==0` → 注销
    /// FUN_6f30fa20(0)×4 → 音频浮点 fire 0x17 → 写 `+0x250=N`）。
    pub fn request_delayed_main_menu(&mut self, value: u32) -> Result<(), BuildError> {
        let index = 2u8;
        let guard_clear = self
            .screen(index)
            .map(|s| s.delayed_guard_clear)
            .ok_or(BuildError::UnimplementedScreen(index))?;
        // FUN_6f2e4470 内序前置两步（E-0121②）：注销 FUN_6f30fa20(0)×4 +
        // 音频浮点 fire 0x17（事件 → +0x21c/0x10 → +0x220）；守卫门开才走
        // （关=体首早退，前置步同样跳过——形状级如实）。
        if guard_clear {
            self.log.push(ScreenEvent::DelayedPreamble {
                screen: index,
                unregisters: 4,
                audio_fire_event: targets::DELAYED_AUDIO_FIRE_EVENT,
            });
        }
        if let Some(s) = self.screen_mut(index) {
            s.write_delayed(targets::DELAYED_FIELD_MAIN, value);
        }
        self.log.push(ScreenEvent::DelayedWrite {
            screen: index,
            field: targets::DELAYED_FIELD_MAIN,
            value,
            guard_clear,
        });
        Ok(())
    }

    /// MainMenu 延迟切屏消费（case 0x19：`+0x250==0xf`→BN Gateways 对话框链
    /// 〔沿留〕；`==1`→Loading 跳过由载入流自管；`!=1`→SetScreen([edi+0x250])）。
    pub fn consume_delayed_main_menu(&mut self) -> Result<(), BuildError> {
        let index = 2u8;
        let value = self
            .screen(index)
            .and_then(|s| s.delayed_value(targets::DELAYED_FIELD_MAIN))
            .ok_or(BuildError::UnimplementedScreen(index))?;
        self.consume_delayed_at(index, targets::DELAYED_FIELD_MAIN, value)
    }

    /// Options 延迟切屏消费（case 0x16：`SUSPEND|=1` + `SetScreen([esi+0x180])`）。
    pub fn consume_delayed_options(&mut self) -> Result<(), BuildError> {
        let index = 3u8;
        self.set_suspend();
        let value = self
            .screen(index)
            .and_then(|s| s.delayed_value(targets::DELAYED_FIELD_OPTIONS))
            .ok_or(BuildError::UnimplementedScreen(index))?;
        self.consume_delayed_at(index, targets::DELAYED_FIELD_OPTIONS, value)
    }

    fn consume_delayed_at(&mut self, index: u8, field: u32, value: u32) -> Result<(), BuildError> {
        self.log.push(ScreenEvent::DelayedConsumed {
            screen: index,
            value,
        });
        if value == targets::DELAYED_BNET_GATEWAYS {
            // +0x250==0xf：BN Gateways 对话框链 + bnserver-WAR3.ini 重载
            //（E-0121 case0x19；链体沿留不实现，显式事件登记）。
            self.log
                .push(ScreenEvent::DelayedBnetGateways { screen: index });
            return Ok(());
        }
        if value == 1 {
            // ==1：Loading 跳过由载入流自管（E-0121 事实②勘误定案）。
            self.log
                .push(ScreenEvent::DelayedLoadingSkip { screen: index });
            return Ok(());
        }
        let _ = field;
        self.switch_to(value as u8)
    }

    /// Options OK 流延迟写（FUN_6f29b6b0(2)：清 SUSPEND + `+0x180=2 MainMenu`；
    /// 清 SUSPEND 由 case 动作侧执行，此处只写字段——E-0121 事实②）。
    pub fn write_options_ok_delayed(&mut self) -> Result<(), BuildError> {
        let index = 3u8;
        if let Some(s) = self.screen_mut(index) {
            s.write_delayed(targets::DELAYED_FIELD_OPTIONS, 2);
        }
        self.log.push(ScreenEvent::DelayedWrite {
            screen: index,
            field: targets::DELAYED_FIELD_OPTIONS,
            value: 2,
            guard_clear: true,
        });
        Ok(())
    }

    /// SP 模式字段写（FUN_6f2e4580(id) 形，E-0122② 体级定案：子屏清
    /// FUN_6f2b3160 + `this+0x2c0=id` + `this+0x2c4` 门 + 音频 tag0x11 +
    /// FUN_6f2ec6b0(0,0)——本面只承载**字段写**（导航路由面）；其余形状归
    /// [`crate::glue::evtrt::ActionEvent::ModeSelected`] 事件承载，不展开）。
    ///
    /// 模式 id 域= [`cases::MODE_IDS`] {7,0xe,0xd,5,6,2}——**E-0122 未决①
    /// （模式 id 后续屏消费映射）机械闭合**：case 0x1a 消费点
    /// `SetScreen([esi+0x2c0])`（[`crate::glue::setscreen::CALLERS`] host
    /// 0x6f2d2a80 行 ObjectField{esi, 0x2c0}，E-0063）以 SetScreen ECX=
    /// 屏枚举约定（E-0063 调用约定）消费该字段 ⇒ 模式 id **就是**目标屏
    /// 枚举值（CampaignButton→7 CampaignMenu/…/CancelButton→2 MainMenuFrame，
    /// 与 [`builders::BUILDERS`] frame_def 名逐值对合，测试钉死）。
    pub fn request_mode_select(&mut self, id: u32) -> Result<(), BuildError> {
        let index = 4u8;
        let guard_clear = self
            .screen(index)
            .map(|s| s.delayed_guard_clear)
            .ok_or(BuildError::UnimplementedScreen(index))?;
        if let Some(s) = self.screen_mut(index) {
            s.write_delayed(crate::glue::cases::MODE_ID_FIELD, id);
        }
        self.log.push(ScreenEvent::DelayedWrite {
            screen: index,
            field: crate::glue::cases::MODE_ID_FIELD,
            value: id,
            guard_clear,
        });
        Ok(())
    }

    /// SP 延迟切屏消费（case 0x1a：离场旗标 `_DAT_6fb662e8|=1` +
    /// `SetScreen([esi+0x2c0])`——E-0122⑤ + E-0063 CALLERS 同址行；与
    /// Options case0x16 同族的字段驱动退场路）。模式字段未写 →
    /// [`BuildError::FieldUnset`]（构造初值未证不猜）；目标屏未构建 →
    /// [`BuildError::UnimplementedScreen`]（支持域门透传）。
    pub fn consume_delayed_single_player(&mut self) -> Result<(), BuildError> {
        let index = 4u8;
        // 离场旗标 |=1（E-0122⑤：E-0120 Options case20/22 同一全局——跨屏
        // 统一退出门控；位0 同步 suspend，与 route_case LeaveFlagSet 同口径）。
        self.leave_flag |= 1;
        if self.leave_flag & 1 != 0 {
            self.suspend = true;
        }
        self.log.push(ScreenEvent::Ext(ExtEvent::LeaveFlagSet {
            screen: index,
            code: cases::SP_EXIT_CASE,
            kind: cases::LeaveKind::Light,
        }));
        let value = self
            .screen(index)
            .ok_or(BuildError::UnimplementedScreen(index))?
            .delayed_value(crate::glue::cases::MODE_ID_FIELD)
            .ok_or(BuildError::FieldUnset {
                screen: index,
                field: crate::glue::cases::MODE_ID_FIELD,
            })?;
        self.consume_delayed_at(index, crate::glue::cases::MODE_ID_FIELD, value)
    }

    /// 通用对话框栈 push（E-0271①：FUN_6f2b3110——`this+0x4c4` 深度++；
    /// **首入（旧值 0）**→清离场旗 bit0〔`_DAT_6fb662e8&=0xfffffffe`，
    /// 位0 同步 suspend——执行〕+FUN_6f7c0f10+FUN_6f7c0c20(0)+FUN_6f09dd80
    /// 〔三件=形状级，归调用方 Recorded〕）。返回（新深度, 是否首入）。
    /// callers 五站={槽55 带/BN init/MM case3/延迟写前置/Realm 模式}——
    /// 通用原语，非 LAN 专属。
    pub fn push_main_menu_dialog_stack(&mut self) -> (u32, bool) {
        let index = 2u8;
        let first_entry = self
            .screen(index)
            .map(|s| s.dialog_depth == 0)
            .unwrap_or(false);
        if first_entry {
            self.leave_flag &= !1;
            if self.leave_flag & 1 == 0 {
                self.suspend = false;
            }
            self.log
                .push(ScreenEvent::Ext(ExtEvent::DialogStackFirstEntry {
                    screen: index,
                }));
        }
        let depth = match self.screen_mut(index) {
            Some(s) => {
                s.dialog_depth = s.dialog_depth.saturating_add(1);
                s.dialog_depth
            }
            None => 0,
        };
        (depth, first_entry)
    }

    /// 通用对话框栈 pop（MM case0x1a：`+0x4c4--`——push 的对偶；饱和减）。
    pub fn pop_main_menu_dialog_stack(&mut self) {
        if let Some(s) = self.screen_mut(2) {
            s.dialog_depth = s.dialog_depth.saturating_sub(1);
        }
    }

    /// LMLoad 延迟切屏写（E-0273⑥ D1：case1 → `FUN_6f2e4410(8)` 延迟切屏回
    /// LMJoin——写体=FUN_6f2e4xx0 家族形，**消费点=case7 SetScreen([esi+0x178])
    /// 〔E-0063 CALLERS 0x6f2d23a1 行实锚〕；FUN_6f2e4410 体未投=写域机械
    /// 闭合注记**）。写 `+0x178=value`。
    pub fn request_delayed_lm_load(&mut self, value: u32) -> Result<(), BuildError> {
        let index = 10u8;
        let guard_clear = self
            .screen(index)
            .map(|s| s.delayed_guard_clear)
            .ok_or(BuildError::UnimplementedScreen(index))?;
        if let Some(s) = self.screen_mut(index) {
            s.write_delayed(crate::glue::cases::LM_LOAD_DELAYED_FIELD, value);
        }
        self.log.push(ScreenEvent::DelayedWrite {
            screen: index,
            field: crate::glue::cases::LM_LOAD_DELAYED_FIELD,
            value,
            guard_clear,
        });
        Ok(())
    }

    /// LMLoad 延迟切屏消费（E-0273⑥ D1：case7 → 离场旗 `|=1` +
    /// `SetScreen([esi+0x178])`——与 SP case0x1a〔+0x2c0〕/Options case0x16
    /// 〔+0x180〕同族的字段驱动退场路）。字段未写 → [`BuildError::FieldUnset`]；
    /// ==1 Loading 跳过/==0xf BN Gateways 沿 [`GlueMgr::consume_delayed_at`]
    /// 既有面。
    pub fn consume_delayed_lm_load(&mut self) -> Result<(), BuildError> {
        let index = 10u8;
        self.leave_flag |= 1;
        if self.leave_flag & 1 != 0 {
            self.suspend = true;
        }
        self.log.push(ScreenEvent::Ext(ExtEvent::LeaveFlagSet {
            screen: index,
            code: crate::glue::cases::LM_LOAD_EXIT_CASE,
            kind: cases::LeaveKind::Light,
        }));
        let value = self
            .screen(index)
            .ok_or(BuildError::UnimplementedScreen(index))?
            .delayed_value(crate::glue::cases::LM_LOAD_DELAYED_FIELD)
            .ok_or(BuildError::FieldUnset {
                screen: index,
                field: crate::glue::cases::LM_LOAD_DELAYED_FIELD,
            })?;
        self.consume_delayed_at(index, crate::glue::cases::LM_LOAD_DELAYED_FIELD, value)
    }
}

#[cfg(test)]
mod tests;
