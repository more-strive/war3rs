//! TeamSetup/PlayerSlot·屏族事件与 `TeamSetupRt` 分发（E-0277②/E-0321②；
//! 2026-12-11 自 `teamsetup.rs` 外移）。

use super::*;

/// 屏族事件（OptionsTabs 同形的子日志面；MENU-EV3 §T2 勘误后体语义全序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamSetupEvent {
    /// case0：行重建（+0x16c 计数门）。
    RowRebuilt,
    /// case1/2/3：行操作(event+0x10)（FUN_6f29a640：idx*9 基址+行帧）。
    RowOp { idx: u32 },
    /// case4：FUN_6f29d1c0(+0x14)＋行操作(+0x10)（双载荷——次载荷未达时
    /// 只承主载荷，注记型）。
    Body14ThenRowOp { payload10: u32 },
    /// case5：行操作对（+0x10/+0x14）。
    RowOpPair,
    /// case6：队伍 setter（<12 门）。
    TeamSet { team: u32, accepted: bool },
    /// case7：种族 setter（先写 arg 原值＋(arg−1)&~0x40≤0x1f 索引门）。
    RaceSet { race: u32, accepted: bool },
    /// case8：残障 setter（档归并＋0x64 特值刷新位）。
    HandicapSet {
        v: u32,
        tier: u32,
        /// `==0x64`（100）→尾跳 FUN_6f0b41a0 刷新位（MENU-EV3 §T6.c670）。
        refresh: bool,
    },
    /// case9：颜色 setter（分类面＋0xff 特值工厂位）。
    ColorSet {
        color: u32,
        special: bool,
        /// `==0xff`→FUN_6f0909c0 工厂位（ecx=0x6f979cfc；MENU-EV3 §T6.c5d0）。
        factory: bool,
    },
    /// case0xb：线性查行选中。
    LinearSelect { key: u32, found: Option<u32> },
    /// PlayerSlot case1：种族选择全序（同值无操作=None 写路）。
    PsRaceSelect {
        option: u32,
        code: u32,
        write: Option<DomainWrite>,
    },
    /// PlayerSlot case2：队伍/色选择（零选分流+双路）。
    PsTeamColor {
        zero_selected: bool,
        write: DomainWrite,
    },
    /// PlayerSlot case3：残障选择（选项→百分值+双路）。
    PsHandicap {
        option: u32,
        value: u32,
        write: DomainWrite,
    },
    /// PlayerSlot case4/5：懒建对话框+列表查询（观战门分参=未决④形状级）。
    PsLazyDialog,
    /// PlayerSlot case0：矩形域（形状级）。
    PsRectDomain,
    /// default：屏族转发壳（FUN_6f09b470——jumptable 不可恢复，形状级）。
    ForwardShell,
}

/// TeamSetup/PlayerSlot 屏族运行时（域+行带+装载序+门读；子日志模式）。
#[derive(Debug, Clone, PartialEq)]
pub struct TeamSetupRt {
    /// 域状态（+0x18c/+0x188/+0x194/+0x198——setter 族写位）。
    pub domain: SlotDomain,
    /// 行带（9B 步+行帧+0x16c 重建门）。
    pub band: RowBand,
    /// PS 槽55 装载序（十帧在场门）。
    pub ps_load: PlayerSlotLoadState,
    /// 在线/本地门（FUN_6f30e890 判定=会话域显式输入，缺省 Local）。
    pub gate: TeamGate,
    /// 审计日志。
    pub log: Vec<TeamSetupEvent>,
}
impl Default for TeamSetupRt {
    fn default() -> Self {
        Self {
            domain: SlotDomain::default(),
            band: RowBand::new(0),
            ps_load: PlayerSlotLoadState::default(),
            gate: TeamGate::Local,
            log: Vec::new(),
        }
    }
}
impl TeamSetupRt {
    pub fn new(row_count: usize) -> Self {
        Self {
            band: RowBand::new(row_count),
            ..Default::default()
        }
    }

