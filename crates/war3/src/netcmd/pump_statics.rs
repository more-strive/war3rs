//! 命令泵槽位校准+记录表/封锁位/装填方静态表（刀F4：PumpMode::for_slot/turn_metering/upstream_record/player_record/hash_env/封锁位/SyncString 定案）。
use super::*;

// ===== 命令泵按槽位语义校准 + 记录表/封锁位/装填方静态表（刀F4，2026-11-13；
// E-0210 刀G 增补消费——docs/evidence/e0210.md「增补（2026-11-13 取证班刀G）」
// 节：未决①②④收口、未决⑤收窄） =====
//
// 证据面（raw=evidence/raw/out-20261113124458-e0210g-hashgate-ycdt.json ×24 调
// +out-20261113124519-e0210g-syncstring-fhcr.json ×9 调，摘要
// evidence/summaries/e0210g-pump-syncstring.txt；库复用 E-0219 raw e2219e/f
// =FUN_6f3098d0 20759B 全文+FUN_6f310c80 全文/callers）。

// ---- 泵模式槽位承载（定谳②：param_2=玩家槽位透传，二源 {0, env+0x610}） ----

impl PumpMode {
    /// 按玩家槽位构造（E-0210 刀G：泵 param_2=槽位；0=门控带、非零=全通带；
    /// 槽值原样承载，[`Self::slot`] 可读回）。
    pub const fn for_slot(slot: u8) -> Self {
        PumpMode::Slot(slot)
    }

    /// 槽位读出：`Gated`=Some(0)、`Slot(s)`=Some(s)、`PassThrough`=None
    /// （非零槽历史形态，槽值未承载）。
    pub const fn slot(self) -> Option<u8> {
        match self {
            PumpMode::Gated => Some(0),
            PumpMode::Slot(s) => Some(s),
            PumpMode::PassThrough => None,
        }
    }

    /// 是否门控带（槽 0：实时门 FUN_6f30e460+泵内强弃带+玩家域门生效）。
    /// `Gated`≡`Slot(0)` 归并；PassThrough/`Slot(n≠0)`=非门控带。
    pub const fn is_gated_band(self) -> bool {
        matches!(self.slot(), Some(0))
    }
}

impl CommandPump {
    /// 按玩家槽位构造泵（[`PumpMode::for_slot`] 便捷入口；E-0210 刀G 追加）。
    pub fn for_slot(slot: u8) -> Self {
        CommandPump::new(PumpMode::for_slot(slot))
    }
}

/// 游戏单例门数据（泵入口 `(param_2!=0)||(DAT_6fbe4238!=0)`——游戏单例在档
/// 才处理槽 0 批；非零槽恒过门）。
pub const DAT_GAME_SINGLETON: u32 = 0x6fbe_4238;

/// 泵入口门（宿主层 FUN_6f310c80→FUN_6f3086a0 入口）：槽 0 批仅当游戏单例
/// 在档；非零槽恒入。
pub const fn pump_entry_admit(slot: u8, game_singleton_present: bool) -> bool {
    slot != 0 || game_singleton_present
}

/// 录像捕获带子码（槽 1：case 0x81/0x82 `param_2==1 ∧ 发送者==0` → 录像
/// 捕获；正向捕获支，非抑制）。
pub const REPLAY_CAPTURE_SUBS: [u8; 2] = [0x81, 0x82];

/// 录像捕获函数对（带级配对 {FUN_6f310b70, FUN_6f310c70}；0x6f310c70 于
/// case 0x83 ReplayDataDone 亦有记录——刀D INLINE_ARMS 注）。
pub const REPLAY_CAPTURE_FNS: [u32; 2] = [0x6f31_0b70, 0x6f31_0c70];

/// 录像捕获带判定（泵内联 0x81/0x82 分支的捕获门：槽 1 ∧ 子码 ∈
/// [`REPLAY_CAPTURE_SUBS`] ∧ 发送者==0）。
pub const fn replay_capture_band(slot: u8, sub: u8, sender: u8) -> bool {
    slot == 1 && matches!(sub, 0x81 | 0x82) && sender == 0
}

