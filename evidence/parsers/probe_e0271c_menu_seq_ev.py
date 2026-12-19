# -*- coding: utf-8 -*-
"""MENU-E0341SEQ-EV（menu 台账 R520；E-0271 增补·SEQ-EV＋E-0238 增补·链引证）探针。

任务面＝menu 台账第 118 轮（M-MISC-W1）沿留移交四件（R518/R519 未消费）：
①E-0271 未决②销案裁定（交界注记引证闭合）＋未决①=P3 网络域沿留界定（不自取）；
②tag 构造器三体 0x6f847440/0x6f845d60/0x6f84ab40＋FUN_6f8401f0 注册体＋FUN_6f04f010
  单例写 own-body 出口语义级（＋FUN_6f8455b0 空体/FUN_6f0572e0 薄壳/工厂 FUN_6f840080
  全站/getter FUN_6f04efb0 27B；十站普查 join e0338④）；
③arm_wait 定时器屏绑定钉值＝obj=CLoading=屏 1（到期直投 obj 槽3·无表查）
  ＋param=0 勘正候选（M-MISC-W1「case1 以 this 为 param」读法与字节相反）；
④FUN_6f1837e0 desc 体销案引证（battle 台账 R478/R493 既档 join＋机读复钉）＋
  FUN_6f186590 序列表定位链公式指令级闭合（e0238 增补 MENU-EV3 公式 token）。
零桥 capstone＋PE 直读；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 REA job。
运行：python -I evidence/parsers/probe_e0271c_menu_seq_ev.py --write|--check
摘要：evidence/summaries/e0271c-menu-seq-ev.txt（--write/--check 双跑逐字节同哈希）。
PIN 全部由 build_seq_probe.py 自 Game.dll 机械读数注入（SEQ 全表零手抄）；档案断言
（e0271/e0238/e0287/e0338/e0341/tr 台账 claim）为模板字面量，与机读对拍。
"""
import hashlib
import importlib.util
import io
import json
import os
import struct
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8", newline="\n")

