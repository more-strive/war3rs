
void FUN_6f674f80(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  int *piVar1;
  int iVar2;
  undefined4 in_ECX;
  int *piVar3;
  int *piVar4;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f92aca0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  piVar4 = (int *)0x0;
  local_8 = 1;
  FUN_6f667460(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar2 = FUN_6f0219f0();
  FUN_6f038b20(*(undefined4 *)(iVar2 + 0x70));
  iVar2 = FUN_6f1012b0(1);
  piVar1 = *(int **)(iVar2 + 0x54);
  piVar3 = (int *)0x0;
  if (piVar1 != (int *)0x0) {
    (**(code **)(*piVar1 + 0x1c))();
    iVar2 = FUN_6f02fbf0();
    if (iVar2 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar3 = piVar1;
      piVar4 = piVar1;
    }
  }
  FUN_6f66c890(in_ECX,param_1,param_2,param_3,param_4);
  FUN_6f674730(piVar3);
  local_8 = 0xffffffff;
  if (piVar3 != (int *)0x0) {
    piVar1 = piVar3 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*piVar3)();
    }
  }
  ExceptionList = local_10;
  FUN_6f771125(piVar4);
  return;
}

