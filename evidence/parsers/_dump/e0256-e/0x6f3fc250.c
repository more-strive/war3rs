
undefined4 FUN_6f3fc250(uint param_1)

{
  undefined4 uVar1;
  int iVar2;
  int *piVar3;
  int in_ECX;
  
  uVar1 = FUN_6f3fc1c0(param_1);
  iVar2 = FUN_6f6ace60();
  if (((iVar2 == 0) && (iVar2 = FUN_6f63bb40(), iVar2 == 0)) && (iVar2 = FUN_6f66ec30(), iVar2 == 0)
     ) {
    return uVar1;
  }
  iVar2 = FUN_6f6ace60();
  if (iVar2 == 0) {
    iVar2 = FUN_6f66ec30();
    if ((iVar2 == 0) || (0x19 < (param_1 >> 0x18) - 0x41)) {
      return uVar1;
    }
    iVar2 = FUN_6f1db000();
    if (iVar2 == 0) {
      if (*(int *)(in_ECX + 0x30) == 0) {
        FUN_6f038ae0();
      }
      FUN_6f668890();
      uVar1 = FUN_6f2486d0(0x4845524f,0xb);
      uVar1 = FUN_6f248960(param_1,uVar1,0,0);
      return uVar1;
    }
  }
  else {
    iVar2 = FUN_6f04efb0();
    if ((**(int **)(iVar2 + 0x10) == 0) || ((*(uint *)(**(int **)(iVar2 + 0x10) + 4) & 0x400) == 0))
    {
      piVar3 = *(int **)(in_ECX + 0x30);
      if (piVar3 == (int *)0x0) {
        piVar3 = (int *)FUN_6f038ae0();
      }
      (**(code **)(*piVar3 + 0xec))();
      FUN_6f668890();
      uVar1 = FUN_6f6ac3c0();
      uVar1 = FUN_6f248960(param_1,uVar1,0,0);
      return uVar1;
    }
  }
  return 1;
}

