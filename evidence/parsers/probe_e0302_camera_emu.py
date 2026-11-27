# probe_e0302_camera_emu.py -- E-0302 增补·相机键轨运行期采样路「真实字节执行」对拍（v1，2026-11-27 菜单台账第 59 轮取证窗 L2）
#   承接：第 58 轮认领块「不落：…相机键轨（TRS 记录采样路 FUN_6f77d460 未做执行对拍）」。查库与零桥复核后勘正：
#     FUN_6f77d460 不是相机轨采样体——它是 TXAN（纹理动画）旋转轨（KTAR，dim4）的采样体，唯一调用链
#     FUN_6f77c4f0→FUN_6f77c730→FUN_6f77e4f0→d460（记录带＝动画对象 +0x90、0x28 步 {+0 KTAT 轨,+0xc KTAR 轨,+0x18 KTAS 轨}，
#     输出＝[[带+8]+i*0x30] 纹理动画矩阵表，E-0274「TXAN 纹理动画施加点」同一张表）。
#   相机键轨的真实采样链（零桥 asm）：
#     FUN_6f12f3b0（宿主：模型世界矩阵压栈）→ FUN_6f77c1d0（0x80 支入口）→ FUN_6f77c2f0（相机记录环：记录带
#     [[数据段+0x78]]、0xdc 步；状态槽 [[动画对象+0xac]]+i*0x38）→ FUN_6f77c560（逐相机体）：
#       KCVS 可见度（缺省 1.0）≠0 才继续；eye=(KCTR(t)+rec+0x70 偏移)·M → CCamera 轨 #7（FUN_6f18ec20, edx=7）；
#       target=(KTTR(t)+rec+0xb4 偏移)·M → 轨 #8；KCRL(t)（缺省 0）→ 轨 #5（FUN_6f18ed50, edx=5）。
#     vec3 记录采样体 FUN_6f77d3d0（n=0→缺省；n=1→FUN_6f77d500 键值；n≥2→通用定位体 FUN_6f789eb0＋FUN_6f77d070 插值）
#     标量记录采样体 FUN_6f77d350（n≥2 → FUN_6f789eb0＋通用分派体 FUN_6f77a720）——与节点轨同一套定位核。
#   本件用 uc_emu32 执行上述真实函数体，与两套独立模型对拍：
#     契约模型＝probe_e0302_corner_death_pose.eng_sample（第 56/57 轮引擎规则，节点轨版，已对拍 FUN_6f77aad0/ae30/a940）；
#     旧路径＝probe_e0302_corner_death_pose.prod_sample（整轨前向定位＋首尾保持；与产品 render/anima.rs::sample_track
#               及 SceneCamera::animated_from 同构）。
#   真档读数：MainMenu3d Camera01 与 MainMenu3D_exp Camera02good 的 KCTR/KTTR/KCRL 在 SEQS[0] 若干时刻的引擎执行值与旧路径值。
#   确定性：固定种子；无时间戳；连续两次运行输出同 sha256。
# 用法: python -I probe_e0302_camera_emu.py <Game.dll> <安装根目录> <输出摘要.txt>
# 依赖：uc_emu32（unicorn 2.1.4）；capstone；probe_e0302_sampler_emu（World）；probe_e0302_corner_death_pose/keyrange_corpus（模型与语料）。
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


pe = _load("probe_e0302_sampler_emu")          # World（合成动画对象/数据段）、f32、fbits、GAME_SHA
uc = pe.uc
K = _load("probe_e0302_keyrange_corpus")        # 语料：MPQ 读取、分节、SEQS
CDP = _load("probe_e0302_corner_death_pose")    # eng_sample / prod_sample / read_track_t
f32, fbits = pe.f32, pe.fbits
E_HOST, E_ENTRY, E_LOOP, E_CAM = 0x6F12F3B0, 0x6F77C1D0, 0x6F77C2F0, 0x6F77C560
E_V3, E_SC, E_Q4 = 0x6F77D3D0, 0x6F77D350, 0x6F77D460
E_XFORM = 0x6F1AAAF0
E_WEC20, E_WED50 = 0x6F18EC20, 0x6F18ED50
G_MAT = 0x6FBEE648
GSEQ_NONE = pe.GSEQ_NONE
N1 = 1200
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
KIND = {"vec3": "KGTR", "scalar": "KGAO", "quat": "KGRT"}
DIM = {"vec3": 3, "scalar": 1, "quat": 4}


def closev(x, y, tol=3e-5, atol=3e-5):
    return len(x) == len(y) and all(math.isclose(p, q, rel_tol=tol, abs_tol=atol) for p, q in zip(x, y))


def mat_vec(M, v):
    """FUN_6f1aaaf0：行向量 v·M（M＝12 浮点行主序 3×4，含平移行）。"""
    return [v[0] * M[0] + v[1] * M[3] + v[2] * M[6] + M[9],
            v[0] * M[1] + v[1] * M[4] + v[2] * M[7] + M[10],
            v[0] * M[2] + v[1] * M[5] + v[2] * M[8] + M[11]]


