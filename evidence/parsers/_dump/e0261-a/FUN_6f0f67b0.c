
undefined4
FUN_6f0f67b0(int *param_1,int param_2,float *param_3,undefined4 param_4,int param_5,code *param_6)

{
  float fVar1;
  int iVar2;
  short sVar3;
  uint uVar4;
  int iVar5;
  undefined4 uVar6;
  int in_ECX;
  undefined4 extraout_ECX;
  undefined4 extraout_ECX_00;
  undefined4 extraout_ECX_01;
  undefined4 uVar7;
  undefined1 local_24 [4];
  undefined1 local_20 [4];
  undefined4 local_1c;
  int local_18;
  undefined4 local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_10 = ExceptionList;
  puStack_c = &LAB_6f8b7338;
  uVar4 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_1c = *(undefined4 *)(in_ECX + 0xd4);
  *(undefined4 *)(in_ECX + 0xd4) = 1;
  local_8 = 0;
  fVar1 = *param_3;
  local_14 = DAT_6fbc5fb0;
  iVar2 = param_5;
  if (DAT_6fb593f0 <= fVar1) {
    if (DAT_6fbb81d8 <= fVar1) {
      sVar3 = 3 - (ushort)(fVar1 < DAT_6fb59418);
    }
    else {
      sVar3 = 1;
    }
  }
  else {
    sVar3 = 0;
  }
  do {
    if (iVar2 == 0) {
      uVar6 = 0;
LAB_6f0f6912:
      *(undefined4 *)(in_ECX + 0xd4) = local_1c;
      ExceptionList = local_10;
      return uVar6;
    }
    local_18 = in_ECX;
    FUN_6f0f76b0(uVar4);
    iVar5 = FUN_6f0f5ad0(param_1,param_4,sVar3);
    uVar6 = extraout_ECX;
    if ((iVar5 != 0) &&
       ((param_6 == (code *)0x0 || (iVar5 = (*param_6)(), uVar6 = extraout_ECX_00, iVar5 != 0)))) {
      uVar6 = 1;
      goto LAB_6f0f6912;
    }
    uVar7 = local_14;
    FUN_6f0528b0(param_2 + 4);
    uVar6 = FUN_6f1ae0d0(local_20,uVar6,uVar7);
    FUN_6f0529d0(uVar6);
    *param_1 = param_5;
    uVar6 = extraout_ECX_01;
    uVar7 = local_14;
    FUN_6f0528b0(param_2);
    uVar6 = FUN_6f1ae0d0(local_24,uVar6,uVar7);
    FUN_6f0529d0(uVar6);
    param_1[1] = (int)param_1;
    in_ECX = local_18;
    iVar2 = iVar2 + -1;
  } while( true );
}

