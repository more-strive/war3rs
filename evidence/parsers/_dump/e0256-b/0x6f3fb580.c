
uint FUN_6f3fb580(undefined4 param_1)

{
  int iVar1;
  uint uVar2;
  int in_ECX;
  
  iVar1 = FUN_6f6ace60();
  if ((((iVar1 == 0) && (iVar1 = FUN_6f63bb40(), iVar1 == 0)) &&
      (iVar1 = FUN_6f66ec30(), iVar1 == 0)) && (iVar1 = FUN_6f3ffff0(param_1), iVar1 == 0)) {
    return 0xffffffff;
  }
  uVar2 = (uint)(*(int *)(in_ECX + 0xa4) != 0);
  if (*(int *)(in_ECX + 0xa8) != 0) {
    uVar2 = uVar2 + 1;
  }
  if (*(int *)(in_ECX + 0xac) != 0) {
    uVar2 = uVar2 + 1;
  }
  if (*(int *)(in_ECX + 0xb0) != 0) {
    uVar2 = uVar2 + 1;
  }
  if (*(int *)(in_ECX + 0xb4) != 0) {
    uVar2 = uVar2 + 1;
  }
  if (*(int *)(in_ECX + 0xb8) != 0) {
    uVar2 = uVar2 + 1;
  }
  if (*(int *)(in_ECX + 0xbc) != 0) {
    uVar2 = uVar2 + 1;
  }
  return uVar2;
}

