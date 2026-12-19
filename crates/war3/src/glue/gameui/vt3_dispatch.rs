//! CGameUI vt[3] 事件分发模型层（`glue::gameui::vt3_dispatch`；E-0246 增补批 w 可写刀
//! 「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层」消费写码窗 MENU-ARMHOSTS-W，
//! menu 台账 R493，2026-12-19；纯消费零 REA job 零 War3.exe 零运行期探针
//! 零视觉判读）。
//!
//! ①**定位**：对局内 UI 宿主 CGameUI（[`super`]）主虚表槽 3 是事件分发体
//!   `FUN_6f3519c0`——以事件对象的 `[evt+8]` 事件码为键，把事件尾跳给跳表臂
//!   宿主、特支/域臂宿主或当前 handler。本模块只收**路由面**：事件码→去向的
//!   决策树、id→臂→宿主主表、各宿主的身份整流锚与进入通道 census。**不承载
//!   各宿主的行为语义**（按臂消费刀各自转录），也不转发事件（零执行面）。
//!
//! ②**证据锚**（`docs/evidence/e0246.md` 增补批 v 事实②／批 w 事实①②④＋勘正
//!   候选四笔／批 x S2／批 y S1；摘要 `evidence/summaries/e246{v-runaway,
//!   w-armhosts,x-hotkeychain,y-frontline2}.txt`；探针
//!   `evidence/parsers/probe_e246{v,w,x,y}_*_ev.py`）：
//!   - 分发体 extent [0x6f3519c0,0x6f351d42)＝P1 0x22C/176 条＋跳表 `0x6f351bec`
//!     33 项＋P3 0xD2/49 条；直接 E8 callers 全零（纯 vt[3] 虚调间接面）。
//!   - 臂块 [0x6f3519ef,0x6f351b18) stride 9B＝`mov [ebp+8],edx; pop ebp; jmp rel32`
//!     （栈参回写事件指针原值）；入臂前 44 条零 ECX 写＝ECX=this=CGameUI 保持。
//!   - 登记表 [`hosts`]：`ARMS` 33 项／`HOST_BODIES` 30 体（合计 911 条）／
//!     `SPECIAL_HOSTS` 4 体（合计 741 条）——身份与整流锚，机械产出零手抄。
//!
//! ③**机械/语义转录**：[`route`]＝P1 界检与域臂段决策树逐句——`cmp eax,0x10065;
//!   ja`／`cmp eax,0x10064; jae`／`cmp eax,0x20; ja`／`jmp [eax*4+0x6f351bec]`，其后
//!   域臂段全部为对 eax 的**无符号** cmp/jcc（`ja/jae/jb/jbe/je/jne`）。八段码同入
//!   转发门块 `0x6f351b93`（`cmp [ecx+0x1ac],0`→`[ecx+0x1b4]`→`jmp [eax+0xc]`）；
//!   两个特支与两个域臂各由域臂段 `jmp rel32` 尾跳进宿主；其余落
//!   `mov eax,1; pop ebp; ret 4`。
//!
//! ④**显式未决/UNPROVEN**（不猜，登记面）：语义名族沿留（登记表行注只引探针
//!   PASS 行 join 标签，不是业务命名）；各宿主 own-body 行为、A 段 CGameState
//!   查询族与 SEH 面不建模；转发门块的状态相关行为归 E-0335 既有
//!   `game_input::handler_stack::slot3_gate`（`game_input→glue` 已有依赖，本模块
//!   不反向引用——等价关系在契约套件钉死）；id0 宿主 ret 站址与 id28（P3）E8
//!   站址在档未钉＝不登记；事件码的运行期到达谱归他机。
//!
//! 验收＝`tests/gameui_vt3_dispatch_e0246w.rs`。

use crate::camstate::HUB as PAUSE_HUB;
use crate::glue::gameui::cine_state::targets as cine;
use crate::glue::gameui::domain;

mod hosts;
pub use hosts::{
    Arm, HostBody, SpecialHost, ARMS, ARM_BLOCK_FIRST, ARM_HEAD_BYTES, ARM_STRIDE, HOST_BODIES,
    ID0_HOST_CALLS, SPECIAL_HOSTS,
};

