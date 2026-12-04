// ===== 五通道计时域（E-0257 事实B；通道↔列名对位=沿留①不猜） =====

/// 通道字母承载（A..E；**语义命名未证**——dmgpt1/backSw1/cool1 对位=
/// E-0257 沿留①，本域不发明名字）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChannelId {
    A,
    B,
    C,
    D,
    E,
}

impl ChannelId {
    /// 全通道（数组序）。
    pub const ALL: [ChannelId; 5] = [Self::A, Self::B, Self::C, Self::D, Self::E];

    /// 数组下标。
    pub fn index(self) -> usize {
        match self {
            ChannelId::A => 0,
            ChannelId::B => 1,
            ChannelId::C => 2,
            ChannelId::D => 3,
            ChannelId::E => 4,
        }
    }
}

/// 通道结构锚（值域/对象 vt 槽/setter VA——e0257.md 事实B 表逐格）。
pub const CHANNEL_ANCHORS: [(u32, u32, u32); 5] = [
    // (值域, 对象 vt 槽, setter)——A: 值 +0x9c/对象 +0x98/FUN_6f50ccd0
    (0x9c, 0x98, 0x6f50_ccd0),
    // B: +0xb0/+0xac/FUN_6f50cf20
    (0xb0, 0xac, 0x6f50_cf20),
    // C: +0xb8/+0xb4/FUN_6f50d390
    (0xb8, 0xb4, 0x6f50_d390),
    // D: +0xc0/+0xbc/FUN_6f50ceb0
    (0xc0, 0xbc, 0x6f50_ceb0),
    // E: +0xc8/+0xc4/FUN_6f50d1c0
    (0xc8, 0xc4, 0x6f50_d1c0),
];

/// 五通道计时域（每通道=due 时刻；`arm(now,value)`→due=now+value——
/// setter 换算体〔FUN_6f50afe0 族〕与取整步未档，**value=换算后值显式
/// 供给**；计时器本体（vt[0](value,1) 后的倒计时机械）=宿主时钟域）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AttackTimers {
    due: [Option<f32>; 5],
    /// 最近一次 arm 的原始值（审计面——重臂值=运行期武器记录域）。
    last_value: [f32; 5],
}

impl AttackTimers {
    /// 布防（FUN_6f50ccd0 族共同形尾调 `(*obj_vt[0])(value,1)` 的机械面）。
    pub fn arm(&mut self, id: ChannelId, now: f32, value: f32) {
        self.due[id.index()] = Some(now + value);
        self.last_value[id.index()] = value;
    }

    /// 已布防值（None=未布防）。
    pub fn due(&self, id: ChannelId) -> Option<f32> {
        self.due[id.index()]
    }

    /// 最近 arm 原始值（审计面）。
    pub fn last_value(&self, id: ChannelId) -> f32 {
        self.last_value[id.index()]
    }

    /// 到期通道（due≤now；**序=字母序**——同刻多通道的引擎触发序未证，
    /// 宿主按证据自行排序；清布防=消费）。
    pub fn fire_due(&mut self, now: f32) -> Vec<ChannelId> {
        let mut fired = Vec::new();
        for id in ChannelId::ALL {
            if self.due[id.index()].is_some_and(|d| d <= now) {
                fired.push(id);
                self.due[id.index()] = None;
            }
        }
        fired
    }
}

// ===== 重调度站（E-0257 事实B「攻击发生→五通道重算」四体收口） =====

/// 重臂值供给（每通道换算后值——来源域=武器记录拷贝表 rec[0xb..0xd]/
/// [0x15..0x17]→值域；**逐通道对位未证=沿留①**，故按通道字母供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReArmValues {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
}

impl ReArmValues {
    fn get(&self, id: ChannelId) -> f32 {
        match id {
            ChannelId::A => self.a,
            ChannelId::B => self.b,
            ChannelId::C => self.c,
            ChannelId::D => self.d,
            ChannelId::E => self.e,
        }
    }
}

/// 重调度站产出（journal 面）。
#[derive(Debug, Clone, PartialEq)]
pub struct RescheduleReport {
    /// 站体 VA。
    pub station: u32,
    /// 重臂通道（调用序）。
    pub armed: Vec<ChannelId>,
    /// 计数器/记账意图行（`+0xa8+=δ`/stat 读写/player 记录 +0x29c 域）。
    pub ledger: Vec<&'static str>,
}

/// 计时器对象在位门（owner+0x1e8=对象₁〔A/D 宿主〕/+0x1ec=对象₂〔C 宿主〕
/// ——FUN_6f509f90 族逐站判空后调 setter）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerObjectPresence {
    /// owner+0x1e8（A/D 布防前置）。
    pub obj_1e8_present: bool,
    /// owner+0x1ec（C 布防前置）。
    pub obj_1ec_present: bool,
}

