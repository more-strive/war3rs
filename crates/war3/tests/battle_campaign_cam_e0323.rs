//! E-0323 增补 CAM-EV2 未决②③定谳消费验收（CAMPAIGN-W 纯消费写码窗 R229，
//! 对局线——零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0323.md`「增补 CAM-EV2」（battle 台账 R226，
//! 2301aa1d）⑴–⑹；预期值一律机械解析/机械转录（不手抄不取自产品输出）：
//! - `evidence/summaries/e0323-cam-ev2-static.txt`（sha256 钉值，PASS=91）
//!   [A] native 门序／[B] Storm!578 键名构造链＋六串钉／[C] 节名/版本戳/
//!   落盘门链／[D] INI 值解析／[E] 模式机/活动槽/相机取站／[F] 槽协议记录机
//!   ＋包装号全表／[G] 回调体/载体 disp/FARZ 近门／[H] 采样族锚；
//! - `evidence/summaries/e0323-cam-ev2-emu.txt`（sha256 钉值，PASS=16）
//!   V1 Button 键六向量／V2 回退支 36B 透传两向量／V3 位置管线 (100,200,312.5)
//!   ＋零偏置＋写回捕获＋幂等；
//! - 探针 `evidence/parsers/probe_e0323_cam_ev2_{static,emu}.py`＝模型来源；
//! - 产品消费面＝`glue::campaign`（键空间常量/构造器＋`%s_%s` CAM-EV2 ⑸
//!   定性勘正）＋`glue::campaign_profile`（节对象/存储单例/上下文门/读写核/
//!   落盘门链/值解析）＋`camstate::cinematic`（槽协议/模式机/回调体/装载链）。
//! 声明：钉值机械引用／模型逐句转录；消费窗零 REA job。全量未跑（多窗口令
//! 2026-12-05）——本套件为定向套件。轴角矩阵数值面＝UNPROVEN（档头 ④），
//! 装载链测试只断站序与通道一致性，不断矩阵数值。

mod common;

use std::path::Path;

use common::sha256;
use war3::camstate::{
    cinematic_orientation_callback, cinematic_position_callback, farz_near_gate,
    load_cinematic_camera, register_cinematic_providers, register_normal_providers,
    set_camera_mode, CameraModeOutcome, CinematicCameraState, CinematicLoadError,
    CinematicModelAsset, SceneDomainRead, SceneProvider, SceneSlotContainer, SLOT_WRAPPER_NUMBERS,
    SOURCE_NOISE_PRIORITY,
};
use war3::glue::campaign::{
    campaign_button_key, campaign_version_section, custom_campaign_profile_path,
    custom_campaign_progress_key, CAMPAIGN_BUTTON_KEY_PREFIX, CAMPAIGN_PROFILE_STAMP_KEY,
    CAMPAIGN_PROFILE_STAMP_SECTION, CAMPAIGN_VERSION_SECTION_PREFIX, CUSTOM_CAMPAIGN_PROFILE_EXT,
};
use war3::glue::campaign_profile::{parse_profile_value, CampaignContext, CampaignProfilesStore};

const SUMMARY_STATIC: &str = "evidence/summaries/e0323-cam-ev2-static.txt";
const SUMMARY_EMU: &str = "evidence/summaries/e0323-cam-ev2-emu.txt";
const SHA_SUMMARY_STATIC: &str = "e9551e92a365ed3f2ac6446dbc463e05401b7cbe4dbe78b83983c846bc8e1fee";
const SHA_SUMMARY_EMU: &str = "2a371e1ce40b8a8578294188d087fc6970849595bdffa28a49366a27028f183f";
const SRC_CINEMATIC: &str = "crates/war3/src/camstate/cinematic.rs";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn sha256_lf_hex(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    sha256(&lf).iter().map(|b| format!("{b:02x}")).collect()
}

fn evidence_text(rel: &str) -> String {
    String::from_utf8(read_evidence(rel)).unwrap()
}

// ===== 回调替身域（emu V2/V3 替身表逐条转录：定值目标/恒等投影/zoffset 定值/
// 写捕获——CAM-EV2 执行台「替身：6f03b720 定值目标/6f341a70 恒等/6f03adf0
// zoffset=12.5/6f03b630 捕获」）=====

struct StubDomain {
    target: [f32; 3],
    locked_pos: [f32; 3],
    zoffset: f32,
    handle_ok: bool,
    sprite_orient: [f32; 9],
    writes: Vec<[f32; 3]>,
}

impl StubDomain {
    fn v3() -> Self {
        Self {
            target: [100.0, 200.0, 300.0],
            locked_pos: [10.0, 20.0, 30.0],
            zoffset: 12.5,
            handle_ok: false,
            sprite_orient: [1.0; 9],
            writes: Vec::new(),
        }
    }
}

