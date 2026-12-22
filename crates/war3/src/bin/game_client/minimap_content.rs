//! 小地图动态内容帧组装（MINIMAP-CONTENT-W 2026-12-22；零 REA job、零
//! War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 证据面见 [`war3::game_hud::minimap::content`] 模块头（组点 16 组色域/
//! 可见性门 `FUN_6f76d270`/视口覆盖框 Draw min/max 消费面/ping 环）。
//!
//! 本件职责＝把真实世界状态投影成内容计划并结构化记录：
//! - 单位点行＝`world_state().script_units`（E-0253 U-D3 单一数据源）＋
//!   英雄句柄集（E-0308 记录域）＋对象库 isbldg 缓存（R650 分类面）；
//! - 组色表＝语料 `ReplaceableTextures\TeamColor\TeamColor%02u.blp` 16 全
//!   谱中心像素解码（E-0264 面③ 语料钉值路径；`[+0x23c]` 引擎写方未证＝
//!   显式输入承载并如实标注）；
//! - 可见性＝`WorldEntryChain::minimap_fog_state_at`（E-0259 查询侧）；
//! - 覆盖框＝引擎域相机矩阵（视图=`look_at_d3d_z_up` CAM-W 承载面；投
//!   影=`perspective_e0295` E-0254 公式面原像——D3D z 域 m33=1 近路门）×
//!   `minimap::content::viewport_coverage`（`FUN_6f0d2370` 转录面）；
//! - ping＝`WorldEntryChain::minimap_ping_ring`（E-0259 事实⑥ 注册面）。
//!
//! **屏上像素发射＝结构化不发射**：世界↔小地图像素映射 `M(+0x750)`/
//! `M(+0x72c)` 重建链基矩阵证据缺席（R652 取证需求①③原样：`FUN_6f1a8330`
//! 体未转录、三 ctx 突变站未读、`+0x168..+0x174` 来源未证）——不造估算比
//! 例映射；汇总行 `matrix=absent` 如实。矩阵证据闭合后由本件注入映射即可
//! 落像素（内容数据面已就绪）。

use std::collections::BTreeMap;

use war3::game_hud::minimap::content::{
    build_plan, summary_line, ContentPlan, DotRow, GROUP_COUNT, TEAM_COLOR_TEX_PATH,
};
use war3::game_hud::HudRuntime;
use war3::world_state::WorldStateSnapshot;

/// 内容组装状态（bin 侧缓存；帧路径单持有）。
pub(super) struct ContentState {
    /// 组色表（语料 TeamColor 解码；装载失败/缺档=None＝结构化缺席）。
    group_colors: Option<[u32; GROUP_COUNT]>,
    /// isbldg 解析缓存（对象 id be 位型 i32 → 判定；None=数据面缺席）。
    building_cache: BTreeMap<i32, Option<bool>>,
    /// 上次汇总行（变化才打印）。
    last_line: Option<String>,
}

impl ContentState {
    pub(super) fn new() -> Self {
        Self {
            group_colors: None,
            building_cache: BTreeMap::new(),
            last_line: None,
        }
    }

