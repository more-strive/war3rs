# BLIGHT-EV3 任务记录（对局线纯取证窗，2026-12-07）

## 目标

E-0278 增补（BLIGHT-EV2，R160，4d08cb45）沿留八件取证定谳，交付落码契约给纯消费写码窗：
①FUN_6f231ea0 行窗表生成式逐项；②0x6f41 两建造消费站深体（FUN_6f41cac0/0x6f41da8e）；
③效果注册表派发站（FXENV E-0313 域归属定谳）；④FUN_6f473a10 死码候选裁决；⑤esi≥3 支
±384 世界重建逐项；⑥格网 bit15 业务名；⑦FUN_6f472930 [+0x40] 清理路径 0x6fb59398 阈
语义；⑧InstanceGenerator create 槽运行期派发。

## 证据 ID 与资源/REA 依赖

- 主档：docs/evidence/e0278.md 增补（BLIGHT-EV2）节（R160）＋消费注记二（R152）＋增补
  （JGAP-EV）＋消费注记三（R159）；摘要 evidence/summaries/blight-ev2-static.txt
  （sha 65051d91…，213,613 B）B/C/D/E/F/G/K/M 节逐行复读。
- 查库命中即引（零重复取证）：e0259 §40/§58/§106/§127/§224/§235/§305、e0323 K-2③④＋B3、
  e0328 GetWorldBounds/增补一 item5、e0298 事实③⑧/§582、e0211 增补S/boot 注册形/§403/§469/
  §481、e0239 §2/§4/§5、e0245 §33、e0178 §47、E-0333（0x6f469 call 带坑）、E-0309、
  E-0327 C8.1/U3。
- REA 桥：**零 job**（桥未启用；八件全部查库命中＋零桥 capstone 直读收口）。
- 二进制：War3.exe sha256 487622df…、Game.dll sha256 e04d1716… 开工核验一致。

## 取证件（本窗新产）

- 零桥探针 evidence/parsers/probe_e0278_blight_ev3_static.py（17/17 PASS；首跑 15/16＝
  C 节注册站序列误锚 FUN_6f473080 体、实为无序言桩 0x6f4730b0，当轮修）。
- 摘要 evidence/summaries/blight-ev3-static.txt（120,917 B，sha256
  1398a65c00cb7b4225192daed197f8562c87beab2c77d2f7512baf5895009e7e）双跑同哈希 --check
  一致。

## 八件定谳摘要

