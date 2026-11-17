# -*- coding: utf-8 -*-
# ev-p2-initbase-consume-closure.py — E-0245 消费刀闭包扩展扫描（零桥，纯原版文件读）
# 目的：①ev-p2-initbase_scripts.py 的闭包 walk 不展开 `function F` 引用形态
#         （TriggerAddAction(timer, function F)/Filter(function F) 等）——本脚本
#         增引用边内联，验证 RunInitializationTriggers→TriggerExecute 的动作体
#         native 面（main 至完成码 1 的决定性因素）；
#       ②红线复核：四族（联盟/槽状态/Rect/Force）+SetPlayerState/Filter/科技族/
#         四读侧在 common.j/blizzard.j/war3map.j 三文件全位置引用清点。
# 复用：ev-p2-initbase_scripts.py 的 Arch/解析原语（同目录导入）。
# 用法: python -I ev-p2-initbase-consume-closure.py <安装目录> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, importlib.util, os, re, sys

_here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _here)
_spec = importlib.util.spec_from_file_location(
    "ev_p2_initbase_scripts", os.path.join(_here, "ev-p2-initbase_scripts.py"))
_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_mod)
Arch, CHAIN = _mod.Arch, _mod.CHAIN
EXPR_CALL_RE, JASS_KEYWORDS = _mod.EXPR_CALL_RE, _mod.JASS_KEYWORDS
parse_functions, parse_natives = _mod.parse_functions, _mod.parse_natives

FUNC_REF_RE = re.compile(r"\bfunction\s+([A-Za-z_][A-Za-z0-9_]*)")


def line_calls_and_refs(ln, funcs, natives):
    """单行全位置：native/函数调用名序（左→右）+ `function F` 引用名序。"""
    calls, refs = [], []
    for m in EXPR_CALL_RE.finditer(ln):
        nm = m.group(1)
        if nm in JASS_KEYWORDS:
            continue
        if nm in natives or nm in funcs:
            calls.append(nm)
    for m in FUNC_REF_RE.finditer(ln):
        f = m.group(1)
        if f in funcs:
            refs.append(f)
    return calls, refs


def walk(name, funcs, natives, path, seen, out, depth):
    """DFS 内联（全位置+function 引用边）：native→emit；函数→递归（环守卫）。"""
    if name in natives:
        out.append(("native", name, "/".join(path + [name])))
        return
    if name in funcs:
        if name in seen or depth > 24:
            out.append(("cycle", name, "/".join(path + [name])))
            return
        seen = seen | {name}
        for ln in funcs[name]:
            s = ln.strip()
            if not s or s.startswith("//"):
                continue
            calls, refs = line_calls_and_refs(s, funcs, natives)
            # 引用边：`function F` 在本行作为回调登记（TriggerAddAction/Filter/
            # TimerStart 等）——TriggerExecute/TimerStart fire 期才执行；main 内
            # 同步执行面=TriggerExecute pending 排空（TriggerAddAction 登记的动作）。
            for f in refs:
                out.append(("ref", f, "/".join(path + [name, "function " + f])))
            for nm in calls:
                walk(nm, funcs, natives, path + [name], seen, out, depth + 1)
        return
    out.append(("unknown", name, "/".join(path + [name])))


