//! CGameUI vt[3] 分发臂宿主登记表（`glue::gameui::vt3_dispatch::hosts`；E-0246 增补
//! 批 v／批 w／批 x 在档钉值·MENU-ARMHOSTS-W 消费写码窗，menu 台账 R493，2026-12-19）。
//!
//! **机械产出**：本文件由生成器自在档探针源解析生成（零手抄）——跳表 33 项与臂靶
//! 取自 `evidence/parsers/probe_e246v_runaway_ev.py`（JUMPTBL）与
//! `evidence/parsers/probe_e246w_armhosts_ev.py`（ARM_TGT／`B_NN_*`／`C_*`／`F690_E8`／
//! S1b），直调方宿主取自 `evidence/summaries/e246x-hotkeychain.txt`；特支/域臂四体的
//! 分发体尾跳站址取自 Game.dll 静态字节（与探针同一 capstone 走查读法）。每一行钉值由
//! 契约套件 `crates/war3/tests/gameui_vt3_dispatch_e0246w.rs` 对探针源文本与 Game.dll
//! 字节双向对拍（体 sha256／int3 尾垫／E8 rel32 靶／ret 字节／全 .text 进入通道 census）。
//!
//! **只登记身份与整流锚**：extent／指令条数／体字节 sha256／ret 站表／体内 E8 call
//! census／尾垫／进入通道。**不承载各宿主的行为语义**（语义名族沿留——行注里的 join
//! 文字是探针 PASS 行原标签的引用，不是业务命名）。

/// 跳表一臂：id→臂→宿主＋宿主 extent 整流锚。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arm {
    /// 事件 id（`[evt+8]`；跳表第 `id` 项，0..=0x20）。
    pub id: u8,
    /// 臂起点 VA＝跳表项值（`mov [ebp+8],edx; pop ebp; jmp rel32`，9B）。
    pub arm: u32,
    /// 臂宿主 VA（臂尾 E9 rel32 靶）。
    pub host: u32,
    /// 宿主 extent 尾（开区间）。
    pub end: u32,
    /// 宿主 own-body 指令条数。
    pub insns: u16,
    /// 宿主 own-body 字节 sha256（整流锚）。
    pub body_sha256: &'static str,
    /// 真尾垫 int3 条数。
    pub tail_pad_cc: u8,
}

impl Arm {
    /// 臂尾 E9 站（臂头 `mov [ebp+8],edx` 3B＋`pop ebp` 1B 之后）。
    pub const fn jmp_site(&self) -> u32 {
        self.arm + ARM_HEAD_BYTES
    }

    /// 宿主 own-body 字节数。
    pub const fn size(&self) -> u32 {
        self.end - self.host
    }
}

/// 臂头字节数（`89 55 08`＝`mov [ebp+8],edx` 3B＋`5D`＝`pop ebp` 1B）；其后的 E9 站
/// ＝`arm + ARM_HEAD_BYTES`。
pub const ARM_HEAD_BYTES: u32 = 4;

/// 臂块首址（地址序；臂块 [0x6f3519ef,0x6f351b18) stride 9B·与 id 序不同）。
pub const ARM_BLOCK_FIRST: u32 = 0x6f35_19ef;
/// 臂步进（9B）。
pub const ARM_STRIDE: u32 = 9;

