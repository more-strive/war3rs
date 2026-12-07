//! E-0313 增补（FXENV-EV3）落码契约 **E11（勘后）** 验收套件
//! （2026-12-07 E11-W 光照读数接线纯消费写码窗；同日 FXENV-EV4 消费窗增补面——
//! 门位勘误定谳/槽刷新分派/注册武装/`MiscData` 两键装配；零 REA job、零 War3.exe
//! 启动/attach）。
//!
//! 权威面：`docs/evidence/e0313.md`「增补（FXENV-EV2）」F 节＋「增补（FXENV-EV3）」
//! C 节（勘误定谳＝EV2 F 节与 G 表 E11 行两操作数互换：`out=([light+0x398]×T)÷
//! [light+0x39c]`）＋F 节契约表 E11 行＋「增补（FXENV-EV4）」A–D 节（门位勘误
//! `test al,4`/`test al,2` @0x6f18e70d/0x6f18e712；注册原语 `FUN_6f18ecd0`
//! `or byte [edx+0xd],4` @0x6f18ece8；装配 `[+0x398]=config("Misc","ScaledAnimTime")
//! ＝60.0`、`[+0x39c]=config("Misc","DayHours")＝24.0` 缺键出参默认 0；vt+4/vt+8
//! 十体三段契约）；验收向量：`evidence/summaries/e0313c-fxenv-ev3-emu.txt` L 节
//! （A1–A3/B/C）＋`evidence/summaries/e0313d-fxenv-ev4-static.txt` §2–§7 字节钉。
//! 模型＝探针真字节读数＋EV4 raw 伪码（out-20261207062116-e0313f-lightdom5：
//! 0x6f187420/460/560＝4B 预置提交体、0x6f187610/650/6e0/720＝回调+清门无提交体
//! ——与 E-0336 事实①双源互证，**vt+8 臂无提交**＝EV4 D「十体三段」勘误候选，
//! 产品按两臂行为落码并登记）；摘要钉值字面量逐条机械引用；消费窗零 REA job、
//! 零新 E-ID。既有 0x10/0x04 门位断言段＝证据洞被 EV4 D 闭合的合法更新（消费注记
//! 三 E12 先例）。

#![allow(dead_code)]

mod common;

use war3::objdb::EffectChain;
use war3::world_runtime::fx_env::daynight::{
    DayNightState, LightColormapObject, LightDomainConfig, LightSlotCallback, LightSlotHost,
    LightSlotRecord, LIGHT_BLEND_DIV_OFF, LIGHT_BLEND_MUL_OFF, LIGHT_COLORMAP_OBJ_OFF,
    LIGHT_CONFIG_KEY_DAY_HOURS, LIGHT_CONFIG_KEY_SCALED_ANIM_TIME, LIGHT_CONFIG_SECTION,
    LIGHT_SLOT_HOST_OFF, LIGHT_SLOT_INDEX, LIGHT_SLOT_INDEX_SNAPSHOT_SRC, LIGHT_SLOT_SNAPSHOT_OFF,
    LIGHT_SLOT_TABLE_OFF, LIGHT_SNAPSHOT_OFF, SLOT_GATE_REFRESH, SLOT_GATE_VT8,
};
use war3::world_runtime::fx_env::FxEnvState;
use war3::world_runtime::softfloat::{soft_div, soft_mul};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// emu 摘要 L 节五条 PASS 行复读（向量字面量机械引用前置门）。
fn assert_summary_lines(emu: &str) {
    assert!(
        emu.contains("L.A1 a=+0x398=2 b=+0x39c=3 T=0.5 → 0x3eaaaaab"),
        "L.A1 摘要行在档"
    );
    assert!(
        emu.contains("L.A2 a=7 b=3 T=0.5 → 0x3f955555"),
        "L.A2 摘要行在档"
    );
    assert!(
        emu.contains("L.A3-t0 T=0 → 0x00000000"),
        "L.A3-t0 摘要行在档"
    );
    assert!(
        emu.contains("L.B 槽 edx=8 [srec+0x1c] 12B 快照透传（真字节三体直跑）"),
        "L.B 摘要行在档"
    );
    assert!(emu.contains("L.C [+0x18c] 12B 直拷"), "L.C 摘要行在档");
}

