//! 单位动画标签词表与两套分词（E-0332 落码契约 1；事实②）。
//!
//! 证据契约（`docs/evidence/e0332.md`；机械验收向量出自 `evidence/summaries/e0332-unitanim-{static,emu}.txt`
//! S2.1／S2.2／B2–B7／D 节）：
//! - **词表**＝`[0x6fbed148]` 64 项（惰建：取用体 `FUN_6f6a7700` 首调登记体 `FUN_6f6a6f50` 建表、再调返回同一指针）。
//!   登记体全体＝`mov ecx,[0x6fbed148]; mov edx,<串>; push <id>; call 0x6f18e490` 重复 64 次、止于
//!   `0x6f6a73d3 ret`；64 个 id 两两不同（0x00–0x3e 共 63 个＋0x80000000）。
//! - **词→标签 `FUN_6f6a6ef0(串, 缺省)`**＝整串查表（名表查找 `FUN_6f18e3e0`）：大小写不敏感、**不分词**——
//!   `'Stand Alternate'`／`'Stand - 2'`／空串／`' stand'` 皆 ⇒ 调用方缺省（体内 −1 出口）。
//! - **媒体侧分词 `FUN_6f18e410`**（模型装载时把 SEQS 名拆成 id 集）：分隔符集＝`0x6f95a550`＝`' \t\r\n",;'`；
//!   逐词查词表、**遇首个表外词即止**（保留已解前缀）。语料探针的分词模型 `co.name_ids` 与真实媒体构造
//!   5131 条逐条一致（emu C1）。
//! - **JASS 侧分词 `FUN_6f1f84b0`**：**只以空格分词**（串 `0x6f965c00`＝`' '`——制表符不分词）；逐词整串查表、
//!   表外词取缺省（JASS 共核缺省 4＝stand）；空词跳过（`'stand  victory'`→`[4, 22]`）。

/// 词表登记项（登记序＝地址序；`site`＝登记体 `FUN_6f6a6f50` 内 `call 0x6f18e490` 的指令地址）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitWord {
    pub word: &'static str,
    /// 标签 id（32 位；`cinematic`＝0x80000000）。
    pub id: u32,
    /// 登记站地址（S2.2「登记站」）。
    pub site: u32,
}

