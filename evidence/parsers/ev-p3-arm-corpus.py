# -*- coding: utf-8 -*-
# ev-p3-arm-corpus.py — E-0269 melee 正常初始化链语料探针（零桥，纯原版文件读）
# 目的：①三 melee 图 war3map.j 接线钉值（main 尾序/InitTrig_Melee_Initialization/
#       RunInitializationTriggers 体）；②八根全闭包（function 引用边内联+全位置）×
#       E-0253 71 名底册 diff=闭包外 native 精确清单（U-B4 记账裁决）；③Lost Temple
#       main 内 NewSoundEnvironment 调用位次（停点定位）。
# 复用：ev-p2-initbase_scripts.py（Arch/CHAIN/parse_functions/parse_natives/EXPR_CALL_RE）。
# 用法: python -I ev-p3-arm-corpus.py <安装目录> <71名底册文件(docs/evidence/e0253.md)> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, importlib.util, os, re, struct, sys, tempfile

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

MELEE_MAPS = [
    ("(2)BootyBay.w3m", "war3.mpq", "booty"),
    ("(2)PlunderIsle.w3m", "war3.mpq", "plunder"),
    ("(4)LostTemple.w3m", "War3x.mpq", "temple"),
]
ROOTS = ["Trig_Melee_Initialization_Actions"]


def extract_map_j(inst, archive_name, container):
    """容器 MPQ → .w3m 字节 → HM3W 头后 MPQ 偏移 → war3map.j。"""
    a = Arch(os.path.join(inst, container), 0)
    blob = a.read(archive_name.encode())
    a.close()
    assert blob is not None, f"{container}:{archive_name} 提取失败"
    off = blob.find(b"MPQ\x1a")
    assert off >= 0 and off < 0x1000, f"{archive_name} MPQ 偏移异常 {off}"
    fd, tmp = tempfile.mkstemp(suffix=".w3m")
    os.close(fd)
    with open(tmp, "wb") as f:
        f.write(blob)
    m = Arch(tmp, off)
    j = m.read(b"war3map.j")
    m.close()
    os.unlink(tmp)
    assert j is not None, f"{archive_name} war3map.j 提取失败"
    return blob, off, j


def walk(name, funcs, natives, path, seen, out, depth):
    if name in natives:
        out.append((name, "/".join(path + [name])))
        return
    if name in funcs:
        if name in seen or depth > 32:
            out.append(("#cycle:" + name, "/".join(path + [name])))
            return
        seen = seen | {name}
        for ln in funcs[name]:
            s = ln.strip()
            if not s or s.startswith("//"):
                continue
            for m in EXPR_CALL_RE.finditer(s):
                walk(m.group(1), funcs, natives, path + [name], seen, out, depth + 1)
            for m in FUNC_REF_RE.finditer(s):
                f = m.group(1)
                if f in funcs:
                    walk(f, funcs, natives, path + [name + "&fnref"], seen, out, depth + 1)
        return
    out.append(("#unknown:" + name, "/".join(path + [name])))


def body_of(funcs, name):
    return "\n".join(funcs.get(name, ["<缺函数 %s>" % name]))


def main():
    inst, e0253_md, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    lines = []

    def emit(s):
        lines.append(s)

    # 生效 common.j/blizzard.j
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
            hit[0], target.decode(), len(hit[1]), hashlib.sha256(hit[1]).hexdigest()))

    natives = parse_natives(texts["common.j"])
    emit("common.j native 声明数=%d" % len(natives))

    # 三图语料
    map_texts, map_meta = {}, {}
    for archive_name, container, tag in MELEE_MAPS:
        blob, off, j = extract_map_j(inst, archive_name, container)
        map_texts[tag] = j.decode("utf-8", errors="replace")
        map_meta[tag] = (archive_name, container, len(blob), off, len(j))
        emit("map=%s container=%s size=%d mpq_off=0x%x war3map.j=%dB sha256=%s" % (
            archive_name, container, len(blob), off, len(j), hashlib.sha256(j).hexdigest()))

    # ① 接线钉值（三图）
    for tag in ("booty", "plunder", "temple"):
        funcs = parse_functions(map_texts[tag])
        emit("---- [%s] main 体 ----" % tag)
        for ln in funcs.get("main", ["<缺 main>"]):
            emit("|" + ln)
        emit("---- [%s] InitTrig_Melee_Initialization ----" % tag)
        for ln in funcs.get("InitTrig_Melee_Initialization",
                            ["<缺 InitTrig_Melee_Initialization>"]):
            emit("|" + ln)
        emit("---- [%s] RunInitializationTriggers ----" % tag)
        for ln in funcs.get("RunInitializationTriggers",
                            ["<缺 RunInitializationTriggers(war3map.j 侧)>"]):
            emit("|" + ln)

    # ConditionalTriggerExecute 定义（common.j 侧）
    cf = parse_functions(texts["common.j"])
    emit("---- common.j ConditionalTriggerExecute ----")
    for ln in cf.get("ConditionalTriggerExecute", ["<缺>"]):
        emit("|" + ln)

    # ② 八根全闭包 × 71 名底册 diff（booty 语料=melee71 同源）
    bf = parse_functions(map_texts["booty"])
    funcs_all = {}
    for src in (map_texts["booty"], texts["blizzard.j"], texts["common.j"]):
        for k, v in parse_functions(src).items():
            funcs_all.setdefault(k, v)
    out = []
    for r in ROOTS:
        walk(r, funcs_all, natives, [], frozenset(), out, 0)
    native_seq = [n for n, _ in out if not n.startswith("#")]
    unique = []
    for n in native_seq:
        if n not in unique:
            unique.append(n)
    md = open(e0253_md, encoding="utf-8").read()
    names71 = set(re.findall(r"\| \d+ \| ([A-Za-z]+) \| 0x", md))
    extra = [n for n in unique if n not in names71]
    emit("---- 八根全闭包（function 引用边内联+全位置） ----")
    emit("native 调用总次数=%d 去重数=%d（E-0253 71 名底册=70 行解析）" % (
        len(native_seq), len(unique)))
    emit("71 名之外去重名=%d：" % len(extra))
    for n in extra:
        emit("  EXTRA %s" % n)
    emit("环/未知=%d" % len([1 for n, _ in out if n.startswith("#")]))

    # ③ LT main 内 NewSoundEnvironment 位次
    tf = parse_functions(map_texts["temple"])
    mainln = [ln.strip() for ln in tf.get("main", []) if ln.strip().startswith("call ")]
    for i, ln in enumerate(mainln):
        if "NewSoundEnvironment" in ln:
            emit("---- LT main call 序（停点定位） ----")
            for j in range(max(0, i - 3), min(len(mainln), i + 4)):
                mark = " <-- 停点" if j == i else ""
                emit("  call[%d] %s%s" % (j, mainln[j], mark))
            break
    else:
        emit("LT main 无 NewSoundEnvironment 调用（勘误候选面复核）")

    text = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("sha256=%s lines=%d" % (hashlib.sha256(text.encode()).hexdigest(), len(lines)))


if __name__ == "__main__":
    main()
