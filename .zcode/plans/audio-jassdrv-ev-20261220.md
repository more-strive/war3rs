# AUDIO-JASSDRV-EV 任务记录（＝AUDIO-JASSCLR-EV 续棒二·audio 台账轮 97·2026-12-20·纯取证零码）

## 目标
轮 96（AUDIO-JASSCLR-EV·14d2f6646）沿留移交①兑现：0x6f6fc280 编译器驱动体 own-body SEQ（e0300
既档 extent 引用即闭·空洞成立本窗执行）。余量②③④承原样不派（续棒令口径）。

## 对账
- 开工 fetch HEAD==origin/main==39ee216c7（RENDER-LOCKTAIL-EV R254 已落库＝e0291 注记二十九被其占
  ＝本窗注记改挂三十；E-0291 行增补列被其改格 149＝本窗按现态重算瘦身）。
- 台账末节现读轮 96＝取轮 97＝「轮 97」零占用；件名谱 jassdrv 零占用；sentinel clean。
- 盘面他窗在途件零触碰零卷入。

## 证据 ID 与依赖
- 世系：e0291.md 取证注记二十八（轮 96）沿留①；轮 95 注记二十四。
- 既档引用即闭：e0300（extent 264B/89＋FUN_6f6f5c40 caller 两站＋AI 脚本装载驱动称谓）、e0211
  （AI 侧装载链/编译驱动四 caller/AI 单元={common.j, common.ai, AI 脚本名}/Ordinal_501 拷名
  DAT_6fbedc98）、e0212（common.j/blizzard.j 串引用宿主三站表）、e0330:20（1,291 名占位块仅由
  0x6f6fc280 调起·span [0x6f6f5d00..0x6f6fc1e4]）。
- 零新 REA job；零桥 capstone＋PE 直读；Game.dll sha256 e04d1716…0c3a（探针 S0 动前实跑一致）。

## 实现范围（纯取证零码·crates/ 零触碰）
- recon97.py/recon97b.py 机械读数（.local/audio-regchain-ev-r95/ 与 .local/jassdrv-ev-r97/）。
- builder gen_probe97.py＋probe_template97.py（PIN 注入）→探针 evidence/parsers/probe_audio_jassdrv_ev.py。
- 探针面（31 checks）：S1 own-body 全 SEQ＝264B/89 ret_cc8（e0300 extent join·GS cookie
  [0x6fb6a774]·fastcall＋第三参）；S2 串带与选择开关（common.j 双站/blizzard.j/common.ai cmove 翻转
  ＝AI 单元选择开关·e0211 join）；S3 装载语境站五组（语法检查器调起站 0x6f6fc29b/FUN_6f6f5c40 两站/
  编译驱动站 0x6f6fc34c→0x6f7eacd0/初始化站 0x6f6fc361→0x6f7e3920/Storm!501 拷名站＋清旗站）；
  S4 thunk 定谳（0x6f120634＝Storm!501 slot60 ord501 机读/0x6f1206a6＝Storm!280 slot79 ord280 机读·
  释放双站＋失败垫站）＋GS check 三站＋装载单元栈构造写站 11 站机读（edx=0x6f70a020）；S5 入口四通道
  全零定谳（E8/E9/jcc 滑窗/dw 全零＝静态零进入通道·函数指针候选·运行期可达性承原样）＋语法检查器
  单体带界 join（0x6f6f5d00 线性 walk 5168 行→0x6f6fc1f4＝e0330 span 邻接核）。
- 生成期自检红三笔全检查侧（slot 站断言形/装载单元写站计数预测差〔[ebp - 8] 十进制形漏收＋cookie
  写混入〕）＝机器读数为准改检查侧零钉值改动。
- 转录：e0291 取证注记三十＋台账轮 97 节＋tr-audio 前沿行 1:1 替换＋EVIDENCE.md E-0291 行（本窗世系
  两 token 瘦身 hitcc 四面（轮 94）→hitcc（轮 94）/JASS 清链域（轮 96）→清链域（轮 96）＝承载＝注记
  二十/二十八节头在档机械核零丢失＋尾 token「；编译驱动 SEQ（轮 97）」＝格 149→156≤160·段全≤50·
  index-row·基 39ee216c7d28）。

## 未决项（沿留移交·轮 98/域窗按需）
1. 0x6f70a020 体带界（装载单元 edx 参数·语法检查器带）。
2. 0x6f6fc280 静态零通道的运行期可达性通道（函数指针/表槽·他机承原样）。
3. 0x6f0280e0 948B 体逐支读法（boot 域窗）。
4. 0x6f7dbf10 E9 垫上层 2 站缝接源宿主谱（域窗按需）。

## 验证结果
- 探针 evidence/parsers/probe_audio_jassdrv_ev.py：--write 双跑＋--check 复跑同哈希 sha256
  133df0913d4fa2ee3359194efd4ad4d1918441b9f2766b7e2e72f1a6bd99c052（摘要
  evidence/summaries/audio-jassdrv-ev.txt 3966B 纯 LF·TOTAL 31 PASS 31 FAIL 0·探针 18663B）。
- evidence_index_format（受保护 swap 跑法）：6 passed 0 failed·恢复 IDENTICAL。
- 全量未跑〔多窗口令〕。无 cargo 行为面（纯取证零码）。
