
void FUN_6f414470(int param_1)

{
  int iVar1;
  int *in_ECX;
  int iVar2;
  
  in_ECX[8] = in_ECX[8] | 0x2000;
  if (param_1 != 0) {
    iVar1 = FUN_6f037350();
    if (iVar1 != 0) {
      iVar2 = 0;
      if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
        iVar2 = iVar1;
      }
      if (iVar2 != 0) {
        in_ECX[0x28] = *(int *)(iVar2 + 0x14);
        in_ECX[0x29] = *(int *)(iVar2 + 0x18);
        goto LAB_6f4144cb;
      }
    }
  }
  in_ECX[0x29] = -1;
  in_ECX[0x28] = -1;
LAB_6f4144cb:
  iVar1 = (**(code **)(*in_ECX + 0x358))();
  if (iVar1 == 0) {
    (**(code **)in_ECX[0x22])(&DAT_6fbb81d4,1);
  }
  iVar1 = (**(code **)(*in_ECX + 0x35c))();
  if (iVar1 == 0) {
    (**(code **)in_ECX[0x24])(&DAT_6fbb81d4,1);
  }
  return;
}

