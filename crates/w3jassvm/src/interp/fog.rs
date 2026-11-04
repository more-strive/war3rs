//! 雾修改器记账域（UI 记账族收官 v2）：真图实调面 7 native。
//!
//! 选型（数据驱动）：war3map.j 雾族调用 ~70 处（DestroyFogModifier×37、
//! CreateFogModifierRadius×35、FogModifierStart×21、FogModifierStop×11…）。
//! 纯表现层状态——契约同 camera：记账态直断，消费方 3.9+ 客户端壳。
//!
//! `IsUnitFogged` 假设档恒 false（真值需逐玩家视野台账——server 侧已有，
//! VM 侧无喂入面，记档）；`SetTerrainFogEx` 记账直断（六参色彩/距离，
//! 无读回 native）。ConvertFogState memo（同码同柄，1.26 码 FG_MASKED=1/
//! FOGGED=2/VISIBLE=4）。Create 的 owner/state/参数全记账不消费。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

struct FogMod {
    handle: Handle,
    /// fogstate 码（FG_OF_WAR_*；3.9+ 客户端壳的显示契约——记账不消费，
    /// 同 sound 读侧 allow 先例）
    #[allow(dead_code)]
    state: i32,
    started: bool,
}

/// 雾表：修改器列表 + Convert memo + 地形雾记账（单键读写）
pub(crate) struct FogTable {
    mods: Vec<FogMod>,
    state_h: HashMap<i32, u32>,
    state_c: HashMap<u32, i32>,
    /// SetTerrainFogEx 六参记账（density/r/g/b/zstart/zend）
    terrain_fog: [f32; 6],
}

impl FogTable {
    pub(crate) fn new() -> Self {
        Self {
            mods: Vec::new(),
            state_h: HashMap::new(),
            state_c: HashMap::new(),
            terrain_fog: [0.0; 6],
        }
    }

    fn get_mut(&mut self, h: Handle) -> Option<&mut FogMod> {
        self.mods.iter_mut().find(|m| m.handle == h)
    }

    pub(crate) fn state_of(&self, code: i32) -> Option<Handle> {
        self.state_h.get(&code).map(|&h| Handle(h))
    }

    pub(crate) fn state_put(&mut self, code: i32, h: Handle) {
        self.state_h.insert(code, h.0);
        self.state_c.insert(h.0, code);
    }

    fn state_code(&self, h: Handle) -> Option<i32> {
        self.state_c.get(&h.0).copied()
    }
}

impl Default for FogTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中雾域 native → Some；None 交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        "ConvertFogState" => {
            let code = int(0);
            let h = match it.fog.state_of(code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.fog.state_put(code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        // —— 修改器生命周期：Rect/Radius 两形（参数全记账不消费）——
        "CreateFogModifierRect" | "CreateFogModifierRadius" => {
            let state = handle(1).and_then(|h| it.fog.state_code(h)).unwrap_or(0);
            let h = it.alloc_handle();
            it.fog.mods.push(FogMod {
                handle: h,
                state,
                started: false,
            });
            r(Value::Handle(h))
        }
        "DestroyFogModifier" => {
            if let Some(h) = handle(0) {
                it.fog.mods.retain(|m| m.handle != h);
            }
            r(Value::Null)
        }
        "FogModifierStart" | "FogModifierStop" => {
            if let Some(m) = handle(0).and_then(|h| it.fog.get_mut(h)) {
                m.started = name == "FogModifierStart";
            }
            r(Value::Null)
        }
        // —— 假设档：VM 侧无逐玩家视野台账（server 有，无喂入面）——
        "IsUnitFogged" => r(Value::Bool(false)),
        // —— 地形雾六参记账（无读回 native）——
        "SetTerrainFogEx" => {
            it.fog.terrain_fog = [num(1), num(2), num(3), num(4), num(5), num(6)];
            r(Value::Null)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
