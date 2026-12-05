//! 对局命令分发注册链（E-0335 INPUT-EV2 增补 Q2 消费；纯核——15 项注册表
//! ＋64 桶哈希注册/注销＋包装观察者 thunk＋命令对象布局；fire 终端观察者
//! 对的构造方沿留）。
//!
//! # 证据链（INPUT-EV2 Q2；摘要 C 节 58 断言背书；负结论推翻实录）
//!
//! - **负结论勘误**：e0335 本档 E 节「全镜像 dword 扫零命中」被推翻——四外层
//!   体全镜像 dword 各恰 2 站、全 B8 形（`mov edx,imm32`）；「非表挂接」收窄
//!   为「非 push/C7/rdata 表挂接」。
//! - **FUN_6f6a05c0=注册体**（15 连 `push 0; push 0; mov edx,<执行体>;
//!   mov cl,<码>; call 0x6f30ed60`）、**FUN_6f6a04e0=注销体**（15 连
//!   `push 0; mov edx,<执行体>; mov cl,<码>; call 0x6f30f9e0`）；两体 E8 各
//!   恰 1 站：注册←0x6f1cd125、注销←0x6f1c2154（会话两端对称对）。
//! - **15 项表（(cl&0xffff)|0xa0000 → 执行体）**：见 [`REGISTRY_TABLE`]；
//!   E-0262 事实③ SEND_PATHS（0x16..0x1c）＝发送侧，**本表＝同码的接收侧
//!   handler**，两面对合；四外层体挂 0x11/0x12/0x14/0x15。
//! - **注册链**：0x6f30ed60（前奏 `movzx ecx,cl; and 0xffff; or 0xa0000; pop;
//!   jmp 0x6f30ed20`）→0x6f3119c0：查 0x6f30c180（**64 桶哈希 `码&0x3f`**，
//!   匹配=[节点+0x10]码∧[+0x14]fn）→未命中则建节点（模式基构 0x6f055c90＋
//!   覆写 vt=0x6f986ff4；[+0x10]=码、[+0x14]=fn、[+0x18]=edx ctx）入 entry+4
//!   链表＋entry+0x1c 哈希；命中则就地改 [+0x18]。**注销链**：0x6f30f9e0→
//!   0x6f30f9a0→0x6f313040（查旧→0x6f056e00 摘链→毁）。表宿主＝tag-0xd 域
//!   对象（0x6f04efb0(0xd)→[+0x10]→[+8]）0x304 步长记录（arg0 索引，15 站
//!   全传 0）；泵统计层 0x6f310c80（[entry+0x284] 逐玩家字节计数、
//!   [esi+0x2258/0x225c] 全局）。
//! - **派发闭环**：fire 终端 FUN_6f30ada0＝`(this+4)→[vt+0x10](cmd)`（raw 首
//!   9 字节真字节过；第二臂 `(this+0x10)→[vt+0x10]`＝E-0210 观察者对双派发
//!   形）→键表→包装观察者 **slot3=0x6f30fee0 thunk：`edx=[+0x18]、eax=[+0x14]、
//!   call eax`、ret 4**——四外层体以 thiscall(事件) 被调、edx=ctx（uc_emu32
//!   G3 过：桩截获 edx=[+0x18]=0xBEEF、ecx=事件）。
//! - **命令对象布局**（外层体读法）：{**+0x15=槽 byte、+0x18=flags u16、
//!   +0x1c=订单 id、+0x28/+0x2c=坐标 f32×2**}；同布局旁证＝聊天 handler
//!   0x6f3515c0（[+0x15]=槽→FUN_6f1c3330、[+0x18]=串载荷）。
//!
//! # 边界（未证不实现，沿留）
//!
//! - fire 终端观察者对（this+4/this+0x10）对象的构造方与身份；注入站（谁
//!   构造 0xa001x 命令对象并 fire）——不建模。
//! - 注销链查旧失败的返回形状未逐句（摘要只锁链边）——模型按布尔承载。

// ─────────────────────────
// 15 项注册表
// ─────────────────────────

/// 命令码基（(cl&0xffff)|0xa0000）。
pub const CODE_BASE: u32 = 0xa_0000;
/// 15 项注册表（(cl, 执行体 VA)；cl∈0x10..0x1e 连续带——摘要 C 节
/// 「FUN_6f6a05c0＝15 连注册体，15/15 逐项对合」的逐项值，机械解析对拍在
/// tests/battle_input_e0335.rs 走探针源 expect 字典）。
pub const REGISTRY_TABLE: [(u8, u32); 15] = [
    (0x10, 0x6f69_bea0),
    (0x11, 0x6f69_e240),
    (0x12, 0x6f69_c830),
    (0x13, 0x6f69_c1b0),
    (0x14, 0x6f69_d910),
    (0x15, 0x6f69_d360),
    (0x16, 0x6f69_f080),
    (0x17, 0x6f69_b990),
    (0x18, 0x6f69_e9b0),
    (0x19, 0x6f69_ee20),
    (0x1a, 0x6f69_e900),
    (0x1b, 0x6f69_ef90),
    (0x1c, 0x6f69_b7d0),
    (0x1d, 0x6f69_b6f0),
    (0x1e, 0x6f69_b930),
];

