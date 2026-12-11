//! 会话命令通道键注册表（E-0338 G1 体级消费；写码窗 LOADCHAIN-W 2026-12-10）。
//!
//! 证据契约：
//! - **证据锚**：E-0338（`docs/evidence/e0338.md`）G1 节——`FUN_6f30c180`
//!   （64 桶查环体）/`FUN_6f3119c0`（注册体，96 指令）/`FUN_6f311ae0`（通知尾跳
//!   6 指令）/`FUN_6f30ed20`/`FUN_6f30eda0`（双包装）；raw
//!   `evidence/raw/out-20261210081801-e0338a-*.json`＋
//!   `evidence/raw/out-20261210083615-e0338c-7e-senders-g1-registry-*.json`。
//! - **结构**（E-0338 G1-1）：注册表＝`[TLS 会话+0x34+(键&0x3f)×4]` **64 桶键
//!   哈希环**；节点 `{+0xc 环链, +0x10 键, +0x14 值, +0x18 载荷}`；查环按
//!   (键,值) 首中匹配；注册＝头插（空桶自环；walk 序=插入序=最旧在前）；
//!   **重复 (键,值) 命中→原地更新 +0x18 载荷**（重注册语义，
//!   `FUN_6f3119c0` else 支）。
//! - **包装**（G1-2/3）：注册包装 `FUN_6f30ed20(ecx=键, edx=值, 栈=载荷)`＝
//!   TLS 会话＋`FUN_6f3119c0`→分配 `CNetObserver::CallbackObserver`
//!   （vftable `0x6f986ff4`）→尾 `[会话+4] vt[2]` 派发；通知包装
//!   `FUN_6f30eda0(ecx=键, edx=值, 栈 a,b)`＝TLS＋`FUN_6f311ae0`→尾
//!   `[会话+0x10] vt[2]`。调用字节形（E-0229⑥）：
//!   `mov ecx,<键>; mov edx,<值>; push <a>; push <b>; call`。
//! - **模型边界（UNPROVEN）**：`[会话+4]`/`[会话+0x10]` 两接口 vt 实现体
//!   （回调调用环本体）未锚（E-0338 未决1）——本模型把通知显式化为
//!   按环序出回调载荷记录，不建模 vt 实现；会话对象 TLS 身份未锚。
//!   通知的栈参 a/b 语义未逐参（E-0229⑥ census 形；本模型不承载）。

/// 桶数（`键 & 0x3f` → 0..63；`FUN_6f30c180` `param_2 & 0x3f` 体级）。
pub const CHANNEL_BUCKET_COUNT: usize = 64;
/// 节点偏移（`FUN_6f3119c0` puVar2[3..6]＝+0xc/+0x10/+0x14/+0x18）。
pub const NODE_OFF_NEXT: u32 = 0xc;
pub const NODE_OFF_KEY: u32 = 0x10;
pub const NODE_OFF_VALUE: u32 = 0x14;
pub const NODE_OFF_PAYLOAD: u32 = 0x18;
/// `CNetObserver::CallbackObserver::vftable`（`FUN_6f3119c0` 体直写
/// `0x6f986ff4`；E-0338 G1-2）。
pub const CALLBACK_OBSERVER_VT: u32 = 0x6f98_6ff4;
/// BNET 魔数（`FUN_6f30e2d0()` 出参对合值 `'TENB'`；`FUN_6f2856d0`
/// 体级门，E-0338 G3-5）。
pub const BNET_MAGIC: u32 = 0x424e_4554;

