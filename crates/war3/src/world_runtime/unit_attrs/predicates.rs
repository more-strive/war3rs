//! E-0318 Q5（41 名）：谓词、归属、同盟、型别掩码、增益、睡眠警觉与组（U7）。

use super::{unit_attrs_va, unit_field_bits, unit_flags_5c, UnitAttrState, UnitBoundaryEvent};

/// `UnitAddType`/`UnitRemoveType` 分派字节门（索引 = `type_id - 9`，长度 12）：
/// 槽 0 = 掩码径，槽 1 = 拒绝径（types 11/12/13 恒拒；E-0318 ⑤ / T09）。
pub const TYPE_MASK_DISPATCH_BYTES: [u8; 12] = [0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];

/// `0x6f966448` 9 型掩码表（`type_id -> CUnit +0x248 bitmask`，E-0318 ⑤ / E-0269 / T09）。
pub const TYPE_MASK_TABLE_6F966448: [(i32, u32); 9] = [
    (9, 0x0001),
    (10, 0x0004),
    (14, 0x0002),
    (15, 0x0008),
    (16, 0x0010),
    (17, 0x0020),
    (18, 0x0040),
    (19, 0x0080),
    (20, 0x0800),
];

/// E-0340EV2 ①：CUnit `+0x248` ＝ **单位分类位和**——12 词位表 `0x6fb69e98`
/// （{词,位} 8B×12，位序 0x1..0x800；词串体 e0340w read_bytes 逐址钉，表基
/// Ghidra 直名 `PTR_s_giant_6fb69e98`）。装载链＝记录侧 FUN_6f666c10（12 项
/// 循环位 OR，`'_','-'` 跳过门）→ record+0x1c8（record[0x72]）；morph/初始化器
/// 经 FUN_6f65aea0 struct+0x5c 拷贝至 CUnit+0x248（站 0x6f653517）。join＝
/// E-0309 `[unit+0x248]&0x200`＝ward 店拒／E-0257 fact E bit3·5·7＝
/// mechanical·sapper·ancient；上方 `TYPE_MASK_TABLE_6F966448` 为其可变型别
/// 子集（E-0318 ⑤）。本表＝登记面常量（装载/写方宿主未接线＝沿留）。
/// 分隔串两串分立（E-0340EV3 增补三④勘误注记一）：本遍（12 词位）与
/// targType/blighted 遍＝`0x6fa4ad60` `" ,-\t"`（4 字节）；五槽/abilList
/// 遍＝`0x6f9b7c08` `" ,-_\t"`（5 字节含下划线——`'_'` 占位跳过门对应）。
pub const CLASS_WORD_BIT_TABLE_6FB69E98: [(&str, u32); 12] = [
    ("giant", 0x0001),
    ("undead", 0x0002),
    ("summoned", 0x0004),
    ("mechanical", 0x0008),
    ("peon", 0x0010),
    ("sapper", 0x0020),
    ("townhall", 0x0040),
    ("ancient", 0x0080),
    ("neutral", 0x0100),
    ("ward", 0x0200),
    ("standon", 0x0400),
    ("tauren", 0x0800),
];

/// E-0340EV2 ①：CUnit `+0x24c` ＝ **targType&0x1e**（目标类型位）——记录侧
/// `FUN_6f68bc10` targType `& 0x1e`（非法位告警 `"Invalid targType flag(s)
/// 0x%08X on unit '%s'."`）→ record+0x1b4（record[0x6d]）；morph 经
/// struct+0x78→`FUN_6f67c110` 条件 setter（在档）写 CUnit+0x24c。+0x24c
/// 实例面未承载＝登记不取证（W1'：记录五 token 槽不并入 CUnit 建模）。
pub const TARGTYPE_LOAD_MASK_0X1E: u32 = 0x1e;

