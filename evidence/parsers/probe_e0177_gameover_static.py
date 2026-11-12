# probe_e0177_gameover_static.py v1 — E-0177 F-GAMEOVER 零桥静态面：
#   §1 CGameOverMenu RTTI 正向链核验 + 11 槽 vtable 全值 + Indicator 族
#      （CEscMenu/CSuspendIndicator/CUnresponsiveIndicator/CChatMode）逐槽同值/逐类体分类；
#   §2 ctor 0x6f380880 字节级解码（mov ecx,"GameResultDialog"→FUN_6f0909c0 按名建帧 +
#      CObserver 基构 + 事件注册对 FUN_6f0ac0d0(0)/FUN_6f0ac090(1)）；
#   §3 CGameResultDialog 59+9 双 vtable 全值 + vs CQuickReplayDialog(0x6f983a60) 基线差分
#      （E-0070/E-0165 方法）——slot3=本类自有分发器 0x6f3a01b0（非族共享 0x6f0ac020）；
#   §4 ctor 0x6f380910 字节 + 分配包装 0x6f348520 字节解码（Ordinal_401(0x17c,
#      "CGameResultDialog.h",0x26)/ctor 实参=wrapper this）+ 对局内 UI 注册表 0x6fb69780 复核；
#   §5 E8 rel32 全 .text 扫描：ctor/wrapper 调用方定位；
#   §6 名串带 0x6f990de0..0x6f990e2c（GameResult 三按钮名+GameSaveSplashText）+ 全库
#      disp32 引用面（GameResultContinueButton/RestartButton/QuitButton 落 slot55 体内）+
#      "GameResultDialog" 名串 0x6f98b59c 双引用（ctor+注册表）；
#   §7 24 屏描述符表 0x6fb69040（24×12B {标题串,构建函数,音频}）缺席核查；
#   §8 GameResultDialog.fdf 抽取（生效档 War3Patch.mpq，E-0130 锚 sha256 复核）+ 帧树/
#      Text 域引用/RESTART_MISSION 悬空引用 + GlobalStrings.fdf GAMEOVER 节键→文案表。
# 前置复用：probe_e0042_uidref.Mpq（E-0006 双表解密）；RTTI 约定=E-0031/E-0084 vt-4 链。
# 纯读、确定性输出；python -I 双跑同哈希。
# 用法: python -I probe_e0177_gameover_static.py <安装根目录> <输出摘要.txt>
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
GAMERESULT_FDF_SHA256 = "82e91d7f3346e1a949dfa1378ced4527cbf3eb9cdc118aec7e8eb445c9029591"  # E-0130 生效档（War3Patch.mpq, 2055B）

ROOT = sys.argv[1] if len(sys.argv) > 1 else r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone"
OUT = sys.argv[2] if len(sys.argv) > 2 else r"evidence\summaries\e0177-gameover-static.txt"

blob = open(os.path.join(ROOT, "Game.dll"), "rb").read()
sha = hashlib.sha256(blob).hexdigest()
assert sha == GAME_DLL_SHA256, "Game.dll sha256 mismatch"

pe = struct.unpack_from("<I", blob, 0x3C)[0]
nsec = struct.unpack_from("<H", blob, pe + 6)[0]
opt = pe + 24
image_base = struct.unpack_from("<I", blob, opt + 28)[0]
sec_tab = opt + struct.unpack_from("<H", blob, pe + 20)[0]
secs = []
for i in range(nsec):
    off = sec_tab + i * 40
    name = blob[off:off + 8].rstrip(b"\0").decode("latin1")
    vsize, vaddr, rsize, raddr = struct.unpack_from("<IIII", blob, off + 8)
    secs.append((name, image_base + vaddr, vsize, raddr, rsize))


def where(va):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            return name
    return "?"


def read(va, n):
    for name, sva, vsz, ra, rs in secs:
        if sva <= va < sva + max(vsz, rs):
            return blob[ra + (va - sva): ra + (va - sva) + n]
    return None


