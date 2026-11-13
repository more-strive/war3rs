//! E-0227 证据检查：Profile 面 60B 全布局模型 + 畸形行三态静默丢弃 + AUGATEWAY
//! 516B 语料侧 + 网关迭代边界 + 持久化写侧序列化链 + FUN_6f156cc0 GetFileTime
//! 读取器（`profile.rs` E-0227 追加段；E-0095 既有面由 `profile_e0095.rs`
//! 回归，本文件零依赖其可观测形态）。
//!
//! 期望值来源：docs/evidence/e0227.md 事实①-⑤⑦（桥 job e227a..e227g）+
//! 在档 raw e52a（FUN_6f1897f0 六态）/e52b（FUN_6f18bde0/FUN_6f18b590）/
//! e52c（FUN_6f189b20）/e0019-pseudo.txt（FUN_6f2f0560 全伪码）+
//! evidence/summaries/e0227-corpus-augateway.txt（bnserver block#594 语料锚）。
//! 语料缺失=显式 skip-with-reason（循 fontraster_e0217/p1_menu_chain 模式）。
//!
//! 语料 sha 口径注记：E-0227 语料摘要登记 357B sha256=912c3451…f8fcabe——
//! 本文件实测与该登记一致（sha256_hex 先经 python hashlib 同值对拍）。
//! E-0025/E-0095 登记 e42d9824…与活档实测不一致（同 war3.mpq sha256
//! 0516a94a…4799c 不可能两值并存）——差异如实登记归归属窗仲裁，消费刀
//! 不改任何原档结论；mpq_e0025.rs 以相对路径寻档，本工作树运行 CWD=包根
//! 下语料门跳过（e42d9824 断言未实测）。

use war3::mpq::{Archive, CryptTable};
use war3::profile::{
    atoi, create_file_a_gate, encode_gateway_slot, layout_anchor, load_gateway_pool, parse_layout,
    read_file_timestamp, serialize_key_line, serialize_layout, FileTimeOps, FileTimeSlot,
    GatewayLoad, GatewayReceiver, LayoutDocument, OutBuffer,
};

const MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);
const BNSERVER: &[u8] = b"BattleNet\\bnserver-WAR3.ini";
const REALMS: &[u8] = b"BattleNet\\realms.ini";
/// 活档实测 357B 明文 sha256（E-0227 语料摘要登记值，本文件实测一致；
/// E-0025 登记 e42d9824… 与活档不一致——见文件头注记）。
const PLAIN_SHA256: &str = "912c34516f07a212be3ee93054c4f97eff604d3afa2373c4531af0109f8fcabe";

fn sha256_hex(data: &[u8]) -> String {
    // 测试内嵌 SHA-256（FIPS 180-4 直写，循 mpq_e0025.rs 先例，零外部依赖）。
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// 语料门（skip-with-reason）：war3.mpq 在档 → (块序号, 块锚, bnserver 明文)。
fn bnserver_corpus() -> Option<(usize, u32, u32, u32, u32, Vec<u8>)> {
    let path = std::path::Path::new(MPQ);
    if !path.exists() {
        eprintln!("SKIP: 缺基准语料 war3.mpq（scripts/fetch-testdata.sh）");
        return None;
    }
    let crypt = CryptTable::new();
    let mut archive = match Archive::open(path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("SKIP: war3.mpq 打开失败: {e}");
            return None;
        }
    };
    let (_, block_index) = match archive.find(&crypt, BNSERVER) {
        Some(hit) => hit,
        None => {
            eprintln!("SKIP: war3.mpq 无 bnserver-WAR3.ini 条目");
            return None;
        }
    };
    let block = archive.block_table[block_index as usize];
    let data = match archive.read_file(&crypt, BNSERVER) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("SKIP: bnserver-WAR3.ini 抽取失败: {e}");
            return None;
        }
    };
    Some((
        block_index as usize,
        block.offset,
        block.disk_size,
        block.real_size,
        block.flags,
        data,
    ))
}

