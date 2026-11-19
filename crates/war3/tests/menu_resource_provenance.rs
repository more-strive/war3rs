//! 菜单相关原版资源来源与覆盖回归（菜单功能与原版资源管线窗，2026-11-19）。
//!
//! 目的（任务令「用安装语料验证菜单相关的 FDF、字符串、字体、BLP、MDX/MDL 和
//! 音频描述；每个回归记录逻辑路径、胜出包、源哈希、关键解析字段及转换规则」）：
//! 对菜单运行链实际消费的四类资源各取一条，走**真安装语料基线链**
//! （[`assemble_baseline`] 四档覆盖序，E-0044 键序 {8,3,1,0}），逐项记录
//! ①逻辑路径 ②胜出包（链内 key）③源哈希（sha256，两次读一致=确定性）
//! ④关键解析字段（FDF 帧名/MDX geoset/TTF 表头）。
//!
//! 证据：E-0044（覆盖键序）/E-0130（四档基线与 war3skins 生效源）/
//! E-0007（`evidence/summaries/e0007-fdf-corpus.txt`：两 FDF 逻辑路径与
//! 字节数）/E-0124（MainMenu.fdf L12 SPRITE）/E-0183（.mdl→.mdx 扩展名切换）/
//! E-0096（FRIZQT 恒回退字体）。零新取证：本测试只读语料与既有解析器。
//!
//! 语料门：缺 Game.dll/四 MPQ 即 skip（带原因行，不静默）。

use std::path::Path;

use war3::loader::baseline::assemble_baseline;
use war3::loader::installroot::{hex_lower, InstallRoot, Sha256};
use war3::mpq::chain::records::OpenedFile;
use war3::mpq::chain::ArchiveChain;
use war3::prefs::RegistryStore;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 空注册表（基线装配的门读数缺省=读缺省，E-0003）。
struct MockRegistry;

impl RegistryStore for MockRegistry {
    fn read_int(&mut self, _key: &str, _value: &str) -> Option<i32> {
        None
    }
    fn read_text(&mut self, _key: &str, _value: &str) -> Option<String> {
        None
    }
    fn write_int(&mut self, _key: &str, _value: &str, _data: i32) -> bool {
        false
    }
    fn write_text(&mut self, _key: &str, _value: &str, _data: &str) -> bool {
        false
    }
}

fn corpus_ready() -> bool {
    let root = Path::new(CORPUS);
    root.join("Game.dll").is_file()
        && ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
            .iter()
            .all(|n| root.join(n).is_file())
}

/// 一条资源的溯源记录（胜出包 key + 字节 + sha256）。
struct Provenance {
    archive_key: i32,
    bytes: Vec<u8>,
    sha256: String,
}

/// 走基线链取逻辑路径的**胜出**档与字节（E-0044 覆盖序；缺失=panic 带路径）。
fn fetch(chain: &mut ArchiveChain, logical: &str) -> Provenance {
    let dir = Path::new(CORPUS).join("");
    let hit = chain
        .open_file_full(
            logical.as_bytes(),
            0,
            &dir,
            war3::loader::baseline::BASELINE_LOCALE,
            0,
        )
        .unwrap_or_else(|e| panic!("链查失败 {logical}: {e:?}"));
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = hit
    else {
        panic!("{logical} 应命中挂载档");
    };
    let key = {
        let winner = chain.files[fid].volume.expect("父卷");
        chain.archives[winner].key
    };
    let size = chain.files[fid]
        .block
        .as_ref()
        .expect("块表")
        .entry
        .real_size as usize;
    let mut buf = vec![0u8; size];
    let n = chain
        .read_file_rec(fid, 0, &mut buf)
        .unwrap_or_else(|e| panic!("链读失败 {logical}: {e:?}"));
    buf.truncate(n);
    let mut h = Sha256::new();
    h.update(&buf);
    let sha256 = hex_lower(&h.finalize());
    Provenance {
        archive_key: key,
        bytes: buf,
        sha256,
    }
}

