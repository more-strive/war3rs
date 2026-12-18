//! DialogWar3 弹窗 UI 运行面（E-0246 事实② 消费 × E-0178 装配面绑定）。
//!
//! 证据链（纯消费零新 REA job）：
//! - **装配**（E-0178 §A1）：8 连查名原语 `FUN_6f09ef40` 写宿主
//!   `+0x18c..+0x1a8`（DialogText/Icon/ButtonOK·Yes·No/ButtonOK·Yes·No
//!   Backdrop）+8 非零守卫（任一子帧缺失返 0）——本面
//!   [`DialogWar3Face::assemble`] 同序承载（绑定表单一源=
//!   [`crate::dialog::assembly::CDIALOG_WAR3_BINDS`]）。
//! - **显示**（E-0246 事实② `FUN_6f29e8f0` 编序）：模式选择
//!   `FUN_6f29c500(mode∈{0,1,2,3})`（模板表 0x6f97587c+按钮组显隐——组帧
//!   =+0x1a0/+0x1a4/+0x1a8，经 E-0178 绑定定名=三 ButtonBackdrop；0/1/3：
//!   A 显 B/C 隐、2：A 隐 B/C 显；写 [+0x170]=模式）→`SetText`(单例+0x18c
//!   文案帧)→缩放 `FUN_6f0bd7c0(max(0.1613, v+0.133375))`→kind
//!   `[0x5d]=p2?p1:0`（有 callback 才落令牌）→焦点/层→双 vt+0xd4 显示。
//! - **关闭**（`FUN_6f28db50`，raw `ev-p1-popup-g-class-o55q.json` 全文复读）：
//!   门（单例≠0∧（flag≠0∨可见门））→屏恢复（FUN_6f0ca020(0) 对象；
//!   [0x5f]==0→vt+0xd0 否则 vt+0xd4）→弹窗/子帧 vt+0xd0 隐→FUN_6f09c6f0→
//!   vt+0x20(0)→`[0x5b]=0/[0x5f]=1`→FUN_6f30ecd0→**flag≠0∧callback[0x5e]≠0**：
//!   staging `{+0xc=单例, +0x8=[0x5d] 显示期保存令牌, +0x10=关闭位 ECX}`→
//!   callback vt+0xc（staging 即事件对象——E-0272 刀二未决②销案；描述符
//!   +0x1c=**0x40090064** 槽3 case 族键）→弹窗 vt+0xd8(1) 销毁→单例=0。
//!   槽3 侧读法（FUN_6f2d22f0/FUN_6f296850 `switch(*(event+8))` 直证）：
//!   **回投 case=显示期 [0x5d] 令牌**（非关闭位 ECX），关闭位 ECX 落
//!   staging+0x10（门控/注销载荷——FUN_6f2cc180 `FUN_6f30fa20(*(param+0x10))`
//!   同域）。
//! - **模态查询**（`FUN_6f292320`）：单例≠0 ∧ (+0xb0&3)==0 ∧ [+0x170]==3。
//!
//! **模型承载边界**：帧可见性以 `FrameBody::flags_c` 低 2 位（E-0216 槽9
//! 守卫位=渲染/布局行走跳过域）为显示/隐藏承载面——E-0177 vt+0xd4/0xd0
//! 对 +0xb0 的逐位写方未证，位映射=模型级注记；菜单渲染把模式纹理施加到
//! `DialogIcon`（`FUN_6f29c500` 站 0x6f29c51f 取 [+0x190]——E-0246 批 e
//! 事实④字节级钉值：施加 call 0x6f29c534→FUN_6f0a62a0 五参形）；屏恢复
//! （[0x5f]→当前屏显隐）归调用方（screenmgr 域）；
//! 帧树销毁（vt+0xd8）不模拟（arena 层无销毁原语——模型置 `visible=false`）。
//!
//! **点击分发**（E-0246 批 e 事实③，2026-12-18 MENU-BTNCLICK-W 消费）：
//! 装配期三钮以事件号 0 直挂宿主（事实①——注册面
//! `assembly::CDIALOG_WAR3_BUTTON_REGS`）；slot3 帧比较体 0x6f296580 门链
//! （事件码 0＋[+0xb0]&3==0 可见）→载荷 event+0xc 三支→close(kind
//! {OK=0/No=2/Yes=1}, flag=1)——模型 [`DialogWar3Face::button_click_kind`]，
//! 体内 E8 恰 3 站全→close＝点击路无点击音（键路 slot21 才有
//! FUN_6f33b500）。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::glue::popupface::{
    dialog_button_visibility, DIALOG_CLOSE_EVENT_KEY, DIALOG_MODE_TEMPLATES, DIALOG_SCALE_BIAS,
    DIALOG_SCALE_MIN,
};

