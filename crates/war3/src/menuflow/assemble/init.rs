//! menuflow 装配·构建期 Options/MainMenu 初值重走与偏好装载（E-0289/E-0337；2026-12-11 自 `assemble.rs` 外移）。

use super::*;

/// Options 槽55 构建尾初值装载（E-0289 事实⑤ 消费：FUN_6f295030 消费端
/// 形状经 [`crate::glue::evtrt::opttabs::apply_options_prefs_init`]）。
///
/// 读=FUN_6f023ed0（`rt.prefs.read_int`：未命中物化 atol 默认值——装载
/// 序首步单例确保+读前置统一原语，99 站口径）；复选翻转门输入=控件当前
/// 态（`ok_values` 缺省 0=FDF 缺省承载）。结果写回 `ok_values`（滑条 abs/
/// 复选 on/off/列表/文本/四联音量 id 0..3）——生产运行链 OK 写集与
/// Cancel 回滚读同一控件态源。翻转支音频旗（FUN_6f0ac320 仅翻转发）=
/// 结构化行承载：装配期音频后端尚未建（director 在后段装配）且触发域
/// 归屏内事件泵——沿留注记非静默。
pub(super) fn apply_options_init_at_build(rt: &mut crate::glue::evtrt::EventRuntime) {
    apply_options_init_tagged(rt, "OPTIONS-PREFS-INIT");
}

/// CMainMenu 槽55 初始化隐藏（[`crate::glue::evtrt::realmselect`]）：RealmSelect
/// 子面构造即隐藏（E-0166 汇编 `0x6f2be614/0x6f2be621`×E-0177 极性）。
///
/// 返回 `Err`＝帧缺席（原版此处无空指针门——装配面结构化拒绝不静默）。
pub(super) fn apply_main_menu_init_at_build(
    rt: &mut crate::glue::evtrt::EventRuntime,
) -> Result<(), crate::glue::evtrt::realmselect::RealmSelectError> {
    let changed = crate::glue::evtrt::realmselect::apply_slot55_init(&mut rt.mgr.arena)?;
    let subtree = crate::glue::evtrt::realmselect::subtree_size(&rt.mgr.arena)?;
    println!(
        "MM-REALM-SELECT-HIDDEN frame={} subtree={subtree} changed={changed} (E-0166 槽55 SetAlpha(0,0)＋槽52；E-0177 极性 vt+0xd0=隐；显示仅 case 0xe／隐藏 case 0xf＝E-0114)",
        crate::glue::evtrt::realmselect::REALM_SELECT_FRAME
    );
    Ok(())
}

/// 重进主菜单的初始化重走（同 [`reapply_options_init`] 口径——原版主菜单屏
/// 按需构造、槽55 每构造执行一次；单趟构建 ⇒ 切入 screen 2 时重走）。返回
/// 可见性是否变化（变化才需 refresh）。
pub(in crate::menuflow) fn reapply_main_menu_init(
    rt: &mut crate::glue::evtrt::EventRuntime,
) -> bool {
    match crate::glue::evtrt::realmselect::apply_slot55_init(&mut rt.mgr.arena) {
        Ok(changed) => changed,
        Err(e) => {
            println!("MM-REALM-SELECT-INIT-ERROR detail={e:?} (RealmSelect 帧缺席——结构化行)");
            false
        }
    }
}

/// 重进 Options 的初值重走（2026-11-19 设置交互窗；未决⑤ 对接口径——
/// 原版按需构造屏〔构建尾装载 E-0289⑤〕，本窗 16 屏单趟构建 ⇒ 切入
/// screen 3 时重走同一装载体，读源=落盘后端（由调用方先全量重载）。
///
/// 「重新进入读回」= 用户编辑值 → OK 落盘 → 重进屏控件态=落盘值。
pub(in crate::menuflow) fn reapply_options_init(
    rt: &mut crate::glue::evtrt::EventRuntime,
    why: &str,
) {
    apply_options_init_tagged(rt, &format!("OPTIONS-PREFS-REINIT why={why}"));
}

