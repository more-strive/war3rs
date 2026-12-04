# -*- coding: utf-8 -*-
"""E-0332 单位动画链·语料清点探针 v1（UANIM-EV，2026-12-05）

对象：testdata\\WarcraftIIIFrozenThrone 下四个 MPQ 与 Game.dll（sha256 逐跑断言＝在档基线）。只读盘面、零 REA job、零 War3.exe 启动／attach、零 crates\\ 触碰。

通道：probe_e0042_uidref.Mpq 解档 → 四档 (listfile) 并集取 Units\\**\\*.mdx，按覆盖序 War3Patch ＞ War3xLocal ＞ War3x ＞ war3 取首个实含该名的档
  → 本件结构化解析 MDX（线格式取 E-0235 各节体读体在档读法，以「每容器恰耗尽到 incl／分节 size」在全语料上校验）：
  顶层分节 [tag][size]；MTLS／GEOA／对象节皆无首计数字，容器逐个以 incl 定界到分节末；MTLS 材质＝[incl][priorityPlane][flags]＋LAYS{count, 层}；
  层／GEOA＝24 字节基段后接子块族；gen 对象（BONE／HELP 及 LITE／ATCH／PREM／PRE2／RIBB 的内核）＝[incl][name 80][objectId][parentId][flags]＋子块族，
  内核只认 KGSC／KGTR／KGRT 键轨，其余子块原版经 FUN_6f81e7f0 以长度域跳段（E-0235 消费事实⑦），本件不解读、遇即计未闭合；LITE／ATCH／PREM／PRE2／RIBB 在内核之外再套一层 incl，
  内核后依次为节专属定长域（44／264／284／171／52 字节，E-0235 刀7–刀11 体级直读）与节专属键轨族；BONE 尾双 u32 在内核 incl 之外；CAMS＝0x78 定长头＋四键轨族。
  键轨一律 [tag][count][lineType][globalSeqId]＋count×键，轨头无长度域（E-0235 键轨道模板、刀8 GEOA、E-0303 事实⑯ KMTA／KMTF）。
  每一容器须恰耗尽，否则计「未闭合」并逐件列出，不静默跳段。SEQS 132 字节/条、GLBS u32 时长同 E-0306b。
序列 id 集：按单位词表（E-0332 静态探针 wordtable_static 实读 64 词）以本件 Python 分词模型给出——名内以空白分词、大小写不敏感查表、遇首个表外词止
  （E-0306 事实⑲ 所记 FUN_6f18e410 形）；该模型对全语料的成立由 E-0332 仿真探针以真实媒体构造逐条对拍。候选匹配用 E-0306c 已对拍的
  参考模型 ref_match_ce0（FUN_6f182ce0）。
确定性：无时间戳；连续两次运行输出同 sha256。断言不过不写摘要。

用法: python -I probe_e0332_unitanim_corpus.py [--check] [--write]
"""
import collections
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0042_uidref import Mpq  # noqa: E402
import probe_e0332_unitanim_static as st  # noqa: E402
from probe_e0306c_screens_seq_emu import ref_match_ce0  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone"))
SUMMARY = os.path.join(HERE, "..", "summaries", "e0332-unitanim-corpus.txt")
MPQ_SHA = {
    "War3Patch.mpq": "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f",
    "War3xLocal.mpq": "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e",
    "War3x.mpq": "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
    "war3.mpq": "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c",
}
CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
PICKED = [r"Units\Human\Footman\Footman.mdx", r"Units\Human\HeroPaladin\HeroPaladin.mdx", r"Units\Human\Knight\Knight.mdx",
          r"Units\Human\HeroMountainKing\HeroMountainKing.mdx"]
