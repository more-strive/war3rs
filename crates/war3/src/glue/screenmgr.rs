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
pub mod targets {
    /// 就绪门（FUN_6f06aef0；就绪位 `+0x48 & 2`）。
    pub const FACTORY_GATE: u32 = crate::glue::gluemgr::FACTORY_GATE_VA;
    /// 就绪位掩码（全局对象 +0x48 & 2）。
    pub const READY_BIT: u32 = 2;
    /// 工厂体（FUN_6f090750；`this+0x100` 构建器指针）。
    pub const FACTORY_BODY: u32 = crate::glue::gluemgr::FACTORY_BODY_VA;
    /// 构建器槽字段（this+0x100；装载路径细节=E-0059 未决⑥）。
    pub const BUILDER_SLOT_FIELD: usize = 0x100;
    /// 槽空惰性解析对（FUN_6f0516f0 + FUN_6f090e30）。
    pub const LAZY_RESOLVE_A: u32 = 0x6f05_16f0;
    pub const LAZY_RESOLVE_B: u32 = 0x6f09_0e30;
    /// SetScreen 本体（ECX=屏枚举非 this、EDX 辅助参恒 0 观测）。
    pub const SETSCREEN: u32 = crate::glue::setscreen::SETSCREEN_VA;
    /// 无屏哨兵（构造初值/切屏中态）。
    pub const NO_SCREEN: u32 = crate::glue::setscreen::NO_SCREEN;
    /// SUSPEND 切屏挂起旗标（`or [0x6fb662e8],1` 位0）。
    pub const SUSPEND_FLAG: u32 = crate::glue::setscreen::SUSPEND_FLAG_VA;
    /// 当前屏全局（DAT_6fbba11c；CScreenFrame 槽28 写/槽29 清）。
    pub const CURRENT_SCREEN_GLOBAL: usize =
        crate::glue::gluemgr::CURRENT_SCREEN_GLOBAL_VA as usize;
    /// 卸载槽（slot54，vt+0xd8，实参 1；E-0008 旧屏卸载同槽）。
    pub const UNLOAD_SLOT_VT_OFF: usize = 0xd8;
    /// 延迟切屏字段（MainMenu +0x250 / Options +0x180；E-0121）。
    pub const DELAYED_FIELD_MAIN: u32 = crate::glue::cases::DELAYED_SCREEN_FIELD_MAIN;
    pub const DELAYED_FIELD_OPTIONS: u32 = crate::glue::cases::DELAYED_SCREEN_FIELD_OPTIONS;
    /// 延迟切屏写函数（FUN_6f2e4470；MainMenu case0/4 用）。
    pub const DELAYED_WRITE_FN: u32 = crate::glue::cases::FN_DELAYED_SCREEN_WRITE;
    /// 延迟写守卫字段（this+0x5d0==0 门；E-0121 事实②）。
    pub const DELAYED_GUARD_FIELD: usize = 0x5d0;
    /// 延迟写前置注销（FUN_6f30fa20(0)×4）。
    pub const DELAYED_UNREGISTER: u32 = 0x6f30_fa20;
    /// 延迟写音频浮点 fire（事件 0x17 → +0x21c/0x10 → +0x220；E-0121②）。
    pub const DELAYED_AUDIO_FIRE_EVENT: u32 = 0x17;
    /// 全局切屏请求（DAT_6fb69028；MainMenu case0x16 写 2，FUN_6f2e2790 消费）。
    pub const GLOBAL_SCREEN_REQUEST: usize = crate::glue::cases::GLOBAL_SCREEN_REQUEST_VA as usize;
    /// Battle.net Gateways 延迟值哨兵（+0x250==0xf → 对话框链；沿留不实现）。
    pub const DELAYED_BNET_GATEWAYS: u32 = 0xf;
    /// CScreenFrame 构造（controls::CONTROL_FAMILY[7] 同址交叉锚）。
    pub const SCREENFRAME_CTOR: u32 = 0x6f0c_9bf0;
}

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
    /// 当前屏（None=NO_SCREEN 0x11 态）。
    pub current: Option<u8>,
    /// SUSPEND 旗标位0。
    pub suspend: bool,
    /// 全局切屏请求（DAT_6fb69028）。
    pub global_request: Option<u32>,
    /// 离场旗标字（`_DAT_6fb662e8` 位面镜像；扩屏段新增——轻退场 `|=1`/
    /// 全清 `|=0xffff`，位0 置位时 [`GlueMgr::suspend`] 同步置 true）。
    pub leave_flag: u32,
    pub screens: [Option<ScreenObject>; 24],
    pub arena: FrameArena,
    pub log: Vec<ScreenEvent>,
}

