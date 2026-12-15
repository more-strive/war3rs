//! E-0264 增补十二（TIMER-CLAMP-W 消费窗）——`timer_start_e0231` 触发器通道
//! 同体裁定与两级钳承载验收。
//!
//! 裁定链（零桥字节直读＋在库 raw，零 REA job）：TriggerRegisterTimerEvent
//! 真入口 0x6f1f9d60（E-0269 勘正在档；raw job-q 21 体在库）→FUN_6f1dd0c0
//! （AGILE 借出链，E-0245 §33 第四互证同链）借出 `CTimerEventReg` 实例
//! （TD 0x6fb873bc；InstanceGenerator<CTimerEventReg> COL 0x6fa7cecc→TD
//! 0x6fb87e0c，slot0=工厂 0x6f25a990）→FUN_6f25cce0 `add ecx,0x34`（站前窗
//! 在档 e0231-wsimsub-ev-static）→FUN_6f0437e0（容器 vt 槽2 虚调，e0211s
//! 在库伪码）→容器＝CTimerEventReg+0x34 内嵌 **CAgentTimerExtended**（工厂
//! 站 0x6f25aa0d/0x6f25b726 直写 vt 0x6f952aa0）→slot2＝**0x6f0430d0
//! Extended StartCore**（vt 0x6f952aa0 slot2 直读）。与 TimerStart 的
//! `[timer+0x24]` 容器同类同槽＝**两通道同体**。
//!
//! 体语义（0x6f0430d0 站级转录，本窗零桥 capstone）：层装填臂（w≥1）
//! `dur=120.0f`/`due=soft_add(钟,120.0f)`；非层臂（w=0）
//! `dur=max(soft_fmod(timeout,120.0),1e-4f)`（0x6f0431b0/0x6f0431bb/
//! 0x6f0431c5 comiss+cmova 惯式；0x6f043137 共径 soft_fmod 先行＝fmod 回绕
//! 位级可见）；**模数上限钳不在体**（体内零 `[Q+0x48]`/`[0x6fb59398]` 读
//! 站）。验收向量＝增补十一 B 14 向量的 eps 子集（V3/V4/V9）迁移到共享
//! 体；V10「不变」与 V11「NaN 透传」属 plain 体形态不迁移（共享体 fmod
//! 回绕非恒等、NaN 先经 int 转换入臂——见两测内注记）。

use war3::tick_consumers::timer_start_e0231;
use war3::world_runtime::softfloat::{soft_add, soft_fmod};

const EPS_BITS: u32 = 0x38D1_B717; // 1e-4f＝[0x6fb59394]

