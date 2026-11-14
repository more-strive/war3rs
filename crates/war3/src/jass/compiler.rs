/// war3map.j=文本源码现场编译定案（scanner/Compile/Jass 直名）；
/// common.j/blizzard.j 装载体。
pub const FN_SCRIPT_LOAD: u32 = 0x6f1e_f8b0;

/// 错误指针表基（.data；表前导指针 DAT_6fb68ae0——错误表行线性查体
/// FUN_6f1e03f0 从此起步）。
pub const ERROR_TABLE_BASE: u32 = 0x6fb6_8ae8;
/// 表尾（哨兵行行址；区间 0x6fb68ae8..0x6fb68d28）。
pub const ERROR_TABLE_END: u32 = 0x6fb6_8d28;
/// 行 stride（观测值）。
pub const ERROR_TABLE_STRIDE: u32 = 0xc;
/// 行数（含 x=0 行与尾哨兵行）。
pub const ERROR_TABLE_ROWS: usize = 49;
/// 错误表行线性查体（DAT_6fb68ae0 起步 stride 3 匹配 in_ECX=错误码
/// 返行指针；表基 .text 直引仅 3 站=本体内，其余消费走计算索引）。
pub const FN_ERROR_TABLE_LOOKUP: u32 = 0x6f1e_03f0;

/// 错误表行（.data 原始转录：`{str 指针, x=错误码, y=辅助位}`）。
/// 数据源=`evidence/summaries/e0211i-discovery.txt` S2d 全表逐行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompileErrorEntry {
    /// 行址（stride 0xC 序列）。
    pub row_va: u32,
    /// 消息模板串址（.rdata）。
    pub str_va: u32,
    /// 错误码（枚举域 0x02..0x30，每码恰一行；x=0 行与哨兵
    /// 0x7f800000 见各行）。
    pub code: u32,
    /// 辅助位（行 21 y=1、哨兵行 y=0x42800000，其余 0——语义未证，
    /// 如实转录）。
    pub aux: u32,
    /// 消息模板（`%d`=行号；`%s`=串参，如实转录含原文引号）。
    pub text: &'static str,
}

