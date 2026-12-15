//! TeamSetup/PlayerSlot·槽装载态/槽域/下拉选择族/观战域（E-0277②/E-0321②；
//! 2026-12-11 自 `teamsetup.rs` 外移）。

use super::*;

/// PlayerSlot 槽55 十帧域偏移（+0x19c..+0x1c0——十连查 FUN_6f09ef40 产物）。
pub const PS_TEN_FRAME_OFFSETS: [u32; 10] = [
    0x19c, 0x1a0, 0x1a4, 0x1a8, 0x1ac, 0x1b0, 0x1b4, 0x1b8, 0x1bc, 0x1c0,
];

/// PlayerSlot 槽55 装载序状态（体级序：十帧在场门→隐藏→清位→标志合并→
/// 事件对→取串/文本/颜色→刷新；供装载序验收）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerSlotLoadState {
    /// 十帧域（None=帧缺席；全在场门要求全部 Some）。
    pub ten_frames: [Option<u32>; 10],
    /// FUN_6f0be300(0x80)×12 域B 清位计数（恒 12=装载完成标志）。
    pub clear_passes: u32,
    /// +0x1b0 帧标志合并（+0xc|=0x10|2）。
    pub flags_merged: bool,
    /// 事件注册对（(0/1/3)+(4/5)）完成位。
    pub events_registered: bool,
    /// 取串 0x100+文本装配+颜色 0xffff0000 完成。
    pub text_assembled: bool,
}

impl PlayerSlotLoadState {
    /// 十帧全在场门（缺一=装载未完成，屏不激活）。
    pub fn all_frames_present(&self) -> bool {
        self.ten_frames.iter().all(|f| f.is_some())
    }

    /// 装载序执行（FUN_6f290c90 体级序消费端；返回 false=在场门拦截）。
    pub fn load(&mut self, frames: [Option<u32>; 10]) -> bool {
        self.ten_frames = frames;
        if !self.all_frames_present() {
            return false;
        }
        // 首帧 vt+0xd0 隐藏（承载位——屏管理域动作）。
        self.clear_passes = 12;
        self.flags_merged = true;
        self.events_registered = true;
        self.text_assembled = true;
        true
    }
}

/// TeamSetup/PlayerSlot 域状态（行 setter 族写位；E-0287 增补 M 事实 M6
/// 精化五 setter 域标签：**+0x18c 色**/FUN_6f29c260→ColorButtonValue 帧
/// +0x1b8、**+0x188 种族**/FUN_6f29cd20、**+0x194 残障**/FUN_6f29c670、
/// **+0x190 队号**/FUN_6f29d1c0→TeamButtonTitle 帧 +0x1b0、**+0x198 下载
/// 进度**/FUN_6f29c5d0→DownloadValue 帧 +0x19c。旧注记「+0x18c 队伍/
/// +0x198 颜色」＝E-0277② 标签错（勘误候选③ 字节定谳，2026-12-16
/// TEAMSETUP-BIND-W 消费改）；+0x190 队号域=case4 臂（FUN_6f29d1c0），
/// 势力数门 [row+0x168]=显式输入未建模（域位注记级）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotDomain {
    /// +0x18c 行色域（FUN_6f29c260 颜色 setter 写位；`<0xc` 界→取色
    /// FUN_6f3266a0(0)→ColorButtonValue 帧 +0x1b8 施色）。
    pub color: u32,
    /// +0x188 行种族域（FUN_6f29cd20 写 arg 原值＋索引门）。
    pub race: u32,
    /// +0x194 行残障域（FUN_6f29c670 写位＋0x64 特值刷新）。
    pub handicap: u32,
    /// +0x198 行下载进度域（FUN_6f29c5d0 写位；0xff/0xfe 特值取串）。
    pub progress: u32,
}

impl SlotDomain {
    /// 颜色 setter（FUN_6f29c260：`cmp ecx,0xc` 界→+0x18c 写→取色→
    /// ColorButtonValue 帧 +0x1b8 施色；MENU-EV3 §T6.c260＋M6 精化——
    /// 越界拒绝；旧名 `set_team`＝标签错消费改）。
    pub fn set_color(&mut self, color: u32) -> bool {
        if color >= TEAM_CAP {
            return false;
        }
        self.color = color;
        true
    }

