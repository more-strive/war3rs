//! 档案集合单例族产品化——屏 4 档案板数据域（扫描装载/按名查选/盘面新建落盘）。
//!
//! # 证据契约
//!
//! - **单例与数据源**（E-0122 增补〔SP4ROWS-EV〕事实⑧，
//!   `evidence/summaries/e0122b-sp4rows-ev.txt` §F1/F3，115/115）：`FUN_6f214220`
//!   ＝档案集合单例惰性取（全局 `0x6fbe44bc`，**无视实参**＝勘误①）；单例布局
//!   `{+0 容量,+4 计数,+8 数组,+0xc 粒度,+0x10 当前索引,+0x14 子对象}`；扫描链
//!   `FUN_6f226820`（init 尾）→`"%sSave\"`（0x6f9701d4）→`FUN_6f156990("*")`
//!   →回调 `FUN_6f20b170`（目录位门 `[fd+4]&0x10`＋跳 `"."/".."`
//!   〔0x6f962f34/38〕＋`"%s%s\Campaigns%s"`〔0x6f9700fc+0x6f9700f4〕存在门
//!   `FUN_6f156850`＋`FUN_6f21f0e0` 载槽＋`FUN_6f209830` 尾插）；**档案＝Save\
//!   下含 Campaigns.w3p 的目录（不限 ProfileN 名）**；扫描尾取串 id 0x49→
//!   `FUN_6f229930(名,0)` 选缺省。按名查/索引/选当前＝`FUN_6f222d20`/`6f222d80`
//!   /`6f229930`（勘误②＝按名选当前，flag≠0 才建）；比较原语＝Storm!509
//!   `_strnicmp`（IAT 0x6f94e6b4，ASCII 大小写不敏感）。
//! - **槽装载**（事实⑨）：`FUN_6f21f0e0(w3p路径)` 门链＝装载 `FUN_6f18b1d0`
//!   →取节 `FUN_6f18b240`〔缺＝自愈 `FUN_6f214a20`＋`FUN_6f2199e0`＋
//!   `FUN_6f211aa0`〕→读档名 `FUN_6f18afb0("PlayerName")`→校验界
//!   `FUN_6f20a790`：ShowScreen∈[0,count−1]／TutorialCleared∈[0,1]／
//!   Difficulty∈[0,3]——任一败＝槽丢弃。**档案名＝Campaigns.w3p 内 PlayerName
//!   键值**（行条目即该串指针，`FUN_6f215540`＝恒等 thunk `mov eax,ecx;ret`）。
//! - **盘面新建落盘**（事实⑧ C-SP4ROW-3＋E-0329 事实①，摘要 §F2/C1）：
//!   `FUN_6f209e60(名)`→`FUN_6f20db00`：空位探测 `i=1..=99999 (0x1869f)` 的
//!   `"%sSave\Profile%d"`（0x6f970188；存在门 `FUN_6f156550`＝属性 0x10 目录
//!   位）→穷尽＝清理返 0→首个空位建目录（`FUN_6f20a6b0`；**返值不检＝转录形**
//!   ）→新 PROFILE＋缺省键 `FUN_6f2199e0`（PlayerName=name／ShowScreen=0／
//!   TutorialCleared=0／Difficulty=1＝摘要 F2 汇编逐句；战役掩码＝DefaultOpen→
//!   `0xC8000000_00000001`／`0x08000000_00000000`，E-0329 ①）→空间门
//!   `FUN_6f211aa0`（干跑尺寸 `FUN_6f18b460` ≥ 可用 `FUN_6f156870`→取串
//!   PROFILE_NEEDDISKSPACE〔0x6f9701bc〕弹窗**不写**；相等→写）→serialize→
//!   写 sink `FUN_6f18c230`（`fopen(path,"wt")`+`fwrite(data,1,len)`+`fclose`
//!   序）。**`FUN_6f20db00` 尾 `mov eax,edi`＝写败仍返槽→仍追加**（转录形）。
//!   读写原语复用单源：`glue::campaign_profile`（路径/空位/INI 编解码/
//!   空间门）、`glue::campaign::CampaignProgress::new_for_profile`
//!   （FUN_6f2199e0 形，DefaultOpen 掩码）、`profile::parse_layout`（E-0227
//!   装载域承载）＋`profile::atoi`（575=atoi 单源，E-0058）。
//!
//! # 机械/语义转录说明
//!
//! 扫描序＝`std::fs::read_dir` **读数序承载不排序**（C-SP4ROW-1「扫描序＝
//! FindFirstFile 序，产品以读数序承载」）；目录位门＝`FileType::is_dir`
//! （FUN_6f156550 0x10 位粗形）；存在门＝`Path::is_file`（FUN_6f156850 体
//! 未转录粗形）。校验界值经 `profile::atoi`（无数字→0＝atoi 口径）；缺键＝
//! 门败（「任一缺＝0〔槽丢弃〕」）。单例容量/粒度＝重分配域，产品 `Vec`
//! 承载不冒充。产品行为零猜测分支：未转录面（见未决）显式不承载。
//!
//! # 未决（显式保留，不造替身）
//!
//! ① `FUN_6f153f60` 存档目录推导链未逐句（E-0039 命令行族邻接）——
//! `install_root` 以显式字面 `%s` 入参承载（生产＝gamedir 归一尾分隔符）；
//! ② 取串 id 0x49 存储域（`FUN_6f023e00` 写/`FUN_6f023e60` 读）未建模——
//! 扫描尾缺省名＝显式入参（本轮生产恒 `None`→miss 支 current_index=0）；
//! ③ `FUN_6f214a20`（缺节自愈找节体）/`FUN_6f18aff0`/`FUN_6f20af50`
//! （note-key 读与等值门）未转录——缺节槽＝丢弃、自愈写盘不实现、等值门
//! 不承载；④ `FUN_6f22f680`/`FUN_6f22ee10`（save 前置钩）/`FUN_6f229530`
//! （obj+0xcc 宿主）/`FUN_6f20a6b0`（建目录体）/`FUN_6f156990`（扫描原语
//! 体）沿留；⑤ "wt" 文本模式 \n→\r\n 真机落盘字节归运行期窗（产品
//! `std::fs::write`＝LF 字节）；⑥ 生产磁盘余量查询原语（GetDiskFreeSpaceExA
//! ＝Win32_Storage feature 域，依赖清单外）——`available_bytes` 显式入参
//! （生产 None＋调用层结构化日志；测试 Some 注入，e0227 先例同口径）。

