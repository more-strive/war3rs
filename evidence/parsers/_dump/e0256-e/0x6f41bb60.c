
undefined4 FUN_6f41bb60(int param_1)

{
  int iVar1;
  undefined4 uVar2;
  int in_ECX;
  
  if (param_1 == 0) {
    return 0;
  }
  iVar1 = FUN_6f6ace60();
  if (((iVar1 == 0) && (iVar1 = FUN_6f63bb40(), iVar1 == 0)) && (iVar1 = FUN_6f66ec30(), iVar1 == 0)
     ) {
    return 0;
  }
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f668890();
  uVar2 = FUN_6f24d580(param_1,0x12);
  return uVar2;
}

