//! CNetGlueGameSetup（NGS·`[0x6fbe4fe0]`）9B 槽记录带与 REBUILD 模型
//! （`glue::teamsetup::slot_table`；SLOTREBUILD-W R428 消费落码·纯消费零取证）。
//!
//! 证据（全部既档，命中即引零重证）：
//! - **E-0287 增补 F**（R401 SLOT-COLOR-EV）事实㉘–㉛：`.w3i` 玩家号 0 域；
//!   REBUILD `FUN_6f282b40` 值源链（序言站 0x6f282b53 `lea ecx,[edi+0x44]`→
//!   `FUN_6f282d40`＝GS+0x44 中继表填充；活跃支门 `FUN_6f282ae0=[+0x28]&2`；
//!   活跃支逐槽 {+3=FUN_6f281ba0/+4=FUN_6f281cc0/+6=FUN_6f281c70/+5=FUN_6f281b60/
//!   +8=FUN_6f281c20}＋尾 `FUN_6f286d70(色,idx)`；缺省支 {word 0xff00,
//!   dword 0x1600c0c(+4=0x0c/+5=0x0c/+6=0x60), byte 0x64}；尾臂 `[GS+0xc]==2`
//!   占槽 1..min(count,2)−1 经 `FUN_6f283ca0`）；`FUN_6f282d40` 收集器（state∈{0,1}
//!   压缩序·观察者追加 state==5·容量门 `[CGameWar3+0x44]`=0xc）；四 getter 域源
//!   （色=槽对象 +0x264·队=+0x278·种族=+0x25c·残障=+0x29c float×常数）；反查表写
//!   `FUN_6f286d70`（`[GS+0x74+color*4]=idx`）；`FUN_6f281aa0` 首空闲色查找器
//!   （扫反查表 0..11 首个 ==0xc·E8 恰 2 站）。
//! - **E-0287 增补 G**（R403）事实㉜–㊱：三单例分立（NGS=`[0x6fbe4fe0]` 0xB4·
//!   ctor `FUN_6f27ed60`·vftable 0x6f975558·工厂 `FUN_6f281460`；TGS=`[0x6fbe4fe4]`）；
//!   NGS ctor 填 +0x44..+0xA3＝24×dword=0xc（中继表 12＋反查表 12）；旗位源链
//!   （位0=w3i 旗 0x40 经 0x100000＝`FUN_6f282ad0` 读器·位1=w3i 旗 0x20 经
//!   0x200000＝`FUN_6f282ae0` 读器·位2=REBUILD arg2；写站 0x6f282bae/bbe/bda＋
//!   cap=arg1 低字节站 0x6f282bab）；CGameWar3+0x44 容量门 0xc（ctor 站 0x6f1bac42）。
//! - **E-0287 增补 O**（R420）事实 O1–O6：槽记录集结构 {带+0 flag?, +4 记录数,
//!   +8 记录基址, +0x11 容量 byte}；校验体 `FUN_6f2834c0` 不变式（count 非零且
//!   count≥cap，E-0342 K2 勘正；
//!   占位 rec[2]==2→rec[0]∧rec[3] 恰一非零·占位玩家号查重·9B 步进）；
//!   字段表 {+0 玩家号/+2 槽状态(2=占用)/+3 电脑旗/+4 队伍/+7 电脑类型/+8 handicap}；
//!   旧 7B→9B 补 {+7=1,+8=0x64}·新 8B→9B 补 +8=0x64。
//! - **E-0287 增补 R**（R423）定谳①–⑥：`FUN_6f287280`=`lea eax,[ecx+0x18]; ret`
//!   （带基=NGS+0x18）；`FUN_6f282df0`=`mov eax,[ecx+0x1c]; ret`（count getter）；
//!   `FUN_6f281ec0` 装载完成体带段（整带拷贝 `FUN_6f286bd0`＋散字段三写
//!   {带+0xc,+0x10,+0x11}＋观察 team 清遍历·哨兵 0xc 跳过）；REBUILD 站段全形
//!   （0x6f282b56 `[NGS+0x14]=1`→收集→相等早退 0x6f282b65→esi==0 支三清
//!   {0x6f282b83 带首/0x6f282b8a count/0x6f282b91 base}→esi≠0 支 `FUN_6f230010`
//!   →count 写 0x6f282ba3→cap 写 0x6f282bab→旗位三站）。
//! - **E-0287 增补 S**（R424）事实 S1–S9：`FUN_6f2834c0`＝装载+校验薄壳（127B 纯
//!   读·`FUN_6f842fd0` 装载驱动单呼＋校验段）；带重建核 `FUN_6f230010`
//!   （new_count×9 分配·min(new,old) 保留拷贝·[带+0]=count 写站 0x6f23002c·
//!   [带+8]=base 写站 0x6f230033）；`FUN_6f286bd0` 带首三字段全形（[带+0]=count 站
//!   0x6f286bdd·[带+8]=base 站 0x6f286bfa·[带+4]=count 站 0x6f286c31·逐记录
//!   movq 8B＋第 9B byte 拷贝）。
//! - **E-0287 增补 T**（R425）事实 T1/T2：带首 dword 纯读站恰 0＝只写镜像字段裁定
//!   （写值域 {0,count}·三体 count 写）；`FUN_6f2822d0` 带全清体（五字段
//!   {+0x18,+0x1c,+0x20,+0x24,+0x29}＋`[+0xc]`←arg＝对局型一次写定）。
//! - **E-0287 增补 U**（R426）事实 U2/U5：GS=NGS 同对象（R403/R419/R420「GS」标签
//!   宿主=`[0x6fbe4fe0]`＝带实例三之 NGS+0x18）；REBUILD 三 caller 全 NGS。
//! - **E-0321 消费注记七**（R401）：`FUN_6f281aa0` 派色体定谳＝引擎观战回玩家色＝
//!   首空闲色 ≠ 旧承载「保留目标槽自有色」＝[`super::apply_team_change`] 观战回玩家
//!   支替换依据。
//!
//! 建模边界（未证处不实现，显式输入承载·登记沿留）：
//! - 缺省支 rec[2]/rec[3] 写站证据未记（增补 F 只记三段 {0xff00, 0x1600c0c, 0x64}）
//!   ＝按 0（Open/人）承载（任务记录 U-1）；
//! - `FUN_6f281c20` 残障读换算常数 `[0x6f9517b8]` 位型未在档＝按写面 E-0266 事实㉕
//!   （rec[8]×0.01→+0x29c）逆运算 100.0f 候选承载（任务记录 U-2）；
//! - `FUN_6f281ba0`（活跃支 +3 域源·e0321 记「固定玩家槽门 [CTeamSetup+0x44+idx*4]」
//!   双用途张力）＝电脑旗以显式输入承载（任务记录 U-3）；
//! - REBUILD 活跃支 rec[0]/rec[1]/rec[2]/rec[7] 写站证据未记（活跃支只记
//!   {+3,+4,+5,+6,+8}）＝活跃槽按缺省常量＋占用语义（rec[2]=2）承载（任务记录 U-6）；
//! - REBUILD 活跃支/缺省支＝位1（`FUN_6f282ae0`=[+0x28]&2·R403 布线定谳＝w3i
//!   旗 0x20）分立互斥分支落码（R402 叙述序「活跃支…缺省支…」按门语义读作
//!   if/else；两支执行序细节沿留）；
//! - 电脑占槽尾臂的槽序区间「1..min(count,2)−1」（R402 字面）在带＝活跃压缩序
//!   语境下的越界支（活跃数<2）＝按 `count>=2` 门承载，区间读法沿留。
//! - 旗假支（color/race/handicap 随移·E-0321 注记六沿留②）维持注记不承载（U-4）。

