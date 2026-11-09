//! 破坏物世界实体（轨道⑪ G2，GAMEPLAY.md 刀表）：doo 放置种子进世界
//! ——静态表 + KillDestructable 死亡迁移 + 寻路占格联动。
//!
//! # 与单位实体的分界
//!
//! 树不 tick（无移动/无战斗循环、目标面归 G3+），不进 `entities`——
//! 独立 id 空间：**doo 种子序 = Vec 索引 = 世界 id**（文件序是地图字节序
//! 的确定函数，id 分配无状态、双跑天然同序）。全部可变状态只有「死了
//! 没」——伤害链归 G3+ 余量，G2 只有整杀。哈希侧折叠死亡 id 有序集
//! （见 hash.rs），5198 条静态数据不逐 tick 喂（§5.5 成本纪律）。
//!
//! # 寻路占格（DotA wpm 对拍实证——结论锁在桥侧 destructs_corpus）
//!
//! **wpm 不承载树格**（DotA 实测 767/3676 = 20.9% 树格恰在 wpm 堵面，
//! 属地形重合非树占格）——树占格是破坏物本体语义。实现 = **对称格写**
//! ：种子期遮挡型（目录 walkable==0）按格计数并堵 arena 格；末遮挡
//! 迁出（kill）时翻回可走。格写只发生在树占/树死的格上——「树不生
//! 水域」是地图规约（病态图把树种在水上则杀树开一格水路，记档不特判
//! ）；`IsTerrainPathable` 的地形真值走 wpm 原值（sim 域
//! terrain_pathable），不经本联动。

use std::collections::HashMap;

use crate::EntityId;

/// 一个破坏物世界实体（静态属性 + 死亡位；位置/变体是 G3 渲染消费面）
#[derive(Debug, Clone, PartialEq)]
pub struct Destructible {
    /// 类型 4CC（DestructableData 行键——ATtr/NTtw 树族等）
    pub kind: [u8; 4],
    /// 模型变体（doo variation；G3 渲染选型）
    pub variation: i32,
    /// 世界坐标（doo 原值；z 为世界单位——07c88ce 勘误口径）
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// 实例生命（桥种子期从目录基值 × doo life 系数换算；**系数口径
    /// 假设档**：在册放置（真破坏物）life 恒 100（百分比口径满值——
    /// DotA 对拍实证），255 峰全属装饰物族不入种——REA/真机定案前记档）
    pub hp: i32,
    /// 存活位（KillDestructable 死亡迁移置 false；G2 无伤害半杀链）
    pub alive: bool,
    /// 是否遮挡寻路（目录 walkable==0）
    pub blocks_path: bool,
    /// 树族判据（目录 targType=="tree"——G3 物品目标面/渲染分族消费）
    pub is_tree: bool,
}

/// 种子载荷（桥侧解析产物：doo 条目 × 破坏物目录直读投影；world 不碰
/// objdata——数值搬运在桥，ItemCatalog 同款先例）
#[derive(Debug, Clone)]
pub struct DestructibleSeed {
    pub kind: [u8; 4],
    pub variation: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// 实例生命（桥已换算，正数）
    pub hp: i32,
    pub blocks_path: bool,
    pub is_tree: bool,
}

/// 每格活遮挡计数表类型（seed/kill 维护；只查不遍历，不入哈希——
/// 它是死亡集 + 静态表的派生量）
pub(crate) type Blockers = HashMap<(i32, i32), u32>;

impl super::World {
    /// 注入破坏物种子（doo 放置序 = id 序）。遮挡型逐格计数并堵格
    /// （已在堵面的格只累加计数）；组装链一次性调用，重复注入是测试面
    pub fn seed_destructibles(&mut self, seeds: impl IntoIterator<Item = DestructibleSeed>) {
        for s in seeds {
            if s.blocks_path {
                let key = self.arena.cell_of(s.x, s.y);
                *self.destruct_blockers.entry(key).or_insert(0) += 1;
                self.arena.block_cell(key.0, key.1);
            }
            self.destructibles.push(Destructible {
                kind: s.kind,
                variation: s.variation,
                x: s.x,
                y: s.y,
                z: s.z,
                hp: s.hp,
                alive: true,
                blocks_path: s.blocks_path,
                is_tree: s.is_tree,
            });
        }
    }

