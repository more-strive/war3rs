//! E-0308 英雄常量供给接线验收（HEROMISC-W 消费窗，2026-12-09；对局台账 R205）。
//!
//! 权威面＝`docs/evidence/e0308.md` Q2（常量来源与查询优先级①地图覆盖
//! `war3mapMisc.txt`→安装表＋XP 建表 V2 真字节钉值）＋本窗消费注记三；
//! 挂载链真体=`docs/evidence/e0337.md` 增补（MENU-E0337-EV2，R145）A 段
//! （`evidence/summaries/e0337ev2-residues-static.txt` 27 断言：FUN_6f68b6d0
//! →FUN_6f02a5a0→FUN_6f022420→FUN_6f6d7d60，实开文件 war3mapMisc.txt(+4)）；
//! 时序=E-0211 J3（config@装载核≠main@世界启动）＋E-0229 doo 覆盖序节
//! （挂载∈[begin_world, main] 已证窗口）。
//! 验收向量＝`evidence/summaries/e0308-hero-static.txt` §4/§4.1（安装档身份
//! 6145B/sha256/46 键值）＋e0308.md Q2 V2 表钉值。
//! 模型来源＝`evidence/parsers/probe_e0308_e0309_tail_static.py` 既有探针
//! （零新 job）；本套件消费窗零 REA job、零 War3.exe 启动/attach、零运行期
//! 探针、零视觉判读。钉值机械引用／模型逐句转录；合成地图 fixture=
//! `mpq_sector_table_truncation.rs` 既有合成归档先例同源（测试侧加密器与产品
//! 解密器同一生成式，双自检在体）。

#![allow(dead_code)]

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

mod common;

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use script_bootstrap::{
    install_and_boot_config, load_and_compile_unit, load_hero_misc_texts, run_main_at_world_start,
    ChainScriptStore, ConfigReport, MainOutcome, ScriptStore, TracedRead,
};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::jass::stream::EXIT_COMPLETED;
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable, TableKey, MAGIC};
use war3::objdb::{EffectChain, EFFECTIVE_CHAIN};
use war3::script_runtime::boot::{FileStore, RunOutcome};
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::hero::xp::{HeroXpTables, MiscGameHeroConstants};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 安装档真身 sha256（E-0308-hero-static §4：Units\MiscGame.txt win=War3Patch.mpq）。
const MISC_GAME_SHA256: &str = "2228cf869991d6ec5133e6115c3457903c2f0da9f0d70acc3d2518fe91e5f5bf";
/// 安装档字节数（E-0308-hero-static §4）。
const MISC_GAME_BYTES: usize = 6145;

fn install_ready() -> bool {
    let root = Path::new(CORPUS);
    root.join("Game.dll").is_file() && root.join("war3.mpq").is_file()
}

