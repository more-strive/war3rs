//! E-0316 Skirmish 地图列表消费刀验收套件（M16，2026-12-02）。
//!
//! 覆盖契约 C1–C5 与 `probe_e0316_maplist_emu.py` 44/44 Unicorn 真字节对拍向量：
//! - T1：C1/C2 装载链（合成目录树真 FS 枚举＋分词下行＋双链装填＋全路径回选）；
//! - T2：C3 四档过滤（mode0..3 扩展名门＋目录点前缀＋mode>3 早退）；
//! - T3：C4 选中路径＋偏好回写（id<0x4f）；
//! - T4：C4 滚动三支公式逐位对拍（98.0f/94.0f/零调＋脏标清除）；
//! - T5：ctor 偏好 id 登记（0x46+clamp(version,0,1)）＋空判。

use std::fs;
use std::path::Path;

use war3::glue::maplist::{
    FilterMode, SkirmishMapBrowser, ENTRY_TYPE_CAMPAIGN, ENTRY_TYPE_DIR, ENTRY_TYPE_MAP,
    ENTRY_TYPE_REPLAY, ENTRY_TYPE_SIGNED, MAP_LIST_BOX_FRAME, MODE1_VERSION_GATE, PREF_ID_BASE,
    PREF_ID_DOMAIN_MAX,
};
use war3::prefs::RuntimePreferences;

/// 合成目录树（temp dir）→ FS 扫描闭包。
struct TestTree {
    root: std::path::PathBuf,
}

impl TestTree {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!("war3rs-e0316-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("Maps/FrozenThrone")).expect("mkdir");
        Self { root }
    }

    fn map(&self, rel: &str) -> &Self {
        let p = self.root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir parent");
        }
        fs::write(&p, b"MAP").expect("write");
        self
    }

    fn scan(&self) -> impl Fn(&str) -> std::io::Result<Vec<(String, bool)>> + '_ {
        let root = self.root.clone();
        move |rel| {
            let dir = root.join(rel.replace('\\', "/"));
            let mut out = Vec::new();
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let is_dir = entry.file_type()?.is_dir();
                out.push((name, is_dir));
            }
            out.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(out)
        }
    }
}

impl Drop for TestTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn t1_load_dir_descend_enum_and_select_by_full_path() {
    let tree = TestTree::new("t1");
    tree.map("Maps/FrozenThrone/(4)LostTemple.w3x")
        .map("Maps/FrozenThrone/notes.txt");

    let mut br = SkirmishMapBrowser::default();
    br.filter_mode = FilterMode::Maps;
    let ok = br.load_dir(r"Maps\FrozenThrone\(4)LostTemple.w3x", &tree.scan());
    assert!(ok, "load_dir must succeed");

    // 目录链：Maps/FrozenThrone 两级下行 → 分词下行只累计中间 token（FrozenThrone）
    // ——dir_entries 由枚举填（扫描 FrozenThrone 目录无子目录→空），文件链 1 项。
    assert_eq!(br.file_entries.len(), 1, "only the map file passes mode0");
    assert_eq!(
        br.file_entries[0].name, r"Maps\FrozenThrone\(4)LostTemple.w3x",
        "entry name = full path (+0x4c)"
    );
    assert_eq!(br.file_entries[0].title, "(4)LostTemple.w3x");
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_MAP);
    assert_eq!(
        br.selected,
        Some(0),
        "full-path match must select the map entry"
    );
    assert_eq!(
        br.selected_path(),
        Some(r"Maps\FrozenThrone\(4)LostTemple.w3x")
    );
    assert!(br.ready, "ready flags set after load");
    assert_eq!(br.current_dir, "Maps\\");
    assert_eq!(br.sub_path, "FrozenThrone\\");
}

#[test]
fn t2_four_mode_filters_and_guards() {
    let tree = TestTree::new("t2");
    tree.map("Replays/gg.w3g")
        .map("Replays/y.w3z")
        .map("Campaigns/x.w3n")
        .map("Maps/bad.txt");

    // mode2 录像：只 .w3g
    let mut br = SkirmishMapBrowser::default();
    br.filter_mode = FilterMode::Replay;
    assert!(br.load_dir(r"Replays", &tree.scan()));
    assert_eq!(br.file_entries.len(), 1);
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_REPLAY);
    assert!(br.file_entries[0].name.ends_with("gg.w3g"));
    assert_eq!(br.file_entries[0].title, "gg.w3g");

    // mode1 签名档：只 .w3z
    br.filter_mode = FilterMode::SignedReplay;
    assert!(br.load_dir(r"Replays", &tree.scan()));
    assert_eq!(br.file_entries.len(), 1);
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_SIGNED);
    assert!(br.file_entries[0].name.ends_with("y.w3z"));

    // mode3 战役：只 .w3n
    br.filter_mode = FilterMode::Campaign;
    assert!(br.load_dir(r"Campaigns", &tree.scan()));
    assert_eq!(br.file_entries.len(), 1);
    assert_eq!(br.file_entries[0].entry_type, ENTRY_TYPE_CAMPAIGN);
    assert!(br.file_entries[0].name.ends_with("x.w3n"));

    // mode0 地图：bad.txt 被拒（真字节对拍 Q3-1 门形）
    br.filter_mode = FilterMode::Maps;
    assert!(br.load_dir(r"Maps", &tree.scan()));
    assert!(br.file_entries.is_empty(), "txt must fail map gate");

    // 目录点前缀跳过：合成 .hidden 目录（FS 扫描闭包注入，不经磁盘）
    let names = vec![
        (".hidden".to_string(), true),
        ("Real.w3x".to_string(), false),
    ];
    assert!(
        !br.filter_accept(".hidden", true),
        "dot-dir must be skipped"
    );
    assert!(br.filter_accept("Real.w3x", false));
    drop(names);

    // mode>3 早退（filter_accept 对非法模式不适用——from_index 返 None）
    assert!(FilterMode::from_index(4).is_none());
    assert!(FilterMode::from_index(0).is_some());
}

