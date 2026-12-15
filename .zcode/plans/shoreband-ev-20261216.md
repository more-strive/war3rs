# 任务记录：SHOREBAND-EV terrain 岸波精灵串列组与静态缺省单元取证窗（audio 台账轮 45）

- 日期：2026-12-16（白班）。窗型：ZCode 派工体系取证窗（GLM-5.3-Flash·轮询调度派出）。模型/身份核对按公共纪律段执行。
- 开工基点：HEAD=2ba66a1b（fetch 同点＝任务书调度基点一致）。台账末节现读＝轮 44（TERRAIN-WATER-EV·0a676ff0），本窗取号轮 45 零撞号。任务面消费记录核查：git log 近 36h 按 SHOREBAND/岸波/6f6e4e20/6f6e4d10/6fbb81d4 检索仅命中登记窗 0a676ff0 自身＝未被消费。
- 盘面归属：开工 git status --porcelain 现读 14 件 M（audio-asset/battle-parity/menu-parity/worldrender-parity 四台账、e0109/e0134/e0169/e0223/e0317/e0321/e0333、tr-audio/tr-battle/tr-storm）＝他窗在途或陈旧检出态，零触碰；本窗四共享档（e0134.md/e0245.md/audio-asset-ledger.md/tr-audio.md）增量全部 BLOBFILE 自 HEAD blob 重造（不读盘面当基线）。工作树台账停在轮 41＝BLOBFILE 不回写盲区（记忆在档）＝实读以 HEAD blob 为准。

## 目标

消费 audio 台账轮 44 沿留移交①②三件（E-0134 域·纯取证零码）：
1. 岸波精灵串列组：FUN_6f6e4e20／FUN_6f6e4d10 两体内业，行尾段三组串的列号公式。
2. [0x6fbb81d4] 静态缺省单元值语义（E-0245 勘正候选⑥ 消费裁定）。
3. WaterLevelInfo +0x168/+0x16c/+0x170 运行期状态位语义（消费侧帧动画体 FUN_6f715270）。

## 证据 ID 与资源/REA 依赖

- 引用在库（零重证）：E-0134 增补 AUDIO-EV21（49 列名表/记录域全表/FUN_6f719230 伪码/EH 目录/cookie）；E-0300 增补十二 C＝W14（FUN_6f715270 全式读法）；raw ev49-b（FUN_6f719230 三组环伪码）；E-0245（rect getter 解析失败臂·DAT_6fbb81d4=0.0f 读法）；worldrender 台账 R110（[0x6fbb8268]=300.0f·CRT thunk 0x6f001bf0）。
- 本窗新增：E-0134 增补 AUDIO-EV22（e0134.md 尾追加节）；e0245.md 末尾勘正裁定注记（候选⑥ 推翻·只加注记不改原文）。零 REA job、零新 raw、零新 E-ID（增补节挂既有 E-0134）。
- 基准哈希：War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a（探针 sha256 实跑双符）。
- 零桥通道：全程 capstone（evidence/parsers/ 既有 Image 机械＋本窗探针）；REA 桥未投 job 未触碰会话。

## 实现范围（定谳摘要）

