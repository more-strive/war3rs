//! M3 数学 / 字符串 / 转换 / `ExecuteFunc` 面（E-0328 §4；入口 VA 取静态摘要 §1
//! 名表；纯函数体＝[`crate::world_runtime::misc_ui_flow::math_str`]）。
//!
//! 产串五名（`I2S`/`R2S`/`R2SW`/`SubString`/`StringCase`）：VM 串模型＝字面量表 id，
//! 产出串不在表内即结构化拒（`STR_OUT_UNREACHABLE`）——**不静默返 null 串**。

use super::{bool_arg, int_arg, int_slot, null_slot, out_string, real_arg, real_slot, text_arg};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::misc_ui_flow::math_str;

/// `Hversion` 实参超出真字节向量覆盖的 `{0,1}`——矩阵/表外读未取证（流程面
/// `VersionCompatible`/`VersionSupported` 用）。
pub(super) const VERSION_DOMAIN: &str =
    "Hversion 实参超出 {0,1}——矩阵/表外读未取证（VER-C*/VER-S1 只覆盖 0 与 1）";

pub(super) fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let out = match name {
        // 乘 0x3c8efa35。
        "Deg2Rad" => Ok(real_slot(math_str::deg2rad(real_arg(args, 0)))),
        // 乘 0x42652ee1。
        "Rad2Deg" => Ok(real_slot(math_str::rad2deg(real_arg(args, 0)))),
        // |x|>1.0f 严格返 0.0f（非 NaN）。
        "Acos" => Ok(real_slot(math_str::acos(real_arg(args, 0)))),
        "Asin" => Ok(real_slot(math_str::asin(real_arg(args, 0)))),
        // 0x6f0533c0＝atan2(x, 1.0)。
        "Atan" => Ok(real_slot(math_str::atan(real_arg(args, 0)))),
        // soft_div(sin, cos) 0x6f054150。
        "Tan" => Ok(real_slot(math_str::tan(real_arg(args, 0)))),
        "Pow" => Ok(real_slot(math_str::pow(
            real_arg(args, 0),
            real_arg(args, 1),
        ))),
        // 0x6f053b90。
        "I2R" => Ok(real_slot(math_str::i2r(int_arg(args, 0)))),
        // 0x6f052f80：向零截断＋饱和。
        "R2I" => Ok(int_slot(math_str::r2i(real_arg(args, 0)))),
        // K-5 四素数打包 → JASS RNG 状态（值字/索引字）。其后的抽样流经
        // `jass_rng::JassRng`——该核（E-0253 转录）与 E-0322/E-0328 真字节不符
        // （U-M18，阻塞）；`0x6f675fe0` 的 45 流引擎 RNG 重填未转录（U-M10）。
        "SetRandomSeed" => {
            let (s0, s1) = math_str::set_random_seed(int_arg(args, 0));
            core.set_rng_state(s0, s1);
            Ok(null_slot())
        }
        // 空/null 早退 0；非空走 Storm!590。
        "StringHash" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            Ok(int_slot(math_str::string_hash(&text)))
        }
        // K-2：i16 截断＋原地 NUL 哨兵。
        "SubString" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let out = math_str::substring(&text, int_arg(args, 1), int_arg(args, 2));
            out_string(core, name, &out)
        }
        // K-3。
        "R2SW" => {
            let out = math_str::r2sw(real_arg(args, 0), int_arg(args, 1), int_arg(args, 2));
            out_string(core, name, &out)
        }
        // ＝R2SW(x,0,3)。
        "R2S" => {
            let out = math_str::r2s(real_arg(args, 0));
            out_string(core, name, &out)
        }
        // K-4。
        "S2R" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            Ok(real_slot(math_str::s2r(&text)))
        }
        "I2S" => {
            let out = math_str::i2s(int_arg(args, 0));
            out_string(core, name, &out)
        }
        // MSVCR120!atoi。
        "S2I" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            Ok(int_slot(math_str::s2i(&text)))
        }
        "StringLength" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            Ok(int_slot(math_str::string_length(&text)))
        }
        // ASCII 折叠，上限 1023B。
        "StringCase" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let out = math_str::string_case(&text, bool_arg(args, 1));
            out_string(core, name, &out)
        }
        // 0x6f1bf830 → 0x6f7e2d90 查名：缺失静默（null/空串无名可查，同属缺失，
        // 不登记空名请求）；命中开独立无参线程——桥只登记请求，由宿主 VM 排空。
        "ExecuteFunc" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if !text.is_empty() {
                core.misc_ui_flow.execute_func_requests.push(text);
            }
            Ok(null_slot())
        }
        _ => return None,
    };
    Some(out)
}