use super::{SlotRecord9B, TEAM_OBSERVER_SENTINEL};

// ─────────────────────────
// NGS 对象布局锚（E-0287 增补 G 事实㉜/R 事实 S9/T1/U2）
// ─────────────────────────

/// NGS 单例存储槽（`[0x6fbe4fe0]`；工厂 `FUN_6f281460` 站 0x6f2814e4 写）。
pub const NGS_SINGLETON_SLOT: u32 = 0x6fbe_4fe0;
/// NGS vftable（R403 事实㉜·RTTI `.?AVCNetGlueGameSetup@@`）。
pub const NGS_VFTABLE: u32 = 0x6f97_5558;
/// NGS ctor（0xB4 对象）。
pub const FN_NGS_CTOR: u32 = 0x6f27_ed60;
/// NGS 工厂（Storm!#401 alloc 0xb4→ctor→存槽→`FUN_6f2822d0` 全清）。
pub const FN_NGS_FACTORY: u32 = 0x6f28_1460;
/// NGS 对象尺寸（0xB4；ctor `FUN_6f27ed60` 对象界）。
pub const NGS_OBJECT_SIZE: u32 = 0xB4;

/// 带基偏移（`FUN_6f287280`＝`lea eax,[ecx+0x18]; ret`·R423 定谳①）。
pub const NGS_BAND_OFF: u32 = 0x18;
/// 带首 dword（count 镜像·写站 0x6f23002c/0x6f286bdd；T1 只写镜像字段裁定）。
pub const NGS_BAND_COUNT_MIRROR_OFF: u32 = 0x18;
/// count 域（`FUN_6f282df0`＝`mov eax,[ecx+0x1c]; ret`·读侧 count 域）。
pub const NGS_BAND_COUNT_OFF: u32 = 0x1c;
/// 记录基址域（+0x20；三重建体写站 0x6f230033/0x6f286bfa）。
pub const NGS_BAND_BASE_OFF: u32 = 0x20;
/// 带散字段 dword（带+0xc＝NGS+0x24·`FUN_6f281ec0` 站 0x6f281f3c 装载同位拷贝）。
pub const NGS_BAND_FIELD_C_OFF: u32 = 0x24;
/// 旗 byte（NGS+0x28＝带+0x10；位0=w3i 旗 0x40 经 0x100000·位1=w3i 旗 0x20 经
/// 0x200000·位2=REBUILD arg2·写站 0x6f282bae/bbe/bda）。
pub const NGS_FLAGS_OFF: u32 = 0x28;
/// 容量 byte（NGS+0x29＝带+0x11·cap 写站 0x6f282bab/0x6f281f48·读站 0x6f2872cd）。
pub const NGS_CAPACITY_OFF: u32 = 0x29;
/// 对局型（NGS+0x2c？＝`FUN_6f2822d0` `[esi+0xc]`←arg——T2 站序 esi=带宿主即
/// NGS，写位 NGS+0xc；R419「[GS+0xc]=对局型·工厂 edx 参一次写定」join）。
pub const NGS_GAME_TYPE_OFF: u32 = 0xc;
/// REBUILD 置位域（NGS+0x14；站 0x6f282b56 `mov dword [edi+0x14],1`）。
pub const NGS_REBUILD_GATE_OFF: u32 = 0x14;
/// 中继表（NGS+0x44：[槽序]→玩家索引 12×dword；ctor 填 0xc·收集器填充站）。
pub const NGS_RELAY_TABLE_OFF: u32 = 0x44;
/// 反查表（NGS+0x74..+0xA3：[色]→槽序 12×dword；`FUN_6f286d70`=`[基+color*4]=idx`）。
pub const NGS_REVERSE_TABLE_OFF: u32 = 0x74;

