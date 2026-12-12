//! CFrame 基族运行期对象模型（`fdf::cframe`，P1 线一刀①）。
//!
//! 证据：`docs/evidence/e0017.md`（2026-11-12 增补收口段 事实A/B/C：带逐体定界
//! ret+CC、层级链 TRefCnt→CObserver→CLayer→CFrame、SetParent/AddChild 侵入链表
//! 协议、SetAlpha 子帧传播、FDF 定义树侧挂接 FUN_6f071cf0、INI 装载链读侧、
//! CBattleNetGateways 状态对象）+ E-0021（CLayer 构造体体）+ E-0106/E-0055
//! （CObserver 12B 构造）+ E-0159/E-0101（TRefCnt +4 引用计数协议）+
//! E-0163/E-0166 §⑤（名字哈希查子帧两层拓扑：FUN_6f09ef40 纯查 / FUN_6f09f000
//! 步进器 / FUN_6f0a01d0 真查名层）+ E-0140/E-0116（+0xb4 副对象布局面
//! FUN_6f0bd7e0/FUN_6f0bd630）+ E-0026（INI 装载域/读键两跳）。
//!
//! 层级链与构造序（E-0017 事实A/增补①）：
//! ```text
//! TRefCnt（纯 RTTI 数据基，+4=引用计数，构造期不调基构造体）
//!   └─ CObserver ctor 0x6f055c90（23B：{vftable, +4=0, +8=0}）
//!       └─ CLayer ctor 0x6f097050（395B：CLayer::vftable + 链表头/树指针/
//!           哈希表 + 构造实参存 +0x24/+0xa8 + 尾调 SetParent）
//!           └─ CFrame ctor 0x6f0a0b80（355B ret 0xc：先调 CLayer ctor，
//!               再写双 vftable（+0 主表 / +0xb4 次表）、0x47-0x59 字段清零、
//!               构造期继承父 alpha：读父 +0x114 → 写自身 +0xb4 副对象）
//! ```
//!
//! **双层结构定案**（E-0017 增补②）：FDF 定义树（AUCHILDNODE@帧+0x40 头插，
//! FUN_6f071cf0）/ 运行时帧树（LAYERNODE@CLayer+0x18 头插，FUN_6f098390）。
//!
//! **未证处不实现**（e0017.md 残沿登记，不猜不补）：+0x148/+0x154 兄弟双链
//! 的写入/遍历方（本面只落析构摘链侧）；CLayer+0x78 第二对链表头消费方；
//! Storm provider 表；Ordinal_421 flags bit7；~~fade/blob 计数位~~
//! （**残沿⑤已闭** e0017v 事实V-A：+0x178/+0x17c/+0x188=fade 会话活跃
//! 三标志〔FUN_6f0aa030 尾置 1+SetAlpha 传播〕；FUN_6f09c7e0=AddChild
//! 订阅通知体 DAT_6fb662f8 扇出）；
//! 条件重排体；TRefCnt 之上基类层 dtor 逐体；Ordinal_590 哈希算法本体；
//! CDataStore/CRCString 句柄机制；~~注册表 blob 第二 int~~（**残沿⑥已闭
//! ·勘正** e0017v 事实V-B：=网关选中索引初值→对象+0x04，非计数）。
//! 对象身份以 arena 句柄承载（原版为堆指针+RTTI 双 vtable；句柄=工程存储
//! 策略，非原版内存形态，见 `FrameArena`）。

use super::tree::FrameTree;

// ─────────────────────────
// 活档锚常量（VA/偏移/AU 标签）
// ─────────────────────────

/// 构造/析构带逐体锚（E-0017 事实A，ret+CC 全界）。
// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::fdf::cframe::* 经 re-export 路径零变） =====
pub mod build;
pub mod gateways;

pub use build::*;
pub use gateways::*;

pub mod targets;

/// FLT_EPSILON 门（E-0017 增补②措辞；实参常量 = 2^-22，E-0140 [`super::layout`]
/// `RECT_EPS` 同体读法定案：FUN_6f0bd310/6f0bd7e0 常数 2.3841858e-07）。
pub const ALPHA_EPS: f32 = super::layout::RECT_EPS;

// ─────────────────────────
// 观察事件（断言面）
// ─────────────────────────

