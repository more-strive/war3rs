
void FUN_6f674d50(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  undefined4 in_ECX;
  int *piVar4;
  int *piVar5;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f92ac20;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  piVar5 = (int *)0x0;
  local_8 = 1;
  uVar2 = FUN_6f6673e0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar3 = FUN_6f0219f0();
  FUN_6f038b20(*(undefined4 *)(iVar3 + 0x70));
  iVar3 = FUN_6f1012b0(1);
  piVar1 = *(int **)(iVar3 + 0x54);
  piVar4 = (int *)0x0;
  if (piVar1 != (int *)0x0) {
    (**(code **)(*piVar1 + 0x1c))();
    iVar3 = FUN_6f02fbf0();
    if (iVar3 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar4 = piVar1;
      piVar5 = piVar1;
    }
  }
  FUN_6f66c540(in_ECX,param_1,param_2,param_3);
  FUN_6f674730(piVar4);
  local_8 = 0xffffffff;
  if (piVar4 != (int *)0x0) {
    piVar1 = piVar4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*piVar4)();
    }
  }
  ExceptionList = local_10;
  FUN_6f771125(uVar2,param_3,piVar5);
  return;
}