def find_all(val, sections=None):
    pat = struct.pack("<I", val)
    out = []
    for name, sva, vsz, ra, rs in secs:
        if sections and name not in sections:
            continue
        data = blob[ra:ra + rs]
        start = 0
        while True:
            i = data.find(pat, start)
            if i < 0:
                break
            out.append(sva + i)
            start = i + 1
    return out


def cstr(va, maxlen=160):
    b = read(va, maxlen)
    if b is None:
        return None
    s = b.split(b"\0")[0]
    if s and all(32 <= c < 127 for c in s) and len(s) > 2:
        return s.decode()
    return None


def vt_slots(va, n):
    d = read(va, n * 4)
    return list(struct.unpack("<%dI" % n, d)) if d else None


OUT_LINES = []
FAILED = []


def A(cond, msg):
    OUT_LINES.append(("  %-76s %s" % (msg, "过" if cond else "FAIL")))
    if not cond:
        FAILED.append(msg)


def W(msg):
    OUT_LINES.append(msg)


def rtti_names(vt):
    col = struct.unpack("<I", read(vt - 4, 4))[0]
    td = struct.unpack("<I", read(col + 12, 4))[0]
    return col, td, cstr(td + 8)


# ════════ §1 CGameOverMenu vtable + Indicator 族逐槽分类 ════════
GOM_VT, ESC_VT, SUSI_VT, UNRI_VT, CHATMODE_VT = 0x6F990D20, 0x6F990610, 0x6F9944BC, 0x6F994BE0, 0x6F98FB4C
GOM_TD, GOM_COL = 0x6FB8E330, 0x6FA87C88

W("")
W("== §1 CGameOverMenu RTTI 链 + 11 槽 vtable（零桥直读） ==")
col, td, name = rtti_names(GOM_VT)
A(td == GOM_TD and col == GOM_COL and name == ".?AVCGameOverMenu@@",
  "vt-4 链 TD 0x%x==0x6fb8e330 / COL 0x%x==0x6fa87c88 / 名 %r" % (td, col, name))

gom = vt_slots(GOM_VT, 11)
W("  CGameOverMenu 11 槽: " + " ".join("%d:0x%x" % (i, v) for i, v in enumerate(gom)))
fam = {
    "CEscMenu": vt_slots(ESC_VT, 11),
    "CSuspendIndicator": vt_slots(SUSI_VT, 11),
    "CUnresponsiveIndicator": vt_slots(UNRI_VT, 11),
    "CChatMode": vt_slots(CHATMODE_VT, 11),
}
for k, v in fam.items():
    W("  %-22s %s" % (k, " ".join("0x%x" % x for x in v)))
W("  逐槽分类（5 类同值=族共享；全异=逐类体；混杂=部分共享）:")
for i in range(11):
    vals = [gom[i]] + [fam[k][i] for k in fam]
    uniq = len(set(vals))
    tag = "族共享" if uniq == 1 else ("逐类体" if uniq == 5 else "混杂(%d)" % uniq)
    W("    slot%-2d %s  GameOverMenu=0x%x" % (i, tag, gom[i]))
A(all(read(v, 1) is not None for v in gom), "11 槽值全部落可读段")
A(gom[5] == 0x6F056300, "slot5=0x6f056300 纯虚入口（E-0102 fire 链锚）且族共享")
A(gom[0] == 0x6F031FB0 and gom[2] == 0x6F056AF0 and gom[4] == 0x6F0562E0, "slot0/2/4 族共享（0x6f031fb0/0x6f056af0/0x6f0562e0）")

# ════════ §2 ctor 0x6f380880 字节解码 ════════
W("")
W("== §2 CGameOverMenu ctor 0x6f380880 字节级（0x90B 体，终于 ret 4 + CC 界） ==")
ctor = read(0x6F380880, 0x8C)
A(ctor[-3:] == bytes.fromhex("c20400") and read(0x6F38090C, 4) == bytes.fromhex("cccccccc"),
  "体尾=ret 4 @0x6f380909 + CC 界 → 体 0x6f380880..0x6f38090c 恰 0x8cB")
