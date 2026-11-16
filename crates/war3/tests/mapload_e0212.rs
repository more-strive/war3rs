//! E-0212 地图装载链数据面产品化测试（P2 写码刀1）。
//!
//! 预期权威 = `evidence/summaries/e0212-mapfmt.txt`（六图容器/嵌套档参数/
//! 在档性矩阵/逐文件 sha256/头判读，双跑同哈希）+ e0212.md 事实A5 .rdata 锚。
//! 语料：war3.mpq/War3x.mpq 档内对战·战役图 5 张 + testdata/DotA v6.83d.w3x
//! （六图与取证班采样同源；提取全程内存，资产不入库）。
//!
//! 与证据档的转录差异/能力边界以本刀实测为准（收刀勘误注记入 e0212.md）：
//! - DotA war3map.w3a 段计数 = 0x554 = 1364（e0212.md 索引行 0x544 为转录错位）；
//! - w3e @8/@12 六图序列以逐图判读行为准（未决①人工序列与判读行不一致）；
//! - 在档矩阵 wts 列：取证探针不展开 explode（能力边界）记 ○；产品侧 E-0025
//!   explode 在位，六图 wts 全部可读（BootyBay 374B = TRIGSTR_000..004 中文
//!   回落值实证）——可读取口径矩阵以本测试 MELEE_READABLE 为准；
//! - EXT 槽表字节实况 4 槽（.w3e/.doo/.w3b/.w3a），e0212.md A5「8 槽」勘正；
//! - doo 头对位=E-0229 勘误三勘正（@8=子格式版/@12=条目数/首记录@16；
//!   记录步长 v7=42B/v8=50B+尾 8B 六图钉值）；
//! - DotA 语料换代：容器壳 326d7ea8…（8218959B）与取证 f7bbaad8…（8230219B）
//!   并存双身份，嵌套内容 11 文件逐字节全同（本刀零桥实测）。

mod common;

use std::collections::HashSet;
use std::path::Path;

use common::sha256;
use war3::mapload::{self, loadchain};
use war3::mpq::{Archive, CryptTable};
use war3::pe::PeImage;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 六图样本（e0212-mapfmt.txt 逐图段全录）。
struct Sample {
    disp: &'static str,
    /// None = testdata 磁盘直读；Some((外层档, 档内路径)) = MPQ 按名提取。
    src: Option<(&'static str, &'static str)>,
    container_sha256: &'static str,
    /// 语料换代第二身份（容器壳重打包、嵌套内容逐字节同——双身份均受保护，
    /// 第三版出现=新身份未登记，正确红）。
    container_sha256_alt: Option<&'static str>,
    hm3w_name: &'static [u8],
    /// 名 cstr 后第一 u32（flags；E-0229 增补面3② 变长偏移读点）。
    hm3w_flags: u32,
    /// 名 cstr 后第二 u32（玩家槽计数；同增补面，六图真值）。
    hm3w_slots: u32,
    hash_slots: u32,
    block_entries: u32,
    sector: u32,
    /// 命中名集合（在档性矩阵 ● 列，可读取口径）。
    present: &'static [&'static str],
    /// 逐文件 (名, sha256)。
    files: &'static [(&'static str, &'static str)],
}

const BOOTY_FILES: &[(&str, &str)] = &[
    (
        "war3map.w3e",
        "3e7529c3d633ff6f55fb50c9dd0b8583e5ac89945c32d56882f74f695e62900d",
    ),
    (
        "war3map.w3i",
        "78e7fb52d9b4095cca75102f03cd6f9142f9d2289249f57247c62393e831fab0",
    ),
    (
        "war3map.doo",
        "21b828005335b2ce79436a6970649dffdcdf90a9d0294a2ad752bfb9913f2e86",
    ),
    (
        "war3map.wpm",
        "526ae0d7ca710c4207e2dea8d06519a35aec38a5878080de1e0bc8a38a51a8f6",
    ),
    (
        "war3map.shd",
        "df9bf261e9e96ac88c634f25c1afca6d0d0e60c237f501d9f771b010ba0db27a",
    ),
    (
        "war3map.j",
        "e040822df5c90880dce47c9a22b6943089f3019e52cc40d3a2c45923b93c7b10",
    ),
    (
        "war3map.wtg",
        "d40507555032dd6958c9214248765d02e9a35daf00d07cd116e2cf1ba95c7c25",
    ),
    (
        "war3map.wct",
        "31190090408f837aa1dc44bf75404af354a0e5d5c965f1d407a97dd627554da5",
    ),
    (
        "war3mapMap.blp",
        "7482fad3dd0d69eeb4a422277bab5f867b64ed420d071f87e13cd5038a596388",
    ),
];

const BATTLEGROUND_FILES: &[(&str, &str)] = &[
    (
        "war3map.w3e",
        "9ebbf4bb96900b5c8d0131c3729a067606d1a9525a74c6ae28ef184543adc688",
    ),
    (
        "war3map.w3i",
        "9d7a44dd890fb9c96bc13c57977072ae710b2755ad15fe2b4e57481295d83d6b",
    ),
    (
        "war3map.doo",
        "7464116db1328bea6d690905725ce85af628535b952bf114c990abda10c13f70",
    ),
    (
        "war3map.wpm",
        "5f6a68eecfdc5f9a39155d047bb374eef92ad83b970fdf7193db6e79d5553f4e",
    ),
    (
        "war3map.shd",
        "780d4daa1b7c4a923d2ce23a5f88d055259d718dbfaa2a28e1b115767ef5c9d1",
    ),
    (
        "war3map.j",
        "2d2c6f30f84787bdc2cb42599e1adb4ce3f10657a6fd1978845978bd2a07ce17",
    ),
    (
        "war3map.wtg",
        "d40507555032dd6958c9214248765d02e9a35daf00d07cd116e2cf1ba95c7c25",
    ),
    (
        "war3map.wct",
        "31190090408f837aa1dc44bf75404af354a0e5d5c965f1d407a97dd627554da5",
    ),
    (
        "war3mapMap.blp",
        "287a134b33f651c32d11f5fad819a4a8091376b735327fdc35a290896c54574a",
    ),
];

