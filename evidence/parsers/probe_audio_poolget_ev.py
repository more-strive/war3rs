#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# ＝轮 101 取证探针：pool_get 族体级逐池变体（轮 99 沿留③兑现·E-0291 域）
# ＝零桥 capstone＋PE 直读·零新 REA job·轮 99 探针框架复用（probe_audio_pooldeep_ev
#   ← probe_audio_regchain2_ev：load_pe+IDX8/IDX9+walk/body_facts 零手抄）
# ＝S1 复合桩 census live 复算（轮 99 S4 判据同源）＝S2 getter 体级 1074 件逐件核
#   （6B mov eax,<池柄全局>; ret 单形）＝S3 体带/柄带谱＝S4 每池恰三站形谱（d0f0 排水/
#   d1f0 排水/ctor 184 池·0x6f04d150 形 890 池）＝S5 d1f0 站前窗（e0223ev93 双零槽 join）
#   ＝S6 0x6f04d150 形名串全 890 核＝S7 ctor 形 184 核＝S8 e0211 三槽 extent join＝
#   S9 代表体 SEQ 对拍
import hashlib
import io
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)

import probe_audio_pooldeep_ev as P99  # noqa: E402  模块级零副作用

R96 = P99.R96
rb, cstr, body_facts, IDX8, IDX9 = R96.rb, R96.cstr, R96.body_facts, R96.IDX8, R96.IDX9
STATIONS, walk_lin, win3, pval = P99.STATIONS, P99.walk_lin, P99.win3, P99.pval
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-poolget-ev.txt")
NL = chr(10)

PIN = {
 "census": {
  "0x6f0219e0": {
   "handle": "0x6fbb805c",
   "tag": ".?AVCAgentWar3@@",
   "sha256": "a51c889d1a76dc1726502d905a68e890159c97ac55a7d301ffac8b62cafa1fc6",
   "host": "0x6f021810"
  },
  "0x6f1e4360": {
   "handle": "0x6fbe4438",
   "tag": ".?AVCBooleanAnd@@",
   "sha256": "882411022ff75ad00dcb0fdbe2e03550ea75ccbe917cf204356125f1bf026f71",
   "host": "0x6f1db230"
  },
  "0x6f1e4370": {
   "handle": "0x6fbe4450",
   "tag": ".?AVCBooleanBinaryOp@@",
   "sha256": "6bb17278074e136c9def2669ae2403fee5b75b7e78f8b0c6a1b64e40aea7de67",
   "host": "0x6f1db250"
  },
  "0x6f1e4380": {
   "handle": "0x6fbe4468",
   "tag": ".?AVCBooleanExpr@@",
   "sha256": "8efbfd03d00bfe22f67e113dac9e05da8e4b0c2fbf754baffe40618de74c37e0",
   "host": "0x6f1db270"
  },
  "0x6f1e4390": {
   "handle": "0x6fbe4480",
   "tag": ".?AVCBooleanNot@@",
   "sha256": "ebb3d40fad9fd5a82b1dcea4db55d8f753b7c70ab9870999bb2e6e51d4342e16",
   "host": "0x6f1db290"
  },
  "0x6f1e43a0": {
   "handle": "0x6fbe4498",
   "tag": ".?AVCBooleanOr@@",
   "sha256": "fab95d260c0f8145c811ece73cc415783ae617e78fe27f2a02c4ebf0c1e679c3",
   "host": "0x6f1db2b0"
  },
  "0x6f1e43b0": {
   "handle": "0x6fbe4408",
   "tag": ".?AVCFilterFunc@@",
   "sha256": "09eaf22e111411448675f074355a39a4132c1806fa6be079cc4e72f90d0d0b81",
   "host": "0x6f1db2d0"
  },
  "0x6f1e43c0": {
   "handle": "0x6fbe4420",
   "tag": ".?AVCJassFunc@@",
   "sha256": "b9d9613ea4ca7e9420519c81b0f56f00e7bce76d4b1d15aa8342da17d1b27b9d",
   "host": "0x6f1db2f0"
  },
  "0x6f2152c0": {
   "handle": "0x6fbe44c8",
   "tag": ".?AVCAlliances@@",
   "sha256": "fd8a536317e076be74c5c6feedaf53133b0f629c0931ce95af346bfb35ac4941",
   "host": "0x6f20c400"
  },
  "0x6f2152d0": {
   "handle": "0x6fbe44e4",
   "tag": ".?AVCCameraSetup@@",
   "sha256": "dee31b9d353a4ccd93eba481389075c30a0152af5c666c42c92a472f034757c3",
   "host": "0x6f20c420"
  },
  "0x6f2152e0": {
   "handle": "0x6fbe4668",
   "tag": ".?AVCDefeatCondition@@",
   "sha256": "17c23aabeee9d4d872049d415ca899984044f10e9d71ecc779d215a6bf2336bc",
   "host": "0x6f20c440"
  },
  "0x6f2152f0": {
   "handle": "0x6fbe46b0",
   "tag": ".?AVCDialogButton@@",
   "sha256": "5689d3d6b81357c62e4403b1778094c9c37a18dcc6580953819bddf08e8c703c",
   "host": "0x6f20c460"
  },
  "0x6f215300": {
   "handle": "0x6fbe44fc",
   "tag": ".?AVCFogModifier@@",
   "sha256": "e21de7e679120545feb56ce41a6c3427248ead04f5fe8d7091ecdafc92b6df4b",
   "host": "0x6f20c480"
  },
  "0x6f215310": {
   "handle": "0x6fbe4514",
   "tag": ".?AVCFogModifierTimed@@",
   "sha256": "e94affad266bfdb1560d0f1333b5fa286137b3211f70562e10a162c04b458372",
   "host": "0x6f20c4a0"
  },
  "0x6f215320": {
   "handle": "0x6fbe452c",
   "tag": ".?AVCForce@@",
   "sha256": "9e165542beece5376de3fcf79505467b4d2964362f4172f0d268f4394813621a",
   "host": "0x6f20c4c0"
  },
  "0x6f215330": {
   "handle": "0x6fbe4544",
   "tag": ".?AVCGameCache@@",
   "sha256": "d4c9f7367a89ac74d113ff243e90f1fe8ba750908aaca765c4f0567f5531c14f",
   "host": "0x6f20c4e0"
  },
  "0x6f215340": {
   "handle": "0x6fbe455c",
   "tag": ".?AVCGameCacheManager@@",
   "sha256": "7337ec98108534b749c7178d69c7003d2db98ff75764f02c2602067b2705869f",
   "host": "0x6f20c500"
  },
  "0x6f215350": {
   "handle": "0x6fbe4574",
   "tag": ".?AVCGameHashTable@@",
   "sha256": "57f419a93e83ea4475ff24d356c008fde7ae1d1385b54720731e08060159a40f",
   "host": "0x6f20c520"
  },
  "0x6f215360": {
   "handle": "0x6fbe458c",
   "tag": ".?AVCGroup@@",
   "sha256": "688bfe285590bc1a65c02e795eca57192fa8916b452546a44fba45182d2309a3",
   "host": "0x6f20c540"
  },
  "0x6f215370": {
   "handle": "0x6fbe45a4",
   "tag": ".?AVCItemPool@@",
   "sha256": "ff01de1f5174cbf0cb7bbbbfd118e50a40db05b987de5a86636c421830be0878",
   "host": "0x6f20c560"
  },
  "0x6f215380": {
   "handle": "0x6fbe45bc",
   "tag": ".?AVCLeaderboardWar3@@",
   "sha256": "6e7e45fcfefe9cdff1cb13116d5ea3608343e9b7f64853be9d327c199d2c971b",
   "host": "0x6f20c580"
  },
  "0x6f215390": {
   "handle": "0x6fbe45ec",
   "tag": ".?AVCMultiboardItemWar3@@",
   "sha256": "695c1367658918d81f99e0cb909fe2354e0e233075358b946a7a420a1edaaac7",
   "host": "0x6f20c5a0"
  },
  "0x6f2153a0": {
   "handle": "0x6fbe45d4",
   "tag": ".?AVCMultiboardWar3@@",
   "sha256": "86c0519bb5ef166a42c460f3a49b9c6774f372c32caa83d44fd4d69b434b4c6f",
   "host": "0x6f20c5c0"
  },
  "0x6f2153b0": {
   "handle": "0x6fbe4680",
   "tag": ".?AVCQuest@@",
   "sha256": "36ade634604ba77ac274cf7c31bd68d4f490528f56c9dd0032a7238f18f6ae39",
   "host": "0x6f20c5e0"
  },
  "0x6f2153c0": {
   "handle": "0x6fbe4650",
   "tag": ".?AVCQuestItem@@",
   "sha256": "32f8a0f71b2f78930bfafa9f71e9d4976fc66646861d7bcc5ba9043b0d3cc278",
   "host": "0x6f20c600"
  },
  "0x6f2153d0": {
   "handle": "0x6fbe4638",
   "tag": ".?AVCQuestManager@@",
   "sha256": "71505711da916b8c7db40ed3a55e924f960e9342de636c41beb146e733ebcf8e",
   "host": "0x6f20c620"
  },
  "0x6f2153e0": {
   "handle": "0x6fbe4698",
   "tag": ".?AVCRectWar3@@",
   "sha256": "98c69253ca2fdebb69eabf9e1f08832ede61192f3fb3ae6165788cba9de6d3d2",
   "host": "0x6f20c640"
  },
  "0x6f2153f0": {
   "handle": "0x6fbe46c8",
   "tag": ".?AVCScriptDialogWar3@@",
   "sha256": "74a346583c9be67a4735e2f0bb80b5e76a074944db2ad27ec6435d0cc0627731",
   "host": "0x6f20c660"
  },
  "0x6f215400": {
   "handle": "0x6fbe46e0",
   "tag": ".?AVCSoundWar3@@",
   "sha256": "bfe18604600cc0340ae8a07e5e31853a0d044931e7c223ad782c73d98c8d2808",
   "host": "0x6f20c680"
  },
  "0x6f215410": {
   "handle": "0x6fbe46f8",
   "tag": ".?AVCTimelineRecorder@@",
   "sha256": "5a05fbcb3e255401265a6a1785fa6a7131808b23e93fc88a2c3edc561a09b58d",
   "host": "0x6f20c6a0"
  },
  "0x6f215420": {
   "handle": "0x6fbe4714",
   "tag": ".?AVCTimerDialogWar3@@",
   "sha256": "050fc7423275ff2ab65e2ffd1bdf210666a7f15e53f6f4f8b934f30711619416",
   "host": "0x6f20c6c0"
  },
  "0x6f215430": {
   "handle": "0x6fbe472c",
   "tag": ".?AVCTimerWar3@@",
   "sha256": "f2947e88d6ff2c8be807dd28021d510ad0efd8d96ae50845601b8dd8147e3758",
   "host": "0x6f20c6e0"
  },
  "0x6f215440": {
   "handle": "0x6fbe4744",
   "tag": ".?AVCTrackable@@",
   "sha256": "b5f687119bc2c66b8b9a986a76dbc532a9cd1d857b3861809e6c13996411b5a1",
   "host": "0x6f20c700"
  },
  "0x6f215450": {
   "handle": "0x6fbe475c",
   "tag": ".?AVCUnitPool@@",
   "sha256": "3700310c5500d1350b689e5419f4bd466d15e201b2d385f657d59d004fc774d2",
   "host": "0x6f20c720"
  },
  "0x6f2483e0": {
   "handle": "0x6fbe488c",
   "tag": ".?AVCPlayerChatMatchEventData@@",
   "sha256": "175a8b6db5a8f6ab2611c10d6c515bc1f01e9f62fc73e45747e1583a252cc383",
   "host": "0x6f23f170"
  },
  "0x6f2483f0": {
   "handle": "0x6fbe482c",
   "tag": ".?AVCPlayerDefeatEventData@@",
   "sha256": "8d5603e3e9b2171ea08eaaa0dbabfbb057effb77cf8f8e9e6f4e81770231e765",
   "host": "0x6f23f190"
  },
  "0x6f248400": {
   "handle": "0x6fbe4874",
   "tag": ".?AVCPlayerEndCinematicData@@",
   "sha256": "9ed9aa358df0fefce56297d62cc5b6e74038300caed69ee39d20fd7c09450f59",
   "host": "0x6f23f1b0"
  },
  "0x6f248410": {
   "handle": "0x6fbe47fc",
   "tag": ".?AVCPlayerEventDataBase@@",
   "sha256": "bb33dc9aaaa0a534eeeff53428876331287f9c55a71a2178efebe4d2ffd3d8a8",
   "host": "0x6f23f1d0"
  },
  "0x6f248420": {
   "handle": "0x6fbe4a6c",
   "tag": ".?AVCPlayerHeroSkillEventData@@",
   "sha256": "d2891352e2fa7715907c635e3884864309a743b47dbe0e3ee706a42b97aa06e5",
   "host": "0x6f23f1f0"
  },
  "0x6f248430": {
   "handle": "0x6fbe485c",
   "tag": ".?AVCPlayerLeaveEventData@@",
   "sha256": "abaa415208b5b7ef29ad2dcef5e5dc66065fa6e697dde52922436352000c3788",
   "host": "0x6f23f210"
  },
  "0x6f248440": {
   "handle": "0x6fbe4814",
   "tag": ".?AVCPlayerStateLimitEventData@@",
   "sha256": "26490300d9c05904c1c6614130e6392a6f111583f959e60f38d3bbca9ebd1fa2",
   "host": "0x6f23f230"
  },
  "0x6f248450": {
   "handle": "0x6fbe48bc",
   "tag": ".?AVCPlayerUnitAttackedEventData@@",
   "sha256": "bb61a71333b29a784b88b6b629d0211fda0bbb5d0bf58f0f895feeabdd4f26ae",
   "host": "0x6f23f250"
  },
  "0x6f248460": {
   "handle": "0x6fbe4bd4",
   "tag": ".?AVCPlayerUnitChangeOwnerEventData@@",
   "sha256": "825257fc3d12024ffa3938b961f5523274dbf45a792f8660e5fd476fe86eb1db",
   "host": "0x6f23f270"
  },
  "0x6f248470": {
   "handle": "0x6fbe49dc",
   "tag": ".?AVCPlayerUnitConstructCancelEventData@@",
   "sha256": "aa37632561f0e0be0675d06e654204f5aabaf0febd617e0c85286db1495111f9",
   "host": "0x6f23f290"
  },
  "0x6f248480": {
   "handle": "0x6fbe49c4",
   "tag": ".?AVCPlayerUnitConstructFinishEventData@@",
   "sha256": "c0804b33d4a38804b5c02acba4c738f3b072458f15de0885a8fc121b8907b71e",
   "host": "0x6f23f2b0"
  },
  "0x6f248490": {
   "handle": "0x6fbe49ac",
   "tag": ".?AVCPlayerUnitConstructStartEventData@@",
   "sha256": "dcf1e51bc7ac3b2d43da35e3acf36623b3852c1f9168d2af054656889ff87df3",
   "host": "0x6f23f2d0"
  },
  "0x6f2484a0": {
   "handle": "0x6fbe48ec",
   "tag": ".?AVCPlayerUnitDeathEventData@@",
   "sha256": "1ad81cd045f77af7cd151c3fbbfa26d59943dadb2d349942627aef7b2ba8af6e",
   "host": "0x6f23f2f0"
  },
  "0x6f2484b0": {
   "handle": "0x6fbe4904",
   "tag": ".?AVCPlayerUnitDecayEventData@@",
   "sha256": "d19b8dc9d77db639de96847246a387baf912bc49304a6be53a3f86b3c4d1544a",
   "host": "0x6f23f310"
  },
  "0x6f2484c0": {
   "handle": "0x6fbe4934",
   "tag": ".?AVCPlayerUnitDeselectedEventData@@",
   "sha256": "cf9bf42e823323b65726e57286113e2fb2a434c22da8f679b19223fd8f4da6c8",
   "host": "0x6f23f330"
  },
  "0x6f2484d0": {
   "handle": "0x6fbe494c",
   "tag": ".?AVCPlayerUnitDetectedEventData@@",
   "sha256": "599ab6ca3e851aa9d790b3b4dc95c9f38bf2e6b2b8dde72df4aed6692abda01a",
   "host": "0x6f23f350"
  },
  "0x6f2484e0": {
   "handle": "0x6fbe48a4",
   "tag": ".?AVCPlayerUnitEventDataBase@@",
   "sha256": "be8bf837ae9e7fc8fddaefd0fafdb21107ca034e5bc6f15dd9926dc2a5c097aa",
   "host": "0x6f23f370"
  },
  "0x6f2484f0": {
   "handle": "0x6fbe4964",
   "tag": ".?AVCPlayerUnitHiddenEventData@@",
   "sha256": "1eb382eaf4aa296770ad8b9d9a7ad5fbd04b322015f22f720076da83cf00e59e",
   "host": "0x6f23f390"
  },
  "0x6f248500": {
   "handle": "0x6fbe4bbc",
   "tag": ".?AVCPlayerUnitItemEventData@@",
   "sha256": "59610df3319158fb368d48c32334e0beb46c1e32f4157b2daaa177e4b691fa10",
   "host": "0x6f23f3b0"
  },
  "0x6f248510": {
   "handle": "0x6fbe4994",
   "tag": ".?AVCPlayerUnitLoadedEventData@@",
   "sha256": "66b78bd81c592795aa643032d3cc651cc906db96fabda0ce6dd47ba2fe054a4c",
   "host": "0x6f23f3d0"
  },
  "0x6f248520": {
   "handle": "0x6fbe4b5c",
   "tag": ".?AVCPlayerUnitOrderEventData@@",
   "sha256": "65b6bd4202d33dc0002d415d317d3c63ff7075be7927f1d7dc0f29252a25a62e",
   "host": "0x6f23f3f0"
  },
  "0x6f248530": {
   "handle": "0x6fbe4b74",
   "tag": ".?AVCPlayerUnitPointOrderEventData@@",
   "sha256": "af5a8137be1c63115531863e40428d56f2464fbc2aee4fc666d01cad3fa13195",
   "host": "0x6f23f410"
  },
  "0x6f248540": {
   "handle": "0x6fbe48d4",
   "tag": ".?AVCPlayerUnitRescuedEventData@@",
   "sha256": "ea825f4abd2c3bec66f62ad1402bca67491b7166b6426328af0c6ccf005b70c9",
   "host": "0x6f23f430"
  },
  "0x6f248550": {
   "handle": "0x6fbe4ab4",
   "tag": ".?AVCPlayerUnitResearchCancelEventData@@",
   "sha256": "ac42a0defabfab74aeca51c2682a3a62669c075b51038d68c41956f8a403a359",
   "host": "0x6f23f450"
  },
  "0x6f248560": {
   "handle": "0x6fbe4a54",
   "tag": ".?AVCPlayerUnitResearchEventDataBase@@",
   "sha256": "670f8d46ca3cc7e984adc5e6002de0cad5b01aa8c9f35591795c515ac55a074a",
   "host": "0x6f23f470"
  },
  "0x6f248570": {
   "handle": "0x6fbe4a9c",
   "tag": ".?AVCPlayerUnitResearchFinishEventData@@",
   "sha256": "51dca3bcc479a7220bfb7072a45793cbc779990e415b1118c4e026574233b6fe",
   "host": "0x6f23f490"
  },
  "0x6f248580": {
   "handle": "0x6fbe4a84",
   "tag": ".?AVCPlayerUnitResearchStartEventData@@",
   "sha256": "4d6281d0d6b65623742d93511e9e48c924b538dd61e2c621a9b98b093706e1ca",
   "host": "0x6f23f4b0"
  },
  "0x6f248590": {
   "handle": "0x6fbe491c",
   "tag": ".?AVCPlayerUnitSelectedEventData@@",
   "sha256": "0a0dc1c1a056d6c6ab9bd72ded4cc201679fefafb6cffcf440af995e753427d8",
   "host": "0x6f23f4d0"
  },
  "0x6f2485a0": {
   "handle": "0x6fbe4b14",
   "tag": ".?AVCPlayerUnitSellEventData@@",
   "sha256": "64bf3ace879a9dda63de215a05b4348e21b8744d18d2636913460fe8de18f049",
   "host": "0x6f23f4f0"
  },
  "0x6f2485b0": {
   "handle": "0x6fbe4b2c",
   "tag": ".?AVCPlayerUnitSellItemEventData@@",
   "sha256": "30afc39169464753a3042e7b6ef522dc953c733d124cf12a2eeca1b84393ebc2",
   "host": "0x6f23f510"
  },
  "0x6f2485c0": {
   "handle": "0x6fbe4ba4",
   "tag": ".?AVCPlayerUnitSpellEventDataBase@@",
   "sha256": "c5547728b2678996a860c18901c70bc4ed9be43fcc658b8517844663d7ae13af",
   "host": "0x6f23f530"
  },
  "0x6f2485d0": {
   "handle": "0x6fbe497c",
   "tag": ".?AVCPlayerUnitSummonedEventData@@",
   "sha256": "3b090bd23fddb29cfcb139c7a473896109354036548062546e90ced7d9a178ed",
   "host": "0x6f23f550"
  },
  "0x6f2485e0": {
   "handle": "0x6fbe4b8c",
   "tag": ".?AVCPlayerUnitTargetOrderEventData@@",
   "sha256": "e936732ee4b686b83aa1da821ed5b4b4a78a4e76f1e3b89dba1a05a2bf4bc7cc",
   "host": "0x6f23f570"
  },
  "0x6f2485f0": {
   "handle": "0x6fbe4afc",
   "tag": ".?AVCPlayerUnitTrainCancelEventData@@",
   "sha256": "2946fd48f0c1527222158fab63c4d6e218d3a9a28633221acf1ab959e012955b",
   "host": "0x6f23f590"
  },
  "0x6f248600": {
   "handle": "0x6fbe4acc",
   "tag": ".?AVCPlayerUnitTrainEventDataBase@@",
   "sha256": "dda6738bc0a48d73ec2c7f4957cb8b7e51d807865dad6537b25611b304af42d8",
   "host": "0x6f23f5b0"
  },
  "0x6f248610": {
   "handle": "0x6fbe4b44",
   "tag": ".?AVCPlayerUnitTrainFinishEventData@@",
   "sha256": "84222456d52c3c284dbab57eda519e62b858b5919f1d56d8c3fb62eef53817b1",
   "host": "0x6f23f5d0"
  },
  "0x6f248620": {
   "handle": "0x6fbe4ae4",
   "tag": ".?AVCPlayerUnitTrainStartEventData@@",
   "sha256": "63f0c83bb3bac885fa14aa85461982c13aa51211fc7c7d565c93e7d749fd4cdd",
   "host": "0x6f23f5f0"
  },
  "0x6f248630": {
   "handle": "0x6fbe4a3c",
   "tag": ".?AVCPlayerUnitUpgradeCancelEventData@@",
   "sha256": "1ade3883599d58957c4addd4b373ee2a0917bec54159c1891006d6c4377ed9d7",
   "host": "0x6f23f610"
  },
  "0x6f248640": {
   "handle": "0x6fbe49f4",
   "tag": ".?AVCPlayerUnitUpgradeEventDataBase@@",
   "sha256": "8142f998596793f392b7ab6d13e5049d911b5ef6fda5165a4adaedc4860106b9",
   "host": "0x6f23f630"
  },
  "0x6f248650": {
   "handle": "0x6fbe4a24",
   "tag": ".?AVCPlayerUnitUpgradeFinishEventData@@",
   "sha256": "788eb66ca2d54a940d7c6f19bd1ce0cd3f305488bb589b6306ed66f5a94cbef7",
   "host": "0x6f23f650"
  },
  "0x6f248660": {
   "handle": "0x6fbe4a0c",
   "tag": ".?AVCPlayerUnitUpgradeStartEventData@@",
   "sha256": "dd69199ecad8b168f0a62fc0e8d6373e9529c4986453c14205c1f4c23ff8a606",
   "host": "0x6f23f670"
  },
  "0x6f248670": {
   "handle": "0x6fbe4844",
   "tag": ".?AVCPlayerVictoryEventData@@",
   "sha256": "519594a30fb05c354c80070f7110cf7ba780552feae8a25328ddaa0e3b909217",
   "host": "0x6f23f690"
  },
  "0x6f248680": {
   "handle": "0x6fbe47e4",
   "tag": ".?AVCPlayerWar3@@",
   "sha256": "0b400a8db127a37715a84a56bb190720c4fd47494a1b00ed276c8dafde91dec9",
   "host": "0x6f23f6b0"
  },
  "0x6f25bf30": {
   "handle": "0x6fbe4c00",
   "tag": ".?AVCAllianceEventReg@@",
   "sha256": "cd8eabca956dff23f6b48b3799ddba0bf5a203738f2a25735bb325b56c0c1310",
   "host": "0x6f2589a0"
  },
  "0x6f25bf40": {
   "handle": "0x6fbe4c18",
   "tag": ".?AVCDeathEventData@@",
   "sha256": "8e0e7af0466532fc8f8d6952b2fc85bfe190e96d1620a7272fefba9e9421cbe9",
   "host": "0x6f2589c0"
  },
  "0x6f25bf50": {
   "handle": "0x6fbe4c30",
   "tag": ".?AVCDeathEventReg@@",
   "sha256": "2c6d5294b9591bb811f52d05d345e14871ee41d396c8d7dc91c967ee89968df7",
   "host": "0x6f2589e0"
  },
  "0x6f25bf60": {
   "handle": "0x6fbe4c60",
   "tag": ".?AVCDialogButtonClickEventData@@",
   "sha256": "31a4704dfab900a3cbe00b49c7ba760a8e5f02bbfa60980f6d93579fbc507996",
   "host": "0x6f258a00"
  },
  "0x6f25bf70": {
   "handle": "0x6fbe4c48",
   "tag": ".?AVCDialogButtonEventReg@@",
   "sha256": "071b21c2214c5fa872993976adac3421167bf1a1aaec5ae970db964e6565d4a6",
   "host": "0x6f258a20"
  },
  "0x6f25bf80": {
   "handle": "0x6fbe4c90",
   "tag": ".?AVCDialogClickEventData@@",
   "sha256": "d511bff78b70b38fbc8b03ee18dd34c8597192aa0c3b29ec68c58414af2ec82e",
   "host": "0x6f258a40"
  },
  "0x6f25bf90": {
   "handle": "0x6fbe4c78",
   "tag": ".?AVCDialogEventReg@@",
   "sha256": "ecb881249196bfeb6db93919eb99f9d220924b815723a4172b77fdec1950950f",
   "host": "0x6f258a60"
  },
  "0x6f25bfa0": {
   "handle": "0x6fbe4e88",
   "tag": ".?AVCEventRegWar3@@",
   "sha256": "4a5c177189a3f5b6739613d3d59e991ff284e9428be0858cb51d1605103fbb76",
   "host": "0x6f258a80"
  },
  "0x6f25bfb0": {
   "handle": "0x6fbe4ca8",
   "tag": ".?AVCFloatEventReg@@",
   "sha256": "85bafbbc9fb5daebfb79eee9327951d96453b4bcd6e0853d90af987fdcd4df6f",
   "host": "0x6f258aa0"
  },
  "0x6f25bfc0": {
   "handle": "0x6fbe4cc0",
   "tag": ".?AVCFloatGameStateEventReg@@",
   "sha256": "f42053814402cc8f3685356f1ff5ca8fede629b92977e7ecd8f0ae771a9e7995",
   "host": "0x6f258ac0"
  },
  "0x6f25bfd0": {
   "handle": "0x6fbe4cf0",
   "tag": ".?AVCGameEventReg@@",
   "sha256": "a042d280f1b99e9a3c773d4a2f4c528bb7ff1d8746600a5a3a9efcc55a39bde7",
   "host": "0x6f258ae0"
  },
  "0x6f25bfe0": {
   "handle": "0x6fbe4d08",
   "tag": ".?AVCIntegerEventReg@@",
   "sha256": "7ad930c1f1db416c78127cddebd39a90a976737b11d59b35275c5f7f433c47ff",
   "host": "0x6f258b00"
  },
  "0x6f25bff0": {
   "handle": "0x6fbe4d20",
   "tag": ".?AVCIntegerGameStateEventReg@@",
   "sha256": "df962d9b54924a34bfc5c425b9ff9e63c3d9a508322970aa24b03c28be4f8598",
   "host": "0x6f258b20"
  },
  "0x6f25c000": {
   "handle": "0x6fbe4e58",
   "tag": ".?AVCMapLocation@@",
   "sha256": "f6014ba1340d9d5e3434d04aa043ac0ae51ba178dd813760ebc085583f6219cc",
   "host": "0x6f258b40"
  },
  "0x6f25c010": {
   "handle": "0x6fbe4d38",
   "tag": ".?AVCPlayerChatEventReg@@",
   "sha256": "e8d32d9dfe32d53e73779be454825c752baf128678669dfa087a7db19035638e",
   "host": "0x6f258b60"
  },
  "0x6f25c020": {
   "handle": "0x6fbe4d50",
   "tag": ".?AVCPlayerEventReg@@",
   "sha256": "08f16e6daf3ca394fbfd63316f6e540f072a8faf911ec50abf790f8ee98cabd0",
   "host": "0x6f258b80"
  },
  "0x6f25c030": {
   "handle": "0x6fbe4d68",
   "tag": ".?AVCPlayerStateEventReg@@",
   "sha256": "4991f360a38891e070004ee1ca203e2118fb7990f715fd355fdd8645c9223656",
   "host": "0x6f258ba0"
  },
  "0x6f25c040": {
   "handle": "0x6fbe4d80",
   "tag": ".?AVCRangeEventReg@@",
   "sha256": "d3c6c9df83323c130e74f4e1eab556ff17bc0462cefcf461c4554c58f4e6eab6",
   "host": "0x6f258bc0"
  },
  "0x6f25c050": {
   "handle": "0x6fbe4d98",
   "tag": ".?AVCRegionEventReg@@",
   "sha256": "0f7bb6bf1841b6344a85b104ec918d4733ef203b2cc22b74a983c509ca729316",
   "host": "0x6f258be0"
  },
  "0x6f25c060": {
   "handle": "0x6fbe4cd8",
   "tag": ".?AVCScriptEventData@@",
   "sha256": "fc41fcec7eeb5ea7ebcc1bcc5b8d49b33fa50067e1fdf4110f778e1bca54499a",
   "host": "0x6f258c00"
  },
  "0x6f25c070": {
   "handle": "0x6fbe4e70",
   "tag": ".?AVCStateEventReg@@",
   "sha256": "c2396c43ea771ea4f3e88a81f221ac406ce43c7de5a794c4cc4a6b25d7e7ccae",
   "host": "0x6f258c20"
  },
  "0x6f25c080": {
   "handle": "0x6fbe4db0",
   "tag": ".?AVCTimerEventReg@@",
   "sha256": "7429468c9f1f768fa95a3c3dde0b7fb40aa409a1940717fe8badabb9dd462767",
   "host": "0x6f258c40"
  },
  "0x6f25c090": {
   "handle": "0x6fbe4de0",
   "tag": ".?AVCTimerExpireEventData@@",
   "sha256": "7662359f360c215424637b9c1d543bcd61c02ad8ebd8572aee5dcb45b5f75b99",
   "host": "0x6f258c60"
  },
  "0x6f25c0a0": {
   "handle": "0x6fbe4dc8",
   "tag": ".?AVCTimerExpireEventReg@@",
   "sha256": "4c47af40db412889169a8d5aa3a0d992c4ccbfb4458cfbdde42aae65220fd254",
   "host": "0x6f258c80"
  },
  "0x6f25c0b0": {
   "handle": "0x6fbe4df8",
   "tag": ".?AVCTrackableEventReg@@",
   "sha256": "7c6853560b6190eb5261d2e9db0ef42519b439aacd8270a7daad8bb19cc53638",
   "host": "0x6f258ca0"
  },
  "0x6f25c0c0": {
   "handle": "0x6fbe4e10",
   "tag": ".?AVCUnitEventReg@@",
   "sha256": "a53dfe2afdc065e5bd62d2c429e843e6b898cc582272cd0ffb33fe83a66725bb",
   "host": "0x6f258cc0"
  },
  "0x6f25c0d0": {
   "handle": "0x6fbe4e28",
   "tag": ".?AVCUnitStateEventReg@@",
   "sha256": "720a043d0c1bfd207edece779861a2d4901b3a11cbc2ea9bba62730c0cc4d4ea",
   "host": "0x6f258ce0"
  },
  "0x6f25c0e0": {
   "handle": "0x6fbe4e40",
   "tag": ".?AVCVariableEventReg@@",
   "sha256": "539ea4eae02628c85bb464ea3490e4f478aecd65214944eb8347939559e319ca",
   "host": "0x6f258d00"
  },
  "0x6f267850": {
   "handle": "0x6fbe4ef0",
   "tag": ".?AVCGameSaveEventData@@",
   "sha256": "56e357ac231f3de29da6b9d67c18d2d1284a246b43da2851e95e45c13ab0441a",
   "host": "0x6f265880"
  },
  "0x6f267860": {
   "handle": "0x6fbe4ea8",
   "tag": ".?AVCGameState@@",
   "sha256": "3d44d04b2a5c190b57f612420357d849101c59a1f35c78eef22e5195b38fe925",
   "host": "0x6f2658a0"
  },
  "0x6f267870": {
   "handle": "0x6fbe4ed8",
   "tag": ".?AVCTournamentFinishNowEventData@@",
   "sha256": "141cb4432402a354d172658742b24085a6c5b1d77f8e01c5b938e4e4a45f94bf",
   "host": "0x6f2658c0"
  },
  "0x6f267880": {
   "handle": "0x6fbe4ec0",
   "tag": ".?AVCTournamentFinishSoonEventData@@",
   "sha256": "7f580bc3ec856959a8d0724a5100b3daaa167448aa6fdf72b7d13bddc0d23a07",
   "host": "0x6f2658e0"
  },
  "0x6f27a210": {
   "handle": "0x6fbe4f5c",
   "tag": ".?AVCTriggerAction@@",
   "sha256": "aaa65b4ef5557e36dbfd8b0276f79ee2af680cf5e66338aad3f4bede1e733c68",
   "host": "0x6f2790f0"
  },
  "0x6f27a220": {
   "handle": "0x6fbe4f74",
   "tag": ".?AVCTriggerCondition@@",
   "sha256": "716a181298566c34bea0bf98de974a8c8271850bd53b5fcd4da1edd180c21de2",
   "host": "0x6f279110"
  },
  "0x6f27a230": {
   "handle": "0x6fbe4f2c",
   "tag": ".?AVCTriggerExecution@@",
   "sha256": "c4c17e65d7a277a281876ec19cc548bc6734eba88c9fc4fdc475e4e1ebcee76a",
   "host": "0x6f279130"
  },
  "0x6f27a240": {
   "handle": "0x6fbe4f44",
   "tag": ".?AVCTriggerWar3@@",
   "sha256": "a459d3414f18d7fc824a2bd00251ce4112ba984d074588cb7410b6ef92ed1536",
   "host": "0x6f279150"
  },
  "0x6f3431b0": {
   "handle": "0x6fbe6334",
   "tag": ".?AVCCameraWar3@@",
   "sha256": "0dc4a3d0e37d7ec588f966b56ab5391c3dd1fe8a36ad989335a368e3622d572e",
   "host": "0x6f342710"
  },
  "0x6f3f95a0": {
   "handle": "0x6fbe6ebc",
   "tag": ".?AVCAbility@@",
   "sha256": "4ebcf1ab77fd59d18d34b8b3b7e2a255162ae1ac836090a8fdbfd20788a2cd8b",
   "host": "0x6f3e3880"
  },
  "0x6f3f95b0": {
   "handle": "0x6fbe6ed4",
   "tag": ".?AVCAbilityAcolyteHarvest@@",
   "sha256": "063d64fe03fcf3a1c70d5f9a075ce39df05f23f46bd426140a8e3e8b8da5258d",
   "host": "0x6f3e38a0"
  },
  "0x6f3f95c0": {
   "handle": "0x6fbe6eec",
   "tag": ".?AVCAbilityAlarm@@",
   "sha256": "52e5ea1a459d539076923f7c369ad97d03806723fc657a02ed631c4f2e9be5ce",
   "host": "0x6f3e38c0"
  },
  "0x6f3f95d0": {
   "handle": "0x6fbe73bc",
   "tag": ".?AVCAbilityAllied@@",
   "sha256": "e654b8d0bfaedf07738a564e5210a299582870b7379b8608c33a5936208aad59",
   "host": "0x6f3e38e0"
  },
  "0x6f3f95e0": {
   "handle": "0x6fbe6f04",
   "tag": ".?AVCAbilityAura@@",
   "sha256": "0d8e4c6c24081264dd147293419bb1d868061dcec280eb7f6a497e986f881887",
   "host": "0x6f3e3900"
  },
  "0x6f3f95f0": {
   "handle": "0x6fbe6f98",
   "tag": ".?AVCAbilityAuraBlightRegen@@",
   "sha256": "58344619e92f51ef056bfd0094cbc249c95c4a4554eca9201d44ee820f840cd8",
   "host": "0x6f3e3920"
  },
  "0x6f3f9600": {
   "handle": "0x6fbe6f68",
   "tag": ".?AVCAbilityAuraRegenLife@@",
   "sha256": "2ba3bd5ce277a5b15e50597340105672d991a9b07d2bd96cd5e63bd87eb287ce",
   "host": "0x6f3e3940"
  },
  "0x6f3f9610": {
   "handle": "0x6fbe6f80",
   "tag": ".?AVCAbilityAuraRegenMana@@",
   "sha256": "4f1824c1ec64e10196606a8ded45f3befba6c2dff581cdd1cfd7349d1bd579c4",
   "host": "0x6f3e3960"
  },
  "0x6f3f9620": {
   "handle": "0x6fbe6ffc",
   "tag": ".?AVCAbilityAutoTargetSpell@@",
   "sha256": "3650948436bf626214e9b3bc69ea4365d817a4909ba0bff9415b2d99d07f3c5a",
   "host": "0x6f3e3980"
  },
  "0x6f3f9630": {
   "handle": "0x6fbe76b0",
   "tag": ".?AVCAbilityAwaken@@",
   "sha256": "8c66a7f4c60d3e06905f393c391e1f9d91a0d6e424194af19a6429f9ae43e8c0",
   "host": "0x6f3e39a0"
  },
  "0x6f3f9640": {
   "handle": "0x6fbe7014",
   "tag": ".?AVCAbilityBaseBuild@@",
   "sha256": "8b24f22ec24c263560b2a0a4512411f056e58dec5850e336c8b4e18452714e32",
   "host": "0x6f3e39c0"
  },
  "0x6f3f9650": {
   "handle": "0x6fbe7700",
   "tag": ".?AVCAbilityBaseSell@@",
   "sha256": "8fde4a1edfa0be8ab8d54a3483d718ad6b1ec0d08959416f6b5739190d98b50e",
   "host": "0x6f3e39e0"
  },
  "0x6f3f9660": {
   "handle": "0x6fbe702c",
   "tag": ".?AVCAbilityBlightGrowth@@",
   "sha256": "595358277e036dc22b186185a10878e8627f633afc381d2d47b555691261086a",
   "host": "0x6f3e3a00"
  },
  "0x6f3f9670": {
   "handle": "0x6fbe7044",
   "tag": ".?AVCAbilityBlightPlacement@@",
   "sha256": "888ab663f5508f766bab8774b0fb7d5258d1ca4e7a95a2d56b5b62f483771d93",
   "host": "0x6f3e3a20"
  },
  "0x6f3f9680": {
   "handle": "0x6fbe705c",
   "tag": ".?AVCAbilityBlightRegen@@",
   "sha256": "2af6c0362d52f595858cfb2a146ea76a34ef6baae371c62bac29ea43943186d1",
   "host": "0x6f3e3a40"
  },
  "0x6f3f9690": {
   "handle": "0x6fbe7074",
   "tag": ".?AVCAbilityBuildInProgress@@",
   "sha256": "e5ea5145c38f55550f66f89dc7881a7ea3f08c226bf9ef2792bd5bceeaedb6e8",
   "host": "0x6f3e3a60"
  },
  "0x6f3f96a0": {
   "handle": "0x6fbe7108",
   "tag": ".?AVCAbilityBurrowDetector@@",
   "sha256": "e33d15ee5379099bc37089a475cb0475b97f2b745fb025236754e295d1457656",
   "host": "0x6f3e3a80"
  },
  "0x6f3f96b0": {
   "handle": "0x6fbe708c",
   "tag": ".?AVCAbilityButton@@",
   "sha256": "eb4acd6d3003fd7499c6ca4a1e1ecc6598dc4cc6c3b773b428dabb06e7bb5670",
   "host": "0x6f3e3aa0"
  },
  "0x6f3f96c0": {
   "handle": "0x6fbe70a4",
   "tag": ".?AVCAbilityClosestTargetSpell@@",
   "sha256": "f4320dc2e2a4eed6a4e0cf39fc06e8d6dd8a1335add2d98373762c7b216e8fd6",
   "host": "0x6f3e3ac0"
  },
  "0x6f3f96d0": {
   "handle": "0x6fbe72f8",
   "tag": ".?AVCAbilityDarkSummoning@@",
   "sha256": "849a156f77f1670de66c3397317d045bc54029af4e8c40442ef6477be61487b7",
   "host": "0x6f3e3ae0"
  },
  "0x6f3f96e0": {
   "handle": "0x6fbe7168",
   "tag": ".?AVCAbilityDetectAoe@@",
   "sha256": "f21e3757af1c90bda37422f7bedc9802d39c426e8a870831a0229599bf26c698",
   "host": "0x6f3e3b00"
  },
  "0x6f3f96f0": {
   "handle": "0x6fbe70f0",
   "tag": ".?AVCAbilityDetector@@",
   "sha256": "a5c9d9255a32f84dc639045c7e790ed0d4dea0e0c777a99543db20695c42b2d1",
   "host": "0x6f3e3b20"
  },
  "0x6f3f9700": {
   "handle": "0x6fbe7180",
   "tag": ".?AVCAbilityFarSight@@",
   "sha256": "398705c0745afd8a642bb398c8f1c54c3c55f508cf116e4db0b958ae3974305a",
   "host": "0x6f3e3b40"
  },
  "0x6f3f9710": {
   "handle": "0x6fbe7138",
   "tag": ".?AVCAbilityGyroVision@@",
   "sha256": "37c874402ff010362682e7b0c45a90cd3bd58fe1992e615f048dda4df37b2d22",
   "host": "0x6f3e3b60"
  },
  "0x6f3f9720": {
   "handle": "0x6fbe7258",
   "tag": ".?AVCAbilityHarvest@@",
   "sha256": "fa73f92094cd72450ca2d59a8fb5832ee9dbad557bb979b9ab70d70a2d5a016f",
   "host": "0x6f3e3b80"
  },
  "0x6f3f9730": {
   "handle": "0x6fbe7210",
   "tag": ".?AVCAbilityHarvestBase@@",
   "sha256": "7336898df71b7d58fba751c1dd19087e48f66737413e362709fddb01244f1647",
   "host": "0x6f3e3ba0"
  },
  "0x6f3f9740": {
   "handle": "0x6fbe7240",
   "tag": ".?AVCAbilityHarvestLumber@@",
   "sha256": "508b9a05a6081734acf33202939759bd98ea58cc3f58eca712679b46bf512725",
   "host": "0x6f3e3bc0"
  },
  "0x6f3f9750": {
   "handle": "0x6fbe7228",
   "tag": ".?AVCAbilityHarvestReturn@@",
   "sha256": "07364d0b0c792e112f43572ff47af27348693e2c4fd952327729a35a9b777206",
   "host": "0x6f3e3be0"
  },
  "0x6f3f9760": {
   "handle": "0x6fbe7298",
   "tag": ".?AVCAbilityInProgress@@",
   "sha256": "1eaf25527d21d84fd9504a21764cc4e24b559a4a46752c0a7c80726f6b30d81c",
   "host": "0x6f3e3c00"
  },
  "0x6f3f9770": {
   "handle": "0x6fbe72b0",
   "tag": ".?AVCAbilityInterfaced@@",
   "sha256": "57cfa2454cb1d3d82502858ccc8b5ee00050b58f5fc7b9badd3ff802fe7f1945",
   "host": "0x6f3e3c20"
  },
  "0x6f3f9780": {
   "handle": "0x6fbe7198",
   "tag": ".?AVCAbilityItemDetectAoe@@",
   "sha256": "7a4de76fcf130bddb54779767c0e919d3e087e50e498e95108defc0dd2775931",
   "host": "0x6f3e3c40"
  },
  "0x6f3f9790": {
   "handle": "0x6fbe71f8",
   "tag": ".?AVCAbilityItemDetectByBuff@@",
   "sha256": "b48c1aa28da96d162287e2d799bb8b53e08c96ed3a722f79565dff935ca99ef7",
   "host": "0x6f3e3c60"
  },
  "0x6f3f97a0": {
   "handle": "0x6fbe7328",
   "tag": ".?AVCAbilityItemRecall@@",
   "sha256": "284652ea884ffbbc31ff76e5d70e078379affbab7cb99d0bec83c50b2e1d342b",
   "host": "0x6f3e3c80"
  },
  "0x6f3f97b0": {
   "handle": "0x6fbe71e0",
   "tag": ".?AVCAbilityItemRevealMap@@",
   "sha256": "1291c7b34a02017ba9e225704729bf6b10ec1f5e11f051469046ad412b4cc632",
   "host": "0x6f3e3ca0"
  },
  "0x6f3f97c0": {
   "handle": "0x6fbe7340",
   "tag": ".?AVCAbilityItemTeleport@@",
   "sha256": "7bb00f1a8383ad4a9fac069c8baccdb306fd2ac98c32d7739d2adafb1786358e",
   "host": "0x6f3e3cc0"
  },
  "0x6f3f97d0": {
   "handle": "0x6fbe7358",
   "tag": ".?AVCAbilityItemTownPortal@@",
   "sha256": "7c888e1bf0501a467a4b77bee9537ef996da9ac29df86f4aafced1ef4d19ebef",
   "host": "0x6f3e3ce0"
  },
  "0x6f3f97e0": {
   "handle": "0x6fbe7150",
   "tag": ".?AVCAbilityMagicSentry@@",
   "sha256": "3092335297d1f2cedc16b1c259658f37e414d18f4a09a8418641d6332f03c3f0",
   "host": "0x6f3e3d00"
  },
  "0x6f3f97f0": {
   "handle": "0x6fbe7778",
   "tag": ".?AVCAbilityMakeItem@@",
   "sha256": "74e0a83100b2ed47d1d365c51f87840a4b36c5d0ce00adafa8b2306d3c240ccd",
   "host": "0x6f3e3d20"
  },
  "0x6f3f9800": {
   "handle": "0x6fbe72e0",
   "tag": ".?AVCAbilityMassTeleport@@",
   "sha256": "251c51fd0766f896ffe163f07f14f0a2bdff81281f1dcd332aef8b431777d9c8",
   "host": "0x6f3e3d40"
  },
  "0x6f3f9810": {
   "handle": "0x6fbe738c",
   "tag": ".?AVCAbilityNeutral@@",
   "sha256": "9f074f438e5e6c334c06e2f6b3994b30a0936862b9a8285bdbd039eb6bf96e78",
   "host": "0x6f3e3d60"
  },
  "0x6f3f9820": {
   "handle": "0x6fbe71b0",
   "tag": ".?AVCAbilityNeutralDetectAoe@@",
   "sha256": "b8ab106c5c6b3f50e123782ec85bf3e7f2b84e7108be97002b0935385a2fd564",
   "host": "0x6f3e3d80"
  },
  "0x6f3f9830": {
   "handle": "0x6fbe73ec",
   "tag": ".?AVCAbilityNeutralG2L@@",
   "sha256": "f479e86513dd0c6059d8921e72e72969792665150cd00d8f1392eb27735627d6",
   "host": "0x6f3e3da0"
  },
  "0x6f3f9840": {
   "handle": "0x6fbe73a4",
   "tag": ".?AVCAbilityNeutralInteract@@",
   "sha256": "4e9b374345ddbc8d7c0b99bfd2ed21c18b42d47761b3a5f63e83703f97ecbf25",
   "host": "0x6f3e3dc0"
  },
  "0x6f3f9850": {
   "handle": "0x6fbe7404",
   "tag": ".?AVCAbilityNeutralL2G@@",
   "sha256": "bdf541db89696dbf524ff513cc15a6bbc4d60ce8d152482822e894732a562f91",
   "host": "0x6f3e3de0"
  },
  "0x6f3f9860": {
   "handle": "0x6fbe6fe0",
   "tag": ".?AVCAbilityNeutralRegen@@",
   "sha256": "7a983eff5bcc4739d6eb8594e6a35182199aa6a59d0a593e3b781cc7016c2850",
   "host": "0x6f3e3e00"
  },
  "0x6f3f9870": {
   "handle": "0x6fbe6fb0",
   "tag": ".?AVCAbilityNeutralRegenLife@@",
   "sha256": "7d2c71ca3d3e9cb38a1a0dcfc73031f59440b67987f4d5971a3e76951c9f103b",
   "host": "0x6f3e3e20"
  },
  "0x6f3f9880": {
   "handle": "0x6fbe6fc8",
   "tag": ".?AVCAbilityNeutralRegenMana@@",
   "sha256": "e60215bf03d805b60f1dd19c52fa2afab01fbd8cc10d3dca99e8b7e78e2079a6",
   "host": "0x6f3e3e40"
  },
  "0x6f3f9890": {
   "handle": "0x6fbe73d4",
   "tag": ".?AVCAbilityNeutralSpell@@",
   "sha256": "d67c24b065a3dc49f86e8be5bb66ee16cc1e0d7c92e2a2cdf2a259bab2e664ec",
   "host": "0x6f3e3e60"
  },
  "0x6f3f98a0": {
   "handle": "0x6fbe71c8",
   "tag": ".?AVCAbilityNeutralSpies@@",
   "sha256": "e78ccffd0095c599423dbe4e652e6d42950193c50dc84d3bcfd4c8c838db59ba",
   "host": "0x6f3e3e80"
  },
  "0x6f3f98b0": {
   "handle": "0x6fbe7420",
   "tag": ".?AVCAbilityOnFire@@",
   "sha256": "f41abe4688543bb5626490b987e150a42d80b7499d4aec2459f9e72ac051aba3",
   "host": "0x6f3e3ea0"
  },
  "0x6f3f98c0": {
   "handle": "0x6fbe7438",
   "tag": ".?AVCAbilityOnFireHuman@@",
   "sha256": "07ba0fa030b1ce21e32030e0e5e88ce859d4cb6685e21956cf57e629ef7646ff",
   "host": "0x6f3e3ec0"
  },
  "0x6f3f98d0": {
   "handle": "0x6fbe7468",
   "tag": ".?AVCAbilityOnFireNightElf@@",
   "sha256": "e1ad5a21d382ff549a9e1cfacf80ac152b0336d4f64a1a97b5908ad6d3912f79",
   "host": "0x6f3e3ee0"
  },
  "0x6f3f98e0": {
   "handle": "0x6fbe7450",
   "tag": ".?AVCAbilityOnFireOrc@@",
   "sha256": "31a3c116211e6cd73eca19aac35123e1cb1ba076abdb9873b75598c294080efc",
   "host": "0x6f3e3f00"
  },
  "0x6f3f98f0": {
   "handle": "0x6fbe7480",
   "tag": ".?AVCAbilityOnFireUndead@@",
   "sha256": "c6b2f711a9002e4a5d7d84a3deaa345a22accea82c863d779640d7f86ea0dd59",
   "host": "0x6f3e3f20"
  },
  "0x6f3f9900": {
   "handle": "0x6fbe7790",
   "tag": ".?AVCAbilityPurchaseItem@@",
   "sha256": "c66fe2dc978f83977c786ddce9ec3c82c258aa749e34925617152eb29ac149ee",
   "host": "0x6f3e3f40"
  },
  "0x6f3f9910": {
   "handle": "0x6fbe75e8",
   "tag": ".?AVCAbilityQueue@@",
   "sha256": "5e3f174b617d7de98e8b93976c7c5479e42d969c67ecc3cc8d9cbf0417d53148",
   "host": "0x6f3e3f60"
  },
  "0x6f3f9920": {
   "handle": "0x6fbe7618",
   "tag": ".?AVCAbilityRally@@",
   "sha256": "5b3b8d58f5c3d140716cb9b166f101b1531aab151e0c6fab9cebd08aefec1062",
   "host": "0x6f3e3f80"
  },
  "0x6f3f9930": {
   "handle": "0x6fbe7648",
   "tag": ".?AVCAbilityRenew@@",
   "sha256": "a897d643c53d071a8caa0a8e096708c4590a7c0518e1a7c335967a4d44c7a4a3",
   "host": "0x6f3e3fa0"
  },
  "0x6f3f9940": {
   "handle": "0x6fbe7630",
   "tag": ".?AVCAbilityRepair@@",
   "sha256": "e3848b8deda0eb5783f639602d6ca0e1f043d8639dc3ca86cff1731b5281a7ed",
   "host": "0x6f3e3fc0"
  },
  "0x6f3f9950": {
   "handle": "0x6fbe7680",
   "tag": ".?AVCAbilityResearch@@",
   "sha256": "354a697fb68b2af5bf1f5a479a38706c429e1211afddef11c6223e86a9a208ab",
   "host": "0x6f3e3fe0"
  },
  "0x6f3f9960": {
   "handle": "0x6fbe7660",
   "tag": ".?AVCAbilityRestoration@@",
   "sha256": "c125c3d4f2b0f989c97b343975188360a04b6c323b66ae936d47bed0b9546e87",
   "host": "0x6f3e4000"
  },
  "0x6f3f9970": {
   "handle": "0x6fbe7698",
   "tag": ".?AVCAbilityRevive@@",
   "sha256": "db62200e4fc7417a2b58c9add92ac1feb9b68b06b2fb1fef05c8138b076fd950",
   "host": "0x6f3e4020"
  },
  "0x6f3f9980": {
   "handle": "0x6fbe76d0",
   "tag": ".?AVCAbilityRoot@@",
   "sha256": "0734d7eb5f21e9bc8d0fa4d47aeb7bd618c6d5336f8305d813b68522fcb01558",
   "host": "0x6f3e4040"
  },
  "0x6f3f9990": {
   "handle": "0x6fbe7748",
   "tag": ".?AVCAbilitySellItem@@",
   "sha256": "5b72e3dadc675aa6cc4297d619836dbb75a69fcc58f9f154f266f3513d655551",
   "host": "0x6f3e4060"
  },
  "0x6f3f99a0": {
   "handle": "0x6fbe7760",
   "tag": ".?AVCAbilitySellItemDynamic@@",
   "sha256": "be8854197a62dbf751e4034b1ee1364e605f24af01b8720765cf0155126d2cf3",
   "host": "0x6f3e4080"
  },
  "0x6f3f99b0": {
   "handle": "0x6fbe7718",
   "tag": ".?AVCAbilitySellUnit@@",
   "sha256": "abf96afc290471e7db2ea81884ba7bd4d19a53e946f739ca387889c9dc8fd55d",
   "host": "0x6f3e40a0"
  },
  "0x6f3f99c0": {
   "handle": "0x6fbe7730",
   "tag": ".?AVCAbilitySellUnitDynamic@@",
   "sha256": "3ea9a79407016c4725e476e5183d489255507e6b4994b7f565d336d35932674a",
   "host": "0x6f3e40c0"
  },
  "0x6f3f99d0": {
   "handle": "0x6fbe77ac",
   "tag": ".?AVCAbilitySimpleSpell@@",
   "sha256": "9c91493e01116fb1cb3af05985ba9facc6bb2d72c04bcbf5cd920222adf549a8",
   "host": "0x6f3e40e0"
  },
  "0x6f3f99e0": {
   "handle": "0x6fbe77c4",
   "tag": ".?AVCAbilitySpell@@",
   "sha256": "74bd2efc79615ef5f9ff3161c6afc184b9b13681a54e367c74277c71cdd2470b",
   "host": "0x6f3e4100"
  },
  "0x6f3f99f0": {
   "handle": "0x6fbe76e8",
   "tag": ".?AVCAbilityTreeOfLife@@",
   "sha256": "fd091fae613b9370257e5933082a0922fe37bbc4026d033718f31da65788365d",
   "host": "0x6f3e4120"
  },
  "0x6f3f9a00": {
   "handle": "0x6fbe7120",
   "tag": ".?AVCAbilityTrueSight@@",
   "sha256": "5575e580c85eaa5415f85de1e0b4011347ccdd6c5c3a2627a4690ef7bf56079e",
   "host": "0x6f3e4140"
  },
  "0x6f3f9a10": {
   "handle": "0x6fbe7370",
   "tag": ".?AVCAbilityWarp@@",
   "sha256": "deadad679f85585f06176fc7be8290315c1f79e140f2b40fe6a4fbc5235f396e",
   "host": "0x6f3e4160"
  },
  "0x6f3f9a20": {
   "handle": "0x6fbe70d8",
   "tag": ".?AVCBaseEffectDetector@@",
   "sha256": "cf3b28e4ac30f32227341ed15ff565f4be6e128bdba9173243247d2f1acc6c18",
   "host": "0x6f3e4180"
  },
  "0x6f3f9a30": {
   "handle": "0x6fbe6f50",
   "tag": ".?AVCBuffAuraBlightRegen@@",
   "sha256": "830f14ea50024716d616aa5f09c2c357549f64d38d8e5c07b64786d613c86c6c",
   "host": "0x6f3e41a0"
  },
  "0x6f3f9a40": {
   "handle": "0x6fbe6f20",
   "tag": ".?AVCBuffAuraRegenLife@@",
   "sha256": "cda6b787373c59240a1e18dd7bf86bea468736b910d93f4fb10da2ff6faff10a",
   "host": "0x6f3e41c0"
  },
  "0x6f3f9a50": {
   "handle": "0x6fbe6f38",
   "tag": ".?AVCBuffAuraRegenMana@@",
   "sha256": "a52b72ca17b5cf4e8141ae98463ad5c112729b8dcb03fd6a0f91c80766b035bc",
   "host": "0x6f3e41e0"
  },
  "0x6f3f9a60": {
   "handle": "0x6fbe72c8",
   "tag": ".?AVCBuffTeleportReveal@@",
   "sha256": "117189e819a9f4a97d49cbfbec92247f282d6ff0e4e78159a33f2a18b2663b62",
   "host": "0x6f3e4200"
  },
  "0x6f3f9a70": {
   "handle": "0x6fbe70c0",
   "tag": ".?AVCMaskDetect@@",
   "sha256": "5a7f6c9017243c750ac6a45468e4c33b20ad64f1545b0cf1fa7d3ad0d35ecb70",
   "host": "0x6f3e4220"
  },
  "0x6f3f9a80": {
   "handle": "0x6fbe7310",
   "tag": ".?AVCMissileDarkSummoning@@",
   "sha256": "42efcd9f2d70acfac1770a224452a02f097dffe493d19b556423f0dc1b6f4964",
   "host": "0x6f3e4240"
  },
  "0x6f3f9a90": {
   "handle": "0x6fbe7498",
   "tag": ".?AVCOnFireBase@@",
   "sha256": "8a0763695d2a968ac040ce90a66ea89b64a99eb363d7119f0fdf65d77bf8e4df",
   "host": "0x6f3e4260"
  },
  "0x6f3f9aa0": {
   "handle": "0x6fbe74e0",
   "tag": ".?AVCOnFireHumanLrg@@",
   "sha256": "6e00fd8a340cdcf4b27d180bb1cd9ee5b953e50eca69d7325145025aaa5bfaef",
   "host": "0x6f3e4280"
  },
  "0x6f3f9ab0": {
   "handle": "0x6fbe74c8",
   "tag": ".?AVCOnFireHumanMed@@",
   "sha256": "d9fffa4c8bf47ab5816f2aa6a9dd00ce3c374b9acce976c49092c404bdc41321",
   "host": "0x6f3e42a0"
  },
  "0x6f3f9ac0": {
   "handle": "0x6fbe74b0",
   "tag": ".?AVCOnFireHumanSml@@",
   "sha256": "bb1215cf4c52a1b5681170c2d69a99d435aad7926fa4c187710b730c86f31673",
   "host": "0x6f3e42c0"
  },
  "0x6f3f9ad0": {
   "handle": "0x6fbe7570",
   "tag": ".?AVCOnFireNightElfLrg@@",
   "sha256": "e3594775f3e9683feb297d3cc199341f8a7cc5d5e373760dce03ef86f6aa4dfa",
   "host": "0x6f3e42e0"
  },
  "0x6f3f9ae0": {
   "handle": "0x6fbe7558",
   "tag": ".?AVCOnFireNightElfMed@@",
   "sha256": "d3457ae9848788760f52954db40f462834094a41fc5694e4d850e1b20a520222",
   "host": "0x6f3e4300"
  },
  "0x6f3f9af0": {
   "handle": "0x6fbe7540",
   "tag": ".?AVCOnFireNightElfSml@@",
   "sha256": "6b9e35cc816ca9b12f5e0ae13aa511f482a565c6ef4e026801d2f5be89ebc10f",
   "host": "0x6f3e4320"
  },
  "0x6f3f9b00": {
   "handle": "0x6fbe7528",
   "tag": ".?AVCOnFireOrcLrg@@",
   "sha256": "7e9237de2331646cb2f424a000b5db61e595bedaf33bdfb0035bb504edb68433",
   "host": "0x6f3e4340"
  },
  "0x6f3f9b10": {
   "handle": "0x6fbe7510",
   "tag": ".?AVCOnFireOrcMed@@",
   "sha256": "47a2ff01d464a53d9488236b205db2eef4ae13992fbcdb76be0550c80e34278e",
   "host": "0x6f3e4360"
  },
  "0x6f3f9b20": {
   "handle": "0x6fbe74f8",
   "tag": ".?AVCOnFireOrcSml@@",
   "sha256": "a815338e119b4e693900f274fe3cfb203c8d2e42079630db7cf66ccda4d3ec05",
   "host": "0x6f3e4380"
  },
  "0x6f3f9b30": {
   "handle": "0x6fbe75b8",
   "tag": ".?AVCOnFireUndeadLrg@@",
   "sha256": "baa2fa8f038faee7bc0f4250d70c1ab24e1e9a87bb85dc5a07ac501122bfb08e",
   "host": "0x6f3e43a0"
  },
  "0x6f3f9b40": {
   "handle": "0x6fbe75a0",
   "tag": ".?AVCOnFireUndeadMed@@",
   "sha256": "6f6bbce58d60e4d55a06480a5f052a744769d5901b6f295a6d70022b3aa0dc83",
   "host": "0x6f3e43c0"
  },
  "0x6f3f9b50": {
   "handle": "0x6fbe7588",
   "tag": ".?AVCOnFireUndeadSml@@",
   "sha256": "85c1bc694d7ac9aa4df8b5008082ae373f8168d099e9e9439b9843b0c6ebe7b9",
   "host": "0x6f3e43e0"
  },
  "0x6f3f9b60": {
   "handle": "0x6fbe77dc",
   "tag": ".?AVCPower@@",
   "sha256": "c7aaa5cf0bfe388f965d40b225feb927fb24b7c4a5561f26d0bb81ae739a0680",
   "host": "0x6f3e4400"
  },
  "0x6f3f9b70": {
   "handle": "0x6fbe7600",
   "tag": ".?AVCRallyPoint@@",
   "sha256": "c1764d0ce11bdd06202782f8b907839e0fe27b3a5af1915126e3d7473a53a47b",
   "host": "0x6f3e4420"
  },
  "0x6f472d80": {
   "handle": "0x6fbe7988",
   "tag": ".?AVCEffectBlight@@",
   "sha256": "169eb1a262ceea71a452474fefae9201ec9918e64c7f3f145b1e76a623b80411",
   "host": "0x6f472a90"
  },
  "0x6f47b6c0": {
   "handle": "0x6fbe79c0",
   "tag": ".?AVCAbilityAttack@@",
   "sha256": "1a6dca642bafcf2def292bb9759f298c4790d2c70bb25ee12ef9deb6d9dcf865",
   "host": "0x6f479b60"
  },
  "0x6f47b6d0": {
   "handle": "0x6fbe79a8",
   "tag": ".?AVCSplashData@@",
   "sha256": "94b07cbc11bdde2d0aa23d71f99fdcc0e2328d72b7537bb52076b3b50430895d",
   "host": "0x6f479b80"
  },
  "0x6f4b9e10": {
   "handle": "0x6fbe7fe4",
   "tag": ".?AVAcolyteRingSlot@@",
   "sha256": "1f70757c734ebdae0ce68154a475486e2f82f7ac7c95ed3adeb3818ba9105479",
   "host": "0x6f4a43f0"
  },
  "0x6f4b9e20": {
   "handle": "0x6fbe7a5c",
   "tag": ".?AVCAbilityAcidBomb@@",
   "sha256": "af9d7c6168e77968d1a5297ff20a6ac89d7fa5d7d1976a55926c626536857e2d",
   "host": "0x6f4a4410"
  },
  "0x6f4b9e30": {
   "handle": "0x6fbe7b7c",
   "tag": ".?AVCAbilityAncestralSpirit@@",
   "sha256": "cb260349dc7f6b30b19743a3562154bc1c21daba0c3e44fd743d159c5e1f59ed",
   "host": "0x6f4a4430"
  },
  "0x6f4b9e40": {
   "handle": "0x6fbe7b34",
   "tag": ".?AVCAbilityAnimateDead@@",
   "sha256": "122afbea6f8622d3efae7b6d334f170e5146ed80ead1c78e9adb66be0cad909d",
   "host": "0x6f4a4450"
  },
  "0x6f4b9e50": {
   "handle": "0x6fbe7c54",
   "tag": ".?AVCAbilityAuraBrilliance@@",
   "sha256": "43f819cc0f7bb1eee31f7bc6a4d4e70a890d0e7f02d39bf883dffbaaeb390564",
   "host": "0x6f4a4470"
  },
  "0x6f4b9e60": {
   "handle": "0x6fbe7c84",
   "tag": ".?AVCAbilityAuraCommand@@",
   "sha256": "113e5a59a28497f1440a7982a77a88ca791198827655a8bc95ff9ecbfd01fd21",
   "host": "0x6f4a4490"
  },
  "0x6f4b9e70": {
   "handle": "0x6fbe7d2c",
   "tag": ".?AVCAbilityAuraDevotion@@",
   "sha256": "2f47faa7a1533148a228c08faa2f6d52aa9178f7636d251b004b8c6a7cfeb147",
   "host": "0x6f4a44b0"
  },
  "0x6f4b9e80": {
   "handle": "0x6fbe7d44",
   "tag": ".?AVCAbilityAuraEndurance@@",
   "sha256": "da17b96daade9e74a735381499fbdb218f9822f220e18e11d3f0e62530923321",
   "host": "0x6f4a44d0"
  },
  "0x6f4b9e90": {
   "handle": "0x6fbe7cb4",
   "tag": ".?AVCAbilityAuraKotoBeast@@",
   "sha256": "cdcc2c5311807104686954d777cfa507e2bedde00accc9e0d2070a2de7edbe27",
   "host": "0x6f4a44f0"
  },
  "0x6f4b9ea0": {
   "handle": "0x6fbe7da4",
   "tag": ".?AVCAbilityAuraPlague@@",
   "sha256": "c300dda5f97a6371d6f65f6d455d22ee3bf20078d8475f9eb52949e6e4d22464",
   "host": "0x6f4a4510"
  },
  "0x6f4b9eb0": {
   "handle": "0x6fbe7d74",
   "tag": ".?AVCAbilityAuraSlow@@",
   "sha256": "4f11a04600c7470ba75f3c2753ea0ac001705fbed7b1001cd854ce9675d23056",
   "host": "0x6f4a4530"
  },
  "0x6f4b9ec0": {
   "handle": "0x6fbe7cfc",
   "tag": ".?AVCAbilityAuraSpell@@",
   "sha256": "f1479dbc9bd730b3b9c76bb637f0967cde9bbcb615dd637a599273a56cda9452",
   "host": "0x6f4a4550"
  },
  "0x6f4b9ed0": {
   "handle": "0x6fbe7e04",
   "tag": ".?AVCAbilityAuraThorns@@",
   "sha256": "8ea649ec554d4c3babdad851b07e30ae22829e8556fb31eda4754449ca347f2a",
   "host": "0x6f4a4570"
  },
  "0x6f4b9ee0": {
   "handle": "0x6fbe7ce4",
   "tag": ".?AVCAbilityAuraTrueshot@@",
   "sha256": "8e6872b7b25335b41f346aaa3ec49833fc5ad24cc4308e5da20d50f1be5f05e8",
   "host": "0x6f4a4590"
  },
  "0x6f4b9ef0": {
   "handle": "0x6fbe7e34",
   "tag": ".?AVCAbilityAuraUnholy@@",
   "sha256": "3790cb6e917b672b801b3a2f04ce83fedbdf8c019c53cdf9feb65c10b1b45e17",
   "host": "0x6f4a45b0"
  },
  "0x6f4b9f00": {
   "handle": "0x6fbe7e64",
   "tag": ".?AVCAbilityAuraVampiric@@",
   "sha256": "282871aa527a82a4839799bc3bfef6357972e96a966c166f7379c067c55076e0",
   "host": "0x6f4a45d0"
  },
  "0x6f4b9f10": {
   "handle": "0x6fbe7e94",
   "tag": ".?AVCAbilityAvatar@@",
   "sha256": "b8a4429c869cf89e2d74fbde918bd4f215c03647b585f5e2dd79e8017563c40c",
   "host": "0x6f4a45f0"
  },
  "0x6f4b9f20": {
   "handle": "0x6fbe7ec4",
   "tag": ".?AVCAbilityBanish@@",
   "sha256": "c6993eae0b5f0c512922521ea63217bebc515e64e4e1e7a3f990208c1bcab181",
   "host": "0x6f4a4610"
  },
  "0x6f4b9f30": {
   "handle": "0x6fbe7ef4",
   "tag": ".?AVCAbilityBarkskin@@",
   "sha256": "bfda3caee4c62599345687c9d3145dff35654218a6f66db0354bb407528a8c7f",
   "host": "0x6f4a4630"
  },
  "0x6f4b9f40": {
   "handle": "0x6fbe7f0c",
   "tag": ".?AVCAbilityBash@@",
   "sha256": "07384020aacdb2052ff978976a98a0858953d54fb52399bd3f36af191d57fe1c",
   "host": "0x6f4a4650"
  },
  "0x6f4b9f50": {
   "handle": "0x6fbe8254",
   "tag": ".?AVCAbilityBattlestations@@",
   "sha256": "ccd5ff237503d6b3cd06a1696041c18b475119699bacdf71f094a930cc6a0bfe",
   "host": "0x6f4a4670"
  },
  "0x6f4b9f60": {
   "handle": "0x6fbe7f24",
   "tag": ".?AVCAbilityBearForm@@",
   "sha256": "ea419a6622d3679c4dd7bd63a93b04a097fcd3e4482975b05a5ca7f6463dd5f1",
   "host": "0x6f4a4690"
  },
  "0x6f4b9f70": {
   "handle": "0x6fbe7f54",
   "tag": ".?AVCAbilityBerserkerRage@@",
   "sha256": "f1cb9b68207566dc168a4ba2ee310fd9ffd0b0e9733b10efd558db1c18da0bec",
   "host": "0x6f4a46b0"
  },
  "0x6f4b9f80": {
   "handle": "0x6fbe7fb4",
   "tag": ".?AVCAbilityBlackArrow@@",
   "sha256": "ae7af40e349563f2e8a21fdaa338548d7dbaa3a015bd44fae49bc71110d5b991",
   "host": "0x6f4a46d0"
  },
  "0x6f4b9f90": {
   "handle": "0x6fbe7fcc",
   "tag": ".?AVCAbilityBlackArrowSpell@@",
   "sha256": "25f98b7c5671f1f97cda8d2bc2ec1050326733b91899e98fb0cd4b267295eb7b",
   "host": "0x6f4a46f0"
  },
  "0x6f4b9fa0": {
   "handle": "0x6fbe8014",
   "tag": ".?AVCAbilityBlightedGoldMine@@",
   "sha256": "22765a8cc8fb0398fc4e1fdfccf8ab691acc23b5f99faaa0c1fe3e3ed9c65911",
   "host": "0x6f4a4710"
  },
  "0x6f4b9fb0": {
   "handle": "0x6fbe802c",
   "tag": ".?AVCAbilityBlink@@",
   "sha256": "4940eefb45c6d29d64d4ab301364651810690b36fd6ac06e07bb9b7b2bd2ba53",
   "host": "0x6f4a4730"
  },
  "0x6f4b9fc0": {
   "handle": "0x6fbe80b8",
   "tag": ".?AVCAbilityBlizzard@@",
   "sha256": "6f590b3bf9d5d532a4693a41e7d60ed46bbd48ae664890320b13c0219efc05c7",
   "host": "0x6f4a4750"
  },
  "0x6f4b9fd0": {
   "handle": "0x6fbe8148",
   "tag": ".?AVCAbilityBloodlust@@",
   "sha256": "c9381259872c3cfe1366d265434118db0d7fdcd0389f7272d6447cd6eed60be8",
   "host": "0x6f4a4770"
  },
  "0x6f4b9fe0": {
   "handle": "0x6fbe81dc",
   "tag": ".?AVCAbilityBreathOfFire@@",
   "sha256": "f2b487519ac5d745ab8f692b40d18b3d813bc81145bd299dc863383bfe982235",
   "host": "0x6f4a4790"
  },
  "0x6f4b9ff0": {
   "handle": "0x6fbe8224",
   "tag": ".?AVCAbilityBreathOfFrost@@",
   "sha256": "f05aca46d22c604b7bc924f3f1cfbd8eb42552c7dff0d0a8f72da688117428e2",
   "host": "0x6f4a47b0"
  },
  "0x6f4ba000": {
   "handle": "0x6fbe823c",
   "tag": ".?AVCAbilityBunker@@",
   "sha256": "4df76314cc6254905e2c3802f0710723f5abe25eb33f55bb976e946c148f9333",
   "host": "0x6f4a47d0"
  },
  "0x6f4ba010": {
   "handle": "0x6fbe8284",
   "tag": ".?AVCAbilityBurrow@@",
   "sha256": "d48f339978d6492e4e2dc6e39e5536bbbfc3b9508612174f4a5c1e093b070406",
   "host": "0x6f4a47f0"
  },
  "0x6f4ba020": {
   "handle": "0x6fbe82b4",
   "tag": ".?AVCAbilityCannibalize@@",
   "sha256": "18ab03060e5f7e09d6384ad240e1ce822549aaeea597c2e9426645ac57622a93",
   "host": "0x6f4a4810"
  },
  "0x6f4ba030": {
   "handle": "0x6fbe82e4",
   "tag": ".?AVCAbilityChainLightning@@",
   "sha256": "ef4866bc518ef55ef5fc6cf94fce71c6cff5616576df99588ebb6fd2cb3d6d49",
   "host": "0x6f4a4830"
  },
  "0x6f4ba040": {
   "handle": "0x6fbe7c24",
   "tag": ".?AVCAbilityChannel@@",
   "sha256": "bf9cf8d8723e29b5d68d01cd51d24b5475368d3641c179ebc93165f3be08ebb3",
   "host": "0x6f4a4850"
  },
  "0x6f4ba050": {
   "handle": "0x6fbe832c",
   "tag": ".?AVCAbilityChaos@@",
   "sha256": "2ba6ec332e45e86ca5a1950802278423ecb4476327f21dc43d66cf4044cb44b2",
   "host": "0x6f4a4870"
  },
  "0x6f4ba060": {
   "handle": "0x6fbe8314",
   "tag": ".?AVCAbilityChaosBase@@",
   "sha256": "ae46199b2ced1922da23e2ea027a82377a669576819bb19bdae903e9801bc142",
   "host": "0x6f4a4890"
  },
  "0x6f4ba070": {
   "handle": "0x6fbe8344",
   "tag": ".?AVCAbilityChaosCargoLoad@@",
   "sha256": "69977f6e31a90d9b4a159c8bc3482c492eb5ed42184ed548470dbd5e6c05d433",
   "host": "0x6f4a48b0"
  },
  "0x6f4ba080": {
   "handle": "0x6fbe83ec",
   "tag": ".?AVCAbilityCharm@@",
   "sha256": "db90aa576edcf53d3d0dc6c137eb28e60bafc1a329525f519ef6e7afe8e3dd6e",
   "host": "0x6f4a48d0"
  },
  "0x6f4ba090": {
   "handle": "0x6fbe7aa4",
   "tag": ".?AVCAbilityChemicalRage@@",
   "sha256": "456524da42f2973aeded97d092d5709d8bbb4aa3558b9977d9f0789e39b728a4",
   "host": "0x6f4a48f0"
  },
  "0x6f4ba0a0": {
   "handle": "0x6fbe8434",
   "tag": ".?AVCAbilityCleavingAttack@@",
   "sha256": "735611531edaf2ac6c3a4eb4a69a2c0cc180e84eb2152e68e692c5d251998cac",
   "host": "0x6f4a4910"
  },
  "0x6f4ba0b0": {
   "handle": "0x6fbe847c",
   "tag": ".?AVCAbilityCloudOfFog@@",
   "sha256": "314a1f3c17acde5485d69666f5efbadfb2b0465457a6554c145a5104df91d46d",
   "host": "0x6f4a4930"
  },
  "0x6f4ba0c0": {
   "handle": "0x6fbe85a0",
   "tag": ".?AVCAbilityColdArrows@@",
   "sha256": "f34dc3e9619fe2d99cbce693d3fbb76009f5339449100b48a24774daeedd461b",
   "host": "0x6f4a4950"
  },
  "0x6f4ba0d0": {
   "handle": "0x6fbe8404",
   "tag": ".?AVCAbilityControlMagic@@",
   "sha256": "6703ffa70659d9ac83ceae74651ae9cb7fd35c720c6710a3abd89bbea6ec625c",
   "host": "0x6f4a4970"
  },
  "0x6f4ba0e0": {
   "handle": "0x6fbe85b8",
   "tag": ".?AVCAbilityCouple@@",
   "sha256": "4c6bbdb71a28c960927ef6858261715e8294250b2ebb37c21daa879318ae404e",
   "host": "0x6f4a4990"
  },
  "0x6f4ba0f0": {
   "handle": "0x6fbe85d0",
   "tag": ".?AVCAbilityCoupleArcher@@",
   "sha256": "416e71f114d829f33868bc769fde679e68a341fd20f7dab6d05bebe7100d6fd6",
   "host": "0x6f4a49b0"
  },
  "0x6f4ba100": {
   "handle": "0x6fbe85e8",
   "tag": ".?AVCAbilityCoupleHippogryph@@",
   "sha256": "f1a15ce2b75e91423a366e5b50ca6379bc643d6f8c6e241e316d62969a5afdd3",
   "host": "0x6f4a49d0"
  },
  "0x6f4ba110": {
   "handle": "0x6fbe8600",
   "tag": ".?AVCAbilityCoupleInstant@@",
   "sha256": "93ae44a03742f3ecc285321b071f2b27927d45413ccd3362d432412f254d6493",
   "host": "0x6f4a49f0"
  },
  "0x6f4ba120": {
   "handle": "0x6fbe7b4c",
   "tag": ".?AVCAbilityCreepAnimateDead@@",
   "sha256": "1b6d595ae31d574ede77d1e882230e2634027f1da7a230b3c6fc826b4f3bad31",
   "host": "0x6f4a4a10"
  },
  "0x6f4ba130": {
   "handle": "0x6fbe8648",
   "tag": ".?AVCAbilityCripple@@",
   "sha256": "b5584688b218f5084c03209030c6d609c3b991f0161f89bd0a9a103098260f1e",
   "host": "0x6f4a4a30"
  },
  "0x6f4ba140": {
   "handle": "0x6fbe8660",
   "tag": ".?AVCAbilityCriticalStrike@@",
   "sha256": "9c3ab71e54b7bbf5f5348a151599943560378bfd9040ed246cd9c57ed5959cce",
   "host": "0x6f4a4a50"
  },
  "0x6f4ba150": {
   "handle": "0x6fbe86f0",
   "tag": ".?AVCAbilityCyclone@@",
   "sha256": "6cd4759947ada42a4df2f3e4a6743f129bfe1af73efaff16845b450f8c10b844",
   "host": "0x6f4a4a70"
  },
  "0x6f4ba160": {
   "handle": "0x6fbe7bc4",
   "tag": ".?AVCAbilityDarkPortal@@",
   "sha256": "e4099863744eb07268c27988fc3e3262f4cef7d0d03ec3ea84105c6181f5e26a",
   "host": "0x6f4a4a90"
  },
  "0x6f4ba170": {
   "handle": "0x6fbe8618",
   "tag": ".?AVCAbilityDecouple@@",
   "sha256": "6a04f64ebe0d30f1d78a01e729b70b1a825ab09a40f9893ad02ae95b4cdc9adf",
   "host": "0x6f4a4ab0"
  },
  "0x6f4ba180": {
   "handle": "0x6fbe86a8",
   "tag": ".?AVCAbilityDrunkenBrawler@@",
   "sha256": "108881f4f01f77fe228b1ed70ba925abec4f807cde3a76e979ee586708011e6a",
   "host": "0x6f4a4ad0"
  },
  "0x6f4ba190": {
   "handle": "0x6fbe7bdc",
   "tag": ".?AVCAbilityFingerOfDeath@@",
   "sha256": "8411edc8feb9bce2aa7a9c17cd923ece95143994b3684c89ecc48f541b8298be",
   "host": "0x6f4a4af0"
  },
  "0x6f4ba1a0": {
   "handle": "0x6fbe8178",
   "tag": ".?AVCAbilityFrenzy@@",
   "sha256": "d97ba828503085b36d622897629fc943f81ac905f8b3b2bbfabe13dad4b99e7b",
   "host": "0x6f4a4b10"
  },
  "0x6f4ba1b0": {
   "handle": "0x6fbe7a14",
   "tag": ".?AVCAbilityHealingSpray@@",
   "sha256": "8ece9157b331f99eaca8d5cffa3bfd54e0cbb224dbf50fd7dd4a1b8e6bf27aa5",
   "host": "0x6f4a4b30"
  },
  "0x6f4ba1c0": {
   "handle": "0x6fbe7b64",
   "tag": ".?AVCAbilityItemAnimateDead@@",
   "sha256": "0b09fcb2b7449536a19f3d76a8bfd9f9664caf77d73d04782ee36ac94844e9c6",
   "host": "0x6f4a4b50"
  },
  "0x6f4ba1d0": {
   "handle": "0x6fbe83d4",
   "tag": ".?AVCAbilityItemCommand@@",
   "sha256": "28ee11f8772ce96513d6fc8bd642a2a3ee84804102b0ec3fc0a357872b7a7cda",
   "host": "0x6f4a4b70"
  },
  "0x6f4ba1e0": {
   "handle": "0x6fbe7ffc",
   "tag": ".?AVCAbilityPossessedGoldMine@@",
   "sha256": "d850328c6d231a14c1316f25758e69c2ddd2685dfac7f8947d852d87fb508fd8",
   "host": "0x6f4a4b90"
  },
  "0x6f4ba1f0": {
   "handle": "0x6fbe838c",
   "tag": ".?AVCAbilityPossession@@",
   "sha256": "eca86d89f1fb912509c8d09b10701c79445044fc0c7e4f6a70390892ee28406a",
   "host": "0x6f4a4bb0"
  },
  "0x6f4ba200": {
   "handle": "0x6fbe83a4",
   "tag": ".?AVCAbilityPossessionTwo@@",
   "sha256": "484437c82b16be24e7a8ca787e8f626e769d1a4cbf9d993cac952df219bd9ff6",
   "host": "0x6f4a4bd0"
  },
  "0x6f4ba210": {
   "handle": "0x6fbe7bf4",
   "tag": ".?AVCAbilityRainOfChaos@@",
   "sha256": "43f246121cdbb69f9dd25e36b03c945319c3dded6fee9caf53e7686629fa477a",
   "host": "0x6f4a4bf0"
  },
  "0x6f4ba220": {
   "handle": "0x6fbe8118",
   "tag": ".?AVCAbilityRainOfFire@@",
   "sha256": "d6e89144a7cb15b33915680ac063bfee3f60dcf51df459b72832572509eb7f63",
   "host": "0x6f4a4c10"
  },
  "0x6f4ba230": {
   "handle": "0x6fbe7bac",
   "tag": ".?AVCAbilitySoulPreservation@@",
   "sha256": "371d52a1dfc577b43629f1f72a4316521d5556c25809e7119de9aff0e87fb5e1",
   "host": "0x6f4a4c30"
  },
  "0x6f4ba240": {
   "handle": "0x6fbe826c",
   "tag": ".?AVCAbilityStandDown@@",
   "sha256": "7f941d978d9ae107e6aee3c5146e236344c76a1c051ec966a8a98110be675a9d",
   "host": "0x6f4a4c50"
  },
  "0x6f4ba250": {
   "handle": "0x6fbe829c",
   "tag": ".?AVCAbilitySubmerge@@",
   "sha256": "2fbcbdf8edc1355975695766da26fda134378d0b33bf97e8ce6be92676126577",
   "host": "0x6f4a4c70"
  },
  "0x6f4ba260": {
   "handle": "0x6fbe7ad4",
   "tag": ".?AVCAbilityTransmute@@",
   "sha256": "f57228a41d4375d8713e1a1440a6e91b47401735eac2ac721887be7d22f38754",
   "host": "0x6f4a4c90"
  },
  "0x6f4ba270": {
   "handle": "0x6fbe8130",
   "tag": ".?AVCAnimScaler@@",
   "sha256": "5f4f117d422c4cac605129ad0844a9b3858be605484183f75b3469be1a288948",
   "host": "0x6f4a4cb0"
  },
  "0x6f4ba280": {
   "handle": "0x6fbe7a8c",
   "tag": ".?AVCBuffAcidBomb@@",
   "sha256": "5b4abe9b1b376a24b48c53f4142bafcced9744f87163efa2d0d08b7e9fdce90d",
   "host": "0x6f4a4cd0"
  },
  "0x6f4ba290": {
   "handle": "0x6fbe7b1c",
   "tag": ".?AVCBuffAnimateDead@@",
   "sha256": "c7b61349b6576c7cdd32ac0207ecb95d00689e14b50928a9b58c32003b48be5d",
   "host": "0x6f4a4cf0"
  },
  "0x6f4ba2a0": {
   "handle": "0x6fbe7c3c",
   "tag": ".?AVCBuffAuraBrilliance@@",
   "sha256": "7e0d82a8a98ed948445582729408d0ad44f17636631e9b1b4cdd1532e17e6fb7",
   "host": "0x6f4a4d10"
  },
  "0x6f4ba2b0": {
   "handle": "0x6fbe7c6c",
   "tag": ".?AVCBuffAuraCommand@@",
   "sha256": "ffd3ed5bddf299a55bf191599ff5f23d3b379649b8c74542e70c0147c40f7e95",
   "host": "0x6f4a4d30"
  },
  "0x6f4ba2c0": {
   "handle": "0x6fbe7d14",
   "tag": ".?AVCBuffAuraDevotion@@",
   "sha256": "a47ad7294b13c7b9766b44d0ecdbca7df44967d7eff2eaac2c799260dfa0f38c",
   "host": "0x6f4a4d50"
  },
  "0x6f4ba2d0": {
   "handle": "0x6fbe7d5c",
   "tag": ".?AVCBuffAuraEndurance@@",
   "sha256": "3d4271f1ab5e8903da48fec56a818e6d29587dcd02017aa25fdbaa9b2910c39f",
   "host": "0x6f4a4d70"
  },
  "0x6f4ba2e0": {
   "handle": "0x6fbe7c9c",
   "tag": ".?AVCBuffAuraKotoBeast@@",
   "sha256": "4107cd38f12b3024bdf7294af0a98b0cb7cbd8c716f6a5a7ed0f8a1dde072c8d",
   "host": "0x6f4a4d90"
  },
  "0x6f4ba2f0": {
   "handle": "0x6fbe7dbc",
   "tag": ".?AVCBuffAuraPlague@@",
   "sha256": "f23c32ab9021675996c51e034728e949e5db4bd176e53fdcdb21f62a80d58144",
   "host": "0x6f4a4db0"
  },
  "0x6f4ba300": {
   "handle": "0x6fbe7d8c",
   "tag": ".?AVCBuffAuraSlow@@",
   "sha256": "46458373c9f5c51aaf62f29b960fdcd08b7e9ba230bfe6e7fdd6e4b75949068e",
   "host": "0x6f4a4dd0"
  },
  "0x6f4ba310": {
   "handle": "0x6fbe7dec",
   "tag": ".?AVCBuffAuraThorns@@",
   "sha256": "12f2eb7c527bb1fdfa4bae048c051fd22ed37077f5b36eb5e3a7a7b951555cca",
   "host": "0x6f4a4df0"
  },
  "0x6f4ba320": {
   "handle": "0x6fbe7ccc",
   "tag": ".?AVCBuffAuraTrueshot@@",
   "sha256": "b39dc24b7c0976de12c3d6efb8d4bfc2eac56da8c6c7621dd29f043ce3d5f9b5",
   "host": "0x6f4a4e10"
  },
  "0x6f4ba330": {
   "handle": "0x6fbe7e1c",
   "tag": ".?AVCBuffAuraUnholy@@",
   "sha256": "fe0c355ef1d1f91257741ec0f8a47a3383a2ef4ce0c4ad54f3b3f3c38347fbfa",
   "host": "0x6f4a4e30"
  },
  "0x6f4ba340": {
   "handle": "0x6fbe7e4c",
   "tag": ".?AVCBuffAuraVampiric@@",
   "sha256": "6416a5bce7e19013a7d5e47ce5d9e76d7d9e9a8e8f59edc493df5692bb850400",
   "host": "0x6f4a4e50"
  },
  "0x6f4ba350": {
   "handle": "0x6fbe7e7c",
   "tag": ".?AVCBuffAvatar@@",
   "sha256": "dd81b74dd3be5a14cfc91f0ccdeb4472d160a1ac490322a41717bbb4094d4207",
   "host": "0x6f4a4e70"
  },
  "0x6f4ba360": {
   "handle": "0x6fbe7eac",
   "tag": ".?AVCBuffBanish@@",
   "sha256": "635d86a7c526545cfd62d4e79782bb39725d21c1279ec7b3771bea8c8ada66b7",
   "host": "0x6f4a4e90"
  },
  "0x6f4ba370": {
   "handle": "0x6fbe7edc",
   "tag": ".?AVCBuffBarkskin@@",
   "sha256": "28feec446811781a587db3e84987d9e205f3433fbebb58218a6eadb31b3d0bb8",
   "host": "0x6f4a4eb0"
  },
  "0x6f4ba380": {
   "handle": "0x6fbe7f3c",
   "tag": ".?AVCBuffBerserkerRage@@",
   "sha256": "71dc6c31ea40d40af872be68ccc138420c01a3261f62d5395e99f74ae8d0acbe",
   "host": "0x6f4a4ed0"
  },
  "0x6f4ba390": {
   "handle": "0x6fbe7f84",
   "tag": ".?AVCBuffBlackArrow@@",
   "sha256": "e5b369c20a26f4f99e41ccb3053c9ab53bd17eee3a3a63992c45c6950a9cf05b",
   "host": "0x6f4a4ef0"
  },
  "0x6f4ba3a0": {
   "handle": "0x6fbe80a0",
   "tag": ".?AVCBuffBlizzard@@",
   "sha256": "2c6d9db4c3d7b288ed2dc2e73de75a9820dcfbc4905868f5b474eff23fc1831e",
   "host": "0x6f4a4f10"
  },
  "0x6f4ba3b0": {
   "handle": "0x6fbe8088",
   "tag": ".?AVCBuffBlizzardAoe@@",
   "sha256": "5911eba529279c1da677399c33a61d6416ed03faadd39af9d011d044ad5038a9",
   "host": "0x6f4a4f30"
  },
  "0x6f4ba3c0": {
   "handle": "0x6fbe8160",
   "tag": ".?AVCBuffBloodlust@@",
   "sha256": "54099831dc18a7353c5a6208f0840ab6ab483ac65d53f7a55e08ea093b96ffbc",
   "host": "0x6f4a4f50"
  },
  "0x6f4ba3d0": {
   "handle": "0x6fbe81c4",
   "tag": ".?AVCBuffBreathOfFire@@",
   "sha256": "57ffc3320302a11e82d3b9290b08f2aec4a7137e0e810aa8ca1f1e6fe53e77c2",
   "host": "0x6f4a4f70"
  },
  "0x6f4ba3e0": {
   "handle": "0x6fbe820c",
   "tag": ".?AVCBuffBreathOfFrost@@",
   "sha256": "d535ed8a89fc525a49c91e577b2bc0b35c4cc67ae35cb17321387f981ec862fa",
   "host": "0x6f4a4f90"
  },
  "0x6f4ba3f0": {
   "handle": "0x6fbe7abc",
   "tag": ".?AVCBuffChemicalRage@@",
   "sha256": "dd32247947c646e1cd7b9226d89428b6a8208b05025a9e0a3fe941210ba334db",
   "host": "0x6f4a4fb0"
  },
  "0x6f4ba400": {
   "handle": "0x6fbe844c",
   "tag": ".?AVCBuffCloudOfFog@@",
   "sha256": "0372bfe72e3d3662847748b42c8035cd17da1a9aed5bb36e196980dfd1b77e2b",
   "host": "0x6f4a4fd0"
  },
  "0x6f4ba410": {
   "handle": "0x6fbe8528",
   "tag": ".?AVCBuffColdArrow@@",
   "sha256": "647559fdaa3416f36f6bb8cb2be35a91efddcd33a6bb4a10d2e957fa0dc59f9e",
   "host": "0x6f4a4ff0"
  },
  "0x6f4ba420": {
   "handle": "0x6fbe8540",
   "tag": ".?AVCBuffColdArrowStackDoT@@",
   "sha256": "f38a63bfa21eac99fdc8270f54dd878336f13163153362c0e6cb387c8b32a2f8",
   "host": "0x6f4a5010"
  },
  "0x6f4ba430": {
   "handle": "0x6fbe8558",
   "tag": ".?AVCBuffColdArrowStackInfo@@",
   "sha256": "c1d10a301aa3d637c1f79a8c3529712d49a6dd5e81ae73893ffc44f0340ba5e0",
   "host": "0x6f4a5030"
  },
  "0x6f4ba440": {
   "handle": "0x6fbe841c",
   "tag": ".?AVCBuffControlMagic@@",
   "sha256": "4c593e4464cdbcbafd986c941083363d120d86b64c400279d12ff32a9e7e0e1d",
   "host": "0x6f4a5050"
  },
  "0x6f4ba450": {
   "handle": "0x6fbe8630",
   "tag": ".?AVCBuffCripple@@",
   "sha256": "5863c0ab4c6e5c86e7d11ce212e6d9e900f83c5c608c4705d41fd4f87288a59a",
   "host": "0x6f4a5070"
  },
  "0x6f4ba460": {
   "handle": "0x6fbe86c0",
   "tag": ".?AVCBuffCyclone@@",
   "sha256": "6f7acca2d42e7d93e9a6ea4fb0b4cdd4807cfbef892c10d2f3695d9b3d59529f",
   "host": "0x6f4a5090"
  },
  "0x6f4ba470": {
   "handle": "0x6fbe86d8",
   "tag": ".?AVCBuffCycloneTwo@@",
   "sha256": "033c9dd21941f42226d06cc662bb6455f4f64e5a2efba5bb06fe72618e518172",
   "host": "0x6f4a50b0"
  },
  "0x6f4ba480": {
   "handle": "0x6fbe7f6c",
   "tag": ".?AVCBuffDarkMinion@@",
   "sha256": "f49f57cbd19bd38f725a060323226355a941d0ece84389a25fba641739fa54ce",
   "host": "0x6f4a50d0"
  },
  "0x6f4ba490": {
   "handle": "0x6fbe84b0",
   "tag": ".?AVCBuffFreeze@@",
   "sha256": "b71844658c7330eb6ba29b80834ed96a64605a0f9da285aa7116da0fdacecf5d",
   "host": "0x6f4a50f0"
  },
  "0x6f4ba4a0": {
   "handle": "0x6fbe8190",
   "tag": ".?AVCBuffFrenzy@@",
   "sha256": "344de46b0302f4f195a76de7888af18823d396b5695d9f8a07c3047e9e400e03",
   "host": "0x6f4a5110"
  },
  "0x6f4ba4b0": {
   "handle": "0x6fbe8498",
   "tag": ".?AVCBuffFrost@@",
   "sha256": "2a2791eb1050059bffc873632b0d5419d19ddbd6c1398a582d279c2f47266f19",
   "host": "0x6f4a5130"
  },
  "0x6f4ba4c0": {
   "handle": "0x6fbe7a44",
   "tag": ".?AVCBuffHealingSpray@@",
   "sha256": "b06b34c527a0cf35affdc1d4f58891c96905ab2661afca04f7e145a6f3a9f852",
   "host": "0x6f4a5150"
  },
  "0x6f4ba4d0": {
   "handle": "0x6fbe7dd4",
   "tag": ".?AVCBuffPlagueWard@@",
   "sha256": "1139f8a495d6de73194e4ae26dc3963520d98f1936990fbdd8ce5ae889c60b2c",
   "host": "0x6f4a5170"
  },
  "0x6f4ba4e0": {
   "handle": "0x6fbe835c",
   "tag": ".?AVCBuffPossession@@",
   "sha256": "31cf623915f40929f5422a1e064e698408506450015d3abc7fdb684a9d3ab216",
   "host": "0x6f4a5190"
  },
  "0x6f4ba4f0": {
   "handle": "0x6fbe8374",
   "tag": ".?AVCBuffPossessionCaster@@",
   "sha256": "911bf42902b2e304243a6e85381da9201a3e35ac7973b3ca40ab7759f3a57211",
   "host": "0x6f4a51b0"
  },
  "0x6f4ba500": {
   "handle": "0x6fbe8100",
   "tag": ".?AVCBuffRainOfFire@@",
   "sha256": "a609adead1357a1d1afb9303873ff955892818966dd46b13f6485df822f37111",
   "host": "0x6f4a51d0"
  },
  "0x6f4ba510": {
   "handle": "0x6fbe80e8",
   "tag": ".?AVCBuffRainOfFireAoe@@",
   "sha256": "cf5d5e7bf271ddac46b578b4d9f8618f48b308e88c2a1796e3f34a5d07b652d1",
   "host": "0x6f4a51f0"
  },
  "0x6f4ba520": {
   "handle": "0x6fbe7b94",
   "tag": ".?AVCBuffSoulPreservation@@",
   "sha256": "b1877ee90c6dfa6dc901ea19c97b349b48b3cee60ac0f0e2d1bfaa4333e62280",
   "host": "0x6f4a5210"
  },
  "0x6f4ba530": {
   "handle": "0x6fbe7b04",
   "tag": ".?AVCBuffTransmute@@",
   "sha256": "99c2a40d70c3266e55d459f28c1f2650ad1832f35afd46a8e0710034e7a6200c",
   "host": "0x6f4a5230"
  },
  "0x6f4ba540": {
   "handle": "0x6fbe8070",
   "tag": ".?AVCEffectBlizzard@@",
   "sha256": "8a120532fd47f07313b7b27eca4ad60362de1b8a680a5e09f8040515258cf46a",
   "host": "0x6f4a5250"
  },
  "0x6f4ba550": {
   "handle": "0x6fbe82fc",
   "tag": ".?AVCEffectChainLightning@@",
   "sha256": "8f9da6121c792815acecdb5d9096293f37884ded0ab87497efc331302c183875",
   "host": "0x6f4a5270"
  },
  "0x6f4ba560": {
   "handle": "0x6fbe8464",
   "tag": ".?AVCEffectCloudOfFog@@",
   "sha256": "ecbae9f24e60c9b65da1c8160be9d0a12f88769867341dffb2f8c22a897bb7ca",
   "host": "0x6f4a5290"
  },
  "0x6f4ba570": {
   "handle": "0x6fbe7a2c",
   "tag": ".?AVCEffectHealingSpray@@",
   "sha256": "6d0ecfbe897f21633e3df6cc6b4268b6f596b3fa558dd4652fc4b68e22c6eb54",
   "host": "0x6f4a52b0"
  },
  "0x6f4ba580": {
   "handle": "0x6fbe7c0c",
   "tag": ".?AVCEffectRainOfChaos@@",
   "sha256": "3693ebb2bad0e4238b4d6c725dc12488a385c953e3c53e04731218f4f39110aa",
   "host": "0x6f4a52d0"
  },
  "0x6f4ba590": {
   "handle": "0x6fbe80d0",
   "tag": ".?AVCEffectRainOfFire@@",
   "sha256": "8025575b6ae47af22dbc4cf99cbee11e5f852b24d2601aacc7d7e5d74a7ebaa4",
   "host": "0x6f4a52f0"
  },
  "0x6f4ba5a0": {
   "handle": "0x6fbe7a74",
   "tag": ".?AVCMissileAcidBomb@@",
   "sha256": "ec812e4853b01170926154868af5a114a4a272e14c7c3ad0321911a8e790ad4d",
   "host": "0x6f4a5310"
  },
  "0x6f4ba5b0": {
   "handle": "0x6fbe7f9c",
   "tag": ".?AVCMissileBlackArrow@@",
   "sha256": "b6accb07867da8959850677cc0c8462104eba88b90e9155a298286168ec174db",
   "host": "0x6f4a5330"
  },
  "0x6f4ba5c0": {
   "handle": "0x6fbe81ac",
   "tag": ".?AVCMissileBreathOfFire@@",
   "sha256": "8150176aca0825f3ddc1301f2a3e65f9240bf0d0cfe2737aeb3fd713dfc62c05",
   "host": "0x6f4a5350"
  },
  "0x6f4ba5d0": {
   "handle": "0x6fbe81f4",
   "tag": ".?AVCMissileBreathOfFrost@@",
   "sha256": "ce4e9a60a337165d048a2db8c64b666b275ad4191cfe3aa8105721a1290ad120",
   "host": "0x6f4a5370"
  },
  "0x6f4ba5e0": {
   "handle": "0x6fbe82cc",
   "tag": ".?AVCMissileChainLightning@@",
   "sha256": "e431a4c97506702827caee0525f479916eb70fe80c5bdec9c7f50e4625c73039",
   "host": "0x6f4a5390"
  },
  "0x6f4ba5f0": {
   "handle": "0x6fbe8570",
   "tag": ".?AVCMissileColdArrow@@",
   "sha256": "9680c183e623eca13dd97afc5a04e5eb7abad88793b8e30f4bcc16b733914a0e",
   "host": "0x6f4a53b0"
  },
  "0x6f4ba600": {
   "handle": "0x6fbe8588",
   "tag": ".?AVCMissileColdArrowSplash@@",
   "sha256": "38cecf977daee5e935a3945f5490126c633c74cfd90244260998cd8db2bc889a",
   "host": "0x6f4a53d0"
  },
  "0x6f4ba610": {
   "handle": "0x6fbe8678",
   "tag": ".?AVCMissileCriticalStrike@@",
   "sha256": "0e07783f476268327c04a112eb2fcd765b5363b4c79ed62badc3e5b9185751fc",
   "host": "0x6f4a53f0"
  },
  "0x6f4ba620": {
   "handle": "0x6fbe8690",
   "tag": ".?AVCMissileCriticalStrikeSplash@@",
   "sha256": "f2c7ca01659140affbcdfddcd22cbfa6b8b06f7db2e67303a8c05dbdb22c9ed6",
   "host": "0x6f4a5410"
  },
  "0x6f4ba630": {
   "handle": "0x6fbe84f8",
   "tag": ".?AVCMissileFreeze@@",
   "sha256": "090e71ef33d58cced3fcdcd90d7e49347e6c6fb03bc22a6df9126416e8651c18",
   "host": "0x6f4a5430"
  },
  "0x6f4ba640": {
   "handle": "0x6fbe8510",
   "tag": ".?AVCMissileFreezeSplash@@",
   "sha256": "bac28a705aa04c1186e5fc0a849a378bee7c4e8a3c51ac9b5f4a138ad46feef0",
   "host": "0x6f4a5450"
  },
  "0x6f4ba650": {
   "handle": "0x6fbe84c8",
   "tag": ".?AVCMissileFrost@@",
   "sha256": "5fb6d1e92b7491716a10660c813931423588d46de2da584b9ce083cf0ed2ac0e",
   "host": "0x6f4a5470"
  },
  "0x6f4ba660": {
   "handle": "0x6fbe84e0",
   "tag": ".?AVCMissileFrostSplash@@",
   "sha256": "862520947a0b9e48268ece7c4878611971fda1bfa02c9745d47639e37c070f2e",
   "host": "0x6f4a5490"
  },
  "0x6f4ba670": {
   "handle": "0x6fbe83bc",
   "tag": ".?AVCMissilePossession@@",
   "sha256": "98fe0e0aafb973c0d1676eeb8c40d45743088c1a88dd170b8695a6801448984f",
   "host": "0x6f4a54b0"
  },
  "0x6f4ba680": {
   "handle": "0x6fbe7aec",
   "tag": ".?AVCMissileTransmute@@",
   "sha256": "35e38abccd544dc6301cd8db82ec60e785cc10981ac7f769620c010b1e7c7f57",
   "host": "0x6f4a54d0"
  },
  "0x6f4f89a0": {
   "handle": "0x6fbe87c0",
   "tag": ".?AVCAbilityAvengerForm@@",
   "sha256": "e4c8c3309488d956d57874e431bcfa8cbf6727eb1c3d77c80b320c2d90536fc9",
   "host": "0x6f4e83c0"
  },
  "0x6f4f89b0": {
   "handle": "0x6fbe89d4",
   "tag": ".?AVCAbilityBattleRoar@@",
   "sha256": "804d3b140491fd3471f8d62b8452f69d45bdb7266b29a5a1f4224c8f43066f30",
   "host": "0x6f4e83e0"
  },
  "0x6f4f89c0": {
   "handle": "0x6fbe8974",
   "tag": ".?AVCAbilityBounce@@",
   "sha256": "112a7291ed9b9f65b3b86d819ed825ebfeecceacd606680ab0952a3fe049e367",
   "host": "0x6f4e8400"
  },
  "0x6f4f89d0": {
   "handle": "0x6fbe8bb4",
   "tag": ".?AVCAbilityCarrionSwarm@@",
   "sha256": "d0debb4dbb028c4b97f18785152a6bff0c4087b7cb63cee45d628320cd98533c",
   "host": "0x6f4e8420"
  },
  "0x6f4f89e0": {
   "handle": "0x6fbe8808",
   "tag": ".?AVCAbilityCreepReincarnation@@",
   "sha256": "8ab0e6dc32b70c9c06664f324f1136b76d735a30c96ec7a392d0f35260f14c9f",
   "host": "0x6f4e8440"
  },
  "0x6f4f89f0": {
   "handle": "0x6fbe8cc8",
   "tag": ".?AVCAbilityCreepSleep@@",
   "sha256": "18d8a36f4629235dd4db25c5be3d11cd715e347419ac1f6340ffa99270807dcc",
   "host": "0x6f4e8460"
  },
  "0x6f4f8a00": {
   "handle": "0x6fbe8cf8",
   "tag": ".?AVCAbilityDarkConversion@@",
   "sha256": "51759c92b8b2fcd6f95e87fbe71e97db0a623c2334aedac1bb88bfc00f007e2c",
   "host": "0x6f4e8480"
  },
  "0x6f4f8a10": {
   "handle": "0x6fbe8aac",
   "tag": ".?AVCAbilityDeathDamageAoe@@",
   "sha256": "4eba3eee4093d96d34e895aa324d8ad83945a000a87dc386ade05af60d6aaa12",
   "host": "0x6f4e84a0"
  },
  "0x6f4f8a20": {
   "handle": "0x6fbe8b24",
   "tag": ".?AVCAbilityHide@@",
   "sha256": "948e3a64c1289ae685d63d1b305b3bb51c096ee864003d5d7478f4b3944e952e",
   "host": "0x6f4e84c0"
  },
  "0x6f4f8a30": {
   "handle": "0x6fbe8820",
   "tag": ".?AVCAbilityItemReincarnation@@",
   "sha256": "d9455399501b91fb3825b67737bd877fea75b8f7aeb3881e2ce9c49b6f7d7e3c",
   "host": "0x6f4e84e0"
  },
  "0x6f4f8a40": {
   "handle": "0x6fbe8854",
   "tag": ".?AVCAbilityItemRestore@@",
   "sha256": "c78687ccfe92f8800426acc384b8b0589de080ce5e4e56c1fa950318dc21f8fb",
   "host": "0x6f4e8500"
  },
  "0x6f4f8a50": {
   "handle": "0x6fbe886c",
   "tag": ".?AVCAbilityItemRestoreAoe@@",
   "sha256": "6f06bdd6a94e53e12f41d4bd8ff3bfb1ccab93557220157f760adeffca4c3701",
   "host": "0x6f4e8520"
  },
  "0x6f4f8a60": {
   "handle": "0x6fbe892c",
   "tag": ".?AVCAbilityItemResurrection@@",
   "sha256": "e7c253eebff9c9e59ceda2be74ddc013ac765ce1fd207c2230d07bb14ffe0c88",
   "host": "0x6f4e8540"
  },
  "0x6f4f8a70": {
   "handle": "0x6fbe8da0",
   "tag": ".?AVCAbilityItemSpeed@@",
   "sha256": "1e8c1110d3bdf1283090b0bf71772bc39370b49e9394aa670ae3135ca0c3e2ec",
   "host": "0x6f4e8560"
  },
  "0x6f4f8a80": {
   "handle": "0x6fbe8db8",
   "tag": ".?AVCAbilityItemSpeedAoe@@",
   "sha256": "3ccff3c25e475c25b8175a9848b4ac26a2dbf4293d2b79f6f2d7c75ee68f5d48",
   "host": "0x6f4e8580"
  },
  "0x6f4f8a90": {
   "handle": "0x6fbe8f9c",
   "tag": ".?AVCAbilityLeash@@",
   "sha256": "3609752959b37a68a42217b67c88a3689dd2a131666326a834a59d346ac2879f",
   "host": "0x6f4e85a0"
  },
  "0x6f4f8aa0": {
   "handle": "0x6fbe8778",
   "tag": ".?AVCAbilityRangerArrow@@",
   "sha256": "bbedaa7fc85f302e723c8b54048a291b8d70c50b0c89a07f485b259912a9121b",
   "host": "0x6f4e85c0"
  },
  "0x6f4f8ab0": {
   "handle": "0x6fbe8790",
   "tag": ".?AVCAbilityRavenForm@@",
   "sha256": "7fc3d9829a0c60c566362d842280ac4aa064ec2fef7c17da28fa213fcdaea2db",
   "host": "0x6f4e85e0"
  },
  "0x6f4f8ac0": {
   "handle": "0x6fbe87f0",
   "tag": ".?AVCAbilityReincarnation@@",
   "sha256": "ce6d9fc6b77b52f0913847b8470078fe4e0d22a642a7ab98a1771b0ae7d7ae27",
   "host": "0x6f4e8600"
  },
  "0x6f4f8ad0": {
   "handle": "0x6fbe8edc",
   "tag": ".?AVCAbilityReinforce@@",
   "sha256": "be149faa9c32017fcf7749c2d74f1c3a7e387fc87c344082cd0113e1ad500041",
   "host": "0x6f4e8620"
  },
  "0x6f4f8ae0": {
   "handle": "0x6fbe8884",
   "tag": ".?AVCAbilityReplenish@@",
   "sha256": "fb17d6e7d6bb6419f62c01283b1699367bfb19fdc3f066a8f08090a97490fb09",
   "host": "0x6f4e8640"
  },
  "0x6f4f8af0": {
   "handle": "0x6fbe889c",
   "tag": ".?AVCAbilityReplenishLife@@",
   "sha256": "449b5f3478daa2df6203872ea503f5fd1be8d7f131d6563129eaa6a69f5e8b29",
   "host": "0x6f4e8660"
  },
  "0x6f4f8b00": {
   "handle": "0x6fbe88b4",
   "tag": ".?AVCAbilityReplenishMana@@",
   "sha256": "58fbacce00d4e76896b00ae75ec6a621e2bd0449595c20d954f9332c55d3f79d",
   "host": "0x6f4e8680"
  },
  "0x6f4f8b10": {
   "handle": "0x6fbe8838",
   "tag": ".?AVCAbilityRescuable@@",
   "sha256": "94dda1fade53714a32170e109602d08b47c92b2ee014d77451bdada3d2427053",
   "host": "0x6f4e86a0"
  },
  "0x6f4f8b20": {
   "handle": "0x6fbe90ac",
   "tag": ".?AVCAbilityResistantSkin@@",
   "sha256": "68f01bf1e16f2dfb4f5efa738911cb51b884008d5bed5f4351f75f64279b6192",
   "host": "0x6f4e86c0"
  },
  "0x6f4f8b30": {
   "handle": "0x6fbe8914",
   "tag": ".?AVCAbilityResurrection@@",
   "sha256": "da25abcc2477a5cc4dffd96f45a21aaad4e12e4fe45cfdb86928ba73f85441ea",
   "host": "0x6f4e86e0"
  },
  "0x6f4f8b40": {
   "handle": "0x6fbe8944",
   "tag": ".?AVCAbilityReturn@@",
   "sha256": "ad661e0e1b248cd048ed1b57a68dcd2a05bfd7b30986afbc95532fb86f8df732",
   "host": "0x6f4e8700"
  },
  "0x6f4f8b50": {
   "handle": "0x6fbe895c",
   "tag": ".?AVCAbilityRevenge@@",
   "sha256": "8398556b34823ab8b484a10af9cd80c465275039f3d257f9e18fa220d3f3d5ee",
   "host": "0x6f4e8720"
  },
  "0x6f4f8b60": {
   "handle": "0x6fbe89a4",
   "tag": ".?AVCAbilityRoar@@",
   "sha256": "3843f6f1a018d1f29c45c3475fdbbb63dfeef817d8f977836a64e7b3ba848e93",
   "host": "0x6f4e8740"
  },
  "0x6f4f8b70": {
   "handle": "0x6fbe89ec",
   "tag": ".?AVCAbilitySacrifice@@",
   "sha256": "6a43a39cd4b89987d21dc6710ca87c7e3b4c87ec1c193d2e7035743ca2fe1bc1",
   "host": "0x6f4e8760"
  },
  "0x6f4f8b80": {
   "handle": "0x6fbe8a1c",
   "tag": ".?AVCAbilitySacrificeInProgress@@",
   "sha256": "1e200dfb1623ba1a06708a7714b5ebc7558689cd271939daafa508af158e9d52",
   "host": "0x6f4e8780"
  },
  "0x6f4f8b90": {
   "handle": "0x6fbe8a04",
   "tag": ".?AVCAbilitySacrificialLamb@@",
   "sha256": "933acdf967fc9319dc2dba2890b1e13e3b3b7a1861ce3763ddf9263f03b8d5c9",
   "host": "0x6f4e87a0"
  },
  "0x6f4f8ba0": {
   "handle": "0x6fbe8a4c",
   "tag": ".?AVCAbilityScout@@",
   "sha256": "9149810a6d76383015d4d00f9ae45fda0fa69bc2c21bf90e8592ac7ddd51437b",
   "host": "0x6f4e87c0"
  },
  "0x6f4f8bb0": {
   "handle": "0x6fbe8a64",
   "tag": ".?AVCAbilitySelfDestruct@@",
   "sha256": "27aceba53d332d3d6b0f435cd60bc09bf916b9bf09ba05ff1b3f67d40b75e725",
   "host": "0x6f4e87e0"
  },
  "0x6f4f8bc0": {
   "handle": "0x6fbe8ac4",
   "tag": ".?AVCAbilitySentinel@@",
   "sha256": "b448023a049a2a7fc318213f202775ac5d06db4a45b779f23abeb857283cb10b",
   "host": "0x6f4e8800"
  },
  "0x6f4f8bd0": {
   "handle": "0x6fbe8b0c",
   "tag": ".?AVCAbilityShadowMeld@@",
   "sha256": "071dfc3638281ca2531c5eea4ed96bb1efd43e79229ef231578ad8a2a39eba46",
   "host": "0x6f4e8820"
  },
  "0x6f4f8be0": {
   "handle": "0x6fbe8b3c",
   "tag": ".?AVCAbilityShadowStrike@@",
   "sha256": "cd8c68292685104da4dfda206eab0987702744abbe1ca18ce06ec0cbd76acc2f",
   "host": "0x6f4e8840"
  },
  "0x6f4f8bf0": {
   "handle": "0x6fbe8bfc",
   "tag": ".?AVCAbilityShockwave@@",
   "sha256": "4ede37437920e111279ce4419def579e90bfc43a8747d94e4df71820cf9074e9",
   "host": "0x6f4e8860"
  },
  "0x6f4f8c00": {
   "handle": "0x6fbe8c38",
   "tag": ".?AVCAbilitySilence@@",
   "sha256": "4d221dc969598d788a461dafbb9ac0c811aefa0bb203427f3fb13bbd0e4c820a",
   "host": "0x6f4e8880"
  },
  "0x6f4f8c10": {
   "handle": "0x6fbe8c98",
   "tag": ".?AVCAbilitySleep@@",
   "sha256": "4506517ca6a4beec869957c3740312d11b35be196beca81dd122162fbf70c168",
   "host": "0x6f4e88a0"
  },
  "0x6f4f8c20": {
   "handle": "0x6fbe8cb0",
   "tag": ".?AVCAbilitySleepAlways@@",
   "sha256": "92bb840f33f1078325886a7e0ce263c929f52d1d19bd01351a0956023e572e83",
   "host": "0x6f4e88c0"
  },
  "0x6f4f8c30": {
   "handle": "0x6fbe8d28",
   "tag": ".?AVCAbilitySlow@@",
   "sha256": "97a4fef1f4addac82d3a519eef50d4fe60010ff333c66b62a9c89b3b08af9153",
   "host": "0x6f4e88e0"
  },
  "0x6f4f8c40": {
   "handle": "0x6fbe8d40",
   "tag": ".?AVCAbilitySoulTrap@@",
   "sha256": "3341f33e9cf0f2a852a54a57c8192fa4bc5894bfca82f3d6334f06474ba0e7e7",
   "host": "0x6f4e8900"
  },
  "0x6f4f8c50": {
   "handle": "0x6fbe8d70",
   "tag": ".?AVCAbilitySoulTrapped@@",
   "sha256": "d98af5e9123c079f8b0fa71ea7d996d856b39bcd6d0d9ec741a08dff6c69645c",
   "host": "0x6f4e8920"
  },
  "0x6f4f8c60": {
   "handle": "0x6fbe8dd0",
   "tag": ".?AVCAbilitySpellBook@@",
   "sha256": "1cc3ee079793bf7339848f9f27cb54acfdeffa6e962c8f1b1e0e1c700c514522",
   "host": "0x6f4e8940"
  },
  "0x6f4f8c70": {
   "handle": "0x6fbe8de8",
   "tag": ".?AVCAbilitySpellShield@@",
   "sha256": "994f3e2c2758f70e1ab116afda3d2374dac27c7c0efa611e7a97f1bb25fc3977",
   "host": "0x6f4e8960"
  },
  "0x6f4f8c80": {
   "handle": "0x6fbe8e00",
   "tag": ".?AVCAbilitySpellShieldAoe@@",
   "sha256": "40e3e40aed703904a08e128ddb1fa1f54c43199f565bd5814b8cd634e61d00d4",
   "host": "0x6f4e8980"
  },
  "0x6f4f8c90": {
   "handle": "0x6fbe8e30",
   "tag": ".?AVCAbilitySpellSteal@@",
   "sha256": "0ef93403d4fd25f8b54084f35b4d58e1868c74ab1fc4c97eb1371f2023545344",
   "host": "0x6f4e89a0"
  },
  "0x6f4f8ca0": {
   "handle": "0x6fbe8e60",
   "tag": ".?AVCAbilitySphere@@",
   "sha256": "cbab4552c24024209e2d68a3aee7739629f68eb5271ee2c5d49b4600b1483ff5",
   "host": "0x6f4e89c0"
  },
  "0x6f4f8cb0": {
   "handle": "0x6fbe8ea8",
   "tag": ".?AVCAbilitySpiderAttack@@",
   "sha256": "f8eea365037e8b61fe3c19245e1b24310e87c57a32ed40479294b11d077f4b3c",
   "host": "0x6f4e89e0"
  },
  "0x6f4f8cc0": {
   "handle": "0x6fbe8ec4",
   "tag": ".?AVCAbilitySpiked@@",
   "sha256": "59d197f8c932aee9ea658eb8215760d60b7b6f37315ce3ccc90510555f10beee",
   "host": "0x6f4e8a00"
  },
  "0x6f4f8cd0": {
   "handle": "0x6fbe8ef4",
   "tag": ".?AVCAbilitySpiritLink@@",
   "sha256": "6fdc536f7baa41c531a9aa29e0e1f5a1960c14bd96fdbbabb8c79f27b51f0de5",
   "host": "0x6f4e8a20"
  },
  "0x6f4f8ce0": {
   "handle": "0x6fbe8f3c",
   "tag": ".?AVCAbilitySpiritOfVengeance@@",
   "sha256": "92899d8afd6a9536b640ca20326debda2e47f40b492101cff2083640554aa6ad",
   "host": "0x6f4e8a40"
  },
  "0x6f4f8cf0": {
   "handle": "0x6fbe8ffc",
   "tag": ".?AVCAbilitySpiritTroll@@",
   "sha256": "dbc3c93697c5e67d4915c7c9ebe1e5d7864047a54adb4872dfa07c3a8b08f5d8",
   "host": "0x6f4e8a60"
  },
  "0x6f4f8d00": {
   "handle": "0x6fbe8fcc",
   "tag": ".?AVCAbilitySpiritWolf@@",
   "sha256": "d2042c9b718e7fc7dcf2e3554a5095763e5e7824b53ee211ccde7dffd631dcb6",
   "host": "0x6f4e8a80"
  },
  "0x6f4f8d10": {
   "handle": "0x6fbe9044",
   "tag": ".?AVCAbilityStampede@@",
   "sha256": "bb861d1ad693d73c267e627e2f0593e2d0eb0f8da1a958eb91afe22e1f289ea1",
   "host": "0x6f4e8aa0"
  },
  "0x6f4f8d20": {
   "handle": "0x6fbe9078",
   "tag": ".?AVCAbilityStasisTrap@@",
   "sha256": "efd1670f5b469cea845aa485ceadac7eb324dd5551ceff54af341f7c1004ae8f",
   "host": "0x6f4e8ac0"
  },
  "0x6f4f8d30": {
   "handle": "0x6fbe87a8",
   "tag": ".?AVCAbilityStoneForm@@",
   "sha256": "7e12d9629e59d928fbc974b5c31f59d502f5828271dc7b602be5ffc78d76d53a",
   "host": "0x6f4e8ae0"
  },
  "0x6f4f8d40": {
   "handle": "0x6fbe9094",
   "tag": ".?AVCAbilityStoneSkin@@",
   "sha256": "5373cb20182edf09eb35a99f1b8492784c01ed2be758d3408046274203079efc",
   "host": "0x6f4e8b00"
  },
  "0x6f4f8d50": {
   "handle": "0x6fbe8a7c",
   "tag": ".?AVCAbilityUnstableConcoction@@",
   "sha256": "c340a4f59dcd99d99905099a7cebf9f1ec82a06fdaeeb34d6a3999ab8ee850c0",
   "host": "0x6f4e8b20"
  },
  "0x6f4f8d60": {
   "handle": "0x6fbe8f6c",
   "tag": ".?AVCAbilityVengeance@@",
   "sha256": "49998e9b8fbae2080a0de784bbaf65e7c5929678f7a7b1acfc8a749338504eae",
   "host": "0x6f4e8b40"
  },
  "0x6f4f8d70": {
   "handle": "0x6fbe89bc",
   "tag": ".?AVCBuffBattleRoar@@",
   "sha256": "6eb4aca2d67055fe797d4c570c026a79ce60192cd633be64ead537a44037b971",
   "host": "0x6f4e8b60"
  },
  "0x6f4f8d80": {
   "handle": "0x6fbe8b9c",
   "tag": ".?AVCBuffCarrionSwarm@@",
   "sha256": "f3050048edd5ff771adbca218a2c5c04b276d8fa507478450e93911db109e865",
   "host": "0x6f4e8b80"
  },
  "0x6f4f8d90": {
   "handle": "0x6fbe8ce0",
   "tag": ".?AVCBuffDarkConversion@@",
   "sha256": "4e1082b1e8f02e5b4f7396abf3dd7a37ac477bc9d3a9ca9b001673dd4335abc1",
   "host": "0x6f4e8ba0"
  },
  "0x6f4f8da0": {
   "handle": "0x6fbe88cc",
   "tag": ".?AVCBuffReplenish@@",
   "sha256": "39b4b9d886d296ec5aaf480f91cd4de14be71e2d670982df9bd488cef5c8081f",
   "host": "0x6f4e8bc0"
  },
  "0x6f4f8db0": {
   "handle": "0x6fbe88e4",
   "tag": ".?AVCBuffReplenishLife@@",
   "sha256": "cf2e1f0c537104175d875f482fb1e5d67502bec8f3262756598a6a22a9486e01",
   "host": "0x6f4e8be0"
  },
  "0x6f4f8dc0": {
   "handle": "0x6fbe88fc",
   "tag": ".?AVCBuffReplenishMana@@",
   "sha256": "5743c8e9f2404b2229f6fb4c790ed14a5c5d82f094a420d8db0fb9a2db89b98c",
   "host": "0x6f4e8c00"
  },
  "0x6f4f8dd0": {
   "handle": "0x6fbe898c",
   "tag": ".?AVCBuffRoar@@",
   "sha256": "29ec43c90f9de3a3049e5f7ffb982d76699266edfc3117617ea9dbc101c3f75f",
   "host": "0x6f4e8c20"
  },
  "0x6f4f8de0": {
   "handle": "0x6fbe8a34",
   "tag": ".?AVCBuffScout@@",
   "sha256": "af53bd9963cef891641dc9bfaa202c7e5fde496a1a9f4724deef4ac0dcfdbf31",
   "host": "0x6f4e8c40"
  },
  "0x6f4f8df0": {
   "handle": "0x6fbe8b54",
   "tag": ".?AVCBuffShadowStrike@@",
   "sha256": "337fbba28d2b34a9a48d52cc5020f752425c75c583719d887b6904a3bf3f6d50",
   "host": "0x6f4e8c60"
  },
  "0x6f4f8e00": {
   "handle": "0x6fbe8be4",
   "tag": ".?AVCBuffShockwave@@",
   "sha256": "c8f7eaa14e7ba9d91c480a9f480814a8ff1a0911999db11d1358de98ed4cc7e2",
   "host": "0x6f4e8c80"
  },
  "0x6f4f8e10": {
   "handle": "0x6fbe8c20",
   "tag": ".?AVCBuffSilence@@",
   "sha256": "6240c77fc1fc77d0124f5eae4bbf0f75f6c8babe822d2199510be1ea7c91ee6b",
   "host": "0x6f4e8ca0"
  },
  "0x6f4f8e20": {
   "handle": "0x6fbe8c80",
   "tag": ".?AVCBuffSleep@@",
   "sha256": "5f395031a252723a2a2bfb65168aaf175faa135bad7ceec091a5762b166014b3",
   "host": "0x6f4e8cc0"
  },
  "0x6f4f8e30": {
   "handle": "0x6fbe8c68",
   "tag": ".?AVCBuffSleepPause@@",
   "sha256": "9723f93df588d73b81ee41b438f43cd0c19a89c2ec78e39cb0423c31997a365e",
   "host": "0x6f4e8ce0"
  },
  "0x6f4f8e40": {
   "handle": "0x6fbe8c50",
   "tag": ".?AVCBuffSleepStun@@",
   "sha256": "d1edd8425f67d46cb7f9b57bee72a3d46e9690c02e63dc76e472da909ac6481c",
   "host": "0x6f4e8d00"
  },
  "0x6f4f8e50": {
   "handle": "0x6fbe8d10",
   "tag": ".?AVCBuffSlow@@",
   "sha256": "11a8d17ca824d11f474325ee2876ac3b494d31e8958b95d505d50ce1ab9f57d0",
   "host": "0x6f4e8d20"
  },
  "0x6f4f8e60": {
   "handle": "0x6fbe8d58",
   "tag": ".?AVCBuffSoulTrapVision@@",
   "sha256": "5bdcdcd0f25d94fa0bbe658d33a7156f737bbb19b8db5f0c472a301cb43e646f",
   "host": "0x6f4e8d40"
  },
  "0x6f4f8e70": {
   "handle": "0x6fbe8d88",
   "tag": ".?AVCBuffSpeedBonus@@",
   "sha256": "e78409dc47a27b67234953be8184d4a16354658925f0a82bdb7a77cb9d974fc5",
   "host": "0x6f4e8d60"
  },
  "0x6f4f8e80": {
   "handle": "0x6fbe8e18",
   "tag": ".?AVCBuffSpellShield@@",
   "sha256": "5cc729145ed0856a22028a34f13713ba08a45f0cf023a2fa4c3b01986a050453",
   "host": "0x6f4e8d80"
  },
  "0x6f4f8e90": {
   "handle": "0x6fbe8e78",
   "tag": ".?AVCBuffSpiderAttack@@",
   "sha256": "166d3768c28815d326f539fc8d85239fa41a758eb5474bfabc2b710e2949b21e",
   "host": "0x6f4e8da0"
  },
  "0x6f4f8ea0": {
   "handle": "0x6fbe8f24",
   "tag": ".?AVCBuffSpiritLink@@",
   "sha256": "9ee115f37f63eb31c23470b88ad2b2889e0ed7c58dcc227fb768cae278119014",
   "host": "0x6f4e8dc0"
  },
  "0x6f4f8eb0": {
   "handle": "0x6fbe8f54",
   "tag": ".?AVCBuffSpiritOfVengeance@@",
   "sha256": "b36cad7b2e93b8f3df8a99a19644704dfb02a2ba608d58318c1fb1f88fd47724",
   "host": "0x6f4e8de0"
  },
  "0x6f4f8ec0": {
   "handle": "0x6fbe8fe4",
   "tag": ".?AVCBuffSpiritTroll@@",
   "sha256": "55bf0047bb7feaabd4e2339fe508b7185ea96f8fbdd51bd30f8081fcc435a368",
   "host": "0x6f4e8e00"
  },
  "0x6f4f8ed0": {
   "handle": "0x6fbe8fb4",
   "tag": ".?AVCBuffSpiritWolf@@",
   "sha256": "6931ae97870736c231567ed038f5a414ebc60f1f0fb55ee590a42b9fe200c132",
   "host": "0x6f4e8e20"
  },
  "0x6f4f8ee0": {
   "handle": "0x6fbe902c",
   "tag": ".?AVCBuffStampede@@",
   "sha256": "96b53adb8fbd755160ec4fb1b2e1282688b9f21b4e91fc4878709145dbde73a8",
   "host": "0x6f4e8e40"
  },
  "0x6f4f8ef0": {
   "handle": "0x6fbe9060",
   "tag": ".?AVCBuffStasisTrapTrigger@@",
   "sha256": "60de06c609638a9ddf8cb48c6707cbf074d6b47283ad71f88217d8d3831c256e",
   "host": "0x6f4e8e60"
  },
  "0x6f4f8f00": {
   "handle": "0x6fbe8f84",
   "tag": ".?AVCBuffVengeance@@",
   "sha256": "eae66545965ab9e5a28eb2ed4b53b07b2edd104249949e7f52910dad15fabbed",
   "host": "0x6f4e8e80"
  },
  "0x6f4f8f10": {
   "handle": "0x6fbe87d8",
   "tag": ".?AVCEffectReincarnation@@",
   "sha256": "74db86cdc6b41d0200ac613204f61ec6a19b0cf0412ba734a8bacf07da76807f",
   "host": "0x6f4e8ea0"
  },
  "0x6f4f8f20": {
   "handle": "0x6fbe8af4",
   "tag": ".?AVCEffectSentinel@@",
   "sha256": "2ee96c6d129e70760eb4b4b24d48f0761a75630784a9093c6682b0adc924fdd8",
   "host": "0x6f4e8ec0"
  },
  "0x6f4f8f30": {
   "handle": "0x6fbe8b84",
   "tag": ".?AVCMissileCarrionSwarm@@",
   "sha256": "33f9f8abc2011e81a4a09246242f390c52584290d9ccfc12564d349e416d33b4",
   "host": "0x6f4e8ee0"
  },
  "0x6f4f8f40": {
   "handle": "0x6fbe8adc",
   "tag": ".?AVCMissileSentinel@@",
   "sha256": "bd7fce2c42e50d1f0c07effad4dbb06532b8746a432f59fc6c401597d5ca33fe",
   "host": "0x6f4e8f00"
  },
  "0x6f4f8f50": {
   "handle": "0x6fbe8b6c",
   "tag": ".?AVCMissileShadowStrike@@",
   "sha256": "088ad7970b999b28006f58ca9d75f157b5f1683fd2a7780f5a1bff8794ecc9b6",
   "host": "0x6f4e8f20"
  },
  "0x6f4f8f60": {
   "handle": "0x6fbe8bcc",
   "tag": ".?AVCMissileShockwave@@",
   "sha256": "ee9f937293b2c12ddb7616260f2044d03904f988cf2c87f0450ef0351c6feeca",
   "host": "0x6f4e8f40"
  },
  "0x6f4f8f70": {
   "handle": "0x6fbe8e48",
   "tag": ".?AVCMissileSpellSteal@@",
   "sha256": "f3f89daad62b3cad076fdd1fe0815b3fa8917a0adc8955f2adc5b316c2cb01b3",
   "host": "0x6f4e8f60"
  },
  "0x6f4f8f80": {
   "handle": "0x6fbe8e90",
   "tag": ".?AVCMissileSpiderAttack@@",
   "sha256": "53f61cd9b5d52c61d68ff5c7afcc3f4e26376637a340d109c0dd10e3660c48ec",
   "host": "0x6f4e8f80"
  },
  "0x6f4f8f90": {
   "handle": "0x6fbe8f0c",
   "tag": ".?AVCMissileSpiritLink@@",
   "sha256": "2f87865389dbce1aff219ec94afc3e76b832457aac1cb405572feca2bee466d8",
   "host": "0x6f4e8fa0"
  },
  "0x6f4f8fa0": {
   "handle": "0x6fbe9014",
   "tag": ".?AVCMissileStampede@@",
   "sha256": "7317a8b34798116ea66ce570ed3aa268e4ceb9f75e86d9b0d25debffb97c935e",
   "host": "0x6f4e8fc0"
  },
  "0x6f4f8fb0": {
   "handle": "0x6fbe8a94",
   "tag": ".?AVCMissileUnstableConcoction@@",
   "sha256": "c041f05754996c954b102d6a31423623551f6b05784923eb293dfe67cd990737",
   "host": "0x6f4e8fe0"
  },
  "0x6f50b4a0": {
   "handle": "0x6fbe90cc",
   "tag": ".?AVCAbilityHero@@",
   "sha256": "193cc528c756c7e02984400ae373313c8594baeac54da4a66a541e69e79b1060",
   "host": "0x6f50a410"
  },
  "0x6f50b4b0": {
   "handle": "0x6fbe90e4",
   "tag": ".?AVCEffectHeroDissipate@@",
   "sha256": "3a644efcee55ff3211485fb2be3dc9e32cf31d08adce562929d95f30bf61e07d",
   "host": "0x6f50a430"
  },
  "0x6f5120f0": {
   "handle": "0x6fbe92d0",
   "tag": ".?AVCAbilityNotifyDamage@@",
   "sha256": "ae3983750ab0bfdef9f8a8575e4b59fb9e64e6f790303e97cb189e18101d451b",
   "host": "0x6f5101a0"
  },
  "0x6f512100": {
   "handle": "0x6fbe9150",
   "tag": ".?AVCBaseBuffInvulnerable@@",
   "sha256": "997bf491f5444f49a5869fe0ab26169068924d49430b0feed7a9536990d8b348",
   "host": "0x6f5101c0"
  },
  "0x6f512110": {
   "handle": "0x6fbe9118",
   "tag": ".?AVCBonusBase@@",
   "sha256": "f977fb7864eaeb6b4def6aef398a486dfdab6bcba6d931dbbe8ccb121c8e1d7e",
   "host": "0x6f5101e0"
  },
  "0x6f512120": {
   "handle": "0x6fbe9100",
   "tag": ".?AVCBuff@@",
   "sha256": "572cdabf1963b9e474197a439a0835a629d9c8e43632e2ac4e7eae6ad87cc201",
   "host": "0x6f510200"
  },
  "0x6f512130": {
   "handle": "0x6fbe9258",
   "tag": ".?AVCBuffAoe@@",
   "sha256": "c17bbe45800bd175c39482c847c066693c23d58b2d23b836c486d3a3447b24af",
   "host": "0x6f510220"
  },
  "0x6f512140": {
   "handle": "0x6fbe9138",
   "tag": ".?AVCBuffAura@@",
   "sha256": "0bfe0edfb829705c5b1edc2ba4e3032eeb734caf34260fa089b125650c235776",
   "host": "0x6f510240"
  },
  "0x6f512150": {
   "handle": "0x6fbe9168",
   "tag": ".?AVCBuffDetected@@",
   "sha256": "0ad613e76a1951405ad2db65dbceba46366de323842370501e39dd84e65f4c91",
   "host": "0x6f510260"
  },
  "0x6f512160": {
   "handle": "0x6fbe9198",
   "tag": ".?AVCBuffDoT@@",
   "sha256": "08245f84589d1a8abc1b019451c2f1dc559b976354f7c86c5b4ec7c6f6d7ac78",
   "host": "0x6f510280"
  },
  "0x6f512170": {
   "handle": "0x6fbe91b0",
   "tag": ".?AVCBuffLifeDoT@@",
   "sha256": "2f6dc7b4c1414cd6f664c76d823ee53d144c3e959f7063df234fc9ad25f81da5",
   "host": "0x6f5102a0"
  },
  "0x6f512180": {
   "handle": "0x6fbe91c8",
   "tag": ".?AVCBuffManaDrain@@",
   "sha256": "ce90c85dd53e6915d2234d470d849e6c2d1f2dd6abf31e4fab2507d54e7dc718",
   "host": "0x6f5102c0"
  },
  "0x6f512190": {
   "handle": "0x6fbe9210",
   "tag": ".?AVCBuffPause@@",
   "sha256": "1b2c3f2bf91707bc136c5fd5472583c8ebf28ae618cc2b758b90343a54e5ed56",
   "host": "0x6f5102e0"
  },
  "0x6f5121a0": {
   "handle": "0x6fbe9228",
   "tag": ".?AVCBuffProgressBar@@",
   "sha256": "d0b12b97414c3c958fe33bbf0972720ca382217d10ba813212e1759736ae4ace",
   "host": "0x6f510300"
  },
  "0x6f5121b0": {
   "handle": "0x6fbe92a0",
   "tag": ".?AVCBuffPulseReveal@@",
   "sha256": "fa9047b7f3dc9760146fefa2f532c2ade6833d1415482248616b4e8ea1b30cf1",
   "host": "0x6f510320"
  },
  "0x6f5121c0": {
   "handle": "0x6fbe92b8",
   "tag": ".?AVCBuffRangeListener@@",
   "sha256": "a9120ae043335278d640e5de65621c7ff2e29c232f82f85a9bd23a8ee207fc01",
   "host": "0x6f510340"
  },
  "0x6f5121d0": {
   "handle": "0x6fbe9180",
   "tag": ".?AVCBuffSharedVision@@",
   "sha256": "334bd600bfdd7c0dcc1ebf5540dd7dce738dd9076305185641fa0c007992a31c",
   "host": "0x6f510360"
  },
  "0x6f5121e0": {
   "handle": "0x6fbe91e0",
   "tag": ".?AVCBuffSpeed@@",
   "sha256": "225f521dcc1943704b4eb3468fd832f4b3f56c5b69aa1bbe4792a3e661d380ed",
   "host": "0x6f510380"
  },
  "0x6f5121f0": {
   "handle": "0x6fbe9288",
   "tag": ".?AVCBuffStackInfo@@",
   "sha256": "18cddf7b72babe9ad747e7363d94a38a0c23bc5f0d93fbe0e3a0b1119881d9ae",
   "host": "0x6f5103a0"
  },
  "0x6f512200": {
   "handle": "0x6fbe91f8",
   "tag": ".?AVCBuffStun@@",
   "sha256": "8fc79768f3ad9c6201f167ef1150a7f3916de8f8a6abf10ef0303f021044f20c",
   "host": "0x6f5103c0"
  },
  "0x6f512210": {
   "handle": "0x6fbe9270",
   "tag": ".?AVCBuffTarget@@",
   "sha256": "4f3c20173f992388e6edb1922fb853b58bf8e5d0101bc6bdf1ff60e9c689da6c",
   "host": "0x6f5103e0"
  },
  "0x6f512220": {
   "handle": "0x6fbe9240",
   "tag": ".?AVCBuffTimedLife@@",
   "sha256": "09656d07c177f06ec4ec323a882a0e24c6a6c88a79ceb12068ab65e1951d5472",
   "host": "0x6f510400"
  },
  "0x6f53c5c0": {
   "handle": "0x6fbe997c",
   "tag": ".?AVCAbilityAgilityMod@@",
   "sha256": "b44e324a290e101b2128b4d7420eccd925fcdc75fe1e7fdfe8b2bd6d13751261",
   "host": "0x6f52a670"
  },
  "0x6f53c5d0": {
   "handle": "0x6fbe98ec",
   "tag": ".?AVCAbilityAttackBonus@@",
   "sha256": "b7226dc0fdc5cbddbb87f46f95f354374cbe8e4922e6b5868fda383d1f09c99b",
   "host": "0x6f52a690"
  },
  "0x6f53c5e0": {
   "handle": "0x6fbe9ab4",
   "tag": ".?AVCAbilityAttackMod@@",
   "sha256": "2e1a85ce1e2d5011077345f9dd4b90d99cd5aeae951aff8b6df144face447176",
   "host": "0x6f52a6b0"
  },
  "0x6f53c5f0": {
   "handle": "0x6fbe9904",
   "tag": ".?AVCAbilityAttackSpeedBonus@@",
   "sha256": "1c39f7c298f3b8cb4e23205b8b9a6e5171cb7784a68f3e29a96d72522fe1eee6",
   "host": "0x6f52a6d0"
  },
  "0x6f53c600": {
   "handle": "0x6fbe9934",
   "tag": ".?AVCAbilityAttributeBonus@@",
   "sha256": "c0cd582d4a7d0cfc13bf8bed0c15757c64c837c1d6b25105e66da6ff35fd3aa1",
   "host": "0x6f52a6f0"
  },
  "0x6f53c610": {
   "handle": "0x6fbe994c",
   "tag": ".?AVCAbilityAttributeMod@@",
   "sha256": "45fb2b4b3506c0e805047734655ae18c9e618680744f51cf9b73b0c17b639eb4",
   "host": "0x6f52a710"
  },
  "0x6f53c620": {
   "handle": "0x6fbe9964",
   "tag": ".?AVCAbilityAttributeModSkill@@",
   "sha256": "c088742e2f8aee2c0d1cf177bd0d5970d6a797d3e578f40035f6cfd76949a6d3",
   "host": "0x6f52a730"
  },
  "0x6f53c630": {
   "handle": "0x6fbe93f4",
   "tag": ".?AVCAbilityAutoDispelMagic@@",
   "sha256": "a7a44c19f0368ae1f47d4dc5953092829f5874f3bbc67d7da20ffee40f5c5310",
   "host": "0x6f52a750"
  },
  "0x6f53c640": {
   "handle": "0x6fbe92f0",
   "tag": ".?AVCAbilityBuild@@",
   "sha256": "ba4afc5ab67564f31535ed6a05f1cb145b47fd9e542c1644f78072ce482c56e5",
   "host": "0x6f52a770"
  },
  "0x6f53c650": {
   "handle": "0x6fbe946c",
   "tag": ".?AVCAbilityCargoHoldDeath@@",
   "sha256": "d3ba957aa565d8db9435775d3cc63e653a127490841c9e28a41533e187d9adfb",
   "host": "0x6f52a790"
  },
  "0x6f53c660": {
   "handle": "0x6fbe9ce0",
   "tag": ".?AVCAbilityCarrionScarabs@@",
   "sha256": "ad87d1d7899cec22b6c95fc860c0ef5ea2d6076cf6e3ff2f9171ce32b56bc137",
   "host": "0x6f52a7b0"
  },
  "0x6f53c670": {
   "handle": "0x6fbe982c",
   "tag": ".?AVCAbilityCorruptionDamageBonus@@",
   "sha256": "e121c42f6f460bdff8e698ab5ebac8d9e249b042372d8ef7efcd6ebcb6d588d1",
   "host": "0x6f52a7d0"
  },
  "0x6f53c680": {
   "handle": "0x6fbe9694",
   "tag": ".?AVCAbilityDamageBonusBase@@",
   "sha256": "99a3f002e2912c287d5b3d46eb848b172ac30ec957d56356582b9927533125d7",
   "host": "0x6f52a7f0"
  },
  "0x6f53c690": {
   "handle": "0x6fbe96ac",
   "tag": ".?AVCAbilityDamageBonusBaseEx@@",
   "sha256": "c117760918de3d746793344d074379fdb1a267afc5b4e8396fd19a4c61c28519",
   "host": "0x6f52a810"
  },
  "0x6f53c6a0": {
   "handle": "0x6fbe991c",
   "tag": ".?AVCAbilityDefenseBonus@@",
   "sha256": "1ac45e1e068f6e1e3c740140e94e4fb37d15beaf67019f10a3c882704d72c890",
   "host": "0x6f52a830"
  },
  "0x6f53c6b0": {
   "handle": "0x6fbe9424",
   "tag": ".?AVCAbilityDetonate@@",
   "sha256": "2265f37d2c27c202ed963d8bf85b3895d382460bd2d7ccb3957a33f6beff45e9",
   "host": "0x6f52a850"
  },
  "0x6f53c6c0": {
   "handle": "0x6fbe93dc",
   "tag": ".?AVCAbilityDisenchant@@",
   "sha256": "3ae5655e01f9eeb194bbe399af7b3b237c4a41261722bd89a6cb7afc8ea475ae",
   "host": "0x6f52a870"
  },
  "0x6f53c6d0": {
   "handle": "0x6fbe93c4",
   "tag": ".?AVCAbilityDispelMagic@@",
   "sha256": "a844ee463d212e61a55233079eacfe6ddfccb147b64f760f695d90a919d3e4ce",
   "host": "0x6f52a890"
  },
  "0x6f53c6e0": {
   "handle": "0x6fbe94e4",
   "tag": ".?AVCAbilityEntangle@@",
   "sha256": "8a1578f145b2f31babb88aa87aa2b6212ffe5ae3d4096f10844d61908d20acf4",
   "host": "0x6f52a8b0"
  },
  "0x6f53c6f0": {
   "handle": "0x6fbe9514",
   "tag": ".?AVCAbilityEntangleCargo@@",
   "sha256": "1c9b50872dc38212d0b8d0c399f0355d489a981442e03eaca3239443bbef3c61",
   "host": "0x6f52a8d0"
  },
  "0x6f53c700": {
   "handle": "0x6fbe94fc",
   "tag": ".?AVCAbilityEntangledGoldMine@@",
   "sha256": "53beff147251745a61b8544768a19c2de87f01c17da85bd2b1260136651f4844",
   "host": "0x6f52a8f0"
  },
  "0x6f53c710": {
   "handle": "0x6fbe9afc",
   "tag": ".?AVCAbilityExperienceMod@@",
   "sha256": "9cf1b183253ebfa5faf127c604c4900b2676a491bfb3c2d225fadd8aabba405e",
   "host": "0x6f52a910"
  },
  "0x6f53c720": {
   "handle": "0x6fbe96c4",
   "tag": ".?AVCAbilityFireDamageBonus@@",
   "sha256": "f47c43fbd36667d00877e94ac5c6550afed213e07689c9e6bd1d86ff8af9eb02",
   "host": "0x6f52a930"
  },
  "0x6f53c730": {
   "handle": "0x6fbe9b8c",
   "tag": ".?AVCAbilityFlag@@",
   "sha256": "751ddd5d2cb3bf645a0a6a9648f95f8987c6d21853db5c73e036139fc0d6bf38",
   "host": "0x6f52a950"
  },
  "0x6f53c740": {
   "handle": "0x6fbe9ba4",
   "tag": ".?AVCAbilityFlagHuman@@",
   "sha256": "d2481c5ac11441a11f4a6932eecce0b3f52e801db02459b729f7f2fe21b508b4",
   "host": "0x6f52a970"
  },
  "0x6f53c750": {
   "handle": "0x6fbe9bec",
   "tag": ".?AVCAbilityFlagNightElf@@",
   "sha256": "e23c3e99d1b4c042db74636805f6247e845e012ac3dcf30cf8da1515aadaf117",
   "host": "0x6f52a990"
  },
  "0x6f53c760": {
   "handle": "0x6fbe9bbc",
   "tag": ".?AVCAbilityFlagOrc@@",
   "sha256": "b372f13ebc236928221fcdd814d2803c84936a5035ab14fbb3cbe6c9e71b396d",
   "host": "0x6f52a9b0"
  },
  "0x6f53c770": {
   "handle": "0x6fbe9bd4",
   "tag": ".?AVCAbilityFlagUndead@@",
   "sha256": "74a104b86810f8ec897fd2ebcf86bc754d4c09bb5c39b7a71954b385e1c0603e",
   "host": "0x6f52a9d0"
  },
  "0x6f53c780": {
   "handle": "0x6fbe96f4",
   "tag": ".?AVCAbilityFreezeDamageBonus@@",
   "sha256": "30ec876eb2465d69cbe2b584021cea4749f1397ad6c6b726a9396bc3c7fbc0a4",
   "host": "0x6f52a9f0"
  },
  "0x6f53c790": {
   "handle": "0x6fbe970c",
   "tag": ".?AVCAbilityFrostDamageBonus@@",
   "sha256": "1cffb72871d43c2b04e93aa70d9750cb1753775e58f5cdf3f07e2167f5110633",
   "host": "0x6f52aa10"
  },
  "0x6f53c7a0": {
   "handle": "0x6fbe9544",
   "tag": ".?AVCAbilityHeal@@",
   "sha256": "8339db4b86c85b4d6dbb43bed7b2c094726083fdf59284f84ed3f88d7a243a89",
   "host": "0x6f52aa30"
  },
  "0x6f53c7b0": {
   "handle": "0x6fbe9320",
   "tag": ".?AVCAbilityHumanBuild@@",
   "sha256": "a976da2bd4e56d6ed50c3ba6cc77fa9635d5b716b6fba7f35adaa7abf2d56297",
   "host": "0x6f52aa50"
  },
  "0x6f53c7c0": {
   "handle": "0x6fbe9994",
   "tag": ".?AVCAbilityIntelligenceMod@@",
   "sha256": "46350d322ea3ea3ef6c3a23469bb799c5ba7e7fa6ecfd60b7315472e5668ce79",
   "host": "0x6f52aa70"
  },
  "0x6f53c7d0": {
   "handle": "0x6fbe9634",
   "tag": ".?AVCAbilityInventory@@",
   "sha256": "a387c85be769c20c5e479f383643c20847670d5186a3859cea533d05c27f600e",
   "host": "0x6f52aa90"
  },
  "0x6f53c7e0": {
   "handle": "0x6fbe9398",
   "tag": ".?AVCAbilityItemBuild@@",
   "sha256": "891f781d046237547473210e1790a91dc45051da588956f33e27a75c8cc29f8e",
   "host": "0x6f52aab0"
  },
  "0x6f53c7f0": {
   "handle": "0x6fbe9c1c",
   "tag": ".?AVCAbilityItemChangeTOD@@",
   "sha256": "1905a301534d05bb154847c1e62b2cc8deee3c7f97a2e1faa6bd9c8a14d2e85c",
   "host": "0x6f52aad0"
  },
  "0x6f53c800": {
   "handle": "0x6fbe94cc",
   "tag": ".?AVCAbilityItemCureAoe@@",
   "sha256": "8b4e333da6eddecaf90771818e878dc13648027412a123580b47bbdc96f8e2b2",
   "host": "0x6f52aaf0"
  },
  "0x6f53c810": {
   "handle": "0x6fbe940c",
   "tag": ".?AVCAbilityItemDispelAoe@@",
   "sha256": "3b6df83d4b4bca9833b6970a76d7c31f669d200f956b21f1a58a2146ffa64ebe",
   "host": "0x6f52ab10"
  },
  "0x6f53c820": {
   "handle": "0x6fbe94b4",
   "tag": ".?AVCAbilityItemDispelChain@@",
   "sha256": "7b6cf847a5ff6afa436f70eabebde5c9f6f91b6672ef1dedd47db1f138e4c7e6",
   "host": "0x6f52ab30"
  },
  "0x6f53c830": {
   "handle": "0x6fbe967c",
   "tag": ".?AVCAbilityItemFlyingCarpet@@",
   "sha256": "b94c25155ccab3a92314e825b534ea8135afc114fc5b78338db7e5d49e5b5553",
   "host": "0x6f52ab50"
  },
  "0x6f53c840": {
   "handle": "0x6fbe9b14",
   "tag": ".?AVCAbilityItemGiveGold@@",
   "sha256": "2b3941f1881d535622bf31546a8a68befca3f9d871d075293dd3e02273261e4e",
   "host": "0x6f52ab70"
  },
  "0x6f53c850": {
   "handle": "0x6fbe9b2c",
   "tag": ".?AVCAbilityItemGiveLumber@@",
   "sha256": "6886e284c09a9bad18177a304c9cecdcf5d97d4cca0234e97307db6fca65a5fa",
   "host": "0x6f52ab90"
  },
  "0x6f53c860": {
   "handle": "0x6fbe9574",
   "tag": ".?AVCAbilityItemHeal@@",
   "sha256": "bed35af3bd5732ef5990b4353af5910e39fb15aaa8e7ce61f43978a7b6747ebb",
   "host": "0x6f52abb0"
  },
  "0x6f53c870": {
   "handle": "0x6fbe958c",
   "tag": ".?AVCAbilityItemHealAoe@@",
   "sha256": "2979017aa18adba380b72785b374a5e097334010ef6bb6acab26b3b309858635",
   "host": "0x6f52abd0"
  },
  "0x6f53c880": {
   "handle": "0x6fbe9d28",
   "tag": ".?AVCAbilityItemRaiseDead@@",
   "sha256": "4b8dfacf0b9aba2b2f081daf07601b52df8e324482c859dad38e98f081ca3893",
   "host": "0x6f52abf0"
  },
  "0x6f53c890": {
   "handle": "0x6fbe9cac",
   "tag": ".?AVCAbilityItemRandomItem@@",
   "sha256": "54e73d9aee328b168c54ce468d399d6ddce6f8ea53910851946c49337bc81c05",
   "host": "0x6f52ac10"
  },
  "0x6f53c8a0": {
   "handle": "0x6fbe9a6c",
   "tag": ".?AVCAbilityItemRegenMana@@",
   "sha256": "37fbcaad27c0b7c7021cf1d4347f6160ffd1cb06048645cec547cdb179337b02",
   "host": "0x6f52ac30"
  },
  "0x6f53c8b0": {
   "handle": "0x6fbe9c7c",
   "tag": ".?AVCAbilityItemSpellReduction@@",
   "sha256": "760a6f092f9ed40fb464e681b6720f17a25730e7a3943c4278be7de1333824d0",
   "host": "0x6f52ac50"
  },
  "0x6f53c8c0": {
   "handle": "0x6fbe9c4c",
   "tag": ".?AVCAbilityItemVampirePotion@@",
   "sha256": "257e9aa62d0454d737a9dd1bbb3bb51ccea435ac47907d014b909a9f69cb8db6",
   "host": "0x6f52ac70"
  },
  "0x6f53c8d0": {
   "handle": "0x6fbe9a9c",
   "tag": ".?AVCAbilityLevelMod@@",
   "sha256": "9f37df1df51fdb1d167dbf337a1147687c59998250704c5f54da206f71334924",
   "host": "0x6f52ac90"
  },
  "0x6f53c8e0": {
   "handle": "0x6fbe9724",
   "tag": ".?AVCAbilityLightningDamageBonus@@",
   "sha256": "874e58e878993e785aac51a41a3c7d2ad57d539be1bd4fcf6e0ba877967dfdd2",
   "host": "0x6f52acb0"
  },
  "0x6f53c8f0": {
   "handle": "0x6fbe976c",
   "tag": ".?AVCAbilityLightningPurge@@",
   "sha256": "d26de51973773d28a884c0defeaccb426c8b4fe3b2dd4db3b1e0996cf46845b0",
   "host": "0x6f52acd0"
  },
  "0x6f53c900": {
   "handle": "0x6fbe99dc",
   "tag": ".?AVCAbilityMaxLifeBonus@@",
   "sha256": "d760e4c8aa2c1788fc3aeeae9f3f259e6b814117c9940399a2914277d1cfed2a",
   "host": "0x6f52acf0"
  },
  "0x6f53c910": {
   "handle": "0x6fbe9acc",
   "tag": ".?AVCAbilityMaxLifeMod@@",
   "sha256": "7090aa41aac9844fcc19fd007bf61a53bcbcbee8ae43815bf6546ac47b99deaf",
   "host": "0x6f52ad10"
  },
  "0x6f53c920": {
   "handle": "0x6fbe99f4",
   "tag": ".?AVCAbilityMaxManaBonus@@",
   "sha256": "82ab7d2e2a23554638848e516d30c03dca7c74778438c8050b334d082dd14ea7",
   "host": "0x6f52ad30"
  },
  "0x6f53c930": {
   "handle": "0x6fbe9ae4",
   "tag": ".?AVCAbilityMaxManaMod@@",
   "sha256": "95239df11937cb9c6dda2700a1055f594715ed15a2d773be72931a80161d527b",
   "host": "0x6f52ad50"
  },
  "0x6f53c940": {
   "handle": "0x6fbe964c",
   "tag": ".?AVCAbilityMorph@@",
   "sha256": "3f43dea93ce9df29cf07af825a6ad1d22fac4e70312c982342b6f8be4aacd14a",
   "host": "0x6f52ad70"
  },
  "0x6f53c950": {
   "handle": "0x6fbe9664",
   "tag": ".?AVCAbilityMount@@",
   "sha256": "324e868df4aeb93392e234dd537672108e3a22433dc3f6edd05c67ecbe44c71a",
   "host": "0x6f52ad90"
  },
  "0x6f53c960": {
   "handle": "0x6fbe9a0c",
   "tag": ".?AVCAbilityMoveSpeedBonus@@",
   "sha256": "b683de657b14b24da973ea8aa49be4f0ede3410037928b043caef73490492509",
   "host": "0x6f52adb0"
  },
  "0x6f53c970": {
   "handle": "0x6fbe9380",
   "tag": ".?AVCAbilityNagaBuild@@",
   "sha256": "7bc73866bdac1f60f1bd99d24ac43a4caa2ac288cb167e51244c56a096b9c68b",
   "host": "0x6f52add0"
  },
  "0x6f53c980": {
   "handle": "0x6fbe9308",
   "tag": ".?AVCAbilityNeutralBuild@@",
   "sha256": "e9a8165bbe0e458c83c48935bfae5a95d40036895d44eada2aa1f137be4e953f",
   "host": "0x6f52adf0"
  },
  "0x6f53c990": {
   "handle": "0x6fbe955c",
   "tag": ".?AVCAbilityNeutralHeal@@",
   "sha256": "3eedf49fa1b4b8f6a37ed8d38564ca4f6a84d3132cda748fbe13d1506486ecb8",
   "host": "0x6f52ae10"
  },
  "0x6f53c9a0": {
   "handle": "0x6fbe9350",
   "tag": ".?AVCAbilityNightElfBuild@@",
   "sha256": "31a45e6368525bb723b37dcd74df775afccf8fc73a7114924fcd600fc66bd889",
   "host": "0x6f52ae30"
  },
  "0x6f53c9b0": {
   "handle": "0x6fbe9338",
   "tag": ".?AVCAbilityOrcBuild@@",
   "sha256": "6c41f5e0bcc63d7f78a317007cf1e889e3ecc8d6325ff186846080105391f343",
   "host": "0x6f52ae50"
  },
  "0x6f53c9c0": {
   "handle": "0x6fbe98d4",
   "tag": ".?AVCAbilityPersistentBonus@@",
   "sha256": "56247128fbf80b11bca0818fb418a5b299afc0c96d11a7970a41e338796513ae",
   "host": "0x6f52ae70"
  },
  "0x6f53c9d0": {
   "handle": "0x6fbe979c",
   "tag": ".?AVCAbilityPoisonDamage@@",
   "sha256": "2255ed474fef56caaa44829a91612e4622056baf5da39067a32e4c9f5f5e9707",
   "host": "0x6f52ae90"
  },
  "0x6f53c9e0": {
   "handle": "0x6fbe9784",
   "tag": ".?AVCAbilityPoisonDamageBonus@@",
   "sha256": "ada83046a767f8c17e96bb79120bd2855635b83b5208777213ee45517ae4df9a",
   "host": "0x6f52aeb0"
  },
  "0x6f53c9f0": {
   "handle": "0x6fbe9454",
   "tag": ".?AVCAbilityPurge@@",
   "sha256": "0494e88ec6994d170b1b309ef33e25cfbcf3c0792c9f2a3fcf9de3a18bfc8917",
   "host": "0x6f52aed0"
  },
  "0x6f53ca00": {
   "handle": "0x6fbe9cc8",
   "tag": ".?AVCAbilityRaiseDead@@",
   "sha256": "32796224acafc6302af1da0a51e0dabb7a90f89b637712fbb96c1932fa350f02",
   "host": "0x6f52aef0"
  },
  "0x6f53ca10": {
   "handle": "0x6fbe9b44",
   "tag": ".?AVCAbilityRebirth@@",
   "sha256": "8da28c36b24ecb982ba96c2a7bec874a75b847c372e7a03347af822f12dd3aa0",
   "host": "0x6f52af10"
  },
  "0x6f53ca20": {
   "handle": "0x6fbe9a24",
   "tag": ".?AVCAbilityRegenBase@@",
   "sha256": "d7d055629a28a230c3dd13af18c3736bdca911e2b3ac24b4441b87160a8db3c9",
   "host": "0x6f52af30"
  },
  "0x6f53ca30": {
   "handle": "0x6fbe9a3c",
   "tag": ".?AVCAbilityRegenLife@@",
   "sha256": "f4c5d6382acb882bfd884fe7c20d7d443aa3360980618c4d9892ec4f726af4b9",
   "host": "0x6f52af50"
  },
  "0x6f53ca40": {
   "handle": "0x6fbe9a54",
   "tag": ".?AVCAbilityRegenMana@@",
   "sha256": "4d90e31df769b2b06eb8bd01a7d732ab0cfcfe301ab846f91894869e7330048f",
   "host": "0x6f52af70"
  },
  "0x6f53ca50": {
   "handle": "0x6fbe961c",
   "tag": ".?AVCAbilityRegeneration@@",
   "sha256": "c3d5501e37c5bd59f0772e3fb1a5c6a692a7c44e8ed9535a6ed8532e45a08054",
   "host": "0x6f52af90"
  },
  "0x6f53ca60": {
   "handle": "0x6fbe95bc",
   "tag": ".?AVCAbilityRejuvination@@",
   "sha256": "8d5be4d1902a7838e8cbaa428599bd45c7a95d35ab0eb87719bc2421fcd6baf9",
   "host": "0x6f52afb0"
  },
  "0x6f53ca70": {
   "handle": "0x6fbe9c94",
   "tag": ".?AVCAbilityRetrain@@",
   "sha256": "e278c266fd44476e2173c9464be5a815913d7feaf754146fe209a2e6e2979efe",
   "host": "0x6f52afd0"
  },
  "0x6f53ca80": {
   "handle": "0x6fbe9b74",
   "tag": ".?AVCAbilitySalvage@@",
   "sha256": "4ec79368ac89dc079d3b27b18253b3f8c7ac8c4d9e256f3c81a63015041d8167",
   "host": "0x6f52aff0"
  },
  "0x6f53ca90": {
   "handle": "0x6fbe99c4",
   "tag": ".?AVCAbilitySightBonus@@",
   "sha256": "bdb6fcae2ecbc3f56e5af3395cb7fe92cc1f0c3e2db8125159c25372a7df1904",
   "host": "0x6f52b010"
  },
  "0x6f53caa0": {
   "handle": "0x6fbe988c",
   "tag": ".?AVCAbilitySpellEffectBonus@@",
   "sha256": "46e26413b19480d0dc9bc0f9ee66cfe75b0a68015bb9023f3ea35a5ec514e5fa",
   "host": "0x6f52b030"
  },
  "0x6f53cab0": {
   "handle": "0x6fbe99ac",
   "tag": ".?AVCAbilityStrengthMod@@",
   "sha256": "5ae37de9c20bf8063113de3d1d5f3b0802bfbd00ccd2ceb986621047d53c5f96",
   "host": "0x6f52b050"
  },
  "0x6f53cac0": {
   "handle": "0x6fbe9a84",
   "tag": ".?AVCAbilityTome@@",
   "sha256": "b4dae20d6f3dedbba4ae675387cd29eda7528b48c0c7ee6814220cf8efed3873",
   "host": "0x6f52b070"
  },
  "0x6f53cad0": {
   "handle": "0x6fbe9368",
   "tag": ".?AVCAbilityUndeadBuild@@",
   "sha256": "263ae2b17eb398c6cf29fe59be397e0dcff63f8c5bacc7a64a0c7fbe90a52ee7",
   "host": "0x6f52b090"
  },
  "0x6f53cae0": {
   "handle": "0x6fbe9c04",
   "tag": ".?AVCAbilityVampireBonus@@",
   "sha256": "b4e23f068e706873abb6b3cc3af7261cb67c606f03b5be8444eb8b98cdb40ab4",
   "host": "0x6f52b0b0"
  },
  "0x6f53caf0": {
   "handle": "0x6fbe9484",
   "tag": ".?AVCBuffCargoHoldDeath@@",
   "sha256": "0bc17bcb36387cd11dbb662c74464fbe9de777842089d822728245377d7b5449",
   "host": "0x6f52b0d0"
  },
  "0x6f53cb00": {
   "handle": "0x6fbe9d10",
   "tag": ".?AVCBuffCarrionScarab@@",
   "sha256": "e699db871cdc30cfbbdba7db728eaa56b3ab3c837635bd8f0e4681af506eb79b",
   "host": "0x6f52b0f0"
  },
  "0x6f53cb10": {
   "handle": "0x6fbe9844",
   "tag": ".?AVCBuffCorruption@@",
   "sha256": "145d3bb82970af363a61597927ea5f489797c9a251fed7ffeb2100776adaec5a",
   "host": "0x6f52b110"
  },
  "0x6f53cb20": {
   "handle": "0x6fbe952c",
   "tag": ".?AVCBuffHeal@@",
   "sha256": "c6008e198f81da38c6b37086603282a51acf39e895985918e682c89061770713",
   "host": "0x6f52b130"
  },
  "0x6f53cb30": {
   "handle": "0x6fbe9c64",
   "tag": ".?AVCBuffItemVampirePotion@@",
   "sha256": "018ea7a271ba599330756cf8f78ad9ef209363e12111b96cf88da98ffe6e88a7",
   "host": "0x6f52b150"
  },
  "0x6f53cb40": {
   "handle": "0x6fbe97e4",
   "tag": ".?AVCBuffPoisonDamage@@",
   "sha256": "5c642a5fa5fe156e168f5defde49614468129965024ff49702f68ae9da75f04b",
   "host": "0x6f52b170"
  },
  "0x6f53cb50": {
   "handle": "0x6fbe97fc",
   "tag": ".?AVCBuffPoisonDamageStackDoT@@",
   "sha256": "30184d3d6dcde1fc4c99d4f4d06bd9d14d47c4dbdd1bf1cc3c2d19881f7751a0",
   "host": "0x6f52b190"
  },
  "0x6f53cb60": {
   "handle": "0x6fbe9814",
   "tag": ".?AVCBuffPoisonDamageStackInfo@@",
   "sha256": "4ade071539c571d3a624cefe07e6c5354504ee5dcda8f335c8621fdd580226db",
   "host": "0x6f52b1b0"
  },
  "0x6f53cb70": {
   "handle": "0x6fbe943c",
   "tag": ".?AVCBuffPurge@@",
   "sha256": "274837d21c53faedb7adb8141634e6e7be445f51167ce6ba27f470679346b2c8",
   "host": "0x6f52b1d0"
  },
  "0x6f53cb80": {
   "handle": "0x6fbe9cf8",
   "tag": ".?AVCBuffRaiseDead@@",
   "sha256": "0d2e926f0ad92861fc2db4dc5578c9abb5f3c974c7f35a86d2acc6a4740c4a32",
   "host": "0x6f52b1f0"
  },
  "0x6f53cb90": {
   "handle": "0x6fbe9b5c",
   "tag": ".?AVCBuffRebirth@@",
   "sha256": "cca63013515848bf8a7fd9102603b50835b678c0fd7d591c28de955d5a692b91",
   "host": "0x6f52b210"
  },
  "0x6f53cba0": {
   "handle": "0x6fbe95ec",
   "tag": ".?AVCBuffRegenLife@@",
   "sha256": "44ef1c0f92f1705af7ede8f1ad1b69ab801833873eccc06cbff645af59d4ea00",
   "host": "0x6f52b230"
  },
  "0x6f53cbb0": {
   "handle": "0x6fbe9604",
   "tag": ".?AVCBuffRegenMana@@",
   "sha256": "5a9f5b7f285615ec176761aff23b7907eb54f84c59c1ea098b8fcf115b025a4f",
   "host": "0x6f52b250"
  },
  "0x6f53cbc0": {
   "handle": "0x6fbe95d4",
   "tag": ".?AVCBuffRegeneration@@",
   "sha256": "194733b260b99359bbd6e5c63d607460f14fff426dee4f9bd713c87bd392d3cc",
   "host": "0x6f52b270"
  },
  "0x6f53cbd0": {
   "handle": "0x6fbe95a4",
   "tag": ".?AVCBuffRejuvination@@",
   "sha256": "b87cf8047d0db83bb3d7f2bca3125752f058d3c67a81d706258392bfc7ff2383",
   "host": "0x6f52b290"
  },
  "0x6f53cbe0": {
   "handle": "0x6fbe9c34",
   "tag": ".?AVCEffectItemChangeTOD@@",
   "sha256": "03527c23614b64adb2f50048598b52f07690bf613e08a9aea36a12c9e83f11bc",
   "host": "0x6f52b2b0"
  },
  "0x6f53cbf0": {
   "handle": "0x6fbe985c",
   "tag": ".?AVCMissileCorruption@@",
   "sha256": "20e819d1dcc709a94a3e6ffaac7c3f1c8b4137f2ae9375e014cad158759d2152",
   "host": "0x6f52b2d0"
  },
  "0x6f53cc00": {
   "handle": "0x6fbe9874",
   "tag": ".?AVCMissileCorruptionSplash@@",
   "sha256": "e325c974a37d1f7b54f2607ebf9d33fa02b26919a6d02a67b9beb36cf2629841",
   "host": "0x6f52b2f0"
  },
  "0x6f53cc10": {
   "handle": "0x6fbe96dc",
   "tag": ".?AVCMissileFire@@",
   "sha256": "279ea4ff76ba6938d88bdf1be69f042fa2dfc87e1d78c754436d8b7059246bc2",
   "host": "0x6f52b310"
  },
  "0x6f53cc20": {
   "handle": "0x6fbe949c",
   "tag": ".?AVCMissileItemDispelChain@@",
   "sha256": "46db8bb9df37f823357509665ca5ce363085de4f44dc0c675f8e52e12cebe830",
   "host": "0x6f52b330"
  },
  "0x6f53cc30": {
   "handle": "0x6fbe973c",
   "tag": ".?AVCMissileLightningPurge@@",
   "sha256": "8ad719826fafc56e092ebd17f7b9874b60d8888bdc4a6ceafe2152986465ce53",
   "host": "0x6f52b350"
  },
  "0x6f53cc40": {
   "handle": "0x6fbe9754",
   "tag": ".?AVCMissileLightningPurgeSplash@@",
   "sha256": "984d960d1ea4e38806b916e024c95517f0ba7f0367e221a34f74f1759bf0ace4",
   "host": "0x6f52b370"
  },
  "0x6f53cc50": {
   "handle": "0x6fbe97b4",
   "tag": ".?AVCMissilePoisonDamage@@",
   "sha256": "d7addaac226d3834d7d9065a9f3a4b00400f4cccdd24e67b6b94b21fbd868ecc",
   "host": "0x6f52b390"
  },
  "0x6f53cc60": {
   "handle": "0x6fbe97cc",
   "tag": ".?AVCMissilePoisonDamageSplash@@",
   "sha256": "cae6446f8ed0583131c47683a87740204f82ef3202a426493f43202c0e0187f1",
   "host": "0x6f52b3b0"
  },
  "0x6f53cc70": {
   "handle": "0x6fbe98a4",
   "tag": ".?AVCMissileSpellEffect@@",
   "sha256": "0d2de9640ffee5f5e51bfd7128ffa560339e4501928a373c177746801f371445",
   "host": "0x6f52b3d0"
  },
  "0x6f53cc80": {
   "handle": "0x6fbe98bc",
   "tag": ".?AVCMissileSpellEffectSplash@@",
   "sha256": "55404fc65b75958dd47088bd2d76f85a78364375ad1a0dd5ca2eb742631c6b11",
   "host": "0x6f52b3f0"
  },
  "0x6f57c4e0": {
   "handle": "0x6fbea5ec",
   "tag": ".?AVCAbilityBallsOfFire@@",
   "sha256": "fddfb59f0265789137b24395abd2f33668b8f6743fac0ca4ad7f3d0a2b7a2ed7",
   "host": "0x6f566ff0"
  },
  "0x6f57c4f0": {
   "handle": "0x6fbea664",
   "tag": ".?AVCAbilityBarrage@@",
   "sha256": "5e93bbe1857e81a38e71a5993ad977d0fad9f6133373da04eba2bb7b2ad4d9a3",
   "host": "0x6f567010"
  },
  "0x6f57c500": {
   "handle": "0x6fbea7e4",
   "tag": ".?AVCAbilityBuildQueue@@",
   "sha256": "c4c75323ac6558db4c3c0d20179c2bd3dfbb363d10963e1de9105779e7cb5947",
   "host": "0x6f567030"
  },
  "0x6f57c510": {
   "handle": "0x6fbea814",
   "tag": ".?AVCAbilityCargo@@",
   "sha256": "3eba772600442211e919f0a5d1bbbb9c421830ce09a34d9aa601e4c817b68570",
   "host": "0x6f567050"
  },
  "0x6f57c520": {
   "handle": "0x6fbea85c",
   "tag": ".?AVCAbilityCargoDrop@@",
   "sha256": "a35ea606cbceeebda046d56076aba568a74f99d65c559f11244752c22b56c456",
   "host": "0x6f567070"
  },
  "0x6f57c530": {
   "handle": "0x6fbea844",
   "tag": ".?AVCAbilityCargoDropInstant@@",
   "sha256": "e4666ec564685050cecac1d208f18ba829f698be6c5252069e15ff05b8b3fcf9",
   "host": "0x6f567090"
  },
  "0x6f57c540": {
   "handle": "0x6fbea82c",
   "tag": ".?AVCAbilityCargoHold@@",
   "sha256": "9fdb29ea9c6b6a6b288604285f16394f2c0d761f16ba75b5372668b2420844bf",
   "host": "0x6f5670b0"
  },
  "0x6f57c550": {
   "handle": "0x6fbea874",
   "tag": ".?AVCAbilityCargoLoad@@",
   "sha256": "464c7b4ae454953e8b55a979339569065712b6590709b5193b1c973219ff419c",
   "host": "0x6f5670d0"
  },
  "0x6f57c560": {
   "handle": "0x6fbe9fb8",
   "tag": ".?AVCAbilityClusterRockets@@",
   "sha256": "29624c4e860540abe8fb2154d7799956b081e6de06f14fe455d1653033f59ef3",
   "host": "0x6f5670f0"
  },
  "0x6f57c570": {
   "handle": "0x6fbea6c4",
   "tag": ".?AVCAbilityCorrosiveBreath@@",
   "sha256": "01abc39ccc8e9e86b6d5b4d1fbbbd36ddec25699c8b2170eb48bac160c1b1b1b",
   "host": "0x6f567110"
  },
  "0x6f57c580": {
   "handle": "0x6fbe9e80",
   "tag": ".?AVCAbilityCreepThunderBolt@@",
   "sha256": "e0ab0453e89ba5c07e248680f96e9d8826362e7e7f21594dd53e14e1a94b3061",
   "host": "0x6f567130"
  },
  "0x6f57c590": {
   "handle": "0x6fbe9f10",
   "tag": ".?AVCAbilityCreepThunderClap@@",
   "sha256": "5bde1e27fc0a33830b44f46f059ed3b385a1f5c0004a0f88217d9fee61d050ca",
   "host": "0x6f567150"
  },
  "0x6f57c5a0": {
   "handle": "0x6fbea060",
   "tag": ".?AVCAbilityDemolish@@",
   "sha256": "8c565aac8476da5ff864e057ff50b7ae622e8f914bece88171acd0dcd2673577",
   "host": "0x6f567170"
  },
  "0x6f57c5b0": {
   "handle": "0x6fbea018",
   "tag": ".?AVCAbilityEngineeringUpgrade@@",
   "sha256": "cb4e992296714a28f6862312367fd37feb0d99fdba3261267c4daed3140dce48",
   "host": "0x6f567190"
  },
  "0x6f57c5c0": {
   "handle": "0x6fbe9f88",
   "tag": ".?AVCAbilityFactory@@",
   "sha256": "23af4ae9ebc6decbbf2b6581c7e11cba3c257385835e7c5edcb5a51dd1fde7bf",
   "host": "0x6f5671b0"
  },
  "0x6f57c5d0": {
   "handle": "0x6fbea55c",
   "tag": ".?AVCAbilityFeedback@@",
   "sha256": "0c08db22ceb93ee69337cab7aa30fa2563b8199038beff7e0b9b912568484973",
   "host": "0x6f5671d0"
  },
  "0x6f57c5e0": {
   "handle": "0x6fbe9e98",
   "tag": ".?AVCAbilityFireBolt@@",
   "sha256": "3dbf779233eecdcf2bfd7f63ad7dc779578b57eaa58efeba27705dabf864fa1d",
   "host": "0x6f5671f0"
  },
  "0x6f57c5f0": {
   "handle": "0x6fbea5a4",
   "tag": ".?AVCAbilityFlakCannon@@",
   "sha256": "217b76e67c43cc6ffce7c09de5fef9c1949445f5de64df8b9515a3cfcea1a121",
   "host": "0x6f567210"
  },
  "0x6f57c600": {
   "handle": "0x6fbea5bc",
   "tag": ".?AVCAbilityFragShards@@",
   "sha256": "d484c5bcb61d694c99630fd4d70222d4a63860a97086033551836561d28c752d",
   "host": "0x6f567230"
  },
  "0x6f57c610": {
   "handle": "0x6fbea724",
   "tag": ".?AVCAbilityFreezingBreath@@",
   "sha256": "b0556aa391f488e0717cee417283d2c544662d76431ce94c50342e90ec284a2f",
   "host": "0x6f567250"
  },
  "0x6f57c620": {
   "handle": "0x6fbea58c",
   "tag": ".?AVCAbilityFrostAttack@@",
   "sha256": "9cd2b745f3c099684e26ba258f47e95ca1ee4534a3da7c55428150383e1f84ca",
   "host": "0x6f567270"
  },
  "0x6f57c630": {
   "handle": "0x6fbea7cc",
   "tag": ".?AVCAbilityFrostBreath@@",
   "sha256": "27e54728de1efde15910ba176bb9230673767e5e5b95cf0e262355f99063d691",
   "host": "0x6f567290"
  },
  "0x6f57c640": {
   "handle": "0x6fbe9eb0",
   "tag": ".?AVCAbilityFrostNova@@",
   "sha256": "dbac289bf8b47d8b3aa4020355551a44e4b2b977db8583f5b1e315bc94965a3a",
   "host": "0x6f5672b0"
  },
  "0x6f57c650": {
   "handle": "0x6fbea4fc",
   "tag": ".?AVCAbilityGyroBombs@@",
   "sha256": "875dd2ecba33b6aa196363dcf2aebda8bd1ac76de727e2a608e381f89ade83de",
   "host": "0x6f5672d0"
  },
  "0x6f57c660": {
   "handle": "0x6fbea52c",
   "tag": ".?AVCAbilityImpalingBolt@@",
   "sha256": "1dfa0f94e8f650b6a0c5f9578a4efb0bfd32adc33f049e1e521eb15c326c54f1",
   "host": "0x6f5672f0"
  },
  "0x6f57c670": {
   "handle": "0x6fbea32c",
   "tag": ".?AVCAbilityItemMonsterLure@@",
   "sha256": "4c3db6ff2def8a8934b29041eb06a7ce12c09cc1bbc5798ad8ca57f846e41f4e",
   "host": "0x6f567310"
  },
  "0x6f57c680": {
   "handle": "0x6fbea784",
   "tag": ".?AVCAbilityLiquidFire@@",
   "sha256": "b9cf5320dae252642b8244b2519914f442617dccaa274703b810f31ec7ce5f4f",
   "host": "0x6f567330"
  },
  "0x6f57c690": {
   "handle": "0x6fbea3bc",
   "tag": ".?AVCAbilityMechanicalCritter@@",
   "sha256": "46e9281f346259c9596e0dbffe018d917f13a7fe9331328b2fac78bb5f6f5214",
   "host": "0x6f567350"
  },
  "0x6f57c6a0": {
   "handle": "0x6fbea1fc",
   "tag": ".?AVCAbilityMonsoon@@",
   "sha256": "30fba3ade14883b74cbfc79c308f6850da988b987c77a8e080beaa641b614cb1",
   "host": "0x6f567370"
  },
  "0x6f57c6b0": {
   "handle": "0x6fbea1cc",
   "tag": ".?AVCAbilityMonsoonDrain@@",
   "sha256": "46424e92898bacc5ae7fed7bbd08069c810bc85db324568dd6b53d491a6e5a10",
   "host": "0x6f567390"
  },
  "0x6f57c6c0": {
   "handle": "0x6fbea544",
   "tag": ".?AVCAbilityMoonGlaive@@",
   "sha256": "a9528c7d7fbd9fc5af1d1064df16707d242813c4099bd166931beed5fb56d156",
   "host": "0x6f5673b0"
  },
  "0x6f57c6d0": {
   "handle": "0x6fbea048",
   "tag": ".?AVCAbilityRoboGoblin@@",
   "sha256": "2dbf57dcff334b0ca46d9dbf220d7d5e30fb74e0290b5f594005708b8ca9318c",
   "host": "0x6f5673d0"
  },
  "0x6f57c6e0": {
   "handle": "0x6fbea1b4",
   "tag": ".?AVCAbilityStarfall@@",
   "sha256": "f76b38536db81c60f65ec600305f4e28ab366b6521f1887da00fa8d5026f30d4",
   "host": "0x6f5673f0"
  },
  "0x6f57c6f0": {
   "handle": "0x6fbea184",
   "tag": ".?AVCAbilityStarfallDrain@@",
   "sha256": "b120bc66eb519b993401fe41dc91606107856fe7b50b3cdcde93aca9286e63e3",
   "host": "0x6f567410"
  },
  "0x6f57c700": {
   "handle": "0x6fbe9f28",
   "tag": ".?AVCAbilityStomp@@",
   "sha256": "9d113216067e908afa5f2e76e88f32615f53f8c220ab0d74b5f2de8aa2bf4927",
   "host": "0x6f567430"
  },
  "0x6f57c710": {
   "handle": "0x6fbea514",
   "tag": ".?AVCAbilityStormHammers@@",
   "sha256": "d4b2d51226b5bcc5d9c0f557654f4fbabf0a9394bf3b2774811139726a327e5c",
   "host": "0x6f567450"
  },
  "0x6f57c720": {
   "handle": "0x6fbe9f40",
   "tag": ".?AVCAbilitySummonFactory@@",
   "sha256": "fb01e87abb22365067104cbb362315bce85e7133b4d7bcb5b6c37f1cd7ad879c",
   "host": "0x6f567470"
  },
  "0x6f57c730": {
   "handle": "0x6fbea3ec",
   "tag": ".?AVCAbilitySummonGrizzly@@",
   "sha256": "79aced95399746bd7b4d065ff8fdfb0dc8104ffdfd696ba3aac585e39d14c874",
   "host": "0x6f567490"
  },
  "0x6f57c740": {
   "handle": "0x6fbea41c",
   "tag": ".?AVCAbilitySummonQuillbeast@@",
   "sha256": "dead3e2d6fa2616988736f29f9bd48b9e872e0029fa26f9d07de82273c65e756",
   "host": "0x6f5674b0"
  },
  "0x6f57c750": {
   "handle": "0x6fbea44c",
   "tag": ".?AVCAbilitySummonWarEagle@@",
   "sha256": "6252e969ceaa83ba96527190e3bfda0a86122db600536b5a2f3f708d04f1d57d",
   "host": "0x6f5674d0"
  },
  "0x6f57c760": {
   "handle": "0x6fbe9d48",
   "tag": ".?AVCAbilityTankDropPilot@@",
   "sha256": "d2e58259b20268f160bbdad28b6cf13f342d8211ec73e4135dd1d4c0708f9a2c",
   "host": "0x6f5674f0"
  },
  "0x6f57c770": {
   "handle": "0x6fbe9d60",
   "tag": ".?AVCAbilityTankLoadPilot@@",
   "sha256": "7deaccb995e7dbc6503713e0a3f908163ebbfac98a0db786bdd5ba30f431c973",
   "host": "0x6f567510"
  },
  "0x6f57c780": {
   "handle": "0x6fbe9d78",
   "tag": ".?AVCAbilityTankPilot@@",
   "sha256": "942067768a7dbdf71d822985520b666f5010a93887e12d563c80d7ca79e67e4c",
   "host": "0x6f567530"
  },
  "0x6f57c790": {
   "handle": "0x6fbe9d90",
   "tag": ".?AVCAbilityTankTurret@@",
   "sha256": "c570d6eccd4a8bdda3403aa7eda28d38174ea8b06838dd699ce9e9ad65648761",
   "host": "0x6f567550"
  },
  "0x6f57c7a0": {
   "handle": "0x6fbe9da8",
   "tag": ".?AVCAbilityTarget@@",
   "sha256": "4f96b81d470c114f0644ca937632abd05bfbf1fb008b9701849e67afe81b4f6a",
   "host": "0x6f567570"
  },
  "0x6f57c7b0": {
   "handle": "0x6fbe9dc0",
   "tag": ".?AVCAbilityTaunt@@",
   "sha256": "4e7f43d7066a7460256998eb4344d0a2967d96f459dc22b1452cfd340b0dcf6c",
   "host": "0x6f567590"
  },
  "0x6f57c7c0": {
   "handle": "0x6fbe9df0",
   "tag": ".?AVCAbilityThorns@@",
   "sha256": "4b3631795a7d850222f7561173b8b4706d44c21f442ec8fd094d84786f0908c6",
   "host": "0x6f5675b0"
  },
  "0x6f57c7d0": {
   "handle": "0x6fbe9e08",
   "tag": ".?AVCAbilityThornyShield@@",
   "sha256": "006adf49f0c829c59336df43c690975cee188adced236ac8a29df34eddc8148c",
   "host": "0x6f5675d0"
  },
  "0x6f57c7e0": {
   "handle": "0x6fbe9e68",
   "tag": ".?AVCAbilityThunderBolt@@",
   "sha256": "5a2832aac4a5437b0079f5d870e25ce00ddbd30fb94a77389f2c9184c0f9b9c8",
   "host": "0x6f5675f0"
  },
  "0x6f57c7f0": {
   "handle": "0x6fbe9ee0",
   "tag": ".?AVCAbilityThunderClap@@",
   "sha256": "354f8830ca0e7dd246c5d6eabad81e458dfb3ed992481bd7d3361e4b789711c9",
   "host": "0x6f567610"
  },
  "0x6f57c800": {
   "handle": "0x6fbea07c",
   "tag": ".?AVCAbilityTornado@@",
   "sha256": "6cc18d741cf7a25aaeba7dcf1e80950f58a7b6ed4942289063c2289691ea5355",
   "host": "0x6f567630"
  },
  "0x6f57c810": {
   "handle": "0x6fbea0c4",
   "tag": ".?AVCAbilityTornadoDamage@@",
   "sha256": "fcac6eccbc28a8d6ffd4e0bd4dd80c591eb91b7296bd168c9480444437a8d5a2",
   "host": "0x6f567650"
  },
  "0x6f57c820": {
   "handle": "0x6fbea0f4",
   "tag": ".?AVCAbilityTornadoSpin@@",
   "sha256": "9bbca7f1e32e1a1c20ec37a36d8c5dbce75fe8c71c332af75bc5a7050d0eae5d",
   "host": "0x6f567670"
  },
  "0x6f57c830": {
   "handle": "0x6fbea0ac",
   "tag": ".?AVCAbilityTornadoWander@@",
   "sha256": "2c328ab5bc6e0553fae793d9d0eee7ac6f0a0343dbaa033b4f791c53657775c5",
   "host": "0x6f567690"
  },
  "0x6f57c840": {
   "handle": "0x6fbea7fc",
   "tag": ".?AVCAbilityTrain@@",
   "sha256": "7a1febfc0368f1c8b22a85c7f3a4d2f62c0e397da400f0910621da787eab7bc7",
   "host": "0x6f5676b0"
  },
  "0x6f57c850": {
   "handle": "0x6fbea16c",
   "tag": ".?AVCAbilityTranquility@@",
   "sha256": "9f246518139c7b452e92d6239a9e8d9433e523c0abeff745c2b8ceb9f1ef0854",
   "host": "0x6f5676d0"
  },
  "0x6f57c860": {
   "handle": "0x6fbea13c",
   "tag": ".?AVCAbilityTranquilityRegen@@",
   "sha256": "b6143a36f607e83298224c020d11892801ff9b19055b27a6b2d93717ddba3df6",
   "host": "0x6f5676f0"
  },
  "0x6f57c870": {
   "handle": "0x6fbea230",
   "tag": ".?AVCAbilityUnholyFrenzy@@",
   "sha256": "1c44206b5a197995ffb7568d4ccc78ae47969d2c806fd3de90eeadf039479714",
   "host": "0x6f567710"
  },
  "0x6f57c880": {
   "handle": "0x6fbea260",
   "tag": ".?AVCAbilityUnsummon@@",
   "sha256": "bb4f929fcd3535e7fc1cd6c306eb61522421e1d558d1709b2348a45c4d85c5d8",
   "host": "0x6f567730"
  },
  "0x6f57c890": {
   "handle": "0x6fbea89c",
   "tag": ".?AVCAbilityUpgrade@@",
   "sha256": "ec5d6137cddfbbc812abdfaa83dd1f10171fa83c5e6ea20c1effc25fada14a7f",
   "host": "0x6f567750"
  },
  "0x6f57c8a0": {
   "handle": "0x6fbea8b4",
   "tag": ".?AVCAbilityUpgradeInProgress@@",
   "sha256": "c2b5abef1e99b5717d63e5d55e455430f85307f4e171c0f0ff7a00284ceb3d68",
   "host": "0x6f567770"
  },
  "0x6f57c8b0": {
   "handle": "0x6fbea278",
   "tag": ".?AVCAbilityVoodoo@@",
   "sha256": "8000e32e6ca6f8e3b139058d47ef747a2e74d87ad7d41d5bc44f309c9832726b",
   "host": "0x6f567790"
  },
  "0x6f57c8c0": {
   "handle": "0x6fbea2c0",
   "tag": ".?AVCAbilityWander@@",
   "sha256": "5b9dd3107b4994e2ec96b58a0f88b7bf9ca2c047b5a7ecce62a6bd2881c36517",
   "host": "0x6f5677b0"
  },
  "0x6f57c8d0": {
   "handle": "0x6fbea344",
   "tag": ".?AVCAbilityWarStomp@@",
   "sha256": "c00d433fffa0d9e45307f767c93736d75a05b1440f97834f90f74545d604a622",
   "host": "0x6f5677d0"
  },
  "0x6f57c8e0": {
   "handle": "0x6fbea2e4",
   "tag": ".?AVCAbilityWard@@",
   "sha256": "f72f1ad42026e4865f92ebde0a8adcf79662f8456b049f095753cf1581ae6434",
   "host": "0x6f5677f0"
  },
  "0x6f57c8f0": {
   "handle": "0x6fbea374",
   "tag": ".?AVCAbilityWaterElemental@@",
   "sha256": "6c314bc7f075337101f9c7bb05ac7433efa0a9bfdc7f531ee863112733be6fb5",
   "host": "0x6f567810"
  },
  "0x6f57c900": {
   "handle": "0x6fbea38c",
   "tag": ".?AVCAbilityWateryMinion@@",
   "sha256": "cc73a272a01177f3dadc1f1b8fc1cdc29e130bf489811268b9187db9bfa5ed6a",
   "host": "0x6f567830"
  },
  "0x6f57c910": {
   "handle": "0x6fbea494",
   "tag": ".?AVCAbilityWhirlwind@@",
   "sha256": "b8d65420dfb22f2d6d917ec36fcb86bde4f92ad0b5a2cbd35894405d1b155745",
   "host": "0x6f567850"
  },
  "0x6f57c920": {
   "handle": "0x6fbea4c8",
   "tag": ".?AVCAbilityWindWalk@@",
   "sha256": "18a535d5659b8f19e12f6d8754ee7969de813d0a1f2caec425442d5d953acc47",
   "host": "0x6f567870"
  },
  "0x6f57c930": {
   "handle": "0x6fbea4e0",
   "tag": ".?AVCAbilityWispHarvest@@",
   "sha256": "f507ea53b1ee60ca7e0efe8ab86b81f2cbddd845fef2d16e7a9672cb67635b70",
   "host": "0x6f567890"
  },
  "0x6f57c940": {
   "handle": "0x6fbea604",
   "tag": ".?AVCArtilleryBallsOfFire@@",
   "sha256": "39b9e8552f55525c40a5807421f71f496d92225c95dd347f92dce5b2b324e1c7",
   "host": "0x6f5678b0"
  },
  "0x6f57c950": {
   "handle": "0x6fbe9fd0",
   "tag": ".?AVCArtilleryClusterRockets@@",
   "sha256": "01ca838dc0e17f58c91dcd6b5f431d3e5cc9aa6a621ac4930864f80418b9a438",
   "host": "0x6f5678d0"
  },
  "0x6f57c960": {
   "handle": "0x6fbea5d4",
   "tag": ".?AVCArtilleryFragShards@@",
   "sha256": "28bc03796d1483d01d25c9fc11cd9f30ca904af36edef316c19d544c98e2cc04",
   "host": "0x6f5678f0"
  },
  "0x6f57c970": {
   "handle": "0x6fbea79c",
   "tag": ".?AVCArtilleryFrostBreath@@",
   "sha256": "88f9baeef18749fde4ebe3cd2cec01a729a410fee4f09d3cfb59fe9501790729",
   "host": "0x6f567910"
  },
  "0x6f57c980": {
   "handle": "0x6fbea64c",
   "tag": ".?AVCBuffBallsOfFire@@",
   "sha256": "565afc4c38f62b3b4ff4485251b5aff2dd8d36c2f04a08ecac3b5856c5ab8871",
   "host": "0x6f567930"
  },
  "0x6f57c990": {
   "handle": "0x6fbe9fa0",
   "tag": ".?AVCBuffClockworkGoblin@@",
   "sha256": "952c9512b3c5637ecb90e101a9b16eeac9881ce37c5f040ebe52c4b81327d117",
   "host": "0x6f567950"
  },
  "0x6f57c9a0": {
   "handle": "0x6fbea000",
   "tag": ".?AVCBuffClusterRockets@@",
   "sha256": "abdd6c870428baa434d38c12c76ba45eb6d9a4db234ef003f18e9836fe005eb9",
   "host": "0x6f567970"
  },
  "0x6f57c9b0": {
   "handle": "0x6fbea67c",
   "tag": ".?AVCBuffCorrosiveBreath@@",
   "sha256": "f5da31e38566d9809aaeb2300ee3fcc65fc24e3897fb028fe7ff0797d6fab798",
   "host": "0x6f567990"
  },
  "0x6f57c9c0": {
   "handle": "0x6fbe9ef8",
   "tag": ".?AVCBuffCreepThunderClap@@",
   "sha256": "47d4a779d7eba486f94f32a8710f1dd46a934473c2fdca40807b855bb9b5be8f",
   "host": "0x6f5679b0"
  },
  "0x6f57c9d0": {
   "handle": "0x6fbea030",
   "tag": ".?AVCBuffEngineeringUpgrade@@",
   "sha256": "215416c2045c00cdab719d8b1070f769af2b19cbaf7534f2702aec4b427d20b9",
   "host": "0x6f5679d0"
  },
  "0x6f57c9e0": {
   "handle": "0x6fbe9f70",
   "tag": ".?AVCBuffFactory@@",
   "sha256": "8153def05e57619a212b5fa0d87f88a837846c7917c77700f75abb61a6cde057",
   "host": "0x6f5679f0"
  },
  "0x6f57c9f0": {
   "handle": "0x6fbea6dc",
   "tag": ".?AVCBuffFreezingBreath@@",
   "sha256": "225dbf0173d3c11b7d90fcfa439ccbabedea39fd7397f5f0d9493fe276160aa3",
   "host": "0x6f567a10"
  },
  "0x6f57ca00": {
   "handle": "0x6fbea314",
   "tag": ".?AVCBuffItemMonsterLure@@",
   "sha256": "c9be86fc27e4dd60abd31d3903c3b9335155fee26cd2d27403c8893dff9f2b00",
   "host": "0x6f567a30"
  },
  "0x6f57ca10": {
   "handle": "0x6fbea73c",
   "tag": ".?AVCBuffLiquidFire@@",
   "sha256": "8128f241c148a61dd4535f4cabc5ac6056508ee3f14900e6b4983dfff96adbc8",
   "host": "0x6f567a50"
  },
  "0x6f57ca20": {
   "handle": "0x6fbea3d4",
   "tag": ".?AVCBuffMechanicalCritter@@",
   "sha256": "77d75c0788eb005685306e81d026cc54c2e39ee66784762086e27a5428a8acd2",
   "host": "0x6f567a70"
  },
  "0x6f57ca30": {
   "handle": "0x6fbea404",
   "tag": ".?AVCBuffSummonGrizzly@@",
   "sha256": "fd9babf584b6782d3f20c2a96e06599f1591469bd1dad9ceff9ba8553168c83b",
   "host": "0x6f567a90"
  },
  "0x6f57ca40": {
   "handle": "0x6fbea434",
   "tag": ".?AVCBuffSummonQuillbeast@@",
   "sha256": "c5fb4a35e57e52ceb4e0f6ea982c32e65a0f281bedddcc77265899ca7e9b13b6",
   "host": "0x6f567ab0"
  },
  "0x6f57ca50": {
   "handle": "0x6fbea464",
   "tag": ".?AVCBuffSummonWarEagle@@",
   "sha256": "0e15e9c44a687f1e4888bf8ee16c34e10edcd95d1198b75ce6f1c640c8244bc3",
   "host": "0x6f567ad0"
  },
  "0x6f57ca60": {
   "handle": "0x6fbe9dd8",
   "tag": ".?AVCBuffTaunt@@",
   "sha256": "3f240fe0a26c864302c6a10b46c0c2696ce6486d546d1d46996ede8ba36f9d4b",
   "host": "0x6f567af0"
  },
  "0x6f57ca70": {
   "handle": "0x6fbe9e20",
   "tag": ".?AVCBuffThornyShield@@",
   "sha256": "b55d3e27c748c8ec2cd1f35299dccc841553b017103ab78803541087414137fb",
   "host": "0x6f567b10"
  },
  "0x6f57ca80": {
   "handle": "0x6fbe9ec8",
   "tag": ".?AVCBuffThunderClap@@",
   "sha256": "5798c577bce391e8876986a9ed1e66309ca959105cc673b204ff9154d2555d55",
   "host": "0x6f567b30"
  },
  "0x6f57ca90": {
   "handle": "0x6fbea094",
   "tag": ".?AVCBuffTornado@@",
   "sha256": "f6f30efe4223c545c3a53eb1f00b0796db919a85b92d09995849dfe3daeb59de",
   "host": "0x6f567b50"
  },
  "0x6f57caa0": {
   "handle": "0x6fbea0dc",
   "tag": ".?AVCBuffTornadoDamageAoe@@",
   "sha256": "024fde03415aa08f652f4db6bd60b74de44a488fe8f82162512e130f84af9226",
   "host": "0x6f567b70"
  },
  "0x6f57cab0": {
   "handle": "0x6fbea10c",
   "tag": ".?AVCBuffTornadoSpin@@",
   "sha256": "09c6c94759f0bddbfe155c9aba7e3a58553e67df6620b9e9379cdb62e83b8e19",
   "host": "0x6f567b90"
  },
  "0x6f57cac0": {
   "handle": "0x6fbea124",
   "tag": ".?AVCBuffTornadoSpinAoe@@",
   "sha256": "013b4a709b009c8d2a6f1a2e144b1714c1cdb8923beca5c5bc1bf5260a661387",
   "host": "0x6f567bb0"
  },
  "0x6f57cad0": {
   "handle": "0x6fbea218",
   "tag": ".?AVCBuffUnholyFrenzy@@",
   "sha256": "e8394cf9c64be9a33581d2e7d4dac5d933d3e554150baacd85cd91e24d72ccb8",
   "host": "0x6f567bd0"
  },
  "0x6f57cae0": {
   "handle": "0x6fbea248",
   "tag": ".?AVCBuffUnsummon@@",
   "sha256": "339e56042fdccc19c24d0ce1f0dd53d43d7c15f63d9b999438601430bffd4bc9",
   "host": "0x6f567bf0"
  },
  "0x6f57caf0": {
   "handle": "0x6fbea290",
   "tag": ".?AVCBuffVoodoo@@",
   "sha256": "2ae6836f585ffc58fd1d1856cef041e1a66badafb6b76da4213a63fa465e2449",
   "host": "0x6f567c10"
  },
  "0x6f57cb00": {
   "handle": "0x6fbea2a8",
   "tag": ".?AVCBuffVoodooCaster@@",
   "sha256": "829a8de04cad6d9790cffe9e43bd091d7fa47e7f3f398395d56ecd2fd19360b2",
   "host": "0x6f567c30"
  },
  "0x6f57cb10": {
   "handle": "0x6fbea2fc",
   "tag": ".?AVCBuffWard@@",
   "sha256": "4ded8ce57d7957d6d467268ffdb3abb45eee9b05abcae2278617210b762230d5",
   "host": "0x6f567c50"
  },
  "0x6f57cb20": {
   "handle": "0x6fbea35c",
   "tag": ".?AVCBuffWaterElemental@@",
   "sha256": "caa27ff7263ea69abaa577340cc60812356365715db86f902ecc5f4268edfd96",
   "host": "0x6f567c70"
  },
  "0x6f57cb30": {
   "handle": "0x6fbea3a4",
   "tag": ".?AVCBuffWateryMinion@@",
   "sha256": "98720f47dbb11e13e98691e82176aa48c82195c2b433fd192584d62a6b2fe36a",
   "host": "0x6f567c90"
  },
  "0x6f57cb40": {
   "handle": "0x6fbea47c",
   "tag": ".?AVCBuffWhirlwindAoe@@",
   "sha256": "78e504754ccaa664d1c3b1caae25dafe63d534396a94d056382df5008a0838a5",
   "host": "0x6f567cb0"
  },
  "0x6f57cb50": {
   "handle": "0x6fbea4b0",
   "tag": ".?AVCBuffWindWalk@@",
   "sha256": "93f010e54413978e0b4bfebdc12dc5c7cf2072d0e1a8939849ce6bd85ef7c284",
   "host": "0x6f567cd0"
  },
  "0x6f57cb60": {
   "handle": "0x6fbea634",
   "tag": ".?AVCEffectBallsOfFire@@",
   "sha256": "7e55fe7c600e9934cdc999bd7bb63a620d7209dfac4173a225c10d93597835de",
   "host": "0x6f567cf0"
  },
  "0x6f57cb70": {
   "handle": "0x6fbe9fe8",
   "tag": ".?AVCEffectClusterRockets@@",
   "sha256": "fba39c179c612b9248dbfa8d7a52930a2f714eaa048aafb429af99e370e41693",
   "host": "0x6f567d10"
  },
  "0x6f57cb80": {
   "handle": "0x6fbea1e4",
   "tag": ".?AVCEffectMonsoon@@",
   "sha256": "d62440ae37116646c302c7c433948c26b2a6a0f76fc42dd66737fb28c86da929",
   "host": "0x6f567d30"
  },
  "0x6f57cb90": {
   "handle": "0x6fbea19c",
   "tag": ".?AVCEffectStarfall@@",
   "sha256": "f4970b79a36d1141e7bbc9cc84d718eec1fb8f01bb1f77b1f4745162e272e30a",
   "host": "0x6f567d50"
  },
  "0x6f57cba0": {
   "handle": "0x6fbea154",
   "tag": ".?AVCEffectTranquility@@",
   "sha256": "d2d6607e3c4a93a26f474d868a218367d940bc1cd73fe4db4db4f8c42ca01a8b",
   "host": "0x6f567d70"
  },
  "0x6f57cbb0": {
   "handle": "0x6fbea61c",
   "tag": ".?AVCMissileBallsOfFire@@",
   "sha256": "10c749cf48ab2637e0266e2690e1cb426b975caa4617c8b4e9d36c2d229fc309",
   "host": "0x6f567d90"
  },
  "0x6f57cbc0": {
   "handle": "0x6fbea694",
   "tag": ".?AVCMissileCorrosiveBreath@@",
   "sha256": "8a7c7a009bb9576e92a38cd4a2e4e927e4f1cd9b501f742b9d307ad8686e4c3c",
   "host": "0x6f567db0"
  },
  "0x6f57cbd0": {
   "handle": "0x6fbea6ac",
   "tag": ".?AVCMissileCorrosiveBreathSplash@@",
   "sha256": "96e166e8b9b3fcb44bf3bfca9038d1fd63a9f8991f7797a06c2c68566cb0b47b",
   "host": "0x6f567dd0"
  },
  "0x6f57cbe0": {
   "handle": "0x6fbea574",
   "tag": ".?AVCMissileFeedback@@",
   "sha256": "2e42d1b87f5787f5c4f7083734c4e4770519505c274b295a7a5a953caeb287d0",
   "host": "0x6f567df0"
  },
  "0x6f57cbf0": {
   "handle": "0x6fbea6f4",
   "tag": ".?AVCMissileFreezingBreath@@",
   "sha256": "37cb9d90cd67f10e04b49b97618024f6680994df61adc1f9deb35271992f5058",
   "host": "0x6f567e10"
  },
  "0x6f57cc00": {
   "handle": "0x6fbea70c",
   "tag": ".?AVCMissileFreezingBreathSplash@@",
   "sha256": "9fb70f10659f9dcd2c9464b672fc46e68bed3596822d17cec584bb43df29561f",
   "host": "0x6f567e30"
  },
  "0x6f57cc10": {
   "handle": "0x6fbea7b4",
   "tag": ".?AVCMissileFrostBreath@@",
   "sha256": "913d8f38bfc51050cc98e104b900ee27ebc6e55406218ee19edc467314ff1121",
   "host": "0x6f567e50"
  },
  "0x6f57cc20": {
   "handle": "0x6fbea754",
   "tag": ".?AVCMissileLiquidFire@@",
   "sha256": "28490edc47f2d293a550f18bcb196cd07ee3eabbc458cf9fbde0fa730d616e77",
   "host": "0x6f567e70"
  },
  "0x6f57cc30": {
   "handle": "0x6fbea76c",
   "tag": ".?AVCMissileLiquidFireSplash@@",
   "sha256": "3c5601cabd71194a6b13bfa05d457fbd1c499199727445357a544ebb75d01a6b",
   "host": "0x6f567e90"
  },
  "0x6f57cc40": {
   "handle": "0x6fbe9f58",
   "tag": ".?AVCMissileSummonFactory@@",
   "sha256": "5b63242a500766d817b0fd5ca80feb5614863da0ab2823d748052fd984762011",
   "host": "0x6f567eb0"
  },
  "0x6f57cc50": {
   "handle": "0x6fbe9e38",
   "tag": ".?AVCMissileThunderBolt@@",
   "sha256": "9aeb42dceb1ce652c0646ba0ca371324be88da0a7d8d2d3fe5315721d9cb2768",
   "host": "0x6f567ed0"
  },
  "0x6f57cc60": {
   "handle": "0x6fbe9e50",
   "tag": ".?AVCMissileThunderBoltTwo@@",
   "sha256": "caa5c21087af5c1360143050e6a55000d6a36c9b94d911a236bc4c2ca74b0979",
   "host": "0x6f567ef0"
  },
  "0x6f5c7550": {
   "handle": "0x6fbea97c",
   "tag": ".?AVCAbilityAbsorb@@",
   "sha256": "23af3f6f194cc5d2c6ae0fc48688d556740ee277f5e4b7582ac6abe99c1507dc",
   "host": "0x6f5aea80"
  },
  "0x6f5c7560": {
   "handle": "0x6fbeaf04",
   "tag": ".?AVCAbilityCorporealForm@@",
   "sha256": "553021f6338a69fd3be4d2e6b76ce2ccff335faf4a4f1a1ffbe384edfc170c08",
   "host": "0x6f5aeaa0"
  },
  "0x6f5c7570": {
   "handle": "0x6fbeaa84",
   "tag": ".?AVCAbilityCreepDevour@@",
   "sha256": "d564fbd75f7638a34c22047d1b69fb9aa2bdb23eb1c82d791f9fa8b28555519f",
   "host": "0x6f5aeac0"
  },
  "0x6f5c7580": {
   "handle": "0x6fbeaf4c",
   "tag": ".?AVCAbilityCurse@@",
   "sha256": "83867f1f9d49e32df12b40ecb7c1ef1f41ad041101dab3b89c14ae02e680773f",
   "host": "0x6f5aeae0"
  },
  "0x6f5c7590": {
   "handle": "0x6fbea934",
   "tag": ".?AVCAbilityDarkRitual@@",
   "sha256": "5432f1dc785c7acd33cd4744f767764f0256920a05bc642ccbfa0297c38f7285",
   "host": "0x6f5aeb00"
  },
  "0x6f5c75a0": {
   "handle": "0x6fbea91c",
   "tag": ".?AVCAbilityDeathAndDecay@@",
   "sha256": "cff9b2c7f1f6be1c6c43eba94d328cfa019e39a1a9e33b9dd645e115b58d0e7e",
   "host": "0x6f5aeb20"
  },
  "0x6f5c75b0": {
   "handle": "0x6fbeb554",
   "tag": ".?AVCAbilityDeathCoil@@",
   "sha256": "ab733000ddd3f71c0b5bcf90d60288ed41e6cac469930f7c633f830b1a0da7fc",
   "host": "0x6f5aeb40"
  },
  "0x6f5c75c0": {
   "handle": "0x6fbea94c",
   "tag": ".?AVCAbilityDeathPact@@",
   "sha256": "bb145b63e89d861ca24ff54e706bcf0b093967df5b6ad107f490288bf15f3049",
   "host": "0x6f5aeb60"
  },
  "0x6f5c75d0": {
   "handle": "0x6fbeb0fc",
   "tag": ".?AVCAbilityDeathSpawn@@",
   "sha256": "1420310aae8115080d9b1af5f6dd7ce963293022cea3b542803a04aa57f43ce2",
   "host": "0x6f5aeb80"
  },
  "0x6f5c75e0": {
   "handle": "0x6fbeb114",
   "tag": ".?AVCAbilityDeathSpawnSpider@@",
   "sha256": "47f0f9b65c0cde8287a7e65e681e48c29a1118639732658a65b7d5822a4343d2",
   "host": "0x6f5aeba0"
  },
  "0x6f5c75f0": {
   "handle": "0x6fbeb12c",
   "tag": ".?AVCAbilityDeathSpawnSpiderling@@",
   "sha256": "21c3032e0a19faef78f466b5f695f1f07378bb124a2df820068b2d5a402d9eb8",
   "host": "0x6f5aebc0"
  },
  "0x6f5c7600": {
   "handle": "0x6fbea9ac",
   "tag": ".?AVCAbilityDefend@@",
   "sha256": "2414e69bbd13d43dba81756eaac4517e69aec8097cfa13164ec04cbe893fccb2",
   "host": "0x6f5aebe0"
  },
  "0x6f5c7610": {
   "handle": "0x6fbeaa6c",
   "tag": ".?AVCAbilityDevour@@",
   "sha256": "4f37cb018c4791ed1c5917a17adf7339b90d9331f09787880b2b753b8ee2c0f3",
   "host": "0x6f5aec00"
  },
  "0x6f5c7620": {
   "handle": "0x6fbeaa54",
   "tag": ".?AVCAbilityDevourCargo@@",
   "sha256": "dc1fc38e4b0ca92921a646c9697e5320b6fdf1ff3c6b64c12bbeb1207ff30243",
   "host": "0x6f5aec20"
  },
  "0x6f5c7630": {
   "handle": "0x6fbeaa9c",
   "tag": ".?AVCAbilityDevourMagic@@",
   "sha256": "b33f58ef92cc880256a0f07dfa6fd3814d98a4984532d74d0e7ceb7321e830b0",
   "host": "0x6f5aec40"
  },
  "0x6f5c7640": {
   "handle": "0x6fbeaae4",
   "tag": ".?AVCAbilityDivineShield@@",
   "sha256": "b45d5e3ac02298e52bf3d219ee8f97dae184cebb4e20612b8dd097eb2803d9b4",
   "host": "0x6f5aec60"
  },
  "0x6f5c7650": {
   "handle": "0x6fbeaafc",
   "tag": ".?AVCAbilityDoom@@",
   "sha256": "c3e2f2d322e0b047b7cd1bc89783528c7afdb53ad4b4f0de614acfe2c75ed7b0",
   "host": "0x6f5aec80"
  },
  "0x6f5c7660": {
   "handle": "0x6fbeac34",
   "tag": ".?AVCAbilityDrain@@",
   "sha256": "967093453fe2f7df9204e617361a99fbd2f1fbfe6ae5c4e20a28bd70136153c0",
   "host": "0x6f5aeca0"
  },
  "0x6f5c7670": {
   "handle": "0x6fbeac7c",
   "tag": ".?AVCAbilityDrunkenHaze@@",
   "sha256": "205dc9ce279d5646705079e1b484cb85fb6bcca58e411f9070772eb54c61935b",
   "host": "0x6f5aecc0"
  },
  "0x6f5c7680": {
   "handle": "0x6fbeacdc",
   "tag": ".?AVCAbilityEarthquake@@",
   "sha256": "6f4642a4d86c75f70fa7621d4ce9319d94f7de2876e4511fbf7edcfee11b3057",
   "host": "0x6f5aece0"
  },
  "0x6f5c7690": {
   "handle": "0x6fbeacf4",
   "tag": ".?AVCAbilityEatTree@@",
   "sha256": "9e709bd0df35828ff6b3e0c3aa930a267fba52e7a6bd78a743f86a1633349f90",
   "host": "0x6f5aed00"
  },
  "0x6f5c76a0": {
   "handle": "0x6fbead54",
   "tag": ".?AVCAbilityElementalFury@@",
   "sha256": "00878bae05b4c349284db5099ca2c1830c63c72f7bad4e98ae06463e767e61ad",
   "host": "0x6f5aed20"
  },
  "0x6f5c76b0": {
   "handle": "0x6fbeadfc",
   "tag": ".?AVCAbilityEnsnare@@",
   "sha256": "5711e2fd5c412e58c74e6e52cc518176d30b8ac32c8243e3eec252ae483691f0",
   "host": "0x6f5aed40"
  },
  "0x6f5c76c0": {
   "handle": "0x6fbeaebc",
   "tag": ".?AVCAbilityEntanglingRoots@@",
   "sha256": "5e37e631ba815436f97bc0ca57e76b862af27ec25e485cbe35e47d99913b12b2",
   "host": "0x6f5aed60"
  },
  "0x6f5c76d0": {
   "handle": "0x6fbeaed4",
   "tag": ".?AVCAbilityEthereal@@",
   "sha256": "ca71401b22b3d07e3dc3c95971457427f64c2941fe26849b462ebe997fd9007a",
   "host": "0x6f5aed80"
  },
  "0x6f5c76e0": {
   "handle": "0x6fbeaeec",
   "tag": ".?AVCAbilityEtherealForm@@",
   "sha256": "3d41f5dee02878526c5100a10bae1d8314908fc59f8ea3b51bbbfb8faf7444a4",
   "host": "0x6f5aeda0"
  },
  "0x6f5c76f0": {
   "handle": "0x6fbeaf34",
   "tag": ".?AVCAbilityEvasion@@",
   "sha256": "fe9e6555910abd4ee9b04ced082ac8fd3d3e5bb2cbf44b7a87a8d8ef1f76d9fd",
   "host": "0x6f5aedc0"
  },
  "0x6f5c7700": {
   "handle": "0x6fbeaf94",
   "tag": ".?AVCAbilityEvilEye@@",
   "sha256": "fe09a097d25c6e5e495e4d326aa34a3e738c19a25b6ad50a2180458f8bd01483",
   "host": "0x6f5aede0"
  },
  "0x6f5c7710": {
   "handle": "0x6fbeafac",
   "tag": ".?AVCAbilityExhume@@",
   "sha256": "fdeeda4d053a10366b2edf3e4e7044cf80251e794a062aa7b1becb7845b1d2a2",
   "host": "0x6f5aee00"
  },
  "0x6f5c7720": {
   "handle": "0x6fbeafdc",
   "tag": ".?AVCAbilityFaerieFire@@",
   "sha256": "82a17a06bfc9f9ce3d2ac7ea663a065cea670bc87f4a30cdc833d503f517e017",
   "host": "0x6f5aee20"
  },
  "0x6f5c7730": {
   "handle": "0x6fbeb024",
   "tag": ".?AVCAbilityFanOfKnives@@",
   "sha256": "f5b4452c8c64a314293330f87133c491845c983c9d9f190c677e81846e417008",
   "host": "0x6f5aee40"
  },
  "0x6f5c7740": {
   "handle": "0x6fbeb054",
   "tag": ".?AVCAbilityFigurine@@",
   "sha256": "792c629e67cf00e6cfdc845115aaeb552cb3ad0f98703068e070c9b61f075a26",
   "host": "0x6f5aee60"
  },
  "0x6f5c7750": {
   "handle": "0x6fbeb0b4",
   "tag": ".?AVCAbilityFigurineDoomGuard@@",
   "sha256": "b257e093ba18c92d5e775d4cfb9d20f3f0fcb41dfb76f5e99a0985187a06f682",
   "host": "0x6f5aee80"
  },
  "0x6f5c7770": {
   "handle": "0x6fbeb06c",
   "tag": ".?AVCAbilityFigurineFurbolg@@",
   "sha256": "a433ac12bb4bfddfb74bb4d7c5d6c47fa88e8f26832ab31c87da49fed4f55f4f",
   "host": "0x6f5aeec0"
  },
  "0x6f5c7780": {
   "handle": "0x6fbeb084",
   "tag": ".?AVCAbilityFigurineRedDrake@@",
   "sha256": "0b80199d8ed27539a3c5dee05768b026a736bb5d3b0a7b26e77b2e3b3796aca4",
   "host": "0x6f5aeee0"
  },
  "0x6f5c7790": {
   "handle": "0x6fbeb09c",
   "tag": ".?AVCAbilityFigurineRockGolem@@",
   "sha256": "0781c4e8575ec35ded6b546590b24a528a79df390ad9edf616aa795550f34bc0",
   "host": "0x6f5aef00"
  },
  "0x6f5c77a0": {
   "handle": "0x6fbeb0e4",
   "tag": ".?AVCAbilityFigurineSkeleton@@",
   "sha256": "41e67784d51923071801cf5e330d73707b1648659ab65aed73bdf336551e7104",
   "host": "0x6f5aef20"
  },
  "0x6f5c77b0": {
   "handle": "0x6fbeb2e0",
   "tag": ".?AVCAbilityFlameStrike@@",
   "sha256": "a863b638d69a3b57e39f37acf204200a7dbcdf6aedb99139423561923bf53adf",
   "host": "0x6f5aef40"
  },
  "0x6f5c77c0": {
   "handle": "0x6fbeb2f8",
   "tag": ".?AVCAbilityFlamingArrows@@",
   "sha256": "ecad382046b59eeb2e804d41bfc166f13bb1ba5bc3b577f3d4095a1841511ef2",
   "host": "0x6f5aef60"
  },
  "0x6f5c77d0": {
   "handle": "0x6fbeb310",
   "tag": ".?AVCAbilityFlamingAttack@@",
   "sha256": "17127f167d30c7c3b07759c7ed2673a9c64452811b7496241716ec661c36d232",
   "host": "0x6f5aef80"
  },
  "0x6f5c77e0": {
   "handle": "0x6fbeb340",
   "tag": ".?AVCAbilityFlare@@",
   "sha256": "f2d061ae45b923ddad9a11f628a8b2c4783e5780b26eb6e207e63867f0e61def",
   "host": "0x6f5aefa0"
  },
  "0x6f5c77f0": {
   "handle": "0x6fbeb388",
   "tag": ".?AVCAbilityForceOfNature@@",
   "sha256": "9c53c6f491a4ee8567ff92a605033d796f781b4c8f11defde2187fbf226125f4",
   "host": "0x6f5aefc0"
  },
  "0x6f5c7800": {
   "handle": "0x6fbeb3a0",
   "tag": ".?AVCAbilityForkedLightning@@",
   "sha256": "c2cb1db236d8f9542501cc30b504b085c704c238e257edea066ad3150b3b6009",
   "host": "0x6f5aefe0"
  },
  "0x6f5c7810": {
   "handle": "0x6fbeb3e8",
   "tag": ".?AVCAbilityFrostArmor@@",
   "sha256": "8d00acb2fe361bf83c77736f940949b7d7bdbdeff37f7be4545bd8992eacdfd9",
   "host": "0x6f5af000"
  },
  "0x6f5c7820": {
   "handle": "0x6fbeb400",
   "tag": ".?AVCAbilityFrostArmorAuto@@",
   "sha256": "46ddc55d8b1feeabbbcb5bff9c1b91c97de621a7f9f78688250c6cb4e4f1fe5f",
   "host": "0x6f5af020"
  },
  "0x6f5c7830": {
   "handle": "0x6fbeb418",
   "tag": ".?AVCAbilityGlyph@@",
   "sha256": "035f5885d7751b7e3949fa62d01547c7abb88c689468f6a9b6e161bcae13a39e",
   "host": "0x6f5af040"
  },
  "0x6f5c7840": {
   "handle": "0x6fbeb460",
   "tag": ".?AVCAbilityGoldMine@@",
   "sha256": "b8ca7aaf299c7c35a77fce92faa0752836f131c700e42ea2176190c51f8d386d",
   "host": "0x6f5af060"
  },
  "0x6f5c7850": {
   "handle": "0x6fbeb448",
   "tag": ".?AVCAbilityGoldMineBase@@",
   "sha256": "9ea92eca7d4cc7272bf3772a70eb961a71d0d4f80d6d74135daba34128927c66",
   "host": "0x6f5af080"
  },
  "0x6f5c7860": {
   "handle": "0x6fbead24",
   "tag": ".?AVCAbilityGrabTree@@",
   "sha256": "d54f247755a2e37c4f3281f92cbc48db5f6f70bb9382de93857a6deefa3162fd",
   "host": "0x6f5af0a0"
  },
  "0x6f5c7870": {
   "handle": "0x6fbeb47c",
   "tag": ".?AVCAbilityGraveyard@@",
   "sha256": "1df1aa119e985308af173f3bf2a3dcc153045f04c2d6c2c44b1b03b2ff1630d1",
   "host": "0x6f5af0c0"
  },
  "0x6f5c7880": {
   "handle": "0x6fbeb494",
   "tag": ".?AVCAbilityGraveyardCorpse@@",
   "sha256": "4cbbe9ff58d27bdaaf33493d18c706fef381f0fb574da35b666967a202f57ede",
   "host": "0x6f5af0e0"
  },
  "0x6f5c7890": {
   "handle": "0x6fbeb4ac",
   "tag": ".?AVCAbilityHealingWard@@",
   "sha256": "81684df9936db79e1f5e800878a95c60b80ed5ffcdaf6bbadcc1337f0896761b",
   "host": "0x6f5af100"
  },
  "0x6f5c78a0": {
   "handle": "0x6fbeb4dc",
   "tag": ".?AVCAbilityHealingWave@@",
   "sha256": "f81d876dd397c225a0c88f8235e30e7376cb0bc910863411de622bd86c946a0b",
   "host": "0x6f5af120"
  },
  "0x6f5c78b0": {
   "handle": "0x6fbeb4f4",
   "tag": ".?AVCAbilityHex@@",
   "sha256": "33f4e9d58eb6581682823d51517a428433e5f38350675516b82172628e81e766",
   "host": "0x6f5af140"
  },
  "0x6f5c78c0": {
   "handle": "0x6fbeb524",
   "tag": ".?AVCAbilityHolyBolt@@",
   "sha256": "9e46f9c741636a135ae725c23ba64a70b9d5d996e2e3f78cf5ae4ca48bfa876e",
   "host": "0x6f5af160"
  },
  "0x6f5c78d0": {
   "handle": "0x6fbeb56c",
   "tag": ".?AVCAbilityHowlOfTerror@@",
   "sha256": "8acf6841d61cd8a8ff876baff449fc7d2595833ae4a440a7b47facda14090fc2",
   "host": "0x6f5af180"
  },
  "0x6f5c78e0": {
   "handle": "0x6fbeb144",
   "tag": ".?AVCAbilityIncinerate@@",
   "sha256": "cce576d5807df1ab4809f313be84e0216bc7144122e8c4ade0af2cd90aba0ae1",
   "host": "0x6f5af1a0"
  },
  "0x6f5c78f0": {
   "handle": "0x6fbeb15c",
   "tag": ".?AVCAbilityIncinerateArrow@@",
   "sha256": "ea964c385de556f2dde4944fb85811d16f6fc814eefcc54a50d7c22e858b1f97",
   "host": "0x6f5af1c0"
  },
  "0x6f5c7900": {
   "handle": "0x6fbea8d4",
   "tag": ".?AVCAbilityItemDamageAoe@@",
   "sha256": "fe209da46b5f326f966becd6bd516d2dfa8deb3c1a67ddb9a9fcde7ad99fb2da",
   "host": "0x6f5af1e0"
  },
  "0x6f5c7910": {
   "handle": "0x6fbeaa0c",
   "tag": ".?AVCAbilityItemDefenseAoe@@",
   "sha256": "fd9f218d21a1c836a2a6b67982a347fe39967970445a75178943ef0d8f868095",
   "host": "0x6f5af200"
  },
  "0x6f5c7920": {
   "handle": "0x6fbeb358",
   "tag": ".?AVCAbilityItemFlare@@",
   "sha256": "ace2b3ebbb460f0e34eaccb198ab87e2b12c3031cd25dae1af17e20d1f2a0819",
   "host": "0x6f5af220"
  },
  "0x6f5c7930": {
   "handle": "0x6fbeae8c",
   "tag": ".?AVCAbilityItemWeb@@",
   "sha256": "132da2acd064cc6cf9883a30eaa314b5127a15cc9514ead58c8a3b1dea6fddd1",
   "host": "0x6f5af240"
  },
  "0x6f5c7940": {
   "handle": "0x6fbeb1a4",
   "tag": ".?AVCAbilityLavaMonster@@",
   "sha256": "6312a044a66616fb8a96ffdaab33fd4e7241c679c2296d4409acf7eb133399af",
   "host": "0x6f5af260"
  },
  "0x6f5c7950": {
   "handle": "0x6fbea9c4",
   "tag": ".?AVCAbilityMagicDefense@@",
   "sha256": "6cfd1687a3c894880416c452ef64ce2836b73b0f518938969204472401d2d48f",
   "host": "0x6f5af280"
  },
  "0x6f5c7960": {
   "handle": "0x6fbea9dc",
   "tag": ".?AVCAbilityPassiveDefense@@",
   "sha256": "e6aae398ac6244402801cb8936cce26bbc1ea607d86f8133dac4c1639fd64de4",
   "host": "0x6f5af2a0"
  },
  "0x6f5c7970": {
   "handle": "0x6fbeb00c",
   "tag": ".?AVCAbilityShadowSight@@",
   "sha256": "4c77cf3e9429fa5fd58c87c61af4f33c8279c87a4f66da6eba886926b69459dc",
   "host": "0x6f5af2c0"
  },
  "0x6f5c7980": {
   "handle": "0x6fbeb1ec",
   "tag": ".?AVCAbilitySoulBurn@@",
   "sha256": "1c4e91affd779ff80a99bb5c936c76a049d417586ec0dc8f5b8d9bca15dabac9",
   "host": "0x6f5af2e0"
  },
  "0x6f5c7990": {
   "handle": "0x6fbea964",
   "tag": ".?AVCAbilitySteal@@",
   "sha256": "2628cb9fe16c4d7ec351551b7f2547699a399ba459b7312e183933c677572f2a",
   "host": "0x6f5af300"
  },
  "0x6f5c79a0": {
   "handle": "0x6fbeb21c",
   "tag": ".?AVCAbilityVolcano@@",
   "sha256": "e2d61e7093c85cc3f6aa41de65926308bc9ef55a8fc7e9cd0c7f2dcb0eac3a7f",
   "host": "0x6f5af320"
  },
  "0x6f5c79b0": {
   "handle": "0x6fbeae5c",
   "tag": ".?AVCAbilityWeb@@",
   "sha256": "e42b00d344b90d9f87df6e8ad15a94aaf18eca26d5f03348f00dc0b2f5379534",
   "host": "0x6f5af340"
  },
  "0x6f5c79c0": {
   "handle": "0x6fbeb24c",
   "tag": ".?AVCArtilleryVolcano@@",
   "sha256": "02f6c862b6f9d635be4546c01b1659f6e882f416cc4c579fee748aecb0c1a392",
   "host": "0x6f5af360"
  },
  "0x6f5c79d0": {
   "handle": "0x6fbeaf64",
   "tag": ".?AVCBuffCurse@@",
   "sha256": "bd5f34e120d15799b75de2ed6a2e67361245858335350f5c6eeb47cdd87d97a2",
   "host": "0x6f5af380"
  },
  "0x6f5c79e0": {
   "handle": "0x6fbea8ec",
   "tag": ".?AVCBuffDeathAndDecayAoe@@",
   "sha256": "09ce4c8fe38904e4262ec260b0bb79ffbc3ffee84eac788d3460518304f67e5b",
   "host": "0x6f5af3a0"
  },
  "0x6f5c79f0": {
   "handle": "0x6fbea9f4",
   "tag": ".?AVCBuffDefense@@",
   "sha256": "86956ef751b609cc1bd0400847c7c7033b87c0203a55897d36fab0e839e3157c",
   "host": "0x6f5af3c0"
  },
  "0x6f5c7a00": {
   "handle": "0x6fbeaa3c",
   "tag": ".?AVCBuffDevourVision@@",
   "sha256": "284d70c4de6c608252847f31aca010b16322e0b530d39f78108b16b0ad1bd121",
   "host": "0x6f5af3e0"
  },
  "0x6f5c7a10": {
   "handle": "0x6fbeaa24",
   "tag": ".?AVCBuffDigesting@@",
   "sha256": "9b6307b182f999ba2c19cd85c8b038354b74d09b6ead9f895402c5f4964a4ddf",
   "host": "0x6f5af400"
  },
  "0x6f5c7a20": {
   "handle": "0x6fbeaacc",
   "tag": ".?AVCBuffDivineShield@@",
   "sha256": "2507c259a91affabeb06d04aa1e5e0490f96b4d7847e837a54f66ea8f4e92a62",
   "host": "0x6f5af420"
  },
  "0x6f5c7a30": {
   "handle": "0x6fbeab2c",
   "tag": ".?AVCBuffDoom@@",
   "sha256": "dbff4cb3cf89aef87b7f9adcacfacf303c081da8d59714e4e44acd6b9f1037b1",
   "host": "0x6f5af440"
  },
  "0x6f5c7a40": {
   "handle": "0x6fbeab14",
   "tag": ".?AVCBuffDoomMinion@@",
   "sha256": "28d4b3276950def179d038b106f2ad1be823a080452cbb3edd4039233b998c2f",
   "host": "0x6f5af460"
  },
  "0x6f5c7a50": {
   "handle": "0x6fbeab5c",
   "tag": ".?AVCBuffDrainBonus@@",
   "sha256": "c239a85bff5420c846b1505a127ef06b5866603cbc2651dd17723e6070d4dab6",
   "host": "0x6f5af480"
  },
  "0x6f5c7a60": {
   "handle": "0x6fbeab74",
   "tag": ".?AVCBuffDrainBonusLife@@",
   "sha256": "95deacbe1871037e796bd122d65ca917a0c4891e9aef453c5850de4cf648fb4d",
   "host": "0x6f5af4a0"
  },
  "0x6f5c7a70": {
   "handle": "0x6fbeab8c",
   "tag": ".?AVCBuffDrainBonusMana@@",
   "sha256": "c53ba38225e98b4fb1b4817777168ac71a58199476615753ccaa590a416b3b71",
   "host": "0x6f5af4c0"
  },
  "0x6f5c7a80": {
   "handle": "0x6fbeaba4",
   "tag": ".?AVCBuffDrainCaster@@",
   "sha256": "4b30d011609fb74eb07b96b5eecdead6b1966a9f40551cc700cfe68dd9f94b2d",
   "host": "0x6f5af4e0"
  },
  "0x6f5c7a90": {
   "handle": "0x6fbeabbc",
   "tag": ".?AVCBuffDrainCasterLife@@",
   "sha256": "2e688346f23a89bd97c888014c6e63713baec6643f64f9dea74910d0ffda0165",
   "host": "0x6f5af500"
  },
  "0x6f5c7aa0": {
   "handle": "0x6fbeabd4",
   "tag": ".?AVCBuffDrainCasterMana@@",
   "sha256": "3cbe123cc6a83adc5920962261b2375693da18e50ae9f85f61b74def65219194",
   "host": "0x6f5af520"
  },
  "0x6f5c7ab0": {
   "handle": "0x6fbeabec",
   "tag": ".?AVCBuffDrainTarget@@",
   "sha256": "12f89a28d42225bc61979828aa2d48b29ec4373f993b8a177f5845932fcb80e7",
   "host": "0x6f5af540"
  },
  "0x6f5c7ac0": {
   "handle": "0x6fbeac04",
   "tag": ".?AVCBuffDrainTargetLife@@",
   "sha256": "fb8bf7c2ea906ad8408f3f8cd071fdb35fb52fa641a4c401909d1466b86c3ea6",
   "host": "0x6f5af560"
  },
  "0x6f5c7ad0": {
   "handle": "0x6fbeac1c",
   "tag": ".?AVCBuffDrainTargetMana@@",
   "sha256": "ced172bbdfec18af47a409f8af005b5fee0c1f8b7bf0fe6035c387863553da2c",
   "host": "0x6f5af580"
  },
  "0x6f5c7ae0": {
   "handle": "0x6fbeac4c",
   "tag": ".?AVCBuffDrunkenHaze@@",
   "sha256": "d2b22659d859a7b6e5fbc84475fe74a45900c1d50e3c5b0bd3fe8719bc2a9585",
   "host": "0x6f5af5a0"
  },
  "0x6f5c7af0": {
   "handle": "0x6fbeacac",
   "tag": ".?AVCBuffEarthquake@@",
   "sha256": "f1e5ae6fe27fe9f118ebea4eaa9f604c01b3ea990be1b2d1a35d54e6c3f9f416",
   "host": "0x6f5af5c0"
  },
  "0x6f5c7b00": {
   "handle": "0x6fbeacc4",
   "tag": ".?AVCBuffEarthquakeAoe@@",
   "sha256": "f1f8e95de601b1913dbad3ab40135e474e509216fea75b8a5dafc6b5158dbed8",
   "host": "0x6f5af5e0"
  },
  "0x6f5c7b10": {
   "handle": "0x6fbead0c",
   "tag": ".?AVCBuffEatTree@@",
   "sha256": "b90a7e2c5fd6180850e04fadcbb85ec8cc77abbf660df9590076d4ce02d6d57f",
   "host": "0x6f5af600"
  },
  "0x6f5c7b20": {
   "handle": "0x6fbead6c",
   "tag": ".?AVCBuffElementalFury@@",
   "sha256": "41182ec8434f5ce302719290f22e5911fcae41e6f508a74648826f5485748501",
   "host": "0x6f5af620"
  },
  "0x6f5c7b30": {
   "handle": "0x6fbead9c",
   "tag": ".?AVCBuffEnsnare@@",
   "sha256": "46d0e0e966ce265a99d9dd9958fcd430a15f73bc78b2d71e531be5e790771874",
   "host": "0x6f5af640"
  },
  "0x6f5c7b40": {
   "handle": "0x6fbeadb4",
   "tag": ".?AVCBuffEnsnareAir@@",
   "sha256": "0e3f5f783875016c26874fe6a9ebe0ca9d972e69af5519c24dd58d77532262e9",
   "host": "0x6f5af660"
  },
  "0x6f5c7b50": {
   "handle": "0x6fbeadcc",
   "tag": ".?AVCBuffEnsnareGround@@",
   "sha256": "984c787138eb15778ef6b6ba02447accc7a2940723678bfc6df3e06c8c55eaa2",
   "host": "0x6f5af680"
  },
  "0x6f5c7b60": {
   "handle": "0x6fbeaea4",
   "tag": ".?AVCBuffEntanglingRoots@@",
   "sha256": "6bbf9bd2a0c357838dc78daa42eee1eacb06381d92d2ee01414c35bc0fdfa340",
   "host": "0x6f5af6a0"
  },
  "0x6f5c7b70": {
   "handle": "0x6fbeaf1c",
   "tag": ".?AVCBuffEthereal@@",
   "sha256": "09e2c3f9db18faf323562f6ba648939644d6f5d6be0e5d2c24aaaadf6007eabb",
   "host": "0x6f5af6c0"
  },
  "0x6f5c7b80": {
   "handle": "0x6fbeaf7c",
   "tag": ".?AVCBuffEvilEye@@",
   "sha256": "bdbafb9a8cf7b4e2fe7e5b089ff6f5a3be2ddb3d1b4bb6bd735d9693543db29d",
   "host": "0x6f5af6e0"
  },
  "0x6f5c7b90": {
   "handle": "0x6fbeafc4",
   "tag": ".?AVCBuffFaerieFire@@",
   "sha256": "f37ee17a52b0c5bdbeddfebb7b5667e3a2bc67d37c6688c859798601dc4e3ff3",
   "host": "0x6f5af700"
  },
  "0x6f5c7ba0": {
   "handle": "0x6fbeb03c",
   "tag": ".?AVCBuffFigurine@@",
   "sha256": "704b445fe72424f6736380b95089b2bd7f9420d58dc9cb9c0194089de24a0196",
   "host": "0x6f5af720"
  },
  "0x6f5c7bb0": {
   "handle": "0x6fbeb280",
   "tag": ".?AVCBuffFlameStrike@@",
   "sha256": "d568651cf6b438678d1083092136b6584d6a6dd7ed956da5b9c3e4ec1c568cc1",
   "host": "0x6f5af740"
  },
  "0x6f5c7bc0": {
   "handle": "0x6fbeb298",
   "tag": ".?AVCBuffFlameStrikeAoe@@",
   "sha256": "2a43509d03cff4204cefd2946b8af9275e972c75dbdf12adfe0cc95f144cd2dc",
   "host": "0x6f5af760"
  },
  "0x6f5c7bd0": {
   "handle": "0x6fbeb370",
   "tag": ".?AVCBuffForceOfNature@@",
   "sha256": "da7b9fd3c9204537c7c64a2b9b2d867b132cbe314fea31d0d8e317a18b674bd0",
   "host": "0x6f5af780"
  },
  "0x6f5c7be0": {
   "handle": "0x6fbeb3d0",
   "tag": ".?AVCBuffFrostArmor@@",
   "sha256": "c558375dd17cc85af32d4bcb512ad7f3f9ec586236462afc27a252a9184756f5",
   "host": "0x6f5af7a0"
  },
  "0x6f5c7bf0": {
   "handle": "0x6fbead3c",
   "tag": ".?AVCBuffGrabTree@@",
   "sha256": "6e9188f2060c9cf99f7b6806a4e9ef3c30a13bba3791bcf2e60411989d1a41d4",
   "host": "0x6f5af7c0"
  },
  "0x6f5c7c00": {
   "handle": "0x6fbeb4c4",
   "tag": ".?AVCBuffHealingWard@@",
   "sha256": "bbf7a3a4a9a20ec3cc044794a079b8b344c7c186e4b8769f77e686789416876e",
   "host": "0x6f5af7e0"
  },
  "0x6f5c7c10": {
   "handle": "0x6fbeb50c",
   "tag": ".?AVCBuffHex@@",
   "sha256": "6ab1f0d119044c4ab66ffd33cbbee49edc9adeba7a0da380d7d7dbf2ca3f92f8",
   "host": "0x6f5af800"
  },
  "0x6f5c7c20": {
   "handle": "0x6fbeb584",
   "tag": ".?AVCBuffHowlOfTerror@@",
   "sha256": "0ebb03209978d6304c5b7cf715879ccea45213d7c62d90ca50004dc628091333",
   "host": "0x6f5af820"
  },
  "0x6f5c7c30": {
   "handle": "0x6fbeb18c",
   "tag": ".?AVCBuffIncinerate@@",
   "sha256": "47de2cfe9b07d60ae99c1004bb99dface98dfc57ac56da0b133efde4a9ac66ba",
   "host": "0x6f5af840"
  },
  "0x6f5c7c40": {
   "handle": "0x6fbeae74",
   "tag": ".?AVCBuffItemWeb@@",
   "sha256": "fd1bb8d9eacbeac48c9439a9ed5d7d9224154e335fa55896b29f8d595394e043",
   "host": "0x6f5af860"
  },
  "0x6f5c7c50": {
   "handle": "0x6fbeb1d4",
   "tag": ".?AVCBuffLavaMonster@@",
   "sha256": "aaaa85e33a710e1ac63afa515ef314667afb01c0839f4d87f1415fa6a18a3e24",
   "host": "0x6f5af880"
  },
  "0x6f5c7c60": {
   "handle": "0x6fbeaff4",
   "tag": ".?AVCBuffShadowSight@@",
   "sha256": "2ae5ed524015ab450aa54a308eb40c84f4f54248d834736ea4a574ed07668928",
   "host": "0x6f5af8a0"
  },
  "0x6f5c7c70": {
   "handle": "0x6fbeb204",
   "tag": ".?AVCBuffSoulBurn@@",
   "sha256": "0b644358db039ca1194a4389c66154c6a1bd2564c6292f9f44bbc0dce42dacb3",
   "host": "0x6f5af8c0"
  },
  "0x6f5c7c80": {
   "handle": "0x6fbeb264",
   "tag": ".?AVCBuffVolcanoAoe@@",
   "sha256": "c344881c3060ba2762aea242ceba3a7bc01c0deb9ab49e3433bb2a27fe4de393",
   "host": "0x6f5af8e0"
  },
  "0x6f5c7c90": {
   "handle": "0x6fbeae14",
   "tag": ".?AVCBuffWeb@@",
   "sha256": "371d6ae15102e1fd07fd23f0e9060663dc92cf23b7b71678890d31f7016d3ac1",
   "host": "0x6f5af900"
  },
  "0x6f5c7ca0": {
   "handle": "0x6fbeae2c",
   "tag": ".?AVCBuffWebAir@@",
   "sha256": "e7a31ec202c67aa5520b678d58c4e6ea2b2031556475b7942e4d518404463458",
   "host": "0x6f5af920"
  },
  "0x6f5c7cb0": {
   "handle": "0x6fbea904",
   "tag": ".?AVCEffectDeathAndDecay@@",
   "sha256": "7df2bb96a6b2d9096c161f5c035a58e8b5221467a1d2076fe64d43be6b583f1b",
   "host": "0x6f5af940"
  },
  "0x6f5c7cc0": {
   "handle": "0x6fbeac94",
   "tag": ".?AVCEffectEarthquake@@",
   "sha256": "362aa120e10a031a1e3756729073327a6856b24594f657a8de7e1322f7e10e0c",
   "host": "0x6f5af960"
  },
  "0x6f5c7cd0": {
   "handle": "0x6fbeb2b0",
   "tag": ".?AVCEffectFlameStrike@@",
   "sha256": "3d57a9e0b05c158fe737e172555f216fdb9e9c9881f155b2311a869bee0d85cd",
   "host": "0x6f5af980"
  },
  "0x6f5c7ce0": {
   "handle": "0x6fbeb2c8",
   "tag": ".?AVCEffectFlameStrikeTwo@@",
   "sha256": "3b39f0c645ff33d477014c368a169ec9251268e289df72cfb02fa6944ed1e7b2",
   "host": "0x6f5af9a0"
  },
  "0x6f5c7cf0": {
   "handle": "0x6fbeb328",
   "tag": ".?AVCEffectFlare@@",
   "sha256": "909737eb86a2bf9f35339b32463153295b3797b4ff561d17b83c81c4f4bf4a02",
   "host": "0x6f5af9c0"
  },
  "0x6f5c7d00": {
   "handle": "0x6fbeb234",
   "tag": ".?AVCEffectVolcano@@",
   "sha256": "c79c610a280b4ac52bd70dd8bc385b0fa6e916c2d767a8161eba5331a71994d8",
   "host": "0x6f5af9e0"
  },
  "0x6f5c7d10": {
   "handle": "0x6fbea994",
   "tag": ".?AVCMissileAbsorb@@",
   "sha256": "b0c53864d6dd8145b2191e309df199a956b1f189e9e5b7963bb754711b8f9dc3",
   "host": "0x6f5afa00"
  },
  "0x6f5c7d20": {
   "handle": "0x6fbeb53c",
   "tag": ".?AVCMissileDeathCoil@@",
   "sha256": "08877db67f11624a23a1f32365b2a94cdafedd1edc92819223002e242a25b27b",
   "host": "0x6f5afa20"
  },
  "0x6f5c7d30": {
   "handle": "0x6fbeaab4",
   "tag": ".?AVCMissileDevourMagic@@",
   "sha256": "97105dea5ca47bb0a523686a05101738bd5a4cf3f90e0b1c930655745021676f",
   "host": "0x6f5afa40"
  },
  "0x6f5c7d40": {
   "handle": "0x6fbeab44",
   "tag": ".?AVCMissileDrain@@",
   "sha256": "d72f735308f4ad1f4fa6689069c7b1e76f17da83df943c21b8f4bd44443ece34",
   "host": "0x6f5afa60"
  },
  "0x6f5c7d50": {
   "handle": "0x6fbeac64",
   "tag": ".?AVCMissileDrunkenHaze@@",
   "sha256": "bfe0c72427fb325127339ad3b1e63b3b51722928b6c5a0a9958a33b8baf28dbc",
   "host": "0x6f5afa80"
  },
  "0x6f5c7d60": {
   "handle": "0x6fbead84",
   "tag": ".?AVCMissileElementalFury@@",
   "sha256": "3a8d42b842b4442a54fa034ff917045beafb62a21415b4598e82102e15706b82",
   "host": "0x6f5afaa0"
  },
  "0x6f5c7d70": {
   "handle": "0x6fbeade4",
   "tag": ".?AVCMissileEnsnare@@",
   "sha256": "37c10fa7cccbc7844e3beb7e7d9de0de139438e5b85f3a3843bd1e54e6d5a031",
   "host": "0x6f5afac0"
  },
  "0x6f5c7d80": {
   "handle": "0x6fbeb3b8",
   "tag": ".?AVCMissileForkedLightning@@",
   "sha256": "529be3059a6f685ad18cec4d7577c1035f0d7be1b0acb2d8c3418daac7359f0d",
   "host": "0x6f5afae0"
  },
  "0x6f5c7d90": {
   "handle": "0x6fbeb174",
   "tag": ".?AVCMissileIncinerate@@",
   "sha256": "6fc5430c8a94c514ca120bf46f58016dbfd8526b18a1874f8d26130ef1c7cbcb",
   "host": "0x6f5afb00"
  },
  "0x6f5c7da0": {
   "handle": "0x6fbeb1bc",
   "tag": ".?AVCMissileLavaMonster@@",
   "sha256": "739a197681502a822c0851d69e50117f452a8c2af31d1a19793857b2e13cda30",
   "host": "0x6f5afb20"
  },
  "0x6f5c7db0": {
   "handle": "0x6fbeae44",
   "tag": ".?AVCMissileWeb@@",
   "sha256": "ca4e4429a04729138b5d3d422ed600d8fe1d067c81718fe926d867476a8eb9ab",
   "host": "0x6f5afb40"
  },
  "0x6f5c7dc0": {
   "handle": "0x6fbeb430",
   "tag": ".?AVMineShaft@@",
   "sha256": "9f6b4aff836b750a4c1f2c79cd4bba90dc11ac9fb9b6f70cfd91bb2af9a4cdd4",
   "host": "0x6f5afb60"
  },
  "0x6f5df410": {
   "handle": "0x6fbeb5a4",
   "tag": ".?AVCAbilityMove@@",
   "sha256": "da9d15bd3a7a3f8ad144f9eaf02a768948f02451a715af8c272876a0fd07b60a",
   "host": "0x6f5de980"
  },
  "0x6f61c950": {
   "handle": "0x6fbebacc",
   "tag": ".?AVCAbilityAntiMagicShell@@",
   "sha256": "ba0114c0b35cc12c9890e5c42f7c9d6a819b02fea41b35fe11f0959132e80abd",
   "host": "0x6f60a530"
  },
  "0x6f61c960": {
   "handle": "0x6fbebae4",
   "tag": ".?AVCAbilityAntiMagicShellInstant@@",
   "sha256": "ffce8f24b3495e9eb7a08426e341a67c87ba63c5a3ec1b40e1d645ae3b8fccca",
   "host": "0x6f60a550"
  },
  "0x6f61c970": {
   "handle": "0x6fbebcf8",
   "tag": ".?AVCAbilityCallToArms@@",
   "sha256": "27d1b514181f351559f2cb72d5094d3e0ba31edb72988a37d719c178d97eb27f",
   "host": "0x6f60a570"
  },
  "0x6f61c980": {
   "handle": "0x6fbeb860",
   "tag": ".?AVCAbilityDreadLordInferno@@",
   "sha256": "6463a0f031ab22fa1a00ce6f277516a73634e323ce3fd68d82375d8c72ece087",
   "host": "0x6f60a590"
  },
  "0x6f61c990": {
   "handle": "0x6fbeb92c",
   "tag": ".?AVCAbilityGhost@@",
   "sha256": "92eb38bfa6d3a89bf71e10b323c5da1b2030d6a57b89611080f0f2d5af065fb4",
   "host": "0x6f60a5b0"
  },
  "0x6f61c9a0": {
   "handle": "0x6fbeb914",
   "tag": ".?AVCAbilityGhostVisible@@",
   "sha256": "610d979f32b6d0f3e128093e0c01d76b426229e9b217a01f4dc0924ae4d811ec",
   "host": "0x6f60a5d0"
  },
  "0x6f61c9b0": {
   "handle": "0x6fbeb758",
   "tag": ".?AVCAbilityImmolation@@",
   "sha256": "d082df070c6f8bfdf3e6e4af017202a2291d05f6c185e3383acd7f13d90e9ad3",
   "host": "0x6f60a5f0"
  },
  "0x6f61c9c0": {
   "handle": "0x6fbeb818",
   "tag": ".?AVCAbilityImpale@@",
   "sha256": "2ac8745538281d138c15ead3497fec7c1cc4cfa7a248d6e5ac1acbdcc2f53c31",
   "host": "0x6f60a610"
  },
  "0x6f61c9d0": {
   "handle": "0x6fbeb830",
   "tag": ".?AVCAbilityInferno@@",
   "sha256": "9d6d56fd07ea56161fcdbaad7cc9fca441aa5d6fa368ff264cbe16212ef240d0",
   "host": "0x6f60a630"
  },
  "0x6f61c9e0": {
   "handle": "0x6fbeb89c",
   "tag": ".?AVCAbilityInnerFire@@",
   "sha256": "5043a26264a1bd1d173511dbce1ab67476cced6b9fe897e33d6a75056d8dbb61",
   "host": "0x6f60a650"
  },
  "0x6f61c9f0": {
   "handle": "0x6fbeb8cc",
   "tag": ".?AVCAbilityInvisibility@@",
   "sha256": "5b6160725488704c5f7375f901d5cc2e62dc0791fb6fa19080a0c2e448ef6330",
   "host": "0x6f60a670"
  },
  "0x6f61ca00": {
   "handle": "0x6fbeb98c",
   "tag": ".?AVCAbilityInvulnerable@@",
   "sha256": "e4b2d49a2314a06bb8a053a9d3543090ab2315120a2e5b1b846e81a7a2adb828",
   "host": "0x6f60a690"
  },
  "0x6f61ca10": {
   "handle": "0x6fbeb7b8",
   "tag": ".?AVCAbilityItemCloakOfFlames@@",
   "sha256": "a53ab445984bccf7ee5accaaf5652af9edaa2ee2fc6d59b9e424a958c61aa0e3",
   "host": "0x6f60a6b0"
  },
  "0x6f61ca20": {
   "handle": "0x6fbebde8",
   "tag": ".?AVCAbilityItemIllusion@@",
   "sha256": "3c224f76cfcaeea05c2d75faf8c0fc570a3fb11b1a8ff4510dc6f73a260d0908",
   "host": "0x6f60a6d0"
  },
  "0x6f61ca30": {
   "handle": "0x6fbeb8e4",
   "tag": ".?AVCAbilityItemInvis@@",
   "sha256": "bcdbc9747a90f0ee0c2335c8eb05558670c249afefdfac3963f5a2777fa826b7",
   "host": "0x6f60a6f0"
  },
  "0x6f61ca40": {
   "handle": "0x6fbeb974",
   "tag": ".?AVCAbilityItemInvul@@",
   "sha256": "42519da7ee16b7462f91690ce29bf7bced412c138006075bc0fdd4ec005d1a84",
   "host": "0x6f60a710"
  },
  "0x6f61ca50": {
   "handle": "0x6fbebbf0",
   "tag": ".?AVCAbilityItemManaRestore@@",
   "sha256": "d6c1a0071dc4a013932a197a9d3495e8028b0a8e82e76bff029bca55a126695d",
   "host": "0x6f60a730"
  },
  "0x6f61ca60": {
   "handle": "0x6fbebc08",
   "tag": ".?AVCAbilityItemManaRestoreAoe@@",
   "sha256": "94064b83abee1bddee1397c77b86b63fb97377d88c92d6fbf23f7ad35612519b",
   "host": "0x6f60a750"
  },
  "0x6f61ca70": {
   "handle": "0x6fbeb944",
   "tag": ".?AVCAbilityItemPermInvis@@",
   "sha256": "ede5ba719a0e6dadbfcb74522ee44f98dc22dd26abbd886533fddf34b4f8172c",
   "host": "0x6f60a770"
  },
  "0x6f61ca80": {
   "handle": "0x6fbeb9a4",
   "tag": ".?AVCAbilityItemPlaceMine@@",
   "sha256": "1270aa31d0026a53ff74a7e0ebabf504887bc796f4c64bb6bdf87950e45567dd",
   "host": "0x6f60a790"
  },
  "0x6f61ca90": {
   "handle": "0x6fbeb9bc",
   "tag": ".?AVCAbilityLandMine@@",
   "sha256": "5aaea63a9d7dcfbaea02c1752378c6b694d4f4f2e4a01282d648d401ee8b7ee5",
   "host": "0x6f60a7b0"
  },
  "0x6f61caa0": {
   "handle": "0x6fbeb9d8",
   "tag": ".?AVCAbilityLightningAttack@@",
   "sha256": "8837e9376131bbef73c82b2a0e2bfad91099abc4e868398e4b29b8c000cc060a",
   "host": "0x6f60a7d0"
  },
  "0x6f61cab0": {
   "handle": "0x6fbeba3c",
   "tag": ".?AVCAbilityLightningShield@@",
   "sha256": "c3905e68175f285af0c8ed91cc42d65498703f79c4309812f6c1180bf3d617eb",
   "host": "0x6f60a7f0"
  },
  "0x6f61cac0": {
   "handle": "0x6fbeba6c",
   "tag": ".?AVCAbilityLocust@@",
   "sha256": "0170b69860021e6efadcfac3ba7127ded7ecb34d73bc851a90f1e8bbdd52db9e",
   "host": "0x6f60a810"
  },
  "0x6f61cad0": {
   "handle": "0x6fbeba54",
   "tag": ".?AVCAbilityLocustSwarm@@",
   "sha256": "c6e67c76b943a0d528a02b0e12ac98f83d517243b0088e4a3bd45e56e53dd6d8",
   "host": "0x6f60a830"
  },
  "0x6f61cae0": {
   "handle": "0x6fbeba84",
   "tag": ".?AVCAbilityMagicImmunity@@",
   "sha256": "a4dfac5316b6f253df04071e65892f7c11918c39465909473cc48151a1178ac2",
   "host": "0x6f60a850"
  },
  "0x6f61caf0": {
   "handle": "0x6fbebafc",
   "tag": ".?AVCAbilityMagicLeash@@",
   "sha256": "b12fb5b3c382a04b292afb011cebbb22ff41ddbd78f87ab4871b6fb62c3d3b97",
   "host": "0x6f60a870"
  },
  "0x6f61cb00": {
   "handle": "0x6fbebb44",
   "tag": ".?AVCAbilityManaBattery@@",
   "sha256": "85adb1da5f4fd2b7c432fc511c08d63f8053bd6a54748933812e1bc30f1bc917",
   "host": "0x6f60a890"
  },
  "0x6f61cb10": {
   "handle": "0x6fbebb5c",
   "tag": ".?AVCAbilityManaBurn@@",
   "sha256": "84697212794e26d7214eec6dd37205f9b63ce13cf381e7234901b3ea990e6cba",
   "host": "0x6f60a8b0"
  },
  "0x6f61cb20": {
   "handle": "0x6fbebbd4",
   "tag": ".?AVCAbilityManaFlare@@",
   "sha256": "907ad58f07e95dcb51052aacc952db3dd74593e107da091bbe3d3bd052e59c7b",
   "host": "0x6f60a8d0"
  },
  "0x6f61cb30": {
   "handle": "0x6fbebc20",
   "tag": ".?AVCAbilityManaShield@@",
   "sha256": "996c72c111c441a68f641546e7692a506b8bd2e984abf8874e5e2ec938cd2e44",
   "host": "0x6f60a8f0"
  },
  "0x6f61cb40": {
   "handle": "0x6fbebc50",
   "tag": ".?AVCAbilityMeatCargo@@",
   "sha256": "676bbd708220e0bbf06d6993ce29524157884a89588b102a7ad0c70b2a216861",
   "host": "0x6f60a910"
  },
  "0x6f61cb50": {
   "handle": "0x6fbebc68",
   "tag": ".?AVCAbilityMeatDrop@@",
   "sha256": "b12e62ee6978f0269ee007a396be4c729969f7fe95e6c08028ef5e9e204afc70",
   "host": "0x6f60a930"
  },
  "0x6f61cb60": {
   "handle": "0x6fbebc80",
   "tag": ".?AVCAbilityMeatLoad@@",
   "sha256": "2b02313d91639bb538c38df094c46d325d879dc3cc6bb6849abf946452e3c135",
   "host": "0x6f60a950"
  },
  "0x6f61cb70": {
   "handle": "0x6fbebce0",
   "tag": ".?AVCAbilityMetamorphosis@@",
   "sha256": "1b0a872b6a62a352d8735eaad7ceb0770685cc521133c7f8da4dcc15d081ca93",
   "host": "0x6f60a970"
  },
  "0x6f61cb80": {
   "handle": "0x6fbebd10",
   "tag": ".?AVCAbilityMilitia@@",
   "sha256": "98c44a771755f356714e7a9b4f289cd95d70859ea3083c3f18c9586dff3ee951",
   "host": "0x6f60a990"
  },
  "0x6f61cb90": {
   "handle": "0x6fbebd40",
   "tag": ".?AVCAbilityMilitiaConvert@@",
   "sha256": "5db1d03b7b3406f6de1ffb2acc51d18fd265738bd65f30287497b23d675bd278",
   "host": "0x6f60a9b0"
  },
  "0x6f61cba0": {
   "handle": "0x6fbebd58",
   "tag": ".?AVCAbilityMindRot@@",
   "sha256": "42cb0e38228a971e646718e877df29ebfc95e727296d92aa5e835646ad3cc725",
   "host": "0x6f60a9d0"
  },
  "0x6f61cbb0": {
   "handle": "0x6fbebdd0",
   "tag": ".?AVCAbilityMirrorImage@@",
   "sha256": "4720840551b558275bd671830dff699b125a63bf0859c08b43e9ebeee71f3166",
   "host": "0x6f60a9f0"
  },
  "0x6f61cbc0": {
   "handle": "0x6fbebe00",
   "tag": ".?AVCAbilityModalSpell@@",
   "sha256": "58b2dc2f4c2233e4e4d4cb49d8bec7732d590b987bbdb10c2d21c9553f09d614",
   "host": "0x6f60aa10"
  },
  "0x6f61cbd0": {
   "handle": "0x6fbebe18",
   "tag": ".?AVCAbilityNightVision@@",
   "sha256": "9921b5e2e477d2648eeefd117ebde520b267a9e3c5dc0407a0cd9970f5911dbe",
   "host": "0x6f60aa30"
  },
  "0x6f61cbe0": {
   "handle": "0x6fbeb7e8",
   "tag": ".?AVCAbilityPandaImmolation@@",
   "sha256": "6e0609ee12c94310ee61e925e6e9f36a64d6d5a387045c7d1891efbd58944e7e",
   "host": "0x6f60aa50"
  },
  "0x6f61cbf0": {
   "handle": "0x6fbebe48",
   "tag": ".?AVCAbilityParasite@@",
   "sha256": "72d1619d558fdd0b9e3cce0d038675c88158065936f600fb0ffdbef782da7a0b",
   "host": "0x6f60aa70"
  },
  "0x6f61cc00": {
   "handle": "0x6fbebea8",
   "tag": ".?AVCAbilityPassive@@",
   "sha256": "8ed8c6bebf9f6588de1865554c92f121f5e4f3caff48cbf87468df483c44da8d",
   "host": "0x6f60aa90"
  },
  "0x6f61cc10": {
   "handle": "0x6fbeb788",
   "tag": ".?AVCAbilityPermImmolation@@",
   "sha256": "0a1bdd1685a86928037dac7b4d6a99ccb921169a5215a8c1d1be264ee59c5c42",
   "host": "0x6f60aab0"
  },
  "0x6f61cc20": {
   "handle": "0x6fbeb8fc",
   "tag": ".?AVCAbilityPermInvis@@",
   "sha256": "93793d908753a260523051b040345b49228558f6b79d38c8e9fa9a9bc644bea1",
   "host": "0x6f60aad0"
  },
  "0x6f61cc30": {
   "handle": "0x6fbebec0",
   "tag": ".?AVCAbilityPhaseShift@@",
   "sha256": "34d2157dff2bf1af0a50b552c96557ac311c989314815cb8266ef7275bc51517",
   "host": "0x6f60aaf0"
  },
  "0x6f61cc40": {
   "handle": "0x6fbebf50",
   "tag": ".?AVCAbilityPhoenix@@",
   "sha256": "df5d5cff4538979a1be06d0a98c08070e8265d8e856b7ca8c363a3b32df0ccf6",
   "host": "0x6f60ab10"
  },
  "0x6f61cc50": {
   "handle": "0x6fbebf38",
   "tag": ".?AVCAbilityPhoenixFire@@",
   "sha256": "aab39ed43084b1f29b571b1d2fe0acf0618c36144d4789902429de0f09a91afc",
   "host": "0x6f60ab30"
  },
  "0x6f61cc60": {
   "handle": "0x6fbebcb0",
   "tag": ".?AVCAbilityPlagueToss@@",
   "sha256": "3ed78d029e3952195d875ebc12362520a46bf3ce95a78f7f43067795498ffed8",
   "host": "0x6f60ab50"
  },
  "0x6f61cc70": {
   "handle": "0x6fbec0b8",
   "tag": ".?AVCAbilityPoisonArrows@@",
   "sha256": "78bce085655a862c62b1ecbca875711925fd571238d9d20e70af851c4be1caee",
   "host": "0x6f60ab70"
  },
  "0x6f61cc80": {
   "handle": "0x6fbec070",
   "tag": ".?AVCAbilityPoisonAttack@@",
   "sha256": "0cb7110c1c9a17487a75a7550475bdb3ebfeaa3fc78a4da5babe65d75804323d",
   "host": "0x6f60ab90"
  },
  "0x6f61cc90": {
   "handle": "0x6fbec0d0",
   "tag": ".?AVCAbilityPolymorph@@",
   "sha256": "134f6e9b0cda40a3d02382abf9e5b7281740b8a2c92476cf03532b32c2b07ce6",
   "host": "0x6f60abb0"
  },
  "0x6f61cca0": {
   "handle": "0x6fbec100",
   "tag": ".?AVCAbilityPreservation@@",
   "sha256": "d75f899bb8e2b29b4a850f356ea2a81a197cbcdc4dd4ce4cc49fea384231007f",
   "host": "0x6f60abd0"
  },
  "0x6f61ccb0": {
   "handle": "0x6fbec118",
   "tag": ".?AVCAbilitySanctuary@@",
   "sha256": "31b639a7809de27b433e24bcb3339ab56432aa4648d905b066d8d0309b319902",
   "host": "0x6f60abf0"
  },
  "0x6f61ccc0": {
   "handle": "0x6fbec0a0",
   "tag": ".?AVCAbilitySlowPoison@@",
   "sha256": "1633d3b3481c1d703b9cf2a40e84eb58e11db8056fd0212647c44b2f415ecd75",
   "host": "0x6f60ac10"
  },
  "0x6f61ccd0": {
   "handle": "0x6fbebf68",
   "tag": ".?AVCAbilitySummonPhoenix@@",
   "sha256": "da5f2dd5060656b7a24b0016b1aaafaad758cb891c3d39ce3bf237f9a3252df4",
   "host": "0x6f60ac30"
  },
  "0x6f61cce0": {
   "handle": "0x6fbebe30",
   "tag": ".?AVCAbilityUltraVision@@",
   "sha256": "52d34855bde98e3ec2b8834df72acb9b64ec5b3c4c4f58bb1c813f6de6f8190d",
   "host": "0x6f60ac50"
  },
  "0x6f61ccf0": {
   "handle": "0x6fbec088",
   "tag": ".?AVCAbilityVenomSpear@@",
   "sha256": "d22dcf1f41897fb9786c92f1dfac0ef2830b0a59db27f6402b224b3d5c8f3b1b",
   "host": "0x6f60ac70"
  },
  "0x6f61cd00": {
   "handle": "0x6fbebc98",
   "tag": ".?AVCArtilleryPlagueToss@@",
   "sha256": "6d3ca13f38bc719f9896145859fe7801255e3aece42dbcaa4b8b510308e7b3a1",
   "host": "0x6f60ac90"
  },
  "0x6f61cd10": {
   "handle": "0x6fbeba9c",
   "tag": ".?AVCBuffAntiMagicShell@@",
   "sha256": "b1c5547ffcdc9aa7fe172dffb9908e293e7811d45d6f4b34eefc1b882668c5da",
   "host": "0x6f60acb0"
  },
  "0x6f61cd20": {
   "handle": "0x6fbebab4",
   "tag": ".?AVCBuffAntiMagicShellTwo@@",
   "sha256": "df3d3040b6ca584db85df6413355d82bdd0de08cfd1993f0441819f5c55c0918",
   "host": "0x6f60acd0"
  },
  "0x6f61cd30": {
   "handle": "0x6fbeb740",
   "tag": ".?AVCBuffImmolation@@",
   "sha256": "6949acbff6ed3879dd7013486c89b7e6912ab6b79984c443f9ff6eddc9619272",
   "host": "0x6f60acf0"
  },
  "0x6f61cd40": {
   "handle": "0x6fbeb728",
   "tag": ".?AVCBuffImmolationAoe@@",
   "sha256": "62b462674351444e2e677bea31f6e541591ec169d982460f8bfd7aa9aaa1104d",
   "host": "0x6f60ad10"
  },
  "0x6f61cd50": {
   "handle": "0x6fbeb800",
   "tag": ".?AVCBuffImpale@@",
   "sha256": "7aa1538c35239bbfc2451630aa43e70a9ef8bd38d1dcb9271074b43a89dfaa59",
   "host": "0x6f60ad30"
  },
  "0x6f61cd60": {
   "handle": "0x6fbeb848",
   "tag": ".?AVCBuffInfernal@@",
   "sha256": "4e589b01848eee6515da1fe09cce28ae4097b1170fb0766ea6ab7860bf3d8d8d",
   "host": "0x6f60ad50"
  },
  "0x6f61cd70": {
   "handle": "0x6fbeb884",
   "tag": ".?AVCBuffInnerFire@@",
   "sha256": "b28140652cd990492988357f593248e251dc23a928ffcf1ab0fc2d33653a72ed",
   "host": "0x6f60ad70"
  },
  "0x6f61cd80": {
   "handle": "0x6fbeb8b4",
   "tag": ".?AVCBuffInvisibility@@",
   "sha256": "e067f3822d3b5e332735d19fd284d5ebb95d8cf73465a6d7592da445f90be4bc",
   "host": "0x6f60ad90"
  },
  "0x6f61cd90": {
   "handle": "0x6fbeb95c",
   "tag": ".?AVCBuffInvulnerable@@",
   "sha256": "2c18cb81d29485b0907358898eb50aade0c8c331164081e29dc3a2aeeca91796",
   "host": "0x6f60adb0"
  },
  "0x6f61cda0": {
   "handle": "0x6fbeb7a0",
   "tag": ".?AVCBuffItemCloakOfFlames@@",
   "sha256": "ef0084140784941ed82aa013d824ee65415d37debeaf0ca642035c6d2eac5c5d",
   "host": "0x6f60add0"
  },
  "0x6f61cdb0": {
   "handle": "0x6fbebda0",
   "tag": ".?AVCBuffItemIllusion@@",
   "sha256": "5117ac6a9511a9a530a2e496972b59bdc50a29c6ab4da0862974ae010f3bbcf9",
   "host": "0x6f60adf0"
  },
  "0x6f61cdc0": {
   "handle": "0x6fbeba24",
   "tag": ".?AVCBuffLightningShield@@",
   "sha256": "fa11ab362d4dda97cf88ea839e8573792eea606e6e0f2c5100baa0708626d685",
   "host": "0x6f60ae10"
  },
  "0x6f61cdd0": {
   "handle": "0x6fbeba0c",
   "tag": ".?AVCBuffLightningShieldAoe@@",
   "sha256": "2bb647deaa0c11e341d0b28b6e23b20a0eedf2b4d5fced1991ce5eccbba3e914",
   "host": "0x6f60ae30"
  },
  "0x6f61cde0": {
   "handle": "0x6fbebb14",
   "tag": ".?AVCBuffMagicLeashCaster@@",
   "sha256": "eeb163f893854f0606116f11382168388af5637a4d82f55c6b4fe418e8a503d9",
   "host": "0x6f60ae50"
  },
  "0x6f61cdf0": {
   "handle": "0x6fbebb2c",
   "tag": ".?AVCBuffMagicLeashTarget@@",
   "sha256": "b75ef7fd289b991f370b3fba3f44d18fabb0c616cb25b86b5d4c3c2a85d4d268",
   "host": "0x6f60ae70"
  },
  "0x6f61ce00": {
   "handle": "0x6fbebbbc",
   "tag": ".?AVCBuffManaFlare@@",
   "sha256": "45026fd8aa10c495a830699835cb6683482d7cb3a7ba60088384f6b1340516a0",
   "host": "0x6f60ae90"
  },
  "0x6f61ce10": {
   "handle": "0x6fbebba4",
   "tag": ".?AVCBuffManaFlareAoe@@",
   "sha256": "be6c841e7703b4b0b170c3f9f69b24f545d98cf164649211e898168bb116d38b",
   "host": "0x6f60aeb0"
  },
  "0x6f61ce20": {
   "handle": "0x6fbebc38",
   "tag": ".?AVCBuffManaShield@@",
   "sha256": "87e402258b7767b6e00057321c38dbecf6a0f96584be56b8b5077c1b3a839d06",
   "host": "0x6f60aed0"
  },
  "0x6f61ce30": {
   "handle": "0x6fbebcc8",
   "tag": ".?AVCBuffMetamorphosis@@",
   "sha256": "dcb65d8b0d6d93bfedb4fbe7613f612bb4b1eca82df6750c320399fb200f63e9",
   "host": "0x6f60aef0"
  },
  "0x6f61ce40": {
   "handle": "0x6fbebd28",
   "tag": ".?AVCBuffMilitia@@",
   "sha256": "de2e07acb852b745f3466f087ae77df43defd05ffe805ee310135f050e1ed4c8",
   "host": "0x6f60af10"
  },
  "0x6f61ce50": {
   "handle": "0x6fbebd70",
   "tag": ".?AVCBuffMindRot@@",
   "sha256": "091d11f5d5c5a2d50655a55ba35c422c8d6e34cfd3362179aed560d5a82b8105",
   "host": "0x6f60af30"
  },
  "0x6f61ce60": {
   "handle": "0x6fbebd88",
   "tag": ".?AVCBuffMirrorImage@@",
   "sha256": "a5cb75205af36ea5d9b1819e654b3f213ac236515396957e4ced1cf4434ef830",
   "host": "0x6f60af50"
  },
  "0x6f61ce70": {
   "handle": "0x6fbeb7d0",
   "tag": ".?AVCBuffPandaImmolation@@",
   "sha256": "7153b7f25ee6650edbec22e51165a8293fca6985ff2860b735420fc83cf6689d",
   "host": "0x6f60af70"
  },
  "0x6f61ce80": {
   "handle": "0x6fbebe78",
   "tag": ".?AVCBuffParasite@@",
   "sha256": "dfbd42e3c653e6b0bce0a52f7ec66c36758f8c9f520359f4624cd2dc0ed47802",
   "host": "0x6f60af90"
  },
  "0x6f61ce90": {
   "handle": "0x6fbebe90",
   "tag": ".?AVCBuffParasiteMinion@@",
   "sha256": "cfd032872618b603a9e4ff76da453c9014603dadf237bd771cbd5a6ff336898f",
   "host": "0x6f60afb0"
  },
  "0x6f61cea0": {
   "handle": "0x6fbeb770",
   "tag": ".?AVCBuffPermImmolation@@",
   "sha256": "ca209c41e630ad3c146cc8dac7ee9f8a2936f572a71197199bafaaa389e84b15",
   "host": "0x6f60afd0"
  },
  "0x6f61ceb0": {
   "handle": "0x6fbebed8",
   "tag": ".?AVCBuffPhaseShift@@",
   "sha256": "412563b07dfb79d0940d0aa13aea8787c895891363846d6ea1d7ab61d59b8cfb",
   "host": "0x6f60aff0"
  },
  "0x6f61cec0": {
   "handle": "0x6fbebf20",
   "tag": ".?AVCBuffPhoenix@@",
   "sha256": "a4fb687387a185f6ef18440043c830ddc36b08ecff8c84396af9fae1c4f4eb06",
   "host": "0x6f60b010"
  },
  "0x6f61ced0": {
   "handle": "0x6fbebef0",
   "tag": ".?AVCBuffPhoenixFire@@",
   "sha256": "501b586012fcb8d807f36807d46e51cdaf58a271175689b298b3649eb211a38a",
   "host": "0x6f60b030"
  },
  "0x6f61cee0": {
   "handle": "0x6fbebf80",
   "tag": ".?AVCBuffPoisonAttack@@",
   "sha256": "515c50bccde030c5ba87056310743422f462662e537e7ab719db42947201980e",
   "host": "0x6f60b050"
  },
  "0x6f61cef0": {
   "handle": "0x6fbebfb0",
   "tag": ".?AVCBuffPoisonAttackStackDoT@@",
   "sha256": "df9c07806c9afb3b81347621946e9023faaccf79c962ecd8797752f63836cc95",
   "host": "0x6f60b070"
  },
  "0x6f61cf00": {
   "handle": "0x6fbebfe0",
   "tag": ".?AVCBuffPoisonAttackStackInfo@@",
   "sha256": "bee9efab9618fb8e6b78d64d4289c3e9b0c2e54a39864bce44fa3cdeb03d44ac",
   "host": "0x6f60b090"
  },
  "0x6f61cf10": {
   "handle": "0x6fbec0e8",
   "tag": ".?AVCBuffPolymorph@@",
   "sha256": "ae4ba9993dec6b31de6979f460bf08257dbac3f16700b32826431dbe1b3c74a5",
   "host": "0x6f60b0b0"
  },
  "0x6f61cf20": {
   "handle": "0x6fbec130",
   "tag": ".?AVCBuffSanctuary@@",
   "sha256": "494b10cbae531ec50505d1aa65651f4053815876c2b8d3cce5f3f46730dfea30",
   "host": "0x6f60b0d0"
  },
  "0x6f61cf30": {
   "handle": "0x6fbebf98",
   "tag": ".?AVCBuffSlowPoison@@",
   "sha256": "121c4098fcf254f2a0d5cbb19726ea22b3117bf74afbf36d6b2d7a8a4844923e",
   "host": "0x6f60b0f0"
  },
  "0x6f61cf40": {
   "handle": "0x6fbebfc8",
   "tag": ".?AVCBuffSlowPoisonStackDoT@@",
   "sha256": "56ef48558159d5e60be98829785e062eea472b12a7a70ed448c6327eab7c009b",
   "host": "0x6f60b110"
  },
  "0x6f61cf50": {
   "handle": "0x6fbebff8",
   "tag": ".?AVCBuffSlowPoisonStackInfo@@",
   "sha256": "3a3737a36eea2ea2b9994bdbff368295fc4c9422bfc5d42c4133165b18d0bb72",
   "host": "0x6f60b130"
  },
  "0x6f61cf60": {
   "handle": "0x6fbeb9f0",
   "tag": ".?AVCMissileLightningAttack@@",
   "sha256": "063b34d23cd63ca44ec00233a7822ef3a8309fd161eba6cd20cc31d73af63e8f",
   "host": "0x6f60b150"
  },
  "0x6f61cf70": {
   "handle": "0x6fbebb74",
   "tag": ".?AVCMissileManaBurn@@",
   "sha256": "3585fa4bbcb7ec118718e19eed2e97fc04638bf95a68059f7ab97ef6499e59c2",
   "host": "0x6f60b170"
  },
  "0x6f61cf80": {
   "handle": "0x6fbebb8c",
   "tag": ".?AVCMissileManaFlare@@",
   "sha256": "ac56994f68071f6a5c38a4c28c16e048c11b18be1f7fbefd4d47bdc7503f49e2",
   "host": "0x6f60b190"
  },
  "0x6f61cf90": {
   "handle": "0x6fbebdb8",
   "tag": ".?AVCMissileMirrorImage@@",
   "sha256": "b97ebf46e6b05b2d9da3d52ff23dd856587a4fed25a13ad7d2544429e9fa8f2a",
   "host": "0x6f60b1b0"
  },
  "0x6f61cfa0": {
   "handle": "0x6fbebe60",
   "tag": ".?AVCMissileParasite@@",
   "sha256": "dd01a4b6c415b81680ed0c627075e22d4977357a0fef691ec5124a31f89cc9bb",
   "host": "0x6f60b1d0"
  },
  "0x6f61cfb0": {
   "handle": "0x6fbebf08",
   "tag": ".?AVCMissilePhoenixFire@@",
   "sha256": "5829d461f13ddde7bc892b42154583ec749d2f9d2bf848dc6732caab434fd669",
   "host": "0x6f60b1f0"
  },
  "0x6f61cfc0": {
   "handle": "0x6fbec010",
   "tag": ".?AVCMissilePoisonAttack@@",
   "sha256": "7726dee877d3a2e39c07eb7070551fb80b151f2b9c7a0b56487dd575a73676e4",
   "host": "0x6f60b210"
  },
  "0x6f61cfd0": {
   "handle": "0x6fbec028",
   "tag": ".?AVCMissilePoisonAttackSplash@@",
   "sha256": "9c266c0441965be90ca488d8aec0cd0db7d756e4cd459c1fac8d5243aabe7ecb",
   "host": "0x6f60b230"
  },
  "0x6f61cfe0": {
   "handle": "0x6fbec040",
   "tag": ".?AVCMissileSlowPoison@@",
   "sha256": "4608691494c727de5c6bf752481e4ae0204574f55c2eda1a91c6a70ea40a96f0",
   "host": "0x6f60b250"
  },
  "0x6f61cff0": {
   "handle": "0x6fbec058",
   "tag": ".?AVCMissileSlowPoisonSplash@@",
   "sha256": "6fb7a3089b6fbfb0e717ec15a16309ac3a0a47244fc955f995fe0e45b3bfebaf",
   "host": "0x6f60b270"
  },
  "0x6f631510": {
   "handle": "0x6fbec16c",
   "tag": ".?AVCChangeMask@@",
   "sha256": "3fbd524c370204e8652872dfc9d3712ac3450ce4731c30571995ecc72ed32bce",
   "host": "0x6f630d40"
  },
  "0x6f631520": {
   "handle": "0x6fbec19c",
   "tag": ".?AVCCreepCampIndicator@@",
   "sha256": "9d0078b3ca854099ce6e471d75800015fa7c4a520f39e3d12255fa967a9169e6",
   "host": "0x6f630d60"
  },
  "0x6f631530": {
   "handle": "0x6fbec184",
   "tag": ".?AVCCreepCampUI@@",
   "sha256": "bf8e4c4dabc548e677a72c6a37c19f4883e1eb3afdefe4262c12ab21af1622ad",
   "host": "0x6f630d80"
  },
  "0x6f634e80": {
   "handle": "0x6fbec1c4",
   "tag": ".?AVCWidget@@",
   "sha256": "ad129a2e37123987b3d47977c6fe70ee1b0ea2b9a796804b3c3e7f4e7b51ff58",
   "host": "0x6f633380"
  },
  "0x6f6372d0": {
   "handle": "0x6fbec1fc",
   "tag": ".?AVCSelectable@@",
   "sha256": "753c5ef779fa26dcacf4bb03385c0fa255dfb17113396f1df0e01b3d1148e675",
   "host": "0x6f6370f0"
  },
  "0x6f63ad80": {
   "handle": "0x6fbec220",
   "tag": ".?AVCItem@@",
   "sha256": "4cba17e2c529a2065164a85cb3f31cf129e9fbbb3989533577b2f76f1f5d7562",
   "host": "0x6f639d70"
  },
  "0x6f6689c0": {
   "handle": "0x6fbec2a8",
   "tag": ".?AVCDetectedData@@",
   "sha256": "de2b7936997b6c1ce71002b1f611aa840e5edc46d38518457f5f146c904f2775",
   "host": "0x6f655f90"
  },
  "0x6f6689d0": {
   "handle": "0x6fbec894",
   "tag": ".?AVCOrder@@",
   "sha256": "5cb36f3f617cfaccf7dc969814e68ba8ff75e639e4030cf12aa69c54d040dd3b",
   "host": "0x6f655fb0"
  },
  "0x6f6689e0": {
   "handle": "0x6fbec8c4",
   "tag": ".?AVCOrderPoint2@@",
   "sha256": "4cac759ddc1dfac90c33c24fd2f9be758fad912f1b1b08e65e221ae2dba4993e",
   "host": "0x6f655fd0"
  },
  "0x6f6689f0": {
   "handle": "0x6fbec8ac",
   "tag": ".?AVCOrderPoint@@",
   "sha256": "439a07d8bfe0d9a49b37788d2fa0abff2eff01eaac75d3228641724021cb2ba4",
   "host": "0x6f655ff0"
  },
  "0x6f668a00": {
   "handle": "0x6fbec924",
   "tag": ".?AVCOrderReviveCancel@@",
   "sha256": "561cc75326e40102fc2293abc6ae61adc85d3ba5ca84929aa69b58a3bc4f9505",
   "host": "0x6f656010"
  },
  "0x6f668a10": {
   "handle": "0x6fbec8f4",
   "tag": ".?AVCOrderTarget2@@",
   "sha256": "406336cebf2476eef03aabd5e0d5b9ad0e0de47898fbe30f56916af687bba741",
   "host": "0x6f656030"
  },
  "0x6f668a20": {
   "handle": "0x6fbec8dc",
   "tag": ".?AVCOrderTarget@@",
   "sha256": "ec01ba3a68b130c4da41b20aee29876fd357aaeb9c4d412f2187a67b81d268f4",
   "host": "0x6f656050"
  },
  "0x6f668a30": {
   "handle": "0x6fbec90c",
   "tag": ".?AVCOrderTrainCancel@@",
   "sha256": "9961f92d501e4b4f9b44954fef8dee8fbfb263b2aa475be115d07fbf5cc6e9ac",
   "host": "0x6f656070"
  },
  "0x6f668a40": {
   "handle": "0x6fbec2c0",
   "tag": ".?AVCSharedVisionData@@",
   "sha256": "821da4658be068b041b435de68dc88729745c44fc3c273e9d53313c5cbb308a6",
   "host": "0x6f656090"
  },
  "0x6f668a50": {
   "handle": "0x6fbec93c",
   "tag": ".?AVCTask@@",
   "sha256": "ffacd88c605033a200e655e0477a2691fa1933260e69ae3f9d10db48ae6c9573",
   "host": "0x6f6560b0"
  },
  "0x6f668a60": {
   "handle": "0x6fbec984",
   "tag": ".?AVCTaskAction@@",
   "sha256": "9d20961e48c7e2de38f3d2ba7c0598969f3b5b2905360a37dc94062174894eff",
   "host": "0x6f6560d0"
  },
  "0x6f668a70": {
   "handle": "0x6fbeca2c",
   "tag": ".?AVCTaskGhost@@",
   "sha256": "7aa59385258f44efce5597e31eea9c5b12f01ea2bb96d4d13efcce0662c4540e",
   "host": "0x6f6560f0"
  },
  "0x6f668a80": {
   "handle": "0x6fbec99c",
   "tag": ".?AVCTaskOrderParam@@",
   "sha256": "e1304511be4961be085771ffc7c4327e0bbcea027c27df6c605fc3a7235d471d",
   "host": "0x6f656110"
  },
  "0x6f668a90": {
   "handle": "0x6fbec954",
   "tag": ".?AVCTaskParam@@",
   "sha256": "c0f33abf0144b88ade38ae3ebde11cfec7e847a4e3aa20e237d45071d4b9d7af",
   "host": "0x6f656130"
  },
  "0x6f668aa0": {
   "handle": "0x6fbec9cc",
   "tag": ".?AVCTaskPoint2@@",
   "sha256": "cb7b9251ed005e5ad9129314222d048991521a2a3a1b48f264f0a5cf09e78407",
   "host": "0x6f656150"
  },
  "0x6f668ab0": {
   "handle": "0x6fbec9b4",
   "tag": ".?AVCTaskPoint@@",
   "sha256": "960bee2735b4ba8552259d0cc66396ca6d44dbedd9d98884aa9bbc71ed8e0119",
   "host": "0x6f656170"
  },
  "0x6f668ac0": {
   "handle": "0x6fbec9e4",
   "tag": ".?AVCTaskPointAndTarget@@",
   "sha256": "692ae6644d3f74c0f890a6506f82e2e2dfb16e8b5792ed43f4e3ffe25ee8dbf0",
   "host": "0x6f656190"
  },
  "0x6f668ad0": {
   "handle": "0x6fbec96c",
   "tag": ".?AVCTaskRotate@@",
   "sha256": "426c29a02c07bde900fae30eda7ae0081cbac88896d7e276cecaec48375a806d",
   "host": "0x6f6561b0"
  },
  "0x6f668ae0": {
   "handle": "0x6fbeca14",
   "tag": ".?AVCTaskTarget2@@",
   "sha256": "34afa48d2afe427260ffeaf65e802178a968d3afbd3f4914bbacd985d987ea28",
   "host": "0x6f6561d0"
  },
  "0x6f668af0": {
   "handle": "0x6fbec9fc",
   "tag": ".?AVCTaskTarget@@",
   "sha256": "c48e43b47309f5cf0295d7b2b720439a2d036a54f4e907490b2b7955c14152ab",
   "host": "0x6f6561f0"
  },
  "0x6f668b00": {
   "handle": "0x6fbec290",
   "tag": ".?AVCUnit@@",
   "sha256": "e33958aba3f128f8a3ab8a7d52bf5afeabb3ed539d91daf0def66b739b0dc782",
   "host": "0x6f656210"
  },
  "0x6f668b10": {
   "handle": "0x6fbec6e0",
   "tag": ".?AVCUnitAcquireEventData@@",
   "sha256": "31494a70798d089f94573b390b02b02e7f491c158f249ce39a0a888b08da3502",
   "host": "0x6f656230"
  },
  "0x6f668b20": {
   "handle": "0x6fbec710",
   "tag": ".?AVCUnitAttackedEventData@@",
   "sha256": "9c8b965c29d60861c634230b9085e85c574995b45a2e1e50be69a7a038e2ee91",
   "host": "0x6f656250"
  },
  "0x6f668b30": {
   "handle": "0x6fbec5c0",
   "tag": ".?AVCUnitChangeOwnerEventData@@",
   "sha256": "f5a91724c412e500e01310977478200603f4f9c936545250c7056aa43091514c",
   "host": "0x6f656270"
  },
  "0x6f668b40": {
   "handle": "0x6fbec578",
   "tag": ".?AVCUnitConstructCancelEventData@@",
   "sha256": "50105b709aba7b725907c7ab93189122172340b5922de0f5566fcedbea9560d9",
   "host": "0x6f656290"
  },
  "0x6f668b50": {
   "handle": "0x6fbec560",
   "tag": ".?AVCUnitConstructEventDataBase@@",
   "sha256": "4d752f326fbcb7df0e13120ce55c6f99d8044f3e1946f91ced2c62fc137eede3",
   "host": "0x6f6562b0"
  },
  "0x6f668b60": {
   "handle": "0x6fbec590",
   "tag": ".?AVCUnitConstructFinishEventData@@",
   "sha256": "7df199cbba4921cd638eaa1d9c2a547a52d608ed6075a461858d647136e3a867",
   "host": "0x6f6562d0"
  },
  "0x6f668b70": {
   "handle": "0x6fbec500",
   "tag": ".?AVCUnitDamagedEventData@@",
   "sha256": "fcd9f7f8e29efb90e2371dcb1c1ccd1fc8f0921d0aaae57af7cfef7ccba40b34",
   "host": "0x6f6562f0"
  },
  "0x6f668b80": {
   "handle": "0x6fbec728",
   "tag": ".?AVCUnitDeathEventData@@",
   "sha256": "ab48e0e19ed3e58cc997289140164e4022c8c13286ff053030a4dbb355076f48",
   "host": "0x6f656310"
  },
  "0x6f668b90": {
   "handle": "0x6fbec518",
   "tag": ".?AVCUnitDecayEventData@@",
   "sha256": "dc614e0ea6cc57fa11fe934b34e3861ca994f4dbffd2308280fb54be9b6c5b91",
   "host": "0x6f656330"
  },
  "0x6f668ba0": {
   "handle": "0x6fbec548",
   "tag": ".?AVCUnitDeselectedEventData@@",
   "sha256": "97144484cde5e3011c6820be439a456ca109f1d77ef9c79f5ae60df9d50b51d8",
   "host": "0x6f656350"
  },
  "0x6f668bb0": {
   "handle": "0x6fbec680",
   "tag": ".?AVCUnitDetectedEventData@@",
   "sha256": "28ecb1959a1f2ac3455ce2ef97a8cd8e68453c090e85a3bf6914d1a65de1a1f8",
   "host": "0x6f656370"
  },
  "0x6f668bc0": {
   "handle": "0x6fbec4d0",
   "tag": ".?AVCUnitEventDataBase@@",
   "sha256": "9dbe3b63f6a2abb8bdcff85c5522bb9b2919a17d37f0c63bb1e9c20e0b432ca6",
   "host": "0x6f656390"
  },
  "0x6f668bd0": {
   "handle": "0x6fbec848",
   "tag": ".?AVCUnitEventHeroSkillData@@",
   "sha256": "88d00c558af5ef0c6c2fb57a7d77a744c1877e204feef0c9d67b4eb6246b226d",
   "host": "0x6f6563b0"
  },
  "0x6f668be0": {
   "handle": "0x6fbec6b0",
   "tag": ".?AVCUnitEventOtherUnitDataBase@@",
   "sha256": "9a63bae507a148609c1b9e84d1d8c1f2743007a050134f5340f1b24cb8912c28",
   "host": "0x6f6563d0"
  },
  "0x6f668bf0": {
   "handle": "0x6fbec698",
   "tag": ".?AVCUnitHiddenEventData@@",
   "sha256": "674b962243d1e976a3b33665e541ccdb987130ee44edfed39568dc29752a9d33",
   "host": "0x6f6563f0"
  },
  "0x6f668c00": {
   "handle": "0x6fbec6f8",
   "tag": ".?AVCUnitInRangeEventData@@",
   "sha256": "c923d936cb0397982df227b7275e52f63871ac4b4b7ee9811d9abcc48da4eb73",
   "host": "0x6f656410"
  },
  "0x6f668c10": {
   "handle": "0x6fbec860",
   "tag": ".?AVCUnitItemEventData@@",
   "sha256": "e95736aadfd6b58ac0394287fb7f6da32b57a64c9ada02b2f5b6acd6ba8f7bb0",
   "host": "0x6f656430"
  },
  "0x6f668c20": {
   "handle": "0x6fbec878",
   "tag": ".?AVCUnitLoadEventData@@",
   "sha256": "ef99c103653a65c26ca8b28ddc0b608afd17cdad590c9d11a41929db61b1c986",
   "host": "0x6f656450"
  },
  "0x6f668c30": {
   "handle": "0x6fbec7e8",
   "tag": ".?AVCUnitOrderEventData@@",
   "sha256": "3ac0f05e49e90ed675d8f01dd241c29aa8505cc504aa42ad1d81c559a7382a56",
   "host": "0x6f656470"
  },
  "0x6f668c40": {
   "handle": "0x6fbec800",
   "tag": ".?AVCUnitOrderPointEventData@@",
   "sha256": "491de55d347feeced4ea49bb18d8d9e5280df9beb8cc61fde87bd34568cb77a0",
   "host": "0x6f656490"
  },
  "0x6f668c50": {
   "handle": "0x6fbec818",
   "tag": ".?AVCUnitOrderTargetEventData@@",
   "sha256": "9463d9c21cdd6e14c5d945ef25c617d0e88c0bec205cc938a017f211d33863df",
   "host": "0x6f6564b0"
  },
  "0x6f668c60": {
   "handle": "0x6fbec2d8",
   "tag": ".?AVCUnitRefList@@",
   "sha256": "a006a1cf51d2123c509bebb43d23604fd30f1dbe8257d52d10e47104507e8bfa",
   "host": "0x6f6564d0"
  },
  "0x6f668c70": {
   "handle": "0x6fbec6c8",
   "tag": ".?AVCUnitRescueEventData@@",
   "sha256": "95938123cc3b4c5177cfe6844670ad5549b909fd168afd46b798e6b21d03628f",
   "host": "0x6f6564f0"
  },
  "0x6f668c80": {
   "handle": "0x6fbec650",
   "tag": ".?AVCUnitResearchCancelEventData@@",
   "sha256": "f8c739535002807c698dd247fe9db4deaaa8aa80b1c634800c21551be26fefba",
   "host": "0x6f656510"
  },
  "0x6f668c90": {
   "handle": "0x6fbec620",
   "tag": ".?AVCUnitResearchEventDataBase@@",
   "sha256": "34891ccd88eceb08d3bbf2ded9d77cefc1dfded3f97b5a87f2f6b0797b9aa3d7",
   "host": "0x6f656530"
  },
  "0x6f668ca0": {
   "handle": "0x6fbec668",
   "tag": ".?AVCUnitResearchFinishEventData@@",
   "sha256": "9d4d2ee3e54db127fe7b439b958051caa0ddacb2e7742fe82133b84609ec3d9d",
   "host": "0x6f656550"
  },
  "0x6f668cb0": {
   "handle": "0x6fbec638",
   "tag": ".?AVCUnitResearchStartEventData@@",
   "sha256": "55f033d8840006d1071afc5a4d9dd33f0623df44e40faf31d892f6a6f757592b",
   "host": "0x6f656570"
  },
  "0x6f668cc0": {
   "handle": "0x6fbec530",
   "tag": ".?AVCUnitSelectedEventData@@",
   "sha256": "31e060c0b2abbca1c22356829f33a2e8482b6befbf3933510c4df1041ae430f1",
   "host": "0x6f656590"
  },
  "0x6f668cd0": {
   "handle": "0x6fbec7b8",
   "tag": ".?AVCUnitSellEventData@@",
   "sha256": "b11c467f3297ad4250504fdfab7a4b0ca26c9f2f7b4deab29abca8092e6ee556",
   "host": "0x6f6565b0"
  },
  "0x6f668ce0": {
   "handle": "0x6fbec7d0",
   "tag": ".?AVCUnitSellItemEventData@@",
   "sha256": "5daa2ee09384cb94ded98f9e6e7979acd06e71a17dc8a56e7b97704c240dd770",
   "host": "0x6f6565d0"
  },
  "0x6f668cf0": {
   "handle": "0x6fbec830",
   "tag": ".?AVCUnitSpellEventDataBase@@",
   "sha256": "28ccc4a81e6c34209c3d44e20070c804225aecca1ce56de01648826793dd137c",
   "host": "0x6f6565f0"
  },
  "0x6f668d00": {
   "handle": "0x6fbec4e8",
   "tag": ".?AVCUnitStateLimitEventData@@",
   "sha256": "e84aef87051cb8d32118d72369494f8c04581d319aefd092a91c6b6364d00b05",
   "host": "0x6f656610"
  },
  "0x6f668d10": {
   "handle": "0x6fbec740",
   "tag": ".?AVCUnitSummonedEventData@@",
   "sha256": "c2c1df346379f6df800390dcf1387d3322eeccdab0b91a92e92fb135493a8d11",
   "host": "0x6f656630"
  },
  "0x6f668d20": {
   "handle": "0x6fbec788",
   "tag": ".?AVCUnitTrainCancelEventData@@",
   "sha256": "2b3d5037d12760633c391f535da7558e96887b86071766ae396639c1dc74bc33",
   "host": "0x6f656650"
  },
  "0x6f668d30": {
   "handle": "0x6fbec758",
   "tag": ".?AVCUnitTrainEventDataBase@@",
   "sha256": "34f312bb8e4c740a672b648bb10b729526a7f538d9486c0d6267630eb23cf0d2",
   "host": "0x6f656670"
  },
  "0x6f668d40": {
   "handle": "0x6fbec7a0",
   "tag": ".?AVCUnitTrainFinishEventData@@",
   "sha256": "35c31639e24de39942207ff4cf8d3cec046b167df315926e337e4fac7588ae13",
   "host": "0x6f656690"
  },
  "0x6f668d50": {
   "handle": "0x6fbec770",
   "tag": ".?AVCUnitTrainStartEventData@@",
   "sha256": "fda9bf15f263f0e3c296773c1bfdce5185568f299f9ade70a0646340ae0d7c4b",
   "host": "0x6f6566b0"
  },
  "0x6f668d60": {
   "handle": "0x6fbec5f0",
   "tag": ".?AVCUnitUpgradeCancelEventData@@",
   "sha256": "8d9287f88d050b95ab8a44e66fcec96291739025782463b337385a7641872dc6",
   "host": "0x6f6566d0"
  },
  "0x6f668d70": {
   "handle": "0x6fbec5a8",
   "tag": ".?AVCUnitUpgradeEventDataBase@@",
   "sha256": "2ec5bd5540284ded9b5d0fa65020f5dc3958126e8f2c3ea1a8abfc379189f010",
   "host": "0x6f6566f0"
  },
  "0x6f668d80": {
   "handle": "0x6fbec608",
   "tag": ".?AVCUnitUpgradeFinishEventData@@",
   "sha256": "5e8338c84abb7a9e83799f0216e643e96a75ea9af88d5f32d8aaa3db49612a29",
   "host": "0x6f656710"
  },
  "0x6f668d90": {
   "handle": "0x6fbec5d8",
   "tag": ".?AVCUnitUpgradeStartEventData@@",
   "sha256": "df1fcb1bdde97c416cd5cd580246658e0855e8c14492d94f548efc91084a5e73",
   "host": "0x6f656730"
  },
  "0x6f690860": {
   "handle": "0x6fbecd80",
   "tag": ".?AVCUpgradeAddTechMaxAllowed@@",
   "sha256": "df94cf6d6e8e29831c7961a16f138cd60207593f2279167d25e8626ecaa70a79",
   "host": "0x6f68afc0"
  },
  "0x6f690870": {
   "handle": "0x6fbecd98",
   "tag": ".?AVCUpgradeAddUltraVision@@",
   "sha256": "d064be695e021b84e0080585d6ca49be46a4cf7fcac0a407a13256e88a58673f",
   "host": "0x6f68afe0"
  },
  "0x6f690880": {
   "handle": "0x6fbecdb0",
   "tag": ".?AVCUpgradeArmor@@",
   "sha256": "7bde4dd79bb1dadff57fe7b4815d4aebe9db6a9060e7151cfbdddf5c818cf08e",
   "host": "0x6f68b000"
  },
  "0x6f690890": {
   "handle": "0x6fbecdc8",
   "tag": ".?AVCUpgradeArmorType@@",
   "sha256": "a20901d2e62d9652cf17055d6dbebd4bd17ed60cec4dee70a04c03c25cc2495d",
   "host": "0x6f68b020"
  },
  "0x6f6908a0": {
   "handle": "0x6fbecde0",
   "tag": ".?AVCUpgradeAttack@@",
   "sha256": "3c9ae2a22dc77492f56b34bc026598a109d98b2fab20ee9e4124872a14051c96",
   "host": "0x6f68b040"
  },
  "0x6f6908b0": {
   "handle": "0x6fbece10",
   "tag": ".?AVCUpgradeAttackDamageLoss@@",
   "sha256": "2ac9d0aa020a5444e656a3b62b06959529c01aad6c2517e01f1bedc566f17af9",
   "host": "0x6f68b060"
  },
  "0x6f6908c0": {
   "handle": "0x6fbece28",
   "tag": ".?AVCUpgradeAttackDice@@",
   "sha256": "f744eb8e95af7bc0ac12768dd8b4789a4fa50aa3798d0562c24c9c10cfe9c313",
   "host": "0x6f68b080"
  },
  "0x6f6908d0": {
   "handle": "0x6fbecdf8",
   "tag": ".?AVCUpgradeAttackEx@@",
   "sha256": "c58c555a7748ba8edeb2d90cea069b201b90514ee7ba1a7a9b8112bcfdfd25f7",
   "host": "0x6f68b0a0"
  },
  "0x6f6908e0": {
   "handle": "0x6fbece40",
   "tag": ".?AVCUpgradeAttackRange@@",
   "sha256": "a87c19c67d1110fa7f061ea008fe9eab2dde4e552364de340ee579829720b4ae",
   "host": "0x6f68b0c0"
  },
  "0x6f6908f0": {
   "handle": "0x6fbece58",
   "tag": ".?AVCUpgradeAttackSpeed@@",
   "sha256": "ddd65c2de631dd5286c4196ce092e7f3c77d0964f38806d0467e7c78d5e60c13",
   "host": "0x6f68b0e0"
  },
  "0x6f690900": {
   "handle": "0x6fbece70",
   "tag": ".?AVCUpgradeAttackSpillDistance@@",
   "sha256": "9a2f102d037c92f1995b583e2477974ae23bf3b68076a613558d0547d8e053cb",
   "host": "0x6f68b100"
  },
  "0x6f690910": {
   "handle": "0x6fbece88",
   "tag": ".?AVCUpgradeAttackSpillRadius@@",
   "sha256": "0fe6f98d6383e756cfb733b21cff95c02c2feee46d0a88771d218243035e971a",
   "host": "0x6f68b120"
  },
  "0x6f690920": {
   "handle": "0x6fbecea0",
   "tag": ".?AVCUpgradeAttackTargetCount@@",
   "sha256": "42bcca406d00ccfac542ea0c50285684b0fd452b2482729fc62e48c3d70b8db3",
   "host": "0x6f68b140"
  },
  "0x6f690930": {
   "handle": "0x6fbeceb8",
   "tag": ".?AVCUpgradeAuraData@@",
   "sha256": "130c3db321982150a97bead1e9e1fc40479312cb107779436ed0e0bba77e695e",
   "host": "0x6f68b160"
  },
  "0x6f690940": {
   "handle": "0x6fbecd68",
   "tag": ".?AVCUpgradeEffect@@",
   "sha256": "521c2bd0b8aec35c655c5d0f8a05bb3e502d50702eade54f821a64e44c0ce74a",
   "host": "0x6f68b180"
  },
  "0x6f690950": {
   "handle": "0x6fbeced0",
   "tag": ".?AVCUpgradeEnableWeapon@@",
   "sha256": "a16443071150d2e5a7ea267b929b5bc423ee5babbc155b15264f2b070c59416e",
   "host": "0x6f68b1a0"
  },
  "0x6f690960": {
   "handle": "0x6fbecee8",
   "tag": ".?AVCUpgradeEntangle@@",
   "sha256": "89d512555f39d81a81ecb35420e13dcc6652fcd90bc71e6b58ad417316e9799f",
   "host": "0x6f68b1c0"
  },
  "0x6f690970": {
   "handle": "0x6fbecf00",
   "tag": ".?AVCUpgradeHitPoints@@",
   "sha256": "c214f0d580c295f4190e30982b58082082d0568c2029d476c26e81a27982c78f",
   "host": "0x6f68b1e0"
  },
  "0x6f690980": {
   "handle": "0x6fbecf18",
   "tag": ".?AVCUpgradeHitPointsEx@@",
   "sha256": "d078aa3daa7f879907163cba8a37a36c81602e98238b4fdd409410274cdd289b",
   "host": "0x6f68b200"
  },
  "0x6f690990": {
   "handle": "0x6fbecf30",
   "tag": ".?AVCUpgradeHitPointsRegen@@",
   "sha256": "e44b8ea4057cddab7a524b9256206d13339253be396ff3991c55db643a558e36",
   "host": "0x6f68b220"
  },
  "0x6f6909a0": {
   "handle": "0x6fbecf48",
   "tag": ".?AVCUpgradeLumberJack@@",
   "sha256": "59d3242ce51628fbe56ac3606467565349da01a6fa4ef7df0c6bf784467934b9",
   "host": "0x6f68b240"
  },
  "0x6f6909b0": {
   "handle": "0x6fbecf60",
   "tag": ".?AVCUpgradeMagicImmunity@@",
   "sha256": "a19bf38d0acd060ac84a8db4284f1cafd47aa69a9eeebc3c4aab49d88e014791",
   "host": "0x6f68b260"
  },
  "0x6f6909c0": {
   "handle": "0x6fbecf78",
   "tag": ".?AVCUpgradeMana@@",
   "sha256": "ac7efa7ad3629a2f55c39fd608202c4ff505640f0c48d6edfec3a817f9dba20e",
   "host": "0x6f68b280"
  },
  "0x6f6909d0": {
   "handle": "0x6fbecf90",
   "tag": ".?AVCUpgradeManaEx@@",
   "sha256": "f6dfec259ecef47fc8d8ee654bce6ea5f806d93dd116d2e45e2d8e3de39ff2c2",
   "host": "0x6f68b2a0"
  },
  "0x6f6909e0": {
   "handle": "0x6fbecfa8",
   "tag": ".?AVCUpgradeManaRegen@@",
   "sha256": "952b24f81293fa597150491efdc8c0624f73b0ca5ca68dd776ace442a0fae82d",
   "host": "0x6f68b2c0"
  },
  "0x6f6909f0": {
   "handle": "0x6fbecfc0",
   "tag": ".?AVCUpgradeMining@@",
   "sha256": "932e3544f098f2a4b2ea8e7f55bf48e5cdb7ab86854896f1208d53056aeedf6f",
   "host": "0x6f68b2e0"
  },
  "0x6f690a00": {
   "handle": "0x6fbecfd8",
   "tag": ".?AVCUpgradeMove@@",
   "sha256": "4951f4a270d6f5897102ad846e507fc8192f473d15d5fbab116cdc4901a740a7",
   "host": "0x6f68b300"
  },
  "0x6f690a10": {
   "handle": "0x6fbecff0",
   "tag": ".?AVCUpgradeMoveEx@@",
   "sha256": "b97a679c14dee3be5c6f653980a317c7757f0d874f16155d8950e63b3c8ac7d4",
   "host": "0x6f68b320"
  },
  "0x6f690a20": {
   "handle": "0x6fbed008",
   "tag": ".?AVCUpgradeRaiseDead@@",
   "sha256": "ab46f2b1416fd0a7e271dfbf27cb0c694047cc9c0365cc5f4aa2cbcab5f4ec07",
   "host": "0x6f68b340"
  },
  "0x6f690a30": {
   "handle": "0x6fbed020",
   "tag": ".?AVCUpgradeRootWeapons@@",
   "sha256": "e29de5d8c81be82ad60ac776587e851bd35bd6445ed90a516fa89a0b455f889f",
   "host": "0x6f68b360"
  },
  "0x6f690a40": {
   "handle": "0x6fbed038",
   "tag": ".?AVCUpgradeSight@@",
   "sha256": "56ee5095a8852795ef5e17362b98b882a6fe57234c0f7e3f95878bf88707b8af",
   "host": "0x6f68b380"
  },
  "0x6f690a50": {
   "handle": "0x6fbed050",
   "tag": ".?AVCUpgradeSpell@@",
   "sha256": "ff3f4a5e7846b642caa6587796cad9915cc6f00998b648a939bcb888c0d28f4c",
   "host": "0x6f68b3a0"
  },
  "0x6f690a60": {
   "handle": "0x6fbed068",
   "tag": ".?AVCUpgradeSpikes@@",
   "sha256": "69b2b36d95dd3a4ff81509e3650363e9ce1f798976456cb852c7dc8751afaa82",
   "host": "0x6f68b3c0"
  },
  "0x6f690a70": {
   "handle": "0x6fbed080",
   "tag": ".?AVCUpgradeUprootWeapons@@",
   "sha256": "fe8ce8c01df08f98146978f0e4ab4ca8a4676e91e1ddcacdc3c5ed6ad71a3d4b",
   "host": "0x6f68b3e0"
  },
  "0x6f6a0d60": {
   "handle": "0x6fbed0b8",
   "tag": ".?AVCWar3Image@@",
   "sha256": "146a018de2bb7977a7be7139b6f3c7fae4e042de86dd2171a8b2afc36d8fe1dd",
   "host": "0x6f6a0bd0"
  },
  "0x6f6a44b0": {
   "handle": "0x6fbed0d8",
   "tag": ".?AVCDestructable@@",
   "sha256": "8e354b8839eb23e098342464ccd31dbf7e5e8c2c54597439882fc3fc82ba10fc",
   "host": "0x6f6a3250"
  },
  "0x6f6ac3f0": {
   "handle": "0x6fbed154",
   "tag": ".?AVCPlayerUpgrade@@",
   "sha256": "42d921f03587b0db57703d579fb899ea80974a27da7c4d3c9bd3fad0f8525652",
   "host": "0x6f6aaaa0"
  },
  "0x6f6b4960": {
   "handle": "0x6fbed174",
   "tag": ".?AVCArtillery@@",
   "sha256": "6fb65d83e7f68bcb294f4c2f84fd3d9bbb56b186597f9ec9fed835d3893845ce",
   "host": "0x6f6b1080"
  },
  "0x6f6b4970": {
   "handle": "0x6fbed18c",
   "tag": ".?AVCArtilleryLine@@",
   "sha256": "c70b936e72aebdb1a64c88b65f74b3b6ca79c62d1d4544a6e1f79a6eef0dd576",
   "host": "0x6f6b10a0"
  },
  "0x6f6b4980": {
   "handle": "0x6fbed1a4",
   "tag": ".?AVCBuffArtillery@@",
   "sha256": "52b734364a0d3dd99cd75a59db42e9c8d3e8a614cb8ac5e4609b97cdc513f3a4",
   "host": "0x6f6b10c0"
  },
  "0x6f6b4990": {
   "handle": "0x6fbed1c4",
   "tag": ".?AVCBuffMissile@@",
   "sha256": "834ccb6c95d41a810f23fd71819cd87b55eb021bb700340d9144629c39206e31",
   "host": "0x6f6b10e0"
  },
  "0x6f6b49a0": {
   "handle": "0x6fbed1dc",
   "tag": ".?AVCBuffMissileSplash@@",
   "sha256": "267b245b28995bac9ccc6f1d0c45280c0f9736bcbe5de8c44a253ff9643baf6b",
   "host": "0x6f6b1100"
  },
  "0x6f6b49b0": {
   "handle": "0x6fbed20c",
   "tag": ".?AVCBullet@@",
   "sha256": "fdf1bab416e624d00ffbfc0860156b7c014549007a9011356e1380a52b6e7fee",
   "host": "0x6f6b1120"
  },
  "0x6f6b49c0": {
   "handle": "0x6fbed1f4",
   "tag": ".?AVCBulletBase@@",
   "sha256": "70a2344a675aa38a437fcb65f33e7c956168b3ce14e5dfcbe5fb41325ebf6c96",
   "host": "0x6f6b1140"
  },
  "0x6f6b49d0": {
   "handle": "0x6fbed224",
   "tag": ".?AVCBulletPath@@",
   "sha256": "48f789a25f3d0b3a2017038ff48c74fff685835079962a770d962ab411b46d89",
   "host": "0x6f6b1160"
  },
  "0x6f6b49e0": {
   "handle": "0x6fbed2ec",
   "tag": ".?AVCDelayedAreaDamage@@",
   "sha256": "c882b0c978e6b3035a26c32e5c7bcfe146d0cf482c294ec5dfa7cf7eae5c01d1",
   "host": "0x6f6b1180"
  },
  "0x6f6b49f0": {
   "handle": "0x6fbed23c",
   "tag": ".?AVCMissile@@",
   "sha256": "1c827e79aead5056d9bf55e7bbf427e5e9855bb3b70ee48c290d211d0e67af2d",
   "host": "0x6f6b11a0"
  },
  "0x6f6b4a00": {
   "handle": "0x6fbed284",
   "tag": ".?AVCMissileBounce@@",
   "sha256": "ef573ab16e29ab1c6bcf4265019028798cd1c48f2836c85c2c0c12d7065a70dc",
   "host": "0x6f6b11c0"
  },
  "0x6f6b4a10": {
   "handle": "0x6fbed29c",
   "tag": ".?AVCMissileLine@@",
   "sha256": "f5a5aa7b8328491208d3b9c17e4384909912f7d0333f6ffe391e15109611b581",
   "host": "0x6f6b11e0"
  },
  "0x6f6b4a20": {
   "handle": "0x6fbed254",
   "tag": ".?AVCMissilePath@@",
   "sha256": "a1ecf30b9918c1d261dd8ca1e91f8d82e5c136e80e1b9801805550c922a88fd6",
   "host": "0x6f6b1200"
  },
  "0x6f6b4a30": {
   "handle": "0x6fbed26c",
   "tag": ".?AVCMissileSplash@@",
   "sha256": "6c2384f4842fb2450d1a0a6334d86b5b4f20d5714e9d0af71322827b6e9f9a49",
   "host": "0x6f6b1220"
  },
  "0x6f6b4a40": {
   "handle": "0x6fbed2bc",
   "tag": ".?AVCRope@@",
   "sha256": "6d9cc50ba78058ff46202b511da347a77b3ac26dd93aac3df1f8669e95dd026c",
   "host": "0x6f6b1240"
  },
  "0x6f6b4a50": {
   "handle": "0x6fbed2d4",
   "tag": ".?AVCRopeBase@@",
   "sha256": "61ec3e5d0a90874cae20f97d30265f83dde516b8f2f8ce387ec2314c3ef72f28",
   "host": "0x6f6b1260"
  },
  "0x6f6bb220": {
   "handle": "0x6fbed304",
   "tag": ".?AVCEffectImage@@",
   "sha256": "a3e25e058dce0154775391db45e8a9de276d90205b073ed858a7d39af25e5a7a",
   "host": "0x6f6ba140"
  },
  "0x6f6bb230": {
   "handle": "0x6fbed324",
   "tag": ".?AVCEffectImageFogged@@",
   "sha256": "5405f4a0381b3016f9cb3c52f4f4d1496cae6b37ef9776719f5119d4019aee58",
   "host": "0x6f6ba160"
  },
  "0x6f6bb240": {
   "handle": "0x6fbed33c",
   "tag": ".?AVCEffectImagePos@@",
   "sha256": "8fb826c84321976c943851b4d6be23758210bc4c0b1a529650b00cc87e6df091",
   "host": "0x6f6ba180"
  },
  "0x6f6bb250": {
   "handle": "0x6fbed358",
   "tag": ".?AVCEffectProcedural@@",
   "sha256": "2b73041990a314dad68a867e74f69800f914ed99e048ce27b291803ff8ea3039",
   "host": "0x6f6ba1a0"
  },
  "0x6f6bb260": {
   "handle": "0x6fbed370",
   "tag": ".?AVCEffectRangeListener@@",
   "sha256": "fbfd163eafdcc368bb05431f254579ad4bb352cc8876aea8e466d00e7cbe0d53",
   "host": "0x6f6ba1c0"
  },
  "0x6f6bd0b0": {
   "handle": "0x6fbed398",
   "tag": ".?AVCGhostImage@@",
   "sha256": "70bd0690458b58b9fc76d34857eb8d365f7bbe6cad95e9d774c15885fc5ac7db",
   "host": "0x6f6bccd0"
  },
  "0x6f890630": {
   "handle": "0x6fbf183c",
   "tag": ".?AVCGuardPost@@",
   "sha256": "39a8b53e0ccedc7374eecfdf049130e54aa9bcc8c034b76d0d1eca2c9d230a7a",
   "host": "0x6f88de10"
  },
  "0x6f890640": {
   "handle": "0x6fbf1804",
   "tag": ".?AVCThreadAI@@",
   "sha256": "f18b34aaac4aae7611509b88a269c8ecdcd4f954ada52185e518713be3213e8f",
   "host": "0x6f88de30"
  },
  "0x6f89c000": {
   "handle": "0x6fbf1868",
   "tag": ".?AVCCompAI@@",
   "sha256": "93f91504bc03018703c63ca4647d83056a269f1be2bdfed555c6f85ad8008b01",
   "host": "0x6f8998b0"
  },
  "0x6f89c010": {
   "handle": "0x6fbf1880",
   "tag": ".?AVCCreepSpot@@",
   "sha256": "244ada4e60d9b57a4e83bb626accbcd79878a30f958a66f58c9608926ccdece6",
   "host": "0x6f8998d0"
  },
  "0x6f89c020": {
   "handle": "0x6fbf1898",
   "tag": ".?AVCTownSpot@@",
   "sha256": "fdd06dee7b46c5361903daa076d470db8dec271c6854de640266020d376ed680",
   "host": "0x6f8998f0"
  },
  "0x6f8a3170": {
   "handle": "0x6fbf18cc",
   "tag": ".?AVCUnitAI@@",
   "sha256": "af06eaab54f552ccbc32d1c2ff74fa7d98fc9a0cea1249062d8c5083c0d8a002",
   "host": "0x6f8a2da0"
  },
  "0x6f8a7550": {
   "handle": "0x6fbf18ec",
   "tag": ".?AVCCaptainAI@@",
   "sha256": "a9113fdc752468266e4994c947c17de87f49ffcb74b9d43d16ef8d1e9ccb1db3",
   "host": "0x6f8a5e00"
  }
 },
 "handle_bands": {
  "0x6fbb0000": 1,
  "0x6fbe0000": 1066,
  "0x6fbf0000": 7
 },
 "handle_min": "0x6fbb805c",
 "handle_max": "0x6fbf18ec",
 "getter_bands": {
  "0x6f020000": 1,
  "0x6f1e0000": 7,
  "0x6f210000": 26,
  "0x6f240000": 43,
  "0x6f250000": 28,
  "0x6f260000": 4,
  "0x6f270000": 4,
  "0x6f340000": 1,
  "0x6f3f0000": 94,
  "0x6f470000": 3,
  "0x6f4b0000": 136,
  "0x6f4f0000": 98,
  "0x6f500000": 2,
  "0x6f510000": 20,
  "0x6f530000": 109,
  "0x6f570000": 121,
  "0x6f5c0000": 135,
  "0x6f5d0000": 1,
  "0x6f610000": 107,
  "0x6f630000": 6,
  "0x6f660000": 62,
  "0x6f690000": 34,
  "0x6f6a0000": 3,
  "0x6f6b0000": 22,
  "0x6f890000": 5,
  "0x6f8a0000": 2
 },
 "family_min": "0x6f0219e0",
 "family_max": "0x6f8a7550",
 "shape_hist": {
  "d0f0": 1074,
  "d1f0": 1074,
  "ctor": 184,
  "other": 890
 },
 "triple_hist": {
  "ctor|d0f0|d1f0": 184,
  "d0f0|d1f0|other": 890
 },
 "d1f0_pre_top": [
  [
   "push 0 | push 0 | push esi",
   1074
  ]
 ],
 "d150_total": 890,
 "d150_mismatch": 0,
 "ctor_pools": [
  [
   "0x6f0219e0",
   "0x6f0218f0"
  ],
  [
   "0x6f1e4360",
   "0x6f1e1070"
  ],
  [
   "0x6f1e4370",
   "0x6f1e1120"
  ],
  [
   "0x6f1e4380",
   "0x6f1e11d0"
  ],
  [
   "0x6f1e4390",
   "0x6f1e1270"
  ],
  [
   "0x6f1e43a0",
   "0x6f1e1310"
  ],
  [
   "0x6f1e43b0",
   "0x6f1e13c0"
  ],
  [
   "0x6f1e43c0",
   "0x6f1e1460"
  ],
  [
   "0x6f215350",
   "0x6f2139d0"
  ],
  [
   "0x6f25bfe0",
   "0x6f25b140"
  ],
  [
   "0x6f25bff0",
   "0x6f25b1e0"
  ],
  [
   "0x6f25c000",
   "0x6f25b280"
  ],
  [
   "0x6f25c020",
   "0x6f25b390"
  ],
  [
   "0x6f25c090",
   "0x6f25b750"
  ],
  [
   "0x6f25c0c0",
   "0x6f25b8d0"
  ],
  [
   "0x6f27a210",
   "0x6f279f70"
  ],
  [
   "0x6f27a220",
   "0x6f27a010"
  ],
  [
   "0x6f3f95c0",
   "0x6f3f3930"
  ],
  [
   "0x6f3f9620",
   "0x6f3f3c00"
  ],
  [
   "0x6f3f9660",
   "0x6f3f3df0"
  ],
  [
   "0x6f3f9820",
   "0x6f3f4b20"
  ],
  [
   "0x6f3f9830",
   "0x6f3f4bc0"
  ],
  [
   "0x6f3f9840",
   "0x6f3f4c60"
  ],
  [
   "0x6f3f9850",
   "0x6f3f4d00"
  ],
  [
   "0x6f3f9890",
   "0x6f3f4ef0"
  ],
  [
   "0x6f3f98a0",
   "0x6f3f4f90"
  ],
  [
   "0x6f3f99f0",
   "0x6f3f5940"
  ],
  [
   "0x6f3f9a70",
   "0x6f3f5d10"
  ],
  [
   "0x6f3f9a90",
   "0x6f3f5e20"
  ],
  [
   "0x6f3f9aa0",
   "0x6f3f5ec0"
  ],
  [
   "0x6f3f9ab0",
   "0x6f3f5f60"
  ],
  [
   "0x6f3f9ac0",
   "0x6f3f6000"
  ],
  [
   "0x6f3f9ad0",
   "0x6f3f60a0"
  ],
  [
   "0x6f3f9ae0",
   "0x6f3f6140"
  ],
  [
   "0x6f3f9af0",
   "0x6f3f61e0"
  ],
  [
   "0x6f3f9b00",
   "0x6f3f6280"
  ],
  [
   "0x6f3f9b10",
   "0x6f3f6320"
  ],
  [
   "0x6f3f9b20",
   "0x6f3f63c0"
  ],
  [
   "0x6f3f9b30",
   "0x6f3f6460"
  ],
  [
   "0x6f3f9b40",
   "0x6f3f6500"
  ],
  [
   "0x6f3f9b50",
   "0x6f3f65a0"
  ],
  [
   "0x6f4b9e30",
   "0x6f4b3b80"
  ],
  [
   "0x6f4b9e40",
   "0x6f4b3c30"
  ],
  [
   "0x6f4b9f40",
   "0x6f4b43a0"
  ],
  [
   "0x6f4b9f50",
   "0x6f4b4440"
  ],
  [
   "0x6f4b9f60",
   "0x6f4b44f0"
  ],
  [
   "0x6f4b9f70",
   "0x6f4b4590"
  ],
  [
   "0x6f4b9f80",
   "0x6f4b4640"
  ],
  [
   "0x6f4b9fa0",
   "0x6f4b4750"
  ],
  [
   "0x6f4b9fd0",
   "0x6f4b48e0"
  ],
  [
   "0x6f4ba010",
   "0x6f4b4ad0"
  ],
  [
   "0x6f4ba030",
   "0x6f4b4be0"
  ],
  [
   "0x6f4ba040",
   "0x6f4b4c80"
  ],
  [
   "0x6f4ba090",
   "0x6f4b4ef0"
  ],
  [
   "0x6f4ba0a0",
   "0x6f4b4f90"
  ],
  [
   "0x6f4ba0b0",
   "0x6f4b5030"
  ],
  [
   "0x6f4ba0c0",
   "0x6f4b50d0"
  ],
  [
   "0x6f4ba0e0",
   "0x6f4b51e0"
  ],
  [
   "0x6f4ba0f0",
   "0x6f4b5280"
  ],
  [
   "0x6f4ba100",
   "0x6f4b5320"
  ],
  [
   "0x6f4ba120",
   "0x6f4b5440"
  ],
  [
   "0x6f4ba140",
   "0x6f4b5550"
  ],
  [
   "0x6f4ba180",
   "0x6f4b5750"
  ],
  [
   "0x6f4ba1a0",
   "0x6f4b5860"
  ],
  [
   "0x6f4ba1c0",
   "0x6f4b5970"
  ],
  [
   "0x6f4ba210",
   "0x6f4b5bd0"
  ],
  [
   "0x6f4ba250",
   "0x6f4b5dc0"
  ],
  [
   "0x6f4ba360",
   "0x6f4b6590"
  ],
  [
   "0x6f4ba450",
   "0x6f4b6cb0"
  ],
  [
   "0x6f4ba490",
   "0x6f4b6ec0"
  ],
  [
   "0x6f4ba5b0",
   "0x6f4b7780"
  ],
  [
   "0x6f4ba680",
   "0x6f4b7d80"
  ],
  [
   "0x6f4f8a20",
   "0x6f4f4510"
  ],
  [
   "0x6f4f8aa0",
   "0x6f4f48e0"
  ],
  [
   "0x6f4f8b20",
   "0x6f4f4cc0"
  ],
  [
   "0x6f4f8ba0",
   "0x6f4f5070"
  ],
  [
   "0x6f4f8c30",
   "0x6f4f54a0"
  ],
  [
   "0x6f4f8c90",
   "0x6f4f5780"
  ],
  [
   "0x6f4f8d30",
   "0x6f4f5c20"
  ],
  [
   "0x6f4f8d40",
   "0x6f4f5cd0"
  ],
  [
   "0x6f4f8e40",
   "0x6f4f6500"
  ],
  [
   "0x6f4f8f50",
   "0x6f4f6d00"
  ],
  [
   "0x6f4f8f90",
   "0x6f4f6f10"
  ],
  [
   "0x6f512110",
   "0x6f5113e0"
  ],
  [
   "0x6f512180",
   "0x6f511740"
  ],
  [
   "0x6f5121b0",
   "0x6f5118e0"
  ],
  [
   "0x6f5121c0",
   "0x6f511990"
  ],
  [
   "0x6f512200",
   "0x6f511ba0"
  ],
  [
   "0x6f53c630",
   "0x6f537b20"
  ],
  [
   "0x6f53c670",
   "0x6f537d10"
  ],
  [
   "0x6f53c680",
   "0x6f537dc0"
  ],
  [
   "0x6f53c690",
   "0x6f537e70"
  ],
  [
   "0x6f53c6b0",
   "0x6f537f90"
  ],
  [
   "0x6f53c6c0",
   "0x6f538030"
  ],
  [
   "0x6f53c6d0",
   "0x6f5380d0"
  ],
  [
   "0x6f53c720",
   "0x6f538340"
  ],
  [
   "0x6f53c730",
   "0x6f5383f0"
  ],
  [
   "0x6f53c740",
   "0x6f538490"
  ],
  [
   "0x6f53c750",
   "0x6f538530"
  ],
  [
   "0x6f53c760",
   "0x6f5385d0"
  ],
  [
   "0x6f53c770",
   "0x6f538670"
  ],
  [
   "0x6f53c780",
   "0x6f538710"
  ],
  [
   "0x6f53c790",
   "0x6f5387c0"
  ],
  [
   "0x6f53c7a0",
   "0x6f538870"
  ],
  [
   "0x6f53c810",
   "0x6f538be0"
  ],
  [
   "0x6f53c8e0",
   "0x6f539210"
  ],
  [
   "0x6f53c990",
   "0x6f539790"
  ],
  [
   "0x6f53c9d0",
   "0x6f5399c0"
  ],
  [
   "0x6f53c9e0",
   "0x6f539a60"
  ],
  [
   "0x6f53ca50",
   "0x6f539dc0"
  ],
  [
   "0x6f57c4e0",
   "0x6f576d30"
  ],
  [
   "0x6f57c4f0",
   "0x6f576dd0"
  ],
  [
   "0x6f57c550",
   "0x6f5770d0"
  ],
  [
   "0x6f57c570",
   "0x6f5771f0"
  ],
  [
   "0x6f57c5d0",
   "0x6f5774c0"
  ],
  [
   "0x6f57c5f0",
   "0x6f5775d0"
  ],
  [
   "0x6f57c600",
   "0x6f577670"
  ],
  [
   "0x6f57c610",
   "0x6f577710"
  ],
  [
   "0x6f57c620",
   "0x6f5777b0"
  ],
  [
   "0x6f57c650",
   "0x6f577930"
  ],
  [
   "0x6f57c660",
   "0x6f5779d0"
  ],
  [
   "0x6f57c680",
   "0x6f577ae0"
  ],
  [
   "0x6f57c6c0",
   "0x6f577cf0"
  ],
  [
   "0x6f57c710",
   "0x6f577f50"
  ],
  [
   "0x6f57c7c0",
   "0x6f578470"
  ],
  [
   "0x6f57c8a0",
   "0x6f578ad0"
  ],
  [
   "0x6f57c9d0",
   "0x6f5793b0"
  ],
  [
   "0x6f57c9f0",
   "0x6f5794c0"
  ],
  [
   "0x6f57ca70",
   "0x6f579900"
  ],
  [
   "0x6f5c7560",
   "0x6f5c0ce0"
  ],
  [
   "0x6f5c7570",
   "0x6f5c0d80"
  ],
  [
   "0x6f5c7580",
   "0x6f5c0e30"
  ],
  [
   "0x6f5c7590",
   "0x6f5c0ed0"
  ],
  [
   "0x6f5c75c0",
   "0x6f5c1050"
  ],
  [
   "0x6f5c7610",
   "0x6f5c12b0"
  ],
  [
   "0x6f5c76d0",
   "0x6f5c1870"
  ],
  [
   "0x6f5c76f0",
   "0x6f5c1980"
  ],
  [
   "0x6f5c7710",
   "0x6f5c1a90"
  ],
  [
   "0x6f5c7720",
   "0x6f5c1b30"
  ],
  [
   "0x6f5c77c0",
   "0x6f5c1fc0"
  ],
  [
   "0x6f5c77d0",
   "0x6f5c2060"
  ],
  [
   "0x6f5c7820",
   "0x6f5c22d0"
  ],
  [
   "0x6f5c7850",
   "0x6f5c2460"
  ],
  [
   "0x6f5c7890",
   "0x6f5c2670"
  ],
  [
   "0x6f5c78a0",
   "0x6f5c2710"
  ],
  [
   "0x6f5c78c0",
   "0x6f5c2840"
  ],
  [
   "0x6f5c78e0",
   "0x6f5c2950"
  ],
  [
   "0x6f5c78f0",
   "0x6f5c29f0"
  ],
  [
   "0x6f5c7960",
   "0x6f5c2d30"
  ],
  [
   "0x6f5c7990",
   "0x6f5c2eb0"
  ],
  [
   "0x6f5c79b0",
   "0x6f5c2fc0"
  ],
  [
   "0x6f5c7b70",
   "0x6f5c3cc0"
  ],
  [
   "0x6f5c7cb0",
   "0x6f5c46a0"
  ],
  [
   "0x6f5c7d10",
   "0x6f5c4970"
  ],
  [
   "0x6f5c7d20",
   "0x6f5c4a10"
  ],
  [
   "0x6f5c7d70",
   "0x6f5c4c90"
  ],
  [
   "0x6f5c7d80",
   "0x6f5c4d30"
  ],
  [
   "0x6f5c7db0",
   "0x6f5c4eb0"
  ],
  [
   "0x6f61c990",
   "0x6f617fd0"
  ],
  [
   "0x6f61c9e0",
   "0x6f618240"
  ],
  [
   "0x6f61ca00",
   "0x6f618350"
  ],
  [
   "0x6f61ca50",
   "0x6f6185c0"
  ],
  [
   "0x6f61ca70",
   "0x6f6186d0"
  ],
  [
   "0x6f61caa0",
   "0x6f618850"
  ],
  [
   "0x6f61cae0",
   "0x6f618a40"
  ],
  [
   "0x6f61cb60",
   "0x6f618e10"
  ],
  [
   "0x6f61cbf0",
   "0x6f619280"
  ],
  [
   "0x6f61cc00",
   "0x6f619320"
  ],
  [
   "0x6f61cc20",
   "0x6f619430"
  ],
  [
   "0x6f61cc40",
   "0x6f619560"
  ],
  [
   "0x6f61cc60",
   "0x6f619670"
  ],
  [
   "0x6f61cc70",
   "0x6f619710"
  ],
  [
   "0x6f61cc80",
   "0x6f6197b0"
  ],
  [
   "0x6f61ccc0",
   "0x6f6199b0"
  ],
  [
   "0x6f61ccf0",
   "0x6f619b40"
  ],
  [
   "0x6f61cd00",
   "0x6f619be0"
  ],
  [
   "0x6f61ce20",
   "0x6f61a460"
  ],
  [
   "0x6f61ce50",
   "0x6f61a5e0"
  ],
  [
   "0x6f61cf90",
   "0x6f61af10"
  ],
  [
   "0x6f668ab0",
   "0x6f665390"
  ],
  [
   "0x6f668af0",
   "0x6f6655a0"
  ],
  [
   "0x6f6a0d60",
   "0x6f6a0c80"
  ],
  [
   "0x6f6b49b0",
   "0x6f6b40a0"
  ],
  [
   "0x6f89c010",
   "0x6f89b1e0"
  ]
 ],
 "e0211_slots": {
  "0x6f1db230": [
   23,
   7,
   "ret_cc9"
  ],
  "0x6f1df380": [
   39,
   17,
   "ret_cc9"
  ],
  "0x6f1e1000": [
   16,
   5,
   "ret_true_pad"
  ]
 },
 "rep_getters": [
  "0x6f1e4360",
  "0x6f0219e0",
  "0x6f2152c0",
  "0x6f2483e0"
 ],
 "rep_seq": {
  "0x6f1e4360": [
   [
    1864254304,
    "mov",
    "eax, 0x6fbe4438"
   ],
   [
    1864254309,
    "ret",
    ""
   ]
  ],
  "0x6f0219e0": [
   [
    1862408672,
    "mov",
    "eax, 0x6fbb805c"
   ],
   [
    1862408677,
    "ret",
    ""
   ]
  ],
  "0x6f2152c0": [
   [
    1864454848,
    "mov",
    "eax, 0x6fbe44c8"
   ],
   [
    1864454853,
    "ret",
    ""
   ]
  ],
  "0x6f2483e0": [
   [
    1864664032,
    "mov",
    "eax, 0x6fbe488c"
   ],
   [
    1864664037,
    "ret",
    ""
   ]
  ]
 }
}

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def hx(v):
    return "0x%x" % v


def emit(s):
    OUT.append(s)


def sec_of(va):
    return P99.sec_of(va)


def window(st, back=0, fwd=8, stop_call=True):
    out = []
    va = st + (5 if not back else 0)
    n = 0
    while n < fwd:
        b = rb(va, 16)
        if not b or b[0] == 0xCC:
            break
        try:
            ins = next(P99.md.disasm(b, va))
        except StopIteration:
            break
        out.append((ins.address, ins.mnemonic, ins.op_str))
        if stop_call and ins.mnemonic == "call":
            break
        va += ins.size
        n += 1
    return out


def win_before(st, n=3):
    va0 = st - 20
    b = rb(va0, 20)
    if not b:
        return []
    last = []
    try:
        for ins in P99.md.disasm(b, va0):
            if ins.address + ins.size <= st:
                last.append((ins.address, ins.mnemonic, ins.op_str))
    except StopIteration:
        pass
    return [(m, o) for _, m, o in last[-n:]]


def run():
    data = R96.data
    base = R96.base
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＝动前实跑一致＋ImageBase 0x6f000000＋"
         "轮 99 探针框架 import 复用零手抄（probe_audio_pooldeep_ev←regchain2_ev）")

    # ---- S1 复合桩 census live 复算（轮 99 S4 判据同源）----
    getter_sites = {}
    for hh, sites in STATIONS.items():
        host = int(hh, 16)
        seq2 = walk_lin(host)
        ai = {a: kk for kk, (a, h, m, o) in enumerate(seq2)}
        for s2 in sites:
            k = ai.get(s2)
            if k is None or k < 5:
                continue
            if (seq2[k - 1][2] == "lea" and seq2[k - 1][3] == "ecx, [eax + 4]"
                    and seq2[k - 2][2] == "call"):
                pg = seq2[k - 2][3]
                if pg.startswith("0x"):
                    getter_sites.setdefault(int(pg, 16), (host, seq2[k - 2][0]))
    fam = sorted(getter_sites)
    chk(len(fam) == len(PIN["census"]) == 1074, "S1 family size 1074")
    chk(fam == sorted(int(g, 16) for g in PIN["census"]), "S1 family members == PIN")
    chk(hx(fam[0]) == PIN["family_min"] and hx(fam[-1]) == PIN["family_max"],
        "S1 family bounds")
    emit("[S1] pool_get 目标族 live 复算＝**%d 件 getter·各恰 1 复合桩**（轮 99「各 1 桩」"
         "机读 join）＋族界 [%s, %s]＝桩宿主唯一 %d/1074" %
         (len(fam), PIN["family_min"], PIN["family_max"],
          len(set(v[0] for v in getter_sites.values()))))

    # ---- S2 getter 体级 1074 件逐件核 ----
    bad_shape, sha_mism, handle_mism, tag_mism, host_mism = [], [], [], [], []
    handles = {}
    for g in fam:
        bf = body_facts(g)
        seq = bf["seq"]
        pin = PIN["census"][hx(g)]
        if not (bf["size"] == 6 and bf["count"] == 2 and bf["kind"] == "ret_cc10"
                and seq[0][2] == "mov" and seq[0][3].startswith("eax, 0x")
                and seq[1][2] == "ret"):
            bad_shape.append(g)
        h = int(seq[0][3].split("0x")[1], 16)
        handles[g] = h
        if bf["sha256"] != pin["sha256"]:
            sha_mism.append(g)
        if hx(h) != pin["handle"]:
            handle_mism.append(g)
        if getter_sites[g][0] != int(pin["host"], 16):
            host_mism.append(g)
        # tag 核：getter 复合桩的 TAG 串
        host, st = getter_sites[g]
        seq2 = walk_lin(host)
        ai = {a: kk for kk, (a, h2, m, o) in enumerate(seq2)}
        k = ai.get(st)
        ps = win3(seq2, k)
        tag = pval(ps[2]) if len(ps) >= 3 else None
        nm = cstr(tag) if isinstance(tag, int) and tag else None
        if nm != pin["tag"]:
            tag_mism.append((g, nm, pin["tag"]))
    chk(len(bad_shape) == 0, "S2 shape uniform 1074")
    chk(len(sha_mism) == 0, "S2 sha live == PIN")
    chk(len(handle_mism) == 0, "S2 handle live == PIN")
    chk(len(tag_mism) == 0, "S2 tag(RTTI 名) live == PIN")
    chk(len(host_mism) == 0, "S2 stub host live == PIN")
    chk(len(set(handles.values())) == 1074, "S2 handles unique")
    hb = {}
    for h in handles.values():
        k = hx((h >> 16) << 16)
        hb[k] = hb.get(k, 0) + 1
    chk(hb == PIN["handle_bands"], "S2 handle bands == PIN")
    secs = set(sec_of(h) for h in handles.values())
    chk(secs == {".data"}, "S2 handle sec == .data all")
    chk(hx(min(handles.values())) == PIN["handle_min"]
        and hx(max(handles.values())) == PIN["handle_max"], "S2 handle min/max")
    emit("[S2] getter 体级 1074 件逐件核＝**单形 6B/2 条 ret_cc10＝"
         "`mov eax, <池柄全局>; ret`（B8 imm32+C3）零异形**＋sha 1074 全异（imm32 差）＋"
         "池柄全局 1074 全唯一·全落 .data·带谱 %s·界 [%s, %s]＝"
         "**「逐池变体」＝imm32 实参差（各池池柄唯一）**" %
         (PIN["handle_bands"], PIN["handle_min"], PIN["handle_max"]))

    # ---- S3 getter 体带谱 ----
    gb = {}
    for g in fam:
        k = hx((g >> 16) << 16)
        gb[k] = gb.get(k, 0) + 1
    chk(gb == PIN["getter_bands"], "S3 getter bands == PIN")
    emit("[S3] getter 体带谱＝%d 带（0x6f4b %d·0x6f5c %d·0x6f57 %d·0x6f53 %d·0x6f61 %d·"
         "0x6f3f %d·0x6f4f %d 等·散布类域旁＝非单一桩 farm）" %
         (len(gb), gb.get("0x6f4b0000", 0), gb.get("0x6f5c0000", 0), gb.get("0x6f570000", 0),
          gb.get("0x6f530000", 0), gb.get("0x6f610000", 0), gb.get("0x6f3f0000", 0),
          gb.get("0x6f4f0000", 0)))

    # ---- S4 每池恰三站形谱 ----
    shape_hist = {}
    triple_hist = {}
    d150_ok = 0
    d150_bad = []
    d1f0_pre_bad = []
    ctor_map_live = {}
    caller_all = {}
    for g in fam:
        cs = sorted(IDX8.get(g, []))
        caller_all[g] = cs
        kinds = []
        csite = getter_sites[g][1]
        for st in cs:
            w = window(st)
            m0 = w[0][1] if w else None
            o0 = w[0][2] if w else None
            if m0 == "lea" and o0 == "ecx, [eax + 4]" and len(w) >= 2 and w[1][1] == "call":
                tgt = w[1][2]
                if tgt == "0x6f04d0f0":
                    kind = "d0f0"
                elif tgt == "0x6f04d1f0":
                    kind = "d1f0"
                    wb = win_before(st, 3)
                    if not (len(wb) == 3 and wb[0][0] == "push" and wb[0][1] == "0"
                            and wb[1][0] == "push" and wb[1][1] == "0"
                            and wb[2][0] == "push" and wb[2][1] == "esi"):
                        d1f0_pre_bad.append(g)
                else:
                    kind = "ctor:" + tgt
                    ctor_map_live[g] = tgt
            else:
                kind = "other"
                # 0x6f04d150 形窗核：push -2; push <名串>; push 0; lea; call 0x6f04d150
                w2 = window(st, fwd=6)
                ok = (len(w2) == 5 and w2[0][1] == "push" and w2[0][2] == "-2"
                      and w2[1][1] == "push" and w2[1][2].startswith("0x6f")
                      and w2[2][1] == "push" and w2[2][2] == "0"
                      and w2[3][1] == "lea" and w2[3][2] == "ecx, [eax + 4]"
                      and w2[4][1] == "call" and w2[4][2] == "0x6f04d150")
                if ok:
                    nm = cstr(int(w2[1][2], 16))
                    pin_tag = PIN["census"][hx(g)]["tag"]
                    if nm == pin_tag:
                        d150_ok += 1
                    else:
                        d150_bad.append((g, nm, pin_tag))
                else:
                    d150_bad.append((g, "window", w2))
            kinds.append(kind.split(":")[0])
            shape_hist[kind.split(":")[0]] = shape_hist.get(kind.split(":")[0], 0) + 1
        key = "|".join(sorted(kinds))
        triple_hist[key] = triple_hist.get(key, 0) + 1
    chk(all(len(cs) == 3 for cs in caller_all.values()), "S4 every getter 3 E8 callers")
    chk(all(not IDX9.get(g) for g in fam), "S4 E9 zero")
    chk(shape_hist == PIN["shape_hist"], "S4 shape hist == PIN")
    chk({k: v for k, v in triple_hist.items()} == PIN["triple_hist"],
        "S4 triple hist == PIN")
    emit("[S4] 每池恰三站形谱＝**E8 caller 数直方图 {3: 1074}·E9 恰 0**＝站形 {d0f0 排水 "
         "%d·d1f0 排水 %d·ctor 形 %d·0x6f04d150 形 %d}＝每池组合 {d0f0|d1f0|other: %d 池·"
         "ctor|d0f0|d1f0: %d 池}＝三站全 resolving" %
         (shape_hist.get("d0f0", 0), shape_hist.get("d1f0", 0), shape_hist.get("ctor", 0),
          shape_hist.get("other", 0), PIN["triple_hist"].get("d0f0|d1f0|other", 0),
          PIN["triple_hist"].get("ctor|d0f0|d1f0", 0)))

    # ---- S5 d1f0 站前窗（e0223ev93 双零槽 join）----
    chk(len(d1f0_pre_bad) == 0, "S5 d1f0 pre-window uniform 1074")
    emit("[S5] d1f0 站前窗 1074/1074 全同形＝`push 0; push 0; push esi`（站后 "
         "`lea ecx,[eax+4]; call 0x6f04d1f0; pop esi`）＝**e0223ev93「d1f0 (0,0) 双零槽"
         "同型」全族机读 join**（esi 手存/尾 pop 恢复）")

    # ---- S6 0x6f04d150 形名串全核 ----
    chk(d150_ok == PIN["d150_total"] and len(d150_bad) == 0, "S6 d150 name all-match")
    emit("[S6] 0x6f04d150 形 890 站全核＝`call getter; push -2; push <本池 RTTI 名串>; "
         "push 0; lea ecx,[eax+4]; call 0x6f04d150`＝**名串 cstr==本池 tag 名 890/890 "
         "mismatch 0**＝0x6f04d150＝RTTI 名串池分配原语（e0211-boolexpr-static S2 "
         "「构造体 0x6f1e1070 以 RTTI 名串调 FUN_6f04d150」join·站面本窗新证）")

    # ---- S7 ctor 形 184 核 ----
    chk(sorted((g, c) for g, c in ctor_map_live.items())
        == sorted((int(g, 16), c) for g, c in PIN["ctor_pools"]), "S7 ctor map == PIN")
    chk(len(set(ctor_map_live.values())) == 184, "S7 ctors distinct 184")
    emit("[S7] ctor 形 184 池＝`call getter; lea ecx,[eax+4]; call <类 ctor>; ret`＝"
         "ctor 184 全互异（每类私 ctor）＝alloc+ctor 链面（CBooleanAnd→0x6f1e1070＝"
         "e0211 S2 同体 join）")

    # ---- S8 e0211 三槽 extent join ----
    cs = sorted(IDX8.get(0x6F1E4360, []))
    ok_e = True
    det = []
    for st in cs:
        hit = None
        for sl, (sz, cnt, kind) in PIN["e0211_slots"].items():
            bf = body_facts(int(sl, 16))
            if bf["start"] <= st < bf["iend"] and bf["size"] == sz and bf["count"] == cnt \
                    and bf["kind"] == kind:
                hit = sl
                break
        det.append((hx(st), hit))
        ok_e = ok_e and hit is not None
    chk(len(cs) == 3 and ok_e, "S8 e0211 three slots extent join")
    chk(cstr(0x6FB83060) == ".?AVCBooleanAnd@@", "S8 e0211 name str")
    w0 = window(0x6F1E1002, fwd=3, stop_call=False)
    chk(len(w0) == 3 and w0[0][1] == "lea" and w0[1][1] == "call"
        and w0[1][2] == "0x6f1e1070" and w0[2][1] == "ret", "S8 slot0 ctor shape")
    chk(PIN["census"]["0x6f1e4360"]["handle"] == "0x6fbe4438", "S8 handle pin")
    emit("[S8] e0211 三槽 join 机械全闭＝0x6f1e4360（CBooleanAnd 池 getter·柄 0x6fbe4438）"
         "三站 %s 全落 e0211-boolexpr-static S2「CBooleanAnd.gen vt 槽 "
         "{6f1e1000,6f1df380,6f1db230}」三体 extent〔体形 %s〕＝cstr(0x6fb83060)="
         ".?AVCBooleanAnd@@＋slot0 站 0x6f1e1002 after＝lea; call 0x6f1e1070; ret＝"
         "e0211 quote 构造体同址" % (det, PIN["e0211_slots"]))

    # ---- S9 代表体 SEQ 对拍 ----
    seq_ok = True
    for gs in PIN["rep_getters"]:
        bf = body_facts(int(gs, 16))
        seq = [(a, m, o) for a, h, m, o in bf["seq"]]
        rows = PIN.get("rep_seq", {}).get(gs, [])
        if [list(r) for r in rows] != [[a, m, o] for a, m, o in seq]:
            seq_ok = False
    chk(seq_ok, "S9 rep SEQ live == PIN")
    emit("[S9] 代表体 SEQ 对拍 4 件 %s＝live 逐条 == PIN（B8/C3 形示例在档）" %
         PIN["rep_getters"])

    emit("[归判] **pool_get 族＝每池一件 6B `mov eax,<池柄全局>; ret` 取池体**（1074 件"
         "单形·池柄全局 1074 全唯一全 .data {0x6fbe 带 1066/0x6fbf 带 7/0x6fbb805c 1}）＝"
         "复合桩「按 RTTI 名取池并冲池」机读补全＝getter 供池对象（eax）→`lea ecx,[eax+4]`"
         "＝池 drain 上下文（d0f0 {+8,+0xC,+0x10} 三域·轮 99 S1 join）→排水三面 {复合桩 "
         "d0f0（TAG=本池 RTTI 名·轮 96/99 面）·d1f0 双零槽（e0223ev93 join）·第三站 "
         "{0x6f04d150 名串分配 890 池/类 ctor 184 池}}＝**每池恰三站·3222 站全 resolving**"
         "＝e0211 join 三槽 extent 机械全闭；业务名不发明（pool_get 称谓沿轮 99）")
    emit("[沿留] ①d1f0 own-body（0x6f04d1f0·e0223ev93 既档承原样）与 0x6f04d150 own-body"
         "（e0211 S2 承原样）深层＝池域窗按需 ②池柄全局 1074 的写方（池对象注册链·"
         "注记十八② 池 ctor 桩 0x6f004a40/60 系邻域·按需）③复合桩宿主 1074 体级（构造/生成"
         "体域·按需）④轮 99 沿留①②④⑤承原样")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
