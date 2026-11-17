
void FUN_6f673200(int param_1)

{
  int *piVar1;
  int iVar2;
  int in_ECX;
  int iVar3;
  int in_EDX;
  int *piVar4;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f92a990;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_8 = 1;
  FUN_6f667340(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar2 = FUN_6f0219f0();
  FUN_6f038b20(*(undefined4 *)(iVar2 + 0x70));
  iVar2 = FUN_6f1012b0(1);
  piVar1 = *(int **)(iVar2 + 0x54);
  piVar4 = (int *)0x0;
  if (piVar1 != (int *)0x0) {
    (**(code **)(*piVar1 + 0x1c))();
    iVar2 = FUN_6f02fbf0();
    if (iVar2 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar4 = piVar1;
    }
  }
  piVar4[9] = in_ECX;
  piVar4[10] = in_EDX;
  if (param_1 != 0) {
    iVar2 = FUN_6f037350();
    if (iVar2 != 0) {
      iVar3 = 0;
      if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
        iVar3 = iVar2;
      }
      if (iVar3 != 0) {
        piVar4[0xe] = *(int *)(iVar3 + 0x14);
        piVar4[0xf] = *(int *)(iVar3 + 0x18);
        goto LAB_6f6732e3;
      }
    }
  }
  piVar4[0xf] = -1;
  piVar4[0xe] = -1;
LAB_6f6732e3:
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