impl SceneDomainRead for StubDomain {
    fn tween_target(&mut self, out: &mut [f32; 3]) {
        *out = self.target;
    }
    fn locked_unit_position(&mut self, out: &mut [f32; 3]) {
        *out = self.locked_pos;
    }
    fn project_bounds(&mut self, _p: &mut [f32; 3]) {}
    fn read_zoffset(&mut self) -> f32 {
        self.zoffset
    }
    fn validate_handle(&mut self, _h: u32) -> bool {
        self.handle_ok
    }
    fn unit_sprite_orientation(&mut self, out: &mut [f32; 9]) {
        *out = self.sprite_orient;
    }
    fn write_target_back(&mut self, p: &[f32; 3]) {
        self.writes.push(*p);
    }
}

struct StubAssets {
    fail_take: bool,
    released: Vec<u32>,
}

impl CinematicModelAsset for StubAssets {
    fn load_model(
        &mut self,
        _m: &str,
        _s: war3::camstate::SpriteKind,
    ) -> Result<u32, CinematicLoadError> {
        Ok(0x111)
    }
    fn take_camera_object(&mut self, _model: u32, _idx: u32) -> Result<u32, CinematicLoadError> {
        if self.fail_take {
            Err(CinematicLoadError::CameraObjectUnavailable)
        } else {
            Ok(0x222)
        }
    }
    fn release_scene_obj(&mut self, obj: u32) {
        self.released.push(obj);
    }
}

// ===== 证据身份与摘要钉值行（消费前复读） =====

#[test]
fn evidence_identity_pins() {
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_STATIC)),
        SHA_SUMMARY_STATIC
    );
    assert_eq!(sha256_lf_hex(&read_evidence(SUMMARY_EMU)), SHA_SUMMARY_EMU);
    let stat = evidence_text(SUMMARY_STATIC);
    let emu = evidence_text(SUMMARY_EMU);
    assert!(stat.contains("[Summary] PASS=91 FAIL=0"), "static 91/91");
    assert!(emu.contains("[Summary] PASS=16 FAIL=0"), "emu 16/16");
    // 身份钉值行（static [0]）：双 DLL sha256 与体量。
    assert!(
        stat.contains("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "Game.dll sha256 行"
    );
    assert!(
        stat.contains("f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"),
        "Storm.dll sha256 行"
    );
    assert!(stat.contains("13187048 B"), "Game.dll 体量行");
    assert!(stat.contains("334312 B"), "Storm.dll 体量行");
}

// ===== ③[B] 键名构造：Button%02d（emu V1 六向量机械摘） =====

#[test]
fn campaign_button_key_v1_vectors() {
    let stat = evidence_text(SUMMARY_STATIC);
    let emu = evidence_text(SUMMARY_EMU);
    // 摘要钉值行复读：fmt 串与六串（static [B]）。
    assert!(stat.contains("= '%s%02d'"), "串 %s%02d 行");
    assert!(stat.contains("= 'Button'"), "串 Button 行");
    assert!(stat.contains("Storm.dll!#578 IAT"), "#578 IAT 行");
    // emu V1 六向量（got 机械摘）。
    assert!(emu.contains("idx=0 — got='Button00'"), "V1 idx=0");
    assert!(emu.contains("idx=1 — got='Button01'"), "V1 idx=1");
    assert!(emu.contains("idx=7 — got='Button07'"), "V1 idx=7");
    assert!(emu.contains("idx=42 — got='Button42'"), "V1 idx=42");
    assert!(emu.contains("idx=99 — got='Button99'"), "V1 idx=99");
    assert!(emu.contains("idx=100 — got='Button100'"), "V1 idx=100");
    // 产品构造器逐向量对拍。
    assert_eq!(campaign_button_key(0), "Button00");
    assert_eq!(campaign_button_key(1), "Button01");
    assert_eq!(campaign_button_key(7), "Button07");
    assert_eq!(campaign_button_key(42), "Button42");
    assert_eq!(campaign_button_key(99), "Button99");
    assert_eq!(campaign_button_key(100), "Button100");
    assert_eq!(CAMPAIGN_BUTTON_KEY_PREFIX, "Button");
}

// ===== ③[C] 节名/落盘路径/版本戳常量 =====

