//! tooltip 四盖构建体 `FUN_6f3ac2c0` 与维护文案体 `FUN_6f3bec10`（E-0333 增补
//! Q-C／契约 C1＋C3 消费；HUD-W2 纯消费写码窗，2026-12-06；零 REA job）。
//!
//! - **门与分派**（emu §1／§4）：`FUN_6f3ac2c0(ecx=资源条, 栈参=盖)` 返 0；门＝
//!   tooltip 帧取用（`FUN_6f34f8b0`，空 ⇒ 全静）与本机槽记录（`FUN_6f1c3330`
//!   的门记录，空 ⇒ 全静）；盖分派＝`[bar+0x134/+0x138/+0x13c/+0x140]`＝黄金／
//!   木材／维护／食物（三缓冲先清零）。
//! - **黄金／木材支**（emu §1）：键 `COLON_GOLD`／`COLON_LUMBER`→格
//!   `+0x50`／`+0x60` 原值 `/10` 截断→`"%s %d"`@0x6f982988 行1；行2＝空缓冲
//!   （尾段传 NULL）；行3＝`RESOURCE_UBERTIP_GOLD/LUMBER`。
//! - **食物支**（emu §2）：`COLON_FOOD`＋占用（`+0x90` 原值）／上限
//!   `FUN_6f247ce0`→`"%s %s%d/%d%s"`@0x6f993ff0；占用>上限 ⇒ 色
//!   `"|CFFFF0000"`＋`"|R"`，否则两空串；行3＝`RESOURCE_UBERTIP_SUPPLY`
//!   （tooltip-static §3 引证 0x6f3ac773——该键载入面为字节钉，行3 的
//!   LineSet 终态无执行台向量：与金/木支同构共享尾段）。
//! - **维护支**（emu §3）：行1＝档（`FUN_6f3beb90`，观察者门同源）→文案
//!   （[`tier_text`]）；行2＝`COLON_GOLD_INCOME_RATE`＋格 13→`"%s %d%%"`、格
//!   14>0 ⇒ 追加 `"|n%s %d%%"`（`COLON_LUMBER_INCOME_RATE`）；行3＝
//!   `RESOURCE_UBERTIP_UPKEEP`＋INFO/WOOD 逐档环：`m=min([全局上限],
//!   FUN_6f02ac00(i))`，**m==0／−1／与前一档同值 ⇒ 停**（非跳过）；带起点＝
//!   前一档+1（首档 prev=−1 ⇒ 0）；档文案＝[`tier_text`]（档 i+1）；税率＝
//!   `FUN_6f02a9e0`/`6f02aaf0` 十元缓存（**0.0f＝未初始化 ⇒ Misc
//!   `UpkeepGoldTax`/`UpkeepLumberTax` 装填或 BSS 缺省表 `0x6fbb80e8`/
//!   `0x6fbb8110`——运行期值一律显式输入**，增补⑦配方只写不执行）×
//!   `[0x6fbb8248]`→`FUN_6f0527e0`（软浮点乘）→`FUN_6f052f30`（截断取整）→
//!   `100−`；`100−tl ≥ 100` ⇒ INFO（4 参）否则 WOOD（5 参）；逐条 strcat 上行3。
//! - **尾段**（emu §1）：tooltip `vt+0x74(盖)`→行装填
//!   `FUN_6f3b3f40(tip, 行1, 行2, 行3, 0,0,0,0)`（**ret 0x1c＝7 栈参；缓冲空 ⇒
//!   传 NULL**，byte 判 cmove）→`[tip+0x90]=1`→`vt+0x68`→`[bar+0x158]=1`、
//!   `[bar+0x15c]=盖`。
//! - **观察者路（C3）**：`FUN_6f24a890` 玩家名惰建（名字域 `[rec+0x24]` 空 ⇒
//!   l10n `PLAYER`＋`sprintf(" %d"@0x6f972c44,槽+1)`→SStrCat→`FUN_6f051310`
//!   名字域写；非空 ⇒ 不惰建）→`FUN_6f2a2540(名, [帧+0x8c], 1.0, [帧+0x90],
//!   buf, size)`（名截断到 size−1 字节＝HUD-W [`upkeep::observer_name_text`]）。
//!   `UPKEEP_OBSERVING` fdf 在档但 Game.dll 全档零字节引用（static §5）——
//!   观察者路键＝PLAYER。
//! - **与 HUD-W 的衔接**：`stations::tooltip_rebuild`（悬停旗≠0 ∧ 悬停盖==本站
//!   盖）是触发条件；本模块 [`build`] 是触发后的构建体消费（`hover` 面不造帧）。
//!
//! **有意口径**：环内档文案同走 `FUN_6f3bec10`（观察者门同源）——观察者≠0 的
//!   环面向量不在档（emu §3 observer=0），建模按同体同门；观察者≠0 时行2 税格
//!   容器＝门记录（构建体唯一在证容器绑定），观察槽税格源未向量。INFO/WOOD
//!   格式串＝l10n 键值（语料原文，static §6 钉）经 [`sprintf`]（只支持
//!   `%d`/`%s`/`%%`——两格式全量）；`FUN_6f052f30` 截断按值域非边角建模（探针
//!   同注）。A／B 串表内容归属＝E-0246 未决②维持（调用方显式指派）。
//!
//! 验收＝`tests/battle_hud_e0333b.rs`（tooltip-emu §1–§6；tooltip-static §2/§3/§6）。

