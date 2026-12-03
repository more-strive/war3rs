//! M1 对话/文本＋电影滤镜＋过场 UI 域（E-0328 §2.2/§2.3 契约；2026-12-03 M2-W
//! 消费，同日续作窗收口）。
//!
//! 字节级事实（`e0328-misc-ui-flow-static.txt` §2 锚点＋`e0328-misc-ui-flow-emu.txt`
//! `DLG-1`/`CF-1..4`）：
//! - `DialogSetAsync(dialog)` `0x6f1dfbc0`：解析后写 `[dialog+0x34]=1`；
//! - `GetClickedDialog` `0x6f1e1d20` / `GetClickedButton` `0x6f1e1cd0`：事件泵门控
//!   同时接受 **`0x8025a`** 与 **`0x8025c`**（`add eax,0x80200; sub eax,0x8025a; je;
//!   sub eax,2; jne`），分别读 `[evt+0x20]` / `0x6f25ba90(evt)`（= `[evt+0x2c]`）；
//! - `DisplayTextToPlayer(player,x,y,msg)` `0x6f1dfce0`：仅本地玩家输出，自动时长
//!   严格 **`len(msg)*0.1f + 3.0f`**（`0x6f96fc34=0x3dcccccd`、`0x6f95fe7c=0x40400000`），
//!   再入 `0x6f357640`（color=`0xffffffff`）；
//! - `CCineFilter` 固定内嵌于 `[CGameUI+0x3bc] + 0x254`：`+0x04` elapsed、`+0x08`
//!   duration、`+0x0c` displayed、`+0x10` texture、`+0x3c` texMapFlags、`+0x48` NDC 四角
//!   `(-1,-1,0.01)..(1,1,0.01)`、`+0x60/+0x6c` StartUV/EndUV（自动 min/max 排序）、
//!   `+0x7c` blendMode、`+0x80/+0x8c` StartColor/EndColor（ARGB 打包 `A<<24|R<<16|G<<8|B`
//!   写四顶点）；
//! - `SetCineFilterTexMapFlags` `0x6f1f47b0 → 0x6f3b3b70`：`flags >= 4` 静默忽略；
//!   否则写 `((flags & 1) << 2) | (flags & 0xffffffc1) | 1`（`CF-2`：`0→1, 1→5, 2→1,
//!   3→5, 4→忽略`）；
//! - `SetCineFilterBlendMode` `0x6f1f43d0`：`mode >= 6` 静默忽略；`0` 走默认传 `0`；
//!   `1..5` 经 5 项跳表 `0x6f1f4450` 恒等转发 `1..5`；
//! - `ShowInterface(flag,fade)` `0x6f1f7e20 → 0x6f356480`：依 `flag` 与
//!   `fade > 0.0f` 将 `[CGameUI+0x180]` 置 `1`(fadeout)/`2`(fadein)/`3`(hidden)/`4`(shown)；
//! - `EnableUserControl` `0x6f1e0030 → 0x6f34ebd0` 写 `[CGameUI+0x1ac]` 与
//!   `[CWorldFrame+0x1c0]=!flag`；`EnableUserUI` `0x6f1e0060` 写 `[CGameUI+0x1b0]`；
//!   `ForceCinematicSubtitles` `0x6f1e0cd0` 写 `[CGameUI+0x28c]`。
//!
//! **单一真相**：消息区＝`tick_exec.timed_texts`（与 `DisplayTimedTextToPlayer`
//! 同一存储，`ClearTextMessages` 清同一表）；小地图滤镜按钮与遮蔽开关只在本域
//! `CinematicUiState` 留一份。
//!
//! **边界**：滤镜全屏四边形光栅化/过场肖像 3D 渲染/`DisplayLoadDialog` 弹框归渲染与
//! 菜单呈现层（U-M5）；本域只落数据寄存器与请求记录。

use std::collections::BTreeMap;

