//! 输入接缝族：输入 → 三队列，命令链/单位命令运行时/运动布线访问器与单位下令（`impl WorldEntryChain` 分文件承载）。

use super::*;

impl WorldEntryChain {
    // ── 输入接缝：输入 → 三队列 ──────────────────────────────────────

    /// 喂入一条来源化输入（经 [`InputCommandBus::feed`] 单一链：会话命令面
    /// submit+出站缓冲镜像+镜头暂存+总线 ledger）。`send_readings`=发送门
    /// 读数（宿主显式供给——引擎外域）。
    pub fn feed_input(
        &mut self,
        src: SourcedInput,
        send_readings: &SendGateReadings,
    ) -> CommandRecord {
        let Self { session, input, .. } = self;
        input.feed(session, src, send_readings)
    }

    // ── 命令队列环回接缝：出站缓冲 → 记录链 →（frame 内）时钟泵信用 ──

    /// 出站缓冲装配为一条链记录并入链（[`crate::netcmd::CommandOutbox::
    /// flush_frame`] 显式装配面；0x1e/0x1f 帧文法=E-0219 定谳①②）。
    ///
    /// `sender_key`=批头键字节（记录载荷内）；`sender`=该键解析出的发送者
    /// 字节（FUN_6f30c590 机制未证——**调用方解析**，本链只记映射）；空缓冲
    /// /非法帧=None（零效果）。环回=宿主显式装配（边界 5），引擎侧供给三路
    /// 见事实H。
    pub fn flush_outbox(
        &mut self,
        frame: u8,
        sender_key: u8,
        sender: u8,
        pump_flag: bool,
    ) -> Option<ChainRecord> {
        let slot = sender; // 记录 +0x14 slot=发送者槽位（归一在 ChainRecord::new）
        let rec = self
            .input
            .outbox()
            .flush_frame(frame, sender_key, slot, pump_flag)?;
        self.sender_map.insert(sender_key, sender);
        self.chain.push(rec.clone());
        Some(rec)
    }

    /// 命令记录链（审计面：待步进记录/计量域/journal）。
    pub fn command_chain(&self) -> &CommandRecordChain {
        &self.chain
    }

    /// 单位命令与运动运行时可变访问（接单/驱动/复位/暂停面；E-0250 持续
    /// 执行链单一源=本链 `unit_commands` 域——消费带/AsyncIdle 驱动在
    /// `frame` 内自动接线）。
    ///
    /// 装配期挂接后，车道活性单位已在链内（模块头「运动链装配期挂接接缝」）；
    /// 宿主/测试不要再经本面 `attach_unit` 挂脚本单位——`attach_unit` 是整体
    /// 覆写，会把走动过的单位拉回放置事实。
    pub fn unit_commands_mut(
        &mut self,
    ) -> &mut crate::world_runtime::motion_chain::UnitCommandRuntime {
        &mut self.unit_commands
    }

    /// 运行期 cell 组供给（BSS/运行期值显式输入；`MotionChainCells` 档）。
    /// 缺省＝静态初值（E-0250 增补四 C1），入口不调。**地图域矩形
    /// `map_lo_x/y`／`map_hi_x/y` 由对账站随同供给**（E-0250 增补五 C11／C13：
    /// 会话地形→地形点表首／末记录角坐标；`reconcile` 调用站三处）——本面整体
    /// 覆写后，下一次对账站按会话地形重新供给矩形四字段（其余 cell 不动）；
    /// 地形缺席（无 w3e／原点缺席／零尺寸）时不供给＝缺省 `(0,0)`、上界
    /// `None`，[`Self::motion_wire_audit`] 明示。
    pub fn set_motion_cells(
        &mut self,
        cells: crate::world_runtime::motion_chain::MotionChainCells,
    ) {
        self.unit_commands.set_cells(cells);
    }

