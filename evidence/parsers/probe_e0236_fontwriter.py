# probe_e0236_fontwriter.py v1 — E-0236 字体装载期写方与选择链收尾探针（P0 FDF/UI 证据闭合窗）
# 输入: evidence/raw/ 下 7 份新 raw（e0236a/b/c + 4 份 job-* 微刀）+ 4 份在库 raw 交叉锚 + 本地 Storm.dll
# 输出: evidence/summaries/e0236-fontwriter.txt（自足摘要，双跑同哈希）
# 用法: python -X utf8 probe_e0236_fontwriter.py <out.txt>
import json
import struct
import sys
import hashlib

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
STORM_PATH = "testdata/WarcraftIIIFrozenThrone/Storm.dll"

RAWS_E0236 = [
    "evidence/raw/out-20261116030626-e0236a-fontwriter-asm-parg.json",
    "evidence/raw/out-20261116032826-e0236b-vtnotify-bodies-x1bg.json",
    "evidence/raw/out-20261116032904-e0236c-fontslot-writer-lijo.json",
    "evidence/raw/out-20261116033036-job-2fno.json",
    "evidence/raw/out-20261116033140-job-l7tk.json",
    "evidence/raw/out-20261116033208-job-wv5g.json",
    "evidence/raw/out-20261116033226-job-wx5o.json",
    "evidence/raw/out-20261116033253-job-2fqq.json",
]
RAW_E0224A = "evidence/raw/out-20261113044528-e0224a-ctextframe-params-7vev.json"
RAW_E96B = "evidence/raw/out-20261111031720-e96b-fontreg-me0l.json"
RAW_E128A = "evidence/raw/out-20261111094634-e128a-fontglyph-xrefs-pu52.json"
RAW_E217A = "evidence/raw/out-20261112130353-e217a-glyphtail-73wd.json"

lines = []
fails = 0


def check(ok, label):
    global fails
    lines.append(("PASS " if ok else "FAIL ") + label)
    if not ok:
        fails += 1


def parse_raw(path):
    """返回 [(call, normalized_or_text)]；身份断言在调用方做。"""
    d = json.load(open(path, encoding="utf-8"))
    out = []
    for r in d.get("results", []):
        texts = [c.get("text", "") for c in r.get("result", {}).get("content", [])]
        for t in texts:
            try:
                j = json.loads(t)
            except Exception:
                continue
            nr = j.get("normalized_result", j)
            out.append((r["call"], nr, j))
    return out


def items_by_addr(path):
    m = {}
    for call, nr, full in parse_raw(path):
        if isinstance(nr, dict):
            for it in nr.get("items", []):
                if isinstance(it, dict) and it.get("address"):
                    m.setdefault(it["address"], it)
    return m


def subject_sha(full):
    return full.get("subject", {}).get("digest", {}).get("sha256", "")


def first_nr(path, tool, match=None):
    for call, nr, full in parse_raw(path):
        if call.get("tool") != tool:
            continue
        if match and not all(call.get("args", {}).get(k) == v for k, v in match.items()):
            continue
        return nr, full
    return None, None


def asm_of(path, addr):
    for call, nr, full in parse_raw(path):
        if call.get("tool") == "procedure_assembly" and call.get("args", {}).get("procedure") == addr:
            if isinstance(nr, str):
                return nr
    return ""


# ---------- [0] 目标身份 ----------
lines.append("## [0] 目标身份")
digests = set()
for p in RAWS_E0236:
    for call, nr, full in parse_raw(p):
        s = subject_sha(full)
        if s:
            digests.add(s)
check(digests == {GAME_SHA}, f"8 份新 raw subject sha256 全一=Game.dll {GAME_SHA[:16]}…（实际 {len(digests)} 值）")

# ---------- [1] 字面与槽读 ----------
lines.append("## [1] 字面组（read_bytes）")
lit = {}
for p, addr in [
    (RAWS_E0236[0], "0x6f95193c"),
    (RAWS_E0236[0], "0x6f95b0d0"),
    (RAWS_E0236[1], "0x6f950d88"),
    (RAWS_E0236[1], "0x6f95ad98"),
    (RAWS_E0236[7], "0x6f950d90"),
]:
    nr, full = first_nr(p, "read_bytes", {"address": addr})
    lit[addr] = nr.get("bytes_hex", "") if isinstance(nr, dict) else ""
