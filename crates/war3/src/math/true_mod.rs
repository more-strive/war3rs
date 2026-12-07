//! 真取模体 `FUN_6f77be00` 逐式转录（E-0332 落码契约 5／8）。
//!
//! 2026-12-07 架构刀 R3：自 `render/anima_seqclock.rs` 迁入（原处保留 `pub use`）。
//! 迁入原因＝`world_runtime/unit_anim/clock.rs` 需要它，而反向引用 `render` 会使
//! sim 层在 `--no-default-features` 下无法编译，并在架构上形成双向依赖。

/// 真模 FUN_6f77be00 逐式（ECX=t、EDX=len）：len=0 返 0；t≥0 ⇒ `t%len`；
/// 否则 `len−(−t)%len`。字面转录——`t` 为 len 的负整数倍时返 `len`（非 0），
/// 下一次推进经回绕核再折回区间内。
pub fn true_mod(t: i64, len: i64) -> i64 {
    if len == 0 {
        return 0;
    }
    if t >= 0 {
        t % len
    } else {
        len - (-t) % len
    }
}