    /// 运动域面供给（格面+格映射+环回退+编队布点；None=缺席零修正）。入口无
    /// 域面装配面＝缺席（[`Self::motion_wire_audit`] 的 `domain_face`）。
    pub fn set_motion_domain_face(
        &mut self,
        face: Option<crate::world_runtime::motion_chain::MotionDomainFace>,
    ) {
        self.unit_commands.set_domain_face(face);
    }

    /// 单位命令 journal 只读（审计面）。
    pub fn unit_commands_journal(&self) -> &[crate::world_runtime::motion_chain::MotionChainRow] {
        self.unit_commands.journal()
    }

    /// 单位命令运行时只读（订单记录/速度/位置审计面）。
    pub fn unit_commands_ref(&self) -> &crate::world_runtime::motion_chain::UnitCommandRuntime {
        &self.unit_commands
    }

    /// 单位位置单一源读面（provider 对解；t=当前世界帧时钟）。
    ///
    /// **位置读穿（E-0250 增补六 C20，2026-12-01 对局线写码窗）**：接过行走
    /// 订单的单位（行走链「在管」——[`Self::unit_walk_mut`] 的 `issue_move`）
    /// 由单位行走链 provider 现位实时算（`FUN_6f03d790` 的读穿：
    /// `pos(now)·32+下界`，无缓存副本）；其余单位沿旧承载由弹道步进链 provider
    /// 作答（放置位＝挂接位过地图域钳制——钳制后坐标已写回单位记录，C22）。
    /// 脚本读侧（GetUnitX/Y/Loc、范围枚举、实体快照、HUD）另经
    /// `TickExecCore::unit_position`：同一批在管单位读行走链 provider 现位，未接单
    /// 单位回退放置事实（逐位不变）。禁旁路改坐标。
    pub fn unit_position(&self, unit: u32) -> Option<[f32; 2]> {
        {
            let walk = self.unit_walk.borrow();
            if walk.is_engaged(unit) {
                return walk.position_world(unit);
            }
        }
        self.unit_commands.position(unit)
    }

    /// 以单位的有效移动类型查询地图通行格网的一格（E-0250 C25/C32）。
    /// `unit` 为世界实体键。域外格不可通行；地图格网、单位或类型未解析时返回
    /// `None`。坐标须有限。查询只覆盖单格，不执行半径扫格或航点重算。
    pub fn unit_pathing_cell_passable(&mut self, unit: u32, point: [f32; 2]) -> Option<bool> {
        let core = &mut self.script.as_mut()?.domain.core;
        let mask = self.motion_wire.unit_pathing_mask(core, unit)?;
        core.terrain_widget_mut()
            .map_pathing_cell_passable(point, mask)
    }

