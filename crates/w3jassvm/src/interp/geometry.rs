//! 几何域 native（location/rect 两张坐标表 + 空间枚举的几何判据）。
//!
//! 语义锁（语料实证，1.26 签名照抄）：
//! - **Location/Rect 是带坐标的 creator**（此前注册表桩只分句柄不带数据，
//!   本域升格真实现——InitMapRects 的 bj_mapInitialPlayableArea 由此成真）；
//! - GetRectCenterX/Y = 中点 (min+max)/2——除以 2 是 2 的幂，f32 精确；
//! - GroupEnumUnitsInRect[Counted] / InRangeOfLoc[Counted] 重建式枚举，
//!   与 InRange 同制（共用 groups::enum_units，候选创建序、filter 内
//!   GetEnumUnit 可见、Counted 收满即停）；**矩形含边界**（闭区间，
//!   与 InRange 的边界等号同规）。
//!
//! **假设而非实证**（记此处待定案）：null/已移除的 location/rect 查询 =
//! 坐标零值，但**作枚举判据时空转**（不动组——null 判据没有可推的圆心/
//! 矩形）；MoveRectToLoc 保持宽高把中心移到 loc；GetUnitLoc 对已移除
//! 单位给 (0,0) 新 location。Region（rect 聚合容器 + enter/leave 事件）
//! 留待事件刀。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

#[derive(Clone, Copy, Default)]
pub(crate) struct Rect4 {
    pub(crate) minx: f32,
    pub(crate) miny: f32,
    pub(crate) maxx: f32,
    pub(crate) maxy: f32,
}

/// 几何表：location/rect 各一张，按 handle id 查找，**永不遍历**
/// （确定性纪律；枚举走单位表的创建序，不走这里）
pub(crate) struct Geometry {
    locs: HashMap<u32, (f32, f32)>,
    rects: HashMap<u32, Rect4>,
    /// 地图边界三 native 的全局 rect（QP1 进场流地基，192 刀）：
    /// GetPlayableMapRect / GetEntireMapRect / GetWorldBounds 同源。
    /// None = 宿主未注入（零值 rect 惰性建——与桩时代行为兼容）
    playable: Option<Handle>,
    entire: Option<Handle>,
}

impl Geometry {
    pub(crate) fn new() -> Self {
        Self {
            locs: HashMap::new(),
            rects: HashMap::new(),
            playable: None,
            entire: None,
        }
    }

    /// 边界槽读取（native 惰性建两步法：先查后建，避开 alloc 借用交叠）
    pub(crate) fn map_rect_get(&self, entire: bool) -> Option<Handle> {
        if entire {
            self.entire
        } else {
            self.playable
        }
    }

    /// 边界槽写入（新句柄入表为零值——注入前调用的桩兼容行为）
    pub(crate) fn map_rect_set(&mut self, entire: bool, h: Handle) {
        self.rects.entry(h.0).or_default();
        if entire {
            self.entire = Some(h);
        } else {
            self.playable = Some(h);
        }
    }

    /// 地图边界注入（宿主初始化参数——不进 tick 哈希，ADR-0009 纪律）。
    /// playable 取 w3i 相机边界、entire = playable 外扩 pad（边界带）。
    /// 重复注入覆盖旧句柄（幂等组装）
    pub(crate) fn set_map_bounds(
        &mut self,
        playable_handle: impl FnOnce() -> Handle,
        entire_handle: impl FnOnce() -> Handle,
        (minx, miny, maxx, maxy): (f32, f32, f32, f32),
        pad: f32,
    ) {
        let p = playable_handle();
        self.rects.insert(
            p.0,
            Rect4 {
                minx,
                miny,
                maxx,
                maxy,
            },
        );
        self.playable = Some(p);
        let e = entire_handle();
        self.rects.insert(
            e.0,
            Rect4 {
                minx: minx - pad,
                miny: miny - pad,
                maxx: maxx + pad,
                maxy: maxy + pad,
            },
        );
        self.entire = Some(e);
    }

    pub(crate) fn loc_create(&mut self, h: Handle, x: f32, y: f32) {
        self.locs.insert(h.0, (x, y));
    }

    pub(crate) fn loc_remove(&mut self, h: Handle) {
        self.locs.remove(&h.0);
    }

    pub(crate) fn loc_move(&mut self, h: Handle, x: f32, y: f32) {
        if self.locs.contains_key(&h.0) {
            self.locs.insert(h.0, (x, y));
        }
    }

    pub(crate) fn loc_get(&self, h: Handle) -> Option<(f32, f32)> {
        self.locs.get(&h.0).copied()
    }

    pub(crate) fn rect_create(&mut self, h: Handle, r: Rect4) {
        self.rects.insert(h.0, r);
    }

