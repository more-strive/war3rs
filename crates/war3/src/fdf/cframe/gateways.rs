//! CBattleNetGateways 状态对象族（E-0017 事实C：AuGateway/GatewayPool/BattleNetGateways/GatewayEntry——CMainMenu+0x4a0 独立证据面）。
use super::*;

// ─────────────────────────
// CBattleNetGateways 状态对象（E-0017 事实C）
// ─────────────────────────

/// AUGATEWAY 记录（516B；+4 address[256] / +0x104 ENU[256] 双 0x100 串槽；
/// ZONE int 读序在 address 之后（FUN_6f2ac7b0：token→+4→ZONE int→token→+0x104），
/// **字段偏移未证**——模型不落偏移只落读序值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuGateway {
    pub address: [u8; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ADDRESS],
    pub enu: [u8; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ENU],
    /// ZONE 整型（读序第三位；偏移未证）。
    pub zone: i32,
}

impl Default for AuGateway {
    /// 双 0x100 串槽零填充（ctor 形态）。
    fn default() -> Self {
        AuGateway {
            address: [0; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ADDRESS],
            enu: [0; targets::AUGATEWAY_SIZE - targets::AUGATEWAY_OFF_ENU],
            zone: 0,
        }
    }
}

/// 池头（4 dword {cap,count,base,粒度}；E-0017/E-0106）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GatewayPool {
    pub cap: u32,
    pub count: u32,
    pub entries: Vec<AuGateway>,
    pub gran: u32,
}

/// CBattleNetGateways 状态对象（0x28B POD；存 CMainMenu+0x4a0；
/// ctor FUN_6f2a67c0 全零构造——非多态纯编译单元，无 RTTI/vtable）。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleNetGateways {
    /// +0x00 VER。
    pub ver: i32,
    /// +0x04 当前网关索引（-1=无）。
    pub selected: i32,
    /// +0x08 池头（bnserver+注册表域）。
    pub bnserver: GatewayPool,
    /// +0x18 第二池头（realms 域）。
    pub realms: GatewayPool,
}

impl Default for BattleNetGateways {
    /// ctor FUN_6f2a67c0 形状：10 dword 全零。
    fn default() -> Self {
        BattleNetGateways {
            ver: 0,
            selected: 0,
            bnserver: GatewayPool::default(),
            realms: GatewayPool::default(),
        }
    }
}

/// 一条网关语料（解析器 [`targets::INI_PARSER`] 读序投影：VER/ZONE 走
/// [`targets::INI_READ_INT`]、地址/ENU 走 [`targets::INI_READ_STR`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayEntry {
    pub address: String,
    pub zone: i32,
    pub enu: String,
}

impl BattleNetGateways {
    /// INI 装载入口模型（FUN_6f2f0810 ret 8 形状）：装载域打开 →
    /// [`targets::INI_PARSER`] 解析 → VER≥[`targets::VER_GATE`] 门 →
    /// 入池（source=0→bnserver 池 / 1→realms 池）。门未过=拒绝不落池。
    pub fn load_ini(&mut self, source: u32, ver: i32, entries: &[GatewayEntry]) -> bool {
        let passed = ver >= targets::VER_GATE;
        self.ver = ver;
        if !passed {
            return false;
        }
        let pool = match source {
            targets::SRC_BNSERVER => &mut self.bnserver,
            _ => &mut self.realms,
        };
        Self::load_into(pool, entries);
        true
    }

    /// 注册表装载模型（FUN_6f2f08a0 两段式 Ordinal_421 惯用法之后）：解码
    /// 得 VER + 条目序列（blob 逐字段机制/CDataStore 侧=残沿，模型收解码
    /// 结果），VER 门同源，入 bnserver+注册表域池。返回门通过与否。
    pub fn load_registry(&mut self, ver: i32, entries: &[GatewayEntry]) -> bool {
        let passed = ver >= targets::VER_GATE;
        self.ver = ver;
        if !passed {
            return false;
        }
        Self::load_into(&mut self.bnserver, entries);
        true
    }

    fn load_into(pool: &mut GatewayPool, entries: &[GatewayEntry]) {
        for e in entries {
            let mut g = AuGateway::default();
            let bytes = e.address.as_bytes();
            let n = bytes.len().min(g.address.len());
            g.address[..n].copy_from_slice(&bytes[..n]);
            let bytes = e.enu.as_bytes();
            let n = bytes.len().min(g.enu.len());
            g.enu[..n].copy_from_slice(&bytes[..n]);
            g.zone = e.zone;
            pool.entries.push(g);
            pool.count += 1;
        }
    }
}
