//! 存档内容层·存档路径族写方（`FUN_6f20db00` 三件；E-0160；2026-12-11 自 `content.rs` 外移）。

// ---------------------------------------------------------------------------
// 存档路径族（E-0160 事实④：FUN_6f20db00 写侧三件）
// ---------------------------------------------------------------------------

/// 存档路径写方（`FUN_6f20db00`：`"%sSave\Profile%d"` 空位搜索 + `"Profile%d"`
/// 档名 + `"%s\Campaigns.w3p"` 落名；E-0160 事实④）。
pub const FN_PROFILE_PATH_WRITER: u32 = 0x6f20_db00;
/// `"%s\\Campaigns.w3p"` 格式串 VA（0x6f9701a8 全库唯一引用即 FUN_6f20db00
/// ——E-0160 事实④）。
pub const CAMPAIGNS_W3P_FMT_VA: u32 = 0x6f97_01a8;
/// Profile 空位搜索上界（E-0160 事实④：<100000）。
pub const PROFILE_SLOT_SEARCH_LIMIT: u32 = 100_000;

/// Profile 目录名（`"%sSave\Profile%d"`——`install_root` 含尾分隔符与否由
/// 调用方定；原版 %s=安装根）。
pub fn profile_dir(install_root: &str, profile: u32) -> String {
    format!("{install_root}Save\\Profile{profile}")
}

/// 档名（`"Profile%d"`）。
pub fn profile_file_stem(profile: u32) -> String {
    format!("Profile{profile}")
}

/// 战役进度文件名（`"%s\\Campaigns.w3p"`——目录内落名）。
pub fn campaigns_w3p(dir: &str) -> String {
    format!("{dir}\\Campaigns.w3p")
}

/// Profile 空位搜索（0..[`PROFILE_SLOT_SEARCH_LIMIT`] 首个不存在位；全占=
/// None）。
pub fn first_free_profile(exists: impl Fn(u32) -> bool) -> Option<u32> {
    (0..PROFILE_SLOT_SEARCH_LIMIT).find(|&n| !exists(n))
}
