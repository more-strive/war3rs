//! `Campaigns.w3p` 玩家战役档案纯文本 INI（`CProfile`）读写与 64 位有符号十进制 `%I64d` 往返（E-0329 C1）。
//!
//! 证据：E-0329 事实①（静态探针 Q1-S1..S4/Q1-C1..C4 ＋ Unicorn 真字节往返 Q1-RT-*）：
//! - 路径：`FUN_6f20db00` 探测 `i = 1..=99999 (0x1869f)` 的 `"%sSave\Profile%d"`，首个不存在目录建目并拼接
//!   `"%s\Campaigns.w3p"`；与 `Campaigns.w3v`（`FUN_6f21a330` 任务间游戏缓存）完全独立；
//! - 磁盘门：`FUN_6f211aa0` 比对可用空间与估算尺寸，不足时弹 UI 串键 `"PROFILE_NEEDDISKSPACE"` 中止写盘；
//! - 文本格式：`FUN_6f189740`/`FUN_6f18c4e0`/`FUN_6f18c280`/`FUN_6f18c230` 以 `"wt"` 纯文本写出，无加密无压缩；
//!   节头 `"[%s]\n"`、键 `"%s="`、值含逗号 `','` 自动双引号包裹、节尾补 `"\n"`；
//! - 64 位掩码：`FUN_6f18b3c0` 按有符号十进制 `"%I64d"` 写出，`FUN_6f18b0b0` 经 `Storm.dll!#577`（`_atoi64`）读回，
//!   缺失键返回 0；`0xC8000000_00000001 → "-4035225266123964415"`、`0x08000000_00000000 → "576460752303423488"`。

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use crate::glue::campaign::{
    campaign_button_key, campaign_version_section, profile_campaign_section, CampaignCatalog,
    CampaignProgress, CustomCampaignProgressEntry,
};

/// 玩家战役进度与难度档案文件名（`0x6f9701a8`）。
pub const CAMPAIGNS_W3P_NAME: &str = "Campaigns.w3p";

/// 战役任务间游戏缓存文件名（`0x6f9670ec`，与 `Campaigns.w3p` 独立）。
pub const CAMPAIGNS_W3V_NAME: &str = "Campaigns.w3v";

/// 写盘磁盘空间不足错误 UI 串表键（`0x6f9701bc`）。
pub const PROFILE_NEEDDISKSPACE_KEY: &str = "PROFILE_NEEDDISKSPACE";

/// `FUN_6f20db00` Profile 目录编号探测上界（含，`1..=99999` / `0x1869f`）。
pub const PROFILE_DIR_MAX_INDEX: u32 = 99_999;

/// 按 `FUN_6f20db00` 格式 `"%sSave\Profile%d"` 构造玩家档案目录路径。
pub fn profile_dir_path(install_root: &str, profile_index: u32) -> String {
    format!("{install_root}Save\\Profile{profile_index}")
}

/// 按 `FUN_6f20db00` 格式 `"Profile%d"` 构造玩家档案目录短名。
pub fn profile_slot_name(profile_index: u32) -> String {
    format!("Profile{profile_index}")
}

/// 按 `FUN_6f20db00` 格式 `"%s\Campaigns.w3p"` 构造战役档案完整路径。
pub fn campaigns_w3p_path(profile_dir: &str) -> String {
    format!("{profile_dir}\\{CAMPAIGNS_W3P_NAME}")
}

/// `FUN_6f20db00` 空位探测：在 `1..=99999` 中查找首个不存在的 Profile 编号。
pub fn find_first_free_profile_slot(exists: impl Fn(u32) -> bool) -> Option<u32> {
    (1..=PROFILE_DIR_MAX_INDEX).find(|&idx| !exists(idx))
}

/// `FUN_6f18b3c0`：`u64` 位掩码按有符号 64 位十进制 `"%I64d"` 格式化。
pub fn format_mask_i64_decimal(mask: u64) -> String {
    (mask as i64).to_string()
}

/// `FUN_6f18b0b0` + `Storm.dll!#577`（`_atoi64`）：解析有符号 64 位十进制串为 `u64` 掩码。
///
/// 按 C 运行库 `_atoi64` 语义跳过前导 ASCII 空白，解析可选 `+/-` 与连续十进制数字，
/// 无有效数字时返回 0。
pub fn parse_mask_i64_decimal(raw: &str) -> u64 {
    let s = raw.trim_start();
    let (neg, digits) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = s.strip_prefix('+') {
        (false, rest)
    } else {
        (false, s)
    };
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    if end == 0 {
        return 0;
    }
    let mut acc: u64 = 0;
    for b in digits[..end].bytes() {
        acc = acc.wrapping_mul(10).wrapping_add((b - b'0') as u64);
    }
    if neg {
        acc.wrapping_neg()
    } else {
        acc
    }
}

