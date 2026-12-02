//! Skirmish 地图列表运行态接线（E-0316 契约 C5 消费刀，2026-12-02 M17）。
//!
//! 职责：把 [`crate::glue::maplist::SkirmishMapBrowser`] 挂进 menuflow 运行期——
//! - 屏 5（Skirmish）入场懒装载：读偏好串（ctor 登记的 `0x46+clamp(version,0,1)`），
//!   空＝不装载（原版 `FUN_6f2a16f0` 空串早退形），非空＝`load_dir` 下行＋枚举＋回选；
//! - FS 扫描源可注入（生产＝安装根散文件树 `read_dir`；语料 Maps 树为空重打包、
//!   MPQ 内地图枚举沿留——测试注入合成闭包）；
//! - Play 链消费：`selected_map_path()` 供启动体装载请求行承载（闭 w37 R3
//!   「map=selection-not-modeled」沿留）。

use std::io;
use std::path::PathBuf;

use crate::glue::maplist::SkirmishMapBrowser;
use crate::prefs::RuntimePreferences;

/// FS 扫描闭包形（`rel` 为 `\` 分隔相对根；返回 `(name, is_dir)` 列表）。
pub type MapScanFn = dyn Fn(&str) -> io::Result<Vec<(String, bool)>>;

/// Skirmish 地图列表运行态（屏 5 独占；`MenuRuntime.map_list` 承载）。
pub struct SkirmishMapListState {
    pub browser: SkirmishMapBrowser,
    /// 懒装载旗（屏 5 首入场装载一次；`FUN_6f2a16f0` autoload 面）。
    pub loaded: bool,
    /// 安装根（FS 扫描基准；E-0218 gamedir 形）。
    pub gamedir: PathBuf,
    /// FS 扫描源（生产＝散文件树；测试可注入合成闭包）。
    pub scan: Box<MapScanFn>,
}

impl SkirmishMapListState {
    /// 装配形：ctor 登记偏好 id（version=1＝TFT，与 [`SPRITE_LAYER_VERSION`]/
    /// `AUDIO_VERSION` 同源调用方承载约定，E-0233②）＋生产 FS 扫描源。
    pub fn new(gamedir: impl Into<PathBuf>) -> Self {
        let gamedir = gamedir.into();
        let root = gamedir.clone();
        let mut browser = SkirmishMapBrowser::default();
        browser.register_pref_id(1);
        Self {
            browser,
            loaded: false,
            gamedir,
            scan: Box::new(move |rel: &str| {
                let dir = root.join(rel.replace('\\', "/"));
                let mut out = Vec::new();
                for entry in std::fs::read_dir(dir)? {
                    let entry = entry?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let is_dir = entry.file_type()?.is_dir();
                    out.push((name, is_dir));
                }
                out.sort_by(|a, b| a.0.cmp(&b.0));
                Ok(out)
            }),
        }
    }

    /// 注入扫描源（测试承载；不改偏好 id 与浏览器态）。
    pub fn set_scan(&mut self, scan: Box<MapScanFn>) {
        self.scan = scan;
    }

    /// 屏 5 入场懒装载（`FUN_6f2a16f0` autoload 面）：偏好串空＝结构化跳过
    /// （原版空串早退返 1 形）；非空＝`load_dir`（下行＋枚举＋回选）。
    /// 返回是否完成装载（含跳过＝false）。
    pub fn load_from_pref(&mut self, prefs: &mut RuntimePreferences) -> bool {
        let path = prefs.read_text(self.browser.pref_id).unwrap_or_default();
        if path.is_empty() {
            println!(
                "MAPLIST-SKIP reason=pref-empty id={:#x} (FUN_6f2a16f0 空串早退返 1 形——列表留空待导航，不猜缺省)",
                self.browser.pref_id
            );
            return false;
        }
        let ok = self.browser.load_dir(&path, &*self.scan);
        self.loaded = true;
        println!(
            "MAPLIST-LOAD path={path} ok={ok} dirs={} files={} selected={:?} (E-0316 C2 装载链：下行+枚举+回选)",
            self.browser.dir_entries.len(),
            self.browser.file_entries.len(),
            self.browser.selected
        );
        ok
    }

    /// 选中地图全路径（Play 链装载请求行承载源；`FUN_6f29be90` 面）。
    pub fn selected_map_path(&self) -> Option<&str> {
        self.browser.selected_path()
    }
}
