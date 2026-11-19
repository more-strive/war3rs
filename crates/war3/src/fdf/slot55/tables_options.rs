//! OptionsMenu 槽55 绑定表（E-0289③ 增补判读收口：w37 第 1 轮判读刀）。
//!
//! **三方机械锚**（零新 REA job，全在库 raw 直读）：
//! - 注册段汇编（raw `e0167d-slot55-asm` 0x6f290b8e..0x6f290c0c）：装载尾
//!   `FUN_6f295030` 后 9 条直发注册——`MOV ECX,[ESI+字段]` ×
//!   `PUSH payload` × `CALL {6f0ac5f0|6f0ab340|6f0b4070}`，字段↔payload
//!   一一对应（MusicCheckBox+0x278→6 … TextureQualityMenu+0x244→0xe）；
//!   五名钮 `FUN_6f2922d0(名,payload)`（0→+0x1f0/1→+0x1f4/2→+0x1f8/
//!   3→+0x29c/4→+0x2a0——存序后移一格，asm 次序钉定）。
//! - 字段名表（E-0167 事实② 摘要 `e0167-escdlg.txt` 36 字段：名字 100% 在
//!   OptionsMenu.fdf 帧树）。
//! - case 体（raw `e116a-optcases` 批 19 handler）：case6/8/0xb=
//!   `FUN_6f023310(0x1a/0x1c/0x1e, FUN_6f0be360(0x20))` 应用+vt+0x10c 同步
//!   （+0x27c/+0x274）；case7/9/0xc=`FUN_6f023310(0x1b/0x1d/5,
//!   FUN_6f7712e0())`；case0xe=TextureQualityMenu 选择档位→{9,10} 派生
//!   （FUN_6f298fe0 体级）；case0xd=ResolutionMenu 刷新（FUN_6f298630）；
//!   case0xa=ProviderMenu `+0x168 0→1` 一次性门（FUN_6f2986e0）。
//! - 偏好 id↔注册表名（E-0009 79 项表：0x1a=music/0x1b=musicvolume/
//!   0x1c=sfx/0x1d=sfxvolume/0x1e=ambient/5=gamma/8=texquality/9=miplevel/
//!   10=texcolordepth）——与 E-0272 刀二 OK 11 对（菜单域七对+裸四 id）
//!   及 E-0289⑤ 装载尾同步（0x1a→+0x27c/0x1c→+0x274 族）三方互证。
//!
//! **E-0120 vs E-0121④ 表述冲突裁决（w33 未决②）**：case 体直证「编辑即
//! 应用」——`FUN_6f023310(id,控件读数)` 为应用态机分派器（内含设备 id 的
//! 枚举分支=E-0120「设备列表刷新族」标签来源；`FUN_6f023e00` 单例确保=
//! 其「偏好读」标签）；E-0121④ 写集 id 归属体级确证。w33「编辑只应用
//! 运行期、落盘归 OK」工程承载成立。
//!
//! **通道注记**：直发九行走 `0x400c0064` 列族键——6/8/0xb 原语
//! `FUN_6f0ac5f0`（E-0102③ 直证）；7/9/0xc=`FUN_6f0ab340`（滑值形）、
//! 0xa/0xd/0xe=`FUN_6f0b4070`（列选形）为同族挂载对（E-0289③ 对合口径，
//! 逐键未证——`column_channel=true` 承载列族域，不另立键断言）。
//!
//! **未入本表的控件**：其余复选框/滑条（Gameplay 族、Sound 族余员）与
//! 七菜单无槽55 注册（E-0102[3]+e0167d 注册段穷尽性）——其编辑面经
//! OK 差异检测（E-0272 刀二 11 对）/装载侧（E-0289⑤）承载，本表不补。

use super::tables::{BindRow, BindTable};

/// OptionsMenu（屏 3）槽55 表：`FUN_6f2902c0` 装载尾注册段原序
/// （五名钮 asm 先序 + 九直发注册 asm 段序）。
pub const OPTIONS_TABLE: BindTable = BindTable {
    index: 3,
    class: "COptionsMenu",
    slot55_va: 0x6f29_02c0,
    rows: &[
        BindRow::Fixed {
            name: "GameplayButton",
            event: Some(0),
            field: Some(0x1f0),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "VideoButton",
            event: Some(1),
            field: Some(0x1f4),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "SoundButton",
            event: Some(2),
            field: Some(0x1f8),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "OKButton",
            event: Some(3),
            field: Some(0x29c),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        BindRow::Fixed {
            name: "CancelButton",
            event: Some(4),
            field: Some(0x2a0),
            kind: "GLUETEXTBUTTON",
            enable_gate: false,
            column_channel: false,
        },
        // ── 直发族（0x400c0064 列族；注册段 asm 0x6f290b8e.. 起）──
        BindRow::Fixed {
            name: "MusicCheckBox",
            event: Some(0x06),
            field: Some(0x278),
            kind: "CHECKBOX",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "MusicVolumeSlider",
            event: Some(0x07),
            field: Some(0x27c),
            kind: "SLIDER",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "SoundCheckBox",
            event: Some(0x08),
            field: Some(0x270),
            kind: "CHECKBOX",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "SoundVolumeSlider",
            event: Some(0x09),
            field: Some(0x274),
            kind: "SLIDER",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "ProviderMenu",
            event: Some(0x0a),
            field: Some(0x290),
            kind: "POPUPMENU",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "AmbientCheckBox",
            event: Some(0x0b),
            field: Some(0x280),
            kind: "CHECKBOX",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "GammaSlider",
            event: Some(0x0c),
            field: Some(0x238),
            kind: "SLIDER",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "ResolutionMenu",
            event: Some(0x0d),
            field: Some(0x258),
            kind: "POPUPMENU",
            enable_gate: false,
            column_channel: true,
        },
        BindRow::Fixed {
            name: "TextureQualityMenu",
            event: Some(0x0e),
            field: Some(0x244),
            kind: "POPUPMENU",
            enable_gate: false,
            column_channel: true,
        },
    ],
};
