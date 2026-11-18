//! LMLoad（LocalMultiplayerLoad，屏 10）槽3 八 case 域（E-0273 事实⑥ D1 +
//! E-0271 装载路；raw `out-20261118070827-e270d-cscreens-pu0q.json`
//! FUN_6f2d22f0 伪码逐行同址转录）。
use super::*;

/// CLocalMultiplayerLoad 槽3（事件分发器）体 VA（E-0102[10]/E-0273⑥）。
pub const DISPATCH_LM_LOAD: u32 = 0x6f2d_22f0;

/// case1 handler 体 VA（FUN_6f2e4410(8)：**延迟切屏回 LMJoin=返回路径**——
/// 写体=FUN_6f2e4xx0 家族形；消费点=case7 `SetScreen([esi+0x178])`。**体未
/// 投**（调用形 raw 在案：`FUN_6f2e4410(8); return 1`）——写域=消费点
/// CALLERS 行机械闭合注记）。
pub const LM_LOAD_CANCEL_HANDLER: u32 = 0x6f2e_4410;
/// 延迟切屏字段（case7 消费点读：E-0063 CALLERS host 0x6f2d22f0 行 call_va
/// 0x6f2d23a1 `ObjectField{esi, 0x178}`）。
pub const LM_LOAD_DELAYED_FIELD: u32 = 0x178;
/// case1 延迟切屏目标（实参 8=屏枚举 LocalMultiplayerJoin；槽21 N 表同值
/// ——`overrides::CANCEL_TARGETS` (10,8) 行在库互证）。
pub const LM_LOAD_CANCEL_TARGET: u8 = 8;
/// case7 退场 case 号（离场旗 `|=1`+`FUN_6f2e6520()`——分发体内联）。
pub const LM_LOAD_EXIT_CASE: u32 = 0x07;

/// CLocalMultiplayerLoad 槽3 八 case 全表（0..=7；E-0273⑥ D1 逐行，raw 伪码
/// 同址）。注册对（E-0102[10]）：OKButton→0 / CancelButton→1 ⊆ 本集。
pub const LM_LOAD_CASES: [CaseEntry; 8] = [
    fdf(0x00, "OKButton", 0x6f2c_d2e0, Confidence::Definite,
        "OK：FUN_6f2cd2e0（体未投）"),
    fdf(0x01, "CancelButton", LM_LOAD_CANCEL_HANDLER, Confidence::Definite,
        "延迟切屏回 LMJoin：FUN_6f2e4410(8)（返回路径；消费=case7 SetScreen([esi+0x178])）"),
    nonfdf(0x02, 0x6f2d_bf20, Confidence::Definite,
        "FUN_6f2dbf20（体未投）"),
    nonfdf(0x03, 0x6f2d_4120, Confidence::Definite,
        "event 透传（FUN_6f2d4120(param_1)——分发体实参直传）"),
    nonfdf(0x04, 0, Confidence::Definite,
        "inline：离场旗 _DAT_6fb662e8|=1+FUN_6f09c700+FUN_6f09cca0(1,0,0)"),
    nonfdf(0x05, 0x6f2a_f140, Confidence::Definite,
        "FUN_6f2af140（体未投）"),
    nonfdf(0x06, 0, Confidence::Definite,
        "inline：vt+0xd4 显示+FUN_6f02a2f0(0) 媒体浮点+FUN_6f3222b0(…,4) 音频 tag4"),
    nonfdf(0x07, FN_SETSCREEN, Confidence::Definite,
        "inline：离场旗 _DAT_6fb662e8|=1+FUN_6f2e6520()=SetScreen([esi+0x178])（E-0063 CALLERS 0x6f2d23a1 行）"),
];

/// 按 case 号查 LMLoad 表项。
pub fn lm_load_case(code: u32) -> Option<CaseEntry> {
    LM_LOAD_CASES.iter().copied().find(|c| c.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 八 case 全表与 E-0273⑥ D1/raw 伪码逐行同址（0x6f2cd2e0/0x6f2e4410/
    /// 0x6f2dbf20/0x6f2d4120/inline/0x6f2af140/inline/SetScreen）。
    #[test]
    fn lm_load_cases_anchor_e0273() {
        let expect = [
            (0x00u32, 0x6f2c_d2e0u32),
            (0x01, LM_LOAD_CANCEL_HANDLER),
            (0x02, 0x6f2d_bf20),
            (0x03, 0x6f2d_4120),
            (0x04, 0),
            (0x05, 0x6f2a_f140),
            (0x06, 0),
            (0x07, FN_SETSCREEN),
        ];
        assert_eq!(LM_LOAD_CASES.len(), 8);
        for (row, (code, va)) in LM_LOAD_CASES.iter().zip(expect) {
            assert_eq!(row.code, code, "case 号同址");
            assert_eq!(row.handler_va, va, "handler VA 同址（e0273 D1）");
        }
        // 注册对 ⊆ case 集（E-0102 探针口径）：OKButton 0 / CancelButton 1。
        assert!(lm_load_case(0).is_some() && lm_load_case(1).is_some());
        // 分发体/字段/目标锚。
        assert_eq!(DISPATCH_LM_LOAD, 0x6f2d_22f0);
        assert_eq!(LM_LOAD_DELAYED_FIELD, 0x178);
        assert_eq!(LM_LOAD_CANCEL_TARGET, 8);
        assert_eq!(LM_LOAD_EXIT_CASE, 0x07);
    }
}