/// id→臂宿主主表 33 项（下标＝id；33 靶全唯一·批 w S1「id→臂宿主主表」）。
///
/// 臂块在分发体内按**地址序**排布：id k 的臂块序＝`(ARMS[k].arm - ARM_BLOCK_FIRST) / 9`，
/// 不等于 k（例：id28 的臂 0x6f3519ef 是地址序首块、id0 的臂 0x6f351a49 是第 10 块）。
pub const ARMS: [Arm; 33] = [
    Arm {
        // id0：臂 `0x6f35_1a49`→宿主 `0x6f35_1690`〔0x2E4／215 条·批 w S1b（真体界勘正候选·批 v S2b 合并读数分解）〕（join：e0333 ⑦ join call 0x6f392060 站 0x6f3518d1／e0256 join call 0x6f1c3330 恰 4 站）
        id: 0,
        arm: 0x6f35_1a49,
        host: 0x6f35_1690,
        end: 0x6f35_1974,
        insns: 215,
        body_sha256: "a87be4df48ddffc502c445e0242f0b7eadf6713205a964e4228ce6a74571b3e7",
        tail_pad_cc: 12,
    },
    Arm {
        // id1：臂 `0x6f35_1a52`→宿主 `0x6f35_15c0`〔0xC9／67 条·批 w S2〕（join：e0335 聊天 handler join：E8 含 0x6f1c3330（CGameState 槽取值器·e0256 同族）／事件载荷 [+0x15]=槽/[+0x18]=串载荷读站在体／事件载荷 [+0x15]=槽/[+0x18]=串载荷读站在体）
        id: 1,
        arm: 0x6f35_1a52,
        host: 0x6f35_15c0,
        end: 0x6f35_1689,
        insns: 67,
        body_sha256: "05f95137c29763193e157bedcb1578d5bfc3e357ca82d97bc94df38d2b3b5b7c",
        tail_pad_cc: 7,
    },
    Arm {
        // id2：臂 `0x6f35_1a5b`→宿主 `0x6f35_14d0`〔0xCA／61 条·批 w S2〕
        id: 2,
        arm: 0x6f35_1a5b,
        host: 0x6f35_14d0,
        end: 0x6f35_159a,
        insns: 61,
        body_sha256: "0b81bbcf86cb369b2188a405d41721139ce0977c1a3de2601894453b885fa6ca",
        tail_pad_cc: 0,
    },
    Arm {
        // id3：臂 `0x6f35_1a6d`→宿主 `0x6f35_3180`〔0x21／13 条·批 w S2〕（join：e0333g callers=6 join：站 0x6f353193→0x6f354240（玩家设置带共调体·机读靶））
        id: 3,
        arm: 0x6f35_1a6d,
        host: 0x6f35_3180,
        end: 0x6f35_31a1,
        insns: 13,
        body_sha256: "d2b108b880d875218c4d84dbcecf283fdb869ac82c54acef8c404fdfebe6cf5e",
        tail_pad_cc: 15,
    },
    Arm {
        // id4：臂 `0x6f35_1a76`→宿主 `0x6f35_3530`〔0x21／13 条·批 w S2〕（join：e0333g callers=6 join：站 0x6f353543→0x6f354240（e0333g 记宿主 0x6f353510＝归属勘正候选·机读宿主=本体 id4））
        id: 4,
        arm: 0x6f35_1a76,
        host: 0x6f35_3530,
        end: 0x6f35_3551,
        insns: 13,
        body_sha256: "2da498da86d352d1d9c2eebd4ab86d77669cb405730f7aab5f055cec7352ca72",
        tail_pad_cc: 15,
    },
    Arm {
        // id5：臂 `0x6f35_1a7f`→宿主 `0x6f35_3330`〔0x3C／23 条·批 w S2〕（join：e0333g callers=6 join：站 0x6f35335c→0x6f354240（e0333g 记宿主 0x6f353310＝归属勘正候选·机读宿主=本体 id5））
        id: 5,
        arm: 0x6f35_1a7f,
        host: 0x6f35_3330,
        end: 0x6f35_336c,
        insns: 23,
        body_sha256: "468a93f15baac1dc9d3be440786b28f53e504d70408e197e4c484652601d2acd",
        tail_pad_cc: 4,
    },
    Arm {
        // id6：臂 `0x6f35_1a64`→宿主 `0x6f35_3370`〔0xE0／66 条·批 w S2〕
        id: 6,
        arm: 0x6f35_1a64,
        host: 0x6f35_3370,
        end: 0x6f35_3450,
        insns: 66,
        body_sha256: "8e6216699e429248be9961335f933c1c8964dc6af9f517796cc440e81a5d0f73",
        tail_pad_cc: 0,
    },
    Arm {
        // id7：臂 `0x6f35_1a88`→宿主 `0x6f35_1f50`〔0x5D／33 条·批 w S2〕
        id: 7,
        arm: 0x6f35_1a88,
        host: 0x6f35_1f50,
        end: 0x6f35_1fad,
        insns: 33,
        body_sha256: "0badf4d874fb631e85e8210780d845ac860f7915cd2d0ee6d4b0ddf02ce90c68",
        tail_pad_cc: 3,
    },
    Arm {
        // id8：臂 `0x6f35_1a91`→宿主 `0x6f35_2000`〔0x43／22 条·批 w S2〕
        id: 8,
        arm: 0x6f35_1a91,
        host: 0x6f35_2000,
        end: 0x6f35_2043,
        insns: 22,
        body_sha256: "1059fe6edfbd8af4c0d614bb6fa475922ccc1c2d447ce881840f7afc8eef1557",
        tail_pad_cc: 13,
    },
    Arm {
        // id9：臂 `0x6f35_1a9a`→宿主 `0x6f35_1fb0`〔0x43／22 条·批 w S2〕
        id: 9,
        arm: 0x6f35_1a9a,
        host: 0x6f35_1fb0,
        end: 0x6f35_1ff3,
        insns: 22,
        body_sha256: "93fbf620f10d30eed717ebb1074bd3bac2d92a80c804b3c73764a5a010f99b47",
        tail_pad_cc: 13,
    },
    Arm {
        // id10：臂 `0x6f35_1aa3`→宿主 `0x6f35_35c0`〔0x51／31 条·批 w S2〕（join：e0231 速度增减观察者 join（加速支）：读 e420→写 f910→55620 门→3bae40 通知）
        id: 10,
        arm: 0x6f35_1aa3,
        host: 0x6f35_35c0,
        end: 0x6f35_3611,
        insns: 31,
        body_sha256: "a35f79ddb29adc459dcfa877c9e737df6f4b3ea0f709d8f9aaa15ac91102f1bc",
        tail_pad_cc: 15,
    },
    Arm {
        // id11：臂 `0x6f35_1aac`→宿主 `0x6f35_3560`〔0x51／31 条·批 w S2〕（join：e0231 速度增减观察者 join（减速支）：同族四站）
        id: 11,
        arm: 0x6f35_1aac,
        host: 0x6f35_3560,
        end: 0x6f35_35b1,
        insns: 31,
        body_sha256: "b76740dae54c12618abe0cdae7c11c4491a940b93b04abbb2869a03771ec1a15",
        tail_pad_cc: 15,
    },
    Arm {
        // id12：臂 `0x6f35_1ab5`→宿主 `0x6f35_31b0`〔0x6D／41 条·批 w S2〕（join：e0333g callers=6 join：站 0x6f3531e1→0x6f354240）
        id: 12,
        arm: 0x6f35_1ab5,
        host: 0x6f35_31b0,
        end: 0x6f35_321d,
        insns: 41,
        body_sha256: "fa18e7353d678071a577d2112adb05b6d06676ff89ab900cf31f68f5c2441037",
        tail_pad_cc: 3,
    },
    Arm {
        // id13：臂 `0x6f35_1abe`→宿主 `0x6f35_2050`〔0x96／55 条·批 w S2〕
        id: 13,
        arm: 0x6f35_1abe,
        host: 0x6f35_2050,
        end: 0x6f35_20e6,
        insns: 55,
        body_sha256: "002ff3009b6430a60a9a954c8e4d432305efb3435295ad36048985dd411ed044",
        tail_pad_cc: 10,
    },
    Arm {
        // id14：臂 `0x6f35_1ac7`→宿主 `0x6f35_1f40`〔0xF／4 条·批 w S2〕
        id: 14,
        arm: 0x6f35_1ac7,
        host: 0x6f35_1f40,
        end: 0x6f35_1f4f,
        insns: 4,
        body_sha256: "be130b761fc4e05e36688a00e4f06747948e83d17abb1cada251046d2bea1cca",
        tail_pad_cc: 1,
    },
    Arm {
        // id15：臂 `0x6f35_1afd`→宿主 `0x6f35_3220`〔0x55／33 条·批 w S2〕
        id: 15,
        arm: 0x6f35_1afd,
        host: 0x6f35_3220,
        end: 0x6f35_3275,
        insns: 33,
        body_sha256: "55cd76cd525f1add173040f2efbcf335354ec58e8f3c4205b08c72f5e43302d7",
        tail_pad_cc: 11,
    },
    Arm {
        // id16：臂 `0x6f35_1ad0`→宿主 `0x6f35_32c0`〔0x3F／16 条·批 w S2〕（join：e0340 island3 join：释放 FUN_6f057790＋分配 FUN_6f057d50（全配对体·机读精化）／4.0f 立即（mov [esp] 形）＋island3 回调指针 mov ecx,0x6f358090 恰 1＋[+0x248] 槽站／4.0f 立即（mov [esp] 形）＋island3 回调指针 mov ecx,0x6f358090 恰 1＋[+0x248] 槽站／4.0f 立即（mov [esp] 形）＋island3 回调指针 mov ecx,0x6f358090 恰 1＋[+0x248] 槽站）
        id: 16,
        arm: 0x6f35_1ad0,
        host: 0x6f35_32c0,
        end: 0x6f35_32ff,
        insns: 16,
        body_sha256: "4745f90fdd401addd38e91ba7595c016eea3ee2b5a7e4ae1f91225dd2b128cc0",
        tail_pad_cc: 1,
    },
    Arm {
        // id17：臂 `0x6f35_1ad9`→宿主 `0x6f35_3300`〔0x8／2 条·批 w S2〕
        id: 17,
        arm: 0x6f35_1ad9,
        host: 0x6f35_3300,
        end: 0x6f35_3308,
        insns: 2,
        body_sha256: "0313bfd0cef5226e9622da4eb89d7f2953dbe8898785549f15943417f539bac8",
        tail_pad_cc: 8,
    },
    Arm {
        // id18：臂 `0x6f35_1ae2`→宿主 `0x6f35_3280`〔0x37／16 条·批 w S2〕（join：e0340 join 精化＝释放半边体：0x6f057790 释放支＋0x6f34e720 退场支（无 0x6f057d50 分配·与 id16 全配对分形）／[+0x248] 槽站在体）
        id: 18,
        arm: 0x6f35_1ae2,
        host: 0x6f35_3280,
        end: 0x6f35_32b7,
        insns: 16,
        body_sha256: "f137bd102a4ebb4095a58f864884438019427f0e6643b284565e705c51041c15",
        tail_pad_cc: 9,
    },
    Arm {
        // id19：臂 `0x6f35_1aeb`→宿主 `0x6f35_3320`〔0xF／4 条·批 w S2〕
        id: 19,
        arm: 0x6f35_1aeb,
        host: 0x6f35_3320,
        end: 0x6f35_332f,
        insns: 4,
        body_sha256: "7bfe989341754a06275452e0da1e837503d495c72f611597bdfc790dece4508b",
        tail_pad_cc: 1,
    },
    Arm {
        // id20：臂 `0x6f35_1af4`→宿主 `0x6f35_3310`〔0xF／4 条·批 w S2〕（join：e0340 退场路 join：FUN_6f34e720（id18 退场支同 callee 族））
        id: 20,
        arm: 0x6f35_1af4,
        host: 0x6f35_3310,
        end: 0x6f35_331f,
        insns: 4,
        body_sha256: "d6b9bd1a3a36aa7efbeb67ab4cfe6246e2b1fc4ad38543ff31a947bf4d9e90dc",
        tail_pad_cc: 1,
    },
    Arm {
        // id21：臂 `0x6f35_1a25`→宿主 `0x6f35_3040`〔0x48／25 条·批 w S2〕
        id: 21,
        arm: 0x6f35_1a25,
        host: 0x6f35_3040,
        end: 0x6f35_3088,
        insns: 25,
        body_sha256: "9a187fe197c54f6f65682a7d1cdc1362eecab25037768bcbf257811dc120f33d",
        tail_pad_cc: 8,
    },
    Arm {
        // id22：臂 `0x6f35_1a0a`→宿主 `0x6f35_3090`〔0x57／29 条·批 w S2〕
        id: 22,
        arm: 0x6f35_1a0a,
        host: 0x6f35_3090,
        end: 0x6f35_30e7,
        insns: 29,
        body_sha256: "18fb86f192fa1b264ac00d2689daa02eafb5c1db7adc867352845bb7d2543623",
        tail_pad_cc: 9,
    },
    Arm {
        // id23：臂 `0x6f35_1a13`→宿主 `0x6f35_2d30`〔0x3D／23 条·批 w S2〕
        id: 23,
        arm: 0x6f35_1a13,
        host: 0x6f35_2d30,
        end: 0x6f35_2d6d,
        insns: 23,
        body_sha256: "8b348248e4c3dad9942a3e8f4137fe2f1541adc686e75250be318f5555666d8a",
        tail_pad_cc: 3,
    },
    Arm {
        // id24：臂 `0x6f35_1a1c`→宿主 `0x6f35_2fe0`〔0x57／29 条·批 w S2〕
        id: 24,
        arm: 0x6f35_1a1c,
        host: 0x6f35_2fe0,
        end: 0x6f35_3037,
        insns: 29,
        body_sha256: "b6b78766bde11dd5328bfcd656678c6c88fdfacad6853ea7f9056894d3c608b8",
        tail_pad_cc: 9,
    },
    Arm {
        // id25：臂 `0x6f35_1a2e`→宿主 `0x6f35_2dc0`〔0x1DA／133 条·批 w S2〕
        id: 25,
        arm: 0x6f35_1a2e,
        host: 0x6f35_2dc0,
        end: 0x6f35_2f9a,
        insns: 133,
        body_sha256: "9d3a643eb635a1546677293833e28d64d65c34f6e1a87a0af785e4fecf3b0aa9",
        tail_pad_cc: 6,
    },
    Arm {
        // id26：臂 `0x6f35_1a37`→宿主 `0x6f35_2fa0`〔0x40／20 条·批 w S2〕
        id: 26,
        arm: 0x6f35_1a37,
        host: 0x6f35_2fa0,
        end: 0x6f35_2fe0,
        insns: 20,
        body_sha256: "267cf325fd44d6179edc222bf5b74f8fc9de0266a042dbc9b6db882ece9fcd76",
        tail_pad_cc: 0,
    },
    Arm {
        // id27：臂 `0x6f35_1a40`→宿主 `0x6f35_1ec0`〔0x3B／22 条·批 w S2〕
        id: 27,
        arm: 0x6f35_1a40,
        host: 0x6f35_1ec0,
        end: 0x6f35_1efb,
        insns: 22,
        body_sha256: "af3fb80949e68146095e10530a8a011775bfb9c957195d1d18ad47ad22caea5d",
        tail_pad_cc: 5,
    },
    Arm {
        // id28：臂 `0x6f35_19ef`→宿主 `0x6f35_1c70`〔0xD2／49 条·批 v S2（P3 处理块·跳表后直落代码区）〕（join：E9 站 0x6f3519f3 臂靶）
        id: 28,
        arm: 0x6f35_19ef,
        host: 0x6f35_1c70,
        end: 0x6f35_1d42,
        insns: 49,
        body_sha256: "30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b",
        tail_pad_cc: 14,
    },
    Arm {
        // id29：臂 `0x6f35_19f8`→宿主 `0x6f35_3490`〔0x71／27 条·批 w S2〕
        id: 29,
        arm: 0x6f35_19f8,
        host: 0x6f35_3490,
        end: 0x6f35_3501,
        insns: 27,
        body_sha256: "1c8e1f17d200b61b54c1c30afef1078193549920fdf20d94131fb933117d80bb",
        tail_pad_cc: 15,
    },
    Arm {
        // id30：臂 `0x6f35_1a01`→宿主 `0x6f35_1980`〔0x3A／16 条·批 w S1b（id0x1e 处理桩独立体）〕（join：批 t⑤ [ecx+0x180]/[ecx+0x400] 三站归属精化（批 w 勘正②））
        id: 30,
        arm: 0x6f35_1a01,
        host: 0x6f35_1980,
        end: 0x6f35_19ba,
        insns: 16,
        body_sha256: "7b447b13ba288ed0f473779f74492cb73d59fa037103f537230dd318937a1636",
        tail_pad_cc: 6,
    },
    Arm {
        // id31：臂 `0x6f35_1b0f`→宿主 `0x6f35_1290`〔0x3F／23 条·批 w S2〕（join：机读站：0x6f350bb0@0x6f3512ac＋0x6f34da80@0x6f3512c0（e0210d18 体起归属勘正候选注记＝站在本体机读））
        id: 31,
        arm: 0x6f35_1b0f,
        host: 0x6f35_1290,
        end: 0x6f35_12cf,
        insns: 23,
        body_sha256: "4713f5050fd6ea0afa5a8604a9df1fc10e850300a9a45f99293eb55d1ffca3b4",
        tail_pad_cc: 1,
    },
    Arm {
        // id32：臂 `0x6f35_1b06`→宿主 `0x6f35_3450`〔0x3F／23 条·批 w S2〕
        id: 32,
        arm: 0x6f35_1b06,
        host: 0x6f35_3450,
        end: 0x6f35_348f,
        insns: 23,
        body_sha256: "e2a64ac8f3eee694d2b3ba0eaea2d1b11be69aa6eb80049a3b086a4df645c334",
        tail_pad_cc: 1,
    },
];

