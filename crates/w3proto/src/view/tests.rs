//! 拒绝原因码的端到端：线格式往返 → 视图计数与最近原因；未知码必须拒收。

use crate::{ClientView, RejectCode, ServerMsg};

#[test]
fn reject_codes_roundtrip_and_update_view() {
    let codes = [
        RejectCode::NotYourUnit,
        RejectCode::StaleSeq,
        RejectCode::Budget,
        RejectCode::OutOfBounds,
        RejectCode::UnitDead,
        RejectCode::NoSuchUnit,
        RejectCode::NotInMatch,
    ];
    let mut view = ClientView::new();
    for (i, code) in codes.iter().enumerate() {
        let m = ServerMsg::Rejected { code: *code };
        // 线格式往返：客户端与服务端必须对同一张原因码表
        assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
        view.apply(&m);
        assert_eq!(view.last_reject, Some(*code));
        assert_eq!(view.rejected as usize, i + 1, "计数应当累加");
    }
    // 未知原因码要被当成坏负载，而不是映射成某个"差不多"的枚举
    assert!(ServerMsg::decode(&[5, 200]).is_err());
}
