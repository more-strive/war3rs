# SPLAT-STRIP-EV6 任务记录（世界渲染线纯取证窗，2026-12-11，w44 第 67 轮）

## 目标

SPLAT-STRIP-EV5 §G 余额＋SPLAT-STRIP-W5 缺席登记面清账（六面，按可静态性排序）：
①[dev+0x5c] 累计值业务读方定位（EV5 §G 项1：`add [ecx+0x5c],eax` 计数体的读方——谁消费这个累计值）；
②回调三体虚槽属主类与业务名（EV5 §G 项2：回调三体 vt+0x7c/vt+0xb8/+0xe4 域的属主类 RTTI 定名）；
③resolver 其余宿主域归类（EV5 §G 项3：零串锚宿主逐个定性）；
④GL slot13 体 0x6f0e7440 剩余段（4dd 以远零碎；EV5 §G 项5）转录；
⑤slot5 尾段 0x6f87ada8 以远（EV3 第61轮缺席登记面/EV3 §G7）转录；
⑥宽度域读站五 {a312,ad58,ade0,ae61,aebe}（W4 新录）逐站定性。

纯取证窗：零 crates/ 触碰、零 REA job（全部定谳面字节级可证＝EV3/EV5 先例）、零 War3.exe 启动/attach、
零运行期探针、零视觉判读、零 emu 台。

## 号位

开工实读台账 `.zcode/plans/worldrender-parity-ledger.md` 末节＝第 66 轮（SPLAT-STRIP-W5 `50c6bca9` 已落库），
本窗顺延认领**第 67 轮**；班中零并行落库。

## 基准身份（动前 certutil 实跑一致）

- War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 哨兵 `python -I scripts/window_stage.py sentinel --fix` → clean

## 证据 ID 与查库命中（命中即引，零重复取证）

E-0313 全系（EV2 §E resolver 壳族／EV3 §D sqrt 语境＋§G 余项原文／EV4 §C/§D/EV5 §A–§H）；E-0234（单例
提交原语族/双计数器 0x6fbc543c/5440）；E-0174（FUN_6f0e5b40=帧统计滚动体在档名/0x6f0e5cf0）；E-0106（基表
slot17=FUN_6f0e65a0 帧调度/单例带 90 站/修正表 0x6f9517c0 同区）；E-0139（DAT_6fbc5420=设备单例）；E-0056
（FUN_6f0e2e90=重启路径真身）；E-0018（int→double 修正表）；**E-0240（CUnit vtable=0x6fa4a704/COL
0x6fac2c58 在档互证＝面② RTTI 定名不重证）**；E-0256（CUnit 单位体）；E-0250（行 37 vt+0xa0 取 id＋
0xd0004 门 [unit+0x5c]&0x100／行 45 vt+0xb8 槽 46 位置提供者 GetUnitX/Y 链＋FUN_6f03b720/FUN_6f03d790/
FUN_6f10d790/DAT_6fbc5fb0 运动管理器／行 312 vt+0xe4 速度·vt+0x118 混合·FUN_6f667a80 有效性·FUN_6f6b8b20/
行 715 CMissile 族域口径／行 840 槽+0xb8=FUN_6f668da0=`lea eax,[ecx+0x164]`）；E-0253（槽 46 位置提供者
互证）；WSIM-EV5 对局台账 R232（FUN_6f037350=DAT_6fbe40a8 双表句柄解析器全形——'lga+' 解析链六体在档复用）；
E-0011（FUN_6f0e7d10 主窗创建）；E-0328 族（Storm 型化池释放）。

## 定谳范围（六面全闭；详情见 e0313.md 增补（SPLAT-STRIP-EV6）§A–§F）

1. **面①**：写站双件（0x6f0e5bc6 基体 slot26＋**0x6f0e5bff∈FUN_6f0e5bf0 本窗新站 slot31**，E8 caller 恰 2
   ＝双后端绘制提交体内 0x6f0eed1c/0x6f0f192d）；计数块族（helper FUN_6f0e5b70＝`a2/tbl1[a1]−tbl2[a1]`，表
   {1,2,1,3}/{0,0,1,0}；slot27 存值器 [dev+0x74/0x78]；slot28 增量累加）；滚动体 FUN_6f0e5b40（8×快照
   [+0x54..+0x70]→[+0x34..+0x4c]＋清零＋[+0x58]←[+0x38]；+0x3c=绘制提交量=索引 2）；帧调度体 FUN_6f0e65a0
   头段（帧计数/双时间标记/几何量累加 ×1.3f trunc）；索引 getter FUN_6f0e5b30＋公开 thunk FUN_6f0e3510；
   **E8 三 caller 索引谱 {1,7,7}**（0x6f139001 索引 1 帧计数去重门＋15000 巡检门→FUN_6f0e2df0 重启链；
   0x6f3424b9/0x6f3b0c0d 索引 7 世纪秒÷100.0f＝**FPS 显示格式化链**，格式串 `" FPS: %-4.1f"`@[0x6f994008]，
   节流门 [0x6fbe6e4c] 10s/250ms）；**负结论＝索引 2 全 .text 零业务读方＝[dev+0x5c] 累计值生命周期单帧
   无静态消费者**（EV5 §G 项1 销案）。