/// 单位动画标签词表（S2.2 机械读出，64 项，登记站升序）。
pub const UNIT_WORD_TABLE: [UnitWord; 64] = [
    UnitWord {
        word: "attack",
        id: 0x06,
        site: 0x6f6a_6f5d,
    },
    UnitWord {
        word: "birth",
        id: 0x00,
        site: 0x6f6a_6f6f,
    },
    UnitWord {
        word: "cinematic",
        id: 0x8000_0000,
        site: 0x6f6a_6f84,
    },
    UnitWord {
        word: "death",
        id: 0x01,
        site: 0x6f6a_6f96,
    },
    UnitWord {
        word: "decay",
        id: 0x02,
        site: 0x6f6a_6fa8,
    },
    UnitWord {
        word: "dissipate",
        id: 0x03,
        site: 0x6f6a_6fba,
    },
    UnitWord {
        word: "morph",
        id: 0x07,
        site: 0x6f6a_6fcc,
    },
    UnitWord {
        word: "portrait",
        id: 0x0a,
        site: 0x6f6a_6fde,
    },
    UnitWord {
        word: "sleep",
        id: 0x08,
        site: 0x6f6a_6ff0,
    },
    UnitWord {
        word: "spell",
        id: 0x09,
        site: 0x6f6a_7002,
    },
    UnitWord {
        word: "stand",
        id: 0x04,
        site: 0x6f6a_7014,
    },
    UnitWord {
        word: "walk",
        id: 0x05,
        site: 0x6f6a_7026,
    },
    UnitWord {
        word: "alternate",
        id: 0x0b,
        site: 0x6f6a_7038,
    },
    UnitWord {
        word: "alternateex",
        id: 0x0c,
        site: 0x6f6a_704a,
    },
    UnitWord {
        word: "berserk",
        id: 0x3e,
        site: 0x6f6a_705c,
    },
    UnitWord {
        word: "chain",
        id: 0x37,
        site: 0x6f6a_706e,
    },
    UnitWord {
        word: "channel",
        id: 0x14,
        site: 0x6f6a_7080,
    },
    UnitWord {
        word: "complete",
        id: 0x22,
        site: 0x6f6a_7092,
    },
    UnitWord {
        word: "critical",
        id: 0x21,
        site: 0x6f6a_70a4,
    },
    UnitWord {
        word: "defend",
        id: 0x15,
        site: 0x6f6a_70b6,
    },
    UnitWord {
        word: "drain",
        id: 0x35,
        site: 0x6f6a_70c8,
    },
    UnitWord {
        word: "eattree",
        id: 0x38,
        site: 0x6f6a_70da,
    },
    UnitWord {
        word: "entangle",
        id: 0x3d,
        site: 0x6f6a_70ec,
    },
    UnitWord {
        word: "fast",
        id: 0x11,
        site: 0x6f6a_70fe,
    },
    UnitWord {
        word: "fill",
        id: 0x36,
        site: 0x6f6a_7110,
    },
    UnitWord {
        word: "flail",
        id: 0x3a,
        site: 0x6f6a_7122,
    },
    UnitWord {
        word: "flesh",
        id: 0x1b,
        site: 0x6f6a_7134,
    },
    UnitWord {
        word: "fifth",
        id: 0x2b,
        site: 0x6f6a_7146,
    },
    UnitWord {
        word: "fire",
        id: 0x1a,
        site: 0x6f6a_7158,
    },
    UnitWord {
        word: "first",
        id: 0x27,
        site: 0x6f6a_716a,
    },
    UnitWord {
        word: "five",
        id: 0x30,
        site: 0x6f6a_717c,
    },
    UnitWord {
        word: "four",
        id: 0x2f,
        site: 0x6f6a_718e,
    },
    UnitWord {
        word: "fourth",
        id: 0x2a,
        site: 0x6f6a_71a0,
    },
    UnitWord {
        word: "gold",
        id: 0x23,
        site: 0x6f6a_71b2,
    },
    UnitWord {
        word: "hit",
        id: 0x1c,
        site: 0x6f6a_71c4,
    },
    UnitWord {
        word: "large",
        id: 0x33,
        site: 0x6f6a_71d6,
    },
    UnitWord {
        word: "left",
        id: 0x18,
        site: 0x6f6a_71e8,
    },
    UnitWord {
        word: "light",
        id: 0x1e,
        site: 0x6f6a_71fa,
    },
    UnitWord {
        word: "looping",
        id: 0x0d,
        site: 0x6f6a_720c,
    },
    UnitWord {
        word: "lumber",
        id: 0x24,
        site: 0x6f6a_721e,
    },
    UnitWord {
        word: "medium",
        id: 0x32,
        site: 0x6f6a_7230,
    },
    UnitWord {
        word: "moderate",
        id: 0x1f,
        site: 0x6f6a_7242,
    },
    UnitWord {
        word: "off",
        id: 0x3b,
        site: 0x6f6a_7254,
    },
    UnitWord {
        word: "one",
        id: 0x2c,
        site: 0x6f6a_7266,
    },
    UnitWord {
        word: "puke",
        id: 0x39,
        site: 0x6f6a_7278,
    },
    UnitWord {
        word: "ready",
        id: 0x13,
        site: 0x6f6a_728a,
    },
    UnitWord {
        word: "right",
        id: 0x19,
        site: 0x6f6a_729c,
    },
    UnitWord {
        word: "second",
        id: 0x28,
        site: 0x6f6a_72ae,
    },
    UnitWord {
        word: "severe",
        id: 0x20,
        site: 0x6f6a_72c0,
    },
    UnitWord {
        word: "slam",
        id: 0x0e,
        site: 0x6f6a_72d2,
    },
    UnitWord {
        word: "small",
        id: 0x31,
        site: 0x6f6a_72e4,
    },
    UnitWord {
        word: "spiked",
        id: 0x10,
        site: 0x6f6a_72f6,
    },
    UnitWord {
        word: "spin",
        id: 0x12,
        site: 0x6f6a_7308,
    },
    UnitWord {
        word: "swim",
        id: 0x3c,
        site: 0x6f6a_731a,
    },
    UnitWord {
        word: "talk",
        id: 0x26,
        site: 0x6f6a_732c,
    },
    UnitWord {
        word: "third",
        id: 0x29,
        site: 0x6f6a_733e,
    },
    UnitWord {
        word: "three",
        id: 0x2e,
        site: 0x6f6a_7350,
    },
    UnitWord {
        word: "throw",
        id: 0x0f,
        site: 0x6f6a_7362,
    },
    UnitWord {
        word: "two",
        id: 0x2d,
        site: 0x6f6a_7374,
    },
    UnitWord {
        word: "turn",
        id: 0x17,
        site: 0x6f6a_7386,
    },
    UnitWord {
        word: "victory",
        id: 0x16,
        site: 0x6f6a_7398,
    },
    UnitWord {
        word: "work",
        id: 0x25,
        site: 0x6f6a_73aa,
    },
    UnitWord {
        word: "wounded",
        id: 0x1d,
        site: 0x6f6a_73bc,
    },
    UnitWord {
        word: "upgrade",
        id: 0x34,
        site: 0x6f6a_73ce,
    },
];