/// `CProfile` 纯文本 INI 读写器（精确复现 `FUN_6f189740`/`FUN_6f18c4e0`/`FUN_6f18c280`/`FUN_6f18b3c0`/`FUN_6f18b0b0`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignProfileIni {
    sections: Vec<(String, Vec<(String, String)>)>,
}

impl CampaignProfileIni {
    pub fn new() -> Self {
        Self::default()
    }

    /// 写入字符串键值（同节同名键按 ASCII 忽略大小写覆盖，否则顺序追加）。
    pub fn set_string(&mut self, section: &str, key: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some((_, kvs)) = self
            .sections
            .iter_mut()
            .find(|(sec, _)| sec.eq_ignore_ascii_case(section))
        {
            if let Some((_, v)) = kvs.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
                *v = value;
            } else {
                kvs.push((key.to_string(), value));
            }
        } else {
            self.sections
                .push((section.to_string(), vec![(key.to_string(), value)]));
        }
    }

    /// 读取字符串键值（节名与键名按 ASCII 忽略大小写匹配）。
    pub fn get_string(&self, section: &str, key: &str) -> Option<&str> {
        let (_, kvs) = self
            .sections
            .iter()
            .find(|(sec, _)| sec.eq_ignore_ascii_case(section))?;
        kvs.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// `FUN_6f18b3c0`：以有符号 64 位十进制 `"%I64d"` 写入 64 位掩码。
    pub fn set_i64_mask(&mut self, section: &str, key: &str, mask: u64) {
        self.set_string(section, key, format_mask_i64_decimal(mask));
    }

    /// `FUN_6f18b0b0`：读取 64 位掩码；键不存在返回 `None`。
    pub fn get_i64_mask(&self, section: &str, key: &str) -> Option<u64> {
        self.get_string(section, key).map(parse_mask_i64_decimal)
    }

    /// `FUN_6f18b0b0` 默认回落形：键不存在返回 `0`。
    pub fn get_i64_mask_or_zero(&self, section: &str, key: &str) -> u64 {
        self.get_i64_mask(section, key).unwrap_or(0)
    }

    /// 写无符号 32 位十进制键（`ShowScreen`/`TutorialCleared`/`Difficulty` 等）。
    pub fn set_u32(&mut self, section: &str, key: &str, val: u32) {
        self.set_string(section, key, val.to_string());
    }

    /// 读无符号 32 位十进制键。
    pub fn get_u32(&self, section: &str, key: &str) -> Option<u32> {
        self.get_string(section, key)
            .and_then(|s| s.trim().parse::<u32>().ok())
    }

    /// 序列化为 `CProfile` 纯文本（`FUN_6f189740`/`FUN_6f18c4e0`/`FUN_6f18c280`）：
    /// - 节头：`"[%s]\n"`
    /// - 键值：`"%s="` + 若值含 `',' (0x2c)` 自动双引号包裹，否则裸写 + `"\n"`
    /// - 节尾补 `"\n"`
    pub fn serialize_text(&self) -> String {
        let mut out = String::new();
        for (sec, kvs) in &self.sections {
            out.push('[');
            out.push_str(sec);
            out.push_str("]\n");
            for (k, v) in kvs {
                out.push_str(k);
                out.push('=');
                if v.contains(',') {
                    out.push('"');
                    out.push_str(v);
                    out.push('"');
                } else {
                    out.push_str(v);
                }
                out.push('\n');
            }
            out.push('\n');
        }
        out
    }

    /// 从 `CProfile` 纯文本解析（兼容 LF/CRLF、UTF-8 BOM 与含逗号值的外层双引号）。
    pub fn parse_text(text: &str) -> Self {
        let mut ini = Self::new();
        let mut cur_sec = String::new();
        for raw_line in text.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                cur_sec = line[1..line.len() - 1].trim().to_string();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let val_trimmed = v.trim();
                let val = val_trimmed
                    .strip_prefix('"')
                    .and_then(|t| t.strip_suffix('"'))
                    .unwrap_or(val_trimmed);
                if !cur_sec.is_empty() && !key.is_empty() {
                    ini.set_string(&cur_sec, key, val);
                }
            }
        }
        ini
    }

    /// `FUN_6f211aa0` 磁盘剩余空间检查门（估算落盘字节数；不足返 `Err("PROFILE_NEEDDISKSPACE")`）。
    pub fn check_disk_space(&self, available_bytes: u64) -> Result<usize, &'static str> {
        let est = self.serialize_text().len();
        if available_bytes < est as u64 {
            Err(PROFILE_NEEDDISKSPACE_KEY)
        } else {
            Ok(est)
        }
    }

    /// 纯文本 `"wt"` 落盘（可选外部磁盘可用空间检查，模拟 `FUN_6f211aa0` + `FUN_6f18c230`）。
    pub fn write_to_file_checked(
        &self,
        path: &Path,
        available_bytes: Option<u64>,
    ) -> Result<usize, ProfileWriteError> {
        let text = self.serialize_text();
        if let Some(avail) = available_bytes {
            if avail < text.len() as u64 {
                return Err(ProfileWriteError::NeedDiskSpace(PROFILE_NEEDDISKSPACE_KEY));
            }
        }
        std::fs::write(path, text.as_bytes()).map_err(ProfileWriteError::Io)?;
        Ok(text.len())
    }

    /// 从磁盘读取纯文本 `Campaigns.w3p`。
    pub fn read_from_file(path: &Path) -> io::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::parse_text(&text))
    }

    /// 将 `CampaignProgress`（含官方战役 64 位掩码与可选自定义战役进度表）序列化为 `CampaignProfileIni`。
    pub fn from_campaign_progress(
        progress: &CampaignProgress,
        catalog: &CampaignCatalog,
        custom_entries: &BTreeMap<String, CustomCampaignProgressEntry>,
    ) -> Self {
        let mut ini = Self::new();
        let sec = &progress.section_name;
        ini.set_string(sec, "PlayerName", &progress.player_name);
        ini.set_u32(sec, "ShowScreen", progress.show_screen);
        ini.set_u32(sec, "TutorialCleared", progress.tutorial_cleared);
        ini.set_u32(sec, "Difficulty", progress.difficulty);
        for (idx, camp) in catalog.campaigns.iter().enumerate() {
            ini.set_i64_mask(sec, &camp.section_name, progress.mask(idx));
        }
        for (custom_key, entry) in custom_entries {
            ini.set_i64_mask(custom_key, "Mask", entry.mask);
            ini.set_u32(custom_key, "SaveCount", entry.save_count);
            ini.set_u32(custom_key, "Difficulty", entry.difficulty);
        }
        ini
    }

    /// 从 `CampaignProfileIni` 还原 `CampaignProgress`（缺失键自动按 `DefaultOpen` 或 0 回落）。
    pub fn to_campaign_progress(
        &self,
        version: u32,
        catalog: &CampaignCatalog,
    ) -> CampaignProgress {
        let sec = profile_campaign_section(version);
        let player_name = self
            .get_string(&sec, "PlayerName")
            .unwrap_or_default()
            .to_string();
        let show_screen = self.get_u32(&sec, "ShowScreen").unwrap_or(0);
        let tutorial_cleared = self.get_u32(&sec, "TutorialCleared").unwrap_or(0);
        let difficulty = self.get_u32(&sec, "Difficulty").unwrap_or(1);
        let masks = catalog
            .campaigns
            .iter()
            .map(|camp| self.get_i64_mask_or_zero(&sec, &camp.section_name))
            .collect();
        CampaignProgress {
            player_name,
            section_name: sec,
            show_screen,
            tutorial_cleared,
            difficulty,
            masks,
        }
    }

    /// 从 `CampaignProfileIni` 读指定 `"%s_%s"` 键对应的自定义战役进度条目。
    pub fn get_custom_campaign_entry(
        &self,
        custom_key: &str,
    ) -> Option<CustomCampaignProgressEntry> {
        let mask = self.get_i64_mask(custom_key, "Mask")?;
        Some(CustomCampaignProgressEntry {
            mask,
            save_count: self.get_u32(custom_key, "SaveCount").unwrap_or(0),
            difficulty: self.get_u32(custom_key, "Difficulty").unwrap_or(1),
        })
    }
}

