//! 队色总装体（E-0264 面③ 消费；纯消费零新取证）。
//!
//! 可执行转录（e0264.md 面③/摘要 t14..t18）：总装体 `FUN_6f335e90`
//! （三基名串同宿主）——族计数 `FUN_6f324120`（CustomSkin 偏好→皮肤系统
//! →`FUN_6f332a80`→Ordinal_575(\*obj+0x1c)，E-0157 §⑧ 对合）→三数组
//! **DAT_6fbe6188（TeamColor）/DAT_6fbe61a0（TeamGlow）/DAT_6fbe6194
//! （TeamColors）**=逐 i `FUN_6f324ad0(i)` 基名→`Ordinal_578("%s%02u")`
//! 拼名→`FUN_6f6fe6d0(0,1)` 装载（第三族走 `FUN_6f6f0640` **非纹理**）
//! →尾 `FUN_6f02a380(0)`×4+**ColorFriend/ColorNeutral/ColorEnemy 三关系
//! 色偏好域**（DAT_6fbe61a4/a8/ac——[`crate::render::selection_circle`]
//! 关系色键名同源）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - 皮肤基名 `FUN_6f324ad0(i)`=皮肤系统运行期供给（默认基名下全路径由
//!   皮肤系统提供）→本模块默认基名表+换肤显式注入两形；
//! - 顶点色通道（GEOA/KGAC/KGAO 渲染施加体=未决③）=呈现侧另刀；玩家→TeamColor
//!   索引解析站与消费链（未决④）＝[`player_index`]（E-0264 增补节 ④ 消费，
//!   2026-12-06）；
//! - `FUN_6f6fe6d0` 纹理读面=render 装载域（同选圈边界）。
//! - 施加端 `FUN_6f339390`（[`player_index`]）的调用方勘误＝7 宿主（S10 第 65 行：
//!   较旧读「callers 6」多 `0x6f335140`，在总装体 `FUN_6f335e90` 邻域；e0279 增补
//!   （SPLAT-EV）C 节，2026-12-06——旧读作废；表见 [`texture_slot::APPLY_SHELL_HOSTS`]）。

pub mod player_index;
/// 键匹配替换纯核（E-0279 增补（SPLAT-EV）A/B 节消费，2026-12-06 TEAMCOLOR-W）——
/// FUN_6f186f40 参数向（edx=纹理句柄、栈参=材质 replaceableId 匹配键）与材质表
/// 布局（步长 0x2c、ID@+0x14/+0x18、纹理槽@+0x1c）的运行期视图/写核/MDLX 适配。
pub mod texture_slot;

// ===== 常量锚（E-0264 面③ 摘要 t14..t16） =====

/// 总装体（FUN_6f335e90：三基名串同宿主——四串字节钉值见探针 D 组）。
pub const FN_ASSEMBLER: u32 = 0x6f33_5e90;
/// 基名串 'TeamColors'@0x6f98b1e8（第三族=非纹理族 DAT_6fbe6194）。
pub const STR_TEAMCOLORS: u32 = 0x6f98_b1e8;
/// 基名串 'TeamColor'@0x6f98b1f4（DAT_6fbe6188）。
pub const STR_TEAMCOLOR: u32 = 0x6f98_b1f4;
/// 基名串 'TeamGlow'@0x6f98b208（DAT_6fbe61a0）。
pub const STR_TEAMGLOW: u32 = 0x6f98_b208;
/// 拼名格式串 '%s%02u'@0x6f98b200（Ordinal_578=snprintf 形）。
pub const STR_FORMAT: u32 = 0x6f98_b200;
/// 纹理装载原语（FUN_6f6fe6d0(0,1)——选圈同体）。
pub const FN_TEX_LOAD: u32 = 0x6f6f_e6d0;
/// 第三族装载（FUN_6f6f0640——非纹理通道）。
pub const FN_NONTEX_LOAD: u32 = 0x6f6f_0640;
/// 族计数（FUN_6f324120：CustomSkin 偏好→皮肤系统族计数）。
pub const FN_FAMILY_COUNT: u32 = 0x6f32_4120;

/// 队色域谱（16 全谱——`%02u` 双位拼名与语料恰 16 件机械对合）。
pub const TEAM_COLOR_COUNT: usize = 16;

/// 三关系色偏好域键（FUN_6f02a260 实参——E-0264 面③ 尾序；选圈
/// [`crate::render::selection_circle`] 关系色键名同源单一引用）。
pub const RELATION_COLOR_KEYS: [&str; 3] = ["ColorFriend", "ColorNeutral", "ColorEnemy"];

/// 队色域（三数组成员——DAT_6fbe6188/6194/61a0 对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamColorFamily {
    /// 'TeamColor'（DAT_6fbe6188——纹理装载）。
    TeamColor,
    /// 'TeamGlow'（DAT_6fbe61a0——纹理装载）。
    TeamGlow,
    /// 'TeamColors'（DAT_6fbe6194——FUN_6f6f0640 非纹理通道）。
    TeamColors,
}