/// VA 锚（vt 基／分发体／跳表／已闭三臂界自 [`cine`] const join 单源——R492 落库的
/// `[0x180]` 域机锚；本刀不重写）。
pub mod targets {
    use super::{cine, hosts, PAUSE_HUB};

    /// CGameUI 主 vtable `0x6f98c3ec`（批 u S2／批 v S2）。
    pub const CGAMEUI_VT: u32 = cine::CGAMEUI_VT;
    /// vt[3] 分发体 `FUN_6f3519c0`＝P1 段起。
    pub const DISPATCHER: u32 = cine::VT3_DISPATCHER;
    /// P1 段尾＝跳表基 `0x6f351bec`（P1 0x22C/176 条）。
    pub const JUMP_TABLE: u32 = cine::VT3_JUMP_TABLE;
    /// 跳表最大 id（界检 `cmp eax,0x20; ja`）。
    pub const JUMP_TABLE_MAX_ID: u32 = cine::VT3_JUMP_TABLE_MAX_ID;
    /// P3 块起 `0x6f351c70`＝跳表尾（tbl[33] 位非代码指针＝表恰 33 项）＝id28 臂宿主。
    pub const P3_BLOCK: u32 = 0x6f35_1c70;
    /// P3 段尾 `0x6f351d42`＝分发体 extent 尾（其后垫 14cc→`0x6f351d50`）。
    pub const P3_END: u32 = 0x6f35_1d42;
    /// 臂块首址（地址序；33 臂 stride 9B）。
    pub const ARM_BLOCK_FIRST: u32 = hosts::ARM_BLOCK_FIRST;
    /// 臂步进（9B）。
    pub const ARM_STRIDE: u32 = hosts::ARM_STRIDE;
    /// 臂块尾＝域臂段起 `0x6f351b18`（`cmp eax,0x10065; ja` 靶）。
    pub const DOMAIN_SEGMENT: u32 = 0x6f35_1b18;
    /// 兜底块 `mov eax,1; pop ebp; ret 4`（站 `0x6f351bd1`）。
    pub const RETURN_ONE_SITE: u32 = 0x6f35_1bd1;
    /// 转发门块首站 `cmp dword ptr [ecx+0x1ac],0`（`0x6f351b93`）。
    pub const GATE_BLOCK: u32 = 0x6f35_1b93;
    /// 转发读站 `mov ecx,[ecx+0x1b4]`（`0x6f351ba2`）。
    pub const FORWARD_READ_SITE: u32 = 0x6f35_1ba2;
    /// 转发尾跳站 `jmp dword ptr [eax+0xc]`（`0x6f351bb2`）。
    pub const FORWARD_TAILJMP_SITE: u32 = 0x6f35_1bb2;
    /// 特支 `0x40040065` 宿主＝编排中枢 `FUN_6f351d50`（E-0213 既有正身
    /// [`crate::camstate::HUB`]·const join）。
    pub const SPECIAL_HUB_HOST: u32 = PAUSE_HUB.va;
    /// 特支 `0x40060064` 宿主＝键分发主臂 `FUN_6f3520f0`（E-0335）。
    pub const SPECIAL_KEY_HOST: u32 = 0x6f35_20f0;
    /// 域臂 `0x40060066` 宿主 `FUN_6f352790`（批 y S1）。
    pub const DOMAIN_40060066_HOST: u32 = 0x6f35_2790;
    /// 域臂 `0x40060067` 宿主 `FUN_6f3512d0`（e0210d18）。
    pub const DOMAIN_40060067_HOST: u32 = 0x6f35_12d0;
    /// P1 段体字节 sha256（批 v S2 整流锚）。
    pub const P1_SHA256: &str = hosts::DISPATCHER_P1_SHA256;
    /// P3 段体字节 sha256（批 v S2 整流锚）。
    pub const P3_SHA256: &str = hosts::DISPATCHER_P3_SHA256;
}

/// 转发门块读域（`CGameUI+off`）——与 [`domain`] 既有域同字段（单域双名，不复制）。
pub mod gate {
    use super::domain;

