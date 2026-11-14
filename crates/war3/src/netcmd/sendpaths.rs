//! 发送侧六带 67 体逐体归型（刀18：SEND_PATHS+SendBand/SendTyping/SendEvidence+查询）。

// ===== 发送侧六带逐体归型（刀18；E-0210 未决③闭合） =====
//
// 证据面（docs/evidence/e0210.md 刀18 节）：
// - 表4 六带 67 体逐体反编译（raw `out-20261113023430-e0210d18-send1-cem9.json`
//   62 体 + job-d 5 体）：带体=「构造 CDataStore(FUN_6f2522a0)→写 this+0x14
//   子码字节(FUN_6f04dfa0)→家族序列化助手→发送原语 FUN_6f30f1b0」模板；
// - 序列化助手 65 体（raw `out-20261113023850-e0210d18-serializers-akpp.json`）；
// - 零桥构造扫描 `evidence/summaries/e0210d18-sendband.txt`（双跑同哈希）：
//   调用方栈对象码 imm32/vt 写位点（[D4]，严格窗=体起..调用点）；E8+E9 尾调边；
// - 宿主伪码（raw `out-20261113025928-e0210d18-xrefs-callers-yh85.json`）+
//   ctor 内码 imm32 字节直读（SyncStore 四 ctor 钉定）；
// - 收侧 case→读域体映射（e0210-commands.txt 表2/表3）对合族码。
// 未在六带的命令：0x01（仅 ESC 动态域带见调用方构造）、0x81/0x82/0x83
// （ReplayData 三族=泵录像捕获带 FUN_6f310b70/0x6f310c70，不经六带发送体）。

/// 发送带（表4 六带）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendBand {
    /// 打包带 0x6f24d990..0x6f24fa80（24 体，stride 0x170）。
    Pack,
    /// ESC 恢复带 0x6f27df60（1 体；子码=调用方传入域）。
    EscResume,
    /// 速度/恢复带 0x6f349xxx（5 体：GameSpeed/ReplayViewSpeed 增减+Unpause）。
    Speed,
    /// Cheat 带 0x6f35axxx（19 体：Cheat 0x20-0x32 全 19 族；wrapper 带 0x6f35a360..
    /// 0x6f35a6c0 经 E9 尾调传入 UI 对象）。
    Cheat,
    /// 杂项带 0x6f37cxxx（3 体：GameSpeed+Team×2）。
    Misc,
    /// Unit 大对象带 0x6f699xxx（15 体：Unit 族 0x10-0x1e 全 15 族）。
    Unit,
}

impl SendBand {
    pub const fn from_va(va: u32) -> SendBand {
        match va {
            0x6f24_d990..=0x6f24_fa80 => SendBand::Pack,
            0x6f27_df60 => SendBand::EscResume,
            0x6f34_9000..=0x6f34_9fff => SendBand::Speed,
            0x6f35_a000..=0x6f35_c0ff => SendBand::Cheat,
            0x6f37_c000..=0x6f37_dfff => SendBand::Misc,
            _ => SendBand::Unit,
        }
    }

    pub const fn count(self) -> usize {
        match self {
            SendBand::Pack => 24,
            SendBand::EscResume => 1,
            SendBand::Speed => 5,
            SendBand::Cheat => 19,
            SendBand::Misc => 3,
            SendBand::Unit => 15,
        }
    }
}

/// 归型强度（铁律证据面：码 imm32/vt 写/ctor 调用/pack shim 指向）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendTyping {
    /// 直证——近链调用方构造面，形态见 [`SendEvidence`]。
    Direct(SendEvidence),
    /// 形候选集收缩余项（序列化助手 shape+67 体全表余项；非直证，显式标注）。
    Collapsed(u8),
    /// 动态子码域（带体仅转发 this+0x14；子码=调用方构造传入）。
    DynamicDomain,
}

