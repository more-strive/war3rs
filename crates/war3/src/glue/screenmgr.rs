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
//!
//! **未证处不实现**：EDX 辅助参语义（恒 0 观测，未决②）；运行期 GL 呈现
//! （归线二）；24 屏全量构建器；`this+0x100` 构建器装载路径细节（E-0059
//! 未决⑥——模型以槽位字段承载）；OptionsMenu 槽55 字段偏移（E-0166 未对表
//! ——名绑定沿留）；音频实际发声（音频窗消费面，本面只记调用形状）。

use crate::fdf::cframe::{DefNode, FrameArena, FrameId};
use crate::fdf::slot55::{self, FieldDomain};
use crate::glue::{builders, cases, controls, gluemgr, setscreen, vtables};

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
    pub const CURRENT_SCREEN_GLOBAL: usize = crate::glue::gluemgr::CURRENT_SCREEN_GLOBAL_VA as usize;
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

/// 构建器首批四屏（主菜单链面；余 20 屏登记沿留）。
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
    ScreenUnloaded {
        index: u8,
    },
    /// 当前屏写（全局 DAT_6fbba11c 同工位）。
    CurrentScreenSet {
        index: u8,
    },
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
    DelayedConsumed {
        screen: u8,
        value: u32,
    },
    /// 延迟值==1 → Loading 跳过（载入流自管；E-0121 事实②）。
    DelayedLoadingSkip {
        screen: u8,
    },
    /// 延迟值==0xf → Battle.net Gateways 对话框链（沿留：链体不实现）。
    DelayedBnetGateways {
        screen: u8,
    },
    /// SUSPEND 旗标置位（`or [0x6fb662e8],1`）。
    SuspendSet,
    /// 全局切屏请求写（DAT_6fb69028；MainMenu case0x16=2）。
    GlobalRequestWritten {
        value: u32,
    },
}

/// 构建失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    /// 就绪门未开（+0x48&2==0）。
    NotReady,
    /// 非首批屏（余 20 屏登记沿留）。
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
    pub fn build_screen(
        &mut self,
        index: u8,
        defs: Option<&DefNode>,
    ) -> Result<u32, BuildError> {
        self.log.push(ScreenEvent::ReadyGate { ready: self.ready });
        if !self.ready {
            return Err(BuildError::NotReady);
        }
        let Some(info) = builders::builder(index as usize) else {
            return Err(BuildError::UnimplementedScreen(index));
        };
        if !FIRST_BATCH.contains(&index) {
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
        let frame = self.arena.frame_new(
            None,
            0,
            0,
            sv.vtable_va,
            vtable_sub,
            Some(info.frame_def),
        );
        self.arena
            .body_mut(frame)
            .flags_10 = 0;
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
                let kind = self
                    .arena
                    .body(*id)
                    .fdf_kind
                    .clone()
                    .unwrap_or_default();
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
                let events = slot55::bind_table(&mut screen.field_domain, &mut self.arena, table, false);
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
        self.log.push(ScreenEvent::CurrentScreenSet { index: target });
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

    fn consume_delayed_at(
        &mut self,
        index: u8,
        field: u32,
        value: u32,
    ) -> Result<(), BuildError> {
        self.log.push(ScreenEvent::DelayedConsumed {
            screen: index,
            value,
        });
        if value == targets::DELAYED_BNET_GATEWAYS {
            // +0x250==0xf：BN Gateways 对话框链 + bnserver-WAR3.ini 重载
            //（E-0121 case0x19；链体沿留不实现，显式事件登记）。
            self.log.push(ScreenEvent::DelayedBnetGateways { screen: index });
            return Ok(());
        }
        if value == 1 {
            // ==1：Loading 跳过由载入流自管（E-0121 事实②勘误定案）。
            self.log.push(ScreenEvent::DelayedLoadingSkip { screen: index });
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
            screen
                .controls
                .iter()
                .map(|(_, c)| *c)
                .collect::<Vec<_>>(),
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
        // 非首批屏显式拒绝（登记沿留）。
        assert_eq!(
            m.build_screen(5, None),
            Err(BuildError::UnimplementedScreen(5))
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
        assert_eq!(
            m.set_screen(4, 0),
            Err(BuildError::UnimplementedScreen(4))
        );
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
            m.screen(2).unwrap().delayed_value(targets::DELAYED_FIELD_MAIN),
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
        m.request_delayed_main_menu(targets::DELAYED_BNET_GATEWAYS).unwrap();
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
