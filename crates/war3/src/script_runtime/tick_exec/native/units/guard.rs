//! 单位创建/状态/订单 native·AI guard 域三原语（E-0278 增补（JGAP-EV）§Q6；2026-12-11 自 `units.rs` 外移）。

use super::*;

// ===== E-0278 增补（JGAP-EV）§Q6 消费（2026-12-07 JGAP-Q5-W）：
// FUN_6f892d20 AI guard 域高段三原语串接（站级转录承载） =====

impl TickExecCore {
    /// `FUN_6f892d20` 三体串接（thiscall ecx=unit；§Q6 直录）：guard 注册
    /// （FUN_6f893810）→能力订单记录旗走查 flag=0（FUN_6f6608c0 清旗支·
    /// E-0278 R529 定谳①域勘正＝订单记录域非单位可选旗域）→尾跳 guard
    /// 刷新（FUN_6f88e130）。
    pub(crate) fn recycle_guard_position_6f892d20(&mut self, unit: i32) {
        self.guard_register_6f893810(unit);
        self.guard_flags_walk_6f6608c0(unit, false);
        self.guard_refresh_6f88e130(unit);
    }

    /// `FUN_6f893810` guard 域注册面（edi=unit；逐句直录）。FUN_6f044150＝
    /// 句柄活性取体（e0269 补记六；产品先例 motion_supply 同形）＝容器首取。
    pub(crate) fn guard_register_6f893810(&mut self, unit: i32) {
        // ① unit vt+0xec owner 槽 getter→FUN_6f1c3330 槽→玩家对象
        //（产品承载＝owner 槽键；玩家记录＝guard_chains 键域）。
        let owner_slot = self.units.get(&unit).map(|r| r.owner);
        // ② `[玩家+0x2d4]` 掩码对：全 1（空）→无实体；否则 FUN_6f044150
        //   首取→esi（guard 实体）。
        let chain_head = owner_slot.and_then(|slot| {
            self.guard_chains
                .get(&slot)
                .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
                .and_then(|c| c.head)
        });
        // ③ FUN_6f6698f0(unit)→ebx 单位侧实体（深体未逐＝显式输入缺省 0；
        //   emu E9a：链空支 FUN_6f6698f0 仍命中＝读面与链空分立）。
        let unit_side = self.unit_side_entities.get(&unit).copied().unwrap_or(0);
        // ④ 双实体齐（test esi∧test ebx 双门）→FUN_6f89ea30(guard,unit) 注册
        //   站——登记面=站实参（门不过=零站 None）；⑤ `[ebx+0x34]&[ebx+0x30]`
        //   ≠全 1→FUN_6f044150 首取→非 0→FUN_6f8aa520(第二实体,unit) 站。
        let guard_head = if chain_head.is_some() && unit_side != 0 {
            chain_head
        } else {
            None
        };
        let second_head = if guard_head.is_some() {
            self.unit_side_subchains
                .get(&unit)
                .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
                .and_then(|c| c.head)
        } else {
            None
        };
        self.guard_registrations.push(GuardRegistrationRecord {
            unit,
            guard_head,
            second_head,
        });
    }

    /// `FUN_6f6608c0` 能力订单记录旗走查面（ecx=unit；栈参 flag；ret 4；§Q6＋
    /// E-0278 R529 定谳①承载域定谳＝勘正笔）。条目掩码对
    /// `[脚本体+0x1e0]&[+0x1dc]`＝产品 abilities 键集承载（链关＝空表≡零成员
    /// 零写站）；写站域＝`FUN_6f044150` 返回＝[脚本体+0x54]＝订单记录＝
    /// CAbility 族实例 +0x20 旗 bit1（`or dword ptr [esi+0x20],2` @0x6f6608ee／
    /// flag=0 支 `and ~2` @0x6f660936）——非单位可选旗域（与
    /// `UnitRecord::flags_20` 无机器 join·R529 定谳②c）；产品键控表
    /// （键=abilityId）＝条目域方向正确的产品简化承载。FUN_6f044150 迭代序
    /// 内部读数不可见＝键序（逐成员独立写站＝集合语义序无关）；「选区掩码
    /// 走查」旧命名源＝selection 误读链（R529 定谳②勘正）。
    pub(crate) fn guard_flags_walk_6f6608c0(&mut self, unit: i32, flag: bool) {
        let members: Vec<i32> = self
            .units
            .get(&unit)
            .map(|r| r.abilities.keys().copied().collect())
            .unwrap_or_default();
        for ab in &members {
            // `[订单记录+0x3c]≤0` 门（深体域沿留：缺省 0＝通过）；写站
            // （域=订单记录·R529 定谳①）：flag≠0→`or [订单记录+0x20],2`
            // @0x6f6608ee＋vt+0xc8；flag=0→`and ~2` @0x6f660936＋vt+0xc4。
            if let Some(rec) = self.units.get_mut(&unit) {
                let flag_cell = rec.ability_flags_20.entry(*ab).or_insert(0);
                if flag {
                    *flag_cell |= guard_bits::ABILITY_FLAG20_SELECT;
                } else {
                    *flag_cell &= !guard_bits::ABILITY_FLAG20_SELECT;
                }
            }
        }
        self.guard_flags_walks.push(GuardFlagsWalkRecord {
            unit,
            set: flag,
            members,
        });
    }

