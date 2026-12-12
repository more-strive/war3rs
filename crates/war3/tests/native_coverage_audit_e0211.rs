//! E-0211 native 注册表全表 × 现行 native 桥支持面台账（全局审计面）。
//!
//! 名册=`war3::jass::NATIVE_TABLE` 全 1291 唯一名（E-0211 刀14：原版注册器
//! 机械扫描转录，`tests/jass_e0211.rs` 对 Game.dll .text 逐名逐值对合）；
//! 脚本可用面=真档 `Scripts\common.j`（E-0130 生效档 War3Patch.mpq，166690B，
//! sha256 见 `dialog_jass_corpus_e0197` 钉值）的 `native` 声明全集。
//!
//! 分类口径与 `melee_closure_audit_e0269.rs` 同：`TickExecCore::try_call(名,
//! 空参)` 桥级探针，五类：
//! - **ArmedOk**＝空参返回 Ok（臂有产出）；
//! - **ArmedReject**＝具名臂在档、空参被臂内 null 门/域门结构化拒（拒因
//!   `what` 另出直方图，供判读是否实为未取证面）；
//! - **TableUnsupported**＝catch-all 兜底（`BodyNotTranscribed`/`AiStubFn`
//!   ——表内在档、实现体未转录=取证缺口台账主体）；
//! - **NotInTable**＝表内名落「不在注册表」（查询面缺陷）；
//! - **Panic**＝臂对空参发散（如实登记，不并入任何一类）。
//!
//! 「有臂」只说明桥上存在具名分支，不代表该 native 的行为已与原版闭合。
//! 族＝[`family`] 的机械分组（按 JASS 命名约定的名序规则，先中先得；**仅
//! 用于分组统计，不是原版分类**）。本测为审计面：只锁「各类之和=表长」
//! 「表内名不落 NotInTable」与「common.j 声明全在表」，不锁具体支持数
//! （随消费刀推进单调上升，锁数=频繁假红）。`cargo test -- --nocapture`
//! 可读台账；另设环境变量 `NATIVE_AUDIT_NAMES` 时附各族未转录名单。
//!
//! **例外（族级锁数）**：「任务/排行榜/多面板」族 75/75 有臂——E-0311 首批可落码契约 Q1-Q6 消费
//! （2026-12-02 Q2-W 写码窗，依据 docs/evidence/e0311.md）后，以
//! quest_leaderboard_multiboard_family_armed_75 锁该族有臂数（行为验收=battle_quest_board_e0311）；
//! 「游戏缓存/同步存储/哈希表」45/45 与「存档句柄序列化（Save/Load*Handle）」77/77——E-0319 首批契约
//! H1–H6 消费（2026-12-02 G2-W 写码窗，依据 docs/evidence/e0319.md）后，以
//! cache_hashtable_family_armed_45_77 锁两族清零（行为验收=battle_cache_hashtable_e0319）。

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::OnceLock;

use war3::jass::NATIVE_TABLE;
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::TickExecCore;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// E-0130 登记的 common.j 生效档字节数（War3Patch.mpq `Scripts\common.j`）。
const COMMON_J_SIZE: usize = 166_690;

/// 桥级分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Class {
    ArmedOk,
    ArmedReject,
    TableUnsupported,
    NotInTable,
    Panic,
}

/// 命名族（机械分组；先中先得）。
fn family(name: &str, ai_only: bool) -> &'static str {
    let has = |k: &str| name.contains(k);
    let save_load = name.starts_with("Save") || name.starts_with("Load");
    if ai_only {
        "AI 专属（仅 AI 块注册）"
    } else if has("AI") {
        "AI 入口/难度"
    } else if save_load && name.ends_with("Handle") {
        "存档句柄序列化（Save/Load*Handle）"
    } else if has("Stored")
        || name.starts_with("Store")
        || name.starts_with("HaveStored")
        || name.starts_with("GetStored")
        || name.starts_with("Flush")
        || name.starts_with("RemoveSaved")
        || has("GameCache")
        || has("Hashtable")
        || (save_load
            && (name.ends_with("Boolean")
                || name.ends_with("Integer")
                || name.ends_with("Real")
                || name.ends_with("Str")))
    {
        "游戏缓存/同步存储/哈希表"
    } else if has("Quest") || has("Leaderboard") || has("Multiboard") {
        "任务/排行榜/多面板"
    } else if has("Hero") {
        "英雄"
    } else if has("Ability") || has("Spell") || has("Skill") {
        "技能/能力"
    } else if has("Item") {
        "物品"
    } else if has("Tech") || has("Upgrad") {
        "科技升级"
    } else if has("TimeOfDay") || has("DayNight") || has("SkyModel") {
        "昼夜/天空"
    } else if has("Weather") || has("Lightning") || has("Effect") {
        "天气/闪电/特效"
    } else if has("Fog") || has("Visib") {
        "战争迷雾/可见性"
    } else if has("Destructable") || has("Trackable") || has("Doodad") {
        "可破坏物/可跟踪物/装饰物"
    } else if has("Sound") || has("Music") || has("Speech") {
        "声音/音乐"
    } else if has("Dialog") || has("Text") || has("Message") {
        "对话/文本"
    } else if has("Image") {
        "图像"
    } else if has("Camera") {
        "镜头"
    } else if has("Timer") || has("Time") {
        "计时器/时间"
    } else if has("Trigger")
        || has("Event")
        || has("Condition")
        || has("BoolExpr")
        || name == "Filter"
    {
        "触发器/条件/事件"
    } else if has("Order") {
        "命令/订单"
    } else if has("Select") {
        "选择"
    } else if has("Widget") || has("Life") || has("Mana") {
        "生命值/法力/血条"
    } else if has("Terrain") || has("Pathable") || has("Water") {
        "地形/可通行/水面"
    } else if has("Unit") {
        "单位"
    } else if has("Player") {
        "玩家"
    } else if has("Group") || has("Location") || has("Rect") || has("Region") {
        "组/点/矩形/区域"
    } else if has("Game")
        || has("Sync")
        || has("Save")
        || has("Load")
        || has("Pause")
        || has("Restart")
    {
        "对局流程/存读档"
    } else if has("MapFlag") || has("Cheat") || has("Preload") || name.starts_with("Debug") {
        "地图标志/作弊/预载"
    } else if has("Quest") || has("Leaderboard") || has("Multiboard") {
        "任务/排行榜/多面板"
    } else {
        "其他（基础类型/句柄/杂项）"
    }
}

