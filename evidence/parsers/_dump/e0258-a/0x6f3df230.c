
undefined4 FUN_6f3df230(void)

{
  int iVar1;
  undefined4 uVar2;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 0x308))();
  if (iVar1 == 0) {
    return 0xdd;
  }
  if (in_ECX[0xc] == 0) {
    FUN_6f038ae0();
  }
  uVar2 = FUN_6f5ac490();
  return uVar2;
}

