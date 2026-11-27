# probe_e0303_kmta_emu.py -- E-0303 契约 8（KMTA 层 alpha→帧字节）消费侧＋TXAN 纹理动画矩阵环「真实字节执行」对拍
#   （v1，2026-11-27 菜单台账第 59 轮取证窗 L2）
#   承接：e0303.md 第 56 轮事实⑯–⑱（KMTA＝层 alpha 键轨；记录带＝CAnimMaterialLayer；FUN_6f77c440＝层 alpha→帧字节）、
#   第 57 轮续作「契约 8 采样规则勘正」、第 58 轮消费注记「契约 8 仍未消费（解析侧 KMTA/KMTF 未解）」。
#   本件用 uc_emu32 执行：
#     A. 层记录追加体 FUN_6f785260（[层+0x30]==0 → 不入带；rec+0x1c=层序号；FUN_6f780270 建帧范围）——钉值＋执行；
#     B. 帧字节写方 FUN_6f77c440（逐记录 FUN_6f77a940 采样→钳[0,1]→(v*255+512)>>14 取低字节→帧字节[记录+0x1c]）全程对拍；
#     C. 真档：Logo 两档 KMTA 轨在 SEQS[0]（Birth [0,500)）各时刻的帧字节；
#     D. TXAN 纹理动画矩阵环 FUN_6f77c730（单位阵→FUN_6f77e4f0〔KTAR 四元数，绕 (0.5,0.5,0)〕→FUN_6f77eb40〔KTAS〕
#        →FUN_6f77fe10〔KTAT〕）对拍——第 59 轮对第 58 轮认领块「相机键轨（TRS 记录采样路 FUN_6f77d460）」误称的执行级佐证；
#     E. 语料读数：菜单 8 模型 KMTA/KMTF 层、TXAN 条数、层 +0x24 域直方图。
#   独立模型：probe_e0302_corner_death_pose.eng_sample（第 56/57 轮引擎规则；已对拍 FUN_6f77a940／aad0／ae30 与记录采样体）。
#   确定性：固定种子；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0303_kmta_emu.py <Game.dll> <安装根目录> <输出摘要.txt>
import contextlib
import hashlib
import importlib.util
import io
import math
import random
import struct
import sys
from pathlib import Path

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


pe = _load("probe_e0302_sampler_emu")
uc = pe.uc
K = _load("probe_e0302_keyrange_corpus")
CDP = _load("probe_e0302_corner_death_pose")
f32, fbits = pe.f32, pe.fbits
GSEQ_NONE = pe.GSEQ_NONE
E_APPEND, E_FBW, E_TXRING = 0x6F785260, 0x6F77C440, 0x6F77C730
E_Q4, E_V3 = 0x6F77D460, 0x6F77D3D0
E_RANGE = pe.E["range"]
E_SCALAR = pe.E["scalar"]
N1 = 800
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
TXD = {"KTAT": 3, "KTAR": 4, "KTAS": 3}


def closev(x, y, tol=3e-5, atol=3e-5):
    return len(x) == len(y) and all(math.isclose(p, q, rel_tol=tol, abs_tol=atol) for p, q in zip(x, y))


def to_cdp(keys):
    out = []
    for k in keys:
        if len(k) > 3 and k[2] is not None:
            out.append((k[0], tuple(k[1]), tuple(k[2]) + tuple(k[3])))
        else:
            out.append((k[0], tuple(k[1]), (0.0,) * (2 * len(k[1]))))
    return out


def quant(v):
    """FUN_6f77c440：钳 [0,1] 后 (v*255.0f+512.0f)>>14 取低字节（float32 逐运算）。"""
    v = min(max(v, 0.0), 1.0)
    return (struct.unpack("<I", struct.pack("<f", f32(f32(v * 255.0) + 512.0)))[0] >> 14) & 0xFF


def eng_scalar(lt, gq, keys, s, e, time, glbs=(), gtime=0, default=1.0, seqs_len=None):
    v, applied = CDP.eng_sample("KGAO", (lt, gq, to_cdp(keys)), s, e, time, gtime, list(glbs), (default,))
    return (v[0] if v is not None else default), applied


def ins_at(m, entry, addrs, span):
    code = bytes(m.mu.mem_read(entry, span))
    got = {}
    want = set(addrs)
    for ins in MD.disasm(code, entry):
        if ins.address in want:
            got[ins.address] = "%s %s" % (ins.mnemonic, ins.op_str)
    return got