use crate::game_hud::portrait::soft_mul;
use crate::game_hud::resources::food_cap;
use crate::game_hud::resources::read_chain::{
    self, PS_FOOD_CAP, PS_FOOD_CAP_CEILING, PS_FOOD_USED, PS_GOLD, PS_GOLD_UPKEEP_RATE, PS_LUMBER,
    PS_LUMBER_UPKEEP_RATE,
};
use crate::game_hud::resources::stations;
use crate::game_hud::resources::tooltip_keys::{self, L10n, LookupQuery};
use crate::game_hud::resources::upkeep::{self, TextKey};

/// 构建体 `FUN_6f3ac2c0`（`stations::TOOLTIP_BUILDER_VA` 同值）。
pub const BUILDER_VA: u32 = 0x6f3a_c2c0;
/// 维护文案体 `FUN_6f3bec10`。
pub const TIER_TEXT_VA: u32 = 0x6f3b_ec10;
/// 行装填体 `FUN_6f3b3f40`（ret 0x1c＝7 栈参）。
pub const LINE_SET_VA: u32 = 0x6f3b_3f40;
/// CGameUI 取用体 `FUN_6f34f3a0`。
pub const CGAMEUI_GET_VA: u32 = 0x6f34_f3a0;
/// tooltip 帧取用体 `FUN_6f34f8b0`（空 ⇒ 全静）。
pub const TIP_GET_VA: u32 = 0x6f34_f8b0;
/// tooltip 帧进入虚槽 `vt+0x74`。
pub const TIP_VT_ENTER_OFF: usize = 0x74;
/// tooltip 帧尾虚槽 `vt+0x68`。
pub const TIP_VT_TAIL_OFF: usize = 0x68;
/// tooltip 帧显隐旗 `[tip+0x90]`。
pub const TIP_FLAG_OFF: usize = 0x90;

/// 黄金/木材值行格式 `"%s %d"`@0x6f982988。
pub const FMT_VALUE_NUM_VA: u32 = 0x6f98_2988;
/// 税率行格式 `"%s %d%%"`@0x6f992018。
pub const FMT_PCT_VA: u32 = 0x6f99_2018;
/// 追加税率行格式 `"|n%s %d%%"`@0x6f993fa0。
pub const FMT_PCT_NL_VA: u32 = 0x6f99_3fa0;
/// 食物行格式 `"%s %s%d/%d%s"`@0x6f993ff0。
pub const FMT_FOOD_VA: u32 = 0x6f99_3ff0;
/// 食物超载色 `"|CFFFF0000"`@0x6f991bbc。
pub const COLOR_OVER_VA: u32 = 0x6f99_1bbc;
/// 色尾 `"|R"`@0x6f97a41c。
pub const COLOR_CLOSE_VA: u32 = 0x6f97_a41c;
/// 空串 `0x6f950d90`（首字节 0；未超载两色位）。
pub const EMPTY_STR_VA: u32 = 0x6f95_0d90;