/// 对象模型观察事件（构造序/引用交接/传播/摘链全序；测试与消费方断言用）。
#[derive(Debug, Clone, PartialEq)]
pub enum FrameEvent {
    /// CObserver ctor：12B {vftable, +4=0, +8=0}。
    ObserverInit,
    /// CLayer ctor：vftable + 链表头自指 + 树指针 + 实参存放。
    LayerInit { arg_a: u32, arg_b: u32 },
    /// CLayer ctor 尾调 SetParent（父标志门 `(父+0xb0)&3`）。
    LayerTailSetParent { parent: Option<u32>, gate: u32 },
    /// CFrame ctor：双 vftable + 0x47-0x59 清零 + alpha 继承。
    FrameInit { vt_main: u32, vt_sub: u32 },
    /// 构造期 alpha 继承（父 +0x114 → 自身 face+0x60；父空=不继承）。
    AlphaInherited { from: Option<u32>, value: f32 },
    /// SetParent（FUN_6f09d2b0 全序：RemoveChild→计数交接→+0x20 写→AddChild）。
    SetParent {
        child: u32,
        old: Option<u32>,
        new: Option<u32>,
    },
    /// 引用计数交接（TRefCnt 协议：新父 ++ / 旧父 --）。
    RefTransfer {
        frame: u32,
        delta: i32,
        remaining: u32,
    },
    /// 旧父计数归零 → 虚槽0 释放（deleting dtor 43B 形）。
    ReleasedAtZero { frame: u32 },
    /// AddChild（LAYERNODE 头插 +0x18；子 +4 计数交接；FUN_6f09c7e0 通知=
    /// 残沿仅登记不实现）。
    AddChild { parent: u32, child: u32 },
    /// RemoveChild（走 +0x1c 链 node+0xc 匹配 → 节点池归还）。
    RemoveChild { parent: u32, child: u32 },
    /// `CFrame::SetAlpha`：ε 门通过（`|新−face+0x60| ≥ ε`）→ 设值/清有效门/
    /// 插失效环。
    AlphaSet { frame: u32, value: f32 },
    /// ε 门未通过（值等近，无动作）。
    AlphaGateBlocked { frame: u32, value: f32 },
    /// SetAlpha 子帧传播（逐子次表 slot5 递归）。
    AlphaPropagated { from: u32, to: u32 },
    /// 定义树侧挂接（FUN_6f071cf0：AUCHILDNODE@+0x40 头插）。
    DefAttach { parent: u32, child: u32 },
    /// 名字登记（插入侧；调用方全景=E-0166 未决⑤沿留，形状登记）。
    NameRegistered { name: String, frame: u32 },
    /// 名字命中（FUN_6f09ef40 纯查）。
    NameFound { name: String, frame: u32 },
    /// 析构（nd-dtor：链摘除 + 计数释放 + 编译单元锚 "CFrame.cpp",0x10d）。
    Destroyed { frame: u32 },
}

// ─────────────────────────
// 帧对象（arena 承载）
// ─────────────────────────

/// 帧句柄（arena 槽位；**工程存储策略，非原版堆指针**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(pub u32);

/// LAYERNODE（CLayer::LAYERNODE；运行时帧树节点）。
/// 原版布局走查节点 {+8=next, +0xc=子对象}（SetAlpha walker）；分配自
/// CDataAllocator（tag [`targets::AU_LAYERNODE_TAG`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerNode {
    /// node+0x8 后继（链序下一个节点 id；None=链尾）。
    pub next: Option<usize>,
    /// node+0xc 子帧。
    pub child: FrameId,
}

/// AUCHILDNODE（定义树侧挂节点；16B {+0,+4,+8,+0xc=子帧}，E-0051 截断体
/// 增补：+0/+4/+8 语义未证，保留原样不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuChildNode {
    /// +0xc 子帧。
    pub child: FrameId,
    /// +0/+4/+8（语义未证，恒 0 承载；不冒充已证字段）。
    pub unmodeled: [u32; 3],
}

/// +0xb4 副对象（布局/alpha 面；E-0140 CLayoutFace 同构字段：有效门 +0x54、
/// 尺度/alpha +0x60——CFrame 复用尺度槽存 alpha，帧 +0x114 与 face+0x60 同槽）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubFace {
    /// face+0x54 有效门（SetAlpha 清 0=待重算；矩形提交置 1）。
    pub valid: bool,
    /// face+0x60 尺度/alpha 槽（== 帧 +0x114）。
    pub value: f32,
}

