//! w3audio —— War3 客户端声音资产解析（轨道⑨，[AUDIO.md](../../docs/AUDIO.md)）。
//!
//! 与 `w3assets` 同一套纪律：只吃 `&[u8]`，不依赖 `w3mpq`——MPQ 抽取在
//! `w3cli`（`art.rs` 级联）。A0 只做结构走读（格式档案），样本解码归 A1/A2。
//!
//! - [`wav`]：RIFF/WAVE——fmt tag/声道/采样率/位深 + chunk 目录走读。
//! - [`mp3`]：帧走读——ID3v2 跳过 + 帧头直方图，逐帧「恰好耗尽」校验。
//! - [`pcm`]：样本级解码（A2）——WAV 直取 / MP3 经 symphonia，统一交织
//!   i16 样本形 [`pcm::Pcm`]；消费侧在 w3game 的 `audio` 特性。
//! - [`sound_table`]：`UnitAckSounds.slk` 声音表（A3a）——声音名 → 文件名列表
//!   + 播放参数（音量/音高/通道/3D 距离/旗标），事件分组按行名后缀推导。
//! - [`unit_sound`]：`Units\unitUI.slk` 单位绑定（A3b）——单位 → 声音集 /
//!   武器音 / 受击材质；命中音 = 攻击者武器音 + 目标材质，查 `UnitCombatSounds`。

pub mod anim_sound;
pub mod mp3;
pub mod pcm;
pub mod sound_table;
pub mod unit_sound;
pub mod wav;