/// l10n 键（值原文＝语料面，tooltip-static §6 逐字节钉）。
pub const K_COLON_GOLD: &str = "COLON_GOLD";
/// l10n 键。
pub const K_COLON_LUMBER: &str = "COLON_LUMBER";
/// l10n 键。
pub const K_COLON_FOOD: &str = "COLON_FOOD";
/// l10n 键。
pub const K_COLON_GOLD_INCOME_RATE: &str = "COLON_GOLD_INCOME_RATE";
/// l10n 键。
pub const K_COLON_LUMBER_INCOME_RATE: &str = "COLON_LUMBER_INCOME_RATE";
/// l10n 键。
pub const K_UBERTIP_GOLD: &str = "RESOURCE_UBERTIP_GOLD";
/// l10n 键。
pub const K_UBERTIP_LUMBER: &str = "RESOURCE_UBERTIP_LUMBER";
/// l10n 键。
pub const K_UBERTIP_UPKEEP: &str = "RESOURCE_UBERTIP_UPKEEP";
/// l10n 键（食物支行 3；0x6f3ac773 字节引证）。
pub const K_UBERTIP_SUPPLY: &str = "RESOURCE_UBERTIP_SUPPLY";
/// l10n 键（INFO 环格式串）。
pub const K_UBERTIP_UPKEEP_INFO: &str = "RESOURCE_UBERTIP_UPKEEP_INFO";
/// l10n 键（WOOD 环格式串）。
pub const K_UBERTIP_UPKEEP_INFO_WOOD: &str = "RESOURCE_UBERTIP_UPKEEP_INFO_WOOD";

/// 观察者路键 `PLAYER`@0x6f972c3c（`UPKEEP_OBSERVING` 全档零引用）。
pub const NAME_KEY_VA: u32 = 0x6f97_2c3c;
/// 观察者路编号格式 `" %d"`@0x6f972c44。
pub const NAME_NUM_FMT_VA: u32 = 0x6f97_2c44;
/// 槽记录名字域 `[rec+0x24]`。
pub const REC_NAME_FIELD_OFF: usize = 0x24;
/// 槽记录槽号字节 `[rec+0x30]`（惰建编号＝槽+1）。
pub const REC_SLOT_BYTE_OFF: usize = 0x30;
/// 名字域取体 `FUN_6f0516f0`。
pub const NAME_GET_VA: u32 = 0x6f05_16f0;
/// 名字域写体 `FUN_6f051310`（惰建写站）。
pub const NAME_SET_VA: u32 = 0x6f05_1310;
/// 名字截断体 `FUN_6f2a2540(名, [帧+0x8c], 1.0, [帧+0x90], buf, size)`。
pub const NAME_TRUNC_VA: u32 = 0x6f2a_2540;
/// 维护文本帧观察值槽 `[帧+0x8c]`（截断体实参，透传）。
pub const MAINT_FRAME_8C_OFF: usize = 0x8c;
/// 维护文本帧浮点槽 `[帧+0x90]`（截断体实参，透传）。
pub const MAINT_FRAME_90_OFF: usize = 0x90;
/// 观察者路文案缓冲容量（emu §6：0x80）。
pub const NAME_BUF_CAP: usize = 0x80;

/// 税率读原语（黄金）`FUN_6f02a9e0`（十元缓存 `0x6fbb8138`）。
pub const TAX_GOLD_VA: u32 = 0x6f02_a9e0;
/// 税率读原语（木材）`FUN_6f02aaf0`（十元缓存 `0x6fbb8160`）。
pub const TAX_LUMBER_VA: u32 = 0x6f02_aaf0;
/// 税率乘数单元 `[0x6fbb8248]`（BSS 运行期值；⑦配方只写不执行）。
pub const TAX_MULT_VA: u32 = 0x6fbb_8248;
/// 黄金税率 BSS 缺省表（未初始化装填面；运行期值不执行）。
pub const TAX_GOLD_DEFAULT_VA: u32 = 0x6fbb_80e8;
/// 木材税率 BSS 缺省表。
pub const TAX_LUMBER_DEFAULT_VA: u32 = 0x6fbb_8110;
/// 截断取整体 `FUN_6f052f30`。
pub const TRUNC_VA: u32 = 0x6f05_2f30;