/// 对话框句柄事件码（`GetClickedDialog`/`GetClickedButton` 双码门）。
pub const EVENT_DIALOG_CLICKED_BUTTON: u32 = 0x8025a;
/// 对话框句柄事件码（同门第二码）。
pub const EVENT_DIALOG_CLICKED_DIALOG: u32 = 0x8025c;

/// `DisplayTextToPlayer` 自动时长系数（`0x6f96fc34 = 0x3dcccccd`）。
pub const TEXT_DURATION_PER_CHAR: f32 = f32::from_bits(0x3dcc_cccd);
/// `DisplayTextToPlayer` 自动时长基数（`0x6f95fe7c = 0x40400000`）。
pub const TEXT_DURATION_BASE: f32 = f32::from_bits(0x4040_0000);
/// `DisplayTextToPlayer` 入 `0x6f357640` 的固定色。
pub const TEXT_COLOR: u32 = 0xffff_ffff;

/// `DisplayTextToPlayer` 自动时长：`len * 0.1f + 3.0f`（**SSE 标量链，IEEE 就近
/// 舍入**——E-0328 增补一：`0x6f1dfd05` 起 Storm!#506 取长 → `cvtdq2pd`＋无符号
/// 修正表 `[0x6f9517c0]` → `cvtpd2ps` → `mulss [0x6f96fc34]` → `addss [0x6f95fe7c]`；
/// 不走软浮点助手。真字节向量 `TXT-01..13`：len=2/7/14 → `0x404ccccd`/`0x406ccccd`/
/// `0x408ccccd`，截断式软浮点会各少 1 ulp——M2-W 首版建模有误，已按真字节改正）。
#[inline]
pub fn auto_text_duration(msg_len: usize) -> f32 {
    (msg_len as f32) * TEXT_DURATION_PER_CHAR + TEXT_DURATION_BASE
}

/// Dialog 扩展（`[+0x34]` async 旗与销毁请求旗；Clear 的主存储在
/// `tick_exec.dialogs`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogExtRecord {
    /// `DialogSetAsync` `[dialog+0x34]=1`。
    pub async_flag: bool,
    /// `DialogDestroy`：解析门后调 `vt+0x5c`（E-0278 在档伪码）——按 E-0292
    /// 定谳＝「延迟关系解除请求登记槽」，置一次性旗标、**不立即除名容器**
    /// （真回收=请求泵沿留；已请求 dialog 的后续臂仍命中＝泵未跑行为）。
    pub destroy_requested: bool,
}

/// Dialog 扩展容器（键=dialog 句柄）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogExtState {
    pub dialogs: BTreeMap<i32, DialogExtRecord>,
    /// `ClearTextMessages` 清空消息区次数（清的是 `tick_exec.timed_texts`）。
    pub clear_text_count: u32,
    /// `DisplayLoadDialog` 单机非录像门通过次数（弹框归呈现层）。
    pub load_dialog_requests: u32,
}

impl DialogExtState {
    pub fn entry(&mut self, dialog: i32) -> &mut DialogExtRecord {
        self.dialogs.entry(dialog).or_default()
    }

    /// `DialogSetAsync(dialog)`：写 `[dialog+0x34]=1`。
    pub fn set_async(&mut self, dialog: i32) {
        self.entry(dialog).async_flag = true;
    }

    /// `DialogDestroy(dialog)`：解析门 miss 静默；命中置一次性销毁请求旗
    /// （幂等静默，不除名——E-0292 契约）。返是否在册。
    pub fn destroy(&mut self, present: bool, dialog: i32) -> bool {
        if !present {
            return false;
        }
        self.entry(dialog).destroy_requested = true;
        true
    }

    /// `GetClickedDialog`：事件键门 `0x8025a`/`0x8025c` 命中返 `[evt+0x20]`，否则 0。
    pub fn get_clicked_dialog(event_key: Option<u32>, field20: Option<i32>) -> i32 {
        match event_key {
            Some(EVENT_DIALOG_CLICKED_BUTTON | EVENT_DIALOG_CLICKED_DIALOG) => field20.unwrap_or(0),
            _ => 0,
        }
    }