/// 攻击周期状态（单攻击者面；计数器=+0xa8/+0x94〔语义未证——偏移承载〕）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackCycleState {
    /// 五通道计时域。
    pub timers: AttackTimers,
    /// FUN_6f509f90 累计器（int += delta）。
    pub count_0xa8: i32,
    /// FUN_6f50a080 累计器（int += delta）。
    pub stat_0x94: i32,
    /// 停单旗（死亡处理器 vt+0x98 停单面—— halted 后命中站不再执行）。
    pub halted: bool,
    /// 攻击绑定目标（句柄/EntityId 整值；None=未绑定）。
    pub target: Option<u32>,
}

impl Default for AttackCycleState {
    fn default() -> Self {
        AttackCycleState {
            timers: AttackTimers::default(),
            count_0xa8: 0,
            stat_0x94: 0,
            halted: false,
            target: None,
        }
    }
}

impl AttackCycleState {
    /// **FUN_6f509f90**（攻击发生站）：`+0xa8 += delta` → thunk →
    /// owner+0x1e8≠0→重臂 A、D；owner+0x1ec≠0→重臂 C；B 无条件重臂
    /// （FUN_6f50cf20 thiscall）。E 不在本站。
    pub fn attack_happened(
        &mut self,
        now: f32,
        delta: i32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        self.count_0xa8 = self.count_0xa8.wrapping_add(delta);
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
            self.timers.arm(ChannelId::D, now, values.get(ChannelId::D));
            armed.push(ChannelId::D);
        }
        if presence.obj_1ec_present {
            self.timers.arm(ChannelId::C, now, values.get(ChannelId::C));
            armed.push(ChannelId::C);
        }
        self.timers.arm(ChannelId::B, now, values.get(ChannelId::B));
        armed.push(ChannelId::B);
        RescheduleReport {
            station: 0x6f50_9f90,
            armed,
            ledger: vec!["+0xa8 += delta"],
        }
    }

    /// **FUN_6f50a010**（stat 写站）：FUN_6f039860 读→FUN_6f039900 写
    /// delta→owner+0x1e8≠0→重臂 A→E（FUN_6f50d1c0）→FUN_6f50d240 尾。
    pub fn stat_write_happened(
        &mut self,
        now: f32,
        delta: i32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        self.stat_0x94 = self.stat_0x94.wrapping_add(delta);
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
        }
        self.timers.arm(ChannelId::E, now, values.get(ChannelId::E));
        armed.push(ChannelId::E);
        RescheduleReport {
            station: 0x6f50_a010,
            armed,
            ledger: vec![
                "stat read+write (FUN_6f039860/6f039900)",
                "FUN_6f50d240 tail",
            ],
        }
    }

    /// **FUN_6f50a080**（+0x94 累计站）：`+0x94 += delta`→owner+0x1e8≠0→
    /// 重臂 A→FUN_6f668890 玩家记录 +0x29c 域（FUN_6f50d040/d0d0 意图）。
    pub fn count_0x94_added(
        &mut self,
        now: f32,
        delta: i32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        self.stat_0x94 = self.stat_0x94.wrapping_add(delta);
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
        }
        RescheduleReport {
            station: 0x6f50_a080,
            armed,
            ledger: vec!["+0x94 += delta", "player record +0x29c (FUN_6f50d040/d0d0)"],
        }
    }

    /// **FUN_6f50cfa0**（全通道站）：1e8→A、D；1ec→C；玩家记录域；
    /// B；E（FUN_6f50d1c0(1)）；FUN_6f50d240 尾。
    #[allow(clippy::too_many_arguments)]
    pub fn full_recompute(
        &mut self,
        now: f32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
            self.timers.arm(ChannelId::D, now, values.get(ChannelId::D));
            armed.push(ChannelId::D);
        }
        if presence.obj_1ec_present {
            self.timers.arm(ChannelId::C, now, values.get(ChannelId::C));
            armed.push(ChannelId::C);
        }
        self.timers.arm(ChannelId::B, now, values.get(ChannelId::B));
        armed.push(ChannelId::B);
        self.timers.arm(ChannelId::E, now, values.get(ChannelId::E));
        armed.push(ChannelId::E);
        RescheduleReport {
            station: 0x6f50_cfa0,
            armed,
            ledger: vec![
                "player record +0x29c (FUN_6f50d040(1)/d0d0)",
                "FUN_6f50d240 tail",
            ],
        }
    }

    /// 时钟推进（暂停=宿主不给新 now；到期通道按字母序返回——同刻多通道
    /// 引擎触发序未证）。
    pub fn tick(&mut self, now: f32) -> Vec<ChannelId> {
        self.timers.fire_due(now)
    }

    /// 停单（死亡处理器第一步 vt+0x98 面——halted 后 [`execute_attack`]
    /// 拒绝执行）。
    pub fn halt(&mut self) {
        self.halted = true;
    }
}