/// EV4 静态摘要关键字节钉行复读（门位/装配/真档）。
fn assert_ev4_static_lines(st: &str) {
    assert!(
        st.contains(
            "[OK] 0x6f18e70d = a804  # test al,4（刷新门＝bit2/0x04——E11 产品常量 0x10 勘误）"
        ),
        "EV4 门位钉（test al,4）在档"
    );
    assert!(
        st.contains(
            "[OK] 0x6f18e712 = a802  # test al,2（臂选择＝bit1/0x02——E11 产品常量 0x04 勘误）"
        ),
        "EV4 臂选钉（test al,2）在档"
    );
    assert!(
        st.contains(
            "[OK] 0x6f18ece8 = 804a0d04  # FUN_6f18ecd0: or byte [edx+0xd],4 (arm refresh gate)"
        ),
        "EV4 注册武装钉（or 0x04）在档"
    );
    assert!(
        st.contains("[Misc] ScaledAnimTime = 60  # →[CGameUI+0x398]"),
        "EV4 真档 ScaledAnimTime=60 在档"
    );
    assert!(
        st.contains("[Misc] DayHours = 24  # →[CGameUI+0x39c]"),
        "EV4 真档 DayHours=24 在档"
    );
    assert!(
        st.contains("[OK] 0x6f343156 = ba07000000  # FUN_6f343150: mov edx,7"),
        "EV4 槽 7 薄壳钉（mov edx,7）在档"
    );
}

fn emu_summary() -> String {
    String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313c-fxenv-ev3-emu.txt",
    ))
    .into_owned()
}

fn ev4_static_summary() -> String {
    String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313d-fxenv-ev4-static.txt",
    ))
    .into_owned()
}

/// 状态构造：比例槽 `a=[light+0x398]`、`b=[light+0x39c]`、`T=time_of_day`（格 2 入口）。
fn light_state(a: f32, b: f32, t: f32) -> DayNightState {
    let mut s = DayNightState::new();
    s.light.blend_mul_398 = a;
    s.light.blend_div_39c = b;
    s.time_of_day = t;
    s
}

/// ulp 位距（L 节「|Δ|≤4 ulp＝软除 LUT 谱 §S」口径）。
fn ulp_diff(a: f32, b: f32) -> u32 {
    a.to_bits().abs_diff(b.to_bits())
}

/// EV4 装配真档读数（E-0130 覆盖序生效链＝`EffectChain`；MiscData 真档 sha256
/// `430bbacf…` 已由 `battle_fx_env_e0313` f0 锁）。
fn real_miscdata_text() -> String {
    let corpus = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let mut chain = EffectChain::open(&corpus).expect("open MPQ chain");
    let misc = chain
        .read_effective(b"Units\\MiscData.txt")
        .expect("MiscData 生效档");
    String::from_utf8_lossy(&misc.bytes).into_owned()
}

// ═══════════════ E11 A：FUN_6f36ea90 比例读数（emu L.A1–A3）═══════════════

/// L.A1/L.A2/L.A3 位型＋勘误操作数序方向钉（EV3 C 节：字节流 soft_mul(edx=&[+0x398],
/// 栈=&T)→soft_div(edx=&乘积, 栈=&[+0x39c])；站 0x6f36ead5/0x6f36eadf）。
#[test]
fn e11_a_ratio_operands_and_vectors() {
    let emu = emu_summary();
    assert_summary_lines(&emu);

    // L.A1 a=2 b=3 T=0.5 → 0x3eaaaaab（|Δ|≤4 ulp vs IEEE 1/3＝软除 LUT 谱 §S）
    let v = light_state(2.0, 3.0, 0.5).read_light_day_blend();
    assert_eq!(
        v.to_bits(),
        0x3EAA_AAAB,
        "L.A1（引擎真字节 0x3eaaaaab；FUN_6f36ea90 勘后读式）"
    );
    let ieee = 2.0f32 * 0.5f32 / 3.0f32;
    assert!(
        ulp_diff(v, ieee) <= 4,
        "L.A1 |Δ|≤4 ulp（got bits {:#010x} vs IEEE {ieee}）",
        v.to_bits()
    );

    // L.A2 a=7 b=3 T=0.5 → 0x3f955555
    let v = light_state(7.0, 3.0, 0.5).read_light_day_blend();
    assert_eq!(v.to_bits(), 0x3F95_5555, "L.A2（引擎真字节 0x3f955555）");
    let ieee = 7.0f32 * 0.5f32 / 3.0f32;
    assert!(
        ulp_diff(v, ieee) <= 4,
        "L.A2 |Δ|≤4 ulp（got bits {:#010x} vs IEEE {ieee}）",
        v.to_bits()
    );

    // L.A3-t0 T=0 → 0x00000000
    let v = light_state(2.0, 3.0, 0.0).read_light_day_blend();
    assert_eq!(v.to_bits(), 0x0000_0000, "L.A3-t0（引擎真字节 0x00000000）");

    // 勘误方向钉：EV2 F 节误读形 (T×[+0x39c])÷[+0x398] 必须给出不同位型
    let wrong = soft_div(soft_mul(0.5, 3.0), 2.0); // (T×b)÷a＝误读形
    assert_eq!(wrong.to_bits(), 0x3F40_0000, "误读形 (0.5×3)÷2＝0.75");
    assert_ne!(
        wrong.to_bits(),
        0x3EAA_AAAB,
        "勘后序 ([+0x398]×T)÷[+0x39c]；两形可区分＝方向锁"
    );

    // 偏移钉（探针 light 0x3A8 缓冲 +0x398/+0x39c 装填）
    assert_eq!(LIGHT_BLEND_MUL_OFF, 0x398);
    assert_eq!(LIGHT_BLEND_DIV_OFF, 0x39c);
}