impl GlueMgr {
    pub fn new() -> Self {
        Self::default()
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

    /// SetScreen（E-0008 状态机模型：旧屏卸载 slot54 → 当前屏写）。
    ///
    /// 屏必须已由 [`GlueMgr::build_screen`] 构建——原版 SetScreen 体内经工厂
    /// 链内建装载（E-0059③），模型以显式两步承载（构建→切换）。`aux` 为
    /// EDX 辅助参（恒 0 观测=未决②，不消费不猜）。
    pub fn set_screen(&mut self, target: u8, aux: u32) -> Result<(), BuildError> {
        let _ = aux; // EDX 辅助参语义未决②
        self.switch_to(target)
    }

    fn switch_to(&mut self, target: u8) -> Result<(), BuildError> {
        if self.screen(target).is_none() {
            return Err(BuildError::UnimplementedScreen(target));
        }
        if let Some(cur) = self.current.take() {
            if cur != target {
                if let Some(s) = self.screen_mut(cur) {
                    s.unloaded = true; // slot54 vt+0xd8(1)
                }
                self.log.push(ScreenEvent::ScreenUnloaded { index: cur });
            } else {
                self.current = Some(cur);
            }
        }
        self.current = Some(target);
        self.log
            .push(ScreenEvent::CurrentScreenSet { index: target });
        Ok(())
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
        let _ = targets::DELAYED_UNREGISTER;
        let _ = targets::DELAYED_AUDIO_FIRE_EVENT;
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
}

// ─────────────────────────
// 扩屏追加段（2026-11-13 P1 前端实装班续班·线三：屏幕扩展+音频接线刀；
// 纯消费零新取证，audio.rs 本体零改动）
// ─────────────────────────
//
// 证据（全部既有档，逐面消费）：
// - E-0123（Skirmish/Campaign/CustomCampaign/LMCreate 四屏 51 case 全表 +
//   游戏模式全局 DAT_6fb69028 三写点三值 + 离场旗标分档 LEAVE_FLAG_CASES
//   8 项 + 退场路/透传/孪生对锚）——[`crate::glue::cases`] 产品化表原样消费；
// - E-0125（LMJoin/GameChatroom 两屏 33 case；两屏均不写模式全局——负断言
//   在表，路由面自然不产生写事件）；
// - E-0126（ViewReplay/LoadSaved/ScoreScreen 三屏 36 事件 + 模式全局第四写点
//   族 {VR case6=4, LS case5=4, SS 退场族 0x11 哨兵} + Cancel 直切族参数 4 +
//   SS 退场族内序「音频停 FUN_6f76ecd0 → … → SetScreen → 写 0x11」）；
// - E-0008（SetScreen 状态机 + 24 屏枚举 + 描述符/音频槽表锚）；
// - E-0029/E-0129（屏→音频描述符表 + AudioDirector enter_screen/leave_screen
//   编排面 + SetScreen 体已证音频消费锚：SESSION_STORE/SCREEN_MUSIC_LOOKUP/
//   LOOP_FRAME/SESSION_INIT callers 命中 SetScreen 0x6f2e6520——事实④⑥⑩）；
// - E-0063（SetScreen 20 调用点：退场路 SetScreen 目标=字段驱动形态，
//   静态不定值——[`setscreen::CALLERS`] 分发体同址行承载字段偏移）；
// - E-0166（槽55 字段域只在 MM/SP/SS 三屏在表——SS 经既有
//   [`slot55::bind_table_for(12)`] 走既有装载面；余扩屏该域留缺省=
//   名绑定承载，证据缺口注记见 [`EXTENDED_BATCH`]）。
//
// **建模纪律（未证处不实现）**：
// - case 路由只消费 [`cases`] 既有查询表——handler=0/形状级/未定名项按表
//   如实承载（[`ExtEvent::CaseRouted`] 携 handler_va/confidence/source/summary
//   原样），不展开未证行为；
// - 退场路 SetScreen（handler==[`cases::FN_SETSCREEN`]）目标=字段驱动
//   （E-0063 变量点形态），静态无定值不猜——只登 [`ExtEvent::ExitSwitchArmed`]
//   + setscreen::CALLERS 字段偏移；
// - 槽21 取消族/落穿块/偏好写/弹窗/装备链等体语义不在本刀（case 表形状级
//   事件承载；运行期归对应刀面）；
// - **音频接线时序假设注记**：E-0008 状态机体（0x6f2e6520-0x6f2e6755）内
//   旧屏卸载/新屏入场与音频步的完整逐句序未取证。已证锚=①SS 退场族内序
//   「音频停先于 SetScreen」（E-0126 事实①③ FN_SS_EXIT_FAMILY）；②SetScreen
//   体 callers 命中屏乐查找/循环帧/会话存/懒单例四锚（E-0129 事实④⑥⑩）。
//   本接线按「旧屏离场停（leave_screen）→ 卸载 → 当前屏写 → 新屏入场编排
//   （enter_screen：会话交接→屏乐→循环帧＝E-0129 事实④⑤⑥ 转录序）」建模，
//   未逐句处如实留假设标记，不冒充已证序。
//
// **DirectSwitch 音频序盘点注记（2026-11-13 P1 续三班线B；AUDIO-TRANSITION-
// SKIPPED 沿留定案，不猜）**：route_case Cancel 直切族（VR/LS case1）经既有
// `switch_to` 切屏，不走 [`GlueMgr::set_screen_with_audio`]（路由面无 director
// 通道）——音频离屏停未前置。「DirectSwitch 前置 leave_screen 等价序」收窄
// 评估=**锚不闭合，维持现状**，依据：①唯一直切邻域音频序锚=E-0126 事实⑥
// LS case1 体序「FUN_6f76ecd0（音频会话停）→ FUN_6f2e4290(4)」，但
// FUN_6f76ecd0 与 [`crate::audio::AudioDirector::leave_screen`] 建模源
// （E-0129 事实④/case2 体 vt+0x14c 形/[`crate::audio::chain::
// SCREEN_MUSIC_STOP`] 0x6f33d870）**非同址、等价替换未证**——等号代入=猜测；
// ②VR case1 体（E-0126 事实⑤）只录切屏族 FUN_6f2e4650(4)，无音频步在案
// ——VR 前置 leave_screen 零锚；③E-0008/E-0129 状态机体音频锚（callers 四
// 锚）覆盖 SetScreen 体消费面，不覆盖 VR/LS Cancel case 体。SS 退场族内序
// 「音频停先于 SetScreen」（E-0126 ①③）属哨兵特形路（不切屏），与直切族
// 异路。后续取证面（归取证窗）：FUN_6f76ecd0 逐体语义（音频会话停/CSaveGame
// 会话门两定性并存——E-0076/E-0214 邻域在档）+VR case1 体音频步有无。

/// 扩屏段新增支持屏（E-0123/E-0125/E-0126 已产品化 case 语义屏族；枚举=
/// E-0008 描述符表物理序，逐屏依据见行注）。
pub const EXTENDED_BATCH: [u8; 9] = [
    5,  // Skirmish（E-0123 四屏 51 case；cases::SKIRMISH_CASES 15）
    6,  // CustomCampaignMenu（E-0123；cases::CUSTOM_CAMPAIGN_CASES 10）
    7,  // CampaignMenu（E-0123；cases::CAMPAIGN_CASES 11）
    8,  // LocalMultiplayerJoin（E-0125；cases::LM_JOIN_CASES 14）
    9,  // LocalMultiplayerCreate（E-0123；cases::LM_CREATE_CASES 15）
    11, // GameChatroom（E-0125；cases::GAME_CHATROOM_CASES 19）
    12, // ScoreScreenFrame（E-0126；cases::SCORE_SCREEN_CASES 15 + E-0166 ③ 槽55 表在案）
    13, // ViewReplayScreen（E-0126；cases::VIEW_REPLAY_CASES 10）
    14, // LoadSavedGameScreen（E-0126；cases::LOAD_SAVED_CASES 10）
];

/// 装载屏段（P2 纵向一刀·窗 1 补口；`1=Loading`）。
///
/// 此前该屏**既不在首批、也不在扩屏段，且未被写进「未扩屏」清单**——是清单
/// 的一处漏项（24 屏 − 首批 4 − 扩屏 9 = 11，而「未扩屏」只列了 10 屏）。
/// 装载屏是 P2 纵向路径必经环节（[`super::ingame::Phase::Loading`]），不补则
/// 「装载 → CGameUI 构造」这一刀在运行期无法落地。
///
/// 扩入依据（不比别的屏弱，反而更强）：E-0102 [`super::events`] 屏表 `[1]`
/// 记 `class=CLoading` / `frame_def=Loading` / **`registrations = &[]`**（槽55
/// 预载链不注册任何按钮，E-0064 槽55 6KB 面）＋ 槽3 = `NoSwitch`（无切屏 case）
/// ——**零按钮、零 case**，行为面是 24 屏里最小的一个，无需新取证；进度条本体
/// 归 E-0193（`LoadingBar` 进度链：`FUN_6f04efb0` 暗表按槽查询 / `FUN_6f158a30` 基）。
pub const LOADING_BATCH: [u8; 1] = [1];

/// BN 主屏扩入段（2026-11-14 Glue 扩屏班刀1：`15=BattleNetMainFrame`）。
///
/// 六面证据闭合（逐面核对记录）：
/// - **builder**：[`builders::BUILDERS`] [15] 行（0x6f2a4730 薄壳→ctor
///   0x6f2a6cc0，CBattleNetMain 0x2a8B；E-0013/E-0008 描述符 +4 同函数）；
/// - **根 FDF 名**：`BattleNetMainFrame` → `UI\FrameDef\Glue\BattleNetMain.fdf`
///   顶层 FRAME 在档（E-0124 顶层帧册 128 名）；
/// - **case**：E-0118 Main 26 路全表（[`crate::glue::bnet::MAIN_CASES`]
///   handler 单源 + [`cases::BNET_MAIN_CASES`] 语义元数据 join）；
/// - **输入**：E-0102 [15] 注册对 9 名（TOS/NewAccount/ChangePassword/
///   ChangeEmail/Logon/Agree/Disagree/OK/Cancel）+ direct 2；
/// - **音频槽**：主屏族 0..0x10 有槽（E-0008 描述符 +8；`Screens::audio_for`
///   数据面，槽名零硬编码）；
/// - **返回路径**：case 0x19 handler=SetScreen 核心（E-0118）× E-0063
///   CALLERS host 0x6f2d0db0 行 `esi+0x168` 字段驱动（切战役屏）——
///   [`ExtEvent::ExitSwitchArmed`] 形承载，静态不定值不切屏。
///
/// 槽55 字段域未对表（E-0166 只对 MM/SP/SS 三屏）——名绑定承载，同扩屏段
/// 8 屏口径。姊妹屏 16 BattleNetChatroom **不随本刀扩入**：其 case 表
/// （E-0118 8+3 空）与注册面（零控件注册，上冒族）虽在档，但 E-0063
/// SetScreen 20 调用点**零** host=0x6f2d0270 行——返回路径无锚，未闭合。
pub const BNET_MAIN_BATCH: [u8; 1] = [15];

/// 全支持屏（首批 [`FIRST_BATCH`] ∪ 扩屏段 [`EXTENDED_BATCH`] ∪ 装载屏
/// [`LOADING_BATCH`] ∪ BN 主屏 [`BNET_MAIN_BATCH`]；构建门用）。
///
/// 未扩屏清单已从注释升为常量 [`UNSUPPORTED_SCREENS`]（`1=Loading` 漏项正是
/// 「清单只写在注释里，漏一屏没有任何东西会报错」的后果）；两表与
/// [`ALL_SCREENS`] 的互补闭合由 `tests/screenmgr_closure_e0008.rs` 钉死。
///
/// 扩屏 9 屏中 SS（12）为 E-0166 槽55 三元组表在案屏，字段域走既有
/// [`slot55::bind_table_for`]；**其余扩屏与 BN Main 共 9 屏槽55 字段域未对表**
/// （E-0166 摘要「余 20 屏未对表=沿留不转录」）——构建时该域留缺省、名绑定
/// 承载，证据缺口如实注记不补造。
pub const SUPPORTED_SCREENS: [u8; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15];

/// 24 屏全集（E-0008 描述符表物理序 = E-0013 [`builders::BUILDERS`] 同序号）。
///
/// 清单算术的基准面：`SUPPORTED_SCREENS ∪ UNSUPPORTED_SCREENS == ALL_SCREENS`
/// 且两两不相交。任何新屏加入、任何一屏漏登记，都会让等式断裂——这是把
/// 「人肉计数」换成「测试计数」的落点。
pub const ALL_SCREENS: [u8; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// 未支持屏（`24 − 15 = 9` 屏；构建门显式 `UnimplementedScreen`，不静默）。
///
/// 逐屏未扩理由（扩屏纪律：不猜未证行为——缺的是 **`cases::CaseEntry` 语义
/// 表**或**返回路径锚**，不是证据空白；其中 4 屏在 E-0102 已有槽3 **号集**，
/// 只是「号→语义」未逐条转录，故不进 [`cases`]）：
/// - 10 LocalMultiplayerLoad：槽3 号集 8 个，无语义表；
/// - 16 BattleNetChatroom（11 号，E-0118 表 8+3 空消费在 [`super::bnet`]）：
///   **返回路径未闭合**——E-0063 SetScreen 20 调用点零 host=0x6f2d0270 行
///   （姊妹屏 15 已按六面闭合扩入 [`BNET_MAIN_BATCH`]，本屏不随刀）；
/// - 17 QuickReplayDialog / 18 QuickReplayConfirmDialog：NoSwitch 对话框
///   （槽3=0x6f0ac020 族共享二分支；入场非 SetScreen 描述符路径在档未证，
///   E-0008 未决「0x11 哨兵与 17..23 命名空间」沿留）；
/// - 19 TeamSetup（11 号，委托全局 [`super::events::TEAM_SETUP_GLOBAL_VA`]）/
///   20 PlayerSlot（6 号）：对局内子屏，语义未转录；
/// - 21 TeamColorMenu / 22 LoadingPlayerSlot / 23 MinimapImage：NoSwitch
///   控件级屏（无 switch 体）。
///
/// 屏名以 [`builders::BUILDERS`] `frame_def` 为准（本表只存枚举号，名字由
/// 测试跨表对合）。
pub const UNSUPPORTED_SCREENS: [u8; 9] = [10, 16, 17, 18, 19, 20, 21, 22, 23];

/// case 路由查表域（[`GlueMgr::route_case`] 背后 `case_for_screen` 的实际覆盖集）。
///
/// = [`EXTENDED_BATCH`] 9 屏 ∪ [`BNET_MAIN_BATCH`] 1 屏（15 BN Main 走
/// [`cases::bnet_main_case`] join 表）。域面三分（这是第二个
/// 「支持域 ≠ 覆盖面」的清单）：
/// - 2/3/4 首批三屏：case 语义走 [`crate::glue::evtrt`] 事件运行期通道，
///   不进 [`case_for_screen`]（既有口径：`route_case(2, _)` 给 `UnknownCase`）；
/// - 0 Title / 1 Loading：零 case 屏（E-0102 屏表 `registrations=[]` + 槽3
///   `NoSwitch`）；
/// - 5..14（除 10）+ 15：本表十屏，逐屏有 `cases::*_CASES` 物理表
///   （15 为 bnet handler 单源 join 表）。
///
/// 断言：`case_for_screen` 有表 ⇔ 屏 ∈ 本表。若将来给首批屏接查表而忘登记
/// 本表（或反之），测试 `screenmgr_closure_e0008::route_domain_matches_
/// lookup_table` 会挂。
pub const ROUTE_SCREENS: [u8; 10] = [5, 6, 7, 8, 9, 11, 12, 13, 14, 15];

/// 扩屏段运行期事件（消费 [`cases`]/[`setscreen`]/[`crate::audio`] 既有面；
/// E-0008 状态机事件族的扩屏延伸）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtEvent {
    /// case 路由命中（形状级如实承载：handler_va/confidence/source/summary
    /// = [`cases::CaseEntry`] 四字段原样——0=inline 块、Partial=形状级）。
    CaseRouted {
        screen: u8,
        code: u32,
        handler_va: u32,
        confidence: cases::Confidence,
        source: cases::CaseSource,
        summary: &'static str,
    },
    /// 游戏模式全局写（DAT_6fb69028；E-0123 [`cases::GAME_MODE_WRITE_POINTS`]
    /// /E-0126 [`cases::GAME_MODE_WRITE_POINTS_E0126`] 结构表命中行）。
    GameModeWrite { screen: u8, code: u32, value: u32 },
    /// 离场旗标（`_DAT_6fb662e8`；E-0123 [`cases::LEAVE_FLAG_CASES`] 命中行；
    /// case 行内另携的 `|=1` 形状留 [`ExtEvent::CaseRouted`] summary 原样）。
    LeaveFlagSet {
        screen: u8,
        code: u32,
        kind: cases::LeaveKind,
    },
    /// 退场路 SetScreen 形（handler==[`cases::FN_SETSCREEN`]；目标=字段驱动
    /// E-0063 变量点，静态不定值不切屏——`arg_field`=
    /// [`setscreen::CALLERS`] 分发体同址行的 ECX 字段偏移，None=该屏分发体
    /// 无同址调用点行〔如 CustomCampaign case9，表如实〕）。
    ExitSwitchArmed {
        screen: u8,
        code: u32,
        arg_field: Option<u32>,
    },
    /// Cancel 直切族（VR case1/LS case1——[`cases::CANCEL_SWITCH_TARGET_SCREEN`]
    /// 参数 4 已证目标；实际切换走既有 `switch_to`）。
    DirectSwitch { screen: u8, target: u8 },
    /// SS 退场哨兵写（case0xd guard `!=0x11` 通过后：全局写 0x11；音频停
    /// 先行序按 [`cases::FN_SS_EXIT_FAMILY`] 已证内序注记——接线见
    /// [`GlueMgr::set_screen_with_audio`]）。
    ExitSentinelWritten { screen: u8, value: u32 },
    /// SS 退场 guard 阻断（全局已是 [`cases::GAME_MODE_SENTINEL_IDLE`]）。
    ExitSentinelGuardBlocked { screen: u8 },
    /// 过渡音频离屏停（[`crate::audio::AudioDirector::leave_screen`] 已执行；
    /// 旧屏卸载步）。
    AudioLeft { screen: u8 },
    /// 过渡音频入屏编排（[`crate::audio::AudioDirector::enter_screen`] 结果；
    /// 当前屏写后的入场步）。
    AudioEntered {
        screen: u8,
        outcome: crate::audio::ScreenMusicOutcome,
    },
    /// 入场屏无音频槽（描述符音频 -1 形，E-0008/E-0029；编排跳过）。
    AudioAbsent { screen: u8 },
}

/// case 路由失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// 屏不在 [`SUPPORTED_SCREENS`]（路由面与构建门同一支持域）。
    ScreenUnsupported(u8),
    /// case 表无此 case 号（表如实——各屏 case 集为摘要在案全集）。
    UnknownCase { screen: u8, code: u32 },
}

/// 扩屏 case 路由查表（纯消费 [`cases`] 既有查询函数，不复制语义）。
pub fn case_for_screen(screen: u8, code: u32) -> Option<cases::CaseEntry> {
    match screen {
        5 => cases::skirmish_case(code),
        6 => cases::custom_campaign_case(code),
        7 => cases::campaign_case(code),
        8 => cases::lm_join_case(code),
        9 => cases::lm_create_case(code),
        11 => cases::game_chatroom_case(code),
        12 => cases::score_screen_case(code),
        13 => cases::view_replay_case(code),
        14 => cases::load_saved_case(code),
        15 => cases::bnet_main_case(code),
        _ => None,
    }
}

/// 写点表昵称 → 屏枚举（昵称=各表行首屏名字段；枚举按 E-0008 描述符表
/// 物理序：Campaign=CampaignMenu 7 / CustomCampaign=CustomCampaignMenu 6 /
/// LMCreate=LocalMultiplayerCreate 9 / ScoreScreenExit=ScoreScreenFrame 12
/// ——纯查表侧映射，非新语义）。
fn nickname_screen(name: &str) -> Option<u8> {
    match name {
        "MainMenu" => Some(2),
        "Skirmish" => Some(5),
        "CustomCampaign" => Some(6),
        "Campaign" => Some(7),
        "LMCreate" => Some(9),
        "ViewReplay" => Some(13),
        "LoadSaved" => Some(14),
        "ScoreScreenExit" => Some(12),
        _ => None,
    }
}

/// 游戏模式全局写值查表（消费两写点表，E-0123+E-0126）。
fn game_mode_write_for(screen: u8, code: u32) -> Option<u32> {
    cases::GAME_MODE_WRITE_POINTS
        .iter()
        .chain(cases::GAME_MODE_WRITE_POINTS_E0126.iter())
        .find(|(name, c, _)| nickname_screen(name) == Some(screen) && *c == code)
        .map(|(_, _, v)| *v)
}

/// 离场旗标分档查表（消费 [`cases::LEAVE_FLAG_CASES`] 8 项）。
fn leave_flag_for(screen: u8, code: u32) -> Option<cases::LeaveKind> {
    cases::LEAVE_FLAG_CASES
        .iter()
        .find(|(name, c, _)| nickname_screen(name) == Some(screen) && *c == code)
        .map(|(_, _, kind)| *kind)
}

/// 退场路 SetScreen 的 ECX 字段偏移（消费 [`setscreen::CALLERS`]：分发体
/// 同址变量点行的 ObjectField 偏移——E-0063 形态面）。
fn exit_switch_arg_field(screen: u8) -> Option<u32> {
    let dispatch = match screen {
        5 => cases::DISPATCH_SKIRMISH,
        8 => cases::DISPATCH_LM_JOIN,
        9 => cases::DISPATCH_LM_CREATE,
        13 => cases::DISPATCH_VIEW_REPLAY,
        14 => cases::DISPATCH_LOAD_SAVED,
        15 => cases::DISPATCH_BNET_MAIN,
        _ => return None,
    };
    crate::glue::setscreen::CALLERS
        .iter()
        .find(|c| c.host_va == dispatch)
        .and_then(|c| match c.arg {
            crate::glue::setscreen::ArgSource::ObjectField { offset, .. } => Some(offset),
            _ => None,
        })
}

/// SS 退场/再战路 case 号（cases::SCORE_SCREEN_CASES 0xd 行；哨兵特形）。
const SS_EXIT_CASE: u32 = 0x0d;
/// VR/LS Cancel 直切 case 号（两屏 case1；参数 4 已证目标）。
const VR_LS_CANCEL_CASE: u32 = 0x01;

/// 退场路 SetScreen 消费 case——inline 形行（`handler_va==0` 的退场路行，
/// 但 E-0126 事实③明断言其为 FUN_6f2e6520 消费点：「SetScreen 消费点四处：
/// Title 槽3 事件1/VR case10/LS case9/FUN_6f2e2790」；与 setscreen::CALLERS
/// 两屏分发体同址调用点〔0x6f2d_3185/0x6f2d_1e25，esi+0x174〕互证）。武装
/// 判据与 handler==[`cases::FN_SETSCREEN`] 行并集。
pub const INLINE_EXIT_SWITCH_CASES: [(u8, u32); 2] = [(13, 0x0a), (14, 0x09)];

impl GlueMgr {
    /// 扩屏段 case 路由（消费 [`cases`] 既有表；形状级如实建模不展开未证
    /// 行为）。路由序按各 case 行已证内序：哨兵特形 → Cancel 直切 →
    /// 离场旗标 → 模式全局写 → 退场路武装。
    pub fn route_case(&mut self, screen: u8, code: u32) -> Result<(), RouteError> {
        if !SUPPORTED_SCREENS.contains(&screen) {
            return Err(RouteError::ScreenUnsupported(screen));
        }
        let entry =
            case_for_screen(screen, code).ok_or(RouteError::UnknownCase { screen, code })?;
        self.log.push(ScreenEvent::Ext(ExtEvent::CaseRouted {
            screen,
            code,
            handler_va: entry.handler_va,
            confidence: entry.confidence,
            source: entry.source,
            summary: entry.summary,
        }));
        // SS 退场/再战路特形（E-0126 事实①②③：DAT_6fbe4238 门两路收敛退场族
        // FUN_6f2e2790——门体形状级在 handler 锚；全局哨兵面已证：guard
        // `!=0x11` → … → SetScreen → 写 0x11。哨兵写不切屏——退场族 SetScreen
        // 目标=全局读回形状级〔setscreen::CALLERS 0x6f2e27f9 GlobalMemory 形〕，
        // 静态不定值不猜）。
        if screen == 12 && code == SS_EXIT_CASE {
            if self.global_request == Some(cases::GAME_MODE_SENTINEL_IDLE) {
                self.log
                    .push(ScreenEvent::Ext(ExtEvent::ExitSentinelGuardBlocked {
                        screen,
                    }));
                return Ok(());
            }
            self.log
                .push(ScreenEvent::Ext(ExtEvent::ExitSentinelWritten {
                    screen,
                    value: cases::GAME_MODE_SENTINEL_IDLE,
                }));
            self.global_request = Some(cases::GAME_MODE_SENTINEL_IDLE);
            return Ok(());
        }
        // Cancel 直切族（VR/LS case1：FUN_6f2e4650(4)/FUN_6f2e4290(4)——参数 4
        // =E-0064 槽21 N 表同值目标 SinglePlayerMenu，已证；切屏走既有
        // switch_to——目标屏未构建时显式 UnimplementedScreen，与 SetScreen
        // 模型两步承载一致）。音频序=AUDIO-TRANSITION-SKIPPED 沿留（前置
        // leave_screen 收窄评估锚不闭合——依据与后续取证面见追加段头
        // 「DirectSwitch 音频序盘点注记」，不猜）。
        if (screen == 13 || screen == 14) && code == VR_LS_CANCEL_CASE {
            let target = cases::CANCEL_SWITCH_TARGET_SCREEN as u8;
            self.log
                .push(ScreenEvent::Ext(ExtEvent::DirectSwitch { screen, target }));
            return self.switch_to(target).map_err(RouteError::from);
        }
        // 离场旗标（结构表命中行；位面写入 [`GlueMgr::leave_flag`]，位0 同步
        // suspend——既有 SUSPEND 布尔面不动）。
        if let Some(kind) = leave_flag_for(screen, code) {
            self.leave_flag |= match kind {
                cases::LeaveKind::Light => 1,
                cases::LeaveKind::FullClear => 0xffff,
            };
            if self.leave_flag & 1 != 0 {
                self.suspend = true;
            }
            self.log.push(ScreenEvent::Ext(ExtEvent::LeaveFlagSet {
                screen,
                code,
                kind,
            }));
        }
        // 游戏模式全局写（两写点表命中行；写全局=既有 global_request 同工位
        // DAT_6fb69028）。
        if let Some(value) = game_mode_write_for(screen, code) {
            self.log.push(ScreenEvent::Ext(ExtEvent::GameModeWrite {
                screen,
                code,
                value,
            }));
            self.global_request = Some(value);
        }
        // 退场路武装（|=1+SetScreen 已证形；目标=字段驱动 E-0063 变量点，
        // 静态不定值——只登记不切屏）。两判据：handler==FN_SETSCREEN 行；
        // inline 形消费行（E-0126 事实③——[`INLINE_EXIT_SWITCH_CASES`]）。
        if entry.handler_va == cases::FN_SETSCREEN
            || INLINE_EXIT_SWITCH_CASES.contains(&(screen, code))
        {
            self.log.push(ScreenEvent::Ext(ExtEvent::ExitSwitchArmed {
                screen,
                code,
                arg_field: exit_switch_arg_field(screen),
            }));
        }
        Ok(())
    }

