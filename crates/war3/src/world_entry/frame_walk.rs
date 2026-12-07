//! UI 树逐帧走查派发（E-0313 增补（FXENV-EV6，R153）§A 消费；2026-12-07 FHDRV-W
//! 纯消费写码窗——零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）。
//!
//! # 走查容器体模型（`FUN_6f099210`，157 vt 共享安装槽 9）
//!
//! UI 控件基类逐帧走查体（e94a raw 伪码全形在库；EV6 §A 站窗定谳）：每实例每帧
//! 一次 [`walk_tree`]——
//!
//! 1. **入口门**：体运行条件 `([this+0xb0]&3)==0 || ([this+0xb0]&0x20)==0`
//!    （伪码行逐字在档）；反德摩根＝跳过条件 `&3≠0 ∧ &0x20≠0`——
//!    [`FrameWalkEvent::EntryGateClosed`]，本实例本帧全跳。
//! 2. **主门**：`&4 ∧ &8` 全开才入（门关＝[`FrameWalkEvent::MainGateClosed`]，
//!    取值链/自派发/子链/latch 全跳）。
//! 3. **取值链**（登记形状，零状态效果）：`vt+0xb8`（槽 46）→`vt+0xbc`（槽 47）→
//!    `[this+0xc]` bit3→位通则 `vt+0xc0`（槽 48）；两侧交换块（param_1[2..5]/
//!    param_1[6..9]/param_1[0xb] 与局部互换）＋剪裁推弹（FUN_6f098690/6f78a1d0/
//!    6f0e3980）＝语义判读（剪裁保存/恢复）不落行为。
//! 4. **派发复门**：派发时复读 `&3==0` 才自派发——
//!    **槽 11**（站 0x6f099446＝`mov ecx,edi; ff 52 2c`，三实参
//!    `(*param_1,param_1[1],param_1+6)`；CGameUI=帧宿主 `FUN_6f368480`，产品臂
//!    随派发执行）→**槽 12**（站 0x6f099449/44d；`FUN_6f3681c0` 体未转录＝注册）→
//!    **槽 13**（站 0x6f099450/454；`FUN_6f0a2270` 体未转录＝注册）。
//!    复门关＝三自派发跳、子链照走。
//! 5. **块 dt 递减**：`param_1[1] -= DAT_6fbb9e18`（自派发后、子链前；DAT=显式
//!    输入缺省 0.0，写方沿留；param_1 同块指针逐级级联下传）。
//! 6. **子链递归**：`for (i=[this+0x1c]; 0<i; i=[i+8]) → [i+0xc] 子对象 vt 槽 9`
//!    （站 0x6f09947a；EV6 §A「UI 树逐帧走查闭环」）——子实例=同一走查体
//!    （157 vt 共享），门序逐级重入；子控件槽 11/12/13=类覆写未入档＝仅注册。
//! 7. **首走 latch**：尾段复读 `&0x20==0`→`|=0x20` 持久＋槽 30（vt+0x78）派发
//!    注册（体未转录＝[`FrameWalkEvent::FirstWalkLatch`]）。置位跨帧持久（产品
//!    承载=state 根旗域就地写回）。
//!
//! # 调用语境重锚（②）
//!
//! 帧宿主 `FUN_6f368480` 的调用语境＝本走查体对根实例（CGameUI 单例）槽 11 自派发
//! ＝**非独立入口**（EV5 §A 可达性三通道负结论：仅 `[obj]=0x6f98dcd0→call
//! [obj+0x2c]` 虚表派发）。drive.rs 帧宿主步＝cgameui_present（根实例在场）门内
//! 调 [`FrameWalkState::run`]，槽 11 臂=原帧宿主体（FXHOST-W/R136 面原样：[+0x238]
//! 读→光照读序→环境推进→帧尾清零 0x6f368a51——EV5 §C「清零站只在主支内」＝清零
//! 随臂走，派发不发生帧不清零）。**上游根实例槽 9 派发站＝EV6 §D.1 沿留不造**。
//!
//! # 槽语义表注记接入（③；只注记无臂域不建模）
//!
//! 走查派发槽族＝CGameUI vt 0x6f98dcd0（EV5 §A 表首定谳；常量单源于 world_entry.rs 根）：
//!
//! | 槽 | vt 偏移 | CGameUI 体 | 共享面 | 站 |
//! |---|---------|-----------|--------|----|
//! | 9  | +0x24 | FUN_6f099210（基类走查体） | 157 vt 共享（槽 9=0x6f98dcf4 在集内） | 0x6f09947a（子链递归） |
//! | 11 | +0x2c | FUN_6f368480（帧宿主；引用恰 1＝独占） | —— | 0x6f099446 |
//! | 12 | +0x30 | FUN_6f3681c0（引用恰 1＝独占；体未转录） | —— | 0x6f099449/44d |
//! | 13 | +0x34 | FUN_6f0a2270（引用恰 156＝基类共享；体未转录） | 156 vt | 0x6f099450/454 |
//!
//! 非本族＝光照宿主槽族 {0,1,4,5,7,8}（`FUN_6f18ea90`/`FUN_6f18ec20` 派发带）——
//! 语义表已落 `world_runtime::fx_env::daynight`
//! [`crate::world_runtime::fx_env::daynight::MERGE_WRITE_WRAPPER_SLOT_DISTRIBUTION`]
//! 注记（槽 0=UI 全屏 quad 位／槽 1=Ping 位＝`PingColor`/`PingAttackColor` MiscData
//! 键＋0x28 步长 16 项环形缓冲／槽 4/5=UI 控件位尺寸（0x6f094e00 渲染态施加体）／
//! 槽 7/8=精灵绘制锚点读——R136 EV4-W/U13-W 已落码面）。两族「槽」分立不互混；
//! 本窗零臂域（EV6 §C「只注记不建模」沿守）。