/// 语料回放（E-0227 事实③）：bnserver-WAR3.ini block#594 锚 + parse_layout
/// 全结构 + load_gateway_pool 四网关 4/4 + 516B 槽编码 + realms 空池形。
#[test]
fn bnserver_block594_corpus_replay() {
    let Some((block_index, offset, disk, real, flags, data)) = bnserver_corpus() else {
        return;
    };
    // 块锚（e0227-corpus-augateway.txt）：block#594 off=0x14235ac disk=209B
    // real=357B flags=0x80030200。
    assert_eq!(block_index, 594, "bnserver 块序号（语料锚）");
    assert_eq!(offset, 0x14235ac, "bnserver 档内偏移");
    assert_eq!(disk, 209, "bnserver 盘上长");
    assert_eq!(real, 357, "bnserver 实长");
    assert_eq!(flags, 0x8003_0200, "bnserver flags（语料锚）");
    assert_eq!(data.len(), 357, "解出实长 357B");
    assert_eq!(
        sha256_hex(&data),
        PLAIN_SHA256,
        "357B 明文 sha256（E-0227 语料锚）"
    );

    let doc = parse_layout(&data);
    // 节序与节名（语料节序：ver/gateways/四地址节；get-or-add 合并语义下
    // 首现序=登记序；节名保留原文件 TitleCase——e0227 摘要小写系转录形）。
    let names: Vec<&str> = doc.sections().iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Server List Version",
            "Server Gateways",
            "uswest.battle.net",
            "useast.battle.net",
            "asia.battle.net",
            "europe.battle.net"
        ],
        "语料节序（E-0095 同源锚）"
    );
    // VER=1001（门 1000<VER 命中）。
    assert_eq!(
        doc.section("Server List Version").unwrap().values("VER"),
        ["1001"]
    );
    // 键 1..4 → 地址；地址名节 ZONE/ENU（ZONE 8/6/-9/-1；ENU 四名 4/4）。
    let gw = doc.section("Server Gateways").unwrap();
    assert_eq!(gw.values("1"), ["uswest.battle.net"]);
    assert_eq!(gw.values("2"), ["useast.battle.net"]);
    assert_eq!(gw.values("3"), ["asia.battle.net"]);
    assert_eq!(gw.values("4"), ["europe.battle.net"]);
    assert_eq!(
        doc.section("uswest.battle.net").unwrap().values("ZONE"),
        ["8"]
    );
    assert_eq!(
        doc.section("uswest.battle.net").unwrap().values("ENU"),
        ["Lordaeron (U.S. West)"]
    );
    assert_eq!(
        doc.section("useast.battle.net").unwrap().values("ZONE"),
        ["6"]
    );
    assert_eq!(
        doc.section("asia.battle.net").unwrap().values("ZONE"),
        ["-9"]
    );
    assert_eq!(
        doc.section("europe.battle.net").unwrap().values("ZONE"),
        ["-1"]
    );
    assert_eq!(
        doc.section("europe.battle.net").unwrap().values("ENU"),
        ["Northrend (Europe)"]
    );

    // AUGATEWAY 装载（E-0227 事实⑤）：四网关 4/4，VER=1001 落接收者。
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Loaded {
            count: 4,
            ver_write: Some(1001),
            selected_write: Some(-1), // 池容量位 0 → 恢复门不过 → -1
        }
    );
    assert_eq!(pool.ver, 1001);
    assert_eq!(pool.selected, -1);
    assert_eq!(pool.gateways.len(), 4);
    let expect: [(&str, i64, &str); 4] = [
        ("uswest.battle.net", 8, "Lordaeron (U.S. West)"),
        ("useast.battle.net", 6, "Azeroth (U.S. East)"),
        ("asia.battle.net", -9, "Kalimdor (Asia)"),
        ("europe.battle.net", -1, "Northrend (Europe)"),
    ];
    for (g, (addr, zone, enu)) in pool.gateways.iter().zip(expect) {
        assert_eq!(g.address, addr);
        assert_eq!(g.zone, zone);
        assert_eq!(g.enu, enu);
    }
    // 516B 槽编码锚（E-0106：zone@0 / address@4 / enu@0x104；0x81 dword 连续
    // 复制口径）。
    let slot = encode_gateway_slot(&pool.gateways[0]);
    assert_eq!(slot.len(), layout_anchor::GATEWAY_SLOT_SIZE);
    assert_eq!(&slot[0..4], &8i32.to_le_bytes());
    let addr_end = 4 + "uswest.battle.net".len();
    assert_eq!(&slot[4..addr_end], "uswest.battle.net".as_bytes());
    assert_eq!(slot[addr_end], 0, "地址槽 NUL 终止");
    let enu_at = layout_anchor::GATEWAY_ENU;
    assert_eq!(
        &slot[enu_at..enu_at + "Lordaeron (U.S. West)".len()],
        "Lordaeron (U.S. West)".as_bytes()
    );

    // realms.ini 全缺席=如实结构（空池形）：war3.mpq 直查 miss（E-0021 复核
    // 口径）→ 空文档装载=Idle，接收者保持空池。
    let crypt = CryptTable::new();
    let archive = Archive::open(std::path::Path::new(MPQ)).unwrap();
    assert!(
        archive.find(&crypt, REALMS).is_none(),
        "war3.mpq 无 realms.ini 条目（E-0021 复核口径）"
    );
    let mut realms_pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut realms_pool, &parse_layout(b""), true),
        GatewayLoad::Idle,
        "realms 空文档=首键缺失零装载（空池形）"
    );
    assert!(realms_pool.gateways.is_empty());
}

