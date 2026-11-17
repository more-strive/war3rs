
int FUN_6f037350(void)

{
  int iVar1;
  int iVar2;
  uint in_ECX;
  int in_EDX;
  
  if ((int)in_ECX < 0) {
    if (*(uint *)(DAT_6fbe40a8 + 0x3c) <= (in_ECX & 0x7fffffff)) {
      return 0;
    }
    iVar1 = *(int *)(*(int *)(DAT_6fbe40a8 + 0x2c) + in_ECX * 8);
  }
  else {
    if (*(uint *)(DAT_6fbe40a8 + 0x1c) <= in_ECX) {
      return 0;
    }
    iVar1 = *(int *)(*(int *)(DAT_6fbe40a8 + 0xc) + in_ECX * 8);
  }
  if (iVar1 != -2) {
    return 0;
  }
  if ((int)in_ECX < 0) {
    iVar1 = *(int *)(*(int *)(DAT_6fbe40a8 + 0x2c) + 4 + in_ECX * 8);
    iVar2 = 0;
    if (*(int *)(iVar1 + 0x18) == in_EDX) {
      iVar2 = iVar1;
    }
    return iVar2;
  }
  iVar1 = *(int *)(*(int *)(DAT_6fbe40a8 + 0xc) + 4 + in_ECX * 8);
  iVar2 = 0;
  if (*(int *)(iVar1 + 0x18) == in_EDX) {
    iVar2 = iVar1;
  }
  return iVar2;
}

