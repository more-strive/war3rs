# ev-booltype-20261116: surgical staging for shared docs (HEAD content + own edits only).
# Neighbor-window edits in the working tree (E-0211 X segment, TRACKS X row, e0211.md
# supplement-X notes) are left untouched in the worktree and excluded from our blobs.
# Every insertion asserts anchor count==1; aborts loudly on mismatch.
import subprocess
import sys

REPO = "E:/MigratedData/WorkCode/CodeGame/war3rs"


def head_bytes(path):
    return subprocess.run(
        ["git", "-C", REPO, "show", f"HEAD:{path}"],
        capture_output=True, check=True).stdout


def insert_once(blob, anchor, payload, before=True):
    n = blob.count(anchor)
    assert n == 1, f"anchor count {n} != 1: {anchor[:60]!r}"
    return blob.replace(anchor, (payload + anchor) if before else (anchor + payload), 1)


def replace_once(blob, old, new):
    n = blob.count(old)
    assert n == 1, f"old count {n} != 1: {old[:60]!r}"
    return blob.replace(old, new, 1)


def stage(path, content):
    h = subprocess.run(["git", "-C", REPO, "hash-object", "-w", "--stdin"],
                       input=content, capture_output=True, check=True).stdout.decode().strip()
    subprocess.run(["git", "-C", REPO, "update-index", "--cacheinfo", f"100644,{h},{path}"], check=True)
    print("staged", path, h)