def scan_sites(m, targets):
    hits = {t: [] for t in targets}
    for name, va, vsize, raw, rsize in m.secs:
        if name != ".text":
            continue
        n = min(vsize, rsize)
        buf = m.data[raw:raw + n]
        sva = m.base + va
        i = buf.find(b"\xe8")
        while i >= 0:
            if i + 5 <= n:
                tgt = (sva + i + 5 + struct.unpack_from("<i", buf, i + 1)[0]) & 0xFFFFFFFF
                if tgt in hits:
                    hits[tgt].append(sva + i)
            i = buf.find(b"\xe8", i + 1)
    return hits


def parse_txan(payload):
    """TXAN（E-0235 事实⑮）：无 gen 核，[incl]＋KTAR（dim4）／KTAS（dim3）／KTAT（dim3）＋未知跳段。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        incl = K.u32(payload, pos)
        if incl < 4:
            break
        rec = {"tracks": {}, "size": incl}
        p = pos + 4
        while p + 8 <= pos + incl:
            t = K.tag(K.u32(payload, p))
            if t in TXD:
                lt, gq, keys, p = CDP.read_track_t(payload, p + 4, TXD[t])
                rec["tracks"][t] = (lt, gq, keys)
            else:
                p += K.u32(payload, p + 4)
        out.append(rec)
        pos += incl
    return out


def parse_layers_t(payload):
    """MTLS→LAYS 逐层（含切线的 KMTA／KMTF 键轨；线格式同 probe_e0302_keyrange_corpus.parse_layers，键带 inTan/outTan）。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        incl = K.u32(payload, pos)
        end = pos + incl
        pos += 4 + 8
        while pos + 8 <= end:
            t = K.tag(K.u32(payload, pos))
            cnt = K.u32(payload, pos + 4)
            pos += 8
            if t == "LAYS":
                for _ in range(cnt):
                    lincl = K.u32(payload, pos)
                    lay = {"filter": K.u32(payload, pos + 4), "shading": K.u32(payload, pos + 8), "tex": K.u32(payload, pos + 12),
                           "f24": K.u32(payload, pos + 16), "uvset": K.u32(payload, pos + 20), "kmta": None, "kmtf": None}
                    p = pos + 0x1C
                    while p + 4 <= pos + lincl:
                        st = K.tag(K.u32(payload, p))
                        if st == "KMTA":
                            lt, gq, keys, p = CDP.read_track_t(payload, p + 4, 1)
                            lay["kmta"] = (lt, gq, keys)
                        elif st == "KMTF":
                            lt, gq, keys, p = CDP.read_track_t(payload, p + 4, 1)
                            lay["kmtf"] = (lt, gq, keys)
                        else:
                            p += K.u32(payload, p + 4)
                    out.append(lay)
                    pos += lincl
            else:
                pos += cnt
        pos = end
    return out


def mat_mul(A, B):
    out = [0.0] * 12
    for i in range(3):
        for j in range(3):
            out[3 * i + j] = A[3 * i] * B[j] + A[3 * i + 1] * B[3 + j] + A[3 * i + 2] * B[6 + j]
    for j in range(3):
        out[9 + j] = A[9] * B[j] + A[10] * B[3 + j] + A[11] * B[6 + j] + B[9 + j]
    return out


def trans(M, v):
    """FUN_6f1ab2d0：平移行 += v·R(M)。"""
    out = list(M)
    for j in range(3):
        out[9 + j] = M[9 + j] + v[0] * M[j] + v[1] * M[3 + j] + v[2] * M[6 + j]
    return out


def scale(M, s):
    out = list(M)
    for i in range(3):
        for j in range(3):
            out[3 * i + j] = M[3 * i + j] * s[i]
    return out


def rot_rows(q):
    x, y, z, w = q
    return [1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y),
            2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x),
            2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)]


def rot(M, q):
    S = rot_rows(q)
    A = S + [0.0, 0.0, 0.0]
    return mat_mul(A, M)


IDENT12 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
P505 = (0.5, 0.5, 0.0)