_spec = importlib.util.spec_from_file_location(
    "pehelper", os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe_e0324_doodad_audio_static.py"))
PH = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(PH)
import capstone

GAME = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_REL = os.path.join("evidence", "summaries", "e0271c-menu-seq-ev.txt")
MODE = sys.argv[1] if len(sys.argv) > 1 else "--check"

PINS = json.loads(r"""{"bodies":{"armwait_f2ed9d0":{"len":87,"nins":30,"seq":[["push","ebp"],["mov","ebp, esp"],["push","esi"],["mov","esi, ecx"],["cmp","dword ptr [esi + 0x1e4], 0"],["je","0x6f2eda22"],["cmp","dword ptr [esi + 0x168], 4"],["je","0x6f2eda22"],["push","1"],["call","0x6f2e72b0"],["mov","ecx, esi"],["call","0x6f09c6f0"],["mov","eax, dword ptr [esi]"],["mov","ecx, esi"],["push","1"],["call","dword ptr [eax + 0x1c]"],["movss","xmm1, dword ptr [ebp + 8]"],["xorps","xmm0, xmm0"],["comiss","xmm0, xmm1"],["jae","0x6f2eda22"],["push","0"],["push","esi"],["push","2"],["push","ecx"],["lea","ecx, [esi + 0x16c]"],["movss","dword ptr [esp], xmm1"],["call","0x6f7c0480"],["pop","esi"],["pop","ebp"],["ret","4"]],"tail":1865341479,"va":1865341392},"case1_f2d58b0":{"len":271,"nins":81,"seq":[["push","ebp"],["mov","ebp, esp"],["mov","eax, dword ptr [ebp + 8]"],["push","esi"],["mov","esi, ecx"],["mov","ecx, 0x4009007e"],["mov","edx, esi"],["push","dword ptr [eax + 0x10]"],["call","0x6f30fa20"],["cmp","dword ptr [esi + 0x168], 4"],["je","0x6f2d59b5"],["push","edi"],["call","0x6f154da0"],["fsub","dword ptr [esi + 0x1ec]"],["mov","ecx, dword ptr [esi + 0x18c]"],["fstp","dword ptr [ebp + 8]"],["call","0x6f0a3300"],["mov","edi, eax"],["test","edi, edi"],["je","0x6f2d5919"],["push","ecx"],["xor","edx, edx"],["mov","dword ptr [esp], 0x3f800000"],["mov","ecx, edi"],["call","0x6f18ed50"],["push","0"],["push","ecx"],["xor","edx, edx"],["mov","dword ptr [esp], 0"],["mov","ecx, edi"],["call","0x6f184f00"],["cmp","dword ptr [esi + 0x1e4], 0"],["movss","xmm0, dword ptr [esi + 0x1f0]"],["subss","xmm0, dword ptr [ebp + 8]"],["pop","edi"],["movss","dword ptr [ebp + 8], xmm0"],["je","0x6f2d59a5"],["call","0x6f30e910"],["test","eax, eax"],["je","0x6f2d5963"],["movss","xmm0, dword ptr [ebp + 8]"],["comiss","xmm0, dword ptr [0x6f950d84]"],["jbe","0x6f2d5963"],["push","ecx"],["mov","ecx, esi"],["movss","dword ptr [esp], xmm0"],["call","0x6f2ed9d0"],["mov","eax, 1"],["pop","esi"],["pop","ebp"],["ret","4"],["cmp","dword ptr [esi + 0x1e4], 0"],["je","0x6f2d59a5"],["call","0x6f30e910"],["test","eax, eax"],["je","0x6f2d597e"],["xorps","xmm0, xmm0"],["comiss","xmm0, dword ptr [ebp + 8]"],["jae","0x6f2d59ae"],["cmp","dword ptr [esi + 0x1e4], 0"],["je","0x6f2d59a5"],["call","0x6f30e910"],["test","eax, eax"],["jne","0x6f2d59a5"],["push","ecx"],["mov","ecx, esi"],["mov","dword ptr [esp], eax"],["call","0x6f2ed9d0"],["mov","eax, 1"],["pop","esi"],["pop","ebp"],["ret","4"],["push","2"],["mov","ecx, esi"],["call","0x6f2e72b0"],["mov","ecx, esi"],["call","0x6f2cdba0"],["mov","eax, 1"],["pop","esi"],["pop","ebp"],["ret","4"]],"tail":1865243071,"va":1865242800},"ctor_bnet_f847440":{"len":121,"nins":42,"seq":[["push","ebp"],["mov","ebp, esp"],["push","-1"],["push","0x6f93c461"],["mov","eax, dword ptr fs:[0]"],["push","eax"],["sub","esp, 8"],["push","esi"],["mov","eax, dword ptr [0x6fb6a774]"],["xor","eax, ebp"],["push","eax"],["lea","eax, [ebp - 0xc]"],["mov","dword ptr fs:[0], eax"],["mov","esi, ecx"],["push","0"],["push","0x190"],["push","0x6fa67628"],["push","0x7dc"],["call","0x6f120628"],["mov","dword ptr [ebp - 0x10], eax"],["mov","dword ptr [ebp - 0x14], eax"],["mov","dword ptr [ebp - 4], 0"],["test","eax, eax"],["je","0x6f8474a7"],["push","esi"],["mov","ecx, eax"],["call","0x6f846f30"],["mov","ecx, dword ptr [ebp - 0xc]"],["mov","dword ptr fs:[0], ecx"],["pop","ecx"],["pop","esi"],["mov","esp, ebp"],["pop","ebp"],["ret",""],["xor","eax, eax"],["mov","ecx, dword ptr [ebp - 0xc]"],["mov","dword ptr fs:[0], ecx"],["pop","ecx"],["pop","esi"],["mov","esp, ebp"],["pop","ebp"],["ret",""]],"tail":1870951609,"va":1870951488},"ctor_loop_f845d60":{"len":121,"nins":42,"seq":[["push","ebp"],["mov","ebp, esp"],["push","-1"],["push","0x6f93c131"],["mov","eax, dword ptr fs:[0]"],["push","eax"],["sub","esp, 8"],["push","esi"],["mov","eax, dword ptr [0x6fb6a774]"],["xor","eax, ebp"],["push","eax"],["lea","eax, [ebp - 0xc]"],["mov","dword ptr fs:[0], eax"],["mov","esi, ecx"],["push","0"],["push","0x8b"],["push","0x6fa6752c"],["push","0x6a8"],["call","0x6f120628"],["mov","dword ptr [ebp - 0x10], eax"],["mov","dword ptr [ebp - 0x14], eax"],["mov","dword ptr [ebp - 4], 0"],["test","eax, eax"],["je","0x6f845dc7"],["push","esi"],["mov","ecx, eax"],["call","0x6f845970"],["mov","ecx, dword ptr [ebp - 0xc]"],["mov","dword ptr fs:[0], ecx"],["pop","ecx"],["pop","esi"],["mov","esp, ebp"],["pop","ebp"],["ret",""],["xor","eax, eax"],["mov","ecx, dword ptr [ebp - 0xc]"],["mov","dword ptr fs:[0], ecx"],["pop","ecx"],["pop","esi"],["mov","esp, ebp"],["pop","ebp"],["ret",""]],"tail":1870945753,"va":1870945632},"ctor_npct_f84ab40":{"len":121,"nins":42,"seq":[["push","ebp"],["mov","ebp, esp"],["push","-1"],["push","0x6f93c9b1"],["mov","eax, dword ptr fs:[0]"],["push","eax"],["sub","esp, 8"],["push","esi"],["mov","eax, dword ptr [0x6fb6a774]"],["xor","eax, ebp"],["push","eax"],["lea","eax, [ebp - 0xc]"],["mov","dword ptr fs:[0], eax"],["mov","esi, ecx"],["push","0"],["push","0xc3"],["push","0x6fa676f8"],["push","0x6bc"],["call","0x6f120628"],["mov","dword ptr [ebp - 0x10], eax"],["mov","dword ptr [ebp - 0x14], eax"],["mov","dword ptr [ebp - 4], 0"],["test","eax, eax"],["je","0x6f84aba7"],["push","esi"],["mov","ecx, eax"],["call","0x6f84a360"],["mov","ecx, dword ptr [ebp - 0xc]"],["mov","dword ptr fs:[0], ecx"],["pop","ecx"],["pop","esi"],["mov","esp, ebp"],["pop","ebp"],["ret",""],["xor","eax, eax"],["mov","ecx, dword ptr [ebp - 0xc]"],["mov","dword ptr fs:[0], ecx"],["pop","ecx"],["pop","esi"],["mov","esp, ebp"],["pop","ebp"],["ret",""]],"tail":1870965689,"va":1870965568},"desc_f1837e0":{"len":162,"nins":63,"seq":[["push","esi"],["mov","esi, ecx"],["mov","al, byte ptr [esi]"],["cmp","al, 0xff"],["je","0x6f18386d"],["movzx","eax, al"],["cmp","eax, dword ptr [esi + 8]"],["jne","0x6f183856"],["inc","eax"],["lea","ecx, [esi + 4]"],["push","eax"],["call","0x6f184750"],["mov","al, byte ptr [esi + 1]"],["cmp","al, byte ptr [esi + 2]"],["jbe","0x6f183856"],["push","edi"],["movzx","edi, byte ptr [esi]"],["movzx","eax, al"],["cmp","edi, eax"],["jbe","0x6f183852"],["push","ebx"],["lea","ebx, [edi*8]"],["sub","ebx, edi"],["shl","ebx, 2"],["nop",""],["mov","ecx, dword ptr [esi + 0xc]"],["add","ecx, ebx"],["mov","eax, dword ptr [ecx - 0x1c]"],["mov","dword ptr [ecx], eax"],["mov","eax, dword ptr [ecx - 0x18]"],["mov","dword ptr [ecx + 4], eax"],["lea","eax, [ecx - 0x14]"],["add","ecx, 8"],["cmp","ecx, eax"],["je","0x6f183845"],["push","dword ptr [eax + 8]"],["push","dword ptr [eax + 4]"],["call","0x6f1844b0"],["movzx","eax, byte ptr [esi + 1]"],["dec","edi"],["sub","ebx, 0x1c"],["cmp","edi, eax"],["ja","0x6f183820"],["pop","ebx"],["inc","byte ptr [esi + 1]"],["pop","edi"],["mov","cl, byte ptr [esi]"],["test","cl, cl"],["je","0x6f183869"],["movzx","eax, byte ptr [esi + 2]"],["xor","edx, edx"],["inc","eax"],["div","dword ptr [esi + 8]"],["mov","byte ptr [esi + 2], dl"],["inc","cl"],["mov","byte ptr [esi], cl"],["movzx","eax, byte ptr [esi + 2]"],["lea","ecx, [eax*8]"],["sub","ecx, eax"],["mov","eax, dword ptr [esi + 0xc]"],["pop","esi"],["lea","eax, [eax + ecx*4]"],["ret",""]],"tail":1863858306,"va":1863858144},"factory_f840080":{"len":199,"nins":74,"seq":[["push","ebp"],["mov","ebp, esp"],["push","esi"],["mov","esi, ecx"],["mov","ecx, 0xe"],["push","edi"],["mov","edi, edx"],["call","0x6f04efb0"],["test","eax, eax"],["jne","0x6f84013c"],["call","0x6f8455b0"],["cmp","esi, 0x424e4554"],["je","0x6f8400d4"],["cmp","esi, 0x4c4f4f50"],["je","0x6f8400c6"],["cmp","esi, 0x5443504e"],["jne","0x6f840131"],["call","0x6f0572e0"],["mov","ecx, eax"],["call","0x6f84ab40"],["jmp","0x6f8400e0"],["call","0x6f0572e0"],["mov","ecx, eax"],["call","0x6f845d60"],["jmp","0x6f8400e0"],["call","0x6f0572e0"],["mov","ecx, eax"],["call","0x6f847440"],["mov","esi, eax"],["test","esi, esi"],["je","0x6f840131"],["mov","eax, dword ptr [esi]"],["mov","ecx, esi"],["push","ebx"],["mov","ebx, dword ptr [ebp + 8]"],["push","ebx"],["push","edi"],["call","dword ptr [eax + 4]"],["mov","edi, eax"],["cmp","edi, 1"],["je","0x6f840111"],["mov","edx, dword ptr [esi]"],["mov","ecx, esi"],["push","1"],["call","dword ptr [edx]"],["mov","dword ptr [ebx], 0"],["mov","eax, edi"],["pop","ebx"],["pop","edi"],["pop","esi"],["pop","ebp"],["ret","4"],["push","esi"],["mov","ecx, 0x6fbf018c"],["call","0x6f8401f0"],["mov","edx, esi"],["mov","ecx, 0xe"],["call","0x6f04f010"],["pop","ebx"],["mov","eax, edi"],["pop","edi"],["pop","esi"],["pop","ebp"],["ret","4"],["pop","edi"],["mov","eax, 4"],["pop","esi"],["pop","ebp"],["ret","4"],["pop","edi"],["mov","eax, 6"],["pop","esi"],["pop","ebp"],["ret","4"]],"tail":1870922055,"va":1870921856},"getter_f04efb0":{"len":27,"nins":12,"seq":[["push","esi"],["mov","esi, ecx"],["mov","ecx, dword ptr [0x6fbb8628]"],["call","0x6f158a30"],["test","eax, eax"],["je","0x6f04efc7"],["mov","eax, dword ptr [eax + esi*4]"],["pop","esi"],["ret",""],["xor","eax, eax"],["pop","esi"],["ret",""]],"tail":1862594507,"va":1862594480},"noop_f8455b0":{"len":1,"nins":1,"seq":[["ret",""]],"tail":1870943665,"va":1870943664},"registrar_f8401f0":{"len":226,"nins":81,"seq":[["push","ebp"],["mov","ebp, esp"],["mov","eax, dword ptr [ebp + 8]"],["push","esi"],["mov","esi, ecx"],["mov","eax, dword ptr [eax + 0xc]"],["test","eax, eax"],["jne","0x6f8402cd"],["call","0x6f1577e0"],["push","ebx"],["push","edi"],["jmp","0x6f840210"],["lea","ecx, [ecx]"],["inc","dword ptr [esi + 0x18]"],["mov","edi, dword ptr [esi + 0x18]"],["jne","0x6f840221"],["mov","dword ptr [esi + 0x1c], 1"],["jmp","0x6f840210"],["cmp","dword ptr [esi + 0x1c], 0"],["je","0x6f840261"],["lea","ecx, [esi + 0x20]"],["push","0"],["call","0x6f157840"],["mov","eax, dword ptr [esi + 0x34]"],["xor","ebx, ebx"],["test","eax, eax"],["jle","0x6f840253"],["lea","ebx, [ebx]"],["cmp","dword ptr [eax + 0xc], edi"],["je","0x6f84024e"],["mov","eax, dword ptr [eax + 8]"],["test","eax, eax"],["jg","0x6f840240"],["jmp","0x6f840253"],["mov","ebx, 1"],["push","0"],["lea","ecx, [esi + 0x20]"],["call","0x6f158460"],["test","ebx, ebx"],["jne","0x6f840210"],["mov","ebx, dword ptr [ebp + 8]"],["lea","ecx, [esi + 0x20]"],["push","1"],["mov","dword ptr [ebx + 0xc], edi"],["call","0x6f157840"],["mov","edx, dword ptr [ebx + 4]"],["add","ebx, 4"],["test","edx, edx"],["je","0x6f8402a4"],["mov","ecx, dword ptr [ebx + 4]"],["test","ecx, ecx"],["jg","0x6f840286"],["not","ecx"],["jmp","0x6f84028d"],["mov","eax, ebx"],["sub","eax, dword ptr [edx + 4]"],["add","ecx, eax"],["mov","dword ptr [ecx], edx"],["mov","ecx, dword ptr [ebx]"],["mov","eax, dword ptr [ebx + 4]"],["mov","dword ptr [ecx + 4], eax"],["mov","dword ptr [ebx], 0"],["mov","dword ptr [ebx + 4], 0"],["mov","edx, dword ptr [esi + 0x30]"],["lea","ecx, [esi + 0x20]"],["mov","dword ptr [ebx], edx"],["push","1"],["mov","eax, dword ptr [edx + 4]"],["mov","dword ptr [ebx + 4], eax"],["mov","eax, dword ptr [ebp + 8]"],["mov","dword ptr [edx + 4], eax"],["mov","dword ptr [esi + 0x30], ebx"],["call","0x6f158460"],["mov","ecx, esi"],["call","0x6f158440"],["mov","eax, edi"],["pop","edi"],["pop","ebx"],["pop","esi"],["pop","ebp"],["ret","4"]],"tail":1870922450,"va":1870922224},"setter_f04f010":{"len":27,"nins":12,"seq":[["push","esi"],["push","edi"],["mov","edi, ecx"],["mov","esi, edx"],["mov","ecx, dword ptr [0x6fbb8628]"],["call","0x6f158a30"],["test","eax, eax"],["je","0x6f04f028"],["mov","dword ptr [eax + edi*4], esi"],["pop","edi"],["pop","esi"],["ret",""]],"tail":1862594603,"va":1862594576},"shell_f0572e0":{"len":7,"nins":2,"seq":[["xor","ecx, ecx"],["jmp","0x6f04efb0"]],"tail":1862628071,"va":1862628064},"slot3_f2d1f00":{"len":53,"nins":22,"seq":[["push","ebp"],["mov","ebp, esp"],["mov","edx, dword ptr [ebp + 8]"],["mov","eax, dword ptr [edx + 8]"],["sub","eax, 0"],["je","0x6f2d1f2c"],["dec","eax"],["je","0x6f2d1f23"],["dec","eax"],["je","0x6f2d1f1a"],["xor","eax, eax"],["pop","ebp"],["ret","4"],["call","0x6f2cdba0"],["pop","ebp"],["ret","4"],["mov","dword ptr [ebp + 8], edx"],["pop","ebp"],["jmp","0x6f2d58b0"],["mov","dword ptr [ebp + 8], edx"],["pop","ebp"],["jmp","0x6f2da460"]],"tail":1865228085,"va":1865228032},"tcomplete_f2cdba0":{"len":59,"nins":17,"seq":[["push","esi"],["mov","esi, ecx"],["lea","ecx, [esi + 0x16c]"],["call","0x6f7c0420"],["cmp","dword ptr [esi + 0x1e4], 0"],["je","0x6f2cdbc9"],["call","0x6f30e910"],["test","eax, eax"],["je","0x6f2cdbc9"],["push","2"],["mov","ecx, esi"],["call","0x6f2e72b0"],["mov","ecx, dword ptr [esi + 0x1f4]"],["call","0x6f30ecf0"],["mov","eax, 1"],["pop","esi"],["ret",""]],"tail":1865210843,"va":1865210784},"tctor_f7c0290":{"len":23,"nins":5,"seq":[["mov","dword ptr [ecx + 4], 0"],["mov","eax, ecx"],["mov","dword ptr [ecx], 0x6fa5d8d4"],["mov","dword ptr [ecx + 0x14], 0"],["ret",""]],"tail":1870398119,"va":1870398096},"tdisarm_f7c0420":{"len":52,"nins":13,"seq":[["push","esi"],["mov","esi, ecx"],["mov","ecx, dword ptr [esi + 0x14]"],["test","ecx, ecx"],["je","0x6f7c0452"],["call","0x6f057790"],["mov","dword ptr [esi + 0x14], 0"],["mov","dword ptr [esi + 0x10], 0"],["mov","dword ptr [esi + 0x18], 0xffffffff"],["mov","dword ptr [esi + 0xc], 0"],["mov","dword ptr [esi + 8], 0"],["pop","esi"],["ret",""]],"tail":1870398548,"va":1870398496},"trearm_f7c0500":{"len":51,"nins":17,"seq":[["push","esi"],["mov","esi, ecx"],["mov","ecx, dword ptr [esi + 0x14]"],["test","ecx, ecx"],["je","0x6f7c0531"],["call","0x6f057790"],["push","dword ptr [esi + 0xc]"],["movss","xmm0, dword ptr [esi + 0x10]"],["push","dword ptr [esi + 8]"],["mov","dword ptr [esi + 0x14], 0"],["push","dword ptr [esi + 0x18]"],["push","ecx"],["mov","ecx, esi"],["movss","dword ptr [esp], xmm0"],["call","0x6f7c0480"],["pop","esi"],["ret",""]],"tail":1870398771,"va":1870398720},"tstart_f7c0480":{"len":85,"nins":27,"seq":[["push","ebp"],["mov","ebp, esp"],["push","esi"],["mov","esi, ecx"],["cmp","dword ptr [esi + 0x14], 0"],["je","0x6f7c0491"],["call","0x6f7c0420"],["movss","xmm0, dword ptr [ebp + 8]"],["comiss","xmm0, dword ptr [0x6f950d84]"],["jbe","0x6f7c04d0"],["push","ecx"],["mov","edx, esi"],["movss","dword ptr [esp], xmm0"],["mov","ecx, 0x6f7c0560"],["call","0x6f057d50"],["movss","xmm0, dword ptr [ebp + 8]"],["mov","dword ptr [esi + 0x14], eax"],["mov","eax, dword ptr [ebp + 0x14]"],["mov","dword ptr [esi + 0xc], eax"],["mov","eax, dword ptr [ebp + 0x10]"],["mov","dword ptr [esi + 8], eax"],["mov","eax, dword ptr [ebp + 0xc]"],["movss","dword ptr [esi + 0x10], xmm0"],["mov","dword ptr [esi + 0x18], eax"],["pop","esi"],["pop","ebp"],["ret","0x10"]],"tail":1870398677,"va":1870398592},"tthunk_f7c0560":{"len":67,"nins":21,"seq":[["mov","eax, dword ptr [edx + 0x18]"],["mov","dword ptr [0x6fb6a96c], eax"],["movss","xmm0, dword ptr [ecx]"],["mov","ecx, edx"],["movss","dword ptr [0x6fb6a974], xmm0"],["cmp","dword ptr [edx + 0xc], 0"],["push","esi"],["mov","esi, dword ptr [edx + 8]"],["jne","0x6f7c0587"],["call","0x6f7c0420"],["jmp","0x6f7c058c"],["call","0x6f7c0500"],["test","esi, esi"],["je","0x6f7c059c"],["mov","eax, dword ptr [esi]"],["mov","ecx, esi"],["push","0x6fb6a964"],["call","dword ptr [eax + 0xc]"],["mov","eax, 1"],["pop","esi"],["ret",""]],"tail":1870398883,"va":1870398816}},"census":{"ctor_bnet_f847440":{"e8":[1870921947],"e9":[]},"ctor_loop_f845d60":{"e8":[1870921933],"e9":[]},"ctor_npct_f84ab40":{"e8":[1870921919],"e9":[]},"factory":{"e8":[1865476026],"e9":[]},"getter":{"e8":[1862409529,1862409576,1862409609,1862410086,1862410165,1862410184,1862411525,1862427070,1862432603,1862435182,1862443206,1862443279,1862443378,1862443778,1862443922,1862444080,1862444226,1862444391,1862444454,1862444556,1862444633,1862444699,1862447792,1862627931,1862628092,1862628319,1862628475,1862628630,1862628796,1862628951,1862629116,1862629274,1862629435,1862629600,1862629825,1862630094,1862630288,1862630426,1862630593,1862630751,1862630943,1862631135,1862631327,1862631535,1864078025,1864078072,1864113348,1864113379,1864183352,1864216584,1864269749,1864269797,1864582283,1864665707,1864893211,1864893233,1864896587,1865412874,1865412952,1865412984,1865413054,1865445336,1865447479,1865463348,1865463381,1865463415,1865463449,1865463476,1865463502,1865463526,1865463552,1865463576,1865463600,1865463624,1865463648,1865463672,1865463696,1865463720,1865463744,1865463768,1865463792,1865463816,1865463840,1865464008,1865467157,1865468107,1865471432,1865471480,1865471509,1865471559,1865471655,1865471734,1865471781,1865471816,1865471877,1865471923,1865472072,1865472143,1865472280,1865472405,1865472461,1865472597,1865472636,1865472715,1865472805,1865472840,1865473676,1865473743,1865473829,1865473864,1865473912,1865473966,1865474092,1865474204,1865474316,1865474380,1865474449,1865474572,1865474635,1865474773,1865474821,1865474853,1865474921,1865474981,1865475013,1865475077,1865475116,1865475560,1865475659,1865476249,1865476328,1865476373,1865476440,1865476485,1865476517,1865476563,1865476696,1865476744,1865476792,1865476901,1865477336,1865477368,1865477422,1865477550,1865477672,1865477701,1865477797,1865477829,1865477861,1865477896,1865477952,1865478225,1865478440,1865478485,1865478526,1865478594,1865478795,1865478973,1865479525,1865479564,1865479628,1865479691,1865479740,1865479819,1865479912,1865480008,1865480040,1865480072,1865480112,1865480192,1865480366,1865480424,1865480476,1865480552,1865480622,1865480750,1865481035,1865483189,1865484046,1865484184,1865484252,1865484412,1865484552,1865484616,1865484697,1865484768,1865484863,1865485000,1865485064,1865485128,1865494736,1865794121,1865794201,1865794598,1865795289,1865795330,1865795625,1865795666,1865795721,1865795762,1865795833,1865795874,1865795961,1865796002,1865796297,1865796338,1865796425,1865796466,1865796537,1865796578,1865796649,1865796693,1865796942,1865796992,1865797145,1865797189,1865797297,1865797342,1865799434,1866181443,1866182537,1866192777,1866192916,1866217885,1866218684,1866377030,1866379227,1866449413,1866449560,1866449823,1866449984,1866565681,1867560656,1867590248,1867597473,1867770617,1868030903,1868347754,1868478459,1868690381,1868716823,1868728267,1868755843,1868767622,1868771174,1868790057,1868790106,1868790184,1868790254,1868790361,1868799383,1868804893,1868804917,1868805110,1868805149,1868820473,1868820553,1868820600,1868820674,1868820846,1868883523,1868895792,1868895999,1868899903,1868900040,1868900175,1868917495,1868958366,1869002866,1869003127,1869003166,1869045494,1869045563,1869045634,1869045744,1869055311,1869072722,1869078721,1869080943,1869081172,1869091129,1869091178,1869091257,1869091305,1869091353,1869091401,1869091449,1869091496,1869091528,1869091560,1869091592,1869091624,1869091656,1869091688,1869091720,1869091790,1869091881,1869092014,1869092142,1869092270,1869092398,1869092526,1869092617,1869132839,1869137062,1869137110,1869137158,1869137206,1869137254,1869137302,1869146747,1869146765,1869146891,1869146909,1869147035,1869147053,1869147179,1869147197,1869147323,1869147341,1869147467,1869147485,1869147573,1869156757,1869186325,1869186357,1869186389,1869186421,1869186453,1869186485,1869222522,1869222601,1869236400,1869248410,1869261511,1870528715,1870528779,1870532699,1870532763,1870532824,1870532872,1870532939,1870540078,1870540357,1870540776,1870540805,1870540888,1870540981,1870541224,1870541364,1870542565,1870542584,1870543112,1870543144,1870543184,1870543772,1870543819,1870543877,1870543912,1870554523,1870555099,1870556619,1870556792,1870559467,1870586548,1870595778,1870597873,1870919919,1870920245,1870920280,1870920564,1870920710,1870920885,1870920923,1870920949,1870921428,1870921487,1870921752,1870921870,1870922085,1870922138,1870922190,1870923118,1870923288,1870923943,1870924561,1870924613,1870924714,1870924826,1870925144,1870925209,1870925259,1870925304,1870925368,1870925414,1870925445,1870925477,1870925509,1870925595,1870925643,1870925691,1870925742,1870925800,1870925848,1870925877,1870925909,1870950854,1870950920,1871030772,1871111670,1871111905],"e9":[1862628066,1862631716,1865471861]},"noop":{"e8":[1870921883],"e9":[]},"registrar":{"e8":[1870922007],"e9":[]},"setter":{"e8":[1862432656,1862435231,1862655122,1862661699,1862662151,1870540379,1870920830,1870922019,1871032807,1871112295],"e9":[1870541029,1870541041]},"shell":{"e8":[1862431899,1862435906,1870208844,1870921912,1870921926,1870921940],"e9":[]}},"st":{"alpha":{"0x6f18659d":["8b7330","mov","esi, dword ptr [ebx + 0x30]"],"0x6f1865a0":["85f6","test","esi, esi"],"0x6f1865a2":["750a","jne","0x6f1865ae"],"0x6f1865a4":["d9ee","fldz",""],"0x6f1865ae":["81650cffffff00","and","dword ptr [ebp + 0xc], 0xffffff"],"0x6f186628":["e8b3d1ffff","call","0x6f1837e0"],"0x6f18662d":["8bd0","mov","edx, eax"],"0x6f186637":["81e1c00f0000","and","ecx, 0xfc0"],"0x6f186640":["890a","mov","dword ptr [edx], ecx"],"0x6f186652":["894a04","mov","dword ptr [edx + 4], ecx"],"0x6f18665b":["e880c6ffff","call","0x6f182ce0"],"0x6f186663":["83780c00","cmp","dword ptr [eax + 0xc], 0"],"0x6f186689":["a803","test","al, 3"],"0x6f18668d":["807b3401","cmp","byte ptr [ebx + 0x34], 1"],"0x6f186691":["7623","jbe","0x6f1866b6"],"0x6f1866b6":["d9ee","fldz",""],"0x6f1866c1":["8b550c","mov","edx, dword ptr [ebp + 0xc]"],"0x6f1866c4":["f6c230","test","dl, 0x30"],"0x6f1866d1":["e82abc0100","call","0x6f1a2300"],"0x6f1866d9":["f6c208","test","dl, 8"],"0x6f1866ed":["e84ed8ffff","call","0x6f183f40"],"0x6f1866f5":["c7460401000000","mov","dword ptr [esi + 4], 1"],"0x6f1866fc":["8b45f8","mov","eax, dword ptr [ebp - 8]"],"0x6f1866ff":["8b4010","mov","eax, dword ptr [eax + 0x10]"],"0x6f186702":["8b00","mov","eax, dword ptr [eax]"],"0x6f186704":["8d0cc500000000","lea","ecx, [eax*8]"],"0x6f18670b":["2bc8","sub","ecx, eax"],"0x6f18670d":["8b4330","mov","eax, dword ptr [ebx + 0x30]"],"0x6f186710":["8b4024","mov","eax, dword ptr [eax + 0x24]"],"0x6f186713":["f30f10448814","movss","xmm0, dword ptr [eax + ecx*4 + 0x14]"],"0x6f186719":["f30f114508","movss","dword ptr [ebp + 8], xmm0"]}},"v":{"ctor_bnet_f847440.tagptr":1873180200,"ctor_loop_f845d60.tagptr":1873179948,"ctor_npct_f84ab40.tagptr":1873180408,"desc_tail3":[["pop","esi"],["lea","eax, [eax + ecx*4]"],["ret",""]],"getter_bytes":"568bf18b0d2886bb6fe8729a100085c074058b04b05ec333c05ec3","getter_e9":[1862628066,1862631716,1865471861],"laun1_bytes":"e8001b0600","laun2_bytes":"e8cb140600","setter_bytes":"56578bf98bf28b0d2886bb6fe80f9a100085c074038934b85f5ec3","ss_call_bytes":"e8e1a3fdff"}}""")

EMIT_LINES = []
CHECKS = []


def emit(line=""):
    EMIT_LINES.append(line)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    emit("[{}] {}{}".format("PASS" if cond else "FAIL", name, ("  " + detail) if detail else ""))


data, base, secs = PH.load_pe(GAME)
sha = hashlib.sha256(data).hexdigest()
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

emit("==============================================================================")
emit("MENU-E0341SEQ-EV probe: e0271 export-semantic bodies + arm timer screen bind")
emit("+ seq locator chain citation closure (menu ledger R520)")
emit("target Game.dll sha256 = " + sha)
emit("==============================================================================")
check("S0.target.sha256", sha == GAME_DLL_SHA256, sha)


def rb(va, n):
    o = PH.va2off(secs, va)
    return data[o:o + n]


def r32(va):
    o = PH.va2off(secs, va)
    return struct.unpack_from("<I", data, o)[0] if o is not None else None


def cstr(va, maxlen=64):
    o = PH.va2off(secs, va)
    return data[o:o + maxlen].split(b"\0", 1)[0].decode("latin-1")


def decode_body(va, maxn=0x3000):
    """Linear walk; ends at first ret followed by cc-run/next-prologue, at a
    tail jump followed by cc-run (thunk bodies), or at the first int3 (cc pad)."""
    ins = []
    for i in md.disasm(rb(va, maxn), va):
        if i.mnemonic == "int3":
            return i.address, ins
        ins.append(i)
        nxt = rb(i.address + i.size, 3)
        wall = nxt[:1] == b"\xcc"
        pro = nxt[:3] in (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x56\x8b\xf2") or nxt[:2] in (b"\x55\x8b", b"\x8b\xff", b"\x56\x6a")
        if i.mnemonic == "ret" and (wall or pro):
            return i.address + i.size, ins
        if i.mnemonic == "jmp" and wall and i.address + i.size - va < 0x10:
            return i.address + i.size, ins
    return None, ins


BODY_SPECS = {
    # name -> (va, archive_claim_or_None)
    "setter_f04f010": (0x6F04F010, None),
    "registrar_f8401f0": (0x6F8401F0, None),
    "noop_f8455b0": (0x6F8455B0, (0x6F8455B1, 1, 1)),
    "shell_f0572e0": (0x6F0572E0, (0x6F0572E7, 7, 2)),
    "ctor_bnet_f847440": (0x6F847440, None),
    "ctor_loop_f845d60": (0x6F845D60, None),
    "ctor_npct_f84ab40": (0x6F84AB40, None),
    "factory_f840080": (0x6F840080, None),
    "getter_f04efb0": (0x6F04EFB0, (0x6F04EFCB, 27, 12)),
    "armwait_f2ed9d0": (0x6F2ED9D0, (0x6F2EDA27, 0x57, 30)),
    "tstart_f7c0480": (0x6F7C0480, None),
    "tthunk_f7c0560": (0x6F7C0560, None),
    "tdisarm_f7c0420": (0x6F7C0420, None),
    "trearm_f7c0500": (0x6F7C0500, None),
    "tctor_f7c0290": (0x6F7C0290, None),
    "slot3_f2d1f00": (0x6F2D1F00, (0x6F2D1F35, 53, 16)),
    "tcomplete_f2cdba0": (0x6F2CDBA0, None),
    "case1_f2d58b0": (0x6F2D58B0, None),
    "desc_f1837e0": (0x6F1837E0, (0x6F183882, 162, 63)),
}


def body_report(tag, va, claim):
    tail, ins = decode_body(va)
    blen = tail - va if tail else -1
    pin = PINS["bodies"][tag]
    ok_tail = tail == pin["tail"] and blen == pin["len"] and len(ins) == pin["nins"]
    det = "[0x%08x,0x%08x) %dB/%d insns (PIN %dB/%d)" % (va, tail or 0, blen, len(ins), pin["len"], pin["nins"])
    check("%s.extent" % tag, ok_tail, det)
    if claim is not None:
        ct, cl, cn = claim
        check("%s.claim" % tag, (tail, blen, len(ins)) == (ct, cl, cn),
              "archive claim tail=0x%08x %dB/%d insns" % (ct, cl, cn))
    seq_live = [[i.mnemonic, i.op_str] for i in ins]
    check("%s.seq" % tag, seq_live == pin["seq"],
          "full SEQ %d insns vs PIN (head %s)" % (len(ins), rb(va, 6).hex()))
    prev = rb(va - 1, 1)
    check("%s.prevcc" % tag, prev in (b"\xcc", b"\xc3"),
          "prev byte %s (cc pad or adjacent ret)" % prev.hex())
    return tail, ins


def census_of(va):
    res = {"e8": [], "e9": []}
    for nm, sva, vs, ro, rs in secs:
        if nm != ".text":
            continue
        blob = data[ro:ro + min(vs, rs)]
        for i in range(len(blob) - 5):
            b = blob[i]
            if b in (0xE8, 0xE9):
                r = struct.unpack_from("<i", blob, i + 1)[0]
                if sva + i + 5 + r == va:
                    res["e8" if b == 0xE8 else "e9"].append(sva + i)
    return res


def census_report(tag, va, pin_key):
    c = census_of(va)
    pin = PINS["census"][pin_key]
    dw = sum(1 for nm, sva, vs, ro, rs in secs
             if nm in (".text", ".rdata", ".data")
             for i in range(0, min(vs, rs) - 3)
             if struct.unpack_from("<I", data, ro + i)[0] == va)
    ok = c["e8"] == pin["e8"] and c["e9"] == pin["e9"]
    check("%s.census" % tag, ok,
          "E8=%d %s | E9=%d %s | dw=%d" % (len(c["e8"]), " ".join(hex(x) for x in c["e8"]),
                                           len(c["e9"]), " ".join(hex(x) for x in c["e9"]), dw))
    return c


def st_ins(va):
    o = PH.va2off(secs, va)
    for i in md.disasm(data[o:o + 16], va):
        return i
    return None


def st_check(tag, va, want_mn=None, want_op=None, want_bytes=None):
    i = st_ins(va)
    ok = i is not None
    if ok and want_mn:
        ok = ok and i.mnemonic == want_mn
    if ok and want_op is not None:
        ok = ok and i.op_str == want_op
    if ok and want_bytes:
        ok = ok and i.bytes.hex() == want_bytes
    check(tag, ok, "0x%08x %s %s [%s]" % (va, i.mnemonic if i else "?", i.op_str if i else "?",
                                          i.bytes.hex() if i else "?"))
    return i


# ================================================================ S1 factory
emit("")
emit("-- S1 factory FUN_6f840080 (branch stations + six exits; e0271b L1 join) --")
ft, f_ins = body_report("factory_f840080", 0x6F840080, None)
st_check("S1.getter.ecx", 0x6F840086, "mov", "ecx, 0xe", "b90e000000")
st_check("S1.getter.call", 0x6F84008E, "call", "0x6f04efb0")
st_check("S1.exists.jne", 0x6F840095, "jne", "0x6f84013c")
st_check("S1.exists.ret6", 0x6F84013D, "mov", "eax, 6", "b806000000")
st_check("S1.noop.call", 0x6F84009B, "call", "0x6f8455b0")
st_check("S1.tag.bnet", 0x6F8400A0, "cmp", "esi, 0x424e4554", "81fe54454e42")
st_check("S1.tag.loop", 0x6F8400A8, "cmp", "esi, 0x4c4f4f50", "81fe504f4f4c")
st_check("S1.tag.npct", 0x6F8400B0, "cmp", "esi, 0x5443504e", "81fe4e504354")
st_check("S1.thunk.npct", 0x6F8400B8, "call", "0x6f0572e0")
st_check("S1.ctor.npct", 0x6F8400BF, "call", "0x6f84ab40")
st_check("S1.thunk.loop", 0x6F8400C6, "call", "0x6f0572e0")
st_check("S1.ctor.loop", 0x6F8400CD, "call", "0x6f845d60")
st_check("S1.thunk.bnet", 0x6F8400D4, "call", "0x6f0572e0")
st_check("S1.ctor.bnet", 0x6F8400DB, "call", "0x6f847440")
st_check("S1.gate.vt4", 0x6F8400F0, "call", "dword ptr [eax + 4]")
st_check("S1.gate.arg3", 0x6F8400EE, "push", "ebx")
st_check("S1.gate.arg2", 0x6F8400EF, "push", "edi")
st_check("S1.gate.ok", 0x6F8400F8, "je", "0x6f840111")
st_check("S1.teardown.vt0", 0x6F840100, "call", "dword ptr [edx]")
st_check("S1.teardown.push1", 0x6F8400FE, "push", "1")
st_check("S1.teardown.arg3z", 0x6F840102, "mov", "dword ptr [ebx], 0")
st_check("S1.reg.call", 0x6F840117, "call", "0x6f8401f0")
st_check("S1.reg.ecx", 0x6F840112, "mov", "ecx, 0x6fbf018c", "b98c01bf6f")
st_check("S1.set.call", 0x6F840123, "call", "0x6f04f010")
st_check("S1.set.ecx", 0x6F84011E, "mov", "ecx, 0xe", "b90e000000")
st_check("S1.set.edx", 0x6F84011C, "mov", "edx, esi")
st_check("S1.ret.edi.a", 0x6F840108, "mov", "eax, edi")
st_check("S1.ret.edi.b", 0x6F840129, "mov", "eax, edi")
st_check("S1.unknown.ret4", 0x6F840132, "mov", "eax, 4", "b804000000")
emit("  exit table machine: exists->6 | unknown-tag/ctor-null/gate!=1->4(|gate code)| ok->reg+set->1")
check("S1.unknowntag.jmp", f_ins and any(i.mnemonic == "jne" and i.op_str == "0x6f840131" and i.address == 0x6F8400B6 for i in f_ins),
      "tag fallthrough jne 0x6f840131 -> eax=4 path")
c = census_report("S1.factory", 0x6F840080, "factory")
check("S1.factory.caller1", c["e8"] == [0x6F30E7BA] and not c["e9"],
      "single E8 caller 0x6f30e7ba (session-gen body FUN_6f30e610域)")
st_check("S1.caller.station", 0x6F30E7BA, "call", "0x6f840080")

# ================================================================ S2 registrar
emit("")
emit("-- S2 registrar FUN_6f8401f0 (own-body first record; idempotent key return) --")
rt, r_ins = body_report("registrar_f8401f0", 0x6F8401F0, None)
st_check("S2.gate.load", 0x6F8401F9, "mov", "eax, dword ptr [eax + 0xc]", "8b400c")
st_check("S2.gate.jne", 0x6F8401FE, "jne", "0x6f8402cd")
st_check("S2.lock", 0x6F840204, "call", "0x6f1577e0")
st_check("S2.cnt.inc", 0x6F840210, "inc", "dword ptr [esi + 0x18]")
st_check("S2.cnt.mov", 0x6F840213, "mov", "edi, dword ptr [esi + 0x18]")
st_check("S2.wrap.set", 0x6F840218, "mov", "dword ptr [esi + 0x1c], 1")
st_check("S2.dupscan.head", 0x6F840231, "mov", "eax, dword ptr [esi + 0x34]")
st_check("S2.dupscan.cmp", 0x6F840240, "cmp", "dword ptr [eax + 0xc], edi")
st_check("S2.dupscan.next", 0x6F840245, "mov", "eax, dword ptr [eax + 8]")
st_check("S2.shell.lock", 0x6F84022C, "call", "0x6f157840")
st_check("S2.shell.rel", 0x6F840258, "call", "0x6f158460")
st_check("S2.grant.key", 0x6F840269, "mov", "dword ptr [ebx + 0xc], edi", "897b0c")
st_check("S2.grant.lock", 0x6F84026C, "call", "0x6f157840")
st_check("S2.node.head", 0x6F8402AA, "mov", "dword ptr [ebx], edx")
st_check("S2.node.n2", 0x6F8402B1, "mov", "dword ptr [ebx + 4], eax")
st_check("S2.head.new", 0x6F8402BA, "mov", "dword ptr [esi + 0x30], ebx")
st_check("S2.grant.rel", 0x6F8402BD, "call", "0x6f158460")
st_check("S2.unlock", 0x6F8402C4, "call", "0x6f158440")
st_check("S2.ret.key", 0x6F8402C9, "mov", "eax, edi", "8bc7")
st_check("S2.ret4", 0x6F8402CF, "ret", "4", "c20400")
rmap = {i.address: i for i in r_ins}
check("S2.early.path", (rmap[0x6F8402CD].mnemonic, rmap[0x6F8402CE].mnemonic, rmap[0x6F8402CF].mnemonic)
      == ("pop", "pop", "ret"),
      "early-exit path 0x6f8402cd..cf = pop esi/pop ebp/ret 4 (eax holds [provider+0xc] from 0x6f8401f9)")
c2 = census_report("S2.registrar", 0x6F8401F0, "registrar")
check("S2.registrar.single", c2["e8"] == [0x6F840117] and not c2["e9"],
      "single E8 caller = factory success branch 0x6f840117; dword refs 0")
emit("  export semantics: [provider+0xc]!=0 -> early ret, eax=[provider+0xc] (existing key);")
emit("  else lock, ++counter key (wrap-flag dedup scan vs [reg+0x34] bucket chain),")
emit("  write [provider+0xc]=key, intrusive insert at [reg+0x30] head (node=&provider+4),")
emit("  unlock pair 0x6f1577e0/0x6f158440, return key. Idempotent registration.")

# ================================================================ S3 noop + S4 shell
emit("")
emit("-- S3 no-op FUN_6f8455b0 / S4 thin shell FUN_6f0572e0 (e0271b L1 join) --")
body_report("noop_f8455b0", 0x6F8455B0, (0x6F8455B1, 1, 1))
census_report("S3.noop", 0x6F8455B0, "noop")
body_report("shell_f0572e0", 0x6F0572E0, (0x6F0572E7, 7, 2))
check("S4.shell.bytes", rb(0x6F0572E0, 7).hex() == "33c9e9c97cffff",
      "xor ecx,ecx; jmp rel32 (7B) = " + rb(0x6F0572E0, 7).hex())
check("S4.shell.target", struct.unpack_from("<i", rb(0x6F0572E3, 4), 0)[0] + 0x6F0572E7 == 0x6F04EFB0,
      "jmp rel32 (field @0x6f0572e3) -> 0x6f04efb0 (getter)")
check("S4.shell.ccwall", rb(0x6F0572E7, 9) == b"\xcc" * 9, "cc pad 0x6f0572e7..0x6f0572ef")
census_report("S4.shell", 0x6F0572E0, "shell")

# ================================================================ S5 three ctors
emit("")
emit("-- S5 tag ctors x3 (121B/42 twin template; e0341 E22-1 / e0325 L10 join) --")
CTOR_CLAIMS = {
    "ctor_bnet_f847440": (0x7DC, "NetProviderBNET.cpp", 0x190, 0x6F846F30, 0x6F93C461, 0x6F8400DB),
    "ctor_loop_f845d60": (0x6A8, "NetProviderLOOP.cpp", 0x8B, 0x6F845970, 0x6F93C131, 0x6F8400CD),
    "ctor_npct_f84ab40": (0x6BC, "NetProviderLTCP.cpp", 0xC3, 0x6F84A360, 0x6F93C9B1, 0x6F8400BF),
}
for tag, (alloc, tagstr, flavor, subctor, seh, callsite) in CTOR_CLAIMS.items():
    va = BODY_SPECS[tag][0]
    emit("  -- %s --" % tag)
    body_report(tag, va, None)
    _t, cins = decode_body(va)
    seq = {i.address: i for i in cins}
    check("%s.alloc.size" % tag, seq[va + 0x34].op_str == hex(alloc),
          "push 0x%x (%d B alloc)" % (alloc, alloc))
    check("%s.alloc.tag" % tag, seq[va + 0x2F].op_str == hex(PINS["v"][tag + ".tagptr"])
          and cstr(PINS["v"][tag + ".tagptr"]) == tagstr,
          "push 0x%x = '%s'" % (PINS["v"][tag + ".tagptr"], tagstr))
    check("%s.alloc.flavor" % tag, seq[va + 0x2A].op_str == hex(flavor), "push 0x%x" % flavor)
    check("%s.alloc.call" % tag, seq[va + 0x39].mnemonic == "call" and seq[va + 0x39].op_str == "0x6f120628",
          "Storm!#401 alloc thunk")
    check("%s.subctor" % tag, seq[va + 0x52].mnemonic == "call" and seq[va + 0x52].op_str == hex(subctor),
          "sub-ctor call -> 0x%x" % subctor)
    check("%s.seh" % tag, seq[va + 5].op_str == hex(seh), "SEH handler push 0x%x" % seh)
    check("%s.cookie" % tag, seq[va + 0x15].bytes.hex() == "a174a7b66f",
          "GS cookie mov eax,[0x6fb6a774] + xor eax,ebp")
    check("%s.fail" % tag, seq[va + 0x67].mnemonic == "xor" and seq[va + 0x67].op_str == "eax, eax",
          "alloc-null -> xor eax,eax; ret (return 0)")
    cc = census_report("S5." + tag, va, tag)
    check("%s.callsite" % tag, cc["e8"] == [callsite], "single caller = factory branch 0x%x" % callsite)
emit("  sub-ctor vft write stations + RTTI (provider class identity):")
for tag, vst, vtb, vt, cls in (
        ("bnet", 0x6F846F70, "c7068075a66f", 0x6FA67580, ".?AVNetProviderBNET@Net@@"),
        ("loop", 0x6F8459B0, "c7068474a66f", 0x6FA67484, ".?AVNetProviderLOOP@Net@@"),
        ("npct", 0x6F84A3A0, "c7065476a66f", 0x6FA67654, ".?AVNetProviderLTCP@Net@@")):
    st_check("S5.vft." + tag, vst, "mov", "dword ptr [esi], " + hex(vt), vtb)
    col = r32(vt - 4)
    td = r32(col + 12) if col else 0
    nm = rb(td + 8, 32).split(b"\0", 1)[0].decode("latin-1") if td else ""
    check("S5.rtti." + tag, nm == cls, "vt 0x%x COL->TD '%s'" % (vt, nm))
check("S5.bnet.second.field", st_ins(0x6F8470CA).bytes.hex() == "c7068075a66f",
      "e0341 E22-1 second station 0x6f8470cc = imm32 FIELD addr (insn start 0x6f8470ca, field=start+2)")

# ================================================================ S6 getter+setter
emit("")
emit("-- S6 singleton accessors (e0338 fact4 two-level algebra join) --")
body_report("getter_f04efb0", 0x6F04EFB0, (0x6F04EFCB, 27, 12))
check("S6.getter.bytes", rb(0x6F04EFB0, 27).hex() == PINS["v"]["getter_bytes"],
      "27B body = " + rb(0x6F04EFB0, 27).hex())
st_check("S6.getter.tls", 0x6F04EFB3, "mov", "ecx, dword ptr [0x6fbb8628]")
st_check("S6.getter.wrap", 0x6F04EFB9, "call", "0x6f158a30")
st_check("S6.getter.read", 0x6F04EFC2, "mov", "eax, dword ptr [eax + esi*4]", "8b04b0")
cg = census_report("S6.getter", 0x6F04EFB0, "getter")
check("S6.getter.e9set", cg["e9"] == PINS["v"]["getter_e9"], "E9 tail-jumps incl 0x6f0572e2 (shell)")
emit("  getter E8 total = %d (e0338 imm-form census {0x5x28,0xd x220,0xe x39} is a different" % len(cg["e8"]))
emit("  counting basis; no contradiction)")
body_report("setter_f04f010", 0x6F04F010, None)
check("S6.setter.bytes", rb(0x6F04F010, 27).hex() == PINS["v"]["setter_bytes"],
      "27B body = " + rb(0x6F04F010, 27).hex())
st_check("S6.setter.idx", 0x6F04F012, "mov", "edi, ecx")
st_check("S6.setter.val", 0x6F04F014, "mov", "esi, edx")
st_check("S6.setter.write", 0x6F04F025, "mov", "dword ptr [eax + edi*4], esi", "8934b8")
st_check("S6.setter.swallow", 0x6F04F023, "je", "0x6f04f028", "7403")
cs = census_report("S6.setter", 0x6F04F010, "setter")
check("S6.setter.count10", len(cs["e8"]) == 10, "setter E8 = 10 (e0338 census join)")
xe = [s for s in cs["e8"] if s in (0x6F840123, 0x6F85B1E7, 0x6F86E867)]
check("S6.setter.slot0xe3", xe == [0x6F840123, 0x6F85B1E7, 0x6F86E867],
      "0xe x3 join = {factory 0x6f840123, 0x6f85b1e7, 0x6f86e867}")
for h, s in ((0x6F85B1E0, 0x6F85B1E7), (0x6F86E860, 0x6F86E867)):
    head = rb(h, 3)
    check("S6.host.%08x" % h, h <= s and s - h == 7 and st_ins(h) is not None,
          "e0338 reverse-index host 0x%08x (head %s, non-standard-prologue family) contains station 0x%08x at +7"
          % (h, head.hex(), s))
check("S6.installd.mov", rb(0x6F02819A, 5).hex() == "b90d000000",
      "mov ecx,0xd @0x6f02819a (e0338 install-station form) + call @0x6f02819f")
check("S6.e0204.site", 0x6F027790 in cs["e8"], "e0204 raw station 0x6f027790 IN setter E8 census")

# ================================================================ S7 arm timer chain
emit("")
emit("-- S7 arm_wait timer chain (face3: screen binding + param correction) --")
body_report("armwait_f2ed9d0", 0x6F2ED9D0, (0x6F2EDA27, 0x57, 30))
st_check("S7.gate.load", 0x6F2ED9D6, "cmp", "dword ptr [esi + 0x1e4], 0")
st_check("S7.gate.state", 0x6F2ED9DF, "cmp", "dword ptr [esi + 0x168], 4")
st_check("S7.step1.state", 0x6F2ED9EA, "call", "0x6f2e72b0")
st_check("S7.step2.cap", 0x6F2ED9F1, "call", "0x6f09c6f0")
st_check("S7.step3.vt1c", 0x6F2ED9FC, "call", "dword ptr [eax + 0x1c]")
st_check("S7.rem.gate", 0x6F2EDA0A, "jae", "0x6f2eda22")
st_check("S7.arm.push0", 0x6F2EDA0C, "push", "0")
st_check("S7.arm.pushobj", 0x6F2EDA0E, "push", "esi")
st_check("S7.arm.pushtag", 0x6F2EDA0F, "push", "2", "6a02")
st_check("S7.arm.lea", 0x6F2EDA12, "lea", "ecx, [esi + 0x16c]", "8d8e6c010000")
st_check("S7.arm.delay", 0x6F2EDA18, "movss", "dword ptr [esp], xmm1")
st_check("S7.arm.call", 0x6F2EDA1D, "call", "0x6f7c0480")
emit("  arm stack = {delay=remaining, tag=2, obj=this(CLoading), param=0} ->")
emit("  field map {+0x10 delay, +0x18 tag, +8 obj, +0xc param} (M-MISC-W1 param!=0 claim")
emit("  reversed: machine truth param=0 -> expiry takes DISARM branch) = correction candidate")
body_report("tstart_f7c0480", 0x6F7C0480, None)
st_check("S7.st.pre", 0x6F7C0486, "cmp", "dword ptr [esi + 0x14], 0")
st_check("S7.st.pre.disarm", 0x6F7C048C, "call", "0x6f7c0420")
st_check("S7.st.delaygate", 0x6F7C0496, "comiss", "xmm0, dword ptr [0x6f950d84]")
check("S7.st.gate.zero", rb(0x6F950D84, 4) == b"\x00\x00\x00\x00", "[0x6f950d84] = 0.0f")
st_check("S7.st.thunk", 0x6F7C04A7, "mov", "ecx, 0x6f7c0560", "b960057c6f")
st_check("S7.st.arm", 0x6F7C04AC, "call", "0x6f057d50")
st_check("S7.st.w.handle", 0x6F7C04B6, "mov", "dword ptr [esi + 0x14], eax")
st_check("S7.st.w.param", 0x6F7C04BC, "mov", "dword ptr [esi + 0xc], eax")
st_check("S7.st.w.obj", 0x6F7C04C2, "mov", "dword ptr [esi + 8], eax")
st_check("S7.st.w.delay", 0x6F7C04C8, "movss", "dword ptr [esi + 0x10], xmm0")
st_check("S7.st.w.tag", 0x6F7C04CD, "mov", "dword ptr [esi + 0x18], eax")
check("S7.st.ret10", st_ins(0x6F7C04D2).bytes.hex() == "c21000", "ret 0x10 (4 stack args)")
body_report("tthunk_f7c0560", 0x6F7C0560, None)
check("S7.th.prologue", rb(0x6F7C0560, 3).hex() == "8b4218", "non-standard head mov eax,[edx+0x18]")
st_check("S7.th.tag", 0x6F7C0563, "mov", "dword ptr [0x6fb6a96c], eax")
st_check("S7.th.delay", 0x6F7C056E, "movss", "dword ptr [0x6fb6a974], xmm0")
st_check("S7.th.paramgate", 0x6F7C0576, "cmp", "dword ptr [edx + 0xc], 0")
st_check("S7.th.disarm", 0x6F7C0580, "call", "0x6f7c0420")
st_check("S7.th.rearm", 0x6F7C0587, "call", "0x6f7c0500")
st_check("S7.th.obj", 0x6F7C057B, "mov", "esi, dword ptr [edx + 8]")
st_check("S7.th.keypush", 0x6F7C0594, "push", "0x6fb6a964", "6864a9b66f")
st_check("S7.th.slot3", 0x6F7C0599, "call", "dword ptr [eax + 0xc]")
st_check("S7.th.ret1", 0x6F7C059C, "mov", "eax, 1", "b801000000")
body_report("tdisarm_f7c0420", 0x6F7C0420, None)
st_check("S7.dis.pull", 0x6F7C042A, "call", "0x6f057790")
for off, val, mn, op, by in ((0x6F7C042F, "0", "mov", "dword ptr [esi + 0x14], 0", "c7461400000000"),
                             (0x6F7C043D, "-1", "mov", "dword ptr [esi + 0x18], 0xffffffff", "c74618ffffffff")):
    st_check("S7.dis.reset@%x" % off, off, mn, op, by)
body_report("trearm_f7c0500", 0x6F7C0500, None)
st_check("S7.re.pull", 0x6F7C050A, "call", "0x6f057790")
st_check("S7.re.call", 0x6F7C052C, "call", "0x6f7c0480")
body_report("tctor_f7c0290", 0x6F7C0290, None)
check("S7.ctor.vft", st_ins(0x6F7C0299).bytes.hex() == "c701d4d8a56f",
      "[ecx] = 0x6fa5d8d4 (CEventTimer vft)")
col = r32(0x6FA5D8D4 - 4)
td = r32(col + 12)
check("S7.ctor.rtti", rb(td + 8, 24).split(b"\0", 1)[0] == b".?AVCEventTimer@@",
      "vft 0x6fa5d8d4 RTTI .?AVCEventTimer@@")
check("S7.tmpl.vt", r32(0x6FB6A964) == 0x6FA5D8E0, "static event template 0x6fb6a964 [+0] = 0x6fa5d8e0")
col2 = r32(0x6FA5D8E0 - 4)
td2 = r32(col2 + 12)
check("S7.tmpl.rtti", rb(td2 + 8, 28).split(b"\0", 1)[0] == b".?AVCEventTimerEvent@@",
      "template class = CEventTimerEvent (e0287 informal 'CKeyEvent' naming bounded)")
check("S7.tmpl.fields", (r32(0x6FB6A968), r32(0x6FB6A96C), r32(0x6FB6A970), r32(0x6FB6A974)) == (0, 0xFFFFFFFF, 0, 0),
      "template {+4=0, +8 tag=-1, +0xc=0, +0x10 delay=0} static init")
emit("  CLoading vtable slots + RTTI (screen binding):")
check("S7.vt.slot3", r32(0x6F9836D0 + 0xC) == 0x6F2D1F00, "vt+0xc = 0x6f2d1f00 (slot3 body)")
check("S7.vt.slot7", r32(0x6F9836D0 + 0x1C) == 0x6F09D000, "vt+0x1c = 0x6f09d000 (slot7 activation)")
colL = r32(0x6F9836D0 - 4)
tdL = r32(colL + 12)
check("S7.vt.rtti", rb(tdL + 8, 24).split(b"\0", 1)[0] == b".?AVCLoading@@",
      "CLoading main vtable 0x6f9836d0 RTTI .?AVCLoading@@ (COL sig=%d)" % r32(colL))
body_report("slot3_f2d1f00", 0x6F2D1F00, (0x6F2D1F35, 53, 22))
st_check("S7.s3.case", 0x6F2D1F06, "mov", "eax, dword ptr [edx + 8]", "8b4208")
st_check("S7.s3.case0", 0x6F2D1F30, "jmp", "0x6f2da460")
st_check("S7.s3.case1", 0x6F2D1F27, "jmp", "0x6f2d58b0")
st_check("S7.s3.case2", 0x6F2D1F1A, "call", "0x6f2cdba0")
check("S7.s3.default", st_ins(0x6F2D1F14).bytes.hex() == "33c0", "default xor eax,eax; ret 4")
check("S7.s3.ccwall", rb(0x6F2D1F35, 11) == b"\xcc" * 11, "cc pad after tail-jmp body")
body_report("tcomplete_f2cdba0", 0x6F2CDBA0, None)
st_check("S7.cp.disarm", 0x6F2CDBA9, "call", "0x6f7c0420")
st_check("S7.cp.full", 0x6F2CDBC4, "call", "0x6f2e72b0")
st_check("S7.cp.push2", 0x6F2CDBC0, "push", "2")
st_check("S7.cp.unreg", 0x6F2CDBCF, "call", "0x6f30ecf0")
st_check("S7.cp.eax1", 0x6F2CDBD4, "mov", "eax, 1", "b801000000")
emit("  case1 body FUN_6f2d58b0 arm sites:")
body_report("case1_f2d58b0", 0x6F2D58B0, None)
st_check("S7.c1.unreg", 0x6F2D58C3, "call", "0x6f30fa20")
st_check("S7.c1.key", 0x6F2D58B9, "mov", "ecx, 0x4009007e", "b97e000940")
st_check("S7.c1.state4", 0x6F2D58C8, "cmp", "dword ptr [esi + 0x168], 4")
st_check("S7.c1.bar", 0x6F2D58EA, "call", "0x6f0a3300")
st_check("S7.c1.preroll1", 0x6F2D5901, "call", "0x6f18ed50")
check("S7.c1.one0f", rb(0x6F2D58FB, 4).hex() == "0000803f", "preroll arg 1.0f (e0287 FUN_6f18ed50(1.0) join)")
st_check("S7.c1.preroll2", 0x6F2D5914, "call", "0x6f184f00")
st_check("S7.c1.budget", 0x6F2D5920, "movss", "xmm0, dword ptr [esi + 0x1f0]")
st_check("S7.c1.elapse", 0x6F2D5928, "subss", "xmm0, dword ptr [ebp + 8]")
st_check("S7.c1.ecx1", 0x6F2D594D, "mov", "ecx, esi")
st_check("S7.c1.arm1", 0x6F2D5954, "call", "0x6f2ed9d0")
st_check("S7.c1.ecx2", 0x6F2D5991, "mov", "ecx, esi")
st_check("S7.c1.arm2delay", 0x6F2D5993, "mov", "dword ptr [esp], eax")
st_check("S7.c1.arm2", 0x6F2D5996, "call", "0x6f2ed9d0")
st_check("S7.c1.full", 0x6F2D59A9, "call", "0x6f2e72b0")
st_check("S7.c1.complete", 0x6F2D59B0, "call", "0x6f2cdba0")
emit("  launcher SetScreen stations (screen-1 binding):")
for st, bk in ((0x6F284A1B, "laun1_bytes"), (0x6F285050, "laun2_bytes")):
    check("S7.laun.args@%08x" % st, rb(st - 5, 5).hex() == "33d28d4a01",
          "xor edx,edx; lea ecx,[edx+1] @0x%08x-5 (E-0063 idiom, screen enum 1)" % st)
    check("S7.laun.call@%08x" % st, rb(st, 5).hex() == PINS["v"][bk],
          "call 0x6f2e6520 (SetScreen primitive)")
check("S7.setscreen.singleton", rb(0x6F2E653A, 5).hex() == PINS["v"]["ss_call_bytes"],
      "FUN_6f2e6520 calls 0x6f2c0920 singleton (E-0063 conv join)")
check("S7.setscreen.flag", st_ins(0x6F2E6551).bytes.hex() == "830de862b66f01",
      "or [0x6fb662e8],1 switch-pending flag (E-0063 token)")
emit("  SCREEN BINDING VERDICT: arm obj = this = CLoading instance (slot3 RTTI .?AVCLoading@@),")
emit("  launcher pair SetScreen(1,0) = screen enum 1; expiry = direct obj vt slot3 dispatch,")
emit("  no global table lookup -> evtrt::CaseTimer.screen = 1 carrier legitimate; param=0 ->")
emit("  thunk DISARM branch (single-shot) then case2 completion; M-MISC-W1 'param=this'")
emit("  reading reversed by bytes = correction candidate (loadingpump.rs BudgetTimer doc).")

# ================================================================ S8 seq chain
emit("")
emit("-- S8 seq locator chain (face4: e0238 formula instruction-level closure) --")
body_report("desc_f1837e0", 0x6F1837E0, (0x6F183882, 162, 63))
check("S8.desc.prologue", rb(0x6F1837E0, 3).hex() == "568bf1", "push esi; mov esi,ecx (R493 prologue join)")
cd = census_of(0x6F1837E0)
check("S8.desc.callers", cd["e8"] == [0x6F18555B, 0x6F186628, 0x6F1868AA] and not cd["e9"],
      "E8 exactly {0x6f18555b, 0x6f186628, 0x6f1868aa} / E9=0 (R478 join)")
dw_desc = [ (nm, sva + i) for nm, sva, vs, ro, rs in secs if nm in (".text", ".rdata", ".data")
            for i in range(0, min(vs, rs) - 3) if struct.unpack_from("<I", data, ro + i)[0] == 0x6F1837E0]
check("S8.desc.dw", not dw_desc, "dword refs = 0 (R478 census DW 0 join)")
st_check("S8.desc.term", 0x6F1837E5, "cmp", "al, 0xff", "3cff")
st_check("S8.desc.grow", 0x6F1837FA, "call", "0x6f184750")
check("S8.desc.stride", (st_ins(0x6F183813).op_str, st_ins(0x6F18381A).mnemonic, st_ins(0x6F18381C).mnemonic)
      == ("ebx, [edi*8]", "sub", "shl"), "lea ebx,[edi*8]; sub ebx,edi; shl ebx,2 = x28 stride")
st_check("S8.desc.subcopy", 0x6F183840, "call", "0x6f1844b0")
st_check("S8.desc.inc", 0x6F183852, "inc", "byte ptr [esi + 1]")
st_check("S8.desc.mod", 0x6F183863, "div", "dword ptr [esi + 8]")
tail3 = [list(t) for t in ((i.mnemonic, i.op_str) for i in decode_body(0x6F1837E0)[1][-3:])]
check("S8.desc.tail", tail3 == PINS["v"]["desc_tail3"],
      "return &layer_table_base + 7*cursor*4 (last 3 insns %s)" % tail3)
st = PINS["st"]["alpha"]
emit("  FUN_6f186590 (alpha state machine, R476 652B own-body) chain stations:")
at, ai = decode_body(0x6F186590)
check("S8.alpha.extent", (at - 0x6F186590, len(ai)) == (652, 226),
      "[0x6f186590,0x%x) 652B/%d insns (R476 join len 0x28C)" % (at, len(ai)))
amap = {i.address: i for i in ai}
ok = True
det = []
for va2s, triple in st.items():
    va2 = int(va2s, 16)
    by, mn, op = triple
    i = amap.get(va2)
    good = i is not None and i.bytes.hex() == by and i.mnemonic == mn and i.op_str == op
    ok = ok and good
    if not good:
        det.append("%08x:%s" % (va2, i.op_str if i else "missing"))
check("S8.alpha.stations", ok, "%d chain stations verified%s" % (len(st), (" bad=" + ",".join(det)) if det else ""))
csn = census_of(0x6F182CE0)
at2, ai2 = decode_body(0x6F182CE0)
check("S8.submit.extent", (at2 - 0x6F182CE0, len(ai2)) == (526, 195),
      "[0x6f182ce0,0x%x) 526B/%d insns (R476 526B join)" % (at2, len(ai2)))
check("S8.submit.callers", csn["e8"] == [0x6F18557D, 0x6F18665B] and not csn["e9"],
      "E8 {0x6f18557d in FUN_6f185540 (R493), 0x6f18665b in FUN_6f186590 (R476)}")
emit("  e0238 formula [[this+0x30]+0x24][7*[[desc+0x10]->[0]]+0x14] instruction map:")
emit("  0x6f1866ff mov eax,[eax+0x10] / 0x6f186702 mov eax,[eax] (deref) /")
emit("  0x6f186704 lea ecx,[eax*8] + 0x6f18670b sub ecx,eax (=7x) /")
emit("  0x6f18670d mov eax,[ebx+0x30] + 0x6f186710 mov eax,[eax+0x24] (base) /")
emit("  0x6f186713 movss xmm0,[eax+ecx*4+0x14] (f32 scalar) -> 0x6f186719 [ebp+8] writeback")
check("S8.gates", (amap[0x6F1865A4].mnemonic, amap[0x6F1866B6].mnemonic) == ("fldz", "fldz"),
      "gate fldz sites {0x6f1865a4 [this+0x30]-null, 0x6f1866b6 rec+0xc==0 & arg&3==0 & idx<=1}")
check("S8.gate1.branch", (amap[0x6F1865A2].mnemonic, amap[0x6F1865A2].op_str) == ("jne", "0x6f1865ae"),
      "gate1 jne over the fldz exit (test esi,esi @0x6f1865a0)")
check("S8.gate2.branch", (amap[0x6F186667].mnemonic, amap[0x6F186667].op_str) == ("jne", "0x6f1866c1"),
      "gate2 rec+0xc!=0 -> main path 0x6f1866c1 (cmp dword [eax+0xc],0 @0x6f186663)")

# ================================================================ verdict
emit("")
emit("-- verdict --")
emit("R520 面闭合：")
emit("② 出口语义级七体 own-body 机读闭环＝FUN_6f8401f0 注册体（键生成/重键扫描/链头插入/")
emit("   幂等键返回）＋FUN_6f04f010 单例写（TLS 表项 setter·null 吞写·10 站 join e0338）＋")
emit("   三 tag 构造器 121B/42 同构孪生（alloc {0x7dc/0x6a8/0x6bc}·tag 串")
emit("   {NetProviderBNET/LOOP/LTCP.cpp}·子 ctor {FUN_6f846f30/6f845970/6f84a360}·")
emit("   RTTI {Net::NetProviderBNET/LOOP/LTCP}）＋FUN_6f8455b0 1B no-op＋FUN_6f0572e0 7B 薄壳")
emit("   ＋工厂 FUN_6f840080 199B 六出口全站（getter0 输入喂 ctor）＝e0271b/e0325/e0341")
emit("   E22-① 既档逐位 join。")
emit("③ arm_wait 屏绑定钉值＝obj=CLoading（slot3 RTTI 直证）＝屏 1（SCREEN_EVENTS[1] join＋")
emit("   双启动体 SetScreen(1,0) lea ecx,[edx+1] 机读）；到期直投 obj 槽3 无表查＝")
emit("   evtrt::CaseTimer.screen=1 承载合法；arm 实参 {delay,tag=2,obj,param=0} 机读＝")
emit("   M-MISC-W1「param=this 恒非零」读法反转＝勘正候选（到期走拆支＝单发，产品链一致）。")
emit("④ FUN_6f1837e0 desc 体销案引证＝battle 台账 R478/R493 既档 join（extent/序言/caller 三站")
emit("   机读复钉全对合）＋FUN_6f186590 链公式指令级闭合（e0238 增补 MENU-EV3 公式")
emit("   [[this+0x30]+0x24][7*[[desc+0x10]->[0]]+0x14] 五站机读直证）。")
emit("① E-0271 未决②（MM case0x16 fire 站）＝交界注记已销案（E-0338 EV2②/EV3，引证闭合）；")
emit("   未决①（逐消息→事件号/kind 映射）＝P3 网络域沿留维持（E-0271 刀二域界），本窗不自取。")

emit("")
emit("-- runtime-maintained --")
emit("R517 沿留 cs_init 多站惯例逐站钉（取证面）＝本窗零触碰承原样；FUN_6f2e72b0/FUN_6f30e020")
emit("内部细体、十站运行期调用序、挂接存站 SessionGenOutcome 形状级提升＝round-118 沿留余面")
emit("承原样登记；注册体锁域原语 0x6f1577e0/0x6f158440/0x6f157840/0x6f158460 own-body＝")
emit("锁域窗按需（本窗只钉站）。")

emit("")
fails = [n for (n, okc, d) in CHECKS if not okc]
emit("checks: %d  pass: %d  fail: %d" % (len(CHECKS), len(CHECKS) - len(fails), len(fails)))
if fails:
    emit("FAILURES: " + ", ".join(fails))
else:
    emit("ALL PASS")

text = "\n".join(EMIT_LINES) + "\n"
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()

if MODE == "--write":
    full = os.path.join(os.getcwd(), SUMMARY_REL)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("written %s  sha256=%s  bytes=%d" % (SUMMARY_REL, digest, len(text.encode("utf-8"))))
else:
    full = os.path.join(os.getcwd(), SUMMARY_REL)
    if os.path.exists(full):
        old = open(full, encoding="utf-8", newline="").read()
        old_digest = hashlib.sha256(old.encode("utf-8")).hexdigest()
        same = old_digest == digest
        print("check %s  sha256=%s (file %s)" % ("SAME" if same else "DIFF", digest, old_digest[:16]))
        sys.exit(0 if same else 1)
    else:
        print("check: summary file missing (%s)" % SUMMARY_REL)
        sys.exit(2)
