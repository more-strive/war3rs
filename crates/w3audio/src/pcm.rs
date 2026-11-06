//! 样本级解码（A2）：WAV/MP3 字节 → 统一交织 i16 样本形 [`Pcm`]。
//!
//! 语料定案（A0/A1，`w3cli audio scan` 全量实证）：WAV 全 PCM 16bit
//! （22 050 Hz 单声道绝对主流）、MP3 全 MPEG1 Layer III（44 100 Hz）。
//! 解码遵循同一事实基线——WAV 只收 tag 1 + 16bit（其余诚实报错不臆造）；
//! MP3 经 symphonia 解码（第三方纯 Rust，zune-jpeg 先例），进解码器前先走
//! 自家帧走读 [`crate::mp3::probe`] 把尾部不成帧残余（ID3v1 "TAG"/零垫）剪掉。
//!
//! 播放不在此层：[`Pcm`] 只是数据（客户端消费归 w3game 的 `audio` 特性）；
//! [`Pcm::resample_linear`] 供输出侧对齐设备采样率（rodio 的 Sink 不代做）。

/// 解码产物：交织 i16 样本（L R L R…）+ 采样参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pcm {
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

impl Pcm {
    /// 时长（秒）。零声道/零采样率按无值处理（0.0）。
    pub fn duration_secs(&self) -> f64 {
        if self.channels == 0 || self.sample_rate == 0 {
            return 0.0;
        }
        (self.samples.len() / self.channels as usize) as f64 / self.sample_rate as f64
    }

    /// 峰值幅值（|样本| 最大值；静音检测用）
    pub fn peak(&self) -> i16 {
        self.samples
            .iter()
            .map(|s| s.unsigned_abs() as u32)
            .max()
            .unwrap_or(0)
            .min(i16::MAX as u32) as i16
    }

    pub fn is_silent(&self) -> bool {
        self.samples.iter().all(|s| *s == 0)
    }

