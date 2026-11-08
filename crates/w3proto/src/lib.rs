//! w3proto —— 客户端↔服务器线格式（M3 v0）
//!
//! 设计要点（ARCHITECTURE §5.6）：
//! - **与传输解耦**：只做消息 ↔ 字节，不碰 WebSocket/TCP；升级 QUIC 时线格式不动；
//! - **下行按玩家可见性过滤后编码**——本 crate 不做过滤（那是 w3server 的职责），
//!   但提供的量化（位置 i16、1 单位 = 1 LSB）保证编码不携带精度外的信息；
//! - **上行 = 命令流**：命令也是自有录像的存储单元（录像 = 命令流重放）；
//! - 解码面对不可信输入：计数设上限、任何截断/坏 tag 都报错，绝不 panic。
//!
//! v1 下行有两种形态（M3 后期接的增量）：
//! - [`ServerMsg::Snapshot`] 全量关键帧：自包含，丢包/重连后从它重建；
//! - [`ServerMsg::Delta`] 实体级增量：只带 `removed` + 变化的 `upsert` + 事件，
//!   无变化且无事件时服务器干脆不发包。客户端用 [`Delta::apply_to`] 合并。
//!
//! 增量是**实体级**（整条 19 B 记录，含 1 B 残影标志）而非字段级：13 个实体里变 1 个仍省 ~85%，
//! 字段级 delta 等到带宽成为实测瓶颈再做——过早优化会把线格式锁死。
//!
//! 模块按职责分层（§4.1）：`wire`（字节机器）/ `entity`（实体词表）/
//! `frame`（帧形态与合并）/ `order`（上行指令，录像共用）/ `client`（上行消息）/
//! `server`（下行消息）/ `view`（客户端视图）；公共 API 全部经 crate 根
//! re-export，路径稳定不随内部分层漂移。

mod client;
mod entity;
mod frame;
mod map;
mod order;
mod server;
mod view;
mod wire;

pub use client::ClientMsg;
pub use entity::{
    facing_bucket, ActionCode, EntityKind, EntityState, GameEvent, FACING_BUCKETS, FACING_KEEP,
};
pub use frame::{apply_snapshot, Delta, Snapshot};
pub use map::{map_fingerprint, validate_map};
pub use order::Order;
pub use server::{
    AbilityTextEntry, Cooldowns, DestructableDelta, Destructables, DestructibleEntry,
    GroundItemEntry, GroundItems, HeroPanel, PlayerResources, PlayerUnits, RejectCode, Scoreboard,
    ServerMsg, ShopCatalog, ShopEntry, DESTRUCTABLES_CAP, DESTRUCT_KILL_CAP, GROUND_ITEMS_CAP,
    PLAYER_UNITS_CAP,
};
pub use view::ClientView;
pub use wire::ProtoError;

/// 服务器 tick 频率（对齐原版手感的目标值，§5.6）
pub const TICK_RATE_HZ: u32 = 20;

pub type PlayerId = u8; // 0..=15（对战槽位）
pub type EntityId = u32;
pub type Tick = u32;

/// 世界坐标量化：1 单位 = 1 LSB。±32768 覆盖 16384 跨度的地图（DotA [-8192,8192]）绰绰有余
pub mod quant {
    pub fn encode_pos(v: f32) -> i16 {
        v.round().clamp(-32768.0, 32767.0) as i16
    }
    pub fn decode_pos(v: i16) -> f32 {
        v as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quant_clamps_and_rounds() {
        assert_eq!(quant::encode_pos(1.4), 1);
        assert_eq!(quant::encode_pos(1.5), 2);
        assert_eq!(quant::encode_pos(-1.5), -2); // round 半数远离零
        assert_eq!(quant::encode_pos(99999.0), 32767);
        assert_eq!(quant::encode_pos(-99999.0), -32768);
    }

    #[test]
    fn decoder_rejects_garbage_without_panicking() {
        // 确定性"迷你模糊"：LCG 产随机字节流喂解码器，只允许 Err、不允许 panic
        let mut seed = 0x5EED_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for len in 0..40usize {
            let mut buf = vec![0u8; len];
            for b in buf.iter_mut() {
                *b = (next() & 0xFF) as u8;
            }
            let _ = ClientMsg::decode(&buf);
            let _ = ServerMsg::decode(&buf);
        }
        // 构造截断：合法消息从中间砍断
        let full = ClientMsg::Commands {
            ack_tick: 7,
            orders: vec![Order::Stop { unit: 1 }],
        }
        .encode();
        for cut in 0..full.len() {
            assert!(
                ClientMsg::decode(&full[..cut]).is_err(),
                "cut={cut} 不应解码成功"
            );
        }
        // 计数超限
        let mut bad = vec![2u8, 0, 0, 0, 0, 255, 0]; // 255 条命令
        assert!(ClientMsg::decode(&bad).is_err());
        bad[0] = 9; // 坏 tag
        assert!(matches!(
            ClientMsg::decode(&bad),
            Err(ProtoError::BadTag(9))
        ));
    }
}
