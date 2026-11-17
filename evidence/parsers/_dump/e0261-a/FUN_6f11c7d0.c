
undefined4
FUN_6f11c7d0(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
            undefined4 param_5)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  int in_ECX;
  undefined4 local_38;
  undefined4 local_34;
  int local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  int local_20;
  float local_1c;
  undefined4 local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8b8dd0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar2 = FUN_6f107740(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  local_1c = *(float *)(in_ECX + 0x90);
  if (DAT_6fb593f0 <= local_1c) {
    if (DAT_6fbb81d8 <= local_1c) {
      local_14 = 3 - (local_1c < DAT_6fb59418) & 0xffff;
    }
    else {
      local_14 = 1;
    }
  }
  else {
    local_14 = 0;
  }
  uVar3 = FUN_6f10d790(&local_18);
  FUN_6f03ebf0(&local_28,uVar3);
  iVar1 = *(int *)(in_ECX + 0x98);
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + 1;
  }
  local_2c = *(undefined4 *)(iVar2 + 0xd4);
  *(undefined4 *)(iVar2 + 0xd4) = 1;
  local_8._0_1_ = 1;
  local_8._1_3_ = 0;
  local_30 = iVar2;
  local_20 = iVar1;
  local_18 = local_2c;
  iVar4 = FUN_6f0f5ad0(&local_28,&param_1,local_14);
  *(undefined4 *)(iVar2 + 0xd4) = local_18;
  if (iVar4 == 0) {
    local_34 = local_28;
    local_2c = local_28;
    local_38 = local_24;
    local_30 = local_24;
    local_8 = (uint)local_8._1_3_ << 8;
    iVar2 = FUN_6f0f6940(&local_28,&local_38,param_5,&local_1c,&param_1,param_2,param_3,param_4,0);
    if (iVar2 != 0) {
      FUN_6f03f640(&local_28,1);
    }
    uVar3 = 1;
  }
  else {
    uVar3 = 0;
  }
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + -1;
  }
  ExceptionList = local_10;
  return uVar3;
}

