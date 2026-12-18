# MENU-BTNCOL-EV 任务记录（2026-12-18 续棒·台账 R467）

## 目标
R466（MENU-BTNKEY-EV）沿留移交①②③「COL 走查族」闭合：①邻域数字槽 setter 族类归属（0x6f29c5d0/0x6f29c670）②COptionsConfirmDialog 与 CDialogWar3 表关系（0x6f97724c/0x6f977274 两邻 COL）③模态查询 FUN_6f292320 表属。

## 证据 ID 与依赖
- 消费既档（零重证）：E-0277（①语义面在档闭合：0x6f29c670=残障 setter/0x6f29c5d0=颜色 setter＝TeamSetup/PlayerSlot 域＋「PlayerSlot 槽3 FUN_6f296ae0」）；E-0246 批 e（R466 基面）；E-0272 刀三（kind 值域/标签勘正对象）；E-0178（装配族兄弟体 0x6f290210＋未决①）；E-0166（0x6f0aa0e0 SetText 族）；E-0118-bnet（COL 0x6fa7f0bc 复验基）；ev16-20261212（0x6f977278 COL TD 既钉）；e0002 全类表（CTeamSetup/CPlayerSlot/COptionsConfirmDialog 类名）。
- 新取证：`evidence/parsers/probe_e246f_colwalk.py`（零桥 capstone 5.0.7＋PE 直读）→ `evidence/summaries/e246f-colwalk.txt`（**65/65 PASS，双跑同哈希 `7458de34c0778893ae4fd349176de55f35d7b9a218b42e7745d98c0994a3cefb`**，纯 LF 6135B）；基线 Game.dll `e04d1716…0c3a`。零 REA job、零 War3.exe、零视觉判读。

## 定谳（详见 docs/evidence/e0246.md 批 f 节）
1. **六类主/次 vtable 定位全谱**（COL→TD 类名走查·TD 字段=VA 形；COL 指针反查 vtf-4 唯一→表基）：CDialogWar3 主 0x6f977160/次 0x6f977250（off=0xb4＝装配体次接口）、次表写站零 imm32 mov（沿留）；COptionsConfirmDialog 主 **0x6f979194**/次 0x6f979284；CTeamSetup 主 0x6f979e74；CPlayerSlot 主 0x6f979b94；CSlashChatBox 主 0x6f977278（R466 邻位②候选定谳）；CBattleNetClanMateListBox 次 0x6f97712c（e0118 复验）。CD3 主表 ctor imm32 写站=0x6f2886b7。
2. **沿留②＝COptionsConfirmDialog 独立类独立表**（vs CD3 59 槽 46 同值，DIFF={1,3,11,20,21,25,26,27,49,50,55,57,58}）：slot3=0x6f296830 族共享形（非零码 jmp 0x6f0ac020 基类分发；零码→0x6f299130）；**slot21=0x6f2978b0 回车+ESC 双门固定回调 {0x6f0abf60, 0x6f0abf70}（首 ret 假界第三形态复钉——回车支早退 ret@0x6f2978d6 后零垫直落 ESC 门段，体界以 walk 真尾 0x6f2978f3 判）**；**slot55=0x6f290210＝E-0178 装配族兄弟体归属定谳**；0x6f299130=倒计时递减体（dec [+0x194]→SetText→归零 0x6f7c0420+0x6f0abf70——+0x194=Confirm 倒计时值域，E-0167④/E-0272 刀二域语义落位）。**E-0272 刀三「COptionsConfirmDialog 键路三支」标签勘正正面闭合**（三站∈CD3::slot3）。
3. **沿留①收口**：两 setter 体 dword 全零＝非虚槽；callers TeamSetup 域带（0x6f29c5d0={0x6f29618a,0x6f29a6c3}/0x6f29c670={0x6f296d90,0x6f2987f5,0x6f29a710}）；CPS slot3=0x6f296ae0 与 e0277 既档表属交叉闭合；**批 e「FileProgress 族候选」措辞按 e0277 勘正＝TeamSetup/PlayerSlot 域 setter 族**（勘正笔在批 f 节，历史节原文不回改）。
4. **沿留③定谳**：FUN_6f292320 非虚槽（dword 全零）；E8/E9 唯一 caller 0x6f2db05e∈FUN_6f2dafd0（BNet Chatroom 槽3 case7；extent 线性域 967 条核验；e0277 调用语境对合）。

## 未决项（移交 R468 起，均按需域窗）
①CDialogWar3 次表 0x6f977250 写站形态；②COC slot25/26/27={0x6f297d50,0x6f2975b0,0x6f297520}/slot57/58={0x6f296150,0x6f296160} 覆写体语义（归 E-0315/E-0167 域消费参考）；③COC 按钮（ConfirmOKButton/ConfirmCancelButton）点击→close(kind) 链＋0x6f0abf60/0x6f0abf70 回调体语义；④+0x194 倒计时初值写站（触发路径·E-0272 刀二沿留维持）。

## 实现范围
纯取证零码：e0246.md 批 f 节（含批 e FileProgress 候选措辞勘正笔）＋EVIDENCE.md E-0246 行增补列＋tr-glue.md 前沿 R467 置顶＋台账 R467 节＋探针＋摘要＋本记录。零 crates 触碰。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_e246f_colwalk.py` 两连跑全 PASS（65/65），摘要 sha256 双跑同值 `7458de34…cefb`（自检红三笔全自身钉值缺陷：S4 pop ebp 读宽/S5 入口读宽/S6 门段 8B 与 jne 站址——机器读数为准修正；S6 首版体界断言撞「首 ret 假界第三形态」＝ESC 支在回车支早退 ret 后零垫续段，walk 真尾修正）。
- `cargo test --test evidence_index_format` 隔离树（archive HEAD 80af2c4d＋本窗件＋独立 target）：**5 passed / 1 failed**——唯一红＝E-0264 开发列 119 字超 100（HEAD 既有红，上刀 R466 已移交其域窗·非本窗行）；本窗 E-0246 行整格/列长/链接断言全绿。
- 全量未跑（多窗口令）。
