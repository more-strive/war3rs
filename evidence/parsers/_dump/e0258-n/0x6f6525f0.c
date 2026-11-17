
undefined4 FUN_6f6525f0(void)

{
  int iVar1;
  int in_ECX;
  
  if ((*(uint *)(in_ECX + 0x5c) & 0x8000) != 0) {
    iVar1 = FUN_6f66e310();
    if (iVar1 == 0) {
      return 1;
    }
  }
  return 0;
}

