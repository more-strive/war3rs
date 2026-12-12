//! 足迹对象 `CPathingFootprint` 与 64 单位格架吸附（C29 消费；2026-12-02 B9-W
//! 写码窗，纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0250.md` 增补八 C29；`evidence/summaries/e0250j-pathclose-asm.txt`
//! `FUN_6f200b00`／`FUN_6f211780`；真字节对拍 `evidence/summaries/e0250j-pathclose-emu.txt`
//! Sec 2（`probe_e0250j_pathclose_emu.py` `py_decode_tga_bgra`／`py_footprint_from_tga`／
//! `py_snap64`）。TGA 解码复用 [`crate::tga::decode`]（E-0046）。
//!
//! # 面
//!
//! - [`PathingFootprint::from_tga`]＝`FUN_6f200b00`：TGA→列主序 1 字节网格，
//!   `R&1→0xD2`、`G!=0→or 0x04 且 flag64|=1`、`B&1→or 0x08`，忽略 A；
//!   行数=`tga_h`（`[+8]`）、列数=`tga_w`（`[+0xc]`）、`half=(tga_h*16,tga_w*16)`
//!   （`[+0x10/+0x14]`）、网格长 `tga_h*tga_w`、列主序下标 `col*tga_h+row`。
//! - [`PathingFootprint::snap64`]＝`FUN_6f211780`：按行数/列数低位 parity 选偏移，
//!   `trunc(coord/64)*64` 归 64 格，正负象限决定 ±16。
//!
//! # 边界
//!
//! 建筑放置把网格刷入 `[pf+0x1c]` 的写站在库外（未转录），本模块只承载足迹对象本体
//! 与吸附；RLE/色映射/灰度路径按 [`crate::tga`] 结构化拒绝（不猜）。
//!
//! 足迹刷写目标网格定谳（E-0250 增补十②〔WSIM-EV13 R256〕；R257 落注）＝
//! `NIpse::CProximityMap`（ctor `FUN_6f0f89e0`：+0x28 cell 表/+0x3c 宽/+0x40 高/
//! +0x54..0x60 格界/+0x6c 内嵌 8B 数组对象/+0x98 脏位图/+0xac free head/
//! +0xb0 free count/+0xb4 代戳/+0xb8 agent 句柄）；插入站三体 `FUN_6f0fa140`
//! （197B，RET 0x10；tag==0 才置脏位）/`FUN_6f0f9a40`（145B 硬编 tag=1）/
//! `FUN_6f0f9ff0`（204B tag=2 搜索缓存）；包装六体＋tag 产者 `FUN_6f046c80`/
//! `FUN_6f046d80`＝`-(param!=0)&0x1000000`；勘误增补九②＝`FUN_6f0f4ca0` 零
//! 引用尾跳桩/`FUN_6f0f4cb0`＝4B 元素通用 append/`FUN_6f1a7430`＝句柄缓冲
//! (re)allocator〔站 0x6f1a74a6 别名写站〕。产品仍只承载足迹对象本体与吸附
//! （刷写站转录不扩面＝登记面沿留）。

pub use crate::tga::{decode, TgaError, TgaImage};

/// `CPathingFootprint`（`FUN_6f200b00` 产物；`[+0x00..]` 头部字段等价）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathingFootprint {
    /// `[+0x8]` 行数（=`tga_h`）。
    pub rows: u16,
    /// `[+0xc]` 列数（=`tga_w`）。
    pub cols: u16,
    /// `[+0x64]` `G!=0` 出现过则 1（flag64）。
    pub flag64: u32,
    /// 列主序 1 字节网格（长 `rows*cols`，下标 `col*rows + row`）。
    pub grid: Vec<u8>,
}

impl PathingFootprint {
    /// `FUN_6f200b00`：由 TGA 字节构造足迹网格。
    pub fn from_tga(raw: &[u8]) -> Result<Self, TgaError> {
        let img = decode(raw)?;
        let tga_w = img.width;
        let tga_h = img.height;
        let mut grid = vec![0u8; tga_w as usize * tga_h as usize];
        let mut flag64 = 0u32;
        for esi in 0..tga_w as usize {
            for edx in 0..tga_h as usize {
                let s = (edx * tga_w as usize + esi) * 4;
                let b = img.bgra[s];
                let g = img.bgra[s + 1];
                let r = img.bgra[s + 2];
                let mut v = if r & 1 != 0 { 0xD2 } else { 0 };
                if g != 0 {
                    v |= 0x04;
                    flag64 |= 1;
                }
                if b & 1 != 0 {
                    v |= 0x08;
                }
                // 列主序：下标 = col * rows + row。
                grid[esi * tga_h as usize + edx] = v;
            }
        }
        Ok(Self {
            rows: tga_h,
            cols: tga_w,
            flag64,
            grid,
        })
    }

    /// 半尺寸 `[+0x10/+0x14]`＝`(rows*16, cols*16)`（f32）。
    pub fn half(&self) -> [f32; 2] {
        [self.rows as f32 * 16.0, self.cols as f32 * 16.0]
    }

    /// `FUN_6f211780` 64 单位格架吸附（输入已在地图域内）。`rot` 0..3。
    pub fn snap64(&self, x: f32, y: f32, rot: u8) -> [f32; 2] {
        let fp8 = self.rows as u32;
        let fp0c = self.cols as u32;
        let (neg_x, neg_y, off_x, off_y) = if rot == 0 || rot == 2 {
            ((!fp8) & 1, (!fp0c) & 1, (fp8 >> 1) & 1, (fp0c >> 1) & 1)
        } else {
            ((!fp0c) & 1, (!fp8) & 1, (fp0c >> 1) & 1, (fp8 >> 1) & 1)
        };
        let sx = x < 0.0;
        let sy = y < 0.0;
        let mut ix = x.trunc() as i64;
        let mut iy = y.trunc() as i64;
        ix = (ix as f64 / 64.0).trunc() as i64 * 64;
        iy = (iy as f64 / 64.0).trunc() as i64 * 64;
        let off_x = if sx { -(off_x as i64) } else { off_x as i64 };
        let off_y = if sy { -(off_y as i64) } else { off_y as i64 };
        let mut rx = (ix + off_x * 32) as f32;
        let mut ry = (iy + off_y * 32) as f32;
        if neg_x == 0 {
            rx += if sx { -16.0 } else { 16.0 };
        }
        if neg_y == 0 {
            ry += if sy { -16.0 } else { 16.0 };
        }
        [rx, ry]
    }
}