/// 收集器容量门（`FUN_6f282d40` 站 0x6f282d81 `cmp count,[CGameWar3+0x44]`＝
/// ctor 站 0x6f1bac42 写 0xc·R403 事实㉞）。
pub const NGS_CAPACITY_GATE: u32 = 0xc;

/// REBUILD 主链（`FUN_6f282b40`）。
pub const FN_NGS_REBUILD: u32 = 0x6f28_2b40;
/// 活跃玩家索引收集器（`FUN_6f282d40`·55 条）。
pub const FN_COLLECT_ACTIVE: u32 = 0x6f28_2d40;
/// 反查表写原语（`FUN_6f286d70`＝`[基+color*4]=idx`·7 条）。
pub const FN_WRITE_REVERSE: u32 = 0x6f28_6d70;
/// 首空闲色查找器（`FUN_6f281aa0`·29 条·E8 恰 2 站 {0x6f28196b∈FUN_6f281920,
/// 0x6f283d21∈FUN_6f283ca0}）。
pub const FN_FIND_FREE_COLOR: u32 = 0x6f28_1aa0;
/// 带重建核（`FUN_6f230010`·thiscall(带,new_count)·min(new,old) 保留）。
pub const FN_BAND_REBUILD: u32 = 0x6f23_0010;
/// 整带拷贝（`FUN_6f286bd0`·thiscall(带,count,源带)）。
pub const FN_BAND_COPY: u32 = 0x6f28_6bd0;
/// 装载+校验薄壳（`FUN_6f2834c0`·127B 纯读·校验段不变式宿主）。
pub const FN_VALIDATE: u32 = 0x6f28_34c0;
/// 带全清体（`FUN_6f2822d0`·五字段清＋`[+0xc]`←arg 对局型）。
pub const FN_BAND_CLEAR: u32 = 0x6f28_22d0;
/// 装载完成体（`FUN_6f281ec0`·整带拷贝＋散字段三写＋观察 team 清遍历）。
pub const FN_LOAD_DONE: u32 = 0x6f28_1ec0;
/// 占槽处理体（`FUN_6f283ca0`·非自定义支＝`FUN_6f281aa0` 首空闲色）。
pub const FN_OCCUPY_SLOT: u32 = 0x6f28_3ca0;
/// 观战回玩家臂宿主（`FUN_6f281920`·0xc 臂 word 0x600c＋0x64·玩家臂 0x6f28196b
/// 站调 `FUN_6f281aa0`）。
pub const FN_SPECTATE_ARMS: u32 = 0x6f28_1920;

// ─────────────────────────
// 缺省支常量（E-0287 增补 F 事实㉙·REBUILD 缺省支全槽三段）
// ─────────────────────────

