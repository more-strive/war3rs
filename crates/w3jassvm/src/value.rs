//! 运行时值与声明侧类型（子类型抹平——解释器不区分 handle 子类型）

use std::rc::Rc;

/// 运行时值。字符串/代码引用用 `Rc<str>`：JASS 字符串是值语义，克隆必须廉价
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i32),
    Real(f32),
    Bool(bool),
    Str(Rc<str>),
    /// `function NAME` 代码引用（按名携带；ExecuteFunc/回调注册用）
    Code(Rc<str>),
    Handle(Handle),
    /// `null`（与任何 handle 比较 = 判空；字符串/代码的空值同此）
    Null,
}

/// handle id。0 保留（引擎 null 句柄即 0）；玩家柄从 `PLAYER_BASE` 起。
/// Hash 给 hashtable 域做表键（只按键读写，永不迭代）；Ord 给商店库存
/// 域的 BTreeMap（补货拍 = 时间推进型记账态，取确定序遍历）
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Handle(pub u32);

impl Value {
    /// 数值强制（JASS int→real 隐转在 native 调参处落地；错型取 0——
    /// 类型检查过的脚本不会走到，这是给绕过检查的调用路径兜底）
    pub(crate) fn as_num(&self) -> f32 {
        match self {
            Value::Real(r) => *r,
            Value::Int(i) => *i as f32,
            _ => 0.0,
        }
    }

    /// 布尔强制（错型取 false）
    pub(crate) fn as_bool(&self) -> bool {
        matches!(self, Value::Bool(true))
    }

    /// 句柄参数（null / 错型 → None）
    pub(crate) fn as_handle(&self) -> Option<Handle> {
        match self {
            Value::Handle(h) => Some(*h),
            _ => None,
        }
    }

    /// code 参数（null / 错型 → None；引擎里 null handler 合法，见 Blizzard.j:770）
    pub(crate) fn as_code(&self) -> Option<Rc<str>> {
        match self {
            Value::Code(c) => Some(c.clone()),
            _ => None,
        }
    }
}

/// 玩家柄基址：引擎里 Player(0) 的 GetHandleId 是 0x10000001（社区通识），
/// 照抄使地图脚本里 `GetHandleId(Player(0))` 类比较天然正确
pub const PLAYER_BASE: u32 = 0x1000_0001;

/// 声明侧类型（`integer/real/boolean/string/code` + 一切 handle 子类型 → Handle）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Nothing,
    Integer,
    Real,
    Boolean,
    String,
    Code,
    Handle,
}

impl Kind {
    /// 类型名 → Kind。未知名（用户 `type` 子树）一律 Handle——运行时无子类型
    pub fn from_ty(name: &str) -> Kind {
        match name {
            "integer" => Kind::Integer,
            "real" => Kind::Real,
            "boolean" => Kind::Boolean,
            "string" => Kind::String,
            "code" => Kind::Code,
            "nothing" => Kind::Nothing,
            _ => Kind::Handle,
        }
    }

    /// 该类型的零值（未初始化变量/数组空槽/1.24+ 错型返回值的运行时零化）
    pub fn default(self) -> Value {
        match self {
            Kind::Nothing | Kind::Code | Kind::Handle => Value::Null,
            Kind::Integer => Value::Int(0),
            Kind::Real => Value::Real(0.0),
            Kind::Boolean => Value::Bool(false),
            Kind::String => Value::Str("".into()),
        }
    }
}
