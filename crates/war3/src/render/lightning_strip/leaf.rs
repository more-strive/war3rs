//! 闪电条带·E13w 叶体 4+1 数值向量面接线表（SPLAT-STRIP-EV5 §7；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13w 叶体 4+1 数值向量面（SPLAT-STRIP-EV5 §7；调用点操作数接线表，不接线＝
//    EV3 §G 原口径「运行期数值＝消费窗按需」维持） ──

/// `push 0x6fbf174c`（m=&slot3）站恰 4（EV5 §7.1 字节 `684c17bf6f` 条带体内普查＝
/// 4 调 4 推 1:1 对合，callee ret 4 消费；slot3＝[`SLOT3_ADDR`]）。
pub const LEAF_M_PUSH_STATIONS: [u32; 4] = [0x6f87_abdd, 0x6f87_ac9b, 0x6f87_af3f, 0x6f87_af49];
/// [`matrix_point_xform`]（FUN_6f1aa530）调用站恰 4（EV5 §7.2 call 钉 e8×4）＝
/// [`LEAF_M_PUSH_STATIONS`] 1:1 对合。
pub const LEAF_XFORM_CALL_STATIONS: [u32; 4] = [0x6f87_ac67, 0x6f87_acad, 0x6f87_af44, 0x6f87_af8f];
/// 生成点域装载站 `0x6f87ac64`（`8b5754` mov edx,[edi+0x54]＝v=rec+0x54 生成点，
/// 站 ac67 前序）。
pub const ST_LEAF_GENPT_LOAD: u32 = 0x6f87_ac64;
/// [`translate_column_accum`]（FUN_6f1ab2d0）调用站 `0x6f87b041`（`e88a0293ff`；
/// EV4 §B v 载体勘正精化对合＝纹理平移列累加）。
pub const ST_LEAF_TRANSLATE_CALL: u32 = 0x6f87_b041;
/// 平移列 M 装载站 `0x6f87afef`（`b9ac17bf6f` mov ecx,0x6fbf17ac＝&slot5＝
/// [`SLOT5_ADDR`]；v=edx=&[esp+0x3c]＝start 出参缓冲载体）。
pub const ST_LEAF_TRANSLATE_M_SLOT5: u32 = 0x6f87_afef;

/// 叶体调用点接线行（EV5 §7.2：m=slot3 恒；v 源/出参目的地逐站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeafCallWiring {
    /// call 站。
    pub station: u32,
    /// v 实参源（edx 载体）。
    pub v_source: &'static str,
    /// 出参/写回目的地（ecx 载体/ret 消费面）。
    pub out_dest: &'static str,
}

/// 四站接线表（EV5 §7.2＝EV3 §G 命名面之上补出参/写回目的地；站序＝条带体出现序）。
pub const LEAF_CALL_WIRING: [LeafCallWiring; 4] = [
    LeafCallWiring {
        station: 0x6f87_ac67,
        v_source: "edx=[edi+0x54]（rec+0x54 生成点）",
        out_dest: "ret 12B→movq+mov 写 [esp+0x3c..0x44]＝start 端点出参缓冲（OUT_BUF 0x3c/0x44 对合）",
    },
    LeafCallWiring {
        station: 0x6f87_acad,
        v_source: "edx=[edi+0x54]+i×12（折线点，ac9b 前 sal/shr 索引）",
        out_dest: "ecx=&[esp+0x34]→与 [esp+0x3c] start 差分＝段向量（acb2..accb 面）",
    },
    LeafCallWiring {
        station: 0x6f87_af44,
        v_source: "edx=[edi+0x54]",
        out_dest: "ecx=&[esp+0x54]→ret 双写 [esi+0xc..0x14]（esi=[edi+0x60]＝rec+0x60 域，af52/af5a）＋[rec+0x60..0x6b]（af60/af6b）",
    },
    LeafCallWiring {
        station: 0x6f87_af8f,
        v_source: "edx=[eax+0x54]+i×12（折线点，af85/af88）",
        out_dest: "ecx=&[esp+0x58]→折线点列回写 [esi+edi*4-0xc..-4]（af9c/afa5）",
    },
];
