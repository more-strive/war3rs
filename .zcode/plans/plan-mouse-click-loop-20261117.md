# 2026-11-17 窗口鼠标→页面动作闭环刀（dev-gndx-groups 续窗·刀10）

## 目标

窗口鼠标输入到页面 case 动作的全链闭环（E-0174 归一化面×E-0244 命中链×
E-0222 布局求值×E-0166 槽55 注册对四消费交汇）。

## 证据契约

- 原版输入：winit 鼠标键事件（press/release 客户域坐标）。
- E-ID：E-0174 D7（归一化/掩码门）×E-0244 事实⑦（普通菜单按钮完整
  路径）×E-0222（布局求值矩形）×E-0166（槽55 注册对名→事件 id）；零新
  REA job。
- 输出/副作用：`input_ring::push_winit_mouse`+`game_input::route` 鼠标臂
  （PageMousePress/PageMouseClick+MouseReleaseWithoutPress）+
  `apply_page_mouse_click`（注册控件候选域→topmost→menu_button_click→
  fire→事件 id→dispatch_case）。
- 实现位置：route.rs/input_ring.rs+tests/input_mouse_click_e0174_e0244.rs。
- 定向验收：2/2+回归族（见下）。
- 未决差异：hover/游走（E-0244 未决①）；运行期使能位显式输入；
  MouseMove/Wheel 注记（hover 前置）。

## 资源/REA 依赖

零新 REA job；语料=Game.dll（sha 门）+war3.mpq（MM FDF+模板）。

## 验证结果（实际输出）

cargo test -p war3 --test input_mouse_click_e0174_e0244 2/2（模型层同钮链/
断裂/注记/形状/入环往返+真档 MM 全链：winit 鼠标于 SinglePlayerButton 布局
求值矩形中心→fire 0x40090064/钮0→case_dispatched Some(0)→DelayedWrite
{2,4}；出矩形=零投递）；回归 input_route 10/input_ring 4/mousehit 4/
client_input_winit 7/lib game_input 10 全绿；check --all-targets 零错误。
多窗实录：共享 index 被并行窗 staged 占用——本刀经临时 index（GIT_INDEX_
FILE）read-tree HEAD+本刀文件+commit-tree+CAS update-ref 提交，共享 index
随后按本刀路径 reconcile（TRACKS 混合行=并行窗 staged 行+本刀行合并保留）。
