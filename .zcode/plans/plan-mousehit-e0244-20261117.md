# 2026-11-17 E-0244 鼠标命中执行模型消费刀（dev-gndx-groups 续窗·刀4）

## 目标

E-0244（契约闭合+未开发）消费：普通菜单按钮完整路径（事实⑦ 交付件）
的库内执行模型——点→候选→门控→捕获/释放→激活→fire。

## 证据契约

- 原版输入：鼠标事件流（case7 按下/case8 抬起/case9 移动钳制）+帧树
  命中矩形+三级目标链。
- E-ID：E-0244（事实①③④⑤⑥⑦）；零新 REA job。
- 资源路径/字段：CLIO vtable 0x6f95a6ac 槽3=0x6f09b490；CControl
  槽14/15/16=0x6f0bec20/0x6f0bedf0/0x6f0bedb0；矩形谓词 FUN_6f0bd460
  （x∈[+0x48,+0x50]/y∈[+0x44,+0x4c]/门+0x54）；三级全局
  DAT_6fbb9d80/8c/90；fire 三体+事件键 0x40090064/65/67；槽14 门域
  +0x1e0/+0x1dc/+0x1d4 bit0；槽15 同钮校验（事件+0x14==this+0x1dc）。
- 输出/副作用：`glue/mousehit.rs`（掩码/钳制/TargetChain/HitRect/
  press_gate/click_gate/ClickFire/menu_button_click+锚常量族）。
- 实现位置：同上+tests/mousehit_e0244.rs。
- 定向验收：lib mousehit 6/6+tests/mousehit_e0244 3/3。
- 未决差异：子树游走体（未决①——候选集=显式输入）；拖出取消逐句
  （未决②）；CEditBox 族覆写槽；坐标→布局矩形接线归 frameui 消费刀。

## 资源/REA 依赖

零新 REA job；语料=Game.dll（sha 门）+war3.mpq（MainMenu FDF+模板三件）。

## 验证结果（实际输出）

cargo test -p war3 --lib mousehit 6/6；--test mousehit_e0244 3/3（含集成层：
真档 MainMenu 建屏+槽55 绑定 SinglePlayerButton→坐标点击→
dispatch_case(2,0)→DelayedWrite{2,4}）；check --all-targets 零错误零新警；
rustfmt clean。发现注记：CLIO vtable 槽值与 fire 静态事件件组=运行期
初始化域（文件面 dword=0 实测）——钉值经 raw+常量承载。

## 追记（同窗·刀5：布局矩形接线）

`render::frameui::layout_px_rects`（walk_screen 同求解器/同遍历序无发射变体）
+`mousehit::candidates_from_layout`（倒 painter 序 topmost-first）——命中候选
矩形切到 SlotQuadEval 单一源。验证（实际输出）：lib mousehit 7/7+
mousehit_e0244 4/4（layout_driven_button_hit 真档全链零手工矩形）+回归
frameui 族 15/slot55_ext 6/render 20 全绿；check --all-targets 零错误零新警。