NONE = 0xFFFFFFFF
# 键轨值域宽度（浮点个数；u32 值轨同占 4 字节记 1）。各族维度取 E-0235 在档读体（刀4／刀7–刀11）与 E-0303 事实⑯；本件只定界、不采样。
GEN_CORE = {b"KGSC": 3, b"KGTR": 3, b"KGRT": 4}                       # gen 内核三臂（E-0235 事实：子块无长度域）
LITE_DIM = {b"KLAI": 1, b"KLBI": 1, b"KLAC": 3, b"KLBC": 3, b"KLAS": 1, b"KLAE": 1, b"KLAV": 1}
ATCH_DIM = {b"KATV": 1}
PREM_DIM = {b"KPLN": 1, b"KPEE": 1, b"KPEG": 1, b"KPEL": 1, b"KPES": 1, b"KPLT": 1, b"KPEV": 1}
PRE2_DIM = {b"KP2S": 1, b"KP2R": 1, b"KP2L": 1, b"KP2G": 1, b"KP2E": 1, b"KP2N": 1, b"KP2W": 1, b"KP2V": 1}
RIBB_DIM = {b"KRCO": 3, b"KRHA": 1, b"KRHB": 1, b"KRAL": 1, b"KRVS": 1, b"KRTX": 1}
CAMS_DIM = {b"KCTR": 3, b"KTTR": 3, b"KCRL": 1, b"KCVS": 1}
GEOA_DIM = {b"KGAC": 3, b"KGAO": 1}
LAYER_DIM = {b"KMTA": 1, b"KMTF": 1}                                    # E-0303 事实⑯：KMTA／KMTF＝通用键轨模板（dim1；KMTF 值为 u32 纹理号位型）
# 外层 incl 内、gen 内核之后的节专属定长域字节数（E-0235 刀7／刀9／刀10／刀11）
NESTED = {b"LITE": (44, LITE_DIM), b"ATCH": (264, ATCH_DIM), b"PREM": (284, PREM_DIM), b"PRE2": (171, PRE2_DIM), b"RIBB": (52, RIBB_DIM)}
SKIP_TAGS = {b"VERS", b"MODL", b"TEXS", b"TXAN", b"GEOS", b"PIVT", b"EVTS", b"CLID"}
SPLIT = re.compile(r"[ \t\r\n\",;]+")
OUT, COUNT = [], [0, 0]
HIST = collections.Counter()            # (类别, 键) → 计数；跑一遍累加


def say(line=""):
    OUT.append(line)


def check(ok, what):
    COUNT[0 if ok else 1] += 1
    say("[%s] %s" % ("PASS" if ok else "FAIL", what))
    return ok


class Reader:
    def __init__(self, d):
        self.d, self.p, self.ver = d, 0, None

    def raw(self, n):
        if n < 0 or self.p + n > len(self.d):
            raise ValueError("越界读 %d@%d（长 %d）" % (n, self.p, len(self.d)))
        b = self.d[self.p:self.p + n]
        self.p += n
        return b

    def u32(self):
        return struct.unpack("<I", self.raw(4))[0]

    def tag(self):
        return self.raw(4)


def key_track(r, dim, sec, ctx, tag, tracks):
    """键轨：[count][lineType][globalSeqId]＋count×{time i32, dim×f32[, inTan dim×f32, outTan dim×f32（线型>1）]}。"""
    count, lt, gseq = r.u32(), r.u32(), r.u32()
    if lt > 3 or count > 1000000 or (gseq != NONE and gseq > 4096):
        raise ValueError("%s %s 轨头异常 count=%d lt=%d gseq=0x%x" % (ctx, tag.decode(), count, lt, gseq))
    step = 4 + 4 * dim * (3 if lt > 1 else 1)
    first = last = None
    for _ in range(count):
        t = struct.unpack("<i", r.raw(4))[0]
        r.raw(step - 4)
        first = t if first is None else first
        last = t
    tracks.append((sec, ctx, tag.decode(), lt, gseq, count, first, last))
    if count == 0:
        HIST["零键轨", (sec, tag.decode())] += 1


def sub_blocks(r, end, dims, sec, ctx, tracks):
    """r.p 到 end 的子块族：全部须为 dims 内键轨且恰耗尽。"""
    if end > len(r.d) or end < r.p:
        raise ValueError("%s incl 越界（界 %d／文件长 %d）" % (ctx, end, len(r.d)))
    while r.p < end:
        t = r.tag()
        if t in dims:
            key_track(r, dims[t], sec, ctx, t, tracks)
        else:
            raise ValueError("%s 未知子块 %r@%d" % (ctx, t, r.p - 4))
    if r.p != end:
        raise ValueError("%s 子块族越过 incl（读至 %d／界 %d）" % (ctx, r.p, end))