/// 一帧对象体（CFrame 基族；偏移见 [`targets`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameBody {
    /// +0x00 主 vtable（构造带写入；CFrame 基线 [`targets::CFRAME_VT_MAIN`]，
    /// 派生类由工厂传各自主表——屏族见 `glue::vtables`、控件族见 `glue::controls`）。
    pub vt_main: u32,
    /// +0xb4 次表（CFrame 构造带双写立即数；派生类同工位）。
    pub vt_sub: u32,
    /// +0x04 TRefCnt 引用计数。
    pub refcount: u32,
    /// +0x0c 标志字（0x40 可见位继承宿主；+0xc&8=父链 8 位源）。
    pub flags_c: u32,
    /// +0x10 继承源字（SetParent：`flags_c |= flags_10 | 0x40`）。
    pub flags_10: u32,
    /// +0x18/+0x1c 运行时子链（LAYERNODE 头插序）。
    pub children: Vec<LayerNode>,
    /// +0x20 父指针。
    pub parent: Option<FrameId>,
    /// +0x24/+0xa8 构造实参（业务名未证，原样承载）。
    pub ctor_arg_a: u32,
    pub ctor_arg_b: u32,
    /// +0xb4 副对象。
    pub face: SubFace,
    /// +0x40 定义树侧挂链（AUCHILDNODE 头插序）。
    pub def_children: Vec<AuChildNode>,
    /// +0x148/+0x154 兄弟双链头存在位（构造自指形态；写入/遍历方=残沿①，
    /// 只落析构摘链侧）。
    pub sibling_heads: bool,
    /// FDF 名（定义树来源；`None` = 纯代码建帧）。
    pub fdf_name: Option<String>,
    /// FDF 类型串（Frame 类型/元素类名；工厂按类型路由——`GLUE*` 经派生表
    /// 兜底归控件族，E-0030/E-0053 事实⑥；`None` = 纯代码建帧）。
    pub fdf_kind: Option<String>,
    /// 定义树节点 id（`def_node_from_tree`/`build_child` 装载链回填；
    /// CAM-CONSOLE 2026-12-12：匿名元素帧〔Texture 语句面等无名帧〕的
    /// 布局/属性解析路径——`fdf_name` 名查不可达时的定义节点直通道）。
    pub def_node: Option<super::tree::NodeId>,
}

impl FrameBody {
    /// +0x114 alpha 读（face+0x60 同槽）。
    pub fn alpha(&self) -> f32 {
        self.face.value
    }
}

#[derive(Debug, Default)]
struct FrameSlot {
    body: Option<FrameBody>,
}

/// 帧对象 arena（工程承载：原版为堆对象+双 vtable；此处以槽表+观察事件承载
/// 全同语义面）。
///
/// 名字哈希查子帧注册表挂 arena（原版为全局单表
/// DAT_6fbb9ea4/9eac 外层 + 内层 TSHashTable；模型单表承载，外层粗键恒
/// [`targets::COARSE_KEY_SLOT55`] 的旧形由无作用域族 API 承载；非零粗键
/// （屏 22 行玩家 id，E-0287D 事实⑥）走 [`FrameArena::find_child_scoped`]
/// 族）。
#[derive(Debug, Default)]
pub struct FrameArena {
    slots: Vec<FrameSlot>,
    /// 名字→帧注册表（FUN_6f0a01d0 真查名层模型：名→节点{+0x14 名,+0x18 帧}；
    /// Ordinal_590 哈希算法未证→以精确名比对承载。双层拓扑保留：外层粗键桶
    /// 记在元组首项（E-0163① 节点首字段==粗键），无作用域族 API 恒用
    /// [`targets::COARSE_KEY_SLOT55`]）。
    name_nodes: Vec<(u32, String, FrameId)>,
    pub log: Vec<FrameEvent>,
}

impl FrameArena {
    pub fn new() -> Self {
        Self::default()
    }

    fn slot(&self, id: FrameId) -> &FrameBody {
        self.slots[id.0 as usize]
            .body
            .as_ref()
            .expect("帧句柄悬空（已释放）")
    }

    fn slot_mut(&mut self, id: FrameId) -> &mut FrameBody {
        self.slots[id.0 as usize]
            .body
            .as_mut()
            .expect("帧句柄悬空（已释放）")
    }