    /// 宿主驱动的攻树指令（普攻杀树，G2 攻击目标臂——`order_cast` 同款
    /// 入口形态；玩家 Order 变体/桥 VM 令族归第二段，等 playback 他窗
    /// 收口）。受理闸：下令单位存在 ∧ 存活 ∧ **Kind 为 Hero|Script**
    /// （Melee 小兵走 ai 自动索敌不含树、Ancient 建筑 A 树无效——假设
    /// 档：RTS 农民砍树是 Harvest 非攻击，DotA 无此需求）∧ 树 id 界内
    /// ∧ 存活。拒绝答 false 不改任何状态。
    ///
    /// 与 `attack` 互斥：设树臂即清单位臂（反向由 [`crate::Order`] 的
    /// execute 各显式令清两臂——orders.rs）。效果面与 `Order::Attack`
    /// 分支同款：清 goal/path/hold/auto_acquire；逼近走直线（Follow
    /// 同款 v0 语义——**带寻路的树逼近是余量假设档**，隔墙 A 树会停在
    /// 墙前；DotA 场景 A 树皆近树直线可达）。旧 windup 不清——combat
    /// 拍目标变更臂自动重起（单位 Attack 分支同款）
    pub fn order_attack_destructible(&mut self, unit: EntityId, destructible: u32) -> bool {
        let Some(i) = self
            .entities
            .iter()
            .position(|e| e.id == unit && e.is_alive())
        else {
            return false;
        };
        if !matches!(
            self.entities[i].kind,
            crate::Kind::Hero | crate::Kind::Script
        ) {
            return false;
        }
        if !self
            .destructibles
            .get(destructible as usize)
            .is_some_and(|d| d.alive)
        {
            return false;
        }
        let e = &mut self.entities[i];
        e.attack = None;
        e.attack_destructible = Some(destructible);
        e.goal = None;
        e.path.clear();
        e.hold = None;
        e.auto_acquire = false;
        true
    }

    /// KillDestructable 死亡迁移：hp=0/alive=false + 死亡集入册 + 末
    /// 遮挡迁出开格。重复杀/越界 id 幂等答 false（引擎对已毁树再杀无
    /// 定义，防御面如实拒绝）
    pub fn kill_destructible(&mut self, id: u32) -> bool {
        let Some(d) = self.destructibles.get_mut(id as usize) else {
            return false;
        };
        if !d.alive {
            return false;
        }
        d.alive = false;
        d.hp = 0;
        self.destruct_dead.insert(id);
        if d.blocks_path {
            let key = self.arena.cell_of(d.x, d.y);
            if let Some(n) = self.destruct_blockers.get_mut(&key) {
                *n -= 1;
                if *n == 0 {
                    self.destruct_blockers.remove(&key);
                    self.arena.open_cell(key.0, key.1);
                }
            }
        }
        true
    }

    /// 伤害半杀链（G3 续刀——G2「伤害链归 G3+ 余量」兑现）：hp 递减→
    /// ≤0 路由 [`Self::kill_destructible`] **单源**（死亡集/遮挡迁出/
    /// 308 死亡增量/317 born 哈希折叠自动随流）。死树/越界 id 幂等答
    /// false；amount≤0/非有限 no-op 如实 false。**量化口径假设档**：
    /// hp 整数量化（amount 四舍五入）——原版 life 实数且树无受伤事件
    /// 面，REA/真机定案前记档
    pub fn damage_destructible(&mut self, id: u32, amount: f32) -> bool {
        if !amount.is_finite() || amount <= 0.0 {
            return false;
        }
        match self.destructibles.get(id as usize) {
            Some(d) if d.alive => {}
            _ => return false,
        }
        let hp = self.destructibles[id as usize].hp - amount.round() as i32;
        if hp <= 0 {
            return self.kill_destructible(id);
        }
        self.destructibles[id as usize].hp = hp;
        true
    }

