//! ①定位：UI 树逐帧 CPU 走查体 `FUN_6f099210`（CWorldFrameWar3 vt 0x6f98dcd0 槽 9，
//! 157 vt 共享安装）的产品模型——门序/取值链/翻转与矩形 A/B 交换/剪裁推弹/
//! 槽 11 三实参/块分数递减/子链递归/首走 latch。2026-12-08 FHDRV-W 追补窗
//! （CPU 帧走查合同；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）。
//!
//! ②证据锚：E-0313 增补（FXENV-EV2，R171）§C（交换块与剪裁站）/§D（DAT_6fbb9e18
//! 写方）/§F（p2→[+0x13c] 链）；增补（FXENV-EV3，R174）§E（取景体）/§F（视口写方）/
//! §I（FUN_6f098c20）/§J（遍历实参=p1）＋§K/§L 勘误未决。原件
//! `evidence/raw/out-20261111025442-e94a-event-up1m.json` items[7]（FUN_6f099210
//! 伪码全形）；摘要 `evidence/summaries/e0313g-fhdrv-ev2-static.txt` §2/§10、
//! `e0313h-fhdrv-ev3-static.txt` §5/§6/§8/§9。
//!
//! ③机械/语义转录：机读面＝伪码行 33-173 逐句（门序/交换块/推弹/派发/递减/子链/
//! 回存/latch）；站窗＝0x6f09925c/272（取值链 46/47）、0x6f0992d5/db↔5ca/d0（基 A
//! 全局换出/换回）、0x6f099342/377/3d7（推栈三 call）、0x6f0994d6/541/5a6（弹栈三
//! call）、0x6f099427..446（槽 11 实参装载序 p2→p3→p1）、0x6f099460（分数递减）、
//! 0x6f09947a（子链槽 9）、0x6f0995e8/5f0（latch＋槽 30）。钉值机械引用：
//! 0.8f＝0x3F4CCCCD@0x6f97b49c、0.6f＝0x3F19999A@0x6f97b498、门零＝0x6f950d84
//! （FPS 恰 0 早退保留预置 u=0.0/v=1.0；NaN 落体）。FUN_6f78a1d0 列主序：
//! out[0]=in[0]/0.8、out[1]=in[1]/0.6、out[2]=in[2]/0.8、out[3]=in[3]/0.6，
//! 入参 staging=[param_1[3],param_1[2],param_1[5],param_1[4]]（伪码行 81-84），
//! 故视口内存序 (9e28,9e2c,9e30,9e34)=[x0/0.8,y0/0.6,x1/0.8,y1/0.6]。
//!
//! ④未决/UNPROVEN 边界：
//! - 根宿主安装（上游根实例槽 9 派发站）＝EV6 §D.1 沿留不造；产品在
//!   cgameui_present 门内直接入走查体，帧数据块=显式输入。
//! - p1 派生 dtime 在帧宿主内的来源 `[+0x23c]` 读站/写方未录（U-FH-4 邻域）；
//!   子件遍历实参=p1（EV3 §J）按合同落账，运行期取值不主张。
//! - 负分数 `param_1[1]` 的插值消费者（FUN_6f0a27a0 族读者）未逐句＝只落
//!   `[+0x13c]` 写入事实，消费语义不建模。
//! - 0.8/0.6 除数的几何理据未证＝纯钉值换算；槽 46/47/48 三 callee 体未转录，
//!   返回与否以显式输入 `boundary_rect`/`inner_rect`/`flip_bit_c` 表达。
//! - 勘误登记：`FUN_6f098c20`（EV3 §I/§8）＝全树逐节点递归计数体
//!   （`inc [edi]` 逐节点、dt 浮点透传），**非帧时差测量**；析构通道
//!   `FUN_6f361130`（wf vt slot1 向量删除析构）／`FUN_6f3602f0`（wf 析构核；
//!   0x6f36031b 为析构 vt-set 非构造）＝调用场景未闭合，只登记不接臂。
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