/// 维护文案体 `FUN_6f3bec10` 文案面（引擎形单轮查表；观察者门≠0 ⇒ 观察者路）。
///
/// 档≤3：跳表键（`upkeep::text_key`）单轮查（A 命中单查——emu §5 键序）；
/// 缺键 ⇒ 空串。档>3：`UPKEEP_HIGH%d` 构造键查表，命中取之；缺键 ⇒ 回退
/// `UPKEEP_HIGH` 文本＋`" %d"`（档−2）追加。观察者路＝玩家名截断
/// （[`upkeep::observer_name_text`]）。查表序逐项追加 `log`。
pub fn tier_text(
    tier: i32,
    observer: bool,
    l10n: &L10n,
    observer_name: &str,
    name_size: usize,
    log: &mut Vec<LookupQuery>,
) -> String {
    if observer {
        return upkeep::observer_name_text(observer_name, name_size);
    }
    if tier <= 3 {
        return tooltip_keys::lookup(l10n, &tooltip_keys::key_name(upkeep::text_key(tier)), log)
            .unwrap_or_default();
    }
    let n = (tier - 2) as u32;
    if let Some(t) = tooltip_keys::lookup(l10n, &tooltip_keys::key_name(TextKey::HighN(n)), log) {
        return t;
    }
    let high =
        tooltip_keys::lookup(l10n, &tooltip_keys::key_name(TextKey::High), log).unwrap_or_default();
    format!("{high} {n}")
}

/// 观察者玩家名惰建 `FUN_6f24a890`：名字域空 ⇒ `PLAYER 文＋" "＋(槽+1)`（写面
/// ＝`FUN_6f051310`）；非空 ⇒ 不惰建。返回 `(名, 是否惰建写)`。
pub fn observer_name(slot_byte: i32, existing: Option<&str>, player_text: &str) -> (String, bool) {
    match existing {
        Some(n) if !n.is_empty() => (n.to_string(), false),
        _ => (format!("{player_text} {}", slot_byte + 1), true),
    }
}

/// 四盖（`[bar+0x134..+0x140]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cover {
    /// 黄金盖。
    Gold,
    /// 木材盖。
    Lumber,
    /// 维护盖。
    Upkeep,
    /// 食物盖。
    Food,
}

/// 盖分派（emu §1–§3：入参盖与 `[bar+0x134..+0x140]` 逐槽比对；无命中 ⇒ 全静）。
pub fn cover_branch(covers: &[u32; 4], cover: u32) -> Option<Cover> {
    if cover == covers[0] {
        Some(Cover::Gold)
    } else if cover == covers[1] {
        Some(Cover::Lumber)
    } else if cover == covers[2] {
        Some(Cover::Upkeep)
    } else if cover == covers[3] {
        Some(Cover::Food)
    } else {
        None
    }
}

/// 构建体调用记录面（序＝指令序）。
#[derive(Debug, Clone, PartialEq)]
pub enum TooltipOp {
    /// tooltip 帧 `vt+0x74(盖)`。
    VtEnter(u32, u32),
    /// 行装填 `FUN_6f3f3f40(tip, 行1, 行2, 行3, 0,0,0,0)`——`None`＝空缓冲
    /// （传 NULL 的 cmove 面）。
    LineSet(u32, [Option<String>; 3], [u32; 4]),
    /// `[tip+0x90]=1`。
    TipShow(u32),
    /// tooltip 帧 `vt+0x68()`。
    VtTail(u32),
    /// `[bar+0x158]=1`、`[bar+0x15c]=盖`。
    HoverArm(u32, u32),
}