/// 装配失败面（E-0178 §A1 8 非零守卫：任一子帧缺失=装配返 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogFaceError {
    pub missing: &'static str,
}

// ---- 装配期三钮注册（E-0246 批 e 事实①） ----

/// 弹窗按钮注册事件号（三注册站 push 栈顶同值；与
/// [`crate::dialog::assembly::BUTTON_EVENT_NO`] 同值单源）。
pub const BUTTON_EVENT_NO: u32 = crate::dialog::assembly::BUTTON_EVENT_NO;

/// 一条按钮注册记录（装配期 [`DialogWar3Face::assemble` 填充——批 e 事实①
/// 三钮事件号 0 直挂宿主的模型承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonEventReg {
    /// 钮帧（[`crate::dialog::assembly::CDIALOG_WAR3_BINDS`] 槽 2/3/4）。
    pub frame: FrameId,
    /// 注册事件号（恒 0——slot3 门1 事件码闭环）。
    pub event_no: u32,
}

// ---- slot3 点击分发（E-0246 批 e 事实③——帧比较体 0x6f296580） ----

/// slot3 帧比较体 VA（逐钮↔kind 绑定；全 .text E8/E9 零直调 caller——纯
/// vtable 槽3 分发，.rdata/.data dword 引用唯一=0x6f97716c 槽位）。
pub const DIALOG_SLOT3_BUTTON_DISPATCH_VA: u32 = 0x6f29_6580;
/// slot3 失败支 VA（`33 c0 5d c2 04 00` xor eax,eax; pop ebp; ret 4——门拒
/// 与三支全不中共用；体界 cc @0x6f2965f4，体长 0x74）。
pub const DIALOG_SLOT3_FAIL_TAIL_VA: u32 = 0x6f29_65ee;

// ---- 模板消费帧（E-0246 批 e 事实④——施加站与 [+0x190] 消费帧钉值） ----

/// 模板消费帧槽（`CDIALOG_WAR3_BINDS[1]`=+0x190=DialogIcon——施加站
/// 0x6f29c51f `mov ecx,[edi+0x190]` 直证）。
pub const DIALOG_ICON_BIND_SLOT: usize = 1;
/// 模式选择体模板施加站 VA（`mov ecx,[edi+0x190]`）。
pub const DIALOG_ICON_APPLY_STATION_VA: u32 = 0x6f29_c51f;
/// 模式选择体施加 call 站 VA（`FUN_6f0a62a0(模板表[mode], 0,0,0,1)` 五参形
/// ——原语==`game_hud::backdrop::BACKDROP_TILE_VARIANT_INSTALL_VA` 同值单源）。
pub const DIALOG_ICON_APPLY_CALL_VA: u32 = 0x6f29_c534;

/// 关闭回投事件（staging →callback vt+0xc→屏槽3 case 族键 0x40090064）。
///
/// - `kind` = 回投 case 号 = **显示期保存令牌 [0x5d]**（`p2?p1:0`——有
///   callback 才落；staging+8）；
/// - `payload` = 关闭位 ECX（staging+0x10 门控/注销载荷——E-0272 刀三
///   常量族 {0,1,2}/延迟切屏域透传 `[+0x180]`/`[+0x184]`/0 的承载位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogClosedEvent {
    pub kind: u32,
    pub payload: u32,
    pub event_key: u32,
}