    /// SetScreen 过渡音频接线（消费 [`crate::audio::AudioDirector`] 已产品化
    /// pub 面；audio.rs 本体零改动）。
    ///
    /// 时序（已证锚+假设注记，见模块追加段头）：
    /// 1. **离屏停**（旧屏在场且异屏切换）：[`crate::audio::AudioDirector::
    ///    leave_screen`]（按类停→循环帧柄停→音乐全停→会话旗清）——SS 退场族
    ///    已证序「音频停 FUN_6f76ecd0 先于 SetScreen」（E-0126 事实①③）；
    /// 2. **切屏**：既有 [`GlueMgr::set_screen`]（E-0008 状态机：旧屏卸载
    ///    slot54 → 当前屏写）；
    /// 3. **入屏编排**：E-0029 描述符表查目标屏音频槽（24 描述符→17 音频槽
    ///    索引，[`crate::glue::Screens::audio_for`]）→ [`crate::audio::
    ///    AudioDirector::enter_screen`]（会话交接→屏乐→循环帧＝E-0129 事实
    ///    ④⑤⑥ 转录序；SetScreen 体已证音频锚四件见段头）。音频 -1 槽屏
    ///    → 无编排（[`ExtEvent::AudioAbsent`]）；`version/pick/rand` 原样
    ///    透传（DAT_6fb592f0 运行期值未证，调用方承载）。
    ///
    /// 同屏重入（leaving==target）：原版 SetScreen 同屏不卸载（E-0008 同址
    /// 判定沿），音频两侧均跳过；目标未构建 → 先显式错，音频面零副作用。
    pub fn set_screen_with_audio<B: crate::audio::AudioBackend, R: crate::audio::NameResolver>(
        &mut self,
        target: u8,
        aux: u32,
        director: &mut crate::audio::AudioDirector<B, R>,
        screens: &crate::glue::Screens,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> Result<Option<crate::audio::ScreenMusicOutcome>, BuildError> {
        // 目标在场前置门（两步模型：构建→切换；失败零音频副作用）。
        if self.screen(target).is_none() {
            return Err(BuildError::UnimplementedScreen(target));
        }
        let leaving = self.current;
        let transition = leaving != Some(target);
        if transition {
            if let Some(old) = leaving {
                director.leave_screen();
                self.log
                    .push(ScreenEvent::Ext(ExtEvent::AudioLeft { screen: old }));
            }
        }
        self.set_screen(target, aux)?;
        let mut outcome = None;
        if transition {
            match screens.audio_for(target as usize) {
                Some(slot) => {
                    outcome = Some(director.enter_screen(
                        slot.music,
                        slot.loop_frame,
                        version,
                        pick,
                        rand,
                    ));
                    self.log.push(ScreenEvent::Ext(ExtEvent::AudioEntered {
                        screen: target,
                        outcome: outcome.expect("Some 已置"),
                    }));
                }
                None => {
                    self.log
                        .push(ScreenEvent::Ext(ExtEvent::AudioAbsent { screen: target }));
                }
            }
        }
        Ok(outcome)
    }
}

impl From<BuildError> for RouteError {
    fn from(e: BuildError) -> Self {
        match e {
            BuildError::UnimplementedScreen(i) => RouteError::ScreenUnsupported(i),
            // 直切路 switch_to 只出 UnimplementedScreen（目标在场门先行）——
            // 其余变体不可达，显式登记不静默。
            other => {
                unreachable!("DirectSwitch 只经 switch_to（UnimplementedScreen 域）：{other:?}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fdf::cframe::DefNode;

    /// E-0166 ① MainMenu 顶层帧名集（合成树；类型按三元组表）。
    fn main_menu_defs() -> DefNode {
        let frame = |name: &str, kind: &str| DefNode {
            fdf_kind: Some(kind.to_string()),
            name: Some(name.to_string()),
            children: vec![],
        };
        DefNode {
            fdf_kind: None, // 屏根由工厂建；此处子树挂屏根
            name: None,
            children: vec![
                frame("WarCraftIIILogo", "SPRITE"),
                frame("RealmSelect", "FRAME"),
                frame("ControlLayer", "FRAME"),
                frame("SinglePlayerButton", "GLUETEXTBUTTON"),
                frame("BattleNetButton", "GLUETEXTBUTTON"),
                frame("LocalAreaNetworkButton", "GLUETEXTBUTTON"),
                frame("OptionsButton", "GLUETEXTBUTTON"),
                frame("CreditsButton", "GLUETEXTBUTTON"),
                frame("ExitButton", "GLUETEXTBUTTON"),
                frame("RealmSelectOKButton", "GLUETEXTBUTTON"),
                frame("RealmSelectCancelButton", "GLUETEXTBUTTON"),
                frame("RealmButton", "GLUEBUTTON"),
                frame("RealmListContainer", "FRAME"),
            ],
        }
    }

    fn options_defs() -> DefNode {
        let frame = |name: &str, kind: &str| DefNode {
            fdf_kind: Some(kind.to_string()),
            name: Some(name.to_string()),
            children: vec![],
        };
        DefNode {
            fdf_kind: None,
            name: None,
            children: vec![
                frame("GameplayButton", "GLUETEXTBUTTON"),
                frame("VideoButton", "GLUETEXTBUTTON"),
                frame("SoundButton", "GLUETEXTBUTTON"),
                frame("OKButton", "GLUETEXTBUTTON"),
                frame("CancelButton", "GLUETEXTBUTTON"),
            ],
        }
    }

    /// E-0166 ② SP 九按钮（合成树；槽55 表绑定输入）。
    fn single_player_defs() -> DefNode {
        DefNode {
            fdf_kind: None,
            name: None,
            children: [
                "CancelButton",
                "CampaignButton",
                "LoadSavedButton",
                "ViewReplayButton",
                "SkirmishButton",
                "CustomCampaignButton",
                "AddProfileButton",
                "DeleteProfileButton",
                "SelectProfileButton",
            ]
            .iter()
            .map(|n| DefNode {
                fdf_kind: Some("GLUETEXTBUTTON".to_string()),
                name: Some((*n).to_string()),
                children: vec![],
            })
            .collect(),
        }
    }

    /// 工厂链全序：就绪门→惰性解析→构建→槽55 装载（E-0166 MM 表 14 字段域）。
    #[test]
    fn factory_chain_builds_main_menu() {
        let mut m = GlueMgr::new();
        // 门未开 → NotReady（显式，不静默）。
        assert_eq!(
            m.build_screen(2, Some(&main_menu_defs())),
            Err(BuildError::NotReady)
        );
        m.set_ready();
        let root = m.build_screen(2, Some(&main_menu_defs())).expect("MM 构建");
        let built: Vec<&ScreenEvent> = m
            .log
            .iter()
            .filter(|e| matches!(e, ScreenEvent::ScreenBuilt { .. }))
            .collect();
        assert_eq!(built.len(), 1);
        match built[0] {
            ScreenEvent::ScreenBuilt {
                index,
                class,
                controls,
                slot55_bound,
                ..
            } => {
                assert_eq!(*index, 2);
                assert_eq!(*class, "CMainMenu");
                assert_eq!(
                    *controls, 9,
                    "13 子帧中 9 个 GLUE 族走派生表路由（8 GLUETEXTBUTTON+1 GLUEBUTTON）"
                );
                assert_eq!(
                    *slot55_bound, 12,
                    "14 字段行中 CTextFrame/子屏工厂两行合成树外=NameMiss"
                );
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            m.log
                .iter()
                .find(|e| matches!(e, ScreenEvent::LazyBuilderResolved)),
            Some(ScreenEvent::LazyBuilderResolved)
        ));
        // 槽55 字段域：+0x224=SinglePlayerButton（E-0166 ①）。
        let sp = m.arena.find_child("SinglePlayerButton").expect("按钮登记");
        let screen = m.screen(2).unwrap();
        assert_eq!(screen.field_domain.get(0x224), Some(sp));
        assert_eq!(m.arena.body(sp).parent.map(|f| f.0), Some(root));
        // 控件族子帧在册。
        assert_eq!(
            screen.controls.iter().map(|(_, c)| *c).collect::<Vec<_>>(),
            vec![
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUETEXTBUTTON",
                "GLUEBUTTON",
            ]
        );
    }

    /// Title 纯代码屏：无 FDF、无槽55（E-0059/E-0102 事实⑦）。
    #[test]
    fn title_pure_code_screen() {
        let mut m = GlueMgr::new();
        m.set_ready();
        m.build_screen(0, None).expect("Title 无需 FDF");
        let s = m.screen(0).unwrap();
        assert_eq!(s.class, "CTitle");
        assert_eq!(s.field_domain.bound_count(), 0);
        assert!(s.controls.is_empty());
        // 非扩屏段屏显式拒绝（登记沿留；扩屏段后 5=Skirmish 已支持——
        // 本断言改 10=LocalMultiplayerLoad〔无已产品化 case 表，扩屏段外〕）。
        assert_eq!(
            m.build_screen(10, None),
            Err(BuildError::UnimplementedScreen(10))
        );
    }

    /// SetScreen 状态机：卸载旧屏（slot54 形）→ 当前屏写；未构建屏显式错。
    #[test]
    fn set_screen_unloads_and_switches() {
        let mut m = GlueMgr::new();
        m.set_ready();
        m.build_screen(2, Some(&main_menu_defs())).expect("MM");
        m.build_screen(3, Some(&options_defs())).expect("Options");
        assert_eq!(m.current, None, "构造初值 NO_SCREEN 态");
        assert_eq!(m.set_screen(2, 0), Ok(()));
        assert_eq!(m.current, Some(2));
        assert_eq!(m.set_screen(3, 0), Ok(()));
        assert_eq!(m.current, Some(3));
        assert!(m.screen(2).unwrap().unloaded, "旧屏 slot54 卸载位");
        assert!(matches!(
            m.log.last(),
            Some(ScreenEvent::CurrentScreenSet { index: 3 })
        ));
        // 未构建屏 → 显式错（模型两步承载：构建→切换）。
        assert_eq!(m.set_screen(4, 0), Err(BuildError::UnimplementedScreen(4)));
    }

    /// MainMenu 延迟切屏闭环（E-0121 事实②）：写 +0x250=4 → case0x19 消费
    /// → SetScreen(4)；==1 Loading 跳过；==0xf BN 对话框沿留事件。
    #[test]
    fn delayed_screen_roundtrip_main_menu() {
        let mut m = GlueMgr::new();
        m.set_ready();
        m.build_screen(2, Some(&main_menu_defs())).expect("MM");
        m.build_screen(4, Some(&single_player_defs()))
            .expect("SP（首批，E-0166 ② 九按钮）");
        m.set_screen(2, 0).unwrap();
        // case0（SinglePlayerButton）→ 延迟写 4。
        m.request_delayed_main_menu(4).unwrap();
        assert_eq!(
            m.screen(2)
                .unwrap()
                .delayed_value(targets::DELAYED_FIELD_MAIN),
            Some(4)
        );
        // case0x19 消费 → SetScreen([+0x250]) → current=4。
        m.consume_delayed_main_menu().unwrap();
        assert_eq!(m.current, Some(4));
        // ==1：Loading 跳过（载入流自管）。
        m.request_delayed_main_menu(1).unwrap();
        m.consume_delayed_main_menu().unwrap();
        assert_eq!(m.current, Some(4), "==1 不切屏");
        assert!(matches!(
            m.log.last(),
            Some(ScreenEvent::DelayedLoadingSkip { screen: 2 })
        ));
        // ==0xf：BN Gateways 对话框链沿留事件。
        m.request_delayed_main_menu(targets::DELAYED_BNET_GATEWAYS)
            .unwrap();
        m.consume_delayed_main_menu().unwrap();
        assert!(matches!(
            m.log.last(),
            Some(ScreenEvent::DelayedBnetGateways { screen: 2 })
        ));
    }

    /// Options OK→case0x16 消费闭环：清 SUSPEND 前置 + SetScreen([+0x180]=2)。
    #[test]
    fn delayed_options_ok_roundtrip() {
        let mut m = GlueMgr::new();
        m.set_ready();
        m.build_screen(3, Some(&options_defs())).expect("Options");
        m.build_screen(2, Some(&main_menu_defs())).expect("MM");
        m.set_screen(3, 0).unwrap();
        m.write_options_ok_delayed().unwrap();
        assert!(!m.suspend, "OK 流清 SUSPEND 由 case 动作侧（此处未置位）");
        m.consume_delayed_options().unwrap();
        assert!(m.suspend, "case0x16 SUSPEND|=1 前置");
        assert_eq!(m.current, Some(2), "SetScreen([esi+0x180]=2 MainMenu)");
    }

    /// 全局切屏请求（MainMenu case0x16 → DAT_6fb69028=2 → FUN_6f2e2790 形消费）。
    #[test]
    fn global_screen_request() {
        let mut m = GlueMgr::new();
        m.write_global_request(2);
        assert_eq!(m.global_request, Some(2));
        assert!(matches!(
            m.log.last(),
            Some(ScreenEvent::GlobalRequestWritten { value: 2 })
        ));
    }
}