/// 命令码构造（注册前奏 raw 形：movzx ecx,cl → and 0xffff → or 0xa0000）。
pub fn wire_code(cl: u8) -> u32 {
    ((cl as u32) & 0xffff) | CODE_BASE
}

/// 注册/注销体锚。
pub const FN_REGISTER_BODY: u32 = 0x6f6a_05c0;
pub const FN_UNREGISTER_BODY: u32 = 0x6f6a_04e0;
/// 注册体 E8 站（0x6f1cd125）与注销体 E8 站（0x6f1c2154）——会话两端对称对。
pub const REGISTER_CALL_SITE: u32 = 0x6f1c_d125;
pub const UNREGISTER_CALL_SITE: u32 = 0x6f1c_2154;
/// 注册前奏（0x6f30ed60）→中继（0x6f30ed20）→主链（0x6f3119c0）。
pub const FN_REGISTER_PREAMBLE: u32 = 0x6f30_ed60;
pub const FN_REGISTER_RELAY: u32 = 0x6f30_ed20;
pub const FN_REGISTER_MAIN: u32 = 0x6f31_19c0;
/// 查表体（0x6f30c180；64 桶哈希）。
pub const FN_LOOKUP: u32 = 0x6f30_c180;
/// 注销链（0x6f30f9e0→0x6f30f9a0→0x6f313040→摘链 0x6f056e00）。
pub const FN_UNREGISTER_PREAMBLE: u32 = 0x6f30_f9e0;
pub const FN_UNREGISTER_RELAY: u32 = 0x6f30_f9a0;
pub const FN_UNREGISTER_MAIN: u32 = 0x6f31_3040;
pub const FN_UNLINK: u32 = 0x6f05_6e00;
/// 表宿主解析（tag-0xd 域对象：0x6f04efb0(0xd)→[+0x10]→[+8]）。
pub const FN_TAG_TABLE_HOST: u32 = 0x6f04_efb0;
pub const TAG_TABLE_HOST_ID: u32 = 0xd;
/// 0x304 步长记录域。
pub const TAG_TABLE_STRIDE: u32 = 0x304;
/// 泵统计层（0x6f310c80；[entry+0x284] 逐玩家计数、[esi+0x2258/0x225c] 全局）。
pub const FN_PUMP_STATS: u32 = 0x6f31_0c80;
pub const STATS_PER_PLAYER_OFF: u32 = 0x284;
pub const STATS_GLOBAL_A_OFF: u32 = 0x2258;
pub const STATS_GLOBAL_B_OFF: u32 = 0x225c;

// ─────────────────────────
// 64 桶注册表纯核
// ─────────────────────────

/// 桶数（`码&0x3f`）。
pub const BUCKETS: usize = 64;
/// 包装观察者 vt（未命中建节点覆写表；slot3=0x6f30fee0 thunk）。
pub const WRAPPER_VT: u32 = 0x6f98_6ff4;
/// 包装观察者 slot3 thunk（0x6f30fee0）。
pub const FN_WRAPPER_THUNK: u32 = 0x6f30_fee0;
/// fire 终端（0x6f30ada0；观察者对双派发，E-0210 形）。
pub const FN_FIRE_TERMINAL: u32 = 0x6f30_ada0;

/// 注册表节点（raw 节点域：+0x10 码／+0x14 fn／+0x18 ctx）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegNode {
    /// `[node+0x10]`＝命令码。
    pub code: u32,
    /// `[node+0x14]`＝执行体。
    pub handler: u32,
    /// `[node+0x18]`＝上下文（edx）。
    pub ctx: u32,
}

/// 注册结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterOutcome {
    /// 未命中→建节点（模式基构＋覆写 vt=WRAPPER_VT）。
    Created { bucket: usize },
    /// 命中→就地改 [+0x18]。
    ContextReplaced { bucket: usize },
}

/// 注销结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnregisterOutcome {
    /// 查旧命中→摘链→毁。
    Removed { bucket: usize },
    /// 查旧未命中。
    NotFound,
}