// ---- 泵宿主回合计量与上游驱动（FUN_6f310c80 mode 语义 + FUN_6f3098d0 六段） ----

/// 泵驱动对（FUN_6f3098d0 D 段主 switch：CNetEvent 槽 0x1e→FUN_6f310c80
/// (store,uVar5,**mode=0**)、0x1f→(store,uVar5,**mode=1**)）。
pub const PUMP_DRIVE_CASES: [(u8, u8); 2] = [(0x1e, 0), (0x1f, 1)];

/// 驱动事件槽→泵 mode 参（D 段 case 表查询；其余事件槽不驱动泵→None）。
pub const fn pump_drive_mode(event_slot: u8) -> Option<u8> {
    match event_slot {
        0x1e => Some(0),
        0x1f => Some(1),
        _ => None,
    }
}

/// 回合计量域（FUN_6f310c80；env 相对偏移）。
pub mod turn_metering {
    /// 本机槽（env+0x610；param_2 第二源——A 段 uVar5=记录+0x15!=0?本槽:0）。
    pub const LOCAL_SLOT: u32 = 0x610;
    /// 槽 0 回合计数（宿主每记录 +1=CNetEvent 构造第 6 参+「NET_COMMAND_SAVE」
    /// 日志域）。
    pub const ROUND_COUNT: u32 = 0x1c68;
    /// 折叠哈希（mode!=0：`env+0x2258 = (env+0x2258*7 + 消费字节数)>>3`，
    /// EMA 7/8 旧值 + 1/8 新值；先算加权和再整除 8）。
    pub const FOLD_HASH: u32 = 0x2258;
    /// 消费字节数玩家域累加（+0x284 字节计数，param_2*0x304 记录带）。
    pub const PLAYER_CONSUMED: u32 = 0x284;
    /// 消费字节数全局冲销域（env+0x225c）。
    pub const CONSUMED_RETIRE: u32 = 0x225c;
    /// 预算域（mode!=0 耗尽→FUN_6f30b460=save 完成事件）。
    pub const BUDGET: u32 = 0x2e0;
    /// save 完成事件构造体（预算耗尽支）。
    pub const FN_SAVE_COMPLETE: u32 = 0x6f30_b460;
    /// 本机回合收尾带首体（`槽==env+0x610 ∧ mode!=0` 支：FUN_6f3023c0/
    /// 0x6f304920/0x6f840bd0/0x6f3041c0——尾三体沿记录）。
    pub const FN_LOCAL_TURN_TAIL: u32 = 0x6f30_23c0;

    /// 折叠哈希步进（FUN_6f310c80 mode!=0：`(prev*7 + consumed)>>3`；
    /// u32 环绕乘加后逻辑右移 3，即 EMA 7/8 旧值 + 1/8 新值）。
    pub const fn fold_step(prev: u32, consumed: u32) -> u32 {
        prev.wrapping_mul(7).wrapping_add(consumed) >> 3
    }
}

/// 泵上游记录头字段（FUN_6f3098d0 A 段：记录 {+8 数据, +0xc 长,
/// +0x14 slot, +0x15 泵旗标}；uVar5=+0x15!=0?env+0x610:0=泵 param_2 唯一二源）。
pub mod upstream_record {
    pub const DATA: u32 = 0x08;
    pub const LEN: u32 = 0x0c;
    pub const SLOT: u32 = 0x14;
    pub const PUMP_FLAG: u32 = 0x15;
    /// 槽归一阈值（A 段：slot>0x3f 归一 0x32）。
    pub const SLOT_CLAMP_MAX: u8 = 0x3f;
    /// 归一目标值。
    pub const SLOT_CLAMP_TO: u8 = 0x32;

    /// 槽归一（A 段：`slot > 0x3f → 0x32`）。
    pub const fn normalize_slot(slot: u8) -> u8 {
        if slot > SLOT_CLAMP_MAX {
            SLOT_CLAMP_TO
        } else {
            slot
        }
    }
}

