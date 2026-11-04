//! 力容器 native（common.j Force API）+ 玩家身份对 GetPlayerId。
//!
//! 语义锁（语料实证）：
//! - **ForceEnumPlayers 枚举全部 16 槽位**：Blizzard.j InitBlizzardGlobals
//!   对 bj_FORCE_PLAYER[0..15] 无条件逐槽 ForceAddPlayer（bj_MAX_PLAYER_SLOTS
//!   =16、PLAYER_NEUTRAL_PASSIVE=15），空槽/中立槽不豁免——脚本要筛自己加
//!   Filter（引擎同理，槽位状态是玩家域的事）；
//! - **ForceEnumPlayers 先清空再重建**（bj_FORCE_ALL_PLAYERS 即靠它装满：
//!   CreateForce + ForceEnumPlayers(f, null)）；槽位序 0..16 确定；
//! - filter 为 null = 全过；filter 须经 Filter()/Condition() 绑定 code，
//!   过滤回调内 GetEnumPlayer = 当前候选（枚举上下文栈）。
//!
//! ForceEnumAllies/ForceEnumEnemies 依赖外交关系——留桩（签名注册表零值），
//! w3sim 接入后补。IsUnitInForce 走"单位归属 → 玩家在力内"（单位表已就绪）。
//!
//! **假设而非实证**（记此处待定案）：Counted 变体的 countLimit = 收满即停
//! （≤0 → 空力）；ForForce 与 ForGroup 同为开始时快照；null/已销毁力空转；
//! 非玩家句柄误入 GetPlayerId 答 0（防御值，引擎未定义）。

use std::rc::Rc;

use super::sched::EnumCtx;
use crate::value::{Handle, Value, PLAYER_BASE};
use crate::ExecError;

/// 槽位数（引擎常量 bj_MAX_PLAYER_SLOTS；PLAYER_NEUTRAL_PASSIVE=15 实证在案）
pub(crate) const PLAYER_SLOTS: u32 = 16;

/// 命中力/玩家域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        // 玩家身份对的读侧（写侧 Player 在注册表）；非玩家柄 → 0（防御值）
        "GetPlayerId" => {
            let p = handle(0)?;
            r(Value::Int(
                p.0.checked_sub(PLAYER_BASE).map_or(0, |i| i as i32),
            ))
        }
        "CreateForce" => {
            let h = it.alloc_handle();
            it.sched.forces.create(h);
            r(Value::Handle(h))
        }
        "DestroyForce" => {
            if let Some(h) = handle(0) {
                it.sched.forces.destroy(h);
            }
            r(Value::Null)
        }
        "ForceAddPlayer" => {
            if let (Some(f), Some(p)) = (handle(0), handle(1)) {
                it.sched.forces.add(f, p);
            }
            r(Value::Null)
        }
        "ForceRemovePlayer" => {
            if let (Some(f), Some(p)) = (handle(0), handle(1)) {
                it.sched.forces.remove(f, p);
            }
            r(Value::Null)
        }
        "ForceClear" => {
            if let Some(f) = handle(0) {
                it.sched.forces.clear(f);
            }
            r(Value::Null)
        }
        "IsPlayerInForce" => {
            let (p, f) = (handle(0), handle(1));
            let hit = match (p, f) {
                (Some(p), Some(f)) => it.sched.forces.contains(f, p),
                _ => false,
            };
            r(Value::Bool(hit))
        }
        // 单位在力内 ⇔ 归属玩家在力内（引擎语义；null 单位 = false）
        "IsUnitInForce" => {
            let (u, f) = (handle(0), handle(1));
            let hit = match (u, f) {
                (Some(u), Some(f)) => it
                    .units
                    .get(u)
                    .is_some_and(|un| it.sched.forces.contains(f, un.owner)),
                _ => false,
            };
            r(Value::Bool(hit))
        }
        // 枚举/过滤上下文共栈（与组域 GetEnumUnit/GetFilterUnit 同规）
        "GetEnumPlayer" | "GetFilterPlayer" => {
            r(it.sched.enum_player().map_or(Value::Null, Value::Handle))
        }
        "ForceEnumPlayers" => {
            let f = handle(0)?;
            // 未绑定 boolexpr 句柄（类型检查过的脚本到不了）视同 null = 全过
            let filter = handle(1).and_then(|b| it.sched.boolexpr(b));
            Some(enum_players(it, f, filter, None).map(|_| Value::Null))
        }
        "ForceEnumPlayersCounted" => {
            let f = handle(0)?;
            let filter = handle(1).and_then(|b| it.sched.boolexpr(b));
            let limit = match args.get(2) {
                Some(Value::Int(i)) => *i,
                _ => 0,
            };
            Some(enum_players(it, f, filter, Some(limit)).map(|_| Value::Null))
        }
        "ForForce" => {
            let f = handle(0)?;
            // null 回调：空转
            let Some(code) = args.get(1).and_then(Value::as_code) else {
                return r(Value::Null);
            };
            Some(for_force(it, f, &code).map(|_| Value::Null))
        }
        _ => None,
    }
}

