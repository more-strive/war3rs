
byte FUN_6f5ac490(void)

{
  int iVar1;
  int iVar2;
  int *in_ECX;
  int *in_EDX;
  
  iVar1 = *in_EDX;
  if (iVar1 == 0x6e676f6c) {
    return 0;
  }
  if (iVar1 == 0x65676f6c) {
    iVar1 = FUN_6f668e40();
    if (iVar1 != 4) {
      return 0x21;
    }
    if (in_ECX[0xc] != 0x65777370) {
      return 0x23;
    }
    iVar1 = in_EDX[3];
    iVar2 = (**(code **)(*in_ECX + 0xec))();
    return -(iVar2 != iVar1) & 0x2b;
  }
  if (iVar1 != 0x75676f6c) {
    return 0xdd;
  }
  iVar1 = FUN_6f668e40();
  if (iVar1 != 3) {
    return 0x22;
  }
  iVar1 = in_EDX[3];
  iVar2 = (**(code **)(*in_ECX + 0xec))();
  return -(iVar2 != iVar1) & 0x2b;
}

