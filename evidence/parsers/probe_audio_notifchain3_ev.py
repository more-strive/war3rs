# -*- coding: utf-8 -*-
# AUDIO-NOTIFCHAIN3-EV 探针（audio 台账轮 108·probe_audio_notifchain3_ev.py）：e0291 轮 107 沿留①
# ＝尾调靶 FUN_6f0f3510 own-body 体级逐句（71B/22·域窗·e0278『增量尾处理体』域词承原样）
# ＝S0 基线＋轮 99/102/103/105/106/107 PIN 链 import（probe_audio_notifchain2_ev←notifchain←
#   shorttag←poolget←pooldeep←regchain2）
# ＝S1 tail extent 四重恒等 join（轮 107 PIN size71/count22/ret_cc9/pre9）＋sha＋边界
# ＝S2 全 22 条 SEQ 逐句落档（machine-formatted 零手抄）
# ＝S3 机械解＝增量尾处理派发体
#   （ecx=实例·空门 test/je→{+0x14,+0x18} 双域装载栈 8B 对／空→双 −1 哨兵＝e0278:299
#   双掩码对空哨兵同形 join→ecx=[0x6fbc5fb0]＝JASS 会话管理器对象指针（e0269:65/e0211
#   既档钉·引用即闭）→call 0x6f107f80(3,&对,arg1)·ret 4）
# ＝S4 转发垫 0x6f107f80 own-body 新钉（11B 条形＝eax=[ecx+0x254] 槽读＝e0211:972 既档
#   join〔+0x254=0x6f0307e0 Z7 覆写域〕·fastcall→thiscall 转发 (ecx=[ebp+8],edx=[ebp+0xc],
#   stack [ebp+0x10])·空槽 ret 0xc 直回·census E8 恰 5 站）
# ＝S5 census 封口＝tail E8 恰 1 站 0x6f0f32d3＝孪生体尾调独占（轮 107 PIN live join·
#   idx67 站逐位）·E9/dw 0
# ＝S6 族形 census＝0x6f0f34 系四联同构派发体 {0x6f0f3470/0x6f0f34c0/0x6f0f3510/0x6f0f3560}
#   各 71B/22 ret_cc9·间隔 0x50·常量变体机读（push 2/push 3 形）＋第五站 0x6f10ab5c 登记
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-notifchain-ev-r106/（recon5→facts5/facts6→gen_probe3）自
#   Game.dll 机械读数注入零手抄；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_notifchain2_ev as P107  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-notifchain3-ev.txt")
NL = chr(10)

R96 = P107.R96
data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
CENSUS = P107.CENSUS

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