    /// 单位行走运行时可变访问（E-0250 增补六 C18；订单面 `issue_move`／速度
    /// 与半径供给／暂停位）。`RefMut` 借用期间不要再读本链的位置读面（同一
    /// `Rc<RefCell<>>`）。
    pub fn unit_walk_mut(
        &self,
    ) -> std::cell::RefMut<'_, crate::world_runtime::motion_walk::UnitWalkRuntime> {
        self.unit_walk.borrow_mut()
    }

    /// 单位行走运行时只读（provider 域状态／簇记录／计数审计面）。
    pub fn unit_walk_ref(
        &self,
    ) -> std::cell::Ref<'_, crate::world_runtime::motion_walk::UnitWalkRuntime> {
        self.unit_walk.borrow()
    }

    /// 运动链装配期挂接审计（数据形：世界单位集⇄运动链⇄行走链的覆盖读数、
    /// 速度源、地图域矩形、读穿两数——[`crate::world_runtime::motion_wire::audit`]
    /// 单一源）。车道未装＝世界单位集 0。行文本见 [`Self::motion_wire_audit_lines`]。
    pub fn motion_wire_audit(&self) -> crate::world_runtime::motion_wire::MotionWireAudit {
        crate::world_runtime::motion_wire::audit(
            &self.unit_commands,
            &self.motion_wire,
            self.script.as_ref().map(|lane| &lane.domain.core),
            &self.unit_walk.borrow(),
        )
    }

    /// 装配期挂接审计两行（对局入口审计行）：首行＝世界里单位数／可移动单位数、
    /// 运动链里单位数／可移动单位数、行走链里单位数／可移动单位数（增补六 C18：
    /// 可移动三数相等即覆盖完整）与位置读穿两数（增补六 C20），次行＝地图域
    /// 矩形——已供给给出下界与上界四值（增补五 C11）；地形缺席时明示占位（负
    /// 坐标目标会被钳到 0，不是引擎值）。
    pub fn motion_wire_audit_lines(&self) -> String {
        crate::world_runtime::motion_wire::audit_lines(&self.motion_wire_audit())
    }

    /// **单位命令提交接缝**（E-0210 0x10/0x11 载荷；见 [`crate::world_order`]）。
    ///
    /// 编码 → 出站门（发送门三条件+0x400 数据量门，`netcmd` 单一源）→ 出站
    /// 缓冲。上线仍由调用方显式 [`WorldEntryChain::flush_outbox`]（帧文法
    /// 0x1e/0x1f）并在 [`WorldEntryChain::frame`] 内过泵——本面**零执行**：
    /// 帧内经泵观察者 MemberA 消费带→CGroup 广播（本地选择快照）→接单
    /// （`crate::world_runtime::unit_orders`）→装载→到期批处理逐帧（E-0250
    /// 持续执行链；单位由装配期挂接入链，模块头「运动链装配期挂接接缝」）；
    /// 寻路=可走性查询面（pathing）+主算法
    /// Pending；战斗/AI=Unsupported 在册。选择族 0x16/0x17 因 ArrayPrep 编解码
    /// 沿留不提供编码。
    pub fn submit_unit_order(
        &mut self,
        order: crate::world_order::UnitOrder,
        readings: &SendGateReadings,
    ) -> Result<crate::world_order::OrderReceipt, crate::world_order::OrderSubmitError> {
        use crate::world_order::OrderSubmitError;
        let payload = order.encode().map_err(OrderSubmitError::Wire)?;
        let entry = self
            .input
            .outbox()
            .enqueue(
                order.subcode(),
                &payload,
                crate::world_order::ORDER_ORIGIN,
                crate::world_order::ORDER_PATH,
                crate::netcmd::FN_SEND,
                readings,
            )
            .map_err(OrderSubmitError::Outbox)?;
        Ok(crate::world_order::OrderReceipt {
            seq: entry.seq,
            subcode: entry.subcode,
            code: entry.code,
            name: entry.name,
            payload: entry.payload,
        })
    }

    /// E-0335 local target selection dispatch. Returns the number of selected units
    /// whose target order was accepted by the world order core.
    pub fn issue_local_attack_target(&mut self, target: crate::world_entities::EntityId) -> usize {
        use crate::world_runtime::unit_orders::ORDER_ATTACK;

        if !self.session.phase().is_in_game() {
            return 0;
        }
        let Some(widget) = self.motion_wire.script_handle(target.get()) else { return 0 };
        let slot = self.script_local_player_slot();
        let Some(lane) = self.script.as_mut() else { return 0 };
        let core = &mut lane.domain.core;
        let mut count = 0;
        for entity in self.selection.ids() {
            let Some(unit) = self.motion_wire.script_handle(entity.get()) else { continue };
            let Some(record) = core.units().get(&unit) else { continue };
            if unit != widget && record.owner == slot && self.motion_wire.attack_range(record.unit_id).is_some()
                && crate::script_runtime::spell_natives::submit_unit_target_order(core, unit, ORDER_ATTACK, widget)
            {
                count += 1;
            }
        }
        count
    }

    /// 直装供给面（刀10；E-0231 事实H 供给三路的产品面通用化——出站缓冲
    /// 路 `flush_outbox` 之外的宿主显式装配：回放/文件流或活网消息带的
    /// 记录由调用方构造直入链）。空效果=调用方自理（本面零校验零改写）。
    pub fn push_command_record(&mut self, record: ChainRecord) {
        self.chain.push(record);
    }

    /// 批头键→发送者字节注册（直装路配套面；与 [`WorldEntryChain::
    /// flush_outbox`] 的 `sender` 参数同语义——FUN_6f30c590 解析机制未证
    /// =调用方解析本链只记映射；未映射键=SENDER_UNSET(0xff)→泵 fire 尾
    /// 门拒〔E-0210 语义〕）。
    pub fn set_command_sender(&mut self, key: u8, sender: u8) {
        self.sender_map.insert(key, sender);
    }

    /// 命令泵门读数改写（E-0210 失败门语义单一源=netcmd；封锁位 0x2a8/
    /// admit_all/强弃带读数由调用方显式供给）。
    pub fn set_pump_gate_env(&mut self, env: GateEnv) {
        self.pump.set_gate_env(env);
    }

    /// 补给钩内泵错误计数（装配面畸形审计；正常环回路径不可达）。
    pub fn chain_pump_errors(&self) -> u32 {
        self.chain_pump_errors
    }

    /// 命令卡购买订单（资源门版——DOTA-CMDBAR-INTERACT-W 2026-12-21）：
    /// 与 [`Self::purchase_for_entity`] 同包装，但先按 E-0256 增补十一
    /// `FUN_6f3dc780` 单位售卖臂契约计算 vt+0x300 可负担门码（玩家现有
    /// 金/木＝`core.player_state(slot, state)/10`，金先于木；不足→
    /// 8/9，足→0）并写入 `request.sell_gate_code`。拒绝即
    /// `Rejected(SellGate)` + `gate_code` 透传，零产出零扣款。
    ///
    /// 单位侧库存门（`stockMax` 等）引擎语义未证（e0309 物品侧 PostSale
    /// 库存机制不外推到单位臂）→ 本方法不设库存门，字段由命令卡/tooltip
    /// 显示层消费。
    pub fn purchase_for_entity_gated(
        &mut self,
        id: crate::world_entities::EntityId,
        unit_id: i32,
    ) -> Option<crate::script_runtime::tick_exec::PurchaseReport> {
        use crate::script_runtime::tick_exec::{
            affordability_sell_gate, PurchasePrices, PurchaseRequest,
        };
        const PLAYER_STATE_GOLD: i32 = 1;
        const PLAYER_STATE_LUMBER: i32 = 2;
        let lane = self.script.as_mut()?;
        let core = &lane.domain.core;
        let handle = core
            .units()
            .iter()
            .find(|(&h, rec)| !rec.removed && core.world_entity_of(h) == Some(id))
            .map(|(h, _)| *h)?;
        if core.sell_ability(handle).is_none() {
            return None;
        }
        let id_str = String::from_utf8_lossy(&unit_id.to_be_bytes()).to_string();
        let (gold, lumber) = unit_cost_from_table(self.txt_tables.as_deref(), &id_str);
        let mut request = PurchaseRequest::new(handle, unit_id, 0);
        let buyer_slot = core.map_host().local_slot;
        request.buyer_slot = buyer_slot;
        request.prices = PurchasePrices { gold, lumber };
        // 可负担门：资源量＝显示量（×10 存储 ÷10，截断同引擎 idiv）。
        if let Some(slot) = buyer_slot {
            let gold_have = core.player_state(slot, PLAYER_STATE_GOLD).unwrap_or(0) / 10;
            let lumber_have = core.player_state(slot, PLAYER_STATE_LUMBER).unwrap_or(0) / 10;
            request.sell_gate_code =
                affordability_sell_gate(gold_have, lumber_have, &request.prices);
        }
        Some(lane.execute_purchase(&request, &mut self.selection))
    }
}