// ═══════════════ E11 B：FUN_6f362650 槽查询链（emu L.B）═══════════════

/// L.B 合成槽表装配（探针：obj=[light+0x19c]、[obj+0x34]=inner、[inner+0x10]=表、
/// 表[edx]=记录、[rec+0x0d] 门、[rec+0x1c] 12B 快照；EV4 D：槽 7/8 族＝4B 型刷新）。
fn colormap_with_slot(gate: u8, snapshot: [f32; 3]) -> LightColormapObject {
    let mut table: Vec<Option<LightSlotRecord>> = vec![None; LIGHT_SLOT_INDEX + 2];
    table[LIGHT_SLOT_INDEX] = Some(LightSlotRecord {
        gate,
        snapshot,
        ..LightSlotRecord::default()
    });
    LightColormapObject {
        slot_host: Some(LightSlotHost { slot_table: table }),
    }
}

/// L.B：槽 edx=8 的 `[rec+0x1c]` 12B 快照透传（合成槽表 {1.5,−2.25,3.75}）＋
/// 槽选址＝表[8]（邻槽 canary 不串位；push 的 3 不参与选址）＋EV4 槽 7 薄壳钉。
#[test]
fn e11_b_slot_chain_12b_passthrough() {
    let emu = emu_summary();
    assert_summary_lines(&emu);
    assert_ev4_static_lines(&ev4_static_summary());

    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(0, [1.5, -2.25, 3.75]));
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got[0].to_bits(), 1.5f32.to_bits(), "L.B 字 1（引擎 1.5）");
    assert_eq!(
        got[1].to_bits(),
        (-2.25f32).to_bits(),
        "L.B 字 2（引擎 −2.25）"
    );
    assert_eq!(got[2].to_bits(), 3.75f32.to_bits(), "L.B 字 3（引擎 3.75）");
    assert_eq!(s.light.slot_refresh_dispatches, 0, "门清＝无刷新分派");
    assert_eq!(s.light.last_slot_refresh_arm, None);
    assert!(s.light.slot_refresh_log.is_empty(), "分派轨迹空");

    // 槽选址＝表[8]：邻槽 canary 不得串位
    let mut s = DayNightState::new();
    let mut table: Vec<Option<LightSlotRecord>> = vec![None; LIGHT_SLOT_INDEX + 3];
    table[LIGHT_SLOT_INDEX - 1] = Some(LightSlotRecord {
        gate: 0,
        snapshot: [7.0, 7.0, 7.0],
        ..LightSlotRecord::default()
    });
    table[LIGHT_SLOT_INDEX] = Some(LightSlotRecord {
        gate: 0,
        snapshot: [1.5, -2.25, 3.75],
        ..LightSlotRecord::default()
    });
    table[LIGHT_SLOT_INDEX + 1] = Some(LightSlotRecord {
        gate: 0,
        snapshot: [8.0, 8.0, 8.0],
        ..LightSlotRecord::default()
    });
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost { slot_table: table }),
    });
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got, [1.5, -2.25, 3.75], "仅表[8] 出参；邻槽 canary 不串位");

    // 链偏移钉（探针合成槽表各级偏移）＋EV4 槽号分工
    assert_eq!(LIGHT_COLORMAP_OBJ_OFF, 0x19c);
    assert_eq!(LIGHT_SLOT_HOST_OFF, 0x34);
    assert_eq!(LIGHT_SLOT_TABLE_OFF, 0x10);
    assert_eq!(LIGHT_SLOT_INDEX, 8, "FUN_6f3431c0 mov edx,8 @0x6f3431c6");
    assert_eq!(
        LIGHT_SLOT_INDEX_SNAPSHOT_SRC, 7,
        "FUN_6f343150 mov edx,7 @0x6f343156（帧宿主读站②③⑦）"
    );
    assert_eq!(LIGHT_SLOT_SNAPSHOT_OFF, 0x1c);
}