/// 词表登记体 `FUN_6f6a6f50` 的 64 次登记所调名表登记体。
pub const WORD_TABLE_REGISTER_FN: u32 = 0x6f18_e490;
/// 词表登记体 `FUN_6f6a6f50` 的入口。
pub const WORD_TABLE_REGISTER_BODY: u32 = 0x6f6a_6f50;
/// 词表槽（登记体各站 `mov ecx,[0x6fbed148]`；取用体 `FUN_6f6a7700` 返回同一指针）。
pub const WORD_TABLE_SLOT: u32 = 0x6fbe_d148;
/// 媒体侧分词的分隔符集（`0x6f95a550`＝`' \t\r\n",;'`）。
pub const MEDIA_DELIMITERS: &[char] = &[' ', '\t', '\r', '\n', '"', ',', ';'];
/// 媒体侧分隔符集串的地址（字节门锚）。
pub const MEDIA_DELIMITERS_VA: u32 = 0x6f95_a550;
/// JASS 侧分词体 `FUN_6f1f84b0` 的分隔符集串地址（`0x6f965c00`＝`' '`；字节门锚）。
pub const JASS_DELIMITERS_VA: u32 = 0x6f96_5c00;
/// JASS 共核的表外词缺省（stand）。
pub const JASS_DEFAULT_TAG: u32 = 0x04;

/// 词→标签 `FUN_6f6a6ef0(串, 缺省)`：整串、大小写不敏感查表；表外返 `default`。
pub fn lookup_word(word: &str, default: u32) -> u32 {
    UNIT_WORD_TABLE
        .iter()
        .find(|w| w.word.eq_ignore_ascii_case(word))
        .map_or(default, |w| w.id)
}

/// 媒体侧分词 `FUN_6f18e410` 的结果：已解前缀的 id 集（无符号升序）与「是否遇表外词止」。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaIdSet {
    /// 已解前缀的标签 id（升序；`FUN_6f1a16d0` 经 `qsort`＋`FUN_6f1a1f70` 无符号 32 位升序）。
    pub ids: Vec<u32>,
    /// 是否在某个非空词上遇表外词而止（含「首词即表外」；全词入表为假）。
    pub stopped: bool,
}

/// 媒体侧分词 `FUN_6f18e410`（S2 pins 3＋B6–B7）：按 [`MEDIA_DELIMITERS`] 切、空词跳过、逐词查词表，
/// 遇首个表外词即止并保留已解前缀。
pub fn media_id_set(name: &str) -> MediaIdSet {
    let mut ids = Vec::new();
    let mut stopped = false;
    for word in name.split(|c| MEDIA_DELIMITERS.contains(&c)) {
        if word.is_empty() {
            continue;
        }
        match UNIT_WORD_TABLE
            .iter()
            .find(|w| w.word.eq_ignore_ascii_case(word))
        {
            Some(w) => ids.push(w.id),
            None => {
                stopped = true;
                break;
            }
        }
    }
    ids.sort_unstable();
    MediaIdSet { ids, stopped }
}