/// 单名桥级探针（panic 截获；发散后宿主整体换新）。第二项=拒因（仅结构化拒时有）。
fn probe(core: &mut TickExecCore, name: &str) -> (Class, Option<&'static str>) {
    match catch_unwind(AssertUnwindSafe(|| {
        core.try_call(name, &[]).map_err(|e| e.what)
    })) {
        Err(_) => {
            *core = TickExecCore::new();
            (Class::Panic, None)
        }
        Ok(Ok(_)) => (Class::ArmedOk, None),
        Ok(Err(what)) => {
            let class = if what.contains("不在注册表") {
                Class::NotInTable
            } else if what.contains("实现体未取证") || what.contains("仅 AI 块注册") {
                Class::TableUnsupported
            } else {
                Class::ArmedReject
            };
            (class, Some(what))
        }
    }
}

/// 全表单遍分类：名→(族, 类, 拒因)。进程内只算一次（[`OnceLock`]）——panic
/// 钩子的静默窗只在一个线程里切换与恢复，不与并行测试竞速。
fn classified() -> &'static BTreeMap<&'static str, (&'static str, Class, Option<&'static str>)> {
    static ALL: OnceLock<BTreeMap<&'static str, (&'static str, Class, Option<&'static str>)>> =
        OnceLock::new();
    ALL.get_or_init(|| {
        let mut core = TickExecCore::new();
        let mut out = BTreeMap::new();
        let prev_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for entry in NATIVE_TABLE.iter() {
            let (class, what) = probe(&mut core, entry.name);
            out.insert(entry.name, (family(entry.name, entry.ai_only), class, what));
        }
        std::panic::set_hook(prev_hook);
        out
    })
}

/// 打印一组名的族台账；返回各类合计。
fn print_ledger(
    title: &str,
    rows: &[(&'static str, &'static str, Class, Option<&'static str>)],
) -> BTreeMap<Class, usize> {
    let mut by_family: BTreeMap<&'static str, BTreeMap<Class, usize>> = BTreeMap::new();
    let mut total: BTreeMap<Class, usize> = BTreeMap::new();
    let mut hist: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut panics = Vec::new();
    for (name, fam, class, what) in rows {
        *by_family.entry(fam).or_default().entry(*class).or_insert(0) += 1;
        *total.entry(*class).or_insert(0) += 1;
        if *class == Class::ArmedReject {
            if let Some(w) = what {
                *hist.entry(w).or_insert(0) += 1;
            }
        }
        if *class == Class::Panic {
            panics.push(*name);
        }
    }
    println!("== {title}：{} 名 ==", rows.len());
    println!(
        "ArmedOk={} ArmedReject={} TableUnsupported={} NotInTable={} Panic={}",
        total.get(&Class::ArmedOk).copied().unwrap_or(0),
        total.get(&Class::ArmedReject).copied().unwrap_or(0),
        total.get(&Class::TableUnsupported).copied().unwrap_or(0),
        total.get(&Class::NotInTable).copied().unwrap_or(0),
        total.get(&Class::Panic).copied().unwrap_or(0),
    );
    println!("-- 族 | 总数 | 有臂(ArmedOk+ArmedReject) | TableUnsupported --");
    for (fam, counts) in &by_family {
        let n = counts.values().sum::<usize>();
        let armed = counts.get(&Class::ArmedOk).copied().unwrap_or(0)
            + counts.get(&Class::ArmedReject).copied().unwrap_or(0);
        let uns = counts.get(&Class::TableUnsupported).copied().unwrap_or(0);
        println!("{fam} | {n} | {armed} | {uns}");
    }
    // 环境变量 NATIVE_AUDIT_NAMES 非空时附各族未转录名单（取证窗领面用）。
    if std::env::var_os("NATIVE_AUDIT_NAMES").is_some() {
        let mut names: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
        for (name, fam, class, _) in rows {
            if *class == Class::TableUnsupported {
                names.entry(fam).or_default().push(name);
            }
        }
        println!("-- 各族 TableUnsupported 名单 --");
        for (fam, ns) in &names {
            println!("[{fam}] {} 名：{}", ns.len(), ns.join(" "));
        }
    }
    if !hist.is_empty() {
        println!("-- ArmedReject 拒因直方图 --");
        for (what, n) in &hist {
            println!("  {n:4}  {what}");
        }
    }
    if !panics.is_empty() {
        println!("-- Panic（空参发散）--");
        println!("  {}", panics.join(" "));
    }
    total
}

/// 真档 common.j 的 `native`/`constant native` 声明名全集（按链序探查，首个命中档生效）。
fn common_j_native_declarations() -> Vec<String> {
    let crypt = CryptTable::new();
    for label in ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"] {
        let p = Path::new(CORPUS).join(label);
        if !p.is_file() {
            continue;
        }
        let Ok(mut arch) = Archive::open(&p) else {
            continue;
        };
        let Ok(data) = arch.read_file(&crypt, b"Scripts\\common.j") else {
            continue;
        };
        let mut names = Vec::new();
        for raw in String::from_utf8_lossy(&data).lines() {
            let line = raw.split("//").next().unwrap_or("").trim();
            let line = line.strip_prefix("constant ").unwrap_or(line).trim();
            if let Some(name) = line
                .strip_prefix("native ")
                .and_then(|r| r.split_whitespace().next())
            {
                names.push(name.to_string());
            }
        }
        println!(
            "common.j 生效档={label} 字节={}（E-0130 登记 {COMMON_J_SIZE}）声明 native={}",
            data.len(),
            names.len()
        );
        assert_eq!(
            data.len(),
            COMMON_J_SIZE,
            "common.j 字节数偏离 E-0130 登记（语料漂移）"
        );
        return names;
    }
    panic!("四档均无 Scripts\\common.j（语料缺失=红，不静默）");
}

#[test]
fn native_registry_support_ledger() {
    let all = classified();
    let rows: Vec<_> = all.iter().map(|(n, (f, c, w))| (*n, *f, *c, *w)).collect();
    let total = print_ledger("E-0211 native 注册表全表 × 桥支持面台账", &rows);
    assert_eq!(
        total.get(&Class::NotInTable).copied().unwrap_or(0),
        0,
        "注册表名落 NotInTable（查询面缺陷）"
    );
    let sum: usize = total.values().sum();
    assert_eq!(sum, NATIVE_TABLE.len(), "分类之和须等于表长");
}

#[test]
fn common_j_declarations_all_registered_and_ledger() {
    let declared = common_j_native_declarations();
    let declared_set: BTreeSet<&str> = declared.iter().map(String::as_str).collect();
    let table: BTreeSet<&str> = NATIVE_TABLE.iter().map(|e| e.name).collect();
    let missing: Vec<&str> = declared_set
        .iter()
        .copied()
        .filter(|n| !table.contains(n))
        .collect();
    assert!(
        missing.is_empty(),
        "common.j 声明而 NATIVE_TABLE 缺名（注册面缺陷）：{missing:?}"
    );
    assert_eq!(declared.len(), declared_set.len(), "common.j 声明重名");

    let all = classified();
    let rows: Vec<_> = all
        .iter()
        .filter(|(n, _)| declared_set.contains(**n))
        .map(|(n, (f, c, w))| (*n, *f, *c, *w))
        .collect();
    print_ledger("common.j 声明面 × 桥支持面台账（脚本可用面）", &rows);
}

/// 「任务/排行榜/多面板」族 75/75 有臂（E-0311 首批可落码契约 Q1–Q6 消费，2026-12-02 Q2-W
/// 写码窗；依据=`docs/evidence/e0311.md`＋`evidence/summaries/e0311-quest-board-static.txt`
/// §7 归档表）：75 名（Quest 21＋Leaderboard 27〔含 `PlayerGetLeaderboard`/
/// `PlayerSetLeaderboard`〕＋Multiboard 27）全部接入
/// `script_runtime::quest_board_natives`，空参探针经统一 null 句柄门返回 Ok——本族零
/// `TableUnsupported`。本测锁的是该族的**有臂数**（名集与空参分类），不锁行为闭合（行为
/// 验收=`battle_quest_board_e0311`）。
#[test]
fn quest_leaderboard_multiboard_family_armed_75() {
    let all = classified();
    let fam = "任务/排行榜/多面板";
    let rows: Vec<_> = all.values().filter(|(f, _, _)| *f == fam).collect();
    assert_eq!(rows.len(), 75, "族名数（E-0311 §7：75）");
    let armed = rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::ArmedOk | Class::ArmedReject))
        .count();
    let unsupported = rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::TableUnsupported))
        .count();
    assert_eq!(
        (armed, unsupported),
        (75, 0),
        "E-0311：任务/排行榜/多面板族 75/75 有臂、零 TableUnsupported"
    );
}

