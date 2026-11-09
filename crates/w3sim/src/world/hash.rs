//! 确定性哈希 —— 从 [`super::World`] 拆出（§4.1 体量门禁）。
//!
//! 覆盖面**包含待执行意图**（`goal` / `attack` / `windup`）：只比位置与血量的
//! 话，一条打错目标的命令在下一次挥击前哈希完全相同，录像校验会放过它。
//! 战斗 v1 起还覆盖：每实体攻击时序画像（profile）与出手进行中（windup）、
//! 全部在飞弹道（发射序逐条，位置/速度/伤害全进——弹道是可观测世界状态）。
//!
//! **新增实体/世界字段时必须同步加进这里**，否则"哈希一致"就不再等于
//! "世界一致"（历史先例：隐身位、windup/弹道均在落地同刀入哈希）。

use super::World;

pub(crate) fn hash_of(world: &World) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325; // FNV-1a 64
    let feed = |b: u8, h: &mut u64| {
        *h ^= b as u64;
        *h = h.wrapping_mul(0x100000001b3);
    };
    for b in world.tick.to_le_bytes() {
        feed(b, &mut h);
    }
    for b in world.next_id.to_le_bytes() {
        feed(b, &mut h);
    }
    for b in world.next_projectile_seq.to_le_bytes() {
        feed(b, &mut h);
    }
    feed(world.winner.unwrap_or(255), &mut h);
    // 昼夜钟位（昼夜时钟刀）：雾视野的消费输入、脚本跳变是模拟输入
    for b in world.time_of_day.to_bits().to_le_bytes() {
        feed(b, &mut h);
    }
    // 夜型回复登记（158 刀）：BTreeSet 迭代序 = id 序（确定性）
    feed(world.night_regen.len() as u8, &mut h);
    for id in &world.night_regen {
        for b in id.to_le_bytes() {
            feed(b, &mut h);
        }
    }
    // 破坏物（G2）：种子表是静态输入——表长入列防「同死集不同图」误等；
    // 可变状态只有死亡位，折叠死亡 id 有序集（BTreeSet = id 序确定性）。
    // 5198 条静态数据不逐 tick 全喂（§5.5 成本纪律）
    for b in (world.destructibles.len() as u32).to_le_bytes() {
        feed(b, &mut h);
    }
    feed(world.destruct_dead.len() as u8, &mut h);
    for id in &world.destruct_dead {
        for b in id.to_le_bytes() {
            feed(b, &mut h);
        }
    }
    // 脚本出生破坏物（CreateDestructable 族 v1）：动态输入不是静态数据
    // ——born 集逐条全喂（条目通常个位数；只喂 id 会放过「同 id 不同
    // 型/位」的出生差）。死亡照常走 destruct_dead——born 只证「生过」，
    // 生死全周期由两集联合刻画
    feed(world.destruct_born.len() as u8, &mut h);
    for id in &world.destruct_born {
        for b in id.to_le_bytes() {
            feed(b, &mut h);
        }
        if let Some(d) = world.destructibles.get(*id as usize) {
            for b in d.kind {
                feed(b, &mut h);
            }
            for b in d.variation.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in d.x.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
            for b in d.y.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
            for b in d.z.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
            for b in d.hp.to_le_bytes() {
                feed(b, &mut h);
            }
            feed(d.alive as u8, &mut h);
            feed(d.blocks_path as u8, &mut h);
            feed(d.is_tree as u8, &mut h);
        }
    }
    // 渐回表（渐回真值窗）：模拟输入——BTreeMap id 序逐条全喂
    // （ticks_left/per_tick 都是世界状态）
    feed(world.heal_over_time.len() as u8, &mut h);
    for (&id, hot) in &world.heal_over_time {
        for b in id.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in hot.ticks_left.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in hot.per_tick.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
    }

    // 死亡快照账 + 重生台账（G6 复活链 sim 腿）：id 序逐条；快照只折
    // 挪尸钩可变的坐标（其余字段在死亡拍已由实体哈希覆盖——重复折
    // 无信息增量）；台账另折剩余 tick（决定复活时刻的世界状态）
    feed(world.death_snapshots.len() as u8, &mut h);
    for (&id, snap) in &world.death_snapshots {
        for b in id.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in snap.x.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in snap.y.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
    }
    feed(world.reincarnations.len() as u8, &mut h);
    for (&id, (snap, remaining)) in &world.reincarnations {
        for b in id.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in snap.x.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in snap.y.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in remaining.to_le_bytes() {
            feed(b, &mut h);
        }
    }
    // 施法画像表（3.3）：模拟输入——键排序后入列（HashMap 迭代序不是
    // 确定性契约，排序后才是世界的确定函数）
    let mut profiles: Vec<_> = world.spell_profiles.iter().collect();
    profiles.sort_by_key(|(k, _)| **k);
    for (&(ability, level), prof) in &profiles {
        for b in ability.to_le_bytes() {
            feed(b, &mut h);
        }
        feed(level, &mut h);
        for b in prof.cast_point.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in prof.mana_cost.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in prof.cooldown.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in prof.range.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in prof.targets.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in prof.area.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
    }
    // buff 画像表（3.11c）：同上排序入列；效果表逐条（码 + 双轨时长）。
    // 入列序 = 注入序——桥逐级注入的顺序确定，无须再排
    let mut buff_profiles: Vec<_> = world.buff_profiles.iter().collect();
    buff_profiles.sort_by_key(|(k, _)| **k);
    for (&(ability, level), effects) in &buff_profiles {
        for b in ability.to_le_bytes() {
            feed(b, &mut h);
        }
        feed(level, &mut h);
        for eff in effects.iter() {
            for b in eff.buff.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in eff.normal_ticks.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in eff.hero_ticks.to_le_bytes() {
                feed(b, &mut h);
            }
        }
    }
    for e in &world.entities {
        for b in e.id.to_le_bytes() {
            feed(b, &mut h);
        }
        feed(e.kind.tag() as u8, &mut h);
        if let Some(definition) = e.unit_definition {
            for byte in definition.hash().to_le_bytes() {
                feed(byte, &mut h);
            }
        }
        feed(e.team, &mut h);
        feed(u8::from(e.invulnerable), &mut h);
        // 隐身位也进哈希：它改变"谁能看见谁"，语义字段漏掉 = 哈希失真。
        // 重隐倒计时同进（3.8）：破隐窗口是世界可观测状态——两个"此刻
        // 都可见"的世界一个将重隐一个不重隐，不能哈希一致
        feed(u8::from(e.invisible), &mut h);
        // 幻象态（复制核刀）：标记 + 寿命/吸收率（决定存在性与伤害
        // 演化，可观测）
        feed(u8::from(e.illusion), &mut h);
        // Option<u32> 折叠：None→0、Some(l)→l+1（0/1 不歧义）；f32 吸收率
        // 按位折叠（乘数哈希可分性，attack_speed_bonus 同款口径）
        let illus_bucket: u8 = match e.illus_life {
            None => 0,
            Some(l) => ((l + 1).min(255)) as u8,
        };
        feed(illus_bucket, &mut h);
        feed((e.illus_dmg_mult.to_bits() & 0xFF) as u8, &mut h);
        // 变形态（勘察切片③）：定义换装本身经上面 unit_definition.hash()
        // 可分；寿命是决定回归时刻的演化状态（recloak 同纪律）
        let morph_bucket: u8 = match e.morph {
            None => 0,
            Some(m) => ((m.remaining + 1).min(255)) as u8,
        };
        feed(morph_bucket, &mut h);
        for b in e.recloak.unwrap_or(0).to_le_bytes() {
            feed(b, &mut h);
        }
        feed(u8::from(e.recloak.is_some()), &mut h);
        for b in e.hp.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.life_offset.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.owner.unwrap_or(u8::MAX).to_le_bytes() {
            feed(b, &mut h);
        }
        // HP 回复小数累加器（96 刀 regen 拍）：决定未来血量的演化状态——
        // 两个"此刻同血"的世界一个将先回满一个不回，不能哈希一致
        for b in e.regen_acc.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.x.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.y.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.cooldown.to_le_bytes() {
            feed(b, &mut h);
        }
        // 后摇剩余（v2）：站桩窗属战斗态——历史先例（windup/弹道）同款
        for b in e.backswing.to_le_bytes() {
            feed(b, &mut h);
        }
        // 攻击时序画像：时序不同的世界不得"哈希一致"（同 UnitDefinition 之理）
        for byte in e.profile.hash().to_le_bytes() {
            feed(byte, &mut h);
        }
        // 施法三态（3.3）：法力/进行中施法/技能冷却——模拟输入纪律，
        // 历史先例（隐身位、windup）同款：落地同刀入哈希
        for b in e.mana.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        match e.cast {
            None => feed(0, &mut h),
            Some(c) => {
                feed(1, &mut h);
                for b in c.ability.to_le_bytes() {
                    feed(b, &mut h);
                }
                feed(c.level, &mut h);
                match c.target {
                    None => feed(0, &mut h),
                    Some(t) => {
                        feed(1, &mut h);
                        for b in t.to_le_bytes() {
                            feed(b, &mut h);
                        }
                    }
                }
                for b in c.x.to_bits().to_le_bytes() {
                    feed(b, &mut h);
                }
                for b in c.y.to_bits().to_le_bytes() {
                    feed(b, &mut h);
                }
                for b in c.remaining.to_le_bytes() {
                    feed(b, &mut h);
                }
            }
        }
        for &(ability, remaining) in &e.ability_cds {
            for b in ability.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in remaining.to_le_bytes() {
                feed(b, &mut h);
            }
        }
        // 在身 buff（3.11c）：入列序 = 首挂序（施加序确定）。buff 在身
        // 改变单位可行动性（眩晕门控），语义字段漏掉 = 哈希失真
        for &(code, remaining) in &e.buffs {
            for b in code.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in remaining.to_le_bytes() {
                feed(b, &mut h);
            }
        }
        // 隐身源侧面表（110 刀）：决定未来隐身态演化（invisible 本身已
        // 在哈希——此表区分"为何隐"，过期收口的输入）
        for &code in &e.invis_buffs {
            for b in code.to_le_bytes() {
                feed(b, &mut h);
            }
        }
        // 减速态（减速效果码刀 + 107 攻速侧）：改变移动/攻击能力的
        // 可观测状态——两个"此刻同位"的世界一个将先到终点一个不回，
        // 不能哈希一致（攻速面 None 与 Some 靠标签区分）
        match e.slow {
            None => feed(0, &mut h),
            Some((factor, attack, remaining)) => {
                feed(1, &mut h);
                for b in factor.to_bits().to_le_bytes() {
                    feed(b, &mut h);
                }
                match attack {
                    None => feed(0, &mut h),
                    Some(a) => {
                        feed(1, &mut h);
                        for b in a.to_bits().to_le_bytes() {
                            feed(b, &mut h);
                        }
                    }
                }
                for b in remaining.to_le_bytes() {
                    feed(b, &mut h);
                }
            }
        }
        // 正向移速加成（第一百八十六刀）：与 slow 同为"移动能力"的
        // 可观测状态——0 与正值必须哈希可分（未接线单位保持 0.0，
        // 旧检查点语义不变）
        for b in e.speed_bonus.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        // 装备属性加成镜像（第一百八十九刀）：定义里的数值已折入（故定义
        // 哈希覆盖了「此刻的数值」），但镜像量决定**卸下后**回退到哪——
        // 同一份定义配不同镜像的世界不是同一个世界（speed_bonus 同款纪律）
        for b in e.equip_stat.damage.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.equip_stat.armor.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.equip_stat.max_hp.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.equip_stat.max_mana.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        // 装备属性**实际折入量**（189 刀尾刀）：与请求量镜像配对存在——
        // 上限钳位时两者不等（请求 −600 / 实际 −499），此时「此刻数值」
        // 与「卸下后落到哪」由实际量决定，必须单独进哈希（否则两个
        // 卸装后不同的世界会哈希同价）。四族整份喂入：饱和加法与浮点
        // 往返都可能让某项与请求量差一个 ulp，不挑字段
        for b in e.equip_applied.damage.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.equip_applied.armor.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.equip_applied.max_hp.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in e.equip_applied.max_mana.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        // 装备攻速加成（第一百九十二刀）：出手节奏的输入——同一份定义配
        // 不同 IAS 的世界下一击间隔不同，不能哈希一致（移速加成同款）
        for b in e.attack_speed_bonus.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        // goal：0 = 无目标，1 = 有目标（标签必须进哈希，否则 None 与 (0.0,0.0) 同价）
        match e.goal {
            None => feed(0, &mut h),
            Some((gx, gy)) => {
                feed(1, &mut h);
                for b in gx.to_bits().to_le_bytes() {
                    feed(b, &mut h);
                }
                for b in gy.to_bits().to_le_bytes() {
                    feed(b, &mut h);
                }
            }
        }
        // attack：同上，None 与 id 0 必须可区分
        match e.attack {
            None => feed(0, &mut h),
            Some(t) => {
                feed(1, &mut h);
                for b in t.to_le_bytes() {
                    feed(b, &mut h);
                }
            }
        }
        // windup：待执行意图（标签 + 目标 + 剩余；None 与 (id 0, 0) 必须可区分）。
        // 目标域 Unit 路径与旧 EntityId 编码逐位相同（基线零漂移）；Tree
        // 路径附加 tag byte（弹道折叠同款口径）
        match e.windup {
            None => feed(0, &mut h),
            Some(w) => {
                feed(1, &mut h);
                match w.target {
                    crate::entity::TargetRef::Unit(t) => {
                        for b in t.to_le_bytes() {
                            feed(b, &mut h);
                        }
                    }
                    crate::entity::TargetRef::Tree(d) => {
                        for b in d.to_le_bytes() {
                            feed(b, &mut h);
                        }
                        feed(0xFF, &mut h);
                    }
                }
                for b in w.remaining.to_le_bytes() {
                    feed(b, &mut h);
                }
            }
        }
        // attack-move 姿态位：改变"谁会打谁"，语义字段漏掉 = 哈希失真
        feed(u8::from(e.auto_acquire), &mut h);
        // 保持姿态（H 键）：锚位有无可观测演化（有 = 决策臂走射程内采集）
        match e.hold {
            None => feed(0, &mut h),
            Some(_) => feed(1, &mut h),
        }
        // 巡逻（P 键）：锚位有无可观测演化（有 = 到达拍折返行为不同）
        match e.patrol {
            None => feed(0, &mut h),
            Some(_) => feed(1, &mut h),
        }
        // Shift 指令队列（ADR-0017 分刀 1）：待执行意图是可观测演化态——
        // 两个"此刻同位"的世界一个下一步走移动一个下一步施法，不能哈希
        // 一致。入列序确定（队尾 push/队首 pop）；深度上限 32 < 255 单字节
        // 装得下。扁平载荷逐字段进（tag/槽位/级/点），goal/attack 同款
        // 标签纪律：坐标按位（NaN 位型可分）、id 原值
        feed(e.order_queue.len() as u8, &mut h);
        for q in &e.order_queue {
            feed(q.tag, &mut h);
            for b in q.unit.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in q.a.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in q.b.to_le_bytes() {
                feed(b, &mut h);
            }
            for b in q.c.to_le_bytes() {
                feed(b, &mut h);
            }
            feed(q.level, &mut h);
            for b in q.x.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
            for b in q.y.to_bits().to_le_bytes() {
                feed(b, &mut h);
            }
        }
    }
    for p in &world.projectiles {
        for b in p.seq.to_le_bytes() {
            feed(b, &mut h);
        }
        for b in p.source.to_le_bytes() {
            feed(b, &mut h);
        }
        // 目标域（G2 攻击目标臂）：Unit 路径与旧 EntityId 编码**逐位相同**
        // ——既有单位弹道哈希基线零漂移；Tree 路径在 id 后附加 1 字节 tag
        // 区分两 id 空间（TargetRef 域 doc 同款口径）
        match p.target {
            crate::entity::TargetRef::Unit(t) => {
                for b in t.to_le_bytes() {
                    feed(b, &mut h);
                }
            }
            crate::entity::TargetRef::Tree(d) => {
                for b in d.to_le_bytes() {
                    feed(b, &mut h);
                }
                feed(0xFF, &mut h);
            }
        }
        for b in p.x.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in p.y.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in p.speed.to_bits().to_le_bytes() {
            feed(b, &mut h);
        }
        for b in p.damage.to_le_bytes() {
            feed(b, &mut h);
        }
        feed(p.attack_type.tag() as u8, &mut h);
    }
    h
}
