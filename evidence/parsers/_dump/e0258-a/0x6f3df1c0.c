
undefined4 FUN_6f3df1c0(void)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 0x308))();
  if (iVar1 != 0) {
    iVar1 = FUN_6f667a80();
    if (iVar1 != 0) {
      piVar2 = (int *)FUN_6f46f440(0x41676d62,1,0,1,1);
      if (piVar2 == (int *)0x0) {
        return 0xdd;
      }
      iVar1 = in_ECX[0xc];
      if (iVar1 == 0) {
        iVar1 = FUN_6f038ae0();
      }
      uVar3 = (**(code **)(*piVar2 + 0x2f4))(iVar1);
      return uVar3;
    }
  }
  return 0xdd;
}

