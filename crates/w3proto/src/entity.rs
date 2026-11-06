//! 实体词表：下行负载里实体与事件的公共词汇。
//!
//! [`EntityState`] 是快照/增量的记录单元（29 B），[`GameEvent`] 是随帧下发的
//! 对局事件——两者都由 w3server 按可见性过滤后编码，本 crate 只定义形状。

use crate::EntityId;

/// 实体类别（v0 简化集；完整 rawcode 对象系统在 objdata 合并后接入）
/// `Ord` 只服务渲染端美术表的稳定排序，不影响线上编码；`Hash` 服务
/// 渲染端内容寻址缓存键（R3 impostor），同样不进线上编码
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EntityKind {
    Ancient,
    Hero,
    Melee,
    /// JASS CreateUnit 落世界的摆件（桥接 v0）：不动不打，占位进快照
    Script,
}

impl EntityKind {
    pub(crate) fn tag(self) -> u8 {
        match self {
            EntityKind::Ancient => 1,
            EntityKind::Hero => 2,
            EntityKind::Melee => 3,
            EntityKind::Script => 4,
        }
    }
    pub(crate) fn from_tag(t: u8) -> Option<Self> {
        Some(match t {
            1 => EntityKind::Ancient,
            2 => EntityKind::Hero,
            3 => EntityKind::Melee,
            4 => EntityKind::Script,
            _ => return None,
        })
    }
}

/// 单位动作码（R3）：服务器从世界状态推导，客户端据此切动画——
/// 「这个单位现在该放哪个动作」是推演状态，**必须来自服务器**
/// （ART3D §5：客户端不自推）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActionCode {
    #[default]
    Stand = 0,
    Walk = 1,
    Attack = 2,
    Cast = 3,
}

impl ActionCode {
    pub(crate) fn from_tag(t: u8) -> Option<Self> {
        Some(match t {
            0 => Self::Stand,
            1 => Self::Walk,
            2 => Self::Attack,
            3 => Self::Cast,
            _ => return None,
        })
    }
}

/// 朝向桶数（22.5°/桶；0 = +X，逆时针为正——与 ClientView 世界坐标一致）
pub const FACING_BUCKETS: u8 = 16;
/// 「本帧无新朝向」哨兵：静止/无目标的单位保持客户端上次朝向——
/// 朝向连续性是表现层自由度（§5.6 表观预测精神），服务器不替客户端记
pub const FACING_KEEP: u8 = 255;

/// 16 桶朝向量化：纯比较 + 乘法（tan 常数），零超越函数——§5.5 纪律
/// 对投影层同样成立，w3sim/w3server 都能直接用
pub fn facing_bucket(dx: f32, dy: f32) -> u8 {
    if dx == 0.0 && dy == 0.0 {
        return 0;
    }
    // 桶锚定在轴上：桶 k 覆盖 [22.5k, 22.5(k+1))；每象限从自己的首轴起算
    // （Q1 从 +X、Q2 从 +Y、Q3 从 −X、Q4 从 −Y），三比较按 tan(22.5/45/67.5)
    const T22: f32 = 0.4142;
    const T45: f32 = 1.0;
    const T67: f32 = 2.4142;
    // 对边/邻边（即 tan）落段：0..3（邻边为零 → 3）
    let q = |opp: f32, adj: f32| {
        if adj <= 0.0 {
            return 3;
        }
        let t = opp / adj;
        if t < T22 {
            0
        } else if t < T45 {
            1
        } else if t < T67 {
            2
        } else {
            3
        }
    };
    // 轴上的精确捷径：90° 恰是 4 桶的起点（区间约定 [22.5k, 22.5(k+1))），
    // 而象限分支按严格符号分界——dx==0 必须归 +Y 侧才落 4 桶
    if dy == 0.0 {
        return if dx > 0.0 { 0 } else { 8 };
    }
    if dx == 0.0 {
        return if dy > 0.0 { 4 } else { 12 };
    }
    let (ax, ay) = (dx.abs(), dy.abs());
    match (dx >= 0.0, dy >= 0.0) {
        (true, true) => q(ay, ax),
        (false, true) => 4 + q(ax, ay),
        (false, false) => 8 + q(ay, ax),
        (true, false) => 12 + q(ax, ay),
    }
}