    /// `GetClickedButton`：同双码门，读 `0x6f25ba90(evt)`＝`[evt+0x2c]`。
    pub fn get_clicked_button(event_key: Option<u32>, field2c: Option<i32>) -> i32 {
        match event_key {
            Some(EVENT_DIALOG_CLICKED_BUTTON | EVENT_DIALOG_CLICKED_DIALOG) => field2c.unwrap_or(0),
            _ => 0,
        }
    }
}

/// TimerDialog 扩展（`TimerDialogSetSpeed` 写 `[td+0x190]`；色值打包至 `+0x170/+0x16c`；
/// 显示旗读侧在 `tick_exec.timer_dialogs`）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TimerDialogExtRecord {
    /// `TimerDialogSetSpeed` `[td+0x190]`。
    pub speed: f32,
    /// `TimerDialogSetTimeColor` 打包至 `[td+0x170]`。
    pub time_color: u32,
    /// `TimerDialogSetTitleColor` 打包至 `[td+0x16c]`。
    pub title_color: u32,
    /// `DestroyTimerDialog` 销毁请求旗（调用形状未在档；按 E-0292 `Destroy*`
    /// 家族契约＝延迟请求登记、不除名——同族推定，登记注记）。
    pub destroy_requested: bool,
}

/// ARGB 打包 `A<<24 | R<<16 | G<<8 | B`（`TimerDialogSet*Color`/`SetCineFilter*Color` 同式）。
#[inline]
pub fn pack_argb(a: i32, r: i32, g: i32, b: i32) -> u32 {
    ((a as u32 & 0xff) << 24)
        | ((r as u32 & 0xff) << 16)
        | ((g as u32 & 0xff) << 8)
        | (b as u32 & 0xff)
}

/// `SetCineFilterTexMapFlags` 位变换（`((v&1)<<2)|(v&0xffffffc1)|1`）。
///
/// `flags >= 4` 静默忽略（返回 `None`，调用方保留旧值）。负值不属本函数域：
/// 比较的符号性无向量——桥对负实参结构化拒，不落到这里。
#[inline]
pub fn cine_tex_map_flags(flags: i32) -> Option<u32> {
    if flags >= 4 {
        return None;
    }
    let v = flags as u32;
    Some(((v & 1) << 2) | (v & 0xffff_ffc1) | 1)
}

/// `SetCineFilterBlendMode` 5 项跳表（`1..5` 恒等转发；`0` 默认传 `0`；`>=6` 忽略）。
/// 负值同 [`cine_tex_map_flags`]——桥结构化拒，不落到这里。
#[inline]
pub fn cine_blend_mode(mode: i32) -> Option<u32> {
    if mode >= 6 {
        return None;
    }
    Some(mode as u32)
}

/// UV 四角 min/max 排序（`SetCineFilterStartUV`/`EndUV` 自动排序至四顶点）。
#[inline]
pub fn sort_uv(u1: f32, v1: f32, u2: f32, v2: f32) -> [f32; 4] {
    [u1.min(u2), v1.min(v2), u1.max(u2), v1.max(v2)]
}

/// `CCineFilter` 数据面（`[CGameUI+0x3bc]+0x254`）。
///
/// 证据只给各字段的**写方**；除 NDC 四角外，初值未取证——未写前一律 `None`
/// （不造缺省）。
#[derive(Debug, Clone, PartialEq)]
pub struct CineFilterState {
    /// `+0x04` elapsed。
    pub elapsed: f32,
    /// `+0x08` duration。
    pub duration: f32,
    /// `+0x0c` displayed。
    pub displayed: bool,
    /// `+0x10` texture 串 id。
    pub texture_id: Option<i32>,
    /// `+0x3c` texMapFlags（位变换后）。
    pub tex_map_flags: Option<u32>,
    /// `+0x48` NDC 四角（默认 `(-1,-1,0.01)..(1,1,0.01)`——证据在档）。
    pub ndc: [f32; 12],
    /// `+0x60` StartUV 与 `+0x6c` EndUV（各 `[umin, vmin, umax, vmax]`）。
    pub start_uv: Option<[f32; 4]>,
    pub end_uv: Option<[f32; 4]>,
    /// `+0x7c` blendMode。
    pub blend_mode: Option<u32>,
    /// `+0x80` StartColor / `+0x8c` EndColor（ARGB 打包）。
    pub start_color: Option<u32>,
    pub end_color: Option<u32>,
}

