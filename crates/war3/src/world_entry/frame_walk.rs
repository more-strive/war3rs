//! ①定位：UI 树逐帧 CPU 走查体 `FUN_6f099210`（CWorldFrameWar3 vt 0x6f98dcd0 槽 9，
//! 157 vt 共享安装）的产品模型——门序/取值链/翻转与矩形 A/B 交换/剪裁推弹/
//! 槽 11 三实参/块分数递减/子链递归/首走 latch。2026-12-08 FHDRV-W 追补窗
//! （CPU 帧走查合同；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）。
//!
//! ②证据锚：E-0313 增补（FXENV-EV2，R171）§C（交换块与剪裁站）/§D（DAT_6fbb9e18
//! 写方）/§F（p2→[+0x13c] 链）；增补（FXENV-EV3，R174）§E（取景体）/§F（视口写方）/
//! §I（FUN_6f098c20）/§J（遍历实参=p1）＋§K/§L 勘误未决；增补（FHDRV-EV5，R203）
//! §A（[+0x23c] 写方链闭合＝帧头取出清零随帧宿主体走）/§B（负分数死参定谳）/
//! §D（槽 46/47 callee 行为语义）/§E（析构通道带界负结论）/§F（根派发站归属）。
//! 原件 `evidence/raw/out-20261111025442-e94a-event-up1m.json` items[7]
//! （FUN_6f099210 伪码全形）；摘要 `evidence/summaries/e0313g-fhdrv-ev2-static.txt`
//! §2/§10、`e0313h-fhdrv-ev3-static.txt` §5/§6/§8/§9、
//! `e0313k-fhdrv-ev4-static.txt` §1–§6。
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
//! ④未决/UNPROVEN 边界（2026-12-09 FHDRV-W3 消费窗按 FHDRV-EV5 升级）：
//! - 根派发站归属定谳（EV6 §D.1 沿留收窄→FHDRV-EV5 §F）：上游根实例槽 9 派发站
//!   ＝0x6f09bf29∈**FUN_6f09be30 帧率刷新回调**（层回调；注册链全闭合＝FUN_6f09a430
//!   总装〔E8 caller 恰 1＝0x6f02840e∈glue 初始化带〕→push 0x6f09be30→
//!   FUN_6f1759d0(1.0f,0,FUN_6f09be30,&DAT_6fbb9e20) CILayer 层插入）；**根实例
//!   ＝become-root 全局 [0x6fbb9d88]**（写站恰 2·setter FUN_6f09c9f0＝旧 [vt+0x74]
//!   slot29 停用→写→新 [vt+0x70] slot28 激活→清 9e18；slot6 包装 0x6f09ca30＝
//!   挂接必经虚派发；wf 可为根字节面＝slot6 同包装＋slot28/29 两 vt 同值）。产品
//!   在 cgameui_present 门内直接入走查体（不造根派发站＝EV6 §D.1 先例维持）；
//!   **become-root 挂接站（slot6 虚派发）静态未定位＝带界维持、两模型账面沿留**
//!   （根=wf 直挂说〔构造唯一性＋slot11/12 引用恰 1〕vs 根=渲染根+子链说〔EV3 §B
//!   桥接未逐〕；FHDRV-EV6 §A 升级＝全量站枚举形：全 .text `call [reg+0x18]` 恰 499
//!   ＋`jmp [reg+0x18]` 恰 77 站、接收者三分类〔[x+0x3bc] wf 装载配对 0／
//!   [0x6fbb9d88] 根读配对 0／[x+0x1b4] 模式族 8 站＝E-0335 Q1 五容器 7 锚站＝查询
//!   非 become-root，排除〕、wrapper 引用面纯虚表〔.rdata 157 站全 slot6；E8/E9/
//!   .text imm 零〕；**wrapper FUN_6f09ca30 语义定谳＝slot6(this,arg)：arg≠0→
//!   become-root(this)；arg==0→现根==this 则清根否则无操作**〔setter 首站旧≠根门
//!   早退〕；锚=[`attach_site`]，不接线）；帧数据块 p1/p2 写方
//!   ＝FUN_6f09be30 层回调站 0x6f09be4a/0x6f09be5a movups（摘要 §3d 写站恰 2，
//!   上游载荷源沿留）。
//! - p1 派生 dtime 链式承载（U-FH-4 闭＝FHDRV-EV5 §A）：帧宿主 dtime＝帧头取出
//!   清零的 `[wf+0x23c]`（0x6f3684af 取出／0x6f3684ce 清零；deposit 写方=
//!   FUN_6f3617d0 累加存入体←AsyncIdleTick handler FUN_6f34d3d0）＝施加体 p1
//!   （EV2 §F 字节窗 `movss [esp],xmm1`）；**非槽 11 p1**（param_1[0]=block.dt_p1
//!   显式输入沿守）；产品落 `FrameHostFrameData.traversal_p1`（见 frame.rs 契约
//!   型档面）。[wf+0x390] AsyncIdle 累计钟已接线（FHDRV-EV6 §B＝C-EV6-1：
//!   [`FrameHostGateState::head_advance_clock_390`]，帧头与 [+0x380] 双累加——
//!   frame_host_gate 模块）；显式时间槽 [0x6fbe3d70]（精灵显式时钟域）不接线＝
//!   沿留登记。
//! - 站参承载注记（FHDRV-EV6 §C＝C-EV6-2）：dt23c 暂存 [ebp-0x78]（0x6f3684c9）＝
//!   全部站参值源——⑤⑫⑯三站（`FUN_6f184f00` 透传形 29 B：vt+0xc、栈
//!   (dt,inner,flag) 重排）／⑰三体（(wf|+0x254|+0x1a0, dt23c)）／⑳带三臂门序（环臂
//!   ／[+0x3ac] bit1→[+0x588]／[+0x58c]≠0→`FUN_6f0caa90(精灵,dt23c,inner,0)`）／㉒
//!   `FUN_6f369370(wf,(dt23c,&inner))`＋`FUN_6f0a2aa0/2ae0(0,0,dt23c)`；⑬⑭站参＝
//!   [+0x238] 分野。产品消费臂未建（渲染提交/带体域）＝只承载注记不造码（站序
//!   注记在 drive.rs 臂体）。
//! - 负分数 `param_1[1]` 消费定谳（EV5 §B 死参）：FUN_6f0a27a0 链＝渲染变换承载
//!   （居中矩形×0.5f 中点＋基 A 偏移平移＋FUN_6f0e3970 锚），**负分数零算术参与**
//!   （FUN_6f190000 死栈参＝读入即弃；EV3 §J 闭）；邻域读者 0x6f094a00/0x6f094be0
//!   分数真传（深体沿留）；产品只落 `[+0x13c]` 写入事实＋死参档面，不建模渲染
//!   变换（traversal 承载不改）。
//! - 0.8/0.6 除数理据升级（EV5 §C）＝UI 布局空间↔os/设备空间的**固定逐轴互逆
//!   常数**（.rdata [0x6f97b498/9c] 字面量；FUN_6f78a1d0/FUN_6f78a2d0 互逆对·
//!   比值 4:3）；槽 46/47 callee 行为语义转录（EV5 §D）＝`boundary_rect` 合成形
//!   ／`inner_rect` 尺寸形见契约型档面，显式输入承载不变。
//! - 勘误登记：`FUN_6f098c20`（EV3 §I/§8）＝全树逐节点递归计数体
//!   （`inc [edi]` 逐节点、dt 浮点透传），**非帧时差测量**；析构通道
//!   `FUN_6f361130`（wf vt slot1 向量删除析构）／`FUN_6f3602f0`（wf 析构核；
//!   0x6f36031b 为析构 vt-set 非构造）＝**带界负结论**（FHDRV-EV5 §E：五通道
//!   ——FUN_6f361130 E8/imm 零、FUN_6f3602f0 仅包装自站、CGameUI 析构核字节域
//!   0x3bc disp 零、CGameUI slot1 dtor 零触发、全 .text `call [reg+4]` 回窗配对
//!   唯一命中误报证否）＝**显式静态触发站零，维持只登记不接臂**（触发场景=
//!   运行期/数据引用面沿留）；`FUN_6f0a2300`＝**共享施加体非帧宿主私体**（E8
//!   callers 恰 16·体内零析构触点·this=wf 勘误落定）。
//!
//! # 调用语境重锚（②）
//!
//! 帧宿主 `FUN_6f368480` 的调用语境＝本走查体对根实例（CGameUI 单例）槽 11 自派发
//! ＝**非独立入口**（EV5 §A 可达性三通道负结论：仅 `[obj]=0x6f98dcd0→call
//! [obj+0x2c]` 虚表派发；上游归属＝FUN_6f09be30 层回调根派发站，见 ④未决）。
//! drive.rs 帧宿主步＝cgameui_present（根实例在场）门内调 [`FrameWalkState::run`]，
//! 槽 11 臂=原帧宿主体（FXHOST-W/R136 面原样：光照读序→场景同步→环境推进）；
//! 帧头取出清零（[+0x23c]→dt23c＝施加体 p1）与 [+0x238] 中段读/帧尾清零
//! 0x6f368a51 在根派发站内随体走（EV5 §C「清零站只在主支内」＝派发不发生帧
//! 不清零）；3 秒门域四槽同随派发走（帧头 `[+0x390]`→`[+0x380]` 双累加在施加体
//! 尾段落账之前＝主支门前、⑱ 复位三连在臂体返回后与 ㉔ 清零之前——FHDRV-EV6
//! §B＝C-EV6-1，frame_host_gate 模块）。**上游根实例槽 9 派发站＝EV6 §D.1 沿留
//! 不造**。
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

