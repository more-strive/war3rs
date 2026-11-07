//! 迟到/重连玩家的补充消息补偿（第二百二十刀）：join/重连钩子
//! [`Match::reset_outbox`] 清按玩家差分缓存——191 刀的 `units_sent`
//! 漏进清理列表时，槽未连期间投毒的缓存让迟到者永不收到 PlayerUnits
//! （216 视觉冒烟实抓：迟到 12s 的人类座位 shops=18 到、units=0 不到
//! ——早到 bot 对照 units=15）。锁机制三段：缓存投毒 → reset（=
//! w3net sim.rs 连接钩子的 join 路径）→ 下一拍对新人重发。

use super::*;

/// 稳定列表 stub 泵：每拍同值（复刻酒馆交互代理群——出生后不动，
/// 列表稳定正是「缓存命中永不重发」的病根条件）
struct StableUnitsPump;

impl Pump for StableUnitsPump {
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        Vec::new()
    }
    fn player_units(&mut self) -> Vec<(PlayerId, Vec<EntityId>)> {
        vec![(0, vec![201, 264])]
    }
}

#[test]
fn late_joiner_gets_units_after_cache_poisoned() {
    let world = Arc::new(Mutex::new(World::empty(w3sim::Arena::from_cells(
        64,
        64,
        vec![1; 64 * 64],
    ))));
    let mut m = Match::new_scripted(world, Box::new(StableUnitsPump));
    // 槽 0 未连接期跑两拍：units_sent 已记「已发」（占位 outbox 里
    // 攒下的消息没人消费过——真实迟到场景正是如此）
    m.tick();
    m.tick();
    // 迟到连入：w3net join 路径钩子（清积压队列 + 差分缓存 + 重发
    // Welcome + 强制关键帧）
    m.reset_outbox(0);
    // 下一拍：稳定列表必须对迟到者重发（修复前：缓存命中 → 静默）
    m.tick();
    let msgs = m.drain(0);
    assert!(
        msgs.iter()
            .any(|x| matches!(x, ServerMsg::Welcome { player: 0, .. })),
        "reset 后 Welcome 应重发"
    );
    let units = msgs.iter().find_map(|x| match x {
        ServerMsg::PlayerUnits(p) => Some(p.units.clone()),
        _ => None,
    });
    assert_eq!(
        units.expect("迟到者应在 join 后的首拍收到 PlayerUnits"),
        vec![201, 264]
    );
}

/// 对照锁：已连接玩家的常规差分抑制不被本修复破坏（同值不重发——
/// 191 刀 player_units_sends_on_change_only 的语义保持）
#[test]
fn connected_player_still_gets_change_only_suppression() {
    let world = Arc::new(Mutex::new(World::empty(w3sim::Arena::from_cells(
        64,
        64,
        vec![1; 64 * 64],
    ))));
    let mut m = Match::new_scripted(world, Box::new(StableUnitsPump));
    m.tick();
    assert!(
        m.drain(0)
            .iter()
            .any(|x| matches!(x, ServerMsg::PlayerUnits(_))),
        "首拍应下列表"
    );
    // 同值第二拍：抑制（无 reset 就没有补偿重发）
    m.tick();
    assert!(
        !m.drain(0)
            .iter()
            .any(|x| matches!(x, ServerMsg::PlayerUnits(_))),
        "已连接者同值列表不该重发"
    );
}

/// 重连形全量重补（223 余量③收口）：与迟到形（上方：未消费 outbox 的
/// 缓存投毒）相对，重连是**首会话已消费**——最毒边在离线期列表演化后
/// **回稳**：units_sent 恰等于当前列表，差分判「无变化」静默（216 病根
/// 的重连变体）。锁：回稳静默证病根条件成立 → reset_outbox（=w3net
/// sim.rs 连接路径对玩家槽的重连钩子，同径）→ 下一拍整补全量
struct SharedUnitsPump {
    units: Arc<Mutex<Vec<EntityId>>>,
}

impl Pump for SharedUnitsPump {
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        Vec::new()
    }
    fn player_units(&mut self) -> Vec<(PlayerId, Vec<EntityId>)> {
        vec![(0, self.units.lock().unwrap().clone())]
    }
}

#[test]
fn reconnected_player_gets_full_units_refresh_after_list_reverts() {
    let world = Arc::new(Mutex::new(World::empty(w3sim::Arena::from_cells(
        64,
        64,
        vec![1; 64 * 64],
    ))));
    let units = Arc::new(Mutex::new(vec![201 as EntityId, 264]));
    let mut m = Match::new_scripted(
        world,
        Box::new(SharedUnitsPump {
            units: units.clone(),
        }),
    );
    // 首会话：列表已下发且客户端消费过（drain = 传输层取走）
    m.tick();
    assert!(
        m.drain(0)
            .iter()
            .any(|x| matches!(x, ServerMsg::PlayerUnits(_))),
        "首拍应下列表"
    );
    // 离线拍 1：列表演化（+300）——差分照发（发进空转 outbox，drain 消费）
    units.lock().unwrap().push(300);
    m.tick();
    assert!(
        m.drain(0)
            .iter()
            .any(|x| matches!(x, ServerMsg::PlayerUnits(_))),
        "列表变化应下发"
    );
    // 离线拍 2：列表回稳（300 离场）——与缓存不同，差分照发并刷新缓存
    units.lock().unwrap().pop();
    m.tick();
    assert!(
        m.drain(0)
            .iter()
            .any(|x| matches!(x, ServerMsg::PlayerUnits(_))),
        "列表回稳（相对上拍缓存）也是变化，应下发"
    );
    // 离线拍 3：回稳后同值——缓存 == 当前列表 → 静默（216 病根条件在此
    // 成立：若重连不清缓存，重连者永远收不到 PlayerUnits）
    m.tick();
    assert!(
        !m.drain(0)
            .iter()
            .any(|x| matches!(x, ServerMsg::PlayerUnits(_))),
        "回稳后同值列表差分应抑制"
    );
    // 重连：sim.rs 连接路径钩子（清积压 + 差分缓存 + 重发 Welcome +
    // 强制关键帧 + seq 归零）
    m.reset_outbox(0);
    // 下一拍：当前列表（回稳值）必须整补重发——全量替换而非增量
    m.tick();
    let msgs = m.drain(0);
    assert!(
        msgs.iter()
            .any(|x| matches!(x, ServerMsg::Welcome { player: 0, .. })),
        "重连应重发 Welcome"
    );
    let units = msgs.iter().find_map(|x| match x {
        ServerMsg::PlayerUnits(p) => Some(p.units.clone()),
        _ => None,
    });
    assert_eq!(
        units.expect("重连者应在钩子后的首拍整补 PlayerUnits"),
        vec![201, 264],
        "整补的是当前全量列表（回稳值），非增量"
    );
}