#[test]
fn campaign_version_section_and_paths() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：节名构造体与四串。
    assert!(stat.contains("push '%s%06d'"), "FUN_6f229760 节名构造行");
    assert!(stat.contains("= 'Version'"), "串 Version 行");
    assert!(stat.contains("= 'Mojo'"), "串 Mojo 行");
    assert!(stat.contains("= 'Jojo'"), "串 Jojo 行");
    assert!(stat.contains("= '.w3p'"), "串 .w3p 行");
    assert!(stat.contains("= '%s_%s'"), "串 %s_%s 行");
    // 节名构造（非负版本＝%06d 最小宽度机械语义）。
    assert_eq!(campaign_version_section(0), "Version000000");
    assert_eq!(campaign_version_section(42), "Version000042");
    assert_eq!(campaign_version_section(123456), "Version123456");
    assert_eq!(CAMPAIGN_VERSION_SECTION_PREFIX, "Version");
    // 版本戳常量（FUN_6f22ee10 站钉值行复读）。
    assert!(
        stat.contains("EDX=0x6f96fcb0 'Mojo'"),
        "FUN_6f22ee10 版本戳行"
    );
    assert_eq!(CAMPAIGN_PROFILE_STAMP_SECTION, "Mojo");
    assert_eq!(CAMPAIGN_PROFILE_STAMP_KEY, "Jojo");
    // 独立档案路径（FUN_6f214990：<档案目录>\<w3n 主干>.w3p）。
    assert_eq!(
        custom_campaign_profile_path("Save\\Profile1", "D:\\Maps\\Chapters.w3n"),
        "Save\\Profile1\\Chapters.w3p"
    );
    assert_eq!(CUSTOM_CAMPAIGN_PROFILE_EXT, ".w3p");
    // %s_%s 内存键定性勘正后行为不变（E-0329 语义对合）。
    assert_eq!(
        custom_campaign_progress_key("Thrall", "D:\\Maps\\Chapters.w3n"),
        "Thrall_Chapters"
    );
}

// ===== ③[A][D] 上下文门＋读核/写核/值解析 =====

#[test]
fn campaign_button_visibility_gate_and_rw() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：native 门序＋bool 化＋值解析。
    assert!(stat.contains("Get native 0x6f1e1ea0"), "Get native 门序行");
    assert!(stat.contains("Set native 0x6f1f4920"), "Set native 门序行");
    assert!(stat.contains("neg sbb neg"), "FUN_6f214440 bool 化行");
    assert!(stat.contains("调 FUN_6f1897b0/FUN_6f18ac30"), "键值链行");
    // 值解析 strtol base 0（FUN_6f18ac30 可达支；引号支＝字节序未钉拒绝）。
    assert_eq!(parse_profile_value("1"), Some(1));
    assert_eq!(parse_profile_value("0"), Some(0));
    assert_eq!(parse_profile_value(" 42"), Some(42));
    assert_eq!(parse_profile_value("0x1F"), Some(31));
    assert_eq!(parse_profile_value("017"), Some(15));
    assert_eq!(parse_profile_value("garbage"), Some(0));
    assert_eq!(parse_profile_value("'ABCD'"), None);
    // 门序：无上下文 Get 返 false（返 0）、Set 静默（节对象不惰建）。
    let mut ctx = CampaignContext {
        context_flag: false,
        profiles: CampaignProfilesStore::default(),
        profile_name: "Thrall".into(),
        w3n_stem_name: "Chapters".into(),
        profile_dir: String::new(),
    };
    assert!(!ctx.get_button_visible(0), "门断 Get=false");
    ctx.set_button_visible(0, true);
    assert!(
        ctx.profiles.section("Thrall_Chapters").is_none(),
        "门断 Set 静默（无节对象）"
    );
    // 开门后：惰建节对象（FUN_6f200170 初值形：版本 −1）→写→读往返＋bool 化。
    ctx.context_flag = true;
    assert!(!ctx.get_button_visible(3), "惰建后键缺失=false");
    let sec = ctx.profiles.section("Thrall_Chapters").unwrap();
    assert_eq!(sec.version, -1, "FUN_6f200170 初值 −1");
    assert_eq!(sec.memory_key, "Thrall_Chapters", "+0x100 键名拷贝");
    ctx.set_button_visible(3, true);
    assert!(ctx.get_button_visible(3), "写后读 true");
    ctx.set_button_visible(3, false);
    assert!(!ctx.get_button_visible(3), "清后读 false（bool 化 ≠0）");
    ctx.set_button_visible(7, true);
    assert!(ctx.get_button_visible(7), "键 3 与键 7 独立");
    // 写核落位形状：节名=campaign_version_section(version)、键=campaign_button_key(idx)、
    // 值="%d" 格式化（FUN_6f18b2d0 写格式行）。
    assert!(stat.contains("写格式＝'%d'"), "FUN_6f18b2d0 写格式行");
    let sec = ctx.profiles.section("Thrall_Chapters").unwrap();
    let sec_name = campaign_version_section(sec.version);
    let v = sec.doc.get_string(&sec_name, &campaign_button_key(7));
    assert_eq!(v, Some("1"), "写核 %d 值落位");
}