W("  字节: %s" % ctor.hex())
calls = []
i = 0
while i < len(ctor) - 5:
    if ctor[i] == 0xE8:
        rel = struct.unpack_from("<i", ctor, i + 1)[0]
        calls.append((0x6F380880 + i, 0x6F380880 + i + 5 + rel))
    i += 1
W("  call 站点: " + ", ".join("0x%x→0x%x" % c for c in calls))
EXPECT = {0x6F055C90, 0x6F0909C0, 0x6F0AC090, 0x6F0AC0D0}
A({c[1] for c in calls} == EXPECT, "call 集=={CObserver 基构 0x6f055c90, 按名建帧 0x6f0909c0, 注册对 0x6f0ac090/0x6f0ac0d0}")
movs = [(0x6F380880 + m.start(), struct.unpack("<I", m.group(1))[0]) for m in re.finditer(b"\xb9(....)", ctor)]
W("  mov ecx,imm32: " + ", ".join("0x%x→0x%x(%r)" % (a, v, cstr(v)) for a, v in movs))
A(any(cstr(v) == "GameResultDialog" for _, v in movs), "FUN_6f0909c0 名实参='GameResultDialog'（0x6f98b59c）")
A(struct.pack("<I", GOM_VT) in ctor, "写主 vtable 0x6f990d20 在体")
# 字段初始化形状：+0xc=0（帧槽）/+0x10=1；工厂帧存 +0xc（e83b 伪码 in_ECX[3]=uVar1）
A(bytes.fromhex("c7460c00000000") in ctor and bytes.fromhex("c7461001000000") in ctor,
  "字段初始化 +0xc=0（帧指针清零）/+0x10=1（在体）")

# ════════ §3 CGameResultDialog 59+9 vtable + QuickReplay 基线差分 ════════
W("")
W("== §3 CGameResultDialog vtable 0x6f990c08(59)+次 0x6f990cf8(9) vs CQuickReplayDialog 0x6f983a60 ==")
GRD_VT, GRD_VT2, QR_VT = 0x6F990C08, 0x6F990CF8, 0x6F983A60
grd, grd2, qr = vt_slots(GRD_VT, 59), vt_slots(GRD_VT2, 9), vt_slots(QR_VT, 59)
W("  主表 59 槽: " + " ".join("%d:0x%x" % (i, v) for i, v in enumerate(grd)))
W("  次表 9 槽:  " + " ".join("%d:0x%x" % (i, v) for i, v in enumerate(grd2)))
diff = [i for i in range(59) if grd[i] != qr[i]]
W("  vs QuickReplay 差分槽: %s" % diff)
for i in diff:
    W("    slot%d: GameResult=0x%x  QuickReplay=0x%x" % (i, grd[i], qr[i]))
A(grd[3] == 0x6F3A01B0, "slot3=本类自有分发器 0x6f3a01b0（≠族共享 0x6f0ac020——E-0126 事实⑪「无槽3 分发器」勘误候选）")
A(grd[27] == 0x6F0AC050, "slot27=0x6f0ac050 族共享（E-0165）")
A(grd[57] == 0x6F0AC000 and grd[58] == 0x6F0AC010, "slot57/58=族默认空体对 0x6f0ac000/0x6f0ac010（E-0165）")
A(grd[55] == 0x6F395940, "slot55=0x6f395940 本类 FDF 装载体")
c1, t1, n1 = rtti_names(GRD_VT)
c2, t2, n2 = rtti_names(GRD_VT2)
A(n1 == ".?AVCGameResultDialog@@" and n2 == ".?AVCGameResultDialog@@", "主/次表 TD 名均=%r" % n1)
A(t1 == 0x6FB8E740 and c1 == 0x6FA887D0 and c2 == 0x6FA88830, "主 TD 0x%x/COL 0x%x、次 COL 0x%x（E-0083 锚同值）" % (t1, c1, c2))
b2 = read(grd2[2], 8)
A(b2[:2] == b"\x81\xe9" and struct.unpack_from("<I", b2, 2)[0] == 0xB4, "次slot2=sub ecx,0xb4 调整 thunk 形（E-0165 同构）")

