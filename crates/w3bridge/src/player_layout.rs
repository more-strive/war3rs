//! 地图原生玩家与世界/网络座位的初始化契约；VM 的 Player/GetPlayerId 不改号。

/// 原生 16 槽分别对应的网络所有者与阵营。电脑/中立可有阵营但无网络座位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerLayout {
    owners: [Option<u8>; 16],
    teams: [u8; 16],
}

impl Default for PlayerLayout {
    fn default() -> Self {
        Self {
            owners: std::array::from_fn(|i| Some(i as u8)),
            teams: std::array::from_fn(|i| match i {
                0..=4 => 0,
                5..=9 => 1,
                _ => 2,
            }),
        }
    }
}

impl PlayerLayout {
    /// 座位编号不得重复，阵营仅允许双方与中立（0/1/2）。
    pub fn new(owners: [Option<u8>; 16], teams: [u8; 16]) -> Result<Self, &'static str> {
        let mut seen = [false; 16];
        for owner in owners.iter().flatten() {
            let Some(entry) = seen.get_mut(*owner as usize) else {
                return Err("网络座位超出 16 槽范围");
            };
            if *entry {
                return Err("多个原生玩家指向同一网络座位");
            }
            *entry = true;
        }
        if teams.iter().any(|team| *team > 2) {
            return Err("未知阵营");
        }
        Ok(Self { owners, teams })
    }

    pub fn player(&self, native: u8) -> Option<u8> {
        self.owners.get(native as usize).copied().flatten()
    }

    pub fn native(&self, player: u8) -> Option<u8> {
        self.owners
            .iter()
            .position(|owner| *owner == Some(player))
            .map(|i| i as u8)
    }

    /// 原生槽的阵营（世界侧换装刀公开读面：宿主缺省/推导对拍用；
    /// 出生与 SetUnitOwner 的世界阵营源）
    pub fn team(&self, native: u8) -> u8 {
        self.teams.get(native as usize).copied().unwrap_or(2)
    }
}
