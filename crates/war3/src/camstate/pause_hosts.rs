//! 面二增补（刀19）：暂停-恢复编排契约模型层（宿主站/字段写/虚调/门链的形状照录）。

use super::*;

// ===== 面二增补（刀19，2026-11-13）：暂停-恢复编排契约模型层 =====
//
// 纯消费转录（零新取证）：宿主站直调/字段写/虚调/门链均按
// evidence/summaries/e0213-pause.txt ⑤「Pause/Unpause 13 宿主全体」与
// ⑦「发送包装 FUN_6f351d50/会话暂停对 FUN_6f284b10·c60/发送尾站 FUN_6f30f1b0」
// 伪码语序照录；E-0213 面二档文为导览。业务触发源/分支极性的业务名语义=沿留
// （e0213.md 未决），本层只录形状不猜语义。
//
// 体距：Esc 四站/恢复四站/切换钮=摘要 procedure_info 精确值；
// 会话带两站与中枢=扫描窗上限（body_bytes 为窗非精确体距，测试按窗核对）。
// `calls` 全集为测试侧机械核对基准（体内 E8 rel32 目标 ⊇ 伪码直调全集）。

/// 字段写站基址。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteBase {
    /// FUN_6f34f3a0 返回的 CGameUI 基址。
    CGameUI,
    /// 宿主 this。
    This,
    /// 前序调用返回对象（语境见 shape 注记）。
    RetObj,
    /// 全局 DAT（值=VA）。
    Dat(u32),
}

/// 编排宿主站（形状级；分支结构线性化进 `shape`，非 CFG 重建）。
#[derive(Clone, Copy, Debug)]
pub struct HostModel {
    pub name: &'static str,
    pub va: u32,
    /// procedure_info 体距（无登记者=扫描窗上限 0x300）。
    pub body_bytes: u32,
    /// 伪码直调全集（语序；含门内/分支内）。
    pub calls: &'static [u32],
    /// 发送核（暂停=FUN_6f27df60/恢复=FUN_6f3496b0；切换钮=0 双支）。
    pub send_core: u32,
    /// 常量字段写序（指针存留 shape 注记）。
    pub writes: &'static [(WriteBase, u16, u32)],
    /// this 域对象虚调（宿主偏移, vt 槽）。
    pub vcalls: &'static [(u16, u16)],
    /// 返回对象虚调（vt 槽）。
    pub vcalls_ret: &'static [u16],
    /// 伪码分支形状注记（门极性/支结构）。
    pub shape: &'static str,
}