use std::collections::BTreeMap;
use std::path::Path;

use crate::glue::campaign::{CampaignCatalog, CampaignProgress};
use crate::glue::campaign_profile::{
    campaigns_w3p_path, find_first_free_profile_slot, profile_dir_path, profile_slot_name,
    CampaignProfileIni,
};

// ---------------------------------------------------------------------------
// VA 锚常量段（E-0122 增补事实⑧⑨；摘要 e0122b-sp4rows-ev.txt §S1/F1/F2/F3）
// ---------------------------------------------------------------------------

/// 档案集合单例惰性取 `FUN_6f214220`（勘误①＝无视实参）。
pub const FN_SINGLETON: u32 = 0x6f21_4220;
/// 单例 init `FUN_6f201b60`（尾调扫描 `FUN_6f226820`）。
pub const FN_STORE_INIT: u32 = 0x6f20_1b60;
/// 扫描装载 `FUN_6f226820`。
pub const FN_SCAN: u32 = 0x6f22_6820;
/// 扫描回调 `FUN_6f20b170`。
pub const FN_SCAN_CALLBACK: u32 = 0x6f20_b170;
/// 槽装载 `FUN_6f21f0e0`（事实⑨ 门链）。
pub const FN_SLOT_LOAD: u32 = 0x6f21_f0e0;
/// 当前档 getter `FUN_6f209810`（`[+0x10]` 越界返 0）。
pub const FN_CURRENT_ROW: u32 = 0x6f20_9810;
/// 按名查行 `FUN_6f222d20`（Storm!509）。
pub const FN_FIND_ROW: u32 = 0x6f22_2d20;
/// 按名索引 `FUN_6f222d80`（miss −1）。
pub const FN_ROW_INDEX: u32 = 0x6f22_2d80;
/// 按名选当前档 `FUN_6f229930`（勘误②；flag≠0∧miss 才建）。
pub const FN_SELECT_BY_NAME: u32 = 0x6f22_9930;
/// save 触发 `FUN_6f209e60`（E8 恰两站：选当前建支＋Add 体 0x6f2c70e7）。
pub const FN_SAVE_TRIGGER: u32 = 0x6f20_9e60;
/// 盘面新建 `FUN_6f20db00`。
pub const FN_DISK_CREATE: u32 = 0x6f20_db00;
/// 新档案缺省内容填充 `FUN_6f2199e0`。
pub const FN_DEFAULT_FILL: u32 = 0x6f21_99e0;
/// 尺寸门＋落盘 `FUN_6f211aa0`（PROFILE_NEEDDISKSPACE）。
pub const FN_DISK_GATE: u32 = 0x6f21_1aa0;
/// 目录存在性（属性 0x10 位）`FUN_6f156550`。
pub const FN_DIR_EXISTS: u32 = 0x6f15_6550;
/// 存档目录格式（0x6f9701d4，`%s`＝存档目录基〔尾带分隔符〕）。
pub const STR_SAVE_DIR_FMT: &str = "%sSave\\";
/// 扫描模式（0x6f9701dc）。
pub const STR_SCAN_PATTERN: &str = "*";
/// 档案文件扩展（0x6f9700f4）。
pub const STR_W3P_EXT: &str = ".w3p";
/// 档案候选路径格式（0x6f9700fc）。
pub const STR_CAMPAIGNS_FMT: &str = "%s%s\\Campaigns%s";
/// 档名键（0x6f96fc38）。
pub const KEY_PLAYER_NAME: &str = "PlayerName";
/// 进度键（0x6f96fd34；校验上界＝count−1，事实⑨）。
pub const KEY_SHOW_SCREEN: &str = "ShowScreen";
/// 教程键（0x6f96fd4c；校验上界 1）。
pub const KEY_TUTORIAL_CLEARED: &str = "TutorialCleared";
/// 难度键（0x6f96fd40；校验上界 3）。
pub const KEY_DIFFICULTY: &str = "Difficulty";
/// TutorialCleared 校验上界（事实⑨ `FUN_6f20a790(slot,key,0,1)`）。
pub const TUTORIAL_CLEARED_MAX: i64 = 1;
/// Difficulty 校验上界（事实⑨ `FUN_6f20a790(slot,key,0,3)`）。
pub const DIFFICULTY_MAX: i64 = 3;

