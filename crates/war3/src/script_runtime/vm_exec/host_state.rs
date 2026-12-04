//! config/main 体面状态域（增补V；`tick_exec` 同源转录）。

use super::*;

// ===== config/main 体面状态域（增补V；tick_exec 同源转录） =====

/// 起始位置记录（FUN_6f1cd480 体：x@+0xac/y@+0xb0/已定义旗@+0xd0=1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartLocationRecord {
    pub x: f32,
    pub y: f32,
    /// `[base+0xd0]=1`（DefineStartLocation 写 1）。
    pub defined: bool,
}

/// 会话宿主单例 `DAT_6fbe4238` 产品面（五体共域定谳的记录承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MapHostState {
    /// host+0x44 dword（SetPlayers 直写）。
    pub players: Option<i32>,
    /// host+0x98 队伍数组子域计数（SetTeams 重定尺寸器）。
    pub teams: Option<i32>,
    /// 地图信息对象+0x48 **byte**（SetGamePlacement 低 8 位承载）。
    pub placement: Option<i32>,
    /// 地图信息对象+0x4（SetMapName 串 id setter——产品=实参串 id 原样）。
    pub name_id: Option<i32>,
    /// 地图信息对象+0x10（SetMapDescription）。
    pub description_id: Option<i32>,
    /// 起始位置记录表（无界检查如实：产品=BTreeMap 任意 index）。
    pub start_locations: BTreeMap<i32, StartLocationRecord>,
}

/// GetCameraMargin 偏好输入（运行期用户配置=显式输入，缺省 0）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CameraMarginsPrefs {
    /// 键 "left"（t=0）。
    pub left: Option<i32>,
    /// 键 "right"（t=1）。
    pub right: Option<i32>,
    /// 键 "top"（t=2）。
    pub top: Option<i32>,
    /// 键 "bottom"（t=3）。
    pub bottom: Option<i32>,
}

impl CameraMarginsPrefs {
    /// GetCameraMargin(t)（0x6f1e1a20：四臂跳表→偏好 int 缺省 0→×128.0f；
    /// t>3 default 臂 EAX 已清零→0.0）。
    pub fn margin(self, margin_type: i32) -> f32 {
        let v = match margin_type {
            0 => self.left,
            1 => self.right,
            2 => self.top,
            3 => self.bottom,
            _ => Some(0),
        }
        .unwrap_or(0);
        (v as f32) * 128.0
    }
}

/// SetMapMusic 记录（fadeRate 位型：random≠0→CMOVNZ -1；否则=实参位型）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapMusicState {
    pub music_id: i32,
    /// random 位。
    pub random: bool,
    /// fadeRate 位型直写值。
    pub fade_bits: u32,
}

/// 呈现域记录面（SetDayNightModels/SetMapMusic/SetCameraBounds——引擎深层
/// 域不建模=记录面沿守）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PresentationState {
    pub day_model_id: Option<i32>,
    pub night_model_id: Option<i32>,
    pub music: Option<MapMusicState>,
    /// SetCameraBounds 8 输入浮点（四角变换=运行期角度矩阵，静态不可折算）。
    pub camera_bounds: Option<[f32; 8]>,
}
