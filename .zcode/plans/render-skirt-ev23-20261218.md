# RENDER-SKIRT23-EV 任务记录（2026-12-18）

## 目标
调度派工（基点 HEAD=dc7120b3）：render worldrender 台账 R176 沿留②＝R176 增补四十二 caller 谱 14 站中的三「新宿主」own-body 逐句补钉（FUN_6f6ee1f0/FUN_6f702450/FUN_6f705df0），深夜拆小批取 1–2 件小体，余件沿留。纯取证零码、不投 REA job、先查库后取证。

## 开工对账（机械核符）
- fetch 后 HEAD=origin/main=dc7120b3（开工时）＝调度基点一致；任务书所引提交 312f8b98（R176）在 main 可见。
- 台账真身（HEAD blob）末节现读＝R176 节；「沿留移交（第 177 轮起）」行在档＝本窗任务面②。
- 前身窗核态（ListSessions）：RENDER-SKIRT21-EV（sess_b6780ca6）＝纯对账核转窗，其留盘未跟踪任务记录 `.zcode/plans/render-skirt-ev21-20261218.md` 未提交＝按避雷条款零触碰勿删勿推；R176 沿留②面零他窗占用。并行窗 RENDER-SKIRT22-EV（sess_4630041d）做 R176 沿留①（FUN_6f703240/FUN_6f748350）＝本刀对其函数面零触碰。
- 查库先行：三宿主地址全库扫描（docs/evidence、evidence/summaries、evidence/parsers、docs/tracks、.zcode/plans）＝只在 e0300.md 增补四十二/R176 摘要与探针/台账/tr-render（体级 extent＋站级 caller 引用）；WEUTimer 族体、描述符 0x6fbedb20–2c、'.?AUWEUTimer@@'（仅 E-0002 RTTI 全类表列名）、'WEUTiming.txt'、'File Location for'、Storm!264 全部零在档＝空洞成立。

## 证据 ID
- 登记：`docs/evidence/e0300.md` 增补四十三节（A FUN_6f705df0 own-body 全形／B FUN_6f702450 own-body 全形＋Storm 序号导入定谳／C WEUTimer 框架族 join／D 死码带定谳＋清理对存活／E 沿留与验证）。
- 引用（不重证）：E-0300 增补四十二（R176·路由体与 caller 谱）、增补二十五（R159·容器四域形）、E-0288 R157（死码九通道配方）、E-0002（RTTI 全类表 `.?AUWEUTimer@@`）、E-0169（cookie 校验 FUN_6f771125）、E-0213 R398（GetTickCount thunk）、E-0039/E-0046（Storm!267/253/401/403）、E-0134/E-0334（Storm!578）、E-0273/E-0277（Ordinal_275 档名查询）、E-0279/E-0333（Storm!405 重分配形、atexit 0x6f77121f）。
- 基准哈希（探针 S0 门）：Game.dll sha256 e04d1716…0c3a（探针每次运行断言）。

## 资源/REA 依赖
零 REA job、零零桥 capstone 探针以外通道、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`。REA 桥状态未探（任务书允许桥冷走零桥通道，本刀全程未用桥）。

## 定谳摘要
- FUN_6f705df0＝[0x6f705df0,0x6f705ed1) 225B/74 条＝WEUTimer 计时报表行发射体（'%s%s%6d ms (avg: %3d)' → 路由体，文件名 'WEUTiming.txt'）。
- FUN_6f702450＝[0x6f702450,0x6f702554) 260B/78 条＝文件定位（归档归属）报表体（Storm!267→264→275→253）。
- WEUTimer 框架族八体全形＋记录布局＋描述符引用谱 23 站全族内。
- 死码带定谳（十通道穷尽）：WEUTimer 生产/消费七体＋FUN_6f702450＋FUN_6f6ee1f0 合 9 体 1174B＝全静态引用零；清理对两体（FUN_6f7026f0／0x6f94c6e0）存活不入带。R176 沿留②三「新宿主」均属调试报表残留死码＝own-body 还原价值降级。

## 未决项
- FUN_6f6ee1f0 own-body 逐句（456B/134 条）＝死码带成员，按需维持（本刀只复验 extent 与路由站 4）。
- Storm!264 Storm 侧语义（按实参形判读＝取文件所在档候选）＝需切桥目标，Storm 域窗按需。
- 称谓候选：FUN_6f701b60 返回 0x17ab（=6059）判读为「计时槽总数」仅凭同族位置，未经运行期证实。
- 声明性盲区：运行期算术合成地址／16 位相对偏移表不属静态通道（死码定谳为静态面）。

## 实现范围
零行为代码（纯取证窗）。新件：`evidence/parsers/probe_render_skirt23_ev.py`、`evidence/summaries/render-skirt23-ev.txt`。共享档增量（全部自落位前一刻 HEAD blob 构造·BLOBFILE·显式 --base）：`docs/evidence/e0300.md` 尾追加增补四十三节（纯 CRLF 形保持）、`.zcode/plans/worldrender-parity-ledger.md` 追加 R177 节（纯 LF）、`docs/tracks/tr-render.md` 前沿行 R177 置顶·R176 降前序。EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零代修零卷入。

## 验证结果（实际输出）
```
python -I evidence/parsers/probe_render_skirt23_ev.py --write   → rc=0
  TOTAL 18  PASS 18  FAIL 0
  summary written: evidence/summaries/render-skirt23-ev.txt (11577 bytes)
双跑 sha256：f9f3f89749ec1cd9b36d49f1e62fbf1474841a527b91c05aa16dd86868a16b2c（两次相同）
python -I evidence/parsers/probe_render_skirt23_ev.py --check   → rc=0
  CHECK: SAME f9f3f89749ec1cd9b36d49f1e62fbf1474841a527b91c05aa16dd86868a16b2c
摘要 11577B 纯 LF（CR=0）UTF-8 合法
```
纯取证零码：cargo 门不适用；全量未跑（多窗口令）。自检红三轮共四笔均为本窗自身面（清理对误入死码带被探针断言推翻→移出带；FUN_6f705df0 尾填充目测 16 实为 15 int3；邻体起点 0x6f705ee1→0x6f705ee0；FUN_6f705de0 体长 12B/5 条→11B/4 条），以机器读数为准修正后全绿。

## 调度检索锚
本窗任务面核销检索：按提交哈希（本提交）或台账 R177 节「R176 沿留②闭合」句核落库；本世系刀名谱＝R176 312f8b98（SKIRT20）→对账笔 06226987/8f7924a5/9a1b7f1f→本刀 R177。
