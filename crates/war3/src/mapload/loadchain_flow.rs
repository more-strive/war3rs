//! 装载序编排行为面（E-0212 事实A 全链 headless 转录，深夜消费写码班刀2）。

/// `.w3g` 录像尾缀（DAT_6f951c24；零桥直读 `2e 77 33 67` 定谳，E-0228 未决⑤闭合）。
pub const REPLAY_SUFFIX: &[u8] = b".w3g";
/// 地图格式探测尾缀表首（DAT_6f98530c；零桥直读实为 `"dColumnHeader%d"`——
/// **E-0190「尾缀比较 DAT_6f98530c」读法勘正候选**：该址非尾缀串；地图支
/// 尾缀判定实走 FUN_6f287510 的 Ordinal_506/509 规范化（事实A1-3）。
pub const MAP_SUFFIX_TABLE_VA: u32 = 0x6f98_530c;
/// 地图标志全局（DAT_6fb69030 bit0x8000；E-0190+E-0228 运行期坐实）。
pub const MAP_FLAG_ADDR: u32 = 0x6fb6_9030;
/// 地图标志置位掩码。
pub const MAP_FLAG_BIT: u32 = 0x8000;
/// WorldEdit test 相位标记（DAT_6fbe5250 装载后改写实读 `WorldEdit`；
/// E-0228 深夜二班节）。
pub const TEST_PHASE_MARKER: &[u8] = b"WorldEdit";
/// FUN_6f2876a0 旗标宏基（`0x1000000 << (bit & 0x1f)`）。
pub const REQUEST_FLAG_BASE: u32 = 0x0100_0000;
/// 世界启动旗标位（FUN_6f2848d0→FUN_6f1c5bb0(local_8c & 0x80000)）。
pub const WORLD_START_FLAG: u32 = 0x0008_0000;
/// 装载核旗标折叠掩码（FUN_6f1c60a0：`((x&0x20)<<2 | (x&0x40)) << 0xe`）。
pub const CORE_FOLD_MASK_20: u32 = 0x20;
pub const CORE_FOLD_MASK_40: u32 = 0x40;
/// 会话旗标域偏移（装载核尾 `+0x38 位或`）。
pub const SESSION_FLAG_OFF: u32 = 0x38;
/// 录像支成功态三元组（FUN_6f2c4c30：`{+0x358=1, +0x35c=0, +0x360=0}`）。
pub const REPLAY_OK_STATE: (u32, u32, u32) = (1, 0, 0);
/// 会话请求登记门位（FUN_6f2850c0：`param_3 & 0x200 == 0` 分流）。
pub const SESSION_GATE_BIT: u32 = 0x200;

/// 输入分流（FUN_6f2c4c30 头段转录）：值空→Idle；`.w3g` 尾缀→Replay；
/// 其余→Map。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    Idle,
    Replay,
    Map,
}

pub fn classify(staging: &[u8]) -> Branch {
    if staging.is_empty() {
        Branch::Idle
    } else if staging.ends_with(REPLAY_SUFFIX) {
        Branch::Replay
    } else {
        Branch::Map
    }
}

/// 旗标宏（FUN_6f2876a0 EDX 入参构造：`base | 0x1000000 << (bit & 0x1f)`）。
pub fn request_flags(base: u32, bit: u32) -> u32 {
    base | REQUEST_FLAG_BASE.wrapping_shl(bit & 0x1f)
}

/// 装载核旗标折叠（FUN_6f1c60a0：`((x&0x20)<<2 | (x&0x40)) << 0xe`）。
pub fn core_flag_fold(x: u32) -> u32 {
    (((x & CORE_FOLD_MASK_20) << 2) | (x & CORE_FOLD_MASK_40)) << 0xe
}