/// war3.mpq 档内 melee 图提取到临时盘（game_client_script melee_path 同形）。
fn extract_melee(archive_name: &str, tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, archive_name.as_bytes())
        .expect("melee 图提取失败");
    let tmp = std::env::temp_dir().join(format!("hero_misc_melee_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

// ===== 合成 HM3W+MPQ 地图 fixture（覆盖档样本；truncation 先例同源） =====

const HEADER_LEN: usize = 32;
const HASH_SIZE: usize = 4;
const HASH_POS: usize = HEADER_LEN;
const BLOCK_POS: usize = HASH_POS + HASH_SIZE * 16;
const DATA_POS: usize = BLOCK_POS + 16;
const HM3W_MPQ_OFFSET: usize = 0x200;

fn put_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// 测试侧加密器（mpq_sector_table_truncation 同款：ch 用明文推进——Storm 写侧
/// 口径，decrypt(encrypt(p))==p；表体按同一生成式重建）。
struct Encryptor([u32; 0x500]);

impl Encryptor {
    fn new() -> Self {
        let mut table = [0u32; 0x500];
        let mut v: u32 = 0x100001;
        let next = |v: &mut u32| -> u32 {
            *v = (v.wrapping_mul(125).wrapping_add(3)) % 0x2aaaab;
            *v
        };
        for i in 0..0x100 {
            for row in 0..5 {
                let hi = next(&mut v);
                let lo = next(&mut v);
                table[row * 0x100 + i] = (hi << 16) | (lo & 0xffff);
            }
        }
        Self(table)
    }

    fn encrypt(&self, data: &mut [u8], key: u32) {
        let mut ch: u32 = 0xeeee_eeee;
        let mut key = key;
        for dword in data.chunks_exact_mut(4) {
            ch = ch.wrapping_add(self.0[0x400 + (key & 0xff) as usize]);
            let plain = u32::from_le_bytes(dword.try_into().unwrap());
            let cipher = plain ^ ch.wrapping_add(key);
            dword.copy_from_slice(&cipher.to_le_bytes());
            ch = ch.wrapping_mul(33).wrapping_add(3).wrapping_add(plain);
            key = (key >> 11) | (!key).wrapping_shl(21).wrapping_add(0x1111_1111);
        }
    }
}

/// 单文件合成 MPQ blob（`file`=(名, 内容)；扇区 0x200 分发族，单扇区载荷）。
fn synth_mpq_blob(file: Option<(&[u8], &[u8])>) -> Vec<u8> {
    let crypt = CryptTable::new();
    let enc = Encryptor::new();
    // 文件区：偏移表(2 dword)+载荷。
    let disk_len = match file {
        Some((_, payload)) => 8 + payload.len(),
        None => 0,
    };
    let total = DATA_POS + disk_len;
    let mut out = vec![0u8; total];
    out[0..4].copy_from_slice(&MAGIC);
    put_u32(&mut out, 4, HEADER_LEN as u32);
    put_u32(&mut out, 8, total as u32);
    out[12..14].copy_from_slice(&0u16.to_le_bytes()); // format_version 0
    out[14..16].copy_from_slice(&0u16.to_le_bytes()); // sector 0x200
    put_u32(&mut out, 16, HASH_POS as u32);
    put_u32(&mut out, 20, BLOCK_POS as u32);
    put_u32(&mut out, 24, HASH_SIZE as u32);
    put_u32(&mut out, 28, if file.is_some() { 1 } else { 0 });

    // hash 表：4 槽（空=0xffff_ffff block index）。
    let mut hash = vec![0xffu8; HASH_SIZE * 16];
    for i in 0..HASH_SIZE {
        put_u32(&mut hash, i * 16 + 12, 0xffff_ffff);
    }
    if let Some((name, _)) = file {
        let slot = (crypt.hash_string(name, 0) as usize) & (HASH_SIZE - 1);
        put_u32(&mut hash, slot * 16, crypt.hash_string(name, 1));
        put_u32(&mut hash, slot * 16 + 4, crypt.hash_string(name, 2));
        put_u32(&mut hash, slot * 16 + 12, 0);
    }
    let hash_key = crypt.table_key(TableKey::Hash);
    enc.encrypt(&mut hash, hash_key);
    out[HASH_POS..HASH_POS + hash.len()].copy_from_slice(&hash);

    // block 表：0 或 1 条（存在位+0x200 分发族）。
    let mut blk = vec![0u8; 16];
    if let Some((_, payload)) = file {
        let mut disk = vec![0u8; 8 + payload.len()];
        put_u32(&mut disk, 0, 8);
        put_u32(&mut disk, 4, (8 + payload.len()) as u32);
        disk[8..].copy_from_slice(payload);
        put_u32(&mut blk, 0, DATA_POS as u32);
        put_u32(&mut blk, 4, disk.len() as u32);
        put_u32(&mut blk, 8, payload.len() as u32);
        put_u32(&mut blk, 12, 0x8000_0000 | 0x0000_0200);
        enc.encrypt(&mut blk, crypt.table_key(TableKey::Block));
        out[DATA_POS..].copy_from_slice(&disk);
    }
    out[BLOCK_POS..BLOCK_POS + 16].copy_from_slice(&blk);
    out
}

/// 合成 HM3W 地图容器（内嵌 MPQ @0x200；HM3W 读门=magic+@4==0+名 cstr+flags+
/// 玩家槽数，E-0229 增补面3② 定谳读序）。
fn synth_map(file: Option<(&[u8], &[u8])>, tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let mpq = synth_mpq_blob(file);
    let mut out = vec![0u8; HM3W_MPQ_OFFSET + mpq.len()];
    out[0..4].copy_from_slice(b"HM3W");
    put_u32(&mut out, 4, 0);
    let name = b"SynthMisc\0";
    out[8..8 + name.len()].copy_from_slice(name);
    let after = 8 + name.len();
    put_u32(&mut out, after, 0); // flags
    put_u32(&mut out, after + 4, 2); // player slot count
    out[HM3W_MPQ_OFFSET..].copy_from_slice(&mpq);
    let path = std::env::temp_dir().join(format!("hero_misc_synth_{tag}_{seq}.w3m"));
    std::fs::write(&path, &out).expect("合成地图写盘");
    path
}

// ===== 脚本主链验证面（game_client_script TestStore/EntryHost 同纪律） =====

/// 空库脚本（common.j/blizzard.j 最小承载——三文件单元强制门机制面）。
const EMPTY_LIB: &str = "globals\nendglobals\n";

/// XP 差值脚本（正常脚本主链：main 期 CreateUnit('Hamg')+SetHeroLevel(u,3)+
/// GetHeroXP 存全局——native 结果随安装 XP 表变化，E-0308 §1 21 名 native 面）。
const XP_SCRIPT: &str = "\
type player extends handle
type unit extends handle
globals
    integer hero_xp_result = 0
endglobals
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    local player p = Player(0)
    local unit u = CreateUnit(p, 'Hamg', 0.0, 0.0, 0.0)
    call SetHeroLevel(u, 3, false)
    set hero_xp_result = GetHeroXP(u)
endfunction
function read_result takes nothing returns integer
    return hero_xp_result
endfunction
";

/// 测试侧注入 store（三文件全最小内容；game_client_script TestStore 同形）。
struct TestStore {
    map: RefCell<Vec<(String, Vec<u8>)>>,
    game: RefCell<Vec<(String, Vec<u8>)>>,
    reads: RefCell<Vec<TracedRead>>,
}

impl TestStore {
    fn new(common: &str, blizzard: &str, third: &str) -> Self {
        let map = vec![("war3map.j".to_string(), third.as_bytes().to_vec())];
        let game = vec![
            ("common.j".to_string(), common.as_bytes().to_vec()),
            ("blizzard.j".to_string(), blizzard.as_bytes().to_vec()),
        ];
        TestStore {
            map: RefCell::new(map),
            game: RefCell::new(game),
            reads: RefCell::new(Vec::new()),
        }
    }

    fn read_one(table: &RefCell<Vec<(String, Vec<u8>)>>, name: &str) -> Option<Vec<u8>> {
        table
            .borrow()
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| b.clone())
    }
}

impl FileStore for TestStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Some(b) = Self::read_one(&self.map, name) {
            let n = b.len();
            self.reads.borrow_mut().push(TracedRead {
                served_name: name.to_string(),
                source: "map",
                bytes: n,
            });
            return Some(b);
        }
        if let Some(b) = Self::read_one(&self.game, name) {
            let n = b.len();
            self.reads.borrow_mut().push(TracedRead {
                served_name: name.to_string(),
                source: "game",
                bytes: n,
            });
            return Some(b);
        }
        None
    }
}