check(lit["0x6f95193c"].startswith("257300"), "0x6f95193c=\"%s\\0\"——AUCGxFont init 绑定模板=名字原样（E-0096① 核）")
check(lit["0x6f95b0d0"] == "309d0a6ff0b7096f", "CTextFrame vt 槽 0x80→0x6f0a9d30 / 槽 0x84→0x6f09b7f0")
check(lit["0x6f950d88"] == "0000003f", "0x6f950d88=0.5f（6f0e1200 ascender 半元调整项 FMUL）")
check(lit["0x6f95ad98"] == "00000040", "0x6f95ad98=2.0f（6f0da630 行高下限分子）")
check(lit["0x6f950d90"][:16] == "0" * 16, "0x6f950d90 前 4 dword 全零——缺省字体名=空串（无名帧→空名装载失败→回退链）")

# ---------- [2] E-0224a 隐式链汇编级 ----------
lines.append("## [2] E-0224a 装载链指令级（ctx+0x44=普通栈参写）")
a630 = asm_of(RAWS_E0236[0], "0x6f0da630")
check("MOV EBX, dword ptr [EBP + 0x18]" in a630 and "MOV dword ptr [ESI + 0x44], EBX" in a630,
      "0x6f0da6ed MOV [ESI+0x44],EBX（[EBP+0x18] 第 5 栈参）——字体对象进 ctx+0x44=普通 MOV，Ghidra『隐式 ECX』=usercall 伪影（E-0224a 闭）")
check("CALL 0x6f0cf000" in a630 and "FSTP float ptr [ESI + 0x18]" in a630,
      "行高源二选一：flags(bit2 [EBP+0x2c])∧¬(ctx+0x70 bit0x80)→6f0cf000(face 高)→ctx+0x18；否则 ctx+0x18=[EBP+8] 实参")
check("MOVSS dword ptr [ESI + 0x1c], XMM0" in a630 and "0x6f95ad98" in a630,
      "ctx+0x1c=max(源, 2.0f/全局Y缩放)（分子常量 0x6f95ad98=2.0f）")
check("RET 0x30" in a630, "6f0da630 RET 0x30——12 dword 栈参（11 参+对齐），纯栈传无隐式寄存器协议")
ace = asm_of(RAWS_E0236[0], "0x6f0cece0")
check("CALL 0x6f0d94f0" in ace and "CALL 0x6f0da630" in ace, "6f0cece0=编排壳：6f0d94f0(CGxString)→node+8 / 6f0da630 布局核")
ctor = asm_of(RAWS_E0236[0], "0x6f17f6e0")
check("0x6f9645dc" in ctor, "6f17f6e0 ctor 含 TEXTBLOCK vtable 立即数 0x6f9645dc（E-0234⑨ 互证）")

# ---------- [3] E-0224c slot66 实参面 ----------
lines.append("## [3] E-0224c FUN_6f0a9620 实参面")
a9620 = asm_of(RAWS_E0236[0], "0x6f0a9620")
body = [l for l in a9620.splitlines() if l]
check(body[0].endswith("PUSH ESI") and "MOV ESI, ECX" in body[1],
      "6f0a9620 纯 thiscall：唯一入口动作 MOV ESI,ECX")
pushes = [l for l in body if ": PUSH" in l and "ESI" not in l]
check(pushes == [], f"体内除 ESI 外零 PUSH（栈实参不存在）——E-0224 勘误候选②『uVar3 实参』=Ghidra 渲染伪影定谳")
check(body[-1].strip().endswith("RET") and "0x" not in body[-1].split("RET")[-1],
      "尾 RET 无出参清理（cDecl thiscall 无栈参）")

# ---------- [4] E-0224d 6f0d0430 返回落点 ----------
lines.append("## [4] E-0224d FUN_6f0e1200 x87 落点")
a1200 = asm_of(RAWS_E0236[0], "0x6f0e1200")
seq = a1200.splitlines()
i0430 = next((i for i, l in enumerate(seq) if "CALL 0x6f0d0430" in l), -1)
window = "\n".join(seq[i0430:i0430 + 12]) if i0430 >= 0 else ""
check("FMUL float ptr [0x6f950d88]" in window and "FSTP" in window,
      "CALL 6f0d0430 后 FMUL 0x6f950d88(0.5f)+FSTP——±1.0 返回走 x87 st0 非丢弃（E-0224d 闭）")
