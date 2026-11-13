//! PCM 段切分器（纯函数）：流式字节 → 定长段 SHA-256 记录。
//!
//! 段哈希口径（E-0107/ADR-0001 §决策 4 音频维）：原始 PCM 字节（静音按全零
//! 计，见 session 层约定）按固定样本数切段，段内字节 SHA-256。滑窗对齐
//! 宽度是 diff 侧接口参数，本层只产段。
//!
//! 样本钟：段 `t_us` = 段首累计每声道样本数换算微秒（`samples * 1e6 / sample_rate`），
//! 与墙钟无关；帧/事件 `t_us` 为 QPC 墙钟相对值（schema 约定两钟域不混算，
//! 对齐窗口按段序号计）。

use sha2::{Digest, Sha256};

/// 一段 PCM 的哈希记录（未编号；编号由 assemble 按 t_us 重排时统一赋）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawSegment {
    /// 段首样本钟位置（微秒）。
    pub t_us: u64,
    /// 段首边界样本序（自流起点累计的每声道样本数；精确无舍入——
    /// K2 标定期段边界绝对时标的锚定输入）。
    pub start_sample: u64,
    /// 本段每声道样本数（尾段允许不足）。
    pub samples_per_channel: u32,
    /// 混音格式标识（如 `"f32le_48000_2"`）。
    pub format: String,
    /// 段原始 PCM 字节 SHA-256（小写十六进制）。
    pub sha256: String,
    /// 段首边界绝对时标（UNIX epoch 微秒；由 pcm 捕获线程按 WASAPI
    /// qpcPosition 锚+样本钟线性内推填写；锚不可得=None）。
    pub boundary_epoch_us: Option<u64>,
}

/// 段切分器。`seg_bytes` 必须是 `block_align` 的整数倍（帧对齐，防劈开样本）。
pub struct PcmSegmenter {
    seg_bytes: usize,
    buf: Vec<u8>,
    /// 已消费的每声道样本数（含已产出段 + 缓冲内未满段）。
    consumed_samples: u64,
    samples_per_seg: u32,
    sample_rate: u32,
    block_align: usize,
    format: String,
}

impl PcmSegmenter {
    /// 新切分器。`block_align` = 单采样帧字节数（声道数 × 每样本字节）。
    pub fn new(
        seg_ms: u32,
        sample_rate: u32,
        block_align: usize,
        format: String,
    ) -> Result<Self, String> {
        if seg_ms == 0 || sample_rate == 0 || block_align == 0 {
            return Err("seg_ms/sample_rate/block_align 必须为正".into());
        }
        // seg_ms * rate 可能在 u32 溢出（ms 很大时），用 u64 计算。
        let samples_per_seg_u64 = (seg_ms as u64) * (sample_rate as u64) / 1000;
        if samples_per_seg_u64 == 0 {
            return Err("段样本数为 0（seg_ms 或 sample_rate 过小）".into());
        }
        let seg_bytes_u64 = samples_per_seg_u64 * (block_align as u64);
        if seg_bytes_u64 > usize::MAX as u64 {
            return Err("段字节数超出平台域".into());
        }
        let seg_bytes = seg_bytes_u64 as usize;
        if seg_bytes % block_align != 0 {
            return Err("段字节数未按采样帧对齐".into());
        }
        Ok(PcmSegmenter {
            seg_bytes,
            buf: Vec::with_capacity(seg_bytes * 2),
            consumed_samples: 0,
            samples_per_seg: samples_per_seg_u64 as u32,
            sample_rate,
            block_align,
            format,
        })
    }

    /// 送入一段 PCM 字节（长度必须是 block_align 整数倍——捕获回调按帧给数据），
    /// 返回因本次送入而切满的段。
    pub fn feed(&mut self, data: &[u8]) -> Result<Vec<RawSegment>, String> {
        if data.len() % self.block_align != 0 {
            return Err(format!(
                "PCM 数据长度 {} 不是采样帧（{} 字节）整数倍",
                data.len(),
                self.block_align
            ));
        }
        self.buf.extend_from_slice(data);
        let mut out = Vec::new();
        while self.buf.len() >= self.seg_bytes {
            let seg: Vec<u8> = self.buf.drain(..self.seg_bytes).collect();
            out.push(self.emit(&seg, self.samples_per_seg));
        }
        Ok(out)
    }

