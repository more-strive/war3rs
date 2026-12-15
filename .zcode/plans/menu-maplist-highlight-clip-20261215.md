# 屏 9 选中高亮盖过滚动条定因修复（2026-12-15 用户报障消费窗；菜单台账 R378）

## 目标

用户报障：创建游戏（屏 9 LMCreate）地图列表选中行蓝色高亮延伸到滚动条，原版没有。定因并按证据修复，不引入凭经验几何。

## 证据 ID 与依赖

- E-0317④（补事实④）：选中高亮＝CHighlightFrame `SetAllPoints` 铺满行帧、纯色 `0x990000ff` 无纹理 ⇒ 高亮带＝行带。
- E-0169 增补 S9ROWS-EV（行锚式）：行 `SetWidth(w−2×+0x204)`、`SetPoint(TOPLEFT, x=+0x204)`、滚动条 `SetPoint(TOPRIGHT −+0x20c −+0x200)`——行右缘＝滚动条帧右缘（内缩同值 0.013125f）。
- 语料资源面：`UI\FrameDef\Glue\StandardTemplates.fdf` `StandardScrollBarTemplate Width 0.0165`（`MapListBox.fdf`/`ListBoxWar3.fdf` 均经 `INHERITS WITHCHILDREN` 引入且无 Width 覆写；提取物在 `.local/lan-subscreen-20261203/fdf/`）。
- E-0233/E-0304/E-0325 增补七事实㉔：子帧排序键＝`[+0xa8]`＝CLayer 构造第三参，升序、同键按创建序（渲染环自最旧端步进）。
- **本窗零桥补录**（e0325 增补十一；探针留 `.local/listbox-zorder/` 不入仓，Game.dll sha256 `e04d1716…0c3a` 核符）：
  - CLayer ctor 站 `0x6f097167 mov [esi+0xa8],eax`←arg3（排序键字节再证）；
  - 行帧 ctor 链 `FUN_6f28d830→FUN_6f288a20→FUN_6f0bddc0` 三参 `(parent,0,0)`＝**行 z=0**；
  - CControl ctor 内嵌背板 z=0 先建（站 0x6f0abe41）；
  - FDF 建帧 z＝走查 `FUN_6f07c2b0` EDX 携带值（工厂调用器 `FUN_6f07aae0` arg3→型包装栈参→ctor 第三参；SCROLLBAR wrapper `FUN_6f08e9e0` 存储位 `0x6fb66264`＝DAT_6fb66230 表域）；
  - 序裁定＝背板→行→滚动条（滚动条 z>0 由两侧事实夹逼＋用户对版观察）。
- E-0316①：屏 5/9 地图列表本体＝按名建帧 `MapListBox`（CListBoxWar3 系子类）＝slot-72 布局体全系适用。
- E-0331 C1：屏 8/9 列表框子屏合成（背板＋滚动条先并入、行叠层后并入＝我方合成序注记）。

## 定因

产品合成序把列表框子屏（背板＋滚动条）整批先并入、行高亮 quad 后并入＝高亮画在滚动条**上**；且几何上行右缘＝滚动条帧右缘（高亮带完全覆盖滚动条帧带 16.5px）。原版序＝背板→行→滚动条，可见高亮带＝行带减滚动条帧带。

## 实现范围

- `crates/war3/src/render/frameui/widgets.rs`：`MapListRowOverlay` 新字段 `highlight_clip_x1_px: Option<f32>`（`None`＝旧承载；字段文档载机制链）。
- `crates/war3/src/render/frameui/walk.rs`：`emit_overlays` 高亮 quad 发射站右界 `min` 裁剪＋`x1>x0` 门＝「画在滚动条之下」的等价可见结果。
- `crates/war3/src/glue/maplist.rs`：新常量 `SCROLLBAR_WIDTH_UI=0.0165`（语料钉）＋`listbox_layout::highlight_clip_x1_px(容器右, scale)` 纯核。
- `crates/war3/src/menuflow/maplist/render.rs`：屏 9 钉面赋裁剪界；他屏 `None`。
- `crates/war3/src/menuflow/lan/{join,chatroom}.rs`：构造点补 `None`（零变化承载）。
- 套件 `crates/war3/tests/menu_s9rows_consume_e0169.rs`：新 T7（常量位型钉值/语料编译实例宽 f32 域对拍/裁剪界代数恒等/屏 5 零变化）。
- 不动合成序、不动共享走查器签名、不动行矩形/文本截断宽。

## 未决项（沿留移交）

1. 屏 8 行几何钉面（slot-72 行锚式）＋`ListScrollBar` slot-72 改锚接线（现 FDF 锚 TOPRIGHT 0,0 未被运行期写站替换）。
2. 屏 5/6/10/13/14 行几何与滚动条承载（行满宽旧承载；屏 5 宿主树无滚动条帧）。
3. walk EDX 绝对值与语义（资源号候选；两薄转发体经 .rdata 指针表间接派发未逐级）。
4. R377 沿留照录（桥恢复补证／MINIMAP-NORMBOX-EV2／EV22 余项）。
5. cframe/targets.rs「dword 9/0x2a → +0x24/+0xa8」旧注记与本次字节读法相抵＝勘误候选归其档归属窗复核。

## 验证结果

- `menu_s9rows_consume_e0169` 8/8（新 T7）；
- 同域五套件：`menu_maplist_ui_e0317` 5/5、`menu_maplist_e0316` 5/5、`menu_lmcreate_widgets_e0325` 6/6、`menu_lan_subscreen_e0331` 8/8、`menu_lan_e0325` 19/19；
- lib 模块单测：menuflow 151/151、glue 223/223、render 162/162；
- `cargo check -p war3` EXIT=0；
- 触面七文件 rustfmt --check 全绿；
- 全量未跑〔多窗口令〕。
