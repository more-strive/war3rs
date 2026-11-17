
int * FUN_6f667a80(void)

{
  int iVar1;
  int iVar2;
  int *in_ECX;
  
  if (in_ECX != (int *)0x0) {
    iVar1 = FUN_6f037350();
    if (iVar1 != 0) {
      iVar2 = 0;
      if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
        iVar2 = iVar1;
      }
      if ((iVar2 != 0) && (*(int *)(iVar2 + 0x20) == 0)) {
        iVar1 = (**(code **)(*in_ECX + 0x1c))();
        iVar2 = FUN_6f667470();
        if (iVar1 == iVar2) {
          if ((in_ECX[0x17] & 0x100U) != 0) {
            in_ECX = (int *)0x0;
          }
          return in_ECX;
        }
      }
    }
  }
  return (int *)0x0;
}