/// 重建力：清空 → 槽位序 0..16 逐个过 filter（null = 全过）→ 收满 limit 即停。
/// 过滤回调内错误原样上抛（枚举栈先弹再抛）
fn enum_players(
    it: &mut super::Interp<'_>,
    f: Handle,
    filter: Option<Rc<str>>,
    limit: Option<i32>,
) -> Result<(), ExecError> {
    it.sched.forces.clear(f);
    let mut added = 0i32;
    for i in 0..PLAYER_SLOTS {
        if limit.is_some_and(|cap| added >= cap) {
            break;
        }
        let p = Handle(PLAYER_BASE + i);
        if let Some(code) = &filter {
            it.sched.push_enum(EnumCtx {
                unit: None,
                player: Some(p),
                ..Default::default()
            });
            let r = it.call_code(code, 0);
            it.sched.pop_enum();
            // 错型返回已被函数边界零化成 false，这里只认真布尔
            if !matches!(r?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.forces.add(f, p);
        added += 1;
    }
    Ok(())
}

/// 枚举力成员逐个跑回调（开始时快照，与 ForGroup 同制）；
/// 空力/已销毁力 = 一次不跑
fn for_force(it: &mut super::Interp<'_>, f: Handle, code: &Rc<str>) -> Result<(), ExecError> {
    let Some(members) = it.sched.forces.snapshot(f) else {
        return Ok(());
    };
    for p in members {
        it.sched.push_enum(EnumCtx {
            unit: None,
            player: Some(p),
            ..Default::default()
        });
        let r = it.call_code(code, 0);
        it.sched.pop_enum();
        r?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const NATIVES: &str = "
native CreateForce takes nothing returns force
native DestroyForce takes force whichForce returns nothing
native ForceAddPlayer takes force whichForce, player whichPlayer returns nothing
native ForceRemovePlayer takes force whichForce, player whichPlayer returns nothing
native ForceClear takes force whichForce returns nothing
native ForceEnumPlayers takes force whichForce, boolexpr filter returns nothing
native ForceEnumPlayersCounted takes force whichForce, boolexpr filter, integer countLimit returns nothing
native ForForce takes force whichForce, code callback returns nothing
native IsPlayerInForce takes player whichPlayer, force whichForce returns boolean
native GetEnumPlayer takes nothing returns player
native Player takes integer number returns player
native GetPlayerId takes player whichPlayer returns integer
native Filter takes code func returns filterfunc
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
constant native IsUnitInForce takes unit whichUnit, force whichForce returns boolean
native I2S takes integer i returns string
";

    fn load(src: &str) -> Interp<'static> {
        let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        it
    }

    fn int(it: &Interp<'_>, name: &str) -> i32 {
        match it.global(name) {
            Some(Value::Int(i)) => *i,
            o => panic!("{name} 应为整数，实际 {o:?}"),
        }
    }

    /// 加人去重、IsPlayerInForce、ForForce 按加入序访问且回调内
    /// GetEnumPlayer/GetPlayerId 逐个正确；移除后再枚举少一位
    #[test]
    fn add_dedup_forforce_order() {
        let it = load(
            "
globals
force f = null
integer visits = 0
string log = \"\"
boolean in3 = false
boolean in4 = false
endglobals
function Probe takes nothing returns nothing
    set visits = visits + 1
    set log = log + I2S(GetPlayerId(GetEnumPlayer()))
endfunction
function main takes nothing returns nothing
    set f = CreateForce()
    call ForceAddPlayer(f, Player(3))
    call ForceAddPlayer(f, Player(5))
    call ForceAddPlayer(f, Player(3))
    set in3 = IsPlayerInForce(Player(3), f)
    set in4 = IsPlayerInForce(Player(4), f)
    call ForForce(f, function Probe)
    call ForceRemovePlayer(f, Player(3))
    call ForForce(f, function Probe)
endfunction",
        );
        assert_eq!(
            it.global("in3"),
            Some(&Value::Bool(true)),
            "在力内（去重不误伤）"
        );
        assert_eq!(it.global("in4"), Some(&Value::Bool(false)), "未加入的不在");
        assert_eq!(int(&it, "visits"), 3, "去重后 2 位 + 移除后 1 位");
        assert_eq!(
            it.global("log"),
            Some(&Value::Str("355".into())),
            "加入序访问，GetEnumPlayer→GetPlayerId 逐个正确"
        );
    }

    /// ForceEnumPlayers 全量 16 槽（含中立）；filter 经 Filter 绑定生效；
    /// Counted 变体收满即停，与 filter 可叠加
    #[test]
    fn enum_players_full_filter_counted() {
        let it = load(
            "
globals
force all = null
force low = null
force cnt = null
force cnt_low = null
integer all_n = 0
boolean low_has3 = false
boolean low_has4 = false
boolean cnt_has2 = false
boolean cnt_has3 = false
boolean cnt_low_has1 = false
boolean cnt_low_has2 = false
endglobals
function Count takes nothing returns nothing
    set all_n = all_n + 1
endfunction
function IsLow takes nothing returns boolean
    return GetPlayerId(GetEnumPlayer()) < 4
endfunction
function main takes nothing returns nothing
    set all = CreateForce()
    call ForceEnumPlayers(all, null)
    call ForForce(all, function Count)
    set low = CreateForce()
    call ForceEnumPlayers(low, Filter(function IsLow))
    set low_has3 = IsPlayerInForce(Player(3), low)
    set low_has4 = IsPlayerInForce(Player(4), low)
    set cnt = CreateForce()
    call ForceEnumPlayersCounted(cnt, null, 3)
    set cnt_has2 = IsPlayerInForce(Player(2), cnt)
    set cnt_has3 = IsPlayerInForce(Player(3), cnt)
    set cnt_low = CreateForce()
    call ForceEnumPlayersCounted(cnt_low, Filter(function IsLow), 2)
    set cnt_low_has1 = IsPlayerInForce(Player(1), cnt_low)
    set cnt_low_has2 = IsPlayerInForce(Player(2), cnt_low)
endfunction",
        );
        assert_eq!(int(&it, "all_n"), 16, "全量枚举 = 16 槽（含中立 12..15）");
        assert_eq!(
            it.global("low_has3"),
            Some(&Value::Bool(true)),
            "过滤器放行 3"
        );
        assert_eq!(
            it.global("low_has4"),
            Some(&Value::Bool(false)),
            "过滤器拦下 4"
        );
        assert_eq!(
            it.global("cnt_has2"),
            Some(&Value::Bool(true)),
            "Counted 收满 3 个：槽 0..2 在"
        );
        assert_eq!(
            it.global("cnt_has3"),
            Some(&Value::Bool(false)),
            "槽 3 不在"
        );
        assert_eq!(
            it.global("cnt_low_has1"),
            Some(&Value::Bool(true)),
            "filter+Counted 叠加：低槽前 2 位 = 0,1"
        );
        assert_eq!(it.global("cnt_low_has2"), Some(&Value::Bool(false)));
    }

    /// 过滤上下文：ForceEnumPlayers 的过滤回调内 GetFilterPlayer = 当前
    /// 候选槽（与 GetEnumPlayer 共栈——组域 GetFilterUnit 的同族补面）
    #[test]
    fn filter_callback_sees_players_via_get_filter_player() {
        let it = load(
            "
globals
force f = null
integer visits = 0
integer last_seen = -1
boolean first_was_zero = false
endglobals
function HighOnly takes nothing returns boolean
    set visits = visits + 1
    if visits == 1 then
        set first_was_zero = GetPlayerId(GetFilterPlayer()) == 0
    endif
    set last_seen = GetPlayerId(GetFilterPlayer())
    return GetPlayerId(GetFilterPlayer()) >= 14
endfunction
function main takes nothing returns nothing
    set f = CreateForce()
    call ForceEnumPlayers(f, Filter(function HighOnly))
endfunction",
        );
        assert_eq!(int(&it, "visits"), 16, "16 槽全部过筛");
        assert_eq!(
            it.global("first_was_zero"),
            Some(&Value::Bool(true)),
            "首候选 = 槽 0"
        );
        assert_eq!(int(&it, "last_seen"), 15, "末候选 = 槽 15（中立被动）");
    }

    /// ForForce 快照语义（回调里移除当前成员不影响本轮）+ 防御面：
    /// null 力/已销毁力空转；ForceClear 后空
    #[test]
    fn forforce_snapshot_and_defensive() {
        let it = load(
            "
globals
force f = null
integer visits = 0
integer revisits = 0
integer cleared_n = 0
endglobals
function Mutate takes nothing returns nothing
    set visits = visits + 1
    call ForceRemovePlayer(f, GetEnumPlayer())
endfunction
function Count takes nothing returns nothing
    set revisits = revisits + 1
endfunction
function main takes nothing returns nothing
    set f = CreateForce()
    call ForceAddPlayer(f, Player(0))
    call ForceAddPlayer(f, Player(1))
    call ForceAddPlayer(f, Player(2))
    call ForForce(f, function Mutate)
    call ForForce(f, function Count)
    call ForceAddPlayer(f, Player(5))
    call ForceClear(f)
    call ForForce(f, function Count)
    call ForForce(null, function Count)
    call DestroyForce(f)
    call ForForce(f, function Count)
    call ForceAddPlayer(null, Player(0))
endfunction",
        );
        assert_eq!(int(&it, "visits"), 3, "快照锁定：移除的成员本轮仍被访问");
        assert_eq!(
            int(&it, "revisits"),
            0,
            "清空/销毁/null 力一次都不枚举，不报错"
        );
        assert_eq!(int(&it, "cleared_n"), 0);
    }

    /// IsUnitInForce = 归属玩家在力内；null 单位 / 已移除单位 = false
    #[test]
    fn is_unit_in_force_by_owner() {
        let it = load(
            "
globals
force f = null
unit u3 = null
boolean hit = false
boolean miss = false
boolean null_unit = false
boolean removed = false
endglobals
function main takes nothing returns nothing
    set f = CreateForce()
    call ForceAddPlayer(f, Player(3))
    set u3 = CreateUnit(Player(3), 'hfoo', 0.0, 0.0, 0.0)
    set hit = IsUnitInForce(u3, f)
    set miss = IsUnitInForce(CreateUnit(Player(4), 'hfoo', 0.0, 0.0, 0.0), f)
    set null_unit = IsUnitInForce(null, f)
    call RemoveUnit(u3)
    set removed = IsUnitInForce(u3, f)
endfunction",
        );
        assert_eq!(it.global("hit"), Some(&Value::Bool(true)), "归属玩家在力内");
        assert_eq!(it.global("miss"), Some(&Value::Bool(false)));
        assert_eq!(it.global("null_unit"), Some(&Value::Bool(false)));
        assert_eq!(
            it.global("removed"),
            Some(&Value::Bool(false)),
            "已移除单位（查无归属）= false"
        );
    }
}