/// EV4 D 门位勘误定谳＋两臂刷新分派全式（门＝bit2/`0x04`、臂＝bit1/`0x02`；
/// vt+4 臂＝tmp 预置→cbfn→提交→只清门；vt+8 臂＝回调→只清门**无提交**——raw
/// 伪码 0x6f187610/650/6e0/720＋E-0336 事实①双源；`0x10` 非刷新位＝无分派保留；
/// 空回调＝仅清门；非刷新位保留）。
#[test]
fn e11_b_refresh_dispatch_two_arms_ev4() {
    let st = ev4_static_summary();
    assert_ev4_static_lines(&st);
    // 常量位型勘误钉
    assert_eq!(SLOT_GATE_REFRESH, 0x04, "刷新门＝bit2（旧 0x10 作废）");
    assert_eq!(SLOT_GATE_VT8, 0x02, "臂选＝bit1（旧 0x04 作废）");

    // ① `0x10` 单独置位＝非刷新位：无分派、快照透传、位保留
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(0x10, [1.5, -2.25, 3.75]));
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got, [1.5, -2.25, 3.75], "0x10 置＝无刷新直读");
    assert_eq!(s.light.slot_refresh_dispatches, 0, "0x10 无分派");
    assert_eq!(s.light.last_slot_refresh_arm, None);
    assert_eq!(
        s.light
            .colormap_obj_19c
            .as_ref()
            .unwrap()
            .slot_host
            .as_ref()
            .unwrap()
            .slot_table[LIGHT_SLOT_INDEX]
            .as_ref()
            .unwrap()
            .gate,
        0x10,
        "0x10 位保留（门清只动 bit2）"
    );

    // ② `0x04` 臂（vt+4）＋空回调＝仅清门（EV4 D「cbfn 为空→跳过仅清门」）
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(SLOT_GATE_REFRESH, [1.5, -2.25, 3.75]));
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got, [1.5, -2.25, 3.75], "空回调＝快照不动");
    assert_eq!(s.light.slot_refresh_dispatches, 1, "门开＝分派 1 次");
    assert_eq!(s.light.last_slot_refresh_arm, Some(4), "bit1 清＝vt+4");
    assert_eq!(s.light.slot_refresh_log, vec![LIGHT_SLOT_INDEX]);
    assert_eq!(
        s.light
            .colormap_obj_19c
            .as_ref()
            .unwrap()
            .slot_host
            .as_ref()
            .unwrap()
            .slot_table[LIGHT_SLOT_INDEX]
            .as_ref()
            .unwrap()
            .gate,
        0x00,
        "只清刷新门"
    );

    // ③ `0x06` 臂（vt+8）＋空回调＝分派＋只清门（非刷新位 bit1 保留）
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(0x06, [1.0, 2.0, 3.0]));
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got, [1.0, 2.0, 3.0], "空回调无提交");
    assert_eq!(s.light.slot_refresh_dispatches, 1);
    assert_eq!(s.light.last_slot_refresh_arm, Some(8), "bit1 置＝vt+8");
    assert_eq!(
        s.light
            .colormap_obj_19c
            .as_ref()
            .unwrap()
            .slot_host
            .as_ref()
            .unwrap()
            .slot_table[LIGHT_SLOT_INDEX]
            .as_ref()
            .unwrap()
            .gate,
        0x02,
        "只清 0x04，臂位 0x02 保留"
    );

    // ④ vt+4 臂＋cb A 绑定（宿主槽 7＝4B 型；绑定经注册原语建立＝计数自洽）：
    //   tmp 预置＝现快照 → cb A 写 tmp[0]＝blend → 4B 提交 → 读出＝提交后快照；
    //   字 1/2 走预置回写（4B 提交不动＝原值）。位型＝emu L.A1 真字节 0x3eaaaaab。
    let mut s = light_state(2.0, 3.0, 0.5);
    let mut table: Vec<Option<LightSlotRecord>> = vec![None; LIGHT_SLOT_INDEX_SNAPSHOT_SRC + 1];
    table[LIGHT_SLOT_INDEX_SNAPSHOT_SRC] = Some(LightSlotRecord {
        gate: SLOT_GATE_REFRESH, // bit1 清＝vt+4 臂
        snapshot: [40.0, -3.0, 9.5],
        ..LightSlotRecord::default()
    });
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost { slot_table: table }),
    });
    s.register_host_slot_callback(
        LIGHT_SLOT_INDEX_SNAPSHOT_SRC,
        LightSlotCallback::DayBlend,
        0.0,
    )
    .expect("宿主槽 7 在表");
    let got = s
        .read_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC)
        .expect("槽 7 在表");
    assert_eq!(
        got[0].to_bits(),
        0x3EAA_AAAB,
        "刷新提交后首读见新快照（cb A=emu L.A1 位型）"
    );
    assert_eq!(got[1].to_bits(), (-3.0f32).to_bits(), "4B 提交＝字 2 原值");
    assert_eq!(got[2].to_bits(), 9.5f32.to_bits(), "4B 提交＝字 3 原值");
    assert_eq!(
        s.light
            .colormap_obj_19c
            .as_ref()
            .unwrap()
            .slot_host
            .as_ref()
            .unwrap()
            .slot_table[LIGHT_SLOT_INDEX_SNAPSHOT_SRC]
            .as_ref()
            .unwrap()
            .snapshot[0]
            .to_bits(),
        0x3EAA_AAAB,
        "提交落记录快照"
    );

    // ⑤ 重复读取不再回调（一次性门）：第二读无分派、读数＝提交后快照
    let got2 = s
        .read_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC)
        .expect("槽 7 在表");
    assert_eq!(got2, got, "第二读＝当前快照");
    assert_eq!(s.light.slot_refresh_dispatches, 1, "不重复分派");
    assert_eq!(
        s.light.slot_refresh_log,
        vec![LIGHT_SLOT_INDEX_SNAPSHOT_SRC],
        "分派轨迹只 1 条"
    );

    // ⑥ 重注册重新武装（FUN_6f18ecd0 `or byte [rec+0xd],4`＝登记即武装）：
    //   再注册→第三读再分派（cb 再跑、门再清）。
    s.register_host_slot_callback(
        LIGHT_SLOT_INDEX_SNAPSHOT_SRC,
        LightSlotCallback::DayBlend,
        0.0,
    )
    .expect("宿主槽 7 在表");
    let rec = s
        .light
        .colormap_obj_19c
        .as_ref()
        .unwrap()
        .slot_host
        .as_ref()
        .unwrap()
        .slot_table[LIGHT_SLOT_INDEX_SNAPSHOT_SRC]
        .as_ref()
        .unwrap();
    assert_eq!(rec.gate & SLOT_GATE_REFRESH, SLOT_GATE_REFRESH, "再武装");
    assert_eq!(rec.register_count, 2, "注册计数 2（含重注册）");
    let _ = s.read_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC);
    assert_eq!(s.light.slot_refresh_dispatches, 2, "重注册＝再分派");

    // ⑦ vt+8 臂（0x06）＋cb A 绑定＝分派回调但**无提交**（raw 伪码四体＋E-0336
    //   事实①；勘误候选 vs EV4 D「十体三段」——产品按两臂行为落码，登记）。
    let mut s = light_state(2.0, 3.0, 0.5);
    s.light.colormap_obj_19c = Some(colormap_with_slot(
        SLOT_GATE_REFRESH | SLOT_GATE_VT8,
        [40.0, -3.0, 9.5],
    ));
    s.register_host_slot_callback(LIGHT_SLOT_INDEX, LightSlotCallback::DayBlend, 0.0)
        .expect("宿主槽 8 在表");
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(
        got,
        [40.0, -3.0, 9.5],
        "vt+8 臂＝回调跑但快照无提交（分派审计见下）"
    );
    assert_eq!(s.light.slot_refresh_dispatches, 1);
    assert_eq!(s.light.last_slot_refresh_arm, Some(8));
    assert_eq!(got[0].to_bits(), 40.0f32.to_bits(), "无提交位型锁定");
}