/// E-0340EV 增补七消费（WSIM-W15/R269；登记面对齐）：**CUnit 主表 0x6fa4a704
/// 新钉**＝+0x114=FUN_6f6693e0（E-0257 fact E「CUnit vt+0x114 读 [+0x24c]」
/// 维持＋表基坐实）/+0x120=FUN_6f67dc40 新钉。五槽 502 站 vtable 进入层全批
/// （增补三②选批收账）＝221 宿主 xrefs 分型 {纯 vtable 进入 34／纯直调 181／
/// 空引用 6}；28 基 COL/TD 全链（基−4→COL 指针→COL 体 sig0→TD+8 名；27 主表
/// offset=0＋CPeonBar 0x6f992cd4 次表 offset=0x124）。宿主批注要点：五输入框
/// 类共享族（CEditBox/CGlueEditBoxWar3/CSlashChatBox/CBattleNetChatEditBox/
/// CChatEditBox 五表同宿主同槽）＝+0x248..258 读属输入框族对象域；
/// CBuffItemIllusion 0x6fa44004 +0x364=FUN_6f61fbe0；CAbilityNightElfBuild
/// +0x340/0x348=FUN_6f526a70/6f526530（增补六③ morph 复位臂对类承载收窄）；
/// CAbilityAttack +0x38/0x3c/0x300=FUN_6f47e630/6f47c130/6f478ce0；
/// CAbilityBunker+CEffectRainOfFire 共享 +0x38=FUN_6f4cd3a0；CCompAI +0x60=
/// FUN_6f6bd110；CCameraWar3/CGameUI/CWorldFrameWar3/CChatEditBox/CPeonBar/
/// CMainMenu 等 UI/屏类各槽在档；6 空引用死码候选 {0x6f1e7810,0x6f0ae110,
/// 0x6f6c3440,0x6f6c4d60,0x6f0b02e0,0x6f355730}＝xrefs+imm32 双扫全零。
/// 181 直调宿主类/域注记＝沿留。详单源＝`docs/evidence/e0340.md` 增补七②。
///
/// E-0340EV 增补八消费（WSIM-W16/R271；登记面对齐）：主表 **118 槽/472B
/// extent** [0x6fa4a704,0x6fa4a8dc) 由邻表 COL ptr 0x6fac2f2c（=
/// InstanceGenerator\<CDetectedData\>）机械钉死；CHD numBases=8 继承梯全名
/// {CUnit←CSelectable←CWidget←CWar3Image←CAgentWar3←CAgent←CObserver←
/// TRefCnt}；118 槽全 resolve 零未决（ev17-e1 raw）；**+0x364 槽不存在负证**
/// （0x6fa4aa68 实落字符串区 "adius"+3NUL）；**CBuffItemIllusion 非 CUnit
/// 派生勘正**（增补八⑦）＝BII 12 基梯兄弟类，+0x364=FUN_6f61fbe0 为 BII
/// 独有槽（非双表共享位；BII 100 独有尾槽 [+0x1dc,+0x364]）；双表共享头
/// 同实现恰 14 原语槽（偏移集 {0,8,0x10,0x14,0x18,0x2c,0x30,0x50,0x54,0x60,
/// 0x68,0x6c,0x70,0x74}＝0x6f02-05 原语带共享族）；181 直调宿主**域归属
/// 15 族归类落账**（band+callers 层；全表见 [`super`] 增补八消费节⑧）。
/// 详单源＝`docs/evidence/e0340.md` 增补七②＋增补八。
///
/// E-0340EV 增补九消费（WSIM-W17/R273；登记面对齐）：**118 槽 resolve 名面
/// 转录落档**（ev17-e1 122 resolve calls＝118 唯一地址零 notfound〔4 重复
/// 查询〕×ev17-c vtable 槽表逐槽 join＝118/118 全 resolve 名面单源＝
/// e0340.md 增补九⑤＋摘要 §S6）；钉值维持 +0x114=FUN_6f6693e0/
/// +0x120=FUN_6f67dc40；首槽 +0x0=FUN_6f0218c0 与 CDetectedData 本体表
/// （30 槽）/BII 共享头同实现＝0x6f02-05 原语带共享族三表复证（S6d 机械
/// 交集 ≥14 槽）；邻接面 IG 3＋本体 30／IG 3＋本体 32 全槽普查见
/// [`super`] 增补九消费节⑫。逐槽业务名批注仍归消费窗按需（resolve 名面
/// 已落档）。详单源＝`docs/evidence/e0340.md` 增补九③⑤。
///
/// E-0340EV 增补十消费（WSIM-W18/R275；登记面对齐）：同区五表本体表槽
/// 普查展开（IG<SharedVisionData> 3＋CSharedVisionData 30〔槽数勘正
/// 41→30＝类名串池误计双通道钉〕＋IG<CUnitRefList> 3＋
/// TSHashTable<UnitDataNode> 4＋TAllocatorHashTable<UnitDataNode,256> 4
/// ＝45 槽全 text/43 唯一 resolve 零未决零 thunk；表间边界可为类名串池
/// 非 COL 站＝extent 逐 dword 判读精化）见 [`super`] 增补十消费节⑮；
/// 逐槽业务名批注仍归消费窗按需。详单源＝`docs/evidence/e0340.md`
/// 增补十③。
pub const CUNIT_VTABLE_BASE_6FA4A704: u32 = 0x6fa4_a704;

/// 按 `0x6f966448` 与字节门查询 `type_id` 对应的 `[+0x248]` 掩码（非法/越界/11/12/13 返回 `None`）。
pub fn resolve_mutable_unit_type_mask(type_id: i32) -> Option<u32> {
    if !(9..=20).contains(&type_id) {
        return None;
    }
    let idx = (type_id - 9) as usize;
    if TYPE_MASK_DISPATCH_BYTES[idx] != 0 {
        return None;
    }
    TYPE_MASK_TABLE_6F966448
        .iter()
        .find(|&&(t, _)| t == type_id)
        .map(|&(_, m)| m)
}

/// `UnitAddType`（`0x6f1fa8f0`，U7 / T09）：写 `[+0x248] |= mask`。
pub fn unit_add_type(class_bits_248: &mut u32, type_id: i32) -> bool {
    let Some(mask) = resolve_mutable_unit_type_mask(type_id) else {
        return false;
    };
    *class_bits_248 |= mask;
    true
}

/// `UnitRemoveType`（`0x6f1fb210`，U7 / T09）：写 `[+0x248] &= !mask`。
pub fn unit_remove_type(class_bits_248: &mut u32, type_id: i32) -> bool {
    let Some(mask) = resolve_mutable_unit_type_mask(type_id) else {
        return false;
    };
    *class_bits_248 &= !mask;
    true
}

/// `IsUnitHidden`（`0x6f1e86c0`，U7）：`[+0x20] & 1`。
pub fn is_unit_hidden(state: &UnitAttrState, unit: i32) -> bool {
    state
        .records
        .get(&unit)
        .is_some_and(|r| (r.flags_20 & unit_field_bits::FLAGS_20_HIDDEN) != 0)
}

/// `IsUnitLoaded`（`0x6f1e8ae0`，U7）：`([+0x5c] >> 4) & 1`。
pub const fn is_unit_loaded(flags_5c: u32) -> bool {
    (flags_5c & unit_flags_5c::LOADED) != 0
}

/// `IsUnitIllusion`（`0x6f1e88c0`，U7）：`([+0x5c] >> 30) & 1`。
pub const fn is_unit_illusion(flags_5c: u32) -> bool {
    (flags_5c & unit_flags_5c::ILLUSION) != 0
}

/// `IsUnitOwnedByPlayer`（`0x6f1e8b80`，K-4）：比较属主 id (`vt+0xec`) 与玩家槽。
pub const fn is_unit_owned_by_player(owner_slot: i32, player_slot: i32) -> bool {
    owner_slot == player_slot
}

