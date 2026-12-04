//! JASS 随机数及数学 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};

use super::{real_arg, TickExecCore};

impl TickExecCore {
    pub(super) fn call_math(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // FUN_6f1e43e0（E-0253 增补二·6，真字节逐句）：a==b→a（不步进）；
            // 否则 span＝按有符号大小择一的 32 位回绕差（a>b 取 a−b，否则 b−a）；
            // ECX=[0x6fbc5fb0]、INC ESI、call 0x6f199400、MUL ESI 取高 32
            // （EDX）＋LEA EAX,[EDI+EDX]＝a＋EDX。基址恒为首参 a——倒序实参的
            // 值域＝[a, a+|a−b|]（非「双序含端点 [low,high]」）。
            "GetRandomInt" => {
                let a = args.get(0).map(|s| s.value).unwrap_or(0);
                let b = args.get(1).map(|s| s.value).unwrap_or(0);
                if a == b {
                    return Some(Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: a,
                    }));
                }
                let span = if a > b {
                    a.wrapping_sub(b)
                } else {
                    b.wrapping_sub(a)
                } as u32;
                let rand = self.rng.next() as u32;
                let high = (u64::from(rand) * u64::from(span.wrapping_add(1)) >> 32) as u32;
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: a.wrapping_add(high as i32),
                })
            }
            // FUN_6f1e4420（E-0253 增补二·6，真字节逐句；实参 float*）：
            // ① d=soft_sub(*a,*b)；|d| < [0x6fb59468]（2.0e-7f）→返 *a（退化门，
            //    不步进）——comiss 阈,|d|; jbe 继续；
            // ② span＝*a>*b 取 d，否则 soft_sub(*b,*a)（只选算式，不交换基址）；
            // ③ r=step()；frac=(r&0x7fffff)|0x3f800000∈[1,2)；u=soft_add(frac,
            //    [0x6fbb81d0])——该槽运行期＝−1.0f（CRT 初始化器 0x6f001d80，
            //    文件镜像为零）⇒ u∈[0,1)；t=soft_mul(span,u)；结果＝soft_add(*a,t)，
            //    值域 [*a,*a+span)。全程软浮点（截断式，非 IEEE）。
            "GetRandomReal" => {
                let a = real_arg(args, 0);
                let b = real_arg(args, 1);
                let diff = crate::world_runtime::softfloat::soft_sub(a, b);
                if f32::from_bits(diff.to_bits() & 0x7fff_ffff) < 2.0e-7 {
                    return Some(Ok(Slot {
                        kind: slot_kind::REAL,
                        value: a.to_bits() as i32,
                    }));
                }
                let span = if a > b {
                    diff
                } else {
                    crate::world_runtime::softfloat::soft_sub(b, a)
                };
                let rand = self.rng.next() as u32;
                let frac = f32::from_bits((rand & 0x7f_ffff) | 0x3f80_0000);
                let unit = crate::world_runtime::softfloat::soft_add(frac, -1.0);
                let out = crate::world_runtime::softfloat::soft_add(
                    a,
                    crate::world_runtime::softfloat::soft_mul(span, unit),
                );
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: out.to_bits() as i32,
                })
            }
            // FUN_6f1f80a0（E-0253 §7+E-0269 §6）：|x| 门
            // DAT_6fb59398（0x3a83126f≈1.0e-3——e0253「6.4e-5」标注与位值不符勘正候选）∧x≥0.0f→FUN_6f054290
            // （soft_sqrt——softfloat 转录在库）；否则 0.0f。
            "SquareRoot" => {
                let x = real_arg(args, 0);
                let abs_bits = x.to_bits() & 0x7fff_ffff;
                let v = if abs_bits >= 0x3a83_126f && x >= 0.0 {
                    crate::world_runtime::softfloat::soft_sqrt(x)
                } else {
                    0.0
                };
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            // ——E-0269 增补段消费：数学双 native+玩家/单位类型面——
            // Sin 0x6f1f8070/Cos 0x6f1dbb40：纯尾跳至核 6f054090/6f0535a0
            //（jass_math 位级转录——表+定标+子核证据闭合）。
            "Sin" => {
                let v = crate::script_runtime::jass_math::soft_sin(real_arg(args, 0));
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            "Cos" => {
                let v = crate::script_runtime::jass_math::soft_cos(real_arg(args, 0));
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            // Atan2 native 0x6f1da850 全链（E-0253 §7+E-0269 增补段补证
            // job b7f2：零门或门→中间层 0x6f053340→比值核；DAT_6fbb81d8
            // 运行期 1.0f=八点数值机械证明——jass_math soft_atan2 转录）。
            "Atan2" => {
                let v = crate::script_runtime::jass_math::soft_atan2(
                    real_arg(args, 0),
                    real_arg(args, 1),
                );
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            _ => return None,
        })
    }
}
