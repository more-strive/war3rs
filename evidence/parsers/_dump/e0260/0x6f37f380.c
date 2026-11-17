
void FUN_6f37f380(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int *piVar1;
  uint *puVar2;
  undefined4 *puVar3;
  uint uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  int iVar7;
  undefined4 *in_ECX;
  float10 fVar8;
  undefined4 *puVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  float fVar12;
  undefined4 uVar13;
  undefined4 local_128;
  float local_124;
  undefined4 local_120;
  float local_11c;
  undefined1 local_118 [260];
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dce84;
  local_10 = ExceptionList;
  uVar4 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_14 = uVar4;
  FUN_6f0a4700(param_1,param_2,param_3);
  puVar9 = in_ECX + 0x2d;
  *in_ECX = CChatEditBar::vftable;
  *puVar9 = CChatEditBar::vftable;
  in_ECX[0x77] = 0;
  in_ECX[0x78] = 0;
  in_ECX[0x79] = 0;
  uVar13 = 1;
  local_8 = 2;
  in_ECX[0x7a] = 0;
  uVar5 = FUN_6f324ad0(1,uVar4);
  uVar11 = 1;
  uVar10 = 0xff;
  uVar6 = FUN_6f324ad0(0xff,1,uVar5);
  FUN_6f0a62a0(uVar6,uVar10,uVar11,uVar5,uVar13);
  in_ECX[0x74] = 0x3af9096c;
  in_ECX[0x75] = 0x3af9096c;
  in_ECX[0x72] = 0x3af9096c;
  in_ECX[0x73] = 0x3af9096c;
  in_ECX[0x6e] = 0x3c23d70a;
  in_ECX[0x76] = 1;
  iVar7 = FUN_6f0a9560(0);
  if (iVar7 != 0) {
    *(int *)(iVar7 + 4) = *(int *)(iVar7 + 4) + 1;
  }
  puVar3 = (undefined4 *)in_ECX[0x79];
  if (puVar3 != (undefined4 *)0x0) {
    piVar1 = puVar3 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar3)();
    }
  }
  in_ECX[0x79] = iVar7;
  *(uint *)(iVar7 + 0xc) = *(uint *)(iVar7 + 0xc) | *(uint *)(iVar7 + 0x10) | 2;
  fVar8 = (float10)FUN_6f02a2f0(0);
  uVar6 = 0;
  fVar12 = (float)fVar8;
  local_11c = fVar12;
  uVar5 = FUN_6f324ad0(fVar12,0);
  FUN_6f09ce60(uVar5,fVar12,uVar6);
  FUN_6f0a93e0(8);
  FUN_6f0aa2b0(1);
  local_11c = -NAN;
  FUN_6f0aa210(&local_11c);
  FUN_6f0bd8a0(0,puVar9,0,0x3b449ba6,0x3ac49ba6,1);
  FUN_6f0bd8a0(6,puVar9,6,0x3b449ba6,0xbac49ba6,1);
  local_128 = 0x3a83126f;
  local_124 = -0.001;
  FUN_6f0a9390(0xff000000,&local_128);
  FUN_6f2a1f40();
  local_124 = (float)Ordinal_401(0x2a4,
                                 "d:\\buildserver\\3\\work-git\\warcraft3-repository\\war3\\source\\ui\\CChatEditBar.h"
                                 ,0x25,0);
  local_8._0_1_ = 3;
  local_11c = local_124;
  if (local_124 == 0.0) {
    iVar7 = 0;
  }
  else {
    iVar7 = FUN_6f37f790(in_ECX,0,0);
  }
  local_8 = CONCAT31(local_8._1_3_,2);
  if (iVar7 != 0) {
    *(int *)(iVar7 + 4) = *(int *)(iVar7 + 4) + 1;
  }
  puVar3 = (undefined4 *)in_ECX[0x78];
  if (puVar3 != (undefined4 *)0x0) {
    piVar1 = puVar3 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar3)();
    }
  }
  in_ECX[0x78] = iVar7;
  FUN_6f0b05f0(0x7f);
  puVar2 = (uint *)(in_ECX[0x78] + 0xc);
  *puVar2 = *puVar2 | *(uint *)(in_ECX[0x78] + 0x10) | 2;
  fVar8 = (float10)FUN_6f02a2f0(0);
  local_11c = (float)fVar8;
  FUN_6f0b0350(local_118,local_11c,0);
  local_11c = -NAN;
  FUN_6f0b04d0(&local_11c);
  FUN_6f0ae8a0(8);
  if (in_ECX[0x79] == 0) {
    iVar7 = 0;
  }
  else {
    iVar7 = in_ECX[0x79] + 0xb4;
  }
  FUN_6f0bd8a0(0,iVar7,2,0x3b03126f,0,1);
  FUN_6f0bd8a0(8,puVar9,8,0xbac49ba6,0xbac49ba6,1);
  puVar9 = &local_120;
  local_120 = 0x3a83126f;
  local_11c = -0.001;
  uVar5 = 0xff000000;
  FUN_6f0b0760(0xff000000,puVar9);
  FUN_6f0a9390(uVar5,puVar9);
  (**(code **)(*(int *)in_ECX[0x78] + 8))(0x40060064,0x40060064);
  (**(code **)(*(int *)in_ECX[0x78] + 8))(0x40060066,0x40060066);
  FUN_6f392060(0);
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