// ===== ③落盘门链：版本戳 [Mojo][Jojo]＋磁盘门＋路径（FUN_6f229530 链） =====

#[test]
fn campaign_profile_save_chain() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：落盘门链站窗。
    assert!(stat.contains("call 0x6f22ee10"), "落盘门链版本戳站行");
    assert!(stat.contains("call 0x6f156870"), "落盘门链空间门站行");
    assert!(stat.contains("call 0x6f214990"), "落盘门链路径建站行");
    // 临时目录（TEMP 子目录——写盘门在盘根浅层的拦截口径在档）。
    let dir = std::env::temp_dir().join("war3rs_campaign_w_e0323");
    std::fs::create_dir_all(&dir).unwrap();
    let mut ctx = CampaignContext {
        context_flag: true,
        profiles: CampaignProfilesStore::default(),
        profile_name: "Thrall".into(),
        w3n_stem_name: "Chapters".into(),
        profile_dir: dir.to_string_lossy().into_owned(),
    };
    ctx.set_button_visible(0, true);
    ctx.set_button_visible(1, true);
    // 磁盘空间门：不足 → PROFILE_NEEDDISKSPACE（FUN_6f156870 门）。
    let err = ctx.save_active_section(6, 0).unwrap_err();
    match err {
        war3::glue::campaign_profile::ProfileWriteError::NeedDiskSpace(k) => {
            assert_eq!(k, "PROFILE_NEEDDISKSPACE");
        }
        other => panic!("expect NeedDiskSpace, got {other:?}"),
    }
    // 空间充足：落盘＝<档案目录>\<w3n 主干>.w3p，版本戳先行。
    let (path, len) = ctx.save_active_section(6, 1 << 20).unwrap();
    let expect_path = custom_campaign_profile_path(&ctx.profile_dir, "Chapters.w3n");
    assert_eq!(path, expect_path, "FUN_6f214990 路径形");
    assert!(len > 0);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("[Mojo]\nJojo=6\n"), "版本戳节/键/值");
    let sec = ctx.profiles.section("Thrall_Chapters").unwrap();
    let sec_name = campaign_version_section(sec.version);
    assert!(
        text.contains(&format!("[{sec_name}]\nButton00=1\n")),
        "Button 键节/值落盘形"
    );
    // 清理（本任务可再生中间件）。
    std::fs::remove_file(&path).ok();
    std::fs::remove_dir(&dir).ok();
}

// ===== ②[F] 槽协议记录机（static [F] 钉值域） =====

#[test]
fn cinematic_slot_protocol() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：包装号全表＋注册核＋读门。
    assert!(
        stat.contains("ec00=1/ebe0=2/ecb0=3/eb80=4/eb40=5/edb0=5/ed70=6"),
        "包装号全表行"
    );
    assert_eq!(SLOT_WRAPPER_NUMBERS.len(), 7);
    assert_eq!(SLOT_WRAPPER_NUMBERS[2], (0x6f18_ecb0, 3));
    assert_eq!(SLOT_WRAPPER_NUMBERS[6], (0x6f18_ed70, 6));
    assert!(stat.contains("FUN_6f18ecd0"), "注册核行");
    assert!(stat.contains("flags [esi+0xd]&4"), "槽读已注册门行");
    // 未注册读＝None（已注册门 flags bit2）。
    let mut slots = SceneSlotContainer::default();
    let mut d = StubDomain::v3();
    let cam = CinematicCameraState::new(0x40);
    assert_eq!(slots.read_position(&cam, &mut d), None, "未注册拒读");
    assert_eq!(slots.read_orientation(&cam, &mut d), None, "未注册拒读");
    // 注册置 flags|0x4；读通道＝已注册门→有提供者→回调刷缓存（bit1 分派承载）
    // ——CinematicPosition 分派走 V3 解锁支（替身域定值：目标+0 zoffset）。
    slots.register(
        war3::camstate::SCENE_SLOT_POSITION,
        SceneProvider::CinematicPosition,
        0.0,
    );
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].flags & 0x4,
        0x4,
        "注册核 flags|=4"
    );
    assert_eq!(
        slots.read_position(&cam, &mut d),
        Some([100.0, 200.0, 312.5]),
        "槽 3 分派读＝V3 回调刷缓存"
    );
    // 掩码混合写两极形（FUN_6f18ec20；mask=0 全替换＝装载链调用形）。
    slots.write_position([7.0, 8.0, 9.0]);
    slots.write_position_masked([100.0, 200.0, 300.0], 0);
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].cache_pos,
        [100.0, 200.0, 300.0],
        "mask=0 全替换"
    );
    slots.write_position_masked([1.0, 2.0, 3.0], 0b111);
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].cache_pos,
        [100.0, 200.0, 300.0],
        "mask 全 1 全保留"
    );
    // 槽 6 标量写（FUN_6f18ed50 通道）。
    slots.write_scalar(100.0);
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_SCALAR].cache_scalar,
        100.0
    );
    // 清站形（provider=None、优先级 0）。
    slots.clear_station(war3::camstate::SCENE_SLOT_POSITION);
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].provider,
        SceneProvider::None
    );
}