impl ScriptStore for TestStore {
    fn exists(&self, name: &str) -> bool {
        Self::read_one(&self.map, name).is_some() || Self::read_one(&self.game, name).is_some()
    }

    fn reads(&self) -> Vec<TracedRead> {
        self.reads.borrow().clone()
    }
}

/// 合并 host（worldstart 全门放行；world_entry_script/game_client_script 同纪律）。
struct EntryHost;

impl WorldStartHost for EntryHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

/// Booty Bay 会话（车道宿主载体；game_client_script 同法）。
fn booty_session(tag: &str) -> (WorldEntryChain, PathBuf) {
    let map_path = extract_melee("(2)BootyBay.w3m", tag);
    let outcome = LoadSession::new(&map_path, LoadPolicy::default()).run();
    let session = match outcome {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 会话应成功，得 {other:?}"),
    };
    (
        WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1),
        map_path,
    )
}

/// 装载核期 boot（车道+config；E-0211 J3 站序）＋世界启动＋挂载站安装＋main。
/// 全序照产品站序：install_and_boot_config → begin_world → install_hero_misc →
/// run_main（[begin_world, main] 已证窗口）。
fn boot_with_hero_misc(tag: &str, constants: MiscGameHeroConstants) -> (WorldEntryChain, PathBuf) {
    let store = TestStore::new(EMPTY_LIB, EMPTY_LIB, XP_SCRIPT);
    let unit = load_and_compile_unit(&store, "TestMap.w3m", true).expect("三文件单元编译");
    let (mut chain, map_path) = booty_session(tag);
    let report: ConfigReport =
        install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    assert_eq!(report.exit_code, EXIT_COMPLETED, "config 完成码==1");
    let mut host = EntryHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    // 世界启动挂载站（产品序：begin_world 后 main 前）。
    let tables = chain
        .install_hero_misc_constants(constants)
        .expect("车道在场");
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    match main {
        MainOutcome::Completed { exit_code, .. } => {
            assert_eq!(
                exit_code, EXIT_COMPLETED,
                "main 完成码==1（EAX==1 判定同源）"
            )
        }
        MainOutcome::Blocked { detail } => panic!("main 应完成：{detail}"),
    }
    let _ = tables;
    (chain, map_path)
}

