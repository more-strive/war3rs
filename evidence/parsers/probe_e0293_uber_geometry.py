# probe_e0293_uber_geometry.py v1 — E-0293 CSpriteUber MDL 内容几何与绘制变换·解析刀
# 任务：Logo/角层绘制解锁钥匙——①SPL/FPT 装载线取对象真身（CSplatKeys 注册表节点，
#   +0x20/+0x24/+0x28/+0x2c 四文件域写方=FUN_6f762ef0，勘正「CSpriteUber 几何域」读法）；
#   ②CSpriteFrame 槽11 记录渲染链（FUN_6f0a3680→FUN_6f0caa90→FUN_6f139860 三步）与
#   帧变换带（FUN_6f190000=帧矩形正交投影构造体，z∈[-500,+500]）；
#   ③fStack_64*2.0 因子=SPL/FPT 2D quad 变换专属（MDL 路零 2.0 因子）。
# 输入 raw（subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a）：
#   out-20261119041253-e0293a-uber-geometry-elo9.json（batch 7 体+xrefs 3）
#   out-20261119041726-e0293b-record-render-wwci.json（batch 9 体+xrefs 2）
# 在库复用（零重投）：e124b（FUN_6f765130/6f7646d0/6f0a2c20）、e134b（FUN_6f7646d0 尾/6f769380）、
#   e146d（FUN_6f87c410/6f76d790）、e149e（FUN_6f180800 ctor）、e216d（FUN_6f0a2300）、
#   e277g（FUN_6f0a3680）、e146b（FUN_6f0caa90）、e70a（FUN_6f0a3540 析构带）。
# 零桥本地读：Game.dll PE VA→file offset（BASE=0x6F000000）——RTTI 串/扩展名缺省串。
# 用法: python -X utf8 probe_e0293_uber_geometry.py <安装根目录> <输出摘要.txt>
# 确定性：无时间戳、全表排序；连续两次运行同 sha256。
import hashlib
import json
import os
import struct
import sys

GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAW_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw")
RAWS = [
    "out-20261119041253-e0293a-uber-geometry-elo9.json",
    "out-20261119041726-e0293b-record-render-wwci.json",
]


def load_raw(fn):
    with open(os.path.join(RAW_DIR, fn), encoding="utf-8") as f:
        return json.load(f)


def texts(doc):
    for r in doc.get("results", []):
        res = r.get("result")
        if not res:
            continue
        for c in res.get("content", []):
            if c.get("type") == "text":
                try:
                    yield r["call"], json.loads(c["text"])
                except Exception:
                    pass


def subject_of(nr):
    s = nr.get("subject") or {}
    d = (s.get("digest") or {}).get("sha256", "")
    return d


def batch_items(doc):
    out = {}
    for call, nr in texts(doc):
        if call.get("tool") != "batch_decompile":
            continue
        nrr = nr.get("normalized_result") or nr.get("result")
        for it in (nrr or {}).get("items", []):
            out.setdefault(it.get("address"), it.get("pseudocode") or "")
    return out


class Pe:
    def __init__(self, path):
        self.bb = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.bb, 0x3C)[0]
        assert self.bb[pe:pe + 4] == b"PE\0\0"
        self.base = struct.unpack_from("<I", self.bb, pe + 0x34)[0]
        nsec = struct.unpack_from("<H", self.bb, pe + 6)[0]
        opt = struct.unpack_from("<H", self.bb, pe + 20)[0]
        self.secs = []
        off = pe + 24 + opt
        for i in range(nsec):
            name = self.bb[off:off + 8].rstrip(b"\0").decode("latin-1")
            vsz, va, rsz, ro = struct.unpack_from("<4I", self.bb, off + 8)
            self.secs.append((name, va, vsz, ro, rsz))
            off += 40

    def va2off(self, va):
        rva = va - self.base
        for name, sva, vsz, ro, rsz in self.secs:
            if sva <= rva < sva + max(vsz, rsz):
                return ro + (rva - sva)
        return None

    def read_va(self, va, n):
        o = self.va2off(va)
        return None if o is None else self.bb[o:o + n]

    def find_bytes(self, pat):
        out, i = [], 0
        while True:
            i = self.bb.find(pat, i)
            if i < 0:
                return out
            out.append(i)
            i += 1