def txan_model(tracks, s, e, time):
    out = list(IDENT12)
    q, ap = None, False
    if "KTAR" in tracks:
        lt, gq, keys = tracks["KTAR"]
        v, ap = CDP.eng_sample("KGRT", (lt, gq, to_cdp(keys)), s, e, time, 0, [], (0.0, 0.0, 0.0, 1.0))
        if ap and v is not None:
            out = trans(rot(trans(out, P505), v), [-P505[0], -P505[1], -P505[2]])
    if "KTAS" in tracks:
        lt, gq, keys = tracks["KTAS"]
        v, ap = CDP.eng_sample("KGTR", (lt, gq, to_cdp(keys)), s, e, time, 0, [], (1.0, 1.0, 1.0))
        if ap and v is not None:
            out = trans(scale(trans(out, P505), v), [-P505[0], -P505[1], -P505[2]])
    if "KTAT" in tracks:
        lt, gq, keys = tracks["KTAT"]
        v, ap = CDP.eng_sample("KGTR", (lt, gq, to_cdp(keys)), s, e, time, 0, [], (0.0, 0.0, 0.0))
        if ap and v is not None:
            out = trans(out, v)
    return out


def main():
    dll, root, out_path = sys.argv[1], sys.argv[2], (sys.argv[3] if len(sys.argv) > 3 else "")
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    L.append("# E-0303 第 59 轮：契约 8（KMTA→帧字节）消费侧＋TXAN 纹理动画矩阵环真实字节执行对拍（uc_emu32/unicorn %s；零桥零进程）"
             % uc.unicorn.__version__)
    L.append("")
    # ================= A =================
    L.append("A. 身份与工具")
    digest = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    L.append("  Game.dll sha256 = %s" % digest)
    A(digest == pe.GAME_SHA, "Game.dll sha256 与基准一致")
    m = uc.Machine(dll)
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        ok = uc.selftest(m)
    A(ok, "uc_emu32 标定自检全过（%s）" % buf.getvalue().strip().splitlines()[-1].replace("-- 自检 ", "").replace(" PASS", " 项过"))
    W = pe.World(m)
    rnd = random.Random(0x5D01)
    L.append("")
    # ================= B =================
    L.append("B. 字节级钉值（capstone；地址＝Game.dll 首选基址）")
    want = {
        0x6F78526A: "cmp dword ptr [esi + 0x30], 0", 0x6F78526E: "je 0x6f78529d", 0x6F785270: "mov eax, dword ptr [edx + 0x8c]",
        0x6F78527B: "shl ecx, 5", 0x6F78527F: "add ecx, dword ptr [edx + 0x88]", 0x6F785285: "mov dword ptr [edx + 0x8c], eax",
        0x6F78528F: "mov dword ptr [ecx + 0x1c], eax", 0x6F785292: "lea eax, [esi + 0x2c]", 0x6F785298: "call 0x6f780270",
        0x6F77C44D: "mov ebx, dword ptr [edx + 0x8c]", 0x6F77C453: "mov esi, dword ptr [edx + 0x88]",
        0x6F77C459: "mov dword ptr [ebp - 8], ecx", 0x6F77C45D: "mov edi, dword ptr [eax + 0xbc]",
        0x6F77C467: "mov dword ptr [ebp - 0xc], 0x3f800000", 0x6F77C473: "mov dword ptr [ebp - 4], 0",
        0x6F77C482: "mov ecx, esi", 0x6F77C484: "call 0x6f77a940", 0x6F77C48B: "je 0x6f77c4d7",
        0x6F77C495: "comiss xmm1, xmm0", 0x6F77C498: "ja 0x6f77c4a7", 0x6F77C49A: "movss xmm1, dword ptr [0x6f950d8c]",
        0x6F77C4A2: "comiss xmm0, xmm1", 0x6F77C4A5: "jbe 0x6f77c4aa", 0x6F77C4AD: "mulss xmm0, dword ptr [0x6f956ab0]",
        0x6F77C4B5: "mov eax, dword ptr [eax + 0x48]", 0x6F77C4B8: "addss xmm0, dword ptr [0x6f961898]",
        0x6F77C4C0: "mov eax, dword ptr [eax + 0x38]", 0x6F77C4CB: "mov ecx, dword ptr [eax + 8]",
        0x6F77C4CE: "mov eax, dword ptr [esi + 0x1c]", 0x6F77C4D1: "shr edx, 0xe", 0x6F77C4D4: "mov byte ptr [ecx + eax], dl",
        0x6F77C4DA: "add esi, 0x20", 0x6F77C4DD: "add edi, 0x10",
        0x6F77C506: "cmp dword ptr [edx + 0x3c], 0", 0x6F77C50A: "mov ecx, dword ptr [eax + 0x90]",
        0x6F77C510: "mov ebx, dword ptr [edx + 0x38]", 0x6F77C536: "add edi, 0x30", 0x6F77C52E: "call 0x6f77c730",
        0x6F77C540: "add ebx, 0x54", 0x6F77C543: "add ecx, 0x28",
        0x6F77C746: "mov dword ptr [edi + 0x20], 0x3f800000", 0x6F77C74D: "mov dword ptr [edi + 0x10], 0x3f800000",
        0x6F77C754: "mov dword ptr [edi], 0x3f800000", 0x6F77C799: "call 0x6f77e4f0", 0x6F77C7A5: "call 0x6f77eb40",
        0x6F77C7B1: "call 0x6f77fe10",
        0x6F77E508: "add eax, 0xc", 0x6F77E518: "lea ecx, [edx + 0x1c]", 0x6F77E51F: "call 0x6f77d460",
        0x6F77E532: "mov dword ptr [ebp - 0xc], 0x3f000000", 0x6F77E539: "mov dword ptr [ebp - 8], 0x3f000000",
        0x6F77E547: "call 0x6f1ab2d0", 0x6F77E552: "call 0x6f1aac70", 0x6F77E58C: "call 0x6f1ab2d0",
        0x6F77E557: "movss xmm1, dword ptr [0x6f95a590]", 0x6F77E569: "xorps xmm0, xmm1",
        0x6F77EB5F: "add eax, 0x18", 0x6F77EB6B: "lea ecx, [edx + 0x38]", 0x6F77EB83: "call 0x6f77d3d0",
        0x6F77EBAB: "call 0x6f1ab2d0", 0x6F77EBB6: "call 0x6f1ab240", 0x6F77EBBB: "movss xmm1, dword ptr [0x6f95a590]",
        0x6F77EBF0: "call 0x6f1ab2d0",
        0x6F77FE2C: "push dword ptr [ebp + 8]", 0x6F77FE37: "mov ecx, edx", 0x6F77FE4E: "call 0x6f77d3d0",
        0x6F77FE5E: "call 0x6f1ab2d0",
    }
    entries = ((E_APPEND, 0x40), (E_FBW, 0x1000), (0x6F77C4F0, 0x1000), (E_TXRING, 0x1000), (0x6F77E4F0, 0x1000),
               (0x6F77EB40, 0x1000), (0x6F77FE10, 0x1000))
    got = {}
    for ent, span in entries:
        got.update(ins_at(m, ent, [a for a in want if ent <= a < ent + span], span))
    miss = sorted(a for a in want if got.get(a) != want[a])
    A(not miss, "逐指令断言 %d 条全中%s" % (len(want), "" if not miss else "；不符=" + " ".join(
        "0x%08x:%r≠%r" % (a, got.get(a), want[a]) for a in miss)))
    A(m.rf(0x6F956AB0, 1) == [255.0] and m.rf(0x6F961898, 1) == [512.0] and m.rf(0x6F950D8C, 1) == [1.0],
      "量化常数：0x6f956ab0=255.0f；0x6f961898=512.0f；钳上界 0x6f950d8c=1.0f")
    sites = scan_sites(m, [E_APPEND, E_FBW, E_TXRING, E_Q4, 0x6F77C4F0, 0x6F77E4F0, 0x6F77EB40, 0x6F77FE10])
    L.append("  直呼站：" + "；".join("0x%08x←%s" % (k, ",".join("0x%08x" % a for a in v)) for k, v in sorted(sites.items())))
    A(sites[E_APPEND] == [0x6F7767DE, 0x6F77684C] and sites[E_FBW] == [0x6F77CD5A] and sites[0x6F77C4F0] == [0x6F77CD3C]
      and sites[E_TXRING] == [0x6F77C52E] and sites[0x6F77E4F0] == [0x6F77C799] and sites[0x6F77EB40] == [0x6F77C7A5]
      and sites[0x6F77FE10] == [0x6F77C7B1] and sites[E_Q4] == [0x6F77E51F],
      "调用链：层记录追加体←FUN_6f776790 层遍历两站；帧字节写方←仅行走器 FUN_6f77cc30@0x6f77cd5a；"
      "TXAN 矩阵环 FUN_6f77c4f0←仅行走器@0x6f77cd3c、FUN_6f77c730←仅该环@0x6f77c52e；"
      "FUN_6f77d460（四元数）唯一站＝FUN_6f77e4f0（TXAN 旋转）⇒ 非相机轨")
    L.append("")
    # ================= B2 追加体执行 =================
    L.append("B2. 层记录追加体 FUN_6f785260 执行（合成数据段记录带＋层（+0x30 键数）＋层序号；轨构造体 FUN_6f780270 以替身截获实参；N=%d）"
             % (N1 // 4))
    lay = m.alloc(0x80)
    band88 = m.alloc(0x20 * 16)
    m.w32(W.data + 0x88, band88)
    ctor_calls = []

    def _ctor(mm, argbase):
        src, rec, fl = mm.r32(argbase, 3)          # 栈参自左向右：源轨（层+0x2c）、记录、旗
        ctor_calls.append((mm.mu.reg_read(uc.xr.UC_X86_REG_ECX), mm.mu.reg_read(uc.xr.UC_X86_REG_EDX), fl, rec, src))
        return 3, 0
    m.add_func_hook(E_RANGE and 0x6F780270, _ctor)
    bad_a = 0
    n_app = 0
    this_ = m.alloc(0x100)
    for k in range(N1 // 4):
        nk = rnd.choice([0, 1, 3, 7])
        pre_cnt = rnd.randint(0, 5)
        fl = rnd.choice([0, 1, 4])
        m.w32(W.data + 0x8C, pre_cnt)
        m.w(band88, b"\0" * (0x20 * 16))
        m.w(lay, b"\0" * 0x80)
        m.w32(lay + 0x30, nk)
        lid = rnd.randint(0, 40)
        ctor_calls.clear()
        m.call(E_APPEND, args=(lay, lid, fl), ecx=this_, edx=W.data)
        n_app += 1
        cnt = m.r32(W.data + 0x8C)
        if nk == 0:
            bad_a += not (cnt == pre_cnt and not ctor_calls)
        else:
            rec = band88 + 0x20 * pre_cnt
            bad_a += not (cnt == pre_cnt + 1 and m.r32(rec + 0x1C) == lid and len(ctor_calls) == 1
                          and ctor_calls[0] == (this_, W.data, fl, rec, lay + 0x2C))
    L.append("  例数=%d 不符=%d" % (n_app, bad_a))
    A(bad_a == 0, "追加体：[层+0x30]（KMTA 键数）==0 ⇒ 不入带、不调构造体；否则 rec=[数据段+0x88]+计数×0x20、计数+1、"
                  "rec+0x1c=层序号、FUN_6f780270(this, 数据段, (旗, rec, 层+0x2c 轨))（帧范围构造体本体见第 57 轮 B 节）")
    L.append("")
    # ================= C 帧字节写方 =================
    L.append("C. 帧字节写方 FUN_6f77c440 全程（合成记录带 0x20 步＋定位槽带 0x10 步＋帧字节数组；键值越出 [0,1] 与旗门混入；N=%d）" % N1)
    recs = m.alloc(0x20 * 8)
    slots2 = m.alloc(0x10 * 8)
    m.w32(W.node + 0xBC, slots2)
    m.w32(W.data + 0x88, recs)
    band = m.alloc(0x80)
    cont = m.alloc(16)
    m.w32(W.ctx + 0x48, band)
    m.w32(band + 0x38, cont)
    fb = m.alloc(256)
    m.w32(cont + 8, fb)
    bad_c = 0
    n_c = 0
    gate_cases = 0
    for k in range(N1):
        fl = 1 if (k % 4 == 3) else 0
        time = rnd.randint(0, 1000)
        W.setup([(0, 1000)], 0, time, fl)
        nrec = rnd.randint(1, 4)
        m.w32(W.data + 0x8C, nrec)
        m.w(recs, b"\0" * (0x20 * 8))
        m.w(slots2, b"\0" * (0x10 * 8))
        pre = [rnd.randint(0, 255) for _ in range(256)]
        m.w(fb, bytes(pre))
        exp = list(pre)
        for i in range(nrec):
            mode = rnd.choice(["oob_hi", "oob_lo", "mid", "nodom", "one", "zero"])
            lt = rnd.choice([0, 1, 2, 3])
            if mode == "nodom":
                keys = [(rnd.randint(1300, 1900), (f32(rnd.uniform(0, 1)),))]
            elif mode == "one":
                keys = [(rnd.randint(0, 1000), (f32(rnd.uniform(0, 1)),))]
            elif mode == "zero":
                keys = []
            elif mode == "oob_hi":
                keys = sorted([(rnd.randint(0, 1000), (f32(rnd.uniform(1.0, 2.5)),)) for _ in range(3)], key=lambda x: x[0])
            elif mode == "oob_lo":
                keys = sorted([(rnd.randint(0, 1000), (f32(rnd.uniform(-2.5, 0.0)),)) for _ in range(3)], key=lambda x: x[0])
            else:
                keys = sorted([(rnd.randint(0, 1000), (f32(rnd.uniform(0, 1)),)) for _ in range(3)], key=lambda x: x[0])
            if lt > 1 and keys:
                keys = [(a[0], a[1], (f32(rnd.uniform(-2, 2)),), (f32(rnd.uniform(-2, 2)),)) for a in keys]
            lid = rnd.randint(0, 60)
            if keys:
                trk = W.track("scalar", lt, GSEQ_NONE, keys)
                m.w32(recs + 0x20 * i, *m.r32(trk, 7))
            else:
                m.w32(recs + 0x20 * i, 0, 0, 0x10, 0, 0, GSEQ_NONE, lt)
            m.w32(recs + 0x20 * i + 0x1C, lid)
            # 模型
            if not keys:
                continue                                       # 轨键数==0 → 采样器返 0 不写
            n_in = sum(1 for kk in keys if 0 <= kk[0] <= 1000)
            if fl & 1 and n_in <= 1:
                gate_cases += 1
                continue                                       # 已求值旗置位且域内 n≤1 → 不写（驻留）
            v, _ap = eng_scalar(lt, GSEQ_NONE, keys, 0, 1000, time)
            exp[lid] = quant(v)
        m.call(E_FBW, ecx=W.ctx)
        n_c += 1
        bad_c += bytes(m.r(fb, 256)) != bytes(exp)
    L.append("  例数=%d 不符=%d（其中「旗置位且域内 n≤1 → 不写」例 %d）" % (n_c, bad_c, gate_cases))
    A(bad_c == 0 and gate_cases > 0,
      "帧字节写方：逐记录 FUN_6f77a940 采样（缺省 1.0f）；返 0 不写（轨键数==0／旗置位且域内 n≤1）；否则钳 [0,1] 后 "
      "(v×255+512)>>14 取低字节写 帧字节[记录+0x1c]")
    L.append("")
    # ================= D 真档 KMTA =================
    L.append("D. 真档：Logo 两档 KMTA 层 alpha 轨在 SEQS[0] 各时刻的帧字节（引擎 FUN_6f77c440 真实字节）")
    TIMES = (0, 100, 250, 400, 499, 500)
    vecs = []
    anchor = {}
    for name in ("WarCraftIIILogo", "WarCraftIIILogo_exp", "MainMenu3D_exp"):
        arch, data = K.load(root, dict(K.MODELS)[name])
        seqs = K.parse_seqs(next(p for t, p in K.chunks(data) if t == "SEQS"))
        lays = [ly for t, p in K.chunks(data) if t == "MTLS" for ly in parse_layers_t(p)]
        km = [(li, ly["kmta"]) for li, ly in enumerate(lays) if ly["kmta"]]
        kf = [(li, ly["kmtf"]) for li, ly in enumerate(lays) if ly["kmtf"]]
        anchor[name] = (len(lays), len(km), len(kf), seqs[0]["name"], seqs[0]["start"], seqs[0]["end"], seqs[0]["non_loop"])
        L.append("  %s（%s）：层 %d、带 KMTA 层 %d、带 KMTF 层 %d；SEQS[0]=%s[%d,%d) non_loop=%d" % (
            name, arch, len(lays), len(km), len(kf), seqs[0]["name"], seqs[0]["start"], seqs[0]["end"], seqs[0]["non_loop"]))
        for li, (lt, gq, keys) in kf:
            L.append("    层 %d KMTF：lt%d×%d 全局序列=%d 值（纹理号，f32 位型承载）：%s" % (
                li, lt, len(keys), gq, " ".join("%d:%d" % (k[0], struct.unpack("<I", struct.pack("<f", k[1][0]))[0]) for k in keys[:8])
                                             + (" …" if len(keys) > 8 else "")))
        for li, (lt, gq, keys) in km:
            L.append("    层 %d KMTA：lt%d×%d 全局号=%d 键：%s" % (li, lt, len(keys), gq, " ".join("%d:%g" % (k[0], k[1][0]) for k in keys)))
            wkeys = [(t, tuple(v), tuple(tg[:1]), tuple(tg[1:2])) if tg else (t, tuple(v)) for (t, v, tg) in keys]
            trk = W.track("scalar", lt, gq, wkeys)
            m.w32(W.data + 0x8C, 1)
            m.w32(recs, *m.r32(trk, 7))
            m.w32(recs + 0x1C, li)
            m.w32(W.node + 0xBC, slots2)
            s0 = (seqs[0]["start"], seqs[0]["end"])
            for tm in TIMES:
                W.setup([s0], 0, tm, 0)
                m.w32(slots2, 0, 0, 0)
                m.w(fb, b"\xAA" * 256)
                m.call(E_FBW, ecx=W.ctx)
                b_got = m.r(fb + li, 1)[0]
                _v, _ap = CDP.eng_sample("KGAO", (lt, gq, keys), s0[0], s0[1], tm, 0, [], (1.0,))   # keys 已是带切线的 CDP 格式
                vm = _v[0]
                L.append("      t=%-4d 帧字节=%-3d（模型 %d；采样值 %.6f）" % (tm, b_got, quant(vm), vm))
                vecs.append((name, li, tm, b_got))
    a1, a2, a3 = anchor["WarCraftIIILogo"], anchor["WarCraftIIILogo_exp"], anchor["MainMenu3D_exp"]
    A(a1[1] == 1 and a2[1] == 1 and a1[2] == 0 and a2[2] == 0 and a1[3] == "Birth" and (a1[4], a1[5]) == (0, 500)
      and a1[6] == 1 and a3[1] == 0 and a3[2] == 1 and (a3[4], a3[5]) == (0, 33333),
      "语料锚同 e0303.md 第 56 轮：Logo 两档各 1 层 KMTA（Birth [0,500) 非循环、non_loop=1，Birth 内两键 0→1 淡入）且无 KMTF；"
      "KMTF 层在 MainMenu3D_exp（1 层：30 键 lt0、全局序列 21）")
    L.append("")
    # ================= E TXAN 矩阵环 =================
    L.append("E. TXAN 纹理动画矩阵环 FUN_6f77c730（文档记录 0x54 步＝KTAT/KTAR/KTAS 三轨头；定位槽记录 0x28 步；N=%d）" % (N1 // 2))
    doc = m.alloc(0x54)
    rec28 = m.alloc(0x28)
    out12 = m.alloc(48)
    bad_e = 0
    n_e = 0
    for k in range(N1 // 2):
        time = rnd.randint(0, 1000)
        W.setup([(0, 1000)], 0, time, 0)
        m.w(doc, b"\0" * 0x54)
        m.w(rec28, b"\0" * 0x28)
        m.wf(out12, *([pe.SENTINEL] * 12))
        tracks = {}
        for tag, off in (("KTAT", 0x00), ("KTAR", 0x1C), ("KTAS", 0x38)):
            nk = rnd.choice([0, 1, 3])
            if not nk:
                continue
            lt = rnd.choice([0, 1, 2, 3])
            dim = TXD[tag]
            fam = "quat" if dim == 4 else "vec3"
            if dim == 4:
                keys = [(rnd.randint(0, 1000), tuple(CDP_quat(rnd))) for _ in range(nk)]
            else:
                keys = [(rnd.randint(0, 1000), tuple(f32(rnd.uniform(-1, 1)) for _ in range(dim))) for _ in range(nk)]
            keys.sort(key=lambda x: x[0])
            if lt > 1:
                keys = [(a[0], a[1], tuple(f32(rnd.uniform(-0.5, 0.5)) for _ in range(dim)),
                         tuple(f32(rnd.uniform(-0.5, 0.5)) for _ in range(dim))) for a in keys]
            trk = W.track(fam, lt, GSEQ_NONE, keys)
            m.w32(doc + off, *m.r32(trk, 7))
            tracks[tag] = (lt, GSEQ_NONE, keys)
        m.call(E_TXRING, args=(rec28, out12), ecx=W.ctx, edx=doc)
        n_e += 1
        want12 = txan_model(tracks, 0, 1000, time)
        if not closev(m.rf(out12, 12), want12, 3e-5, 3e-5):
            bad_e += 1
    L.append("  例数=%d 不符=%d" % (n_e, bad_e))
    A(bad_e == 0, "TXAN 矩阵：单位阵 → 〔KTAR 有采样 ⇒ T(−p)·S(q)·T(p)〕→〔KTAS 有采样 ⇒ T(−p)·D(s)·T(p)〕→〔KTAT 有采样 ⇒ T(t)〕，p=(0.5,0.5,0)")
    L.append("")
    # ================= F 语料读数 =================
    L.append("F. 语料读数（菜单 8 模型）：TXAN 条数与轨、KMTA/KMTF 层、层 +0x24 域直方图")
    tx_counts = {}
    for name, _ in K.MODELS:
        arch, data = K.load(root, dict(K.MODELS)[name])
        tx = [r for t, p in K.chunks(data) if t == "TXAN" for r in parse_txan(p)]
        lays = [ly for t, p in K.chunks(data) if t == "MTLS" for ly in parse_layers_t(p)]
        h24 = {}
        for ly in lays:
            h24[ly["f24"]] = h24.get(ly["f24"], 0) + 1
        tx_counts[name] = (len(tx), len(lays))
        L.append("  %-24s 生效档=%-14s TXAN %d 条%s；层 %d；层 +0x24 域直方图=%s" % (
            name, arch, len(tx),
            ("：" + "；".join(" ".join("%s lt%d×%d%s" % (k, v[0], len(v[2]), "(g%d)" % v[1] if v[1] != GSEQ_NONE else "")
                                    for k, v in sorted(r["tracks"].items())) for r in tx)) if tx else "",
            len(lays), dict(sorted(h24.items()))))
        for r in tx:
            for k, v in sorted(r["tracks"].items()):
                if k in ("KTAT", "KTAS"):
                    L.append("      %s %s 键：%s" % (name, k, " ".join("%d:(%g,%g,%g)" % (kk[0], *kk[1]) for kk in v[2][:6])))
    A(tx_counts["MainMenu3d"][0] == 2 and tx_counts["MainMenu3D_exp"][0] == 1
      and all(tx_counts[n][0] == 0 for n, _ in K.MODELS if n not in ("MainMenu3d", "MainMenu3D_exp")),
      "语料：TXAN＝MainMenu3d 2 条（E-0235 刀12 同值）＋MainMenu3D_exp 1 条（新读数）；其余 6 模型零条")
    L.append("  层 +0x24 域取值（≥0 者）与各模型 TXAN 条数的对合：")
    f24_ok = True
    for name, _ in K.MODELS:
        arch, data = K.load(root, dict(K.MODELS)[name])
        ntx = sum(len(parse_txan(p)) for t, p in K.chunks(data) if t == "TXAN")
        ids = sorted(ly["f24"] for t, p in K.chunks(data) if t == "MTLS" for ly in parse_layers_t(p) if ly["f24"] != 0xFFFFFFFF)
        f24_ok &= all(0 <= i < max(ntx, 1) for i in ids) and (bool(ids) == (ntx > 0))
        L.append("    %-24s TXAN %d 条；层 +0x24≥0 的取值=%s" % (name, ntx, ids))
    A(f24_ok, "层 +0x24 域：有 TXAN 的模型恰有取值 0..n−1 的层、无 TXAN 的模型全为 −1 ⇒ 与纹理动画号对合（E-0274：运行期索引 ≥0xc 取纹理动画矩阵表）")
    L.append("")
    # ================= G 验收向量 =================
    L.append("G. 验收向量（引擎执行读数；写码窗按同输入对拍）")
    for name, li, tm, b_got in vecs:
        L.append("  %s 层%d KMTA @t=%d ⇒ 帧字节 %d" % (name, li, tm, b_got))
    A(len(vecs) == 12, "KMTA 帧字节验收向量 12 条")
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    return all(asserts)


def CDP_quat(rnd):
    v = [rnd.gauss(0, 1) for _ in range(4)]
    n = math.sqrt(sum(x * x for x in v))
    return [f32(x / n) for x in v]


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
