# 任务记录：TIMER-EV3 定时器域沿留清账（对局线纯取证窗，2026-12-08）

- **台账号位**：R177（开工 HEAD=c5520b9f 末节 R172 初认 R173；班中 BLIGHT-EV4=R173／FHDRV-EV3=R174／
  HUD-W8=R175／BLIGHT-W4=R176 相继先落保号，本窗多轮让号实取 R177——blob 构造前重读 HEAD=1baae3dd
  末节=176 核定；认领未落任何提交＝让号干净）。
- **目标**：①TIMER-EV2（R165/dc76b0ef）沿留九件定谳＝[堆+0x48] 值源维护链（间接寻址域）／[族+0x60]
  bit6 置站／FUN_6f034f90 data[0] 值域与 sift 链 1ulp（0x6f031fc0 余段）／slot3 fire 体 0x6f043b70 逐句
  复核／0x6f043cac 体级／宿主A/B 上游／0x6fbb82d4 运行期写方／FloatMini slot4/5 句柄域宿主链／0x6f036d80
  四微壳 setter 归属；LoadGame 恢复真链维持他机登记不取。②TIMER-W3（R169/3668cb06）新登记沿留逐条复核
  ＝FUN_6f034f90 data[0]（并①）＋eps 钳 0x6fb59394 值域。交付落码契约 F1–F6 交纯消费写码窗。
- **证据 ID**：E-0231（本档增补 TIMER-EV3）。查库命中即引零重复取证：E-0327 §①（CRT BSS 表＋
  0x6fb593bc=0.1f）＋§⑤ D1（CTimerWar3 布局）、E-0310 §⑤（0x6fb59394=1e-4f）、E-0309 增补五
  （0x38d1b717）、e0250g 常量窗、E-0330 G2（0x6f0430d0/0x6f043b70/eps 钳）、TIMER-ELAPSED-EV、
  E-0253 增补二（软浮点 ABI）、E-0269（RNG 单例）、E-0239（0x6fbb82d8/dc tag 对）、E-0250 事实B
  （0x6fbc5fb0 双域）、probe_e0324（load_pe/va2off 配方复用）。
- **资源/REA 依赖**：零 REA job（零桥 capstone＋uc_emu32 全程；桥未触）。目标二进制班前复核吻合
  （War3.exe 487622df…／Game.dll e04d1716…）。零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰。
- **实现范围**：纯取证窗零行为代码。新增件＝evidence/parsers/probe_e0231_timerev3_static.py（40 断言）、
  evidence/parsers/probe_e0231_timerev3_emu.py（19 断言）、evidence/summaries/e0231-timerev3-static.txt
  （38,289 B，sha256 a99729d886a442aa327e3f66a7dd9f749e19d7db76582e130f61c6e4676f5388）、
  evidence/summaries/e0231-timerev3-emu.txt（6,167 B，sha256 164536d5c96c3f01ed4ba742e90f976d96087d68c69618
  8d6ade565ce0c147c2）；docs/evidence/e0231.md 认领＋增补（TIMER-EV3）两节（工作树直列追加 +14,941 B，
  纯 LF 保持）；共享三文档 BLOBFILE 自 HEAD=1baae3dd 字节构造（EVIDENCE E-0231 行增补 token＋TRACKS
  TR-BATTLE 概要行 ⓪ R177 段行头插＋台账 R177 节尾追加）。
- **九件定谳摘要**（全文见 e0231.md 增补（TIMER-EV3）节）：
  1. [堆+0x48] 值源链双层闭合：初装＝堆 ctor FUN_6f02c790 0x6f02c836 `[堆+0x48]←*第1参`←FUN_6f031ce0
     双站 push 0x6fbb8268→CRT thunk FUN_6f001bf0（edx=0x12c）＝300.0f（emu EM7）；维护＝四微壳
     0x6f036da0/db0/dc0/dd0 `[容器+0x44]←arg`（=堆+0x48 间接形坐实）＋旁族 0x6f036de0/df0/e00/e10
     `[容器+0x40]←*arg`；引用四通道＋导出表全零＝静态不可达负结论带界＝EV2「0x6f036d80 四微壳 vt 槽
     归属」销案；EV2 扫描窗起点漏 ctor 段＝勘误候选；堆 vt 0x6f952360/容器 vt 0x6f952358 新钉。
  2. [族+0x60] bit6 置站=0 负结论带界（写站全集恰 5 枚＋C6/C7 imm 形零；唯一嫌疑 FUN_6f035f30 eax）。
  3. FUN_6f034f90 勘误翻案：soft_sub 0x6f0528b0 返 eax=&dst（emu EM1）→node.due←soft_sub(due, 值源)
     （EMU2 位级）；data[0]=分配遗留槽（零写零读）＝「data[0] 值域」沿留消解＝TIMER-W3 余项闭合。
  4. FUN_6f031fc0 余段 tie-break 全形：test ah,0x44+jnp＝浮点**相等**判别惯式→相等臂序号 sbb/neg／
     不等臂 comiss+seta＝due 最小堆＋due 相等才序号（u32）tie；浮点算术零站＝位型零漂移（EV2「±1ulp」
     =f32(9.9) 表示位型勘误候选）；返 eax=被弹旧根；sift-up 同构（emu EM3 三向量）。
  5. fire 体 0x6f043b70 逐句机械锁：重推导 134 行与 EV2 在档 133 行前缀全等（在档=0x190 窗截尾伪影）。
  6. 0x6f043cac＝fire 体体内站勘正（CC-walk 对 0x6f043cab=8b cc modrm 伪命中；FUN_6f043670 栈槽建造站）。
  7. 宿主A/B 上游双域闭合：E8 各恰 4 站＝事件链 2 站＋显式配对步进三站（FUN_6f1c1f20 会话编排同体先
     FUN_6f3551a0(0) 注销／FUN_6f2813ce／FUN_6f2c3160；ecx=0x6fb593bc=0.1f 四指令交替形）。
  8. 0x6fbb82d4 写方＝CRT thunk FUN_6f001e20（edx=0x12b）＝299.0f（emu EM6）；宿主A 299 分块全形
     （emu EM8 t=600：微壳恰 3 调）。
  9. FloatMini slot4/5＝共享 vt 方法族（slot4 15/slot5 19 站全 .rdata）；slot4 唯一间接宿主=0x6f044500
     jmp thunk；FUN_6f037350 双域句柄表（0x6fbe40a8 全局新钉）；{+0x64,+0x74} 双读函数恰 4 枚＝slot5
     宿主身份沿留。
  10. eps 值域＝1e-4f（0x6fb59394 raw 17b7d138＋EM5 三向量＋EM4b 端到端）＝TIMER-W3「产品承载 0.0 登记
      面」勘正钉；0x6f0431a1=StartCore 体内中段伪站勘正；fire 体四臂行为面＝EMU4 四向量。