/// main 完成后读回全局（宿主推进面读法=game_client_script read_hits 同形）。
fn read_named_i32(chain: &mut WorldEntryChain, name: &str) -> i32 {
    match chain.script_run_named(name, false) {
        Some(RunOutcome::Ran { result, .. }) => result
            .expect("vm err")
            .return_value
            .expect("read_result 返回值"),
        other => panic!("{name} 应运行：{other:?}"),
    }
}

/// 生效安装档文本（EffectChain 读+UTF-8；语料在档前提）。
fn effective_misc_base() -> String {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链开档");
    let hit = chain
        .read_effective(b"Units\\MiscGame.txt")
        .expect("安装档在档");
    String::from_utf8(hit.bytes).expect("安装档 UTF-8")
}

// ===== 1) 安装真档身份＋两个普通地图样本无覆盖（E-0308 §4/E-0337-EV2 ②） =====

#[test]
fn m1_effective_base_identity_and_two_melee_maps_no_override() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    // ① 安装档身份：生效链首命中=War3Patch.mpq、6145B、sha256 钉值
    //    （e0308-hero-static §4：win=War3Patch.mpq size=6145B）。
    let mut reader = EffectChain::open(Path::new(CORPUS)).expect("生效链开档");
    let hit = reader
        .read_effective(b"Units\\MiscGame.txt")
        .expect("安装档在档");
    assert_eq!(
        EFFECTIVE_CHAIN[hit.winner], "War3Patch.mpq",
        "胜者=War3Patch.mpq（E-0308 §4 win 钉值）"
    );
    assert_eq!(
        hit.bytes.len(),
        MISC_GAME_BYTES,
        "安装档字节数（E-0308 §4）"
    );
    assert_eq!(
        common::sha256(&hit.bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        MISC_GAME_SHA256,
        "安装档 sha256（E-0308 §4 钉值）"
    );

    // ② 真档解析==V2 缺省表逐位（e0308.md Q2：默认 10 级表/Grant/GrantNormal）。
    let base_text = String::from_utf8(hit.bytes).expect("安装档 UTF-8");
    let parsed = MiscGameHeroConstants::parse_misc_text(&base_text, None);
    let tables = HeroXpTables::from_constants(&parsed);
    assert_eq!(
        tables,
        HeroXpTables::default(),
        "真档解析表==缺省表（46 键生效值）"
    );
    assert_eq!(
        tables.need_hero_xp,
        vec![200, 500, 900, 1400, 2000, 2700, 3500, 4400, 5400, 5400],
        "NeedHeroXP 表（E-0308 Q2 V2 钉值）"
    );
    assert_eq!(parsed.hero_ability_level_skip, 2);
    assert_eq!(parsed.str_hit_point_bonus, 25.0);
    assert_eq!(parsed.agi_defense_base, -2.0);

    // ③ 两个普通地图样本：war3mapMisc.txt 在档性负事实＋供给文本形态。
    for (archive_name, tag) in [
        ("(2)BootyBay.w3m", "m1_booty"),
        ("(2)PlunderIsle.w3m", "m1_plunder"),
    ] {
        let map_path = extract_melee(archive_name, tag);
        let store = ChainScriptStore::open(Path::new(CORPUS), &map_path).expect("store 开档");
        assert!(
            store.read_map_file(b"war3mapMisc.txt").is_none(),
            "{archive_name} 无覆盖档（普通地图样本事实）"
        );
        let texts = load_hero_misc_texts(&store, Path::new(CORPUS));
        assert!(texts.base.is_some(), "{archive_name} 基础档在档");
        assert_eq!(texts.base_source, Some("War3Patch.mpq"), "基础档胜者审计面");
        assert!(!texts.base_lossy, "{archive_name} 基础档纯 UTF-8");
        assert!(texts.map_override.is_none(), "{archive_name} 覆盖档缺席");
        let _ = std::fs::remove_file(&map_path);
    }

    // ④ 真档供给安装到执行域==缺省执行域表（tick_exec 两个 Default 值同值面）。
    let merged = MiscGameHeroConstants::parse_misc_text(&base_text, None);
    assert_eq!(
        HeroXpTables::from_constants(&merged),
        HeroXpTables::from_constants(&MiscGameHeroConstants::default()),
        "真档供给==缺省执行域（同值面）"
    );
}

