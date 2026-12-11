//! menuflow 装配·音频解析器与已载偏好应用（E-0029/E-0129 War3Patch.mpq war3skins 可读流；
//! 2026-12-11 自 `assemble.rs` 外移）。

use super::*;

// ---------------------------------------------------------------------------
// 音频解析器（E-0029/E-0129：War3Patch.mpq war3skins 只读流）
// ---------------------------------------------------------------------------

pub(crate) struct PatchResolver {
    pub flow: Option<crate::assetflow::AssetFlow>,
}

impl NameResolver for PatchResolver {
    fn resolve(&self, name: &str) -> Option<String> {
        self.flow.as_ref().and_then(|f| f.resolve_hit(name).ok())
    }
}

/// E-0127 批量应用链的七条 AudioApply（FUN_6f026df0 → FUN_6f023240）。
pub(in crate::menuflow) fn apply_loaded_audio_preferences(
    rt: &mut crate::glue::evtrt::EventRuntime,
    director: &mut AudioDirector<impl crate::audio::AudioBackend, impl NameResolver>,
) {
    use crate::prefs::{apply_action, ApplyAction, ApplySink, BATCH_APPLY_ORDER};

    let mut sink = ApplySink::default();
    for id in BATCH_APPLY_ORDER {
        if apply_action(id) == Some(&ApplyAction::AudioApply) {
            if let Some(toggle) = rt
                .prefs
                .apply_loaded(&rt.probe, id as i32, &mut sink)
                .and_then(|outcome| outcome.audio)
            {
                director.apply_audio_toggle(toggle);
            }
        }
    }
}

pub(super) fn open_patch_resolver(base: &Path) -> PatchResolver {
    let mpq = base.join("War3Patch.mpq");
    let flow = (|| -> std::io::Result<crate::assetflow::AssetFlow> {
        let mut archive = crate::mpq::Archive::open(&mpq)?;
        let crypt = crate::mpq::CryptTable::new();
        let skins = archive.read_file(&crypt, b"UI\\war3skins.txt")?;
        let mut flow = crate::assetflow::AssetFlow::open(&[mpq])?;
        flow.install_skins_content(&skins);
        Ok(flow)
    })()
    .map_err(|e| {
        println!("AUDIO-RESOLVER patch=miss detail={e} (变体解析全 miss——enter_screen 失败回退原名语义内建)");
        e
    })
    .ok();
    if flow.is_some() {
        println!("AUDIO-RESOLVER patch=war3skins ok");
    }
    PatchResolver { flow }
}