/// 畸形行三态=静默丢弃原版形（E-0227 事实②；逐态，无 unparsed 面）。
#[test]
fn malformed_three_state_silent_drop() {
    // 态A 无 ']' 节头行：静默吞（不建节），后续键值对发往 EDX 旧节名。
    let doc = parse_layout(b"[a]\r\nk1=1\r\n[broken\r\nk2=2\r\n");
    assert_eq!(doc.sections().len(), 1, "畸形节头不建节");
    let a = doc.section("a").unwrap();
    assert_eq!(a.values("k1"), ["1"]);
    assert_eq!(a.values("k2"), ["2"], "后续键对发往旧节名 a");

    // 态A 变体：首节头即畸形 → 无前导节 → 后续键对整对丢（NULL 门）。
    let doc = parse_layout(b"[broken\r\nk=1\r\n");
    assert!(
        doc.sections().is_empty(),
        "不建节；无 unparsed 可观测面（原版静默）"
    );

    // 态B 无 '=' 键行：静默丢；下一键行态0 重新进态4（local_8 重设）不受污染。
    let doc = parse_layout(b"[s]\r\norphan\r\nk=v\r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.keys().len(), 1, "无 '=' 行零残留");
    assert_eq!(s.values("k"), ["v"]);

    // 态C 无前导节键行：三重 NULL 门整对丢（不发往任何节）。
    let doc = parse_layout(b"orphan=1\r\n[s]\r\nk=2\r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.values("k"), ["2"]);
    assert_eq!(s.keys().len(), 1);

    // 空值 `key=`：零 token——键节点不建、不写 +0x18、不分配 KEYVALUE。
    let doc = parse_layout(b"[s]\r\nempty=\r\nfull=1\r\n");
    let s = doc.section("s").unwrap();
    assert!(s.key("empty").is_none(), "空值键节点不创建");
    assert_eq!(s.values("full"), ["1"]);

    // `a,,b` 中间空 token 逐个发送（空串 token 合法）；行尾逗号不产尾空 token
    // （e52b 外层 while 见 NUL 即止）。
    let doc = parse_layout(b"[s]\r\na=x,,z\r\nb=y,\r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.values("a"), ["x", "", "z"]);
    assert_eq!(s.values("b"), ["y"]);

    // 畸形输入整体不报错不保留：多态混合一次解析。
    let doc =
        parse_layout(b"lead\r\n[a]\r\nnoeq\r\n[x\r\nmid=3\r\n[b]\r\nk=4\r\n//c\r\n\r\nj=5\r\n");
    assert_eq!(doc.sections().len(), 2, "只建 a/b 两节（x 畸形不建）");
    let a = doc.section("a").unwrap();
    assert_eq!(a.values("mid"), ["3"], "x 畸形后发往 a");
    assert!(a.key("noeq").is_none() && a.key("lead").is_none());
    let b = doc.section("b").unwrap();
    assert_eq!(b.values("k"), ["4"]);
    assert_eq!(b.values("j"), ["5"], "注释行与空行后键行正常");
}

/// FUN_6f18bde0 切分器逐句形态（e52b 在档伪码：引号态由 token 首字符定）。
#[test]
fn tokenizer_bde0_quote_modes() {
    // 引号段含逗号且两端剥引号；闭引号后残字另起新 token（"a"b → a|b）。
    let doc = parse_layout(b"[s]\r\na=\"x,y\"z\r\n");
    assert_eq!(
        doc.section("s").unwrap().values("a"),
        ["x,y", "z"],
        "闭引号后残字 z 另起 token"
    );
    // 非引号 token 内的 `"` 属值内容（首字符定态）。
    let doc = parse_layout(b"[s]\r\na=x\"y,z\r\n");
    assert_eq!(doc.section("s").unwrap().values("a"), ["x\"y", "z"]);
    // 未闭合引号：剥开引号，token 至行尾。
    let doc = parse_layout(b"[s]\r\na=\"unclosed\r\n");
    assert_eq!(doc.section("s").unwrap().values("a"), ["unclosed"]);
    // 引号空串=一个空 token（vs 裸空值零 token）。
    let doc = parse_layout(b"[s]\r\na=\"\"\r\nb=\r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.values("a"), [""], "引号空串=合法空 token");
    assert!(s.key("b").is_none(), "裸空值=零 token 不建键");
    // `=,` 产一个空 token（逗号后行尾）。
    let doc = parse_layout(b"[s]\r\na=,\r\n");
    assert_eq!(doc.section("s").unwrap().values("a"), [""]);
}

/// 60B 布局锚（E-0227 事实①）：常量域 + 首值内联/KEYVALUE 链 + get-or-add
/// 合并 + FUN_6f1897b0 序号读 + FUN_6f189b20 替换族。
#[test]
fn layout60_anchors_and_merge() {
    // 布局常量（登记域，e0227.md 事实①/③）。
    assert_eq!(layout_anchor::PROFILE_SIZE, 60);
    assert_eq!(layout_anchor::PROFILE_HASH_BASE, 0x08);
    assert_eq!(layout_anchor::PROFILE_BUCKETS, 0x28);
    assert_eq!(layout_anchor::PROFILE_MASK, 0x2c);
    assert_eq!(layout_anchor::PROFILE_POOL_HEAD, 0x34);
    assert_eq!(layout_anchor::NODE_HASH, 0x00);
    assert_eq!(layout_anchor::NODE_NAME, 0x14);
    assert_eq!(layout_anchor::KEY_FIRST_VALUE, 0x18);
    assert_eq!(layout_anchor::KEY_KV_CHAIN, 0x1c);
    assert_eq!(layout_anchor::KEYVALUE_SIZE, 0x20);
    assert_eq!(layout_anchor::KEYVALUE_VALUE, 0x18);
    assert_eq!(layout_anchor::KEYVALUE_NEXT, 0x1c);
    assert_eq!(layout_anchor::GATEWAY_SLOT_SIZE, 0x204);
    assert_eq!(layout_anchor::GATEWAY_ZONE, 0x00);
    assert_eq!(layout_anchor::GATEWAY_ADDRESS, 0x04);
    assert_eq!(layout_anchor::GATEWAY_ENU, 0x104);

    // 单值=内联零 KEYVALUE 分配；逗号多值=链节点数 n-1。
    let doc = parse_layout(b"[s]\r\none=v\r\nmany=1,2,3\r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.key("one").unwrap().chain_len(), 0, "单值零 KEYVALUE");
    assert_eq!(s.key("many").unwrap().chain_len(), 2, "三值=两链节点");

    // FUN_6f1897b0 序号读：步 0=键节点 +0x18；n>0 沿 +0x1c 走 n 步；链断 None。
    let k = s.key("many").unwrap();
    assert_eq!(k.value(0), Some("1"));
    assert_eq!(k.value(1), Some("2"));
    assert_eq!(k.value(2), Some("3"));
    assert_eq!(k.value(3), None, "链断返 0");

    // 重名键行=get-or-add 值追加（与逗号多值同构汇入同链，FUN_6f189b20）。
    let doc = parse_layout(b"[s]\r\nk=1\r\nk=2\r\n");
    let k = doc.section("s").unwrap().key("k").unwrap();
    assert_eq!(k.values(), ["1", "2"], "重名键行并入同键节点值链");
    assert_eq!(k.chain_len(), 1);

    // 重名节头/大小写变体节头=get-or-add 合并同节。
    let doc = parse_layout(b"[S]\r\na=1\r\n[s]\r\nb=2\r\n[cs]\r\nc=3\r\n[CS]\r\nd=4\r\n");
    assert_eq!(doc.sections().len(), 2, "S/s 合并、cs/CS 合并");
    let s = doc.section("s").unwrap();
    assert_eq!(s.values("a"), ["1"]);
    assert_eq!(s.values("b"), ["2"]);
    let cs = doc.section("cs").unwrap();
    assert_eq!(cs.values("c"), ["3"]);
    assert_eq!(cs.values("d"), ["4"]);

    // 键查找大小写不敏感（509 复核语义）。
    assert_eq!(s.value("A", 0), Some("1"));
    assert_eq!(doc.section("Cs").unwrap().value("D", 0), Some("4"));

    // 空键名（`=v`）原版无键名空判——键节点名为空串。
    let doc = parse_layout(b"[s]\r\n=v\r\n");
    assert_eq!(
        doc.section("s").unwrap().value("", 0),
        Some("v"),
        "空键名节点按原版无门语义创建"
    );

    // FUN_6f189b20 替换族（param_3=1）：清旧值（内联+链）再插=单内联值。
    let mut doc = parse_layout(b"[s]\r\nk=1,2,3\r\n");
    doc.insert_value("s", "k", "new", true);
    let k = doc.section("s").unwrap().key("k").unwrap();
    assert_eq!(k.values(), ["new"], "替换族清链后单内联");
    assert_eq!(k.chain_len(), 0);
    // 追加族（param_3=0）：现值后尾插。
    doc.insert_value("s", "k", "tail", false);
    assert_eq!(
        doc.section("s").unwrap().key("k").unwrap().values(),
        ["new", "tail"]
    );
    // 写侧可产空串值（解析器不可达形态——网关地址空异常的注入路径）。
    doc.insert_value("s", "blank", "", false);
    assert_eq!(
        doc.section("s").unwrap().value("blank", 0),
        Some(""),
        "intern 空串=非空槽（+0x18 有效）"
    );
}

/// 网关迭代边界（E-0227 事实⑤）：三门/数据驱动上界/异常整池释放/恢复门/
/// realms 形态。
#[test]
fn gateway_iteration_boundaries() {
    let mk = |ver: &str, body: &str| {
        parse_layout(format!("[server list version]\r\nVER={ver}\r\n{body}").as_bytes())
    };
    let one_gw = "[server gateways]\r\n1=a.b\r\n[a.b]\r\nZONE=1\r\nENU=A\r\n";

    // 进入门三态：VER 键缺 / 1000<VER 不成立 / 已装载版本≥VER → Idle 零改动。
    for ver in ["", "999", "1000"] {
        let mut pool = GatewayReceiver::default();
        let doc = if ver.is_empty() {
            parse_layout(one_gw.as_bytes())
        } else {
            mk(ver, one_gw)
        };
        assert_eq!(
            load_gateway_pool(&mut pool, &doc, false),
            GatewayLoad::Idle,
            "VER={ver:?} 进门不过"
        );
        assert!(pool.gateways.is_empty() && pool.ver == 0);
    }
    let mut pool = GatewayReceiver {
        ver: 1001,
        ..GatewayReceiver::default()
    };
    assert_eq!(
        load_gateway_pool(&mut pool, &mk("1001", one_gw), false),
        GatewayLoad::Idle,
        "已装载版本≥VER（1001<1001 不成立）"
    );
    // 1000<1001 且 0<1001 → 过门。
    let doc = mk("1001", one_gw);
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Loaded {
            count: 1,
            ver_write: Some(1001),
            selected_write: Some(-1),
        }
    );

    // 首键 "1" 缺失：零装载零释放静默返回。
    let doc = mk(
        "1001",
        "[server gateways]\r\n2=a.b\r\n[a.b]\r\nZONE=1\r\nENU=A\r\n",
    );
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Idle,
        "首键缺失"
    );
    // [Server Gateways] 节缺失=键查不到同形。
    let doc = mk("1001", "");
    assert_eq!(load_gateway_pool(&mut pool, &doc, false), GatewayLoad::Idle);

    // 数据驱动上界（无硬编码）：键 1..=64 连续 → 64 网关；键 65 缺失正常终止。
    let mut text = String::from("[server list version]\r\nVER=1001\r\n[server gateways]\r\n");
    for i in 1..=64u32 {
        text.push_str(&format!("{i}=h{i}.b\r\n"));
    }
    for i in 1..=64u32 {
        text.push_str(&format!(
            "[h{i}.b]\r\nZONE={}\r\nENU=N{i}\r\n",
            i as i64 - 9
        ));
    }
    let doc = parse_layout(text.as_bytes());
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Loaded {
            count: 64,
            ver_write: Some(1001),
            selected_write: Some(-1),
        },
        "键序号连续性=理论上界（数据驱动）"
    );

    // 异常=整池释放（勘误候选①，非保前缀）：第 3 轮 ZONE 缺 → 全部丢弃、
    // 接收者不变。
    let doc = mk(
        "1001",
        "[server gateways]\r\n1=a.b\r\n2=c.b\r\n3=d.b\r\n[a.b]\r\nZONE=1\r\nENU=A\r\n[c.b]\r\nZONE=2\r\nENU=B\r\n[d.b]\r\nZONE=3\r\n",
    );
    let mut pool = GatewayReceiver {
        ver: 7,
        selected: 3,
        bnserver_pool_cap: 9,
        gateways: Vec::new(),
    };
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Released,
        "ZONE 缺=异常整池释放"
    );
    assert!(pool.gateways.is_empty());
    assert_eq!(pool.ver, 7, "Released 接收者版本不变");
    assert_eq!(pool.selected, 3, "Released 接收者选中不变");
    // 地址空（写侧注入形态）→ Released。
    let mut doc = mk(
        "1001",
        "[server gateways]\r\n1=a.b\r\n2=empty.b\r\n[a.b]\r\nZONE=1\r\nENU=A\r\n[empty.b]\r\nZONE=0\r\nENU=B\r\n",
    );
    doc.insert_value("server gateways", "2", "", true);
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Released,
        "地址空串=异常"
    );
    // ENU 空串（写侧注入）→ Released。
    let mut doc = mk(
        "1001",
        "[server gateways]\r\n1=a.b\r\n[a.b]\r\nZONE=1\r\nENU=B\r\n",
    );
    doc.insert_value("a.b", "ENU", "", true);
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Released,
        "ENU 空串=异常"
    );
    // 地址节缺失 → ZONE 查失败 → Released。
    let doc = mk(
        "1001",
        "[server gateways]\r\n1=a.b\r\n2=ghost.b\r\n[a.b]\r\nZONE=1\r\nENU=A\r\n",
    );
    let mut pool = GatewayReceiver::default();
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Released,
        "地址节缺失=ZONE 查失败形态"
    );

    // 选择恢复门（in_ECX[3]≠0 ∧ in_ECX[1]<in_ECX[3]）：不过 → 选中写 -1；
    // 过 → FUN_6f2b6d90 恢复值（体未开——模型不写，沿留）。
    let doc = mk("1001", one_gw);
    let mut pool = GatewayReceiver::default();
    load_gateway_pool(&mut pool, &doc, false);
    assert_eq!(pool.selected, -1, "池容量位 0 → 门不过 → -1");
    let mut pool = GatewayReceiver {
        selected: 2,
        bnserver_pool_cap: 5,
        ..GatewayReceiver::default()
    };
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Loaded {
            count: 1,
            ver_write: Some(1001),
            selected_write: None,
        },
        "门过=FUN_6f2b6d90 恢复（值沿留，模型不写）"
    );
    assert_eq!(pool.selected, 2, "恢复值未证——保持原值不猜");
    // 门界：cap≠0 但 selected≥cap → 不过。
    let mut pool = GatewayReceiver {
        selected: 5,
        bnserver_pool_cap: 5,
        ..GatewayReceiver::default()
    };
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, false),
        GatewayLoad::Loaded {
            count: 1,
            ver_write: Some(1001),
            selected_write: Some(-1),
        }
    );

    // realms 形态（param_2≠0）：无 VER 门、无版本/选中写（+0x18 池域）。
    let doc = mk("999", one_gw); // VER 门在 realms 形态下不适用
    let mut pool = GatewayReceiver {
        ver: 5000,
        ..GatewayReceiver::default()
    };
    assert_eq!(
        load_gateway_pool(&mut pool, &doc, true),
        GatewayLoad::Loaded {
            count: 1,
            ver_write: None,
            selected_write: None,
        },
        "realms 跳过三门直接迭代"
    );
    assert_eq!(pool.ver, 5000, "realms 不写版本");
    // atoi（575）复用锚（ZONE 经 int 读）。
    assert_eq!(atoi("-1"), -1);
}