/// 缺省支 word 段（rec[0..2)＝`0xff00` 小端＝pid=0/download=0xff）。
pub const DEFAULT_BAND_WORD: u16 = 0xff00;
/// 缺省支 dword 段（rec[4..8)＝`0x1600c0c` 小端＝team=0x0c/color=0x0c/race=0x60/
/// ai=0x01）。
pub const DEFAULT_BAND_DWORD: u32 = 0x0160_0c0c;
/// 缺省支 byte 段（rec[8]＝handicap 100）。
pub const DEFAULT_BAND_BYTE: u8 = 0x64;

/// 缺省支常量展开（证据三段 {word 0xff00, dword 0x1600c0c, byte 0x64} 按 9B
/// 记录域展开；rec[2]/rec[3] 缺省支写站证据未记＝0 承载·任务记录 U-1）。
pub const fn default_slot_record() -> SlotRecord9B {
    SlotRecord9B {
        player_id: 0x00,
        download_percent: 0xff,
        slot_status: 0,
        is_computer: 0,
        team: 0x0c,
        color: 0x0c,
        race: 0x60,
        ai_difficulty: 0x01,
        handicap: 0x64,
    }
}

/// 残障读换算常数（`FUN_6f281c20`＝[槽对象+0x29c] float×`[0x6f9517b8]`→int；
/// 常数位型未在档＝按写面 E-0266 事实㉕ rec[8]×0.01→+0x29c 逆运算 100.0f 候选
/// 承载·任务记录 U-2）。
pub const HANDICAP_READ_SCALE: f32 = 100.0;

// ─────────────────────────
// CGameWar3 槽对象域快照（REBUILD 四 getter 域源·显式输入承载）
// ─────────────────────────

/// CGameWar3 槽对象域快照（REBUILD 四 getter 的读源；显式输入承载＝产品不建
/// CGameWar3 大对象）。域偏移＝E-0287 增补 F 事实㉙㉚/E-0287 增补 G 事实㉟。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotPlayerState {
    /// 玩家态 `[+0x268]`（收集器判据：0/1=活跃·5=观察者；中立槽=4·装载尾环
    /// `players[12..15] {+0x268}=4`＝R403 事实㉟；空槽承载缺省=2）。
    pub state: u8,
    /// 初始色 `[+0x264]`（0 基玩家号域·`FUN_6f1ca1e0` 第二段 `[player+0x264]=i` 写）。
    pub color: u8,
    /// 队伍/属主 `[+0x278]`（`FUN_6f1c3390` 域·min(槽数−1) 钳在读侧）。
    pub team: u8,
    /// 种族位码 `[+0x25c]`（bit6=锁位·读式见 [`race_getter`]）。
    pub race: u8,
    /// 残障浮点 `[+0x29c]`（写面 ×0.01 逆读·[`HANDICAP_READ_SCALE`]）。
    pub handicap_f: f32,
    /// 电脑旗（`FUN_6f281ba0` 域源未在档＝显式输入·任务记录 U-3）。
    pub is_computer: bool,
}

impl Default for SlotPlayerState {
    /// 空槽承载：state=2（收集判据 {0,1} 外·非观察者）＋域零值。
    fn default() -> Self {
        Self {
            state: 2,
            color: 0,
            team: 0,
            race: 0,
            handicap_f: 0.0,
            is_computer: false,
        }
    }
}

// ─────────────────────────
// 四 getter（E-0287 增补 F 事实㉙㉚ 字面式）
// ─────────────────────────

/// 活跃支色 getter（`FUN_6f281b60`·20 条）：中继[idx]→玩家索引→槽对象 +0x264；
/// 中继值 ≥0xc→返 0；槽对象 state==5（观察者）→0xc。
pub const fn color_getter(relay_val: u32, player: &SlotPlayerState) -> u8 {
    if relay_val >= TEAM_OBSERVER_SENTINEL as u32 {
        return 0;
    }
    if player.state == 5 {
        return TEAM_OBSERVER_SENTINEL;
    }
    player.color
}

/// 活跃支队 getter（`FUN_6f281cc0`→`FUN_6f1c3390`·7 条）：[槽对象+0x278]
/// min(槽数−1) 钳；槽对象 state==5（观察者态）→`FUN_6f282ad0`（[+0x28]&1）真
/// ?0xc:0（F 事实㉚ 字面·`layout_custom`＝位0 读形）。
pub const fn team_getter(player: &SlotPlayerState, layout_custom: bool, team_count: u8) -> u8 {
    if player.state == 5 {
        return if layout_custom {
            TEAM_OBSERVER_SENTINEL
        } else {
            0
        };
    }
    let cap = team_count.saturating_sub(1);
    if player.team > cap {
        cap
    } else {
        player.team
    }
}

