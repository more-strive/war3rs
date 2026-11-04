//! w3assets —— War3 客户端资产解析（当前：MDX 模型）
//!
//! 分层纪律（[docs/ART3D.md](../../docs/ART3D.md) §3）：
//!
//! - **只做「字节 → 结构化数据」**，不依赖 `w3mpq`：MPQ 抽取留在 `w3cli`，
//!   本 crate 的测试用合成语料即可跑，不需要游戏安装（真语料 e2e 在 CLI 侧）
//! - **BLP 复用 [`w3formats::blp`]**，不重复实现、也不搬 crate——它是多轨道
//!   都会碰的公共文件，搬动只会制造无谓冲突
//! - **解析必须 no-panic**：任何越界/畸形输入返回错误而不 panic，与
//!   `w3formats` 的 fuzz 契约同规格（MDX 靶在 R0 接入 `w3fuzz`）
//! - 渲染不需要位级一致（ARCHITECTURE §2），但**本 crate 不产生任何客户端状态**：
//!   它只解文件，动画/动作的选择归协议与渲染层

pub mod mdx;

pub use mdx::{Chunk, Mdx, Sequence, Tag, Texture};