// ===== 2) 单键覆盖（合成地图档域）改变 XP 表＋未覆盖字段继承 =====

#[test]
fn m2_single_key_override_synthetic_map_changes_tables_inherits_rest() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    // 合成地图：war3mapMisc.txt 仅 NeedHeroXP=150 单键（普通地图覆盖形态）。
    let override_text = "[Misc]\nNeedHeroXP=150\n";
    let map_path = synth_map(
        Some((b"war3mapMisc.txt".as_slice(), override_text.as_bytes())),
        "single_key",
    );
    let mut map = MapArchive::open(&map_path).expect("合成地图开档（HM3W+嵌套 MPQ）");
    let got =
        String::from_utf8(map.read(b"war3mapMisc.txt").expect("覆盖档读出")).expect("覆盖档 UTF-8");
    assert_eq!(got, override_text, "地图档域读出==写入载荷");

    // 覆盖合并（E-0308 Q2 优先级①：地图覆盖压安装档）。
    let base_text = effective_misc_base();
    let merged = MiscGameHeroConstants::parse_misc_text(&base_text, Some(&got));
    let tables = HeroXpTables::from_constants(&merged);
    // 单键覆盖+公式键继承递推（A=1,B=100,C=0，x=i+2；末项覆写——E-0308 Q2）：
    assert_eq!(
        tables.need_hero_xp,
        vec![150, 450, 850, 1350, 1950, 2650, 3450, 4350, 5350, 5350],
        "单键 NeedHeroXP=150 覆盖表（递推机械值）"
    );
    assert_eq!(
        tables.grant_hero_xp,
        HeroXpTables::default().grant_hero_xp,
        "Grant 表未被覆盖键波及"
    );
    assert_eq!(
        tables.grant_normal_xp,
        HeroXpTables::default().grant_normal_xp,
        "GrantNormal 表未被波及"
    );
    // 未覆盖字段继承安装档（E-0308 §4.1 生效键值）。
    assert_eq!(merged.str_hit_point_bonus, 25.0, "StrHitPointBonus 继承");
    assert_eq!(
        merged.need_hero_xp_formula_a, 1.0,
        "NeedHeroXPFormulaA 继承"
    );
    assert_eq!(
        merged.need_hero_xp_formula_b, 100.0,
        "NeedHeroXPFormulaB 继承"
    );
    assert_eq!(
        merged.hero_ability_level_skip, 2,
        "HeroAbilityLevelSkip 继承"
    );
    let _ = std::fs::remove_file(&map_path);
}

