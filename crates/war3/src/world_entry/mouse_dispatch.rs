//! 帧树递归 hit-test 分发 `FUN_6f0996e0`（410 B）与层回调尾窗接管者切换
//! （E-0313 增补 FHDRV-EV4 §D 站级转录＋INPUT-FHDRV-EV2 §C/§D/§F，落码契约
//! **C-EV2-4**/**C-EV2-5** 帧宿主面；2026-12-09 INPUT-FHDRV-W 纯消费写码窗，
//! 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）。
//!
//! # 证据锚（全部在库，零重复取证）
//!
//! - **FUN_6f0996e0 体界与门**（e0313.md 增补（FHDRV-EV4）§D；e0313i 摘要
//!   §4）：体 `[0x6f0996e0, 0x6f09987a)`；门＝`test byte [edi+0xb0],3`
//!   （0x6f099710）≠0→返 0（走查旗 bit0|bit1——与槽 9 容器走查的派发复门
//!   `&3==0` 同域对合）；翻转位 `ebx=([edi+0xc]>>3)&1`；局部变换对象
//!   `[ebp-0x44]`＝vt 0x6f956574（0x6f099741）＋`[ebp-0x20/0x1c]=0.5f`
//!   （**勘正 R188 `1.0f`**，e0313j §3；同 CMouseEvent 默认构造
//!   FUN_6f097220）＋`[ebp-0x60]` 16B 清。
//! - **翻转位=1 自测块**（0x6f09976a..7fd）：`call [eax+0xc0]`（0x6f099780＝
//!   slot48，出参 {[ebp-0x4c],[ebp-0x48]}）→`push esi; call [eax+0x28]`
//!   （0x6f09978b＝slot10 站①，原事件）→返 0 出块→`FUN_6f097310`（局部
//!   init）→`call [eax+0xb8]`（0x6f0997b0＝slot46，双局部出参）→
//!   `FUN_6f097f10`（operator=，实参=事件）→坐标归一：`x'=max([esi+0x24]−
//!   [ebp-0x5c],0)−[ebp-0x4c]→[ebp-0x20]`、`y'=max([esi+0x28]−[ebp-0x60],0)
//!   −[ebp-0x48]→[ebp-0x1c]`（comiss+ja 钳 0；站 0x6f0997c7..7fd）。slot48
//!   唯一实装=`CScrollFrame`（e0313j §3 全 157 类普查单一源=
//!   game_input::mouse_event::Slot48Kind）；slot46 恒返 0 仅 `CLayer`。
//! - **子链递归**（0x6f099802..83c）：子计数 ≤0→尾自测；递归实参
//!   `cmove eax,[ebp-0x50]`（0x6f099813）＝翻转≠0 传 `&变换对象` 否则原
//!   事件；自递归站 0x6f099824，命中非零即返。
//! - **尾自测**（0x6f09983e..858）：`test byte [edi+0xc],2`（bit1，e0334
//!   执行台对照：置位→0、清位→返帧）或 `ebx≠0`→跳过；否则
//!   `push [ebp-0x50]; call [eax+0x28]`（0x6f09984f＝slot10 站②，恒原
//!   事件）→命中返 this 否则返 0。
//! - **注入链上游**（EV4 §D 尾窗 0x6f09bf18..78 全录；E-0170 事实⑤/
//!   E-0216①/E-0295/E-0304 ㉝）：层回调 `FUN_6f09be30`（体界
//!   [0x6f09be30, 0x6f09bf7b)）→头窗（帧率门 `[0x6fb662e4]` @0x6f09be34＋
//!   帧数据[0] 写 @0x6f09be46＋种子拷 `[0x6fbb9e14]→[0x6fbb9dd0]`
//!   @0x6f09be4e/56＋`[0x6fbb9df4]=0`）→根 `[0x6fbb9d88]` slot9 walk
//!   （0x6f09bf29）→`push 0x6fb66308`（0x6f09bf36）→`call FUN_6f0996e0`
//!   （0x6f09bf3b，ecx=根）→返值 test：0→旧 `[0x6fbb9d8c]`≠0→
//!   `call [eax+0x8c]` slot35 停用通知（0x6f09bf65）→清零（0x6f09bf6b）；
//!   ≠0→`cmp [0x6fbb9d8c],eax`（0x6f09bf44）同→出；异→`call FUN_6f09cf40`
//!   （0x6f09bf4e＝9d8c setter：旧≠0 slot35→写→新≠0 slot34——通知槽偏移
//!   单一源=game_input::input_targets）。
//! - **镜像域**（e0313j §4）：`0x6fb66308` 52 B 静态 `CMouseEvent`，唯一
//!   读传址＝FUN_6f09be30 @0x6f09bf36；模型单一源=
//!   [`crate::game_input::mouse_event::MouseEventMirror`]。
//!
//! # 边界（未证不实现）
//!
//! - **FUN_6f0996e0 全伪码不在库**（e0313i §4＝站级窗；raw 无该体项）——
//!   本面按 EV4 §D 站级转录，站① 未命中分支的落点（出块后子链实参是否仍
//!   按 cmove 字面选变换对象）未逐句＝按字面转录、日志记
//!   [`MouseHitEvent::FlipSelfTestMissed`]，引擎语义不主张。
//! - slot10 逐节点点测体（157 类）＝显式输入谓词（安装面=
//!   [`FrameTailMouseState::set_point_test`]；缺省恒 miss）；CFrame 槽 10
//!   基体矩形自测（FUN_6f0a22b0，E-0297 事实㉓）语义已档但逐节点矩形域
//!   未建＝不装配缺省矩形谓词。
//! - 头窗（帧率门/帧数据写/种子拷）产品承载＝沿留（生产链
//!   FUN_6f175550→层回调＝呈现线已档面；产品走查在 cgameui_present 门内
//!   直接入体，EV6 §D.1 先例维持）——本面只落尾窗。
//! - 子容器引擎寻址两走查分立（槽 9=[this+0x1c] 链表，EV6 §A；hit-test=
//!   [edi+0x18]→[+0]→[+4] 计数/[esi+0xc] 子帧/[[esi+4]][+4] next，EV4
//!   §D）——产品 `FrameWalkNode::children`＝两走查共用的子帧序显式输入，
//!   引擎寻址精化＝沿留。
//! - slot46 出参按帧数据序四值 `[y0,x0,y1,x1]`（与槽 9 走查 rect A 同序）
//!   承载——归一减元 `[ebp-0x5c]`=v1/`[ebp-0x60]`=v0 的矩形序位置推定＝
//!   与两站字面自洽的读法，注记沿留。