/// EscMenu 域四暂停入口（e0213 面二宿主带；业务触发源=未决）。
pub const PAUSE_HOSTS: [HostModel; 4] = [
    HostModel {
        name: "EscPauseA",
        va: 0x6f38_ba80,
        body_bytes: 248,
        calls: &[
            0x6f0b_73b0,
            0x6f39_8520,
            0x6f39_1700,
            0x6f30_e910,
            0x6f30_e9a0,
            0x6f34_f3a0,
            0x6f33_bc20,
            0x6f27_df60,
            0x6f30_eb20,
            0x6f33_b500,
            0x6f3a_92f0,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::CGameUI, 0x25c, 1)],
        vcalls: &[(0x10, 0xd4), (0xc, 0xd4)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→0b73b0(4)→398520→391700→tag 门 6f30e910()==0→支1\
            〔vcall[this+0x10]+0xd4→6f30e9a0()==0→getter+媒体停 6f33bc20+发 6f27df60\
            +CGameUI+0x25c=1｜else 6f30eb20 旗标翻转〕；else〔6f33b500→6f3a92f0\
            →vcall[this+0xc]+0xd4〕",
    },
    HostModel {
        name: "EscPauseB",
        va: 0x6f38_bbf0,
        body_bytes: 302,
        calls: &[
            0x6f34_f3a0,
            0x6f0c_a020,
            0x6f36_9810,
            0x6f36_d230,
            0x6f30_e9a0,
            0x6f30_e910,
            0x6f33_bc20,
            0x6f27_df60,
            0x6f33_b500,
            0x6f30_e3c0,
            0x6f30_eb20,
            0x6f39_1920,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::CGameUI, 0x25c, 1), (WriteBase::This, 0x24, 1)],
        vcalls: &[],
        vcalls_ret: &[0xd4],
        shape: "getter→6f0ca020(1) 非 0→vcall[ret]+0xd4→[CGameUI+0x3bc]!=0 门→6f369810(1,0,0)\
            +6f36d230(0,0,0)→6f30e9a0()==0:〔6f30e910()==0→6f33bc20+发 6f27df60\
            +CGameUI+0x25c=1｜else 6f33b500〕｜else(6f30e9a0()!=0): 6f30e3c0()==0\
            →6f30eb20+this+0x24=1→尾 6f391920(1)",
    },
    HostModel {
        name: "EscPauseC",
        va: 0x6f38_bd50,
        body_bytes: 432,
        calls: &[
            0x6f34_f3a0,
            0x6f0b_73b0,
            0x6f39_1700,
            0x6f39_3530,
            0x6f36_9810,
            0x6f36_d230,
            0x6f09_09c0,
            0x6f0b_d8a0,
            0x6f30_e910,
            0x6f33_bc20,
            0x6f27_df60,
            0x6f30_e9a0,
            0x6f33_b500,
            0x6f34_f230,
            0x6f02_6190,
            0x6f3a_bde0,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[
            (WriteBase::CGameUI, 0x25c, 1),
            (WriteBase::Dat(0x6fbe_4238), 0x3c4, 0),
        ],
        vcalls: &[(0xc, 0x08), (0xc, 0xd0), (0xc, 0xd4)],
        vcalls_ret: &[],
        shape: "getter→DAT_6fbba0d0 门→391700→393530(0)→369810/36d230→[this+0xc]==0 门\
            〔6f0909c0 帧建存 this+0xc（ret 指针存）→6f0bd8a0(4,CGameUI+0xb4,4,0,\
            0x3d83126f,1)→vcall[this+0xc]+0x08(0x1a00cb,0x1a00cb)→vcall[this+0xc]+0xd0〕\
            →tag 门 6f30e910()==0→6f33bc20+发 6f27df60→6f30e9a0()==0→CGameUI+0x25c=1\
            ｜else 6f33b500→6f34f230(0,1)→DAT_6fbe4238==0 惰性 6f026190（ret 指针存）\
            →[DAT_6fbe4238+0x3c4]=0→6f3abde0→vcall[this+0xc]+0xd4",
    },
    HostModel {
        name: "EscPauseD",
        va: 0x6f38_bf00,
        body_bytes: 275,
        calls: &[
            0x6f0b_73b0,
            0x6f39_8520,
            0x6f34_da20,
            0x6f34_6a60,
            0x6f39_1700,
            0x6f36_9810,
            0x6f36_d230,
            0x6f30_e910,
            0x6f27_df60,
            0x6f30_e9a0,
            0x6f34_ebd0,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::CGameUI, 0x25c, 1)],
        vcalls: &[(0xc, 0xd4)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→398520→[this+0xc] 非 0 且 byte[obj+0x2c]&3→vcall+0xd4\
            →6f34da20→6f346a60(1)→391700→369810/36d230→tag 门 6f30e910()==0\
            →发 6f27df60→6f30e9a0()==0→CGameUI+0x25c=1→6f34ebd0(0,0,1)（无媒体停调用）",
    },
];