    /// 种族 setter（FUN_6f29cd20；MENU-EV3 §T6.cd20 字节钉定谳，2026-12-06
    /// M-MISC-W2 按证据改）：**先无条件写 +0x188＝arg 原值**（0x40 扩展位
    /// 保留——旧承载「掩码后非位码拒绝」与写序钉相反）＋`(arg−1)&0xffffffbf
    /// ≤0x1f` 索引门→u8 跳表（表 `0x6f29cdbc`）＝菜单下标（E-0321②
    /// [`race_menu_index`]）。返回＝索引门通过位（菜单更新支；false＝越门
    /// 不进跳表——写已发生）。
    pub fn set_race(&mut self, race: u32) -> bool {
        self.race = race;
        (race.wrapping_sub(1) & RACE_MASK) <= 0x1f
    }

    /// 残障 setter（FUN_6f29c670；MENU-EV3 §T6.c670）：+0x194 写；`==0x64`
    /// （100）→尾跳 FUN_6f0b41a0([row+0x1c0]) 刷新——返回＝0x64 特值刷新位
    /// （2026-12-06 M-MISC-W2 按证据补门形）。
    pub fn set_handicap(&mut self, v: u32) -> bool {
        self.handicap = v;
        v == 0x64
    }

    /// 下载进度 setter（FUN_6f29c5d0；MENU-EV3 §T6.c5d0＋M6 精化——旧名
    /// `set_color`＝标签错消费改）：+0x198 写；`==0xff`→FUN_6f0909c0 取串
    /// （键=`0x6f979cfc`、push 4）——返回＝0xff 特值取串位；`==0xfe`（=−2
    /// 下载错误哨兵·e0109 事实⑧）→取串 `0x6f979d14`；`<0x64`→snprintf
    /// 百分比（格式串 `0x6f964e34`）——三者皆 SetText 于 [row+0x19c]
    /// DownloadValue 帧（M6；2026-12-06 M-MISC-W2 按证据补门形；分类面
    /// [`classify_progress`] 保留）。
    pub fn set_progress(&mut self, progress: u32) -> bool {
        self.progress = progress;
        progress == 0xff
    }
}

/// PS case1 种族选择全序（FUN_6f298560）：选项→位码→≠现值→旧 setter→
/// 门→双路写。返回 None=位码==现值（无操作）。
pub fn ps_race_select(domain: &mut SlotDomain, option: u32, gate: TeamGate) -> Option<DomainWrite> {
    let code = race_code_of_option(option);
    if code == domain.race {
        return None;
    }
    let old = domain.race;
    let _ = old; // 旧值 setter（FUN_6f29cd20(旧)——回写语义与 set_race 同体）
    domain.race = code;
    Some(match gate {
        TeamGate::Online => DomainWrite::Online(0x6f28_6260),
        TeamGate::Local => DomainWrite::Local(0x6f28_6910),
    })
}

/// PS case3 残障选择全序（FUN_6f296d40）：选项→百分值→双路写。
pub fn ps_handicap_select(option: u32, gate: TeamGate) -> DomainWrite {
    let _ = handicap_of_option(option);
    match gate {
        TeamGate::Online => DomainWrite::Online(0x6f28_6190),
        TeamGate::Local => DomainWrite::Local(0x6f28_6890),
    }
}

/// PS case2 队伍/色选择分派（FUN_6f298f50：+0x1c4 对象 vt+0x148 查询→
/// [+0x8f]==0 零选↔选中分流→≠+0x18c→旧 setter→同门双路 {0x6f286030,
/// 0x6f286810}）。
pub fn ps_team_color_select(zero_selected: bool, gate: TeamGate) -> DomainWrite {
    if zero_selected {
        // 零选支：FUN_6f28ccb0(查询值)（查询域=控件对象域，承载为动作位）。
        DomainWrite::Local(0x6f28_ccb0)
    } else {
        match gate {
            TeamGate::Online => DomainWrite::Online(0x6f28_6030),
            TeamGate::Local => DomainWrite::Local(0x6f28_6810),
        }
    }
}

/// PlayerSlot case4/5 观战门透传（+0x184∈{2,3,4}——FUN_6f29eac0 体未投=
/// 未决④：仅域枚举承载，分参族语义 Pending）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpectateDomain {
    Two,
    Three,
    Four,
    Other(u32),
}

/// +0x184 观战域分类（未决④：域值∈{2,3,4} 定谳、语义 Pending）。
pub fn classify_spectate(v: u32) -> SpectateDomain {
    match v {
        2 => SpectateDomain::Two,
        3 => SpectateDomain::Three,
        4 => SpectateDomain::Four,
        n => SpectateDomain::Other(n),
    }
}