/// become-root 挂接站（slot6 虚派发）登记面锚（E-0313 增补（FHDRV-EV6）§A＝
/// C-EV6-3；摘要 `evidence/summaries/e0313l-fhdrv-ev6-static.txt` §1 机械锁）。
/// **只登记不接线**：挂接站静态未定位（带界维持）、两模型账面沿留——见模块头 ④。
#[allow(dead_code)] // 锚表=文档面
pub mod attach_site {
    /// slot6 包装体（32 B）。
    pub const FN_SLOT6_WRAPPER: u32 = 0x6f09_ca30;
    /// 包装体体长。
    pub const SLOT6_WRAPPER_BODY_BYTES: usize = 32;
    /// 根 setter（51 B）。
    pub const FN_ROOT_SETTER: u32 = 0x6f09_c9f0;
    /// 根 setter 体长。
    pub const ROOT_SETTER_BODY_BYTES: usize = 51;
    /// become-root 全局根槽。
    pub const DAT_ROOT: u32 = 0x6fbb_9d88;
    /// 根槽唯一写站（`mov [0x6fbb9d88],esi` @0x6f09ca06）。
    pub const SITE_ROOT_WRITE: u32 = 0x6f09_ca06;
    /// setter 唯一 E8 caller（包装体站）。
    pub const ROOT_SETTER_E8_CALLER: u32 = 0x6f09_ca47;
    /// 全 .text `call [reg+0x18]` 权威解码站数。
    pub const TEXT_CALL_SLOT6_SITES: usize = 499;
    /// 全 .text `jmp [reg+0x18]` 站数。
    pub const TEXT_JMP_SLOT6_SITES: usize = 77;
    /// .rdata dword 引用站数（全 slot6）。
    pub const RDATA_DWORD_SITES: usize = 157;
    /// 其中 COL 回溯达槽位 6 的站数（余 27＝回溯未达）。
    pub const RDATA_SLOT6_SITES: usize = 130;
    /// 接收者分类：`[x+0x1b4]` 模式族域站。
    pub const MODE_FAMILY_SITES: usize = 8;
    /// 接收者分类：`[x+0x3bc]` wf 装载配对站（零）。
    pub const WF_PAIR_SITES: usize = 0;
    /// 接收者分类：`[0x6fbb9d88]` 根读配对站（零）。
    pub const ROOT_READ_PAIR_SITES: usize = 0;
    /// wf vt slot6 站（值=包装体）。
    pub const WF_VT_SLOT6_SITE: u32 = 0x6f98_dce8;
    /// 渲染根 CLayer vt slot6 站（值=包装体）。
    pub const CLAYER_VT_SLOT6_SITE: u32 = 0x6f95_a5d8;