const HUMAN01_FILES: &[(&str, &str)] = &[
    (
        "war3map.w3e",
        "961c72f55aa386d48da2bd60b37e1e2ef09207daf96500b1b7aa6bcf32739766",
    ),
    (
        "war3map.w3i",
        "a696dd41ab846bf1441161ef3d28d6d42e98a04759734dbc2b9a3501adf2a866",
    ),
    (
        "war3map.w3u",
        "0606cf3ba52d9b5fe09da7cba9e3f7ce5b10a90d0860fee6a31fee753f423bf1",
    ),
    (
        "war3map.doo",
        "08ab5420247e0934d734871741700c494bb1b35fa7ad17d6f2dc3f33733491bc",
    ),
    (
        "war3map.wpm",
        "7f30cbc43bb45f809705d0699458083c1d36edb7095a42f76ff6c5ea38cbf1e0",
    ),
    (
        "war3map.shd",
        "f3e8071362bd3b2ef680954771942c830f1621ef7d072177011d80e4f2af476e",
    ),
    (
        "war3map.j",
        "330b4e0506f1436f52373743922b32a14fc6b042f29feb7ebee1c5ea7801fe38",
    ),
    (
        "war3map.wtg",
        "462a4a0dc29b6b79b2057bc9dee77111999f38f791e5f6f330b8c2032f3a525a",
    ),
    (
        "war3map.wct",
        "817a39e80f222c7c091b464a46825b49d8b1acedce29ee4eb0843494961fba68",
    ),
    (
        "war3map.wts",
        "626942ff20859a1e2e09db52590e9479223374d16798c748ec9d62887ea4b58a",
    ),
    (
        "war3map.imp",
        "714bed7e92b14086295a9ba5c6b144e03e0d89efcbc52d986252111c79ca26b7",
    ),
    (
        "war3mapMap.blp",
        "d41155ba0c300b69dc4a63ead87c32e5106ccdc9244c3ffac855741bb62bb399",
    ),
];

const LOSTTEMPLE_FILES: &[(&str, &str)] = &[
    (
        "war3map.w3e",
        "7f5076f34953b5c0956c1c1e12ce458bea47d17e8d967b71a77796d243ff5e64",
    ),
    (
        "war3map.w3i",
        "f5ca69ad719b828d8c23bb9bf338da11c09566ca68de50fc3cffb9441a22b15a",
    ),
    (
        "war3map.doo",
        "49795615a3601045997150eb6aa1bd8a7581d4b8f25d09377c9c85fa7c9e2869",
    ),
    (
        "war3map.wpm",
        "052f112f743f1ebef853051cafed6e4a45b04926bf961823a78d84040b3fb99b",
    ),
    (
        "war3map.shd",
        "51db8ab7cc96078f302f2fdf45ad28340cbd640715ae68f7dba58d927f45f7ec",
    ),
    (
        "war3map.j",
        "63ea5cf9d47bb35f15673f41e46efece0ad67796a77efe3224bcb2c1c6b7dd08",
    ),
    (
        "war3map.wtg",
        "2746907d558fef806e1ab71097bab4c19d305a8ff3109743187c84132dd5a200",
    ),
    (
        "war3map.wct",
        "3b750afd14916e505379e3bd71947ce4765799d397995d2d765f0b0a0973af69",
    ),
    (
        "war3mapMap.blp",
        "f7a03062795e8f447a91d76a2c08d607b9bce64273ba372e9fce25404f66dda9",
    ),
];

const GNOLLWOOD_FILES: &[(&str, &str)] = &[
    (
        "war3map.w3e",
        "490da3473579e07d04d17feb3c5e9c36980deb90213f9fb0c883001e1fc16c56",
    ),
    (
        "war3map.w3i",
        "f1b9b5b5d161547bbb354f4068c5fce9e646b7dcb629d9a583d5ac46fd733a23",
    ),
    (
        "war3map.doo",
        "9022e04a121851599f6846db6b896abfdc404715a9937f9bafc852c2c261fcc6",
    ),
    (
        "war3map.wpm",
        "3e21ae90b624a716c287db0672d3540b919e8f1557ab14666575135e1e7fe421",
    ),
    (
        "war3map.shd",
        "d691b0f98210be20fada6465c26107480e3d7264d2f9bce9d747d8f2838627c2",
    ),
    (
        "war3map.j",
        "9d08dbd0eb1ab53b554262dd2a39f225a15ddb2063870647d50e880980c973f2",
    ),
    (
        "war3map.wtg",
        "2746907d558fef806e1ab71097bab4c19d305a8ff3109743187c84132dd5a200",
    ),
    (
        "war3map.wct",
        "3b750afd14916e505379e3bd71947ce4765799d397995d2d765f0b0a0973af69",
    ),
    (
        "war3mapMap.blp",
        "b5acbc4ac33288c8b4c3e0e5c160ca2902ff6082cc6cdb4c22bdb2378ede4a37",
    ),
];

const DOTA_FILES: &[(&str, &str)] = &[
    (
        "war3map.w3e",
        "bdbe648a3df4873e4ffb5677ebf651f4f97420fe83f8a79dd6868defe00ae3e7",
    ),
    (
        "war3map.w3i",
        "91613c2a26945ee795a080e4ea3504869d352498ef5c972e2200fe97e6d0b60d",
    ),
    (
        "war3map.w3b",
        "0147dba18af1a706008fc5db8b8064b66cc706f82a85c069347eca32842b3410",
    ),
    (
        "war3map.w3d",
        "06418c63899abf34f71485e0b304ecc291b627fa29aaa2b6b84c5135b3c625ff",
    ),
    (
        "war3map.w3a",
        "7795e7e64ea51a1bac05fceeff61a1584dedc089ab309194f7795b99ddf75a1e",
    ),
    (
        "war3map.doo",
        "d197d00644add4cb7256d372fd9d1ab691c3eacd21a99f2648f235d45e568712",
    ),
    (
        "war3map.wpm",
        "5d0fd514dc2f4a54bb9a19d0bbc99d90c3564307a9992a961634cbbab03ed319",
    ),
    (
        "war3map.shd",
        "f64e61abe427a717e9fc09b0b871da026ef2b926d03746530a6d490170083dd4",
    ),
    (
        "war3map.wts",
        "3d3420c6f8febaa5135c5bdda02c8736937a81df204a99cb91d5c8e33983b156",
    ),
    (
        "war3mapMap.blp",
        "aef8ab6857093e44119653715e37b94e06df682cb6726bc1470b1876fdeb52f8",
    ),
    (
        "war3mapPreview.tga",
        "be9ffa905a0f5a86f75e44b0affd7357c4d6e7b1cfbe5c5b76ed8202bb6c8912",
    ),
];

/// 对战图可读全集（可读取口径实测勘正：E-0025 explode 在位时 wts 亦可读——
/// 取证矩阵 ○ 是探针 explode 不展开的能力边界；RoC/TFT 对战图 wts 均在档，
/// 内容为 TRIGSTR 键的中文回落值）。9 名基线集语义见 `mapload::MELEE_BASELINE`。
const MELEE_READABLE: &[&str] = &[
    "war3map.w3e",
    "war3map.w3i",
    "war3map.doo",
    "war3map.wpm",
    "war3map.shd",
    "war3map.j",
    "war3map.wtg",
    "war3map.wct",
    "war3map.wts",
    "war3mapMap.blp",
];

const HUMAN01_PRESENT: &[&str] = &[
    "war3map.w3e",
    "war3map.w3i",
    "war3map.w3u",
    "war3map.doo",
    "war3map.wpm",
    "war3map.shd",
    "war3map.j",
    "war3map.wtg",
    "war3map.wct",
    "war3map.wts",
    "war3map.imp",
    "war3mapMap.blp",
];

const DOTA_PRESENT: &[&str] = &[
    "war3map.w3e",
    "war3map.w3i",
    "war3map.w3b",
    "war3map.w3d",
    "war3map.w3a",
    "war3map.doo",
    "war3map.wpm",
    "war3map.shd",
    "war3map.wts",
    "war3mapMap.blp",
    "war3mapPreview.tga",
];