/// DialogWar3 弹窗 UI 运行面（单例模型——`DAT_6fbe535c` 的库内承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct DialogWar3Face {
    /// 8 绑定槽（`CDIALOG_WAR3_BINDS` 序：Text/Icon/ButtonOK·Yes·No/
    /// ButtonOK·Yes·No Backdrop——E-0178 偏移 0x18c..0x1a8 同序）。
    fields: [Option<FrameId>; 8],
    /// 当前模式（[+0x170]；`None`=未显示）。
    mode: Option<u8>,
    /// kind 令牌（[0x5d]=p2?p1:0——无 callback 落 0）。
    kind: u32,
    /// 文案（SetText 单例+0x18c 文案帧——记录面承载）。
    text: String,
    /// 显示态（单例在场）。
    visible: bool,
    /// 显示序缩放域值。
    scale: f32,
    /// callback 在场位（[0x5e] 换装面——关闭回投门）。
    has_callback: bool,
    /// 装配期三钮注册记录（批 e 事实①：`CDIALOG_WAR3_BUTTON_REGS` 序——
    /// 事件号 0 直挂宿主）。
    button_regs: [Option<ButtonEventReg>; 3],
    /// 显示期模板施加记录（批 e 事实④：`FUN_6f29c500` 站 0x6f29c51f 取
    /// [+0x190] 施加 `FUN_6f0a62a0(模板表[mode], 0,0,0,1)`——施加值面）。
    icon_template: Option<&'static str>,
}

/// 显示序缩放（`FUN_6f0bd7c0(max(0.1613, v+0.133375))`——字面钉值）。
pub const fn dialog_scale(value: f32) -> f32 {
    if DIALOG_SCALE_MIN > value + DIALOG_SCALE_BIAS {
        DIALOG_SCALE_MIN
    } else {
        value + DIALOG_SCALE_BIAS
    }
}

impl DialogWar3Face {
    /// 装配（E-0178 §A1：8 连查名+8 非零守卫；查名走 arena 名字注册表——
    /// `FUN_6f09ef40` 名字哈希查找的模型承载）。
    pub fn assemble(arena: &FrameArena) -> Result<Self, DialogFaceError> {
        let mut fields = [None; 8];
        for (slot, bind) in crate::dialog::assembly::CDIALOG_WAR3_BINDS
            .iter()
            .enumerate()
        {
            let frame = arena
                .find_child(bind.name)
                .ok_or(DialogFaceError { missing: bind.name })?;
            fields[slot] = Some(frame);
        }
        // 装配期三钮注册记录（批 e 事实①：事件号 0 直挂宿主——注册↔slot3
        // 门1 分发闭环；站静态面=`CDIALOG_WAR3_BUTTON_REGS`）。
        let mut button_regs = [None; 3];
        for (i, reg) in crate::dialog::assembly::CDIALOG_WAR3_BUTTON_REGS
            .iter()
            .enumerate()
        {
            button_regs[i] = Some(ButtonEventReg {
                frame: fields[reg.bind_slot].expect("8 绑定守卫已过"),
                event_no: reg.event_no,
            });
        }
        Ok(Self {
            fields,
            mode: None,
            kind: 0,
            text: String::new(),
            visible: false,
            scale: dialog_scale(0.0),
            has_callback: false,
            button_regs,
            icon_template: None,
        })
    }