/// 「技能/能力」族有臂计数锁（E-0310 S1–S6 17 名 + E-0313 E3 8 名 `AddSpellEffect*`/
/// `GetAbilityEffect*`，2026-12-02 E2-W 更新；2026-12-03 D2-W 补 E-0324 2 名 `GetAbilitySound*`；
/// 2026-12-03 SPELL-CLOSURE-W R78 补 E-0310 增补二/三/四 S7–S16 余 5 名；
/// 依据=`docs/evidence/e0310.md`＋`e0313.md`＋`e0324.md`）：32 名全部有臂。
/// 行为验收=`battle_spell_e0310`＋`battle_spell_closure_e0310`＋`battle_fx_env_e0313`
/// ＋`battle_doodad_audio_e0324`。
#[test]
fn spell_ability_family_armed_32() {
    let all = classified();
    let fam = "技能/能力";
    let rows: Vec<_> = all.values().filter(|(f, _, _)| *f == fam).collect();
    assert_eq!(rows.len(), 32, "族名数（E-0211）");
    let armed = rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::ArmedOk | Class::ArmedReject))
        .count();
    let unsupported = rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::TableUnsupported))
        .count();
    assert_eq!(
        (armed, unsupported),
        (32, 0),
        "E-0310(17+5)+E-0313(8)+E-0324(2)：技能/能力族 32/32 有臂"
    );
}

/// 「命令/订单」族有臂计数锁（E-0310 S6 消费；2026-12-03 SPELL-CLOSURE-W R78 补 S14 六名
/// `GetOrder*` 双键门）：38 名全部有臂。`IssueBuild·Neutral·Instant*`/`Group*Order`
/// 走 U-S3 具名显式拒（计入有臂：桥上有具名分支，不表行为闭合）。
/// 行为验收=`battle_spell_e0310`＋`battle_spell_closure_e0310`。
#[test]
fn order_family_armed_38() {
    let all = classified();
    let fam = "命令/订单";
    let rows: Vec<_> = all.values().filter(|(f, _, _)| *f == fam).collect();
    assert_eq!(rows.len(), 38, "族名数（E-0211）");
    let armed = rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::ArmedOk | Class::ArmedReject))
        .count();
    let unsupported = rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::TableUnsupported))
        .count();
    assert_eq!(
        (armed, unsupported),
        (38, 0),
        "E-0310 S6+S14：订单族 38/38 有臂（含 U-S3 具名拒）"
    );
}