    pub fn body(&self, id: FrameId) -> &FrameBody {
        self.slot(id)
    }

    /// 字段直改面（运行期行为模型/测试用；业务写面优先走具名原语）。
    pub fn body_mut(&mut self, id: FrameId) -> &mut FrameBody {
        self.slot_mut(id)
    }

    pub fn alive(&self, id: FrameId) -> bool {
        self.slots
            .get(id.0 as usize)
            .is_some_and(|s| s.body.is_some())
    }

    /// 名字查帧（FUN_6f09ef40 纯查语义：未命中返 `None`，不建入）。
    /// 无作用域形＝外层粗键恒 [`targets::COARSE_KEY_SLOT55`]（E-0166 ⑤）。
    pub fn find_child(&self, name: &str) -> Option<FrameId> {
        self.find_child_scoped(targets::COARSE_KEY_SLOT55, name)
    }

    /// 名字查帧（带外层粗键；E-0163① 两级表：外层桶键→内层 名→帧）。
    ///
    /// 屏 22 行名空间隔离的正身：`FUN_6f2bda00` 四站查名的第二寄存器＝行玩家
    /// id（E-0287D 事实⑥，`FUN_6f2ddcc0` 首段 `movzx eax,byte[ebx+0x30]` 转发），
    /// 故同名四子帧按行隔离、互不串扰。
    pub fn find_child_scoped(&self, coarse: u32, name: &str) -> Option<FrameId> {
        self.name_nodes
            .iter()
            .find(|(c, n, _)| *c == coarse && n == name)
            .map(|&(_, _, id)| id)
    }

    /// 名字登记（FUN_6f09fee0/FUN_6f09fa70 建入侧形状；同名覆盖即
    /// node 原地复用语义的等义承载）。**插入端调用方全景未证**（E-0166
    /// 未决⑤沿留）——本原语供 FDF 装载链使用，语义以「登记后纯查可命中」
    /// 为契约。无作用域形＝粗键 [`targets::COARSE_KEY_SLOT55`]。
    pub fn register_child_name(&mut self, name: &str, frame: FrameId) {
        self.register_child_name_scoped(targets::COARSE_KEY_SLOT55, name, frame);
    }

    /// 名字登记（带外层粗键；同「粗键+名」覆盖节点帧指针）。
    pub fn register_child_name_scoped(&mut self, coarse: u32, name: &str, frame: FrameId) {
        if let Some(slot) = self
            .name_nodes
            .iter_mut()
            .find(|(c, n, _)| *c == coarse && n == name)
        {
            slot.2 = frame;
        } else {
            self.name_nodes.push((coarse, name.to_string(), frame));
        }
        self.log.push(FrameEvent::NameRegistered {
            name: name.to_string(),
            frame: frame.0,
        });
    }

    /// 引用计数 ++（TRefCnt 协议）。
    pub fn ref_inc(&mut self, id: FrameId) {
        self.slot_mut(id).refcount += 1;
        self.log.push(FrameEvent::RefTransfer {
            frame: id.0,
            delta: 1,
            remaining: self.slot(id).refcount,
        });
    }

    /// 引用计数 --；归零触发虚槽0 释放（deleting dtor 43B 形 → nd-dtor）。
    /// 返回是否发生释放。
    pub fn ref_dec(&mut self, id: FrameId) -> bool {
        self.slot_mut(id).refcount = self.slot(id).refcount.saturating_sub(1);
        let remaining = self.slot(id).refcount;
        self.log.push(FrameEvent::RefTransfer {
            frame: id.0,
            delta: -1,
            remaining,
        });
        if remaining == 0 {
            self.destroy(id);
            true
        } else {
            false
        }
    }