/// 批 w S2 own-body 全转录体（跳表余臂 30 体＝id 1..=0x20 除 id28；合计 911 条）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostBody {
    /// 事件 id。
    pub id: u8,
    /// ret 站表（升址序）。
    pub ret_sites: &'static [u32],
    /// 体内 E8 call census：`(站 VA, 靶 VA)`，地址序。
    pub calls: &'static [(u32, u32)],
    /// 进入通道直调方：全 .text 内 `E8 rel32`→宿主体起的站及其所在宿主
    /// `(站, 宿主起, 宿主尾)`；空＝纯跳表派发（28/30 体）。
    pub direct_callers: &'static [(u32, u32, u32)],
}

/// 批 w S2 30 体（id 升序）。
pub const HOST_BODIES: [HostBody; 30] = [
    HostBody {
        // id1 `0x6f3515c0`（ret 1 站·E8 10 站·直调方 0）。
        id: 1,
        ret_sites: &[0x6f35_1686],
        calls: &[
            (0x6f35_15db, 0x6f35_0ac0),
            (0x6f35_15f3, 0x6f1c_3330),
            (0x6f35_1604, 0x6f03_9860),
            (0x6f35_160f, 0x6f24_9330),
            (0x6f35_161f, 0x6f35_0c20),
            (0x6f35_1638, 0x6f12_06e2),
            (0x6f35_1641, 0x6f2a_2300),
            (0x6f35_164b, 0x6f33_bc20),
            (0x6f35_166c, 0x6f35_5cf0),
            (0x6f35_167e, 0x6f77_1125),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id2 `0x6f3514d0`（ret 1 站·E8 4 站·直调方 0）。
        id: 2,
        ret_sites: &[0x6f35_1597],
        calls: &[
            (0x6f35_1518, 0x6f29_c860),
            (0x6f35_1533, 0x6f2a_1ba0),
            (0x6f35_157d, 0x6f38_d130),
            (0x6f35_158f, 0x6f77_1125),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id3 `0x6f353180`（ret 1 站·E8 1 站·直调方 0）。
        id: 3,
        ret_sites: &[0x6f35_319e],
        calls: &[(0x6f35_3193, 0x6f35_4240)],
        direct_callers: &[],
    },
    HostBody {
        // id4 `0x6f353530`（ret 1 站·E8 1 站·直调方 0）。
        id: 4,
        ret_sites: &[0x6f35_354e],
        calls: &[(0x6f35_3543, 0x6f35_4240)],
        direct_callers: &[],
    },
    HostBody {
        // id5 `0x6f353330`（ret 1 站·E8 2 站·直调方 0）。
        id: 5,
        ret_sites: &[0x6f35_3369],
        calls: &[(0x6f35_3342, 0x6f35_8be0), (0x6f35_335c, 0x6f35_4240)],
        direct_callers: &[],
    },
    HostBody {
        // id6 `0x6f353370`（ret 1 站·E8 6 站·直调方 0）。
        id: 6,
        ret_sites: &[0x6f35_344d],
        calls: &[
            (0x6f35_3390, 0x6f30_e020),
            (0x6f35_33a8, 0x6f09_0b00),
            (0x6f35_33d7, 0x6f09_0b00),
            (0x6f35_33ea, 0x6f34_f730),
            (0x6f35_3403, 0x6f12_05d4),
            (0x6f35_3445, 0x6f77_1125),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id7 `0x6f351f50`（ret 1 站·E8 3 站·直调方 0）。
        id: 7,
        ret_sites: &[0x6f35_1faa],
        calls: &[
            (0x6f35_1f6a, 0x6f30_e910),
            (0x6f35_1f73, 0x6f30_e9a0),
            (0x6f35_1f9e, 0x6f21_2450),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id8 `0x6f352000`（ret 1 站·E8 3 站·直调方 0）。
        id: 8,
        ret_sites: &[0x6f35_2040],
        calls: &[
            (0x6f35_2013, 0x6f30_e910),
            (0x6f35_201c, 0x6f30_e9a0),
            (0x6f35_2035, 0x6f21_2450),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id9 `0x6f351fb0`（ret 1 站·E8 3 站·直调方 0）。
        id: 9,
        ret_sites: &[0x6f35_1ff0],
        calls: &[
            (0x6f35_1fc3, 0x6f30_e910),
            (0x6f35_1fcc, 0x6f30_e9a0),
            (0x6f35_1fe5, 0x6f21_2450),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id10 `0x6f3535c0`（ret 1 站·E8 4 站·直调方 1）。
        id: 10,
        ret_sites: &[0x6f35_360e],
        calls: &[
            (0x6f35_35cf, 0x6f30_e420),
            (0x6f35_35ee, 0x6f30_f910),
            (0x6f35_35f5, 0x6f35_5620),
            (0x6f35_3601, 0x6f3b_ae40),
        ],
        direct_callers: &[(0x6f35_00c9, 0x6f35_0070, 0x6f35_00dd)],
    },
    HostBody {
        // id11 `0x6f353560`（ret 1 站·E8 4 站·直调方 1）。
        id: 11,
        ret_sites: &[0x6f35_35ae],
        calls: &[
            (0x6f35_356f, 0x6f30_e420),
            (0x6f35_358e, 0x6f30_f910),
            (0x6f35_3595, 0x6f35_5620),
            (0x6f35_35a1, 0x6f3b_ae40),
        ],
        direct_callers: &[(0x6f34_e5a9, 0x6f34_e550, 0x6f34_e5bd)],
    },
    HostBody {
        // id12 `0x6f3531b0`（ret 1 站·E8 7 站·直调方 0）。
        id: 12,
        ret_sites: &[0x6f35_321a],
        calls: &[
            (0x6f35_31c0, 0x6f30_e020),
            (0x6f35_31ca, 0x6f30_df40),
            (0x6f35_31e1, 0x6f35_4240),
            (0x6f35_31e6, 0x6f30_e9a0),
            (0x6f35_31f1, 0x6f35_5620),
            (0x6f35_3200, 0x6f3b_e5c0),
            (0x6f35_320d, 0x6f35_6f30),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id13 `0x6f352050`（ret 1 站·E8 6 站·直调方 0）。
        id: 13,
        ret_sites: &[0x6f35_20e3],
        calls: &[
            (0x6f35_2062, 0x6f30_db40),
            (0x6f35_207a, 0x6f30_e020),
            (0x6f35_2087, 0x6f34_e6c0),
            (0x6f35_20a3, 0x6f30_e020),
            (0x6f35_20ba, 0x6f30_e020),
            (0x6f35_20cd, 0x6f39_bd90),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id14 `0x6f351f40`（ret 1 站·E8 1 站·直调方 0）。
        id: 14,
        ret_sites: &[0x6f35_1f4c],
        calls: &[(0x6f35_1f42, 0x6f34_e6c0)],
        direct_callers: &[],
    },
    HostBody {
        // id15 `0x6f353220`（ret 1 站·E8 4 站·直调方 0）。
        id: 15,
        ret_sites: &[0x6f35_3272],
        calls: &[
            (0x6f35_322f, 0x6f30_db40),
            (0x6f35_323c, 0x6f30_e020),
            (0x6f35_324f, 0x6f30_e020),
            (0x6f35_3262, 0x6f39_1010),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id16 `0x6f3532c0`（ret 1 站·E8 2 站·直调方 0）。
        id: 16,
        ret_sites: &[0x6f35_32fc],
        calls: &[(0x6f35_32cd, 0x6f05_7790), (0x6f35_32eb, 0x6f05_7d50)],
        direct_callers: &[],
    },
    HostBody {
        // id17 `0x6f353300`（ret 1 站·E8 0 站·直调方 0）。
        id: 17,
        ret_sites: &[0x6f35_3305],
        calls: &[],
        direct_callers: &[],
    },
    HostBody {
        // id18 `0x6f353280`（ret 2 站·E8 2 站·直调方 0）。
        id: 18,
        ret_sites: &[0x6f35_32a2, 0x6f35_32b4],
        calls: &[(0x6f35_328d, 0x6f05_7790), (0x6f35_32a9, 0x6f34_e720)],
        direct_callers: &[],
    },
    HostBody {
        // id19 `0x6f353320`（ret 1 站·E8 1 站·直调方 0）。
        id: 19,
        ret_sites: &[0x6f35_332c],
        calls: &[(0x6f35_3322, 0x6f34_e720)],
        direct_callers: &[],
    },
    HostBody {
        // id20 `0x6f353310`（ret 1 站·E8 1 站·直调方 0）。
        id: 20,
        ret_sites: &[0x6f35_331c],
        calls: &[(0x6f35_3312, 0x6f34_e720)],
        direct_callers: &[],
    },
    HostBody {
        // id21 `0x6f353040`（ret 2 站·E8 3 站·直调方 0）。
        id: 21,
        ret_sites: &[0x6f35_306c, 0x6f35_3085],
        calls: &[
            (0x6f35_304c, 0x6f35_0bb0),
            (0x6f35_3060, 0x6f34_da80),
            (0x6f35_3079, 0x6f35_6ac0),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id22 `0x6f353090`（ret 2 站·E8 4 站·直调方 0）。
        id: 22,
        ret_sites: &[0x6f35_30bc, 0x6f35_30e4],
        calls: &[
            (0x6f35_309c, 0x6f35_0bb0),
            (0x6f35_30b0, 0x6f34_da80),
            (0x6f35_30d1, 0x6f3b_4fe0),
            (0x6f35_30d8, 0x6f35_73b0),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id23 `0x6f352d30`（ret 2 站·E8 3 站·直调方 0）。
        id: 23,
        ret_sites: &[0x6f35_2d5c, 0x6f35_2d6a],
        calls: &[
            (0x6f35_2d3c, 0x6f35_0bb0),
            (0x6f35_2d50, 0x6f34_da80),
            (0x6f35_2d63, 0x6f35_2d70),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id24 `0x6f352fe0`（ret 2 站·E8 4 站·直调方 0）。
        id: 24,
        ret_sites: &[0x6f35_300c, 0x6f35_3034],
        calls: &[
            (0x6f35_2fec, 0x6f35_0bb0),
            (0x6f35_3000, 0x6f34_da80),
            (0x6f35_3021, 0x6f3b_4b70),
            (0x6f35_3028, 0x6f35_6270),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id25 `0x6f352dc0`（ret 1 站·E8 13 站·直调方 0）。
        id: 25,
        ret_sites: &[0x6f35_2f97],
        calls: &[
            (0x6f35_2e06, 0x6f77_16ba),
            (0x6f35_2e20, 0x6f77_16ba),
            (0x6f35_2e40, 0x6f09_0b00),
            (0x6f35_2e6f, 0x6f09_0b00),
            (0x6f35_2e9b, 0x6f09_0b00),
            (0x6f35_2ec3, 0x6f09_0b00),
            (0x6f35_2eeb, 0x6f09_0b00),
            (0x6f35_2f04, 0x6f09_0b00),
            (0x6f35_2f18, 0x6f34_f8b0),
            (0x6f35_2f41, 0x6f3b_3f40),
            (0x6f35_2f48, 0x6f34_f820),
            (0x6f35_2f6c, 0x6f3b_3de0),
            (0x6f35_2f8f, 0x6f77_1125),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id26 `0x6f352fa0`（ret 1 站·E8 2 站·直调方 0）。
        id: 26,
        ret_sites: &[0x6f35_2fdd],
        calls: &[(0x6f35_2fa4, 0x6f34_f8b0), (0x6f35_2fad, 0x6f34_f820)],
        direct_callers: &[],
    },
    HostBody {
        // id27 `0x6f351ec0`（ret 2 站·E8 3 站·直调方 0）。
        id: 27,
        ret_sites: &[0x6f35_1eec, 0x6f35_1ef8],
        calls: &[
            (0x6f35_1ecc, 0x6f35_0bb0),
            (0x6f35_1ee0, 0x6f34_da80),
            (0x6f35_1ef1, 0x6f35_1f00),
        ],
        direct_callers: &[],
    },
    HostBody {
        // id29 `0x6f353490`（ret 2 站·E8 1 站·直调方 0）。
        id: 29,
        ret_sites: &[0x6f35_34cb, 0x6f35_34fe],
        calls: &[(0x6f35_34d0, 0x6f35_4fc0)],
        direct_callers: &[],
    },
    HostBody {
        // id31 `0x6f351290`（ret 2 站·E8 2 站·直调方 0）。
        id: 31,
        ret_sites: &[0x6f35_12a3, 0x6f35_12cc],
        calls: &[(0x6f35_12ac, 0x6f35_0bb0), (0x6f35_12c0, 0x6f34_da80)],
        direct_callers: &[],
    },
    HostBody {
        // id32 `0x6f353450`（ret 2 站·E8 2 站·直调方 0）。
        id: 32,
        ret_sites: &[0x6f35_3463, 0x6f35_348c],
        calls: &[(0x6f35_346c, 0x6f35_0bb0), (0x6f35_3480, 0x6f34_da80)],
        direct_callers: &[],
    },
];

/// id0 臂宿主 `FUN_6f351690` 真体 [0x6f351690,0x6f351974) 的体内 E8 call census
/// （30 站·批 w S1b `F690_E8`；`(站 VA, 靶 VA)` 地址序）。
pub const ID0_HOST_CALLS: [(u32, u32); 30] = [
    (0x6f35_16cc, 0x6f39_9630),
    (0x6f35_16e4, 0x6f30_e910),
    (0x6f35_16f2, 0x6f17_9c60),
    (0x6f35_1702, 0x6f35_4700),
    (0x6f35_1714, 0x6f30_e2d0),
    (0x6f35_1720, 0x6f35_0af0),
    (0x6f35_1730, 0x6f34_dfa0),
    (0x6f35_1747, 0x6f12_06e2),
    (0x6f35_1750, 0x6f2a_2300),
    (0x6f35_175d, 0x6f30_2060),
    (0x6f35_177c, 0x6f12_0634),
    (0x6f35_1787, 0x6f39_9430),
    (0x6f35_17c2, 0x6f34_9820),
    (0x6f35_17d8, 0x6f12_05d4),
    (0x6f35_17e8, 0x6f18_cb00),
    (0x6f35_1806, 0x6f1c_3330),
    (0x6f35_1822, 0x6f03_9860),
    (0x6f35_1848, 0x6f34_9840),
    (0x6f35_1855, 0x6f30_db40),
    (0x6f35_1876, 0x6f35_5cf0),
    (0x6f35_1895, 0x6f38_d030),
    (0x6f35_18ac, 0x6f1c_3330),
    (0x6f35_18b3, 0x6f24_1ea0),
    (0x6f35_18d1, 0x6f39_2060),
    (0x6f35_18ee, 0x6f77_1125),
    (0x6f35_190b, 0x6f1c_3330),
    (0x6f35_1912, 0x6f23_de10),
    (0x6f35_1928, 0x6f1c_3330),
    (0x6f35_1947, 0x6f1c_4fb0),
    (0x6f35_196a, 0x6f34_9820),
];

/// 特支／域臂宿主（非跳表进入：分发体域臂段 `jmp rel32` 尾跳；合计 741 条）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialHost {
    /// 事件码（`[evt+8]`）。
    pub code: u32,
    /// 分发体尾跳站（`E9 rel32`→宿主；域臂段内）。
    pub jmp_site: u32,
    /// 宿主 VA。
    pub host: u32,
    /// 宿主 extent 尾（开区间）。
    pub end: u32,
    /// 宿主 own-body 指令条数。
    pub insns: u16,
    /// 宿主 own-body 字节 sha256（整流锚）。
    pub body_sha256: &'static str,
    /// ret 站表（升址序）。
    pub ret_sites: &'static [u32],
    /// 体内 E8 call census：`(站 VA, 靶 VA)`，地址序。
    pub calls: &'static [(u32, u32)],
    /// 真尾垫 int3 条数。
    pub tail_pad_cc: u8,
}

impl SpecialHost {
    /// 宿主 own-body 字节数。
    pub const fn size(&self) -> u32 {
        self.end - self.host
    }
}

/// 特支／域臂四体（事件码升序）。
pub const SPECIAL_HOSTS: [SpecialHost; 4] = [
    SpecialHost {
        // 特支 `0x40040065`→宿主 `0x6f351d50`〔0x16F／113 条·ret 2 站·E8 17 站·批 w S3〕（join：e0213 编排中枢 join：双发送核 0x6f3496b0＋暂停支 0x6f27ed20/0x6f27df60＋恢复链 0x6f3011a0＋旗标读取体 0x6f30e3c0＋异或翻转体 0x6f30eb20（+0x22bc 域机）／命令 [+0x10]／CGameUI 门 [+0x25c]/[+0x260] 读站在体／命令 [+0x10]／CGameUI 门 [+0x25c]/[+0x260] 读站在体／命令 [+0x10]／CGameUI 门 [+0x25c]/[+0x260] 读站在体）
        code: 0x4004_0065,
        jmp_site: 0x6f35_1bb9,
        host: 0x6f35_1d50,
        end: 0x6f35_1ebf,
        insns: 113,
        body_sha256: "20d527af95bfdc7153c645bd5286f6ab67e5ef6e0efb0835668aa923a95c1772",
        ret_sites: &[0x6f35_1df4, 0x6f35_1ebc],
        calls: &[
            (0x6f35_1d84, 0x6f34_2ef0),
            (0x6f35_1d9e, 0x6f36_c240),
            (0x6f35_1db5, 0x6f36_2120),
            (0x6f35_1dbc, 0x6f36_c240),
            (0x6f35_1dd3, 0x6f36_d230),
            (0x6f35_1dd8, 0x6f30_e910),
            (0x6f35_1df7, 0x6f30_e9a0),
            (0x6f35_1e22, 0x6f35_5620),
            (0x6f35_1e2d, 0x6f39_c920),
            (0x6f35_1e36, 0x6f30_e3c0),
            (0x6f35_1e3f, 0x6f30_eb20),
            (0x6f35_1e46, 0x6f30_e3c0),
            (0x6f35_1e4f, 0x6f30_eb20),
            (0x6f35_1e73, 0x6f30_11a0),
            (0x6f35_1e84, 0x6f34_96b0),
            (0x6f35_1e90, 0x6f27_ed20),
            (0x6f35_1ea1, 0x6f27_df60),
        ],
        tail_pad_cc: 1,
    },
    SpecialHost {
        // 特支 `0x40060064`→宿主 `0x6f3520f0`〔0x65D／462 条·ret 18 站·E8 53 站·批 w S3〕
        code: 0x4006_0064,
        jmp_site: 0x6f35_1bc2,
        host: 0x6f35_20f0,
        end: 0x6f35_274d,
        insns: 462,
        body_sha256: "ea5b9597c91cd1031e3793972b7bd036e23c8864d4c206bff9f4f3d4d08cd092",
        ret_sites: &[
            0x6f35_2173,
            0x6f35_2217,
            0x6f35_234c,
            0x6f35_238d,
            0x6f35_23ce,
            0x6f35_23fa,
            0x6f35_2431,
            0x6f35_248f,
            0x6f35_24c5,
            0x6f35_24df,
            0x6f35_24ee,
            0x6f35_257c,
            0x6f35_25e1,
            0x6f35_2644,
            0x6f35_26a1,
            0x6f35_26f1,
            0x6f35_2741,
            0x6f35_274a,
        ],
        calls: &[
            (0x6f35_2149, 0x6f35_0a90),
            (0x6f35_2152, 0x6f30_e9a0),
            (0x6f35_2163, 0x6f39_2060),
            (0x6f35_2199, 0x6f35_7f10),
            (0x6f35_21a0, 0x6f25_2350),
            (0x6f35_21b7, 0x6f05_76f0),
            (0x6f35_21d8, 0x6f34_f280),
            (0x6f35_2209, 0x6f35_6ac0),
            (0x6f35_225b, 0x6f30_e9a0),
            (0x6f35_2264, 0x6f30_f560),
            (0x6f35_226d, 0x6f30_db40),
            (0x6f35_2276, 0x6f30_e090),
            (0x6f35_227f, 0x6f35_0af0),
            (0x6f35_229b, 0x6f1c_3330),
            (0x6f35_22b3, 0x6f24_9330),
            (0x6f35_22ec, 0x6f30_e9a0),
            (0x6f35_22f9, 0x6f30_e910),
            (0x6f35_2311, 0x6f3b_0600),
            (0x6f35_2318, 0x6f35_0a70),
            (0x6f35_2326, 0x6f35_6ac0),
            (0x6f35_232e, 0x6f3b_1b10),
            (0x6f35_233e, 0x6f3b_1620),
            (0x6f35_2378, 0x6f3b_4fe0),
            (0x6f35_237f, 0x6f35_73b0),
            (0x6f35_23b9, 0x6f3b_4b70),
            (0x6f35_23c0, 0x6f35_6270),
            (0x6f35_23ec, 0x6f35_2d70),
            (0x6f35_2423, 0x6f35_1f00),
            (0x6f35_2460, 0x6f30_e9a0),
            (0x6f35_246b, 0x6f35_5620),
            (0x6f35_2472, 0x6f3a_5480),
            (0x6f35_249d, 0x6f35_0a90),
            (0x6f35_24a6, 0x6f30_e9a0),
            (0x6f35_24b7, 0x6f39_2060),
            (0x6f35_24c8, 0x6f25_2790),
            (0x6f35_24e5, 0x6f35_3510),
            (0x6f35_2504, 0x6f1c_3330),
            (0x6f35_2515, 0x6f1c_3360),
            (0x6f35_2534, 0x6f30_e910),
            (0x6f35_2569, 0x6f34_2ef0),
            (0x6f35_256e, 0x6f3a_8360),
            (0x6f35_25bc, 0x6f35_0a70),
            (0x6f35_25d3, 0x6f35_6ac0),
            (0x6f35_25ff, 0x6f35_0a70),
            (0x6f35_2627, 0x6f3b_0600),
            (0x6f35_2636, 0x6f35_6ac0),
            (0x6f35_2647, 0x6f30_e9a0),
            (0x6f35_267b, 0x6f1c_3330),
            (0x6f35_2693, 0x6f35_6f30),
            (0x6f35_26cc, 0x6f35_0a70),
            (0x6f35_26e3, 0x6f35_6ac0),
            (0x6f35_271c, 0x6f35_0a70),
            (0x6f35_2733, 0x6f35_6ac0),
        ],
        tail_pad_cc: 0,
    },
    SpecialHost {
        // 域臂 `0x40060066`→宿主 `0x6f352790`〔0x6D／43 条·ret 2 站·E8 2 站·批 w S3〕
        code: 0x4006_0066,
        jmp_site: 0x6f35_1be7,
        host: 0x6f35_2790,
        end: 0x6f35_27fd,
        insns: 43,
        body_sha256: "a26f7c5057934f164285a704271ccfdeaa358469fd6913648a6e2e126f8a35bd",
        ret_sites: &[0x6f35_27f2, 0x6f35_27fa],
        calls: &[(0x6f35_27d3, 0x6f35_7f10), (0x6f35_27da, 0x6f25_2350)],
        tail_pad_cc: 3,
    },
    SpecialHost {
        // 域臂 `0x40060067`→宿主 `0x6f3512d0`〔0x1AD／123 条·ret 4 站·E8 14 站·批 w S3〕（join：e0231 join：FUN_6f3512d0 调读取体 FUN_6f30e420／e0210d18 sendband join：四站→{0x6f3490f0/9260/93d0/9540}（站∈本体机读·体起归属勘正候选））
        code: 0x4006_0067,
        jmp_site: 0x6f35_1bde,
        host: 0x6f35_12d0,
        end: 0x6f35_147d,
        insns: 123,
        body_sha256: "eec92d266c3d651651c98376a3ad36bb2a3471e4c27221ba56a68355b169daed",
        ret_sites: &[0x6f35_1380, 0x6f35_13cd, 0x6f35_1467, 0x6f35_147a],
        calls: &[
            (0x6f35_132c, 0x6f30_e9a0),
            (0x6f35_133b, 0x6f30_e420),
            (0x6f35_1354, 0x6f30_0b30),
            (0x6f35_1368, 0x6f34_93d0),
            (0x6f35_1383, 0x6f30_e910),
            (0x6f35_13a4, 0x6f30_0990),
            (0x6f35_13b5, 0x6f34_90f0),
            (0x6f35_13d0, 0x6f30_e9a0),
            (0x6f35_13df, 0x6f30_e420),
            (0x6f35_13f8, 0x6f30_0b70),
            (0x6f35_140c, 0x6f34_9540),
            (0x6f35_1418, 0x6f30_e910),
            (0x6f35_143e, 0x6f30_09d0),
            (0x6f35_144f, 0x6f34_9260),
        ],
        tail_pad_cc: 0,
    },
];

/// 分发体自身整流锚（批 v S2）：P1 [0x6f3519c0,0x6f351bec) 0x22C／176 条、
/// P3 [0x6f351c70,0x6f351d42) 0xD2／49 条。
pub const DISPATCHER_P1_SHA256: &str =
    "7c69732840862aaa9a2c8ec37fdf4bb83645e9664a35fcae68143dfb6471e3e0";
pub const DISPATCHER_P3_SHA256: &str =
    "30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b";