    /// 组色表装载（懒：首帧一次；16 档全成才算装载，任一失败=整体缺席并
    /// 结构化记录——半表会画出错色，缺席比错值诚实）。
    pub(super) fn ensure_group_colors(&mut self, hud: &mut HudRuntime) {
        if self.group_colors.is_some() {
            return;
        }
        let mut table = [0u32; GROUP_COUNT];
        for (i, slot) in table.iter_mut().enumerate() {
            let path = TEAM_COLOR_TEX_PATH.replace("%02u", &format!("{i:02}"));
            let Ok(raw) = hud.read_texture_bytes(&path) else {
                println!(
                    "MINIMAP-COLORS outcome=absent index={i} reason=read-miss (MINIMAP-CONTENT-W)"
                );
                return;
            };
            let Ok(surface) = war3::assetflow::decode_blp_bytes(&raw, 0) else {
                println!("MINIMAP-COLORS outcome=absent index={i} reason=decode-fail (MINIMAP-CONTENT-W)");
                return;
            };
            // 中心像素（BGLM→BGRA；ARGB 打包＝[+0x23c] 同域）。
            let (w, h) = (surface.width as usize, surface.height as usize);
            if w == 0 || h == 0 {
                println!("MINIMAP-COLORS outcome=absent index={i} reason=empty-surface (MINIMAP-CONTENT-W)");
                return;
            }
            let bytes = surface.bytes();
            let px = ((h / 2) * w + w / 2) * 4;
            let b = bytes[px];
            let g = bytes[px + 1];
            let r = bytes[px + 2];
            let a = bytes[px + 3];
            *slot =
                (u32::from(a) << 24) | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b);
        }
        println!("MINIMAP-COLORS outcome=loaded count=16 source=TeamColor%02u.blp corpus (MINIMAP-CONTENT-W)");
        self.group_colors = Some(table);
    }

    /// isbldg 判定（对象库+Profile 表缓存；缺供给=None 如实）。
    fn building_of(
        &mut self,
        chain: &war3::world_entry::WorldEntryChain,
        obj_id: [u8; 4],
    ) -> Option<bool> {
        let key = i32::from_be_bytes(obj_id);
        if let Some(hit) = self.building_cache.get(&key) {
            return *hit;
        }
        let resolved = (|| -> Option<bool> {
            let db = chain.unit_obj_db()?;
            let txt = chain.txt_tables()?;
            war3::objinfo::resolve_unit_obj_fields(&obj_id, db, txt).and_then(|f| f.is_building)
        })();
        self.building_cache.insert(key, resolved);
        resolved
    }

    /// 帧组装：真实世界状态→内容计划→变化才打印汇总行。
    pub(super) fn frame(
        &mut self,
        chain: &mut war3::world_entry::WorldEntryChain,
        snapshot: &WorldStateSnapshot,
        viewport: [f32; 2],
        local_slot: i32,
    ) -> ContentPlan {
        let heroes = chain.script_hero_handles();
        let fog_enabled = chain
            .minimap_fog_state_at(0.0, 0.0, local_slot)
            .map(|(e, _)| e);
        let pings = chain.minimap_ping_ring();
        // 覆盖框＝结构化缺席（登记沿留）：`FUN_6f0d2370` 转录面（
        // `viewport_coverage`）就绪，但设备矩阵存储域/组合序（Draw 读设备 ctx
        // 基 A +0x13c /投影影子 +0xfc 的存储布局与 engine 组合序）＝未证证据
        // 面——产品相机矩阵（CAM-W 承载面）喂入实测角点爆量＝约定失配，非门
        // 设计输入。矩阵证据闭合后由本处注入约定正确的 ctx12/cam4 即落框
        // （与点位映射同一缺口族）。`coverage=None`＋汇总行如实。
        let coverage: Option<war3::game_hud::minimap::content::CoverageBox> = None;
        let _ = viewport; // 视口域暂只覆盖框消费（映射闭合后用）。
        let grid = chain.minimap_fog_grid();
        let rows: Vec<DotRow> = snapshot
            .script_units
            .units
            .iter()
            .map(|face| DotRow {
                obj_id: face.obj_id,
                owner: face.owner,
                team_color: face.team_color,
                x: face.x,
                y: face.y,
                hero: heroes.contains(&face.handle),
                building: self.building_of(chain, face.obj_id),
            })
            .collect();
        let plan = build_plan(
            &rows,
            self.group_colors.as_ref(),
            fog_enabled,
            grid,
            local_slot,
            &pings,
            coverage,
        );
        let line = summary_line(&plan);
        if self.last_line.as_deref() != Some(line.as_str()) {
            println!("{line}");
            self.last_line = Some(line);
        }
        plan
    }
}