use super::*;

impl FrameWalkState {
    /// 本帧走查（EV6 §A 体全形）：journal 重置→门序→自派发序→块 dt 递减→子链
    /// 递归→首走 latch。`root_arm`＝根实例槽 11 产品臂（CGameUI 帧宿主；仅根挂
    /// ——子控件类槽 11 覆写未入档＝仅注册）。
    pub(super) fn run(&mut self, root_arm: &mut dyn FnMut()) {
        let mut events = std::mem::take(&mut self.journal);
        events.clear();
        let mut block_dt = self.block_dt_seed;
        walk_tree(
            &mut self.root,
            &mut block_dt,
            self.dt_consumed_6fbb9e18,
            0,
            Some(root_arm),
            &mut events,
        );
        self.journal = events;
    }
}

/// 走查体（`FUN_6f099210` 逐实例投影；e94a raw 伪码全形——契约见模块头与
/// world_entry.rs 根 F1–F6 注记）。
///
/// 门序三读全部**复读节点旗域**（引擎=逐站重读 [this+0xb0]；产品取值链零状态
/// ＝同值，复读保形）。`root_arm=Some` 仅深度 0（根=CGameUI）。
fn walk_tree(
    node: &mut FrameWalkNode,
    block_dt: &mut f32,
    dt_consumed: f32,
    depth: usize,
    root_arm: Option<&mut dyn FnMut()>,
    events: &mut Vec<FrameWalkEvent>,
) {
    // 入口门：体运行条件 `(&3)==0 || (&0x20)==0`（e94a raw 伪码行）；跳过=两者全非。
    if node.flags_b0 & WALK_FLAG_STATE_MASK != 0 && node.flags_b0 & WALK_FLAG_LATCH != 0 {
        events.push(FrameWalkEvent::EntryGateClosed);
        return;
    }
    // 主门：`&4 ∧ &8`（门关＝取值链/自派发/子链/latch 全跳——引擎无半跑）。
    if node.flags_b0 & WALK_FLAG_GATE_A == 0 || node.flags_b0 & WALK_FLAG_GATE_B == 0 {
        events.push(FrameWalkEvent::MainGateClosed);
        return;
    }
    // 取值链三站（vt+0xb8/vt+0xbc/vt+0xc0）＝登记形状（体未转录，零状态效果）。
    events.push(FrameWalkEvent::GetterChainRegistered);
    // 派发复门：复读 &3==0 才自派发（站序 0x6f099446→449/44d→450/454）。
    if node.flags_b0 & WALK_FLAG_STATE_MASK == 0 {
        events.push(FrameWalkEvent::Slot11Dispatched);
        if let Some(arm) = root_arm {
            // 槽 11 产品臂＝CGameUI 帧宿主（FUN_6f368480；drive.rs 注入）。
            arm();
        }
        events.push(FrameWalkEvent::Slot12Dispatched);
        events.push(FrameWalkEvent::Slot13Dispatched);
    } else {
        events.push(FrameWalkEvent::DispatchGateClosed);
    }
    // 块 dt 递减（自派发后、子链前；DAT_6fbb9e18=显式输入）。
    let before = *block_dt;
    *block_dt -= dt_consumed;
    events.push(FrameWalkEvent::BlockDtDecremented {
        before,
        after: *block_dt,
    });
    // 子链槽 9 递归（[this+0x1c] 链；子实例=同一走查体，root_arm 只挂根）。
    for (index, child) in node.children.iter_mut().enumerate() {
        events.push(FrameWalkEvent::ChildWalkDispatched {
            depth: depth + 1,
            index,
        });
        walk_tree(child, block_dt, dt_consumed, depth + 1, None, events);
    }
    // 首走 latch：尾段复读 &0x20==0→|=0x20 持久＋槽 30 注册（体未转录）。
    if node.flags_b0 & WALK_FLAG_LATCH == 0 {
        node.flags_b0 |= WALK_FLAG_LATCH;
        events.push(FrameWalkEvent::FirstWalkLatch {
            slot30_registered: true,
        });
    }
}

impl WorldEntryChain {
    /// 走查状态显式输入面（根旗域/子链/块 dt 递减全局——缺省=约定投影，见
    /// [`FrameWalkState`] 文档）。
    pub fn frame_walk_state(&mut self) -> &mut FrameWalkState {
        &mut self.frame_walk
    }

    /// 最近一次 `frame` 的走查 journal 投影（未驱动/门关帧=空或门事件；每帧
    /// 整体替换）。
    pub fn frame_walk_journal(&self) -> &[FrameWalkEvent] {
        &self.frame_walk.journal
    }
}