/// 快照中的一条实体状态（已过滤：只有该玩家可见的实体）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityState {
    pub id: EntityId,
    pub kind: EntityKind,
    /// 0 = 西侧队，1 = 东侧队（v0 二阵营）
    pub team: u8,
    pub x: i16,
    pub y: i16,
    pub hp: u32,
    pub max_hp: u32,
    /// 法力（3.14 协议扩展）：**动态逐帧状态**——与静态的 rawcode（131 刀
    /// 旁路 `EntityTypes` 一次下发）正相反，按 §5 纪律进本记录随帧走。
    /// 世界侧 f32（回复累加器）→ u32 量化取 floor（游戏显示口径）
    pub mana: u32,
    /// 法力上限（definition.max_mana 同口径量化；无蓝单位 0/0）
    pub max_mana: u32,
    /// 迷雾残影：true = 这不是实况，而是**最后一次实见时的冻结状态**。
    ///
    /// 原版语义里建筑走出视野后客户端保留"最后所见"的残影——在服务端权威架构下，
    /// 这份记忆由服务器持有并下发（客户端不自己记，防止本地推演出隐藏状态）。
    /// 残影期间服务器**不得刷新它的任何字段**：刷新即泄漏
    /// （等于告诉你雾里那个建筑现在的状态）。实体重新被照亮时以实况（false）覆盖。
    pub ghost: bool,
    /// 幻象标记（幻象切片④，勘察 5e6e74d）：true = 这单位是复制核
    /// （244）造出的镜像（`w3sim::Entity::illusion` 直读）。客户端表现层
    /// 据此半透明渲染（DotA 观感）；**语义与 [`Self::ghost`] 正交**——
    /// 那是迷雾建筑冻结残影位（"这不是实况"），本位是实况属性
    /// （"这个实况是镜像"）
    pub illusion: bool,
    /// 当前动作（R3）：服务器推导，客户端切动画的唯一依据
    pub action: ActionCode,
    /// 朝向桶（0..15；[`FACING_KEEP`] = 保持上次——静止单位的朝向
    /// 连续性归客户端表现层）
    pub facing: u8,
}

/// 对局事件（同样按可见性过滤后下发）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    Damage {
        source: EntityId,
        target: EntityId,
        amount: u32,
    },
    Died {
        unit: EntityId,
        killer: Option<EntityId>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 16 桶量化：轴向/对角/中间带各验一档，象限环绕闭合
    /// 测试里用 sin/cos 造已知角度的向量——与渲染层同一先例放行（本函数
    /// 本体是纯比较算术，被测对象不带超越函数）
    #[allow(clippy::disallowed_methods)]
    #[test]
    fn facing_bucket_axes_and_wrap() {
        let b = |deg: f32| {
            let r = deg.to_radians();
            facing_bucket(r.cos(), r.sin())
        };
        assert_eq!(b(0.0), 0, "+X");
        assert_eq!(b(90.0), 4, "+Y");
        assert_eq!(b(180.0), 8, "−X");
        assert_eq!(b(270.0), 12, "−Y");
        assert_eq!(b(45.0), 2, "+X+Y 对角");
        assert_eq!(b(135.0), 6, "−X+Y 对角");
        assert_eq!(b(30.0), 1, "30° 落 1 桶（桶界在 22.5 的倍数上）");
        assert_eq!(b(338.0), 15, "-Y→+X 末桶闭合");
        // 零向量（静止单位不由此函数处理，但须确定不 panic）
        assert_eq!(facing_bucket(0.0, 0.0), 0);
    }

    /// KEEP 合并语义：255 不覆盖旧朝向；首见按 0；显式新桶正常覆盖
    #[test]
    fn facing_keep_preserves_client_rotation() {
        use crate::frame::apply_snapshot;
        let st = |facing: u8| EntityState {
            id: 1,
            kind: EntityKind::Melee,
            team: 0,
            x: 0,
            y: 0,
            hp: 1,
            max_hp: 1,
            mana: 0,
            max_mana: 0,
            ghost: false,
            illusion: false,
            action: ActionCode::Walk,
            facing,
        };
        let mut view = std::collections::BTreeMap::new();
        apply_snapshot(
            &mut view,
            &crate::frame::Snapshot {
                tick: 0,
                entities: vec![st(3)],
                events: vec![],
            },
        );
        assert_eq!(view[&1].facing, 3, "显式桶直接落");
        apply_snapshot(
            &mut view,
            &crate::frame::Snapshot {
                tick: 1,
                entities: vec![st(FACING_KEEP)],
                events: vec![],
            },
        );
        assert_eq!(view[&1].facing, 3, "KEEP 不覆盖上次朝向");
        view.remove(&1);
        apply_snapshot(
            &mut view,
            &crate::frame::Snapshot {
                tick: 2,
                entities: vec![st(FACING_KEEP)],
                events: vec![],
            },
        );
        assert_eq!(view[&1].facing, 0, "首见 KEEP 按 0");
    }
}