use super::*;
use crate::game_input::mouse_event::{CMouseEvent, MouseEventMirror};

/// 一次 hit-test 分发日志（站级；每帧整体替换）。
#[derive(Debug, Clone, PartialEq)]
pub enum MouseHitEvent {
    /// 入口门关（`test byte [edi+0xb0],3`≠0，站 0x6f099710）＝本帧返 0。
    WalkGateClosed,
    /// 翻转支自测块进入（0x6f09976a..7fd）：slot48 出参＋slot10 站①
    /// （0x6f09978b，原事件）。
    FlipSelfTestEntered {
        scroll: Option<(f32, f32)>,
        self_test_hit: bool,
    },
    /// 站① 未命中＝出块（落点沿留注记见模块头）。
    FlipSelfTestMissed,
    /// 局部变换对象构建（CMouseEvent 默认构造 0.5f 站 0x6f099741＋
    /// FUN_6f097310 清零＋slot46 出参站 0x6f0997b0＋FUN_6f097f10 拷贝）。
    LocalTransformBuilt,
    /// 坐标归一落账（钳 0 站 0x6f0997c7..7fd；变换对象 +0x24/+0x28）。
    CoordNormalized { x: f32, y: f32 },
    /// 子帧递归派发（自递归站 0x6f099824；used_transform=cmove 字面面）。
    ChildDispatched {
        depth: usize,
        index: usize,
        used_transform: bool,
    },
    /// 尾自测跳过（bit1 置位或翻转≠0；站 0x6f09983e..846）。
    TailSelfTestSkipped { bit1: bool, flip: bool },
    /// 尾自测 slot10 站②（0x6f09984f，恒原事件）未命中＝返 0。
    TailSelfTestMissed,
    /// 命中本帧（站②命中返 this）。
    Hit,
}

/// hit-test 分发单节点走查（FUN_6f0996e0 站级转录）。返回命中路径
/// （根=0 层；每层=子帧索引序），None=未命中；`events` 按站序追加。
pub fn mouse_hit_walk(
    root: &FrameWalkNode,
    event: &CMouseEvent,
    point_test: &mut dyn FnMut(&FrameWalkNode, &CMouseEvent) -> bool,
) -> (Option<Vec<usize>>, Vec<MouseHitEvent>) {
    let mut events = Vec::new();
    let mut path = Vec::new();
    let hit = walk_node(root, event, point_test, 0, &mut path, &mut events);
    (hit.then(|| path), events)
}