    pub(crate) fn rect_remove(&mut self, h: Handle) {
        self.rects.remove(&h.0);
    }

    pub(crate) fn rect_get(&self, h: Handle) -> Option<Rect4> {
        self.rects.get(&h.0).copied()
    }
}

impl Default for Geometry {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中几何域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let r = |v: Value| Some(Ok(v));
    match name {
        "Location" => {
            let h = it.alloc_handle();
            it.geom.loc_create(h, num(0), num(1));
            r(Value::Handle(h))
        }
        "RemoveLocation" => {
            if let Some(h) = handle(0) {
                it.geom.loc_remove(h);
            }
            r(Value::Null)
        }
        "MoveLocation" => {
            if let Some(h) = handle(0) {
                it.geom.loc_move(h, num(1), num(2));
            }
            r(Value::Null)
        }
        "GetLocationX" | "GetLocationY" => {
            let v = handle(0)
                .and_then(|h| it.geom.loc_get(h))
                .map_or(0.0, |(x, y)| if name == "GetLocationX" { x } else { y });
            r(Value::Real(v))
        }
        // 单位当前位置包一个新 location（已移除单位 → (0,0)，防御值）
        "GetUnitLoc" => {
            let (x, y) = handle(0)
                .and_then(|u| it.units.get(u))
                .map_or((0.0, 0.0), |u| (u.x, u.y));
            let h = it.alloc_handle();
            it.geom.loc_create(h, x, y);
            r(Value::Handle(h))
        }
        // 地图边界三 native（192 刀 QP1 进场地基）：无注入 = 惰性零值 rect
        //（真句柄——与桩时代 GetRectMaxX==0 观测兼容）；注入后同柄复用
        //（InitMapRects 惯用法 bj_mapInitialPlayableArea 全局单例贴原版）
        "GetPlayableMapRect" | "GetEntireMapRect" | "GetWorldBounds" => {
            // WorldBounds = 整个世界可达域——与 entire 同一张（引擎无
            // 地图外概念，假设档记档；消费面 = 全图枚举判据，够用）
            let want_entire = name != "GetPlayableMapRect";
            let h = match it.geom.map_rect_get(want_entire) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.geom.map_rect_set(want_entire, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        "Rect" => {
            let h = it.alloc_handle();
            it.geom.rect_create(
                h,
                Rect4 {
                    minx: num(0),
                    miny: num(1),
                    maxx: num(2),
                    maxy: num(3),
                },
            );
            r(Value::Handle(h))
        }
        "RemoveRect" => {
            if let Some(h) = handle(0) {
                it.geom.rect_remove(h);
            }
            r(Value::Null)
        }
        "SetRect" => {
            if let Some(h) = handle(0) {
                let rr = Rect4 {
                    minx: num(1),
                    miny: num(2),
                    maxx: num(3),
                    maxy: num(4),
                };
                if it.geom.rects.contains_key(&h.0) {
                    it.geom.rects.insert(h.0, rr);
                }
            }
            r(Value::Null)
        }
        "GetRectMinX" | "GetRectMinY" | "GetRectMaxX" | "GetRectMaxY" | "GetRectCenterX"
        | "GetRectCenterY" => {
            let v = handle(0)
                .and_then(|h| it.geom.rect_get(h))
                .map_or(0.0, |b| {
                    match name {
                        "GetRectMinX" => b.minx,
                        "GetRectMinY" => b.miny,
                        "GetRectMaxX" => b.maxx,
                        "GetRectMaxY" => b.maxy,
                        // 中点：(min+max)/2，除以 2 是 2 的幂——f32 精确
                        "GetRectCenterX" => (b.minx + b.maxx) / 2.0,
                        _ => (b.miny + b.maxy) / 2.0,
                    }
                });
            r(Value::Real(v))
        }
        // 保持宽高，中心平移到 loc（宽高 = max−min，中心 = (min+max)/2）
        "MoveRectToLoc" => {
            let h = handle(0)?;
            let (cx, cy) = match handle(1).and_then(|l| it.geom.loc_get(l)) {
                Some(c) => c,
                None => return r(Value::Null), // null/已移除 loc：空转
            };
            if let Some(b) = it.geom.rect_get(h) {
                let (hw, hh) = ((b.maxx - b.minx) / 2.0, (b.maxy - b.miny) / 2.0);
                it.geom.rects.insert(
                    h.0,
                    Rect4 {
                        minx: cx - hw,
                        miny: cy - hh,
                        maxx: cx + hw,
                        maxy: cy + hh,
                    },
                );
            }
            r(Value::Null)
        }
        // ———— 空间枚举：几何判据取候选，组重建共用 groups::enum_units ————
        "GroupEnumUnitsInRect" | "GroupEnumUnitsInRectCounted" => {
            let g = handle(0)?;
            let Some(b) = handle(1).and_then(|rh| it.geom.rect_get(rh)) else {
                return r(Value::Null); // null/已移除 rect：空转（不动组）
            };
            let filter = handle(2).and_then(|b| it.sched.boolexpr(b));
            let cands = it.units.in_rect(b.minx, b.miny, b.maxx, b.maxy);
            let limit = (name == "GroupEnumUnitsInRectCounted").then(|| match args.get(3) {
                Some(Value::Int(i)) => *i,
                _ => 0,
            });
            Some(super::groups::enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        "GroupEnumUnitsInRangeOfLoc" | "GroupEnumUnitsInRangeOfLocCounted" => {
            let g = handle(0)?;
            let Some((x, y)) = handle(1).and_then(|l| it.geom.loc_get(l)) else {
                return r(Value::Null); // null/已移除 loc：空转（不动组）
            };
            let radius = num(2);
            let filter = handle(3).and_then(|b| it.sched.boolexpr(b));
            let cands = it.units.in_range(x, y, radius);
            let limit = (name == "GroupEnumUnitsInRangeOfLocCounted").then(|| match args.get(4) {
                Some(Value::Int(i)) => *i,
                _ => 0,
            });
            Some(super::groups::enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const NATIVES: &str = "
native Location takes real x, real y returns location
native RemoveLocation takes location whichLocation returns nothing
native MoveLocation takes location whichLocation, real newX, real newY returns nothing
native GetLocationX takes location whichLocation returns real
native GetLocationY takes location whichLocation returns real
native GetUnitLoc takes unit whichUnit returns location
native Rect takes real minx, real miny, real maxx, real maxy returns rect
native RemoveRect takes rect whichRect returns nothing
native SetRect takes rect whichRect, real minx, real miny, real maxx, real maxy returns nothing
native GetRectMinX takes rect whichRect returns real
native GetRectMinY takes rect whichRect returns real
native GetRectMaxX takes rect whichRect returns real
native GetRectMaxY takes rect whichRect returns real
native GetRectCenterX takes rect whichRect returns real
native GetRectCenterY takes rect whichRect returns real
native MoveRectToLoc takes rect whichRect, location newCenterLoc returns nothing
native CreateGroup takes nothing returns group
native ForGroup takes group whichGroup, code callback returns nothing
native GroupEnumUnitsInRect takes group whichGroup, rect r, boolexpr filter returns nothing
native GroupEnumUnitsInRectCounted takes group whichGroup, rect r, boolexpr filter, integer countLimit returns nothing
native GroupEnumUnitsInRangeOfLoc takes group whichGroup, location whichLocation, real radius, boolexpr filter returns nothing
native GroupEnumUnitsInRangeOfLocCounted takes group whichGroup, location whichLocation, real radius, boolexpr filter, integer countLimit returns nothing
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
";

    fn load(src: &str) -> Interp<'static> {
        let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        it
    }

    fn real(it: &Interp<'_>, n: &str) -> f32 {
        match it.global(n) {
            Some(Value::Real(v)) => *v,
            o => panic!("{n} 应为实数，实际 {o:?}"),
        }
    }

    fn int(it: &Interp<'_>, n: &str) -> i32 {
        match it.global(n) {
            Some(Value::Int(i)) => *i,
            o => panic!("{n} 应为整数，实际 {o:?}"),
        }
    }

    /// Location 建/移/读、Rect 建改读、中点精确、MoveRectToLoc 保宽高、
    /// GetUnitLoc 包单位坐标；防御面：已移除查询 = 零值
    #[test]
    fn loc_and_rect_roundtrip() {
        let it = load(
            "
globals
location l = null
rect r = null
real lx = -1.0
real ly = -1.0
real minx = -1.0
real cy = -1.0
real cx2 = -1.0
real cy2 = -1.0
real cx3 = -1.0
real cy3 = -1.0
real maxx3 = -1.0
real ulx = -1.0
real removed_x = -1.0
endglobals
function main takes nothing returns nothing
    set l = Location(3.5, -2.5)
    call MoveLocation(l, 10.0, 20.0)
    set lx = GetLocationX(l)
    set ly = GetLocationY(l)
    set r = Rect(0.0, 0.0, 8.0, 6.0)
    set minx = GetRectMinX(r)
    set cy = GetRectCenterY(r)
    call SetRect(r, 1.0, 2.0, 5.0, 10.0)
    set cx2 = GetRectCenterX(r)
    set cy2 = GetRectCenterY(r)
    call MoveRectToLoc(r, l)
    set cx3 = GetRectCenterX(r)
    set cy3 = GetRectCenterY(r)
    set maxx3 = GetRectMaxX(r)
    set ulx = GetLocationX(GetUnitLoc(CreateUnit(Player(0), 'hfoo', 7.0, 9.0, 0.0)))
    call RemoveLocation(l)
    set removed_x = GetLocationX(l)
endfunction",
        );
        assert_eq!(real(&it, "lx"), 10.0, "MoveLocation 后读新值");
        assert_eq!(real(&it, "ly"), 20.0);
        assert_eq!(real(&it, "minx"), 0.0);
        assert_eq!(real(&it, "cy"), 3.0, "中点 (0+6)/2");
        assert_eq!(real(&it, "cx2"), 3.0, "SetRect 后 (1+5)/2");
        assert_eq!(real(&it, "cy2"), 6.0, "(2+10)/2");
        // MoveRectToLoc(r, l=(10,20))：宽 4 高 8 保持 → 中心 (10,20)、maxx 12
        assert_eq!(real(&it, "cx3"), 10.0, "中心平移到 loc");
        assert_eq!(real(&it, "cy3"), 20.0);
        assert_eq!(real(&it, "maxx3"), 12.0, "宽高保持");
        assert_eq!(real(&it, "ulx"), 7.0, "GetUnitLoc 包单位坐标");
        assert_eq!(real(&it, "removed_x"), 0.0, "已移除 location 读零值");
    }

    /// 矩形枚举：闭区间含四边、Counted 收满即停、null rect 按无候选走
    /// 重建语义（组被清空——与 r<0 / 空候选同规，非"保持不动"）
    #[test]
    fn enum_in_rect_bounds_inclusive() {
        let it = load(
            "
globals
group g = null
rect r = null
integer visits = 0
integer visits2 = 0
integer visits3 = 0
endglobals
function Count takes nothing returns nothing
    set visits = visits + 1
endfunction
function Count2 takes nothing returns nothing
    set visits2 = visits2 + 1
endfunction
function Count3 takes nothing returns nothing
    set visits3 = visits3 + 1
endfunction
function main takes nothing returns nothing
    set g = CreateGroup()
    set r = Rect(0.0, 0.0, 10.0, 10.0)
    call CreateUnit(Player(0), 'hfoo', 5.0, 5.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', 0.0, 5.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', 10.0, 10.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', 10.01, 5.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', -0.01, 5.0, 0.0)
    call GroupEnumUnitsInRect(g, r, null)
    call ForGroup(g, function Count)
    call GroupEnumUnitsInRectCounted(g, r, null, 2)
    call ForGroup(g, function Count2)
    call GroupEnumUnitsInRect(g, null, null)
    call ForGroup(g, function Count3)
endfunction",
        );
        assert_eq!(
            int(&it, "visits"),
            3,
            "闭区间：含 (0,5) 与 (10,10) 边界点，不含 10.01/-0.01"
        );
        assert_eq!(int(&it, "visits2"), 2, "Counted 收满即停");
        assert_eq!(
            int(&it, "visits3"),
            0,
            "null rect 无候选 → 重建语义清空（桩时代此处置为「保持不动」）"
        );
    }

    /// 圆心取自 location：与 GroupEnumUnitsInRange 同判据（平方距离 ≤ r²）；
    /// null loc 按无候选走重建语义（组被清空）
    #[test]
    fn enum_in_range_of_loc() {
        let it = load(
            "
globals
group g = null
location c = null
integer visits = 0
integer visits2 = 0
endglobals
function Count takes nothing returns nothing
    set visits = visits + 1
endfunction
function Count2 takes nothing returns nothing
    set visits2 = visits2 + 1
endfunction
function main takes nothing returns nothing
    set g = CreateGroup()
    set c = Location(10.0, 10.0)
    call CreateUnit(Player(0), 'hfoo', 13.0, 14.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', 16.0, 10.0, 0.0)
    call CreateUnit(Player(0), 'hfoo', 10.0, 10.0, 0.0)
    call GroupEnumUnitsInRangeOfLoc(g, c, 5.0, null)
    call ForGroup(g, function Count)
    call GroupEnumUnitsInRangeOfLocCounted(g, null, 100.0, null, 1)
    call ForGroup(g, function Count2)
endfunction",
        );
        assert_eq!(
            int(&it, "visits"),
            2,
            "圆心 (10,10) r=5：含 3-4-5 边界点与圆心单位，不含 (16,10)"
        );
        assert_eq!(
            int(&it, "visits2"),
            0,
            "null loc 无候选 → 重建语义清空（桩时代此处置为「保持不动」）"
        );
    }
}