// ===== ②[E][G] 模式机＋提供者注册站表 =====

#[test]
fn cinematic_mode_machine_and_providers() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：模式机/常态注册/电影注册/优先级/载体 disp。
    assert!(stat.contains("FUN_6f347330"), "模式机行");
    assert!(
        stat.contains("cmp eax,[esi+0x38] @0x6f347339"),
        "模式域 [esi+0x38] 行"
    );
    assert!(stat.contains("ed70×7"), "常态/电影注册 ed70×7 站行");
    assert!(
        stat.contains("0xbf800000 @0x6f346966"),
        "源噪声优先级 −1.0f 行"
    );
    assert!(
        stat.contains("+0x174/+0xfc/+0x12c/+0x144/+0x18c/+0x15c"),
        "字段载体 disp 行"
    );
    // 独立站表断言（新容器）：电影注册＝清站（槽 3×3＋槽 6×7）＋位置槽 3＋
    // 朝向槽 4（static [G] ecb0×3/ed70×7/eb80×1 站计窗）。
    let mut movie = SceneSlotContainer::default();
    register_cinematic_providers(&mut movie);
    assert_eq!(
        movie.slots[war3::camstate::SCENE_SLOT_POSITION].provider,
        SceneProvider::CinematicPosition
    );
    assert_eq!(
        movie.slots[war3::camstate::SCENE_SLOT_ORIENTATION].provider,
        SceneProvider::CinematicOrientation
    );
    let movie_chain3 = movie
        .chain_order
        .iter()
        .filter(|&&(s, _)| s == war3::camstate::SCENE_SLOT_POSITION)
        .count();
    assert_eq!(movie_chain3, 4, "槽 3 站序＝清站 3＋注册 1");
    // 常态注册（新容器）：槽 3＝Tick＋源噪声；槽 6＝载体 6＋FARZ 1。
    let mut normal = SceneSlotContainer::default();
    register_normal_providers(&mut normal);
    let normal_chain6 = normal
        .chain_order
        .iter()
        .filter(|&&(s, _)| s == war3::camstate::SCENE_SLOT_SCALAR)
        .count();
    assert_eq!(normal_chain6, 7, "常态槽 6＝载体 6＋FARZ 1（ed70×7 站窗）");
    assert_eq!(
        normal.slots[war3::camstate::SCENE_SLOT_POSITION].provider,
        SceneProvider::NormalSourceNoise,
        "常态槽 3 活跃 provider＝末注册源噪声站（Tick 先注册在审计序）"
    );
    // 模式机：等值早退。
    let mut cam = CinematicCameraState::new(0x40);
    cam.mode = 1;
    let mut slots = SceneSlotContainer::default();
    let mut assets = StubAssets {
        fail_take: false,
        released: Vec::new(),
    };
    assert_eq!(
        set_camera_mode(&mut cam, &mut slots, &mut assets, 1),
        CameraModeOutcome::Unchanged,
        "等值早退"
    );
    // 1→电影注册：槽 3=位置回调＋槽 4=朝向回调（FUN_6f341d10/FUN_6f341c70）。
    cam.mode = 0;
    assert_eq!(
        set_camera_mode(&mut cam, &mut slots, &mut assets, 1),
        CameraModeOutcome::CinematicRegistered
    );
    assert_eq!(cam.mode, 1);
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].provider,
        SceneProvider::CinematicPosition,
        "电影槽 3＝FUN_6f341d10"
    );
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_ORIENTATION].provider,
        SceneProvider::CinematicOrientation,
        "电影槽 4＝FUN_6f341c70"
    );
    // 0→常态恢复：旧场景对象（≠默认）释放＋+0x34=+0x40＋常态注册。
    cam.active_scene_obj = Some(0x77);
    assert_eq!(
        set_camera_mode(&mut cam, &mut slots, &mut assets, 0),
        CameraModeOutcome::NormalRestored
    );
    assert_eq!(cam.active_scene_obj, Some(0x40), "+0x34=+0x40 默认恢复");
    assert_eq!(assets.released, vec![0x77], "旧场景对象释放");
    // 常态槽 3 活跃 provider＝末注册源噪声站（Tick 先注册在审计序；每槽一
    // record 直译承载——cinematic.rs 档头结构注记）。
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].provider,
        SceneProvider::NormalSourceNoise,
        "常态槽 3＝Tick＋源噪声站（活跃＝末注册）"
    );
    assert!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION]
            .priority
            .to_bits()
            == 0xbf80_0000,
        "源噪声优先级 −1.0f（0xbf800000）"
    );
    // Tick 站（优先级 0）在审计序（FUN_6f342020 先注册）；源噪声站（槽 3，
    // 优先级 −1.0f 位形）在链。
    assert_eq!(SOURCE_NOISE_PRIORITY.to_bits(), 0xbf80_0000);
    assert!(
        slots
            .chain_order
            .iter()
            .any(|&(s, p)| s == war3::camstate::SCENE_SLOT_POSITION && p == 0.0),
        "Tick 站（优先级 0）在审计序"
    );
    assert!(
        slots
            .chain_order
            .iter()
            .any(|&(s, p)| s == war3::camstate::SCENE_SLOT_POSITION && p.to_bits() == 0xbf80_0000),
        "源噪声站（槽 3，优先级 −1.0f）在链"
    );
    // 常态槽 6：字段载体 ×6（disp 表逐位）＋FARZ 近门（同槽活跃 provider=
    // 末注册 FARZ——档头结构注记）；审计序＝电影清站 7 站＋常态注册 7 站。
    assert_eq!(
        war3::camstate::NORMAL_FIELD_CARRIER_OFFSETS,
        [0x174, 0x0fc, 0x12c, 0x144, 0x18c, 0x15c],
        "载体 disp 表逐位"
    );
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_SCALAR].provider,
        SceneProvider::NormalFarzNearGate,
        "常态槽 6 活跃 provider＝末注册 FARZ 近门"
    );
    let scalar_chain = slots
        .chain_order
        .iter()
        .filter(|&&(s, _)| s == war3::camstate::SCENE_SLOT_SCALAR)
        .count();
    assert_eq!(scalar_chain, 14, "槽 6 审计序＝电影清站 7＋常态注册 7");
    // 其他模式值＝写回无注册臂（静态窗只钉 1/0,2 两支——审计承载）。
    assert_eq!(
        set_camera_mode(&mut cam, &mut slots, &mut assets, 9),
        CameraModeOutcome::WrittenNoRegistration
    );
    assert_eq!(cam.mode, 9);
    // 尾站重申审计计数（FUN_6f34f3a0＋FUN_6f0a2570 每次切模重申）。
    assert!(cam.mode_reassert_count >= 3, "尾站重申计数");
}