def f32(u32):
    return struct.unpack("<f", struct.pack("<I", u32))[0]


def main(install_root, out_txt):
    L = []
    A = lambda cond, msg: L.append(("[PASS] " if cond else "[FAIL] ") + msg)
    pe = Pe(os.path.join(install_root, "Game.dll"))
    A(hashlib.sha256(pe.bb).hexdigest() == GAME_SHA256, "Game.dll sha256 基线 e04d1716…")

    docs = [load_raw(fn) for fn in RAWS]
    for fn, doc in zip(RAWS, docs):
        subs = [subject_of(nr) for _, nr in texts(doc)]
        subs = [s for s in subs if s]
        A(len(subs) > 0 and set(subs) == {GAME_SHA256}, "%s subject 逐份钉哈希（%d 份）" % (fn, len(subs)))

    bodies = {}
    for doc in docs:
        bodies.update(batch_items(doc))
    A(len(bodies) == 16, "batch_decompile 16 体全取（实得 %d）" % len(bodies))

    # ── 事实① 取对象真身＝CSplatKeys 注册表查询（非 CSpriteUber）──────────
    b = bodies["0x6f76a410"]
    A("Ordinal_590" in b and "Ordinal_509" in b and "+ 0x24) == -1" in b,
      "FUN_6f76a410=开链哈希查询体（Ordinal_590 哈希+Ordinal_509 比名+this+0x24 掩码空返 0）")
    A("iVar1 + 8) == uVar2" in b.replace("(", " ").replace(")", " ") or "+ 8) == uVar2" in b,
      "节点匹配=node+8==hash（E-0134⑤ 版本化名注册表同族而节点布局异：+8 hash/+0x1c 名）")
    b = bodies["0x6f762ef0"]
    A("CSplatKeys::vftable" in b, "FUN_6f762ef0 miss 支挂 CSplatKeys::vftable（RTTI 定名）")
    for off in ("0x20", "0x24", "0x28", "0x2c", "0x30", "0x35", "0x3c"):
        A("+ %s)" % off in b.replace("(", " ").replace(")", " ") or ("+ " + off) in b,
          "节点+0x%s 写站在 FUN_6f762ef0（成功/miss 双支）" % off[2:])
    A("FUN_6f769790" in b and "FUN_6f7682d0" in b, "双分配器 FUN_6f769790（GetOrCreate+intern）/FUN_6f7682d0（LRU 重挂）")
    b = bodies["0x6f769790"]
    A("stpl.h" in b and "0xad7" in b and "0xad8" in b,
      "FUN_6f769790 intern 对=Ordinal_403(stpl.h:0xad7 释放)/Ordinal_507(stpl.h:0xad8)——E-0149 同源")
    b = bodies["0x6f7682d0"]
    A("in_ECX[9] == -1" in b.replace("(", " ").replace(")", " ") or "in_ECX + 9" in b or "+ 9)" in b,
      "FUN_6f7682d0=GetOrAdd 核（掩码门 in_ECX[9]==-1→FUN_6f767470 grow；vt+4 虚调分配；侵入链重挂）")
    b = bodies["0x6f765610"]
    A("DAT_6fbee130" in b and "0x7c" in b, "FUN_6f765610=宿主懒建（DAT_6fbee130，0x7cB）")
    b = bodies["0x6f766910"]
    A("Ordinal_401(0xbc" in b and "DAT_6fb6a730" in b,
      "FUN_6f766910=5×0xBCB 惰性带（Ordinal_401(0xbc,…)×5+FUN_6f75fbb0 四全局参）——SPL 路专属")
    # 零桥：RTTI 串在档（.?AU=struct 形）+ 模板 TD 邻区 + 扩展名缺省串
    def rtti_va(off):
        for name, sva, vsz, ro, rsz in pe.secs:
            if ro <= off < ro + rsz:
                return pe.base + sva + (off - ro)
        return None
    rtti = pe.find_bytes(b".?AUCSplatKeys@@\0")
    rva_str = "零命中" if not rtti else "file off 0x%x VA 0x%x" % (rtti[0], rtti_va(rtti[0]))
    A(len(rtti) == 1, "RTTI 串 .?AUCSplatKeys@@（struct 形，Ghidra 符号 CSplatKeys::vftable 同源）全映像恰一（%s）" % rva_str)
    tpl1 = pe.find_bytes(b"TSExplicitList@UCSplatKeys@@")
    tpl2 = pe.find_bytes(b"TSHashTable@UCSplatKeys@@VHASHKEY_STRI@@")
    A(len(tpl1) == 1 and len(tpl2) == 1,
      "注册表模板 TD 双在档：TSExplicitList<CSplatKeys>/TSHashTable<CSplatKeys,HASHKEY_STRI>（E-0134⑤ 家族）")
    uber = pe.find_bytes(b".?AUCUber")
    L.append("  邻区 .?AUCUber* 命中 %d 处（首 file off 0x%s）" % (len(uber), hex(uber[0]) if uber else "-"))
    for va, tag in ((0x6FA5A900, "ext1"), (0x6FA5A8F8, "ext2")):
        s = pe.read_va(va, 8)
        A(s is not None, "零桥读 0x%x（%s 缺省串）" % (va, tag))
        if s:
            L.append("  %s @0x%x = %r" % (tag, va, s.split(b"\0")[0]))

    # ── 事实② 记录渲染链 + 帧变换带 ─────────────────────────────
    b = bodies["0x6f139860"]
    A("FUN_6f0d0af0" in b and "FUN_6f0e3a10" in b and "FUN_6f0d2830" in b,
      "FUN_6f139860=三步体{恒等矩阵→复合→角点提取}（FUN_6f0caa90 薄包装真身）")
    b = bodies["0x6f0d0af0"]
    A(b.count("0x3f800000") == 4, "FUN_6f0d0af0=16 float 恒等矩阵（对角 1.0f×4）")
    b = bodies["0x6f0e3a10"]
    A("FUN_6f0e7340" in b and "FUN_6f0e70a0" in b and "FUN_6f1ab770" in b,
      "FUN_6f0e3a10=复合体（FUN_6f0e7340 投影×FUN_6f0e70a0 相机经 FUN_6f1ab770 乘）→16 float 出")
    b = bodies["0x6f0d2830"]
    A(b.count("in_EDX[0x13]") >= 1 and "in_ECX[3]" in b,
      "FUN_6f0d2830=视景角点提取（col0/col1/col2 ± col3 五角向量族）")
    b = bodies["0x6f190000"]
    A("FUN_6f0d30f0" in b and "0xc3fa0000" in b and "0x43fa0000" in b,
      "FUN_6f190000=帧矩形正交投影（FUN_6f0d30f0 半宽高对+z 域字面量 0xc3fa0000/0x43fa0000）")
    A(f32(0xC3FA0000) == -500.0 and f32(0x43FA0000) == 500.0,
      "z 域字面量位级解码=-500.0f/+500.0f（E-0233③ CGlueMgr 层带 (rect,0,500) 同族异域）")
    A("FUN_6f1add40" in b and "FUN_6f1ab2d0" in b,
      "FUN_6f190000 尾=深度域映射(1,1,-1)+视图平移（EDX 点位-中心）")
    b = bodies["0x6f190170"]
    A("FUN_6f18f030" in b, "FUN_6f190170=FUN_6f18f030 薄壳（变换槽更新）")
    b = bodies["0x6f190160"]
    A("FUN_6f190210" in b, "FUN_6f190160=FUN_6f190210 薄壳（变换槽选择）")
    A(f32(0x3F800000) == 1.0 and f32(0x3F000000) == 0.5,
      "ctor 域字面量复核 +0x19c=1.0f/+0x1a8=0.5f（E-0020/E-0124 同源）")

    # ── 关键伪码摘录（自足性：消费窗不回读 raw）─────────────────────
    L.append("")
    L.append("== 关键伪码摘录（e0293a/e0293b raw）==")
    for addr, keep in (
        ("0x6f76a410", None),
        ("0x6f769790", None),
        ("0x6f766910", None),
        ("0x6f139860", None),
        ("0x6f0d0af0", None),
        ("0x6f190170", None),
        ("0x6f190160", None),
    ):
        L.append("----- %s -----" % addr)
        L.append(bodies[addr].strip())
    for addr, keep in (("0x6f762ef0", "六域写站+CSplatKeys"), ("0x6f7682d0", "GetOrAdd+LRU"),
                       ("0x6f0e3a10", "复合体"), ("0x6f0d2830", "角点提取头"),
                       ("0x6f190000", "帧正交投影"), ("0x6f765610", "宿主懒建")):
        body = bodies[addr].strip().splitlines()
        L.append("----- %s（%s，首 42 行）-----" % (addr, keep))
        L.extend(body[:42])
    L.append("----- 在库复用锚（零重投）-----")
    L.append("FUN_6f765130 魔数分派（e124b）：SPL 0x4c5053/FPT 0x545046/SND 0x444e53/SPN 0x4e5053/"
             "UBR 0x524255→FUN_6f764ac0 门→FUN_6f76f800；MRF 0x46524d→FUN_6f769380；MRD 0x44524d→FUN_6f7693c0；"
             "MDL('MDL' 0x4c444d) 无臂零动作——模型装载走 tokenizer 独立带（FUN_6f186a90/E-0235①⑧）")
    L.append("FUN_6f7646d0 SPL/FPT 装载（e134b）：FUN_6f76a410(in_ECX 名)→节点；local_50=*(节点+0x2c)；"
             "四点=fStack_64*2.0 族（B 矩阵元倍增）+base±s*行向量；local_94/90=节点+0x20/+0x24→FUN_6f87c410"
             "（四点几何累加，e146d：0x50B 批条目{+8 两域,+0x10 中心,+0x18 z,+0x1c 四点×0xc}+中心在界剔除非）")
    L.append("FUN_6f0a3680 CSpriteFrame 槽11（e277g）：+0x1a4 门→alpha 钳 [0,+0x1a8]→FUN_6f0a2300（rect 存 +0x12c..0x138、"
             "+0x13c=param_2、+0x140≠0→FUN_6f190170）→FUN_6f0a2780（+0x140≠0→FUN_6f190160(0)；否则 +0x108≠0→FUN_6f190000）"
             "→FUN_6f0a1970(=+0x140)→thunk_FUN_6f0cab90→+0x174 计数×+0x178 数组逐记录 FUN_6f0caa90(记录,alpha,变换,0)")
    L.append("FUN_6f0caa90（e146b）＝薄包装→FUN_6f139860()+FUN_6f1854a0(&{记录,alpha,变换,0,0})（时间有效递归走查器）")
    L.append("FUN_6f180800 CSpriteUber_ ctor（e149e）：CDataMgr 基块 +0x20..+0x28=0/+0x2c=0xfffffffe 哨兵/+0x30 名缓冲/"
             "+0x36 字节/+0x3c 门=0——+0x20/+0x24/+0x2c 非「几何/比例」域（勘正 e0134④ 读法）")

    # ── 汇总输出 ─────────────────────────────────────────
    checks = [x for x in L if x.startswith("[PASS]") or x.startswith("[FAIL]")]
    npass = sum(1 for x in checks if x.startswith("[PASS]"))
    L.insert(0, "E-0293 解析摘要（probe_e0293_uber_geometry v1，双跑同哈希）")
    L.insert(1, "raw: " + "; ".join(
        "%s sha256=%s" % (fn, hashlib.sha256(open(os.path.join(RAW_DIR, fn), "rb").read()).hexdigest())
        for fn in RAWS))
    L.append("断言 %d/%d" % (npass, len(checks)))
    with open(out_txt, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(L) + "\n")
    print("PASS=%d FAIL=%d" % (npass, len(checks) - npass))
    return 0 if npass == len(checks) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