/// 地形/可通行/形变＋Widget 16 名有臂锁（E-0314 首批契约 T1–T5 消费，2026-12-02 T2-W；
/// 依据=`docs/evidence/e0314.md`＋`evidence/summaries/e0314-terrain-widget-{static,emu}.txt`）：
/// 16 名全部接入 `script_runtime::terrain_widget_natives`，空参探针返回 `ArmedOk`。
///
/// **R94（E-0314 增补一 T6 消费，REMAIN7-W 窗）**：`SetWaterBaseColor`/
/// `SetWaterDeforms` 落桥后 `地形/可通行/水面` 族 **14/14 有臂**（原 12/14）。
/// 行为验收=`battle_terrain_widget_e0314`。
#[test]
fn terrain_widget_family_armed_16() {
    const E0314_NAMES: [&str; 16] = [
        "GetTerrainType",
        "GetTerrainVariance",
        "GetTerrainCliffLevel",
        "SetTerrainType",
        "IsTerrainPathable",
        "SetTerrainPathable",
        "TerrainDeformCrater",
        "TerrainDeformRandom",
        "TerrainDeformRipple",
        "TerrainDeformWave",
        "TerrainDeformStop",
        "TerrainDeformStopAll",
        "GetWidgetLife",
        "SetWidgetLife",
        "GetWidgetX",
        "GetWidgetY",
    ];
    let all = classified();
    for name in E0314_NAMES {
        let (_, cls, why) = all.get(name).unwrap_or_else(|| panic!("{name} 应在台账"));
        assert!(
            matches!(cls, Class::ArmedOk),
            "E-0314 {name} 应为 ArmedOk，实际 {cls:?} ({why:?})"
        );
    }
    let terrain_rows: Vec<_> = all
        .values()
        .filter(|(f, _, _)| *f == "地形/可通行/水面")
        .collect();
    assert_eq!(terrain_rows.len(), 14);
    let armed = terrain_rows
        .iter()
        .filter(|(_, c, _)| matches!(c, Class::ArmedOk | Class::ArmedReject))
        .count();
    assert_eq!(
        armed, 14,
        "地形/可通行/水面 族 14/14 有臂（T6 水面两名已落桥）"
    );
}

/// 昼夜/天空・天气/闪电/特效・图像/贴花/漂浮文字 61 名有臂锁（E-0313 首批契约 E1–E6 消费，
/// 2026-12-02 E2-W；依据=`docs/evidence/e0313.md`＋`evidence/summaries/e0313-fx-env-{static,emu}.txt`）：
/// 61 名主目标全部 `ArmedOk`（`SetDayNightModels` 与 `ConvertEffectType` 沿既有臂，其余 59 名走
/// `script_runtime::fx_env_natives`；10 名 `Save/Load*Handle` 归 E-0319 不越界）。
/// 族级锁：`昼夜/天空` 5/5、`天气/闪电/特效` 18/18、`图像` 10/10（均 100% 清零）、
/// `对话/文本` 26/40（`SetTextTagVisibility` 按首命中归 `战争迷雾/可见性` 5/29）。
/// 行为验收=`battle_fx_env_e0313`。
#[test]
fn fx_env_family_armed_61() {
    const E0313_NAMES: [&str; 61] = [
        "GetTimeOfDayScale",
        "SetTimeOfDayScale",
        "SuspendTimeOfDay",
        "SetDayNightModels",
        "SetSkyModel",
        "AddSpecialEffect",
        "AddSpecialEffectLoc",
        "AddSpecialEffectTarget",
        "AddSpellEffect",
        "AddSpellEffectById",
        "AddSpellEffectByIdLoc",
        "AddSpellEffectLoc",
        "AddSpellEffectTarget",
        "AddSpellEffectTargetById",
        "DestroyEffect",
        "ConvertEffectType",
        "GetAbilityEffect",
        "GetAbilityEffectById",
        "AddLightning",
        "AddLightningEx",
        "DestroyLightning",
        "MoveLightning",
        "MoveLightningEx",
        "GetLightningColorA",
        "GetLightningColorR",
        "GetLightningColorG",
        "GetLightningColorB",
        "SetLightningColor",
        "AddWeatherEffect",
        "EnableWeatherEffect",
        "RemoveWeatherEffect",
        "CreateImage",
        "DestroyImage",
        "ShowImage",
        "SetImageConstantHeight",
        "SetImagePosition",
        "SetImageColor",
        "SetImageRender",
        "SetImageRenderAlways",
        "SetImageAboveWater",
        "SetImageType",
        "CreateUbersplat",
        "DestroyUbersplat",
        "ResetUbersplat",
        "FinishUbersplat",
        "ShowUbersplat",
        "SetUbersplatRender",
        "SetUbersplatRenderAlways",
        "CreateTextTag",
        "DestroyTextTag",
        "SetTextTagText",
        "SetTextTagPos",
        "SetTextTagPosUnit",
        "SetTextTagColor",
        "SetTextTagVelocity",
        "SetTextTagVisibility",
        "SetTextTagSuspended",
        "SetTextTagPermanent",
        "SetTextTagAge",
        "SetTextTagLifespan",
        "SetTextTagFadepoint",
    ];
    let all = classified();
    for name in E0313_NAMES {
        let (_, cls, why) = all.get(name).unwrap_or_else(|| panic!("{name} 应在台账"));
        assert!(
            matches!(cls, Class::ArmedOk),
            "E-0313 {name} 应为 ArmedOk，实际 {cls:?} ({why:?})"
        );
    }
    let count_fam = |fam: &str| -> (usize, usize) {
        let rows: Vec<_> = all.values().filter(|(f, _, _)| *f == fam).collect();
        let armed = rows
            .iter()
            .filter(|(_, c, _)| matches!(c, Class::ArmedOk | Class::ArmedReject))
            .count();
        (rows.len(), armed)
    };
    assert_eq!(count_fam("昼夜/天空"), (5, 5), "昼夜/天空 5/5 全清零");
    assert_eq!(
        count_fam("天气/闪电/特效"),
        (18, 18),
        "天气/闪电/特效 18/18 全清零"
    );
    assert_eq!(count_fam("图像"), (10, 10), "图像 10/10 全清零");
    // E-0328 M2-W（2026-12-03）消费「对话/文本」余 14 名（含 DialogSetAsync 非 common.j）
    // 后该族 40/40 全清零。
    assert_eq!(
        count_fam("对话/文本"),
        (40, 40),
        "对话/文本 40/40 全清零（E-0313 TextTag 12 名 + E-0328 余 14 名）"
    );
    assert_eq!(
        count_fam("战争迷雾/可见性"),
        (29, 29),
        "战争迷雾/可见性 29/29 全清零（原 E-0313 SetTextTagVisibility + E-0323 24 名）"
    );
}