/// B 段 GameStart（slot 0x1b）TempReplay.w3g 自动启动门：
/// `env+0xbe0==0 ∧ FUN_6f311b60()!=0`（E-0214 事实⑧ 上游在此）。
pub const AUTOSTART_REPLAY_FLAG: u32 = 0xbe0;
/// 自动启动门函数（!=0 成分）。
pub const FN_AUTOSTART_GATE: u32 = 0x6f31_1b60;

/// GameStart 自动启动门判定（`be0_clear`=env+0xbe0==0、`gate_nonzero`=
/// FUN_6f311b60()!=0）。
pub const fn gamestart_autostart(be0_clear: bool, gate_nonzero: bool) -> bool {
    be0_clear && gate_nonzero
}

/// C 段录像再串行化槽集（uVar5==0 ∧ env+0xbe4==1〔录像态〕∧ slot∈本集 →
/// FUN_6f311750 重写线上帧；0x1c 另受 be0==0 限制）。
pub const REPLAY_RESERIALIZE_SLOTS: [u8; 8] = [0x1c, 0x1f, 0x17, 0x1e, 0x20, 0x21, 0x23, 0x2f];
/// 录像态旗标（env+0xbe4==1）。
pub const REPLAY_STATE_OFF: u32 = 0xbe4;
/// 再串行化体（E-0219 事实② 写侧原语）。
pub const FN_REPLAY_RESERIALIZE: u32 = 0x6f31_1750;

/// 第二命令泵（D 段 case 0x20→FUN_6f30b1a0：switch 子码 {0x10-0x14,0x20}
/// →CNetMessage 构造带 {0x6f2fc4b0,0x6f2fc7d0,0x6f2fc590,0x6f2fc710,
/// 0x6f2fc650,0x6f2fc3d0}，门参恒 0、无 default；**0x6f/0x74 亦缺席**——
/// 与主泵互补性同构。构造体语义归 E-0109/E-0145 消息域沿留）。
pub const FN_SECOND_PUMP: u32 = 0x6f30_b1a0;
/// 第二泵子码集（6 case）。
pub const SECOND_PUMP_SUBS: [u8; 6] = [0x10, 0x11, 0x12, 0x13, 0x14, 0x20];

// ---- netId→玩家记录哈希表全链（定谳④：未决①⑤ 前半收口） ----

/// 哈希链 VA：装填体 FUN_6f306e60 / 插入原语 FUN_6f30cc70(netId,0,0) /
/// 桶查 FUN_6f30c1f0 / 注销体 FUN_6f3078c0 / PlayerLeave 回调 FUN_6f310380。
pub const FN_RECORD_FILL: u32 = 0x6f30_6e60;
pub const FN_RECORD_INSERT: u32 = 0x6f30_cc70;
pub const FN_HASH_LOOKUP: u32 = 0x6f30_c1f0;
pub const FN_RECORD_DEREG: u32 = 0x6f30_78c0;
pub const FN_PLAYER_LEAVE_CB: u32 = 0x6f31_0380;

/// 玩家记录字段布局（FUN_6f306e60 装填序；记录域偏移）。
pub mod player_record {
    /// +0x00=netId 键（桶链匹 `*record == key&0xff`）。
    pub const KEY: u32 = 0x00;
    /// +0x18=netId u8。
    pub const NET_ID: u32 = 0x18;
    /// +0x19..=0x28=16B 玩家名内联。
    pub const NAME: u32 = 0x19;
    pub const NAME_LEN: usize = 16;
    /// +0x29=副名长（≤8）。
    pub const SECONDARY_LEN: u32 = 0x29;
    pub const SECONDARY_LEN_MAX: u32 = 8;
    /// +0x2a..=0x31=副名。
    pub const SECONDARY: u32 = 0x2a;
    /// +0x36=槽位字节（`(netId−1)|0x80`；泵侧取为 sender——obj+0x15、
    /// 日志 `from %u`）。
    pub const SLOT_BYTE: u32 = 0x36;
    /// +0x38/+0x3c/+0x40/+0x44=0（四 dword 清零域）。
    pub const ZERO_DWORDS: [u32; 4] = [0x38, 0x3c, 0x40, 0x44];
}

