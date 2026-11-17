
void FUN_6f119c00(void)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  
  iVar1 = FUN_6f119910();
  if ((iVar1 != 0) && (iVar1 = *(int *)(in_ECX + 0x38), iVar1 != 0)) {
    iVar2 = iVar1 * 0x2c;
    do {
      iVar2 = iVar2 + -0x2c;
      FUN_6f119c30(*(int *)(in_ECX + 0x28) + iVar2);
      iVar1 = iVar1 + -1;
    } while (iVar1 != 0);
  }
  return;
}