/// 产品显式安全边：obj/host 缺、表越界、槽空 → `None`（引擎 null 路径未取证＝登记，
/// 不猜崩溃面；沿 U-5 显式安全口径）。
#[test]
fn e11_b_missing_chain_edges_return_none() {
    // [light+0x19c] 未装
    let mut s = DayNightState::new();
    assert_eq!(s.read_light_colormap_slot(), None, "obj 缺＝None");
    // [obj+0x34] 未装
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject { slot_host: None });
    assert_eq!(s.read_light_colormap_slot(), None, "host 缺＝None");
    // 表长度 < 9 ＝ 槽 8 越界
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost {
            slot_table: vec![None; LIGHT_SLOT_INDEX],
        }),
    });
    assert_eq!(s.read_light_colormap_slot(), None, "表越界＝None");
    // 表[8] 空项
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost {
            slot_table: vec![None; LIGHT_SLOT_INDEX + 1],
        }),
    });
    assert_eq!(s.read_light_colormap_slot(), None, "槽 8 空项＝None");
    // 缺槽（表[7] 空项）＝None
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost {
            slot_table: vec![None; LIGHT_SLOT_INDEX_SNAPSHOT_SRC + 1],
        }),
    });
    assert_eq!(
        s.read_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC),
        None,
        "槽 7 空项＝None"
    );
}