/// JASS 侧分词 `FUN_6f1f84b0(串)`：只按空格切、空词跳过、逐词整串查表、表外词取 [`JASS_DEFAULT_TAG`]。
pub fn jass_tokenize(name: &str) -> Vec<u32> {
    name.split(' ')
        .filter(|w| !w.is_empty())
        .map(|w| lookup_word(w, JASS_DEFAULT_TAG))
        .collect()
}

/// [0x6fbe_d144] AnimSub 挂接点/变体词表（R403 定谳①，27 项，登记序＝登记站升序；
/// 登记体 FUN_6f6a74c0·extent [0x6f6a_74c0,0x6f6a_76f8)·id＝词去 bone_ 前缀后前 4 字符 BE 打包）。
pub const ANIM_SUB_WORD_TABLE: [UnitWord; 27] = [
    UnitWord {
        word: "chest",
        id: 0x6368_6573,
        site: 0x6f6a_74d0,
    },
    UnitWord {
        word: "feet",
        id: 0x6665_6574,
        site: 0x6f6a_74e5,
    },
    UnitWord {
        word: "foot",
        id: 0x666f_6f74,
        site: 0x6f6a_74fa,
    },
    UnitWord {
        word: "hand",
        id: 0x6861_6e64,
        site: 0x6f6a_750f,
    },
    UnitWord {
        word: "head",
        id: 0x6865_6164,
        site: 0x6f6a_7524,
    },
    UnitWord {
        word: "origin",
        id: 0x6f72_6967,
        site: 0x6f6a_7539,
    },
    UnitWord {
        word: "overhead",
        id: 0x6f76_6572,
        site: 0x6f6a_754e,
    },
    UnitWord {
        word: "sprite",
        id: 0x7370_7269,
        site: 0x6f6a_7563,
    },
    UnitWord {
        word: "weapon",
        id: 0x7765_6170,
        site: 0x6f6a_7578,
    },
    UnitWord {
        word: "alternate",
        id: 0x616c_7465,
        site: 0x6f6a_758d,
    },
    UnitWord {
        word: "left",
        id: 0x6c65_6674,
        site: 0x6f6a_75a2,
    },
    UnitWord {
        word: "right",
        id: 0x7269_6768,
        site: 0x6f6a_75b7,
    },
    UnitWord {
        word: "mount",
        id: 0x6d6f_756e,
        site: 0x6f6a_75cc,
    },
    UnitWord {
        word: "rear",
        id: 0x7265_6172,
        site: 0x6f6a_75e1,
    },
    UnitWord {
        word: "smart",
        id: 0x736d_6172,
        site: 0x6f6a_75f6,
    },
    UnitWord {
        word: "first",
        id: 0x6669_7273,
        site: 0x6f6a_760b,
    },
    UnitWord {
        word: "second",
        id: 0x7365_636f,
        site: 0x6f6a_7620,
    },
    UnitWord {
        word: "third",
        id: 0x7468_6972,
        site: 0x6f6a_7635,
    },
    UnitWord {
        word: "fourth",
        id: 0x666f_7572,
        site: 0x6f6a_764a,
    },
    UnitWord {
        word: "fifth",
        id: 0x6669_6674,
        site: 0x6f6a_765f,
    },
    UnitWord {
        word: "sixth",
        id: 0x7369_7874,
        site: 0x6f6a_7674,
    },
    UnitWord {
        word: "small",
        id: 0x736d_616c,
        site: 0x6f6a_7689,
    },
    UnitWord {
        word: "medium",
        id: 0x6d65_6469,
        site: 0x6f6a_769e,
    },
    UnitWord {
        word: "large",
        id: 0x6c61_7267,
        site: 0x6f6a_76b3,
    },
    UnitWord {
        word: "gold",
        id: 0x676f_6c64,
        site: 0x6f6a_76c8,
    },
    UnitWord {
        word: "rallypoint",
        id: 0x7261_6c6c,
        site: 0x6f6a_76dd,
    },
    UnitWord {
        word: "eattree",
        id: 0x6561_7474,
        site: 0x6f6a_76f2,
    },
];