/// 活跃支种族 getter（`FUN_6f281c70`）：[槽对象+0x25c] `&0xBF`｜原值 bit6 置则回置
/// 0x40（F 事实㉚ 字面式＝锁位透传恒等形；FUN_6f281c70 变体参语义未在档＝沿留）；
/// 槽对象 state==5→0x20（随机）。
pub const fn race_getter(player: &SlotPlayerState) -> u8 {
    if player.state == 5 {
        return super::RACE_RANDOM as u8;
    }
    (player.race & 0xBF) | (player.race & 0x40)
}

/// 活跃支残障 getter（`FUN_6f281c20`）：[槽对象+0x29c] float×常数→int；
/// 槽对象 state==5→100（常数见 [`HANDICAP_READ_SCALE`]·U-2）。
pub fn handicap_getter(player: &SlotPlayerState) -> u8 {
    if player.state == 5 {
        return 100;
    }
    (player.handicap_f * HANDICAP_READ_SCALE) as u8
}

// ─────────────────────────
// 收集器/反查表/首空闲色/校验/带操作
// ─────────────────────────

/// 活跃玩家索引收集器（`FUN_6f282d40`·55 条＝F 事实㉙）：玩家 i∈0..11 取
/// state∈{0,1} 依次写入 out（＝GS+0x44 中继表·压缩序）；容量门
/// [`NGS_CAPACITY_GATE`]=0xc；`include_observers`（REBUILD arg2）真→追加
/// state==5 观察者（活跃序之后）。
pub fn collect_active_player_indexes(
    players: &[SlotPlayerState],
    include_observers: bool,
) -> Vec<u8> {
    let cap = NGS_CAPACITY_GATE as usize;
    let mut out = Vec::with_capacity(cap);
    for (i, p) in players.iter().enumerate().take(cap) {
        if p.state == 0 || p.state == 1 {
            out.push(i as u8);
        }
    }
    if include_observers {
        for (i, p) in players.iter().enumerate().take(cap) {
            if p.state == 5 && out.len() < cap {
                out.push(i as u8);
            }
        }
    }
    out.truncate(cap);
    out
}

/// 反查表写原语（`FUN_6f286d70`·7 条＝`[GS+0x74+color*4]=idx`；色域界 0..11 内写）。
pub fn write_reverse_table(reverse: &mut [u32; 12], color: u8, slot_idx: u32) {
    if (color as usize) < 12 {
        reverse[color as usize] = slot_idx;
    }
}

/// 首空闲色查找器（`FUN_6f281aa0`·29 条＝F 事实㉛）：扫反查表索引 0..11 首个
/// `==0xc` 空哨返回其索引（红 0 起扫）；全占用→`None`（引擎扫空支未在档＝沿留）。
pub fn find_first_free_color(reverse: &[u32; 12]) -> Option<u8> {
    (0..12u8).find(|&c| reverse[c as usize] == TEAM_OBSERVER_SENTINEL as u32)
}

/// 反查表快照（产品承载·任务记录 U-7）：从槽表现算＝活跃占用槽
/// （slot_status==2∧team≠0xc）的 color→槽序登记，其余 0xc＝NGS ctor 填充语义
/// （+0x44..+0xA3＝24×dword=0xc）。引擎运行期反查表在移槽/观战臂处的维护未取证
/// ＝REBUILD 缺省支语义对齐。
pub fn reverse_table_from_slots(slots: &[SlotRecord9B]) -> [u32; 12] {
    let mut rt = [TEAM_OBSERVER_SENTINEL as u32; 12];
    for (idx, rec) in slots.iter().enumerate() {
        if rec.slot_status == 2 && rec.team != TEAM_OBSERVER_SENTINEL && (rec.color as usize) < 12 {
            rt[rec.color as usize] = idx as u32;
        }
    }
    rt
}

/// `FUN_6f2834c0` 解包后的校验段（E-0342 K2、E-0287 O2）。
/// 要求记录非空、条数至少为带 `+0x11`，占位记录的人类 pid 与电脑旗恰一非零，
/// 且占位的人类 pid 唯一。世界应用体另检查收集得到的活跃数和总数。
pub fn validate_slot_records(records: &[SlotRecord9B], capacity: u8) -> bool {
    if records.is_empty() || records.len() < usize::from(capacity) {
        return false;
    }
    for (i, rec) in records.iter().enumerate() {
        if rec.slot_status != 2 {
            continue;
        }
        let pid_nz = rec.player_id != 0;
        let comp_nz = rec.is_computer != 0;
        if pid_nz == comp_nz {
            return false;
        }
        if !pid_nz {
            continue;
        }
        // 占位玩家号查重（0x6f283520–0x6f283528 `cmp bl,[eax]` 遍历形）。
        for prev in &records[..i] {
            if prev.slot_status == 2 && prev.player_id == rec.player_id {
                return false;
            }
        }
    }
    true
}