impl Default for CineFilterState {
    fn default() -> Self {
        CineFilterState {
            elapsed: 0.0,
            duration: 0.0,
            displayed: false,
            texture_id: None,
            tex_map_flags: None,
            ndc: [
                -1.0, -1.0, 0.01, 1.0, -1.0, 0.01, -1.0, 1.0, 0.01, 1.0, 1.0, 0.01,
            ],
            start_uv: None,
            end_uv: None,
            blend_mode: None,
            start_color: None,
            end_color: None,
        }
    }
}

impl CineFilterState {
    pub fn set_duration(&mut self, d: f32) {
        self.duration = d;
    }

    pub fn set_displayed(&mut self, on: bool) {
        self.displayed = on;
    }

    pub fn set_texture(&mut self, id: i32) {
        self.texture_id = Some(id);
    }

    /// `SetCineFilterTexMapFlags`：`flags >= 4` 静默忽略（保旧值）；返是否写入。
    pub fn set_tex_map_flags(&mut self, flags: i32) -> bool {
        match cine_tex_map_flags(flags) {
            Some(v) => {
                self.tex_map_flags = Some(v);
                true
            }
            None => false,
        }
    }

    /// `SetCineFilterStartUV`：四参数自动 min/max 排序写四顶点。
    pub fn set_start_uv(&mut self, u1: f32, v1: f32, u2: f32, v2: f32) {
        self.start_uv = Some(sort_uv(u1, v1, u2, v2));
    }

    pub fn set_end_uv(&mut self, u1: f32, v1: f32, u2: f32, v2: f32) {
        self.end_uv = Some(sort_uv(u1, v1, u2, v2));
    }

    /// `SetCineFilterBlendMode`：`>= 6` 静默忽略；返是否写入。
    pub fn set_blend_mode(&mut self, mode: i32) -> bool {
        match cine_blend_mode(mode) {
            Some(v) => {
                self.blend_mode = Some(v);
                true
            }
            None => false,
        }
    }

    pub fn set_start_color(&mut self, a: i32, r: i32, g: i32, b: i32) {
        self.start_color = Some(pack_argb(a, r, g, b));
    }

    pub fn set_end_color(&mut self, a: i32, r: i32, g: i32, b: i32) {
        self.end_color = Some(pack_argb(a, r, g, b));
    }
}

/// `[CGameUI+0x180]` 界面态取值（`ShowInterface` 值域）。
pub const INTERFACE_FADEOUT: i32 = 1;
pub const INTERFACE_FADEIN: i32 = 2;
pub const INTERFACE_HIDDEN: i32 = 3;
pub const INTERFACE_SHOWN: i32 = 4;

/// `SetCinematicScene(portraitUnitId, color, speakerTitle, text, sceneDuration,
/// voiceoverDuration)` 六实参记录（`0x6f1f4860`：`[CGameUI+0x180] ∈ {1,3}` 分派至
/// `[+0x400]`/`[+0x3f4]`——呈现层；实参名序取 `common.j` 声明）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CinematicSceneRecord {
    pub portrait_unit_id: i32,
    /// `playercolor` 实参（句柄值原样）。
    pub player_color: i32,
    /// `speakerTitle`（串 id）。
    pub speaker_title_id: i32,
    /// `text`（串 id）。
    pub text_id: i32,
    pub scene_duration: f32,
    pub voiceover_duration: f32,
}