// ═══════════════ E11 C：FUN_6f36ea70 快照直拷（emu L.C）═══════════════

#[test]
fn e11_c_snapshot_direct_copy() {
    let emu = emu_summary();
    assert_summary_lines(&emu);

    let mut s = DayNightState::new();
    s.light.snapshot_18c = [9.0, 8.0, 7.0];
    let got = s.read_light_snapshot();
    assert_eq!(got[0].to_bits(), 9.0f32.to_bits(), "L.C 字 1（引擎 9.0）");
    assert_eq!(got[1].to_bits(), 8.0f32.to_bits(), "L.C 字 2（引擎 8.0）");
    assert_eq!(got[2].to_bits(), 7.0f32.to_bits(), "L.C 字 3（引擎 7.0）");
    assert_eq!(LIGHT_SNAPSHOT_OFF, 0x18c);
}

/// 入口联动：三读数可经 `FxEnvState.daynight` 到达（渲染提交边界消费入口形状）＋
/// 零态行为钉＝`soft_div(0,0)` 位相等臂（引擎同字节路径 0/0→1.0 位钉）。
#[test]
fn e11_fx_env_entry_zero_state_behavior() {
    let mut fx = FxEnvState::default();
    assert_eq!(
        fx.daynight.read_light_day_blend().to_bits(),
        0x3F80_0000,
        "零态（T=0、[+0x398]=0）读数走 soft_div 位相等臂→1.0（引擎同路径位钉）"
    );
    assert_eq!(
        fx.daynight.read_light_colormap_slot(),
        None,
        "零态色表未装＝None"
    );
    assert_eq!(fx.daynight.read_light_snapshot(), [0.0; 3], "零态快照");
}

// ═══════════════ EV4 C：注册面与再武装（模型自身槽 0/1＝FUN_6f18ecd0）═══════════════