// ---------------------------------------------------------------------------
// 行条目与单例
// ---------------------------------------------------------------------------

/// 槽对象承载形：`{+0x64 全路径,+0x168 目录路径}`＋档名（行条目＝该串指针，
/// FUN_6f215540 恒等直读；E-0122 增补事实⑧⑨）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileRow {
    /// 档名＝Campaigns.w3p 内 PlayerName 键值。
    pub name: String,
    /// `+0x64` Campaigns.w3p 全路径（`"%s\Campaigns.w3p"` 形）。
    pub full_path: String,
    /// `+0x168` 目录路径（装载体剥尾 `'\'` 后）。
    pub dir_path: String,
}

/// 档案集合单例承载形（`{+4 计数,+8 数组,+0x10 当前索引}`；容量/粒度为
/// 重分配域不冒充，E-0122 增补事实⑧）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileStore {
    /// `+8` 行数组（扫描读数序；`FUN_6f209830` 尾插承载）。
    pub rows: Vec<ProfileRow>,
    /// `+0x10` 当前索引（越界读＝`FUN_6f209810` 返 0 形→[`Self::current_row`]
    /// 返 None）。
    pub current_index: usize,
}

/// Storm!509 `_strnicmp` 比较承载（ASCII 大小写不敏感；cap 0x7fffffff＝全串
/// 等值判定，IAT 0x6f94e6b4＝0x800001fd 序号 thunk，事实⑧）。
pub fn eq_ignore_case_ascii(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .all(|(x, y)| x.to_ascii_uppercase() == y.to_ascii_uppercase())
}

/// 存档目录路径（`"%sSave\"` 字面形；`install_root`＝尾带分隔符的 `%s`，
/// 未决①）。
pub fn save_dir_path(install_root: &str) -> String {
    format!("{install_root}Save\\")
}

/// 扫描回调候选路径（`"%s%s\Campaigns%s"`＝存档目录＋目录名＋`".w3p"`）。
fn campaigns_w3p_candidate(save_dir: &str, dir_name: &str) -> String {
    format!("{save_dir}{dir_name}\\Campaigns{STR_W3P_EXT}")
}

