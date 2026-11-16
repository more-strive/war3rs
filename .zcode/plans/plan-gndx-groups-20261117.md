# 2026-11-17 组链消费刀（dev-gndx-groups 窗）

## 目标

Priority A（模型/主菜单背景链）继续刀：E-0235 沿留④「GNDX→MTGC/MATS→节点 id
间接链」收口——查库定谳在库 ac raw 可闭（零新 REA job），落码蒙皮组链。

## 证据契约

- 原版输入：MDLX GEOS 每 geoset {GNDX 每顶点 u8、MTGC 组尺寸族 u32×N、
  MATS 扁平组员节点 id 表}+跨节全局 id 带（事实㉑）。
- E-ID/地址：E-0235（e235ac raw `out-20261115145955-e235ac-runtime-eval-yppr.json`
  items[1] FUN_6f749c10 伪码直读）：组数=geoset+0x44、组尺寸=doc+0x58（×4 步）、
  MATS 基=doc+0x68、运行偏移 local_14 步进、`Ordinal_405(旧,组尺寸×2)` u16
  数组+逐 u16 拷贝 `MATS[off+i]`。
- 语料普查（本刀新增）：探针 `evidence/parsers/probe_e0235_gndx_groups.py`
  →`evidence/summaries/e0235-gndx-groups.txt`（双跑同 sha256 863fe54a…77c9）——
  三模型 54 集：sum(MTGC)==MATS 54/54；GNDX max<组数全过；非恒等映射 957/988
  （MainMenu3d 集4 组0=[255]/组1=[255,256]）；多骨组 590；mats_max=373>255。
- 输出/副作用：逐顶点节点带下标经组间接解析（旧「直寻带」=错骨面勘正）；
  单骨组=组员[0] 证据闭合；多骨组组合语义未证=首组员刚性承载+
  multi_group_vertices 审计计数（沿留 vt+0x10c 求值真身）。
- 实现位置：model.rs（material_slots 误名→matrix_nodes+matrix_groups 切片族）/
  render/anima.rs（VertexNodeMap+resolve_vertex_nodes 单一源+skin_vertex u16 域）/
  entity_render.rs（BindError 增 GroupIndexOutOfRange+GroupTableMismatch）/
  model3d.rs+game_frame.rs+menu_preview.rs（bone_of_vertex u8→u16 全接线）。
- 定向验收：anima 7/7、model_mdlx 19/19（组锚+全集 sum==MATS 不变式）、
  entity_render 9/9、render_game_frame 4/4、render_frame3d 8/8（WARP）、
  entity_model_binding 9/9、preview_pack 2/2（headless 双跑同 stdout）、
  evidence_index_format 5/5；bin 冒烟 MODEL3D-SKEL multi_group_verts=2687；
  cargo check --all-targets 零新警（model_mdlx 2 警=HEAD 既有）。

## 未决项

- 多骨组组合语义（等权/加权）——归 vt+0x10c 动画求值真身取证（总升级源）。
- MATS 文件面 u32×员 vs 运行期 u16 数组（消费运行期语义；文件步长沿
  FUN_6f82dc70 既有转录不变）。

## 资源/REA 依赖

零新 REA job（查库消费 e235ac raw+自产探针）；语料=testdata 四档 MPQ
（w3cli mpq extract）。

## 验证结果（实际输出）

见上「定向验收」——全部命令实际跑过、全绿；探针双跑同哈希。