/// E-0319 游戏缓存/同步存储/哈希表（45）＋存档句柄序列化（77）全量入桥族级锁
/// （2026-12-02 G2-W 写码窗；契约 H1–H6，行为验收=`battle_cache_hashtable_e0319`）。
///
/// **R148（E-0319 增补 JGAP-EV Q8 §Q8 存读档交界消费，2026-12-07 Q8B 窗）**：
/// `SaveGameCache` 空参从 ArmedReject 改 ArmedOk——解析 null→静默 `false`（E-0319
/// 增补 JGAP-EV Q8 全体；未决⑤定性勘正＝`FUN_6f1da950` 是磁盘 I/O 族共享门非存/
/// 读档体）；`ReloadGameCachesFromDisk` 空参保持 ArmedReject（缺省会话＝单机非录像，
/// 共享门过→重载核 `FUN_6f21a330(1)` 深体沿留拒）。120→121 ArmedOk＋1 拒。
#[test]
fn cache_hashtable_family_armed_45_77() {
    let all = classified();
    let count_fam = |fam: &str| -> (usize, usize) {
        let rows: Vec<_> = all.values().filter(|(f, _, _)| *f == fam).collect();
        let armed = rows
            .iter()
            .filter(|(_, c, _)| matches!(c, Class::ArmedOk | Class::ArmedReject))
            .count();
        (rows.len(), armed)
    };
    assert_eq!(
        count_fam("游戏缓存/同步存储/哈希表"),
        (45, 45),
        "游戏缓存/同步存储/哈希表 45/45 全清零"
    );
    assert_eq!(
        count_fam("存档句柄序列化（Save/Load*Handle）"),
        (77, 77),
        "存档句柄序列化 77/77 全清零"
    );

    // 45 + 77 中仅存档交界 Reload 1 名为具名结构化拒（重载核深体沿留），其余 121 名空参 ArmedOk。
    let mut ok_count = 0usize;
    let mut boundary_rejects = BTreeSet::new();
    for (name, (fam, cls, why)) in all {
        if *fam == "游戏缓存/同步存储/哈希表" || *fam == "存档句柄序列化（Save/Load*Handle）"
        {
            match cls {
                Class::ArmedOk => ok_count += 1,
                Class::ArmedReject => {
                    boundary_rejects.insert(*name);
                }
                other => panic!("E-0319 {name} 应为有臂，实际 {other:?} ({why:?})"),
            }
        }
    }
    assert_eq!(
        ok_count, 121,
        "122 名中 121 名 ArmedOk + 1 名存档交界 ArmedReject（R148 Q8B 翻面）"
    );
    assert_eq!(
        boundary_rejects,
        BTreeSet::from(["ReloadGameCachesFromDisk"]),
        "SaveGameCache 解析 null→false 已翻 ArmedOk（R148 Q8B）"
    );

    // HaveSaved* 5 名落「对局流程/存读档」族（E-0319 K-6 审计口径漏纳；按 H3 契约文字单列入桥）。
    for name in [
        "HaveSavedBoolean",
        "HaveSavedHandle",
        "HaveSavedInteger",
        "HaveSavedReal",
        "HaveSavedString",
    ] {
        let (fam, cls, why) = all.get(name).unwrap_or_else(|| panic!("{name} 应在台账"));
        assert_eq!(*fam, "对局流程/存读档");
        assert!(
            matches!(cls, Class::ArmedOk),
            "HaveSaved {name} 应为 ArmedOk，实际 {cls:?} ({why:?})"
        );
    }
}

/// E-0318 单位状态与属性 native 族 163/163 清零锁
/// （2026-12-02 U2-W 写码窗；契约 U1–U8，行为验收=`battle_unit_attrs_e0318`）。
#[test]
fn unit_attrs_e0318_family_armed_163_of_163() {
    let all = classified();
    let mut total = 0usize;
    let mut ok_count = 0usize;
    let mut rejects = BTreeSet::new();
    for (name, (fam, cls, why)) in all {
        if *fam == "单位" {
            total += 1;
            match cls {
                Class::ArmedOk => ok_count += 1,
                Class::ArmedReject => {
                    rejects.insert(*name);
                }
                other => panic!("E-0318 单位族 {name} 应为有臂，实际 {other:?} ({why:?})"),
            }
        }
    }
    assert_eq!(total, 163, "单位族总数应为 163");
    assert_eq!(
        ok_count, 162,
        "单位族 163 名中 162 名空参 ArmedOk + 1 名具名 ArmedReject\
         （SetUnitOwner 真臂落码 R138：ArmedReject→ArmedOk）"
    );
    assert_eq!(rejects, BTreeSet::from(["IsUnitIdType"]));
}

/// E-0323 镜头（46/46）与战争迷雾/可见性（29/29）两族全量清零锁
/// （2026-12-03 C2-W 写码窗，battle R66；契约 C1–C5，行为验收=`battle_camera_fog_e0323`）。
#[test]
fn camera_fog_e0323_families_armed_46_and_29() {
    let all = classified();
    for (fam, expected_total) in [("镜头", 46_usize), ("战争迷雾/可见性", 29_usize)] {
        let mut total = 0usize;
        let mut ok_count = 0usize;
        for (name, (f, cls, why)) in all {
            if *f == fam {
                total += 1;
                assert!(
                    matches!(cls, Class::ArmedOk),
                    "E-0323 {fam} 族 {name} 应为 ArmedOk，实际 {cls:?} ({why:?})"
                );
                ok_count += 1;
            }
        }
        assert_eq!(
            (total, ok_count),
            (expected_total, expected_total),
            "E-0323 {fam} 族应为 {expected_total}/{expected_total} 全清零"
        );
    }
    for spec in war3::world_runtime::camera_fog::CAMERA_FOG_NATIVES {
        let (_, cls, why) = all
            .get(spec.name)
            .unwrap_or_else(|| panic!("E-0323 {} 应在台账中", spec.name));
        assert!(
            matches!(cls, Class::ArmedOk),
            "E-0323 {} 应为 ArmedOk，实际 {cls:?} ({why:?})",
            spec.name
        );
    }
}