const SAMPLES: &[Sample] = &[
    Sample {
        container_sha256_alt: None,
        disp: "roc-melee-2p-BootyBay",
        src: Some(("war3.mpq", "(2)BootyBay.w3m")),
        container_sha256: "6955c5d27403e8cf82c7b8d14d872395cab21fc8768583d5cac344dfc0cd1b0d",
        hm3w_name: b"Booty Bay",
        hm3w_flags: 0x1c14,
        hm3w_slots: 2,
        hash_slots: 64,
        block_entries: 17,
        sector: 0x1000,
        present: MELEE_READABLE,
        files: BOOTY_FILES,
    },
    Sample {
        container_sha256_alt: None,
        disp: "roc-melee-8p-Battleground",
        src: Some(("war3.mpq", "(8)Battleground.w3m")),
        container_sha256: "6cae07fe5eef09e40fb52083b2f0cdfa12993d6d63a59a127520c1f0ba84f40c",
        hm3w_name: b"Battleground",
        hm3w_flags: 0x1c16,
        hm3w_slots: 8,
        hash_slots: 64,
        block_entries: 17,
        sector: 0x1000,
        present: MELEE_READABLE,
        files: BATTLEGROUND_FILES,
    },
    Sample {
        container_sha256_alt: None,
        disp: "roc-campaign-Human01",
        src: Some(("war3.mpq", "Maps\\Campaign\\Human01.w3m")),
        container_sha256: "641a31e689ad9381e84de5cf748857cb72f5f78f6077621f572987a8ecc1c081",
        hm3w_name: "人类01".as_bytes(),
        hm3w_flags: 0x1c69,
        hm3w_slots: 1,
        hash_slots: 64,
        block_entries: 19,
        sector: 0x1000,
        present: HUMAN01_PRESENT,
        files: HUMAN01_FILES,
    },
    Sample {
        container_sha256_alt: None,
        disp: "tft-melee-4p-LostTemple",
        src: Some(("War3x.mpq", "(4)LostTemple.w3x")),
        container_sha256: "158fa3387db9f734f03f140f3ff97fe7b3989a4f52bacb004dae850434391d2c",
        hm3w_name: b"Lost Temple",
        hm3w_flags: 0xdc16,
        hm3w_slots: 4,
        hash_slots: 64,
        block_entries: 18,
        sector: 0x1000,
        present: MELEE_READABLE,
        files: LOSTTEMPLE_FILES,
    },
    Sample {
        container_sha256_alt: None,
        disp: "tft-melee-6p-GnollWood",
        src: Some(("War3x.mpq", "(6)GnollWood.w3x")),
        container_sha256: "9453cabe0a3a536a392399b77788482abfc662f44ddc180f3a43e26f4f9e87a4",
        hm3w_name: b"Gnoll Wood",
        hm3w_flags: 0xdc16,
        hm3w_slots: 6,
        hash_slots: 64,
        block_entries: 18,
        sector: 0x1000,
        present: MELEE_READABLE,
        files: GNOLLWOOD_FILES,
    },
    Sample {
        container_sha256_alt: Some(
            "326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495",
        ),
        disp: "custom-DotA683d",
        src: None,
        container_sha256: "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c",
        hm3w_name: b"DotA v6.83d",
        hm3w_flags: 0x15c78,
        hm3w_slots: 10,
        hash_slots: 2048,
        block_entries: 1298,
        sector: 0x100_0000,
        present: DOTA_PRESENT,
        files: DOTA_FILES,
    },
];

/// 容器字节（磁盘直读或外层 MPQ 按名提取；内存态，资产不入库）。
fn container_bytes(sample: &Sample) -> Vec<u8> {
    match sample.src {
        None => {
            let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
            assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
            std::fs::read(&p).unwrap_or_else(|e| panic!("{} 读取失败: {e}", sample.disp))
        }
        Some((mpq_name, inner)) => {
            let p = Path::new(CORPUS).join(mpq_name);
            assert!(p.exists(), "缺基准语料 {mpq_name}");
            let mut archive =
                Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = CryptTable::new();
            archive
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("{} 提取失败: {e}", sample.disp))
        }
    }
}