/// 9B 槽记录带（NGS+0x18 带基的 Rust 承载；带内布局 {+0 count 镜像 dword,
/// +4 count dword, +8 记录基址, +0xc 散字段 dword, +0x10 旗 byte, +0x11 容量
/// byte}——旗/容量两域在 [`GameSetupSlots`] 顶层字段承载 [`NGS_FLAGS_OFF`]/
/// [`NGS_CAPACITY_OFF`]，散字段见 [`NGS_BAND_FIELD_C_OFF`]）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotBand {
    /// 带首 dword（+0x18·count 镜像——写值域 {0,count}·T1 只写镜像字段裁定·
    /// 写站 0x6f23002c/0x6f286bdd/0x6f8419ae 清零支）。
    pub count_mirror: u32,
    /// count（+0x1c·`FUN_6f282df0` 读域）。
    pub count: u32,
    /// 9B 记录（+0x20 base 指向的记录带·Rust 承载内化）。
    pub records: Vec<SlotRecord9B>,
    /// 带散字段 dword（+0x24＝带+0xc·装载同位拷贝域·FUN_6f281ec0 站 0x6f281f3c）。
    pub field_c: u32,
}

impl SlotBand {
    /// 带全清（`FUN_6f2822d0` 五字段清的带侧三字段：带首/count/base；
    /// REBUILD esi==0 支三清站 0x6f282b83/0x6f282b8a/0x6f282b91 同形）。
    pub fn clear(&mut self) {
        self.count_mirror = 0;
        self.count = 0;
        self.records.clear();
    }

    /// 带重建核（`FUN_6f230010`·thiscall(带,new_count)＝S5 全形）：new_count×9
    /// 分配→[带+0]=new_count（站 0x6f23002c）→min(new,old) 保留拷贝（cmovb·
    /// movq 8B＋第 9B byte）→[带+8]=新 base（站 0x6f230033）。base 在本承载内化。
    pub fn rebuild_preserving(&mut self, new_count: usize) {
        let keep = new_count.min(self.records.len());
        let mut records = vec![SlotRecord9B::decode([0; 9]); new_count];
        records[..keep].copy_from_slice(&self.records[..keep]);
        self.records = records;
        self.count_mirror = new_count as u32;
    }

    /// 整带拷贝（`FUN_6f286bd0`·thiscall(带,count,源带)＝S9 带首三字段全形）：
    /// [带+0]=count（站 0x6f286bdd·重分配前）→count×9 重分配→逐记录 9B 全拷贝
    /// （movq 8B＋第 9B byte）→[带+8]=新 base（站 0x6f286bfa）→[带+4]=count
    /// （站 0x6f286c31）。
    pub fn copy_from_band(&mut self, count: usize, src: &SlotBand) {
        let n = count.min(src.records.len());
        self.records = src.records[..n].to_vec();
        self.count_mirror = count as u32;
        self.count = count as u32;
    }
}

/// CNetGlueGameSetup 槽域模型（NGS 单例的 headless 承载＝带＋中继/反查表＋旗/
/// 容量/对局型；[`NGS_OBJECT_SIZE`]=0xB4 域界内）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameSetupSlots {
    /// REBUILD 置位域（NGS+0x14·站 0x6f282b56 写 1）。
    pub rebuild_gate: u32,
    /// 对局型（NGS+0xc·`FUN_6f2822d0` `[+0xc]`←arg 一次写定·R419）。
    pub game_type: u8,
    /// 9B 槽记录带（NGS+0x18）。
    pub band: SlotBand,
    /// 旗 byte（NGS+0x28·位0=w3i 旗 0x40 经 0x100000·位1=w3i 旗 0x20 经
    /// 0x200000·位2=REBUILD arg2）。
    pub flags: u8,
    /// 容量 byte（NGS+0x29·REBUILD arg1 低字节站 0x6f282bab）。
    pub capacity: u8,
    /// 中继表（NGS+0x44：[槽序]→玩家索引；ctor 填 0xc·收集器填充）。
    pub relay: [u32; 12],
    /// 反查表（NGS+0x74：[色]→槽序；ctor 填 0xc·`FUN_6f286d70` 双维护）。
    pub reverse: [u32; 12],
}

