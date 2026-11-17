
void FUN_6f410830(undefined4 param_1)

{
  int iVar1;
  int in_ECX;
  undefined4 uVar2;
  
  FUN_6f40fbe0(param_1);
  iVar1 = *(int *)(in_ECX + 0x94);
  if (iVar1 == 0) {
    FUN_6f04e1d0(0xffffffff);
    uVar2 = 0xffffffff;
  }
  else {
    FUN_6f04e1d0(*(undefined4 *)(iVar1 + 8));
    uVar2 = *(undefined4 *)(iVar1 + 0xc);
  }
  FUN_6f04e1d0(uVar2);
  iVar1 = *(int *)(in_ECX + 0x98);
  if (iVar1 == 0) {
    FUN_6f04e1d0(0xffffffff);
    FUN_6f04e1d0(0xffffffff);
    return;
  }
  FUN_6f04e1d0(*(undefined4 *)(iVar1 + 8));
  FUN_6f04e1d0(*(undefined4 *)(iVar1 + 0xc));
  return;
}