    /// 破坏物读面（GetWidgetLife/桥测试消费；id 越界 None）
    pub fn destructible(&self, id: u32) -> Option<&Destructible> {
        self.destructibles.get(id as usize)
    }

    /// 表长（观测面：桥/测试断言注入量）
    pub fn destructibles_len(&self) -> usize {
        self.destructibles.len()
    }

    /// 全表只读投影（破坏物下行视图构建消费面；种子序 = id 序）
    pub fn destructibles(&self) -> &[Destructible] {
        &self.destructibles
    }

    /// 已死亡 id 有序集只读投影（破坏物下行差分台账消费面——服务器每拍
    /// 拿它与逐连接「已告知」集做差，只报新死者）
    pub fn destruct_dead(&self) -> &std::collections::BTreeSet<u32> {
        &self.destruct_dead
    }

    /// 脚本建树（CreateDestructable 族 v1，G3 续刀）：动态出生追加表尾
    /// （id = 新 Vec 索引——VM 单线程逐拍调用序确定性）+ born 台账入册
    /// （下行差分与哈希折叠消费面）+ 遮挡对称格写（kill 同构互逆）。
    /// 返回世界 id
    pub fn spawn_destructible(&mut self, seed: DestructibleSeed) -> u32 {
        let id = self.destructibles.len() as u32;
        if seed.blocks_path {
            let key = self.arena.cell_of(seed.x, seed.y);
            *self.destruct_blockers.entry(key).or_insert(0) += 1;
            self.arena.block_cell(key.0, key.1);
        }
        self.destructibles.push(Destructible {
            kind: seed.kind,
            variation: seed.variation,
            x: seed.x,
            y: seed.y,
            z: seed.z,
            hp: seed.hp,
            alive: true,
            blocks_path: seed.blocks_path,
            is_tree: seed.is_tree,
        });
        self.destruct_born.insert(id);
        id
    }

