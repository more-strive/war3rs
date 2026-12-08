# battle-hud-ev7-20261207（HUD-EV7 对局线纯取证窗）

- 日期：开工 2026-12-07，暂停复窗 2026-12-08；窗口＝对局 HUD 线 HUD-EV7，消费 docs/evidence/e0333.md「增补（HUD-EV6，R164，提交 4574cfc7）」未决八件。
- 认领台账号：初认 R167（开工时 HEAD=87d87cb1 末节 R166）；暂停复窗后 R167（BLIGHT-W3 d9025477）/R168（Q8B-EV3 e277281a）/R169（TIMER-W3 3668cb06）/R170（HUD-W7 bfe7f429）/R171（FHDRV-EV2 47cd698c）五窗相继先落保号，本窗多轮让号实取 **R172**（blob 构造前重读 HEAD=47cd698c 末节=171 核定；认领未落任何提交＝让号干净）。
- 号位注记：勘误候选号 K15 已由 HUD-W7 消费注记八（R170）占用（两则＝EV6 §A 助手行主序/EV3 Q4 远路种子四分量），本窗两候选顺延 **K16**（e0335 L175「展开式求和环」读法翻案＝0x03 数据数组伪指令）／**K17**（e0333 §Q2⑤「第二遍…z==0 的点」读法翻案＋pass1/pass2 门语义补全）；探针与摘要已同步改号重生成（--write 双跑＋--check 重核）。
- 任务（纯取证；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零新 E-ID、零行为码）：八件全部定谳，详见 e0333.md「增补（HUD-EV7）」节与台账 R172 节。实现范围＝①Draw FUN_6f3a3120 837 条执行台化（uc_emu32 真字节全函数 emu）②FUN_6f0d3370 死码候选四通道③成本槽 lea 形八站宿主定性＝块拷贝域定谳④'AUnP' 创建原语逐站（CRT init/InstanceGenerator<CAbilityUpgradeInProgress>/create 体/boot 注册带）⑤槽14＝slot4 转发 thunk＋运行期两进入形（单帧派发/逐子帧树走查）⑥屏上锚负结论三通道＋fdf 工厂链全形⑦深体真体 1191 条＋数据尾⑧K12–K14 裁决（K12/K13 成立、K14 计数成立＋实质负结论翻案）。
- 证据 ID 依赖（查库命中即引）：E-0333 全档＋e0333a/d/e/f/g 摘要＋probe_e0333g_hud_ev6_static.py＋e0335（FUN_6f3655d0/FUN_6f366950 交叉）＋e0239＋e0211 增补S＋e0278（BLIGHT-EV3 ③④⑧）＋e0094 事实⑥＋e0244＋e0313 增补（FHDRV-EV2，R171）＋E-0303/E-0300/E-0271/E-0314/E-0250。
- 工具通道：零桥 capstone（复用 probe_e0333_hudres_static.Bin 框架）；emu＝uc_emu32（unicorn 2.1.4，.local/pylib）。
- 探针与摘要（双跑同哈希＋--check 一致）：
  - evidence/parsers/probe_e0333h_hud_ev7_static.py → evidence/summaries/e0333h-hud-ev7-static.txt（27,874 B，sha256 b92597f23f07ad5abacec3d21d369a050371d7dfd0358d14312c14cdbeaf96c7），202/202 PASS。
  - evidence/parsers/probe_e0333h_hud_ev7_emu.py → evidence/summaries/e0333h-hud-ev7-emu.txt（4,141 B，sha256 ebf464413d8369a866bf59aeeca12a313918ed1eec4fd85f19e82dff468f782a），30/30 PASS。
- 自纠实录（首跑红→当轮修，测量驱动）：
  - static 首跑 176/14：thunk 带（FUN_6f09ba20/FUN_6f09b7e0）共享 int3 whole 顺延形（82/38 条带钉＋体形前缀断言）；FUN_6f0991f0 尾跳体 whole 顺延 276；通道D ret4=c2 字节形；FUN_6f1c9460 尾 jmp+int3 顺延；槽14 共享 87 站（89 目测误）；**工厂表 {名@+0,fn@+4,0@+8} 布局相位锚定**（首版从 0x6fb697f0 相位错读致 'ResourceBarFrame'→FUN_6f348090 误配——FUN_6f348090 实为 UpperButtonBarFrame 工厂（alloc 0x170→FUN_6f3852f0）；0x6fb6982c=fn 槽实钉）；FUN_6f348db0 push 序站址；⑥通道③锚宿主带界；⑦表①站址 0x6f365660；K14 CFrame 域双宿主（FUN_6f09bb60＋FUN_6f0b7fd0）浮出＝第二次预期修正。
  - emu 首跑 13/15：替身闭包寄存器读法（mm.r32(REG_ESP)→mm.mu.reg_read）；w32 浮点→wf；通道1 三写槽位（脉冲=第 2 写，首写=地形图底色 [+0xac]）；调用序实测 73 项（fire① 位次+补静态钉未列站）；pass1/pass2 语义三轮七组 fixture 对拍定谳（lahe/test ah,0x44/jnp 位型：pass1 门开=绘 z==0/jnp→绘边 0x6f3a389e、z≠0 置旗跳过 0x6f3a3896→0x6f3a3900 点环回边；pass2=仅绘 z≠0/jnp→跳边 0x6f3a3a13；旗 [ebp-0x108]=0x6f3a37d6 清零/0x6f3a3896 置）＝**K17**。
- 多窗并发实录：暂停期间五窗落库（R167–R171）；工作树共享件陈旧基（e0333.md 占位＋台账幻影删除）零触碰；FHDRV-EV2（R171）与本窗无文件面交集（e0313 vs e0333）；HUD-W7 消费注记八与本项目号（R170）先落＝本窗让号顺延，其沿留清单仍列本窗八件＝本窗节完全可加。
- 文件面（提交清单）：docs/evidence/e0333.md（工作树＝HEAD+本节直列，纯 LF）＋docs/EVIDENCE.md（blob：E-0333 行增补 token 48 字≤50，+74 B，CR 恰 1 守恒）＋docs/TRACKS.md（blob：⓪ R172 段头插，锚「⓪ R171 FHDRV-EV2」唯一预验，+1,498 B，CR 恰 1）＋.zcode/plans/battle-parity-ledger.md（blob：R172 节尾追加，+8,364 B，纯 LF）＋evidence/parsers/probe_e0333h_hud_ev7_{static,emu}.py＋evidence/summaries/e0333h-hud-ev7-{static,emu}.txt＋本任务记录。
- 验证结果：双探针实跑 202/202＋30/30（绿）；两摘要 --write 双跑同 sha256＋--check 逐字节一致；evidence_index_format＝（见下补记）；聚焦口径，全量未跑（多窗口令 2026-12-05）。
- 未决（移交）：缺省装载体 0x6fb66248 21 型锚语义（⑥居中机制面）；深体逐式与 254B 查表业务名；FUN_6f0b8470 触发语境；Draw 尾段 FUN_6f771125 体；FUN_6f0faac0 消费面；'AUnP' 运行期 create 派发；Data.h 0x8fc 类完整身份。