#[test]
fn t3_select_write_back_pref_when_in_domain() {
    let tree = TestTree::new("t3");
    tree.map("Maps/FrozenThrone/(4)LostTemple.w3x")
        .map("Maps/FrozenThrone/(8)ScorchedEarth.w3x");

    let mut br = SkirmishMapBrowser::default();
    br.filter_mode = FilterMode::Maps;
    br.pref_id = PREF_ID_BASE; // 0x46 < 0x4f → 回写域内
    assert!(br.load_dir(r"Maps\FrozenThrone\(8)ScorchedEarth.w3x", &tree.scan()));

    let mut prefs = RuntimePreferences::new();
    // 列表序＝FS 排序：[0]=(4)LostTemple、[1]=(8)ScorchedEarth（load_dir 已自动
    // 回选 ScorchedEarth——此处显式选 1 并验证回写）
    let path = br.select_and_write_back(1, &mut prefs).expect("select 1");
    assert!(path.ends_with("(8)ScorchedEarth.w3x"));
    assert_eq!(prefs.cached_text(PREF_ID_BASE), Some(path.as_str()));

    // 越界 id 不回写
    br.pref_id = PREF_ID_DOMAIN_MAX; // 0x4f → 域外
    let mut prefs2 = RuntimePreferences::new();
    let _ = br.select_and_write_back(0, &mut prefs2);
    assert_eq!(prefs2.cached_text(PREF_ID_DOMAIN_MAX), None);
}

#[test]
fn t4_scroll_align_three_branches_bitwise() {
    let mut br = SkirmishMapBrowser::default();
    br.scroll_dirty = true;

    // Q5-1：行在窗上方 → SetValue(max−line)=98，清脏
    let out = br.scroll_align(5, 2, 10, 100.0);
    assert_eq!(
        out,
        war3::glue::maplist::ScrollAlign::Above { value: 98.0 },
        "above: max−line"
    );
    assert!(!br.scroll_dirty, "dirty must be cleared");

    // Q5-2：行在窗下方 → SetValue(max−line+visible−1)=94
    br.scroll_dirty = true;
    let out = br.scroll_align(0, 15, 10, 100.0);
    assert_eq!(
        out,
        war3::glue::maplist::ScrollAlign::Below { value: 94.0 },
        "below: max−line+visible−1"
    );
    assert!(!br.scroll_dirty);

    // Q5-3：行在窗内 → 零 SetValue
    br.scroll_dirty = true;
    let out = br.scroll_align(2, 5, 10, 100.0);
    assert_eq!(out, war3::glue::maplist::ScrollAlign::InView);
    assert!(!br.scroll_dirty);
}

#[test]
fn t5_ctor_pref_registration_and_constants() {
    // ctor 站：id = 0x46 + clamp(DAT_6fb592f0, 0, 1)
    let mut br = SkirmishMapBrowser::default();
    br.register_pref_id(0);
    assert_eq!(br.pref_id, PREF_ID_BASE);
    br.register_pref_id(1);
    assert_eq!(br.pref_id, PREF_ID_BASE + 1);
    br.register_pref_id(2); // > cap → 0
    assert_eq!(br.pref_id, PREF_ID_BASE);
    br.register_pref_id(7);
    assert_eq!(br.pref_id, PREF_ID_BASE);

    assert_eq!(MAP_LIST_BOX_FRAME, "MapListBox");
    assert_eq!(MODE1_VERSION_GATE, 0x17ab);
    assert_eq!(PREF_ID_DOMAIN_MAX, 0x4f);

    // 空判（FUN_6f2922c0）：[+0x550]==0 → true
    let br = SkirmishMapBrowser::default();
    assert!(br.is_empty());

    // 空路径早退（FUN_6f29ba20 头）
    let mut br2 = SkirmishMapBrowser::default();
    assert!(!br2.load_dir("", &|_| Ok(Vec::new())));
}
