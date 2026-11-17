
void FUN_6f6749f0(int param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,int param_5)

{
  int *piVar1;
  undefined4 *puVar2;
  int iVar3;
  undefined4 in_ECX;
  int *piVar4;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f92ab60;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_8 = 1;
  FUN_6f667420(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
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
    }
  }
  FUN_6f039440(in_ECX);
  piVar4[10] = -1;
  piVar4[9] = -1;
  piVar4[0xc] = param_1;
  (**(code **)piVar4[0xd])(param_2,1);
  (**(code **)piVar4[0xf])(param_3,1);
  (**(code **)piVar4[0x11])(param_4,1);
  if (param_5 != 0) {
    *(int *)(param_5 + 4) = *(int *)(param_5 + 4) + 1;
  }
  puVar2 = (undefined4 *)piVar4[0x13];
  if (puVar2 != (undefined4 *)0x0) {
    piVar1 = puVar2 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar2)();
    }
  }
  piVar4[0x13] = param_5;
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
  FUN_6f771125();
  return;
}

