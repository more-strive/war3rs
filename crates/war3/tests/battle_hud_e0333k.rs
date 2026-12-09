//! HUD-EV10 契约 C-EV10-1..6 消费验收（E-0333 增补（HUD-EV10）；HUD-EV10-W
//! 纯消费写码窗，2026-12-09；零 REA job、零 War3.exe 启动/attach、零运行
//! 期探针、零新 E-ID）。
//!
//! 预期值机械解析源＝`evidence/summaries/e0333k-hud-ev10-static.txt`
//! （221/221；LF 归一 sha256 身份钉）＋`evidence/summaries/e0333k-hud-ev10-
//! emu.txt`（43/43；LF 归一 sha256 身份钉）＋`docs/evidence/e0333.md`
//! 增补（HUD-EV10）节原文（契约行）；站钉/向量逐行解析不手抄。模型来源
//! ＝`evidence/parsers/probe_e0333k_hud_ev10_{static,emu}.py`（在档）。
//! 「期望值绝不取自本实现输出」：静态钉值取自两摘要解析、行为向量取自
//! emu 摘要登记值与详情档定谳原文。

#![allow(dead_code)]

mod common;

use std::path::Path;

use war3::game_hud::frame_chain as fc;
use war3::game_hud::frame_slot14 as s14;
use war3::game_hud::minimap::draw as dr;
use war3::game_hud::panel_ctrl as pc;

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const STATIC_SUMMARY: &str = "summaries/e0333k-hud-ev10-static.txt";
const EMU_SUMMARY: &str = "summaries/e0333k-hud-ev10-emu.txt";
/// EV10 两摘要 LF 归一 sha256（登记值＝详情档 取证件 节）。
const EV10_STATIC_SHA: &str = "0d8f242ef9dc717dbfe5de21df1aeb838a43b4ac6674945221a721f92dff571a";
const EV10_EMU_SHA: &str = "3bc465178defc34b4af53cc79240bf308e1d9148d53d216de366e6ea24a0996a";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&common::sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e),
    }
}

fn lines_of(rel: &str) -> Vec<String> {
    String::from_utf8_lossy(&read(rel))
        .lines()
        .map(|l| l.to_string())
        .collect()
}

/// 取含 `needle` 的首行（缺失即 panic＝钉不静默）。
fn pin<'a>(lines: &'a [String], needle: &str) -> &'a str {
    lines
        .iter()
        .find(|l| l.contains(needle))
        .map(|l| l.as_str())
        .unwrap_or_else(|| panic!("摘要钉行缺失：{}", needle))
}

/// 取 `[PASS] Sx.y` 编号行（前缀解析）。
fn pin_tag<'a>(lines: &'a [String], tag: &str) -> &'a str {
    pin(lines, &format!("[PASS] {}", tag))
}

/// 摘要行 `:: ` 后载荷段。
fn payload(line: &str) -> &str {
    line.split(" :: ")
        .nth(1)
        .unwrap_or_else(|| panic!("摘要行无载荷：{}", line))
}

/// 0x 前缀 u32 解析。
fn hx(s: &str) -> u32 {
    let t = s.trim();
    let t = t.strip_prefix("0x").unwrap_or(t);
    u32::from_str_radix(t, 16).unwrap_or_else(|_| panic!("非 0x 十六进制：{}", s))
}

/// 载荷中 0x 记号全列表（空格/逗号分隔）。
fn hex_list(s: &str) -> Vec<u32> {
    s.split(|c: char| c == ' ' || c == ',')
        .filter(|t| t.starts_with("0x"))
        .map(hx)
        .collect()
}

fn u32_list(s: &str) -> Vec<u32> {
    s.split(|c: char| c == '[' || c == ']' || c == ',' || c == ' ')
        .filter(|t| !t.trim().is_empty())
        .map(|t| {
            t.trim()
                .parse()
                .unwrap_or_else(|_| panic!("非十进制：{}", t))
        })
        .collect()
}

fn f32_of(s: &str) -> f32 {
    s.trim().parse().unwrap_or_else(|_| panic!("非浮点：{}", s))
}

// ═══════════════════════ 身份钉 ═══════════════════════