/// E-0324 可破坏物/可跟踪物/装饰物（35/35）与声音/音乐（全表 45/45，`common.j` 41/41）两族清零锁，
/// 兼锁跨族 4 名（`GetAbilitySound{,ById}`、`VolumeGroup{SetVolume,Reset}`）全量入桥
/// （2026-12-03 D2-W 写码窗；契约 D1–D5，行为验收=`battle_doodad_audio_e0324`；
/// 2026-12-07 JGAP-Q1-W：TriggerRegisterTrackable* 两名空参分类 ArmedReject→ArmedOk
/// ——Q1 ①型门拒返空事件句柄（E-0269 增补 JGAP-EV），拒绝集转空）。
#[test]
fn doodad_audio_e0324_families_armed_35_and_45() {
    let all = classified();

    // 1. 可破坏物/可跟踪物/装饰物：35/35（Q1 后全 ArmedOk——Trackable 两名
    // 门拒返空句柄空参可达）。
    let mut d_total = 0usize;
    let mut d_ok = 0usize;
    let mut d_rejects = BTreeSet::new();
    for (name, (fam, cls, why)) in all {
        if *fam == "可破坏物/可跟踪物/装饰物" {
            d_total += 1;
            match cls {
                Class::ArmedOk => d_ok += 1,
                Class::ArmedReject => {
                    d_rejects.insert(*name);
                }
                other => panic!("E-0324 可破坏物族 {name} 应为有臂，实际 {other:?} ({why:?})"),
            }
        }
    }
    assert_eq!(
        (d_total, d_ok),
        (35, 35),
        "可破坏物/可跟踪物/装饰物 35/35 清零"
    );
    assert!(
        d_rejects.is_empty(),
        "Q1 门拒返空句柄后无 ArmedReject 残留：{d_rejects:?}"
    );

    // 2. 声音/音乐：全表 45/45（45 ArmedOk；其中 common.j 41/41 + 非 common.j 堆叠音 4/4）
    let mut a_total = 0usize;
    let mut a_ok = 0usize;
    for (name, (fam, cls, why)) in all {
        if *fam == "声音/音乐" {
            a_total += 1;
            assert!(
                matches!(cls, Class::ArmedOk),
                "E-0324 声音/音乐族 {name} 应为 ArmedOk，实际 {cls:?} ({why:?})"
            );
            a_ok += 1;
        }
    }
    assert_eq!((a_total, a_ok), (45, 45), "声音/音乐 45/45 全清零");

    // 3. 74 名新增权威表（33 DOODAD + 37 AUDIO + 4 CROSS_EXTRA）全部 ArmedOk
    for spec in war3::world_runtime::doodad_audio::DOODAD_AUDIO_NATIVES {
        let (_, cls, why) = all
            .get(spec.name)
            .unwrap_or_else(|| panic!("E-0324 {} 应在台账中", spec.name));
        assert!(
            matches!(cls, Class::ArmedOk),
            "E-0324 {} 应为 ArmedOk，实际 {cls:?} ({why:?})",
            spec.name
        );
    }
}

/// E-0327 玩家（57/57）、触发器/条件/事件（64/64）、组/点/矩形/区域（43/43）与计时器/时间（17/17）
/// 四族清零锁（2026-12-03 P2-W 纯消费写码窗；契约 P1–P5，行为验收=`battle_player_trig_geom_e0327`）。
#[test]
fn player_trig_geom_timer_e0327_families_armed_all_zero_unsupported() {
    let all = classified();
    for (fam, expected_total) in [
        ("玩家", 57_usize),
        ("触发器/条件/事件", 64_usize),
        ("组/点/矩形/区域", 43_usize),
        ("计时器/时间", 17_usize),
    ] {
        let mut total = 0usize;
        let mut armed = 0usize;
        let mut unsupported = Vec::new();
        for (name, (f, cls, why)) in all {
            if *f == fam {
                total += 1;
                match cls {
                    Class::ArmedOk | Class::ArmedReject => armed += 1,
                    Class::TableUnsupported => unsupported.push((*name, *why)),
                    other => panic!("E-0327 {fam} 族 {name} 异常分类 {other:?} ({why:?})"),
                }
            }
        }
        assert_eq!(
            (total, armed, unsupported.len()),
            (expected_total, expected_total, 0),
            "E-0327 {fam} 族应 100% 清零（残余未转录：{unsupported:?}）"
        );
    }

    // 89 名权威表（87 新增 ＋ 2 名复用 E-0324 VolumeGroup*）全部空参 ArmedOk
    for spec in war3::world_runtime::player_trig_geom::E0327_NATIVES {
        let (_, cls, why) = all
            .get(spec.name)
            .unwrap_or_else(|| panic!("E-0327 {} 应在台账中", spec.name));
        assert!(
            matches!(cls, Class::ArmedOk),
            "E-0327 {} 应为 ArmedOk，实际 {cls:?} ({why:?})",
            spec.name
        );
    }
}