/// 通道键族（census 0x40090072..81，E-0229⑥；本链消费面钉值——
/// GameStart/PlayerReady 两键单一源在 [`crate::glue::loadingpump`]，此处
/// 编译期对合防漂移）。
pub const KEY_SESSION_72: u32 = 0x4009_0072;
pub const KEY_PANEL_CB: u32 = 0x4009_0078;
pub const KEY_TWIN_A_REG: u32 = 0x4009_0079;
pub const KEY_TWIN_B_REG: u32 = 0x4009_007a;
pub const KEY_PLAYER_READY: u32 = 0x4009_007b;
pub const KEY_READY_GATE: u32 = 0x4009_0081;
const _: () = assert!(
    KEY_PLAYER_READY == crate::glue::loadingpump::EVENT_KEY_PLAYER_READY,
    "PlayerReady 键与 loadingpump 单一对合锚破坏"
);
const _: () = assert!(
    crate::glue::loadingpump::EVENT_KEY_GAME_START == 0x4009_007e,
    "GameStart 键钉值（E-0338 G2 10 站表同键）"
);

/// 通道节点（`FUN_6f3119c0` CallbackObserver 字段面 +0x10/+0x14/+0x18）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelNode {
    /// `+0x10` 键（0x4009xxxx 族）。
    pub key: u32,
    /// `+0x14` 值（发送形第二寄参；常为回调 fn 指针——本模型透传 u32）。
    pub value: u32,
    /// `+0x18` 载荷（重注册更新位）。
    pub payload: u32,
}

/// 通道事件（结构化执行序；载荷 u32 透传不释义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelEvent {
    /// 注册（新 (键,值) 节点头插）。
    Registered { key: u32, value: u32, payload: u32 },
    /// 重注册（同 (键,值) 命中→原地更新 +0x18；`FUN_6f3119c0` else 支）。
    Reregistered { key: u32, value: u32, payload: u32 },
    /// 通知派发（按桶环插入序逐节点；`invoked`=命中键的节点载荷序表）。
    Dispatched {
        key: u32,
        value: u32,
        invoked: usize,
    },
    /// 通知无观察者（桶空/无同键节点——结构化负记录）。
    NotifyNoObserver { key: u32, value: u32 },
}

/// 会话命令通道（64 桶键注册表的产品投影）。
///
/// 桶内 `Vec` 序=环插入序（最旧在前）——`FUN_6f3119c0` 头插环形结构的
/// walk 序对合（`FUN_6f30c180` 自桶头 +0xc 起按插入序遍历）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionChannel {
    buckets: Vec<Vec<ChannelNode>>,
    log: Vec<ChannelEvent>,
}

impl SessionChannel {
    pub fn new() -> Self {
        Self {
            buckets: vec![Vec::new(); CHANNEL_BUCKET_COUNT],
            log: Vec::new(),
        }
    }

    /// 桶下标（`键 & 0x3f`；GameStart 0x4009007e→62）。
    pub fn bucket_of(key: u32) -> usize {
        (key & 0x3f) as usize
    }

    /// 注册（`FUN_6f30ed20`/`FUN_6f3119c0` 形）：同 (键,值) 命中→更新载荷
    /// （Reregistered）；否则头插＝追加桶尾（Registered）。
    pub fn register(&mut self, key: u32, value: u32, payload: u32) {
        let bucket = &mut self.buckets[Self::bucket_of(key)];
        if let Some(node) = bucket.iter_mut().find(|n| n.key == key && n.value == value) {
            node.payload = payload;
            self.log.push(ChannelEvent::Reregistered {
                key,
                value,
                payload,
            });
            return;
        }
        bucket.push(ChannelNode {
            key,
            value,
            payload,
        });
        self.log.push(ChannelEvent::Registered {
            key,
            value,
            payload,
        });
    }

    /// 通知（`FUN_6f30eda0`/`FUN_6f311ae0` 形）：按桶插入序收集同键节点的
    /// **值**（+0x14＝`mov edx,<值>` 回调标识——派发调用的是值不是载荷；
    /// +0x18 载荷只在重注册时被 `FUN_6f3119c0` else 支更新）。无观察者→
    /// 结构化负记录。
    pub fn notify(&mut self, key: u32, value: u32) -> Vec<u32> {
        let bucket = &self.buckets[Self::bucket_of(key)];
        let invoked: Vec<u32> = bucket
            .iter()
            .filter(|n| n.key == key)
            .map(|n| n.value)
            .collect();
        if invoked.is_empty() {
            self.log.push(ChannelEvent::NotifyNoObserver { key, value });
        } else {
            self.log.push(ChannelEvent::Dispatched {
                key,
                value,
                invoked: invoked.len(),
            });
        }
        invoked
    }