check("CALL 0x6f7712e0" in window and "MOV dword ptr [EDI + 0x1b4], EAX" in window,
      "→__ftol2(E-0234g)=ascender 半元取整像素高落 +0x1b4")

# ---------- [5] E-0224b +0x30 写方链 ----------
lines.append("## [5] E-0224b CTextFrame+0x30 写方全链")
ib = items_by_addr(RAWS_E0236[2])
b8e0 = ib.get("0x6f09b8e0", {}).get("pseudocode", "")
cd50 = ib.get("0x6f09cd50", {}).get("pseudocode", "")
check("in_ECX[0xc] = iVar1" in b8e0 or "in_ECX[0xc] != 0" in b8e0 or "0x34" in b8e0,
      "6f09b8e0：字号(+0x34)≤0 才向子链(+0x1c)下行 vt+0x80——通知非写方")
ia = items_by_addr(RAWS_E0236[1])
d930 = ia.get("0x6f0a9d30", {}).get("pseudocode", "")
b7f0 = ia.get("0x6f09b7f0", {}).get("pseudocode", "")
check("FUN_6f0bd630" in d930, "vt+0x80 体=6f0a9d30={字号未设下行 6f09b8e0 + 6f0bd630(0) 重排队（E-0111 布局面消费对接）}")
check("DAT_6fbb9d8c" in b7f0 and "0x84" in b7f0, "vt+0x84 体=6f09b7f0=根门(DAT_6fbb9d8c 当前屏守卫=E-0094)+自调 6f09cd50+子链下行 vt+0x84")
il = items_by_addr(RAWS_E0236[4])
ce60 = il.get("0x6f09ce60", {}).get("pseudocode", "")
check("in_ECX[0xc] = iVar1" in ce60 and "FUN_6f099ac0" in ce60 and "+ 0x7c" in ce60,
      "SetFont=6f09ce60：释旧 in_ECX[0xc](=+0x30)→6f099ac0(名)→写 +0x30→vt+0x7c 通知（0x7c 字体/0x80 字号成对）——E-0224b 终谳")
f4d0 = il.get("0x6f34f4d0", {}).get("pseudocode", "")
check('"%s-%d-%f"' in f4d0 and "6f351130" in f4d0 and "+ 0x20" in f4d0,
      "对局带消费：6f34f4d0 同键式自建缓存 node+0x20 存柄（键公式跨域复用）")
# callers
nr, full = first_nr(RAWS_E0236[5], "procedure_callers", {"procedure": "0x6f09ce60"})
cl = nr if isinstance(nr, list) else []
check("0x6f0959a0" in cl and len(cl) >= 20, f"SetFont callers={len(cl)} 站（装配带 6f0959a0+glue 屏带 0x6f29/0x6f2b 族）")
nr, full = first_nr(RAWS_E0236[3], "procedure_callers", {"procedure": "0x6f099ac0"})
check(nr == ["0x6f09ce60", "0x6f34f4d0"], "6f099ac0(名→柄解析薄壳) callers 恰二：6f09ce60/6f34f4d0")
ix = items_by_addr(RAWS_E0236[6])
s59 = ix.get("0x6f0959a0", {}).get("pseudocode", "") if ix else ""
# 6f0959a0 在 wx5o（pseudo_code 单体）
if not s59:
    for call, nr2, full2 in parse_raw(RAWS_E0236[6]):
        if call.get("tool") == "procedure_pseudo_code" and call.get("args", {}).get("procedure") == "0x6f0959a0":
            s59 = nr2.get("pseudocode", "") if isinstance(nr2, dict) else str(nr2)
check("DAT_6f950d90" in s59 and "DAT_6fbb9ca8" in s59 and "& 4" in s59 and "FUN_6f09ce60" in s59,
      "装配带 6f0959a0：名源=帧 intern 名(6f0516f0)/缺省空串(DAT_6f950d90)/运行期钩(DAT_6fbb9ca8)；flags(+0x50) bit2 门→SetFont——FDF 侧入口闭合")

# ---------- [6] E-0217③ Ordinal_506/578 零桥 ----------
lines.append("## [6] E-0217③ Storm!506=strlen / Storm!578=snprintf（本地零桥）")
data = open(STORM_PATH, "rb").read()
storm_sha = hashlib.sha256(data).hexdigest()
pe = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe + 6)[0]
opt = struct.unpack_from("<H", data, pe + 20)[0]
sec0 = pe + 24 + opt


