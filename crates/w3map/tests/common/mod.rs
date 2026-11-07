//! 集成测试公用：内存 VFS 与最小段字节构造器
//!
//! 构造器从 w3formats 各格式单测里的样本复制精简而来（跨 crate 无法引用
//! #[cfg(test)] 代码）；w3map 只关心装载编排，格式的字节级正确性由 w3formats 自己的测试保证。

use std::collections::HashMap;
use w3mpq::{MpqError, Result, VirtualFileSystem};

/// 内存"归档"：按文件名存字节，缺席返回 NotFound
pub struct MemVfs {
    files: HashMap<&'static str, Vec<u8>>,
}

impl MemVfs {
    pub fn new(files: &[(&'static str, Vec<u8>)]) -> Self {
        Self {
            files: files.iter().map(|(k, v)| (*k, v.clone())).collect(),
        }
    }
}

impl VirtualFileSystem for MemVfs {
    fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| MpqError::NotFound(path.to_string()))
    }
    fn file_exists(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }
}

/// 最小合法 TFT v25 w3i（玩家 ×2、势力 ×2）；name 可注入 TRIGSTR 引用
pub fn w3i_bytes(name: &str) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&25u32.to_le_bytes());
    b.extend_from_slice(&7i32.to_le_bytes()); // map_version
    b.extend_from_slice(&6072i32.to_le_bytes()); // editor
    b.push_str0(name);
    b.push_str0("Author");
    b.push_str0("Desc");
    b.push_str0("Any");
    b.extend_from_slice(&[0f32; 8].map(f32::to_le_bytes).concat()); // camera bounds
    b.extend_from_slice(&[0i32; 4].map(i32::to_le_bytes).concat());
    b.extend_from_slice(&64i32.to_le_bytes()); // width
    b.extend_from_slice(&64i32.to_le_bytes()); // height
    b.extend_from_slice(&(1u32 << 6).to_le_bytes()); // custom force
    b.push(b'A');
    b.extend_from_slice(&(-1i32).to_le_bytes()); // loading id
    b.push_str0(""); // loading path
    b.push_str0(""); // loading text
    b.push_str0(""); // loading title
    b.push_str0(""); // loading subtitle
    b.extend_from_slice(&0i32.to_le_bytes()); // game data set
    for _ in 0..4 {
        b.push_str0(""); // prologue 四串
    }
    b.extend_from_slice(&0i32.to_le_bytes()); // fog type
    b.extend_from_slice(&3000f32.to_le_bytes());
    b.extend_from_slice(&5000f32.to_le_bytes());
    b.extend_from_slice(&0.5f32.to_le_bytes());
    b.extend_from_slice(&[10, 20, 30, 40]); // fog rgba
    b.extend_from_slice(b"RLrf"); // weather
    b.push_str0(""); // sound env
    b.push(b'N'); // light
    b.extend_from_slice(&[1, 2, 3, 4]); // water rgba
    b.extend_from_slice(&2u32.to_le_bytes()); // 玩家数
    for (id, race) in [(0i32, 1i32), (1, 2)] {
        b.extend_from_slice(&id.to_le_bytes());
        b.extend_from_slice(&1i32.to_le_bytes()); // human
        b.extend_from_slice(&race.to_le_bytes());
        b.extend_from_slice(&1i32.to_le_bytes()); // fixed
        b.push_str0("User");
        b.extend_from_slice(&(100.0f32 + id as f32).to_le_bytes());
        b.extend_from_slice(&200.0f32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
    }
    b.extend_from_slice(&2u32.to_le_bytes()); // 势力数
    b.extend_from_slice(&1u32.to_le_bytes()); // ally
    b.extend_from_slice(&0b11u32.to_le_bytes()); // 玩家 0、1
    b.push_str0("Force 1");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.push_str0("Force 2");
    for _ in 0..4 {
        b.extend_from_slice(&0u32.to_le_bytes()); // 尾部四表全空
    }
    b
}

trait PushStr0 {
    fn push_str0(&mut self, s: &str);
}
impl PushStr0 for Vec<u8> {
    fn push_str0(&mut self, s: &str) {
        self.extend_from_slice(s.as_bytes());
        self.push(0);
    }
}

/// 3×2 tilepoint（=2×1 地块）w3e；偏移 (-512,-1024)。
/// tilepoint 高度：z00=0, z10=16, z20=32, z01=0, z11=0, z21=-256
pub fn w3e_bytes() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"W3E!");
    b.extend_from_slice(&11u32.to_le_bytes());
    b.push(b'A');
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&2u32.to_le_bytes());
    b.extend_from_slice(b"Adrt");
    b.extend_from_slice(b"Adrd");
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(b"CLdi");
    b.extend_from_slice(&3u32.to_le_bytes()); // 宽+1
    b.extend_from_slice(&2u32.to_le_bytes()); // 高+1
    b.extend_from_slice(&(-512.0f32).to_le_bytes());
    b.extend_from_slice(&(-1024.0f32).to_le_bytes());
    let mk = |h: i16, w: u16, tex: u8, var: u8, lc: u8| -> Vec<u8> {
        let mut v = Vec::with_capacity(7);
        v.extend_from_slice(&h.to_le_bytes());
        v.extend_from_slice(&w.to_le_bytes());
        v.push(tex);
        v.push(var);
        v.push(lc);
        v
    };
    // 层 0 → z=(raw−0x2000)/4−256（层项以 2 为零层基准，三源定案口径）
    b.extend(mk(8192, 0, 0x01, 0, 0)); // z=-256
    b.extend(mk(8192 + 512, 0, 0x41, 0, 0)); // z=-128 水
    b.extend(mk(8192 + 1024, 0, 0x11, 0x25, 0x21)); // z=128 坡（层 1）
    b.extend(mk(8192, 0, 0x81, 0, 0)); // z=-256 边界
    b.extend(mk(8192, 0x4000 | 9000, 0x21, 0, 0)); // z=-256 荒芜
    b.extend(mk(0, 0, 0, 0, 0)); // z=-2048-256（raw 0）
    b
}

/// 8×4 寻路格（2×1 地块 × 4）。blocked 标记 (3,2) 为禁走
pub fn wpm_bytes(block_cell_3_2: bool) -> Vec<u8> {
    use w3formats::wpm::pf_flag;
    let mut b = Vec::new();
    b.extend_from_slice(b"MP3W");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&8u32.to_le_bytes());
    b.extend_from_slice(&4u32.to_le_bytes());
    for row in 0..4 {
        for col in 0..8 {
            let mut f = 0u8;
            if block_cell_3_2 && (col, row) == (3, 2) {
                f |= pf_flag::CANT_WALK;
            }
            if row == 0 {
                f |= pf_flag::BORDER; // 底行当边界环
            }
            b.push(f);
        }
    }
    b
}

/// 单条目的 wts：STRING 0 = "Synth Map"
pub fn wts_bytes() -> Vec<u8> {
    b"STRING 0\n{\nSynth Map\n}\n".to_vec()
}