    /// 使能门读域 `[CGameUI+0x1ac]`（`==0`→返 0）＝`domain::RESUME_VISIBILITY`
    /// （E-0213「ResumeB 显隐读域」）。
    pub const ENABLED_FIELD: u32 = domain::RESUME_VISIBILITY;
    /// handler 读域 `[CGameUI+0x1b4]`（空→返 1；否则取其 vtable）＝
    /// `domain::MODAL_CURRENT`（E-0177「当前模态菜单」）。
    pub const HANDLER_FIELD: u32 = domain::MODAL_CURRENT;
    /// handler 虚调偏移 `vt+0xc`（slot3；实参＝事件指针）。
    pub const HANDLER_FORWARD_VT_OFF: u32 = 0xc;
    /// 使能门关时返回值（`xor eax,eax; pop ebp; ret 4`）。
    pub const DISABLED_RET: u32 = 0;
    /// handler 空时返回值（落兜底块 `mov eax,1`）。
    pub const NO_HANDLER_RET: u32 = 1;
}

/// 事件码域（`[evt+8]`；全部为分发体 cmp 立即数）。
pub mod code {
    /// 跳表域上界（含）。
    pub const TABLE_MAX: u32 = super::targets::JUMP_TABLE_MAX_ID;
    /// 界检「特支」下码 `0x10064`（`cmp eax,0x10064; jae`→转发门块；批 v 记法）。
    pub const GATE_RANGE_LO: u32 = 0x1_0064;
    /// 界检「特支」上码 `0x10065`（`cmp eax,0x10065; ja` 的比较值）。
    pub const GATE_RANGE_HI: u32 = 0x1_0065;
    /// 入转发门块的码段全集（闭区间·升序·8 段＝域臂段 6 处 `jXX 0x6f351b93`
    /// ＋界检 1 段）。
    pub const HANDLER_FORWARD_RANGES: [(u32, u32); 8] = [
        (0x1_0064, 0x1_0065),
        (0x3_0064, 0x3_0067),
        (0x5_0064, 0x5_0065),
        (0x5_006e, 0x5_006e),
        (0xf_0101, 0xf_0102),
        (0x1a_0064, 0x1a_0065),
        (0x1a_0068, 0x1a_0068),
        (0x4005_00c9, 0x4005_00c9),
    ];
    /// 特支码 `0x40040065`（→编排中枢）。
    pub const HUB: u32 = 0x4004_0065;
    /// 特支码 `0x40060064`（→键分发主臂）。
    pub const KEY_DISPATCH: u32 = 0x4006_0064;
    /// 域臂码 `0x40060066`。
    pub const DOMAIN_0066: u32 = 0x4006_0066;
    /// 域臂码 `0x40060067`。
    pub const DOMAIN_0067: u32 = 0x4006_0067;
}

/// vt[3] 分发去向（事件码→靶；不含转发门块内状态相关的裁决）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vt3Route {
    /// 跳表臂：id 0..=0x20→尾跳 `ARMS[id]` 的臂宿主（栈参＝事件指针·ECX=this）。
    Arm(u8),
    /// 特支 `0x40040065`→尾跳编排中枢 `FUN_6f351d50`。
    Hub40040065,
    /// 特支 `0x40060064`→尾跳键分发主臂 `FUN_6f3520f0`。
    KeyDispatch40060064,
    /// 域臂 `0x40060066`→尾跳 `FUN_6f352790`。
    Domain40060066,
    /// 域臂 `0x40060067`→尾跳 `FUN_6f3512d0`。
    Domain40060067,
    /// 转发门块（站 [`targets::GATE_BLOCK`]）：`[CGameUI+0x1ac]==0`→返 0；
    /// `[CGameUI+0x1b4]` handler 空→返 1；否则尾跳 `handler vt+0xc`（slot3）。
    HandlerForward,
    /// 兜底 `mov eax,1; pop ebp; ret 4`（站 [`targets::RETURN_ONE_SITE`]）。
    ReturnOne,
}

/// 事件码→去向（分发体 P1 界检＋域臂段决策树逐句；比较全为无符号）。
pub const fn route(code: u32) -> Vt3Route {
    use Vt3Route::*;
    // `cmp eax,0x10065; ja 0x6f351b18`：大于→域臂段。
    if code > code::GATE_RANGE_HI {
        return route_domain(code);
    }
    // `cmp eax,0x10064; jae 0x6f351b93`：{0x10064,0x10065}→转发门块。
    if code >= code::GATE_RANGE_LO {
        return HandlerForward;
    }
    // `cmp eax,0x20; ja 0x6f351bd1`：(0x20,0x10064)→返 1。
    if code > code::TABLE_MAX {
        return ReturnOne;
    }
    // `jmp dword ptr [eax*4+0x6f351bec]`。
    Arm(code as u8)
}