/// `Campaigns.w3p` 写盘错误（含磁盘空间不足原版 UI 键）。
#[derive(Debug)]
pub enum ProfileWriteError {
    NeedDiskSpace(&'static str),
    Io(io::Error),
}

// ===== 自定义战役档案节对象与按钮可见性落盘键空间 =====
// （E-0323 增补 CAM-EV2 ⑴–⑸，2026-12-11 battle R229；证据锚见各条目。）

/// `FUN_6f18ac30` 值解析（ProfileInternal 键值链 `FUN_6f18aff0`→`FUN_6f1897b0`
/// →`FUN_6f18ac30`）——Button 键空间可达支＝`strtol` base 0：跳过前导 ASCII
/// 空白、可选 `+/-`，`0x`/`0X` 前缀十六进制、`0` 前缀八进制、其余十进制，
/// 无有效数字返 0。另一支（首字节 `0x27` 单引号 → 四字符打包）打包字节序
/// 未钉（CAM-EV2 ⑷ 站级形状）→ `None` 结构化拒绝，不猜。
///
/// 溢出承载：按钮值域 0/1 不触及溢出；`wrapping` 累积（C `strtol` 饱和语义
/// 差异沿留注记——`Button%02d` 键空间写侧恒 `"%d"` 十进制单值）。
pub fn parse_profile_value(raw: &str) -> Option<i32> {
    let s = raw.trim_start();
    if s.starts_with('\'') {
        // 四字符打包支：打包字节序未钉（CAM-EV2 ⑷），结构化拒绝。
        return None;
    }
    let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };
    let (radix, digits) = if rest.len() >= 2 && (rest.starts_with("0x") || rest.starts_with("0X")) {
        (16u32, &rest[2..])
    } else if rest.len() >= 2 && rest.starts_with('0') {
        (8u32, &rest[1..])
    } else {
        (10u32, rest)
    };
    // strtol 扫描谓词按 radix：十六进制接受 0-9a-fA-F（`strtol` base 16
    // 语义），十/八进制仅 ASCII 数字；radix 外数字＝前缀终止。
    let is_dig = |c: char| match radix {
        16 => c.is_ascii_hexdigit(),
        _ => c.is_ascii_digit(),
    };
    let end = digits.find(|c| !is_dig(c)).unwrap_or(digits.len());
    if end == 0 {
        return Some(0);
    }
    let mut acc: i64 = 0;
    for c in digits[..end].chars() {
        let d = c.to_digit(radix).unwrap_or(0) as i64;
        acc = acc.wrapping_mul(radix as i64).wrapping_add(d);
    }
    Some(if neg {
        (-(acc as i64)) as i32
    } else {
        acc as i32
    })
}

