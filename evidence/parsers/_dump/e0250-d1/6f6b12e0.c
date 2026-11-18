
void FUN_6f6b12e0(void)

{
  int iVar1;
  int in_ECX;
  
  iVar1 = FUN_6f6b4aa0();
  if (iVar1 != 0) {
    FUN_6f6356a0(in_ECX,0);
  }
  *(undefined4 *)(in_ECX + 0xa4) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0xa0) = 0xffffffff;
  return;
}