/// 单节点递归（门→变换构建→自测块→子链→尾自测；`path` 命中时含全路径）。
fn walk_node(
    node: &FrameWalkNode,
    event: &CMouseEvent,
    point_test: &mut dyn FnMut(&FrameWalkNode, &CMouseEvent) -> bool,
    depth: usize,
    path: &mut Vec<usize>,
    events: &mut Vec<MouseHitEvent>,
) -> bool {
    // 门：&3≠0 → 返 0（站 0x6f099710）。
    if node.flags_b0 & WALK_FLAG_STATE_MASK != 0 {
        events.push(MouseHitEvent::WalkGateClosed);
        return false;
    }
    // 翻转位复制（ebx=([edi+0xc]>>3)&1）＋局部变换对象（默认构造＝
    // vt 0x6f956574＋ui_x/ui_y=0.5f，勘正 R188 1.0f）。
    let flip = node.flip_bit_c;
    let mut transform = CMouseEvent::new_default();
    if flip {
        // 翻转支自测块：slot48 出参 → slot10 站①（原事件；0x6f099780/78b）。
        let self_test_hit = point_test(node, event);
        events.push(MouseHitEvent::FlipSelfTestEntered {
            scroll: node.scroll_offset,
            self_test_hit,
        });
        if self_test_hit {
            // FUN_6f097310（12 dword 清零）→ slot46 出参（0x6f0997b0）→
            // FUN_6f097f10（operator=）→坐标归一（钳 0；0x6f0997c7..7fd）。
            let mut layout_out = [0u32; 12];
            crate::game_input::mouse_event::clear_layout_out(&mut layout_out);
            let rect = node.boundary_rect.unwrap_or([0.0; 4]);
            transform.assign_from(event);
            let (scroll_x, scroll_y) = node.scroll_offset.unwrap_or((0.0, 0.0));
            let nx = (event.ui_x - rect[1]).max(0.0) - scroll_x;
            let ny = (event.ui_y - rect[0]).max(0.0) - scroll_y;
            transform.ui_x = nx;
            transform.ui_y = ny;
            events.push(MouseHitEvent::LocalTransformBuilt);
            events.push(MouseHitEvent::CoordNormalized { x: nx, y: ny });
        } else {
            // 站① 未命中＝出块（落点沿留；子链实参仍按 cmove 字面）。
            events.push(MouseHitEvent::FlipSelfTestMissed);
        }
    }
    // 子链递归（0x6f099802..83c）：实参 cmove（0x6f099813）＝翻转≠0 传
    // 变换对象否则原事件；命中非零即返（自递归站 0x6f099824）。
    for (index, child) in node.children.iter().enumerate() {
        events.push(MouseHitEvent::ChildDispatched {
            depth: depth + 1,
            index,
            used_transform: flip,
        });
        path.push(index);
        let arg: &CMouseEvent = if flip { &transform } else { event };
        if walk_node(child, arg, point_test, depth + 1, path, events) {
            return true;
        }
        path.pop();
    }
    // 尾自测（0x6f09983e..858）：bit1 置位 ∨ 翻转≠0 → 跳过；否则 slot10
    // 站②（0x6f09984f，恒原事件）。
    if node.no_self_hit || flip {
        events.push(MouseHitEvent::TailSelfTestSkipped {
            bit1: node.no_self_hit,
            flip,
        });
        return false;
    }
    if point_test(node, event) {
        events.push(MouseHitEvent::Hit);
        true
    } else {
        events.push(MouseHitEvent::TailSelfTestMissed);
        false
    }
}

/// 一条帧尾鼠标分发日志（FUN_6f09be30 尾窗站级；每帧整体替换）。
#[derive(Debug, Clone, PartialEq)]
pub enum FrameTailEvent {
    /// 尾窗 hit-test 分发进入（0x6f09bf36 `push 0x6fb66308` → 0x6f09bf3b
    /// `call FUN_6f0996e0`，ecx=根）。
    DispatchCalled,
    /// 命中＝现接管者（`cmp [0x6fbb9d8c],eax` 0x6f09bf44 同值）→出。
    TailHitSame,
    /// 接管者切换（`FUN_6f09cf40` setter 站 0x6f09bf4e）：旧≠0 先 slot35
    /// 停用通知（`[旧+0x8c]`）→写→新≠0 后 slot34 激活通知（`[新+0x88]`）
    /// ——通知=日志记录零伪造调用（通知槽偏移单一源=input_targets）。
    TakeoverSet {
        old_slot35_notify: bool,
        new_slot34_notify: bool,
    },
    /// 未命中且旧接管者≠0：slot35 停用通知（0x6f09bf65）＋清零（0x6f09bf6b）。
    TakerCleared { old_slot35_notify: bool },
    /// 未命中且旧接管者=0：零边（else 支前置门不满足）。
    TailMissIdle,
}