    /// 脚本出生 id 有序集只读投影（破坏物下行差分台账消费面——与
    /// [`Self::destruct_dead`] 同构：服务器逐连接「已告知」集做差，只报
    /// 新生者；静态种子不入此集）
    pub fn destruct_born(&self) -> &std::collections::BTreeSet<u32> {
        &self.destruct_born
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Arena;

    /// 4×4 全可走小图：遮挡/开路的判据干净（无地形干扰）
    fn world4() -> super::super::World {
        super::super::World::empty(Arena::from_cells(4, 4, vec![1; 16]))
    }

    fn seed_at(w: &mut super::super::World, ids: &[&[u8; 4]], x: f32, y: f32, blocks: bool) {
        w.seed_destructibles(ids.iter().map(|&kind| DestructibleSeed {
            kind: *kind,
            variation: 0,
            x,
            y,
            z: 0.0,
            hp: 50,
            blocks_path: blocks,
            is_tree: true,
        }));
    }

    #[test]
    fn seed_index_is_world_id_and_kill_migrates() {
        let mut w = world4();
        seed_at(&mut w, &[b"ATtr", b"NTtw"], 100.0, 100.0, false);
        assert_eq!(w.destructibles_len(), 2);
        assert_eq!(w.destructible(0).map(|d| d.kind), Some(*b"ATtr"));
        assert_eq!(w.destructible(1).map(|d| d.kind), Some(*b"NTtw"));
        // 死亡迁移：hp=0/alive=false；重复杀与越界幂等 false
        assert!(w.kill_destructible(0));
        let d = w.destructible(0).unwrap();
        assert!(!d.alive && d.hp == 0);
        assert!(!w.kill_destructible(0), "重复杀幂等拒");
        assert!(!w.kill_destructible(9), "越界 id 幂等拒");
        assert!(w.destructible(1).unwrap().alive, "邻树不受连坐");
    }

    #[test]
    fn damage_reduces_hp_and_routes_death_through_kill_single_source() {
        let mut w = world4();
        seed_at(&mut w, &[b"ATtr", b"ATtr"], 100.0, 100.0, true);
        let (x, y) = (101.0, 101.0);
        assert!(!w.arena.walkable_at(x, y), "种子堵格");
        // 递减：50→45（四舍五入量化）；死树/越界/非正量如实 false
        assert!(w.damage_destructible(0, 5.0));
        assert_eq!(w.destructible(0).unwrap().hp, 45);
        assert!(!w.damage_destructible(0, 0.0), "零伤 no-op");
        assert!(!w.damage_destructible(0, -5.0), "负伤 no-op");
        assert!(!w.damage_destructible(9, 5.0), "越界 id 拒");
        assert!(!w.arena.walkable_at(x, y), "伤而不死格仍堵");
        // 致死路由杀树单源：hp=0/死亡集入册；同格邻树活 → 格仍堵
        assert!(w.damage_destructible(0, 45.5));
        let d = w.destructible(0).unwrap();
        assert!(!d.alive && d.hp == 0);
        assert!(w.destruct_dead().contains(&0), "死亡集入册（308 增量随流）");
        assert!(!w.arena.walkable_at(x, y), "邻树未死格仍堵");
        assert!(!w.damage_destructible(0, 5.0), "死树幂等拒");
        // 邻树大额一击致死同样走单源（饱和换算不 panic）；末遮挡迁出开格
        assert!(w.damage_destructible(1, 1.0e9));
        assert!(!w.destructible(1).unwrap().alive);
        assert!(w.arena.walkable_at(x, y), "末遮挡迁出开格");
    }

    #[test]
    fn blocker_gates_cell_until_last_kill() {
        let mut w = world4();
        // 两树同格（格 32 单位；(65,65) 与 (70,70) 同落格 (2,2)）
        seed_at(&mut w, &[b"ATtr", b"ATtr"], 65.0, 65.0, true);
        seed_at(&mut w, &[b"NTtw"], 70.0, 70.0, true);
        let (x, y) = (66.0, 66.0);
        assert!(!w.arena.walkable_at(x, y), "种子堵格");
        // 杀一棵：计数减不清零，格仍堵
        assert!(w.kill_destructible(0));
        assert!(!w.arena.walkable_at(x, y));
        // 最后一棵死：格开路
        assert!(w.kill_destructible(1));
        assert!(w.kill_destructible(2));
        assert!(w.arena.walkable_at(x, y), "末遮挡迁出开格");
        assert!(w.destruct_blockers.is_empty());
    }

    #[test]
    fn spawn_appends_id_and_records_born_ledger() {
        let mut w = world4();
        seed_at(&mut w, &[b"ATtr"], 100.0, 100.0, false);
        // 动态出生：id = 追加表尾（种子 1 条 → 新生 id 1）；born 台账只
        // 收动态（静态种子不入集）；字段全量落表
        let id = w.spawn_destructible(DestructibleSeed {
            kind: *b"B005",
            variation: 0,
            x: 70.0,
            y: 70.0,
            z: 0.0,
            hp: 50,
            blocks_path: true,
            is_tree: true,
        });
        assert_eq!(id, 1, "出生 id = 表尾索引");
        assert_eq!(w.destructibles_len(), 2);
        let d = w.destructible(1).unwrap();
        assert_eq!(
            (d.kind, d.hp, d.is_tree, d.blocks_path),
            (*b"B005", 50, true, true)
        );
        assert!(d.alive);
        assert_eq!(w.destruct_born().len(), 1, "born 台账恰收新生者");
        assert!(w.destruct_born().contains(&1));
        // 出生遮挡对称格写（kill 互逆）——格 (2,2)（70/32 取整）
        assert!(!w.arena.walkable_at(70.0, 70.0), "出生堵格");
        assert!(w.kill_destructible(id));
        assert!(w.arena.walkable_at(70.0, 70.0), "杀后开格");
        // 出生树死亡照常入死亡集（生死全周期两集联合刻画）
        assert!(w.destruct_dead().contains(&1));
    }

    #[test]
    fn born_spawn_changes_hash_even_at_equal_shape() {
        let mut a = world4();
        let mut b = world4();
        seed_at(&mut a, &[b"ATtr"], 100.0, 100.0, false);
        seed_at(&mut b, &[b"ATtr"], 100.0, 100.0, false);
        assert_eq!(a.hash(), b.hash(), "同种子同态哈希相等");
        // 只在 a 出生一棵：表长差 → 哈希必异
        a.spawn_destructible(DestructibleSeed {
            kind: *b"B005",
            variation: 0,
            x: 200.0,
            y: 200.0,
            z: 0.0,
            hp: 50,
            blocks_path: false,
            is_tree: true,
        });
        assert_ne!(a.hash(), b.hash(), "出生即异哈希");
        // 同长不同型出生（正确性补口主判据）：b 出生同位 NTtw——表长
        // 相同但 kind 折叠差异必须可见
        b.spawn_destructible(DestructibleSeed {
            kind: *b"NTtw",
            variation: 0,
            x: 200.0,
            y: 200.0,
            z: 0.0,
            hp: 50,
            blocks_path: false,
            is_tree: true,
        });
        assert_eq!(a.destructibles_len(), b.destructibles_len(), "同表长");
        assert_ne!(a.hash(), b.hash(), "同长不同型出生哈希必异");
    }

    #[test]
    fn open_cell_only_closes_what_a_tree_blocked() {
        let mut w = world4();
        // wpm 层堵（地形 0）+ 树：种子只累加计数（堵面已是堵）
        let mut cells = vec![1u8; 16];
        cells[0] = 0;
        w.arena = Arena::from_cells(4, 4, cells);
        seed_at(&mut w, &[b"ATtr"], 10.0, 10.0, true);
        assert!(!w.arena.walkable_at(10.0, 10.0));
        assert!(w.kill_destructible(0));
        // 末遮挡迁出翻回可走——树死开路语义（格写只发生在树占/树死的
        // 格上；「树不生水域」是地图规约，模块注释记档）
        assert!(w.arena.walkable_at(10.0, 10.0), "树死开格（含 wpm 重叠格）");
    }

    #[test]
    fn dead_set_folds_into_hash_not_static_table() {
        let build = || {
            let mut w = world4();
            seed_at(&mut w, &[b"ATtr", b"NTtw", b"ATtc"], 100.0, 100.0, false);
            w
        };
        // 同种子双跑同哈希（静态表是确定输入）
        let (a, b) = (build(), build());
        assert_eq!(
            super::super::hash::hash_of(&a),
            super::super::hash::hash_of(&b)
        );
        // 杀不同树 → 不同哈希（死亡集区分死 5 与死 7 的世界）
        let mut c = build();
        c.kill_destructible(0);
        let mut d = build();
        d.kill_destructible(1);
        assert_ne!(
            super::super::hash::hash_of(&c),
            super::super::hash::hash_of(&d)
        );
        // 静态表长参与：不同种子数不同哈希
        let mut e = world4();
        seed_at(&mut e, &[b"ATtr"], 100.0, 100.0, false);
        assert_ne!(
            super::super::hash::hash_of(&e),
            super::super::hash::hash_of(&build())
        );
    }

    /// 只读投影面（破坏物下行视图构建消费）：全表种子序、死亡集镜像
    #[test]
    fn read_face_projections() {
        let mut w = world4();
        seed_at(&mut w, &[b"ATtr", b"NTtw"], 100.0, 100.0, false);
        let table = w.destructibles();
        assert_eq!(table.len(), 2);
        assert_eq!(table[0].kind, *b"ATtr");
        assert_eq!(table[1].kind, *b"NTtw");
        assert!(w.destruct_dead().is_empty());
        assert!(w.kill_destructible(1));
        assert_eq!(w.destruct_dead().iter().copied().collect::<Vec<_>>(), [1]);
    }
}
