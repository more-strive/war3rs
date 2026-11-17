
int FUN_6f674730(int param_1)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  
  if ((((*(uint *)(in_ECX + 0x178) & *(uint *)(in_ECX + 0x174)) != 0xffffffff) &&
      (iVar1 = FUN_6f044150(), iVar1 != 0)) && (iVar1 = FUN_6f037350(), iVar1 != 0)) {
    iVar2 = 0;
    if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
      iVar2 = iVar1;
    }
    if (iVar2 != 0) {
      *(undefined4 *)(param_1 + 0x24) = *(undefined4 *)(iVar2 + 0x14);
      *(undefined4 *)(param_1 + 0x28) = *(undefined4 *)(iVar2 + 0x18);
      goto LAB_6f67475d;
    }
  }
  *(undefined4 *)(param_1 + 0x28) = 0xffffffff;
  *(undefined4 *)(param_1 + 0x24) = 0xffffffff;
LAB_6f67475d:
  if ((param_1 != 0) && (iVar1 = FUN_6f037350(), iVar1 != 0)) {
    iVar2 = 0;
    if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
      iVar2 = iVar1;
    }
    if (iVar2 != 0) {
      *(undefined4 *)(in_ECX + 0x174) = *(undefined4 *)(iVar2 + 0x14);
      *(undefined4 *)(in_ECX + 0x178) = *(undefined4 *)(iVar2 + 0x18);
      return param_1;
    }
  }
  *(undefined4 *)(in_ECX + 0x178) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x174) = 0xffffffff;
  return param_1;
}

