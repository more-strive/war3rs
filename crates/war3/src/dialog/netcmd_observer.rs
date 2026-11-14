//! 网络命令消费点接线域（E-0178 H3：NETCMD 静态表族+第十六面 DialogNetObserver 观察者接线）。

// ---- 网络命令静态表（E-0178 H3；接线面沿留后续刀） ----
//
// 分发序结论（登记不落码）：命令泵 FUN_6f3086a0（4185B/116 块，唯一
// caller=0x6f310c80）CDataStore 流解析循环内，命令码 0xa6a/0xa69 两 case
// 直调 0x6f2fa110/0x6f2fa030（位点 0x6f3091cd/0x6f30919e）→读出对称四字段
// （FUN_6f3137f0/0x6f313830 ↔ 发送侧 FUN_6f313ba0/0x6f313be0 序列化）→日志带
// （FUN_6f2fcdd0/0x6f2fce10 "War3Net: (INFO): turn %u: %s from %u"）→FUN_6f30ada0
// 对命令对象 +4/+0x10 两成员 fire（+0x10 虚调=观察者 fire 链，与 CAgent 槽5
// FUN_6f056300 家族同机制）。泵上游 0x6f310c80 体与 switch 全序=未决⑤。

/// CNetCommandDialogClick vt 0x6f9732c4 两槽（static §3：槽0=TRefCnt 引用
/// 计数释放壳、槽1=TRefCnt 标量析构——「纯虚壳」实为基类默认对，无业务槽）。
pub const NETCMD_CLICK_VT_SLOTS: [u32; 2] = [0x6f03_1fb0, 0x6f25_0a20];
/// CNetCommandDialogButtonClick vt 0x6f9732b8 两槽（static §3）。
pub const NETCMD_BUTTONCLICK_VT_SLOTS: [u32; 2] = [0x6f03_1fb0, 0x6f25_09f0];
/// 基类链五层（static §3：CNetCommandDialogClick←CNetCommandBase←
/// CNetEventBase←CEvent←TRefCnt）。
pub const NETCMD_BASE_CHAIN: [&str; 5] = [
    ".?AVCNetCommandDialogClick@@",
    ".?AVCNetCommandBase@@",
    ".?AVCNetEventBase@@",
    ".?AVCEvent@@",
    ".?AVTRefCnt@@",
];

/// CNetCommand 构造体（E-0178 H3 零桥字节定案，E-0084 未决⑤ 收口：裸
/// thiscall 构造体，E8 调用方零——经寄存器/内联构造，**未决④沿留**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetCmdCtor {
    /// 标注名（登记辅助，非 RTTI 证据）。
    pub label: &'static str,
    /// 构造体 VA。
    pub body_va: u32,
    /// 写入的 vtable VA；0=未证（第三构造体）。
    pub vt_va: u32,
    /// `mov dword [ecx+8],<命令码>` 的 imm32 活档真值（static §3 字节带小端
    /// 直读：0x000a0069/0x000a006a/0x000a0060；e0178.md H3 速记 0xa69/0xa6a/
    /// 0xa60=其中的 0a/6x 字节对——命令码解码语义未证，不猜）。
    pub cmd_code: u32,
    /// `mov word [ecx+0x14],<子码>`（0x69/0x6a）；0=未证（第三构造体）。
    pub sub_code: u16,
}

/// 三构造体（static §3 无定义带字节带：+0x18..+0x24 四字段清 -1）。
/// 第三体「邻族」非同构：活档 -1 带用 byte mov（c6 41 …）而非前两体的
/// dword mov（c7 41 …）——H3 仅登记其命令码 0xa60，其余形态未逐句不猜。
pub const NETCMD_CTORS: [NetCmdCtor; 3] = [
    NetCmdCtor {
        label: "CNetCommandDialogButtonClick",
        body_va: 0x6f24_fd30,
        vt_va: 0x6f97_32b8,
        cmd_code: 0x000a_0069,
        sub_code: 0x69,
    },
    NetCmdCtor {
        label: "CNetCommandDialogClick",
        body_va: 0x6f24_fd80,
        vt_va: 0x6f97_32c4,
        cmd_code: 0x000a_006a,
        sub_code: 0x6a,
    },
    NetCmdCtor {
        label: "第三构造体（邻族）",
        body_va: 0x6f24_fdd0,
        vt_va: 0,
        cmd_code: 0x000a_0060,
        sub_code: 0,
    },
];

/// CNetCommandDialogClick vt 的 .text 引用三处（static §3：构造体/发送构造/
/// 消费点各一）。
pub const NETCMD_CLICK_VT_REFS: [u32; 3] = [0x6f24_fda6, 0x6f25_25b1, 0x6f2f_a155];
/// CNetCommandDialogButtonClick vt 的 .text 引用三处（static §3）。
pub const NETCMD_BUTTONCLICK_VT_REFS: [u32; 3] = [0x6f24_fd56, 0x6f25_2451, 0x6f2f_a075];