/// `FUN_6f200170` 节对象内存模型（`Ordinal_401(0xd0)` 分配域，CAM-EV2 ⑵）。
///
/// 内存侧＝`DAT_6fbe44bc` CampaignProfiles 存储（`"%s_%s"` 哈希键→本对象）；
/// 磁盘侧＝每自定义战役独立 `.w3p`（CAM-EV2 ⑸）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignProfileSection {
    /// `+0x100`：内存存储键拷贝（`"%s_%s"`——**内存哈希键，非 INI 节名**，
    /// CAM-EV2 ⑸ 勘正；构造＝[`crate::glue::campaign::custom_campaign_progress_key`]）。
    pub memory_key: String,
    /// `+0xc8`：战役版本号（`FUN_6f200170` 初值 −1；回填写方未钉＝CAM-EV2
    /// ⑹ 沿留㊀——显式置位承载）。
    pub version: i32,
    /// `+0xcc`：PROFILE 文档（`FUN_6f18ae80`；落盘节名 [`campaign_version_section`]/
    /// 键 [`campaign_button_key`]）。
    pub doc: CampaignProfileIni,
}

impl CampaignProfileSection {
    /// `FUN_6f200170` 新建初值形：版本 −1、空文档。
    pub fn new(memory_key: impl Into<String>) -> Self {
        Self {
            memory_key: memory_key.into(),
            version: -1,
            doc: CampaignProfileIni::new(),
        }
    }

    /// `FUN_6f214d40` 读核：节名 `"Version%06d"`（`+0xc8` 版本）→文档查键
    /// `"Button%02d"`→值解析（strtol base 0）→bool 化（`FUN_6f214440`
    /// neg/sbb/neg＝`≠0`）。键缺失＝无引号值可解析→`false`。
    pub fn button_visible(&self, btn_idx: u32) -> bool {
        let sec = campaign_version_section(self.version);
        let key = campaign_button_key(btn_idx);
        match self.doc.get_string(&sec, &key) {
            Some(v) => parse_profile_value(v).is_some_and(|n| n != 0),
            None => false,
        }
    }