/// 槽装载门链（`FUN_6f21f0e0` 事实⑨已转录段；未转录门见模块未决③）。
///
/// 读失败/节缺/PlayerName 缺/校验界败＝`None`（槽丢弃）。
fn load_slot_row(w3p_path: &str, section_name: &str, catalog_count: usize) -> Option<ProfileRow> {
    let bytes = std::fs::read(w3p_path).ok()?; // FUN_6f18b1d0 读域（读失败＝丢）
    let doc = crate::profile::parse_layout(&bytes);
    // FUN_6f18b240 取节；缺节＝自愈 FUN_6f214a20 未转录→产品丢弃（未决③）。
    let section = doc.section(section_name)?;
    // FUN_6f18afb0("PlayerName")；缺键＝丢（「任一缺＝0〔槽丢弃〕」）。
    let name = section.value(KEY_PLAYER_NAME, 0)?;
    // FUN_6f20a790 校验界（值经 atoi＝575 单源；含界承载，未决注记见任务记录）。
    let show_raw = section.value(KEY_SHOW_SCREEN, 0)?;
    let show = crate::profile::atoi(show_raw);
    if catalog_count == 0 || !(0..=(catalog_count as i64 - 1)).contains(&show) {
        // count==0＝产品退化目录（引擎战役数组恒非空）→门败丢弃（模块头注）。
        return None;
    }
    let tut_raw = section.value(KEY_TUTORIAL_CLEARED, 0)?;
    let tut = crate::profile::atoi(tut_raw);
    if !(0..=TUTORIAL_CLEARED_MAX).contains(&tut) {
        return None;
    }
    let diff_raw = section.value(KEY_DIFFICULTY, 0)?;
    let diff = crate::profile::atoi(diff_raw);
    if !(0..=DIFFICULTY_MAX).contains(&diff) {
        return None;
    }
    // `+0x168` 目录路径＝全路径剥尾 `'\'`（装载体 0x6f21f17d 剥尾承载）。
    let dir_path = w3p_path
        .rfind('\\')
        .map(|p| w3p_path[..p].to_string())
        .unwrap_or_else(|| w3p_path.to_string());
    Some(ProfileRow {
        name: name.to_string(),
        full_path: w3p_path.to_string(),
        dir_path,
    })
}

/// 扫描装载（`FUN_6f226820`→`FUN_6f20b170`→`FUN_6f21f0e0` 链；`catalog_count`
/// ＝校验界的战役数组计数——产品取 campaign 目录战役数，模块头注退化形）。
///
/// 读数序承载不排序（C-SP4ROW-1）；Save\ 缺席＝零行（扫描原语对缺席目录
/// 行为未转录，空承载）。逐条目读失败静默跳过＝读数序承载副产物（头注）。
pub fn scan_save_dir(
    install_root: &str,
    section_name: &str,
    catalog_count: usize,
) -> Vec<ProfileRow> {
    let save_dir = save_dir_path(install_root);
    let mut rows = Vec::new();
    let Ok(read) = std::fs::read_dir(&save_dir) else {
        return rows;
    };
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "." || name == ".." {
            continue; // 0x6f962f34/38 守卫照录（read_dir 不产生）
        }
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue; // `[fd+4]&0x10` 目录位门（is_dir 粗形）
        }
        let candidate = campaigns_w3p_candidate(&save_dir, &name);
        if !Path::new(&candidate).is_file() {
            continue; // FUN_6f156850 存在门（粗形）
        }
        if let Some(row) = load_slot_row(&candidate, section_name, catalog_count) {
            rows.push(row); // FUN_6f209830 尾插承载
        }
    }
    rows
}

impl ProfileStore {
    /// 扫描装载＋选缺省（`FUN_6f201b60` init 清零域＋`FUN_6f226820` 扫描尾
    /// `FUN_6f229930(缺省名,0)`；缺省名＝显式入参〔未决②〕）。
    pub fn load_from_save_dir(
        &mut self,
        install_root: &str,
        section_name: &str,
        catalog_count: usize,
        default_name: Option<&str>,
    ) {
        self.rows = scan_save_dir(install_root, section_name, catalog_count);
        self.current_index = 0;
        self.select_by_name(default_name);
    }