/// E-0250EV 增补二十四①消费（WSIM-W25/R309；登记面对齐）：**玩家关系位掩码
/// 槽位选谓词全族体级闭＝FUN_6f1ccf30(gs,owner)**（49B cdecl ret 8 分支less
/// `{NEG;SBB;NEG}` 归一）＝`FUN_6f039860(FUN_6f23de10(FUN_6f1c3330(gs))+0x98)
/// >> (owner & 31)) & 1`＝四基元链 {FUN_6f1c3330 槽→CPlayerWar3*（e0257:761
/// 在库裁定）/FUN_6f23de10＝[player+0x38] 惰建对象 getter（27B；零则
/// FUN_6f23f770 惰建）/FUN_6f039860 15B 句柄对解引读原语→`[obj+0x78]`/位选
/// `1<<CL` AND}＝下方 `is_unit_ally` 掩码读法 `(1<<(owner_slot&31))&mask` 的
/// 引擎核侧 join＝**掩码宿主＝player+0x38 惰建对象（lazyobj）两槽
/// {+0x78,+0x98} 位选谓词对** {FUN_6f1ccf30/FUN_6f1bf7e0＝+0x98 槽形状孪生
/// （call rel32 各址独立＝形状级非字节级同体）；FUN_6f1ccfd0＝+0x78 槽变体
/// 46B}；包装体 FUN_6f1ccf70(this,obj)＝24B `CALL [EAX+0xec]`（vt+0xec owner
/// getter 供参）→FUN_6f1ccf30＝vt+0xec→6f1ccf30 供参形闭。掩码宿主对象身份
/// （alliance/visible 归类）＝按需沿留。单源＝`docs/evidence/e0250.md`
/// 增补二十四①。
/// E-0250EV 增补二十五①②消费（WSIM-W26/R313；登记面对齐）：上段「掩码宿主对象
/// 身份（alliance/visible 归类）＝按需沿留」收口＝**掩码宿主＝AGILE 联盟域根第
/// 五互证**（e0245 在档定谳与本窗字节级逐站对合）＝**FUN_6f23de10 27B 全形**
/// （`CMP [ECX+0x38],0`→零则 `PUSH 0×3; CALL FUN_6f23f770` 惰建；尾零弹栈
/// `RET`＝thiscall 连续消费形 e0245 join）＋**FUN_6f23f770 176B/13 块全形**
/// （`RET 0xc` 三栈参＋cookie `[0x6fb6a774]^EBP` 尾校验＋priority＝−1−(arg3==2)
/// SETZ 形（6f23de10 传 0×3 恒 −1）＋FUN_6f1012b0(1) 查找→[+0x54]→vt+0x1c→
/// FUN_6f02fbf0 校验门→RC 换持）＝e0259 R-F2「类归属未定」归位半闭（R-F2 后半
/// DAT_6fbe47bc[i] 许可对象 +0x78 同域与否＝迷雾域窗按需维持）。**双槽
/// alliancetype 归类闭**＝slot 式 `type=(off−0x38)/0x10`（e0245
/// GetPlayerAlliance asm）× common.j ConvertAllianceType 10 常量表＝**+0x78 槽
/// （FUN_6f1ccfd0）＝type4 ALLIANCE_SHARED_SPELLS 掩码／+0x98 槽
/// （FUN_6f1ccf30/FUN_6f1bf7e0）＝type6 ALLIANCE_SHARED_CONTROL 掩码／+0x38 槽
/// ＝type0 ALLIANCE_PASSIVE**（native IsUnitAlly e0318）＝下方 `is_unit_ally`
/// 产品谓词（→FUN_6f1ccf30→SHARED_CONTROL）与 native 门（PASSIVE）分属两槽＝
/// 双读法并立登记（conjunction 候选精化归其域窗）；type{5,9}＝
/// SHARED_VISION/SHARED_VISION_FORCED＝e0245 SetPlayerAlliance 聚合重建对合；
/// +0x88 槽＝type5 SHARED_VISION（slot 式推算未读站＝按需沿留）。单源＝
/// `docs/evidence/e0250.md` 增补二十五①②。
/// E-0250EV 增补二十六④⑤消费（WSIM-W27/R316；登记面对齐）：上段「+0x88 槽＝
/// type5 SHARED_VISION（slot 式推算未读站＝按需沿留）」现态收口＝**+0x88 槽读站
/// 全闭＋R-F2 后半同域成立**。**主读站＝FUN_6f233e90 头环**（每帧许可表
/// [0x6f233e90,0x6f2343a2) 1299B/105 块）＝`CALL FUN_6f23de10`（联盟域根惰建）→
/// `LEA ECX,[EAX+0x88]; CALL FUN_6f039860`→`MOV word ptr [EDI*2+0x6fbe47bc],AX`
/// ＝slot (0x88−0x38)/0x10=5 SHARED_VISION 位掩码槽读（capstone 17 指令对拍
/// [0x6f233ea4,0x6f233ee3)；`CALL FUN_6f1c3330` 玩家 i 取用，16 槽环）＋第二读
/// `CALL FUN_6f215590`→`OR word ptr [EDI*2+0x6fbe47bc],AX`＝type9 掩码并入＝
/// **每帧许可表＝type5 ∪ type9 双槽聚合**。**type9 读 wrapper＝FUN_6f215590
/// 11B＝`ADD ECX,0xC8; JMP FUN_6f039860`**＝slot (0xC8−0x38)/0x10=9
/// ALLIANCE_SHARED_VISION_FORCED＝**e0259 事实③勘正成立**（「FUN_6f215590 与
/// FUN_6f039860 体完全相同＝同值」实为 type9 槽 wrapper 非同值＝+0x78 与 +0xC8
/// 两槽值可异；e0259 原文不回改＝叙事级勘正）。**专用谓词＝FUN_6f248af0 36B＝
/// 上段 FUN_6f1ccf30 同形族 +0x88 兄弟补齐**＝`ADD ECX,0x88; CALL FUN_6f039860`
/// ＋`SHL EDX,CL; AND EAX,EDX; NEG; SBB; NEG; RET 4`＝**ECX=域根入参形**位选
/// （谓词族 {+0x78/+0x98} 的 +0x88 兄弟；{NEG;SBB;NEG} 归一位选同形）；E8/E9
/// census＝0（零直调＝引用通道按需沿留，不作 xrefs 负结论）。**slot 式 +0x88
/// 读法全 .text census 12 站**（lea/add 0x88 后 16B 内 CALL FUN_6f039860 甄别＝
/// 五编码形 {8d88,8d89,81c1,8d8e,8d8f}）＝容器归属 resolve 全闭
/// {FUN_6f233e90 头环/FUN_6f234420 504B＋FUN_6f234620 233B（type5+type9 成对）/
/// FUN_6f24d7b0 225B（聚合重建目标玩家支）/FUN_6f24d8a0 135B（源玩家支，成对）/
/// FUN_6f248af0 专用谓词/FUN_6f3aa8e0 2203B/FUN_6f3b2950 615B/FUN_6f38dbf0
/// 685B/FUN_6f64c5a0 70B/FUN_6f64e750 134B（成对）/FUN_6f6527b0 137B/
/// FUN_6f65aa20 184B}；type9 wrapper callers census 恰 5 站 {0x6f233ed1∈6f233e90/
/// 0x6f234502∈6f234420/0x6f2346b6∈6f234620/0x6f24d8cf∈6f24d8a0/0x6f64e7b9∈
/// 6f64e750}＝成对消费面容器（增补二十六④单源）。**写侧互证**＝FUN_6f24d7b0
/// callers 恰 5 站＋FUN_6f24d8a0 callers 恰 8 E8＋1 jmp {0x6f1f609a＋jmp
/// 0x6f1f610b 均∈SetPlayerAlliance 0x6f1f6030}＝e0245「SetPlayerAlliance
/// type∈{5,9} 追加 FUN_6f24d8a0（源）+FUN_6f24d7b0（目标）聚合重建」byte 级
/// 兑现。**⑤R-F2 后半＝同域成立**＝DAT_6fbe47bc[i]（u16[16] 每帧许可表）的
/// 「许可对象」即**联盟域根本体**：头环两读全经 `FUN_6f1c3330(i)→FUN_6f23de10
/// （[player+0x38]）` 后槽偏移 {+0x88 type5, +0xC8 type9} 解引 `[槽对象+0x78]`
/// u16＝**e0245 联盟域根槽式布局第五/第九槽读**＝与上段谓词族 {+0x78=type4/
/// +0x98=type6} 同域同构同值域＝e0259 R-F2「键语义与许可对象同一性未证」销项
/// （迷雾许可＝SHARED_VISION/SHARED_VISION_FORCED 两槽聚合）。单源＝
/// `docs/evidence/e0250.md` 增补二十六④⑤。
/// E-0250EV 增补二十七④a/b/c 消费（WSIM-W28/R323〔班中 CAM-WATERDEPTH-W 5e8148a3
/// 先占 R322＝让号实取 R323〕；登记面对齐）：上段「FUN_6f248af0
/// 引用通道按需沿留」与 census 容器深形全闭＋重大再分类（EV30 原始注记段不回改，以
/// 本段为准）。**计数订正**＝R315/R316 提要句「单读容器七件」实为 6 件（13 容器＝1
/// 头环 `6f233e90`＋2 写侧聚合 `6f24d7b0`/`d8a0`＋1 专用谓词 `6f248af0`＋3
/// `FUN_6f215590` 成对容器＋6 件其余容器）。**新钉 `FUN_6f218eb0`（36B
/// `[0x6f218eb0,0x6f218ed4)`）＝`FUN_6f248af0`（+0x88 type5）的 `+0xC8`（type9
/// `ALLIANCE_SHARED_VISION_FORCED`）亲兄弟位选谓词**（`ADD ECX,0xC8; CALL
/// FUN_6f039860; MOV ECX,[EBP+8]; MOV EDX,1; SHL EDX,CL; AND EAX,EDX; NEG; SBB;
/// NEG; RET 4`），将 6 件中 3 件（`FUN_6f64c5a0`/`FUN_6f6527b0`/`FUN_6f65aa20`）再
/// 分类为 **type5∪type9 成对消费**（读 `+0x88` 后紧跟 `CALL FUN_6f218eb0` 回退），
/// **真·单读 type5 仅 3 件 UI 容器**。**九容器全形**：组 1（`FUN_6f215590` 成对 3
/// 件）＝`FUN_6f234420` 504B 对象雾修饰分发体（`param_2==0xFFFF` 遍历 `obj+0x24` 16
/// 槽 OR `type5|type9`→按 `obj+0x20&0x38` 施加 `6f1f5180`/`6f1f4dd0`）／`FUN_6f234620`
/// 233B 单位视野施加体（存活门→owner `vt+0xEC` `type5|type9|6f668f40`→
/// `6f64e7e0+6f64e750+6f234710`）／`FUN_6f64e750` 134B 单位共享视野缓存刷新体（写
/// `[+0x148]/[+0x14C]` 后 0..11 槽 OR `type5|type9` 进 `[+0x14C]`）；组 2
/// （`FUN_6f218eb0` 成对 3 件）＝`FUN_6f64c5a0` 70B 单位对 `param_1` 单向共享视野判定
/// （owner `+0x88` 或 `6f218eb0`）／`FUN_6f6527b0` 137B 玩家对本机可见性判定（`+0x88`
/// →`6f218eb0(local_slot)`→本机 `[+0xF0]`→`[map+0x24]&1`）／`FUN_6f65aa20` 184B 单位
/// 可见性联动更新（本机 `+0x88` 或 `6f218eb0` 得 `bVar1`→`6f65a9c0` 触发
/// `6f6338e0+6f67fb00`/`vt+0xB4`）；组 3（真单读 UI 3 件）＝`FUN_6f3aa8e0` 2203B
/// `CInfoPanelUnitDetail::vt[27]` 单位详情面板刷新（owner `+0x88` 含本机槽或
/// `owner<=11` 回退本机 `[+0xF0]`）／`FUN_6f3b2950` 615B Allies Dialog 单行控件刷新
/// （`+0x18C←+0x38 ALLY`、`+0x190←+0x88 VISION`、`+0x194←+0x98 CONTROL`）／
/// `FUN_6f38dbf0` 685B Allies Dialog 提交差分发送体（12 行 4 复选框比对
/// `{域根+0x38/+0x88/+0x98,玩家+0xC0}`→`6f37d0c0(0xa0050)`；资源赠予→
/// `6f37d230(0xa0051)`）。**④b `FUN_6f248af0` 三通道零引用负结论闭环**＝REA
/// `xrefs=[] ∧ callers=[]`＋零桥 PE 全节 4B LE dword `0x6f248af0`＝0＋`.text` E8/E9＝
/// 0→定谳为未剥离死成员谓词。**④c `FUN_6f24d7b0`/`d8a0` 新 caller 11 站全归 8 容器**
/// ＝`FUN_6f23dd90` 56B（`0x6f23ddac` d8a0+`0x6f23ddbd` d7b0）／`FUN_6f24c020` 56B
/// （`0x6f24c03c` d8a0+`0x6f24c04d` d7b0）／`FUN_6f24cf30` 59B（`0x6f24cf61` d7b0，
/// `e0255:166` 胜负布尔写体）／`FUN_6f251000` 459B（`0x6f2510e2` d7b0+`0x6f25116d`
/// d8a0）／`FUN_6f280340` 823B（`0x6f280445` d8a0）／`FUN_6f282510` 1086B（`0x6f2826bd`
/// d8a0，`e0255`/`e0266` 胜负评估体）／`FUN_6f1c1020` 21B（`0x6f1c102c` d8a0）／
/// `FUN_6f1ca1e0` 1265B（`0x6f1ca640` d8a0）。单源＝`docs/evidence/e0250.md` 增补
/// 二十七④a/b/c。
/// E-0250EV 增补二十八①②消费（WSIM-W29/R325〔开工 fetch 后 HEAD 35ab13bf＝
/// WSIM-EV32 R324 落库提交；台账末节实读 R324＝任务书预判顺延零撞号〕；登记面对齐）：
/// 上段④c「新 caller 11 站全归 8 容器」六件未在档容器深体全闭＋`FUN_6f218eb0` 全量
/// caller 闭环＋两笔勘正（EV31' 原始注记段不回改，以本段为准）。
/// **①六容器深体全闭**（连同 `e0255`/`e0266` 已在档 `FUN_6f24cf30`/`FUN_6f282510`
/// ＝8 容器 11 站封口）：1. `FUN_6f23dd90` 56B `[0x6f23dd90,0x6f23ddc8)`＝**开启共享
/// 视野 (type5) 耦合同步体**＝`FUN_6f209b80([this+0x38],5,slot)` 置
/// `ALLIANCE_SHARED_VISION` 位→`FUN_6f24d8a0(this)` 刷自身共享视野退出态 `[+0x20]&2`
/// →`FUN_6f24d7b0(player(slot))` 刷目标玩家视野聚合 `[+0x2e0]`；caller 双通道 1:1
/// 全闭（3 E8, 0 E9, 0 DW）＝`0x6f1ca525`∈`FUN_6f1ca1e0`（开局自联盟初始化）＋
/// `0x6f280e36`/`0x6f280e43`∈`FUN_6f280690`（同队互开共享视野）。2. `FUN_6f24c020`
/// 56B `[0x6f24c020,0x6f24c058)`＝**关闭共享视野 (type5) 对偶耦合同步体——三通道
/// 闭合零引用死成员方法**（与上件逐指令对称，仅首调换 `FUN_6f226de0([this+0x38],5,
/// slot)` 清 type5 位，随后同样 `d8a0(this)`→`d7b0(player(slot))`；REA callers/xrefs
/// 空＋`.text` E8/E9=0＋PE 全节 LE dword=0＝未剥离死成员方法，与 `FUN_6f248af0`
/// 同类）。3. `FUN_6f1c1020` 21B `[0x6f1c1020,0x6f1c1035)`＝**`[player+0x268]`
/// 局态/结果槽写器——三通道闭合零引用内联残留死壳**（`MOV [ECX+0x268],param_1;
/// CALL FUN_6f24d8a0; RET 4`；等价体已内联至 `FUN_6f280340`（`[+0x268]=5`）与
/// `FUN_6f1ca1e0`（`[+0x268]=4`））。4. `FUN_6f251000` 459B 21 块（完整 asm＋伪码在库
/// `ev26-a-bigband2 [42..44]` 引闭）＝**动作码 `0x50`（`SetAlliance`/Allies Dialog
/// 联盟变更网包）处理器〔勘正精化 EV26 `e0340.md:640` 暂标「观察者换席/共享位重置
/// 臂」＝原记录不回改〕**＝PE dword 恰 2 站（与 REA xrefs 1:1）＝`0x6f253652`∈
/// `FUN_6f253650`（382B，`PUSH 0; MOV EDX,0x6f251000; MOV CL,0x50; CALL
/// FUN_6f30f9e0` 注册动作 `0x50`，紧邻 `0x51→0x6f251f20` 与 `FUN_6f38dbf0` 发送
/// `0x000a0050`/`0x000a0051` 精确闭环）＋`0x6f2537d4`∈`FUN_6f2537d0`（436B，
/// `CALL FUN_6f30ed60` 反注册）＝体语义 `[+0x15]` 发送者槽、`[+0x18]` 目标槽、
/// `[+0x1c]` 联盟位图 bits 0..9＋bit10 `0x400` 写 `FUN_6f039900`；锁队位
/// `[+0x38]&0x400` 时仅许同队改 type6；跳过 type9；循环后调 `FUN_6f24d7b0` 刷聚合
/// 视野＋`FUN_6f24d8a0` 刷共享退出态，置 `[fog+0x24]|=2` 并调 `FUN_6f233e90` 重建
/// 每帧许可表。5. `FUN_6f280340` 823B 28 块非连续 4 段 `[0x6f280340..0x6f280682]`
/// （伪码在库 `e109c [0]` 引闭；唯一 caller `0x6f284a74`∈`FUN_6f2848d0` 双通道 1:1）
/// ＝**开局玩家态与旧版兼容初始化体**＝`FUN_6f2f20e0() < 0x11dc (4572)` 时遍历 0..11
/// 槽，零桥 asm 确认 `0x6f28042a: LEA ECX,[EDI+0xf0]; CALL FUN_6f039860`（读
/// `[player+0xF0]`＝`PLAYER_STATE_OBSERVER`；非零写 `[player+0x268]=5` 并调
/// `FUN_6f24d8a0` @`0x6f280445`）。6. `FUN_6f1ca1e0` 1265B 63 块非连续 2 段
/// `[0x6f1ca1e0..0x6f1ca264]`＋`[0x6f1ca270..0x6f1ca6db]`（callers
/// `{6f1c60a0,6f281330,6f282fc0,6f2c3160}`）＝**`CGameWar3` 对局状态重置初始化体**
/// ＝重建 `[+0x30]`/`[+0x34]` 与 `[+0x54]` 玩家表 `[+0x58[i]]`；玩家循环初始化自联盟
/// （type 0..4,6,7 调 `FUN_6f209b80`，**type 5 调 `FUN_6f23dd90(i)` @`0x6f1ca525`**，
/// 并与槽 15 互盟）；尾环针对 4 个中立玩家槽 `[in_ECX+0x88..0x94]`（`players[12..15]`，
/// `0x58+12*4=0x88`）先写 `[+0xb0]=1`，再逐个写 `[player+0x268]=4`→调
/// `FUN_6f24d8a0` @`0x6f1ca640`→写 `[player+0x270]=1`。
/// **②`FUN_6f218eb0` 全量 caller 双通道 1:1 严密封闭＋勘正 `e0245.md:37/101`＋
/// `FUN_6f24d8a0` 语义精化**＝REA `procedure_callers`＝`xrefs`＝`.text` E8 census
/// （0 E9，0 DW）＝恰 4 站 4 容器 {`0x6f24d827∈FUN_6f24d7b0, 0x6f64c5ce∈FUN_6f64c5a0,
/// 0x6f652803∈FUN_6f6527b0, 0x6f65aa7b∈FUN_6f65aa20`}（除 `FUN_6f24d7b0` 聚合循环外
/// 其余 3 站即上段④a 再分类的全部 3 件成对消费容器，全镜像无第 5 处引用）＝**勘正
/// `e0245.md:37`/`101`「观察者判定依赖」读法（域界外只登记＝`e0245.md` 归其域窗，
/// 本窗零触碰；原始记录不回改）**：真观察者前置门位于 `FUN_6f24d7b0` 入口
/// `0x6f24d7c1`（`LEA ECX,[EBX+0xF0]; CALL FUN_6f039860` 读 `[player+0xF0]`＝
/// `PLAYER_STATE_OBSERVER`，非零直写 `[+0x2e0]=0xfff`）；循环内 `0x6f24d827` 调用的
/// `FUN_6f218eb0(slot)` 实为联盟域根 `+0xC8`（type9 `ALLIANCE_SHARED_VISION_FORCED`）
/// 位选谓词而非观察者判定。**`FUN_6f24d8a0`（133B）语义精化**＝`ECX=CPlayerWar3*`，
/// 读 `[[this+0x38]+0x88] (type5) | FUN_6f215590([this+0x38]) (+0xC8 type9)`，遍历
/// 0..11 槽凡在共享视野并集内者检 `[player+0x268] != 0`；全非零则 `[this+0x20] |= 2`
/// （本玩家视野共享圈内已无在局非观察/未离场活人），任一为 0 则 `[this+0x20] &= ~2`。
/// 单源＝`docs/evidence/e0250.md` 增补二十八①②。
/// `IsUnitAlly`（`0x6f1e8520`，V2 / K-6）：
/// 两实参无 `alliancetype`——`mask = whichPlayer` 域根 `+0x38` 子对象 `+0x78`
/// （type0 槽），结果＝`(1 << (ownerId & 31)) & mask` 归一 0/1。
/// 属主位移按 x86 取低 5 位（32/`0xFFFFFFFF` 回卷）；无相等短路。
pub const fn is_unit_ally(
    owner_slot: i32,
    which_player_slot: i32,
    which_alliance_mask: u32,
) -> bool {
    if which_player_slot < 0 || which_player_slot >= 32 {
        return false;
    }
    (which_alliance_mask & (1_u32 << (owner_slot as u32 & 31))) != 0
}