// ===== 3) native 差值借正常脚本主链验证（main 期 SetHeroLevel→GetHeroXP） =====

#[test]
fn m3_native_xp_delta_through_script_main_chain() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    // (a) 缺省常量安装：SetHeroLevel(u,3) 内核 GetLevelNeedXP(2)=need[1]=500
    //     （E-0308 Q2 V2 表；JASS 三旗全 0 通道）。
    {
        let (mut chain, map_path) =
            boot_with_hero_misc("m3_default", MiscGameHeroConstants::default());
        assert_eq!(
            read_named_i32(&mut chain, "read_result"),
            500,
            "缺省表 need[1]=500（E-0308 Q2 V2）"
        );
        let _ = std::fs::remove_file(&map_path);
    }
    // (b) 单键覆盖常量安装（同一供给接缝）：need[1]=450——native 结果差值。
    {
        let override_constants =
            MiscGameHeroConstants::parse_misc_text("", Some("[Misc]\nNeedHeroXP=150\n"));
        let (mut chain, map_path) = boot_with_hero_misc("m3_override", override_constants);
        assert_eq!(
            read_named_i32(&mut chain, "read_result"),
            450,
            "覆盖表 need[1]=450（m2 递推机械值）——XP 差值经正常脚本主链 native 面验证"
        );
        let _ = std::fs::remove_file(&map_path);
    }
}

// ===== 4) 重装整表重建（旧键失效）＋新链重开不渗漏＋车道缺席结构化拒 =====

#[test]
fn m4_reinstall_replaces_old_keys_fresh_chain_no_leak() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    // 车道缺席（车道未安装）→None 结构化拒（不静默丢弃）。
    {
        let (mut chain, map_path) = booty_session("m4_nolane");
        assert!(
            chain
                .install_hero_misc_constants(MiscGameHeroConstants::default())
                .is_none(),
            "车道缺席=None（结构化拒）"
        );
        let _ = std::fs::remove_file(&map_path);
    }
    // 安装车道（空 main 最小脚本）→ 同产品序 boot → 两次覆盖安装。
    let store = TestStore::new(EMPTY_LIB, EMPTY_LIB, XP_SCRIPT);
    let unit = load_and_compile_unit(&store, "TestMap.w3m", true).expect("三文件单元编译");
    let (mut chain, map_path) = booty_session("m4_reinstall");
    install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    let mut host = EntryHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    // 第一次覆盖：NeedHeroXP=150。
    let t1 = chain
        .install_hero_misc_constants(MiscGameHeroConstants::parse_misc_text(
            "",
            Some("[Misc]\nNeedHeroXP=150\n"),
        ))
        .expect("车道在场");
    assert_eq!(t1.need_hero_xp[0], 150);
    // 同链重装第二覆盖＝整表重建：旧键失效（换图覆盖不渗漏语义）。
    let t2 = chain
        .install_hero_misc_constants(MiscGameHeroConstants::parse_misc_text(
            "",
            Some("[Misc]\nGrantHeroXP=50\n"),
        ))
        .expect("车道在场");
    assert_eq!(t2.need_hero_xp[0], 200, "旧覆盖键不渗漏（整表重建）");
    assert_eq!(t2.grant_hero_xp[0], 50, "新覆盖键生效");
    assert_eq!(
        t2.need_hero_xp,
        HeroXpTables::default().need_hero_xp,
        "NeedHeroXP 表回到安装档派生值"
    );
    // DomainTables 原位保留（安装不丢既有状态——注入 rand 字/物品名后重装仍在）。
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core.domain_tables().push_rand(0x1234_5678);
        exec.core.domain_tables().set_item_name(0x64617461, "Kept");
    }
    let _t3 = chain
        .install_hero_misc_constants(MiscGameHeroConstants::parse_misc_text(
            "",
            Some("[Misc]\nNeedHeroXP=150\n"),
        ))
        .expect("车道在场");
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        assert_eq!(
            exec.core.domain_tables().next_rand(),
            0x1234_5678,
            "RNG 字注入面跨安装保留"
        );
        assert_eq!(
            exec.core.domain_tables_ref().item_name(0x64617461),
            "Kept",
            "物品名注入面跨安装保留"
        );
        assert_eq!(
            exec.core.hero_misc_constants().need_hero_xp[0],
            150,
            "常量标量域随安装更新"
        );
        assert_eq!(
            exec.core.hero_misc_constants().str_hit_point_bonus,
            25.0,
            "未覆盖字段继承"
        );
    }
    let _ = std::fs::remove_file(&map_path);
    drop(chain);
    // 新链（重开）无覆盖 → 缺省表（进程内泄漏负事实）。
    {
        let (mut fresh, fresh_path) = booty_session("m4_fresh");
        let unit2 = {
            let store2 = TestStore::new(EMPTY_LIB, EMPTY_LIB, XP_SCRIPT);
            load_and_compile_unit(&store2, "TestMap.w3m", true).expect("三文件单元编译")
        };
        install_and_boot_config(&mut fresh, unit2).expect("config@装载核应完成");
        let mut host2 = EntryHost;
        fresh
            .begin_world(&mut host2, true, 0, 0)
            .expect("world start");
        let fresh_tables = fresh
            .install_hero_misc_constants(MiscGameHeroConstants::parse_misc_text("", None))
            .expect("车道在场");
        assert_eq!(
            fresh_tables,
            HeroXpTables::default(),
            "重开链无覆盖=缺省表（覆盖不渗漏）"
        );
        let _ = std::fs::remove_file(&fresh_path);
    }
}