/// 构建体环境（容器＝门记录；其余＝显式输入）。
pub struct TooltipEnv<'a> {
    /// 维护阈值表缓存。
    pub table: &'a mut upkeep::TableCache,
    /// 缺省表行选择子。
    pub row_selector: i32,
    /// 阈值表两源。
    pub sources: upkeep::Sources<'a>,
    /// 食物上限缓存（食物支 `FUN_6f247ce0` 的全局项）。
    pub food: &'a mut food_cap::Cache,
    /// 地图 Misc `FoodCeiling` 源。
    pub food_source: food_cap::Source<'a>,
    /// 本地化双表（A 优先 B 回退；内容归属＝调用方指派）。
    pub l10n: L10n<'a>,
    /// 本机槽记录（门记录；`None` ⇒ 全静）。
    pub local_record: Option<&'a dyn Fn(i32) -> Option<i32>>,
    /// 观察槽容器（维护档位门≠0 时的读源；缺席＝结构化缺席）。
    pub observed: Option<&'a dyn Fn(i32) -> Option<i32>>,
    /// 观察者路的观察槽玩家名（惰建输入面：现有名空 ⇒ [`observer_name`] 构造）。
    pub observer_name: &'a str,
    /// 观察者路缓冲容量。
    pub name_size: usize,
    /// 全局食物上限 `FUN_6f029ec0()` 缓存值（维护环 m 项；显式输入）。
    pub ceiling: i32,
    /// 黄金税率十元缓存（`FUN_6f02a9e0`；运行期值显式输入）。
    pub tax_gold: [f32; 10],
    /// 木材税率十元缓存（`FUN_6f02aaf0`）。
    pub tax_lumber: [f32; 10],
    /// 税率乘数 `[0x6fbb8248]`（显式输入）。
    pub tax_mult: f32,
    /// tooltip 帧（`FUN_6f34f8b0` 取用；`None` ⇒ 全静）。
    pub tip_frame: Option<u32>,
}

/// l10n 取值（查表序追加 `log`；值空/双 miss ⇒ `None`＝缓冲空面）。
fn tip_text(l10n: &L10n, key: &str, log: &mut Vec<LookupQuery>) -> Option<String> {
    tooltip_keys::lookup(l10n, key, log)
}

/// `sprintf` 模型（只支持 `%d`／`%s`／`%%`——INFO/WOOD 两格式全量；其余指令
/// 截断不猜）。
pub fn sprintf(fmt: &str, args: &[SprintfArg]) -> String {
    let mut out = String::new();
    let mut it = args.iter();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('%') => out.push('%'),
            Some('d') => match it.next() {
                Some(SprintfArg::Num(v)) => out.push_str(&v.to_string()),
                _ => break,
            },
            Some('s') => match it.next() {
                Some(SprintfArg::Str(v)) => out.push_str(v),
                _ => break,
            },
            _ => break,
        }
    }
    out
}

/// [`sprintf`] 实参。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SprintfArg<'a> {
    /// `%d`。
    Num(i32),
    /// `%s`。
    Str(&'a str),
}

/// 黄金／木材支行（emu §1）：行1＝`"%s %d"`（键文, 格值 /10 截断）；行2＝
/// 空（NULL）；行3＝UBERTIP 键文。缺格/缺键＝结构化缺席（不猜 0）。
fn gold_lumber_lines(
    rec: &dyn Fn(i32) -> Option<i32>,
    idx: i32,
    key: &str,
    ubertip: &str,
    l10n: &L10n,
    log: &mut Vec<LookupQuery>,
) -> Option<[Option<String>; 3]> {
    let raw = rec(idx)?;
    let name = tip_text(l10n, key, log)?;
    let l1 = format!("{} {}", name, read_chain::read_gold(raw));
    let l3 = tip_text(l10n, ubertip, log)?;
    Some([Some(l1), None, Some(l3)])
}

/// 食物支行（emu §2）。
fn food_lines(
    rec: &dyn Fn(i32) -> Option<i32>,
    env: &TooltipEnv,
    log: &mut Vec<LookupQuery>,
) -> Option<[Option<String>; 3]> {
    let used = rec(PS_FOOD_USED)?;
    let supply = rec(PS_FOOD_CAP)?;
    let cap_cell = rec(PS_FOOD_CAP_CEILING)?;
    let cap = food_cap::food_cap(supply, cap_cell, env.ceiling);
    let name = tip_text(&env.l10n, K_COLON_FOOD, log)?;
    let (open, close) = if used > cap {
        ("|CFFFF0000", "|R")
    } else {
        ("", "")
    };
    let l1 = format!("{name} {open}{used}/{cap}{close}");
    let l3 = tip_text(&env.l10n, K_UBERTIP_SUPPLY, log);
    Some([Some(l1), None, l3])
}