impl TeamColorFamily {
    /// 默认基名（皮肤系统缺省——换肤=CustomSkin 偏好注入面）。
    pub fn default_base(self) -> &'static str {
        match self {
            TeamColorFamily::TeamColor => "TeamColor",
            TeamColorFamily::TeamGlow => "TeamGlow",
            TeamColorFamily::TeamColors => "TeamColors",
        }
    }

    /// 装载通道（纹理 vs 非纹理——FUN_6f6fe6d0/FUN_6f6f0640 分流）。
    pub fn is_texture(self) -> bool {
        !matches!(self, TeamColorFamily::TeamColors)
    }
}

/// 总装产物：三数组 16 全谱名（`%s%02u` 拼名序）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TeamColorAssembly {
    /// 'TeamColor00'..'TeamColor15'（皮肤基名可覆写）。
    pub team_color: Vec<String>,
    /// 'TeamGlow00'..'TeamGlow15'。
    pub team_glow: Vec<String>,
    /// 第三族（非纹理）16 名。
    pub team_colors: Vec<String>,
}

/// 换肤基名覆写（CustomSkin 偏好→皮肤系统 `FUN_6f324ad0(i)` 供给面；
/// None=默认基名）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkinBases {
    /// 'TeamColor' 族基名覆写。
    pub team_color: Option<String>,
    /// 'TeamGlow' 族基名覆写。
    pub team_glow: Option<String>,
    /// 'TeamColors' 族基名覆写。
    pub team_colors: Option<String>,
}

impl SkinBases {
    /// 默认皮肤（三族全默认基名）。
    pub fn default_skin() -> Self {
        Self::default()
    }
}

/// 单族拼名（`Ordinal_578("%s%02u")`：基名+双位序号——i∈0..16）。
fn format_family(base: &str) -> Vec<String> {
    (0..TEAM_COLOR_COUNT)
        .map(|i| format!("{base}{i:02}"))
        .collect()
}

/// 总装体产品面（FUN_6f335e90：族计数门→逐 i 基名→拼名→装载分流；
/// 关系色三域尾序在 [`RELATION_COLOR_KEYS`]——读面归偏好域原语）。
pub fn assemble(skin: &SkinBases) -> TeamColorAssembly {
    let tc_base = skin
        .team_color
        .as_deref()
        .unwrap_or_else(|| TeamColorFamily::TeamColor.default_base());
    let tg_base = skin
        .team_glow
        .as_deref()
        .unwrap_or_else(|| TeamColorFamily::TeamGlow.default_base());
    let tcs_base = skin
        .team_colors
        .as_deref()
        .unwrap_or_else(|| TeamColorFamily::TeamColors.default_base());
    TeamColorAssembly {
        team_color: format_family(tc_base),
        team_glow: format_family(tg_base),
        team_colors: format_family(tcs_base),
    }
}

/// 单位域队色索引单源（显式 `SetUnitColor` 优先〔E-0318 U6〕→owner 玩家槽
/// 推导兜底＝[`player_index::team_color_index`]（`FUN_6f324c90` 转录）
/// no-game 臂：槽记录缺→槽本身→mod 族计数〔族计数 16＝e0264 增补④ D6〕）。
/// 负槽/负覆盖＝不在建模集→`None`（消费方审计面自定）。关系色域链
/// （`FUN_6f31f0d0` 四域）＝运行期面沿留（原 world_scene 私有式迁此单源，
/// MINIMAP-CONTENT-W 2026-12-22——小地图组点同色域消费）。
#[must_use]
pub fn script_unit_team_index(owner: i32, color: Option<i32>) -> Option<u32> {
    let family_count = TEAM_COLOR_COUNT as u32;
    if let Some(index) = color
        .and_then(|value| u32::try_from(value).ok())
        .filter(|&index| index < family_count)
    {
        return Some(index);
    }
    let owner = u32::try_from(owner).ok()?;
    let env = player_index::ColorIndexEnv {
        family_count,
        teamcolor_panel_current: 0,
        domain_self: 0,
        domain_ally_of_local: 0,
        domain_slot_ge_c: 0,
        domain_other: 0,
        game: None,
    };
    Some(player_index::team_color_index(owner, &env))
}

/// 语料全路径（默认基名——各族独立目录 `ReplaceableTextures\{base}\`；
/// 探针 G 组：TeamColor00..15.blp+TeamGlow00..15.blp 恰 16 全谱）。
pub fn corpus_paths() -> Vec<String> {
    let mut v = Vec::with_capacity(TEAM_COLOR_COUNT * 2);
    for name in format_family(TeamColorFamily::TeamColor.default_base()) {
        v.push(format!("ReplaceableTextures\\TeamColor\\{name}.blp"));
    }
    for name in format_family(TeamColorFamily::TeamGlow.default_base()) {
        v.push(format!("ReplaceableTextures\\TeamGlow\\{name}.blp"));
    }
    v
}