/// SetDayNightModels/SetSkyModel 双注册武装（EV4 C 注册站恰 6：cb A→槽 0〔type 6〕、
/// cb B→槽 1〔type 3〕〔day/night〕、cb A→槽 0＋cb C→槽 1〔sky〕；登记即
/// `or byte [rec+0xd],4` 武装 @0x6f18ece8；重用＝重注册再武装＋装载请求重发〔EV4 F〕；
/// 模型自身槽 0/1 与全局宿主槽 7/8 各用自己的记录——模型槽读侧触发体未逐＝U-13
/// 沿留，本测试只锁注册/武装面）。
#[test]
fn ev4_c_model_registration_arms_and_reregisters() {
    let st = ev4_static_summary();
    assert_ev4_static_lines(&st);
    // 注册站钉复读（§4）
    assert!(
        st.contains(
            "[OK] 0x6f366f65 = 6890ea366f  # push 0x6f36ea90 (day arm slot 0 type6; ecx=model, edx=0 @0x6f366f5b)"
        ),
        "EV4 day 臂 cb A 注册站钉在档"
    );
    assert!(
        st.contains("[OK] 0x6f366f83 = 685026366f  # push 0x6f362650 (day arm slot 1 type3)"),
        "EV4 day 臂 cb B 注册站钉在档"
    );
    assert!(
        st.contains("[OK] 0x6f36d6a9 = 6870ea366f  # push 0x6f36ea70 (sky arm slot 1)"),
        "EV4 sky 臂 cb C 注册站钉在档"
    );

    let mut s = DayNightState::new();
    s.set_day_night_models(Some("d1"), Some("n1"));
    for (label, arm) in [("day", &s.light.day_slot), ("night", &s.light.night_slot)] {
        let slot = arm.as_ref().unwrap_or_else(|| panic!("{label} 槽在"));
        // ctor 记录初值（§5：slot0 门＝1、slot1 门＝0）经注册武装（|=0x04）
        assert_eq!(
            slot.slot0.gate,
            1 | SLOT_GATE_REFRESH,
            "{label} 槽0 ctor 门 1＋登记武装"
        );
        assert_eq!(
            slot.slot0.cbfn,
            Some(LightSlotCallback::DayBlend),
            "{label} cb A→槽 0（type 6）"
        );
        assert_eq!(slot.slot0.flag, 0.0, "{label} 注册旗＝0.0（栈参定谳）");
        assert_eq!(slot.slot0.register_count, 1);
        assert_eq!(slot.slot0.ordered_inserts, 1, "{label} cbfn≠0＝有序插入");
        assert_eq!(
            slot.slot1.gate, SLOT_GATE_REFRESH,
            "{label} 槽1 ctor 门 0＋武装"
        );
        assert_eq!(
            slot.slot1.cbfn,
            Some(LightSlotCallback::ColormapSlot),
            "{label} cb B→槽 1（type 3）"
        );
    }

    // sky：A@槽 0＋C@槽 1（FUN_6f36d620 0x6f36d68b/0x6f36d6a9）
    s.set_sky_model(Some("sky1"));
    let sky = s.light.sky_slot.as_ref().expect("sky 槽在");
    assert_eq!(
        sky.slot0.cbfn,
        Some(LightSlotCallback::DayBlend),
        "sky cb A→槽 0"
    );
    assert_eq!(
        sky.slot1.cbfn,
        Some(LightSlotCallback::Snapshot18c),
        "sky cb C→槽 1"
    );

    // 重用＝重注册再武装（EV4 F）：门被读侧消费（清 bit2）后再装载＝再武装＋请求重发
    let mut s2 = DayNightState::new();
    s2.set_day_night_models(Some("d1"), Some("n1"));
    let id_before = s2.light.day_slot.as_ref().unwrap().object_id;
    {
        let slot = s2.light.day_slot.as_mut().unwrap();
        slot.slot0.gate &= !SLOT_GATE_REFRESH; // 模拟已消费（模型槽读侧体＝U-13 沿留）
        slot.slot1.gate &= !SLOT_GATE_REFRESH;
    }
    s2.set_day_night_models(Some("d1"), Some("n1"));
    let slot = s2.light.day_slot.as_ref().unwrap();
    assert_eq!(slot.object_id, id_before, "惰建门跳工厂（同对象）");
    assert_eq!(
        slot.slot0.gate & SLOT_GATE_REFRESH,
        SLOT_GATE_REFRESH,
        "重注册再武装 slot0"
    );
    assert_eq!(
        slot.slot1.gate & SLOT_GATE_REFRESH,
        SLOT_GATE_REFRESH,
        "重注册再武装 slot1"
    );
    assert_eq!(slot.slot0.register_count, 2, "重注册计数");
    assert_eq!(slot.load_requests, 2, "装载请求重发（EV4 F）");

    // None/空串跳过该槽＝无模型无注册（A6 空串解锁得 NULL 面）
    let mut s3 = DayNightState::new();
    s3.set_day_night_models(None, Some(""));
    assert!(s3.light.day_slot.is_none() && s3.light.night_slot.is_none());
    s3.set_sky_model(None);
    assert!(s3.light.sky_slot.is_none());
    s3.set_sky_model(Some(""));
    assert!(s3.light.sky_slot.is_none(), "空串槽不建＝无注册");
}

// ═══════════════ EV4 B：MiscData 两键装配（[+0x398]/[+0x39c]）═══════════════