/// 会话请求登记门（FUN_6f2850c0 锚①转录）：
/// `param_3 & 0x200 == 0` → 走安装根档存在门；否则 → 档内地图文件存在门。
/// 两门都以「探测返回真」为通过。失败 = None（锚①整体返 0）。
pub fn session_gate<E>(flags: u32, map_path: &[u8], probe: E) -> Option<()>
where
    E: FnOnce(&[u8]) -> bool,
{
    if flags & SESSION_GATE_BIT == 0 {
        // 安装根档门：FUN_6f76ed90() 非 0（无参安装根探测）。
        if probe(map_path) {
            Some(())
        } else {
            None
        }
    } else {
        // 档内地图文件门：Ordinal_289(0, path, 1) 非 0。
        if probe(map_path) {
            Some(())
        } else {
            None
        }
    }
}

/// 启动体门（FUN_6f2848d0 锚②转录）：路径空 ∨ 档内不存在 → 失败块。
pub fn start_gate<E>(map_path: &[u8], exists: E) -> bool
where
    E: FnOnce(&[u8]) -> bool,
{
    !map_path.is_empty() && exists(map_path)
}

/// 分流执行序模型（FUN_6f2c4c30 全序转录；`staging` 输入，产出动作序列）。
/// 录像支：装载入屏 → 置 REPLAY_OK_STATE → 暂存清零；
/// 地图支：拷贝+暂存清零 → 探测 → 0x8000 置位 → 请求发起。
/// 探测失败时地图支止于「拷贝+清零」（E-0228 运行期：探测失败分支不置
/// 0x8000 不发起——实测 `0x8000 已置+装载回落` 为探测通过后下游失败形态）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowStep {
    LoadReplayScreen,
    SetReplayOkState,
    ClearStaging,
    ProbeMapFormat,
    SetMapFlag,
    IssueRequest { flags: u32 },
}

pub fn run_flow(staging: &[u8], probe_ok: bool, flag_bit: u32) -> Vec<FlowStep> {
    let mut steps = Vec::new();
    match classify(staging) {
        Branch::Idle => {}
        Branch::Replay => {
            steps.push(FlowStep::LoadReplayScreen);
            steps.push(FlowStep::SetReplayOkState);
            steps.push(FlowStep::ClearStaging);
        }
        Branch::Map => {
            // 拷贝+清零（E-0190：未命中录像 → 拷贝+清零先行）。
            steps.push(FlowStep::ClearStaging);
            if probe_ok {
                steps.push(FlowStep::ProbeMapFormat);
                steps.push(FlowStep::SetMapFlag);
                steps.push(FlowStep::IssueRequest {
                    flags: request_flags(0, flag_bit),
                });
            }
        }
    }
    steps
}

/// 嵌套挂载尾缀判定（FUN_6f702cd0/FUN_6f6f1060 转录）：
/// `.w3m`/`.w3x` → 地图；`.w3n` → 战役；余 → None。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerKind {
    W3m,
    W3x,
    W3n,
}

pub fn container_kind(path: &[u8]) -> Option<ContainerKind> {
    if path.ends_with(b".w3m") {
        Some(ContainerKind::W3m)
    } else if path.ends_with(b".w3x") {
        Some(ContainerKind::W3x)
    } else if path.ends_with(b".w3n") {
        Some(ContainerKind::W3n)
    } else {
        None
    }
}

/// 装载核执行序（FUN_6f1c60a0 转录；校验编排依 CHECKSUM_EXTS 序——
/// 复用 `super::CHECKSUM_EXTS`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreStep {
    RotateChecksums,
    Sha1Checksums,
    ScriptLoadCommonJ,
    ScriptLoadBlizzardJ,
    FoldSessionFlags,
}

pub fn core_sequence() -> Vec<CoreStep> {
    vec![
        CoreStep::RotateChecksums,
        CoreStep::Sha1Checksums,
        CoreStep::ScriptLoadCommonJ,
        CoreStep::ScriptLoadBlizzardJ,
        CoreStep::FoldSessionFlags,
    ]
}
