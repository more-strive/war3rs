//! 帧定义体系静态五面（Game.dll 冻结档转录，E-0065/0073/0079；让号注记见登记）。
//!
//! 证据：E-0052（两层工厂体系：注册表工厂 IFDFile.cpp × 分配包装 FrameDef.cpp ×
//! 构造族 RTTI 三层映射）、E-0053（INHERITS 施加函数体 33 槽全解：层级树 32 边 +
//! 逐型拷贝集 + helper 语义）、E-0054（四委派边互证）、E-0027/E-0050H（施加分发表
//! `PTR_FUN_6fb66028` 33 槽 + 终哨 0x1bf）、E-0016/E-0030（注册表在库，活档互证锚）。
//!
//! 三层各建一张常量表（槽序=注册序=施加分发表槽序，类型 id 线索 E-0052 事实③）：
//! 1. [`FACTORIES`]——注册表工厂层（IFDFile.cpp）：`Ordinal_401(size,"IFDFile.cpp",line)`
//!    分配 **IFD（帧定义）对象**后调 IFD 构造，判别实参=注册槽位 id；
//! 2. [`WRAPPERS`]——分配包装层（FrameDef.cpp）：25 个，分配**运行时帧对象**，
//!    RTTI 类名与 25 型命名层双射（E-0052 事实⑥）；8 型无包装（运行时创建路径未证）；
//! 3. [`APPLY`]——INHERITS 施加层（FrameHandlers.cpp）：`FUN_6f072f00` 按帧类型 id
//!    分发 `PTR_FUN_6fb66028[id]()`（E-0027），33 槽成单根 BASE 层级树（32 边）。
//!
//! 施加体的三种拷贝机制（E-0053 事实⑤，helper 词汇表）：
//! - 无条件 dword/块拷贝（[`ApplySlot::plain_copies`]，T+off ← S+off）；
//! - 引用计数指针采纳：`FUN_6f0516f0` 守卫读名（引用对象 +0x1c 名字非空）后
//!   `FUN_6f0512e0`（COM 式 AddRef/Release/赋值）——计数登记 [`ApplySlot::adopt_calls`]，
//!   守卫计数 [`ApplySlot::guard_calls`]（两者不必 1:1，如实分开）；
//! - 点设置对 `FUN_6f0758c0`/`FUN_6f075a20`（锚点名+相对名，模板 +0xbc/+0xc0 与
//!   +0xcc/+0xd0 两点对）——计数登记 [`ApplySlot::point_set_calls`]。
//!
//! BASE 槽自身无拷贝对，是 WITHCHILDREN 子帧克隆链宿主（外守卫 `*(T+0x34)!=0`，
//! 遍历模板 +0x44 兄弟链，按名查帧定义→帧型工厂派发（`FUN_6f07a990` 走注册表
//! 33 槽 + 运行时派生表兜底）→挂树 `FUN_6f071cf0`，E-0053 事实⑥）。
//!
//! 第四面：**属性派发静态注册表**（E-0073，消费 E-0066+E-0069）——Frame 语句处理器
//! 属性环（FUN_6f0785b0）逐属性查**每型哈希行**（`DAT_6fbb898c+类型id(+0x2c)×0x430`，
//! 未命中查全局兜底表）；行由惰性初始化器 FUN_6f07ac70 从静态表 [`ATTR_TABLE_VA`]
//! ×170 条建出——`test 帧+0x48掩码, 1<<(bit&31)` 过滤（bit==32 经 shl 截断别名到
//! 位 0）。静态表首条 `{bit=0, token=0x189, fnA=默认工厂}`：**0x6f956ff0 是属性
//! 注册表首条而非 E-0016 所记类型注册表终哨**（类型注册表实止 0x6f956fe8；默认
//! 工厂兼任 0x189 属性 token 的处理器）。字段布局 {bit@+0, token@+4, fnA@+8,
//! valB@+0xc, valC@+0x10}×步进 0x14（E-0066 建表器反汇编：node+0x18=条目+8、
//! 行数组2=条目+0x10、行数组3=条目+0xc、行数组4 恒 0）。
//!
//! 第五面：**属性名映射**（E-0079，消费 E-0069 名单 + E-0086 字典）——
//! [`ATTR_TOKEN_NAMES`] 载 154 个去重属性 token 的关键字名（DFA trie 全接受串
//! 枚举 ∩ .rdata 字典 = 154/154 回环），[`attr_token_name`] 二分查询；字典表
//! [`ATTR_DICT_VA`] 78 条 × 24B × 3 槽 {名, 列值}，**列值 = 词法 token + 1**
//! （E-0079 活档直读勘误 E-0011/E-0086 的 2 槽布局错读），逐条互证见
//! tests/framedef_e0079.rs。
//!
//! 未证处不实现/不解释：IFD→包装桥接调用链（命名层双射不等于创建路径闭合）、
//! `+0x48` 位掩码初始化规则（类型相容判据，不得据此宣称祖先闭包语义）、无包装
//! 8 型运行时创建路径、默认工厂两助手体（FUN_6f07f950/FUN_6f07f860）逐体语义、
//! 未归类 helper（0x6f075990、共享尾块 0x6f08dcd0 族等）逐体语义；属性面的
//! 全局兜底表（DAT_6fbb906c/9074）填充方、数组2/3 消费方与语义、bit==32 六条
//! 的别名注册语义、FUN_6f078700 前置
//! 检查与 FUN_6f07b040 GetOrAdd 体、Frame 语句处理器栈副本（0x101 dword）消费方。

// ===== 子模块（2026-11-14 规范一致性重构续班拆出；crate::framedef::* 经 re-export 路径零变） =====

pub mod attr_dispatch;
pub mod attr_names;
pub mod layers;

pub use attr_dispatch::*;
pub use attr_names::*;
pub use layers::*;