    /// `FUN_6f229b60`→`FUN_6f229ae0`→`FUN_6f22b620` 写核：同节名同键写
    /// `"%d"` 格式化值（`FUN_6f18b2d0` →`FUN_6f189b20` KEYVALUE 写）。
    pub fn set_button_visible(&mut self, btn_idx: u32, visible: bool) {
        let sec = campaign_version_section(self.version);
        let key = campaign_button_key(btn_idx);
        self.doc
            .set_string(&sec, &key, (visible as i32).to_string());
    }
}

/// `DAT_6fbe44bc` CampaignProfiles 内存存储单例模型（`FUN_6f214220` 惰建：
/// `Ordinal_401(0x3c,"new")` 分配＋`FUN_6f201b60` 初始化；callers 全表恰 37
/// 站全落战役域——`evidence/summaries/e0323-cam-ev2-static.txt` [E8 普查]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignProfilesStore {
    sections: BTreeMap<String, CampaignProfileSection>,
}

impl CampaignProfilesStore {
    /// `FUN_6f20e230(stem_buf, 0)`：内存键查/建节对象（哈希键→节对象；
    /// 新建＝`FUN_6f200170` 初值形：版本 −1、`+0x100` 键名拷贝）。
    pub fn ensure_section(&mut self, memory_key: &str) -> &mut CampaignProfileSection {
        self.sections
            .entry(memory_key.to_string())
            .or_insert_with(|| CampaignProfileSection::new(memory_key))
    }

    /// 节对象只读查面（引擎哈希查形；缺失返 `None`）。
    pub fn section(&self, memory_key: &str) -> Option<&CampaignProfileSection> {
        self.sections.get(memory_key)
    }
}

/// 战役上下文与存储（native 门序承载，CAM-EV2 ⑴⑵）。
///
/// `GetCustomCampaignButtonVisible`（`0x6f1e1ea0`）＝门 [`Self::get_button_visible`]；
/// `SetCustomCampaignButtonVisible`（`0x6f1f4920`）＝门 [`Self::set_button_visible`]；
/// 门体 `FUN_6f1fb9a0`＝`FUN_6f770780()`（`[FUN_6f770f50()+4]≠0`，
/// `FUN_6f770f50`＝`mov eax,0x6fbee150` 全局单例基）→路径取文件名主干
/// （`FUN_6f154050`）→存储单例惰建（`FUN_6f214220`）→节对象取建
/// （`FUN_6f20e230`，内存键 `"%s_%s"`）。无战役上下文：Get 返 `false`（返 0）、
/// Set 静默 no-op（E-0323 C5 口径）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignContext {
    /// `[0x6fbee150]+4` 战役上下文旗（写方未钉——显式置位承载）。
    pub context_flag: bool,
    /// `DAT_6fbe44bc` 存储单例（门内才走）。
    pub profiles: CampaignProfilesStore,
    /// 档案名分量（内存键第一参 `FUN_6f215540`；显式供给）。
    pub profile_name: String,
    /// 主干第二分量（`FUN_6f154010()`——CAM-EV2 ⑹ 沿留㊁：体级未逐字展开，
    /// 按 E-0329 `w3n_stem` 建模语义对合承载；显式供给）。
    pub w3n_stem_name: String,
    /// 档案目录（`FUN_6f214990` 路径第一分量；显式供给）。
    pub profile_dir: String,
}

impl CampaignContext {
    /// 内存键 `"%s_%s"`（`Ordinal_578` 同形，CAM-EV2 ⑵）。
    pub fn memory_key(&self) -> String {
        format!("{}_{}", self.profile_name, self.w3n_stem_name)
    }

    /// `GetCustomCampaignButtonVisible`（`0x6f1e1ea0`→门 TEST/JNZ→
    /// `FUN_6f214490` 读核）：无上下文返 `false`。
    pub fn get_button_visible(&mut self, btn_idx: u32) -> bool {
        if !self.context_flag {
            return false;
        }
        let key = self.memory_key();
        self.profiles.ensure_section(&key).button_visible(btn_idx)
    }