# ════════ §4 ctor 0x6f380910 + wrapper 0x6f348520 + 注册表项 ════════
W("")
W("== §4 CGameResultDialog ctor 0x6f380910 / 分配包装 0x6f348520 / 注册表 0x6fb69780 ==")
ctor2 = read(0x6F380910, 40)
W("  ctor 字节: %s" % ctor2.hex())
A(struct.pack("<I", GRD_VT) in ctor2 and struct.pack("<I", GRD_VT2) in ctor2, "ctor 写主/次双 vtable")
c2c = [0x6F380910 + m.start() + 5 + struct.unpack_from("<i", ctor2, m.start() + 1)[0] for m in re.finditer(b"\xe8(....)", ctor2)]
A(c2c == [0x6F0ABDC0], "ctor call 集==[CDialog 基构 0x6f0abdc0]: %s" % ["0x%x" % c for c in c2c])

wrap = read(0x6F348520, 0x90)
W("  wrapper 0x6f348520 字节(%dB): %s" % (len(wrap), wrap.hex()))
# 解码：push 0; push 0x26; push <file>; push 0x17c; call new(Ordinal_401)；成功→push esi; mov ecx,eax; call ctor
m_file = re.search(b"\x68(....)\x68\x7c\x01\x00\x00", wrap)
A(m_file is not None and "CGameResultDialog.h" in (cstr(struct.unpack('<I', m_file.group(1))[0]) or ""),
  "分配断言串=…source\\ui\\CGameResultDialog.h，尺寸 0x17c=380B，行 0x26")
wcalls = [(0x6F348520 + m.start(), 0x6F348520 + m.start() + 5 + struct.unpack_from("<i", wrap, m.start() + 1)[0]) for m in re.finditer(b"\xe8(....)", wrap)]
W("  wrapper call 站点: " + ", ".join("0x%x→0x%x" % c for c in wcalls))
A(any(d == 0x6F380910 for _, d in wcalls), "wrapper E8 直调 ctor 0x6f380910")
A(bytes.fromhex("568bc8") in wrap, "成功支：push esi（wrapper this=ctor 第 3 实参）+ mov ecx,eax（对象）→call ctor")
ent = struct.unpack("<III", read(0x6FB69780, 12))
A(cstr(ent[0]) == "GameResultDialog" and ent[1] == 0x6F348520 and ent[2] == 0,
  "注册表 0x6fb69780={GameResultDialog→0x6f348520,0}（E-0165 §⑤ 同值）")

# ════════ §5 E8 rel32 调用方扫描 ════════
W("")
W("== §5 E8 rel32 全 .text 调用方 + .text/.data disp32 数据引用 ==")


def e8_callers(target):
    hits = []
    for name, sva, vsz, ra, rs in secs:
        if name != ".text":
            continue
        data = blob[ra:ra + rs]
        for m in re.finditer(b"\xe8(....)", data):
            site = sva + m.start()
            if site + 5 + struct.unpack_from("<i", m.group(1))[0] == target:
                hits.append(site)
    return hits


for tgt, label in ((0x6F380880, "CGameOverMenu ctor"), (0x6F380910, "CGameResultDialog ctor"), (0x6F348520, "GameResult wrapper"), (0x6F3A0170, "GOM slot3"), (0x6F3A01B0, "GRD slot3"), (0x6F395940, "GRD slot55")):
    hs = e8_callers(tgt)
    drefs = [r for r in find_all(tgt) if where(r) in (".text", ".data")]
    W("  %s 0x%x: E8 调用方 %s；disp32 引用 %s" % (label, tgt,
      ["0x%x" % h for h in hs] if hs else "（无）", ["0x%x(%s)" % (r, where(r)) for r in drefs] if drefs else "（无）"))

