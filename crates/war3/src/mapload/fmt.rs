//! W3E/W3I 解析族共享：显式错误面 + 引擎流游标（E-0212 刀15）。

/// 刀15 W3E/W3I 解析族显式错误面。
///
/// 与引擎原语差异注记：引擎读原语（FUN_6f04d310 边界检查失败）为**软缺省**
/// （不消费不写入，FUN_6f708620 尾段在 DotA v25 截断语料上实证）；本族仅在
/// 结构必需读（魔法/版本/头/计数段）上把软缺省升为显式错误（产品严格面，
/// 语料六图全良构不触发），字段级可选读保持 Option 软缺省原样透出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapFmtError {
    /// 结构必需读遇流尾（引擎原语此处为软缺省；产品升错误，见类型注记）。
    UnexpectedEof { need: usize, at: usize, len: usize },
    /// w3e 魔法 4B 逐字节比对不符（DAT_6fa583ac 查表；读翼返 0 面）。
    W3eMagicMismatch { got: [u8; 4] },
    /// w3e 版本出引擎门 [3,11]（FUN_6f72ee70 门 `(1<ver)&&(ver-3<9)`）。
    W3eVersionOutside { got: u32 },
    /// w3i 版本门（FUN_6f708620：`ver > 0x19 → LAB_6f70924d` 失败返回）。
    W3iVersionRejected { got: u32 },
    /// w3i 版本域（@0 u32）缺失。
    W3iTruncated { need: usize, at: usize, len: usize },
}

impl core::fmt::Display for MapFmtError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            MapFmtError::UnexpectedEof { need, at, len } => write!(
                f,
                "流尾 @ {at}：需 {need}B，仅余 {}B",
                len.saturating_sub(*at)
            ),
            MapFmtError::W3eMagicMismatch { got } => {
                write!(f, "w3e 魔法不符：{got:02x?}（应为 W3E!）")
            }
            MapFmtError::W3eVersionOutside { got } => {
                write!(f, "w3e 版本 {got} 出引擎门 [3,11]")
            }
            MapFmtError::W3iVersionRejected { got } => {
                write!(f, "w3i 版本 {got} > 25 被版本门拒")
            }
            MapFmtError::W3iTruncated { need, at, len } => {
                write!(
                    f,
                    "w3i 版本域缺失 @ {at}：需 {need}B，仅余 {}B",
                    len.saturating_sub(*at)
                )
            }
        }
    }
}

impl std::error::Error for MapFmtError {}

/// 引擎流游标（FUN_6f04d310 边界检查 + 指针前移语义镜像；EOF=软缺省）。
///
/// 读原语宽度定谳（raw e0212d15c/d/e 伪码同体）：1B=d380/d3b0；2B=d3e0；
/// 4B=d460/d490/d520/d4c0/d4f0（五名同体）；cstr=dcb0（逐字节至 NUL 含 NUL
/// 消费或 cap 封顶；EOF 尾 *dest=0）。`u16` 尚无引擎体直证（d3e0 宽度由
/// v11 tile 六图尺寸等式+局部类型双证），故不对私。
pub struct FmtCursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> FmtCursor<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    /// 已消费字节数。
    pub fn position(&self) -> usize {
        self.pos
    }

    /// 未消费字节数（DotA w3i 实测有 1B 残留：引擎软缺省段缺席）。
    pub fn remaining(&self) -> usize {
        self.buf.len() - self.pos
    }

    fn need(&self, n: usize) -> bool {
        self.pos + n <= self.buf.len()
    }

    pub(crate) fn u8(&mut self) -> Option<u8> {
        if !self.need(1) {
            return None;
        }
        let v = self.buf[self.pos];
        self.pos += 1;
        Some(v)
    }

    pub(crate) fn u16(&mut self) -> Option<u16> {
        if !self.need(2) {
            return None;
        }
        let v = u16::from_le_bytes(self.buf[self.pos..self.pos + 2].try_into().unwrap());
        self.pos += 2;
        Some(v)
    }

    pub(crate) fn u32(&mut self) -> Option<u32> {
        if !self.need(4) {
            return None;
        }
        let v = u32::from_le_bytes(self.buf[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Some(v)
    }

    /// cstr（FUN_6f04dcb0 镜像）：至 NUL（含 NUL 消费）或 cap 封顶；
    /// 返回 (内容, 是否遇到 NUL/封顶正常终止)。EOF=空内容缺省（引擎 *dest=0）。
    pub(crate) fn cstr(&mut self, cap: usize) -> (Vec<u8>, bool) {
        let mut out = Vec::new();
        while out.len() < cap {
            let Some(b) = self.u8() else {
                return (out, false);
            };
            if b == 0 {
                return (out, true);
            }
            out.push(b);
        }
        (out, true)
    }

    pub(crate) fn fourcc(&mut self) -> Option<[u8; 4]> {
        if !self.need(4) {
            return None;
        }
        let v = self.buf[self.pos..self.pos + 4].try_into().unwrap();
        self.pos += 4;
        Some(v)
    }

    /// 结构必需读：软缺省升显式错误（见 [`MapFmtError`] 注记）。
    pub(crate) fn need_u32(&mut self) -> Result<u32, MapFmtError> {
        self.u32().ok_or(MapFmtError::UnexpectedEof {
            need: 4,
            at: self.pos,
            len: self.buf.len(),
        })
    }
}
