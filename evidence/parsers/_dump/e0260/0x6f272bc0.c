
undefined4 FUN_6f272bc0(int param_1)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  
  if ((param_1 != 0) && (iVar1 = FUN_6f037350(), iVar1 != 0)) {
    iVar2 = 0;
    if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
      iVar2 = iVar1;
    }
    if ((iVar2 != 0) && (*(int *)(iVar2 + 0x20) == 0)) {
      for (iVar1 = *(int *)(in_ECX + 0xc); 0 < iVar1; iVar1 = *(int *)(iVar1 + 4)) {
        if (*(int *)(iVar1 + 8) == param_1) {
          return 1;
        }
      }
    }
  }
  return 0;
}