# ════════ §6 名串带 + 全库引用 ════════
W("")
W("== §6 名串带 0x6f990de0..0x6f990e2c + 全库 disp32 引用 ==")
va, end = 0x6F990DE0, 0x6F990E40
strs = []
while va < end:
    s = cstr(va, 64)
    if s:
        strs.append((va, s))
        va += len(s) + 1
    else:
        va += 1
W("  串带: " + ", ".join("0x%x=%r" % t for t in strs))
for sva, s in strs:
    refs = find_all(sva)
    W("    %r 引用: %s" % (s, ["0x%x(%s)" % (r, where(r)) for r in refs] if refs else "（无）"))
A(any(s == "GameResultContinueButton" for _, s in strs), "串带含 GameResultContinueButton（E-0165 未录的第三按钮名）")
A(all(where(r) == ".text" and 0x6F395940 <= r < 0x6F3959F0 for sva, s in strs if s.startswith("GameResult") for r in find_all(sva)),
  "三按钮名 disp32 引用全部落在 slot55 体 0x6f395940..0x6f3959f0 内")
grd_name_va = ent[0]
refs = find_all(grd_name_va)
W("  'GameResultDialog' 名串 0x%x 引用: %s" % (grd_name_va, ["0x%x(%s)" % (r, where(r)) for r in refs]))
A(set(refs) == {0x6F3808B2, 0x6FB69780}, "名串恰双引用：CGameOverMenu ctor 0x6f3808b2 + 注册表项 0x6fb69780（无第三 .text 按名创建点）")
# §6b 文案键串带 0x6f990d80..0x6f990dd0（GlobalStrings 域键 .rdata 副本）
W("  == §6b 文案键串带 0x6f990d80..0x6f990dd0（FUN_6f3b3060 消费） ==")
va = 0x6F990D80
key_refs = {}
while va < 0x6F990DD0:
    s = cstr(va, 48)
    if s and all(32 <= ord(c) < 127 for c in s) and len(s) > 3:
        rr = find_all(va)
        key_refs[s] = rr
        W("    0x%x %-24r 引用: %s" % (va, s, ["0x%x(%s)" % (r, where(r)) for r in rr] or "（无）"))
        va += len(s) + 1
    else:
        va += 1
A(all(where(r) == ".text" and 0x6F3B3060 <= r < 0x6F3B3260 for rr in key_refs.values() for r in rr),
  "四文案键（GAMEOVER_DISCONNECTED/NEUTRAL/CONTINUE_PLAYING/RESTART_MISSION）引用全落 FUN_6f3b3060 体带 0x6f3b3060..0x6f3b3260")
# .rdata/.data GameOver 子串扫描（串首回溯）
W("  .rdata/.data 'GameOver' 子串扫描:")
cnt_go = 0
for name, sva, vsz, ra, rs in secs:
    if name not in (".rdata", ".data"):
        continue
    data = blob[ra:ra + rs]
    for m in re.finditer(b"GameOver", data):
        st = m.start()
        while st > 0 and data[st - 1] != 0:
            st -= 1
        seg = data[st:m.start() + 40].split(b"\0")[0]
        if all(32 <= c < 127 for c in seg) and len(seg) > 3:
            W("    0x%x %r" % (sva + st, seg.decode("latin1")))
            cnt_go += 1
A(cnt_go == 1, "全库 GameOver* 字节串恰 1 处（RTTI 名 .?AVCGameOverMenu@@）——无 GameOverMenu 帧名/资源名")