/// 命令分发注册表（64 桶；每桶内节点序=entry+4 链表插入序）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommandRegistry {
    buckets: Vec<Vec<RegNode>>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        CommandRegistry {
            buckets: vec![Vec::new(); BUCKETS],
        }
    }

    /// 桶号（`码&0x3f`——查表体 0x6f30c180 哈希）。
    pub fn bucket_of(code: u32) -> usize {
        (code & 0x3f) as usize
    }

    /// 查表（0x6f30c180 匹配＝[+0x10]码∧[+0x14]fn）。
    pub fn find(&self, code: u32, handler: u32) -> Option<(usize, usize)> {
        let bucket = Self::bucket_of(code);
        self.buckets
            .get(bucket)?
            .iter()
            .position(|n| n.code == code && n.handler == handler)
            .map(|i| (bucket, i))
    }

    /// 注册（0x6f3119c0 转录：查旧→命中改 ctx／未命中建节点入链表＋哈希）。
    pub fn register(&mut self, cl: u8, handler: u32, ctx: u32) -> RegisterOutcome {
        let code = wire_code(cl);
        let bucket = Self::bucket_of(code);
        if let Some((_, i)) = self.find(code, handler) {
            self.buckets[bucket][i].ctx = ctx;
            return RegisterOutcome::ContextReplaced { bucket };
        }
        self.buckets[bucket].push(RegNode { code, handler, ctx });
        RegisterOutcome::Created { bucket }
    }

    /// 注销（0x6f313040 转录：查旧→摘链→毁；查旧域按同码同 fn 匹配）。
    pub fn unregister(&mut self, cl: u8, handler: u32) -> UnregisterOutcome {
        let code = wire_code(cl);
        let Some((bucket, i)) = self.find(code, handler) else {
            return UnregisterOutcome::NotFound;
        };
        self.buckets[bucket].remove(i);
        UnregisterOutcome::Removed { bucket }
    }

    /// 桶内节点（审计面）。
    pub fn bucket(&self, code: u32) -> &[RegNode] {
        &self.buckets[Self::bucket_of(code)]
    }
}

/// 包装观察者 slot3 thunk 形状（0x6f30fee0 raw：`edx=[+0x18]、eax=[+0x14]、
/// call eax`、ret 4——执行体以 thiscall(事件) 被调、edx=ctx）。
pub fn wrapper_thunk(node: &RegNode) -> (u32, u32) {
    (node.handler, node.ctx)
}

// ─────────────────────────
// 命令对象与 fire 终端
// ─────────────────────────

/// 命令对象布局（外层体读法转录）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CommandObject {
    /// `[cmd+0x15]`＝槽 byte（聊天旁证：→FUN_6f1c3330 本机槽）。
    pub slot: u8,
    /// `[cmd+0x18]`＝flags u16（聊天旁证：串载荷域）。
    pub flags: u16,
    /// `[cmd+0x1c]`＝订单 id。
    pub order_id: u32,
    /// `[cmd+0x28]`＝坐标 x（f32）。
    pub x: f32,
    /// `[cmd+0x2c]`＝坐标 y（f32）。
    pub y: f32,
}

/// 命令对象域偏移（raw 字面）。
pub mod cmd_layout {
    pub const SLOT_OFF: u32 = 0x15;
    pub const FLAGS_OFF: u32 = 0x18;
    pub const ORDER_ID_OFF: u32 = 0x1c;
    pub const X_OFF: u32 = 0x28;
    pub const Y_OFF: u32 = 0x2c;
}

/// 观察者对（fire 终端双臂对象域；构造方沿留——只承载派发形状）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ObserverPair {
    /// `(this+4)` 臂对象（vt+0x10 派发）。
    pub a: Option<u32>,
    /// `(this+0x10)` 臂对象（vt+0x10 派发；E-0210 观察者对第二臂）。
    pub b: Option<u32>,
}

/// fire 终端派发账（FUN_6f30ada0：两臂各 `→[vt+0x10](cmd)`；序=a 先 b 后，
/// ‖ 双派发语义承 E-0210）。返回 (臂, 对象) 序列——对象 None 臂不出账。
pub fn fire_terminal(pair: &ObserverPair) -> Vec<(u8, u32)> {
    let mut out = Vec::new();
    if let Some(o) = pair.a {
        out.push((0, o));
    }
    if let Some(o) = pair.b {
        out.push((1, o));
    }
    out
}