def to_cdp(keys):
    """World 键 (t, 值[, inTan, outTan]) → corner_death_pose 键 (t, 值, inTan+outTan)。"""
    out = []
    for k in keys:
        if len(k) > 3 and k[2] is not None:
            out.append((k[0], tuple(k[1]), tuple(k[2]) + tuple(k[3])))
        else:
            out.append((k[0], tuple(k[1]), (0.0,) * (2 * len(k[1]))))
    return out


def parse_cams(payload):
    """CAMS 线格式（E-0235 事实⑦/⑮）：[incl][名 0x50][pos vec3][fov][far][near][target vec3] + KCTR/KTTR/KCRL/KCVS 子块。"""
    out = []
    pos = 0
    while pos + 4 <= len(payload):
        incl = K.u32(payload, pos)
        if incl < 0x78:
            break
        cam = {"name": payload[pos + 4:pos + 4 + 0x50].split(b"\0")[0].decode("latin-1"),
               "position": tuple(struct.unpack_from("<3f", payload, pos + 0x54)),
               "fov": struct.unpack_from("<f", payload, pos + 0x60)[0],
               "far": struct.unpack_from("<f", payload, pos + 0x64)[0],
               "near": struct.unpack_from("<f", payload, pos + 0x68)[0],
               "target": tuple(struct.unpack_from("<3f", payload, pos + 0x6C)), "tracks": {}}
        p = pos + 0x78
        while p + 8 <= pos + incl:
            t = K.tag(K.u32(payload, p))
            if t in ("KCTR", "KTTR", "KCRL", "KCVS"):
                lt, gq, keys, p = CDP.read_track_t(payload, p + 4, 3 if t in ("KCTR", "KTTR") else 1)
                cam["tracks"][t] = (lt, gq, keys)
            else:
                p += K.u32(payload, p + 4)
        out.append(cam)
        pos += incl
    return out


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


def ins_at(m, entry, addrs, span):
    code = bytes(m.mu.mem_read(entry, span))
    got = {}
    want = set(addrs)
    for ins in MD.disasm(code, entry):
        if ins.address in want:
            got[ins.address] = "%s %s" % (ins.mnemonic, ins.op_str)
    return got


def edx_at_call(m, site, lo=48):
    """调用站前 lo 字节内最后一次 `mov edx, imm`：对每个起点 site−back 线性解码，取末条恰为站点 call 的序列里最长的一条。"""
    sva, code0 = None, None
    for name, va, vsize, raw, rsize in m.secs:
        if name == ".text":
            sva, code0 = m.base + va, m.data[raw:raw + min(vsize, rsize)]
    best = None
    for back in range(1, lo + 1):
        ins = list(MD.disasm(code0[site - sva - back:site - sva + 5], site - back))
        if ins and ins[-1].address == site and ins[-1].mnemonic == "call":
            best = ins
    if best is None:
        return None
    for x in reversed(best[:-1]):
        if x.mnemonic == "mov" and x.op_str.startswith("edx, "):
            return int(x.op_str.split(", ")[1], 16)
    return None