    /// 线性插值重采样（逐帧 = 每声道一组，声道数不变）。
    ///
    /// 输出帧数 = ceil(输入帧数 · to / from)（时长守恒）；同率原样克隆。
    /// 纯算术（客户端表现面，无 §5.5 确定性约束；f64 参与插值）。
    pub fn resample_linear(&self, to: u32) -> Pcm {
        if to == self.sample_rate || self.samples.is_empty() || self.channels == 0 {
            return self.clone();
        }
        let ch = self.channels as usize;
        let in_frames = self.samples.len() / ch;
        let out_frames = (in_frames as u64 * to as u64).div_ceil(self.sample_rate as u64) as usize;
        let step = self.sample_rate as f64 / to as f64;
        let mut samples = Vec::with_capacity(out_frames * ch);
        for f in 0..out_frames {
            let pos = f as f64 * step;
            let i = pos as usize;
            let t = pos - i as f64;
            let i0 = i.min(in_frames - 1);
            let i1 = (i + 1).min(in_frames - 1);
            for c in 0..ch {
                let a = self.samples[i0 * ch + c] as f64;
                let b = self.samples[i1 * ch + c] as f64;
                let v = a + (b - a) * t;
                samples.push(v.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16);
            }
        }
        Pcm {
            sample_rate: to,
            channels: self.channels,
            samples,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("WAV 走读失败：{0}")]
    Wav(#[from] crate::wav::Error),
    #[error("MP3 走读失败：{0}")]
    Mp3(#[from] crate::mp3::Error),
    #[error("fmt tag {0} 非 PCM（语料定案恒 tag 1；其他形诚实拒收不臆造）")]
    NotPcm(u16),
    #[error("位深 {0} 非 16bit（语料定案恒 16）")]
    Not16Bits(u16),
    #[error("声道数 0 非法")]
    ZeroChannels,
    #[error("不是 WAV/MP3（{0} 字节原样，magic 不符）")]
    NotAudio(usize),
    #[error("无音轨或零样本")]
    NoAudio,
    #[error("MP3 解码失败：{0}")]
    Decode(String),
}

/// 按 magic 分派解码（`.wav`/`.mp3` 扩展名只是提示，真身以字节为准——
/// 与 w3cli `audio` 命令域的 classify 同一口径）。
pub fn decode(data: &[u8]) -> Result<Pcm, Error> {
    if data.len() >= 12 && &data[0..4] == b"RIFF" {
        return decode_wav(data);
    }
    let looks_mp3 = data.len() >= 4
        && (data[0] == b'I' && data[1] == b'D' && data[2] == b'3'
            || (data[0] == 0xFF && data[1] & 0xE0 == 0xE0));
    if looks_mp3 {
        return decode_mp3(data);
    }
    Err(Error::NotAudio(data.len()))
}

/// 解码 PCM WAV（tag 1 + 16bit；data 区直取 i16 LE——WAV 的「解码」只有字节序）。
pub fn decode_wav(data: &[u8]) -> Result<Pcm, Error> {
    let w = crate::wav::parse(data)?;
    if w.format_tag != 1 {
        return Err(Error::NotPcm(w.format_tag));
    }
    if w.bits_per_sample != 16 {
        return Err(Error::Not16Bits(w.bits_per_sample));
    }
    if w.channels == 0 {
        return Err(Error::ZeroChannels);
    }
    let body = &data[w.data_offset..w.data_offset + w.data_len];
    let samples: Vec<i16> = body
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect();
    Ok(Pcm {
        sample_rate: w.sample_rate,
        channels: w.channels,
        samples,
    })
}

/// 解码 MP3（MPEG1 Layer III）。
///
/// 先 [`crate::mp3::probe`] 走读（错误点名准、便宜）：尾部不成帧残余在此剪掉，
/// 不喂给解码器；随后 symphonia 逐包解到流尽。坏帧跳过不炸整条
/// （语料 65 万帧量级，个别帧坏如实继续）。
pub fn decode_mp3(data: &[u8]) -> Result<Pcm, Error> {
    let info = crate::mp3::probe(data)?;
    let trimmed = &data[..data.len() - info.trailing];

    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::errors::Error as SymError;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    // MediaSource 要 'static：Cursor 持一份拷贝（调用方多为工具面全量扫描，
    // 单条几 MB 内，多一次拷贝可接受——换来 decode 对 &[u8] 的干净签名）
    let mss = MediaSourceStream::new(
        Box::new(std::io::Cursor::new(trimmed.to_vec())),
        Default::default(),
    );
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &Default::default(), &MetadataOptions::default())
        .map_err(|e| Error::Decode(e.to_string()))?;
    let mut reader = probed.format;
    let track = reader.default_track().ok_or(Error::NoAudio)?;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| Error::Decode(e.to_string()))?;

    let mut sample_rate = track.codec_params.sample_rate;
    let mut channels = track.codec_params.channels.map(|c| c.count() as u16);
    // track 借了 reader——循环里只剩 id 要用，先拷出来还给 reader 可变性
    let track_id = track.id;
    let mut samples: Vec<i16> = Vec::new();
    loop {
        let packet = match reader.next_packet() {
            Ok(p) => p,
            // 流尽（symphonia 用 UnexpectedEof 表达正常读完）
            Err(SymError::IoError(ref e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(Error::Decode(e.to_string())),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymError::DecodeError(_)) => continue,
            Err(e) => return Err(Error::Decode(e.to_string())),
        };
        let spec = *decoded.spec();
        sample_rate = sample_rate.or(Some(spec.rate));
        channels = channels.or(Some(spec.channels.count() as u16));
        let mut buf = SampleBuffer::<i16>::new(decoded.frames() as u64, spec);
        buf.copy_interleaved_ref(decoded);
        samples.extend_from_slice(buf.samples());
    }
    Ok(Pcm {
        sample_rate: sample_rate.ok_or(Error::NoAudio)?,
        channels: channels.ok_or(Error::NoAudio)?,
        samples,
    })
}

#[cfg(test)]
mod tests;
