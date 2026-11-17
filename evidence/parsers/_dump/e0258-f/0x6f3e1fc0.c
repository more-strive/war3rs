
undefined4 FUN_6f3e1fc0(int param_1)

{
  int iVar1;
  undefined4 uVar2;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 0x30c))();
  if (iVar1 == 0) {
    return 0xdd;
  }
  uVar2 = 0;
  if ((*(byte *)(param_1 + 4) & 0x40) == 0) {
    uVar2 = 0xdd;
  }
  return uVar2;
}