/// 构造期零值、缺键出参默认 0、真档 60.0/24.0 三态分开记录；回调 A 位型沿真档
/// （基线＝`(60×T)÷24＝2.5×T`，EV4 B；位型无 emu 直钉＝公式钉 EV4 D＋档值钉 §7，
/// |Δ|≤4 ulp＝软除 LUT 谱 §S 口径）。
#[test]
fn ev4_b_config_assembly_three_states_and_blend() {
    let st = ev4_static_summary();
    assert_ev4_static_lines(&st);
    assert_eq!(LIGHT_CONFIG_SECTION, "Misc", "节名串钉 0x6f951b14");
    assert_eq!(
        LIGHT_CONFIG_KEY_SCALED_ANIM_TIME, "ScaledAnimTime",
        "键串钉 0x6f9793b8"
    );
    assert_eq!(LIGHT_CONFIG_KEY_DAY_HOURS, "DayHours", "键串钉 0x6f974700");

    // ① 构造期零值（ctor 零站 0x6f34a274/0x6f34a27e＝`mov [edi+0x398/0x39c],0`）
    let s = DayNightState::new();
    assert_eq!(
        s.light.blend_mul_398.to_bits(),
        0.0f32.to_bits(),
        "ctor [+0x398]=0"
    );
    assert_eq!(
        s.light.blend_div_39c.to_bits(),
        0.0f32.to_bits(),
        "ctor [+0x39c]=0"
    );

    // ② 缺节/缺键＝出参默认 0（FUN_6f02a4b0 栈参默认 push 0，EV4 B）；装载缺失同形
    let cfg = LightDomainConfig::from_miscdata("[Other]\nScaledAnimTime = 99\n");
    assert_eq!(
        (cfg.scaled_anim_time, cfg.day_hours),
        (0.0, 0.0),
        "缺节＝默认 0"
    );
    let cfg = LightDomainConfig::from_miscdata("[Misc]\nDayLength = 480\n");
    assert_eq!(
        (cfg.scaled_anim_time, cfg.day_hours),
        (0.0, 0.0),
        "缺键＝默认 0"
    );
    let cfg = LightDomainConfig::missing();
    assert_eq!(
        (cfg.scaled_anim_time, cfg.day_hours),
        (0.0, 0.0),
        "装载缺失＝默认 0"
    );
    let mut s = DayNightState::new();
    s.apply_light_domain_config(cfg);
    assert_eq!(s.light.blend_mul_398, 0.0, "零态装配不触值");
    assert_eq!(s.light.blend_div_39c, 0.0);

    // ③ 真档（Units\MiscData.txt，War3Patch.mpq，sha256 430bbacf…）：60 / 24
    let cfg = LightDomainConfig::from_miscdata(&real_miscdata_text());
    assert_eq!(
        cfg.scaled_anim_time, 60.0,
        "真档 ScaledAnimTime=60（EV4 §7）"
    );
    assert_eq!(cfg.day_hours, 24.0, "真档 DayHours=24（EV4 §7）");
    let mut s = DayNightState::new();
    s.apply_light_domain_config(cfg);

    // 回调 A 位型沿真档：T=0.5 → 1.25、T=1.0 → 2.5（|Δ|≤4 ulp）；T=0 → 0（L.A3 同形）
    s.time_of_day = 0.5;
    let v = s.read_light_day_blend();
    let ieee_125 = 60.0f32 * 0.5f32 / 24.0f32;
    assert_eq!(ieee_125.to_bits(), 0x3FA0_0000, "IEEE 1.25 参考位型");
    assert!(
        ulp_diff(v, ieee_125) <= 4,
        "真档 T=0.5 blend |Δ|≤4 ulp（got {:#010x}）",
        v.to_bits()
    );
    s.time_of_day = 1.0;
    let v = s.read_light_day_blend();
    let ieee_25 = 60.0f32 / 24.0f32;
    assert_eq!(ieee_25.to_bits(), 0x4020_0000, "IEEE 2.5 参考位型");
    assert!(
        ulp_diff(v, ieee_25) <= 4,
        "真档 T=1.0 blend |Δ|≤4 ulp（got {:#010x}）",
        v.to_bits()
    );
    s.time_of_day = 0.0;
    assert_eq!(
        s.read_light_day_blend().to_bits(),
        0x0000_0000,
        "T=0→0（emu L.A3 同形）"
    );
}