    /// 显示（`FUN_6f29e8f0` 编序模型）。
    ///
    /// - 模式选择：记录供 `DialogIcon` 读取的模式；按钮组显隐
    ///   （三 Backdrop 帧 flags_c 低 2 位清/置——0/1/3：OK 显 Yes/No 隐；
    ///   2：反向）；
    /// - `SetText`：文案帧（+0x18c）内容=记录面；
    /// - 缩放：`dialog_scale(scale_value)`；
    /// - kind：`has_callback` 才落令牌（`[0x5d]=p2?p1:0`）；
    /// - 显示：`visible=true`（双 vt+0xd4 模型位）。
    pub fn show(
        &mut self,
        arena: &mut FrameArena,
        mode: u8,
        text: &str,
        kind_token: u32,
        has_callback: bool,
        scale_value: f32,
    ) {
        let mode = mode & 3;
        // 按钮组显隐（FUN_6f29c500：三 Backdrop 帧 0/1/3=A 显 B/C 隐；2 反向）。
        let [ok_vis, yes_vis, no_vis] = dialog_button_visibility(mode);
        let plan = [(5usize, ok_vis), (6, yes_vis), (7, no_vis)];
        for &(slot, vis) in &plan {
            if let Some(frame) = self.fields[slot] {
                let flags = arena.body_mut(frame).flags_c;
                arena.body_mut(frame).flags_c = if vis { flags & !3 } else { flags | 3 };
            }
        }
        self.mode = Some(mode);
        // 模板施加记录（批 e 事实④：消费帧=[+0x190]（`DIALOG_ICON_BIND_SLOT`
        // =装配序第 2 名 DialogIcon）——`FUN_6f29c500` 守卫 `[+0x170]!=mode` 由
        // 上游可见门（重复显示拒）承载，同态重显不到达；施加原语
        // `FUN_6f0a62a0(模板表[mode],0,0,0,1)`（站 0x6f29c51f/0x6f29c534），
        // 模板表 0x6f97587c[3] 复用[1] 指针）。
        self.icon_template = Some(DIALOG_MODE_TEMPLATES[mode as usize]);
        self.text = text.to_string();
        self.scale = dialog_scale(scale_value);
        self.has_callback = has_callback;
        self.kind = if has_callback { kind_token } else { 0 };
        self.visible = true;
    }

    /// 关闭（`FUN_6f28db50` 编序模型）。
    ///
    /// `payload` = 关闭位 ECX（staging+0x10）；`flag` = 关闭位 EDX。
    /// 返回 `Some` = staging 回投（**flag≠0 ∧ callback 在场**——事件键
    /// 0x40090064，`kind`=显示期保存令牌 [0x5d]，调用方分发到 **callback
    /// 屏**槽3：`switch(*(event+8))`=令牌 ⇒ case=令牌）；`None`=无回投。
    /// 关闭后 `visible=false`（单例清零；vt+0xd8 销毁不模拟——模型位）。
    /// 屏恢复（[0x5f]→当前屏显隐）归调用方（先于回投——原版序）。
    pub fn close(&mut self, payload: u32, flag: u32) -> Option<DialogClosedEvent> {
        self.visible = false;
        let mode = self.mode.take();
        let _ = mode;
        self.icon_template = None;
        self.text.clear();
        if self.has_callback && flag != 0 {
            let ev = DialogClosedEvent {
                kind: self.kind,
                payload,
                event_key: DIALOG_CLOSE_EVENT_KEY,
            };
            // [0x5e]=0/[0x5d]=0（原版回投块内置位后即清——二次关闭不可能再回投）。
            self.has_callback = false;
            self.kind = 0;
            Some(ev)
        } else {
            None
        }
    }

    /// 模态查询谓词（`FUN_6f292320`：单例≠0 ∧ (+0xb0&3)==0 ∧ 模式==3）。
    pub fn is_modal(&self, b0_and_3: u32) -> bool {
        self.visible && b0_and_3 == 0 && self.mode == Some(3)
    }

    /// 当前模式（`None`=未显示）。
    pub fn mode(&self) -> Option<u8> {
        self.mode
    }

