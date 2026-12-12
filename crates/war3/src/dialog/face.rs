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
//! 对 +0xb0 的逐位写方未证，位映射=模型级注记；模式模板的**消费帧**未证
//! （模板路径经 [`crate::glue::popupface::DIALOG_MODE_TEMPLATES`] 记录面
//! 承载，不猜落点）；屏恢复（[0x5f]→当前屏显隐）归调用方（screenmgr 域）；
//! 帧树销毁（vt+0xd8）不模拟（arena 层无销毁原语——模型置 `visible=false`）。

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
        Ok(Self {
            fields,
            mode: None,
            kind: 0,
            text: String::new(),
            visible: false,
            scale: dialog_scale(0.0),
            has_callback: false,
        })
    }

    /// 显示（`FUN_6f29e8f0` 编序模型）。
    ///
    /// - 模式选择：记录模式+模板路径（消费帧未证=记录面）；按钮组显隐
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

    /// 当前模式模板路径（模板表 0x6f97587c；消费帧未证=记录面）。
    pub fn mode_template(&self) -> Option<&'static str> {
        self.mode.map(|m| DIALOG_MODE_TEMPLATES[m as usize])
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
}