def main():
    # EVIDENCE.md
    ev = head_bytes("docs/EVIDENCE.md").decode("utf-8")
    ev = replace_once(ev, "## 证据索引（234 条）", "## 证据索引（235 条）")
    ev = replace_once(
        ev,
        "S：boolexpr 类型域收窄（tag 全谱+kind 驻留定谳）；T：Convert 恒等族 44 体",
        "S：boolexpr 类型域收窄（tag 全谱+kind 驻留定谳）；M·S 勘误=E-0239（槽7/EAX/+0x70）；T：Convert 恒等族 44 体")
    ev = replace_once(
        ev,
        "取证班廿一：0x1b GameStart=世界启动真输入（跳表实值）；余见档 | [e0231.md](evidence/e0231.md) |",
        "取证班廿一：0x1b GameStart=世界启动真输入（跳表实值）；班十八勘误=E-0239（6f038ad0/0x6f952338）；余见档 | [e0231.md](evidence/e0231.md) |")
    row = "| E-0239 | boolexpr 类型注册与生成器静态面 | 部分证据 | 未开发 | 2026-11-16 | 勘误E-0211增补M·S（槽7/EAX/+0x70）·E-0231班十八；余见档 | [e0239.md](evidence/e0239.md) |\n"
    ev = insert_once(ev, "\n## 未归线暂存" if "\n## 未归线暂存" in ev else "PLACEHOLDER-NOT-USED", "", before=True) if False else ev
    # append row after E-0238 line (E-0238 is last index row in HEAD)
    anchor = "[e0238.md](evidence/e0238.md) |\n"
    assert ev.count(anchor) == 1, "E-0238 row anchor missing"
    ev = ev.replace(anchor, anchor + row, 1)
    stage("docs/EVIDENCE.md", ev.encode("utf-8"))

    # TRACKS.md
    tr = head_bytes("docs/TRACKS.md").decode("utf-8")
    tr = replace_once(
        tr,
        "/E-0231（世界运行链：装载核→世界初始化→时钟启动→首次世界更新）；邻接在库：",
        "/E-0231（世界运行链：装载核→世界初始化→时钟启动→首次世界更新）/E-0239（boolexpr 类型注册与生成器静态面——E-0211 增补S 续刀）；邻接在库：")
    hook = "- **2026-11-16 E-0239 boolexpr 类型注册与生成器静态面（取证窗 parallel-ev-booltype-20261116，纯取证零码）**：E-0211 增补S 续刀——类型注册子系统真名定谳（AGILE_DATA mgr+**TAllocatorHashTable<AGILE_TYPE_DATA,HASHKEY_4CC,64>** PDB 直名；节点 {+4 哈希,+0x18 tag,+0x6c 惰性类型数据,+0x70 域引用,**+0x78 父 tag 写读闭环**〔6f0308c0 写/6f02fc20 递归判定读〕,+0x7c 旗标}）+**vt 槽7=tag getter 七类体级全景**（+trg/tcnd/+tac/+tex/rldh/+aga——勘误增补M·S「槽7 建对象」）+And 实例借出链字节级定谳（6f0219f0〔ECX=tag 勘误〕→节点→6f038b20 +agl 栈上下文→6f1012b0→[域对象+0x54]=借出实例→槽7 自证 tag→6f02fbf0 校验门〔+aga 根通配〕→句柄注册=实例）+0x6fbc5fb0 三写站静态边界（Ipse 的 6f102450=^子系统^ 16 分支分派器；+agl 头不匹配证 JASS 期生效写站在未定义区——沿留①）；勘误 E-0211 增补M·S 三处+E-0231 班十八两处；7 job 零 isError+零桥三脚本（vtable/COL/模板直读+E8 字节自证）；沿留①-⑥见 e0239.md。\n"
    tr = insert_once(tr, "## 未归线暂存", hook, before=True)
    stage("docs/TRACKS.md", tr.encode("utf-8"))

    # e0211.md: insert our erratum section before the P2-21 hook consumption note header
    e1 = head_bytes("docs/evidence/e0211.md").decode("utf-8")
    err = """### 勘误（E-0239，2026-11-16 取证窗 parallel-ev-booltype-20261116）

E-0239（`e0239.md`，七 raw 体级+零桥字节自证）对增补M §1/增补S §2 三处读法勘误：①「生成器虚调槽 7（vt+0x1c）建 CTriggerWar3/CTriggerCondition wrapper」→ **槽7=tag getter**（`return <fourCC>` 七类体级：+trg/tcnd/+tac/+tex/rldh/+aga——And 0x6f1da700 汇编+零桥 E8 自证：槽7 返回值交 FUN_6f02fbf0 作类型校验门，+aga 根通配）；实例借出=6f1012b0 通路（[0x6fbc5fb0]+0x10 直调→域对象 vt 槽3/槽17(&+agl 上下文)→**[域对象+0x54]=借出实例**，INC [实例+4] 后句柄注册实体=实例）。②增补S「FUN_6f0219f0 tag 经 EAX 隐传」→ **ECX 传 tag**（0x6f1da74a `8B C8`）；返回=AGILE_TYPE_DATA 类型注册节点（真名=E-0239 事实1，PDB 模板名 TAllocatorHashTable<AGILE_TYPE_DATA,HASHKEY_4CC,64>）；「[+0x70]=类型对象」→ **[注册节点+0x70]=域对象引用**（6f038b20 的 param_1）。③增补M「类型门 FUN_6f038b20(会话+0x70 型)」→ **+agl 栈上下文构造体**（ECX=栈缓冲、EDX=tag、param_1=[节点+0x70]；RET 4）。P②/P③/P④ 沿留边界维持（E-0239 沿留①-⑥：0x6fbc5fb0 JASS 期写站=未定义区两枚之一，域对象借出体被阻塞）。

"""
    e1 = insert_once(e1, "### 消费注记（2026-11-16 写码窗·P2 注册族 21 全桥刀，纯消费零新取证）", err, before=True)
    stage("docs/evidence/e0211.md", e1.encode("utf-8"))

    # e0231.md: single-line amendment (own only)
    e2 = head_bytes("docs/evidence/e0231.md").decode("utf-8")
    e2 = replace_once(
        e2,
        "一次性 **`CAgentGenerator::vftable`** 装（6fbb82d8/6fbb830c 双上下文对，`FUN_6f038ad0` 注册）。",
        "一次性 **`CAgentGenerator::vftable`** 装（6fbb82d8/6fbb830c 双上下文对，`FUN_6f038ad0` 注册）。**〔班十八勘误（E-0239，2026-11-16）：`FUN_6f038ad0` 体=`return 0x2b616761`（aga+ 常量 getter，非注册体）；0x6fbb82d8/0x6fbb830c 经 `FUN_6f0308c0` 注册 tag 对=（+aga 自环根/+agr 父+aga）而非 vftable 装载对——0x6f952338（Ghidra 标 CAgentGenerator::vftable）零桥直读=6 .text 函数+4 .rdata 链记录指针+内联串 \"Agile/Timer Dispatcher/Signals\" 混合静态结构，+0x1c=记录指针非函数不可虚调；详 `e0239.md` 事实 7〕**")
    stage("docs/evidence/e0231.md", e2.encode("utf-8"))
    print("OK")


if __name__ == "__main__":
    sys.exit(main())