    /// 当前 `DialogIcon` 的模式纹理路径（模板表 0x6f97587c——显示期施加记录
    /// 读数，批 e 事实④）。
    pub fn mode_template(&self) -> Option<&'static str> {
        self.icon_template
    }

    /// 模板消费帧（`DIALOG_ICON_BIND_SLOT`=[+0x190]=DialogIcon——批 e 事实④）。
    pub fn icon_frame(&self) -> Option<FrameId> {
        self.fields[DIALOG_ICON_BIND_SLOT]
    }

    /// 装配期按钮注册记录（`CDIALOG_WAR3_BUTTON_REGS` 序；批 e 事实①）。
    pub fn button_reg(&self, i: usize) -> Option<ButtonEventReg> {
        self.button_regs.get(i).copied().flatten()
    }

    /// slot3 逐钮 kind 分发（批 e 事实③帧比较体 0x6f296580 字节级复译——
    /// 门链+三支比较纯模型；close 编序归调用方宿主序）。
    ///
    /// 输入：`event_no`=event+8（装配期注册事件号）、`clicked`=event+0xc
    /// （被点钮帧指针）、`b0_and_3`=宿主 +0xb0&3 可见态读数。
    ///
    /// - 门1：`event_no != 0` → `None`（`cmp dword [eax+8],0`@0x6f296586 +
    ///   `75 62` jnz 失败支——注册↔分发闭环）；
    /// - 门2：`b0_and_3 & 3 != 0` → `None`（`test byte [ecx+0xb0],3`
    ///   @0x6f29658c + `75 59` jnz 失败支——极性=e270n raw 窗 112B 机械解出，
    ///   可见位清=可点，与 FUN_6f292320 模态查询 `&3==0` 同约定）；
    /// - 载荷 `clicked` 三支（体序 OK→No→Yes）：
    ///   `==[+0x194]`（槽2）→ `Some(0)`／`==[+0x19c]`（槽4）→ `Some(2)`／
    ///   `==[+0x198]`（槽3）→ `Some(1)`——`Some`=close 载荷 kind（flag 恒 1，
    ///   `lea edx,[ecx±1]`/`mov edx,ecx`）；全不中→`None`（`xor eax,eax`
    ///   失败支 0x6f2965ee）。
    ///
    /// 体内 E8 恰 3 站全→`popupface::DIALOG_CLOSE_VA`＝无点击音站（对照
    /// slot21 键路 2×FUN_6f33b500）——点击路零 AudioCall。
    pub fn button_click_kind(&self, event_no: u32, clicked: FrameId, b0_and_3: u32) -> Option<u32> {
        if event_no != BUTTON_EVENT_NO {
            return None; // 门1：非注册事件码（75 62 jnz 失败支）
        }
        if b0_and_3 & 3 != 0 {
            return None; // 门2：可见位置位（75 59 jnz 失败支）
        }
        if Some(clicked) == self.fields[2] {
            Some(0) // +0x194 DialogButtonOK → close(kind=0, flag=1)
        } else if Some(clicked) == self.fields[4] {
            Some(2) // +0x19c DialogButtonNo → close(kind=2, flag=1)
        } else if Some(clicked) == self.fields[3] {
            Some(1) // +0x198 DialogButtonYes → close(kind=1, flag=1)
        } else {
            None // 三支全不中：xor eax,eax 失败支
        }
    }

    /// kind 令牌（显示期 [0x5d] 承载值）。
    pub fn kind(&self) -> u32 {
        self.kind
    }

    /// 文案（SetText 记录面）。
    pub fn text(&self) -> &str {
        &self.text
    }

    /// 显示态。
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// 显示序缩放域值。
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// 绑定槽帧（`CDIALOG_WAR3_BINDS` 序；装配后恒 `Some`）。
    pub fn field(&self, slot: usize) -> Option<FrameId> {
        self.fields.get(slot).copied().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fdf::cframe::build::DefNode;

    fn node(kind: &str, name: &str) -> DefNode {
        DefNode {
            fdf_kind: Some(kind.into()),
            tree_id: None,
            name: Some(name.into()),
            children: Vec::new(),
        }
    }

    /// 合成 arena：DialogWar3 根+8 绑定名子帧（E-0178 §A1 序）。
    fn synth_arena() -> (FrameArena, FrameId) {
        let names = [
            ("TEXT", "DialogText"),
            ("TEXT", "DialogIcon"),
            ("GLUETEXTBUTTON", "DialogButtonOK"),
            ("GLUETEXTBUTTON", "DialogButtonYes"),
            ("GLUETEXTBUTTON", "DialogButtonNo"),
            ("BACKDROP", "DialogButtonOKBackdrop"),
            ("BACKDROP", "DialogButtonYesBackdrop"),
            ("BACKDROP", "DialogButtonNoBackdrop"),
        ];
        let defs = DefNode {
            fdf_kind: Some("DIALOG".into()),
            tree_id: None,
            name: Some("DialogWar3".into()),
            children: names.iter().map(|&(k, n)| node(k, n)).collect(),
        };
        let mut arena = FrameArena::new();
        let root = arena.build_from_defs(&defs);
        (arena, root)
    }

    /// 装配+显示+按钮组显隐+关闭回投四面（合成）。
    #[test]
    fn synth_assemble_show_close() {
        let (mut arena, _root) = synth_arena();
        let mut face = DialogWar3Face::assemble(&arena).expect("装配");
        assert_eq!(
            face.field(0).expect("Text 槽"),
            arena.find_child("DialogText").unwrap()
        );
        // 显示（模式 2=A 隐 B/C 显；有 callback 落 kind=5）。
        face.show(&mut arena, 2, "继续吗？", 5, true, 0.0);
        assert_eq!(face.mode(), Some(2));
        assert_eq!(
            face.mode_template(),
            Some("ui\\widgets\\glues\\dialogbox-question.blp")
        );
        assert_eq!(face.kind(), 5);
        assert_eq!(face.text(), "继续吗？");
        assert!(face.is_visible());
        assert!((face.scale() - 0.1613).abs() < 1e-6, "0 值→MIN 钳制");
        // 按钮组显隐：模式 2=OK 隐（守卫位置位）/Yes·No 显。
        let okb = arena.find_child("DialogButtonOKBackdrop").unwrap();
        let yesb = arena.find_child("DialogButtonYesBackdrop").unwrap();
        assert_ne!(arena.body(okb).visible_gate_bits(), 0, "OK 组隐藏");
        assert_eq!(arena.body(yesb).visible_gate_bits(), 0, "Yes 组显示");
        // 模态谓词：模式 2 非 3 → false。
        assert!(!face.is_modal(0));
        // 关闭回投（flag=1；payload=关闭位 ECX，kind=显示期保存令牌 [0x5d]）。
        let ev = face.close(9, 1).expect("staging 回投");
        assert_eq!(
            ev,
            DialogClosedEvent {
                kind: 5,
                payload: 9,
                event_key: 0x4009_0064
            }
        );
        assert!(!face.is_visible());
        assert_eq!(face.mode(), None, "单例清零");
        assert_eq!(face.kind(), 0, "[0x5d]=0 关闭块内清（二次回投不可能）");
        // 二次关闭：可见门拒。
        assert!(face.close(9, 1).is_none());
        // 再显模式 3 → 模态门开（b0&3==0）。
        face.show(&mut arena, 3, "err", 0, false, 1.0);
        assert!(face.is_modal(0));
        assert!(!face.is_modal(2));
        // 关闭 flag=0 → 无回投。
        assert!(face.close(0, 0).is_none());
        // 无 callback 面：kind 落 0。
        face.show(&mut arena, 0, "x", 7, false, 0.0);
        assert_eq!(face.kind(), 0, "[0x5d]=p2?p1:0——无 callback 落 0");
        assert!(face.close(7, 1).is_none(), "无 callback 无回投");
    }

    /// 装配失败面：缺一子帧（8 非零守卫）。
    #[test]
    fn synth_assemble_missing_child() {
        let defs = DefNode {
            fdf_kind: Some("DIALOG".into()),
            tree_id: None,
            name: Some("DialogWar3".into()),
            children: vec![node("TEXT", "DialogText")],
        };
        let mut arena = FrameArena::new();
        arena.build_from_defs(&defs);
        let err = DialogWar3Face::assemble(&arena).unwrap_err();
        assert_eq!(err.missing, "DialogIcon", "按序首个缺失子帧");
    }

    /// slot3 逐钮 kind 分发（E-0246 批 e 事实③门链三支模型对拍）＋装配期
    /// 三钮注册记录（批 e 事实①）＋模板施加记录（批 e 事实④）。
    #[test]
    fn synth_button_click_dispatch_and_regs() {
        let (mut arena, _root) = synth_arena();
        let mut face = DialogWar3Face::assemble(&arena).expect("装配");
        // 批 e 事实①：三注册记录＝事件号 0 直挂槽 2/3/4 钮帧。
        let ok = face.field(2).expect("OK 钮帧");
        let yes = face.field(3).expect("Yes 钮帧");
        let no = face.field(4).expect("No 钮帧");
        let regs: [(FrameId, u32); 3] = [
            (
                face.button_reg(0).expect("注册 0").frame,
                face.button_reg(0).unwrap().event_no,
            ),
            (
                face.button_reg(1).expect("注册 1").frame,
                face.button_reg(1).unwrap().event_no,
            ),
            (
                face.button_reg(2).expect("注册 2").frame,
                face.button_reg(2).unwrap().event_no,
            ),
        ];
        assert_eq!(
            regs,
            [
                (ok, BUTTON_EVENT_NO),
                (yes, BUTTON_EVENT_NO),
                (no, BUTTON_EVENT_NO)
            ],
            "事件号 0（BUTTON_EVENT_NO 单源）直挂宿主"
        );
        // 模板施加：显前无记录/显后落模板/关后清零（批 e 事实④施加值面）。
        assert_eq!(face.mode_template(), None, "显前无施加记录");
        face.show(&mut arena, 2, "继续吗？", 5, true, 0.0);
        assert_eq!(
            face.mode_template(),
            Some("ui\\widgets\\glues\\dialogbox-question.blp"),
            "模式 2 施加模板表[2]"
        );
        assert_eq!(
            face.icon_frame(),
            Some(arena.find_child("DialogIcon").unwrap()),
            "消费帧=[+0x190] 槽位"
        );
        // 门1：非注册事件码 → None（75 62 jnz 失败支）。
        assert_eq!(face.button_click_kind(1, ok, 0), None, "门1 事件码非 0 拒");
        // 门2：可见位置位 → None（75 59 jnz 失败支）。
        assert_eq!(face.button_click_kind(0, ok, 3), None, "门2 不可见拒");
        // 三支（体序 OK→No→Yes；kind=close 载荷，flag 恒 1）。
        assert_eq!(face.button_click_kind(0, ok, 0), Some(0), "OK+0x194→kind 0");
        assert_eq!(face.button_click_kind(0, no, 0), Some(2), "No+0x19c→kind 2");
        assert_eq!(
            face.button_click_kind(0, yes, 0),
            Some(1),
            "Yes+0x198→kind 1"
        );
        // 全不中 → None（xor eax,eax 失败支）。
        assert_eq!(
            face.button_click_kind(0, face.field(0).expect("Text 帧"), 0),
            None,
            "三支全不中拒"
        );
        // 关闭后模板记录清零（单例清零族）。
        assert!(face.close(9, 1).is_some());
        assert_eq!(face.mode_template(), None, "关后施加记录清");
    }
}
