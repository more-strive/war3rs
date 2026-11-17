# -*- coding: utf-8 -*-
# ev-p2-melee71-closure.py — E-0251 melee 八链 native 传递面闭包（零桥，纯原版文件读）
# 目的：E-0245 §12 消费注记「melee 动作体=八链 272 调用/71 去重名」机械复演并扩成
#       契约表底册——①八根（Trig_Melee_Initialization_Actions 动作体）全位置+function
#       引用边 DFS（与 ev-p2-initbase-consume-closure.py 同 walk 语义）；②union 闭包
#       逐去重名：native 调用计数+调用路径样本+common.j 声明原文；③evidence/summaries/
#       e0211-natives.txt（E-0211 注册站点表）fn VA+站点签名对合——「注册面 fn_va ✓ /
#       体级证据缺口」分母的机械依据。
# 用法: python -I ev-p2-melee71-closure.py <安装目录> <e0211-natives.txt路径> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, importlib.util, os, re, sys

_here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _here)
_spec = importlib.util.spec_from_file_location(
    "ev_p2_initbase_scripts", os.path.join(_here, "ev-p2-initbase_scripts.py"))
_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_mod)
Arch, CHAIN = _mod.Arch, _mod.CHAIN
EXPR_CALL_RE = _mod.EXPR_CALL_RE
parse_functions, parse_natives = _mod.parse_functions, _mod.parse_natives

FUNC_REF_RE = re.compile(r"\bfunction\s+([A-Za-z_][A-Za-z0-9_]*)")
NATIVE_LINE_RE = re.compile(r"^\s*(?:constant\s+)?native\s+([A-Za-z_][A-Za-z0-9_]*)"
                            r"\s+takes(.*)$", re.M)
SITE_ROW_RE = re.compile(r"^\s*\d+\s+(0x[0-9a-f]+)\s+(\S+)\s+(0x[0-9a-f]+)\s+(\([^)]*\))")

# 八根=E-0245 §12 消费注记定名（Trig_Melee_Initialization_Actions 动作体序）
MELEE_ROOTS = [
    "MeleeStartingVisibility", "MeleeStartingHeroLimit", "MeleeGrantHeroItems",
    "MeleeStartingResources", "MeleeClearExcessUnits", "MeleeStartingUnits",
    "MeleeStartingAI", "MeleeInitVictoryDefeat",
]


def line_calls_and_refs(ln, funcs, natives):
    """单行全位置：调用名序（左→右）+ `function F` 引用名序（consume-closure 同款）。"""
    calls, refs = [], []
    for m in EXPR_CALL_RE.finditer(ln):
        nm = m.group(1)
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
            for nm in calls:
                walk(nm, funcs, natives, path + [name], seen, out, depth + 1)
        return
    out.append(("unknown", name, "/".join(path + [name])))


def main():
    inst, natives_txt, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    lines = []

    def emit(s):
        lines.append(s)

    # ① 生效语料（consume-closure 同覆盖序）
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
    decl = {}
    for m in NATIVE_LINE_RE.finditer(texts["common.j"]):
        decl[m.group(1)] = "native %s takes%s" % (m.group(1), m.group(2).rstrip())
    funcs = {}
    for key in ("common.j", "blizzard.j", "war3map.j"):
        for k, v in parse_functions(texts[key]).items():
            funcs.setdefault(k, v)
    emit("common.j native 声明数=%d 编译单元函数总数=%d" % (len(natives), len(funcs)))

    # ② 动作体根核对（Trig_Melee_Initialization_Actions 的 call 序）
    emit("---- 动作体根核对 ----")
    body = funcs.get("Trig_Melee_Initialization_Actions", [])
    emit("动作体行数=%d" % len(body))
    root_calls = []
    for ln in body:
        s = ln.strip()
        if not s or s.startswith("//"):
            continue
        calls, _ = line_calls_and_refs(s, funcs, natives)
        root_calls.extend(calls)
    emit("动作体调用序=%s" % ",".join(root_calls))
    assert root_calls == MELEE_ROOTS, "动作体根与八链定名不一致：%s" % root_calls

    # ③ 逐根闭包 + union
    per_root = {}
    union = []
    for root in MELEE_ROOTS:
        out = []
        walk(root, funcs, natives, ["main", "Trig_Melee_Initialization_Actions"],
             set(), out, 0)
        per_root[root] = out
        union.extend(out)
    band = [(n, t) for k, n, t in union if k == "native"]
    emit("---- 逐根 native 计数 ----")
    for root in MELEE_ROOTS:
        seq = [(n, t) for k, n, t in per_root[root] if k == "native"]
        emit("ROOT %s 调用=%d 去重=%d" % (
            root, len(seq), len(set(n for n, _ in seq))))
    unk = [(n, t) for k, n, t in union if k in ("unknown", "cycle")]
    emit("union native 调用总次数=%d 去重数=%d（E-0245 §12 记账 272/71）" % (
        len(band), len(set(n for n, _ in band))))
    emit("未解析/环名数=%d" % len(unk))
    for n, t in unk:
        emit("UNK %s [%s]" % (n, t))

    # ④ E-0211 注册站点表对合
    sites = {}
    with open(natives_txt, "r", encoding="utf-8") as f:
        for ln in f:
            m = SITE_ROW_RE.match(ln)
            if m:
                sites.setdefault(m.group(2), []).append((m.group(1), m.group(3), m.group(4)))
    emit("e0211-natives.txt 站点行 unique 名数=%d" % len(sites))

    # ⑤ union 71 名契约底册（首现序）
    emit("---- union 71 名契约底册（首现序）----")
    seen_order = list(dict.fromkeys(n for n, _ in band))
    for name in seen_order:
        cnt = sum(1 for n, _ in band if n == name)
        paths = []
        for n, t in band:
            if n == name and t not in paths:
                paths.append(t)
        hit = sites.get(name)
        if hit:
            site, fn, sig = hit[0]
            extra = "" if len(hit) == 1 else " 站数=%d(双注册)" % len(hit)
            emit("N71 %s calls=%d fn=%s sig=%s%s" % (name, cnt, fn, sig, extra))
        else:
            emit("N71 %s calls=%d fn=MISS 注册表外" % (name, cnt))
        emit("  jass: %s" % decl.get(name, "?"))
        for t in paths[:4]:
            emit("  by: [%s]" % t)
        if len(paths) > 4:
            emit("  by: …+%d 路径省略" % (len(paths) - 4))

    # ⑥ 闭包 BJ 层函数体原文（契约表实参形状判读底册）
    emit("---- 闭包 BJ 层函数体原文 ----")
    for name in seen_order:
        for n, t in band:
            if n != name:
                continue
            for seg in t.split("/"):
                if seg in funcs and seg not in natives:
                    emit("== function %s ==" % seg)
                    for ln in funcs[seg]:
                        emit("| " + ln.rstrip())
            break

    open(out_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print("输出 %d 行 sha256=%s" % (len(lines), hashlib.sha256(
        open(out_path, "rb").read()).hexdigest()))


if __name__ == "__main__":
    main()