/// 走查体上下文（块指针/时基/视口/基 A/帧宿主落账/journal——同一帧单份）。
struct WalkCtx<'a> {
    block: &'a mut FrameWalkBlock,
    clip: ClipTimeSources,
    viewport: &'a mut [f32; 4],
    base_a: &'a mut [u32; 2],
    frame_host: &'a mut FrameHostFrameData,
    events: Vec<FrameWalkEvent>,
}

impl FrameWalkState {
    /// 本帧走查（伪码行 33-173）：journal 重置→入口门→取值链→主门→翻转/A/B
    /// 交换＋剪裁推栈→槽 11/12/13 自派发→分数递减→子链递归→B/A 回存＋弹栈→
    /// 翻转回存→首走 latch。`root_arm`＝根实例槽 11 产品臂（CGameUI 帧宿主；
    /// 仅根挂——子控件类槽 11 覆写未入档＝仅注册），接收三实参快照。
    pub(super) fn run(&mut self, root_arm: &mut dyn FnMut(Slot11Params)) {
        let mut ctx = WalkCtx {
            block: &mut self.block,
            clip: self.clip_time,
            viewport: &mut self.viewport_6fbb9e28,
            base_a: &mut self.base_a_globals,
            frame_host: &mut self.frame_host,
            events: std::mem::take(&mut self.journal),
        };
        ctx.events.clear();
        walk_tree(
            &mut self.root,
            &mut ctx,
            self.dt_consumed_6fbb9e18,
            0,
            Some(root_arm),
        );
        self.journal = ctx.events;
    }
}

/// 剪裁带 FUN_6f098690（`u=[this+0x70]*fps`、`v=([this+0x6c]+[this+0x70])*fps`）。
/// FPS 轨恰 0.0＝等值早退（伪码站 0x6f0986a6 `jnp 0x6f0986cd`）保留调用方预置
/// `(0.0, 1.0)`；NaN 无序不跳＝落体算 NaN。
fn clip_band(clip: &ClipTimeSources) -> (f32, f32) {
    if clip.fps_track_1c == 0.0 {
        return (0.0, 1.0);
    }
    let u = clip.clip_offset_70 * clip.fps_track_1c;
    let v = (clip.clip_base_6c + clip.clip_offset_70) * clip.fps_track_1c;
    (u, v)
}

/// FUN_6f78a1d0：staging `[param_1[3],param_1[2],param_1[5],param_1[4]]` 逐项
/// `/0.8`（x）或 `/0.6`（y）落视口内存序 `[x0/0.8, y0/0.6, x1/0.8, y1/0.6]`
/// （块矩形 A 帧数据序 `[y0,x0,y1,x1]`）。
fn viewport_quad(rect_a: [f32; 4]) -> [f32; 4] {
    let [y0, x0, y1, x1] = rect_a;
    [
        x0 / VIEWPORT_RECT_X_DIVISOR,
        y0 / VIEWPORT_RECT_Y_DIVISOR,
        x1 / VIEWPORT_RECT_X_DIVISOR,
        y1 / VIEWPORT_RECT_Y_DIVISOR,
    ]
}