/// 序列化链三层（E-0227 事实④）+ round-trip。
#[test]
fn serializer_layers_and_round_trip() {
    // 层一（FUN_6f18c280 面）：键= + 每值两端 0x22 + 值间 0x2c。
    assert_eq!(serialize_key_line("k", &["v"]), b"k=\"v\"");
    assert_eq!(serialize_key_line("k", &["v1", "v2"]), b"k=\"v1\",\"v2\"");
    assert_eq!(serialize_key_line("k", &[]), b"k=", "零值=裸键=");

    // 层二（FUN_6f18c4e0 面）：节头 `[名]\n`（"[%s]\n" 串证=行尾 \n 定案）+
    // 键行 + 显式值行行尾参数（未决②参数化，不猜默认）。
    let mut doc = LayoutDocument::default();
    doc.insert_value("s", "k", "v", false);
    doc.insert_value("s", "j", "1", false);
    doc.insert_value("s", "j", "2", false);
    assert_eq!(
        serialize_layout(&doc, "\n"),
        b"[s]\nk=\"v\"\nj=\"1\",\"2\"\n"
    );
    assert_eq!(
        serialize_layout(&doc, "\r\n"),
        b"[s]\nk=\"v\"\r\nj=\"1\",\"2\"\r\n",
        "节头行尾 \\n 定案不变；仅值行行尾随参数"
    );

    // round-trip：合成多值（serialize → parse_layout 等值）。
    let rt = |doc: &LayoutDocument, term: &str| parse_layout(&serialize_layout(doc, term));
    let mut synth = LayoutDocument::default();
    synth.insert_value("server list version", "VER", "1001", false);
    synth.insert_value("g", "1", "a.b", false);
    synth.insert_value("a.b", "ZONE", "-9", false);
    synth.insert_value("a.b", "ENU", "Kalimdor (Asia)", false);
    synth.insert_value("c", "multi", "x", false);
    synth.insert_value("c", "multi", "y,z", false); // 含逗号值（引号承载 round-trip）
    let doc2 = rt(&synth, "\n");
    assert_eq!(doc2, synth, "合成文档 round-trip（\\n）");
    let doc2 = rt(&synth, "\r\n");
    assert_eq!(doc2, synth, "合成文档 round-trip（\\r\\n）");
    assert_eq!(
        doc2.section("c").unwrap().key("multi").unwrap().values(),
        ["x", "y,z"],
        "含逗号值经引号承载无损"
    );

    // 真档 round-trip（语料门内）。
    if let Some((_, _, _, _, _, data)) = bnserver_corpus() {
        let doc = parse_layout(&data);
        assert_eq!(rt(&doc, "\n"), doc, "bnserver 语料 round-trip（\\n）");
        assert_eq!(rt(&doc, "\r\n"), doc, "bnserver 语料 round-trip（\\r\\n）");
    }

    // 原版无转义直写局限（0x22 两端直写、无转义序列——语料零样本，如实留档）：
    // 值含引号时 round-trip 不保证（不猜转义实现）。
    let mut q = LayoutDocument::default();
    q.insert_value("s", "k", "a\"b", false);
    let bytes = serialize_layout(&q, "\n");
    assert_eq!(bytes, b"[s]\nk=\"a\"b\"\n", "直写无转义（原版形）");
}