def gen_core(r, sec, ctx, tracks):
    """gen 内核：[incl][name 80][objectId][parentId][flags]＋子块族到 incl 耗尽（E-0235 共享读体 FUN_6f81d7b0）。
    子块＝KGSC／KGTR／KGRT 键轨（E-0235：子块无长度域）；其余子块原版经 FUN_6f81e7f0 跳段，本件不解读、遇即报错（计未闭合）。"""
    incl = r.u32()
    end = r.p - 4 + incl
    name = r.raw(80).split(b"\0", 1)[0].decode("latin-1")
    r.raw(12)
    c = ctx + " %r" % name
    if end > len(r.d) or end < r.p:
        raise ValueError("%s gen 内核 incl 越界（界 %d）" % (c, end))
    while r.p < end:
        t0 = r.p
        t = r.tag()
        if t in GEN_CORE:
            key_track(r, GEN_CORE[t], sec, c, t, tracks)
            continue
        raise ValueError("%s gen 内核内未列子块 %r@%d（原版经 FUN_6f81e7f0 跳段，本件不解读）" % (c, t, t0))
    return name


def parse_mdx(data):
    r = Reader(data)
    if r.raw(4) != b"MDLX":
        raise ValueError("魔数非 MDLX")
    secs, tracks, nodes, seqs, glbs = [], [], [], None, None
    while r.p < len(r.d):
        sec = r.tag()
        size = r.u32()
        end = r.p + size
        sd = sec.decode("latin-1")
        if end > len(r.d):
            raise ValueError("%s 分节 size 越界" % sd)
        idx = -1
        if sec == b"VERS":
            r.ver = r.u32()
            r.p = end
        elif sec == b"SEQS":
            if size % 132:
                raise ValueError("SEQS 长度 %d 非 132 倍数" % size)
            seqs = []
            for _ in range(size // 132):
                s = r.raw(132)
                st_, en, mv, nl = struct.unpack_from("<4I", s, 80)
                rar, = struct.unpack_from("<f", s, 96)
                sp, = struct.unpack_from("<I", s, 100)
                seqs.append({"name": s[:80].split(b"\0", 1)[0].decode("latin-1"), "start": st_, "end": en, "move": mv, "non_loop": nl,
                             "rarity": rar, "sync": sp})
        elif sec == b"GLBS":
            if size % 4:
                raise ValueError("GLBS 长度 %d 非 4 倍数" % size)
            glbs = [r.u32() for _ in range(size // 4)]
        elif sec == b"MTLS":
            while r.p < end:                                # E-0235：材质＝[incl][priorityPlane][flags]＋LAYS{count, 层}
                idx += 1
                incl = r.u32()
                end_m = r.p - 4 + incl
                r.raw(8)
                if r.tag() != b"LAYS":
                    raise ValueError("MTLS[%d] 缺 LAYS 块" % idx)
                for layer in range(r.u32()):
                    lincl = r.u32()
                    end_l = r.p - 4 + lincl
                    r.raw(24)
                    sub_blocks(r, end_l, LAYER_DIM, sd, "MTLS[%d].层[%d]" % (idx, layer), tracks)
                if r.p != end_m:
                    raise ValueError("MTLS[%d] 未恰耗尽（读至 %d／界 %d）" % (idx, r.p, end_m))
        elif sec == b"GEOA":
            while r.p < end:                                # E-0235 刀8：无 gen 核
                idx += 1
                incl = r.u32()
                end_g = r.p - 4 + incl
                r.raw(24)
                sub_blocks(r, end_g, GEOA_DIM, sd, "GEOA[%d]" % idx, tracks)
        elif sec in (b"BONE", b"HELP"):
            while r.p < end:
                idx += 1
                nodes.append(gen_core(r, sd, "%s[%d]" % (sd, idx), tracks))
                if sec == b"BONE":
                    r.raw(8)                                # 尾双 u32 在内核 incl 之外（E-0235 刀4）
        elif sec in NESTED:
            tail, dims = NESTED[sec]
            while r.p < end:                                # 外层 incl → gen 内核 → 节专属定长域 → 节专属键轨族
                idx += 1
                incl = r.u32()
                end_o = r.p - 4 + incl
                c = "%s[%d]" % (sd, idx)
                nodes.append(gen_core(r, sd, c, tracks))
                r.raw(tail)
                sub_blocks(r, end_o, dims, sd, c, tracks)
        elif sec == b"CAMS":
            while r.p < end:                                # E-0235 刀5：定长头 0x78＋四键轨族
                idx += 1
                incl = r.u32()
                end_c = r.p - 4 + incl
                name = r.raw(80).split(b"\0", 1)[0].decode("latin-1")
                r.raw(36)
                sub_blocks(r, end_c, CAMS_DIM, sd, "CAMS[%d] %r" % (idx, name), tracks)
        elif sec in SKIP_TAGS:
            r.p = end
        else:
            raise ValueError("未列顶层分节 %r（长 %d）" % (sec, size))
        if r.p != end:
            raise ValueError("%s 分节未恰耗尽（读至 %d／界 %d）" % (sd, r.p, end))
        secs.append(sd)
    if r.p != len(r.d):
        raise ValueError("文件尾残 %d 字节" % (len(r.d) - r.p))
    if r.ver is None or seqs is None:
        raise ValueError("缺 VERS 或 SEQS")
    return r.ver, seqs, glbs or [], tracks, secs, nodes


class Mdl:
    """结构化解析一件 MDX；未闭合件保留异常文本。"""

    def __init__(self, data):
        self.ok, self.err = True, ""
        try:
            self.ver, self.seqs, self.glbs, self.tracks, self.secs, self.nodes = parse_mdx(data)
        except (ValueError, struct.error) as ex:
            self.ok, self.err = False, str(ex)


def name_ids(name, table):
    """序列名 → id 列表（分词模型；E-0332 仿真探针对拍真实媒体构造）。"""
    out = []
    for tok in SPLIT.split(name):
        if not tok:
            continue
        if tok.lower() not in table:
            break
        out.append(table[tok.lower()])
    return out


def load_units(mpqs):
    """四档 (listfile) 并集中的 Units\\**\\*.mdx（名归一小写）→ 生效档＝覆盖序内首个实含该名者。"""
    files = {}
    for a in CHAIN:
        for ln in mpqs[a].read("(listfile)").decode("latin-1").splitlines():
            ln = ln.strip()
            if ln.lower().startswith("units\\") and ln.lower().endswith(".mdx"):
                files.setdefault(ln.lower(), None)
    for n in files:
        files[n] = next(a for a in CHAIN if mpqs[a].find(n) is not None)
    return files


def main(argv):
    say("E-0332 单位动画链·语料清点探针 v1（UANIM-EV，2026-12-05）")
    say("通道：probe_e0042_uidref.Mpq 解档＋本件 MDX 结构化解析（线格式取 E-0235 节体读体；全容器恰耗尽校验）；零 REA job、零 War3.exe 启动")
    game = os.path.join(ROOT, "Game.dll")
    gsha = hashlib.sha256(open(game, "rb").read()).hexdigest()
    check(gsha == st.GAME_SHA, "C0 Game.dll sha256=%s…（基准）" % gsha[:16])
    b = st.Bin(game)
    raw, ncall, ret = st.wordtable_static(b)
    pairs = [(b.cstr(va), i & 0xFFFFFFFF, site) for i, va, site in raw]     # (词, id, 登记站)
    check(len(pairs) == 64, "C0 单位词表：登记体 FUN_6f6a6f50 内 %d 次登记、止于 0x%08x（静态探针 wordtable_static 同读）" % (ncall, ret))
    table = {w.lower(): i for w, i, _site in pairs}
    by_id = {i: w for w, i, _site in pairs}
    for a in CHAIN:
        sha = hashlib.sha256(open(os.path.join(ROOT, a), "rb").read()).hexdigest()
        check(sha == MPQ_SHA[a], "C1 %s sha256=%s…（在档基线）" % (a, sha[:16]))
    mpqs = {a: Mpq(os.path.join(ROOT, a)) for a in CHAIN}
    files = load_units(mpqs)
    names = sorted(files)
    per = collections.Counter(files.values())
    say("C2 Units\\**\\*.mdx 生效件 %d（四档 (listfile) 并集；生效档＝覆盖序 War3Patch ＞ War3xLocal ＞ War3x ＞ war3 内首个实含者）：%s" % (
        len(names), "，".join("%s=%d" % (a, per[a]) for a in CHAIN)))
    check(len(names) == sum(per.values()), "C2 逐档计数之和＝生效件数 %d" % len(names))
    models, bad = {}, []
    for n in names:
        data = mpqs[files[n]].read(n)
        if data is None:
            bad.append((n, "解档失败"))
            continue
        md = Mdl(data)
        md.arch, md.sha, md.size = files[n], hashlib.sha256(data).hexdigest(), len(data)
        models[n] = md
        if not md.ok:
            bad.append((n, md.err))
    check(not bad and len(models) == len(names), "C3 结构化解析闭合：%d/%d 件全部恰耗尽（未闭合 %d 件%s）" % (len(models) - len(bad), len(names), len(bad),
                                                           "" if not bad else "：" + "；".join("%s=%s" % x for x in bad[:20])))
    okm = [n for n in names if n in models and models[n].ok]
    vers = collections.Counter(models[n].ver for n in okm)
    check(set(vers) == {800}, "C4 版本直方图：%s" % "，".join("v%d=%d" % kv for kv in sorted(vers.items())))
    portrait = [n for n in okm if "\\portrait\\" in n or n.endswith("_portrait.mdx")]
    say("C4 生效件中路径含 \\portrait\\ 或名尾 _portrait.mdx 者 %d 件、其余 %d 件" % (len(portrait), len(okm) - len(portrait)))

    # ── 分节与轨族直方图 ──
    sech = collections.Counter()
    fam = collections.Counter()
    ntr = 0
    for n in okm:
        sech.update(set(models[n].secs))
        ntr += len(models[n].tracks)
        fam.update((t[0], t[2]) for t in models[n].tracks)
    say("C5 顶层分节直方图（出现件数）：%s" % "，".join("%s=%d" % kv for kv in sorted(sech.items())))
    say("C5 轨族直方图（分节·子块→条数）：%s" % "，".join("%s·%s=%d" % (k[0], k[1], v) for k, v in sorted(fam.items())))
    check(sum(fam.values()) == ntr, "C5 轨族直方图之和＝轨总数 %d" % ntr)
    zero = {k: v for (cat, k), v in HIST.items() if cat == "零键轨"}
    core = collections.Counter((t[0], t[2]) for n in okm for t in models[n].tracks if t[2].encode("latin-1") in GEN_CORE)
    say("C5 gen 内核子块族（BONE／HELP 及 LITE／ATCH／PREM／PRE2／RIBB 内核，分节·子块→条数）：%s" % (
        "，".join("%s·%s=%d" % (k[0], k[1], v) for k, v in sorted(core.items()))))
    check(not bad and sum(core.values()) == sum(1 for n in okm for t in models[n].tracks if t[2] in ("KGSC", "KGTR", "KGRT")),
          "C5 gen 内核内无未列子块（严格解析器遇即计未闭合；C3 闭合 %d/%d）；gen 内核三臂轨 %d 条不出现在无内核分节" % (len(models) - len(bad), len(names), sum(core.values())))
    say("C5 键数为 0 的轨（分节·子块→条数）：%s" % ("；".join("%s·%s=%d" % (k[0], k[1], v) for k, v in sorted(zero.items())) or "无"))

    # ── SEQS ──
    nseq = nnon = nrar = nsync = nzero = nneg = 0
    nameh = collections.Counter()
    rarh = collections.Counter()
    for n in okm:
        for s in models[n].seqs:
            nseq += 1
            nnon += 1 if s["non_loop"] & 1 else 0
            nrar += 1 if s["rarity"] != 0 else 0
            nsync += 1 if s["sync"] else 0
            nzero += 1 if s["end"] == s["start"] else 0
            nneg += 1 if s["end"] < s["start"] else 0
            nameh[s["name"]] += 1
            if s["rarity"] != 0:
                rarh[(s["name"], s["rarity"])] += 1
    say("C6 序列 %d 条：nonLooping（+0x54 u32 位 0）置位 %d、未置 %d；rarity≠0 共 %d 条；syncPoint≠0 共 %d 条；end==start %d 条；end<start %d 条" % (
        nseq, nnon, nseq - nnon, nrar, nsync, nzero, nneg))
    say("C6 rarity≠0 的（序列名, rarity）前 24：%s" % "，".join("%r×%g=%d" % (k[0], k[1], v) for k, v in sorted(rarh.items(), key=lambda kv: (-kv[1], kv[0]))[:24]))
    say("C6 序列名直方图前 40：%s" % "，".join("%r=%d" % kv for kv in sorted(nameh.items(), key=lambda kv: (-kv[1], kv[0]))[:40]))
    say("C6 不同序列名 %d 个" % len(nameh))
    check(nseq == sum(len(models[n].seqs) for n in okm) and nseq == sum(nameh.values()), "C6 序列计数三法一致")

    # ── 序列 id 集（分词模型）与请求覆盖 ──
    idsets = {}
    unknown = collections.Counter()
    empty = full = 0
    for n in okm:
        rows = []
        for s in models[n].seqs:
            ids = name_ids(s["name"], table)
            toks = [t for t in SPLIT.split(s["name"]) if t]
            stop = next((t for t in toks if t.lower() not in table), None)
            if stop:
                unknown[stop] += 1
            else:
                full += 1
            empty += not ids
            rows.append((sorted(ids), s))
        idsets[n] = rows
    say("C7 序列 id 集（分词模型）：全词入表 %d 条、遇表外词止 %d 条（表外词前 24：%s）；空集 %d 条" % (
        full, sum(unknown.values()), "，".join("%r=%d" % kv for kv in sorted(unknown.items(), key=lambda kv: (-kv[1], kv[0]))[:24]), empty))
    check(full + sum(unknown.values()) == nseq, "C7 序列二分（全词入表／遇表外词止）之和＝序列数 %d" % nseq)
    prim = (0, 1, 2, 3, 4, 5, 6, 7, 9)
    base = {n: {p: ref_match_ce0([r[0] for r in idsets[n]], [p], 0) for p in prim} for n in okm}
    for p in prim:
        c0 = sum(1 for n in okm if not base[n][p])
        c1 = sum(1 for n in okm if len(base[n][p]) == 1)
        c2 = sum(1 for n in okm if len(base[n][p]) >= 2)
        check(c0 + c1 + c2 == len(okm), "C8 请求 {%s}（id %d，exact=0）：零候选 %d 件／单候选 %d 件／多候选 %d 件（参考模型 ref_match_ce0）" % (by_id[p], p, c0, c1, c2))
    prop = []
    for p in prim:
        for q in sorted(i for i in by_id if i != 0x80000000 and i != p):
            k = sum(1 for n in okm if ref_match_ce0([r[0] for r in idsets[n]], [p, q], 0) != base[n][p])
            if k:
                prop.append((by_id[p], by_id[q], k))
    say("C8 加一个属性词后候选集改变的（主词+属性词→件数）：%s" % "，".join("%s+%s=%d" % x for x in prop))
    alts = collections.Counter()
    for n in okm:
        for ids, _s in idsets[n]:
            if len(ids) > 1:
                alts[tuple(by_id[i] for i in ids)] += 1
    say("C8 多词 id 集（按词）直方图：%s" % "，".join("%s=%d" % (" ".join(k), v) for k, v in sorted(alts.items(), key=lambda kv: (-kv[1], kv[0]))[:40]))

    # ── 全局轨 ──
    glob = []
    for n in okm:
        for sec, ctx, tag, lt, gq, cnt, first, last in models[n].tracks:
            if gq != NONE:
                glob.append((n, sec, ctx, tag, gq, cnt, first, last, lt, models[n].glbs[gq] if gq < len(models[n].glbs) else None))
    badg = [g for g in glob if g[9] is None]
    check(not badg, "C9 全局轨 %d 条（含于 %d 件）：全局号全部 < GLBS 条数（越界 %d）" % (len(glob), len({g[0] for g in glob}), len(badg)))
    bysec = collections.Counter((g[1], g[3]) for g in glob)
    say("C9 全局轨按（分节, 子块）：%s" % "，".join("%s·%s=%d" % (k[0], k[1], v) for k, v in sorted(bysec.items())))
    fz = [g for g in glob if g[6] not in (0, None)]
    fzm = sorted({g[0] for g in fz})
    say("C9 首键时刻≠0 的全局轨 %d 条、涉 %d 件（路径含 \\portrait\\ 或名尾 _portrait 的 %d 件、其余 %d 件）；对照：全局轨 %d／全轨 %d" % (
        len(fz), len(fzm), sum(1 for n in fzm if n in portrait), sum(1 for n in fzm if n not in portrait), len(glob), ntr))
    say("C9 首键≠0 全局轨细分：首键≥全局序列时长 %d 条；末键≥时长 %d 条；首键<0 %d 条；单键轨 %d 条" % (
        sum(1 for g in fz if g[6] >= g[9]), sum(1 for g in fz if g[7] >= g[9]), sum(1 for g in fz if g[6] < 0), sum(1 for g in fz if g[5] == 1)))
    say("C9 首键≠0 全局轨（件 | 分节 对象 | 子块 | 全局号 | 键数 | 首键 | 末键 | 线型 | 时长）前 60：")
    for g in sorted(fz, key=lambda g: (g[0], g[1], g[2], g[3], g[4]))[:60]:
        say("    %s | %s %s | %s | g=%d | n=%d | t0=%d | t1=%d | lt=%d | dur=%s" % (g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], g[8], g[9]))
    check(len(fz) == sum(1 for g in glob if g[6] not in (0, None)) and len(glob) == sum(bysec.values()), "C9 首键≠0 计数与清单一致")
    gz = [(n, i) for n in okm for i, d in enumerate(models[n].glbs) if d == 0]
    say("C9 GLBS 条目共 %d 条，其中时长 0 的 %d 条、涉 %d 件；首键≠0 全局轨按时长分：时长 0 的 %d 条／时长>0 的 %d 条；键数≠1 的 %d 条；首键<时长 %d 条" % (
        sum(len(models[n].glbs) for n in okm), len(gz), len({n for n, _ in gz}),
        sum(1 for g in fz if g[9] == 0), sum(1 for g in fz if g[9] > 0), sum(1 for g in fz if g[5] != 1), sum(1 for g in fz if g[6] < g[9])))
    cov = collections.Counter()
    nfz = 0
    for n in okm:
        md = models[n]
        for sec, ctx, tag, lt, gq, cnt, first, last in md.tracks:
            if gq != NONE:
                continue
            nfz += first not in (0, None)
            for s in md.seqs:
                k = "段内有键" if (first <= s["end"] and last >= s["start"]) else ("首键晚于段末" if first > s["end"] else "末键早于段始")
                cov[k] += 1
    say("C9 非全局轨 %d 条中首键时刻≠0 的 %d 条；（非全局轨×序列）%d 对的键覆盖：%s" % (
        ntr - len(glob), nfz, sum(cov.values()), "，".join("%s=%d" % kv for kv in sorted(cov.items()))))
    check(sum(cov.values()) == sum(1 for n in okm for t in models[n].tracks if t[4] == NONE for _s in models[n].seqs),
          "C9 （非全局轨×序列）对数＝逐模型 Σ（非全局轨数×序列数）")

    # ── 选定模型 ──
    for n in PICKED:
        key = next((k for k in names if k.lower() == n.lower()), None)
        if key is None or key not in okm:
            check(False, "C10 %s 不在生效集或未闭合" % n)
            continue
        md = models[key]
        say("C10 %s：%s 内 %s，sha256=%s，%d 字节，v%d，分节 %s" % (n, md.arch, key, md.sha, md.size, md.ver, " ".join(md.secs)))
        for i, (ids, s) in enumerate(idsets[key]):
            say("      SEQS[%2d] %-36r [%d,%d] len=%d nonLooping=%d rarity=%g sync=%d ids={%s}" % (
                i, s["name"], s["start"], s["end"], s["end"] - s["start"], s["non_loop"], s["rarity"], s["sync"], ",".join(by_id[x] for x in ids)))
        say("      GLBS=%s" % md.glbs)
        g = [t for t in md.tracks if t[4] != NONE]
        say("      全局轨 %d：%s" % (len(g), "；".join("%s %s %s g=%d n=%d t0=%d t1=%d lt=%d" % (t[0], t[1], t[2], t[4], t[5], t[6], t[7], t[3]) for t in g[:40])))
        check(True, "C10 %s 登记（%s，sha256=%s）" % (n, md.arch, md.sha))
    say("")
    say("断言 %d/%d" % (COUNT[0], COUNT[0] + COUNT[1]))
    text = "\n".join(OUT) + "\n"
    if "--check" in argv:
        old = open(SUMMARY, "rb").read() if os.path.exists(SUMMARY) else b""
        ok = old == text.encode("utf-8")
        print("CHECK %s evidence/summaries/e0332-unitanim-corpus.txt" % ("OK" if ok else "MISMATCH"))
        return 0 if ok else 1
    sys.stdout.write(text)
    if "--write" in argv:
        if COUNT[1]:
            print("REFUSE：%d 条 FAIL，不写摘要" % COUNT[1])
            return 1
        with open(SUMMARY, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("WROTE evidence/summaries/e0332-unitanim-corpus.txt sha256=%s" % hashlib.sha256(text.encode("utf-8")).hexdigest())
    return 1 if COUNT[1] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