    /// `FUN_6f88e130` guard 刷新/中立招募面（esi=unit；逐句直录＋本窗补录
    /// 尾段十二槽广播循环）。深体站（FUN_6f88ca30/6f88cb10/6f898560/6f635580）
    /// ＝登记面承载。
    pub(crate) fn guard_refresh_6f88e130(&mut self, unit: i32) {
        let mut rec = GuardRefreshRecord {
            unit,
            early_exit: None,
            neutral_recruit_call: false,
            ability_hit: false,
            refresh_call: false,
            guard_notify_call: false,
            set_mark: false,
            set_flags_walk: false,
            broadcasts: Vec::new(),
        };
        // ① esi==0 门（产品解析门已过＝防御性承载）。
        let Some(unit_rec) = self.units.get(&unit) else {
            rec.early_exit = Some(0);
            self.guard_refreshes.push(rec);
            return;
        };
        let flags_5c = unit_rec.flags_5c;
        let class_bits = unit_rec.class_bits_248;
        let owner_slot = unit_rec.owner;
        // ② `[unit+0x5c]&0x100`（死亡/移除族位）→三门早退（0x6f88e228）。
        if flags_5c & guard_bits::FLAGS_5C_DEAD_REMOVED != 0 {
            rec.early_exit = Some(1);
            self.guard_refreshes.push(rec);
            return;
        }
        // ③ vt+0x114 返值 bit0x10→三门早退（vt 槽语义未证＝显式输入缺省
        //   false＝门通过，cheat_flags 先例形）。
        if self.vt114_flag10.get(&unit).copied().unwrap_or(false) {
            rec.early_exit = Some(2);
            self.guard_refreshes.push(rec);
            return;
        }
        // ④ owner==0xc∧`[unit+0x248]` bit4==0（非 SUMMONED）→FUN_6f88ca30 站
        //（中立守卫重挂域；e0327 D4 位域互证）。
        rec.neutral_recruit_call = owner_slot == guard_bits::NEUTRAL_SLOT
            && class_bits & guard_bits::CLASS_248_SUMMONED == 0;
        // ⑤ ebx=FUN_6f46f440(unit, FUN_6f5c6050(1,0,1,1))——键体未逐＝显式
        //   输入缺省 miss；产品消费面＝abilities 查重（域先例）。
        let guard_ability_key = self.guard_ability_key;
        rec.ability_hit = match guard_ability_key {
            Some(key) => self
                .units
                .get(&unit)
                .is_some_and(|r| r.abilities.contains_key(&key)),
            None => false,
        };
        // ⑥ ebx≠0→FUN_6f88cb10(unit) 站。
        rec.refresh_call = rec.ability_hit;
        // ⑦ owner→玩家→`[玩家+0x2d4]` 掩码对≠全 1→FUN_6f044150 非零→
        //   FUN_6f898560(guard,unit) 站。
        let guard_head = self
            .guard_chains
            .get(&owner_slot)
            .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
            .and_then(|c| c.head);
        rec.guard_notify_call = guard_head.is_some();
        if let Some(_head) = guard_head {
            // ⑧ `[unit+0x5c]&4==0`→`or 4`＋FUN_6f6608c0(unit,1)→早出口
            //（0x6f88e1ea）；bit4 已置→0x6f88e226 收尾（不置位不置旗）。
            if flags_5c & guard_bits::FLAGS_5C_RECYCLE_MARK == 0 {
                if let Some(r) = self.units.get_mut(&unit) {
                    r.flags_5c |= guard_bits::FLAGS_5C_RECYCLE_MARK;
                }
                rec.set_mark = true;
                rec.set_flags_walk = true;
                self.guard_refreshes.push(rec);
                self.guard_flags_walk_6f6608c0(unit, true);
                return;
            }
            self.guard_refreshes.push(rec);
            return;
        }
        // eb 支（0x6f88e1eb）：ebx≠0→十二槽广播循环（本窗补录尾段：
        // FUN_6f1c3330 槽→玩家→掩码对≠全 1→FUN_6f044150 非 0→
        // FUN_6f635580(unit;guard,1) 广播站；`inc edi; cmp 0xc; jl` 界）。
        if rec.ability_hit {
            for slot in 0..guard_bits::PLAYER_SLOT_LOOP_END {
                let head = self
                    .guard_chains
                    .get(&slot)
                    .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
                    .and_then(|c| c.head);
                if let Some(head) = head {
                    rec.broadcasts.push(head);
                }
            }
        }
        self.guard_refreshes.push(rec);
    }
}
