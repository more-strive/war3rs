
void FUN_6f039440(int param_1)

{
  int iVar1;
  int iVar2;
  
  iVar1 = FUN_6f037350();
  iVar2 = 0;
  if ((iVar1 != 0) && (*(int *)(iVar1 + 0xc) == 0x2b61676c)) {
    iVar2 = iVar1;
  }
  if (param_1 != 0) {
    iVar1 = FUN_6f037350();
    iVar2 = 0;
    if ((iVar1 != 0) && (*(int *)(iVar1 + 0xc) == 0x2b61676c)) {
      iVar2 = iVar1;
    }
    FUN_6f10a8d0(iVar2,iVar2 + 0x78);
    return;
  }
  FUN_6f0f2d90(iVar2,0);
  return;
}