/// `IsUnitMasked 0x6f1e8b00`（V6）：玩家字节 `byte[player+0x30]` → 掩码 `1 << byte`，
/// 入迷雾核 `0x6f1e7e70`（拼字 `hi=0xf000|cellB`、`lo=cellA&0xfff`），三态 `==1` 为真。
pub fn is_unit_masked(
    fog: &crate::world_runtime::camera_fog::fog_map::FogOfWarGrid,
    x: f32,
    y: f32,
    player_byte: i32,
) -> bool {
    if !(0..16).contains(&player_byte) {
        return false;
    }
    let pmask = 1_u16 << (player_byte as u32);
    let (col, row) = fog.world_to_cell(x, y);
    let idx = row as usize * fog.stride + col as usize;
    fog.eval_state_words(fog.visible_plane[idx], fog.masked_plane[idx], pmask) == 1
}

/// `IsUnitDetected 0x6f1e8580`（V2）：透传 `0x6f66e3b0(ecx=unit, byte[player+0x30], -1)`；
/// 产品侧读显式侦测位图 `1 << (byte & 31)`（位图注入面）。
pub const fn is_unit_detected(detected_players: u32, player_byte: i32) -> bool {
    (detected_players & (1_u32 << (player_byte as u32 & 31))) != 0
}