/// 走查体（`FUN_6f099210` 逐实例投影，伪码行 33-173 站序；契约见模块头）。
///
/// 门序三读全部**复读节点旗域**（引擎=逐站重读 [this+0xb0]；产品取值链零状态
/// ＝同值，复读保形）。`root_arm=Some` 仅深度 0（根=CGameUI）。
fn walk_tree(
    node: &mut FrameWalkNode,
    ctx: &mut WalkCtx<'_>,
    dt_consumed: f32,
    depth: usize,
    mut root_arm: Option<&mut dyn FnMut(Slot11Params)>,
) {
    // 入口门：体运行条件 `(&3)==0 || (&0x20)==0`（伪码行 33）；跳过=两者全非。
    if node.flags_b0 & WALK_FLAG_STATE_MASK != 0 && node.flags_b0 & WALK_FLAG_LATCH != 0 {
        ctx.events.push(FrameWalkEvent::EntryGateClosed);
        return;
    }
    // 取值链（伪码行 44-48，主门之前）：槽 46 出参矩形→槽 47 出参矩形→
    // [this+0xc] bit3。callee 体未转录＝返回值以显式输入落节点。
    ctx.events.push(FrameWalkEvent::GetterChainRegistered);
    // 主门：`&4 ∧ &8`（伪码行 49；门关＝交换块/自派发/子链/latch 全跳）。
    if node.flags_b0 & WALK_FLAG_GATE_A == 0 || node.flags_b0 & WALK_FLAG_GATE_B == 0 {
        ctx.events.push(FrameWalkEvent::MainGateClosed);
        return;
    }
    // 翻转支（行 50-60）：param_1[0xb]↔node 位值＋基 A 全局换出（槽 48 桩零写
    // ＝换入零初局部；尾段行 163-169 换回）。
    let mut flip_saved: Option<(u32, [u32; 2])> = None;
    if node.flip_bit_c {
        let saved_2c = ctx.block.flip_2c;
        ctx.block.flip_2c = 1;
        let saved_globals = *ctx.base_a;
        *ctx.base_a = [0, 0];
        ctx.events.push(FrameWalkEvent::FlipStateEntered {
            node_flip: 1,
            saved_2c,
        });
        flip_saved = Some((saved_2c, saved_globals));
    }
    // 矩形 A 支（行 61-88）：槽 46 出参换入 param_1[2..6]→剪裁推栈
    // （FUN_6f098690 时基→FUN_6f78a1d0 视口→FUN_6f0e3980 六实参）。
    let mut a_saved: Option<[f32; 4]> = None;
    if let Some(rect) = node.boundary_rect {
        let saved = ctx.block.rect_a;
        ctx.block.rect_a = rect;
        ctx.events
            .push(FrameWalkEvent::RectABoundarySwappedIn { rect });
        let (u, v) = clip_band(&ctx.clip);
        let viewport = viewport_quad(ctx.block.rect_a);
        *ctx.viewport = viewport;
        let args = [
            viewport[0],
            viewport[2],
            viewport[1],
            viewport[3],
            1.0 - v,
            1.0 - u,
        ];
        ctx.events.push(FrameWalkEvent::ClipPushed {
            u,
            v,
            viewport,
            args,
        });
        a_saved = Some(saved);
    }
    // 矩形 B 支（行 89-106）：槽 47 出参换入 param_1[6..10]。
    let mut b_saved: Option<[f32; 4]> = None;
    if let Some(rect) = node.inner_rect {
        let saved = ctx.block.rect_b;
        ctx.block.rect_b = rect;
        ctx.events
            .push(FrameWalkEvent::RectBInnerSwappedIn { rect });
        b_saved = Some(saved);
    }
    // 派发复门（行 107-111）：复读 &3==0 才自派发；槽 11 三实参＝
    // (*param_1, param_1[1], param_1+6) 的当前值快照。
    if node.flags_b0 & WALK_FLAG_STATE_MASK == 0 {
        let params = Slot11Params {
            dt_p1: ctx.block.dt_p1,
            fraction_p2: ctx.block.fraction_p2,
            rect_b_p3: ctx.block.rect_b,
        };
        ctx.events.push(FrameWalkEvent::Slot11Dispatched {
            dt_p1: params.dt_p1,
            fraction_p2: params.fraction_p2,
            rect_b_p3: params.rect_b_p3,
        });
        if let Some(arm) = root_arm.take() {
            // 帧宿主 FUN_6f0a2300 尾段（EV3 §9）：p2→[+0x13c]（站 0x6f0a2324）、
            // p3 四值→[+0x12c]（站 0x6f0a2330）、子件遍历实参=p1。
            ctx.frame_host.fraction_13c = params.fraction_p2;
            ctx.frame_host.inner_rect_12c = params.rect_b_p3;
            ctx.frame_host.traversal_p1 = params.dt_p1;
            arm(params);
        }
        ctx.events.push(FrameWalkEvent::Slot12Dispatched);
        ctx.events.push(FrameWalkEvent::Slot13Dispatched);
    } else {
        ctx.events.push(FrameWalkEvent::DispatchGateClosed);
    }
    // 块分数递减（行 112；自派发后、子链前，DAT_6fbb9e18=显式输入）。
    let before = ctx.block.fraction_p2;
    ctx.block.fraction_p2 = before - dt_consumed;
    ctx.events.push(FrameWalkEvent::BlockDtDecremented {
        before,
        after: ctx.block.fraction_p2,
    });
    // 子链槽 9 递归（行 113-115；[this+0x1c] 链、节点 +0xc 子对象，实参=同一块）。
    for (index, child) in node.children.iter_mut().enumerate() {
        ctx.events.push(FrameWalkEvent::ChildWalkDispatched {
            depth: depth + 1,
            index,
        });
        walk_tree(child, ctx, dt_consumed, depth + 1, None);
    }
    // 矩形 B 回存（行 116-137）。
    if let Some(saved) = b_saved {
        ctx.block.rect_b = saved;
        ctx.events
            .push(FrameWalkEvent::RectBInnerRestored { rect: saved });
    }
    // 矩形 A 回存＋视口重算＋非退化门弹栈（行 138-160）：门
    // `y0<=y1 ∧ y1≠y0 ∧ x0<=x1 ∧ x1≠x0` 全开才 FUN_6f0e3980(视口…,0,1.0)。
    if let Some(saved) = a_saved {
        ctx.block.rect_a = saved;
        ctx.events
            .push(FrameWalkEvent::RectABoundaryRestored { rect: saved });
        let viewport = viewport_quad(ctx.block.rect_a);
        *ctx.viewport = viewport;
        let a = ctx.block.rect_a;
        let nondegenerate = a[0] <= a[2] && a[2] != a[0] && a[1] <= a[3] && a[3] != a[1];
        if nondegenerate {
            let args = [viewport[0], viewport[2], viewport[1], viewport[3], 0.0, 1.0];
            ctx.events
                .push(FrameWalkEvent::ClipPopped { viewport, args });
        } else {
            ctx.events
                .push(FrameWalkEvent::ClipPopSuppressedDegenerate { rect: a });
        }
    }
    // 翻转回存（行 161-169）：基 A 全局换回＋param_1[0xb]=local_2c。
    if let Some((saved_2c, saved_globals)) = flip_saved {
        *ctx.base_a = saved_globals;
        ctx.block.flip_2c = saved_2c;
        ctx.events
            .push(FrameWalkEvent::FlipStateRestored { value_2c: saved_2c });
    }
    // 首走 latch（行 170-173）：尾段复读 &0x20==0→|=0x20 持久＋槽 30 注册。
    if node.flags_b0 & WALK_FLAG_LATCH == 0 {
        node.flags_b0 |= WALK_FLAG_LATCH;
        ctx.events.push(FrameWalkEvent::FirstWalkLatch {
            slot30_registered: true,
        });
    }
}

impl WorldEntryChain {
    /// 走查状态显式输入面（根旗域/子链/帧数据块/剪裁时基——缺省=约定投影，
    /// 见 [`FrameWalkState`] 文档）。
    pub fn frame_walk_state(&mut self) -> &mut FrameWalkState {
        &mut self.frame_walk
    }

    /// 最近一次 `frame` 的走查 journal 投影（未驱动/门关帧=空或门事件；每帧
    /// 整体替换）。
    pub fn frame_walk_journal(&self) -> &[FrameWalkEvent] {
        &self.frame_walk.journal
    }
}
