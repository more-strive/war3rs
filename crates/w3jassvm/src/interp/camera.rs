//! 相机记账域（UI 记账族收官 v2）：真图实调面 11 native 记账 + 少量真读回。
//!
//! 选型（数据驱动）：war3map.j 相机族调用 ~97 处（PanCameraToTimed×85、
//! CameraSetupSetField×7、SetCameraPosition×3、GetCameraTargetPosition×5…）。
//! 纯表现层状态、零模拟耦合——契约同 multiboard/env：**记账态测试直断**，
//! 消费方是 3.9+ 客户端壳（镜头跟随/过场运镜）。
//!
//! 真读回：`GetCameraTargetPositionX/Y`（SetCameraPosition/PanCameraTo[Timed]
//! 写侧记账，目标点即读数）。假设档：GetCameraField 无当前相机应用面记 0、
//! GetCameraEyePosition 无写入面记 0、GetCameraMargin 记 0——待客户端壳
//! 接镜头后换真值。ConvertCameraField memo（同码同柄，1.26 码 0..=7）。
//! 未实调的相机 native（SetCameraField/PanCameraToWithZ 等 35 个）留桩。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

pub(crate) struct CameraSetup {
    handle: Handle,
    /// camerafield 码 → 值（CameraSetupSetField；duration 纯过渡时长不记）
    fields: HashMap<i32, f32>,
    /// 目标点（CameraSetupSetDestPosition）
    dest: (f32, f32),
}

/// 相机表：实调面状态 + Convert memo（单键读写，永不遍历）
pub(crate) struct CameraTable {
    /// 当前镜头目标点（SetCameraPosition / PanCameraTo[Timed] 写）
    target: (f32, f32),
    /// 相机边界（192 刀 QP1 进场地基）：w3i camera_bounds 前四值归一
    /// （minx,miny,maxx,maxy）。None = 宿主未注入（零值——桩时代行为）
    pub(crate) bounds: Option<(f32, f32, f32, f32)>,
    setups: Vec<CameraSetup>,
    field_h: HashMap<i32, u32>,
    field_c: HashMap<u32, i32>,
}

impl CameraTable {
    pub(crate) fn new() -> Self {
        Self {
            target: (0.0, 0.0),
            bounds: None,
            setups: Vec::new(),
            field_h: HashMap::new(),
            field_c: HashMap::new(),
        }
    }

    fn get_mut(&mut self, h: Handle) -> Option<&mut CameraSetup> {
        self.setups.iter_mut().find(|s| s.handle == h)
    }

    pub(crate) fn field_of(&self, code: i32) -> Option<Handle> {
        self.field_h.get(&code).map(|&h| Handle(h))
    }

    pub(crate) fn field_put(&mut self, code: i32, h: Handle) {
        self.field_h.insert(code, h.0);
        self.field_c.insert(h.0, code);
    }

    fn field_code(&self, h: Handle) -> Option<i32> {
        self.field_c.get(&h.0).copied()
    }
}

impl Default for CameraTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中相机域 native → Some；None = 不是本域的，交给下一层分发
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
        // —— Convert memo（同码同柄）——
        "ConvertCameraField" => {
            let code = int(0);
            let h = match it.camera.field_of(code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.camera.field_put(code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        // —— setup 生命周期 + 字段/目标写读 ——
        "CreateCameraSetup" => {
            let h = it.alloc_handle();
            it.camera.setups.push(CameraSetup {
                handle: h,
                fields: HashMap::new(),
                dest: (0.0, 0.0),
            });
            r(Value::Handle(h))
        }
        "CameraSetupSetField" => {
            // 先解码再取可变借用（同表达式双借会冲突）
            let code = handle(1).and_then(|h| it.camera.field_code(h));
            if let (Some(s), Some(code)) = (handle(0).and_then(|h| it.camera.get_mut(h)), code) {
                s.fields.insert(code, num(2));
            }
            r(Value::Null)
        }
        "CameraSetupSetDestPosition" => {
            if let Some(s) = handle(0).and_then(|h| it.camera.get_mut(h)) {
                s.dest = (num(1), num(2));
            }
            r(Value::Null)
        }
        // —— 当前镜头目标点（真读回）——
        "SetCameraPosition" | "PanCameraTo" | "PanCameraToTimed" => {
            it.camera.target = (num(0), num(1)); // 时长/过渡参数记档忽略
            r(Value::Null)
        }
        "SetCameraQuickPosition" => {
            it.camera.target = (num(0), num(1));
            r(Value::Null)
        }
        "GetCameraTargetPositionX" => r(Value::Real(it.camera.target.0)),
        "GetCameraTargetPositionY" => r(Value::Real(it.camera.target.1)),
        // —— 记账/假设档零值面 ——
        "SetCameraBounds" => r(Value::Null), // 八参边界记账无读回，直断空转
        "GetCameraField" => r(Value::Real(0.0)), // 无当前相机应用面（假设档）
        "GetCameraEyePositionX" | "GetCameraEyePositionY" => r(Value::Real(0.0)),
        // —— 相机边界族（192 刀 QP1 进场地基）：真图 Blizzard.j 的
        //    InitMapRects 用它们建 bj_mapInitialPlayableArea（此前零值桩
        //    → 0×0 矩形 → 全图 enter 永不触发 → QP1 进场流全灭）
        "GetCameraBoundMinX" => r(Value::Real(it.camera.bounds.map_or(0.0, |b| b.0))),
        "GetCameraBoundMinY" => r(Value::Real(it.camera.bounds.map_or(0.0, |b| b.1))),
        "GetCameraBoundMaxX" => r(Value::Real(it.camera.bounds.map_or(0.0, |b| b.2))),
        "GetCameraBoundMaxY" => r(Value::Real(it.camera.bounds.map_or(0.0, |b| b.3))),
        // 四向同值假设档（引擎内部常量未证，真值待原版探针；QM1 只吃
        // 单调性——边界外扩量级对即可）
        "GetCameraMargin" => r(Value::Real(640.0)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