/// `IsUnitIdType 0x6f1e86e0`（V2 / E13 真分派）：
/// - 类别 0：`unit_id >> 24 ∈ 'A'..='Z'`；
/// - 类别 9/10/14..=20：`0x6f966448` 掩码测型别对象 `[+0x248]`；
/// - 类别 1/11/12/13/21..=26 恒拒；`> 0x1a` 恒 0；未证区间 2..=8 返 false。
pub fn is_unit_id_type(state: &super::UnitAttrState, unit_id: i32, unit_type: i32) -> bool {
    if unit_type == 0 {
        let letter = ((unit_id as u32) >> 24) as u8;
        return letter.is_ascii_uppercase();
    }
    let Some(mask) = resolve_mutable_unit_type_mask(unit_type) else {
        return false;
    };
    state
        .type_data_of(unit_id)
        .is_some_and(|t| (t.class_bits_248 & mask) != 0)
}

/// `IsUnitInRangeXY`（`0x6f1e89e0`，U7）：与 `GroupEnumUnitsInRange` 统一欧氏平方比较。
pub fn is_unit_in_range_xy(unit_xy: [f32; 2], x: f32, y: f32, distance: f32) -> bool {
    if distance < 0.0 || distance.is_nan() {
        return false;
    }
    let dx = unit_xy[0] - x;
    let dy = unit_xy[1] - y;
    dx * dx + dy * dy <= distance * distance
}

