#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279d 主探针（AUDIO-EV4 纯取证窗 2026-12-09）：e0279.md 增补沿留可静态四项清账——
  ① FUN_6f76a410 宿主 0x6fbee0d4（TSHashTable<CSplatKeys>）构造/惰建/装载/写方全链；
  ② FUN_6f33d2c0 两寄存器掩码站宿主语义（世界启动编排静音带）＋FUN_6f3208a0 两登记站回调宿主（SM 控制台命令族）；
  ③ 位字 bit3/bit9/bit5 门↔偏好键对位收口（消费站全表＋执行台三态联动）；
  ④ 第二站 A 回调 0x6f76c6d0 触发语义（FUN_6f77ba30 绘制期推进＋移除旗链）＋0x6f816458 宿主域（MDX '@@@@' 终校验）。
段组成：S1-S4 静态（e0279d_static）＋语料（Splats 表 Sound 列）＋执行台 T1-T9（e0279d_bench）。
钉值纪律：全部期望值机械引用真实字节/真实语料/真实执行读数（先跑后钉）。
用法：python -I probe_e0279d_audio_ev4.py [--write]
摘要：evidence/summaries/e0279d-audio-ev4.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import os
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279d_static as ST  # noqa: E402
import e0279d_bench as B  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279d-audio-ev4.txt")
out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def s_corpus(check, w):
    """Splats 表 Sound 列语料（真档覆盖序读）。"""
    import e0279c_corpus as C
    hdr, recs = C.slk_table(b"Splats\\SplatData.slk")
    sound = {}
    for r in recs:
        sound[r.get("Sound", "")] = sound.get(r.get("Sound", ""), 0) + 1
    check("c:splatdata-shape", len(recs) == 141 and hdr.get(30) == "Sound" and hdr.get(29) == "Water" and
          hdr.get(1) == "Name", "%d %s" % (len(recs), {k: hdr.get(k) for k in (1, 29, 30)}))
    check("c:splatdata-sound-dist", sound == {"NULL": 114, "AWBS": 13, "AWST": 13, "INIT": 1}, str(sound))
    ub = C.slk_table(b"Splats\\UberSplatData.slk")
    usound = {}
    for r in ub[1]:
        usound[r.get("Sound", "")] = usound.get(r.get("Sound", ""), 0) + 1
    check("c:ubersplatdata-sound", len(ub[1]) == 53 and usound == {"NULL": 52, "INIT": 1}, "%d %s" % (len(ub[1]), usound))
    w("语料：Splats\\SplatData.slk 141 行（Sound 列 {NULL 114, AWBS 13, AWST 13, INIT 1}＝带音 26 条全水面足迹族）；")
    w("  Splats\\UberSplatData.slk 53 行 Sound {NULL 52, INIT 1}（INIT 行 Sound=INIT 自名——勘正候选：增补⑪『全 NULL』）；")
    w("  贴花注册表 Sound 源=两库 Sound 列（SplatData 列映射 Sound→+0x78、UberSplatData Sound→+0x58，勘正候选：增补⑪『0x74/0x78 与 0x54/0x58 双槽』——0x74=Water 列槽）。")