- **落码契约**：F1 重基真读法（due←soft_sub(due,值源)+tick++，EV2 旧读退役）／F2 堆序真语义（due 相等
  才序号 tie＋位型零漂移＋pop 返旧根）／F3 值源链（初装 300.0f＋四微壳间接面=显式输入域登记）／F4 宿主A
  299 分块（299.0f 常量+显式 t）＋宿主上游双域（0.1f 恒 dt 步进注记）／F5 eps=1e-4f 翻面（产品 mod==0
  承载 0.0 勘正）／F6 fire 四臂行为面（execute_family1_fire 对拍输入）。
- **验证结果**：双探针实跑 static 40/40＋emu 19/19；两摘要 --write 双跑同 sha256＋--check 三跑一致；
  evidence_index_format 主目录实跑（blob 覆写工作树→测→还原 HEAD 字节）＝5/5 EXIT=0；纯取证窗零
  crates/ 触碰。**全量未跑（多窗口令 2026-12-05）**。
- **探针自纠实录（首跑至全绿）**：
  - static 三轮＝①A6 CRT thunk 窗 0xC 截 5 字节 jmp（扩 0x10）；②D3 断言站址写错（mov 在站址本身非 +5，
    且一度误写恒真 or-True 后重写为四指令交替形）；③J4 resolve_host 平凡命中（cand==va 直接返回）→
    改「cand<va 前向重解」＋StartCore 体界核验；A5 由「带内=0 预设」改「恰 3 枚分类定谳」（侦察发现
    堆 ctor 初装站＝真发现，EV2 窗定义勘误候选）。
  - emu 六轮＝①FUN_6f031fc0 的 ecx=容器视口（堆+4）：fixture 字段 +0x10/+0x20→+0xc/+0x1c；②fire 体
    FS 序言四处（0x6f043b7a/0x6f043b92/0x6f043c0f/0x6f043cf1）直跳补齐；③EM8 忘预置 [0x6fbb82d4]=299.0
    （BSS 零→t−0 死循环＝引擎不变量须显式供给）；④0x6f035ae0 erase 辅助真跑在合成堆不稳→按
    erase(idx,n) 模型打桩（被测对象=sift 余段真字节）；⑤EM3c fixture 少节点（count=4 才两子+moving）；
    ⑥断言侧＝120.0f 位型手算错（0x42430000→fbits(120.0)=0x42F00000）/hook 栈参解引用/在队旗归属
    （or [eax+0x10],1 属直发臂非延展臂）/EM5 序号三轮累加/EM8 &dt 存指针未解引且尾步进 &dt=栈局部副本
    非 fixture t8。
- **未决项（新登记沿留）**：slot5 事件表宿主对象身份（{+0x64 表,+0x74 计数} 形；双读函数集恰 4 枚在档：
  0x6f043d70/0x6f043e90/0x6f045c50/0x6f045d60）；FUN_6f035f30 eax 值（Agile 遍历域＝[族+0x60] bit6 唯一
  嫌疑）；0x6f044500 jmp thunk 上游消费面；0x6fbe40a8 句柄表写方域；LoadGame 族钟恢复真链（他机登记
  维持）；四微壳运行期实际调用者（静态零引用固有界）。
- **共享文档操作实录**：EVIDENCE/TRACKS 工作树在他窗收班后转干净、台账保持他窗 M 态——三件一律 BLOBFILE
  自 HEAD=1baae3dd 字节构造；EVIDENCE 混入 1 处 CR（近期窗口提交带入）＝按纪律定点替换不翻转；TRACKS
  概要行=表行（「| TR-BATTLE 对局链 | P2  ⓪R176…」），段间分隔＝「；」——首版误取「2␣␣」（前段文本尾）
  作分隔＝自纠重造（前缀 P2␣␣ 断言锁）；台账锚「## R176」唯一预验＋无 R177 预检。提交后 git diff
  HEAD~1 HEAD 三文档逐行核他窗段落存在性。