/// `UnitRemoveBuffsEx`（`0x6f1fb130`，T22）：
/// 按真字节实参栈序 `[d, c, e, f, g, a, b, 0, 1]` 转发给 `0x6f4713d0`。
#[allow(clippy::too_many_arguments)]
pub fn unit_remove_buffs_ex(
    state: &mut UnitAttrState,
    unit: i32,
    remove_positive: i32,
    remove_negative: i32,
    magic: i32,
    physical: i32,
    timed_life: i32,
    aura: i32,
    auto_dispel: i32,
) -> [i32; 9] {
    let stack_args = [
        physical,        // d
        magic,           // c
        timed_life,      // e
        aura,            // f
        auto_dispel,     // g
        remove_positive, // a
        remove_negative, // b
        0,
        1,
    ];
    let trace_args: [u32; 9] = stack_args.map(|v| v as u32);
    state.push_trace(
        "buff_remove_core",
        unit_attrs_va::BUFF_REMOVE_CORE,
        unit,
        &trace_args,
    );
    state.push_event(UnitBoundaryEvent::RemoveBuffs { unit, stack_args });
    stack_args
}

/// `UnitRemoveBuffs`（`0x6f1fb100`，共核 `0x6f4713d0`）。
pub fn unit_remove_buffs(
    state: &mut UnitAttrState,
    unit: i32,
    remove_positive: bool,
    remove_negative: bool,
) -> [i32; 9] {
    unit_remove_buffs_ex(
        state,
        unit,
        i32::from(remove_positive),
        i32::from(remove_negative),
        1,
        1,
        0,
        0,
        0,
    )
}

