//! MenuRuntime·偏好重读/音频类目同步/偏好落盘（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 偏好后端全量重载（读链单一源；后端不可用=结构化行不静默）。
    pub(in crate::menuflow) fn reload_prefs_from_store(&mut self) {
        let selector = crate::prefs::Selector::All;
        let outcome = match &mut self.prefs_store {
            #[cfg(feature = "win32")]
            MenuPrefsStore::Registry(store) => self
                .rt
                .prefs
                .load_from_registry(store, selector)
                .map(|_| "registry"),
            MenuPrefsStore::Memory(store) => self
                .rt
                .prefs
                .load_from_registry(store, selector)
                .map(|_| "memory"),
            MenuPrefsStore::Unavailable => {
                println!(
                    "PREF-RELOAD-SKIPPED reason=registry-backend-unavailable (结构化降级：控件态读内存缓存)"
                );
                return;
            }
        };
        match outcome {
            Ok(store) => println!("PREF-RELOADED store={store} selector=all why=options-reentry"),
            Err(e) => println!("PREF-RELOAD-ERROR detail={e:?}"),
        }
    }

    /// 按分派顺序消费 AudioApply（E-0127 × E-0279⑮⑯③）。
    pub(super) fn sync_audio_category(&mut self, since: usize) {
        for event in &self.rt.log[since..] {
            if let ActionEvent::PrefApplied {
                audio: Some(toggle),
                ..
            } = event
            {
                self.director.apply_audio_toggle(*toggle);
            }
        }
    }
    /// 偏好落盘（逐 id 保存；后端不可用=结构化行不静默）。
    pub(super) fn save_prefs(&mut self, ids: &[u32]) {
        for &id in ids {
            let selector = crate::prefs::Selector::One(id);
            let outcome = match &mut self.prefs_store {
                #[cfg(feature = "win32")]
                MenuPrefsStore::Registry(store) => self
                    .rt
                    .prefs
                    .save_to_registry(store, selector)
                    .map(|_| "registry"),
                MenuPrefsStore::Memory(store) => self
                    .rt
                    .prefs
                    .save_to_registry(store, selector)
                    .map(|_| "memory"),
                MenuPrefsStore::Unavailable => {
                    println!(
                        "PREF-SAVE-SKIPPED id={id} reason=registry-backend-off-win32-feature (结构化降级，不静默)"
                    );
                    continue;
                }
            };
            match outcome {
                Ok(store) => println!("PREF-SAVED id={id} store={store} (E-0036 save 面)"),
                Err(e) => println!("PREF-SAVE-ERROR id={id} detail={e:?}"),
            }
        }
    }

    /// 全量落盘（Options OK 尾广播 `FUN_6f025550(0x50)` 形，E-0337 增补 R141
    /// §⑤/契约 E2；`Selector::All`=写侧哨兵 0x50 全 79 项循环，E-0032）。
    pub(super) fn save_prefs_all(&mut self) {
        let outcome = match &mut self.prefs_store {
            #[cfg(feature = "win32")]
            MenuPrefsStore::Registry(store) => self
                .rt
                .prefs
                .save_to_registry(store, crate::prefs::Selector::All)
                .map(|_| "registry"),
            MenuPrefsStore::Memory(store) => self
                .rt
                .prefs
                .save_to_registry(store, crate::prefs::Selector::All)
                .map(|_| "memory"),
            MenuPrefsStore::Unavailable => {
                println!(
                    "PREF-SAVE-BROADCAST-SKIPPED reason=registry-backend-off-win32-feature (结构化降级，不静默)"
                );
                return;
            }
        };
        match outcome {
            Ok(store) => println!(
                "PREF-SAVE-BROADCAST store={store} selector=all (FUN_6f025550(0x50) 尾广播·E-0032 写侧哨兵 0x50)"
            ),
            Err(e) => println!("PREF-SAVE-BROADCAST-ERROR detail={e:?}"),
        }
    }
}