#[test]
fn ev10_identity_pins() {
    let s = read(STATIC_SUMMARY);
    assert_eq!(sha256_lf(&s), EV10_STATIC_SHA, "EV10 static 摘要 LF sha256");
    let e = read(EMU_SUMMARY);
    assert_eq!(sha256_lf(&e), EV10_EMU_SHA, "EV10 emu 摘要 LF sha256");
    let sl = lines_of(STATIC_SUMMARY);
    assert!(
        pin(&sl, "target: Game.dll sha256=")
            .contains("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "static 摘要目标 Game.dll 身份"
    );
    let el = lines_of(EMU_SUMMARY);
    assert!(
        pin(&el, "target: Game.dll sha256=")
            .contains("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "emu 摘要目标 Game.dll 身份"
    );
    assert!(
        pin(&sl, "SUMMARY:").contains("passed=221 failed=0"),
        "static 221/221"
    );
    assert!(
        pin(&el, "SUMMARY:").contains("passed=43 failed=0"),
        "emu 43/43"
    );
}

// ═══════════════════════ C-EV10-1 层队列容器（§1＋E1） ═══════════════════════

#[test]
fn ev10_container_pins() {
    let sl = lines_of(STATIC_SUMMARY);
    // 六域布局（S1.14）与槽字节数（S1.7 size=0x18）。
    let domains: Vec<usize> = s14::LAYER_SLOT_DOMAINS
        .iter()
        .map(|(_, off)| *off)
        .collect();
    assert_eq!(
        domains,
        vec![0x00, 0x04, 0x08, 0x0c, 0x10, 0x14],
        "六域偏移（S1.14）"
    );
    assert_eq!(s14::LAYER_SLOT_BYTES, 24, "层槽 24B（S1.7 size=0x18）");
    assert_eq!(
        s14::LAYER_SLOT_BYTES,
        s14::LAYER_SLOT_STRIDE,
        "槽字节＝层步"
    );
    // ctor 站钉（S1.8–S1.13）。
    assert!(
        pin_tag(&sl, "S1.9").contains("call 0x6f771ab4"),
        "eh 构造迭代器站"
    );
    assert_eq!(s14::EH_VECTOR_CTOR_ITER_VA, 0x6f77_1ab4);
    assert_eq!(
        s14::EH_VECTOR_DTOR_ITER_VA,
        0x6f77_1b16,
        "S1.3 对称 eh 析构"
    );
    let s110 = payload(pin_tag(&sl, "S1.10"));
    assert!(s110.contains("[0x6fbba0d0]"), "全局 top 槽");
    assert_eq!(s14::GLOBAL_TOP_SLOT_VA, 0x6fbb_a0d0);
    assert!(
        pin_tag(&sl, "S1.11").contains("[esi + 0x16c]"),
        "捕获帧槽 0x16c"
    );
    assert_eq!(s14::HIT_FRAME_OFF, 0x16c);
    assert!(
        pin_tag(&sl, "S1.12").contains("[esi + 0x170]"),
        "拖拽帧槽 0x170"
    );
    assert_eq!(s14::DRAG_FRAME_OFF, 0x170);
    assert!(
        pin_tag(&sl, "S1.13").contains("[esi + 0x870]"),
        "层 4 汇总旗槽 0x870"
    );
    assert_eq!(s14::SUMMARY_FLAG_OFF, 0x870);
    // 池名（S1.16）。
    assert!(
        pin_tag(&sl, "S1.16").contains(".PAVFRAMEPRIORITY@@"),
        "FRAMEPRIORITY 池名"
    );
    assert_eq!(s14::LAYER_POOL_NAME_VA, 0x6fb7_d550);
    // 入队面（S1.32–S1.42）。
    assert!(
        pin_tag(&sl, "S1.33").contains("mov ebx, dword ptr [ebx + 4]"),
        "排序键 node+4"
    );
    assert_eq!(s14::ENQUEUE_KEY_SITE, 0x6f0b_767c);
    assert!(
        pin_tag(&sl, "S1.34").contains("add edi, 8"),
        "扩容预留步 +8"
    );
    assert_eq!(s14::RESERVE_EXPAND_STEP, 8);
    assert!(
        pin_tag(&sl, "S1.38").contains("ja 0x6f0b76fd"),
        "严格大于定位＝降序稳定"
    );
    assert_eq!(s14::ENQUEUE_CMP_SITE, 0x6f0b_76d6);
    assert_eq!(s14::ENQUEUE_JA_SITE, 0x6f0b_76d9);
    // 粒度/重分配（S1.43/S1.44）。
    assert!(
        pin_tag(&sl, "S1.44").contains("≥0x40 写回 0x40"),
        "粒度封顶写回"
    );
    assert_eq!(s14::LAYER_GRANULARITY_BODY_VA, 0x6f0b_70e0);
    assert_eq!(s14::LAYER_GRANULARITY_CAP, 0x40);
    assert!(
        pin_tag(&sl, "S1.43").contains("Storm 重分配→失败兜底"),
        "重分配体"
    );
    assert_eq!(s14::LAYER_REALLOC_BODY_VA, 0x6f0b_8280);
    assert_eq!(
        s14::LAYER_REMOVE_BODY_VA,
        0x6f0b_86a0,
        "S3.35 按下标移除（缩容 −8 对称）"
    );
    assert_eq!(s14::RESERVE_SHRINK_STEP, 8);
    // 出队/释放名（S3.19/S3.26/S3.34）。
    assert!(pin_tag(&sl, "S3.34").contains("delete"), "释放名串");
    assert_eq!(s14::DEALLOC_NAME_VA, 0x6f95_0b70);
    assert_eq!(s14::DEALLOC_SITE, 0x6f0b_8add, "S3.27 Storm!403 释放站");
}

#[test]
fn ev10_granularity_and_grow_band() {
    let el = lines_of(EMU_SUMMARY);
    // E1.1 粒度规则逐点（规则＝S1.44 原文：≥0x40→0x40；否则向下取 2 的幂）。
    let rule = [
        (1u32, 1u32),
        (2, 2),
        (3, 2),
        (4, 4),
        (5, 4),
        (7, 4),
        (8, 8),
        (9, 8),
        (16, 16),
        (17, 16),
        (31, 16),
        (32, 32),
        (33, 32),
        (63, 32),
        (64, 64),
        (65, 64),
        (100, 64),
        (0x80, 64),
    ];
    for (n, want) in rule {
        assert_eq!(s14::granularity_default(n), want, "E1.1 缺省粒度 n={}", n);
    }
    assert_eq!(s14::granularity_floor_pow2(128), 128, "floor 助手不封顶");
    assert_eq!(s14::granularity_default(128), 64, "缺省粒度封顶 0x40");
    assert_eq!(s14::granularity_default(0x40), 0x40, "封顶并写回值");
    // E1.3 越块容量重分配带：轨迹末态 (72,72,·,8,66,72)、realloc_delta=1、
    // 末五键 [5,3,3,2,1]（emu 摘要登记值）。预态＝E1.3 文档轨迹推导：
    // 粒度 8、块容量/提交/预留 64、计数 64（扩容带在 65 次插入触发）。
    let line = pin(&el, "PASS E1.3");
    assert!(line.contains("realloc_delta=1"), "E1.3 恰一次重分配");
    assert!(
        line.contains("keys_tail=[5, 3, 3, 2, 1]"),
        "E1.3 末五键降序"
    );
    assert!(line.contains("state=[72, 72,"), "E1.3 末态块容量/提交");
    assert!(line.contains("8, 66, 72"), "E1.3 末态粒度/计数/预留");
    let mut slot = s14::LayerSlotState {
        block_capacity: 64,
        committed: 64,
        granularity: 8,
        count: 64,
        reserved: 64,
        data: (0..61u32).map(|i| (0x1000_0000 + i, 9)).collect::<Vec<_>>(),
        reallocs: 8,
    };
    slot.data.insert(61, (0xf5, 5));
    slot.data.insert(62, (0xf3, 3));
    slot.data.insert(63, (0xf3b, 3));
    assert_eq!(slot.count, 64);
    let before = slot.reallocs;
    slot.enqueue(0xf2, 2);
    slot.enqueue(0xf1, 1);
    assert_eq!(slot.reallocs - before, 1, "E1.3 64→72 越块容量恰一次换块");
    assert_eq!(slot.block_capacity, 72, "E1.3 圆整 72");
    assert_eq!(slot.committed, 72);
    assert_eq!(slot.granularity, 8, "E1.3 粒度写回 8");
    assert_eq!(slot.count, 66);
    assert_eq!(slot.reserved, 72);
    let tail: Vec<i32> = slot.data[slot.data.len() - 5..]
        .iter()
        .map(|n| n.1)
        .collect();
    assert_eq!(tail, vec![5, 3, 3, 2, 1], "E1.3 末五键降序对拍");
    // 稳定序（S1.38 相等不定位）：同键登记序保持。
    let mut stable = s14::LayerSlotState::default();
    stable.granularity = 64;
    stable.committed = 64;
    stable.block_capacity = 64;
    stable.reserved = 64;
    for i in 0..4u32 {
        stable.enqueue(0xa0 + i, 3);
    }
    let ids: Vec<u32> = stable.data.iter().map(|n| n.0).collect();
    assert_eq!(ids, vec![0xa0, 0xa1, 0xa2, 0xa3], "相等键＝登记序稳定");
}

// ═══════════════════════ C-EV10-2 出队全链＋布防八站＋id↔键（E2/E3＋S2） ═══════════════════════

#[test]
fn ev10_dequeue_vectors() {
    let el = lines_of(EMU_SUMMARY);
    // E2.1：登记四帧（层 2，优先级 5/1/3/−1→[frame+0x84]=7）→层内无序降序
    // [7,5,3,1]；激活仅首登记一次（emu 摘要 order/activate 登记值）。
    let l21 = pin(&el, "PASS E2.1");
    assert!(l21.contains("[缺省=[frame+0x84]=7,5,3,1]"), "E2.1 降序读数");
    assert!(l21.contains("激活仅首登记一次"), "E2.1 激活一次");
    let mut top = s14::SimpleTopState::default();
    let (f5, f1, f3, fdef) = (0x1000_ddb0, 0x1000_df40, 0x1000_e0d0, 0x1000_e260);
    let mut activations = Vec::new();
    let mut act_events = 0usize;
    for (frame, pr) in [(f5, 5i32), (f1, 1), (f3, 3)] {
        if top.layers[2].count == 0 {
            activations.extend(s14::layer_activate(&mut top, 2));
            act_events += 1;
        }
        top.layers[2].enqueue(frame, pr);
    }
    if top.layers[2].count == 0 {
        activations.extend(s14::layer_activate(&mut top, 2));
        act_events += 1;
    }
    top.layers[2].enqueue(fdef, 7);
    let order: Vec<u32> = top.layers[2].data.iter().map(|n| n.0).collect();
    assert_eq!(order, vec![fdef, f5, f3, f1], "E2.1 层内 [7,5,3,1] 降序");
    assert_eq!(act_events, 1, "E2.1 激活仅首登记一次");
    assert_eq!(activations.len(), 3, "E2.1 激活布防层 2 三站");
    assert_eq!(
        activations[0],
        (0xc, 0x6f0b_7fd0),
        "E2.1 首登记布防站序首站（层 2）"
    );
    // E2.2：同帧跨层登记＝层 0 独立计数 1＋独立激活 (top,0)；层 2 不变。
    let l22 = pin(&el, "PASS E2.2");
    assert!(l22.contains("'0x1000d4b0', 0"), "E2.2 独立激活层 0");
    let cnt2_before = top.layers[2].count;
    if top.layers[0].count == 0 {
        s14::layer_activate(&mut top, 0);
    }
    top.layers[0].enqueue(f5, 1);
    assert_eq!(top.layers[0].count, 1, "E2.2 层 0 独立计数");
    assert_eq!(top.layers[2].count, cnt2_before, "E2.2 层 2 不变");
    // E2.3：出队中间帧（f3,层 2）→[7,5,1]、释放节点 1、非唯一不注销。
    let l23 = pin(&el, "PASS E2.3");
    assert!(l23.contains("[7,5,1]"), "E2.3 层内余序");
    assert!(l23.contains("free=1"), "E2.3 节点释放恰 1");
    assert!(l23.contains("deact=[]"), "E2.3 非唯一节点不注销");
    let out = s14::layer_dequeue(&mut top, f3, 2);
    assert!(out.removed && out.node_freed, "E2.3 移除＋释放");
    assert_eq!(out.layer_deactivated, None, "E2.3 非唯一不注销");
    let order: Vec<u32> = top.layers[2].data.iter().map(|n| n.0).collect();
    assert_eq!(order, vec![fdef, f5, f1], "E2.3 层内 [7,5,1]");
    // E2.4：出队帧＝捕获帧→slot24 通知恰 1 后清零。
    let l24 = pin(&el, "PASS E2.4");
    assert!(l24.contains("hooks=[("), "E2.4 slot24 通知登记");
    assert!(l24.contains("captured=0x0"), "E2.4 捕获帧清零");
    top.captured_frame = Some(f5);
    let out = s14::layer_dequeue(&mut top, f5, 2);
    assert_eq!(out.captured_notified, Some(f5), "E2.4 slot24 通知恰 1");
    assert!(out.captured_cleared);
    assert_eq!(top.captured_frame, None, "E2.4 捕获帧清零");
    // E2.5：末节点出队→注销层恰 1；层 0 不受影响（计数 1）。先出队非末
    // 节点 fdef（不注销），再出队末节点 f1（旧计数==1 ⇒ 注销）。
    let l25 = pin(&el, "PASS E2.5");
    assert!(l25.contains("deact=["), "E2.5 注销登记");
    assert_eq!(top.layers[0].count, 1, "E2.5 层 0 计数保持");
    let out = s14::layer_dequeue(&mut top, fdef, 2);
    assert_eq!(out.layer_deactivated, None, "E2.5 非末节点不注销");
    assert_eq!(top.layers[2].count, 1, "E2.5 层 2 余末节点");
    let out = s14::layer_dequeue(&mut top, f1, 2);
    assert_eq!(out.layer_deactivated, Some(2), "E2.5 末节点注销层 2 恰 1");
    assert_eq!(top.layers[2].count, 0, "E2.5 层 2 空");
    assert_eq!(top.layers[0].count, 1, "E2.5 层 0 不受影响");
    // E2.6：未登记帧/空层＝零副作用。
    let out = s14::layer_dequeue(&mut top, 0xdead_beef, 3);
    assert!(!out.removed && !out.node_freed, "E2.6 未登记零副作用");
    assert_eq!(out.captured_notified, None);
    assert_eq!(out.layer_deactivated, None);
    // 静态站钉（S3.20–S3.33）。
    let sl = lines_of(STATIC_SUMMARY);
    assert!(
        pin_tag(&sl, "S3.22").contains("cmp dword ptr [ebx], ecx"),
        "线性查首匹配"
    );
    assert_eq!(s14::DEQUEUE_FIND_SITE, 0x6f0b_8ab2);
    assert!(
        pin_tag(&sl, "S3.25").contains("call 0x6f0b86a0"),
        "按下标移除调用"
    );
    assert_eq!(s14::DEQUEUE_REMOVE_SITE, 0x6f0b_8ace);
    assert!(
        pin_tag(&sl, "S3.28").contains("[ebx + 0x16c]"),
        "捕获帧判读"
    );
    assert_eq!(s14::DEQUEUE_CAPTURED_CMP_SITE, 0x6f0b_8ae8);
    assert!(
        pin_tag(&sl, "S3.29").contains("[eax + 0x60]"),
        "slot24 通知"
    );
    assert_eq!(s14::DEQUEUE_CAPTURED_NOTIFY_SITE, 0x6f0b_8af2);
    assert!(pin_tag(&sl, "S3.32").contains("cmp edi, 1"), "旧计数==1 判");
    assert_eq!(s14::DEQUEUE_LAST_COUNT_SITE, 0x6f0b_8b03);
    assert!(
        pin_tag(&sl, "S3.33").contains("call 0x6f0b73b0"),
        "注销层调用"
    );
    assert_eq!(s14::DEQUEUE_DEACTIVATE_SITE, 0x6f0b_8b0d);
}

#[test]
fn ev10_arm_vectors_and_installers() {
    let el = lines_of(EMU_SUMMARY);
    let sl = lines_of(STATIC_SUMMARY);
    let mut top = s14::SimpleTopState::default();
    // E3.1–E3.4：激活层 0..3 布防站序。
    let a0 = s14::layer_activate(&mut top, 0);
    assert_eq!(a0, vec![(0x1, 0x6f0b_79a0)], "E3.1 层 0 布防");
    let a1 = s14::layer_activate(&mut top, 1);
    assert_eq!(
        a1,
        vec![(0x8, 0x6f0b_7a50), (0x9, 0x6f0b_7bd0), (0xa, 0x6f0b_7b10)],
        "E3.2 层 1 布防站序 (8,9,0xa)"
    );
    let a2 = s14::layer_activate(&mut top, 2);
    assert_eq!(
        a2,
        vec![(0xc, 0x6f0b_7fd0), (0xb, 0x6f0b_7f40), (0xe, 0x6f0b_80d0)],
        "E3.3 层 2 布防站序 (0xc,0xb,0xe)"
    );
    let a3 = s14::layer_activate(&mut top, 3);
    assert_eq!(a3, vec![(0x10, 0x6f0b_8160)], "E3.4 层 3 布防");
    // E3.5：汇总旗已置（ctor 置旗）→激活层 4 零布防。
    assert!(pin(&el, "PASS E3.5").contains("零布防"), "E3.5 旗置零布防");
    top.summary_flag = true;
    assert!(
        s14::layer_activate(&mut top, 4).is_empty(),
        "E3.5 旗已置零布防"
    );
    // E3.6：清旗后激活→仅非空层（1、3）逐层布防＋置旗。
    let l36 = pin(&el, "PASS E3.6");
    assert!(l36.contains("仅非空层（1、3）"), "E3.6 非空层布防");
    top.summary_flag = false;
    let mut top2 = s14::SimpleTopState::default();
    top2.layers[1].count = 2;
    top2.layers[3].count = 1;
    let armed4 = s14::layer_activate(&mut top2, 4);
    assert_eq!(armed4.len(), 4, "E3.6 非空层布防 4 站（层1×3＋层3×1）");
    assert_eq!(
        armed4,
        vec![
            (0x8, 0x6f0b_7a50),
            (0x9, 0x6f0b_7bd0),
            (0xa, 0x6f0b_7b10),
            (0x10, 0x6f0b_8160),
        ],
        "E3.6 层序布防"
    );
    assert!(top2.summary_flag, "E3.6 置旗 [top+0x870]=1");
    // E3.7：注销层 2→三站对偶注销（实参 −1）。
    let l37 = pin(&el, "PASS E3.7");
    assert!(l37.contains("'0xffffffff'"), "E3.7 注销实参 −1");
    top.disarmed.clear();
    let d2 = s14::layer_deactivate(&mut top, 2);
    assert_eq!(
        d2,
        vec![(0xc, 0x6f0b_7fd0), (0xb, 0x6f0b_7f40), (0xe, 0x6f0b_80d0)],
        "E3.7 层 2 对偶注销"
    );
    // E3.8：注销层 4＝非空层（1、3）逐层注销＋清旗。
    let l38 = pin(&el, "PASS E3.8");
    assert!(l38.contains("非空层（1、3）"), "E3.8 非空层注销");
    top2.summary_flag = true;
    top2.disarmed.clear();
    let d4 = s14::layer_deactivate(&mut top2, 4);
    assert_eq!(d4.len(), 4, "E3.8 非空层对偶注销 4 站");
    assert!(!top2.summary_flag, "E3.8 清旗");
    // 布防八站表（S2.5–S2.12 站址解析）。
    let sites = s14::LAYER_ARM_STATION_SITES;
    assert_eq!(sites.len(), 8, "布防八站");
    for (layer, id, cb, arm_site, disarm_site) in sites {
        let tag = format!("(id={:#x}, cb={:#x})", id, cb);
        let line = pin(&sl, &tag);
        let want_arm = format!("FUN_6f057a90 @ {:#x}", arm_site);
        let want_disarm = format!("FUN_6f058060 @ {:#x}", disarm_site);
        assert!(line.contains(&want_arm), "S2 布防站 {} → {}", tag, want_arm);
        assert!(
            line.contains(&want_disarm),
            "S2 注销站 {} → {}",
            tag,
            want_disarm
        );
        let station = s14::LAYER_ARM_STATIONS
            .iter()
            .find(|&&(_, sid, _)| sid == id)
            .unwrap_or_else(|| panic!("八站表缺 {}", tag));
        assert_eq!(
            (station.0, station.1, station.2),
            (layer, id, cb),
            "八站表 {} 对拍",
            tag
        );
    }
    // 布防原语实参形（S2.13/S2.14）。
    assert!(pin_tag(&sl, "S2.13").contains("周期 1.0f"), "布防周期");
    assert_eq!(s14::ARM_PERIOD_BITS, 0x3f80_0000);
    assert!(pin_tag(&sl, "S2.14").contains("-1"), "注销实参形 −1");
    assert_eq!(s14::ARM_PRIMITIVE_VA, 0x6f05_7a90);
    assert_eq!(s14::DISARM_PRIMITIVE_VA, 0x6f05_8060);
    // 跳表（S2.3/S2.4）。
    let arms: Vec<u32> = payload(pin_tag(&sl, "S2.3"))
        .split(", ")
        .map(|t| hx(t))
        .collect();
    assert_eq!(arms, s14::ACTIVATE_LAYER_ARMS.to_vec(), "激活臂跳表");
    let disarm_arms: Vec<u32> = payload(pin_tag(&sl, "S2.4"))
        .split(", ")
        .map(|t| hx(t))
        .collect();
    assert_eq!(
        disarm_arms,
        s14::DEACTIVATE_LAYER_ARMS.to_vec(),
        "注销臂跳表"
    );
    // 十三安装器（S2.23；键列 E-0164/E-0170⑤ 在档、id 列 EV10 新增）。
    let line = pin_tag(&sl, "S2.23");
    let mut parsed: Vec<(u32, u32, u32)> = Vec::new();
    for tok in payload(line).split(' ') {
        let (va, rest) = tok
            .split_once("→")
            .unwrap_or_else(|| panic!("S2.23 形 {}", tok));
        let (key, id) = rest
            .split_once("/id")
            .unwrap_or_else(|| panic!("S2.23 键/id {}", rest));
        parsed.push((hx(va), hx(key), hx(id)));
    }
    assert_eq!(parsed.len(), 13, "S2.23 十三安装器");
    assert_eq!(
        parsed,
        s14::SCHEDULER_INSTALLERS.to_vec(),
        "安装器 (va,键,id) 全表"
    );
    // 层布防八 id 键全等（S2.24）。
    let line24 = pin_tag(&sl, "S2.24");
    for tok in payload(line24).split(' ') {
        let (id, key) = tok
            .split_once("→")
            .unwrap_or_else(|| panic!("S2.24 形 {}", tok));
        assert_eq!(
            s14::scheduler_key_for_id(hx(id)),
            Some(hx(key)),
            "S2.24 id{} 键",
            id
        );
    }
}

// ═══════════════════════ C-EV10-3 八回调遍历消费体（S3＋E4） ═══════════════════════

#[test]
fn ev10_callback_specs_and_events() {
    let sl = lines_of(STATIC_SUMMARY);
    // 类虚表（S3.1）。
    assert!(
        pin_tag(&sl, "S3.1").contains("0x6f95655c=CCharEvent"),
        "S3.1 RTTI"
    );
    assert_eq!(s14::CHAR_EVENT_VT, 0x6f95_655c);
    assert_eq!(s14::KEY_EVENT_VT, 0x6f95_6550);
    assert_eq!(s14::MOUSE_EVENT_VT, 0x6f95_6574);
    assert_eq!(s14::MOUSE_COPY_CTOR_VA, 0x6f05_8560);
    // 八回调条数与虚槽（S3.2–S3.9 / S3.11–S3.18）。
    let instr_tags = [
        ("S3.2", 62usize),
        ("S3.3", 65),
        ("S3.4", 65),
        ("S3.5", 65),
        ("S3.6", 48),
        ("S3.7", 85),
        ("S3.8", 48),
        ("S3.9", 56),
    ];
    for (tag, want) in instr_tags {
        let line = pin_tag(&sl, tag);
        let n: usize = payload(line)
            .split("n=")
            .nth(1)
            .and_then(|s| s.split_whitespace().next())
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| panic!("{} 条数解析", tag));
        assert_eq!(n, want, "{} 体条数", tag);
    }
    let slot_tags = [
        ("S3.11", 0x40usize),
        ("S3.12", 0x44),
        ("S3.13", 0x48),
        ("S3.14", 0x4c),
        ("S3.15", 0x50),
        ("S3.16", 0x38),
        ("S3.17", 0x54),
        ("S3.18", 0x58),
    ];
    for (tag, off) in slot_tags {
        let line = pin_tag(&sl, tag);
        let needle = format!("[eax + {:#x}]", off);
        assert!(line.contains(&needle), "{} 帧侧虚槽 {}", tag, needle);
    }
    // 产品八回调全表对拍（层/体 VA/条数/虚槽/键/类）。
    let want_specs: [(u8, u32, usize, usize, u32); 8] = [
        (0, 0x6f0b_79a0, 62, 0x40, 0x4006_0067),
        (1, 0x6f0b_7a50, 65, 0x44, 0x4006_0064),
        (1, 0x6f0b_7b10, 65, 0x48, 0x4006_0065),
        (1, 0x6f0b_7bd0, 65, 0x4c, 0x4006_0066),
        (2, 0x6f0b_7fd0, 85, 0x38, 0x4005_00ca),
        (2, 0x6f0b_7f40, 48, 0x50, 0x4005_00c8),
        (2, 0x6f0b_80d0, 48, 0x54, 0x4005_00c9),
        (3, 0x6f0b_8160, 56, 0x58, 0x4005_00cd),
    ];
    assert_eq!(s14::LAYER_CALLBACKS.len(), 8, "八回调");
    for (cb, want) in s14::LAYER_CALLBACKS.iter().zip(want_specs.iter()) {
        assert_eq!(cb.layer, want.0, "层 {}", want.1);
        assert_eq!(cb.body_va, want.1, "体 VA {:#x}", want.1);
        assert_eq!(cb.instr, want.2, "条数 {:#x}", want.1);
        assert_eq!(cb.slot_vt_off, want.3, "虚槽 {:#x}", want.1);
        assert_eq!(cb.key, want.4, "事件键 {:#x}", want.1);
    }
    // 合成事件（E4.1/E4.5 摘要 ev= 位型对拍；源 fixture＝+0x10.. 平移可读域）。
    let el = lines_of(EMU_SUMMARY);
    let ev1: String = pin(&el, "PASS E4.1")
        .split("ev=")
        .nth(1)
        .unwrap_or("")
        .trim()
        .to_string();
    let src3 = [0xdead_0000u32, 0x1111_1111, 0x2222_2222];
    let char_ev = s14::synth_char_event(&src3);
    let bytes: Vec<u8> = char_ev.iter().flat_map(|d| d.to_le_bytes()).collect();
    assert_eq!(bytes.len(), 0x20, "E4.1 合成事件 0x20B");
    assert_eq!(
        &hex(&bytes[..28]),
        &ev1,
        "E4.1 CCharEvent 合成事件头 0x1CB 位型（ev 摘要 dump 长）"
    );
    let ev5: String = payload(pin(&el, "PASS E4.5")).trim().to_string();
    let src4 = [0xdead_0000u32, 0x1111_1111, 0x2222_2222, 0x3333_3333];
    let key_ev = s14::synth_key_event(0x4006_0064, &src4);
    let bytes: Vec<u8> = key_ev.iter().flat_map(|d| d.to_le_bytes()).collect();
    assert_eq!(bytes.len(), 0x28, "E4.5 合成事件 0x28B");
    assert_eq!(
        &hex(&bytes[..32]),
        &ev5,
        "E4.5 CKeyEvent 合成事件头 0x20B 位型（ev 摘要 dump 长）"
    );
    // E4.8 鼠标拷贝头域：可读域（+0..+0x24 与 +0x2c..+0x34）位型直拍；
    // +0x24/+0x28＝源 +0x14/+0x18 ×(0.8f,0.6f)（源 fixture os 值非摘要
    // 载荷＝缩放公式以自选 fixture 位型断言）。
    let ev8: String = pin(&el, "PASS E4.8")
        .split("::")
        .nth(1)
        .unwrap_or("")
        .trim()
        .trim_start_matches(' ')
        .to_string();
    assert!(ev8.starts_with("7465956f"), "E4.8 头域 vt 位型");
    let mut src = vec![0u8; s14::MOUSE_EVENT_BYTES];
    src[0x00..0x14].copy_from_slice(&hex_to_bytes(&ev8[32..32 + 40]));
    src[0x1c..0x24].copy_from_slice(&hex_to_bytes(&ev8[32 + 40 + 16..32 + 40 + 32]));
    let out = s14::mouse_copy_event(0x4005_00cd, &src).expect("E4.8 拷贝产物");
    assert_eq!(out.len(), s14::MOUSE_EVENT_BYTES, "E4.8 0x34B");
    assert_eq!(
        &hex(&out[..0x24]),
        &ev8[..0x24 * 2],
        "E4.8 头域 +0..+0x24 位型"
    );
    assert_eq!(
        &hex(&out[0x2c..0x34]),
        &ev8[0x2c * 2..0x34 * 2],
        "E4.8 +0x2c/+0x30 位型"
    );
    let sx = f32::from_bits(s14::MOUSE_COORD_SCALE_X_BITS);
    let sy = f32::from_bits(s14::MOUSE_COORD_SCALE_Y_BITS);
    assert_eq!(sx.to_bits(), 0x3f4c_cccd, "0.8f 位型（E-0313 钉）");
    assert_eq!(sy.to_bits(), 0x3f19_999a, "0.6f 位型（E-0313 钉）");
    src[0x14..0x18].copy_from_slice(&0.5f32.to_le_bytes());
    src[0x18..0x1c].copy_from_slice(&1.0f32.to_le_bytes());
    let out2 = s14::mouse_copy_event(0x4005_00cd, &src).expect("缩放 fixture 产物");
    assert_eq!(
        &out2[0x24..0x28],
        &0.4f32.to_le_bytes(),
        "E4.8 +0x24＝源+0x14×0.8f"
    );
    assert_eq!(
        &out2[0x28..0x2c],
        &0.6f32.to_le_bytes(),
        "E4.8 +0x28＝源+0x18×0.6f"
    );
    assert_eq!(
        &out2[0x10..0x14],
        &hex_to_bytes("0000adde"),
        "源头 5 dword 平移首位"
    );
    // 断链与返回（E4.2–E4.4）。
    let mut slot = s14::LayerSlotState::default();
    slot.granularity = 64;
    slot.committed = 64;
    slot.block_capacity = 64;
    slot.reserved = 64;
    for f in [0xf8u32, 0xf9, 0xfa] {
        slot.enqueue(f, 1);
    }
    let mut calls = Vec::new();
    let r = s14::layer_traverse(&slot, |f| {
        calls.push(f);
        if f == 0xf9 {
            1
        } else {
            0
        }
    });
    assert_eq!(calls, vec![0xf8, 0xf9], "E4.2 首非零断链");
    assert_eq!(r, 0, "E4.2 有处理返 0（sete !handled）");
    let r = s14::layer_traverse(&slot, |f| {
        calls.push(f);
        0
    });
    assert_eq!(calls.len(), 5, "E4.3 全零遍历完");
    assert_eq!(r, 1, "E4.3 全零返 1");
    let empty = s14::LayerSlotState::default();
    let mut n = 0;
    let r = s14::layer_traverse(&empty, |_| {
        n += 1;
        0
    });
    assert_eq!(n, 0, "E4.4 空层零调用");
    assert_eq!(r, 1, "E4.4 空层返 1");
    // E4.1 数组序（存储序＝降序）。
    let mut ord_slot = s14::LayerSlotState::default();
    ord_slot.granularity = 64;
    ord_slot.committed = 64;
    ord_slot.block_capacity = 64;
    ord_slot.reserved = 64;
    for (f, p) in [(0xf0u32, 2i32), (0xf1, 1), (0xf2, 0)] {
        ord_slot.enqueue(f, p);
    }
    let mut seq = Vec::new();
    s14::layer_traverse(&ord_slot, |f| {
        seq.push(f);
        0
    });
    assert_eq!(seq, vec![0xf0, 0xf1, 0xf2], "E4.1 按数组序（优先级 2>1>0）");
}

/// 成对十六进制字节串解码。
fn hex_to_bytes(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

#[test]
fn ev10_tree_walk_capture_swap() {
    let el = lines_of(EMU_SUMMARY);
    let (w0, w1, cold) = (0x1001_0300u32, 0x1001_0490u32, 0x1001_07d0u32);
    // E4.9：命中≠旧捕获 ⇒ 旧 slot24 通知→写新→新 slot23 通知。
    let l49 = pin(&el, "PASS E4.9");
    assert!(l49.contains("'0x100107d0', 24"), "E4.9 旧捕获 slot24");
    assert!(l49.contains("'0x10010490', 23"), "E4.9 新捕获 slot23");
    assert!(l49.contains("[top+0x16c]=w1"), "E4.9 捕获写");
    assert!(l49.contains("36B 存档"), "E4.9 事件存档");
    let mut host = s14::TreeWalkHost {
        children: vec![w0, w1],
        old_hit_frame: Some(cold),
    };
    let log = s14::tree_walk(&mut host, |c| if c == w1 { 1 } else { 0 });
    assert_eq!(log.dispatched, vec![(w0, 0), (w1, 1)], "E4.9 返非零断");
    assert_eq!(log.old_focus_notified, Some(cold), "E4.9 旧捕获通知");
    assert_eq!(log.new_captured_notified, Some(w1), "E4.9 新捕获 slot23");
    assert_eq!(log.captured_after, Some(w1), "E4.9 捕获写 [+0x16c]");
    assert_eq!(host.old_hit_frame, Some(w1));
    assert!(log.event_archived, "E4.9 36B 存档站");
    assert!(!log.same_frame_no_notify);
    // E4.10：未命中 ⇒ 旧捕获 slot24 通知后清零；无 slot23；返回 1。
    let w2 = 0x1001_09a0u32;
    let l410 = pin(&el, "PASS E4.10");
    assert!(l410.contains("'0x10010490', 24"), "E4.10 旧捕获通知后清零");
    assert!(l410.contains("无 slot23"), "E4.10 无新通知");
    let mut host = s14::TreeWalkHost {
        children: vec![w0, w2],
        old_hit_frame: Some(w1),
    };
    let log = s14::tree_walk(&mut host, |_| 0);
    assert_eq!(log.hit_frame, None);
    assert_eq!(log.old_focus_notified, Some(w1), "E4.10 旧捕获通知");
    assert_eq!(log.new_captured_notified, None, "E4.10 无 slot23");
    assert_eq!(log.captured_after, None, "E4.10 清零");
    assert_eq!(host.old_hit_frame, None);
    // E4.11：同帧再命中 ⇒ 捕获帧不变零通知。
    let l411 = pin(&el, "PASS E4.11");
    assert!(l411.contains("零通知"), "E4.11 同帧零通知");
    let mut host = s14::TreeWalkHost {
        children: vec![w1],
        old_hit_frame: Some(w1),
    };
    let log = s14::tree_walk(&mut host, |_| 1);
    assert_eq!(log.dispatched, vec![(w1, 1)]);
    assert_eq!(log.old_focus_notified, None, "E4.11 零旧通知");
    assert_eq!(log.new_captured_notified, None, "E4.11 零新通知");
    assert!(log.same_frame_no_notify, "E4.11 同帧旗");
    assert_eq!(log.captured_after, Some(w1), "E4.11 捕获不变");
}

#[test]
fn ev10_capture_drag_and_frame_side() {
    let el = lines_of(EMU_SUMMARY);
    let sl = lines_of(STATIC_SUMMARY);
    let mut top = s14::SimpleTopState::default();
    // E4.12：捕获帧存在∧无拖拽帧→cap.slot20→[top+0x170]=cap；返回 0。
    let cap = 0x1001_0b80u32;
    let l412 = pin(&el, "PASS E4.12");
    assert!(l412.contains("'0x10010b80', 20"), "E4.12 slot20 调用");
    assert!(l412.contains("[top+0x170]=cap"), "E4.12 拖拽帧写");
    top.captured_frame = Some(cap);
    let mut calls = Vec::new();
    let r = s14::capture_arm_step(&mut top, |f| {
        calls.push(f);
        1
    });
    assert_eq!(calls, vec![cap], "E4.12 捕获帧 slot20");
    assert_eq!(r, 0, "E4.12 返 0");
    assert_eq!(top.drag_frame, Some(cap), "E4.12 拖拽帧写 [+0x170]");
    // E4.13：拖拽帧已存在→不再调 slot20；返回 1。
    assert!(pin(&el, "PASS E4.13").contains("返回 1"), "E4.13 拒绝");
    let mut n = 0;
    let r = s14::capture_arm_step(&mut top, |_| {
        n += 1;
        1
    });
    assert_eq!(n, 0, "E4.13 零调用");
    assert_eq!(r, 1);
    // E4.14：无捕获帧→零调用；返回 1。
    let mut top3 = s14::SimpleTopState::default();
    let mut n = 0;
    let r = s14::capture_arm_step(&mut top3, |_| {
        n += 1;
        1
    });
    assert_eq!(n, 0, "E4.14 无捕获零调用");
    assert_eq!(r, 1);
    // E4.15：拖拽帧→dragg.slot21→[top+0x170]=0；返回 0。
    let drag = 0x1001_0d10u32;
    let l415 = pin(&el, "PASS E4.15");
    assert!(l415.contains("'0x10010d10', 21"), "E4.15 slot21 调用");
    let mut top = s14::SimpleTopState::default();
    top.drag_frame = Some(drag);
    let mut calls = Vec::new();
    let r = s14::drag_release_step(&mut top, |f| {
        calls.push(f);
        1
    });
    assert_eq!(calls, vec![drag], "E4.15 拖拽帧 slot21");
    assert_eq!(r, 0);
    assert_eq!(top.drag_frame, None, "E4.15 拖拽帧清零");
    // E4.16：无拖拽帧→零调用；返回 1。
    let mut n = 0;
    let r = s14::drag_release_step(&mut top, |_| {
        n += 1;
        1
    });
    assert_eq!(n, 0, "E4.16 空零调用");
    assert_eq!(r, 1);
    // 帧侧进出层（S3.38/S3.39）＋位模型。
    assert!(pin_tag(&sl, "S3.38").contains("FUN_6f0b95d0"), "帧进层体");
    assert_eq!(s14::FRAME_ENTER_LAYER_VA, 0x6f0b_95d0);
    assert!(pin_tag(&sl, "S3.39").contains("FUN_6f0b9570"), "帧离层体");
    assert_eq!(s14::FRAME_LEAVE_LAYER_VA, 0x6f0b_9570);
    let mut frame = s14::FrameLayerBits::default();
    let mut registered = false;
    assert!(
        !s14::frame_enter_layer(&mut frame, 2, || registered = true),
        "未挂 top 零副作用"
    );
    assert!(!registered);
    frame.attached = true;
    assert!(
        s14::frame_enter_layer(&mut frame, 2, || registered = true),
        "进层登记"
    );
    assert!(registered);
    assert!(frame.layer_bits & (1 << 2) != 0);
    assert!(
        !s14::frame_enter_layer(&mut frame, 2, || registered = false),
        "位已置零副作用"
    );
    let mut dequeued = false;
    assert!(
        s14::frame_leave_layer(&mut frame, 2, || dequeued = true),
        "离层出队清位"
    );
    assert!(dequeued);
    assert_eq!(frame.layer_bits & (1 << 2), 0);
    // slot25/26 成对（S3.42–S3.46）。
    assert!(pin_tag(&sl, "S3.44").contains("FUN_6f0b96b0"), "slot25 体");
    assert_eq!(s14::DETACH_TOP_BODY_VA, 0x6f0b_96b0);
    assert!(
        pin_tag(&sl, "S3.45").contains("att=52 det=52 named=52"),
        "52 表成对"
    );
    assert_eq!(s14::SLOT25_26_PAIRED_VT_COUNT, 52);
    assert_eq!(s14::SIMPLE_FRAME_SLOT26_VTS.len(), 52);
    assert_eq!(s14::SLOT25_VT_OFF, 0x64);
    assert_eq!(s14::SLOT26_VT_OFF, 0x68);
    // K21 thunk 15 字节（S3.43 字节钉）。
    let line43 = pin_tag(&sl, "S3.43");
    let th: String = payload(line43).trim().to_string();
    assert_eq!(th.len(), 32, "K21 dump 16 字节＝15＋CC");
    assert_eq!(
        &th[..30],
        &hex(&s14::SET_GATE90_THUNK_BYTES),
        "K21 15 字节 thunk 位型"
    );
    assert_eq!(&th[30..], "cc", "K21 尾随 1 CC");
    assert!(line43.contains("15 字节"), "K21 翻面读数");
    // 关停体（S3.46）。
    assert!(
        pin_tag(&sl, "S3.46").contains("0x6f95c8a4"),
        "CSimpleFrame 表"
    );
    assert_eq!(s14::SHUTDOWN_FRAME_VT, 0x6f95_c8a4);
    assert_eq!(s14::SIMPLE_FRAME_SHUTDOWN_BODY_VA, 0x6f0b_8f30);
    // 挂 top 体两读并存注记（EV9 52／EV10 34）。
    assert_eq!(s14::ATTACH_TOP_BODY_INSTR_E0333K, 34);
    assert_eq!(s14::TRIGGER_SLOT_INSTR, 52);
}

// ═══════════════════════ C-EV10-4 基矩阵真源（S4/S5＋E6；K19/K20 翻面） ═══════════════════════

#[test]
fn ev10_basis_true_source_pins() {
    let sl = lines_of(STATIC_SUMMARY);
    // 恒等常量与六对存储半（S5.1/S5.2）。
    assert!(
        pin_tag(&sl, "S5.1").contains("(1.0, 0.0, 0.0, 0.0)"),
        "恒等常量"
    );
    assert_eq!(dr::BASIS_IDENTITY_CONST_VA, 0x6f95_ac20);
    assert_eq!(dr::BASIS_IDENTITY_ROW, [1.0, 0.0, 0.0, 0.0]);
    let line52 = pin_tag(&sl, "S5.2");
    assert!(
        line52.contains("零其它写站") || payload(line52).contains("xmm0_writes=[]"),
        "S5.2 存储半"
    );
    // 逐对解析（形 0x6f3a315b→0x6f3a3168:[ebp - 0x170]；括号载荷含内嵌
    // 空格＝三元组步进：含→记号、slot 记号在其后第 2 个）。
    let toks52: Vec<&str> = payload(line52).split(' ').collect();
    let mut parsed_pairs: Vec<(u32, u32, u32)> = Vec::new();
    let mut i = 0usize;
    while i < toks52.len() {
        if let Some((a, b)) = toks52[i].split_once("→") {
            let b = b.trim_end_matches(":[ebp");
            let slot = toks52[i + 2].trim_end_matches(']');
            parsed_pairs.push((hx(a), hx(b), hx(slot)));
            i += 3;
        } else {
            i += 1;
        }
    }
    assert_eq!(parsed_pairs.len(), 6, "S5.2 六对");
    assert_eq!(
        parsed_pairs,
        dr::BASIS_IDENTITY_PAIRS.to_vec(),
        "六对 (movaps,movups,槽) 全等"
    );
    // 真矩阵源（S5.5–S5.9）。
    assert!(
        pin_tag(&sl, "S5.5").contains("lea ecx, [ebp - 0x1a0]"),
        "真源预置站"
    );
    assert_eq!(dr::BASIS_TRUE_LEA_SITE, 0x6f3a_3228);
    assert!(
        pin_tag(&sl, "S5.6").contains("零 ecx 写站零 call"),
        "ecx 直达"
    );
    assert!(
        pin_tag(&sl, "S5.7").contains("call 0x6f0e3a00"),
        "读设备基 A"
    );
    assert_eq!(dr::BASIS_TRUE_READ_BASIS_CALL, 0x6f3a_32ba);
    assert!(
        pin_tag(&sl, "S5.9").contains("call 0x6f0e3910"),
        "读投影影子"
    );
    assert_eq!(dr::BASIS_TRUE_READ_PROJ_CALL, 0x6f3a_32c5);
    assert_eq!(dr::DEVICE_BASIS_A_READ_VA, 0x6f0e_3a00);
    assert_eq!(dr::DEVICE_PROJ_SHADOW_READ_VA, 0x6f0e_3910);
    // 相机链门与链后两读（S5.10–S5.13）。
    assert!(
        pin_tag(&sl, "S5.10").contains("call 0x6f0a2780"),
        "相机链门在两读后"
    );
    assert_eq!(dr::CAMERA_CHAIN_GATE_SITE, 0x6f3a_32fc);
    assert_eq!(dr::CAMERA_CHAIN_GATE_VA, 0x6f0a_2780);
    assert!(
        pin_tag(&sl, "S5.11").contains("call 0x6f0e3a00"),
        "链后基 A 读"
    );
    assert_eq!(dr::POST_CHAIN_BASIS_READ_SITE, 0x6f3a_331d);
    assert!(
        pin_tag(&sl, "S5.12").contains("call 0x6f0e3910"),
        "链后投影读"
    );
    assert_eq!(dr::POST_CHAIN_PROJ_READ_SITE, 0x6f3a_3328);
    assert!(
        pin_tag(&sl, "S5.13").contains("call 0x6f0d2370"),
        "地面多边形"
    );
    assert_eq!(dr::GROUND_POLY_SITE, 0x6f3a_336a);
    assert_eq!(dr::GROUND_POLY_VA, 0x6f0d_2370);
    // 捕获-恢复（S5.14–S5.17）。
    assert!(
        pin_tag(&sl, "S5.14").contains("call 0x6f0e3940"),
        "投影装载"
    );
    assert_eq!(dr::CAPTURE_PROJ_SITE, 0x6f3a_34a5);
    assert!(
        pin_tag(&sl, "S5.16").contains("call 0x6f0e3970"),
        "基 A 装载"
    );
    assert_eq!(dr::CAPTURE_BASIS_SITE, 0x6f3a_34b0);
    let line17 = pin_tag(&sl, "S5.17");
    let leas: Vec<u32> = payload(line17).split(' ').map(hx).collect();
    assert_eq!(leas, dr::BASIS_LEA_3_SITES.to_vec(), "Draw 内 lea 恰 3 站");
    // 逐点状态块两遍（S5.19b/S5.19c/S5.22）。
    assert!(
        pin_tag(&sl, "S5.19b").contains("lea ecx, [ebp - 0x170]"),
        "pass2 预址"
    );
    assert_eq!(dr::ACCUM_PREADDRESS_P2_SITE, 0x6f3a_39d5);
    assert!(
        pin_tag(&sl, "S5.19c").contains("call 0x6f1ab2d0"),
        "pass2 累积"
    );
    assert_eq!(
        dr::ACCUM_SITES,
        [(0x6f3a_38e5, 1u8), (0x6f3a_39fb, 2u8)],
        "两遍累积站"
    );
    assert!(
        pin_tag(&sl, "S5.22").contains("pass1 0x6f3a38e5→38ea→38f0"),
        "pass1 装载链"
    );
    assert!(
        pin_tag(&sl, "S5.22").contains("pass2 0x6f3a39fb→3a00→3a06"),
        "pass2 装载链"
    );
    assert_eq!(dr::ACCUM_POST_LOAD_P1_SITES, [0x6f3a_38ea, 0x6f3a_38f0]);
    assert_eq!(dr::ACCUM_POST_LOAD_P2_SITES, [0x6f3a_3a00, 0x6f3a_3a06]);
    // 基 A 装载四站分类（S5.23）。
    assert!(
        pin_tag(&sl, "S5.23").contains("两站恢复捕获基 A"),
        "四站分类"
    );
    assert_eq!(
        dr::BASIS_LOAD_4_SITES,
        [0x6f3a_34b0, 0x6f3a_38f0, 0x6f3a_3a06, 0x6f3a_3aaf]
    );
    // 设备链 thunk 字节（S4.1/S4.7）。
    assert_eq!(
        hex(&dr::BASIS_WRITE_THUNK_BYTES),
        payload(pin_tag(&sl, "S4.1")).trim(),
        "写 thunk 13B 位型"
    );
    let line47 = pin_tag(&sl, "S4.7");
    let thunks: Vec<&str> = payload(line47).split(" / ").collect();
    assert_eq!(
        thunks[0].trim(),
        hex(&dr::BASIS_READ_THUNK_BYTES),
        "读 thunk 13B 位型"
    );
    // K20 站表（S4.9–S4.11）。
    let line49 = pin_tag(&sl, "S4.9");
    let sites49: Vec<u32> = payload(line49)
        .split(' ')
        .filter_map(|t| t.split('@').next())
        .map(hx)
        .collect();
    assert_eq!(sites49.len(), 20, "K20 全镜像 20 站");
    assert_eq!(
        sites49,
        dr::BASIS_WRITE_ALL_IMAGE_SITES.to_vec(),
        "K20 站表全等"
    );
    assert!(line49.contains("12 宿主"), "K20 12 宿主");
    let line410 = pin_tag(&sl, "S4.10");
    assert!(line410.contains("ex28=16 draw=4"), "E-0295 十六站⊂二十站");
    assert_eq!(dr::K20_EX28_ARCHIVE_COUNT, 16);
    assert_eq!(dr::K20_HOST_COUNT, 12);
    assert_eq!(
        dr::K20_DRAW_SITES,
        [0x6f3a_34b0, 0x6f3a_38f0, 0x6f3a_3a06, 0x6f3a_3aaf]
    );
    let line411 = pin_tag(&sl, "S4.11");
    let reads: Vec<u32> = payload(line411).split(' ').map(hx).collect();
    assert_eq!(reads.len(), 24, "读 thunk 13＋11 站");
    assert_eq!(
        &reads[..13],
        &dr::BASIS_READ_BASIS_SITES[..],
        "基 A 读 13 站"
    );
    assert_eq!(&reads[13..], &dr::BASIS_READ_PROJ_SITES[..], "投影读 11 站");
    assert!(line411.contains("Draw 各占 2"), "Draw 各占 2");
    // K19/K20 定谳注记产品承载（翻面）。
    assert!(
        dr::BASIS_TRUE_SOURCE.contains("0x6f3a32ba"),
        "K19 注记真源站"
    );
    assert!(dr::K20_NOTE.contains("20 站 12 宿主"), "K20 注记");
    // emu E6 捕获-恢复逐位（摘要登记读数）。
    let el = lines_of(EMU_SUMMARY);
    assert!(
        pin(&el, "PASS E6.9").contains("恢复往返"),
        "E6.9 恢复往返逐位"
    );
    assert!(
        pin(&el, "PASS E6.4").contains("脏旗 1"),
        "E6.4 thunk 端到端脏旗"
    );
}

// ═══════════════════════ C-EV10-5 顶右锚定（S6＋E5.1） ═══════════════════════

#[test]
fn ev10_anchor_top_right() {
    let sl = lines_of(STATIC_SUMMARY);
    // 九点表（S6.19/S6.20）。
    let line19 = pin_tag(&sl, "S6.19");
    assert!(line19.contains("012012012"), "X 列表");
    assert!(line19.contains("000111222"), "Y 行表");
    let p19 = payload(line19);
    let x = u32_list(p19.split(" y=").next().unwrap().split("x=").nth(1).unwrap());
    let y = u32_list(p19.split(" y=").nth(1).unwrap());
    assert_eq!(x, s14_anchor_index_x(), "X 列机械对拍");
    assert_eq!(y, s14_anchor_index_y(), "Y 行机械对拍");
    let line20 = pin_tag(&sl, "S6.20");
    for name in fc::ANCHOR_NAMES.iter() {
        assert!(line20.contains(name), "九点名 {}", name);
    }
    // CGameUI ctor 锚表计数（S6.55）。
    let line55 = pin_tag(&sl, "S6.55");
    assert!(
        line55.contains("anchor@ctor=19 parent@ctor=5"),
        "19 锚站＋5 父挂接"
    );
    assert_eq!(fc::CGAMEUI_CTOR_ANCHOR_STATIONS, 19);
    assert_eq!(fc::CGAMEUI_CTOR_PARENT_ATTACH_STATIONS, 5);
    // ResourceBarFrame 锚行（S6.56 表内 0x6f34ac85 行＝锚2↔锚2 (0,0) 旗1）。
    let row = pin(&sl, "- 0x6f34ac85:");
    assert!(row.contains("锚2(上右)"), "自身锚 2(上右)");
    assert!(row.matches("锚2(上右)").count() >= 2, "相对锚 2(上右)");
    assert!(row.contains("x=0.0 y=0.0"), "偏移 (0,0)");
    assert!(row.contains("旗1"), "立即布局");
    // S6.47 锚原语调用站。
    assert!(
        pin_tag(&sl, "S6.47").contains("call 0x6f0bd8a0"),
        "锚原语站"
    );
    assert_eq!(fc::RESOURCE_BAR_ANCHOR_SITE, 0x6f34_ac85);
    assert_eq!(fc::ANCHOR_PRIMITIVE_VA, 0x6f0b_d8a0);
    // 建帧站（S6.38）与槽位（S6.39/S6.49/S6.52/S6.32）。
    assert!(pin_tag(&sl, "S6.38").contains("call 0x6f090a60"), "建帧站");
    assert_eq!(fc::RESOURCE_BAR_CREATE_SITE, 0x6f34_ac5f);
    assert_eq!(fc::NAMED_CREATE_FRAME_VA, 0x6f09_0a60);
    assert!(
        pin_tag(&sl, "S6.39").contains("[edi + 0x3cc]"),
        "ResourceBar 槽"
    );
    assert_eq!(fc::CGAMEUI_RESOURCE_BAR_OFF, 0x3cc);
    assert!(
        pin_tag(&sl, "S6.49").contains("[edi + 0x3d0]"),
        "UpperButtonBar 槽"
    );
    assert!(
        pin_tag(&sl, "S6.52").contains("[edi + 0x400]"),
        "CinematicPanel 槽"
    );
    assert!(
        pin_tag(&sl, "S6.32").contains("[edi + 0x428]"),
        "SimpleConsole 槽"
    );
    assert_eq!(fc::CGAMEUI_UPPER_BUTTON_BAR_OFF, 0x3d0);
    assert_eq!(fc::CGAMEUI_CINEMATIC_PANEL_OFF, 0x400);
    assert_eq!(fc::CGAMEUI_SIMPLE_CONSOLE_OFF, 0x428);
    // 父挂接与布局链（S6.22–S6.25）。
    assert!(pin_tag(&sl, "S6.22").contains("FUN_6f0bd750"), "父挂接填满");
    assert_eq!(fc::PARENT_ATTACH_VA, 0x6f0b_d750);
    assert!(pin_tag(&sl, "S6.23").contains("0x6fb6641c"), "布局链头");
    assert_eq!(fc::LAYOUT_CHAIN_HEAD_VA, 0x6fb6_641c);
    assert_eq!(fc::LAYOUT_CHAIN_COUNT_VA, 0x6fb6_6420);
    assert!(pin_tag(&sl, "S6.24").contains("FUN_6f0bd6b0"), "布局冲刷");
    assert_eq!(fc::LAYOUT_FLUSH_VA, 0x6f0b_d6b0);
    assert!(pin_tag(&sl, "S6.25").contains("FUN_6f0bd280"), "逐帧布局");
    assert_eq!(fc::LAYOUT_PER_FRAME_VA, 0x6f0b_d280);
    // CFramePointRelative（S6.13/S6.14/S6.15）。
    assert!(pin_tag(&sl, "S6.13").contains("0x6f95d470"), "Relative vt");
    assert_eq!(fc::CFRAME_POINT_REL_VT, 0x6f95_d470);
    assert_eq!(fc::CFRAME_POINT_ABS_VT, 0x6f95_d45c);
    assert_eq!(fc::CFRAME_POINT_BASE_VT, 0x6f95_d448);
    assert!(pin_tag(&sl, "S6.14").contains("0x6f0ca6d0"), "X 解析槽");
    assert_eq!(
        fc::CFRAME_POINT_REL_VT_SLOTS,
        [0x6f0c_a580, 0x6f0c_a6d0, 0x6f0c_a7d0, 0x6f0c_a620,]
    );
    // 顶中证否定谳行（S6.57）。
    let line57 = pin_tag(&sl, "S6.57");
    assert!(line57.contains("右上角钉定"), "S6.57 右上角钉定");
    assert!(line57.contains("证否"), "S6.57 顶中证否");
    // 产品「顶中」模型勘正承载（模块注记文本）。
    assert!(
        fc::DEFAULT_LOADER_NO_ANCHOR_NOTE.contains("EV10 定谳闭合"),
        "H6 注记翻面"
    );
    assert!(
        fc::DEFAULT_LOADER_NO_ANCHOR_NOTE.contains("右上角钉定"),
        "H6 注记顶右"
    );
    // 九点解析行为（E5.1 摘要打印值；fixture＝打印臂值推导 rect=[c0=0.05,
    // c1=0.23, c2=0.55, c3=0.93]、offset (0,0)、scale 1.0、flip 0）。
    let el = lines_of(EMU_SUMMARY);
    let line51 = pin(&el, "PASS E5.1");
    let p51 = payload(line51);
    let mut points = Vec::new();
    for tok in p51.split(' ').skip(0) {
        let (id, rest) = tok
            .split_once(":(")
            .unwrap_or_else(|| panic!("E5.1 形 {}", tok));
        let (xv, yv) = rest
            .trim_end_matches(')')
            .split_once(',')
            .unwrap_or_else(|| panic!("E5.1 坐标 {}", rest));
        points.push((hx(id), xv.to_string(), yv.to_string()));
    }
    assert_eq!(points.len(), 9, "E5.1 九点打印");
    let rect = [0.05f32, 0.23, 0.55, 0.93];
    for (id, xs, ys) in &points {
        let got = fc::anchor_point(rect, *id, (0.0, 0.0), 1.0, false)
            .unwrap_or_else(|| panic!("E5.1 id {} 越界", id));
        assert_eq!(format!("{}", got[0]), *xs, "E5.1 id{} x 位型打印", id);
        assert_eq!(format!("{}", got[1]), *ys, "E5.1 id{} y 位型打印", id);
    }
    // 越界 id→缺省臂＝None（缺省值槽＝宿主显式输入域）。
    assert!(
        fc::anchor_point(rect, 9, (0.0, 0.0), 1.0, false).is_none(),
        "id9 越界臂"
    );
    assert_eq!(fc::ANCHOR_DEFAULT_VALUE_VA, 0x6fbb_a120);
    // 翻转归一（S6.21）：翻转＝X (0,c3−c1)／Y (0,c2−c0)。
    let flipped = fc::anchor_point(rect, 0, (0.0, 0.0), 1.0, true).unwrap();
    assert_eq!(flipped[0], 0.0, "翻转 X 臂 (0,…)");
    assert_eq!(flipped[1], 0.55 - 0.05, "翻转 Y 臂 c2−c0");
    let flipped_ur = fc::anchor_point(rect, 2, (0.0, 0.0), 1.0, true).unwrap();
    assert_eq!(flipped_ur[0], 0.93 - 0.23, "翻转 X 右臂 c3−c1");
    // 简报注记（三负结论维持＋定谳闭合指针）。
    assert!(
        pin_tag(&sl, "S6.54").contains("锚原语零站"),
        "栏体带零锚站维持"
    );
}

fn s14_anchor_index_x() -> Vec<u32> {
    fc::ANCHOR_INDEX_X.iter().map(|&b| b as u32).collect()
}

fn s14_anchor_index_y() -> Vec<u32> {
    fc::ANCHOR_INDEX_Y.iter().map(|&b| b as u32).collect()
}

// ═══════════════════════ C-EV10-6 255B 无字符串复核（S7；零行为） ═══════════════════════

#[test]
fn ev10_string_free_recheck() {
    let sl = lines_of(STATIC_SUMMARY);
    // 直方图与末字节（S7.1；产品 LOOKUP_HISTOGRAM 同读数）。
    let line71 = pin_tag(&sl, "S7.1");
    assert!(line71.contains("{0:1,1:2,2:1,3:251}"), "S7.1 直方图");
    assert_eq!(
        pc::LOOKUP_HISTOGRAM,
        [(3, 251usize), (1, 2), (0, 1), (2, 1)]
    );
    assert!(line71.contains("0x6f366950"), "下函数序言站");
    assert_eq!(pc::EV10_NEXT_PROLOGUE_SITE, 0x6f36_6950);
    // 全镜像 dword 引用各恰 1（S7.2）。
    let line72 = pin_tag(&sl, "S7.2");
    assert!(line72.contains("'0x6f366435'"), "表读站引用");
    assert!(line72.contains("'0x6f36643c'"), "跳表引用站引用");
    assert_eq!(pc::EV10_TABLE_REF_SITE, 0x6f36_6435);
    assert_eq!(pc::EV10_JUMP_TABLE_REF_SITE, 0x6f36_643c);
    // 宿主真体与数据区引用（S7.3/S7.5）。
    assert!(
        pin_tag(&sl, "S7.3").contains("1191 条 ret 0x14"),
        "宿主真体"
    );
    assert_eq!(pc::TRUE_BODY_INSTR, 1191);
    let line75 = pin_tag(&sl, "S7.5");
    assert!(line75.contains("data_refs=29"), "数据区 29");
    assert!(line75.contains("str_refs=[]"), "零字符串引用");
    assert_eq!(pc::EV10_HOST_DATA_REFS, 29);
    // 跳表四项全落真体（S7.4）。
    let line74 = pin_tag(&sl, "S7.4");
    let jts: Vec<u32> = payload(line74).split(' ').map(hx).collect();
    assert_eq!(jts, pc::JUMP_TABLE.to_vec(), "S7.4 跳表四项");
    // 产品注记承载（零行为登记面）。
    assert!(
        pc::EV10_STRING_FREE_NOTE.contains("选择子→查询臂映射表"),
        "机制名维持"
    );
    assert!(pc::EV10_STRING_FREE_NOTE.contains("255B"), "255B extent");
    assert_eq!(pc::LOOKUP_TABLE_RANGE, (0x6f36_6850, 0x6f36_694f));
    assert_eq!(pc::TABLE_LAST_BYTE, 0x02);
    assert_eq!(pc::TABLE_LAST_BYTE_ADDR, 0x6f36_694e);
}