    /// 按名索引（`FUN_6f222d80` 形；miss `None`）。
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.rows
            .iter()
            .position(|r| eq_ignore_case_ascii(&r.name, name))
    }

    /// 按名查行（`FUN_6f222d20` 形；miss `None`）。
    pub fn find_row(&self, name: &str) -> Option<&ProfileRow> {
        self.rows
            .iter()
            .find(|r| eq_ignore_case_ascii(&r.name, name))
    }

    /// 按索引取行（`FUN_6f222d00` 形；越界 `None`）。
    pub fn row(&self, index: usize) -> Option<&ProfileRow> {
        self.rows.get(index)
    }

    /// 当前档 getter（`FUN_6f209810` 形：`[+0x10]` 界测 `jae` 越界返 0）。
    pub fn current_row(&self) -> Option<&ProfileRow> {
        self.rows.get(self.current_index)
    }

    /// 按名选当前档（`FUN_6f229930(名,0)` 形：命中→`[+0x10]`=索引；miss→
    /// `[+0x10]`=0。取串 id 0x49 写名/空串站＝存储域未建模沿留，未决②）。
    pub fn select_by_name(&mut self, name: Option<&str>) -> usize {
        match name.and_then(|n| self.index_of(n)) {
            Some(i) => self.current_index = i,
            None => self.current_index = 0,
        }
        self.current_index
    }

    /// 尾插（`FUN_6f209830(单例,1,&slot)` 承载；计数+1）。
    pub fn append_row(&mut self, row: ProfileRow) {
        self.rows.push(row);
    }

    /// 盘面新建＋追加（`FUN_6f209e60`→`FUN_6f20db00` 序；C-SP4ROW-3）。
    ///
    /// 序＝空位探测→建目录（返值不检＝转录形；单层 `create_dir`——
    /// `FUN_6f20a6b0` 体沿留，`Save\` 缺席＝写败形＝引擎同形〔存档目录在引擎
    /// 环境恒在〕，槽仍追加）→缺省键→空间门→写→行追加（写败仍追加＝
    /// `FUN_6f20db00` 尾 `mov eax,edi` 转录形）。NoFreeSlot＝不追加
    /// （`FUN_6f209e60` 零值跳过支）。
    pub fn create_and_append(&mut self, params: CreateProfileParams<'_>) -> AddDiskJournal {
        let dir_of = |i: u32| profile_dir_path(params.install_root, i);
        let Some(index) = find_first_free_profile_slot(|i| Path::new(&dir_of(i)).is_dir()) else {
            // 空位穷尽＝`FUN_6f205bd0` 清理返 0（产品无槽可清）→不追加。
            return AddDiskJournal::NoFreeSlot;
        };
        let dir = dir_of(index);
        let dir_name = profile_slot_name(index);
        let _ = std::fs::create_dir(&dir); // FUN_6f20a6b0（体沿留；返值不检＝转录形）
                                           // FUN_6f2199e0 形＝campaign.rs 单源（缺省键 0/0/1＋DefaultOpen 掩码）。
        let progress =
            CampaignProgress::new_for_profile(params.name, params.version, params.catalog);
        let ini = CampaignProfileIni::from_campaign_progress(
            &progress,
            params.catalog,
            &BTreeMap::new(), // 新档案无自定义战役键（FUN_6f2199e0 只写战役段）
        );
        let w3p_path = campaigns_w3p_path(&dir);
        let write_ok = match params.available_bytes {
            Some(avail) => match ini.check_disk_space(avail) {
                // FUN_6f211aa0 门败＝弹窗不写；槽仍建仍追加（转录形）。
                Err(key) => {
                    self.append_row(ProfileRow {
                        name: params.name.to_string(),
                        full_path: w3p_path,
                        dir_path: dir,
                    });
                    return AddDiskJournal::DiskGateBlocked { dir_name, key };
                }
                Ok(_) => ini
                    .write_to_file_checked(Path::new(&w3p_path), None)
                    .is_ok(),
            },
            // 生产查询原语沿留（未决⑥）——调用层结构化日志。
            None => ini
                .write_to_file_checked(Path::new(&w3p_path), None)
                .is_ok(),
        };
        self.append_row(ProfileRow {
            name: params.name.to_string(),
            full_path: w3p_path,
            dir_path: dir,
        });
        AddDiskJournal::Created { dir_name, write_ok }
    }
}

/// `create_and_append` 入参（产品接线显式承载域）。
pub struct CreateProfileParams<'a> {
    /// 存档目录基（`"%sSave\Profile%d"` 的 `%s`，尾带分隔符；未决①）。
    pub install_root: &'a str,
    /// 新档名（FUN_6f2199e0 的 PlayerName 值）。
    pub name: &'a str,
    /// 战役版本（节名 `profile_campaign_section(version)`）。
    pub version: u32,
    /// 战役目录（DefaultOpen 掩码＋校验界计数源）。
    pub catalog: &'a CampaignCatalog,
    /// 磁盘可用字节（`FUN_6f211aa0` 门入参；`None`＝查询原语沿留〔未决⑥〕）。
    pub available_bytes: Option<u64>,
}

/// case7 落盘 journal（C-SP4ROW-3 验收读面；键 `PROFILE_NEEDDISKSPACE`
/// ＝0x6f9701bc 常量键）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddDiskJournal {
    /// 槽已建已追加；`write_ok`＝写 sink 返回形（`FUN_6f18c230` 返 0＝写败，
    /// 槽仍追加＝转录形）。
    Created { dir_name: String, write_ok: bool },
    /// 空间门败＝`PROFILE_NEEDDISKSPACE` 弹窗不写；目录已建（转录序）、槽仍
    /// 建仍追加（转录形）。
    DiskGateBlocked { dir_name: String, key: &'static str },
    /// 1..=99999 空位穷尽（`FUN_6f205bd0` 清理返 0）→不追加。
    NoFreeSlot,
}
