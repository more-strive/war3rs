# 任务记录：TERRAIN-AUDIO-EV terrain 结构域取证窗（audio 台账轮 42）

日期：2026-12-15（白班）；模型 GLM-5.3-Flash；纯取证零码·零 REA job（桥冷＝零桥 capstone 通道）

## 目标

消费 audio 台账轮 42①（R36 ③/R39 ①/R40 ①/R41 ① 原样接转＝terrain 结构域语义逐域＋0x6f7231a0
取整恒等式全形＝地形/单位域按需件）。任务书原编号「R40①」陈旧——班中对账定谳：R40 已由
AUDIO-SPLAT-W 写码窗（de7e1c02）消费、R41 已由 AUDIO-EV18（b220af93）消费，terrain 结构域件顺延
为 R42①＝本窗取号轮 42（台账末节现读为准）。

## 证据 ID 与资源/REA 依赖

- 消费（在库零重证）：E-0250（L58 取整恒等式公式/界对/记录带/L59 单例惰构造·e0250g-agile-asm.txt
  L1355..1422 FUN_6f7231a0 66 条体全形）、E-0134④ 增补 AUDIO-EV14②③（df50/e430/e560/e520 站级
  上游）、EV16（S1 常量钉＋FUN_6f7274a0 全形＋e0f0 全形）、E-0300（L2910 w3e 装载链/L2942
  FUN_6f727a80 真体/L2697 水层存在/L2934/L2982）、E-0298（L343 RET 0x8）、e0239（HASHKEY_4CC 模板名）、
  e0147（四点累加体·语境）、E-0212（w3e 尺寸等式 join）、e0314（terrain natives caller 谱）。
- 新取证：零桥 capstone 真字节（Game.dll e04d1716…0c3a）。零 REA job、零新 raw、零新 E-ID。
- 目标哈希动前核验：War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a／Storm.dll f8f519cf…e63eb
  （探针 S0 三哈希门全过）。

## 实现范围（纯取证零 crates）

探针 `evidence/parsers/probe_e0134_terrain_struct_audio_ev19.py`（123 断言：e430/e560/e520/df50/
层表释放体/ctor/getter/w3e 装载体/原点反解体七体站级钉＋常量族＋写站普查）→摘要
`evidence/summaries/e0134-terrain-struct-audio-ev19.txt`。工作件（explore1..9＋blob 构造）留
`.local/terrain-audio-ev19/` 不入仓。

## 定谳要点（详见 e0134.md 增补 AUDIO-EV19 节）

1. e430 层门真体 45 条站级全形：+0x30c dword 使能门；记录旗 rec+0xc 位 0x10 **位 1 置位才续**；
   层表 deref 形 **[[terrain+0x310]+idx·0x17c+0x108]**；判据＝层 Z−基面高>阈（seta）。
2. e560 FPT 真值真体 46 条站级全形：arg 序 {col,row}；+0xf0 dword 界 jae；+0xf4 **16B 步长表**
   首 dword fourCC→FUN_6f7274a0→[obj+0x124]。
3. e520 商/余分解真体 24 条：div 除数=[+0xb4]+1＝引擎宽→商 row/余 col；push 商再 push 余。
4. 层表域定谳：**+0x30c=层数（层循环界）／+0x310=层表基指针**／+0x308 同组重置；层记录
   +0x140=元素计数/+0x144=元素指针表/+0x108=Z 偏移；步长 0x17c 二次钉。
5. ctor=FUN_6f70be00（getter FUN_6f771060 实站钉）零值初始化带：+0xc4..+0xd0/+0xdc..+0xe4/
   **+0xf0/+0xf4 惰填充**；w3e 装载体 FUN_6f733490：**+0xb4=w−1/+0xb8=h−1 实写站 0x6f7334d1/da**、
   数组分配 FUN_6f73c260(this=terrain+0xdc, w·h)（数组对象 +0xdc/+0xe0/+0xe4 三域精化）、
   **+0xf0 装载钳制形**（nibble≥上限→清 0）、28B 记录写侧三段。
6. FUN_6f729920 原点四值反解体 41 条：**movdqu [terrain+0xc4] 一次性四值写**＝+0xc4=y_min/
   +0xc8=x_min/+0xcc=y_max/+0xd0=x_max；「184 条」勘正＝41 条（int3 体界）。
7. FUN_6f7231a0 取整恒等式全形＝在库闭合确认（e0250g L1355..1422＋EV16 S1）零重证照录。
8. FPT 门闭态语义（音频消费面）：变体表未填充（ctor 零值态）→e560 恒拒＝FPT 门链恒关＝
   FptGate.record_mgmt_field 零值承载素材。
9. 勘正三件：EV14③「位 0 才续」→位 1 置位才续；EV14③ 层表站脱 deref 括号；e0300 L2910
   「184 条」→41 条。

## 未决项（沿留移交轮 43 起）

- +0xf0/+0xf4 非零值填充写方（候选域五函数 6f76f790/6f727510/6f727550/6f7281d0/6f7299e0 对齐窗
  普查全零命中；全区线性普查 [0x6f720000,0x6f742000) +0x30c/+0x310 写站仅零值 2 处＝非穷尽宣称）
  ＋层表构建方（+0x30c 非零写站）＝地形域按需。
- +0x308 域语义（FUN_6f70ea80 体）＝地形域按需。
- 采样体深内业（三态业务语义/择高极性逐式/FUN_6f322200 半径语义/FUN_6f3221e0 状态语义/
  FUN_6f66ea60 门体）＝单位域按需原样接转；FUN_6f36da30 警报标签站定位＝E-0279⑫ 域按需；
  AGILE_TYPE_DATA 域值供给＝运行期他机纪律沿留；地形域调用方接线归 game_client；FUN_6f769730
  宿主域归属/+0x3c 列映射（E-0293 未决3）/Storm!590 内部四 caller（E-0221 未决9）/引擎执行级
  TR-HARNESS/GetOrAdd MRU 低优/静音带接线归 game_client/E-0151 只登记不领。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 探针 `probe_e0134_terrain_struct_audio_ev19.py`：**123/123**（--write 双跑＋--check 复跑同
  sha256 `60a6e5ebfce17b8f913e5f33459495b4e0bfbd3e67fb13a1cc4c8a3137fc98c1`；首跑零自检红＝一把过）。
- 纯取证零 crates 无 cargo 门；行尾守恒：三共享档 blob 纯 LF（e0134 133→145 行/台账 409→417 行/
  tr-audio 11 行守恒），探针+摘要+任务记录纯 LF 新件。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 共享文件改动

docs/evidence/e0134.md（增补 AUDIO-EV19 节·BLOBFILE 自 HEAD blob b220af93 纯 LF 尾追加·显式
--base）＋.zcode/plans/audio-asset-ledger.md（轮 42 节·BLOBFILE 同口径）＋docs/tracks/tr-audio.md
（待取证/前沿两行锚替换·LF blob 11 行守恒）。EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；
他窗在途件（盘面 M 十件＋未跟踪 list-pump3 三件）零触碰零代修零卷入。