    /// 构造链 TRefCnt→CObserver→CLayer→CFrame（E-0017 事实A 逐层序）。
    ///
    /// `parent` 非空时：CLayer ctor 尾调 SetParent（父标志门 `(父+0xb0)&3`）
    /// → 引用交接 + AddChild；CFrame ctor 末段继承父 alpha（父 +0x114 →
    /// 自身 face+0x60）。`vt_main`/`vt_sub` 为构造带双写（派生类工厂传各自
    /// 主/次表；CFrame 基线见 [`targets::CFRAME_VT_MAIN`]）。
    pub fn frame_new(
        &mut self,
        parent: Option<FrameId>,
        layer_arg_a: u32,
        layer_arg_b: u32,
        vt_main: u32,
        vt_sub: u32,
        fdf_name: Option<&str>,
    ) -> FrameId {
        // CObserver ctor（0x6f055c90：12B 三字段）。
        self.log.push(FrameEvent::ObserverInit);
        // CLayer ctor（0x6f097050）。
        self.log.push(FrameEvent::LayerInit {
            arg_a: layer_arg_a,
            arg_b: layer_arg_b,
        });
        let id = FrameId(self.slots.len() as u32);
        self.slots.push(FrameSlot {
            body: Some(FrameBody {
                vt_main,
                vt_sub,
                refcount: 0,
                flags_c: 0,
                flags_10: 0,
                children: Vec::new(),
                parent: None,
                ctor_arg_a: layer_arg_a,
                ctor_arg_b: layer_arg_b,
                face: SubFace {
                    valid: false,
                    value: 0.0,
                },
                def_children: Vec::new(),
                sibling_heads: true, // 0x52/0x55 自指双链头构造形态
                fdf_name: fdf_name.map(str::to_owned),
                fdf_kind: None,
                def_node: None,
            }),
        });
        // CFrame ctor（0x6f0a0b80）：双 vftable + 0x47-0x59 清零（模型字段
        // 初始即零值承载）+ alpha 继承。
        self.log.push(FrameEvent::FrameInit { vt_main, vt_sub });
        if let Some(p) = parent {
            let gate = self.slot(p).visible_gate_bits();
            self.log.push(FrameEvent::LayerTailSetParent {
                parent: Some(p.0),
                gate,
            });
            self.set_parent(id, Some(p));
            // 构造期 alpha 继承：父帧 +0x114 → 自身 +0xb4 face（E-0017 增补②
            // 字节定案 movss xmm0,[eax+0x114] + lea ecx,[esi+0xb4]）。
            let value = self.slot(p).alpha();
            self.face_set_value(id, value);
            self.log.push(FrameEvent::AlphaInherited {
                from: Some(p.0),
                value,
            });
        }
        id
    }

    /// `CLayer::SetParent FUN_6f09d2b0(新父, 两标志)` 全序模型：
    /// ① 旧父非空 → RemoveChild(旧父, this)；② 新父 +4 计数++、旧父 +4 计数--，
    /// 归零虚槽0 释放；③ this+0x20 = 新父；④ AddChild（唯一调用方=SetParent）；
    /// ⑤ 可见性 0x40 位按父辈继承（父+0xc&8 或父链含 8 位 →
    /// `this+0xc |= this+0x10 | 0x40`）。
    pub fn set_parent(&mut self, child: FrameId, new_parent: Option<FrameId>) {
        let old = self.slot(child).parent;
        if let Some(old) = old {
            self.remove_child(old, child);
            self.ref_dec(old);
        }
        if let Some(p) = new_parent {
            self.ref_inc(p);
        }
        self.slot_mut(child).parent = new_parent;
        self.log.push(FrameEvent::SetParent {
            child: child.0,
            old: old.map(|f| f.0),
            new: new_parent.map(|f| f.0),
        });
        if let Some(p) = new_parent {
            self.add_child(p, child);
            self.inherit_visibility(child, p);
        }
    }

    /// 可见性 0x40 位父辈继承（E-0017 增补②）。
    fn inherit_visibility(&mut self, child: FrameId, parent: FrameId) {
        let p_flags = self.slot(parent).flags_c;
        let mut chain_has_8 = (p_flags & 8) != 0;
        let mut walk = self.slot(parent).parent;
        while let Some(a) = walk {
            if (self.slot(a).flags_c & 8) != 0 {
                chain_has_8 = true;
            }
            walk = self.slot(a).parent;
        }
        if chain_has_8 {
            let f10 = self.slot(child).flags_10;
            self.slot_mut(child).flags_c |= f10 | 0x40;
        }
    }

    /// `AddChild FUN_6f098390`：LAYERNODE 头插 +0x18、子 +4 计数交接。
    /// FUN_6f09c7e0 通知与条件重排=残沿（仅登记，不实现行为）。
    fn add_child(&mut self, parent: FrameId, child: FrameId) {
        self.ref_inc(child);
        let node = LayerNode {
            next: None, // 模型以 Vec 头插承载链序；node+8 由 Vec 序承载
            child,
        };
        self.slot_mut(parent).children.insert(0, node);
        self.log.push(FrameEvent::AddChild {
            parent: parent.0,
            child: child.0,
        });
    }

