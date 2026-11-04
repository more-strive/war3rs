//! native 注册表：签名驱动默认桩 + 少量真实现。
//!
//! 注册表由 common.j / common.ai 的 native 声明自动生成（签名 = 返回 Kind），
//! 未实现的 native 按返回类型给零值——引擎里 native 永远存在且不缺席，
//! 桩的意义是让"还没接真行为"与"行为就是返回默认"在脚本视角不可区分。
//! 真实现分十六处：本文件的纯函数/creator；计时器域（interp::timers）；
//! 触发器域（interp::triggers）；单位事件域（interp::events）；chat 事件域
//! （interp::chat）；状态域（interp::states）；组域（interp::groups）；力域
//! （interp::forces）；玩家域（interp::players）；hashtable 域（interp::hashtable）；
//! 模拟桥域（interp::sim）；伤害域（interp::damage）；ability 记账域
//! （interp::abilities）；
//! 单位域/几何域/region 域
//! （interp::units / interp::geometry / interp::regions）
//! ——引擎域 native 需要解释器状态，落在那边。

use std::collections::HashMap;

use crate::value::{Handle, Kind, Value, PLAYER_BASE};

/// 返回 None = 注册表里没这个 native（未声明/拼写错——交给解释器报错）
pub type NativeResult = Option<Value>;

/// creator 型 native：每次调用分配新 handle。名字表即清单——引擎语义就是
/// "每次调用产出新句柄"，先覆盖初始化语料实际触达的，其余按需补。
/// （CreateTimer/CreateTrigger/Filter/Condition/CreateGroup/CreateForce/
///   Location/Rect/CreateRegion 已升格真实现，见模块注释）
const CREATORS: &[&str] = &[
    "CreateSound",
    "CreateSoundFromLabel",
    "CreateCameraSetup",
    "CreateQuest",
    "CreateMultiboard",
    "CreateLeaderboard",
    "CreateTextTag",
    "CreateImage",
    "CreateFogModifierRect",
    "CreateFogModifierRadius",
];

pub struct NativeTable {
    /// native 名 → 返回 Kind（来自解析出的声明签名）
    rets: HashMap<String, Kind>,
    /// 调用计数（观测：脚本到底用了哪些 native、用了多少）
    pub counts: HashMap<String, u64>,
    /// 桩化调用计数（`w3cli coverage` 报告的"桩"侧）：落入分配桩/零值桩
    /// 的次数。counts 与 stubs 的差集 = 域实现 + 本表真实现
    pub stubs: HashMap<String, u64>,
}

impl NativeTable {
    pub fn new() -> Self {
        Self {
            rets: HashMap::new(),
            counts: HashMap::new(),
            stubs: HashMap::new(),
        }
    }

    /// 注册一条 native 签名（重复注册以先到为准——引擎装载顺序同理）
    pub fn register(&mut self, name: &str, ret: Kind) {
        self.rets.entry(name.to_string()).or_insert(ret);
    }

    /// 引擎域 native（interp::timers/triggers）经此记账，调用统计不分家
    pub(crate) fn touch(&mut self, name: &str) {
        *self.counts.entry(name.to_string()).or_insert(0) += 1;
    }

    pub fn contains(&self, name: &str) -> bool {
        self.rets.contains_key(name)
    }

    /// 调用。`alloc` 是常规 handle 分配器（creator 用）；玩家柄不占常规空间
    pub fn call(&mut self, name: &str, args: &[Value], alloc: &mut u32) -> NativeResult {
        let ret = *self.rets.get(name)?;
        *self.counts.entry(name.to_string()).or_insert(0) += 1;
        match name {
            // —— 纯转换：引擎语义逐条对齐 ——
            "I2R" => Some(Value::Real(get_real(&args[0]))),
            "R2I" => Some(Value::Int(get_real(&args[0]) as i32)),
            "S2I" => Some(Value::Int(prefix_int(get_str(&args[0])))),
            "S2R" => Some(Value::Real(prefix_real(get_str(&args[0])))),
            "I2S" => Some(Value::Str(get_int(&args[0]).to_string().into())),
            // 引擎 R2S 固定 3 位小数（"1.000"）
            "R2S" => Some(Value::Str(format!("{:.3}", get_real(&args[0])).into())),
            // R2SW(real, width, precision)：宽度右对齐
            "R2SW" => {
                let (r, w, p) = (get_real(&args[0]), get_int(&args[1]), get_int(&args[2]));
                Some(Value::Str(
                    format!("{:>w$.p$}", r, w = w.max(0) as usize, p = p.max(0) as usize).into(),
                ))
            }
            "B2S" => Some(Value::Str(
                if get_bool(&args[0]) { "true" } else { "false" }.into(),
            )),
            "GetHandleId" => Some(Value::Int(match &args[0] {
                Value::Handle(h) => h.0 as i32,
                _ => 0,
            })),
            // —— Player：稳定柄（脚本里按柄比较/做字典键都依赖确定性）——
            "Player" => Some(Value::Handle(Handle(
                PLAYER_BASE + get_int(&args[0]).max(0) as u32,
            ))),
            // —— 字符串三件套（纯函数；DotA 模式选择解析链 W62/W22 的
            // 最小需求——零值桩下 "-ap" 归一化为空串、逐段匹配全空转，
            // 33184 无标志静默 return，出兵链断在第一步）——
            // JASS 字符串按字节计（ASCII 图脚本）；SubString 端点 [start,end)
            // 越界钳位、负 end = 到串尾（社区实证语义）
            "StringLength" => Some(Value::Int(get_str(&args[0]).len() as i32)),
            "SubString" => {
                let (s, start, end) = (
                    get_str(&args[0]).as_bytes(),
                    get_int(&args[1]),
                    get_int(&args[2]),
                );
                let len = s.len() as i32;
                let start = start.clamp(0, len);
                let end = if end < 0 { len } else { end.clamp(start, len) };
                Some(Value::Str(
                    String::from_utf8_lossy(&s[start as usize..end as usize]).into(),
                ))
            }
            "StringCase" => {
                let s = get_str(&args[0]);
                Some(Value::Str(
                    if get_bool(&args[1]) {
                        s.to_ascii_uppercase()
                    } else {
                        s.to_ascii_lowercase()
                    }
                    .into(),
                ))
            }
            _ if CREATORS.contains(&name) => {
                // 分配桩：句柄唯一但无对象语义——桩册在计（coverage 依据）
                *self.stubs.entry(name.to_string()).or_insert(0) += 1;
                *alloc += 1;
                Some(Value::Handle(Handle(*alloc)))
            }
            // —— 其余：签名驱动零值桩（桩册在计） ——
            _ => {
                *self.stubs.entry(name.to_string()).or_insert(0) += 1;
                Some(ret.default())
            }
        }
    }
}

