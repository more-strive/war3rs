//! glue 通用对话框族静态面：两大分组 RTTI/vtable 注册表（Game.dll `.rdata`）。
//!
//! 证据：E-0084（静态面全表：脚本域组 17 类 + 对局内组 12 类 + 共享基族 5 类、
//! +0xb4 次 9 槽表 8 对、InstanceGenerator×TInstanceAllocator 10 对、CDialogWar3
//! 装配入口、E-0012 勘误 CAdManager 第二表）、E-0089（本实现 + 活档回归）；
//! 互证锚 E-0052（两层包装体系）、E-0055（构造基族）、E-0059（工厂链就绪门）、
//! E-0070（装配族）。
//!
//! 两大分组（E-0084 事实①）：
//! - **脚本域组**：JASS 可触发对象（CAgent 基类族）——对话框/按钮/计时器/任务/
//!   联盟 + 事件数据族 + 注册族 + 网络命令族；
//! - **对局内组**：帧类直挂——挂起/无响应/结算/聊天族，基类为 CDialog
//!   （FUN_6f0abdc0）/CFrame（FUN_6f0a0b80）/CBackdropFrame（FUN_6f0a4700）。
//!
//! 定位器约定（E-0084 事实②）：RTTI Complete Object Locator 指针存在 vtable
//! **前 4 字节（vt-4）**。`rtti::read_vtable` 的前向扫描停在「表尾指针」时，命中的
//! 其实是**下一张表**的定位器——本模块按 vt-4 回指校验 (COL, vtable) 配对，并以
//! COL→TD 名链、`COL.offset`、槽计数三面互证。
//!
//! 勘误消费（E-0089 登记）：E-0084 详情档事实① 的「CGameOverMenu 0x6f98fb4c」
//! 系沿 matrix 旧值的转录笔误——活档字节与本条自足摘要一致：
//! **CGameOverMenu→vt 0x6f990d20**（COL 0x6fa87c88）、
//! **CChatMode→vt 0x6f98fb4c**（COL 0x6fa87be0）；构造归属（0x6f380880）不变。
//!
//! 未实现（未取证，E-0084 未决①③④）：逐槽语义、运行时行为、FDF 帧装配细节、
//! 网络命令分发序（0x6f2fa030/110 消费链）、CAgent 24 槽 JASS 对象模型全貌。
//! `writers`/`embedded`/生成器工厂是反编译伪码的转录数据，活档只验「VA 落 .text」
//! 与 RTTI 面，不验调用关系（无指令级证据面）。
//!
//! E-0178 增补（2026-11-12 刀B，第十五面）：装配函数族（8 按名绑定+名字带
//! 26 处）/两层包装接线精化（CRT 桩 10 处→IG 全局带）/CAgent 24 槽静态表/
//! 59 槽族同基类判等（CDialog 基表 0x6f95b71c）/网络命令静态表——E-0084
//! 未决②③④⑤收口（勘误三则归归属窗复核，旧段原口径保留不改）。

// ===== 子模块（2026-11-14 规范一致性重构拆出/续班续拆；crate::dialog::* 经 re-export 路径零变） =====

pub mod assembly;
pub mod confirm;
pub mod face;
pub mod jass_binding;
pub mod registry;
pub mod verify;

pub use assembly::*;
pub use confirm::*;
pub use jass_binding::*;
pub use registry::*;
pub use verify::*;

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::dialog::* 经 re-export 路径零变） =====

pub mod netcmd_observer;

pub use netcmd_observer::*;