/// OutBuffer 扩容块逐句锚（e227f 内联块：lowbit 粒度 + 0x100 粒度域）。
#[test]
fn out_buffer_growth_lowbit() {
    let mut buf = OutBuffer::new();
    for i in 1..=9usize {
        buf.push_byte(b'x');
        // needed=i；容量序列 1,2,4,4,8,8,8,8,16（lowbit(len&needed) 粒度
        // 向上取整；<0x100 路径粒度域保持 0）。
        let expect_cap = match i {
            1 => 1,
            2 => 2,
            3 | 4 => 4,
            5..=8 => 8,
            _ => 16,
        };
        assert_eq!(buf.capacity(), expect_cap, "第 {i} 字节后容量");
        assert_eq!(buf.len(), i);
    }
    assert_eq!(buf.gran(), 0, "<0x100 路径不写粒度域（伪码原样）");
    assert_eq!(buf.written(), b"xxxxxxxxx");
    // ≥0x100：粒度域固定 0x100，容量向上取整到 0x100 倍数。
    let mut big = OutBuffer::new();
    for _ in 0..0x100 {
        big.push_byte(b'x');
    }
    assert_eq!(big.capacity(), 0x100);
    assert_eq!(big.gran(), 0);
    big.push_byte(b'y'); // needed=0x101 ≥0x100 → 粒度域=0x100 → 取整 0x200
    assert_eq!(big.capacity(), 0x200);
    assert_eq!(big.gran(), 0x100);
}