impl GameSetupSlots {
    /// NGS ctor 填充语义（`FUN_6f27ed60` 填 +0x44..+0xA3＝24×dword=0xc·R403
    /// 事实㉞）：中继表与反查表初始全 0xc。
    pub fn new() -> Self {
        Self {
            rebuild_gate: 0,
            game_type: 0,
            band: SlotBand::default(),
            flags: 0,
            capacity: 0,
            relay: [TEAM_OBSERVER_SENTINEL as u32; 12],
            reverse: [TEAM_OBSERVER_SENTINEL as u32; 12],
        }
    }

    /// 带全清体（`FUN_6f2822d0`·T2 全形）：`[+0xc]`←arg（对局型）→谓词
    /// `FUN_6f282b20`（=[+0xc]==0）真直返→count 比对相等跳过→非零支带三清→
    /// 公共落点 [+0x24]=0/`[+0x29]`=0（cap 清零）。
    pub fn clear_band(&mut self, game_type: u8) {
        self.game_type = game_type;
        if game_type == 0 {
            return;
        }
        if self.band.count == 0 {
            return;
        }
        self.band.clear();
        self.band.field_c = 0;
        self.capacity = 0;
    }

    /// REBUILD 主链（`FUN_6f282b40`·R423 定谳③全形＋F 事实㉙值源链）。
    ///
    /// 序（R 定谳③ 站序）：`[NGS+0x14]`=1（`rebuild_gate`）→收集
    /// （`FUN_6f282d40`→中继表填充·返回活跃数）→活跃数==count 相等早退→
    /// 活跃数==0 支带三清→活跃数≠0 支带重建（min(new,old) 保留）→count 写→
    /// cap←arg1 低字节→旗位 {位0←w3i 旗 0x40·位1←w3i 旗 0x20·位2←arg2}→
    /// **位1 分立互斥分支**（活跃支门=`FUN_6f282ae0`=[+0x28]&2·R402 事实㉙；
    /// 位1 真→活跃支逐槽 {+3,+4,+6,+5,+8}＋反查表写；假→缺省记录加队伍、残障 getter）→
    /// 电脑占槽尾臂（[`Self::computer_occupy_tail_arm`]·对局型==2）。
    ///
    /// 带＝活跃玩家压缩序（`FUN_6f230010` 重建到活跃数条·R402「9B 槽表＝活跃
    /// 玩家压缩序」定谳）。对局型（`game_type`）由调用方按 `FUN_6f2822d0` 一次
    /// 写定语义预先设置。
    ///
    /// 返回 false＝相等早退（0x6f282b65 `cmp esi,[+0x1c]` 零变化）。
    #[allow(clippy::too_many_arguments)]
    pub fn rebuild(
        &mut self,
        players: &[SlotPlayerState],
        include_observers: bool,
        cap_arg: u8,
        w3i_custom_forces: bool,
        w3i_fixed_player: bool,
        arg2: bool,
        team_count: u8,
        layout_custom: bool,
    ) -> bool {
        self.rebuild_gate = 1;
        // 收集器（GS+0x44 中继表填充·edx 出参覆写回计数参）。
        let active = collect_active_player_indexes(players, include_observers);
        self.relay = [TEAM_OBSERVER_SENTINEL as u32; 12];
        for (slot_idx, &player_idx) in active.iter().enumerate() {
            self.relay[slot_idx] = player_idx as u32;
        }
        let new_count = active.len();
        // 相等早退（站 0x6f282b65 cmp esi,[edi+0x1c]）。
        if new_count as u32 == self.band.count {
            return false;
        }
        // 活跃数==0 支（esi==0：释放 blob＋带首/count/base 三清）。
        if new_count == 0 {
            self.band.clear();
            return true;
        }
        // esi≠0 支：带重建（FUN_6f230010·min(new,old) 保留）→count 写（站
        // 0x6f282ba3）→cap 写（站 0x6f282bab）→旗位三站（0x6f282bae/bbe/bda）。
        self.band.rebuild_preserving(new_count);
        self.band.count = new_count as u32;
        self.capacity = cap_arg;
        let mut flags = 0u8;
        if w3i_custom_forces {
            flags |= 0x01;
        }
        if w3i_fixed_player {
            flags |= 0x02;
        }
        if arg2 {
            flags |= 0x04;
        }
        self.flags = flags;
        // 活跃支/缺省支＝位1 分立互斥分支（R402 事实㉙：活跃支门＝`FUN_6f282ae0`
        // ＝[+0x28]&2；R403 事实㉝布线定谳＝位1=w3i 旗 0x20 固定玩家设置旗）——
        // 位1 真→活跃支逐槽五域 getter＋反查表；假→缺省记录加队伍、残障 getter。带＝活跃
        // 玩家压缩序（FUN_6f230010 重建到活跃数条·R402「9B 槽表＝活跃玩家压缩
        // 序」定谳），带内每条对应一个活跃槽位。
        if self.flags & 0x02 != 0 {
            // 活跃支：未记四域（rec[0]/rec[1]/rec[7]·任务记录 U-6）＝缺省常量基底
            // 承载＋占用语义 rec[2]=2（产品语义必需最小承载·U-1）。
            for rec in &mut self.band.records {
                *rec = default_slot_record();
                rec.slot_status = 2;
            }
            // 活跃支逐槽 {+3=FUN_6f281ba0/+4=FUN_6f281cc0/+6=FUN_6f281c70/
            // +5=FUN_6f281b60/+8=FUN_6f281c20}＋尾 `FUN_6f286d70(色,idx)`（证据序）。
            for (slot_idx, &player_idx) in active.iter().enumerate() {
                let player = &players[player_idx as usize];
                let rec = &mut self.band.records[slot_idx];
                rec.is_computer = u8::from(player.is_computer);
                rec.team = team_getter(player, layout_custom, team_count);
                rec.race = race_getter(player);
                rec.color = color_getter(self.relay[slot_idx], player);
                rec.handicap = handicap_getter(player);
                write_reverse_table(&mut self.reverse, rec.color, slot_idx as u32);
            }
        } else {
            // 0x6f282c5d..0x6f282c7d：缺省记录的活跃槽仍读取队伍和残障。
            for (rec, player_index) in self.band.records.iter_mut().zip(active) {
                let player = &players[player_index as usize];
                *rec = default_slot_record();
                rec.team = team_getter(player, layout_custom, team_count);
                rec.handicap = handicap_getter(player);
            }
        }
        // 电脑占槽尾臂（FUN_6f282b40 尾 0x6f282d20..0x6f282d2b）。
        self.computer_occupy_tail_arm();
        true
    }

