
void FUN_6f6b8b20(int param_1)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  
  FUN_6f6b12e0();
  if (param_1 != 0) {
    FUN_6f6356a0(in_ECX,1);
    iVar1 = FUN_6f037350();
    if (iVar1 != 0) {
      iVar2 = 0;
      if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
        iVar2 = iVar1;
      }
      if (iVar2 != 0) {
        *(undefined4 *)(in_ECX + 0xa0) = *(undefined4 *)(iVar2 + 0x14);
        *(undefined4 *)(in_ECX + 0xa4) = *(undefined4 *)(iVar2 + 0x18);
        return;
      }
    }
    *(undefined4 *)(in_ECX + 0xa4) = 0xffffffff;
    *(undefined4 *)(in_ECX + 0xa0) = 0xffffffff;
  }
  return;
}