pub(super) fn apply_options_init_tagged(rt: &mut crate::glue::evtrt::EventRuntime, line: &str) {
    use crate::glue::evtrt::opttabs::{
        apply_options_prefs_init, PrefsInitEvent, OPTIONS_INIT_SEQUENCE, OPTIONS_INIT_VT10C_SLOTS,
    };
    // 读前置物化（FUN_6f023ed0 未命中 atol 默认值回存——读闭包 Fn 域，
    // 先读后查两段承载）。
    let mut reads = std::collections::BTreeMap::new();
    for id in OPTIONS_INIT_SEQUENCE
        .iter()
        .map(|&(id, _)| id)
        .chain(0..4u32)
        .chain(OPTIONS_INIT_VT10C_SLOTS.iter().map(|&(_, src)| src))
    {
        let v = rt.prefs.read_int(id);
        reads.insert(id, v);
    }
    let mut ok = std::mem::take(&mut rt.ok_values);
    let mut log = Vec::new();
    apply_options_prefs_init(
        &|id| reads.get(&id).copied().unwrap_or(0),
        &|id| ok.get(&id).copied().unwrap_or(0) != 0,
        &mut log,
    );
    let mut writes = Vec::new();
    let mut flips = 0usize;
    for ev in &log {
        match ev {
            PrefsInitEvent::SliderSet { id, value }
            | PrefsInitEvent::ListSelected { id, value }
            | PrefsInitEvent::TextFormatted { id, value } => {
                ok.insert(*id, *value);
                writes.push(format!("{id:#x}={value}"));
            }
            PrefsInitEvent::CheckboxFlipped { id, on, .. } => {
                ok.insert(*id, *on as i32);
                flips += 1;
                writes.push(format!("{id:#x}={}", *on as i32));
            }
            PrefsInitEvent::QuadVolumeSet { values } => {
                for (k, &v) in values.iter().enumerate() {
                    ok.insert(k as u32, v);
                    writes.push(format!("{k:#x}={v}"));
                }
            }
            _ => {}
        }
    }
    rt.ok_values = ok;
    println!(
        "{line} events={} writes={} flips={} seq={} vt10c={} values=[{}] (E-0289 FUN_6f295030 槽55 构建尾；audio-flags-on-flips=装配期未接线沿留)",
        log.len(),
        writes.len(),
        flips,
        crate::glue::evtrt::opttabs::OPTIONS_INIT_SEQUENCE.len(),
        crate::glue::evtrt::opttabs::OPTIONS_INIT_VT10C_SLOTS.len(),
        writes.join(","),
    );
}

/// 偏好装载（E-0005/32/36 读链；Selector::All=FUN_6f024bf0 全量装载形）。
pub(super) fn load_prefs(
    rt: &mut crate::glue::evtrt::EventRuntime,
    kind: PrefsStoreKind,
) -> MenuPrefsStore {
    match kind {
        PrefsStoreKind::Registry => {
            #[cfg(feature = "win32")]
            {
                let mut store = crate::prefs::win32_registry::Win32Registry::new();
                match rt
                    .prefs
                    .load_from_registry(&mut store, crate::prefs::Selector::All)
                {
                    Ok(()) => println!(
                        "PREF-LOADED store=registry selector=all (E-0005/32/36 读链：HKCU→HKLM 回落)"
                    ),
                    Err(e) => println!("PREF-LOAD-ERROR store=registry detail={e:?}"),
                }
                MenuPrefsStore::Registry(store)
            }
            #[cfg(not(feature = "win32"))]
            {
                println!(
                    "PREF-LOAD-SKIPPED store=registry reason=win32-feature-off (结构化降级：读经默认值承载)"
                );
                MenuPrefsStore::Unavailable
            }
        }
        PrefsStoreKind::Memory => {
            let mut store = super::super::MemoryRegistryStore::default();
            match rt
                .prefs
                .load_from_registry(&mut store, crate::prefs::Selector::All)
            {
                Ok(()) => println!("PREF-LOADED store=memory selector=all (测试承载)"),
                Err(e) => println!("PREF-LOAD-ERROR store=memory detail={e:?}"),
            }
            MenuPrefsStore::Memory(store)
        }
    }
}