    /// 非固定玩家分支的电脑占槽尾臂（`FUN_6f282b40` 尾站段 0x6f282cf1..0x6f282d2b）：
    /// `[GS+0xc]==2`（对局型 2）门→占槽 1..min(count,2)−1（对局型 2 且 count≥2
    /// 时即槽 1）经 `FUN_6f283ca0` 占槽处理＝非自定义支 `FUN_6f281aa0` 首空闲色
    /// （F 事实㉛ E8 站 0x6f283d21）；FUN_6f283ca0 其余细节未在档＝沿留。
    pub fn computer_occupy_tail_arm(&mut self) {
        if self.band.count >= 2 {
            self.occupy_default_local_slot(1, 0, true);
        }
    }

    /// Non-fixed 6f283ca0 arm: keep the team's getter value and claim a free color.
    pub fn occupy_default_local_slot(&mut self, index: usize, pid: u8, computer: bool) -> bool {
        if self.game_type != 2
            || self.flags & 2 != 0
            || (pid == 0) != computer
            || u32::from(pid) > NGS_CAPACITY_GATE
        {
            return false;
        }
        let Some(rec) = self.band.records.get_mut(index) else {
            return false;
        };
        if rec.slot_status != 0 {
            return false;
        }
        let Some(color) = find_first_free_color(&self.reverse) else {
            return false;
        };
        rec.player_id = pid;
        rec.download_percent = 100;
        rec.slot_status = 2;
        rec.is_computer = u8::from(computer);
        rec.color = color;
        rec.race = default_slot_record().race;
        rec.ai_difficulty = 1;
        rec.handicap = 100;
        write_reverse_table(&mut self.reverse, color, index as u32);
        true
    }

    /// 校验不变式（`FUN_6f2834c0` 校验段·[capacity]＝带 cap 域）。
    pub fn validate(&self) -> bool {
        validate_slot_records(&self.band.records, self.capacity)
    }
}

/// 9B 槽记录集装载（旧 7B/新 8B→9B 补齐·E-0287 增补 O 事实 O4）：旧格式
/// 7B→9B 补 {byte+7=1（电脑类型缺省）, byte+8=0x64（handicap 缺省 100）}；
/// 新格式 8B→9B 补 byte+8=0x64。
pub fn load_slot_records_7b(raw: &[[u8; 7]]) -> Vec<SlotRecord9B> {
    raw.iter()
        .map(|r| {
            let mut rec = [0u8; 9];
            rec[..7].copy_from_slice(r);
            rec[7] = 1;
            rec[8] = 0x64;
            SlotRecord9B::decode(rec)
        })
        .collect()
}

/// 8B→9B 装载（补 byte+8=0x64·同上）。
pub fn load_slot_records_8b(raw: &[[u8; 8]]) -> Vec<SlotRecord9B> {
    raw.iter()
        .map(|r| {
            let mut rec = [0u8; 9];
            rec[..8].copy_from_slice(r);
            rec[8] = 0x64;
            SlotRecord9B::decode(rec)
        })
        .collect()
}