    /// `RemoveChild FUN_6f09c840`：走 +0x1c 链按 node+0xc 匹配 → 节点移除
    /// （LAYERNODE vt 槽0 释放 → FUN_6f04d1f0 池归还，模型以移除承载）。
    pub fn remove_child(&mut self, parent: FrameId, child: FrameId) -> bool {
        let children = &mut self.slot_mut(parent).children;
        if let Some(pos) = children.iter().position(|n| n.child == child) {
            children.remove(pos);
            self.log.push(FrameEvent::RemoveChild {
                parent: parent.0,
                child: child.0,
            });
            true
        } else {
            false
        }
    }

    /// 副对象设值体（FUN_6f0bd7e0 形状：写 face+0x60 / 清 face+0x54 /
    /// 插失效环——环插入为 [`super::layout`] 面语义，此处只落本帧字段）。
    fn face_set_value(&mut self, id: FrameId, value: f32) {
        let face = &mut self.slot_mut(id).face;
        face.value = value;
        face.valid = false;
    }

    /// `CFrame::SetAlpha FUN_6f0a26b0`（次表 slot5）：
    /// `|新 − face+0x60| ≥ ε` 才动作（写值/清有效门/插环），随后走查子链
    /// （this−0x98 = 帧+0x1c）逐子经 +0xb4 次表 slot5 递归传播。
    pub fn set_alpha(&mut self, id: FrameId, value: f32) {
        let current = self.slot(id).face.value;
        if ALPHA_EPS > (value - current).abs() {
            self.log
                .push(FrameEvent::AlphaGateBlocked { frame: id.0, value });
            return;
        }
        self.face_set_value(id, value);
        self.log.push(FrameEvent::AlphaSet { frame: id.0, value });
        // 子链传播：LAYERNODE 链序逐子次表 slot5（+0x14）虚调。
        let children: Vec<FrameId> = self.slot(id).children.iter().map(|n| n.child).collect();
        for c in children {
            self.log.push(FrameEvent::AlphaPropagated {
                from: id.0,
                to: c.0,
            });
            self.set_alpha(c, value);
        }
    }

    /// FDF 定义树侧挂接（FUN_6f071cf0：AUCHILDNODE@+0x40 头插）。
    pub fn def_attach(&mut self, parent: FrameId, child: FrameId) {
        let node = AuChildNode {
            child,
            unmodeled: [0; 3],
        };
        self.slot_mut(parent).def_children.insert(0, node);
        self.log.push(FrameEvent::DefAttach {
            parent: parent.0,
            child: child.0,
        });
    }

    /// nd-dtor（0x6f0a0f00/0x6f097b60/0x6f055de0 链）：复写双 vtable、
    /// +0x148/+0x154 兄弟双链摘除（析构侧）、CLayer 三链摘除、计数释放、
    /// "CFrame.cpp",0x10d 锚。
    pub fn destroy(&mut self, id: FrameId) {
        if !self.alive(id) {
            return;
        }
        // 复写双 vtable（CFrame nd-dtor 入口行为；派生类复写自身表——
        // 模型不动值）；+0x148/+0x154 兄弟双链摘除与 CLayer 三链摘除为
        // 槽表随帧消亡承载；"CFrame.cpp",0x10d 锚在 Destroyed 事件注释面。
        self.log.push(FrameEvent::Destroyed { frame: id.0 });
        self.slots[id.0 as usize].body = None;
    }

    /// 子帧链序（运行时帧树，LAYERNODE 头插序）。
    pub fn children(&self, id: FrameId) -> Vec<FrameId> {
        self.slot(id).children.iter().map(|n| n.child).collect()
    }

    /// 父指针（+0x20）。
    pub fn parent(&self, id: FrameId) -> Option<FrameId> {
        self.slot(id).parent
    }
}

impl FrameBody {
    /// 可见门控位（+0xb0 & 3；模型以 flags_c 低 2 位承载门控语义源）。
    pub fn visible_gate_bits(&self) -> u32 {
        self.flags_c & 3
    }
}

// ─────────────────────────
// 残沿登记（不实现，e0017.md 沿留原样）
// ─────────────────────────

/// 残沿清单（e0017.md 增补段未决原样；实现面不触碰）。
pub mod residual;

#[cfg(test)]
mod tests;