// ===== ②[G] FARZ 近门（FUN_6f341ea0） =====

#[test]
fn cinematic_farz_near_gate() {
    let stat = evidence_text(SUMMARY_STATIC);
    assert!(stat.contains("FUN_6f341ea0"), "FARZ 近门行");
    // farz < nearz+0.01 → nearz+0.01；否则透传。
    assert_eq!(farz_near_gate(100.0, 5000.0), 5000.01, "抬升至 nearz+0.01");
    assert_eq!(farz_near_gate(6000.0, 5000.0), 6000.0, "充足透传");
}

// ===== ②V3 位置回调真字节（emu V3 机械摘） =====

#[test]
fn cinematic_position_callback_v3_vectors() {
    let emu = evidence_text(SUMMARY_EMU);
    // 摘要向量行复读。
    assert!(
        emu.contains("got=[100.0, 200.0, 312.5] exp=(100.0, 200.0, 312.5)"),
        "V3 位置管线向量行"
    );
    assert!(
        emu.contains("解锁时 +0x50..0x58 偏移未施加"),
        "V3 偏移未施加行"
    );
    assert!(emu.contains("cap=[[100.0, 200.0, 312.5]]"), "V3 写捕获行");
    assert!(emu.contains("第二次调用幂等"), "V3 幂等行");
    // 解锁支（V3 钉域）：替身域定值——目标(100,200,300)＋zoffset 12.5。
    let cam = CinematicCameraState::new(0x40);
    let mut d = StubDomain::v3();
    let got = cinematic_position_callback(&cam, &mut d).expect("V3 =0 支");
    assert_eq!(got, [100.0, 200.0, 312.5], "V3 管线向量");
    assert_eq!(d.writes, vec![[100.0, 200.0, 312.5]], "V3 写捕获＝出参一致");
    let got2 = cinematic_position_callback(&cam, &mut d).expect("幂等二调");
    assert_eq!(
        got2,
        [100.0, 200.0, 312.5],
        "V3 第二次幂等（替身定值域逐位同）"
    );
    // 解锁时 +0x50..+0x58 偏移未施加（V3 否定面）：即使偏移非零也不进解锁管线。
    let mut cam_off = CinematicCameraState::new(0x40);
    cam_off.controller_offset = [5.0, 6.0, 7.0];
    let mut d2 = StubDomain::v3();
    assert_eq!(
        cinematic_position_callback(&cam_off, &mut d2).unwrap(),
        [100.0, 200.0, 312.5],
        "解锁支不施加偏移（V3）"
    );
    // 锁定支（形状承载）：+0x44≠0∧校验过 → FUN_6f666d50 位置＋偏移施加。
    let mut cam_lock = CinematicCameraState::new(0x40);
    cam_lock.locked_unit = 0x777;
    cam_lock.controller_offset = [5.0, 6.0, 7.0];
    let mut d3 = StubDomain::v3();
    d3.handle_ok = true;
    let got_lock = cinematic_position_callback(&cam_lock, &mut d3).expect("=0 支");
    assert_eq!(got_lock[0], 15.0, "锁定支 x 偏移施加");
    assert_eq!(got_lock[1], 26.0, "锁定支 y 偏移施加");
    assert_eq!(
        got_lock[2], 49.5,
        "锁定支 z 偏移＋=0 支 z+=载体读（模型合流承载）"
    );
    // [cam+0x1cc]=1（pan-z 激活）支＝emu 未跑结构化 Pending：不写回、返回 None。
    let mut cam_pz = CinematicCameraState::new(0x40);
    cam_pz.pan_with_z_active = true;
    let mut d4 = StubDomain::v3();
    assert_eq!(
        cinematic_position_callback(&cam_pz, &mut d4),
        None,
        "pan-z 支结构化 Pending"
    );
    assert!(d4.writes.is_empty(), "pan-z 支不写回");
}