    /// TeamSetup 槽3 case 消费（FUN_6f296bb0 11 case；payload=该 case 的
    /// 运行载荷〔+0x10 或 +0x14 域，双载荷 case 承主载荷〕）。
    pub fn fire_teamsetup(&mut self, case: u32, payload: u32) -> Option<TeamSetupCase> {
        let sem = teamsetup_case(case)?;
        match sem {
            TeamSetupCase::RowRebuild => {
                let rebuilt = self.band.rebuild_rows_if_needed();
                if rebuilt {
                    self.log.push(TeamSetupEvent::RowRebuilt);
                }
            }
            TeamSetupCase::RowOpAt10 => {
                self.log.push(TeamSetupEvent::RowOp { idx: payload });
            }
            TeamSetupCase::Body14ThenRowOp => {
                self.log
                    .push(TeamSetupEvent::Body14ThenRowOp { payload10: payload });
            }
            TeamSetupCase::RowOpPair => {
                self.log.push(TeamSetupEvent::RowOpPair);
            }
            TeamSetupCase::SetTeam => {
                let accepted = self.domain.set_team(payload);
                self.log.push(TeamSetupEvent::TeamSet {
                    team: payload,
                    accepted,
                });
            }
            TeamSetupCase::SetRace => {
                let accepted = self.domain.set_race(payload);
                self.log.push(TeamSetupEvent::RaceSet {
                    race: payload,
                    accepted,
                });
            }
            TeamSetupCase::SetHandicap => {
                let tier = handicap_tier(payload);
                let refresh = self.domain.set_handicap(payload);
                self.log.push(TeamSetupEvent::HandicapSet {
                    v: payload,
                    tier,
                    refresh,
                });
            }
            TeamSetupCase::SetColor => {
                let special = !matches!(classify_color(payload), ColorValue::Player(_));
                let factory = self.domain.set_color(payload);
                self.log.push(TeamSetupEvent::ColorSet {
                    color: payload,
                    special,
                    factory,
                });
            }
            TeamSetupCase::LinearFindSelect => {
                // case0xb（FUN_6f296df0）：+0x180 键数组以行带计数域承载（键表=
                // 运行期装载域，显式输入面：按 key==idx 恒等带承载）。
                let keys: Vec<u32> = (0..self.band.count as u32).collect();
                let found = self.band.linear_find(payload, &keys).map(|i| i as u32);
                self.log.push(TeamSetupEvent::LinearSelect {
                    key: payload,
                    found,
                });
            }
        }
        Some(sem)
    }

    /// PlayerSlot 槽3 case 消费（FUN_6f296ae0 6 case；payload=+0x1f0 查询域
    /// 读数〔case1/3 的选项序〕；zero_selected=case2 +0x8f 零选门显式输入）。
    pub fn fire_playerslot(
        &mut self,
        case: u32,
        payload: u32,
        zero_selected: bool,
    ) -> Option<DomainWrite> {
        let write = match case {
            0 => {
                self.log.push(TeamSetupEvent::PsRectDomain);
                None
            }
            1 => {
                let write = ps_race_select(&mut self.domain, payload, self.gate);
                self.log.push(TeamSetupEvent::PsRaceSelect {
                    option: payload,
                    code: race_code_of_option(payload),
                    write,
                });
                write
            }
            2 => {
                let write = ps_team_color_select(zero_selected, self.gate);
                self.log.push(TeamSetupEvent::PsTeamColor {
                    zero_selected,
                    write,
                });
                Some(write)
            }
            3 => {
                let write = ps_handicap_select(payload, self.gate);
                self.log.push(TeamSetupEvent::PsHandicap {
                    option: payload,
                    value: handicap_of_option(payload),
                    write,
                });
                Some(write)
            }
            4 | 5 => {
                self.log.push(TeamSetupEvent::PsLazyDialog);
                None
            }
            _ => {
                self.log.push(TeamSetupEvent::ForwardShell);
                None
            }
        };
        write
    }
}