/// 记录 +0x36 装填旗标（高位 0x80=经 env+0x40 槽数组装填路）。
pub const SLOT_FILL_FLAG: u8 = 0x80;

/// 槽位字节编码（FUN_6f306e60：`(netId−1)|0x80`）。netId 为 1 基
/// （装填同步写 env+0x40 槽数组 `slot_array[netId−1]`）；编码域
/// netId∈1..=128（低 7 位可逆回 netId−1），netId=0 无档（1 基索引外，
/// 机械编码返回 0xff 不做域断言）。
pub const fn encode_slot_byte(net_id: u8) -> u8 {
    net_id.wrapping_sub(1) | SLOT_FILL_FLAG
}

/// 装填旗标在位（注销体：高位→env+0x40 槽数组路）。
pub const fn slot_byte_is_fill(byte: u8) -> bool {
    byte & SLOT_FILL_FLAG != 0
}

/// 槽 index 读出（低 7 位；注销体 `env+0x40[+0x36&0x7f]` 同式）。
pub const fn slot_byte_index(byte: u8) -> u8 {
    byte & 0x7f
}

/// 槽位字节解码（装填旗标在位才有编码语义；回槽 index=netId−1）。
pub const fn decode_slot_byte(byte: u8) -> Option<u8> {
    if slot_byte_is_fill(byte) {
        Some(slot_byte_index(byte))
    } else {
        None
    }
}

/// 注销路（FUN_6f3078c0 按 +0x36 高位选择；双数组并存=双插路证据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeregPath {
    /// 高位 0x80 在位 → 清 env+0x40 槽数组 `[+0x36&0x7f]`。
    SlotArray(u8),
    /// 无高位 → env+0x30 数组路（插方=FUN_6f30cc70 其他 callers，未取证沿留）。
    PlainArray,
}

/// 注销路选择（+0x36 槽位字节→双数组之一）。
pub const fn dereg_path(slot_byte: u8) -> DeregPath {
    if slot_byte_is_fill(slot_byte) {
        DeregPath::SlotArray(slot_byte_index(slot_byte))
    } else {
        DeregPath::PlainArray
    }
}

/// 哈希表 env 偏移（FUN_6f30c1f0 桶式）。
pub mod hash_env {
    /// 桶表基（[env+0x1c]）。
    pub const BUCKET_BASE: u32 = 0x1c;
    /// 桶掩码（[env+0x24]；==-1 未装填门）。
    pub const BUCKET_MASK: u32 = 0x24;
    /// 桶项大小 0xc（{int0, int1, 链头+8}）。
    pub const BUCKET_ENTRY_SIZE: u32 = 0xc;
    /// 槽数组（env+0x40；装填路 slot_array[netId−1]）。
    pub const SLOT_ARRAY: u32 = 0x40;
    /// 槽数组计数（env+0x3c）。
    pub const SLOT_ARRAY_COUNT: u32 = 0x3c;
    /// 无高位注销路数组（env+0x30；插方未取证沿留）。
    pub const PLAIN_ARRAY: u32 = 0x30;
    /// 记录总数（env+0x48；装填+1/注销−1）。
    pub const RECORD_TOTAL: u32 = 0x48;
}

/// 桶定位式（FUN_6f30c1f0：`桶项 = [env+0x1c] + (([env+0x24]&key&0xff)*0xc)`，
/// 返回相对桶基偏移；链匹 `*record == key&0xff`）。
pub const fn bucket_entry_off(mask: u32, key: u32) -> u32 {
    (mask & key & 0xff) * hash_env::BUCKET_ENTRY_SIZE
}

/// 装填现场（FUN_6f306e60 callers——**CNetEvent 加入族回调=装填现场**）。
pub const RECORD_FILL_SITES: [(&str, u32); 4] = [
    ("GameCreate 回调", 0x6f31_07d0),
    ("GameJoin 回调", 0x6f31_0870),
    (
        "PlayerJoin 回调（薄壳：FUN_6f04efb0+FUN_6f306e60(record+0x14,record+0x15)）",
        0x6f31_0ac0,
    ),
    ("（业务名未证，沿留）", 0x6f30_d7a0),
];