    /// 结束：剩余不足一段的缓冲作为尾段产出（不足一采样帧的字节不会存在——
    /// feed 已按帧校验）。空尾返回 None。
    pub fn finish(&mut self) -> Option<RawSegment> {
        if self.buf.is_empty() {
            return None;
        }
        let bytes = std::mem::take(&mut self.buf);
        let frames = bytes.len() / self.block_align;
        Some(self.emit(&bytes, frames as u32))
    }

    fn emit(&mut self, seg: &[u8], samples: u32) -> RawSegment {
        let t_us = (self.consumed_samples * 1_000_000) / (self.sample_rate as u64);
        let start_sample = self.consumed_samples;
        self.consumed_samples += samples as u64;
        let mut h = Sha256::new();
        h.update(seg);
        let digest = h.finalize();
        RawSegment {
            t_us,
            start_sample,
            samples_per_channel: samples,
            format: self.format.clone(),
            sha256: hex_lower(&digest),
            // 边界时标由捕获线程（持有时钟与 WASAPI qpcPosition 锚）回填。
            boundary_epoch_us: None,
        }
    }
}

/// 字节 → 小写十六进制（无第三方 hex 依赖）。
pub fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg16() -> PcmSegmenter {
        // 段 10ms @ 48000Hz，16bit 立体声（block_align=4）→ 每段 480 样本、1920 字节。
        PcmSegmenter::new(10, 48_000, 4, "s16le_48000_2".into()).unwrap()
    }

    #[test]
    fn cuts_exact_segments() {
        let mut s = seg16();
        let one = vec![0u8; 1920];
        let mut all = Vec::new();
        for _ in 0..2 {
            all.extend_from_slice(&one); // 前两段同内容
        }
        let mut last = one.clone();
        last[0] = 7; // 第三段异内容
        all.extend_from_slice(&last);
        let mut segs = s.feed(&all).unwrap();
        if let Some(tail) = s.finish() {
            segs.push(tail);
        }
        assert_eq!(segs.len(), 3, "整段 3 段喂入后无尾段");
        for (i, seg) in segs.iter().enumerate() {
            assert_eq!(seg.samples_per_channel, 480);
            assert_eq!(seg.t_us, (i as u64) * 10_000);
            // 段首边界样本序精确（K2 时标锚定输入）。
            assert_eq!(seg.start_sample, (i as u64) * 480);
            assert_eq!(seg.boundary_epoch_us, None);
        }
        // 同内容同哈希；异内容异哈希。
        assert_eq!(segs[0].sha256, segs[1].sha256);
        assert_ne!(segs[0].sha256, segs[2].sha256);
        assert_eq!(segs[0].sha256.len(), 64);
    }

    #[test]
    fn partial_tail_emitted_with_real_sample_count() {
        let mut s = seg16();
        let segs = s.feed(&vec![7u8; 960]).unwrap();
        assert!(segs.is_empty(), "不足一段不产出");
        let tail = s.finish().unwrap();
        assert_eq!(tail.samples_per_channel, 240);
        assert_eq!(tail.t_us, 0);
        assert_eq!(tail.start_sample, 0);
    }

    #[test]
    fn rejects_unaligned_feed() {
        let mut s = seg16();
        assert!(s.feed(&vec![0u8; 3]).is_err());
    }

    #[test]
    fn sample_clock_advances_across_feeds() {
        let mut s = seg16();
        let s1 = s.feed(&vec![1u8; 1920]).unwrap();
        let s2 = s.feed(&vec![2u8; 1920]).unwrap();
        assert_eq!(s1.len(), 1);
        assert_eq!(s2.len(), 1);
        assert_eq!(s2[0].t_us, 10_000);
        assert_eq!(s2[0].start_sample, 480);
    }

    #[test]
    fn hex_lower_known_value() {
        assert_eq!(hex_lower(&[0x00, 0xff, 0x10]), "00ff10");
    }
}