FT = 0x6F0F3510


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99/102/103/105/106/107"
         " PIN 链 import（1074 池柄/短码/通知链/孪生锚）复用零手抄")

    # ---- S1 tail extent 四重恒等 ----
    bf = R96.body_facts(FT)
    chk(bf["start"] == FT and bf["iend"] == 0x6f0f3557 and bf["size"] == 71
        and bf["count"] == 22 and bf["kind"] == "ret_cc9" and bf["pre_cc"] == 9,
        "S1 tail extent round-107 PIN identity")
    chk(bf["sha256"] == '7e3124b64801d949da66423f644e91a5dc44510754224bb0e752eb1e99e1e75c', "S1 tail sha")
    chk(rb(FT - 8, 8) == bytes([0xCC]) * 8, "S1 prev8 cc wall")
    chk(rb(bf["iend"], 9) == bytes([0xCC]) * 9, "S1 next cc wall 9B to 0x6f0f3560")
    chk(rb(0x6F0F3560, 3) == bytes([0x55, 0x8B, 0xEC]), "S1 next body 0x6f0f3560 prologue")
    emit("[S1] 尾调靶 0x6f0f3510 机读 extent＝[0x6f0f3510,0x6f0f3557) 71B/22 ret_cc9 pre_cc9"
         " sha 7e3124b64801d949…＝**轮 107 extent PIN 四重恒等 join**（size/count/kind/pre_cc）"
         "＝前邻 cc9/后继 cc18→0x6f0f3560 经典序言＝边界自证")
    emit("[S2] 尾调靶 0x6f0f3510 全 22 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (kk, a, h, m, o)
                 for kk, (a, h, m, o) in enumerate(bf["seq"])))

    # ---- S3 机械解 ----
    idx = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bf["seq"])}
    chk(idx[0][2:] == ('push', 'ebp'), "T i0 push ebp")
    chk(idx[1][2:] == ('mov', 'ebp, esp'), "T i1 mov ebp, esp")
    chk(idx[2][2:] == ('sub', 'esp, 0xc'), "T i2 sub esp, 0xc")
    chk(idx[3][2:] == ('test', 'ecx, ecx'), "T i3 test ecx, ecx")
    chk(idx[4][2:] == ('je', '0x6f0f3528'), "T i4 je 0x6f0f3528")
    chk(idx[5][2:] == ('mov', 'eax, dword ptr [ecx + 0x14]'), "T i5 mov eax, dword ptr [ecx + 0x14]")
    chk(idx[6][2:] == ('mov', 'dword ptr [ebp - 0xc], eax'), "T i6 mov dword ptr [ebp - 0xc], eax")
    chk(idx[7][2:] == ('mov', 'eax, dword ptr [ecx + 0x18]'), "T i7 mov eax, dword ptr [ecx + 0x18]")
    chk(idx[8][2:] == ('mov', 'dword ptr [ebp - 8], eax'), "T i8 mov dword ptr [ebp - 8], eax")
    chk(idx[9][2:] == ('jmp', '0x6f0f3536'), "T i9 jmp 0x6f0f3536")
    chk(idx[10][2:] == ('mov', 'dword ptr [ebp - 8], 0xffffffff'), "T i10 mov dword ptr [ebp - 8], 0xffffffff")
    chk(idx[11][2:] == ('mov', 'dword ptr [ebp - 0xc], 0xffffffff'), "T i11 mov dword ptr [ebp - 0xc], 0xffffffff")
    chk(idx[12][2:] == ('push', 'dword ptr [ebp + 8]'), "T i12 push dword ptr [ebp + 8]")
    chk(idx[13][2:] == ('mov', 'ecx, dword ptr [0x6fbc5fb0]'), "T i13 mov ecx, dword ptr [0x6fbc5fb0]")
    chk(idx[14][2:] == ('lea', 'eax, [ebp - 0xc]'), "T i14 lea eax, [ebp - 0xc]")
    chk(idx[15][2:] == ('push', 'eax'), "T i15 push eax")
    chk(idx[16][2:] == ('push', '3'), "T i16 push 3")
    chk(idx[17][2:] == ('mov', 'dword ptr [ebp - 4], 0'), "T i17 mov dword ptr [ebp - 4], 0")
    chk(idx[18][2:] == ('call', '0x6f107f80'), "T i18 call 0x6f107f80")
    chk(idx[19][2:] == ('mov', 'esp, ebp'), "T i19 mov esp, ebp")
    chk(idx[20][2:] == ('pop', 'ebp'), "T i20 pop ebp")
    chk(idx[21][2:] == ('ret', '4'), "T i21 ret 4")
    emit("[S3] 尾调靶机械解＝**增量尾处理派发体**（e0278:1415『FUN_6f0f3510 增量尾处理体』"
         "域词承原样·Ipse/底层事件总线归属承原样）＝签名 (ecx=实例, [esp+4]=尾调实参"
         "〔孪生体恒 0〕)·ret 4＝sub esp,0xc 三局部槽→空门 test ecx/je→**{+0x14,+0x18}"
         " 双域装载栈 8B 连续对 {[ebp-0xc],[ebp-8]}**／实例空→**双 −1 哨兵**（e0278:299"
         " 双掩码对空哨兵同形 join）→[ebp-4]=0＝**ecx=[0x6fbc5fb0]＝JASS 会话管理器对象"
         "指针**（e0269:65『RNG 状态单例=*0x6fbc5fb0（JASS 会话管理器对象首域）』＋e0211"
         " 既档钉·引用即闭）→push [ebp+8]（透传尾调实参）·lea eax,&amp;对·push 3（常量）"
         "·call 0x6f107f80＝转发垫三栈参 (3, &amp;对, 实参)·ret 4")

    # ---- S4 转发垫 ----
    bfW = R96.body_facts(0x6F107F80)
    chk(bfW["start"] == 0x6F107F80 and bfW["size"] == 28 and bfW["count"] == 11
        and bfW["kind"] == 'ret_cc4' and bfW["pre_cc"] == 8, "S4 wrapper extent")
    chk(bfW["sha256"] == 'cf22871e256317d255ed9b8ba7f5ee34c54860f5f16a436580390ecee7d45478', "S4 wrapper sha")
    idxW = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bfW["seq"])}
    chk(idxW[2][2:] == ('mov', 'eax, dword ptr [ecx + 0x254]'), "W i2 mov eax, dword ptr [ecx + 0x254]")
    chk(idxW[3][2:] == ('test', 'eax, eax'), "W i3 test eax, eax")
    chk(idxW[4][2:] == ('je', '0x6f107f98'), "W i4 je 0x6f107f98")
    chk(idxW[5][2:] == ('push', 'dword ptr [ebp + 0x10]'), "W i5 push dword ptr [ebp + 0x10]")
    chk(idxW[6][2:] == ('mov', 'edx, dword ptr [ebp + 0xc]'), "W i6 mov edx, dword ptr [ebp + 0xc]")
    chk(idxW[7][2:] == ('mov', 'ecx, dword ptr [ebp + 8]'), "W i7 mov ecx, dword ptr [ebp + 8]")
    chk(idxW[8][2:] == ('call', 'eax'), "W i8 call eax")
    chk(idxW[9][2:] == ('pop', 'ebp'), "W i9 pop ebp")
    chk(idxW[10][2:] == ('ret', '0xc'), "W i10 ret 0xc")
    i8W, i9W, dwW = R96.callers_of(0x6F107F80)
    chk(sorted(hex(x) for x in i8W) == ['0x6f0f34ac', '0x6f0f34fc', '0x6f0f354c', '0x6f0f359c', '0x6f10ab5c'], "S4 wrapper census five stations")
    chk(len(i9W) == 0 and len(dwW) == 0, "S4 wrapper E9/dw zero")
    emit("[S4] 转发垫 0x6f107f80 own-body 本窗新钉＝[0x6f107f80,0x6f107f9c) 28B/"
         "11 ret_cc4 pre_cc8 sha cf22871e256317d2…＝**eax=[ecx+0x254] 槽读**"
         "（e0211:972 既档 join＝『[0x6fbc5fb0] 非空，其 +0x254＝0x6f0307e0（Z7 覆写的运行"
         "期』）→test/je 空槽直回 ret 0xc＝fastcall→thiscall **转发形 (ecx=[ebp+8],"
         " edx=[ebp+0xc], stack [ebp+0x10])**＝call eax＝派发至 [[JASS 会话单例+0x254]]"
         "（ecx=3, edx=&amp;对, stack 实参）＝census E8 恰 5 站 {0x6f0f34ac/0x6f0f34fc/"
         "0x6f0f354c/0x6f0f359c/0x6f10ab5c}·E9/dw 0")

    # ---- S5 census 封口 ----
    i8, i9, dw = R96.callers_of(FT)
    chk(sorted(hex(x) for x in i8) == ['0x6f0f32d3'], "S5 tail E8 = twin exclusive")
    chk(len(i9) == 0 and len(dw) == 0, "S5 tail E9/dw zero")
    bf7 = R96.body_facts(0x6F0F3220)
    chk(bf7["count"] == 73 and bf7["iend"] == 0x6F0F32E0 and bf7["kind"] == "ret_true_pad",
        "S5 twin committed PIN live join")
    idx7 = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(bf7["seq"])}
    chk(idx7[67][0] == 0x6F0F32D3 and idx7[67][2:] == ("call", "0x6f0f3510"),
        "S5 twin tail station 0x6f0f32d3 identity")
    emit("[S5] census 三通道封口＝尾调靶 E8 恰 1 站 0x6f0f32d3＝**孪生体尾调独占**（轮 107"
         " PIN live join＝twin 73 条恒等＋idx67 站址逐位）·E9 0·dw 0＝**twin→尾调靶单通道"
         "封口**＝链全模型＝孪生体版本过滤遍历毕→逐实例尾调 FUN_6f0f3510(实例,0)→"
         "实例 {+0x14,+0x18} 域对（或双 −1 哨兵）→0x6f107f80 转发垫→[[JASS 会话单例"
         "+0x254]](3,&amp;对,0)＝**通知链下游终端＝JASS 会话管理器派发站**（e0211:972 既档）")

    # ---- S6 族形 census ----
    fam = []
    for va in (0x6F0F3470, 0x6F0F34C0, 0x6F0F3510, 0x6F0F3560):
        bfF = R96.body_facts(va)
        fam.append((hex(va), bfF["size"], bfF["count"], bfF["kind"]))
        chk(bfF["size"] == 71 and bfF["count"] == 22 and bfF["kind"] == "ret_cc9",
            "S6 family body %s 71B/22" % hex(va))
    push2 = [ (m, o) for a, h, m, o in R96.body_facts(0x6F0F3470)["seq"]
              if m == "push" and o == "2" ]
    push3 = [ (m, o) for a, h, m, o in bf["seq"] if m == "push" and o == "3" ]
    chk(len(push2) == 1 and len(push3) == 1, "S6 family constant variants 2/3")
    emit("[S6] 族形 census＝**0x6f0f34 系四联同构派发体族** {%s}＝各 71B/22 ret_cc9·"
         "间隔 0x50·常量变体机读（0x6f0f3470＝push 2 变体·0x6f0f3510＝push 3 变体·"
         "0x6f0f34c0/0x6f0f3560 常量装配形差异如实）＝wrapper 五站中四站各落一族体"
         " {0x6f0f34ac∈0x6f0f3470·0x6f0f34fc∈0x6f0f34c0·0x6f0f354c∈0x6f0f3510·"
         "0x6f0f359c∈0x6f0f3560}＋第五站 0x6f10ab5c（0x6f10a 系邻域站·宿主归容沿留）"
         "＝族逐句展开承沿留（非本刀面）" % json.dumps([f[0] for f in fam]))

    # ---- 沿留 ----
    emit("[沿留] ①0x6f107f80 转发垫五站宿主归容（0x6f10ab5c 站·域窗按需）②0x6f0f34 系族"
         "四体常量差异逐句（2/3/…变体·族域窗按需）③[[JASS 会话单例+0x254]] 派发靶 0x6f0307e0"
         " own-body（e0211:972 既档·Ipse/事件总线归属窗承原样）④实例 {+0x14,+0x18} 域写方"
         "（注册域窗）⑤轮 107 沿留②③④＋各轮承原样＋运行期件他机承原样")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