/// 维护支行（emu §3）。
#[allow(clippy::too_many_lines)]
fn upkeep_lines(
    rec: &dyn Fn(i32) -> Option<i32>,
    env: &mut TooltipEnv,
    log: &mut Vec<LookupQuery>,
) -> Option<[Option<String>; 3]> {
    let observer = stations::observer_gate(rec)?;
    let tier = upkeep::station_tier(rec, env.observed, env.table, env.row_selector, env.sources)?;
    let l1 = tier_text(
        tier,
        observer,
        &env.l10n,
        env.observer_name,
        env.name_size,
        log,
    );
    let c13 = rec(PS_GOLD_UPKEEP_RATE)?;
    let rate_name = tip_text(&env.l10n, K_COLON_GOLD_INCOME_RATE, log)?;
    let mut l2 = format!("{rate_name} {}%", 100 - c13);
    let c14 = rec(PS_LUMBER_UPKEEP_RATE)?;
    if c14 > 0 {
        let l_name = tip_text(&env.l10n, K_COLON_LUMBER_INCOME_RATE, log)?;
        l2 += &format!("|n{l_name} {}%", 100 - c14);
    }
    let mut l3 = tip_text(&env.l10n, K_UBERTIP_UPKEEP, log).unwrap_or_default();
    let mut prev: i32 = -1;
    for i in 0..10usize {
        let thr = env.table.threshold(i as i32, env.row_selector, env.sources);
        let m = env.ceiling.min(thr);
        if m == 0 || m == -1 || m == prev {
            break;
        }
        let tg = trunc_i(soft_mul(env.tax_gold[i], env.tax_mult));
        let tl = trunc_i(soft_mul(env.tax_lumber[i], env.tax_mult));
        let tt = tier_text(
            i as i32 + 1,
            observer,
            &env.l10n,
            env.observer_name,
            env.name_size,
            log,
        );
        let seg = if 100 - tl >= 100 {
            let fmt = tip_text(&env.l10n, K_UBERTIP_UPKEEP_INFO, log).unwrap_or_default();
            sprintf(
                &fmt,
                &[
                    SprintfArg::Num(prev + 1),
                    SprintfArg::Num(m),
                    SprintfArg::Str(&tt),
                    SprintfArg::Num(100 - tg),
                ],
            )
        } else {
            let fmt = tip_text(&env.l10n, K_UBERTIP_UPKEEP_INFO_WOOD, log).unwrap_or_default();
            sprintf(
                &fmt,
                &[
                    SprintfArg::Num(prev + 1),
                    SprintfArg::Num(m),
                    SprintfArg::Str(&tt),
                    SprintfArg::Num(100 - tg),
                    SprintfArg::Num(100 - tl),
                ],
            )
        };
        l3 += &seg;
        prev = m;
    }
    Some([Some(l1), Some(l2), (!l3.is_empty()).then_some(l3)])
}

/// `FUN_6f052f30` 截断取整（float32→int 向零；值域非边角——探针同注）。
pub fn trunc_i(x: f32) -> i32 {
    x as i32
}

/// 构建体 `FUN_6f3ac2c0(ecx=资源条, 栈参=盖)`：门（tooltip 帧空／本机槽记录空
/// ⇒ 全静）→盖分派→支构建→尾段（7 栈参行装填＋旗写）。返回 0（emu §1）。
pub fn build(
    bar: u32,
    covers: &[u32; 4],
    cover: u32,
    env: &mut TooltipEnv,
    log: &mut Vec<LookupQuery>,
    ops: &mut Vec<TooltipOp>,
) -> i32 {
    let Some(tip) = env.tip_frame else {
        return 0;
    };
    let Some(rec) = env.local_record else {
        return 0;
    };
    let Some(branch) = cover_branch(covers, cover) else {
        return 0;
    };
    let Some(lines) = (match branch {
        Cover::Gold => {
            gold_lumber_lines(rec, PS_GOLD, K_COLON_GOLD, K_UBERTIP_GOLD, &env.l10n, log)
        }
        Cover::Lumber => gold_lumber_lines(
            rec,
            PS_LUMBER,
            K_COLON_LUMBER,
            K_UBERTIP_LUMBER,
            &env.l10n,
            log,
        ),
        Cover::Food => food_lines(rec, env, log),
        Cover::Upkeep => upkeep_lines(rec, env, log),
    }) else {
        return 0;
    };
    ops.push(TooltipOp::VtEnter(tip, cover));
    ops.push(TooltipOp::LineSet(tip, lines, [0; 4]));
    ops.push(TooltipOp::TipShow(tip));
    ops.push(TooltipOp::VtTail(tip));
    ops.push(TooltipOp::HoverArm(bar, cover));
    0
}