2. **面②**：三体全长（body1 565B/body2 378B/body3 343B）；FUN_6f044150 27B（`[agent+0x54]` CUnit 取链站
   0x6f044164）；FUN_6f667a80 87B 单位有效性门（'lga+' 0x2b61676c＋unit slot7 'u3sw+' 0x2b773375＋
   [unit+0x5c]&0x100）；**取点接口类 RTTI＝CUnit**（vftable 0x6fa4a704，E-0240 互证；slot7/40/46/57/70 槽谱
   全对合在档锚）；**中间解析类 RTTI＝CAgentBaseAbs**（vftable 0x6f95288c，'lga+'+'aga+' 双标签，构造站
   0x6f03a1cb）；body1=ctx->vt+0x7c 多态端点派发＋双端点 CUnit 链/body2=FUN_6f66edb0 插值快路优先/body3=
   无校验直走＝**单位挂接端点供给回调族**。
3. **面③**：16 安装壳全形解码（安装协议 FUN_6f76f5a0(ecx=句柄,edx=回调/NULL,栈=父 this)）；壳零 E8 caller
   ＝**壳本身是父类 vt 槽体**；.rdata 反扫八对相邻双槽（body@vt+0x9c/NULL@vt+0xa0）→**八族 RTTI 全定名**：
   CEffectChainLightning／CMissileSpiritLink／CMissileDrain／CMissileForkedLightning／CMissileLightningAttack
   ／CMissileManaBurn／CMissileManaFlare／CRopeBase（EV5「域归类不越证」销案）。
4. **面④**：slot13 体界定谳 [0x6f0e7440,0x6f0e74da) 154B 实体（EV5「[440,4dd) 157B」含 4B int3 填充＝
   **勘正候选归 EV5 归属窗**）；0x6f0e74e0 主窗创建体新锚（call FUN_6f0e7d10 站 0x6f0e750d＋**[dev+0x578]=eax
   HWND 写站 0x6f0e7512**）。
5. **面⑤**：[0x6f87ada8,0x6f87af3f) 245B 全转录＝首行消费段/第二顶点行（ade0）/±支双 12B 顶点写（ae61/
   aebe，×0.5f [0x6f950d88]）＋折叠点游标拷贝＋循环门 jb 0x6f87ac94（站 0x6f87af2f）＋游标 +0x18
   （0x6f87aed2）＋出口装载（[edi+0x54]/[edi+0x60]/push 0x6fbf174c→af44/af8f 叶体）。
6. **面⑥**：a312=**缺省宽度门读**（test→0 走 0x6f87a31c 自算支＝SLK 宽度缺省语义字节级定谳）/ad58=首行
   半宽基（EV3 §D 对合）/ade0=第二行负向/ae61=+支/aebe=−支。

## job/探针读数与哈希

- **零 REA job**（全部定谳面字节级可证＝EV3/EV5 先例；共享 spool 未投递）。
- 探针 `evidence/parsers/probe_e0313s_splatstrip_ev6_static.py` sha256
  `fe01232740f535b70d0c36e184bc055d4357cc7b2dc3f0024dfbc73462efe475`，**229/229**。
- 摘要 `evidence/summaries/e0313s-splatstrip-ev6-static.txt` 11,973 B，**双跑同哈希**
  `4cf92ee766350d8bff2b4d11b485c4704eb25c723e7bac7c929d9f54d99234f7`（--write 两次实跑一致），纯 LF 177 行。
- 探索脚本 `.local/render-splat-strip-ev6/`（explore*.py/拼接件/追加器）不入仓。

## 班中实录（探针首跑 30 红全为自检钉值笔误，逐条机械修正后绿＝自检红先核自己钉值纪律实例）

capstone 渲染 `cmp eax, -1`（非 0xffffffff）／NULL 槽前驱＝配对 body 壳（非共享座 0x6f6b2b50）／jb rel32
读位偏一（0f82 后 rel32 起于 +2）／FPS 格式串带前导空格／FUN_6f044150 体尾 `c3 33c0 c3` 双 ret 段／
FUN_6f0e5b40 滚动体字节索引三处偏移／FUN_6f0e2df0 读长越界；另拼接前四红（part1/2/3 阶段修正：设备带扫描
过滤逻辑/0x0F0E2DB0 十六进制笔误/helper 字节索引/滚动体循环计数）。

## 未决项（沿留移交，e0313.md 增补 §G 九项）

FUN_6f6b2b50 共享前驱体／FUN_6f76f5a0 安装体真身／CAgentBaseAbs+0x54 写方族（第二构造站 0x6f03a383 体）／
FUN_6f66edb0 后半段变换链（0x6f8826f0/0x6f4df530/0x6f669be0）／八族 vtable 其余槽／FUN_6f138ff0 巡检节流器
业务语义名（登记不越证）／设备带登记面（产品不建模）／勘正候选：slot13 体界记法归 EV5 归属窗／驱动宿主运行
期接线（EV5 §F 原样，归驱动窗）。

## 验证

纯取证窗零测试面零 crates 触碰；全量未跑（多窗口令 2026-12-05）。探针 229/229＋摘要双跑同哈希为唯一门。

## 文件域（本窗六件）

docs/evidence/e0313.md（增补 SPLAT-STRIP-EV6 节，纯 LF 1667→1751 追加守恒）＋
evidence/parsers/probe_e0313s_splatstrip_ev6_static.py（新件纯 LF）＋
evidence/summaries/e0313s-splatstrip-ev6-static.txt（新件纯 LF）＋
.zcode/plans/worldrender-parity-ledger.md（第 67 轮节，纯 CRLF 1569→1575 追加守恒）＋
docs/tracks/tr-render.md（前沿行双锚手术，13 行守恒）＋本任务记录。
零 evidence/raw、零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗，EV5/R168/R174 先例）；
他窗在途件（menuflow cornerseq/maplist/editbox M＋fdf/font/render atlas-text 系 M＝外部菜单窗在途、
e0339 系新件＝对局窗在途）零触碰零卷入；零 dist/.local 入仓面。