/// [0x6fbe_d140] AnimKind bone_ 骨骼变体词表（R403 定谳①，10 项，登记序＝登记站升序；
/// 登记体 FUN_6f6a73e0·extent [0x6f6a_73e0,0x6f6a_74b3)·id＝词去 bone_ 前缀后前 4 字符 BE 打包）。
pub const ANIM_KIND_WORD_TABLE: [UnitWord; 10] = [
    UnitWord {
        word: "bone_chest",
        id: 0x6368_6573,
        site: 0x6f6a_73f0,
    },
    UnitWord {
        word: "bone_foot",
        id: 0x666f_6f74,
        site: 0x6f6a_7405,
    },
    UnitWord {
        word: "bone_hand",
        id: 0x6861_6e64,
        site: 0x6f6a_741a,
    },
    UnitWord {
        word: "bone_head",
        id: 0x6865_6164,
        site: 0x6f6a_742f,
    },
    UnitWord {
        word: "bone_turret",
        id: 0x7475_7272,
        site: 0x6f6a_7444,
    },
    UnitWord {
        word: "alternate",
        id: 0x616c_7465,
        site: 0x6f6a_7459,
    },
    UnitWord {
        word: "left",
        id: 0x6c65_6674,
        site: 0x6f6a_746e,
    },
    UnitWord {
        word: "right",
        id: 0x7269_6768,
        site: 0x6f6a_7483,
    },
    UnitWord {
        word: "mount",
        id: 0x6d6f_756e,
        site: 0x6f6a_7498,
    },
    UnitWord {
        word: "smart",
        id: 0x736d_6172,
        site: 0x6f6a_74ad,
    },
];

/// [0x6fbe_d144] 词表槽（登记体各站 `mov ecx,[0x6fbe_d144]`；取用体 `FUN_6f6a7760`）。
pub const ANIM_SUB_WORD_TABLE_SLOT: u32 = 0x6fbe_d144;
/// [0x6fbe_d144] 词表登记体入口（`FUN_6f6a74c0`，extent 27 项）。
pub const ANIM_SUB_WORD_TABLE_BODY: u32 = 0x6f6a_74c0;
/// [0x6fbe_d140] 词表槽（登记体各站 `mov ecx,[0x6fbe_d140]`；取用体 `FUN_6f6a7730`）。
pub const ANIM_KIND_WORD_TABLE_SLOT: u32 = 0x6fbe_d140;
/// [0x6fbe_d140] 词表登记体入口（`FUN_6f6a73e0`，extent 10 项）。
pub const ANIM_KIND_WORD_TABLE_BODY: u32 = 0x6f6a_73e0;
/// 三件套族第三槽（既有 64 项标签词表 `WORD_TABLE_SLOT` 是 [0x6fbe_d148]）。
pub const ANIM_WORD_TABLE_FAMILY_SLOTS: [u32; 3] = [0x6fbe_d140, 0x6fbe_d144, 0x6fbe_d148];

/// 两新词表查词（整串、大小写不敏感；表外返 `None`）。
pub fn lookup_anim_sub_word(word: &str) -> Option<u32> {
    ANIM_SUB_WORD_TABLE
        .iter()
        .find(|w| w.word.eq_ignore_ascii_case(word))
        .map(|w| w.id)
}

/// AnimKind bone_ 词表查词（整串、大小写不敏感；表外返 `None`）。
pub fn lookup_anim_kind_word(word: &str) -> Option<u32> {
    ANIM_KIND_WORD_TABLE
        .iter()
        .find(|w| w.word.eq_ignore_ascii_case(word))
        .map(|w| w.id)
}