/// 帧尾鼠标分发链级状态：`0x6fb66308` 镜像域（单一源=
/// [`MouseEventMirror`]，ca 臂写入面）＋接管者 `[0x6fbb9d8c]`（命中帧
/// 路径承载）＋逐节点点测谓词（显式输入）＋尾窗日志。
pub struct FrameTailMouseState {
    /// 镜像域（FUN_6f09bc10 ca 臂唯一数据写方；atexit 0x6f943b00 复位面
    /// =`CMouseEvent::atexit_reset_vt`）。
    pub mirror: MouseEventMirror,
    /// `[0x6fbb9d8c]` 接管者（None=0；Some=命中帧路径）。
    pub taker: Option<Vec<usize>>,
    /// 逐节点点测谓词（显式输入；None=缺省恒 miss——slot10 逐节点体未
    /// 转录＝沿留，见模块头）。
    point_test: Option<Box<dyn FnMut(&FrameWalkNode, &CMouseEvent) -> bool>>,
    /// 尾窗日志（每帧整体替换）。
    journal: Vec<FrameTailEvent>,
    /// 最近一次分发的 FUN_6f0996e0 走查站日志（每帧整体替换）。
    walk_journal: Vec<MouseHitEvent>,
}

impl Default for FrameTailMouseState {
    fn default() -> Self {
        Self {
            mirror: MouseEventMirror::default(),
            taker: None,
            point_test: None,
            journal: Vec::new(),
            walk_journal: Vec::new(),
        }
    }
}

impl std::fmt::Debug for FrameTailMouseState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameTailMouseState")
            .field("mirror", &self.mirror)
            .field("taker", &self.taker)
            .field("point_test", &self.point_test.is_some())
            .field("journal", &self.journal)
            .field("walk_journal", &self.walk_journal)
            .finish()
    }
}

impl FrameTailMouseState {
    /// 安装逐节点点测谓词（显式输入；slot10 逐节点体未转录＝沿留）。
    pub fn set_point_test(&mut self, f: Box<dyn FnMut(&FrameWalkNode, &CMouseEvent) -> bool>) {
        self.point_test = Some(f);
    }

    /// 移除点测谓词（回落缺省恒 miss）。
    pub fn clear_point_test(&mut self) {
        self.point_test = None;
    }

    /// FUN_6f09be30 尾窗（0x6f09bf18..78 站级转录）：hit-test 分发
    /// （0x6f09bf36/3b）→返值 test→接管者切换/清零。日志整体替换，返回
    /// 本帧命中路径（None=未命中）。
    pub fn frame_tail_dispatch(&mut self, root: &FrameWalkNode) -> Option<Vec<usize>> {
        self.journal.clear();
        self.journal.push(FrameTailEvent::DispatchCalled);
        let event = self.mirror.frame_tail_event();
        let (hit, walk_events) = match self.point_test.as_mut() {
            Some(p) => mouse_hit_walk(root, event, p.as_mut()),
            None => {
                let mut miss = |_: &FrameWalkNode, _: &CMouseEvent| false;
                mouse_hit_walk(root, event, &mut miss)
            }
        };
        self.walk_journal = walk_events;
        match hit {
            None => {
                if self.taker.take().is_some() {
                    self.journal.push(FrameTailEvent::TakerCleared {
                        old_slot35_notify: true,
                    });
                } else {
                    self.journal.push(FrameTailEvent::TailMissIdle);
                }
                None
            }
            Some(path) => {
                if self.taker.as_ref() == Some(&path) {
                    self.journal.push(FrameTailEvent::TailHitSame);
                } else {
                    let old = self.taker.replace(path.clone());
                    self.journal.push(FrameTailEvent::TakeoverSet {
                        old_slot35_notify: old.is_some(),
                        new_slot34_notify: true,
                    });
                }
                Some(path)
            }
        }
    }

    /// 尾窗日志（只读投影）。
    pub fn journal(&self) -> &[FrameTailEvent] {
        &self.journal
    }

    /// 最近一次分发的走查站日志（只读投影；每帧整体替换）。
    pub fn walk_journal(&self) -> &[MouseHitEvent] {
        &self.walk_journal
    }
}

impl WorldEntryChain {
    /// 帧尾鼠标分发状态面（镜像写入/谓词安装/日志投影）。
    pub fn frame_tail_state(&mut self) -> &mut FrameTailMouseState {
        &mut self.frame_tail
    }

    /// 最近一次 `frame` 的尾窗日志（未驱动帧=空；每帧整体替换）。
    pub fn frame_tail_journal(&self) -> &[FrameTailEvent] {
        self.frame_tail.journal()
    }

    /// 最近一次 `frame` 的 hit-test 走查站日志（未驱动帧=空）。
    pub fn frame_tail_walk_journal(&self) -> &[MouseHitEvent] {
        self.frame_tail.walk_journal()
    }
}