/// E-0328 非 AI 剩余六族 153 native 分类锁（2026-12-03 M2-W 写码窗首发；同日续作窗
/// 对局线 R80 按证据收紧；契约 M1–M5，行为验收=`battle_misc_ui_flow_e0328{,_bridge}`）。
///
/// 空参口径（新核 `TickExecCore`、无字面量表、宿主未注入）：
/// - 148 名 `ArmedOk`；
/// - 5 名 `ArmedReject`——宿主无存档盘面三名（`SaveGameExists`/`RemoveSaveDirectory`/
///   `RenameSaveDirectory`）、`VersionSupported`（表 `0x6fbb80e0` 落 `.data` 未初始化段）、
///   `PreloadGenStart`（取时站钟未注入）；
/// - 0 名 `TableUnsupported`。
///
/// **R94（E-0328 增补二 M6–M7 消费，REMAIN7-W 窗）**：原 5 名 `TableUnsupported`
/// （`ForceEnumAllies`/`ForceEnumEnemies`/`GetAttacker`/`GetRescuer`/
/// `GetConstructedStructure`，U-M9／U-M11 未闭时的具名拒）已按真字节契约落臂，
/// 六族 153 名全数有臂（141→146 `ArmedOk`）。
///
/// **2026-12-07 消费窗（E-0221 增补 `PreloadGenEnd` 落盘链）**：`PreloadGenStart`
/// 空参从 `ArmedOk` 改 `ArmedReject`——取时站需宿主显式注入钟
/// （`set_preload_clock_ms`），未接线结构化拒（禁静默 0）；146→145 `ArmedOk`。
///
/// **2026-12-11 12dc7972（gameclient-string-heap，串堆迁 core）**：产串三名
/// （`I2S`/`R2S`/`R2SW`）空参产非空缺省串改入 core 串堆 intern
/// （`RUNTIME_STRING_BASE` 起 id），从 `ArmedReject` 转 `ArmedOk`——原
/// 「产出串不在字面量表」拒面闭；145→148 `ArmedOk`（BRIDGE-FIX-W2 期望同步）。
#[test]
fn misc_ui_flow_e0328_six_families_classification() {
    let all = classified();
    const UNSUPPORTED_E0328: [&str; 0] = [];
    for fam in [
        "选择",
        "对话/文本",
        "科技升级",
        "地图标志/作弊/预载",
        "对局流程/存读档",
        "其他（基础类型/句柄/杂项）",
    ] {
        let rows: Vec<_> = all.iter().filter(|(_, (f, _, _))| *f == fam).collect();
        assert!(!rows.is_empty(), "E-0328 族 {fam} 应有名册");
        let mut unsupported: Vec<&str> = Vec::new();
        for (name, (_, cls, why)) in &rows {
            match cls {
                Class::ArmedOk | Class::ArmedReject => {}
                Class::TableUnsupported => unsupported.push(*name),
                other => panic!("E-0328 {fam} 族 {name} 异常分类 {other:?} ({why:?})"),
            }
        }
        if fam == "其他（基础类型/句柄/杂项）" {
            unsupported.sort_unstable();
            assert_eq!(
                unsupported, UNSUPPORTED_E0328,
                "E-0328「其他」族 R94 后应零 TableUnsupported（M6/M7 五名已落臂）"
            );
        } else {
            assert!(
                unsupported.is_empty(),
                "E-0328 {fam} 族应 100% 有臂（残余未转录：{unsupported:?}）"
            );
        }
    }

    // 153 名权威表逐名分类：148 ArmedOk / 5 ArmedReject / 0 TableUnsupported（无未注册）。
    let mut armed = 0usize;
    let mut non_common_j = 0usize;
    let mut reject: Vec<&str> = Vec::new();
    let mut unsupported: Vec<&str> = Vec::new();
    for spec in war3::world_runtime::misc_ui_flow::E0328_NATIVES {
        let (_, cls, why) = all
            .get(spec.name)
            .unwrap_or_else(|| panic!("E-0328 {} 应在台账中", spec.name));
        match cls {
            Class::ArmedOk => armed += 1,
            Class::ArmedReject => reject.push(spec.name),
            Class::TableUnsupported => unsupported.push(spec.name),
            other => panic!("E-0328 {} 分类异常 {other:?} ({why:?})", spec.name),
        }
        if spec.non_common_j {
            non_common_j += 1;
        }
    }
    assert_eq!(
        armed, 148,
        "E-0328 空参 ArmedOk 数（R94：M6/M7 五名落臂；12-07 消费窗 `PreloadGenStart` 未注入钟改 ArmedReject；12dc7972 串堆迁 core 产串三名 intern 转 ArmedOk——禁静默 0，与 VersionSupported 表未注入同政策）"
    );
    assert_eq!(non_common_j, 1, "非 common.j 仅 DialogSetAsync");
    reject.sort_unstable();
    assert_eq!(
        reject,
        [
            "PreloadGenStart",
            "RemoveSaveDirectory",
            "RenameSaveDirectory",
            "SaveGameExists",
            "VersionSupported",
        ],
        "E-0328 空参 ArmedReject 集合（产串三名 I2S/R2S/R2SW 12dc7972 起 intern 转 ArmedOk）"
    );
    unsupported.sort_unstable();
    assert_eq!(
        unsupported, UNSUPPORTED_E0328,
        "E-0328 TableUnsupported 集合"
    );
}