/// 会话带玩家离场暂停路两站（raw j；`FUN_6f30f9a0(*this+0x10)` 门序）。
pub const SESSION_LEAVE_HOSTS: [HostModel; 2] = [
    HostModel {
        name: "SessLeavePauseA",
        va: 0x6f28_4b10,
        body_bytes: 0x300, // 扫描窗（体距未登记）
        calls: &[
            0x6f30_f9a0,
            0x6f2e_e6b0,
            0x6f34_f3a0,
            0x6f35_51a0,
            0x6f0e_2df0,
            0x6f30_e910,
            0x6f27_ed20,
            0x6f27_df60,
            0x6f1c_3330,
            0x6f30_de80,
            0x6f24_2830,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::RetObj, 0x270, 2)],
        vcalls: &[],
        vcalls_ret: &[0x18],
        shape: "6f30f9a0([this+0x10])→[+0x10]==0 门→6f2ee6b0 会话复位（E-0177 锚）→getter\
            →6f3551a0→vcall[ret]+0x18(1)→DAT_6fbe4238!=0 门→6f0e2df0()==0\
            →tag 门 6f30e910()==0→6f27ed20(1)+发 6f27df60→逐玩家 i<0xc: r=6f1c3330(i)\
            →[r+0x268]==0∧[r+0x270]==1→6f30de80()=='\\0'→6f242830+[r+0x270]=2",
    },
    HostModel {
        name: "SessLeavePauseB",
        va: 0x6f28_4c60,
        body_bytes: 0x300, // 扫描窗
        calls: &[
            0x6f30_f9a0,
            0x6f2e_e6b0,
            0x6f34_f3a0,
            0x6f35_51a0,
            0x6f1c_a740,
            0x6f0e_2df0,
            0x6f30_e910,
            0x6f27_ed20,
            0x6f27_df60,
            0x6f1c_3330,
            0x6f30_de80,
            0x6f24_2830,
        ],
        send_core: pause_vtables::FN_SEND_PAUSE,
        writes: &[(WriteBase::RetObj, 0x270, 2)],
        vcalls: &[],
        vcalls_ret: &[0x18],
        shape: "同 SessLeavePauseA 序，前置 6f1ca740；发送支门序一致\
            （6f0e2df0()==0→6f30e910()==0→6f27ed20(1)+发 6f27df60）",
    },
];