/// `ForceUIKey`/`ForceUICancel` 请求记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiForceRequest {
    /// `ForceUIKey(key)`（串 id）。
    Key(i32),
    /// `ForceUICancel()`。
    Cancel,
}

/// 过场 UI 状态寄存器（`[CGameUI+0x180/0x1ac/0x1b0/0x28c]`＋intro shot＋cinematic）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicUiState {
    /// `[CGameUI+0x180]`：`0`=未设、`1`=fadeout、`2`=fadein、`3`=hidden、`4`=shown。
    pub interface_state: i32,
    /// `[CGameUI+0x1ac]`（`EnableUserControl`）。
    pub user_control: i32,
    /// `[CWorldFrame+0x1c0]=!flag`。
    pub world_user_control_off: i32,
    /// `[CGameUI+0x1b0]`（`EnableUserUI`）。
    pub user_ui: i32,
    /// `[CGameUI+0x28c]`（`ForceCinematicSubtitles`）。
    pub force_subtitles: i32,
    /// `[CWorldFrame+0x324]`（`EnableOcclusion`）。
    pub occlusion: i32,
    /// `[CGameUI+0x410/0x414]` 小地图滤镜按钮（`EnableMinimapFilterButtons` 两实参）。
    pub minimap_filter_buttons: [i32; 2],
    /// `PlayCinematic` 写 `[CGameState+0x2fc]`。
    pub play_cinematic: Option<i32>,
    /// `PlayModelCinematic` 写 `[CGameState+0x308]`。
    pub play_model_cinematic: Option<i32>,
    /// `SetIntroShotModel` 写 `[[CGameState+0x30]+0x58]`。
    pub intro_shot_model: Option<i32>,
    /// `SetIntroShotText` 写 `[[CGameState+0x30]+0x4c]`。
    pub intro_shot_text: Option<i32>,
    /// `SetCinematicScene` 记录（`EndCinematicScene` 清）。
    pub cinematic_scene: Option<CinematicSceneRecord>,
    /// `ForceUIKey` / `ForceUICancel` 请求序（呈现层消费）。
    pub ui_force_requests: Vec<UiForceRequest>,
}

impl CinematicUiState {
    /// `ShowInterface(flag, fade)`：`[CGameUI+0x180]` 四态。
    ///
    /// 证据只钉死值域 `{1=fadeout, 2=fadein, 3=hidden, 4=shown}` 与「依 `flag` 和
    /// `fade > 0.0f` 选择」。下表由值名与两输入按语义一一对应推得（隐藏＝`flag=0`、
    /// 显示＝`flag=1`；带渐变＝`fade>0`）：体内是否另读当前 `[+0x180]` 态未转录，
    /// 登记未决。
    pub fn show_interface(&mut self, flag: bool, fade: f32) {
        self.interface_state = match (flag, fade > 0.0) {
            (false, true) => INTERFACE_FADEOUT,
            (true, true) => INTERFACE_FADEIN,
            (false, false) => INTERFACE_HIDDEN,
            (true, false) => INTERFACE_SHOWN,
        };
    }

    /// `EnableUserControl(flag)`：`[CGameUI+0x1ac]=flag`、`[CWorldFrame+0x1c0]=!flag`。
    pub fn enable_user_control(&mut self, flag: bool) {
        self.user_control = i32::from(flag);
        self.world_user_control_off = i32::from(!flag);
    }

    pub fn enable_user_ui(&mut self, flag: bool) {
        self.user_ui = i32::from(flag);
    }

    pub fn force_cinematic_subtitles(&mut self, flag: bool) {
        self.force_subtitles = i32::from(flag);
    }

    /// `EnableMinimapFilterButtons(a, b)`：两实参分写 `[+0x410]`/`[+0x414]`。
    pub fn enable_minimap_filter_buttons(&mut self, first: bool, second: bool) {
        self.minimap_filter_buttons = [i32::from(first), i32::from(second)];
    }

    pub fn enable_occlusion(&mut self, flag: bool) {
        self.occlusion = i32::from(flag);
    }
}