impl Default for NativeTable {
    fn default() -> Self {
        Self::new()
    }
}

// native 实现侧的取参助手：类型检查已过的脚本不会走错型，
// 但解释器要能安全面对任何输入（含绕过类型检查的调用路径）——错型一律取零值
fn get_int(v: &Value) -> i32 {
    match v {
        Value::Int(i) => *i,
        _ => 0,
    }
}

fn get_real(v: &Value) -> f32 {
    match v {
        Value::Real(r) => *r,
        Value::Int(i) => *i as f32,
        _ => 0.0,
    }
}

fn get_bool(v: &Value) -> bool {
    matches!(v, Value::Bool(true))
}

fn get_str(v: &Value) -> &str {
    match v {
        Value::Str(s) => s,
        _ => "",
    }
}

/// C atoi 风格：前导数字（可带符号/小数部分忽略），无数字则 0
fn prefix_int(s: &str) -> i32 {
    let t = s.trim_start();
    let bytes = t.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return 0;
    }
    t[..i].parse().unwrap_or(0)
}

/// C atof 风格前缀解析，失败 0.0
fn prefix_real(s: &str) -> f32 {
    let t = s.trim_start();
    let bytes = t.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i == 0 {
        return 0.0;
    }
    t[..i].parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    //! 桩记账三分类（真实现/分配桩/零值桩）——coverage 报告的地基：
    //! 分类错一档，报告的"下一刀选刀依据"就指错一个方向

    use crate::Interp;

    const NATIVES: &str = "
native I2S takes integer i returns string
native SetCameraPosition takes real x, real y returns nothing
native CreateFogModifierRect takes player p, integer fogtype, real x, real y, real w, real h, boolean afterSunset returns fogmodifier
";

    fn interp() -> Interp<'static> {
        let prog = w3jass::parse(&format!(
            "{NATIVES}\n
globals
string s = \"\"
endglobals
function main takes nothing returns nothing
    set s = I2S(7)
    call SetCameraPosition(100.0, 200.0)
    call SetCameraPosition(300.0, 400.0)
    call CreateFogModifierRect(null, 0, 0.0, 0.0, 100.0, 100.0, false)
    call CreateFogModifierRect(null, 1, 0.0, 0.0, 100.0, 100.0, true)
endfunction"
        ))
        .expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        it
    }

    /// I2S（本表真实现）不进桩册；SetCameraPosition（零值桩）与
    /// CreateFogModifierRect（分配桩）进桩册且计数正确；总量 = 全部调用
    /// （不分真桩）。样例曾是 CreateQuest/QuestSetTitle——quest 域落地后
    /// 变真，换仍为桩的相机/迷雾修改器族（quest/sound 刀顺带改）
    #[test]
    fn stub_accounting_separates_real_and_stubbed() {
        let it = interp();
        assert_eq!(
            it.stub_natives(),
            vec![
                ("CreateFogModifierRect".to_string(), 2), // 同为 ×2，名升序在前
                ("SetCameraPosition".to_string(), 2),
            ],
            "桩册应恰含分配桩与零值桩（按次数降序、同次数名升序）"
        );
        assert_eq!(it.native_call_total(), 5, "总量含真实现（I2S×1）");
        match it.global("s") {
            Some(crate::Value::Str(s)) => assert_eq!(s.as_ref(), "7"),
            o => panic!("s 应为 \"7\"，实际 {o:?}"),
        }
    }
}