/// 恢复四入口（EscMenu 域对称站；媒体恢复族+恢复核）。
pub const RESUME_HOSTS: [HostModel; 4] = [
    HostModel {
        name: "ResumeA",
        va: 0x6f39_07a0,
        body_bytes: 232,
        calls: &[
            0x6f0b_74c0,
            0x6f39_8520,
            0x6f39_2180,
            0x6f30_e910,
            0x6f30_e9a0,
            0x6f34_96b0,
            0x6f30_e3c0,
            0x6f30_eb20,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[],
        vcalls: &[(0xc, 0xd0), (0x10, 0xd0)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→0b74c0(4)→398520→6f392180 媒体恢复→tag 门 6f30e910()!=0\
            →vcall[this+0xc]+0xd0 ret｜vcall[this+0x10]+0xd0→6f30e9a0()==0\
            →6f30e910()==0→发 6f3496b0｜else 6f30e3c0()!=0→6f30eb20",
    },
    HostModel {
        name: "ResumeB",
        va: 0x6f39_0910,
        body_bytes: 329,
        calls: &[
            0x6f0b_74c0,
            0x6f34_f3a0,
            0x6f36_97c0,
            0x6f36_c240,
            0x6f0c_a020,
            0x6f39_1920,
            0x6f30_e9a0,
            0x6f30_e910,
            0x6f34_96b0,
            0x6f30_e3c0,
            0x6f30_eb20,
            0x6f34_f8b0,
            0x6f34_f820,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[
            (WriteBase::RetObj, 0x1c4, 1),
            (WriteBase::This, 0x24, 0),
            (WriteBase::RetObj, 0x24, 0),
        ],
        vcalls: &[],
        vcalls_ret: &[0xd0, 0xd4, 0x64],
        shape: "getter→[CGameUI+0x3bc]!=0 门→6f3697c0+6f36c240+[r+0x1c4]=1→6f0ca020(1) 非 0\
            →[CGameUI+0x1ac]==0?vcall[ret]+0xd0:vcall[ret]+0xd4→6f391920(0)\
            →6f30e9a0()==0→6f30e910()==0→发 6f3496b0｜else 6f30e3c0()!=0∧[this+0x24]!=0\
            →6f30eb20+[this+0x24]=0→6f34f8b0/6f34f820 尾站〔[r+0x24]=0+vcall[ret]+0x64 ×2〕",
    },
    HostModel {
        name: "ResumeC",
        va: 0x6f39_0a80,
        body_bytes: 175,
        calls: &[
            0x6f0b_74c0,
            0x6f39_8520,
            0x6f36_97c0,
            0x6f39_2180,
            0x6f30_e910,
            0x6f34_96b0,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[],
        vcalls: &[(0xc, 0xd0)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→vcall[this+0xc]+0xd0→398520→6f3697c0→398520→6f392180\
            →tag 门 6f30e910()==0→发 6f3496b0",
    },
    HostModel {
        name: "ResumeD",
        va: 0x6f39_0b30,
        body_bytes: 189,
        calls: &[
            0x6f0b_74c0,
            0x6f39_8520,
            0x6f36_97c0,
            0x6f39_2180,
            0x6f34_ebd0,
            0x6f30_e910,
            0x6f34_96b0,
        ],
        send_core: pause_vtables::FN_SEND_UNPAUSE,
        writes: &[],
        vcalls: &[(0xc, 0xd0)],
        vcalls_ret: &[],
        shape: "DAT_6fbba0d0 门→398520→[this+0xc]!=0 门→vcall[this+0xc]+0xd0→6f3697c0\
            →6f392180→6f34ebd0(1,0,0)→tag 门 6f30e910()==0→发 6f3496b0",
    },
];

/// 编排中枢 FUN_6f351d50（this=CGameUI，param=命令对象；+0x10=暂停旗读）。
pub const HUB: HostModel = HostModel {
    name: "PauseHub",
    va: 0x6f35_1d50,
    body_bytes: 0x300, // 扫描窗
    calls: &[
        0x6f34_2ef0,
        0x6f36_2120,
        0x6f36_c240,
        0x6f36_d230,
        0x6f30_e910,
        0x6f30_e9a0,
        0x6f27_ed20,
        0x6f27_df60,
        0x6f30_11a0,
        0x6f34_96b0,
        0x6f30_e3c0,
        0x6f30_eb20,
        0x6f35_5620,
        0x6f39_c920,
    ],
    send_core: 0, // 双支（暂停 6f27df60/恢复 6f3496b0 皆构造后直调）
    writes: &[(WriteBase::RetObj, 0x1c0, 0), (WriteBase::RetObj, 0x1c4, 1)],
    vcalls: &[],
    vcalls_ret: &[],
    shape: "[CGameUI+0x254]!=0 门→6f342ef0→r=[CGameUI+0x3bc]→param+0x10==0（暂停支）\
        〔r!=0→6f362120+6f36c240+[r+0x1c0]=0+6f36d230(0,0,0)〕｜else（恢复支）\
        〔r!=0→6f36c240+[r+0x1c4]=1〕→tag 门 6f30e910()==0→6f30e9a0()==0:\
        〔暂停支 6f27ed20(1)+6f27df60｜恢复支 [CGameUI+0x25c]==0∧[+0x260]==0 双零门\
        →6f3011a0(2)+6f3496b0〕｜else（非对局）:〔暂停支 6f30e3c0()==0→6f30eb20｜\
        恢复支 双零门→6f355620()!=0∧6f39c920()!=0→ret 1；6f30e3c0()!=0→6f30eb20〕",
};

/// UI 切换钮（+0x170 翻转状态机；vtable 双引用站）。
pub const TOGGLE: HostModel = HostModel {
    name: "UiToggle",
    va: 0x6f3a_53b0,
    body_bytes: 197,
    calls: &[pause_vtables::FN_SEND_PAUSE, pause_vtables::FN_SEND_UNPAUSE],
    send_core: 0, // 双支
    writes: &[],
    vcalls: &[(0x190, 0x10c)],
    vcalls_ret: &[],
    shape: "[this+0x170]==0→6f27df60（Pause 支）｜else→6f3496b0（Unpause 支）\
        →尾 vcall[[this+0x190]]+0x10c(0)（面板禁用；0x190=帧指针域）",
};

/// 全部编排站遍历（暂停四+会话带二+恢复四+中枢+切换钮）。
pub fn pause_family_hosts() -> impl Iterator<Item = &'static HostModel> {
    PAUSE_HOSTS
        .iter()
        .chain(SESSION_LEAVE_HOSTS.iter())
        .chain(RESUME_HOSTS.iter())
        .chain(std::iter::once(&HUB))
        .chain(std::iter::once(&TOGGLE))
}

/// 暂停编排域常量（伪码读/写站偏移照录；业务名未证不猜）。
pub mod pause_flags {
    /// CGameUI+0x25c：暂停发送支写 1（四暂停入口）。
    pub const CGAMEUI_PAUSE_SENT: u16 = 0x25c;
    /// CGameUI+0x260：中枢恢复支双零门之二（与 0x25c 成对）。
    pub const CGAMEUI_HUB_RESUME_GATE_B: u16 = 0x260;
    /// CGameUI+0x1ac：ResumeB 显隐分支读。
    pub const CGAMEUI_PANEL_VIS: u16 = 0x1ac;
    /// minimap 对象旗（+0x1c0 暂停支写 0 / +0x1c4 恢复支写 1；+0x3bc=对象指针域）。
    pub const CGAMEUI_MINIMAP_PAUSE: u16 = 0x1c0;
    pub const CGAMEUI_MINIMAP_RESUME: u16 = 0x1c4;
    pub const CGAMEUI_LISTENER_OBJ: u16 = 0x3bc;
    /// EscPauseC 帧建绑定键（6f0bd8a0 imm 0x3d83126f；宿主域 CGameUI+0xb4）。
    pub const ESC_PANEL_BIND_KEY: u32 = 0x3d83_126f;
    /// 会话带逐玩家记录域（+0x268==0 ∧ +0x270==1 → 写 2；扫描 0..0xc 槽）。
    pub const PLAYER_RECORD_A: u16 = 0x268;
    pub const PLAYER_RECORD_B: u16 = 0x270;
    pub const PLAYER_RECORD_DONE: u32 = 2;
    pub const SLOT_SCAN_COUNT: u32 = 0xc;
    /// 切换钮域（+0x170 翻转 / +0x190 帧指针 / vt+0x10c 禁用槽）。
    pub const TOGGLE_STATE: u16 = 0x170;
    pub const TOGGLE_FRAME_PTR: u16 = 0x190;
    pub const TOGGLE_DISABLE_VT: u16 = 0x10c;
    /// 面板小旗（EscPauseB 写 1 ↔ ResumeB 清 0；this 域）。
    pub const PANEL_FLAG: u16 = 0x24;
}

/// 切换钮支选择（+0x170==0→暂停支发送核；非 0→恢复支发送核）。
pub fn toggle_branch(panel_state: u32) -> u32 {
    if panel_state == 0 {
        pause_vtables::FN_SEND_PAUSE
    } else {
        pause_vtables::FN_SEND_UNPAUSE
    }
}

/// 引擎暂停旗标翻转形（FUN_6f30eb20：`+0x22bc = (+0x22bc==0)`；读取=FUN_6f30e3c0）。
pub fn pause_flag_flip(cur: u32) -> u32 {
    (cur == 0) as u32
}

/// 媒体停族（暂停入口直调）↔ 媒体恢复族（恢复入口直调）——档文对称定性为族级；
/// 逐名一对一映射未证（不猜）。
pub const MEDIA_STOP_FAMILY: [u32; 2] = [0x6f33_bc20, 0x6f33_b500];
pub const MEDIA_RESUME_FAMILY: [u32; 2] = [0x6f39_2180, 0x6f36_97c0];
/// FUN_6f391920 偏好应用实参对（EscPauseB=1 / ResumeB=0；伪码实参）。
pub const AUDIO_PREF_ARG_PAUSE: u32 = 1;
pub const AUDIO_PREF_ARG_RESUME: u32 = 0;

/// 发送门 FUN_6f30f1b0 原始门形（raw j 伪码语序转录）：
/// 进入追加路径 = (发送槽==[状态+0x610]) ∧ (2 < [槽*0x304+0x278]) ∧ (vt+0x24 查询量!=0)；
/// 预算窗（0x3ff 溢出处理/0x400 内落写）与 E-0210 事实④同构。
///
/// ⚠ 勘误候选（归刀3/归属窗复核）：e0213 面二「2<x（已终局→拒发）」标注与 raw
/// 控制流方向相反——raw 为三条件全真才进追加（E-0210「turn 门 >2」同向）。
/// `+0x278` 值域业务语义=未决沿留；本函数只转录形状不改判语。
pub fn send_gate_proceeds(slot_match: bool, record: u32, queried_nonempty: bool) -> bool {
    slot_match && record > 2 && queried_nonempty
}