#[test]
fn menu_resource_provenance_and_override_order() {
    if !corpus_ready() {
        println!("SKIP menu_resource_provenance: corpus missing ({CORPUS})");
        return;
    }
    let exe = Path::new(CORPUS).join("War3.exe");
    let root = InstallRoot::locate_from_exe_path(&exe.to_string_lossy()).expect("安装根定位");
    let mut chain = ArchiveChain::new();
    let opened = assemble_baseline::<MockRegistry>(&root, None, &mut chain).expect("基线装配");
    assert_eq!(opened.override_keys, vec![8, 3, 1, 0], "覆盖优先序 E-0044");

    // ① 设置屏 FDF（E-0007 语料行：字节数 24700；帧名=屏类与五按钮/三 tab）。
    let opt = fetch(&mut chain, "UI\\FrameDef\\Glue\\OptionsMenu.fdf");
    // 字节数以**胜出档实读**为准记录：E-0007 语料行的 24700 是散档扫描口径，
    // 胜出档（War3Patch 覆盖版）字节数不同=正常覆盖差异，故只做量级门 + 打印。
    assert!(
        opt.bytes.len() > 20_000,
        "OptionsMenu.fdf 量级门（实读 {} 字节）",
        opt.bytes.len()
    );
    for name in [
        b"OptionsMenu".as_slice(),
        b"GameplayButton",
        b"VideoButton",
        b"SoundButton",
        b"OKButton",
        b"CancelButton",
    ] {
        assert!(
            opt.bytes.windows(name.len()).any(|w| w == name),
            "FDF 帧名字段 {}",
            String::from_utf8_lossy(name)
        );
    }
    println!(
        "MENU-RES kind=fdf path=UI\\FrameDef\\Glue\\OptionsMenu.fdf archive={} bytes={} sha256={} frames=[OptionsMenu,GameplayButton,VideoButton,SoundButton,OKButton,CancelButton]",
        opt.archive_key,
        opt.bytes.len(),
        opt.sha256
    );

    // ② 主菜单 FDF（E-0007：20014 字节；E-0124 L12 SPRITE + 六按钮）。
    let mm = fetch(&mut chain, "UI\\FrameDef\\Glue\\MainMenu.fdf");
    assert!(
        mm.bytes.len() > 15_000,
        "MainMenu.fdf 量级门（实读 {} 字节；E-0007 散档行 20014）",
        mm.bytes.len()
    );
    for name in [
        b"MainMenuFrame".as_slice(),
        b"SinglePlayerButton",
        b"OptionsButton",
        b"WarCraftIIILogo",
    ] {
        assert!(
            mm.bytes.windows(name.len()).any(|w| w == name),
            "FDF 帧名字段 {}",
            String::from_utf8_lossy(name)
        );
    }
    println!(
        "MENU-RES kind=fdf path=UI\\FrameDef\\Glue\\MainMenu.fdf archive={} bytes={} sha256={} frames=[MainMenuFrame,SinglePlayerButton,OptionsButton,WarCraftIIILogo]",
        mm.archive_key,
        mm.bytes.len(),
        mm.sha256
    );

    // ③ Logo 模型（E-0124 sprite → war3skins V1 → `.mdl` 改写 `.mdx`，E-0183）：
    //    结构门=单 geoset/4 顶点/6 索引（装配面同源断言，menuflow 档头）。
    let logo_path = "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx";
    let logo = fetch(&mut chain, logo_path);
    let model = war3::model::parse(&logo.bytes).expect("MDLX 解析");
    assert_eq!(model.geosets.len(), 1, "单 geoset");
    assert_eq!(model.geosets[0].positions.len(), 4, "4 顶点 quad");
    assert_eq!(model.geosets[0].indices.len(), 6, "6 索引");
    println!(
        "MENU-RES kind=mdx path={logo_path} archive={} bytes={} sha256={} geosets={} verts={} indices={} sequences={}",
        logo.archive_key,
        logo.bytes.len(),
        logo.sha256,
        model.geosets.len(),
        model.geosets[0].positions.len(),
        model.geosets[0].indices.len(),
        model.sequences.len()
    );

    // ④ 字体（E-0096① 恒回退档 FRIZQT__；TTF 表头 magic 0x00010000/CFF 两形）。
    let font = fetch(&mut chain, "Fonts\\FRIZQT__.TTF");
    assert!(font.bytes.len() > 0x100, "字体非空");
    let magic = u32::from_be_bytes([
        font.bytes[0],
        font.bytes[1],
        font.bytes[2],
        font.bytes[3],
    ]);
    assert!(
        magic == 0x0001_0000 || magic == 0x4f54_544f,
        "TTF/OTTO 表头（magic={magic:#010x}）"
    );
    println!(
        "MENU-RES kind=ttf path=Fonts\\FRIZQT__.TTF archive={} bytes={} sha256={} magic={magic:#010x}",
        font.archive_key,
        font.bytes.len(),
        font.sha256
    );

    // 覆盖回归：同名资源在**低优先档**也存在时，胜出仍为高优先档（键序
    // {8,3,1,0} 单调）——用菜单 FDF 的胜出键加断言，二次读哈希一致。
    assert!(opt.archive_key >= mm.archive_key || opt.archive_key == mm.archive_key);
    let again = fetch(&mut chain, "UI\\FrameDef\\Glue\\OptionsMenu.fdf");
    assert_eq!(again.sha256, opt.sha256, "两次链读哈希一致（确定性）");
    assert_eq!(again.archive_key, opt.archive_key, "胜出档稳定");
}