1. **岸波串列组**：FUN_6f6e4e20（24 条）＝组计数取值体，计数列公式 col_Var(i)=23+2·i（Var 列·vt 槽 6 整数取值体 FUN_6f6cf0f0·vtable 0x6fa5304c+0x18 实核）；FUN_6f6e4d10（84 条）＝组串取值体，col 21 shoreDir 前缀＋File 列公式 col_File(i)=22+2·i（组序 shoreS/shoreOC/shoreIC）＋Storm!Ordinal_578 组装（fmt '%s\%s\%s'·ext '.mdl'·j==-1 随机臂 FUN_6f704ee0＝MSVCR120!rand 均匀 [lo,hi)）；装载环 FUN_6f719230 站级补钉（行 +0x184 计数/+0x190 串基·步长 4/0x208/0x104）；跨域 join＝FUN_6f6f1c80（e0281 域预载走查器）同调两体＝e0281 R2 同体事实面闭合。EV21「推定列组」转实证。
2. **[0x6fbb81d4]**＝.data 零填充尾区全局 float 槽（.data VSIZE=0xa163c > RAWSIZE=0x5f000·VA 节内偏移 0x5f1d4≥raw＝文件无字节＝加载 0）；0x3fa3faf7 恰 1 站＝越界读落 _RDATA（VA 0x6fbfb1d4）假值＝**EV21 勘正候选⑥ 推翻，e0245 原文 0.0f 维持**（裁定注记已追加）；动态初始化通道＝CRT thunk 带（E9→写原语 FUN_6f053b90 恰 205 站·零臂原值存/非零臂软件 int→float 位转换）·本槽 thunk [0x6f001a30,0x6f001a3c)＝xor edx,edx 显式写 0＝运行期初值 0.0f（同通道佐证 R110 300.0f 通道自洽）；全引擎普查（E8 起点 30996·覆盖 2135091 条）读站恰 2551（mov 1706/push 取址 517/comiss+ucomiss 246/movss 73）·绝对写站 0；terrain 域缺省单元语义＝0.0f 维持。
3. **三方向旗**：WaterLevelInfo +0x168/+0x16c/+0x170＝U/V/Z 方向旗（int ±1·dword 写非位域·init=1）；消费体 FUN_6f715270（132 条）站级全钉（Z 振荡臂无 rev 门每帧翻向／U 臂 revX 门／V 臂 revY 门·环绕模式 ±1.0 不写旗·[0x6f950d8c]=1.0f·帧索引链 W14 公式逐式实证·尾调 FUN_6f715110）；init 写站 FUN_6f743420（+0x168=+0x16c=+0x170=1·+0x15c/+0x160=0）。

## 未决项（沿留移交·轮 46 起）

①Storm!Ordinal_578 内业 0x1503a3f0 令牌拆分语义（Storm 域按需）；②[0x6fbb81d4] 业务名与指针通道运行期再写（取址 callee 谱 517 站·soft-sub ×56/创建域 ×34 等在摘要·跨域按需·运行期归他机纪律）；③Water.slk 语料互证（Var/File 列实际值域·MPQ 直读基建·按需）；④CTextureListUndoable 重放槽虚分派面＋FUN_6f72a230/6f7240e0 业务名（World Editor 域·R44③ 原样接转）；⑤采样体深内业/警报标签站/AGILE_TYPE_DATA 域值供给/FUN_6f769730 宿主域/+0x3c 列映射（E-0293 未决3）/Storm!590 内部四 caller（E-0221 未决9）/引擎执行级 TR-HARNESS/GetOrAdd MRU 低优/静音带接线归 game_client/E-0151 只登记不领＝原样接转。
消费接口＝行 +0x184/+0x190 串列组布局与列号公式＋三方向旗语义（terrain_water_table.rs／lut_anim.rs 注记级对齐·归写码窗按需）。

## 验证结果（只认实际输出）

- 探针 `evidence/parsers/probe_e0134_shoreband_audio_ev22.py`：--write 双跑＋--check 复跑三遍全绿 **145/145**（checks: 145 total, 0 red；EXIT=0）；摘要 evidence/summaries/e0134-shoreband-audio-ev22.txt 429 行，三跑同 sha256 `816cbd4f569007f075f09d8019e570dda7325d5590288e9f769b37113d1647f8`（LF=429/CR=0）。
- 自检红：开发期检查红 3 笔（e4e20 体界初钉含填充与邻函数 0x6f6e4e78→真界 0x6f6e4e5e；f704ee0 尾钉 pad 形→显式 hex ff2514e4946f〔邻站＝rand IAT thunk〕；FRZ fmt 常量 %s 个数笔误）＋脚本转义 3 笔（heredoc 反斜杠坑〔记忆在档〕致 NUL/UTF-8 双字节混入，改 Write/Edit 工具补钉）——全自身钉值/脚本缺陷，对原始字节逐笔修正后三跑零红。
- 行尾守恒：四共享档 blob 纯 LF（构建脚本断言 CR=0）；tr-audio 11 行守恒（构建脚本断言行数不变）；探针/摘要/任务记录纯 LF 新件。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 落库清单：docs/evidence/e0134.md（增补 AUDIO-EV22）＋docs/evidence/e0245.md（勘正裁定注记）＋.zcode/plans/audio-asset-ledger.md（轮 45 节）＋docs/tracks/tr-audio.md（待取证/前沿两行锚替换）＋探针/摘要两件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；crates/ 零触碰；他窗在途件零触碰零代修零卷入。