/// `UnitIgnoreAlarm`（`0x6f1fae40`，T13）：
/// 查询 `0x6f3f7ef0(0, 0, 1, 1)`，属性对象存在时置/清 `+0x20` bit7 并返回 `true`，无对象返回 `false`。
pub fn unit_ignore_alarm(state: &mut UnitAttrState, unit: i32, flag: bool) -> bool {
    state.push_trace(
        "alarm_attr_query",
        unit_attrs_va::ALARM_ATTR_QUERY,
        unit,
        &[0, 0, 1, 1],
    );
    let rec = state.record_or_default_mut(unit);
    if !rec.has_alarm_attr {
        return false;
    }
    if flag {
        rec.attr_alarm_flags_20 |= unit_field_bits::ATTR_20_BIT7;
    } else {
        rec.attr_alarm_flags_20 &= !unit_field_bits::ATTR_20_BIT7;
    }
    true
}

/// `UnitIgnoreAlarmToggled`（`0x6f1faea0`，T13）：
/// 查询 `0x6f3f7ef0(0, 0, 1, 1)`，读 `+0x20` bit7。
pub fn unit_ignore_alarm_toggled(state: &mut UnitAttrState, unit: i32) -> bool {
    state.push_trace(
        "alarm_attr_query",
        unit_attrs_va::ALARM_ATTR_QUERY,
        unit,
        &[0, 0, 1, 1],
    );
    state.records.get(&unit).is_some_and(|r| {
        r.has_alarm_attr && (r.attr_alarm_flags_20 & unit_field_bits::ATTR_20_BIT7) != 0
    })
}