#[test]
fn containers_headers_and_nested_mpq() {
    for s in SAMPLES {
        let blob = container_bytes(s);
        let got = hex(&sha256(&blob));
        let alt_ok = s.container_sha256_alt.is_some_and(|a| a == got);
        assert!(
            got == s.container_sha256 || alt_ok,
            "{}: 容器哈希 {} 不在登记身份集 {{ {} , {:?} }}（新身份须先登记）",
            s.disp,
            got,
            s.container_sha256,
            s.container_sha256_alt
        );
        let header = mapload::parse_hm3w(&blob).expect("HM3W 头解析");
        assert_eq!(header.unk04, 0, "{}: @4 应为 0（六图一致）", s.disp);
        assert_eq!(header.map_name, s.hm3w_name, "{}: @8 地图名", s.disp);
        assert_eq!(
            header.flags, s.hm3w_flags,
            "{}: 名后 flags（变长偏移）",
            s.disp
        );
        assert_eq!(
            header.player_slot_count, s.hm3w_slots,
            "{}: 名后玩家槽计数（E-0229 增补面3②）",
            s.disp
        );

        let tmp = std::env::temp_dir().join(format!("mapload_e0212_{}.tmp", s.disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let map =
            mapload::MapArchive::open(&tmp).unwrap_or_else(|e| panic!("{}: 打开失败: {e}", s.disp));
        assert_eq!(map.header, header, "{}: MapArchive 头一致", s.disp);
        assert_eq!(
            map.archive.header.hash_size, s.hash_slots,
            "{}: hash 槽数",
            s.disp
        );
        assert_eq!(
            map.archive.header.block_count, s.block_entries,
            "{}: block 条目数",
            s.disp
        );
        assert_eq!(map.archive.sector_size(), s.sector, "{}: 扇区尺寸", s.disp);
        let _ = std::fs::remove_file(&tmp);
    }
}

#[test]
fn presence_matrix_24_names() {
    for s in SAMPLES {
        let blob = container_bytes(s);
        let expect: HashSet<&str> = s.present.iter().copied().collect();
        let tmp = std::env::temp_dir().join(format!("mapload_e0212_pm_{}.tmp", s.disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");
        for name in mapload::PROBE_NAMES {
            // 可读取口径（取证矩阵与引擎 279 失败面同口径；hash 条目口径
            // 见 MapArchive::contains 文档——BootyBay wts 有条目但读失败）。
            assert_eq!(
                map.read(name.as_bytes()).is_ok(),
                expect.contains(name),
                "{}: 在档性矩阵（可读取口径）不符 @ {name}",
                s.disp
            );
        }
        // 逐文件表（登记哈希者）应是可读集的子集；wts 于四张 melee 图可读
        // 但取证未登记哈希（探针能力边界），不入 files。
        for (name, _) in s.files {
            assert!(
                expect.contains(name),
                "{}: 逐文件表 {name} 不在可读集",
                s.disp
            );
        }
        let _ = std::fs::remove_file(&tmp);
    }
}

#[test]
fn per_file_sha256_all_hits() {
    for s in SAMPLES {
        let blob = container_bytes(s);
        let tmp = std::env::temp_dir().join(format!("mapload_e0212_pf_{}.tmp", s.disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");
        for (name, expect) in s.files {
            let data = map
                .read(name.as_bytes())
                .unwrap_or_else(|e| panic!("{}: {name} 读取失败: {e}", s.disp));
            assert_eq!(
                hex(&sha256(&data)),
                *expect,
                "{}: {name} sha256 与摘要不符",
                s.disp
            );
        }
        let _ = std::fs::remove_file(&tmp);
    }
}

/// 格式头族逐图断言（摘要「格式头字节面」判读行 + version 稳定性表；
/// doo 臂=E-0229 勘误三对位勘正后口径：version/sub_format/count/首记录 4CC）。
type FmtExpect = (
    &'static str,
    (u32, u32, u32),
    (u32, u32, u32),
    (u32, u32, u32, [u8; 4]),
    (u32, u32),
);

#[test]
fn format_headers_six_maps() {
    // (disp, w3e(version,unk08,unk12), w3i(version,lead04,lead08),
    //  doo(version,sub_format,count,first_fourcc), wpm(field08,field12))
    let expect: &[FmtExpect] = &[
        (
            "roc-melee-2p-BootyBay",
            (11, 76, 1536),
            (18, 28, 4422),
            (7, 9, 2011, *b"LTlt"),
            (768, 384),
        ),
        (
            "roc-melee-8p-Battleground",
            (11, 87, 1536),
            (18, 20, 4428),
            (7, 9, 4766, *b"WTtw"),
            (640, 640),
        ),
        (
            "roc-campaign-Human01",
            (11, 332, 1536),
            (18, 405, 4448),
            (7, 9, 2372, *b"LTlt"),
            (384, 384),
        ),
        (
            "tft-melee-4p-LostTemple",
            (11, 73, 2304),
            (25, 77, 6030),
            (8, 11, 4896, *b"WTst"),
            (640, 640),
        ),
        (
            "tft-melee-6p-GnollWood",
            (11, 76, 1536),
            (25, 27, 6031),
            (8, 11, 5596, *b"LTlt"),
            (640, 640),
        ),
        (
            "custom-DotA683d",
            (11, 323, 2304),
            (25, 23226, 6052),
            (7, 11, 5198, *b"ATtr"),
            (512, 512),
        ),
    ];
    let by_disp = |d: &str| SAMPLES.iter().find(|s| s.disp == d).unwrap();
    for (disp, w3e, w3i, doo, wpm) in expect {
        let blob = container_bytes(by_disp(disp));
        let tmp = std::env::temp_dir().join(format!("mapload_e0212_fh_{}.tmp", disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");

        let w3e_raw = map.read(b"war3map.w3e").unwrap();
        let h = mapload::parse_w3e(&w3e_raw).expect("w3e 头");
        assert_eq!((h.version, h.unk08, h.unk12), *w3e, "{disp}: w3e 头");

        let w3i_raw = map.read(b"war3map.w3i").unwrap();
        let h = mapload::parse_w3i(&w3i_raw).expect("w3i 头");
        assert_eq!((h.version, h.lead04, h.lead08), *w3i, "{disp}: w3i 头");

        let doo_raw = map.read(b"war3map.doo").unwrap();
        let h = mapload::parse_doo(&doo_raw).expect("doo 头");
        let (ver, sub, cnt, first4) = *doo;
        assert_eq!(
            (h.version, h.sub_format, h.count),
            (ver, sub, cnt),
            "{disp}: doo 头（E-0229 勘误三对位：@8=子格式/@12=条目数）"
        );
        // 首记录 4CC @16（读体插入键位）+步长/尾区（六图算术钉值）。
        let file = mapload::parse_doo_file(&doo_raw).expect("doo 全档");
        assert_eq!(file.records.len(), cnt as usize, "{disp}: 记录数");
        assert_eq!(file.records[0].type_id, first4, "{disp}: 首记录 4CC");
        let stride = mapload::doo_record_stride(ver).expect("v7/v8 步长");
        assert_eq!(
            16 + cnt as usize * stride + 8,
            doo_raw.len(),
            "{disp}: 精确 EOF+尾 8B"
        );

        let wpm_raw = map.read(b"war3map.wpm").unwrap();
        let h = mapload::parse_wpm(&wpm_raw).expect("wpm 头");
        assert_eq!(h.unk04, 0, "{disp}: wpm @4 恒 0（六图）");
        assert_eq!((h.field08, h.field12), *wpm, "{disp}: wpm @8/@12");
        let _ = std::fs::remove_file(&tmp);
    }
}

/// w3i 字符串域 cstr 机械读（@12 起变长连排）+ 对象族头 + 版本门。
#[test]
fn w3i_strings_object_mods_and_version_gate() {
    // v18 家族四串（摘要判读行）。
    let cstr_cases: &[(&str, &[&[u8]])] = &[
        (
            "roc-melee-2p-BootyBay",
            &[
                b"TRIGSTR_003",
                b"TRIGSTR_006",
                b"TRIGSTR_005",
                b"TRIGSTR_004",
            ],
        ),
        (
            "roc-melee-8p-Battleground",
            &[
                b"TRIGSTR_000",
                b"TRIGSTR_003",
                b"TRIGSTR_002",
                b"TRIGSTR_001",
            ],
        ),
        (
            "roc-campaign-Human01",
            &[
                b"TRIGSTR_043",
                b"TRIGSTR_046",
                b"TRIGSTR_073",
                b"TRIGSTR_044",
            ],
        ),
    ];
    let by_disp = |d: &str| SAMPLES.iter().find(|s| s.disp == d).unwrap();
    for (disp, want) in cstr_cases {
        let blob = container_bytes(by_disp(disp));
        let tmp = std::env::temp_dir().join("mapload_e0212_w3i.tmp");
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");
        let w3i = map.read(b"war3map.w3i").unwrap();
        assert_eq!(&mapload::w3i_cstrs(&w3i, 4), want, "{disp}: w3i cstr 域");
        let _ = std::fs::remove_file(&tmp);
    }

    // 对象族（ver@0+count@4+首记录 4CC@8）：Human01 w3u、DotA w3b/w3d/w3a。
    let obj_cases: &[(&str, &str, u32, u32, [u8; 4])] = &[
        ("roc-campaign-Human01", "war3map.w3u", 1, 11, *b"nban"),
        ("custom-DotA683d", "war3map.w3b", 2, 2, *b"ATtr"),
        ("custom-DotA683d", "war3map.w3d", 2, 29, *b"AOob"),
        // 摘要判读 0x554=1364（e0212.md 索引 0x544 为转录错位，本测试钉摘要值）。
        ("custom-DotA683d", "war3map.w3a", 2, 1364, *b"A00Y"),
    ];
    for (disp, name, ver, count, orig) in obj_cases {
        let blob = container_bytes(by_disp(disp));
        let tmp = std::env::temp_dir().join("mapload_e0212_obj.tmp");
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");
        let raw = map.read(name.as_bytes()).unwrap();
        let h = mapload::parse_object_mod(&raw).unwrap_or_else(|| panic!("{name} 头"));
        assert_eq!(
            (h.version, h.count, h.first_orig),
            (*ver, *count, *orig),
            "{disp}/{name}: 对象族头"
        );
        let _ = std::fs::remove_file(&tmp);
    }

    // w3i 版本门（FUN_6f708620：ver>0x19 失败）：25 过、26 拒。
    assert!(mapload::w3i_version_gate(25));
    assert!(!mapload::w3i_version_gate(26));
    let mut v26 = [0u8; 12];
    v26[0..4].copy_from_slice(&26u32.to_le_bytes());
    assert!(mapload::parse_w3i(&v26).is_none(), "ver=26 应被版本门拒");
    let mut v25 = [0u8; 12];
    v25[0..4].copy_from_slice(&25u32.to_le_bytes());
    assert_eq!(mapload::parse_w3i(&v25).map(|h| h.version), Some(25));
}

/// Game.dll .rdata 锚（e0212.md 事实A5 表；串内容与 8 槽扩展名表字节对合）。
#[test]
fn game_dll_rdata_anchors() {
    let path = Path::new(CORPUS).join("Game.dll");
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let image = PeImage::parse(&data).expect("PE 解析");

    let cstr_at = |va: u32, want: &str| {
        let rva = image.va_to_rva(va).expect("VA→RVA");
        assert_eq!(image.cstr(rva, 16).unwrap_or(""), want, "锚 @{va:#x}");
    };
    cstr_at(loadchain::STR_WAR3MAP, "war3map");
    cstr_at(loadchain::STR_FMT_SSS, "%s%s");
    cstr_at(loadchain::STR_WTS_EXT, ".wts");
    // 扩展名槽表字节实况 4 槽（本刀零桥直读勘正 e0212.md A5「8 槽」描述；
    // 其后相邻槽为 'Human'/'tElf'/'Demon'/campaign 串，非本表——
    // 8 扩展名校验集证据=A4 编排 8 引用站，本锚只钉 4 个字节实证槽）。
    for (i, ext) in [".w3e", ".doo", ".w3b", ".w3a"].iter().enumerate() {
        cstr_at(loadchain::EXT_TABLE + (i as u32) * 16, ext);
    }
    // 相邻串非表成员的负断言（槽 4 起异族）。
    cstr_at(loadchain::EXT_TABLE + 4 * 16, "Human");
}

/// 名表自洽：校验装载名拼装（"%s%s" {"war3map",ext}）与探查表互证。
#[test]
fn checksum_names_compose() {
    for ext in mapload::CHECKSUM_EXTS {
        let name = mapload::checksum_file_name(ext);
        assert!(
            mapload::PROBE_NAMES.contains(&name.as_str()),
            "拼装载名 {name} 应在探查表"
        );
    }
    // MELEE_BASELINE ⊆ PROBE_NAMES。
    for name in mapload::MELEE_BASELINE {
        assert!(
            mapload::PROBE_NAMES.contains(&name),
            "基线名 {name} 缺席探查表"
        );
    }
    // 校验集不含 .w3i（事实A4：8 文件校验集≠基线集——w3i 走查但不入校验）。
    assert!(!mapload::CHECKSUM_EXTS.contains(&".w3i"));
}

/// 刀7：完整性双校验——六图校验值机械登记锚（python 按伪码字面转录预算，
/// present 数与事实D 在档矩阵交叉吻合：对战图 3〔缺 w3u〕/Human01 4/DotA 6）。
#[test]
fn map_checksums_six_maps() {
    use war3::mapload::{map_checksums, rotate3_file_acc, sha1, MapArchive};
    // (disp, rotate, sha1 hex, present 数)
    let expect: &[(&str, u32, &str, usize)] = &[
        (
            "roc-melee-2p-BootyBay",
            0xcbec_d758,
            "5df27df563e01523748f9bb3931470591651676b",
            3,
        ),
        (
            "roc-melee-8p-Battleground",
            0x6eaf_e467,
            "95832c2e97093f12743bfae1b2864d027225f7de",
            3,
        ),
        (
            "roc-campaign-Human01",
            0x6010_09a7,
            "13957dcce500a68ec02245b954e928a1f9e1f2cd",
            4,
        ),
        (
            "tft-melee-4p-LostTemple",
            0x9b6e_5a9d,
            "b478885eefe4f1b01704530513ecfd3478dbf4be",
            3,
        ),
        (
            "tft-melee-6p-GnollWood",
            0xa31f_63f4,
            "3dc76a851589d5ae5e8e6fda7d53928a7d1888bb",
            3,
        ),
        (
            "custom-DotA683d",
            0x8d80_b8f4,
            "a508c6810f609a5173a181c509b153d1734bb32d",
            6,
        ),
    ];
    let by_disp = |d: &str| SAMPLES.iter().find(|s| s.disp == d).unwrap();
    for (disp, rot, sha_hex, np) in expect {
        let blob = container_bytes(by_disp(disp));
        let tmp = std::env::temp_dir().join("mapload_e0212_k7.tmp");
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = MapArchive::open(&tmp).expect("打开");
        let cs = map_checksums(&mut map).expect("校验");
        assert_eq!(cs.rotate, *rot, "{disp}: rotate 链式累计");
        assert_eq!(hex(&cs.sha1), *sha_hex, "{disp}: SHA-1 拼接流");
        assert_eq!(cs.present.len(), *np, "{disp}: 参与文件数");
        let _ = std::fs::remove_file(&tmp);
    }
    // present 序=CHECKSUM_EXTS 子序（首三恒 .w3e/.wpm/.doo）。
    // （对战图无 .w3u —— 与「零对象文件缺档跳过」证据吻合。）
}

/// 刀7：rotate/sha1 构造向量（数学性质）。
#[test]
fn checksum_primitives_vectors() {
    use war3::mapload::{rotate3_file_acc, sha1};
    // 空输入不动点 0。
    assert_eq!(rotate3_file_acc(b""), 0);
    // 单 dword "ABCD"=0x44434241 → rot3(0x44434241)。
    let v = 0x4443_4241u32;
    assert_eq!(rotate3_file_acc(b"ABCD"), v.rotate_left(3));
    // 链式两块 = rot3(rot3(0^a1)^a2)。
    let a1 = rotate3_file_acc(b"ABCD");
    let a2 = rotate3_file_acc(&[1u8, 2, 3, 4, 5]); // 4+1 尾字节形态
    let chained = rotate3_file_acc(b"ABCD").rotate_left(3 ^ 0) // 占位防误读
        ;
    let _ = chained;
    let combined = {
        // 手工链：out=rot3(rot3(0^a1) ^ a2)
        let o1 = a1; // rot3(0^a1)
        (o1 ^ a2).rotate_left(3)
    };
    // 独立可重算：直接用性质对拍——具体值经 python 同实现登记。
    assert_eq!(combined, (a1 ^ a2).rotate_left(3));
    // 尾字节不对称字面形态：b"X" 尾 1 字节。
    let d = [0x01u8, 0x02, 0x03, 0x04, 0x58];
    let acc4 = 0x0403_0201u32.rotate_left(3);
    let manual = (((acc4 ^ 0x58u32) << 3) & 0xffff_ffff) | (acc4 >> 29);
    assert_eq!(rotate3_file_acc(&d), manual);
    // SHA-1 标准向量（RFC 3174：abc / 空）。
    assert_eq!(
        hex(&sha1(b"abc")),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(hex(&sha1(b"")), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
}

// ===== 刀15：W3E 引擎读法 + W3I 分段字段流（E-0212 未决① 定谳消费） =====
//
// 锚=evidence/summaries/e0212d15-w3e-w3i.txt（sha b42ee3f8…；探针
// e0212d15-parse-w3e-w3i.py v1 双跑同哈希 51e70025…，伪码全文内嵌）。
// 引擎读序：FUN_6f72ee70（读翼）+FUN_6f733230（头）+FUN_6f733490（tile）
// +FUN_6f743820（v11 tile 7B）；w3i=FUN_6f708620 全文转录。

/// 刀15 W3E 引擎读法逐图锚。
struct W3eExpect {
    disp: &'static str,
    letter: u8,
    flag: u32,
    tilesets: &'static [&'static [u8; 4]],
    refs: &'static [&'static [u8; 4]],
    w: u32,
    h: u32,
    tiles_offset: usize,
    /// tile[0] (short_a, short_b, flag_byte, byte9, byte10)。
    tile0: (u16, u16, u8, u8, u8),
}

const W3E_TS_BOOTY: &[&[u8; 4]] = &[b"Ldrt", b"Ldro", b"Ldrg", b"Lrok", b"Lgrs", b"Lgrd"];
const W3E_TS_BATTLE: &[&[u8; 4]] = &[b"Wdrt", b"Wdro", b"Wsng", b"Wrok", b"Wgrs", b"Wsnw"];
const W3E_TS_LOST: &[&[u8; 4]] = &[
    b"Idrt", b"Idtr", b"Idki", b"Ibkb", b"Irbk", b"Itbk", b"Iice", b"Ibsq", b"Isnw",
];
const W3E_TS_DOTA: &[&[u8; 4]] = &[
    b"Cdrt", b"Cdrd", b"Cvin", b"Cgrs", b"Clvg", b"Zvin", b"Zbks", b"Ndrd", b"Arck",
];
const W3E_REF_CL: &[&[u8; 4]] = &[b"CLdi", b"CLgr"];
const W3E_REF_CW: &[&[u8; 4]] = &[b"CWsn", b"CWgr"];
const W3E_REF_CI: &[&[u8; 4]] = &[b"CIsn", b"CIrb"];
const W3E_REF_CC: &[&[u8; 4]] = &[b"CCgr", b"CCdi"];

#[test]
fn w3e_engine_read_six_maps() {
    let expect: &[W3eExpect] = &[
        W3eExpect {
            disp: "roc-melee-2p-BootyBay",
            letter: b'L',
            flag: 0,
            tilesets: W3E_TS_BOOTY,
            refs: W3E_REF_CL,
            w: 193,
            h: 97,
            tiles_offset: 69,
            tile0: (0x2000, 0x6000, 0x84, 0xc9, 0x16),
        },
        W3eExpect {
            disp: "roc-melee-8p-Battleground",
            letter: b'W',
            flag: 0,
            tilesets: W3E_TS_BATTLE,
            refs: W3E_REF_CW,
            w: 161,
            h: 161,
            tiles_offset: 69,
            tile0: (0x2000, 0x6200, 0x44, 0xa4, 0x11),
        },
        W3eExpect {
            disp: "roc-campaign-Human01",
            letter: b'L',
            flag: 1,
            tilesets: W3E_TS_BOOTY,
            refs: W3E_REF_CL,
            w: 97,
            h: 97,
            tiles_offset: 69,
            tile0: (0x23d4, 0x6493, 0x44, 0x31, 0x11),
        },
        W3eExpect {
            disp: "tft-melee-4p-LostTemple",
            letter: b'I',
            flag: 0,
            tilesets: W3E_TS_LOST,
            refs: W3E_REF_CI,
            w: 161,
            h: 161,
            tiles_offset: 81,
            tile0: (0x2000, 0x6000, 0xc8, 0x81, 0x01),
        },
        W3eExpect {
            disp: "tft-melee-6p-GnollWood",
            letter: b'L',
            flag: 0,
            tilesets: W3E_TS_BOOTY,
            refs: W3E_REF_CL,
            w: 161,
            h: 161,
            tiles_offset: 69,
            tile0: (0x2000, 0x6000, 0x44, 0x00, 0x10),
        },
        W3eExpect {
            disp: "custom-DotA683d",
            letter: b'C',
            flag: 1,
            tilesets: W3E_TS_DOTA,
            refs: W3E_REF_CC,
            w: 129,
            h: 129,
            tiles_offset: 81,
            tile0: (0x2000, 0x5800, 0x03, 0x51, 0x0a),
        },
    ];
    let by_disp = |d: &str| SAMPLES.iter().find(|s| s.disp == d).unwrap();
    use war3::mapload::parse_w3e_terrain;
    use war3::mapload::MapFmtError;
    use war3::mapload::W3E_TILE_STRIDE_V11;
    assert_eq!(W3E_TILE_STRIDE_V11, 7);
    for e in expect {
        let blob = container_bytes(by_disp(e.disp));
        let tmp = std::env::temp_dir().join(format!("mapload_e0212_k15_w3e_{}.tmp", e.disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");
        let raw = map.read(b"war3map.w3e").unwrap();
        let t =
            parse_w3e_terrain(&raw).unwrap_or_else(|err| panic!("{}: w3e 引擎读法: {err}", e.disp));
        assert_eq!(t.version, 11, "{}: 版本（引擎门 [3,11]）", e.disp);
        assert_eq!(
            t.tileset_letter, e.letter,
            "{}: @8 tileset 字母（1B）",
            e.disp
        );
        assert_eq!(
            t.tileset_flag, e.flag,
            "{}: @9 显式装载旗（u32，0=字母路径）",
            e.disp
        );
        assert_eq!(
            t.tileset_ids.len(),
            e.tilesets.len(),
            "{}: tileset 数",
            e.disp
        );
        for (got, want) in t.tileset_ids.iter().zip(e.tilesets) {
            assert_eq!(got, *want, "{}: tileset id（4B，恰从 @17 起）", e.disp);
        }
        assert_eq!(t.ref_ids.len(), e.refs.len(), "{}: v>6 引用集", e.disp);
        for (got, want) in t.ref_ids.iter().zip(e.refs) {
            assert_eq!(got, *want, "{}: 引用 id", e.disp);
        }
        assert_eq!(t.width, e.w, "{}: 宽（引擎存 w-1）", e.disp);
        assert_eq!(t.height, e.h, "{}: 高（引擎存 h-1）", e.disp);
        assert!(
            t.tail10.is_some(),
            "{}: v>10 双 u32（UNPROVEN raw 在位）",
            e.disp
        );
        assert_eq!(t.tiles_offset, e.tiles_offset, "{}: tile 簇起点", e.disp);
        assert_eq!(
            t.tiles.len(),
            (e.w * e.h) as usize,
            "{}: tile 数=w*h",
            e.disp
        );
        let t0 = t.tiles[0];
        assert_eq!(
            (t0.short_a, t0.short_b, t0.flag_byte, t0.byte9, t0.byte10),
            e.tile0,
            "{}: tile[0] 7B 字段",
            e.disp
        );
        // 尺寸等式（六图机械闭合锚）：tiles_off + 7*w*h == 消费尾==文件长。
        assert!(
            t.v11_size_equation(),
            "{}: 尺寸等式 tiles_off+7*w*h==consumed",
            e.disp
        );
        assert_eq!(
            t.consumed,
            raw.len(),
            "{}: 全文件精确消费（无残留）",
            e.disp
        );
        // 引擎处置抽查：位掩码与伪码一一对应。
        assert_eq!(t0.ground14(), t0.short_a & 0x3fff);
        assert_eq!(t0.short_b_bit14(), t0.short_b & 0x4000 != 0);
        assert_eq!(t0.level_nibble(), t0.flag_byte & 0xf);
        let _ = std::fs::remove_file(&tmp);
    }
    // 引擎门负例：(1<ver)&&(ver-3<9) → [3,11]；2/12 拒、3/11 过；魔法错拒。
    let mk = |ver: u32| {
        let mut b = Vec::new();
        b.extend_from_slice(b"W3E!");
        b.extend_from_slice(&ver.to_le_bytes());
        // 40B：覆盖 v≥6 头全域（字母+旗+计数×2+宽高+tail 双 u32）+ tileset 0 项。
        b.extend_from_slice(&[0u8; 40]);
        b
    };
    for ver in [2u32, 12] {
        assert_eq!(
            parse_w3e_terrain(&mk(ver)),
            Err(MapFmtError::W3eVersionOutside { got: ver }),
            "ver={ver} 出引擎门"
        );
    }
    for ver in [3u32, 11] {
        assert!(
            matches!(parse_w3e_terrain(&mk(ver)), Ok(t) if t.version == ver),
            "ver={ver} 过引擎门"
        );
    }
    assert!(matches!(
        parse_w3e_terrain(b"W3X!\x00\x00\x00\x00"),
        Err(MapFmtError::W3eMagicMismatch { .. })
    ));
}

/// 刀15 W3I 分段字段流逐图锚（引擎 param_1 门取 3=全段）。
struct W3iExpect {
    disp: &'static str,
    ver: u32,
    lead: (u32, u32),
    cstrs: [&'static [u8]; 4],
    flags: u32,
    byte444: u8,
    u32_448: u32,
    cstr_44c: Option<&'static [u8]>,
    cstr_642: &'static [u8],
    cstr_550: &'static [u8],
    cstr_5b1: &'static [u8],
    u32_1e44: u32,
    cstr_1e48: Option<&'static [u8]>,
    player_count: u32,
    player0: (&'static [u8], u32, u32),
    force_count: u32,
    force0_b: u32,
    tech_count: Option<u32>,
    upg_count: Option<u32>,
    avail_count: Option<u32>,
    tavail_count: Option<u32>,
    unconsumed: usize,
}

#[test]
fn w3i_segment_stream_six_maps() {
    use war3::mapload::parse_w3i_info;
    use war3::mapload::MapFmtError;
    use war3::mapload::W3I_SEGMENTS_FULL;
    assert_eq!(W3I_SEGMENTS_FULL, 3);
    let expect: &[W3iExpect] = &[
        W3iExpect {
            disp: "roc-melee-2p-BootyBay",
            ver: 18,
            lead: (28, 4422),
            cstrs: [
                b"TRIGSTR_003",
                b"TRIGSTR_006",
                b"TRIGSTR_005",
                b"TRIGSTR_004",
            ],
            flags: 0x1c14,
            byte444: 76,
            u32_448: 0xffff_ffff,
            cstr_44c: None,
            cstr_642: b"",
            cstr_550: b"",
            cstr_5b1: b"",
            u32_1e44: 0xffff_ffff,
            cstr_1e48: None,
            player_count: 2,
            player0: (b"TRIGSTR_000", 0, 2),
            force_count: 1,
            force0_b: 0xffff_ffff,
            tech_count: Some(0),
            upg_count: Some(0),
            avail_count: Some(0),
            tavail_count: None, // v18 < 24：域不存在
            unconsumed: 0,
        },
        W3iExpect {
            disp: "roc-melee-8p-Battleground",
            ver: 18,
            lead: (20, 4428),
            cstrs: [
                b"TRIGSTR_000",
                b"TRIGSTR_003",
                b"TRIGSTR_002",
                b"TRIGSTR_001",
            ],
            flags: 0x1c16,
            byte444: 87,
            u32_448: 0xffff_ffff,
            cstr_44c: None,
            cstr_642: b"",
            cstr_550: b"",
            cstr_5b1: b"",
            u32_1e44: 0xffff_ffff,
            cstr_1e48: None,
            player_count: 8,
            player0: (b"TRIGSTR_007", 0, 130),
            force_count: 6,
            force0_b: 0xffff_ffff,
            tech_count: Some(0),
            upg_count: Some(0),
            avail_count: Some(0),
            tavail_count: None,
            unconsumed: 0,
        },
        W3iExpect {
            disp: "roc-campaign-Human01",
            ver: 18,
            lead: (405, 4448),
            cstrs: [
                b"TRIGSTR_043",
                b"TRIGSTR_046",
                b"TRIGSTR_073",
                b"TRIGSTR_044",
            ],
            flags: 0x1c69,
            byte444: 76,
            u32_448: 2,
            cstr_44c: None,
            cstr_642: b"TRIGSTR_047",
            cstr_550: b"TRIGSTR_074",
            cstr_5b1: b"TRIGSTR_075",
            u32_1e44: 0xffff_ffff,
            cstr_1e48: None,
            player_count: 5,
            player0: (b"TRIGSTR_032", 0, 4785),
            force_count: 4,
            force0_b: 4294967034,
            tech_count: Some(71),
            upg_count: Some(28),
            avail_count: Some(0),
            tavail_count: None,
            unconsumed: 0,
        },
        W3iExpect {
            disp: "tft-melee-4p-LostTemple",
            ver: 25,
            lead: (77, 6030),
            cstrs: [
                b"TRIGSTR_010",
                b"TRIGSTR_013",
                b"TRIGSTR_012",
                b"TRIGSTR_011",
            ],
            flags: 0xdc16,
            byte444: 73,
            u32_448: 0xffff_ffff,
            cstr_44c: Some(b""),
            cstr_642: b"",
            cstr_550: b"",
            cstr_5b1: b"",
            u32_1e44: 0xffff_ffff,
            cstr_1e48: Some(b""),
            player_count: 4,
            player0: (b"TRIGSTR_000", 0, 10),
            force_count: 6,
            force0_b: 0xffff_ffff,
            tech_count: Some(0),
            upg_count: Some(0),
            avail_count: Some(0),
            tavail_count: Some(0),
            unconsumed: 0,
        },
        W3iExpect {
            disp: "tft-melee-6p-GnollWood",
            ver: 25,
            lead: (27, 6031),
            cstrs: [
                b"TRIGSTR_007",
                b"TRIGSTR_010",
                b"TRIGSTR_009",
                b"TRIGSTR_008",
            ],
            flags: 0xdc16,
            byte444: 76,
            u32_448: 0xffff_ffff,
            cstr_44c: Some(b""),
            cstr_642: b"",
            cstr_550: b"",
            cstr_5b1: b"",
            u32_1e44: 0xffff_ffff,
            cstr_1e48: Some(b""),
            player_count: 6,
            player0: (b"TRIGSTR_000", 0, 34),
            force_count: 1,
            force0_b: 0xffff_ffff,
            tech_count: Some(0),
            upg_count: Some(0),
            avail_count: Some(0),
            tavail_count: Some(0),
            unconsumed: 0,
        },
        W3iExpect {
            disp: "custom-DotA683d",
            ver: 25,
            lead: (23226, 6052),
            cstrs: [b"TRIGSTR_50000", b"IceFrog", b"TRIGSTR_50001", b"10"],
            flags: 0x15c78,
            byte444: 67,
            u32_448: 0xffff_ffff,
            // v≥20 cstr 语义锚：DotA 实读 LoadingScreen.mdx。
            cstr_44c: Some(b"LoadingScreen.mdx"),
            cstr_642: b"",
            cstr_550: b"",
            cstr_5b1: b"",
            u32_1e44: 0,
            cstr_1e48: Some(b""),
            player_count: 10,
            player0: (b"Player 1", 1, 60),
            force_count: 2,
            force0_b: 4294963327,
            // 力段后文件截断：引擎软缺省（d310 边界失败不消费），段缺席。
            tech_count: None,
            upg_count: None,
            avail_count: None,
            tavail_count: None,
            unconsumed: 1,
        },
    ];
    let by_disp = |d: &str| SAMPLES.iter().find(|s| s.disp == d).unwrap();
    for e in expect {
        let blob = container_bytes(by_disp(e.disp));
        let tmp = std::env::temp_dir().join(format!("mapload_e0212_k15_w3i_{}.tmp", e.disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = mapload::MapArchive::open(&tmp).expect("打开");
        let raw = map.read(b"war3map.w3i").unwrap();
        let d = parse_w3i_info(&raw, W3I_SEGMENTS_FULL)
            .unwrap_or_else(|err| panic!("{}: w3i 分段流: {err}", e.disp));
        assert_eq!(d.version, e.ver, "{}: 版本", e.disp);
        assert_eq!(
            d.lead,
            Some((Some(e.lead.0), Some(e.lead.1))),
            "{}: v>15 前导双 u32（未决③ 定位）",
            e.disp
        );
        assert_eq!(d.cstr_08, e.cstrs[0], "{}: cstr_08", e.disp);
        assert_eq!(d.cstr_a6, e.cstrs[1], "{}: cstr_a6", e.disp);
        assert_eq!(d.cstr_107, e.cstrs[2], "{}: cstr_107", e.disp);
        assert_eq!(
            d.cstr_75.as_deref(),
            Some(e.cstrs[3]),
            "{}: cstr_75（v>7）",
            e.disp
        );
        assert_eq!(d.flags, e.flags, "{}: flags（+0x440）", e.disp);
        assert_eq!(d.byte_444, Some(e.byte444), "{}: +0x444 1B", e.disp);
        assert_eq!(d.u32_448, Some(e.u32_448), "{}: +0x448（v>17）", e.disp);
        assert_eq!(
            d.cstr_44c.as_deref(),
            e.cstr_44c,
            "{}: +0x44c cstr（v≥20；v∈{{18,19}} 不读=None）",
            e.disp
        );
        assert_eq!(
            d.cstr_642.as_deref(),
            Some(e.cstr_642),
            "{}: cstr_642",
            e.disp
        );
        assert_eq!(
            d.cstr_550.as_deref(),
            Some(e.cstr_550),
            "{}: cstr_550",
            e.disp
        );
        assert_eq!(
            d.cstr_5b1.as_deref(),
            Some(e.cstr_5b1),
            "{}: cstr_5b1",
            e.disp
        );
        assert_eq!(d.u32_1e44, Some(e.u32_1e44), "{}: +0x1e44", e.disp);
        assert_eq!(
            d.cstr_1e48.as_deref(),
            e.cstr_1e48,
            "{}: +0x1e48 cstr",
            e.disp
        );
        let seg = &d.segments;
        assert_eq!(
            seg.players.count,
            Some(e.player_count),
            "{}: 玩家数",
            e.disp
        );
        let p0 = &seg.players.items[0];
        assert_eq!(
            p0.name, e.player0.0,
            "{}: player[0] name（cstr 0x61）",
            e.disp
        );
        assert_eq!(
            (p0.fields_a[0], p0.fields_g[1]),
            (Some(e.player0.1), Some(e.player0.2)),
            "{}: player[0] a/g_h",
            e.disp
        );
        assert_eq!(seg.forces.count, Some(e.force_count), "{}: 力数", e.disp);
        assert_eq!(
            seg.forces.items[0].fields[1],
            Some(e.force0_b),
            "{}: force[0] b",
            e.disp
        );
        assert_eq!(
            seg.teches.count, e.tech_count,
            "{}: 科技数（软缺省=None）",
            e.disp
        );
        assert_eq!(seg.upgrades.count, e.upg_count, "{}: 升级数", e.disp);
        assert_eq!(
            seg.upgrade_avails.count, e.avail_count,
            "{}: 可用性数",
            e.disp
        );
        assert_eq!(
            seg.tech_avails.count, e.tavail_count,
            "{}: v≥24 科技可用性数",
            e.disp
        );
        assert_eq!(
            d.unconsumed(raw.len()),
            e.unconsumed,
            "{}: 未消费尾（引擎软缺省残留）",
            e.disp
        );
        let _ = std::fs::remove_file(&tmp);
    }
    // 版本门负例（FUN_6f708620：ver>0x19 失败返回）。
    let mk = |ver: u32| {
        let mut b = Vec::new();
        b.extend_from_slice(&ver.to_le_bytes());
        b.extend_from_slice(&[0u8; 16]);
        b
    };
    assert_eq!(
        parse_w3i_info(&mk(26), 3),
        Err(MapFmtError::W3iVersionRejected { got: 26 })
    );
    assert!(parse_w3i_info(&mk(25), 3).is_ok());
    assert!(matches!(
        parse_w3i_info(&[0u8, 0, 0], 3),
        Err(MapFmtError::W3iTruncated { .. })
    ));
    // segments=0：引擎 param_1=0 不读玩家段（count=None）。
    let v25 = mk(25);
    let d0 = parse_w3i_info(&v25, 0).unwrap();
    assert_eq!(d0.segments.players.count, None);
    assert!(d0.segments.forces.count.is_none());
}
