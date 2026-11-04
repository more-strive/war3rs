//! chunk 目录：只认 tag / size / 偏移，不解载荷。
//!
//! tag 是四个 ASCII 字节（如 `SEQS`），载荷长度由紧随其后的 u32 给出。
//! 未知 tag **不报错**：新版本模型会带重制版新增的 chunk（如 `CORN`），
//! 解析器要能如实列出而不被它们卡住。

use std::fmt;

/// 四字符 chunk 标签
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tag(pub [u8; 4]);

impl Tag {
    /// 展示用名（非 ASCII 字节按替换字符输出，不 panic）
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.0).into_owned()
    }

    /// 已知 chunk 的中文说明；未知返回 None（不是错误）
    pub fn describe(&self) -> Option<&'static str> {
        Some(match &self.0 {
            b"VERS" => "版本",
            b"MODL" => "模型信息",
            b"SEQS" => "动画序列",
            b"GLBS" => "全局序列",
            b"MTLS" => "材质",
            b"TEXS" => "贴图表",
            b"TXAN" => "贴图动画",
            b"GEOS" => "网格",
            b"GEOA" => "网格动画",
            b"BONE" => "骨骼",
            b"LITE" => "灯光",
            b"HELP" => "辅助节点",
            b"ATCH" => "附着点",
            b"PIVT" => "轴心点",
            b"PREM" => "粒子发射器（旧）",
            b"PRE2" => "粒子发射器",
            b"RIBB" => "飘带",
            b"EVTS" => "事件对象",
            b"CLID" => "碰撞形状",
            b"BPOS" => "绑定姿势",
            b"CAMS" => "相机",
            b"FAFX" => "面特效",
            b"CORN" => "粒子（重制）",
            _ => return None,
        })
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

impl fmt::Debug for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.name())
    }
}

/// chunk 目录项：载荷在字节流里的位置与长度
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    pub tag: Tag,
    /// 载荷起点（含前置偏移在内的绝对偏移）
    pub offset: usize,
    /// 载荷长度（字节）
    pub size: usize,
}