/// 直证形态（ctor_site 语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendEvidence {
    /// ctor_site=调用方栈对象码 imm32 VA：Game.dll 直读 4B == `0x000a0000|子码`（LE）。
    CodeImm,
    /// ctor_site=家族 ctor 入口：入口起 64B 窗含 `0x000a0000|子码`（LE）。
    HostCtor,
    /// ctor_site=E8 调用位点（该字节==0xE8）：目标=家族 ctor 入口（note 记录）。
    CtorCall,
}

/// 发送路径行（表4 67 体逐体归型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendPath {
    pub body_va: u32,
    pub band: SendBand,
    pub typing: SendTyping,
    /// 命令（名+码）；DynamicDomain 行=None。
    pub command: Option<(&'static str, u8)>,
    /// 构造证据位点（语义随 SendEvidence；Collapsed/Dynamic 行=None）。
    pub ctor_site: Option<u32>,
    /// 家族序列化助手 VA（pack/序列化对）；无载荷体=None（2 体）。
    pub pack_call: Option<u32>,
    pub note: &'static str,
}

/// 67 发送体逐体归型表（表4 权威清单全序）。
pub const SEND_PATHS: [SendPath; 67] = [
    p(0x6f24d990, SendBand::Pack, Direct(CodeImm), Some(("AllyPing", 0x68)), Some(0x6f2522ff), Some(0x6f313b50), "调用方栈构造码imm32（写0xa0068@0x6f2522ff）"),
    p(0x6f24db00, SendBand::Pack, Collapsed(0x75), Some(("ArrowKey", 0x75)), None, Some(0x6f313b80), "形候选{0x03,0x75}（助手0x6f313b80=byte写@+0x18）；0x03已由0x6f37cf50码imm直证；0x75全表无他体→余项"),
    p(0x6f24dc70, SendBand::Pack, Direct(CodeImm), Some(("DialogButtonClick", 0x69)), Some(0x6f252436), Some(0x6f313ba0), "调用方栈构造码imm32（写0xa0069@0x6f252436）"),
    p(0x6f24dde0, SendBand::Pack, Direct(CodeImm), Some(("DialogClick", 0x6a)), Some(0x6f252596), Some(0x6f313be0), "调用方栈构造码imm32（写0xa006a@0x6f252596）"),
    p(0x6f24df50, SendBand::Pack, Direct(CodeImm), Some(("PlayerChatMatch", 0x60)), Some(0x6f2526fb), Some(0x6f313c20), "调用方栈构造码imm32（写0xa0060@0x6f2526fb）"),
    p(0x6f24e0c0, SendBand::Pack, Direct(CodeImm), Some(("PlayerEndCinematic", 0x61)), Some(0x6f2527bf), Some(0x6f313c50), "调用方栈构造码imm32（写0xa0061@0x6f2527bf）"),
    p(0x6f24e230, SendBand::Pack, Direct(CodeImm), Some(("ResumeTriggerExec", 0x62)), Some(0x6f252836), Some(0x6f313c60), "调用方栈构造码imm32（写0xa0062@0x6f252836）"),
    p(0x6f24e3a0, SendBand::Pack, Direct(CodeImm), Some(("Save", 0x06)), Some(0x6f25292b), Some(0x6f313760), "调用方栈构造码imm32（写0xa0006@0x6f25292b）"),
    p(0x6f24e510, SendBand::Pack, Direct(CodeImm), Some(("SaveDone", 0x07)), Some(0x6f251945), Some(0x6f313770), "调用方栈构造码imm32（写0xa0007@0x6f251945）"),
    p(0x6f24e680, SendBand::Pack, Direct(CodeImm), Some(("ShowSkill", 0x66)), Some(0x6f2529cf), Some(0x6f313c90), "调用方栈构造码imm32（写0xa0066@0x6f2529cf）"),
    p(0x6f24e7f0, SendBand::Pack, Direct(CodeImm), Some(("ShowSubmenu", 0x67)), Some(0x6f252a3f), Some(0x6f313ca0), "调用方栈构造码imm32（写0xa0067@0x6f252a3f）"),
    p(0x6f24e960, SendBand::Pack, Direct(CodeImm), Some(("SyncClearBoolean", 0x72)), Some(0x6f252ac2), Some(0x6f313ce0), "调用方栈构造码imm32（写0xa0072@0x6f252ac2）+vt写CNetCommandSyncClearBoolean@0x6f252afe"),
    p(0x6f24ead0, SendBand::Pack, Direct(CodeImm), Some(("SyncClearInteger", 0x70)), Some(0x6f252bb2), Some(0x6f313cf0), "调用方栈构造码imm32（写0xa0070@0x6f252bb2）+vt写CNetCommandSyncClearInteger@0x6f252bee"),
    p(0x6f24ec40, SendBand::Pack, Direct(CodeImm), Some(("SyncClearReal", 0x71)), Some(0x6f252ca2), Some(0x6f313d00), "调用方栈构造码imm32（写0xa0071@0x6f252ca2）+vt写CNetCommandSyncClearReal@0x6f252cde"),
    p(0x6f24edb0, SendBand::Pack, Direct(CodeImm), Some(("SyncClearString", 0x74)), Some(0x6f252d92), None, "调用方栈构造码imm32（写0xa0074@0x6f252d92）+vt写CNetCommandSyncClearString@0x6f252dce"),
    p(0x6f24ef10, SendBand::Pack, Direct(CodeImm), Some(("SyncClearUnit", 0x73)), Some(0x6f252e82), Some(0x6f313d20), "调用方栈构造码imm32（写0xa0073@0x6f252e82）+vt写CNetCommandSyncClearUnit@0x6f252ebe"),
    p(0x6f24f080, SendBand::Pack, Direct(CtorCall), Some(("SyncStoreBoolean", 0x6d)), Some(0x6f252f6b), Some(0x6f313d30), "E8调CNetCommandSyncStoreBoolean ctor入口0x6f250110（ctor调紧邻发送调用）"),
    p(0x6f24f1f0, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreInteger", 0x6b)), Some(0x6f250180), Some(0x6f313d50), "宿主0x6f252ff0调SyncStoreInteger ctor 0x6f250180（码0xa006b直读@0x6f25018c）"),
    p(0x6f24f360, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreReal", 0x6c)), Some(0x6f2501f0), Some(0x6f313d70), "宿主0x6f2530b0调SyncStoreReal ctor 0x6f2501f0（码0xa006c直读@0x6f2501fc）"),
    p(0x6f24f4d0, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreString", 0x6f)), Some(0x6f250260), None, "宿主0x6f253170调SyncStoreString ctor 0x6f250260（码0xa006f直读@0x6f250295）；SyncStore族五类型同型Store+Clear对"),
    p(0x6f24f630, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreUnit", 0x6e)), Some(0x6f250330), Some(0x6f313dc0), "宿主0x6f253260调SyncStoreUnit ctor 0x6f250330（码0xa006e直读@0x6f250343）"),
    p(0x6f24f7a0, SendBand::Pack, Direct(CodeImm), Some(("TrackableHit", 0x64)), Some(0x6f2533b3), Some(0x6f313e00), "调用方栈构造码imm32（写0xa0064@0x6f2533b3）"),
    p(0x6f24f910, SendBand::Pack, Direct(CodeImm), Some(("TrackableTrack", 0x65)), Some(0x6f2534a3), Some(0x6f313e20), "调用方栈构造码imm32（写0xa0065@0x6f2534a3）"),
    p(0x6f24fa80, SendBand::Pack, Direct(CodeImm), Some(("TriggerSyncReady", 0x63)), Some(0x6f253593), Some(0x6f313e40), "调用方栈构造码imm32（写0xa0063@0x6f253593）"),
    p(0x6f27df60, SendBand::EscResume, DynamicDomain, None, None, Some(0x6f313750), "子码=调用方传入（0x6f38ba80栈构造0xa0001@0x6f38bb22+子码0x01@0x6f38bb34；8调用方含E-0192 MainPanel case0=0x6f3a53b0）"),
    p(0x6f3490f0, SendBand::Speed, Direct(CtorCall), Some(("GameSpeedDecrement", 0x05)), Some(0x6f3513a4), Some(0x6f313730), "E8调CNetCommandGameSpeedDecrement ctor入口0x6f300990（ctor调紧邻发送调用）"),
    p(0x6f349260, SendBand::Speed, Direct(CtorCall), Some(("GameSpeedIncrement", 0x04)), Some(0x6f35143e), Some(0x6f313740), "E8调CNetCommandGameSpeedIncrement ctor入口0x6f3009d0（ctor调紧邻发送调用）"),
    p(0x6f3493d0, SendBand::Speed, Direct(CtorCall), Some(("ReplayViewSpeedDecrement", 0x85)), Some(0x6f351354), Some(0x6f314d20), "E8调CNetCommandReplayViewSpeedDecrement ctor入口0x6f300b30（ctor调紧邻发送调用）"),
    p(0x6f349540, SendBand::Speed, Direct(CtorCall), Some(("ReplayViewSpeedIncrement", 0x84)), Some(0x6f3513f8), Some(0x6f314d30), "E8调CNetCommandReplayViewSpeedIncrement ctor入口0x6f300b70（ctor调紧邻发送调用）"),
    p(0x6f3496b0, SendBand::Speed, Direct(CodeImm), Some(("Unpause", 0x02)), Some(0x6f390850), Some(0x6f313780), "调用方栈构造码imm32（写0xa0002@0x6f390850）"),
    p(0x6f35a6f0, SendBand::Cheat, Direct(CodeImm), Some(("CheatCooldown", 0x20)), Some(0x6f35d76f), Some(0x6f314960), "调用方栈构造码imm32（写0xa0020@0x6f35d76f）"),
    p(0x6f35a860, SendBand::Cheat, Direct(CodeImm), Some(("CheatCritter", 0x21)), Some(0x6f35df43), Some(0x6f314970), "调用方栈构造码imm32（写0xa0021@0x6f35df43）"),
    p(0x6f35a9d0, SendBand::Cheat, Direct(CodeImm), Some(("CheatDefeat", 0x22)), Some(0x6f35d7df), Some(0x6f314990), "调用方栈构造码imm32（写0xa0022@0x6f35d7df）"),
    p(0x6f35ab40, SendBand::Cheat, Direct(CodeImm), Some(("CheatFastBuild", 0x23)), Some(0x6f35d84f), Some(0x6f3149a0), "调用方栈构造码imm32（写0xa0023@0x6f35d84f）"),
    p(0x6f35acb0, SendBand::Cheat, Direct(CodeImm), Some(("CheatFastDeath", 0x24)), Some(0x6f35d8bf), Some(0x6f3149b0), "调用方栈构造码imm32（写0xa0024@0x6f35d8bf）"),
    p(0x6f35ae20, SendBand::Cheat, Direct(CodeImm), Some(("CheatFood", 0x25)), Some(0x6f35d92f), Some(0x6f3149c0), "调用方栈构造码imm32（写0xa0025@0x6f35d92f）"),
    p(0x6f35af90, SendBand::Cheat, Direct(CodeImm), Some(("CheatGod", 0x26)), Some(0x6f35d99f), Some(0x6f3149d0), "调用方栈构造码imm32（写0xa0026@0x6f35d99f）"),
    p(0x6f35b100, SendBand::Cheat, Direct(CodeImm), Some(("CheatGold", 0x27)), Some(0x6f35dda3), Some(0x6f3149e0), "调用方栈构造码imm32（写0xa0027@0x6f35dda3）"),
    p(0x6f35b270, SendBand::Cheat, Direct(CodeImm), Some(("CheatLumber", 0x28)), Some(0x6f35de33), Some(0x6f314a00), "调用方栈构造码imm32（写0xa0028@0x6f35de33）"),
    p(0x6f35b3e0, SendBand::Cheat, Direct(CodeImm), Some(("CheatMana", 0x29)), Some(0x6f35da0f), Some(0x6f314a20), "调用方栈构造码imm32（写0xa0029@0x6f35da0f）"),
    p(0x6f35b550, SendBand::Cheat, Direct(CodeImm), Some(("CheatNoDefeat", 0x2a)), Some(0x6f35da7f), Some(0x6f314a30), "调用方栈构造码imm32（写0xa002a@0x6f35da7f）"),
    p(0x6f35b6c0, SendBand::Cheat, Direct(CodeImm), Some(("CheatNoVictory", 0x2b)), Some(0x6f35daef), Some(0x6f314a40), "调用方栈构造码imm32（写0xa002b@0x6f35daef）"),
    p(0x6f35b830, SendBand::Cheat, Direct(CodeImm), Some(("CheatResearch", 0x2c)), Some(0x6f35db5f), Some(0x6f314a70), "调用方栈构造码imm32（写0xa002c@0x6f35db5f）"),
    p(0x6f35b9a0, SendBand::Cheat, Direct(CodeImm), Some(("CheatResources", 0x2d)), Some(0x6f35dec3), Some(0x6f314a80), "调用方栈构造码imm32（写0xa002d@0x6f35dec3）"),
    p(0x6f35bb10, SendBand::Cheat, Collapsed(0x2e), Some(("CheatSetTOD", 0x2e)), None, Some(0x6f314aa0), "形候选{0x2e,0x6c}（助手0x6f314aa0=float写）；0x6c已由0x6f24f360归；0x2e=Cheat带0x20-0x32唯一余项"),
    p(0x6f35bc80, SendBand::Cheat, Direct(CodeImm), Some(("CheatShowMap", 0x2f)), Some(0x6f35dbcf), Some(0x6f314ab0), "调用方栈构造码imm32（写0xa002f@0x6f35dbcf）"),
    p(0x6f35bdf0, SendBand::Cheat, Direct(CodeImm), Some(("CheatTechTree", 0x30)), Some(0x6f35dc3f), Some(0x6f314ac0), "调用方栈构造码imm32（写0xa0030@0x6f35dc3f）"),
    p(0x6f35bf60, SendBand::Cheat, Direct(CodeImm), Some(("CheatUpgrade", 0x31)), Some(0x6f35dcaf), Some(0x6f314ad0), "调用方栈构造码imm32（写0xa0031@0x6f35dcaf）"),
    p(0x6f35c0d0, SendBand::Cheat, Direct(CodeImm), Some(("CheatVictory", 0x32)), Some(0x6f35dd1f), Some(0x6f314ae0), "调用方栈构造码imm32（写0xa0032@0x6f35dd1f）"),
    p(0x6f37cf50, SendBand::Misc, Direct(CodeImm), Some(("GameSpeed", 0x03)), Some(0x6f3ae296), Some(0x6f313710), "调用方栈构造码imm32（写0xa0003@0x6f3ae296）"),
    p(0x6f37d0c0, SendBand::Misc, Direct(CodeImm), Some(("TeamChangeAlliance", 0x50)), Some(0x6f38dda2), Some(0x6f314b60), "调用方栈构造码imm32（写0xa0050@0x6f38dda2）"),
    p(0x6f37d230, SendBand::Misc, Direct(CodeImm), Some(("TeamTradeResources", 0x51)), Some(0x6f38de29), Some(0x6f314b80), "调用方栈构造码imm32（写0xa0051@0x6f38de29；宿主0x6f38dbf0同体双码imm50/51按邻位分派）"),
    p(0x6f699950, SendBand::Unit, Direct(CodeImm), Some(("ReviveCancel", 0x1d)), Some(0x6f69f73f), Some(0x6f3142c0), "调用方栈构造码imm32（写0xa001d@0x6f69f73f）"),
    p(0x6f699ac0, SendBand::Unit, Direct(CodeImm), Some(("SelectableSelectionModify", 0x1c)), Some(0x6f69f97f), Some(0x6f3142e0), "调用方栈构造码imm32（写0xa001c@0x6f69f97f）"),
    p(0x6f699c30, SendBand::Unit, Direct(CodeImm), Some(("TrainCancel", 0x1e)), Some(0x6f69fc6f), Some(0x6f314310), "调用方栈构造码imm32（写0xa001e@0x6f69fc6f）"),
    p(0x6f699da0, SendBand::Unit, Collapsed(0x17), Some(("UnitDefineControlGroup", 0x17)), None, Some(0x6f314340), "ArrayPrep形={0x16,0x17}（助手0x6f314340=byte+count+数组对）；0x16已由0x6f69ad70码imm直证→余项"),
    p(0x6f699f10, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderBasic", 0x10)), Some(0x6f69ffcf), Some(0x6f3143a0), "调用方栈构造码imm32（写0xa0010@0x6f69ffcf）"),
    p(0x6f69a080, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImage2", 0x13)), Some(0x6f69fdcf), Some(0x6f3143e0), "调用方栈构造码imm32（写0xa0013@0x6f69fdcf）"),
    p(0x6f69a1f0, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImage", 0x12)), Some(0x6f69fedf), Some(0x6f314410), "调用方栈构造码imm32（写0xa0012@0x6f69fedf）"),
    p(0x6f69a360, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImageFogged2", 0x15)), Some(0x6f6a02df), Some(0x6f314440), "调用方栈构造码imm32（写0xa0015@0x6f6a02df）"),
    p(0x6f69a4d0, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImageFogged", 0x14)), Some(0x6f6a01af), Some(0x6f314470), "调用方栈构造码imm32（写0xa0014@0x6f6a01af）"),
    p(0x6f69a640, SendBand::Unit, Collapsed(0x11), Some(("UnitOrderTargetPoint", 0x11)), None, Some(0x6f3144c0), "0x6f699带=Unit族0x10-0x1e恰15族15体，14族码imm直证；助手0x6f3144c0=Basic域+2float写→Unit族余项"),
    p(0x6f69a7b0, SendBand::Unit, Direct(CodeImm), Some(("UnitRefreshSubGroup", 0x1a)), Some(0x6f69fbff), Some(0x6f3144f0), "调用方栈构造码imm32（写0xa001a@0x6f69fbff）"),
    p(0x6f69a920, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectControlGroup", 0x18)), Some(0x6f69f8ff), Some(0x6f314500), "调用方栈构造码imm32（写0xa0018@0x6f69f8ff）"),
    p(0x6f69aa90, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectSubGroup", 0x19)), Some(0x6f69fb6f), Some(0x6f314530), "调用方栈构造码imm32（写0xa0019@0x6f69fb6f）"),
    p(0x6f69ac00, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectionEvent", 0x1b)), Some(0x6f69faef), Some(0x6f314560), "调用方栈构造码imm32（写0xa001b@0x6f69faef）"),
    p(0x6f69ad70, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectionModify", 0x16)), Some(0x6f69fa02), Some(0x6f314590), "调用方栈构造码imm32（写0xa0016@0x6f69fa02）"),
];

/// 表行构造简写（表内专用）。
#[allow(clippy::too_many_arguments)]
const fn p(
    body_va: u32,
    band: SendBand,
    typing: SendTyping,
    command: Option<(&'static str, u8)>,
    ctor_site: Option<u32>,
    pack_call: Option<u32>,
    note: &'static str,
) -> SendPath {
    SendPath {
        body_va,
        band,
        typing,
        command,
        ctor_site,
        pack_call,
        note,
    }
}

use SendEvidence::{CodeImm, CtorCall, HostCtor};
use SendTyping::{Collapsed, Direct, DynamicDomain};

/// 按命令子码查发送路径（0x81/0x82/0x83 无六带发送体→空；0x01=ESC 动态域行）。
pub fn send_path_by_command(sub: u8) -> impl Iterator<Item = &'static SendPath> {
    SEND_PATHS
        .iter()
        .filter(move |path| matches!(path.command, Some((_, s)) if s == sub))
}

/// 按发送体 VA 查路径行。
pub fn send_body_path(body_va: u32) -> Option<&'static SendPath> {
    SEND_PATHS.iter().find(|path| path.body_va == body_va)
}
