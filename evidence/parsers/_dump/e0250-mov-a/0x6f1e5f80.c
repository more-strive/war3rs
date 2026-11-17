
undefined4 FUN_6f1e5f80(void)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
  iVar1 = FUN_6f1d1550();
  if (iVar1 != 0) {
    iVar2 = FUN_6f037350();
    if (iVar2 != 0) {
      iVar3 = 0;
      if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
        iVar3 = iVar2;
      }
      if (((iVar3 != 0) && (*(int *)(iVar3 + 0x20) == 0)) &&
         ((*(uint *)(iVar1 + 0x1a0) & *(uint *)(iVar1 + 0x19c)) != 0xffffffff)) {
        iVar1 = FUN_6f044150();
        if (iVar1 != 0) {
          return *(undefined4 *)(iVar1 + 0x24);
        }
      }
    }
  }
  return 0;
}