    /// 事件日志（结构化执行序）。
    pub fn log(&self) -> &[ChannelEvent] {
        &self.log
    }

    /// 桶节点只读视图（测试/对账）。
    pub fn bucket_nodes(&self, key: u32) -> &[ChannelNode] {
        &self.buckets[Self::bucket_of(key)]
    }
}

impl Default for SessionChannel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E-0338 G1-1 钉值：桶数/节点偏移/vftable/GameStart 桶号 62。
    #[test]
    fn channel_structure_pins() {
        assert_eq!(CHANNEL_BUCKET_COUNT, 64);
        assert_eq!(NODE_OFF_NEXT, 0xc);
        assert_eq!(NODE_OFF_KEY, 0x10);
        assert_eq!(NODE_OFF_VALUE, 0x14);
        assert_eq!(NODE_OFF_PAYLOAD, 0x18);
        assert_eq!(CALLBACK_OBSERVER_VT, 0x6f98_6ff4);
        assert_eq!(BNET_MAGIC, 0x424e_4554, "'TENB' 魔数（FUN_6f2856d0 门）");
        // GameStart 键落桶 62（7e & 0x3f = 0x3e）。
        assert_eq!(SessionChannel::bucket_of(0x4009_007e), 62);
        assert_eq!(SessionChannel::bucket_of(0x4009_007b), 0x3b);
    }

    /// 注册/重注册语义（`FUN_6f3119c0` 双支）：同 (键,值) 更新载荷，异值共存。
    #[test]
    fn register_and_reregister() {
        let mut ch = SessionChannel::new();
        ch.register(0x4009_007e, 0x6f28_48d0, 1);
        ch.register(0x4009_007e, 0x6f28_4f90, 2);
        assert_eq!(ch.bucket_nodes(0x4009_007e).len(), 2, "异值两节点");
        // 同 (键,值) 重注册：原地更新载荷，节点数不变。
        ch.register(0x4009_007e, 0x6f28_48d0, 9);
        let nodes = ch.bucket_nodes(0x4009_007e);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].payload, 9, "重注册更新 +0x18 载荷");
        assert!(
            matches!(
                ch.log().last(),
                Some(ChannelEvent::Reregistered { payload: 9, .. })
            ),
            "重注册事件在案"
        );
    }

    /// 通知派发按插入序（最旧在前＝环 walk 序；派发返回值面 +0x14，载荷
    /// +0x18 不随派发）；无观察者负记录。
    #[test]
    fn notify_dispatch_order() {
        let mut ch = SessionChannel::new();
        ch.register(0x4009_007e, 0x6f28_48d0, 0xa);
        ch.register(0x4009_007e, 0x6f28_4f90, 0xb);
        ch.register(0x4009_007b, 0x6f2e_1bb0, 0xc);
        let hit = ch.notify(0x4009_007e, 0);
        assert_eq!(
            hit,
            vec![0x6f28_48d0, 0x6f28_4f90],
            "环插入序=最旧在前；派发=值面"
        );
        assert_eq!(ch.notify(0x4009_007f, 0), Vec::<u32>::new(), "空桶");
        assert!(matches!(
            ch.log().last(),
            Some(ChannelEvent::NotifyNoObserver { .. })
        ));
    }

    /// 键常量与 loadingpump 单一对合（编译期 assert 之外的运行期钉）。
    #[test]
    fn key_constants_pins() {
        assert_eq!(KEY_SESSION_72, 0x4009_0072);
        assert_eq!(KEY_PANEL_CB, 0x4009_0078);
        assert_eq!(KEY_TWIN_A_REG, 0x4009_0079);
        assert_eq!(KEY_TWIN_B_REG, 0x4009_007a);
        assert_eq!(KEY_READY_GATE, 0x4009_0081);
    }
}
