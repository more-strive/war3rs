
undefined4 FUN_6f4075b0(undefined4 *param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int *in_ECX;
  int iVar4;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e8be8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar4 = param_1[2];
  if (iVar4 < 0xd01a2) {
    if (iVar4 == 0xd01a1) {
      (**(code **)(*in_ECX + 0x358))(param_1);
      ExceptionList = local_10;
      return 1;
    }
    if (iVar4 < 0xd000b) {
      if (0xd0008 < iVar4) {
        uVar3 = (**(code **)(*in_ECX + 0x364))(param_1);
        ExceptionList = local_10;
        return uVar3;
      }
      if (iVar4 == 0x80261) {
        (**(code **)(*in_ECX + 0x35c))(param_1);
        ExceptionList = local_10;
        return 1;
      }
    }
    else if (iVar4 == 0xd01a0) {
      (**(code **)(*in_ECX + 0x350))(param_1);
      ExceptionList = local_10;
      return 1;
    }
  }
  else {
    if (iVar4 == 0xd01a2) {
      (**(code **)(*in_ECX + 0x354))(param_1,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
      ExceptionList = local_10;
      return 1;
    }
    if (iVar4 == 0xd01c1) {
      (**(code **)(*in_ECX + 0x360))();
      ExceptionList = local_10;
      return 1;
    }
    if (iVar4 == 0xd01c4) {
      FUN_6f3f0360();
      ExceptionList = local_10;
      return 1;
    }
  }
  local_14 = 0;
  iVar2 = FUN_6f3ffff0(iVar4);
  if (iVar2 != 0) {
    FUN_6f1fdc00(param_1[3]);
    local_8 = 0;
    if (param_1 == (undefined4 *)0x0) {
      ExceptionList = local_10;
      return 0;
    }
    local_14 = FUN_6f669490();
    local_8 = 0xffffffff;
    iVar4 = *(int *)(local_14 + 0x30);
    if (param_1 != (undefined4 *)0x0) {
      piVar1 = param_1 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*param_1)();
      }
    }
  }
  iVar2 = (**(code **)(*in_ECX + 0x33c))(iVar4);
  if (iVar2 != 0) {
    FUN_6f3eeec0(iVar4,local_14);
    ExceptionList = local_10;
    return 1;
  }
  uVar3 = FUN_6f4063c0(param_1);
  ExceptionList = local_10;
  return uVar3;
}