/// E-0330 AI 脚本域 130 native 清零锁（2026-12-03 AI2-W 纯消费写码窗；
/// 契约 AI1–AI8，行为验收=`battle_ai_e0330`）。
///
/// 「AI 入口/难度」6 名与「AI 专属（仅 AI 块注册）」124 名两族在本窗后全部有臂，
/// 零 `TableUnsupported`。这同时收官 `E-0211` 未决⑥（AI natives 运行期真分发注册表）：
/// 真运行期块 `0x6f892dc0` 的 124 名 handler 语义已入共享 JASS native 表。
///
/// **R90 勘（E-0330 增补二 G10 消费）**：原断言「130 名全部空参 ArmedOk」被 G10
/// 真字节证据推翻——124 名 AI 专属 native 中 82 名属「无守卫直解引用」
/// （`[0x6fbf1854]==0` 空上下文实测 `UC_ERR_READ_UNMAPPED`，N28–N35），产品侧
/// 按 C10 契约改为**显式结构化拒**（`ArmedReject`／拒因含「空上下文」），
/// 零回退槽 0。故本断言按 `nullctx::classify` 分：15 无关＋20 守卫 void＋7
/// 守卫返 0 仍 ArmedOk，82 无守卫名须 ArmedReject 且拒因锚定 G10。
#[test]
fn ai_e0330_families_armed_all_zero_unsupported() {
    let all = classified();
    for (fam, expected_total) in [
        ("AI 入口/难度", 6_usize),
        ("AI 专属（仅 AI 块注册）", 124_usize),
    ] {
        let mut total = 0usize;
        let mut armed = 0usize;
        let mut unsupported = Vec::new();
        for (name, (f, cls, why)) in all {
            if *f == fam {
                total += 1;
                match cls {
                    Class::ArmedOk | Class::ArmedReject => armed += 1,
                    Class::TableUnsupported => unsupported.push((*name, *why)),
                    other => panic!("E-0330 {fam} 族 {name} 异常分类 {other:?} ({why:?})"),
                }
            }
        }
        assert_eq!(
            (total, armed, unsupported.len()),
            (expected_total, expected_total, 0),
            "E-0330 {fam} 族应 100% 清零（残余未转录：{unsupported:?}）"
        );
    }

    // 130 名权威表：空上下文按 G10 四类分流（R90 勘，见上注释）。
    let table = war3::world_runtime::ai::E0330_NATIVES;
    assert_eq!(table.len(), 130, "E-0330 权威表 130 名");
    let mut unguarded = 0usize;
    let mut guarded = 0usize;
    for spec in table {
        let (_, cls, why) = all
            .get(spec.name)
            .unwrap_or_else(|| panic!("E-0330 {} 应在台账中", spec.name));
        match war3::world_runtime::ai::nullctx::classify(spec.name) {
            Some(c) if c.is_unguarded() => {
                // 无守卫直解引用：空上下文必须显式拒，拒因锚 G10。
                assert!(
                    matches!(cls, Class::ArmedReject)
                        && why.is_some_and(|w| w.contains("空上下文")),
                    "E-0330 {}（{}）应 ArmedReject/空上下文，实际 {cls:?} ({why:?})",
                    spec.name,
                    c
                );
                unguarded += 1;
            }
            _ => {
                // 无关／守卫 void／守卫返 0／AI 入口 6 名：空参 ArmedOk。
                assert!(
                    matches!(cls, Class::ArmedOk),
                    "E-0330 {} 应为 ArmedOk，实际 {cls:?} ({why:?})",
                    spec.name
                );
                guarded += 1;
            }
        }
    }
    assert_eq!(unguarded, 82, "G10 无守卫直解引用 82 名（S10.1）");
    assert_eq!(
        guarded, 48,
        "G10 其余 48 名（15 无关＋20 守卫 void＋7 守卫返 0＋AI 入口 6）"
    );
}

/// **全表 `TableUnsupported` 归零锁**（2026-12-04 ITEM2-W 接管收尾窗；契约=E-0309
/// 增补五 I20–I24，行为验收=`battle_item_e0309::remain`）。
///
/// R94（REMAIN7-W：E-0328 M6–M7＋E-0314 T6 七名）与 R95（ITEM2-W：物品族余 33 名）
/// 落码后，E-0211 注册表全表 1291 名再无 catch-all 兜底名：实测 1157 `ArmedOk`＋
/// 134 `ArmedReject`＋0 `TableUnsupported`（2026-12-04 隔离树读数）。
///
/// 本测锁两件事，**不锁**全表 `ArmedOk`/`ArmedReject` 的具体分配（各族面由既有族测
/// 分别锁，后续刀改分类不必动这里）：
/// - 全表零 `TableUnsupported`——任何 native 退回「实现体未取证」/「仅 AI 块注册」即红；
/// - 「物品」族 63 名全数有臂，且增补五 33 名（`ROSTER_SHA1 d37dd807…8473`）逐名在册、
///   非 `TableUnsupported`。
#[test]
fn whole_table_zero_unsupported_and_item_e0309_remain33_armed() {
    let all = classified();
    assert_eq!(all.len(), NATIVE_TABLE.len(), "台账名数＝表长");
    let unsupported: Vec<&str> = all
        .iter()
        .filter(|(_, (_, c, _))| matches!(c, Class::TableUnsupported))
        .map(|(n, _)| *n)
        .collect();
    assert!(
        unsupported.is_empty(),
        "全表 TableUnsupported 应为零（R95 归零后回退：{unsupported:?}）"
    );

    let item_rows: Vec<_> = all.iter().filter(|(_, (f, _, _))| *f == "物品").collect();
    assert_eq!(item_rows.len(), 63, "物品族名数");
    assert!(
        item_rows
            .iter()
            .all(|(_, (_, c, _))| matches!(c, Class::ArmedOk | Class::ArmedReject)),
        "物品族应 100% 有臂"
    );

    // I20 库存环 6／I21 派发 6／I22 读写 15＋事件取值 2／I23 枚举 3／I24 商店 1。
    const ITEM2_REMAIN33: [&str; 33] = [
        "UnitAddItem",
        "UnitAddItemToSlotById",
        "UnitRemoveItem",
        "UnitRemoveItemFromSlot",
        "UnitHasItem",
        "UnitItemInSlot",
        "UnitDropItemPoint",
        "UnitDropItemSlot",
        "UnitDropItemTarget",
        "UnitUseItem",
        "UnitUseItemPoint",
        "UnitUseItemTarget",
        "GetItemLevel",
        "GetItemName",
        "GetItemPlayer",
        "GetItemType",
        "IsItemIdPawnable",
        "IsItemIdPowerup",
        "IsItemIdSellable",
        "IsItemSellable",
        "SetItemDropID",
        "SetItemInvulnerable",
        "SetItemPawnable",
        "SetItemPlayer",
        "SetItemPosition",
        "SetItemUserData",
        "SetItemVisible",
        "GetOrderTargetItem",
        "GetSoldItem",
        "EnumItemsInRect",
        "GetEnumItem",
        "GetFilterItem",
        "RemoveItemFromStock",
    ];
    for name in ITEM2_REMAIN33 {
        let (fam, cls, why) = all
            .get(name)
            .unwrap_or_else(|| panic!("E-0309 增补五 {name} 应在台账中"));
        assert_eq!(*fam, "物品", "E-0309 增补五 {name} 应属物品族");
        assert!(
            matches!(cls, Class::ArmedOk | Class::ArmedReject),
            "E-0309 增补五 {name} 应有臂，实际 {cls:?} ({why:?})"
        );
    }
}
