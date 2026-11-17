
void FUN_6f2161b0(void)

{
  int *piVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  int in_ECX;
  int *in_EDX;
  int *piVar5;
  int *piVar6;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c40e0;
  local_10 = ExceptionList;
  uVar2 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  FUN_6f662bf0(in_EDX,1,1);
  local_8 = 0;
  piVar6 = (int *)0x0;
  if (in_EDX != (int *)0x0) {
    FUN_6f667390(uVar2);
    (**(code **)(*in_EDX + 0x1c))();
    iVar3 = FUN_6f02fbf0();
    if (iVar3 != 0) {
      in_EDX[1] = in_EDX[1] + 1;
      piVar6 = in_EDX;
    }
  }
  local_8._0_1_ = 2;
  local_8._1_3_ = 0;
  piVar5 = (int *)0x0;
  if (in_EDX != (int *)0x0) {
    FUN_6f667360();
    (**(code **)(*in_EDX + 0x1c))();
    iVar3 = FUN_6f02fbf0();
    if (iVar3 != 0) {
      in_EDX[1] = in_EDX[1] + 1;
      piVar5 = in_EDX;
    }
  }
  iVar3 = in_ECX + 0x164;
  local_8 = CONCAT31(local_8._1_3_,3);
  if (piVar6 != (int *)0x0) {
    iVar4 = FUN_6f669300();
    if (iVar4 != 0) {
      iVar4 = FUN_6f773400(iVar3);
      if (iVar4 == 0) {
        FUN_6f773490(iVar3);
      }
    }
  }
  if (piVar5 != (int *)0x0) {
    iVar4 = FUN_6f6688e0();
    if (iVar4 != 0) {
      iVar4 = FUN_6f773400(iVar3);
      if (iVar4 == 0) {
        FUN_6f773490(iVar3);
      }
    }
  }
  local_8 = CONCAT31(local_8._1_3_,1);
  if (piVar5 != (int *)0x0) {
    piVar1 = piVar5 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*piVar5)();
    }
  }
  local_8 = 0xffffffff;
  if (piVar6 != (int *)0x0) {
    piVar5 = piVar6 + 1;
    *piVar5 = *piVar5 + -1;
    if (*piVar5 == 0) {
      (**(code **)*piVar6)();
    }
  }
  ExceptionList = local_10;
  return;
}