def main():
    inst, out_path = sys.argv[1], sys.argv[2]
    lines = []

    def emit(s):
        lines.append(s)

    texts = {}
    for target in (b"scripts\\common.j", b"scripts\\blizzard.j"):
        hit = None
        for mpq in CHAIN:
            p = os.path.join(inst, mpq)
            if not os.path.isfile(p):
                continue
            a = Arch(p, 0)
            if a.find(target) is not None and hit is None:
                data = a.read(target)
                if data is not None:
                    hit = (mpq, data)
            a.close()
        assert hit is not None, target
        texts[target.decode().split("\\")[-1]] = hit[1].decode("utf-8", errors="replace")
        emit("source=%s path=%s size=%d sha256=%s" % (
            hit[0], target.decode(), len(hit[1]),
            hashlib.sha256(hit[1]).hexdigest()))
    w = Arch(os.path.join(inst, "war3.mpq"), 0)
    blob = w.read(b"(2)BootyBay.w3m")
    import tempfile
    fd, tmp = tempfile.mkstemp(suffix=".mpq")
    with os.fdopen(fd, "wb") as f:
        f.write(blob[0x200:])
    nested = Arch(tmp, 0)
    jbytes = nested.read(b"war3map.j")
    nested.close()
    os.unlink(tmp)
    w.close()
    assert jbytes is not None, "war3map.j 提取失败"
    texts["war3map.j"] = jbytes.decode("utf-8", errors="replace")
    emit("source=war3.mpq path=(2)BootyBay.w3m\\war3map.j size=%d sha256=%s" % (
        len(jbytes), hashlib.sha256(jbytes).hexdigest()))

    natives = parse_natives(texts["common.j"])
    funcs = {}
    for key in ("common.j", "blizzard.j", "war3map.j"):
        for k, v in parse_functions(texts[key]).items():
            funcs.setdefault(k, v)
    emit("natives=%d funcs=%d" % (len(natives), len(funcs)))

    # ① main 扩闭包（含 function 引用边）
    out_seq = []
    for ln in funcs["main"]:
        s = ln.strip()
        if not s or s.startswith("//"):
            continue
        calls, refs = line_calls_and_refs(s, funcs, natives)
        for f in refs:
            out_seq.append(("ref", f, "main/function " + f))
        for nm in calls:
            walk(nm, funcs, natives, ["main"], set(), out_seq, 0)
    emit("main 扩闭包条目数=%d" % len(out_seq))

    stop_idx = next(i for i, (k, n, _) in enumerate(out_seq)
                    if k == "native" and n == "SetPlayerAlliance")
    emit("停点索引=%d" % stop_idx)
    band = [(n, t, k) for k, n, t in out_seq[stop_idx:] if k in ("native", "ref")]
    emit("---- 停点后 native+ref 序列（逐条）----")
    for n, t, k in band:
        emit("%s %s  [%s]" % (k.upper(), n, t))
    emit("停点后 native 调用总次数=%d 去重数=%d" % (
        sum(1 for n, _, k in band if k == "native"),
        len(set(n for n, _, k in band if k == "native"))))

    # ② 红线复核：四族+带内件全位置引用清点（三文件文本面，任意位置）
    fam = {
        "联盟族": ["SetPlayerAlliance", "GetPlayerAlliance"],
        "槽状态族": ["GetPlayerController", "GetPlayerSlotState"],
        "Rect 族": ["Rect(", "RemoveRect", "GetRectMinX", "GetRectMinY",
                 "GetRectMaxX", "GetRectMaxY"],
        "Force 族": ["CreateForce", "DestroyForce", "ForceAddPlayer",
                  "ForceRemovePlayer", "ForceEnumPlayers", "IsPlayerInForce"],
        "Filter": ["Filter("],
        "玩家状态": ["SetPlayerState", "GetPlayerState"],
        "科技族": ["GetPlayerTechResearched", "SetPlayerTechMaxAllowed",
                "GetPlayerTechMaxAllowed", "SetPlayerTechResearched"],
        "四读侧": ["GetGameSpeed", "IsFogEnabled", "IsFogMaskEnabled", "VersionGet"],
        "槽布局": ["SetAllItemTypeSlots", "SetAllUnitTypeSlots"],
    }
    emit("---- 四族全位置引用清点（文件级计数）----")
    for gname, pats in fam.items():
        for key in ("common.j", "blizzard.j", "war3map.j"):
            text = texts[key]
            for p in pats:
                # 引用总数（含 native 声明行；声明数单列供扣除）
                n = len(re.findall(r"\b" + re.escape(p.rstrip("(")) + r"\b", text))
                n_decl = len(re.findall(
                    r"^\s*(?:constant\s+)?native\s+" + re.escape(p.rstrip("(")) + r"\b",
                    text, re.M))
                if n:
                    emit("FAM[%s] %s :: %s 引用总数=%d（其中 native 声明 %d）"
                         % (gname, key, p.rstrip("("), n, n_decl))

    # ③ 动作体+被引函数体原文（机械带出——消费判读用）
    emit("---- 被引函数体原文（扩闭包 ref 边目标）----")
    for k, n, t in out_seq:
        if k == "ref" and n in funcs:
            emit("== function %s ==" % n)
            for ln in funcs[n]:
                emit("| " + ln.rstrip())

    open(out_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print("输出 %d 行 sha256=%s" % (len(lines), hashlib.sha256(
        open(out_path, "rb").read()).hexdigest()))


if __name__ == "__main__":
    main()