/// 域臂段（>0x10065）：`0x6f351b18` 起的 cmp/jcc 链。
const fn route_domain(code: u32) -> Vt3Route {
    use Vt3Route::*;
    // `cmp eax,0x1a0068; ja 0x6f351b7c; je 0x6f351b93`。
    if code <= 0x1a_0068 {
        if code == 0x1a_0068 {
            return HandlerForward;
        }
        // `cmp eax,0x5006e; ja 0x6f351b57; je 0x6f351b93`。
        if code <= 0x5_006e {
            if code == 0x5_006e {
                return HandlerForward;
            }
            // `cmp eax,0x50065; ja 返1`／`cmp eax,0x50064; jae 门块`。
            if code > 0x5_0065 {
                return ReturnOne;
            }
            if code >= 0x5_0064 {
                return HandlerForward;
            }
            // `cmp eax,0x30064; jb 返1`／`cmp eax,0x30067; jbe 门块`。
            if code < 0x3_0064 {
                return ReturnOne;
            }
            if code <= 0x3_0067 {
                return HandlerForward;
            }
            return ReturnOne;
        }
        // `cmp eax,0x1a0065; ja 返1`／`cmp eax,0x1a0064; jae 门块`。
        if code > 0x1a_0065 {
            return ReturnOne;
        }
        if code >= 0x1a_0064 {
            return HandlerForward;
        }
        // `cmp eax,0xf0101; jb 返1`／`cmp eax,0xf0102; jbe 门块`。
        if code < 0xf_0101 {
            return ReturnOne;
        }
        if code <= 0xf_0102 {
            return HandlerForward;
        }
        return ReturnOne;
    }
    // `cmp eax,0x40060064; ja 0x6f351bc7; je 0x6f351bbe`。
    if code > code::KEY_DISPATCH {
        // `sub eax,0x40060066; je 0x6f351be3; dec eax; je 0x6f351bda`。
        if code == code::DOMAIN_0066 {
            return Domain40060066;
        }
        if code == code::DOMAIN_0067 {
            return Domain40060067;
        }
        return ReturnOne;
    }
    if code == code::KEY_DISPATCH {
        return KeyDispatch40060064;
    }
    // `cmp eax,0x40040065; je 0x6f351bb5`。
    if code == code::HUB {
        return Hub40040065;
    }
    // `cmp eax,0x400500c9; jne 返1`（相等＝落穿到门块）。
    if code == 0x4005_00c9 {
        return HandlerForward;
    }
    ReturnOne
}

/// 去向的尾跳靶 VA（跳表臂＝臂宿主；特支/域臂＝其宿主；转发门块＝经 handler
/// vtable 间接尾跳、兜底＝不跳——两者如实 `None`）。
pub const fn tail_target(route: Vt3Route) -> Option<u32> {
    use Vt3Route::*;
    match route {
        Arm(id) => Some(ARMS[id as usize].host),
        Hub40040065 => Some(targets::SPECIAL_HUB_HOST),
        KeyDispatch40060064 => Some(targets::SPECIAL_KEY_HOST),
        Domain40060066 => Some(targets::DOMAIN_40060066_HOST),
        Domain40060067 => Some(targets::DOMAIN_40060067_HOST),
        HandlerForward | ReturnOne => None,
    }
}

/// 事件码是否入转发门块。
pub const fn forwards_to_handler(code: u32) -> bool {
    matches!(route(code), Vt3Route::HandlerForward)
}

/// 按 id 取跳表臂（id 0..=0x20；越界如实 `None`）。
pub const fn arm(id: u32) -> Option<&'static Arm> {
    if id <= code::TABLE_MAX {
        Some(&ARMS[id as usize])
    } else {
        None
    }
}

