# MENU-BTNSTATES-W 菜单按钮交互态显示链消费窗（菜单台账 R428，2026-12-16）

## 目标

消费 R427（MENU-BTNSTATES-EV，E-0255 取证增补二）定谳面：原版菜单页按钮的悬停白色光晕（HIGHLIGHT 面）、按压底图换面（四态选板 Pushed 绑定面）、按下文字位移（ButtonPushedTextOffset）三面落码——用户报障面「按钮 hover 白色阴影在四周、点击有动效」的产品侧还账。纯消费零 REA job 零 War3.exe 零视觉判读。

## 证据 ID

- 消费唯一权威面＝`docs/evidence/e0255.md` 取证增补二（事实①–⑧；R427/086b5b5d）。
- 交叉引用＝E-0209②（四态背板预建）、E-0255 取证增补一（槽60 通知链/选板收口）、E-0169③（域A 位表）、E-0306/E-0183①（DecorateFileNames 皮肤键链）、E-0085⑤/E-0100（六名混合表）、E-0223 消费注记九（管线档 3=ADD 已落）、E-0209（CSimpleButton ctor ±0.001/SetState 文本同步——文字位移 HUD 族同形佐证）。

## 实现范围

1. `render/frameui.rs`：`control_state_backdrop4`/`control_mouse_over_highlight`/`highlight_alpha_file`/`highlight_alpha_mode` 四读取面＋模块头注记改写（三态沿留句→消费态）。
2. `render/frameui/walk.rs`：FrameWalker 增 `hover`/`pressed` 帧集字段；新入口 `walk_screen_with_control_state_xy`（旧入口全部保留并委派空集＝既有调用零波及）；`control_backdrop_face_node` 四态换绑＋**绑定缺席回落两态 pick**（原版空槽不换面；消费期语料新证＝StandardButtonTemplate 无 ControlDisabledPushedBackdrop 绑定，EscMenu 链五绑定全档）；`emit_control_highlight`（门=enabled∧hover、单 quad 填宿主∩裁剪、纹理=HighlightAlphaFile 经 decorate_path、模式=HighlightAlphaMode→texture_modes 档、UV 全矩形）＋发射点=CONTROL 背板面后。
3. `render/mod.rs`：四函数＋新入口再导出。
4. `menuflow/runtime/walk.rs`：walk_and_load_with_widgets 携 hover/pressed 入走查（单帧集 Vec 化；cfg_attr unused 注记随消费撤）。
5. `render/atlas/emit.rs`：`pressed_text_offset_px`＋锚矩形平移（FDF y-up→屏幕 −y 换算族同 FontJustificationOffset；折行预算不动）。菜单侧运行期消费站未定位＝R427 事实⑦沿留维持，产品按 attr 名义承载（注记在档）。

## 未决项（沿留移交 R429 起）

R427 五件原样接转＋⑥FocusHighlight（child0）面产品承载缺席（corpus 注释块＝启用态键盘高亮，语料在档未绑定）。

## 验证结果

- 新套件 `menu_btnstates_e0255` **7/7**（T0 属性面钉值／T1 常态面／T2 悬停单 quad+档3／T3 按压换边框同屏对照／T4 禁用按压空槽回落／T5 禁用悬停零高亮／T6 EscMenu 生效档复证）。
- 同域回归：`frameui_e0216` 6/6（mainmenu_backdrop_regression 像素锚零漂移）／`frameui_slotquad_e0222` 2/2／`render_direct_e0216` 24/24／`frameui_texture_e0223` 9/9／`hud_backdrop_e0255` 5/5／`menu_lmcreate_widgets_e0325` 6/6／`evidence_index_format` 6/6／`font_atlas_e0224` 1/0＋`font_shadow_e0234` 等 font 套件全绿／`war3 --lib` **1138 passed 0 failed**。
- `cargo check --lib` 与 `--features fontraster` 零警告零错误。**全量未跑（多窗口令）**。

## 对账与账目

开工基点＝R427 提交 086b5b5d（fetch 后＝origin/main 同点）＝顺延取 R428 零撞号。基准哈希＝R427 探针 S0 断言沿用＋本套件语料门（Game.dll e04d1716…0c3a）。落位基点＝086b5b5d。账目＝crates/war3 五源文件＋新套件＋台账 R428 节＋tr-glue 前沿行＋本记录（共享档 BLOBFILE 纯 LF·显式 --base）。他窗在途件零触碰零卷入。