    /// §1 字节钉（12 条；`[pin] 站址 = 字节` 逐条照录摘要 1a/1b/1c）。
    pub const ATTACH_BYTE_PINS: [(u32, &str); 12] = [
        (0x6f09_ca33, "837d0800"),
        (0x6f09_ca37, "750e"),
        (0x6f09_ca39, "a1889dbb6f"),
        (0x6f09_ca40, "3bc10f44c2"),
        (0x6f09_ca47, "e8a4ffffff"),
        (0x6f09_c9f3, "8b0d889dbb6f"),
        (0x6f09_ca03, "ff5074"),
        (0x6f09_ca06, "8935889dbb6f"),
        (0x6f09_ca14, "ff5070"),
        (0x6f09_ca17, "c705189ebb6f00000000"),
        (0x6f98_dce8, "30ca096f"),
        (0x6f95_a5d8, "30ca096f"),
    ];
}

/// 走查体上下文（块指针/时基/视口/基 A/帧宿主落账/门域四槽/闲置累加器域/
/// journal——同一帧单份）。`idle_ui`＝CGameUI 闲置累加器域（tick_consumers 单一源）：
/// 根槽 11 派发站内做帧头取出清零（[+0x23c]→dt23c，FHDRV-EV5 §A）与
/// [+0x238] 中段读/帧尾清零——两站随帧宿主体走（派发不发生帧不清零）。`gate`＝
/// 帧宿主 3 秒门域四槽（帧头双累加与 ⑱ 复位在本站内、⑥⑧⑩ 经臂闭包第三参——
/// FHDRV-EV6 §B）。
struct WalkCtx<'a> {
    block: &'a mut FrameWalkBlock,
    clip: ClipTimeSources,
    viewport: &'a mut [f32; 4],
    base_a: &'a mut [u32; 2],
    frame_host: &'a mut FrameHostFrameData,
    gate: &'a mut FrameHostGateState,
    idle_ui: &'a mut crate::tick_consumers::IdleUi,
    events: Vec<FrameWalkEvent>,
}