① 行窗表生成式＝库引定谳（e0323 K-2④ Bresenham 八分弧＋e0259 §127 缓存/扩表/中心
Span[r]={-r,+r}；FUN_6f231ea0(ecx=r, edx=&out{3 dword}) 体头钉形复验）。
② FUN_6f41cac0（86 条）＝腐地需求监视体（[this+0x20] bit7 期望 vs FUN_6f030e80 点位
0x20 实测对账，失配→FUN_6f46f440 能力键→[this+0x20] bit0x80 置/清→FUN_6f67ceb0/
6f67d180）；FUN_6f41da10（78 条；0x6f41da8e 宿主）＝能力侧腐地同步体（键查能力→
blighted 支 bit0x80 清＋重入监视）；E8 调用者 4+1 站锁定（0x6f3fb7c7/0x6f40654c/
0x6f419072/0x6f41daa6；0x6f64c9f8）。
③ 注册派发归属＝Agile tag 树（E-0211/E-0239 域）非 FXENV E-0313：注册桩 0x6f4730b0
（push 工厂→0x6f0219a0 父 tag 常量 getter 0x2b773361→0x6f0308c0('Xbli',父,工厂)＝
E-0211 boot 形）；唯一调用者 0x6f4695ee∈E-0333 五字节 call 带（delta=0x7d=25×5）；
EV2「chunk-save tag 写站」读法退役。
④ FUN_6f473a10 死码定谳：E8/E9/.text imm/全文件 imm 四通道全零＋完备性论据（直接转移
仅 E8/E9 rel32、绝对编码全以 imm32 字节形态在镜像）；体 38 条 ret 0xc；连带 FUN_6f473080
（19 条 dispose+池释放形）引用通道同全零＝第二死码候选（登记不消费）。
⑤ esi≥3 支基面勘正＝FUN_6f76d960(edx=0) 四界对（GetWorldBounds 同源/e0298 §326/
e0259 §40/e0323 K-2③ 四库互证），非 ±384 常量（384.0f 仅 esi==2 十字臂）；逐行 rect
公式全转录（y-first {y_min,x_min,y_max,x_max}＝(edi∓1,x0c−1,edi+1,x1c+1)×128+origin 对；
flag≠0 站 0x6f4736ac..0x6f4737a4／==0 镜像 0x6f47382b..0x6f47391f；单格支=对齐中心±128
不加基面；行填 x1 含式双证；四界值=地图运行期数据＝显式输入）。
⑥ bit15 位域三通道（置位 OR 玩家位／清除 AND 0x8000 恒保留／读方 FUN_6f233dc0 上传
mask=u16([+0x3c])|0x8000）＋FUN_6f233960 对账体（157 条）＋FUN_6f2322b0 同表双生产者
勘正候选（噪点 |=0x7fff 确写 +0x34）；业务名候选＝「腐地纹理渲染上传参与位」；
[+0x3c] 掩码业务名未证＝登记不猜。
⑦ 0x6fb59398=(float)0.001（.data raw 镜像 u32=0x3a83126f）；FUN_6f472930 体 74 条
（EV2 记 65 条＝计数口径差，体末址 0x6f472a0d 本窗补录）；清理支＝收敛判定
|r'−[+0x40]|<0.001f ∨ r'>[+0x40]→FUN_6f0434f0 撤布防＋FUN_6f3f7f90/FUN_6f02f230
(tag 0x6f472ab0) 通知＝扩张动画半径到达/越过目标即收尾；FUN_6f472160 形参位钉形
(ecx=&点, edx=&r', add, mask, 0)；CEffectBlight 三 f32=[+0x40] 目标/[+0x50] 步增/
[+0x48] 周期。
⑧ FUN_6f472c80 全文件唯一 imm=vt 0x6f9adc98 slot0（file 0x9ad098）＝纯虚调面；
FUN_6f1012b0 全体 30 条新档（[0x6fbc5fb0]+0x10 借出函数 BSS 静态不可达＝零 E8 成因）；
生成器 vt slot11='Xbli' getter；BOOLEXPR-W6 R162 沿留「生成器槽0 间接调用站全集」接喂。

## 未决项（沿留）

[+0x3c] u16 掩码业务名（本机玩家掩码候选未证）；[unit+0x5c]&0x10 业务名；能力键构造体
FUN_6f3f8360/FUN_6f3f7fb0 深体；0x2b773361（BE='+w3a'）业务名；借出函数 [mgr+0x10] 体
（0x6fbc5fb0 BSS 运行期不可达）；四界值（地图运行期数据）；FUN_6f473080 死码候选消费面
（登记不消费）；死码判定的运行期改写面固有界。

## 实现范围

纯取证窗：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零 REA job、零行为码。
新产=probe/summary blight-ev3-*；账目=e0278.md 增补（BLIGHT-EV3）节＋EVIDENCE E-0278 行
token＋TRACKS TR-BATTLE ⓪ R166 段＋台账 R166 节（四件全 BLOBFILE 自 HEAD 字节构造，
锚唯一预验；工作树共享文档有他窗在途＝零触碰）＋本任务记录（工作树直列）。

## 验证结果

- 探针自检：17/17 PASS，EXIT=0（python -I 直跑）；摘要双跑同哈希 --check SAME
  （120,917 B）。
- evidence_index_format：隔离树（git archive HEAD＝0ebde286＋本窗四 blob＋evidence 新件
  叠加、独立 target、testdata Junction）实跑读数见收尾节（套件读数在提交前终跑）。
- 全量未跑（多窗口令 2026-12-05）。

## 号位史

开工（HEAD=31b9fc78 末节 R161）初认 R162；班中 R162（BOOLEXPR-W6 ca621b67）/R163
（SAVELD-W2 0ebde286）两窗相继先落保号；HUD-EV6 在途让号中；本窗 blob 构造前重读 HEAD
末节终核取号（认领未落任何提交＝让号干净）。