// ===== ②V2 朝向回调真字节（emu V2 机械摘：回退支 36B 透传两向量） =====

#[test]
fn cinematic_orientation_callback_v2_vectors() {
    let emu = evidence_text(SUMMARY_EMU);
    // 摘要向量行复读（got 机械摘）。
    assert!(
        emu.contains("got=[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]"),
        "V2 单位矩阵向量行"
    );
    assert!(
        emu.contains("got=[0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]"),
        "V2 Rz90 行主序向量行"
    );
    // 回退支第一向量：cam+0x60..0x80＝单位矩阵逐字节透传。
    let mut cam = CinematicCameraState::new(0x40);
    cam.orientation_matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut d = StubDomain::v3();
    assert_eq!(
        cinematic_orientation_callback(&cam, &mut d),
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        "V2 回退支单位矩阵透传"
    );
    // 回退支第二向量：Rz 90° 行主序 9 float 原样透传。
    cam.orientation_matrix = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    assert_eq!(
        cinematic_orientation_callback(&cam, &mut d),
        [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        "V2 回退支 Rz90 透传"
    );
    // 锁定支（+0x44≠0∧校验∧+0x48）＝单位精灵槽 4 读注入形状。
    cam.locked_unit = 0x777;
    cam.orient_follow = true;
    d.handle_ok = true;
    d.sprite_orient = [9.0; 9];
    assert_eq!(
        cinematic_orientation_callback(&cam, &mut d),
        [9.0; 9],
        "锁定支注入形状"
    );
    // +0x48=0（不跟随）→ 回退。
    cam.orient_follow = false;
    assert_eq!(
        cinematic_orientation_callback(&cam, &mut d),
        [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        "不跟随回退透传"
    );
}

// ===== ②[E] 装载链站序（FUN_6f345f40 13 站；static [E] 钉值行） =====

#[test]
fn cinematic_load_chain_stations() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：装载链体窗/100.0f 站/模式机站/活动槽站。
    assert!(
        stat.contains("FUN_6f345f40 体窗 13 调用站齐"),
        "装载链 13 站行"
    );
    assert!(stat.contains("0x42c80000"), "装载链 100.0f 站行");
    assert!(
        stat.contains("mov ecx,[esi+0x140] @0x6f0a2576"),
        "活动相机槽 [CGameUI+0x140] 行"
    );
    // 正常链：站序全置位＋槽 6=100.0＋槽 4 缓存=cam+0x60 通道一致＋模式机 1。
    let mut cam = CinematicCameraState::new(0x40);
    let mut slots = SceneSlotContainer::default();
    let mut ui_slot: Option<u32> = None;
    let mut assets = StubAssets {
        fail_take: false,
        released: Vec::new(),
    };
    let st = load_cinematic_camera(
        &mut cam,
        &mut slots,
        &mut ui_slot,
        "Env\\Cinematics\\Intro.mdlx",
        0,
        1.5708,
        [10.0, 20.0, 30.0],
        &mut assets,
    )
    .expect("正常链");
    assert!(st.model_loaded, "①建精灵＋装载");
    assert!(st.camera_object_taken, "②取相机对象");
    assert!(st.active_slot_swapped, "③活动相机＋[CGameUI+0x140] 槽");
    assert!(st.slot6_scalar_written, "④槽 6 标量写");
    assert!(st.slot3_masked_written, "④槽 3 掩码混合写");
    assert!(st.slot4_orientation_written, "④槽 4 朝向写");
    assert!(st.mode_switched, "⑤模式机 1");
    assert_eq!(cam.mode, 1, "模式机写回");
    assert_eq!(cam.active_scene_obj, Some(0x222), "+0x34＝相机对象");
    assert_eq!(ui_slot, Some(0x222), "[CGameUI+0x140]＝相机对象");
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_SCALAR].cache_scalar,
        100.0,
        "槽 6 标量 0x42c80000"
    );
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_POSITION].cache_pos,
        [10.0, 20.0, 30.0],
        "槽 3 掩码混合写（mask=0 全替换）"
    );
    // 槽 4 通道一致性：槽 4 缓存＝cam+0x60 透传（FUN_6f18eb60(cam+0x60) 站形；
    // 矩阵数值面＝UNPROVEN 档头 ④，只断通道同源不断值）。
    assert_eq!(
        slots.slots[war3::camstate::SCENE_SLOT_ORIENTATION].cache_orient,
        cam.orientation_matrix,
        "槽 4 缓存＝cam+0x60 同源"
    );
    // 失败支（FUN_6f185810 返 0）：释放＋清理＋Err，站序中断。
    let mut cam2 = CinematicCameraState::new(0x40);
    let mut slots2 = SceneSlotContainer::default();
    let mut ui2: Option<u32> = None;
    let mut assets2 = StubAssets {
        fail_take: true,
        released: Vec::new(),
    };
    let err = load_cinematic_camera(
        &mut cam2,
        &mut slots2,
        &mut ui2,
        "bad",
        0,
        0.0,
        [0.0; 3],
        &mut assets2,
    )
    .unwrap_err();
    assert_eq!(err, CinematicLoadError::CameraObjectUnavailable);
    assert_eq!(assets2.released, vec![0x111], "失败支释放精灵");
    assert_eq!(cam2.mode, 0, "失败支不切模");
    assert_eq!(cam2.active_scene_obj, None, "失败支不换活动相机");
    assert_eq!(ui2, None, "失败支不动 [CGameUI+0x140]");
}