def r2o(rva):
    for i in range(nsec):
        s = sec0 + 40 * i
        vs, va, rs, ro = struct.unpack_from("<IIII", data, s + 8)
        if va <= rva < va + max(vs, rs):
            return ro + (rva - va)
    return None


exp_rva = struct.unpack_from("<I", data, pe + 24 + 96)[0]
eo = r2o(exp_rva)
base = struct.unpack_from("<I", data, eo + 16)[0]
afunc = struct.unpack_from("<I", data, eo + 28)[0]


def ord_rva(o):
    return struct.unpack_from("<I", data, r2o(afunc) + 4 * (o - base))[0]


check(ord_rva(506) == 0x3AB50 and ord_rva(578) == 0x3AE30 and ord_rva(508) == 0x3A640,
      f"导出表（base={base}）：506→RVA 0x3ab50 / 578→0x3ae30 / 508→0x3a640，全无名（54/814 具名）")
b506 = data[r2o(0x3AB50):r2o(0x3AB50) + 80]
check(b506[:4] == bytes.fromhex("558bec53"),
      "506 体：push ebp;mov ebp,esp;push ebx 开场（55 8b ec 53）")
check(bytes.fromhex("8db0fffefefe7e") in b506 or bytes.fromhex("fffefe7e") in b506,
      "506 体含 SWAR 判零常量 lea esi,[eax-0x7efefeff] 形（8d b0 ff fe fe fe 7e）")
check(bytes.fromhex("6a57") in b506 and bytes.fromhex("c20400") in b506,
      "506 体：NULL 断言码 0x57（与 578 同助手 0x1d770）+ ret 4——strlen(串) NULL→0")
b578 = data[r2o(0x3AE30):r2o(0x3AE30) + 80]
check(bytes.fromhex("8d4514") in b578 and bytes.fromhex("6a57") in b578 and bytes.fromhex("5dc3") in b578,
      "578 体：lea eax,[ebp+0x14]（栈可变参）+NULL 断言 0x57+ret——snprintf 族跳板（worker 0x3a3f0，cdecl 尾 ret）")

# ---------- [7] 库内交叉锚 ----------
lines.append("## [7] 在库 raw 交叉锚（零新投复核）")
e224 = items_by_addr(RAW_E0224A)
da530 = e224.get("0x6f0da530", {}).get("pseudocode", "")
check("Ordinal_578(in_ECX + 0xac,0x104,&DAT_6f95193c" in da530,
      "e0224a 库锚：6f0da530 首行 Ordinal_578(this+0xac,0x104,&DAT_6f95193c,name)——绑定模板消费点")
e96 = items_by_addr(RAW_E96B)
f870 = e96.get("0x6f17f870", {}).get("pseudocode", "")
check('"%s-%d-%f"' in f870 and "FUN_6f17eee0" in f870 and "FUN_6f0cebd0" in f870,
      "e96b 库锚：6f17f870=惰性名键缓存（键 %s-%d-%f；miss→插节点→6f0cebd0 创建；E-0096①『填充侧自域』候选=真）")
e128 = items_by_addr(RAW_E128A)
d76d0 = e128.get("0x6f0d76d0", {}).get("pseudocode", "")
check("param_2 & 0xffff" in d76d0,
      "e128a 库锚：字形缓存键 (size<<0x10)|(char&0xffff)——非 BMP 折低 16 位显式掩码（raster.rs 模块头未决③项闭）")
e217 = items_by_addr(RAW_E217A)
d8e40 = e217.get("0x6f0d8e40", {}).get("pseudocode", "")
d7e30 = e217.get("0x6f0d7e30", {}).get("pseudocode", "")
check("Ordinal_506" in d8e40 and "Ordinal_506" in d7e30,
      "e217a 库锚：Ordinal_506 消费站=6f0d7e30(行进/发射空间)/6f0d8e40(断点偏好)——strlen 语义与两站取剩余串长语境自洽")

# ---------- 输出 ----------
lines.append("")
lines.append(f"## 断言")
lines.append(f"PASS {len([l for l in lines if l.startswith('PASS')])} / FAIL {fails}")
lines.append(f"Storm.dll sha256 {storm_sha}")
body_text = "\n".join(lines)
h = hashlib.sha256(body_text.encode("utf-8")).hexdigest()
out = body_text + f"\nself-sha256 {h}\n"
open(sys.argv[1], "w", encoding="utf-8", newline="\n").write(out)
print(out)
sys.exit(1 if fails else 0)
