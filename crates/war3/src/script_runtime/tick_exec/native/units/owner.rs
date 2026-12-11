//! 单位创建/状态/订单 native·ownership 写方转录（`FUN_6f67b5b0`；`impl TickExecCore` 分文件承载，
//! 2026-12-11 自 `units.rs` 外移）。

use super::*;

impl TickExecCore {
    /// ownership 写原语 FUN_6f67b5b0 体级转录（thiscall ECX=unit；栈参
    /// (new_slot, flag, flag3)——e0269 增补（JGAP-EV）Q4 逐站；asm 地址序
    /// 0x6f67b5b0..0x6f67babf）。①同主快路零副作用零登记（emu E6a）；跨主
    /// 走 ②–⑪ 站：门命中面与算子 delta 入 [`OwnerTransferRecord`]，callee
    /// 深体依赖接口沿留；终写 `[unit+0x58]`=新槽（emu E6b：人口对两次位级
    /// ＋终写）。
    pub(super) fn owner_transfer_6f67b5b0(
        &mut self,
        unit: i32,
        old_slot: i32,
        new_slot: i32,
        flag: i32,
        flag3: i32,
    ) {
        // ① 同主快路（0x6f67b5e3 `cmp esi,edi; je 0x6f67baae` 尾 epilogue）：
        // 零副作用零登记（emu E6a：零人口调用＋[unit+0x58] 保持）。
        if new_slot == old_slot {
            return;
        }
        // ② 双解析（0x6f67b5f5–612：FUN_6f1c3200 会话→FUN_6f1c3330 旧/新槽
        // →玩家对象）。产品=槽键读面；引擎 `[edi+0x268]` 无门直引面由包装门
        // 保证非空＝注记沿留（不建 null 臂）。
        let (base_type, flags_5c, class_bits) = match self.units.get(&unit) {
            Some(r) => (r.unit_id, r.flags_5c, r.class_bits_248),
            None => return,
        };
        let (flags_20, flags_64) = match self.unit_attrs.record(unit) {
            Some(r) => (r.flags_20, r.flags_64),
            None => (0, 0),
        };
        // ⑤′ 能力记录 +0xe0 型别顶替（0x6f67b6b3–6e2：FUN_6f61be20(1,0,1,1)
        // →FUN_6f46f440→vt+0x368 门≠0→[rec+0xe0]；vt 门=依赖接口沿留，命中
        // 面=显式输入）。仅 ⑥⑦⑧ 消费顶替型（⑤ 用基型）。
        let type_override = self.owner_transfer_type_override.get(&unit).copied();
        let food_type = type_override.unwrap_or(base_type);
        let (food_made, food_used) = self
            .unit_attrs
            .type_data_of(food_type)
            .map(|t| (t.food_made, t.food_used))
            .unwrap_or((0, 0));
        // ③ USER 控制器门（0x6f67b619 `[新玩家+0x268]==0`→sete；读序同
        // GetPlayerController：players_state→session_controllers→缺省 5）。
        // FUN_6f03f7a0(unit+0x164,旗)+vt+0x98 臂=沿留。
        let attach_user_branch = self
            .map_host
            .players_state
            .get(&new_slot)
            .map(|r| r.controller)
            .or_else(|| self.map_host.session_controllers.get(&new_slot).copied())
            .unwrap_or(5)
            == 0;
        // ④ 选区支门（0x6f67b638：`[unit+0x20] bit0==0 ∧ [unit+0x5c]
        // bit0x100==0`→FUN_6f673200（ecx=0xd0004 选区事件键，edx=旧槽，栈
        // 0/1/1）→FUN_6f662bf0；否则 FUN_6f656750——两臂深体沿留）。
        let selection_reissue_branch = (flags_20 & 0x1) == 0 && (flags_5c & 0x100) == 0;
        // ⑤ 科技树对偶（0x6f67b66b–6b3：[unit+0x64] 位门两 else-if 对，
        // 基型=[unit+0x30]——bit8/bit0x10@旧主、bit1/bit2@新主；四 callee
        // FUN_6f23e630/6f249350/6f24d520/6f23ddd0 深体沿留）。
        let tech_release_bit8 = flags_64 & flags64::TECH_RELEASE_STRUCTURES != 0;
        let tech_release_bit10 = !tech_release_bit8 && flags_64 & flags64::TECH_RELEASE_ALT != 0;
        let tech_grant_bit1 = flags_64 & flags64::TECH_GRANT_STRUCTURES != 0;
        let tech_grant_bit2 = !tech_grant_bit1 && flags_64 & flags64::TECH_GRANT_ALT != 0;
        // ⑥⑦⑧ delta 面（位门→FUN_6f662900/6f662960 面；缺 type_data=0 同
        // GetUnitFoodMade/Used miss 面）。站随位必跑（delta 0 也登记）。
        let food_made_old_delta =
            (flags_64 & flags64::FOOD_MADE_OLD != 0).then_some(food_made.wrapping_neg());
        let food_used_old_delta =
            (flags_64 & flags64::FOOD_USED_OLD != 0).then_some(food_used.wrapping_neg());
        let food_used_new_delta = (flags_64 & flags64::FOOD_USED_NEW != 0).then_some(food_used);
        let food_made_new_delta = (flags_64 & flags64::FOOD_MADE_NEW != 0).then_some(food_made);
        // ⑥ 旧主 `[+0x80]` 格减＋`[+0x248]` 无符号 max 上限维护
        //（0x6f67b6e5–72f：FUN_6f039860/900 对＋cmp/jbe 门——32 位回绕）。
        if let Some(delta) = food_made_old_delta {
            let cell = self.player_food_made_cells.entry(old_slot).or_insert(0);
            *cell = cell.wrapping_add(delta);
            let new_cell = *cell;
            let cap = self.player_food_made_caps.entry(old_slot).or_insert(0);
            if (new_cell as u32) > (*cap as u32) {
                *cap = new_cell;
            }
        }
        // ⑦ 人口转移（0x6f67b732/74f：FUN_6f662960→neg→FUN_6f23dac0 面=
        // adjust_player_food_used——e0327 D4.2 同原语互证；emu E6b 位级）。
        if let Some(delta) = food_used_old_delta {
            self.adjust_player_food_used(old_slot, delta);
        }
        if let Some(delta) = food_used_new_delta {
            self.adjust_player_food_used(new_slot, delta);
        }
        // ⑧ 新主 `[+0x80]` 格加＋上限维护（0x6f67b76f–7b4，同⑥形）。
        if let Some(delta) = food_made_new_delta {
            let cell = self.player_food_made_cells.entry(new_slot).or_insert(0);
            *cell = cell.wrapping_add(delta);
            let new_cell = *cell;
            let cap = self.player_food_made_caps.entry(new_slot).or_insert(0);
            if (new_cell as u32) > (*cap as u32) {
                *cap = new_cell;
            }
        }
        // ⑨ 本机槽门（0x6f67b7b4/7bb：FUN_6f6ad4e0(unit) 沿留；
        // `[host+0x28]` u16==旧槽→[unit+0x248] bit0x10→FUN_6f67ff30(1)·
        // bit0x40→FUN_6f680380(1)——臂沿留，登记门面）。
        let local_slot_gate_hit = self.local_slot_host28 == Some(old_slot);
        let local_arm_bit10 = local_slot_gate_hit && (class_bits & 0x10 != 0);
        let local_arm_bit40 = local_slot_gate_hit && (class_bits & 0x40 != 0);
        // ⑪ 终写（0x6f67b842 `[unit+0x58]=新槽`；前站 FUN_6f66b670（flag3 门
        // =包装常数 1 恒命中，臂沿留）、后站 FUN_6f03ee00/6f03f620（+0x164
        // 双挂）、FUN_6f676620/6f6aa8e0、选区集双读+FUN_6f0528b0 f32 差+
        // FUN_6f653170（FUN_6f64d6f0/660 深体未取＝集值未钉，差不可算）、
        // FUN_6f1ccf30——全沿留）。深尾段（race 门/0x80000·0x40000 位站/
        // 0xd01a2 post/vt +0xb4·+0x194·+0x1cc 三站/尾链含 `[unit+0x5c]&~4`
        // 尾写）=整体依赖接口沿留；0xd01a2 记录结构（0x6f67ba40–ba6d）承载。
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.owner = new_slot;
        }
        self.owner_transfers.push(OwnerTransferRecord {
            unit,
            old_slot,
            new_slot,
            flag,
            flag3,
            attach_user_branch,
            selection_reissue_branch,
            tech_release_bit8,
            tech_release_bit10,
            tech_grant_bit1,
            tech_grant_bit2,
            type_override,
            food_made_old_delta,
            food_made_new_delta,
            food_used_old_delta,
            food_used_new_delta,
            local_slot_gate_hit,
            local_arm_bit10,
            local_arm_bit40,
            ownership_event: OwnerChangeEvent {
                tag: 0x6fa4_bb2c,
                zero: 0,
                key: 0xd01a2,
                unit,
                old_slot,
                new_slot,
            },
        });
    }
}