/// id 的臂块序（臂块按**地址序**排布，≠id）：`(ARMS[id].arm − ARM_BLOCK_FIRST)/9`。
pub const fn arm_block_index(id: u32) -> Option<usize> {
    match arm(id) {
        Some(a) => Some(((a.arm - ARM_BLOCK_FIRST) / ARM_STRIDE) as usize),
        None => None,
    }
}

/// 按臂宿主 VA 反查跳表臂（33 靶全唯一）。
pub fn arm_of_host(host: u32) -> Option<&'static Arm> {
    ARMS.iter().find(|a| a.host == host)
}

/// 按 id 取批 w S2 own-body 全转录体（30 体；id0/28/30 与越界＝`None`）。
pub fn host_body(id: u32) -> Option<&'static HostBody> {
    HOST_BODIES.iter().find(|b| u32::from(b.id) == id)
}

/// 按事件码取特支/域臂宿主（四体）。
pub fn special_host(code: u32) -> Option<&'static SpecialHost> {
    SPECIAL_HOSTS.iter().find(|s| s.code == code)
}

/// 30 体内 E8 直调 `target` 的臂 id（升序；地址序内首次命中即记）。
pub fn arms_calling(target: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for b in HOST_BODIES.iter() {
        if b.calls.iter().any(|&(_, t)| t == target) {
            out.push(b.id);
        }
    }
    out
}

/// 纯跳表派发的臂 id（30 体中进入通道 E8 直调恰 0 者；批 w 事实②「28/30」）。
pub fn pure_jump_table_arms() -> Vec<u8> {
    HOST_BODIES
        .iter()
        .filter(|b| b.direct_callers.is_empty())
        .map(|b| b.id)
        .collect()
}

/// 有直调方的臂 id（进入通道 E8 直调非 0；批 w 事实②「速度观察者双体各 1」）。
pub fn arms_with_direct_callers() -> Vec<u8> {
    HOST_BODIES
        .iter()
        .filter(|b| !b.direct_callers.is_empty())
        .map(|b| b.id)
        .collect()
}

// ─────────────────────────
// 登记表自洽（编译期；登记表与锚两表漂移即编译红）
// ─────────────────────────

