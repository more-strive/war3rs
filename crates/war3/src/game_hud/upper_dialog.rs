//! E-0209 FUN_6f398340 / FUN_6f3a0af0, E-0335 FUN_6f3520f0,
//! E-0311 FUN_6f34eb60. FDF order differs from click registration order.
//! Use the same client host for the structural frame walk and hit test.
//! Per-dialog root positioning, alliance edits and network sends remain unproven.

use super::*;
use crate::render::frameui::{layout_px_rects_xy, walk_screen_with_control_state_xy};
use crate::world_runtime::quest_board::{QuestBoardState, quest};

/// CGameUI field displacements, from the actual keyboard switch and
/// HUD-PRESENT-EV2 click bindings, independent of legacy route labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum UpperDialog {
    Quests = 0x240,
    Allies = 0x238,
    Chat = 0x23c,
}

impl UpperDialog {
    pub fn from_panel(panel: u32) -> Option<Self> {
        [Self::Quests, Self::Allies, Self::Chat].into_iter().find(|x| *x as u32 == panel)
    }

    fn frame(self, multiplayer: bool) -> &'static str {
        match self {
            Self::Quests => "QuestDialog",
            Self::Allies => "AllianceDialog",
            Self::Chat if multiplayer => "ChatDialog",
            Self::Chat => "LogDialog",
        }
    }

    fn buttons(self,multiplayer:bool) -> &'static [&'static str] {
        match self {
            Self::Quests => &["QuestAcceptButton"],
            Self::Allies => &["AllianceAcceptButton","AllianceCancelButton"],
            Self::Chat if multiplayer => &["ChatAcceptButton"],
            Self::Chat => &["LogOkButton"],
        }
    }
}

#[derive(Default)]
pub(super) struct QuestView {
    pub(super) enabled: bool,
    title: String,
    description: String,
}

impl QuestView {
    /// 测试只读视图（2026-12-21 顶部 HUD 测试补强窗；`#[cfg(test)]` 门内，
    /// 不扩写面、零产品构建影响）。
    #[cfg(test)]
    pub(super) fn text(&self) -> (&str, &str) {
        (&self.title, &self.description)
    }
}

/// `0x6f3a8050` (E-0311 Q1) only shows details and the item list when the
/// quest is both discovered and enabled; both flags gate eligibility before
/// selecting the displayed quest. Required-first preference and list order
/// remain the existing selection heuristic.
pub(super) fn first_quest_for_view(store: &quest::QuestStore) -> Option<&quest::Quest> {
    store
        .order()
        .iter()
        .copied()
        .filter(|&id| {
            store.flag(id, quest::FLAG_ENABLED) && store.flag(id, quest::FLAG_DISCOVERED)
        })
        .min_by_key(|&id| !store.flag(id, quest::FLAG_REQUIRED))
        .and_then(|id| store.quest(id))
}

impl HudRuntime {
    pub fn sync_quests(&mut self, boards:&QuestBoardState) {
        let view=&mut self.quest_view;
        view.enabled=boards.hud.quest_button_enabled;
        if !boards.hud.quest_dialog_open {return}
        if let Some(q)=first_quest_for_view(&boards.quests) {
            view.title.clone_from(&q.title);
            view.description.clone_from(&q.description);
        } else {
            view.title.clear();
            view.description.clear();
        }
    }

    pub fn upper_enabled(&self, index: usize) -> bool {
        index < upper_buttonbar::BUTTONS.len() && (index != 0 || self.quest_view.enabled)
    }

    pub fn upper_dialog_name(&self, dialog: UpperDialog) -> &'static str {
        dialog.frame(self.upper_multiplayer)
    }

    pub fn upper_dialog_buttons(&self, dialog: UpperDialog) -> Vec<esc_menu::MenuButton> {
        let Some(b)=self.binding(self.upper_dialog_name(dialog)) else {return Vec::new()};
        let Some(tree)=&b.tree else {return Vec::new()};
        let host=self.esc_host();
        let rects=layout_px_rects_xy(&self.arena,tree,b.frame,host,UiScale::from_host(&host));
        dialog.buttons(self.upper_multiplayer).iter().enumerate().filter_map(|(code,name)|{
            let frame=find_descendant(&self.arena,b.frame,name)?;
            let bounds=rects.iter().find(|(id,_)| *id==frame)?.1;
            Some(esc_menu::MenuButton{frame,bounds,code:code as u32,shortcut:None})
        }).collect()
    }

    pub(super) fn append_upper_dialog(&self, list:&mut DrawList, host:LayoutRect, scale:UiScale, menu:esc_menu::MenuView, dialog:UpperDialog) {
        let Some(b)=self.binding(self.upper_dialog_name(dialog)) else {return};
        let Some(tree)=&b.tree else {return};
        let sub=walk_screen_with_control_state_xy(&self.arena,tree,b.frame,host,scale,bg_resolver,&[],menu.hovered.as_slice(),menu.pressed.as_slice(),None,None);
        merge_draw_list(list,sub);
    }

    #[cfg(feature="fontraster")]
    pub(super) fn upper_dialog_text(&self,menu:esc_menu::MenuView,dialog:UpperDialog,provider:&crate::render::atlas::AtlasGlyphProvider<'_>,strings:&crate::glue::getstr::GetStringTables)->Vec<crate::render::frameui::DrawQuad>{
        use crate::render::atlas::emit_screen_text_quads_with_state_xy;
        use crate::render::frameui::widgets::{RuntimeText,RuntimeTextMap};
        let Some(b)=self.binding(self.upper_dialog_name(dialog)) else {return Vec::new()};
        let Some(tree)=&b.tree else {return Vec::new()};
        let host=self.esc_host();
        let text:RuntimeTextMap=tree.nodes().iter().filter_map(|n|{
            let name=n.name.as_deref()?;
            let id=find_descendant(&self.arena,b.frame,name)?;
            let text=match name {
                "QuestDetailsTitle"=>self.quest_view.title.clone(),
                "QuestDisplay"=>self.quest_view.description.clone(),
                _=>strings.get(&n.text.as_ref()?.value,1024)?,
            };
            Some((id,RuntimeText{text,valign:None}))
        }).collect();
        emit_screen_text_quads_with_state_xy(&self.arena,tree,b.frame,host,UiScale::from_host(&host),1.0,provider,menu.hovered,menu.pressed,&[],Some(&text)).quads
    }
}