// ===== ②⑹ CAMS 形状锚＋沿留登记红线（源码红线断言，HUD-W 先例） =====

#[test]
fn cams_scene_anchor_and_pending_redlines() {
    let stat = evidence_text(SUMMARY_STATIC);
    // 摘要钉值行复读：键轨段名与采样族锚（E-0302/E-0332 引用不重证）。
    assert!(stat.contains("0x6f77aad0"), "vec3 采样族锚行");
    assert!(stat.contains("0x6f77a940 22"), "标量采样 22 函数行");
    assert_eq!(
        war3::camstate::cams_scene_camera::KEY_TRACKS,
        ["KCTR", "KTTR", "KCRL", "KCVS"],
        "CAMS 键轨段 4CC 名"
    );
    assert_eq!(war3::camstate::cams_scene_camera::POS_OFFSET, 0x50);
    assert_eq!(war3::camstate::cams_scene_camera::TARGET_OFFSET, 0x98);
    // 源码红线：沿留登记面在源（沿留㊀ 采样站/㊁ 视图归属/㊂ 业务名/㊃ 噪声域）。
    let src = String::from_utf8(read_evidence(SRC_CINEMATIC)).unwrap();
    assert!(src.contains("沿留㊀"), "cinematic.rs 沿留㊀ 登记在源");
    assert!(src.contains("沿留㊁"), "cinematic.rs 沿留㊁ 登记在源");
    assert!(src.contains("沿留㊂"), "cinematic.rs 沿留㊂ 登记在源");
    assert!(src.contains("沿留㊃"), "cinematic.rs 沿留㊃ 登记在源");
    assert!(
        src.contains("UNPROVEN"),
        "cinematic.rs UNPROVEN 边界声明在源"
    );
    let _ = stat;
}