/// 全表 49 行（表序）。
pub static COMPILE_ERROR_TABLE: [CompileErrorEntry; ERROR_TABLE_ROWS] = [
    CompileErrorEntry {
        row_va: 0x6fb6_8ae8,
        str_va: 0x6f96_64a8,
        code: 0x02,
        aux: 0,
        text: "unknown compile error on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8af4,
        str_va: 0x6f96_64cc,
        code: 0x03,
        aux: 0,
        text: "syntax error on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b00,
        str_va: 0x6f96_64e4,
        code: 0x1c,
        aux: 0,
        text: "unexpected ';' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b0c,
        str_va: 0x6f96_6500,
        code: 0x1b,
        aux: 0,
        text: "expected 'endif' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b18,
        str_va: 0x6f96_651c,
        code: 0x11,
        aux: 0,
        text: "found '=' when expecting '==' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b24,
        str_va: 0x6f96_6548,
        code: 0x13,
        aux: 0,
        text: "expected 'then' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b30,
        str_va: 0x6f96_6564,
        code: 0x14,
        aux: 0,
        text: "expected keyword \"takes\" on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b3c,
        str_va: 0x6f96_6588,
        code: 0x19,
        aux: 0,
        text: "expected keyword \"returns\" on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b48,
        str_va: 0x6f96_65b0,
        code: 0x1d,
        aux: 0,
        text: "expected type name on line %d ",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b54,
        str_va: 0x6f96_65d0,
        code: 0x1e,
        aux: 0,
        text: "expected a valid symbol name on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b60,
        str_va: 0x6f96_65f8,
        code: 0x1f,
        aux: 0,
        text: "expected a function name on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b6c,
        str_va: 0x6f96_661c,
        code: 0x20,
        aux: 0,
        text: "expected a variable name on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b78,
        str_va: 0x6f96_6640,
        code: 0x21,
        aux: 0,
        text: "expected a variable or function on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b84,
        str_va: 0x6f96_666c,
        code: 0x18,
        aux: 0,
        text: "expected a handle type on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b90,
        str_va: 0x6f96_6690,
        code: 0x22,
        aux: 0,
        text: "expected 'set' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8b9c,
        str_va: 0x6f96_66ac,
        code: 0x2f,
        aux: 0,
        text: "unregistered native function on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8ba8,
        str_va: 0x6f96_66d4,
        code: 0x26,
        aux: 0,
        text: "exitwhen used outside a loop",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8bb4,
        str_va: 0x6f96_66f4,
        code: 0x27,
        aux: 0,
        text: "need return value in function on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8bc0,
        str_va: 0x6f96_6720,
        code: 0x28,
        aux: 0,
        text: "unexpected return expression on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8bcc,
        str_va: 0x6f96_6748,
        code: 0x29,
        aux: 0,
        text: "type mismatch in assignment on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8bd8,
        str_va: 0x6f96_6770,
        code: 0x16,
        aux: 0,
        text: "invalid type for specified operator on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8be4,
        str_va: 0x6f96_67a0,
        code: 0x23,
        aux: 1,
        text: "expected argument list on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8bf0,
        str_va: 0x6f96_67c4,
        code: 0x24,
        aux: 0,
        text: "invalid argument type '%s' in call on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8bfc,
        str_va: 0x6f96_67f4,
        code: 0x25,
        aux: 0,
        text: "invalid number of arguments in call on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c08,
        str_va: 0x6f96_6824,
        code: 0x2a,
        aux: 0,
        text: "native declaration on line %d doesn't match registered version",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c14,
        str_va: 0x6f96_6864,
        code: 0x04,
        aux: 0,
        text: "attempt to set a constant variable on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c20,
        str_va: 0x6f96_6894,
        code: 0x05,
        aux: 0,
        text: "expected a ',' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c2c,
        str_va: 0x6f96_68b0,
        code: 0x06,
        aux: 0,
        text: "expected a ',' or 'returns' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c38,
        str_va: 0x6f96_68d8,
        code: 0x07,
        aux: 0,
        text: "illegal expression on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c44,
        str_va: 0x6f96_68f8,
        code: 0x08,
        aux: 0,
        text: "expected '[' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c50,
        str_va: 0x6f96_6910,
        code: 0x09,
        aux: 0,
        text: "expected ']' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c5c,
        str_va: 0x6f96_6928,
        code: 0x0a,
        aux: 0,
        text: "expected '(' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c68,
        str_va: 0x6f96_6940,
        code: 0x0b,
        aux: 0,
        text: "expected ')' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c74,
        str_va: 0x6f96_6958,
        code: 0x0c,
        aux: 0,
        text: "expected '=' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c80,
        str_va: 0x6f96_6970,
        code: 0x0d,
        aux: 0,
        text: "unexpected data at the end of line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c8c,
        str_va: 0x6f96_6998,
        code: 0x0e,
        aux: 0,
        text: "expected array index on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8c98,
        str_va: 0x6f96_69b8,
        code: 0x0f,
        aux: 0,
        text: "expected a code block on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8ca4,
        str_va: 0x6f96_69dc,
        code: 0x10,
        aux: 0,
        text: "expected 'endloop' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8cb0,
        str_va: 0x6f96_69fc,
        code: 0x12,
        aux: 0,
        text: "expected a valid statement on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8cbc,
        str_va: 0x6f96_6a24,
        code: 0x15,
        aux: 0,
        text: "expected 'extends' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8cc8,
        str_va: 0x6f96_6a44,
        code: 0x17,
        aux: 0,
        text: "expected 'function' on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8cd4,
        str_va: 0x6f96_6a64,
        code: 0x1a,
        aux: 0,
        text: "expected a parameter list on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8ce0,
        str_va: 0x6f96_6a8c,
        code: 0x2b,
        aux: 0,
        text: "expected 'call' before function on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8cec,
        str_va: 0x6f96_6ab8,
        code: 0x2c,
        aux: 0,
        text: "a constant function called a non-constant function on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8cf8,
        str_va: 0x6f96_6af8,
        code: 0x2d,
        aux: 0,
        text: "a global is being set on line %d from a constant function",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8d04,
        str_va: 0x6f96_6b34,
        code: 0x2e,
        aux: 0,
        text: "non-ordinal array index used on line %d",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8d10,
        str_va: 0x6f96_6b5c,
        code: 0x30,
        aux: 0,
        text: "variable indexed on line %d is not an array",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8d1c,
        str_va: 0x6f96_6b88,
        code: 0x00,
        aux: 0,
        text: "variable opn line %d cannot be declared constant",
    },
    CompileErrorEntry {
        row_va: 0x6fb6_8d28,
        str_va: 0x6f96_6bbc,
        code: 0x7f80_0000,
        aux: 0x4280_0000,
        text: "line %d error code missing",
    },
];

/// 按错误码查模板（FUN_6f1e03f0 线性查同序：表序首个 code 命中；
/// 枚举域 0x02..0x30 每码恰一行，x=0/哨兵 0x7f800000 亦可查中——
/// 机械查表语义，不猜引擎侧码域过滤）。
pub fn error_text(code: u32) -> Option<&'static str> {
    COMPILE_ERROR_TABLE
        .iter()
        .find(|e| e.code == code)
        .map(|e| e.text)
}