    /// `SetCustomCampaignButtonVisible`（`0x6f1f4920`→门 TEST/JZ→
    /// `FUN_6f229b60` 写核）：无上下文静默 no-op。
    pub fn set_button_visible(&mut self, btn_idx: u32, visible: bool) {
        if !self.context_flag {
            return;
        }
        let key = self.memory_key();
        self.profiles
            .ensure_section(&key)
            .set_button_visible(btn_idx, visible);
    }

    /// `FUN_6f229530` 落盘门链模型（调用前置＝上下文开——门外静默使本函数
    /// 引擎侧不可达，模型不重复判门）：
    /// ①版本戳 `FUN_6f22ee10`＝节对象 PROFILE 文档写 `[Mojo]` `Jojo`＝当前
    ///   版本值（读侧 `FUN_6f20af20`——⑹ 沿留㊁体级未逐字展开，显式供给）；
    /// ②磁盘空间门 `FUN_6f156870`（GetDiskFreeSpaceExA；估算＝序列化字节
    ///   数，`check_disk_space` 先例）不足返 [`PROFILE_NEEDDISKSPACE_KEY`]
    ///   （弹窗面 `FUN_6f29e8f0` 不在 headless 承载）；
    /// ③路径建 `FUN_6f214990`＝`<档案目录>\<w3n 主干>.w3p`；
    /// ④序列化落盘（`thunk_FUN_6f189c80`，`"wt"` 纯文本同 `Campaigns.w3p` 格式）。
    ///
    /// 返回 `(落盘路径, 字节数)`。
    pub fn save_active_section(
        &mut self,
        current_version: i32,
        available_bytes: u64,
    ) -> Result<(String, usize), ProfileWriteError> {
        let key = self.memory_key();
        let path = format!(
            "{}\\{}{}",
            self.profile_dir,
            self.w3n_stem_name,
            crate::glue::campaign::CUSTOM_CAMPAIGN_PROFILE_EXT
        );
        let sec = self.profiles.ensure_section(&key);
        sec.doc.set_string(
            crate::glue::campaign::CAMPAIGN_PROFILE_STAMP_SECTION,
            crate::glue::campaign::CAMPAIGN_PROFILE_STAMP_KEY,
            current_version.to_string(),
        );
        let text = sec.doc.serialize_text();
        if (available_bytes as usize) < text.len() {
            return Err(ProfileWriteError::NeedDiskSpace(PROFILE_NEEDDISKSPACE_KEY));
        }
        std::fs::write(&path, text.as_bytes()).map_err(ProfileWriteError::Io)?;
        Ok((path, text.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::campaign::{DEFAULT_LOCKED_INITIAL_MASK, DEFAULT_OPEN_INITIAL_MASK};

    #[test]
    fn i64_mask_decimal_roundtrip_matches_e0329_q1() {
        let vecs = [
            (DEFAULT_OPEN_INITIAL_MASK, "-4035225266123964415"),
            (DEFAULT_LOCKED_INITIAL_MASK, "576460752303423488"),
            (0u64, "0"),
            (u64::MAX, "-1"),
        ];
        for (mask, exp) in vecs {
            let s = format_mask_i64_decimal(mask);
            assert_eq!(s, exp);
            assert_eq!(parse_mask_i64_decimal(&s), mask);
        }
    }

    #[test]
    fn ini_quotes_comma_values_and_checks_disk_space() {
        let mut ini = CampaignProfileIni::new();
        ini.set_string("Campaign1", "PlayerName", "Thrall, Son of Durotan");
        ini.set_i64_mask("Campaign1", "NightElfExp", DEFAULT_OPEN_INITIAL_MASK);
        let text = ini.serialize_text();
        assert!(text.contains("[Campaign1]\n"));
        assert!(text.contains("PlayerName=\"Thrall, Son of Durotan\"\n"));
        assert!(text.contains("NightElfExp=-4035225266123964415\n"));

        let reparsed = CampaignProfileIni::parse_text(&text);
        assert_eq!(
            reparsed.get_string("Campaign1", "PlayerName"),
            Some("Thrall, Son of Durotan")
        );
        assert_eq!(
            reparsed.get_i64_mask("Campaign1", "NightElfExp"),
            Some(DEFAULT_OPEN_INITIAL_MASK)
        );
        assert_eq!(reparsed.get_i64_mask_or_zero("Campaign1", "Missing"), 0);
        assert_eq!(ini.check_disk_space(4), Err(PROFILE_NEEDDISKSPACE_KEY));
        assert!(ini.check_disk_space(4096).is_ok());
    }
}
