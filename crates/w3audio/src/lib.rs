//! w3audio —— War3 客户端声音资产解析（轨道⑨，[AUDIO.md](../../docs/AUDIO.md)）。
//!
//! 与 `w3assets` 同一套纪律：只吃 `&[u8]`，不依赖 `w3mpq`——MPQ 抽取在
//! `w3cli`（`art.rs` 级联）。A0 只做结构走读（格式档案），样本解码归 A1/A2。
//!
//! - [`wav`]：RIFF/WAVE——fmt tag/声道/采样率/位深 + chunk 目录走读。
//! - [`mp3`]：帧走读——ID3v2 跳过 + 帧头直方图，逐帧「恰好耗尽」校验。
//! - [`pcm`]：样本级解码（A2）——WAV 直取 / MP3 经 symphonia，统一交织
//!   i16 样本形 [`pcm::Pcm`]；消费侧在 w3game 的 `audio` 特性。

pub mod mp3;
pub mod pcm;
pub mod wav;
