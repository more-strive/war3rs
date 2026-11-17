
undefined4 * FUN_6f1cfb10(void)

{
  int *piVar1;
  bool bVar2;
  bool bVar3;
  undefined4 uVar4;
  int iVar5;
  int in_ECX;
  int iVar6;
  undefined4 *local_18;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8be7d9;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f1c3200(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (in_ECX == 0) {
    ExceptionList = local_10;
    return (undefined4 *)0x0;
  }
  uVar4 = FUN_6f268380(in_ECX);
  FUN_6f1d3f40(uVar4);
  local_8 = 0;
  if ((local_14 != (undefined4 *)0x0) && (iVar5 = FUN_6f037350(), iVar5 != 0)) {
    iVar6 = 0;
    if (*(int *)(iVar5 + 0xc) == 0x2b61676c) {
      iVar6 = iVar5;
    }
    if ((iVar6 != 0) && (*(int *)(iVar6 + 0x20) == 0)) {
      local_14[1] = local_14[1] + 1;
      local_18 = local_14;
      bVar3 = true;
      bVar2 = false;
      local_8 = CONCAT31(local_8._1_3_,1);
      goto LAB_6f1cfbda;
    }
  }
  local_18 = (undefined4 *)0x0;
  bVar3 = false;
  bVar2 = true;
  local_8 = 1;
LAB_6f1cfbda:
  if ((bVar2) && (local_18 != (undefined4 *)0x0)) {
    piVar1 = local_18 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_18)();
    }
  }
  local_8 = 0;
  if ((bVar3) && (local_18 != (undefined4 *)0x0)) {
    piVar1 = local_18 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_18)();
    }
  }
  local_8 = 0xffffffff;
  if (local_14 != (undefined4 *)0x0) {
    piVar1 = local_14 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_14)();
    }
  }
  ExceptionList = local_10;
  return local_18;
}

