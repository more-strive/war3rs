# 世界渲染 w44：W3 取证班（2026-11-26，纯取证零写码零启动）

窗=主目录。开工核对：AGENTS/PROJECT/EVIDENCE/TRACKS/COLLABORATION 已读；
git fetch 后 16abe04f（HEAD==origin/main）；Game.dll e04d1716…b09d0c3a 逐位同
（13187048B）；War3.exe 零启动零 attach；工作树仅他窗遗留 `.cargo/config.toml`
改动+两份 plan 文件（不触）。共享桥冷死→--warm 恢复（pid 36964，导入~10min），
他窗积压 job（CInventoryBar 查串）随驱动恢复被消化（无冲突）。

## 目标（任务书）

1. 契约 2（CliffWaterNibbleRebuild）收口：补取 FUN_6f17c1a0/FUN_6f6deb20；
   裁定消费注记四三条勘误候选并回写；给定稿落码契约。
2. 增补五「仍未闭的面」六向量+ctx+0x988 写方。
3. 若 MDL 解析核族取全：给 cliff/水面带契约（文件体字段→模型对象→绘制形）。

## 证据契约（E-0300 增补六；判读 asm 先行，全部结论零桥或 job 复核）

- **查库**：`e0300-rawindex.py` 全库（11311 结果/5783 地址）——6f17c1a0/
  6f6deb20/6f749130/6f0c44a0+七助手（6f6cda40/6f6dcc90/6f1205d4/6f6c8d20/
  6f6c85e0）+层表候选（6f770320 域/6f73fa20/6f725e80）均不在档=真空洞。
- **零桥钉值**（盘面直读，新工具 `evidence/parsers/zero_disasm_cs.py`
  capstone 版——本机无 w64devkit objdump）：
  - CCliffDB 名表 0x6fa515c0 12 项：cliffModelDir/rampModelDir/texDir/texFile/
    name/groundTile/upperTile/cliffClass/oldID/version/Model/version。
  - 常量串 0x6f95ad64=".blp"、0x6fa529e8="%s\%s%s"；MDLHANDLER::vftable=
    0x6fa643fc（8 槽钉值）；RTTI 带=MDLHANDLERTYPE/MDLHANDLER/CMdlScanner/
    mdl_scan；MDLX 魔数立即数@0x6f819a9b（.text）。
  - ctx+0x964 族写方字节扫（disp32 指令形）：主簇 FUN_6f70be00（连写
    0x964/968/96c/970/988）+FUN_6f722210 setter+FUN_6f30d140/FUN_6f103d60 次级。
  - 'H' 站 PUSH 0 实址=0x6f727a3a（调用站 0x6f727a42，全库唯一 E8）。
  - FUN_6f0c44a0（10B）=绑定块零置原语（Ghidra not_in_procedure 根因）。
- **job 五发**（55 调用零 isError零空结果；sha256 见 e0300.md 增补六表）：
  a=契约 2 七体+五 asm；b=MDL 簇八体+6f0c44a0 重试；c=层表族六体；d=MDL 边界
  （6f749c10/6f81a820/6f81a750/6f81a4c0）；e=终批（6f7281d0/6f73c450/6f73c520
  +八体 asm 双跑）。
- **双跑**：摘要构建脚本双跑同哈希 1afbb7dccad1f1de…582ec1904；asm 规范化
  哈希 5/5 ALL-MATCH（6f17c1a0/6f6deb20/6f7190b0/6f722210+跨会话 6f6c8280）。

## 定谳（详见 e0300.md 增补六 N/O/P/Q 节）

- 勘误三条终裁：①列映射反写成立（+0x1c=groundTile、+0x20=upperTile）；
  ②byte9 字面角型作废成立；③'H' PUSH 0 成立+地址修正。
- 契约 2 定稿：行布局+组合路径 sprintf("%s\%s%s", texDir, texFile, ".blp")
  （注册表覆盖支=声明不实现；域绑定推断标注）+ref 集按 groundTile 维持。
- ⑤宽高定谳（+0x1c=W/+0x20=H，旗=(W>H)）；④b08 闭案；⑥附加层语义闭案
  （FUN_6f73fa20/FUN_6f7232a0）；①半闭（ctor FUN_6f70be00+0x988 公式+
  0x964 setter；层表装载写方沿留）；②沿留。
- ③勘误：FUN_6f749130=查重非解析核；MDL 装载链+MDLHANDLER+装配体
  FUN_6f749c10 全钉；**真缺段=文件体读取器（FUN_6f819a50+CMdlScanner/
  mdl_scan→MDLDATA）**=cliff/水面带最后前置。

## 交付给写码窗

1. **契约 2 定稿版**（e0300.md 增补六 O 节）：CliffTypes.slk 12 列解析→
   行对象{+0x1c groundTile/+0x20 upperTile 回落/+0x24 组合路径 texDir\texFile.blp/
   +0x128 cliffModelDir/+0x22c rampModelDir/+0x330 cliffClass/+0x434 oldID}；
   高 nibble 重建序按 FUN_6f741980 不变。
2. **cliff/水面带契约（边界版）**（Q 节）：模型对象侧全布局可落；文件体侧
   声明不实现，待 MDL 文件体取证班（FUN_6f819a50+CMdlScanner）。
3. **仍未闭清单**：层表装载写方（虚分派消除向量）｜TerrainModel+0x78 写方｜
   MDL 文件体读取器（独立班建议）｜附加层条目生产方｜FUN_6f73f7a0（低优先）。

## 未决项

- 增补六未决 1..6（e0300.md）：层表装载/TerrainModel+0x78/MDL 读取器/
  附加层生产方/6f73f7a0/MDLHANDLER vt1 vt2 归属。
- 组合路径域绑定（sub+0xd8=texDir/sub+0x144=texFile）=推断标注（语料+
  格式串+扩展名三重对合；未逐域装载侧）。

## 坑（本轮实录）

1. bash heredoc 中文长文截断复发（e0300.md 追加半途而废）——Write 工具写
   临时档+cat 拼接收口。
2. 本机无 w64devkit objdump（zero_disasm_site.py 原依赖=另一台机器）——
   capstone 5.0.7 替代，新 `evidence/parsers/zero_disasm_cs.py` 入仓。
3. zero_disasm_cs 首版回溯把文件偏移当 VA（修复=site+(i−off)）；对齐错位
   假指令曾误导 'H' 站判读（字节直读纠正）。
4. w43① PUSH 0 地址（0x6f7279f1）为字节转录误差——asm 复核纠偏入档。

## 验证结果

- raw 5 份+job 5 份+parser 2 份（zero_disasm_cs/摘要构建）+summary 1 份入
  evidence/（sha256 见增补六表）；e0300.md 增补六+EVIDENCE 行+TRACKS 三处+
  台账 w44 节+本记录。
- 双跑：摘要同哈希+asm 5/5 ALL-MATCH。
- evidence_index_format 收班跑（见下）。
