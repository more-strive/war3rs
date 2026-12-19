# MENU-CAMPLOAD-EV 任务记录（glue 线取证窗·menu 台账 R513·2026-12-19 派工／2026-12-20 落库）

## 目标

纯取证零码刀（零 REA job·零桥 capstone＋PE 直读＋生效 MPQ 链直读·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 crates 行为改动）：

- 面①＝战役装载体 `0x6f76dbb0`（tr-glue 待取证⑦ S9ROWS-EV 余沿留）own-body 全形＋调用面＋装载产物域语义。
- 面②＝Campaign 屏 3D 场景精灵 `[+0x3d4]` 装配面（tr-glue 待取证② E-0270 余沿留）槽身份/写方/装配时机与 3D 背景链的关系定谳，并为写码窗登记可写刀。

## 证据 ID／落档

- 既有引用（不重证）：E-0212（"war3map"/"war3campaign" 串站表＋raw c `ev_7bc5b074` Ghidra extent）、E-0322③（`.w3f` 解析链与 MinimapImage Unicorn 语义）、E-0322②（3D 背景路径解析）、E-0252（`FUN_6f6e90d0` Map.tga/Preview.tga 派生）、E-0159（`FUN_6f76dd60` 装载）、E-0243（`SlidingDoors→+0x3d4` 绑定表）、E-0306（屏 7 入场/退场两行）、E-0149④（`FUN_6f2e2690` 跟进体）、E-0332（`FUN_6f186e70` 两旗站）、E-0328 R569（`CCampaignMenu::slot55`）。
- 本刀增补：`docs/evidence/e0316.md` 增补·MENU-CAMPLOAD-EV（事实 A/B/C）；`docs/evidence/e0270.md` 增补·MENU-CAMPLOAD-EV（事实⑥＋勘正候选三笔＋消费指引）；EVIDENCE 索引 E-0316／E-0270 两行增补 token。
- 探针/摘要：`evidence/parsers/probe_menu_campload_ev.py`、`evidence/summaries/menu-campload-ev.txt`。

## 定谳摘要

- **面①**：`FUN_6f76dbb0`＝CustomCampaign（屏 6）`.w3f` 小地图预览贴图装载体 `(path@ecx,out_tex@edx)→bool`，[0x6f76dbb0,0x6f76dd56) 126 条 422B 全 SEQ；唯一 caller 0x6f2dbacf（CustomCampaign case 2 填充体 → `MinimapImage(+0x348)` setter `FUN_6f29c760`，空贴图回退 `Minimap-Unknown.blp` 在 setter 内）；产物域＝全局预览对象槽 0x6fbee004／记录缓存 0x6fbee008／档上下文 0x6fbee150；Storm 桩八枚 IAT 实读。
- **面②**：`CCampaignMenu [+0x3d4]`＝`SlidingDoors` SPRITE 帧＝`Campaign-Fade.mdl` 淡入淡出过场精灵（生效 FDF 实读；`Campaign-Fade.mdx` 生效 War3Patch.mpq，SEQS {0}=Birth [0,1000]ms／{1}=Stand [1333,1667]ms／{2}=Death [2000,3000]ms）；唯一写站 slot55 0x6f2bc7e0；读方域内九枚全经帧精灵 getter `FUN_6f0a3300`；入场跟进体发 {2}·arm 0x13@字面 0.001f、Back 发 {1}·arm 0x15 delay=时长({1})、进任务尾发 {1}·arm 0x14 delay=时长({1})、延迟路发 {0}·arm 0x13 delay=时长+0.2f；**3D 背景＝`CampaignBackdrop(+0x400)`（分立定谳）**。
- **勘正候选（归归属窗）**：e0270 消费注记二「Campaign 3D 场景精灵 `[+0x3d4]`」命名与 `(7,0x15)` Birth 占位、`(7,0x13)` 0.2s 占位；e0316「战役装载体」称谓；e0008/e0126/e0277 的 `FUN_6f76ecd0` 称谓（按路径 (重)开档体）。

## 资源／REA 依赖

