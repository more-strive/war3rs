//! ⑥ 基建线：解析器 no-panic 契约的库内 fuzz 手柄。
//!
//! **契约**：解析器（w3mpq/w3formats/w3proto/w3jass/w3map）对**任意字节**
//! 要么返回 `Err` 要么成功——panic 即 bug。它们的输入全是不可信数据（用户
//! 塞进来的地图文件、TCP 上收到的帧、录像流、地图内嵌 JASS），一个 panic
//! 就是服务端/CLI 的一次崩溃。
//!
//! **为什么是库内确定性手柄而不是 cargo-fuzz**：仓库无 CI（门禁全在
//! 本地跑），libFuzzer/nightly 的基建成本换不来门禁纪律的收益；这里用
//! 固定种子 + 真图语料种子，`cargo test -p w3fuzz` 即完整跑一轮，
//! 失败时 panic 消息带种子与迭代号**逐位可复现**。`W3FUZZ_MULT=<k>`
//! 环境变量放大迭代预算做本地深跑（k 钳 1..=1000）。
//!
//! 引擎是 splitmix64（与 `interp/rng.rs` 的 2.2b port 前身同规格），
//! 零依赖、纯位运算；变异位点一半均匀全长、一半偏向前 1 KiB 结构
//! 头部（magic/长度字段是经典攻击面），增长有硬上限（分配守卫）。

pub mod mutate;