/// 命令族子码→接收侧执行体查表（[`REGISTRY_TABLE`] 单一源）。
pub fn handler_of(cl: u8) -> Option<u32> {
    REGISTRY_TABLE
        .iter()
        .find(|&&(c, _)| c == cl)
        .map(|&(_, h)| h)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 15 项表连续带与查表单一源（逐项值机械解析对拍在集成套件走探针源）。
    #[test]
    fn registry_table_shape() {
        assert_eq!(REGISTRY_TABLE.len(), 15);
        // cl 连续带 0x10..0x1e。
        for (i, (cl, _)) in REGISTRY_TABLE.iter().enumerate() {
            assert_eq!(*cl, 0x10 + i as u8);
        }
        // 查表单一源：四外层体挂 0x11/0x12/0x14/0x15。
        assert_eq!(handler_of(0x11), Some(0x6f69_e240));
        assert_eq!(handler_of(0x12), Some(0x6f69_c830));
        assert_eq!(handler_of(0x14), Some(0x6f69_d910));
        assert_eq!(handler_of(0x15), Some(0x6f69_d360));
        assert_eq!(handler_of(0x1f), None, "带外");
    }

    /// 命令码构造（movzx/and/or 前奏形）：cl 高位域可安全丢弃。
    #[test]
    fn wire_code_prelude() {
        assert_eq!(wire_code(0x10), 0xa0010);
        assert_eq!(wire_code(0x1e), 0xa001e);
        // movzx cl → 高 24 位为零，and 0xffff 恒等，or 0xa0000 置基。
        assert_eq!(wire_code(0xff), 0x000a_00ff);
    }

    /// 注册表纯核：建节点/改 ctx/摘链/64 桶哈希。
    #[test]
    fn registry_register_unregister_buckets() {
        let mut reg = CommandRegistry::new();
        // 未命中→建节点。
        assert_eq!(
            reg.register(0x12, 0x6f69_c830, 0xBEEF),
            RegisterOutcome::Created {
                bucket: CommandRegistry::bucket_of(0xa0012)
            }
        );
        // 命中同 (码,fn)→改 ctx。
        assert_eq!(
            reg.register(0x12, 0x6f69_c830, 0xDEAD),
            RegisterOutcome::ContextReplaced { bucket: 0x12 }
        );
        let nodes = reg.bucket(0xa0012);
        assert_eq!(nodes.len(), 1);
        assert_eq!(
            nodes[0],
            RegNode {
                code: 0xa0012,
                handler: 0x6f69_c830,
                ctx: 0xDEAD
            }
        );
        // 同码异 fn＝独立节点（匹配＝码∧fn 双条件）。
        reg.register(0x12, 0x6f69_f080, 1);
        assert_eq!(reg.bucket(0xa0012).len(), 2);
        // 64 桶哈希：0xa0012 → 0x12&0x3f=0x12。
        assert_eq!(CommandRegistry::bucket_of(0xa0012), 0x12);
        assert_eq!(
            CommandRegistry::bucket_of(0xa0052),
            0x12,
            "0xa0012 与 0xa0052 同桶（&0x3f）"
        );
        // 注销：命中摘链。
        assert_eq!(
            reg.unregister(0x12, 0x6f69_f080),
            UnregisterOutcome::Removed { bucket: 0x12 }
        );
        assert_eq!(reg.bucket(0xa0012).len(), 1);
        assert_eq!(
            reg.unregister(0x12, 0x6f69_f080),
            UnregisterOutcome::NotFound
        );
    }

    /// 包装 thunk 与 fire 终端派发账。
    #[test]
    fn wrapper_thunk_and_fire_terminal() {
        let node = RegNode {
            code: 0xa0012,
            handler: 0x6f69_c830,
            ctx: 0xBEEF,
        };
        // thunk：eax=[+0x14]=handler、edx=[+0x18]=ctx（G3 真字节对拍面）。
        assert_eq!(wrapper_thunk(&node), (0x6f69_c830, 0xBEEF));
        // fire 终端双臂（a‖b；空臂不出账）。
        let pair = ObserverPair {
            a: Some(0x111),
            b: Some(0x222),
        };
        assert_eq!(fire_terminal(&pair), vec![(0, 0x111), (1, 0x222)]);
        let half = ObserverPair {
            a: None,
            b: Some(0x222),
        };
        assert_eq!(fire_terminal(&half), vec![(1, 0x222)]);
        assert!(fire_terminal(&ObserverPair::default()).is_empty());
    }

    /// 命令对象布局域与聊天旁证形状。
    #[test]
    fn command_object_layout() {
        let cmd = CommandObject {
            slot: 3,
            flags: 0x1234,
            order_id: 0xa0012,
            x: 1.5,
            y: 2.5,
        };
        assert_eq!(cmd.slot, 3);
        // 布局偏移锚（raw 外层体读点）。
        assert_eq!(cmd_layout::SLOT_OFF, 0x15);
        assert_eq!(cmd_layout::FLAGS_OFF, 0x18);
        assert_eq!(cmd_layout::ORDER_ID_OFF, 0x1c);
        assert_eq!(cmd_layout::X_OFF, 0x28);
        assert_eq!(cmd_layout::Y_OFF, 0x2c);
        // 泵统计域锚。
        assert_eq!(STATS_PER_PLAYER_OFF, 0x284);
        assert_eq!(TAG_TABLE_STRIDE, 0x304);
        assert_eq!(TAG_TABLE_HOST_ID, 0xd);
    }
}
