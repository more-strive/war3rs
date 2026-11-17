
void FUN_6f66c890(undefined4 param_1,undefined4 param_2,int param_3,undefined4 param_4,int param_5)

{
  int *piVar1;
  undefined4 *puVar2;
  int iVar3;
  int in_ECX;
  int iVar4;
  
  FUN_6f039440(param_1);
  *(undefined4 *)(in_ECX + 0x28) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x24) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x30) = param_2;
  if (param_3 != 0) {
    iVar3 = FUN_6f037350();
    if (iVar3 != 0) {
      iVar4 = 0;
      if (*(int *)(iVar3 + 0xc) == 0x2b61676c) {
        iVar4 = iVar3;
      }
      if (iVar4 != 0) {
        *(undefined4 *)(in_ECX + 0x34) = *(undefined4 *)(iVar4 + 0x14);
        *(undefined4 *)(in_ECX + 0x38) = *(undefined4 *)(iVar4 + 0x18);
        goto LAB_6f66c8f5;
      }
    }
  }
  *(undefined4 *)(in_ECX + 0x38) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x34) = 0xffffffff;
LAB_6f66c8f5:
  (*(code *)**(undefined4 **)(in_ECX + 0x40))(param_4,1);
  if (param_5 != 0) {
    *(int *)(param_5 + 4) = *(int *)(param_5 + 4) + 1;
  }
  puVar2 = *(undefined4 **)(in_ECX + 0x48);
  if (puVar2 != (undefined4 *)0x0) {
    piVar1 = puVar2 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar2)();
    }
  }
  *(int *)(in_ECX + 0x48) = param_5;
  return;
}

