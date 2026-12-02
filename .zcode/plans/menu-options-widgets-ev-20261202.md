# M14 菜单纯取证窗任务记录：选项页布局与通用表单控件全链取证（E-0315，2026-12-02）

- **目标**：为第一站「选项页（`OptionsMenu`）全闭环」一次性铺满其阻塞的 5 项子系统证据空洞——Q1（Options 三子面板零锚零尺寸真身＋`CTextFrame` 自适应宽高）、Q2（`CCheckBox` 渲染与切换事件链）、Q3（`CSlider` 属性／Thumb 定位／鼠标坐标反算步进量化）、Q4（`CPopupMenu`+`CMenu` 展开布局交互＋Options 下拉填充体）、Q5（`CEditBox` 内缩与编辑链＋`COptionsConfirmDialog` 弹出与倒计时初值写站），定稿可直接消费落码的契约 C1–C5。
- **开工核对**：
  - `War3.exe` sha256 = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（吻合）
  - `Game.dll` sha256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）
  - `War3Patch.mpq` `UI\FrameDef\Glue\OptionsMenu.fdf` sha256 = `9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85`（与 E-0130 锚吻合）
  - `sentinel` clean；工作树有他窗未跟踪文件（`.zcode/plans/battle-*` 与 `evidence/parsers/*e0314*`），全程零触碰。
- **证据 ID**：新登 **E-0315**（全库 grep 零占用，错开他窗在途 E-0313/E-0314）；查库直接引用 E-0108/E-0111/E-0167/E-0169/E-0176/E-0222/E-0244/E-0272/E-0289。
- **资源 / REA 依赖**：纯零桥反汇编（Capstone 5.0.7）＋Unicorn 2.1.4 真字节执行台（`uc_emu32.py`），零新 REA job，零启动/attach War3.exe。
- **核心发现与勘正**：
  1. **E-0289 未决④闭**：`GameplayPanel`/`VideoPanel`/`SoundPanel` 确系纯显隐容器，其首子帧直锚 `OptionsMenu`；真正断链是产品未消费 `CTextFrame::sub[6/7]`（`0x6f0a9b80`/`0x6f0a9770` 自适应测宽/折行测高＋`1e-7f` 兜底）。
  2. **E-0289 事实④⑤三项勘正**：`FUN_6f0ac320` 是 `CCheckBox::FireCheckBoxChangeEvent`（发 `0x400c0064`）而非「音频应用」；`FUN_6f299570` 是 `ResolutionMenu` 显示模式表填充体而非「档案行装载体」；`FUN_6f29be20` 是显示模式匹配 `(reswidth,resheight,resbpp,refreshrate)` 而非「四联音量」。
  3. **E-0167/E-0272 未决④闭**：`COptionsConfirmDialog` 倒计时初值写站位于 `slot25`（`0x6f297d50`）→ `FUN_6f29f580`：`[+0x194] = 15 (0xf)`、更新 `OptionsTimeoutValue` 并布防 `1.0f` 秒重复 `CEventTimer`（tag `0`）；弹出入口为 `FUN_6f29e790`（`0xaa000000` 暗幕＋居中弹窗＋注册 `0x17/0x18`）。
  4. **Unicorn 对拍纠偏**：执行 `FUN_6f0ab440` 时，机械对拍当场揪出域 B 偏移为 `+0x1cc`（`FUN_6f0be380`）而非 `+0x1d8`，并确认 Unicorn 缺省 `MXCSR=0`/`FPCW=0` 须按 Windows 基线设 `0x1F80`/`0x027F` 才能通过 `_ftol3`（`FUN_6f7712e0`）。
- **产出与验证**：
  - 探针 `evidence/parsers/probe_e0315_options_widgets_emu.py`（sha256 `8f793961…0222a`）
  - 摘要 `evidence/summaries/e0315-options-widgets-emu.txt`（sha256 `e938108f…75387`，**64/64 PASS**，双跑同哈希）
  - 详情档 `docs/evidence/e0315.md`；索引 `docs/EVIDENCE.md`、轨道 `docs/TRACKS.md`、台账 `.zcode/plans/menu-parity-ledger.md` 第 82 轮同步登记
  - 零 `crates/` 行为代码改动；`cargo test --workspace --test evidence_index_format` 实测 **5 passed / 0 failed / 0 ignored**（0.01s）。
- **未决项**：见 `docs/evidence/e0315.md`「适用范围与未决项」（声卡/显示模式硬件枚举、CMenu 右上角 `+border` 实测留白、CEditBox UTF-8 选区与 IME 候选框深化）。
- **下一入口**：纯消费写码窗（M15）消费 E-0315 契约 C1–C5＋E-0289 余面，落地选项页（`OptionsMenu`）视觉渲染、表单控件交互与分辨率确认弹窗全闭环。