impl FrameWalkState {
    /// 本帧走查（伪码行 33-173）：journal 重置→入口门→取值链→主门→翻转/A/B
    /// 交换＋剪裁推栈→槽 11/12/13 自派发→分数递减→子链递归→B/A 回存＋弹栈→
    /// 翻转回存→首走 latch。`idle_ui`＝CGameUI 闲置累加器域（帧头取出清零与
    /// [+0x238] 读/清随根派发走，见 [`WalkCtx`]）。`root_arm`＝根实例槽 11
    /// 产品臂（CGameUI 帧宿主；仅根挂——子控件类槽 11 覆写未入档＝仅注册），
    /// 接收三实参快照、臂体中段读数（[+0x238]＝IdleTick 载荷累计）与门域四槽
    /// 引用（⑥/⑧/⑩ 站在臂体内；FHDRV-EV6 §B）。
    pub(super) fn run(
        &mut self,
        idle_ui: &mut crate::tick_consumers::IdleUi,
        root_arm: &mut dyn FnMut(Slot11Params, f32, &mut FrameHostGateState),
    ) {
        self.gate.begin_frame();
        let mut ctx = WalkCtx {
            block: &mut self.block,
            clip: self.clip_time,
            viewport: &mut self.viewport_6fbb9e28,
            base_a: &mut self.base_a_globals,
            frame_host: &mut self.frame_host,
            gate: &mut self.gate,
            idle_ui,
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
pub(crate) fn viewport_quad(rect_a: [f32; 4]) -> [f32; 4] {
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
    mut root_arm: Option<&mut dyn FnMut(Slot11Params, f32, &mut FrameHostGateState)>,
) {
    // 入口门：体运行条件 `(&3)==0 || (&0x20)==0`（伪码行 33）；跳过=两者全非。
    if node.flags_b0 & WALK_FLAG_STATE_MASK != 0 && node.flags_b0 & WALK_FLAG_LATCH != 0 {
        ctx.events.push(FrameWalkEvent::EntryGateClosed);
        return;
    }
    // 取值链（伪码行 44-48，主门之前）：槽 46 出参矩形→槽 47 出参矩形→
    // [this+0xc] bit3。callee 行为语义（FHDRV-EV5 §D 转录定谳）＝slot46
    // bit3 置支「子查询∪rectB 四分量 max 合并＋rectA (y0,x0) 偏移」合成形
    // （旗域 bit2(0x4)＝查询有效性写）／slot47 bit3 置支尺寸形转换 (0,0,w,h)
    // （旗域 bit3(0x8)＝有效性写）——返回与否以显式输入落节点（产品零 callee
    // 臂域）。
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
    // 矩形 B 支（行 89-106）：槽 47 出参换入 param_1[6..10]。slot47 出参=
    // **尺寸形** (0,0,w,h)（FHDRV-EV5 §D：bit3 置支＝slot46 出参矩形取负平移——
    // 行 90-107 交换的入参为尺寸形，非绝对矩形；显式输入承载不变）。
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
            // 帧宿主帧头取出清零（FHDRV-EV5 §A 写方链闭合，C-EV5-1）：
            // 0x6f3684af `movss xmm1,[esi+0x23c]` 取出→dt23c／0x6f3684ce
            // `mov dword [esi+0x23c],0` 清零——deposit 侧
            // tick_consumers::IdleUi::on_async_idle（FUN_6f3617d0 累加存入体
            // 形）累计的本帧值随帧宿主体走（派发不发生帧不清零，与 [+0x238]
            // 帧尾清零随臂走同族口径）。
            let dt23c = std::mem::take(&mut ctx.idle_ui.async_secs_23c);
            // 帧头双累加（FHDRV-EV6 §B＝C-EV6-1；主支门 FUN_6f0a2300 之前＝每次槽
            // 11 派发必走）：[+0x390] += dt23c（0x6f3684ba/c5/d8）先于 [+0x380] +=
            // dt23c（0x6f368548/552/557/55f）——两槽同一 dt23c 值源（暂存
            // [ebp-0x78]）。
            ctx.gate.head_advance_clock_390(dt23c);
            ctx.gate.head_advance_acc_380(dt23c);
            // 帧宿主 FUN_6f0a2300 尾段（EV3 §9）：p2→[+0x13c]（站 0x6f0a2324）、
            // p3 四值→[+0x12c]（站 0x6f0a2330）；子件遍历实参 p1＝dt23c（EV2 §F
            // 字节窗 `movss [esp],xmm1`＝[wf+0x23c] 派生——**非槽 11 p1**
            // （param_1[0]＝block.dt_p1 显式输入沿守）；EV3 §H「p1＝dt 值非负
            // 分数」＋EV5 §B 死参定谳＝负分数零算术参与，traversal 承载只记录
            // 不建模（C-EV5-1/2））。
            ctx.frame_host.fraction_13c = params.fraction_p2;
            ctx.frame_host.inner_rect_12c = params.rect_b_p3;
            ctx.frame_host.traversal_p1 = dt23c;
            // 臂体中段读 [+0x238]（引擎=⑬站 @0x6f368892 实参；帧尾清零前无
            // 第二写源＝派发时刻读数同值承载）＋臂体后帧尾清零（0x6f368a51
            // 直写，随臂走）。门域四槽经第三参入臂（⑥/⑧/⑩ 站在臂体内）。
            let idle_dt = ctx.idle_ui.idle_secs_238;
            arm(params, idle_dt, &mut *ctx.gate);
            // ⑱ 复位三连（FHDRV-EV6 §B＝C-EV6-1；主支内 ⑰后⑲前）：旗≠0→
            // [+0x388]=0（0x6f368930）→[+0x380]=0（0x6f36893a）→[+0x384]=0
            // （0x6f368944；deposit 侧累计钟由帧宿主侧门复位）——臂体建模面止于
            // ⑬→⑭，⑱ 紧随其后、先于 ㉔ 帧尾清零。
            ctx.gate.reset_triple_if_flagged(&mut *ctx.idle_ui);
            ctx.idle_ui.idle_secs_238 = 0.0;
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
