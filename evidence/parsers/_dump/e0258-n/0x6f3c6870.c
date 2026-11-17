
void FUN_6f3c6870(int *param_1)

{
  int *piVar1;
  int *piVar2;
  uint uVar3;
  int iVar4;
  undefined4 *in_ECX;
  int *piVar5;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8e2198;
  local_10 = ExceptionList;
  uVar3 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  *in_ECX = 0;
  local_8 = 0;
  if (param_1 != (int *)0x0) {
    FUN_6f5c6040(uVar3);
    (**(code **)(*param_1 + 0x1c))();
    iVar4 = FUN_6f02fbf0();
    piVar5 = param_1;
    if (iVar4 != 0) goto LAB_6f3c68d0;
  }
  piVar5 = (int *)0x0;
LAB_6f3c68d0:
  piVar2 = (int *)*in_ECX;
  if (piVar2 != piVar5) {
    if (piVar2 != (int *)0x0) {
      piVar1 = piVar2 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*piVar2)();
      }
    }
    if ((piVar5 != (int *)0x0) && (param_1 != (int *)0x0)) {
      param_1[1] = param_1[1] + 1;
    }
    *in_ECX = piVar5;
  }
  ExceptionList = local_10;
  return;
}