def main():
    img = Image(DLL)
    check("s0:sha256", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    ST.s1_silence_band(img, check, w)
    ST.s1_console(img, check, w)
    ST.s2_splat_registry(img, check, w)
    ST.s3_consumers(img, check, w)
    ST.s4_callback_a(img, check, w)
    n_static = len(CHECKS)
    ok_static = all(ok for _n, ok in CHECKS)
    s_corpus(check, w)
    n_corpus = len(CHECKS)
    ok_corpus = all(ok for _n, ok in CHECKS[n_static:])
    B.t1_t4(check, w)
    B.t5_t6(check, w)
    B.t7_category_word(check, w)
    B.t8_gates(check, w)
    B.t9_mdx_validator(check, w)
    ok_emu = all(ok for _n, ok in CHECKS[n_corpus:])
    ok_all = all(ok for _n, ok in CHECKS)
    w("")
    w("自检 %d/%d PASS；静态=%s 语料=%s 执行台=%s" % (
        sum(1 for _n, ok in CHECKS if ok), len(CHECKS), ok_static, ok_corpus, ok_emu))
    w("结论：")
    w("  ② FUN_6f33d2c0 13 站中两寄存器掩码站宿主＝FUN_6f1c7fe0 世界启动编排本体（勘正 12-09『存档带/回放带域』读法）：")
    w("    入口保存体 FUN_6f1bb270＝FUN_6f33a240 读位字 bit3 存局部→FUN_6f33d2c0(ecx=8,edx=0) 关 sfx；出口恢复体")
    w("    FUN_6f1bd9e0＝局部值回写（含异常展开函子 0x6f8bde40 尾跳）——世界启动全程 sfx 静音、退出/异常还原。")
    w("    FUN_6f3208a0 两登记站回调宿主＝控制台命令族（勘正）：FUN_6f3208a0(位序)＝SMDisable 处理函数（shl 掩码→")
    w("    FUN_6f3399d0）；注册体 FUN_6f179ce0（重建体 9 站 SM 命令族）／注销体 FUN_6f179e60（拆除体 9 回调）；分发体")
    w("    FUN_6f179230＝E-0328 Cheat native 落点；0x6f2ed604 站＝FUN_6f2ed5e0 类别位回调登记（0x6fbe5f50）＋bit3 补关；")
    w("    0x6f2981c8＝选项屏 music 位写；0x6f332149/0x6f33218f＝音乐/音效音量滑条站。")
    w("  ① FUN_6f76a410 宿主 0x6fbee0d4＝TSHashTable<CSplatKeys,HASHKEY_STRI>（RTTI 定谳）：构造双通道（静态初始化器")
    w("    0x6f018070＋CRT atexit 0x6f94d090）；宿主 {+0 虚表,+4 0x14,+8/+0xc MRU 自指,+0x10 链深缓存,+0x14 桶基（4 桶）,")
    w("    +0x24 掩码 -1 惰建}；节点 CSplatKeys {+8 哈希,+0x1c intern 名,+0x30/+0x35 双 5 字符 ext,+0x3c 记录}；查询")
    w("    FUN_6f76a410 两调用站全在 SPL/FPT 臂；GetOrAdd FUN_6f7682d0＝惰建 grow→FUN_6f7690b0 保桶（链深缓存>13 或")
    w("    掩码<0x1fff 时 FUN_6f765b80(2n+2)）→vt+4 节点工厂→MRU 重挂；写方 FUN_6f762ef0 成功段建节点+四域+双 ext，")
    w("    miss 支缺省节点（ext1=SUCK/ext2=NULL）；宿主惰建 FUN_6f765610（0x7cB+开 Splats\\SplatData+列映射：")
    w("    Sound 列→槽 0x78、Water 列→槽 0x74〔槽=4×1 基列号；2026-12-10 勘正：旧「Sound→0x74/0x78 双槽」＝列映射体")
    w("    edx→call→store 错位一格的解析伪影；与语料 hdr col29=Water/col30=Sound 互证〕，UberSplatData Sound→0x58、")
    w("    EndA→0x54〔旧「Sound→0x54/0x58 双槽」同勘〕）。执行台：ctor 布局读回/惰建/GetOrAdd/缺省支/扩容回环全真字节。")
    w("  ③ 位字消费站全表 22 引用＝写 2＋门 14＋机制 6：master bit3＝播放核/单位响应/通道总门/循环样本停/样本启动/")
    w("    循环帧重建/点击音两体/ack 组合；bit5＝ConstructingBuilding 包装＋ack 臂；bit9＝屏乐门（+0x6fb6949c 锁存）；")
    w("    类别门＝解析器首字 F bit4/A bit7/M·K bit6。执行台：FUN_6f33d2c0 7 掩码三态（位字终值全对＋联动差集链＋")
    w("    从动表 bit3→0xbc 级/0x400→or8/0x10→or2/0x20→or0x14/bit9→FUN_6f339290 音乐停链/bit0·2 零从动）＋消费门")
    w("    bc20/b890/b670/b330 真字节向量——E-0129 未决②位↔键面收口＝执行级。")
    w("  ④ 第二站 A 回调 0x6f76c6d0 触发语义定谳：安装宿主＝FUN_6f76c710（0x6F76C8C4..E7 七站：getter→")
    w("    FUN_6f7625e0 注册返 idx→getter→FUN_6f765260 取条目→[条目+0]=渲染对象外壳→push idx／edx=0x6f76c6d0→")
    w("    FUN_6f12fa50(ecx,edx,栈=idx)＝[ecx+0x98] 内容体门→尾跳 FUN_6f778410 写[内容体+0x3c]=回调/[+0x40]=条目下标；")
    w("    回调 imm32 全 .text 恰 1 站＝安装站 0x6F76C8E1；FUN_6f12fa50＝通用安装臂〔另一实参族 edx=0x6f183970＝")
    w("    E-0332⑥ 动画对象推进回调同臂〕）；触发＝绘制期序列时间推进体 FUN_6f77ba30 越界帧（模型带 [reg+0x3c]")
    w("    disp8 读后调形全 .text 恰 1 站 0x6f77baf4——E-0332 ⑥『[+0x3c] 回调』触发链闭合）；回调 A＝")
    w("    FUN_6f76e5c0(jmp FUN_6f766840) 会话带 getter（裸 ret 故 push ecx 的条目号穿为栈参）→")
    w("    FUN_6f764c00 上界门→[entries+idx*0x3c+0x34]=1→恒返 1；带驱动 FUN_6f7637e0 每趟 entry+0x34 非零→清旗＋")
    w("    FUN_6f04f1a0 释放渲染对象；绘制链 FUN_6f139ae0 返回值 xor 旗 bit0。⇒ +0x34＝移除请求旗（序列播完→请求移除）；渲染记录")
    w("    ctor FUN_6f75fd20 显式清 0（E-0297 增补未决⑦『+0x34 初值＝栈残差』勘正候选不成立）。执行台：真安装/越界帧触发/")
    w("    上界门/返 0 短路/负量支不触发/移除支释放全真字节。")
    w("    0x6f816458 宿主域＝MDX 二进制解析域（勘正候选：『他类双栈参 AL 判形』归属改述）——宿主 FUN_6f8163f0＝")
    w("    MDX 文档记录终校验（0x405/0x425/0x388 错误码走 FUN_6f7ff0d0；")
    w("    [ctx+0x104]&0x20000000 门→[ctx+0xcc] 回调（setter FUN_6f7fe360/getter FUN_6f7fe0e0，类标签 0x52530a0a 门）——")
    w("    与模型内容体每事件回调槽异类同偏移；[ctx+0xcc] 类域写面＝ctor 清零 0x6F7FD053＋setter（零 E8 调用方静态死支）")
    w("    ⇒ 静态面恒 0（MDX 静态面恒空回调）。")
    w("适用范围：静态字节＋真档语料＋uc_emu32 执行台（unicorn 指令语义器）；运行期听感与真设备输出归 TR-HARNESS。")
    text = "\n".join(out) + "\n"
    if WRITE:
        if not ok_all:
            print("SELFTEST FAIL — 拒写摘要")
            raise SystemExit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    else:
        sys.stdout.write(text)
    print("checks %d/%d" % (sum(1 for _n, ok in CHECKS if ok), len(CHECKS)))
    raise SystemExit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