def main():
    dll, root, out_path = sys.argv[1], sys.argv[2], (sys.argv[3] if len(sys.argv) > 3 else "")
    L = []
    asserts = []

    def A(cond, msg):
        asserts.append(bool(cond))
        L.append("  [%s] %s" % ("PASS" if cond else "FAIL", msg))

    L.append("# E-0302 第 59 轮：相机键轨运行期采样路真实字节执行对拍（uc_emu32/unicorn %s；零桥零进程）" % uc.unicorn.__version__)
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
    rnd = random.Random(0x5C01)
    L.append("")
    # ================= B =================
    L.append("B. 字节级钉值（capstone；地址＝Game.dll 首选基址）")
    want = {
        0x6F12F3B3: "cmp dword ptr [esi + 0x98], 0", 0x6F12F3BC: "test byte ptr [esi + 0x94], 0x10",
        0x6F12F3F0: "call 0x6f780120", 0x6F12F3F5: "mov ecx, dword ptr [esi + 0x98]",
        0x6F12F3FB: "lea edx, [esi + 0xfc]", 0x6F12F401: "call 0x6f77c1d0", 0x6F12F406: "sub dword ptr [0x6fbee648], 0x30",
        0x6F77C1F8: "test byte ptr [ecx + 0x54], 0x80", 0x6F77C225: "call 0x6f77bfe0", 0x6F77C22D: "mov dword ptr [ebp - 0x1c], esi",
        0x6F77C230: "call 0x6f77c2f0",
        0x6F77C2FC: "mov eax, dword ptr [esi + 0x48]", 0x6F77C304: "mov eax, dword ptr [eax + 4]", 0x6F77C319: "mov eax, dword ptr [eax + 8]",
        0x6F77C31F: "mov eax, dword ptr [edx + 0xac]", 0x6F77C325: "add eax, ecx", 0x6F77C32D: "mov edx, dword ptr [eax + 0x78]",
        0x6F77C330: "add edx, ebx", 0x6F77C332: "call 0x6f77c560", 0x6F77C33E: "add ecx, 0x38", 0x6F77C341: "add ebx, 0xdc",
        0x6F77C581: "lea ecx, [ebx + 4]", 0x6F77C587: "call 0x6f77a940", 0x6F77C573: "mov dword ptr [ebp - 8], 0x3f800000",
        0x6F77C593: "ucomiss xmm1, xmm0", 0x6F77C59A: "jnp 0x6f77c6f2",
        0x6F77C5C2: "lea ecx, [ebx + 0x7c]", 0x6F77C5DA: "call 0x6f77d3d0", 0x6F77C5DF: "movss xmm0, dword ptr [ebx + 0x70]",
        0x6F77C5FA: "movss xmm0, dword ptr [ebx + 0x74]", 0x6F77C609: "movss xmm0, dword ptr [ebx + 0x78]",
        0x6F77C618: "call 0x6f1aaaf0", 0x6F77C626: "mov edx, 7", 0x6F77C62D: "call 0x6f18ec20",
        0x6F77C656: "lea ecx, [ebx + 0xc0]", 0x6F77C65C: "call 0x6f77d3d0", 0x6F77C661: "movss xmm0, dword ptr [ebx + 0xb4]",
        0x6F77C67F: "movss xmm0, dword ptr [ebx + 0xb8]", 0x6F77C691: "movss xmm0, dword ptr [ebx + 0xbc]",
        0x6F77C6A3: "call 0x6f1aaaf0", 0x6F77C6AD: "mov edx, 8", 0x6F77C6B5: "call 0x6f18ec20",
        0x6F77C6D0: "lea ecx, [ebx + 0x98]", 0x6F77C6D6: "call 0x6f77d350", 0x6F77C6E0: "mov edx, 5", 0x6F77C6ED: "call 0x6f18ed50",
        0x6F77D358: "mov edi, dword ptr [ebp + 0x14]", 0x6F77D361: "cmp dword ptr [esi + 4], 0", 0x6F77D377: "call 0x6f789eb0",
        0x6F77D390: "call 0x6f77d4e0", 0x6F77D3BA: "call 0x6f77a720",
        0x6F77D089: "call 0x6f789940", 0x6F77D097: "call 0x6f78a1b0", 0x6F77D0FD: "call 0x6f77faf0",
        0x6F77D10E: "call 0x6f789bf0",
        0x6F1AAB4A: "addss xmm6, dword ptr [eax + 0x28]", 0x6F1AAB72: "addss xmm1, dword ptr [eax + 0x24]",
        0x6F1AAB69: "addss xmm2, dword ptr [eax + 0x2c]", 0x6F1AAB8C: "movq qword ptr [ecx], xmm0",
        # 状态槽（可见度驻留值）数组的构造：主工厂以 &对象[+0xac] 传址调分配原语 FUN_6f786f20（元素 0x38 步，+0 置 1.0f）
        0x6F786F4F: "mov edx, 0x38", 0x6F786F81: "mov dword ptr [ecx - 0xc], 0x3f800000", 0x6F786F88: "mov dword ptr [ecx - 8], 0",
        0x6F786F8F: "lea ecx, [ecx + 0x38]", 0x6F785815: "lea ecx, [ebx + 0xac]", 0x6F78581B: "call 0x6f786f20",
        0x6F774CD6: "push dword ptr [esi + 0x4548]", 0x6F774CDC: "call 0x6f7855c0",
        # 宿主在 CSpriteUber_::Draw FUN_6f182300 内的调用点（矩阵取栈上 [ebp-0x58]）
        0x6F182425: "mov ecx, dword ptr [edi + 0x20]", 0x6F182428: "lea edx, [ebp - 0x58]", 0x6F18242B: "call 0x6f12f3b0",
        # 逐相机体四条轨各自的定位槽（状态槽 +4／+0x10／+0x1c／+0x28）
        0x6F77C57C: "lea eax, [edi + 4]", 0x6F77C5B6: "lea eax, [edi + 0x10]", 0x6F77C648: "lea eax, [edi + 0x28]",
        0x6F77C6C9: "lea eax, [edi + 0x1c]",
        # 相机动画记录追加体 FUN_6f7850b0：记录 0xdc 步；静态偏移 ← CAMS 文档节点 +0x50（position）／+0x98（target）
        0x6F7850BA: "imul ebx, eax, 0xdc", 0x6F7850D3: "lea eax, [ebx + 0x7c]", 0x6F7850DA: "lea eax, [esi + 0x68]",
        0x6F7850DE: "call 0x6f780970", 0x6F7850E6: "lea eax, [ebx + 0x98]", 0x6F7850F1: "lea eax, [esi + 0x80]",
        0x6F7850F8: "call 0x6f780570", 0x6F7850FD: "movq xmm0, qword ptr [esi + 0x50]",
        0x6F785108: "movq qword ptr [ebx + 0x70], xmm0", 0x6F78510D: "mov eax, dword ptr [esi + 0x58]",
        0x6F785110: "mov dword ptr [ebx + 0x78], eax", 0x6F78511B: "lea eax, [esi + 0xa4]", 0x6F785122: "call 0x6f780970",
        0x6F785127: "movq xmm0, qword ptr [esi + 0x98]", 0x6F785135: "movq qword ptr [ebx + 0xb4], xmm0",
        0x6F78513D: "mov eax, dword ptr [esi + 0xa0]", 0x6F785143: "mov dword ptr [ebx + 0xbc], eax",
        0x6F785149: "lea eax, [esi + 0xbc]", 0x6F785155: "call 0x6f7863a0",
    }
    entries = ((E_HOST, 0x70), (E_ENTRY, 0x100), (E_LOOP, 0x100), (E_CAM, 0x1000), (E_SC, 0x1000), (0x6F77D070, 0x1000),
               (E_XFORM, 0x1000), (E_Q4, 0x1000), (0x6F786F20, 0x1000), (0x6F7855C0, 0x1000), (0x6F774C20, 0x1000), (0x6F182300, 0x1000),
               (0x6F7850B0, 0x1000))
    got = {}
    for ent, span in entries:
        got.update(ins_at(m, ent, [a for a in want if ent <= a < ent + span], span))
    miss = sorted(a for a in want if got.get(a) != want[a])
    A(not miss, "逐指令断言 %d 条全中%s" % (len(want), "" if not miss else "；不符=" + " ".join(
        "0x%08x:%r≠%r" % (a, got.get(a), want[a]) for a in miss)))
    sites = scan_sites(m, [E_HOST, E_ENTRY, E_LOOP, E_CAM, E_V3, E_SC, E_Q4, E_XFORM, 0x6F7850B0])
    L.append("  直呼站：" + "；".join("0x%08x←%s" % (k, ",".join("0x%08x" % a for a in v)) for k, v in sorted(sites.items())))
    A(sites[E_HOST] == [0x6F12F467, 0x6F182199, 0x6F18242B] and sites[E_ENTRY] == [0x6F12F401]
      and sites[E_LOOP] == [0x6F77C230] and sites[E_CAM] == [0x6F77C332],
      "调用链：FUN_6f77c560←仅 FUN_6f77c2f0@0x6f77c332←仅 FUN_6f77c1d0@0x6f77c230←仅 FUN_6f12f3b0@0x6f12f401；"
      "宿主 FUN_6f12f3b0 三处直呼站＝0x6f12f467（FUN_6f12f410）、0x6f182199、0x6f18242b（CSpriteUber_::Draw FUN_6f182300 体内，"
      "实参矩阵取栈上 [ebp-0x58]）")
    A(sites[0x6F7850B0] == [0x6F775066],
      "相机动画记录追加体 FUN_6f7850b0（唯一调用站＝骨步编排 FUN_6f775040@0x6f775066）：记录＝[数据段+0x78]+计数×0xdc；"
      "KCTR 轨←CAMS 节点+0x68、KCRL 轨←节点+0x80、KTTR 轨←节点+0xa4、KCVS 轨←节点+0xbc；"
      "静态偏移 记录+0x70←节点+0x50（position）、记录+0xb4←节点+0x98（target）——与转换站 FUN_6f13f240 的偏移互证；"
      "逐相机体四定位槽＝状态槽+4（KCVS）／+0x10（KCTR）／+0x1c（KCRL）／+0x28（KTTR）")
    A(sites[E_V3] == [0x6F77C5DA, 0x6F77C65C, 0x6F77EB83, 0x6F77FE4E] and sites[E_SC] == [0x6F77C6D6, 0x6F77EC50, 0x6F77F33A]
      and sites[E_Q4] == [0x6F77E51F],
      "FUN_6f77d3d0（vec3 记录采样）四站＝逐相机体两站（KCTR/KTTR）＋FUN_6f77eb40/fe10（TXAN 缩放/位移）；"
      "FUN_6f77d350（标量）三站＝逐相机体（KCRL）＋FUN_6f77ec50/f33a；FUN_6f77d460（四元数）唯一站＝FUN_6f77e4f0（TXAN 旋转）"
      " ⇒ 第 58 轮认领块「相机键轨（TRS 记录采样路 FUN_6f77d460）」系误称，d460 属纹理动画")
    w7 = [s for s in scan_sites(m, [E_WEC20])[E_WEC20] if edx_at_call(m, s) == 7]
    w8 = [s for s in scan_sites(m, [E_WEC20])[E_WEC20] if edx_at_call(m, s) == 8]
    w5 = [s for s in scan_sites(m, [E_WED50])[E_WED50] if edx_at_call(m, s) == 5]
    L.append("  FUN_6f18ec20 写站中 EDX=7 的站＝%s；EDX=8 的站＝%s；FUN_6f18ed50 写站中 EDX=5 的站＝%s" % (
        ["0x%08x" % a for a in w7], ["0x%08x" % a for a in w8], ["0x%08x" % a for a in w5]))
    A(0x6F77C62D in w7 and 0x6F77C6B5 in w8 and 0x6F77C6ED in w5 and 0x6F13F32D in w7 and 0x6F13F33F in w8,
      "CCamera 轨 #7/#8 的写入站＝转换站 FUN_6f13f240（静态头值，E-0295 事实⑳）＋逐相机体 FUN_6f77c560（每帧键轨）；"
      "轨 #5（roll）的运行期写站＝FUN_6f77c560（KCRL 采样）")
    L.append("")
    # ================= C =================
    L.append("C. 记录轨采样体 vs 契约模型（FUN_6f77d3d0 vec3／FUN_6f77d350 标量／FUN_6f77d460 四元数；"
             "序列 [(0,1000),(1200,2000)] 取首序列；线型 0/1/2/3/4 × 键数 0/1/2/5；各族 N=%d）" % N1)
    dflt = m.alloc(16)
    for fam, ent in (("vec3", E_V3), ("scalar", E_SC), ("quat", E_Q4)):
        bad = {}
        n_case = 0
        glbs = [1500]
        for lt in (0, 1, 2, 3, 4):
            for nk in (0, 1, 2, 5):
                for _ in range(N1 // 15):
                    d = DIM[fam]
                    if fam == "quat":
                        keys = [(rnd.randint(0, 1300), tuple(rnd_unit_quat(rnd))) for _ in range(nk)]
                    else:
                        keys = [(rnd.randint(0, 1300), tuple(f32(rnd.uniform(-5, 5)) for _ in range(d))) for _ in range(nk)]
                    keys.sort(key=lambda k: k[0])
                    if lt > 1 and keys:
                        keys = [(k[0], k[1], tuple(f32(rnd.uniform(-3, 3)) for _ in range(d)),
                                 tuple(f32(rnd.uniform(-3, 3)) for _ in range(d))) for k in keys]
                    gq = GSEQ_NONE if (nk == 5 and lt in (1, 2)) or rnd.random() < 0.6 else 0
                    gtime = rnd.randint(0, 1500)
                    time = rnd.randint(0, 1000)
                    W.setup([(0, 1000), (1200, 2000)], 0, time, 0)
                    m.w32(W.slot, 0, 0, 0)
                    trk = W.track(fam, lt, gq, keys)
                    m.w32(W.node + 0x60, len(glbs))
                    m.w32(W.gdur, *glbs)
                    m.w32(W.gtime, gtime)
                    d0 = (0.75,) * d
                    m.wf(dflt, *d0)
                    m.wf(W.out, *([pe.SENTINEL] * 4))
                    if fam == "vec3":
                        ret, _ = m.call(ent, args=(W.ctx, W.slot, dflt, W.out), ecx=trk)
                    elif fam == "scalar":
                        ret, _ = m.call(ent, args=(W.ctx, W.slot, dflt, W.out), ecx=trk)
                    else:
                        ret, _ = m.call(ent, args=(W.ctx, W.slot, dflt, W.out), ecx=trk)
                    n_case += 1
                    val, applied = CDP.eng_sample(KIND[fam], (lt, gq, to_cdp(keys)), 0, 1000, time, gtime, glbs, d0)
                    got_v = m.rf(W.out, d)
                    # 采样体入口先 *out←*缺省；n=0 或「不写」支（线型越界：vec3/标量 >3、四元数 ≥3）保持缺省
                    want_v = list(d0) if (not applied or val is None) else list(val)
                    if not closev(got_v, want_v, 3e-5, 3e-5):
                        key = "lt%d/n%d/%s" % (lt, nk, "g" if gq != GSEQ_NONE else "s")
                        bad[key] = bad.get(key, 0) + 1
        L.append("  %s：例数=%d 不符=%d %s" % (fam, n_case, sum(bad.values()), dict(sorted(bad.items()))))
        A(not bad, "%s 记录采样体与节点轨规则模型 0 不符（n=0 缺省；n=1 键值；n≥2 定位体 FUN_6f789eb0＋插值；lt>3 不写；全局支同节点轨）" % fam)
    L.append("")
    # ================= D =================
    L.append("D. 逐相机体 FUN_6f77c560 全程（合成相机记录 0xdc 步＋状态槽 0x38 步＋栈顶矩阵 M；CCamera 写站以替身截获；N=%d）" % (N1 // 2))
    writes = []
    cam_obj = m.alloc(0x40)

    def _ec20(mm, argbase):
        p, flags = mm.r32(argbase, 2)
        writes.append(("vec", mm.mu.reg_read(uc.xr.UC_X86_REG_EDX), list(mm.rf(p, 3)), flags))
        return 2, 0

    def _ed50(mm, argbase):
        writes.append(("f32", mm.mu.reg_read(uc.xr.UC_X86_REG_EDX), list(mm.rf(argbase, 1)), None))
        return 1, 0
    m.add_func_hook(E_WEC20, _ec20)
    m.add_func_hook(E_WED50, _ed50)
    rec = m.alloc(0xDC)
    state = m.alloc(0x38)
    stack = m.alloc(0x30 * 4)
    m.w32(G_MAT, stack)
    badc = {"不符": 0}
    n_d = n_res = n_vis0 = n_gate0 = 0
    for k in range(N1):
        time = rnd.randint(0, 1000)
        fl = 1 if (k % 4 == 3) else 0                 # 已求值旗：1/4 的例置位（标量采样器对域内 n≤1 的轨不写）
        W.setup([(0, 1000)], 0, time, fl)
        m.w(rec, b"\0" * 0xDC)
        m.w(state, b"\0" * 0x38)
        vis0 = f32(rnd.choice([1.0, 1.0, 1.0, 0.0, 0.5]))   # 状态槽[0]（可见度）驻留值：构造初值 1.0 为主，混入 0／0.5
        m.wf(state, vis0)
        tr = {}
        for name, off, dim in (("KCVS", 4, 1), ("KCTR", 0x7C, 3), ("KTTR", 0xC0, 3), ("KCRL", 0x98, 1)):
            nk = rnd.choice([0, 1, 3])
            if nk == 0:
                continue
            lt = rnd.choice([0, 1, 2, 3])
            keys = sorted([(rnd.randint(0, 1000), tuple(f32(rnd.uniform(-4, 4)) for _ in range(dim))) for _ in range(nk)], key=lambda x: x[0])
            if lt > 1:
                keys = [(a[0], a[1], tuple(f32(rnd.uniform(-2, 2)) for _ in range(dim)), tuple(f32(rnd.uniform(-2, 2)) for _ in range(dim)))
                        for a in keys]
            t = W.track("scalar" if dim == 1 else "vec3", lt, GSEQ_NONE, keys)
            m.w32(rec + off, *m.r32(t, 7))           # 轨头 7 dword 整体拷进相机记录
            tr[name] = (lt, keys)
        off_e = [f32(rnd.uniform(-900, 900)) for _ in range(3)]
        off_t = [f32(rnd.uniform(-900, 900)) for _ in range(3)]
        m.wf(rec + 0x70, *off_e)
        m.wf(rec + 0xB4, *off_t)
        M = [f32(rnd.uniform(-1, 1)) for _ in range(9)] + [f32(rnd.uniform(-500, 500)) for _ in range(3)]
        m.wf(stack, *M)
        m.w32(W.node + 0x60, 0)
        m.w32(W.slot, 0, 0, 0)
        writes.clear()
        m.call(E_CAM, args=(state, cam_obj), ecx=W.ctx, edx=rec)
        n_d += 1

        def samp(name, default):
            if name not in tr:
                return list(default), False
            lt, keys = tr[name]
            v, ap = CDP.eng_sample("KGTR" if len(keys[0][1]) == 3 else "KGAO", (lt, GSEQ_NONE, to_cdp(keys)), 0, 1000, time, 0, [],
                                   tuple(default))
            return (list(v) if v is not None else list(default)), ap
        # 可见度＝状态槽[0]：标量采样器 FUN_6f77a940 只在「轨有键 ∧ ¬(已求值旗置位 ∧ 域内 n≤1)」时写出参；否则驻留
        kv_in_dom = sum(1 for kk in tr["KCVS"][1] if 0 <= kk[0] <= 1000) if "KCVS" in tr else -1
        if "KCVS" in tr and not (fl & 1 and kv_in_dom <= 1):
            vis = samp("KCVS", (1.0,))[0][0]
        else:
            vis = vis0
            n_res += 1
        exp_w = []
        if vis != 0.0:
            e, _ = samp("KCTR", (0.0, 0.0, 0.0))
            tg, _ = samp("KTTR", (0.0, 0.0, 0.0))
            rl, _ = samp("KCRL", (0.0,))
            exp_w = [("vec", 7, mat_vec(M, [e[i] + off_e[i] for i in range(3)]), 0),
                     ("vec", 8, mat_vec(M, [tg[i] + off_t[i] for i in range(3)]), 0), ("f32", 5, [rl[0]], None)]
        else:
            n_vis0 += 1
            n_gate0 += len(writes) == 0
        okw = len(writes) == len(exp_w) and all(
            w[0] == x[0] and w[1] == x[1] and (w[3] == x[3]) and closev(w[2], x[2], 3e-5, 5e-4)
            for w, x in zip(writes, exp_w))
        badc["不符"] += not okw
    L.append("  例数=%d 不符=%d；其中可见度驻留（采样器不写）%d 例、可见度==0 ⇒ 零写 %d/%d 例" % (n_d, badc["不符"], n_res, n_gate0, n_vis0))
    A(badc["不符"] == 0 and n_res > 0 and n_gate0 == n_vis0,
      "逐相机体：可见度＝状态槽[0]——KCVS 轨有键且采样器写时取其采样值（域内无键取缺省 1.0），否则取驻留值（构造初值 1.0f）；"
      "可见度==0 ⇒ 零写；否则 轨#7(eye)←(KCTR(t)+position)·M、轨#8(target)←(KTTR(t)+target)·M、轨#5(roll)←KCRL(t)（缺省 0）")
    L.append("")
    # ================= E =================
    L.append("E. 真档对拍：SEQS[0] 各时刻，引擎执行（FUN_6f77d3d0／d350 真实字节）vs 旧整轨路径（产品 sample_track／SceneCamera::animated_from 同构）")
    TIMES = (0, 33, 500, 1333, 2000, 5000, 10000, 16666, 20000, 25000, 30000, 33332)
    ANCHOR = {"MainMenu3d": {"Camera01": {"KCTR": (1, 13), "KTTR": (3, 32), "KCRL": (1, 11)}},
              "MainMenu3D_exp": {"Camera02good": {"KCTR": (1, 14), "KTTR": (1, 14)}}}
    seen = {}
    vecs = []
    diff_summary = []
    for name, cams_want in ANCHOR.items():
        arch, data = K.load(root, dict(K.MODELS)[name])
        cams = [c for p in _chunks(data, "CAMS") for c in parse_cams(p)]
        seqs = K.parse_seqs(_chunks(data, "SEQS")[0])
        gb = _chunks(data, "GLBS")
        glbs = list(struct.unpack("<%dI" % (len(gb[0]) // 4), gb[0])) if gb else []
        s0 = (seqs[0]["start"], seqs[0]["end"])
        L.append("  %s（%s）：相机 %d 台 %s；GLBS %d 条；SEQS[0]=%s[%d,%d)" % (
            name, arch, len(cams), ["%s" % c["name"] for c in cams], len(glbs), seqs[0]["name"], s0[0], s0[1]))
        for c in cams:
            desc = "  ".join("%s lt%d×%d%s" % (k, c["tracks"][k][0], len(c["tracks"][k][2]),
                                               "(g%d)" % c["tracks"][k][1] if c["tracks"][k][1] != GSEQ_NONE else "")
                             for k in ("KCTR", "KTTR", "KCRL", "KCVS") if k in c["tracks"])
            L.append("    %s pos=%s tgt=%s fov/far/near=%s 轨：%s" % (
                c["name"], [round(v, 3) for v in c["position"]], [round(v, 3) for v in c["target"]],
                [round(c["fov"], 6), c["far"], c["near"]], desc))
            for k in ("KCTR", "KTTR", "KCRL", "KCVS"):
                if k in c["tracks"]:
                    seen[(name, c["name"], k)] = (c["tracks"][k][0], len(c["tracks"][k][2]))
            if c["name"] not in cams_want:
                continue
            for k in ("KCTR", "KTTR"):
                if k not in c["tracks"]:
                    continue
                lt, gq, keys = c["tracks"][k]
                wkeys = [(t, tuple(v), tuple(tg[:3]), tuple(tg[3:])) if tg else (t, tuple(v)) for (t, v, tg) in keys]
                maxd = (0.0, None)
                rows = []
                for tm in TIMES:
                    if not (s0[0] <= tm < s0[1]):
                        continue
                    W.setup([s0], 0, tm, 0)
                    m.w32(W.slot, 0, 0, 0)
                    trk = W.track("vec3", lt, gq, wkeys)
                    m.wf(dflt, 0.0, 0.0, 0.0, 0.0)
                    m.call(E_V3, args=(W.ctx, W.slot, dflt, W.out), ecx=trk)
                    eng = m.rf(W.out, 3)
                    prod = list(CDP.prod_sample("KGTR", (lt, gq, keys), tm, glbs))
                    dl = math.sqrt(sum((a - b) ** 2 for a, b in zip(eng, prod)))
                    rows.append((tm, eng, prod, dl))
                    if dl > maxd[0]:
                        maxd = (dl, tm)
                    vecs.append((name, c["name"], k, tm, eng))
                nzero = sum(1 for r in rows if r[3] > 1e-4)
                diff_summary.append((name, c["name"], k, nzero, len(rows), maxd))
                L.append("    %s.%s（lt%d×%d）：SEQS[0] 内 %d 个时刻，旧路径与引擎 |Δ|>1e-4 的时刻 %d 个；最大 |Δ|=%.6g @t=%s" % (
                    c["name"], k, lt, len(keys), len(rows), nzero, maxd[0], maxd[1]))
                ink = [(t, tuple(val)) for (t, val, tg) in keys if s0[0] <= t <= s0[1]]
                L.append("      SEQS[0] 闭区间内键 %d 个（整轨首键 t=%d；区间内末键值＝首键值：%s）：%s%s" % (
                    len(ink), keys[0][0], "是" if ink and all(abs(a - b) < 1e-6 for a, b in zip(ink[-1][1], keys[0][1])) else "否",
                    " ".join("%d:(%g,%g,%g)" % (t, *v) if len(v) == 3 else "%d:%s" % (t, v) for t, v in ink[:8]),
                    " …" if len(ink) > 8 else ""))
                for tm, eng, prod, dl in rows[:5]:
                    L.append("      t=%-6d 引擎=(%.5f, %.5f, %.5f) 旧=(%.5f, %.5f, %.5f) |Δ|=%.6g" % (
                        tm, eng[0], eng[1], eng[2], prod[0], prod[1], prod[2], dl))
            for k in ("KCRL", "KCVS"):
                if k not in c["tracks"]:
                    continue
                lt, gq, keys = c["tracks"][k]
                wkeys = [(t, tuple(v)) for (t, v, tg) in keys]
                W.setup([s0], 0, s0[0], 0)
                m.w32(W.slot, 0, 0, 0)
                trk = W.track("scalar", lt, gq, wkeys)
                m.wf(dflt, 0.0 if k == "KCRL" else 1.0)
                m.call(E_SC, args=(W.ctx, W.slot, dflt, W.out), ecx=trk)
                L.append("    %s.%s（lt%d×%d）t=%d 引擎执行值=%.6g（缺省 %.1f；%s）" % (
                    c["name"], k, lt, len(keys), s0[0], m.rf(W.out), 0.0 if k == "KCRL" else 1.0,
                    "写 CCamera 轨 #5" if k == "KCRL" else "可见度门：0 ⇒ 本帧不更新相机"))
    L.append("  语料读数：%s" % {"%s.%s.%s" % k: v for k, v in sorted(seen.items())})
    A(seen[("MainMenu3d", "Camera01", "KCTR")] == (1, 13) and seen[("MainMenu3d", "Camera01", "KTTR")] == (3, 32)
      and seen[("MainMenu3d", "Camera01", "KCRL")] == (1, 11) and seen[("MainMenu3D_exp", "Camera02good", "KCTR")] == (1, 14)
      and seen[("MainMenu3D_exp", "Camera02good", "KTTR")] == (1, 14),
      "语料锚同 E-0235／E-0276：Camera01 KCTR lt1×13／KTTR lt3×32／KCRL lt1×11；Camera02good KCTR lt1×14／KTTR lt1×14")
    all_same = all(d[3] == 0 for d in diff_summary)
    A(max(d[3] for d in diff_summary) == 0, "两模型四条位移轨在 SEQS[0] 全部采样时刻，引擎执行值与旧整轨路径逐时刻相同（|Δ|≤1e-4）⇒ 该范围内现行承载等价；"
      "等价条件＝区间内末键值等于首键值（零向量）")
    A(True, "（读数节）旧路径与引擎在两模型四条位移轨上的差异见上表：%s" % (
        "全部时刻 |Δ|≤1e-4" if all_same else "存在非零差 ⇒ 不等价，按第 57 轮契约 2/3 定稿"))
    L.append("")

    # ================= F =================
    L.append("F. 验收向量（引擎执行读数，float32 位型；真档轨经 FUN_6f78a090 建帧范围后 FUN_6f77d3d0 采样）")
    nv = 0
    for name, cname, k, tm, eng in vecs:
        if tm in (0, 1333, 16666, 33332) and eng is not None:
            nv += 1
            L.append("  %s.%s.%s @t=%d ⇒ [%s]" % (name, cname, k, tm, " ".join(fbits(v) for v in eng)))
    A(nv >= 8, "验收向量 %d 条（写码窗按同输入对拍；容差建议 rel/abs 1e-5）" % nv)
    text = "\n".join(L) + "\n"
    tail = "-- 断言 %d/%d PASS\n" % (sum(asserts), len(asserts))
    if out_path:
        Path(out_path).write_text(text + tail, encoding="utf-8", newline="\n")
    print(text + tail, end="")
    print("summary-sha256=%s" % hashlib.sha256((text + tail).encode("utf-8")).hexdigest())
    return all(asserts)


def rnd_unit_quat(rnd):
    v = [rnd.gauss(0, 1) for _ in range(4)]
    n = math.sqrt(sum(x * x for x in v))
    return [f32(x / n) for x in v]


def _chunks(data, tag):
    return [p for t, p in K.chunks(data) if t == tag]


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
