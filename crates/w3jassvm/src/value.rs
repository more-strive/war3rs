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

/// handle id。0 保留（引擎 null 句柄即 0）；玩家柄从 `PLAYER_BASE` 起
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(pub u32);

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