/// 命令泵体内消费点直调位点（static §5：`(消费点, E8 位点)` 各恰一处——
/// 0x6f2fa030/0x6f2fa110 是 FUN_6f3086a0 的 case 分支，非独立入口的调用方）。
pub const NETCMD_CONSUME_CALL_SITES: [(u32, u32); 2] =
    [(0x6f2f_a030, 0x6f30_919e), (0x6f2f_a110, 0x6f30_91cd)];

// ---------------------------------------------------------------------------
// 第十六面：网络命令消费点观察者接线（刀D，2026-11-13）。
//
// 消费：E-0178 H3 分发序定案（泵 FUN_6f3086a0 → 消费点 0x6f2fa030/0x6f2fa110
// 〔=泵 case 0x69/0x6a 分支〕→ 读域四字段 → fire 尾 → FUN_6f30ada0 双成员
// fire 进观察者）+ E-0210 事实②（fire 终端/泵 case 全表）。第十五面
// 「接线面沿留后续刀」的收口段：对话框 JASS 域作为网络命令的**消费点观察者**
// 挂进 netcmd 泵——观察者机制=CAgent 槽5 fire 公共入口（FUN_6f056300，见上
// CAGENT_VT_SLOTS 槽5 行）家族的网络侧入口（E-0101/E-0102 fire 链）。
//
// 泵侧运行期模型（门/退包/观察者对）在 crate::netcmd 刀D 段；本面只承载
// 对话框域的观察者实现与接线常量。
// ---------------------------------------------------------------------------

/// 消费点→读域体（E-0178 H3：`FUN_6f3137f0/0x6f313830` 命令对象
/// +0x18..+0x24 四字段 dword 读出（FUN_6f04d4f0）——与发送侧
/// FUN_6f313ba0/0x6f313be0 序列化对称；e0210 表2 读域列记 "?" 的补档）。
pub const NETCMD_CONSUME_READ_BODIES: [(u32, u32); 2] =
    [(0x6f2f_a030, 0x6f31_37f0), (0x6f2f_a110, 0x6f31_3830)];

/// 消费点→fire 尾（E-0178 H3：FUN_6f2fcdd0/0x6f2fce10=日志带+发送者≠-1
/// 门→FUN_6f30ada0 双成员 fire）。
pub const NETCMD_CONSUME_FIRE_TAILS: [(u32, u32); 2] =
    [(0x6f2f_a030, 0x6f2f_cdd0), (0x6f2f_a110, 0x6f2f_ce10)];

/// fire 带日志格式串原文锚（E-0178 H3 桥伪码字面：turn=env+0x1c68 逐记录
/// 计数〔E-0219 事实①〕、%s=类名带、from=发送者字节）。
pub const NETCMD_FIRE_LOG_FORMAT: &str = "War3Net: (INFO): turn %u: %s from %u\n";

/// 对话框命令对事件（消费点观察者收到的高层事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogClickEvent {
    /// 0x69=DialogButtonClick / 0x6a=DialogClick。
    pub subcode: u8,
    /// 发送者字节（命令对象 +0x15）。
    pub sender: u8,
}

/// 对话框域消费点观察者：消费命令对 {0x69, 0x6a}（E-0178 H3 两消费站的
/// 产品面），其余子码不处理（返回 false——观察者对的另一成员可接）。
#[derive(Debug, Default)]
pub struct DialogNetObserver {
    clicks: Vec<DialogClickEvent>,
}

impl DialogNetObserver {
    pub fn new() -> Self {
        Self::default()
    }

    /// 已收对话框命令对（流序）。
    pub fn clicks(&self) -> &[DialogClickEvent] {
        &self.clicks
    }
}

impl crate::netcmd::NetCommandObserver for DialogNetObserver {
    fn on_net_command(&mut self, cmd: &crate::netcmd::CommandDispatch) -> bool {
        match cmd.subcode {
            0x69 | 0x6a => {
                self.clicks.push(DialogClickEvent {
                    subcode: cmd.subcode,
                    sender: cmd.sender,
                });
                true
            }
            _ => false,
        }
    }
}

/// 接线：把对话框观察者注册进泵观察者对成员 A（this+0x4 位——产品决策，
/// 引擎双成员的注册方未证），返回共享柄供消费方读取事件。
pub fn wire_dialog_observer(
    pump: &mut crate::netcmd::CommandPump,
) -> std::rc::Rc<std::cell::RefCell<DialogNetObserver>> {
    let shared = std::rc::Rc::new(std::cell::RefCell::new(DialogNetObserver::new()));
    pump.observers_mut().subscribe(
        crate::netcmd::ObserverSlot::MemberA,
        Box::new(crate::netcmd::SharedObserver(std::rc::Rc::clone(&shared))),
    );
    shared
}
