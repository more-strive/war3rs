# INPUT-EV2 任务记录（2026-12-05，第十二批补位一）

## 目标

纯取证窗：承接 E-0335（INPUT-EV，对局台账 R103）沿留五条，把「操作支柱」从结构面推进到可落码行为面。零 crates/ 行为码、零 REA job、零 War3.exe 启动/attach。通道＝零桥 capstone（zero_disasm_*.py）＋ uc_emu32 真字节执行台。

## 开工核对

- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`＝开工基线（python hashlib 复核 OK；探针双核）。
- HEAD 开工＝`e4eac14d`；收班时 HEAD 已前移至 `8d5d77ab`（多窗在途：M-CARET-W、UANIM-2 等）——收班 blob 全部按当时 HEAD 重建（`--base` 传当时值）。
- AGENTS.md 用户令段开工与收班前各重读一次：多窗口令（不全量跑）生效中；无新令入库。本窗只跑 evidence_index_format。
- uc_emu32 --selftest 10/10 PASS。
- 查库复用：e0335.md 全文＋摘要；e0262.md 全文＋INPUT-EV 增补节；e0310.md 增补二/三/四＋文末注记；E-0108/E-0210/E-0244/E-0328/E-0250 索引行。dump 复用 `_dump/e0260/0x6f69c830.c`。

## 五问结果（全部落 e0335.md 增补（INPUT-EV2）节）

- **Q1 主闭**：CAbilityButton＝92 能力派生类公共基座（vt=0x6f997a60 210 槽；92 站 `C7 06` ctor 内联基写）；事件臂 slot3=0x6f4065e0＝`[事件+8]` 对拍 `[vt+0x308]/[+0x318]` 取值器（基实现＝常量 0xd0142 哨兵＝「无键」；uc_emu32 真字节过）→命中 `[vt+0x330]/[+0x334]`→基体 0x6f40a510/0x6f41d170＝`[this+0x20]&0x80` 双态锁存＋**禁用支 COrderImm_Ctor@0x6f673200→0x6f674540 直发**；**派发合同定谳**＝走查体 0x6f056340 匹配节点后写 `[事件+8]=节点+0xc` 再 call slot3；刷新侧＝0x6f358b10→0x6f34ed40（可选 0x6f272c50＋可见 0x6f66e710 门→FindButton@0x6f398950→0x6f3afe40(rec,0) 刷按钮）；键事件布局＝`[+8]` 码、`[+0x10]` 键值（CButtonFrame 槽3=0x6f0aac60 定谳）；CCommandButton vt=0x6f98f6a8 29 槽（vt[12]→[this+0x190]=rec→0x6f3afe40 路）。
- **Q2 闭＋负结论推翻**：e0335「全镜像 dword 扫零」勘误——四外层体各 2 站全 B8 形（`mov edx,imm32`）；FUN_6f6a05c0＝15 连注册体（←0x6f1cd125；`0xa0000|0x10..0x1e`→执行体 15 项表，四外层体挂 0x11/0x12/0x14/0x15；E-0262 SEND_PATHS＝发送侧、本表＝接收侧，两面对合）、FUN_6f6a04e0＝注销体（←0x6f1c2154）；注册=0x6f3119c0 建包装观察者（模式基构 0x6f055c90＋vt=0x6f986ff4；slot3=0x6f30fee0 thunk：edx=[+0x18]、call [+0x14]——uc_emu32 真字节过）；fire 终端=观察者对 `(this+4)/(this+0x10)` vt+0x10；命令对象布局 `{+0x15 槽、+0x18 旗标、+0x1c 订单 id、+0x28/2c 坐标}`。
- **Q3 收窄半边**：聊天 handler=0x6f3515c0（`[+0x15]` 槽、`[+0x18]` 串）；CCommandBar 光标读法 0x6f399560/0x6f3995d0＝句柄对→0x6f037350→`'lga+'` 门→`[obj+0x54]`。沿留：热键字符→触发码换算站；互斥门写方。
- **Q4 收窄**：FUN_6f37a620＝点选拾取谓词（vt+0xe0 投影→dist² 对 `[this+0x90/94]`→0x6f374a30 排序→0x6f881240/比较器 0x6f373160）；FUN_6f366950＝光标判定前置门（拖拽零尺寸∧y<0.577f→0x6f0a19d0→0x6f3655d0）。沿留：slot5 注册序、[0x6fbb9d8c] 时机。
- **Q5 闭（勘误候选④ 翻回案）**：CSelectionWar3 ctor=0x6f26ed70 全字段清单（`[+0x0c]=~&+8` 哨兵组、双 TSHashTable +0x14/+0xdc、+0x1b0.. 哨兵组、**+0x1bc..+0x1e0 内嵌 CUnitSet（[+0x1c4]=0x6f970764）**）；CUnitSet 双形态（内嵌＋独立 ctor）。E-0262 事实② 原文维持。
- Q7（FUN_6f373c00 逐句）：**未展开**——本窗预算被 Q1/Q2 主链占满，dump 在档（`_dump/e0260/0x6f373c00.c`），沿留移交写码窗按需逐句。

## 交付物

- `evidence/parsers/probe_e0335b_input_ev2.py`（58 PASS/0 FAIL）
- `evidence/summaries/e0335b-input-ev2.txt`（双跑同 sha256 `ab72840ce2d3dc30f5b6796c6f4ddc92d80929d21fd20f5e3db6bc94e85cb2ef`）
- e0335.md 增补（INPUT-EV2）节；e0262.md 增补段（④翻回＋沿留①闭）；e0310.md 增补段（U-S7 收窄）
- EVIDENCE.md 三行增补 token；TRACKS.md 三处（R105 挂号句＋索引行＋前沿句）；台账 R103 双节去重＋R105 节
- 不占新 E-ID（全部落 E-0335 增补；E-0336 预占号未动用）

## 坑实录

- 探针字节锚两轮修正：jmp r/m32=FF /4（A0）非 FF /2（90）；`BA imm32` 的 fn 在 k+1 非 k+2；B8 形站=「全镜像扫描」漏网形（e0335 四通道只扫 push/C7/rdata-data）——负结论复核直接翻出 Q2 主链。
- heredoc 写补丁吃 `\xa1`（在册坑再现）——补丁一律 Write/Edit 落盘。
- 台账 R103 双节「逐行相同」实差仅尾随空行（1631 vs 1629 B）——断言按 rstrip 后比对，接缝规范化一空行。

## 验证结果

- `python -I evidence/parsers/probe_e0335b_input_ev2.py testdata/...Game.dll`：**58 PASS / 0 FAIL**，双跑同哈希（见上）。
- `cargo test -p war3 --test evidence_index_format`：**主目录实跑因他窗在途 lib 红无法编过**（E0616 `menuflow/options_widgets.rs:634`／E0308+E0277 `render/frameui/fit_e0334.rs:271` 等四错——全在他窗在途未提交文件，本窗零 crates/ 触碰）；改按隔离树配方（`git archive HEAD`＝`3c8a86f4`＋testdata Junction，`.local/iso-inputev2/`）实跑＝**5 passed / 0 failed**（表结构_连续无空行且行数与索引头计数一致／行序_id升序且唯一／列内容_标题56状态枚举日期规范／列内容_开发增补单段上限／链接_格式与详情档在档，五项全绿）。收班后另发现并自纠登记笔误一处（e0335 增补节 Q1「CCommandButton TD 0x6fb8e554+0x28 邻位」实距＋0x24，见同笔自纠提交）。
- 全量未跑（多窗口令）。零 crates/ 触碰。

## 未决项（移交）

1. 92 派生类 +0x340/+0x344 覆写体（逐能力动作语义）——U-S7 余下。
2. UI 点击命令按钮帧→触发码事件的注入站（点击链最后一腿）；ForceUIKey 通道与按钮触发码的对接。
3. 热键字符→按钮触发码换算站；聊天/消息帧输入互斥门写方。
4. slot5 链各模式注册次序；[0x6fbb9d8c] 常驻输入目标注册时机。
5. CUnitSet 独立 ctor 全清单与布局；fire 终端观察者对对象的构造方与身份。
6. FUN_6f373c00 逐句语义（dump 在档）。