const fn arms_table_ok() -> bool {
    if ARMS.len() != 33 {
        return false;
    }
    // 臂块 33 槽×9B 恰抵域臂段起；跳表 33 项×4B 恰抵 P3 块起。
    if ARM_BLOCK_FIRST + 33 * ARM_STRIDE != targets::DOMAIN_SEGMENT {
        return false;
    }
    if targets::JUMP_TABLE + 33 * 4 != targets::P3_BLOCK {
        return false;
    }
    let mut i = 0;
    while i < 33 {
        let a = &ARMS[i];
        if (a.id as u32) != i as u32 || a.host >= a.end {
            return false;
        }
        // 臂在臂块内且 9B 对齐（33 个互异对齐偏移＝33 槽双射）。
        if a.arm < ARM_BLOCK_FIRST || a.arm >= targets::DOMAIN_SEGMENT {
            return false;
        }
        if (a.arm - ARM_BLOCK_FIRST) % ARM_STRIDE != 0 {
            return false;
        }
        // 33 臂全异、33 靶全唯一（批 w 事实①）。
        let mut j = 0;
        while j < i {
            if ARMS[j].arm == a.arm || ARMS[j].host == a.host {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    // 已闭三臂界＝cine_state::targets 单源（R492）；id30 桩尾垫 6cc 恰抵分发体。
    ARMS[0].host == cine::ID0_ARM_HOST
        && ARMS[0].end == cine::ID0_ARM_HOST_END
        && ARMS[28].host == targets::P3_BLOCK
        && ARMS[28].end == targets::P3_END
        && ARMS[30].arm == cine::ID30_ARM
        && ARMS[30].jmp_site() == cine::ID30_ARM_JMP_SITE
        && ARMS[30].host == cine::ID30_STUB
        && ARMS[30].end == cine::ID30_STUB_END
        && ARMS[30].end + (ARMS[30].tail_pad_cc as u32) == targets::DISPATCHER
}

const fn bodies_table_ok() -> bool {
    if HOST_BODIES.len() != 30 || ID0_HOST_CALLS.len() != 30 {
        return false;
    }
    // id 升序＝1..=0x20 去掉 {28, 30}；每体站表落在同 id 臂宿主 extent 内。
    let mut expect = 1u32;
    let mut i = 0;
    let mut with_callers = 0u32;
    let mut sum = 0u32;
    while i < 30 {
        while expect == 28 || expect == 30 {
            expect += 1;
        }
        if expect > 32 {
            return false;
        }
        let b = &HOST_BODIES[i];
        let a = &ARMS[expect as usize];
        if (b.id as u32) != expect {
            return false;
        }
        let mut k = 0;
        while k < b.calls.len() {
            if b.calls[k].0 < a.host || b.calls[k].0 >= a.end {
                return false;
            }
            k += 1;
        }
        let mut k = 0;
        while k < b.ret_sites.len() {
            if b.ret_sites[k] < a.host || b.ret_sites[k] >= a.end {
                return false;
            }
            k += 1;
        }
        // 直调站落在其登记的宿主 extent 内。
        let mut k = 0;
        while k < b.direct_callers.len() {
            let (site, host, host_end) = b.direct_callers[k];
            if site < host || site >= host_end || (host >= a.host && host < a.end) {
                return false;
            }
            k += 1;
        }
        if !b.direct_callers.is_empty() {
            with_callers += 1;
        }
        sum += a.insns as u32;
        expect += 1;
        i += 1;
    }
    // 30 体合计 911 条；有直调方者恰 2 体（批 w 事实②「28/30」）。
    sum == 911 && with_callers == 2
}

const fn specials_table_ok() -> bool {
    if SPECIAL_HOSTS.len() != 4 {
        return false;
    }
    let mut sum = 0u32;
    let mut i = 0;
    while i < 4 {
        let s = &SPECIAL_HOSTS[i];
        // 事件码升序；宿主 extent 非空；尾跳站在分发体域臂段内。
        if i > 0 && SPECIAL_HOSTS[i - 1].code >= s.code {
            return false;
        }
        if s.host >= s.end {
            return false;
        }
        if s.jmp_site < targets::DOMAIN_SEGMENT || s.jmp_site >= targets::JUMP_TABLE {
            return false;
        }
        let mut k = 0;
        while k < s.calls.len() {
            if s.calls[k].0 < s.host || s.calls[k].0 >= s.end {
                return false;
            }
            k += 1;
        }
        let mut k = 0;
        while k < s.ret_sites.len() {
            if s.ret_sites[k] < s.host || s.ret_sites[k] >= s.end {
                return false;
            }
            k += 1;
        }
        sum += s.insns as u32;
        i += 1;
    }
    // 四体合计 741 条（批 w 事实④）＋码/宿主与 targets 锚一致。
    sum == 741
        && SPECIAL_HOSTS[0].code == code::HUB
        && SPECIAL_HOSTS[0].host == targets::SPECIAL_HUB_HOST
        && SPECIAL_HOSTS[1].code == code::KEY_DISPATCH
        && SPECIAL_HOSTS[1].host == targets::SPECIAL_KEY_HOST
        && SPECIAL_HOSTS[2].code == code::DOMAIN_0066
        && SPECIAL_HOSTS[2].host == targets::DOMAIN_40060066_HOST
        && SPECIAL_HOSTS[3].code == code::DOMAIN_0067
        && SPECIAL_HOSTS[3].host == targets::DOMAIN_40060067_HOST
}

const _: () = {
    assert!(arms_table_ok());
    assert!(bodies_table_ok());
    assert!(specials_table_ok());
    // 转发门块码段：升序、段内有界、互不相接重叠；首段＝界检两码。
    let ranges = code::HANDLER_FORWARD_RANGES;
    let mut i = 0;
    while i < ranges.len() {
        if ranges[i].0 > ranges[i].1 {
            assert!(false);
        }
        if i > 0 && ranges[i - 1].1 >= ranges[i].0 {
            assert!(false);
        }
        i += 1;
    }
    assert!(ranges[0].0 == code::GATE_RANGE_LO && ranges[0].1 == code::GATE_RANGE_HI);
    // 转发门块读域＝gameui::domain 既有域（单域双名·不复制）。
    assert!(gate::ENABLED_FIELD == domain::RESUME_VISIBILITY);
    assert!(gate::HANDLER_FIELD == domain::MODAL_CURRENT);
};