/// 非层臂 eps 下限钳四向量（V3/V4/V9/V10 同判迁移）＋NaN 透传（V11）。
#[test]
fn trigger_channel_non_tier_eps_clamp_e0264() {
    // V3 同判：dur=0.0 → eps（int(0)/120=0 非层臂；soft_fmod(0,120)=0）。
    let f = timer_start_e0231(0.0, 0.0, false, 1, false, false);
    assert!(f.node.tier.is_none(), "w=0 非层臂");
    assert_eq!(f.node.period.to_bits(), EPS_BITS, "dur=0→eps 下限钳");
    assert_eq!(
        f.node.due_04.to_bits(),
        soft_add(0.0, 1e-4).to_bits(),
        "due=soft_add(钟,eps)"
    );
    // V4 同判：dur=-1.0 → eps（int(-1)/120=0 非层臂；soft_fmod(-1,120)=-1<eps）。
    let f = timer_start_e0231(0.0, -1.0, false, 2, false, false);
    assert!(f.node.tier.is_none(), "w=0 非层臂（idiv 向零截断）");
    assert_eq!(f.node.period.to_bits(), EPS_BITS, "dur=-1→eps 下限钳");
    // V9 同判：dur=5e-5 → eps。
    let f = timer_start_e0231(0.0, 5e-5, false, 3, false, false);
    assert_eq!(f.node.period.to_bits(), EPS_BITS, "dur=5e-5→eps 下限钳");
    // V10 修正注记：「1e-3 不变」属 plain 体向量（dur=*arg2 直读）；共享体
    // 非层臂 dur=soft_fmod(1e-3,120.0)（0x6f043137 共径站→0x6f0431b8 落
    // dur 槽）＝fmod 回绕位级可见（0x3A83126E＝1e-3 低 1ulp，soft_fmod 商
    // 偏差 E-0330 同源）——eps 下限之上仍不被钳。
    let f = timer_start_e0231(0.0, 1e-3, false, 4, false, false);
    let m = soft_fmod(1e-3, 120.0);
    assert!(m >= 1e-4, "1e-3 在 eps 下限之上不被钳");
    assert_eq!(
        f.node.period.to_bits(),
        m.to_bits(),
        "dur=soft_fmod(1e-3,120) 位级（fmod 回绕非恒等）"
    );
    // NaN 分叉注记：plain 体 V11（NaN 透传）不迁移——共享体先经 int 转换
    // （0x6f043110 站先于一切浮点比较）：soft_f32_to_i32(NaN)=i32::MIN
    // （E-0269 转录「域外位形照算不入契约」）→w=(u16)(i32::MIN/120)=0xDEEF
    // →层臂。本钉＝转录模型机械结果；引擎 int(NaN) 真值＝域外沿留（他机
    // 运行期）。
    let f = timer_start_e0231(0.0, f32::NAN, false, 5, false, false);
    assert!(
        f.node.tier.is_some(),
        "NaN 经 int 转换入层臂（转录模型机械结果）"
    );
    assert_eq!(
        f.node.period.to_bits(),
        (120.0f32).to_bits(),
        "NaN→层臂 dur=120.0"
    );
}

/// 模数上限钳缺席钉：timeout=300 走层装填臂（due=钟+120），非 299.999；
/// 两通道同体同读数。
#[test]
fn trigger_channel_no_modulus_clamp_e0264() {
    let f = timer_start_e0231(0.0, 300.0, false, 1, false, false);
    let tier = f.node.tier.expect("300s 层装填臂（模数钳不在体）");
    assert_eq!(tier.base_014, 2, "word[+0x14]=trunc(300)/120=2");
    assert_eq!(
        f.node.due_04.to_bits(),
        soft_add(0.0, 120.0).to_bits(),
        "due=soft_add(钟,120)——非 299.999"
    );
    let g = timer_start_e0231(0.0, 300.0, false, 2, false, true);
    assert_eq!(
        g.node.due_04.to_bits(),
        f.node.due_04.to_bits(),
        "两通道同体：due 位级同读数"
    );
    assert_eq!(
        g.node.period.to_bits(),
        f.node.period.to_bits(),
        "node+8 同读数"
    );
    assert_eq!(g.node.tier, f.node.tier, "tier 同读数");
}

/// 非层臂在域值：dur=max(soft_fmod(timeout,120.0),eps)、due=soft_add(钟,dur)；
/// 两通道同体同读数（85.375 在域＝TimerStart 通道既有向量同输入）。
#[test]
fn trigger_channel_non_tier_shared_body_e0264() {
    let f = timer_start_e0231(5.25, 85.375, false, 1, false, false);
    let m = soft_fmod(85.375, 120.0);
    let dur = if m.is_nan() {
        m
    } else if m < 1e-4 {
        1e-4
    } else {
        m
    };
    assert_eq!(
        f.node.due_04.to_bits(),
        soft_add(5.25, dur).to_bits(),
        "非层臂 due=soft_add(钟,clamp(soft_fmod,eps))"
    );
    assert!(f.node.tier.is_none());
    let g = timer_start_e0231(5.25, 85.375, false, 2, false, true);
    assert_eq!(
        g.node.due_04.to_bits(),
        f.node.due_04.to_bits(),
        "两通道同体：非层臂同读数"
    );
    assert_eq!(g.node.period.to_bits(), f.node.period.to_bits());
}