- 目标 `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（`testdata/WarcraftIIIFrozenThrone/`，探针 S0 门动前实跑一致）。
- 生效 MPQ 链（E-0130 契约 8>3>1>0）：`UI\FrameDef\Glue\CampaignMenu.fdf` 生效 War3xLocal.mpq 3040B sha256 `64466afbcc55cfa1310c7651339ff74f8da1a095ce750c1df739f950de993334`（基档 war3.mpq 16778B sha256 `44c78b4e00bd05d6ac8ab0bd593c71ca324e0f3e6bb00de966e396d187d9b375`）；`UI\Glues\SinglePlayer\Campaign-Fade\Campaign-Fade.mdx` 生效 War3Patch.mpq 1752B sha256 `1d4df41b3d2ae0791501f73d3e27caf63c394c723da146f15e8c0c7fdf276c4f`（`.mdl` 四档全缺）。读取复用 `evidence/parsers/probe_e0166_bind55.py::read_effective`。
- 零 REA job；零新 raw。

## 未决项（沿留移交·R514 起按需域窗）

1. `FUN_6f6e90d0` 内环与 `FUN_6f6fe6d0` 贴图装载内核（贴图域窗）。
2. 记录缓存三原语 `FUN_6f76a510`／`FUN_6f769910`／`FUN_6f761620` own-body（0x6f76 域窗）。
3. `Campaign-Fade` 精灵实际播放/旗位渲染语义（渲染域窗）。
4. `FUN_6f2ebca0`／`FUN_6f2ebb80` own-body（跟进体 -3/-1 支）。
5. `vt+0xe8` 设模型槽与 `FUN_6f0a1500` 重建原语 own-body（帧域窗）。
6. 可写刀「Campaign 淡入淡出精灵装配」待写码窗认领（已挂 tr-glue 可写刀）。
7. `FUN_6f186590` 返回值＝模型区间长度的对应沿 E-0270 事实⑤口径（推断标注；运行期值未在本刀观测）。

## 实现范围

纯取证：零 `crates/` 触碰。产出＝探针（builder 自机器读数注入零手抄）＋摘要＋两证据详情档增补节＋menu 台账 R513 节＋tr-glue 前沿/可写刀/待取证闭标注＋EVIDENCE.md 两行增补 token＋本记录。

## 验证结果（定向口径·多窗口令）

- `python -I evidence/parsers/probe_menu_campload_ev.py --write` ×2 → `checks=117 fail=0`／`SELF-CHECK ALL PASS`，摘要 sha256 `927571ab4182aa381cdadf672a67d94690527f02c97386286f711a02ac8584dc`（4417B·纯 LF·零 CR·无半角双引号行）。
- `python -I evidence/parsers/probe_menu_campload_ev.py --check` → `CHECK SAME 927571ab…84dc`／`checks=117 fail=0`。
- 探针 sha256 `a538a459576984793adfdded9b96fa50b099c635101ddcd86aa494f7d00a3f8b`（115030B）。
- `cargo test --workspace --test evidence_index_format`（主目录·本窗 EVIDENCE.md blob 叠加于干净工作树件·rustc 1.100.0）：`test result: ok. 6 passed; 0 failed; 0 ignored`，EXIT=0（`Finished test profile in 0.20s`·温 target 零重编）。
- 全量未跑（多窗口令；纯取证零码刀无 cargo 行为面）。

## 对账与过程注记

- 调度基点 189e7c6d7；本窗首轮停轮于查库步骤（零落盘件），续跑令后从查库续起零重做。开工 fetch：HEAD==origin/main==e54f6090d（battle R577）。写档期间他窗三笔前移（render R242 f7f97b9cb／menu R512 5d7588523〔MENU-MAPLIST8-EV 先落库占 R512〕／其任务记录补录 23faf45ac），落库脚本基点硬闸触发后自 HEAD=23faf45ac 重造全部 blob（与本职面零交集）；menu 台账末节 R512 → 本窗取 R513（「第513轮」台账零命中）。
- 盘面他窗在途件零触碰零卷入：sdbhost20 两 M（仍在途）；render-q2teardown-w 系与 maplist10 两 ??（班中自行落库）。
- 共享档增量全部自 `git show HEAD:<路径>` 字节构造（e0316/e0270/台账 纯 LF 尾追加；tr-glue 纯 LF 前沿行前插＋两行内替换·未触区恒等断言；EVIDENCE.md 混合行尾逐字节行级替换两行·CR 总数守恒·行尾游离文本断言），BLOBFILE＋显式 `--base` 提交。
- E-0316 行增补列余量不足：早段瘦身迁详情档（『S9ROWS-W：显示名半边落码』括注删＝承载 e0316.md 消费注记三在档，落库脚本机械核）后尾加 token（增补格 145/160·最长段 46/50）。
- 生成期自检红十余笔全检查侧（手抄站址错位三笔／ctor 尾清零站 9 非 10／两处操作数串口径／raw JSON 转义形／两处 join 串来源档／孪生对拍窗起点／域表序／f32 容差）；机器读数为准改检查侧，零钉值改动。工作件（recon1–5、build_probe、valid_probe、debug_fail、zb、land）留 `.local/menu-campload-ev-r513/` 不入仓。

## 记忆

轨道记忆一条（INDEX-menu.md 指针）：钩子＝动 0x6f76dbb0／屏 6 小地图预览／CCampaignMenu `[+0x3d4]`／Campaign-Fade／(7,0x13/0x14/0x15) 时长面先读；教训＝builder 模板手抄站址须过 ast 级站址∈SEQ 校验、cc 墙宿主回扫取「靠站最近墙尾的下一字节」并以 walk 包含核验、raw JSON 文本 join 用转义形。轮次流水不入记忆。