// ===== 5) 缺档/损坏档/非法容器面（E-0337-EV2 挂载失败=空文档形） =====

#[test]
fn m5_missing_and_corrupt_faces() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    // ① 损坏覆盖档（二进制垃圾 lossy 后无 [Misc] 节有效键）→零覆盖效果。
    let base_text = effective_misc_base();
    let clean = MiscGameHeroConstants::parse_misc_text(&base_text, None);
    let corrupt = MiscGameHeroConstants::parse_misc_text(
        &base_text,
        Some("\u{0}\u{ff}\u{1}garbage\u{2}no-section"),
    );
    assert_eq!(corrupt, clean, "损坏覆盖档=零覆盖效果（挂载失败空文档形）");

    // ② 合成空地图（无 war3mapMisc.txt）→地图档域读取 None。
    let empty_map = synth_map(None, "no_misc");
    {
        let mut map = MapArchive::open(&empty_map).expect("空合成地图开档");
        assert!(
            map.read(b"war3mapMisc.txt").is_err(),
            "无覆盖档=读失败（继承安装档）"
        );
    }
    let _ = std::fs::remove_file(&empty_map);

    // ③ 非法容器→MapArchive 结构化错误面（E-0212 事实A3-10 失败面锚点③：
    //    非 HM3W 容器弃装，无部分状态残留）。
    let bad = std::env::temp_dir().join(format!("hero_misc_bad_{}.w3m", std::process::id()));
    std::fs::write(&bad, b"NOTMPQ-not-a-map-container").expect("写坏容器");
    assert!(MapArchive::open(&bad).is_err(), "非 HM3W=错误面");
    let _ = std::fs::remove_file(&bad);

    // ④ base 缺失面：空 base 文本→缺省常量承载（引擎空文档形）。
    let from_empty = MiscGameHeroConstants::parse_misc_text("", None);
    assert_eq!(
        HeroXpTables::from_constants(&from_empty),
        HeroXpTables::default(),
        "base 缺失=缺省常量承载"
    );
}