/// `UnitIsSleeping`（`0x6f1faf10`，T14）：
/// 查询 `0x6f4f7b30(1, 0, 1, 1)`，读 `+0x20` bit7。
pub fn unit_is_sleeping(state: &mut UnitAttrState, unit: i32) -> bool {
    state.push_trace(
        "sleep_attr_query",
        unit_attrs_va::SLEEP_PERM_ATTR_QUERY,
        unit,
        &[1, 0, 1, 1],
    );
    state.records.get(&unit).is_some_and(|r| {
        r.has_sleep_perm_attr && (r.attr_sleep_flags_20 & unit_field_bits::ATTR_20_BIT7) != 0
    })
}

/// `UnitWakeUp`（`0x6f1fb590`，T14）：
/// 查询 `0x6f4f7b30(1, 0, 1, 1)` → 有属性对象时调 `vt+0x300(1, 0)` 并清 bit7。
pub fn unit_wake_up(state: &mut UnitAttrState, unit: i32) -> bool {
    state.push_trace(
        "sleep_attr_query",
        unit_attrs_va::SLEEP_PERM_ATTR_QUERY,
        unit,
        &[1, 0, 1, 1],
    );
    let has = state.record_or_default_mut(unit).has_sleep_perm_attr;
    if !has {
        return false;
    }
    state.record_or_default_mut(unit).attr_sleep_flags_20 &= !unit_field_bits::ATTR_20_BIT7;
    state.push_trace("vt_300", 0x300, unit, &[1, 0]);
    state.push_event(UnitBoundaryEvent::WakeUp {
        unit,
        arg0: 1,
        arg1: 0,
    });
    true
}

/// `UnitCanSleep`（`0x6f1fa9c0`）与 `UnitCanSleepPerm`（`0x6f1faa00`）。
pub fn unit_can_sleep(state: &mut UnitAttrState, unit: i32, perm: bool) -> bool {
    let query_va = if perm {
        unit_attrs_va::SLEEP_PERM_ATTR_QUERY
    } else {
        unit_attrs_va::SLEEP_ATTR_QUERY
    };
    state.push_trace("sleep_can_query", query_va, unit, &[0, 0, 1, 1]);
    state.records.get(&unit).is_some_and(|r| {
        if perm {
            r.has_sleep_perm_attr
        } else {
            r.has_sleep_attr
        }
    })
}

/// `UnitAddSleep`（`0x6f1fa850`，T21）与 `UnitAddSleepPerm`（`0x6f1fa8a0`）：
/// - Can 查询四参 `(0, 0, 1, 1)`；
/// - `attr` 存在且 `flag == false` → `0x6f471160(attr)` 移除睡眠能力；
/// - `attr` 存在且 `flag == true` → 幂等，两核皆不调用；
/// - `attr` 不存在且 `flag == true` → 尾跳 `0x6f4e3a00` / `0x6f4e3a60` 添加睡眠能力；
/// - `attr` 不存在且 `flag == false` → 静默。
pub fn unit_add_sleep(state: &mut UnitAttrState, unit: i32, flag: bool, perm: bool) {
    let query_va = if perm {
        unit_attrs_va::SLEEP_PERM_ATTR_QUERY
    } else {
        unit_attrs_va::SLEEP_ATTR_QUERY
    };
    let tail_va = if perm {
        unit_attrs_va::SLEEP_PERM_TAIL
    } else {
        unit_attrs_va::SLEEP_ADD_TAIL
    };
    state.push_trace("sleep_can_query", query_va, unit, &[0, 0, 1, 1]);

    let has_attr = {
        let rec = state.record_or_default_mut(unit);
        if perm {
            rec.has_sleep_perm_attr
        } else {
            rec.has_sleep_attr
        }
    };

    if has_attr {
        if !flag {
            state.push_trace(
                "sleep_attr_remove",
                unit_attrs_va::SLEEP_ATTR_APPLY,
                unit,
                &[],
            );
            let rec = state.record_or_default_mut(unit);
            if perm {
                rec.has_sleep_perm_attr = false;
            } else {
                rec.has_sleep_attr = false;
            }
            state.push_event(UnitBoundaryEvent::SleepOp {
                unit,
                perm,
                flag,
                tail_va: Some(unit_attrs_va::SLEEP_ATTR_APPLY),
            });
        }
    } else if flag {
        state.push_trace("sleep_add_tail", tail_va, unit, &[]);
        let rec = state.record_or_default_mut(unit);
        if perm {
            rec.has_sleep_perm_attr = true;
        } else {
            rec.has_sleep_attr = true;
        }
        state.push_event(UnitBoundaryEvent::SleepOp {
            unit,
            perm,
            flag,
            tail_va: Some(tail_va),
        });
    }
}

/// `GroupAddUnit`（`0x6f1e6910`，T23）步迹：`0x6f1cfb10` → `0x6f1d1550` → `0x6f209ef0`。
pub fn trace_group_add_unit(state: &mut UnitAttrState, group: i32, unit: i32) {
    state.push_trace("gate_group", unit_attrs_va::GATE_GROUP, group, &[]);
    state.push_trace("gate_unit", unit_attrs_va::GATE_UNIT, unit, &[]);
    state.push_trace(
        "group_add_unit",
        unit_attrs_va::GROUP_ADD_UNIT,
        group,
        &[unit as u32],
    );
}

/// `GroupRemoveUnit`（`0x6f1e6e30`，T23）步迹：`0x6f1cfb10` → `0x6f1d1550` → `0x6f2270f0`。
pub fn trace_group_remove_unit(state: &mut UnitAttrState, group: i32, unit: i32) {
    state.push_trace("gate_group", unit_attrs_va::GATE_GROUP, group, &[]);
    state.push_trace("gate_unit", unit_attrs_va::GATE_UNIT, unit, &[]);
    state.push_trace(
        "group_remove_unit",
        unit_attrs_va::GROUP_REMOVE_UNIT,
        group,
        &[unit as u32],
    );
}