/// 哈希表三消费体（FUN_6f30c1f0 callers）。
pub const HASH_CONSUMERS: [(&str, u32); 3] = [
    ("注销体（+0x36 高位双数组选择）", FN_RECORD_DEREG),
    (
        "泵 sender 查（无记录返 0xff；=FN_SENDER_RESOLVE）",
        FN_SENDER_RESOLVE,
    ),
    ("PlayerLeave 回调（读 +0x19 名字）", FN_PLAYER_LEAVE_CB),
];

// ---- 0x2a8 封锁许可位（定谳⑤：未决⑤ 收窄不闭合——写站未定位沿留） ----

/// [env+0x2a8] 偏移（封锁许可位）。
pub const BLOCK_PERMIT_OFF: u32 = 0x2a8;
/// 纯 getter（=FN_IDLE_GATE 同体 FUN_6f249330；体级字节
/// `mov eax,[ecx+0x2a8]; ret`——纯读返回，无写无副作用）。
pub const FN_BLOCK_PERMIT: u32 = FN_IDLE_GATE;
/// Save 发送门（FUN_6f251820：槽在档 ∧ 0x2a8==0 才发）。
pub const FN_SAVE_SEND_GATE: u32 = 0x6f25_1820;
/// 消费站计数（形状定性：泵门 FUN_6f30e460 case1/2/6+发送门 FUN_6f251820+
/// 许可谓词×2+原值读+聊天显示门+装载槽带+菜单可用性+玩家槽数组带构造等
/// 11 站——非零=封锁 Pause/Unpause/Save 发射与聊天/装载/菜单许可）。
pub const BLOCK_PERMIT_CONSUMER_COUNT: usize = 11;

// ---- SyncString 收侧零消费站定案（定谳③：未决④ 后半收口） ----

/// 收侧零消费双码（SyncStoreString 0x6f / SyncClearString 0x74）：有发送侧
/// ctor+发送体，**主泵 64+4 case 与第二泵 6 case 均无分支**——全库无第二
/// 构造/比较体=收侧零消费站（码级+泵级双证）。
pub const SYNCSTRING_SUBS: [u8; 2] = [0x6f, 0x74];

/// 码级全库 imm32 位点（0x000a006f 全库**唯一**位点=FUN_6f250260 ctor 码写；
/// 0x000a0074 **双**位点=ctor 带 0x6f25009c+发送带 0x6f252d92）。
pub const SYNCSTRING_IMM_SITES: [(u8, u32); 3] = [
    (0x6f, 0x6f25_0295),
    (0x74, 0x6f25_009c),
    (0x74, 0x6f25_2d92),
];

/// SyncStoreString ctor（FUN_6f250260；内嵌 RCstring::vftable@+0x330——
/// Sync 大对象 0x330B 带内 ctor 定案）。
pub const FN_SYNCSTRING_CTOR: u32 = 0x6f25_0260;
/// 发送带体（FUN_6f252d50：Ordinal_501 三串拷贝 0x100 截断；上游
/// JASS native 名 5 枚 @0x6f96c714..75c→FUN_6f22d4d0→本体→FUN_6f24edb0）。
pub const FN_SYNCSTRING_SEND: u32 = 0x6f25_2d50;

// ---- default=静默记录边界重同步（定谳③：未决④ 前半收口） ----

/// store 拷贝释放体（default/ParseError 共同出口 caseD_8 第一步：
/// FUN_6f04de90）。
pub const FN_RELEASE_COPY: u32 = 0x6f04_de90;
/// 队列推进虚槽（caseD_8 第二步：`(*store vt+0x18)()` 弹记录）。
pub const QUEUE_ADVANCE_VT: u32 = 0x18;
/// 越界守卫日志格式串（FUN_6f310e40=FN_PARSE_ERROR 体：
/// `_vsnprintf 256B+FUN_6f18cb00〔内层沿留〕`；守卫专用——游标越界/
/// 入口长越界才走，break 后同 default 边界重同步）。
pub const PARSE_ERROR_FORMAT: &str = "CNetObserver::ParseError (%s)\n";