/// FUN_6f156cc0=GetFileTime 时间戳读取器消费链（E-0227 事实⑦；E-0180③ 闭）。
#[test]
fn file_time_reader_chain() {
    use war3::profile::{
        FILE_TIME_READER_ACCESS, FILE_TIME_READER_DISPOSITION, FILE_TIME_READER_EXTRA_ARG,
        FILE_TIME_READER_FLAGS, FILE_TIME_READER_SHARE,
    };
    // 实参常量（e227b）。
    assert_eq!(FILE_TIME_READER_ACCESS, 3);
    assert_eq!(FILE_TIME_READER_SHARE, 3);
    assert_eq!(FILE_TIME_READER_DISPOSITION, 3);
    assert_eq!(FILE_TIME_READER_FLAGS, 0x0800_0000);
    assert_eq!(FILE_TIME_READER_EXTRA_ARG, 0x3f3f_3f3f);
    // FUN_6f1564f0 三重门：名非空 ∧ 访问≠0 ∧ 处置−1<5（1..=5 过；0/6 拒）。
    assert!(create_file_a_gate("n", 3, 1));
    assert!(create_file_a_gate("n", 3, 5));
    assert!(!create_file_a_gate("", 3, 3), "空名拒");
    assert!(!create_file_a_gate("n", 0, 3), "零访问拒");
    assert!(!create_file_a_gate("n", 3, 0), "处置 0 拒");
    assert!(!create_file_a_gate("n", 3, 6), "处置 6 拒");

    // 消费链：null-guard 清零 → CreateFileA → GetFileTime → CloseHandle → BOOL。
    #[derive(Default)]
    struct Fake {
        calls: std::cell::RefCell<Vec<String>>,
        fail_open: bool,
        fail_time: bool,
    }
    impl FileTimeOps for Fake {
        fn create_file(
            &self,
            name: &str,
            access: u32,
            share: u32,
            disposition: u32,
            flags: u32,
        ) -> i32 {
            self.calls.borrow_mut().push(format!(
                "open {name} {access} {share} {disposition} {flags}"
            ));
            if self.fail_open || !create_file_a_gate(name, access, disposition) {
                -1
            } else {
                0x2a
            }
        }
        fn get_file_time(&self, handle: i32) -> Option<[u64; 3]> {
            self.calls.borrow_mut().push(format!("time {handle}"));
            if self.fail_time {
                None
            } else {
                Some([0x1111, 0x2222, 0x3333])
            }
        }
        fn close_handle(&self, handle: i32) {
            self.calls.borrow_mut().push(format!("close {handle}"));
        }
    }

    // 成功链：三槽回填、close 收尾、返回 TRUE。
    let fake = Fake::default();
    let mut out = [
        FileTimeSlot::Value(0xdead),
        FileTimeSlot::Value(0xdead),
        FileTimeSlot::Null,
    ];
    assert!(read_file_timestamp(&fake, "FileCache\\x.pre", &mut out));
    assert_eq!(fake.calls.borrow().len(), 3, "open→time→close 序");
    assert!(
        fake.calls.borrow()[0].starts_with("open FileCache\\x.pre 3 3 3 134217728"),
        "实参=访问3/共享3/处置3/标志0x8000000"
    );
    assert_eq!(out[0], FileTimeSlot::Value(0x1111), "创建槽回填");
    assert_eq!(out[1], FileTimeSlot::Value(0x2222), "访问槽回填");
    assert_eq!(out[2], FileTimeSlot::Null, "NULL 槽不回填");

    // CreateFileA 失败（-1）：返回 FALSE，槽保持 null-guard 清零。
    let fake = Fake {
        fail_open: true,
        ..Fake::default()
    };
    let mut out = [
        FileTimeSlot::Value(0xdead),
        FileTimeSlot::Null,
        FileTimeSlot::Null,
    ];
    assert!(!read_file_timestamp(&fake, "gone", &mut out));
    assert_eq!(out[0], FileTimeSlot::Value(0), "失败前 null-guard 已清零");
    assert_eq!(fake.calls.borrow().len(), 1, "失败即返，无 time/close");

    // GetFileTime FALSE：close 仍收尾，返回 FALSE。
    let fake = Fake {
        fail_time: true,
        ..Fake::default()
    };
    let mut out = [
        FileTimeSlot::Value(0xdead),
        FileTimeSlot::Null,
        FileTimeSlot::Null,
    ];
    assert!(!read_file_timestamp(&fake, "f", &mut out));
    assert_eq!(fake.calls.borrow().len(), 3, "time 失败仍 close");
    assert_eq!(out[0], FileTimeSlot::Value(0), "失败槽保持清零");
}