# ════════ §7 24 屏描述符表缺席核查 ════════
W("")
W("== §7 24 屏描述符表 0x6fb69040（24×12B {标题串,构建函数,音频}）缺席核查 ==")
desc = read(0x6FB69040, 24 * 12)
rows = [struct.unpack_from("<IIi", desc, i * 12) for i in range(24)]
titles = [cstr(r[0]) for r in rows]
W("  24 标题: %s" % [t for t in titles if t])
W("  24 构建函数: " + " ".join("0x%x" % r[1] for r in rows))
A(all(r[1] != 0x6F380880 for r in rows) and all(r[1] != 0x6F380910 for r in rows),
  "0x6f380880/0x6f380910 均不在 24 构建函数")
A(not any(t and ("GameOver" in t or "GameResult" in t) for t in titles), "24 标题串无 GameOver*/GameResult*")

# ════════ §8 FDF 语料 ════════
W("")
W("== §8 GameResultDialog.fdf 抽取（生效档）+ 帧树/域引用 ==")
fdf_path = r"UI\FrameDef\UI\GameResultDialog.fdf"
gs_path = r"UI\FrameDef\GlobalStrings.fdf"
found = {}
for mpq_name in ("War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"):
    p = os.path.join(ROOT, mpq_name)
    if not os.path.exists(p):
        continue
    try:
        data = Mpq(p).read(fdf_path)
        if data is not None:
            found[mpq_name] = hashlib.sha256(data).hexdigest()
    except Exception as e:
        W("  %s 读失败: %r" % (mpq_name, e))
W("  在档分布: " + (", ".join("%s=%s…" % (k, v[:12]) for k, v in found.items()) or "（全缺席）"))
eff = found.get("War3Patch.mpq")
A(eff == GAMERESULT_FDF_SHA256, "War3Patch.mpq 生效档 sha256==E-0130 锚 82e91d7f…")
fdf_text = None
if eff:
    fdf_text = Mpq(os.path.join(ROOT, "War3Patch.mpq")).read(fdf_path).decode("latin1")
    W("  ---- GameResultDialog.fdf 全文（%dB, War3Patch.mpq） ----" % len(fdf_text))
    for ln in fdf_text.splitlines():
        W("   | " + ln.rstrip())
if fdf_text:
    txt_refs = re.findall(r'Text\s+"([A-Z0-9_]+)"', fdf_text)
    W("  Text 域引用: %s" % txt_refs)
    A("RESTART_MISSION" in txt_refs, "RESTART_MISSION 悬空引用在档（E-0111 事实① 复现）")
    frames = re.findall(r'Frame\s+"([A-Z0-9_]+)"\s+"([A-Za-z0-9_]+)"', fdf_text)
    W("  Frame 声明（名 型）: %s" % frames)
    A(any(n2 == "GameResultDialog" for _, n2 in frames), "顶层帧名=GameResultDialog")
mg = None
for mpq_name in ("War3Patch.mpq", "war3.mpq"):
    try:
        g = Mpq(os.path.join(ROOT, mpq_name)).read(gs_path)
        if g is not None:
            mg = (mpq_name, g)
            break
    except Exception:
        pass
A(mg is not None, "GlobalStrings.fdf 可读")
if mg:
    W("  ---- GlobalStrings.fdf GAMEOVER 节（%s，UTF-8 解码） ----" % mg[0])
    for ln in mg[1].decode("utf-8", "replace").splitlines():
        if "GAMEOVER" in ln:
            W("   | " + ln.rstrip())

W("")
W("断言失败清单：")
if FAILED:
    for f in FAILED:
        W("  " + f)
else:
    W("  （空——全过）")

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("E-0177 F-GAMEOVER 零桥静态面（probe_e0177_gameover_static.py v1）\n")
    f.write("目标: Game.dll sha256=%s（逐字节复算 match）\n" % GAME_DLL_SHA256)
    f.write("\n".join(OUT_LINES) + "\n")
print("written: %s (%d lines, assert-fail=%d)" % (OUT, len(OUT_LINES), len(FAILED)))
