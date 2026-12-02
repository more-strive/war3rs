# S2 菜单纯取证窗任务记录：Skirmish 地图列表子系统全链取证（E-0316，2026-12-02）

- **目标**：为第二站「单人游戏主干」铺满 Skirmish 地图列表子系统证据面（闭 E-0243 未决④）——偏好目录装载（`FUN_6f2a16f0`）、目录下行分词（`FUN_6f29ba20`/`FUN_6f2920f0`/`FUN_6f2a1500`）、四档过滤（`FUN_6f28b570` 双跳表）、条目链形制、按全路径回选（`vt+0x14c`）与滚动对位（`FUN_6f29b710` 三支公式）、选中路径取回＋偏好回写（`FUN_6f29be90`/`FUN_6f291e10`）。
- **开工核对**：`War3.exe` `487622df…`、`Game.dll` `e04d1716…` 吻合；`sentinel` clean；不触碰他窗在途文件。M15 已提交 `e3145463` 并推送。
- **证据 ID**：新登 **E-0316**；查库直接引用 E-0229/E-0243/E-0169/E-0058/E-0236/E-0277/E-0306/E-0272。零新 REA job、零启动 War3.exe。
- **核心发现**（详见 `docs/evidence/e0316.md` 事实①–⑤）：
  1. 地图列表本体＝`CSkirmish+0x1f8` 按名建帧 `MapListBox`；ctor 登记 `pref_id=0x46+clamp(version,0,1)`（`cmovbe ecx,[0x6fb592f0]`＋`lea eax,[ecx+0x46]` 短形字节直证）。
  2. 分词下行体序＝首 token 消费不下行、中间 token 经 `FUN_6f2920f0` 下行、末 token（文件名）不下行；`"*"` 枚举回调按 `attrs>>4&1` 取 is-dir 位。
  3. 四档过滤双跳表：mode0 `FUN_6f702cd0`／mode1 `.w3z`（版本门 6059＋Blizzard/CustomSaves 特查＋尺寸域）／mode2 `.w3g`＋录像打开域／mode3 `.w3n`；目录 `.` 前缀跳过。
  4. 条目 type 域：目录 5／录像 2／签名档 4／战役 3／地图缺省；条目构造 `Ordinal_401(0x268)` vt=`0x6f9784a0`。
  5. 滚动三支公式真字节命中（98.0f／94.0f／零调）；`FUN_6f29bdd0` 勘正＝Options 显示模式应用体（E-0272 刀二定性沿此勘正）。
- **产出与验证**：
  - 探针 `evidence/parsers/probe_e0316_maplist_emu.py`（sha256 `34d7add4…78fcf3`）
  - 摘要 `evidence/summaries/e0316-maplist-emu.txt`（sha256 `913710fe…23a2c0`，**44/44 PASS**，双跑同哈希）
  - 详情档 `docs/evidence/e0316.md`；`docs/EVIDENCE.md`（314 条）、`docs/TRACKS.md`、台账第 84 轮同步登记
  - `evidence_index_format` **5/5 PASS**
  - 零 `crates/` 行为代码改动
- **未决项**：见 `docs/evidence/e0316.md`「未决项」（`FUN_6f702cd0` 校验体内层、0x6f76 域显示名提取、ctor 尾锚 setter 语义、条目数组扩缩容体、屏 22/23 缩略图沿留）。
- **下一入口**：纯消费写码窗 M16 消费 E-0316 契约 C1–C5 落地 Skirmish 地图列表/选中/信息面板/Play→Loading 全链。
